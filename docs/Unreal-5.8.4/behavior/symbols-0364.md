# Записи 363001–364000

[По модулям](README.md) · [Предыдущий том](symbols-0363.md) · [Следующий том](symbols-0365.md)

<a id="sym-363001"></a>

## UNiagaraDataInterfaceArray::SimCacheCompareFrame

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 130 · prototype

```
bool UNiagaraDataInterfaceArray::SimCacheCompareFrame(const UObject * LhsStorageObject,const UObject * RhsStorageObject,int FrameIndex,TOptional<float> Tolerance,FString & OutErrors) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370444)

<a id="sym-363002"></a>

## UNiagaraDataInterfaceArray::SimCacheVisualizerRead

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 132 · prototype

```
FString UNiagaraDataInterfaceArray::SimCacheVisualizerRead(const UNDIArraySimCacheData * CacheData,const FNDIArraySimCacheDataFrame & FrameData,int Element) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370446)

Комментарий исходника

```
~ INiagaraSimCacheCustomStorageInterface interface END
```

<a id="sym-363003"></a>

## UNiagaraDataInterfaceArray::CreateAndSetVariant

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 135 · prototype

```
void UNiagaraDataInterfaceArray::CreateAndSetVariant(UNiagaraComponent * NiagaraComponent,FName OverrideName,TFunction<void (UNiagaraDataInterfaceArray *)> SetDataDelegate)
```

[Разбор связанной реализации](symbols-0371.md#sym-370447)

<a id="sym-363004"></a>

## UNiagaraDataInterfaceArray::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 151 · function

```
void UNiagaraDataInterfaceArray::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

AST · строки 151–151

```
151 Вызывает GetProxyAs<INDIArrayProxyBase>()->GetFunctions(OutFunctions)
```

<a id="sym-363005"></a>

## UNDIArraySimCacheData::FindOrAddData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArray.h, строка 183 · prototype

```
int32 UNDIArraySimCacheData::FindOrAddData(TConstArrayView<uint8> ArrayData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370448)

Комментарий исходника

```
Internal use only
```

<a id="sym-363006"></a>

## UNiagaraDataInterfaceArrayPosition::DrawDebugHud

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFloat.h, строка 61 · prototype

```
void UNiagaraDataInterfaceArrayPosition::DrawDebugHud(FNDIDrawDebugHudContext & DebugHudContext) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370449)

<a id="sym-363007"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayFloat

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 21 · prototype

```
void UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayFloat(UNiagaraComponent * NiagaraSystem,FName OverrideName,const TArray<float> & ArrayData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370456)

Комментарий исходника

```
Sets Niagara Array Float Data.
```

<a id="sym-363008"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayVector2D

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 24 · prototype

```
void UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayVector2D(UNiagaraComponent * NiagaraSystem,FName OverrideName,const TArray<FVector2D> & ArrayData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370457)

Комментарий исходника

```
Sets Niagara Array FVector2D Data.
```

<a id="sym-363009"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayVector

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 27 · prototype

```
void UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayVector(UNiagaraComponent * NiagaraSystem,FName OverrideName,const TArray<FVector> & ArrayData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370458)

Комментарий исходника

```
Sets Niagara Array FVector Data.
```

<a id="sym-363010"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayPosition

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 30 · prototype

```
void UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayPosition(UNiagaraComponent * NiagaraSystem,FName OverrideName,const TArray<FVector> & ArrayData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370459)

Комментарий исходника

```
Sets Niagara Array FVector Data.
```

<a id="sym-363011"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayVector4

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 33 · prototype

```
void UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayVector4(UNiagaraComponent * NiagaraSystem,FName OverrideName,const TArray<FVector4> & ArrayData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370460)

Комментарий исходника

```
Sets Niagara Array FVector4 Data.
```

<a id="sym-363012"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayColor

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 36 · prototype

```
void UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayColor(UNiagaraComponent * NiagaraSystem,FName OverrideName,const TArray<FLinearColor> & ArrayData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370461)

Комментарий исходника

```
Sets Niagara Array FLinearColor Data.
```

<a id="sym-363013"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayQuat

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 39 · prototype

```
void UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayQuat(UNiagaraComponent * NiagaraSystem,FName OverrideName,const TArray<FQuat> & ArrayData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370462)

Комментарий исходника

```
Sets Niagara Array FQuat Data.
```

<a id="sym-363014"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayMatrix

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 45 · prototype

```
void UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayMatrix(UNiagaraComponent * NiagaraSystem,FName OverrideName,const TArray<FMatrix> & ArrayData,bool bApplyLWCRebase=true)
```

[Разбор связанной реализации](symbols-0371.md#sym-370463)

Комментарий исходника

```
Sets Niagara Array FMatrix Data.
@param bApplyLWCRebase When enabled the matrix translation will have the simulation tile offset subtracted from it
```

<a id="sym-363015"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayInt32

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 48 · prototype

```
void UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayInt32(UNiagaraComponent * NiagaraSystem,FName OverrideName,const TArray<int32> & ArrayData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370464)

Комментарий исходника

```
Sets Niagara Array Int32 Data.
```

<a id="sym-363016"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayUInt8

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 51 · prototype

```
void UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayUInt8(UNiagaraComponent * NiagaraSystem,FName OverrideName,const TArray<int32> & ArrayData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370465)

Комментарий исходника

```
Sets Niagara Array UInt8 Data.
```

<a id="sym-363017"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayBool

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 54 · prototype

```
void UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayBool(UNiagaraComponent * NiagaraSystem,FName OverrideName,const TArray<bool> & ArrayData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370466)

Комментарий исходника

```
Sets Niagara Array Bool Data.
```

<a id="sym-363018"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayFloat

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 58 · prototype

```
TArray<float> UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayFloat(UNiagaraComponent * NiagaraSystem,FName OverrideName)
```

[Разбор связанной реализации](symbols-0371.md#sym-370467)

Комментарий исходника

```
Gets a copy of Niagara Float Data.
```

<a id="sym-363019"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayVector2D

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 61 · prototype

```
TArray<FVector2D> UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayVector2D(UNiagaraComponent * NiagaraSystem,FName OverrideName)
```

[Разбор связанной реализации](symbols-0371.md#sym-370468)

Комментарий исходника

```
Gets a copy of Niagara FVector2D Data.
```

<a id="sym-363020"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayVector

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 64 · prototype

```
TArray<FVector> UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayVector(UNiagaraComponent * NiagaraSystem,FName OverrideName)
```

[Разбор связанной реализации](symbols-0371.md#sym-370469)

Комментарий исходника

```
Gets a copy of Niagara FVector Data.
```

<a id="sym-363021"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayPosition

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 67 · prototype

```
TArray<FVector> UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayPosition(UNiagaraComponent * NiagaraSystem,FName OverrideName)
```

[Разбор связанной реализации](symbols-0371.md#sym-370470)

Комментарий исходника

```
Gets a copy of Niagara Position Data.
```

<a id="sym-363022"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayVector4

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 70 · prototype

```
TArray<FVector4> UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayVector4(UNiagaraComponent * NiagaraSystem,FName OverrideName)
```

[Разбор связанной реализации](symbols-0371.md#sym-370471)

Комментарий исходника

```
Gets a copy of Niagara FVector4 Data.
```

<a id="sym-363023"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayColor

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 73 · prototype

```
TArray<FLinearColor> UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayColor(UNiagaraComponent * NiagaraSystem,FName OverrideName)
```

[Разбор связанной реализации](symbols-0371.md#sym-370472)

Комментарий исходника

```
Gets a copy of Niagara FLinearColor Data.
```

<a id="sym-363024"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayQuat

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 76 · prototype

```
TArray<FQuat> UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayQuat(UNiagaraComponent * NiagaraSystem,FName OverrideName)
```

[Разбор связанной реализации](symbols-0371.md#sym-370473)

Комментарий исходника

```
Gets a copy of Niagara FQuat Data.
```

<a id="sym-363025"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayMatrix

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 82 · prototype

```
TArray<FMatrix> UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayMatrix(UNiagaraComponent * NiagaraSystem,FName OverrideName,bool bApplyLWCRebase=true)
```

[Разбор связанной реализации](symbols-0371.md#sym-370474)

Комментарий исходника

```
Gets a copy of Niagara FMatrix Data.
@param bApplyLWCRebase When enabled the matrix translation will have the simulation tile offset added to it
```

<a id="sym-363026"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayInt32

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 85 · prototype

```
TArray<int32> UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayInt32(UNiagaraComponent * NiagaraSystem,FName OverrideName)
```

[Разбор связанной реализации](symbols-0371.md#sym-370475)

Комментарий исходника

```
Gets a copy of Niagara Int32 Data.
```

<a id="sym-363027"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayUInt8

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 88 · prototype

```
TArray<int32> UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayUInt8(UNiagaraComponent * NiagaraSystem,FName OverrideName)
```

[Разбор связанной реализации](symbols-0371.md#sym-370476)

Комментарий исходника

```
Gets a copy of Niagara UInt8 Data.
```

<a id="sym-363028"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayBool

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 91 · prototype

```
TArray<bool> UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayBool(UNiagaraComponent * NiagaraSystem,FName OverrideName)
```

[Разбор связанной реализации](symbols-0371.md#sym-370477)

Комментарий исходника

```
Gets a copy of Niagara Bool Data.
```

<a id="sym-363029"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayFloatValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 95 · prototype

```
void UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayFloatValue(UNiagaraComponent * NiagaraSystem,FName OverrideName,int Index,float Value,bool bSizeToFit)
```

[Разбор связанной реализации](symbols-0371.md#sym-370478)

Комментарий исходника

```
Sets a single value within a Niagara Array Float.
```

<a id="sym-363030"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayVector2DValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 98 · prototype

```
void UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayVector2DValue(UNiagaraComponent * NiagaraSystem,FName OverrideName,int Index,const FVector2D & Value,bool bSizeToFit)
```

[Разбор связанной реализации](symbols-0371.md#sym-370479)

Комментарий исходника

```
Sets a single value within a Niagara Array FVector2D.
```

<a id="sym-363031"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayVectorValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 101 · prototype

```
void UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayVectorValue(UNiagaraComponent * NiagaraSystem,FName OverrideName,int Index,const FVector & Value,bool bSizeToFit)
```

[Разбор связанной реализации](symbols-0371.md#sym-370480)

Комментарий исходника

```
Sets a single value within a Niagara Array FVector.
```

<a id="sym-363032"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayPositionValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 103 · prototype

```
void UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayPositionValue(UNiagaraComponent * NiagaraSystem,FName OverrideName,int Index,const FVector & Value,bool bSizeToFit)
```

[Разбор связанной реализации](symbols-0371.md#sym-370481)

<a id="sym-363033"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayVector4Value

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 106 · prototype

```
void UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayVector4Value(UNiagaraComponent * NiagaraSystem,FName OverrideName,int Index,const FVector4 & Value,bool bSizeToFit)
```

[Разбор связанной реализации](symbols-0371.md#sym-370482)

Комментарий исходника

```
Sets a single value within a Niagara Array FVector4.
```

<a id="sym-363034"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayColorValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 109 · prototype

```
void UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayColorValue(UNiagaraComponent * NiagaraSystem,FName OverrideName,int Index,const FLinearColor & Value,bool bSizeToFit)
```

[Разбор связанной реализации](symbols-0371.md#sym-370483)

Комментарий исходника

```
Sets a single value within a Niagara Array FLinearColor.
```

<a id="sym-363035"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayQuatValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 112 · prototype

```
void UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayQuatValue(UNiagaraComponent * NiagaraSystem,FName OverrideName,int Index,const FQuat & Value,bool bSizeToFit)
```

[Разбор связанной реализации](symbols-0371.md#sym-370484)

Комментарий исходника

```
Sets a single value within a Niagara Array FQuat.
```

<a id="sym-363036"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayMatrixValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 118 · prototype

```
void UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayMatrixValue(UNiagaraComponent * NiagaraSystem,FName OverrideName,int Index,const FMatrix & Value,bool bSizeToFit,bool bApplyLWCRebase=true)
```

[Разбор связанной реализации](symbols-0371.md#sym-370485)

Комментарий исходника

```
Sets a single value within a Niagara Array FMatrix.
@param bApplyLWCRebase When enabled the matrix translation will have the simulation tile offset subtracted from it
```

<a id="sym-363037"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayInt32Value

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 121 · prototype

```
void UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayInt32Value(UNiagaraComponent * NiagaraSystem,FName OverrideName,int Index,int32 Value,bool bSizeToFit)
```

[Разбор связанной реализации](symbols-0371.md#sym-370486)

Комментарий исходника

```
Sets a single value within a Niagara Array Int32.
```

<a id="sym-363038"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayUInt8Value

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 124 · prototype

```
void UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayUInt8Value(UNiagaraComponent * NiagaraSystem,FName OverrideName,int Index,int32 Value,bool bSizeToFit)
```

[Разбор связанной реализации](symbols-0371.md#sym-370487)

Комментарий исходника

```
Sets a single value within a Niagara Array UInt8.
```

<a id="sym-363039"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayBoolValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 127 · prototype

```
void UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayBoolValue(UNiagaraComponent * NiagaraSystem,FName OverrideName,int Index,const bool & Value,bool bSizeToFit)
```

[Разбор связанной реализации](symbols-0371.md#sym-370488)

Комментарий исходника

```
Sets a single value within a Niagara Array Bool.
```

<a id="sym-363040"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayFloatValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 131 · prototype

```
float UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayFloatValue(UNiagaraComponent * NiagaraSystem,FName OverrideName,int Index)
```

[Разбор связанной реализации](symbols-0371.md#sym-370489)

Комментарий исходника

```
Gets a single value within a Niagara Array Float.
```

<a id="sym-363041"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayVector2DValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 134 · prototype

```
FVector2D UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayVector2DValue(UNiagaraComponent * NiagaraSystem,FName OverrideName,int Index)
```

[Разбор связанной реализации](symbols-0371.md#sym-370490)

Комментарий исходника

```
Gets a single value within a Niagara Array FVector2D.
```

<a id="sym-363042"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayVectorValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 137 · prototype

```
FVector UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayVectorValue(UNiagaraComponent * NiagaraSystem,FName OverrideName,int Index)
```

[Разбор связанной реализации](symbols-0371.md#sym-370491)

Комментарий исходника

```
Gets a single value within a Niagara Array FVector.
```

<a id="sym-363043"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayPositionValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 140 · prototype

```
FVector UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayPositionValue(UNiagaraComponent * NiagaraSystem,FName OverrideName,int Index)
```

[Разбор связанной реализации](symbols-0371.md#sym-370492)

Комментарий исходника

```
Gets a single value within a Niagara Array Position.
```

<a id="sym-363044"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayVector4Value

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 143 · prototype

```
FVector4 UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayVector4Value(UNiagaraComponent * NiagaraSystem,FName OverrideName,int Index)
```

[Разбор связанной реализации](symbols-0371.md#sym-370493)

Комментарий исходника

```
Gets a single value within a Niagara Array FVector4.
```

<a id="sym-363045"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayColorValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 146 · prototype

```
FLinearColor UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayColorValue(UNiagaraComponent * NiagaraSystem,FName OverrideName,int Index)
```

[Разбор связанной реализации](symbols-0371.md#sym-370494)

Комментарий исходника

```
Gets a single value within a Niagara Array FLinearColor.
```

<a id="sym-363046"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayQuatValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 149 · prototype

```
FQuat UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayQuatValue(UNiagaraComponent * NiagaraSystem,FName OverrideName,int Index)
```

[Разбор связанной реализации](symbols-0371.md#sym-370495)

Комментарий исходника

```
Gets a single value within a Niagara Array FQuat.
```

<a id="sym-363047"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayMatrixValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 155 · prototype

```
FMatrix UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayMatrixValue(UNiagaraComponent * NiagaraSystem,FName OverrideName,int Index,bool bApplyLWCRebase=true)
```

[Разбор связанной реализации](symbols-0371.md#sym-370496)

Комментарий исходника

```
Gets a single value within a Niagara Array FMatrix.
@param bApplyLWCRebase When enabled the matrix translation will have the simulation tile offset added to it
```

<a id="sym-363048"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayInt32Value

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 158 · prototype

```
int32 UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayInt32Value(UNiagaraComponent * NiagaraSystem,FName OverrideName,int Index)
```

[Разбор связанной реализации](symbols-0371.md#sym-370497)

Комментарий исходника

```
Gets a single value within a Niagara Array Int32.
```

<a id="sym-363049"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayUInt8Value

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 161 · prototype

```
int32 UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayUInt8Value(UNiagaraComponent * NiagaraSystem,FName OverrideName,int Index)
```

[Разбор связанной реализации](symbols-0371.md#sym-370498)

Комментарий исходника

```
Gets a single value within a Niagara Array UInt8.
```

<a id="sym-363050"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayBoolValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 164 · prototype

```
bool UNiagaraDataInterfaceArrayFunctionLibrary::GetNiagaraArrayBoolValue(UNiagaraComponent * NiagaraSystem,FName OverrideName,int Index)
```

[Разбор связанной реализации](symbols-0371.md#sym-370499)

Комментарий исходника

```
Gets a single value within a Niagara Array Bool.
```

<a id="sym-363051"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayInt32

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 168 · prototype

```
void UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayInt32(UNiagaraComponent * NiagaraSystem,FName OverrideName,TConstArrayView<int64> ArrayData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370500)

Комментарий исходника

```

None BP compatable set functions
```

<a id="sym-363052"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayFloat

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 169 · prototype

```
void UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayFloat(UNiagaraComponent * NiagaraSystem,FName OverrideName,TConstArrayView<double> ArrayData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370501)

<a id="sym-363053"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayVector2D

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 170 · prototype

```
void UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayVector2D(UNiagaraComponent * NiagaraSystem,FName OverrideName,TConstArrayView<FVector2f> ArrayData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370502)

<a id="sym-363054"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayVector

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 171 · prototype

```
void UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayVector(UNiagaraComponent * NiagaraSystem,FName OverrideName,TConstArrayView<FVector3f> ArrayData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370503)

<a id="sym-363055"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayVector4

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 172 · prototype

```
void UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayVector4(UNiagaraComponent * NiagaraSystem,FName OverrideName,TConstArrayView<FVector4f> ArrayData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370504)

<a id="sym-363056"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayQuat

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 173 · prototype

```
void UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayQuat(UNiagaraComponent * NiagaraSystem,FName OverrideName,TConstArrayView<FQuat4f> ArrayData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370505)

<a id="sym-363057"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayMatrix

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 174 · prototype

```
void UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayMatrix(UNiagaraComponent * NiagaraSystem,FName OverrideName,TConstArrayView<FMatrix44f> ArrayData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370506)

<a id="sym-363058"></a>

## UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayUInt8

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayFunctionLibrary.h, строка 175 · prototype

```
void UNiagaraDataInterfaceArrayFunctionLibrary::SetNiagaraArrayUInt8(UNiagaraComponent * NiagaraSystem,FName OverrideName,TConstArrayView<uint8> ArrayData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370507)

<a id="sym-363059"></a>

## FNDIArrayImplHelperBase::CopyCpuToCpuMemory

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 134 · function

```
void FNDIArrayImplHelperBase::CopyCpuToCpuMemory(TArrayType * Dest,const TArrayType * Src,int32 NumElements)
```

AST · строки 134–137

```
136 Вызывает FMemory::Memcpy(Dest, Src, NumElements * sizeof(TArrayType))
```

<a id="sym-363060"></a>

## FNDIArrayImplHelperBase::CopyCpuToGpuMemory

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 139 · function

```
void FNDIArrayImplHelperBase::CopyCpuToGpuMemory(void * Dest,const TArrayType * Src,int32 NumElements)
```

AST · строки 139–142

```
141 Вызывает FMemory::Memcpy(Dest, Src, NumElements * sizeof(TArrayType))
```

<a id="sym-363061"></a>

## FNDIArrayImplHelperBase::CopyGpuToCpuMemory

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 144 · function

```
void FNDIArrayImplHelperBase::CopyGpuToCpuMemory(void * Dest,const void * Src,int32 NumElements)
```

AST · строки 144–147

```
146 Вызывает FMemory::Memcpy(Dest, Src, NumElements * sizeof(TArrayType))
```

<a id="sym-363062"></a>

## FNDIArrayImplHelperBase::IsNearlyEqual

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 149 · function

```
bool FNDIArrayImplHelperBase::IsNearlyEqual(const TArrayType & Lhs,const TArrayType & Rhs,float Tolerance)
```

Возвращает результат FMath::IsNearlyEqual с аргументами Lhs, Rhs, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает FMath::IsNearlyEqual(Lhs, Rhs, Tolerance)
```

<a id="sym-363063"></a>

## FNiagaraDataInterfaceArrayImplInternal::GetFunctions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 198 · prototype

```
void FNiagaraDataInterfaceArrayImplInternal::GetFunctions(TArray<FNiagaraFunctionSignature> & OutFunctions,UClass * DIClass,FNiagaraTypeDefinition ValueTypeDef,bool bSupportsCPU,bool bSupportsGPU,bool bSupportsAtomicOps)
```

[Разбор связанной реализации](symbols-0371.md#sym-370508)

<a id="sym-363064"></a>

## FNiagaraDataInterfaceArrayImplInternal::GetImmutableFunctions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 199 · prototype

```
void FNiagaraDataInterfaceArrayImplInternal::GetImmutableFunctions(TArray<FNiagaraFunctionSignature> & OutFunctions,const FNiagaraFunctionSignature & DefaultImmutableSig,FNiagaraTypeDefinition ValueTypeDef)
```

[Разбор связанной реализации](symbols-0371.md#sym-370509)

<a id="sym-363065"></a>

## FNiagaraDataInterfaceArrayImplInternal::GetMutableFunctions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 200 · prototype

```
void FNiagaraDataInterfaceArrayImplInternal::GetMutableFunctions(TArray<FNiagaraFunctionSignature> & OutFunctions,const FNiagaraFunctionSignature & DefaultMutableSig,FNiagaraTypeDefinition ValueTypeDef)
```

[Разбор связанной реализации](symbols-0371.md#sym-370510)

<a id="sym-363066"></a>

## FNiagaraDataInterfaceArrayImplInternal::GetAtomicOpFunctions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 201 · prototype

```
void FNiagaraDataInterfaceArrayImplInternal::GetAtomicOpFunctions(TArray<FNiagaraFunctionSignature> & OutFunctions,const FNiagaraFunctionSignature & DefaultMutableSig,FNiagaraTypeDefinition ValueTypeDef)
```

[Разбор связанной реализации](symbols-0371.md#sym-370511)

<a id="sym-363067"></a>

## FNiagaraDataInterfaceArrayImplInternal::UpgradeFunctionCall

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 202 · prototype

```
bool FNiagaraDataInterfaceArrayImplInternal::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

[Разбор связанной реализации](symbols-0371.md#sym-370512)

<a id="sym-363068"></a>

## FNiagaraDataInterfaceArrayImplInternal::GetHLSLTemplateFile

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 204 · function

```
const TCHAR * FNiagaraDataInterfaceArrayImplInternal::GetHLSLTemplateFile(bool bIsRWArray)
```

Выбирает возвращаемое выражение по условию bIsRWArray. При истинном условии вычисляется HLSLReadWriteTemplateFile, при ложном — HLSLReadTemplateFile.

AST · строки 204–207

```
206 Возвращает bIsRWArray ? HLSLReadWriteTemplateFile : HLSLReadTemplateFile
```

<a id="sym-363069"></a>

## FNiagaraDataInterfaceArrayImplInternal::IsRWFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 208 · prototype

```
bool FNiagaraDataInterfaceArrayImplInternal::IsRWFunction(const FName FunctionName)
```

[Разбор связанной реализации](symbols-0371.md#sym-370513)

<a id="sym-363070"></a>

## FNiagaraDataInterfaceArrayImplInternal::GetCountBufferRHIAccess

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 210 · prototype

```
ERHIAccess FNiagaraDataInterfaceArrayImplInternal::GetCountBufferRHIAccess(const FNiagaraGpuComputeDispatchInterface & ComputeInterface)
```

[Разбор связанной реализации](symbols-0371.md#sym-370514)

<a id="sym-363071"></a>

## FNDIArrayInstanceData_RenderThreadBase::~FNDIArrayInstanceData_RenderThreadBase

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 228 · prototype

```
FNDIArrayInstanceData_RenderThreadBase::~FNDIArrayInstanceData_RenderThreadBase()
```

[Разбор связанной реализации](symbols-0371.md#sym-370515)

<a id="sym-363072"></a>

## FNDIArrayInstanceData_RenderThreadBase::Initialize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 229 · prototype

```
void FNDIArrayInstanceData_RenderThreadBase::Initialize(FRHICommandListImmediate & RHICmdList,FNiagaraGpuComputeDispatchInterface * InComputeInterface,int32 InDefaultElements,bool bRWGpuArray)
```

[Разбор связанной реализации](symbols-0371.md#sym-370516)

<a id="sym-363073"></a>

## FNDIArrayInstanceData_RenderThreadBase::UpdateDataInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 230 · prototype

```
void FNDIArrayInstanceData_RenderThreadBase::UpdateDataInternal(FRHICommandList & RHICmdList,int32 ArrayNum,int32 NewNumElements,uint32 ElementSize,EPixelFormat PixelFormat)
```

[Разбор связанной реализации](symbols-0371.md#sym-370517)

<a id="sym-363074"></a>

## FNDIArrayInstanceData_RenderThreadBase::ReleaseData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 231 · prototype

```
void FNDIArrayInstanceData_RenderThreadBase::ReleaseData()
```

[Разбор связанной реализации](symbols-0371.md#sym-370518)

<a id="sym-363075"></a>

## FNDIArrayInstanceData_RenderThreadBase::SimCacheWriteFrame

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 233 · prototype

```
void FNDIArrayInstanceData_RenderThreadBase::SimCacheWriteFrame(FRHICommandListImmediate & RHICmdList,UNDIArraySimCacheData * CacheData,int32 FrameIndex,int32 ArrayTypeSize,void (* CopyGpuToCpuMemory)(void *,const void *,int32)) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370519)

<a id="sym-363076"></a>

## FNDIArrayInstanceData_RenderThreadBase::IsReadOnly

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 235 · function

```
bool FNDIArrayInstanceData_RenderThreadBase::IsReadOnly() const
```

Результат определяет оператор == для левого операнда CountOffset и правого операнда INDEX_NONE.

AST · строки 235–235

```
235 Возвращает CountOffset == INDEX_NONE
```

<a id="sym-363077"></a>

## FNDIArrayInstanceData_RenderThread::UpdateDataImpl

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 255 · function

```
TEnableIf<T::bSupportsGPU>::Type FNDIArrayInstanceData_RenderThread::UpdateDataImpl(FRHICommandList & RHICmdList,TConstArrayView<TArrayType> InArrayData)
```

AST · строки 255–276

```
257 Объявляет — const int32 NewNumElements = FMath::Max(DefaultElements, InArrayData.Num());
260 Объявляет — const EPixelFormat PixelFormat = IsReadOnly() ? FNDIArrayImplHelper<TArrayType>::ReadPixelFormat : FNDIArrayImplHelper<TArrayType>::RWPixelFormat;
261 Вызывает UpdateDataInternal(RHICmdList, InArrayData.Num(), NewNumElements, sizeof(TVMArrayType), PixelFormat)
265 Объявляет — uint8* GPUMemory = reinterpret_cast<uint8*>(RHICmdList.LockBuffer(ArrayBuffer, 0, ArrayNumBytes, RLM_WriteOnly));
266 Если (InArrayData.Num() > 0)
268   Вызывает T::CopyCpuToGpuMemory(GPUMemory, InArrayData.GetData(), InArrayData.Num())
271 Объявляет — const TArrayType DefaultValue = TArrayType(FNDIArrayImplHelper<TArrayType>::GetDefaultValue());
272 Вызывает T::CopyCpuToGpuMemory(GPUMemory + (sizeof(TVMArrayType) * NumElements), &DefaultValue, 1)
274 Вызывает RHICmdList.UnlockBuffer(ArrayBuffer)
```

<a id="sym-363078"></a>

## FNDIArrayInstanceData_RenderThread::UpdateDataImpl

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 279 · function

```
TEnableIf<!T::bSupportsGPU>::Type FNDIArrayInstanceData_RenderThread::UpdateDataImpl(FRHICommandList & RHICmdList,TConstArrayView<TArrayType> InArrayData)
```

AST · строки 279–281

```
280 Пустое тело функции.
```

<a id="sym-363079"></a>

## FNDIArrayInstanceData_RenderThread::UpdateData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 283 · function

```
void FNDIArrayInstanceData_RenderThread::UpdateData(FRHICommandList & RHICmdList,TArray<TArrayType> & InArrayData)
```

Передаёт управление UpdateDataImpl с аргументами RHICmdList, InArrayData. Сам вызов записан как отдельная инструкция.

AST · строки 283–286

```
285 Вызывает UpdateDataImpl(RHICmdList, InArrayData)
```

<a id="sym-363080"></a>

## FNDIArrayProxyImpl::FReadArrayRef::FReadArrayRef

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 297 · function

```
FNDIArrayProxyImpl::FReadArrayRef::FReadArrayRef(const TOwnerType * Owner,const FNDIArrayInstanceData_GameThread<TArrayType> * InstanceData)
```

AST · строки 297–309

```
299 Если ( InstanceData )
301   Записывает в LockObject значение &InstanceData->ArrayRWGuard
302   Вызывает LockObject->ReadLock()
303   Записывает в ArrayData значение InstanceData->bIsModified ? &InstanceData->ArrayData : &Owner->GetArrayReference()
305 Иначе
307   Записывает в ArrayData значение &Owner->GetArrayReference()
```

<a id="sym-363081"></a>

## FNDIArrayProxyImpl::FReadArrayRef::~FReadArrayRef

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 311 · function

```
FNDIArrayProxyImpl::FReadArrayRef::~FReadArrayRef()
```

AST · строки 311–317

```
313 Если ( LockObject )
315   Вызывает LockObject->ReadUnlock()
```

<a id="sym-363082"></a>

## FNDIArrayProxyImpl::FReadArrayRef::GetArray

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 319 · function

```
const TArray<TArrayType> & FNDIArrayProxyImpl::FReadArrayRef::GetArray()
```

Границы Ctags · строки 319–319

```
319 Возвращает *ArrayData
```

<a id="sym-363083"></a>

## FNDIArrayProxyImpl::FReadArrayRef::UE_NONCOPYABLE

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 324 · prototype

```
FNDIArrayProxyImpl::FReadArrayRef::UE_NONCOPYABLE(FReadArrayRef)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-363084"></a>

## FNDIArrayProxyImpl::FWriteArrayRef::FWriteArrayRef

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 329 · function

```
FNDIArrayProxyImpl::FWriteArrayRef::FWriteArrayRef(TOwnerType * Owner,FNDIArrayInstanceData_GameThread<TArrayType> * InstanceData)
```

AST · строки 329–347

```
331 Если (InstanceData)
333   Записывает в LockObject значение &InstanceData->ArrayRWGuard
334   Вызывает LockObject->WriteLock()
336   Если (InstanceData->bIsModified == false)
338     Записывает в InstanceData->bIsModified значение true
339     Записывает в InstanceData->ArrayData значение Owner->GetArrayReference()
341   Записывает в ArrayData значение &InstanceData->ArrayData
343 Иначе
345   Записывает в ArrayData значение &Owner->GetArrayReference()
```

<a id="sym-363085"></a>

## FNDIArrayProxyImpl::FWriteArrayRef::~FWriteArrayRef

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 349 · function

```
FNDIArrayProxyImpl::FWriteArrayRef::~FWriteArrayRef()
```

AST · строки 349–355

```
351 Если (LockObject)
353   Вызывает LockObject->WriteUnlock()
```

<a id="sym-363086"></a>

## FNDIArrayProxyImpl::FWriteArrayRef::GetArray

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 357 · function

```
TArray<TArrayType> & FNDIArrayProxyImpl::FWriteArrayRef::GetArray()
```

Границы Ctags · строки 357–357

```
357 Возвращает *ArrayData
```

<a id="sym-363087"></a>

## FNDIArrayProxyImpl::FWriteArrayRef::UE_NONCOPYABLE

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 362 · prototype

```
FNDIArrayProxyImpl::FWriteArrayRef::UE_NONCOPYABLE(FWriteArrayRef)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-363088"></a>

## FNDIArrayProxyImpl::FNDIArrayProxyImpl

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 371 · function

```
FNDIArrayProxyImpl::FNDIArrayProxyImpl(TOwnerType * InOwner)
```

AST · строки 371–375

```
372 Инициализирует — : Owner(InOwner)
374 Вызывает CachePropertiesFromOwner()
```

<a id="sym-363089"></a>

## FNDIArrayProxyImpl::CachePropertiesFromOwner

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 377 · function

```
void FNDIArrayProxyImpl::CachePropertiesFromOwner()
```

AST · строки 377–381

```
379 Записывает в bShouldSyncToGpu значение FNiagaraUtilities::ShouldSyncCpuToGpu(Owner->GpuSyncMode)
380 Записывает в bShouldSyncToCpu значение FNiagaraUtilities::ShouldSyncGpuToCpu(Owner->GpuSyncMode) && Owner->IsUsedWithCPUScript()
```

<a id="sym-363090"></a>

## FNDIArrayProxyImpl::PerInstanceDataPassedToRenderThreadSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 385 · function

```
int32 FNDIArrayProxyImpl::PerInstanceDataPassedToRenderThreadSize() const
```

Возвращает результат sizeof с аргументами FGameToRenderInstanceData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–388

```
387 Возвращает sizeof(FGameToRenderInstanceData)
```

<a id="sym-363091"></a>

## FNDIArrayProxyImpl::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 390 · function

```
void FNDIArrayProxyImpl::ProvidePerInstanceDataForRenderThread(void * InDataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & InstanceID)
```

AST · строки 390–403

```
392 Объявляет — FGameToRenderInstanceData* GameToRenderInstanceData = new(InDataForRenderThread) FGameToRenderInstanceData();
393 Объявляет — FNDIArrayInstanceData_GameThread<TArrayType>* InstanceData_GT = reinterpret_cast<FNDIArrayInstanceData_GameThread<TArrayType>*>(PerInstanceData);
394 Если (InstanceData_GT->bIsRenderDirty)
396   Объявляет — FReadArrayRef ArrayData(Owner, InstanceData_GT);
398   Записывает в GameToRenderInstanceData->bUpdateData значение true
399   Записывает в GameToRenderInstanceData->ArrayData значение ArrayData.GetArray()
401   Записывает в InstanceData_GT->bIsRenderDirty значение false
```

<a id="sym-363092"></a>

## FNDIArrayProxyImpl::ConsumePerInstanceDataFromGameThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 405 · function

```
void FNDIArrayProxyImpl::ConsumePerInstanceDataFromGameThread(void * PerInstanceData,const FNiagaraSystemInstanceID & InstanceID)
```

AST · строки 405–417

```
407 Объявляет — FGameToRenderInstanceData* GameToRenderInstanceData = reinterpret_cast<FGameToRenderInstanceData*>(PerInstanceData);
408 Если ( GameToRenderInstanceData->bUpdateData )
410   Если ( FNDIArrayInstanceData_RenderThread<TArrayType>* InstanceData_RT = PerInstanceData_RenderThread.Find(InstanceID) )
412     Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
413     Вызывает InstanceData_RT->UpdateData(RHICmdList, GameToRenderInstanceData->ArrayData)
416 Вызывает GameToRenderInstanceData->~FGameToRenderInstanceData()
```

<a id="sym-363093"></a>

## FNDIArrayProxyImpl::GetDispatchArgs

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 419 · function

```
void FNDIArrayProxyImpl::GetDispatchArgs(const FNDIGpuComputeDispatchArgsGenContext & Context)
```

AST · строки 419–425

```
421 Если (const FNDIArrayInstanceData_RenderThread<TArrayType>* InstanceData_RT = PerInstanceData_RenderThread.Find(Context.GetSystemInstanceID()))
423   Вызывает Context.SetDirect(InstanceData_RT->NumElements, InstanceData_RT->CountOffset)
```

<a id="sym-363094"></a>

## FNDIArrayProxyImpl::PostSimulate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 427 · function

```
void FNDIArrayProxyImpl::PostSimulate(const FNDIGpuComputePostSimulateContext & Context)
```

AST · строки 427–498

```
429 Если (bShouldSyncToCpu == false)
431   Завершает вызов без значения
434 Объявляет — const FNDIArrayInstanceData_RenderThread<TArrayType>* InstanceData_RT = PerInstanceData_RenderThread.Find(Context.GetSystemInstanceID());
435 Если ( !InstanceData_RT || InstanceData_RT->IsReadOnly() || (InstanceData_RT->ArrayNumBytes == 0) )
437   Завершает вызов без значения
440 Объявляет — const FNiagaraGPUInstanceCountManager& CountManager = Context.GetComputeDispatchInterface().GetGPUInstanceCounterManager();
441 Объявляет — FNiagaraGpuReadbackManager* ReadbackManager = Context.GetComputeDispatchInterface().GetGpuReadbackManager();
443 Объявляет — const FNiagaraGpuReadbackManager::FBufferRequest BufferRequests[] = { {CountManager.GetInstanceCountBuffer().Buffer, uint32(InstanceData_RT->CountOffset * sizeof(uint32)), sizeof(uint32)}, {InstanceData_RT->ArrayBuffer, 0, InstanceData_RT->ArrayNumBytes}, //-TODO: Technically last element is default for RW buffers };
449 Объявляет — const ERHIAccess CountRHIAccess = FNiagaraDataInterfaceArrayImplInternal::GetCountBufferRHIAccess(Context.GetComputeDispatchInterface());
450 Объявляет — const FRHITransitionInfo TransitionsBefore[] = { FRHITransitionInfo(CountManager.GetInstanceCountBuffer().UAV, CountRHIAccess, ERHIAccess::CopySrc), FRHITransitionInfo(InstanceData_RT->ArrayBuffer, ERHIAccess::UAVCompute, ERHIAccess::CopySrc), };
455 Объявляет — const FRHITransitionInfo TransitionsAfter[] = { FRHITransitionInfo(CountManager.GetInstanceCountBuffer().UAV, ERHIAccess::CopySrc, CountRHIAccess), FRHITransitionInfo(InstanceData_RT->ArrayBuffer, ERHIAccess::CopySrc, ERHIAccess::UAVCompute), };
461 Вызывает AddPass( Context.GetGraphBuilder(), RDG_EVENT_NAME("NDIArrayReadback"), [BufferRequests, TransitionsBefore, TransitionsAfter, SystemInstanceID=Context.GetSystemInstanceID(), WeakOwner=TWeakObjectPtr(Owner), Proxy=this, ReadbackManager](FRHICommandListImmediate& RHICmdList) { RHICmdList.Transition(TransitionsBefore); ReadbackManager->EnqueueReadbacks( RHICmdList, BufferRequests, [SystemInstanceID, WeakOwner, Proxy](TConstArrayView<TPair<void*, uint32>> ReadbackData) { const int32 NumElements = *reinterpret_cast<const uint32*>(ReadbackData[0].Key); TArray<TArrayType> ArrayData; if ( NumElements > 0 ) { ArrayData.AddUninitialized(NumElements); FNDIArrayImplHelper<TArrayType>::CopyGpuToCpuMemory(ArrayData.GetData(), reinterpret_cast<const TVMArrayType*>(ReadbackData[1].Key), NumElements); } AsyncTask( ENamedThreads::GameThread, [SystemInstanceID, ArrayData=MoveTemp(ArrayData), WeakOwner, Proxy]() { // If this is nullptr the proxy is no longer valid so discard if ( WeakOwner.Get() == nullptr ) { return; } Proxy->SetInstanceArrayData(SystemInstanceID, ArrayData); } ); } ); RHICmdList.Transition(TransitionsAfter); } )
```

<a id="sym-363095"></a>

## FNDIArrayProxyImpl::PostSimulate::__anon35712d490102

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 465 · function

```
FNDIArrayProxyImpl::PostSimulate::__anon35712d490102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 465–496

```
464 Захват лямбды — [BufferRequests, TransitionsBefore, TransitionsAfter, SystemInstanceID=Context.GetSystemInstanceID(), WeakOwner=TWeakObjectPtr(Owner), Proxy=this, ReadbackManager]
466 Вызывает RHICmdList.Transition(TransitionsBefore)
467 Вызывает ReadbackManager->EnqueueReadbacks( RHICmdList, BufferRequests, [SystemInstanceID, WeakOwner, Proxy](TConstArrayView<TPair<void*, uint32>> ReadbackData) { const int32 NumElements = *reinterpret_cast<const uint32*>(ReadbackData[0].Key); TArray<TArrayType> ArrayData; if ( NumElements > 0 ) { ArrayData.AddUninitialized(NumElements); FNDIArrayImplHelper<TArrayType>::CopyGpuToCpuMemory(ArrayData.GetData(), reinterpret_cast<const TVMArrayType*>(ReadbackData[1].Key), NumElements); } AsyncTask( ENamedThreads::GameThread, [SystemInstanceID, ArrayData=MoveTemp(ArrayData), WeakOwner, Proxy]() { // If this is nullptr the proxy is no longer valid so discard if ( WeakOwner.Get() == nullptr ) { return; } Proxy->SetInstanceArrayData(SystemInstanceID, ArrayData); } ); } )
495 Вызывает RHICmdList.Transition(TransitionsAfter)
```

<a id="sym-363096"></a>

## FNDIArrayProxyImpl::PostSimulate::__anon35712d490102::__anon35712d490202

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 471 · function

```
FNDIArrayProxyImpl::PostSimulate::__anon35712d490102::__anon35712d490202(TConstArrayView<TPair<void*, uint32>> ReadbackData)
```

Лямбда AST · строки 471–493

```
470 Захват лямбды — [SystemInstanceID, WeakOwner, Proxy]
472 Объявляет — const int32 NumElements = *reinterpret_cast<const uint32*>(ReadbackData[0].Key);
473 Объявляет — TArray<TArrayType> ArrayData;
474 Если ( NumElements > 0 )
476   Вызывает ArrayData.AddUninitialized(NumElements)
477   Вызывает FNDIArrayImplHelper<TArrayType>::CopyGpuToCpuMemory(ArrayData.GetData(), reinterpret_cast<const TVMArrayType*>(ReadbackData[1].Key), NumElements)
480 Вызывает AsyncTask( ENamedThreads::GameThread, [SystemInstanceID, ArrayData=MoveTemp(ArrayData), WeakOwner, Proxy]() { // If this is nullptr the proxy is no longer valid so discard if ( WeakOwner.Get() == nullptr ) { return; } Proxy->SetInstanceArrayData(SystemInstanceID, ArrayData); } )
```

<a id="sym-363097"></a>

## FNDIArrayProxyImpl::PostSimulate::__anon35712d490102::__anon35712d490202::__anon35712d490302

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 483 · function

```
FNDIArrayProxyImpl::PostSimulate::__anon35712d490102::__anon35712d490202::__anon35712d490302()
```

Лямбда AST · строки 483–491

```
482 Захват лямбды — [SystemInstanceID, ArrayData=MoveTemp(ArrayData), WeakOwner, Proxy]
485 Если ( WeakOwner.Get() == nullptr )
487   Завершает вызов без значения
490 Вызывает Proxy->SetInstanceArrayData(SystemInstanceID, ArrayData)
```

<a id="sym-363098"></a>

## FNDIArrayProxyImpl::BeginSetArrayFromBP

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 502 · function

```
void FNDIArrayProxyImpl::BeginSetArrayFromBP(bool bCopyFromInstanceData)
```

AST · строки 502–517

```
504 Цикл — for (auto It = PerInstanceData_GameThread.CreateConstIterator(); It; ++It)
506   Объявляет — FNDIArrayInstanceData_GameThread<TArrayType>* InstanceData = It.Value();
507   Вызывает InstanceData->ArrayRWGuard.WriteLock()
508   Если (InstanceData->bIsModified && bCopyFromInstanceData)
510     Записывает в Owner->GetArrayReference() значение InstanceData->ArrayData
512   Записывает в bCopyFromInstanceData значение false
513   Записывает в InstanceData->bIsModified значение false
514   Обновляет InstanceData->bIsRenderDirty операцией |= с bShouldSyncToGpu
515   Вызывает InstanceData->ArrayData.Empty()
```

<a id="sym-363099"></a>

## FNDIArrayProxyImpl::EndSetArrayFromBP

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 519 · function

```
void FNDIArrayProxyImpl::EndSetArrayFromBP()
```

AST · строки 519–526

```
521 Цикл — for (auto It = PerInstanceData_GameThread.CreateConstIterator(); It; ++It)
523   Объявляет — FNDIArrayInstanceData_GameThread<TArrayType>* InstanceData = It.Value();
524   Вызывает InstanceData->ArrayRWGuard.WriteUnlock()
```

<a id="sym-363100"></a>

## FNDIArrayProxyImpl::SetArrayData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 529 · function

```
void FNDIArrayProxyImpl::SetArrayData(TConstArrayView<TFromArrayType> InArrayData)
```

AST · строки 529–545

```
531 Если (PerInstanceData_GameThread.IsEmpty())
533   Вызывает Owner->GetArrayReference().SetNumUninitialized(InArrayData.Num())
534   Вызывает FNDIArrayImplHelper<TArrayType>::CopyCpuToCpuMemory(Owner->GetArrayReference().GetData(), InArrayData.GetData(), InArrayData.Num())
536 Иначе
538   Вызывает BeginSetArrayFromBP(false)
540   Вызывает Owner->GetArrayReference().SetNum(InArrayData.Num())
541   Вызывает FNDIArrayImplHelper<TArrayType>::CopyCpuToCpuMemory(Owner->GetArrayReference().GetData(), InArrayData.GetData(), InArrayData.Num())
543   Вызывает EndSetArrayFromBP()
```

<a id="sym-363101"></a>

## FNDIArrayProxyImpl::SetArrayDataAndRecreateRenderState

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 548 · function

```
void FNDIArrayProxyImpl::SetArrayDataAndRecreateRenderState(TConstArrayView<TFromArrayType> InArrayData)
```

AST · строки 548–552

```
550 Вызывает SetArrayData(InArrayData)
551 Вызывает RecreateRenderState()
```

<a id="sym-363102"></a>

## FNDIArrayProxyImpl::RecreateRenderState

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 554 · function

```
void FNDIArrayProxyImpl::RecreateRenderState()
```

AST · строки 554–568

```
556 Цикл — for (auto It = PerInstanceData_GameThread.CreateConstIterator(); It; ++It)
558   Объявляет — FNDIArrayInstanceData_GameThread<TArrayType>* InstanceData = It.Value();
559   Объявляет — FNiagaraSystemInstance* SystemInstance = InstanceData->OwnerInstance;
560   Объявляет — USceneComponent* SceneComponent = SystemInstance ? SystemInstance->GetAttachComponent() : nullptr;
561   Если (SceneComponent && SceneComponent->IsRenderStateCreated() && !SceneComponent->IsRenderStateRecreating())
563     Вызывает SceneComponent->RecreateRenderState_Concurrent()
```

<a id="sym-363103"></a>

## FNDIArrayProxyImpl::GetArrayDataCopy

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 571 · function

```
TArray<TToArrayType> FNDIArrayProxyImpl::GetArrayDataCopy()
```

AST · строки 571–580

```
573 Вызывает ensure(PerInstanceData_GameThread.Num() <= 1)
574 Объявляет — FNDIArrayInstanceData_GameThread<TArrayType>* InstanceData = PerInstanceData_GameThread.IsEmpty() ? nullptr : PerInstanceData_GameThread.CreateConstIterator().Value();
575 Объявляет — FReadArrayRef ArrayRef(Owner, InstanceData);
576 Объявляет — TArray<TToArrayType> OutArray;
577 Вызывает OutArray.SetNum(ArrayRef.GetArray().Num())
578 Вызывает FNDIArrayImplHelper<TArrayType>::CopyCpuToCpuMemory(OutArray.GetData(), ArrayRef.GetArray().GetData(), ArrayRef.GetArray().Num())
579 Возвращает OutArray
```

<a id="sym-363104"></a>

## FNDIArrayProxyImpl::SetArrayValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 583 · function

```
void FNDIArrayProxyImpl::SetArrayValue(int Index,const TFromArrayType & Value,bool bSizeToFit)
```

AST с фрагментами · строки 583–600

```
585 Вызывает ensure(PerInstanceData_GameThread.Num() <= 1)
587 Вызывает BeginSetArrayFromBP(true)
588 Операция — ON_SCOPE_EXIT { EndSetArrayFromBP(); }
590 Объявляет — TArray<TArrayType>& ArrayRef = Owner->GetArrayReference();
591 Если (!ArrayRef.IsValidIndex(Index))
593   Если (!bSizeToFit)
595     Завершает вызов без значения
597   Вызывает ArrayRef.AddDefaulted(Index + 1 - ArrayRef.Num())
599 Вызывает FNDIArrayImplHelper<TArrayType>::CopyCpuToCpuMemory(ArrayRef.GetData() + Index, &Value, 1)
```

<a id="sym-363105"></a>

## FNDIArrayProxyImpl::GetArrayValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 603 · function

```
TToArrayType FNDIArrayProxyImpl::GetArrayValue(int Index)
```

AST · строки 603–619

```
605 Объявляет — TArrayType ValueOut = TArrayType(FNDIArrayImplHelper<TArrayType>::GetDefaultValue());
607 Вызывает ensure(PerInstanceData_GameThread.Num() <= 1)
608 Объявляет — FNDIArrayInstanceData_GameThread<TArrayType>* InstanceData = PerInstanceData_GameThread.IsEmpty() ? nullptr : PerInstanceData_GameThread.CreateConstIterator().Value();
609 Объявляет — FReadArrayRef ArrayRef(Owner, InstanceData);
611 Если (ArrayRef.GetArray().IsValidIndex(Index))
613   Записывает в ValueOut значение ArrayRef.GetArray()[Index]
616 Объявляет — TToArrayType ToValueOut;
617 Вызывает FNDIArrayImplHelper<TArrayType>::CopyCpuToCpuMemory(&ToValueOut, &ValueOut, 1)
618 Возвращает ToValueOut
```

<a id="sym-363106"></a>

## FNDIArrayProxyImpl::SetInstanceArrayData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 621 · function

```
void FNDIArrayProxyImpl::SetInstanceArrayData(FNiagaraSystemInstanceID InstanceID,const TArray<TArrayType> & InArrayData)
```

AST · строки 621–629

```
623 Если ( FNDIArrayInstanceData_GameThread<TArrayType>* InstanceData = PerInstanceData_GameThread.FindRef(InstanceID) )
625   Объявляет — FWriteArrayRef ArrayData(Owner, InstanceData);
626   Записывает в ArrayData.GetArray() значение InArrayData
627   Обновляет InstanceData->bIsRenderDirty операцией |= с bShouldSyncToGpu
```

<a id="sym-363107"></a>

## FNDIArrayProxyImpl::GetFunctions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 634 · function

```
void FNDIArrayProxyImpl::GetFunctions(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

AST · строки 634–644

```
636 Вызывает FNiagaraDataInterfaceArrayImplInternal::GetFunctions( OutFunctions, TOwnerType::StaticClass(), FNDIArrayImplHelper<TArrayType>::GetTypeDefinition(), FNDIArrayImplHelper<TArrayType>::bSupportsCPU, FNDIArrayImplHelper<TArrayType>::bSupportsGPU, FNDIArrayImplHelper<TArrayType>::bSupportsAtomicOps )
```

<a id="sym-363108"></a>

## FNDIArrayProxyImpl::GetVMExternalFunction_Internal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 647 · function

```
void FNDIArrayProxyImpl::GetVMExternalFunction_Internal(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

AST · строки 647–664

```
649 Если (BindingInfo.Name == FNiagaraDataInterfaceArrayImplInternal::Function_LengthName)
651   Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
652   Вызывает OutFunc.BindRaw(this, &FNDIArrayProxyImpl::VMGetLength)
654 Иначе
654   Если (BindingInfo.Name == FNiagaraDataInterfaceArrayImplInternal::Function_IsValidIndexName)
656     Вызывает check(BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 1)
657     Вызывает OutFunc.BindRaw(this, &FNDIArrayProxyImpl::VMIsValidIndex)
659   Иначе
659     Если (BindingInfo.Name == FNiagaraDataInterfaceArrayImplInternal::Function_LastIndexName)
661       Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 1)
662       Вызывает OutFunc.BindRaw(this, &FNDIArrayProxyImpl::VMGetLastIndex)
```

<a id="sym-363109"></a>

## FNDIArrayProxyImpl::GetVMExternalFunction_CPUAccessInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 667 · function

```
TEnableIf<T::bSupportsCPU>::Type FNDIArrayProxyImpl::GetVMExternalFunction_CPUAccessInternal(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

AST · строки 667–705

```
670 Если (BindingInfo.Name == FNiagaraDataInterfaceArrayImplInternal::Function_GetName)
674   Вызывает OutFunc.BindRaw(this, &FNDIArrayProxyImpl::VMGetValue)
677 Иначе
677   Если (BindingInfo.Name == FNiagaraDataInterfaceArrayImplInternal::Function_ClearName)
679     Вызывает check(BindingInfo.GetNumInputs() == 1 && BindingInfo.GetNumOutputs() == 0)
680     Вызывает OutFunc.BindRaw(this, &FNDIArrayProxyImpl::VMClear)
682   Иначе
682     Если (BindingInfo.Name == FNiagaraDataInterfaceArrayImplInternal::Function_ResizeName)
684       Вызывает check(BindingInfo.GetNumInputs() == 2 && BindingInfo.GetNumOutputs() == 0)
685       Вызывает OutFunc.BindRaw(this, &FNDIArrayProxyImpl::VMResize)
687     Иначе
687       Если (BindingInfo.Name == FNiagaraDataInterfaceArrayImplInternal::Function_ResizeAndFillName)
689         Вызывает OutFunc.BindRaw(this, &FNDIArrayProxyImpl::VMResizeAndFill)
691       Иначе
691         Если (BindingInfo.Name == FNiagaraDataInterfaceArrayImplInternal::Function_SetArrayElemName)
693           Вызывает OutFunc.BindRaw(this, &FNDIArrayProxyImpl::VMSetValue)
695         Иначе
695           Если (BindingInfo.Name == FNiagaraDataInterfaceArrayImplInternal::Function_AddName)
698             Вызывает OutFunc.BindRaw(this, &FNDIArrayProxyImpl::VMPushValue)
700           Иначе
700             Если (BindingInfo.Name == FNiagaraDataInterfaceArrayImplInternal::Function_RemoveLastElemName)
703               Вызывает OutFunc.BindRaw(this, &FNDIArrayProxyImpl::VMPopValue)
```

<a id="sym-363110"></a>

## FNDIArrayProxyImpl::GetVMExternalFunction_CPUAccessInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 708 · function

```
TEnableIf<!T::bSupportsCPU>::Type FNDIArrayProxyImpl::GetVMExternalFunction_CPUAccessInternal(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

AST · строки 708–710

```
709 Пустое тело функции.
```

<a id="sym-363111"></a>

## FNDIArrayProxyImpl::GetVMExternalFunction_AtomicInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 713 · function

```
TEnableIf<T::bSupportsAtomicOps>::Type FNDIArrayProxyImpl::GetVMExternalFunction_AtomicInternal(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

AST · строки 713–727

```
715 Если (BindingInfo.Name == FNiagaraDataInterfaceArrayImplInternal::Function_AtomicAddName)
717   Вызывает OutFunc.BindRaw(this, &FNDIArrayProxyImpl::VMAtomicAdd)
719 Иначе
719   Если (BindingInfo.Name == FNiagaraDataInterfaceArrayImplInternal::Function_AtomicMinName)
721     Вызывает OutFunc.BindRaw(this, &FNDIArrayProxyImpl::VMAtomicMin)
723   Иначе
723     Если (BindingInfo.Name == FNiagaraDataInterfaceArrayImplInternal::Function_AtomicMaxName)
725       Вызывает OutFunc.BindRaw(this, &FNDIArrayProxyImpl::VMAtomicMax)
```

<a id="sym-363112"></a>

## FNDIArrayProxyImpl::GetVMExternalFunction_AtomicInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 730 · function

```
TEnableIf<!T::bSupportsAtomicOps>::Type FNDIArrayProxyImpl::GetVMExternalFunction_AtomicInternal(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

AST · строки 730–732

```
731 Пустое тело функции.
```

<a id="sym-363113"></a>

## FNDIArrayProxyImpl::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 734 · function

```
void FNDIArrayProxyImpl::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

AST · строки 734–745

```
736 Вызывает GetVMExternalFunction_Internal(BindingInfo, InstanceData, OutFunc)
737 Если (OutFunc.IsBound() == false)
739   Вызывает GetVMExternalFunction_CPUAccessInternal(BindingInfo, InstanceData, OutFunc)
741 Если (OutFunc.IsBound() == false)
743   Вызывает GetVMExternalFunction_AtomicInternal(BindingInfo, InstanceData, OutFunc)
```

<a id="sym-363114"></a>

## FNDIArrayProxyImpl::IsRWGpuArray

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 748 · function

```
bool FNDIArrayProxyImpl::IsRWGpuArray(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo) const
```

AST · строки 748–756

```
750 Возвращает ParamInfo.GeneratedFunctions.ContainsByPredicate( [&](const FNiagaraDataInterfaceGeneratedFunction& Function) { return FNiagaraDataInterfaceArrayImplInternal::IsRWFunction(Function.DefinitionName); } )
```

<a id="sym-363115"></a>

## FNDIArrayProxyImpl::IsRWGpuArray::__anon35712d490402

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 752 · function

```
FNDIArrayProxyImpl::IsRWGpuArray::__anon35712d490402(const FNiagaraDataInterfaceGeneratedFunction& Function)
```

Лямбда AST · строки 752–754

```
751 Захват лямбды — [&]
753 Возвращает FNiagaraDataInterfaceArrayImplInternal::IsRWFunction(Function.DefinitionName)
```

<a id="sym-363116"></a>

## FNDIArrayProxyImpl::GetParameterDefinitionHLSL_Internal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 759 · function

```
TEnableIf<T::bSupportsGPU>::Type FNDIArrayProxyImpl::GetParameterDefinitionHLSL_Internal(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL) const
```

AST · строки 759–776

```
761 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { {TEXT("ParameterName"), ParamInfo.DataInterfaceHLSLSymbol}, {TEXT("VariableType"), FNDIArrayImplHelper<TArrayType>::HLSLVariableType}, {TEXT("ReadBufferType"), FNDIArrayImplHelper<TArrayType>::ReadHLSLBufferType}, {TEXT("ReadBufferRead"), FNDIArrayImplHelper<TArrayType>::ReadHLSLBufferRead}, {TEXT("RWBufferType"), FNDIArrayImplHelper<TArrayType>::RWHLSLBufferType}, {TEXT("RWBufferRead"), FNDIArrayImplHelper<TArrayType>::RWHLSLBufferRead}, {TEXT("RWBufferWrite"), FNDIArrayImplHelper<TArrayType>::RWHLSLBufferWrite}, {TEXT("bSupportsAtomicOps"), FNDIArrayImplHelper<TArrayType>::bSupportsAtomicOps ? 1 : 0}, };
773 Объявляет — FString TemplateFile;
774 Вызывает LoadShaderSourceFile(FNiagaraDataInterfaceArrayImplInternal::GetHLSLTemplateFile(IsRWGpuArray(ParamInfo)), EShaderPlatform::SP_PCD3D_SM5, &TemplateFile, nullptr)
775 Обновляет OutHLSL операцией += с FString::Format(*TemplateFile, TemplateArgs)
```

<a id="sym-363117"></a>

## FNDIArrayProxyImpl::GetParameterDefinitionHLSL_Internal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 779 · function

```
TEnableIf<!T::bSupportsGPU>::Type FNDIArrayProxyImpl::GetParameterDefinitionHLSL_Internal(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL) const
```

AST · строки 779–781

```
780 Пустое тело функции.
```

<a id="sym-363118"></a>

## FNDIArrayProxyImpl::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 783 · function

```
void FNDIArrayProxyImpl::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL) const
```

Передаёт управление GetParameterDefinitionHLSL_Internal с аргументами ParamInfo, OutHLSL. Сам вызов записан как отдельная инструкция.

AST · строки 783–786

```
785 Вызывает GetParameterDefinitionHLSL_Internal(ParamInfo, OutHLSL)
```

<a id="sym-363119"></a>

## FNDIArrayProxyImpl::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 788 · function

```
bool FNDIArrayProxyImpl::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL) const
```

AST · строки 788–821

```
790 Если (FNDIArrayImplHelper<TArrayType>::bSupportsGPU)
792   Если ((FunctionInfo.DefinitionName == FNiagaraDataInterfaceArrayImplInternal::Function_LengthName) || (FunctionInfo.DefinitionName == FNiagaraDataInterfaceArrayImplInternal::Function_IsValidIndexName) || (FunctionInfo.DefinitionName == FNiagaraDataInterfaceArrayImplInternal::Function_LastIndexName) || (FunctionInfo.DefinitionName == FNiagaraDataInterfaceArrayImplInternal::Function_GetName))
797     Возвращает true
800   Если ((FunctionInfo.DefinitionName == FNiagaraDataInterfaceArrayImplInternal::Function_ClearName) || (FunctionInfo.DefinitionName == FNiagaraDataInterfaceArrayImplInternal::Function_ResizeName) || (FunctionInfo.DefinitionName == FNiagaraDataInterfaceArrayImplInternal::Function_ResizeAndFillName) || (FunctionInfo.DefinitionName == FNiagaraDataInterfaceArrayImplInternal::Function_SetArrayElemName) || (FunctionInfo.DefinitionName == FNiagaraDataInterfaceArrayImplInternal::Function_AddName) || (FunctionInfo.DefinitionName == FNiagaraDataInterfaceArrayImplInternal::Function_RemoveLastElemName))
807     Возвращает true
810   Если ( FNDIArrayImplHelper<TArrayType>::bSupportsAtomicOps )
812     Если ((FunctionInfo.DefinitionName == FNiagaraDataInterfaceArrayImplInternal::Function_AtomicAddName) || (FunctionInfo.DefinitionName == FNiagaraDataInterfaceArrayImplInternal::Function_AtomicMinName) || (FunctionInfo.DefinitionName == FNiagaraDataInterfaceArrayImplInternal::Function_AtomicMaxName) )
816       Возвращает true
820 Возвращает false
```

<a id="sym-363120"></a>

## FNDIArrayProxyImpl::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 823 · function

```
bool FNDIArrayProxyImpl::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

AST · строки 823–831

```
825 Если (FNDIArrayImplHelper<TArrayType>::bSupportsGPU)
827   Вызывает InVisitor->UpdateShaderFile(FNiagaraDataInterfaceArrayImplInternal::GetHLSLTemplateFile(false))
828   Вызывает InVisitor->UpdateShaderFile(FNiagaraDataInterfaceArrayImplInternal::GetHLSLTemplateFile(true))
830 Возвращает true
```

<a id="sym-363121"></a>

## FNDIArrayProxyImpl::UpgradeFunctionCall

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 833 · function

```
bool FNDIArrayProxyImpl::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature) const
```

Возвращает результат FNiagaraDataInterfaceArrayImplInternal::UpgradeFunctionCall с аргументами FunctionSignature. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 833–836

```
835 Возвращает FNiagaraDataInterfaceArrayImplInternal::UpgradeFunctionCall(FunctionSignature)
```

<a id="sym-363122"></a>

## FNDIArrayProxyImpl::DrawDebugHud

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 839 · function

```
void FNDIArrayProxyImpl::DrawDebugHud(FNDIDrawDebugHudContext & DebugHudContext) const
```

AST · строки 839–869

```
841 Объявляет — FNDIArrayInstanceData_GameThread<TArrayType>* InstanceData = PerInstanceData_GameThread.FindRef(DebugHudContext.GetSystemInstance()->GetId());
842 Если (InstanceData == nullptr )
844   Завершает вызов без значения
847 Объявляет — FReadArrayRef ArrayData(Owner, InstanceData);
848 Объявляет — FString CpuValuesString;
850 Объявляет — const int32 MaxStringElements = 8;
851 Объявляет — const int32 NumElements = FMath::Min(MaxStringElements, ArrayData.GetArray().Num());
852 Цикл — for (int32 i=0; i < NumElements; ++i)
854   Вызывает CpuValuesString.Append(i > 0 ? TEXT(", [") : TEXT("["))
855   Вызывает FNDIArrayImplHelper<TArrayType>::AppendValueToString(ArrayData.GetArray()[i], CpuValuesString)
856   Вызывает CpuValuesString.Append(TEXT("]"))
858 Если (MaxStringElements < ArrayData.GetArray().Num())
860   Вызывает CpuValuesString.Append(TEXT(", ..."))
863 Вызывает DebugHudContext.GetOutputString().Appendf( TEXT("Type(%s) CpuLength(%d) CpuValues(%s)"), *FNDIArrayImplHelper<TArrayType>::GetTypeDefinition().GetName(), ArrayData.GetArray().Num(), *CpuValuesString )
```

<a id="sym-363123"></a>

## FNDIArrayProxyImpl::SimCacheWriteFrame

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 872 · function

```
bool FNDIArrayProxyImpl::SimCacheWriteFrame(UNDIArraySimCacheData * CacheData,int FrameIndex,FNiagaraSystemInstance * SystemInstance) const
```

AST · строки 872–922

```
874 Объявляет — const FNiagaraSystemInstanceID InstanceID = SystemInstance->GetId();
875 Объявляет — FNDIArrayInstanceData_GameThread<TArrayType>* InstanceData = PerInstanceData_GameThread.FindRef(InstanceID);
876 Если (InstanceData == nullptr)
878   Возвращает false
883 Объявляет — FReadArrayRef ArrayData(Owner, InstanceData);
884 Если (CacheData->CpuFrameData.Num() <= FrameIndex)
886   Вызывает CacheData->CpuFrameData.AddDefaulted(FrameIndex + 1 - CacheData->CpuFrameData.Num())
888 Объявляет — FNDIArraySimCacheDataFrame& FrameData = CacheData->CpuFrameData[FrameIndex];
889 Записывает в FrameData.NumElements значение ArrayData.GetArray().Num()
890 Записывает в FrameData.DataOffset значение CacheData->FindOrAddData( MakeArrayView( reinterpret_cast<const uint8*>(ArrayData.GetArray().GetData()), ArrayData.GetArray().Num() * ArrayData.GetArray().GetTypeSize() ) )
899 Если (FNDIArrayImplHelper<TArrayType>::bSupportsGPU && Owner->IsUsedWithGPUScript())
901   Объявляет — FNiagaraGpuComputeDispatchInterface* ComputeInterface = FNiagaraGpuComputeDispatchInterface::Get(SystemInstance->GetWorld());
902   Вызывает ENQUEUE_RENDER_COMMAND(NDIArray_SimCacheWrite)( [Proxy_RT=this, InstanceID, CacheData, FrameIndex, ComputeInterface](FRHICommandListImmediate& RHICmdList) { const FNDIArrayInstanceData_RenderThread<TArrayType>* InstanceData_RT = Proxy_RT->PerInstanceData_RenderThread.Find(InstanceID); if (InstanceData_RT) { InstanceData_RT->SimCacheWriteFrame( RHICmdList, CacheData, FrameIndex, sizeof(TVMArrayType), &FNDIArrayImplHelper<TArrayType>::CopyGpuToCpuMemory ); } } )
919   Вызывает FlushRenderingCommands()
921 Возвращает true
```

<a id="sym-363124"></a>

## FNDIArrayProxyImpl::SimCacheWriteFrame::__anon35712d490502

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 904 · function

```
FNDIArrayProxyImpl::SimCacheWriteFrame::__anon35712d490502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 904–916

```
903 Захват лямбды — [Proxy_RT=this, InstanceID, CacheData, FrameIndex, ComputeInterface]
905 Объявляет — const FNDIArrayInstanceData_RenderThread<TArrayType>* InstanceData_RT = Proxy_RT->PerInstanceData_RenderThread.Find(InstanceID);
906 Если (InstanceData_RT)
908   Вызывает InstanceData_RT->SimCacheWriteFrame( RHICmdList, CacheData, FrameIndex, sizeof(TVMArrayType), &FNDIArrayImplHelper<TArrayType>::CopyGpuToCpuMemory )
```

<a id="sym-363125"></a>

## FNDIArrayProxyImpl::SimCacheReadFrame

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 924 · function

```
bool FNDIArrayProxyImpl::SimCacheReadFrame(UNDIArraySimCacheData * CacheData,int FrameIndex,FNiagaraSystemInstance * SystemInstance)
```

AST · строки 924–966

```
926 Объявляет — const FNiagaraSystemInstanceID InstanceID = SystemInstance->GetId();
927 Объявляет — FNDIArrayInstanceData_GameThread<TArrayType>* InstanceData = PerInstanceData_GameThread.FindRef(InstanceID);
928 Если (InstanceData == nullptr)
930   Возвращает false
934 Если (CacheData->CpuFrameData.IsValidIndex(FrameIndex))
936   Объявляет — FWriteArrayRef ArrayData(Owner, InstanceData);
937   Объявляет — const FNDIArraySimCacheDataFrame& FrameData = CacheData->CpuFrameData[FrameIndex];
938   Вызывает ArrayData.GetArray().SetNumUninitialized(FrameData.NumElements)
939   Если (FrameData.NumElements > 0 )
941     Вызывает check(FrameData.DataOffset != INDEX_NONE)
942     Вызывает FMemory::Memcpy(ArrayData.GetArray().GetData(), CacheData->BufferData.GetData() + FrameData.DataOffset, FrameData.NumElements * sizeof(TArrayType))
947 Если (FNDIArrayImplHelper<TArrayType>::bSupportsGPU)
949   Если (Owner->IsUsedWithGPUScript() && CacheData->GpuFrameData.IsValidIndex(FrameIndex))
951     Объявляет — FNiagaraGpuComputeDispatchInterface* ComputeInterface = FNiagaraGpuComputeDispatchInterface::Get(SystemInstance->GetWorld());
952     Вызывает ENQUEUE_RENDER_COMMAND(NDIArray_SimCacheWrite)( [Proxy_RT=this, InstanceID, CacheData, FrameIndex, ComputeInterface](FRHICommandListImmediate& RHICmdList) { if ( FNDIArrayInstanceData_RenderThread<TArrayType>* InstanceData_RT = Proxy_RT->PerInstanceData_RenderThread.Find(InstanceID) ) { const FNDIArraySimCacheDataFrame& FrameData = CacheData->GpuFrameData[FrameIndex]; TConstArrayView<TArrayType> ArrayData(reinterpret_cast<const TArrayType*>(CacheData->BufferData.GetData() + FrameData.DataOffset), FrameData.NumElements); InstanceData_RT->UpdateDataImpl(RHICmdList, ArrayData); } } )
965 Возвращает true
```

<a id="sym-363126"></a>

## FNDIArrayProxyImpl::SimCacheReadFrame::__anon35712d490602

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 954 · function

```
FNDIArrayProxyImpl::SimCacheReadFrame::__anon35712d490602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 954–961

```
953 Захват лямбды — [Proxy_RT=this, InstanceID, CacheData, FrameIndex, ComputeInterface]
955 Если ( FNDIArrayInstanceData_RenderThread<TArrayType>* InstanceData_RT = Proxy_RT->PerInstanceData_RenderThread.Find(InstanceID) )
957   Объявляет — const FNDIArraySimCacheDataFrame& FrameData = CacheData->GpuFrameData[FrameIndex];
958   Объявляет — TConstArrayView<TArrayType> ArrayData(reinterpret_cast<const TArrayType*>(CacheData->BufferData.GetData() + FrameData.DataOffset), FrameData.NumElements);
959   Вызывает InstanceData_RT->UpdateDataImpl(RHICmdList, ArrayData)
```

<a id="sym-363127"></a>

## FNDIArrayProxyImpl::SimCacheCompareElement

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 968 · function

```
bool FNDIArrayProxyImpl::SimCacheCompareElement(const uint8 * LhsData,const uint8 * RhsData,int32 Element,float Tolerance) const
```

AST · строки 968–973

```
970 Объявляет — const TArrayType* LhsArrayData = reinterpret_cast<const TArrayType*>(LhsData);
971 Объявляет — const TArrayType* RhsArrayData = reinterpret_cast<const TArrayType*>(RhsData);
972 Возвращает FNDIArrayImplHelper<TArrayType>::IsNearlyEqual(LhsArrayData[Element], RhsArrayData[Element], Tolerance)
```

<a id="sym-363128"></a>

## FNDIArrayProxyImpl::SimCacheVisualizerRead

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 975 · function

```
FString FNDIArrayProxyImpl::SimCacheVisualizerRead(const UNDIArraySimCacheData * CacheData,const FNDIArraySimCacheDataFrame & FrameData,int Element) const
```

AST · строки 975–985

```
977 Объявляет — FString OutValue;
978 Если (Element < FrameData.NumElements)
980   Объявляет — TArrayType Value;
981   Вызывает FMemory::Memcpy(&Value, CacheData->BufferData.GetData() + FrameData.DataOffset + (sizeof(TArrayType) * Element), sizeof(TArrayType))
982   Вызывает FNDIArrayImplHelper<TArrayType>::AppendValueToString(Value, OutValue)
984 Возвращает OutValue
```

<a id="sym-363129"></a>

## FNDIArrayProxyImpl::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 987 · function

```
bool FNDIArrayProxyImpl::CopyToInternal(INDIArrayProxyBase * InDestination) const
```

AST · строки 987–992

```
989 Объявляет — auto Destination = static_cast<FNDIArrayProxyImpl<TArrayType, TOwnerType>*>(InDestination);
990 Записывает в Destination->Owner->GetArrayReference() значение Owner->GetArrayReference()
991 Возвращает true
```

<a id="sym-363130"></a>

## FNDIArrayProxyImpl::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 994 · function

```
bool FNDIArrayProxyImpl::Equals(const INDIArrayProxyBase * InOther) const
```

AST · строки 994–998

```
996 Объявляет — auto Other = static_cast<const FNDIArrayProxyImpl<TArrayType, TOwnerType>*>(InOther);
997 Возвращает Other->Owner->GetArrayReference() == Owner->GetArrayReference()
```

<a id="sym-363131"></a>

## FNDIArrayProxyImpl::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 1000 · function

```
int32 FNDIArrayProxyImpl::PerInstanceDataSize() const
```

Возвращает результат sizeof с аргументами FNDIArrayInstanceData_GameThread<TArrayType>. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1000–1003

```
1002 Возвращает sizeof(FNDIArrayInstanceData_GameThread<TArrayType>)
```

<a id="sym-363132"></a>

## FNDIArrayProxyImpl::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 1005 · function

```
bool FNDIArrayProxyImpl::InitPerInstanceData(UNiagaraDataInterface * DataInterface,void * InPerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

AST · строки 1005–1039

```
1008 Вызывает CachePropertiesFromOwner()
1010 Объявляет — auto* InstanceData_GT = new(InPerInstanceData) FNDIArrayInstanceData_GameThread<TArrayType>();
1011 Записывает в InstanceData_GT->OwnerInstance значение SystemInstance
1012 Записывает в InstanceData_GT->bIsRenderDirty значение true
1014 Вызывает PerInstanceData_GameThread.Emplace(SystemInstance->GetId(), InstanceData_GT)
1016 Если ( FNDIArrayImplHelper<TArrayType>::bSupportsGPU && Owner->IsUsedWithGPUScript() )
1018   Объявляет — bool bRWGpuArray = false;
1019   Вызывает FNiagaraDataInterfaceUtilities::ForEachGpuFunction( DataInterface, SystemInstance, [&](const UNiagaraScript* Script, const FNiagaraDataInterfaceGeneratedFunction& Function) -> bool { bRWGpuArray = FNiagaraDataInterfaceArrayImplInternal::IsRWFunction(Function.DefinitionName); return !bRWGpuArray; } )
1028   Вызывает ENQUEUE_RENDER_COMMAND(FNDIArrayProxyImpl_AddProxy) ( [Proxy_RT=this, InstanceID_RT=SystemInstance->GetId(), ComputeInterface_RT=SystemInstance->GetComputeDispatchInterface(), MaxElements_RT=Owner->MaxElements, bRWGpuArray_RT = bRWGpuArray](FRHICommandListImmediate& RHICmdList) { FNDIArrayInstanceData_RenderThread<TArrayType>* InstanceData_RT = &Proxy_RT->PerInstanceData_RenderThread.Add(InstanceID_RT); InstanceData_RT->Initialize(RHICmdList, ComputeInterface_RT, MaxElements_RT, bRWGpuArray_RT); } )
1038 Возвращает true
```

<a id="sym-363133"></a>

## FNDIArrayProxyImpl::InitPerInstanceData::__anon35712d490702

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 1022 · function

```
bool FNDIArrayProxyImpl::InitPerInstanceData::__anon35712d490702(const UNiagaraScript* Script, const FNiagaraDataInterfaceGeneratedFunction& Function)
```

Лямбда AST · строки 1022–1025

```
1021 Захват лямбды — [&]
1023 Записывает в bRWGpuArray значение FNiagaraDataInterfaceArrayImplInternal::IsRWFunction(Function.DefinitionName)
1024 Возвращает !bRWGpuArray
```

<a id="sym-363134"></a>

## FNDIArrayProxyImpl::InitPerInstanceData::__anon35712d490802

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 1031 · function

```
FNDIArrayProxyImpl::InitPerInstanceData::__anon35712d490802(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1031–1034

```
1030 Захват лямбды — [Proxy_RT=this, InstanceID_RT=SystemInstance->GetId(), ComputeInterface_RT=SystemInstance->GetComputeDispatchInterface(), MaxElements_RT=Owner->MaxElements, bRWGpuArray_RT = bRWGpuArray]
1032 Объявляет — FNDIArrayInstanceData_RenderThread<TArrayType>* InstanceData_RT = &Proxy_RT->PerInstanceData_RenderThread.Add(InstanceID_RT);
1033 Вызывает InstanceData_RT->Initialize(RHICmdList, ComputeInterface_RT, MaxElements_RT, bRWGpuArray_RT)
```

<a id="sym-363135"></a>

## FNDIArrayProxyImpl::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 1041 · function

```
void FNDIArrayProxyImpl::DestroyPerInstanceData(void * InPerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

AST с фрагментами · строки 1041–1057

```
1043 Объявляет — auto* InstanceData_GT = reinterpret_cast<FNDIArrayInstanceData_GameThread<TArrayType>*>(InPerInstanceData);
1045 Если ( FNDIArrayImplHelper<TArrayType>::bSupportsGPU && Owner->IsUsedWithGPUScript() )
1047   Вызывает ENQUEUE_RENDER_COMMAND(FNDIArrayProxyImpl_RemoveProxy) ( [Proxy_RT=this, InstanceID_RT=SystemInstance->GetId()](FRHICommandListImmediate& RHICmdList) { Proxy_RT->PerInstanceData_RenderThread.Remove(InstanceID_RT); } )
1055 Вызывает PerInstanceData_GameThread.Remove(SystemInstance->GetId())
1056 Операция — InstanceData_GT->~FNDIArrayInstanceData_GameThread<TArrayType>()
```

<a id="sym-363136"></a>

## FNDIArrayProxyImpl::DestroyPerInstanceData::__anon35712d490902

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 1050 · function

```
FNDIArrayProxyImpl::DestroyPerInstanceData::__anon35712d490902(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1050–1052

```
1049 Захват лямбды — [Proxy_RT=this, InstanceID_RT=SystemInstance->GetId()]
1051 Вызывает Proxy_RT->PerInstanceData_RenderThread.Remove(InstanceID_RT)
```

<a id="sym-363137"></a>

## FNDIArrayProxyImpl::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 1059 · function

```
void FNDIArrayProxyImpl::SetShaderParameters(FShaderParameters * ShaderParameters,FNiagaraSystemInstanceID SystemInstanceID) const
```

AST · строки 1059–1074

```
1061 Объявляет — const auto* InstanceData_RT = &PerInstanceData_RenderThread.FindChecked(SystemInstanceID);
1062 Если ( InstanceData_RT->IsReadOnly() )
1064   Записывает в ShaderParameters->ArrayBufferParams.X значение InstanceData_RT->NumElements
1065   Записывает в ShaderParameters->ArrayBufferParams.Y значение FMath::Max(0, InstanceData_RT->NumElements - 1)
1066   Записывает в ShaderParameters->ArrayReadBuffer значение InstanceData_RT->ArraySRV
1068 Иначе
1070   Записывает в ShaderParameters->ArrayBufferParams.X значение (int32)InstanceData_RT->CountOffset
1071   Записывает в ShaderParameters->ArrayBufferParams.Y значение InstanceData_RT->NumElements
1072   Записывает в ShaderParameters->ArrayRWBuffer значение InstanceData_RT->ArrayUAV
```

<a id="sym-363138"></a>

## FNDIArrayProxyImpl::VMGetLength

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 1077 · function

```
void FNDIArrayProxyImpl::VMGetLength(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1077–1088

```
1079 Объявляет — VectorVM::FUserPtrHandler<FNDIArrayInstanceData_GameThread<TArrayType>> InstanceData(Context);
1080 Объявляет — FNDIOutputParam<int32> OutValue(Context);
1082 Объявляет — FReadArrayRef ArrayData(Owner, InstanceData);
1083 Объявляет — const int32 Num = ArrayData.GetArray().Num();
1084 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1086   Вызывает OutValue.SetAndAdvance(Num)
```

<a id="sym-363139"></a>

## FNDIArrayProxyImpl::VMIsValidIndex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 1090 · function

```
void FNDIArrayProxyImpl::VMIsValidIndex(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1090–1103

```
1092 Объявляет — VectorVM::FUserPtrHandler<FNDIArrayInstanceData_GameThread<TArrayType>> InstanceData(Context);
1093 Объявляет — FNDIInputParam<int32> IndexParam(Context);
1094 Объявляет — FNDIOutputParam<FNiagaraBool> OutValue(Context);
1096 Объявляет — FReadArrayRef ArrayData(Owner, InstanceData);
1097 Объявляет — const int32 Num = ArrayData.GetArray().Num();
1098 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1100   Объявляет — const int32 Index = IndexParam.GetAndAdvance();
1101   Вызывает OutValue.SetAndAdvance((Index >= 0) && (Index < Num))
```

<a id="sym-363140"></a>

## FNDIArrayProxyImpl::VMGetLastIndex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 1105 · function

```
void FNDIArrayProxyImpl::VMGetLastIndex(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1105–1116

```
1107 Объявляет — VectorVM::FUserPtrHandler<FNDIArrayInstanceData_GameThread<TArrayType>> InstanceData(Context);
1108 Объявляет — FNDIOutputParam<int32> OutValue(Context);
1110 Объявляет — FReadArrayRef ArrayData(Owner, InstanceData);
1111 Объявляет — const int32 Num = ArrayData.GetArray().Num() - 1;
1112 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1114   Вызывает OutValue.SetAndAdvance(Num)
```

<a id="sym-363141"></a>

## FNDIArrayProxyImpl::VMGetValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 1118 · function

```
void FNDIArrayProxyImpl::VMGetValue(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1118–1142

```
1120 Объявляет — VectorVM::FUserPtrHandler<FNDIArrayInstanceData_GameThread<TArrayType>> InstanceData(Context);
1121 Объявляет — FNDIInputParam<int32> IndexParam(Context);
1122 Объявляет — FNDIOutputParam<TVMArrayType> OutValue(Context);
1124 Объявляет — FReadArrayRef ArrayData(Owner, InstanceData);
1125 Объявляет — const int32 Num = ArrayData.GetArray().Num() - 1;
1126 Если (Num >= 0)
1128   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1130     Объявляет — const int32 Index = FMath::Clamp(IndexParam.GetAndAdvance(), 0, Num);
1131     Вызывает OutValue.SetAndAdvance(TVMArrayType(ArrayData.GetArray()[Index]))
1134 Иначе
1136   Объявляет — const TVMArrayType DefaultValue = FNDIArrayImplHelper<TArrayType>::GetDefaultValue();
1137   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1139     Вызывает OutValue.SetAndAdvance(DefaultValue)
```

<a id="sym-363142"></a>

## FNDIArrayProxyImpl::VMClear

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 1144 · function

```
void FNDIArrayProxyImpl::VMClear(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1144–1153

```
1146 Вызывает ensureMsgf(Context.GetNumInstances() == 1, TEXT("Setting the number of values in an array with more than one instance, which doesn't make sense"))
1147 Объявляет — VectorVM::FUserPtrHandler<FNDIArrayInstanceData_GameThread<TArrayType>> InstanceData(Context);
1149 Объявляет — FWriteArrayRef ArrayData(Owner, InstanceData);
1150 Вызывает ArrayData.GetArray().Reset()
1152 Обновляет InstanceData->bIsRenderDirty операцией |= с bShouldSyncToGpu
```

<a id="sym-363143"></a>

## FNDIArrayProxyImpl::VMResize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 1155 · function

```
void FNDIArrayProxyImpl::VMResize(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1155–1177

```
1157 Вызывает ensureMsgf(Context.GetNumInstances() == 1, TEXT("Setting the number of values in an array with more than one instance, which doesn't make sense"))
1158 Объявляет — VectorVM::FUserPtrHandler<FNDIArrayInstanceData_GameThread<TArrayType>> InstanceData(Context);
1159 Объявляет — FNDIInputParam<int32> NewNumParam(Context);
1161 Объявляет — FWriteArrayRef ArrayData(Owner, InstanceData);
1163 Объявляет — const int32 OldNum = ArrayData.GetArray().Num();
1164 Объявляет — const int32 NewNum = FMath::Min(NewNumParam.GetAndAdvance(), kSafeMaxElements);
1165 Вызывает ArrayData.GetArray().SetNumUninitialized(NewNum)
1167 Если (NewNum > OldNum)
1169   Объявляет — const TArrayType DefaultValue = TArrayType(FNDIArrayImplHelper<TArrayType>::GetDefaultValue());
1170   Цикл — for (int32 i = OldNum; i < NewNum; ++i)
1172     Записывает в ArrayData.GetArray()[i] значение DefaultValue
1176 Обновляет InstanceData->bIsRenderDirty операцией |= с bShouldSyncToGpu
```

<a id="sym-363144"></a>

## FNDIArrayProxyImpl::VMResizeAndFill

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 1179 · function

```
void FNDIArrayProxyImpl::VMResizeAndFill(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1179–1204

```
1181 Вызывает ensureMsgf(Context.GetNumInstances() == 1, TEXT("Setting the number of values in an array with more than one instance, which doesn't make sense"))
1182 Объявляет — VectorVM::FUserPtrHandler<FNDIArrayInstanceData_GameThread<TArrayType>> InstanceData(Context);
1183 Объявляет — FNDIInputParam<int32> InNewNum(Context);
1184 Объявляет — FNDIInputParam<bool> InFillNewOnly(Context);
1185 Объявляет — FNDIInputParam<TVMArrayType> InDefaultValue(Context);
1187 Объявляет — FWriteArrayRef ArrayData(Owner, InstanceData);
1189 Объявляет — const int32 OldNum = ArrayData.GetArray().Num();
1190 Объявляет — const int32 NewNum = FMath::Min(InNewNum.GetAndAdvance(), kSafeMaxElements);
1191 Вызывает ArrayData.GetArray().SetNumUninitialized(NewNum)
1193 Объявляет — const int32 FirstToFill = InFillNewOnly.GetAndAdvance() ? OldNum : 0;
1194 Если (NewNum > FirstToFill)
1196   Объявляет — const TArrayType DefaultValue = InDefaultValue.GetAndAdvance();
1197   Цикл — for (int32 i = FirstToFill; i < NewNum; ++i)
1199     Записывает в ArrayData.GetArray()[i] значение DefaultValue
1203 Обновляет InstanceData->bIsRenderDirty операцией |= с bShouldSyncToGpu
```

<a id="sym-363145"></a>

## FNDIArrayProxyImpl::VMSetValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 1206 · function

```
void FNDIArrayProxyImpl::VMSetValue(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1206–1227

```
1208 Объявляет — VectorVM::FUserPtrHandler<FNDIArrayInstanceData_GameThread<TArrayType>> InstanceData(Context);
1209 Объявляет — FNDIInputParam<FNiagaraBool> InSkipSet(Context);
1210 Объявляет — FNDIInputParam<int32> IndexParam(Context);
1211 Объявляет — FNDIInputParam<TVMArrayType> InValue(Context);
1213 Объявляет — FWriteArrayRef ArrayData(Owner, InstanceData);
1214 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1216   Объявляет — const int32 Index = IndexParam.GetAndAdvance();
1217   Объявляет — const TArrayType Value = (TArrayType)InValue.GetAndAdvance();
1218   Объявляет — const bool bSkipSet = InSkipSet.GetAndAdvance();
1220   Если (!bSkipSet && ArrayData.GetArray().IsValidIndex(Index))
1222     Записывает в ArrayData.GetArray()[Index] значение Value
1226 Обновляет InstanceData->bIsRenderDirty операцией |= с bShouldSyncToGpu
```

<a id="sym-363146"></a>

## FNDIArrayProxyImpl::VMPushValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 1229 · function

```
void FNDIArrayProxyImpl::VMPushValue(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1229–1249

```
1231 Объявляет — VectorVM::FUserPtrHandler<FNDIArrayInstanceData_GameThread<TArrayType>> InstanceData(Context);
1232 Объявляет — FNDIInputParam<FNiagaraBool> InSkipExecute(Context);
1233 Объявляет — FNDIInputParam<TVMArrayType> InValue(Context);
1235 Объявляет — const int32 MaxElements = Owner->MaxElements > 0 ? Owner->MaxElements : kSafeMaxElements;
1237 Объявляет — FWriteArrayRef ArrayData(Owner, InstanceData);
1238 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1240   Объявляет — const bool bSkipExecute = InSkipExecute.GetAndAdvance();
1241   Объявляет — const TArrayType Value = (TArrayType)InValue.GetAndAdvance();
1242   Если (!bSkipExecute && (ArrayData.GetArray().Num() < MaxElements))
1244     Вызывает ArrayData.GetArray().Emplace(Value)
1248 Обновляет InstanceData->bIsRenderDirty операцией |= с bShouldSyncToGpu
```

<a id="sym-363147"></a>

## FNDIArrayProxyImpl::VMPopValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 1251 · function

```
void FNDIArrayProxyImpl::VMPopValue(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1251–1276

```
1253 Объявляет — VectorVM::FUserPtrHandler<FNDIArrayInstanceData_GameThread<TArrayType>> InstanceData(Context);
1254 Объявляет — FNDIInputParam<FNiagaraBool> InSkipExecute(Context);
1255 Объявляет — FNDIOutputParam<TVMArrayType> OutValue(Context);
1256 Объявляет — FNDIOutputParam<FNiagaraBool> OutIsValid(Context);
1257 Объявляет — const TVMArrayType DefaultValue = FNDIArrayImplHelper<TArrayType>::GetDefaultValue();
1259 Объявляет — FWriteArrayRef ArrayData(Owner, InstanceData);
1260 Цикл — for (int32 i=0; i < Context.GetNumInstances(); ++i)
1262   Объявляет — const bool bSkipExecute = InSkipExecute.GetAndAdvance();
1263   Если (bSkipExecute || (ArrayData.GetArray().Num() == 0))
1265     Вызывает OutValue.SetAndAdvance(DefaultValue)
1266     Вызывает OutIsValid.SetAndAdvance(false)
1268   Иначе
1270     Вызывает OutValue.SetAndAdvance(TVMArrayType(ArrayData.GetArray().Pop()))
1271     Вызывает OutIsValid.SetAndAdvance(true)
1275 Обновляет InstanceData->bIsRenderDirty операцией |= с bShouldSyncToGpu
```

<a id="sym-363148"></a>

## FNDIArrayProxyImpl::VMAtomicAdd

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 1279 · function

```
TEnableIf<!T::bSupportsAtomicOps>::Type FNDIArrayProxyImpl::VMAtomicAdd(FVectorVMExternalFunctionContext & Context)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 1279–1279

```
1279 Вызывает check(false)
```

<a id="sym-363149"></a>

## FNDIArrayProxyImpl::VMAtomicMin

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 1281 · function

```
TEnableIf<!T::bSupportsAtomicOps>::Type FNDIArrayProxyImpl::VMAtomicMin(FVectorVMExternalFunctionContext & Context)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 1281–1281

```
1281 Вызывает check(false)
```

<a id="sym-363150"></a>

## FNDIArrayProxyImpl::VMAtomicMax

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 1283 · function

```
TEnableIf<!T::bSupportsAtomicOps>::Type FNDIArrayProxyImpl::VMAtomicMax(FVectorVMExternalFunctionContext & Context)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 1283–1283

```
1283 Вызывает check(false)
```

<a id="sym-363151"></a>

## FNDIArrayProxyImpl::VMAtomicAdd

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 1286 · function

```
TEnableIf<T::bSupportsAtomicOps>::Type FNDIArrayProxyImpl::VMAtomicAdd(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1286–1318

```
1288 Объявляет — VectorVM::FUserPtrHandler<FNDIArrayInstanceData_GameThread<TArrayType>> InstanceData(Context);
1289 Объявляет — FNDIInputParam<FNiagaraBool> InSkipOp(Context);
1290 Объявляет — FNDIInputParam<int32> InIndex(Context);
1291 Объявляет — FNDIInputParam<TVMArrayType> InValue(Context);
1292 Объявляет — FNDIOutputParam<TVMArrayType> OutPrevValue(Context);
1293 Объявляет — FNDIOutputParam<TVMArrayType> OutCurrValue(Context);
1295 Объявляет — const TVMArrayType DefaultValue = FNDIArrayImplHelper<TArrayType>::GetDefaultValue();
1298 Объявляет — FWriteArrayRef ArrayData(Owner, InstanceData);
1299 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1301   Объявляет — const bool bSkipExecute = InSkipOp.GetAndAdvance();
1302   Объявляет — const int32 Index = InIndex.GetAndAdvance();
1303   Объявляет — const TVMArrayType Value = InValue.GetAndAdvance();
1304   Если (!bSkipExecute && ArrayData.GetArray().IsValidIndex(Index))
1306     Объявляет — TVMArrayType PreviousValue = FNDIArrayImplHelper<TArrayType>::AtomicAdd(&ArrayData.GetArray().GetData()[Index], Value);
1307     Вызывает OutPrevValue.SetAndAdvance(PreviousValue)
1308     Вызывает OutCurrValue.SetAndAdvance(PreviousValue + Value)
1310   Иначе
1312     Вызывает OutPrevValue.SetAndAdvance(DefaultValue)
1313     Вызывает OutCurrValue.SetAndAdvance(DefaultValue)
1317 Обновляет InstanceData->bIsRenderDirty операцией |= с bShouldSyncToGpu
```

<a id="sym-363152"></a>

## FNDIArrayProxyImpl::VMAtomicMin

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 1321 · function

```
TEnableIf<T::bSupportsAtomicOps>::Type FNDIArrayProxyImpl::VMAtomicMin(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1321–1353

```
1323 Объявляет — VectorVM::FUserPtrHandler<FNDIArrayInstanceData_GameThread<TArrayType>> InstanceData(Context);
1324 Объявляет — FNDIInputParam<FNiagaraBool> InSkipOp(Context);
1325 Объявляет — FNDIInputParam<int32> InIndex(Context);
1326 Объявляет — FNDIInputParam<TVMArrayType> InValue(Context);
1327 Объявляет — FNDIOutputParam<TVMArrayType> OutPrevValue(Context);
1328 Объявляет — FNDIOutputParam<TVMArrayType> OutCurrValue(Context);
1330 Объявляет — const TVMArrayType DefaultValue = FNDIArrayImplHelper<TArrayType>::GetDefaultValue();
1333 Объявляет — FWriteArrayRef ArrayData(Owner, InstanceData);
1334 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1336   Объявляет — const bool bSkipExecute = InSkipOp.GetAndAdvance();
1337   Объявляет — const int32 Index = InIndex.GetAndAdvance();
1338   Объявляет — const TVMArrayType Value = InValue.GetAndAdvance();
1339   Если (!bSkipExecute && ArrayData.GetArray().IsValidIndex(Index))
1341     Объявляет — TVMArrayType PreviousValue = FNDIArrayImplHelper<TArrayType>::AtomicMin(&ArrayData.GetArray().GetData()[Index], Value);
1342     Вызывает OutPrevValue.SetAndAdvance(PreviousValue)
1343     Вызывает OutCurrValue.SetAndAdvance(FMath::Min(PreviousValue, Value))
1345   Иначе
1347     Вызывает OutPrevValue.SetAndAdvance(DefaultValue)
1348     Вызывает OutCurrValue.SetAndAdvance(DefaultValue)
1352 Обновляет InstanceData->bIsRenderDirty операцией |= с bShouldSyncToGpu
```

<a id="sym-363153"></a>

## FNDIArrayProxyImpl::VMAtomicMax

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 1356 · function

```
TEnableIf<T::bSupportsAtomicOps>::Type FNDIArrayProxyImpl::VMAtomicMax(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1356–1388

```
1358 Объявляет — VectorVM::FUserPtrHandler<FNDIArrayInstanceData_GameThread<TArrayType>> InstanceData(Context);
1359 Объявляет — FNDIInputParam<FNiagaraBool> InSkipOp(Context);
1360 Объявляет — FNDIInputParam<int32> InIndex(Context);
1361 Объявляет — FNDIInputParam<TVMArrayType> InValue(Context);
1362 Объявляет — FNDIOutputParam<TVMArrayType> OutPrevValue(Context);
1363 Объявляет — FNDIOutputParam<TVMArrayType> OutCurrValue(Context);
1365 Объявляет — const TVMArrayType DefaultValue = FNDIArrayImplHelper<TArrayType>::GetDefaultValue();
1368 Объявляет — FWriteArrayRef ArrayData(Owner, InstanceData);
1369 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1371   Объявляет — const bool bSkipExecute = InSkipOp.GetAndAdvance();
1372   Объявляет — const int32 Index = InIndex.GetAndAdvance();
1373   Объявляет — const TVMArrayType Value = InValue.GetAndAdvance();
1374   Если (!bSkipExecute && ArrayData.GetArray().IsValidIndex(Index))
1376     Объявляет — TVMArrayType PreviousValue = FNDIArrayImplHelper<TArrayType>::AtomicMax(&ArrayData.GetArray().GetData()[Index], Value);
1377     Вызывает OutPrevValue.SetAndAdvance(PreviousValue)
1378     Вызывает OutCurrValue.SetAndAdvance(FMath::Max(PreviousValue, Value))
1380   Иначе
1382     Вызывает OutPrevValue.SetAndAdvance(DefaultValue)
1383     Вызывает OutCurrValue.SetAndAdvance(DefaultValue)
1387 Обновляет InstanceData->bIsRenderDirty операцией |= с bShouldSyncToGpu
```

<a id="sym-363154"></a>

## FNDIArrayProxyImpl::GetPerInstanceData_GameThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceArrayImpl.h, строка 1390 · function

```
const FNDIArrayInstanceData_GameThread<TArrayType> * FNDIArrayProxyImpl::GetPerInstanceData_GameThread(FNiagaraSystemInstanceID SystemInstanceID) const
```

Возвращает результат PerInstanceData_GameThread.FindRef с аргументами SystemInstanceID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1390–1393

```
1392 Возвращает PerInstanceData_GameThread.FindRef(SystemInstanceID)
```

<a id="sym-363155"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAsyncGpuTrace.h, строка 34 · prototype

```
void UNiagaraDataInterfaceAsyncGpuTrace::PostInitProperties()
```

[Разбор связанной реализации](symbols-0368.md#sym-367652)

Комментарий исходника

```
UObject Interface
```

<a id="sym-363156"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::PostLoad

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAsyncGpuTrace.h, строка 35 · prototype

```
void UNiagaraDataInterfaceAsyncGpuTrace::PostLoad()
```

[Разбор связанной реализации](symbols-0368.md#sym-367653)

<a id="sym-363157"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAsyncGpuTrace.h, строка 38 · prototype

```
void UNiagaraDataInterfaceAsyncGpuTrace::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0368.md#sym-367668)

<a id="sym-363158"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::GetFeedback

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAsyncGpuTrace.h, строка 39 · prototype

```
void UNiagaraDataInterfaceAsyncGpuTrace::GetFeedback(UNiagaraSystem * InAsset,UNiagaraComponent * InComponent,TArray<FNiagaraDataInterfaceError> & OutErrors,TArray<FNiagaraDataInterfaceFeedback> & OutWarnings,TArray<FNiagaraDataInterfaceFeedback> & OutInfo)
```

[Разбор связанной реализации](symbols-0368.md#sym-367669)

<a id="sym-363159"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAsyncGpuTrace.h, строка 43 · prototype

```
int32 UNiagaraDataInterfaceAsyncGpuTrace::PerInstanceDataSize() const
```

[Разбор связанной реализации](symbols-0368.md#sym-367646)

<a id="sym-363160"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAsyncGpuTrace.h, строка 44 · prototype

```
bool UNiagaraDataInterfaceAsyncGpuTrace::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * InSystemInstance)
```

[Разбор связанной реализации](symbols-0368.md#sym-367647)

<a id="sym-363161"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAsyncGpuTrace.h, строка 45 · prototype

```
void UNiagaraDataInterfaceAsyncGpuTrace::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * InSystemInstance)
```

[Разбор связанной реализации](symbols-0368.md#sym-367650)

<a id="sym-363162"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAsyncGpuTrace.h, строка 47 · function

```
bool UNiagaraDataInterfaceAsyncGpuTrace::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Результат определяет оператор == для левого операнда Target и правого операнда ENiagaraSimTarget::GPUComputeSim.

AST · строки 47–47

```
47 Возвращает Target == ENiagaraSimTarget::GPUComputeSim
```

<a id="sym-363163"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::RequiresGlobalDistanceField

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAsyncGpuTrace.h, строка 48 · prototype

```
bool UNiagaraDataInterfaceAsyncGpuTrace::RequiresGlobalDistanceField() const
```

[Разбор связанной реализации](symbols-0368.md#sym-367655)

<a id="sym-363164"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::RequiresRayTracingScene

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAsyncGpuTrace.h, строка 49 · prototype

```
bool UNiagaraDataInterfaceAsyncGpuTrace::RequiresRayTracingScene() const
```

[Разбор связанной реализации](symbols-0368.md#sym-367656)

<a id="sym-363165"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAsyncGpuTrace.h, строка 52 · prototype

```
bool UNiagaraDataInterfaceAsyncGpuTrace::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367661)

<a id="sym-363166"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::GetCommonHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAsyncGpuTrace.h, строка 53 · prototype

```
void UNiagaraDataInterfaceAsyncGpuTrace::GetCommonHLSL(FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0368.md#sym-367660)

<a id="sym-363167"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAsyncGpuTrace.h, строка 54 · prototype

```
void UNiagaraDataInterfaceAsyncGpuTrace::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0368.md#sym-367659)

<a id="sym-363168"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAsyncGpuTrace.h, строка 55 · prototype

```
bool UNiagaraDataInterfaceAsyncGpuTrace::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0368.md#sym-367657)

<a id="sym-363169"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::UpgradeFunctionCall

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAsyncGpuTrace.h, строка 56 · prototype

```
bool UNiagaraDataInterfaceAsyncGpuTrace::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

[Разбор связанной реализации](symbols-0368.md#sym-367658)

<a id="sym-363170"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAsyncGpuTrace.h, строка 58 · prototype

```
void UNiagaraDataInterfaceAsyncGpuTrace::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367662)

<a id="sym-363171"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAsyncGpuTrace.h, строка 59 · prototype

```
void UNiagaraDataInterfaceAsyncGpuTrace::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367663)

<a id="sym-363172"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAsyncGpuTrace.h, строка 62 · prototype

```
bool UNiagaraDataInterfaceAsyncGpuTrace::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367664)

<a id="sym-363173"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAsyncGpuTrace.h, строка 66 · prototype

```
void UNiagaraDataInterfaceAsyncGpuTrace::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367654)

<a id="sym-363174"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAsyncGpuTrace.h, строка 69 · prototype

```
bool UNiagaraDataInterfaceAsyncGpuTrace::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367665)

<a id="sym-363175"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::PushToRenderThreadImpl

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAsyncGpuTrace.h, строка 70 · prototype

```
void UNiagaraDataInterfaceAsyncGpuTrace::PushToRenderThreadImpl()
```

[Разбор связанной реализации](symbols-0368.md#sym-367666)

<a id="sym-363176"></a>

## UNiagaraDataInterfaceAudioOscilloscope::SampleAudio

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioOscilloscope.h, строка 30 · prototype

```
void UNiagaraDataInterfaceAudioOscilloscope::SampleAudio(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370601)

Комментарий исходника

```
VM function overrides:
```

<a id="sym-363177"></a>

## UNiagaraDataInterfaceAudioOscilloscope::GetNumChannels

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioOscilloscope.h, строка 31 · prototype

```
void UNiagaraDataInterfaceAudioOscilloscope::GetNumChannels(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370602)

<a id="sym-363178"></a>

## UNiagaraDataInterfaceAudioOscilloscope::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioOscilloscope.h, строка 33 · prototype

```
void UNiagaraDataInterfaceAudioOscilloscope::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0371.md#sym-370606)

<a id="sym-363179"></a>

## UNiagaraDataInterfaceAudioOscilloscope::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioOscilloscope.h, строка 35 · function

```
bool UNiagaraDataInterfaceAudioOscilloscope::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–38

```
37 Возвращает true
```

<a id="sym-363180"></a>

## UNiagaraDataInterfaceAudioOscilloscope::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioOscilloscope.h, строка 41 · prototype

```
bool UNiagaraDataInterfaceAudioOscilloscope::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370607)

<a id="sym-363181"></a>

## UNiagaraDataInterfaceAudioOscilloscope::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioOscilloscope.h, строка 42 · prototype

```
bool UNiagaraDataInterfaceAudioOscilloscope::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0371.md#sym-370608)

<a id="sym-363182"></a>

## UNiagaraDataInterfaceAudioOscilloscope::GetCommonHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioOscilloscope.h, строка 43 · prototype

```
void UNiagaraDataInterfaceAudioOscilloscope::GetCommonHLSL(FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0371.md#sym-370609)

<a id="sym-363183"></a>

## UNiagaraDataInterfaceAudioOscilloscope::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioOscilloscope.h, строка 44 · prototype

```
void UNiagaraDataInterfaceAudioOscilloscope::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0371.md#sym-370610)

<a id="sym-363184"></a>

## UNiagaraDataInterfaceAudioOscilloscope::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioOscilloscope.h, строка 46 · prototype

```
void UNiagaraDataInterfaceAudioOscilloscope::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370611)

<a id="sym-363185"></a>

## UNiagaraDataInterfaceAudioOscilloscope::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioOscilloscope.h, строка 47 · prototype

```
void UNiagaraDataInterfaceAudioOscilloscope::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370612)

<a id="sym-363186"></a>

## UNiagaraDataInterfaceAudioOscilloscope::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioOscilloscope.h, строка 49 · prototype

```
bool UNiagaraDataInterfaceAudioOscilloscope::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370613)

<a id="sym-363187"></a>

## UNiagaraDataInterfaceAudioOscilloscope::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioOscilloscope.h, строка 50 · prototype

```
void UNiagaraDataInterfaceAudioOscilloscope::PostInitProperties()
```

[Разбор связанной реализации](symbols-0371.md#sym-370614)

<a id="sym-363188"></a>

## UNiagaraDataInterfaceAudioOscilloscope::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioOscilloscope.h, строка 52 · prototype

```
bool UNiagaraDataInterfaceAudioOscilloscope::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0371.md#sym-370616)

<a id="sym-363189"></a>

## UNiagaraDataInterfaceAudioOscilloscope::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioOscilloscope.h, строка 53 · prototype

```
void UNiagaraDataInterfaceAudioOscilloscope::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0371.md#sym-370617)

<a id="sym-363190"></a>

## UNiagaraDataInterfaceAudioOscilloscope::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioOscilloscope.h, строка 54 · prototype

```
bool UNiagaraDataInterfaceAudioOscilloscope::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0371.md#sym-370615)

<a id="sym-363191"></a>

## UNiagaraDataInterfaceAudioOscilloscope::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioOscilloscope.h, строка 55 · prototype

```
int32 UNiagaraDataInterfaceAudioOscilloscope::PerInstanceDataSize() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370618)

<a id="sym-363192"></a>

## UNiagaraDataInterfaceAudioOscilloscope::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioOscilloscope.h, строка 56 · prototype

```
void UNiagaraDataInterfaceAudioOscilloscope::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

[Разбор связанной реализации](symbols-0371.md#sym-370619)

<a id="sym-363193"></a>

## UNiagaraDataInterfaceAudioOscilloscope::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioOscilloscope.h, строка 57 · function

```
bool UNiagaraDataInterfaceAudioOscilloscope::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–57

```
57 Возвращает true
```

<a id="sym-363194"></a>

## UNiagaraDataInterfaceAudioOscilloscope::HasTickGroupPrereqs

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioOscilloscope.h, строка 58 · function

```
bool UNiagaraDataInterfaceAudioOscilloscope::HasTickGroupPrereqs() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 58–58

```
58 Возвращает true
```

<a id="sym-363195"></a>

## UNiagaraDataInterfaceAudioOscilloscope::CalculateTickGroup

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioOscilloscope.h, строка 59 · prototype

```
ETickingGroup UNiagaraDataInterfaceAudioOscilloscope::CalculateTickGroup(const void * PerInstanceData) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370620)

<a id="sym-363196"></a>

## UNiagaraDataInterfaceAudioOscilloscope::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioOscilloscope.h, строка 63 · prototype

```
void UNiagaraDataInterfaceAudioOscilloscope::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370603)

<a id="sym-363197"></a>

## UNiagaraDataInterfaceAudioOscilloscope::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioOscilloscope.h, строка 66 · prototype

```
bool UNiagaraDataInterfaceAudioOscilloscope::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370621)

<a id="sym-363198"></a>

## UNiagaraDataInterfaceAudioPlayerSettings::UNiagaraDataInterfaceAudioPlayerSettings

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioPlayer.h, строка 46 · prototype

```
UNiagaraDataInterfaceAudioPlayerSettings::UNiagaraDataInterfaceAudioPlayerSettings()
```

[Разбор связанной реализации](symbols-0371.md#sym-370623)

<a id="sym-363199"></a>

## UNiagaraDataInterfaceAudioPlayer::UpgradeFunctionCall

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioPlayer.h, строка 142 · prototype

```
bool UNiagaraDataInterfaceAudioPlayer::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

[Разбор связанной реализации](symbols-0371.md#sym-370624)

<a id="sym-363200"></a>

## UNiagaraDataInterfaceAudioPlayer::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioPlayer.h, строка 146 · prototype

```
void UNiagaraDataInterfaceAudioPlayer::PostInitProperties()
```

[Разбор связанной реализации](symbols-0371.md#sym-370625)

Комментарий исходника

```
UObject Interface
```

<a id="sym-363201"></a>

## UNiagaraDataInterfaceAudioPlayer::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioPlayer.h, строка 150 · prototype

```
void UNiagaraDataInterfaceAudioPlayer::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0371.md#sym-370646)

Комментарий исходника

```
UNiagaraDataInterface Interface
```

<a id="sym-363202"></a>

## UNiagaraDataInterfaceAudioPlayer::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioPlayer.h, строка 151 · prototype

```
bool UNiagaraDataInterfaceAudioPlayer::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0371.md#sym-370626)

<a id="sym-363203"></a>

## UNiagaraDataInterfaceAudioPlayer::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioPlayer.h, строка 152 · prototype

```
void UNiagaraDataInterfaceAudioPlayer::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0371.md#sym-370627)

<a id="sym-363204"></a>

## UNiagaraDataInterfaceAudioPlayer::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioPlayer.h, строка 153 · function

```
int32 UNiagaraDataInterfaceAudioPlayer::PerInstanceDataSize() const
```

Возвращает результат sizeof с аргументами FAudioPlayerInterface_InstanceData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает sizeof(FAudioPlayerInterface_InstanceData)
```

<a id="sym-363205"></a>

## UNiagaraDataInterfaceAudioPlayer::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioPlayer.h, строка 154 · prototype

```
bool UNiagaraDataInterfaceAudioPlayer::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0371.md#sym-370628)

<a id="sym-363206"></a>

## UNiagaraDataInterfaceAudioPlayer::PerInstanceTickPostSimulate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioPlayer.h, строка 155 · prototype

```
bool UNiagaraDataInterfaceAudioPlayer::PerInstanceTickPostSimulate(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0371.md#sym-370630)

<a id="sym-363207"></a>

## UNiagaraDataInterfaceAudioPlayer::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioPlayer.h, строка 156 · prototype

```
bool UNiagaraDataInterfaceAudioPlayer::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370631)

<a id="sym-363208"></a>

## UNiagaraDataInterfaceAudioPlayer::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioPlayer.h, строка 157 · function

```
bool UNiagaraDataInterfaceAudioPlayer::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Результат определяет оператор == для левого операнда Target и правого операнда ENiagaraSimTarget::CPUSim.

AST · строки 157–157

```
157 Возвращает Target == ENiagaraSimTarget::CPUSim
```

<a id="sym-363209"></a>

## UNiagaraDataInterfaceAudioPlayer::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioPlayer.h, строка 159 · function

```
bool UNiagaraDataInterfaceAudioPlayer::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 159–159

```
159 Возвращает true
```

<a id="sym-363210"></a>

## UNiagaraDataInterfaceAudioPlayer::HasPostSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioPlayer.h, строка 160 · function

```
bool UNiagaraDataInterfaceAudioPlayer::HasPostSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 160–160

```
160 Возвращает true
```

<a id="sym-363211"></a>

## UNiagaraDataInterfaceAudioPlayer::PostSimulateCanOverlapFrames

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioPlayer.h, строка 161 · function

```
bool UNiagaraDataInterfaceAudioPlayer::PostSimulateCanOverlapFrames() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 161–161

```
161 Возвращает false
```

<a id="sym-363212"></a>

## UNiagaraDataInterfaceAudioPlayer::PlayOneShotAudio

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioPlayer.h, строка 164 · prototype

```
void UNiagaraDataInterfaceAudioPlayer::PlayOneShotAudio(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370666)

<a id="sym-363213"></a>

## UNiagaraDataInterfaceAudioPlayer::PlayPersistentAudio

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioPlayer.h, строка 165 · prototype

```
void UNiagaraDataInterfaceAudioPlayer::PlayPersistentAudio(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370667)

<a id="sym-363214"></a>

## UNiagaraDataInterfaceAudioPlayer::SetParameterBool

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioPlayer.h, строка 166 · prototype

```
void UNiagaraDataInterfaceAudioPlayer::SetParameterBool(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370647)

<a id="sym-363215"></a>

## UNiagaraDataInterfaceAudioPlayer::SetParameterInteger

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioPlayer.h, строка 167 · prototype

```
void UNiagaraDataInterfaceAudioPlayer::SetParameterInteger(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370649)

<a id="sym-363216"></a>

## UNiagaraDataInterfaceAudioPlayer::SetParameterFloat

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioPlayer.h, строка 168 · prototype

```
void UNiagaraDataInterfaceAudioPlayer::SetParameterFloat(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370651)

<a id="sym-363217"></a>

## UNiagaraDataInterfaceAudioPlayer::SetInitialParameterBool

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioPlayer.h, строка 169 · prototype

```
void UNiagaraDataInterfaceAudioPlayer::SetInitialParameterBool(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370653)

<a id="sym-363218"></a>

## UNiagaraDataInterfaceAudioPlayer::SetInitialParameterInteger

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioPlayer.h, строка 170 · prototype

```
void UNiagaraDataInterfaceAudioPlayer::SetInitialParameterInteger(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370654)

<a id="sym-363219"></a>

## UNiagaraDataInterfaceAudioPlayer::SetInitialParameterFloat

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioPlayer.h, строка 171 · prototype

```
void UNiagaraDataInterfaceAudioPlayer::SetInitialParameterFloat(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370655)

<a id="sym-363220"></a>

## UNiagaraDataInterfaceAudioPlayer::UpdateVolume

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioPlayer.h, строка 172 · prototype

```
void UNiagaraDataInterfaceAudioPlayer::UpdateVolume(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370656)

<a id="sym-363221"></a>

## UNiagaraDataInterfaceAudioPlayer::UpdatePitch

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioPlayer.h, строка 173 · prototype

```
void UNiagaraDataInterfaceAudioPlayer::UpdatePitch(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370658)

<a id="sym-363222"></a>

## UNiagaraDataInterfaceAudioPlayer::UpdateLocation

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioPlayer.h, строка 174 · prototype

```
void UNiagaraDataInterfaceAudioPlayer::UpdateLocation(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370660)

<a id="sym-363223"></a>

## UNiagaraDataInterfaceAudioPlayer::UpdateRotation

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioPlayer.h, строка 175 · prototype

```
void UNiagaraDataInterfaceAudioPlayer::UpdateRotation(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370662)

<a id="sym-363224"></a>

## UNiagaraDataInterfaceAudioPlayer::SetPausedState

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioPlayer.h, строка 176 · prototype

```
void UNiagaraDataInterfaceAudioPlayer::SetPausedState(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370664)

<a id="sym-363225"></a>

## UNiagaraDataInterfaceAudioPlayer::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioPlayer.h, строка 180 · prototype

```
void UNiagaraDataInterfaceAudioPlayer::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370632)

<a id="sym-363226"></a>

## UNiagaraDataInterfaceAudioPlayer::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioPlayer.h, строка 183 · prototype

```
bool UNiagaraDataInterfaceAudioPlayer::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370670)

<a id="sym-363227"></a>

## UNiagaraDataInterfaceAudioSpectrum::GetSpectrumValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioSpectrum.h, строка 39 · prototype

```
void UNiagaraDataInterfaceAudioSpectrum::GetSpectrumValue(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370679)

Комментарий исходника

```
VM function overrides:
```

<a id="sym-363228"></a>

## UNiagaraDataInterfaceAudioSpectrum::GetNumChannels

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioSpectrum.h, строка 40 · prototype

```
void UNiagaraDataInterfaceAudioSpectrum::GetNumChannels(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370680)

<a id="sym-363229"></a>

## UNiagaraDataInterfaceAudioSpectrum::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioSpectrum.h, строка 42 · prototype

```
void UNiagaraDataInterfaceAudioSpectrum::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0371.md#sym-370684)

<a id="sym-363230"></a>

## UNiagaraDataInterfaceAudioSpectrum::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioSpectrum.h, строка 44 · function

```
bool UNiagaraDataInterfaceAudioSpectrum::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–47

```
46 Возвращает true
```

<a id="sym-363231"></a>

## UNiagaraDataInterfaceAudioSpectrum::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioSpectrum.h, строка 50 · prototype

```
bool UNiagaraDataInterfaceAudioSpectrum::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370685)

<a id="sym-363232"></a>

## UNiagaraDataInterfaceAudioSpectrum::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioSpectrum.h, строка 51 · prototype

```
bool UNiagaraDataInterfaceAudioSpectrum::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0371.md#sym-370686)

<a id="sym-363233"></a>

## UNiagaraDataInterfaceAudioSpectrum::GetCommonHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioSpectrum.h, строка 52 · prototype

```
void UNiagaraDataInterfaceAudioSpectrum::GetCommonHLSL(FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0371.md#sym-370687)

<a id="sym-363234"></a>

## UNiagaraDataInterfaceAudioSpectrum::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioSpectrum.h, строка 53 · prototype

```
void UNiagaraDataInterfaceAudioSpectrum::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0371.md#sym-370688)

<a id="sym-363235"></a>

## UNiagaraDataInterfaceAudioSpectrum::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioSpectrum.h, строка 55 · prototype

```
void UNiagaraDataInterfaceAudioSpectrum::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370689)

<a id="sym-363236"></a>

## UNiagaraDataInterfaceAudioSpectrum::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioSpectrum.h, строка 56 · prototype

```
void UNiagaraDataInterfaceAudioSpectrum::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370690)

<a id="sym-363237"></a>

## UNiagaraDataInterfaceAudioSpectrum::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioSpectrum.h, строка 58 · prototype

```
bool UNiagaraDataInterfaceAudioSpectrum::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370691)

<a id="sym-363238"></a>

## UNiagaraDataInterfaceAudioSpectrum::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioSpectrum.h, строка 59 · prototype

```
void UNiagaraDataInterfaceAudioSpectrum::PostInitProperties()
```

[Разбор связанной реализации](symbols-0371.md#sym-370692)

<a id="sym-363239"></a>

## UNiagaraDataInterfaceAudioSpectrum::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioSpectrum.h, строка 61 · prototype

```
bool UNiagaraDataInterfaceAudioSpectrum::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0371.md#sym-370694)

<a id="sym-363240"></a>

## UNiagaraDataInterfaceAudioSpectrum::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioSpectrum.h, строка 62 · prototype

```
void UNiagaraDataInterfaceAudioSpectrum::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0371.md#sym-370695)

<a id="sym-363241"></a>

## UNiagaraDataInterfaceAudioSpectrum::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioSpectrum.h, строка 63 · prototype

```
bool UNiagaraDataInterfaceAudioSpectrum::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0371.md#sym-370693)

<a id="sym-363242"></a>

## UNiagaraDataInterfaceAudioSpectrum::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioSpectrum.h, строка 64 · prototype

```
int32 UNiagaraDataInterfaceAudioSpectrum::PerInstanceDataSize() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370696)

<a id="sym-363243"></a>

## UNiagaraDataInterfaceAudioSpectrum::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioSpectrum.h, строка 65 · prototype

```
void UNiagaraDataInterfaceAudioSpectrum::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

[Разбор связанной реализации](symbols-0371.md#sym-370697)

<a id="sym-363244"></a>

## UNiagaraDataInterfaceAudioSpectrum::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioSpectrum.h, строка 66 · function

```
bool UNiagaraDataInterfaceAudioSpectrum::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–66

```
66 Возвращает true
```

<a id="sym-363245"></a>

## UNiagaraDataInterfaceAudioSpectrum::HasTickGroupPrereqs

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioSpectrum.h, строка 67 · function

```
bool UNiagaraDataInterfaceAudioSpectrum::HasTickGroupPrereqs() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 67–67

```
67 Возвращает true
```

<a id="sym-363246"></a>

## UNiagaraDataInterfaceAudioSpectrum::CalculateTickGroup

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioSpectrum.h, строка 68 · prototype

```
ETickingGroup UNiagaraDataInterfaceAudioSpectrum::CalculateTickGroup(const void * PerInstanceData) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370698)

<a id="sym-363247"></a>

## UNiagaraDataInterfaceAudioSpectrum::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioSpectrum.h, строка 72 · prototype

```
void UNiagaraDataInterfaceAudioSpectrum::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370681)

<a id="sym-363248"></a>

## UNiagaraDataInterfaceAudioSpectrum::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceAudioSpectrum.h, строка 75 · prototype

```
bool UNiagaraDataInterfaceAudioSpectrum::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370699)

<a id="sym-363249"></a>

## UNiagaraDataInterfaceCamera::SHADER_PARAMETER

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCamera.h, строка 37 · prototype

```
FShaderParameters, UNiagaraDataInterfaceCamera::SHADER_PARAMETER(int32,SplitscreenMode)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-363250"></a>

## UNiagaraDataInterfaceCamera::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCamera.h, строка 52 · prototype

```
void UNiagaraDataInterfaceCamera::PostInitProperties()
```

[Разбор связанной реализации](symbols-0371.md#sym-370704)

Комментарий исходника

```
UObject Interface
```

<a id="sym-363251"></a>

## UNiagaraDataInterfaceCamera::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCamera.h, строка 56 · prototype

```
void UNiagaraDataInterfaceCamera::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0371.md#sym-370723)

Комментарий исходника

```
UNiagaraDataInterface Interface
```

<a id="sym-363252"></a>

## UNiagaraDataInterfaceCamera::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCamera.h, строка 57 · prototype

```
bool UNiagaraDataInterfaceCamera::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0371.md#sym-370705)

<a id="sym-363253"></a>

## UNiagaraDataInterfaceCamera::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCamera.h, строка 58 · prototype

```
void UNiagaraDataInterfaceCamera::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0371.md#sym-370706)

<a id="sym-363254"></a>

## UNiagaraDataInterfaceCamera::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCamera.h, строка 59 · function

```
int32 UNiagaraDataInterfaceCamera::PerInstanceDataSize() const
```

Возвращает результат sizeof с аргументами FCameraDataInterface_InstanceData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает sizeof(FCameraDataInterface_InstanceData)
```

<a id="sym-363255"></a>

## UNiagaraDataInterfaceCamera::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCamera.h, строка 60 · prototype

```
bool UNiagaraDataInterfaceCamera::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0371.md#sym-370708)

<a id="sym-363256"></a>

## UNiagaraDataInterfaceCamera::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCamera.h, строка 61 · prototype

```
void UNiagaraDataInterfaceCamera::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

[Разбор связанной реализации](symbols-0371.md#sym-370710)

<a id="sym-363257"></a>

## UNiagaraDataInterfaceCamera::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCamera.h, строка 63 · prototype

```
bool UNiagaraDataInterfaceCamera::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370714)

<a id="sym-363258"></a>

## UNiagaraDataInterfaceCamera::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCamera.h, строка 64 · prototype

```
bool UNiagaraDataInterfaceCamera::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0371.md#sym-370712)

<a id="sym-363259"></a>

## UNiagaraDataInterfaceCamera::UpgradeFunctionCall

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCamera.h, строка 65 · prototype

```
bool UNiagaraDataInterfaceCamera::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

[Разбор связанной реализации](symbols-0371.md#sym-370713)

<a id="sym-363260"></a>

## UNiagaraDataInterfaceCamera::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCamera.h, строка 66 · prototype

```
void UNiagaraDataInterfaceCamera::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0371.md#sym-370715)

<a id="sym-363261"></a>

## UNiagaraDataInterfaceCamera::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCamera.h, строка 68 · prototype

```
void UNiagaraDataInterfaceCamera::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370716)

<a id="sym-363262"></a>

## UNiagaraDataInterfaceCamera::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCamera.h, строка 69 · prototype

```
void UNiagaraDataInterfaceCamera::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370717)

<a id="sym-363263"></a>

## UNiagaraDataInterfaceCamera::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCamera.h, строка 70 · function

```
bool UNiagaraDataInterfaceCamera::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–70

```
70 Возвращает true
```

<a id="sym-363264"></a>

## UNiagaraDataInterfaceCamera::HasTickGroupPrereqs

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCamera.h, строка 71 · function

```
bool UNiagaraDataInterfaceCamera::HasTickGroupPrereqs() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–71

```
71 Возвращает true
```

<a id="sym-363265"></a>

## UNiagaraDataInterfaceCamera::CalculateTickGroup

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCamera.h, строка 72 · prototype

```
ETickingGroup UNiagaraDataInterfaceCamera::CalculateTickGroup(const void * PerInstanceData) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370729)

<a id="sym-363266"></a>

## UNiagaraDataInterfaceCamera::RequiresEarlyViewData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCamera.h, строка 73 · function

```
bool UNiagaraDataInterfaceCamera::RequiresEarlyViewData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 73–73

```
73 Возвращает true
```

<a id="sym-363267"></a>

## UNiagaraDataInterfaceCamera::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCamera.h, строка 74 · prototype

```
bool UNiagaraDataInterfaceCamera::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370732)

<a id="sym-363268"></a>

## UNiagaraDataInterfaceCamera::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCamera.h, строка 75 · function

```
bool UNiagaraDataInterfaceCamera::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 75–75

```
75 Возвращает true
```

<a id="sym-363269"></a>

## UNiagaraDataInterfaceCamera::GetFeedback

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCamera.h, строка 77 · prototype

```
void UNiagaraDataInterfaceCamera::GetFeedback(UNiagaraSystem * Asset,UNiagaraComponent * Component,TArray<FNiagaraDataInterfaceError> & OutErrors,TArray<FNiagaraDataInterfaceFeedback> & Warnings,TArray<FNiagaraDataInterfaceFeedback> & Info)
```

[Разбор связанной реализации](symbols-0371.md#sym-370730)

<a id="sym-363270"></a>

## UNiagaraDataInterfaceCamera::CalculateParticleDistances

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCamera.h, строка 82 · prototype

```
void UNiagaraDataInterfaceCamera::CalculateParticleDistances(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370728)

<a id="sym-363271"></a>

## UNiagaraDataInterfaceCamera::GetClosestParticles

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCamera.h, строка 83 · prototype

```
void UNiagaraDataInterfaceCamera::GetClosestParticles(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370727)

<a id="sym-363272"></a>

## UNiagaraDataInterfaceCamera::GetCameraFOV

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCamera.h, строка 84 · prototype

```
void UNiagaraDataInterfaceCamera::GetCameraFOV(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370724)

<a id="sym-363273"></a>

## UNiagaraDataInterfaceCamera::GetCameraProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCamera.h, строка 85 · prototype

```
void UNiagaraDataInterfaceCamera::GetCameraProperties(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370725)

<a id="sym-363274"></a>

## UNiagaraDataInterfaceCamera::GetGetSplitScreenInfo

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCamera.h, строка 86 · prototype

```
void UNiagaraDataInterfaceCamera::GetGetSplitScreenInfo(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370726)

<a id="sym-363275"></a>

## UNiagaraDataInterfaceCamera::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCamera.h, строка 90 · prototype

```
void UNiagaraDataInterfaceCamera::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370711)

<a id="sym-363276"></a>

## UNiagaraDataInterfaceCamera::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCamera.h, строка 93 · prototype

```
bool UNiagaraDataInterfaceCamera::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370731)

<a id="sym-363277"></a>

## UNiagaraDataInterfaceCollisionQuery::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCollisionQuery.h, строка 32 · prototype

```
void UNiagaraDataInterfaceCollisionQuery::PostInitProperties()
```

[Разбор связанной реализации](symbols-0371.md#sym-370737)

Комментарий исходника

```
UObject Interface
```

<a id="sym-363278"></a>

## UNiagaraDataInterfaceCollisionQuery::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCollisionQuery.h, строка 36 · prototype

```
bool UNiagaraDataInterfaceCollisionQuery::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * InSystemInstance)
```

[Разбор связанной реализации](symbols-0371.md#sym-370735)

Комментарий исходника

```
Initializes the per instance data for this interface. Returns false if there was some error and the simulation should be disabled.
```

<a id="sym-363279"></a>

## UNiagaraDataInterfaceCollisionQuery::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCollisionQuery.h, строка 38 · prototype

```
void UNiagaraDataInterfaceCollisionQuery::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * InSystemInstance)
```

[Разбор связанной реализации](symbols-0371.md#sym-370736)

Комментарий исходника

```
Destroys the per instence data for this interface.
```

<a id="sym-363280"></a>

## UNiagaraDataInterfaceCollisionQuery::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCollisionQuery.h, строка 41 · prototype

```
bool UNiagaraDataInterfaceCollisionQuery::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0371.md#sym-370755)

Комментарий исходника

```
Ticks the per instance data for this interface, if it has any.
```

<a id="sym-363281"></a>

## UNiagaraDataInterfaceCollisionQuery::PerInstanceTickPostSimulate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCollisionQuery.h, строка 42 · prototype

```
bool UNiagaraDataInterfaceCollisionQuery::PerInstanceTickPostSimulate(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0371.md#sym-370756)

<a id="sym-363282"></a>

## UNiagaraDataInterfaceCollisionQuery::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCollisionQuery.h, строка 43 · function

```
int32 UNiagaraDataInterfaceCollisionQuery::PerInstanceDataSize() const
```

Возвращает результат sizeof с аргументами CQDIPerInstanceData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает sizeof(CQDIPerInstanceData)
```

<a id="sym-363283"></a>

## UNiagaraDataInterfaceCollisionQuery::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCollisionQuery.h, строка 45 · prototype

```
void UNiagaraDataInterfaceCollisionQuery::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0371.md#sym-370748)

<a id="sym-363284"></a>

## UNiagaraDataInterfaceCollisionQuery::GetAssetTagsForContext

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCollisionQuery.h, строка 46 · prototype

```
void UNiagaraDataInterfaceCollisionQuery::GetAssetTagsForContext(const UObject * InAsset,FGuid AssetVersion,const TArray<const UNiagaraDataInterface * > & InProperties,TMap<FName,uint32> & NumericKeys,TMap<FName,FString> & StringKeys) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370738)

<a id="sym-363285"></a>

## UNiagaraDataInterfaceCollisionQuery::PerformQuerySyncCPU

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCollisionQuery.h, строка 49 · prototype

```
void UNiagaraDataInterfaceCollisionQuery::PerformQuerySyncCPU(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370753)

Комментарий исходника

```
VM functions
```

<a id="sym-363286"></a>

## UNiagaraDataInterfaceCollisionQuery::PerformQueryAsyncCPU

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCollisionQuery.h, строка 50 · prototype

```
void UNiagaraDataInterfaceCollisionQuery::PerformQueryAsyncCPU(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370754)

<a id="sym-363287"></a>

## UNiagaraDataInterfaceCollisionQuery::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCollisionQuery.h, строка 52 · function

```
bool UNiagaraDataInterfaceCollisionQuery::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–52

```
52 Возвращает true
```

<a id="sym-363288"></a>

## UNiagaraDataInterfaceCollisionQuery::RequiresGlobalDistanceField

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCollisionQuery.h, строка 53 · function

```
bool UNiagaraDataInterfaceCollisionQuery::RequiresGlobalDistanceField() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-363289"></a>

## UNiagaraDataInterfaceCollisionQuery::RequiresDepthBuffer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCollisionQuery.h, строка 54 · function

```
bool UNiagaraDataInterfaceCollisionQuery::RequiresDepthBuffer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–54

```
54 Возвращает true
```

<a id="sym-363290"></a>

## UNiagaraDataInterfaceCollisionQuery::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCollisionQuery.h, строка 57 · prototype

```
bool UNiagaraDataInterfaceCollisionQuery::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370750)

<a id="sym-363291"></a>

## UNiagaraDataInterfaceCollisionQuery::GetCommonHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCollisionQuery.h, строка 58 · prototype

```
void UNiagaraDataInterfaceCollisionQuery::GetCommonHLSL(FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0371.md#sym-370749)

<a id="sym-363292"></a>

## UNiagaraDataInterfaceCollisionQuery::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCollisionQuery.h, строка 59 · prototype

```
void UNiagaraDataInterfaceCollisionQuery::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0371.md#sym-370745)

<a id="sym-363293"></a>

## UNiagaraDataInterfaceCollisionQuery::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCollisionQuery.h, строка 60 · prototype

```
bool UNiagaraDataInterfaceCollisionQuery::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0371.md#sym-370741)

<a id="sym-363294"></a>

## UNiagaraDataInterfaceCollisionQuery::UpgradeFunctionCall

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCollisionQuery.h, строка 61 · prototype

```
bool UNiagaraDataInterfaceCollisionQuery::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

[Разбор связанной реализации](symbols-0371.md#sym-370742)

<a id="sym-363295"></a>

## UNiagaraDataInterfaceCollisionQuery::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCollisionQuery.h, строка 63 · prototype

```
void UNiagaraDataInterfaceCollisionQuery::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370751)

<a id="sym-363296"></a>

## UNiagaraDataInterfaceCollisionQuery::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCollisionQuery.h, строка 64 · prototype

```
void UNiagaraDataInterfaceCollisionQuery::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370752)

<a id="sym-363297"></a>

## UNiagaraDataInterfaceCollisionQuery::ValidateFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCollisionQuery.h, строка 67 · prototype

```
void UNiagaraDataInterfaceCollisionQuery::ValidateFunction(const FNiagaraFunctionSignature & Function,TArray<FText> & OutValidationErrors)
```

[Разбор связанной реализации](symbols-0371.md#sym-370744)

<a id="sym-363298"></a>

## UNiagaraDataInterfaceCollisionQuery::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCollisionQuery.h, строка 70 · function

```
bool UNiagaraDataInterfaceCollisionQuery::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–70

```
70 Возвращает true
```

<a id="sym-363299"></a>

## UNiagaraDataInterfaceCollisionQuery::HasPostSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCollisionQuery.h, строка 71 · function

```
bool UNiagaraDataInterfaceCollisionQuery::HasPostSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–71

```
71 Возвращает true
```

<a id="sym-363300"></a>

## UNiagaraDataInterfaceCollisionQuery::PostSimulateCanOverlapFrames

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCollisionQuery.h, строка 72 · function

```
bool UNiagaraDataInterfaceCollisionQuery::PostSimulateCanOverlapFrames() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 72–72

```
72 Возвращает false
```

<a id="sym-363301"></a>

## UNiagaraDataInterfaceCollisionQuery::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCollisionQuery.h, строка 76 · prototype

```
void UNiagaraDataInterfaceCollisionQuery::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370740)

<a id="sym-363302"></a>

## UNiagaraDataInterfaceColorCurve::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceColorCurve.h, строка 52 · prototype

```
void UNiagaraDataInterfaceColorCurve::PostInitProperties()
```

[Разбор связанной реализации](symbols-0371.md#sym-370758)

Комментарий исходника

```
UObject Interface
```

<a id="sym-363303"></a>

## UNiagaraDataInterfaceColorCurve::Serialize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceColorCurve.h, строка 53 · prototype

```
void UNiagaraDataInterfaceColorCurve::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0371.md#sym-370759)

<a id="sym-363304"></a>

## UNiagaraDataInterfaceColorCurve::UpdateTimeRanges

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceColorCurve.h, строка 61 · prototype

```
void UNiagaraDataInterfaceColorCurve::UpdateTimeRanges()
```

[Разбор связанной реализации](symbols-0371.md#sym-370760)

<a id="sym-363305"></a>

## UNiagaraDataInterfaceColorCurve::BuildLUT

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceColorCurve.h, строка 62 · prototype

```
TArray<float> UNiagaraDataInterfaceColorCurve::BuildLUT(int32 NumEntries) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370761)

<a id="sym-363306"></a>

## UNiagaraDataInterfaceColorCurve::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceColorCurve.h, строка 64 · prototype

```
void UNiagaraDataInterfaceColorCurve::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0371.md#sym-370769)

<a id="sym-363307"></a>

## UNiagaraDataInterfaceColorCurve::SampleCurve

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceColorCurve.h, строка 67 · prototype

```
void UNiagaraDataInterfaceColorCurve::SampleCurve(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370772)

<a id="sym-363308"></a>

## UNiagaraDataInterfaceColorCurve::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceColorCurve.h, строка 69 · prototype

```
bool UNiagaraDataInterfaceColorCurve::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370763)

<a id="sym-363309"></a>

## UNiagaraDataInterfaceColorCurve::GetCurveData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceColorCurve.h, строка 72 · prototype

```
void UNiagaraDataInterfaceColorCurve::GetCurveData(TArray<FCurveData> & OutCurveData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370764)

Комментарий исходника

```
~ UNiagaraDataInterfaceCurveBase interface
```

<a id="sym-363310"></a>

## UNiagaraDataInterfaceColorCurve::SyncCurvesToAsset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceColorCurve.h, строка 75 · prototype

```
void UNiagaraDataInterfaceColorCurve::SyncCurvesToAsset()
```

[Разбор связанной реализации](symbols-0371.md#sym-370766)

<a id="sym-363311"></a>

## UNiagaraDataInterfaceColorCurve::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceColorCurve.h, строка 76 · prototype

```
bool UNiagaraDataInterfaceColorCurve::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0371.md#sym-370767)

<a id="sym-363312"></a>

## UNiagaraDataInterfaceColorCurve::GetCurveNumElems

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceColorCurve.h, строка 79 · function

```
int32 UNiagaraDataInterfaceColorCurve::GetCurveNumElems() const
```

AST · строки 79–79

```
79 Возвращает CurveLUTNumElems
```

<a id="sym-363313"></a>

## UNiagaraDataInterfaceColorCurve::GetCurveSampleFunctionName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceColorCurve.h, строка 81 · function

```
FName UNiagaraDataInterfaceColorCurve::GetCurveSampleFunctionName() const
```

AST · строки 81–81

```
81 Возвращает SampleCurveName
```

<a id="sym-363314"></a>

## UNiagaraDataInterfaceColorCurve::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceColorCurve.h, строка 86 · prototype

```
void UNiagaraDataInterfaceColorCurve::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370765)

<a id="sym-363315"></a>

## UNiagaraDataInterfaceColorCurve::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceColorCurve.h, строка 89 · prototype

```
bool UNiagaraDataInterfaceColorCurve::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370762)

<a id="sym-363316"></a>

## UNiagaraDataInterfaceColorCurve::SampleCurveInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceColorCurve.h, строка 93 · prototype

```
FLinearColor UNiagaraDataInterfaceColorCurve::SampleCurveInternal(float X)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0371.md#sym-370770) · [вариант 2](symbols-0371.md#sym-370771)

<a id="sym-363317"></a>

## UNiagaraDataInterfaceCubeTexture::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCubeTexture.h, строка 32 · prototype

```
void UNiagaraDataInterfaceCubeTexture::PostInitProperties()
```

[Разбор связанной реализации](symbols-0371.md#sym-370777)

Комментарий исходника

```
UObject Interface
```

<a id="sym-363318"></a>

## UNiagaraDataInterfaceCubeTexture::CanBeInCluster

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCubeTexture.h, строка 33 · function

```
bool UNiagaraDataInterfaceCubeTexture::CanBeInCluster() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-363319"></a>

## UNiagaraDataInterfaceCubeTexture::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCubeTexture.h, строка 37 · prototype

```
void UNiagaraDataInterfaceCubeTexture::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

Комментарий исходника

```
UNiagaraDataInterface Interface
```

<a id="sym-363320"></a>

## UNiagaraDataInterfaceCubeTexture::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCubeTexture.h, строка 38 · function

```
bool UNiagaraDataInterfaceCubeTexture::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Результат определяет оператор == для левого операнда Target и правого операнда ENiagaraSimTarget::GPUComputeSim.

AST · строки 38–38

```
38 Возвращает Target == ENiagaraSimTarget::GPUComputeSim
```

<a id="sym-363321"></a>

## UNiagaraDataInterfaceCubeTexture::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCubeTexture.h, строка 40 · prototype

```
int32 UNiagaraDataInterfaceCubeTexture::PerInstanceDataSize() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370782)

<a id="sym-363322"></a>

## UNiagaraDataInterfaceCubeTexture::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCubeTexture.h, строка 41 · prototype

```
bool UNiagaraDataInterfaceCubeTexture::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0371.md#sym-370783)

<a id="sym-363323"></a>

## UNiagaraDataInterfaceCubeTexture::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCubeTexture.h, строка 42 · prototype

```
void UNiagaraDataInterfaceCubeTexture::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0371.md#sym-370784)

<a id="sym-363324"></a>

## UNiagaraDataInterfaceCubeTexture::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCubeTexture.h, строка 44 · function

```
bool UNiagaraDataInterfaceCubeTexture::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–44

```
44 Возвращает true
```

<a id="sym-363325"></a>

## UNiagaraDataInterfaceCubeTexture::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCubeTexture.h, строка 45 · prototype

```
bool UNiagaraDataInterfaceCubeTexture::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0371.md#sym-370786)

<a id="sym-363326"></a>

## UNiagaraDataInterfaceCubeTexture::SampleCubeTexture

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCubeTexture.h, строка 48 · prototype

```
void UNiagaraDataInterfaceCubeTexture::SampleCubeTexture(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370789)

<a id="sym-363327"></a>

## UNiagaraDataInterfaceCubeTexture::GetTextureDimensions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCubeTexture.h, строка 49 · prototype

```
void UNiagaraDataInterfaceCubeTexture::GetTextureDimensions(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370788)

<a id="sym-363328"></a>

## UNiagaraDataInterfaceCubeTexture::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCubeTexture.h, строка 51 · prototype

```
bool UNiagaraDataInterfaceCubeTexture::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370779)

<a id="sym-363329"></a>

## UNiagaraDataInterfaceCubeTexture::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCubeTexture.h, строка 55 · prototype

```
bool UNiagaraDataInterfaceCubeTexture::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370790)

<a id="sym-363330"></a>

## UNiagaraDataInterfaceCubeTexture::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCubeTexture.h, строка 56 · prototype

```
void UNiagaraDataInterfaceCubeTexture::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0371.md#sym-370791)

<a id="sym-363331"></a>

## UNiagaraDataInterfaceCubeTexture::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCubeTexture.h, строка 57 · prototype

```
bool UNiagaraDataInterfaceCubeTexture::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0371.md#sym-370792)

<a id="sym-363332"></a>

## UNiagaraDataInterfaceCubeTexture::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCubeTexture.h, строка 59 · prototype

```
void UNiagaraDataInterfaceCubeTexture::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370793)

<a id="sym-363333"></a>

## UNiagaraDataInterfaceCubeTexture::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCubeTexture.h, строка 60 · prototype

```
void UNiagaraDataInterfaceCubeTexture::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370794)

<a id="sym-363334"></a>

## UNiagaraDataInterfaceCubeTexture::SetTexture

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCubeTexture.h, строка 62 · prototype

```
void UNiagaraDataInterfaceCubeTexture::SetTexture(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-0371.md#sym-370795)

<a id="sym-363335"></a>

## UNiagaraDataInterfaceCubeTexture::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCubeTexture.h, строка 66 · prototype

```
void UNiagaraDataInterfaceCubeTexture::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370780)

<a id="sym-363336"></a>

## UNiagaraDataInterfaceCubeTexture::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCubeTexture.h, строка 68 · prototype

```
bool UNiagaraDataInterfaceCubeTexture::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370778)

<a id="sym-363337"></a>

## UNiagaraDataInterfaceCurlNoise::SHADER_PARAMETER

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurlNoise.h, строка 17 · prototype

```
FShaderParameters, UNiagaraDataInterfaceCurlNoise::SHADER_PARAMETER(FVector3f,OffsetFromSeed)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-363338"></a>

## UNiagaraDataInterfaceCurlNoise::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurlNoise.h, строка 28 · prototype

```
void UNiagaraDataInterfaceCurlNoise::PostInitProperties()
```

[Разбор связанной реализации](symbols-0371.md#sym-370797)

Комментарий исходника

```
UObject Interface
```

<a id="sym-363339"></a>

## UNiagaraDataInterfaceCurlNoise::PostLoad

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurlNoise.h, строка 29 · prototype

```
void UNiagaraDataInterfaceCurlNoise::PostLoad()
```

[Разбор связанной реализации](symbols-0371.md#sym-370798)

<a id="sym-363340"></a>

## UNiagaraDataInterfaceCurlNoise::PreEditChange

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurlNoise.h, строка 31 · prototype

```
void UNiagaraDataInterfaceCurlNoise::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0371.md#sym-370799)

<a id="sym-363341"></a>

## UNiagaraDataInterfaceCurlNoise::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurlNoise.h, строка 32 · prototype

```
void UNiagaraDataInterfaceCurlNoise::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0371.md#sym-370800)

<a id="sym-363342"></a>

## UNiagaraDataInterfaceCurlNoise::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurlNoise.h, строка 37 · prototype

```
void UNiagaraDataInterfaceCurlNoise::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0371.md#sym-370805)

Комментарий исходника

```
UNiagaraDataInterface Interface
```

<a id="sym-363343"></a>

## UNiagaraDataInterfaceCurlNoise::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurlNoise.h, строка 38 · function

```
bool UNiagaraDataInterfaceCurlNoise::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-363344"></a>

## UNiagaraDataInterfaceCurlNoise::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurlNoise.h, строка 39 · prototype

```
bool UNiagaraDataInterfaceCurlNoise::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370802)

<a id="sym-363345"></a>

## UNiagaraDataInterfaceCurlNoise::SampleNoiseField

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurlNoise.h, строка 42 · prototype

```
void UNiagaraDataInterfaceCurlNoise::SampleNoiseField(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370806)

<a id="sym-363346"></a>

## UNiagaraDataInterfaceCurlNoise::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurlNoise.h, строка 46 · prototype

```
bool UNiagaraDataInterfaceCurlNoise::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370807)

<a id="sym-363347"></a>

## UNiagaraDataInterfaceCurlNoise::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurlNoise.h, строка 47 · prototype

```
void UNiagaraDataInterfaceCurlNoise::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0371.md#sym-370809)

<a id="sym-363348"></a>

## UNiagaraDataInterfaceCurlNoise::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurlNoise.h, строка 48 · prototype

```
bool UNiagaraDataInterfaceCurlNoise::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0371.md#sym-370808)

<a id="sym-363349"></a>

## UNiagaraDataInterfaceCurlNoise::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurlNoise.h, строка 50 · prototype

```
void UNiagaraDataInterfaceCurlNoise::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370810)

<a id="sym-363350"></a>

## UNiagaraDataInterfaceCurlNoise::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurlNoise.h, строка 51 · prototype

```
void UNiagaraDataInterfaceCurlNoise::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370811)

<a id="sym-363351"></a>

## UNiagaraDataInterfaceCurlNoise::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurlNoise.h, строка 55 · prototype

```
void UNiagaraDataInterfaceCurlNoise::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370803)

<a id="sym-363352"></a>

## UNiagaraDataInterfaceCurlNoise::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurlNoise.h, строка 57 · prototype

```
bool UNiagaraDataInterfaceCurlNoise::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370801)

<a id="sym-363353"></a>

## UNiagaraDataInterfaceCurlNoise::PushToRenderThreadImpl

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurlNoise.h, строка 59 · prototype

```
void UNiagaraDataInterfaceCurlNoise::PushToRenderThreadImpl()
```

[Разбор связанной реализации](symbols-0371.md#sym-370812)

<a id="sym-363354"></a>

## FNiagaraDataInterfaceProxyCurlNoise::FNiagaraDataInterfaceProxyCurlNoise

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurlNoise.h, строка 64 · function

```
FNiagaraDataInterfaceProxyCurlNoise::FNiagaraDataInterfaceProxyCurlNoise(const FVector3f & InOffset)
```

Выполняет присваивание OffsetFromSeed из InOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–67

```
66 Записывает в OffsetFromSeed значение InOffset
```

<a id="sym-363355"></a>

## FNiagaraDataInterfaceProxyCurlNoise::ConsumePerInstanceDataFromGameThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurlNoise.h, строка 69 · function

```
void FNiagaraDataInterfaceProxyCurlNoise::ConsumePerInstanceDataFromGameThread(void * PerInstanceData,const FNiagaraSystemInstanceID & Instance)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 69–69

```
69 Вызывает check(false)
```

<a id="sym-363356"></a>

## FNiagaraDataInterfaceProxyCurlNoise::PerInstanceDataPassedToRenderThreadSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurlNoise.h, строка 70 · function

```
int32 FNiagaraDataInterfaceProxyCurlNoise::PerInstanceDataPassedToRenderThreadSize() const
```

AST · строки 70–73

```
72 Возвращает 0
```

<a id="sym-363357"></a>

## UNiagaraDataInterfaceCurve::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurve.h, строка 36 · prototype

```
void UNiagaraDataInterfaceCurve::PostInitProperties()
```

[Разбор связанной реализации](symbols-0371.md#sym-370815)

Комментарий исходника

```
UObject Interface
```

<a id="sym-363358"></a>

## UNiagaraDataInterfaceCurve::Serialize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurve.h, строка 37 · prototype

```
void UNiagaraDataInterfaceCurve::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0371.md#sym-370816)

<a id="sym-363359"></a>

## UNiagaraDataInterfaceCurve::UpdateTimeRanges

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurve.h, строка 40 · prototype

```
void UNiagaraDataInterfaceCurve::UpdateTimeRanges()
```

[Разбор связанной реализации](symbols-0371.md#sym-370821)

<a id="sym-363360"></a>

## UNiagaraDataInterfaceCurve::BuildLUT

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurve.h, строка 41 · prototype

```
TArray<float> UNiagaraDataInterfaceCurve::BuildLUT(int32 NumEntries) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370822)

<a id="sym-363361"></a>

## UNiagaraDataInterfaceCurve::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurve.h, строка 43 · prototype

```
void UNiagaraDataInterfaceCurve::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0371.md#sym-370826)

<a id="sym-363362"></a>

## UNiagaraDataInterfaceCurve::SampleCurve

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurve.h, строка 46 · prototype

```
void UNiagaraDataInterfaceCurve::SampleCurve(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370829)

<a id="sym-363363"></a>

## UNiagaraDataInterfaceCurve::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurve.h, строка 48 · prototype

```
bool UNiagaraDataInterfaceCurve::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370818)

<a id="sym-363364"></a>

## UNiagaraDataInterfaceCurve::GetCurveData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurve.h, строка 51 · prototype

```
void UNiagaraDataInterfaceCurve::GetCurveData(TArray<FCurveData> & OutCurveData)
```

[Разбор связанной реализации](symbols-0371.md#sym-370819)

Комментарий исходника

```
~ UNiagaraDataInterfaceCurveBase interface
```

<a id="sym-363365"></a>

## UNiagaraDataInterfaceCurve::SyncCurvesToAsset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurve.h, строка 54 · prototype

```
void UNiagaraDataInterfaceCurve::SyncCurvesToAsset()
```

[Разбор связанной реализации](symbols-0371.md#sym-370823)

<a id="sym-363366"></a>

## UNiagaraDataInterfaceCurve::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurve.h, строка 55 · prototype

```
bool UNiagaraDataInterfaceCurve::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0371.md#sym-370824)

<a id="sym-363367"></a>

## UNiagaraDataInterfaceCurve::GetCurveNumElems

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurve.h, строка 58 · function

```
int32 UNiagaraDataInterfaceCurve::GetCurveNumElems() const
```

AST · строки 58–58

```
58 Возвращает CurveLUTNumElems
```

<a id="sym-363368"></a>

## UNiagaraDataInterfaceCurve::GetCurveSampleFunctionName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurve.h, строка 60 · function

```
FName UNiagaraDataInterfaceCurve::GetCurveSampleFunctionName() const
```

AST · строки 60–60

```
60 Возвращает SampleCurveName
```

<a id="sym-363369"></a>

## UNiagaraDataInterfaceCurve::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurve.h, строка 65 · prototype

```
void UNiagaraDataInterfaceCurve::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370820)

<a id="sym-363370"></a>

## UNiagaraDataInterfaceCurve::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurve.h, строка 67 · prototype

```
bool UNiagaraDataInterfaceCurve::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370817)

<a id="sym-363371"></a>

## UNiagaraDataInterfaceCurve::SampleCurveInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurve.h, строка 71 · prototype

```
float UNiagaraDataInterfaceCurve::SampleCurveInternal(float X)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0371.md#sym-370827) · [вариант 2](symbols-0371.md#sym-370828)

<a id="sym-363372"></a>

## UNiagaraDataInterfaceCurveBase::NormalizeTime

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurveBase.h, строка 40 · function

```
float UNiagaraDataInterfaceCurveBase::NormalizeTime(float T) const
```

AST · строки 40–43

```
42 Возвращает (T - LUTMinTime) * LUTInvTimeRange
```

<a id="sym-363373"></a>

## UNiagaraDataInterfaceCurveBase::UnnormalizeTime

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurveBase.h, строка 46 · function

```
float UNiagaraDataInterfaceCurveBase::UnnormalizeTime(float T) const
```

AST · строки 46–49

```
48 Возвращает (T / LUTInvTimeRange) + LUTMinTime
```

<a id="sym-363374"></a>

## UNiagaraDataInterfaceCurveBase::GetErrors

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurveBase.h, строка 90 · prototype

```
TArray<FNiagaraDataInterfaceError> UNiagaraDataInterfaceCurveBase::GetErrors()
```

[Разбор связанной реализации](symbols-0371.md#sym-370858)

Комментарий исходника

```
Refreshes and returns the errors detected with the corresponding data, if any.
```

<a id="sym-363375"></a>

## UNiagaraDataInterfaceCurveBase::UNiagaraDataInterfaceCurveBase

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurveBase.h, строка 94 · prototype

```
UNiagaraDataInterfaceCurveBase::UNiagaraDataInterfaceCurveBase()
```

[Разбор связанной реализации](symbols-0371.md#sym-370836)

<a id="sym-363376"></a>

## UNiagaraDataInterfaceCurveBase::UNiagaraDataInterfaceCurveBase

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurveBase.h, строка 95 · prototype

```
UNiagaraDataInterfaceCurveBase::UNiagaraDataInterfaceCurveBase(FObjectInitializer const & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0371.md#sym-370837)

<a id="sym-363377"></a>

## UNiagaraDataInterfaceCurveBase::FCurveData::FCurveData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurveBase.h, строка 105 · function

```
UNiagaraDataInterfaceCurveBase::FCurveData::FCurveData(FRichCurve * InCurve,FName InName,FLinearColor InColor)
```

AST · строки 105–110

```
106 Инициализирует — : Curve(InCurve) , Name(InName) , Color(InColor)
109 Пустое тело функции.
```

<a id="sym-363378"></a>

## UNiagaraDataInterfaceCurveBase::PostLoad

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurveBase.h, строка 120 · prototype

```
void UNiagaraDataInterfaceCurveBase::PostLoad()
```

[Разбор связанной реализации](symbols-0371.md#sym-370838)

Комментарий исходника

```
UObject Interface
```

<a id="sym-363379"></a>

## UNiagaraDataInterfaceCurveBase::Serialize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurveBase.h, строка 121 · prototype

```
void UNiagaraDataInterfaceCurveBase::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0371.md#sym-370839)

<a id="sym-363380"></a>

## UNiagaraDataInterfaceCurveBase::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurveBase.h, строка 123 · prototype

```
void UNiagaraDataInterfaceCurveBase::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0371.md#sym-370840)

<a id="sym-363381"></a>

## UNiagaraDataInterfaceCurveBase::GetCurveData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurveBase.h, строка 128 · function

```
void UNiagaraDataInterfaceCurveBase::GetCurveData(TArray<FCurveData> & OutCurveData)
```

AST · строки 128–128

```
128 Пустое тело функции.
```

<a id="sym-363382"></a>

## UNiagaraDataInterfaceCurveBase::CacheStaticBuffers

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurveBase.h, строка 130 · prototype

```
void UNiagaraDataInterfaceCurveBase::CacheStaticBuffers(struct FNiagaraSystemStaticBuffers & StaticBuffers,bool bIsExternalDataInterface,bool bUsedByCPU,bool bUsedByGPU)
```

[Разбор связанной реализации](symbols-0371.md#sym-370848)

<a id="sym-363383"></a>

## UNiagaraDataInterfaceCurveBase::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurveBase.h, строка 132 · prototype

```
bool UNiagaraDataInterfaceCurveBase::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370852)

<a id="sym-363384"></a>

## UNiagaraDataInterfaceCurveBase::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurveBase.h, строка 133 · prototype

```
void UNiagaraDataInterfaceCurveBase::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0371.md#sym-370853)

<a id="sym-363385"></a>

## UNiagaraDataInterfaceCurveBase::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurveBase.h, строка 135 · prototype

```
void UNiagaraDataInterfaceCurveBase::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370849)

<a id="sym-363386"></a>

## UNiagaraDataInterfaceCurveBase::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurveBase.h, строка 136 · prototype

```
void UNiagaraDataInterfaceCurveBase::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370850)

<a id="sym-363387"></a>

## UNiagaraDataInterfaceCurveBase::PostCompile

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurveBase.h, строка 137 · prototype

```
void UNiagaraDataInterfaceCurveBase::PostCompile(const UNiagaraSystem & OwningSystem)
```

[Разбор связанной реализации](symbols-0371.md#sym-370851)

<a id="sym-363388"></a>

## UNiagaraDataInterfaceCurveBase::SetDefaultLUT

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurveBase.h, строка 139 · prototype

```
void UNiagaraDataInterfaceCurveBase::SetDefaultLUT()
```

[Разбор связанной реализации](symbols-0371.md#sym-370843)

<a id="sym-363389"></a>

## UNiagaraDataInterfaceCurveBase::UpdateLUT

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurveBase.h, строка 141 · prototype

```
void UNiagaraDataInterfaceCurveBase::UpdateLUT(bool bFromSerialize=false)
```

[Разбор связанной реализации](symbols-0371.md#sym-370844)

<a id="sym-363390"></a>

## UNiagaraDataInterfaceCurveBase::OptimizeLUT

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurveBase.h, строка 142 · prototype

```
void UNiagaraDataInterfaceCurveBase::OptimizeLUT()
```

[Разбор связанной реализации](symbols-0371.md#sym-370845)

<a id="sym-363391"></a>

## UNiagaraDataInterfaceCurveBase::UpdateExposedTexture

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurveBase.h, строка 143 · prototype

```
void UNiagaraDataInterfaceCurveBase::UpdateExposedTexture()
```

[Разбор связанной реализации](symbols-0371.md#sym-370846)

<a id="sym-363392"></a>

## UNiagaraDataInterfaceCurveBase::SyncCurvesToAsset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurveBase.h, строка 144 · function

```
void UNiagaraDataInterfaceCurveBase::SyncCurvesToAsset()
```

Границы Ctags · строки 144–144

```
144 Пустое тело функции.
```

<a id="sym-363393"></a>

## UNiagaraDataInterfaceCurveBase::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurveBase.h, строка 148 · prototype

```
bool UNiagaraDataInterfaceCurveBase::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370847)

Комментарий исходника

```
UNiagaraDataInterface interface
```

<a id="sym-363394"></a>

## UNiagaraDataInterfaceCurveBase::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurveBase.h, строка 149 · function

```
bool UNiagaraDataInterfaceCurveBase::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 149–149

```
149 Возвращает true
```

<a id="sym-363395"></a>

## UNiagaraDataInterfaceCurveBase::CanExposeVariables

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurveBase.h, строка 151 · function

```
bool UNiagaraDataInterfaceCurveBase::CanExposeVariables() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 151–151

```
151 Возвращает true
```

<a id="sym-363396"></a>

## UNiagaraDataInterfaceCurveBase::GetExposedVariables

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurveBase.h, строка 152 · prototype

```
void UNiagaraDataInterfaceCurveBase::GetExposedVariables(TArray<FNiagaraVariableBase> & OutVariables) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370854)

<a id="sym-363397"></a>

## UNiagaraDataInterfaceCurveBase::GetExposedVariableValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurveBase.h, строка 153 · prototype

```
bool UNiagaraDataInterfaceCurveBase::GetExposedVariableValue(const FNiagaraVariableBase & InVariable,void * InPerInstanceData,FNiagaraSystemInstance * InSystemInstance,void * OutData) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370855)

<a id="sym-363398"></a>

## UNiagaraDataInterfaceCurveBase::GetCurveNumElems

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurveBase.h, строка 155 · function

```
int32 UNiagaraDataInterfaceCurveBase::GetCurveNumElems() const
```

Границы Ctags · строки 155–163

```
163 Возвращает LUTMinTime
```

<a id="sym-363399"></a>

## UNiagaraDataInterfaceCurveBase::GetMaxTime

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurveBase.h, строка 164 · function

```
float UNiagaraDataInterfaceCurveBase::GetMaxTime() const
```

AST · строки 164–164

```
164 Возвращает LUTMaxTime
```

<a id="sym-363400"></a>

## UNiagaraDataInterfaceCurveBase::GetInvTimeRange

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurveBase.h, строка 165 · function

```
float UNiagaraDataInterfaceCurveBase::GetInvTimeRange() const
```

AST · строки 165–165

```
165 Возвращает LUTInvTimeRange
```

<a id="sym-363401"></a>

## UNiagaraDataInterfaceCurveBase::PushToRenderThreadImpl

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurveBase.h, строка 168 · prototype

```
void UNiagaraDataInterfaceCurveBase::PushToRenderThreadImpl()
```

[Разбор связанной реализации](symbols-0371.md#sym-370856)

<a id="sym-363402"></a>

## UNiagaraDataInterfaceCurveBase::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurveBase.h, строка 169 · prototype

```
bool UNiagaraDataInterfaceCurveBase::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370841)

<a id="sym-363403"></a>

## UNiagaraDataInterfaceCurveBase::CompareLUTS

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurveBase.h, строка 170 · prototype

```
bool UNiagaraDataInterfaceCurveBase::CompareLUTS(const TArray<float> & OtherLUT) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370842)

<a id="sym-363404"></a>

## TCurveUseLUTBinder::Bind

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceCurveBase.h, строка 179 · function

```
void TCurveUseLUTBinder::Bind(UNiagaraDataInterface * Interface,const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

AST · строки 179–190

```
181 Объявляет — UNiagaraDataInterfaceCurveBase* CurveInterface = CastChecked<UNiagaraDataInterfaceCurveBase>(Interface);
182 Если (CurveInterface->bUseLUT)
184   Вызывает NextBinder::template Bind<ParamTypes..., TIntegralConstant<bool, true>>(Interface, BindingInfo, InstanceData, OutFunc)
186 Иначе
188   Вызывает NextBinder::template Bind<ParamTypes..., TIntegralConstant<bool, false>>(Interface, BindingInfo, InstanceData, OutFunc)
```

<a id="sym-363405"></a>

## FBasicParticleData::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceExport.h, строка 13 · prototype

```
FBasicParticleData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-363406"></a>

## INiagaraParticleCallbackHandler::ReceiveParticleData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceExport.h, строка 38 · prototype

```
void INiagaraParticleCallbackHandler::ReceiveParticleData(const TArray<FBasicParticleData> & Data,UNiagaraSystem * NiagaraSystem,const FVector & SimulationPositionOffset)
```

Явное объявление · строки 38–38

```
38 Событие INiagaraParticleCallbackHandler::ReceiveParticleData допускает переопределение в Blueprint. Нативная точка реализации — ReceiveParticleData_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-363407"></a>

## UNiagaraDataInterfaceExport::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceExport.h, строка 74 · prototype

```
void UNiagaraDataInterfaceExport::PostInitProperties()
```

[Разбор связанной реализации](symbols-0371.md#sym-370876)

Комментарий исходника

```
UObject Interface
```

<a id="sym-363408"></a>

## UNiagaraDataInterfaceExport::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceExport.h, строка 78 · prototype

```
void UNiagaraDataInterfaceExport::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0371.md#sym-370894)

Комментарий исходника

```
UNiagaraDataInterface Interface
```

<a id="sym-363409"></a>

## UNiagaraDataInterfaceExport::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceExport.h, строка 79 · prototype

```
bool UNiagaraDataInterfaceExport::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0371.md#sym-370877)

<a id="sym-363410"></a>

## UNiagaraDataInterfaceExport::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceExport.h, строка 80 · prototype

```
void UNiagaraDataInterfaceExport::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0371.md#sym-370879)

<a id="sym-363411"></a>

## UNiagaraDataInterfaceExport::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceExport.h, строка 81 · prototype

```
int32 UNiagaraDataInterfaceExport::PerInstanceDataSize() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370881)

<a id="sym-363412"></a>

## UNiagaraDataInterfaceExport::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceExport.h, строка 82 · prototype

```
bool UNiagaraDataInterfaceExport::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0371.md#sym-370882)

<a id="sym-363413"></a>

## UNiagaraDataInterfaceExport::PerInstanceTickPostSimulate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceExport.h, строка 83 · prototype

```
bool UNiagaraDataInterfaceExport::PerInstanceTickPostSimulate(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0371.md#sym-370884)

<a id="sym-363414"></a>

## UNiagaraDataInterfaceExport::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceExport.h, строка 84 · prototype

```
bool UNiagaraDataInterfaceExport::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370885)

<a id="sym-363415"></a>

## UNiagaraDataInterfaceExport::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceExport.h, строка 86 · prototype

```
void UNiagaraDataInterfaceExport::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0371.md#sym-370887)

<a id="sym-363416"></a>

## UNiagaraDataInterfaceExport::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceExport.h, строка 87 · prototype

```
bool UNiagaraDataInterfaceExport::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0371.md#sym-370888)

<a id="sym-363417"></a>

## UNiagaraDataInterfaceExport::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceExport.h, строка 88 · prototype

```
bool UNiagaraDataInterfaceExport::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370889)

<a id="sym-363418"></a>

## UNiagaraDataInterfaceExport::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceExport.h, строка 90 · prototype

```
void UNiagaraDataInterfaceExport::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370890)

<a id="sym-363419"></a>

## UNiagaraDataInterfaceExport::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceExport.h, строка 91 · prototype

```
void UNiagaraDataInterfaceExport::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370891)

<a id="sym-363420"></a>

## UNiagaraDataInterfaceExport::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceExport.h, строка 93 · function

```
bool UNiagaraDataInterfaceExport::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 93–93

```
93 Возвращает true
```

<a id="sym-363421"></a>

## UNiagaraDataInterfaceExport::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceExport.h, строка 95 · function

```
bool UNiagaraDataInterfaceExport::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 95–95

```
95 Возвращает true
```

<a id="sym-363422"></a>

## UNiagaraDataInterfaceExport::HasPostSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceExport.h, строка 96 · function

```
bool UNiagaraDataInterfaceExport::HasPostSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 96–96

```
96 Возвращает true
```

<a id="sym-363423"></a>

## UNiagaraDataInterfaceExport::PostSimulateCanOverlapFrames

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceExport.h, строка 97 · function

```
bool UNiagaraDataInterfaceExport::PostSimulateCanOverlapFrames() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 97–97

```
97 Возвращает false
```

<a id="sym-363424"></a>

## UNiagaraDataInterfaceExport::HasInternalAttributeReads

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceExport.h, строка 100 · function

```
bool UNiagaraDataInterfaceExport::HasInternalAttributeReads(const UNiagaraEmitter * OwnerEmitter,const UNiagaraEmitter * Provider) const
```

Результат определяет оператор == для левого операнда OwnerEmitter и правого операнда Provider.

AST · строки 100–100

```
100 Возвращает OwnerEmitter == Provider
```

<a id="sym-363425"></a>

## UNiagaraDataInterfaceExport::StoreData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceExport.h, строка 102 · prototype

```
void UNiagaraDataInterfaceExport::StoreData(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370895)

<a id="sym-363426"></a>

## UNiagaraDataInterfaceExport::ExportData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceExport.h, строка 103 · prototype

```
void UNiagaraDataInterfaceExport::ExportData(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370896)

<a id="sym-363427"></a>

## UNiagaraDataInterfaceExport::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceExport.h, строка 107 · prototype

```
void UNiagaraDataInterfaceExport::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370886)

<a id="sym-363428"></a>

## UNiagaraDataInterfaceExport::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceExport.h, строка 109 · prototype

```
bool UNiagaraDataInterfaceExport::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370897)

<a id="sym-363429"></a>

## FGrid2DCollectionRWInstanceData_GameThread::FindAttributeIndexByName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 48 · prototype

```
int32 FGrid2DCollectionRWInstanceData_GameThread::FindAttributeIndexByName(const FName & InName,int32 NumChannels)
```

[Разбор связанной реализации](symbols-0371.md#sym-370967)

<a id="sym-363430"></a>

## FGrid2DCollectionRWInstanceData_GameThread::UpdateTargetTexture

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 50 · prototype

```
bool FGrid2DCollectionRWInstanceData_GameThread::UpdateTargetTexture(ENiagaraGpuBufferFormat BufferFormat,UObject * Owner)
```

[Разбор связанной реализации](symbols-0371.md#sym-370968)

<a id="sym-363431"></a>

## FGrid2DCollectionRWInstanceData_RenderThread::BeginSimulate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 84 · prototype

```
void FGrid2DCollectionRWInstanceData_RenderThread::BeginSimulate(FRDGBuilder & GraphBuilder,bool RequiresBuffering)
```

[Разбор связанной реализации](symbols-0371.md#sym-370969)

<a id="sym-363432"></a>

## FGrid2DCollectionRWInstanceData_RenderThread::EndSimulate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 85 · prototype

```
void FGrid2DCollectionRWInstanceData_RenderThread::EndSimulate()
```

[Разбор связанной реализации](symbols-0371.md#sym-370970)

<a id="sym-363433"></a>

## FNiagaraDataInterfaceProxyGrid2DCollectionProxy::FNiagaraDataInterfaceProxyGrid2DCollectionProxy

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 90 · function

```
FNiagaraDataInterfaceProxyGrid2DCollectionProxy::FNiagaraDataInterfaceProxyGrid2DCollectionProxy()
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-363434"></a>

## FNiagaraDataInterfaceProxyGrid2DCollectionProxy::ResetData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 92 · prototype

```
void FNiagaraDataInterfaceProxyGrid2DCollectionProxy::ResetData(const FNDIGpuComputeResetContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370971)

<a id="sym-363435"></a>

## FNiagaraDataInterfaceProxyGrid2DCollectionProxy::PreStage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 93 · prototype

```
void FNiagaraDataInterfaceProxyGrid2DCollectionProxy::PreStage(const FNDIGpuComputePreStageContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370972)

<a id="sym-363436"></a>

## FNiagaraDataInterfaceProxyGrid2DCollectionProxy::PostStage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 94 · prototype

```
void FNiagaraDataInterfaceProxyGrid2DCollectionProxy::PostStage(const FNDIGpuComputePostStageContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370973)

<a id="sym-363437"></a>

## FNiagaraDataInterfaceProxyGrid2DCollectionProxy::PostSimulate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 95 · prototype

```
void FNiagaraDataInterfaceProxyGrid2DCollectionProxy::PostSimulate(const FNDIGpuComputePostSimulateContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370974)

<a id="sym-363438"></a>

## FNiagaraDataInterfaceProxyGrid2DCollectionProxy::GetDispatchArgs

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 97 · prototype

```
void FNiagaraDataInterfaceProxyGrid2DCollectionProxy::GetDispatchArgs(const FNDIGpuComputeDispatchArgsGenContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370975)

<a id="sym-363439"></a>

## FNiagaraDataInterfaceParametersCS_Grid2DCollection::DECLARE_TYPE_LAYOUT

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 107 · prototype

```
FNiagaraDataInterfaceParametersCS_Grid2DCollection::DECLARE_TYPE_LAYOUT(FNiagaraDataInterfaceParametersCS_Grid2DCollection,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-363440"></a>

## FNiagaraDataInterfaceParametersCS_Grid2DCollection::LAYOUT_FIELD

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 109 · prototype

```
FNiagaraDataInterfaceParametersCS_Grid2DCollection::LAYOUT_FIELD(TMemoryImageArray<FMemoryImageName>,AttributeNames)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-363441"></a>

## FNiagaraDataInterfaceParametersCS_Grid2DCollection::LAYOUT_FIELD

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 110 · prototype

```
FNiagaraDataInterfaceParametersCS_Grid2DCollection::LAYOUT_FIELD(TMemoryImageArray<uint32>,AttributeChannelCount)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-363442"></a>

## UNiagaraDataInterfaceGrid2DCollection::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 138 · prototype

```
void UNiagaraDataInterfaceGrid2DCollection::PostInitProperties()
```

[Разбор связанной реализации](symbols-0371.md#sym-370907)

<a id="sym-363443"></a>

## UNiagaraDataInterfaceGrid2DCollection::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 142 · prototype

```
void UNiagaraDataInterfaceGrid2DCollection::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0371.md#sym-370917)

Комментарий исходника

```
~ UNiagaraDataInterface interface
VM functionality
```

<a id="sym-363444"></a>

## UNiagaraDataInterfaceGrid2DCollection::GetFeedback

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 145 · prototype

```
void UNiagaraDataInterfaceGrid2DCollection::GetFeedback(UNiagaraSystem * Asset,UNiagaraComponent * Component,TArray<FNiagaraDataInterfaceError> & OutErrors,TArray<FNiagaraDataInterfaceFeedback> & Warnings,TArray<FNiagaraDataInterfaceFeedback> & Info)
```

[Разбор связанной реализации](symbols-0371.md#sym-370909)

<a id="sym-363445"></a>

## UNiagaraDataInterfaceGrid2DCollection::UpgradeFunctionCall

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 150 · prototype

```
bool UNiagaraDataInterfaceGrid2DCollection::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

[Разбор связанной реализации](symbols-0371.md#sym-370910)

<a id="sym-363446"></a>

## UNiagaraDataInterfaceGrid2DCollection::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 153 · prototype

```
bool UNiagaraDataInterfaceGrid2DCollection::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370918)

<a id="sym-363447"></a>

## UNiagaraDataInterfaceGrid2DCollection::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 157 · prototype

```
void UNiagaraDataInterfaceGrid2DCollection::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0371.md#sym-370919)

<a id="sym-363448"></a>

## UNiagaraDataInterfaceGrid2DCollection::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 158 · prototype

```
bool UNiagaraDataInterfaceGrid2DCollection::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0371.md#sym-370928)

<a id="sym-363449"></a>

## UNiagaraDataInterfaceGrid2DCollection::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 159 · prototype

```
bool UNiagaraDataInterfaceGrid2DCollection::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370908)

<a id="sym-363450"></a>

## UNiagaraDataInterfaceGrid2DCollection::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 161 · prototype

```
void UNiagaraDataInterfaceGrid2DCollection::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370929)

<a id="sym-363451"></a>

## UNiagaraDataInterfaceGrid2DCollection::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 162 · prototype

```
void UNiagaraDataInterfaceGrid2DCollection::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370930)

<a id="sym-363452"></a>

## UNiagaraDataInterfaceGrid2DCollection::CreateShaderStorage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 163 · prototype

```
FNiagaraDataInterfaceParametersCS * UNiagaraDataInterfaceGrid2DCollection::CreateShaderStorage(const FNiagaraDataInterfaceGPUParamInfo & ParameterInfo,const FShaderParameterMap & ParameterMap) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370931)

<a id="sym-363453"></a>

## UNiagaraDataInterfaceGrid2DCollection::GetShaderStorageType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 164 · prototype

```
const FTypeLayoutDesc * UNiagaraDataInterfaceGrid2DCollection::GetShaderStorageType() const
```

[Разбор связанной реализации](symbols-0371.md#sym-370932)

<a id="sym-363454"></a>

## UNiagaraDataInterfaceGrid2DCollection::GetGpuDispatchType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 167 · function

```
ENiagaraGpuDispatchType UNiagaraDataInterfaceGrid2DCollection::GetGpuDispatchType() const
```

AST · строки 167–167

```
167 Возвращает ENiagaraGpuDispatchType::TwoD
```

<a id="sym-363455"></a>

## UNiagaraDataInterfaceGrid2DCollection::GetGpuDispatchNumThreads

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 168 · function

```
FIntVector UNiagaraDataInterfaceGrid2DCollection::GetGpuDispatchNumThreads() const
```

Возвращает результат FIntVector с аргументами 8, 8, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–168

```
168 Возвращает FIntVector(8, 8, 1)
```

<a id="sym-363456"></a>

## UNiagaraDataInterfaceGrid2DCollection::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 171 · function

```
void UNiagaraDataInterfaceGrid2DCollection::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

AST · строки 171–171

```
171 Пустое тело функции.
```

<a id="sym-363457"></a>

## UNiagaraDataInterfaceGrid2DCollection::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 172 · prototype

```
bool UNiagaraDataInterfaceGrid2DCollection::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0371.md#sym-370938)

<a id="sym-363458"></a>

## UNiagaraDataInterfaceGrid2DCollection::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 173 · prototype

```
void UNiagaraDataInterfaceGrid2DCollection::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0371.md#sym-370941)

<a id="sym-363459"></a>

## UNiagaraDataInterfaceGrid2DCollection::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 174 · prototype

```
bool UNiagaraDataInterfaceGrid2DCollection::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0371.md#sym-370943)

<a id="sym-363460"></a>

## UNiagaraDataInterfaceGrid2DCollection::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 175 · function

```
int32 UNiagaraDataInterfaceGrid2DCollection::PerInstanceDataSize() const
```

Возвращает результат sizeof с аргументами FGrid2DCollectionRWInstanceData_GameThread. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–175

```
175 Возвращает sizeof(FGrid2DCollectionRWInstanceData_GameThread)
```

<a id="sym-363461"></a>

## UNiagaraDataInterfaceGrid2DCollection::PerInstanceTickPostSimulate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 176 · prototype

```
bool UNiagaraDataInterfaceGrid2DCollection::PerInstanceTickPostSimulate(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0371.md#sym-370964)

<a id="sym-363462"></a>

## UNiagaraDataInterfaceGrid2DCollection::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 177 · function

```
bool UNiagaraDataInterfaceGrid2DCollection::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 177–177

```
177 Возвращает true
```

<a id="sym-363463"></a>

## UNiagaraDataInterfaceGrid2DCollection::HasPostSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 178 · function

```
bool UNiagaraDataInterfaceGrid2DCollection::HasPostSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 178–178

```
178 Возвращает true
```

<a id="sym-363464"></a>

## UNiagaraDataInterfaceGrid2DCollection::CanExposeVariables

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 180 · function

```
bool UNiagaraDataInterfaceGrid2DCollection::CanExposeVariables() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 180–180

```
180 Возвращает true
```

<a id="sym-363465"></a>

## UNiagaraDataInterfaceGrid2DCollection::GetExposedVariables

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 181 · prototype

```
void UNiagaraDataInterfaceGrid2DCollection::GetExposedVariables(TArray<FNiagaraVariableBase> & OutVariables) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370945)

<a id="sym-363466"></a>

## UNiagaraDataInterfaceGrid2DCollection::GetExposedVariableValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 182 · prototype

```
bool UNiagaraDataInterfaceGrid2DCollection::GetExposedVariableValue(const FNiagaraVariableBase & InVariable,void * InPerInstanceData,FNiagaraSystemInstance * InSystemInstance,void * OutData) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370946)

<a id="sym-363467"></a>

## UNiagaraDataInterfaceGrid2DCollection::CanRenderVariablesToCanvas

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 184 · function

```
bool UNiagaraDataInterfaceGrid2DCollection::CanRenderVariablesToCanvas() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 184–184

```
184 Возвращает true
```

<a id="sym-363468"></a>

## UNiagaraDataInterfaceGrid2DCollection::GetCanvasVariables

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 185 · prototype

```
void UNiagaraDataInterfaceGrid2DCollection::GetCanvasVariables(TArray<FNiagaraVariableBase> & OutVariables) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370950)

<a id="sym-363469"></a>

## UNiagaraDataInterfaceGrid2DCollection::RenderVariableToCanvas

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 186 · prototype

```
bool UNiagaraDataInterfaceGrid2DCollection::RenderVariableToCanvas(FNiagaraSystemInstanceID SystemInstanceID,FName VariableName,class FCanvas * Canvas,const FIntRect & DrawRect) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370951)

<a id="sym-363470"></a>

## UNiagaraDataInterfaceGrid2DCollection::CollectAttributesForScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 190 · prototype

```
void UNiagaraDataInterfaceGrid2DCollection::CollectAttributesForScript(UNiagaraScript * Script,const FNiagaraScriptRuntimeData & ScriptRuntimeData,const UNiagaraDataInterface * DataInterFace,TArray<FNiagaraVariableBase> & OutVariables,TArray<uint32> & OutVariableOffsets,int32 & TotalAttributes,TArray<FText> * OutWarnings=nullptr)
```

[Разбор связанной реализации](symbols-0371.md#sym-370947)

<a id="sym-363471"></a>

## UNiagaraDataInterfaceGrid2DCollection::FindAttributes

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 193 · prototype

```
void UNiagaraDataInterfaceGrid2DCollection::FindAttributes(TArray<FNiagaraVariableBase> & OutVariables,TArray<uint32> & OutVariableOffsets,int32 & OutNumAttribChannelsFound,TArray<FText> * OutWarnings=nullptr) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370949)

Комментарий исходника

```
Finds all attributes by locating the data interface amongst the parameter stores.
```

<a id="sym-363472"></a>

## UNiagaraDataInterfaceGrid2DCollection::FillTexture2D

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 198 · prototype

```
bool UNiagaraDataInterfaceGrid2DCollection::FillTexture2D(const UNiagaraComponent * Component,UTextureRenderTarget2D * dest,int AttributeIndex)
```

[Разбор связанной реализации](symbols-0371.md#sym-370954)

Комментарий исходника

```
Fills a texture render target 2d with the current data from the simulation
#todo(dmp): this will eventually go away when we formalize how data makes it out of Niagara
```

<a id="sym-363473"></a>

## UNiagaraDataInterfaceGrid2DCollection::FillRawTexture2D

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 201 · prototype

```
bool UNiagaraDataInterfaceGrid2DCollection::FillRawTexture2D(const UNiagaraComponent * Component,UTextureRenderTarget2D * Dest,int & TilesX,int & TilesY)
```

[Разбор связанной реализации](symbols-0371.md#sym-370956)

<a id="sym-363474"></a>

## UNiagaraDataInterfaceGrid2DCollection::GetRawTextureSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 204 · prototype

```
void UNiagaraDataInterfaceGrid2DCollection::GetRawTextureSize(const UNiagaraComponent * Component,int & SizeX,int & SizeY)
```

[Разбор связанной реализации](symbols-0371.md#sym-370958)

<a id="sym-363475"></a>

## UNiagaraDataInterfaceGrid2DCollection::GetTextureSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 207 · prototype

```
void UNiagaraDataInterfaceGrid2DCollection::GetTextureSize(const UNiagaraComponent * Component,int & SizeX,int & SizeY)
```

[Разбор связанной реализации](symbols-0371.md#sym-370959)

<a id="sym-363476"></a>

## UNiagaraDataInterfaceGrid2DCollection::VMGetWorldBBoxSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 209 · prototype

```
void UNiagaraDataInterfaceGrid2DCollection::VMGetWorldBBoxSize(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370960)

<a id="sym-363477"></a>

## UNiagaraDataInterfaceGrid2DCollection::VMGetCellSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 210 · prototype

```
void UNiagaraDataInterfaceGrid2DCollection::VMGetCellSize(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370961)

<a id="sym-363478"></a>

## UNiagaraDataInterfaceGrid2DCollection::VMGetNumCells

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 211 · prototype

```
void UNiagaraDataInterfaceGrid2DCollection::VMGetNumCells(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370962)

<a id="sym-363479"></a>

## UNiagaraDataInterfaceGrid2DCollection::VMSetNumCells

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 212 · prototype

```
void UNiagaraDataInterfaceGrid2DCollection::VMSetNumCells(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0371.md#sym-370963)

<a id="sym-363480"></a>

## UNiagaraDataInterfaceGrid2DCollection::VMGetAttributeIndex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 213 · prototype

```
void UNiagaraDataInterfaceGrid2DCollection::VMGetAttributeIndex(FVectorVMExternalFunctionContext & Context,const FName & InName,int32 NumChannels)
```

[Разбор связанной реализации](symbols-0371.md#sym-370966)

<a id="sym-363481"></a>

## UNiagaraDataInterfaceGrid2DCollection::SupportsSetupAndTeardownHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 281 · function

```
bool UNiagaraDataInterfaceGrid2DCollection::SupportsSetupAndTeardownHLSL() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 281–281

```
281 Возвращает true
```

<a id="sym-363482"></a>

## UNiagaraDataInterfaceGrid2DCollection::GenerateSetupHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 282 · prototype

```
bool UNiagaraDataInterfaceGrid2DCollection::GenerateSetupHLSL(FNiagaraDataInterfaceGPUParamInfo & DIInstanceInfo,TConstArrayView<FNiagaraVariable> InArguments,bool bSpawnOnly,bool bPartialWrites,TArray<FText> & OutErrors,FString & OutHLSL) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370935)

<a id="sym-363483"></a>

## UNiagaraDataInterfaceGrid2DCollection::GenerateTeardownHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 283 · prototype

```
bool UNiagaraDataInterfaceGrid2DCollection::GenerateTeardownHLSL(FNiagaraDataInterfaceGPUParamInfo & DIInstanceInfo,TConstArrayView<FNiagaraVariable> InArguments,bool bSpawnOnly,bool bPartialWrites,TArray<FText> & OutErrors,FString & OutHLSL) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370936)

<a id="sym-363484"></a>

## UNiagaraDataInterfaceGrid2DCollection::SupportsIterationSourceNamespaceAttributesHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 284 · function

```
bool UNiagaraDataInterfaceGrid2DCollection::SupportsIterationSourceNamespaceAttributesHLSL() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 284–284

```
284 Возвращает true
```

<a id="sym-363485"></a>

## UNiagaraDataInterfaceGrid2DCollection::GenerateIterationSourceNamespaceReadAttributesHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 285 · prototype

```
bool UNiagaraDataInterfaceGrid2DCollection::GenerateIterationSourceNamespaceReadAttributesHLSL(FNiagaraDataInterfaceGPUParamInfo & DIInstanceInfo,const FNiagaraVariable & IterationSourceVar,TConstArrayView<FNiagaraVariable> InArguments,TConstArrayView<FNiagaraVariable> InAttributes,TConstArrayView<FString> InAttributeHLSLNames,bool bInSetToDefaults,bool bSpawnOnly,bool bPartialWrites,TArray<FText> & OutErrors,FString & OutHLSL) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370933)

<a id="sym-363486"></a>

## UNiagaraDataInterfaceGrid2DCollection::GenerateIterationSourceNamespaceWriteAttributesHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 286 · prototype

```
bool UNiagaraDataInterfaceGrid2DCollection::GenerateIterationSourceNamespaceWriteAttributesHLSL(FNiagaraDataInterfaceGPUParamInfo & DIInstanceInfo,const FNiagaraVariable & IterationSourceVar,TConstArrayView<FNiagaraVariable> InArguments,TConstArrayView<FNiagaraVariable> InAttributes,TConstArrayView<FString> InAttributeHLSLNames,TConstArrayView<FNiagaraVariable> InAllAttributes,bool bSpawnOnly,bool bPartialWrites,TArray<FText> & OutErrors,FString & OutHLSL) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370934)

<a id="sym-363487"></a>

## UNiagaraDataInterfaceGrid2DCollection::GetComponentCountFromFuncName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 289 · prototype

```
int32 UNiagaraDataInterfaceGrid2DCollection::GetComponentCountFromFuncName(const FName & FuncName)
```

[Разбор связанной реализации](symbols-0371.md#sym-370902)

<a id="sym-363488"></a>

## UNiagaraDataInterfaceGrid2DCollection::GetValueTypeFromFuncName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 290 · prototype

```
FNiagaraTypeDefinition UNiagaraDataInterfaceGrid2DCollection::GetValueTypeFromFuncName(const FName & FuncName)
```

[Разбор связанной реализации](symbols-0371.md#sym-370901)

<a id="sym-363489"></a>

## UNiagaraDataInterfaceGrid2DCollection::CanCreateVarFromFuncName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 291 · prototype

```
bool UNiagaraDataInterfaceGrid2DCollection::CanCreateVarFromFuncName(const FName & FuncName)
```

[Разбор связанной реализации](symbols-0371.md#sym-370900)

<a id="sym-363490"></a>

## UNiagaraDataInterfaceGrid2DCollection::GetSystemInstancesToProxyData_GT

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 293 · function

```
TMap<FNiagaraSystemInstanceID,FGrid2DCollectionRWInstanceData_GameThread * > & UNiagaraDataInterfaceGrid2DCollection::GetSystemInstancesToProxyData_GT()
```

Границы Ctags · строки 293–293

```
293 Возвращает SystemInstancesToProxyData_GT
```

<a id="sym-363491"></a>

## UNiagaraDataInterfaceGrid2DCollection::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 296 · prototype

```
void UNiagaraDataInterfaceGrid2DCollection::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370911)

<a id="sym-363492"></a>

## UNiagaraDataInterfaceGrid2DCollection::WriteSetHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 300 · prototype

```
void UNiagaraDataInterfaceGrid2DCollection::WriteSetHLSL(const FNiagaraDataInterfaceRWAttributeHelper & AttributeHelper,const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,int32 InNumChannels,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0371.md#sym-370920)

<a id="sym-363493"></a>

## UNiagaraDataInterfaceGrid2DCollection::WriteGetHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 301 · prototype

```
void UNiagaraDataInterfaceGrid2DCollection::WriteGetHLSL(const FNiagaraDataInterfaceRWAttributeHelper & AttributeHelper,const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,int32 InNumChannels,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0371.md#sym-370921)

<a id="sym-363494"></a>

## UNiagaraDataInterfaceGrid2DCollection::WriteSampleHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 302 · prototype

```
void UNiagaraDataInterfaceGrid2DCollection::WriteSampleHLSL(const FNiagaraDataInterfaceRWAttributeHelper & AttributeHelper,const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,int32 InNumChannels,bool IsCubic,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0371.md#sym-370922)

<a id="sym-363495"></a>

## UNiagaraDataInterfaceGrid2DCollection::WriteAttributeGetIndexHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 303 · prototype

```
void UNiagaraDataInterfaceGrid2DCollection::WriteAttributeGetIndexHLSL(const FNiagaraDataInterfaceRWAttributeHelper & AttributeHelper,const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,int32 InNumChannels,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0371.md#sym-370923)

<a id="sym-363496"></a>

## UNiagaraDataInterfaceGrid2DCollection::GenerateAttributeIndexHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 305 · prototype

```
FString UNiagaraDataInterfaceGrid2DCollection::GenerateAttributeIndexHLSL(const FNiagaraDataInterfaceRWAttributeHelper & AttributeHelper,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo)
```

[Разбор связанной реализации](symbols-0371.md#sym-370924)

<a id="sym-363497"></a>

## UNiagaraDataInterfaceGrid2DCollection::TypeDefinitionToHLSLTypeString

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 307 · prototype

```
const TCHAR * UNiagaraDataInterfaceGrid2DCollection::TypeDefinitionToHLSLTypeString(const FNiagaraTypeDefinition & InDef) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370925)

<a id="sym-363498"></a>

## UNiagaraDataInterfaceGrid2DCollection::TypeDefinitionToGetFunctionName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 308 · prototype

```
FName UNiagaraDataInterfaceGrid2DCollection::TypeDefinitionToGetFunctionName(const FNiagaraTypeDefinition & InDef) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370926)

<a id="sym-363499"></a>

## UNiagaraDataInterfaceGrid2DCollection::TypeDefinitionToSetFunctionName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 309 · prototype

```
FName UNiagaraDataInterfaceGrid2DCollection::TypeDefinitionToSetFunctionName(const FNiagaraTypeDefinition & InDef) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370927)

<a id="sym-363500"></a>

## UNiagaraDataInterfaceGrid2DCollection::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollection.h, строка 316 · prototype

```
bool UNiagaraDataInterfaceGrid2DCollection::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370937)

Комментарий исходника

```
~ UNiagaraDataInterface interface
```

<a id="sym-363501"></a>

## UNiagaraDataInterfaceGrid2DCollectionReader::Serialize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollectionReader.h, строка 31 · function

```
void UNiagaraDataInterfaceGrid2DCollectionReader::Serialize(FArchive & Ar)
```

Передаёт управление UNiagaraDataInterfaceRWBase::Serialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 31–31

```
31 Вызывает UNiagaraDataInterfaceRWBase::Serialize(Ar)
```

<a id="sym-363502"></a>

## UNiagaraDataInterfaceGrid2DCollectionReader::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollectionReader.h, строка 33 · prototype

```
bool UNiagaraDataInterfaceGrid2DCollectionReader::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370977)

<a id="sym-363503"></a>

## UNiagaraDataInterfaceGrid2DCollectionReader::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollectionReader.h, строка 34 · prototype

```
bool UNiagaraDataInterfaceGrid2DCollectionReader::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0371.md#sym-370979)

<a id="sym-363504"></a>

## UNiagaraDataInterfaceGrid2DCollectionReader::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollectionReader.h, строка 35 · prototype

```
void UNiagaraDataInterfaceGrid2DCollectionReader::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0371.md#sym-370981)

<a id="sym-363505"></a>

## UNiagaraDataInterfaceGrid2DCollectionReader::GetEmitterDependencies

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollectionReader.h, строка 36 · prototype

```
void UNiagaraDataInterfaceGrid2DCollectionReader::GetEmitterDependencies(UNiagaraSystem * Asset,TArray<FVersionedNiagaraEmitter> & Dependencies) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370983)

<a id="sym-363506"></a>

## UNiagaraDataInterfaceGrid2DCollectionReader::PerInstanceTickPostSimulate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollectionReader.h, строка 37 · prototype

```
bool UNiagaraDataInterfaceGrid2DCollectionReader::PerInstanceTickPostSimulate(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0371.md#sym-370985)

<a id="sym-363507"></a>

## UNiagaraDataInterfaceGrid2DCollectionReader::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollectionReader.h, строка 42 · prototype

```
void UNiagaraDataInterfaceGrid2DCollectionReader::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370984)

<a id="sym-363508"></a>

## UNiagaraDataInterfaceGrid2DCollectionReader::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid2DCollectionReader.h, строка 44 · prototype

```
bool UNiagaraDataInterfaceGrid2DCollectionReader::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370978)

<a id="sym-363509"></a>

## FGrid3DCollectionRWInstanceData_GameThread::FindAttributeIndexByName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 51 · prototype

```
int32 FGrid3DCollectionRWInstanceData_GameThread::FindAttributeIndexByName(const FName & InName,int32 NumChannels)
```

[Разбор связанной реализации](symbols-0372.md#sym-371051)

<a id="sym-363510"></a>

## FGrid3DCollectionRWInstanceData_GameThread::UpdateTargetTexture

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 52 · prototype

```
bool FGrid3DCollectionRWInstanceData_GameThread::UpdateTargetTexture(ENiagaraGpuBufferFormat BufferFormat,UObject * Owner)
```

[Разбор связанной реализации](symbols-0372.md#sym-371052)

<a id="sym-363511"></a>

## FGrid3DCollectionRWInstanceData_RenderThread::BeginSimulate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 95 · prototype

```
void FGrid3DCollectionRWInstanceData_RenderThread::BeginSimulate(FRDGBuilder & GraphBuilder,bool RequiresBuffering)
```

[Разбор связанной реализации](symbols-0372.md#sym-371053)

<a id="sym-363512"></a>

## FGrid3DCollectionRWInstanceData_RenderThread::EndSimulate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 96 · prototype

```
void FGrid3DCollectionRWInstanceData_RenderThread::EndSimulate()
```

[Разбор связанной реализации](symbols-0372.md#sym-371054)

<a id="sym-363513"></a>

## FNiagaraDataInterfaceProxyGrid3DCollectionProxy::FNiagaraDataInterfaceProxyGrid3DCollectionProxy

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 101 · function

```
FNiagaraDataInterfaceProxyGrid3DCollectionProxy::FNiagaraDataInterfaceProxyGrid3DCollectionProxy()
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-363514"></a>

## FNiagaraDataInterfaceProxyGrid3DCollectionProxy::ResetData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 103 · prototype

```
void FNiagaraDataInterfaceProxyGrid3DCollectionProxy::ResetData(const FNDIGpuComputeResetContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371055)

<a id="sym-363515"></a>

## FNiagaraDataInterfaceProxyGrid3DCollectionProxy::PreStage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 104 · prototype

```
void FNiagaraDataInterfaceProxyGrid3DCollectionProxy::PreStage(const FNDIGpuComputePreStageContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371056)

<a id="sym-363516"></a>

## FNiagaraDataInterfaceProxyGrid3DCollectionProxy::PostStage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 105 · prototype

```
void FNiagaraDataInterfaceProxyGrid3DCollectionProxy::PostStage(const FNDIGpuComputePostStageContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371057)

<a id="sym-363517"></a>

## FNiagaraDataInterfaceProxyGrid3DCollectionProxy::PostSimulate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 106 · prototype

```
void FNiagaraDataInterfaceProxyGrid3DCollectionProxy::PostSimulate(const FNDIGpuComputePostSimulateContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371058)

<a id="sym-363518"></a>

## FNiagaraDataInterfaceProxyGrid3DCollectionProxy::GetDispatchArgs

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 108 · prototype

```
void FNiagaraDataInterfaceProxyGrid3DCollectionProxy::GetDispatchArgs(const FNDIGpuComputeDispatchArgsGenContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371059)

<a id="sym-363519"></a>

## FNiagaraDataInterfaceParametersCS_Grid3DCollection::DECLARE_TYPE_LAYOUT

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 117 · prototype

```
FNiagaraDataInterfaceParametersCS_Grid3DCollection::DECLARE_TYPE_LAYOUT(FNiagaraDataInterfaceParametersCS_Grid3DCollection,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-363520"></a>

## FNiagaraDataInterfaceParametersCS_Grid3DCollection::LAYOUT_FIELD

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 119 · prototype

```
FNiagaraDataInterfaceParametersCS_Grid3DCollection::LAYOUT_FIELD(TMemoryImageArray<FMemoryImageName>,AttributeNames)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-363521"></a>

## FNiagaraDataInterfaceParametersCS_Grid3DCollection::LAYOUT_FIELD

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 120 · prototype

```
FNiagaraDataInterfaceParametersCS_Grid3DCollection::LAYOUT_FIELD(TMemoryImageArray<uint32>,AttributeChannelCount)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-363522"></a>

## UNiagaraDataInterfaceGrid3DCollection::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 152 · prototype

```
void UNiagaraDataInterfaceGrid3DCollection::PostInitProperties()
```

[Разбор связанной реализации](symbols-0371.md#sym-370992)

<a id="sym-363523"></a>

## UNiagaraDataInterfaceGrid3DCollection::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 156 · prototype

```
void UNiagaraDataInterfaceGrid3DCollection::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0372.md#sym-371004)

Комментарий исходника

```
~ UNiagaraDataInterface interface
VM functionality
```

<a id="sym-363524"></a>

## UNiagaraDataInterfaceGrid3DCollection::GetFeedback

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 159 · prototype

```
void UNiagaraDataInterfaceGrid3DCollection::GetFeedback(UNiagaraSystem * Asset,UNiagaraComponent * Component,TArray<FNiagaraDataInterfaceError> & OutErrors,TArray<FNiagaraDataInterfaceFeedback> & Warnings,TArray<FNiagaraDataInterfaceFeedback> & Info)
```

[Разбор связанной реализации](symbols-0371.md#sym-370995)

<a id="sym-363525"></a>

## UNiagaraDataInterfaceGrid3DCollection::UpgradeFunctionCall

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 164 · prototype

```
bool UNiagaraDataInterfaceGrid3DCollection::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

[Разбор связанной реализации](symbols-0371.md#sym-370996)

<a id="sym-363526"></a>

## UNiagaraDataInterfaceGrid3DCollection::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 167 · prototype

```
bool UNiagaraDataInterfaceGrid3DCollection::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371006)

<a id="sym-363527"></a>

## UNiagaraDataInterfaceGrid3DCollection::ShouldCompile

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 171 · prototype

```
bool UNiagaraDataInterfaceGrid3DCollection::ShouldCompile(EShaderPlatform ShaderPlatform) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370993)

<a id="sym-363528"></a>

## UNiagaraDataInterfaceGrid3DCollection::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 174 · prototype

```
bool UNiagaraDataInterfaceGrid3DCollection::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370994)

<a id="sym-363529"></a>

## UNiagaraDataInterfaceGrid3DCollection::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 175 · prototype

```
void UNiagaraDataInterfaceGrid3DCollection::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371008)

<a id="sym-363530"></a>

## UNiagaraDataInterfaceGrid3DCollection::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 176 · prototype

```
bool UNiagaraDataInterfaceGrid3DCollection::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371021)

<a id="sym-363531"></a>

## UNiagaraDataInterfaceGrid3DCollection::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 178 · prototype

```
void UNiagaraDataInterfaceGrid3DCollection::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371022)

<a id="sym-363532"></a>

## UNiagaraDataInterfaceGrid3DCollection::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 179 · prototype

```
void UNiagaraDataInterfaceGrid3DCollection::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371023)

<a id="sym-363533"></a>

## UNiagaraDataInterfaceGrid3DCollection::CreateShaderStorage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 180 · prototype

```
FNiagaraDataInterfaceParametersCS * UNiagaraDataInterfaceGrid3DCollection::CreateShaderStorage(const FNiagaraDataInterfaceGPUParamInfo & ParameterInfo,const FShaderParameterMap & ParameterMap) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371024)

<a id="sym-363534"></a>

## UNiagaraDataInterfaceGrid3DCollection::GetShaderStorageType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 181 · prototype

```
const FTypeLayoutDesc * UNiagaraDataInterfaceGrid3DCollection::GetShaderStorageType() const
```

[Разбор связанной реализации](symbols-0372.md#sym-371025)

<a id="sym-363535"></a>

## UNiagaraDataInterfaceGrid3DCollection::GetGpuDispatchType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 184 · function

```
ENiagaraGpuDispatchType UNiagaraDataInterfaceGrid3DCollection::GetGpuDispatchType() const
```

AST · строки 184–184

```
184 Возвращает ENiagaraGpuDispatchType::ThreeD
```

<a id="sym-363536"></a>

## UNiagaraDataInterfaceGrid3DCollection::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 187 · function

```
void UNiagaraDataInterfaceGrid3DCollection::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

AST · строки 187–187

```
187 Пустое тело функции.
```

<a id="sym-363537"></a>

## UNiagaraDataInterfaceGrid3DCollection::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 188 · prototype

```
bool UNiagaraDataInterfaceGrid3DCollection::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371030)

<a id="sym-363538"></a>

## UNiagaraDataInterfaceGrid3DCollection::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 189 · prototype

```
void UNiagaraDataInterfaceGrid3DCollection::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371034)

<a id="sym-363539"></a>

## UNiagaraDataInterfaceGrid3DCollection::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 190 · prototype

```
bool UNiagaraDataInterfaceGrid3DCollection::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0372.md#sym-371036)

<a id="sym-363540"></a>

## UNiagaraDataInterfaceGrid3DCollection::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 191 · function

```
int32 UNiagaraDataInterfaceGrid3DCollection::PerInstanceDataSize() const
```

Возвращает результат sizeof с аргументами FGrid3DCollectionRWInstanceData_GameThread. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–191

```
191 Возвращает sizeof(FGrid3DCollectionRWInstanceData_GameThread)
```

<a id="sym-363541"></a>

## UNiagaraDataInterfaceGrid3DCollection::PerInstanceTickPostSimulate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 192 · prototype

```
bool UNiagaraDataInterfaceGrid3DCollection::PerInstanceTickPostSimulate(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0372.md#sym-371047)

<a id="sym-363542"></a>

## UNiagaraDataInterfaceGrid3DCollection::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 193 · function

```
bool UNiagaraDataInterfaceGrid3DCollection::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 193–193

```
193 Возвращает true
```

<a id="sym-363543"></a>

## UNiagaraDataInterfaceGrid3DCollection::HasPostSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 194 · function

```
bool UNiagaraDataInterfaceGrid3DCollection::HasPostSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 194–194

```
194 Возвращает true
```

<a id="sym-363544"></a>

## UNiagaraDataInterfaceGrid3DCollection::CanExposeVariables

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 196 · function

```
bool UNiagaraDataInterfaceGrid3DCollection::CanExposeVariables() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 196–196

```
196 Возвращает true
```

<a id="sym-363545"></a>

## UNiagaraDataInterfaceGrid3DCollection::GetExposedVariables

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 197 · prototype

```
void UNiagaraDataInterfaceGrid3DCollection::GetExposedVariables(TArray<FNiagaraVariableBase> & OutVariables) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371038)

<a id="sym-363546"></a>

## UNiagaraDataInterfaceGrid3DCollection::GetExposedVariableValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 198 · prototype

```
bool UNiagaraDataInterfaceGrid3DCollection::GetExposedVariableValue(const FNiagaraVariableBase & InVariable,void * InPerInstanceData,FNiagaraSystemInstance * InSystemInstance,void * OutData) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371039)

<a id="sym-363547"></a>

## UNiagaraDataInterfaceGrid3DCollection::FillVolumeTexture

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 207 · prototype

```
bool UNiagaraDataInterfaceGrid3DCollection::FillVolumeTexture(const UNiagaraComponent * Component,UVolumeTexture * dest,int AttributeIndex)
```

[Разбор связанной реализации](symbols-0372.md#sym-371040)

<a id="sym-363548"></a>

## UNiagaraDataInterfaceGrid3DCollection::FillRawVolumeTexture

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 210 · prototype

```
bool UNiagaraDataInterfaceGrid3DCollection::FillRawVolumeTexture(const UNiagaraComponent * Component,UVolumeTexture * Dest,int & TilesX,int & TilesY,int & TileZ)
```

[Разбор связанной реализации](symbols-0372.md#sym-371041)

<a id="sym-363549"></a>

## UNiagaraDataInterfaceGrid3DCollection::GetRawTextureSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 213 · prototype

```
void UNiagaraDataInterfaceGrid3DCollection::GetRawTextureSize(const UNiagaraComponent * Component,int & SizeX,int & SizeY,int & SizeZ)
```

[Разбор связанной реализации](symbols-0372.md#sym-371042)

<a id="sym-363550"></a>

## UNiagaraDataInterfaceGrid3DCollection::GetTextureSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 216 · prototype

```
void UNiagaraDataInterfaceGrid3DCollection::GetTextureSize(const UNiagaraComponent * Component,int & SizeX,int & SizeY,int & SizeZ)
```

[Разбор связанной реализации](symbols-0372.md#sym-371043)

<a id="sym-363551"></a>

## UNiagaraDataInterfaceGrid3DCollection::VMGetWorldBBoxSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 218 · prototype

```
void UNiagaraDataInterfaceGrid3DCollection::VMGetWorldBBoxSize(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371044)

<a id="sym-363552"></a>

## UNiagaraDataInterfaceGrid3DCollection::VMGetCellSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 219 · prototype

```
void UNiagaraDataInterfaceGrid3DCollection::VMGetCellSize(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371049)

<a id="sym-363553"></a>

## UNiagaraDataInterfaceGrid3DCollection::VMGetNumCells

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 221 · prototype

```
void UNiagaraDataInterfaceGrid3DCollection::VMGetNumCells(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371005)

<a id="sym-363554"></a>

## UNiagaraDataInterfaceGrid3DCollection::VMSetNumCells

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 222 · prototype

```
void UNiagaraDataInterfaceGrid3DCollection::VMSetNumCells(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371045)

<a id="sym-363555"></a>

## UNiagaraDataInterfaceGrid3DCollection::VMUnitToFloatIndex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 223 · prototype

```
void UNiagaraDataInterfaceGrid3DCollection::VMUnitToFloatIndex(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371046)

<a id="sym-363556"></a>

## UNiagaraDataInterfaceGrid3DCollection::VMGetAttributeIndex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 225 · prototype

```
void UNiagaraDataInterfaceGrid3DCollection::VMGetAttributeIndex(FVectorVMExternalFunctionContext & Context,const FName & InName,int32 NumChannels)
```

[Разбор связанной реализации](symbols-0372.md#sym-371050)

<a id="sym-363557"></a>

## UNiagaraDataInterfaceGrid3DCollection::SupportsSetupAndTeardownHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 314 · function

```
bool UNiagaraDataInterfaceGrid3DCollection::SupportsSetupAndTeardownHLSL() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 314–314

```
314 Возвращает true
```

<a id="sym-363558"></a>

## UNiagaraDataInterfaceGrid3DCollection::GenerateSetupHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 315 · prototype

```
bool UNiagaraDataInterfaceGrid3DCollection::GenerateSetupHLSL(FNiagaraDataInterfaceGPUParamInfo & DIInstanceInfo,TConstArrayView<FNiagaraVariable> InArguments,bool bSpawnOnly,bool bPartialWrites,TArray<FText> & OutErrors,FString & OutHLSL) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371028)

<a id="sym-363559"></a>

## UNiagaraDataInterfaceGrid3DCollection::GenerateTeardownHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 316 · prototype

```
bool UNiagaraDataInterfaceGrid3DCollection::GenerateTeardownHLSL(FNiagaraDataInterfaceGPUParamInfo & DIInstanceInfo,TConstArrayView<FNiagaraVariable> InArguments,bool bSpawnOnly,bool bPartialWrites,TArray<FText> & OutErrors,FString & OutHLSL) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371029)

<a id="sym-363560"></a>

## UNiagaraDataInterfaceGrid3DCollection::SupportsIterationSourceNamespaceAttributesHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 317 · function

```
bool UNiagaraDataInterfaceGrid3DCollection::SupportsIterationSourceNamespaceAttributesHLSL() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 317–317

```
317 Возвращает true
```

<a id="sym-363561"></a>

## UNiagaraDataInterfaceGrid3DCollection::GenerateIterationSourceNamespaceReadAttributesHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 318 · prototype

```
bool UNiagaraDataInterfaceGrid3DCollection::GenerateIterationSourceNamespaceReadAttributesHLSL(FNiagaraDataInterfaceGPUParamInfo & DIInstanceInfo,const FNiagaraVariable & IterationSourceVar,TConstArrayView<FNiagaraVariable> InArguments,TConstArrayView<FNiagaraVariable> InAttributes,TConstArrayView<FString> InAttributeHLSLNames,bool bInSetToDefaults,bool bSpawnOnly,bool bPartialWrites,TArray<FText> & OutErrors,FString & OutHLSL) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371026)

<a id="sym-363562"></a>

## UNiagaraDataInterfaceGrid3DCollection::GenerateIterationSourceNamespaceWriteAttributesHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 319 · prototype

```
bool UNiagaraDataInterfaceGrid3DCollection::GenerateIterationSourceNamespaceWriteAttributesHLSL(FNiagaraDataInterfaceGPUParamInfo & DIInstanceInfo,const FNiagaraVariable & IterationSourceVar,TConstArrayView<FNiagaraVariable> InArguments,TConstArrayView<FNiagaraVariable> InAttributes,TConstArrayView<FString> InAttributeHLSLNames,TConstArrayView<FNiagaraVariable> InAllAttributes,bool bSpawnOnly,bool bPartialWrites,TArray<FText> & OutErrors,FString & OutHLSL) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371027)

<a id="sym-363563"></a>

## UNiagaraDataInterfaceGrid3DCollection::GetComponentCountFromFuncName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 322 · prototype

```
int32 UNiagaraDataInterfaceGrid3DCollection::GetComponentCountFromFuncName(const FName & FuncName)
```

[Разбор связанной реализации](symbols-0371.md#sym-370990)

<a id="sym-363564"></a>

## UNiagaraDataInterfaceGrid3DCollection::GetValueTypeFromFuncName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 323 · prototype

```
FNiagaraTypeDefinition UNiagaraDataInterfaceGrid3DCollection::GetValueTypeFromFuncName(const FName & FuncName)
```

[Разбор связанной реализации](symbols-0371.md#sym-370989)

<a id="sym-363565"></a>

## UNiagaraDataInterfaceGrid3DCollection::CanCreateVarFromFuncName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 324 · prototype

```
bool UNiagaraDataInterfaceGrid3DCollection::CanCreateVarFromFuncName(const FName & FuncName)
```

[Разбор связанной реализации](symbols-0371.md#sym-370988)

<a id="sym-363566"></a>

## UNiagaraDataInterfaceGrid3DCollection::GetSystemInstancesToProxyData_GT

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 326 · function

```
TMap<FNiagaraSystemInstanceID,FGrid3DCollectionRWInstanceData_GameThread * > & UNiagaraDataInterfaceGrid3DCollection::GetSystemInstancesToProxyData_GT()
```

Границы Ctags · строки 326–326

```
326 Возвращает SystemInstancesToProxyData_GT
```

<a id="sym-363567"></a>

## UNiagaraDataInterfaceGrid3DCollection::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 329 · prototype

```
void UNiagaraDataInterfaceGrid3DCollection::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0371.md#sym-370997)

<a id="sym-363568"></a>

## UNiagaraDataInterfaceGrid3DCollection::WriteSetHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 331 · prototype

```
void UNiagaraDataInterfaceGrid3DCollection::WriteSetHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,int32 InNumChannels,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371009)

<a id="sym-363569"></a>

## UNiagaraDataInterfaceGrid3DCollection::WriteSetAtIndexHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 332 · prototype

```
void UNiagaraDataInterfaceGrid3DCollection::WriteSetAtIndexHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int32 InNumChannels,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371011)

<a id="sym-363570"></a>

## UNiagaraDataInterfaceGrid3DCollection::WriteGetHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 333 · prototype

```
void UNiagaraDataInterfaceGrid3DCollection::WriteGetHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,int32 InNumChannels,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371012)

<a id="sym-363571"></a>

## UNiagaraDataInterfaceGrid3DCollection::WriteGetOutputGridHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 334 · prototype

```
void UNiagaraDataInterfaceGrid3DCollection::WriteGetOutputGridHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,int32 InNumChannels,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371013)

<a id="sym-363572"></a>

## UNiagaraDataInterfaceGrid3DCollection::WriteGetAtIndexHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 335 · prototype

```
void UNiagaraDataInterfaceGrid3DCollection::WriteGetAtIndexHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int32 InNumChannels,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371010)

<a id="sym-363573"></a>

## UNiagaraDataInterfaceGrid3DCollection::WriteSampleHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 336 · prototype

```
void UNiagaraDataInterfaceGrid3DCollection::WriteSampleHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,int32 InNumChannels,FString SampleFunction,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371014)

<a id="sym-363574"></a>

## UNiagaraDataInterfaceGrid3DCollection::WriteSampleAtIndexHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 337 · prototype

```
void UNiagaraDataInterfaceGrid3DCollection::WriteSampleAtIndexHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int32 InNumChannels,FString SampleFunction,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371015)

<a id="sym-363575"></a>

## UNiagaraDataInterfaceGrid3DCollection::WriteAttributeGetIndexHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 338 · prototype

```
void UNiagaraDataInterfaceGrid3DCollection::WriteAttributeGetIndexHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,int32 InNumChannels,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371016)

<a id="sym-363576"></a>

## UNiagaraDataInterfaceGrid3DCollection::TypeDefinitionToHLSLTypeString

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 340 · prototype

```
const TCHAR * UNiagaraDataInterfaceGrid3DCollection::TypeDefinitionToHLSLTypeString(const FNiagaraTypeDefinition & InDef) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371017)

<a id="sym-363577"></a>

## UNiagaraDataInterfaceGrid3DCollection::TypeDefinitionToGetFunctionName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 341 · prototype

```
FName UNiagaraDataInterfaceGrid3DCollection::TypeDefinitionToGetFunctionName(const FNiagaraTypeDefinition & InDef) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371018)

<a id="sym-363578"></a>

## UNiagaraDataInterfaceGrid3DCollection::TypeDefinitionToSetFunctionName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 342 · prototype

```
FName UNiagaraDataInterfaceGrid3DCollection::TypeDefinitionToSetFunctionName(const FNiagaraTypeDefinition & InDef) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371019)

<a id="sym-363579"></a>

## UNiagaraDataInterfaceGrid3DCollection::TypeDefinitionToAttributeIndexFunctionName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 343 · prototype

```
FName UNiagaraDataInterfaceGrid3DCollection::TypeDefinitionToAttributeIndexFunctionName(const FNiagaraTypeDefinition & InDef) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371020)

<a id="sym-363580"></a>

## UNiagaraDataInterfaceGrid3DCollection::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 347 · prototype

```
bool UNiagaraDataInterfaceGrid3DCollection::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371007)

Комментарий исходника

```
~ UNiagaraDataInterface interface
```

<a id="sym-363581"></a>

## UNiagaraDataInterfaceGrid3DCollection::FindAttributes

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 356 · prototype

```
void UNiagaraDataInterfaceGrid3DCollection::FindAttributes(TArray<FNiagaraVariableBase> & OutVariables,TArray<uint32> & OutVariableOffsets,int32 & OutNumAttribChannelsFound,TArray<FText> * OutWarnings=nullptr) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371060)

Комментарий исходника

```
Finds all attributes by locating the data interface amongst the parameter stores.
```

<a id="sym-363582"></a>

## UNiagaraDataInterfaceGrid3DCollection::CollectAttributesForScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollection.h, строка 358 · prototype

```
void UNiagaraDataInterfaceGrid3DCollection::CollectAttributesForScript(UNiagaraScript * Script,const FNiagaraScriptRuntimeData & ScriptRuntimeData,const UNiagaraDataInterface * DataInterface,TArray<FNiagaraVariableBase> & OutVariables,TArray<uint32> & OutVariableOffsets,int32 & TotalAttributes,TArray<FText> * OutWarnings=nullptr)
```

[Разбор связанной реализации](symbols-0372.md#sym-371061)

<a id="sym-363583"></a>

## UNiagaraDataInterfaceGrid3DCollectionReader::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollectionReader.h, строка 30 · prototype

```
bool UNiagaraDataInterfaceGrid3DCollectionReader::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371064)

<a id="sym-363584"></a>

## UNiagaraDataInterfaceGrid3DCollectionReader::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollectionReader.h, строка 31 · prototype

```
bool UNiagaraDataInterfaceGrid3DCollectionReader::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371066)

<a id="sym-363585"></a>

## UNiagaraDataInterfaceGrid3DCollectionReader::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollectionReader.h, строка 32 · prototype

```
void UNiagaraDataInterfaceGrid3DCollectionReader::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371068)

<a id="sym-363586"></a>

## UNiagaraDataInterfaceGrid3DCollectionReader::GetEmitterDependencies

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollectionReader.h, строка 33 · prototype

```
void UNiagaraDataInterfaceGrid3DCollectionReader::GetEmitterDependencies(UNiagaraSystem * Asset,TArray<FVersionedNiagaraEmitter> & Dependencies) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371070)

<a id="sym-363587"></a>

## UNiagaraDataInterfaceGrid3DCollectionReader::PerInstanceTickPostSimulate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollectionReader.h, строка 34 · prototype

```
bool UNiagaraDataInterfaceGrid3DCollectionReader::PerInstanceTickPostSimulate(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0372.md#sym-371072)

<a id="sym-363588"></a>

## UNiagaraDataInterfaceGrid3DCollectionReader::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollectionReader.h, строка 39 · prototype

```
void UNiagaraDataInterfaceGrid3DCollectionReader::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371071)

<a id="sym-363589"></a>

## UNiagaraDataInterfaceGrid3DCollectionReader::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceGrid3DCollectionReader.h, строка 41 · prototype

```
bool UNiagaraDataInterfaceGrid3DCollectionReader::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371065)

<a id="sym-363590"></a>

## UNiagaraDataInterfaceIntRenderTarget2D::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceIntRenderTarget2D.h, строка 23 · prototype

```
void UNiagaraDataInterfaceIntRenderTarget2D::PostInitProperties()
```

[Разбор связанной реализации](symbols-0372.md#sym-371113)

<a id="sym-363591"></a>

## UNiagaraDataInterfaceIntRenderTarget2D::CanBeInCluster

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceIntRenderTarget2D.h, строка 24 · function

```
bool UNiagaraDataInterfaceIntRenderTarget2D::CanBeInCluster() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–24

```
24 Возвращает false
```

<a id="sym-363592"></a>

## UNiagaraDataInterfaceIntRenderTarget2D::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceIntRenderTarget2D.h, строка 27 · function

```
bool UNiagaraDataInterfaceIntRenderTarget2D::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-363593"></a>

## UNiagaraDataInterfaceIntRenderTarget2D::UpgradeFunctionCall

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceIntRenderTarget2D.h, строка 29 · prototype

```
bool UNiagaraDataInterfaceIntRenderTarget2D::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

[Разбор связанной реализации](symbols-0372.md#sym-371115)

<a id="sym-363594"></a>

## UNiagaraDataInterfaceIntRenderTarget2D::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceIntRenderTarget2D.h, строка 31 · prototype

```
void UNiagaraDataInterfaceIntRenderTarget2D::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0372.md#sym-371116)

<a id="sym-363595"></a>

## UNiagaraDataInterfaceIntRenderTarget2D::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceIntRenderTarget2D.h, строка 33 · prototype

```
bool UNiagaraDataInterfaceIntRenderTarget2D::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371119)

<a id="sym-363596"></a>

## UNiagaraDataInterfaceIntRenderTarget2D::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceIntRenderTarget2D.h, строка 34 · prototype

```
bool UNiagaraDataInterfaceIntRenderTarget2D::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371120)

<a id="sym-363597"></a>

## UNiagaraDataInterfaceIntRenderTarget2D::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceIntRenderTarget2D.h, строка 37 · prototype

```
bool UNiagaraDataInterfaceIntRenderTarget2D::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371121)

<a id="sym-363598"></a>

## UNiagaraDataInterfaceIntRenderTarget2D::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceIntRenderTarget2D.h, строка 38 · prototype

```
void UNiagaraDataInterfaceIntRenderTarget2D::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371122)

<a id="sym-363599"></a>

## UNiagaraDataInterfaceIntRenderTarget2D::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceIntRenderTarget2D.h, строка 39 · prototype

```
bool UNiagaraDataInterfaceIntRenderTarget2D::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371123)

<a id="sym-363600"></a>

## UNiagaraDataInterfaceIntRenderTarget2D::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceIntRenderTarget2D.h, строка 41 · prototype

```
void UNiagaraDataInterfaceIntRenderTarget2D::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371124)

<a id="sym-363601"></a>

## UNiagaraDataInterfaceIntRenderTarget2D::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceIntRenderTarget2D.h, строка 42 · prototype

```
void UNiagaraDataInterfaceIntRenderTarget2D::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371125)

<a id="sym-363602"></a>

## UNiagaraDataInterfaceIntRenderTarget2D::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceIntRenderTarget2D.h, строка 44 · function

```
void UNiagaraDataInterfaceIntRenderTarget2D::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-363603"></a>

## UNiagaraDataInterfaceIntRenderTarget2D::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceIntRenderTarget2D.h, строка 45 · prototype

```
bool UNiagaraDataInterfaceIntRenderTarget2D::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371126)

<a id="sym-363604"></a>

## UNiagaraDataInterfaceIntRenderTarget2D::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceIntRenderTarget2D.h, строка 46 · prototype

```
void UNiagaraDataInterfaceIntRenderTarget2D::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371128)

<a id="sym-363605"></a>

## UNiagaraDataInterfaceIntRenderTarget2D::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceIntRenderTarget2D.h, строка 47 · prototype

```
int32 UNiagaraDataInterfaceIntRenderTarget2D::PerInstanceDataSize() const
```

[Разбор связанной реализации](symbols-0372.md#sym-371132)

<a id="sym-363606"></a>

## UNiagaraDataInterfaceIntRenderTarget2D::PerInstanceTickPostSimulate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceIntRenderTarget2D.h, строка 48 · prototype

```
bool UNiagaraDataInterfaceIntRenderTarget2D::PerInstanceTickPostSimulate(void * PerInstanceData,FNiagaraSystemInstance * InSystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0372.md#sym-371133)

<a id="sym-363607"></a>

## UNiagaraDataInterfaceIntRenderTarget2D::HasPostSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceIntRenderTarget2D.h, строка 49 · function

```
bool UNiagaraDataInterfaceIntRenderTarget2D::HasPostSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-363608"></a>

## UNiagaraDataInterfaceIntRenderTarget2D::CanExposeVariables

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceIntRenderTarget2D.h, строка 51 · function

```
bool UNiagaraDataInterfaceIntRenderTarget2D::CanExposeVariables() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-363609"></a>

## UNiagaraDataInterfaceIntRenderTarget2D::GetExposedVariables

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceIntRenderTarget2D.h, строка 52 · prototype

```
void UNiagaraDataInterfaceIntRenderTarget2D::GetExposedVariables(TArray<FNiagaraVariableBase> & OutVariables) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371130)

<a id="sym-363610"></a>

## UNiagaraDataInterfaceIntRenderTarget2D::GetExposedVariableValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceIntRenderTarget2D.h, строка 53 · prototype

```
bool UNiagaraDataInterfaceIntRenderTarget2D::GetExposedVariableValue(const FNiagaraVariableBase & InVariable,void * InPerInstanceData,FNiagaraSystemInstance * InSystemInstance,void * OutData) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371131)

<a id="sym-363611"></a>

## UNiagaraDataInterfaceIntRenderTarget2D::UpdateInstanceTexture

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceIntRenderTarget2D.h, строка 56 · prototype

```
bool UNiagaraDataInterfaceIntRenderTarget2D::UpdateInstanceTexture(FNiagaraSystemInstance * SystemInstance,struct FNDIIntRenderTarget2DInstanceData_GameThread * InstanceData)
```

[Разбор связанной реализации](symbols-0372.md#sym-371135)

<a id="sym-363612"></a>

## UNiagaraDataInterfaceIntRenderTarget2D::VMGetSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceIntRenderTarget2D.h, строка 58 · prototype

```
void UNiagaraDataInterfaceIntRenderTarget2D::VMGetSize(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371136)

<a id="sym-363613"></a>

## UNiagaraDataInterfaceIntRenderTarget2D::VMSetSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceIntRenderTarget2D.h, строка 59 · prototype

```
void UNiagaraDataInterfaceIntRenderTarget2D::VMSetSize(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371137)

<a id="sym-363614"></a>

## UNiagaraDataInterfaceIntRenderTarget2D::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceIntRenderTarget2D.h, строка 78 · prototype

```
void UNiagaraDataInterfaceIntRenderTarget2D::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371114)

<a id="sym-363615"></a>

## UNiagaraDataInterfaceLandscape::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceLandscape.h, строка 58 · prototype

```
void UNiagaraDataInterfaceLandscape::PostInitProperties()
```

[Разбор связанной реализации](symbols-0372.md#sym-371213)

Комментарий исходника

```
UObject Interface
```

<a id="sym-363616"></a>

## UNiagaraDataInterfaceLandscape::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceLandscape.h, строка 62 · function

```
bool UNiagaraDataInterfaceLandscape::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Результат определяет оператор == для левого операнда Target и правого операнда ENiagaraSimTarget::GPUComputeSim.

AST · строки 62–62

```
62 Возвращает Target == ENiagaraSimTarget::GPUComputeSim
```

<a id="sym-363617"></a>

## UNiagaraDataInterfaceLandscape::UpgradeFunctionCall

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceLandscape.h, строка 64 · prototype

```
bool UNiagaraDataInterfaceLandscape::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

[Разбор связанной реализации](symbols-0372.md#sym-371220)

<a id="sym-363618"></a>

## UNiagaraDataInterfaceLandscape::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceLandscape.h, строка 66 · prototype

```
bool UNiagaraDataInterfaceLandscape::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371215)

<a id="sym-363619"></a>

## UNiagaraDataInterfaceLandscape::DrawDebugHud

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceLandscape.h, строка 70 · prototype

```
void UNiagaraDataInterfaceLandscape::DrawDebugHud(FNDIDrawDebugHudContext & DebugHudContext) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371216)

<a id="sym-363620"></a>

## UNiagaraDataInterfaceLandscape::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceLandscape.h, строка 75 · prototype

```
void UNiagaraDataInterfaceLandscape::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371226)

<a id="sym-363621"></a>

## UNiagaraDataInterfaceLandscape::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceLandscape.h, строка 76 · prototype

```
bool UNiagaraDataInterfaceLandscape::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371227)

<a id="sym-363622"></a>

## UNiagaraDataInterfaceLandscape::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceLandscape.h, строка 77 · prototype

```
bool UNiagaraDataInterfaceLandscape::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371225)

<a id="sym-363623"></a>

## UNiagaraDataInterfaceLandscape::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceLandscape.h, строка 79 · prototype

```
void UNiagaraDataInterfaceLandscape::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371228)

<a id="sym-363624"></a>

## UNiagaraDataInterfaceLandscape::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceLandscape.h, строка 80 · prototype

```
void UNiagaraDataInterfaceLandscape::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371229)

<a id="sym-363625"></a>

## UNiagaraDataInterfaceLandscape::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceLandscape.h, строка 82 · prototype

```
void UNiagaraDataInterfaceLandscape::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371224)

<a id="sym-363626"></a>

## UNiagaraDataInterfaceLandscape::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceLandscape.h, строка 83 · prototype

```
bool UNiagaraDataInterfaceLandscape::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371230)

<a id="sym-363627"></a>

## UNiagaraDataInterfaceLandscape::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceLandscape.h, строка 84 · prototype

```
void UNiagaraDataInterfaceLandscape::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371232)

<a id="sym-363628"></a>

## UNiagaraDataInterfaceLandscape::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceLandscape.h, строка 85 · prototype

```
int32 UNiagaraDataInterfaceLandscape::PerInstanceDataSize() const
```

[Разбор связанной реализации](symbols-0372.md#sym-371234)

<a id="sym-363629"></a>

## UNiagaraDataInterfaceLandscape::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceLandscape.h, строка 86 · prototype

```
bool UNiagaraDataInterfaceLandscape::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0372.md#sym-371235)

<a id="sym-363630"></a>

## UNiagaraDataInterfaceLandscape::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceLandscape.h, строка 87 · function

```
bool UNiagaraDataInterfaceLandscape::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 87–87

```
87 Возвращает true
```

<a id="sym-363631"></a>

## UNiagaraDataInterfaceLandscape::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceLandscape.h, строка 89 · prototype

```
void UNiagaraDataInterfaceLandscape::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * PerInstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0372.md#sym-371221)

<a id="sym-363632"></a>

## UNiagaraDataInterfaceLandscape::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceLandscape.h, строка 93 · prototype

```
void UNiagaraDataInterfaceLandscape::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371219)

<a id="sym-363633"></a>

## UNiagaraDataInterfaceLandscape::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceLandscape.h, строка 95 · prototype

```
bool UNiagaraDataInterfaceLandscape::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371214)

<a id="sym-363634"></a>

## UNiagaraDataInterfaceLandscape::ApplyLandscape

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceLandscape.h, строка 96 · prototype

```
void UNiagaraDataInterfaceLandscape::ApplyLandscape(const FNiagaraSystemInstance & SystemInstance,FNDILandscapeData_GameThread & InstanceData) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371237)

<a id="sym-363635"></a>

## UNiagaraDataInterfaceLandscape::GetLandscape

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceLandscape.h, строка 97 · prototype

```
ALandscape * UNiagaraDataInterfaceLandscape::GetLandscape(const FNiagaraSystemInstance & SystemInstance,FNDILandscapeData_GameThread & Hint) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371238)

<a id="sym-363636"></a>

## UNiagaraDataInterfaceLandscape::VMGenerateRvtFeedback

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceLandscape.h, строка 99 · prototype

```
void UNiagaraDataInterfaceLandscape::VMGenerateRvtFeedback(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371223)

<a id="sym-363637"></a>

## FMeshTriCoordinate::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceMeshCommon.h, строка 14 · prototype

```
FMeshTriCoordinate::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-363638"></a>

## FMeshTriCoordinate::FMeshTriCoordinate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceMeshCommon.h, строка 22 · function

```
FMeshTriCoordinate::FMeshTriCoordinate()
```

AST · строки 22–25

```
23 Инициализирует — : Tri(INDEX_NONE) , BaryCoord(FVector3f::ZeroVector)
25 Пустое тело функции.
```

<a id="sym-363639"></a>

## FMeshTriCoordinate::FMeshTriCoordinate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceMeshCommon.h, строка 27 · function

```
FMeshTriCoordinate::FMeshTriCoordinate(int32 InTri,FVector3f InBaryCoord)
```

AST · строки 27–30

```
28 Инициализирует — : Tri(InTri) , BaryCoord(InBaryCoord)
30 Пустое тело функции.
```

<a id="sym-363640"></a>

## RandomBarycentricCoord

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceMeshCommon.h, строка 33 · function

```
FVector3f RandomBarycentricCoord(FRandomStream & RandStream)
```

AST · строки 33–41

```
37 Объявляет — float r0 = RandStream.GetFraction();
38 Объявляет — float r1 = RandStream.GetFraction();
39 Объявляет — float sqrt0 = FMath::Sqrt(r0);
40 Возвращает FVector3f(1.0f - sqrt0, sqrt0 * (1.0f - r1), r1 * sqrt0)
```

<a id="sym-363641"></a>

## BarycentricInterpolate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceMeshCommon.h, строка 44 · function

```
T BarycentricInterpolate(float BaryX,float BaryY,float BaryZ,T V0,T V1,T V2)
```

AST · строки 44–47

```
46 Возвращает V0 * BaryX + V1 * BaryY + V2 * BaryZ
```

<a id="sym-363642"></a>

## BarycentricInterpolate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceMeshCommon.h, строка 50 · function

```
FVector4 BarycentricInterpolate(float BaryX,float BaryY,float BaryZ,const FVector4 & V0,const FVector4 & V1,const FVector4 & V2)
```

AST · строки 50–53

```
52 Возвращает V0 * BaryX + V1 * BaryY + V2 * BaryZ
```

<a id="sym-363643"></a>

## BarycentricInterpolate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceMeshCommon.h, строка 56 · function

```
T BarycentricInterpolate(FVector3f BaryCoord,T V0,T V1,T V2)
```

AST · строки 56–59

```
58 Возвращает V0 * BaryCoord.X + V1 * BaryCoord.Y + V2 * BaryCoord.Z
```

<a id="sym-363644"></a>

## BarycentricInterpolate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceMeshCommon.h, строка 62 · function

```
FVector4 BarycentricInterpolate(FVector3f BaryCoord,const FVector4 & V0,const FVector4 & V1,const FVector4 & V2)
```

AST · строки 62–65

```
64 Возвращает V0 * BaryCoord.X + V1 * BaryCoord.Y + V2 * BaryCoord.Z
```

<a id="sym-363645"></a>

## UNiagaraDataInterfaceMeshRendererInfo::GetMeshRenderer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceMeshRendererInfo.h, строка 26 · function

```
UNiagaraMeshRendererProperties * UNiagaraDataInterfaceMeshRendererInfo::GetMeshRenderer() const
```

AST · строки 26–26

```
26 Возвращает MeshRenderer
```

<a id="sym-363646"></a>

## UNiagaraDataInterfaceMeshRendererInfo::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceMeshRendererInfo.h, строка 29 · prototype

```
void UNiagaraDataInterfaceMeshRendererInfo::PostInitProperties()
```

[Разбор связанной реализации](symbols-0372.md#sym-371306)

Комментарий исходника

```
UObject Interface
```

<a id="sym-363647"></a>

## UNiagaraDataInterfaceMeshRendererInfo::PostLoad

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceMeshRendererInfo.h, строка 30 · prototype

```
void UNiagaraDataInterfaceMeshRendererInfo::PostLoad()
```

[Разбор связанной реализации](symbols-0372.md#sym-371307)

<a id="sym-363648"></a>

## UNiagaraDataInterfaceMeshRendererInfo::BeginDestroy

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceMeshRendererInfo.h, строка 31 · prototype

```
void UNiagaraDataInterfaceMeshRendererInfo::BeginDestroy()
```

[Разбор связанной реализации](symbols-0372.md#sym-371308)

<a id="sym-363649"></a>

## UNiagaraDataInterfaceMeshRendererInfo::PreEditChange

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceMeshRendererInfo.h, строка 33 · prototype

```
void UNiagaraDataInterfaceMeshRendererInfo::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0372.md#sym-371309)

<a id="sym-363650"></a>

## UNiagaraDataInterfaceMeshRendererInfo::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceMeshRendererInfo.h, строка 34 · prototype

```
void UNiagaraDataInterfaceMeshRendererInfo::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0372.md#sym-371310)

<a id="sym-363651"></a>

## UNiagaraDataInterfaceMeshRendererInfo::OnMeshRendererChanged

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceMeshRendererInfo.h, строка 38 · prototype

```
void UNiagaraDataInterfaceMeshRendererInfo::OnMeshRendererChanged(UNiagaraMeshRendererProperties * NewMeshRenderer)
```

[Разбор связанной реализации](symbols-0372.md#sym-371311)

<a id="sym-363652"></a>

## UNiagaraDataInterfaceMeshRendererInfo::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceMeshRendererInfo.h, строка 41 · prototype

```
void UNiagaraDataInterfaceMeshRendererInfo::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0372.md#sym-371314)

Комментарий исходника

```
UNiagaraDataInterface Interface
```

<a id="sym-363653"></a>

## UNiagaraDataInterfaceMeshRendererInfo::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceMeshRendererInfo.h, строка 42 · prototype

```
bool UNiagaraDataInterfaceMeshRendererInfo::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371315)

<a id="sym-363654"></a>

## UNiagaraDataInterfaceMeshRendererInfo::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceMeshRendererInfo.h, строка 44 · prototype

```
bool UNiagaraDataInterfaceMeshRendererInfo::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371316)

<a id="sym-363655"></a>

## UNiagaraDataInterfaceMeshRendererInfo::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceMeshRendererInfo.h, строка 45 · prototype

```
void UNiagaraDataInterfaceMeshRendererInfo::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371317)

<a id="sym-363656"></a>

## UNiagaraDataInterfaceMeshRendererInfo::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceMeshRendererInfo.h, строка 46 · prototype

```
bool UNiagaraDataInterfaceMeshRendererInfo::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371318)

<a id="sym-363657"></a>

## UNiagaraDataInterfaceMeshRendererInfo::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceMeshRendererInfo.h, строка 48 · prototype

```
void UNiagaraDataInterfaceMeshRendererInfo::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371319)

<a id="sym-363658"></a>

## UNiagaraDataInterfaceMeshRendererInfo::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceMeshRendererInfo.h, строка 49 · prototype

```
void UNiagaraDataInterfaceMeshRendererInfo::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371320)

<a id="sym-363659"></a>

## UNiagaraDataInterfaceMeshRendererInfo::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceMeshRendererInfo.h, строка 51 · function

```
bool UNiagaraDataInterfaceMeshRendererInfo::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-363660"></a>

## UNiagaraDataInterfaceMeshRendererInfo::UpgradeFunctionCall

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceMeshRendererInfo.h, строка 53 · prototype

```
bool UNiagaraDataInterfaceMeshRendererInfo::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

[Разбор связанной реализации](symbols-0372.md#sym-371321)

<a id="sym-363661"></a>

## UNiagaraDataInterfaceMeshRendererInfo::GetFeedback

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceMeshRendererInfo.h, строка 54 · prototype

```
void UNiagaraDataInterfaceMeshRendererInfo::GetFeedback(UNiagaraSystem * InAsset,UNiagaraComponent * InComponent,TArray<FNiagaraDataInterfaceError> & OutErrors,TArray<FNiagaraDataInterfaceFeedback> & OutWarnings,TArray<FNiagaraDataInterfaceFeedback> & OutInfo)
```

[Разбор связанной реализации](symbols-0372.md#sym-371322)

<a id="sym-363662"></a>

## UNiagaraDataInterfaceMeshRendererInfo::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceMeshRendererInfo.h, строка 60 · prototype

```
void UNiagaraDataInterfaceMeshRendererInfo::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371313)

<a id="sym-363663"></a>

## UNiagaraDataInterfaceMeshRendererInfo::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceMeshRendererInfo.h, строка 62 · prototype

```
bool UNiagaraDataInterfaceMeshRendererInfo::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371325)

<a id="sym-363664"></a>

## UNiagaraDataInterfaceMeshRendererInfo::PushToRenderThreadImpl

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceMeshRendererInfo.h, строка 63 · prototype

```
void UNiagaraDataInterfaceMeshRendererInfo::PushToRenderThreadImpl()
```

[Разбор связанной реализации](symbols-0372.md#sym-371326)

<a id="sym-363665"></a>

## UNiagaraDataInterfaceMeshRendererInfo::UpdateCachedData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceMeshRendererInfo.h, строка 64 · prototype

```
void UNiagaraDataInterfaceMeshRendererInfo::UpdateCachedData()
```

[Разбор связанной реализации](symbols-0372.md#sym-371328)

<a id="sym-363666"></a>

## UNiagaraDataInterfaceMeshRendererInfo::VMGetNumMeshes

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceMeshRendererInfo.h, строка 66 · prototype

```
void UNiagaraDataInterfaceMeshRendererInfo::VMGetNumMeshes(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371329)

<a id="sym-363667"></a>

## UNiagaraDataInterfaceMeshRendererInfo::VMGetMeshLocalBounds

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceMeshRendererInfo.h, строка 67 · prototype

```
void UNiagaraDataInterfaceMeshRendererInfo::VMGetMeshLocalBounds(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371330)

<a id="sym-363668"></a>

## UNiagaraDataInterfaceMeshRendererInfo::VMGetSubUVDetails

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceMeshRendererInfo.h, строка 68 · prototype

```
void UNiagaraDataInterfaceMeshRendererInfo::VMGetSubUVDetails(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371331)

<a id="sym-363669"></a>

## FNDINeighborGrid3DInstanceData_RT::ResizeBuffers

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborGrid3D.h, строка 29 · prototype

```
void FNDINeighborGrid3DInstanceData_RT::ResizeBuffers(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0372.md#sym-371332)

<a id="sym-363670"></a>

## FNiagaraDataInterfaceProxyNeighborGrid3D::ResetData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborGrid3D.h, строка 45 · prototype

```
void FNiagaraDataInterfaceProxyNeighborGrid3D::ResetData(const FNDIGpuComputeResetContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371353)

<a id="sym-363671"></a>

## FNiagaraDataInterfaceProxyNeighborGrid3D::PreStage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborGrid3D.h, строка 46 · prototype

```
void FNiagaraDataInterfaceProxyNeighborGrid3D::PreStage(const FNDIGpuComputePreStageContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371354)

<a id="sym-363672"></a>

## FNiagaraDataInterfaceProxyNeighborGrid3D::PostSimulate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborGrid3D.h, строка 47 · prototype

```
void FNiagaraDataInterfaceProxyNeighborGrid3D::PostSimulate(const FNDIGpuComputePostSimulateContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371355)

<a id="sym-363673"></a>

## FNiagaraDataInterfaceProxyNeighborGrid3D::ConsumePerInstanceDataFromGameThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborGrid3D.h, строка 49 · function

```
void FNiagaraDataInterfaceProxyNeighborGrid3D::ConsumePerInstanceDataFromGameThread(void * PerInstanceData,const FNiagaraSystemInstanceID & Instance)
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-363674"></a>

## FNiagaraDataInterfaceProxyNeighborGrid3D::PerInstanceDataPassedToRenderThreadSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborGrid3D.h, строка 50 · function

```
int32 FNiagaraDataInterfaceProxyNeighborGrid3D::PerInstanceDataPassedToRenderThreadSize() const
```

AST · строки 50–50

```
50 Возвращает 0
```

<a id="sym-363675"></a>

## FNiagaraDataInterfaceProxyNeighborGrid3D::GetDispatchArgs

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborGrid3D.h, строка 52 · prototype

```
void FNiagaraDataInterfaceProxyNeighborGrid3D::GetDispatchArgs(const FNDIGpuComputeDispatchArgsGenContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371356)

<a id="sym-363676"></a>

## UNiagaraDataInterfaceNeighborGrid3D::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborGrid3D.h, строка 81 · function

```
void UNiagaraDataInterfaceNeighborGrid3D::PostInitProperties()
```

AST · строки 81–91

```
83 Вызывает Super::PostInitProperties()
86 Если (HasAnyFlags(RF_ClassDefaultObject))
88   Объявляет — ENiagaraTypeRegistryFlags Flags = ENiagaraTypeRegistryFlags::AllowAnyVariable | ENiagaraTypeRegistryFlags::AllowParameter;
89   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(GetClass()), Flags)
```

<a id="sym-363677"></a>

## UNiagaraDataInterfaceNeighborGrid3D::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborGrid3D.h, строка 95 · prototype

```
void UNiagaraDataInterfaceNeighborGrid3D::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0372.md#sym-371336)

Комментарий исходника

```
~ UNiagaraDataInterface interface
VM functionality
```

<a id="sym-363678"></a>

## UNiagaraDataInterfaceNeighborGrid3D::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborGrid3D.h, строка 97 · prototype

```
bool UNiagaraDataInterfaceNeighborGrid3D::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371340)

<a id="sym-363679"></a>

## UNiagaraDataInterfaceNeighborGrid3D::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborGrid3D.h, строка 101 · prototype

```
bool UNiagaraDataInterfaceNeighborGrid3D::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371341)

<a id="sym-363680"></a>

## UNiagaraDataInterfaceNeighborGrid3D::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborGrid3D.h, строка 102 · prototype

```
void UNiagaraDataInterfaceNeighborGrid3D::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371342)

<a id="sym-363681"></a>

## UNiagaraDataInterfaceNeighborGrid3D::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborGrid3D.h, строка 103 · prototype

```
bool UNiagaraDataInterfaceNeighborGrid3D::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371343)

<a id="sym-363682"></a>

## UNiagaraDataInterfaceNeighborGrid3D::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborGrid3D.h, строка 105 · prototype

```
void UNiagaraDataInterfaceNeighborGrid3D::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371344)

<a id="sym-363683"></a>

## UNiagaraDataInterfaceNeighborGrid3D::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborGrid3D.h, строка 106 · prototype

```
void UNiagaraDataInterfaceNeighborGrid3D::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371345)

<a id="sym-363684"></a>

## UNiagaraDataInterfaceNeighborGrid3D::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborGrid3D.h, строка 108 · function

```
void UNiagaraDataInterfaceNeighborGrid3D::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

AST · строки 108–108

```
108 Пустое тело функции.
```

<a id="sym-363685"></a>

## UNiagaraDataInterfaceNeighborGrid3D::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborGrid3D.h, строка 109 · prototype

```
bool UNiagaraDataInterfaceNeighborGrid3D::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371346)

<a id="sym-363686"></a>

## UNiagaraDataInterfaceNeighborGrid3D::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborGrid3D.h, строка 110 · prototype

```
void UNiagaraDataInterfaceNeighborGrid3D::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371351)

<a id="sym-363687"></a>

## UNiagaraDataInterfaceNeighborGrid3D::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborGrid3D.h, строка 111 · function

```
bool UNiagaraDataInterfaceNeighborGrid3D::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 111–111

```
111 Возвращает false
```

<a id="sym-363688"></a>

## UNiagaraDataInterfaceNeighborGrid3D::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborGrid3D.h, строка 112 · function

```
int32 UNiagaraDataInterfaceNeighborGrid3D::PerInstanceDataSize() const
```

Возвращает результат sizeof с аргументами FNDINeighborGrid3DInstanceData_GT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает sizeof(FNDINeighborGrid3DInstanceData_GT)
```

<a id="sym-363689"></a>

## UNiagaraDataInterfaceNeighborGrid3D::PerInstanceTickPostSimulate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborGrid3D.h, строка 113 · prototype

```
bool UNiagaraDataInterfaceNeighborGrid3D::PerInstanceTickPostSimulate(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0372.md#sym-371349)

<a id="sym-363690"></a>

## UNiagaraDataInterfaceNeighborGrid3D::HasPostSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborGrid3D.h, строка 114 · function

```
bool UNiagaraDataInterfaceNeighborGrid3D::HasPostSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 114–114

```
114 Возвращает true
```

<a id="sym-363691"></a>

## UNiagaraDataInterfaceNeighborGrid3D::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborGrid3D.h, строка 115 · function

```
bool UNiagaraDataInterfaceNeighborGrid3D::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 115–115

```
115 Возвращает true
```

<a id="sym-363692"></a>

## UNiagaraDataInterfaceNeighborGrid3D::GetWorldBBoxSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborGrid3D.h, строка 118 · prototype

```
void UNiagaraDataInterfaceNeighborGrid3D::GetWorldBBoxSize(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371337)

<a id="sym-363693"></a>

## UNiagaraDataInterfaceNeighborGrid3D::GetNumCells

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborGrid3D.h, строка 119 · prototype

```
void UNiagaraDataInterfaceNeighborGrid3D::GetNumCells(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371338)

<a id="sym-363694"></a>

## UNiagaraDataInterfaceNeighborGrid3D::GetMaxNeighborsPerCell

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborGrid3D.h, строка 120 · prototype

```
void UNiagaraDataInterfaceNeighborGrid3D::GetMaxNeighborsPerCell(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371339)

<a id="sym-363695"></a>

## UNiagaraDataInterfaceNeighborGrid3D::SetNumCells

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborGrid3D.h, строка 121 · prototype

```
void UNiagaraDataInterfaceNeighborGrid3D::SetNumCells(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371348)

<a id="sym-363696"></a>

## UNiagaraDataInterfaceNeighborGrid3D::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborGrid3D.h, строка 129 · prototype

```
void UNiagaraDataInterfaceNeighborGrid3D::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371334)

<a id="sym-363697"></a>

## UNiagaraDataInterfaceNeighborGrid3D::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborGrid3D.h, строка 131 · prototype

```
bool UNiagaraDataInterfaceNeighborGrid3D::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371357)

<a id="sym-363698"></a>

## FNDINeighborQueryInstanceData_RT::ResizeBuffers

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborQuery.h, строка 24 · prototype

```
void FNDINeighborQueryInstanceData_RT::ResizeBuffers(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0372.md#sym-371358)

<a id="sym-363699"></a>

## FNiagaraDataInterfaceProxyNeighborQuery::ResetData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborQuery.h, строка 49 · prototype

```
void FNiagaraDataInterfaceProxyNeighborQuery::ResetData(const FNDIGpuComputeResetContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371378)

<a id="sym-363700"></a>

## FNiagaraDataInterfaceProxyNeighborQuery::PreStage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborQuery.h, строка 50 · prototype

```
void FNiagaraDataInterfaceProxyNeighborQuery::PreStage(const FNDIGpuComputePreStageContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371379)

<a id="sym-363701"></a>

## FNiagaraDataInterfaceProxyNeighborQuery::PostStage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborQuery.h, строка 51 · prototype

```
void FNiagaraDataInterfaceProxyNeighborQuery::PostStage(const FNDIGpuComputePostStageContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371380)

<a id="sym-363702"></a>

## FNiagaraDataInterfaceProxyNeighborQuery::PostSimulate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborQuery.h, строка 52 · prototype

```
void FNiagaraDataInterfaceProxyNeighborQuery::PostSimulate(const FNDIGpuComputePostSimulateContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371381)

<a id="sym-363703"></a>

## FNiagaraDataInterfaceProxyNeighborQuery::ConsumePerInstanceDataFromGameThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborQuery.h, строка 54 · function

```
void FNiagaraDataInterfaceProxyNeighborQuery::ConsumePerInstanceDataFromGameThread(void * PerInstanceData,const FNiagaraSystemInstanceID & Instance)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-363704"></a>

## FNiagaraDataInterfaceProxyNeighborQuery::PerInstanceDataPassedToRenderThreadSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborQuery.h, строка 55 · function

```
int32 FNiagaraDataInterfaceProxyNeighborQuery::PerInstanceDataPassedToRenderThreadSize() const
```

AST · строки 55–55

```
55 Возвращает 0
```

<a id="sym-363705"></a>

## FNiagaraDataInterfaceProxyNeighborQuery::GetDispatchArgs

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborQuery.h, строка 57 · prototype

```
void FNiagaraDataInterfaceProxyNeighborQuery::GetDispatchArgs(const FNDIGpuComputeDispatchArgsGenContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371382)

<a id="sym-363706"></a>

## UNiagaraDataInterfaceNeighborQuery::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborQuery.h, строка 105 · function

```
void UNiagaraDataInterfaceNeighborQuery::PostInitProperties()
```

AST · строки 105–114

```
107 Вызывает Super::PostInitProperties()
109 Если (HasAnyFlags(RF_ClassDefaultObject))
111   Объявляет — ENiagaraTypeRegistryFlags Flags = ENiagaraTypeRegistryFlags::AllowAnyVariable | ENiagaraTypeRegistryFlags::AllowParameter;
112   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(GetClass()), Flags)
```

<a id="sym-363707"></a>

## UNiagaraDataInterfaceNeighborQuery::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborQuery.h, строка 118 · prototype

```
void UNiagaraDataInterfaceNeighborQuery::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0372.md#sym-371362)

Комментарий исходника

```
~ UNiagaraDataInterface interface
VM functionality
```

<a id="sym-363708"></a>

## UNiagaraDataInterfaceNeighborQuery::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborQuery.h, строка 120 · prototype

```
bool UNiagaraDataInterfaceNeighborQuery::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371365)

<a id="sym-363709"></a>

## UNiagaraDataInterfaceNeighborQuery::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborQuery.h, строка 124 · prototype

```
bool UNiagaraDataInterfaceNeighborQuery::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371366)

<a id="sym-363710"></a>

## UNiagaraDataInterfaceNeighborQuery::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborQuery.h, строка 125 · prototype

```
void UNiagaraDataInterfaceNeighborQuery::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371367)

<a id="sym-363711"></a>

## UNiagaraDataInterfaceNeighborQuery::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborQuery.h, строка 126 · prototype

```
bool UNiagaraDataInterfaceNeighborQuery::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371368)

<a id="sym-363712"></a>

## UNiagaraDataInterfaceNeighborQuery::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborQuery.h, строка 128 · prototype

```
void UNiagaraDataInterfaceNeighborQuery::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371369)

<a id="sym-363713"></a>

## UNiagaraDataInterfaceNeighborQuery::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborQuery.h, строка 129 · prototype

```
void UNiagaraDataInterfaceNeighborQuery::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371370)

<a id="sym-363714"></a>

## UNiagaraDataInterfaceNeighborQuery::GetFeedback

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborQuery.h, строка 132 · prototype

```
void UNiagaraDataInterfaceNeighborQuery::GetFeedback(UNiagaraSystem * InAsset,UNiagaraComponent * InComponent,TArray<FNiagaraDataInterfaceError> & OutErrors,TArray<FNiagaraDataInterfaceFeedback> & OutWarnings,TArray<FNiagaraDataInterfaceFeedback> & OutInfo)
```

[Разбор связанной реализации](symbols-0372.md#sym-371384)

<a id="sym-363715"></a>

## UNiagaraDataInterfaceNeighborQuery::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborQuery.h, строка 135 · function

```
void UNiagaraDataInterfaceNeighborQuery::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

AST · строки 135–135

```
135 Пустое тело функции.
```

<a id="sym-363716"></a>

## UNiagaraDataInterfaceNeighborQuery::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborQuery.h, строка 136 · prototype

```
bool UNiagaraDataInterfaceNeighborQuery::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371371)

<a id="sym-363717"></a>

## UNiagaraDataInterfaceNeighborQuery::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborQuery.h, строка 137 · prototype

```
void UNiagaraDataInterfaceNeighborQuery::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371376)

<a id="sym-363718"></a>

## UNiagaraDataInterfaceNeighborQuery::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborQuery.h, строка 138 · function

```
bool UNiagaraDataInterfaceNeighborQuery::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 138–138

```
138 Возвращает false
```

<a id="sym-363719"></a>

## UNiagaraDataInterfaceNeighborQuery::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborQuery.h, строка 139 · function

```
int32 UNiagaraDataInterfaceNeighborQuery::PerInstanceDataSize() const
```

Возвращает результат sizeof с аргументами FNDINeighborQueryInstanceData_GT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает sizeof(FNDINeighborQueryInstanceData_GT)
```

<a id="sym-363720"></a>

## UNiagaraDataInterfaceNeighborQuery::PerInstanceTickPostSimulate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborQuery.h, строка 140 · prototype

```
bool UNiagaraDataInterfaceNeighborQuery::PerInstanceTickPostSimulate(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0372.md#sym-371374)

<a id="sym-363721"></a>

## UNiagaraDataInterfaceNeighborQuery::HasPostSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborQuery.h, строка 141 · function

```
bool UNiagaraDataInterfaceNeighborQuery::HasPostSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 141–141

```
141 Возвращает true
```

<a id="sym-363722"></a>

## UNiagaraDataInterfaceNeighborQuery::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborQuery.h, строка 142 · function

```
bool UNiagaraDataInterfaceNeighborQuery::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Результат определяет оператор == для левого операнда Target и правого операнда ENiagaraSimTarget::GPUComputeSim.

AST · строки 142–142

```
142 Возвращает Target == ENiagaraSimTarget::GPUComputeSim
```

<a id="sym-363723"></a>

## UNiagaraDataInterfaceNeighborQuery::GetNumCells

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborQuery.h, строка 146 · prototype

```
void UNiagaraDataInterfaceNeighborQuery::GetNumCells(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371363)

<a id="sym-363724"></a>

## UNiagaraDataInterfaceNeighborQuery::GetMaxCellsPerParticle

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborQuery.h, строка 147 · prototype

```
void UNiagaraDataInterfaceNeighborQuery::GetMaxCellsPerParticle(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371364)

<a id="sym-363725"></a>

## UNiagaraDataInterfaceNeighborQuery::SetNumCells

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborQuery.h, строка 148 · prototype

```
void UNiagaraDataInterfaceNeighborQuery::SetNumCells(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371373)

<a id="sym-363726"></a>

## UNiagaraDataInterfaceNeighborQuery::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborQuery.h, строка 154 · prototype

```
void UNiagaraDataInterfaceNeighborQuery::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371360)

<a id="sym-363727"></a>

## UNiagaraDataInterfaceNeighborQuery::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceNeighborQuery.h, строка 156 · prototype

```
bool UNiagaraDataInterfaceNeighborQuery::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371383)

<a id="sym-363728"></a>

## UNiagaraDataInterfaceOcclusion::SHADER_PARAMETER

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceOcclusion.h, строка 15 · prototype

```
FShaderParameters, UNiagaraDataInterfaceOcclusion::SHADER_PARAMETER(FVector2f,CloudVolumetricTextureUVScale)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-363729"></a>

## UNiagaraDataInterfaceOcclusion::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceOcclusion.h, строка 23 · prototype

```
void UNiagaraDataInterfaceOcclusion::PostInitProperties()
```

[Разбор связанной реализации](symbols-0372.md#sym-371387)

Комментарий исходника

```
UObject Interface
```

<a id="sym-363730"></a>

## UNiagaraDataInterfaceOcclusion::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceOcclusion.h, строка 28 · prototype

```
bool UNiagaraDataInterfaceOcclusion::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371389)

<a id="sym-363731"></a>

## UNiagaraDataInterfaceOcclusion::GetCommonHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceOcclusion.h, строка 29 · prototype

```
void UNiagaraDataInterfaceOcclusion::GetCommonHLSL(FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371390)

<a id="sym-363732"></a>

## UNiagaraDataInterfaceOcclusion::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceOcclusion.h, строка 30 · prototype

```
bool UNiagaraDataInterfaceOcclusion::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371391)

<a id="sym-363733"></a>

## UNiagaraDataInterfaceOcclusion::UpgradeFunctionCall

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceOcclusion.h, строка 31 · prototype

```
bool UNiagaraDataInterfaceOcclusion::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

[Разбор связанной реализации](symbols-0372.md#sym-371392)

<a id="sym-363734"></a>

## UNiagaraDataInterfaceOcclusion::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceOcclusion.h, строка 32 · prototype

```
void UNiagaraDataInterfaceOcclusion::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371393)

<a id="sym-363735"></a>

## UNiagaraDataInterfaceOcclusion::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceOcclusion.h, строка 34 · prototype

```
void UNiagaraDataInterfaceOcclusion::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371394)

<a id="sym-363736"></a>

## UNiagaraDataInterfaceOcclusion::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceOcclusion.h, строка 35 · prototype

```
void UNiagaraDataInterfaceOcclusion::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371395)

<a id="sym-363737"></a>

## UNiagaraDataInterfaceOcclusion::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceOcclusion.h, строка 37 · function

```
bool UNiagaraDataInterfaceOcclusion::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Результат определяет оператор == для левого операнда Target и правого операнда ENiagaraSimTarget::GPUComputeSim.

AST · строки 37–37

```
37 Возвращает Target == ENiagaraSimTarget::GPUComputeSim
```

<a id="sym-363738"></a>

## UNiagaraDataInterfaceOcclusion::RequiresDepthBuffer

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceOcclusion.h, строка 38 · function

```
bool UNiagaraDataInterfaceOcclusion::RequiresDepthBuffer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-363739"></a>

## UNiagaraDataInterfaceOcclusion::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceOcclusion.h, строка 43 · prototype

```
void UNiagaraDataInterfaceOcclusion::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371388)

<a id="sym-363740"></a>

## FNiagaraDataIntefaceProxyOcclusionQuery::PerInstanceDataPassedToRenderThreadSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceOcclusion.h, строка 52 · function

```
int32 FNiagaraDataIntefaceProxyOcclusionQuery::PerInstanceDataPassedToRenderThreadSize() const
```

AST · строки 52–55

```
54 Возвращает 0
```

<a id="sym-363741"></a>

## UNiagaraDataInterfaceParticleRead::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 38 · prototype

```
void UNiagaraDataInterfaceParticleRead::PostInitProperties()
```

[Разбор связанной реализации](symbols-0372.md#sym-371415)

Комментарий исходника

```
UObject Interface
```

<a id="sym-363742"></a>

## UNiagaraDataInterfaceParticleRead::PostLoad

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 39 · prototype

```
void UNiagaraDataInterfaceParticleRead::PostLoad()
```

[Разбор связанной реализации](symbols-0372.md#sym-371416)

<a id="sym-363743"></a>

## UNiagaraDataInterfaceParticleRead::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 41 · prototype

```
void UNiagaraDataInterfaceParticleRead::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0372.md#sym-371417)

<a id="sym-363744"></a>

## UNiagaraDataInterfaceParticleRead::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 46 · prototype

```
bool UNiagaraDataInterfaceParticleRead::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371419)

Комментарий исходника

```
UNiagaraDataInterface Interface
```

<a id="sym-363745"></a>

## UNiagaraDataInterfaceParticleRead::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 47 · prototype

```
void UNiagaraDataInterfaceParticleRead::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371421)

<a id="sym-363746"></a>

## UNiagaraDataInterfaceParticleRead::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 48 · prototype

```
int32 UNiagaraDataInterfaceParticleRead::PerInstanceDataSize() const
```

[Разбор связанной реализации](symbols-0372.md#sym-371423)

<a id="sym-363747"></a>

## UNiagaraDataInterfaceParticleRead::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 49 · prototype

```
void UNiagaraDataInterfaceParticleRead::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0372.md#sym-371453)

<a id="sym-363748"></a>

## UNiagaraDataInterfaceParticleRead::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 50 · function

```
bool UNiagaraDataInterfaceParticleRead::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–50

```
50 Возвращает true
```

<a id="sym-363749"></a>

## UNiagaraDataInterfaceParticleRead::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 51 · prototype

```
bool UNiagaraDataInterfaceParticleRead::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371495)

<a id="sym-363750"></a>

## UNiagaraDataInterfaceParticleRead::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 53 · prototype

```
bool UNiagaraDataInterfaceParticleRead::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371497)

<a id="sym-363751"></a>

## UNiagaraDataInterfaceParticleRead::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 54 · prototype

```
void UNiagaraDataInterfaceParticleRead::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371498)

<a id="sym-363752"></a>

## UNiagaraDataInterfaceParticleRead::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 55 · prototype

```
bool UNiagaraDataInterfaceParticleRead::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371501)

<a id="sym-363753"></a>

## UNiagaraDataInterfaceParticleRead::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 57 · prototype

```
void UNiagaraDataInterfaceParticleRead::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371502)

<a id="sym-363754"></a>

## UNiagaraDataInterfaceParticleRead::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 58 · prototype

```
void UNiagaraDataInterfaceParticleRead::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371503)

<a id="sym-363755"></a>

## UNiagaraDataInterfaceParticleRead::CreateShaderStorage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 59 · prototype

```
FNiagaraDataInterfaceParametersCS * UNiagaraDataInterfaceParticleRead::CreateShaderStorage(const FNiagaraDataInterfaceGPUParamInfo & ParameterInfo,const FShaderParameterMap & ParameterMap) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371505)

<a id="sym-363756"></a>

## UNiagaraDataInterfaceParticleRead::GetShaderStorageType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 60 · prototype

```
const FTypeLayoutDesc * UNiagaraDataInterfaceParticleRead::GetShaderStorageType() const
```

[Разбор связанной реализации](symbols-0372.md#sym-371506)

<a id="sym-363757"></a>

## UNiagaraDataInterfaceParticleRead::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 62 · prototype

```
void UNiagaraDataInterfaceParticleRead::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371507)

<a id="sym-363758"></a>

## UNiagaraDataInterfaceParticleRead::GetFeedback

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 64 · prototype

```
void UNiagaraDataInterfaceParticleRead::GetFeedback(UNiagaraSystem * Asset,UNiagaraComponent * Component,TArray<FNiagaraDataInterfaceError> & OutErrors,TArray<FNiagaraDataInterfaceFeedback> & Warnings,TArray<FNiagaraDataInterfaceFeedback> & Info)
```

[Разбор связанной реализации](symbols-0372.md#sym-371509)

<a id="sym-363759"></a>

## UNiagaraDataInterfaceParticleRead::UpgradeFunctionCall

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 67 · prototype

```
bool UNiagaraDataInterfaceParticleRead::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

[Разбор связанной реализации](symbols-0372.md#sym-371508)

<a id="sym-363760"></a>

## UNiagaraDataInterfaceParticleRead::GetEmitterDependencies

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 69 · prototype

```
void UNiagaraDataInterfaceParticleRead::GetEmitterDependencies(UNiagaraSystem * Asset,TArray<FVersionedNiagaraEmitter> & Dependencies) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371516)

<a id="sym-363761"></a>

## UNiagaraDataInterfaceParticleRead::GetEmitterReferencesByName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 70 · prototype

```
void UNiagaraDataInterfaceParticleRead::GetEmitterReferencesByName(TArray<FString> & EmitterReferences) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371517)

<a id="sym-363762"></a>

## UNiagaraDataInterfaceParticleRead::HasInternalAttributeReads

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 72 · prototype

```
bool UNiagaraDataInterfaceParticleRead::HasInternalAttributeReads(const UNiagaraEmitter * OwnerEmitter,const UNiagaraEmitter * Provider) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371418)

<a id="sym-363763"></a>

## UNiagaraDataInterfaceParticleRead::VMGetLocalSpace

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 75 · prototype

```
void UNiagaraDataInterfaceParticleRead::VMGetLocalSpace(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371454)

<a id="sym-363764"></a>

## UNiagaraDataInterfaceParticleRead::GetNumSpawnedParticles

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 76 · prototype

```
void UNiagaraDataInterfaceParticleRead::GetNumSpawnedParticles(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371455)

<a id="sym-363765"></a>

## UNiagaraDataInterfaceParticleRead::GetSpawnedIDAtIndex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 77 · prototype

```
void UNiagaraDataInterfaceParticleRead::GetSpawnedIDAtIndex(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371457)

<a id="sym-363766"></a>

## UNiagaraDataInterfaceParticleRead::GetNumParticles

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 78 · prototype

```
void UNiagaraDataInterfaceParticleRead::GetNumParticles(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371458)

<a id="sym-363767"></a>

## UNiagaraDataInterfaceParticleRead::GetParticleIndex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 79 · prototype

```
void UNiagaraDataInterfaceParticleRead::GetParticleIndex(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371459)

<a id="sym-363768"></a>

## UNiagaraDataInterfaceParticleRead::GetParticleIndexFromIDTable

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 80 · prototype

```
void UNiagaraDataInterfaceParticleRead::GetParticleIndexFromIDTable(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371460)

<a id="sym-363769"></a>

## UNiagaraDataInterfaceParticleRead::ReadInt

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 81 · prototype

```
void UNiagaraDataInterfaceParticleRead::ReadInt(FVectorVMExternalFunctionContext & Context,FName AttributeToRead)
```

[Разбор связанной реализации](symbols-0372.md#sym-371468)

<a id="sym-363770"></a>

## UNiagaraDataInterfaceParticleRead::ReadBool

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 82 · prototype

```
void UNiagaraDataInterfaceParticleRead::ReadBool(FVectorVMExternalFunctionContext & Context,FName AttributeToRead)
```

[Разбор связанной реализации](symbols-0372.md#sym-371469)

<a id="sym-363771"></a>

## UNiagaraDataInterfaceParticleRead::ReadFloat

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 83 · prototype

```
void UNiagaraDataInterfaceParticleRead::ReadFloat(FVectorVMExternalFunctionContext & Context,FName AttributeToRead)
```

[Разбор связанной реализации](symbols-0372.md#sym-371470)

<a id="sym-363772"></a>

## UNiagaraDataInterfaceParticleRead::ReadVector2

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 84 · prototype

```
void UNiagaraDataInterfaceParticleRead::ReadVector2(FVectorVMExternalFunctionContext & Context,FName AttributeToRead)
```

[Разбор связанной реализации](symbols-0372.md#sym-371471)

<a id="sym-363773"></a>

## UNiagaraDataInterfaceParticleRead::ReadVector3

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 85 · prototype

```
void UNiagaraDataInterfaceParticleRead::ReadVector3(FVectorVMExternalFunctionContext & Context,FName AttributeToRead)
```

[Разбор связанной реализации](symbols-0372.md#sym-371472)

<a id="sym-363774"></a>

## UNiagaraDataInterfaceParticleRead::ReadVector4

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 86 · prototype

```
void UNiagaraDataInterfaceParticleRead::ReadVector4(FVectorVMExternalFunctionContext & Context,FName AttributeToRead)
```

[Разбор связанной реализации](symbols-0372.md#sym-371473)

<a id="sym-363775"></a>

## UNiagaraDataInterfaceParticleRead::ReadColor

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 87 · prototype

```
void UNiagaraDataInterfaceParticleRead::ReadColor(FVectorVMExternalFunctionContext & Context,FName AttributeToRead)
```

[Разбор связанной реализации](symbols-0372.md#sym-371474)

<a id="sym-363776"></a>

## UNiagaraDataInterfaceParticleRead::ReadPosition

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 88 · prototype

```
void UNiagaraDataInterfaceParticleRead::ReadPosition(FVectorVMExternalFunctionContext & Context,FName AttributeToRead)
```

[Разбор связанной реализации](symbols-0372.md#sym-371475)

<a id="sym-363777"></a>

## UNiagaraDataInterfaceParticleRead::ReadQuat

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 89 · prototype

```
void UNiagaraDataInterfaceParticleRead::ReadQuat(FVectorVMExternalFunctionContext & Context,FName AttributeToRead)
```

[Разбор связанной реализации](symbols-0372.md#sym-371476)

<a id="sym-363778"></a>

## UNiagaraDataInterfaceParticleRead::ReadID

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 90 · prototype

```
void UNiagaraDataInterfaceParticleRead::ReadID(FVectorVMExternalFunctionContext & Context,FName AttributeToRead)
```

[Разбор связанной реализации](symbols-0372.md#sym-371477)

<a id="sym-363779"></a>

## UNiagaraDataInterfaceParticleRead::ReadIntByIndex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 91 · prototype

```
void UNiagaraDataInterfaceParticleRead::ReadIntByIndex(FVectorVMExternalFunctionContext & Context,FName AttributeToRead)
```

[Разбор связанной реализации](symbols-0372.md#sym-371485)

<a id="sym-363780"></a>

## UNiagaraDataInterfaceParticleRead::ReadBoolByIndex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 92 · prototype

```
void UNiagaraDataInterfaceParticleRead::ReadBoolByIndex(FVectorVMExternalFunctionContext & Context,FName AttributeToRead)
```

[Разбор связанной реализации](symbols-0372.md#sym-371486)

<a id="sym-363781"></a>

## UNiagaraDataInterfaceParticleRead::ReadFloatByIndex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 93 · prototype

```
void UNiagaraDataInterfaceParticleRead::ReadFloatByIndex(FVectorVMExternalFunctionContext & Context,FName AttributeToRead)
```

[Разбор связанной реализации](symbols-0372.md#sym-371487)

<a id="sym-363782"></a>

## UNiagaraDataInterfaceParticleRead::ReadVector2ByIndex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 94 · prototype

```
void UNiagaraDataInterfaceParticleRead::ReadVector2ByIndex(FVectorVMExternalFunctionContext & Context,FName AttributeToRead)
```

[Разбор связанной реализации](symbols-0372.md#sym-371488)

<a id="sym-363783"></a>

## UNiagaraDataInterfaceParticleRead::ReadVector3ByIndex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 95 · prototype

```
void UNiagaraDataInterfaceParticleRead::ReadVector3ByIndex(FVectorVMExternalFunctionContext & Context,FName AttributeToRead)
```

[Разбор связанной реализации](symbols-0372.md#sym-371489)

<a id="sym-363784"></a>

## UNiagaraDataInterfaceParticleRead::ReadVector4ByIndex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 96 · prototype

```
void UNiagaraDataInterfaceParticleRead::ReadVector4ByIndex(FVectorVMExternalFunctionContext & Context,FName AttributeToRead)
```

[Разбор связанной реализации](symbols-0372.md#sym-371490)

<a id="sym-363785"></a>

## UNiagaraDataInterfaceParticleRead::ReadPositionByIndex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 97 · prototype

```
void UNiagaraDataInterfaceParticleRead::ReadPositionByIndex(FVectorVMExternalFunctionContext & Context,FName AttributeToRead)
```

[Разбор связанной реализации](symbols-0372.md#sym-371491)

<a id="sym-363786"></a>

## UNiagaraDataInterfaceParticleRead::ReadColorByIndex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 98 · prototype

```
void UNiagaraDataInterfaceParticleRead::ReadColorByIndex(FVectorVMExternalFunctionContext & Context,FName AttributeToRead)
```

[Разбор связанной реализации](symbols-0372.md#sym-371492)

<a id="sym-363787"></a>

## UNiagaraDataInterfaceParticleRead::ReadQuatByIndex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 99 · prototype

```
void UNiagaraDataInterfaceParticleRead::ReadQuatByIndex(FVectorVMExternalFunctionContext & Context,FName AttributeToRead)
```

[Разбор связанной реализации](symbols-0372.md#sym-371493)

<a id="sym-363788"></a>

## UNiagaraDataInterfaceParticleRead::ReadIDByIndex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 100 · prototype

```
void UNiagaraDataInterfaceParticleRead::ReadIDByIndex(FVectorVMExternalFunctionContext & Context,FName AttributeToRead)
```

[Разбор связанной реализации](symbols-0372.md#sym-371494)

<a id="sym-363789"></a>

## UNiagaraDataInterfaceParticleRead::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 104 · prototype

```
void UNiagaraDataInterfaceParticleRead::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371424)

<a id="sym-363790"></a>

## UNiagaraDataInterfaceParticleRead::GetPersistentIDFunctions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 106 · prototype

```
void UNiagaraDataInterfaceParticleRead::GetPersistentIDFunctions(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371425)

<a id="sym-363791"></a>

## UNiagaraDataInterfaceParticleRead::GetIndexFunctions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 107 · prototype

```
void UNiagaraDataInterfaceParticleRead::GetIndexFunctions(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371426)

<a id="sym-363792"></a>

## UNiagaraDataInterfaceParticleRead::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceParticleRead.h, строка 109 · prototype

```
bool UNiagaraDataInterfaceParticleRead::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371496)

<a id="sym-363793"></a>

## UNiagaraDataInterfacePlatformSet::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfacePlatformSet.h, строка 22 · prototype

```
void UNiagaraDataInterfacePlatformSet::PostInitProperties()
```

[Разбор связанной реализации](symbols-0372.md#sym-371523)

Комментарий исходника

```
UObject Interface
```

<a id="sym-363794"></a>

## UNiagaraDataInterfacePlatformSet::PostLoad

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfacePlatformSet.h, строка 23 · prototype

```
void UNiagaraDataInterfacePlatformSet::PostLoad()
```

[Разбор связанной реализации](symbols-0372.md#sym-371524)

<a id="sym-363795"></a>

## UNiagaraDataInterfacePlatformSet::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfacePlatformSet.h, строка 26 · prototype

```
void UNiagaraDataInterfacePlatformSet::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0372.md#sym-371525)

<a id="sym-363796"></a>

## UNiagaraDataInterfacePlatformSet::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfacePlatformSet.h, строка 31 · prototype

```
void UNiagaraDataInterfacePlatformSet::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0372.md#sym-371529)

Комментарий исходника

```
UNiagaraDataInterface interface
```

<a id="sym-363797"></a>

## UNiagaraDataInterfacePlatformSet::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfacePlatformSet.h, строка 32 · function

```
bool UNiagaraDataInterfacePlatformSet::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-363798"></a>

## UNiagaraDataInterfacePlatformSet::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfacePlatformSet.h, строка 35 · prototype

```
bool UNiagaraDataInterfacePlatformSet::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371530)

<a id="sym-363799"></a>

## UNiagaraDataInterfacePlatformSet::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfacePlatformSet.h, строка 36 · prototype

```
bool UNiagaraDataInterfacePlatformSet::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371531)

<a id="sym-363800"></a>

## UNiagaraDataInterfacePlatformSet::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfacePlatformSet.h, строка 37 · prototype

```
void UNiagaraDataInterfacePlatformSet::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371532)

<a id="sym-363801"></a>

## UNiagaraDataInterfacePlatformSet::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfacePlatformSet.h, строка 39 · prototype

```
void UNiagaraDataInterfacePlatformSet::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371533)

<a id="sym-363802"></a>

## UNiagaraDataInterfacePlatformSet::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfacePlatformSet.h, строка 40 · prototype

```
void UNiagaraDataInterfacePlatformSet::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371534)

<a id="sym-363803"></a>

## UNiagaraDataInterfacePlatformSet::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfacePlatformSet.h, строка 42 · prototype

```
bool UNiagaraDataInterfacePlatformSet::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371535)

<a id="sym-363804"></a>

## UNiagaraDataInterfacePlatformSet::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfacePlatformSet.h, строка 45 · prototype

```
bool UNiagaraDataInterfacePlatformSet::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371536)

<a id="sym-363805"></a>

## UNiagaraDataInterfacePlatformSet::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfacePlatformSet.h, строка 51 · prototype

```
void UNiagaraDataInterfacePlatformSet::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371527)

<a id="sym-363806"></a>

## UNiagaraDataInterfacePlatformSet::IsActive

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfacePlatformSet.h, строка 53 · prototype

```
void UNiagaraDataInterfacePlatformSet::IsActive(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371537)

<a id="sym-363807"></a>

## FNDIGpuComputeDispatchArgsGenContext::FNDIGpuComputeDispatchArgsGenContext

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 25 · function

```
FNDIGpuComputeDispatchArgsGenContext::FNDIGpuComputeDispatchArgsGenContext(FRDGBuilder & InGraphBuilder,FNiagaraGpuComputeDispatchInterface & InComputeDispatchInterface)
```

AST · строки 25–28

```
26 Инициализирует — : FNDIGpuComputeContext(InGraphBuilder, InComputeDispatchInterface)
27 Пустое тело функции.
```

<a id="sym-363808"></a>

## FNDIGpuComputeDispatchArgsGenContext::~FNDIGpuComputeDispatchArgsGenContext

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 30 · function

```
FNDIGpuComputeDispatchArgsGenContext::~FNDIGpuComputeDispatchArgsGenContext()
```

Передаёт управление FlushPass без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–30

```
30 Вызывает FlushPass()
```

<a id="sym-363809"></a>

## FNDIGpuComputeDispatchArgsGenContext::SetInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 32 · function

```
void FNDIGpuComputeDispatchArgsGenContext::SetInstanceData(FNiagaraSystemInstanceID InSystemInstanceID,FNiagaraSimStageData & InSimStageData)
```

AST · строки 32–36

```
34 Записывает в SystemInstanceID значение InSystemInstanceID
35 Записывает в SimStageData значение &InSimStageData
```

<a id="sym-363810"></a>

## FNDIGpuComputeDispatchArgsGenContext::GetSimStageData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 38 · function

```
const FNiagaraSimStageData & FNDIGpuComputeDispatchArgsGenContext::GetSimStageData() const
```

Границы Ctags · строки 38–38

```
38 Возвращает *SimStageData
```

<a id="sym-363811"></a>

## FNDIGpuComputeDispatchArgsGenContext::GetSystemInstanceID

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 39 · function

```
FNiagaraSystemInstanceID FNDIGpuComputeDispatchArgsGenContext::GetSystemInstanceID() const
```

AST · строки 39–39

```
39 Возвращает SystemInstanceID
```

<a id="sym-363812"></a>

## FNDIGpuComputeDispatchArgsGenContext::SetDirect

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 42 · function

```
void FNDIGpuComputeDispatchArgsGenContext::SetDirect(uint32 InElementCount,uint32 GpuCountOffset=INDEX_NONE) const
```

AST · строки 42–42

```
42 Вызывает SetDirect(FIntVector3(InElementCount, 1, 1), GpuCountOffset)
```

<a id="sym-363813"></a>

## FNDIGpuComputeDispatchArgsGenContext::SetDirect

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 43 · function

```
void FNDIGpuComputeDispatchArgsGenContext::SetDirect(const FIntPoint & InElementCount,uint32 GpuCountOffset=INDEX_NONE) const
```

AST · строки 43–43

```
43 Вызывает SetDirect(FIntVector3(InElementCount.X, InElementCount.Y, 1), GpuCountOffset)
```

<a id="sym-363814"></a>

## FNDIGpuComputeDispatchArgsGenContext::SetDirect

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 44 · function

```
void FNDIGpuComputeDispatchArgsGenContext::SetDirect(const FIntVector2 & InElementCountXY,uint32 GpuCountOffset=INDEX_NONE) const
```

AST · строки 44–44

```
44 Вызывает SetDirect(FIntVector3(InElementCountXY.X, InElementCountXY.Y, 1), GpuCountOffset)
```

<a id="sym-363815"></a>

## FNDIGpuComputeDispatchArgsGenContext::SetDirect

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 45 · prototype

```
void FNDIGpuComputeDispatchArgsGenContext::SetDirect(const FIntVector3 & InElementCountXYZ,uint32 GpuCountOffset=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371538)

<a id="sym-363816"></a>

## FNDIGpuComputeDispatchArgsGenContext::SetIndirect

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 48 · prototype

```
void FNDIGpuComputeDispatchArgsGenContext::SetIndirect(FRDGBuffer * InBuffer,uint32 BufferByteOffset) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371539)

Комментарий исходника

```
Set Indirect buffer to use
```

<a id="sym-363817"></a>

## FNDIGpuComputeDispatchArgsGenContext::SetIndirect

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 50 · prototype

```
void FNDIGpuComputeDispatchArgsGenContext::SetIndirect(FRDGBuffer * InBuffer,uint32 BufferByteOffset,FCreateIndirectCallback && Callback) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371540)

Комментарий исходника

```
Set indirect buffer to use, the callback will be inside the RDG pass
```

<a id="sym-363818"></a>

## FNDIGpuComputeDispatchArgsGenContext::CreateIndirect

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 53 · function

```
FIndirectArgs FNDIGpuComputeDispatchArgsGenContext::CreateIndirect(uint32 InCounterOffset) const
```

AST · строки 53–53

```
53 Возвращает CreateIndirect(FUintVector3(InCounterOffset, INDEX_NONE, INDEX_NONE))
```

<a id="sym-363819"></a>

## FNDIGpuComputeDispatchArgsGenContext::CreateIndirect

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 54 · function

```
FIndirectArgs FNDIGpuComputeDispatchArgsGenContext::CreateIndirect(const FUintVector2 & InCounterOffsets) const
```

AST · строки 54–54

```
54 Возвращает CreateIndirect(FUintVector3(InCounterOffsets.X, InCounterOffsets.Y, INDEX_NONE))
```

<a id="sym-363820"></a>

## FNDIGpuComputeDispatchArgsGenContext::CreateIndirect

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 55 · prototype

```
FIndirectArgs FNDIGpuComputeDispatchArgsGenContext::CreateIndirect(const FUintVector3 & InCounterOffsets) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371541)

<a id="sym-363821"></a>

## FNDIGpuComputeDispatchArgsGenContext::AddBufferAccess

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 58 · prototype

```
void FNDIGpuComputeDispatchArgsGenContext::AddBufferAccess(FRDGBuffer * InBuffer,ERHIAccess InAccess) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371542)

Комментарий исходника

```
Add buffer / texture access used for batching transitions together
```

<a id="sym-363822"></a>

## FNDIGpuComputeDispatchArgsGenContext::AddTextureAccess

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 59 · prototype

```
void FNDIGpuComputeDispatchArgsGenContext::AddTextureAccess(FRDGTexture * InTexture,ERHIAccess InAccess) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371543)

<a id="sym-363823"></a>

## FNDIGpuComputeDispatchArgsGenContext::GetPassParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 62 · prototype

```
FNDIGpuComputeDispatchArgsGenParameters * FNDIGpuComputeDispatchArgsGenContext::GetPassParameters() const
```

[Разбор связанной реализации](symbols-0372.md#sym-371544)

<a id="sym-363824"></a>

## FNDIGpuComputeDispatchArgsGenContext::FlushPass

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 63 · prototype

```
void FNDIGpuComputeDispatchArgsGenContext::FlushPass() const
```

[Разбор связанной реализации](symbols-0372.md#sym-371545)

<a id="sym-363825"></a>

## FNiagaraDataInterfaceProxyRW::ConsumePerInstanceDataFromGameThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 88 · function

```
void FNiagaraDataInterfaceProxyRW::ConsumePerInstanceDataFromGameThread(void * PerInstanceData,const FNiagaraSystemInstanceID & Instance)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 88–88

```
88 Вызывает check(false)
```

<a id="sym-363826"></a>

## FNiagaraDataInterfaceProxyRW::PerInstanceDataPassedToRenderThreadSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 89 · function

```
int32 FNiagaraDataInterfaceProxyRW::PerInstanceDataPassedToRenderThreadSize() const
```

AST · строки 89–89

```
89 Возвращает 0
```

<a id="sym-363827"></a>

## FNiagaraDataInterfaceProxyRW::GetDispatchArgs

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 94 · prototype

```
void FNiagaraDataInterfaceProxyRW::GetDispatchArgs(const FNDIGpuComputeDispatchArgsGenContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371547)

Комментарий исходника

```
Called before PreStage to get the dispatch arguments
The default implementation is temporary and will call GetElementCount & GetGPUInstanceCountOffset to set direct arguments.
This method will become a pure virtual in 5.3 to enforce its usage over the older methods.
```

<a id="sym-363828"></a>

## FNiagaraDataInterfaceProxyRW::GetElementCount

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 98 · function

```
FIntVector FNiagaraDataInterfaceProxyRW::GetElementCount(FNiagaraSystemInstanceID SystemInstanceID) const
```

AST · строки 98–98

```
98 Возвращает FIntVector::ZeroValue
```

<a id="sym-363829"></a>

## FNiagaraDataInterfaceProxyRW::GetGPUInstanceCountOffset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 103 · function

```
uint32 FNiagaraDataInterfaceProxyRW::GetGPUInstanceCountOffset(FNiagaraSystemInstanceID SystemInstanceID) const
```

AST · строки 103–103

```
103 Возвращает INDEX_NONE
```

<a id="sym-363830"></a>

## FNiagaraDataInterfaceProxyRW::AsIterationProxy

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 105 · function

```
FNiagaraDataInterfaceProxyRW * FNiagaraDataInterfaceProxyRW::AsIterationProxy()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 105–105

```
105 Возвращает this
```

<a id="sym-363831"></a>

## UNiagaraDataInterfaceRWBase::PostLoad

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 146 · function

```
void UNiagaraDataInterfaceRWBase::PostLoad()
```

Передаёт управление Super::PostLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает Super::PostLoad()
```

<a id="sym-363832"></a>

## UNiagaraDataInterfaceRWBase::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 152 · function

```
void UNiagaraDataInterfaceRWBase::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление Super::PostEditChangeProperty с аргументами PropertyChangedEvent. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-363833"></a>

## UNiagaraDataInterfaceRWBase::PreEditChange

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 157 · function

```
void UNiagaraDataInterfaceRWBase::PreEditChange(FProperty * PropertyAboutToChange)
```

Передаёт управление Super::PreEditChange с аргументами PropertyAboutToChange. Сам вызов записан как отдельная инструкция.

AST · строки 157–165

```
159 Вызывает Super::PreEditChange(PropertyAboutToChange)
```

<a id="sym-363834"></a>

## UNiagaraDataInterfaceRWBase::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 170 · function

```
bool UNiagaraDataInterfaceRWBase::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 170–173

```
172 Возвращает true
```

<a id="sym-363835"></a>

## UNiagaraDataInterfaceRWBase::GetErrors

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 177 · function

```
TArray<FNiagaraDataInterfaceError> UNiagaraDataInterfaceRWBase::GetErrors()
```

AST · строки 177–183

```
180 Объявляет — TArray<FNiagaraDataInterfaceError> Errors;
182 Возвращает Errors
```

<a id="sym-363836"></a>

## UNiagaraDataInterfaceGrid3D::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 224 · prototype

```
void UNiagaraDataInterfaceGrid3D::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0372.md#sym-371551)

Комментарий исходника

```
~ UNiagaraDataInterface interface
VM functionality
```

<a id="sym-363837"></a>

## UNiagaraDataInterfaceGrid3D::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 227 · prototype

```
bool UNiagaraDataInterfaceGrid3D::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371552)

<a id="sym-363838"></a>

## UNiagaraDataInterfaceGrid3D::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 231 · prototype

```
void UNiagaraDataInterfaceGrid3D::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371553)

<a id="sym-363839"></a>

## UNiagaraDataInterfaceGrid3D::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 232 · prototype

```
bool UNiagaraDataInterfaceGrid3D::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371554)

<a id="sym-363840"></a>

## UNiagaraDataInterfaceGrid3D::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 239 · prototype

```
void UNiagaraDataInterfaceGrid3D::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371550)

<a id="sym-363841"></a>

## UNiagaraDataInterfaceGrid3D::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 241 · prototype

```
bool UNiagaraDataInterfaceGrid3D::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371555)

<a id="sym-363842"></a>

## UNiagaraDataInterfaceGrid2D::Serialize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 285 · prototype

```
void UNiagaraDataInterfaceGrid2D::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0372.md#sym-371557)

<a id="sym-363843"></a>

## UNiagaraDataInterfaceGrid2D::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 289 · prototype

```
void UNiagaraDataInterfaceGrid2D::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0372.md#sym-371560)

Комментарий исходника

```
~ UNiagaraDataInterface interface
VM functionality
```

<a id="sym-363844"></a>

## UNiagaraDataInterfaceGrid2D::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 291 · prototype

```
bool UNiagaraDataInterfaceGrid2D::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371561)

<a id="sym-363845"></a>

## UNiagaraDataInterfaceGrid2D::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 295 · prototype

```
void UNiagaraDataInterfaceGrid2D::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371562)

<a id="sym-363846"></a>

## UNiagaraDataInterfaceGrid2D::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 296 · prototype

```
bool UNiagaraDataInterfaceGrid2D::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371563)

<a id="sym-363847"></a>

## UNiagaraDataInterfaceGrid2D::ValidateFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 300 · prototype

```
void UNiagaraDataInterfaceGrid2D::ValidateFunction(const FNiagaraFunctionSignature & Function,TArray<FText> & OutValidationErrors)
```

[Разбор связанной реализации](symbols-0372.md#sym-371558)

<a id="sym-363848"></a>

## UNiagaraDataInterfaceGrid2D::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 307 · prototype

```
void UNiagaraDataInterfaceGrid2D::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371559)

<a id="sym-363849"></a>

## UNiagaraDataInterfaceGrid2D::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRW.h, строка 310 · prototype

```
bool UNiagaraDataInterfaceGrid2D::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371564)

Комментарий исходника

```
~ UNiagaraDataInterface interface
```

<a id="sym-363850"></a>

## FNiagaraDataInterfaceRWAttributeHelper::FNiagaraDataInterfaceRWAttributeHelper

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRWUtils.h, строка 19 · prototype

```
FNiagaraDataInterfaceRWAttributeHelper::FNiagaraDataInterfaceRWAttributeHelper(const FNiagaraDataInterfaceGPUParamInfo & InParamInfo)
```

[Разбор связанной реализации](symbols-0372.md#sym-371565)

<a id="sym-363851"></a>

## FNiagaraDataInterfaceRWAttributeHelper::Init

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRWUtils.h, строка 21 · prototype

```
void FNiagaraDataInterfaceRWAttributeHelper::Init(TArray<FText> * OutWarnings=nullptr)
```

[Разбор связанной реализации](symbols-0372.md#sym-371566)

<a id="sym-363852"></a>

## FNiagaraDataInterfaceRWAttributeHelper::FindAttributeInfo

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRWUtils.h, строка 22 · prototype

```
const FAttributeInfo * FNiagaraDataInterfaceRWAttributeHelper::FindAttributeInfo(FName AttributeName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-363853"></a>

## FNiagaraDataInterfaceRWAttributeHelper::GetNumAttributes

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRWUtils.h, строка 24 · function

```
int FNiagaraDataInterfaceRWAttributeHelper::GetNumAttributes() const
```

Возвращает результат AttributeInfos.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает AttributeInfos.Num()
```

<a id="sym-363854"></a>

## FNiagaraDataInterfaceRWAttributeHelper::GetTotalChannels

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRWUtils.h, строка 29 · function

```
int FNiagaraDataInterfaceRWAttributeHelper::GetTotalChannels() const
```

AST · строки 29–32

```
31 Возвращает TotalChannels
```

<a id="sym-363855"></a>

## FNiagaraDataInterfaceRWAttributeHelper::GetAttributeIndex

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRWUtils.h, строка 36 · prototype

```
FString FNiagaraDataInterfaceRWAttributeHelper::GetAttributeIndex(const FAttributeInfo * AttributeInfo,int Channel=0) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371569)

Комментарий исходника

```
Translates named attribute into actual attribute index
```

<a id="sym-363856"></a>

## FNiagaraDataInterfaceRWAttributeHelper::GetGridChannelString

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRWUtils.h, строка 37 · prototype

```
FString FNiagaraDataInterfaceRWAttributeHelper::GetGridChannelString() const
```

[Разбор связанной реализации](symbols-0372.md#sym-371570)

<a id="sym-363857"></a>

## FNiagaraDataInterfaceRWAttributeHelper::GetChannelStrings

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRWUtils.h, строка 38 · prototype

```
void FNiagaraDataInterfaceRWAttributeHelper::GetChannelStrings(int AttributeIndex,int AttributeNumChannels,FString & NumChannelsString,FString & AttrGridChannels) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371571)

<a id="sym-363858"></a>

## FNiagaraDataInterfaceRWAttributeHelper::GetChannelStrings

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRWUtils.h, строка 39 · prototype

```
void FNiagaraDataInterfaceRWAttributeHelper::GetChannelStrings(const FAttributeInfo * AttributeInfo,FString & NumChannelsString,FString & AttrGridChannels) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371572)

<a id="sym-363859"></a>

## RasterizationGrid3DRWInstanceData::ResizeBuffers

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRasterizationGrid3D.h, строка 22 · prototype

```
void RasterizationGrid3DRWInstanceData::ResizeBuffers()
```

Реализация для этой записи пока не установлена.

<a id="sym-363860"></a>

## FNiagaraDataInterfaceProxyRasterizationGrid3D::ResetData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRasterizationGrid3D.h, строка 41 · prototype

```
void FNiagaraDataInterfaceProxyRasterizationGrid3D::ResetData(const FNDIGpuComputeResetContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371596)

<a id="sym-363861"></a>

## FNiagaraDataInterfaceProxyRasterizationGrid3D::PreStage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRasterizationGrid3D.h, строка 42 · prototype

```
void FNiagaraDataInterfaceProxyRasterizationGrid3D::PreStage(const FNDIGpuComputePreStageContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371597)

<a id="sym-363862"></a>

## FNiagaraDataInterfaceProxyRasterizationGrid3D::PostSimulate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRasterizationGrid3D.h, строка 43 · prototype

```
void FNiagaraDataInterfaceProxyRasterizationGrid3D::PostSimulate(const FNDIGpuComputePostSimulateContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371598)

<a id="sym-363863"></a>

## FNiagaraDataInterfaceProxyRasterizationGrid3D::GetDispatchArgs

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRasterizationGrid3D.h, строка 45 · prototype

```
void FNiagaraDataInterfaceProxyRasterizationGrid3D::GetDispatchArgs(const FNDIGpuComputeDispatchArgsGenContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371599)

<a id="sym-363864"></a>

## UNiagaraDataInterfaceRasterizationGrid3D::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRasterizationGrid3D.h, строка 70 · function

```
void UNiagaraDataInterfaceRasterizationGrid3D::PostInitProperties()
```

AST · строки 70–80

```
72 Вызывает Super::PostInitProperties()
75 Если (HasAnyFlags(RF_ClassDefaultObject))
77   Объявляет — ENiagaraTypeRegistryFlags Flags = ENiagaraTypeRegistryFlags::AllowAnyVariable | ENiagaraTypeRegistryFlags::AllowParameter;
78   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(GetClass()), Flags)
```

<a id="sym-363865"></a>

## UNiagaraDataInterfaceRasterizationGrid3D::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRasterizationGrid3D.h, строка 84 · prototype

```
void UNiagaraDataInterfaceRasterizationGrid3D::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0372.md#sym-371578)

Комментарий исходника

```
~ UNiagaraDataInterface interface
VM functionality
```

<a id="sym-363866"></a>

## UNiagaraDataInterfaceRasterizationGrid3D::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRasterizationGrid3D.h, строка 86 · prototype

```
bool UNiagaraDataInterfaceRasterizationGrid3D::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371580)

<a id="sym-363867"></a>

## UNiagaraDataInterfaceRasterizationGrid3D::ShouldCompile

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRasterizationGrid3D.h, строка 88 · prototype

```
bool UNiagaraDataInterfaceRasterizationGrid3D::ShouldCompile(EShaderPlatform ShaderPlatform) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371581)

<a id="sym-363868"></a>

## UNiagaraDataInterfaceRasterizationGrid3D::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRasterizationGrid3D.h, строка 93 · prototype

```
bool UNiagaraDataInterfaceRasterizationGrid3D::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371582)

<a id="sym-363869"></a>

## UNiagaraDataInterfaceRasterizationGrid3D::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRasterizationGrid3D.h, строка 94 · prototype

```
void UNiagaraDataInterfaceRasterizationGrid3D::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371583)

<a id="sym-363870"></a>

## UNiagaraDataInterfaceRasterizationGrid3D::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRasterizationGrid3D.h, строка 95 · prototype

```
bool UNiagaraDataInterfaceRasterizationGrid3D::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371584)

<a id="sym-363871"></a>

## UNiagaraDataInterfaceRasterizationGrid3D::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRasterizationGrid3D.h, строка 97 · prototype

```
void UNiagaraDataInterfaceRasterizationGrid3D::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371585)

<a id="sym-363872"></a>

## UNiagaraDataInterfaceRasterizationGrid3D::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRasterizationGrid3D.h, строка 98 · prototype

```
void UNiagaraDataInterfaceRasterizationGrid3D::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371586)

<a id="sym-363873"></a>

## UNiagaraDataInterfaceRasterizationGrid3D::GetGpuDispatchType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRasterizationGrid3D.h, строка 100 · function

```
ENiagaraGpuDispatchType UNiagaraDataInterfaceRasterizationGrid3D::GetGpuDispatchType() const
```

AST · строки 100–100

```
100 Возвращает ENiagaraGpuDispatchType::ThreeD
```

<a id="sym-363874"></a>

## UNiagaraDataInterfaceRasterizationGrid3D::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRasterizationGrid3D.h, строка 103 · function

```
void UNiagaraDataInterfaceRasterizationGrid3D::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-363875"></a>

## UNiagaraDataInterfaceRasterizationGrid3D::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRasterizationGrid3D.h, строка 104 · prototype

```
bool UNiagaraDataInterfaceRasterizationGrid3D::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371587)

<a id="sym-363876"></a>

## UNiagaraDataInterfaceRasterizationGrid3D::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRasterizationGrid3D.h, строка 105 · prototype

```
void UNiagaraDataInterfaceRasterizationGrid3D::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371594)

<a id="sym-363877"></a>

## UNiagaraDataInterfaceRasterizationGrid3D::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRasterizationGrid3D.h, строка 106 · function

```
bool UNiagaraDataInterfaceRasterizationGrid3D::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 106–106

```
106 Возвращает false
```

<a id="sym-363878"></a>

## UNiagaraDataInterfaceRasterizationGrid3D::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRasterizationGrid3D.h, строка 107 · function

```
int32 UNiagaraDataInterfaceRasterizationGrid3D::PerInstanceDataSize() const
```

Возвращает результат sizeof с аргументами RasterizationGrid3DRWInstanceData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает sizeof(RasterizationGrid3DRWInstanceData)
```

<a id="sym-363879"></a>

## UNiagaraDataInterfaceRasterizationGrid3D::PerInstanceTickPostSimulate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRasterizationGrid3D.h, строка 108 · prototype

```
bool UNiagaraDataInterfaceRasterizationGrid3D::PerInstanceTickPostSimulate(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0372.md#sym-371592)

<a id="sym-363880"></a>

## UNiagaraDataInterfaceRasterizationGrid3D::HasPostSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRasterizationGrid3D.h, строка 109 · function

```
bool UNiagaraDataInterfaceRasterizationGrid3D::HasPostSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 109–109

```
109 Возвращает true
```

<a id="sym-363881"></a>

## UNiagaraDataInterfaceRasterizationGrid3D::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRasterizationGrid3D.h, строка 110 · function

```
bool UNiagaraDataInterfaceRasterizationGrid3D::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 110–110

```
110 Возвращает true
```

<a id="sym-363882"></a>

## UNiagaraDataInterfaceRasterizationGrid3D::VMGetNumCells

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRasterizationGrid3D.h, строка 113 · prototype

```
void UNiagaraDataInterfaceRasterizationGrid3D::VMGetNumCells(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371579)

<a id="sym-363883"></a>

## UNiagaraDataInterfaceRasterizationGrid3D::VMSetNumCells

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRasterizationGrid3D.h, строка 114 · prototype

```
void UNiagaraDataInterfaceRasterizationGrid3D::VMSetNumCells(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371589)

<a id="sym-363884"></a>

## UNiagaraDataInterfaceRasterizationGrid3D::VMSetNumAttributes

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRasterizationGrid3D.h, строка 115 · prototype

```
void UNiagaraDataInterfaceRasterizationGrid3D::VMSetNumAttributes(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371590)

<a id="sym-363885"></a>

## UNiagaraDataInterfaceRasterizationGrid3D::VMSetFloatResetValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRasterizationGrid3D.h, строка 116 · prototype

```
void UNiagaraDataInterfaceRasterizationGrid3D::VMSetFloatResetValue(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371591)

<a id="sym-363886"></a>

## UNiagaraDataInterfaceRasterizationGrid3D::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRasterizationGrid3D.h, строка 121 · prototype

```
void UNiagaraDataInterfaceRasterizationGrid3D::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371577)

<a id="sym-363887"></a>

## UNiagaraDataInterfaceRasterizationGrid3D::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRasterizationGrid3D.h, строка 123 · prototype

```
bool UNiagaraDataInterfaceRasterizationGrid3D::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371600)

<a id="sym-363888"></a>

## FRenderTarget2DRWInstanceData_RenderThread::UpdateMemoryStats

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 56 · prototype

```
void FRenderTarget2DRWInstanceData_RenderThread::UpdateMemoryStats()
```

[Разбор связанной реализации](symbols-0372.md#sym-371603)

<a id="sym-363889"></a>

## FNiagaraDataInterfaceProxyRenderTarget2DProxy::FNiagaraDataInterfaceProxyRenderTarget2DProxy

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 63 · function

```
FNiagaraDataInterfaceProxyRenderTarget2DProxy::FNiagaraDataInterfaceProxyRenderTarget2DProxy()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-363890"></a>

## FNiagaraDataInterfaceProxyRenderTarget2DProxy::ConsumePerInstanceDataFromGameThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 64 · function

```
void FNiagaraDataInterfaceProxyRenderTarget2DProxy::ConsumePerInstanceDataFromGameThread(void * PerInstanceData,const FNiagaraSystemInstanceID & Instance)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-363891"></a>

## FNiagaraDataInterfaceProxyRenderTarget2DProxy::PerInstanceDataPassedToRenderThreadSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 65 · function

```
int32 FNiagaraDataInterfaceProxyRenderTarget2DProxy::PerInstanceDataPassedToRenderThreadSize() const
```

AST · строки 65–65

```
65 Возвращает 0
```

<a id="sym-363892"></a>

## FNiagaraDataInterfaceProxyRenderTarget2DProxy::PostStage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 67 · prototype

```
void FNiagaraDataInterfaceProxyRenderTarget2DProxy::PostStage(const FNDIGpuComputePostStageContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371639)

<a id="sym-363893"></a>

## FNiagaraDataInterfaceProxyRenderTarget2DProxy::PostSimulate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 68 · prototype

```
void FNiagaraDataInterfaceProxyRenderTarget2DProxy::PostSimulate(const FNDIGpuComputePostSimulateContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371640)

<a id="sym-363894"></a>

## FNiagaraDataInterfaceProxyRenderTarget2DProxy::GetDispatchArgs

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 70 · prototype

```
void FNiagaraDataInterfaceProxyRenderTarget2DProxy::GetDispatchArgs(const FNDIGpuComputeDispatchArgsGenContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371641)

<a id="sym-363895"></a>

## UNiagaraDataInterfaceRenderTarget2D::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 83 · prototype

```
void UNiagaraDataInterfaceRenderTarget2D::PostInitProperties()
```

[Разбор связанной реализации](symbols-0372.md#sym-371605)

<a id="sym-363896"></a>

## UNiagaraDataInterfaceRenderTarget2D::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 87 · function

```
bool UNiagaraDataInterfaceRenderTarget2D::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 87–87

```
87 Возвращает true
```

<a id="sym-363897"></a>

## UNiagaraDataInterfaceRenderTarget2D::UpgradeFunctionCall

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 89 · prototype

```
bool UNiagaraDataInterfaceRenderTarget2D::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

[Разбор связанной реализации](symbols-0372.md#sym-371607)

<a id="sym-363898"></a>

## UNiagaraDataInterfaceRenderTarget2D::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 91 · prototype

```
void UNiagaraDataInterfaceRenderTarget2D::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0372.md#sym-371608)

<a id="sym-363899"></a>

## UNiagaraDataInterfaceRenderTarget2D::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 93 · prototype

```
bool UNiagaraDataInterfaceRenderTarget2D::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371609)

<a id="sym-363900"></a>

## UNiagaraDataInterfaceRenderTarget2D::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 94 · prototype

```
bool UNiagaraDataInterfaceRenderTarget2D::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371610)

<a id="sym-363901"></a>

## UNiagaraDataInterfaceRenderTarget2D::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 98 · prototype

```
bool UNiagaraDataInterfaceRenderTarget2D::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371611)

<a id="sym-363902"></a>

## UNiagaraDataInterfaceRenderTarget2D::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 99 · prototype

```
void UNiagaraDataInterfaceRenderTarget2D::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371612)

<a id="sym-363903"></a>

## UNiagaraDataInterfaceRenderTarget2D::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 100 · prototype

```
bool UNiagaraDataInterfaceRenderTarget2D::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371613)

<a id="sym-363904"></a>

## UNiagaraDataInterfaceRenderTarget2D::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 102 · prototype

```
void UNiagaraDataInterfaceRenderTarget2D::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371614)

<a id="sym-363905"></a>

## UNiagaraDataInterfaceRenderTarget2D::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 103 · prototype

```
void UNiagaraDataInterfaceRenderTarget2D::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371615)

<a id="sym-363906"></a>

## UNiagaraDataInterfaceRenderTarget2D::GetGpuDispatchType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 106 · function

```
ENiagaraGpuDispatchType UNiagaraDataInterfaceRenderTarget2D::GetGpuDispatchType() const
```

AST · строки 106–106

```
106 Возвращает ENiagaraGpuDispatchType::TwoD
```

<a id="sym-363907"></a>

## UNiagaraDataInterfaceRenderTarget2D::GetGpuDispatchNumThreads

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 107 · function

```
FIntVector UNiagaraDataInterfaceRenderTarget2D::GetGpuDispatchNumThreads() const
```

Возвращает результат FIntVector с аргументами 8, 8, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает FIntVector(8, 8, 1)
```

<a id="sym-363908"></a>

## UNiagaraDataInterfaceRenderTarget2D::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 110 · function

```
void UNiagaraDataInterfaceRenderTarget2D::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-363909"></a>

## UNiagaraDataInterfaceRenderTarget2D::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 111 · prototype

```
bool UNiagaraDataInterfaceRenderTarget2D::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371616)

<a id="sym-363910"></a>

## UNiagaraDataInterfaceRenderTarget2D::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 112 · prototype

```
void UNiagaraDataInterfaceRenderTarget2D::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371617)

<a id="sym-363911"></a>

## UNiagaraDataInterfaceRenderTarget2D::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 113 · prototype

```
bool UNiagaraDataInterfaceRenderTarget2D::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0372.md#sym-371636)

<a id="sym-363912"></a>

## UNiagaraDataInterfaceRenderTarget2D::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 114 · function

```
int32 UNiagaraDataInterfaceRenderTarget2D::PerInstanceDataSize() const
```

Возвращает результат sizeof с аргументами FRenderTarget2DRWInstanceData_GameThread. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает sizeof(FRenderTarget2DRWInstanceData_GameThread)
```

<a id="sym-363913"></a>

## UNiagaraDataInterfaceRenderTarget2D::PerInstanceTickPostSimulate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 115 · prototype

```
bool UNiagaraDataInterfaceRenderTarget2D::PerInstanceTickPostSimulate(void * PerInstanceData,FNiagaraSystemInstance * InSystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0372.md#sym-371637)

<a id="sym-363914"></a>

## UNiagaraDataInterfaceRenderTarget2D::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 116 · function

```
bool UNiagaraDataInterfaceRenderTarget2D::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 116–116

```
116 Возвращает true
```

<a id="sym-363915"></a>

## UNiagaraDataInterfaceRenderTarget2D::HasPostSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 117 · function

```
bool UNiagaraDataInterfaceRenderTarget2D::HasPostSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 117–117

```
117 Возвращает true
```

<a id="sym-363916"></a>

## UNiagaraDataInterfaceRenderTarget2D::CanExposeVariables

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 119 · function

```
bool UNiagaraDataInterfaceRenderTarget2D::CanExposeVariables() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 119–119

```
119 Возвращает true
```

<a id="sym-363917"></a>

## UNiagaraDataInterfaceRenderTarget2D::GetExposedVariables

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 120 · prototype

```
void UNiagaraDataInterfaceRenderTarget2D::GetExposedVariables(TArray<FNiagaraVariableBase> & OutVariables) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371619)

<a id="sym-363918"></a>

## UNiagaraDataInterfaceRenderTarget2D::GetExposedVariableValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 121 · prototype

```
bool UNiagaraDataInterfaceRenderTarget2D::GetExposedVariableValue(const FNiagaraVariableBase & InVariable,void * InPerInstanceData,FNiagaraSystemInstance * InSystemInstance,void * OutData) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371620)

<a id="sym-363919"></a>

## UNiagaraDataInterfaceRenderTarget2D::CanRenderVariablesToCanvas

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 123 · function

```
bool UNiagaraDataInterfaceRenderTarget2D::CanRenderVariablesToCanvas() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 123–123

```
123 Возвращает true
```

<a id="sym-363920"></a>

## UNiagaraDataInterfaceRenderTarget2D::GetCanvasVariables

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 124 · prototype

```
void UNiagaraDataInterfaceRenderTarget2D::GetCanvasVariables(TArray<FNiagaraVariableBase> & OutVariables) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371621)

<a id="sym-363921"></a>

## UNiagaraDataInterfaceRenderTarget2D::RenderVariableToCanvas

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 125 · prototype

```
bool UNiagaraDataInterfaceRenderTarget2D::RenderVariableToCanvas(FNiagaraSystemInstanceID SystemInstanceID,FName VariableName,class FCanvas * Canvas,const FIntRect & DrawRect) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371622)

<a id="sym-363922"></a>

## UNiagaraDataInterfaceRenderTarget2D::SimCacheBeginWrite

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 129 · prototype

```
UObject * UNiagaraDataInterfaceRenderTarget2D::SimCacheBeginWrite(UObject * SimCache,FNiagaraSystemInstance * NiagaraSystemInstance,const void * OptionalPerInstanceData,FNiagaraSimCacheFeedbackContext & FeedbackContext) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371623)

Комментарий исходника

```
~ INiagaraSimCacheCustomStorageInterface interface BEGIN
```

<a id="sym-363923"></a>

## UNiagaraDataInterfaceRenderTarget2D::SimCacheWriteFrame

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 130 · prototype

```
bool UNiagaraDataInterfaceRenderTarget2D::SimCacheWriteFrame(UObject * StorageObject,int FrameIndex,FNiagaraSystemInstance * SystemInstance,const void * OptionalPerInstanceData,FNiagaraSimCacheFeedbackContext & FeedbackContext) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371624)

<a id="sym-363924"></a>

## UNiagaraDataInterfaceRenderTarget2D::SimCacheEndWrite

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 131 · prototype

```
bool UNiagaraDataInterfaceRenderTarget2D::SimCacheEndWrite(UObject * StorageObject) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371626)

<a id="sym-363925"></a>

## UNiagaraDataInterfaceRenderTarget2D::SimCacheReadFrame

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 132 · prototype

```
bool UNiagaraDataInterfaceRenderTarget2D::SimCacheReadFrame(const FNiagaraSimCacheDataInterfaceReadContext & ReadContext)
```

[Разбор связанной реализации](symbols-0372.md#sym-371627)

<a id="sym-363926"></a>

## UNiagaraDataInterfaceRenderTarget2D::SimCacheCompareFrame

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 133 · prototype

```
bool UNiagaraDataInterfaceRenderTarget2D::SimCacheCompareFrame(const UObject * LhsStorageObject,const UObject * RhsStorageObject,int FrameIndex,TOptional<float> Tolerance,FString & OutErrors) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371629)

<a id="sym-363927"></a>

## UNiagaraDataInterfaceRenderTarget2D::SimCacheToJson

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 134 · prototype

```
TSharedPtr<FJsonObject> UNiagaraDataInterfaceRenderTarget2D::SimCacheToJson(const UObject * StorageObject,int FrameIndex,TOptional<FString> TargetFolder,TOptional<FString> FilenamePrefix) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371630)

<a id="sym-363928"></a>

## UNiagaraDataInterfaceRenderTarget2D::VMGetSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 137 · prototype

```
void UNiagaraDataInterfaceRenderTarget2D::VMGetSize(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371633)

<a id="sym-363929"></a>

## UNiagaraDataInterfaceRenderTarget2D::VMSetSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 138 · prototype

```
void UNiagaraDataInterfaceRenderTarget2D::VMSetSize(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371631)

<a id="sym-363930"></a>

## UNiagaraDataInterfaceRenderTarget2D::VMReleaseResources

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 139 · prototype

```
void UNiagaraDataInterfaceRenderTarget2D::VMReleaseResources(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371632)

<a id="sym-363931"></a>

## UNiagaraDataInterfaceRenderTarget2D::VMGetNumMipLevels

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 140 · prototype

```
void UNiagaraDataInterfaceRenderTarget2D::VMGetNumMipLevels(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371634)

<a id="sym-363932"></a>

## UNiagaraDataInterfaceRenderTarget2D::VMSetFormat

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 141 · prototype

```
void UNiagaraDataInterfaceRenderTarget2D::VMSetFormat(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371635)

<a id="sym-363933"></a>

## UNiagaraDataInterfaceRenderTarget2D::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2D.h, строка 182 · prototype

```
void UNiagaraDataInterfaceRenderTarget2D::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371606)

<a id="sym-363934"></a>

## FRenderTarget2DArrayRWInstanceData_RenderThread::UpdateMemoryStats

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2DArray.h, строка 48 · prototype

```
void FRenderTarget2DArrayRWInstanceData_RenderThread::UpdateMemoryStats()
```

[Разбор связанной реализации](symbols-0372.md#sym-371643)

<a id="sym-363935"></a>

## FNiagaraDataInterfaceProxyRenderTarget2DArrayProxy::FNiagaraDataInterfaceProxyRenderTarget2DArrayProxy

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2DArray.h, строка 55 · function

```
FNiagaraDataInterfaceProxyRenderTarget2DArrayProxy::FNiagaraDataInterfaceProxyRenderTarget2DArrayProxy()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-363936"></a>

## FNiagaraDataInterfaceProxyRenderTarget2DArrayProxy::ConsumePerInstanceDataFromGameThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2DArray.h, строка 56 · function

```
void FNiagaraDataInterfaceProxyRenderTarget2DArrayProxy::ConsumePerInstanceDataFromGameThread(void * PerInstanceData,const FNiagaraSystemInstanceID & Instance)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-363937"></a>

## FNiagaraDataInterfaceProxyRenderTarget2DArrayProxy::PerInstanceDataPassedToRenderThreadSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2DArray.h, строка 57 · function

```
int32 FNiagaraDataInterfaceProxyRenderTarget2DArrayProxy::PerInstanceDataPassedToRenderThreadSize() const
```

AST · строки 57–60

```
59 Возвращает 0
```

<a id="sym-363938"></a>

## FNiagaraDataInterfaceProxyRenderTarget2DArrayProxy::PostSimulate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2DArray.h, строка 62 · prototype

```
void FNiagaraDataInterfaceProxyRenderTarget2DArrayProxy::PostSimulate(const FNDIGpuComputePostSimulateContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371668)

<a id="sym-363939"></a>

## FNiagaraDataInterfaceProxyRenderTarget2DArrayProxy::GetDispatchArgs

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2DArray.h, строка 64 · prototype

```
void FNiagaraDataInterfaceProxyRenderTarget2DArrayProxy::GetDispatchArgs(const FNDIGpuComputeDispatchArgsGenContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371669)

<a id="sym-363940"></a>

## UNiagaraDataInterfaceRenderTarget2DArray::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2DArray.h, строка 77 · prototype

```
void UNiagaraDataInterfaceRenderTarget2DArray::PostInitProperties()
```

[Разбор связанной реализации](symbols-0372.md#sym-371645)

<a id="sym-363941"></a>

## UNiagaraDataInterfaceRenderTarget2DArray::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2DArray.h, строка 81 · function

```
bool UNiagaraDataInterfaceRenderTarget2DArray::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 81–81

```
81 Возвращает true
```

<a id="sym-363942"></a>

## UNiagaraDataInterfaceRenderTarget2DArray::UpgradeFunctionCall

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2DArray.h, строка 83 · prototype

```
bool UNiagaraDataInterfaceRenderTarget2DArray::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

[Разбор связанной реализации](symbols-0372.md#sym-371647)

<a id="sym-363943"></a>

## UNiagaraDataInterfaceRenderTarget2DArray::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2DArray.h, строка 85 · prototype

```
void UNiagaraDataInterfaceRenderTarget2DArray::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0372.md#sym-371648)

<a id="sym-363944"></a>

## UNiagaraDataInterfaceRenderTarget2DArray::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2DArray.h, строка 87 · prototype

```
bool UNiagaraDataInterfaceRenderTarget2DArray::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371649)

<a id="sym-363945"></a>

## UNiagaraDataInterfaceRenderTarget2DArray::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2DArray.h, строка 88 · prototype

```
bool UNiagaraDataInterfaceRenderTarget2DArray::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371650)

<a id="sym-363946"></a>

## UNiagaraDataInterfaceRenderTarget2DArray::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2DArray.h, строка 92 · prototype

```
bool UNiagaraDataInterfaceRenderTarget2DArray::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371651)

<a id="sym-363947"></a>

## UNiagaraDataInterfaceRenderTarget2DArray::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2DArray.h, строка 93 · prototype

```
void UNiagaraDataInterfaceRenderTarget2DArray::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371652)

<a id="sym-363948"></a>

## UNiagaraDataInterfaceRenderTarget2DArray::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2DArray.h, строка 94 · prototype

```
bool UNiagaraDataInterfaceRenderTarget2DArray::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371653)

<a id="sym-363949"></a>

## UNiagaraDataInterfaceRenderTarget2DArray::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2DArray.h, строка 96 · prototype

```
void UNiagaraDataInterfaceRenderTarget2DArray::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371654)

<a id="sym-363950"></a>

## UNiagaraDataInterfaceRenderTarget2DArray::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2DArray.h, строка 97 · prototype

```
void UNiagaraDataInterfaceRenderTarget2DArray::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371655)

<a id="sym-363951"></a>

## UNiagaraDataInterfaceRenderTarget2DArray::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2DArray.h, строка 99 · function

```
void UNiagaraDataInterfaceRenderTarget2DArray::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-363952"></a>

## UNiagaraDataInterfaceRenderTarget2DArray::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2DArray.h, строка 100 · prototype

```
bool UNiagaraDataInterfaceRenderTarget2DArray::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371656)

<a id="sym-363953"></a>

## UNiagaraDataInterfaceRenderTarget2DArray::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2DArray.h, строка 101 · prototype

```
void UNiagaraDataInterfaceRenderTarget2DArray::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371657)

<a id="sym-363954"></a>

## UNiagaraDataInterfaceRenderTarget2DArray::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2DArray.h, строка 102 · prototype

```
bool UNiagaraDataInterfaceRenderTarget2DArray::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0372.md#sym-371665)

<a id="sym-363955"></a>

## UNiagaraDataInterfaceRenderTarget2DArray::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2DArray.h, строка 103 · function

```
int32 UNiagaraDataInterfaceRenderTarget2DArray::PerInstanceDataSize() const
```

Возвращает результат sizeof с аргументами FRenderTarget2DArrayRWInstanceData_GameThread. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает sizeof(FRenderTarget2DArrayRWInstanceData_GameThread)
```

<a id="sym-363956"></a>

## UNiagaraDataInterfaceRenderTarget2DArray::PerInstanceTickPostSimulate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2DArray.h, строка 104 · prototype

```
bool UNiagaraDataInterfaceRenderTarget2DArray::PerInstanceTickPostSimulate(void * PerInstanceData,FNiagaraSystemInstance * InSystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0372.md#sym-371666)

<a id="sym-363957"></a>

## UNiagaraDataInterfaceRenderTarget2DArray::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2DArray.h, строка 105 · function

```
bool UNiagaraDataInterfaceRenderTarget2DArray::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 105–105

```
105 Возвращает true
```

<a id="sym-363958"></a>

## UNiagaraDataInterfaceRenderTarget2DArray::HasPostSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2DArray.h, строка 106 · function

```
bool UNiagaraDataInterfaceRenderTarget2DArray::HasPostSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 106–106

```
106 Возвращает true
```

<a id="sym-363959"></a>

## UNiagaraDataInterfaceRenderTarget2DArray::CanExposeVariables

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2DArray.h, строка 108 · function

```
bool UNiagaraDataInterfaceRenderTarget2DArray::CanExposeVariables() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 108–108

```
108 Возвращает true
```

<a id="sym-363960"></a>

## UNiagaraDataInterfaceRenderTarget2DArray::GetExposedVariables

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2DArray.h, строка 109 · prototype

```
void UNiagaraDataInterfaceRenderTarget2DArray::GetExposedVariables(TArray<FNiagaraVariableBase> & OutVariables) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371659)

<a id="sym-363961"></a>

## UNiagaraDataInterfaceRenderTarget2DArray::GetExposedVariableValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2DArray.h, строка 110 · prototype

```
bool UNiagaraDataInterfaceRenderTarget2DArray::GetExposedVariableValue(const FNiagaraVariableBase & InVariable,void * InPerInstanceData,FNiagaraSystemInstance * InSystemInstance,void * OutData) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371660)

<a id="sym-363962"></a>

## UNiagaraDataInterfaceRenderTarget2DArray::VMGetSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2DArray.h, строка 113 · prototype

```
void UNiagaraDataInterfaceRenderTarget2DArray::VMGetSize(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371662)

Комментарий исходника

```
~ UNiagaraDataInterface interface END
```

<a id="sym-363963"></a>

## UNiagaraDataInterfaceRenderTarget2DArray::VMSetSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2DArray.h, строка 114 · prototype

```
void UNiagaraDataInterfaceRenderTarget2DArray::VMSetSize(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371661)

<a id="sym-363964"></a>

## UNiagaraDataInterfaceRenderTarget2DArray::VMGetNumMipLevels

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2DArray.h, строка 115 · prototype

```
void UNiagaraDataInterfaceRenderTarget2DArray::VMGetNumMipLevels(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371663)

<a id="sym-363965"></a>

## UNiagaraDataInterfaceRenderTarget2DArray::VMSetFormat

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2DArray.h, строка 116 · prototype

```
void UNiagaraDataInterfaceRenderTarget2DArray::VMSetFormat(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371664)

<a id="sym-363966"></a>

## UNiagaraDataInterfaceRenderTarget2DArray::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTarget2DArray.h, строка 150 · prototype

```
void UNiagaraDataInterfaceRenderTarget2DArray::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371646)

<a id="sym-363967"></a>

## FRenderTargetCubeRWInstanceData_RenderThread::UpdateMemoryStats

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetCube.h, строка 47 · prototype

```
void FRenderTargetCubeRWInstanceData_RenderThread::UpdateMemoryStats()
```

[Разбор связанной реализации](symbols-0372.md#sym-371678)

<a id="sym-363968"></a>

## FNiagaraDataInterfaceProxyRenderTargetCubeProxy::PerInstanceDataPassedToRenderThreadSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetCube.h, строка 54 · function

```
int32 FNiagaraDataInterfaceProxyRenderTargetCubeProxy::PerInstanceDataPassedToRenderThreadSize() const
```

AST · строки 54–54

```
54 Возвращает 0
```

<a id="sym-363969"></a>

## FNiagaraDataInterfaceProxyRenderTargetCubeProxy::PostSimulate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetCube.h, строка 55 · prototype

```
void FNiagaraDataInterfaceProxyRenderTargetCubeProxy::PostSimulate(const FNDIGpuComputePostSimulateContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371703)

<a id="sym-363970"></a>

## FNiagaraDataInterfaceProxyRenderTargetCubeProxy::GetDispatchArgs

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetCube.h, строка 57 · prototype

```
void FNiagaraDataInterfaceProxyRenderTargetCubeProxy::GetDispatchArgs(const FNDIGpuComputeDispatchArgsGenContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371704)

<a id="sym-363971"></a>

## UNiagaraDataInterfaceRenderTargetCube::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetCube.h, строка 70 · prototype

```
void UNiagaraDataInterfaceRenderTargetCube::PostInitProperties()
```

[Разбор связанной реализации](symbols-0372.md#sym-371680)

<a id="sym-363972"></a>

## UNiagaraDataInterfaceRenderTargetCube::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetCube.h, строка 74 · function

```
bool UNiagaraDataInterfaceRenderTargetCube::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 74–74

```
74 Возвращает true
```

<a id="sym-363973"></a>

## UNiagaraDataInterfaceRenderTargetCube::UpgradeFunctionCall

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetCube.h, строка 76 · prototype

```
bool UNiagaraDataInterfaceRenderTargetCube::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

[Разбор связанной реализации](symbols-0372.md#sym-371682)

<a id="sym-363974"></a>

## UNiagaraDataInterfaceRenderTargetCube::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetCube.h, строка 78 · prototype

```
void UNiagaraDataInterfaceRenderTargetCube::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0372.md#sym-371683)

<a id="sym-363975"></a>

## UNiagaraDataInterfaceRenderTargetCube::Equals

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetCube.h, строка 80 · prototype

```
bool UNiagaraDataInterfaceRenderTargetCube::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371684)

<a id="sym-363976"></a>

## UNiagaraDataInterfaceRenderTargetCube::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetCube.h, строка 81 · prototype

```
bool UNiagaraDataInterfaceRenderTargetCube::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371685)

<a id="sym-363977"></a>

## UNiagaraDataInterfaceRenderTargetCube::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetCube.h, строка 85 · prototype

```
bool UNiagaraDataInterfaceRenderTargetCube::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371686)

<a id="sym-363978"></a>

## UNiagaraDataInterfaceRenderTargetCube::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetCube.h, строка 86 · prototype

```
void UNiagaraDataInterfaceRenderTargetCube::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371687)

<a id="sym-363979"></a>

## UNiagaraDataInterfaceRenderTargetCube::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetCube.h, строка 87 · prototype

```
bool UNiagaraDataInterfaceRenderTargetCube::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0372.md#sym-371688)

<a id="sym-363980"></a>

## UNiagaraDataInterfaceRenderTargetCube::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetCube.h, строка 89 · prototype

```
void UNiagaraDataInterfaceRenderTargetCube::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371689)

<a id="sym-363981"></a>

## UNiagaraDataInterfaceRenderTargetCube::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetCube.h, строка 90 · prototype

```
void UNiagaraDataInterfaceRenderTargetCube::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371690)

<a id="sym-363982"></a>

## UNiagaraDataInterfaceRenderTargetCube::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetCube.h, строка 92 · function

```
void UNiagaraDataInterfaceRenderTargetCube::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-363983"></a>

## UNiagaraDataInterfaceRenderTargetCube::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetCube.h, строка 93 · prototype

```
bool UNiagaraDataInterfaceRenderTargetCube::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371691)

<a id="sym-363984"></a>

## UNiagaraDataInterfaceRenderTargetCube::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetCube.h, строка 94 · prototype

```
void UNiagaraDataInterfaceRenderTargetCube::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0372.md#sym-371692)

<a id="sym-363985"></a>

## UNiagaraDataInterfaceRenderTargetCube::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetCube.h, строка 95 · prototype

```
bool UNiagaraDataInterfaceRenderTargetCube::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0372.md#sym-371700)

<a id="sym-363986"></a>

## UNiagaraDataInterfaceRenderTargetCube::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetCube.h, строка 96 · function

```
int32 UNiagaraDataInterfaceRenderTargetCube::PerInstanceDataSize() const
```

Возвращает результат sizeof с аргументами FRenderTargetCubeRWInstanceData_GameThread. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает sizeof(FRenderTargetCubeRWInstanceData_GameThread)
```

<a id="sym-363987"></a>

## UNiagaraDataInterfaceRenderTargetCube::PerInstanceTickPostSimulate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetCube.h, строка 97 · prototype

```
bool UNiagaraDataInterfaceRenderTargetCube::PerInstanceTickPostSimulate(void * PerInstanceData,FNiagaraSystemInstance * InSystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0372.md#sym-371701)

<a id="sym-363988"></a>

## UNiagaraDataInterfaceRenderTargetCube::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetCube.h, строка 98 · function

```
bool UNiagaraDataInterfaceRenderTargetCube::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 98–98

```
98 Возвращает true
```

<a id="sym-363989"></a>

## UNiagaraDataInterfaceRenderTargetCube::HasPostSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetCube.h, строка 99 · function

```
bool UNiagaraDataInterfaceRenderTargetCube::HasPostSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 99–99

```
99 Возвращает true
```

<a id="sym-363990"></a>

## UNiagaraDataInterfaceRenderTargetCube::CanExposeVariables

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetCube.h, строка 101 · function

```
bool UNiagaraDataInterfaceRenderTargetCube::CanExposeVariables() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 101–101

```
101 Возвращает true
```

<a id="sym-363991"></a>

## UNiagaraDataInterfaceRenderTargetCube::GetExposedVariables

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetCube.h, строка 102 · prototype

```
void UNiagaraDataInterfaceRenderTargetCube::GetExposedVariables(TArray<FNiagaraVariableBase> & OutVariables) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371694)

<a id="sym-363992"></a>

## UNiagaraDataInterfaceRenderTargetCube::GetExposedVariableValue

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetCube.h, строка 103 · prototype

```
bool UNiagaraDataInterfaceRenderTargetCube::GetExposedVariableValue(const FNiagaraVariableBase & InVariable,void * InPerInstanceData,FNiagaraSystemInstance * InSystemInstance,void * OutData) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371695)

<a id="sym-363993"></a>

## UNiagaraDataInterfaceRenderTargetCube::VMGetSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetCube.h, строка 106 · prototype

```
void UNiagaraDataInterfaceRenderTargetCube::VMGetSize(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371697)

<a id="sym-363994"></a>

## UNiagaraDataInterfaceRenderTargetCube::VMSetSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetCube.h, строка 107 · prototype

```
void UNiagaraDataInterfaceRenderTargetCube::VMSetSize(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371696)

<a id="sym-363995"></a>

## UNiagaraDataInterfaceRenderTargetCube::VMGetNumMipLevels

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetCube.h, строка 108 · prototype

```
void UNiagaraDataInterfaceRenderTargetCube::VMGetNumMipLevels(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371698)

<a id="sym-363996"></a>

## UNiagaraDataInterfaceRenderTargetCube::VMSetFormat

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetCube.h, строка 109 · prototype

```
void UNiagaraDataInterfaceRenderTargetCube::VMSetFormat(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371699)

<a id="sym-363997"></a>

## UNiagaraDataInterfaceRenderTargetCube::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetCube.h, строка 143 · prototype

```
void UNiagaraDataInterfaceRenderTargetCube::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0372.md#sym-371681)

<a id="sym-363998"></a>

## FRenderTargetVolumeRWInstanceData_RenderThread::UpdateMemoryStats

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 47 · prototype

```
void FRenderTargetVolumeRWInstanceData_RenderThread::UpdateMemoryStats()
```

[Разбор связанной реализации](symbols-0372.md#sym-371707)

<a id="sym-363999"></a>

## FNiagaraDataInterfaceProxyRenderTargetVolumeProxy::PerInstanceDataPassedToRenderThreadSize

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 54 · function

```
int32 FNiagaraDataInterfaceProxyRenderTargetVolumeProxy::PerInstanceDataPassedToRenderThreadSize() const
```

AST · строки 54–54

```
54 Возвращает 0
```

<a id="sym-364000"></a>

## FNiagaraDataInterfaceProxyRenderTargetVolumeProxy::PostSimulate

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraDataInterfaceRenderTargetVolume.h, строка 55 · prototype

```
void FNiagaraDataInterfaceProxyRenderTargetVolumeProxy::PostSimulate(const FNDIGpuComputePostSimulateContext & Context)
```

[Разбор связанной реализации](symbols-0372.md#sym-371741)

