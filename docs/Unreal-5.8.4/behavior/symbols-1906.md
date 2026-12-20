# Записи 1905001–1906000

[По модулям](README.md) · [Предыдущий том](symbols-1905.md) · [Следующий том](symbols-1907.md)

<a id="sym-1905001"></a>

## SpvCooperativeVectorMatrixLayoutToString

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/include/spirv/unified1/spirv.h, строка 7815 · function

```
const char * SpvCooperativeVectorMatrixLayoutToString(SpvCooperativeVectorMatrixLayout value)
```

AST · строки 7815–7828

```
7816 Выбор ветви — switch (value)
7817   Ветка SpvCooperativeVectorMatrixLayoutRowMajorNV
7818     Возвращает "RowMajorNV"
7819   Ветка SpvCooperativeVectorMatrixLayoutColumnMajorNV
7820     Возвращает "ColumnMajorNV"
7821   Ветка SpvCooperativeVectorMatrixLayoutInferencingOptimalNV
7822     Возвращает "InferencingOptimalNV"
7823   Ветка SpvCooperativeVectorMatrixLayoutTrainingOptimalNV
7824     Возвращает "TrainingOptimalNV"
7825   Ветка default
7826     Возвращает "Unknown"
```

<a id="sym-1905002"></a>

## SpvComponentTypeToString

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/include/spirv/unified1/spirv.h, строка 7830 · function

```
const char * SpvComponentTypeToString(SpvComponentType value)
```

AST · строки 7830–7865

```
7831 Выбор ветви — switch (value)
7832   Ветка SpvComponentTypeFloat16NV
7833     Возвращает "Float16NV"
7834   Ветка SpvComponentTypeFloat32NV
7835     Возвращает "Float32NV"
7836   Ветка SpvComponentTypeFloat64NV
7837     Возвращает "Float64NV"
7838   Ветка SpvComponentTypeSignedInt8NV
7839     Возвращает "SignedInt8NV"
7840   Ветка SpvComponentTypeSignedInt16NV
7841     Возвращает "SignedInt16NV"
7842   Ветка SpvComponentTypeSignedInt32NV
7843     Возвращает "SignedInt32NV"
7844   Ветка SpvComponentTypeSignedInt64NV
7845     Возвращает "SignedInt64NV"
7846   Ветка SpvComponentTypeUnsignedInt8NV
7847     Возвращает "UnsignedInt8NV"
7848   Ветка SpvComponentTypeUnsignedInt16NV
7849     Возвращает "UnsignedInt16NV"
7850   Ветка SpvComponentTypeUnsignedInt32NV
7851     Возвращает "UnsignedInt32NV"
7852   Ветка SpvComponentTypeUnsignedInt64NV
7853     Возвращает "UnsignedInt64NV"
7854   Ветка SpvComponentTypeSignedInt8PackedNV
7855     Возвращает "SignedInt8PackedNV"
7856   Ветка SpvComponentTypeUnsignedInt8PackedNV
7857     Возвращает "UnsignedInt8PackedNV"
7858   Ветка SpvComponentTypeFloatE4M3NV
7859     Возвращает "FloatE4M3NV"
7860   Ветка SpvComponentTypeFloatE5M2NV
7861     Возвращает "FloatE5M2NV"
7862   Ветка default
7863     Возвращает "Unknown"
```

<a id="sym-1905003"></a>

## SpvOpToString

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/include/spirv/unified1/spirv.h, строка 7867 · function

```
const char * SpvOpToString(SpvOp value)
```

AST · строки 7867–9514

```
7868 Выбор ветви — switch (value)
7869   Ветка SpvOpNop
7870     Возвращает "OpNop"
7871   Ветка SpvOpUndef
7872     Возвращает "OpUndef"
7873   Ветка SpvOpSourceContinued
7874     Возвращает "OpSourceContinued"
7875   Ветка SpvOpSource
7876     Возвращает "OpSource"
7877   Ветка SpvOpSourceExtension
7878     Возвращает "OpSourceExtension"
7879   Ветка SpvOpName
7880     Возвращает "OpName"
7881   Ветка SpvOpMemberName
7882     Возвращает "OpMemberName"
7883   Ветка SpvOpString
7884     Возвращает "OpString"
7885   Ветка SpvOpLine
7886     Возвращает "OpLine"
7887   Ветка SpvOpExtension
7888     Возвращает "OpExtension"
7889   Ветка SpvOpExtInstImport
7890     Возвращает "OpExtInstImport"
7891   Ветка SpvOpExtInst
7892     Возвращает "OpExtInst"
7893   Ветка SpvOpMemoryModel
7894     Возвращает "OpMemoryModel"
7895   Ветка SpvOpEntryPoint
7896     Возвращает "OpEntryPoint"
7897   Ветка SpvOpExecutionMode
7898     Возвращает "OpExecutionMode"
7899   Ветка SpvOpCapability
7900     Возвращает "OpCapability"
7901   Ветка SpvOpTypeVoid
7902     Возвращает "OpTypeVoid"
7903   Ветка SpvOpTypeBool
7904     Возвращает "OpTypeBool"
7905   Ветка SpvOpTypeInt
7906     Возвращает "OpTypeInt"
7907   Ветка SpvOpTypeFloat
7908     Возвращает "OpTypeFloat"
7909   Ветка SpvOpTypeVector
7910     Возвращает "OpTypeVector"
7911   Ветка SpvOpTypeMatrix
7912     Возвращает "OpTypeMatrix"
7913   Ветка SpvOpTypeImage
7914     Возвращает "OpTypeImage"
7915   Ветка SpvOpTypeSampler
7916     Возвращает "OpTypeSampler"
7917   Ветка SpvOpTypeSampledImage
7918     Возвращает "OpTypeSampledImage"
7919   Ветка SpvOpTypeArray
7920     Возвращает "OpTypeArray"
7921   Ветка SpvOpTypeRuntimeArray
7922     Возвращает "OpTypeRuntimeArray"
7923   Ветка SpvOpTypeStruct
7924     Возвращает "OpTypeStruct"
7925   Ветка SpvOpTypeOpaque
7926     Возвращает "OpTypeOpaque"
7927   Ветка SpvOpTypePointer
7928     Возвращает "OpTypePointer"
7929   Ветка SpvOpTypeFunction
7930     Возвращает "OpTypeFunction"
7931   Ветка SpvOpTypeEvent
7932     Возвращает "OpTypeEvent"
7933   Ветка SpvOpTypeDeviceEvent
7934     Возвращает "OpTypeDeviceEvent"
7935   Ветка SpvOpTypeReserveId
7936     Возвращает "OpTypeReserveId"
7937   Ветка SpvOpTypeQueue
7938     Возвращает "OpTypeQueue"
7939   Ветка SpvOpTypePipe
7940     Возвращает "OpTypePipe"
7941   Ветка SpvOpTypeForwardPointer
7942     Возвращает "OpTypeForwardPointer"
7943   Ветка SpvOpConstantTrue
7944     Возвращает "OpConstantTrue"
7945   Ветка SpvOpConstantFalse
7946     Возвращает "OpConstantFalse"
7947   Ветка SpvOpConstant
7948     Возвращает "OpConstant"
7949   Ветка SpvOpConstantComposite
7950     Возвращает "OpConstantComposite"
7951   Ветка SpvOpConstantSampler
7952     Возвращает "OpConstantSampler"
7953   Ветка SpvOpConstantNull
7954     Возвращает "OpConstantNull"
7955   Ветка SpvOpSpecConstantTrue
7956     Возвращает "OpSpecConstantTrue"
7957   Ветка SpvOpSpecConstantFalse
7958     Возвращает "OpSpecConstantFalse"
7959   Ветка SpvOpSpecConstant
7960     Возвращает "OpSpecConstant"
7961   Ветка SpvOpSpecConstantComposite
7962     Возвращает "OpSpecConstantComposite"
7963   Ветка SpvOpSpecConstantOp
7964     Возвращает "OpSpecConstantOp"
7965   Ветка SpvOpFunction
7966     Возвращает "OpFunction"
7967   Ветка SpvOpFunctionParameter
7968     Возвращает "OpFunctionParameter"
7969   Ветка SpvOpFunctionEnd
7970     Возвращает "OpFunctionEnd"
7971   Ветка SpvOpFunctionCall
7972     Возвращает "OpFunctionCall"
7973   Ветка SpvOpVariable
7974     Возвращает "OpVariable"
7975   Ветка SpvOpImageTexelPointer
7976     Возвращает "OpImageTexelPointer"
7977   Ветка SpvOpLoad
7978     Возвращает "OpLoad"
7979   Ветка SpvOpStore
7980     Возвращает "OpStore"
7981   Ветка SpvOpCopyMemory
7982     Возвращает "OpCopyMemory"
7983   Ветка SpvOpCopyMemorySized
7984     Возвращает "OpCopyMemorySized"
7985   Ветка SpvOpAccessChain
7986     Возвращает "OpAccessChain"
7987   Ветка SpvOpInBoundsAccessChain
7988     Возвращает "OpInBoundsAccessChain"
7989   Ветка SpvOpPtrAccessChain
7990     Возвращает "OpPtrAccessChain"
7991   Ветка SpvOpArrayLength
7992     Возвращает "OpArrayLength"
7993   Ветка SpvOpGenericPtrMemSemantics
7994     Возвращает "OpGenericPtrMemSemantics"
7995   Ветка SpvOpInBoundsPtrAccessChain
7996     Возвращает "OpInBoundsPtrAccessChain"
7997   Ветка SpvOpDecorate
7998     Возвращает "OpDecorate"
7999   Ветка SpvOpMemberDecorate
8000     Возвращает "OpMemberDecorate"
8001   Ветка SpvOpDecorationGroup
8002     Возвращает "OpDecorationGroup"
8003   Ветка SpvOpGroupDecorate
8004     Возвращает "OpGroupDecorate"
8005   Ветка SpvOpGroupMemberDecorate
8006     Возвращает "OpGroupMemberDecorate"
8007   Ветка SpvOpVectorExtractDynamic
8008     Возвращает "OpVectorExtractDynamic"
8009   Ветка SpvOpVectorInsertDynamic
8010     Возвращает "OpVectorInsertDynamic"
8011   Ветка SpvOpVectorShuffle
8012     Возвращает "OpVectorShuffle"
8013   Ветка SpvOpCompositeConstruct
8014     Возвращает "OpCompositeConstruct"
8015   Ветка SpvOpCompositeExtract
8016     Возвращает "OpCompositeExtract"
8017   Ветка SpvOpCompositeInsert
8018     Возвращает "OpCompositeInsert"
8019   Ветка SpvOpCopyObject
8020     Возвращает "OpCopyObject"
8021   Ветка SpvOpTranspose
8022     Возвращает "OpTranspose"
8023   Ветка SpvOpSampledImage
8024     Возвращает "OpSampledImage"
8025   Ветка SpvOpImageSampleImplicitLod
8026     Возвращает "OpImageSampleImplicitLod"
8027   Ветка SpvOpImageSampleExplicitLod
8028     Возвращает "OpImageSampleExplicitLod"
8029   Ветка SpvOpImageSampleDrefImplicitLod
8030     Возвращает "OpImageSampleDrefImplicitLod"
8031   Ветка SpvOpImageSampleDrefExplicitLod
8032     Возвращает "OpImageSampleDrefExplicitLod"
8033   Ветка SpvOpImageSampleProjImplicitLod
8034     Возвращает "OpImageSampleProjImplicitLod"
8035   Ветка SpvOpImageSampleProjExplicitLod
8036     Возвращает "OpImageSampleProjExplicitLod"
8037   Ветка SpvOpImageSampleProjDrefImplicitLod
8038     Возвращает "OpImageSampleProjDrefImplicitLod"
8039   Ветка SpvOpImageSampleProjDrefExplicitLod
8040     Возвращает "OpImageSampleProjDrefExplicitLod"
8041   Ветка SpvOpImageFetch
8042     Возвращает "OpImageFetch"
8043   Ветка SpvOpImageGather
8044     Возвращает "OpImageGather"
8045   Ветка SpvOpImageDrefGather
8046     Возвращает "OpImageDrefGather"
8047   Ветка SpvOpImageRead
8048     Возвращает "OpImageRead"
8049   Ветка SpvOpImageWrite
8050     Возвращает "OpImageWrite"
8051   Ветка SpvOpImage
8052     Возвращает "OpImage"
8053   Ветка SpvOpImageQueryFormat
8054     Возвращает "OpImageQueryFormat"
8055   Ветка SpvOpImageQueryOrder
8056     Возвращает "OpImageQueryOrder"
8057   Ветка SpvOpImageQuerySizeLod
8058     Возвращает "OpImageQuerySizeLod"
8059   Ветка SpvOpImageQuerySize
8060     Возвращает "OpImageQuerySize"
8061   Ветка SpvOpImageQueryLod
8062     Возвращает "OpImageQueryLod"
8063   Ветка SpvOpImageQueryLevels
8064     Возвращает "OpImageQueryLevels"
8065   Ветка SpvOpImageQuerySamples
8066     Возвращает "OpImageQuerySamples"
8067   Ветка SpvOpConvertFToU
8068     Возвращает "OpConvertFToU"
8069   Ветка SpvOpConvertFToS
8070     Возвращает "OpConvertFToS"
8071   Ветка SpvOpConvertSToF
8072     Возвращает "OpConvertSToF"
8073   Ветка SpvOpConvertUToF
8074     Возвращает "OpConvertUToF"
8075   Ветка SpvOpUConvert
8076     Возвращает "OpUConvert"
8077   Ветка SpvOpSConvert
8078     Возвращает "OpSConvert"
8079   Ветка SpvOpFConvert
8080     Возвращает "OpFConvert"
8081   Ветка SpvOpQuantizeToF16
8082     Возвращает "OpQuantizeToF16"
8083   Ветка SpvOpConvertPtrToU
8084     Возвращает "OpConvertPtrToU"
8085   Ветка SpvOpSatConvertSToU
8086     Возвращает "OpSatConvertSToU"
8087   Ветка SpvOpSatConvertUToS
8088     Возвращает "OpSatConvertUToS"
8089   Ветка SpvOpConvertUToPtr
8090     Возвращает "OpConvertUToPtr"
8091   Ветка SpvOpPtrCastToGeneric
8092     Возвращает "OpPtrCastToGeneric"
8093   Ветка SpvOpGenericCastToPtr
8094     Возвращает "OpGenericCastToPtr"
8095   Ветка SpvOpGenericCastToPtrExplicit
8096     Возвращает "OpGenericCastToPtrExplicit"
8097   Ветка SpvOpBitcast
8098     Возвращает "OpBitcast"
8099   Ветка SpvOpSNegate
8100     Возвращает "OpSNegate"
8101   Ветка SpvOpFNegate
8102     Возвращает "OpFNegate"
8103   Ветка SpvOpIAdd
8104     Возвращает "OpIAdd"
8105   Ветка SpvOpFAdd
8106     Возвращает "OpFAdd"
8107   Ветка SpvOpISub
8108     Возвращает "OpISub"
8109   Ветка SpvOpFSub
8110     Возвращает "OpFSub"
8111   Ветка SpvOpIMul
8112     Возвращает "OpIMul"
8113   Ветка SpvOpFMul
8114     Возвращает "OpFMul"
8115   Ветка SpvOpUDiv
8116     Возвращает "OpUDiv"
8117   Ветка SpvOpSDiv
8118     Возвращает "OpSDiv"
8119   Ветка SpvOpFDiv
8120     Возвращает "OpFDiv"
8121   Ветка SpvOpUMod
8122     Возвращает "OpUMod"
8123   Ветка SpvOpSRem
8124     Возвращает "OpSRem"
8125   Ветка SpvOpSMod
8126     Возвращает "OpSMod"
8127   Ветка SpvOpFRem
8128     Возвращает "OpFRem"
8129   Ветка SpvOpFMod
8130     Возвращает "OpFMod"
8131   Ветка SpvOpVectorTimesScalar
8132     Возвращает "OpVectorTimesScalar"
8133   Ветка SpvOpMatrixTimesScalar
8134     Возвращает "OpMatrixTimesScalar"
8135   Ветка SpvOpVectorTimesMatrix
8136     Возвращает "OpVectorTimesMatrix"
8137   Ветка SpvOpMatrixTimesVector
8138     Возвращает "OpMatrixTimesVector"
8139   Ветка SpvOpMatrixTimesMatrix
8140     Возвращает "OpMatrixTimesMatrix"
8141   Ветка SpvOpOuterProduct
8142     Возвращает "OpOuterProduct"
8143   Ветка SpvOpDot
8144     Возвращает "OpDot"
8145   Ветка SpvOpIAddCarry
8146     Возвращает "OpIAddCarry"
8147   Ветка SpvOpISubBorrow
8148     Возвращает "OpISubBorrow"
8149   Ветка SpvOpUMulExtended
8150     Возвращает "OpUMulExtended"
8151   Ветка SpvOpSMulExtended
8152     Возвращает "OpSMulExtended"
8153   Ветка SpvOpAny
8154     Возвращает "OpAny"
8155   Ветка SpvOpAll
8156     Возвращает "OpAll"
8157   Ветка SpvOpIsNan
8158     Возвращает "OpIsNan"
8159   Ветка SpvOpIsInf
8160     Возвращает "OpIsInf"
8161   Ветка SpvOpIsFinite
8162     Возвращает "OpIsFinite"
8163   Ветка SpvOpIsNormal
8164     Возвращает "OpIsNormal"
8165   Ветка SpvOpSignBitSet
8166     Возвращает "OpSignBitSet"
8167   Ветка SpvOpLessOrGreater
8168     Возвращает "OpLessOrGreater"
8169   Ветка SpvOpOrdered
8170     Возвращает "OpOrdered"
8171   Ветка SpvOpUnordered
8172     Возвращает "OpUnordered"
8173   Ветка SpvOpLogicalEqual
8174     Возвращает "OpLogicalEqual"
8175   Ветка SpvOpLogicalNotEqual
8176     Возвращает "OpLogicalNotEqual"
8177   Ветка SpvOpLogicalOr
8178     Возвращает "OpLogicalOr"
8179   Ветка SpvOpLogicalAnd
8180     Возвращает "OpLogicalAnd"
8181   Ветка SpvOpLogicalNot
8182     Возвращает "OpLogicalNot"
8183   Ветка SpvOpSelect
8184     Возвращает "OpSelect"
8185   Ветка SpvOpIEqual
8186     Возвращает "OpIEqual"
8187   Ветка SpvOpINotEqual
8188     Возвращает "OpINotEqual"
8189   Ветка SpvOpUGreaterThan
8190     Возвращает "OpUGreaterThan"
8191   Ветка SpvOpSGreaterThan
8192     Возвращает "OpSGreaterThan"
8193   Ветка SpvOpUGreaterThanEqual
8194     Возвращает "OpUGreaterThanEqual"
8195   Ветка SpvOpSGreaterThanEqual
8196     Возвращает "OpSGreaterThanEqual"
8197   Ветка SpvOpULessThan
8198     Возвращает "OpULessThan"
8199   Ветка SpvOpSLessThan
8200     Возвращает "OpSLessThan"
8201   Ветка SpvOpULessThanEqual
8202     Возвращает "OpULessThanEqual"
8203   Ветка SpvOpSLessThanEqual
8204     Возвращает "OpSLessThanEqual"
8205   Ветка SpvOpFOrdEqual
8206     Возвращает "OpFOrdEqual"
8207   Ветка SpvOpFUnordEqual
8208     Возвращает "OpFUnordEqual"
8209   Ветка SpvOpFOrdNotEqual
8210     Возвращает "OpFOrdNotEqual"
8211   Ветка SpvOpFUnordNotEqual
8212     Возвращает "OpFUnordNotEqual"
8213   Ветка SpvOpFOrdLessThan
8214     Возвращает "OpFOrdLessThan"
8215   Ветка SpvOpFUnordLessThan
8216     Возвращает "OpFUnordLessThan"
8217   Ветка SpvOpFOrdGreaterThan
8218     Возвращает "OpFOrdGreaterThan"
8219   Ветка SpvOpFUnordGreaterThan
8220     Возвращает "OpFUnordGreaterThan"
8221   Ветка SpvOpFOrdLessThanEqual
8222     Возвращает "OpFOrdLessThanEqual"
8223   Ветка SpvOpFUnordLessThanEqual
8224     Возвращает "OpFUnordLessThanEqual"
8225   Ветка SpvOpFOrdGreaterThanEqual
8226     Возвращает "OpFOrdGreaterThanEqual"
8227   Ветка SpvOpFUnordGreaterThanEqual
8228     Возвращает "OpFUnordGreaterThanEqual"
8229   Ветка SpvOpShiftRightLogical
8230     Возвращает "OpShiftRightLogical"
8231   Ветка SpvOpShiftRightArithmetic
8232     Возвращает "OpShiftRightArithmetic"
8233   Ветка SpvOpShiftLeftLogical
8234     Возвращает "OpShiftLeftLogical"
8235   Ветка SpvOpBitwiseOr
8236     Возвращает "OpBitwiseOr"
8237   Ветка SpvOpBitwiseXor
8238     Возвращает "OpBitwiseXor"
8239   Ветка SpvOpBitwiseAnd
8240     Возвращает "OpBitwiseAnd"
8241   Ветка SpvOpNot
8242     Возвращает "OpNot"
8243   Ветка SpvOpBitFieldInsert
8244     Возвращает "OpBitFieldInsert"
8245   Ветка SpvOpBitFieldSExtract
8246     Возвращает "OpBitFieldSExtract"
8247   Ветка SpvOpBitFieldUExtract
8248     Возвращает "OpBitFieldUExtract"
8249   Ветка SpvOpBitReverse
8250     Возвращает "OpBitReverse"
8251   Ветка SpvOpBitCount
8252     Возвращает "OpBitCount"
8253   Ветка SpvOpDPdx
8254     Возвращает "OpDPdx"
8255   Ветка SpvOpDPdy
8256     Возвращает "OpDPdy"
8257   Ветка SpvOpFwidth
8258     Возвращает "OpFwidth"
8259   Ветка SpvOpDPdxFine
8260     Возвращает "OpDPdxFine"
8261   Ветка SpvOpDPdyFine
8262     Возвращает "OpDPdyFine"
8263   Ветка SpvOpFwidthFine
8264     Возвращает "OpFwidthFine"
8265   Ветка SpvOpDPdxCoarse
8266     Возвращает "OpDPdxCoarse"
8267   Ветка SpvOpDPdyCoarse
8268     Возвращает "OpDPdyCoarse"
8269   Ветка SpvOpFwidthCoarse
8270     Возвращает "OpFwidthCoarse"
8271   Ветка SpvOpEmitVertex
8272     Возвращает "OpEmitVertex"
8273   Ветка SpvOpEndPrimitive
8274     Возвращает "OpEndPrimitive"
8275   Ветка SpvOpEmitStreamVertex
8276     Возвращает "OpEmitStreamVertex"
8277   Ветка SpvOpEndStreamPrimitive
8278     Возвращает "OpEndStreamPrimitive"
8279   Ветка SpvOpControlBarrier
8280     Возвращает "OpControlBarrier"
8281   Ветка SpvOpMemoryBarrier
8282     Возвращает "OpMemoryBarrier"
8283   Ветка SpvOpAtomicLoad
8284     Возвращает "OpAtomicLoad"
8285   Ветка SpvOpAtomicStore
8286     Возвращает "OpAtomicStore"
8287   Ветка SpvOpAtomicExchange
8288     Возвращает "OpAtomicExchange"
8289   Ветка SpvOpAtomicCompareExchange
8290     Возвращает "OpAtomicCompareExchange"
8291   Ветка SpvOpAtomicCompareExchangeWeak
8292     Возвращает "OpAtomicCompareExchangeWeak"
8293   Ветка SpvOpAtomicIIncrement
8294     Возвращает "OpAtomicIIncrement"
8295   Ветка SpvOpAtomicIDecrement
8296     Возвращает "OpAtomicIDecrement"
8297   Ветка SpvOpAtomicIAdd
8298     Возвращает "OpAtomicIAdd"
8299   Ветка SpvOpAtomicISub
8300     Возвращает "OpAtomicISub"
8301   Ветка SpvOpAtomicSMin
8302     Возвращает "OpAtomicSMin"
8303   Ветка SpvOpAtomicUMin
8304     Возвращает "OpAtomicUMin"
8305   Ветка SpvOpAtomicSMax
8306     Возвращает "OpAtomicSMax"
8307   Ветка SpvOpAtomicUMax
8308     Возвращает "OpAtomicUMax"
8309   Ветка SpvOpAtomicAnd
8310     Возвращает "OpAtomicAnd"
8311   Ветка SpvOpAtomicOr
8312     Возвращает "OpAtomicOr"
8313   Ветка SpvOpAtomicXor
8314     Возвращает "OpAtomicXor"
8315   Ветка SpvOpPhi
8316     Возвращает "OpPhi"
8317   Ветка SpvOpLoopMerge
8318     Возвращает "OpLoopMerge"
8319   Ветка SpvOpSelectionMerge
8320     Возвращает "OpSelectionMerge"
8321   Ветка SpvOpLabel
8322     Возвращает "OpLabel"
8323   Ветка SpvOpBranch
8324     Возвращает "OpBranch"
8325   Ветка SpvOpBranchConditional
8326     Возвращает "OpBranchConditional"
8327   Ветка SpvOpSwitch
8328     Возвращает "OpSwitch"
8329   Ветка SpvOpKill
8330     Возвращает "OpKill"
8331   Ветка SpvOpReturn
8332     Возвращает "OpReturn"
8333   Ветка SpvOpReturnValue
8334     Возвращает "OpReturnValue"
8335   Ветка SpvOpUnreachable
8336     Возвращает "OpUnreachable"
8337   Ветка SpvOpLifetimeStart
8338     Возвращает "OpLifetimeStart"
8339   Ветка SpvOpLifetimeStop
8340     Возвращает "OpLifetimeStop"
8341   Ветка SpvOpGroupAsyncCopy
8342     Возвращает "OpGroupAsyncCopy"
8343   Ветка SpvOpGroupWaitEvents
8344     Возвращает "OpGroupWaitEvents"
8345   Ветка SpvOpGroupAll
8346     Возвращает "OpGroupAll"
8347   Ветка SpvOpGroupAny
8348     Возвращает "OpGroupAny"
8349   Ветка SpvOpGroupBroadcast
8350     Возвращает "OpGroupBroadcast"
8351   Ветка SpvOpGroupIAdd
8352     Возвращает "OpGroupIAdd"
8353   Ветка SpvOpGroupFAdd
8354     Возвращает "OpGroupFAdd"
8355   Ветка SpvOpGroupFMin
8356     Возвращает "OpGroupFMin"
8357   Ветка SpvOpGroupUMin
8358     Возвращает "OpGroupUMin"
8359   Ветка SpvOpGroupSMin
8360     Возвращает "OpGroupSMin"
8361   Ветка SpvOpGroupFMax
8362     Возвращает "OpGroupFMax"
8363   Ветка SpvOpGroupUMax
8364     Возвращает "OpGroupUMax"
8365   Ветка SpvOpGroupSMax
8366     Возвращает "OpGroupSMax"
8367   Ветка SpvOpReadPipe
8368     Возвращает "OpReadPipe"
8369   Ветка SpvOpWritePipe
8370     Возвращает "OpWritePipe"
8371   Ветка SpvOpReservedReadPipe
8372     Возвращает "OpReservedReadPipe"
8373   Ветка SpvOpReservedWritePipe
8374     Возвращает "OpReservedWritePipe"
8375   Ветка SpvOpReserveReadPipePackets
8376     Возвращает "OpReserveReadPipePackets"
8377   Ветка SpvOpReserveWritePipePackets
8378     Возвращает "OpReserveWritePipePackets"
8379   Ветка SpvOpCommitReadPipe
8380     Возвращает "OpCommitReadPipe"
8381   Ветка SpvOpCommitWritePipe
8382     Возвращает "OpCommitWritePipe"
8383   Ветка SpvOpIsValidReserveId
8384     Возвращает "OpIsValidReserveId"
8385   Ветка SpvOpGetNumPipePackets
8386     Возвращает "OpGetNumPipePackets"
8387   Ветка SpvOpGetMaxPipePackets
8388     Возвращает "OpGetMaxPipePackets"
8389   Ветка SpvOpGroupReserveReadPipePackets
8390     Возвращает "OpGroupReserveReadPipePackets"
8391   Ветка SpvOpGroupReserveWritePipePackets
8392     Возвращает "OpGroupReserveWritePipePackets"
8393   Ветка SpvOpGroupCommitReadPipe
8394     Возвращает "OpGroupCommitReadPipe"
8395   Ветка SpvOpGroupCommitWritePipe
8396     Возвращает "OpGroupCommitWritePipe"
8397   Ветка SpvOpEnqueueMarker
8398     Возвращает "OpEnqueueMarker"
8399   Ветка SpvOpEnqueueKernel
8400     Возвращает "OpEnqueueKernel"
8401   Ветка SpvOpGetKernelNDrangeSubGroupCount
8402     Возвращает "OpGetKernelNDrangeSubGroupCount"
8403   Ветка SpvOpGetKernelNDrangeMaxSubGroupSize
8404     Возвращает "OpGetKernelNDrangeMaxSubGroupSize"
8405   Ветка SpvOpGetKernelWorkGroupSize
8406     Возвращает "OpGetKernelWorkGroupSize"
8407   Ветка SpvOpGetKernelPreferredWorkGroupSizeMultiple
8408     Возвращает "OpGetKernelPreferredWorkGroupSizeMultiple"
8409   Ветка SpvOpRetainEvent
8410     Возвращает "OpRetainEvent"
8411   Ветка SpvOpReleaseEvent
8412     Возвращает "OpReleaseEvent"
8413   Ветка SpvOpCreateUserEvent
8414     Возвращает "OpCreateUserEvent"
8415   Ветка SpvOpIsValidEvent
8416     Возвращает "OpIsValidEvent"
8417   Ветка SpvOpSetUserEventStatus
8418     Возвращает "OpSetUserEventStatus"
8419   Ветка SpvOpCaptureEventProfilingInfo
8420     Возвращает "OpCaptureEventProfilingInfo"
8421   Ветка SpvOpGetDefaultQueue
8422     Возвращает "OpGetDefaultQueue"
8423   Ветка SpvOpBuildNDRange
8424     Возвращает "OpBuildNDRange"
8425   Ветка SpvOpImageSparseSampleImplicitLod
8426     Возвращает "OpImageSparseSampleImplicitLod"
8427   Ветка SpvOpImageSparseSampleExplicitLod
8428     Возвращает "OpImageSparseSampleExplicitLod"
8429   Ветка SpvOpImageSparseSampleDrefImplicitLod
8430     Возвращает "OpImageSparseSampleDrefImplicitLod"
8431   Ветка SpvOpImageSparseSampleDrefExplicitLod
8432     Возвращает "OpImageSparseSampleDrefExplicitLod"
8433   Ветка SpvOpImageSparseSampleProjImplicitLod
8434     Возвращает "OpImageSparseSampleProjImplicitLod"
8435   Ветка SpvOpImageSparseSampleProjExplicitLod
8436     Возвращает "OpImageSparseSampleProjExplicitLod"
8437   Ветка SpvOpImageSparseSampleProjDrefImplicitLod
8438     Возвращает "OpImageSparseSampleProjDrefImplicitLod"
8439   Ветка SpvOpImageSparseSampleProjDrefExplicitLod
8440     Возвращает "OpImageSparseSampleProjDrefExplicitLod"
8441   Ветка SpvOpImageSparseFetch
8442     Возвращает "OpImageSparseFetch"
8443   Ветка SpvOpImageSparseGather
8444     Возвращает "OpImageSparseGather"
8445   Ветка SpvOpImageSparseDrefGather
8446     Возвращает "OpImageSparseDrefGather"
8447   Ветка SpvOpImageSparseTexelsResident
8448     Возвращает "OpImageSparseTexelsResident"
8449   Ветка SpvOpNoLine
8450     Возвращает "OpNoLine"
8451   Ветка SpvOpAtomicFlagTestAndSet
8452     Возвращает "OpAtomicFlagTestAndSet"
8453   Ветка SpvOpAtomicFlagClear
8454     Возвращает "OpAtomicFlagClear"
8455   Ветка SpvOpImageSparseRead
8456     Возвращает "OpImageSparseRead"
8457   Ветка SpvOpSizeOf
8458     Возвращает "OpSizeOf"
8459   Ветка SpvOpTypePipeStorage
8460     Возвращает "OpTypePipeStorage"
8461   Ветка SpvOpConstantPipeStorage
8462     Возвращает "OpConstantPipeStorage"
8463   Ветка SpvOpCreatePipeFromPipeStorage
8464     Возвращает "OpCreatePipeFromPipeStorage"
8465   Ветка SpvOpGetKernelLocalSizeForSubgroupCount
8466     Возвращает "OpGetKernelLocalSizeForSubgroupCount"
8467   Ветка SpvOpGetKernelMaxNumSubgroups
8468     Возвращает "OpGetKernelMaxNumSubgroups"
8469   Ветка SpvOpTypeNamedBarrier
8470     Возвращает "OpTypeNamedBarrier"
8471   Ветка SpvOpNamedBarrierInitialize
8472     Возвращает "OpNamedBarrierInitialize"
8473   Ветка SpvOpMemoryNamedBarrier
8474     Возвращает "OpMemoryNamedBarrier"
8475   Ветка SpvOpModuleProcessed
8476     Возвращает "OpModuleProcessed"
8477   Ветка SpvOpExecutionModeId
8478     Возвращает "OpExecutionModeId"
8479   Ветка SpvOpDecorateId
8480     Возвращает "OpDecorateId"
8481   Ветка SpvOpGroupNonUniformElect
8482     Возвращает "OpGroupNonUniformElect"
8483   Ветка SpvOpGroupNonUniformAll
8484     Возвращает "OpGroupNonUniformAll"
8485   Ветка SpvOpGroupNonUniformAny
8486     Возвращает "OpGroupNonUniformAny"
8487   Ветка SpvOpGroupNonUniformAllEqual
8488     Возвращает "OpGroupNonUniformAllEqual"
8489   Ветка SpvOpGroupNonUniformBroadcast
8490     Возвращает "OpGroupNonUniformBroadcast"
8491   Ветка SpvOpGroupNonUniformBroadcastFirst
8492     Возвращает "OpGroupNonUniformBroadcastFirst"
8493   Ветка SpvOpGroupNonUniformBallot
8494     Возвращает "OpGroupNonUniformBallot"
8495   Ветка SpvOpGroupNonUniformInverseBallot
8496     Возвращает "OpGroupNonUniformInverseBallot"
8497   Ветка SpvOpGroupNonUniformBallotBitExtract
8498     Возвращает "OpGroupNonUniformBallotBitExtract"
8499   Ветка SpvOpGroupNonUniformBallotBitCount
8500     Возвращает "OpGroupNonUniformBallotBitCount"
8501   Ветка SpvOpGroupNonUniformBallotFindLSB
8502     Возвращает "OpGroupNonUniformBallotFindLSB"
8503   Ветка SpvOpGroupNonUniformBallotFindMSB
8504     Возвращает "OpGroupNonUniformBallotFindMSB"
8505   Ветка SpvOpGroupNonUniformShuffle
8506     Возвращает "OpGroupNonUniformShuffle"
8507   Ветка SpvOpGroupNonUniformShuffleXor
8508     Возвращает "OpGroupNonUniformShuffleXor"
8509   Ветка SpvOpGroupNonUniformShuffleUp
8510     Возвращает "OpGroupNonUniformShuffleUp"
8511   Ветка SpvOpGroupNonUniformShuffleDown
8512     Возвращает "OpGroupNonUniformShuffleDown"
8513   Ветка SpvOpGroupNonUniformIAdd
8514     Возвращает "OpGroupNonUniformIAdd"
8515   Ветка SpvOpGroupNonUniformFAdd
8516     Возвращает "OpGroupNonUniformFAdd"
8517   Ветка SpvOpGroupNonUniformIMul
8518     Возвращает "OpGroupNonUniformIMul"
8519   Ветка SpvOpGroupNonUniformFMul
8520     Возвращает "OpGroupNonUniformFMul"
8521   Ветка SpvOpGroupNonUniformSMin
8522     Возвращает "OpGroupNonUniformSMin"
8523   Ветка SpvOpGroupNonUniformUMin
8524     Возвращает "OpGroupNonUniformUMin"
8525   Ветка SpvOpGroupNonUniformFMin
8526     Возвращает "OpGroupNonUniformFMin"
8527   Ветка SpvOpGroupNonUniformSMax
8528     Возвращает "OpGroupNonUniformSMax"
8529   Ветка SpvOpGroupNonUniformUMax
8530     Возвращает "OpGroupNonUniformUMax"
8531   Ветка SpvOpGroupNonUniformFMax
8532     Возвращает "OpGroupNonUniformFMax"
8533   Ветка SpvOpGroupNonUniformBitwiseAnd
8534     Возвращает "OpGroupNonUniformBitwiseAnd"
8535   Ветка SpvOpGroupNonUniformBitwiseOr
8536     Возвращает "OpGroupNonUniformBitwiseOr"
8537   Ветка SpvOpGroupNonUniformBitwiseXor
8538     Возвращает "OpGroupNonUniformBitwiseXor"
8539   Ветка SpvOpGroupNonUniformLogicalAnd
8540     Возвращает "OpGroupNonUniformLogicalAnd"
8541   Ветка SpvOpGroupNonUniformLogicalOr
8542     Возвращает "OpGroupNonUniformLogicalOr"
8543   Ветка SpvOpGroupNonUniformLogicalXor
8544     Возвращает "OpGroupNonUniformLogicalXor"
8545   Ветка SpvOpGroupNonUniformQuadBroadcast
8546     Возвращает "OpGroupNonUniformQuadBroadcast"
8547   Ветка SpvOpGroupNonUniformQuadSwap
8548     Возвращает "OpGroupNonUniformQuadSwap"
8549   Ветка SpvOpCopyLogical
8550     Возвращает "OpCopyLogical"
8551   Ветка SpvOpPtrEqual
8552     Возвращает "OpPtrEqual"
8553   Ветка SpvOpPtrNotEqual
8554     Возвращает "OpPtrNotEqual"
8555   Ветка SpvOpPtrDiff
8556     Возвращает "OpPtrDiff"
8557   Ветка SpvOpColorAttachmentReadEXT
8558     Возвращает "OpColorAttachmentReadEXT"
8559   Ветка SpvOpDepthAttachmentReadEXT
8560     Возвращает "OpDepthAttachmentReadEXT"
8561   Ветка SpvOpStencilAttachmentReadEXT
8562     Возвращает "OpStencilAttachmentReadEXT"
8563   Ветка SpvOpTypeTensorARM
8564     Возвращает "OpTypeTensorARM"
8565   Ветка SpvOpTensorReadARM
8566     Возвращает "OpTensorReadARM"
8567   Ветка SpvOpTensorWriteARM
8568     Возвращает "OpTensorWriteARM"
8569   Ветка SpvOpTensorQuerySizeARM
8570     Возвращает "OpTensorQuerySizeARM"
8571   Ветка SpvOpGraphConstantARM
8572     Возвращает "OpGraphConstantARM"
8573   Ветка SpvOpGraphEntryPointARM
8574     Возвращает "OpGraphEntryPointARM"
8575   Ветка SpvOpGraphARM
8576     Возвращает "OpGraphARM"
8577   Ветка SpvOpGraphInputARM
8578     Возвращает "OpGraphInputARM"
8579   Ветка SpvOpGraphSetOutputARM
8580     Возвращает "OpGraphSetOutputARM"
8581   Ветка SpvOpGraphEndARM
8582     Возвращает "OpGraphEndARM"
8583   Ветка SpvOpTypeGraphARM
8584     Возвращает "OpTypeGraphARM"
8585   Ветка SpvOpTerminateInvocation
8586     Возвращает "OpTerminateInvocation"
8587   Ветка SpvOpTypeUntypedPointerKHR
8588     Возвращает "OpTypeUntypedPointerKHR"
8589   Ветка SpvOpUntypedVariableKHR
8590     Возвращает "OpUntypedVariableKHR"
8591   Ветка SpvOpUntypedAccessChainKHR
8592     Возвращает "OpUntypedAccessChainKHR"
8593   Ветка SpvOpUntypedInBoundsAccessChainKHR
8594     Возвращает "OpUntypedInBoundsAccessChainKHR"
8595   Ветка SpvOpSubgroupBallotKHR
8596     Возвращает "OpSubgroupBallotKHR"
8597   Ветка SpvOpSubgroupFirstInvocationKHR
8598     Возвращает "OpSubgroupFirstInvocationKHR"
8599   Ветка SpvOpUntypedPtrAccessChainKHR
8600     Возвращает "OpUntypedPtrAccessChainKHR"
8601   Ветка SpvOpUntypedInBoundsPtrAccessChainKHR
8602     Возвращает "OpUntypedInBoundsPtrAccessChainKHR"
8603   Ветка SpvOpUntypedArrayLengthKHR
8604     Возвращает "OpUntypedArrayLengthKHR"
8605   Ветка SpvOpUntypedPrefetchKHR
8606     Возвращает "OpUntypedPrefetchKHR"
8607   Ветка SpvOpSubgroupAllKHR
8608     Возвращает "OpSubgroupAllKHR"
8609   Ветка SpvOpSubgroupAnyKHR
8610     Возвращает "OpSubgroupAnyKHR"
8611   Ветка SpvOpSubgroupAllEqualKHR
8612     Возвращает "OpSubgroupAllEqualKHR"
8613   Ветка SpvOpGroupNonUniformRotateKHR
8614     Возвращает "OpGroupNonUniformRotateKHR"
8615   Ветка SpvOpSubgroupReadInvocationKHR
8616     Возвращает "OpSubgroupReadInvocationKHR"
8617   Ветка SpvOpExtInstWithForwardRefsKHR
8618     Возвращает "OpExtInstWithForwardRefsKHR"
8619   Ветка SpvOpUntypedGroupAsyncCopyKHR
8620     Возвращает "OpUntypedGroupAsyncCopyKHR"
8621   Ветка SpvOpTraceRayKHR
8622     Возвращает "OpTraceRayKHR"
8623   Ветка SpvOpExecuteCallableKHR
8624     Возвращает "OpExecuteCallableKHR"
8625   Ветка SpvOpConvertUToAccelerationStructureKHR
8626     Возвращает "OpConvertUToAccelerationStructureKHR"
8627   Ветка SpvOpIgnoreIntersectionKHR
8628     Возвращает "OpIgnoreIntersectionKHR"
8629   Ветка SpvOpTerminateRayKHR
8630     Возвращает "OpTerminateRayKHR"
8631   Ветка SpvOpSDot
8632     Возвращает "OpSDot"
8633   Ветка SpvOpUDot
8634     Возвращает "OpUDot"
8635   Ветка SpvOpSUDot
8636     Возвращает "OpSUDot"
8637   Ветка SpvOpSDotAccSat
8638     Возвращает "OpSDotAccSat"
8639   Ветка SpvOpUDotAccSat
8640     Возвращает "OpUDotAccSat"
8641   Ветка SpvOpSUDotAccSat
8642     Возвращает "OpSUDotAccSat"
8643   Ветка SpvOpTypeCooperativeMatrixKHR
8644     Возвращает "OpTypeCooperativeMatrixKHR"
8645   Ветка SpvOpCooperativeMatrixLoadKHR
8646     Возвращает "OpCooperativeMatrixLoadKHR"
8647   Ветка SpvOpCooperativeMatrixStoreKHR
8648     Возвращает "OpCooperativeMatrixStoreKHR"
8649   Ветка SpvOpCooperativeMatrixMulAddKHR
8650     Возвращает "OpCooperativeMatrixMulAddKHR"
8651   Ветка SpvOpCooperativeMatrixLengthKHR
8652     Возвращает "OpCooperativeMatrixLengthKHR"
8653   Ветка SpvOpConstantCompositeReplicateEXT
8654     Возвращает "OpConstantCompositeReplicateEXT"
8655   Ветка SpvOpSpecConstantCompositeReplicateEXT
8656     Возвращает "OpSpecConstantCompositeReplicateEXT"
8657   Ветка SpvOpCompositeConstructReplicateEXT
8658     Возвращает "OpCompositeConstructReplicateEXT"
8659   Ветка SpvOpTypeRayQueryKHR
8660     Возвращает "OpTypeRayQueryKHR"
8661   Ветка SpvOpRayQueryInitializeKHR
8662     Возвращает "OpRayQueryInitializeKHR"
8663   Ветка SpvOpRayQueryTerminateKHR
8664     Возвращает "OpRayQueryTerminateKHR"
8665   Ветка SpvOpRayQueryGenerateIntersectionKHR
8666     Возвращает "OpRayQueryGenerateIntersectionKHR"
8667   Ветка SpvOpRayQueryConfirmIntersectionKHR
8668     Возвращает "OpRayQueryConfirmIntersectionKHR"
8669   Ветка SpvOpRayQueryProceedKHR
8670     Возвращает "OpRayQueryProceedKHR"
8671   Ветка SpvOpRayQueryGetIntersectionTypeKHR
8672     Возвращает "OpRayQueryGetIntersectionTypeKHR"
8673   Ветка SpvOpImageSampleWeightedQCOM
8674     Возвращает "OpImageSampleWeightedQCOM"
8675   Ветка SpvOpImageBoxFilterQCOM
8676     Возвращает "OpImageBoxFilterQCOM"
8677   Ветка SpvOpImageBlockMatchSSDQCOM
8678     Возвращает "OpImageBlockMatchSSDQCOM"
8679   Ветка SpvOpImageBlockMatchSADQCOM
8680     Возвращает "OpImageBlockMatchSADQCOM"
8681   Ветка SpvOpBitCastArrayQCOM
8682     Возвращает "OpBitCastArrayQCOM"
8683   Ветка SpvOpImageBlockMatchWindowSSDQCOM
8684     Возвращает "OpImageBlockMatchWindowSSDQCOM"
8685   Ветка SpvOpImageBlockMatchWindowSADQCOM
8686     Возвращает "OpImageBlockMatchWindowSADQCOM"
8687   Ветка SpvOpImageBlockMatchGatherSSDQCOM
8688     Возвращает "OpImageBlockMatchGatherSSDQCOM"
8689   Ветка SpvOpImageBlockMatchGatherSADQCOM
8690     Возвращает "OpImageBlockMatchGatherSADQCOM"
8691   Ветка SpvOpCompositeConstructCoopMatQCOM
8692     Возвращает "OpCompositeConstructCoopMatQCOM"
8693   Ветка SpvOpCompositeExtractCoopMatQCOM
8694     Возвращает "OpCompositeExtractCoopMatQCOM"
8695   Ветка SpvOpExtractSubArrayQCOM
8696     Возвращает "OpExtractSubArrayQCOM"
8697   Ветка SpvOpGroupIAddNonUniformAMD
8698     Возвращает "OpGroupIAddNonUniformAMD"
8699   Ветка SpvOpGroupFAddNonUniformAMD
8700     Возвращает "OpGroupFAddNonUniformAMD"
8701   Ветка SpvOpGroupFMinNonUniformAMD
8702     Возвращает "OpGroupFMinNonUniformAMD"
8703   Ветка SpvOpGroupUMinNonUniformAMD
8704     Возвращает "OpGroupUMinNonUniformAMD"
8705   Ветка SpvOpGroupSMinNonUniformAMD
8706     Возвращает "OpGroupSMinNonUniformAMD"
8707   Ветка SpvOpGroupFMaxNonUniformAMD
8708     Возвращает "OpGroupFMaxNonUniformAMD"
8709   Ветка SpvOpGroupUMaxNonUniformAMD
8710     Возвращает "OpGroupUMaxNonUniformAMD"
8711   Ветка SpvOpGroupSMaxNonUniformAMD
8712     Возвращает "OpGroupSMaxNonUniformAMD"
8713   Ветка SpvOpFragmentMaskFetchAMD
8714     Возвращает "OpFragmentMaskFetchAMD"
8715   Ветка SpvOpFragmentFetchAMD
8716     Возвращает "OpFragmentFetchAMD"
8717   Ветка SpvOpReadClockKHR
8718     Возвращает "OpReadClockKHR"
8719   Ветка SpvOpAllocateNodePayloadsAMDX
8720     Возвращает "OpAllocateNodePayloadsAMDX"
8721   Ветка SpvOpEnqueueNodePayloadsAMDX
8722     Возвращает "OpEnqueueNodePayloadsAMDX"
8723   Ветка SpvOpTypeNodePayloadArrayAMDX
8724     Возвращает "OpTypeNodePayloadArrayAMDX"
8725   Ветка SpvOpFinishWritingNodePayloadAMDX
8726     Возвращает "OpFinishWritingNodePayloadAMDX"
8727   Ветка SpvOpNodePayloadArrayLengthAMDX
8728     Возвращает "OpNodePayloadArrayLengthAMDX"
8729   Ветка SpvOpIsNodePayloadValidAMDX
8730     Возвращает "OpIsNodePayloadValidAMDX"
8731   Ветка SpvOpConstantStringAMDX
8732     Возвращает "OpConstantStringAMDX"
8733   Ветка SpvOpSpecConstantStringAMDX
8734     Возвращает "OpSpecConstantStringAMDX"
8735   Ветка SpvOpGroupNonUniformQuadAllKHR
8736     Возвращает "OpGroupNonUniformQuadAllKHR"
8737   Ветка SpvOpGroupNonUniformQuadAnyKHR
8738     Возвращает "OpGroupNonUniformQuadAnyKHR"
8739   Ветка SpvOpHitObjectRecordHitMotionNV
8740     Возвращает "OpHitObjectRecordHitMotionNV"
8741   Ветка SpvOpHitObjectRecordHitWithIndexMotionNV
8742     Возвращает "OpHitObjectRecordHitWithIndexMotionNV"
8743   Ветка SpvOpHitObjectRecordMissMotionNV
8744     Возвращает "OpHitObjectRecordMissMotionNV"
8745   Ветка SpvOpHitObjectGetWorldToObjectNV
8746     Возвращает "OpHitObjectGetWorldToObjectNV"
8747   Ветка SpvOpHitObjectGetObjectToWorldNV
8748     Возвращает "OpHitObjectGetObjectToWorldNV"
8749   Ветка SpvOpHitObjectGetObjectRayDirectionNV
8750     Возвращает "OpHitObjectGetObjectRayDirectionNV"
8751   Ветка SpvOpHitObjectGetObjectRayOriginNV
8752     Возвращает "OpHitObjectGetObjectRayOriginNV"
8753   Ветка SpvOpHitObjectTraceRayMotionNV
8754     Возвращает "OpHitObjectTraceRayMotionNV"
8755   Ветка SpvOpHitObjectGetShaderRecordBufferHandleNV
8756     Возвращает "OpHitObjectGetShaderRecordBufferHandleNV"
8757   Ветка SpvOpHitObjectGetShaderBindingTableRecordIndexNV
8758     Возвращает "OpHitObjectGetShaderBindingTableRecordIndexNV"
8759   Ветка SpvOpHitObjectRecordEmptyNV
8760     Возвращает "OpHitObjectRecordEmptyNV"
8761   Ветка SpvOpHitObjectTraceRayNV
8762     Возвращает "OpHitObjectTraceRayNV"
8763   Ветка SpvOpHitObjectRecordHitNV
8764     Возвращает "OpHitObjectRecordHitNV"
8765   Ветка SpvOpHitObjectRecordHitWithIndexNV
8766     Возвращает "OpHitObjectRecordHitWithIndexNV"
8767   Ветка SpvOpHitObjectRecordMissNV
8768     Возвращает "OpHitObjectRecordMissNV"
8769   Ветка SpvOpHitObjectExecuteShaderNV
8770     Возвращает "OpHitObjectExecuteShaderNV"
8771   Ветка SpvOpHitObjectGetCurrentTimeNV
8772     Возвращает "OpHitObjectGetCurrentTimeNV"
8773   Ветка SpvOpHitObjectGetAttributesNV
8774     Возвращает "OpHitObjectGetAttributesNV"
8775   Ветка SpvOpHitObjectGetHitKindNV
8776     Возвращает "OpHitObjectGetHitKindNV"
8777   Ветка SpvOpHitObjectGetPrimitiveIndexNV
8778     Возвращает "OpHitObjectGetPrimitiveIndexNV"
8779   Ветка SpvOpHitObjectGetGeometryIndexNV
8780     Возвращает "OpHitObjectGetGeometryIndexNV"
8781   Ветка SpvOpHitObjectGetInstanceIdNV
8782     Возвращает "OpHitObjectGetInstanceIdNV"
8783   Ветка SpvOpHitObjectGetInstanceCustomIndexNV
8784     Возвращает "OpHitObjectGetInstanceCustomIndexNV"
8785   Ветка SpvOpHitObjectGetWorldRayDirectionNV
8786     Возвращает "OpHitObjectGetWorldRayDirectionNV"
8787   Ветка SpvOpHitObjectGetWorldRayOriginNV
8788     Возвращает "OpHitObjectGetWorldRayOriginNV"
8789   Ветка SpvOpHitObjectGetRayTMaxNV
8790     Возвращает "OpHitObjectGetRayTMaxNV"
8791   Ветка SpvOpHitObjectGetRayTMinNV
8792     Возвращает "OpHitObjectGetRayTMinNV"
8793   Ветка SpvOpHitObjectIsEmptyNV
8794     Возвращает "OpHitObjectIsEmptyNV"
8795   Ветка SpvOpHitObjectIsHitNV
8796     Возвращает "OpHitObjectIsHitNV"
8797   Ветка SpvOpHitObjectIsMissNV
8798     Возвращает "OpHitObjectIsMissNV"
8799   Ветка SpvOpReorderThreadWithHitObjectNV
8800     Возвращает "OpReorderThreadWithHitObjectNV"
8801   Ветка SpvOpReorderThreadWithHintNV
8802     Возвращает "OpReorderThreadWithHintNV"
8803   Ветка SpvOpTypeHitObjectNV
8804     Возвращает "OpTypeHitObjectNV"
8805   Ветка SpvOpImageSampleFootprintNV
8806     Возвращает "OpImageSampleFootprintNV"
8807   Ветка SpvOpTypeCooperativeVectorNV
8808     Возвращает "OpTypeCooperativeVectorNV"
8809   Ветка SpvOpCooperativeVectorMatrixMulNV
8810     Возвращает "OpCooperativeVectorMatrixMulNV"
8811   Ветка SpvOpCooperativeVectorOuterProductAccumulateNV
8812     Возвращает "OpCooperativeVectorOuterProductAccumulateNV"
8813   Ветка SpvOpCooperativeVectorReduceSumAccumulateNV
8814     Возвращает "OpCooperativeVectorReduceSumAccumulateNV"
8815   Ветка SpvOpCooperativeVectorMatrixMulAddNV
8816     Возвращает "OpCooperativeVectorMatrixMulAddNV"
8817   Ветка SpvOpCooperativeMatrixConvertNV
8818     Возвращает "OpCooperativeMatrixConvertNV"
8819   Ветка SpvOpEmitMeshTasksEXT
8820     Возвращает "OpEmitMeshTasksEXT"
8821   Ветка SpvOpSetMeshOutputsEXT
8822     Возвращает "OpSetMeshOutputsEXT"
8823   Ветка SpvOpGroupNonUniformPartitionNV
8824     Возвращает "OpGroupNonUniformPartitionNV"
8825   Ветка SpvOpWritePackedPrimitiveIndices4x8NV
8826     Возвращает "OpWritePackedPrimitiveIndices4x8NV"
8827   Ветка SpvOpFetchMicroTriangleVertexPositionNV
8828     Возвращает "OpFetchMicroTriangleVertexPositionNV"
8829   Ветка SpvOpFetchMicroTriangleVertexBarycentricNV
8830     Возвращает "OpFetchMicroTriangleVertexBarycentricNV"
8831   Ветка SpvOpCooperativeVectorLoadNV
8832     Возвращает "OpCooperativeVectorLoadNV"
8833   Ветка SpvOpCooperativeVectorStoreNV
8834     Возвращает "OpCooperativeVectorStoreNV"
8835   Ветка SpvOpReportIntersectionKHR
8836     Возвращает "OpReportIntersectionKHR"
8837   Ветка SpvOpIgnoreIntersectionNV
8838     Возвращает "OpIgnoreIntersectionNV"
8839   Ветка SpvOpTerminateRayNV
8840     Возвращает "OpTerminateRayNV"
8841   Ветка SpvOpTraceNV
8842     Возвращает "OpTraceNV"
8843   Ветка SpvOpTraceMotionNV
8844     Возвращает "OpTraceMotionNV"
8845   Ветка SpvOpTraceRayMotionNV
8846     Возвращает "OpTraceRayMotionNV"
8847   Ветка SpvOpRayQueryGetIntersectionTriangleVertexPositionsKHR
8848     Возвращает "OpRayQueryGetIntersectionTriangleVertexPositionsKHR"
8849   Ветка SpvOpTypeAccelerationStructureKHR
8850     Возвращает "OpTypeAccelerationStructureKHR"
8851   Ветка SpvOpExecuteCallableNV
8852     Возвращает "OpExecuteCallableNV"
8853   Ветка SpvOpRayQueryGetClusterIdNV
8854     Возвращает "OpRayQueryGetClusterIdNV"
8855   Ветка SpvOpHitObjectGetClusterIdNV
8856     Возвращает "OpHitObjectGetClusterIdNV"
8857   Ветка SpvOpTypeCooperativeMatrixNV
8858     Возвращает "OpTypeCooperativeMatrixNV"
8859   Ветка SpvOpCooperativeMatrixLoadNV
8860     Возвращает "OpCooperativeMatrixLoadNV"
8861   Ветка SpvOpCooperativeMatrixStoreNV
8862     Возвращает "OpCooperativeMatrixStoreNV"
8863   Ветка SpvOpCooperativeMatrixMulAddNV
8864     Возвращает "OpCooperativeMatrixMulAddNV"
8865   Ветка SpvOpCooperativeMatrixLengthNV
8866     Возвращает "OpCooperativeMatrixLengthNV"
8867   Ветка SpvOpBeginInvocationInterlockEXT
8868     Возвращает "OpBeginInvocationInterlockEXT"
8869   Ветка SpvOpEndInvocationInterlockEXT
8870     Возвращает "OpEndInvocationInterlockEXT"
8871   Ветка SpvOpCooperativeMatrixReduceNV
8872     Возвращает "OpCooperativeMatrixReduceNV"
8873   Ветка SpvOpCooperativeMatrixLoadTensorNV
8874     Возвращает "OpCooperativeMatrixLoadTensorNV"
8875   Ветка SpvOpCooperativeMatrixStoreTensorNV
8876     Возвращает "OpCooperativeMatrixStoreTensorNV"
8877   Ветка SpvOpCooperativeMatrixPerElementOpNV
8878     Возвращает "OpCooperativeMatrixPerElementOpNV"
8879   Ветка SpvOpTypeTensorLayoutNV
8880     Возвращает "OpTypeTensorLayoutNV"
8881   Ветка SpvOpTypeTensorViewNV
8882     Возвращает "OpTypeTensorViewNV"
8883   Ветка SpvOpCreateTensorLayoutNV
8884     Возвращает "OpCreateTensorLayoutNV"
8885   Ветка SpvOpTensorLayoutSetDimensionNV
8886     Возвращает "OpTensorLayoutSetDimensionNV"
8887   Ветка SpvOpTensorLayoutSetStrideNV
8888     Возвращает "OpTensorLayoutSetStrideNV"
8889   Ветка SpvOpTensorLayoutSliceNV
8890     Возвращает "OpTensorLayoutSliceNV"
8891   Ветка SpvOpTensorLayoutSetClampValueNV
8892     Возвращает "OpTensorLayoutSetClampValueNV"
8893   Ветка SpvOpCreateTensorViewNV
8894     Возвращает "OpCreateTensorViewNV"
8895   Ветка SpvOpTensorViewSetDimensionNV
8896     Возвращает "OpTensorViewSetDimensionNV"
8897   Ветка SpvOpTensorViewSetStrideNV
8898     Возвращает "OpTensorViewSetStrideNV"
8899   Ветка SpvOpDemoteToHelperInvocation
8900     Возвращает "OpDemoteToHelperInvocation"
8901   Ветка SpvOpIsHelperInvocationEXT
8902     Возвращает "OpIsHelperInvocationEXT"
8903   Ветка SpvOpTensorViewSetClipNV
8904     Возвращает "OpTensorViewSetClipNV"
8905   Ветка SpvOpTensorLayoutSetBlockSizeNV
8906     Возвращает "OpTensorLayoutSetBlockSizeNV"
8907   Ветка SpvOpCooperativeMatrixTransposeNV
8908     Возвращает "OpCooperativeMatrixTransposeNV"
8909   Ветка SpvOpConvertUToImageNV
8910     Возвращает "OpConvertUToImageNV"
8911   Ветка SpvOpConvertUToSamplerNV
8912     Возвращает "OpConvertUToSamplerNV"
8913   Ветка SpvOpConvertImageToUNV
8914     Возвращает "OpConvertImageToUNV"
8915   Ветка SpvOpConvertSamplerToUNV
8916     Возвращает "OpConvertSamplerToUNV"
8917   Ветка SpvOpConvertUToSampledImageNV
8918     Возвращает "OpConvertUToSampledImageNV"
8919   Ветка SpvOpConvertSampledImageToUNV
8920     Возвращает "OpConvertSampledImageToUNV"
8921   Ветка SpvOpSamplerImageAddressingModeNV
8922     Возвращает "OpSamplerImageAddressingModeNV"
8923   Ветка SpvOpRawAccessChainNV
8924     Возвращает "OpRawAccessChainNV"
8925   Ветка SpvOpRayQueryGetIntersectionSpherePositionNV
8926     Возвращает "OpRayQueryGetIntersectionSpherePositionNV"
8927   Ветка SpvOpRayQueryGetIntersectionSphereRadiusNV
8928     Возвращает "OpRayQueryGetIntersectionSphereRadiusNV"
8929   Ветка SpvOpRayQueryGetIntersectionLSSPositionsNV
8930     Возвращает "OpRayQueryGetIntersectionLSSPositionsNV"
8931   Ветка SpvOpRayQueryGetIntersectionLSSRadiiNV
8932     Возвращает "OpRayQueryGetIntersectionLSSRadiiNV"
8933   Ветка SpvOpRayQueryGetIntersectionLSSHitValueNV
8934     Возвращает "OpRayQueryGetIntersectionLSSHitValueNV"
8935   Ветка SpvOpHitObjectGetSpherePositionNV
8936     Возвращает "OpHitObjectGetSpherePositionNV"
8937   Ветка SpvOpHitObjectGetSphereRadiusNV
8938     Возвращает "OpHitObjectGetSphereRadiusNV"
8939   Ветка SpvOpHitObjectGetLSSPositionsNV
8940     Возвращает "OpHitObjectGetLSSPositionsNV"
8941   Ветка SpvOpHitObjectGetLSSRadiiNV
8942     Возвращает "OpHitObjectGetLSSRadiiNV"
8943   Ветка SpvOpHitObjectIsSphereHitNV
8944     Возвращает "OpHitObjectIsSphereHitNV"
8945   Ветка SpvOpHitObjectIsLSSHitNV
8946     Возвращает "OpHitObjectIsLSSHitNV"
8947   Ветка SpvOpRayQueryIsSphereHitNV
8948     Возвращает "OpRayQueryIsSphereHitNV"
8949   Ветка SpvOpRayQueryIsLSSHitNV
8950     Возвращает "OpRayQueryIsLSSHitNV"
8951   Ветка SpvOpSubgroupShuffleINTEL
8952     Возвращает "OpSubgroupShuffleINTEL"
8953   Ветка SpvOpSubgroupShuffleDownINTEL
8954     Возвращает "OpSubgroupShuffleDownINTEL"
8955   Ветка SpvOpSubgroupShuffleUpINTEL
8956     Возвращает "OpSubgroupShuffleUpINTEL"
8957   Ветка SpvOpSubgroupShuffleXorINTEL
8958     Возвращает "OpSubgroupShuffleXorINTEL"
8959   Ветка SpvOpSubgroupBlockReadINTEL
8960     Возвращает "OpSubgroupBlockReadINTEL"
8961   Ветка SpvOpSubgroupBlockWriteINTEL
8962     Возвращает "OpSubgroupBlockWriteINTEL"
8963   Ветка SpvOpSubgroupImageBlockReadINTEL
8964     Возвращает "OpSubgroupImageBlockReadINTEL"
8965   Ветка SpvOpSubgroupImageBlockWriteINTEL
8966     Возвращает "OpSubgroupImageBlockWriteINTEL"
8967   Ветка SpvOpSubgroupImageMediaBlockReadINTEL
8968     Возвращает "OpSubgroupImageMediaBlockReadINTEL"
8969   Ветка SpvOpSubgroupImageMediaBlockWriteINTEL
8970     Возвращает "OpSubgroupImageMediaBlockWriteINTEL"
8971   Ветка SpvOpUCountLeadingZerosINTEL
8972     Возвращает "OpUCountLeadingZerosINTEL"
8973   Ветка SpvOpUCountTrailingZerosINTEL
8974     Возвращает "OpUCountTrailingZerosINTEL"
8975   Ветка SpvOpAbsISubINTEL
8976     Возвращает "OpAbsISubINTEL"
8977   Ветка SpvOpAbsUSubINTEL
8978     Возвращает "OpAbsUSubINTEL"
8979   Ветка SpvOpIAddSatINTEL
8980     Возвращает "OpIAddSatINTEL"
8981   Ветка SpvOpUAddSatINTEL
8982     Возвращает "OpUAddSatINTEL"
8983   Ветка SpvOpIAverageINTEL
8984     Возвращает "OpIAverageINTEL"
8985   Ветка SpvOpUAverageINTEL
8986     Возвращает "OpUAverageINTEL"
8987   Ветка SpvOpIAverageRoundedINTEL
8988     Возвращает "OpIAverageRoundedINTEL"
8989   Ветка SpvOpUAverageRoundedINTEL
8990     Возвращает "OpUAverageRoundedINTEL"
8991   Ветка SpvOpISubSatINTEL
8992     Возвращает "OpISubSatINTEL"
8993   Ветка SpvOpUSubSatINTEL
8994     Возвращает "OpUSubSatINTEL"
8995   Ветка SpvOpIMul32x16INTEL
8996     Возвращает "OpIMul32x16INTEL"
8997   Ветка SpvOpUMul32x16INTEL
8998     Возвращает "OpUMul32x16INTEL"
8999   Ветка SpvOpConstantFunctionPointerINTEL
9000     Возвращает "OpConstantFunctionPointerINTEL"
9001   Ветка SpvOpFunctionPointerCallINTEL
9002     Возвращает "OpFunctionPointerCallINTEL"
9003   Ветка SpvOpAsmTargetINTEL
9004     Возвращает "OpAsmTargetINTEL"
9005   Ветка SpvOpAsmINTEL
9006     Возвращает "OpAsmINTEL"
9007   Ветка SpvOpAsmCallINTEL
9008     Возвращает "OpAsmCallINTEL"
9009   Ветка SpvOpAtomicFMinEXT
9010     Возвращает "OpAtomicFMinEXT"
9011   Ветка SpvOpAtomicFMaxEXT
9012     Возвращает "OpAtomicFMaxEXT"
9013   Ветка SpvOpAssumeTrueKHR
9014     Возвращает "OpAssumeTrueKHR"
9015   Ветка SpvOpExpectKHR
9016     Возвращает "OpExpectKHR"
9017   Ветка SpvOpDecorateString
9018     Возвращает "OpDecorateString"
9019   Ветка SpvOpMemberDecorateString
9020     Возвращает "OpMemberDecorateString"
9021   Ветка SpvOpVmeImageINTEL
9022     Возвращает "OpVmeImageINTEL"
9023   Ветка SpvOpTypeVmeImageINTEL
9024     Возвращает "OpTypeVmeImageINTEL"
9025   Ветка SpvOpTypeAvcImePayloadINTEL
9026     Возвращает "OpTypeAvcImePayloadINTEL"
9027   Ветка SpvOpTypeAvcRefPayloadINTEL
9028     Возвращает "OpTypeAvcRefPayloadINTEL"
9029   Ветка SpvOpTypeAvcSicPayloadINTEL
9030     Возвращает "OpTypeAvcSicPayloadINTEL"
9031   Ветка SpvOpTypeAvcMcePayloadINTEL
9032     Возвращает "OpTypeAvcMcePayloadINTEL"
9033   Ветка SpvOpTypeAvcMceResultINTEL
9034     Возвращает "OpTypeAvcMceResultINTEL"
9035   Ветка SpvOpTypeAvcImeResultINTEL
9036     Возвращает "OpTypeAvcImeResultINTEL"
9037   Ветка SpvOpTypeAvcImeResultSingleReferenceStreamoutINTEL
9038     Возвращает "OpTypeAvcImeResultSingleReferenceStreamoutINTEL"
9039   Ветка SpvOpTypeAvcImeResultDualReferenceStreamoutINTEL
9040     Возвращает "OpTypeAvcImeResultDualReferenceStreamoutINTEL"
9041   Ветка SpvOpTypeAvcImeSingleReferenceStreaminINTEL
9042     Возвращает "OpTypeAvcImeSingleReferenceStreaminINTEL"
9043   Ветка SpvOpTypeAvcImeDualReferenceStreaminINTEL
9044     Возвращает "OpTypeAvcImeDualReferenceStreaminINTEL"
9045   Ветка SpvOpTypeAvcRefResultINTEL
9046     Возвращает "OpTypeAvcRefResultINTEL"
9047   Ветка SpvOpTypeAvcSicResultINTEL
9048     Возвращает "OpTypeAvcSicResultINTEL"
9049   Ветка SpvOpSubgroupAvcMceGetDefaultInterBaseMultiReferencePenaltyINTEL
9050     Возвращает "OpSubgroupAvcMceGetDefaultInterBaseMultiReferencePenaltyINTEL"
9051   Ветка SpvOpSubgroupAvcMceSetInterBaseMultiReferencePenaltyINTEL
9052     Возвращает "OpSubgroupAvcMceSetInterBaseMultiReferencePenaltyINTEL"
9053   Ветка SpvOpSubgroupAvcMceGetDefaultInterShapePenaltyINTEL
9054     Возвращает "OpSubgroupAvcMceGetDefaultInterShapePenaltyINTEL"
9055   Ветка SpvOpSubgroupAvcMceSetInterShapePenaltyINTEL
9056     Возвращает "OpSubgroupAvcMceSetInterShapePenaltyINTEL"
9057   Ветка SpvOpSubgroupAvcMceGetDefaultInterDirectionPenaltyINTEL
9058     Возвращает "OpSubgroupAvcMceGetDefaultInterDirectionPenaltyINTEL"
9059   Ветка SpvOpSubgroupAvcMceSetInterDirectionPenaltyINTEL
9060     Возвращает "OpSubgroupAvcMceSetInterDirectionPenaltyINTEL"
9061   Ветка SpvOpSubgroupAvcMceGetDefaultIntraLumaShapePenaltyINTEL
9062     Возвращает "OpSubgroupAvcMceGetDefaultIntraLumaShapePenaltyINTEL"
9063   Ветка SpvOpSubgroupAvcMceGetDefaultInterMotionVectorCostTableINTEL
9064     Возвращает "OpSubgroupAvcMceGetDefaultInterMotionVectorCostTableINTEL"
9065   Ветка SpvOpSubgroupAvcMceGetDefaultHighPenaltyCostTableINTEL
9066     Возвращает "OpSubgroupAvcMceGetDefaultHighPenaltyCostTableINTEL"
9067   Ветка SpvOpSubgroupAvcMceGetDefaultMediumPenaltyCostTableINTEL
9068     Возвращает "OpSubgroupAvcMceGetDefaultMediumPenaltyCostTableINTEL"
9069   Ветка SpvOpSubgroupAvcMceGetDefaultLowPenaltyCostTableINTEL
9070     Возвращает "OpSubgroupAvcMceGetDefaultLowPenaltyCostTableINTEL"
9071   Ветка SpvOpSubgroupAvcMceSetMotionVectorCostFunctionINTEL
9072     Возвращает "OpSubgroupAvcMceSetMotionVectorCostFunctionINTEL"
9073   Ветка SpvOpSubgroupAvcMceGetDefaultIntraLumaModePenaltyINTEL
9074     Возвращает "OpSubgroupAvcMceGetDefaultIntraLumaModePenaltyINTEL"
9075   Ветка SpvOpSubgroupAvcMceGetDefaultNonDcLumaIntraPenaltyINTEL
9076     Возвращает "OpSubgroupAvcMceGetDefaultNonDcLumaIntraPenaltyINTEL"
9077   Ветка SpvOpSubgroupAvcMceGetDefaultIntraChromaModeBasePenaltyINTEL
9078     Возвращает "OpSubgroupAvcMceGetDefaultIntraChromaModeBasePenaltyINTEL"
9079   Ветка SpvOpSubgroupAvcMceSetAcOnlyHaarINTEL
9080     Возвращает "OpSubgroupAvcMceSetAcOnlyHaarINTEL"
9081   Ветка SpvOpSubgroupAvcMceSetSourceInterlacedFieldPolarityINTEL
9082     Возвращает "OpSubgroupAvcMceSetSourceInterlacedFieldPolarityINTEL"
9083   Ветка SpvOpSubgroupAvcMceSetSingleReferenceInterlacedFieldPolarityINTEL
9084     Возвращает "OpSubgroupAvcMceSetSingleReferenceInterlacedFieldPolarityINTEL"
9085   Ветка SpvOpSubgroupAvcMceSetDualReferenceInterlacedFieldPolaritiesINTEL
9086     Возвращает "OpSubgroupAvcMceSetDualReferenceInterlacedFieldPolaritiesINTEL"
9087   Ветка SpvOpSubgroupAvcMceConvertToImePayloadINTEL
9088     Возвращает "OpSubgroupAvcMceConvertToImePayloadINTEL"
9089   Ветка SpvOpSubgroupAvcMceConvertToImeResultINTEL
9090     Возвращает "OpSubgroupAvcMceConvertToImeResultINTEL"
9091   Ветка SpvOpSubgroupAvcMceConvertToRefPayloadINTEL
9092     Возвращает "OpSubgroupAvcMceConvertToRefPayloadINTEL"
9093   Ветка SpvOpSubgroupAvcMceConvertToRefResultINTEL
9094     Возвращает "OpSubgroupAvcMceConvertToRefResultINTEL"
9095   Ветка SpvOpSubgroupAvcMceConvertToSicPayloadINTEL
9096     Возвращает "OpSubgroupAvcMceConvertToSicPayloadINTEL"
9097   Ветка SpvOpSubgroupAvcMceConvertToSicResultINTEL
9098     Возвращает "OpSubgroupAvcMceConvertToSicResultINTEL"
9099   Ветка SpvOpSubgroupAvcMceGetMotionVectorsINTEL
9100     Возвращает "OpSubgroupAvcMceGetMotionVectorsINTEL"
9101   Ветка SpvOpSubgroupAvcMceGetInterDistortionsINTEL
9102     Возвращает "OpSubgroupAvcMceGetInterDistortionsINTEL"
9103   Ветка SpvOpSubgroupAvcMceGetBestInterDistortionsINTEL
9104     Возвращает "OpSubgroupAvcMceGetBestInterDistortionsINTEL"
9105   Ветка SpvOpSubgroupAvcMceGetInterMajorShapeINTEL
9106     Возвращает "OpSubgroupAvcMceGetInterMajorShapeINTEL"
9107   Ветка SpvOpSubgroupAvcMceGetInterMinorShapeINTEL
9108     Возвращает "OpSubgroupAvcMceGetInterMinorShapeINTEL"
9109   Ветка SpvOpSubgroupAvcMceGetInterDirectionsINTEL
9110     Возвращает "OpSubgroupAvcMceGetInterDirectionsINTEL"
9111   Ветка SpvOpSubgroupAvcMceGetInterMotionVectorCountINTEL
9112     Возвращает "OpSubgroupAvcMceGetInterMotionVectorCountINTEL"
9113   Ветка SpvOpSubgroupAvcMceGetInterReferenceIdsINTEL
9114     Возвращает "OpSubgroupAvcMceGetInterReferenceIdsINTEL"
9115   Ветка SpvOpSubgroupAvcMceGetInterReferenceInterlacedFieldPolaritiesINTEL
9116     Возвращает "OpSubgroupAvcMceGetInterReferenceInterlacedFieldPolaritiesINTEL"
9117   Ветка SpvOpSubgroupAvcImeInitializeINTEL
9118     Возвращает "OpSubgroupAvcImeInitializeINTEL"
9119   Ветка SpvOpSubgroupAvcImeSetSingleReferenceINTEL
9120     Возвращает "OpSubgroupAvcImeSetSingleReferenceINTEL"
9121   Ветка SpvOpSubgroupAvcImeSetDualReferenceINTEL
9122     Возвращает "OpSubgroupAvcImeSetDualReferenceINTEL"
9123   Ветка SpvOpSubgroupAvcImeRefWindowSizeINTEL
9124     Возвращает "OpSubgroupAvcImeRefWindowSizeINTEL"
9125   Ветка SpvOpSubgroupAvcImeAdjustRefOffsetINTEL
9126     Возвращает "OpSubgroupAvcImeAdjustRefOffsetINTEL"
9127   Ветка SpvOpSubgroupAvcImeConvertToMcePayloadINTEL
9128     Возвращает "OpSubgroupAvcImeConvertToMcePayloadINTEL"
9129   Ветка SpvOpSubgroupAvcImeSetMaxMotionVectorCountINTEL
9130     Возвращает "OpSubgroupAvcImeSetMaxMotionVectorCountINTEL"
9131   Ветка SpvOpSubgroupAvcImeSetUnidirectionalMixDisableINTEL
9132     Возвращает "OpSubgroupAvcImeSetUnidirectionalMixDisableINTEL"
9133   Ветка SpvOpSubgroupAvcImeSetEarlySearchTerminationThresholdINTEL
9134     Возвращает "OpSubgroupAvcImeSetEarlySearchTerminationThresholdINTEL"
9135   Ветка SpvOpSubgroupAvcImeSetWeightedSadINTEL
9136     Возвращает "OpSubgroupAvcImeSetWeightedSadINTEL"
9137   Ветка SpvOpSubgroupAvcImeEvaluateWithSingleReferenceINTEL
9138     Возвращает "OpSubgroupAvcImeEvaluateWithSingleReferenceINTEL"
9139   Ветка SpvOpSubgroupAvcImeEvaluateWithDualReferenceINTEL
9140     Возвращает "OpSubgroupAvcImeEvaluateWithDualReferenceINTEL"
9141   Ветка SpvOpSubgroupAvcImeEvaluateWithSingleReferenceStreaminINTEL
9142     Возвращает "OpSubgroupAvcImeEvaluateWithSingleReferenceStreaminINTEL"
9143   Ветка SpvOpSubgroupAvcImeEvaluateWithDualReferenceStreaminINTEL
9144     Возвращает "OpSubgroupAvcImeEvaluateWithDualReferenceStreaminINTEL"
9145   Ветка SpvOpSubgroupAvcImeEvaluateWithSingleReferenceStreamoutINTEL
9146     Возвращает "OpSubgroupAvcImeEvaluateWithSingleReferenceStreamoutINTEL"
9147   Ветка SpvOpSubgroupAvcImeEvaluateWithDualReferenceStreamoutINTEL
9148     Возвращает "OpSubgroupAvcImeEvaluateWithDualReferenceStreamoutINTEL"
9149   Ветка SpvOpSubgroupAvcImeEvaluateWithSingleReferenceStreaminoutINTEL
9150     Возвращает "OpSubgroupAvcImeEvaluateWithSingleReferenceStreaminoutINTEL"
9151   Ветка SpvOpSubgroupAvcImeEvaluateWithDualReferenceStreaminoutINTEL
9152     Возвращает "OpSubgroupAvcImeEvaluateWithDualReferenceStreaminoutINTEL"
9153   Ветка SpvOpSubgroupAvcImeConvertToMceResultINTEL
9154     Возвращает "OpSubgroupAvcImeConvertToMceResultINTEL"
9155   Ветка SpvOpSubgroupAvcImeGetSingleReferenceStreaminINTEL
9156     Возвращает "OpSubgroupAvcImeGetSingleReferenceStreaminINTEL"
9157   Ветка SpvOpSubgroupAvcImeGetDualReferenceStreaminINTEL
9158     Возвращает "OpSubgroupAvcImeGetDualReferenceStreaminINTEL"
9159   Ветка SpvOpSubgroupAvcImeStripSingleReferenceStreamoutINTEL
9160     Возвращает "OpSubgroupAvcImeStripSingleReferenceStreamoutINTEL"
9161   Ветка SpvOpSubgroupAvcImeStripDualReferenceStreamoutINTEL
9162     Возвращает "OpSubgroupAvcImeStripDualReferenceStreamoutINTEL"
9163   Ветка SpvOpSubgroupAvcImeGetStreamoutSingleReferenceMajorShapeMotionVectorsINTEL
9164     Возвращает "OpSubgroupAvcImeGetStreamoutSingleReferenceMajorShapeMotionVectorsINTEL"
9165   Ветка SpvOpSubgroupAvcImeGetStreamoutSingleReferenceMajorShapeDistortionsINTEL
9166     Возвращает "OpSubgroupAvcImeGetStreamoutSingleReferenceMajorShapeDistortionsINTEL"
9167   Ветка SpvOpSubgroupAvcImeGetStreamoutSingleReferenceMajorShapeReferenceIdsINTEL
9168     Возвращает "OpSubgroupAvcImeGetStreamoutSingleReferenceMajorShapeReferenceIdsINTEL"
9169   Ветка SpvOpSubgroupAvcImeGetStreamoutDualReferenceMajorShapeMotionVectorsINTEL
9170     Возвращает "OpSubgroupAvcImeGetStreamoutDualReferenceMajorShapeMotionVectorsINTEL"
9171   Ветка SpvOpSubgroupAvcImeGetStreamoutDualReferenceMajorShapeDistortionsINTEL
9172     Возвращает "OpSubgroupAvcImeGetStreamoutDualReferenceMajorShapeDistortionsINTEL"
9173   Ветка SpvOpSubgroupAvcImeGetStreamoutDualReferenceMajorShapeReferenceIdsINTEL
9174     Возвращает "OpSubgroupAvcImeGetStreamoutDualReferenceMajorShapeReferenceIdsINTEL"
9175   Ветка SpvOpSubgroupAvcImeGetBorderReachedINTEL
9176     Возвращает "OpSubgroupAvcImeGetBorderReachedINTEL"
9177   Ветка SpvOpSubgroupAvcImeGetTruncatedSearchIndicationINTEL
9178     Возвращает "OpSubgroupAvcImeGetTruncatedSearchIndicationINTEL"
9179   Ветка SpvOpSubgroupAvcImeGetUnidirectionalEarlySearchTerminationINTEL
9180     Возвращает "OpSubgroupAvcImeGetUnidirectionalEarlySearchTerminationINTEL"
9181   Ветка SpvOpSubgroupAvcImeGetWeightingPatternMinimumMotionVectorINTEL
9182     Возвращает "OpSubgroupAvcImeGetWeightingPatternMinimumMotionVectorINTEL"
9183   Ветка SpvOpSubgroupAvcImeGetWeightingPatternMinimumDistortionINTEL
9184     Возвращает "OpSubgroupAvcImeGetWeightingPatternMinimumDistortionINTEL"
9185   Ветка SpvOpSubgroupAvcFmeInitializeINTEL
9186     Возвращает "OpSubgroupAvcFmeInitializeINTEL"
9187   Ветка SpvOpSubgroupAvcBmeInitializeINTEL
9188     Возвращает "OpSubgroupAvcBmeInitializeINTEL"
9189   Ветка SpvOpSubgroupAvcRefConvertToMcePayloadINTEL
9190     Возвращает "OpSubgroupAvcRefConvertToMcePayloadINTEL"
9191   Ветка SpvOpSubgroupAvcRefSetBidirectionalMixDisableINTEL
9192     Возвращает "OpSubgroupAvcRefSetBidirectionalMixDisableINTEL"
9193   Ветка SpvOpSubgroupAvcRefSetBilinearFilterEnableINTEL
9194     Возвращает "OpSubgroupAvcRefSetBilinearFilterEnableINTEL"
9195   Ветка SpvOpSubgroupAvcRefEvaluateWithSingleReferenceINTEL
9196     Возвращает "OpSubgroupAvcRefEvaluateWithSingleReferenceINTEL"
9197   Ветка SpvOpSubgroupAvcRefEvaluateWithDualReferenceINTEL
9198     Возвращает "OpSubgroupAvcRefEvaluateWithDualReferenceINTEL"
9199   Ветка SpvOpSubgroupAvcRefEvaluateWithMultiReferenceINTEL
9200     Возвращает "OpSubgroupAvcRefEvaluateWithMultiReferenceINTEL"
9201   Ветка SpvOpSubgroupAvcRefEvaluateWithMultiReferenceInterlacedINTEL
9202     Возвращает "OpSubgroupAvcRefEvaluateWithMultiReferenceInterlacedINTEL"
9203   Ветка SpvOpSubgroupAvcRefConvertToMceResultINTEL
9204     Возвращает "OpSubgroupAvcRefConvertToMceResultINTEL"
9205   Ветка SpvOpSubgroupAvcSicInitializeINTEL
9206     Возвращает "OpSubgroupAvcSicInitializeINTEL"
9207   Ветка SpvOpSubgroupAvcSicConfigureSkcINTEL
9208     Возвращает "OpSubgroupAvcSicConfigureSkcINTEL"
9209   Ветка SpvOpSubgroupAvcSicConfigureIpeLumaINTEL
9210     Возвращает "OpSubgroupAvcSicConfigureIpeLumaINTEL"
9211   Ветка SpvOpSubgroupAvcSicConfigureIpeLumaChromaINTEL
9212     Возвращает "OpSubgroupAvcSicConfigureIpeLumaChromaINTEL"
9213   Ветка SpvOpSubgroupAvcSicGetMotionVectorMaskINTEL
9214     Возвращает "OpSubgroupAvcSicGetMotionVectorMaskINTEL"
9215   Ветка SpvOpSubgroupAvcSicConvertToMcePayloadINTEL
9216     Возвращает "OpSubgroupAvcSicConvertToMcePayloadINTEL"
9217   Ветка SpvOpSubgroupAvcSicSetIntraLumaShapePenaltyINTEL
9218     Возвращает "OpSubgroupAvcSicSetIntraLumaShapePenaltyINTEL"
9219   Ветка SpvOpSubgroupAvcSicSetIntraLumaModeCostFunctionINTEL
9220     Возвращает "OpSubgroupAvcSicSetIntraLumaModeCostFunctionINTEL"
9221   Ветка SpvOpSubgroupAvcSicSetIntraChromaModeCostFunctionINTEL
9222     Возвращает "OpSubgroupAvcSicSetIntraChromaModeCostFunctionINTEL"
9223   Ветка SpvOpSubgroupAvcSicSetBilinearFilterEnableINTEL
9224     Возвращает "OpSubgroupAvcSicSetBilinearFilterEnableINTEL"
9225   Ветка SpvOpSubgroupAvcSicSetSkcForwardTransformEnableINTEL
9226     Возвращает "OpSubgroupAvcSicSetSkcForwardTransformEnableINTEL"
9227   Ветка SpvOpSubgroupAvcSicSetBlockBasedRawSkipSadINTEL
9228     Возвращает "OpSubgroupAvcSicSetBlockBasedRawSkipSadINTEL"
9229   Ветка SpvOpSubgroupAvcSicEvaluateIpeINTEL
9230     Возвращает "OpSubgroupAvcSicEvaluateIpeINTEL"
9231   Ветка SpvOpSubgroupAvcSicEvaluateWithSingleReferenceINTEL
9232     Возвращает "OpSubgroupAvcSicEvaluateWithSingleReferenceINTEL"
9233   Ветка SpvOpSubgroupAvcSicEvaluateWithDualReferenceINTEL
9234     Возвращает "OpSubgroupAvcSicEvaluateWithDualReferenceINTEL"
9235   Ветка SpvOpSubgroupAvcSicEvaluateWithMultiReferenceINTEL
9236     Возвращает "OpSubgroupAvcSicEvaluateWithMultiReferenceINTEL"
9237   Ветка SpvOpSubgroupAvcSicEvaluateWithMultiReferenceInterlacedINTEL
9238     Возвращает "OpSubgroupAvcSicEvaluateWithMultiReferenceInterlacedINTEL"
9239   Ветка SpvOpSubgroupAvcSicConvertToMceResultINTEL
9240     Возвращает "OpSubgroupAvcSicConvertToMceResultINTEL"
9241   Ветка SpvOpSubgroupAvcSicGetIpeLumaShapeINTEL
9242     Возвращает "OpSubgroupAvcSicGetIpeLumaShapeINTEL"
9243   Ветка SpvOpSubgroupAvcSicGetBestIpeLumaDistortionINTEL
9244     Возвращает "OpSubgroupAvcSicGetBestIpeLumaDistortionINTEL"
9245   Ветка SpvOpSubgroupAvcSicGetBestIpeChromaDistortionINTEL
9246     Возвращает "OpSubgroupAvcSicGetBestIpeChromaDistortionINTEL"
9247   Ветка SpvOpSubgroupAvcSicGetPackedIpeLumaModesINTEL
9248     Возвращает "OpSubgroupAvcSicGetPackedIpeLumaModesINTEL"
9249   Ветка SpvOpSubgroupAvcSicGetIpeChromaModeINTEL
9250     Возвращает "OpSubgroupAvcSicGetIpeChromaModeINTEL"
9251   Ветка SpvOpSubgroupAvcSicGetPackedSkcLumaCountThresholdINTEL
9252     Возвращает "OpSubgroupAvcSicGetPackedSkcLumaCountThresholdINTEL"
9253   Ветка SpvOpSubgroupAvcSicGetPackedSkcLumaSumThresholdINTEL
9254     Возвращает "OpSubgroupAvcSicGetPackedSkcLumaSumThresholdINTEL"
9255   Ветка SpvOpSubgroupAvcSicGetInterRawSadsINTEL
9256     Возвращает "OpSubgroupAvcSicGetInterRawSadsINTEL"
9257   Ветка SpvOpVariableLengthArrayINTEL
9258     Возвращает "OpVariableLengthArrayINTEL"
9259   Ветка SpvOpSaveMemoryINTEL
9260     Возвращает "OpSaveMemoryINTEL"
9261   Ветка SpvOpRestoreMemoryINTEL
9262     Возвращает "OpRestoreMemoryINTEL"
9263   Ветка SpvOpArbitraryFloatSinCosPiINTEL
9264     Возвращает "OpArbitraryFloatSinCosPiINTEL"
9265   Ветка SpvOpArbitraryFloatCastINTEL
9266     Возвращает "OpArbitraryFloatCastINTEL"
9267   Ветка SpvOpArbitraryFloatCastFromIntINTEL
9268     Возвращает "OpArbitraryFloatCastFromIntINTEL"
9269   Ветка SpvOpArbitraryFloatCastToIntINTEL
9270     Возвращает "OpArbitraryFloatCastToIntINTEL"
9271   Ветка SpvOpArbitraryFloatAddINTEL
9272     Возвращает "OpArbitraryFloatAddINTEL"
9273   Ветка SpvOpArbitraryFloatSubINTEL
9274     Возвращает "OpArbitraryFloatSubINTEL"
9275   Ветка SpvOpArbitraryFloatMulINTEL
9276     Возвращает "OpArbitraryFloatMulINTEL"
9277   Ветка SpvOpArbitraryFloatDivINTEL
9278     Возвращает "OpArbitraryFloatDivINTEL"
9279   Ветка SpvOpArbitraryFloatGTINTEL
9280     Возвращает "OpArbitraryFloatGTINTEL"
9281   Ветка SpvOpArbitraryFloatGEINTEL
9282     Возвращает "OpArbitraryFloatGEINTEL"
9283   Ветка SpvOpArbitraryFloatLTINTEL
9284     Возвращает "OpArbitraryFloatLTINTEL"
9285   Ветка SpvOpArbitraryFloatLEINTEL
9286     Возвращает "OpArbitraryFloatLEINTEL"
9287   Ветка SpvOpArbitraryFloatEQINTEL
9288     Возвращает "OpArbitraryFloatEQINTEL"
9289   Ветка SpvOpArbitraryFloatRecipINTEL
9290     Возвращает "OpArbitraryFloatRecipINTEL"
9291   Ветка SpvOpArbitraryFloatRSqrtINTEL
9292     Возвращает "OpArbitraryFloatRSqrtINTEL"
9293   Ветка SpvOpArbitraryFloatCbrtINTEL
9294     Возвращает "OpArbitraryFloatCbrtINTEL"
9295   Ветка SpvOpArbitraryFloatHypotINTEL
9296     Возвращает "OpArbitraryFloatHypotINTEL"
9297   Ветка SpvOpArbitraryFloatSqrtINTEL
9298     Возвращает "OpArbitraryFloatSqrtINTEL"
9299   Ветка SpvOpArbitraryFloatLogINTEL
9300     Возвращает "OpArbitraryFloatLogINTEL"
9301   Ветка SpvOpArbitraryFloatLog2INTEL
9302     Возвращает "OpArbitraryFloatLog2INTEL"
9303   Ветка SpvOpArbitraryFloatLog10INTEL
9304     Возвращает "OpArbitraryFloatLog10INTEL"
9305   Ветка SpvOpArbitraryFloatLog1pINTEL
9306     Возвращает "OpArbitraryFloatLog1pINTEL"
9307   Ветка SpvOpArbitraryFloatExpINTEL
9308     Возвращает "OpArbitraryFloatExpINTEL"
9309   Ветка SpvOpArbitraryFloatExp2INTEL
9310     Возвращает "OpArbitraryFloatExp2INTEL"
9311   Ветка SpvOpArbitraryFloatExp10INTEL
9312     Возвращает "OpArbitraryFloatExp10INTEL"
9313   Ветка SpvOpArbitraryFloatExpm1INTEL
9314     Возвращает "OpArbitraryFloatExpm1INTEL"
9315   Ветка SpvOpArbitraryFloatSinINTEL
9316     Возвращает "OpArbitraryFloatSinINTEL"
9317   Ветка SpvOpArbitraryFloatCosINTEL
9318     Возвращает "OpArbitraryFloatCosINTEL"
9319   Ветка SpvOpArbitraryFloatSinCosINTEL
9320     Возвращает "OpArbitraryFloatSinCosINTEL"
9321   Ветка SpvOpArbitraryFloatSinPiINTEL
9322     Возвращает "OpArbitraryFloatSinPiINTEL"
9323   Ветка SpvOpArbitraryFloatCosPiINTEL
9324     Возвращает "OpArbitraryFloatCosPiINTEL"
9325   Ветка SpvOpArbitraryFloatASinINTEL
9326     Возвращает "OpArbitraryFloatASinINTEL"
9327   Ветка SpvOpArbitraryFloatASinPiINTEL
9328     Возвращает "OpArbitraryFloatASinPiINTEL"
9329   Ветка SpvOpArbitraryFloatACosINTEL
9330     Возвращает "OpArbitraryFloatACosINTEL"
9331   Ветка SpvOpArbitraryFloatACosPiINTEL
9332     Возвращает "OpArbitraryFloatACosPiINTEL"
9333   Ветка SpvOpArbitraryFloatATanINTEL
9334     Возвращает "OpArbitraryFloatATanINTEL"
9335   Ветка SpvOpArbitraryFloatATanPiINTEL
9336     Возвращает "OpArbitraryFloatATanPiINTEL"
9337   Ветка SpvOpArbitraryFloatATan2INTEL
9338     Возвращает "OpArbitraryFloatATan2INTEL"
9339   Ветка SpvOpArbitraryFloatPowINTEL
9340     Возвращает "OpArbitraryFloatPowINTEL"
9341   Ветка SpvOpArbitraryFloatPowRINTEL
9342     Возвращает "OpArbitraryFloatPowRINTEL"
9343   Ветка SpvOpArbitraryFloatPowNINTEL
9344     Возвращает "OpArbitraryFloatPowNINTEL"
9345   Ветка SpvOpLoopControlINTEL
9346     Возвращает "OpLoopControlINTEL"
9347   Ветка SpvOpAliasDomainDeclINTEL
9348     Возвращает "OpAliasDomainDeclINTEL"
9349   Ветка SpvOpAliasScopeDeclINTEL
9350     Возвращает "OpAliasScopeDeclINTEL"
9351   Ветка SpvOpAliasScopeListDeclINTEL
9352     Возвращает "OpAliasScopeListDeclINTEL"
9353   Ветка SpvOpFixedSqrtINTEL
9354     Возвращает "OpFixedSqrtINTEL"
9355   Ветка SpvOpFixedRecipINTEL
9356     Возвращает "OpFixedRecipINTEL"
9357   Ветка SpvOpFixedRsqrtINTEL
9358     Возвращает "OpFixedRsqrtINTEL"
9359   Ветка SpvOpFixedSinINTEL
9360     Возвращает "OpFixedSinINTEL"
9361   Ветка SpvOpFixedCosINTEL
9362     Возвращает "OpFixedCosINTEL"
9363   Ветка SpvOpFixedSinCosINTEL
9364     Возвращает "OpFixedSinCosINTEL"
9365   Ветка SpvOpFixedSinPiINTEL
9366     Возвращает "OpFixedSinPiINTEL"
9367   Ветка SpvOpFixedCosPiINTEL
9368     Возвращает "OpFixedCosPiINTEL"
9369   Ветка SpvOpFixedSinCosPiINTEL
9370     Возвращает "OpFixedSinCosPiINTEL"
9371   Ветка SpvOpFixedLogINTEL
9372     Возвращает "OpFixedLogINTEL"
9373   Ветка SpvOpFixedExpINTEL
9374     Возвращает "OpFixedExpINTEL"
9375   Ветка SpvOpPtrCastToCrossWorkgroupINTEL
9376     Возвращает "OpPtrCastToCrossWorkgroupINTEL"
9377   Ветка SpvOpCrossWorkgroupCastToPtrINTEL
9378     Возвращает "OpCrossWorkgroupCastToPtrINTEL"
9379   Ветка SpvOpReadPipeBlockingINTEL
9380     Возвращает "OpReadPipeBlockingINTEL"
9381   Ветка SpvOpWritePipeBlockingINTEL
9382     Возвращает "OpWritePipeBlockingINTEL"
9383   Ветка SpvOpFPGARegINTEL
9384     Возвращает "OpFPGARegINTEL"
9385   Ветка SpvOpRayQueryGetRayTMinKHR
9386     Возвращает "OpRayQueryGetRayTMinKHR"
9387   Ветка SpvOpRayQueryGetRayFlagsKHR
9388     Возвращает "OpRayQueryGetRayFlagsKHR"
9389   Ветка SpvOpRayQueryGetIntersectionTKHR
9390     Возвращает "OpRayQueryGetIntersectionTKHR"
9391   Ветка SpvOpRayQueryGetIntersectionInstanceCustomIndexKHR
9392     Возвращает "OpRayQueryGetIntersectionInstanceCustomIndexKHR"
9393   Ветка SpvOpRayQueryGetIntersectionInstanceIdKHR
9394     Возвращает "OpRayQueryGetIntersectionInstanceIdKHR"
9395   Ветка SpvOpRayQueryGetIntersectionInstanceShaderBindingTableRecordOffsetKHR
9396     Возвращает "OpRayQueryGetIntersectionInstanceShaderBindingTableRecordOffsetKHR"
9397   Ветка SpvOpRayQueryGetIntersectionGeometryIndexKHR
9398     Возвращает "OpRayQueryGetIntersectionGeometryIndexKHR"
9399   Ветка SpvOpRayQueryGetIntersectionPrimitiveIndexKHR
9400     Возвращает "OpRayQueryGetIntersectionPrimitiveIndexKHR"
9401   Ветка SpvOpRayQueryGetIntersectionBarycentricsKHR
9402     Возвращает "OpRayQueryGetIntersectionBarycentricsKHR"
9403   Ветка SpvOpRayQueryGetIntersectionFrontFaceKHR
9404     Возвращает "OpRayQueryGetIntersectionFrontFaceKHR"
9405   Ветка SpvOpRayQueryGetIntersectionCandidateAABBOpaqueKHR
9406     Возвращает "OpRayQueryGetIntersectionCandidateAABBOpaqueKHR"
9407   Ветка SpvOpRayQueryGetIntersectionObjectRayDirectionKHR
9408     Возвращает "OpRayQueryGetIntersectionObjectRayDirectionKHR"
9409   Ветка SpvOpRayQueryGetIntersectionObjectRayOriginKHR
9410     Возвращает "OpRayQueryGetIntersectionObjectRayOriginKHR"
9411   Ветка SpvOpRayQueryGetWorldRayDirectionKHR
9412     Возвращает "OpRayQueryGetWorldRayDirectionKHR"
9413   Ветка SpvOpRayQueryGetWorldRayOriginKHR
9414     Возвращает "OpRayQueryGetWorldRayOriginKHR"
9415   Ветка SpvOpRayQueryGetIntersectionObjectToWorldKHR
9416     Возвращает "OpRayQueryGetIntersectionObjectToWorldKHR"
9417   Ветка SpvOpRayQueryGetIntersectionWorldToObjectKHR
9418     Возвращает "OpRayQueryGetIntersectionWorldToObjectKHR"
9419   Ветка SpvOpAtomicFAddEXT
9420     Возвращает "OpAtomicFAddEXT"
9421   Ветка SpvOpTypeBufferSurfaceINTEL
9422     Возвращает "OpTypeBufferSurfaceINTEL"
9423   Ветка SpvOpTypeStructContinuedINTEL
9424     Возвращает "OpTypeStructContinuedINTEL"
9425   Ветка SpvOpConstantCompositeContinuedINTEL
9426     Возвращает "OpConstantCompositeContinuedINTEL"
9427   Ветка SpvOpSpecConstantCompositeContinuedINTEL
9428     Возвращает "OpSpecConstantCompositeContinuedINTEL"
9429   Ветка SpvOpCompositeConstructContinuedINTEL
9430     Возвращает "OpCompositeConstructContinuedINTEL"
9431   Ветка SpvOpConvertFToBF16INTEL
9432     Возвращает "OpConvertFToBF16INTEL"
9433   Ветка SpvOpConvertBF16ToFINTEL
9434     Возвращает "OpConvertBF16ToFINTEL"
9435   Ветка SpvOpControlBarrierArriveINTEL
9436     Возвращает "OpControlBarrierArriveINTEL"
9437   Ветка SpvOpControlBarrierWaitINTEL
9438     Возвращает "OpControlBarrierWaitINTEL"
9439   Ветка SpvOpArithmeticFenceEXT
9440     Возвращает "OpArithmeticFenceEXT"
9441   Ветка SpvOpTaskSequenceCreateINTEL
9442     Возвращает "OpTaskSequenceCreateINTEL"
9443   Ветка SpvOpTaskSequenceAsyncINTEL
9444     Возвращает "OpTaskSequenceAsyncINTEL"
9445   Ветка SpvOpTaskSequenceGetINTEL
9446     Возвращает "OpTaskSequenceGetINTEL"
9447   Ветка SpvOpTaskSequenceReleaseINTEL
9448     Возвращает "OpTaskSequenceReleaseINTEL"
9449   Ветка SpvOpTypeTaskSequenceINTEL
9450     Возвращает "OpTypeTaskSequenceINTEL"
9451   Ветка SpvOpSubgroupBlockPrefetchINTEL
9452     Возвращает "OpSubgroupBlockPrefetchINTEL"
9453   Ветка SpvOpSubgroup2DBlockLoadINTEL
9454     Возвращает "OpSubgroup2DBlockLoadINTEL"
9455   Ветка SpvOpSubgroup2DBlockLoadTransformINTEL
9456     Возвращает "OpSubgroup2DBlockLoadTransformINTEL"
9457   Ветка SpvOpSubgroup2DBlockLoadTransposeINTEL
9458     Возвращает "OpSubgroup2DBlockLoadTransposeINTEL"
9459   Ветка SpvOpSubgroup2DBlockPrefetchINTEL
9460     Возвращает "OpSubgroup2DBlockPrefetchINTEL"
9461   Ветка SpvOpSubgroup2DBlockStoreINTEL
9462     Возвращает "OpSubgroup2DBlockStoreINTEL"
9463   Ветка SpvOpSubgroupMatrixMultiplyAccumulateINTEL
9464     Возвращает "OpSubgroupMatrixMultiplyAccumulateINTEL"
9465   Ветка SpvOpBitwiseFunctionINTEL
9466     Возвращает "OpBitwiseFunctionINTEL"
9467   Ветка SpvOpUntypedVariableLengthArrayINTEL
9468     Возвращает "OpUntypedVariableLengthArrayINTEL"
9469   Ветка SpvOpConditionalExtensionINTEL
9470     Возвращает "OpConditionalExtensionINTEL"
9471   Ветка SpvOpConditionalEntryPointINTEL
9472     Возвращает "OpConditionalEntryPointINTEL"
9473   Ветка SpvOpConditionalCapabilityINTEL
9474     Возвращает "OpConditionalCapabilityINTEL"
9475   Ветка SpvOpSpecConstantTargetINTEL
9476     Возвращает "OpSpecConstantTargetINTEL"
9477   Ветка SpvOpSpecConstantArchitectureINTEL
9478     Возвращает "OpSpecConstantArchitectureINTEL"
9479   Ветка SpvOpSpecConstantCapabilitiesINTEL
9480     Возвращает "OpSpecConstantCapabilitiesINTEL"
9481   Ветка SpvOpConditionalCopyObjectINTEL
9482     Возвращает "OpConditionalCopyObjectINTEL"
9483   Ветка SpvOpGroupIMulKHR
9484     Возвращает "OpGroupIMulKHR"
9485   Ветка SpvOpGroupFMulKHR
9486     Возвращает "OpGroupFMulKHR"
9487   Ветка SpvOpGroupBitwiseAndKHR
9488     Возвращает "OpGroupBitwiseAndKHR"
9489   Ветка SpvOpGroupBitwiseOrKHR
9490     Возвращает "OpGroupBitwiseOrKHR"
9491   Ветка SpvOpGroupBitwiseXorKHR
9492     Возвращает "OpGroupBitwiseXorKHR"
9493   Ветка SpvOpGroupLogicalAndKHR
9494     Возвращает "OpGroupLogicalAndKHR"
9495   Ветка SpvOpGroupLogicalOrKHR
9496     Возвращает "OpGroupLogicalOrKHR"
9497   Ветка SpvOpGroupLogicalXorKHR
9498     Возвращает "OpGroupLogicalXorKHR"
9499   Ветка SpvOpRoundFToTF32INTEL
9500     Возвращает "OpRoundFToTF32INTEL"
9501   Ветка SpvOpMaskedGatherINTEL
9502     Возвращает "OpMaskedGatherINTEL"
9503   Ветка SpvOpMaskedScatterINTEL
9504     Возвращает "OpMaskedScatterINTEL"
9505   Ветка SpvOpConvertHandleToImageINTEL
9506     Возвращает "OpConvertHandleToImageINTEL"
9507   Ветка SpvOpConvertHandleToSamplerINTEL
9508     Возвращает "OpConvertHandleToSamplerINTEL"
9509   Ветка SpvOpConvertHandleToSampledImageINTEL
9510     Возвращает "OpConvertHandleToSampledImageINTEL"
9511   Ветка default
9512     Возвращает "Unknown"
```

<a id="sym-1905004"></a>

## spvReflectCreateShaderModule

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 697 · prototype

```
SpvReflectResult spvReflectCreateShaderModule(size_t size,const void * p_code,SpvReflectShaderModule * p_module)
```

Комментарий исходника

```
! @fn spvReflectCreateShaderModule

@param  size      Size in bytes of SPIR-V code.
@param  p_code    Pointer to SPIR-V code.
@param  p_module  Pointer to an instance of SpvReflectShaderModule.
@return           SPV_REFLECT_RESULT_SUCCESS on success.
```

<a id="sym-1905005"></a>

## spvReflectCreateShaderModule2

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 712 · prototype

```
SpvReflectResult spvReflectCreateShaderModule2(SpvReflectModuleFlags flags,size_t size,const void * p_code,SpvReflectShaderModule * p_module)
```

Комментарий исходника

```
! @fn spvReflectCreateShaderModule2

@param  flags     Flags for module creations.
@param  size      Size in bytes of SPIR-V code.
@param  p_code    Pointer to SPIR-V code.
@param  p_module  Pointer to an instance of SpvReflectShaderModule.
@return           SPV_REFLECT_RESULT_SUCCESS on success.
```

<a id="sym-1905006"></a>

## spvReflectGetShaderModule

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 720 · prototype

```
spvReflectGetShaderModule(size_t size,const void * p_code,SpvReflectShaderModule * p_module)
```

Реализация для этой записи пока не установлена.

<a id="sym-1905007"></a>

## spvReflectDestroyShaderModule

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 732 · prototype

```
void spvReflectDestroyShaderModule(SpvReflectShaderModule * p_module)
```

Комментарий исходника

```
! @fn spvReflectDestroyShaderModule

@param  p_module  Pointer to an instance of SpvReflectShaderModule.
```

<a id="sym-1905008"></a>

## spvReflectGetCodeSize

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 741 · prototype

```
uint32_t spvReflectGetCodeSize(const SpvReflectShaderModule * p_module)
```

Комментарий исходника

```
! @fn spvReflectGetCodeSize

@param  p_module  Pointer to an instance of SpvReflectShaderModule.
@return           Returns the size of the SPIR-V in bytes
```

<a id="sym-1905009"></a>

## spvReflectGetCode

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 750 · prototype

```
const uint32_t * spvReflectGetCode(const SpvReflectShaderModule * p_module)
```

Комментарий исходника

```
! @fn spvReflectGetCode

@param  p_module  Pointer to an instance of SpvReflectShaderModule.
@return           Returns a const pointer to the compiled SPIR-V bytecode.
```

<a id="sym-1905010"></a>

## spvReflectGetEntryPoint

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 759 · prototype

```
const SpvReflectEntryPoint * spvReflectGetEntryPoint(const SpvReflectShaderModule * p_module,const char * entry_point)
```

Комментарий исходника

```
! @fn spvReflectGetEntryPoint

@param  p_module     Pointer to an instance of SpvReflectShaderModule.
@param  entry_point  Name of the requested entry point.
@return              Returns a const pointer to the requested entry point,
or NULL if it's not found.
```

<a id="sym-1905011"></a>

## spvReflectEnumerateDescriptorBindings

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 782 · prototype

```
SpvReflectResult spvReflectEnumerateDescriptorBindings(const SpvReflectShaderModule * p_module,uint32_t * p_count,SpvReflectDescriptorBinding ** pp_bindings)
```

Комментарий исходника

```
! @fn spvReflectEnumerateDescriptorBindings

@param  p_module     Pointer to an instance of SpvReflectShaderModule.
@param  p_count      If pp_bindings is NULL, the module's descriptor binding
count (across all descriptor sets) will be stored here.
If pp_bindings is not NULL, *p_count must contain the
module's descriptor binding count.
@param  pp_bindings  If NULL, the module's total descriptor binding count
will be written to *p_count.
If non-NULL, pp_bindings must point to an array with
p_count entries, where pointers to the module's
descriptor bindings will be written. The caller must not
free the binding pointers written to this array.
@return              If successful, returns SPV_REFLECT_RESULT_SUCCESS.
Otherwise, the error code indicates the cause of the
failure.
```

<a id="sym-1905012"></a>

## spvReflectEnumerateEntryPointDescriptorBindings

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 808 · prototype

```
SpvReflectResult spvReflectEnumerateEntryPointDescriptorBindings(const SpvReflectShaderModule * p_module,const char * entry_point,uint32_t * p_count,SpvReflectDescriptorBinding ** pp_bindings)
```

Комментарий исходника

```
! @fn spvReflectEnumerateEntryPointDescriptorBindings
@brief  Creates a listing of all descriptor bindings that are used in the
static call tree of the given entry point.
@param  p_module     Pointer to an instance of SpvReflectShaderModule.
@param  entry_point  The name of the entry point to get the descriptor bindings for.
@param  p_count      If pp_bindings is NULL, the entry point's descriptor binding
count (across all descriptor sets) will be stored here.
If pp_bindings is not NULL, *p_count must contain the
entry points's descriptor binding count.
@param  pp_bindings  If NULL, the entry point's total descriptor binding count
will be written to *p_count.
If non-NULL, pp_bindings must point to an array with
p_count entries, where pointers to the entry point's
descriptor bindings will be written. The caller must not
free the binding pointers written to this array.
@return              If successful, returns SPV_REFLECT_RESULT_SUCCESS.
Otherwise, the error code indicates the cause of the
failure.
```

<a id="sym-1905013"></a>

## spvReflectEnumerateDescriptorSets

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 833 · prototype

```
SpvReflectResult spvReflectEnumerateDescriptorSets(const SpvReflectShaderModule * p_module,uint32_t * p_count,SpvReflectDescriptorSet ** pp_sets)
```

Комментарий исходника

```
! @fn spvReflectEnumerateDescriptorSets

@param  p_module  Pointer to an instance of SpvReflectShaderModule.
@param  p_count   If pp_sets is NULL, the module's descriptor set
count will be stored here.
If pp_sets is not NULL, *p_count must contain the
module's descriptor set count.
@param  pp_sets   If NULL, the module's total descriptor set count
will be written to *p_count.
If non-NULL, pp_sets must point to an array with
p_count entries, where pointers to the module's
descriptor sets will be written. The caller must not
free the descriptor set pointers written to this array.
@return           If successful, returns SPV_REFLECT_RESULT_SUCCESS.
Otherwise, the error code indicates the cause of the
failure.
```

<a id="sym-1905014"></a>

## spvReflectEnumerateEntryPointDescriptorSets

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 859 · prototype

```
SpvReflectResult spvReflectEnumerateEntryPointDescriptorSets(const SpvReflectShaderModule * p_module,const char * entry_point,uint32_t * p_count,SpvReflectDescriptorSet ** pp_sets)
```

Комментарий исходника

```
! @fn spvReflectEnumerateEntryPointDescriptorSets
@brief  Creates a listing of all descriptor sets and their bindings that are
used in the static call tree of a given entry point.
@param  p_module    Pointer to an instance of SpvReflectShaderModule.
@param  entry_point The name of the entry point to get the descriptor bindings for.
@param  p_count     If pp_sets is NULL, the module's descriptor set
count will be stored here.
If pp_sets is not NULL, *p_count must contain the
module's descriptor set count.
@param  pp_sets     If NULL, the module's total descriptor set count
will be written to *p_count.
If non-NULL, pp_sets must point to an array with
p_count entries, where pointers to the module's
descriptor sets will be written. The caller must not
free the descriptor set pointers written to this array.
@return             If successful, returns SPV_REFLECT_RESULT_SUCCESS.
Otherwise, the error code indicates the cause of the
failure.
```

<a id="sym-1905015"></a>

## spvReflectEnumerateInterfaceVariables

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 886 · prototype

```
SpvReflectResult spvReflectEnumerateInterfaceVariables(const SpvReflectShaderModule * p_module,uint32_t * p_count,SpvReflectInterfaceVariable ** pp_variables)
```

Комментарий исходника

```
! @fn spvReflectEnumerateInterfaceVariables
@brief  If the module contains multiple entry points, this will only get
the interface variables for the first one.
@param  p_module      Pointer to an instance of SpvReflectShaderModule.
@param  p_count       If pp_variables is NULL, the module's interface variable
count will be stored here.
If pp_variables is not NULL, *p_count must contain
the module's interface variable count.
@param  pp_variables  If NULL, the module's interface variable count will be
written to *p_count.
If non-NULL, pp_variables must point to an array with
p_count entries, where pointers to the module's
interface variables will be written. The caller must not
free the interface variables written to this array.
@return               If successful, returns SPV_REFLECT_RESULT_SUCCESS.
Otherwise, the error code indicates the cause of the
failure.
```

<a id="sym-1905016"></a>

## spvReflectEnumerateEntryPointInterfaceVariables

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 911 · prototype

```
SpvReflectResult spvReflectEnumerateEntryPointInterfaceVariables(const SpvReflectShaderModule * p_module,const char * entry_point,uint32_t * p_count,SpvReflectInterfaceVariable ** pp_variables)
```

Комментарий исходника

```
! @fn spvReflectEnumerateEntryPointInterfaceVariables
@brief  Enumerate the interface variables for a given entry point.
@param  entry_point The name of the entry point to get the interface variables for.
@param  p_module      Pointer to an instance of SpvReflectShaderModule.
@param  p_count       If pp_variables is NULL, the entry point's interface variable
count will be stored here.
If pp_variables is not NULL, *p_count must contain
the entry point's interface variable count.
@param  pp_variables  If NULL, the entry point's interface variable count will be
written to *p_count.
If non-NULL, pp_variables must point to an array with
p_count entries, where pointers to the entry point's
interface variables will be written. The caller must not
free the interface variables written to this array.
@return               If successful, returns SPV_REFLECT_RESULT_SUCCESS.
Otherwise, the error code indicates the cause of the
failure.
```

<a id="sym-1905017"></a>

## spvReflectEnumerateInputVariables

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 938 · prototype

```
SpvReflectResult spvReflectEnumerateInputVariables(const SpvReflectShaderModule * p_module,uint32_t * p_count,SpvReflectInterfaceVariable ** pp_variables)
```

Комментарий исходника

```
! @fn spvReflectEnumerateInputVariables
@brief  If the module contains multiple entry points, this will only get
the input variables for the first one.
@param  p_module      Pointer to an instance of SpvReflectShaderModule.
@param  p_count       If pp_variables is NULL, the module's input variable
count will be stored here.
If pp_variables is not NULL, *p_count must contain
the module's input variable count.
@param  pp_variables  If NULL, the module's input variable count will be
written to *p_count.
If non-NULL, pp_variables must point to an array with
p_count entries, where pointers to the module's
input variables will be written. The caller must not
free the interface variables written to this array.
@return               If successful, returns SPV_REFLECT_RESULT_SUCCESS.
Otherwise, the error code indicates the cause of the
failure.
```

<a id="sym-1905018"></a>

## spvReflectEnumerateEntryPointInputVariables

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 963 · prototype

```
SpvReflectResult spvReflectEnumerateEntryPointInputVariables(const SpvReflectShaderModule * p_module,const char * entry_point,uint32_t * p_count,SpvReflectInterfaceVariable ** pp_variables)
```

Комментарий исходника

```
! @fn spvReflectEnumerateEntryPointInputVariables
@brief  Enumerate the input variables for a given entry point.
@param  entry_point The name of the entry point to get the input variables for.
@param  p_module      Pointer to an instance of SpvReflectShaderModule.
@param  p_count       If pp_variables is NULL, the entry point's input variable
count will be stored here.
If pp_variables is not NULL, *p_count must contain
the entry point's input variable count.
@param  pp_variables  If NULL, the entry point's input variable count will be
written to *p_count.
If non-NULL, pp_variables must point to an array with
p_count entries, where pointers to the entry point's
input variables will be written. The caller must not
free the interface variables written to this array.
@return               If successful, returns SPV_REFLECT_RESULT_SUCCESS.
Otherwise, the error code indicates the cause of the
failure.
```

<a id="sym-1905019"></a>

## spvReflectEnumerateOutputVariables

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 990 · prototype

```
SpvReflectResult spvReflectEnumerateOutputVariables(const SpvReflectShaderModule * p_module,uint32_t * p_count,SpvReflectInterfaceVariable ** pp_variables)
```

Комментарий исходника

```
! @fn spvReflectEnumerateOutputVariables
@brief  Note: If the module contains multiple entry points, this will only get
the output variables for the first one.
@param  p_module      Pointer to an instance of SpvReflectShaderModule.
@param  p_count       If pp_variables is NULL, the module's output variable
count will be stored here.
If pp_variables is not NULL, *p_count must contain
the module's output variable count.
@param  pp_variables  If NULL, the module's output variable count will be
written to *p_count.
If non-NULL, pp_variables must point to an array with
p_count entries, where pointers to the module's
output variables will be written. The caller must not
free the interface variables written to this array.
@return               If successful, returns SPV_REFLECT_RESULT_SUCCESS.
Otherwise, the error code indicates the cause of the
failure.
```

<a id="sym-1905020"></a>

## spvReflectEnumerateEntryPointOutputVariables

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1015 · prototype

```
SpvReflectResult spvReflectEnumerateEntryPointOutputVariables(const SpvReflectShaderModule * p_module,const char * entry_point,uint32_t * p_count,SpvReflectInterfaceVariable ** pp_variables)
```

Комментарий исходника

```
! @fn spvReflectEnumerateEntryPointOutputVariables
@brief  Enumerate the output variables for a given entry point.
@param  p_module      Pointer to an instance of SpvReflectShaderModule.
@param  entry_point   The name of the entry point to get the output variables for.
@param  p_count       If pp_variables is NULL, the entry point's output variable
count will be stored here.
If pp_variables is not NULL, *p_count must contain
the entry point's output variable count.
@param  pp_variables  If NULL, the entry point's output variable count will be
written to *p_count.
If non-NULL, pp_variables must point to an array with
p_count entries, where pointers to the entry point's
output variables will be written. The caller must not
free the interface variables written to this array.
@return               If successful, returns SPV_REFLECT_RESULT_SUCCESS.
Otherwise, the error code indicates the cause of the
failure.
```

<a id="sym-1905021"></a>

## spvReflectEnumeratePushConstantBlocks

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1043 · prototype

```
SpvReflectResult spvReflectEnumeratePushConstantBlocks(const SpvReflectShaderModule * p_module,uint32_t * p_count,SpvReflectBlockVariable ** pp_blocks)
```

Комментарий исходника

```
! @fn spvReflectEnumeratePushConstantBlocks
@brief  Note: If the module contains multiple entry points, this will only get
the push constant blocks for the first one.
@param  p_module   Pointer to an instance of SpvReflectShaderModule.
@param  p_count    If pp_blocks is NULL, the module's push constant
block count will be stored here.
If pp_blocks is not NULL, *p_count must
contain the module's push constant block count.
@param  pp_blocks  If NULL, the module's push constant block count
will be written to *p_count.
If non-NULL, pp_blocks must point to an
array with *p_count entries, where pointers to
the module's push constant blocks will be written.
The caller must not free the block variables written
to this array.
@return            If successful, returns SPV_REFLECT_RESULT_SUCCESS.
Otherwise, the error code indicates the cause of the
failure.
```

<a id="sym-1905022"></a>

## spvReflectEnumeratePushConstants

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1049 · prototype

```
spvReflectEnumeratePushConstants(const SpvReflectShaderModule * p_module,uint32_t * p_count,SpvReflectBlockVariable ** pp_blocks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1905023"></a>

## spvReflectEnumerateEntryPointPushConstantBlocks

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1075 · prototype

```
SpvReflectResult spvReflectEnumerateEntryPointPushConstantBlocks(const SpvReflectShaderModule * p_module,const char * entry_point,uint32_t * p_count,SpvReflectBlockVariable ** pp_blocks)
```

Комментарий исходника

```
! @fn spvReflectEnumerateEntryPointPushConstantBlocks
@brief  Enumerate the push constant blocks used in the static call tree of a
given entry point.
@param  p_module   Pointer to an instance of SpvReflectShaderModule.
@param  p_count    If pp_blocks is NULL, the entry point's push constant
block count will be stored here.
If pp_blocks is not NULL, *p_count must
contain the entry point's push constant block count.
@param  pp_blocks  If NULL, the entry point's push constant block count
will be written to *p_count.
If non-NULL, pp_blocks must point to an
array with *p_count entries, where pointers to
the entry point's push constant blocks will be written.
The caller must not free the block variables written
to this array.
@return            If successful, returns SPV_REFLECT_RESULT_SUCCESS.
Otherwise, the error code indicates the cause of the
failure.
```

<a id="sym-1905024"></a>

## spvReflectEnumerateSpecializationConstants

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1096 · prototype

```
SpvReflectResult spvReflectEnumerateSpecializationConstants(const SpvReflectShaderModule * p_module,uint32_t * p_count,SpvReflectSpecializationConstant ** pp_constants)
```

Комментарий исходника

```
! @fn spvReflectEnumerateSpecializationConstants
@param  p_module      Pointer to an instance of SpvReflectShaderModule.
@param  p_count       If pp_blocks is NULL, the module's specialization constant
count will be stored here. If pp_blocks is not NULL, *p_count
must contain the module's specialization constant count.
@param  pp_constants  If NULL, the module's specialization constant count
will be written to *p_count. If non-NULL, pp_blocks must
point to an array with *p_count entries, where pointers to
the module's specialization constant blocks will be written.
The caller must not free the  variables written to this array.
@return               If successful, returns SPV_REFLECT_RESULT_SUCCESS.
Otherwise, the error code indicates the cause of the failure.
```

<a id="sym-1905025"></a>

## spvReflectGetDescriptorBinding

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1124 · prototype

```
const SpvReflectDescriptorBinding * spvReflectGetDescriptorBinding(const SpvReflectShaderModule * p_module,uint32_t binding_number,uint32_t set_number,SpvReflectResult * p_result)
```

Комментарий исходника

```
! @fn spvReflectGetDescriptorBinding

@param  p_module        Pointer to an instance of SpvReflectShaderModule.
@param  binding_number  The "binding" value of the requested descriptor
binding.
@param  set_number      The "set" value of the requested descriptor binding.
@param  p_result        If successful, SPV_REFLECT_RESULT_SUCCESS will be
written to *p_result. Otherwise, a error code
indicating the cause of the failure will be stored
here.
@return                 If the module contains a descriptor binding that
matches the provided [binding_number, set_number]
values, a pointer to that binding is returned. The
caller must not free this pointer.
If no match can be found, or if an unrelated error
occurs, the return value will be NULL. Detailed
error results are written to *pResult.
@note                    If the module contains multiple desriptor bindings
with the same set and binding numbers, there are
no guarantees about which binding will be returned.
```

<a id="sym-1905026"></a>

## spvReflectGetEntryPointDescriptorBinding

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1156 · prototype

```
const SpvReflectDescriptorBinding * spvReflectGetEntryPointDescriptorBinding(const SpvReflectShaderModule * p_module,const char * entry_point,uint32_t binding_number,uint32_t set_number,SpvReflectResult * p_result)
```

Комментарий исходника

```
! @fn spvReflectGetEntryPointDescriptorBinding
@brief  Get the descriptor binding with the given binding number and set
number that is used in the static call tree of a certain entry
point.
@param  p_module        Pointer to an instance of SpvReflectShaderModule.
@param  entry_point     The entry point to get the binding from.
@param  binding_number  The "binding" value of the requested descriptor
binding.
@param  set_number      The "set" value of the requested descriptor binding.
@param  p_result        If successful, SPV_REFLECT_RESULT_SUCCESS will be
written to *p_result. Otherwise, a error code
indicating the cause of the failure will be stored
here.
@return                 If the entry point contains a descriptor binding that
matches the provided [binding_number, set_number]
values, a pointer to that binding is returned. The
caller must not free this pointer.
If no match can be found, or if an unrelated error
occurs, the return value will be NULL. Detailed
error results are written to *pResult.
@note                    If the entry point contains multiple desriptor bindings
with the same set and binding numbers, there are
no guarantees about which binding will be returned.
```

<a id="sym-1905027"></a>

## spvReflectGetDescriptorSet

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1181 · prototype

```
const SpvReflectDescriptorSet * spvReflectGetDescriptorSet(const SpvReflectShaderModule * p_module,uint32_t set_number,SpvReflectResult * p_result)
```

Комментарий исходника

```
! @fn spvReflectGetDescriptorSet

@param  p_module    Pointer to an instance of SpvReflectShaderModule.
@param  set_number  The "set" value of the requested descriptor set.
@param  p_result    If successful, SPV_REFLECT_RESULT_SUCCESS will be
written to *p_result. Otherwise, a error code
indicating the cause of the failure will be stored
here.
@return             If the module contains a descriptor set with the
provided set_number, a pointer to that set is
returned. The caller must not free this pointer.
If no match can be found, or if an unrelated error
occurs, the return value will be NULL. Detailed
error results are written to *pResult.
```

<a id="sym-1905028"></a>

## spvReflectGetEntryPointDescriptorSet

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1204 · prototype

```
const SpvReflectDescriptorSet * spvReflectGetEntryPointDescriptorSet(const SpvReflectShaderModule * p_module,const char * entry_point,uint32_t set_number,SpvReflectResult * p_result)
```

Комментарий исходника

```
! @fn spvReflectGetEntryPointDescriptorSet

@param  p_module    Pointer to an instance of SpvReflectShaderModule.
@param  entry_point The entry point to get the descriptor set from.
@param  set_number  The "set" value of the requested descriptor set.
@param  p_result    If successful, SPV_REFLECT_RESULT_SUCCESS will be
written to *p_result. Otherwise, a error code
indicating the cause of the failure will be stored
here.
@return             If the entry point contains a descriptor set with the
provided set_number, a pointer to that set is
returned. The caller must not free this pointer.
If no match can be found, or if an unrelated error
occurs, the return value will be NULL. Detailed
error results are written to *pResult.
```

<a id="sym-1905029"></a>

## spvReflectGetInputVariableByLocation

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1232 · prototype

```
const SpvReflectInterfaceVariable * spvReflectGetInputVariableByLocation(const SpvReflectShaderModule * p_module,uint32_t location,SpvReflectResult * p_result)
```

Комментарий исходника

```
@fn spvReflectGetInputVariableByLocation

@param  p_module  Pointer to an instance of SpvReflectShaderModule.
@param  location  The "location" value of the requested input variable.
A location of 0xFFFFFFFF will always return NULL
with *p_result == ELEMENT_NOT_FOUND.
@param  p_result  If successful, SPV_REFLECT_RESULT_SUCCESS will be
written to *p_result. Otherwise, a error code
indicating the cause of the failure will be stored
here.
@return           If the module contains an input interface variable
with the provided location value, a pointer to that
variable is returned. The caller must not free this
pointer.
If no match can be found, or if an unrelated error
occurs, the return value will be NULL. Detailed
error results are written to *pResult.
@note
```

<a id="sym-1905030"></a>

## spvReflectGetInputVariable

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1238 · prototype

```
SPV_REFLECT_DEPRECATED ("renamed to spvReflectGetInputVariableByLocation")const SpvReflectInterfaceVariable * spvReflectGetInputVariable(const SpvReflectShaderModule * p_module,uint32_t location,SpvReflectResult * p_result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1905031"></a>

## spvReflectGetEntryPointInputVariableByLocation

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1265 · prototype

```
const SpvReflectInterfaceVariable * spvReflectGetEntryPointInputVariableByLocation(const SpvReflectShaderModule * p_module,const char * entry_point,uint32_t location,SpvReflectResult * p_result)
```

Комментарий исходника

```
@fn spvReflectGetEntryPointInputVariableByLocation

@param  p_module    Pointer to an instance of SpvReflectShaderModule.
@param  entry_point The entry point to get the input variable from.
@param  location    The "location" value of the requested input variable.
A location of 0xFFFFFFFF will always return NULL
with *p_result == ELEMENT_NOT_FOUND.
@param  p_result    If successful, SPV_REFLECT_RESULT_SUCCESS will be
written to *p_result. Otherwise, a error code
indicating the cause of the failure will be stored
here.
@return             If the entry point contains an input interface variable
with the provided location value, a pointer to that
variable is returned. The caller must not free this
pointer.
If no match can be found, or if an unrelated error
occurs, the return value will be NULL. Detailed
error results are written to *pResult.
@note
```

<a id="sym-1905032"></a>

## spvReflectGetInputVariableBySemantic

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1293 · prototype

```
const SpvReflectInterfaceVariable * spvReflectGetInputVariableBySemantic(const SpvReflectShaderModule * p_module,const char * semantic,SpvReflectResult * p_result)
```

Комментарий исходника

```
@fn spvReflectGetInputVariableBySemantic

@param  p_module  Pointer to an instance of SpvReflectShaderModule.
@param  semantic  The "semantic" value of the requested input variable.
A semantic of NULL will return NULL.
A semantic of "" will always return NULL with
p_result == ELEMENT_NOT_FOUND.
@param  p_result  If successful, SPV_REFLECT_RESULT_SUCCESS will be
written to *p_result. Otherwise, a error code
indicating the cause of the failure will be stored
here.
@return           If the module contains an input interface variable
with the provided semantic, a pointer to that
variable is returned. The caller must not free this
pointer.
If no match can be found, or if an unrelated error
occurs, the return value will be NULL. Detailed
error results are written to *pResult.
@note
```

<a id="sym-1905033"></a>

## spvReflectGetEntryPointInputVariableBySemantic

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1321 · prototype

```
const SpvReflectInterfaceVariable * spvReflectGetEntryPointInputVariableBySemantic(const SpvReflectShaderModule * p_module,const char * entry_point,const char * semantic,SpvReflectResult * p_result)
```

Комментарий исходника

```
@fn spvReflectGetEntryPointInputVariableBySemantic

@param  p_module  Pointer to an instance of SpvReflectShaderModule.
@param  entry_point The entry point to get the input variable from.
@param  semantic  The "semantic" value of the requested input variable.
A semantic of NULL will return NULL.
A semantic of "" will always return NULL with
p_result == ELEMENT_NOT_FOUND.
@param  p_result  If successful, SPV_REFLECT_RESULT_SUCCESS will be
written to *p_result. Otherwise, a error code
indicating the cause of the failure will be stored
here.
@return           If the entry point contains an input interface variable
with the provided semantic, a pointer to that
variable is returned. The caller must not free this
pointer.
If no match can be found, or if an unrelated error
occurs, the return value will be NULL. Detailed
error results are written to *pResult.
@note
```

<a id="sym-1905034"></a>

## spvReflectGetOutputVariableByLocation

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1348 · prototype

```
const SpvReflectInterfaceVariable * spvReflectGetOutputVariableByLocation(const SpvReflectShaderModule * p_module,uint32_t location,SpvReflectResult * p_result)
```

Комментарий исходника

```
@fn spvReflectGetOutputVariableByLocation

@param  p_module  Pointer to an instance of SpvReflectShaderModule.
@param  location  The "location" value of the requested output variable.
A location of 0xFFFFFFFF will always return NULL
with *p_result == ELEMENT_NOT_FOUND.
@param  p_result  If successful, SPV_REFLECT_RESULT_SUCCESS will be
written to *p_result. Otherwise, a error code
indicating the cause of the failure will be stored
here.
@return           If the module contains an output interface variable
with the provided location value, a pointer to that
variable is returned. The caller must not free this
pointer.
If no match can be found, or if an unrelated error
occurs, the return value will be NULL. Detailed
error results are written to *pResult.
@note
```

<a id="sym-1905035"></a>

## spvReflectGetOutputVariable

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1354 · prototype

```
SPV_REFLECT_DEPRECATED ("renamed to spvReflectGetOutputVariableByLocation")const SpvReflectInterfaceVariable * spvReflectGetOutputVariable(const SpvReflectShaderModule * p_module,uint32_t location,SpvReflectResult * p_result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1905036"></a>

## spvReflectGetEntryPointOutputVariableByLocation

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1381 · prototype

```
const SpvReflectInterfaceVariable * spvReflectGetEntryPointOutputVariableByLocation(const SpvReflectShaderModule * p_module,const char * entry_point,uint32_t location,SpvReflectResult * p_result)
```

Комментарий исходника

```
@fn spvReflectGetEntryPointOutputVariableByLocation

@param  p_module     Pointer to an instance of SpvReflectShaderModule.
@param  entry_point  The entry point to get the output variable from.
@param  location     The "location" value of the requested output variable.
A location of 0xFFFFFFFF will always return NULL
with *p_result == ELEMENT_NOT_FOUND.
@param  p_result     If successful, SPV_REFLECT_RESULT_SUCCESS will be
written to *p_result. Otherwise, a error code
indicating the cause of the failure will be stored
here.
@return              If the entry point contains an output interface variable
with the provided location value, a pointer to that
variable is returned. The caller must not free this
pointer.
If no match can be found, or if an unrelated error
occurs, the return value will be NULL. Detailed
error results are written to *pResult.
@note
```

<a id="sym-1905037"></a>

## spvReflectGetOutputVariableBySemantic

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1409 · prototype

```
const SpvReflectInterfaceVariable * spvReflectGetOutputVariableBySemantic(const SpvReflectShaderModule * p_module,const char * semantic,SpvReflectResult * p_result)
```

Комментарий исходника

```
@fn spvReflectGetOutputVariableBySemantic

@param  p_module  Pointer to an instance of SpvReflectShaderModule.
@param  semantic  The "semantic" value of the requested output variable.
A semantic of NULL will return NULL.
A semantic of "" will always return NULL with
p_result == ELEMENT_NOT_FOUND.
@param  p_result  If successful, SPV_REFLECT_RESULT_SUCCESS will be
written to *p_result. Otherwise, a error code
indicating the cause of the failure will be stored
here.
@return           If the module contains an output interface variable
with the provided semantic, a pointer to that
variable is returned. The caller must not free this
pointer.
If no match can be found, or if an unrelated error
occurs, the return value will be NULL. Detailed
error results are written to *pResult.
@note
```

<a id="sym-1905038"></a>

## spvReflectGetEntryPointOutputVariableBySemantic

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1437 · prototype

```
const SpvReflectInterfaceVariable * spvReflectGetEntryPointOutputVariableBySemantic(const SpvReflectShaderModule * p_module,const char * entry_point,const char * semantic,SpvReflectResult * p_result)
```

Комментарий исходника

```
@fn spvReflectGetEntryPointOutputVariableBySemantic

@param  p_module  Pointer to an instance of SpvReflectShaderModule.
@param  entry_point  The entry point to get the output variable from.
@param  semantic  The "semantic" value of the requested output variable.
A semantic of NULL will return NULL.
A semantic of "" will always return NULL with
p_result == ELEMENT_NOT_FOUND.
@param  p_result  If successful, SPV_REFLECT_RESULT_SUCCESS will be
written to *p_result. Otherwise, a error code
indicating the cause of the failure will be stored
here.
@return           If the entry point contains an output interface variable
with the provided semantic, a pointer to that
variable is returned. The caller must not free this
pointer.
If no match can be found, or if an unrelated error
occurs, the return value will be NULL. Detailed
error results are written to *pResult.
@note
```

<a id="sym-1905039"></a>

## spvReflectGetPushConstantBlock

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1461 · prototype

```
const SpvReflectBlockVariable * spvReflectGetPushConstantBlock(const SpvReflectShaderModule * p_module,uint32_t index,SpvReflectResult * p_result)
```

Комментарий исходника

```
! @fn spvReflectGetPushConstantBlock

@param  p_module  Pointer to an instance of SpvReflectShaderModule.
@param  index     The index of the desired block within the module's
array of push constant blocks.
@param  p_result  If successful, SPV_REFLECT_RESULT_SUCCESS will be
written to *p_result. Otherwise, a error code
indicating the cause of the failure will be stored
here.
@return           If the provided index is within range, a pointer to
the corresponding push constant block is returned.
The caller must not free this pointer.
If no match can be found, or if an unrelated error
occurs, the return value will be NULL. Detailed
error results are written to *pResult.
```

<a id="sym-1905040"></a>

## spvReflectGetPushConstant

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1467 · prototype

```
SPV_REFLECT_DEPRECATED ("renamed to spvReflectGetPushConstantBlock")const SpvReflectBlockVariable * spvReflectGetPushConstant(const SpvReflectShaderModule * p_module,uint32_t index,SpvReflectResult * p_result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1905041"></a>

## spvReflectGetEntryPointPushConstantBlock

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1492 · prototype

```
const SpvReflectBlockVariable * spvReflectGetEntryPointPushConstantBlock(const SpvReflectShaderModule * p_module,const char * entry_point,SpvReflectResult * p_result)
```

Комментарий исходника

```
! @fn spvReflectGetEntryPointPushConstantBlock
@brief  Get the push constant block corresponding to the given entry point.
As by the Vulkan specification there can be no more than one push
constant block used by a given entry point, so if there is one it will
be returned, otherwise NULL will be returned.
@param  p_module     Pointer to an instance of SpvReflectShaderModule.
@param  entry_point  The entry point to get the push constant block from.
@param  p_result     If successful, SPV_REFLECT_RESULT_SUCCESS will be
written to *p_result. Otherwise, a error code
indicating the cause of the failure will be stored
here.
@return              If the provided index is within range, a pointer to
the corresponding push constant block is returned.
The caller must not free this pointer.
If no match can be found, or if an unrelated error
occurs, the return value will be NULL. Detailed
error results are written to *pResult.
```

<a id="sym-1905042"></a>

## spvReflectChangeDescriptorBindingNumbers

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1522 · prototype

```
SpvReflectResult spvReflectChangeDescriptorBindingNumbers(SpvReflectShaderModule * p_module,const SpvReflectDescriptorBinding * p_binding,uint32_t new_binding_number,uint32_t new_set_number)
```

Комментарий исходника

```
! @fn spvReflectChangeDescriptorBindingNumbers
@brief  Assign new set and/or binding numbers to a descriptor binding.
In addition to updating the reflection data, this function modifies
the underlying SPIR-V bytecode. The updated code can be retrieved
with spvReflectGetCode().  If the binding is used in multiple
entry points within the module, it will be changed in all of them.
@param  p_module            Pointer to an instance of SpvReflectShaderModule.
@param  p_binding           Pointer to the descriptor binding to modify.
@param  new_binding_number  The new binding number to assign to the
provided descriptor binding.
To leave the binding number unchanged, pass
SPV_REFLECT_BINDING_NUMBER_DONT_CHANGE.
@param  new_set_number      The new set number to assign to the
provided descriptor binding. Successfully changing
a descriptor binding's set number invalidates all
existing SpvReflectDescriptorBinding and
SpvReflectDescriptorSet pointers from this module.
To leave the set number unchanged, pass
SPV_REFLECT_SET_NUMBER_DONT_CHANGE.
@return                     If successful, returns SPV_REFLECT_RESULT_SUCCESS.
Otherwise, the error code indicates the cause of
the failure.
```

<a id="sym-1905043"></a>

## spvReflectChangeDescriptorBindingNumber

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1529 · prototype

```
spvReflectChangeDescriptorBindingNumber(SpvReflectShaderModule * p_module,const SpvReflectDescriptorBinding * p_descriptor_binding,uint32_t new_binding_number,uint32_t optional_new_set_number)
```

Реализация для этой записи пока не установлена.

<a id="sym-1905044"></a>

## spvReflectChangeDescriptorSetNumber

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1558 · prototype

```
SpvReflectResult spvReflectChangeDescriptorSetNumber(SpvReflectShaderModule * p_module,const SpvReflectDescriptorSet * p_set,uint32_t new_set_number)
```

Комментарий исходника

```
! @fn spvReflectChangeDescriptorSetNumber
@brief  Assign a new set number to an entire descriptor set (including
all descriptor bindings in that set).
In addition to updating the reflection data, this function modifies
the underlying SPIR-V bytecode. The updated code can be retrieved
with spvReflectGetCode().  If the descriptor set is used in
multiple entry points within the module, it will be modified in all
of them.
@param  p_module        Pointer to an instance of SpvReflectShaderModule.
@param  p_set           Pointer to the descriptor binding to modify.
@param  new_set_number  The new set number to assign to the
provided descriptor set, and all its descriptor
bindings. Successfully changing a descriptor
binding's set number invalidates all existing
SpvReflectDescriptorBinding and
SpvReflectDescriptorSet pointers from this module.
To leave the set number unchanged, pass
SPV_REFLECT_SET_NUMBER_DONT_CHANGE.
@return                 If successful, returns SPV_REFLECT_RESULT_SUCCESS.
Otherwise, the error code indicates the cause of
the failure.
```

<a id="sym-1905045"></a>

## spvReflectChangeInputVariableLocation

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1581 · prototype

```
SpvReflectResult spvReflectChangeInputVariableLocation(SpvReflectShaderModule * p_module,const SpvReflectInterfaceVariable * p_input_variable,uint32_t new_location)
```

Комментарий исходника

```
! @fn spvReflectChangeInputVariableLocation
@brief  Assign a new location to an input interface variable.
In addition to updating the reflection data, this function modifies
the underlying SPIR-V bytecode. The updated code can be retrieved
with spvReflectGetCode().
It is the caller's responsibility to avoid assigning the same
location to multiple input variables.  If the input variable is used
by multiple entry points in the module, it will be changed in all of
them.
@param  p_module          Pointer to an instance of SpvReflectShaderModule.
@param  p_input_variable  Pointer to the input variable to update.
@param  new_location      The new location to assign to p_input_variable.
@return                   If successful, returns SPV_REFLECT_RESULT_SUCCESS.
Otherwise, the error code indicates the cause of
the failure.
```

<a id="sym-1905046"></a>

## spvReflectChangeOutputVariableLocation

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1605 · prototype

```
SpvReflectResult spvReflectChangeOutputVariableLocation(SpvReflectShaderModule * p_module,const SpvReflectInterfaceVariable * p_output_variable,uint32_t new_location)
```

Комментарий исходника

```
! @fn spvReflectChangeOutputVariableLocation
@brief  Assign a new location to an output interface variable.
In addition to updating the reflection data, this function modifies
the underlying SPIR-V bytecode. The updated code can be retrieved
with spvReflectGetCode().
It is the caller's responsibility to avoid assigning the same
location to multiple output variables.  If the output variable is used
by multiple entry points in the module, it will be changed in all of
them.
@param  p_module          Pointer to an instance of SpvReflectShaderModule.
@param  p_output_variable Pointer to the output variable to update.
@param  new_location      The new location to assign to p_output_variable.
@return                   If successful, returns SPV_REFLECT_RESULT_SUCCESS.
Otherwise, the error code indicates the cause of
the failure.
```

<a id="sym-1905047"></a>

## spvReflectChangeEntryPointName

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1626 · prototype

```
SpvReflectResult spvReflectChangeEntryPointName(SpvReflectShaderModule * p_module,uint32_t index,const char * new_name)
```

Комментарий исходника

```
! @fn spvReflectChangeEntryPointName
@brief  Assign a new name to the specified entry point.
In addition to updating the reflection data, this function modifies
the underlying SPIR-V bytecode. The updated code can be retrieved
with spvReflectGetCode().
It is the caller's responsibility to avoid assigning the same
name to multiple entry points.
@param  p_module  Pointer to an instance of SpvReflectShaderModule.
@param  index     Pointer to the output variable to update.
@param  new_name  The new name to assign to the specified entry point.
@return           If successful, returns SPV_REFLECT_RESULT_SUCCESS.
Otherwise, the error code indicates the cause of
the failure.
```

<a id="sym-1905048"></a>

## spvReflectSourceLanguage

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1639 · prototype

```
const char * spvReflectSourceLanguage(SpvSourceLanguage source_lang)
```

Комментарий исходника

```
! @fn spvReflectSourceLanguage

@param  source_lang  The source language code.
@return Returns string of source language specified in \a source_lang.
The caller must not free the memory associated with this string.
```

<a id="sym-1905049"></a>

## spvReflectBlockVariableTypeName

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1647 · prototype

```
const char * spvReflectBlockVariableTypeName(const SpvReflectBlockVariable * p_var)
```

Комментарий исходника

```
! @fn spvReflectBlockVariableTypeName

@param  p_var Pointer to block variable.
@return Returns string of block variable's type description type name
or NULL if p_var is NULL.
```

<a id="sym-1905050"></a>

## spv_reflect::ShaderModule::ShaderModule

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1667 · prototype

```
spv_reflect::ShaderModule::ShaderModule()
```

[Разбор связанной реализации](symbols-1906.md#sym-1905107)

<a id="sym-1905051"></a>

## spv_reflect::ShaderModule::ShaderModule

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1668 · prototype

```
spv_reflect::ShaderModule::ShaderModule(size_t size,const void * p_code,SpvReflectModuleFlags flags=SPV_REFLECT_MODULE_FLAG_NONE)
```

[Разбор связанной реализации](symbols-1906.md#sym-1905108)

<a id="sym-1905052"></a>

## spv_reflect::ShaderModule::ShaderModule

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1669 · prototype

```
spv_reflect::ShaderModule::ShaderModule(const std::vector<uint8_t> & code,SpvReflectModuleFlags flags=SPV_REFLECT_MODULE_FLAG_NONE)
```

[Разбор связанной реализации](symbols-1906.md#sym-1905109)

<a id="sym-1905053"></a>

## spv_reflect::ShaderModule::ShaderModule

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1670 · prototype

```
spv_reflect::ShaderModule::ShaderModule(const std::vector<uint32_t> & code,SpvReflectModuleFlags flags=SPV_REFLECT_MODULE_FLAG_NONE)
```

[Разбор связанной реализации](symbols-1906.md#sym-1905110)

<a id="sym-1905054"></a>

## spv_reflect::ShaderModule::~ShaderModule

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1671 · prototype

```
spv_reflect::ShaderModule::~ShaderModule()
```

[Разбор связанной реализации](symbols-1906.md#sym-1905111)

<a id="sym-1905055"></a>

## spv_reflect::ShaderModule::ShaderModule

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1673 · prototype

```
spv_reflect::ShaderModule::ShaderModule(ShaderModule && other)
```

[Разбор связанной реализации](symbols-1906.md#sym-1905112)

<a id="sym-1905056"></a>

## spv_reflect::ShaderModule::operator =

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1674 · prototype

```
ShaderModule & spv_reflect::ShaderModule::operator =(ShaderModule && other)
```

[Разбор связанной реализации](symbols-1906.md#sym-1905113)

<a id="sym-1905057"></a>

## spv_reflect::ShaderModule::GetResult

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1676 · prototype

```
SpvReflectResult spv_reflect::ShaderModule::GetResult() const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905114)

<a id="sym-1905058"></a>

## spv_reflect::ShaderModule::GetShaderModule

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1678 · prototype

```
const SpvReflectShaderModule & spv_reflect::ShaderModule::GetShaderModule() const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905115)

<a id="sym-1905059"></a>

## spv_reflect::ShaderModule::GetCodeSize

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1680 · prototype

```
uint32_t spv_reflect::ShaderModule::GetCodeSize() const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905116)

<a id="sym-1905060"></a>

## spv_reflect::ShaderModule::GetCode

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1681 · prototype

```
const uint32_t * spv_reflect::ShaderModule::GetCode() const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905117)

<a id="sym-1905061"></a>

## spv_reflect::ShaderModule::GetEntryPointName

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1683 · prototype

```
const char * spv_reflect::ShaderModule::GetEntryPointName() const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905118)

<a id="sym-1905062"></a>

## spv_reflect::ShaderModule::GetSourceFile

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1685 · prototype

```
const char * spv_reflect::ShaderModule::GetSourceFile() const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905119)

<a id="sym-1905063"></a>

## spv_reflect::ShaderModule::GetEntryPointCount

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1687 · prototype

```
uint32_t spv_reflect::ShaderModule::GetEntryPointCount() const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905120)

<a id="sym-1905064"></a>

## spv_reflect::ShaderModule::GetEntryPointName

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1688 · prototype

```
const char * spv_reflect::ShaderModule::GetEntryPointName(uint32_t index) const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905121)

<a id="sym-1905065"></a>

## spv_reflect::ShaderModule::GetEntryPointShaderStage

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1689 · prototype

```
SpvReflectShaderStageFlagBits spv_reflect::ShaderModule::GetEntryPointShaderStage(uint32_t index) const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905122)

<a id="sym-1905066"></a>

## spv_reflect::ShaderModule::GetShaderStage

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1691 · prototype

```
SpvReflectShaderStageFlagBits spv_reflect::ShaderModule::GetShaderStage() const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905123)

<a id="sym-1905067"></a>

## spv_reflect::ShaderModule::GetVulkanShaderStage

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1693 · function

```
spv_reflect::ShaderModule::GetVulkanShaderStage() const
```

Возвращает результат GetShaderStage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1693–1695

```
1694 Возвращает GetShaderStage()
```

<a id="sym-1905068"></a>

## spv_reflect::ShaderModule::EnumerateDescriptorBindings

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1697 · prototype

```
SpvReflectResult spv_reflect::ShaderModule::EnumerateDescriptorBindings(uint32_t * p_count,SpvReflectDescriptorBinding ** pp_bindings) const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905124)

<a id="sym-1905069"></a>

## spv_reflect::ShaderModule::EnumerateEntryPointDescriptorBindings

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1698 · prototype

```
SpvReflectResult spv_reflect::ShaderModule::EnumerateEntryPointDescriptorBindings(const char * entry_point,uint32_t * p_count,SpvReflectDescriptorBinding ** pp_bindings) const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905125)

<a id="sym-1905070"></a>

## spv_reflect::ShaderModule::EnumerateDescriptorSets

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1699 · prototype

```
SpvReflectResult spv_reflect::ShaderModule::EnumerateDescriptorSets(uint32_t * p_count,SpvReflectDescriptorSet ** pp_sets) const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905126)

<a id="sym-1905071"></a>

## spv_reflect::ShaderModule::EnumerateEntryPointDescriptorSets

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1700 · prototype

```
SpvReflectResult spv_reflect::ShaderModule::EnumerateEntryPointDescriptorSets(const char * entry_point,uint32_t * p_count,SpvReflectDescriptorSet ** pp_sets) const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905127)

<a id="sym-1905072"></a>

## spv_reflect::ShaderModule::EnumerateInterfaceVariables

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1701 · prototype

```
SpvReflectResult spv_reflect::ShaderModule::EnumerateInterfaceVariables(uint32_t * p_count,SpvReflectInterfaceVariable ** pp_variables) const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905128)

<a id="sym-1905073"></a>

## spv_reflect::ShaderModule::EnumerateEntryPointInterfaceVariables

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1702 · prototype

```
SpvReflectResult spv_reflect::ShaderModule::EnumerateEntryPointInterfaceVariables(const char * entry_point,uint32_t * p_count,SpvReflectInterfaceVariable ** pp_variables) const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905129)

<a id="sym-1905074"></a>

## spv_reflect::ShaderModule::EnumerateInputVariables

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1703 · prototype

```
SpvReflectResult spv_reflect::ShaderModule::EnumerateInputVariables(uint32_t * p_count,SpvReflectInterfaceVariable ** pp_variables) const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905130)

<a id="sym-1905075"></a>

## spv_reflect::ShaderModule::EnumerateEntryPointInputVariables

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1704 · prototype

```
SpvReflectResult spv_reflect::ShaderModule::EnumerateEntryPointInputVariables(const char * entry_point,uint32_t * p_count,SpvReflectInterfaceVariable ** pp_variables) const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905131)

<a id="sym-1905076"></a>

## spv_reflect::ShaderModule::EnumerateOutputVariables

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1705 · prototype

```
SpvReflectResult spv_reflect::ShaderModule::EnumerateOutputVariables(uint32_t * p_count,SpvReflectInterfaceVariable ** pp_variables) const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905132)

<a id="sym-1905077"></a>

## spv_reflect::ShaderModule::EnumerateEntryPointOutputVariables

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1706 · prototype

```
SpvReflectResult spv_reflect::ShaderModule::EnumerateEntryPointOutputVariables(const char * entry_point,uint32_t * p_count,SpvReflectInterfaceVariable ** pp_variables) const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905133)

<a id="sym-1905078"></a>

## spv_reflect::ShaderModule::EnumeratePushConstantBlocks

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1707 · prototype

```
SpvReflectResult spv_reflect::ShaderModule::EnumeratePushConstantBlocks(uint32_t * p_count,SpvReflectBlockVariable ** pp_blocks) const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905134)

<a id="sym-1905079"></a>

## spv_reflect::ShaderModule::EnumerateEntryPointPushConstantBlocks

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1708 · prototype

```
SpvReflectResult spv_reflect::ShaderModule::EnumerateEntryPointPushConstantBlocks(const char * entry_point,uint32_t * p_count,SpvReflectBlockVariable ** pp_blocks) const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905136)

<a id="sym-1905080"></a>

## spv_reflect::ShaderModule::EnumeratePushConstants

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1710 · function

```
spv_reflect::ShaderModule::EnumeratePushConstants(uint32_t * p_count,SpvReflectBlockVariable ** pp_blocks) const
```

Возвращает результат EnumeratePushConstantBlocks с аргументами p_count, pp_blocks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1710–1712

```
1711 Возвращает EnumeratePushConstantBlocks(p_count, pp_blocks)
```

<a id="sym-1905081"></a>

## spv_reflect::ShaderModule::EnumerateSpecializationConstants

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1713 · prototype

```
SpvReflectResult spv_reflect::ShaderModule::EnumerateSpecializationConstants(uint32_t * p_count,SpvReflectSpecializationConstant ** pp_constants) const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905135)

<a id="sym-1905082"></a>

## spv_reflect::ShaderModule::GetDescriptorBinding

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1715 · prototype

```
const SpvReflectDescriptorBinding * spv_reflect::ShaderModule::GetDescriptorBinding(uint32_t binding_number,uint32_t set_number,SpvReflectResult * p_result=nullptr) const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905137)

<a id="sym-1905083"></a>

## spv_reflect::ShaderModule::GetEntryPointDescriptorBinding

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1716 · prototype

```
const SpvReflectDescriptorBinding * spv_reflect::ShaderModule::GetEntryPointDescriptorBinding(const char * entry_point,uint32_t binding_number,uint32_t set_number,SpvReflectResult * p_result=nullptr) const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905138)

<a id="sym-1905084"></a>

## spv_reflect::ShaderModule::GetDescriptorSet

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1717 · prototype

```
const SpvReflectDescriptorSet * spv_reflect::ShaderModule::GetDescriptorSet(uint32_t set_number,SpvReflectResult * p_result=nullptr) const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905139)

<a id="sym-1905085"></a>

## spv_reflect::ShaderModule::GetEntryPointDescriptorSet

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1718 · prototype

```
const SpvReflectDescriptorSet * spv_reflect::ShaderModule::GetEntryPointDescriptorSet(const char * entry_point,uint32_t set_number,SpvReflectResult * p_result=nullptr) const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905140)

<a id="sym-1905086"></a>

## spv_reflect::ShaderModule::GetInputVariableByLocation

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1719 · prototype

```
const SpvReflectInterfaceVariable * spv_reflect::ShaderModule::GetInputVariableByLocation(uint32_t location,SpvReflectResult * p_result=nullptr) const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905141)

<a id="sym-1905087"></a>

## spv_reflect::ShaderModule::GetInputVariable

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1721 · function

```
SPV_REFLECT_DEPRECATED ("Renamed to GetInputVariableByLocation")const SpvReflectInterfaceVariable * spv_reflect::ShaderModule::GetInputVariable(uint32_t location,SpvReflectResult * p_result=nullptr) const
```

Возвращает результат GetInputVariableByLocation с аргументами location, p_result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1721–1723

```
1722 Возвращает GetInputVariableByLocation(location, p_result)
```

<a id="sym-1905088"></a>

## spv_reflect::ShaderModule::GetEntryPointInputVariableByLocation

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1724 · prototype

```
const SpvReflectInterfaceVariable * spv_reflect::ShaderModule::GetEntryPointInputVariableByLocation(const char * entry_point,uint32_t location,SpvReflectResult * p_result=nullptr) const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905143)

<a id="sym-1905089"></a>

## spv_reflect::ShaderModule::GetInputVariableBySemantic

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1725 · prototype

```
const SpvReflectInterfaceVariable * spv_reflect::ShaderModule::GetInputVariableBySemantic(const char * semantic,SpvReflectResult * p_result=nullptr) const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905142)

<a id="sym-1905090"></a>

## spv_reflect::ShaderModule::GetEntryPointInputVariableBySemantic

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1726 · prototype

```
const SpvReflectInterfaceVariable * spv_reflect::ShaderModule::GetEntryPointInputVariableBySemantic(const char * entry_point,const char * semantic,SpvReflectResult * p_result=nullptr) const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905144)

<a id="sym-1905091"></a>

## spv_reflect::ShaderModule::GetOutputVariableByLocation

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1727 · prototype

```
const SpvReflectInterfaceVariable * spv_reflect::ShaderModule::GetOutputVariableByLocation(uint32_t location,SpvReflectResult * p_result=nullptr) const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905145)

<a id="sym-1905092"></a>

## spv_reflect::ShaderModule::GetOutputVariable

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1729 · function

```
SPV_REFLECT_DEPRECATED ("Renamed to GetOutputVariableByLocation")const SpvReflectInterfaceVariable * spv_reflect::ShaderModule::GetOutputVariable(uint32_t location,SpvReflectResult * p_result=nullptr) const
```

Возвращает результат GetOutputVariableByLocation с аргументами location, p_result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1729–1731

```
1730 Возвращает GetOutputVariableByLocation(location, p_result)
```

<a id="sym-1905093"></a>

## spv_reflect::ShaderModule::GetEntryPointOutputVariableByLocation

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1732 · prototype

```
const SpvReflectInterfaceVariable * spv_reflect::ShaderModule::GetEntryPointOutputVariableByLocation(const char * entry_point,uint32_t location,SpvReflectResult * p_result=nullptr) const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905147)

<a id="sym-1905094"></a>

## spv_reflect::ShaderModule::GetOutputVariableBySemantic

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1733 · prototype

```
const SpvReflectInterfaceVariable * spv_reflect::ShaderModule::GetOutputVariableBySemantic(const char * semantic,SpvReflectResult * p_result=nullptr) const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905146)

<a id="sym-1905095"></a>

## spv_reflect::ShaderModule::GetEntryPointOutputVariableBySemantic

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1734 · prototype

```
const SpvReflectInterfaceVariable * spv_reflect::ShaderModule::GetEntryPointOutputVariableBySemantic(const char * entry_point,const char * semantic,SpvReflectResult * p_result=nullptr) const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905148)

<a id="sym-1905096"></a>

## spv_reflect::ShaderModule::GetPushConstantBlock

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1735 · prototype

```
const SpvReflectBlockVariable * spv_reflect::ShaderModule::GetPushConstantBlock(uint32_t index,SpvReflectResult * p_result=nullptr) const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905149)

<a id="sym-1905097"></a>

## spv_reflect::ShaderModule::GetPushConstant

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1737 · function

```
SPV_REFLECT_DEPRECATED ("Renamed to GetPushConstantBlock")const SpvReflectBlockVariable * spv_reflect::ShaderModule::GetPushConstant(uint32_t index,SpvReflectResult * p_result=nullptr) const
```

Возвращает результат GetPushConstantBlock с аргументами index, p_result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1737–1739

```
1738 Возвращает GetPushConstantBlock(index, p_result)
```

<a id="sym-1905098"></a>

## spv_reflect::ShaderModule::GetEntryPointPushConstantBlock

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1740 · prototype

```
const SpvReflectBlockVariable * spv_reflect::ShaderModule::GetEntryPointPushConstantBlock(const char * entry_point,SpvReflectResult * p_result=nullptr) const
```

[Разбор связанной реализации](symbols-1906.md#sym-1905150)

<a id="sym-1905099"></a>

## spv_reflect::ShaderModule::ChangeDescriptorBindingNumbers

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1742 · prototype

```
SpvReflectResult spv_reflect::ShaderModule::ChangeDescriptorBindingNumbers(const SpvReflectDescriptorBinding * p_binding,uint32_t new_binding_number=SPV_REFLECT_BINDING_NUMBER_DONT_CHANGE,uint32_t optional_new_set_number=SPV_REFLECT_SET_NUMBER_DONT_CHANGE)
```

[Разбор связанной реализации](symbols-1906.md#sym-1905151)

<a id="sym-1905100"></a>

## spv_reflect::ShaderModule::ChangeDescriptorBindingNumber

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1746 · function

```
spv_reflect::ShaderModule::ChangeDescriptorBindingNumber(const SpvReflectDescriptorBinding * p_binding,uint32_t new_binding_number=SPV_REFLECT_BINDING_NUMBER_DONT_CHANGE,uint32_t new_set_number=SPV_REFLECT_SET_NUMBER_DONT_CHANGE)
```

Возвращает результат ChangeDescriptorBindingNumbers с аргументами p_binding, new_binding_number, new_set_number. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1746–1749

```
1748 Возвращает ChangeDescriptorBindingNumbers(p_binding, new_binding_number, new_set_number)
```

<a id="sym-1905101"></a>

## spv_reflect::ShaderModule::ChangeDescriptorSetNumber

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1750 · prototype

```
SpvReflectResult spv_reflect::ShaderModule::ChangeDescriptorSetNumber(const SpvReflectDescriptorSet * p_set,uint32_t new_set_number=SPV_REFLECT_SET_NUMBER_DONT_CHANGE)
```

[Разбор связанной реализации](symbols-1906.md#sym-1905152)

<a id="sym-1905102"></a>

## spv_reflect::ShaderModule::ChangeInputVariableLocation

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1751 · prototype

```
SpvReflectResult spv_reflect::ShaderModule::ChangeInputVariableLocation(const SpvReflectInterfaceVariable * p_input_variable,uint32_t new_location)
```

[Разбор связанной реализации](symbols-1906.md#sym-1905153)

<a id="sym-1905103"></a>

## spv_reflect::ShaderModule::ChangeOutputVariableLocation

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1752 · prototype

```
SpvReflectResult spv_reflect::ShaderModule::ChangeOutputVariableLocation(const SpvReflectInterfaceVariable * p_output_variable,uint32_t new_location)
```

[Разбор связанной реализации](symbols-1906.md#sym-1905154)

<a id="sym-1905104"></a>

## spv_reflect::ShaderModule::ChangeEntryPointName

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1754 · prototype

```
SpvReflectResult spv_reflect::ShaderModule::ChangeEntryPointName(uint32_t index,const char * new_name)
```

[Разбор связанной реализации](symbols-1906.md#sym-1905155)

Комментарий исходника

```
UE Change Begin
```

<a id="sym-1905105"></a>

## spv_reflect::ShaderModule::ShaderModule

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1759 · prototype

```
spv_reflect::ShaderModule::ShaderModule(const ShaderModule &)
```

Комментарий исходника

```
Make noncopyable
```

<a id="sym-1905106"></a>

## spv_reflect::ShaderModule::operator =

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1760 · prototype

```
ShaderModule & spv_reflect::ShaderModule::operator =(const ShaderModule &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1905107"></a>

## spv_reflect::ShaderModule::ShaderModule

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1775 · function

```
spv_reflect::ShaderModule::ShaderModule()
```

AST · строки 1775–1775

```
1775 Пустое тело функции.
```

<a id="sym-1905108"></a>

## spv_reflect::ShaderModule::ShaderModule

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1784 · function

```
spv_reflect::ShaderModule::ShaderModule(size_t size,const void * p_code,SpvReflectModuleFlags flags)
```

AST · строки 1784–1790

```
1785 Записывает в m_result значение spvReflectCreateShaderModule2( flags, size, p_code, &m_module)
```

<a id="sym-1905109"></a>

## spv_reflect::ShaderModule::ShaderModule

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1797 · function

```
spv_reflect::ShaderModule::ShaderModule(const std::vector<uint8_t> & code,SpvReflectModuleFlags flags)
```

AST · строки 1797–1803

```
1798 Записывает в m_result значение spvReflectCreateShaderModule2( flags, code.size(), code.data(), &m_module)
```

<a id="sym-1905110"></a>

## spv_reflect::ShaderModule::ShaderModule

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1810 · function

```
spv_reflect::ShaderModule::ShaderModule(const std::vector<uint32_t> & code,SpvReflectModuleFlags flags)
```

AST · строки 1810–1816

```
1811 Записывает в m_result значение spvReflectCreateShaderModule2( flags, code.size() * sizeof(uint32_t), code.data(), &m_module)
```

<a id="sym-1905111"></a>

## spv_reflect::ShaderModule::~ShaderModule

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1821 · function

```
spv_reflect::ShaderModule::~ShaderModule()
```

Передаёт управление spvReflectDestroyShaderModule с аргументами &m_module. Сам вызов записан как отдельная инструкция.

AST · строки 1821–1823

```
1822 Вызывает spvReflectDestroyShaderModule(&m_module)
```

<a id="sym-1905112"></a>

## spv_reflect::ShaderModule::ShaderModule

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1826 · function

```
spv_reflect::ShaderModule::ShaderModule(ShaderModule && other)
```

AST · строки 1826–1829

```
1828 Записывает в *this значение std::move(other)
```

<a id="sym-1905113"></a>

## spv_reflect::ShaderModule::operator =

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1831 · function

```
ShaderModule & spv_reflect::ShaderModule::operator =(ShaderModule && other)
```

Границы Ctags · строки 1831–1838

```
1833 Записывает в m_result значение std::move(other.m_result)
1834 Записывает в m_module значение std::move(other.m_module)
1836 Записывает в other.m_module значение {}
1837 Возвращает *this
```

<a id="sym-1905114"></a>

## spv_reflect::ShaderModule::GetResult

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1845 · function

```
SpvReflectResult spv_reflect::ShaderModule::GetResult() const
```

AST · строки 1845–1847

```
1846 Возвращает m_result
```

<a id="sym-1905115"></a>

## spv_reflect::ShaderModule::GetShaderModule

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1855 · function

```
const SpvReflectShaderModule & spv_reflect::ShaderModule::GetShaderModule() const
```

Границы Ctags · строки 1855–1857

```
1856 Возвращает m_module
```

<a id="sym-1905116"></a>

## spv_reflect::ShaderModule::GetCodeSize

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1865 · function

```
uint32_t spv_reflect::ShaderModule::GetCodeSize() const
```

Возвращает результат spvReflectGetCodeSize с аргументами &m_module. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1865–1867

```
1866 Возвращает spvReflectGetCodeSize(&m_module)
```

<a id="sym-1905117"></a>

## spv_reflect::ShaderModule::GetCode

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1875 · function

```
const uint32_t * spv_reflect::ShaderModule::GetCode() const
```

Возвращает результат spvReflectGetCode с аргументами &m_module. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1875–1877

```
1876 Возвращает spvReflectGetCode(&m_module)
```

<a id="sym-1905118"></a>

## spv_reflect::ShaderModule::GetEntryPointName

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1885 · function

```
const char * spv_reflect::ShaderModule::GetEntryPointName() const
```

Возвращает результат this->GetEntryPointName с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1885–1887

```
1886 Возвращает this->GetEntryPointName(0)
```

<a id="sym-1905119"></a>

## spv_reflect::ShaderModule::GetSourceFile

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1894 · function

```
const char * spv_reflect::ShaderModule::GetSourceFile() const
```

AST · строки 1894–1896

```
1895 Возвращает m_module.source_file
```

<a id="sym-1905120"></a>

## spv_reflect::ShaderModule::GetEntryPointCount

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1903 · function

```
uint32_t spv_reflect::ShaderModule::GetEntryPointCount() const
```

AST · строки 1903–1905

```
1904 Возвращает m_module.entry_point_count
```

<a id="sym-1905121"></a>

## spv_reflect::ShaderModule::GetEntryPointName

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1912 · function

```
const char * spv_reflect::ShaderModule::GetEntryPointName(uint32_t index) const
```

AST · строки 1912–1914

```
1913 Возвращает m_module.entry_points[index].name
```

<a id="sym-1905122"></a>

## spv_reflect::ShaderModule::GetEntryPointShaderStage

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1921 · function

```
SpvReflectShaderStageFlagBits spv_reflect::ShaderModule::GetEntryPointShaderStage(uint32_t index) const
```

AST · строки 1921–1923

```
1922 Возвращает m_module.entry_points[index].shader_stage
```

<a id="sym-1905123"></a>

## spv_reflect::ShaderModule::GetShaderStage

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1930 · function

```
SpvReflectShaderStageFlagBits spv_reflect::ShaderModule::GetShaderStage() const
```

AST · строки 1930–1932

```
1931 Возвращает m_module.shader_stage
```

<a id="sym-1905124"></a>

## spv_reflect::ShaderModule::EnumerateDescriptorBindings

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1942 · function

```
SpvReflectResult spv_reflect::ShaderModule::EnumerateDescriptorBindings(uint32_t * p_count,SpvReflectDescriptorBinding ** pp_bindings) const
```

AST · строки 1942–1952

```
1947 Записывает в m_result значение spvReflectEnumerateDescriptorBindings( &m_module, p_count, pp_bindings)
1951 Возвращает m_result
```

<a id="sym-1905125"></a>

## spv_reflect::ShaderModule::EnumerateEntryPointDescriptorBindings

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1962 · function

```
SpvReflectResult spv_reflect::ShaderModule::EnumerateEntryPointDescriptorBindings(const char * entry_point,uint32_t * p_count,SpvReflectDescriptorBinding ** pp_bindings) const
```

AST · строки 1962–1974

```
1968 Записывает в m_result значение spvReflectEnumerateEntryPointDescriptorBindings( &m_module, entry_point, p_count, pp_bindings)
1973 Возвращает m_result
```

<a id="sym-1905126"></a>

## spv_reflect::ShaderModule::EnumerateDescriptorSets

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 1984 · function

```
SpvReflectResult spv_reflect::ShaderModule::EnumerateDescriptorSets(uint32_t * p_count,SpvReflectDescriptorSet ** pp_sets) const
```

AST · строки 1984–1994

```
1989 Записывает в m_result значение spvReflectEnumerateDescriptorSets( &m_module, p_count, pp_sets)
1993 Возвращает m_result
```

<a id="sym-1905127"></a>

## spv_reflect::ShaderModule::EnumerateEntryPointDescriptorSets

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 2004 · function

```
SpvReflectResult spv_reflect::ShaderModule::EnumerateEntryPointDescriptorSets(const char * entry_point,uint32_t * p_count,SpvReflectDescriptorSet ** pp_sets) const
```

AST · строки 2004–2016

```
2010 Записывает в m_result значение spvReflectEnumerateEntryPointDescriptorSets( &m_module, entry_point, p_count, pp_sets)
2015 Возвращает m_result
```

<a id="sym-1905128"></a>

## spv_reflect::ShaderModule::EnumerateInterfaceVariables

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 2026 · function

```
SpvReflectResult spv_reflect::ShaderModule::EnumerateInterfaceVariables(uint32_t * p_count,SpvReflectInterfaceVariable ** pp_variables) const
```

AST · строки 2026–2036

```
2031 Записывает в m_result значение spvReflectEnumerateInterfaceVariables( &m_module, p_count, pp_variables)
2035 Возвращает m_result
```

<a id="sym-1905129"></a>

## spv_reflect::ShaderModule::EnumerateEntryPointInterfaceVariables

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 2046 · function

```
SpvReflectResult spv_reflect::ShaderModule::EnumerateEntryPointInterfaceVariables(const char * entry_point,uint32_t * p_count,SpvReflectInterfaceVariable ** pp_variables) const
```

AST · строки 2046–2058

```
2052 Записывает в m_result значение spvReflectEnumerateEntryPointInterfaceVariables( &m_module, entry_point, p_count, pp_variables)
2057 Возвращает m_result
```

<a id="sym-1905130"></a>

## spv_reflect::ShaderModule::EnumerateInputVariables

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 2068 · function

```
SpvReflectResult spv_reflect::ShaderModule::EnumerateInputVariables(uint32_t * p_count,SpvReflectInterfaceVariable ** pp_variables) const
```

AST · строки 2068–2078

```
2073 Записывает в m_result значение spvReflectEnumerateInputVariables( &m_module, p_count, pp_variables)
2077 Возвращает m_result
```

<a id="sym-1905131"></a>

## spv_reflect::ShaderModule::EnumerateEntryPointInputVariables

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 2088 · function

```
SpvReflectResult spv_reflect::ShaderModule::EnumerateEntryPointInputVariables(const char * entry_point,uint32_t * p_count,SpvReflectInterfaceVariable ** pp_variables) const
```

AST · строки 2088–2100

```
2094 Записывает в m_result значение spvReflectEnumerateEntryPointInputVariables( &m_module, entry_point, p_count, pp_variables)
2099 Возвращает m_result
```

<a id="sym-1905132"></a>

## spv_reflect::ShaderModule::EnumerateOutputVariables

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 2110 · function

```
SpvReflectResult spv_reflect::ShaderModule::EnumerateOutputVariables(uint32_t * p_count,SpvReflectInterfaceVariable ** pp_variables) const
```

AST · строки 2110–2120

```
2115 Записывает в m_result значение spvReflectEnumerateOutputVariables( &m_module, p_count, pp_variables)
2119 Возвращает m_result
```

<a id="sym-1905133"></a>

## spv_reflect::ShaderModule::EnumerateEntryPointOutputVariables

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 2130 · function

```
SpvReflectResult spv_reflect::ShaderModule::EnumerateEntryPointOutputVariables(const char * entry_point,uint32_t * p_count,SpvReflectInterfaceVariable ** pp_variables) const
```

AST · строки 2130–2142

```
2136 Записывает в m_result значение spvReflectEnumerateEntryPointOutputVariables( &m_module, entry_point, p_count, pp_variables)
2141 Возвращает m_result
```

<a id="sym-1905134"></a>

## spv_reflect::ShaderModule::EnumeratePushConstantBlocks

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 2152 · function

```
SpvReflectResult spv_reflect::ShaderModule::EnumeratePushConstantBlocks(uint32_t * p_count,SpvReflectBlockVariable ** pp_blocks) const
```

AST · строки 2152–2162

```
2157 Записывает в m_result значение spvReflectEnumeratePushConstantBlocks( &m_module, p_count, pp_blocks)
2161 Возвращает m_result
```

<a id="sym-1905135"></a>

## spv_reflect::ShaderModule::EnumerateSpecializationConstants

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 2169 · function

```
SpvReflectResult spv_reflect::ShaderModule::EnumerateSpecializationConstants(uint32_t * p_count,SpvReflectSpecializationConstant ** pp_constants) const
```

AST · строки 2169–2180

```
2174 Записывает в m_result значение spvReflectEnumerateSpecializationConstants( &m_module, p_count, pp_constants )
2179 Возвращает m_result
```

<a id="sym-1905136"></a>

## spv_reflect::ShaderModule::EnumerateEntryPointPushConstantBlocks

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 2190 · function

```
SpvReflectResult spv_reflect::ShaderModule::EnumerateEntryPointPushConstantBlocks(const char * entry_point,uint32_t * p_count,SpvReflectBlockVariable ** pp_blocks) const
```

AST · строки 2190–2202

```
2196 Записывает в m_result значение spvReflectEnumerateEntryPointPushConstantBlocks( &m_module, entry_point, p_count, pp_blocks)
2201 Возвращает m_result
```

<a id="sym-1905137"></a>

## spv_reflect::ShaderModule::GetDescriptorBinding

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 2213 · function

```
const SpvReflectDescriptorBinding * spv_reflect::ShaderModule::GetDescriptorBinding(uint32_t binding_number,uint32_t set_number,SpvReflectResult * p_result) const
```

Возвращает результат spvReflectGetDescriptorBinding с аргументами  &m_module, binding_number, set_number, p_result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2213–2224

```
2219 Возвращает spvReflectGetDescriptorBinding( &m_module, binding_number, set_number, p_result)
```

<a id="sym-1905138"></a>

## spv_reflect::ShaderModule::GetEntryPointDescriptorBinding

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 2235 · function

```
const SpvReflectDescriptorBinding * spv_reflect::ShaderModule::GetEntryPointDescriptorBinding(const char * entry_point,uint32_t binding_number,uint32_t set_number,SpvReflectResult * p_result) const
```

Возвращает результат spvReflectGetEntryPointDescriptorBinding с аргументами  &m_module, entry_point, binding_number, set_number, p_result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2235–2248

```
2242 Возвращает spvReflectGetEntryPointDescriptorBinding( &m_module, entry_point, binding_number, set_number, p_result)
```

<a id="sym-1905139"></a>

## spv_reflect::ShaderModule::GetDescriptorSet

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 2258 · function

```
const SpvReflectDescriptorSet * spv_reflect::ShaderModule::GetDescriptorSet(uint32_t set_number,SpvReflectResult * p_result) const
```

Возвращает результат spvReflectGetDescriptorSet с аргументами  &m_module, set_number, p_result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2258–2267

```
2263 Возвращает spvReflectGetDescriptorSet( &m_module, set_number, p_result)
```

<a id="sym-1905140"></a>

## spv_reflect::ShaderModule::GetEntryPointDescriptorSet

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 2277 · function

```
const SpvReflectDescriptorSet * spv_reflect::ShaderModule::GetEntryPointDescriptorSet(const char * entry_point,uint32_t set_number,SpvReflectResult * p_result) const
```

Возвращает результат spvReflectGetEntryPointDescriptorSet с аргументами  &m_module, entry_point, set_number, p_result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2277–2288

```
2283 Возвращает spvReflectGetEntryPointDescriptorSet( &m_module, entry_point, set_number, p_result)
```

<a id="sym-1905141"></a>

## spv_reflect::ShaderModule::GetInputVariableByLocation

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 2298 · function

```
const SpvReflectInterfaceVariable * spv_reflect::ShaderModule::GetInputVariableByLocation(uint32_t location,SpvReflectResult * p_result) const
```

Возвращает результат spvReflectGetInputVariableByLocation с аргументами  &m_module, location, p_result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2298–2307

```
2303 Возвращает spvReflectGetInputVariableByLocation( &m_module, location, p_result)
```

<a id="sym-1905142"></a>

## spv_reflect::ShaderModule::GetInputVariableBySemantic

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 2308 · function

```
const SpvReflectInterfaceVariable * spv_reflect::ShaderModule::GetInputVariableBySemantic(const char * semantic,SpvReflectResult * p_result) const
```

Возвращает результат spvReflectGetInputVariableBySemantic с аргументами  &m_module, semantic, p_result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2308–2317

```
2313 Возвращает spvReflectGetInputVariableBySemantic( &m_module, semantic, p_result)
```

<a id="sym-1905143"></a>

## spv_reflect::ShaderModule::GetEntryPointInputVariableByLocation

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 2327 · function

```
const SpvReflectInterfaceVariable * spv_reflect::ShaderModule::GetEntryPointInputVariableByLocation(const char * entry_point,uint32_t location,SpvReflectResult * p_result) const
```

Возвращает результат spvReflectGetEntryPointInputVariableByLocation с аргументами  &m_module, entry_point, location, p_result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2327–2338

```
2333 Возвращает spvReflectGetEntryPointInputVariableByLocation( &m_module, entry_point, location, p_result)
```

<a id="sym-1905144"></a>

## spv_reflect::ShaderModule::GetEntryPointInputVariableBySemantic

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 2339 · function

```
const SpvReflectInterfaceVariable * spv_reflect::ShaderModule::GetEntryPointInputVariableBySemantic(const char * entry_point,const char * semantic,SpvReflectResult * p_result) const
```

Возвращает результат spvReflectGetEntryPointInputVariableBySemantic с аргументами  &m_module, entry_point, semantic, p_result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2339–2350

```
2345 Возвращает spvReflectGetEntryPointInputVariableBySemantic( &m_module, entry_point, semantic, p_result)
```

<a id="sym-1905145"></a>

## spv_reflect::ShaderModule::GetOutputVariableByLocation

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 2360 · function

```
const SpvReflectInterfaceVariable * spv_reflect::ShaderModule::GetOutputVariableByLocation(uint32_t location,SpvReflectResult * p_result) const
```

Возвращает результат spvReflectGetOutputVariableByLocation с аргументами  &m_module, location, p_result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2360–2369

```
2365 Возвращает spvReflectGetOutputVariableByLocation( &m_module, location, p_result)
```

<a id="sym-1905146"></a>

## spv_reflect::ShaderModule::GetOutputVariableBySemantic

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 2370 · function

```
const SpvReflectInterfaceVariable * spv_reflect::ShaderModule::GetOutputVariableBySemantic(const char * semantic,SpvReflectResult * p_result) const
```

Возвращает результат spvReflectGetOutputVariableBySemantic с аргументами &m_module, semantic, p_result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2370–2378

```
2375 Возвращает spvReflectGetOutputVariableBySemantic(&m_module, semantic, p_result)
```

<a id="sym-1905147"></a>

## spv_reflect::ShaderModule::GetEntryPointOutputVariableByLocation

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 2388 · function

```
const SpvReflectInterfaceVariable * spv_reflect::ShaderModule::GetEntryPointOutputVariableByLocation(const char * entry_point,uint32_t location,SpvReflectResult * p_result) const
```

Возвращает результат spvReflectGetEntryPointOutputVariableByLocation с аргументами  &m_module, entry_point, location, p_result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2388–2399

```
2394 Возвращает spvReflectGetEntryPointOutputVariableByLocation( &m_module, entry_point, location, p_result)
```

<a id="sym-1905148"></a>

## spv_reflect::ShaderModule::GetEntryPointOutputVariableBySemantic

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 2400 · function

```
const SpvReflectInterfaceVariable * spv_reflect::ShaderModule::GetEntryPointOutputVariableBySemantic(const char * entry_point,const char * semantic,SpvReflectResult * p_result) const
```

Возвращает результат spvReflectGetEntryPointOutputVariableBySemantic с аргументами  &m_module, entry_point, semantic, p_result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2400–2411

```
2406 Возвращает spvReflectGetEntryPointOutputVariableBySemantic( &m_module, entry_point, semantic, p_result)
```

<a id="sym-1905149"></a>

## spv_reflect::ShaderModule::GetPushConstantBlock

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 2421 · function

```
const SpvReflectBlockVariable * spv_reflect::ShaderModule::GetPushConstantBlock(uint32_t index,SpvReflectResult * p_result) const
```

Возвращает результат spvReflectGetPushConstantBlock с аргументами  &m_module, index, p_result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2421–2430

```
2426 Возвращает spvReflectGetPushConstantBlock( &m_module, index, p_result)
```

<a id="sym-1905150"></a>

## spv_reflect::ShaderModule::GetEntryPointPushConstantBlock

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 2440 · function

```
const SpvReflectBlockVariable * spv_reflect::ShaderModule::GetEntryPointPushConstantBlock(const char * entry_point,SpvReflectResult * p_result) const
```

Возвращает результат spvReflectGetEntryPointPushConstantBlock с аргументами  &m_module, entry_point, p_result. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2440–2449

```
2445 Возвращает spvReflectGetEntryPointPushConstantBlock( &m_module, entry_point, p_result)
```

<a id="sym-1905151"></a>

## spv_reflect::ShaderModule::ChangeDescriptorBindingNumbers

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 2460 · function

```
SpvReflectResult spv_reflect::ShaderModule::ChangeDescriptorBindingNumbers(const SpvReflectDescriptorBinding * p_binding,uint32_t new_binding_number,uint32_t new_set_number)
```

Возвращает результат spvReflectChangeDescriptorBindingNumbers с аргументами  &m_module, p_binding, new_binding_number, new_set_number. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2460–2471

```
2466 Возвращает spvReflectChangeDescriptorBindingNumbers( &m_module, p_binding, new_binding_number, new_set_number)
```

<a id="sym-1905152"></a>

## spv_reflect::ShaderModule::ChangeDescriptorSetNumber

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 2481 · function

```
SpvReflectResult spv_reflect::ShaderModule::ChangeDescriptorSetNumber(const SpvReflectDescriptorSet * p_set,uint32_t new_set_number)
```

Возвращает результат spvReflectChangeDescriptorSetNumber с аргументами  &m_module, p_set, new_set_number. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2481–2490

```
2486 Возвращает spvReflectChangeDescriptorSetNumber( &m_module, p_set, new_set_number)
```

<a id="sym-1905153"></a>

## spv_reflect::ShaderModule::ChangeInputVariableLocation

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 2500 · function

```
SpvReflectResult spv_reflect::ShaderModule::ChangeInputVariableLocation(const SpvReflectInterfaceVariable * p_input_variable,uint32_t new_location)
```

Возвращает результат spvReflectChangeInputVariableLocation с аргументами  &m_module, p_input_variable, new_location. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2500–2508

```
2504 Возвращает spvReflectChangeInputVariableLocation( &m_module, p_input_variable, new_location)
```

<a id="sym-1905154"></a>

## spv_reflect::ShaderModule::ChangeOutputVariableLocation

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 2518 · function

```
SpvReflectResult spv_reflect::ShaderModule::ChangeOutputVariableLocation(const SpvReflectInterfaceVariable * p_output_variable,uint32_t new_location)
```

Возвращает результат spvReflectChangeOutputVariableLocation с аргументами  &m_module, p_output_variable, new_location. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2518–2526

```
2522 Возвращает spvReflectChangeOutputVariableLocation( &m_module, p_output_variable, new_location)
```

<a id="sym-1905155"></a>

## spv_reflect::ShaderModule::ChangeEntryPointName

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/spirv_reflect.h, строка 2534 · function

```
SpvReflectResult spv_reflect::ShaderModule::ChangeEntryPointName(uint32_t index,const char * new_name)
```

Возвращает результат spvReflectChangeEntryPointName с аргументами  &m_module, index, new_name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2534–2540

```
2536 Возвращает spvReflectChangeEntryPointName( &m_module, index, new_name)
```

<a id="sym-1905156"></a>

## ReadFile

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/util/stripper/io.h, строка 28 · function

```
bool ReadFile(const char * filename,const char * mode,std::vector<T> * data)
```

AST · строки 28–53

```
29 Объявляет — const int buf_size = 1024;
30 Объявляет — const bool use_file = filename && std::strcmp("-", filename);
31 Если (FILE* fp = (use_file ? fopen(filename, mode) : stdin))
32   Объявляет — T buf[buf_size];
33   Цикл с условием — while (size_t len = fread(buf, sizeof(T), buf_size, fp))
34     Вызывает data->insert(data->end(), buf, buf + len)
36   Если (ftell(fp) == -1L)
37     Если (ferror(fp))
38       Вызывает fprintf(stderr, "error: error reading file '%s'\n", filename)
39       Возвращает false
41   Иначе
42     Если (sizeof(T) != 1 && (ftell(fp) % sizeof(T)))
43       Вызывает fprintf(stderr, "error: corrupted word found in file '%s'\n", filename)
44       Возвращает false
47   Если (use_file)
47     Вызывает fclose(fp)
48 Иначе
49   Вызывает fprintf(stderr, "error: file does not exist '%s'\n", filename)
50   Возвращает false
52 Возвращает true
```

<a id="sym-1905157"></a>

## WriteFile

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/util/stripper/io.h, строка 60 · function

```
bool WriteFile(const char * filename,const char * mode,const T * data,size_t count)
```

AST · строки 60–76

```
62 Объявляет — const bool use_stdout = !filename || (filename[0] == '-' && filename[1] == '\0');
64 Если (FILE* fp = (use_stdout ? stdout : fopen(filename, mode)))
65   Объявляет — size_t written = fwrite(data, sizeof(T), count, fp);
66   Если (count != written)
67     Вызывает fprintf(stderr, "error: could not write to file '%s'\n", filename)
68     Возвращает false
70   Если (!use_stdout)
70     Вызывает fclose(fp)
71 Иначе
72   Вызывает fprintf(stderr, "error: could not open file '%s'\n", filename)
73   Возвращает false
75 Возвращает true
```

<a id="sym-1905158"></a>

## SpvStripReflect

Source/ThirdParty/SPIRV-Reflect/SPIRV-Reflect/util/stripper/stripper.h, строка 11 · prototype

```
int SpvStripReflect(uint32_t * spirv,size_t len)
```

Комментарий исходника

```
Strips SPIR-V reflection decorations in the SPIR-V binary module pointed by
|spirv|, which contains |len| words, and writes the stripped binary module
back to |spirv|. Returns the size (in words) of the processed binary module
on success; returns -1 on failure.
```

<a id="sym-1905159"></a>

## hlsl::DxilCBuffer::DxilCBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCBuffer.h, строка 21 · prototype

```
hlsl::DxilCBuffer::DxilCBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1905160"></a>

## hlsl::DxilCBuffer::~DxilCBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCBuffer.h, строка 22 · prototype

```
hlsl::DxilCBuffer::~DxilCBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1905161"></a>

## hlsl::DxilCBuffer::GetSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCBuffer.h, строка 24 · prototype

```
unsigned hlsl::DxilCBuffer::GetSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1905162"></a>

## hlsl::DxilCBuffer::SetSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCBuffer.h, строка 26 · prototype

```
void hlsl::DxilCBuffer::SetSize(unsigned InstanceSizeInBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1905163"></a>

## hlsl::CompType::CompType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 29 · prototype

```
hlsl::CompType::CompType()
```

Реализация для этой записи пока не установлена.

<a id="sym-1905164"></a>

## hlsl::CompType::CompType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 30 · prototype

```
hlsl::CompType::CompType(Kind K)
```

Реализация для этой записи пока не установлена.

<a id="sym-1905165"></a>

## hlsl::CompType::CompType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 31 · prototype

```
hlsl::CompType::CompType(unsigned int K)
```

Реализация для этой записи пока не установлена.

<a id="sym-1905166"></a>

## hlsl::CompType::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 33 · prototype

```
bool hlsl::CompType::operator ==(const CompType & o) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1905167"></a>

## hlsl::CompType::GetKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 35 · prototype

```
Kind hlsl::CompType::GetKind() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1905168"></a>

## hlsl::CompType::GetSizeInBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 36 · prototype

```
uint8_t hlsl::CompType::GetSizeInBits() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1905169"></a>

## hlsl::CompType::getInvalid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 38 · prototype

```
CompType hlsl::CompType::getInvalid()
```

Реализация для этой записи пока не установлена.

<a id="sym-1905170"></a>

## hlsl::CompType::getF16

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 39 · prototype

```
CompType hlsl::CompType::getF16()
```

Реализация для этой записи пока не установлена.

<a id="sym-1905171"></a>

## hlsl::CompType::getF32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 40 · prototype

```
CompType hlsl::CompType::getF32()
```

Реализация для этой записи пока не установлена.

<a id="sym-1905172"></a>

## hlsl::CompType::getF64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 41 · prototype

```
CompType hlsl::CompType::getF64()
```

Реализация для этой записи пока не установлена.

<a id="sym-1905173"></a>

## hlsl::CompType::getI16

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 42 · prototype

```
CompType hlsl::CompType::getI16()
```

Реализация для этой записи пока не установлена.

<a id="sym-1905174"></a>

## hlsl::CompType::getI32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 43 · prototype

```
CompType hlsl::CompType::getI32()
```

Реализация для этой записи пока не установлена.

<a id="sym-1905175"></a>

## hlsl::CompType::getI64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 44 · prototype

```
CompType hlsl::CompType::getI64()
```

Реализация для этой записи пока не установлена.

<a id="sym-1905176"></a>

## hlsl::CompType::getU16

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 45 · prototype

```
CompType hlsl::CompType::getU16()
```

Реализация для этой записи пока не установлена.

<a id="sym-1905177"></a>

## hlsl::CompType::getU32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 46 · prototype

```
CompType hlsl::CompType::getU32()
```

Реализация для этой записи пока не установлена.

<a id="sym-1905178"></a>

## hlsl::CompType::getU64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 47 · prototype

```
CompType hlsl::CompType::getU64()
```

Реализация для этой записи пока не установлена.

<a id="sym-1905179"></a>

## hlsl::CompType::getI1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 48 · prototype

```
CompType hlsl::CompType::getI1()
```

Реализация для этой записи пока не установлена.

<a id="sym-1905180"></a>

## hlsl::CompType::getSNormF16

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 49 · prototype

```
CompType hlsl::CompType::getSNormF16()
```

Реализация для этой записи пока не установлена.

<a id="sym-1905181"></a>

## hlsl::CompType::getUNormF16

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 50 · prototype

```
CompType hlsl::CompType::getUNormF16()
```

Реализация для этой записи пока не установлена.

<a id="sym-1905182"></a>

## hlsl::CompType::getSNormF32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 51 · prototype

```
CompType hlsl::CompType::getSNormF32()
```

Реализация для этой записи пока не установлена.

<a id="sym-1905183"></a>

## hlsl::CompType::getUNormF32

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 52 · prototype

```
CompType hlsl::CompType::getUNormF32()
```

Реализация для этой записи пока не установлена.

<a id="sym-1905184"></a>

## hlsl::CompType::getSNormF64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 53 · prototype

```
CompType hlsl::CompType::getSNormF64()
```

Реализация для этой записи пока не установлена.

<a id="sym-1905185"></a>

## hlsl::CompType::getUNormF64

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 54 · prototype

```
CompType hlsl::CompType::getUNormF64()
```

Реализация для этой записи пока не установлена.

<a id="sym-1905186"></a>

## hlsl::CompType::IsInvalid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 56 · prototype

```
bool hlsl::CompType::IsInvalid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1905187"></a>

## hlsl::CompType::IsFloatTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 57 · prototype

```
bool hlsl::CompType::IsFloatTy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1905188"></a>

## hlsl::CompType::IsIntTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 58 · prototype

```
bool hlsl::CompType::IsIntTy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1905189"></a>

## hlsl::CompType::IsSIntTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 59 · prototype

```
bool hlsl::CompType::IsSIntTy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1905190"></a>

## hlsl::CompType::IsUIntTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 60 · prototype

```
bool hlsl::CompType::IsUIntTy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1905191"></a>

## hlsl::CompType::IsBoolTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 61 · prototype

```
bool hlsl::CompType::IsBoolTy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1905192"></a>

## hlsl::CompType::IsSNorm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 63 · prototype

```
bool hlsl::CompType::IsSNorm() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1905193"></a>

## hlsl::CompType::IsUNorm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 64 · prototype

```
bool hlsl::CompType::IsUNorm() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1905194"></a>

## hlsl::CompType::Is64Bit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 65 · prototype

```
bool hlsl::CompType::Is64Bit() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1905195"></a>

## hlsl::CompType::Is16Bit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 66 · prototype

```
bool hlsl::CompType::Is16Bit() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1905196"></a>

## hlsl::CompType::GetBaseCompType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 69 · prototype

```
CompType hlsl::CompType::GetBaseCompType() const
```

Комментарий исходника

```
For min-precision types, returns upconverted (base) type.
```

<a id="sym-1905197"></a>

## hlsl::CompType::HasMinPrec

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 70 · prototype

```
bool hlsl::CompType::HasMinPrec() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1905198"></a>

## hlsl::CompType::GetLLVMType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 71 · prototype

```
llvm::Type * hlsl::CompType::GetLLVMType(llvm::LLVMContext & Ctx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1905199"></a>

## hlsl::CompType::GetLLVMPtrType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 72 · prototype

```
llvm::PointerType * hlsl::CompType::GetLLVMPtrType(llvm::LLVMContext & Ctx,const unsigned AddrSpace=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1905200"></a>

## hlsl::CompType::GetLLVMBaseType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 74 · prototype

```
llvm::Type * hlsl::CompType::GetLLVMBaseType(llvm::LLVMContext & Ctx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1905201"></a>

## hlsl::CompType::GetCompType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 85 · prototype

```
CompType hlsl::CompType::GetCompType(llvm::Type * type)
```

Комментарий исходника

```
Get the component type for a given llvm type.

LLVM types do not hold sign information so there is no 1-1
correspondence between llvm types and component types.
This method returns the signed version for all integer
types.

TODO: decide if we should distinguish between signed
and unsigned types in this api.
```

<a id="sym-1905202"></a>

## hlsl::CompType::GetName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 87 · prototype

```
const char * hlsl::CompType::GetName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1905203"></a>

## hlsl::CompType::GetHLSLName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCompType.h, строка 88 · prototype

```
const char * hlsl::CompType::GetHLSLName(bool MinPrecision) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1905204"></a>

## hlsl::DXIL::MakeDxilVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilConstants.h, строка 35 · function

```
unsigned hlsl::DXIL::MakeDxilVersion(unsigned DxilMajor,unsigned DxilMinor)
```

AST · строки 35–37

```
36 Возвращает 0 | (DxilMajor << 8) | (DxilMinor)
```

<a id="sym-1905205"></a>

## hlsl::DXIL::GetCurrentDxilVersion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilConstants.h, строка 38 · function

```
unsigned hlsl::DXIL::GetCurrentDxilVersion()
```

Возвращает результат MakeDxilVersion с аргументами kDxilMajor, kDxilMinor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–40

```
39 Возвращает MakeDxilVersion(kDxilMajor, kDxilMinor)
```

<a id="sym-1905206"></a>

## hlsl::DXIL::GetDxilVersionMajor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilConstants.h, строка 41 · function

```
unsigned hlsl::DXIL::GetDxilVersionMajor(unsigned DxilVersion)
```

AST · строки 41–43

```
42 Возвращает (DxilVersion >> 8) & 0xFF
```

<a id="sym-1905207"></a>

## hlsl::DXIL::GetDxilVersionMinor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilConstants.h, строка 44 · function

```
unsigned hlsl::DXIL::GetDxilVersionMinor(unsigned DxilVersion)
```

AST · строки 44–46

```
45 Возвращает DxilVersion & 0xFF
```

<a id="sym-1905208"></a>

## hlsl::DXIL::CompareVersions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilConstants.h, строка 48 · function

```
int hlsl::DXIL::CompareVersions(unsigned Major1,unsigned Minor1,unsigned Major2,unsigned Minor2)
```

AST · строки 48–61

```
50 Если (Major1 != Major2)
52   Если (Major1 == 0 || Major2 == 0)
53     Возвращает Major1 > 0 ? -1 : 1
54   Возвращает Major1 < Major2 ? -1 : 1
56 Если (Minor1 < Minor2)
57   Возвращает -1
58 Если (Minor1 > Minor2)
59   Возвращает 1
60 Возвращает 0
```

<a id="sym-1905209"></a>

## hlsl::DXIL::UpdateToMaxOfVersions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilConstants.h, строка 64 · function

```
bool hlsl::DXIL::UpdateToMaxOfVersions(unsigned & major,unsigned & minor,unsigned newMajor,unsigned newMinor)
```

AST · строки 64–77

```
66 Если (newMajor > major)
67   Записывает в major значение newMajor
68   Записывает в minor значение newMinor
69   Возвращает true
70 Иначе
70   Если (newMajor == major)
71     Если (newMinor > minor)
72       Записывает в minor значение newMinor
73       Возвращает true
76 Возвращает false
```

<a id="sym-1905210"></a>

## hlsl::DXIL::IsAnyTexture

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilConstants.h, строка 421 · function

```
bool hlsl::DXIL::IsAnyTexture(DXIL::ResourceKind ResourceKind)
```

AST · строки 421–424

```
422 Возвращает DXIL::ResourceKind::Texture1D <= ResourceKind && ResourceKind <= DXIL::ResourceKind::TextureCubeArray
```

<a id="sym-1905211"></a>

## hlsl::DXIL::IsAnyArrayTexture

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilConstants.h, строка 428 · function

```
bool hlsl::DXIL::IsAnyArrayTexture(DXIL::ResourceKind ResourceKind)
```

AST · строки 428–431

```
429 Возвращает DXIL::ResourceKind::Texture1DArray <= ResourceKind && ResourceKind <= DXIL::ResourceKind::TextureCubeArray
```

<a id="sym-1905212"></a>

## hlsl::DXIL::IsArrayKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilConstants.h, строка 435 · function

```
bool hlsl::DXIL::IsArrayKind(DXIL::ResourceKind ResourceKind)
```

AST · строки 435–438

```
436 Возвращает IsAnyArrayTexture(ResourceKind) || ResourceKind == DXIL::ResourceKind::FeedbackTexture2DArray
```

<a id="sym-1905213"></a>

## hlsl::DXIL::IsAnyTextureCube

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilConstants.h, строка 441 · function

```
bool hlsl::DXIL::IsAnyTextureCube(DXIL::ResourceKind ResourceKind)
```

AST · строки 441–444

```
442 Возвращает DXIL::ResourceKind::TextureCube == ResourceKind || DXIL::ResourceKind::TextureCubeArray == ResourceKind
```

<a id="sym-1905214"></a>

## hlsl::DXIL::IsStructuredBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilConstants.h, строка 446 · function

```
bool hlsl::DXIL::IsStructuredBuffer(DXIL::ResourceKind ResourceKind)
```

Результат определяет оператор == для левого операнда ResourceKind и правого операнда DXIL::ResourceKind::StructuredBuffer.

AST · строки 446–448

```
447 Возвращает ResourceKind == DXIL::ResourceKind::StructuredBuffer
```

<a id="sym-1905215"></a>

## hlsl::DXIL::IsTypedBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilConstants.h, строка 450 · function

```
bool hlsl::DXIL::IsTypedBuffer(DXIL::ResourceKind ResourceKind)
```

Результат определяет оператор == для левого операнда ResourceKind и правого операнда DXIL::ResourceKind::TypedBuffer.

AST · строки 450–452

```
451 Возвращает ResourceKind == DXIL::ResourceKind::TypedBuffer
```

<a id="sym-1905216"></a>

## hlsl::DXIL::IsTyped

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilConstants.h, строка 454 · function

```
bool hlsl::DXIL::IsTyped(DXIL::ResourceKind ResourceKind)
```

AST · строки 454–456

```
455 Возвращает IsTypedBuffer(ResourceKind) || IsAnyTexture(ResourceKind)
```

<a id="sym-1905217"></a>

## hlsl::DXIL::IsRawBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilConstants.h, строка 458 · function

```
bool hlsl::DXIL::IsRawBuffer(DXIL::ResourceKind ResourceKind)
```

Результат определяет оператор == для левого операнда ResourceKind и правого операнда DXIL::ResourceKind::RawBuffer.

AST · строки 458–460

```
459 Возвращает ResourceKind == DXIL::ResourceKind::RawBuffer
```

<a id="sym-1905218"></a>

## hlsl::DXIL::IsTBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilConstants.h, строка 462 · function

```
bool hlsl::DXIL::IsTBuffer(DXIL::ResourceKind ResourceKind)
```

Результат определяет оператор == для левого операнда ResourceKind и правого операнда DXIL::ResourceKind::TBuffer.

AST · строки 462–464

```
463 Возвращает ResourceKind == DXIL::ResourceKind::TBuffer
```

<a id="sym-1905219"></a>

## hlsl::DXIL::IsFeedbackTexture

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilConstants.h, строка 467 · function

```
bool hlsl::DXIL::IsFeedbackTexture(DXIL::ResourceKind ResourceKind)
```

AST · строки 467–470

```
468 Возвращает ResourceKind == DXIL::ResourceKind::FeedbackTexture2D || ResourceKind == DXIL::ResourceKind::FeedbackTexture2DArray
```

<a id="sym-1905220"></a>

## hlsl::DXIL::IsValidSubobjectKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilConstants.h, строка 1975 · function

```
bool hlsl::DXIL::IsValidSubobjectKind(SubobjectKind kind)
```

AST · строки 1975–1979

```
1976 Возвращает (kind < SubobjectKind::NumKinds && (kind <= SubobjectKind::LocalRootSignature || kind >= SubobjectKind::SubobjectToExportsAssociation))
```

<a id="sym-1905221"></a>

## hlsl::DXIL::IsValidHitGroupType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilConstants.h, строка 2035 · function

```
bool hlsl::DXIL::IsValidHitGroupType(HitGroupType type)
```

AST · строки 2035–2037

```
2036 Возвращает (type >= HitGroupType::Triangle && type < HitGroupType::LastEntry)
```

<a id="sym-1905222"></a>

## hlsl::DxilCounters::AllArrayBytes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCounters.h, строка 55 · function

```
uint32_t hlsl::DxilCounters::AllArrayBytes()
```

AST · строки 55–57

```
56 Возвращает array_local_bytes + array_static_bytes + array_tgsm_bytes
```

<a id="sym-1905223"></a>

## hlsl::DxilCounters::AllArrayAccesses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCounters.h, строка 58 · function

```
uint32_t hlsl::DxilCounters::AllArrayAccesses()
```

AST · строки 58–60

```
59 Возвращает array_local_ldst + array_static_ldst + array_tgsm_ldst
```

<a id="sym-1905224"></a>

## hlsl::CountInstructions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCounters.h, строка 63 · prototype

```
void hlsl::CountInstructions(llvm::Module & M,DxilCounters & counters)
```

Реализация для этой записи пока не установлена.

<a id="sym-1905225"></a>

## hlsl::LookupByName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilCounters.h, строка 64 · prototype

```
uint32_t * hlsl::LookupByName(llvm::StringRef name,DxilCounters & counters)
```

Реализация для этой записи пока не установлена.

<a id="sym-1905226"></a>

## hlsl::DxilEntryProps::DxilEntryProps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilEntryProps.h, строка 22 · function

```
hlsl::DxilEntryProps::DxilEntryProps(DxilFunctionProps & p,bool bUseMinPrecision)
```

AST · строки 22–23

```
23 Инициализирует — : sig(p.shaderKind, bUseMinPrecision), props(p)
23 Пустое тело функции.
```

<a id="sym-1905227"></a>

## hlsl::DxilEntryProps::DxilEntryProps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilEntryProps.h, строка 24 · function

```
hlsl::DxilEntryProps::DxilEntryProps(DxilEntryProps & p)
```

AST · строки 24–24

```
24 Инициализирует — : sig(p.sig), props(p.props)
24 Пустое тело функции.
```

<a id="sym-1905228"></a>

## hlsl::DxilWaveSize::DxilWaveSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilFunctionProps.h, строка 36 · prototype

```
hlsl::DxilWaveSize::DxilWaveSize()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1905229"></a>

## hlsl::DxilWaveSize::DxilWaveSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilFunctionProps.h, строка 37 · function

```
hlsl::DxilWaveSize::DxilWaveSize(unsigned min,unsigned max=0,unsigned preferred=0)
```

AST · строки 37–38

```
38 Инициализирует — : Min(min), Max(max), Preferred(preferred)
38 Пустое тело функции.
```

<a id="sym-1905230"></a>

## hlsl::DxilWaveSize::DxilWaveSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilFunctionProps.h, строка 39 · prototype

```
hlsl::DxilWaveSize::DxilWaveSize(const DxilWaveSize & other)
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1905231"></a>

## hlsl::DxilWaveSize::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilFunctionProps.h, строка 40 · prototype

```
DxilWaveSize & hlsl::DxilWaveSize::operator =(const DxilWaveSize & other)
```

Явное объявление · строки 40–40

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1905232"></a>

## hlsl::DxilWaveSize::operator ==

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilFunctionProps.h, строка 41 · function

```
bool hlsl::DxilWaveSize::operator ==(const DxilWaveSize & other) const
```

AST · строки 41–43

```
42 Возвращает Min == other.Min && Max == other.Max && Preferred == other.Preferred
```

<a id="sym-1905233"></a>

## hlsl::DxilWaveSize::Translate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilFunctionProps.h, строка 46 · function

```
DxilWaveSize hlsl::DxilWaveSize::Translate(unsigned min,unsigned max=0,unsigned preferred=0)
```

AST · строки 46–53

```
48 Если (max == min)
49   Записывает в max значение 0
50 Если (max == 0 && preferred == min)
51   Записывает в preferred значение 0
52 Возвращает DxilWaveSize(min, max, preferred)
```

<a id="sym-1905234"></a>

## hlsl::DxilWaveSize::IsValidValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilFunctionProps.h, строка 56 · function

```
bool hlsl::DxilWaveSize::IsValidValue(unsigned Value)
```

AST · строки 56–58

```
57 Возвращает (Value >= 4 && Value <= 128 && ((Value & (Value - 1)) == 0))
```

<a id="sym-1905235"></a>

## hlsl::DxilWaveSize::Validate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilFunctionProps.h, строка 78 · function

```
ValidationResult hlsl::DxilWaveSize::Validate() const
```

AST · строки 78–103

```
79 Если (Min == 0)
80   Если (Max != 0 || Preferred != 0)
81     Возвращает ValidationResult::MaxOrPreferredWhenUndefined
82   Иначе
84     Возвращает ValidationResult::NoRangeOrMin
85 Иначе
85   Если (!IsValidValue(Min))
86     Возвращает ValidationResult::InvalidMin
87   Иначе
87     Если (Max == 0)
88       Если (Preferred != 0)
89         Возвращает ValidationResult::PreferredWhenNoRange
90     Иначе
90       Если (!IsValidValue(Max))
91         Возвращает ValidationResult::InvalidMax
92       Иначе
92         Если (Min == Max)
93           Возвращает ValidationResult::MaxEqualsMin
94         Иначе
94           Если (Max < Min)
95             Возвращает ValidationResult::MaxLessThanMin
96           Иначе
96             Если (Preferred != 0)
97               Если (!IsValidValue(Preferred))
98                 Возвращает ValidationResult::InvalidPreferred
99               Если (Preferred < Min || Preferred > Max)
100                 Возвращает ValidationResult::PreferredOutOfRange
102 Возвращает ValidationResult::Success
```

<a id="sym-1905236"></a>

## hlsl::DxilWaveSize::IsValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilFunctionProps.h, строка 104 · function

```
bool hlsl::DxilWaveSize::IsValid() const
```

AST · строки 104–104

```
104 Возвращает Validate() == ValidationResult::Success
```

<a id="sym-1905237"></a>

## hlsl::DxilWaveSize::IsDefined

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilFunctionProps.h, строка 106 · function

```
bool hlsl::DxilWaveSize::IsDefined() const
```

Результат определяет оператор != для левого операнда Min и правого операнда 0.

AST · строки 106–106

```
106 Возвращает Min != 0
```

<a id="sym-1905238"></a>

## hlsl::DxilWaveSize::IsRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilFunctionProps.h, строка 107 · function

```
bool hlsl::DxilWaveSize::IsRange() const
```

Результат определяет оператор != для левого операнда Max и правого операнда 0.

AST · строки 107–107

```
107 Возвращает Max != 0
```

<a id="sym-1905239"></a>

## hlsl::DxilWaveSize::HasPreferred

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilFunctionProps.h, строка 108 · function

```
bool hlsl::DxilWaveSize::HasPreferred() const
```

Результат определяет оператор != для левого операнда Preferred и правого операнда 0.

AST · строки 108–108

```
108 Возвращает Preferred != 0
```

<a id="sym-1905240"></a>

## hlsl::DxilFunctionProps::DxilFunctionProps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilFunctionProps.h, строка 112 · function

```
hlsl::DxilFunctionProps::DxilFunctionProps()
```

AST · строки 112–120

```
113 Вызывает memset(&ShaderProps, 0, sizeof(ShaderProps))
114 Записывает в shaderKind значение DXIL::ShaderKind::Invalid
115 Записывает в NodeShaderID значение {}
116 Записывает в NodeShaderSharedInput значение {}
117 Вызывает memset(&Node, 0, sizeof(Node))
118 Записывает в Node.LaunchType значение DXIL::NodeLaunchType::Invalid
119 Записывает в Node.LocalRootArgumentsTableIndex значение -1
```

<a id="sym-1905241"></a>

## hlsl::DxilFunctionProps::SetSerializedRootSignature

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilFunctionProps.h, строка 195 · function

```
void hlsl::DxilFunctionProps::SetSerializedRootSignature(const uint8_t * pData,unsigned size)
```

Передаёт управление serializedRootSignature.assign с аргументами pData, pData + size. Сам вызов записан как отдельная инструкция.

AST · строки 195–197

```
196 Вызывает serializedRootSignature.assign(pData, pData + size)
```

<a id="sym-1905242"></a>

## hlsl::DxilFunctionProps::IsPS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilFunctionProps.h, строка 200 · function

```
bool hlsl::DxilFunctionProps::IsPS() const
```

Результат определяет оператор == для левого операнда shaderKind и правого операнда DXIL::ShaderKind::Pixel.

AST · строки 200–200

```
200 Возвращает shaderKind == DXIL::ShaderKind::Pixel
```

<a id="sym-1905243"></a>

## hlsl::DxilFunctionProps::IsVS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilFunctionProps.h, строка 201 · function

```
bool hlsl::DxilFunctionProps::IsVS() const
```

Результат определяет оператор == для левого операнда shaderKind и правого операнда DXIL::ShaderKind::Vertex.

AST · строки 201–201

```
201 Возвращает shaderKind == DXIL::ShaderKind::Vertex
```

<a id="sym-1905244"></a>

## hlsl::DxilFunctionProps::IsGS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilFunctionProps.h, строка 202 · function

```
bool hlsl::DxilFunctionProps::IsGS() const
```

Результат определяет оператор == для левого операнда shaderKind и правого операнда DXIL::ShaderKind::Geometry.

AST · строки 202–202

```
202 Возвращает shaderKind == DXIL::ShaderKind::Geometry
```

<a id="sym-1905245"></a>

## hlsl::DxilFunctionProps::IsHS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilFunctionProps.h, строка 203 · function

```
bool hlsl::DxilFunctionProps::IsHS() const
```

Результат определяет оператор == для левого операнда shaderKind и правого операнда DXIL::ShaderKind::Hull.

AST · строки 203–203

```
203 Возвращает shaderKind == DXIL::ShaderKind::Hull
```

<a id="sym-1905246"></a>

## hlsl::DxilFunctionProps::IsDS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilFunctionProps.h, строка 204 · function

```
bool hlsl::DxilFunctionProps::IsDS() const
```

Результат определяет оператор == для левого операнда shaderKind и правого операнда DXIL::ShaderKind::Domain.

AST · строки 204–204

```
204 Возвращает shaderKind == DXIL::ShaderKind::Domain
```

<a id="sym-1905247"></a>

## hlsl::DxilFunctionProps::IsCS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilFunctionProps.h, строка 205 · function

```
bool hlsl::DxilFunctionProps::IsCS() const
```

Результат определяет оператор == для левого операнда shaderKind и правого операнда DXIL::ShaderKind::Compute.

AST · строки 205–205

```
205 Возвращает shaderKind == DXIL::ShaderKind::Compute
```

<a id="sym-1905248"></a>

## hlsl::DxilFunctionProps::IsGraphics

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilFunctionProps.h, строка 206 · function

```
bool hlsl::DxilFunctionProps::IsGraphics() const
```

AST · строки 206–211

```
207 Возвращает (shaderKind >= DXIL::ShaderKind::Pixel && shaderKind <= DXIL::ShaderKind::Domain) || shaderKind == DXIL::ShaderKind::Mesh || shaderKind == DXIL::ShaderKind::Amplification
```

<a id="sym-1905249"></a>

## hlsl::DxilFunctionProps::IsRayGeneration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilFunctionProps.h, строка 212 · function

```
bool hlsl::DxilFunctionProps::IsRayGeneration() const
```

Результат определяет оператор == для левого операнда shaderKind и правого операнда DXIL::ShaderKind::RayGeneration.

AST · строки 212–214

```
213 Возвращает shaderKind == DXIL::ShaderKind::RayGeneration
```

<a id="sym-1905250"></a>

## hlsl::DxilFunctionProps::IsIntersection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilFunctionProps.h, строка 215 · function

```
bool hlsl::DxilFunctionProps::IsIntersection() const
```

Результат определяет оператор == для левого операнда shaderKind и правого операнда DXIL::ShaderKind::Intersection.

AST · строки 215–217

```
216 Возвращает shaderKind == DXIL::ShaderKind::Intersection
```

<a id="sym-1905251"></a>

## hlsl::DxilFunctionProps::IsAnyHit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilFunctionProps.h, строка 218 · function

```
bool hlsl::DxilFunctionProps::IsAnyHit() const
```

Результат определяет оператор == для левого операнда shaderKind и правого операнда DXIL::ShaderKind::AnyHit.

AST · строки 218–218

```
218 Возвращает shaderKind == DXIL::ShaderKind::AnyHit
```

<a id="sym-1905252"></a>

## hlsl::DxilFunctionProps::IsClosestHit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilFunctionProps.h, строка 219 · function

```
bool hlsl::DxilFunctionProps::IsClosestHit() const
```

Результат определяет оператор == для левого операнда shaderKind и правого операнда DXIL::ShaderKind::ClosestHit.

AST · строки 219–221

```
220 Возвращает shaderKind == DXIL::ShaderKind::ClosestHit
```

<a id="sym-1905253"></a>

## hlsl::DxilFunctionProps::IsMiss

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilFunctionProps.h, строка 222 · function

```
bool hlsl::DxilFunctionProps::IsMiss() const
```

Результат определяет оператор == для левого операнда shaderKind и правого операнда DXIL::ShaderKind::Miss.

AST · строки 222–222

```
222 Возвращает shaderKind == DXIL::ShaderKind::Miss
```

<a id="sym-1905254"></a>

## hlsl::DxilFunctionProps::IsCallable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilFunctionProps.h, строка 223 · function

```
bool hlsl::DxilFunctionProps::IsCallable() const
```

Результат определяет оператор == для левого операнда shaderKind и правого операнда DXIL::ShaderKind::Callable.

AST · строки 223–223

```
223 Возвращает shaderKind == DXIL::ShaderKind::Callable
```

<a id="sym-1905255"></a>

## hlsl::DxilFunctionProps::IsRay

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilFunctionProps.h, строка 224 · function

```
bool hlsl::DxilFunctionProps::IsRay() const
```

AST · строки 224–227

```
225 Возвращает (shaderKind >= DXIL::ShaderKind::RayGeneration && shaderKind <= DXIL::ShaderKind::Callable)
```

<a id="sym-1905256"></a>

## hlsl::DxilFunctionProps::IsMS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilFunctionProps.h, строка 228 · function

```
bool hlsl::DxilFunctionProps::IsMS() const
```

Результат определяет оператор == для левого операнда shaderKind и правого операнда DXIL::ShaderKind::Mesh.

AST · строки 228–228

```
228 Возвращает shaderKind == DXIL::ShaderKind::Mesh
```

<a id="sym-1905257"></a>

## hlsl::DxilFunctionProps::IsAS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilFunctionProps.h, строка 229 · function

```
bool hlsl::DxilFunctionProps::IsAS() const
```

Результат определяет оператор == для левого операнда shaderKind и правого операнда DXIL::ShaderKind::Amplification.

AST · строки 229–229

```
229 Возвращает shaderKind == DXIL::ShaderKind::Amplification
```

<a id="sym-1905258"></a>

## hlsl::DxilFunctionProps::IsNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilFunctionProps.h, строка 230 · function

```
bool hlsl::DxilFunctionProps::IsNode() const
```

AST · строки 230–233

```
231 Возвращает shaderKind == DXIL::ShaderKind::Node || Node.LaunchType != DXIL::NodeLaunchType::Invalid
```

<a id="sym-1905259"></a>

## hlsl::LlvmInst_Ret::LlvmInst_Ret

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 33 · function

```
hlsl::LlvmInst_Ret::LlvmInst_Ret(llvm::Instruction * pInstr)
```

AST · строки 33–33

```
33 Инициализирует — : Instr(pInstr)
33 Пустое тело функции.
```

<a id="sym-1905260"></a>

## hlsl::LlvmInst_Ret::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 34 · function

```
hlsl::LlvmInst_Ret::operator bool() const
```

Границы Ctags · строки 34–34

```
34 Возвращает Instr->getOpcode() == llvm::Instruction::Ret
```

<a id="sym-1905261"></a>

## hlsl::LlvmInst_Ret::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 36 · function

```
bool hlsl::LlvmInst_Ret::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-1905262"></a>

## hlsl::LlvmInst_Br::LlvmInst_Br

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 43 · function

```
hlsl::LlvmInst_Br::LlvmInst_Br(llvm::Instruction * pInstr)
```

AST · строки 43–43

```
43 Инициализирует — : Instr(pInstr)
43 Пустое тело функции.
```

<a id="sym-1905263"></a>

## hlsl::LlvmInst_Br::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 44 · function

```
hlsl::LlvmInst_Br::operator bool() const
```

Границы Ctags · строки 44–44

```
44 Возвращает Instr->getOpcode() == llvm::Instruction::Br
```

<a id="sym-1905264"></a>

## hlsl::LlvmInst_Br::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 46 · function

```
bool hlsl::LlvmInst_Br::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–46

```
46 Возвращает true
```

<a id="sym-1905265"></a>

## hlsl::LlvmInst_Switch::LlvmInst_Switch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 53 · function

```
hlsl::LlvmInst_Switch::LlvmInst_Switch(llvm::Instruction * pInstr)
```

AST · строки 53–53

```
53 Инициализирует — : Instr(pInstr)
53 Пустое тело функции.
```

<a id="sym-1905266"></a>

## hlsl::LlvmInst_Switch::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 54 · function

```
hlsl::LlvmInst_Switch::operator bool() const
```

Границы Ctags · строки 54–56

```
55 Возвращает Instr->getOpcode() == llvm::Instruction::Switch
```

<a id="sym-1905267"></a>

## hlsl::LlvmInst_Switch::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 58 · function

```
bool hlsl::LlvmInst_Switch::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 58–58

```
58 Возвращает true
```

<a id="sym-1905268"></a>

## hlsl::LlvmInst_IndirectBr::LlvmInst_IndirectBr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 65 · function

```
hlsl::LlvmInst_IndirectBr::LlvmInst_IndirectBr(llvm::Instruction * pInstr)
```

AST · строки 65–65

```
65 Инициализирует — : Instr(pInstr)
65 Пустое тело функции.
```

<a id="sym-1905269"></a>

## hlsl::LlvmInst_IndirectBr::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 66 · function

```
hlsl::LlvmInst_IndirectBr::operator bool() const
```

Границы Ctags · строки 66–68

```
67 Возвращает Instr->getOpcode() == llvm::Instruction::IndirectBr
```

<a id="sym-1905270"></a>

## hlsl::LlvmInst_IndirectBr::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 70 · function

```
bool hlsl::LlvmInst_IndirectBr::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 70–70

```
70 Возвращает false
```

<a id="sym-1905271"></a>

## hlsl::LlvmInst_Invoke::LlvmInst_Invoke

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 77 · function

```
hlsl::LlvmInst_Invoke::LlvmInst_Invoke(llvm::Instruction * pInstr)
```

AST · строки 77–77

```
77 Инициализирует — : Instr(pInstr)
77 Пустое тело функции.
```

<a id="sym-1905272"></a>

## hlsl::LlvmInst_Invoke::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 78 · function

```
hlsl::LlvmInst_Invoke::operator bool() const
```

Границы Ctags · строки 78–80

```
79 Возвращает Instr->getOpcode() == llvm::Instruction::Invoke
```

<a id="sym-1905273"></a>

## hlsl::LlvmInst_Invoke::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 82 · function

```
bool hlsl::LlvmInst_Invoke::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 82–82

```
82 Возвращает false
```

<a id="sym-1905274"></a>

## hlsl::LlvmInst_Resume::LlvmInst_Resume

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 89 · function

```
hlsl::LlvmInst_Resume::LlvmInst_Resume(llvm::Instruction * pInstr)
```

AST · строки 89–89

```
89 Инициализирует — : Instr(pInstr)
89 Пустое тело функции.
```

<a id="sym-1905275"></a>

## hlsl::LlvmInst_Resume::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 90 · function

```
hlsl::LlvmInst_Resume::operator bool() const
```

Границы Ctags · строки 90–92

```
91 Возвращает Instr->getOpcode() == llvm::Instruction::Resume
```

<a id="sym-1905276"></a>

## hlsl::LlvmInst_Resume::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 94 · function

```
bool hlsl::LlvmInst_Resume::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 94–94

```
94 Возвращает false
```

<a id="sym-1905277"></a>

## hlsl::LlvmInst_Unreachable::LlvmInst_Unreachable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 101 · function

```
hlsl::LlvmInst_Unreachable::LlvmInst_Unreachable(llvm::Instruction * pInstr)
```

AST · строки 101–101

```
101 Инициализирует — : Instr(pInstr)
101 Пустое тело функции.
```

<a id="sym-1905278"></a>

## hlsl::LlvmInst_Unreachable::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 102 · function

```
hlsl::LlvmInst_Unreachable::operator bool() const
```

Границы Ctags · строки 102–104

```
103 Возвращает Instr->getOpcode() == llvm::Instruction::Unreachable
```

<a id="sym-1905279"></a>

## hlsl::LlvmInst_Unreachable::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 106 · function

```
bool hlsl::LlvmInst_Unreachable::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 106–106

```
106 Возвращает false
```

<a id="sym-1905280"></a>

## hlsl::LlvmInst_Add::LlvmInst_Add

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 113 · function

```
hlsl::LlvmInst_Add::LlvmInst_Add(llvm::Instruction * pInstr)
```

AST · строки 113–113

```
113 Инициализирует — : Instr(pInstr)
113 Пустое тело функции.
```

<a id="sym-1905281"></a>

## hlsl::LlvmInst_Add::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 114 · function

```
hlsl::LlvmInst_Add::operator bool() const
```

Границы Ctags · строки 114–114

```
114 Возвращает Instr->getOpcode() == llvm::Instruction::Add
```

<a id="sym-1905282"></a>

## hlsl::LlvmInst_Add::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 116 · function

```
bool hlsl::LlvmInst_Add::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 116–116

```
116 Возвращает true
```

<a id="sym-1905283"></a>

## hlsl::LlvmInst_FAdd::LlvmInst_FAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 123 · function

```
hlsl::LlvmInst_FAdd::LlvmInst_FAdd(llvm::Instruction * pInstr)
```

AST · строки 123–123

```
123 Инициализирует — : Instr(pInstr)
123 Пустое тело функции.
```

<a id="sym-1905284"></a>

## hlsl::LlvmInst_FAdd::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 124 · function

```
hlsl::LlvmInst_FAdd::operator bool() const
```

Границы Ctags · строки 124–126

```
125 Возвращает Instr->getOpcode() == llvm::Instruction::FAdd
```

<a id="sym-1905285"></a>

## hlsl::LlvmInst_FAdd::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 128 · function

```
bool hlsl::LlvmInst_FAdd::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 128–128

```
128 Возвращает true
```

<a id="sym-1905286"></a>

## hlsl::LlvmInst_Sub::LlvmInst_Sub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 135 · function

```
hlsl::LlvmInst_Sub::LlvmInst_Sub(llvm::Instruction * pInstr)
```

AST · строки 135–135

```
135 Инициализирует — : Instr(pInstr)
135 Пустое тело функции.
```

<a id="sym-1905287"></a>

## hlsl::LlvmInst_Sub::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 136 · function

```
hlsl::LlvmInst_Sub::operator bool() const
```

Границы Ctags · строки 136–136

```
136 Возвращает Instr->getOpcode() == llvm::Instruction::Sub
```

<a id="sym-1905288"></a>

## hlsl::LlvmInst_Sub::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 138 · function

```
bool hlsl::LlvmInst_Sub::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 138–138

```
138 Возвращает true
```

<a id="sym-1905289"></a>

## hlsl::LlvmInst_FSub::LlvmInst_FSub

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 145 · function

```
hlsl::LlvmInst_FSub::LlvmInst_FSub(llvm::Instruction * pInstr)
```

AST · строки 145–145

```
145 Инициализирует — : Instr(pInstr)
145 Пустое тело функции.
```

<a id="sym-1905290"></a>

## hlsl::LlvmInst_FSub::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 146 · function

```
hlsl::LlvmInst_FSub::operator bool() const
```

Границы Ctags · строки 146–148

```
147 Возвращает Instr->getOpcode() == llvm::Instruction::FSub
```

<a id="sym-1905291"></a>

## hlsl::LlvmInst_FSub::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 150 · function

```
bool hlsl::LlvmInst_FSub::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 150–150

```
150 Возвращает true
```

<a id="sym-1905292"></a>

## hlsl::LlvmInst_Mul::LlvmInst_Mul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 157 · function

```
hlsl::LlvmInst_Mul::LlvmInst_Mul(llvm::Instruction * pInstr)
```

AST · строки 157–157

```
157 Инициализирует — : Instr(pInstr)
157 Пустое тело функции.
```

<a id="sym-1905293"></a>

## hlsl::LlvmInst_Mul::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 158 · function

```
hlsl::LlvmInst_Mul::operator bool() const
```

Границы Ctags · строки 158–158

```
158 Возвращает Instr->getOpcode() == llvm::Instruction::Mul
```

<a id="sym-1905294"></a>

## hlsl::LlvmInst_Mul::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 160 · function

```
bool hlsl::LlvmInst_Mul::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 160–160

```
160 Возвращает true
```

<a id="sym-1905295"></a>

## hlsl::LlvmInst_FMul::LlvmInst_FMul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 167 · function

```
hlsl::LlvmInst_FMul::LlvmInst_FMul(llvm::Instruction * pInstr)
```

AST · строки 167–167

```
167 Инициализирует — : Instr(pInstr)
167 Пустое тело функции.
```

<a id="sym-1905296"></a>

## hlsl::LlvmInst_FMul::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 168 · function

```
hlsl::LlvmInst_FMul::operator bool() const
```

Границы Ctags · строки 168–170

```
169 Возвращает Instr->getOpcode() == llvm::Instruction::FMul
```

<a id="sym-1905297"></a>

## hlsl::LlvmInst_FMul::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 172 · function

```
bool hlsl::LlvmInst_FMul::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 172–172

```
172 Возвращает true
```

<a id="sym-1905298"></a>

## hlsl::LlvmInst_UDiv::LlvmInst_UDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 179 · function

```
hlsl::LlvmInst_UDiv::LlvmInst_UDiv(llvm::Instruction * pInstr)
```

AST · строки 179–179

```
179 Инициализирует — : Instr(pInstr)
179 Пустое тело функции.
```

<a id="sym-1905299"></a>

## hlsl::LlvmInst_UDiv::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 180 · function

```
hlsl::LlvmInst_UDiv::operator bool() const
```

Границы Ctags · строки 180–182

```
181 Возвращает Instr->getOpcode() == llvm::Instruction::UDiv
```

<a id="sym-1905300"></a>

## hlsl::LlvmInst_UDiv::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 184 · function

```
bool hlsl::LlvmInst_UDiv::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 184–184

```
184 Возвращает true
```

<a id="sym-1905301"></a>

## hlsl::LlvmInst_SDiv::LlvmInst_SDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 191 · function

```
hlsl::LlvmInst_SDiv::LlvmInst_SDiv(llvm::Instruction * pInstr)
```

AST · строки 191–191

```
191 Инициализирует — : Instr(pInstr)
191 Пустое тело функции.
```

<a id="sym-1905302"></a>

## hlsl::LlvmInst_SDiv::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 192 · function

```
hlsl::LlvmInst_SDiv::operator bool() const
```

Границы Ctags · строки 192–194

```
193 Возвращает Instr->getOpcode() == llvm::Instruction::SDiv
```

<a id="sym-1905303"></a>

## hlsl::LlvmInst_SDiv::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 196 · function

```
bool hlsl::LlvmInst_SDiv::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 196–196

```
196 Возвращает true
```

<a id="sym-1905304"></a>

## hlsl::LlvmInst_FDiv::LlvmInst_FDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 203 · function

```
hlsl::LlvmInst_FDiv::LlvmInst_FDiv(llvm::Instruction * pInstr)
```

AST · строки 203–203

```
203 Инициализирует — : Instr(pInstr)
203 Пустое тело функции.
```

<a id="sym-1905305"></a>

## hlsl::LlvmInst_FDiv::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 204 · function

```
hlsl::LlvmInst_FDiv::operator bool() const
```

Границы Ctags · строки 204–206

```
205 Возвращает Instr->getOpcode() == llvm::Instruction::FDiv
```

<a id="sym-1905306"></a>

## hlsl::LlvmInst_FDiv::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 208 · function

```
bool hlsl::LlvmInst_FDiv::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 208–208

```
208 Возвращает true
```

<a id="sym-1905307"></a>

## hlsl::LlvmInst_URem::LlvmInst_URem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 216 · function

```
hlsl::LlvmInst_URem::LlvmInst_URem(llvm::Instruction * pInstr)
```

AST · строки 216–216

```
216 Инициализирует — : Instr(pInstr)
216 Пустое тело функции.
```

<a id="sym-1905308"></a>

## hlsl::LlvmInst_URem::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 217 · function

```
hlsl::LlvmInst_URem::operator bool() const
```

Границы Ctags · строки 217–219

```
218 Возвращает Instr->getOpcode() == llvm::Instruction::URem
```

<a id="sym-1905309"></a>

## hlsl::LlvmInst_URem::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 221 · function

```
bool hlsl::LlvmInst_URem::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 221–221

```
221 Возвращает true
```

<a id="sym-1905310"></a>

## hlsl::LlvmInst_SRem::LlvmInst_SRem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 229 · function

```
hlsl::LlvmInst_SRem::LlvmInst_SRem(llvm::Instruction * pInstr)
```

AST · строки 229–229

```
229 Инициализирует — : Instr(pInstr)
229 Пустое тело функции.
```

<a id="sym-1905311"></a>

## hlsl::LlvmInst_SRem::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 230 · function

```
hlsl::LlvmInst_SRem::operator bool() const
```

Границы Ctags · строки 230–232

```
231 Возвращает Instr->getOpcode() == llvm::Instruction::SRem
```

<a id="sym-1905312"></a>

## hlsl::LlvmInst_SRem::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 234 · function

```
bool hlsl::LlvmInst_SRem::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 234–234

```
234 Возвращает true
```

<a id="sym-1905313"></a>

## hlsl::LlvmInst_FRem::LlvmInst_FRem

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 241 · function

```
hlsl::LlvmInst_FRem::LlvmInst_FRem(llvm::Instruction * pInstr)
```

AST · строки 241–241

```
241 Инициализирует — : Instr(pInstr)
241 Пустое тело функции.
```

<a id="sym-1905314"></a>

## hlsl::LlvmInst_FRem::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 242 · function

```
hlsl::LlvmInst_FRem::operator bool() const
```

Границы Ctags · строки 242–244

```
243 Возвращает Instr->getOpcode() == llvm::Instruction::FRem
```

<a id="sym-1905315"></a>

## hlsl::LlvmInst_FRem::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 246 · function

```
bool hlsl::LlvmInst_FRem::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 246–246

```
246 Возвращает true
```

<a id="sym-1905316"></a>

## hlsl::LlvmInst_Shl::LlvmInst_Shl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 253 · function

```
hlsl::LlvmInst_Shl::LlvmInst_Shl(llvm::Instruction * pInstr)
```

AST · строки 253–253

```
253 Инициализирует — : Instr(pInstr)
253 Пустое тело функции.
```

<a id="sym-1905317"></a>

## hlsl::LlvmInst_Shl::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 254 · function

```
hlsl::LlvmInst_Shl::operator bool() const
```

Границы Ctags · строки 254–254

```
254 Возвращает Instr->getOpcode() == llvm::Instruction::Shl
```

<a id="sym-1905318"></a>

## hlsl::LlvmInst_Shl::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 256 · function

```
bool hlsl::LlvmInst_Shl::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 256–256

```
256 Возвращает true
```

<a id="sym-1905319"></a>

## hlsl::LlvmInst_LShr::LlvmInst_LShr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 263 · function

```
hlsl::LlvmInst_LShr::LlvmInst_LShr(llvm::Instruction * pInstr)
```

AST · строки 263–263

```
263 Инициализирует — : Instr(pInstr)
263 Пустое тело функции.
```

<a id="sym-1905320"></a>

## hlsl::LlvmInst_LShr::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 264 · function

```
hlsl::LlvmInst_LShr::operator bool() const
```

Границы Ctags · строки 264–266

```
265 Возвращает Instr->getOpcode() == llvm::Instruction::LShr
```

<a id="sym-1905321"></a>

## hlsl::LlvmInst_LShr::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 268 · function

```
bool hlsl::LlvmInst_LShr::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 268–268

```
268 Возвращает true
```

<a id="sym-1905322"></a>

## hlsl::LlvmInst_AShr::LlvmInst_AShr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 275 · function

```
hlsl::LlvmInst_AShr::LlvmInst_AShr(llvm::Instruction * pInstr)
```

AST · строки 275–275

```
275 Инициализирует — : Instr(pInstr)
275 Пустое тело функции.
```

<a id="sym-1905323"></a>

## hlsl::LlvmInst_AShr::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 276 · function

```
hlsl::LlvmInst_AShr::operator bool() const
```

Границы Ctags · строки 276–278

```
277 Возвращает Instr->getOpcode() == llvm::Instruction::AShr
```

<a id="sym-1905324"></a>

## hlsl::LlvmInst_AShr::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 280 · function

```
bool hlsl::LlvmInst_AShr::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 280–280

```
280 Возвращает true
```

<a id="sym-1905325"></a>

## hlsl::LlvmInst_And::LlvmInst_And

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 287 · function

```
hlsl::LlvmInst_And::LlvmInst_And(llvm::Instruction * pInstr)
```

AST · строки 287–287

```
287 Инициализирует — : Instr(pInstr)
287 Пустое тело функции.
```

<a id="sym-1905326"></a>

## hlsl::LlvmInst_And::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 288 · function

```
hlsl::LlvmInst_And::operator bool() const
```

Границы Ctags · строки 288–288

```
288 Возвращает Instr->getOpcode() == llvm::Instruction::And
```

<a id="sym-1905327"></a>

## hlsl::LlvmInst_And::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 290 · function

```
bool hlsl::LlvmInst_And::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 290–290

```
290 Возвращает true
```

<a id="sym-1905328"></a>

## hlsl::LlvmInst_Or::LlvmInst_Or

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 297 · function

```
hlsl::LlvmInst_Or::LlvmInst_Or(llvm::Instruction * pInstr)
```

AST · строки 297–297

```
297 Инициализирует — : Instr(pInstr)
297 Пустое тело функции.
```

<a id="sym-1905329"></a>

## hlsl::LlvmInst_Or::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 298 · function

```
hlsl::LlvmInst_Or::operator bool() const
```

Границы Ctags · строки 298–298

```
298 Возвращает Instr->getOpcode() == llvm::Instruction::Or
```

<a id="sym-1905330"></a>

## hlsl::LlvmInst_Or::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 300 · function

```
bool hlsl::LlvmInst_Or::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 300–300

```
300 Возвращает true
```

<a id="sym-1905331"></a>

## hlsl::LlvmInst_Xor::LlvmInst_Xor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 307 · function

```
hlsl::LlvmInst_Xor::LlvmInst_Xor(llvm::Instruction * pInstr)
```

AST · строки 307–307

```
307 Инициализирует — : Instr(pInstr)
307 Пустое тело функции.
```

<a id="sym-1905332"></a>

## hlsl::LlvmInst_Xor::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 308 · function

```
hlsl::LlvmInst_Xor::operator bool() const
```

Границы Ctags · строки 308–308

```
308 Возвращает Instr->getOpcode() == llvm::Instruction::Xor
```

<a id="sym-1905333"></a>

## hlsl::LlvmInst_Xor::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 310 · function

```
bool hlsl::LlvmInst_Xor::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 310–310

```
310 Возвращает true
```

<a id="sym-1905334"></a>

## hlsl::LlvmInst_Alloca::LlvmInst_Alloca

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 318 · function

```
hlsl::LlvmInst_Alloca::LlvmInst_Alloca(llvm::Instruction * pInstr)
```

AST · строки 318–318

```
318 Инициализирует — : Instr(pInstr)
318 Пустое тело функции.
```

<a id="sym-1905335"></a>

## hlsl::LlvmInst_Alloca::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 319 · function

```
hlsl::LlvmInst_Alloca::operator bool() const
```

Границы Ctags · строки 319–321

```
320 Возвращает Instr->getOpcode() == llvm::Instruction::Alloca
```

<a id="sym-1905336"></a>

## hlsl::LlvmInst_Alloca::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 323 · function

```
bool hlsl::LlvmInst_Alloca::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 323–323

```
323 Возвращает true
```

<a id="sym-1905337"></a>

## hlsl::LlvmInst_Load::LlvmInst_Load

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 330 · function

```
hlsl::LlvmInst_Load::LlvmInst_Load(llvm::Instruction * pInstr)
```

AST · строки 330–330

```
330 Инициализирует — : Instr(pInstr)
330 Пустое тело функции.
```

<a id="sym-1905338"></a>

## hlsl::LlvmInst_Load::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 331 · function

```
hlsl::LlvmInst_Load::operator bool() const
```

Границы Ctags · строки 331–333

```
332 Возвращает Instr->getOpcode() == llvm::Instruction::Load
```

<a id="sym-1905339"></a>

## hlsl::LlvmInst_Load::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 335 · function

```
bool hlsl::LlvmInst_Load::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 335–335

```
335 Возвращает true
```

<a id="sym-1905340"></a>

## hlsl::LlvmInst_Store::LlvmInst_Store

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 342 · function

```
hlsl::LlvmInst_Store::LlvmInst_Store(llvm::Instruction * pInstr)
```

AST · строки 342–342

```
342 Инициализирует — : Instr(pInstr)
342 Пустое тело функции.
```

<a id="sym-1905341"></a>

## hlsl::LlvmInst_Store::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 343 · function

```
hlsl::LlvmInst_Store::operator bool() const
```

Границы Ctags · строки 343–345

```
344 Возвращает Instr->getOpcode() == llvm::Instruction::Store
```

<a id="sym-1905342"></a>

## hlsl::LlvmInst_Store::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 347 · function

```
bool hlsl::LlvmInst_Store::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 347–347

```
347 Возвращает true
```

<a id="sym-1905343"></a>

## hlsl::LlvmInst_GetElementPtr::LlvmInst_GetElementPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 354 · function

```
hlsl::LlvmInst_GetElementPtr::LlvmInst_GetElementPtr(llvm::Instruction * pInstr)
```

AST · строки 354–354

```
354 Инициализирует — : Instr(pInstr)
354 Пустое тело функции.
```

<a id="sym-1905344"></a>

## hlsl::LlvmInst_GetElementPtr::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 355 · function

```
hlsl::LlvmInst_GetElementPtr::operator bool() const
```

Границы Ctags · строки 355–357

```
356 Возвращает Instr->getOpcode() == llvm::Instruction::GetElementPtr
```

<a id="sym-1905345"></a>

## hlsl::LlvmInst_GetElementPtr::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 359 · function

```
bool hlsl::LlvmInst_GetElementPtr::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 359–359

```
359 Возвращает true
```

<a id="sym-1905346"></a>

## hlsl::LlvmInst_Fence::LlvmInst_Fence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 366 · function

```
hlsl::LlvmInst_Fence::LlvmInst_Fence(llvm::Instruction * pInstr)
```

AST · строки 366–366

```
366 Инициализирует — : Instr(pInstr)
366 Пустое тело функции.
```

<a id="sym-1905347"></a>

## hlsl::LlvmInst_Fence::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 367 · function

```
hlsl::LlvmInst_Fence::operator bool() const
```

Границы Ctags · строки 367–369

```
368 Возвращает Instr->getOpcode() == llvm::Instruction::Fence
```

<a id="sym-1905348"></a>

## hlsl::LlvmInst_Fence::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 371 · function

```
bool hlsl::LlvmInst_Fence::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 371–371

```
371 Возвращает false
```

<a id="sym-1905349"></a>

## hlsl::LlvmInst_AtomicCmpXchg::LlvmInst_AtomicCmpXchg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 378 · function

```
hlsl::LlvmInst_AtomicCmpXchg::LlvmInst_AtomicCmpXchg(llvm::Instruction * pInstr)
```

AST · строки 378–378

```
378 Инициализирует — : Instr(pInstr)
378 Пустое тело функции.
```

<a id="sym-1905350"></a>

## hlsl::LlvmInst_AtomicCmpXchg::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 379 · function

```
hlsl::LlvmInst_AtomicCmpXchg::operator bool() const
```

Границы Ctags · строки 379–381

```
380 Возвращает Instr->getOpcode() == llvm::Instruction::AtomicCmpXchg
```

<a id="sym-1905351"></a>

## hlsl::LlvmInst_AtomicCmpXchg::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 383 · function

```
bool hlsl::LlvmInst_AtomicCmpXchg::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 383–383

```
383 Возвращает true
```

<a id="sym-1905352"></a>

## hlsl::LlvmInst_AtomicRMW::LlvmInst_AtomicRMW

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 390 · function

```
hlsl::LlvmInst_AtomicRMW::LlvmInst_AtomicRMW(llvm::Instruction * pInstr)
```

AST · строки 390–390

```
390 Инициализирует — : Instr(pInstr)
390 Пустое тело функции.
```

<a id="sym-1905353"></a>

## hlsl::LlvmInst_AtomicRMW::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 391 · function

```
hlsl::LlvmInst_AtomicRMW::operator bool() const
```

Границы Ctags · строки 391–393

```
392 Возвращает Instr->getOpcode() == llvm::Instruction::AtomicRMW
```

<a id="sym-1905354"></a>

## hlsl::LlvmInst_AtomicRMW::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 395 · function

```
bool hlsl::LlvmInst_AtomicRMW::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 395–395

```
395 Возвращает true
```

<a id="sym-1905355"></a>

## hlsl::LlvmInst_Trunc::LlvmInst_Trunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 402 · function

```
hlsl::LlvmInst_Trunc::LlvmInst_Trunc(llvm::Instruction * pInstr)
```

AST · строки 402–402

```
402 Инициализирует — : Instr(pInstr)
402 Пустое тело функции.
```

<a id="sym-1905356"></a>

## hlsl::LlvmInst_Trunc::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 403 · function

```
hlsl::LlvmInst_Trunc::operator bool() const
```

Границы Ctags · строки 403–405

```
404 Возвращает Instr->getOpcode() == llvm::Instruction::Trunc
```

<a id="sym-1905357"></a>

## hlsl::LlvmInst_Trunc::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 407 · function

```
bool hlsl::LlvmInst_Trunc::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 407–407

```
407 Возвращает true
```

<a id="sym-1905358"></a>

## hlsl::LlvmInst_ZExt::LlvmInst_ZExt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 414 · function

```
hlsl::LlvmInst_ZExt::LlvmInst_ZExt(llvm::Instruction * pInstr)
```

AST · строки 414–414

```
414 Инициализирует — : Instr(pInstr)
414 Пустое тело функции.
```

<a id="sym-1905359"></a>

## hlsl::LlvmInst_ZExt::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 415 · function

```
hlsl::LlvmInst_ZExt::operator bool() const
```

Границы Ctags · строки 415–417

```
416 Возвращает Instr->getOpcode() == llvm::Instruction::ZExt
```

<a id="sym-1905360"></a>

## hlsl::LlvmInst_ZExt::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 419 · function

```
bool hlsl::LlvmInst_ZExt::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 419–419

```
419 Возвращает true
```

<a id="sym-1905361"></a>

## hlsl::LlvmInst_SExt::LlvmInst_SExt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 426 · function

```
hlsl::LlvmInst_SExt::LlvmInst_SExt(llvm::Instruction * pInstr)
```

AST · строки 426–426

```
426 Инициализирует — : Instr(pInstr)
426 Пустое тело функции.
```

<a id="sym-1905362"></a>

## hlsl::LlvmInst_SExt::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 427 · function

```
hlsl::LlvmInst_SExt::operator bool() const
```

Границы Ctags · строки 427–429

```
428 Возвращает Instr->getOpcode() == llvm::Instruction::SExt
```

<a id="sym-1905363"></a>

## hlsl::LlvmInst_SExt::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 431 · function

```
bool hlsl::LlvmInst_SExt::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 431–431

```
431 Возвращает true
```

<a id="sym-1905364"></a>

## hlsl::LlvmInst_FPToUI::LlvmInst_FPToUI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 438 · function

```
hlsl::LlvmInst_FPToUI::LlvmInst_FPToUI(llvm::Instruction * pInstr)
```

AST · строки 438–438

```
438 Инициализирует — : Instr(pInstr)
438 Пустое тело функции.
```

<a id="sym-1905365"></a>

## hlsl::LlvmInst_FPToUI::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 439 · function

```
hlsl::LlvmInst_FPToUI::operator bool() const
```

Границы Ctags · строки 439–441

```
440 Возвращает Instr->getOpcode() == llvm::Instruction::FPToUI
```

<a id="sym-1905366"></a>

## hlsl::LlvmInst_FPToUI::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 443 · function

```
bool hlsl::LlvmInst_FPToUI::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 443–443

```
443 Возвращает true
```

<a id="sym-1905367"></a>

## hlsl::LlvmInst_FPToSI::LlvmInst_FPToSI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 450 · function

```
hlsl::LlvmInst_FPToSI::LlvmInst_FPToSI(llvm::Instruction * pInstr)
```

AST · строки 450–450

```
450 Инициализирует — : Instr(pInstr)
450 Пустое тело функции.
```

<a id="sym-1905368"></a>

## hlsl::LlvmInst_FPToSI::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 451 · function

```
hlsl::LlvmInst_FPToSI::operator bool() const
```

Границы Ctags · строки 451–453

```
452 Возвращает Instr->getOpcode() == llvm::Instruction::FPToSI
```

<a id="sym-1905369"></a>

## hlsl::LlvmInst_FPToSI::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 455 · function

```
bool hlsl::LlvmInst_FPToSI::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 455–455

```
455 Возвращает true
```

<a id="sym-1905370"></a>

## hlsl::LlvmInst_UIToFP::LlvmInst_UIToFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 462 · function

```
hlsl::LlvmInst_UIToFP::LlvmInst_UIToFP(llvm::Instruction * pInstr)
```

AST · строки 462–462

```
462 Инициализирует — : Instr(pInstr)
462 Пустое тело функции.
```

<a id="sym-1905371"></a>

## hlsl::LlvmInst_UIToFP::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 463 · function

```
hlsl::LlvmInst_UIToFP::operator bool() const
```

Границы Ctags · строки 463–465

```
464 Возвращает Instr->getOpcode() == llvm::Instruction::UIToFP
```

<a id="sym-1905372"></a>

## hlsl::LlvmInst_UIToFP::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 467 · function

```
bool hlsl::LlvmInst_UIToFP::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 467–467

```
467 Возвращает true
```

<a id="sym-1905373"></a>

## hlsl::LlvmInst_SIToFP::LlvmInst_SIToFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 474 · function

```
hlsl::LlvmInst_SIToFP::LlvmInst_SIToFP(llvm::Instruction * pInstr)
```

AST · строки 474–474

```
474 Инициализирует — : Instr(pInstr)
474 Пустое тело функции.
```

<a id="sym-1905374"></a>

## hlsl::LlvmInst_SIToFP::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 475 · function

```
hlsl::LlvmInst_SIToFP::operator bool() const
```

Границы Ctags · строки 475–477

```
476 Возвращает Instr->getOpcode() == llvm::Instruction::SIToFP
```

<a id="sym-1905375"></a>

## hlsl::LlvmInst_SIToFP::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 479 · function

```
bool hlsl::LlvmInst_SIToFP::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 479–479

```
479 Возвращает true
```

<a id="sym-1905376"></a>

## hlsl::LlvmInst_FPTrunc::LlvmInst_FPTrunc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 486 · function

```
hlsl::LlvmInst_FPTrunc::LlvmInst_FPTrunc(llvm::Instruction * pInstr)
```

AST · строки 486–486

```
486 Инициализирует — : Instr(pInstr)
486 Пустое тело функции.
```

<a id="sym-1905377"></a>

## hlsl::LlvmInst_FPTrunc::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 487 · function

```
hlsl::LlvmInst_FPTrunc::operator bool() const
```

Границы Ctags · строки 487–489

```
488 Возвращает Instr->getOpcode() == llvm::Instruction::FPTrunc
```

<a id="sym-1905378"></a>

## hlsl::LlvmInst_FPTrunc::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 491 · function

```
bool hlsl::LlvmInst_FPTrunc::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 491–491

```
491 Возвращает true
```

<a id="sym-1905379"></a>

## hlsl::LlvmInst_FPExt::LlvmInst_FPExt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 498 · function

```
hlsl::LlvmInst_FPExt::LlvmInst_FPExt(llvm::Instruction * pInstr)
```

AST · строки 498–498

```
498 Инициализирует — : Instr(pInstr)
498 Пустое тело функции.
```

<a id="sym-1905380"></a>

## hlsl::LlvmInst_FPExt::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 499 · function

```
hlsl::LlvmInst_FPExt::operator bool() const
```

Границы Ctags · строки 499–501

```
500 Возвращает Instr->getOpcode() == llvm::Instruction::FPExt
```

<a id="sym-1905381"></a>

## hlsl::LlvmInst_FPExt::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 503 · function

```
bool hlsl::LlvmInst_FPExt::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 503–503

```
503 Возвращает true
```

<a id="sym-1905382"></a>

## hlsl::LlvmInst_PtrToInt::LlvmInst_PtrToInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 510 · function

```
hlsl::LlvmInst_PtrToInt::LlvmInst_PtrToInt(llvm::Instruction * pInstr)
```

AST · строки 510–510

```
510 Инициализирует — : Instr(pInstr)
510 Пустое тело функции.
```

<a id="sym-1905383"></a>

## hlsl::LlvmInst_PtrToInt::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 511 · function

```
hlsl::LlvmInst_PtrToInt::operator bool() const
```

Границы Ctags · строки 511–513

```
512 Возвращает Instr->getOpcode() == llvm::Instruction::PtrToInt
```

<a id="sym-1905384"></a>

## hlsl::LlvmInst_PtrToInt::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 515 · function

```
bool hlsl::LlvmInst_PtrToInt::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 515–515

```
515 Возвращает false
```

<a id="sym-1905385"></a>

## hlsl::LlvmInst_IntToPtr::LlvmInst_IntToPtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 522 · function

```
hlsl::LlvmInst_IntToPtr::LlvmInst_IntToPtr(llvm::Instruction * pInstr)
```

AST · строки 522–522

```
522 Инициализирует — : Instr(pInstr)
522 Пустое тело функции.
```

<a id="sym-1905386"></a>

## hlsl::LlvmInst_IntToPtr::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 523 · function

```
hlsl::LlvmInst_IntToPtr::operator bool() const
```

Границы Ctags · строки 523–525

```
524 Возвращает Instr->getOpcode() == llvm::Instruction::IntToPtr
```

<a id="sym-1905387"></a>

## hlsl::LlvmInst_IntToPtr::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 527 · function

```
bool hlsl::LlvmInst_IntToPtr::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 527–527

```
527 Возвращает false
```

<a id="sym-1905388"></a>

## hlsl::LlvmInst_BitCast::LlvmInst_BitCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 534 · function

```
hlsl::LlvmInst_BitCast::LlvmInst_BitCast(llvm::Instruction * pInstr)
```

AST · строки 534–534

```
534 Инициализирует — : Instr(pInstr)
534 Пустое тело функции.
```

<a id="sym-1905389"></a>

## hlsl::LlvmInst_BitCast::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 535 · function

```
hlsl::LlvmInst_BitCast::operator bool() const
```

Границы Ctags · строки 535–537

```
536 Возвращает Instr->getOpcode() == llvm::Instruction::BitCast
```

<a id="sym-1905390"></a>

## hlsl::LlvmInst_BitCast::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 539 · function

```
bool hlsl::LlvmInst_BitCast::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 539–539

```
539 Возвращает true
```

<a id="sym-1905391"></a>

## hlsl::LlvmInst_AddrSpaceCast::LlvmInst_AddrSpaceCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 546 · function

```
hlsl::LlvmInst_AddrSpaceCast::LlvmInst_AddrSpaceCast(llvm::Instruction * pInstr)
```

AST · строки 546–546

```
546 Инициализирует — : Instr(pInstr)
546 Пустое тело функции.
```

<a id="sym-1905392"></a>

## hlsl::LlvmInst_AddrSpaceCast::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 547 · function

```
hlsl::LlvmInst_AddrSpaceCast::operator bool() const
```

Границы Ctags · строки 547–549

```
548 Возвращает Instr->getOpcode() == llvm::Instruction::AddrSpaceCast
```

<a id="sym-1905393"></a>

## hlsl::LlvmInst_AddrSpaceCast::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 551 · function

```
bool hlsl::LlvmInst_AddrSpaceCast::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 551–551

```
551 Возвращает true
```

<a id="sym-1905394"></a>

## hlsl::LlvmInst_ICmp::LlvmInst_ICmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 558 · function

```
hlsl::LlvmInst_ICmp::LlvmInst_ICmp(llvm::Instruction * pInstr)
```

AST · строки 558–558

```
558 Инициализирует — : Instr(pInstr)
558 Пустое тело функции.
```

<a id="sym-1905395"></a>

## hlsl::LlvmInst_ICmp::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 559 · function

```
hlsl::LlvmInst_ICmp::operator bool() const
```

Границы Ctags · строки 559–561

```
560 Возвращает Instr->getOpcode() == llvm::Instruction::ICmp
```

<a id="sym-1905396"></a>

## hlsl::LlvmInst_ICmp::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 563 · function

```
bool hlsl::LlvmInst_ICmp::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 563–563

```
563 Возвращает true
```

<a id="sym-1905397"></a>

## hlsl::LlvmInst_FCmp::LlvmInst_FCmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 570 · function

```
hlsl::LlvmInst_FCmp::LlvmInst_FCmp(llvm::Instruction * pInstr)
```

AST · строки 570–570

```
570 Инициализирует — : Instr(pInstr)
570 Пустое тело функции.
```

<a id="sym-1905398"></a>

## hlsl::LlvmInst_FCmp::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 571 · function

```
hlsl::LlvmInst_FCmp::operator bool() const
```

Границы Ctags · строки 571–573

```
572 Возвращает Instr->getOpcode() == llvm::Instruction::FCmp
```

<a id="sym-1905399"></a>

## hlsl::LlvmInst_FCmp::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 575 · function

```
bool hlsl::LlvmInst_FCmp::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 575–575

```
575 Возвращает true
```

<a id="sym-1905400"></a>

## hlsl::LlvmInst_PHI::LlvmInst_PHI

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 582 · function

```
hlsl::LlvmInst_PHI::LlvmInst_PHI(llvm::Instruction * pInstr)
```

AST · строки 582–582

```
582 Инициализирует — : Instr(pInstr)
582 Пустое тело функции.
```

<a id="sym-1905401"></a>

## hlsl::LlvmInst_PHI::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 583 · function

```
hlsl::LlvmInst_PHI::operator bool() const
```

Границы Ctags · строки 583–583

```
583 Возвращает Instr->getOpcode() == llvm::Instruction::PHI
```

<a id="sym-1905402"></a>

## hlsl::LlvmInst_PHI::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 585 · function

```
bool hlsl::LlvmInst_PHI::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 585–585

```
585 Возвращает true
```

<a id="sym-1905403"></a>

## hlsl::LlvmInst_Call::LlvmInst_Call

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 592 · function

```
hlsl::LlvmInst_Call::LlvmInst_Call(llvm::Instruction * pInstr)
```

AST · строки 592–592

```
592 Инициализирует — : Instr(pInstr)
592 Пустое тело функции.
```

<a id="sym-1905404"></a>

## hlsl::LlvmInst_Call::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 593 · function

```
hlsl::LlvmInst_Call::operator bool() const
```

Границы Ctags · строки 593–595

```
594 Возвращает Instr->getOpcode() == llvm::Instruction::Call
```

<a id="sym-1905405"></a>

## hlsl::LlvmInst_Call::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 597 · function

```
bool hlsl::LlvmInst_Call::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 597–597

```
597 Возвращает true
```

<a id="sym-1905406"></a>

## hlsl::LlvmInst_Select::LlvmInst_Select

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 604 · function

```
hlsl::LlvmInst_Select::LlvmInst_Select(llvm::Instruction * pInstr)
```

AST · строки 604–604

```
604 Инициализирует — : Instr(pInstr)
604 Пустое тело функции.
```

<a id="sym-1905407"></a>

## hlsl::LlvmInst_Select::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 605 · function

```
hlsl::LlvmInst_Select::operator bool() const
```

Границы Ctags · строки 605–607

```
606 Возвращает Instr->getOpcode() == llvm::Instruction::Select
```

<a id="sym-1905408"></a>

## hlsl::LlvmInst_Select::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 609 · function

```
bool hlsl::LlvmInst_Select::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 609–609

```
609 Возвращает true
```

<a id="sym-1905409"></a>

## hlsl::LlvmInst_UserOp1::LlvmInst_UserOp1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 616 · function

```
hlsl::LlvmInst_UserOp1::LlvmInst_UserOp1(llvm::Instruction * pInstr)
```

AST · строки 616–616

```
616 Инициализирует — : Instr(pInstr)
616 Пустое тело функции.
```

<a id="sym-1905410"></a>

## hlsl::LlvmInst_UserOp1::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 617 · function

```
hlsl::LlvmInst_UserOp1::operator bool() const
```

Границы Ctags · строки 617–619

```
618 Возвращает Instr->getOpcode() == llvm::Instruction::UserOp1
```

<a id="sym-1905411"></a>

## hlsl::LlvmInst_UserOp1::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 621 · function

```
bool hlsl::LlvmInst_UserOp1::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 621–621

```
621 Возвращает false
```

<a id="sym-1905412"></a>

## hlsl::LlvmInst_UserOp2::LlvmInst_UserOp2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 628 · function

```
hlsl::LlvmInst_UserOp2::LlvmInst_UserOp2(llvm::Instruction * pInstr)
```

AST · строки 628–628

```
628 Инициализирует — : Instr(pInstr)
628 Пустое тело функции.
```

<a id="sym-1905413"></a>

## hlsl::LlvmInst_UserOp2::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 629 · function

```
hlsl::LlvmInst_UserOp2::operator bool() const
```

Границы Ctags · строки 629–631

```
630 Возвращает Instr->getOpcode() == llvm::Instruction::UserOp2
```

<a id="sym-1905414"></a>

## hlsl::LlvmInst_UserOp2::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 633 · function

```
bool hlsl::LlvmInst_UserOp2::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 633–633

```
633 Возвращает false
```

<a id="sym-1905415"></a>

## hlsl::LlvmInst_VAArg::LlvmInst_VAArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 640 · function

```
hlsl::LlvmInst_VAArg::LlvmInst_VAArg(llvm::Instruction * pInstr)
```

AST · строки 640–640

```
640 Инициализирует — : Instr(pInstr)
640 Пустое тело функции.
```

<a id="sym-1905416"></a>

## hlsl::LlvmInst_VAArg::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 641 · function

```
hlsl::LlvmInst_VAArg::operator bool() const
```

Границы Ctags · строки 641–643

```
642 Возвращает Instr->getOpcode() == llvm::Instruction::VAArg
```

<a id="sym-1905417"></a>

## hlsl::LlvmInst_VAArg::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 645 · function

```
bool hlsl::LlvmInst_VAArg::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 645–645

```
645 Возвращает false
```

<a id="sym-1905418"></a>

## hlsl::LlvmInst_ExtractValue::LlvmInst_ExtractValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 652 · function

```
hlsl::LlvmInst_ExtractValue::LlvmInst_ExtractValue(llvm::Instruction * pInstr)
```

AST · строки 652–652

```
652 Инициализирует — : Instr(pInstr)
652 Пустое тело функции.
```

<a id="sym-1905419"></a>

## hlsl::LlvmInst_ExtractValue::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 653 · function

```
hlsl::LlvmInst_ExtractValue::operator bool() const
```

Границы Ctags · строки 653–655

```
654 Возвращает Instr->getOpcode() == llvm::Instruction::ExtractValue
```

<a id="sym-1905420"></a>

## hlsl::LlvmInst_ExtractValue::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 657 · function

```
bool hlsl::LlvmInst_ExtractValue::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 657–657

```
657 Возвращает true
```

<a id="sym-1905421"></a>

## hlsl::LlvmInst_LandingPad::LlvmInst_LandingPad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 664 · function

```
hlsl::LlvmInst_LandingPad::LlvmInst_LandingPad(llvm::Instruction * pInstr)
```

AST · строки 664–664

```
664 Инициализирует — : Instr(pInstr)
664 Пустое тело функции.
```

<a id="sym-1905422"></a>

## hlsl::LlvmInst_LandingPad::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 665 · function

```
hlsl::LlvmInst_LandingPad::operator bool() const
```

Границы Ctags · строки 665–667

```
666 Возвращает Instr->getOpcode() == llvm::Instruction::LandingPad
```

<a id="sym-1905423"></a>

## hlsl::LlvmInst_LandingPad::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 669 · function

```
bool hlsl::LlvmInst_LandingPad::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 669–669

```
669 Возвращает false
```

<a id="sym-1905424"></a>

## hlsl::DxilInst_TempRegLoad::DxilInst_TempRegLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 676 · function

```
hlsl::DxilInst_TempRegLoad::DxilInst_TempRegLoad(llvm::Instruction * pInstr)
```

AST · строки 676–676

```
676 Инициализирует — : Instr(pInstr)
676 Пустое тело функции.
```

<a id="sym-1905425"></a>

## hlsl::DxilInst_TempRegLoad::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 677 · function

```
hlsl::DxilInst_TempRegLoad::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::TempRegLoad. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 677–679

```
678 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::TempRegLoad)
```

<a id="sym-1905426"></a>

## hlsl::DxilInst_TempRegLoad::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 681 · function

```
bool hlsl::DxilInst_TempRegLoad::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 681–681

```
681 Возвращает true
```

<a id="sym-1905427"></a>

## hlsl::DxilInst_TempRegLoad::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 682 · function

```
bool hlsl::DxilInst_TempRegLoad::isArgumentListValid() const
```

AST · строки 682–686

```
683 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
684   Возвращает false
685 Возвращает true
```

<a id="sym-1905428"></a>

## hlsl::DxilInst_TempRegLoad::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 688 · function

```
bool hlsl::DxilInst_TempRegLoad::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 688–688

```
688 Возвращает false
```

<a id="sym-1905429"></a>

## hlsl::DxilInst_TempRegLoad::get_index

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 694 · function

```
llvm::Value * hlsl::DxilInst_TempRegLoad::get_index() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 694–694

```
694 Возвращает Instr->getOperand(1)
```

<a id="sym-1905430"></a>

## hlsl::DxilInst_TempRegLoad::set_index

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 695 · function

```
void hlsl::DxilInst_TempRegLoad::set_index(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 695–695

```
695 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905431"></a>

## hlsl::DxilInst_TempRegStore::DxilInst_TempRegStore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 702 · function

```
hlsl::DxilInst_TempRegStore::DxilInst_TempRegStore(llvm::Instruction * pInstr)
```

AST · строки 702–702

```
702 Инициализирует — : Instr(pInstr)
702 Пустое тело функции.
```

<a id="sym-1905432"></a>

## hlsl::DxilInst_TempRegStore::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 703 · function

```
hlsl::DxilInst_TempRegStore::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::TempRegStore. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 703–706

```
704 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::TempRegStore)
```

<a id="sym-1905433"></a>

## hlsl::DxilInst_TempRegStore::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 708 · function

```
bool hlsl::DxilInst_TempRegStore::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 708–708

```
708 Возвращает true
```

<a id="sym-1905434"></a>

## hlsl::DxilInst_TempRegStore::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 709 · function

```
bool hlsl::DxilInst_TempRegStore::isArgumentListValid() const
```

AST · строки 709–713

```
710 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
711   Возвращает false
712 Возвращает true
```

<a id="sym-1905435"></a>

## hlsl::DxilInst_TempRegStore::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 715 · function

```
bool hlsl::DxilInst_TempRegStore::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 715–715

```
715 Возвращает false
```

<a id="sym-1905436"></a>

## hlsl::DxilInst_TempRegStore::get_index

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 722 · function

```
llvm::Value * hlsl::DxilInst_TempRegStore::get_index() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 722–722

```
722 Возвращает Instr->getOperand(1)
```

<a id="sym-1905437"></a>

## hlsl::DxilInst_TempRegStore::set_index

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 723 · function

```
void hlsl::DxilInst_TempRegStore::set_index(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 723–723

```
723 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905438"></a>

## hlsl::DxilInst_TempRegStore::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 724 · function

```
llvm::Value * hlsl::DxilInst_TempRegStore::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 724–724

```
724 Возвращает Instr->getOperand(2)
```

<a id="sym-1905439"></a>

## hlsl::DxilInst_TempRegStore::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 725 · function

```
void hlsl::DxilInst_TempRegStore::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 725–725

```
725 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1905440"></a>

## hlsl::DxilInst_MinPrecXRegLoad::DxilInst_MinPrecXRegLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 732 · function

```
hlsl::DxilInst_MinPrecXRegLoad::DxilInst_MinPrecXRegLoad(llvm::Instruction * pInstr)
```

AST · строки 732–732

```
732 Инициализирует — : Instr(pInstr)
732 Пустое тело функции.
```

<a id="sym-1905441"></a>

## hlsl::DxilInst_MinPrecXRegLoad::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 733 · function

```
hlsl::DxilInst_MinPrecXRegLoad::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::MinPrecXRegLoad. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 733–736

```
734 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::MinPrecXRegLoad)
```

<a id="sym-1905442"></a>

## hlsl::DxilInst_MinPrecXRegLoad::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 738 · function

```
bool hlsl::DxilInst_MinPrecXRegLoad::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 738–738

```
738 Возвращает true
```

<a id="sym-1905443"></a>

## hlsl::DxilInst_MinPrecXRegLoad::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 739 · function

```
bool hlsl::DxilInst_MinPrecXRegLoad::isArgumentListValid() const
```

AST · строки 739–743

```
740 Если (4 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
741   Возвращает false
742 Возвращает true
```

<a id="sym-1905444"></a>

## hlsl::DxilInst_MinPrecXRegLoad::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 745 · function

```
bool hlsl::DxilInst_MinPrecXRegLoad::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 745–745

```
745 Возвращает false
```

<a id="sym-1905445"></a>

## hlsl::DxilInst_MinPrecXRegLoad::get_regIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 753 · function

```
llvm::Value * hlsl::DxilInst_MinPrecXRegLoad::get_regIndex() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 753–753

```
753 Возвращает Instr->getOperand(1)
```

<a id="sym-1905446"></a>

## hlsl::DxilInst_MinPrecXRegLoad::set_regIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 754 · function

```
void hlsl::DxilInst_MinPrecXRegLoad::set_regIndex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 754–754

```
754 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905447"></a>

## hlsl::DxilInst_MinPrecXRegLoad::get_index

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 755 · function

```
llvm::Value * hlsl::DxilInst_MinPrecXRegLoad::get_index() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 755–755

```
755 Возвращает Instr->getOperand(2)
```

<a id="sym-1905448"></a>

## hlsl::DxilInst_MinPrecXRegLoad::set_index

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 756 · function

```
void hlsl::DxilInst_MinPrecXRegLoad::set_index(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 756–756

```
756 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1905449"></a>

## hlsl::DxilInst_MinPrecXRegLoad::get_component

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 757 · function

```
llvm::Value * hlsl::DxilInst_MinPrecXRegLoad::get_component() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 757–757

```
757 Возвращает Instr->getOperand(3)
```

<a id="sym-1905450"></a>

## hlsl::DxilInst_MinPrecXRegLoad::set_component

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 758 · function

```
void hlsl::DxilInst_MinPrecXRegLoad::set_component(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 758–758

```
758 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1905451"></a>

## hlsl::DxilInst_MinPrecXRegStore::DxilInst_MinPrecXRegStore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 765 · function

```
hlsl::DxilInst_MinPrecXRegStore::DxilInst_MinPrecXRegStore(llvm::Instruction * pInstr)
```

AST · строки 765–765

```
765 Инициализирует — : Instr(pInstr)
765 Пустое тело функции.
```

<a id="sym-1905452"></a>

## hlsl::DxilInst_MinPrecXRegStore::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 766 · function

```
hlsl::DxilInst_MinPrecXRegStore::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::MinPrecXRegStore. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 766–769

```
767 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::MinPrecXRegStore)
```

<a id="sym-1905453"></a>

## hlsl::DxilInst_MinPrecXRegStore::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 771 · function

```
bool hlsl::DxilInst_MinPrecXRegStore::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 771–771

```
771 Возвращает true
```

<a id="sym-1905454"></a>

## hlsl::DxilInst_MinPrecXRegStore::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 772 · function

```
bool hlsl::DxilInst_MinPrecXRegStore::isArgumentListValid() const
```

AST · строки 772–776

```
773 Если (5 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
774   Возвращает false
775 Возвращает true
```

<a id="sym-1905455"></a>

## hlsl::DxilInst_MinPrecXRegStore::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 778 · function

```
bool hlsl::DxilInst_MinPrecXRegStore::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 778–778

```
778 Возвращает false
```

<a id="sym-1905456"></a>

## hlsl::DxilInst_MinPrecXRegStore::get_regIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 787 · function

```
llvm::Value * hlsl::DxilInst_MinPrecXRegStore::get_regIndex() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 787–787

```
787 Возвращает Instr->getOperand(1)
```

<a id="sym-1905457"></a>

## hlsl::DxilInst_MinPrecXRegStore::set_regIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 788 · function

```
void hlsl::DxilInst_MinPrecXRegStore::set_regIndex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 788–788

```
788 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905458"></a>

## hlsl::DxilInst_MinPrecXRegStore::get_index

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 789 · function

```
llvm::Value * hlsl::DxilInst_MinPrecXRegStore::get_index() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 789–789

```
789 Возвращает Instr->getOperand(2)
```

<a id="sym-1905459"></a>

## hlsl::DxilInst_MinPrecXRegStore::set_index

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 790 · function

```
void hlsl::DxilInst_MinPrecXRegStore::set_index(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 790–790

```
790 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1905460"></a>

## hlsl::DxilInst_MinPrecXRegStore::get_component

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 791 · function

```
llvm::Value * hlsl::DxilInst_MinPrecXRegStore::get_component() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 791–791

```
791 Возвращает Instr->getOperand(3)
```

<a id="sym-1905461"></a>

## hlsl::DxilInst_MinPrecXRegStore::set_component

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 792 · function

```
void hlsl::DxilInst_MinPrecXRegStore::set_component(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 792–792

```
792 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1905462"></a>

## hlsl::DxilInst_MinPrecXRegStore::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 793 · function

```
llvm::Value * hlsl::DxilInst_MinPrecXRegStore::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 793–793

```
793 Возвращает Instr->getOperand(4)
```

<a id="sym-1905463"></a>

## hlsl::DxilInst_MinPrecXRegStore::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 794 · function

```
void hlsl::DxilInst_MinPrecXRegStore::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 794–794

```
794 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1905464"></a>

## hlsl::DxilInst_LoadInput::DxilInst_LoadInput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 801 · function

```
hlsl::DxilInst_LoadInput::DxilInst_LoadInput(llvm::Instruction * pInstr)
```

AST · строки 801–801

```
801 Инициализирует — : Instr(pInstr)
801 Пустое тело функции.
```

<a id="sym-1905465"></a>

## hlsl::DxilInst_LoadInput::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 802 · function

```
hlsl::DxilInst_LoadInput::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::LoadInput. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 802–804

```
803 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::LoadInput)
```

<a id="sym-1905466"></a>

## hlsl::DxilInst_LoadInput::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 806 · function

```
bool hlsl::DxilInst_LoadInput::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 806–806

```
806 Возвращает true
```

<a id="sym-1905467"></a>

## hlsl::DxilInst_LoadInput::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 807 · function

```
bool hlsl::DxilInst_LoadInput::isArgumentListValid() const
```

AST · строки 807–811

```
808 Если (5 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
809   Возвращает false
810 Возвращает true
```

<a id="sym-1905468"></a>

## hlsl::DxilInst_LoadInput::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 813 · function

```
bool hlsl::DxilInst_LoadInput::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 813–813

```
813 Возвращает false
```

<a id="sym-1905469"></a>

## hlsl::DxilInst_LoadInput::get_inputSigId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 822 · function

```
llvm::Value * hlsl::DxilInst_LoadInput::get_inputSigId() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 822–822

```
822 Возвращает Instr->getOperand(1)
```

<a id="sym-1905470"></a>

## hlsl::DxilInst_LoadInput::set_inputSigId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 823 · function

```
void hlsl::DxilInst_LoadInput::set_inputSigId(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 823–823

```
823 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905471"></a>

## hlsl::DxilInst_LoadInput::get_rowIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 824 · function

```
llvm::Value * hlsl::DxilInst_LoadInput::get_rowIndex() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 824–824

```
824 Возвращает Instr->getOperand(2)
```

<a id="sym-1905472"></a>

## hlsl::DxilInst_LoadInput::set_rowIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 825 · function

```
void hlsl::DxilInst_LoadInput::set_rowIndex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 825–825

```
825 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1905473"></a>

## hlsl::DxilInst_LoadInput::get_colIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 826 · function

```
llvm::Value * hlsl::DxilInst_LoadInput::get_colIndex() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 826–826

```
826 Возвращает Instr->getOperand(3)
```

<a id="sym-1905474"></a>

## hlsl::DxilInst_LoadInput::set_colIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 827 · function

```
void hlsl::DxilInst_LoadInput::set_colIndex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 827–827

```
827 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1905475"></a>

## hlsl::DxilInst_LoadInput::get_gsVertexAxis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 828 · function

```
llvm::Value * hlsl::DxilInst_LoadInput::get_gsVertexAxis() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 828–828

```
828 Возвращает Instr->getOperand(4)
```

<a id="sym-1905476"></a>

## hlsl::DxilInst_LoadInput::set_gsVertexAxis

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 829 · function

```
void hlsl::DxilInst_LoadInput::set_gsVertexAxis(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 829–829

```
829 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1905477"></a>

## hlsl::DxilInst_StoreOutput::DxilInst_StoreOutput

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 836 · function

```
hlsl::DxilInst_StoreOutput::DxilInst_StoreOutput(llvm::Instruction * pInstr)
```

AST · строки 836–836

```
836 Инициализирует — : Instr(pInstr)
836 Пустое тело функции.
```

<a id="sym-1905478"></a>

## hlsl::DxilInst_StoreOutput::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 837 · function

```
hlsl::DxilInst_StoreOutput::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::StoreOutput. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 837–839

```
838 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::StoreOutput)
```

<a id="sym-1905479"></a>

## hlsl::DxilInst_StoreOutput::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 841 · function

```
bool hlsl::DxilInst_StoreOutput::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 841–841

```
841 Возвращает true
```

<a id="sym-1905480"></a>

## hlsl::DxilInst_StoreOutput::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 842 · function

```
bool hlsl::DxilInst_StoreOutput::isArgumentListValid() const
```

AST · строки 842–846

```
843 Если (5 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
844   Возвращает false
845 Возвращает true
```

<a id="sym-1905481"></a>

## hlsl::DxilInst_StoreOutput::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 848 · function

```
bool hlsl::DxilInst_StoreOutput::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 848–848

```
848 Возвращает false
```

<a id="sym-1905482"></a>

## hlsl::DxilInst_StoreOutput::get_outputSigId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 857 · function

```
llvm::Value * hlsl::DxilInst_StoreOutput::get_outputSigId() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 857–857

```
857 Возвращает Instr->getOperand(1)
```

<a id="sym-1905483"></a>

## hlsl::DxilInst_StoreOutput::set_outputSigId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 858 · function

```
void hlsl::DxilInst_StoreOutput::set_outputSigId(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 858–858

```
858 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905484"></a>

## hlsl::DxilInst_StoreOutput::get_rowIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 859 · function

```
llvm::Value * hlsl::DxilInst_StoreOutput::get_rowIndex() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 859–859

```
859 Возвращает Instr->getOperand(2)
```

<a id="sym-1905485"></a>

## hlsl::DxilInst_StoreOutput::set_rowIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 860 · function

```
void hlsl::DxilInst_StoreOutput::set_rowIndex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 860–860

```
860 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1905486"></a>

## hlsl::DxilInst_StoreOutput::get_colIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 861 · function

```
llvm::Value * hlsl::DxilInst_StoreOutput::get_colIndex() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 861–861

```
861 Возвращает Instr->getOperand(3)
```

<a id="sym-1905487"></a>

## hlsl::DxilInst_StoreOutput::set_colIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 862 · function

```
void hlsl::DxilInst_StoreOutput::set_colIndex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 862–862

```
862 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1905488"></a>

## hlsl::DxilInst_StoreOutput::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 863 · function

```
llvm::Value * hlsl::DxilInst_StoreOutput::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 863–863

```
863 Возвращает Instr->getOperand(4)
```

<a id="sym-1905489"></a>

## hlsl::DxilInst_StoreOutput::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 864 · function

```
void hlsl::DxilInst_StoreOutput::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 864–864

```
864 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1905490"></a>

## hlsl::DxilInst_FAbs::DxilInst_FAbs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 871 · function

```
hlsl::DxilInst_FAbs::DxilInst_FAbs(llvm::Instruction * pInstr)
```

AST · строки 871–871

```
871 Инициализирует — : Instr(pInstr)
871 Пустое тело функции.
```

<a id="sym-1905491"></a>

## hlsl::DxilInst_FAbs::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 872 · function

```
hlsl::DxilInst_FAbs::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::FAbs. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 872–874

```
873 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::FAbs)
```

<a id="sym-1905492"></a>

## hlsl::DxilInst_FAbs::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 876 · function

```
bool hlsl::DxilInst_FAbs::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 876–876

```
876 Возвращает true
```

<a id="sym-1905493"></a>

## hlsl::DxilInst_FAbs::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 877 · function

```
bool hlsl::DxilInst_FAbs::isArgumentListValid() const
```

AST · строки 877–881

```
878 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
879   Возвращает false
880 Возвращает true
```

<a id="sym-1905494"></a>

## hlsl::DxilInst_FAbs::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 883 · function

```
bool hlsl::DxilInst_FAbs::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 883–883

```
883 Возвращает false
```

<a id="sym-1905495"></a>

## hlsl::DxilInst_FAbs::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 889 · function

```
llvm::Value * hlsl::DxilInst_FAbs::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 889–889

```
889 Возвращает Instr->getOperand(1)
```

<a id="sym-1905496"></a>

## hlsl::DxilInst_FAbs::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 890 · function

```
void hlsl::DxilInst_FAbs::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 890–890

```
890 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905497"></a>

## hlsl::DxilInst_Saturate::DxilInst_Saturate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 898 · function

```
hlsl::DxilInst_Saturate::DxilInst_Saturate(llvm::Instruction * pInstr)
```

AST · строки 898–898

```
898 Инициализирует — : Instr(pInstr)
898 Пустое тело функции.
```

<a id="sym-1905498"></a>

## hlsl::DxilInst_Saturate::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 899 · function

```
hlsl::DxilInst_Saturate::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Saturate. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 899–901

```
900 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Saturate)
```

<a id="sym-1905499"></a>

## hlsl::DxilInst_Saturate::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 903 · function

```
bool hlsl::DxilInst_Saturate::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 903–903

```
903 Возвращает true
```

<a id="sym-1905500"></a>

## hlsl::DxilInst_Saturate::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 904 · function

```
bool hlsl::DxilInst_Saturate::isArgumentListValid() const
```

AST · строки 904–908

```
905 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
906   Возвращает false
907 Возвращает true
```

<a id="sym-1905501"></a>

## hlsl::DxilInst_Saturate::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 910 · function

```
bool hlsl::DxilInst_Saturate::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 910–910

```
910 Возвращает false
```

<a id="sym-1905502"></a>

## hlsl::DxilInst_Saturate::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 916 · function

```
llvm::Value * hlsl::DxilInst_Saturate::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 916–916

```
916 Возвращает Instr->getOperand(1)
```

<a id="sym-1905503"></a>

## hlsl::DxilInst_Saturate::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 917 · function

```
void hlsl::DxilInst_Saturate::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 917–917

```
917 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905504"></a>

## hlsl::DxilInst_IsNaN::DxilInst_IsNaN

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 924 · function

```
hlsl::DxilInst_IsNaN::DxilInst_IsNaN(llvm::Instruction * pInstr)
```

AST · строки 924–924

```
924 Инициализирует — : Instr(pInstr)
924 Пустое тело функции.
```

<a id="sym-1905505"></a>

## hlsl::DxilInst_IsNaN::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 925 · function

```
hlsl::DxilInst_IsNaN::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::IsNaN. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 925–927

```
926 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::IsNaN)
```

<a id="sym-1905506"></a>

## hlsl::DxilInst_IsNaN::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 929 · function

```
bool hlsl::DxilInst_IsNaN::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 929–929

```
929 Возвращает true
```

<a id="sym-1905507"></a>

## hlsl::DxilInst_IsNaN::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 930 · function

```
bool hlsl::DxilInst_IsNaN::isArgumentListValid() const
```

AST · строки 930–934

```
931 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
932   Возвращает false
933 Возвращает true
```

<a id="sym-1905508"></a>

## hlsl::DxilInst_IsNaN::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 936 · function

```
bool hlsl::DxilInst_IsNaN::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 936–936

```
936 Возвращает false
```

<a id="sym-1905509"></a>

## hlsl::DxilInst_IsNaN::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 942 · function

```
llvm::Value * hlsl::DxilInst_IsNaN::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 942–942

```
942 Возвращает Instr->getOperand(1)
```

<a id="sym-1905510"></a>

## hlsl::DxilInst_IsNaN::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 943 · function

```
void hlsl::DxilInst_IsNaN::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 943–943

```
943 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905511"></a>

## hlsl::DxilInst_IsInf::DxilInst_IsInf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 950 · function

```
hlsl::DxilInst_IsInf::DxilInst_IsInf(llvm::Instruction * pInstr)
```

AST · строки 950–950

```
950 Инициализирует — : Instr(pInstr)
950 Пустое тело функции.
```

<a id="sym-1905512"></a>

## hlsl::DxilInst_IsInf::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 951 · function

```
hlsl::DxilInst_IsInf::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::IsInf. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 951–953

```
952 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::IsInf)
```

<a id="sym-1905513"></a>

## hlsl::DxilInst_IsInf::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 955 · function

```
bool hlsl::DxilInst_IsInf::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 955–955

```
955 Возвращает true
```

<a id="sym-1905514"></a>

## hlsl::DxilInst_IsInf::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 956 · function

```
bool hlsl::DxilInst_IsInf::isArgumentListValid() const
```

AST · строки 956–960

```
957 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
958   Возвращает false
959 Возвращает true
```

<a id="sym-1905515"></a>

## hlsl::DxilInst_IsInf::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 962 · function

```
bool hlsl::DxilInst_IsInf::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 962–962

```
962 Возвращает false
```

<a id="sym-1905516"></a>

## hlsl::DxilInst_IsInf::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 968 · function

```
llvm::Value * hlsl::DxilInst_IsInf::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 968–968

```
968 Возвращает Instr->getOperand(1)
```

<a id="sym-1905517"></a>

## hlsl::DxilInst_IsInf::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 969 · function

```
void hlsl::DxilInst_IsInf::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 969–969

```
969 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905518"></a>

## hlsl::DxilInst_IsFinite::DxilInst_IsFinite

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 976 · function

```
hlsl::DxilInst_IsFinite::DxilInst_IsFinite(llvm::Instruction * pInstr)
```

AST · строки 976–976

```
976 Инициализирует — : Instr(pInstr)
976 Пустое тело функции.
```

<a id="sym-1905519"></a>

## hlsl::DxilInst_IsFinite::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 977 · function

```
hlsl::DxilInst_IsFinite::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::IsFinite. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 977–979

```
978 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::IsFinite)
```

<a id="sym-1905520"></a>

## hlsl::DxilInst_IsFinite::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 981 · function

```
bool hlsl::DxilInst_IsFinite::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 981–981

```
981 Возвращает true
```

<a id="sym-1905521"></a>

## hlsl::DxilInst_IsFinite::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 982 · function

```
bool hlsl::DxilInst_IsFinite::isArgumentListValid() const
```

AST · строки 982–986

```
983 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
984   Возвращает false
985 Возвращает true
```

<a id="sym-1905522"></a>

## hlsl::DxilInst_IsFinite::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 988 · function

```
bool hlsl::DxilInst_IsFinite::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 988–988

```
988 Возвращает false
```

<a id="sym-1905523"></a>

## hlsl::DxilInst_IsFinite::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 994 · function

```
llvm::Value * hlsl::DxilInst_IsFinite::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 994–994

```
994 Возвращает Instr->getOperand(1)
```

<a id="sym-1905524"></a>

## hlsl::DxilInst_IsFinite::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 995 · function

```
void hlsl::DxilInst_IsFinite::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 995–995

```
995 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905525"></a>

## hlsl::DxilInst_IsNormal::DxilInst_IsNormal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1002 · function

```
hlsl::DxilInst_IsNormal::DxilInst_IsNormal(llvm::Instruction * pInstr)
```

AST · строки 1002–1002

```
1002 Инициализирует — : Instr(pInstr)
1002 Пустое тело функции.
```

<a id="sym-1905526"></a>

## hlsl::DxilInst_IsNormal::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1003 · function

```
hlsl::DxilInst_IsNormal::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::IsNormal. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1003–1005

```
1004 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::IsNormal)
```

<a id="sym-1905527"></a>

## hlsl::DxilInst_IsNormal::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1007 · function

```
bool hlsl::DxilInst_IsNormal::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1007–1007

```
1007 Возвращает true
```

<a id="sym-1905528"></a>

## hlsl::DxilInst_IsNormal::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1008 · function

```
bool hlsl::DxilInst_IsNormal::isArgumentListValid() const
```

AST · строки 1008–1012

```
1009 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1010   Возвращает false
1011 Возвращает true
```

<a id="sym-1905529"></a>

## hlsl::DxilInst_IsNormal::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1014 · function

```
bool hlsl::DxilInst_IsNormal::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1014–1014

```
1014 Возвращает false
```

<a id="sym-1905530"></a>

## hlsl::DxilInst_IsNormal::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1020 · function

```
llvm::Value * hlsl::DxilInst_IsNormal::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1020–1020

```
1020 Возвращает Instr->getOperand(1)
```

<a id="sym-1905531"></a>

## hlsl::DxilInst_IsNormal::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1021 · function

```
void hlsl::DxilInst_IsNormal::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1021–1021

```
1021 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905532"></a>

## hlsl::DxilInst_Cos::DxilInst_Cos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1028 · function

```
hlsl::DxilInst_Cos::DxilInst_Cos(llvm::Instruction * pInstr)
```

AST · строки 1028–1028

```
1028 Инициализирует — : Instr(pInstr)
1028 Пустое тело функции.
```

<a id="sym-1905533"></a>

## hlsl::DxilInst_Cos::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1029 · function

```
hlsl::DxilInst_Cos::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Cos. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1029–1031

```
1030 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Cos)
```

<a id="sym-1905534"></a>

## hlsl::DxilInst_Cos::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1033 · function

```
bool hlsl::DxilInst_Cos::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1033–1033

```
1033 Возвращает true
```

<a id="sym-1905535"></a>

## hlsl::DxilInst_Cos::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1034 · function

```
bool hlsl::DxilInst_Cos::isArgumentListValid() const
```

AST · строки 1034–1038

```
1035 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1036   Возвращает false
1037 Возвращает true
```

<a id="sym-1905536"></a>

## hlsl::DxilInst_Cos::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1040 · function

```
bool hlsl::DxilInst_Cos::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1040–1040

```
1040 Возвращает false
```

<a id="sym-1905537"></a>

## hlsl::DxilInst_Cos::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1046 · function

```
llvm::Value * hlsl::DxilInst_Cos::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1046–1046

```
1046 Возвращает Instr->getOperand(1)
```

<a id="sym-1905538"></a>

## hlsl::DxilInst_Cos::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1047 · function

```
void hlsl::DxilInst_Cos::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1047–1047

```
1047 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905539"></a>

## hlsl::DxilInst_Sin::DxilInst_Sin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1054 · function

```
hlsl::DxilInst_Sin::DxilInst_Sin(llvm::Instruction * pInstr)
```

AST · строки 1054–1054

```
1054 Инициализирует — : Instr(pInstr)
1054 Пустое тело функции.
```

<a id="sym-1905540"></a>

## hlsl::DxilInst_Sin::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1055 · function

```
hlsl::DxilInst_Sin::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Sin. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1055–1057

```
1056 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Sin)
```

<a id="sym-1905541"></a>

## hlsl::DxilInst_Sin::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1059 · function

```
bool hlsl::DxilInst_Sin::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1059–1059

```
1059 Возвращает true
```

<a id="sym-1905542"></a>

## hlsl::DxilInst_Sin::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1060 · function

```
bool hlsl::DxilInst_Sin::isArgumentListValid() const
```

AST · строки 1060–1064

```
1061 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1062   Возвращает false
1063 Возвращает true
```

<a id="sym-1905543"></a>

## hlsl::DxilInst_Sin::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1066 · function

```
bool hlsl::DxilInst_Sin::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1066–1066

```
1066 Возвращает false
```

<a id="sym-1905544"></a>

## hlsl::DxilInst_Sin::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1072 · function

```
llvm::Value * hlsl::DxilInst_Sin::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1072–1072

```
1072 Возвращает Instr->getOperand(1)
```

<a id="sym-1905545"></a>

## hlsl::DxilInst_Sin::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1073 · function

```
void hlsl::DxilInst_Sin::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1073–1073

```
1073 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905546"></a>

## hlsl::DxilInst_Tan::DxilInst_Tan

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1080 · function

```
hlsl::DxilInst_Tan::DxilInst_Tan(llvm::Instruction * pInstr)
```

AST · строки 1080–1080

```
1080 Инициализирует — : Instr(pInstr)
1080 Пустое тело функции.
```

<a id="sym-1905547"></a>

## hlsl::DxilInst_Tan::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1081 · function

```
hlsl::DxilInst_Tan::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Tan. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1081–1083

```
1082 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Tan)
```

<a id="sym-1905548"></a>

## hlsl::DxilInst_Tan::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1085 · function

```
bool hlsl::DxilInst_Tan::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1085–1085

```
1085 Возвращает true
```

<a id="sym-1905549"></a>

## hlsl::DxilInst_Tan::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1086 · function

```
bool hlsl::DxilInst_Tan::isArgumentListValid() const
```

AST · строки 1086–1090

```
1087 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1088   Возвращает false
1089 Возвращает true
```

<a id="sym-1905550"></a>

## hlsl::DxilInst_Tan::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1092 · function

```
bool hlsl::DxilInst_Tan::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1092–1092

```
1092 Возвращает false
```

<a id="sym-1905551"></a>

## hlsl::DxilInst_Tan::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1098 · function

```
llvm::Value * hlsl::DxilInst_Tan::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1098–1098

```
1098 Возвращает Instr->getOperand(1)
```

<a id="sym-1905552"></a>

## hlsl::DxilInst_Tan::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1099 · function

```
void hlsl::DxilInst_Tan::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1099–1099

```
1099 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905553"></a>

## hlsl::DxilInst_Acos::DxilInst_Acos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1107 · function

```
hlsl::DxilInst_Acos::DxilInst_Acos(llvm::Instruction * pInstr)
```

AST · строки 1107–1107

```
1107 Инициализирует — : Instr(pInstr)
1107 Пустое тело функции.
```

<a id="sym-1905554"></a>

## hlsl::DxilInst_Acos::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1108 · function

```
hlsl::DxilInst_Acos::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Acos. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1108–1110

```
1109 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Acos)
```

<a id="sym-1905555"></a>

## hlsl::DxilInst_Acos::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1112 · function

```
bool hlsl::DxilInst_Acos::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1112–1112

```
1112 Возвращает true
```

<a id="sym-1905556"></a>

## hlsl::DxilInst_Acos::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1113 · function

```
bool hlsl::DxilInst_Acos::isArgumentListValid() const
```

AST · строки 1113–1117

```
1114 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1115   Возвращает false
1116 Возвращает true
```

<a id="sym-1905557"></a>

## hlsl::DxilInst_Acos::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1119 · function

```
bool hlsl::DxilInst_Acos::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1119–1119

```
1119 Возвращает false
```

<a id="sym-1905558"></a>

## hlsl::DxilInst_Acos::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1125 · function

```
llvm::Value * hlsl::DxilInst_Acos::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1125–1125

```
1125 Возвращает Instr->getOperand(1)
```

<a id="sym-1905559"></a>

## hlsl::DxilInst_Acos::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1126 · function

```
void hlsl::DxilInst_Acos::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1126–1126

```
1126 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905560"></a>

## hlsl::DxilInst_Asin::DxilInst_Asin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1134 · function

```
hlsl::DxilInst_Asin::DxilInst_Asin(llvm::Instruction * pInstr)
```

AST · строки 1134–1134

```
1134 Инициализирует — : Instr(pInstr)
1134 Пустое тело функции.
```

<a id="sym-1905561"></a>

## hlsl::DxilInst_Asin::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1135 · function

```
hlsl::DxilInst_Asin::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Asin. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1135–1137

```
1136 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Asin)
```

<a id="sym-1905562"></a>

## hlsl::DxilInst_Asin::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1139 · function

```
bool hlsl::DxilInst_Asin::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1139–1139

```
1139 Возвращает true
```

<a id="sym-1905563"></a>

## hlsl::DxilInst_Asin::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1140 · function

```
bool hlsl::DxilInst_Asin::isArgumentListValid() const
```

AST · строки 1140–1144

```
1141 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1142   Возвращает false
1143 Возвращает true
```

<a id="sym-1905564"></a>

## hlsl::DxilInst_Asin::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1146 · function

```
bool hlsl::DxilInst_Asin::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1146–1146

```
1146 Возвращает false
```

<a id="sym-1905565"></a>

## hlsl::DxilInst_Asin::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1152 · function

```
llvm::Value * hlsl::DxilInst_Asin::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1152–1152

```
1152 Возвращает Instr->getOperand(1)
```

<a id="sym-1905566"></a>

## hlsl::DxilInst_Asin::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1153 · function

```
void hlsl::DxilInst_Asin::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1153–1153

```
1153 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905567"></a>

## hlsl::DxilInst_Atan::DxilInst_Atan

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1161 · function

```
hlsl::DxilInst_Atan::DxilInst_Atan(llvm::Instruction * pInstr)
```

AST · строки 1161–1161

```
1161 Инициализирует — : Instr(pInstr)
1161 Пустое тело функции.
```

<a id="sym-1905568"></a>

## hlsl::DxilInst_Atan::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1162 · function

```
hlsl::DxilInst_Atan::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Atan. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1162–1164

```
1163 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Atan)
```

<a id="sym-1905569"></a>

## hlsl::DxilInst_Atan::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1166 · function

```
bool hlsl::DxilInst_Atan::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1166–1166

```
1166 Возвращает true
```

<a id="sym-1905570"></a>

## hlsl::DxilInst_Atan::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1167 · function

```
bool hlsl::DxilInst_Atan::isArgumentListValid() const
```

AST · строки 1167–1171

```
1168 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1169   Возвращает false
1170 Возвращает true
```

<a id="sym-1905571"></a>

## hlsl::DxilInst_Atan::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1173 · function

```
bool hlsl::DxilInst_Atan::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1173–1173

```
1173 Возвращает false
```

<a id="sym-1905572"></a>

## hlsl::DxilInst_Atan::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1179 · function

```
llvm::Value * hlsl::DxilInst_Atan::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1179–1179

```
1179 Возвращает Instr->getOperand(1)
```

<a id="sym-1905573"></a>

## hlsl::DxilInst_Atan::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1180 · function

```
void hlsl::DxilInst_Atan::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1180–1180

```
1180 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905574"></a>

## hlsl::DxilInst_Hcos::DxilInst_Hcos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1187 · function

```
hlsl::DxilInst_Hcos::DxilInst_Hcos(llvm::Instruction * pInstr)
```

AST · строки 1187–1187

```
1187 Инициализирует — : Instr(pInstr)
1187 Пустое тело функции.
```

<a id="sym-1905575"></a>

## hlsl::DxilInst_Hcos::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1188 · function

```
hlsl::DxilInst_Hcos::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Hcos. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1188–1190

```
1189 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Hcos)
```

<a id="sym-1905576"></a>

## hlsl::DxilInst_Hcos::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1192 · function

```
bool hlsl::DxilInst_Hcos::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1192–1192

```
1192 Возвращает true
```

<a id="sym-1905577"></a>

## hlsl::DxilInst_Hcos::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1193 · function

```
bool hlsl::DxilInst_Hcos::isArgumentListValid() const
```

AST · строки 1193–1197

```
1194 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1195   Возвращает false
1196 Возвращает true
```

<a id="sym-1905578"></a>

## hlsl::DxilInst_Hcos::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1199 · function

```
bool hlsl::DxilInst_Hcos::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1199–1199

```
1199 Возвращает false
```

<a id="sym-1905579"></a>

## hlsl::DxilInst_Hcos::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1205 · function

```
llvm::Value * hlsl::DxilInst_Hcos::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1205–1205

```
1205 Возвращает Instr->getOperand(1)
```

<a id="sym-1905580"></a>

## hlsl::DxilInst_Hcos::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1206 · function

```
void hlsl::DxilInst_Hcos::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1206–1206

```
1206 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905581"></a>

## hlsl::DxilInst_Hsin::DxilInst_Hsin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1213 · function

```
hlsl::DxilInst_Hsin::DxilInst_Hsin(llvm::Instruction * pInstr)
```

AST · строки 1213–1213

```
1213 Инициализирует — : Instr(pInstr)
1213 Пустое тело функции.
```

<a id="sym-1905582"></a>

## hlsl::DxilInst_Hsin::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1214 · function

```
hlsl::DxilInst_Hsin::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Hsin. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1214–1216

```
1215 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Hsin)
```

<a id="sym-1905583"></a>

## hlsl::DxilInst_Hsin::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1218 · function

```
bool hlsl::DxilInst_Hsin::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1218–1218

```
1218 Возвращает true
```

<a id="sym-1905584"></a>

## hlsl::DxilInst_Hsin::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1219 · function

```
bool hlsl::DxilInst_Hsin::isArgumentListValid() const
```

AST · строки 1219–1223

```
1220 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1221   Возвращает false
1222 Возвращает true
```

<a id="sym-1905585"></a>

## hlsl::DxilInst_Hsin::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1225 · function

```
bool hlsl::DxilInst_Hsin::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1225–1225

```
1225 Возвращает false
```

<a id="sym-1905586"></a>

## hlsl::DxilInst_Hsin::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1231 · function

```
llvm::Value * hlsl::DxilInst_Hsin::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1231–1231

```
1231 Возвращает Instr->getOperand(1)
```

<a id="sym-1905587"></a>

## hlsl::DxilInst_Hsin::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1232 · function

```
void hlsl::DxilInst_Hsin::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1232–1232

```
1232 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905588"></a>

## hlsl::DxilInst_Htan::DxilInst_Htan

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1239 · function

```
hlsl::DxilInst_Htan::DxilInst_Htan(llvm::Instruction * pInstr)
```

AST · строки 1239–1239

```
1239 Инициализирует — : Instr(pInstr)
1239 Пустое тело функции.
```

<a id="sym-1905589"></a>

## hlsl::DxilInst_Htan::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1240 · function

```
hlsl::DxilInst_Htan::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Htan. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1240–1242

```
1241 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Htan)
```

<a id="sym-1905590"></a>

## hlsl::DxilInst_Htan::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1244 · function

```
bool hlsl::DxilInst_Htan::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1244–1244

```
1244 Возвращает true
```

<a id="sym-1905591"></a>

## hlsl::DxilInst_Htan::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1245 · function

```
bool hlsl::DxilInst_Htan::isArgumentListValid() const
```

AST · строки 1245–1249

```
1246 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1247   Возвращает false
1248 Возвращает true
```

<a id="sym-1905592"></a>

## hlsl::DxilInst_Htan::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1251 · function

```
bool hlsl::DxilInst_Htan::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1251–1251

```
1251 Возвращает false
```

<a id="sym-1905593"></a>

## hlsl::DxilInst_Htan::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1257 · function

```
llvm::Value * hlsl::DxilInst_Htan::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1257–1257

```
1257 Возвращает Instr->getOperand(1)
```

<a id="sym-1905594"></a>

## hlsl::DxilInst_Htan::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1258 · function

```
void hlsl::DxilInst_Htan::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1258–1258

```
1258 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905595"></a>

## hlsl::DxilInst_Exp::DxilInst_Exp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1265 · function

```
hlsl::DxilInst_Exp::DxilInst_Exp(llvm::Instruction * pInstr)
```

AST · строки 1265–1265

```
1265 Инициализирует — : Instr(pInstr)
1265 Пустое тело функции.
```

<a id="sym-1905596"></a>

## hlsl::DxilInst_Exp::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1266 · function

```
hlsl::DxilInst_Exp::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Exp. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1266–1268

```
1267 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Exp)
```

<a id="sym-1905597"></a>

## hlsl::DxilInst_Exp::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1270 · function

```
bool hlsl::DxilInst_Exp::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1270–1270

```
1270 Возвращает true
```

<a id="sym-1905598"></a>

## hlsl::DxilInst_Exp::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1271 · function

```
bool hlsl::DxilInst_Exp::isArgumentListValid() const
```

AST · строки 1271–1275

```
1272 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1273   Возвращает false
1274 Возвращает true
```

<a id="sym-1905599"></a>

## hlsl::DxilInst_Exp::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1277 · function

```
bool hlsl::DxilInst_Exp::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1277–1277

```
1277 Возвращает false
```

<a id="sym-1905600"></a>

## hlsl::DxilInst_Exp::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1283 · function

```
llvm::Value * hlsl::DxilInst_Exp::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1283–1283

```
1283 Возвращает Instr->getOperand(1)
```

<a id="sym-1905601"></a>

## hlsl::DxilInst_Exp::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1284 · function

```
void hlsl::DxilInst_Exp::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1284–1284

```
1284 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905602"></a>

## hlsl::DxilInst_Frc::DxilInst_Frc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1291 · function

```
hlsl::DxilInst_Frc::DxilInst_Frc(llvm::Instruction * pInstr)
```

AST · строки 1291–1291

```
1291 Инициализирует — : Instr(pInstr)
1291 Пустое тело функции.
```

<a id="sym-1905603"></a>

## hlsl::DxilInst_Frc::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1292 · function

```
hlsl::DxilInst_Frc::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Frc. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1292–1294

```
1293 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Frc)
```

<a id="sym-1905604"></a>

## hlsl::DxilInst_Frc::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1296 · function

```
bool hlsl::DxilInst_Frc::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1296–1296

```
1296 Возвращает true
```

<a id="sym-1905605"></a>

## hlsl::DxilInst_Frc::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1297 · function

```
bool hlsl::DxilInst_Frc::isArgumentListValid() const
```

AST · строки 1297–1301

```
1298 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1299   Возвращает false
1300 Возвращает true
```

<a id="sym-1905606"></a>

## hlsl::DxilInst_Frc::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1303 · function

```
bool hlsl::DxilInst_Frc::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1303–1303

```
1303 Возвращает false
```

<a id="sym-1905607"></a>

## hlsl::DxilInst_Frc::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1309 · function

```
llvm::Value * hlsl::DxilInst_Frc::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1309–1309

```
1309 Возвращает Instr->getOperand(1)
```

<a id="sym-1905608"></a>

## hlsl::DxilInst_Frc::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1310 · function

```
void hlsl::DxilInst_Frc::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1310–1310

```
1310 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905609"></a>

## hlsl::DxilInst_Log::DxilInst_Log

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1317 · function

```
hlsl::DxilInst_Log::DxilInst_Log(llvm::Instruction * pInstr)
```

AST · строки 1317–1317

```
1317 Инициализирует — : Instr(pInstr)
1317 Пустое тело функции.
```

<a id="sym-1905610"></a>

## hlsl::DxilInst_Log::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1318 · function

```
hlsl::DxilInst_Log::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Log. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1318–1320

```
1319 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Log)
```

<a id="sym-1905611"></a>

## hlsl::DxilInst_Log::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1322 · function

```
bool hlsl::DxilInst_Log::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1322–1322

```
1322 Возвращает true
```

<a id="sym-1905612"></a>

## hlsl::DxilInst_Log::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1323 · function

```
bool hlsl::DxilInst_Log::isArgumentListValid() const
```

AST · строки 1323–1327

```
1324 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1325   Возвращает false
1326 Возвращает true
```

<a id="sym-1905613"></a>

## hlsl::DxilInst_Log::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1329 · function

```
bool hlsl::DxilInst_Log::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1329–1329

```
1329 Возвращает false
```

<a id="sym-1905614"></a>

## hlsl::DxilInst_Log::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1335 · function

```
llvm::Value * hlsl::DxilInst_Log::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1335–1335

```
1335 Возвращает Instr->getOperand(1)
```

<a id="sym-1905615"></a>

## hlsl::DxilInst_Log::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1336 · function

```
void hlsl::DxilInst_Log::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1336–1336

```
1336 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905616"></a>

## hlsl::DxilInst_Sqrt::DxilInst_Sqrt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1343 · function

```
hlsl::DxilInst_Sqrt::DxilInst_Sqrt(llvm::Instruction * pInstr)
```

AST · строки 1343–1343

```
1343 Инициализирует — : Instr(pInstr)
1343 Пустое тело функции.
```

<a id="sym-1905617"></a>

## hlsl::DxilInst_Sqrt::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1344 · function

```
hlsl::DxilInst_Sqrt::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Sqrt. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1344–1346

```
1345 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Sqrt)
```

<a id="sym-1905618"></a>

## hlsl::DxilInst_Sqrt::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1348 · function

```
bool hlsl::DxilInst_Sqrt::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1348–1348

```
1348 Возвращает true
```

<a id="sym-1905619"></a>

## hlsl::DxilInst_Sqrt::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1349 · function

```
bool hlsl::DxilInst_Sqrt::isArgumentListValid() const
```

AST · строки 1349–1353

```
1350 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1351   Возвращает false
1352 Возвращает true
```

<a id="sym-1905620"></a>

## hlsl::DxilInst_Sqrt::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1355 · function

```
bool hlsl::DxilInst_Sqrt::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1355–1355

```
1355 Возвращает false
```

<a id="sym-1905621"></a>

## hlsl::DxilInst_Sqrt::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1361 · function

```
llvm::Value * hlsl::DxilInst_Sqrt::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1361–1361

```
1361 Возвращает Instr->getOperand(1)
```

<a id="sym-1905622"></a>

## hlsl::DxilInst_Sqrt::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1362 · function

```
void hlsl::DxilInst_Sqrt::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1362–1362

```
1362 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905623"></a>

## hlsl::DxilInst_Rsqrt::DxilInst_Rsqrt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1369 · function

```
hlsl::DxilInst_Rsqrt::DxilInst_Rsqrt(llvm::Instruction * pInstr)
```

AST · строки 1369–1369

```
1369 Инициализирует — : Instr(pInstr)
1369 Пустое тело функции.
```

<a id="sym-1905624"></a>

## hlsl::DxilInst_Rsqrt::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1370 · function

```
hlsl::DxilInst_Rsqrt::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Rsqrt. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1370–1372

```
1371 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Rsqrt)
```

<a id="sym-1905625"></a>

## hlsl::DxilInst_Rsqrt::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1374 · function

```
bool hlsl::DxilInst_Rsqrt::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1374–1374

```
1374 Возвращает true
```

<a id="sym-1905626"></a>

## hlsl::DxilInst_Rsqrt::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1375 · function

```
bool hlsl::DxilInst_Rsqrt::isArgumentListValid() const
```

AST · строки 1375–1379

```
1376 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1377   Возвращает false
1378 Возвращает true
```

<a id="sym-1905627"></a>

## hlsl::DxilInst_Rsqrt::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1381 · function

```
bool hlsl::DxilInst_Rsqrt::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1381–1381

```
1381 Возвращает false
```

<a id="sym-1905628"></a>

## hlsl::DxilInst_Rsqrt::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1387 · function

```
llvm::Value * hlsl::DxilInst_Rsqrt::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1387–1387

```
1387 Возвращает Instr->getOperand(1)
```

<a id="sym-1905629"></a>

## hlsl::DxilInst_Rsqrt::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1388 · function

```
void hlsl::DxilInst_Rsqrt::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1388–1388

```
1388 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905630"></a>

## hlsl::DxilInst_Round_ne::DxilInst_Round_ne

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1395 · function

```
hlsl::DxilInst_Round_ne::DxilInst_Round_ne(llvm::Instruction * pInstr)
```

AST · строки 1395–1395

```
1395 Инициализирует — : Instr(pInstr)
1395 Пустое тело функции.
```

<a id="sym-1905631"></a>

## hlsl::DxilInst_Round_ne::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1396 · function

```
hlsl::DxilInst_Round_ne::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Round_ne. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1396–1398

```
1397 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Round_ne)
```

<a id="sym-1905632"></a>

## hlsl::DxilInst_Round_ne::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1400 · function

```
bool hlsl::DxilInst_Round_ne::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1400–1400

```
1400 Возвращает true
```

<a id="sym-1905633"></a>

## hlsl::DxilInst_Round_ne::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1401 · function

```
bool hlsl::DxilInst_Round_ne::isArgumentListValid() const
```

AST · строки 1401–1405

```
1402 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1403   Возвращает false
1404 Возвращает true
```

<a id="sym-1905634"></a>

## hlsl::DxilInst_Round_ne::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1407 · function

```
bool hlsl::DxilInst_Round_ne::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1407–1407

```
1407 Возвращает false
```

<a id="sym-1905635"></a>

## hlsl::DxilInst_Round_ne::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1413 · function

```
llvm::Value * hlsl::DxilInst_Round_ne::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1413–1413

```
1413 Возвращает Instr->getOperand(1)
```

<a id="sym-1905636"></a>

## hlsl::DxilInst_Round_ne::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1414 · function

```
void hlsl::DxilInst_Round_ne::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1414–1414

```
1414 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905637"></a>

## hlsl::DxilInst_Round_ni::DxilInst_Round_ni

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1421 · function

```
hlsl::DxilInst_Round_ni::DxilInst_Round_ni(llvm::Instruction * pInstr)
```

AST · строки 1421–1421

```
1421 Инициализирует — : Instr(pInstr)
1421 Пустое тело функции.
```

<a id="sym-1905638"></a>

## hlsl::DxilInst_Round_ni::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1422 · function

```
hlsl::DxilInst_Round_ni::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Round_ni. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1422–1424

```
1423 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Round_ni)
```

<a id="sym-1905639"></a>

## hlsl::DxilInst_Round_ni::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1426 · function

```
bool hlsl::DxilInst_Round_ni::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1426–1426

```
1426 Возвращает true
```

<a id="sym-1905640"></a>

## hlsl::DxilInst_Round_ni::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1427 · function

```
bool hlsl::DxilInst_Round_ni::isArgumentListValid() const
```

AST · строки 1427–1431

```
1428 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1429   Возвращает false
1430 Возвращает true
```

<a id="sym-1905641"></a>

## hlsl::DxilInst_Round_ni::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1433 · function

```
bool hlsl::DxilInst_Round_ni::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1433–1433

```
1433 Возвращает false
```

<a id="sym-1905642"></a>

## hlsl::DxilInst_Round_ni::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1439 · function

```
llvm::Value * hlsl::DxilInst_Round_ni::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1439–1439

```
1439 Возвращает Instr->getOperand(1)
```

<a id="sym-1905643"></a>

## hlsl::DxilInst_Round_ni::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1440 · function

```
void hlsl::DxilInst_Round_ni::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1440–1440

```
1440 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905644"></a>

## hlsl::DxilInst_Round_pi::DxilInst_Round_pi

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1447 · function

```
hlsl::DxilInst_Round_pi::DxilInst_Round_pi(llvm::Instruction * pInstr)
```

AST · строки 1447–1447

```
1447 Инициализирует — : Instr(pInstr)
1447 Пустое тело функции.
```

<a id="sym-1905645"></a>

## hlsl::DxilInst_Round_pi::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1448 · function

```
hlsl::DxilInst_Round_pi::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Round_pi. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1448–1450

```
1449 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Round_pi)
```

<a id="sym-1905646"></a>

## hlsl::DxilInst_Round_pi::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1452 · function

```
bool hlsl::DxilInst_Round_pi::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1452–1452

```
1452 Возвращает true
```

<a id="sym-1905647"></a>

## hlsl::DxilInst_Round_pi::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1453 · function

```
bool hlsl::DxilInst_Round_pi::isArgumentListValid() const
```

AST · строки 1453–1457

```
1454 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1455   Возвращает false
1456 Возвращает true
```

<a id="sym-1905648"></a>

## hlsl::DxilInst_Round_pi::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1459 · function

```
bool hlsl::DxilInst_Round_pi::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1459–1459

```
1459 Возвращает false
```

<a id="sym-1905649"></a>

## hlsl::DxilInst_Round_pi::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1465 · function

```
llvm::Value * hlsl::DxilInst_Round_pi::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1465–1465

```
1465 Возвращает Instr->getOperand(1)
```

<a id="sym-1905650"></a>

## hlsl::DxilInst_Round_pi::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1466 · function

```
void hlsl::DxilInst_Round_pi::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1466–1466

```
1466 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905651"></a>

## hlsl::DxilInst_Round_z::DxilInst_Round_z

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1473 · function

```
hlsl::DxilInst_Round_z::DxilInst_Round_z(llvm::Instruction * pInstr)
```

AST · строки 1473–1473

```
1473 Инициализирует — : Instr(pInstr)
1473 Пустое тело функции.
```

<a id="sym-1905652"></a>

## hlsl::DxilInst_Round_z::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1474 · function

```
hlsl::DxilInst_Round_z::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Round_z. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1474–1476

```
1475 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Round_z)
```

<a id="sym-1905653"></a>

## hlsl::DxilInst_Round_z::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1478 · function

```
bool hlsl::DxilInst_Round_z::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1478–1478

```
1478 Возвращает true
```

<a id="sym-1905654"></a>

## hlsl::DxilInst_Round_z::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1479 · function

```
bool hlsl::DxilInst_Round_z::isArgumentListValid() const
```

AST · строки 1479–1483

```
1480 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1481   Возвращает false
1482 Возвращает true
```

<a id="sym-1905655"></a>

## hlsl::DxilInst_Round_z::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1485 · function

```
bool hlsl::DxilInst_Round_z::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1485–1485

```
1485 Возвращает false
```

<a id="sym-1905656"></a>

## hlsl::DxilInst_Round_z::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1491 · function

```
llvm::Value * hlsl::DxilInst_Round_z::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1491–1491

```
1491 Возвращает Instr->getOperand(1)
```

<a id="sym-1905657"></a>

## hlsl::DxilInst_Round_z::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1492 · function

```
void hlsl::DxilInst_Round_z::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1492–1492

```
1492 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905658"></a>

## hlsl::DxilInst_Bfrev::DxilInst_Bfrev

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1499 · function

```
hlsl::DxilInst_Bfrev::DxilInst_Bfrev(llvm::Instruction * pInstr)
```

AST · строки 1499–1499

```
1499 Инициализирует — : Instr(pInstr)
1499 Пустое тело функции.
```

<a id="sym-1905659"></a>

## hlsl::DxilInst_Bfrev::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1500 · function

```
hlsl::DxilInst_Bfrev::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Bfrev. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1500–1502

```
1501 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Bfrev)
```

<a id="sym-1905660"></a>

## hlsl::DxilInst_Bfrev::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1504 · function

```
bool hlsl::DxilInst_Bfrev::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1504–1504

```
1504 Возвращает true
```

<a id="sym-1905661"></a>

## hlsl::DxilInst_Bfrev::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1505 · function

```
bool hlsl::DxilInst_Bfrev::isArgumentListValid() const
```

AST · строки 1505–1509

```
1506 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1507   Возвращает false
1508 Возвращает true
```

<a id="sym-1905662"></a>

## hlsl::DxilInst_Bfrev::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1511 · function

```
bool hlsl::DxilInst_Bfrev::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1511–1511

```
1511 Возвращает false
```

<a id="sym-1905663"></a>

## hlsl::DxilInst_Bfrev::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1517 · function

```
llvm::Value * hlsl::DxilInst_Bfrev::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1517–1517

```
1517 Возвращает Instr->getOperand(1)
```

<a id="sym-1905664"></a>

## hlsl::DxilInst_Bfrev::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1518 · function

```
void hlsl::DxilInst_Bfrev::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1518–1518

```
1518 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905665"></a>

## hlsl::DxilInst_Countbits::DxilInst_Countbits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1525 · function

```
hlsl::DxilInst_Countbits::DxilInst_Countbits(llvm::Instruction * pInstr)
```

AST · строки 1525–1525

```
1525 Инициализирует — : Instr(pInstr)
1525 Пустое тело функции.
```

<a id="sym-1905666"></a>

## hlsl::DxilInst_Countbits::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1526 · function

```
hlsl::DxilInst_Countbits::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Countbits. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1526–1528

```
1527 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Countbits)
```

<a id="sym-1905667"></a>

## hlsl::DxilInst_Countbits::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1530 · function

```
bool hlsl::DxilInst_Countbits::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1530–1530

```
1530 Возвращает true
```

<a id="sym-1905668"></a>

## hlsl::DxilInst_Countbits::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1531 · function

```
bool hlsl::DxilInst_Countbits::isArgumentListValid() const
```

AST · строки 1531–1535

```
1532 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1533   Возвращает false
1534 Возвращает true
```

<a id="sym-1905669"></a>

## hlsl::DxilInst_Countbits::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1537 · function

```
bool hlsl::DxilInst_Countbits::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1537–1537

```
1537 Возвращает false
```

<a id="sym-1905670"></a>

## hlsl::DxilInst_Countbits::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1543 · function

```
llvm::Value * hlsl::DxilInst_Countbits::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1543–1543

```
1543 Возвращает Instr->getOperand(1)
```

<a id="sym-1905671"></a>

## hlsl::DxilInst_Countbits::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1544 · function

```
void hlsl::DxilInst_Countbits::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1544–1544

```
1544 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905672"></a>

## hlsl::DxilInst_FirstbitLo::DxilInst_FirstbitLo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1552 · function

```
hlsl::DxilInst_FirstbitLo::DxilInst_FirstbitLo(llvm::Instruction * pInstr)
```

AST · строки 1552–1552

```
1552 Инициализирует — : Instr(pInstr)
1552 Пустое тело функции.
```

<a id="sym-1905673"></a>

## hlsl::DxilInst_FirstbitLo::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1553 · function

```
hlsl::DxilInst_FirstbitLo::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::FirstbitLo. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1553–1555

```
1554 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::FirstbitLo)
```

<a id="sym-1905674"></a>

## hlsl::DxilInst_FirstbitLo::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1557 · function

```
bool hlsl::DxilInst_FirstbitLo::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1557–1557

```
1557 Возвращает true
```

<a id="sym-1905675"></a>

## hlsl::DxilInst_FirstbitLo::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1558 · function

```
bool hlsl::DxilInst_FirstbitLo::isArgumentListValid() const
```

AST · строки 1558–1562

```
1559 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1560   Возвращает false
1561 Возвращает true
```

<a id="sym-1905676"></a>

## hlsl::DxilInst_FirstbitLo::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1564 · function

```
bool hlsl::DxilInst_FirstbitLo::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1564–1564

```
1564 Возвращает false
```

<a id="sym-1905677"></a>

## hlsl::DxilInst_FirstbitLo::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1570 · function

```
llvm::Value * hlsl::DxilInst_FirstbitLo::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1570–1570

```
1570 Возвращает Instr->getOperand(1)
```

<a id="sym-1905678"></a>

## hlsl::DxilInst_FirstbitLo::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1571 · function

```
void hlsl::DxilInst_FirstbitLo::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1571–1571

```
1571 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905679"></a>

## hlsl::DxilInst_FirstbitHi::DxilInst_FirstbitHi

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1579 · function

```
hlsl::DxilInst_FirstbitHi::DxilInst_FirstbitHi(llvm::Instruction * pInstr)
```

AST · строки 1579–1579

```
1579 Инициализирует — : Instr(pInstr)
1579 Пустое тело функции.
```

<a id="sym-1905680"></a>

## hlsl::DxilInst_FirstbitHi::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1580 · function

```
hlsl::DxilInst_FirstbitHi::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::FirstbitHi. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1580–1582

```
1581 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::FirstbitHi)
```

<a id="sym-1905681"></a>

## hlsl::DxilInst_FirstbitHi::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1584 · function

```
bool hlsl::DxilInst_FirstbitHi::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1584–1584

```
1584 Возвращает true
```

<a id="sym-1905682"></a>

## hlsl::DxilInst_FirstbitHi::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1585 · function

```
bool hlsl::DxilInst_FirstbitHi::isArgumentListValid() const
```

AST · строки 1585–1589

```
1586 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1587   Возвращает false
1588 Возвращает true
```

<a id="sym-1905683"></a>

## hlsl::DxilInst_FirstbitHi::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1591 · function

```
bool hlsl::DxilInst_FirstbitHi::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1591–1591

```
1591 Возвращает false
```

<a id="sym-1905684"></a>

## hlsl::DxilInst_FirstbitHi::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1597 · function

```
llvm::Value * hlsl::DxilInst_FirstbitHi::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1597–1597

```
1597 Возвращает Instr->getOperand(1)
```

<a id="sym-1905685"></a>

## hlsl::DxilInst_FirstbitHi::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1598 · function

```
void hlsl::DxilInst_FirstbitHi::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1598–1598

```
1598 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905686"></a>

## hlsl::DxilInst_FirstbitSHi::DxilInst_FirstbitSHi

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1606 · function

```
hlsl::DxilInst_FirstbitSHi::DxilInst_FirstbitSHi(llvm::Instruction * pInstr)
```

AST · строки 1606–1606

```
1606 Инициализирует — : Instr(pInstr)
1606 Пустое тело функции.
```

<a id="sym-1905687"></a>

## hlsl::DxilInst_FirstbitSHi::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1607 · function

```
hlsl::DxilInst_FirstbitSHi::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::FirstbitSHi. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1607–1609

```
1608 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::FirstbitSHi)
```

<a id="sym-1905688"></a>

## hlsl::DxilInst_FirstbitSHi::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1611 · function

```
bool hlsl::DxilInst_FirstbitSHi::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1611–1611

```
1611 Возвращает true
```

<a id="sym-1905689"></a>

## hlsl::DxilInst_FirstbitSHi::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1612 · function

```
bool hlsl::DxilInst_FirstbitSHi::isArgumentListValid() const
```

AST · строки 1612–1616

```
1613 Если (2 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1614   Возвращает false
1615 Возвращает true
```

<a id="sym-1905690"></a>

## hlsl::DxilInst_FirstbitSHi::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1618 · function

```
bool hlsl::DxilInst_FirstbitSHi::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1618–1618

```
1618 Возвращает false
```

<a id="sym-1905691"></a>

## hlsl::DxilInst_FirstbitSHi::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1624 · function

```
llvm::Value * hlsl::DxilInst_FirstbitSHi::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1624–1624

```
1624 Возвращает Instr->getOperand(1)
```

<a id="sym-1905692"></a>

## hlsl::DxilInst_FirstbitSHi::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1625 · function

```
void hlsl::DxilInst_FirstbitSHi::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1625–1625

```
1625 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905693"></a>

## hlsl::DxilInst_FMax::DxilInst_FMax

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1632 · function

```
hlsl::DxilInst_FMax::DxilInst_FMax(llvm::Instruction * pInstr)
```

AST · строки 1632–1632

```
1632 Инициализирует — : Instr(pInstr)
1632 Пустое тело функции.
```

<a id="sym-1905694"></a>

## hlsl::DxilInst_FMax::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1633 · function

```
hlsl::DxilInst_FMax::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::FMax. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1633–1635

```
1634 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::FMax)
```

<a id="sym-1905695"></a>

## hlsl::DxilInst_FMax::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1637 · function

```
bool hlsl::DxilInst_FMax::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1637–1637

```
1637 Возвращает true
```

<a id="sym-1905696"></a>

## hlsl::DxilInst_FMax::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1638 · function

```
bool hlsl::DxilInst_FMax::isArgumentListValid() const
```

AST · строки 1638–1642

```
1639 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1640   Возвращает false
1641 Возвращает true
```

<a id="sym-1905697"></a>

## hlsl::DxilInst_FMax::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1644 · function

```
bool hlsl::DxilInst_FMax::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1644–1644

```
1644 Возвращает false
```

<a id="sym-1905698"></a>

## hlsl::DxilInst_FMax::get_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1651 · function

```
llvm::Value * hlsl::DxilInst_FMax::get_a() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1651–1651

```
1651 Возвращает Instr->getOperand(1)
```

<a id="sym-1905699"></a>

## hlsl::DxilInst_FMax::set_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1652 · function

```
void hlsl::DxilInst_FMax::set_a(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1652–1652

```
1652 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905700"></a>

## hlsl::DxilInst_FMax::get_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1653 · function

```
llvm::Value * hlsl::DxilInst_FMax::get_b() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1653–1653

```
1653 Возвращает Instr->getOperand(2)
```

<a id="sym-1905701"></a>

## hlsl::DxilInst_FMax::set_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1654 · function

```
void hlsl::DxilInst_FMax::set_b(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 1654–1654

```
1654 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1905702"></a>

## hlsl::DxilInst_FMin::DxilInst_FMin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1661 · function

```
hlsl::DxilInst_FMin::DxilInst_FMin(llvm::Instruction * pInstr)
```

AST · строки 1661–1661

```
1661 Инициализирует — : Instr(pInstr)
1661 Пустое тело функции.
```

<a id="sym-1905703"></a>

## hlsl::DxilInst_FMin::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1662 · function

```
hlsl::DxilInst_FMin::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::FMin. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1662–1664

```
1663 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::FMin)
```

<a id="sym-1905704"></a>

## hlsl::DxilInst_FMin::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1666 · function

```
bool hlsl::DxilInst_FMin::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1666–1666

```
1666 Возвращает true
```

<a id="sym-1905705"></a>

## hlsl::DxilInst_FMin::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1667 · function

```
bool hlsl::DxilInst_FMin::isArgumentListValid() const
```

AST · строки 1667–1671

```
1668 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1669   Возвращает false
1670 Возвращает true
```

<a id="sym-1905706"></a>

## hlsl::DxilInst_FMin::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1673 · function

```
bool hlsl::DxilInst_FMin::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1673–1673

```
1673 Возвращает false
```

<a id="sym-1905707"></a>

## hlsl::DxilInst_FMin::get_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1680 · function

```
llvm::Value * hlsl::DxilInst_FMin::get_a() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1680–1680

```
1680 Возвращает Instr->getOperand(1)
```

<a id="sym-1905708"></a>

## hlsl::DxilInst_FMin::set_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1681 · function

```
void hlsl::DxilInst_FMin::set_a(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1681–1681

```
1681 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905709"></a>

## hlsl::DxilInst_FMin::get_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1682 · function

```
llvm::Value * hlsl::DxilInst_FMin::get_b() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1682–1682

```
1682 Возвращает Instr->getOperand(2)
```

<a id="sym-1905710"></a>

## hlsl::DxilInst_FMin::set_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1683 · function

```
void hlsl::DxilInst_FMin::set_b(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 1683–1683

```
1683 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1905711"></a>

## hlsl::DxilInst_IMax::DxilInst_IMax

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1690 · function

```
hlsl::DxilInst_IMax::DxilInst_IMax(llvm::Instruction * pInstr)
```

AST · строки 1690–1690

```
1690 Инициализирует — : Instr(pInstr)
1690 Пустое тело функции.
```

<a id="sym-1905712"></a>

## hlsl::DxilInst_IMax::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1691 · function

```
hlsl::DxilInst_IMax::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::IMax. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1691–1693

```
1692 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::IMax)
```

<a id="sym-1905713"></a>

## hlsl::DxilInst_IMax::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1695 · function

```
bool hlsl::DxilInst_IMax::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1695–1695

```
1695 Возвращает true
```

<a id="sym-1905714"></a>

## hlsl::DxilInst_IMax::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1696 · function

```
bool hlsl::DxilInst_IMax::isArgumentListValid() const
```

AST · строки 1696–1700

```
1697 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1698   Возвращает false
1699 Возвращает true
```

<a id="sym-1905715"></a>

## hlsl::DxilInst_IMax::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1702 · function

```
bool hlsl::DxilInst_IMax::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1702–1702

```
1702 Возвращает false
```

<a id="sym-1905716"></a>

## hlsl::DxilInst_IMax::get_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1709 · function

```
llvm::Value * hlsl::DxilInst_IMax::get_a() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1709–1709

```
1709 Возвращает Instr->getOperand(1)
```

<a id="sym-1905717"></a>

## hlsl::DxilInst_IMax::set_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1710 · function

```
void hlsl::DxilInst_IMax::set_a(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1710–1710

```
1710 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905718"></a>

## hlsl::DxilInst_IMax::get_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1711 · function

```
llvm::Value * hlsl::DxilInst_IMax::get_b() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1711–1711

```
1711 Возвращает Instr->getOperand(2)
```

<a id="sym-1905719"></a>

## hlsl::DxilInst_IMax::set_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1712 · function

```
void hlsl::DxilInst_IMax::set_b(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 1712–1712

```
1712 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1905720"></a>

## hlsl::DxilInst_IMin::DxilInst_IMin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1719 · function

```
hlsl::DxilInst_IMin::DxilInst_IMin(llvm::Instruction * pInstr)
```

AST · строки 1719–1719

```
1719 Инициализирует — : Instr(pInstr)
1719 Пустое тело функции.
```

<a id="sym-1905721"></a>

## hlsl::DxilInst_IMin::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1720 · function

```
hlsl::DxilInst_IMin::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::IMin. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1720–1722

```
1721 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::IMin)
```

<a id="sym-1905722"></a>

## hlsl::DxilInst_IMin::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1724 · function

```
bool hlsl::DxilInst_IMin::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1724–1724

```
1724 Возвращает true
```

<a id="sym-1905723"></a>

## hlsl::DxilInst_IMin::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1725 · function

```
bool hlsl::DxilInst_IMin::isArgumentListValid() const
```

AST · строки 1725–1729

```
1726 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1727   Возвращает false
1728 Возвращает true
```

<a id="sym-1905724"></a>

## hlsl::DxilInst_IMin::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1731 · function

```
bool hlsl::DxilInst_IMin::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1731–1731

```
1731 Возвращает false
```

<a id="sym-1905725"></a>

## hlsl::DxilInst_IMin::get_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1738 · function

```
llvm::Value * hlsl::DxilInst_IMin::get_a() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1738–1738

```
1738 Возвращает Instr->getOperand(1)
```

<a id="sym-1905726"></a>

## hlsl::DxilInst_IMin::set_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1739 · function

```
void hlsl::DxilInst_IMin::set_a(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1739–1739

```
1739 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905727"></a>

## hlsl::DxilInst_IMin::get_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1740 · function

```
llvm::Value * hlsl::DxilInst_IMin::get_b() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1740–1740

```
1740 Возвращает Instr->getOperand(2)
```

<a id="sym-1905728"></a>

## hlsl::DxilInst_IMin::set_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1741 · function

```
void hlsl::DxilInst_IMin::set_b(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 1741–1741

```
1741 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1905729"></a>

## hlsl::DxilInst_UMax::DxilInst_UMax

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1748 · function

```
hlsl::DxilInst_UMax::DxilInst_UMax(llvm::Instruction * pInstr)
```

AST · строки 1748–1748

```
1748 Инициализирует — : Instr(pInstr)
1748 Пустое тело функции.
```

<a id="sym-1905730"></a>

## hlsl::DxilInst_UMax::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1749 · function

```
hlsl::DxilInst_UMax::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::UMax. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1749–1751

```
1750 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::UMax)
```

<a id="sym-1905731"></a>

## hlsl::DxilInst_UMax::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1753 · function

```
bool hlsl::DxilInst_UMax::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1753–1753

```
1753 Возвращает true
```

<a id="sym-1905732"></a>

## hlsl::DxilInst_UMax::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1754 · function

```
bool hlsl::DxilInst_UMax::isArgumentListValid() const
```

AST · строки 1754–1758

```
1755 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1756   Возвращает false
1757 Возвращает true
```

<a id="sym-1905733"></a>

## hlsl::DxilInst_UMax::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1760 · function

```
bool hlsl::DxilInst_UMax::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1760–1760

```
1760 Возвращает false
```

<a id="sym-1905734"></a>

## hlsl::DxilInst_UMax::get_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1767 · function

```
llvm::Value * hlsl::DxilInst_UMax::get_a() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1767–1767

```
1767 Возвращает Instr->getOperand(1)
```

<a id="sym-1905735"></a>

## hlsl::DxilInst_UMax::set_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1768 · function

```
void hlsl::DxilInst_UMax::set_a(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1768–1768

```
1768 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905736"></a>

## hlsl::DxilInst_UMax::get_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1769 · function

```
llvm::Value * hlsl::DxilInst_UMax::get_b() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1769–1769

```
1769 Возвращает Instr->getOperand(2)
```

<a id="sym-1905737"></a>

## hlsl::DxilInst_UMax::set_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1770 · function

```
void hlsl::DxilInst_UMax::set_b(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 1770–1770

```
1770 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1905738"></a>

## hlsl::DxilInst_UMin::DxilInst_UMin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1777 · function

```
hlsl::DxilInst_UMin::DxilInst_UMin(llvm::Instruction * pInstr)
```

AST · строки 1777–1777

```
1777 Инициализирует — : Instr(pInstr)
1777 Пустое тело функции.
```

<a id="sym-1905739"></a>

## hlsl::DxilInst_UMin::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1778 · function

```
hlsl::DxilInst_UMin::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::UMin. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1778–1780

```
1779 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::UMin)
```

<a id="sym-1905740"></a>

## hlsl::DxilInst_UMin::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1782 · function

```
bool hlsl::DxilInst_UMin::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1782–1782

```
1782 Возвращает true
```

<a id="sym-1905741"></a>

## hlsl::DxilInst_UMin::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1783 · function

```
bool hlsl::DxilInst_UMin::isArgumentListValid() const
```

AST · строки 1783–1787

```
1784 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1785   Возвращает false
1786 Возвращает true
```

<a id="sym-1905742"></a>

## hlsl::DxilInst_UMin::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1789 · function

```
bool hlsl::DxilInst_UMin::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1789–1789

```
1789 Возвращает false
```

<a id="sym-1905743"></a>

## hlsl::DxilInst_UMin::get_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1796 · function

```
llvm::Value * hlsl::DxilInst_UMin::get_a() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1796–1796

```
1796 Возвращает Instr->getOperand(1)
```

<a id="sym-1905744"></a>

## hlsl::DxilInst_UMin::set_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1797 · function

```
void hlsl::DxilInst_UMin::set_a(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1797–1797

```
1797 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905745"></a>

## hlsl::DxilInst_UMin::get_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1798 · function

```
llvm::Value * hlsl::DxilInst_UMin::get_b() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1798–1798

```
1798 Возвращает Instr->getOperand(2)
```

<a id="sym-1905746"></a>

## hlsl::DxilInst_UMin::set_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1799 · function

```
void hlsl::DxilInst_UMin::set_b(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 1799–1799

```
1799 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1905747"></a>

## hlsl::DxilInst_IMul::DxilInst_IMul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1807 · function

```
hlsl::DxilInst_IMul::DxilInst_IMul(llvm::Instruction * pInstr)
```

AST · строки 1807–1807

```
1807 Инициализирует — : Instr(pInstr)
1807 Пустое тело функции.
```

<a id="sym-1905748"></a>

## hlsl::DxilInst_IMul::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1808 · function

```
hlsl::DxilInst_IMul::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::IMul. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1808–1810

```
1809 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::IMul)
```

<a id="sym-1905749"></a>

## hlsl::DxilInst_IMul::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1812 · function

```
bool hlsl::DxilInst_IMul::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1812–1812

```
1812 Возвращает true
```

<a id="sym-1905750"></a>

## hlsl::DxilInst_IMul::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1813 · function

```
bool hlsl::DxilInst_IMul::isArgumentListValid() const
```

AST · строки 1813–1817

```
1814 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1815   Возвращает false
1816 Возвращает true
```

<a id="sym-1905751"></a>

## hlsl::DxilInst_IMul::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1819 · function

```
bool hlsl::DxilInst_IMul::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1819–1819

```
1819 Возвращает false
```

<a id="sym-1905752"></a>

## hlsl::DxilInst_IMul::get_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1826 · function

```
llvm::Value * hlsl::DxilInst_IMul::get_a() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1826–1826

```
1826 Возвращает Instr->getOperand(1)
```

<a id="sym-1905753"></a>

## hlsl::DxilInst_IMul::set_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1827 · function

```
void hlsl::DxilInst_IMul::set_a(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1827–1827

```
1827 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905754"></a>

## hlsl::DxilInst_IMul::get_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1828 · function

```
llvm::Value * hlsl::DxilInst_IMul::get_b() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1828–1828

```
1828 Возвращает Instr->getOperand(2)
```

<a id="sym-1905755"></a>

## hlsl::DxilInst_IMul::set_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1829 · function

```
void hlsl::DxilInst_IMul::set_b(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 1829–1829

```
1829 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1905756"></a>

## hlsl::DxilInst_UMul::DxilInst_UMul

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1837 · function

```
hlsl::DxilInst_UMul::DxilInst_UMul(llvm::Instruction * pInstr)
```

AST · строки 1837–1837

```
1837 Инициализирует — : Instr(pInstr)
1837 Пустое тело функции.
```

<a id="sym-1905757"></a>

## hlsl::DxilInst_UMul::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1838 · function

```
hlsl::DxilInst_UMul::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::UMul. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1838–1840

```
1839 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::UMul)
```

<a id="sym-1905758"></a>

## hlsl::DxilInst_UMul::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1842 · function

```
bool hlsl::DxilInst_UMul::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1842–1842

```
1842 Возвращает true
```

<a id="sym-1905759"></a>

## hlsl::DxilInst_UMul::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1843 · function

```
bool hlsl::DxilInst_UMul::isArgumentListValid() const
```

AST · строки 1843–1847

```
1844 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1845   Возвращает false
1846 Возвращает true
```

<a id="sym-1905760"></a>

## hlsl::DxilInst_UMul::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1849 · function

```
bool hlsl::DxilInst_UMul::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1849–1849

```
1849 Возвращает false
```

<a id="sym-1905761"></a>

## hlsl::DxilInst_UMul::get_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1856 · function

```
llvm::Value * hlsl::DxilInst_UMul::get_a() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1856–1856

```
1856 Возвращает Instr->getOperand(1)
```

<a id="sym-1905762"></a>

## hlsl::DxilInst_UMul::set_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1857 · function

```
void hlsl::DxilInst_UMul::set_a(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1857–1857

```
1857 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905763"></a>

## hlsl::DxilInst_UMul::get_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1858 · function

```
llvm::Value * hlsl::DxilInst_UMul::get_b() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1858–1858

```
1858 Возвращает Instr->getOperand(2)
```

<a id="sym-1905764"></a>

## hlsl::DxilInst_UMul::set_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1859 · function

```
void hlsl::DxilInst_UMul::set_b(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 1859–1859

```
1859 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1905765"></a>

## hlsl::DxilInst_UDiv::DxilInst_UDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1867 · function

```
hlsl::DxilInst_UDiv::DxilInst_UDiv(llvm::Instruction * pInstr)
```

AST · строки 1867–1867

```
1867 Инициализирует — : Instr(pInstr)
1867 Пустое тело функции.
```

<a id="sym-1905766"></a>

## hlsl::DxilInst_UDiv::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1868 · function

```
hlsl::DxilInst_UDiv::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::UDiv. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1868–1870

```
1869 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::UDiv)
```

<a id="sym-1905767"></a>

## hlsl::DxilInst_UDiv::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1872 · function

```
bool hlsl::DxilInst_UDiv::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1872–1872

```
1872 Возвращает true
```

<a id="sym-1905768"></a>

## hlsl::DxilInst_UDiv::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1873 · function

```
bool hlsl::DxilInst_UDiv::isArgumentListValid() const
```

AST · строки 1873–1877

```
1874 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1875   Возвращает false
1876 Возвращает true
```

<a id="sym-1905769"></a>

## hlsl::DxilInst_UDiv::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1879 · function

```
bool hlsl::DxilInst_UDiv::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1879–1879

```
1879 Возвращает false
```

<a id="sym-1905770"></a>

## hlsl::DxilInst_UDiv::get_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1886 · function

```
llvm::Value * hlsl::DxilInst_UDiv::get_a() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1886–1886

```
1886 Возвращает Instr->getOperand(1)
```

<a id="sym-1905771"></a>

## hlsl::DxilInst_UDiv::set_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1887 · function

```
void hlsl::DxilInst_UDiv::set_a(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1887–1887

```
1887 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905772"></a>

## hlsl::DxilInst_UDiv::get_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1888 · function

```
llvm::Value * hlsl::DxilInst_UDiv::get_b() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1888–1888

```
1888 Возвращает Instr->getOperand(2)
```

<a id="sym-1905773"></a>

## hlsl::DxilInst_UDiv::set_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1889 · function

```
void hlsl::DxilInst_UDiv::set_b(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 1889–1889

```
1889 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1905774"></a>

## hlsl::DxilInst_UAddc::DxilInst_UAddc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1896 · function

```
hlsl::DxilInst_UAddc::DxilInst_UAddc(llvm::Instruction * pInstr)
```

AST · строки 1896–1896

```
1896 Инициализирует — : Instr(pInstr)
1896 Пустое тело функции.
```

<a id="sym-1905775"></a>

## hlsl::DxilInst_UAddc::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1897 · function

```
hlsl::DxilInst_UAddc::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::UAddc. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1897–1899

```
1898 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::UAddc)
```

<a id="sym-1905776"></a>

## hlsl::DxilInst_UAddc::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1901 · function

```
bool hlsl::DxilInst_UAddc::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1901–1901

```
1901 Возвращает true
```

<a id="sym-1905777"></a>

## hlsl::DxilInst_UAddc::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1902 · function

```
bool hlsl::DxilInst_UAddc::isArgumentListValid() const
```

AST · строки 1902–1906

```
1903 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1904   Возвращает false
1905 Возвращает true
```

<a id="sym-1905778"></a>

## hlsl::DxilInst_UAddc::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1908 · function

```
bool hlsl::DxilInst_UAddc::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1908–1908

```
1908 Возвращает false
```

<a id="sym-1905779"></a>

## hlsl::DxilInst_UAddc::get_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1915 · function

```
llvm::Value * hlsl::DxilInst_UAddc::get_a() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1915–1915

```
1915 Возвращает Instr->getOperand(1)
```

<a id="sym-1905780"></a>

## hlsl::DxilInst_UAddc::set_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1916 · function

```
void hlsl::DxilInst_UAddc::set_a(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1916–1916

```
1916 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905781"></a>

## hlsl::DxilInst_UAddc::get_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1917 · function

```
llvm::Value * hlsl::DxilInst_UAddc::get_b() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1917–1917

```
1917 Возвращает Instr->getOperand(2)
```

<a id="sym-1905782"></a>

## hlsl::DxilInst_UAddc::set_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1918 · function

```
void hlsl::DxilInst_UAddc::set_b(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 1918–1918

```
1918 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1905783"></a>

## hlsl::DxilInst_USubb::DxilInst_USubb

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1925 · function

```
hlsl::DxilInst_USubb::DxilInst_USubb(llvm::Instruction * pInstr)
```

AST · строки 1925–1925

```
1925 Инициализирует — : Instr(pInstr)
1925 Пустое тело функции.
```

<a id="sym-1905784"></a>

## hlsl::DxilInst_USubb::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1926 · function

```
hlsl::DxilInst_USubb::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::USubb. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1926–1928

```
1927 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::USubb)
```

<a id="sym-1905785"></a>

## hlsl::DxilInst_USubb::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1930 · function

```
bool hlsl::DxilInst_USubb::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1930–1930

```
1930 Возвращает true
```

<a id="sym-1905786"></a>

## hlsl::DxilInst_USubb::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1931 · function

```
bool hlsl::DxilInst_USubb::isArgumentListValid() const
```

AST · строки 1931–1935

```
1932 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1933   Возвращает false
1934 Возвращает true
```

<a id="sym-1905787"></a>

## hlsl::DxilInst_USubb::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1937 · function

```
bool hlsl::DxilInst_USubb::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1937–1937

```
1937 Возвращает false
```

<a id="sym-1905788"></a>

## hlsl::DxilInst_USubb::get_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1944 · function

```
llvm::Value * hlsl::DxilInst_USubb::get_a() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1944–1944

```
1944 Возвращает Instr->getOperand(1)
```

<a id="sym-1905789"></a>

## hlsl::DxilInst_USubb::set_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1945 · function

```
void hlsl::DxilInst_USubb::set_a(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1945–1945

```
1945 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905790"></a>

## hlsl::DxilInst_USubb::get_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1946 · function

```
llvm::Value * hlsl::DxilInst_USubb::get_b() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1946–1946

```
1946 Возвращает Instr->getOperand(2)
```

<a id="sym-1905791"></a>

## hlsl::DxilInst_USubb::set_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1947 · function

```
void hlsl::DxilInst_USubb::set_b(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 1947–1947

```
1947 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1905792"></a>

## hlsl::DxilInst_FMad::DxilInst_FMad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1954 · function

```
hlsl::DxilInst_FMad::DxilInst_FMad(llvm::Instruction * pInstr)
```

AST · строки 1954–1954

```
1954 Инициализирует — : Instr(pInstr)
1954 Пустое тело функции.
```

<a id="sym-1905793"></a>

## hlsl::DxilInst_FMad::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1955 · function

```
hlsl::DxilInst_FMad::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::FMad. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1955–1957

```
1956 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::FMad)
```

<a id="sym-1905794"></a>

## hlsl::DxilInst_FMad::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1959 · function

```
bool hlsl::DxilInst_FMad::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1959–1959

```
1959 Возвращает true
```

<a id="sym-1905795"></a>

## hlsl::DxilInst_FMad::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1960 · function

```
bool hlsl::DxilInst_FMad::isArgumentListValid() const
```

AST · строки 1960–1964

```
1961 Если (4 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1962   Возвращает false
1963 Возвращает true
```

<a id="sym-1905796"></a>

## hlsl::DxilInst_FMad::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1966 · function

```
bool hlsl::DxilInst_FMad::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1966–1966

```
1966 Возвращает false
```

<a id="sym-1905797"></a>

## hlsl::DxilInst_FMad::get_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1974 · function

```
llvm::Value * hlsl::DxilInst_FMad::get_a() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1974–1974

```
1974 Возвращает Instr->getOperand(1)
```

<a id="sym-1905798"></a>

## hlsl::DxilInst_FMad::set_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1975 · function

```
void hlsl::DxilInst_FMad::set_a(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 1975–1975

```
1975 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905799"></a>

## hlsl::DxilInst_FMad::get_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1976 · function

```
llvm::Value * hlsl::DxilInst_FMad::get_b() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1976–1976

```
1976 Возвращает Instr->getOperand(2)
```

<a id="sym-1905800"></a>

## hlsl::DxilInst_FMad::set_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1977 · function

```
void hlsl::DxilInst_FMad::set_b(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 1977–1977

```
1977 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1905801"></a>

## hlsl::DxilInst_FMad::get_c

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1978 · function

```
llvm::Value * hlsl::DxilInst_FMad::get_c() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1978–1978

```
1978 Возвращает Instr->getOperand(3)
```

<a id="sym-1905802"></a>

## hlsl::DxilInst_FMad::set_c

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1979 · function

```
void hlsl::DxilInst_FMad::set_c(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 1979–1979

```
1979 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1905803"></a>

## hlsl::DxilInst_Fma::DxilInst_Fma

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1986 · function

```
hlsl::DxilInst_Fma::DxilInst_Fma(llvm::Instruction * pInstr)
```

AST · строки 1986–1986

```
1986 Инициализирует — : Instr(pInstr)
1986 Пустое тело функции.
```

<a id="sym-1905804"></a>

## hlsl::DxilInst_Fma::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1987 · function

```
hlsl::DxilInst_Fma::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Fma. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1987–1989

```
1988 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Fma)
```

<a id="sym-1905805"></a>

## hlsl::DxilInst_Fma::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1991 · function

```
bool hlsl::DxilInst_Fma::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1991–1991

```
1991 Возвращает true
```

<a id="sym-1905806"></a>

## hlsl::DxilInst_Fma::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1992 · function

```
bool hlsl::DxilInst_Fma::isArgumentListValid() const
```

AST · строки 1992–1996

```
1993 Если (4 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
1994   Возвращает false
1995 Возвращает true
```

<a id="sym-1905807"></a>

## hlsl::DxilInst_Fma::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 1998 · function

```
bool hlsl::DxilInst_Fma::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1998–1998

```
1998 Возвращает false
```

<a id="sym-1905808"></a>

## hlsl::DxilInst_Fma::get_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2006 · function

```
llvm::Value * hlsl::DxilInst_Fma::get_a() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2006–2006

```
2006 Возвращает Instr->getOperand(1)
```

<a id="sym-1905809"></a>

## hlsl::DxilInst_Fma::set_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2007 · function

```
void hlsl::DxilInst_Fma::set_a(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 2007–2007

```
2007 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905810"></a>

## hlsl::DxilInst_Fma::get_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2008 · function

```
llvm::Value * hlsl::DxilInst_Fma::get_b() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2008–2008

```
2008 Возвращает Instr->getOperand(2)
```

<a id="sym-1905811"></a>

## hlsl::DxilInst_Fma::set_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2009 · function

```
void hlsl::DxilInst_Fma::set_b(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 2009–2009

```
2009 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1905812"></a>

## hlsl::DxilInst_Fma::get_c

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2010 · function

```
llvm::Value * hlsl::DxilInst_Fma::get_c() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2010–2010

```
2010 Возвращает Instr->getOperand(3)
```

<a id="sym-1905813"></a>

## hlsl::DxilInst_Fma::set_c

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2011 · function

```
void hlsl::DxilInst_Fma::set_c(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 2011–2011

```
2011 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1905814"></a>

## hlsl::DxilInst_IMad::DxilInst_IMad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2018 · function

```
hlsl::DxilInst_IMad::DxilInst_IMad(llvm::Instruction * pInstr)
```

AST · строки 2018–2018

```
2018 Инициализирует — : Instr(pInstr)
2018 Пустое тело функции.
```

<a id="sym-1905815"></a>

## hlsl::DxilInst_IMad::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2019 · function

```
hlsl::DxilInst_IMad::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::IMad. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2019–2021

```
2020 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::IMad)
```

<a id="sym-1905816"></a>

## hlsl::DxilInst_IMad::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2023 · function

```
bool hlsl::DxilInst_IMad::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2023–2023

```
2023 Возвращает true
```

<a id="sym-1905817"></a>

## hlsl::DxilInst_IMad::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2024 · function

```
bool hlsl::DxilInst_IMad::isArgumentListValid() const
```

AST · строки 2024–2028

```
2025 Если (4 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
2026   Возвращает false
2027 Возвращает true
```

<a id="sym-1905818"></a>

## hlsl::DxilInst_IMad::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2030 · function

```
bool hlsl::DxilInst_IMad::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2030–2030

```
2030 Возвращает false
```

<a id="sym-1905819"></a>

## hlsl::DxilInst_IMad::get_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2038 · function

```
llvm::Value * hlsl::DxilInst_IMad::get_a() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2038–2038

```
2038 Возвращает Instr->getOperand(1)
```

<a id="sym-1905820"></a>

## hlsl::DxilInst_IMad::set_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2039 · function

```
void hlsl::DxilInst_IMad::set_a(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 2039–2039

```
2039 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905821"></a>

## hlsl::DxilInst_IMad::get_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2040 · function

```
llvm::Value * hlsl::DxilInst_IMad::get_b() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2040–2040

```
2040 Возвращает Instr->getOperand(2)
```

<a id="sym-1905822"></a>

## hlsl::DxilInst_IMad::set_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2041 · function

```
void hlsl::DxilInst_IMad::set_b(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 2041–2041

```
2041 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1905823"></a>

## hlsl::DxilInst_IMad::get_c

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2042 · function

```
llvm::Value * hlsl::DxilInst_IMad::get_c() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2042–2042

```
2042 Возвращает Instr->getOperand(3)
```

<a id="sym-1905824"></a>

## hlsl::DxilInst_IMad::set_c

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2043 · function

```
void hlsl::DxilInst_IMad::set_c(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 2043–2043

```
2043 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1905825"></a>

## hlsl::DxilInst_UMad::DxilInst_UMad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2050 · function

```
hlsl::DxilInst_UMad::DxilInst_UMad(llvm::Instruction * pInstr)
```

AST · строки 2050–2050

```
2050 Инициализирует — : Instr(pInstr)
2050 Пустое тело функции.
```

<a id="sym-1905826"></a>

## hlsl::DxilInst_UMad::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2051 · function

```
hlsl::DxilInst_UMad::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::UMad. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2051–2053

```
2052 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::UMad)
```

<a id="sym-1905827"></a>

## hlsl::DxilInst_UMad::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2055 · function

```
bool hlsl::DxilInst_UMad::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2055–2055

```
2055 Возвращает true
```

<a id="sym-1905828"></a>

## hlsl::DxilInst_UMad::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2056 · function

```
bool hlsl::DxilInst_UMad::isArgumentListValid() const
```

AST · строки 2056–2060

```
2057 Если (4 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
2058   Возвращает false
2059 Возвращает true
```

<a id="sym-1905829"></a>

## hlsl::DxilInst_UMad::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2062 · function

```
bool hlsl::DxilInst_UMad::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2062–2062

```
2062 Возвращает false
```

<a id="sym-1905830"></a>

## hlsl::DxilInst_UMad::get_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2070 · function

```
llvm::Value * hlsl::DxilInst_UMad::get_a() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2070–2070

```
2070 Возвращает Instr->getOperand(1)
```

<a id="sym-1905831"></a>

## hlsl::DxilInst_UMad::set_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2071 · function

```
void hlsl::DxilInst_UMad::set_a(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 2071–2071

```
2071 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905832"></a>

## hlsl::DxilInst_UMad::get_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2072 · function

```
llvm::Value * hlsl::DxilInst_UMad::get_b() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2072–2072

```
2072 Возвращает Instr->getOperand(2)
```

<a id="sym-1905833"></a>

## hlsl::DxilInst_UMad::set_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2073 · function

```
void hlsl::DxilInst_UMad::set_b(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 2073–2073

```
2073 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1905834"></a>

## hlsl::DxilInst_UMad::get_c

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2074 · function

```
llvm::Value * hlsl::DxilInst_UMad::get_c() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2074–2074

```
2074 Возвращает Instr->getOperand(3)
```

<a id="sym-1905835"></a>

## hlsl::DxilInst_UMad::set_c

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2075 · function

```
void hlsl::DxilInst_UMad::set_c(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 2075–2075

```
2075 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1905836"></a>

## hlsl::DxilInst_Msad::DxilInst_Msad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2082 · function

```
hlsl::DxilInst_Msad::DxilInst_Msad(llvm::Instruction * pInstr)
```

AST · строки 2082–2082

```
2082 Инициализирует — : Instr(pInstr)
2082 Пустое тело функции.
```

<a id="sym-1905837"></a>

## hlsl::DxilInst_Msad::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2083 · function

```
hlsl::DxilInst_Msad::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Msad. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2083–2085

```
2084 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Msad)
```

<a id="sym-1905838"></a>

## hlsl::DxilInst_Msad::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2087 · function

```
bool hlsl::DxilInst_Msad::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2087–2087

```
2087 Возвращает true
```

<a id="sym-1905839"></a>

## hlsl::DxilInst_Msad::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2088 · function

```
bool hlsl::DxilInst_Msad::isArgumentListValid() const
```

AST · строки 2088–2092

```
2089 Если (4 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
2090   Возвращает false
2091 Возвращает true
```

<a id="sym-1905840"></a>

## hlsl::DxilInst_Msad::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2094 · function

```
bool hlsl::DxilInst_Msad::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2094–2094

```
2094 Возвращает false
```

<a id="sym-1905841"></a>

## hlsl::DxilInst_Msad::get_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2102 · function

```
llvm::Value * hlsl::DxilInst_Msad::get_a() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2102–2102

```
2102 Возвращает Instr->getOperand(1)
```

<a id="sym-1905842"></a>

## hlsl::DxilInst_Msad::set_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2103 · function

```
void hlsl::DxilInst_Msad::set_a(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 2103–2103

```
2103 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905843"></a>

## hlsl::DxilInst_Msad::get_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2104 · function

```
llvm::Value * hlsl::DxilInst_Msad::get_b() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2104–2104

```
2104 Возвращает Instr->getOperand(2)
```

<a id="sym-1905844"></a>

## hlsl::DxilInst_Msad::set_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2105 · function

```
void hlsl::DxilInst_Msad::set_b(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 2105–2105

```
2105 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1905845"></a>

## hlsl::DxilInst_Msad::get_c

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2106 · function

```
llvm::Value * hlsl::DxilInst_Msad::get_c() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2106–2106

```
2106 Возвращает Instr->getOperand(3)
```

<a id="sym-1905846"></a>

## hlsl::DxilInst_Msad::set_c

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2107 · function

```
void hlsl::DxilInst_Msad::set_c(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 2107–2107

```
2107 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1905847"></a>

## hlsl::DxilInst_Ibfe::DxilInst_Ibfe

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2114 · function

```
hlsl::DxilInst_Ibfe::DxilInst_Ibfe(llvm::Instruction * pInstr)
```

AST · строки 2114–2114

```
2114 Инициализирует — : Instr(pInstr)
2114 Пустое тело функции.
```

<a id="sym-1905848"></a>

## hlsl::DxilInst_Ibfe::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2115 · function

```
hlsl::DxilInst_Ibfe::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Ibfe. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2115–2117

```
2116 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Ibfe)
```

<a id="sym-1905849"></a>

## hlsl::DxilInst_Ibfe::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2119 · function

```
bool hlsl::DxilInst_Ibfe::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2119–2119

```
2119 Возвращает true
```

<a id="sym-1905850"></a>

## hlsl::DxilInst_Ibfe::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2120 · function

```
bool hlsl::DxilInst_Ibfe::isArgumentListValid() const
```

AST · строки 2120–2124

```
2121 Если (4 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
2122   Возвращает false
2123 Возвращает true
```

<a id="sym-1905851"></a>

## hlsl::DxilInst_Ibfe::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2126 · function

```
bool hlsl::DxilInst_Ibfe::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2126–2126

```
2126 Возвращает false
```

<a id="sym-1905852"></a>

## hlsl::DxilInst_Ibfe::get_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2134 · function

```
llvm::Value * hlsl::DxilInst_Ibfe::get_a() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2134–2134

```
2134 Возвращает Instr->getOperand(1)
```

<a id="sym-1905853"></a>

## hlsl::DxilInst_Ibfe::set_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2135 · function

```
void hlsl::DxilInst_Ibfe::set_a(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 2135–2135

```
2135 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905854"></a>

## hlsl::DxilInst_Ibfe::get_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2136 · function

```
llvm::Value * hlsl::DxilInst_Ibfe::get_b() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2136–2136

```
2136 Возвращает Instr->getOperand(2)
```

<a id="sym-1905855"></a>

## hlsl::DxilInst_Ibfe::set_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2137 · function

```
void hlsl::DxilInst_Ibfe::set_b(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 2137–2137

```
2137 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1905856"></a>

## hlsl::DxilInst_Ibfe::get_c

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2138 · function

```
llvm::Value * hlsl::DxilInst_Ibfe::get_c() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2138–2138

```
2138 Возвращает Instr->getOperand(3)
```

<a id="sym-1905857"></a>

## hlsl::DxilInst_Ibfe::set_c

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2139 · function

```
void hlsl::DxilInst_Ibfe::set_c(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 2139–2139

```
2139 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1905858"></a>

## hlsl::DxilInst_Ubfe::DxilInst_Ubfe

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2146 · function

```
hlsl::DxilInst_Ubfe::DxilInst_Ubfe(llvm::Instruction * pInstr)
```

AST · строки 2146–2146

```
2146 Инициализирует — : Instr(pInstr)
2146 Пустое тело функции.
```

<a id="sym-1905859"></a>

## hlsl::DxilInst_Ubfe::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2147 · function

```
hlsl::DxilInst_Ubfe::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Ubfe. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2147–2149

```
2148 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Ubfe)
```

<a id="sym-1905860"></a>

## hlsl::DxilInst_Ubfe::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2151 · function

```
bool hlsl::DxilInst_Ubfe::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2151–2151

```
2151 Возвращает true
```

<a id="sym-1905861"></a>

## hlsl::DxilInst_Ubfe::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2152 · function

```
bool hlsl::DxilInst_Ubfe::isArgumentListValid() const
```

AST · строки 2152–2156

```
2153 Если (4 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
2154   Возвращает false
2155 Возвращает true
```

<a id="sym-1905862"></a>

## hlsl::DxilInst_Ubfe::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2158 · function

```
bool hlsl::DxilInst_Ubfe::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2158–2158

```
2158 Возвращает false
```

<a id="sym-1905863"></a>

## hlsl::DxilInst_Ubfe::get_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2166 · function

```
llvm::Value * hlsl::DxilInst_Ubfe::get_a() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2166–2166

```
2166 Возвращает Instr->getOperand(1)
```

<a id="sym-1905864"></a>

## hlsl::DxilInst_Ubfe::set_a

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2167 · function

```
void hlsl::DxilInst_Ubfe::set_a(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 2167–2167

```
2167 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905865"></a>

## hlsl::DxilInst_Ubfe::get_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2168 · function

```
llvm::Value * hlsl::DxilInst_Ubfe::get_b() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2168–2168

```
2168 Возвращает Instr->getOperand(2)
```

<a id="sym-1905866"></a>

## hlsl::DxilInst_Ubfe::set_b

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2169 · function

```
void hlsl::DxilInst_Ubfe::set_b(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 2169–2169

```
2169 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1905867"></a>

## hlsl::DxilInst_Ubfe::get_c

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2170 · function

```
llvm::Value * hlsl::DxilInst_Ubfe::get_c() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2170–2170

```
2170 Возвращает Instr->getOperand(3)
```

<a id="sym-1905868"></a>

## hlsl::DxilInst_Ubfe::set_c

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2171 · function

```
void hlsl::DxilInst_Ubfe::set_c(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 2171–2171

```
2171 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1905869"></a>

## hlsl::DxilInst_Bfi::DxilInst_Bfi

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2179 · function

```
hlsl::DxilInst_Bfi::DxilInst_Bfi(llvm::Instruction * pInstr)
```

AST · строки 2179–2179

```
2179 Инициализирует — : Instr(pInstr)
2179 Пустое тело функции.
```

<a id="sym-1905870"></a>

## hlsl::DxilInst_Bfi::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2180 · function

```
hlsl::DxilInst_Bfi::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Bfi. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2180–2182

```
2181 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Bfi)
```

<a id="sym-1905871"></a>

## hlsl::DxilInst_Bfi::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2184 · function

```
bool hlsl::DxilInst_Bfi::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2184–2184

```
2184 Возвращает true
```

<a id="sym-1905872"></a>

## hlsl::DxilInst_Bfi::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2185 · function

```
bool hlsl::DxilInst_Bfi::isArgumentListValid() const
```

AST · строки 2185–2189

```
2186 Если (5 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
2187   Возвращает false
2188 Возвращает true
```

<a id="sym-1905873"></a>

## hlsl::DxilInst_Bfi::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2191 · function

```
bool hlsl::DxilInst_Bfi::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2191–2191

```
2191 Возвращает false
```

<a id="sym-1905874"></a>

## hlsl::DxilInst_Bfi::get_width

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2200 · function

```
llvm::Value * hlsl::DxilInst_Bfi::get_width() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2200–2200

```
2200 Возвращает Instr->getOperand(1)
```

<a id="sym-1905875"></a>

## hlsl::DxilInst_Bfi::set_width

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2201 · function

```
void hlsl::DxilInst_Bfi::set_width(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 2201–2201

```
2201 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905876"></a>

## hlsl::DxilInst_Bfi::get_offset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2202 · function

```
llvm::Value * hlsl::DxilInst_Bfi::get_offset() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2202–2202

```
2202 Возвращает Instr->getOperand(2)
```

<a id="sym-1905877"></a>

## hlsl::DxilInst_Bfi::set_offset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2203 · function

```
void hlsl::DxilInst_Bfi::set_offset(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 2203–2203

```
2203 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1905878"></a>

## hlsl::DxilInst_Bfi::get_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2204 · function

```
llvm::Value * hlsl::DxilInst_Bfi::get_value() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2204–2204

```
2204 Возвращает Instr->getOperand(3)
```

<a id="sym-1905879"></a>

## hlsl::DxilInst_Bfi::set_value

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2205 · function

```
void hlsl::DxilInst_Bfi::set_value(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 2205–2205

```
2205 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1905880"></a>

## hlsl::DxilInst_Bfi::get_replacedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2206 · function

```
llvm::Value * hlsl::DxilInst_Bfi::get_replacedValue() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2206–2206

```
2206 Возвращает Instr->getOperand(4)
```

<a id="sym-1905881"></a>

## hlsl::DxilInst_Bfi::set_replacedValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2207 · function

```
void hlsl::DxilInst_Bfi::set_replacedValue(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 2207–2207

```
2207 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1905882"></a>

## hlsl::DxilInst_Dot2::DxilInst_Dot2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2214 · function

```
hlsl::DxilInst_Dot2::DxilInst_Dot2(llvm::Instruction * pInstr)
```

AST · строки 2214–2214

```
2214 Инициализирует — : Instr(pInstr)
2214 Пустое тело функции.
```

<a id="sym-1905883"></a>

## hlsl::DxilInst_Dot2::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2215 · function

```
hlsl::DxilInst_Dot2::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Dot2. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2215–2217

```
2216 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Dot2)
```

<a id="sym-1905884"></a>

## hlsl::DxilInst_Dot2::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2219 · function

```
bool hlsl::DxilInst_Dot2::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2219–2219

```
2219 Возвращает true
```

<a id="sym-1905885"></a>

## hlsl::DxilInst_Dot2::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2220 · function

```
bool hlsl::DxilInst_Dot2::isArgumentListValid() const
```

AST · строки 2220–2224

```
2221 Если (5 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
2222   Возвращает false
2223 Возвращает true
```

<a id="sym-1905886"></a>

## hlsl::DxilInst_Dot2::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2226 · function

```
bool hlsl::DxilInst_Dot2::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2226–2226

```
2226 Возвращает false
```

<a id="sym-1905887"></a>

## hlsl::DxilInst_Dot2::get_ax

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2235 · function

```
llvm::Value * hlsl::DxilInst_Dot2::get_ax() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2235–2235

```
2235 Возвращает Instr->getOperand(1)
```

<a id="sym-1905888"></a>

## hlsl::DxilInst_Dot2::set_ax

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2236 · function

```
void hlsl::DxilInst_Dot2::set_ax(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 2236–2236

```
2236 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905889"></a>

## hlsl::DxilInst_Dot2::get_ay

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2237 · function

```
llvm::Value * hlsl::DxilInst_Dot2::get_ay() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2237–2237

```
2237 Возвращает Instr->getOperand(2)
```

<a id="sym-1905890"></a>

## hlsl::DxilInst_Dot2::set_ay

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2238 · function

```
void hlsl::DxilInst_Dot2::set_ay(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 2238–2238

```
2238 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1905891"></a>

## hlsl::DxilInst_Dot2::get_bx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2239 · function

```
llvm::Value * hlsl::DxilInst_Dot2::get_bx() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2239–2239

```
2239 Возвращает Instr->getOperand(3)
```

<a id="sym-1905892"></a>

## hlsl::DxilInst_Dot2::set_bx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2240 · function

```
void hlsl::DxilInst_Dot2::set_bx(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 2240–2240

```
2240 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1905893"></a>

## hlsl::DxilInst_Dot2::get_by

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2241 · function

```
llvm::Value * hlsl::DxilInst_Dot2::get_by() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2241–2241

```
2241 Возвращает Instr->getOperand(4)
```

<a id="sym-1905894"></a>

## hlsl::DxilInst_Dot2::set_by

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2242 · function

```
void hlsl::DxilInst_Dot2::set_by(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 2242–2242

```
2242 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1905895"></a>

## hlsl::DxilInst_Dot3::DxilInst_Dot3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2249 · function

```
hlsl::DxilInst_Dot3::DxilInst_Dot3(llvm::Instruction * pInstr)
```

AST · строки 2249–2249

```
2249 Инициализирует — : Instr(pInstr)
2249 Пустое тело функции.
```

<a id="sym-1905896"></a>

## hlsl::DxilInst_Dot3::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2250 · function

```
hlsl::DxilInst_Dot3::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Dot3. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2250–2252

```
2251 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Dot3)
```

<a id="sym-1905897"></a>

## hlsl::DxilInst_Dot3::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2254 · function

```
bool hlsl::DxilInst_Dot3::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2254–2254

```
2254 Возвращает true
```

<a id="sym-1905898"></a>

## hlsl::DxilInst_Dot3::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2255 · function

```
bool hlsl::DxilInst_Dot3::isArgumentListValid() const
```

AST · строки 2255–2259

```
2256 Если (7 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
2257   Возвращает false
2258 Возвращает true
```

<a id="sym-1905899"></a>

## hlsl::DxilInst_Dot3::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2261 · function

```
bool hlsl::DxilInst_Dot3::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2261–2261

```
2261 Возвращает false
```

<a id="sym-1905900"></a>

## hlsl::DxilInst_Dot3::get_ax

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2272 · function

```
llvm::Value * hlsl::DxilInst_Dot3::get_ax() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2272–2272

```
2272 Возвращает Instr->getOperand(1)
```

<a id="sym-1905901"></a>

## hlsl::DxilInst_Dot3::set_ax

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2273 · function

```
void hlsl::DxilInst_Dot3::set_ax(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 2273–2273

```
2273 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905902"></a>

## hlsl::DxilInst_Dot3::get_ay

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2274 · function

```
llvm::Value * hlsl::DxilInst_Dot3::get_ay() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2274–2274

```
2274 Возвращает Instr->getOperand(2)
```

<a id="sym-1905903"></a>

## hlsl::DxilInst_Dot3::set_ay

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2275 · function

```
void hlsl::DxilInst_Dot3::set_ay(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 2275–2275

```
2275 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1905904"></a>

## hlsl::DxilInst_Dot3::get_az

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2276 · function

```
llvm::Value * hlsl::DxilInst_Dot3::get_az() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2276–2276

```
2276 Возвращает Instr->getOperand(3)
```

<a id="sym-1905905"></a>

## hlsl::DxilInst_Dot3::set_az

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2277 · function

```
void hlsl::DxilInst_Dot3::set_az(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 2277–2277

```
2277 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1905906"></a>

## hlsl::DxilInst_Dot3::get_bx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2278 · function

```
llvm::Value * hlsl::DxilInst_Dot3::get_bx() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2278–2278

```
2278 Возвращает Instr->getOperand(4)
```

<a id="sym-1905907"></a>

## hlsl::DxilInst_Dot3::set_bx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2279 · function

```
void hlsl::DxilInst_Dot3::set_bx(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 2279–2279

```
2279 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1905908"></a>

## hlsl::DxilInst_Dot3::get_by

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2280 · function

```
llvm::Value * hlsl::DxilInst_Dot3::get_by() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2280–2280

```
2280 Возвращает Instr->getOperand(5)
```

<a id="sym-1905909"></a>

## hlsl::DxilInst_Dot3::set_by

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2281 · function

```
void hlsl::DxilInst_Dot3::set_by(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 2281–2281

```
2281 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1905910"></a>

## hlsl::DxilInst_Dot3::get_bz

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2282 · function

```
llvm::Value * hlsl::DxilInst_Dot3::get_bz() const
```

Возвращает результат Instr->getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2282–2282

```
2282 Возвращает Instr->getOperand(6)
```

<a id="sym-1905911"></a>

## hlsl::DxilInst_Dot3::set_bz

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2283 · function

```
void hlsl::DxilInst_Dot3::set_bz(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 6, val. Сам вызов записан как отдельная инструкция.

AST · строки 2283–2283

```
2283 Вызывает Instr->setOperand(6, val)
```

<a id="sym-1905912"></a>

## hlsl::DxilInst_Dot4::DxilInst_Dot4

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2290 · function

```
hlsl::DxilInst_Dot4::DxilInst_Dot4(llvm::Instruction * pInstr)
```

AST · строки 2290–2290

```
2290 Инициализирует — : Instr(pInstr)
2290 Пустое тело функции.
```

<a id="sym-1905913"></a>

## hlsl::DxilInst_Dot4::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2291 · function

```
hlsl::DxilInst_Dot4::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Dot4. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2291–2293

```
2292 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Dot4)
```

<a id="sym-1905914"></a>

## hlsl::DxilInst_Dot4::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2295 · function

```
bool hlsl::DxilInst_Dot4::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2295–2295

```
2295 Возвращает true
```

<a id="sym-1905915"></a>

## hlsl::DxilInst_Dot4::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2296 · function

```
bool hlsl::DxilInst_Dot4::isArgumentListValid() const
```

AST · строки 2296–2300

```
2297 Если (9 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
2298   Возвращает false
2299 Возвращает true
```

<a id="sym-1905916"></a>

## hlsl::DxilInst_Dot4::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2302 · function

```
bool hlsl::DxilInst_Dot4::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2302–2302

```
2302 Возвращает false
```

<a id="sym-1905917"></a>

## hlsl::DxilInst_Dot4::get_ax

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2315 · function

```
llvm::Value * hlsl::DxilInst_Dot4::get_ax() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2315–2315

```
2315 Возвращает Instr->getOperand(1)
```

<a id="sym-1905918"></a>

## hlsl::DxilInst_Dot4::set_ax

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2316 · function

```
void hlsl::DxilInst_Dot4::set_ax(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 2316–2316

```
2316 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905919"></a>

## hlsl::DxilInst_Dot4::get_ay

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2317 · function

```
llvm::Value * hlsl::DxilInst_Dot4::get_ay() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2317–2317

```
2317 Возвращает Instr->getOperand(2)
```

<a id="sym-1905920"></a>

## hlsl::DxilInst_Dot4::set_ay

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2318 · function

```
void hlsl::DxilInst_Dot4::set_ay(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 2318–2318

```
2318 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1905921"></a>

## hlsl::DxilInst_Dot4::get_az

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2319 · function

```
llvm::Value * hlsl::DxilInst_Dot4::get_az() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2319–2319

```
2319 Возвращает Instr->getOperand(3)
```

<a id="sym-1905922"></a>

## hlsl::DxilInst_Dot4::set_az

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2320 · function

```
void hlsl::DxilInst_Dot4::set_az(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 2320–2320

```
2320 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1905923"></a>

## hlsl::DxilInst_Dot4::get_aw

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2321 · function

```
llvm::Value * hlsl::DxilInst_Dot4::get_aw() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2321–2321

```
2321 Возвращает Instr->getOperand(4)
```

<a id="sym-1905924"></a>

## hlsl::DxilInst_Dot4::set_aw

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2322 · function

```
void hlsl::DxilInst_Dot4::set_aw(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 2322–2322

```
2322 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1905925"></a>

## hlsl::DxilInst_Dot4::get_bx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2323 · function

```
llvm::Value * hlsl::DxilInst_Dot4::get_bx() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2323–2323

```
2323 Возвращает Instr->getOperand(5)
```

<a id="sym-1905926"></a>

## hlsl::DxilInst_Dot4::set_bx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2324 · function

```
void hlsl::DxilInst_Dot4::set_bx(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 2324–2324

```
2324 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1905927"></a>

## hlsl::DxilInst_Dot4::get_by

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2325 · function

```
llvm::Value * hlsl::DxilInst_Dot4::get_by() const
```

Возвращает результат Instr->getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2325–2325

```
2325 Возвращает Instr->getOperand(6)
```

<a id="sym-1905928"></a>

## hlsl::DxilInst_Dot4::set_by

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2326 · function

```
void hlsl::DxilInst_Dot4::set_by(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 6, val. Сам вызов записан как отдельная инструкция.

AST · строки 2326–2326

```
2326 Вызывает Instr->setOperand(6, val)
```

<a id="sym-1905929"></a>

## hlsl::DxilInst_Dot4::get_bz

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2327 · function

```
llvm::Value * hlsl::DxilInst_Dot4::get_bz() const
```

Возвращает результат Instr->getOperand с аргументами 7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2327–2327

```
2327 Возвращает Instr->getOperand(7)
```

<a id="sym-1905930"></a>

## hlsl::DxilInst_Dot4::set_bz

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2328 · function

```
void hlsl::DxilInst_Dot4::set_bz(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 7, val. Сам вызов записан как отдельная инструкция.

AST · строки 2328–2328

```
2328 Вызывает Instr->setOperand(7, val)
```

<a id="sym-1905931"></a>

## hlsl::DxilInst_Dot4::get_bw

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2329 · function

```
llvm::Value * hlsl::DxilInst_Dot4::get_bw() const
```

Возвращает результат Instr->getOperand с аргументами 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2329–2329

```
2329 Возвращает Instr->getOperand(8)
```

<a id="sym-1905932"></a>

## hlsl::DxilInst_Dot4::set_bw

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2330 · function

```
void hlsl::DxilInst_Dot4::set_bw(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 8, val. Сам вызов записан как отдельная инструкция.

AST · строки 2330–2330

```
2330 Вызывает Instr->setOperand(8, val)
```

<a id="sym-1905933"></a>

## hlsl::DxilInst_CreateHandle::DxilInst_CreateHandle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2337 · function

```
hlsl::DxilInst_CreateHandle::DxilInst_CreateHandle(llvm::Instruction * pInstr)
```

AST · строки 2337–2337

```
2337 Инициализирует — : Instr(pInstr)
2337 Пустое тело функции.
```

<a id="sym-1905934"></a>

## hlsl::DxilInst_CreateHandle::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2338 · function

```
hlsl::DxilInst_CreateHandle::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::CreateHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2338–2341

```
2339 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::CreateHandle)
```

<a id="sym-1905935"></a>

## hlsl::DxilInst_CreateHandle::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2343 · function

```
bool hlsl::DxilInst_CreateHandle::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2343–2343

```
2343 Возвращает true
```

<a id="sym-1905936"></a>

## hlsl::DxilInst_CreateHandle::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2344 · function

```
bool hlsl::DxilInst_CreateHandle::isArgumentListValid() const
```

AST · строки 2344–2348

```
2345 Если (5 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
2346   Возвращает false
2347 Возвращает true
```

<a id="sym-1905937"></a>

## hlsl::DxilInst_CreateHandle::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2350 · function

```
bool hlsl::DxilInst_CreateHandle::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2350–2350

```
2350 Возвращает false
```

<a id="sym-1905938"></a>

## hlsl::DxilInst_CreateHandle::get_resourceClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2359 · function

```
llvm::Value * hlsl::DxilInst_CreateHandle::get_resourceClass() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2359–2359

```
2359 Возвращает Instr->getOperand(1)
```

<a id="sym-1905939"></a>

## hlsl::DxilInst_CreateHandle::set_resourceClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2360 · function

```
void hlsl::DxilInst_CreateHandle::set_resourceClass(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 2360–2360

```
2360 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905940"></a>

## hlsl::DxilInst_CreateHandle::get_resourceClass_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2361 · function

```
int8_t hlsl::DxilInst_CreateHandle::get_resourceClass_val() const
```

AST · строки 2361–2364

```
2362 Возвращает (int8_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(1)) ->getZExtValue())
```

<a id="sym-1905941"></a>

## hlsl::DxilInst_CreateHandle::set_resourceClass_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2365 · function

```
void hlsl::DxilInst_CreateHandle::set_resourceClass_val(int8_t val)
```

AST · строки 2365–2369

```
2366 Вызывает Instr->setOperand(1, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 8), llvm::APInt(8, (uint64_t)val)))
```

<a id="sym-1905942"></a>

## hlsl::DxilInst_CreateHandle::get_rangeId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2370 · function

```
llvm::Value * hlsl::DxilInst_CreateHandle::get_rangeId() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2370–2370

```
2370 Возвращает Instr->getOperand(2)
```

<a id="sym-1905943"></a>

## hlsl::DxilInst_CreateHandle::set_rangeId

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2371 · function

```
void hlsl::DxilInst_CreateHandle::set_rangeId(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 2371–2371

```
2371 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1905944"></a>

## hlsl::DxilInst_CreateHandle::get_rangeId_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2372 · function

```
int32_t hlsl::DxilInst_CreateHandle::get_rangeId_val() const
```

AST · строки 2372–2375

```
2373 Возвращает (int32_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(2)) ->getZExtValue())
```

<a id="sym-1905945"></a>

## hlsl::DxilInst_CreateHandle::set_rangeId_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2376 · function

```
void hlsl::DxilInst_CreateHandle::set_rangeId_val(int32_t val)
```

AST · строки 2376–2380

```
2377 Вызывает Instr->setOperand(2, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 32), llvm::APInt(32, (uint64_t)val)))
```

<a id="sym-1905946"></a>

## hlsl::DxilInst_CreateHandle::get_index

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2381 · function

```
llvm::Value * hlsl::DxilInst_CreateHandle::get_index() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2381–2381

```
2381 Возвращает Instr->getOperand(3)
```

<a id="sym-1905947"></a>

## hlsl::DxilInst_CreateHandle::set_index

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2382 · function

```
void hlsl::DxilInst_CreateHandle::set_index(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 2382–2382

```
2382 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1905948"></a>

## hlsl::DxilInst_CreateHandle::get_nonUniformIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2383 · function

```
llvm::Value * hlsl::DxilInst_CreateHandle::get_nonUniformIndex() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2383–2383

```
2383 Возвращает Instr->getOperand(4)
```

<a id="sym-1905949"></a>

## hlsl::DxilInst_CreateHandle::set_nonUniformIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2384 · function

```
void hlsl::DxilInst_CreateHandle::set_nonUniformIndex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 2384–2384

```
2384 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1905950"></a>

## hlsl::DxilInst_CreateHandle::get_nonUniformIndex_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2385 · function

```
bool hlsl::DxilInst_CreateHandle::get_nonUniformIndex_val() const
```

AST · строки 2385–2388

```
2386 Возвращает (bool)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(4)) ->getZExtValue())
```

<a id="sym-1905951"></a>

## hlsl::DxilInst_CreateHandle::set_nonUniformIndex_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2389 · function

```
void hlsl::DxilInst_CreateHandle::set_nonUniformIndex_val(bool val)
```

AST · строки 2389–2393

```
2390 Вызывает Instr->setOperand(4, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 1), llvm::APInt(1, (uint64_t)val)))
```

<a id="sym-1905952"></a>

## hlsl::DxilInst_CBufferLoad::DxilInst_CBufferLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2400 · function

```
hlsl::DxilInst_CBufferLoad::DxilInst_CBufferLoad(llvm::Instruction * pInstr)
```

AST · строки 2400–2400

```
2400 Инициализирует — : Instr(pInstr)
2400 Пустое тело функции.
```

<a id="sym-1905953"></a>

## hlsl::DxilInst_CBufferLoad::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2401 · function

```
hlsl::DxilInst_CBufferLoad::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::CBufferLoad. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2401–2403

```
2402 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::CBufferLoad)
```

<a id="sym-1905954"></a>

## hlsl::DxilInst_CBufferLoad::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2405 · function

```
bool hlsl::DxilInst_CBufferLoad::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2405–2405

```
2405 Возвращает true
```

<a id="sym-1905955"></a>

## hlsl::DxilInst_CBufferLoad::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2406 · function

```
bool hlsl::DxilInst_CBufferLoad::isArgumentListValid() const
```

AST · строки 2406–2410

```
2407 Если (4 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
2408   Возвращает false
2409 Возвращает true
```

<a id="sym-1905956"></a>

## hlsl::DxilInst_CBufferLoad::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2412 · function

```
bool hlsl::DxilInst_CBufferLoad::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2412–2412

```
2412 Возвращает false
```

<a id="sym-1905957"></a>

## hlsl::DxilInst_CBufferLoad::get_handle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2420 · function

```
llvm::Value * hlsl::DxilInst_CBufferLoad::get_handle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2420–2420

```
2420 Возвращает Instr->getOperand(1)
```

<a id="sym-1905958"></a>

## hlsl::DxilInst_CBufferLoad::set_handle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2421 · function

```
void hlsl::DxilInst_CBufferLoad::set_handle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 2421–2421

```
2421 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905959"></a>

## hlsl::DxilInst_CBufferLoad::get_byteOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2422 · function

```
llvm::Value * hlsl::DxilInst_CBufferLoad::get_byteOffset() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2422–2422

```
2422 Возвращает Instr->getOperand(2)
```

<a id="sym-1905960"></a>

## hlsl::DxilInst_CBufferLoad::set_byteOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2423 · function

```
void hlsl::DxilInst_CBufferLoad::set_byteOffset(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 2423–2423

```
2423 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1905961"></a>

## hlsl::DxilInst_CBufferLoad::get_alignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2424 · function

```
llvm::Value * hlsl::DxilInst_CBufferLoad::get_alignment() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2424–2424

```
2424 Возвращает Instr->getOperand(3)
```

<a id="sym-1905962"></a>

## hlsl::DxilInst_CBufferLoad::set_alignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2425 · function

```
void hlsl::DxilInst_CBufferLoad::set_alignment(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 2425–2425

```
2425 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1905963"></a>

## hlsl::DxilInst_CBufferLoad::get_alignment_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2426 · function

```
uint32_t hlsl::DxilInst_CBufferLoad::get_alignment_val() const
```

AST · строки 2426–2429

```
2427 Возвращает (uint32_t)(llvm::dyn_cast<llvm::ConstantInt>(Instr->getOperand(3)) ->getZExtValue())
```

<a id="sym-1905964"></a>

## hlsl::DxilInst_CBufferLoad::set_alignment_val

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2430 · function

```
void hlsl::DxilInst_CBufferLoad::set_alignment_val(uint32_t val)
```

AST · строки 2430–2434

```
2431 Вызывает Instr->setOperand(3, llvm::Constant::getIntegerValue( llvm::IntegerType::get(Instr->getContext(), 32), llvm::APInt(32, (uint64_t)val)))
```

<a id="sym-1905965"></a>

## hlsl::DxilInst_CBufferLoadLegacy::DxilInst_CBufferLoadLegacy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2441 · function

```
hlsl::DxilInst_CBufferLoadLegacy::DxilInst_CBufferLoadLegacy(llvm::Instruction * pInstr)
```

AST · строки 2441–2441

```
2441 Инициализирует — : Instr(pInstr)
2441 Пустое тело функции.
```

<a id="sym-1905966"></a>

## hlsl::DxilInst_CBufferLoadLegacy::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2442 · function

```
hlsl::DxilInst_CBufferLoadLegacy::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::CBufferLoadLegacy. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2442–2445

```
2443 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::CBufferLoadLegacy)
```

<a id="sym-1905967"></a>

## hlsl::DxilInst_CBufferLoadLegacy::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2447 · function

```
bool hlsl::DxilInst_CBufferLoadLegacy::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2447–2447

```
2447 Возвращает true
```

<a id="sym-1905968"></a>

## hlsl::DxilInst_CBufferLoadLegacy::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2448 · function

```
bool hlsl::DxilInst_CBufferLoadLegacy::isArgumentListValid() const
```

AST · строки 2448–2452

```
2449 Если (3 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
2450   Возвращает false
2451 Возвращает true
```

<a id="sym-1905969"></a>

## hlsl::DxilInst_CBufferLoadLegacy::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2454 · function

```
bool hlsl::DxilInst_CBufferLoadLegacy::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2454–2454

```
2454 Возвращает false
```

<a id="sym-1905970"></a>

## hlsl::DxilInst_CBufferLoadLegacy::get_handle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2461 · function

```
llvm::Value * hlsl::DxilInst_CBufferLoadLegacy::get_handle() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2461–2461

```
2461 Возвращает Instr->getOperand(1)
```

<a id="sym-1905971"></a>

## hlsl::DxilInst_CBufferLoadLegacy::set_handle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2462 · function

```
void hlsl::DxilInst_CBufferLoadLegacy::set_handle(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 2462–2462

```
2462 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905972"></a>

## hlsl::DxilInst_CBufferLoadLegacy::get_regIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2463 · function

```
llvm::Value * hlsl::DxilInst_CBufferLoadLegacy::get_regIndex() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2463–2463

```
2463 Возвращает Instr->getOperand(2)
```

<a id="sym-1905973"></a>

## hlsl::DxilInst_CBufferLoadLegacy::set_regIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2464 · function

```
void hlsl::DxilInst_CBufferLoadLegacy::set_regIndex(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 2464–2464

```
2464 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1905974"></a>

## hlsl::DxilInst_Sample::DxilInst_Sample

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2471 · function

```
hlsl::DxilInst_Sample::DxilInst_Sample(llvm::Instruction * pInstr)
```

AST · строки 2471–2471

```
2471 Инициализирует — : Instr(pInstr)
2471 Пустое тело функции.
```

<a id="sym-1905975"></a>

## hlsl::DxilInst_Sample::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2472 · function

```
hlsl::DxilInst_Sample::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::Sample. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2472–2474

```
2473 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::Sample)
```

<a id="sym-1905976"></a>

## hlsl::DxilInst_Sample::isAllowed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2476 · function

```
bool hlsl::DxilInst_Sample::isAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2476–2476

```
2476 Возвращает true
```

<a id="sym-1905977"></a>

## hlsl::DxilInst_Sample::isArgumentListValid

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2477 · function

```
bool hlsl::DxilInst_Sample::isArgumentListValid() const
```

AST · строки 2477–2481

```
2478 Если (11 != llvm::dyn_cast<llvm::CallInst>(Instr)->getNumArgOperands())
2479   Возвращает false
2480 Возвращает true
```

<a id="sym-1905978"></a>

## hlsl::DxilInst_Sample::requiresUniformInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2483 · function

```
bool hlsl::DxilInst_Sample::requiresUniformInputs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2483–2483

```
2483 Возвращает false
```

<a id="sym-1905979"></a>

## hlsl::DxilInst_Sample::get_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2498 · function

```
llvm::Value * hlsl::DxilInst_Sample::get_srv() const
```

Возвращает результат Instr->getOperand с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2498–2498

```
2498 Возвращает Instr->getOperand(1)
```

<a id="sym-1905980"></a>

## hlsl::DxilInst_Sample::set_srv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2499 · function

```
void hlsl::DxilInst_Sample::set_srv(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 1, val. Сам вызов записан как отдельная инструкция.

AST · строки 2499–2499

```
2499 Вызывает Instr->setOperand(1, val)
```

<a id="sym-1905981"></a>

## hlsl::DxilInst_Sample::get_sampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2500 · function

```
llvm::Value * hlsl::DxilInst_Sample::get_sampler() const
```

Возвращает результат Instr->getOperand с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2500–2500

```
2500 Возвращает Instr->getOperand(2)
```

<a id="sym-1905982"></a>

## hlsl::DxilInst_Sample::set_sampler

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2501 · function

```
void hlsl::DxilInst_Sample::set_sampler(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 2, val. Сам вызов записан как отдельная инструкция.

AST · строки 2501–2501

```
2501 Вызывает Instr->setOperand(2, val)
```

<a id="sym-1905983"></a>

## hlsl::DxilInst_Sample::get_coord0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2502 · function

```
llvm::Value * hlsl::DxilInst_Sample::get_coord0() const
```

Возвращает результат Instr->getOperand с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2502–2502

```
2502 Возвращает Instr->getOperand(3)
```

<a id="sym-1905984"></a>

## hlsl::DxilInst_Sample::set_coord0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2503 · function

```
void hlsl::DxilInst_Sample::set_coord0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 3, val. Сам вызов записан как отдельная инструкция.

AST · строки 2503–2503

```
2503 Вызывает Instr->setOperand(3, val)
```

<a id="sym-1905985"></a>

## hlsl::DxilInst_Sample::get_coord1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2504 · function

```
llvm::Value * hlsl::DxilInst_Sample::get_coord1() const
```

Возвращает результат Instr->getOperand с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2504–2504

```
2504 Возвращает Instr->getOperand(4)
```

<a id="sym-1905986"></a>

## hlsl::DxilInst_Sample::set_coord1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2505 · function

```
void hlsl::DxilInst_Sample::set_coord1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 4, val. Сам вызов записан как отдельная инструкция.

AST · строки 2505–2505

```
2505 Вызывает Instr->setOperand(4, val)
```

<a id="sym-1905987"></a>

## hlsl::DxilInst_Sample::get_coord2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2506 · function

```
llvm::Value * hlsl::DxilInst_Sample::get_coord2() const
```

Возвращает результат Instr->getOperand с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2506–2506

```
2506 Возвращает Instr->getOperand(5)
```

<a id="sym-1905988"></a>

## hlsl::DxilInst_Sample::set_coord2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2507 · function

```
void hlsl::DxilInst_Sample::set_coord2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 5, val. Сам вызов записан как отдельная инструкция.

AST · строки 2507–2507

```
2507 Вызывает Instr->setOperand(5, val)
```

<a id="sym-1905989"></a>

## hlsl::DxilInst_Sample::get_coord3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2508 · function

```
llvm::Value * hlsl::DxilInst_Sample::get_coord3() const
```

Возвращает результат Instr->getOperand с аргументами 6. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2508–2508

```
2508 Возвращает Instr->getOperand(6)
```

<a id="sym-1905990"></a>

## hlsl::DxilInst_Sample::set_coord3

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2509 · function

```
void hlsl::DxilInst_Sample::set_coord3(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 6, val. Сам вызов записан как отдельная инструкция.

AST · строки 2509–2509

```
2509 Вызывает Instr->setOperand(6, val)
```

<a id="sym-1905991"></a>

## hlsl::DxilInst_Sample::get_offset0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2510 · function

```
llvm::Value * hlsl::DxilInst_Sample::get_offset0() const
```

Возвращает результат Instr->getOperand с аргументами 7. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2510–2510

```
2510 Возвращает Instr->getOperand(7)
```

<a id="sym-1905992"></a>

## hlsl::DxilInst_Sample::set_offset0

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2511 · function

```
void hlsl::DxilInst_Sample::set_offset0(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 7, val. Сам вызов записан как отдельная инструкция.

AST · строки 2511–2511

```
2511 Вызывает Instr->setOperand(7, val)
```

<a id="sym-1905993"></a>

## hlsl::DxilInst_Sample::get_offset1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2512 · function

```
llvm::Value * hlsl::DxilInst_Sample::get_offset1() const
```

Возвращает результат Instr->getOperand с аргументами 8. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2512–2512

```
2512 Возвращает Instr->getOperand(8)
```

<a id="sym-1905994"></a>

## hlsl::DxilInst_Sample::set_offset1

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2513 · function

```
void hlsl::DxilInst_Sample::set_offset1(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 8, val. Сам вызов записан как отдельная инструкция.

AST · строки 2513–2513

```
2513 Вызывает Instr->setOperand(8, val)
```

<a id="sym-1905995"></a>

## hlsl::DxilInst_Sample::get_offset2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2514 · function

```
llvm::Value * hlsl::DxilInst_Sample::get_offset2() const
```

Возвращает результат Instr->getOperand с аргументами 9. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2514–2514

```
2514 Возвращает Instr->getOperand(9)
```

<a id="sym-1905996"></a>

## hlsl::DxilInst_Sample::set_offset2

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2515 · function

```
void hlsl::DxilInst_Sample::set_offset2(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 9, val. Сам вызов записан как отдельная инструкция.

AST · строки 2515–2515

```
2515 Вызывает Instr->setOperand(9, val)
```

<a id="sym-1905997"></a>

## hlsl::DxilInst_Sample::get_clamp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2516 · function

```
llvm::Value * hlsl::DxilInst_Sample::get_clamp() const
```

Возвращает результат Instr->getOperand с аргументами 10. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2516–2516

```
2516 Возвращает Instr->getOperand(10)
```

<a id="sym-1905998"></a>

## hlsl::DxilInst_Sample::set_clamp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2517 · function

```
void hlsl::DxilInst_Sample::set_clamp(llvm::Value * val)
```

Передаёт управление Instr->setOperand с аргументами 10, val. Сам вызов записан как отдельная инструкция.

AST · строки 2517–2517

```
2517 Вызывает Instr->setOperand(10, val)
```

<a id="sym-1905999"></a>

## hlsl::DxilInst_SampleBias::DxilInst_SampleBias

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2525 · function

```
hlsl::DxilInst_SampleBias::DxilInst_SampleBias(llvm::Instruction * pInstr)
```

AST · строки 2525–2525

```
2525 Инициализирует — : Instr(pInstr)
2525 Пустое тело функции.
```

<a id="sym-1906000"></a>

## hlsl::DxilInst_SampleBias::operator bool

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/dxc/DXIL/DxilInstructions.h, строка 2526 · function

```
hlsl::DxilInst_SampleBias::operator bool() const
```

Возвращает результат hlsl::OP::IsDxilOpFuncCallInst с аргументами Instr, hlsl::OP::OpCode::SampleBias. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2526–2528

```
2527 Возвращает hlsl::OP::IsDxilOpFuncCallInst(Instr, hlsl::OP::OpCode::SampleBias)
```

