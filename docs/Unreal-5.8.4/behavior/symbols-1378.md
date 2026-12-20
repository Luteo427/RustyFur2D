# Записи 1377001–1378000

[По модулям](README.md) · [Предыдущий том](symbols-1377.md) · [Следующий том](symbols-1379.md)

<a id="sym-1377001"></a>

## MIR::FEmitter::Swizzle

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 685 · prototype

```
FValueRef MIR::FEmitter::Swizzle(FValueRef Value,FSwizzleMask Mask)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336663)

Комментарий исходника

```
Swizzles the given argument by given mask.
The argument value must be a scalar or vector type. If the operation is invalid on
given argument and mask it reports an error and returns poison.
```

<a id="sym-1377002"></a>

## MIR::FEmitter::Transpose

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 690 · prototype

```
FValueRef MIR::FEmitter::Transpose(FValueRef Value)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336664)

Комментарий исходника

```
Transposes the given MxN primitive value into the NxM result.
Note if Value is a row-vector, returns a column-vector and viceversa.
If Value is not a primitive type, reports an error and returns poison.
```

<a id="sym-1377003"></a>

## MIR::FEmitter::StageSwitch

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 695 · prototype

```
FValueRef MIR::FEmitter::StageSwitch(FType Type,TConstArrayView<FValueRef> ValuePerStage)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336677)

Комментарий исходника

```
Emits a stage switch instruction. Use this instruction to select a different value
in each execution stage.
Note: ValuePerStage must have no more than MIR::NumStages elements.
```

<a id="sym-1377004"></a>

## MIR::FEmitter::Nop

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 700 · prototype

```
FValueRef MIR::FEmitter::Nop(FValueRef Arg)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336678)

Комментарий исходника

```
Emits a NOP instruction that behaves as a default value of Arg type, but will still
cause Arg to be analyzed. Use it when you want Arg to be analyzed (to record side effects
on the module), but not evaluated.
```

<a id="sym-1377005"></a>

## MIR::FEmitter::TextureGather

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 708 · prototype

```
FValueRef MIR::FEmitter::TextureGather(FValueRef Texture,FValueRef TexCoord,ETextureReadMode GatherMode,const FTextureSampleAttributes & BaseAttributes)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336682)

Комментарий исходника

```
Emits a texture gather instruction.

@param Texture The texture to sample. Must be a texture or virtual texture uniform value.
@param TexCoord The UV coordinates at which to sample the texture.
@param GatherMode What channel to gather (any ::GatherXXX value).
@param BaseAttributes Base sampling attributes for sampler source and type as well as VT attributes.
```

<a id="sym-1377006"></a>

## MIR::FEmitter::TextureSample

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 716 · prototype

```
FValueRef MIR::FEmitter::TextureSample(FValueRef Texture,FValueRef TexCoord,bool bAddViewMaterialMipBias,const FTextureSampleAttributes & BaseAttributes)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336683)

Комментарий исходника

```
Emits a texture sample instruction.

@param Texture The texture to sample. Must be a texture or virtual texture uniform value.
@param TexCoord The UV coordinates at which to sample the texture.
@param bAddViewMaterialMipBias Whether to add the view material texture mip bias to the mip level.
@param BaseAttributes Base sampling attributes for sampler source and type as well as VT attributes.
```

<a id="sym-1377007"></a>

## MIR::FEmitter::TextureSampleLevel

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 725 · prototype

```
FValueRef MIR::FEmitter::TextureSampleLevel(FValueRef Texture,FValueRef TexCoord,FValueRef MipLevel,bool bAddViewMaterialMipBias,const FTextureSampleAttributes & BaseAttributes)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336684)

Комментарий исходника

```
Emits a texture sample instruction with a manually given mip level.

@param Texture The texture to sample. Must be a texture or virtual texture uniform value.
@param TexCoord The UV coordinates at which to sample the texture.
@param MipLevel Which mip level to use for this sample.
@param bAddViewMaterialMipBias Whether to add the view material texture mip bias to the mip level.
@param BaseAttributes Base sampling attributes for sampler source and type as well as VT attributes.
```

<a id="sym-1377008"></a>

## MIR::FEmitter::TextureSampleBias

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 734 · prototype

```
FValueRef MIR::FEmitter::TextureSampleBias(FValueRef Texture,FValueRef TexCoord,FValueRef MipBias,bool bAddViewMaterialMipBias,const FTextureSampleAttributes & BaseAttributes)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336685)

Комментарий исходника

```
Emits a texture sample instruction with bias added to the automatically selected mip level.

@param Texture The texture to sample. Must be a texture or virtual texture uniform value.
@param TexCoord The UV coordinates at which to sample the texture.
@param MipBias The bias to add to the automatically selected mip level.
@param bAddViewMaterialMipBias Whether to add the view material texture mip bias to the mip level.
@param BaseAttributes Base sampling attributes for sampler source and type as well as VT attributes.
```

<a id="sym-1377009"></a>

## MIR::FEmitter::TextureSampleGrad

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 744 · prototype

```
FValueRef MIR::FEmitter::TextureSampleGrad(FValueRef Texture,FValueRef TexCoord,FValueRef TexCoordDdx,FValueRef TexCoordDdy,bool bAddViewMaterialMipBias,const FTextureSampleAttributes & BaseAttributes)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336686)

Комментарий исходника

```
Emits a texture sample instruction using user provided partial derivatives.

@param Texture The texture to sample. Must be a texture or virtual texture uniform value.
@param TexCoord The UV coordinates at which to sample the texture.
@param TexCoordDdx The partial derivative of the texture coordinates along the screen space x axis.
@param TexCoordDdy The partial derivative of the texture coordinates along the screen space y axis.
@param bAddViewMaterialMipBias Whether to add the view material texture mip bias to the mip level.
@param BaseAttributes Base sampling attributes for sampler source and type as well as VT attributes.
```

<a id="sym-1377010"></a>

## MIR::FEmitter::VTPageTableLoad

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 747 · prototype

```
FValueRef MIR::FEmitter::VTPageTableLoad(FValueRef Texture,TextureAddress AddressU,TextureAddress AddressV,FValueRef TexCoord,FValueRef TexCoordDdx={},FValueRef TexCoordDdy={},bool bEnableFeedback=true,bool bIsAdaptive=false,ETextureMipValueMode MipValueMode=TMVM_None,FValueRef MipValue={})
```

Комментарий исходника

```
TODO
```

<a id="sym-1377011"></a>

## MIR::FEmitter::PartialDerivative

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 760 · prototype

```
FValueRef MIR::FEmitter::PartialDerivative(FValueRef Value,EDerivativeAxis Axis)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336687)

Комментарий исходника

```
Emits the partial derivative of given value.
This function differentiates the given value with respect to the given axis.
If differentiation is not possible, it returns a poison value to indicate an error.
This API can be used regardless of the stages value will execute in. Hardware partial
derivatives will be used by default where available. If not available, the analytical
derivative will be computed instead.
@param Value The value to differentiate.
@param Axis The axis along which to compute the partial derivative (X for ddx, Y for ddy).
@return A new FValueRef representing the partial derivative, or a poison value if invalid.
```

<a id="sym-1377012"></a>

## MIR::FEmitter::AnalyticalPartialDerivative

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 766 · prototype

```
FValueRef MIR::FEmitter::AnalyticalPartialDerivative(FValueRef Value,EDerivativeAxis Axis)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336692)

Комментарий исходника

```
Computes and emits the analytical partial derivative of a give value.
@param Value The value to differentiate.
@param Axis The axis along which to compute the partial derivative (X for ddx, Y for ddy).
@return A new FValueRef representing the analytical derivative, or a poison value if invalid.
```

<a id="sym-1377013"></a>

## MIR::FEmitter::VertexInterpolator

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 771 · prototype

```
FValueRef MIR::FEmitter::VertexInterpolator(FValueRef VertexValue)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336693)

Комментарий исходника

```
Creates a vertex to pixel interpolator for the given value.
The value is computed in the vertex stage, linearly interpolated across the primitive,
and exposed in the pixel stage. The returned value is thus valid only in the pixel stage.
```

<a id="sym-1377014"></a>

## MIR::FEmitter::Extern

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 786 · prototype

```
requires (std::same_as<TArguments,FValueRef> &&...)FValueRef MIR::FEmitter::Extern(TDefinition DefinitionPrototype,TArguments...Arguments)
```

[Разбор связанной реализации](symbols-1378.md#sym-1377119)

<a id="sym-1377015"></a>

## MIR::FEmitter::FunctionHLSL

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 790 · prototype

```
FFunction * MIR::FEmitter::FunctionHLSL(const FFunctionHLSLDesc & Desc)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336695)

Комментарий исходника

```
Defines a user-specified HLSL function to embed in the generated HLSL when generated IR Module is translated to HLSL.
This will create a local function with the specified description. You can issue calls to the returned functions using the Call() API.
```

<a id="sym-1377016"></a>

## MIR::FEmitter::Call

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 794 · prototype

```
FValueRef MIR::FEmitter::Call(FFunction * Function,TConstArrayView<FValueRef> InputArguments)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336697)

Комментарий исходника

```
Emits a call to a specified user function using specified input arguments.
Note that the InputArguments must provide an argument for *all* function input parameters (that is including the input-output ones).
```

<a id="sym-1377017"></a>

## MIR::FEmitter::CallParameterOutput

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 797 · prototype

```
FValueRef MIR::FEmitter::CallParameterOutput(FValueRef Call,uint32 ParameterIndex)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336698)

Комментарий исходника

```
Emits an instruction that retrieves the output parameter value from a function call.
```

<a id="sym-1377018"></a>

## MIR::FEmitter::BitwiseNot

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 801 · function

```
FValueRef MIR::FEmitter::BitwiseNot(FValueRef A)
```

Возвращает результат Operator с аргументами UO_BitwiseNot, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 801–801

```
801 Возвращает Operator(UO_BitwiseNot, A)
```

<a id="sym-1377019"></a>

## MIR::FEmitter::Negate

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 802 · function

```
FValueRef MIR::FEmitter::Negate(FValueRef A)
```

Возвращает результат Operator с аргументами UO_Negate, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 802–802

```
802 Возвращает Operator(UO_Negate, A)
```

<a id="sym-1377020"></a>

## MIR::FEmitter::Not

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 803 · function

```
FValueRef MIR::FEmitter::Not(FValueRef A)
```

Возвращает результат Operator с аргументами UO_Not, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 803–803

```
803 Возвращает Operator(UO_Not, A)
```

<a id="sym-1377021"></a>

## MIR::FEmitter::Abs

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 804 · function

```
FValueRef MIR::FEmitter::Abs(FValueRef A)
```

Возвращает результат Operator с аргументами UO_Abs, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 804–804

```
804 Возвращает Operator(UO_Abs, A)
```

<a id="sym-1377022"></a>

## MIR::FEmitter::ACos

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 805 · function

```
FValueRef MIR::FEmitter::ACos(FValueRef A)
```

Возвращает результат Operator с аргументами UO_ACos, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 805–805

```
805 Возвращает Operator(UO_ACos, A)
```

<a id="sym-1377023"></a>

## MIR::FEmitter::ACosh

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 806 · function

```
FValueRef MIR::FEmitter::ACosh(FValueRef A)
```

Возвращает результат Operator с аргументами UO_ACosh, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 806–806

```
806 Возвращает Operator(UO_ACosh, A)
```

<a id="sym-1377024"></a>

## MIR::FEmitter::ASin

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 807 · function

```
FValueRef MIR::FEmitter::ASin(FValueRef A)
```

Возвращает результат Operator с аргументами UO_ASin, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 807–807

```
807 Возвращает Operator(UO_ASin, A)
```

<a id="sym-1377025"></a>

## MIR::FEmitter::ASinh

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 808 · function

```
FValueRef MIR::FEmitter::ASinh(FValueRef A)
```

Возвращает результат Operator с аргументами UO_ASinh, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 808–808

```
808 Возвращает Operator(UO_ASinh, A)
```

<a id="sym-1377026"></a>

## MIR::FEmitter::ATan

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 809 · function

```
FValueRef MIR::FEmitter::ATan(FValueRef A)
```

Возвращает результат Operator с аргументами UO_ATan, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 809–809

```
809 Возвращает Operator(UO_ATan, A)
```

<a id="sym-1377027"></a>

## MIR::FEmitter::ATanh

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 810 · function

```
FValueRef MIR::FEmitter::ATanh(FValueRef A)
```

Возвращает результат Operator с аргументами UO_ATan, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 810–810

```
810 Возвращает Operator(UO_ATan, A)
```

<a id="sym-1377028"></a>

## MIR::FEmitter::Ceil

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 811 · function

```
FValueRef MIR::FEmitter::Ceil(FValueRef A)
```

Возвращает результат Operator с аргументами UO_Ceil, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 811–811

```
811 Возвращает Operator(UO_Ceil, A)
```

<a id="sym-1377029"></a>

## MIR::FEmitter::Cos

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 812 · function

```
FValueRef MIR::FEmitter::Cos(FValueRef A)
```

Возвращает результат Operator с аргументами UO_Cos, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 812–812

```
812 Возвращает Operator(UO_Cos, A)
```

<a id="sym-1377030"></a>

## MIR::FEmitter::Cosh

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 813 · function

```
FValueRef MIR::FEmitter::Cosh(FValueRef A)
```

Возвращает результат Operator с аргументами UO_Cosh, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 813–813

```
813 Возвращает Operator(UO_Cosh, A)
```

<a id="sym-1377031"></a>

## MIR::FEmitter::Exponential

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 814 · function

```
FValueRef MIR::FEmitter::Exponential(FValueRef A)
```

Возвращает результат Operator с аргументами UO_Exponential, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 814–814

```
814 Возвращает Operator(UO_Exponential, A)
```

<a id="sym-1377032"></a>

## MIR::FEmitter::Exponential2

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 815 · function

```
FValueRef MIR::FEmitter::Exponential2(FValueRef A)
```

Возвращает результат Operator с аргументами UO_Exponential2, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 815–815

```
815 Возвращает Operator(UO_Exponential2, A)
```

<a id="sym-1377033"></a>

## MIR::FEmitter::Floor

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 816 · function

```
FValueRef MIR::FEmitter::Floor(FValueRef A)
```

Возвращает результат Operator с аргументами UO_Floor, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 816–816

```
816 Возвращает Operator(UO_Floor, A)
```

<a id="sym-1377034"></a>

## MIR::FEmitter::Frac

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 817 · function

```
FValueRef MIR::FEmitter::Frac(FValueRef A)
```

Возвращает результат Operator с аргументами UO_Frac, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 817–817

```
817 Возвращает Operator(UO_Frac, A)
```

<a id="sym-1377035"></a>

## MIR::FEmitter::Length

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 818 · function

```
FValueRef MIR::FEmitter::Length(FValueRef A)
```

Возвращает результат Operator с аргументами UO_Length, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 818–818

```
818 Возвращает Operator(UO_Length, A)
```

<a id="sym-1377036"></a>

## MIR::FEmitter::Logarithm

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 819 · function

```
FValueRef MIR::FEmitter::Logarithm(FValueRef A)
```

Возвращает результат Operator с аргументами UO_Logarithm, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 819–819

```
819 Возвращает Operator(UO_Logarithm, A)
```

<a id="sym-1377037"></a>

## MIR::FEmitter::Logarithm2

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 820 · function

```
FValueRef MIR::FEmitter::Logarithm2(FValueRef A)
```

Возвращает результат Operator с аргументами UO_Logarithm2, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 820–820

```
820 Возвращает Operator(UO_Logarithm2, A)
```

<a id="sym-1377038"></a>

## MIR::FEmitter::Logarithm10

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 821 · function

```
FValueRef MIR::FEmitter::Logarithm10(FValueRef A)
```

Возвращает результат Operator с аргументами UO_Logarithm10, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 821–821

```
821 Возвращает Operator(UO_Logarithm10, A)
```

<a id="sym-1377039"></a>

## MIR::FEmitter::LWCTile

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 822 · function

```
FValueRef MIR::FEmitter::LWCTile(FValueRef A)
```

Возвращает результат Operator с аргументами UO_LWCTile, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 822–822

```
822 Возвращает Operator(UO_LWCTile, A)
```

<a id="sym-1377040"></a>

## MIR::FEmitter::Reciprocal

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 823 · function

```
FValueRef MIR::FEmitter::Reciprocal(FValueRef A)
```

Возвращает результат Operator с аргументами UO_Reciprocal, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 823–823

```
823 Возвращает Operator(UO_Reciprocal, A)
```

<a id="sym-1377041"></a>

## MIR::FEmitter::Round

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 824 · function

```
FValueRef MIR::FEmitter::Round(FValueRef A)
```

Возвращает результат Operator с аргументами UO_Round, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 824–824

```
824 Возвращает Operator(UO_Round, A)
```

<a id="sym-1377042"></a>

## MIR::FEmitter::Rsqrt

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 825 · function

```
FValueRef MIR::FEmitter::Rsqrt(FValueRef A)
```

Возвращает результат Operator с аргументами UO_Rsqrt, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 825–825

```
825 Возвращает Operator(UO_Rsqrt, A)
```

<a id="sym-1377043"></a>

## MIR::FEmitter::Saturate

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 826 · function

```
FValueRef MIR::FEmitter::Saturate(FValueRef A)
```

Возвращает результат Operator с аргументами UO_Saturate, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 826–826

```
826 Возвращает Operator(UO_Saturate, A)
```

<a id="sym-1377044"></a>

## MIR::FEmitter::Sign

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 827 · function

```
FValueRef MIR::FEmitter::Sign(FValueRef A)
```

Возвращает результат Operator с аргументами UO_Sign, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 827–827

```
827 Возвращает Operator(UO_Sign, A)
```

<a id="sym-1377045"></a>

## MIR::FEmitter::Sin

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 828 · function

```
FValueRef MIR::FEmitter::Sin(FValueRef A)
```

Возвращает результат Operator с аргументами UO_Sin, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 828–828

```
828 Возвращает Operator(UO_Sin, A)
```

<a id="sym-1377046"></a>

## MIR::FEmitter::Sinh

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 829 · function

```
FValueRef MIR::FEmitter::Sinh(FValueRef A)
```

Возвращает результат Operator с аргументами UO_Sinh, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 829–829

```
829 Возвращает Operator(UO_Sinh, A)
```

<a id="sym-1377047"></a>

## MIR::FEmitter::Sqrt

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 830 · function

```
FValueRef MIR::FEmitter::Sqrt(FValueRef A)
```

Возвращает результат Operator с аргументами UO_Sqrt, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 830–830

```
830 Возвращает Operator(UO_Sqrt, A)
```

<a id="sym-1377048"></a>

## MIR::FEmitter::Tan

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 831 · function

```
FValueRef MIR::FEmitter::Tan(FValueRef A)
```

Возвращает результат Operator с аргументами UO_Tan, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 831–831

```
831 Возвращает Operator(UO_Tan, A)
```

<a id="sym-1377049"></a>

## MIR::FEmitter::Truncate

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 832 · function

```
FValueRef MIR::FEmitter::Truncate(FValueRef A)
```

Возвращает результат Operator с аргументами UO_Truncate, A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 832–832

```
832 Возвращает Operator(UO_Truncate, A)
```

<a id="sym-1377050"></a>

## MIR::FEmitter::GreaterThan

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 836 · function

```
FValueRef MIR::FEmitter::GreaterThan(FValueRef A,FValueRef B)
```

Возвращает результат Operator с аргументами BO_GreaterThan, A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 836–836

```
836 Возвращает Operator(BO_GreaterThan, A, B)
```

<a id="sym-1377051"></a>

## MIR::FEmitter::GreaterThanOrEquals

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 837 · function

```
FValueRef MIR::FEmitter::GreaterThanOrEquals(FValueRef A,FValueRef B)
```

Возвращает результат Operator с аргументами BO_GreaterThanOrEquals, A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 837–837

```
837 Возвращает Operator(BO_GreaterThanOrEquals, A, B)
```

<a id="sym-1377052"></a>

## MIR::FEmitter::LessThan

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 838 · function

```
FValueRef MIR::FEmitter::LessThan(FValueRef A,FValueRef B)
```

Возвращает результат Operator с аргументами BO_LessThan, A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 838–838

```
838 Возвращает Operator(BO_LessThan, A, B)
```

<a id="sym-1377053"></a>

## MIR::FEmitter::LessThanOrEquals

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 839 · function

```
FValueRef MIR::FEmitter::LessThanOrEquals(FValueRef A,FValueRef B)
```

Возвращает результат Operator с аргументами BO_LessThanOrEquals, A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 839–839

```
839 Возвращает Operator(BO_LessThanOrEquals, A, B)
```

<a id="sym-1377054"></a>

## MIR::FEmitter::Equals

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 840 · function

```
FValueRef MIR::FEmitter::Equals(FValueRef A,FValueRef B)
```

Возвращает результат Operator с аргументами BO_Equals, A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 840–840

```
840 Возвращает Operator(BO_Equals, A, B)
```

<a id="sym-1377055"></a>

## MIR::FEmitter::NotEquals

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 841 · function

```
FValueRef MIR::FEmitter::NotEquals(FValueRef A,FValueRef B)
```

Возвращает результат Operator с аргументами BO_NotEquals, A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 841–841

```
841 Возвращает Operator(BO_NotEquals, A, B)
```

<a id="sym-1377056"></a>

## MIR::FEmitter::And

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 842 · function

```
FValueRef MIR::FEmitter::And(FValueRef A,FValueRef B)
```

Возвращает результат Operator с аргументами BO_And, A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 842–842

```
842 Возвращает Operator(BO_And, A, B)
```

<a id="sym-1377057"></a>

## MIR::FEmitter::Or

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 843 · function

```
FValueRef MIR::FEmitter::Or(FValueRef A,FValueRef B)
```

Возвращает результат Operator с аргументами BO_Or, A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 843–843

```
843 Возвращает Operator(BO_Or, A, B)
```

<a id="sym-1377058"></a>

## MIR::FEmitter::Add

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 844 · function

```
FValueRef MIR::FEmitter::Add(FValueRef A,FValueRef B)
```

Возвращает результат Operator с аргументами BO_Add, A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 844–844

```
844 Возвращает Operator(BO_Add, A, B)
```

<a id="sym-1377059"></a>

## MIR::FEmitter::Subtract

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 845 · function

```
FValueRef MIR::FEmitter::Subtract(FValueRef A,FValueRef B)
```

Возвращает результат Operator с аргументами BO_Subtract, A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 845–845

```
845 Возвращает Operator(BO_Subtract, A, B)
```

<a id="sym-1377060"></a>

## MIR::FEmitter::Multiply

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 846 · function

```
FValueRef MIR::FEmitter::Multiply(FValueRef A,FValueRef B)
```

Возвращает результат Operator с аргументами BO_Multiply, A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 846–846

```
846 Возвращает Operator(BO_Multiply, A, B)
```

<a id="sym-1377061"></a>

## MIR::FEmitter::MatrixMultiply

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 847 · function

```
FValueRef MIR::FEmitter::MatrixMultiply(FValueRef A,FValueRef B)
```

Возвращает результат Operator с аргументами BO_MatrixMultiply, A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 847–847

```
847 Возвращает Operator(BO_MatrixMultiply, A, B)
```

<a id="sym-1377062"></a>

## MIR::FEmitter::Divide

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 848 · function

```
FValueRef MIR::FEmitter::Divide(FValueRef A,FValueRef B)
```

Возвращает результат Operator с аргументами BO_Divide, A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 848–848

```
848 Возвращает Operator(BO_Divide, A, B)
```

<a id="sym-1377063"></a>

## MIR::FEmitter::BitwiseAnd

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 849 · function

```
FValueRef MIR::FEmitter::BitwiseAnd(FValueRef A,FValueRef B)
```

Возвращает результат Operator с аргументами BO_BitwiseAnd, A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 849–849

```
849 Возвращает Operator(BO_BitwiseAnd, A, B)
```

<a id="sym-1377064"></a>

## MIR::FEmitter::BitwiseOr

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 850 · function

```
FValueRef MIR::FEmitter::BitwiseOr(FValueRef A,FValueRef B)
```

Возвращает результат Operator с аргументами BO_BitwiseOr, A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 850–850

```
850 Возвращает Operator(BO_BitwiseOr, A, B)
```

<a id="sym-1377065"></a>

## MIR::FEmitter::BitwiseXor

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 851 · function

```
FValueRef MIR::FEmitter::BitwiseXor(FValueRef A,FValueRef B)
```

Возвращает результат Operator с аргументами BO_BitwiseXor, A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 851–851

```
851 Возвращает Operator(BO_BitwiseXor, A, B)
```

<a id="sym-1377066"></a>

## MIR::FEmitter::BitShiftLeft

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 852 · function

```
FValueRef MIR::FEmitter::BitShiftLeft(FValueRef A,FValueRef B)
```

Возвращает результат Operator с аргументами BO_BitShiftLeft, A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 852–852

```
852 Возвращает Operator(BO_BitShiftLeft, A, B)
```

<a id="sym-1377067"></a>

## MIR::FEmitter::BitShiftRight

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 853 · function

```
FValueRef MIR::FEmitter::BitShiftRight(FValueRef A,FValueRef B)
```

Возвращает результат Operator с аргументами BO_BitShiftRight, A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 853–853

```
853 Возвращает Operator(BO_BitShiftRight, A, B)
```

<a id="sym-1377068"></a>

## MIR::FEmitter::Fmod

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 854 · function

```
FValueRef MIR::FEmitter::Fmod(FValueRef A,FValueRef B)
```

Возвращает результат Operator с аргументами BO_Fmod, A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 854–854

```
854 Возвращает Operator(BO_Fmod, A, B)
```

<a id="sym-1377069"></a>

## MIR::FEmitter::Max

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 855 · function

```
FValueRef MIR::FEmitter::Max(FValueRef A,FValueRef B)
```

Возвращает результат Operator с аргументами BO_Max, A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 855–855

```
855 Возвращает Operator(BO_Max, A, B)
```

<a id="sym-1377070"></a>

## MIR::FEmitter::Modulo

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 856 · function

```
FValueRef MIR::FEmitter::Modulo(FValueRef A,FValueRef B)
```

Возвращает результат Operator с аргументами BO_Modulo, A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 856–856

```
856 Возвращает Operator(BO_Modulo, A, B)
```

<a id="sym-1377071"></a>

## MIR::FEmitter::Min

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 857 · function

```
FValueRef MIR::FEmitter::Min(FValueRef A,FValueRef B)
```

Возвращает результат Operator с аргументами BO_Min, A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 857–857

```
857 Возвращает Operator(BO_Min, A, B)
```

<a id="sym-1377072"></a>

## MIR::FEmitter::Step

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 858 · function

```
FValueRef MIR::FEmitter::Step(FValueRef A,FValueRef B)
```

Возвращает результат Operator с аргументами BO_Step, A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 858–858

```
858 Возвращает Operator(BO_Step, A, B)
```

<a id="sym-1377073"></a>

## MIR::FEmitter::Dot

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 859 · function

```
FValueRef MIR::FEmitter::Dot(FValueRef A,FValueRef B)
```

Возвращает результат Operator с аргументами BO_Dot, A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 859–859

```
859 Возвращает Operator(BO_Dot, A, B)
```

<a id="sym-1377074"></a>

## MIR::FEmitter::Cross

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 860 · function

```
FValueRef MIR::FEmitter::Cross(FValueRef A,FValueRef B)
```

Возвращает результат Operator с аргументами BO_Cross, A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 860–860

```
860 Возвращает Operator(BO_Cross, A, B)
```

<a id="sym-1377075"></a>

## MIR::FEmitter::Atan2

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 861 · function

```
FValueRef MIR::FEmitter::Atan2(FValueRef A,FValueRef B)
```

Возвращает результат Operator с аргументами BO_ATan2, A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 861–861

```
861 Возвращает Operator(BO_ATan2, A, B)
```

<a id="sym-1377076"></a>

## MIR::FEmitter::Pow

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 862 · function

```
FValueRef MIR::FEmitter::Pow(FValueRef A,FValueRef B)
```

Возвращает результат Operator с аргументами BO_Pow, A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 862–862

```
862 Возвращает Operator(BO_Pow, A, B)
```

<a id="sym-1377077"></a>

## MIR::FEmitter::Clamp

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 866 · function

```
FValueRef MIR::FEmitter::Clamp(FValueRef A,FValueRef B,FValueRef C)
```

Возвращает результат Operator с аргументами TO_Clamp, A, B, C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 866–866

```
866 Возвращает Operator(TO_Clamp, A, B, C)
```

<a id="sym-1377078"></a>

## MIR::FEmitter::Lerp

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 867 · function

```
FValueRef MIR::FEmitter::Lerp(FValueRef A,FValueRef B,FValueRef C)
```

Возвращает результат Operator с аргументами TO_Lerp, A, B, C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 867–867

```
867 Возвращает Operator(TO_Lerp, A, B, C)
```

<a id="sym-1377079"></a>

## MIR::FEmitter::Select

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 868 · function

```
FValueRef MIR::FEmitter::Select(FValueRef A,FValueRef B,FValueRef C)
```

Возвращает результат Operator с аргументами TO_Select, A, B, C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 868–868

```
868 Возвращает Operator(TO_Select, A, B, C)
```

<a id="sym-1377080"></a>

## MIR::FEmitter::Smoothstep

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 869 · function

```
FValueRef MIR::FEmitter::Smoothstep(FValueRef A,FValueRef B,FValueRef C)
```

Возвращает результат Operator с аргументами TO_Smoothstep, A, B, C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 869–869

```
869 Возвращает Operator(TO_Smoothstep, A, B, C)
```

<a id="sym-1377081"></a>

## MIR::FEmitter::SubstrateDefaultSlab

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 874 · prototype

```
FValueRef MIR::FEmitter::SubstrateDefaultSlab()
```

[Разбор связанной реализации](symbols-1337.md#sym-1336699)

Комментарий исходника

```
Emits an instruction that promotes a SubstrateData representing a default slab, encoded as MCT_Substrate.
```

<a id="sym-1377082"></a>

## MIR::FEmitter::SubstratePromoteToOperator

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 877 · prototype

```
FValueRef MIR::FEmitter::SubstratePromoteToOperator(FValueRef SubstrateData,FValueRef OperatorIndex,FValueRef BSDFIndex,FValueRef LayerDepth,FValueRef bIsBottom)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336700)

Комментарий исходника

```
Promote a SubstrateData BSDF to an operator so that is becomes a node of the SubstrateTree and can be combined with other operators.
```

<a id="sym-1377083"></a>

## MIR::FEmitter::SubstrateShadingModels

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 880 · prototype

```
FValueRef MIR::FEmitter::SubstrateShadingModels(const FSubstrateShadingModelsDesc Desc)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336701)

Комментарий исходника

```
Create a SubstrateData representing a legacy BSDF.
```

<a id="sym-1377084"></a>

## MIR::FEmitter::SubstrateSlab

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 883 · prototype

```
FValueRef MIR::FEmitter::SubstrateSlab(const FSubstrateSlabDesc & Desc)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336702)

Комментарий исходника

```
Create a SubstrateData representing a Slab BSDF.
```

<a id="sym-1377085"></a>

## MIR::FEmitter::SubstrateToon

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 886 · prototype

```
FValueRef MIR::FEmitter::SubstrateToon(const FSubstrateToonDesc & Desc)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336703)

Комментарий исходника

```
Create a SubstrateData representing a Toon BSDF.
```

<a id="sym-1377086"></a>

## MIR::FEmitter::SubstrateHorizontalMixing

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 889 · prototype

```
FValueRef MIR::FEmitter::SubstrateHorizontalMixing(FValueRef Background,FValueRef Foreground,FValueRef Mix,FValueRef OperatorIndex,FValueRef MaxDistanceFromLeaves)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336704)

Комментарий исходника

```
Get the SubstrateData resulting from the horizontal mixing of the Background and Foreground SubstrateData.
```

<a id="sym-1377087"></a>

## MIR::FEmitter::SubstrateHorizontalMixingParameterBlending

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 892 · prototype

```
FValueRef MIR::FEmitter::SubstrateHorizontalMixingParameterBlending(FValueRef Background,FValueRef Foreground,FValueRef Mix,FValueRef NormalMix,FValueRef SharedLocalBasisIndexMacro,FValueRef BackgroundNoV,FValueRef ForegroundNoV)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336705)

Комментарий исходника

```
Parameter blended version of SubstrateHorizontalMixing.
```

<a id="sym-1377088"></a>

## MIR::FEmitter::SubstrateVerticalLayering

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 895 · prototype

```
FValueRef MIR::FEmitter::SubstrateVerticalLayering(FValueRef Top,FValueRef Base,FValueRef OperatorIndex,FValueRef MaxDistanceFromLeaves)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336706)

Комментарий исходника

```
Get the SubstrateData resulting from the vertical layering of the Top over the Base SubstrateData.
```

<a id="sym-1377089"></a>

## MIR::FEmitter::SubstrateVerticalLayeringParameterBlending

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 898 · prototype

```
FValueRef MIR::FEmitter::SubstrateVerticalLayeringParameterBlending(FValueRef Top,FValueRef Base,FValueRef SharedLocalBasisIndexMacro,FValueRef TopNoV,FValueRef BaseNoV)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336707)

Комментарий исходника

```
Parameter blended version of SubstrateVerticalLayering.
```

<a id="sym-1377090"></a>

## MIR::FEmitter::SubstrateCoverageWeight

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 901 · prototype

```
FValueRef MIR::FEmitter::SubstrateCoverageWeight(FValueRef A,FValueRef Weight,FValueRef OperatorIndex,FValueRef MaxDistanceFromLeaves)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336708)

Комментарий исходника

```
Get the SubstrateData resulting from the coverage weight of the A by Weight.
```

<a id="sym-1377091"></a>

## MIR::FEmitter::SubstrateCoverageWeightParameterBlending

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 904 · prototype

```
FValueRef MIR::FEmitter::SubstrateCoverageWeightParameterBlending(FValueRef A,FValueRef Weight)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336709)

Комментарий исходника

```
Parameter blended version of SubstrateCoverageWeight.
```

<a id="sym-1377092"></a>

## MIR::FEmitter::SubstrateAdd

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 907 · prototype

```
FValueRef MIR::FEmitter::SubstrateAdd(FValueRef A,FValueRef B,FValueRef OperatorIndex,FValueRef MaxDistanceFromLeaves)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336710)

Комментарий исходника

```
Get the SubstrateData resulting from the addition of the A abd B slabs.
```

<a id="sym-1377093"></a>

## MIR::FEmitter::SubstrateAddParameterBlending

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 910 · prototype

```
FValueRef MIR::FEmitter::SubstrateAddParameterBlending(FValueRef A,FValueRef B,FValueRef NormalMix,FValueRef SharedLocalBasisIndexMacro,FValueRef ANoV,FValueRef BNoV)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336711)

Комментарий исходника

```
Parameter blended version of SubstrateAdd.
```

<a id="sym-1377094"></a>

## MIR::FEmitter::SubstrateSelectParameterBlending

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 913 · prototype

```
FValueRef MIR::FEmitter::SubstrateSelectParameterBlending(FValueRef A,FValueRef B,FValueRef SelectValueArg,FValueRef SharedLocalBasisIndexMacro)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336712)

Комментарий исходника

```
Parameter blended version of SubstrateSelect, selecting and thus enforcing a single BSDF per pixel: A and B.
```

<a id="sym-1377095"></a>

## MIR::FEmitter::GetShaderPlatform

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 918 · prototype

```
EShaderPlatform MIR::FEmitter::GetShaderPlatform() const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336713)

Комментарий исходника

```
Returns the shader platform the source material is translating for.
```

<a id="sym-1377096"></a>

## MIR::FEmitter::GetTargetPlatform

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 921 · prototype

```
const ITargetPlatform * MIR::FEmitter::GetTargetPlatform() const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336714)

Комментарий исходника

```
Returns the target platform the source material is translating for.
```

<a id="sym-1377097"></a>

## MIR::FEmitter::GetFeatureLevel

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 924 · prototype

```
ERHIFeatureLevel::Type MIR::FEmitter::GetFeatureLevel() const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336715)

Комментарий исходника

```
Returns the target feature level the source material is translating for.
```

<a id="sym-1377098"></a>

## MIR::FEmitter::GetQualityLevel

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 927 · prototype

```
EMaterialQualityLevel::Type MIR::FEmitter::GetQualityLevel() const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336716)

Комментарий исходника

```
Returns the target quality level the source material is translating for.
```

<a id="sym-1377099"></a>

## MIR::FEmitter::GetMaterialInterface

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 930 · function

```
const UMaterialInterface * MIR::FEmitter::GetMaterialInterface() const
```

AST · строки 930–930

```
930 Возвращает MaterialInterface
```

<a id="sym-1377100"></a>

## MIR::FEmitter::GetBaseMaterial

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 931 · function

```
const UMaterial * MIR::FEmitter::GetBaseMaterial() const
```

AST · строки 931–931

```
931 Возвращает BaseMaterial
```

<a id="sym-1377101"></a>

## MIR::FEmitter::GetStaticParameterSet

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 934 · function

```
const FStaticParameterSet * MIR::FEmitter::GetStaticParameterSet() const
```

AST · строки 934–934

```
934 Возвращает StaticParameterSet
```

<a id="sym-1377102"></a>

## MIR::FEmitter::GetSubstrateTranslatorData

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 937 · prototype

```
Substrate::FSubstrateTranslatorData * MIR::FEmitter::GetSubstrateTranslatorData() const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336717)

Комментарий исходника

```
Returns the Substrate translator data in use.
```

<a id="sym-1377103"></a>

## MIR::FEmitter::FValueKeyFuncs::Matches

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 945 · prototype

```
bool MIR::FEmitter::FValueKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336720)

<a id="sym-1377104"></a>

## MIR::FEmitter::FValueKeyFuncs::GetKeyHash

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 946 · prototype

```
uint32 MIR::FEmitter::FValueKeyFuncs::GetKeyHash(KeyInitType Key)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336721)

<a id="sym-1377105"></a>

## MIR::FEmitter::FEmitter

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 950 · function

```
MIR::FEmitter::FEmitter()
```

AST · строки 950–950

```
950 Пустое тело функции.
```

<a id="sym-1377106"></a>

## MIR::FEmitter::Initialize

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 953 · prototype

```
void MIR::FEmitter::Initialize()
```

[Разбор связанной реализации](symbols-1337.md#sym-1336718)

Комментарий исходника

```
Initializes the emitter, called by the friend builder.
```

<a id="sym-1377107"></a>

## MIR::FEmitter::EmitPrototype_Internal

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 956 · prototype

```
FValueRef MIR::FEmitter::EmitPrototype_Internal(const FValue & Value)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336719)

<a id="sym-1377108"></a>

## MIR::FEmitter::FFunctionHLSLKeyFuncs::Matches

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 994 · function

```
bool MIR::FEmitter::FFunctionHLSLKeyFuncs::Matches(const FFunctionHLSL * A,const FFunctionHLSL * B)
```

Возвращает результат A->Equals с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 994–994

```
994 Возвращает A->Equals(B)
```

<a id="sym-1377109"></a>

## MIR::FEmitter::FFunctionHLSLKeyFuncs::GetKeyHash

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 995 · prototype

```
uint32 MIR::FEmitter::FFunctionHLSLKeyFuncs::GetKeyHash(const FFunctionHLSL * Key)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336696)

<a id="sym-1377110"></a>

## MIR::Internal::TConcreteExtern::TConcreteExtern

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 1040 · function

```
MIR::Internal::TConcreteExtern::TConcreteExtern(TDefinition && Definition)
```

AST · строки 1040–1040

```
1040 Инициализирует — : TDefinition { MoveTemp(Definition) }
1040 Пустое тело функции.
```

<a id="sym-1377111"></a>

## MIR::Internal::TConcreteExtern::Get

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 1042 · function

```
TDefinition & MIR::Internal::TConcreteExtern::Get(FExtern * Self)
```

Границы Ctags · строки 1042–1045

```
1044 Возвращает *static_cast<TDefinition *>(static_cast<TConcreteExtern*>(Self))
```

<a id="sym-1377112"></a>

## MIR::Internal::TConcreteExtern::Get

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 1047 · function

```
const TDefinition & MIR::Internal::TConcreteExtern::Get(const FExtern * Self)
```

Границы Ctags · строки 1047–1050

```
1049 Возвращает *static_cast<const TDefinition *>(static_cast<const TConcreteExtern*>(Self))
```

<a id="sym-1377113"></a>

## MIR::Internal::TConcreteExternInterface::__anonbb5c4fd60102

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 1063 · function

```
TConstArrayView<FValue * > MIR::Internal::TConcreteExternInterface::__anonbb5c4fd60102()
```

Лямбда AST · строки 1063–1072

```
1062 Захват лямбды — []
1064 Если (TNumArguments > 0)
1066   Возвращает { static_cast<const TMyConcreteExtern*>(Extern)->Arguments, TNumArguments }
1068 Иначе
1070   Возвращает {}
```

<a id="sym-1377114"></a>

## MIR::Internal::TConcreteExternInterface::__anonbb5c4fd60202

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 1075 · function

```
MIR::FExternInfo MIR::Internal::TConcreteExternInterface::__anonbb5c4fd60202()
```

Лямбда AST · строки 1075–1077

```
1074 Захват лямбды — []
1076 Возвращает TMyConcreteExtern::Get(Extern).GetInfo()
```

<a id="sym-1377115"></a>

## MIR::Internal::TConcreteExternInterface::__anonbb5c4fd60302

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 1079 · function

```
MIR::Internal::TConcreteExternInterface::__anonbb5c4fd60302()
```

Лямбда AST · строки 1079–1084

```
1079 Захват лямбды — []
1080 Если (CExternHasAnalyze<TDefinition>)
1082   Вызывает TMyConcreteExtern::Get(Extern).Analyze(Context)
```

<a id="sym-1377116"></a>

## MIR::Internal::TConcreteExternInterface::__anonbb5c4fd60402

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 1087 · function

```
MIR::Internal::TConcreteExternInterface::__anonbb5c4fd60402()
```

Лямбда AST · строки 1087–1092

```
1086 Захват лямбды — []
1088 Если (CExternHasAnalyzeInStage<TDefinition>)
1090   Вызывает TMyConcreteExtern::Get(Extern).AnalyzeInStage(Context, Stage)
```

<a id="sym-1377117"></a>

## MIR::Internal::TConcreteExternInterface::__anonbb5c4fd60502

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 1095 · function

```
MIR::Internal::TConcreteExternInterface::__anonbb5c4fd60502()
```

Лямбда AST · строки 1095–1097

```
1094 Захват лямбды — []
1096 Вызывает TMyConcreteExtern::Get(Extern).ToHLSL(Printer)
```

<a id="sym-1377118"></a>

## MIR::Internal::TConcreteExternInterface::__anonbb5c4fd60602

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 1100 · function

```
MIR::Internal::TConcreteExternInterface::__anonbb5c4fd60602()
```

Лямбда AST · строки 1100–1105

```
1099 Захват лямбды — []
1101 Если (CExternHasEmitDebugInfo<TDefinition>)
1103   Вызывает TMyConcreteExtern::Get(Extern).EmitDebugInfo(Out)
```

<a id="sym-1377119"></a>

## MIR::FEmitter::Extern

Source/Runtime/Engine/Public/Materials/MaterialIREmitter.h, строка 1114 · function

```
requires (std::same_as<TArguments,FValueRef> &&...)FValueRef MIR::FEmitter::Extern(TDefinition DefinitionPrototype,TArguments...Arguments)
```

AST · строки 1114–1163

```
1116 Если (sizeof...(Arguments) > 0)
1118   Если ((!FValueRef{ Arguments }.IsValid() || ...))
1120     Возвращает Poison()
1124 Операция — using TConcreteExtern = typename Internal::TConcreteExtern<TDefinition, sizeof...(Arguments)>;
1127 Объявляет — MIR::FType Type = DefinitionPrototype.GetInfo().Type;
1130 Объявляет — TTypeCompatibleBytes<TConcreteExtern> ProtoStorage;
1131 Вызывает FMemory::Memzero(ProtoStorage)
1137 Объявляет — TConcreteExtern& ConcreteProto = *ProtoStorage.GetTypedPtr();
1138 Если (std::is_empty_v<TDefinition>)
1142 Иначе
1142   Если (std::has_unique_object_representations_v<TDefinition>)
1144     Записывает в *static_cast<TDefinition*>(&ConcreteProto) значение DefinitionPrototype
1146   Иначе
1148     Операция — static_assert(CExternHasCopyTo<TDefinition>, "This extern definition type has padding bytes and must implement 'void CopyTo(T& Other) const' to ensure deterministic hashing. CopyTo must copy each member individually into Other.");
1149     Вызывает DefinitionPrototype.CopyTo(static_cast<TDefinition&>(ConcreteProto))
1153 Объявляет — int32 Index = 0;
1154 Операция — ((ConcreteProto.Arguments[Index++] = Arguments), ...)
1157 Объявляет — MIR::FExtern& Proto = ConcreteProto;
1158 Записывает в Proto.Kind значение VK_Extern
1159 Записывает в Proto.Type значение Type
1160 Записывает в Proto.Impl значение &Internal::TConcreteExternInterface<TDefinition, sizeof...(Arguments)>::Instance
1162 Возвращает EmitPrototype_Internal(Proto)
```

<a id="sym-1377120"></a>

## MIR::MapToMaterialShaderFrequencyOrAny

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.cpp, строка 16 · function

```
EMaterialShaderFrequency MIR::MapToMaterialShaderFrequencyOrAny(MIR::EStage Stage)
```

AST · строки 16–25

```
18 Выбор ветви — switch (Stage)
20   Ветка MIR::Stage_Vertex
20     Возвращает EMaterialShaderFrequency::Vertex
21   Ветка MIR::Stage_Pixel
21     Возвращает EMaterialShaderFrequency::Pixel
22   Ветка MIR::Stage_Compute
22     Возвращает EMaterialShaderFrequency::Compute
24 Возвращает EMaterialShaderFrequency::Any
```

<a id="sym-1377121"></a>

## MIR::FExternAnalysisContext::AddGraphProperties

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.cpp, строка 31 · function

```
void MIR::FExternAnalysisContext::AddGraphProperties(MIR::EGraphProperties GraphProperties)
```

AST · строки 31–34

```
33 Обновляет Extern_Internal->GraphProperties операцией |= с GraphProperties
```

<a id="sym-1377122"></a>

## MIR::FExternAnalysisContext::CheckStage

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.cpp, строка 36 · function

```
bool MIR::FExternAnalysisContext::CheckStage(EStage Stage,EStageMask AllowedStages,const TCHAR * DebugName)
```

AST · строки 36–44

```
38 Если ((1 << (uint32)Stage) & (uint32)AllowedStages)
40   Возвращает true
42 Вызывает Module->AddError(nullptr, FString::Printf(TEXT("%s is not valid in the %s stage."), DebugName, LexToString(Stage)))
43 Возвращает false
```

<a id="sym-1377123"></a>

## MIR::FExternFromMaterialDecl::FExternFromMaterialDecl

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.cpp, строка 50 · function

```
MIR::FExternFromMaterialDecl::FExternFromMaterialDecl(const FMaterialExternalCodeDeclaration * Declaration)
```

AST · строки 50–54

```
51 Инициализирует — : Name{ Declaration->Name } , Declaration{ Declaration }
53 Пустое тело функции.
```

<a id="sym-1377124"></a>

## MIR::FExternFromMaterialDecl::FExternFromMaterialDecl

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.cpp, строка 56 · function

```
MIR::FExternFromMaterialDecl::FExternFromMaterialDecl(FName InName)
```

AST · строки 56–60

```
57 Инициализирует — : Name { InName }
59 Записывает в Declaration значение MaterialExternalCodeRegistry::Get().FindExternalCode(Name)
```

<a id="sym-1377125"></a>

## MIR::FExternFromMaterialDecl::GetInfo

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.cpp, строка 62 · function

```
MIR::FExternInfo MIR::FExternFromMaterialDecl::GetInfo() const
```

AST · строки 62–72

```
64 Объявляет — MIR::FExternInfo Info = { .Name = TEXTVIEW("ExternFromMaterialDecl") };
65 Если (Declaration)
67   Записывает в Info.Type значение FType::FromMaterialValueType(Declaration->GetReturnTypeValue())
68   Записывает в Info.DifferentialType значение Info.Type
69   Записывает в Info.Flags значение Declaration->bIsInlined ? MIR::EExternFlags::Inline : MIR::EExternFlags::None
70 Операция — ;
71 Возвращает Info
```

<a id="sym-1377126"></a>

## MIR::FExternFromMaterialDecl::Analyze

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.cpp, строка 74 · function

```
void MIR::FExternFromMaterialDecl::Analyze(FExternAnalysisContext & Context)
```

AST · строки 74–109

```
76 Если (!Declaration)
78   Вызывает Context.Module->AddError(nullptr, FString::Printf(TEXT("Internal error: Could not find external code declaration '%s'."), *Name.ToString()))
79   Завершает вызов без значения
83 Если (!Declaration->Domains.IsEmpty() && Declaration->Domains.Find(Context.MaterialInterface->GetMaterial()->MaterialDomain) == INDEX_NONE)
85   Объявляет — FString ErrorMessage;
86   Вызывает ErrorMessage.Appendf(TEXT("External code '%s' (asset: %s) is only available in the following material domains: "), *Declaration->Name.ToString(), *Context.MaterialInterface->GetOutermost()->GetFName().ToString())
87   Цикл — for (int32 i = 0; i < Declaration->Domains.Num(); ++i)
89     Если (i > 0)
91       Вызывает ErrorMessage.Append(TEXT(", "))
93     Вызывает ErrorMessage.Append(MaterialDomainString(Declaration->Domains[i]))
95   Вызывает Context.Module->AddError(nullptr, MoveTemp(ErrorMessage))
99 Объявляет — ERHIFeatureLevel::Type MinimumFeatureLevel = (ERHIFeatureLevel::Type)Declaration->MinimumFeatureLevel;
100 Если (Context.Module->GetFeatureLevel() < MinimumFeatureLevel)
102   Объявляет — FString FeatureLevelName;
103   Объявляет — FString MinimumFeatureLevelName;
104   Вызывает GetFeatureLevelName(Context.Module->GetFeatureLevel(), FeatureLevelName)
105   Вызывает GetFeatureLevelName(MinimumFeatureLevel, MinimumFeatureLevelName)
107   Вызывает Context.Module->AddError(nullptr, FString::Printf(TEXT("Node %s requires feature level %s.  Current feature level is %s."), *Name.ToString(), *MinimumFeatureLevelName, *FeatureLevelName))
```

<a id="sym-1377127"></a>

## MIR::FExternFromMaterialDecl::AnalyzeInStage

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.cpp, строка 111 · function

```
void MIR::FExternFromMaterialDecl::AnalyzeInStage(FExternAnalysisContext & Context,EStage Stage)
```

AST · строки 111–132

```
113 Если (!Declaration)
115   Завершает вызов без значения
118 Объявляет — const EMaterialShaderFrequency ShaderFrequency = MapToMaterialShaderFrequencyOrAny(Stage);
119 Если ((Declaration->ShaderFrequency & ShaderFrequency) == EMaterialShaderFrequency::None)
121   Вызывает Context.Module->AddError(nullptr, FString::Printf(TEXT("External code declaration '%s' is not valid in the %s stage."), *Name.ToString(), LexToString(Stage)))
122   Завершает вызов без значения
125 Перебор — for (const FMaterialExternalCodeEnvironmentDefine& EnvironmentDefine : Declaration->EnvironmentDefines)
127   Если ((int32)(EnvironmentDefine.ShaderFrequency & ShaderFrequency) != 0)
129     Вызывает Context.Module->AddEnvironmentDefine(EnvironmentDefine.Name)
```

<a id="sym-1377128"></a>

## MIR::FExternFromMaterialDecl::ToHLSL

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.cpp, строка 134 · function

```
void MIR::FExternFromMaterialDecl::ToHLSL(FExternPrinterHLSL & Printer) const
```

AST · строки 134–143

```
136 Вызывает check(Declaration)
137 Выбор ветви — switch (Printer.Differential)
139   Ветка EExternDifferential::None
139     Операция — Printer << *Declaration->Definition
139     Выходит из ближайшего цикла или switch — break;
140   Ветка EExternDifferential::ScreenSpaceX
140     Операция — Printer << *Declaration->DefinitionDDX
140     Выходит из ближайшего цикла или switch — break;
141   Ветка EExternDifferential::ScreenSpaceY
141     Операция — Printer << *Declaration->DefinitionDDY
141     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1377129"></a>

## MIR::FExternFromMaterialDecl::EmitDebugInfo

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.cpp, строка 145 · function

```
void MIR::FExternFromMaterialDecl::EmitDebugInfo(FString & Out) const
```

AST · строки 145–148

```
147 Вызывает Out.Appendf(TEXT("Name=\"%s\""), *Name.ToString())
```

<a id="sym-1377130"></a>

## MIR::FExternFromMaterialDecl::CopyTo

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.cpp, строка 150 · function

```
void MIR::FExternFromMaterialDecl::CopyTo(FExternFromMaterialDecl & Other) const
```

AST · строки 150–154

```
152 Записывает в Other.Name значение Name
153 Записывает в Other.Declaration значение Declaration
```

<a id="sym-1377131"></a>

## MIR::FExternFromInlineDecl::GetInfo

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.cpp, строка 160 · function

```
MIR::FExternInfo MIR::FExternFromInlineDecl::GetInfo() const
```

AST · строки 160–178

```
162 Вызывает check((Decl->CodeHLSLDDX && Decl->CodeHLSLDDY) || (!Decl->CodeHLSLDDX && !Decl->CodeHLSLDDY))
165 Объявляет — EExternFlags Flags = Decl->Flags;
166 Если (!Decl->CodeHLSLDDX && (Flags & MIR::EExternFlags::NoDifferentials) == MIR::EExternFlags::None)
168   Обновляет Flags операцией |= с MIR::EExternFlags::ZeroDifferentials
171 Возвращает { .Name = TEXT("ExternFromInlineDecl"), .Type = Decl->Type, .DifferentialType = Decl->DifferentialType, .Flags = Flags, }
```

<a id="sym-1377132"></a>

## MIR::FExternFromInlineDecl::Analyze

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.cpp, строка 180 · function

```
void MIR::FExternFromInlineDecl::Analyze(FExternAnalysisContext & Context)
```

AST · строки 180–202

```
183 Объявляет — const EMaterialDomain Domain = Context.MaterialInterface->GetMaterial()->MaterialDomain;
184 Если ((Decl->MaterialDomainMask & (1 << (uint32)Domain)) == 0)
186   Вызывает Context.Module->AddError(nullptr, FString::Printf(TEXT("Inline HLSL instruction does not support material domain '%s'."), *MaterialDomainString(Domain)))
190 Если (Context.Module->GetFeatureLevel() < (ERHIFeatureLevel::Type)Decl->MinimumFeatureLevel)
192   Объявляет — FString FeatureLevelName;
193   Объявляет — FString MinimumFeatureLevelName;
194   Вызывает GetFeatureLevelName(Context.Module->GetFeatureLevel(), FeatureLevelName)
195   Вызывает GetFeatureLevelName((ERHIFeatureLevel::Type)Decl->MinimumFeatureLevel, MinimumFeatureLevelName)
197   Вызывает Context.Module->AddError(nullptr, FString::Printf(TEXT("Inline HLSL instruction requires feature level %s. Current feature level is %s."), *MinimumFeatureLevelName, *FeatureLevelName))
201 Вызывает Context.AddGraphProperties(Decl->GraphProperties)
```

<a id="sym-1377133"></a>

## MIR::FExternFromInlineDecl::AnalyzeInStage

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.cpp, строка 204 · function

```
void MIR::FExternFromInlineDecl::AnalyzeInStage(FExternAnalysisContext & Context,EStage Stage)
```

AST · строки 204–210

```
206 Если (!IsStageInMask(Stage, Decl->AllowedStages))
208   Вызывает Context.Module->AddError(nullptr, FString::Printf(TEXT("Inline HLSL instruction not valid in the %s stage."), LexToString(Stage)))
```

<a id="sym-1377134"></a>

## MIR::FExternFromInlineDecl::ToHLSL

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.cpp, строка 212 · function

```
void MIR::FExternFromInlineDecl::ToHLSL(FExternPrinterHLSL & Printer) const
```

AST · строки 212–220

```
214 Выбор ветви — switch (Printer.Differential)
216   Ветка EExternDifferential::None
216     Операция — Printer << Decl->CodeHLSL
216     Выходит из ближайшего цикла или switch — break;
217   Ветка EExternDifferential::ScreenSpaceX
217     Вызывает check(Decl->CodeHLSLDDX)
217     Операция — Printer << Decl->CodeHLSLDDX
217     Выходит из ближайшего цикла или switch — break;
218   Ветка EExternDifferential::ScreenSpaceY
218     Вызывает check(Decl->CodeHLSLDDY)
218     Операция — Printer << Decl->CodeHLSLDDY
218     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1377135"></a>

## MIR::ToType

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.cpp, строка 226 · function

```
MIR::FType MIR::ToType(EExternSimpleType Id)
```

AST · строки 226–255

```
228 Выбор ветви — switch (Id)
230   Ветка EExternSimpleType::Bool1
230     Возвращает MIR::FType::MakePrimitive(EScalarKind::Boolean, 1, 1)
231   Ветка EExternSimpleType::Bool2
231     Возвращает MIR::FType::MakePrimitive(EScalarKind::Boolean, 1, 2)
232   Ветка EExternSimpleType::Bool3
232     Возвращает MIR::FType::MakePrimitive(EScalarKind::Boolean, 1, 3)
233   Ветка EExternSimpleType::Bool4
233     Возвращает MIR::FType::MakePrimitive(EScalarKind::Boolean, 1, 4)
234   Ветка EExternSimpleType::Int1
234     Возвращает MIR::FType::MakePrimitive(EScalarKind::Integer, 1, 1)
235   Ветка EExternSimpleType::Int2
235     Возвращает MIR::FType::MakePrimitive(EScalarKind::Integer, 1, 2)
236   Ветка EExternSimpleType::Int3
236     Возвращает MIR::FType::MakePrimitive(EScalarKind::Integer, 1, 3)
237   Ветка EExternSimpleType::Int4
237     Возвращает MIR::FType::MakePrimitive(EScalarKind::Integer, 1, 4)
238   Ветка EExternSimpleType::Int3x3
238     Возвращает MIR::FType::MakePrimitive(EScalarKind::Integer, 3, 3)
239   Ветка EExternSimpleType::Int4x4
239     Возвращает MIR::FType::MakePrimitive(EScalarKind::Integer, 4, 4)
240   Ветка EExternSimpleType::Float1
240     Возвращает MIR::FType::MakePrimitive(EScalarKind::Float, 1, 1)
241   Ветка EExternSimpleType::Float2
241     Возвращает MIR::FType::MakePrimitive(EScalarKind::Float, 1, 2)
242   Ветка EExternSimpleType::Float3
242     Возвращает MIR::FType::MakePrimitive(EScalarKind::Float, 1, 3)
243   Ветка EExternSimpleType::Float4
243     Возвращает MIR::FType::MakePrimitive(EScalarKind::Float, 1, 4)
244   Ветка EExternSimpleType::Float3x3
244     Возвращает MIR::FType::MakePrimitive(EScalarKind::Float, 3, 3)
245   Ветка EExternSimpleType::Float4x4
245     Возвращает MIR::FType::MakePrimitive(EScalarKind::Float, 4, 4)
246   Ветка EExternSimpleType::Double1
246     Возвращает MIR::FType::MakePrimitive(EScalarKind::Double, 1, 1)
247   Ветка EExternSimpleType::Double2
247     Возвращает MIR::FType::MakePrimitive(EScalarKind::Double, 1, 2)
248   Ветка EExternSimpleType::Double3
248     Возвращает MIR::FType::MakePrimitive(EScalarKind::Double, 1, 3)
249   Ветка EExternSimpleType::Double4
249     Возвращает MIR::FType::MakePrimitive(EScalarKind::Double, 1, 4)
250   Ветка EExternSimpleType::Double3x3
250     Возвращает MIR::FType::MakePrimitive(EScalarKind::Double, 3, 3)
251   Ветка EExternSimpleType::Double4x4
251     Возвращает MIR::FType::MakePrimitive(EScalarKind::Double, 4, 4)
252   Ветка EExternSimpleType::SubstrateData
252     Возвращает MIR::FType::MakeSubstrateData()
253   Ветка default
253     Вызывает UE_MIR_UNREACHABLE()
```

<a id="sym-1377136"></a>

## MIR::FExternSimpleHLSL::GetInfo

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.cpp, строка 257 · function

```
MIR::FExternInfo MIR::FExternSimpleHLSL::GetInfo() const
```

AST · строки 257–265

```
259 Возвращает { .Name = TEXT("ExternSimpleHLSL"), .Type = ToType(Type), .Flags = MIR::EExternFlags::Inline | MIR::EExternFlags::ZeroDifferentials, }
```

<a id="sym-1377137"></a>

## MIR::FExternSimpleHLSL::ToHLSL

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.cpp, строка 267 · function

```
void MIR::FExternSimpleHLSL::ToHLSL(MIR::FExternPrinterHLSL & Printer) const
```

AST · строки 267–270

```
269 Операция — Printer << CodeHLSL
```

<a id="sym-1377138"></a>

## MIR::FExternSimpleHLSL::EmitDebugInfo

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.cpp, строка 272 · function

```
void MIR::FExternSimpleHLSL::EmitDebugInfo(FString & Out) const
```

AST · строки 272–275

```
274 Вызывает Out.Appendf(TEXT("Code=\"%s\""), CodeHLSL)
```

<a id="sym-1377139"></a>

## MIR::FExternSimpleHLSL::CopyTo

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.cpp, строка 277 · function

```
void MIR::FExternSimpleHLSL::CopyTo(FExternSimpleHLSL & Other) const
```

AST · строки 277–281

```
279 Записывает в Other.CodeHLSL значение CodeHLSL
280 Записывает в Other.Type значение Type
```

<a id="sym-1377140"></a>

## MIR::FExternPrinterHLSL::operator <<

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.cpp, строка 287 · function

```
FExternPrinterHLSL & MIR::FExternPrinterHLSL::operator <<(const TCHAR * String)
```

Границы Ctags · строки 287–351

```
289 Объявляет — const TCHAR* Ch = String;
290 Цикл с условием — while (*Ch)
292   Если (*Ch == TEXT('$'))
294     Операция — ++Ch
295     Объявляет — int32 ArgIndex = 0;
296     Объявляет — bool bHasDigits = false;
297     Цикл с условием — while (FChar::IsDigit(*Ch))
299       Записывает в bHasDigits значение true
300       Объявляет — const int32 Digit = *Ch - TEXT('0');
301       Записывает в ArgIndex значение ArgIndex * 10 + Digit
302       Операция — ++Ch
304     Если (!bHasDigits)
306       Вызывает UE_LOGF(LogMaterial, Error, "Dangling $ argument found in HLSL template string of MIR extern instruction during translation. Parsed string: %ls", String)
307       Возвращает *this
309     Если (!Arguments.IsValidIndex(ArgIndex))
311       Вызывает UE_LOGF(LogMaterial, Error, "Argument index %d out of bounds argument found in HLSL template string of MIR extern instruction during translation. Parsed string: %ls", ArgIndex, String)
312       Возвращает *this
314     Операция — *this << Arguments[ArgIndex]
315     Переходит к следующей итерации — continue;
317   Иначе
317     Если (*Ch == TEXT('<'))
319       Если (FCString::Strncmp(Ch, TEXT("<PREV>"), 6) == 0)
321         Если (bIsPreviousFrame)
323           Вызывает Buffer.Append(TEXTVIEW("Prev"))
325         Обновляет Ch операцией += с 6
326         Переходит к следующей итерации — continue;
328       Иначе
328         Если (FCString::Strncmp(Ch, TEXT("<PREVFRAME>"), 11) == 0)
330           Если (bIsPreviousFrame)
332             Вызывает Buffer.Append(TEXTVIEW("PrevFrame"))
334           Обновляет Ch операцией += с 11
335           Переходит к следующей итерации — continue;
337         Иначе
337           Если (FCString::Strncmp(Ch, TEXT("<PREVIOUS>"), 10) == 0)
339             Если (bIsPreviousFrame)
341               Вызывает Buffer.Append(TEXTVIEW("Previous"))
343             Обновляет Ch операцией += с 10
344             Переходит к следующей итерации — continue;
347   Вызывает Buffer.AppendChar(*Ch)
348   Операция — ++Ch
350 Возвращает *this
```

<a id="sym-1377141"></a>

## MIR::FExternAnalysisContext::AddGraphProperties

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 37 · prototype

```
void MIR::FExternAnalysisContext::AddGraphProperties(MIR::EGraphProperties GraphProperties)
```

[Разбор связанной реализации](symbols-1378.md#sym-1377121)

Комментарий исходника

```
Adds the given graph properties to the analyzed extern instruction.
```

<a id="sym-1377142"></a>

## MIR::FExternAnalysisContext::CheckStage

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 41 · prototype

```
bool MIR::FExternAnalysisContext::CheckStage(EStage Stage,EStageMask AllowedStages,const TCHAR * DebugName)
```

[Разбор связанной реализации](symbols-1378.md#sym-1377122)

Комментарий исходника

```
Utility function that checks whether the given Stage is within an allowed stages mask.
If not, it adds an error to the module, using DebugName for reference.
```

<a id="sym-1377143"></a>

## MIR::ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 72 · prototype

```
MIR::ENUM_CLASS_FLAGS(EExternFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1377144"></a>

## MIR::FExternFromMaterialDecl::FExternFromMaterialDecl

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 262 · prototype

```
MIR::FExternFromMaterialDecl::FExternFromMaterialDecl(const FMaterialExternalCodeDeclaration * Declaration)
```

[Разбор связанной реализации](symbols-1378.md#sym-1377123)

Комментарий исходника

```
Implementation of the CExternDefinition concept.
```

<a id="sym-1377145"></a>

## MIR::FExternFromMaterialDecl::FExternFromMaterialDecl

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 263 · prototype

```
MIR::FExternFromMaterialDecl::FExternFromMaterialDecl(FName Name)
```

[Разбор связанной реализации](symbols-1378.md#sym-1377124)

<a id="sym-1377146"></a>

## MIR::FExternFromMaterialDecl::GetInfo

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 264 · prototype

```
MIR::FExternInfo MIR::FExternFromMaterialDecl::GetInfo() const
```

[Разбор связанной реализации](symbols-1378.md#sym-1377125)

<a id="sym-1377147"></a>

## MIR::FExternFromMaterialDecl::Analyze

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 265 · prototype

```
void MIR::FExternFromMaterialDecl::Analyze(FExternAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-1378.md#sym-1377126)

<a id="sym-1377148"></a>

## MIR::FExternFromMaterialDecl::AnalyzeInStage

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 266 · prototype

```
void MIR::FExternFromMaterialDecl::AnalyzeInStage(FExternAnalysisContext & Context,EStage Stage)
```

[Разбор связанной реализации](symbols-1378.md#sym-1377127)

<a id="sym-1377149"></a>

## MIR::FExternFromMaterialDecl::ToHLSL

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 267 · prototype

```
void MIR::FExternFromMaterialDecl::ToHLSL(FExternPrinterHLSL & Printer) const
```

[Разбор связанной реализации](symbols-1378.md#sym-1377128)

<a id="sym-1377150"></a>

## MIR::FExternFromMaterialDecl::EmitDebugInfo

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 268 · prototype

```
void MIR::FExternFromMaterialDecl::EmitDebugInfo(FString & Out) const
```

[Разбор связанной реализации](symbols-1378.md#sym-1377129)

<a id="sym-1377151"></a>

## MIR::FExternFromMaterialDecl::CopyTo

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 269 · prototype

```
void MIR::FExternFromMaterialDecl::CopyTo(FExternFromMaterialDecl & Other) const
```

[Разбор связанной реализации](symbols-1378.md#sym-1377130)

<a id="sym-1377152"></a>

## MIR::MakeDomainMask

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 277 · function

```
requires (std::same_as<TMaterialDomains,EMaterialDomain> &&...)uint32 MIR::MakeDomainMask(TMaterialDomains...Domains)
```

AST · строки 277–280

```
279 Возвращает (0u | ... | (1u << static_cast<uint32>(Domains)))
```

<a id="sym-1377153"></a>

## MIR::FExternFromInlineDecl::FExternFromInlineDecl

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 354 · function

```
MIR::FExternFromInlineDecl::FExternFromInlineDecl(const FExternInlineDeclaration * Decl)
```

AST · строки 354–354

```
354 Инициализирует — : Decl{ Decl }
354 Пустое тело функции.
```

<a id="sym-1377154"></a>

## MIR::FExternFromInlineDecl::GetInfo

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 357 · prototype

```
MIR::FExternInfo MIR::FExternFromInlineDecl::GetInfo() const
```

[Разбор связанной реализации](symbols-1378.md#sym-1377131)

Комментарий исходника

```
Implementation of the CExternDefinition concept.
```

<a id="sym-1377155"></a>

## MIR::FExternFromInlineDecl::Analyze

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 358 · prototype

```
void MIR::FExternFromInlineDecl::Analyze(FExternAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-1378.md#sym-1377132)

<a id="sym-1377156"></a>

## MIR::FExternFromInlineDecl::AnalyzeInStage

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 359 · prototype

```
void MIR::FExternFromInlineDecl::AnalyzeInStage(FExternAnalysisContext & Context,EStage Stage)
```

[Разбор связанной реализации](symbols-1378.md#sym-1377133)

<a id="sym-1377157"></a>

## MIR::FExternFromInlineDecl::ToHLSL

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 360 · prototype

```
void MIR::FExternFromInlineDecl::ToHLSL(FExternPrinterHLSL & Printer) const
```

[Разбор связанной реализации](symbols-1378.md#sym-1377134)

<a id="sym-1377158"></a>

## MIR::FExternSimpleHLSL::FExternSimpleHLSL

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 410 · function

```
MIR::FExternSimpleHLSL::FExternSimpleHLSL(EExternSimpleType Type,const TCHAR * CodeHLSL)
```

AST · строки 410–413

```
411 Инициализирует — : CodeHLSL{ CodeHLSL } , Type{ Type }
413 Пустое тело функции.
```

<a id="sym-1377159"></a>

## MIR::FExternSimpleHLSL::GetInfo

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 416 · prototype

```
MIR::FExternInfo MIR::FExternSimpleHLSL::GetInfo() const
```

[Разбор связанной реализации](symbols-1378.md#sym-1377136)

Комментарий исходника

```
Implementation of the CExternDefinition concept.
```

<a id="sym-1377160"></a>

## MIR::FExternSimpleHLSL::ToHLSL

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 417 · prototype

```
void MIR::FExternSimpleHLSL::ToHLSL(MIR::FExternPrinterHLSL & Printer) const
```

[Разбор связанной реализации](symbols-1378.md#sym-1377137)

<a id="sym-1377161"></a>

## MIR::FExternSimpleHLSL::EmitDebugInfo

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 418 · prototype

```
void MIR::FExternSimpleHLSL::EmitDebugInfo(FString & Out) const
```

[Разбор связанной реализации](symbols-1378.md#sym-1377138)

<a id="sym-1377162"></a>

## MIR::FExternSimpleHLSL::CopyTo

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 419 · prototype

```
void MIR::FExternSimpleHLSL::CopyTo(FExternSimpleHLSL & Other) const
```

[Разбор связанной реализации](symbols-1378.md#sym-1377139)

<a id="sym-1377163"></a>

## MIR::FExternPrinterHLSL::IsNotDifferential

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 465 · function

```
bool MIR::FExternPrinterHLSL::IsNotDifferential() const
```

Результат определяет оператор == для левого операнда Differential и правого операнда EExternDifferential::None.

AST · строки 465–465

```
465 Возвращает Differential == EExternDifferential::None
```

<a id="sym-1377164"></a>

## MIR::FExternPrinterHLSL::IsDifferential

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 466 · function

```
bool MIR::FExternPrinterHLSL::IsDifferential() const
```

Результат определяет оператор != для левого операнда Differential и правого операнда EExternDifferential::None.

AST · строки 466–466

```
466 Возвращает Differential != EExternDifferential::None
```

<a id="sym-1377165"></a>

## MIR::FExternPrinterHLSL::Arg

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 469 · function

```
const MIR::FValue * MIR::FExternPrinterHLSL::Arg(int32 Index) const
```

Возвращает результат индексирования Arguments значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Arguments.

AST · строки 469–472

```
471 Возвращает Arguments[Index]
```

<a id="sym-1377166"></a>

## MIR::FExternPrinterHLSL::operator <<

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 474 · function

```
FExternPrinterHLSL & MIR::FExternPrinterHLSL::operator <<(TCHAR Char)
```

Границы Ctags · строки 474–478

```
476 Вызывает Buffer.AppendChar(Char)
477 Возвращает *this
```

<a id="sym-1377167"></a>

## MIR::FExternPrinterHLSL::operator <<

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 480 · function

```
FExternPrinterHLSL & MIR::FExternPrinterHLSL::operator <<(int32 Value)
```

Границы Ctags · строки 480–484

```
482 Вызывает Buffer.AppendInt(Value)
483 Возвращает *this
```

<a id="sym-1377168"></a>

## MIR::FExternPrinterHLSL::operator <<

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 486 · function

```
FExternPrinterHLSL & MIR::FExternPrinterHLSL::operator <<(uint32 Value)
```

Границы Ctags · строки 486–490

```
488 Вызывает Buffer.Appendf(TEXT("%u"), Value)
489 Возвращает *this
```

<a id="sym-1377169"></a>

## MIR::FExternPrinterHLSL::operator <<

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 492 · function

```
FExternPrinterHLSL & MIR::FExternPrinterHLSL::operator <<(float Value)
```

Границы Ctags · строки 492–496

```
494 Вызывает Buffer.Appendf(TEXT("%f"), Value)
495 Возвращает *this
```

<a id="sym-1377170"></a>

## MIR::FExternPrinterHLSL::operator <<

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 498 · function

```
FExternPrinterHLSL & MIR::FExternPrinterHLSL::operator <<(EExternTag_Prev)
```

Границы Ctags · строки 498–505

```
500 Если (bIsPreviousFrame)
502   Вызывает Buffer.Append(TEXTVIEW("Prev"))
504 Возвращает *this
```

<a id="sym-1377171"></a>

## MIR::FExternPrinterHLSL::operator <<

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 507 · function

```
FExternPrinterHLSL & MIR::FExternPrinterHLSL::operator <<(EExternTag_DD)
```

Границы Ctags · строки 507–518

```
509 Если (Differential == EExternDifferential::ScreenSpaceX)
511   Вызывает Buffer.Append(TEXTVIEW("DDX"))
513 Иначе
513   Если (Differential == EExternDifferential::ScreenSpaceY)
515     Вызывает Buffer.Append(TEXTVIEW("DDY"))
517 Возвращает *this
```

<a id="sym-1377172"></a>

## MIR::FExternPrinterHLSL::operator <<

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 520 · function

```
FExternPrinterHLSL & MIR::FExternPrinterHLSL::operator <<(FExternTag_IfDifferential Tag)
```

Границы Ctags · строки 520–527

```
522 Если (Differential != EExternDifferential::None)
524   Вызывает Buffer.Append(Tag.Chunk)
526 Возвращает *this
```

<a id="sym-1377173"></a>

## MIR::FExternPrinterHLSL::operator <<

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 529 · function

```
FExternPrinterHLSL & MIR::FExternPrinterHLSL::operator <<(const MIR::FValue * Value)
```

Границы Ctags · строки 529–534

```
531 Вызывает checkf(LowerValueFunction, TEXT("No HLSL generator was provided to this printer instance."))
532 Вызывает LowerValueFunction(Value, LowerValueUserData)
533 Возвращает *this
```

<a id="sym-1377174"></a>

## MIR::FExternPrinterHLSL::operator <<

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 536 · function

```
FExternPrinterHLSL & MIR::FExternPrinterHLSL::operator <<(FStringView String)
```

Границы Ctags · строки 536–539

```
538 Возвращает operator<<(String.GetData())
```

<a id="sym-1377175"></a>

## MIR::FExternPrinterHLSL::operator <<

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 541 · prototype

```
FExternPrinterHLSL & MIR::FExternPrinterHLSL::operator <<(const TCHAR * String)
```

[Разбор связанной реализации](symbols-1378.md#sym-1377140)

<a id="sym-1377176"></a>

## MIR::FExternPrinterHLSL::Appendf

Source/Runtime/Engine/Public/Materials/MaterialIRExtern.h, строка 544 · function

```
FExternPrinterHLSL & MIR::FExternPrinterHLSL::Appendf(UE::Core::TCheckedFormatString<TCHAR,Types...> Fmt,Types...Args)
```

Границы Ctags · строки 544–548

```
546 Вызывает Buffer.Appendf(Fmt, Args...)
547 Возвращает *this
```

<a id="sym-1377177"></a>

## FMaterialIRModule::FMaterialIRModule

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 92 · prototype

```
FMaterialIRModule::FMaterialIRModule()
```

[Разбор связанной реализации](symbols-1337.md#sym-1336729)

<a id="sym-1377178"></a>

## FMaterialIRModule::~FMaterialIRModule

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 93 · prototype

```
FMaterialIRModule::~FMaterialIRModule()
```

[Разбор связанной реализации](symbols-1337.md#sym-1336730)

<a id="sym-1377179"></a>

## FMaterialIRModule::Empty

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 96 · prototype

```
void FMaterialIRModule::Empty()
```

[Разбор связанной реализации](symbols-1337.md#sym-1336731)

Комментарий исходника

```
Clears the module, releasing all stored data.
```

<a id="sym-1377180"></a>

## FMaterialIRModule::GetShaderPlatform

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 99 · function

```
EShaderPlatform FMaterialIRModule::GetShaderPlatform() const
```

AST · строки 99–99

```
99 Возвращает ShaderPlatform
```

<a id="sym-1377181"></a>

## FMaterialIRModule::GetTargetPlatform

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 102 · function

```
const ITargetPlatform * FMaterialIRModule::GetTargetPlatform() const
```

AST · строки 102–102

```
102 Возвращает TargetPlatform
```

<a id="sym-1377182"></a>

## FMaterialIRModule::GetFeatureLevel

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 105 · function

```
ERHIFeatureLevel::Type FMaterialIRModule::GetFeatureLevel() const
```

AST · строки 105–105

```
105 Возвращает FeatureLevel
```

<a id="sym-1377183"></a>

## FMaterialIRModule::GetQualityLevel

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 108 · function

```
EMaterialQualityLevel::Type FMaterialIRModule::GetQualityLevel() const
```

AST · строки 108–108

```
108 Возвращает QualityLevel
```

<a id="sym-1377184"></a>

## FMaterialIRModule::GetBlendMode

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 111 · function

```
EBlendMode FMaterialIRModule::GetBlendMode() const
```

AST · строки 111–111

```
111 Возвращает BlendMode
```

<a id="sym-1377185"></a>

## FMaterialIRModule::GetCompilationOutput

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 114 · function

```
const FMaterialCompilationOutput & FMaterialIRModule::GetCompilationOutput() const
```

Границы Ctags · строки 114–114

```
114 Возвращает CompilationOutput
```

<a id="sym-1377186"></a>

## FMaterialIRModule::GetCompilationOutput

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 115 · function

```
FMaterialCompilationOutput & FMaterialIRModule::GetCompilationOutput()
```

Границы Ctags · строки 115–115

```
115 Возвращает CompilationOutput
```

<a id="sym-1377187"></a>

## FMaterialIRModule::AddEntryPoint

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 118 · prototype

```
int32 FMaterialIRModule::AddEntryPoint(FStringView Name,MIR::EStage Stage,int32 NumOutputsHint=0)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336732)

Комментарий исходника

```
Adds a new entry point with specified name, stage and optionally the expected number of evaluated output values hint.
```

<a id="sym-1377188"></a>

## FMaterialIRModule::GetNumEntryPoints

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 121 · function

```
int32 FMaterialIRModule::GetNumEntryPoints() const
```

Возвращает результат EntryPoints.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–121

```
121 Возвращает EntryPoints.Num()
```

<a id="sym-1377189"></a>

## FMaterialIRModule::GetEntryPoint

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 124 · function

```
FEntryPoint & FMaterialIRModule::GetEntryPoint(int32 Index)
```

Возвращает результат индексирования EntryPoints значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа EntryPoints.

Границы Ctags · строки 124–124

```
124 Возвращает EntryPoints[Index]
```

<a id="sym-1377190"></a>

## FMaterialIRModule::GetEntryPoint

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 125 · function

```
const FEntryPoint & FMaterialIRModule::GetEntryPoint(int32 Index) const
```

Возвращает результат индексирования EntryPoints значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа EntryPoints.

Границы Ctags · строки 125–125

```
125 Возвращает EntryPoints[Index]
```

<a id="sym-1377191"></a>

## FMaterialIRModule::AddValue

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 128 · function

```
void FMaterialIRModule::AddValue(MIR::FValue * Value)
```

Передаёт управление Values.Add с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 128–128

```
128 Вызывает Values.Add(Value)
```

<a id="sym-1377192"></a>

## FMaterialIRModule::SetPropertyValue

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 131 · function

```
void FMaterialIRModule::SetPropertyValue(EMaterialProperty Property,MIR::FValue * Value)
```

AST · строки 131–131

```
131 Вызывает check(Property < MP_MaterialAttributes)
131 Записывает в PropertyValues[Property] значение Value
```

<a id="sym-1377193"></a>

## FMaterialIRModule::AddCustomOutput

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 134 · function

```
void FMaterialIRModule::AddCustomOutput(const MIR::FSetMaterialOutput * Instr)
```

Передаёт управление CustomOutputs.Push с аргументами Instr. Сам вызов записан как отдельная инструкция.

AST · строки 134–134

```
134 Вызывает CustomOutputs.Push(Instr)
```

<a id="sym-1377194"></a>

## FMaterialIRModule::GetCustomOutputs

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 137 · function

```
TConstArrayView<const MIR::FSetMaterialOutput * > FMaterialIRModule::GetCustomOutputs() const
```

AST · строки 137–137

```
137 Возвращает CustomOutputs
```

<a id="sym-1377195"></a>

## FMaterialIRModule::BeginCustomOutputGroup

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 140 · prototype

```
void FMaterialIRModule::BeginCustomOutputGroup(FStringView Name,int32 NumOutputs)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336733)

<a id="sym-1377196"></a>

## FMaterialIRModule::GetCustomOutputGroups

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 143 · function

```
TConstArrayView<FCustomOutputGroup> FMaterialIRModule::GetCustomOutputGroups() const
```

AST · строки 143–143

```
143 Возвращает CustomOutputGroups
```

<a id="sym-1377197"></a>

## FMaterialIRModule::GetPropertyValue

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 146 · function

```
const MIR::FValue * FMaterialIRModule::GetPropertyValue(EMaterialProperty Property) const
```

Возвращает результат индексирования PropertyValues значением Property. Проверка допустимости индекса внутри оператора [] зависит от типа PropertyValues.

AST · строки 146–146

```
146 Возвращает PropertyValues[Property]
```

<a id="sym-1377198"></a>

## FMaterialIRModule::GetEnvironmentDefines

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 149 · function

```
const TSet<FName> & FMaterialIRModule::GetEnvironmentDefines() const
```

Границы Ctags · строки 149–149

```
149 Возвращает EnvironmentDefines
```

<a id="sym-1377199"></a>

## FMaterialIRModule::AddEnvironmentDefine

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 152 · function

```
void FMaterialIRModule::AddEnvironmentDefine(FName Name)
```

Передаёт управление EnvironmentDefines.Add с аргументами Name. Сам вызов записан как отдельная инструкция.

AST · строки 152–152

```
152 Вызывает EnvironmentDefines.Add(Name)
```

<a id="sym-1377200"></a>

## FMaterialIRModule::GetIntegerEnvironmentDefines

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 155 · function

```
TConstArrayView<TPair<FName,int32>> FMaterialIRModule::GetIntegerEnvironmentDefines() const
```

AST · строки 155–155

```
155 Возвращает IntegerEnvironmentDefines
```

<a id="sym-1377201"></a>

## FMaterialIRModule::AddIntegerEnvironmentDefine

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 158 · function

```
void FMaterialIRModule::AddIntegerEnvironmentDefine(FName Name,int32 Value)
```

Передаёт управление IntegerEnvironmentDefines.Emplace с аргументами Name, Value. Сам вызов записан как отдельная инструкция.

AST · строки 158–158

```
158 Вызывает IntegerEnvironmentDefines.Emplace(Name, Value)
```

<a id="sym-1377202"></a>

## FMaterialIRModule::GetStatistics

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 161 · function

```
const FStatistics & FMaterialIRModule::GetStatistics() const
```

Границы Ctags · строки 161–161

```
161 Возвращает Statistics
```

<a id="sym-1377203"></a>

## FMaterialIRModule::GetStatistics

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 164 · function

```
FStatistics & FMaterialIRModule::GetStatistics()
```

Границы Ctags · строки 164–164

```
164 Возвращает Statistics
```

<a id="sym-1377204"></a>

## FMaterialIRModule::GetParameterInfo

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 167 · function

```
const FMaterialParameterInfo & FMaterialIRModule::GetParameterInfo(uint32 ParameterId) const
```

Границы Ctags · строки 167–167

```
167 Возвращает ParameterIdToData[ParameterId].Key
```

<a id="sym-1377205"></a>

## FMaterialIRModule::GetParameterMetadata

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 170 · function

```
const FMaterialParameterMetadata & FMaterialIRModule::GetParameterMetadata(uint32 ParameterId) const
```

Границы Ctags · строки 170–170

```
170 Возвращает ParameterIdToData[ParameterId].Value
```

<a id="sym-1377206"></a>

## FMaterialIRModule::FindOrAddParameterCollection

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 173 · prototype

```
int32 FMaterialIRModule::FindOrAddParameterCollection(UMaterialParameterCollection * ParameterCollection)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336736)

Комментарий исходника

```
Find existing or add a material parameter collection -- may return INDEX_NONE if too many have already been added.
```

<a id="sym-1377207"></a>

## FMaterialIRModule::GetParameterCollections

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 176 · function

```
TConstArrayView<UMaterialParameterCollection * > FMaterialIRModule::GetParameterCollections() const
```

AST · строки 176–176

```
176 Возвращает ParameterCollections
```

<a id="sym-1377208"></a>

## FMaterialIRModule::AddFunctionHLSL

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 179 · prototype

```
void FMaterialIRModule::AddFunctionHLSL(const MIR::FFunctionHLSL * Function)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336737)

Комментарий исходника

```
Adds an HLSL function in the module.
```

<a id="sym-1377209"></a>

## FMaterialIRModule::GetFunctionHLSLs

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 182 · function

```
TConstArrayView<const MIR::FFunctionHLSL * > FMaterialIRModule::GetFunctionHLSLs() const
```

AST · строки 182–182

```
182 Возвращает FunctionHLSLs
```

<a id="sym-1377210"></a>

## FMaterialIRModule::AddShadingModel

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 185 · prototype

```
void FMaterialIRModule::AddShadingModel(EMaterialShadingModel InShadingModel)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336738)

Комментарий исходника

```
Flags a shading model as used by this material.
```

<a id="sym-1377211"></a>

## FMaterialIRModule::GetCompiledShadingModels

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 188 · function

```
FMaterialShadingModelField FMaterialIRModule::GetCompiledShadingModels() const
```

AST · строки 188–188

```
188 Возвращает this->ShadingModelsFromCompilation
```

<a id="sym-1377212"></a>

## FMaterialIRModule::IsMaterialPropertyUsed

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 191 · prototype

```
bool FMaterialIRModule::IsMaterialPropertyUsed(EMaterialProperty InProperty) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336739)

Комментарий исходника

```
Returns true if the given property has a non default value.  Similar to FHLSLMaterialTranslator::IsMaterialPropertyUsed.
```

<a id="sym-1377213"></a>

## FMaterialIRModule::InternString

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 194 · prototype

```
FStringView FMaterialIRModule::InternString(FStringView InString)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336734)

Комментарий исходника

```
Stores a user-defined string and returns a view of it.
```

<a id="sym-1377214"></a>

## FMaterialIRModule::IsValid

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 197 · function

```
bool FMaterialIRModule::IsValid() const
```

Возвращает результат Errors.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает Errors.IsEmpty()
```

<a id="sym-1377215"></a>

## FMaterialIRModule::GetErrors

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 200 · function

```
TArrayView<const FError> FMaterialIRModule::GetErrors() const
```

AST · строки 200–200

```
200 Возвращает Errors
```

<a id="sym-1377216"></a>

## FMaterialIRModule::AddError

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 203 · prototype

```
void FMaterialIRModule::AddError(UMaterialExpression * Source,FString Message)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336735)

Комментарий исходника

```
Reports a translation error.
```

<a id="sym-1377217"></a>

## FMaterialIRModule::Allocate

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 208 · function

```
void * FMaterialIRModule::Allocate(size_t Size,size_t Alignment)
```

Возвращает результат Allocator.Alloc с аргументами Size, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–208

```
208 Возвращает Allocator.Alloc(Size, Alignment)
```

<a id="sym-1377218"></a>

## FMaterialIRModule::AllocateArray

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 214 · function

```
TArrayView<T> FMaterialIRModule::AllocateArray(int32 Count)
```

AST · строки 214–218

```
216 Операция — static_assert(TIsTriviallyCopyAssignable<T>::Value);
217 Возвращает { (T*)Allocate(sizeof(T) * Count, alignof(T)), Count }
```

<a id="sym-1377219"></a>

## FMaterialIRModule::GetSubstrateData

Source/Runtime/Engine/Public/Materials/MaterialIRModule.h, строка 220 · function

```
const FSubstrateData & FMaterialIRModule::GetSubstrateData() const
```

Границы Ctags · строки 220–223

```
222 Возвращает SubstrateData
```

<a id="sym-1377220"></a>

## FMaterialIRModuleBuilder::Build

Source/Runtime/Engine/Public/Materials/MaterialIRModuleBuilder.h, строка 21 · prototype

```
bool FMaterialIRModuleBuilder::Build(FMaterialIRModule * TargetModule)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336778)

<a id="sym-1377221"></a>

## CompositeIsScalar

Source/Runtime/Engine/Public/Materials/MaterialIRPreshader.cpp, строка 10 · function

```
bool CompositeIsScalar(const MIR::FComposite * Composite)
```

AST · строки 10–21

```
12 Объявляет — TConstArrayView<MIR::FValue*> Components = Composite->GetComponents();
13 Цикл — for (int32 ComponentIndex = 1; ComponentIndex < Components.Num(); ComponentIndex++)
15   Если (Components[ComponentIndex] != Components[0])
17     Возвращает false
20 Возвращает true
```

<a id="sym-1377222"></a>

## CompositeIsAlias

Source/Runtime/Engine/Public/Materials/MaterialIRPreshader.cpp, строка 27 · function

```
int32 CompositeIsAlias(MIR::FComposite * Composite,MIR::FValue * & OutAlias)
```

AST · строки 27–56

```
29 Объявляет — TConstArrayView<MIR::FValue*> Components = Composite->GetComponents();
30 Объявляет — int32 FirstSubscript = INDEX_NONE;
31 Объявляет — MIR::FValue* FirstArg = nullptr;
32 Записывает в OutAlias значение nullptr
34 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < Components.Num(); ComponentIndex++)
36   Если (MIR::FSubscript* Subscript = Components[ComponentIndex]->As<MIR::FSubscript>())
38     Если (ComponentIndex == 0)
40       Записывает в FirstSubscript значение Subscript->Index
41       Записывает в FirstArg значение Subscript->Arg
43     Иначе
43       Если (Subscript->Index != FirstSubscript + ComponentIndex || Subscript->Arg != FirstArg)
45         Возвращает INDEX_NONE
48   Иначе
50     Возвращает INDEX_NONE
54 Записывает в OutAlias значение FirstArg
55 Возвращает FirstSubscript
```

<a id="sym-1377223"></a>

## CopyConstant

Source/Runtime/Engine/Public/Materials/MaterialIRPreshader.cpp, строка 59 · function

```
void CopyConstant(const MIR::FConstant * Constant,uint32 * OutData)
```

AST · строки 59–69

```
61 Если (Constant->Type.AsPrimitive()->ScalarKind == MIR::EScalarKind::Double)
63   Вызывает FMemory::Memcpy(OutData, &Constant->Integer, 8)
65 Иначе
67   Вызывает FMemory::Memcpy(OutData, &Constant->Integer, 4)
```

<a id="sym-1377224"></a>

## UnpackConstantValue

Source/Runtime/Engine/Public/Materials/MaterialIRPreshader.cpp, строка 73 · function

```
bool UnpackConstantValue(const MIR::FValue * Value,TArray<uint32,TFixedAllocator<8>> & OutData)
```

AST · строки 73–118

```
75 Объявляет — int32 WordsPerComponent = Value->Type.AsPrimitive()->ScalarKind == MIR::EScalarKind::Double ? 2 : 1;
77 Если (const MIR::FConstant* Constant = Value->As<MIR::FConstant>())
79   Вызывает OutData.SetNumUninitialized(WordsPerComponent)
80   Вызывает CopyConstant(Constant, OutData.GetData())
81   Возвращает true
83 Иначе
83   Если (const MIR::FComposite* Composite = Value->As<MIR::FComposite>())
85     Объявляет — TConstArrayView<MIR::FValue*> Components = Composite->GetComponents();
87     Если (CompositeIsScalar(Composite))
92       Вызывает OutData.SetNumZeroed(WordsPerComponent)
93       Если ((Constant = Components[0]->As<MIR::FConstant>()))
95         Вызывает CopyConstant(Constant, OutData.GetData())
97       Возвращает true
99     Иначе
101       Вызывает OutData.SetNumZeroed(Components.Num() * WordsPerComponent)
102       Цикл — for (int32 ComponentIndex = 0; ComponentIndex < Components.Num(); ComponentIndex++)
104         Если ((Constant = Components[ComponentIndex]->As<MIR::FConstant>()))
106           Вызывает CopyConstant(Constant, &OutData[ComponentIndex * WordsPerComponent])
109       Возвращает false
112   Иначе
115     Вызывает OutData.SetNumZeroed(WordsPerComponent)
116     Возвращает true
```

<a id="sym-1377225"></a>

## ExpandScalarConstant

Source/Runtime/Engine/Public/Materials/MaterialIRPreshader.cpp, строка 121 · function

```
void ExpandScalarConstant(int32 NumComponents,TArray<uint32,TFixedAllocator<8>> & InoutData)
```

AST · строки 121–143

```
123 Если (InoutData.Num() == 1)
125   Вызывает InoutData.SetNum(NumComponents)
126   Цикл — for (int32 ComponentIndex = 1; ComponentIndex < NumComponents; ComponentIndex++)
128     Записывает в InoutData[ComponentIndex] значение InoutData[0]
131 Иначе
134   Вызывает check(InoutData.Num() == 2)
136   Вызывает InoutData.SetNum(NumComponents * 2)
137   Цикл — for (int32 ComponentIndex = 1; ComponentIndex < NumComponents; ComponentIndex++)
139     Записывает в InoutData[ComponentIndex * 2 + 0] значение InoutData[0]
140     Записывает в InoutData[ComponentIndex * 2 + 1] значение InoutData[1]
```

<a id="sym-1377226"></a>

## FMaterialIRPreshader::AddValueUse

Source/Runtime/Engine/Public/Materials/MaterialIRPreshader.cpp, строка 145 · function

```
void FMaterialIRPreshader::AddValueUse(const MIR::FValue * Source,const MIR::FValue * Dest)
```

AST · строки 145–177

```
149 Если (!Source || !Source->Analysis_PreshaderOffset)
151   Завершает вызов без значения
155 Вызывает check(Dest->Analysis_PreshaderOffset)
159 Цикл с условием — while (ValueInfos[Source->Analysis_PreshaderOffset].Alias)
161   Записывает в Source значение ValueInfos[Source->Analysis_PreshaderOffset].Alias
162   Вызывает check(Source->Analysis_PreshaderOffset)
165 Объявляет — FValueInfo& SourceInfo = ValueInfos[Source->Analysis_PreshaderOffset];
166 Объявляет — FValueInfo& DestInfo = ValueInfos[Dest->Analysis_PreshaderOffset];
169 Вызывает DestInfo.Uses.AddUnique(Source->Analysis_PreshaderOffset)
171 Если (!SourceInfo.FirstUsedBy)
173   Записывает в SourceInfo.FirstUsedBy значение Dest->Analysis_PreshaderOffset
175 Записывает в SourceInfo.LastUsedBy значение Dest->Analysis_PreshaderOffset
176 Операция — SourceInfo.UsedByCount++
```

<a id="sym-1377227"></a>

## FMaterialIRPreshader::EmitComposite

Source/Runtime/Engine/Public/Materials/MaterialIRPreshader.cpp, строка 180 · function

```
void FMaterialIRPreshader::EmitComposite(MIR::FComposite * Composite)
```

AST · строки 180–275

```
182 Объявляет — int32 PreshaderIndex = AddValueInfo(Composite);
184 Объявляет — MIR::FPrimitive PrimitiveType = *Composite->Type.AsPrimitive();
185 Объявляет — EPreshader2Type Preshader2Type = ToPreshader2Type(PrimitiveType.ScalarKind);
187 Объявляет — TConstArrayView<MIR::FValue*> Components = Composite->GetComponents();
188 Объявляет — int32 FirstConstantIndex = INDEX_NONE;
189 Объявляет — int32 LastConstantIndex = INDEX_NONE;
191 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < Components.Num(); ComponentIndex++)
193   Если (Components[ComponentIndex]->IsA(MIR::VK_Constant))
195     Если (FirstConstantIndex == INDEX_NONE)
197       Записывает в FirstConstantIndex значение ComponentIndex
199     Записывает в LastConstantIndex значение ComponentIndex
203 Если (FirstConstantIndex != INDEX_NONE)
205   Объявляет — TArray<uint32, TFixedAllocator<8>> ConstantData;
206   Объявляет — bool bIsScalar = UnpackConstantValue(Composite, ConstantData);
209   Если (bIsScalar)
211     Вызывает ExpandScalarConstant(Components.Num(), ConstantData)
214   Если (FirstConstantIndex == 0)
216     Вызывает UE::Preshader2::EmitConstantOp(Data, Preshader2Type, LastConstantIndex - FirstConstantIndex + 1, PreshaderIndex, &ConstantData[0])
218   Иначе
222     Объявляет — int32 AliasIndex = ValueInfos.AddDefaulted();
223     Объявляет — FMaterialIRPreshader::FValueInfo& AliasInfo = ValueInfos[AliasIndex];
224     Записывает в AliasInfo.Alias значение Composite
225     Записывает в AliasInfo.AliasOffset значение FirstConstantIndex
227     Вызывает UE::Preshader2::EmitConstantOp(Data, Preshader2Type, LastConstantIndex - FirstConstantIndex + 1, AliasIndex, &ConstantData[FirstConstantIndex * (Preshader2Type == EPreshader2Type::Double ? 2 : 1)])
235 Объявляет — TArray<uint16, TFixedAllocator<4>> SourceRegisters;
236 Объявляет — TArray<uint8, TFixedAllocator<4>> SourceComponents;
237 Объявляет — int32 ComponentStart = 0;
239 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < Components.Num(); ComponentIndex++)
241   Если (Components[ComponentIndex]->Analysis_PreshaderOffset)
243     Вызывает AddValueUse(Components[ComponentIndex], Composite)
246     Если (SourceRegisters.IsEmpty())
248       Записывает в ComponentStart значение ComponentIndex
251     Объявляет — FMaterialIRPreshader::FValueInfo& ComponentInfo = ValueInfos[Components[ComponentIndex]->Analysis_PreshaderOffset];
252     Если (ComponentInfo.Alias)
254       Вызывает SourceRegisters.Add(ComponentInfo.Alias->Analysis_PreshaderOffset)
255       Вызывает SourceComponents.Add(ComponentInfo.AliasOffset)
257     Иначе
259       Вызывает SourceRegisters.Add(ComponentInfo.Value->Analysis_PreshaderOffset)
260       Вызывает SourceComponents.Add(0)
265   Если (ComponentIndex == Components.Num() - 1 || !Components[ComponentIndex]->Analysis_PreshaderOffset)
267     Если (!SourceRegisters.IsEmpty())
269       Вызывает UE::Preshader2::EmitMoveOpForFixup(Data, Preshader2Type, Composite->Analysis_PreshaderOffset, ComponentStart, SourceRegisters, SourceComponents)
270       Вызывает SourceRegisters.Empty()
271       Вызывает SourceComponents.Empty()
```

<a id="sym-1377228"></a>

## FMaterialIRPreshader::EmitConstant

Source/Runtime/Engine/Public/Materials/MaterialIRPreshader.cpp, строка 278 · function

```
MIR::FValue * FMaterialIRPreshader::EmitConstant(const MIR::FValue * SourceConstant,EPreshader2Type Preshader2Type,MIR::FValue * Destination)
```

AST · строки 278–297

```
280 Вызывает check(Destination->Analysis_PreshaderOffset && !SourceConstant->Analysis_PreshaderOffset)
282 Объявляет — int32 NumComponents = Destination->Type.AsPrimitive()->NumComponents();
284 Объявляет — TArray<uint32, TFixedAllocator<8>> SourceData;
285 Объявляет — bool bIsScalar = UnpackConstantValue(SourceConstant, SourceData);
288 Если (bIsScalar)
290   Вызывает ExpandScalarConstant(NumComponents, SourceData)
294 Вызывает UE::Preshader2::EmitConstantOp(Data, Preshader2Type, NumComponents, Destination->Analysis_PreshaderOffset, &SourceData[0])
296 Возвращает Destination
```

<a id="sym-1377229"></a>

## FMaterialIRPreshader::EmitDummyConstant

Source/Runtime/Engine/Public/Materials/MaterialIRPreshader.cpp, строка 304 · function

```
MIR::FValue * FMaterialIRPreshader::EmitDummyConstant(const MIR::FValue * SourceConstant,EPreshader2Type Preshader2Type,int32 NumComponents)
```

AST · строки 304–330

```
306 Объявляет — MIR::FValue* DummyConstant = (MIR::FValue*)FMemStack::Get().Alloc(sizeof(MIR::FValue), alignof(MIR::FValue));
307 Вызывает FMemory::Memzero(DummyConstant, sizeof(MIR::FValue))
309 Записывает в DummyConstant->Type значение MIR::FType::MakeVector(SourceConstant->Type.AsPrimitive()->ScalarKind, NumComponents)
311 Объявляет — int32 PreshaderIndex = AddValueInfo(DummyConstant);
313 Объявляет — TArray<uint32, TFixedAllocator<8>> SourceData;
314 Объявляет — bool bIsScalar = UnpackConstantValue(SourceConstant, SourceData);
318 Вызывает check(bIsScalar || SourceConstant->Type.AsPrimitive()->NumComponents() == NumComponents)
321 Если (bIsScalar)
323   Вызывает ExpandScalarConstant(NumComponents, SourceData)
327 Вызывает UE::Preshader2::EmitConstantOp(Data, Preshader2Type, NumComponents, PreshaderIndex, &SourceData[0])
329 Возвращает DummyConstant
```

<a id="sym-1377230"></a>

## FMaterialIRPreshader::EmitValue

Source/Runtime/Engine/Public/Materials/MaterialIRPreshader.cpp, строка 332 · function

```
void FMaterialIRPreshader::EmitValue(MIR::FValue * Value)
```

AST · строки 332–555

```
336 Если (Value->Analysis_PreshaderOffset)
338   Завершает вызов без значения
341 Если (MIR::FSubscript* Subscript = Value->As<MIR::FSubscript>())
344   Объявляет — FMaterialIRPreshader::FValueInfo& ValueInfo = AddValueInfo_GetRef(Value);
345   Записывает в ValueInfo.Alias значение Subscript->Arg
346   Записывает в ValueInfo.AliasOffset значение Subscript->Index
348 Иначе
348   Если (MIR::FComposite* Composite = Value->As<MIR::FComposite>())
351     Объявляет — MIR::FValue* Alias;
352     Объявляет — int32 AliasOffset = CompositeIsAlias(Composite, Alias);
353     Если (AliasOffset != INDEX_NONE)
355       Объявляет — FMaterialIRPreshader::FValueInfo& ValueInfo = AddValueInfo_GetRef(Value);
356       Записывает в ValueInfo.Alias значение Alias
357       Записывает в ValueInfo.AliasOffset значение AliasOffset
359     Иначе
362       Если (CompositeIsScalar(Composite))
365         Объявляет — FMaterialIRPreshader::FValueInfo& ValueInfo = AddValueInfo_GetRef(Value);
366         Записывает в ValueInfo.Alias значение Composite->GetComponents()[0]
368       Иначе
375   Иначе
375     Если (MIR::FOperator* Operator = Value->As<MIR::FOperator>())
377       Вызывает check(Operator->AArg)
381       Если (!Operator->AArg->Analysis_PreshaderOffset && Operator->AArg->HasSubgraphProperties(MIR::EGraphProperties::HasParameter) && Operator->AArg->IsA(MIR::VK_Composite))
383         Вызывает EmitComposite(Operator->AArg->As<MIR::FComposite>())
385       Если (Operator->BArg && !Operator->BArg->Analysis_PreshaderOffset && Operator->BArg->HasSubgraphProperties(MIR::EGraphProperties::HasParameter) && Operator->BArg->IsA(MIR::VK_Composite))
387         Вызывает EmitComposite(Operator->BArg->As<MIR::FComposite>())
392       Объявляет — MIR::FValue* PreEmittedDotDummyBArg = nullptr;
393       Если (Operator->Op == MIR::BO_Dot && Operator->BArg)
396         Объявляет — MIR::FValue* DotPreshaderArg = nullptr;
397         Объявляет — MIR::FValue* DotConstantArg = nullptr;
398         Если (Operator->AArg->Analysis_PreshaderOffset && !Operator->BArg->Analysis_PreshaderOffset)
400           Записывает в DotPreshaderArg значение Operator->AArg
401           Записывает в DotConstantArg значение Operator->BArg
403         Иначе
403           Если (!Operator->AArg->Analysis_PreshaderOffset && Operator->BArg->Analysis_PreshaderOffset)
406             Записывает в DotPreshaderArg значение Operator->BArg
407             Записывает в DotConstantArg значение Operator->AArg
409         Если (DotConstantArg)
411           Объявляет — EPreshader2Type DotPreshaderType = ToPreshader2Type(Operator->Type.AsPrimitive()->ScalarKind);
412           Записывает в PreEmittedDotDummyBArg значение EmitDummyConstant(DotConstantArg, DotPreshaderType, DotPreshaderArg->Type.AsPrimitive()->NumComponents())
417       Объявляет — int32 PreshaderIndex = AddValueInfo(Value);
418       Объявляет — FMaterialIRPreshader::FValueInfo& ValueInfo = ValueInfos[PreshaderIndex];
420       Объявляет — MIR::FPrimitive PrimitiveType = *Operator->Type.AsPrimitive();
421       Объявляет — EPreshader2Type Preshader2Type = ToPreshader2Type(PrimitiveType.ScalarKind);
423       Вызывает AddValueUse(Operator->AArg, Value)
424       Вызывает AddValueUse(Operator->BArg, Value)
427       Если (Operator->Op == MIR::UO_Length || Operator->Op == MIR::BO_Dot)
429         Записывает в PrimitiveType значение *Operator->AArg->Type.AsPrimitive()
432       Объявляет — bool bIsCommutative;
433       Объявляет — EPreshader2Opcode Opcode = ToPreshader2Opcode(Operator->Op, bIsCommutative);
434       Вызывает check(Opcode != EPreshader2Opcode::Invalid)
436       Если (MIR::IsUnaryOperator(Operator->Op))
439         Вызывает check(Operator->AArg && Operator->AArg->Analysis_PreshaderOffset)
441         Если (ValueIsScalarAlias(Operator->AArg))
447           Объявляет — TArray<uint16, TFixedAllocator<4>> SourceRegisters;
448           Объявляет — TArray<uint8, TFixedAllocator<4>> SourceComponents;
450           Объявляет — uint16 SourceRegister = (uint16)Operator->AArg->Analysis_PreshaderOffset;
451           Цикл — for (int32 ComponentIndex = 0; ComponentIndex < PrimitiveType.NumComponents(); ComponentIndex++)
453             Вызывает SourceRegisters.Add(SourceRegister)
454             Вызывает SourceComponents.Add(0)
457           Вызывает UE::Preshader2::EmitMoveOpForFixup(Data, Preshader2Type, (uint16)PreshaderIndex, 0, SourceRegisters, SourceComponents)
458           Вызывает UE::Preshader2::EmitUnaryOp(Data, Opcode, Preshader2Type, (uint8)PrimitiveType.NumComponents(), (uint16)PreshaderIndex, (uint16)PreshaderIndex)
463         Иначе
465           Вызывает UE::Preshader2::EmitUnaryOp(Data, Opcode, Preshader2Type, (uint8)PrimitiveType.NumComponents(), (uint16)PreshaderIndex, (uint16)Operator->AArg->Analysis_PreshaderOffset)
471       Иначе
471         Если (MIR::IsBinaryOperator(Operator->Op))
473           Объявляет — MIR::FValue* AArg = Operator->AArg;
474           Объявляет — MIR::FValue* BArg = Operator->BArg;
477           Вызывает check(AArg && BArg && (AArg->Analysis_PreshaderOffset || BArg->Analysis_PreshaderOffset))
481           Если (!AArg->Analysis_PreshaderOffset && bIsCommutative)
483             Вызывает Swap(AArg, BArg)
489           Если (!AArg->Analysis_PreshaderOffset)
491             Записывает в AArg значение EmitConstant(AArg, Preshader2Type, Value)
497           Если ((Operator->Op == MIR::BO_Cross || Operator->Op == MIR::BO_Dot))
499             Если (!BArg->Analysis_PreshaderOffset)
501               Если (Operator->Op == MIR::BO_Dot)
505                 Вызывает check(PreEmittedDotDummyBArg != nullptr)
506                 Записывает в BArg значение PreEmittedDotDummyBArg
509                 Вызывает AddValueUse(BArg, Value)
511               Иначе
514                 Записывает в BArg значение EmitConstant(BArg, Preshader2Type, Value)
519           Если (BArg->Analysis_PreshaderOffset)
521             Вызывает UE::Preshader2::EmitBinaryOp(Data, Opcode, Preshader2Type, (uint8)PrimitiveType.NumComponents(), (uint16)PreshaderIndex, (uint16)AArg->Analysis_PreshaderOffset, (uint16)BArg->Analysis_PreshaderOffset, ValueIsScalarAlias(AArg), ValueIsScalarAlias(BArg))
529           Иначе
531             Объявляет — TArray<uint32, TFixedAllocator<8>> BData;
532             Объявляет — bool bBIsScalar = UnpackConstantValue(BArg, BData);
534             Вызывает UE::Preshader2::EmitBinaryConstOp(Data, Opcode, Preshader2Type, (uint8)PrimitiveType.NumComponents(), (uint16)PreshaderIndex, (uint16)AArg->Analysis_PreshaderOffset, BData.GetData(), ValueIsScalarAlias(AArg), bBIsScalar)
543         Иначе
546           Вызывает UE_MIR_UNREACHABLE()
551     Иначе
551       Если (!Value->Analysis_PreshaderOffset)
553         Вызывает UE_MIR_UNREACHABLE()
```

<a id="sym-1377231"></a>

## FComponentAllocator::AllocateFromBuffer

Source/Runtime/Engine/Public/Materials/MaterialIRPreshader.cpp, строка 563 · function

```
int32 FComponentAllocator::AllocateFromBuffer(int32 NumOfFloat4s)
```

AST · строки 563–569

```
565 Объявляет — int32 Result = AllocatedFloat4s;
566 Обновляет AllocatedFloat4s операцией += с NumOfFloat4s
567 Вызывает check(AllocatedFloat4s <= UINT16_MAX)
568 Возвращает Result
```

<a id="sym-1377232"></a>

## FComponentAllocator::SetIsAvailable

Source/Runtime/Engine/Public/Materials/MaterialIRPreshader.cpp, строка 575 · function

```
void FComponentAllocator::SetIsAvailable(uint8 Mask,int32 Index)
```

AST · строки 575–593

```
578 Если (Mask)
580   Если (Index >= AvailableByMask[Mask].Num())
582     Вызывает AvailableByMask[Mask].SetNum(Index + 1, false)
584   Записывает в AvailableByMask[Mask][Index] значение true
588 Если (Index >= AvailableComponents.Num())
590   Вызывает AvailableComponents.SetNumZeroed(Index + 1)
592 Записывает в AvailableComponents[Index] значение Mask
```

<a id="sym-1377233"></a>

## FComponentAllocator::GetIfAvailable

Source/Runtime/Engine/Public/Materials/MaterialIRPreshader.cpp, строка 596 · function

```
bool FComponentAllocator::GetIfAvailable(uint8 Mask,int32 Index)
```

AST · строки 596–607

```
598 Если (Index < AvailableByMask[Mask].Num() && AvailableByMask[Mask][Index])
600   Записывает в AvailableByMask[Mask][Index] значение false
601   Возвращает true
603 Иначе
605   Возвращает false
```

<a id="sym-1377234"></a>

## FComponentAllocator::FirstAvailable

Source/Runtime/Engine/Public/Materials/MaterialIRPreshader.cpp, строка 609 · function

```
int32 FComponentAllocator::FirstAvailable(uint8 Mask)
```

AST · строки 609–612

```
611 Возвращает AvailableByMask[Mask].Find(true)
```

<a id="sym-1377235"></a>

## FComponentAllocator::NextAvailable

Source/Runtime/Engine/Public/Materials/MaterialIRPreshader.cpp, строка 614 · function

```
int32 FComponentAllocator::NextAvailable(uint8 Mask,int32 Index)
```

AST · строки 614–621

```
616 Если (Index + 1 < AvailableByMask[Mask].Num())
618   Возвращает AvailableByMask[Mask].FindFrom(true, Index + 1)
620 Возвращает INDEX_NONE
```

<a id="sym-1377236"></a>

## FComponentAllocator::FindOrAllocateBestFit

Source/Runtime/Engine/Public/Materials/MaterialIRPreshader.cpp, строка 625 · function

```
int32 FComponentAllocator::FindOrAllocateBestFit(const uint8 * MaskFitTable,int32 NumWords)
```

AST · строки 625–663

```
627 Объявляет — int32 VectorIndex = INDEX_NONE;
628 Цикл — for (; MaskFitTable[0]; MaskFitTable += 2)
630   Объявляет — uint8 Mask = MaskFitTable[0];
632   Записывает в VectorIndex значение FirstAvailable(Mask)
633   Если (VectorIndex != INDEX_NONE)
636     Записывает в AvailableByMask[Mask][VectorIndex] значение false
637     Выходит из ближайшего цикла или switch — break;
641 Если (VectorIndex == INDEX_NONE)
644   Обновляет MaskFitTable операцией -= с 2
646   Записывает в VectorIndex значение AllocateFromBuffer(1)
650 Объявляет — uint8 Mask = MaskFitTable[0];
651 Объявляет — uint8 Offset = MaskFitTable[1];
652 Объявляет — uint8 MaskToRemove = ((1 << NumWords) - 1) << Offset;
655 Вызывает check((Mask & MaskToRemove) == MaskToRemove)
656 Обновляет Mask операцией &= с ~MaskToRemove
659 Вызывает SetIsAvailable(Mask, VectorIndex)
662 Возвращает VectorIndex * 4 + Offset
```

<a id="sym-1377237"></a>

## FComponentAllocator::BestComponentOffset

Source/Runtime/Engine/Public/Materials/MaterialIRPreshader.cpp, строка 666 · function

```
uint32 FComponentAllocator::BestComponentOffset(const MIR::FPrimitive & PrimitiveType)
```

AST · строки 666–802

```
668 Объявляет — const uint32 NumComponents = PrimitiveType.NumComponents();
669 Вызывает check(NumComponents >= 1 && NumComponents <= 4)
677 Если (PrimitiveType.IsDouble())
680   Объявляет — static const uint8 MaskDouble1[] = { 0b0011,0, 0b1100,2, // Single element free, filling exact space 0b1011,0, 0b0111,0, 0b1101,2, 0b1110,2, // Single element free, some remaining space 0b1111,0, 0 // Full vector4 free, plus terminator };
685   Объявляет — static const uint8 MaskDouble2[] = { 0b1111,0, 0 // Full vector4 free, plus terminator };
689   Если (NumComponents == 1)
691     Возвращает FindOrAllocateBestFit(MaskDouble1, NumComponents*2)
693   Иначе
693     Если (NumComponents == 2)
696       Возвращает FindOrAllocateBestFit(MaskDouble2, NumComponents*2)
698     Иначе
703       Объявляет — int32 FullVector;
704       Объявляет — uint8 Mask = 0;
706       Цикл — for (FullVector = FirstAvailable(0b1111); FullVector != INDEX_NONE; FullVector = NextAvailable(0b1111, FullVector))
708         Объявляет — int32 NextVector = FullVector + 1;
709         Если (NextVector == AllocatedFloat4s)
712           Вызывает AllocateFromBuffer(1)
713           Записывает в Mask значение 0b1111
714           Выходит из ближайшего цикла или switch — break;
718         Если (NumComponents == 3)
720           Если (GetIfAvailable(0b0011, NextVector))
722             Записывает в Mask значение 0b0011
723             Выходит из ближайшего цикла или switch — break;
725           Если (GetIfAvailable(0b0111, NextVector))
727             Записывает в Mask значение 0b0111
728             Выходит из ближайшего цикла или switch — break;
730           Если (GetIfAvailable(0b1011, NextVector))
732             Записывает в Mask значение 0b1011
733             Выходит из ближайшего цикла или switch — break;
738         Если (GetIfAvailable(0b1111, NextVector))
740           Записывает в Mask значение 0b1111
741           Выходит из ближайшего цикла или switch — break;
745       Если (FullVector != INDEX_NONE)
749         Записывает в AvailableByMask[0b1111][FullVector] значение false
751       Иначе
754         Записывает в FullVector значение AllocateFromBuffer(2)
755         Записывает в Mask значение 0b1111
759       Вызывает SetIsAvailable(0, FullVector)
761       Если (NumComponents == 3)
763         Вызывает SetIsAvailable(Mask & ~0b0011, FullVector + 1)
765       Иначе
767         Вызывает SetIsAvailable(0, FullVector + 1)
771       Возвращает FullVector * 4
774 Иначе
778   Объявляет — static const uint8 MaskFloat1[] = { 0b0001,0, 0b0010,1, 0b0100,2, 0b1000,3, // Single element free 0b0101,0, 0b1001,0, 0b1010,1, 0b1011,3, 0b1101,0, // Single element holes 0b0011,0, 0b0110,1, 0b0111,0, 0b1100,2, 0b1110,1, // Miscellaneous 0b1111,3, 0 // Full vector4 free, plus terminator };
784   Объявляет — static const uint8 MaskFloat2[] = { 0b0011,0, 0b0110,1, 0b1100,2, // Pair of elements free 0b1011,0, 0b1101,2, // Pair of elements hole 0b0111,0, 0b1110,1, // Miscellaneous 0b1111,0, 0 // Full vector4 free, plus terminator };
790   Объявляет — static const uint8 MaskFloat3[] = { 0b0111,0, 0b1110,1, // Three elements free 0b1111,0, 0, // Full vector4 free, plus terminator };
794   Объявляет — static const uint8 MaskFloat4[] = { 0b1111,0, 0, // Full vector4 free, plus terminator };
798   Объявляет — static const uint8* MasksFloat[4] = { MaskFloat1, MaskFloat2, MaskFloat3, MaskFloat4 };
800   Возвращает FindOrAllocateBestFit(MasksFloat[NumComponents - 1], NumComponents)
```

<a id="sym-1377238"></a>

## FComponentAllocator::FreeComponentOffset

Source/Runtime/Engine/Public/Materials/MaterialIRPreshader.cpp, строка 804 · function

```
void FComponentAllocator::FreeComponentOffset(int32 Offset,int32 NumWords)
```

AST · строки 804–851

```
806 Объявляет — int32 VectorIndex = Offset / 4;
807 Если (NumWords >= 4)
810   Вызывает check((Offset & 3) == 0)
811   Вызывает SetIsAvailable(0b1111, VectorIndex)
813   Если (NumWords > 4)
816     Вызывает check(NumWords == 6 || NumWords == 8)
817     Если (NumWords == 6)
820       Объявляет — uint8 ExistingMask = AvailableComponents[VectorIndex + 1];
821       Если (ExistingMask)
823         Записывает в AvailableByMask[ExistingMask][VectorIndex + 1] значение false
827       Вызывает check(!(ExistingMask & 0b0011))
828       Вызывает SetIsAvailable(ExistingMask | 0b0011, VectorIndex + 1)
830     Иначе
833       Вызывает SetIsAvailable(0b1111, VectorIndex + 1)
837 Иначе
840   Объявляет — uint8 ExistingMask = AvailableComponents[VectorIndex];
841   Если (ExistingMask)
843     Записывает в AvailableByMask[ExistingMask][VectorIndex] значение false
847   Объявляет — uint8 FreeingMask = ((1 << NumWords) - 1) << (Offset % 4);
848   Вызывает check(!(ExistingMask & FreeingMask))
849   Вызывает SetIsAvailable(ExistingMask | FreeingMask, VectorIndex)
```

<a id="sym-1377239"></a>

## FComponentAllocator::Reset

Source/Runtime/Engine/Public/Materials/MaterialIRPreshader.cpp, строка 853 · function

```
void FComponentAllocator::Reset()
```

AST · строки 853–861

```
855 Перебор — for (auto& AvailableItem : AvailableByMask)
857   Вызывает AvailableItem.Empty()
859 Вызывает AvailableComponents.Empty()
860 Записывает в AllocatedFloat4s значение 0
```

<a id="sym-1377240"></a>

## GetPrimitive

Source/Runtime/Engine/Public/Materials/MaterialIRPreshader.cpp, строка 877 · function

```
MIR::FPrimitive GetPrimitive(const FMaterialIRPreshader * Preshader,const TArray<uint8> & UniformComponentCounts,int32 PreshaderIndex)
```

AST · строки 877–890

```
879 Объявляет — MIR::FPrimitive Primitive = Preshader->ValueInfos[PreshaderIndex].Value->Type.GetPrimitive();
882 Если (UniformComponentCounts[PreshaderIndex] && UniformComponentCounts[PreshaderIndex] != Primitive.NumComponents())
884   Возвращает MIR::FType::MakeVector(Primitive.ScalarKind, UniformComponentCounts[PreshaderIndex]).GetPrimitive()
886 Иначе
888   Возвращает Primitive
```

<a id="sym-1377241"></a>

## FMaterialIRPreshader::PreshaderFixup

Source/Runtime/Engine/Public/Materials/MaterialIRPreshader.cpp, строка 892 · function

```
void FMaterialIRPreshader::PreshaderFixup(UE::Shader::FPreshaderData & PreshaderOut,FMaterialIRModule * Module,FMaterialInsights * Insights)
```

AST · строки 892–1202

```
895 Объявляет — TArray<uint16> Remap;
896 Вызывает Remap.SetNumZeroed(ValueInfos.Num())
899 Объявляет — TArray<uint8> UniformComponentCounts;
900 Вызывает UniformComponentCounts.SetNumZeroed(ValueInfos.Num())
905 Цикл — for (int32 PreshaderIndex = 1; PreshaderIndex < ValueInfos.Num(); PreshaderIndex++)
908   Объявляет — MIR::FValue* Value = ValueInfos[PreshaderIndex].Value;
909   Если (!Value)
911     Переходит к следующей итерации — continue;
914   Если (MIR::FPrimitiveUniform* Parameter = Value->As<MIR::FPrimitiveUniform>())
916     Если (Parameter->Type.IsVector())
918       Записывает в UniformComponentCounts[PreshaderIndex] значение (uint8)Parameter->Analysis_NumComponents()
926 Цикл — for (int32 PreshaderIndex = ValueInfos.Num() - 1; PreshaderIndex >= 1; PreshaderIndex--)
929   Объявляет — MIR::FValue* Value = ValueInfos[PreshaderIndex].Value;
930   Если (!Value)
932     Переходит к следующей итерации — continue;
935   Объявляет — MIR::FPrimitive ValuePrimitive = GetPrimitive(this, UniformComponentCounts, PreshaderIndex);
937   Перебор — for (uint16 UseIndex : ValueInfos[PreshaderIndex].Uses)
940     Если (ValueInfos[UseIndex].LastUsedBy == PreshaderIndex)
942       Если (ValuePrimitive == GetPrimitive(this, UniformComponentCounts, UseIndex))
945         Объявляет — uint16 DestOutputLocation = ValueInfos[PreshaderIndex].OutputLocation;
946         Записывает в ValueInfos[UseIndex].OutputLocation значение DestOutputLocation ? DestOutputLocation : PreshaderIndex
947         Выходит из ближайшего цикла или switch — break;
953 Объявляет — FComponentAllocator OutAllocator;
954 Объявляет — FComponentAllocator TempAllocator;
957 Объявляет — auto AllocatePreshaderOut = [&](int32 PreshaderIndex) { FMaterialIRPreshader::FValueInfo& ValueInfo = ValueInfos[PreshaderIndex]; // Value can be null for constant aliases, which should be ignored here. MIR::FValue* Value = ValueInfo.Value; if (!Value) { return; } if (Value->HasSubgraphProperties(MIR::EGraphProperties::PreshaderOut) && !ValueInfo.Alias) { MIR::FPrimitive PrimitiveType = GetPrimitive(this, UniformComponentCounts, PreshaderIndex); uint32 GlobalComponentOffset = OutAllocator.BestComponentOffset(PrimitiveType); check(GlobalComponentOffset < UINT16_MAX); Remap[PreshaderIndex] = (uint16)GlobalComponentOffset + 1; // Add one! } };
983 Если (UseMaterialVSUniformBuffer())
986   Цикл — for (int32 PreshaderIndex = 1; PreshaderIndex < ValueInfos.Num(); PreshaderIndex++)
988     Объявляет — MIR::FValue* Value = ValueInfos[PreshaderIndex].Value;
989     Если (Value && Value->IsAnalyzed(MIR::Stage_Vertex))
991       Вызывает AllocatePreshaderOut(PreshaderIndex)
994   Записывает в VSPreshaderFloat4s значение OutAllocator.AllocatedFloat4s
997   Цикл — for (int32 PreshaderIndex = 1; PreshaderIndex < ValueInfos.Num(); PreshaderIndex++)
999     Объявляет — MIR::FValue* Value = ValueInfos[PreshaderIndex].Value;
1000     Если (Value && !Value->IsAnalyzed(MIR::Stage_Vertex))
1002       Вызывает AllocatePreshaderOut(PreshaderIndex)
1006 Иначе
1008   Цикл — for (int32 PreshaderIndex = 1; PreshaderIndex < ValueInfos.Num(); PreshaderIndex++)
1010     Вызывает AllocatePreshaderOut(PreshaderIndex)
1014 Вызывает Module->GetCompilationOutput().UniformExpressionSet.AllocateFromUniformBuffer(OutAllocator.AllocatedFloat4s)
1016 Объявляет — uint32 UniformBufferWords = OutAllocator.AllocatedFloat4s * 4;
1017 Вызывает check(UniformBufferWords <= UINT16_MAX)
1039 Цикл — for (int32 PreshaderIndex = 1; PreshaderIndex < ValueInfos.Num(); PreshaderIndex++)
1041   Объявляет — FMaterialIRPreshader::FValueInfo& ValueInfo = ValueInfos[PreshaderIndex];
1044   Если (Remap[PreshaderIndex] || !ValueInfo.Value)
1046     Переходит к следующей итерации — continue;
1049   Если (MIR::FPrimitiveUniform* Parameter = ValueInfo.Value->As<MIR::FPrimitiveUniform>())
1051     Если (ValueInfo.OutputLocation && Remap[ValueInfo.OutputLocation])
1054       Записывает в Remap[PreshaderIndex] значение Remap[ValueInfo.OutputLocation]
1056     Иначе
1059       Объявляет — MIR::FPrimitive PrimitiveType = GetPrimitive(this, UniformComponentCounts, PreshaderIndex);
1060       Объявляет — int32 GlobalComponentOffset = TempAllocator.BestComponentOffset(PrimitiveType) + UniformBufferWords;
1061       Вызывает check(GlobalComponentOffset < UINT16_MAX)
1063       Записывает в Remap[PreshaderIndex] значение (uint16)GlobalComponentOffset + 1
1067       Если (ValueInfo.OutputLocation)
1069         Записывает в Remap[ValueInfo.OutputLocation] значение Remap[PreshaderIndex]
1076 Цикл — for (int32 PreshaderIndex = 1; PreshaderIndex < ValueInfos.Num(); PreshaderIndex++)
1078   Объявляет — FMaterialIRPreshader::FValueInfo& ValueInfo = ValueInfos[PreshaderIndex];
1083   Если (!ValueInfo.Alias)
1085     Перебор — for (uint16 UseIndex : ValueInfos[PreshaderIndex].Uses)
1089       Если (ValueInfos[UseIndex].OutputLocation)
1091         Переходит к следующей итерации — continue;
1096       Вызывает check(Remap[UseIndex])
1099       Если ((ValueInfos[UseIndex].LastUsedBy == PreshaderIndex) && ((uint16)(Remap[UseIndex] - 1) >= UniformBufferWords))
1101         Объявляет — MIR::FPrimitive UsePrimitiveType = GetPrimitive(this, UniformComponentCounts, UseIndex);
1102         Объявляет — int32 WordsPerComponent = UsePrimitiveType.IsDouble() ? 2 : 1;
1103         Объявляет — int32 NumComponents = UsePrimitiveType.NumComponents();
1105         Вызывает TempAllocator.FreeComponentOffset(Remap[UseIndex] - 1 - UniformBufferWords, NumComponents * WordsPerComponent)
1110   Если (!Remap[PreshaderIndex])
1115     Если (ValueInfo.OutputLocation && Remap[ValueInfo.OutputLocation])
1117       Записывает в Remap[PreshaderIndex] значение Remap[ValueInfo.OutputLocation]
1119     Иначе
1121       Объявляет — int32 GlobalComponentOffset = 0;
1122       Если (ValueInfo.Alias)
1125         Вызывает check(ValueInfo.Alias->Analysis_PreshaderOffset < PreshaderIndex)
1126         Записывает в GlobalComponentOffset значение Remap[ValueInfo.Alias->Analysis_PreshaderOffset] - 1 + FMath::Max(ValueInfo.AliasOffset, 0)
1128       Иначе
1131         Объявляет — MIR::FPrimitive PrimitiveType = GetPrimitive(this, UniformComponentCounts, PreshaderIndex);
1132         Записывает в GlobalComponentOffset значение TempAllocator.BestComponentOffset(PrimitiveType) + UniformBufferWords
1134       Вызывает check(GlobalComponentOffset < UINT16_MAX)
1136       Записывает в Remap[PreshaderIndex] значение (uint16)GlobalComponentOffset + 1
1140       Если (ValueInfo.OutputLocation)
1142         Записывает в Remap[ValueInfo.OutputLocation] значение Remap[PreshaderIndex]
1148   Если (ValueInfo.Value)
1150     Объявляет — MIR::FPrimitiveUniform* PrimitiveUniform = ValueInfo.Value->As<MIR::FPrimitiveUniform>();
1151     Если (PrimitiveUniform && Insights)
1154       Объявляет — int32 GlobalComponentOffset = Remap[PreshaderIndex] - 1;
1155       Объявляет — MIR::FPrimitive PrimitiveType = GetPrimitive(this, UniformComponentCounts, PreshaderIndex);
1157       Объявляет — FMaterialInsights::FUniformParameterAllocationInsight ParamInsight;
1158       Записывает в ParamInsight.BufferSlotIndex значение GlobalComponentOffset / 4
1159       Записывает в ParamInsight.BufferSlotOffset значение GlobalComponentOffset % 4
1160       Записывает в ParamInsight.ComponentsCount значение PrimitiveType.NumComponents()
1161       Записывает в ParamInsight.ParameterName значение FName(PrimitiveUniform->Name)
1163       Выбор ветви — switch (PrimitiveType.ScalarKind)
1165         Ветка MIR::EScalarKind::Integer
1165           Записывает в ParamInsight.ComponentType значение FMaterialInsights::FUniformBufferSlotComponentType::CT_Int
1165           Выходит из ближайшего цикла или switch — break;
1166         Ветка MIR::EScalarKind::Float
1166           Записывает в ParamInsight.ComponentType значение FMaterialInsights::FUniformBufferSlotComponentType::CT_Float
1166           Выходит из ближайшего цикла или switch — break;
1167         Ветка MIR::EScalarKind::Double
1167           Записывает в ParamInsight.ComponentType значение FMaterialInsights::FUniformBufferSlotComponentType::CT_LWC
1167           Выходит из ближайшего цикла или switch — break;
1168         Ветка default
1168           Вызывает UE_MIR_UNREACHABLE()
1171       Вызывает Insights->UniformParameterAllocationInsights.Push(ParamInsight)
1176 Записывает в Data.Preshader2TemporarySize значение (uint16)TempAllocator.AllocatedFloat4s
1179 Цикл — for (int32 PreshaderIndex = 1; PreshaderIndex < ValueInfos.Num(); PreshaderIndex++)
1181   Операция — Remap[PreshaderIndex]--
1185 Вызывает Module->GetCompilationOutput().UniformExpressionSet.FixupNumericParameterEvaluations(Remap, UniformComponentCounts)
1188 Вызывает UE::Preshader2::FixupAndCompress(PreshaderOut, Data, Remap)
1192 Цикл — for (int32 PreshaderIndex = 1; PreshaderIndex < ValueInfos.Num(); PreshaderIndex++)
1194   Объявляет — MIR::FValue* Value = ValueInfos[PreshaderIndex].Value;
1197   Если (Value)
1199     Записывает в Value->Analysis_PreshaderOffset значение Remap[Value->Analysis_PreshaderOffset] + 1
```

<a id="sym-1377242"></a>

## FMaterialIRPreshader::PreshaderFixup::__anon16f4cb150102

Source/Runtime/Engine/Public/Materials/MaterialIRPreshader.cpp, строка 958 · function

```
FMaterialIRPreshader::PreshaderFixup::__anon16f4cb150102(int32 PreshaderIndex)
```

Лямбда AST · строки 958–977

```
957 Захват лямбды — [&]
959 Объявляет — FMaterialIRPreshader::FValueInfo& ValueInfo = ValueInfos[PreshaderIndex];
962 Объявляет — MIR::FValue* Value = ValueInfo.Value;
963 Если (!Value)
965   Завершает вызов без значения
968 Если (Value->HasSubgraphProperties(MIR::EGraphProperties::PreshaderOut) && !ValueInfo.Alias)
970   Объявляет — MIR::FPrimitive PrimitiveType = GetPrimitive(this, UniformComponentCounts, PreshaderIndex);
972   Объявляет — uint32 GlobalComponentOffset = OutAllocator.BestComponentOffset(PrimitiveType);
973   Вызывает check(GlobalComponentOffset < UINT16_MAX)
975   Записывает в Remap[PreshaderIndex] значение (uint16)GlobalComponentOffset + 1
```

<a id="sym-1377243"></a>

## FMaterialIRPreshader::FMaterialIRPreshader

Source/Runtime/Engine/Public/Materials/MaterialIRPreshader.h, строка 184 · function

```
FMaterialIRPreshader::FMaterialIRPreshader()
```

AST · строки 184–191

```
187 Вызывает ValueInfos.AddDefaulted()
190 Записывает в Data.bPreFixup значение true
```

<a id="sym-1377244"></a>

## FMaterialIRPreshader::ToPreshader2Type

Source/Runtime/Engine/Public/Materials/MaterialIRPreshader.h, строка 219 · function

```
EPreshader2Type FMaterialIRPreshader::ToPreshader2Type(MIR::EScalarKind Kind)
```

AST · строки 219–228

```
221 Выбор ветви — switch (Kind)
223   Ветка MIR::EScalarKind::Float
223     Возвращает EPreshader2Type::Float
224   Ветка MIR::EScalarKind::Double
224     Возвращает EPreshader2Type::Double
225   Ветка MIR::EScalarKind::Integer
225     Возвращает EPreshader2Type::Integer
227 Возвращает EPreshader2Type::Float
```

<a id="sym-1377245"></a>

## FMaterialIRPreshader::AddValueInfo

Source/Runtime/Engine/Public/Materials/MaterialIRPreshader.h, строка 230 · function

```
int32 FMaterialIRPreshader::AddValueInfo(MIR::FValue * Value)
```

AST · строки 230–241

```
232 Вызывает check(!Value->Analysis_PreshaderOffset)
234 Объявляет — int32 PreshaderIndex = ValueInfos.AddDefaulted();
235 Записывает в Value->Analysis_PreshaderOffset значение PreshaderIndex
237 Объявляет — FMaterialIRPreshader::FValueInfo& ValueInfo = ValueInfos[PreshaderIndex];
238 Записывает в ValueInfo.Value значение Value
240 Возвращает PreshaderIndex
```

<a id="sym-1377246"></a>

## FMaterialIRPreshader::AddValueInfo_GetRef

Source/Runtime/Engine/Public/Materials/MaterialIRPreshader.h, строка 243 · function

```
FMaterialIRPreshader::FValueInfo & FMaterialIRPreshader::AddValueInfo_GetRef(MIR::FValue * Value)
```

Границы Ctags · строки 243–246

```
245 Возвращает ValueInfos[AddValueInfo(Value)]
```

<a id="sym-1377247"></a>

## FMaterialIRPreshader::ValueIsScalarAlias

Source/Runtime/Engine/Public/Materials/MaterialIRPreshader.h, строка 248 · function

```
bool FMaterialIRPreshader::ValueIsScalarAlias(MIR::FValue * Value) const
```

AST · строки 248–253

```
250 Вызывает check(Value->Analysis_PreshaderOffset)
251 Объявляет — const FValueInfo& ValueInfo = ValueInfos[Value->Analysis_PreshaderOffset];
252 Возвращает ValueInfo.Alias && ValueInfo.AliasOffset == INDEX_NONE
```

<a id="sym-1377248"></a>

## FMaterialIRPreshader::AddValueUse

Source/Runtime/Engine/Public/Materials/MaterialIRPreshader.h, строка 256 · prototype

```
void FMaterialIRPreshader::AddValueUse(const MIR::FValue * Source,const MIR::FValue * Dest)
```

[Разбор связанной реализации](symbols-1378.md#sym-1377226)

Комментарий исходника

```
Track that "Dest" uses "Source".
```

<a id="sym-1377249"></a>

## FMaterialIRPreshader::EmitComposite

Source/Runtime/Engine/Public/Materials/MaterialIRPreshader.h, строка 259 · prototype

```
void FMaterialIRPreshader::EmitComposite(MIR::FComposite * Composite)
```

[Разбор связанной реализации](symbols-1378.md#sym-1377227)

Комментарий исходника

```
Explicitly emit a primitive composite that's any combination of preshader values and constants as a full preshader value.
```

<a id="sym-1377250"></a>

## FMaterialIRPreshader::EmitConstant

Source/Runtime/Engine/Public/Materials/MaterialIRPreshader.h, строка 262 · prototype

```
MIR::FValue * FMaterialIRPreshader::EmitConstant(const MIR::FValue * SourceConstant,EPreshader2Type Preshader2Type,MIR::FValue * Destination)
```

[Разбор связанной реализации](symbols-1378.md#sym-1377228)

Комментарий исходника

```
Emits a constant to a different destination location, useful to follow up with an in-place op on the destination.  Returns Destination.
```

<a id="sym-1377251"></a>

## FMaterialIRPreshader::EmitDummyConstant

Source/Runtime/Engine/Public/Materials/MaterialIRPreshader.h, строка 265 · prototype

```
MIR::FValue * FMaterialIRPreshader::EmitDummyConstant(const MIR::FValue * SourceConstant,EPreshader2Type Preshader2Type,int32 NumComponents)
```

[Разбор связанной реализации](symbols-1378.md#sym-1377229)

Комментарий исходника

```
Emits a constant to a dummy value (not part of the MIR tree).  Used for rare case of constants that can't be inline or in-place.
```

<a id="sym-1377252"></a>

## FMaterialIRPreshader::EmitValue

Source/Runtime/Engine/Public/Materials/MaterialIRPreshader.h, строка 269 · prototype

```
void FMaterialIRPreshader::EmitValue(MIR::FValue * Value)
```

[Разбор связанной реализации](symbols-1378.md#sym-1377230)

Комментарий исходника

```
Emit a value as a preshader.  Non-trivial composites are not emitted here (as they can often be dead stripped), and instead
are handled by EmitComposite as needed.  Also doesn't support emitting constants -- use EmitConstant instead.
```

<a id="sym-1377253"></a>

## FMaterialIRPreshader::PreshaderFixup

Source/Runtime/Engine/Public/Materials/MaterialIRPreshader.h, строка 272 · prototype

```
void FMaterialIRPreshader::PreshaderFixup(UE::Shader::FPreshaderData & PreshaderOut,FMaterialIRModule * Module,FMaterialInsights * Insights)
```

[Разбор связанной реализации](symbols-1378.md#sym-1377241)

Комментарий исходника

```
Final fixup after entire value tree has been processed.
```

<a id="sym-1377254"></a>

## FMaterialIRToHLSLTranslation::Run

Source/Runtime/Engine/Public/Materials/MaterialIRToHLSLTranslator.h, строка 26 · prototype

```
void FMaterialIRToHLSLTranslation::Run(TMap<FString,FString> & OutShaderParameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336867)

Комментарий исходника

```
Executes the translation process, filling the material shader template parameters in OutShaderParameters and configuring OutEnvironment for shader compilation.
After this call, interpolate the MaterialTemplate shader with the list of parameters to get the final HLSL shader.
```

<a id="sym-1377255"></a>

## MIR::TypeKindToString

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 38 · prototype

```
const TCHAR * MIR::TypeKindToString(ETypeKind Kind)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336868)

Комментарий исходника

```
Returns the string representation of a ETypeKind.
```

<a id="sym-1377256"></a>

## MIR::GetCommonScalarKind

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 51 · function

```
EScalarKind MIR::GetCommonScalarKind(EScalarKind A,EScalarKind B)
```

Возвращает результат FMath::Max с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает FMath::Max(A, B)
```

<a id="sym-1377257"></a>

## MIR::ScalarKindIsArithmetic

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 57 · prototype

```
bool MIR::ScalarKindIsArithmetic(EScalarKind Kind)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336869)

Комментарий исходника

```
Returns whether the specified scalar kind supports arithmetic operators (plus, minus, etc).
```

<a id="sym-1377258"></a>

## MIR::ScalarKindIsAnyFloat

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 60 · prototype

```
bool MIR::ScalarKindIsAnyFloat(EScalarKind Kind)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336870)

Комментарий исходника

```
Returns whether the specified scalar kind is a floating point type (float, LWC).
```

<a id="sym-1377259"></a>

## MIR::ScalarKindToString

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 63 · prototype

```
const TCHAR * MIR::ScalarKindToString(EScalarKind Kind)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336871)

Комментарий исходника

```
Returns the string representation of specified scalar kind.
```

<a id="sym-1377260"></a>

## MIR::FPrimitive::IsArithmetic

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 81 · function

```
bool MIR::FPrimitive::IsArithmetic() const
```

Возвращает результат ScalarKindIsArithmetic с аргументами ScalarKind. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает ScalarKindIsArithmetic(ScalarKind)
```

<a id="sym-1377261"></a>

## MIR::FPrimitive::IsScalar

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 84 · function

```
bool MIR::FPrimitive::IsScalar() const
```

AST · строки 84–84

```
84 Возвращает NumComponents() == 1
```

<a id="sym-1377262"></a>

## MIR::FPrimitive::IsRowVector

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 87 · function

```
bool MIR::FPrimitive::IsRowVector() const
```

AST · строки 87–87

```
87 Возвращает NumRows == 1 && NumColumns > 1
```

<a id="sym-1377263"></a>

## MIR::FPrimitive::IsColumnVector

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 90 · function

```
bool MIR::FPrimitive::IsColumnVector() const
```

AST · строки 90–90

```
90 Возвращает NumRows > 1 && NumColumns == 1
```

<a id="sym-1377264"></a>

## MIR::FPrimitive::IsMatrix

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 93 · function

```
bool MIR::FPrimitive::IsMatrix() const
```

AST · строки 93–93

```
93 Возвращает NumRows > 1 && NumColumns > 1
```

<a id="sym-1377265"></a>

## MIR::FPrimitive::IsBoolean

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 96 · function

```
bool MIR::FPrimitive::IsBoolean() const
```

Результат определяет оператор == для левого операнда ScalarKind и правого операнда EScalarKind::Boolean.

AST · строки 96–96

```
96 Возвращает ScalarKind == EScalarKind::Boolean
```

<a id="sym-1377266"></a>

## MIR::FPrimitive::IsBoolScalar

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 99 · function

```
bool MIR::FPrimitive::IsBoolScalar() const
```

AST · строки 99–99

```
99 Возвращает IsBoolean() && IsScalar()
```

<a id="sym-1377267"></a>

## MIR::FPrimitive::IsInteger

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 102 · function

```
bool MIR::FPrimitive::IsInteger() const
```

Результат определяет оператор == для левого операнда ScalarKind и правого операнда EScalarKind::Integer.

AST · строки 102–102

```
102 Возвращает ScalarKind == EScalarKind::Integer
```

<a id="sym-1377268"></a>

## MIR::FPrimitive::IsFloat

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 105 · function

```
bool MIR::FPrimitive::IsFloat() const
```

Результат определяет оператор == для левого операнда ScalarKind и правого операнда EScalarKind::Float.

AST · строки 105–105

```
105 Возвращает ScalarKind == EScalarKind::Float
```

<a id="sym-1377269"></a>

## MIR::FPrimitive::IsDouble

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 108 · function

```
bool MIR::FPrimitive::IsDouble() const
```

Результат определяет оператор == для левого операнда ScalarKind и правого операнда EScalarKind::Double.

AST · строки 108–108

```
108 Возвращает ScalarKind == EScalarKind::Double
```

<a id="sym-1377270"></a>

## MIR::FPrimitive::IsAnyFloat

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 111 · function

```
bool MIR::FPrimitive::IsAnyFloat() const
```

Возвращает результат ScalarKindIsAnyFloat с аргументами ScalarKind. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает ScalarKindIsAnyFloat(ScalarKind)
```

<a id="sym-1377271"></a>

## MIR::FPrimitive::NumComponents

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 114 · function

```
int32 MIR::FPrimitive::NumComponents() const
```

AST · строки 114–114

```
114 Возвращает NumRows * NumColumns
```

<a id="sym-1377272"></a>

## MIR::FPrimitive::ToScalarKind

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 117 · prototype

```
FType MIR::FPrimitive::ToScalarKind(EScalarKind InScalarKind) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336891)

Комментарий исходника

```
Returns a new FType with the same dimensions but a different scalar kind.
```

<a id="sym-1377273"></a>

## MIR::FPrimitive::ToScalar

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 120 · prototype

```
FType MIR::FPrimitive::ToScalar() const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336892)

Комментарий исходника

```
Returns the scalar FType corresponding to this primitive's scalar kind.
```

<a id="sym-1377274"></a>

## MIR::FPrimitive::ToVector

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 123 · prototype

```
FType MIR::FPrimitive::ToVector(int NumColumns) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336893)

Комментарий исходника

```
Returns a vector FType with the given number of rows and this primitive's scalar kind.
```

<a id="sym-1377275"></a>

## MIR::FPrimitive::operator ==

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 125 · prototype

```
bool MIR::FPrimitive::operator ==(const FPrimitive & Other) const
```

Явное объявление · строки 125–125

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1377276"></a>

## MIR::FPrimitive::operator !=

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 126 · prototype

```
bool MIR::FPrimitive::operator !=(const FPrimitive & Other) const
```

Явное объявление · строки 126–126

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1377277"></a>

## MIR::FType::FromShaderType

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 135 · prototype

```
FType MIR::FType::FromShaderType(const UE::Shader::FType & InShaderType)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336872)

Комментарий исходника

```
Returns the FType corresponding to a given UE::Shader::FType.
```

<a id="sym-1377278"></a>

## MIR::FType::FromMaterialValueType

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 138 · prototype

```
FType MIR::FType::FromMaterialValueType(EMaterialValueType Type)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336873)

Комментарий исходника

```
Returns the FType corresponding to a given EMaterialValueType.
```

<a id="sym-1377279"></a>

## MIR::FType::FromMaterialParameterType

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 141 · prototype

```
FType MIR::FType::FromMaterialParameterType(EMaterialParameterType Type)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336874)

Комментарий исходника

```
Returns the FType corresponding to a given EMaterialParameterType.
```

<a id="sym-1377280"></a>

## MIR::FType::MakePoison

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 144 · prototype

```
FType MIR::FType::MakePoison()
```

[Разбор связанной реализации](symbols-1337.md#sym-1336875)

Комментарий исходника

```
Returns the poison type, which represents an error or invalid type.
```

<a id="sym-1377281"></a>

## MIR::FType::MakeVoid

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 147 · prototype

```
FType MIR::FType::MakeVoid()
```

[Разбор связанной реализации](symbols-1337.md#sym-1336876)

Комментарий исходника

```
Returns the void type, which represents the absence of a value.
```

<a id="sym-1377282"></a>

## MIR::FType::MakeScalar

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 150 · function

```
FType MIR::FType::MakeScalar(EScalarKind InScalarKind)
```

Возвращает результат MakePrimitive с аргументами InScalarKind, 1, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–150

```
150 Возвращает MakePrimitive(InScalarKind, 1, 1)
```

<a id="sym-1377283"></a>

## MIR::FType::MakeBoolScalar

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 153 · function

```
FType MIR::FType::MakeBoolScalar()
```

Возвращает результат MakeScalar с аргументами EScalarKind::Boolean. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает MakeScalar(EScalarKind::Boolean)
```

<a id="sym-1377284"></a>

## MIR::FType::MakeIntScalar

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 156 · function

```
FType MIR::FType::MakeIntScalar()
```

Возвращает результат MakeScalar с аргументами EScalarKind::Integer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает MakeScalar(EScalarKind::Integer)
```

<a id="sym-1377285"></a>

## MIR::FType::MakeFloatScalar

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 159 · function

```
FType MIR::FType::MakeFloatScalar()
```

Возвращает результат MakeScalar с аргументами EScalarKind::Float. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–159

```
159 Возвращает MakeScalar(EScalarKind::Float)
```

<a id="sym-1377286"></a>

## MIR::FType::MakeDoubleScalar

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 162 · function

```
FType MIR::FType::MakeDoubleScalar()
```

Возвращает результат MakeScalar с аргументами EScalarKind::Double. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–162

```
162 Возвращает MakeScalar(EScalarKind::Double)
```

<a id="sym-1377287"></a>

## MIR::FType::MakeVector

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 165 · function

```
FType MIR::FType::MakeVector(EScalarKind InScalarKind,int NumColumns)
```

Возвращает результат MakePrimitive с аргументами InScalarKind, 1, NumColumns. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–165

```
165 Возвращает MakePrimitive(InScalarKind, 1, NumColumns)
```

<a id="sym-1377288"></a>

## MIR::FType::MakeBoolVector

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 168 · function

```
FType MIR::FType::MakeBoolVector(int NumColumns)
```

Возвращает результат MakeVector с аргументами EScalarKind::Boolean, NumColumns. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–168

```
168 Возвращает MakeVector(EScalarKind::Boolean, NumColumns)
```

<a id="sym-1377289"></a>

## MIR::FType::MakeIntVector

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 171 · function

```
FType MIR::FType::MakeIntVector(int NumColumns)
```

Возвращает результат MakeVector с аргументами EScalarKind::Integer, NumColumns. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–171

```
171 Возвращает MakeVector(EScalarKind::Integer, NumColumns)
```

<a id="sym-1377290"></a>

## MIR::FType::MakeFloatVector

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 174 · function

```
FType MIR::FType::MakeFloatVector(int NumColumns)
```

Возвращает результат MakeVector с аргументами EScalarKind::Float, NumColumns. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–174

```
174 Возвращает MakeVector(EScalarKind::Float, NumColumns)
```

<a id="sym-1377291"></a>

## MIR::FType::MakeDoubleVector

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 177 · function

```
FType MIR::FType::MakeDoubleVector(int NumColumns)
```

Возвращает результат MakeVector с аргументами EScalarKind::Double, NumColumns. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–177

```
177 Возвращает MakeVector(EScalarKind::Double, NumColumns)
```

<a id="sym-1377292"></a>

## MIR::FType::MakeInt

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 180 · function

```
FType MIR::FType::MakeInt(int NumRows,int NumColumns)
```

Возвращает результат MakePrimitive с аргументами EScalarKind::Integer, NumRows, NumColumns. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–180

```
180 Возвращает MakePrimitive(EScalarKind::Integer, NumRows, NumColumns)
```

<a id="sym-1377293"></a>

## MIR::FType::MakeFloat

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 183 · function

```
FType MIR::FType::MakeFloat(int NumRows,int NumColumns)
```

Возвращает результат MakePrimitive с аргументами EScalarKind::Float, NumRows, NumColumns. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–183

```
183 Возвращает MakePrimitive(EScalarKind::Float, NumRows, NumColumns)
```

<a id="sym-1377294"></a>

## MIR::FType::MakeDouble

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 186 · function

```
FType MIR::FType::MakeDouble(int NumRows,int NumColumns)
```

Возвращает результат MakePrimitive с аргументами EScalarKind::Double, NumRows, NumColumns. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–186

```
186 Возвращает MakePrimitive(EScalarKind::Double, NumRows, NumColumns)
```

<a id="sym-1377295"></a>

## MIR::FType::MakePrimitive

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 190 · prototype

```
FType MIR::FType::MakePrimitive(EScalarKind InScalarKind,int NumRows,int NumColumns,bool bIsDoubleInverseMatrix=false)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336877)

Комментарий исходника

```
Returns a primitive type with the given kind and dimensions.
Double inverse matrix flag is only supported for EScalarKind::Double and 4x4 dimensions.
```

<a id="sym-1377296"></a>

## MIR::FType::MakeAggregate

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 193 · prototype

```
FType MIR::FType::MakeAggregate(const UMaterialAggregate * Aggregate)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336878)

Комментарий исходника

```
Returns the aggregate type associated with the given material aggregate definition.
```

<a id="sym-1377297"></a>

## MIR::FType::MakeParameterCollection

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 196 · prototype

```
FType MIR::FType::MakeParameterCollection()
```

[Разбор связанной реализации](symbols-1337.md#sym-1336879)

Комментарий исходника

```
Returns the Material Parameter Collection object type.
```

<a id="sym-1377298"></a>

## MIR::FType::MakeTexture2D

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 199 · prototype

```
FType MIR::FType::MakeTexture2D()
```

[Разбор связанной реализации](symbols-1337.md#sym-1336880)

Комментарий исходника

```
Returns the Texture2D object type.
```

<a id="sym-1377299"></a>

## MIR::FType::MakeTextureCube

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 202 · prototype

```
FType MIR::FType::MakeTextureCube()
```

[Разбор связанной реализации](symbols-1337.md#sym-1336881)

Комментарий исходника

```
Returns the TextureCube object type.
```

<a id="sym-1377300"></a>

## MIR::FType::MakeTexture2DArray

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 205 · prototype

```
FType MIR::FType::MakeTexture2DArray()
```

[Разбор связанной реализации](symbols-1337.md#sym-1336882)

Комментарий исходника

```
Returns the Texture2DArray object type.
```

<a id="sym-1377301"></a>

## MIR::FType::MakeTextureCubeArray

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 208 · prototype

```
FType MIR::FType::MakeTextureCubeArray()
```

[Разбор связанной реализации](symbols-1337.md#sym-1336883)

Комментарий исходника

```
Returns the TextureCubeArray object type.
```

<a id="sym-1377302"></a>

## MIR::FType::MakeTexture3D

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 211 · prototype

```
FType MIR::FType::MakeTexture3D()
```

[Разбор связанной реализации](symbols-1337.md#sym-1336884)

Комментарий исходника

```
Returns the Texture3D object type.
```

<a id="sym-1377303"></a>

## MIR::FType::MakeTextureExternal

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 214 · prototype

```
FType MIR::FType::MakeTextureExternal()
```

[Разбор связанной реализации](symbols-1337.md#sym-1336885)

Комментарий исходника

```
Returns the texture external object type.
```

<a id="sym-1377304"></a>

## MIR::FType::MakeVirtualTexture

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 217 · prototype

```
FType MIR::FType::MakeVirtualTexture()
```

[Разбор связанной реализации](symbols-1337.md#sym-1336886)

Комментарий исходника

```
Returns the VirtualTexture object type (for MCT_TextureVirtual, backed by UTexture).
```

<a id="sym-1377305"></a>

## MIR::FType::MakeRuntimeVirtualTexture

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 220 · prototype

```
FType MIR::FType::MakeRuntimeVirtualTexture()
```

[Разбор связанной реализации](symbols-1337.md#sym-1336887)

Комментарий исходника

```
Returns the RuntimeVirtualTexture object type.
```

<a id="sym-1377306"></a>

## MIR::FType::MakeSubstrateData

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 223 · prototype

```
FType MIR::FType::MakeSubstrateData()
```

[Разбор связанной реализации](symbols-1337.md#sym-1336888)

Комментарий исходника

```
Returns the SubstrateData object type.
```

<a id="sym-1377307"></a>

## MIR::FType::MakeVTPageTableResult

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 226 · prototype

```
FType MIR::FType::MakeVTPageTableResult()
```

[Разбор связанной реализации](symbols-1337.md#sym-1336889)

Комментарий исходника

```
Returns the VTPageTableResult object type.
```

<a id="sym-1377308"></a>

## MIR::FType::GetSpelling

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 229 · prototype

```
FString MIR::FType::GetSpelling() const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336890)

Комментарий исходника

```
Returns the this type name spelling (e.g. float4x4).
```

<a id="sym-1377309"></a>

## MIR::FType::Is

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 232 · function

```
bool MIR::FType::Is(ETypeKind InKind) const
```

Результат определяет оператор == для левого операнда Kind и правого операнда InKind.

AST · строки 232–232

```
232 Возвращает Kind == InKind
```

<a id="sym-1377310"></a>

## MIR::FType::GetKind

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 235 · function

```
ETypeKind MIR::FType::GetKind() const
```

AST · строки 235–235

```
235 Возвращает Kind
```

<a id="sym-1377311"></a>

## MIR::FType::IsPoison

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 238 · function

```
bool MIR::FType::IsPoison() const
```

Результат определяет оператор == для левого операнда Kind и правого операнда ETypeKind::Poison.

AST · строки 238–238

```
238 Возвращает Kind == ETypeKind::Poison
```

<a id="sym-1377312"></a>

## MIR::FType::IsVoid

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 241 · function

```
bool MIR::FType::IsVoid() const
```

Результат определяет оператор == для левого операнда Kind и правого операнда ETypeKind::Void.

AST · строки 241–241

```
241 Возвращает Kind == ETypeKind::Void
```

<a id="sym-1377313"></a>

## MIR::FType::IsPrimitive

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 244 · function

```
bool MIR::FType::IsPrimitive() const
```

Возвращает результат Is с аргументами ETypeKind::Primitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–244

```
244 Возвращает Is(ETypeKind::Primitive)
```

<a id="sym-1377314"></a>

## MIR::FType::IsArithmetic

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 247 · function

```
bool MIR::FType::IsArithmetic() const
```

AST · строки 247–247

```
247 Возвращает Is(ETypeKind::Primitive) && Primitive.IsArithmetic()
```

<a id="sym-1377315"></a>

## MIR::FType::IsBoolean

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 250 · function

```
bool MIR::FType::IsBoolean() const
```

AST · строки 250–250

```
250 Возвращает Is(ETypeKind::Primitive) && Primitive.IsBoolean()
```

<a id="sym-1377316"></a>

## MIR::FType::IsInteger

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 253 · function

```
bool MIR::FType::IsInteger() const
```

AST · строки 253–253

```
253 Возвращает Is(ETypeKind::Primitive) && Primitive.IsInteger()
```

<a id="sym-1377317"></a>

## MIR::FType::IsFloat

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 256 · function

```
bool MIR::FType::IsFloat() const
```

AST · строки 256–256

```
256 Возвращает Is(ETypeKind::Primitive) && Primitive.IsFloat()
```

<a id="sym-1377318"></a>

## MIR::FType::IsDouble

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 259 · function

```
bool MIR::FType::IsDouble() const
```

AST · строки 259–259

```
259 Возвращает IsPrimitive() && Primitive.IsDouble()
```

<a id="sym-1377319"></a>

## MIR::FType::IsAnyFloat

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 262 · function

```
bool MIR::FType::IsAnyFloat() const
```

AST · строки 262–262

```
262 Возвращает Is(ETypeKind::Primitive) && Primitive.IsAnyFloat()
```

<a id="sym-1377320"></a>

## MIR::FType::IsScalar

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 265 · function

```
bool MIR::FType::IsScalar() const
```

AST · строки 265–265

```
265 Возвращает Is(ETypeKind::Primitive) && Primitive.IsScalar()
```

<a id="sym-1377321"></a>

## MIR::FType::IsBoolScalar

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 268 · function

```
bool MIR::FType::IsBoolScalar() const
```

AST · строки 268–268

```
268 Возвращает Is(ETypeKind::Primitive) && Primitive.IsBoolScalar()
```

<a id="sym-1377322"></a>

## MIR::FType::IsVector

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 271 · function

```
bool MIR::FType::IsVector() const
```

AST · строки 271–271

```
271 Возвращает Is(ETypeKind::Primitive) && Primitive.IsRowVector()
```

<a id="sym-1377323"></a>

## MIR::FType::IsVector

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 274 · function

```
bool MIR::FType::IsVector(int32 NumComponents) const
```

AST · строки 274–274

```
274 Возвращает Is(ETypeKind::Primitive) && Primitive.IsRowVector() && Primitive.NumComponents() == NumComponents
```

<a id="sym-1377324"></a>

## MIR::FType::IsParameterCollection

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 277 · function

```
bool MIR::FType::IsParameterCollection() const
```

Результат определяет оператор == для левого операнда Kind и правого операнда ETypeKind::ParameterCollection.

AST · строки 277–277

```
277 Возвращает Kind == ETypeKind::ParameterCollection
```

<a id="sym-1377325"></a>

## MIR::FType::IsMatrix

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 280 · function

```
bool MIR::FType::IsMatrix() const
```

AST · строки 280–280

```
280 Возвращает Is(ETypeKind::Primitive) && Primitive.IsMatrix()
```

<a id="sym-1377326"></a>

## MIR::FType::IsTexture

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 283 · function

```
bool MIR::FType::IsTexture() const
```

AST · строки 283–283

```
283 Возвращает Kind == ETypeKind::Texture2D || Kind == ETypeKind::TextureCube || Kind == ETypeKind::Texture2DArray || Kind == ETypeKind::TextureCubeArray || Kind == ETypeKind::Texture3D || Kind == ETypeKind::VirtualTexture || Kind == ETypeKind::TextureExternal
```

<a id="sym-1377327"></a>

## MIR::FType::IsVirtualTexture

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 286 · function

```
bool MIR::FType::IsVirtualTexture() const
```

Результат определяет оператор == для левого операнда Kind и правого операнда ETypeKind::VirtualTexture.

AST · строки 286–286

```
286 Возвращает Kind == ETypeKind::VirtualTexture
```

<a id="sym-1377328"></a>

## MIR::FType::IsRuntimeVirtualTexture

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 289 · function

```
bool MIR::FType::IsRuntimeVirtualTexture() const
```

Результат определяет оператор == для левого операнда Kind и правого операнда ETypeKind::RuntimeVirtualTexture.

AST · строки 289–289

```
289 Возвращает Kind == ETypeKind::RuntimeVirtualTexture
```

<a id="sym-1377329"></a>

## MIR::FType::IsSubstrateData

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 292 · function

```
bool MIR::FType::IsSubstrateData() const
```

Результат определяет оператор == для левого операнда Kind и правого операнда ETypeKind::SubstrateData.

AST · строки 292–292

```
292 Возвращает Kind == ETypeKind::SubstrateData
```

<a id="sym-1377330"></a>

## MIR::FType::IsVTPageTableResult

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 295 · function

```
bool MIR::FType::IsVTPageTableResult() const
```

Результат определяет оператор == для левого операнда Kind и правого операнда ETypeKind::VTPageTableResult.

AST · строки 295–295

```
295 Возвращает Kind == ETypeKind::VTPageTableResult
```

<a id="sym-1377331"></a>

## MIR::FType::GetPrimitive

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 298 · function

```
FPrimitive MIR::FType::GetPrimitive() const
```

AST · строки 298–298

```
298 Вызывает check(Is(ETypeKind::Primitive))
298 Возвращает Primitive
```

<a id="sym-1377332"></a>

## MIR::FType::AsPrimitive

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 301 · function

```
TOptional<FPrimitive> MIR::FType::AsPrimitive() const
```

AST · строки 301–301

```
301 Возвращает IsPrimitive() ? Primitive : TOptional<FPrimitive>{}
```

<a id="sym-1377333"></a>

## MIR::FType::AsScalar

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 304 · function

```
TOptional<FPrimitive> MIR::FType::AsScalar() const
```

AST · строки 304–304

```
304 Возвращает IsScalar() ? Primitive : TOptional<FPrimitive>{}
```

<a id="sym-1377334"></a>

## MIR::FType::AsVector

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 307 · function

```
TOptional<FPrimitive> MIR::FType::AsVector() const
```

AST · строки 307–307

```
307 Возвращает IsVector() ? Primitive : TOptional<FPrimitive>{}
```

<a id="sym-1377335"></a>

## MIR::FType::AsMatrix

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 310 · function

```
TOptional<FPrimitive> MIR::FType::AsMatrix() const
```

AST · строки 310–310

```
310 Возвращает IsMatrix() ? Primitive : TOptional<FPrimitive>{}
```

<a id="sym-1377336"></a>

## MIR::FType::AsAggregate

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 313 · function

```
const UMaterialAggregate * MIR::FType::AsAggregate() const
```

AST · строки 313–313

```
313 Возвращает Is(ETypeKind::Aggregate) ? Aggregate : nullptr
```

<a id="sym-1377337"></a>

## MIR::FType::ToValueType

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 316 · prototype

```
UE::Shader::EValueType MIR::FType::ToValueType() const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336894)

Комментарий исходника

```
Converts this type to a corresponding UE::Shader::EValueType.
```

<a id="sym-1377338"></a>

## MIR::FType::operator ==

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 318 · prototype

```
bool MIR::FType::operator ==(FType Other) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336895)

<a id="sym-1377339"></a>

## MIR::FType::operator !=

Source/Runtime/Engine/Public/Materials/MaterialIRTypes.h, строка 319 · function

```
bool MIR::FType::operator !=(FType Other) const
```

AST · строки 319–319

```
319 Возвращает !operator==(Other)
```

<a id="sym-1377340"></a>

## MIR::FSimpleStringView::ToView

Source/Runtime/Engine/Public/Materials/MaterialIRUtils.h, строка 21 · function

```
FStringView MIR::FSimpleStringView::ToView() const
```

AST · строки 21–21

```
21 Возвращает { Ptr, Len }
```

<a id="sym-1377341"></a>

## MIR::FSimpleStringView::ToString

Source/Runtime/Engine/Public/Materials/MaterialIRUtils.h, строка 22 · function

```
FString MIR::FSimpleStringView::ToString() const
```

AST · строки 22–22

```
22 Возвращает FString{ ToView() }
```

<a id="sym-1377342"></a>

## MIR::FSimpleStringView::operator FStringView

Source/Runtime/Engine/Public/Materials/MaterialIRUtils.h, строка 23 · function

```
MIR::FSimpleStringView::operator FStringView() const
```

Возвращает результат ToView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 23–23

```
23 Возвращает ToView()
```

<a id="sym-1377343"></a>

## MIR::FSimpleStringView::operator =

Source/Runtime/Engine/Public/Materials/MaterialIRUtils.h, строка 24 · function

```
FSimpleStringView & MIR::FSimpleStringView::operator =(FStringView View)
```

Границы Ctags · строки 24–24

```
24 Записывает в Ptr значение View.GetData()
24 Записывает в Len значение View.Len()
24 Возвращает *this
```

<a id="sym-1377344"></a>

## MIR::FSimpleStringView::operator *

Source/Runtime/Engine/Public/Materials/MaterialIRUtils.h, строка 25 · function

```
const TCHAR * MIR::FSimpleStringView::operator *() const
```

AST · строки 25–25

```
25 Возвращает Ptr
```

<a id="sym-1377345"></a>

## MIR::TTemporaryArray::TTemporaryArray

Source/Runtime/Engine/Public/Materials/MaterialIRUtils.h, строка 38 · function

```
MIR::TTemporaryArray::TTemporaryArray(int32 Num)
```

AST · строки 38–42

```
39 Инициализирует — : MemMark{ FMemStack::Get() }
41 Записывает в *static_cast<TArrayView<T>*>(this) значение { (T*)FMemStack::Get().Alloc(sizeof(T) * Num, alignof(T)), Num }
```

<a id="sym-1377346"></a>

## MIR::TTemporaryArray::TTemporaryArray

Source/Runtime/Engine/Public/Materials/MaterialIRUtils.h, строка 44 · function

```
MIR::TTemporaryArray::TTemporaryArray(TConstArrayView<T> Source)
```

AST · строки 44–49

```
45 Инициализирует — : TTemporaryArray { Source.Num() }
47 Операция — static_assert(std::is_trivially_copyable_v<T>);
48 Вызывает FMemory::Memcpy(TArrayView<T>::GetData(), Source.GetData(), Source.NumBytes())
```

<a id="sym-1377347"></a>

## MIR::TTemporaryArray::operator TConstArrayView<T>

Source/Runtime/Engine/Public/Materials/MaterialIRUtils.h, строка 51 · function

```
MIR::TTemporaryArray::operator TConstArrayView<T>() const
```

Границы Ctags · строки 51–54

```
53 Возвращает { TArrayView<T>::GetData(), TArrayView<T>::Num() }
```

<a id="sym-1377348"></a>

## MIR::TTemporaryArray::Zero

Source/Runtime/Engine/Public/Materials/MaterialIRUtils.h, строка 56 · function

```
void MIR::TTemporaryArray::Zero()
```

AST · строки 56–59

```
58 Вызывает FMemory::Memzero(TArrayView<T>::GetData(), sizeof(T) * TArrayView<T>::Num())
```

<a id="sym-1377349"></a>

## MIR::ZeroArray

Source/Runtime/Engine/Public/Materials/MaterialIRUtils.h, строка 64 · function

```
void MIR::ZeroArray(TArrayView<T> Array)
```

AST · строки 64–68

```
66 Операция — static_assert(TIsTriviallyCopyAssignable<T>::Value);
67 Вызывает FMemory::Memzero(Array.GetData(), Array.Num() * sizeof(T))
```

<a id="sym-1377350"></a>

## MIR::Find

Source/Runtime/Engine/Public/Materials/MaterialIRUtils.h, строка 73 · function

```
bool MIR::Find(const TMap<TKey,TValue> & Map,const TKey & Key,TValue & OutValue)
```

AST · строки 73–80

```
75 Если (auto ValuePtr = Map.Find(Key))
76   Записывает в OutValue значение *ValuePtr
77   Возвращает true
79 Возвращает false
```

<a id="sym-1377351"></a>

## MIR::ArrayViewEquals

Source/Runtime/Engine/Public/Materials/MaterialIRUtils.h, строка 85 · function

```
bool MIR::ArrayViewEquals(TArrayView<T> A,TArrayView<T> B)
```

AST · строки 85–99

```
87 Если (A.Num() != B.Num())
89   Возвращает false
91 Цикл — for (int32 i = 0; i < A.Num(); ++i)
93   Если (!(A[i] == B[i]))
95     Возвращает false
98 Возвращает true
```

<a id="sym-1377352"></a>

## MIR::HashBytes

Source/Runtime/Engine/Public/Materials/MaterialIRUtils.h, строка 103 · prototype

```
uint32 MIR::HashBytes(const void * InPtr,uint32 Size)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336897)

Комментарий исходника

```
Computes a hash from a byte buffer using word-aligned reads and HashCombineFast.
The pointer must be 4-byte aligned.
```

<a id="sym-1377353"></a>

## MIR::ArrayViewHash

Source/Runtime/Engine/Public/Materials/MaterialIRUtils.h, строка 108 · function

```
uint32 MIR::ArrayViewHash(TArrayView<T> Array)
```

AST · строки 108–116

```
110 Объявляет — uint32 Hash = ::GetTypeHash(Array.Num());
111 Перебор — for (const T& Element : Array)
113   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Element))
115 Возвращает Hash
```

<a id="sym-1377354"></a>

## FMaterialInsights::FMaterialInsights

Source/Runtime/Engine/Public/Materials/MaterialInsights.h, строка 77 · prototype

```
FMaterialInsights::FMaterialInsights()
```

[Разбор связанной реализации](symbols-1337.md#sym-1336932)

<a id="sym-1377355"></a>

## FMaterialInsights::Empty

Source/Runtime/Engine/Public/Materials/MaterialInsights.h, строка 80 · prototype

```
void FMaterialInsights::Empty()
```

[Разбор связанной реализации](symbols-1337.md#sym-1336933)

Комментарий исходника

```
Clears all insight data.
```

<a id="sym-1377356"></a>

## FScalarParameterAtlasInstanceData::operator ==

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 44 · function

```
bool FScalarParameterAtlasInstanceData::operator ==(const FScalarParameterAtlasInstanceData & Other) const
```

AST · строки 44–50

```
46 Возвращает bIsUsedAsAtlasPosition == Other.bIsUsedAsAtlasPosition && Curve == Other.Curve && Atlas == Other.Atlas
```

<a id="sym-1377357"></a>

## FScalarParameterAtlasInstanceData::operator !=

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 51 · function

```
bool FScalarParameterAtlasInstanceData::operator !=(const FScalarParameterAtlasInstanceData & Other) const
```

AST · строки 51–54

```
53 Возвращает !((*this) == Other)
```

<a id="sym-1377358"></a>

## FScalarParameterAtlasInstanceData::FScalarParameterAtlasInstanceData

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 56 · function

```
FScalarParameterAtlasInstanceData::FScalarParameterAtlasInstanceData()
```

AST · строки 56–59

```
57 Инициализирует — : bIsUsedAsAtlasPosition(false)
58 Пустое тело функции.
```

<a id="sym-1377359"></a>

## FScalarParameterValue::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 65 · prototype

```
FScalarParameterValue::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1377360"></a>

## FScalarParameterValue::FScalarParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 84 · function

```
FScalarParameterValue::FScalarParameterValue(const FMaterialParameterInfo & InParameterInfo=FMaterialParameterInfo (),float InValue=0.0f,const FScalarParameterAtlasInstanceData & InAtlasData=FScalarParameterAtlasInstanceData ())
```

AST · строки 84–90

```
85 Инициализирует — : ParameterInfo(InParameterInfo), ParameterValue(InValue)
87 Ветка препроцессора — #if WITH_EDITORONLY_DATA
88   Записывает в AtlasData значение InAtlasData
```

<a id="sym-1377361"></a>

## FScalarParameterValue::IsOverride

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 92 · function

```
bool FScalarParameterValue::IsOverride() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 92–92

```
92 Возвращает true
```

<a id="sym-1377362"></a>

## FScalarParameterValue::IsValid

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 94 · function

```
bool FScalarParameterValue::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 94–94

```
94 Возвращает true
```

<a id="sym-1377363"></a>

## FScalarParameterValue::operator ==

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 96 · function

```
bool FScalarParameterValue::operator ==(const FScalarParameterValue & Other) const
```

AST · строки 96–102

```
98 Возвращает ParameterInfo == Other.ParameterInfo && ParameterValue == Other.ParameterValue && ExpressionGUID == Other.ExpressionGUID
```

<a id="sym-1377364"></a>

## FScalarParameterValue::operator !=

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 103 · function

```
bool FScalarParameterValue::operator !=(const FScalarParameterValue & Other) const
```

AST · строки 103–106

```
105 Возвращает !((*this) == Other)
```

<a id="sym-1377365"></a>

## FScalarParameterValue::GetValue

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 109 · function

```
ValueType FScalarParameterValue::GetValue(const FScalarParameterValue & Parameter)
```

AST · строки 109–109

```
109 Возвращает Parameter.ParameterValue
```

<a id="sym-1377366"></a>

## FScalarParameterValue::GetValue

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 111 · function

```
void FScalarParameterValue::GetValue(FMaterialParameterMetadata & OutResult) const
```

AST · строки 111–120

```
113 Записывает в OutResult.Value значение ParameterValue
114 Ветка препроцессора — #if WITH_EDITORONLY_DATA
115   Записывает в OutResult.ExpressionGuid значение ExpressionGUID
116   Записывает в OutResult.ScalarCurve значение AtlasData.Curve
117   Записывает в OutResult.ScalarAtlas значение AtlasData.Atlas
118   Записывает в OutResult.bUsedAsAtlasPosition значение AtlasData.bIsUsedAsAtlasPosition
```

<a id="sym-1377367"></a>

## FVectorParameterValue::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 127 · prototype

```
FVectorParameterValue::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1377368"></a>

## FVectorParameterValue::FVectorParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 143 · function

```
FVectorParameterValue::FVectorParameterValue(const FMaterialParameterInfo & InParameterInfo=FMaterialParameterInfo (),const FLinearColor & InValue=FLinearColor (ForceInit))
```

AST · строки 143–146

```
144 Инициализирует — : ParameterInfo(InParameterInfo), ParameterValue(InValue)
145 Пустое тело функции.
```

<a id="sym-1377369"></a>

## FVectorParameterValue::IsOverride

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 148 · function

```
bool FVectorParameterValue::IsOverride() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 148–148

```
148 Возвращает true
```

<a id="sym-1377370"></a>

## FVectorParameterValue::IsValid

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 150 · function

```
bool FVectorParameterValue::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 150–150

```
150 Возвращает true
```

<a id="sym-1377371"></a>

## FVectorParameterValue::operator ==

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 152 · function

```
bool FVectorParameterValue::operator ==(const FVectorParameterValue & Other) const
```

AST · строки 152–158

```
154 Возвращает ParameterInfo == Other.ParameterInfo && ParameterValue == Other.ParameterValue && ExpressionGUID == Other.ExpressionGUID
```

<a id="sym-1377372"></a>

## FVectorParameterValue::operator !=

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 159 · function

```
bool FVectorParameterValue::operator !=(const FVectorParameterValue & Other) const
```

AST · строки 159–162

```
161 Возвращает !((*this) == Other)
```

<a id="sym-1377373"></a>

## FVectorParameterValue::GetValue

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 165 · function

```
ValueType FVectorParameterValue::GetValue(const FVectorParameterValue & Parameter)
```

AST · строки 165–165

```
165 Возвращает Parameter.ParameterValue
```

<a id="sym-1377374"></a>

## FVectorParameterValue::GetValue

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 167 · function

```
void FVectorParameterValue::GetValue(FMaterialParameterMetadata & OutResult) const
```

AST · строки 167–173

```
169 Записывает в OutResult.Value значение ParameterValue
170 Ветка препроцессора — #if WITH_EDITORONLY_DATA
171   Записывает в OutResult.ExpressionGuid значение ExpressionGUID
```

<a id="sym-1377375"></a>

## FDoubleVectorParameterValue::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 180 · prototype

```
FDoubleVectorParameterValue::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1377376"></a>

## FDoubleVectorParameterValue::FDoubleVectorParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 192 · function

```
FDoubleVectorParameterValue::FDoubleVectorParameterValue(const FMaterialParameterInfo & InParameterInfo=FMaterialParameterInfo (),const FVector4d & InValue=FVector4d (0.f,0.f,0.f,1.f))
```

AST · строки 192–195

```
193 Инициализирует — : ParameterInfo(InParameterInfo), ParameterValue(InValue)
194 Пустое тело функции.
```

<a id="sym-1377377"></a>

## FDoubleVectorParameterValue::IsOverride

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 197 · function

```
bool FDoubleVectorParameterValue::IsOverride() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 197–197

```
197 Возвращает true
```

<a id="sym-1377378"></a>

## FDoubleVectorParameterValue::IsValid

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 199 · function

```
bool FDoubleVectorParameterValue::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 199–199

```
199 Возвращает true
```

<a id="sym-1377379"></a>

## FDoubleVectorParameterValue::operator ==

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 201 · function

```
bool FDoubleVectorParameterValue::operator ==(const FDoubleVectorParameterValue & Other) const
```

AST · строки 201–207

```
203 Возвращает ParameterInfo == Other.ParameterInfo && ParameterValue == Other.ParameterValue && ExpressionGUID == Other.ExpressionGUID
```

<a id="sym-1377380"></a>

## FDoubleVectorParameterValue::operator !=

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 208 · function

```
bool FDoubleVectorParameterValue::operator !=(const FDoubleVectorParameterValue & Other) const
```

AST · строки 208–211

```
210 Возвращает !((*this) == Other)
```

<a id="sym-1377381"></a>

## FDoubleVectorParameterValue::GetValue

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 214 · function

```
ValueType FDoubleVectorParameterValue::GetValue(const FDoubleVectorParameterValue & Parameter)
```

AST · строки 214–214

```
214 Возвращает Parameter.ParameterValue
```

<a id="sym-1377382"></a>

## FDoubleVectorParameterValue::GetValue

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 216 · function

```
void FDoubleVectorParameterValue::GetValue(FMaterialParameterMetadata & OutResult) const
```

AST · строки 216–222

```
218 Записывает в OutResult.Value значение ParameterValue
219 Ветка препроцессора — #if WITH_EDITORONLY_DATA
220   Записывает в OutResult.ExpressionGuid значение ExpressionGUID
```

<a id="sym-1377383"></a>

## FTextureParameterValue::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 229 · prototype

```
FTextureParameterValue::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1377384"></a>

## FTextureParameterValue::FTextureParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 245 · function

```
FTextureParameterValue::FTextureParameterValue(const FMaterialParameterInfo & InParameterInfo=FMaterialParameterInfo (),class UTexture * InValue=nullptr)
```

AST · строки 245–248

```
246 Инициализирует — : ParameterInfo(InParameterInfo), ParameterValue(InValue)
247 Пустое тело функции.
```

<a id="sym-1377385"></a>

## FTextureParameterValue::IsOverride

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 250 · function

```
bool FTextureParameterValue::IsOverride() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 250–250

```
250 Возвращает true
```

<a id="sym-1377386"></a>

## FTextureParameterValue::IsValid

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 252 · function

```
bool FTextureParameterValue::IsValid() const
```

AST · строки 252–252

```
252 Возвращает GetValue(*this) != nullptr
```

<a id="sym-1377387"></a>

## FTextureParameterValue::operator ==

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 254 · function

```
bool FTextureParameterValue::operator ==(const FTextureParameterValue & Other) const
```

AST · строки 254–260

```
256 Возвращает ParameterInfo == Other.ParameterInfo && ParameterValue == Other.ParameterValue && ExpressionGUID == Other.ExpressionGUID
```

<a id="sym-1377388"></a>

## FTextureParameterValue::operator !=

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 261 · function

```
bool FTextureParameterValue::operator !=(const FTextureParameterValue & Other) const
```

AST · строки 261–264

```
263 Возвращает !((*this) == Other)
```

<a id="sym-1377389"></a>

## FTextureParameterValue::GetValue

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 267 · function

```
ValueType FTextureParameterValue::GetValue(const FTextureParameterValue & Parameter)
```

AST · строки 267–267

```
267 Возвращает Parameter.ParameterValue
```

<a id="sym-1377390"></a>

## FTextureParameterValue::GetValue

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 269 · function

```
void FTextureParameterValue::GetValue(FMaterialParameterMetadata & OutResult) const
```

AST · строки 269–275

```
271 Записывает в OutResult.Value значение ParameterValue
272 Ветка препроцессора — #if WITH_EDITORONLY_DATA
273   Записывает в OutResult.ExpressionGuid значение ExpressionGUID
```

<a id="sym-1377391"></a>

## FTextureCollectionParameterValue::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 282 · prototype

```
FTextureCollectionParameterValue::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1377392"></a>

## FTextureCollectionParameterValue::FTextureCollectionParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 293 · function

```
FTextureCollectionParameterValue::FTextureCollectionParameterValue(const FMaterialParameterInfo & InParameterInfo=FMaterialParameterInfo (),UTextureCollection * InValue=nullptr)
```

AST · строки 293–296

```
294 Инициализирует — : ParameterInfo(InParameterInfo), ParameterValue(InValue)
295 Пустое тело функции.
```

<a id="sym-1377393"></a>

## FTextureCollectionParameterValue::IsOverride

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 298 · function

```
bool FTextureCollectionParameterValue::IsOverride() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 298–298

```
298 Возвращает true
```

<a id="sym-1377394"></a>

## FTextureCollectionParameterValue::IsValid

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 300 · function

```
bool FTextureCollectionParameterValue::IsValid() const
```

AST · строки 300–300

```
300 Возвращает GetValue(*this) != nullptr
```

<a id="sym-1377395"></a>

## FTextureCollectionParameterValue::operator ==

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 302 · function

```
bool FTextureCollectionParameterValue::operator ==(const FTextureCollectionParameterValue & Other) const
```

AST · строки 302–308

```
304 Возвращает ParameterInfo == Other.ParameterInfo && ParameterValue == Other.ParameterValue && ExpressionGUID == Other.ExpressionGUID
```

<a id="sym-1377396"></a>

## FTextureCollectionParameterValue::operator !=

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 309 · function

```
bool FTextureCollectionParameterValue::operator !=(const FTextureCollectionParameterValue & Other) const
```

AST · строки 309–312

```
311 Возвращает !((*this) == Other)
```

<a id="sym-1377397"></a>

## FTextureCollectionParameterValue::GetValue

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 315 · function

```
ValueType FTextureCollectionParameterValue::GetValue(const FTextureCollectionParameterValue & Parameter)
```

AST · строки 315–315

```
315 Возвращает Parameter.ParameterValue
```

<a id="sym-1377398"></a>

## FTextureCollectionParameterValue::GetValue

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 317 · function

```
void FTextureCollectionParameterValue::GetValue(FMaterialParameterMetadata & OutResult) const
```

AST · строки 317–323

```
319 Записывает в OutResult.Value значение ParameterValue
320 Ветка препроцессора — #if WITH_EDITORONLY_DATA
321   Записывает в OutResult.ExpressionGuid значение ExpressionGUID
```

<a id="sym-1377399"></a>

## FParameterCollectionParameterValue::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 330 · prototype

```
FParameterCollectionParameterValue::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1377400"></a>

## FParameterCollectionParameterValue::FParameterCollectionParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 341 · function

```
FParameterCollectionParameterValue::FParameterCollectionParameterValue(const FMaterialParameterInfo & InParameterInfo=FMaterialParameterInfo (),UMaterialParameterCollection * InValue=nullptr)
```

AST · строки 341–344

```
342 Инициализирует — : ParameterInfo(InParameterInfo), ParameterValue(InValue)
343 Пустое тело функции.
```

<a id="sym-1377401"></a>

## FParameterCollectionParameterValue::IsOverride

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 346 · function

```
bool FParameterCollectionParameterValue::IsOverride() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 346–346

```
346 Возвращает true
```

<a id="sym-1377402"></a>

## FParameterCollectionParameterValue::IsValid

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 348 · function

```
bool FParameterCollectionParameterValue::IsValid() const
```

AST · строки 348–348

```
348 Возвращает GetValue(*this) != nullptr
```

<a id="sym-1377403"></a>

## FParameterCollectionParameterValue::operator ==

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 350 · function

```
bool FParameterCollectionParameterValue::operator ==(const FParameterCollectionParameterValue & Other) const
```

AST · строки 350–356

```
352 Возвращает ParameterInfo == Other.ParameterInfo && ParameterValue == Other.ParameterValue && ExpressionGUID == Other.ExpressionGUID
```

<a id="sym-1377404"></a>

## FParameterCollectionParameterValue::operator !=

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 357 · function

```
bool FParameterCollectionParameterValue::operator !=(const FParameterCollectionParameterValue & Other) const
```

AST · строки 357–360

```
359 Возвращает !((*this) == Other)
```

<a id="sym-1377405"></a>

## FParameterCollectionParameterValue::GetValue

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 363 · function

```
ValueType FParameterCollectionParameterValue::GetValue(const FParameterCollectionParameterValue & Parameter)
```

AST · строки 363–363

```
363 Возвращает Parameter.ParameterValue
```

<a id="sym-1377406"></a>

## FParameterCollectionParameterValue::GetValue

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 365 · function

```
void FParameterCollectionParameterValue::GetValue(FMaterialParameterMetadata & OutResult) const
```

AST · строки 365–371

```
367 Записывает в OutResult.Value значение ParameterValue
368 Ветка препроцессора — #if WITH_EDITORONLY_DATA
369   Записывает в OutResult.ExpressionGuid значение ExpressionGUID
```

<a id="sym-1377407"></a>

## FRuntimeVirtualTextureParameterValue::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 378 · prototype

```
FRuntimeVirtualTextureParameterValue::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1377408"></a>

## FRuntimeVirtualTextureParameterValue::FRuntimeVirtualTextureParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 389 · function

```
FRuntimeVirtualTextureParameterValue::FRuntimeVirtualTextureParameterValue(const FMaterialParameterInfo & InParameterInfo=FMaterialParameterInfo (),class URuntimeVirtualTexture * InValue=nullptr)
```

AST · строки 389–392

```
390 Инициализирует — : ParameterInfo(InParameterInfo), ParameterValue(InValue)
391 Пустое тело функции.
```

<a id="sym-1377409"></a>

## FRuntimeVirtualTextureParameterValue::IsOverride

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 394 · function

```
bool FRuntimeVirtualTextureParameterValue::IsOverride() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 394–394

```
394 Возвращает true
```

<a id="sym-1377410"></a>

## FRuntimeVirtualTextureParameterValue::IsValid

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 396 · function

```
bool FRuntimeVirtualTextureParameterValue::IsValid() const
```

AST · строки 396–396

```
396 Возвращает GetValue(*this) != nullptr
```

<a id="sym-1377411"></a>

## FRuntimeVirtualTextureParameterValue::operator ==

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 398 · function

```
bool FRuntimeVirtualTextureParameterValue::operator ==(const FRuntimeVirtualTextureParameterValue & Other) const
```

AST · строки 398–404

```
400 Возвращает ParameterInfo == Other.ParameterInfo && ParameterValue == Other.ParameterValue && ExpressionGUID == Other.ExpressionGUID
```

<a id="sym-1377412"></a>

## FRuntimeVirtualTextureParameterValue::operator !=

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 405 · function

```
bool FRuntimeVirtualTextureParameterValue::operator !=(const FRuntimeVirtualTextureParameterValue & Other) const
```

AST · строки 405–408

```
407 Возвращает !((*this) == Other)
```

<a id="sym-1377413"></a>

## FRuntimeVirtualTextureParameterValue::GetValue

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 411 · function

```
ValueType FRuntimeVirtualTextureParameterValue::GetValue(const FRuntimeVirtualTextureParameterValue & Parameter)
```

AST · строки 411–411

```
411 Возвращает Parameter.ParameterValue
```

<a id="sym-1377414"></a>

## FRuntimeVirtualTextureParameterValue::GetValue

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 413 · function

```
void FRuntimeVirtualTextureParameterValue::GetValue(FMaterialParameterMetadata & OutResult) const
```

AST · строки 413–419

```
415 Записывает в OutResult.Value значение ParameterValue
416 Ветка препроцессора — #if WITH_EDITORONLY_DATA
417   Записывает в OutResult.ExpressionGuid значение ExpressionGUID
```

<a id="sym-1377415"></a>

## FSparseVolumeTextureParameterValue::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 426 · prototype

```
FSparseVolumeTextureParameterValue::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1377416"></a>

## FSparseVolumeTextureParameterValue::FSparseVolumeTextureParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 437 · function

```
FSparseVolumeTextureParameterValue::FSparseVolumeTextureParameterValue(const FMaterialParameterInfo & InParameterInfo=FMaterialParameterInfo (),class USparseVolumeTexture * InValue=nullptr)
```

AST · строки 437–440

```
438 Инициализирует — : ParameterInfo(InParameterInfo), ParameterValue(InValue)
439 Пустое тело функции.
```

<a id="sym-1377417"></a>

## FSparseVolumeTextureParameterValue::IsOverride

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 442 · function

```
bool FSparseVolumeTextureParameterValue::IsOverride() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 442–442

```
442 Возвращает true
```

<a id="sym-1377418"></a>

## FSparseVolumeTextureParameterValue::IsValid

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 444 · function

```
bool FSparseVolumeTextureParameterValue::IsValid() const
```

AST · строки 444–444

```
444 Возвращает GetValue(*this) != nullptr
```

<a id="sym-1377419"></a>

## FSparseVolumeTextureParameterValue::operator ==

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 446 · function

```
bool FSparseVolumeTextureParameterValue::operator ==(const FSparseVolumeTextureParameterValue & Other) const
```

AST · строки 446–452

```
448 Возвращает ParameterInfo == Other.ParameterInfo && ParameterValue == Other.ParameterValue && ExpressionGUID == Other.ExpressionGUID
```

<a id="sym-1377420"></a>

## FSparseVolumeTextureParameterValue::operator !=

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 453 · function

```
bool FSparseVolumeTextureParameterValue::operator !=(const FSparseVolumeTextureParameterValue & Other) const
```

AST · строки 453–456

```
455 Возвращает !((*this) == Other)
```

<a id="sym-1377421"></a>

## FSparseVolumeTextureParameterValue::GetValue

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 459 · function

```
ValueType FSparseVolumeTextureParameterValue::GetValue(const FSparseVolumeTextureParameterValue & Parameter)
```

AST · строки 459–459

```
459 Возвращает Parameter.ParameterValue
```

<a id="sym-1377422"></a>

## FSparseVolumeTextureParameterValue::GetValue

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 461 · function

```
void FSparseVolumeTextureParameterValue::GetValue(FMaterialParameterMetadata & OutResult) const
```

AST · строки 461–467

```
463 Записывает в OutResult.Value значение ParameterValue
464 Ветка препроцессора — #if WITH_EDITORONLY_DATA
465   Записывает в OutResult.ExpressionGuid значение ExpressionGUID
```

<a id="sym-1377423"></a>

## FFontParameterValue::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 474 · prototype

```
FFontParameterValue::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1377424"></a>

## FFontParameterValue::FFontParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 493 · function

```
FFontParameterValue::FFontParameterValue(const FMaterialParameterInfo & InParameterInfo=FMaterialParameterInfo (),class UFont * InFont=nullptr,int32 InPage=0)
```

AST · строки 493–496

```
494 Инициализирует — : ParameterInfo(InParameterInfo), FontValue(InFont), FontPage(InPage)
495 Пустое тело функции.
```

<a id="sym-1377425"></a>

## FFontParameterValue::IsOverride

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 498 · function

```
bool FFontParameterValue::IsOverride() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 498–498

```
498 Возвращает true
```

<a id="sym-1377426"></a>

## FFontParameterValue::IsValid

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 500 · function

```
bool FFontParameterValue::IsValid() const
```

AST · строки 500–500

```
500 Возвращает GetValue(*this) != nullptr
```

<a id="sym-1377427"></a>

## FFontParameterValue::operator ==

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 502 · function

```
bool FFontParameterValue::operator ==(const FFontParameterValue & Other) const
```

AST · строки 502–509

```
504 Возвращает ParameterInfo == Other.ParameterInfo && FontValue == Other.FontValue && FontPage == Other.FontPage && ExpressionGUID == Other.ExpressionGUID
```

<a id="sym-1377428"></a>

## FFontParameterValue::operator !=

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 510 · function

```
bool FFontParameterValue::operator !=(const FFontParameterValue & Other) const
```

AST · строки 510–513

```
512 Возвращает !((*this) == Other)
```

<a id="sym-1377429"></a>

## FFontParameterValue::GetValue

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 516 · prototype

```
ValueType FFontParameterValue::GetValue(const FFontParameterValue & Parameter)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336940)

<a id="sym-1377430"></a>

## FFontParameterValue::GetValue

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 518 · function

```
void FFontParameterValue::GetValue(FMaterialParameterMetadata & OutResult) const
```

AST · строки 518–524

```
520 Записывает в OutResult.Value значение FMaterialParameterValue(FontValue, FontPage)
521 Ветка препроцессора — #if WITH_EDITORONLY_DATA
522   Записывает в OutResult.ExpressionGuid значение ExpressionGUID
```

<a id="sym-1377431"></a>

## FUserSceneTextureOverride::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 530 · prototype

```
FUserSceneTextureOverride::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1377432"></a>

## CompareValueArraysByExpressionGUID

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 549 · function

```
bool CompareValueArraysByExpressionGUID(const TArray<T> & InA,const TArray<T> & InB)
```

AST · строки 549–564

```
551 Если (InA.Num() != InB.Num())
553   Возвращает false
555 Если (!InA.Num())
557   Возвращает true
559 Объявляет — TArray<T> AA(InA);
560 Объявляет — TArray<T> BB(InB);
561 Вызывает AA.Sort([](const T& A, const T& B) { return B.ExpressionGUID < A.ExpressionGUID; })
562 Вызывает BB.Sort([](const T& A, const T& B) { return B.ExpressionGUID < A.ExpressionGUID; })
563 Возвращает AA == BB
```

<a id="sym-1377433"></a>

## CompareValueArraysByExpressionGUID::__anon6d622c760102

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 561 · function

```
CompareValueArraysByExpressionGUID::__anon6d622c760102(const T& A, const T& B)
```

Лямбда AST · строки 561–561

```
561 Захват лямбды — []
561 Возвращает B.ExpressionGUID < A.ExpressionGUID
```

<a id="sym-1377434"></a>

## CompareValueArraysByExpressionGUID::__anon6d622c760202

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 562 · function

```
CompareValueArraysByExpressionGUID::__anon6d622c760202(const T& A, const T& B)
```

Лямбда AST · строки 562–562

```
562 Захват лямбды — []
562 Возвращает B.ExpressionGUID < A.ExpressionGUID
```

<a id="sym-1377435"></a>

## FMaterialInstanceCachedData::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 569 · prototype

```
FMaterialInstanceCachedData::GENERATED_USTRUCT_BODY() const
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1377436"></a>

## FMaterialInstanceCachedData::InitializeForConstant

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 574 · prototype

```
void FMaterialInstanceCachedData::InitializeForConstant(const FMaterialLayersFunctions * Layers,const FMaterialLayersFunctions * ParentLayers)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337223)

<a id="sym-1377437"></a>

## FMaterialInstanceCachedData::InitializeForDynamic

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 576 · prototype

```
void FMaterialInstanceCachedData::InitializeForDynamic(const FMaterialLayersFunctions * ParentLayers)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337229)

<a id="sym-1377438"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 592 · prototype

```
ENUM_CLASS_FLAGS(EMaterialInstanceClearParameterFlag)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1377439"></a>

## FMaterialInstanceParameterUpdateContext::FMaterialInstanceParameterUpdateContext

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 598 · prototype

```
FMaterialInstanceParameterUpdateContext::FMaterialInstanceParameterUpdateContext(UMaterialInstance * InInstance,EMaterialInstanceClearParameterFlag ClearFlags=EMaterialInstanceClearParameterFlag::None)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337086)

<a id="sym-1377440"></a>

## FMaterialInstanceParameterUpdateContext::~FMaterialInstanceParameterUpdateContext

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 599 · prototype

```
FMaterialInstanceParameterUpdateContext::~FMaterialInstanceParameterUpdateContext()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337087)

<a id="sym-1377441"></a>

## FMaterialInstanceParameterUpdateContext::GetStaticParameters

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 601 · function

```
FStaticParameterSet & FMaterialInstanceParameterUpdateContext::GetStaticParameters()
```

Границы Ctags · строки 601–601

```
601 Возвращает StaticParameters
```

<a id="sym-1377442"></a>

## FMaterialInstanceParameterUpdateContext::SetParameterValueEditorOnly

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 603 · prototype

```
void FMaterialInstanceParameterUpdateContext::SetParameterValueEditorOnly(const FMaterialParameterInfo & ParameterInfo,const FMaterialParameterMetadata & Meta,EMaterialSetParameterValueFlags Flags=EMaterialSetParameterValueFlags::None)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337088)

<a id="sym-1377443"></a>

## FMaterialInstanceParameterUpdateContext::SetForceStaticPermutationUpdate

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 604 · prototype

```
void FMaterialInstanceParameterUpdateContext::SetForceStaticPermutationUpdate(bool bValue)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337089)

<a id="sym-1377444"></a>

## FMaterialInstanceParameterUpdateContext::SetBasePropertyOverrides

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 605 · prototype

```
void FMaterialInstanceParameterUpdateContext::SetBasePropertyOverrides(const FMaterialInstanceBasePropertyOverrides & InValue)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337090)

<a id="sym-1377445"></a>

## FMaterialInstanceParameterUpdateContext::SetMaterialLayers

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 606 · prototype

```
void FMaterialInstanceParameterUpdateContext::SetMaterialLayers(const FMaterialLayersFunctions & InValue)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337091)

<a id="sym-1377446"></a>

## UMaterialInstance::GetEditorOnlyDataClass

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 631 · function

```
const UClass * UMaterialInstance::GetEditorOnlyDataClass() const
```

Возвращает результат UMaterialInstanceEditorOnlyData::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 631–631

```
631 Возвращает UMaterialInstanceEditorOnlyData::StaticClass()
```

<a id="sym-1377447"></a>

## UMaterialInstance::GetEditorOnlyData

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 633 · function

```
UMaterialInstanceEditorOnlyData * UMaterialInstance::GetEditorOnlyData()
```

AST · строки 633–633

```
633 Возвращает CastChecked<UMaterialInstanceEditorOnlyData>(Super::GetEditorOnlyData(), ECastCheckedType::NullAllowed)
```

<a id="sym-1377448"></a>

## UMaterialInstance::GetEditorOnlyData

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 634 · function

```
const UMaterialInstanceEditorOnlyData * UMaterialInstance::GetEditorOnlyData() const
```

AST · строки 634–634

```
634 Возвращает CastChecked<UMaterialInstanceEditorOnlyData>(Super::GetEditorOnlyData(), ECastCheckedType::NullAllowed)
```

<a id="sym-1377449"></a>

## UMaterialInstance::GetEditorOnlyStaticParameters

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 654 · prototype

```
const FStaticParameterSetEditorOnlyData & UMaterialInstance::GetEditorOnlyStaticParameters() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337177)

<a id="sym-1377450"></a>

## UMaterialInstance::HasStaticParameters

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 662 · prototype

```
bool UMaterialInstance::HasStaticParameters() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337173)

Комментарий исходника

```
Gets static parameter set for this material.

@returns Static parameter set.
```

<a id="sym-1377451"></a>

## UMaterialInstance::GetStaticParameters

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 663 · prototype

```
FStaticParameterSet UMaterialInstance::GetStaticParameters() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337174)

<a id="sym-1377452"></a>

## UMaterialInstance::GetCachedInstanceData

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 665 · function

```
const FMaterialInstanceCachedData & UMaterialInstance::GetCachedInstanceData() const
```

Границы Ctags · строки 665–665

```
665 Возвращает CachedData ? *CachedData : FMaterialInstanceCachedData::EmptyData
```

<a id="sym-1377453"></a>

## UMaterialInstance::GetReentrantFlag

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 750 · function

```
bool UMaterialInstance::GetReentrantFlag(bool bIsInGameThread=IsInGameThread ()) const
```

AST · строки 750–759

```
752 Ветка препроцессора — #if WITH_EDITOR
753   Если (!IsInParallelGameThread())
755     Возвращает ReentrantFlag[bIsInGameThread ? 0 : 1]
758 Возвращает false
```

<a id="sym-1377454"></a>

## UMaterialInstance::SetReentrantFlag

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 761 · function

```
void UMaterialInstance::SetReentrantFlag(const bool bValue,bool bIsInGameThread=IsInGameThread ())
```

AST · строки 761–769

```
763 Ветка препроцессора — #if WITH_EDITOR
764   Если (!IsInParallelGameThread())
766     Записывает в ReentrantFlag[bIsInGameThread ? 0 : 1] значение bValue
```

<a id="sym-1377455"></a>

## UMaterialInstance::OnCookEvent

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 835 · prototype

```
void UMaterialInstance::OnCookEvent(UE::Cook::ECookEvent CookEvent,UE::Cook::FCookEventContext & CookContext)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337179)

<a id="sym-1377456"></a>

## UMaterialInstance::GetTextureDensity

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 837 · prototype

```
float UMaterialInstance::GetTextureDensity(FName TextureName,const struct FMeshUVChannelInfo & UVChannelData) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337181)

<a id="sym-1377457"></a>

## UMaterialInstance::CalculateTexturesSamplingInfo

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 838 · prototype

```
bool UMaterialInstance::CalculateTexturesSamplingInfo(UTexture * Texture,FTextureSamplingInfo & OutTextureSamplingInfo) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337180)

<a id="sym-1377458"></a>

## UMaterialInstance::Equivalent

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 841 · prototype

```
bool UMaterialInstance::Equivalent(const UMaterialInstance * CompareTo) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337182)

<a id="sym-1377459"></a>

## UMaterialInstance::IsRedundant

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 845 · prototype

```
bool UMaterialInstance::IsRedundant() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337183)

Комментарий исходника

```
Returns true if using this material instance would be equivalent to using its parent.
i.e. no parameters/etc of any kind have been set.
```

<a id="sym-1377460"></a>

## UMaterialInstance::FTextureParameterOverride::FTextureParameterOverride

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 888 · function

```
UMaterialInstance::FTextureParameterOverride::FTextureParameterOverride(UTexture * InPreviousTexture,UTexture * InOverrideTexture)
```

AST · строки 888–891

```
889 Инициализирует — : PreviousTexture(InPreviousTexture) , OverrideTexture(InOverrideTexture)
891 Пустое тело функции.
```

<a id="sym-1377461"></a>

## UMaterialInstance::OverrideTextureParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 900 · prototype

```
void UMaterialInstance::OverrideTextureParameterValue(const UTexture * InTextureToOverride,UTexture * OverrideTexture)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337194)

Комментарий исходника

```
Helper for setting an override texture
```

<a id="sym-1377462"></a>

## UMaterialInstance::OverrideTextureParameterValueInternal

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 901 · prototype

```
TObjectPtr<UTexture> UMaterialInstance::OverrideTextureParameterValueInternal(const UTexture * InTextureToOverride,UTexture * OverrideTexture)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337196)

<a id="sym-1377463"></a>

## UMaterialInstance::ResetAllTextureParameterOverrides

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 902 · prototype

```
void UMaterialInstance::ResetAllTextureParameterOverrides()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337197)

<a id="sym-1377464"></a>

## UMaterialInstance::~UMaterialInstance

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 905 · prototype

```
UMaterialInstance::~UMaterialInstance()
```

[Разбор связанной реализации](symbols-1337.md#sym-1336974)

<a id="sym-1377465"></a>

## UMaterialInstance::GetMaterial

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 908 · prototype

```
UMaterial * UMaterialInstance::GetMaterial()
```

[Разбор связанной реализации](symbols-1337.md#sym-1336977)

Комментарий исходника

```
Begin UMaterialInterface interface.
```

<a id="sym-1377466"></a>

## UMaterialInstance::GetMaterial

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 909 · prototype

```
const UMaterial * UMaterialInstance::GetMaterial() const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336975)

<a id="sym-1377467"></a>

## UMaterialInstance::GetMaterial_Concurrent

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 910 · prototype

```
const UMaterial * UMaterialInstance::GetMaterial_Concurrent(TMicRecursionGuard RecursionGuard=TMicRecursionGuard ()) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336976)

<a id="sym-1377468"></a>

## UMaterialInstance::GetMaterialInheritanceChain

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 911 · prototype

```
void UMaterialInstance::GetMaterialInheritanceChain(FMaterialInheritanceChain & OutChain) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336978)

<a id="sym-1377469"></a>

## UMaterialInstance::GetCachedExpressionData

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 912 · prototype

```
const FMaterialCachedExpressionData & UMaterialInstance::GetCachedExpressionData(TMicRecursionGuard RecursionGuard=TMicRecursionGuard ()) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336979)

<a id="sym-1377470"></a>

## UMaterialInstance::AllocatePermutationResource

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 913 · prototype

```
FMaterialResource * UMaterialInstance::AllocatePermutationResource()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337051)

<a id="sym-1377471"></a>

## UMaterialInstance::GetMaterialResource

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 914 · prototype

```
FMaterialResource * UMaterialInstance::GetMaterialResource(EShaderPlatform InShaderPlatform,EMaterialQualityLevel::Type QualityLevel=EMaterialQualityLevel::Num)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337026)

<a id="sym-1377472"></a>

## UMaterialInstance::GetMaterialResource

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 915 · prototype

```
const FMaterialResource * UMaterialInstance::GetMaterialResource(EShaderPlatform InShaderPlatform,EMaterialQualityLevel::Type QualityLevel=EMaterialQualityLevel::Num) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337032)

<a id="sym-1377473"></a>

## UMaterialInstance::GetParameterOverrideValue

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 917 · prototype

```
bool UMaterialInstance::GetParameterOverrideValue(EMaterialParameterType Type,const FMemoryImageMaterialParameterInfo & ParameterInfo,FMaterialParameterMetadata & OutValue) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336980)

<a id="sym-1377474"></a>

## UMaterialInstance::GetParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 918 · prototype

```
bool UMaterialInstance::GetParameterValue(EMaterialParameterType Type,const FMemoryImageMaterialParameterInfo & ParameterInfo,FMaterialParameterMetadata & OutValue,EMaterialGetParameterValueFlags Flags=EMaterialGetParameterValueFlags::Default) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336981)

<a id="sym-1377475"></a>

## UMaterialInstance::GetUsedTextures

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 920 · prototype

```
void UMaterialInstance::GetUsedTextures(TArray<UTexture * > & OutTextures,TOptional<EMaterialQualityLevel::Type> InSpecificQualityLevel=TOptional<EMaterialQualityLevel::Type> (),TOptional<EShaderPlatform> InSpecificShaderPlatform=TOptional<EShaderPlatform> ()) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336988)

<a id="sym-1377476"></a>

## UMaterialInstance::GetUsedTexturesAndIndices

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 921 · prototype

```
void UMaterialInstance::GetUsedTexturesAndIndices(TArray<UTexture * > & OutTextures,TArray<TArray<int32>> & OutIndices,EMaterialQualityLevel::Type QualityLevel,EShaderPlatform InShaderPlatform) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336992)

<a id="sym-1377477"></a>

## UMaterialInstance::GetTextureParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 922 · prototype

```
bool UMaterialInstance::GetTextureParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,class UTexture * & OutValue,bool bOveriddenOnly=false) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337198)

<a id="sym-1377478"></a>

## UMaterialInstance::GetTextureCollectionParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 923 · prototype

```
bool UMaterialInstance::GetTextureCollectionParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,class UTextureCollection * & OutValue,bool bOveriddenOnly=false) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337199)

<a id="sym-1377479"></a>

## UMaterialInstance::OverrideTexture

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 924 · prototype

```
void UMaterialInstance::OverrideTexture(const UTexture * InTextureToOverride,UTexture * OverrideTexture,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336993)

<a id="sym-1377480"></a>

## UMaterialInstance::SetNumericParameterDefault

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 925 · prototype

```
void UMaterialInstance::SetNumericParameterDefault(EMaterialParameterType Type,const FHashedMaterialParameterInfo & ParameterInfo,const UE::Shader::FValue & Value,EShaderPlatform InShaderPlatform)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336995)

<a id="sym-1377481"></a>

## UMaterialInstance::ClearNumericParameterDefault

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 926 · prototype

```
void UMaterialInstance::ClearNumericParameterDefault(EMaterialParameterType Type,const FHashedMaterialParameterInfo & ParameterInfo,EShaderPlatform InShaderPlatform)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336996)

<a id="sym-1377482"></a>

## UMaterialInstance::GetUsageFlags

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 927 · prototype

```
uint32 UMaterialInstance::GetUsageFlags() const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336997)

<a id="sym-1377483"></a>

## UMaterialInstance::GetUsageByFlag

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 928 · prototype

```
bool UMaterialInstance::GetUsageByFlag(const EMaterialUsage Usage) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336998)

<a id="sym-1377484"></a>

## UMaterialInstance::SetMaterialUsage

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 929 · prototype

```
bool UMaterialInstance::SetMaterialUsage(EMaterialUsage Usage)
```

[Разбор связанной реализации](symbols-1337.md#sym-1337000)

<a id="sym-1377485"></a>

## UMaterialInstance::GetMaterialLayers

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 930 · prototype

```
bool UMaterialInstance::GetMaterialLayers(FMaterialLayersFunctions & OutLayers,TMicRecursionGuard RecursionGuard=TMicRecursionGuard ()) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337062)

<a id="sym-1377486"></a>

## UMaterialInstance::IsDependent

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 931 · prototype

```
bool UMaterialInstance::IsDependent(UMaterialInterface * TestDependency)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337002)

<a id="sym-1377487"></a>

## UMaterialInstance::IsDependent_Concurrent

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 932 · prototype

```
bool UMaterialInstance::IsDependent_Concurrent(UMaterialInterface * TestDependency,TMicRecursionGuard RecursionGuard)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337003)

<a id="sym-1377488"></a>

## UMaterialInstance::GetDependencies

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 933 · prototype

```
void UMaterialInstance::GetDependencies(TSet<UMaterialInterface * > & Dependencies)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337001)

<a id="sym-1377489"></a>

## UMaterialInstance::GetRenderProxy

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 935 · prototype

```
FMaterialRenderProxy * UMaterialInstance::GetRenderProxy() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337033)

<a id="sym-1377490"></a>

## UMaterialInstance::GetInstanceRenderProxy

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 936 · function

```
FMaterialInstanceRenderProxy * UMaterialInstance::GetInstanceRenderProxy() const
```

AST · строки 936–936

```
936 Возвращает RenderProxy
```

<a id="sym-1377491"></a>

## UMaterialInstance::GetPhysicalMaterial

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 938 · prototype

```
UPhysicalMaterial * UMaterialInstance::GetPhysicalMaterial() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337034)

<a id="sym-1377492"></a>

## UMaterialInstance::GetPhysicalMaterialMask

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 939 · prototype

```
UPhysicalMaterialMask * UMaterialInstance::GetPhysicalMaterialMask() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337035)

<a id="sym-1377493"></a>

## UMaterialInstance::GetPhysicalMaterialFromMap

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 940 · prototype

```
UPhysicalMaterial * UMaterialInstance::GetPhysicalMaterialFromMap(int32 Index) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337036)

<a id="sym-1377494"></a>

## UMaterialInstance::GetNaniteOverride

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 941 · prototype

```
UMaterialInterface * UMaterialInstance::GetNaniteOverride(TMicRecursionGuard RecursionGuard=TMicRecursionGuard ()) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337037)

<a id="sym-1377495"></a>

## UMaterialInstance::UpdateLightmassTextureTracking

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 942 · prototype

```
bool UMaterialInstance::UpdateLightmassTextureTracking()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337121)

<a id="sym-1377496"></a>

## UMaterialInstance::GetCastShadowAsMasked

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 943 · prototype

```
bool UMaterialInstance::GetCastShadowAsMasked() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337122)

<a id="sym-1377497"></a>

## UMaterialInstance::GetEmissiveBoost

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 944 · prototype

```
float UMaterialInstance::GetEmissiveBoost() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337123)

<a id="sym-1377498"></a>

## UMaterialInstance::GetDiffuseBoost

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 945 · prototype

```
float UMaterialInstance::GetDiffuseBoost() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337124)

<a id="sym-1377499"></a>

## UMaterialInstance::GetExportResolutionScale

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 946 · prototype

```
float UMaterialInstance::GetExportResolutionScale() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337125)

<a id="sym-1377500"></a>

## UMaterialInstance::GetGroupSortPriority

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 948 · prototype

```
bool UMaterialInstance::GetGroupSortPriority(const FString & InGroupName,int32 & OutSortPriority) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337126)

<a id="sym-1377501"></a>

## UMaterialInstance::GetTexturesInPropertyChain

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 949 · prototype

```
bool UMaterialInstance::GetTexturesInPropertyChain(EMaterialProperty InProperty,TArray<UTexture * > & OutTextures,TArray<FName> * OutTextureParamNames,struct FStaticParameterSet * InStaticParameterSet,ERHIFeatureLevel::Type InFeatureLevel,EMaterialQualityLevel::Type InQuality)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337127)

<a id="sym-1377502"></a>

## UMaterialInstance::SetMaterialLayers

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 952 · prototype

```
bool UMaterialInstance::SetMaterialLayers(const FMaterialLayersFunctions & LayersValue)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337065)

<a id="sym-1377503"></a>

## UMaterialInstance::RecacheUniformExpressions

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 954 · prototype

```
void UMaterialInstance::RecacheUniformExpressions(bool bRecreateUniformBuffer) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337117)

<a id="sym-1377504"></a>

## UMaterialInstance::GetRefractionSettings

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 955 · prototype

```
bool UMaterialInstance::GetRefractionSettings(float & OutBiasValue) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336982)

<a id="sym-1377505"></a>

## UMaterialInstance::GetUserSceneTextureOverride

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 956 · prototype

```
bool UMaterialInstance::GetUserSceneTextureOverride(FName & InOutName) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336983)

<a id="sym-1377506"></a>

## UMaterialInstance::GetBlendableLocation

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 957 · prototype

```
EBlendableLocation UMaterialInstance::GetBlendableLocation(const UMaterial * Base) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336984)

<a id="sym-1377507"></a>

## UMaterialInstance::GetBlendablePriority

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 958 · prototype

```
int32 UMaterialInstance::GetBlendablePriority(const UMaterial * Base) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336985)

<a id="sym-1377508"></a>

## UMaterialInstance::PrecachePSOs

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 960 · prototype

```
FGraphEventArray UMaterialInstance::PrecachePSOs(const FPSOPrecacheVertexFactoryDataList & VertexFactoryDataList,const FPSOPrecacheParams & PreCacheParams,EPSOPrecachePriority Priority,TArray<FMaterialPSOPrecacheRequestID> & OutMaterialPSORequestIDs)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337060)

<a id="sym-1377509"></a>

## UMaterialInstance::ForceRecompileForRendering

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 964 · prototype

```
void UMaterialInstance::ForceRecompileForRendering(EMaterialShaderPrecompileMode CompileMode=EMaterialShaderPrecompileMode::Default)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337045)

<a id="sym-1377510"></a>

## UMaterialInstance::GetOpacityMaskClipValue

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 967 · prototype

```
float UMaterialInstance::GetOpacityMaskClipValue() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337136)

<a id="sym-1377511"></a>

## UMaterialInstance::GetCastDynamicShadowAsMasked

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 968 · prototype

```
bool UMaterialInstance::GetCastDynamicShadowAsMasked() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337137)

<a id="sym-1377512"></a>

## UMaterialInstance::GetBlendMode

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 969 · prototype

```
EBlendMode UMaterialInstance::GetBlendMode() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337138)

<a id="sym-1377513"></a>

## UMaterialInstance::GetShadingModels

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 970 · prototype

```
FMaterialShadingModelField UMaterialInstance::GetShadingModels() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337139)

<a id="sym-1377514"></a>

## UMaterialInstance::IsShadingModelFromMaterialExpression

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 971 · prototype

```
bool UMaterialInstance::IsShadingModelFromMaterialExpression() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337140)

<a id="sym-1377515"></a>

## UMaterialInstance::IsTwoSided

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 972 · prototype

```
bool UMaterialInstance::IsTwoSided() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337141)

<a id="sym-1377516"></a>

## UMaterialInstance::IsThinSurface

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 973 · prototype

```
bool UMaterialInstance::IsThinSurface() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337142)

<a id="sym-1377517"></a>

## UMaterialInstance::IsTranslucencyWritingVelocity

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 974 · prototype

```
bool UMaterialInstance::IsTranslucencyWritingVelocity() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337143)

<a id="sym-1377518"></a>

## UMaterialInstance::IsTranslucencyVelocityFromDepth

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 975 · prototype

```
bool UMaterialInstance::IsTranslucencyVelocityFromDepth() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337144)

<a id="sym-1377519"></a>

## UMaterialInstance::IsDitheredLODTransition

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 976 · prototype

```
bool UMaterialInstance::IsDitheredLODTransition() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337145)

<a id="sym-1377520"></a>

## UMaterialInstance::IsMasked

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 977 · prototype

```
bool UMaterialInstance::IsMasked() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337156)

<a id="sym-1377521"></a>

## UMaterialInstance::WritesToRuntimeVirtualTexture

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 978 · prototype

```
bool UMaterialInstance::WritesToRuntimeVirtualTexture() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337029)

<a id="sym-1377522"></a>

## UMaterialInstance::HasMeshPaintTexture

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 979 · prototype

```
bool UMaterialInstance::HasMeshPaintTexture() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337030)

<a id="sym-1377523"></a>

## UMaterialInstance::HasCustomPrimitiveData

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 980 · prototype

```
bool UMaterialInstance::HasCustomPrimitiveData() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337031)

<a id="sym-1377524"></a>

## UMaterialInstance::GetDisplacementScaling

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 981 · prototype

```
FDisplacementScaling UMaterialInstance::GetDisplacementScaling() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337146)

<a id="sym-1377525"></a>

## UMaterialInstance::IsDisplacementFadeEnabled

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 982 · prototype

```
bool UMaterialInstance::IsDisplacementFadeEnabled() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337147)

<a id="sym-1377526"></a>

## UMaterialInstance::GetDisplacementFadeRange

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 983 · prototype

```
FDisplacementFadeRange UMaterialInstance::GetDisplacementFadeRange() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337148)

<a id="sym-1377527"></a>

## UMaterialInstance::GetMaxWorldPositionOffsetDisplacement

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 984 · prototype

```
float UMaterialInstance::GetMaxWorldPositionOffsetDisplacement() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337149)

<a id="sym-1377528"></a>

## UMaterialInstance::ShouldAlwaysEvaluateWorldPositionOffset

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 985 · prototype

```
bool UMaterialInstance::ShouldAlwaysEvaluateWorldPositionOffset() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337150)

<a id="sym-1377529"></a>

## UMaterialInstance::IsDeferredDecal

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 986 · prototype

```
bool UMaterialInstance::IsDeferredDecal() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337151)

<a id="sym-1377530"></a>

## UMaterialInstance::IsUIMaterial

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 987 · prototype

```
bool UMaterialInstance::IsUIMaterial() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337152)

<a id="sym-1377531"></a>

## UMaterialInstance::IsPostProcessMaterial

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 988 · prototype

```
bool UMaterialInstance::IsPostProcessMaterial() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337153)

<a id="sym-1377532"></a>

## UMaterialInstance::IsLightFunctionMaterial

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 989 · prototype

```
bool UMaterialInstance::IsLightFunctionMaterial() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337154)

<a id="sym-1377533"></a>

## UMaterialInstance::HasVertexInterpolator

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 990 · prototype

```
bool UMaterialInstance::HasVertexInterpolator() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337027)

<a id="sym-1377534"></a>

## UMaterialInstance::HasCustomizedUVs

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 991 · prototype

```
bool UMaterialInstance::HasCustomizedUVs() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337028)

<a id="sym-1377535"></a>

## UMaterialInstance::HasPixelAnimation

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 992 · prototype

```
bool UMaterialInstance::HasPixelAnimation() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337155)

<a id="sym-1377536"></a>

## UMaterialInstance::GetSubsurfaceProfile_Internal

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 993 · prototype

```
USubsurfaceProfile * UMaterialInstance::GetSubsurfaceProfile_Internal() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337158)

<a id="sym-1377537"></a>

## UMaterialInstance::GetSubsurfaceProfileRoot_Internal

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 994 · prototype

```
USubsurfaceProfile * UMaterialInstance::GetSubsurfaceProfileRoot_Internal() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337159)

<a id="sym-1377538"></a>

## UMaterialInstance::NumSubsurfaceProfileRoot_Internal

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 995 · prototype

```
uint32 UMaterialInstance::NumSubsurfaceProfileRoot_Internal() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337160)

<a id="sym-1377539"></a>

## UMaterialInstance::GetSubsurfaceProfileRoot_Internal

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 996 · prototype

```
USubsurfaceProfile * UMaterialInstance::GetSubsurfaceProfileRoot_Internal(uint32 Index) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337161)

<a id="sym-1377540"></a>

## UMaterialInstance::GetSubsurfaceProfileOverride_Internal

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 997 · prototype

```
USubsurfaceProfile * UMaterialInstance::GetSubsurfaceProfileOverride_Internal() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337162)

<a id="sym-1377541"></a>

## UMaterialInstance::NumSpecularProfile_Internal

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 998 · prototype

```
uint32 UMaterialInstance::NumSpecularProfile_Internal() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337163)

<a id="sym-1377542"></a>

## UMaterialInstance::GetSpecularProfile_Internal

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 999 · prototype

```
USpecularProfile * UMaterialInstance::GetSpecularProfile_Internal(uint32 Index) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337164)

<a id="sym-1377543"></a>

## UMaterialInstance::GetSpecularProfileOverride_Internal

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1000 · prototype

```
USpecularProfile * UMaterialInstance::GetSpecularProfileOverride_Internal() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337165)

<a id="sym-1377544"></a>

## UMaterialInstance::NumToonProfile_Internal

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1001 · prototype

```
uint32 UMaterialInstance::NumToonProfile_Internal() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337166)

<a id="sym-1377545"></a>

## UMaterialInstance::GetToonProfile_Internal

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1002 · prototype

```
UToonProfile * UMaterialInstance::GetToonProfile_Internal(uint32 Index) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337167)

<a id="sym-1377546"></a>

## UMaterialInstance::GetToonProfileOverride_Internal

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1003 · prototype

```
UToonProfile * UMaterialInstance::GetToonProfileOverride_Internal() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337168)

<a id="sym-1377547"></a>

## UMaterialInstance::CastsRayTracedShadows

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1004 · prototype

```
bool UMaterialInstance::CastsRayTracedShadows() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337169)

<a id="sym-1377548"></a>

## UMaterialInstance::IsTessellationEnabled

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1005 · prototype

```
bool UMaterialInstance::IsTessellationEnabled() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337170)

<a id="sym-1377549"></a>

## UMaterialInstance::HasSubstrateRoughnessTracking

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1006 · prototype

```
bool UMaterialInstance::HasSubstrateRoughnessTracking() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337171)

<a id="sym-1377550"></a>

## UMaterialInstance::IsCompatibleWithLumenCardSharing

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1007 · prototype

```
bool UMaterialInstance::IsCompatibleWithLumenCardSharing() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337157)

<a id="sym-1377551"></a>

## UMaterialInstance::IsPropertyActive

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1010 · prototype

```
bool UMaterialInstance::IsPropertyActive(EMaterialProperty InProperty) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337172)

Комментарий исходника

```
Checks to see if an input property should be active, based on the state of the material
```

<a id="sym-1377552"></a>

## UMaterialInstance::CompilePropertyEx

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1013 · prototype

```
int32 UMaterialInstance::CompilePropertyEx(class FMaterialCompiler * Compiler,const FGuid & AttributeID)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337175)

Комментарий исходника

```
Allows material properties to be compiled with the option of being overridden by the material attributes input.
```

<a id="sym-1377553"></a>

## UMaterialInstance::TryGetUsedTexturesInCookCache

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1016 · prototype

```
bool UMaterialInstance::TryGetUsedTexturesInCookCache(TArray<TObjectPtr<UObject>> & OutTextures)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337176)

Комментарий исходника

```
returns whether valid compilation output exists. Outputs all default textures used by the material, based on the compilation output.
```

<a id="sym-1377554"></a>

## UMaterialInstance::GetResourceSizeEx

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1022 · prototype

```
void UMaterialInstance::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337128)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1377555"></a>

## UMaterialInstance::PostInitProperties

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1023 · prototype

```
void UMaterialInstance::PostInitProperties()
```

[Разбор связанной реализации](symbols-1337.md#sym-1336970)

<a id="sym-1377556"></a>

## UMaterialInstance::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1025 · prototype

```
void UMaterialInstance::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337067)

<a id="sym-1377557"></a>

## UMaterialInstance::IsCachedCookedPlatformDataLoaded

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1026 · prototype

```
bool UMaterialInstance::IsCachedCookedPlatformDataLoaded(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337068)

<a id="sym-1377558"></a>

## UMaterialInstance::ClearCachedCookedPlatformData

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1027 · prototype

```
void UMaterialInstance::ClearCachedCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337070)

<a id="sym-1377559"></a>

## UMaterialInstance::ClearAllCachedCookedPlatformData

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1028 · prototype

```
void UMaterialInstance::ClearAllCachedCookedPlatformData()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337071)

<a id="sym-1377560"></a>

## UMaterialInstance::AppendCompileStateDebugInfo

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1030 · prototype

```
void UMaterialInstance::AppendCompileStateDebugInfo(FStringBuilderBase & OutDebugInfo) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337072)

<a id="sym-1377561"></a>

## UMaterialInstance::Serialize

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1032 · prototype

```
void UMaterialInstance::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337073)

<a id="sym-1377562"></a>

## UMaterialInstance::PostDuplicate

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1033 · prototype

```
void UMaterialInstance::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337074)

<a id="sym-1377563"></a>

## UMaterialInstance::PostLoad

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1034 · prototype

```
void UMaterialInstance::PostLoad()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337075)

<a id="sym-1377564"></a>

## UMaterialInstance::DeclareConstructClasses

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1036 · prototype

```
void UMaterialInstance::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337078)

<a id="sym-1377565"></a>

## UMaterialInstance::BeginDestroy

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1038 · prototype

```
void UMaterialInstance::BeginDestroy()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337079)

<a id="sym-1377566"></a>

## UMaterialInstance::IsReadyForFinishDestroy

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1039 · prototype

```
bool UMaterialInstance::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337081)

<a id="sym-1377567"></a>

## UMaterialInstance::FinishDestroy

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1040 · prototype

```
void UMaterialInstance::FinishDestroy()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337082)

<a id="sym-1377568"></a>

## UMaterialInstance::AddReferencedObjects

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1041 · prototype

```
void UMaterialInstance::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337083)

<a id="sym-1377569"></a>

## UMaterialInstance::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1043 · prototype

```
void UMaterialInstance::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337118)

<a id="sym-1377570"></a>

## UMaterialInstance::PostEditUndo

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1044 · prototype

```
void UMaterialInstance::PostEditUndo()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337120)

<a id="sym-1377571"></a>

## UMaterialInstance::UpdateStaticPermutation

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1051 · prototype

```
void UMaterialInstance::UpdateStaticPermutation(const FStaticParameterSet & NewParameters,FMaterialInstanceBasePropertyOverrides & NewBasePropertyOverrides,const bool bForceStaticPermutationUpdate=false,FMaterialUpdateContext * MaterialUpdateContext=nullptr)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337108)

Комментарий исходника

```
Sets new static parameter overrides on the instance and recompiles the static permutation resources if needed (can be forced with bForceRecompile).
Can be passed either a minimal parameter set (overridden parameters only) or the entire set generated by GetStaticParameterValues().
Can also trigger recompile based on new set of FMaterialInstanceBasePropertyOverrides
```

<a id="sym-1377572"></a>

## UMaterialInstance::UpdateReferencedDefaultTextures

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1053 · prototype

```
void UMaterialInstance::UpdateReferencedDefaultTextures()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337113)

Комментарий исходника

```
Updates all default textures of this material instance, based on permutations and Parent Material.
```

<a id="sym-1377573"></a>

## UMaterialInstance::SetPermutationParameters

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1060 · prototype

```
void UMaterialInstance::SetPermutationParameters(const FStaticParameterSet & InParameters,FMaterialInstanceBasePropertyOverrides & InBasePropertyOverrides)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337109)

Комментарий исходника

```
Set just the permutation parameters, without triggering any shader compilation.
This is useful for operations which require the Material Instance to have the right data
but it will be invalid for rendering until UpdateStaticPermutation() is called.
```

<a id="sym-1377574"></a>

## UMaterialInstance::UpdateStaticPermutation

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1066 · prototype

```
void UMaterialInstance::UpdateStaticPermutation(const FStaticParameterSet & NewParameters,FMaterialUpdateContext * MaterialUpdateContext=nullptr)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337114)

Комментарий исходника

```
Sets new static parameter overrides on the instance and recompiles the static permutation resources if needed.
Can be passed either a minimal parameter set (overridden parameters only) or the entire set generated by GetStaticParameterValues().
```

<a id="sym-1377575"></a>

## UMaterialInstance::UpdateStaticPermutation

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1068 · prototype

```
void UMaterialInstance::UpdateStaticPermutation(FMaterialUpdateContext * MaterialUpdateContext=nullptr)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337115)

Комментарий исходника

```
Ensure's static permutations for current parameters and overrides are upto date.
```

<a id="sym-1377576"></a>

## UMaterialInstance::SwapLayerParameterIndices

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1070 · prototype

```
void UMaterialInstance::SwapLayerParameterIndices(int32 OriginalIndex,int32 NewIndex)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336966)

<a id="sym-1377577"></a>

## UMaterialInstance::RemoveLayerParameterIndex

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1071 · prototype

```
void UMaterialInstance::RemoveLayerParameterIndex(int32 Index)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336967)

<a id="sym-1377578"></a>

## UMaterialInstance::IsStaticPermutationAllowedForCandidateParent

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1076 · prototype

```
bool UMaterialInstance::IsStaticPermutationAllowedForCandidateParent(UMaterialInterface * CandidateParent) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337076)

Комментарий исходника

```
Returns this material instance is allowed to override static parameters and introduce a new shader permutation when it derives from `CandidateParent`.
```

<a id="sym-1377579"></a>

## UMaterialInstance::ValidateStaticPermutationAllowed

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1081 · prototype

```
void UMaterialInstance::ValidateStaticPermutationAllowed()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337077)

Комментарий исходника

```
Ensures that current parent is a valid for this material instance and if not, it resets the parent to null.
```

<a id="sym-1377580"></a>

## UMaterialInstance::InitStaticPermutation

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1091 · prototype

```
void UMaterialInstance::InitStaticPermutation(EMaterialShaderPrecompileMode PrecompileMode=EMaterialShaderPrecompileMode::Default)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337046)

Комментарий исходника

```
Recompiles static permutations if necessary.
Note: This modifies material variables used for rendering and is assumed to be called within a FMaterialUpdateContext!
```

<a id="sym-1377581"></a>

## UMaterialInstance::UpdateOverridableBaseProperties

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1093 · prototype

```
void UMaterialInstance::UpdateOverridableBaseProperties()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337049)

<a id="sym-1377582"></a>

## UMaterialInstance::CacheResourceShadersForCooking

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1102 · prototype

```
void UMaterialInstance::CacheResourceShadersForCooking(EShaderPlatform ShaderPlatform,TArray<FMaterialResourceForCooking> & OutCachedMaterialResources,EMaterialShaderPrecompileMode PrecompileMode=EMaterialShaderPrecompileMode::Default,const ITargetPlatform * TargetPlatform=nullptr,bool bBlocking=false)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337054)

Комментарий исходника

```
Cache resource shaders for rendering on the given shader platform. 
If a matching shader map is not found in memory or the DDC, a new one will be compiled.
The results will be applied to this FMaterial in the renderer when they are finished compiling.
Note: This modifies material variables used for rendering and is assumed to be called within a FMaterialUpdateContext!
```

<a id="sym-1377583"></a>

## UMaterialInstance::GetAllShaderMaps

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1115 · prototype

```
void UMaterialInstance::GetAllShaderMaps(TArray<FMaterialShaderMap * > & OutShaderMaps)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337050)

Комментарий исходника

```
Gathers actively used shader maps from all material resources used by this material instance
Note - not refcounting the shader maps so the references must not be used after material resources are modified (compilation, loading, etc)
```

<a id="sym-1377584"></a>

## UMaterialInstance::SetStaticSwitchParameterValueEditorOnly

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1119 · prototype

```
void UMaterialInstance::SetStaticSwitchParameterValueEditorOnly(const FMaterialParameterInfo & ParameterInfo,bool Value)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337038)

<a id="sym-1377585"></a>

## UMaterialInstance::SetStaticComponentMaskParameterValueEditorOnly

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1120 · prototype

```
void UMaterialInstance::SetStaticComponentMaskParameterValueEditorOnly(const FMaterialParameterInfo & ParameterInfo,FStaticComponentMaskValue Value)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337039)

<a id="sym-1377586"></a>

## UMaterialInstance::GetAllParametersOfType

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1123 · prototype

```
void UMaterialInstance::GetAllParametersOfType(EMaterialParameterType Type,TMap<FMaterialParameterInfo,FMaterialParameterMetadata> & OutParameters) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337041)

<a id="sym-1377587"></a>

## UMaterialInstance::IterateDependentFunctions

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1125 · prototype

```
bool UMaterialInstance::IterateDependentFunctions(TFunctionRef<bool (UMaterialFunctionInterface *)> Predicate) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337042)

<a id="sym-1377588"></a>

## UMaterialInstance::GetDependentFunctions

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1126 · prototype

```
void UMaterialInstance::GetDependentFunctions(TArray<class UMaterialFunctionInterface * > & DependentFunctions) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337043)

<a id="sym-1377589"></a>

## UMaterialInstance::GetEnumerationObject

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1131 · prototype

```
TSoftObjectPtr<UObject> UMaterialInstance::GetEnumerationObject(int32 Index) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337110)

Комментарий исходника

```
Get enumeration object by index. If nothing is found at the index we also look at parent chain until we find something. Returns a null pointer if nothing is found.
```

<a id="sym-1377590"></a>

## UMaterialInstance::GetReferencedTexturesAndOverrides

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1136 · prototype

```
void UMaterialInstance::GetReferencedTexturesAndOverrides(TSet<const UTexture * > & InOutTextures) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337111)

Комментарий исходника

```
Add to the set any texture referenced by expressions, including nested functions, as well as any overrides from parameters.
```

<a id="sym-1377591"></a>

## UMaterialInstance::UpdateCachedData

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1138 · prototype

```
void UMaterialInstance::UpdateCachedData()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337112)

<a id="sym-1377592"></a>

## UMaterialInstance::GetBasePropertyOverridesHash

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1142 · function

```
void UMaterialInstance::GetBasePropertyOverridesHash(FSHAHash & OutHash) const
```

AST · строки 1142–1146

```
1144 Объявляет — uint64 NewHash = GetBasePropertyOverridesHash();
1145 Записывает в OutHash значение FSHA1::HashBuffer(&NewHash, sizeof(NewHash))
```

<a id="sym-1377593"></a>

## UMaterialInstance::GetBasePropertyOverridesHash

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1147 · prototype

```
uint64 UMaterialInstance::GetBasePropertyOverridesHash() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337132)

<a id="sym-1377594"></a>

## UMaterialInstance::HasOverridenBaseProperties

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1148 · prototype

```
bool UMaterialInstance::HasOverridenBaseProperties() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337134)

<a id="sym-1377595"></a>

## UMaterialInstance::GetBasePropertyOverrideString

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1151 · prototype

```
FString UMaterialInstance::GetBasePropertyOverrideString() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337135)

<a id="sym-1377596"></a>

## UMaterialInstance::AllMaterialsCacheResourceShadersForRendering

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1155 · prototype

```
void UMaterialInstance::AllMaterialsCacheResourceShadersForRendering(bool bUpdateProgressDialog=false,bool bCacheAllRemainingShaders=true)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337130)

Комментарий исходника

```
For all materials instances, UMaterialInstance::CacheResourceShadersForRendering
```

<a id="sym-1377597"></a>

## UMaterialInstance::IsChildOf

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1163 · prototype

```
bool UMaterialInstance::IsChildOf(const UMaterialInterface * Material) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337131)

Комментарий исходника

```
Determine whether this Material Instance is a child of another Material

@param	Material	Material to check against
@return	true if this Material Instance is a child of the other Material.
```

<a id="sym-1377598"></a>

## UMaterialInstance::LogMaterialsAndTextures

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1171 · prototype

```
void UMaterialInstance::LogMaterialsAndTextures(FOutputDevice & Ar,int32 Indent) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336989)

Комментарий исходника

```
Output to the log which materials and textures are used by this material.
@param Indent	Number of tabs to put before the log.
```

<a id="sym-1377599"></a>

## UMaterialInstance::ValidateTextureOverrides

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1174 · prototype

```
void UMaterialInstance::ValidateTextureOverrides(ERHIFeatureLevel::Type InFeatureLevel) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336990)

<a id="sym-1377600"></a>

## UMaterialInstance::ValidateTextureOverrides

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1175 · prototype

```
void UMaterialInstance::ValidateTextureOverrides(EShaderPlatform InShaderPlatform) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336991)

<a id="sym-1377601"></a>

## UMaterialInstance::GetLightingGuidChain

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1184 · prototype

```
void UMaterialInstance::GetLightingGuidChain(bool bIncludeTextures,TArray<FGuid> & OutGuids) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337178)

Комментарий исходника

```
Returns all the Guids related to this material. For material instances, this includes the parent hierarchy.
 Used for versioning as parent changes don't update the child instance Guids.

@param	bIncludeTextures	Whether to include the referenced texture Guids.
@param	OutGuids			The list of all resource guids affecting the precomputed lighting system and texture streamer.
```

<a id="sym-1377602"></a>

## UMaterialInstance::GetDefaultTextureAtIdx

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1192 · prototype

```
TObjectPtr<UObject> UMaterialInstance::GetDefaultTextureAtIdx(const int32 InIdx,TMicRecursionGuard RecursionGuard=TMicRecursionGuard ())
```

[Разбор связанной реализации](symbols-1338.md#sym-1337186)

Комментарий исходника

```
Looks through this Instance and all its parents for the relevant texture.
At editor time, it looks through all default textures. 
At runtime, it has access to default textures based on cook output, if ShouldStripUnusedDefaultTextures returns true.
@return The default texture that is relevant to the given Idx or nullptr if not present.
```

<a id="sym-1377603"></a>

## UMaterialInstance::DumpDebugInfo

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1194 · prototype

```
void UMaterialInstance::DumpDebugInfo(FOutputDevice & OutputDevice) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337185)

<a id="sym-1377604"></a>

## UMaterialInstance::SaveShaderStableKeys

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1195 · prototype

```
void UMaterialInstance::SaveShaderStableKeys(const class ITargetPlatform * TP)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337187)

<a id="sym-1377605"></a>

## UMaterialInstance::SaveShaderStableKeysInner

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1196 · prototype

```
void UMaterialInstance::SaveShaderStableKeysInner(const class ITargetPlatform * TP,const struct FStableShaderKeyAndValue & SaveKeyVal)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337188)

<a id="sym-1377606"></a>

## UMaterialInstance::GetShaderTypes

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1199 · prototype

```
void UMaterialInstance::GetShaderTypes(EShaderPlatform Platform,const ITargetPlatform * TargetPlatform,TArray<FDebugShaderTypeInfo> & OutShaderInfo)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337189)

<a id="sym-1377607"></a>

## UMaterialInstance::BeginAllowCachingStaticParameterValues

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1203 · prototype

```
void UMaterialInstance::BeginAllowCachingStaticParameterValues()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337190)

<a id="sym-1377608"></a>

## UMaterialInstance::EndAllowCachingStaticParameterValues

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1204 · prototype

```
void UMaterialInstance::EndAllowCachingStaticParameterValues()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337191)

<a id="sym-1377609"></a>

## UMaterialInstance::CacheShaders

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1207 · prototype

```
void UMaterialInstance::CacheShaders(EMaterialShaderPrecompileMode CompileMode)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337059)

<a id="sym-1377610"></a>

## UMaterialInstance::CacheGivenTypesForCooking

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1209 · prototype

```
void UMaterialInstance::CacheGivenTypesForCooking(EShaderPlatform Platform,ERHIFeatureLevel::Type InFeatureLevel,EMaterialQualityLevel::Type QualityLevel,const TArray<const FVertexFactoryType * > & VFTypes,const TArray<const FShaderPipelineType * > PipelineTypes,const TArray<const FShaderType * > & ShaderTypes)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337061)

<a id="sym-1377611"></a>

## UMaterialInstance::IsComplete

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1211 · prototype

```
bool UMaterialInstance::IsComplete() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337063)

<a id="sym-1377612"></a>

## UMaterialInstance::IsCompiling

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1214 · prototype

```
bool UMaterialInstance::IsCompiling() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337064)

<a id="sym-1377613"></a>

## UMaterialInstance::StartCacheUniformExpressions

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1218 · prototype

```
void UMaterialInstance::StartCacheUniformExpressions() const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336934)

Комментарий исходника

```
Tracking of in-flight uniform expression cache update operations for the material instance, for thread safety destroying the resource.
```

<a id="sym-1377614"></a>

## UMaterialInstance::FinishCacheUniformExpressions

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1219 · prototype

```
void UMaterialInstance::FinishCacheUniformExpressions() const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336935)

<a id="sym-1377615"></a>

## UMaterialInstance::CopyMaterialUniformParametersInternal

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1229 · prototype

```
void UMaterialInstance::CopyMaterialUniformParametersInternal(UMaterialInterface * Source)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337193)

Комментарий исходника

```
Copies the uniform parameters (scalar, vector and texture) from a material or instance hierarchy.
This will typically be faster than parsing all expressions but still slow as it must walk the full
material hierarchy as each parameter may be overridden at any level in the chain.
Note: This will not copy static or font parameters
```

<a id="sym-1377616"></a>

## UMaterialInstance::UpdateParameters

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1234 · prototype

```
bool UMaterialInstance::UpdateParameters()
```

[Разбор связанной реализации](symbols-1337.md#sym-1336968)

Комментарий исходника

```
Updates parameter names on the material instance, returns true if parameters have changed.
```

<a id="sym-1377617"></a>

## UMaterialInstance::SetUsageByFlag

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1237 · prototype

```
void UMaterialInstance::SetUsageByFlag(EMaterialUsage Usage,bool NewValue)
```

[Разбор связанной реализации](symbols-1337.md#sym-1336999)

Комментарий исходника

```
Directly set the usage flags. Should only be called from within SetMaterialUsage().
```

<a id="sym-1377618"></a>

## UMaterialInstance::SetParentInternal

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1239 · prototype

```
bool UMaterialInstance::SetParentInternal(class UMaterialInterface * NewParent,bool RecacheShaders)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337084)

<a id="sym-1377619"></a>

## UMaterialInstance::GetTextureExpressionValues

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1242 · prototype

```
void UMaterialInstance::GetTextureExpressionValues(const FMaterialResource * MaterialResource,TArray<UTexture * > & OutTextures,TArray<TArray<int32>> * OutIndices=nullptr,bool bIncludeTextureCollections=false,bool bAllowOverrides=false) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336986)

Комментарий исходника

```
Returns the textures which are used by the Uniform Expressions of the given Material Resource, along with any existing transient overrides.
```

<a id="sym-1377620"></a>

## UMaterialInstance::GetTextureCollectionExpressionValues

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1243 · prototype

```
void UMaterialInstance::GetTextureCollectionExpressionValues(const FMaterialResource * MaterialResource,TArray<UTextureCollection * > & OutTextureCollections) const
```

[Разбор связанной реализации](symbols-1337.md#sym-1336987)

<a id="sym-1377621"></a>

## UMaterialInstance::UpdateParameterNames

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1249 · prototype

```
void UMaterialInstance::UpdateParameterNames()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337116)

Комментарий исходника

```
Refresh parameter names using the stored reference to the expression object for the parameter.
```

<a id="sym-1377622"></a>

## UMaterialInstance::ReserveParameterValuesInternal

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1256 · prototype

```
void UMaterialInstance::ReserveParameterValuesInternal(EMaterialParameterType Type,int32 Capacity)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337092)

Комментарий исходника

```
Internal interface for setting / updating values for material instances.
```

<a id="sym-1377623"></a>

## UMaterialInstance::AddParameterValueInternal

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1257 · prototype

```
void UMaterialInstance::AddParameterValueInternal(const FMaterialParameterInfo & ParameterInfo,const FMaterialParameterMetadata & Meta,EMaterialSetParameterValueFlags Flags=EMaterialSetParameterValueFlags::None)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337093)

<a id="sym-1377624"></a>

## UMaterialInstance::SetParameterValueInternal

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1258 · prototype

```
void UMaterialInstance::SetParameterValueInternal(const FMaterialParameterInfo & ParameterInfo,const FMaterialParameterMetadata & Meta,EMaterialSetParameterValueFlags Flags=EMaterialSetParameterValueFlags::None)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337094)

<a id="sym-1377625"></a>

## UMaterialInstance::SetVectorParameterValueInternal

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1259 · prototype

```
void UMaterialInstance::SetVectorParameterValueInternal(const FMaterialParameterInfo & ParameterInfo,FLinearColor Value)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337095)

<a id="sym-1377626"></a>

## UMaterialInstance::SetDoubleVectorParameterValueInternal

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1260 · prototype

```
void UMaterialInstance::SetDoubleVectorParameterValueInternal(const FMaterialParameterInfo & ParameterInfo,FVector4d Value)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337096)

<a id="sym-1377627"></a>

## UMaterialInstance::SetVectorParameterByIndexInternal

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1261 · prototype

```
bool UMaterialInstance::SetVectorParameterByIndexInternal(int32 ParameterIndex,FLinearColor Value)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337085)

<a id="sym-1377628"></a>

## UMaterialInstance::SetScalarParameterByIndexInternal

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1262 · prototype

```
bool UMaterialInstance::SetScalarParameterByIndexInternal(int32 ParameterIndex,float Value)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337097)

<a id="sym-1377629"></a>

## UMaterialInstance::SetScalarParameterValueInternal

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1263 · prototype

```
void UMaterialInstance::SetScalarParameterValueInternal(const FMaterialParameterInfo & ParameterInfo,float Value,bool bUseAtlas=false,FScalarParameterAtlasInstanceData AtlasData=FScalarParameterAtlasInstanceData ())
```

[Разбор связанной реализации](symbols-1338.md#sym-1337098)

<a id="sym-1377630"></a>

## UMaterialInstance::SetScalarParameterAtlasInternal

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1265 · prototype

```
void UMaterialInstance::SetScalarParameterAtlasInternal(const FMaterialParameterInfo & ParameterInfo,FScalarParameterAtlasInstanceData AtlasData)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337099)

<a id="sym-1377631"></a>

## UMaterialInstance::SetTextureParameterValueInternal

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1267 · prototype

```
void UMaterialInstance::SetTextureParameterValueInternal(const FMaterialParameterInfo & ParameterInfo,class UTexture * Value)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337100)

<a id="sym-1377632"></a>

## UMaterialInstance::SetTextureCollectionParameterValueInternal

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1268 · prototype

```
void UMaterialInstance::SetTextureCollectionParameterValueInternal(const FMaterialParameterInfo & ParameterInfo,class UTextureCollection * Value)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337101)

<a id="sym-1377633"></a>

## UMaterialInstance::SetParameterCollectionParameterValueInternal

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1269 · prototype

```
void UMaterialInstance::SetParameterCollectionParameterValueInternal(const FMaterialParameterInfo & ParameterInfo,class UMaterialParameterCollection * Value)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337102)

<a id="sym-1377634"></a>

## UMaterialInstance::SetRuntimeVirtualTextureParameterValueInternal

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1270 · prototype

```
void UMaterialInstance::SetRuntimeVirtualTextureParameterValueInternal(const FMaterialParameterInfo & ParameterInfo,class URuntimeVirtualTexture * Value)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337103)

<a id="sym-1377635"></a>

## UMaterialInstance::SetSparseVolumeTextureParameterValueInternal

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1271 · prototype

```
void UMaterialInstance::SetSparseVolumeTextureParameterValueInternal(const FMaterialParameterInfo & ParameterInfo,class USparseVolumeTexture * Value)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337104)

<a id="sym-1377636"></a>

## UMaterialInstance::SetFontParameterValueInternal

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1272 · prototype

```
void UMaterialInstance::SetFontParameterValueInternal(const FMaterialParameterInfo & ParameterInfo,class UFont * FontValue,int32 FontPage)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337105)

<a id="sym-1377637"></a>

## UMaterialInstance::ClearParameterValuesInternal

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1273 · prototype

```
void UMaterialInstance::ClearParameterValuesInternal(EMaterialInstanceClearParameterFlag Flags=EMaterialInstanceClearParameterFlag::AllNonStatic)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337106)

<a id="sym-1377638"></a>

## UMaterialInstance::InitResources

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1276 · prototype

```
void UMaterialInstance::InitResources()
```

[Разбор связанной реализации](symbols-1337.md#sym-1336973)

Комментарий исходника

```
Initialize the material instance's resources.
```

<a id="sym-1377639"></a>

## UMaterialInstance::CacheResourceShadersForRendering

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1284 · prototype

```
void UMaterialInstance::CacheResourceShadersForRendering(EMaterialShaderPrecompileMode PrecompileMode=EMaterialShaderPrecompileMode::Default)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337053)

Комментарий исходника

```
Cache resource shaders for rendering on the given shader platform. 
If a matching shader map is not found in memory or the DDC, a new one will be compiled.
The results will be applied to this FMaterial in the renderer when they are finished compiling.
Note: This modifies material variables used for rendering and is assumed to be called within a FMaterialUpdateContext!
```

<a id="sym-1377640"></a>

## UMaterialInstance::CacheResourceShadersForRendering

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1285 · prototype

```
void UMaterialInstance::CacheResourceShadersForRendering(EMaterialShaderPrecompileMode PrecompileMode,FMaterialResourceDeferredDeletionArray & OutResourcesToFree)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337052)

<a id="sym-1377641"></a>

## UMaterialInstance::CacheShadersForResources

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1288 · prototype

```
void UMaterialInstance::CacheShadersForResources(EShaderPlatform ShaderPlatform,const TArray<FMaterialResource * > & ResourcesToCache,EMaterialShaderPrecompileMode PrecompileMode=EMaterialShaderPrecompileMode::Default,const ITargetPlatform * TargetPlatform=nullptr)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337056)

Комментарий исходника

```
Caches shader maps for an array of material resources.
```

<a id="sym-1377642"></a>

## UMaterialInstance::BeginCacheShadersForResources

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1292 · prototype

```
void UMaterialInstance::BeginCacheShadersForResources(EShaderPlatform ShaderPlatform,const TArray<FMaterialResource * > & ResourcesToCache,EMaterialShaderPrecompileMode PrecompileMode=EMaterialShaderPrecompileMode::Default,const ITargetPlatform * TargetPlatform=nullptr)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337057)

Комментарий исходника

```
Initiates caching for this shader resource that will be finished when each material resource IsCompilationFinished returns true.
```

<a id="sym-1377643"></a>

## UMaterialInstance::CopyMaterialInstanceParameters

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1300 · prototype

```
void UMaterialInstance::CopyMaterialInstanceParameters(UMaterialInterface * Source)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337025)

Комментарий исходника

```
Copies over material instance parameters from the base material given a material interface.
This is a slow operation that is needed for the editor.
@param Source silently ignores the case if 0
```

<a id="sym-1377644"></a>

## UMaterialInstance::PropagateDataToMaterialProxy

Source/Runtime/Engine/Public/Materials/MaterialInstance.h, строка 1303 · prototype

```
void UMaterialInstance::PropagateDataToMaterialProxy()
```

[Разбор связанной реализации](symbols-1337.md#sym-1336951)

Комментарий исходника

```
to share code between PostLoad() and PostEditChangeProperty()
```

<a id="sym-1377645"></a>

## AMaterialInstanceActor::PostLoad

Source/Runtime/Engine/Public/Materials/MaterialInstanceActor.h, строка 35 · prototype

```
void AMaterialInstanceActor::PostLoad()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332708)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1377646"></a>

## AMaterialInstanceActor::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialInstanceActor.h, строка 37 · prototype

```
void AMaterialInstanceActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332709)

<a id="sym-1377647"></a>

## AMaterialInstanceActor::GetSpriteComponent

Source/Runtime/Engine/Public/Materials/MaterialInstanceActor.h, строка 43 · prototype

```
UBillboardComponent * AMaterialInstanceActor::GetSpriteComponent() const
```

[Разбор связанной реализации](symbols-1333.md#sym-1332710)

Комментарий исходника

```
Returns SpriteComponent subobject *
```

<a id="sym-1377648"></a>

## FMaterialInstanceBasePropertyOverrides::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Materials/MaterialInstanceBasePropertyOverrides.h, строка 14 · prototype

```
FMaterialInstanceBasePropertyOverrides::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1377649"></a>

## FMaterialInstanceBasePropertyOverrides::FMaterialInstanceBasePropertyOverrides

Source/Runtime/Engine/Public/Materials/MaterialInstanceBasePropertyOverrides.h, строка 144 · prototype

```
FMaterialInstanceBasePropertyOverrides::FMaterialInstanceBasePropertyOverrides()
```

[Разбор связанной реализации](symbols-1339.md#sym-1338231)

<a id="sym-1377650"></a>

## FMaterialInstanceBasePropertyOverrides::operator ==

Source/Runtime/Engine/Public/Materials/MaterialInstanceBasePropertyOverrides.h, строка 146 · prototype

```
bool FMaterialInstanceBasePropertyOverrides::operator ==(const FMaterialInstanceBasePropertyOverrides & Other) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338232)

<a id="sym-1377651"></a>

## FMaterialInstanceBasePropertyOverrides::operator !=

Source/Runtime/Engine/Public/Materials/MaterialInstanceBasePropertyOverrides.h, строка 147 · prototype

```
bool FMaterialInstanceBasePropertyOverrides::operator !=(const FMaterialInstanceBasePropertyOverrides & Other) const
```

[Разбор связанной реализации](symbols-1339.md#sym-1338233)

<a id="sym-1377652"></a>

## UMaterialInstanceConstant::PostLoad

Source/Runtime/Engine/Public/Materials/MaterialInstanceConstant.h, строка 31 · prototype

```
void UMaterialInstanceConstant::PostLoad()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337202)

<a id="sym-1377653"></a>

## UMaterialInstanceConstant::FinishDestroy

Source/Runtime/Engine/Public/Materials/MaterialInstanceConstant.h, строка 32 · prototype

```
void UMaterialInstanceConstant::FinishDestroy()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337201)

<a id="sym-1377654"></a>

## UMaterialInstanceConstant::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialInstanceConstant.h, строка 40 · prototype

```
void UMaterialInstanceConstant::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337208)

<a id="sym-1377655"></a>

## UMaterialInstanceConstant::UpdateCachedData

Source/Runtime/Engine/Public/Materials/MaterialInstanceConstant.h, строка 41 · prototype

```
void UMaterialInstanceConstant::UpdateCachedData()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337224)

<a id="sym-1377656"></a>

## UMaterialInstanceConstant::GetAssetRegistryTags

Source/Runtime/Engine/Public/Materials/MaterialInstanceConstant.h, строка 42 · prototype

```
void UMaterialInstanceConstant::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337222)

<a id="sym-1377657"></a>

## UMaterialInstanceConstant::GetPhysicalMaterialMask

Source/Runtime/Engine/Public/Materials/MaterialInstanceConstant.h, строка 50 · prototype

```
UPhysicalMaterialMask * UMaterialInstanceConstant::GetPhysicalMaterialMask() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337207)

Комментарий исходника

```
Begin UMaterialInterface interface.
```

<a id="sym-1377658"></a>

## UMaterialInstanceConstant::K2_GetScalarParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInstanceConstant.h, строка 55 · prototype

```
float UMaterialInstanceConstant::K2_GetScalarParameterValue(FName ParameterName)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337204)

Комментарий исходника

```
Get the scalar (float) parameter value from an MIC
```

<a id="sym-1377659"></a>

## UMaterialInstanceConstant::K2_GetTextureParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInstanceConstant.h, строка 59 · prototype

```
class:UTexture * UMaterialInstanceConstant::K2_GetTextureParameterValue(FName ParameterName)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337205)

Комментарий исходника

```
Get the MIC texture parameter value
```

<a id="sym-1377660"></a>

## UMaterialInstanceConstant::K2_GetTextureCollectionParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInstanceConstant.h, строка 63 · prototype

```
class:UTextureCollection * UMaterialInstanceConstant::K2_GetTextureCollectionParameterValue(FName ParameterName)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337206)

Комментарий исходника

```
Get the MIC texture collection parameter value
```

<a id="sym-1377661"></a>

## UMaterialInstanceConstant::K2_GetVectorParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInstanceConstant.h, строка 67 · prototype

```
FLinearColor UMaterialInstanceConstant::K2_GetVectorParameterValue(FName ParameterName)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337203)

Комментарий исходника

```
Get the MIC vector parameter value
```

<a id="sym-1377662"></a>

## UMaterialInstanceConstant::SetNaniteOverrideMaterial

Source/Runtime/Engine/Public/Materials/MaterialInstanceConstant.h, строка 72 · prototype

```
void UMaterialInstanceConstant::SetNaniteOverrideMaterial(bool bInEnableOverride,UMaterialInterface * InOverrideMaterial)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337225)

Комментарий исходника

```
Set an override material which will be used when rendering with nanite.
```

<a id="sym-1377663"></a>

## UMaterialInstanceConstant::SetParentEditorOnly

Source/Runtime/Engine/Public/Materials/MaterialInstanceConstant.h, строка 80 · prototype

```
void UMaterialInstanceConstant::SetParentEditorOnly(class UMaterialInterface * NewParent,bool RecacheShader=true)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337209)

Комментарий исходника

```
Set the parent of this material instance. This function may only be called in the Editor!
  WARNING: You MUST call PostEditChange afterwards to propagate changes to other materials in the chain!
@param NewParent - The new parent for this material instance.
@param RecacheShader - Will recache required shaders.
```

<a id="sym-1377664"></a>

## UMaterialInstanceConstant::CopyMaterialUniformParametersEditorOnly

Source/Runtime/Engine/Public/Materials/MaterialInstanceConstant.h, строка 88 · prototype

```
void UMaterialInstanceConstant::CopyMaterialUniformParametersEditorOnly(UMaterialInterface * Source,bool bIncludeStaticParams=true)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337210)

Комментарий исходника

```
Copies the uniform parameters (scalar, vector and texture) from a material or instance hierarchy.
This will typically be faster than parsing all expressions but still slow as it must walk the full
material hierarchy as each parameter may be overridden at any level in the chain.
Note: This will not copy font parameters
```

<a id="sym-1377665"></a>

## UMaterialInstanceConstant::SetVectorParameterValueEditorOnly

Source/Runtime/Engine/Public/Materials/MaterialInstanceConstant.h, строка 96 · prototype

```
void UMaterialInstanceConstant::SetVectorParameterValueEditorOnly(const FMaterialParameterInfo & ParameterInfo,FLinearColor Value)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337211)

Комментарий исходника

```
Set the value parameters. These functions may be called only in the Editor!
  WARNING: You MUST call PostEditChange afterwards to propagate changes to other materials in the chain!
@param ParameterName - The parameter's name.
@param Value - The value to set.
```

<a id="sym-1377666"></a>

## UMaterialInstanceConstant::SetDoubleVectorParameterValueEditorOnly

Source/Runtime/Engine/Public/Materials/MaterialInstanceConstant.h, строка 97 · prototype

```
void UMaterialInstanceConstant::SetDoubleVectorParameterValueEditorOnly(const FMaterialParameterInfo & ParameterInfo,FVector4d Value)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337212)

<a id="sym-1377667"></a>

## UMaterialInstanceConstant::SetScalarParameterValueEditorOnly

Source/Runtime/Engine/Public/Materials/MaterialInstanceConstant.h, строка 98 · prototype

```
void UMaterialInstanceConstant::SetScalarParameterValueEditorOnly(const FMaterialParameterInfo & ParameterInfo,float Value)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337213)

<a id="sym-1377668"></a>

## UMaterialInstanceConstant::SetScalarParameterAtlasEditorOnly

Source/Runtime/Engine/Public/Materials/MaterialInstanceConstant.h, строка 99 · prototype

```
void UMaterialInstanceConstant::SetScalarParameterAtlasEditorOnly(const FMaterialParameterInfo & ParameterInfo,FScalarParameterAtlasInstanceData AtlasData)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337214)

<a id="sym-1377669"></a>

## UMaterialInstanceConstant::SetTextureParameterValueEditorOnly

Source/Runtime/Engine/Public/Materials/MaterialInstanceConstant.h, строка 100 · prototype

```
void UMaterialInstanceConstant::SetTextureParameterValueEditorOnly(const FMaterialParameterInfo & ParameterInfo,class UTexture * Value)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337215)

<a id="sym-1377670"></a>

## UMaterialInstanceConstant::SetTextureCollectionParameterValueEditorOnly

Source/Runtime/Engine/Public/Materials/MaterialInstanceConstant.h, строка 101 · prototype

```
void UMaterialInstanceConstant::SetTextureCollectionParameterValueEditorOnly(const FMaterialParameterInfo & ParameterInfo,class UTextureCollection * Value)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337216)

<a id="sym-1377671"></a>

## UMaterialInstanceConstant::SetParameterCollectionParameterValueEditorOnly

Source/Runtime/Engine/Public/Materials/MaterialInstanceConstant.h, строка 102 · prototype

```
void UMaterialInstanceConstant::SetParameterCollectionParameterValueEditorOnly(const FMaterialParameterInfo & ParameterInfo,class UMaterialParameterCollection * Value)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337217)

<a id="sym-1377672"></a>

## UMaterialInstanceConstant::SetRuntimeVirtualTextureParameterValueEditorOnly

Source/Runtime/Engine/Public/Materials/MaterialInstanceConstant.h, строка 103 · prototype

```
void UMaterialInstanceConstant::SetRuntimeVirtualTextureParameterValueEditorOnly(const FMaterialParameterInfo & ParameterInfo,class URuntimeVirtualTexture * Value)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337218)

<a id="sym-1377673"></a>

## UMaterialInstanceConstant::SetSparseVolumeTextureParameterValueEditorOnly

Source/Runtime/Engine/Public/Materials/MaterialInstanceConstant.h, строка 104 · prototype

```
void UMaterialInstanceConstant::SetSparseVolumeTextureParameterValueEditorOnly(const FMaterialParameterInfo & ParameterInfo,class USparseVolumeTexture * Value)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337219)

<a id="sym-1377674"></a>

## UMaterialInstanceConstant::SetFontParameterValueEditorOnly

Source/Runtime/Engine/Public/Materials/MaterialInstanceConstant.h, строка 105 · prototype

```
void UMaterialInstanceConstant::SetFontParameterValueEditorOnly(const FMaterialParameterInfo & ParameterInfo,class UFont * FontValue,int32 FontPage)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337220)

<a id="sym-1377675"></a>

## UMaterialInstanceConstant::ClearParameterValuesEditorOnly

Source/Runtime/Engine/Public/Materials/MaterialInstanceConstant.h, строка 111 · prototype

```
void UMaterialInstanceConstant::ClearParameterValuesEditorOnly()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337221)

Комментарий исходника

```
Clear all parameter overrides on this material instance. This function
may be called only in the Editor!
```

<a id="sym-1377676"></a>

## UMaterialInstanceConstant::ComputeAllStateCRC

Source/Runtime/Engine/Public/Materials/MaterialInstanceConstant.h, строка 113 · prototype

```
uint32 UMaterialInstanceConstant::ComputeAllStateCRC() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337227)

<a id="sym-1377677"></a>

## UMaterialInstanceDynamic::UpdateCachedData

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 19 · prototype

```
void UMaterialInstanceDynamic::UpdateCachedData()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337232)

<a id="sym-1377678"></a>

## UMaterialInstanceDynamic::SetScalarParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 24 · prototype

```
void UMaterialInstanceDynamic::SetScalarParameterValue(FName ParameterName,float Value)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337240)

Комментарий исходника

```
Set a MID scalar (float) parameter value
```

<a id="sym-1377679"></a>

## UMaterialInstanceDynamic::SetScalarParameterValueByInfo

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 28 · prototype

```
void UMaterialInstanceDynamic::SetScalarParameterValueByInfo(const FMaterialParameterInfo & ParameterInfo,float Value)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337241)

Комментарий исходника

```
Set a MID scalar (float) parameter value using MPI (to allow access to layer parameters)
```

<a id="sym-1377680"></a>

## UMaterialInstanceDynamic::InitializeScalarParameterAndGetIndex

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 41 · prototype

```
bool UMaterialInstanceDynamic::InitializeScalarParameterAndGetIndex(const FName & ParameterName,float Value,int32 & OutParameterIndex)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337242)

Комментарий исходника

```
Use this function to set an initial value and fetch the index for use in SetScalarParameterByIndex.  This
function should only be called once for a particular name, and then use SetScalarParameterByIndex for subsequent
calls.  However, beware using this except in cases where optimization is critical, which is generally only if
you're using an unusually high number of parameters in a material and setting a large number of parameters in the
same frame.  Also, if the material is changed in any way that can change the parameter list, the index can be
invalidated.
```

<a id="sym-1377681"></a>

## UMaterialInstanceDynamic::SetScalarParameterByIndex

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 48 · prototype

```
bool UMaterialInstanceDynamic::SetScalarParameterByIndex(int32 ParameterIndex,float Value)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337243)

Комментарий исходника

```
Use the cached value of OutParameterIndex from InitializeScalarParameterAndGetIndex to set the scalar parameter
ONLY on the exact same MID.  Do NOT presume the index can be used from one instance on another.  Only use this
pair of functions when optimization is critical; otherwise use either SetScalarParameterValueByInfo or
SetScalarParameterValue.
```

<a id="sym-1377682"></a>

## UMaterialInstanceDynamic::InitializeVectorParameterAndGetIndex

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 51 · prototype

```
bool UMaterialInstanceDynamic::InitializeVectorParameterAndGetIndex(const FName & ParameterName,const FLinearColor & Value,int32 & OutParameterIndex)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337244)

Комментарий исходника

```
Use this function to set an initial value and fetch the index for use in the following function.
```

<a id="sym-1377683"></a>

## UMaterialInstanceDynamic::SetVectorParameterByIndex

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 53 · prototype

```
bool UMaterialInstanceDynamic::SetVectorParameterByIndex(int32 ParameterIndex,const FLinearColor & Value)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337245)

Комментарий исходника

```
Use the cached value of OutParameterIndex above to set the vector parameter ONLY on the exact same MID
```

<a id="sym-1377684"></a>

## UMaterialInstanceDynamic::K2_GetScalarParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 57 · prototype

```
float UMaterialInstanceDynamic::K2_GetScalarParameterValue(FName ParameterName)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337246)

Комментарий исходника

```
Get the current scalar (float) parameter value from an MID
```

<a id="sym-1377685"></a>

## UMaterialInstanceDynamic::K2_GetScalarParameterValueByInfo

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 61 · prototype

```
float UMaterialInstanceDynamic::K2_GetScalarParameterValueByInfo(const FMaterialParameterInfo & ParameterInfo)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337247)

Комментарий исходника

```
Get the current scalar (float) parameter value from an MID, using MPI (to allow access to layer parameters)
```

<a id="sym-1377686"></a>

## UMaterialInstanceDynamic::SetTextureParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 65 · prototype

```
void UMaterialInstanceDynamic::SetTextureParameterValue(FName ParameterName,class UTexture * Value)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337248)

Комментарий исходника

```
Set an MID texture parameter value
```

<a id="sym-1377687"></a>

## UMaterialInstanceDynamic::SetTextureParameterValueByInfo

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 69 · prototype

```
void UMaterialInstanceDynamic::SetTextureParameterValueByInfo(const FMaterialParameterInfo & ParameterInfo,class UTexture * Value)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337249)

Комментарий исходника

```
Set an MID texture parameter value using MPI (to allow access to layer parameters)
```

<a id="sym-1377688"></a>

## UMaterialInstanceDynamic::SetRuntimeVirtualTextureParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 73 · prototype

```
void UMaterialInstanceDynamic::SetRuntimeVirtualTextureParameterValue(FName ParameterName,class URuntimeVirtualTexture * Value)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337250)

Комментарий исходника

```
Set an MID texture parameter value
```

<a id="sym-1377689"></a>

## UMaterialInstanceDynamic::SetRuntimeVirtualTextureParameterValueByInfo

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 77 · prototype

```
void UMaterialInstanceDynamic::SetRuntimeVirtualTextureParameterValueByInfo(const FMaterialParameterInfo & ParameterInfo,class URuntimeVirtualTexture * Value)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337251)

Комментарий исходника

```
Set an MID texture parameter value using MPI (to allow access to layer parameters)
```

<a id="sym-1377690"></a>

## UMaterialInstanceDynamic::SetSparseVolumeTextureParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 81 · prototype

```
void UMaterialInstanceDynamic::SetSparseVolumeTextureParameterValue(FName ParameterName,class USparseVolumeTexture * Value)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337252)

Комментарий исходника

```
Set an MID texture parameter value
```

<a id="sym-1377691"></a>

## UMaterialInstanceDynamic::K2_GetTextureParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 85 · prototype

```
class:UTexture * UMaterialInstanceDynamic::K2_GetTextureParameterValue(FName ParameterName)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337253)

Комментарий исходника

```
Get the current MID texture parameter value
```

<a id="sym-1377692"></a>

## UMaterialInstanceDynamic::K2_GetTextureParameterValueByInfo

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 89 · prototype

```
class:UTexture * UMaterialInstanceDynamic::K2_GetTextureParameterValueByInfo(const FMaterialParameterInfo & ParameterInfo)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337254)

Комментарий исходника

```
Get the current MID texture parameter value, using MPI (to allow access to layer parameters)
```

<a id="sym-1377693"></a>

## UMaterialInstanceDynamic::SetTextureCollectionParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 93 · prototype

```
void UMaterialInstanceDynamic::SetTextureCollectionParameterValue(FName ParameterName,UTextureCollection * Value)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337256)

Комментарий исходника

```
Set an MID texture collection parameter value
```

<a id="sym-1377694"></a>

## UMaterialInstanceDynamic::SetTextureCollectionParameterValueByInfo

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 97 · prototype

```
void UMaterialInstanceDynamic::SetTextureCollectionParameterValueByInfo(const FMaterialParameterInfo & ParameterInfo,UTextureCollection * Value)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337255)

Комментарий исходника

```
Set an MID texture collection parameter value using MPI (to allow access to layer parameters)
```

<a id="sym-1377695"></a>

## UMaterialInstanceDynamic::K2_GetTextureCollectionParameterValueByInfo

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 101 · prototype

```
UTextureCollection * UMaterialInstanceDynamic::K2_GetTextureCollectionParameterValueByInfo(const FMaterialParameterInfo & ParameterInfo)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337257)

Комментарий исходника

```
Get the current MID texture collection parameter value, using MPI (to allow access to layer parameters)
```

<a id="sym-1377696"></a>

## UMaterialInstanceDynamic::K2_GetTextureCollectionParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 105 · prototype

```
UTextureCollection * UMaterialInstanceDynamic::K2_GetTextureCollectionParameterValue(FName ParameterName)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337258)

Комментарий исходника

```
Get the current MID texture collection parameter value
```

<a id="sym-1377697"></a>

## UMaterialInstanceDynamic::SetVectorParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 109 · prototype

```
void UMaterialInstanceDynamic::SetVectorParameterValue(FName ParameterName,FLinearColor Value)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337235)

Комментарий исходника

```
Set an MID vector parameter value
```

<a id="sym-1377698"></a>

## UMaterialInstanceDynamic::SetVectorParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 112 · function

```
void UMaterialInstanceDynamic::SetVectorParameterValue(FName ParameterName,const FVector & Value)
```

AST · строки 112–112

```
112 Вызывает SetVectorParameterValue(ParameterName, FLinearColor(Value))
```

<a id="sym-1377699"></a>

## UMaterialInstanceDynamic::SetVectorParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 113 · function

```
void UMaterialInstanceDynamic::SetVectorParameterValue(FName ParameterName,const FVector4 & Value)
```

AST · строки 113–113

```
113 Вызывает SetVectorParameterValue(ParameterName, FLinearColor(Value))
```

<a id="sym-1377700"></a>

## UMaterialInstanceDynamic::SetDoubleVectorParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 117 · prototype

```
void UMaterialInstanceDynamic::SetDoubleVectorParameterValue(FName ParameterName,FVector4 Value)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337236)

Комментарий исходника

```
Set an MID vector parameter value
```

<a id="sym-1377701"></a>

## UMaterialInstanceDynamic::SetVectorParameterValueByInfo

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 121 · prototype

```
void UMaterialInstanceDynamic::SetVectorParameterValueByInfo(const FMaterialParameterInfo & ParameterInfo,FLinearColor Value)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337237)

Комментарий исходника

```
Set an MID vector parameter value, using MPI (to allow access to layer parameters)
```

<a id="sym-1377702"></a>

## UMaterialInstanceDynamic::SetVectorParameterValueByInfo

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 123 · function

```
void UMaterialInstanceDynamic::SetVectorParameterValueByInfo(const FMaterialParameterInfo & ParameterInfo,const FVector & Value)
```

AST · строки 123–123

```
123 Вызывает SetVectorParameterValueByInfo(ParameterInfo, FLinearColor(Value))
```

<a id="sym-1377703"></a>

## UMaterialInstanceDynamic::SetVectorParameterValueByInfo

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 124 · function

```
void UMaterialInstanceDynamic::SetVectorParameterValueByInfo(const FMaterialParameterInfo & ParameterInfo,const FVector4 & Value)
```

AST · строки 124–124

```
124 Вызывает SetVectorParameterValueByInfo(ParameterInfo, FLinearColor(Value))
```

<a id="sym-1377704"></a>

## UMaterialInstanceDynamic::K2_GetVectorParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 128 · prototype

```
FLinearColor UMaterialInstanceDynamic::K2_GetVectorParameterValue(FName ParameterName)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337238)

Комментарий исходника

```
Get the current MID vector parameter value
```

<a id="sym-1377705"></a>

## UMaterialInstanceDynamic::K2_GetVectorParameterValueByInfo

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 132 · prototype

```
FLinearColor UMaterialInstanceDynamic::K2_GetVectorParameterValueByInfo(const FMaterialParameterInfo & ParameterInfo)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337239)

Комментарий исходника

```
Get the current MID vector parameter value, using MPI (to allow access to layer parameters)
```

<a id="sym-1377706"></a>

## UMaterialInstanceDynamic::K2_InterpolateMaterialInstanceParams

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 144 · prototype

```
void UMaterialInstanceDynamic::K2_InterpolateMaterialInstanceParams(UMaterialInstance * SourceA,UMaterialInstance * SourceB,float Alpha)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337265)

Комментарий исходника

```
Interpolates the scalar and vector parameters of this material instance based on two other material instances, and an alpha blending factor
The output is the object itself (this).
Supports the case SourceA==this || SourceB==this
Both material have to be from the same base material
@param SourceA value that is used for Alpha=0, silently ignores the case if 0
@param SourceB value that is used for Alpha=1, silently ignores the case if 0
@param Alpha usually in the range 0..1, values outside the range extrapolate
```

<a id="sym-1377707"></a>

## UMaterialInstanceDynamic::K2_CopyMaterialInstanceParameters

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 154 · prototype

```
void UMaterialInstanceDynamic::K2_CopyMaterialInstanceParameters(UMaterialInterface * Source,bool bQuickParametersOnly=false)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337266)

Комментарий исходника

```
Copies over parameters given a material interface (copy each instance following the hierarchy)
Very slow implementation, avoid using at runtime. Hopefully we can replace it later with something like CopyInterpParameters()
The output is the object itself (this). Copying 'quick parameters only' will result in a much
faster copy process but will only copy dynamic scalar, vector and texture parameters on clients.
@param bQuickParametersOnly Copy scalar, vector and texture parameters only. Much faster but may not include required data
```

<a id="sym-1377708"></a>

## UMaterialInstanceDynamic::CopyMaterialUniformParameters

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 162 · prototype

```
void UMaterialInstanceDynamic::CopyMaterialUniformParameters(UMaterialInterface * Source)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337267)

Комментарий исходника

```
Copies the uniform parameters (scalar, vector and texture) from a material or instance hierarchy.
This will typically be faster than parsing all expressions but still slow as it must walk the full
material hierarchy as each parameter may be overridden at any level in the chain.
Note: This will not copy static or font parameters
```

<a id="sym-1377709"></a>

## UMaterialInstanceDynamic::CopyInterpParameters

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 171 · prototype

```
void UMaterialInstanceDynamic::CopyInterpParameters(UMaterialInstance * Source)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337268)

Комментарий исходника

```
Copies over parameters given a material instance (only copy from the instance, not following the hierarchy)
much faster than K2_CopyMaterialInstanceParameters(), 
The output is the object itself (this).
@param Source ignores the call if 0
```

<a id="sym-1377710"></a>

## UMaterialInstanceDynamic::Create

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 176 · prototype

```
UMaterialInstanceDynamic * UMaterialInstanceDynamic::Create(class UMaterialInterface * ParentMaterial,class UObject * InOuter,FName Name=NAME_None)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337234)

Комментарий исходника

```
Create a material instance dynamic parented to the specified material. [Optional] Specify name.
```

<a id="sym-1377711"></a>

## UMaterialInstanceDynamic::SetFontParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 184 · prototype

```
void UMaterialInstanceDynamic::SetFontParameterValue(const FMaterialParameterInfo & ParameterInfo,class UFont * FontValue,int32 FontPage)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337259)

Комментарий исходника

```
Set the value of the given font parameter.  
@param ParameterName - The name of the font parameter
@param OutFontValue - New font value to set for this MIC
@param OutFontPage - New font page value to set for this MIC
```

<a id="sym-1377712"></a>

## UMaterialInstanceDynamic::ClearParameterValues

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 187 · prototype

```
void UMaterialInstanceDynamic::ClearParameterValues()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337260)

Комментарий исходника

```
Remove all parameter values
```

<a id="sym-1377713"></a>

## UMaterialInstanceDynamic::CopyParameterOverrides

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 194 · prototype

```
void UMaterialInstanceDynamic::CopyParameterOverrides(UMaterialInstance * MaterialInstance)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337269)

Комментарий исходника

```
Copy parameter values from another material instance. This will copy only
parameters explicitly overridden in that material instance!!
```

<a id="sym-1377714"></a>

## UMaterialInstanceDynamic::CopyScalarAndVectorParameters

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 201 · prototype

```
void UMaterialInstanceDynamic::CopyScalarAndVectorParameters(const UMaterialInterface & SourceMaterialToCopyFrom,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337004)

Комментарий исходника

```
Copy all interpolatable (scalar/vector) parameters from *SourceMaterialToCopyFrom to *this, using the current QualityLevel and given FeatureLevel
For runtime use. More specialized and efficient than CopyMaterialInstanceParameters().
```

<a id="sym-1377715"></a>

## UMaterialInstanceDynamic::CopyScalarAndVectorParameters

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 202 · prototype

```
void UMaterialInstanceDynamic::CopyScalarAndVectorParameters(const UMaterialInterface & SourceMaterialToCopyFrom,EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337005)

<a id="sym-1377716"></a>

## UMaterialInstanceDynamic::SetNaniteOverride

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 204 · prototype

```
void UMaterialInstanceDynamic::SetNaniteOverride(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337006)

<a id="sym-1377717"></a>

## UMaterialInstanceDynamic::HasOverridenBaseProperties

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 206 · function

```
bool UMaterialInstanceDynamic::HasOverridenBaseProperties() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 206–206

```
206 Возвращает false
```

<a id="sym-1377718"></a>

## UMaterialInstanceDynamic::GetOpacityMaskClipValue

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 209 · prototype

```
float UMaterialInstanceDynamic::GetOpacityMaskClipValue() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337007)

Комментарий исходника

```
Material base property overrides. MIDs cannot override these so they just grab from their parent.
```

<a id="sym-1377719"></a>

## UMaterialInstanceDynamic::GetCastDynamicShadowAsMasked

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 210 · prototype

```
bool UMaterialInstanceDynamic::GetCastDynamicShadowAsMasked() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337008)

<a id="sym-1377720"></a>

## UMaterialInstanceDynamic::GetShadingModels

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 211 · prototype

```
FMaterialShadingModelField UMaterialInstanceDynamic::GetShadingModels() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337023)

<a id="sym-1377721"></a>

## UMaterialInstanceDynamic::IsShadingModelFromMaterialExpression

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 212 · prototype

```
bool UMaterialInstanceDynamic::IsShadingModelFromMaterialExpression() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337024)

<a id="sym-1377722"></a>

## UMaterialInstanceDynamic::GetBlendMode

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 213 · prototype

```
EBlendMode UMaterialInstanceDynamic::GetBlendMode() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337009)

<a id="sym-1377723"></a>

## UMaterialInstanceDynamic::IsTwoSided

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 214 · prototype

```
bool UMaterialInstanceDynamic::IsTwoSided() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337010)

<a id="sym-1377724"></a>

## UMaterialInstanceDynamic::IsThinSurface

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 215 · prototype

```
bool UMaterialInstanceDynamic::IsThinSurface() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337011)

<a id="sym-1377725"></a>

## UMaterialInstanceDynamic::IsTranslucencyWritingVelocity

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 216 · prototype

```
bool UMaterialInstanceDynamic::IsTranslucencyWritingVelocity() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337012)

<a id="sym-1377726"></a>

## UMaterialInstanceDynamic::IsDitheredLODTransition

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 217 · prototype

```
bool UMaterialInstanceDynamic::IsDitheredLODTransition() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337013)

<a id="sym-1377727"></a>

## UMaterialInstanceDynamic::IsMasked

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 218 · prototype

```
bool UMaterialInstanceDynamic::IsMasked() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337014)

<a id="sym-1377728"></a>

## UMaterialInstanceDynamic::GetDisplacementScaling

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 219 · prototype

```
FDisplacementScaling UMaterialInstanceDynamic::GetDisplacementScaling() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337018)

<a id="sym-1377729"></a>

## UMaterialInstanceDynamic::IsDisplacementFadeEnabled

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 220 · prototype

```
bool UMaterialInstanceDynamic::IsDisplacementFadeEnabled() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337019)

<a id="sym-1377730"></a>

## UMaterialInstanceDynamic::GetDisplacementFadeRange

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 221 · prototype

```
FDisplacementFadeRange UMaterialInstanceDynamic::GetDisplacementFadeRange() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337020)

<a id="sym-1377731"></a>

## UMaterialInstanceDynamic::GetMaxWorldPositionOffsetDisplacement

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 222 · prototype

```
float UMaterialInstanceDynamic::GetMaxWorldPositionOffsetDisplacement() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337021)

<a id="sym-1377732"></a>

## UMaterialInstanceDynamic::HasPixelAnimation

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 223 · prototype

```
bool UMaterialInstanceDynamic::HasPixelAnimation() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337022)

<a id="sym-1377733"></a>

## UMaterialInstanceDynamic::GetUsageFlags

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 224 · prototype

```
uint32 UMaterialInstanceDynamic::GetUsageFlags() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337015)

<a id="sym-1377734"></a>

## UMaterialInstanceDynamic::GetUsageByFlag

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 225 · prototype

```
bool UMaterialInstanceDynamic::GetUsageByFlag(EMaterialUsage Usage) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337016)

<a id="sym-1377735"></a>

## UMaterialInstanceDynamic::SetMaterialUsage

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 226 · prototype

```
bool UMaterialInstanceDynamic::SetMaterialUsage(EMaterialUsage Usage)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337017)

<a id="sym-1377736"></a>

## UMaterialInstanceDynamic::GetTextureDensity

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 236 · prototype

```
float UMaterialInstanceDynamic::GetTextureDensity(FName TextureName,const struct FMeshUVChannelInfo & UVChannelData) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337270)

Комментарий исходника

```
This overrides does the remapping before looking at the parent data.
```

<a id="sym-1377737"></a>

## UMaterialInstanceDynamic::InitializeMID

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 240 · prototype

```
void UMaterialInstanceDynamic::InitializeMID(class UMaterialInterface * ParentMaterial)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337233)

<a id="sym-1377738"></a>

## UMaterialInstanceDynamic::UpdateCachedDataDynamic

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 244 · prototype

```
void UMaterialInstanceDynamic::UpdateCachedDataDynamic()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337231)

<a id="sym-1377739"></a>

## UMaterialInstanceDynamic::UpdateCachedLayerData

Source/Runtime/Engine/Public/Materials/MaterialInstanceDynamic.h, строка 248 · prototype

```
void UMaterialInstanceDynamic::UpdateCachedLayerData()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337230)

Комментарий исходника

```
Allocates CachedData if needed, populates ParentLayerIndexRemap from the parent's layers,
 and pushes the result to the render proxy. Does NOT touch the texture-sampling cache.
```

<a id="sym-1377740"></a>

## MaterialInstance_Private::FindClosestExpressionByGUIDRecursive

Source/Runtime/Engine/Public/Materials/MaterialInstanceUpdateParameterSet.h, строка 18 · function

```
void MaterialInstance_Private::FindClosestExpressionByGUIDRecursive(const FName & InName,const FGuid & InGUID,TConstArrayView<TObjectPtr<UMaterialExpression>> InMaterialExpression,ExpressionType * & OutExpression)
```

AST · строки 18–72

```
20 Цикл — for (int32 ExpressionIndex = 0; ExpressionIndex < InMaterialExpression.Num(); ExpressionIndex++)
22   Объявляет — UMaterialExpression* ExpressionPtr = InMaterialExpression[ExpressionIndex];
23   Объявляет — UMaterialExpressionMaterialFunctionCall* MaterialFunctionCall = Cast<UMaterialExpressionMaterialFunctionCall>(ExpressionPtr);
24   Объявляет — UMaterialExpressionMaterialAttributeLayers* MaterialLayers = Cast<UMaterialExpressionMaterialAttributeLayers>(ExpressionPtr);
26   Если (ExpressionPtr && ExpressionPtr->GetParameterExpressionId() == InGUID)
28     Вызывает check(ExpressionPtr->bIsParameterExpression)
29     Если (ExpressionType* ParamExpression = Cast<ExpressionType>(ExpressionPtr))
40       Если (!OutExpression || InName == ParamExpression->ParameterName)
42         Записывает в OutExpression значение ParamExpression
46   Иначе
46     Если (MaterialFunctionCall && MaterialFunctionCall->MaterialFunction)
48       Вызывает FindClosestExpressionByGUIDRecursive<ExpressionType>(InName, InGUID, MaterialFunctionCall->MaterialFunction->GetExpressions(), OutExpression)
50     Иначе
50       Если (MaterialLayers)
52         Объявляет — const TArray<UMaterialFunctionInterface*>& Layers = MaterialLayers->GetLayers();
53         Объявляет — const TArray<UMaterialFunctionInterface*>& Blends = MaterialLayers->GetBlends();
55         Перебор — for (const auto* Layer : Layers)
57           Если (Layer)
59             Вызывает FindClosestExpressionByGUIDRecursive<ExpressionType>(InName, InGUID, Layer->GetExpressions(), OutExpression)
63         Перебор — for (const auto* Blend : Blends)
65           Если (Blend)
67             Вызывает FindClosestExpressionByGUIDRecursive<ExpressionType>(InName, InGUID, Blend->GetExpressions(), OutExpression)
```

<a id="sym-1377741"></a>

## MaterialInstance_Private::UpdateParameter_FullTraversal

Source/Runtime/Engine/Public/Materials/MaterialInstanceUpdateParameterSet.h, строка 75 · function

```
bool MaterialInstance_Private::UpdateParameter_FullTraversal(ParameterType & Parameter,UMaterial * ParentMaterial)
```

AST · строки 75–118

```
77 Перебор — for (UMaterialExpression* Expression : ParentMaterial->GetExpressions())
79   Если (Expression->IsA<ExpressionType>())
81     Объявляет — ExpressionType* ParameterExpression = CastChecked<ExpressionType>(Expression);
82     Если (ParameterExpression->ParameterName == Parameter.ParameterInfo.Name)
84       Записывает в Parameter.ExpressionGUID значение ParameterExpression->ExpressionGUID
85       Возвращает true
88   Иначе
88     Если (UMaterialExpressionMaterialFunctionCall* FunctionCall = Cast<UMaterialExpressionMaterialFunctionCall>(Expression))
90       Если (FunctionCall->MaterialFunction && FunctionCall->MaterialFunction->UpdateParameterSet<ParameterType, ExpressionType>(Parameter))
92         Возвращает true
95     Иначе
95       Если (UMaterialExpressionMaterialAttributeLayers* LayersExpression = Cast<UMaterialExpressionMaterialAttributeLayers>(Expression))
97         Объявляет — const TArray<UMaterialFunctionInterface*> Layers = LayersExpression->GetLayers();
98         Объявляет — const TArray<UMaterialFunctionInterface*> Blends = LayersExpression->GetBlends();
100         Перебор — for (auto* Layer : Layers)
102           Если (Layer && Layer->UpdateParameterSet<ParameterType, ExpressionType>(Parameter))
104             Возвращает true
108         Перебор — for (auto* Blend : Blends)
110           Если (Blend && Blend->UpdateParameterSet<ParameterType, ExpressionType>(Parameter))
112             Возвращает true
117 Возвращает false
```

<a id="sym-1377742"></a>

## MaterialInstance_Private::UpdateParameterSet_FullTraversal

Source/Runtime/Engine/Public/Materials/MaterialInstanceUpdateParameterSet.h, строка 121 · function

```
bool MaterialInstance_Private::UpdateParameterSet_FullTraversal(TArray<ParameterType> & Parameters,UMaterial * ParentMaterial)
```

AST · строки 121–162

```
123 Объявляет — bool bChanged = false;
127 Цикл — for (int32 ParameterIdx = 0; ParameterIdx < Parameters.Num(); ParameterIdx++)
129   Объявляет — bool bTryToFindByName = true;
131   Объявляет — ParameterType& Parameter = Parameters[ParameterIdx];
133   Если (Parameter.ExpressionGUID.IsValid())
135     Объявляет — ExpressionType* Expression = nullptr;
136     Вызывает FindClosestExpressionByGUIDRecursive<ExpressionType>(Parameter.ParameterInfo.Name, Parameter.ExpressionGUID, ParentMaterial->GetExpressions(), Expression)
139     Если (Expression)
141       Записывает в bTryToFindByName значение false
143       Если (Parameter.ParameterInfo.Name != Expression->ParameterName)
145         Записывает в Parameter.ParameterInfo.Name значение Expression->ParameterName
146         Записывает в bChanged значение true
152   Если (bTryToFindByName && GIsEditor && !FApp::IsGame())
154     Если (UpdateParameter_FullTraversal<ParameterType, ExpressionType>(Parameter, ParentMaterial))
156       Записывает в bChanged значение true
161 Возвращает bChanged
```

<a id="sym-1377743"></a>

## MaterialInstance_Private::UpdateParameterSet_WithCachedData

Source/Runtime/Engine/Public/Materials/MaterialInstanceUpdateParameterSet.h, строка 166 · function

```
bool MaterialInstance_Private::UpdateParameterSet_WithCachedData(EMaterialParameterType ParamTypeEnum,TArray<ParameterType> & Parameters,UMaterial * ParentMaterial)
```

AST · строки 166–232

```
168 Объявляет — bool bChanged = false;
170 Объявляет — TArray<FMaterialParameterInfo> CachedParamInfos;
171 Объявляет — TArray<FGuid> CachedParamGuids;
172 Вызывает ParentMaterial->GetAllParameterInfoOfType(ParamTypeEnum, CachedParamInfos, CachedParamGuids)
173 Объявляет — int32 NumCachedParams = CachedParamGuids.Num();
174 Вызывает check(NumCachedParams == CachedParamInfos.Num())
178 Цикл — for (int32 ParameterIdx = 0; ParameterIdx < Parameters.Num(); ParameterIdx++)
180   Объявляет — bool bTryToFindByName = true;
182   Объявляет — ParameterType& Parameter = Parameters[ParameterIdx];
184   Если (Parameter.ExpressionGUID.IsValid())
186     Объявляет — int32 CachedParamCandidate = INDEX_NONE;
187     Цикл — for (int32 CachedParamIdx = 0; CachedParamIdx < NumCachedParams; ++CachedParamIdx)
189       Если (CachedParamGuids[CachedParamIdx] == Parameter.ExpressionGUID)
200         Если ((CachedParamCandidate == INDEX_NONE) || Parameter.ParameterInfo.Name == CachedParamInfos[CachedParamIdx].Name)
202           Записывает в CachedParamCandidate значение CachedParamIdx
208     Если (CachedParamCandidate != INDEX_NONE)
210       Объявляет — const FMaterialParameterInfo& CandidateParamInfo = CachedParamInfos[CachedParamCandidate];
211       Записывает в bTryToFindByName значение false
213       Если (Parameter.ParameterInfo.Name != CandidateParamInfo.Name)
215         Записывает в Parameter.ParameterInfo.Name значение CandidateParamInfo.Name
216         Записывает в bChanged значение true
222   Если (bTryToFindByName && GIsEditor && !FApp::IsGame())
224     Если (UpdateParameter_FullTraversal<ParameterType, ExpressionType>(Parameter, ParentMaterial))
226       Записывает в bChanged значение true
231 Возвращает bChanged
```

<a id="sym-1377744"></a>

## UpdateParameterSet

Source/Runtime/Engine/Public/Materials/MaterialInstanceUpdateParameterSet.h, строка 245 · function

```
bool UpdateParameterSet(TArray<ParameterType> & Parameters,UMaterial * ParentMaterial)
```

AST · строки 245–245

```
245 Возвращает MaterialInstance_Private::UpdateParameterSet_FullTraversal<ParameterType, ExpressionType>(Parameters, ParentMaterial)
```

<a id="sym-1377745"></a>

## UpdateParameterSet

Source/Runtime/Engine/Public/Materials/MaterialInstanceUpdateParameterSet.h, строка 251 · function

```
bool UpdateParameterSet(TArray<FScalarParameterValue> & Parameters,UMaterial * ParentMaterial)
```

AST · строки 251–254

```
253 Возвращает MaterialInstance_Private::UpdateParameterSet_WithCachedData<FScalarParameterValue, ExpressionType>(EMaterialParameterType::Scalar, Parameters, ParentMaterial)
```

<a id="sym-1377746"></a>

## UpdateParameterSet

Source/Runtime/Engine/Public/Materials/MaterialInstanceUpdateParameterSet.h, строка 256 · function

```
bool UpdateParameterSet(TArray<FVectorParameterValue> & Parameters,UMaterial * ParentMaterial)
```

AST · строки 256–259

```
258 Возвращает MaterialInstance_Private::UpdateParameterSet_WithCachedData<FVectorParameterValue, ExpressionType>(EMaterialParameterType::Vector, Parameters, ParentMaterial)
```

<a id="sym-1377747"></a>

## UpdateParameterSet

Source/Runtime/Engine/Public/Materials/MaterialInstanceUpdateParameterSet.h, строка 261 · function

```
bool UpdateParameterSet(TArray<FDoubleVectorParameterValue> & Parameters,UMaterial * ParentMaterial)
```

AST · строки 261–264

```
263 Возвращает MaterialInstance_Private::UpdateParameterSet_WithCachedData<FDoubleVectorParameterValue, ExpressionType>(EMaterialParameterType::DoubleVector, Parameters, ParentMaterial)
```

<a id="sym-1377748"></a>

## UpdateParameterSet

Source/Runtime/Engine/Public/Materials/MaterialInstanceUpdateParameterSet.h, строка 266 · function

```
bool UpdateParameterSet(TArray<FTextureParameterValue> & Parameters,UMaterial * ParentMaterial)
```

AST · строки 266–269

```
268 Возвращает MaterialInstance_Private::UpdateParameterSet_WithCachedData<FTextureParameterValue, ExpressionType>(EMaterialParameterType::Texture, Parameters, ParentMaterial)
```

<a id="sym-1377749"></a>

## UpdateParameterSet

Source/Runtime/Engine/Public/Materials/MaterialInstanceUpdateParameterSet.h, строка 271 · function

```
bool UpdateParameterSet(TArray<FTextureCollectionParameterValue> & Parameters,UMaterial * ParentMaterial)
```

AST · строки 271–274

```
273 Возвращает MaterialInstance_Private::UpdateParameterSet_WithCachedData<FTextureCollectionParameterValue, ExpressionType>(EMaterialParameterType::TextureCollection, Parameters, ParentMaterial)
```

<a id="sym-1377750"></a>

## UpdateParameterSet

Source/Runtime/Engine/Public/Materials/MaterialInstanceUpdateParameterSet.h, строка 276 · function

```
bool UpdateParameterSet(TArray<FFontParameterValue> & Parameters,UMaterial * ParentMaterial)
```

AST · строки 276–279

```
278 Возвращает MaterialInstance_Private::UpdateParameterSet_WithCachedData<FFontParameterValue, ExpressionType>(EMaterialParameterType::Font, Parameters, ParentMaterial)
```

<a id="sym-1377751"></a>

## UpdateParameterSet

Source/Runtime/Engine/Public/Materials/MaterialInstanceUpdateParameterSet.h, строка 281 · function

```
bool UpdateParameterSet(TArray<FRuntimeVirtualTextureParameterValue> & Parameters,UMaterial * ParentMaterial)
```

AST · строки 281–284

```
283 Возвращает MaterialInstance_Private::UpdateParameterSet_WithCachedData<FRuntimeVirtualTextureParameterValue, ExpressionType>(EMaterialParameterType::RuntimeVirtualTexture, Parameters, ParentMaterial)
```

<a id="sym-1377752"></a>

## UpdateParameterSet

Source/Runtime/Engine/Public/Materials/MaterialInstanceUpdateParameterSet.h, строка 286 · function

```
bool UpdateParameterSet(TArray<FSparseVolumeTextureParameterValue> & Parameters,UMaterial * ParentMaterial)
```

AST · строки 286–289

```
288 Возвращает MaterialInstance_Private::UpdateParameterSet_WithCachedData<FSparseVolumeTextureParameterValue, ExpressionType>(EMaterialParameterType::SparseVolumeTexture, Parameters, ParentMaterial)
```

<a id="sym-1377753"></a>

## UpdateParameterSet

Source/Runtime/Engine/Public/Materials/MaterialInstanceUpdateParameterSet.h, строка 291 · function

```
bool UpdateParameterSet(TArray<FStaticSwitchParameter> & Parameters,UMaterial * ParentMaterial)
```

AST · строки 291–294

```
293 Возвращает MaterialInstance_Private::UpdateParameterSet_WithCachedData<FStaticSwitchParameter, ExpressionType>(EMaterialParameterType::StaticSwitch, Parameters, ParentMaterial)
```

<a id="sym-1377754"></a>

## UpdateParameterSet

Source/Runtime/Engine/Public/Materials/MaterialInstanceUpdateParameterSet.h, строка 296 · function

```
bool UpdateParameterSet(TArray<FStaticComponentMaskParameter> & Parameters,UMaterial * ParentMaterial)
```

AST · строки 296–299

```
298 Возвращает MaterialInstance_Private::UpdateParameterSet_WithCachedData<FStaticComponentMaskParameter, ExpressionType>(EMaterialParameterType::StaticComponentMask, Parameters, ParentMaterial)
```

<a id="sym-1377755"></a>

## UpdateParameterSet

Source/Runtime/Engine/Public/Materials/MaterialInstanceUpdateParameterSet.h, строка 301 · function

```
bool UpdateParameterSet(TArray<FParameterCollectionParameterValue> & Parameters,UMaterial * ParentMaterial)
```

AST · строки 301–304

```
303 Возвращает MaterialInstance_Private::UpdateParameterSet_WithCachedData<FParameterCollectionParameterValue, ExpressionType>(EMaterialParameterType::ParameterCollection, Parameters, ParentMaterial)
```

<a id="sym-1377756"></a>

## GetCurrentMaterialQualityLevelChecked

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 138 · prototype

```
EMaterialQualityLevel::Type GetCurrentMaterialQualityLevelChecked()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337343)

<a id="sym-1377757"></a>

## FLightmassMaterialInterfaceSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 146 · prototype

```
FLightmassMaterialInterfaceSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1377758"></a>

## FLightmassMaterialInterfaceSettings::FLightmassMaterialInterfaceSettings

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 184 · function

```
FLightmassMaterialInterfaceSettings::FLightmassMaterialInterfaceSettings()
```

AST · строки 184–193

```
185 Инициализирует — : EmissiveBoost(1.0f) , DiffuseBoost(1.0f) , ExportResolutionScale(1.0f) , bCastShadowAsMasked(false) , bOverrideCastShadowAsMasked(false) , bOverrideEmissiveBoost(false) , bOverrideDiffuseBoost(false) , bOverrideExportResolutionScale(false)
193 Пустое тело функции.
```

<a id="sym-1377759"></a>

## FMaterialTextureInfo::FMaterialTextureInfo

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 204 · function

```
GENERATED_USTRUCT_BODY () FMaterialTextureInfo::FMaterialTextureInfo()
```

AST · строки 204–209

```
204 Инициализирует — : SamplingScale(0), UVChannelIndex(INDEX_NONE)
206 Ветка препроцессора — #if WITH_EDITORONLY_DATA
207   Записывает в TextureIndex значение INDEX_NONE
```

<a id="sym-1377760"></a>

## FMaterialTextureInfo::FMaterialTextureInfo

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 211 · function

```
FMaterialTextureInfo::FMaterialTextureInfo(ENoInit)
```

AST · строки 211–211

```
211 Пустое тело функции.
```

<a id="sym-1377761"></a>

## FMaterialTextureInfo::IsValid

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 239 · prototype

```
bool FMaterialTextureInfo::IsValid(bool bCheckTextureIndex=false) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337515)

Комментарий исходника

```
Return whether the data is valid to be used
```

<a id="sym-1377762"></a>

## FMaterialInheritanceChain::checkSlow

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 254 · prototype

```
FMaterialInheritanceChain::checkSlow(BaseMaterial)
```

[Одноимённые определения макроса](macros.md#macro-2276)

Употребления имени в той же области · [строка 255](symbols-1378.md#sym-1377763)

<a id="sym-1377763"></a>

## FMaterialInheritanceChain::GetCachedExpressionData

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 255 · function

```
const FMaterialCachedExpressionData & FMaterialInheritanceChain::GetCachedExpressionData() const
```

Границы Ctags · строки 255–255

```
255 Вызывает checkSlow(CachedExpressionData)
255 Возвращает *CachedExpressionData
```

<a id="sym-1377764"></a>

## FTextureSamplingInfo::FTextureSamplingInfo

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 287 · function

```
FTextureSamplingInfo::FTextureSamplingInfo()
```

AST · строки 287–293

```
289 Цикл — for (uint32 Index = 0; Index < MAX_TEXCOORDS; ++Index)
291   Записывает в ChannelMinSamplingScale[Index] значение UE_MAX_FLT
```

<a id="sym-1377765"></a>

## FTextureSamplingInfo::FTextureSamplingInfo

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 295 · function

```
FTextureSamplingInfo::FTextureSamplingInfo(UTexture * InTexture)
```

AST · строки 295–299

```
296 Инициализирует — : FTextureSamplingInfo()
298 Записывает в Texture значение InTexture
```

<a id="sym-1377766"></a>

## FTextureSamplingInfo::GetTextureDensity

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 305 · prototype

```
float FTextureSamplingInfo::GetTextureDensity(const FMeshUVChannelInfo & UVChannelData) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337520)

<a id="sym-1377767"></a>

## FTextureSamplingInfo::operator ==

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 306 · prototype

```
bool FTextureSamplingInfo::operator ==(const FTextureSamplingInfo &) const
```

Явное объявление · строки 306–306

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1377768"></a>

## FMaterialCachedTexturesSamplingInfo::AddReferencedObjects

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 320 · prototype

```
void FMaterialCachedTexturesSamplingInfo::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337394)

<a id="sym-1377769"></a>

## FMaterialCachedTexturesSamplingInfo::GetStreamingRenderAssetPrimitiveInfo

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 321 · prototype

```
void FMaterialCachedTexturesSamplingInfo::GetStreamingRenderAssetPrimitiveInfo(const FBoxSphereBounds & ComponentBounds,const float ComponentScaling,const FMeshUVChannelInfo & InUVChannelData,const EMaterialQualityLevel::Type & MaterialQualityLevel,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingTextures) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337395)

<a id="sym-1377770"></a>

## UMaterialInterfaceEditorOnlyData::UMaterialInterfaceEditorOnlyData

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 334 · prototype

```
UMaterialInterfaceEditorOnlyData::UMaterialInterfaceEditorOnlyData()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337540)

<a id="sym-1377771"></a>

## UMaterialInterfaceEditorOnlyData::UMaterialInterfaceEditorOnlyData

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 335 · prototype

```
UMaterialInterfaceEditorOnlyData::UMaterialInterfaceEditorOnlyData(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337541)

<a id="sym-1377772"></a>

## UMaterialInterfaceEditorOnlyData::~UMaterialInterfaceEditorOnlyData

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 336 · prototype

```
UMaterialInterfaceEditorOnlyData::~UMaterialInterfaceEditorOnlyData()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337542)

<a id="sym-1377773"></a>

## UMaterialInterfaceEditorOnlyData::Serialize

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 339 · prototype

```
void UMaterialInterfaceEditorOnlyData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337543)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1377774"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 348 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnBaseMaterialIsSet,UMaterialInterface *)
```

Явное объявление · строки 348–348

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBaseMaterialIsSet,UMaterialInterface *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1377775"></a>

## UMaterialInterface::GetEditorOnlyDataClass

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 362 · prototype

```
const UClass * UMaterialInterface::GetEditorOnlyDataClass() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337532)

<a id="sym-1377776"></a>

## UMaterialInterface::GetEditorOnlyData

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 365 · function

```
UMaterialInterfaceEditorOnlyData * UMaterialInterface::GetEditorOnlyData()
```

AST · строки 365–365

```
365 Возвращает EditorOnlyData
```

<a id="sym-1377777"></a>

## UMaterialInterface::GetEditorOnlyData

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 366 · function

```
const UMaterialInterfaceEditorOnlyData * UMaterialInterface::GetEditorOnlyData() const
```

AST · строки 366–366

```
366 Возвращает EditorOnlyData
```

<a id="sym-1377778"></a>

## UMaterialInterface::IsEditorOnlyDataValid

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 367 · function

```
bool UMaterialInterface::IsEditorOnlyDataValid() const
```

Результат определяет оператор != для левого операнда EditorOnlyData и правого операнда nullptr.

AST · строки 367–367

```
367 Возвращает EditorOnlyData != nullptr
```

<a id="sym-1377779"></a>

## UMaterialInterface::GetCachedTexturesSamplingInfo

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 371 · prototype

```
TSharedPtr<const FMaterialCachedTexturesSamplingInfo> UMaterialInterface::GetCachedTexturesSamplingInfo() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337538)

<a id="sym-1377780"></a>

## UMaterialInterface::CalculateTexturesSamplingInfo

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 372 · prototype

```
bool UMaterialInterface::CalculateTexturesSamplingInfo(UTexture * Texture,FTextureSamplingInfo & OutTextureSamplingInfo) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337539)

<a id="sym-1377781"></a>

## UMaterialInterface::CalculateTexturesSamplingInfo

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 375 · function

```
FTextureSamplingInfo UMaterialInterface::CalculateTexturesSamplingInfo(UTexture * Texture)
```

AST · строки 375–375

```
375 Возвращает FTextureSamplingInfo{}
```

<a id="sym-1377782"></a>

## UMaterialInterface::CacheTexturesSamplingInfo

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 432 · prototype

```
void UMaterialInterface::CacheTexturesSamplingInfo()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337537)

<a id="sym-1377783"></a>

## UMaterialInterface::CanCacheTexturesSamplingInfo

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 433 · prototype

```
bool UMaterialInterface::CanCacheTexturesSamplingInfo() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337535)

<a id="sym-1377784"></a>

## UMaterialInterface::IsTexturesSamplingCacheGloballyEnabled

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 439 · prototype

```
bool UMaterialInterface::IsTexturesSamplingCacheGloballyEnabled()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337534)

Комментарий исходника

```
Global gate for the texture-sampling cache, independent of any single material instance. Returns
 false while running the cook commandlet, otherwise true iff the cache is enabled by CVar or by
 FSimpleStreamableAssetManager. Both driving CVars are read-only, so this value is fixed for the
 lifetime of the process once engine init has run. CanCacheTexturesSamplingInfo() defers to this.
```

<a id="sym-1377785"></a>

## UMaterialInterface::ComputeCachedTexturesSamplingInfo

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 444 · prototype

```
TSharedPtr<FMaterialCachedTexturesSamplingInfo> UMaterialInterface::ComputeCachedTexturesSamplingInfo() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337536)

Комментарий исходника

```
Build a fresh cache from GetUsedTextures + CalculateTexturesSamplingInfo. Stateless; holds no
 locks. Callable on GT/parallel-GT only; must not run on a generic worker. Shared between the
 proactive CacheTexturesSamplingInfo path and the lazy path inside GetCachedTexturesSamplingInfo.
```

<a id="sym-1377786"></a>

## UMaterialInterface::FCacheRWLock::FCacheRWLock

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 455 · function

```
UMaterialInterface::FCacheRWLock::FCacheRWLock(bool bEnabled)
```

AST · строки 455–461

```
457 Если (bEnabled)
459   Вызывает Lock.Emplace()
```

<a id="sym-1377787"></a>

## UMaterialInterface::FCacheRWLock::ReadLock

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 463 · function

```
void UMaterialInterface::FCacheRWLock::ReadLock()
```

AST · строки 463–469

```
465 Если (Lock.IsSet())
467   Вызывает Lock->ReadLock()
```

<a id="sym-1377788"></a>

## UMaterialInterface::FCacheRWLock::ReadUnlock

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 471 · function

```
void UMaterialInterface::FCacheRWLock::ReadUnlock()
```

AST · строки 471–477

```
473 Если (Lock.IsSet())
475   Вызывает Lock->ReadUnlock()
```

<a id="sym-1377789"></a>

## UMaterialInterface::FCacheRWLock::WriteLock

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 479 · function

```
void UMaterialInterface::FCacheRWLock::WriteLock()
```

AST · строки 479–485

```
481 Если (Lock.IsSet())
483   Вызывает Lock->WriteLock()
```

<a id="sym-1377790"></a>

## UMaterialInterface::FCacheRWLock::WriteUnlock

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 487 · function

```
void UMaterialInterface::FCacheRWLock::WriteUnlock()
```

AST · строки 487–493

```
489 Если (Lock.IsSet())
491   Вызывает Lock->WriteUnlock()
```

<a id="sym-1377791"></a>

## UMaterialInterface::FAtomicCachedMaterialRelevance::Set

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 527 · function

```
void UMaterialInterface::FAtomicCachedMaterialRelevance::Set(const FCachedMaterialRelevance & InValue)
```

AST · строки 527–531

```
529 Записывает в Value значение InValue
530 Вызывает bReady.store(true, std::memory_order_release)
```

<a id="sym-1377792"></a>

## UMaterialInterface::FAtomicCachedMaterialRelevance::TryGet

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 535 · function

```
const FCachedMaterialRelevance * UMaterialInterface::FAtomicCachedMaterialRelevance::TryGet() const
```

AST · строки 535–542

```
537 Если (bReady.load(std::memory_order_acquire))
539   Возвращает &Value
541 Возвращает nullptr
```

<a id="sym-1377793"></a>

## UMaterialInterface::UMaterialInterface

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 567 · prototype

```
UMaterialInterface::UMaterialInterface()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337348)

<a id="sym-1377794"></a>

## UMaterialInterface::UMaterialInterface

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 568 · prototype

```
UMaterialInterface::UMaterialInterface(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337349)

<a id="sym-1377795"></a>

## UMaterialInterface::~UMaterialInterface

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 569 · prototype

```
UMaterialInterface::~UMaterialInterface()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337350)

<a id="sym-1377796"></a>

## UMaterialInterface::AddAssetUserData

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 572 · prototype

```
void UMaterialInterface::AddAssetUserData(UAssetUserData * InUserData)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337525)

Комментарий исходника

```
~ Begin IInterface_AssetUserData Interface
```

<a id="sym-1377797"></a>

## UMaterialInterface::RemoveUserDataOfClass

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 573 · prototype

```
void UMaterialInterface::RemoveUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337527)

<a id="sym-1377798"></a>

## UMaterialInterface::GetAssetUserDataOfClass

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 574 · prototype

```
UAssetUserData * UMaterialInterface::GetAssetUserDataOfClass(TSubclassOf<UAssetUserData> InUserDataClass)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337526)

<a id="sym-1377799"></a>

## UMaterialInterface::SetFeatureLevelToCompile

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 618 · prototype

```
void UMaterialInterface::SetFeatureLevelToCompile(ERHIFeatureLevel::Type FeatureLevel,bool bShouldCompile)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337503)

Комментарий исходника

```
Set which feature levels this material instance should compile. GMaxRHIFeatureLevel is always compiled!
```

<a id="sym-1377800"></a>

## UMaterialInterface::SetGlobalRequiredFeatureLevel

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 621 · prototype

```
void UMaterialInterface::SetGlobalRequiredFeatureLevel(ERHIFeatureLevel::Type FeatureLevel,bool bShouldCompile)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337504)

Комментарий исходника

```
Set which feature levels _all_ materials should compile to. GMaxRHIFeatureLevel is always compiled.
```

<a id="sym-1377801"></a>

## UMaterialInterface::BeginDestroy

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 624 · prototype

```
void UMaterialInterface::BeginDestroy()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337391)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1377802"></a>

## UMaterialInterface::FinishDestroy

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 625 · prototype

```
void UMaterialInterface::FinishDestroy()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337392)

<a id="sym-1377803"></a>

## UMaterialInterface::IsReadyForFinishDestroy

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 626 · prototype

```
bool UMaterialInterface::IsReadyForFinishDestroy()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337390)

<a id="sym-1377804"></a>

## UMaterialInterface::PostInitProperties

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 627 · prototype

```
void UMaterialInterface::PostInitProperties()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337397)

<a id="sym-1377805"></a>

## UMaterialInterface::Serialize

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 628 · prototype

```
void UMaterialInterface::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337352)

<a id="sym-1377806"></a>

## UMaterialInterface::PostLoad

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 629 · prototype

```
void UMaterialInterface::PostLoad()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337353)

<a id="sym-1377807"></a>

## UMaterialInterface::DeclareConstructClasses

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 631 · prototype

```
void UMaterialInterface::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337354)

<a id="sym-1377808"></a>

## UMaterialInterface::PostDuplicate

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 634 · prototype

```
void UMaterialInterface::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337398)

<a id="sym-1377809"></a>

## UMaterialInterface::PostCDOContruct

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 635 · prototype

```
void UMaterialInterface::PostCDOContruct()
```

[Разбор связанной реализации](symbols-1334.md#sym-1333784)

<a id="sym-1377810"></a>

## UMaterialInterface::Rename

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 636 · prototype

```
bool UMaterialInterface::Rename(const TCHAR * NewName=nullptr,UObject * NewOuter=nullptr,ERenameFlags Flags=REN_None)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337533)

<a id="sym-1377811"></a>

## UMaterialInterface::AddReferencedObjects

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 637 · prototype

```
void UMaterialInterface::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337393)

<a id="sym-1377812"></a>

## UMaterialInterface::PostEditChangeProperty

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 640 · prototype

```
void UMaterialInterface::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337399)

<a id="sym-1377813"></a>

## UMaterialInterface::GetAssetRegistryTagMetadata

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 641 · prototype

```
void UMaterialInterface::GetAssetRegistryTagMetadata(TMap<FName,FAssetRegistryTagMetadata> & OutMetadata) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337400)

<a id="sym-1377814"></a>

## UMaterialInterface::GetAssetRegistryTags

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 642 · prototype

```
void UMaterialInterface::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337401)

<a id="sym-1377815"></a>

## UMaterialInterface::AppendToClassSchema

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 645 · prototype

```
void UMaterialInterface::AppendToClassSchema(FAppendToClassSchemaContext & Context)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337402)

<a id="sym-1377816"></a>

## UMaterialInterface::OverrideBlendableSettings

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 650 · prototype

```
void UMaterialInterface::OverrideBlendableSettings(class FSceneView & View,float Weight) const
```

[Разбор связанной реализации](symbols-1334.md#sym-1333847)

Комментарий исходника

```
~ Begin Begin Interface IBlendableInterface
```

<a id="sym-1377817"></a>

## UMaterialInterface::GetBaseMaterial

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 655 · prototype

```
UMaterial * UMaterialInterface::GetBaseMaterial()
```

[Разбор связанной реализации](symbols-1338.md#sym-1337455)

Комментарий исходника

```
Walks up parent chain and finds the base Material that this is an instance of. Just calls the virtual GetMaterial()
```

<a id="sym-1377818"></a>

## UMaterialInterface::OnAssignedAsOverride

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 658 · prototype

```
void UMaterialInterface::OnAssignedAsOverride(const UObject * Owner)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337456)

Комментарий исходника

```
Callback triggered when the material has been assigned as an override material
```

<a id="sym-1377819"></a>

## UMaterialInterface::OnRemovedAsOverride

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 660 · prototype

```
void UMaterialInterface::OnRemovedAsOverride(const UObject * Owner)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337457)

Комментарий исходника

```
Callback triggered when the material has been removed as an override material
```

<a id="sym-1377820"></a>

## UMaterialInterface::GetMaterial

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 666 · prototype

```
class:UMaterial * UMaterialInterface::GetMaterial()
```

Явное объявление · строки 666–666

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1377821"></a>

## UMaterialInterface::GetMaterial

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 671 · prototype

```
const class UMaterial * UMaterialInterface::GetMaterial() const
```

Явное объявление · строки 671–671

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1377822"></a>

## UMaterialInterface::GetMaterial_Concurrent

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 676 · prototype

```
const class UMaterial * UMaterialInterface::GetMaterial_Concurrent(TMicRecursionGuard RecursionGuard=TMicRecursionGuard ()) const
```

Явное объявление · строки 676–676

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1377823"></a>

## UMaterialInterface::GetMaterialInheritanceChain

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 678 · prototype

```
void UMaterialInterface::GetMaterialInheritanceChain(FMaterialInheritanceChain & OutChain) const
```

Явное объявление · строки 678–678

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1377824"></a>

## UMaterialInterface::GetCachedExpressionData

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 680 · prototype

```
const FMaterialCachedExpressionData & UMaterialInterface::GetCachedExpressionData(TMicRecursionGuard RecursionGuard=TMicRecursionGuard ()) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337355)

<a id="sym-1377825"></a>

## UMaterialInterface::GetDefaultTextureIdx

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 684 · prototype

```
int32 UMaterialInterface::GetDefaultTextureIdx(UObject * InTexture) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337356)

Комментарий исходника

```
@return The Index at which the given texture is present in the editor only Default Textures array.
```

<a id="sym-1377826"></a>

## UMaterialInterface::ContainsDefaultTexture

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 687 · prototype

```
bool UMaterialInterface::ContainsDefaultTexture(UObject * InTexture) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337357)

Комментарий исходника

```
@return Whether the given texture is present in the editor only Default Textures.
```

<a id="sym-1377827"></a>

## UMaterialInterface::GetDefaultTextures

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 690 · prototype

```
const TArray<TObjectPtr<UObject>> & UMaterialInterface::GetDefaultTextures() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337358)

Комментарий исходника

```
@return The array of default textures.
```

<a id="sym-1377828"></a>

## UMaterialInterface::IsUsingNewHLSLGenerator

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 693 · prototype

```
bool UMaterialInterface::IsUsingNewHLSLGenerator() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337359)

<a id="sym-1377829"></a>

## UMaterialInterface::IsUsingNewTranslatorPrototype

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 696 · prototype

```
bool UMaterialInterface::IsUsingNewTranslatorPrototype() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337360)

<a id="sym-1377830"></a>

## UMaterialInterface::GetSubstrateCompilationConfig

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 698 · prototype

```
const FSubstrateCompilationConfig & UMaterialInterface::GetSubstrateCompilationConfig() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337361)

<a id="sym-1377831"></a>

## UMaterialInterface::SetSubstrateCompilationConfig

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 699 · prototype

```
void UMaterialInterface::SetSubstrateCompilationConfig(FSubstrateCompilationConfig & SubstrateCompilationConfig)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337362)

<a id="sym-1377832"></a>

## UMaterialInterface::IsDependent

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 706 · function

```
bool UMaterialInterface::IsDependent(UMaterialInterface * TestDependency)
```

Результат определяет оператор == для левого операнда TestDependency и правого операнда this.

AST · строки 706–706

```
706 Возвращает TestDependency == this
```

<a id="sym-1377833"></a>

## UMaterialInterface::IsDependent_Concurrent

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 711 · function

```
bool UMaterialInterface::IsDependent_Concurrent(UMaterialInterface * TestDependency,TMicRecursionGuard RecursionGuard=TMicRecursionGuard ())
```

Результат определяет оператор == для левого операнда TestDependency и правого операнда this.

AST · строки 711–711

```
711 Возвращает TestDependency == this
```

<a id="sym-1377834"></a>

## UMaterialInterface::GetDependencies

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 717 · prototype

```
void UMaterialInterface::GetDependencies(TSet<UMaterialInterface * > & Dependencies)
```

Явное объявление · строки 717–717

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1377835"></a>

## UMaterialInterface::GetRenderProxy

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 725 · prototype

```
class:FMaterialRenderProxy * UMaterialInterface::GetRenderProxy() const
```

Явное объявление · строки 725–725

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1377836"></a>

## UMaterialInterface::GetPhysicalMaterial

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 732 · prototype

```
UPhysicalMaterial * UMaterialInterface::GetPhysicalMaterial() const
```

Явное объявление · строки 732–732

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1377837"></a>

## UMaterialInterface::GetPhysicalMaterialMask

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 739 · prototype

```
UPhysicalMaterialMask * UMaterialInterface::GetPhysicalMaterialMask() const
```

Явное объявление · строки 739–739

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1377838"></a>

## UMaterialInterface::GetPhysicalMaterialFromMap

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 746 · prototype

```
UPhysicalMaterial * UMaterialInterface::GetPhysicalMaterialFromMap(int32 Index) const
```

Явное объявление · строки 746–746

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1377839"></a>

## UMaterialInterface::GetQualityLevelUsage

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 754 · prototype

```
void UMaterialInterface::GetQualityLevelUsage(TArray<bool,TInlineAllocator<EMaterialQualityLevel::Num>> & QualityLevelsUsed,EShaderPlatform ShaderPlatform,bool bCooking=false)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337363)

Комментарий исходника

```
Determines whether each quality level has different nodes by inspecting the material's expressions.
Or is required by the material quality setting overrides.
@param	QualityLevelsUsed	output array of used quality levels.
@param	ShaderPlatform	The shader platform to use for the quality settings.
@param	bCooking		During cooking, certain quality levels may be discarded
```

<a id="sym-1377840"></a>

## UMaterialInterface::GetQualityLevelUsageForCooking

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 756 · function

```
void UMaterialInterface::GetQualityLevelUsageForCooking(TArray<bool,TInlineAllocator<EMaterialQualityLevel::Num>> & QualityLevelsUsed,EShaderPlatform ShaderPlatform)
```

Передаёт управление GetQualityLevelUsage с аргументами QualityLevelsUsed, ShaderPlatform, true. Сам вызов записан как отдельная инструкция.

AST · строки 756–759

```
758 Вызывает GetQualityLevelUsage(QualityLevelsUsed, ShaderPlatform, true)
```

<a id="sym-1377841"></a>

## UMaterialInterface::GetUsedTextures

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 762 · function

```
void UMaterialInterface::GetUsedTextures(TArray<UTexture * > & OutTextures,EMaterialQualityLevel::Type QualityLevel,bool bAllQualityLevels,ERHIFeatureLevel::Type FeatureLevel,bool bAllFeatureLevels) const
```

AST · строки 762–762

```
762 Пустое тело функции.
```

<a id="sym-1377842"></a>

## UMaterialInterface::GetUsedTextures

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 769 · prototype

```
void UMaterialInterface::GetUsedTextures(TArray<UTexture * > & OutTextures,TOptional<EMaterialQualityLevel::Type> InSpecificQualityLevel=TOptional<EMaterialQualityLevel::Type> (),TOptional<EShaderPlatform> InSpecificShaderPlatform=TOptional<EShaderPlatform> ()) const
```

Явное объявление · строки 769–769

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1377843"></a>

## UMaterialInterface::GetUsedTexturesAndIndices

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 777 · prototype

```
void UMaterialInterface::GetUsedTexturesAndIndices(TArray<UTexture * > & OutTextures,TArray<TArray<int32>> & OutIndices,EMaterialQualityLevel::Type QualityLevel,ERHIFeatureLevel::Type FeatureLevel) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337367)

Комментарий исходника

```
Return the textures used to render this material and the material indices bound to each. 
Because material indices can change for each shader, this is limited to a single platform and quality level.
An empty array in OutIndices means the index is undefined.
```

<a id="sym-1377844"></a>

## UMaterialInterface::GetUsedTexturesAndIndices

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 778 · prototype

```
void UMaterialInterface::GetUsedTexturesAndIndices(TArray<UTexture * > & OutTextures,TArray<TArray<int32>> & OutIndices,EMaterialQualityLevel::Type QualityLevel,EShaderPlatform InShaderPlatform) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337368)

<a id="sym-1377845"></a>

## UMaterialInterface::GetTextureExpressionValues

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 781 · prototype

```
void UMaterialInterface::GetTextureExpressionValues(const FMaterialResource * MaterialResource,TArray<UTexture * > & OutTextures,TArray<TArray<int32>> * OutIndices=nullptr,bool bIncludeTextureCollections=false,bool bAllowOverrides=false) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337369)

Комментарий исходника

```
Returns the textures which are used by the Uniform Expressions of the given Material Resource.
```

<a id="sym-1377846"></a>

## UMaterialInterface::OverrideTexture

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 789 · prototype

```
void UMaterialInterface::OverrideTexture(const UTexture * InTextureToOverride,UTexture * OverrideTexture,ERHIFeatureLevel::Type InFeatureLevel)
```

Явное объявление · строки 789–789

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1377847"></a>

## UMaterialInterface::OverrideNumericParameterDefault

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 797 · function

```
void UMaterialInterface::OverrideNumericParameterDefault(EMaterialParameterType Type,const FHashedMaterialParameterInfo & ParameterInfo,const UE::Shader::FValue & Value,bool bOverride,ERHIFeatureLevel::Type FeatureLevel)
```

AST · строки 797–797

```
797 Пустое тело функции.
```

<a id="sym-1377848"></a>

## UMaterialInterface::SetNumericParameterDefault

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 798 · prototype

```
void UMaterialInterface::SetNumericParameterDefault(EMaterialParameterType Type,const FHashedMaterialParameterInfo & ParameterInfo,const UE::Shader::FValue & Value,EShaderPlatform InShaderPlatform)
```

Явное объявление · строки 798–798

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1377849"></a>

## UMaterialInterface::ClearNumericParameterDefault

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 799 · prototype

```
void UMaterialInterface::ClearNumericParameterDefault(EMaterialParameterType Type,const FHashedMaterialParameterInfo & ParameterInfo,EShaderPlatform InShaderPlatform)
```

Явное объявление · строки 799–799

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1377850"></a>

## UMaterialInterface::GetUsageName

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 802 · prototype

```
FString UMaterialInterface::GetUsageName(EMaterialUsage Usage)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337545)

Комментарий исходника

```
@return the name of the given usage flag.
```

<a id="sym-1377851"></a>

## UMaterialInterface::GetUsageFlags

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 805 · prototype

```
uint32 UMaterialInterface::GetUsageFlags() const
```

Явное объявление · строки 805–805

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1377852"></a>

## UMaterialInterface::GetUsageByFlag

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 808 · prototype

```
bool UMaterialInterface::GetUsageByFlag(EMaterialUsage Usage) const
```

Явное объявление · строки 808–808

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1377853"></a>

## UMaterialInterface::SetMaterialUsage

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 814 · prototype

```
bool UMaterialInterface::SetMaterialUsage(EMaterialUsage Usage)
```

Явное объявление · строки 814–814

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1377854"></a>

## UMaterialInterface::CheckMaterialUsage

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 821 · prototype

```
bool UMaterialInterface::CheckMaterialUsage(EMaterialUsage Usage)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337546)

Комментарий исходника

```
Checks if the material can be used with the given usage flag.  
In the editor, if the flag isn't set, it will be set and the material will be recompiled with it.
@return true if the material can be used for rendering with the given flag.
```

<a id="sym-1377855"></a>

## UMaterialInterface::CheckMaterialUsage_Concurrent

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 827 · prototype

```
bool UMaterialInterface::CheckMaterialUsage_Concurrent(EMaterialUsage Usage) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337547)

Комментарий исходника

```
Same as CheckMaterialUsage() but is valid to call from any thread. In the editor, this might spin and stall for a shader compile. 
@return true if the material can be used for rendering with the given flag.
```

<a id="sym-1377856"></a>

## UMaterialInterface::NeedsSetMaterialUsage_Concurrent

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 833 · prototype

```
bool UMaterialInterface::NeedsSetMaterialUsage_Concurrent(bool & bOutHasUsage,EMaterialUsage Usage) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337550)

Комментарий исходника

```
Tests to see if this material needs a usage flag update.
@return true if we need to call SetMaterialUsage.
```

<a id="sym-1377857"></a>

## UMaterialInterface::GetMaterialResource

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 840 · function

```
FMaterialResource * UMaterialInterface::GetMaterialResource(ERHIFeatureLevel::Type InFeatureLevel,EMaterialQualityLevel::Type QualityLevel=EMaterialQualityLevel::Num)
```

AST · строки 840–840

```
840 Возвращает NULL
```

<a id="sym-1377858"></a>

## UMaterialInterface::GetMaterialResource

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 841 · function

```
FMaterialResource * UMaterialInterface::GetMaterialResource(EShaderPlatform InShaderPlatform,EMaterialQualityLevel::Type QualityLevel=EMaterialQualityLevel::Num)
```

AST · строки 841–841

```
841 Возвращает NULL
```

<a id="sym-1377859"></a>

## UMaterialInterface::GetMaterialResource

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 848 · function

```
const FMaterialResource * UMaterialInterface::GetMaterialResource(ERHIFeatureLevel::Type InFeatureLevel,EMaterialQualityLevel::Type QualityLevel=EMaterialQualityLevel::Num) const
```

AST · строки 848–848

```
848 Возвращает NULL
```

<a id="sym-1377860"></a>

## UMaterialInterface::GetMaterialResource

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 849 · function

```
const FMaterialResource * UMaterialInterface::GetMaterialResource(EShaderPlatform InShaderPlatform,EMaterialQualityLevel::Type QualityLevel=EMaterialQualityLevel::Num) const
```

AST · строки 849–849

```
849 Возвращает NULL
```

<a id="sym-1377861"></a>

## UMaterialInterface::GetMaterialResources

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 855 · prototype

```
TArray<const FMaterialResource *,TInlineAllocator<4>> UMaterialInterface::GetMaterialResources(const UMaterialInterface * InMaterial,const FInt32Range InQualityLevelRange,const FInt32Range InShaderPlatformRange)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337370)

Комментарий исходника

```
Get the Material Resources created by the given Material, restricted to the given Quality Range and Shader Platform Range
@return - The appropriate FMaterialResources, if any exist
```

<a id="sym-1377862"></a>

## UMaterialInterface::GetMaterialLayers

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 861 · prototype

```
bool UMaterialInterface::GetMaterialLayers(FMaterialLayersFunctions & OutLayers,TMicRecursionGuard RecursionGuard=TMicRecursionGuard ()) const
```

Явное объявление · строки 861–861

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1377863"></a>

## UMaterialInterface::GetNaniteOverride

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 867 · prototype

```
UMaterialInterface * UMaterialInterface::GetNaniteOverride(TMicRecursionGuard RecursionGuard=TMicRecursionGuard ()) const
```

Явное объявление · строки 867–867

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1377864"></a>

## UMaterialInterface::GetNaniteOverideMaterial

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 871 · function

```
UMaterialInterface * UMaterialInterface::GetNaniteOverideMaterial() const
```

Возвращает результат GetNaniteOverride без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 871–871

```
871 Возвращает GetNaniteOverride()
```

<a id="sym-1377865"></a>

## UMaterialInterface::PrecachePSOs

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 876 · function

```
FGraphEventArray UMaterialInterface::PrecachePSOs(const FVertexFactoryType * VertexFactoryType,const struct FPSOPrecacheParams & PreCacheParams)
```

AST · строки 876–879

```
878 Возвращает PrecachePSOs(MakeArrayView(&VertexFactoryType, 1), PreCacheParams)
```

<a id="sym-1377866"></a>

## UMaterialInterface::PrecachePSOs

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 880 · function

```
FGraphEventArray UMaterialInterface::PrecachePSOs(const TConstArrayView<const FVertexFactoryType * > & VertexFactoryTypes,const struct FPSOPrecacheParams & PreCacheParams)
```

AST · строки 880–884

```
882 Объявляет — TArray<FMaterialPSOPrecacheRequestID> MaterialPSOPrecacheRequestIDs;
883 Возвращает PrecachePSOs(VertexFactoryTypes, PreCacheParams, MaterialPSOPrecacheRequestIDs)
```

<a id="sym-1377867"></a>

## UMaterialInterface::PrecachePSOs

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 886 · function

```
FGraphEventArray UMaterialInterface::PrecachePSOs(const TConstArrayView<const FVertexFactoryType * > & VertexFactoryTypes,const struct FPSOPrecacheParams & PreCacheParams,TArray<FMaterialPSOPrecacheRequestID> & OutMaterialPSORequestIDs)
```

Возвращает результат PrecachePSOs с аргументами VertexFactoryTypes, PreCacheParams, EPSOPrecachePriority::Medium, OutMaterialPSORequestIDs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 886–889

```
888 Возвращает PrecachePSOs(VertexFactoryTypes, PreCacheParams, EPSOPrecachePriority::Medium, OutMaterialPSORequestIDs)
```

<a id="sym-1377868"></a>

## UMaterialInterface::PrecachePSOs

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 891 · function

```
FGraphEventArray UMaterialInterface::PrecachePSOs(const TConstArrayView<const FVertexFactoryType * > & VertexFactoryTypes,const struct FPSOPrecacheParams & PreCacheParams,EPSOPrecachePriority PSOPrecachePriority,TArray<FMaterialPSOPrecacheRequestID> & OutMaterialPSORequestIDs)
```

AST · строки 891–900

```
893 Объявляет — FPSOPrecacheVertexFactoryDataList VertexFactoryDataList;
894 Вызывает VertexFactoryDataList.SetNum(VertexFactoryTypes.Num())
895 Цикл — for (int i = 0; i < VertexFactoryTypes.Num(); ++i)
897   Записывает в VertexFactoryDataList[i].VertexFactoryType значение VertexFactoryTypes[i]
899 Возвращает PrecachePSOs(VertexFactoryDataList, PreCacheParams, PSOPrecachePriority, OutMaterialPSORequestIDs)
```

<a id="sym-1377869"></a>

## UMaterialInterface::PrecachePSOs

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 901 · function

```
FGraphEventArray UMaterialInterface::PrecachePSOs(const FPSOPrecacheVertexFactoryDataList & VertexFactoryDataList,const struct FPSOPrecacheParams & PreCacheParams,EPSOPrecachePriority Priority,TArray<FMaterialPSOPrecacheRequestID> & OutMaterialPSORequestIDs)
```

Возвращает результат FGraphEventArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 901–901

```
901 Возвращает FGraphEventArray()
```

<a id="sym-1377870"></a>

## UMaterialInterface::GetStaticParameterValues

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 907 · prototype

```
void UMaterialInterface::GetStaticParameterValues(FStaticParameterSet & OutStaticParameters)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337040)

Комментарий исходника

```
Builds a composited set of static parameters, including inherited and overridden values
```

<a id="sym-1377871"></a>

## UMaterialInterface::GetStaticSwitchParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 916 · prototype

```
bool UMaterialInterface::GetStaticSwitchParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,bool & OutValue,FGuid & OutExpressionGuid,bool bOveriddenOnly=false) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337371)

Комментарий исходника

```
Get the value of the given static switch parameter

@param	ParameterName	The name of the static switch parameter
@param	OutValue		Will contain the value of the parameter if successful
@return					True if successful
```

<a id="sym-1377872"></a>

## UMaterialInterface::GetStaticComponentMaskParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 925 · prototype

```
bool UMaterialInterface::GetStaticComponentMaskParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,bool & R,bool & G,bool & B,bool & A,FGuid & OutExpressionGuid,bool bOveriddenOnly=false) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337372)

Комментарий исходника

```
Get the value of the given static component mask parameter

@param	ParameterName	The name of the parameter
@param	R, G, B, A		Will contain the values of the parameter if successful
@return					True if successful
```

<a id="sym-1377873"></a>

## UMaterialInterface::GetParameterSortPriority

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 936 · prototype

```
bool UMaterialInterface::GetParameterSortPriority(const FHashedMaterialParameterInfo & ParameterInfo,int32 & OutSortPriority) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337454)

Комментарий исходника

```
Get the sort priority index of the given parameter

@param	ParameterName	The name of the parameter
@param	OutSortPriority	Will contain the sort priority of the parameter if successful
@return					True if successful
```

<a id="sym-1377874"></a>

## UMaterialInterface::GetGroupSortPriority

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 945 · prototype

```
bool UMaterialInterface::GetGroupSortPriority(const FString & InGroupName,int32 & OutSortPriority) const
```

Явное объявление · строки 945–945

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1377875"></a>

## UMaterialInterface::GetAllParameterInfoOfType

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 949 · prototype

```
void UMaterialInterface::GetAllParameterInfoOfType(EMaterialParameterType Type,TArray<FMaterialParameterInfo> & OutParameterInfo,TArray<FGuid> & OutParameterIds) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337435)

<a id="sym-1377876"></a>

## UMaterialInterface::GetAllParametersOfType

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 950 · prototype

```
void UMaterialInterface::GetAllParametersOfType(EMaterialParameterType Type,TMap<FMaterialParameterInfo,FMaterialParameterMetadata> & OutParameters) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337434)

<a id="sym-1377877"></a>

## UMaterialInterface::GetAllScalarParameterInfo

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 951 · prototype

```
void UMaterialInterface::GetAllScalarParameterInfo(TArray<FMaterialParameterInfo> & OutParameterInfo,TArray<FGuid> & OutParameterIds) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337436)

<a id="sym-1377878"></a>

## UMaterialInterface::GetAllVectorParameterInfo

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 952 · prototype

```
void UMaterialInterface::GetAllVectorParameterInfo(TArray<FMaterialParameterInfo> & OutParameterInfo,TArray<FGuid> & OutParameterIds) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337437)

<a id="sym-1377879"></a>

## UMaterialInterface::GetAllDoubleVectorParameterInfo

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 953 · prototype

```
void UMaterialInterface::GetAllDoubleVectorParameterInfo(TArray<FMaterialParameterInfo> & OutParameterInfo,TArray<FGuid> & OutParameterIds) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337438)

<a id="sym-1377880"></a>

## UMaterialInterface::GetAllTextureParameterInfo

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 954 · prototype

```
void UMaterialInterface::GetAllTextureParameterInfo(TArray<FMaterialParameterInfo> & OutParameterInfo,TArray<FGuid> & OutParameterIds) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337439)

<a id="sym-1377881"></a>

## UMaterialInterface::GetAllTextureCollectionParameterInfo

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 955 · prototype

```
void UMaterialInterface::GetAllTextureCollectionParameterInfo(TArray<FMaterialParameterInfo> & OutParameterInfo,TArray<FGuid> & OutParameterIds) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337440)

<a id="sym-1377882"></a>

## UMaterialInterface::GetAllParameterCollectionParameterInfo

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 956 · prototype

```
void UMaterialInterface::GetAllParameterCollectionParameterInfo(TArray<FMaterialParameterInfo> & OutParameterInfo,TArray<FGuid> & OutParameterIds) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337441)

<a id="sym-1377883"></a>

## UMaterialInterface::GetAllRuntimeVirtualTextureParameterInfo

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 957 · prototype

```
void UMaterialInterface::GetAllRuntimeVirtualTextureParameterInfo(TArray<FMaterialParameterInfo> & OutParameterInfo,TArray<FGuid> & OutParameterIds) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337442)

<a id="sym-1377884"></a>

## UMaterialInterface::GetAllSparseVolumeTextureParameterInfo

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 958 · prototype

```
void UMaterialInterface::GetAllSparseVolumeTextureParameterInfo(TArray<FMaterialParameterInfo> & OutParameterInfo,TArray<FGuid> & OutParameterIds) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337443)

<a id="sym-1377885"></a>

## UMaterialInterface::GetAllFontParameterInfo

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 959 · prototype

```
void UMaterialInterface::GetAllFontParameterInfo(TArray<FMaterialParameterInfo> & OutParameterInfo,TArray<FGuid> & OutParameterIds) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337444)

<a id="sym-1377886"></a>

## UMaterialInterface::GetAllStaticSwitchParameterInfo

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 962 · prototype

```
void UMaterialInterface::GetAllStaticSwitchParameterInfo(TArray<FMaterialParameterInfo> & OutParameterInfo,TArray<FGuid> & OutParameterIds) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337445)

<a id="sym-1377887"></a>

## UMaterialInterface::GetAllStaticComponentMaskParameterInfo

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 963 · prototype

```
void UMaterialInterface::GetAllStaticComponentMaskParameterInfo(TArray<FMaterialParameterInfo> & OutParameterInfo,TArray<FGuid> & OutParameterIds) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337446)

<a id="sym-1377888"></a>

## UMaterialInterface::IterateDependentFunctions

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 965 · prototype

```
bool UMaterialInterface::IterateDependentFunctions(TFunctionRef<bool (UMaterialFunctionInterface *)> Predicate) const
```

Явное объявление · строки 965–965

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1377889"></a>

## UMaterialInterface::GetDependentFunctions

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 967 · prototype

```
void UMaterialInterface::GetDependentFunctions(TArray<class UMaterialFunctionInterface * > & DependentFunctions) const
```

Явное объявление · строки 967–967

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1377890"></a>

## UMaterialInterface::GetParameterDefaultValue

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 971 · prototype

```
bool UMaterialInterface::GetParameterDefaultValue(EMaterialParameterType Type,const FMemoryImageMaterialParameterInfo & ParameterInfo,FMaterialParameterMetadata & OutValue) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337422)

<a id="sym-1377891"></a>

## UMaterialInterface::GetScalarParameterDefaultValue

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 972 · prototype

```
bool UMaterialInterface::GetScalarParameterDefaultValue(const FHashedMaterialParameterInfo & ParameterInfo,float & OutValue) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337423)

<a id="sym-1377892"></a>

## UMaterialInterface::GetVectorParameterDefaultValue

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 973 · prototype

```
bool UMaterialInterface::GetVectorParameterDefaultValue(const FHashedMaterialParameterInfo & ParameterInfo,FLinearColor & OutValue) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337424)

<a id="sym-1377893"></a>

## UMaterialInterface::GetDoubleVectorParameterDefaultValue

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 974 · prototype

```
bool UMaterialInterface::GetDoubleVectorParameterDefaultValue(const FHashedMaterialParameterInfo & ParameterInfo,FVector4d & OutValue) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1377894"></a>

## UMaterialInterface::GetTextureParameterDefaultValue

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 975 · prototype

```
bool UMaterialInterface::GetTextureParameterDefaultValue(const FHashedMaterialParameterInfo & ParameterInfo,class UTexture * & OutValue) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337426)

<a id="sym-1377895"></a>

## UMaterialInterface::GetTextureCollectionParameterDefaultValue

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 976 · prototype

```
bool UMaterialInterface::GetTextureCollectionParameterDefaultValue(const FHashedMaterialParameterInfo & ParameterInfo,class UTextureCollection * & OutValue) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337427)

<a id="sym-1377896"></a>

## UMaterialInterface::GetParameterCollectionParameterDefaultValue

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 977 · prototype

```
bool UMaterialInterface::GetParameterCollectionParameterDefaultValue(const FHashedMaterialParameterInfo & ParameterInfo,class UMaterialParameterCollection * & OutValue) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337428)

<a id="sym-1377897"></a>

## UMaterialInterface::GetRuntimeVirtualTextureParameterDefaultValue

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 978 · prototype

```
bool UMaterialInterface::GetRuntimeVirtualTextureParameterDefaultValue(const FHashedMaterialParameterInfo & ParameterInfo,class URuntimeVirtualTexture * & OutValue) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337429)

<a id="sym-1377898"></a>

## UMaterialInterface::GetSparseVolumeTextureParameterDefaultValue

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 979 · prototype

```
bool UMaterialInterface::GetSparseVolumeTextureParameterDefaultValue(const FHashedMaterialParameterInfo & ParameterInfo,class USparseVolumeTexture * & OutValue) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337430)

<a id="sym-1377899"></a>

## UMaterialInterface::GetFontParameterDefaultValue

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 980 · prototype

```
bool UMaterialInterface::GetFontParameterDefaultValue(const FHashedMaterialParameterInfo & ParameterInfo,class UFont * & OutFontValue,int32 & OutFontPage) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337431)

<a id="sym-1377900"></a>

## UMaterialInterface::GetStaticSwitchParameterDefaultValue

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 983 · prototype

```
bool UMaterialInterface::GetStaticSwitchParameterDefaultValue(const FHashedMaterialParameterInfo & ParameterInfo,bool & OutValue,FGuid & OutExpressionGuid) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337432)

<a id="sym-1377901"></a>

## UMaterialInterface::GetStaticComponentMaskParameterDefaultValue

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 984 · prototype

```
bool UMaterialInterface::GetStaticComponentMaskParameterDefaultValue(const FHashedMaterialParameterInfo & ParameterInfo,bool & OutR,bool & OutG,bool & OutB,bool & OutA,FGuid & OutExpressionGuid) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337433)

<a id="sym-1377902"></a>

## UMaterialInterface::GetReferencedTexturesAndOverrides

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 987 · prototype

```
void UMaterialInterface::GetReferencedTexturesAndOverrides(TSet<const UTexture * > & InOutTextures) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337366)

Комментарий исходника

```
Add to the set any texture referenced by expressions, including nested functions, as well as any overrides from parameters.
```

<a id="sym-1377903"></a>

## UMaterialInterface::GetReferencedTextures

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 990 · prototype

```
TArrayView<const TObjectPtr<UObject>> UMaterialInterface::GetReferencedTextures() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337364)

<a id="sym-1377904"></a>

## UMaterialInterface::GetDefaultTextureAtIdx

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 993 · prototype

```
TObjectPtr<UObject> UMaterialInterface::GetDefaultTextureAtIdx(const int32 InIdx,TMicRecursionGuard RecursionGuard=TMicRecursionGuard ())
```

Явное объявление · строки 993–993

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1377905"></a>

## UMaterialInterface::GetReferencedTextureCollections

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 995 · prototype

```
TConstArrayView<TObjectPtr<UTextureCollection>> UMaterialInterface::GetReferencedTextureCollections() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337365)

<a id="sym-1377906"></a>

## UMaterialInterface::SaveShaderStableKeysInner

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 997 · prototype

```
void UMaterialInterface::SaveShaderStableKeysInner(const class ITargetPlatform * TP,const struct FStableShaderKeyAndValue & SaveKeyVal)
```

Явное объявление · строки 997–997

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1377907"></a>

## UMaterialInterface::GetParameterInfo

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1001 · prototype

```
FMaterialParameterInfo UMaterialInterface::GetParameterInfo(EMaterialParameterAssociation Association,FName ParameterName,UMaterialFunctionInterface * LayerFunction) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337379)

<a id="sym-1377908"></a>

## UMaterialInterface::GetRelevance

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1005 · prototype

```
FMaterialRelevance UMaterialInterface::GetRelevance(ERHIFeatureLevel::Type InFeatureLevel) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337380)

Комментарий исходника

```
@return The material's relevance.
```

<a id="sym-1377909"></a>

## UMaterialInterface::GetRelevance

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1006 · prototype

```
FMaterialRelevance UMaterialInterface::GetRelevance(EShaderPlatform ShaderPlatform) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337381)

<a id="sym-1377910"></a>

## UMaterialInterface::GetRelevance_Concurrent

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1010 · prototype

```
FMaterialRelevance UMaterialInterface::GetRelevance_Concurrent(ERHIFeatureLevel::Type InFeatureLevel) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337382)

Комментарий исходника

```
@return The material's relevance, from concurrent render thread updates.
```

<a id="sym-1377911"></a>

## UMaterialInterface::GetRelevance_Concurrent

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1011 · prototype

```
FMaterialRelevance UMaterialInterface::GetRelevance_Concurrent(EShaderPlatform ShaderPlatform) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337383)

<a id="sym-1377912"></a>

## UMaterialInterface::WarmRelevanceCache

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1019 · prototype

```
void UMaterialInterface::WarmRelevanceCache(EShaderPlatform InShaderPlatform)
```

[Разбор связанной реализации](symbols-1338.md#sym-1337384)

Комментарий исходника

```
Pre-warm the cached relevance on GT. No-op if already cached.
Generic workers (e.g., FastGeo async mode) use the cached value via GetRelevance_Concurrent
to avoid reading GameThreadShaderMap which is not safe from generic workers.
```

<a id="sym-1377913"></a>

## UMaterialInterface::IsUsingWorldPositionOffset_Concurrent

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1024 · prototype

```
bool UMaterialInterface::IsUsingWorldPositionOffset_Concurrent(ERHIFeatureLevel::Type InFeatureLevel) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337373)

Комментарий исходника

```
@return The material's relevance bUsesWorldPositionOffset, from concurrent render thread updates.
```

<a id="sym-1377914"></a>

## UMaterialInterface::IsUsingWorldPositionOffset_Concurrent

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1025 · prototype

```
bool UMaterialInterface::IsUsingWorldPositionOffset_Concurrent(EShaderPlatform InShaderPlatform) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337374)

<a id="sym-1377915"></a>

## UMaterialInterface::IsUsingTemporalResponsiveness_Concurrent

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1027 · prototype

```
bool UMaterialInterface::IsUsingTemporalResponsiveness_Concurrent(EShaderPlatform InShaderPlatform) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337376)

<a id="sym-1377916"></a>

## UMaterialInterface::IsUsingMotionVectorWorldOffset_Concurrent

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1028 · prototype

```
bool UMaterialInterface::IsUsingMotionVectorWorldOffset_Concurrent(EShaderPlatform InShaderPlatform) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337375)

<a id="sym-1377917"></a>

## UMaterialInterface::LogMaterialsAndTextures

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1035 · function

```
void UMaterialInterface::LogMaterialsAndTextures(FOutputDevice & Ar,int32 Indent) const
```

AST · строки 1035–1035

```
1035 Пустое тело функции.
```

<a id="sym-1377918"></a>

## UMaterialInterface::DumpDebugInfo

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1038 · function

```
void UMaterialInterface::DumpDebugInfo(FOutputDevice & OutputDevice) const
```

AST · строки 1038–1038

```
1038 Пустое тело функции.
```

<a id="sym-1377919"></a>

## UMaterialInterface::GetRelevance_Internal

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1043 · prototype

```
FMaterialRelevance UMaterialInterface::GetRelevance_Internal(const UMaterial * Material,ERHIFeatureLevel::Type InFeatureLevel) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337377)

Комментарий исходника

```
might get called from game or render thread
```

<a id="sym-1377920"></a>

## UMaterialInterface::GetRelevance_Internal

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1044 · prototype

```
FMaterialRelevance UMaterialInterface::GetRelevance_Internal(const UMaterial * Material,EShaderPlatform ShaderPlatform) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337378)

<a id="sym-1377921"></a>

## UMaterialInterface::GetWidth

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1048 · prototype

```
int32 UMaterialInterface::GetWidth() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337385)

<a id="sym-1377922"></a>

## UMaterialInterface::GetHeight

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1049 · prototype

```
int32 UMaterialInterface::GetHeight() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337386)

<a id="sym-1377923"></a>

## UMaterialInterface::GetLightingGuid

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1051 · function

```
const FGuid & UMaterialInterface::GetLightingGuid() const
```

Границы Ctags · строки 1051–1059

```
1053 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1054   Возвращает LightingGuid
1055   Ветка препроцессора — #else
1056     Объявляет — static const FGuid NullGuid( 0, 0, 0, 0 );
1057     Возвращает NullGuid
```

<a id="sym-1377924"></a>

## UMaterialInterface::SetLightingGuid

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1061 · function

```
void UMaterialInterface::SetLightingGuid()
```

AST · строки 1061–1066

```
1063 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1064   Записывает в LightingGuid значение FGuid::NewGuid()
```

<a id="sym-1377925"></a>

## UMaterialInterface::GetLightingGuidChain

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1075 · prototype

```
void UMaterialInterface::GetLightingGuidChain(bool bIncludeTextures,TArray<FGuid> & OutGuids) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337403)

Комментарий исходника

```
Returns all the Guids related to this material. For material instances, this includes the parent hierarchy.
 Used for versioning as parent changes don't update the child instance Guids.

@param	bIncludeTextures	Whether to include the referenced texture Guids.
@param	OutGuids			The list of all resource guids affecting the precomputed lighting system and texture streamer.
```

<a id="sym-1377926"></a>

## UMaterialInterface::ComputeAllStateCRC

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1078 · prototype

```
uint32 UMaterialInterface::ComputeAllStateCRC() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337404)

<a id="sym-1377927"></a>

## UMaterialInterface::UpdateLightmassTextureTracking

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1089 · function

```
bool UMaterialInterface::UpdateLightmassTextureTracking()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1089–1092

```
1091 Возвращает false
```

<a id="sym-1377928"></a>

## UMaterialInterface::GetOverrideCastShadowAsMasked

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1095 · function

```
bool UMaterialInterface::GetOverrideCastShadowAsMasked() const
```

AST · строки 1095–1098

```
1097 Возвращает LightmassSettings.bOverrideCastShadowAsMasked
```

<a id="sym-1377929"></a>

## UMaterialInterface::GetOverrideEmissiveBoost

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1101 · function

```
bool UMaterialInterface::GetOverrideEmissiveBoost() const
```

AST · строки 1101–1104

```
1103 Возвращает LightmassSettings.bOverrideEmissiveBoost
```

<a id="sym-1377930"></a>

## UMaterialInterface::GetOverrideDiffuseBoost

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1107 · function

```
bool UMaterialInterface::GetOverrideDiffuseBoost() const
```

AST · строки 1107–1110

```
1109 Возвращает LightmassSettings.bOverrideDiffuseBoost
```

<a id="sym-1377931"></a>

## UMaterialInterface::GetOverrideExportResolutionScale

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1113 · function

```
bool UMaterialInterface::GetOverrideExportResolutionScale() const
```

AST · строки 1113–1116

```
1115 Возвращает LightmassSettings.bOverrideExportResolutionScale
```

<a id="sym-1377932"></a>

## UMaterialInterface::GetCastShadowAsMasked

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1119 · function

```
bool UMaterialInterface::GetCastShadowAsMasked() const
```

AST · строки 1119–1122

```
1121 Возвращает LightmassSettings.bCastShadowAsMasked
```

<a id="sym-1377933"></a>

## UMaterialInterface::GetEmissiveBoost

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1125 · function

```
float UMaterialInterface::GetEmissiveBoost() const
```

AST · строки 1125–1129

```
1127 Возвращает LightmassSettings.EmissiveBoost
```

<a id="sym-1377934"></a>

## UMaterialInterface::GetDiffuseBoost

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1132 · function

```
float UMaterialInterface::GetDiffuseBoost() const
```

AST · строки 1132–1135

```
1134 Возвращает LightmassSettings.DiffuseBoost
```

<a id="sym-1377935"></a>

## UMaterialInterface::GetExportResolutionScale

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1138 · function

```
float UMaterialInterface::GetExportResolutionScale() const
```

Возвращает результат FMath::Clamp с аргументами LightmassSettings.ExportResolutionScale, .1f, 10.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1138–1141

```
1140 Возвращает FMath::Clamp(LightmassSettings.ExportResolutionScale, .1f, 10.0f)
```

<a id="sym-1377936"></a>

## UMaterialInterface::SetOverrideCastShadowAsMasked

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1144 · function

```
void UMaterialInterface::SetOverrideCastShadowAsMasked(bool bInOverrideCastShadowAsMasked)
```

Выполняет присваивание LightmassSettings.bOverrideCastShadowAsMasked из bInOverrideCastShadowAsMasked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1144–1147

```
1146 Записывает в LightmassSettings.bOverrideCastShadowAsMasked значение bInOverrideCastShadowAsMasked
```

<a id="sym-1377937"></a>

## UMaterialInterface::SetOverrideEmissiveBoost

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1150 · function

```
void UMaterialInterface::SetOverrideEmissiveBoost(bool bInOverrideEmissiveBoost)
```

Выполняет присваивание LightmassSettings.bOverrideEmissiveBoost из bInOverrideEmissiveBoost. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1150–1153

```
1152 Записывает в LightmassSettings.bOverrideEmissiveBoost значение bInOverrideEmissiveBoost
```

<a id="sym-1377938"></a>

## UMaterialInterface::SetOverrideDiffuseBoost

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1156 · function

```
void UMaterialInterface::SetOverrideDiffuseBoost(bool bInOverrideDiffuseBoost)
```

Выполняет присваивание LightmassSettings.bOverrideDiffuseBoost из bInOverrideDiffuseBoost. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1156–1159

```
1158 Записывает в LightmassSettings.bOverrideDiffuseBoost значение bInOverrideDiffuseBoost
```

<a id="sym-1377939"></a>

## UMaterialInterface::SetOverrideExportResolutionScale

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1162 · function

```
void UMaterialInterface::SetOverrideExportResolutionScale(bool bInOverrideExportResolutionScale)
```

Выполняет присваивание LightmassSettings.bOverrideExportResolutionScale из bInOverrideExportResolutionScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1162–1165

```
1164 Записывает в LightmassSettings.bOverrideExportResolutionScale значение bInOverrideExportResolutionScale
```

<a id="sym-1377940"></a>

## UMaterialInterface::SetCastShadowAsMasked

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1168 · function

```
void UMaterialInterface::SetCastShadowAsMasked(bool InCastShadowAsMasked)
```

Выполняет присваивание LightmassSettings.bCastShadowAsMasked из InCastShadowAsMasked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1168–1171

```
1170 Записывает в LightmassSettings.bCastShadowAsMasked значение InCastShadowAsMasked
```

<a id="sym-1377941"></a>

## UMaterialInterface::SetEmissiveBoost

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1174 · function

```
void UMaterialInterface::SetEmissiveBoost(float InEmissiveBoost)
```

Выполняет присваивание LightmassSettings.EmissiveBoost из InEmissiveBoost. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1174–1177

```
1176 Записывает в LightmassSettings.EmissiveBoost значение InEmissiveBoost
```

<a id="sym-1377942"></a>

## UMaterialInterface::SetDiffuseBoost

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1180 · function

```
void UMaterialInterface::SetDiffuseBoost(float InDiffuseBoost)
```

Выполняет присваивание LightmassSettings.DiffuseBoost из InDiffuseBoost. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1180–1183

```
1182 Записывает в LightmassSettings.DiffuseBoost значение InDiffuseBoost
```

<a id="sym-1377943"></a>

## UMaterialInterface::SetExportResolutionScale

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1186 · function

```
void UMaterialInterface::SetExportResolutionScale(float InExportResolutionScale)
```

Выполняет присваивание LightmassSettings.ExportResolutionScale из InExportResolutionScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1186–1189

```
1188 Записывает в LightmassSettings.ExportResolutionScale значение InExportResolutionScale
```

<a id="sym-1377944"></a>

## UMaterialInterface::GetTexturesInPropertyChain

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1202 · prototype

```
bool UMaterialInterface::GetTexturesInPropertyChain(EMaterialProperty InProperty,TArray<UTexture * > & OutTextures,TArray<FName> * OutTextureParamNames,struct FStaticParameterSet * InStaticParameterSet,ERHIFeatureLevel::Type InFeatureLevel=ERHIFeatureLevel::Num,EMaterialQualityLevel::Type InQuality=EMaterialQualityLevel::Num)
```

Явное объявление · строки 1202–1202

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1377945"></a>

## UMaterialInterface::GetGroupName

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1206 · prototype

```
bool UMaterialInterface::GetGroupName(const FHashedMaterialParameterInfo & ParameterInfo,FName & GroupName) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337453)

<a id="sym-1377946"></a>

## UMaterialInterface::GetParameterDesc

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1207 · prototype

```
bool UMaterialInterface::GetParameterDesc(const FHashedMaterialParameterInfo & ParameterInfo,FString & OutDesc) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337452)

<a id="sym-1377947"></a>

## UMaterialInterface::GetScalarParameterSliderMinMax

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1208 · prototype

```
bool UMaterialInterface::GetScalarParameterSliderMinMax(const FHashedMaterialParameterInfo & ParameterInfo,float & OutSliderMin,float & OutSliderMax) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337411)

<a id="sym-1377948"></a>

## UMaterialInterface::GetParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1211 · prototype

```
bool UMaterialInterface::GetParameterValue(EMaterialParameterType Type,const FMemoryImageMaterialParameterInfo & ParameterInfo,FMaterialParameterMetadata & OutValue,EMaterialGetParameterValueFlags Flags=EMaterialGetParameterValueFlags::Default) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337413)

<a id="sym-1377949"></a>

## UMaterialInterface::GetScalarParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1213 · prototype

```
bool UMaterialInterface::GetScalarParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,float & OutValue,bool bOveriddenOnly=false) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337412)

<a id="sym-1377950"></a>

## UMaterialInterface::IsScalarParameterUsedAsAtlasPosition

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1215 · prototype

```
bool UMaterialInterface::IsScalarParameterUsedAsAtlasPosition(const FHashedMaterialParameterInfo & ParameterInfo,bool & OutValue,TSoftObjectPtr<class UCurveLinearColor> & Curve,TSoftObjectPtr<class UCurveLinearColorAtlas> & Atlas) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337414)

<a id="sym-1377951"></a>

## UMaterialInterface::GetVectorParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1217 · prototype

```
bool UMaterialInterface::GetVectorParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,FLinearColor & OutValue,bool bOveriddenOnly=false) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337405)

<a id="sym-1377952"></a>

## UMaterialInterface::IsVectorParameterUsedAsChannelMask

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1219 · prototype

```
bool UMaterialInterface::IsVectorParameterUsedAsChannelMask(const FHashedMaterialParameterInfo & ParameterInfo,bool & OutValue) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337407)

<a id="sym-1377953"></a>

## UMaterialInterface::GetVectorParameterChannelNames

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1220 · prototype

```
bool UMaterialInterface::GetVectorParameterChannelNames(const FHashedMaterialParameterInfo & ParameterInfo,FParameterChannelNames & OutValue) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337408)

<a id="sym-1377954"></a>

## UMaterialInterface::GetDoubleVectorParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1222 · prototype

```
bool UMaterialInterface::GetDoubleVectorParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,FVector4d & OutValue,bool bOveriddenOnly=false) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337406)

<a id="sym-1377955"></a>

## UMaterialInterface::IsDoubleVectorParameterUsedAsChannelMask

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1224 · prototype

```
bool UMaterialInterface::IsDoubleVectorParameterUsedAsChannelMask(const FHashedMaterialParameterInfo & ParameterInfo,bool & OutValue) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337409)

<a id="sym-1377956"></a>

## UMaterialInterface::GetDoubleVectorParameterChannelNames

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1225 · prototype

```
bool UMaterialInterface::GetDoubleVectorParameterChannelNames(const FHashedMaterialParameterInfo & ParameterInfo,FParameterChannelNames & OutValue) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337410)

<a id="sym-1377957"></a>

## UMaterialInterface::GetTextureParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1227 · prototype

```
bool UMaterialInterface::GetTextureParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,class UTexture * & OutValue,bool bOveriddenOnly=false) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337415)

<a id="sym-1377958"></a>

## UMaterialInterface::GetTextureCollectionParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1228 · prototype

```
bool UMaterialInterface::GetTextureCollectionParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,class UTextureCollection * & OutValue,bool bOveriddenOnly=false) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337416)

<a id="sym-1377959"></a>

## UMaterialInterface::GetParameterCollectionParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1229 · prototype

```
bool UMaterialInterface::GetParameterCollectionParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,class UMaterialParameterCollection * & OutValue,bool bOveriddenOnly=false) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337417)

<a id="sym-1377960"></a>

## UMaterialInterface::GetRuntimeVirtualTextureParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1230 · prototype

```
bool UMaterialInterface::GetRuntimeVirtualTextureParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,class URuntimeVirtualTexture * & OutValue,bool bOveriddenOnly=false) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337418)

<a id="sym-1377961"></a>

## UMaterialInterface::GetSparseVolumeTextureParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1231 · prototype

```
bool UMaterialInterface::GetSparseVolumeTextureParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,class USparseVolumeTexture * & OutValue,bool bOveriddenOnly=false) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337419)

<a id="sym-1377962"></a>

## UMaterialInterface::GetTextureParameterChannelNames

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1233 · prototype

```
bool UMaterialInterface::GetTextureParameterChannelNames(const FHashedMaterialParameterInfo & ParameterInfo,FParameterChannelNames & OutValue) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337420)

<a id="sym-1377963"></a>

## UMaterialInterface::GetFontParameterValue

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1235 · prototype

```
bool UMaterialInterface::GetFontParameterValue(const FHashedMaterialParameterInfo & ParameterInfo,class UFont * & OutFontValue,int32 & OutFontPage,bool bOveriddenOnly=false) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337421)

<a id="sym-1377964"></a>

## UMaterialInterface::GetRefractionSettings

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1237 · prototype

```
bool UMaterialInterface::GetRefractionSettings(float & OutBiasValue) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337447)

<a id="sym-1377965"></a>

## UMaterialInterface::GetUserSceneTextureOverride

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1238 · prototype

```
bool UMaterialInterface::GetUserSceneTextureOverride(FName & InOutValue) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337448)

<a id="sym-1377966"></a>

## UMaterialInterface::GetUserSceneTextureOutput

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1239 · prototype

```
FName UMaterialInterface::GetUserSceneTextureOutput(const UMaterial * Base) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337449)

<a id="sym-1377967"></a>

## UMaterialInterface::GetBlendableLocation

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1240 · prototype

```
EBlendableLocation UMaterialInterface::GetBlendableLocation(const UMaterial * Base) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337450)

<a id="sym-1377968"></a>

## UMaterialInterface::GetBlendablePriority

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1241 · prototype

```
int32 UMaterialInterface::GetBlendablePriority(const UMaterial * Base) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337451)

<a id="sym-1377969"></a>

## UMaterialInterface::GetOpacityMaskClipValue

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1246 · prototype

```
float UMaterialInterface::GetOpacityMaskClipValue() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337459)

Комментарий исходника

```
Access to overridable properties of the base material.
```

<a id="sym-1377970"></a>

## UMaterialInterface::GetCastDynamicShadowAsMasked

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1247 · prototype

```
bool UMaterialInterface::GetCastDynamicShadowAsMasked() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337479)

<a id="sym-1377971"></a>

## UMaterialInterface::GetBlendMode

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1249 · prototype

```
EBlendMode UMaterialInterface::GetBlendMode() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337460)

<a id="sym-1377972"></a>

## UMaterialInterface::GetShadingModels

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1250 · prototype

```
FMaterialShadingModelField UMaterialInterface::GetShadingModels() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337485)

<a id="sym-1377973"></a>

## UMaterialInterface::IsShadingModelFromMaterialExpression

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1251 · prototype

```
bool UMaterialInterface::IsShadingModelFromMaterialExpression() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337486)

<a id="sym-1377974"></a>

## UMaterialInterface::IsTwoSided

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1252 · prototype

```
bool UMaterialInterface::IsTwoSided() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337461)

<a id="sym-1377975"></a>

## UMaterialInterface::IsThinSurface

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1253 · prototype

```
bool UMaterialInterface::IsThinSurface() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337462)

<a id="sym-1377976"></a>

## UMaterialInterface::IsDitheredLODTransition

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1254 · prototype

```
bool UMaterialInterface::IsDitheredLODTransition() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337463)

<a id="sym-1377977"></a>

## UMaterialInterface::IsTranslucencyWritingCustomDepth

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1255 · prototype

```
bool UMaterialInterface::IsTranslucencyWritingCustomDepth() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337464)

<a id="sym-1377978"></a>

## UMaterialInterface::IsTranslucencyWritingVelocity

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1256 · prototype

```
bool UMaterialInterface::IsTranslucencyWritingVelocity() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337465)

<a id="sym-1377979"></a>

## UMaterialInterface::IsTranslucencyVelocityFromDepth

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1257 · prototype

```
bool UMaterialInterface::IsTranslucencyVelocityFromDepth() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337466)

<a id="sym-1377980"></a>

## UMaterialInterface::IsTranslucencyWritingFrontLayerTransparency

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1258 · prototype

```
bool UMaterialInterface::IsTranslucencyWritingFrontLayerTransparency() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337467)

<a id="sym-1377981"></a>

## UMaterialInterface::IsMasked

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1259 · prototype

```
bool UMaterialInterface::IsMasked() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337468)

<a id="sym-1377982"></a>

## UMaterialInterface::IsDeferredDecal

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1260 · prototype

```
bool UMaterialInterface::IsDeferredDecal() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337475)

<a id="sym-1377983"></a>

## UMaterialInterface::IsUIMaterial

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1261 · prototype

```
bool UMaterialInterface::IsUIMaterial() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337476)

<a id="sym-1377984"></a>

## UMaterialInterface::IsPostProcessMaterial

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1262 · prototype

```
bool UMaterialInterface::IsPostProcessMaterial() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337477)

<a id="sym-1377985"></a>

## UMaterialInterface::IsLightFunctionMaterial

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1263 · prototype

```
bool UMaterialInterface::IsLightFunctionMaterial() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337478)

<a id="sym-1377986"></a>

## UMaterialInterface::WritesToRuntimeVirtualTexture

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1264 · prototype

```
bool UMaterialInterface::WritesToRuntimeVirtualTexture() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337482)

<a id="sym-1377987"></a>

## UMaterialInterface::HasMeshPaintTexture

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1265 · prototype

```
bool UMaterialInterface::HasMeshPaintTexture() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337483)

<a id="sym-1377988"></a>

## UMaterialInterface::HasCustomPrimitiveData

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1266 · prototype

```
bool UMaterialInterface::HasCustomPrimitiveData() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337484)

<a id="sym-1377989"></a>

## UMaterialInterface::GetDisplacementScaling

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1267 · prototype

```
FDisplacementScaling UMaterialInterface::GetDisplacementScaling() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337469)

<a id="sym-1377990"></a>

## UMaterialInterface::IsDisplacementFadeEnabled

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1268 · prototype

```
bool UMaterialInterface::IsDisplacementFadeEnabled() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337470)

<a id="sym-1377991"></a>

## UMaterialInterface::GetDisplacementFadeRange

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1269 · prototype

```
FDisplacementFadeRange UMaterialInterface::GetDisplacementFadeRange() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337471)

<a id="sym-1377992"></a>

## UMaterialInterface::GetMaxWorldPositionOffsetDisplacement

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1270 · prototype

```
float UMaterialInterface::GetMaxWorldPositionOffsetDisplacement() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337472)

<a id="sym-1377993"></a>

## UMaterialInterface::ShouldAlwaysEvaluateWorldPositionOffset

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1271 · prototype

```
bool UMaterialInterface::ShouldAlwaysEvaluateWorldPositionOffset() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337473)

<a id="sym-1377994"></a>

## UMaterialInterface::HasVertexInterpolator

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1272 · prototype

```
bool UMaterialInterface::HasVertexInterpolator() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337480)

<a id="sym-1377995"></a>

## UMaterialInterface::HasCustomizedUVs

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1273 · prototype

```
bool UMaterialInterface::HasCustomizedUVs() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337481)

<a id="sym-1377996"></a>

## UMaterialInterface::HasPixelAnimation

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1274 · prototype

```
bool UMaterialInterface::HasPixelAnimation() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337474)

<a id="sym-1377997"></a>

## UMaterialInterface::GetSubsurfaceProfile_Internal

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1275 · prototype

```
USubsurfaceProfile * UMaterialInterface::GetSubsurfaceProfile_Internal() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337487)

<a id="sym-1377998"></a>

## UMaterialInterface::GetSubsurfaceProfileRoot_Internal

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1276 · prototype

```
USubsurfaceProfile * UMaterialInterface::GetSubsurfaceProfileRoot_Internal() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337488)

<a id="sym-1377999"></a>

## UMaterialInterface::NumSubsurfaceProfileRoot_Internal

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1277 · prototype

```
uint32 UMaterialInterface::NumSubsurfaceProfileRoot_Internal() const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337496)

<a id="sym-1378000"></a>

## UMaterialInterface::GetSubsurfaceProfileRoot_Internal

Source/Runtime/Engine/Public/Materials/MaterialInterface.h, строка 1278 · prototype

```
USubsurfaceProfile * UMaterialInterface::GetSubsurfaceProfileRoot_Internal(uint32 Index) const
```

[Разбор связанной реализации](symbols-1338.md#sym-1337489)

