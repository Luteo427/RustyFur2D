# Записи 367001–368000

[По модулям](README.md) · [Предыдущий том](symbols-0367.md) · [Следующий том](symbols-0369.md)

<a id="sym-367001"></a>

## FNiagaraStatelessExpressionVec3Divide::IsConstant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec3.h, строка 128 · prototype

```
bool FNiagaraStatelessExpressionVec3Divide::IsConstant() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375871)

<a id="sym-367002"></a>

## FNiagaraStatelessExpressionVec4::GetOutputTypeDef

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec4.h, строка 16 · function

```
FNiagaraTypeDefinition FNiagaraStatelessExpressionVec4::GetOutputTypeDef() const
```

Возвращает результат FNiagaraTypeDefinition::GetVec4Def без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает FNiagaraTypeDefinition::GetVec4Def()
```

<a id="sym-367003"></a>

## FNiagaraStatelessExpressionVec4::Build

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec4.h, строка 17 · prototype

```
FInstancedStruct FNiagaraStatelessExpressionVec4::Build(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375872)

<a id="sym-367004"></a>

## FNiagaraStatelessExpressionVec4::Evaluate

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec4.h, строка 18 · function

```
void FNiagaraStatelessExpressionVec4::Evaluate(const FEvaluateContext & Context,void * ValueAddress) const
```

AST · строки 18–18

```
18 Записывает в *static_cast<FVector4f*>(ValueAddress) значение EvaluateInternal(Context)
```

<a id="sym-367005"></a>

## FNiagaraStatelessExpressionVec4::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec4.h, строка 20 · function

```
FInstancedStruct FNiagaraStatelessExpressionVec4::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 20–20

```
20 Вызывает checkNoEntry()
20 Возвращает FInstancedStruct()
```

<a id="sym-367006"></a>

## FNiagaraStatelessExpressionVec4::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec4.h, строка 21 · function

```
FVector4f FNiagaraStatelessExpressionVec4::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 21–21

```
21 Вызывает checkNoEntry()
21 Возвращает FVector4f::Zero()
```

<a id="sym-367007"></a>

## FNiagaraStatelessExpressionVec4Constant::~FNiagaraStatelessExpressionVec4Constant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec4.h, строка 31 · prototype

```
FNiagaraStatelessExpressionVec4Constant::~FNiagaraStatelessExpressionVec4Constant()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-367008"></a>

## FNiagaraStatelessExpressionVec4Constant::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec4.h, строка 32 · prototype

```
FVector4f FNiagaraStatelessExpressionVec4Constant::EvaluateInternal(const FEvaluateContext & Context) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375873)

<a id="sym-367009"></a>

## FNiagaraStatelessExpressionVec4Constant::IsConstant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec4.h, строка 33 · prototype

```
bool FNiagaraStatelessExpressionVec4Constant::IsConstant() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375874)

<a id="sym-367010"></a>

## FNiagaraStatelessExpressionVec4Binding::~FNiagaraStatelessExpressionVec4Binding

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec4.h, строка 46 · prototype

```
FNiagaraStatelessExpressionVec4Binding::~FNiagaraStatelessExpressionVec4Binding()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-367011"></a>

## FNiagaraStatelessExpressionVec4Binding::IsConstant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec4.h, строка 47 · function

```
bool FNiagaraStatelessExpressionVec4Binding::IsConstant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

<a id="sym-367012"></a>

## FNiagaraStatelessExpressionVec4Binding::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec4.h, строка 48 · prototype

```
FInstancedStruct FNiagaraStatelessExpressionVec4Binding::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375875)

<a id="sym-367013"></a>

## FNiagaraStatelessExpressionVec4Binding::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec4.h, строка 49 · prototype

```
FVector4f FNiagaraStatelessExpressionVec4Binding::EvaluateInternal(const FEvaluateContext & Context) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375876)

<a id="sym-367014"></a>

## FNiagaraStatelessExpressionVec4Add::FNiagaraStatelessExpressionVec4Add

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec4.h, строка 64 · prototype

```
FNiagaraStatelessExpressionVec4Add::FNiagaraStatelessExpressionVec4Add()
```

[Разбор связанной реализации](symbols-0376.md#sym-375877)

<a id="sym-367015"></a>

## FNiagaraStatelessExpressionVec4Add::~FNiagaraStatelessExpressionVec4Add

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec4.h, строка 65 · prototype

```
FNiagaraStatelessExpressionVec4Add::~FNiagaraStatelessExpressionVec4Add()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-367016"></a>

## FNiagaraStatelessExpressionVec4Add::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec4.h, строка 66 · prototype

```
FInstancedStruct FNiagaraStatelessExpressionVec4Add::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375878)

<a id="sym-367017"></a>

## FNiagaraStatelessExpressionVec4Add::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec4.h, строка 67 · prototype

```
FVector4f FNiagaraStatelessExpressionVec4Add::EvaluateInternal(const FEvaluateContext & Context) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375879)

<a id="sym-367018"></a>

## FNiagaraStatelessExpressionVec4Add::IsConstant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec4.h, строка 68 · prototype

```
bool FNiagaraStatelessExpressionVec4Add::IsConstant() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375880)

<a id="sym-367019"></a>

## FNiagaraStatelessExpressionVec4Subtract::FNiagaraStatelessExpressionVec4Subtract

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec4.h, строка 84 · prototype

```
FNiagaraStatelessExpressionVec4Subtract::FNiagaraStatelessExpressionVec4Subtract()
```

[Разбор связанной реализации](symbols-0376.md#sym-375881)

<a id="sym-367020"></a>

## FNiagaraStatelessExpressionVec4Subtract::~FNiagaraStatelessExpressionVec4Subtract

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec4.h, строка 85 · prototype

```
FNiagaraStatelessExpressionVec4Subtract::~FNiagaraStatelessExpressionVec4Subtract()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-367021"></a>

## FNiagaraStatelessExpressionVec4Subtract::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec4.h, строка 86 · prototype

```
FInstancedStruct FNiagaraStatelessExpressionVec4Subtract::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375882)

<a id="sym-367022"></a>

## FNiagaraStatelessExpressionVec4Subtract::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec4.h, строка 87 · prototype

```
FVector4f FNiagaraStatelessExpressionVec4Subtract::EvaluateInternal(const FEvaluateContext & Context) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375883)

<a id="sym-367023"></a>

## FNiagaraStatelessExpressionVec4Subtract::IsConstant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec4.h, строка 88 · prototype

```
bool FNiagaraStatelessExpressionVec4Subtract::IsConstant() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375884)

<a id="sym-367024"></a>

## FNiagaraStatelessExpressionVec4Multiply::FNiagaraStatelessExpressionVec4Multiply

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec4.h, строка 104 · prototype

```
FNiagaraStatelessExpressionVec4Multiply::FNiagaraStatelessExpressionVec4Multiply()
```

[Разбор связанной реализации](symbols-0376.md#sym-375885)

<a id="sym-367025"></a>

## FNiagaraStatelessExpressionVec4Multiply::~FNiagaraStatelessExpressionVec4Multiply

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec4.h, строка 105 · prototype

```
FNiagaraStatelessExpressionVec4Multiply::~FNiagaraStatelessExpressionVec4Multiply()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-367026"></a>

## FNiagaraStatelessExpressionVec4Multiply::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec4.h, строка 106 · prototype

```
FInstancedStruct FNiagaraStatelessExpressionVec4Multiply::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375886)

<a id="sym-367027"></a>

## FNiagaraStatelessExpressionVec4Multiply::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec4.h, строка 107 · prototype

```
FVector4f FNiagaraStatelessExpressionVec4Multiply::EvaluateInternal(const FEvaluateContext & Context) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375887)

<a id="sym-367028"></a>

## FNiagaraStatelessExpressionVec4Multiply::IsConstant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec4.h, строка 108 · prototype

```
bool FNiagaraStatelessExpressionVec4Multiply::IsConstant() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375888)

<a id="sym-367029"></a>

## FNiagaraStatelessExpressionVec4Divide::FNiagaraStatelessExpressionVec4Divide

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec4.h, строка 124 · prototype

```
FNiagaraStatelessExpressionVec4Divide::FNiagaraStatelessExpressionVec4Divide()
```

[Разбор связанной реализации](symbols-0376.md#sym-375889)

<a id="sym-367030"></a>

## FNiagaraStatelessExpressionVec4Divide::~FNiagaraStatelessExpressionVec4Divide

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec4.h, строка 125 · prototype

```
FNiagaraStatelessExpressionVec4Divide::~FNiagaraStatelessExpressionVec4Divide()
```

Явное объявление · строки 125–125

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-367031"></a>

## FNiagaraStatelessExpressionVec4Divide::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec4.h, строка 126 · prototype

```
FInstancedStruct FNiagaraStatelessExpressionVec4Divide::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375890)

<a id="sym-367032"></a>

## FNiagaraStatelessExpressionVec4Divide::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec4.h, строка 127 · prototype

```
FVector4f FNiagaraStatelessExpressionVec4Divide::EvaluateInternal(const FEvaluateContext & Context) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375891)

<a id="sym-367033"></a>

## FNiagaraStatelessExpressionVec4Divide::IsConstant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec4.h, строка 128 · prototype

```
bool FNiagaraStatelessExpressionVec4Divide::IsConstant() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375892)

<a id="sym-367034"></a>

## FNiagaraStatelessSystemScaleBuildData::GetName

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModuleCommon.h, строка 14 · prototype

```
FName FNiagaraStatelessSystemScaleBuildData::GetName()
```

[Разбор связанной реализации](symbols-0376.md#sym-375893)

<a id="sym-367035"></a>

## NiagaraStateless::FPhysicsBuildData::GetName

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModuleCommon.h, строка 128 · prototype

```
FName NiagaraStateless::FPhysicsBuildData::GetName()
```

[Разбор связанной реализации](symbols-0376.md#sym-375894)

<a id="sym-367036"></a>

## NiagaraStateless::DirectionToQuat

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModuleCommon.h, строка 169 · prototype

```
FQuat4f NiagaraStateless::DirectionToQuat(FVector3f Direction)
```

[Разбор связанной реализации](symbols-0376.md#sym-375895)

<a id="sym-367037"></a>

## UNiagaraStatelessModule_AccelerationForce::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_AccelerationForce.h, строка 23 · prototype

```
void UNiagaraStatelessModule_AccelerationForce::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375896)

<a id="sym-367038"></a>

## UNiagaraStatelessModule_AccelerationForce::CanDisableModule

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_AccelerationForce.h, строка 26 · function

```
bool UNiagaraStatelessModule_AccelerationForce::CanDisableModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-367039"></a>

## UNiagaraStatelessModule_AddVelocity::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_AddVelocity.h, строка 73 · prototype

```
void UNiagaraStatelessModule_AddVelocity::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375897)

<a id="sym-367040"></a>

## UNiagaraStatelessModule_AddVelocity::CanDisableModule

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_AddVelocity.h, строка 76 · function

```
bool UNiagaraStatelessModule_AddVelocity::CanDisableModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 76–76

```
76 Возвращает true
```

<a id="sym-367041"></a>

## UNiagaraStatelessModule_AddVelocity::CanDebugDraw

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_AddVelocity.h, строка 78 · function

```
bool UNiagaraStatelessModule_AddVelocity::CanDebugDraw() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–78

```
78 Возвращает true
```

<a id="sym-367042"></a>

## UNiagaraStatelessModule_AddVelocity::DrawDebug

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_AddVelocity.h, строка 79 · prototype

```
void UNiagaraStatelessModule_AddVelocity::DrawDebug(const FNiagaraStatelessDrawDebugContext & DrawDebugContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375898)

<a id="sym-367043"></a>

## UNiagaraStatelessModule_ApplyOwnerScaleToAttributes::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ApplyOwnerScaleToAttributes.h, строка 21 · prototype

```
void UNiagaraStatelessModule_ApplyOwnerScaleToAttributes::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375899)

<a id="sym-367044"></a>

## UNiagaraStatelessModule_ApplyOwnerScaleToAttributes::CanDisableModule

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ApplyOwnerScaleToAttributes.h, строка 24 · function

```
bool UNiagaraStatelessModule_ApplyOwnerScaleToAttributes::CanDisableModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-367045"></a>

## UNiagaraStatelessModule_CalculateAccurateVelocity::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_CalculateAccurateVelocity.h, строка 16 · prototype

```
void UNiagaraStatelessModule_CalculateAccurateVelocity::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375901)

<a id="sym-367046"></a>

## UNiagaraStatelessModule_CalculateAccurateVelocity::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_CalculateAccurateVelocity.h, строка 17 · prototype

```
void UNiagaraStatelessModule_CalculateAccurateVelocity::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375902)

<a id="sym-367047"></a>

## UNiagaraStatelessModule_CalculateAccurateVelocity::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_CalculateAccurateVelocity.h, строка 20 · prototype

```
const TCHAR * UNiagaraStatelessModule_CalculateAccurateVelocity::GetShaderTemplatePath() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375903)

<a id="sym-367048"></a>

## UNiagaraStatelessModule_CalculateAccurateVelocity::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_CalculateAccurateVelocity.h, строка 21 · prototype

```
void UNiagaraStatelessModule_CalculateAccurateVelocity::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375904)

<a id="sym-367049"></a>

## UNiagaraStatelessModule_CameraOffset::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_CameraOffset.h, строка 20 · prototype

```
void UNiagaraStatelessModule_CameraOffset::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375906)

<a id="sym-367050"></a>

## UNiagaraStatelessModule_CameraOffset::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_CameraOffset.h, строка 21 · prototype

```
void UNiagaraStatelessModule_CameraOffset::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375907)

<a id="sym-367051"></a>

## UNiagaraStatelessModule_CameraOffset::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_CameraOffset.h, строка 22 · prototype

```
void UNiagaraStatelessModule_CameraOffset::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375908)

<a id="sym-367052"></a>

## UNiagaraStatelessModule_CameraOffset::CanDisableModule

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_CameraOffset.h, строка 25 · function

```
bool UNiagaraStatelessModule_CameraOffset::CanDisableModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-367053"></a>

## UNiagaraStatelessModule_CameraOffset::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_CameraOffset.h, строка 28 · prototype

```
const TCHAR * UNiagaraStatelessModule_CameraOffset::GetShaderTemplatePath() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375909)

<a id="sym-367054"></a>

## UNiagaraStatelessModule_CameraOffset::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_CameraOffset.h, строка 29 · prototype

```
void UNiagaraStatelessModule_CameraOffset::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375910)

<a id="sym-367055"></a>

## UNiagaraStatelessModule_CurlNoiseForce::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_CurlNoiseForce.h, строка 30 · prototype

```
void UNiagaraStatelessModule_CurlNoiseForce::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375911)

<a id="sym-367056"></a>

## UNiagaraStatelessModule_CurlNoiseForce::CanDisableModule

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_CurlNoiseForce.h, строка 33 · function

```
bool UNiagaraStatelessModule_CurlNoiseForce::CanDisableModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-367057"></a>

## UNiagaraStatelessModule_DecalAttributes::GetFeatureMask

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_DecalAttributes.h, строка 37 · prototype

```
ENiagaraStatelessFeatureMask UNiagaraStatelessModule_DecalAttributes::GetFeatureMask() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375915)

<a id="sym-367058"></a>

## UNiagaraStatelessModule_DecalAttributes::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_DecalAttributes.h, строка 38 · prototype

```
void UNiagaraStatelessModule_DecalAttributes::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375916)

<a id="sym-367059"></a>

## UNiagaraStatelessModule_DecalAttributes::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_DecalAttributes.h, строка 39 · prototype

```
void UNiagaraStatelessModule_DecalAttributes::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375917)

<a id="sym-367060"></a>

## UNiagaraStatelessModule_DecalAttributes::IsOrientationEnabled

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_DecalAttributes.h, строка 42 · function

```
bool UNiagaraStatelessModule_DecalAttributes::IsOrientationEnabled() const
```

AST · строки 42–42

```
42 Возвращает bApplyOrientation
```

<a id="sym-367061"></a>

## UNiagaraStatelessModule_DecalAttributes::CanDisableModule

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_DecalAttributes.h, строка 45 · function

```
bool UNiagaraStatelessModule_DecalAttributes::CanDisableModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-367062"></a>

## UNiagaraStatelessModule_DecalAttributes::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_DecalAttributes.h, строка 48 · prototype

```
void UNiagaraStatelessModule_DecalAttributes::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375918)

<a id="sym-367063"></a>

## UNiagaraStatelessModule_Drag::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_Drag.h, строка 22 · prototype

```
void UNiagaraStatelessModule_Drag::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375919)

<a id="sym-367064"></a>

## UNiagaraStatelessModule_Drag::CanDisableModule

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_Drag.h, строка 25 · function

```
bool UNiagaraStatelessModule_Drag::CanDisableModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-367065"></a>

## UNiagaraStatelessModule_DynamicMaterialParameters::GetParameterSet

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_DynamicMaterialParameters.h, строка 70 · prototype

```
const FNiagaraStatelessDynamicParameterSet & UNiagaraStatelessModule_DynamicMaterialParameters::GetParameterSet(int32 ParameterIndex) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375922)

<a id="sym-367066"></a>

## UNiagaraStatelessModule_DynamicMaterialParameters::GetParameterChannelMask

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_DynamicMaterialParameters.h, строка 71 · prototype

```
uint32 UNiagaraStatelessModule_DynamicMaterialParameters::GetParameterChannelMask(int32 ParameterIndex) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375923)

<a id="sym-367067"></a>

## UNiagaraStatelessModule_DynamicMaterialParameters::GetParameterChannelDistribution

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_DynamicMaterialParameters.h, строка 72 · prototype

```
const FNiagaraDistributionFloat & UNiagaraStatelessModule_DynamicMaterialParameters::GetParameterChannelDistribution(int32 ParameterIndex,int32 ChannelIndex) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375924)

<a id="sym-367068"></a>

## UNiagaraStatelessModule_DynamicMaterialParameters::GetParameterVariable

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_DynamicMaterialParameters.h, строка 73 · prototype

```
const FNiagaraVariableBase & UNiagaraStatelessModule_DynamicMaterialParameters::GetParameterVariable(int32 ParameterIndex) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375925)

<a id="sym-367069"></a>

## UNiagaraStatelessModule_DynamicMaterialParameters::GetRendererChannelMask

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_DynamicMaterialParameters.h, строка 74 · prototype

```
int32 UNiagaraStatelessModule_DynamicMaterialParameters::GetRendererChannelMask() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375926)

<a id="sym-367070"></a>

## UNiagaraStatelessModule_DynamicMaterialParameters::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_DynamicMaterialParameters.h, строка 76 · prototype

```
void UNiagaraStatelessModule_DynamicMaterialParameters::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375927)

<a id="sym-367071"></a>

## UNiagaraStatelessModule_DynamicMaterialParameters::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_DynamicMaterialParameters.h, строка 77 · prototype

```
void UNiagaraStatelessModule_DynamicMaterialParameters::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375928)

<a id="sym-367072"></a>

## UNiagaraStatelessModule_DynamicMaterialParameters::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_DynamicMaterialParameters.h, строка 78 · prototype

```
void UNiagaraStatelessModule_DynamicMaterialParameters::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375929)

<a id="sym-367073"></a>

## UNiagaraStatelessModule_DynamicMaterialParameters::CanDisableModule

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_DynamicMaterialParameters.h, строка 81 · function

```
bool UNiagaraStatelessModule_DynamicMaterialParameters::CanDisableModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 81–81

```
81 Возвращает true
```

<a id="sym-367074"></a>

## UNiagaraStatelessModule_DynamicMaterialParameters::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_DynamicMaterialParameters.h, строка 84 · prototype

```
const TCHAR * UNiagaraStatelessModule_DynamicMaterialParameters::GetShaderTemplatePath() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375930)

<a id="sym-367075"></a>

## UNiagaraStatelessModule_DynamicMaterialParameters::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_DynamicMaterialParameters.h, строка 85 · prototype

```
void UNiagaraStatelessModule_DynamicMaterialParameters::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375931)

<a id="sym-367076"></a>

## UNiagaraStatelessModule_GravityForce::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_GravityForce.h, строка 19 · prototype

```
void UNiagaraStatelessModule_GravityForce::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375932)

<a id="sym-367077"></a>

## UNiagaraStatelessModule_GravityForce::GetDefaultValue

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_GravityForce.h, строка 21 · function

```
FVector3f UNiagaraStatelessModule_GravityForce::GetDefaultValue()
```

Возвращает результат FVector3f с аргументами 0.0f, 0.0f, -980.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает FVector3f(0.0f, 0.0f, -980.0f)
```

<a id="sym-367078"></a>

## UNiagaraStatelessModule_GravityForce::CanDisableModule

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_GravityForce.h, строка 24 · function

```
bool UNiagaraStatelessModule_GravityForce::CanDisableModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-367079"></a>

## UNiagaraStatelessModule_InitialMeshOrientation::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_InitialMeshOrientation.h, строка 48 · prototype

```
void UNiagaraStatelessModule_InitialMeshOrientation::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375935)

<a id="sym-367080"></a>

## UNiagaraStatelessModule_InitialMeshOrientation::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_InitialMeshOrientation.h, строка 49 · prototype

```
void UNiagaraStatelessModule_InitialMeshOrientation::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375936)

<a id="sym-367081"></a>

## UNiagaraStatelessModule_InitialMeshOrientation::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_InitialMeshOrientation.h, строка 50 · prototype

```
void UNiagaraStatelessModule_InitialMeshOrientation::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375937)

<a id="sym-367082"></a>

## UNiagaraStatelessModule_InitialMeshOrientation::CanDisableModule

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_InitialMeshOrientation.h, строка 53 · function

```
bool UNiagaraStatelessModule_InitialMeshOrientation::CanDisableModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-367083"></a>

## UNiagaraStatelessModule_InitialMeshOrientation::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_InitialMeshOrientation.h, строка 56 · prototype

```
const TCHAR * UNiagaraStatelessModule_InitialMeshOrientation::GetShaderTemplatePath() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375938)

<a id="sym-367084"></a>

## UNiagaraStatelessModule_InitialMeshOrientation::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_InitialMeshOrientation.h, строка 57 · prototype

```
void UNiagaraStatelessModule_InitialMeshOrientation::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375939)

<a id="sym-367085"></a>

## UNiagaraStatelessModule_InitialMeshOrientation::PostLoad

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_InitialMeshOrientation.h, строка 58 · prototype

```
void UNiagaraStatelessModule_InitialMeshOrientation::PostLoad()
```

[Разбор связанной реализации](symbols-0376.md#sym-375940)

<a id="sym-367086"></a>

## UNiagaraStatelessModule_InitializeParticle::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_InitializeParticle.h, строка 47 · prototype

```
void UNiagaraStatelessModule_InitializeParticle::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375942)

<a id="sym-367087"></a>

## UNiagaraStatelessModule_InitializeParticle::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_InitializeParticle.h, строка 48 · prototype

```
void UNiagaraStatelessModule_InitializeParticle::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375943)

<a id="sym-367088"></a>

## UNiagaraStatelessModule_InitializeParticle::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_InitializeParticle.h, строка 49 · prototype

```
void UNiagaraStatelessModule_InitializeParticle::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375944)

<a id="sym-367089"></a>

## UNiagaraStatelessModule_InitializeParticle::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_InitializeParticle.h, строка 52 · prototype

```
const TCHAR * UNiagaraStatelessModule_InitializeParticle::GetShaderTemplatePath() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375945)

<a id="sym-367090"></a>

## UNiagaraStatelessModule_InitializeParticle::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_InitializeParticle.h, строка 53 · prototype

```
void UNiagaraStatelessModule_InitializeParticle::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375946)

<a id="sym-367091"></a>

## UNiagaraStatelessModule_LightAttributes::GetFeatureMask

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_LightAttributes.h, строка 46 · prototype

```
ENiagaraStatelessFeatureMask UNiagaraStatelessModule_LightAttributes::GetFeatureMask() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375951)

<a id="sym-367092"></a>

## UNiagaraStatelessModule_LightAttributes::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_LightAttributes.h, строка 47 · prototype

```
void UNiagaraStatelessModule_LightAttributes::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375952)

<a id="sym-367093"></a>

## UNiagaraStatelessModule_LightAttributes::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_LightAttributes.h, строка 48 · prototype

```
void UNiagaraStatelessModule_LightAttributes::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375953)

<a id="sym-367094"></a>

## UNiagaraStatelessModule_LightAttributes::CanDisableModule

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_LightAttributes.h, строка 51 · function

```
bool UNiagaraStatelessModule_LightAttributes::CanDisableModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-367095"></a>

## UNiagaraStatelessModule_LightAttributes::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_LightAttributes.h, строка 54 · prototype

```
void UNiagaraStatelessModule_LightAttributes::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375954)

<a id="sym-367096"></a>

## UNiagaraStatelessModule_MeshIndex::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_MeshIndex.h, строка 27 · prototype

```
void UNiagaraStatelessModule_MeshIndex::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375958)

<a id="sym-367097"></a>

## UNiagaraStatelessModule_MeshIndex::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_MeshIndex.h, строка 28 · prototype

```
void UNiagaraStatelessModule_MeshIndex::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375959)

<a id="sym-367098"></a>

## UNiagaraStatelessModule_MeshIndex::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_MeshIndex.h, строка 29 · prototype

```
void UNiagaraStatelessModule_MeshIndex::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375960)

<a id="sym-367099"></a>

## UNiagaraStatelessModule_MeshIndex::NeedsMeshIndexWeights

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_MeshIndex.h, строка 32 · function

```
bool UNiagaraStatelessModule_MeshIndex::NeedsMeshIndexWeights() const
```

Возвращает результат MeshIndex.IsRange без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает MeshIndex.IsRange()
```

<a id="sym-367100"></a>

## UNiagaraStatelessModule_MeshIndex::CanDisableModule

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_MeshIndex.h, строка 35 · function

```
bool UNiagaraStatelessModule_MeshIndex::CanDisableModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-367101"></a>

## UNiagaraStatelessModule_MeshIndex::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_MeshIndex.h, строка 38 · prototype

```
const TCHAR * UNiagaraStatelessModule_MeshIndex::GetShaderTemplatePath() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375961)

<a id="sym-367102"></a>

## UNiagaraStatelessModule_MeshIndex::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_MeshIndex.h, строка 39 · prototype

```
void UNiagaraStatelessModule_MeshIndex::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375962)

<a id="sym-367103"></a>

## UNiagaraStatelessModule_MeshRotationRate::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_MeshRotationRate.h, строка 25 · prototype

```
void UNiagaraStatelessModule_MeshRotationRate::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375964)

<a id="sym-367104"></a>

## UNiagaraStatelessModule_MeshRotationRate::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_MeshRotationRate.h, строка 26 · prototype

```
void UNiagaraStatelessModule_MeshRotationRate::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375965)

<a id="sym-367105"></a>

## UNiagaraStatelessModule_MeshRotationRate::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_MeshRotationRate.h, строка 27 · prototype

```
void UNiagaraStatelessModule_MeshRotationRate::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375966)

<a id="sym-367106"></a>

## UNiagaraStatelessModule_MeshRotationRate::CanDisableModule

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_MeshRotationRate.h, строка 30 · function

```
bool UNiagaraStatelessModule_MeshRotationRate::CanDisableModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-367107"></a>

## UNiagaraStatelessModule_MeshRotationRate::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_MeshRotationRate.h, строка 33 · prototype

```
const TCHAR * UNiagaraStatelessModule_MeshRotationRate::GetShaderTemplatePath() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375967)

<a id="sym-367108"></a>

## UNiagaraStatelessModule_MeshRotationRate::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_MeshRotationRate.h, строка 34 · prototype

```
void UNiagaraStatelessModule_MeshRotationRate::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375968)

<a id="sym-367109"></a>

## UNiagaraStatelessModule_RotateAroundPoint::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_RotateAroundPoint.h, строка 36 · prototype

```
void UNiagaraStatelessModule_RotateAroundPoint::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375971)

<a id="sym-367110"></a>

## UNiagaraStatelessModule_RotateAroundPoint::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_RotateAroundPoint.h, строка 37 · prototype

```
void UNiagaraStatelessModule_RotateAroundPoint::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375972)

<a id="sym-367111"></a>

## UNiagaraStatelessModule_RotateAroundPoint::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_RotateAroundPoint.h, строка 38 · prototype

```
void UNiagaraStatelessModule_RotateAroundPoint::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375973)

<a id="sym-367112"></a>

## UNiagaraStatelessModule_RotateAroundPoint::CanDisableModule

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_RotateAroundPoint.h, строка 40 · function

```
bool UNiagaraStatelessModule_RotateAroundPoint::CanDisableModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-367113"></a>

## UNiagaraStatelessModule_RotateAroundPoint::CanDebugDraw

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_RotateAroundPoint.h, строка 42 · function

```
bool UNiagaraStatelessModule_RotateAroundPoint::CanDebugDraw() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-367114"></a>

## UNiagaraStatelessModule_RotateAroundPoint::DrawDebug

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_RotateAroundPoint.h, строка 43 · prototype

```
void UNiagaraStatelessModule_RotateAroundPoint::DrawDebug(const FNiagaraStatelessDrawDebugContext & DrawDebugContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375974)

<a id="sym-367115"></a>

## UNiagaraStatelessModule_RotateAroundPoint::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_RotateAroundPoint.h, строка 46 · prototype

```
const TCHAR * UNiagaraStatelessModule_RotateAroundPoint::GetShaderTemplatePath() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375975)

<a id="sym-367116"></a>

## UNiagaraStatelessModule_RotateAroundPoint::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_RotateAroundPoint.h, строка 47 · prototype

```
void UNiagaraStatelessModule_RotateAroundPoint::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375976)

<a id="sym-367117"></a>

## UNiagaraStatelessModule_ScaleColor::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleColor.h, строка 19 · prototype

```
void UNiagaraStatelessModule_ScaleColor::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375978)

<a id="sym-367118"></a>

## UNiagaraStatelessModule_ScaleColor::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleColor.h, строка 20 · prototype

```
void UNiagaraStatelessModule_ScaleColor::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375979)

<a id="sym-367119"></a>

## UNiagaraStatelessModule_ScaleColor::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleColor.h, строка 21 · prototype

```
void UNiagaraStatelessModule_ScaleColor::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375980)

<a id="sym-367120"></a>

## UNiagaraStatelessModule_ScaleColor::CanDisableModule

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleColor.h, строка 24 · function

```
bool UNiagaraStatelessModule_ScaleColor::CanDisableModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-367121"></a>

## UNiagaraStatelessModule_ScaleColor::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleColor.h, строка 27 · prototype

```
const TCHAR * UNiagaraStatelessModule_ScaleColor::GetShaderTemplatePath() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375981)

<a id="sym-367122"></a>

## UNiagaraStatelessModule_ScaleColor::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleColor.h, строка 28 · prototype

```
void UNiagaraStatelessModule_ScaleColor::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375982)

<a id="sym-367123"></a>

## UNiagaraStatelessModule_ScaleMeshSize::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleMeshSize.h, строка 25 · prototype

```
void UNiagaraStatelessModule_ScaleMeshSize::PostInitProperties()
```

[Разбор связанной реализации](symbols-0376.md#sym-375984)

<a id="sym-367124"></a>

## UNiagaraStatelessModule_ScaleMeshSize::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleMeshSize.h, строка 26 · prototype

```
void UNiagaraStatelessModule_ScaleMeshSize::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375985)

<a id="sym-367125"></a>

## UNiagaraStatelessModule_ScaleMeshSize::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleMeshSize.h, строка 27 · prototype

```
void UNiagaraStatelessModule_ScaleMeshSize::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375986)

<a id="sym-367126"></a>

## UNiagaraStatelessModule_ScaleMeshSize::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleMeshSize.h, строка 28 · prototype

```
void UNiagaraStatelessModule_ScaleMeshSize::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375987)

<a id="sym-367127"></a>

## UNiagaraStatelessModule_ScaleMeshSize::UseScaleCurveRange

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleMeshSize.h, строка 31 · function

```
bool UNiagaraStatelessModule_ScaleMeshSize::UseScaleCurveRange() const
```

Возвращает результат ScaleDistribution.IsCurve без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает ScaleDistribution.IsCurve()
```

<a id="sym-367128"></a>

## UNiagaraStatelessModule_ScaleMeshSize::CanDisableModule

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleMeshSize.h, строка 34 · function

```
bool UNiagaraStatelessModule_ScaleMeshSize::CanDisableModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-367129"></a>

## UNiagaraStatelessModule_ScaleMeshSize::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleMeshSize.h, строка 37 · prototype

```
const TCHAR * UNiagaraStatelessModule_ScaleMeshSize::GetShaderTemplatePath() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375988)

<a id="sym-367130"></a>

## UNiagaraStatelessModule_ScaleMeshSize::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleMeshSize.h, строка 38 · prototype

```
void UNiagaraStatelessModule_ScaleMeshSize::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375989)

<a id="sym-367131"></a>

## UNiagaraStatelessModule_ScaleMeshSizeBySpeed::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleMeshSizeBySpeed.h, строка 37 · prototype

```
void UNiagaraStatelessModule_ScaleMeshSizeBySpeed::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375991)

<a id="sym-367132"></a>

## UNiagaraStatelessModule_ScaleMeshSizeBySpeed::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleMeshSizeBySpeed.h, строка 38 · prototype

```
void UNiagaraStatelessModule_ScaleMeshSizeBySpeed::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375992)

<a id="sym-367133"></a>

## UNiagaraStatelessModule_ScaleMeshSizeBySpeed::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleMeshSizeBySpeed.h, строка 39 · prototype

```
void UNiagaraStatelessModule_ScaleMeshSizeBySpeed::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375993)

<a id="sym-367134"></a>

## UNiagaraStatelessModule_ScaleMeshSizeBySpeed::CanDisableModule

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleMeshSizeBySpeed.h, строка 42 · function

```
bool UNiagaraStatelessModule_ScaleMeshSizeBySpeed::CanDisableModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-367135"></a>

## UNiagaraStatelessModule_ScaleMeshSizeBySpeed::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleMeshSizeBySpeed.h, строка 45 · prototype

```
const TCHAR * UNiagaraStatelessModule_ScaleMeshSizeBySpeed::GetShaderTemplatePath() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375994)

<a id="sym-367136"></a>

## UNiagaraStatelessModule_ScaleMeshSizeBySpeed::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleMeshSizeBySpeed.h, строка 46 · prototype

```
void UNiagaraStatelessModule_ScaleMeshSizeBySpeed::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375995)

<a id="sym-367137"></a>

## UNiagaraStatelessModule_ScaleRibbonWidth::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleRibbonWidth.h, строка 25 · prototype

```
void UNiagaraStatelessModule_ScaleRibbonWidth::PostInitProperties()
```

[Разбор связанной реализации](symbols-0376.md#sym-375997)

<a id="sym-367138"></a>

## UNiagaraStatelessModule_ScaleRibbonWidth::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleRibbonWidth.h, строка 27 · prototype

```
void UNiagaraStatelessModule_ScaleRibbonWidth::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375998)

<a id="sym-367139"></a>

## UNiagaraStatelessModule_ScaleRibbonWidth::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleRibbonWidth.h, строка 28 · prototype

```
void UNiagaraStatelessModule_ScaleRibbonWidth::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375999)

<a id="sym-367140"></a>

## UNiagaraStatelessModule_ScaleRibbonWidth::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleRibbonWidth.h, строка 29 · prototype

```
void UNiagaraStatelessModule_ScaleRibbonWidth::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-376000)

<a id="sym-367141"></a>

## UNiagaraStatelessModule_ScaleRibbonWidth::UseScaleCurveRange

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleRibbonWidth.h, строка 32 · function

```
bool UNiagaraStatelessModule_ScaleRibbonWidth::UseScaleCurveRange() const
```

Возвращает результат ScaleDistribution.IsCurve без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает ScaleDistribution.IsCurve()
```

<a id="sym-367142"></a>

## UNiagaraStatelessModule_ScaleRibbonWidth::CanDisableModule

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleRibbonWidth.h, строка 35 · function

```
bool UNiagaraStatelessModule_ScaleRibbonWidth::CanDisableModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-367143"></a>

## UNiagaraStatelessModule_ScaleRibbonWidth::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleRibbonWidth.h, строка 38 · prototype

```
const TCHAR * UNiagaraStatelessModule_ScaleRibbonWidth::GetShaderTemplatePath() const
```

[Разбор связанной реализации](symbols-0377.md#sym-376001)

<a id="sym-367144"></a>

## UNiagaraStatelessModule_ScaleRibbonWidth::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleRibbonWidth.h, строка 39 · prototype

```
void UNiagaraStatelessModule_ScaleRibbonWidth::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376002)

<a id="sym-367145"></a>

## UNiagaraStatelessModule_ScaleSpriteSize::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleSpriteSize.h, строка 25 · prototype

```
void UNiagaraStatelessModule_ScaleSpriteSize::PostInitProperties()
```

[Разбор связанной реализации](symbols-0377.md#sym-376004)

<a id="sym-367146"></a>

## UNiagaraStatelessModule_ScaleSpriteSize::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleSpriteSize.h, строка 27 · prototype

```
void UNiagaraStatelessModule_ScaleSpriteSize::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376005)

<a id="sym-367147"></a>

## UNiagaraStatelessModule_ScaleSpriteSize::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleSpriteSize.h, строка 28 · prototype

```
void UNiagaraStatelessModule_ScaleSpriteSize::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376006)

<a id="sym-367148"></a>

## UNiagaraStatelessModule_ScaleSpriteSize::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleSpriteSize.h, строка 29 · prototype

```
void UNiagaraStatelessModule_ScaleSpriteSize::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376007)

<a id="sym-367149"></a>

## UNiagaraStatelessModule_ScaleSpriteSize::UseScaleCurveRange

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleSpriteSize.h, строка 32 · function

```
bool UNiagaraStatelessModule_ScaleSpriteSize::UseScaleCurveRange() const
```

Возвращает результат ScaleDistribution.IsCurve без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает ScaleDistribution.IsCurve()
```

<a id="sym-367150"></a>

## UNiagaraStatelessModule_ScaleSpriteSize::CanDisableModule

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleSpriteSize.h, строка 35 · function

```
bool UNiagaraStatelessModule_ScaleSpriteSize::CanDisableModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-367151"></a>

## UNiagaraStatelessModule_ScaleSpriteSize::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleSpriteSize.h, строка 38 · prototype

```
const TCHAR * UNiagaraStatelessModule_ScaleSpriteSize::GetShaderTemplatePath() const
```

[Разбор связанной реализации](symbols-0377.md#sym-376008)

<a id="sym-367152"></a>

## UNiagaraStatelessModule_ScaleSpriteSize::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleSpriteSize.h, строка 39 · prototype

```
void UNiagaraStatelessModule_ScaleSpriteSize::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376009)

<a id="sym-367153"></a>

## UNiagaraStatelessModule_ScaleSpriteSizeBySpeed::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleSpriteSizeBySpeed.h, строка 37 · prototype

```
void UNiagaraStatelessModule_ScaleSpriteSizeBySpeed::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376011)

<a id="sym-367154"></a>

## UNiagaraStatelessModule_ScaleSpriteSizeBySpeed::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleSpriteSizeBySpeed.h, строка 38 · prototype

```
void UNiagaraStatelessModule_ScaleSpriteSizeBySpeed::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376012)

<a id="sym-367155"></a>

## UNiagaraStatelessModule_ScaleSpriteSizeBySpeed::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleSpriteSizeBySpeed.h, строка 39 · prototype

```
void UNiagaraStatelessModule_ScaleSpriteSizeBySpeed::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376013)

<a id="sym-367156"></a>

## UNiagaraStatelessModule_ScaleSpriteSizeBySpeed::CanDisableModule

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleSpriteSizeBySpeed.h, строка 42 · function

```
bool UNiagaraStatelessModule_ScaleSpriteSizeBySpeed::CanDisableModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-367157"></a>

## UNiagaraStatelessModule_ScaleSpriteSizeBySpeed::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleSpriteSizeBySpeed.h, строка 45 · prototype

```
const TCHAR * UNiagaraStatelessModule_ScaleSpriteSizeBySpeed::GetShaderTemplatePath() const
```

[Разбор связанной реализации](symbols-0377.md#sym-376014)

<a id="sym-367158"></a>

## UNiagaraStatelessModule_ScaleSpriteSizeBySpeed::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ScaleSpriteSizeBySpeed.h, строка 46 · prototype

```
void UNiagaraStatelessModule_ScaleSpriteSizeBySpeed::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376015)

<a id="sym-367159"></a>

## UNiagaraStatelessModule_ShapeLocation::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ShapeLocation.h, строка 108 · prototype

```
void UNiagaraStatelessModule_ShapeLocation::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376020)

<a id="sym-367160"></a>

## UNiagaraStatelessModule_ShapeLocation::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ShapeLocation.h, строка 109 · prototype

```
void UNiagaraStatelessModule_ShapeLocation::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376021)

<a id="sym-367161"></a>

## UNiagaraStatelessModule_ShapeLocation::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ShapeLocation.h, строка 110 · prototype

```
void UNiagaraStatelessModule_ShapeLocation::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376022)

<a id="sym-367162"></a>

## UNiagaraStatelessModule_ShapeLocation::CanDisableModule

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ShapeLocation.h, строка 113 · function

```
bool UNiagaraStatelessModule_ShapeLocation::CanDisableModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 113–113

```
113 Возвращает true
```

<a id="sym-367163"></a>

## UNiagaraStatelessModule_ShapeLocation::CanDebugDraw

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ShapeLocation.h, строка 115 · function

```
bool UNiagaraStatelessModule_ShapeLocation::CanDebugDraw() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 115–115

```
115 Возвращает true
```

<a id="sym-367164"></a>

## UNiagaraStatelessModule_ShapeLocation::DrawDebug

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ShapeLocation.h, строка 116 · prototype

```
void UNiagaraStatelessModule_ShapeLocation::DrawDebug(const FNiagaraStatelessDrawDebugContext & DrawDebugContext) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376023)

<a id="sym-367165"></a>

## UNiagaraStatelessModule_ShapeLocation::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ShapeLocation.h, строка 119 · prototype

```
const TCHAR * UNiagaraStatelessModule_ShapeLocation::GetShaderTemplatePath() const
```

[Разбор связанной реализации](symbols-0377.md#sym-376024)

<a id="sym-367166"></a>

## UNiagaraStatelessModule_ShapeLocation::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ShapeLocation.h, строка 120 · prototype

```
void UNiagaraStatelessModule_ShapeLocation::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376025)

<a id="sym-367167"></a>

## UNiagaraStatelessModule_ShapeLocation::PostLoad

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_ShapeLocation.h, строка 122 · prototype

```
void UNiagaraStatelessModule_ShapeLocation::PostLoad()
```

[Разбор связанной реализации](symbols-0377.md#sym-376026)

<a id="sym-367168"></a>

## UNiagaraStatelessModule_SolveVelocitiesAndForces::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_SolveVelocitiesAndForces.h, строка 31 · prototype

```
void UNiagaraStatelessModule_SolveVelocitiesAndForces::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376030)

<a id="sym-367169"></a>

## UNiagaraStatelessModule_SolveVelocitiesAndForces::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_SolveVelocitiesAndForces.h, строка 32 · prototype

```
void UNiagaraStatelessModule_SolveVelocitiesAndForces::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376031)

<a id="sym-367170"></a>

## UNiagaraStatelessModule_SolveVelocitiesAndForces::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_SolveVelocitiesAndForces.h, строка 33 · prototype

```
void UNiagaraStatelessModule_SolveVelocitiesAndForces::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376032)

<a id="sym-367171"></a>

## UNiagaraStatelessModule_SolveVelocitiesAndForces::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_SolveVelocitiesAndForces.h, строка 36 · prototype

```
const TCHAR * UNiagaraStatelessModule_SolveVelocitiesAndForces::GetShaderTemplatePath() const
```

[Разбор связанной реализации](symbols-0377.md#sym-376033)

<a id="sym-367172"></a>

## UNiagaraStatelessModule_SolveVelocitiesAndForces::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_SolveVelocitiesAndForces.h, строка 37 · prototype

```
void UNiagaraStatelessModule_SolveVelocitiesAndForces::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376034)

<a id="sym-367173"></a>

## UNiagaraStatelessModule_SpriteFacingAndAlignment::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_SpriteFacingAndAlignment.h, строка 28 · prototype

```
void UNiagaraStatelessModule_SpriteFacingAndAlignment::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376036)

<a id="sym-367174"></a>

## UNiagaraStatelessModule_SpriteFacingAndAlignment::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_SpriteFacingAndAlignment.h, строка 29 · prototype

```
void UNiagaraStatelessModule_SpriteFacingAndAlignment::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376037)

<a id="sym-367175"></a>

## UNiagaraStatelessModule_SpriteFacingAndAlignment::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_SpriteFacingAndAlignment.h, строка 30 · prototype

```
void UNiagaraStatelessModule_SpriteFacingAndAlignment::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376038)

<a id="sym-367176"></a>

## UNiagaraStatelessModule_SpriteFacingAndAlignment::CanDisableModule

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_SpriteFacingAndAlignment.h, строка 33 · function

```
bool UNiagaraStatelessModule_SpriteFacingAndAlignment::CanDisableModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-367177"></a>

## UNiagaraStatelessModule_SpriteFacingAndAlignment::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_SpriteFacingAndAlignment.h, строка 36 · prototype

```
const TCHAR * UNiagaraStatelessModule_SpriteFacingAndAlignment::GetShaderTemplatePath() const
```

[Разбор связанной реализации](symbols-0377.md#sym-376039)

<a id="sym-367178"></a>

## UNiagaraStatelessModule_SpriteFacingAndAlignment::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_SpriteFacingAndAlignment.h, строка 37 · prototype

```
void UNiagaraStatelessModule_SpriteFacingAndAlignment::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376040)

<a id="sym-367179"></a>

## UNiagaraStatelessModule_SpriteRotationRate::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_SpriteRotationRate.h, строка 25 · prototype

```
void UNiagaraStatelessModule_SpriteRotationRate::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376042)

<a id="sym-367180"></a>

## UNiagaraStatelessModule_SpriteRotationRate::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_SpriteRotationRate.h, строка 26 · prototype

```
void UNiagaraStatelessModule_SpriteRotationRate::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376043)

<a id="sym-367181"></a>

## UNiagaraStatelessModule_SpriteRotationRate::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_SpriteRotationRate.h, строка 27 · prototype

```
void UNiagaraStatelessModule_SpriteRotationRate::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376044)

<a id="sym-367182"></a>

## UNiagaraStatelessModule_SpriteRotationRate::CanDisableModule

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_SpriteRotationRate.h, строка 30 · function

```
bool UNiagaraStatelessModule_SpriteRotationRate::CanDisableModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-367183"></a>

## UNiagaraStatelessModule_SpriteRotationRate::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_SpriteRotationRate.h, строка 33 · prototype

```
const TCHAR * UNiagaraStatelessModule_SpriteRotationRate::GetShaderTemplatePath() const
```

[Разбор связанной реализации](symbols-0377.md#sym-376045)

<a id="sym-367184"></a>

## UNiagaraStatelessModule_SpriteRotationRate::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_SpriteRotationRate.h, строка 34 · prototype

```
void UNiagaraStatelessModule_SpriteRotationRate::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376046)

<a id="sym-367185"></a>

## UNiagaraStatelessModule_SubUVAnimation::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_SubUVAnimation.h, строка 60 · prototype

```
void UNiagaraStatelessModule_SubUVAnimation::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376048)

<a id="sym-367186"></a>

## UNiagaraStatelessModule_SubUVAnimation::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_SubUVAnimation.h, строка 61 · prototype

```
void UNiagaraStatelessModule_SubUVAnimation::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376049)

<a id="sym-367187"></a>

## UNiagaraStatelessModule_SubUVAnimation::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_SubUVAnimation.h, строка 62 · prototype

```
void UNiagaraStatelessModule_SubUVAnimation::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376050)

<a id="sym-367188"></a>

## UNiagaraStatelessModule_SubUVAnimation::CanDisableModule

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_SubUVAnimation.h, строка 65 · function

```
bool UNiagaraStatelessModule_SubUVAnimation::CanDisableModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 65–65

```
65 Возвращает true
```

<a id="sym-367189"></a>

## UNiagaraStatelessModule_SubUVAnimation::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_SubUVAnimation.h, строка 69 · prototype

```
const TCHAR * UNiagaraStatelessModule_SubUVAnimation::GetShaderTemplatePath() const
```

[Разбор связанной реализации](symbols-0377.md#sym-376051)

<a id="sym-367190"></a>

## UNiagaraStatelessModule_SubUVAnimation::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Modules/NiagaraStatelessModule_SubUVAnimation.h, строка 70 · prototype

```
void UNiagaraStatelessModule_SubUVAnimation::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376052)

<a id="sym-367191"></a>

## ENUM_CLASS_FLAGS

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessCommon.h, строка 21 · prototype

```
ENUM_CLASS_FLAGS(ENiagaraStatelessFeatureMask)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-367192"></a>

## FNiagaraStatelessSpaceTransforms::FNiagaraStatelessSpaceTransforms

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessCommon.h, строка 27 · function

```
FNiagaraStatelessSpaceTransforms::FNiagaraStatelessSpaceTransforms()
```

Передаёт управление InitializeTransforms с аргументами true, FTransform3f::Identity. Сам вызов записан как отдельная инструкция.

AST · строки 27–27

```
27 Вызывает InitializeTransforms(true, FTransform3f::Identity)
```

<a id="sym-367193"></a>

## FNiagaraStatelessSpaceTransforms::InitializeTransforms

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessCommon.h, строка 29 · prototype

```
void FNiagaraStatelessSpaceTransforms::InitializeTransforms(bool bIsLocalSpace,const FTransform3f & LocalToWorld)
```

[Разбор связанной реализации](symbols-0377.md#sym-376053)

<a id="sym-367194"></a>

## FNiagaraStatelessSpaceTransforms::UpdateTransforms

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessCommon.h, строка 30 · prototype

```
bool FNiagaraStatelessSpaceTransforms::UpdateTransforms(const FTransform3f & LocalToWorld)
```

[Разбор связанной реализации](symbols-0377.md#sym-376054)

<a id="sym-367195"></a>

## FNiagaraStatelessSpaceTransforms::GetLocalToWorld

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessCommon.h, строка 32 · function

```
const FTransform3f & FNiagaraStatelessSpaceTransforms::GetLocalToWorld() const
```

Возвращает результат индексирования Transforms значением LocalToWorldIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Transforms.

Границы Ctags · строки 32–32

```
32 Возвращает Transforms[LocalToWorldIndex]
```

<a id="sym-367196"></a>

## FNiagaraStatelessSpaceTransforms::GetWorldToLocal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessCommon.h, строка 33 · function

```
const FTransform3f & FNiagaraStatelessSpaceTransforms::GetWorldToLocal() const
```

Возвращает результат индексирования Transforms значением WorldToLocalIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Transforms.

Границы Ctags · строки 33–33

```
33 Возвращает Transforms[WorldToLocalIndex]
```

<a id="sym-367197"></a>

## FNiagaraStatelessSpaceTransforms::GetTransform

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessCommon.h, строка 34 · prototype

```
const FTransform3f & FNiagaraStatelessSpaceTransforms::GetTransform(ENiagaraCoordinateSpace SourceSpace,ENiagaraCoordinateSpace DestinationSpace) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376055)

<a id="sym-367198"></a>

## FNiagaraStatelessSpaceTransforms::TransformRotation

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessCommon.h, строка 36 · prototype

```
FQuat4f FNiagaraStatelessSpaceTransforms::TransformRotation(ENiagaraCoordinateSpace SourceSpace,ENiagaraCoordinateSpace DestinationSpace,FQuat4f Rotation) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376056)

<a id="sym-367199"></a>

## FNiagaraStatelessSpaceTransforms::TransformPosition

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessCommon.h, строка 37 · prototype

```
FVector3f FNiagaraStatelessSpaceTransforms::TransformPosition(ENiagaraCoordinateSpace SourceSpace,ENiagaraCoordinateSpace DestinationSpace,FVector3f Position) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376057)

<a id="sym-367200"></a>

## FNiagaraStatelessSpaceTransforms::TransformVector

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessCommon.h, строка 38 · prototype

```
FVector3f FNiagaraStatelessSpaceTransforms::TransformVector(ENiagaraCoordinateSpace SourceSpace,ENiagaraCoordinateSpace DestinationSpace,FVector3f Vector) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376058)

<a id="sym-367201"></a>

## FNiagaraStatelessSpaceTransforms::TransformVectorNoScale

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessCommon.h, строка 39 · prototype

```
FVector3f FNiagaraStatelessSpaceTransforms::TransformVectorNoScale(ENiagaraCoordinateSpace SourceSpace,ENiagaraCoordinateSpace DestinationSpace,FVector3f Vector) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376059)

<a id="sym-367202"></a>

## FNiagaraStatelessSpaceTransforms::TransformRotation

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessCommon.h, строка 41 · function

```
FQuat4f FNiagaraStatelessSpaceTransforms::TransformRotation(ENiagaraCoordinateSpace SourceSpace,FQuat4f Rotation) const
```

Возвращает результат TransformRotation с аргументами SourceSpace, ENiagaraCoordinateSpace::Simulation, Rotation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает TransformRotation(SourceSpace, ENiagaraCoordinateSpace::Simulation, Rotation)
```

<a id="sym-367203"></a>

## FNiagaraStatelessSpaceTransforms::TransformPosition

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessCommon.h, строка 42 · function

```
FVector3f FNiagaraStatelessSpaceTransforms::TransformPosition(ENiagaraCoordinateSpace SourceSpace,FVector3f Position) const
```

Возвращает результат TransformPosition с аргументами SourceSpace, ENiagaraCoordinateSpace::Simulation, Position. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает TransformPosition(SourceSpace, ENiagaraCoordinateSpace::Simulation, Position)
```

<a id="sym-367204"></a>

## FNiagaraStatelessSpaceTransforms::TransformVector

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessCommon.h, строка 43 · function

```
FVector3f FNiagaraStatelessSpaceTransforms::TransformVector(ENiagaraCoordinateSpace SourceSpace,FVector3f Vector) const
```

Возвращает результат TransformVector с аргументами SourceSpace, ENiagaraCoordinateSpace::Simulation, Vector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает TransformVector(SourceSpace, ENiagaraCoordinateSpace::Simulation, Vector)
```

<a id="sym-367205"></a>

## FNiagaraStatelessSpaceTransforms::TransformVectorNoScale

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessCommon.h, строка 44 · function

```
FVector3f FNiagaraStatelessSpaceTransforms::TransformVectorNoScale(ENiagaraCoordinateSpace SourceSpace,FVector3f Vector) const
```

Возвращает результат TransformVectorNoScale с аргументами SourceSpace, ENiagaraCoordinateSpace::Simulation, Vector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает TransformVectorNoScale(SourceSpace, ENiagaraCoordinateSpace::Simulation, Vector)
```

<a id="sym-367206"></a>

## FNiagaraStatelessGlobals::GetDefaultColorValue

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessCommon.h, строка 93 · function

```
FLinearColor FNiagaraStatelessGlobals::GetDefaultColorValue()
```

AST · строки 93–93

```
93 Возвращает FLinearColor::White
```

<a id="sym-367207"></a>

## FNiagaraStatelessGlobals::GetDefaultDynamicMaterialParametersValue

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessCommon.h, строка 94 · function

```
FVector4f FNiagaraStatelessGlobals::GetDefaultDynamicMaterialParametersValue()
```

Возвращает результат FVector4f::Zero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает FVector4f::Zero()
```

<a id="sym-367208"></a>

## FNiagaraStatelessGlobals::GetDefaultLifetimeValue

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessCommon.h, строка 95 · function

```
float FNiagaraStatelessGlobals::GetDefaultLifetimeValue()
```

AST · строки 95–95

```
95 Возвращает 1.0f
```

<a id="sym-367209"></a>

## FNiagaraStatelessGlobals::GetDefaultMassValue

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessCommon.h, строка 96 · function

```
float FNiagaraStatelessGlobals::GetDefaultMassValue()
```

AST · строки 96–96

```
96 Возвращает 1.0f
```

<a id="sym-367210"></a>

## FNiagaraStatelessGlobals::GetDefaultMeshOrientationValue

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessCommon.h, строка 97 · function

```
FQuat4f FNiagaraStatelessGlobals::GetDefaultMeshOrientationValue()
```

AST · строки 97–97

```
97 Возвращает FQuat4f::Identity
```

<a id="sym-367211"></a>

## FNiagaraStatelessGlobals::GetDefaultRibbonWidthValue

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessCommon.h, строка 98 · function

```
float FNiagaraStatelessGlobals::GetDefaultRibbonWidthValue()
```

AST · строки 98–98

```
98 Возвращает 10.0f
```

<a id="sym-367212"></a>

## FNiagaraStatelessGlobals::GetDefaultScaleValue

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessCommon.h, строка 99 · function

```
FVector3f FNiagaraStatelessGlobals::GetDefaultScaleValue()
```

AST · строки 99–99

```
99 Возвращает FVector3f::OneVector
```

<a id="sym-367213"></a>

## FNiagaraStatelessGlobals::GetDefaultSpriteSizeValue

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessCommon.h, строка 100 · function

```
FVector2f FNiagaraStatelessGlobals::GetDefaultSpriteSizeValue()
```

Возвращает результат FVector2f с аргументами 10.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает FVector2f(10.0f)
```

<a id="sym-367214"></a>

## FNiagaraStatelessGlobals::GetDefaultSpriteRotationValue

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessCommon.h, строка 101 · function

```
float FNiagaraStatelessGlobals::GetDefaultSpriteRotationValue()
```

AST · строки 101–101

```
101 Возвращает 0.0f
```

<a id="sym-367215"></a>

## FNiagaraStatelessGlobals::Get

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessCommon.h, строка 103 · prototype

```
const FNiagaraStatelessGlobals & FNiagaraStatelessGlobals::Get()
```

[Разбор связанной реализации](symbols-0377.md#sym-376064)

<a id="sym-367216"></a>

## NiagaraStatelessCommon::Initialize

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessCommon.h, строка 108 · prototype

```
void NiagaraStatelessCommon::Initialize()
```

[Разбор связанной реализации](symbols-0377.md#sym-376061)

<a id="sym-367217"></a>

## NiagaraStatelessCommon::UpdateSettings

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessCommon.h, строка 109 · prototype

```
void NiagaraStatelessCommon::UpdateSettings()
```

[Разбор связанной реализации](symbols-0377.md#sym-376062)

<a id="sym-367218"></a>

## NiagaraStatelessCommon::ConvertParticleVariableToStateless

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessCommon.h, строка 111 · prototype

```
FNiagaraVariableBase NiagaraStatelessCommon::ConvertParticleVariableToStateless(const FNiagaraVariableBase & InVariable)
```

[Разбор связанной реализации](symbols-0377.md#sym-376063)

<a id="sym-367219"></a>

## FNiagaraStatelessDrawDebugContext::FNiagaraStatelessDrawDebugContext

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessDrawDebugContext.h, строка 11 · prototype

```
FNiagaraStatelessDrawDebugContext::FNiagaraStatelessDrawDebugContext(UWorld * InWorld,const FTransform & LocalToWorldIn,bool bIsLocalSpace)
```

[Разбор связанной реализации](symbols-0377.md#sym-376191)

<a id="sym-367220"></a>

## FNiagaraStatelessDrawDebugContext::DrawAxis

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessDrawDebugContext.h, строка 14 · prototype

```
void FNiagaraStatelessDrawDebugContext::DrawAxis(const FVector & Origin,const FQuat & Rotation,float Scale) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376192)

Комментарий исходника

```
Debug draw functions that all operate in world space
```

<a id="sym-367221"></a>

## FNiagaraStatelessDrawDebugContext::DrawArrow

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessDrawDebugContext.h, строка 15 · prototype

```
void FNiagaraStatelessDrawDebugContext::DrawArrow(const FVector & Origin,const FVector & DirectionWithLength,const FColor & Color=FColor::White) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376193)

<a id="sym-367222"></a>

## FNiagaraStatelessDrawDebugContext::DrawBox

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessDrawDebugContext.h, строка 16 · prototype

```
void FNiagaraStatelessDrawDebugContext::DrawBox(const FVector & Center,const FQuat & Rotation,const FVector & Extent,const FColor & Color=FColor::White) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376194)

<a id="sym-367223"></a>

## FNiagaraStatelessDrawDebugContext::DrawCone

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessDrawDebugContext.h, строка 17 · prototype

```
void FNiagaraStatelessDrawDebugContext::DrawCone(const FVector & Origin,const FQuat & Rotation,float Angle,float Length,const FColor & Color=FColor::White) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376195)

<a id="sym-367224"></a>

## FNiagaraStatelessDrawDebugContext::DrawCylinder

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessDrawDebugContext.h, строка 18 · prototype

```
void FNiagaraStatelessDrawDebugContext::DrawCylinder(const FVector & Center,const FQuat & Rotation,const FVector & Scale,float CylinderHeight,float CylinderRadius,float CylinderHeightMidpoint,const FColor & Color=FColor::White) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376196)

<a id="sym-367225"></a>

## FNiagaraStatelessDrawDebugContext::DrawCircle

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessDrawDebugContext.h, строка 19 · prototype

```
void FNiagaraStatelessDrawDebugContext::DrawCircle(const FVector & Center,const FQuat & Rotation,const FVector & Scale,const float Radius,const FColor & Color=FColor::White) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376197)

<a id="sym-367226"></a>

## FNiagaraStatelessDrawDebugContext::DrawRing

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessDrawDebugContext.h, строка 20 · prototype

```
void FNiagaraStatelessDrawDebugContext::DrawRing(const FVector & Center,const FQuat & Rotation,const FVector & Scale,const float InnerRadius,const float OuterRadius,float Distribution,const FColor & Color=FColor::White) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376198)

<a id="sym-367227"></a>

## FNiagaraStatelessDrawDebugContext::DrawSphere

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessDrawDebugContext.h, строка 21 · prototype

```
void FNiagaraStatelessDrawDebugContext::DrawSphere(const FVector & Center,const FQuat & Rotation,const FVector & Scale,const float Radius,const FColor & Color=FColor::White) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376199)

<a id="sym-367228"></a>

## FNiagaraStatelessDrawDebugContext::DrawCylinder

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessDrawDebugContext.h, строка 23 · function

```
void FNiagaraStatelessDrawDebugContext::DrawCylinder(const FVector & Center,const FQuat & Rotation,float CylinderHeight,float CylinderRadius,float CylinderHeightMidpoint,const FColor & Color=FColor::White) const
```

Передаёт управление DrawCylinder с аргументами Center, Rotation, FVector::OneVector, CylinderHeight, CylinderRadius, CylinderHeightMidpoint, Color. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает DrawCylinder(Center, Rotation, FVector::OneVector, CylinderHeight, CylinderRadius, CylinderHeightMidpoint, Color)
```

<a id="sym-367229"></a>

## FNiagaraStatelessDrawDebugContext::DrawCircle

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessDrawDebugContext.h, строка 28 · function

```
void FNiagaraStatelessDrawDebugContext::DrawCircle(const FVector & Center,const FQuat & Rotation,const float Radius,const FColor & Color=FColor::White) const
```

Передаёт управление DrawCircle с аргументами Center, Rotation, FVector::OneVector, Radius, Color. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает DrawCircle(Center, Rotation, FVector::OneVector, Radius, Color)
```

<a id="sym-367230"></a>

## FNiagaraStatelessDrawDebugContext::DrawRing

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessDrawDebugContext.h, строка 33 · function

```
void FNiagaraStatelessDrawDebugContext::DrawRing(const FVector & Center,const FQuat & Rotation,const float InnerRadius,const float OuterRadius,float Distribution,const FColor & Color=FColor::White) const
```

Передаёт управление DrawRing с аргументами Center, Rotation, FVector::OneVector, InnerRadius, OuterRadius, Distribution, Color. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает DrawRing(Center, Rotation, FVector::OneVector, InnerRadius, OuterRadius, Distribution, Color)
```

<a id="sym-367231"></a>

## FNiagaraStatelessDrawDebugContext::DrawSphere

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessDrawDebugContext.h, строка 38 · function

```
void FNiagaraStatelessDrawDebugContext::DrawSphere(const FVector & Center,const float Radius,const FColor & Color=FColor::White) const
```

Передаёт управление DrawSphere с аргументами Center, FQuat::Identity, FVector::OneVector, Radius, Color. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает DrawSphere(Center, FQuat::Identity, FVector::OneVector, Radius, Color)
```

<a id="sym-367232"></a>

## FNiagaraStatelessDrawDebugContext::TransformRotation

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessDrawDebugContext.h, строка 44 · prototype

```
FQuat FNiagaraStatelessDrawDebugContext::TransformRotation(ENiagaraCoordinateSpace SourceSpace,const FQuat4f & Rotation) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376200)

Комментарий исходника

```
Helper functions to transform into World space for debug rendering
```

<a id="sym-367233"></a>

## FNiagaraStatelessDrawDebugContext::TransformPosition

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessDrawDebugContext.h, строка 45 · prototype

```
FVector FNiagaraStatelessDrawDebugContext::TransformPosition(ENiagaraCoordinateSpace SourceSpace,const FVector3f & Position) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376201)

<a id="sym-367234"></a>

## FNiagaraStatelessDrawDebugContext::TransformVector

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessDrawDebugContext.h, строка 46 · prototype

```
FVector FNiagaraStatelessDrawDebugContext::TransformVector(ENiagaraCoordinateSpace SourceSpace,const FVector3f & Vector) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376202)

<a id="sym-367235"></a>

## FNiagaraStatelessDrawDebugContext::TransformVectorNoScale

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessDrawDebugContext.h, строка 47 · prototype

```
FVector FNiagaraStatelessDrawDebugContext::TransformVectorNoScale(ENiagaraCoordinateSpace SourceSpace,const FVector3f & Vector) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376203)

<a id="sym-367236"></a>

## FNiagaraStatelessDrawDebugContext::TransformRotation

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessDrawDebugContext.h, строка 49 · function

```
FQuat FNiagaraStatelessDrawDebugContext::TransformRotation(const FQuat4f & Rotation) const
```

Возвращает результат TransformRotation с аргументами ENiagaraCoordinateSpace::Local, Rotation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает TransformRotation(ENiagaraCoordinateSpace::Local, Rotation)
```

<a id="sym-367237"></a>

## FNiagaraStatelessDrawDebugContext::TransformPosition

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessDrawDebugContext.h, строка 50 · function

```
FVector FNiagaraStatelessDrawDebugContext::TransformPosition(const FVector3f & Position) const
```

Возвращает результат TransformPosition с аргументами ENiagaraCoordinateSpace::Local, Position. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает TransformPosition(ENiagaraCoordinateSpace::Local, Position)
```

<a id="sym-367238"></a>

## FNiagaraStatelessDrawDebugContext::TransformVector

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessDrawDebugContext.h, строка 51 · function

```
FVector FNiagaraStatelessDrawDebugContext::TransformVector(const FVector3f & Vector) const
```

Возвращает результат TransformVector с аргументами ENiagaraCoordinateSpace::Local, Vector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает TransformVector(ENiagaraCoordinateSpace::Local, Vector)
```

<a id="sym-367239"></a>

## FNiagaraStatelessDrawDebugContext::TransformVectorNoScale

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessDrawDebugContext.h, строка 52 · function

```
FVector FNiagaraStatelessDrawDebugContext::TransformVectorNoScale(const FVector3f & Vector) const
```

Возвращает результат TransformVectorNoScale с аргументами ENiagaraCoordinateSpace::Local, Vector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает TransformVectorNoScale(ENiagaraCoordinateSpace::Local, Vector)
```

<a id="sym-367240"></a>

## UNiagaraStatelessEmitter::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 39 · prototype

```
UNiagaraStatelessEmitter::DECLARE_MULTICAST_DELEGATE(FOnTemplateChanged)
```

Явное объявление · строки 39–39

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTemplateChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-367241"></a>

## UNiagaraStatelessEmitter::Serialize

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 43 · prototype

```
void UNiagaraStatelessEmitter::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0377.md#sym-376207)

Комментарий исходника

```
~Begin UObject Interface
```

<a id="sym-367242"></a>

## UNiagaraStatelessEmitter::PostLoad

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 44 · prototype

```
void UNiagaraStatelessEmitter::PostLoad()
```

[Разбор связанной реализации](symbols-0377.md#sym-376208)

<a id="sym-367243"></a>

## UNiagaraStatelessEmitter::NeedsLoadForTargetPlatform

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 45 · prototype

```
bool UNiagaraStatelessEmitter::NeedsLoadForTargetPlatform(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376209)

<a id="sym-367244"></a>

## UNiagaraStatelessEmitter::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 47 · prototype

```
void UNiagaraStatelessEmitter::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0377.md#sym-376210)

<a id="sym-367245"></a>

## UNiagaraStatelessEmitter::CanObtainParticleAttribute

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 52 · prototype

```
bool UNiagaraStatelessEmitter::CanObtainParticleAttribute(const FNiagaraVariableBase & InVar,const FGuid & EmitterVersion,FNiagaraTypeDefinition & OutBoundType) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376211)

Комментарий исходника

```
~Begin UNiagaraEmitterBase Interface
```

<a id="sym-367246"></a>

## UNiagaraStatelessEmitter::CanObtainEmitterAttribute

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 53 · prototype

```
bool UNiagaraStatelessEmitter::CanObtainEmitterAttribute(const FNiagaraVariableBase & InVarWithUniqueNameNamespace,FNiagaraTypeDefinition & OutBoundType) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376212)

<a id="sym-367247"></a>

## UNiagaraStatelessEmitter::HandleVariableRenamed

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 55 · prototype

```
void UNiagaraStatelessEmitter::HandleVariableRenamed(const FNiagaraVariable & InOldVariable,const FNiagaraVariable & InNewVariable,bool bUpdateContexts,FGuid EmitterVersion)
```

[Разбор связанной реализации](symbols-0377.md#sym-376213)

<a id="sym-367248"></a>

## UNiagaraStatelessEmitter::HandleVariableRemoved

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 56 · prototype

```
void UNiagaraStatelessEmitter::HandleVariableRemoved(const FNiagaraVariable & InOldVariable,bool bUpdateContexts,FGuid EmitterVersion)
```

[Разбор связанной реализации](symbols-0377.md#sym-376214)

<a id="sym-367249"></a>

## UNiagaraStatelessEmitter::GatherSimulationAttributeReferences

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 62 · prototype

```
void UNiagaraStatelessEmitter::GatherSimulationAttributeReferences(const FNiagaraStatelessSpawnInfo & SpawnInfo,TFunction<void (FName,const FNiagaraVariableBase &,bool,bool)> ReferenceFound) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376215)

Комментарий исходника

```
Callback is owner name, variable, read, write
```

<a id="sym-367250"></a>

## UNiagaraStatelessEmitter::GatherSimulationAttributeReferences

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 63 · prototype

```
void UNiagaraStatelessEmitter::GatherSimulationAttributeReferences(const UNiagaraStatelessModule * Module,TFunction<void (FName,const FNiagaraVariableBase &,bool,bool)> ReferenceFound) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376217)

<a id="sym-367251"></a>

## UNiagaraStatelessEmitter::GatherSimulationAttributeReferences

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 64 · prototype

```
void UNiagaraStatelessEmitter::GatherSimulationAttributeReferences(TFunction<void (FName,const FNiagaraVariableBase &,bool,bool)> ReferenceFound) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376219)

<a id="sym-367252"></a>

## UNiagaraStatelessEmitter::GetOnTemplateChanged

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 66 · function

```
FOnTemplateChanged & UNiagaraStatelessEmitter::GetOnTemplateChanged()
```

Границы Ctags · строки 66–66

```
66 Возвращает OnTemplateChanged
```

<a id="sym-367253"></a>

## UNiagaraStatelessEmitter::PostTemplateChanged

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 69 · prototype

```
void UNiagaraStatelessEmitter::PostTemplateChanged()
```

[Разбор связанной реализации](symbols-0377.md#sym-376220)

<a id="sym-367254"></a>

## UNiagaraStatelessEmitter::CacheParameterCollectionReferences

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 70 · prototype

```
void UNiagaraStatelessEmitter::CacheParameterCollectionReferences()
```

[Разбор связанной реализации](symbols-0377.md#sym-376223)

<a id="sym-367255"></a>

## UNiagaraStatelessEmitter::GetEmitterTemplate

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 74 · prototype

```
const UNiagaraStatelessEmitterTemplate * UNiagaraStatelessEmitter::GetEmitterTemplate() const
```

[Разбор связанной реализации](symbols-0377.md#sym-376226)

<a id="sym-367256"></a>

## UNiagaraStatelessEmitter::UsesCollection

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 76 · prototype

```
bool UNiagaraStatelessEmitter::UsesCollection(const UNiagaraParameterCollection * Collection) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376225)

<a id="sym-367257"></a>

## UNiagaraStatelessEmitter::GetRenderers

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 78 · function

```
const TArray<UNiagaraRendererProperties * > & UNiagaraStatelessEmitter::GetRenderers()
```

Границы Ctags · строки 78–78

```
78 Возвращает RendererProperties
```

<a id="sym-367258"></a>

## UNiagaraStatelessEmitter::GetRenderers

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 79 · function

```
const TArray<UNiagaraRendererProperties * > & UNiagaraStatelessEmitter::GetRenderers() const
```

Границы Ctags · строки 79–79

```
79 Возвращает RendererProperties
```

<a id="sym-367259"></a>

## UNiagaraStatelessEmitter::CacheFromCompiledData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 81 · prototype

```
void UNiagaraStatelessEmitter::CacheFromCompiledData()
```

[Разбор связанной реализации](symbols-0377.md#sym-376227)

<a id="sym-367260"></a>

## UNiagaraStatelessEmitter::ComputeSimTarget

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 83 · prototype

```
ENiagaraSimTarget UNiagaraStatelessEmitter::ComputeSimTarget() const
```

[Разбор связанной реализации](symbols-0377.md#sym-376229)

<a id="sym-367261"></a>

## UNiagaraStatelessEmitter::BuildCompiledDataSet

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 84 · prototype

```
void UNiagaraStatelessEmitter::BuildCompiledDataSet()
```

[Разбор связанной реализации](symbols-0377.md#sym-376230)

<a id="sym-367262"></a>

## UNiagaraStatelessEmitter::ResolveScalabilitySettings

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 85 · prototype

```
void UNiagaraStatelessEmitter::ResolveScalabilitySettings()
```

[Разбор связанной реализации](symbols-0377.md#sym-376232)

<a id="sym-367263"></a>

## UNiagaraStatelessEmitter::ForEachEnabledRenderer

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 89 · function

```
void UNiagaraStatelessEmitter::ForEachEnabledRenderer(TAction Func) const
```

AST · строки 89–104

```
91 Если (RendererProperties.Num() == 0)
93   Завершает вызов без значения
96 Объявляет — const ENiagaraSimTarget SimTarget = ComputeSimTarget();
97 Перебор — for (UNiagaraRendererProperties* Renderer : RendererProperties)
99   Если (Renderer && Renderer->GetIsEnabled() && Renderer->IsSimTargetSupported(SimTarget))
101     Вызывает Func(Renderer)
```

<a id="sym-367264"></a>

## UNiagaraStatelessEmitter::ForEachEnabledRendererWithIndex

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 106 · function

```
void UNiagaraStatelessEmitter::ForEachEnabledRendererWithIndex(TAction Func) const
```

AST · строки 106–122

```
108 Если (RendererProperties.Num() == 0)
110   Завершает вызов без значения
113 Объявляет — const ENiagaraSimTarget SimTarget = ComputeSimTarget();
114 Цикл — for (int32 i=0; i < RendererProperties.Num(); ++i)
116   Объявляет — UNiagaraRendererProperties* Renderer = RendererProperties[i];
117   Если (Renderer && Renderer->GetIsEnabled() && Renderer->IsSimTargetSupported(SimTarget))
119     Вызывает Func(Renderer, i)
```

<a id="sym-367265"></a>

## UNiagaraStatelessEmitter::ForEachRenderer

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 125 · function

```
void UNiagaraStatelessEmitter::ForEachRenderer(TAction Func) const
```

AST · строки 125–134

```
127 Перебор — for (UNiagaraRendererProperties* Renderer : RendererProperties)
129   Если (Renderer)
131     Вызывает Func(Renderer)
```

<a id="sym-367266"></a>

## UNiagaraStatelessEmitter::GetEmitterData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 136 · function

```
FNiagaraStatelessEmitterDataPtr UNiagaraStatelessEmitter::GetEmitterData() const
```

AST · строки 136–136

```
136 Возвращает StatelessEmitterData
```

<a id="sym-367267"></a>

## UNiagaraStatelessEmitter::AllocateShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 137 · prototype

```
NiagaraStateless::FCommonShaderParameters * UNiagaraStatelessEmitter::AllocateShaderParameters(const FNiagaraStatelessSpaceTransforms & SpaceTransforms,const FNiagaraParameterStore & RendererBindings) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376233)

<a id="sym-367268"></a>

## UNiagaraStatelessEmitter::IsAllowedByScalability

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 139 · prototype

```
bool UNiagaraStatelessEmitter::IsAllowedByScalability() const
```

[Разбор связанной реализации](symbols-0377.md#sym-376234)

<a id="sym-367269"></a>

## UNiagaraStatelessEmitter::SetEmitterTemplate

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 142 · prototype

```
void UNiagaraStatelessEmitter::SetEmitterTemplate(UNiagaraStatelessEmitterTemplate * Template)
```

[Разбор связанной реализации](symbols-0377.md#sym-376235)

<a id="sym-367270"></a>

## UNiagaraStatelessEmitter::AddRenderer

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 144 · prototype

```
void UNiagaraStatelessEmitter::AddRenderer(UNiagaraRendererProperties * Renderer,FGuid EmitterVersion)
```

[Разбор связанной реализации](symbols-0377.md#sym-376236)

<a id="sym-367271"></a>

## UNiagaraStatelessEmitter::RemoveRenderer

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 145 · prototype

```
void UNiagaraStatelessEmitter::RemoveRenderer(UNiagaraRendererProperties * Renderer,FGuid EmitterVersion)
```

[Разбор связанной реализации](symbols-0377.md#sym-376237)

<a id="sym-367272"></a>

## UNiagaraStatelessEmitter::MoveRenderer

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 146 · prototype

```
void UNiagaraStatelessEmitter::MoveRenderer(UNiagaraRendererProperties * Renderer,int32 NewIndex,FGuid EmitterVersion)
```

[Разбор связанной реализации](symbols-0377.md#sym-376238)

<a id="sym-367273"></a>

## UNiagaraStatelessEmitter::AddSpawnInfo

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 148 · prototype

```
FNiagaraStatelessSpawnInfo & UNiagaraStatelessEmitter::AddSpawnInfo()
```

[Разбор связанной реализации](symbols-0377.md#sym-376239)

<a id="sym-367274"></a>

## UNiagaraStatelessEmitter::RemoveSpawnInfoBySourceId

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 150 · prototype

```
void UNiagaraStatelessEmitter::RemoveSpawnInfoBySourceId(FGuid & InSourceIdToRemove)
```

[Разбор связанной реализации](symbols-0377.md#sym-376240)

<a id="sym-367275"></a>

## UNiagaraStatelessEmitter::IndexOfSpawnInfoBySourceId

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 152 · prototype

```
int32 UNiagaraStatelessEmitter::IndexOfSpawnInfoBySourceId(const FGuid & InSourceId)
```

[Разбор связанной реализации](symbols-0377.md#sym-376242)

<a id="sym-367276"></a>

## UNiagaraStatelessEmitter::FindSpawnInfoBySourceId

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 154 · prototype

```
FNiagaraStatelessSpawnInfo * UNiagaraStatelessEmitter::FindSpawnInfoBySourceId(const FGuid & InSourceId)
```

[Разбор связанной реализации](symbols-0377.md#sym-376244)

<a id="sym-367277"></a>

## UNiagaraStatelessEmitter::GetNumSpawnInfos

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 156 · function

```
int32 UNiagaraStatelessEmitter::GetNumSpawnInfos() const
```

Возвращает результат SpawnInfos.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает SpawnInfos.Num()
```

<a id="sym-367278"></a>

## UNiagaraStatelessEmitter::GetSpawnInfoByIndex

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 158 · prototype

```
FNiagaraStatelessSpawnInfo * UNiagaraStatelessEmitter::GetSpawnInfoByIndex(int32 Index)
```

[Разбор связанной реализации](symbols-0377.md#sym-376246)

<a id="sym-367279"></a>

## UNiagaraStatelessEmitter::GetModules

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 160 · function

```
const TArray<TObjectPtr<UNiagaraStatelessModule>> & UNiagaraStatelessEmitter::GetModules() const
```

Границы Ctags · строки 160–160

```
160 Возвращает Modules
```

<a id="sym-367280"></a>

## UNiagaraStatelessEmitter::GetModule

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 163 · function

```
const TType * UNiagaraStatelessEmitter::GetModule() const
```

AST · строки 163–163

```
163 Возвращает (TType*)GetModule(TType::StaticClass())
```

<a id="sym-367281"></a>

## UNiagaraStatelessEmitter::GetModule

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 164 · prototype

```
UNiagaraStatelessModule * UNiagaraStatelessEmitter::GetModule(UClass * Class) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376247)

<a id="sym-367282"></a>

## UNiagaraStatelessEmitter::GetPlatformSet

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 166 · function

```
FNiagaraPlatformSet & UNiagaraStatelessEmitter::GetPlatformSet()
```

Границы Ctags · строки 166–166

```
166 Возвращает Platforms
```

<a id="sym-367283"></a>

## UNiagaraStatelessEmitter::GetScalabilityOverrides

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 167 · function

```
FNiagaraEmitterScalabilityOverrides & UNiagaraStatelessEmitter::GetScalabilityOverrides()
```

Границы Ctags · строки 167–167

```
167 Возвращает ScalabilityOverrides
```

<a id="sym-367284"></a>

## UNiagaraStatelessEmitter::CreateAsDuplicate

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 169 · prototype

```
UNiagaraStatelessEmitter * UNiagaraStatelessEmitter::CreateAsDuplicate(FName InDuplicateName,UNiagaraSystem & InDuplicateOwnerSystem) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376248)

<a id="sym-367285"></a>

## UNiagaraStatelessEmitter::DrawModuleDebug

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitter.h, строка 171 · prototype

```
void UNiagaraStatelessEmitter::DrawModuleDebug(UWorld * World,const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376249)

<a id="sym-367286"></a>

## FNiagaraStatelessEmitterData::UE_NONCOPYABLE

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterData.h, строка 28 · prototype

```
FNiagaraStatelessEmitterData::UE_NONCOPYABLE(FNiagaraStatelessEmitterData)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-367287"></a>

## FNiagaraStatelessEmitterData::FNiagaraStatelessEmitterData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterData.h, строка 30 · prototype

```
FNiagaraStatelessEmitterData::FNiagaraStatelessEmitterData()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-367288"></a>

## FNiagaraStatelessEmitterData::~FNiagaraStatelessEmitterData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterData.h, строка 31 · prototype

```
FNiagaraStatelessEmitterData::~FNiagaraStatelessEmitterData()
```

[Разбор связанной реализации](symbols-0377.md#sym-376250)

<a id="sym-367289"></a>

## FNiagaraStatelessEmitterData::InitRenderResources

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterData.h, строка 70 · prototype

```
void FNiagaraStatelessEmitterData::InitRenderResources()
```

[Разбор связанной реализации](symbols-0377.md#sym-376251)

<a id="sym-367290"></a>

## FNiagaraStatelessEmitterData::GetShader

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterData.h, строка 72 · prototype

```
TShaderRef<NiagaraStateless::FSimulationShader> FNiagaraStatelessEmitterData::GetShader() const
```

[Разбор связанной реализации](symbols-0377.md#sym-376253)

<a id="sym-367291"></a>

## FNiagaraStatelessEmitterData::GetShaderParametersMetadata

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterData.h, строка 73 · prototype

```
const FShaderParametersMetadata * FNiagaraStatelessEmitterData::GetShaderParametersMetadata() const
```

[Разбор связанной реализации](symbols-0377.md#sym-376254)

<a id="sym-367292"></a>

## FNiagaraStatelessEmitterData::CalculateActiveParticles

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterData.h, строка 81 · prototype

```
uint32 FNiagaraStatelessEmitterData::CalculateActiveParticles(int32 InRandomSeed,TConstArrayView<FNiagaraStatelessRuntimeSpawnInfo> RuntimeSpawnInfos,TOptional<float> Age=TOptional<float> (),NiagaraStateless::FSpawnInfoShaderParameters * SpawnParameters=nullptr) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376255)

Комментарий исходника

```
Calculcate the active particle count for all the spawn infos
Optionally fills out GPU spawning data into SpawnParameters
If no Age is provided we are calculating the maximum number of particles we could ever spawn
```

<a id="sym-367293"></a>

## FNiagaraStatelessEmitterDataBuildContext::UE_NONCOPYABLE

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 24 · prototype

```
FNiagaraStatelessEmitterDataBuildContext::UE_NONCOPYABLE(FNiagaraStatelessEmitterDataBuildContext)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-367294"></a>

## FNiagaraStatelessEmitterDataBuildContext::FNiagaraStatelessEmitterDataBuildContext

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 26 · prototype

```
FNiagaraStatelessEmitterDataBuildContext::FNiagaraStatelessEmitterDataBuildContext(FNiagaraStatelessEmitterData & InEmitterData)
```

[Разбор связанной реализации](symbols-0377.md#sym-376257)

<a id="sym-367295"></a>

## FNiagaraStatelessEmitterDataBuildContext::~FNiagaraStatelessEmitterDataBuildContext

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 27 · prototype

```
FNiagaraStatelessEmitterDataBuildContext::~FNiagaraStatelessEmitterDataBuildContext()
```

[Разбор связанной реализации](symbols-0377.md#sym-376258)

<a id="sym-367296"></a>

## FNiagaraStatelessEmitterDataBuildContext::PreModuleBuild

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 29 · prototype

```
void FNiagaraStatelessEmitterDataBuildContext::PreModuleBuild(int32 InShaderParameterOffset)
```

[Разбор связанной реализации](symbols-0377.md#sym-376259)

<a id="sym-367297"></a>

## FNiagaraStatelessEmitterDataBuildContext::AddStaticData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 31 · prototype

```
uint32 FNiagaraStatelessEmitterDataBuildContext::AddStaticData(TConstArrayView<uint32> StaticData) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376260)

<a id="sym-367298"></a>

## FNiagaraStatelessEmitterDataBuildContext::AddStaticData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 32 · prototype

```
uint32 FNiagaraStatelessEmitterDataBuildContext::AddStaticData(TConstArrayView<int32> StaticData) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376261)

<a id="sym-367299"></a>

## FNiagaraStatelessEmitterDataBuildContext::AddStaticData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 33 · prototype

```
uint32 FNiagaraStatelessEmitterDataBuildContext::AddStaticData(TConstArrayView<float> StaticData) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376262)

<a id="sym-367300"></a>

## FNiagaraStatelessEmitterDataBuildContext::AddStaticData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 34 · prototype

```
uint32 FNiagaraStatelessEmitterDataBuildContext::AddStaticData(TConstArrayView<FVector2f> StaticData) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376263)

<a id="sym-367301"></a>

## FNiagaraStatelessEmitterDataBuildContext::AddStaticData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 35 · prototype

```
uint32 FNiagaraStatelessEmitterDataBuildContext::AddStaticData(TConstArrayView<FVector3f> StaticData) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376264)

<a id="sym-367302"></a>

## FNiagaraStatelessEmitterDataBuildContext::AddStaticData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 36 · prototype

```
uint32 FNiagaraStatelessEmitterDataBuildContext::AddStaticData(TConstArrayView<FVector4f> StaticData) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376265)

<a id="sym-367303"></a>

## FNiagaraStatelessEmitterDataBuildContext::AddStaticData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 37 · prototype

```
uint32 FNiagaraStatelessEmitterDataBuildContext::AddStaticData(TConstArrayView<FLinearColor> StaticData) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376266)

<a id="sym-367304"></a>

## FNiagaraStatelessEmitterDataBuildContext::AllocateBuiltData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 39 · prototype

```
void * FNiagaraStatelessEmitterDataBuildContext::AllocateBuiltData(uint32 Size,uint32 Alingment) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376267)

<a id="sym-367305"></a>

## FNiagaraStatelessEmitterDataBuildContext::AllocateSharedBuiltData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 40 · prototype

```
void * FNiagaraStatelessEmitterDataBuildContext::AllocateSharedBuiltData(FName DataName,uint32 Size,uint32 Alingment) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376268)

<a id="sym-367306"></a>

## FNiagaraStatelessEmitterDataBuildContext::AllocateBuiltData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 43 · function

```
T * FNiagaraStatelessEmitterDataBuildContext::AllocateBuiltData() const
```

AST · строки 43–48

```
45 Операция — static_assert(TIsTrivial<T>::Value, "Only trivial types can be used for built data");
46 Объявляет — void* NewData = AllocateBuiltData(sizeof(T), alignof(T));
47 Возвращает new(NewData) T()
```

<a id="sym-367307"></a>

## FNiagaraStatelessEmitterDataBuildContext::AllocateSharedBuiltData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 51 · function

```
T * FNiagaraStatelessEmitterDataBuildContext::AllocateSharedBuiltData() const
```

AST · строки 51–55

```
53 Объявляет — void* NewData = AllocateSharedBuiltData(T::GetName(), sizeof(T), alignof(T));
54 Возвращает new(NewData) T()
```

<a id="sym-367308"></a>

## FNiagaraStatelessEmitterDataBuildContext::GetTransientBuildData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 58 · function

```
T & FNiagaraStatelessEmitterDataBuildContext::GetTransientBuildData() const
```

Границы Ctags · строки 58–66

```
60 Объявляет — TUniquePtr<FTransientObject>& TransientObj = TransientBuildData.FindOrAdd(T::GetName());
61 Если (TransientObj.IsValid() == false)
63   Вызывает TransientObj.Reset(new TTransientObject<T>)
65 Возвращает *reinterpret_cast<T*>(TransientObj->GetObject())
```

<a id="sym-367309"></a>

## FNiagaraStatelessEmitterDataBuildContext::AddRendererBinding

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 71 · prototype

```
int32 FNiagaraStatelessEmitterDataBuildContext::AddRendererBinding(const FNiagaraVariableBase & Variable) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376270)

Комментарий исходника

```
Adds a binding to the renderer parameter store
This allows you to read the parameter data inside the simulation process
The returned value is INDEX_NONE is the variables is index otherwise the offset in DWORDs
```

<a id="sym-367310"></a>

## FNiagaraStatelessEmitterDataBuildContext::AddRendererBinding

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 72 · prototype

```
int32 FNiagaraStatelessEmitterDataBuildContext::AddRendererBinding(const FNiagaraParameterBinding & Binding) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376271)

<a id="sym-367311"></a>

## FNiagaraStatelessEmitterDataBuildContext::AddRendererBinding

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 73 · prototype

```
int32 FNiagaraStatelessEmitterDataBuildContext::AddRendererBinding(const FNiagaraParameterBindingWithValue & Binding) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376272)

<a id="sym-367312"></a>

## FNiagaraStatelessEmitterDataBuildContext::AddExpression

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 78 · prototype

```
int32 FNiagaraStatelessEmitterDataBuildContext::AddExpression(const FInstancedStruct & Expression) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376273)

Комментарий исходника

```
Adds a binding to the renderer parameter store
The returned value is INDEX_NONE is the variables is index otherwise the offset in DWORDs
```

<a id="sym-367313"></a>

## FNiagaraStatelessEmitterDataBuildContext::InternalAddDistribution

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 82 · function

```
FNiagaraStatelessBuiltDistributionType FNiagaraStatelessEmitterDataBuildContext::InternalAddDistribution(ENiagaraDistributionMode Mode,TConstArrayView<TType> Values,const FVector2f & TimeRange,const uint8 LookupValueMode,TType DefaultValue) const
```

AST · строки 82–135

```
84 Объявляет — using namespace NiagaraStateless;
86 Если (Values.Num() == 0)
88   Записывает в Values значение MakeArrayView(&DefaultValue, 1)
91 Объявляет — FNiagaraStatelessBuiltDistributionType BuiltDistribution = FNiagaraStatelessBuiltDistribution::GetDefault();
93 Вызывает FNiagaraStatelessBuiltDistribution::SetBufferReadMode(BuiltDistribution, true)
94 Вызывает FNiagaraStatelessBuiltDistribution::SetInterpolationMode(BuiltDistribution, true)
95 Вызывает FNiagaraStatelessBuiltDistribution::SetAddressMode(BuiltDistribution, true)
99 Объявляет — const bool bUniformRandom = Mode == ENiagaraDistributionMode::UniformConstant || Mode == ENiagaraDistributionMode::UniformRange || Mode == ENiagaraDistributionMode::UniformCurve || Mode == ENiagaraDistributionMode::ColorGradient;
105 Объявляет — const bool bIsRandom = Mode == ENiagaraDistributionMode::UniformRange || Mode == ENiagaraDistributionMode::NonUniformRange;
109 Выбор ветви — switch (Mode)
111   Ветка ENiagaraDistributionMode::UniformConstant
112     Записывает в Values значение MakeArrayView(Values.GetData(), 1)
113     Выходит из ближайшего цикла или switch — break;
115   Ветка ENiagaraDistributionMode::UniformRange
116     Вызывает check(Values.Num() >= 2)
117     Записывает в Values значение MakeArrayView(Values.GetData(), 2)
118     Выходит из ближайшего цикла или switch — break;
120   Ветка ENiagaraDistributionMode::Array
121   Ветка ENiagaraDistributionMode::Binding
122   Ветка ENiagaraDistributionMode::Expression
123     Вызывает checkNoEntry()
124     Выходит из ближайшего цикла или switch — break;
126   Ветка default
127     Выходит из ближайшего цикла или switch — break;
130 Вызывает FNiagaraStatelessBuiltDistribution::SetUniformRandom(BuiltDistribution, bUniformRandom)
131 Вызывает FNiagaraStatelessBuiltDistribution::SetLookupValueMode(BuiltDistribution, bIsRandom ? uint8(ENiagaraDistributionLookupValueMode::Random) : LookupValueMode)
133 Вызывает FNiagaraStatelessBuiltDistribution::SetLookupParameters(BuiltDistribution, AddStaticData(Values), Values.Num(), TimeRange.X, TimeRange.Y)
134 Возвращает BuiltDistribution
```

<a id="sym-367314"></a>

## FNiagaraStatelessEmitterDataBuildContext::InternalAddDistribution

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 138 · function

```
FNiagaraStatelessBuiltDistributionType FNiagaraStatelessEmitterDataBuildContext::InternalAddDistribution(uint32 DataOffset,uint32 NumEntries,TType DefaultValue,bool bDataIsStaticBuffer) const
```

AST · строки 138–159

```
140 Объявляет — using namespace NiagaraStateless;
142 Объявляет — FNiagaraStatelessBuiltDistributionType BuiltDistribution = FNiagaraStatelessBuiltDistribution::GetDefault();
143 Вызывает FNiagaraStatelessBuiltDistribution::SetInterpolationMode(BuiltDistribution, false)
144 Вызывает FNiagaraStatelessBuiltDistribution::SetAddressMode(BuiltDistribution, true)
145 Вызывает FNiagaraStatelessBuiltDistribution::SetUniformRandom(BuiltDistribution, true)
146 Вызывает FNiagaraStatelessBuiltDistribution::SetLookupValueMode(BuiltDistribution, 0)
148 Если ( DataOffset == INDEX_NONE || NumEntries == 0 )
150   Вызывает FNiagaraStatelessBuiltDistribution::SetBufferReadMode(BuiltDistribution, true)
151   Вызывает FNiagaraStatelessBuiltDistribution::SetLookupParameters(BuiltDistribution, AddStaticData(MakeArrayView(&DefaultValue, 1)), 1)
153 Иначе
155   Вызывает FNiagaraStatelessBuiltDistribution::SetBufferReadMode(BuiltDistribution, bDataIsStaticBuffer)
156   Вызывает FNiagaraStatelessBuiltDistribution::SetLookupParameters(BuiltDistribution, DataOffset, NumEntries)
158 Возвращает BuiltDistribution
```

<a id="sym-367315"></a>

## FNiagaraStatelessEmitterDataBuildContext::AddDistribution

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 164 · function

```
FNiagaraStatelessBuiltDistributionType FNiagaraStatelessEmitterDataBuildContext::AddDistribution(const TDistribution & Distribution) const
```

AST · строки 164–188

```
166 Если (Distribution.Mode == ENiagaraDistributionMode::Array)
168   Объявляет — FNiagaraStatelessBuiltDistributionType BuiltDistribution = InternalAddDistribution(AddStaticData(Distribution.Values), Distribution.Values.Num(), TDistribution::GetDefaultValue(), true);
170   Вызывает FNiagaraStatelessBuiltDistribution::SetInterpolationMode(BuiltDistribution, Distribution.GetInterpolationMode() == ENiagaraDistributionInterpolationMode::Linear)
171   Вызывает FNiagaraStatelessBuiltDistribution::SetAddressMode(BuiltDistribution, Distribution.GetAddressMode() == ENiagaraDistributionAddressMode::Clamp)
172   Вызывает FNiagaraStatelessBuiltDistribution::SetUniformRandom(BuiltDistribution, true)
174   Объявляет — const uint8 LookupValueMode = Distribution.GetLookupValueMode();
175   Вызывает FNiagaraStatelessBuiltDistribution::SetLookupValueMode(BuiltDistribution, LookupValueMode)
176   Вызывает FNiagaraStatelessBuiltDistribution::SetTimeScaleBias(BuiltDistribution, Distribution.ValuesTimeRange.X, Distribution.ValuesTimeRange.Y)
177   Возвращает BuiltDistribution
179 Иначе
179   Если (Distribution.Mode == ENiagaraDistributionMode::Binding)
181     Возвращает InternalAddDistribution(AddRendererBinding(Distribution.ParameterBinding), 1, TDistribution::GetDefaultValue(), false)
183   Иначе
183     Если (Distribution.Mode == ENiagaraDistributionMode::Expression)
185       Возвращает InternalAddDistribution(AddExpression(Distribution.ParameterExpression), 1, TDistribution::GetDefaultValue(), false)
187 Возвращает InternalAddDistribution(Distribution.Mode, MakeArrayView(Distribution.Values), Distribution.ValuesTimeRange, Distribution.GetLookupValueMode(), TDistribution::GetDefaultValue())
```

<a id="sym-367316"></a>

## FNiagaraStatelessEmitterDataBuildContext::AddDistributionAsCurve

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 192 · function

```
FNiagaraStatelessBuiltDistributionType FNiagaraStatelessEmitterDataBuildContext::AddDistributionAsCurve(const TDistribution & Distribution,TType DefaultValue) const
```

AST · строки 192–204

```
194 Объявляет — FNiagaraStatelessBuiltDistributionType BuiltDistribution = FNiagaraStatelessBuiltDistribution::GetDefault();
195 Если (ensure((Distribution.IsCurve() || Distribution.IsGradient()) && Distribution.Values.Num() > 1))
197   Возвращает InternalAddDistribution<TType>(Distribution.Mode, MakeArrayView(Distribution.Values), Distribution.ValuesTimeRange, Distribution.GetLookupValueMode(), DefaultValue)
199 Иначе
201   Объявляет — const TType DefaultValues[] = {DefaultValue , DefaultValue};
202   Возвращает InternalAddDistribution(ENiagaraDistributionMode::NonUniformCurve, MakeArrayView(DefaultValues), Distribution.ValuesTimeRange, Distribution.GetLookupValueMode(), DefaultValue)
```

<a id="sym-367317"></a>

## FNiagaraStatelessEmitterDataBuildContext::ConvertDistributionToRangeHelper

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 207 · function

```
TRange FNiagaraStatelessEmitterDataBuildContext::ConvertDistributionToRangeHelper(const TDistribution & Distribution,const TDefaultValue & DefaultValue) const
```

AST · строки 207–225

```
209 Объявляет — TRange Range(DefaultValue);
210 Если (Distribution.Mode == ENiagaraDistributionMode::Binding)
213   Записывает в Range.ParameterOffset значение AddRendererBinding(Distribution.ParameterBinding)
215 Иначе
215   Если (Distribution.Mode == ENiagaraDistributionMode::Expression)
218     Записывает в Range.ParameterOffset значение AddExpression(Distribution.ParameterExpression)
220   Иначе
222     Записывает в Range значение Distribution.CalculateRange(DefaultValue)
224 Возвращает Range
```

<a id="sym-367318"></a>

## FNiagaraStatelessEmitterDataBuildContext::ConvertDistributionToRange

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 227 · function

```
FNiagaraStatelessRangeFloat FNiagaraStatelessEmitterDataBuildContext::ConvertDistributionToRange(const FNiagaraDistributionFloat & Distribution,float DefaultValue) const
```

AST · строки 227–227

```
227 Возвращает ConvertDistributionToRangeHelper<FNiagaraStatelessRangeFloat>(Distribution, DefaultValue)
```

<a id="sym-367319"></a>

## FNiagaraStatelessEmitterDataBuildContext::ConvertDistributionToRange

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 228 · function

```
FNiagaraStatelessRangeVector2 FNiagaraStatelessEmitterDataBuildContext::ConvertDistributionToRange(const FNiagaraDistributionVector2 & Distribution,const FVector2f & DefaultValue) const
```

AST · строки 228–228

```
228 Возвращает ConvertDistributionToRangeHelper<FNiagaraStatelessRangeVector2>(Distribution, DefaultValue)
```

<a id="sym-367320"></a>

## FNiagaraStatelessEmitterDataBuildContext::ConvertDistributionToRange

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 229 · function

```
FNiagaraStatelessRangeVector3 FNiagaraStatelessEmitterDataBuildContext::ConvertDistributionToRange(const FNiagaraDistributionVector3 & Distribution,const FVector3f & DefaultValue) const
```

AST · строки 229–229

```
229 Возвращает ConvertDistributionToRangeHelper<FNiagaraStatelessRangeVector3>(Distribution, DefaultValue)
```

<a id="sym-367321"></a>

## FNiagaraStatelessEmitterDataBuildContext::ConvertDistributionToRange

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 230 · function

```
FNiagaraStatelessRangeColor FNiagaraStatelessEmitterDataBuildContext::ConvertDistributionToRange(const FNiagaraDistributionColor & Distribution,const FLinearColor & DefaultValue) const
```

AST · строки 230–230

```
230 Возвращает ConvertDistributionToRangeHelper<FNiagaraStatelessRangeColor>(Distribution, DefaultValue)
```

<a id="sym-367322"></a>

## FNiagaraStatelessEmitterDataBuildContext::ConvertDistributionToRange

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 232 · function

```
FNiagaraStatelessRangeFloat FNiagaraStatelessEmitterDataBuildContext::ConvertDistributionToRange(const FNiagaraDistributionRangeFloat & Distribution,float DefaultValue) const
```

AST · строки 232–232

```
232 Возвращает ConvertDistributionToRangeHelper<FNiagaraStatelessRangeFloat>(Distribution, DefaultValue)
```

<a id="sym-367323"></a>

## FNiagaraStatelessEmitterDataBuildContext::ConvertDistributionToRange

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 233 · function

```
FNiagaraStatelessRangeVector2 FNiagaraStatelessEmitterDataBuildContext::ConvertDistributionToRange(const FNiagaraDistributionRangeVector2 & Distribution,const FVector2f & DefaultValue) const
```

AST · строки 233–233

```
233 Возвращает ConvertDistributionToRangeHelper<FNiagaraStatelessRangeVector2>(Distribution, DefaultValue)
```

<a id="sym-367324"></a>

## FNiagaraStatelessEmitterDataBuildContext::ConvertDistributionToRange

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 234 · function

```
FNiagaraStatelessRangeVector3 FNiagaraStatelessEmitterDataBuildContext::ConvertDistributionToRange(const FNiagaraDistributionRangeVector3 & Distribution,const FVector3f & DefaultValue) const
```

AST · строки 234–234

```
234 Возвращает ConvertDistributionToRangeHelper<FNiagaraStatelessRangeVector3>(Distribution, DefaultValue)
```

<a id="sym-367325"></a>

## FNiagaraStatelessEmitterDataBuildContext::ConvertDistributionToRange

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 235 · function

```
FNiagaraStatelessRangeColor FNiagaraStatelessEmitterDataBuildContext::ConvertDistributionToRange(const FNiagaraDistributionRangeColor & Distribution,const FLinearColor & DefaultValue) const
```

AST · строки 235–235

```
235 Возвращает ConvertDistributionToRangeHelper<FNiagaraStatelessRangeColor>(Distribution, DefaultValue)
```

<a id="sym-367326"></a>

## FNiagaraStatelessEmitterDataBuildContext::ConvertDistributionToRange

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 236 · function

```
FNiagaraStatelessRangeRotator FNiagaraStatelessEmitterDataBuildContext::ConvertDistributionToRange(const FNiagaraDistributionRangeRotator & Distribution,const FRotator3f & DefaultValue) const
```

AST · строки 236–236

```
236 Возвращает ConvertDistributionToRangeHelper<FNiagaraStatelessRangeRotator>(Distribution, DefaultValue)
```

<a id="sym-367327"></a>

## FNiagaraStatelessEmitterDataBuildContext::ConvertDistributionToRange

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 237 · function

```
FNiagaraStatelessRangeInt FNiagaraStatelessEmitterDataBuildContext::ConvertDistributionToRange(const FNiagaraDistributionRangeInt & Distribution,int32 DefaultValue) const
```

AST · строки 237–237

```
237 Возвращает ConvertDistributionToRangeHelper<FNiagaraStatelessRangeInt>(Distribution, DefaultValue)
```

<a id="sym-367328"></a>

## FNiagaraStatelessEmitterDataBuildContext::AddParticleSimulationExecSimulate

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 239 · prototype

```
void FNiagaraStatelessEmitterDataBuildContext::AddParticleSimulationExecSimulate(TFunction<void (const NiagaraStateless::FParticleSimulationContext &)> Func) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376274)

<a id="sym-367329"></a>

## FNiagaraStatelessEmitterDataBuildContext::FindParticleVariableIndex

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 241 · prototype

```
int32 FNiagaraStatelessEmitterDataBuildContext::FindParticleVariableIndex(const FNiagaraVariableBase & Variable) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376275)

<a id="sym-367330"></a>

## FNiagaraStatelessEmitterDataBuildContext::FTransientObject::~FTransientObject

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 252 · prototype

```
FNiagaraStatelessEmitterDataBuildContext::FTransientObject::~FTransientObject()
```

Явное объявление · строки 252–252

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-367331"></a>

## FNiagaraStatelessEmitterDataBuildContext::FTransientObject::GetObject

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 253 · prototype

```
void * FNiagaraStatelessEmitterDataBuildContext::FTransientObject::GetObject()
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-367332"></a>

## FNiagaraStatelessEmitterDataBuildContext::TTransientObject::TTransientObject

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 260 · function

```
FNiagaraStatelessEmitterDataBuildContext::TTransientObject::TTransientObject(TArgs &&...Args)
```

Границы Ctags · строки 260–260

```
260 Пустое тело функции.
```

<a id="sym-367333"></a>

## FNiagaraStatelessEmitterDataBuildContext::TTransientObject::GetObject

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterDataBuildContext.h, строка 261 · function

```
void * FNiagaraStatelessEmitterDataBuildContext::TTransientObject::GetObject()
```

Применяет унарный оператор & к TheObject и возвращает результат.

AST · строки 261–261

```
261 Возвращает &TheObject
```

<a id="sym-367334"></a>

## NiagaraStateless::FShaderParametersDeletor::operator ()

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 17 · function

```
void NiagaraStateless::FShaderParametersDeletor::operator ()(NiagaraStateless::FCommonShaderParameters * Ptr) const
```

Передаёт управление FMemory::Free с аргументами Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает FMemory::Free(Ptr)
```

<a id="sym-367335"></a>

## NiagaraStateless::FEmitterInstance_RT::~FEmitterInstance_RT

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 28 · prototype

```
NiagaraStateless::FEmitterInstance_RT::~FEmitterInstance_RT()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-367336"></a>

## NiagaraStateless::FEmitterInstance_RT::HasTranslucentDataToRender

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 45 · function

```
bool NiagaraStateless::FEmitterInstance_RT::HasTranslucentDataToRender() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-367337"></a>

## NiagaraStateless::FEmitterInstance_RT::GetDataToRender

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 46 · prototype

```
FNiagaraDataBuffer * NiagaraStateless::FEmitterInstance_RT::GetDataToRender(FRHICommandListBase & RHICmdList,bool bIsLowLatencyTranslucent) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376280)

<a id="sym-367338"></a>

## FNiagaraStatelessEmitterInstance::FNiagaraStatelessEmitterInstance

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 66 · prototype

```
FNiagaraStatelessEmitterInstance::FNiagaraStatelessEmitterInstance(FNiagaraSystemInstance * InParentSystemInstance)
```

[Разбор связанной реализации](symbols-0377.md#sym-376281)

<a id="sym-367339"></a>

## FNiagaraStatelessEmitterInstance::~FNiagaraStatelessEmitterInstance

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 67 · prototype

```
FNiagaraStatelessEmitterInstance::~FNiagaraStatelessEmitterInstance()
```

[Разбор связанной реализации](symbols-0377.md#sym-376282)

<a id="sym-367340"></a>

## FNiagaraStatelessEmitterInstance::Init

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 70 · prototype

```
void FNiagaraStatelessEmitterInstance::Init(int32 InEmitterIndex)
```

[Разбор связанной реализации](symbols-0377.md#sym-376284)

Комментарий исходника

```
FNiagaraEmitterInstance Impl
```

<a id="sym-367341"></a>

## FNiagaraStatelessEmitterInstance::ResetSimulation

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 71 · prototype

```
void FNiagaraStatelessEmitterInstance::ResetSimulation(bool bKillExisting)
```

[Разбор связанной реализации](symbols-0377.md#sym-376286)

<a id="sym-367342"></a>

## FNiagaraStatelessEmitterInstance::SetEmitterEnable

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 72 · prototype

```
void FNiagaraStatelessEmitterInstance::SetEmitterEnable(bool bNewEnableState)
```

[Разбор связанной реализации](symbols-0377.md#sym-376288)

<a id="sym-367343"></a>

## FNiagaraStatelessEmitterInstance::OnPooledReuse

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 73 · function

```
void FNiagaraStatelessEmitterInstance::OnPooledReuse()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-367344"></a>

## FNiagaraStatelessEmitterInstance::HandleCompletion

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 74 · prototype

```
bool FNiagaraStatelessEmitterInstance::HandleCompletion(bool bForce)
```

[Разбор связанной реализации](symbols-0377.md#sym-376289)

<a id="sym-367345"></a>

## FNiagaraStatelessEmitterInstance::GetNumParticles

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 75 · prototype

```
int32 FNiagaraStatelessEmitterInstance::GetNumParticles() const
```

[Разбор связанной реализации](symbols-0377.md#sym-376291)

<a id="sym-367346"></a>

## FNiagaraStatelessEmitterInstance::GetGpuCountBufferEstimate

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 76 · function

```
uint32 FNiagaraStatelessEmitterInstance::GetGpuCountBufferEstimate() const
```

AST · строки 76–76

```
76 Возвращает 1
```

<a id="sym-367347"></a>

## FNiagaraStatelessEmitterInstance::AsStateless

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 77 · function

```
FNiagaraStatelessEmitterInstance * FNiagaraStatelessEmitterInstance::AsStateless()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 77–77

```
77 Возвращает this
```

<a id="sym-367348"></a>

## FNiagaraStatelessEmitterInstance::GetRenderers

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 78 · prototype

```
TConstArrayView<UNiagaraRendererProperties * > FNiagaraStatelessEmitterInstance::GetRenderers() const
```

[Разбор связанной реализации](symbols-0377.md#sym-376292)

<a id="sym-367349"></a>

## FNiagaraStatelessEmitterInstance::BindParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 79 · prototype

```
void FNiagaraStatelessEmitterInstance::BindParameters(bool bExternalOnly)
```

[Разбор связанной реализации](symbols-0377.md#sym-376293)

<a id="sym-367350"></a>

## FNiagaraStatelessEmitterInstance::UnbindParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 80 · prototype

```
void FNiagaraStatelessEmitterInstance::UnbindParameters(bool bExternalOnly)
```

[Разбор связанной реализации](symbols-0377.md#sym-376294)

<a id="sym-367351"></a>

## FNiagaraStatelessEmitterInstance::RebindParameterCollection

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 81 · prototype

```
void FNiagaraStatelessEmitterInstance::RebindParameterCollection(UNiagaraParameterCollectionInstance * OldCollection,UNiagaraParameterCollectionInstance * NewCollection)
```

[Разбор связанной реализации](symbols-0377.md#sym-376295)

<a id="sym-367352"></a>

## FNiagaraStatelessEmitterInstance::ShouldTick

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 82 · prototype

```
bool FNiagaraStatelessEmitterInstance::ShouldTick() const
```

[Разбор связанной реализации](symbols-0377.md#sym-376296)

<a id="sym-367353"></a>

## FNiagaraStatelessEmitterInstance::Tick

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 83 · prototype

```
void FNiagaraStatelessEmitterInstance::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0377.md#sym-376297)

<a id="sym-367354"></a>

## FNiagaraStatelessEmitterInstance::GetRandomSeed

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 86 · function

```
int32 FNiagaraStatelessEmitterInstance::GetRandomSeed() const
```

AST · строки 86–86

```
86 Возвращает RandomSeed
```

<a id="sym-367355"></a>

## FNiagaraStatelessEmitterInstance::GetEmitterData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 88 · function

```
const FNiagaraStatelessEmitterData * FNiagaraStatelessEmitterInstance::GetEmitterData() const
```

AST · строки 88–88

```
88 Вызывает check(EmitterData.IsValid())
88 Возвращает EmitterData.Get()
```

<a id="sym-367356"></a>

## FNiagaraStatelessEmitterInstance::InitEmitterData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 91 · prototype

```
void FNiagaraStatelessEmitterInstance::InitEmitterData()
```

[Разбор связанной реализации](symbols-0377.md#sym-376311)

<a id="sym-367357"></a>

## FNiagaraStatelessEmitterInstance::InitEmitterState

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 93 · prototype

```
void FNiagaraStatelessEmitterInstance::InitEmitterState()
```

[Разбор связанной реализации](symbols-0377.md#sym-376298)

<a id="sym-367358"></a>

## FNiagaraStatelessEmitterInstance::TickEmitterState

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 94 · prototype

```
void FNiagaraStatelessEmitterInstance::TickEmitterState()
```

[Разбор связанной реализации](symbols-0377.md#sym-376299)

<a id="sym-367359"></a>

## FNiagaraStatelessEmitterInstance::CalculateBounds

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 95 · prototype

```
void FNiagaraStatelessEmitterInstance::CalculateBounds()
```

[Разбор связанной реализации](symbols-0377.md#sym-376300)

<a id="sym-367360"></a>

## FNiagaraStatelessEmitterInstance::UpdateSimulationData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 96 · prototype

```
void FNiagaraStatelessEmitterInstance::UpdateSimulationData(float DeltaSeconds,bool bForceParametersUpdate)
```

[Разбор связанной реализации](symbols-0377.md#sym-376301)

<a id="sym-367361"></a>

## FNiagaraStatelessEmitterInstance::InitSpawnInfos

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 98 · prototype

```
void FNiagaraStatelessEmitterInstance::InitSpawnInfos(float InitializationAge)
```

[Разбор связанной реализации](symbols-0377.md#sym-376303)

<a id="sym-367362"></a>

## FNiagaraStatelessEmitterInstance::InitSpawnInfosForLoop

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 99 · prototype

```
void FNiagaraStatelessEmitterInstance::InitSpawnInfosForLoop(float InitializationAge)
```

[Разбор связанной реализации](symbols-0377.md#sym-376304)

<a id="sym-367363"></a>

## FNiagaraStatelessEmitterInstance::TickSpawnInfos

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 100 · prototype

```
void FNiagaraStatelessEmitterInstance::TickSpawnInfos()
```

[Разбор связанной реализации](symbols-0377.md#sym-376305)

<a id="sym-367364"></a>

## FNiagaraStatelessEmitterInstance::CropSpawnInfos

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 101 · prototype

```
void FNiagaraStatelessEmitterInstance::CropSpawnInfos()
```

[Разбор связанной реализации](symbols-0377.md#sym-376307)

<a id="sym-367365"></a>

## FNiagaraStatelessEmitterInstance::KillSpawnInfos

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 102 · prototype

```
void FNiagaraStatelessEmitterInstance::KillSpawnInfos()
```

[Разбор связанной реализации](symbols-0377.md#sym-376308)

<a id="sym-367366"></a>

## FNiagaraStatelessEmitterInstance::RestartSpawnInfos

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 103 · prototype

```
void FNiagaraStatelessEmitterInstance::RestartSpawnInfos()
```

[Разбор связанной реализации](symbols-0377.md#sym-376309)

<a id="sym-367367"></a>

## FNiagaraStatelessEmitterInstance::SetExecutionStateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 106 · prototype

```
void FNiagaraStatelessEmitterInstance::SetExecutionStateInternal(ENiagaraExecutionState InExecutionState)
```

[Разбор связанной реализации](symbols-0377.md#sym-376310)

Комментарий исходника

```
-TODO: This can be shared perhaps?
```

<a id="sym-367368"></a>

## FNiagaraStatelessEmitterInstance::EnqueueParticleDataBufferReadback

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 109 · prototype

```
void FNiagaraStatelessEmitterInstance::EnqueueParticleDataBufferReadback(FNiagaraDataBuffer * DataBuffer,TFunction<void ()> OnReadbackComplete) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376312)

<a id="sym-367369"></a>

## FNiagaraStatelessEmitterInstance::CaptureForDebugging

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterInstance.h, строка 110 · prototype

```
void FNiagaraStatelessEmitterInstance::CaptureForDebugging(FNiagaraDataBuffer * DataBuffer) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376314)

<a id="sym-367370"></a>

## UNiagaraStatelessEmitterTemplate::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterTemplate.h, строка 23 · prototype

```
void UNiagaraStatelessEmitterTemplate::PostInitProperties()
```

[Разбор связанной реализации](symbols-0377.md#sym-376316)

Комментарий исходника

```
~Begin: UObject Interface
```

<a id="sym-367371"></a>

## UNiagaraStatelessEmitterTemplate::PostLoad

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterTemplate.h, строка 24 · prototype

```
void UNiagaraStatelessEmitterTemplate::PostLoad()
```

[Разбор связанной реализации](symbols-0377.md#sym-376317)

<a id="sym-367372"></a>

## UNiagaraStatelessEmitterTemplate::GetAssetRegistryTags

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterTemplate.h, строка 25 · prototype

```
void UNiagaraStatelessEmitterTemplate::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376318)

<a id="sym-367373"></a>

## UNiagaraStatelessEmitterTemplate::InitCDOPropertiesAfterModuleStartup

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterTemplate.h, строка 28 · prototype

```
void UNiagaraStatelessEmitterTemplate::InitCDOPropertiesAfterModuleStartup()
```

[Разбор связанной реализации](symbols-0377.md#sym-376319)

<a id="sym-367374"></a>

## UNiagaraStatelessEmitterTemplate::InitModulesAndAttributes

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterTemplate.h, строка 29 · prototype

```
void UNiagaraStatelessEmitterTemplate::InitModulesAndAttributes()
```

[Разбор связанной реализации](symbols-0377.md#sym-376320)

<a id="sym-367375"></a>

## UNiagaraStatelessEmitterTemplate::ModifyTemplate

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterTemplate.h, строка 31 · prototype

```
void UNiagaraStatelessEmitterTemplate::ModifyTemplate(UNiagaraStatelessEmitterTemplate * FromTemplate)
```

[Разбор связанной реализации](symbols-0377.md#sym-376322)

<a id="sym-367376"></a>

## UNiagaraStatelessEmitterTemplate::IsExposedToLibrary

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterTemplate.h, строка 33 · prototype

```
bool UNiagaraStatelessEmitterTemplate::IsExposedToLibrary(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0377.md#sym-376323)

<a id="sym-367377"></a>

## UNiagaraStatelessEmitterTemplate::IsExposedToLibrary

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterTemplate.h, строка 34 · function

```
bool UNiagaraStatelessEmitterTemplate::IsExposedToLibrary() const
```

AST · строки 34–34

```
34 Возвращает bExposedToLibrary
```

<a id="sym-367378"></a>

## UNiagaraStatelessEmitterTemplate::GetModules

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterTemplate.h, строка 37 · function

```
TConstArrayView<TObjectPtr<UClass>> UNiagaraStatelessEmitterTemplate::GetModules() const
```

AST · строки 37–37

```
37 Возвращает Modules
```

<a id="sym-367379"></a>

## UNiagaraStatelessEmitterTemplate::GetImplicitVariables

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterTemplate.h, строка 39 · function

```
TConstArrayView<FNiagaraVariableBase> UNiagaraStatelessEmitterTemplate::GetImplicitVariables() const
```

AST · строки 39–39

```
39 Возвращает ImplicitVariables
```

<a id="sym-367380"></a>

## UNiagaraStatelessEmitterTemplate::GetModuleVariables

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterTemplate.h, строка 40 · function

```
TConstArrayView<FNiagaraVariableBase> UNiagaraStatelessEmitterTemplate::GetModuleVariables() const
```

AST · строки 40–40

```
40 Возвращает ModuleVariables
```

<a id="sym-367381"></a>

## UNiagaraStatelessEmitterTemplate::GetShaderOutputVariables

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterTemplate.h, строка 41 · function

```
TConstArrayView<FNiagaraVariableBase> UNiagaraStatelessEmitterTemplate::GetShaderOutputVariables() const
```

AST · строки 41–41

```
41 Возвращает ShaderOutputVariables
```

<a id="sym-367382"></a>

## UNiagaraStatelessEmitterTemplate::GetShaderParametersMetadata

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterTemplate.h, строка 44 · function

```
const FShaderParametersMetadata * UNiagaraStatelessEmitterTemplate::GetShaderParametersMetadata() const
```

AST · строки 44–44

```
44 Вызывает check(ShaderParametersMetadata.IsValid())
44 Возвращает ShaderParametersMetadata.Get()
```

<a id="sym-367383"></a>

## UNiagaraStatelessEmitterTemplate::GetSimulationShader

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterTemplate.h, строка 45 · function

```
TShaderRef<NiagaraStateless::FSimulationShader> UNiagaraStatelessEmitterTemplate::GetSimulationShader() const
```

AST · строки 45–45

```
45 Возвращает TShaderRef<NiagaraStateless::FSimulationShader>()
```

<a id="sym-367384"></a>

## UNiagaraStatelessEmitterTemplate::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterTemplate.h, строка 46 · prototype

```
void UNiagaraStatelessEmitterTemplate::SetShaderParameters(uint8 * ShaderParametersBase,TConstArrayView<int32> ShaderOutputVariableOffsets) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376324)

<a id="sym-367385"></a>

## UNiagaraStatelessEmitterTemplate::BuildVariables

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterTemplate.h, строка 49 · prototype

```
void UNiagaraStatelessEmitterTemplate::BuildVariables()
```

[Разбор связанной реализации](symbols-0377.md#sym-376325)

<a id="sym-367386"></a>

## UNiagaraStatelessEmitterTemplate::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterTemplate.h, строка 50 · prototype

```
void UNiagaraStatelessEmitterTemplate::BuildShaderParameters()
```

[Разбор связанной реализации](symbols-0377.md#sym-376326)

<a id="sym-367387"></a>

## UNiagaraStatelessEmitterDefault::InitModulesAndAttributes

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterTemplate.h, строка 72 · prototype

```
void UNiagaraStatelessEmitterDefault::InitModulesAndAttributes()
```

[Разбор связанной реализации](symbols-0377.md#sym-376327)

<a id="sym-367388"></a>

## UNiagaraStatelessEmitterDefault::GetShaderParametersMetadata

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterTemplate.h, строка 74 · prototype

```
const FShaderParametersMetadata * UNiagaraStatelessEmitterDefault::GetShaderParametersMetadata() const
```

[Разбор связанной реализации](symbols-0377.md#sym-376328)

<a id="sym-367389"></a>

## UNiagaraStatelessEmitterDefault::GetSimulationShader

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterTemplate.h, строка 75 · prototype

```
TShaderRef<NiagaraStateless::FSimulationShader> UNiagaraStatelessEmitterDefault::GetSimulationShader() const
```

[Разбор связанной реализации](symbols-0377.md#sym-376329)

<a id="sym-367390"></a>

## UNiagaraStatelessEmitterDefault::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessEmitterTemplate.h, строка 78 · prototype

```
void UNiagaraStatelessEmitterDefault::SetShaderParameters(uint8 * ShaderParametersBase,TConstArrayView<int32> ShaderOutputVariableOffsets) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376330)

Комментарий исходника

```
-TODO: Add a way to set them directly, we should know that the final struct is a series of ints in the order of the provided variables
```

<a id="sym-367391"></a>

## FNiagaraStatelessExpression::FEvaluateContext::FEvaluateContext

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessExpression.h, строка 20 · function

```
FEvaluateContext FNiagaraStatelessExpression::FEvaluateContext::FEvaluateContext(const FNiagaraParameterStore & InParameterStore)
```

AST · строки 20–23

```
21 Инициализирует — : ParameterStore(InParameterStore)
22 Пустое тело функции.
```

<a id="sym-367392"></a>

## FNiagaraStatelessExpression::~FNiagaraStatelessExpression

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessExpression.h, строка 30 · prototype

```
FNiagaraStatelessExpression::~FNiagaraStatelessExpression()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-367393"></a>

## FNiagaraStatelessExpression::Build

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessExpression.h, строка 32 · function

```
FInstancedStruct FNiagaraStatelessExpression::Build(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 32–32

```
32 Вызывает checkNoEntry()
32 Возвращает FInstancedStruct()
```

<a id="sym-367394"></a>

## FNiagaraStatelessExpression::Evaluate

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessExpression.h, строка 33 · function

```
void FNiagaraStatelessExpression::Evaluate(const FEvaluateContext & Context,void * ValueAddress) const
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–33

```
33 Вызывает checkNoEntry()
```

<a id="sym-367395"></a>

## FNiagaraStatelessExpression::GetOutputTypeDef

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessExpression.h, строка 34 · function

```
FNiagaraTypeDefinition FNiagaraStatelessExpression::GetOutputTypeDef() const
```

AST · строки 34–34

```
34 Вызывает checkNoEntry()
34 Возвращает FNiagaraTypeDefinition()
```

<a id="sym-367396"></a>

## FNiagaraStatelessExpression::IsConstant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessExpression.h, строка 35 · function

```
bool FNiagaraStatelessExpression::IsConstant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-367397"></a>

## FNiagaraStatelessExpression::ForEachBinding

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessExpression.h, строка 38 · prototype

```
void FNiagaraStatelessExpression::ForEachBinding(const FInstancedStruct & ExpressionStruct,const TFunction<void (const FNiagaraVariableBase &)> & Delegate)
```

[Разбор связанной реализации](symbols-0377.md#sym-376331)

<a id="sym-367398"></a>

## UNiagaraStatelessModule::IsModuleEnabled

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessModule.h, строка 40 · prototype

```
bool UNiagaraStatelessModule::IsModuleEnabled() const
```

[Разбор связанной реализации](symbols-0377.md#sym-376332)

<a id="sym-367399"></a>

## UNiagaraStatelessModule::IsDebugDrawEnabled

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessModule.h, строка 42 · function

```
bool UNiagaraStatelessModule::IsDebugDrawEnabled() const
```

AST · строки 42–42

```
42 Возвращает bModuleEnabled && bDebugDrawEnabled
```

<a id="sym-367400"></a>

## UNiagaraStatelessModule::GetFeatureMask

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessModule.h, строка 54 · function

```
ENiagaraStatelessFeatureMask UNiagaraStatelessModule::GetFeatureMask() const
```

AST · строки 54–54

```
54 Возвращает ENiagaraStatelessFeatureMask::All
```

<a id="sym-367401"></a>

## UNiagaraStatelessModule::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessModule.h, строка 58 · function

```
void UNiagaraStatelessModule::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-367402"></a>

## UNiagaraStatelessModule::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessModule.h, строка 62 · function

```
void UNiagaraStatelessModule::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-367403"></a>

## UNiagaraStatelessModule::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessModule.h, строка 66 · function

```
void UNiagaraStatelessModule::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-367404"></a>

## UNiagaraStatelessModule::CanDisableModule

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessModule.h, строка 69 · function

```
bool UNiagaraStatelessModule::CanDisableModule() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–69

```
69 Возвращает false
```

<a id="sym-367405"></a>

## UNiagaraStatelessModule::SetIsModuleEnabled

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessModule.h, строка 70 · function

```
void UNiagaraStatelessModule::SetIsModuleEnabled(bool bInIsEnabled)
```

Выполняет присваивание bModuleEnabled из bInIsEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–70

```
70 Записывает в bModuleEnabled значение bInIsEnabled
```

<a id="sym-367406"></a>

## UNiagaraStatelessModule::CanDebugDraw

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessModule.h, строка 72 · function

```
bool UNiagaraStatelessModule::CanDebugDraw() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 72–72

```
72 Возвращает false
```

<a id="sym-367407"></a>

## UNiagaraStatelessModule::DrawDebug

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessModule.h, строка 73 · function

```
void UNiagaraStatelessModule::DrawDebug(const FNiagaraStatelessDrawDebugContext & DrawDebugContext) const
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-367408"></a>

## UNiagaraStatelessModule::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessModule.h, строка 79 · function

```
const TCHAR * UNiagaraStatelessModule::GetShaderTemplatePath() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 79–79

```
79 Возвращает nullptr
```

<a id="sym-367409"></a>

## UNiagaraStatelessModule::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessModule.h, строка 83 · function

```
void UNiagaraStatelessModule::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-367410"></a>

## UNiagaraStatelessModule::CanEditChange

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessModule.h, строка 88 · prototype

```
bool UNiagaraStatelessModule::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376333)

<a id="sym-367411"></a>

## UNiagaraStatelessModule::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessModule.h, строка 89 · prototype

```
void UNiagaraStatelessModule::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0377.md#sym-376334)

<a id="sym-367412"></a>

## NiagaraStateless::FParticleSimulationContext::FParticleSimulationContext

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 36 · prototype

```
NiagaraStateless::FParticleSimulationContext::FParticleSimulationContext(const FNiagaraStatelessEmitterData * EmitterData,const void * InShaderParametersData,TConstArrayView<uint8> DynamicBufferData)
```

[Разбор связанной реализации](symbols-0377.md#sym-376349)

<a id="sym-367413"></a>

## NiagaraStateless::FParticleSimulationContext::GetRequiredComponents

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 38 · prototype

```
TConstArrayView<FNiagaraVariableBase> NiagaraStateless::FParticleSimulationContext::GetRequiredComponents()
```

[Разбор связанной реализации](symbols-0377.md#sym-376350)

<a id="sym-367414"></a>

## NiagaraStateless::FParticleSimulationContext::Simulate

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 40 · prototype

```
void NiagaraStateless::FParticleSimulationContext::Simulate(int32 EmitterRandomSeed,float EmitterAge,float DeltaTime,TConstArrayView<FNiagaraStatelessRuntimeSpawnInfo> SpawnInfos,FNiagaraDataBuffer * DestinationData)
```

[Разбор связанной реализации](symbols-0377.md#sym-376351)

<a id="sym-367415"></a>

## NiagaraStateless::FParticleSimulationContext::SimulateGPU

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 41 · prototype

```
void NiagaraStateless::FParticleSimulationContext::SimulateGPU(FRHICommandListBase & RHICmdList,int32 EmitterRandomSeed,float EmitterAge,float DeltaTime,TConstArrayView<FNiagaraStatelessRuntimeSpawnInfo> SpawnInfos,FNiagaraDataBuffer * DestinationData)
```

[Разбор связанной реализации](symbols-0377.md#sym-376352)

<a id="sym-367416"></a>

## NiagaraStateless::FParticleSimulationContext::SimulateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 44 · prototype

```
void NiagaraStateless::FParticleSimulationContext::SimulateInternal(int32 EmitterRandomSeed,float EmitterAge,float DeltaTime,FSpawnInfoShaderParameters & SpawnParameters,uint32 ActiveParticles)
```

[Разбор связанной реализации](symbols-0377.md#sym-376353)

<a id="sym-367417"></a>

## NiagaraStateless::FParticleSimulationContext::CompactDeadParticles

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 45 · prototype

```
void NiagaraStateless::FParticleSimulationContext::CompactDeadParticles()
```

[Разбор связанной реализации](symbols-0377.md#sym-376354)

<a id="sym-367418"></a>

## NiagaraStateless::FParticleSimulationContext::GetNumInstances

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 48 · function

```
uint32 NiagaraStateless::FParticleSimulationContext::GetNumInstances() const
```

AST · строки 48–48

```
48 Возвращает NumInstances
```

<a id="sym-367419"></a>

## NiagaraStateless::FParticleSimulationContext::GetParticleComponentOffset

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 49 · function

```
uint32 NiagaraStateless::FParticleSimulationContext::GetParticleComponentOffset(int32 iComponent) const
```

AST · строки 49–49

```
49 Возвращает BufferStride * iComponent
```

<a id="sym-367420"></a>

## NiagaraStateless::FParticleSimulationContext::GetDeltaTime

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 51 · function

```
float NiagaraStateless::FParticleSimulationContext::GetDeltaTime() const
```

AST · строки 51–51

```
51 Возвращает DeltaTime
```

<a id="sym-367421"></a>

## NiagaraStateless::FParticleSimulationContext::GetInvDeltaTime

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 52 · function

```
float NiagaraStateless::FParticleSimulationContext::GetInvDeltaTime() const
```

AST · строки 52–52

```
52 Возвращает InvDeltaTime
```

<a id="sym-367422"></a>

## NiagaraStateless::FParticleSimulationContext::GetLocalToWorldScale

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 54 · prototype

```
const FVector3f NiagaraStateless::FParticleSimulationContext::GetLocalToWorldScale() const
```

[Разбор связанной реализации](symbols-0377.md#sym-376355)

<a id="sym-367423"></a>

## NiagaraStateless::FParticleSimulationContext::GetToSimulationRotation

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 55 · prototype

```
const FQuat4f & NiagaraStateless::FParticleSimulationContext::GetToSimulationRotation(ENiagaraCoordinateSpace SourceSpace) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376356)

<a id="sym-367424"></a>

## NiagaraStateless::FParticleSimulationContext::SetNeedsParticleKillCompaction

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 58 · function

```
void NiagaraStateless::FParticleSimulationContext::SetNeedsParticleKillCompaction(bool bNeedsCompaction) const
```

AST · строки 58–58

```
58 Обновляет bNeedsParticleKillCompaction операцией |= с bNeedsCompaction
```

<a id="sym-367425"></a>

## NiagaraStateless::FParticleSimulationContext::GetParticleAlive

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 61 · function

```
int32 * NiagaraStateless::FParticleSimulationContext::GetParticleAlive() const
```

AST · строки 61–61

```
61 Возвращает static_cast<int32*>(RequiredComponents[int32(EParticleComponent::Alive)])
```

<a id="sym-367426"></a>

## NiagaraStateless::FParticleSimulationContext::GetParticleLifetime

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 62 · function

```
float * NiagaraStateless::FParticleSimulationContext::GetParticleLifetime()
```

AST · строки 62–62

```
62 Возвращает static_cast<float*>(RequiredComponents[int32(EParticleComponent::Lifetime)])
```

<a id="sym-367427"></a>

## NiagaraStateless::FParticleSimulationContext::GetParticleAge

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 63 · function

```
float * NiagaraStateless::FParticleSimulationContext::GetParticleAge()
```

AST · строки 63–63

```
63 Возвращает static_cast<float*>(RequiredComponents[int32(EParticleComponent::Age)])
```

<a id="sym-367428"></a>

## NiagaraStateless::FParticleSimulationContext::GetParticleNormalizedAge

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 64 · function

```
float * NiagaraStateless::FParticleSimulationContext::GetParticleNormalizedAge()
```

AST · строки 64–64

```
64 Возвращает static_cast<float*>(RequiredComponents[int32(EParticleComponent::NormalizedAge)])
```

<a id="sym-367429"></a>

## NiagaraStateless::FParticleSimulationContext::GetParticlePreviousAge

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 65 · function

```
float * NiagaraStateless::FParticleSimulationContext::GetParticlePreviousAge()
```

AST · строки 65–65

```
65 Возвращает static_cast<float*>(RequiredComponents[int32(EParticleComponent::PreviousAge)])
```

<a id="sym-367430"></a>

## NiagaraStateless::FParticleSimulationContext::GetParticlePreviousNormalizedAge

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 66 · function

```
float * NiagaraStateless::FParticleSimulationContext::GetParticlePreviousNormalizedAge()
```

AST · строки 66–66

```
66 Возвращает static_cast<float*>(RequiredComponents[int32(EParticleComponent::PreviousNormalizedAge)])
```

<a id="sym-367431"></a>

## NiagaraStateless::FParticleSimulationContext::GetParticleUniqueID

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 67 · function

```
int32 * NiagaraStateless::FParticleSimulationContext::GetParticleUniqueID()
```

AST · строки 67–67

```
67 Возвращает static_cast<int32*>(RequiredComponents[int32(EParticleComponent::UniqueID)])
```

<a id="sym-367432"></a>

## NiagaraStateless::FParticleSimulationContext::GetParticleMaterialRandom

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 68 · function

```
float * NiagaraStateless::FParticleSimulationContext::GetParticleMaterialRandom()
```

AST · строки 68–68

```
68 Возвращает static_cast<float*>(RequiredComponents[int32(EParticleComponent::MaterialRandom)])
```

<a id="sym-367433"></a>

## NiagaraStateless::FParticleSimulationContext::GetParticleLifetime

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 70 · function

```
const float * NiagaraStateless::FParticleSimulationContext::GetParticleLifetime() const
```

AST · строки 70–70

```
70 Возвращает static_cast<float*>(RequiredComponents[int32(EParticleComponent::Lifetime)])
```

<a id="sym-367434"></a>

## NiagaraStateless::FParticleSimulationContext::GetParticleAge

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 71 · function

```
const float * NiagaraStateless::FParticleSimulationContext::GetParticleAge() const
```

AST · строки 71–71

```
71 Возвращает static_cast<float*>(RequiredComponents[int32(EParticleComponent::Age)])
```

<a id="sym-367435"></a>

## NiagaraStateless::FParticleSimulationContext::GetParticleNormalizedAge

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 72 · function

```
const float * NiagaraStateless::FParticleSimulationContext::GetParticleNormalizedAge() const
```

AST · строки 72–72

```
72 Возвращает static_cast<float*>(RequiredComponents[int32(EParticleComponent::NormalizedAge)])
```

<a id="sym-367436"></a>

## NiagaraStateless::FParticleSimulationContext::GetParticlePreviousAge

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 73 · function

```
const float * NiagaraStateless::FParticleSimulationContext::GetParticlePreviousAge() const
```

AST · строки 73–73

```
73 Возвращает static_cast<float*>(RequiredComponents[int32(EParticleComponent::PreviousAge)])
```

<a id="sym-367437"></a>

## NiagaraStateless::FParticleSimulationContext::GetParticlePreviousNormalizedAge

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 74 · function

```
const float * NiagaraStateless::FParticleSimulationContext::GetParticlePreviousNormalizedAge() const
```

AST · строки 74–74

```
74 Возвращает static_cast<float*>(RequiredComponents[int32(EParticleComponent::PreviousNormalizedAge)])
```

<a id="sym-367438"></a>

## NiagaraStateless::FParticleSimulationContext::GetParticleUniqueID

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 75 · function

```
const int32 * NiagaraStateless::FParticleSimulationContext::GetParticleUniqueID() const
```

AST · строки 75–75

```
75 Возвращает static_cast<int32*>(RequiredComponents[int32(EParticleComponent::UniqueID)])
```

<a id="sym-367439"></a>

## NiagaraStateless::FParticleSimulationContext::GetParticleVariableFloat

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 78 · function

```
float * NiagaraStateless::FParticleSimulationContext::GetParticleVariableFloat(int32 iVariable) const
```

AST · строки 78–78

```
78 Возвращает iVariable >= 0 ? reinterpret_cast<float*>(VariableComponents[iVariable]) : nullptr
```

<a id="sym-367440"></a>

## NiagaraStateless::FParticleSimulationContext::GetParticleVariableInt32

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 79 · function

```
int32 * NiagaraStateless::FParticleSimulationContext::GetParticleVariableInt32(int32 iVariable) const
```

AST · строки 79–79

```
79 Возвращает iVariable >= 0 ? reinterpret_cast<int32*>(VariableComponents[iVariable]) : nullptr
```

<a id="sym-367441"></a>

## NiagaraStateless::FParticleSimulationContext::ReadParticleVariableComponent

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 82 · function

```
const TType NiagaraStateless::FParticleSimulationContext::ReadParticleVariableComponent(int32 iVariable,int32 iInstance,int32 iComponent) const
```

AST · строки 82–82

```
82 Возвращает *reinterpret_cast<const TType*>(VariableComponents[iVariable] + (BufferStride * iComponent) + (iInstance * sizeof(float)))
```

<a id="sym-367442"></a>

## NiagaraStateless::FParticleSimulationContext::ReadParticleVariable

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 83 · function

```
int32 NiagaraStateless::FParticleSimulationContext::ReadParticleVariable(int32 iVariable,uint32 iInstance,int32 DefaultValue) const
```

AST · строки 83–83

```
83 Вызывает check(iInstance < NumInstances)
83 Возвращает iVariable >= 0 ? ReadParticleVariableComponent<int32>(iVariable, iInstance, 0) : DefaultValue
```

<a id="sym-367443"></a>

## NiagaraStateless::FParticleSimulationContext::ReadParticleVariable

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 84 · function

```
float NiagaraStateless::FParticleSimulationContext::ReadParticleVariable(int32 iVariable,uint32 iInstance,float DefaultValue) const
```

AST · строки 84–84

```
84 Вызывает check(iInstance < NumInstances)
84 Возвращает iVariable >= 0 ? ReadParticleVariableComponent<float>(iVariable, iInstance, 0) : DefaultValue
```

<a id="sym-367444"></a>

## NiagaraStateless::FParticleSimulationContext::ReadParticleVariable

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 85 · function

```
FVector2f NiagaraStateless::FParticleSimulationContext::ReadParticleVariable(int32 iVariable,uint32 iInstance,const FVector2f & DefaultValue) const
```

AST · строки 85–85

```
85 Вызывает check(iInstance < NumInstances)
85 Возвращает iVariable >= 0 ? FVector2f(ReadParticleVariableComponent<float>(iVariable, iInstance, 0), ReadParticleVariableComponent<float>(iVariable, iInstance, 1)) : DefaultValue
```

<a id="sym-367445"></a>

## NiagaraStateless::FParticleSimulationContext::ReadParticleVariable

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 86 · function

```
FVector3f NiagaraStateless::FParticleSimulationContext::ReadParticleVariable(int32 iVariable,uint32 iInstance,const FVector3f & DefaultValue) const
```

AST · строки 86–86

```
86 Вызывает check(iInstance < NumInstances)
86 Возвращает iVariable >= 0 ? FVector3f(ReadParticleVariableComponent<float>(iVariable, iInstance, 0), ReadParticleVariableComponent<float>(iVariable, iInstance, 1), ReadParticleVariableComponent<float>(iVariable, iInstance, 2)) : DefaultValue
```

<a id="sym-367446"></a>

## NiagaraStateless::FParticleSimulationContext::ReadParticleVariable

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 87 · function

```
FVector4f NiagaraStateless::FParticleSimulationContext::ReadParticleVariable(int32 iVariable,uint32 iInstance,const FVector4f & DefaultValue) const
```

AST · строки 87–87

```
87 Вызывает check(iInstance < NumInstances)
87 Возвращает iVariable >= 0 ? FVector4f(ReadParticleVariableComponent<float>(iVariable, iInstance, 0), ReadParticleVariableComponent<float>(iVariable, iInstance, 1), ReadParticleVariableComponent<float>(iVariable, iInstance, 2), ReadParticleVariableComponent<float>(iVariable, iInstance, 3)) : DefaultValue
```

<a id="sym-367447"></a>

## NiagaraStateless::FParticleSimulationContext::ReadParticleVariable

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 88 · function

```
FQuat4f NiagaraStateless::FParticleSimulationContext::ReadParticleVariable(int32 iVariable,uint32 iInstance,const FQuat4f & DefaultValue) const
```

AST · строки 88–88

```
88 Вызывает check(iInstance < NumInstances)
88 Возвращает iVariable >= 0 ? FQuat4f(ReadParticleVariableComponent<float>(iVariable, iInstance, 0), ReadParticleVariableComponent<float>(iVariable, iInstance, 1), ReadParticleVariableComponent<float>(iVariable, iInstance, 2), ReadParticleVariableComponent<float>(iVariable, iInstance, 3)) : DefaultValue
```

<a id="sym-367448"></a>

## NiagaraStateless::FParticleSimulationContext::ReadParticleVariable

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 89 · function

```
FLinearColor NiagaraStateless::FParticleSimulationContext::ReadParticleVariable(int32 iVariable,uint32 iInstance,const FLinearColor & DefaultValue) const
```

AST · строки 89–89

```
89 Вызывает check(iInstance < NumInstances)
89 Возвращает iVariable >= 0 ? FLinearColor(ReadParticleVariableComponent<float>(iVariable, iInstance, 0), ReadParticleVariableComponent<float>(iVariable, iInstance, 1), ReadParticleVariableComponent<float>(iVariable, iInstance, 2), ReadParticleVariableComponent<float>(iVariable, iInstance, 3)) : DefaultValue
```

<a id="sym-367449"></a>

## NiagaraStateless::FParticleSimulationContext::WriteParticleVariableComponent

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 91 · function

```
void NiagaraStateless::FParticleSimulationContext::WriteParticleVariableComponent(int32 iVariable,int32 iInstance,int32 iComponent,float Value) const
```

AST · строки 91–91

```
91 Записывает в *reinterpret_cast<float*>(VariableComponents[iVariable] + (BufferStride * iComponent) + (iInstance * sizeof(float))) значение Value
```

<a id="sym-367450"></a>

## NiagaraStateless::FParticleSimulationContext::WriteParticleVariableComponent

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 92 · function

```
void NiagaraStateless::FParticleSimulationContext::WriteParticleVariableComponent(int32 iVariable,int32 iInstance,int32 iComponent,int32 Value) const
```

AST · строки 92–92

```
92 Записывает в *reinterpret_cast<int32*>(VariableComponents[iVariable] + (BufferStride * iComponent) + (iInstance * sizeof(float))) значение Value
```

<a id="sym-367451"></a>

## NiagaraStateless::FParticleSimulationContext::WriteParticleVariable

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 93 · function

```
void NiagaraStateless::FParticleSimulationContext::WriteParticleVariable(int32 iVariable,uint32 iInstance,int32 Value) const
```

AST · строки 93–93

```
93 Вызывает check(iInstance < NumInstances)
93 Если (iVariable >= 0 )
93   Вызывает WriteParticleVariableComponent(iVariable, iInstance, 0, Value)
```

<a id="sym-367452"></a>

## NiagaraStateless::FParticleSimulationContext::WriteParticleVariable

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 94 · function

```
void NiagaraStateless::FParticleSimulationContext::WriteParticleVariable(int32 iVariable,uint32 iInstance,float Value) const
```

AST · строки 94–94

```
94 Вызывает check(iInstance < NumInstances)
94 Если (iVariable >= 0 )
94   Вызывает WriteParticleVariableComponent(iVariable, iInstance, 0, Value)
```

<a id="sym-367453"></a>

## NiagaraStateless::FParticleSimulationContext::WriteParticleVariable

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 95 · function

```
void NiagaraStateless::FParticleSimulationContext::WriteParticleVariable(int32 iVariable,uint32 iInstance,const FVector2f & Value) const
```

AST · строки 95–95

```
95 Вызывает check(iInstance < NumInstances)
95 Если (iVariable >= 0 )
95   Вызывает WriteParticleVariableComponent(iVariable, iInstance, 0, Value.X)
95   Вызывает WriteParticleVariableComponent(iVariable, iInstance, 1, Value.Y)
```

<a id="sym-367454"></a>

## NiagaraStateless::FParticleSimulationContext::WriteParticleVariable

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 96 · function

```
void NiagaraStateless::FParticleSimulationContext::WriteParticleVariable(int32 iVariable,uint32 iInstance,const FVector3f & Value) const
```

AST · строки 96–96

```
96 Вызывает check(iInstance < NumInstances)
96 Если (iVariable >= 0 )
96   Вызывает WriteParticleVariableComponent(iVariable, iInstance, 0, Value.X)
96   Вызывает WriteParticleVariableComponent(iVariable, iInstance, 1, Value.Y)
96   Вызывает WriteParticleVariableComponent(iVariable, iInstance, 2, Value.Z)
```

<a id="sym-367455"></a>

## NiagaraStateless::FParticleSimulationContext::WriteParticleVariable

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 97 · function

```
void NiagaraStateless::FParticleSimulationContext::WriteParticleVariable(int32 iVariable,uint32 iInstance,const FVector4f & Value) const
```

AST · строки 97–97

```
97 Вызывает check(iInstance < NumInstances)
97 Если (iVariable >= 0)
97   Вызывает WriteParticleVariableComponent(iVariable, iInstance, 0, Value.X)
97   Вызывает WriteParticleVariableComponent(iVariable, iInstance, 1, Value.Y)
97   Вызывает WriteParticleVariableComponent(iVariable, iInstance, 2, Value.Z)
97   Вызывает WriteParticleVariableComponent(iVariable, iInstance, 3, Value.W)
```

<a id="sym-367456"></a>

## NiagaraStateless::FParticleSimulationContext::WriteParticleVariable

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 98 · function

```
void NiagaraStateless::FParticleSimulationContext::WriteParticleVariable(int32 iVariable,uint32 iInstance,const FQuat4f & Value) const
```

AST · строки 98–98

```
98 Вызывает check(iInstance < NumInstances)
98 Если (iVariable >= 0)
98   Вызывает WriteParticleVariableComponent(iVariable, iInstance, 0, Value.X)
98   Вызывает WriteParticleVariableComponent(iVariable, iInstance, 1, Value.Y)
98   Вызывает WriteParticleVariableComponent(iVariable, iInstance, 2, Value.Z)
98   Вызывает WriteParticleVariableComponent(iVariable, iInstance, 3, Value.W)
```

<a id="sym-367457"></a>

## NiagaraStateless::FParticleSimulationContext::WriteParticleVariable

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 99 · function

```
void NiagaraStateless::FParticleSimulationContext::WriteParticleVariable(int32 iVariable,uint32 iInstance,const FLinearColor & Value) const
```

AST · строки 99–99

```
99 Вызывает check(iInstance < NumInstances)
99 Если (iVariable >= 0 )
99   Вызывает WriteParticleVariableComponent(iVariable, iInstance, 0, Value.R)
99   Вызывает WriteParticleVariableComponent(iVariable, iInstance, 1, Value.G)
99   Вызывает WriteParticleVariableComponent(iVariable, iInstance, 2, Value.B)
99   Вызывает WriteParticleVariableComponent(iVariable, iInstance, 3, Value.A)
```

<a id="sym-367458"></a>

## NiagaraStateless::FParticleSimulationContext::GetParameterBufferValue

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 102 · function

```
TType NiagaraStateless::FParticleSimulationContext::GetParameterBufferValue(int32 Offset,int32 Element) const
```

AST · строки 102–107

```
104 Объявляет — TType Value;
105 Вызывает FMemory::Memcpy(&Value, &DynamicBufferData[(Offset * 4) + (Element * sizeof(TType))], sizeof(TType))
106 Возвращает Value
```

<a id="sym-367459"></a>

## NiagaraStateless::FParticleSimulationContext::GetParameterBufferInt

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 109 · function

```
int32 NiagaraStateless::FParticleSimulationContext::GetParameterBufferInt(int32 Offset,int32 Element) const
```

AST · строки 109–109

```
109 Возвращает GetParameterBufferValue<int32>(Offset, Element)
```

<a id="sym-367460"></a>

## NiagaraStateless::FParticleSimulationContext::GetParameterBufferFloat

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 112 · function

```
TType NiagaraStateless::FParticleSimulationContext::GetParameterBufferFloat(int32 Offset,int32 Element) const
```

AST · строки 112–112

```
112 Возвращает GetParameterBufferValue<TType>(Offset, Element)
```

<a id="sym-367461"></a>

## NiagaraStateless::FParticleSimulationContext::GetParameterBufferFloatDefaulted

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 114 · function

```
TType NiagaraStateless::FParticleSimulationContext::GetParameterBufferFloatDefaulted(int32 Offset,const TType & DefaultValue) const
```

AST · строки 114–114

```
114 Возвращает Offset >= 0 ? GetParameterBufferValue<TType>(Offset, 0) : DefaultValue
```

<a id="sym-367462"></a>

## NiagaraStateless::FParticleSimulationContext::GetStaticFloat

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 117 · prototype

```
TType NiagaraStateless::FParticleSimulationContext::GetStaticFloat(uint32 Offset,uint32 Element) const
```

Реализация для этой записи пока не установлена.

<a id="sym-367463"></a>

## NiagaraStateless::FParticleSimulationContext::GetStaticFloat

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 118 · function

```
float NiagaraStateless::FParticleSimulationContext::GetStaticFloat(uint32 Offset,uint32 Element) const
```

AST · строки 118–118

```
118 Возвращает StaticFloatData[Offset + Element]
```

<a id="sym-367464"></a>

## NiagaraStateless::FParticleSimulationContext::GetStaticFloat

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 119 · function

```
FVector2f NiagaraStateless::FParticleSimulationContext::GetStaticFloat(uint32 Offset,uint32 Element) const
```

AST · строки 119–119

```
119 Обновляет Offset операцией += с Element * 2
119 Возвращает FVector2f(StaticFloatData[Offset], StaticFloatData[Offset + 1])
```

<a id="sym-367465"></a>

## NiagaraStateless::FParticleSimulationContext::GetStaticFloat

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 120 · function

```
FVector3f NiagaraStateless::FParticleSimulationContext::GetStaticFloat(uint32 Offset,uint32 Element) const
```

AST · строки 120–120

```
120 Обновляет Offset операцией += с Element * 3
120 Возвращает FVector3f(StaticFloatData[Offset], StaticFloatData[Offset + 1], StaticFloatData[Offset + 2])
```

<a id="sym-367466"></a>

## NiagaraStateless::FParticleSimulationContext::GetStaticFloat

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 121 · function

```
FVector4f NiagaraStateless::FParticleSimulationContext::GetStaticFloat(uint32 Offset,uint32 Element) const
```

AST · строки 121–121

```
121 Обновляет Offset операцией += с Element * 4
121 Возвращает FVector4f(StaticFloatData[Offset], StaticFloatData[Offset + 1], StaticFloatData[Offset + 2], StaticFloatData[Offset + 3])
```

<a id="sym-367467"></a>

## NiagaraStateless::FParticleSimulationContext::GetStaticFloat

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 122 · function

```
FLinearColor NiagaraStateless::FParticleSimulationContext::GetStaticFloat(uint32 Offset,uint32 Element) const
```

AST · строки 122–122

```
122 Обновляет Offset операцией += с Element * 4
122 Возвращает FLinearColor(StaticFloatData[Offset], StaticFloatData[Offset + 1], StaticFloatData[Offset + 2], StaticFloatData[Offset + 3])
```

<a id="sym-367468"></a>

## NiagaraStateless::FParticleSimulationContext::Lerp

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 124 · function

```
float NiagaraStateless::FParticleSimulationContext::Lerp(const float & Lhs,const float & Rhs,const float & U,bool bUniform) const
```

Возвращает результат FMath::Lerp с аргументами Lhs, Rhs, U. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает FMath::Lerp(Lhs, Rhs, U)
```

<a id="sym-367469"></a>

## NiagaraStateless::FParticleSimulationContext::Lerp

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 125 · function

```
FVector2f NiagaraStateless::FParticleSimulationContext::Lerp(const FVector2f & Lhs,const FVector2f & Rhs,const FVector2f & U,bool bUniform) const
```

AST · строки 125–125

```
125 Возвращает FMath::Lerp(Lhs, Rhs, bUniform ? FVector2f(U.X, U.X) : U)
```

<a id="sym-367470"></a>

## NiagaraStateless::FParticleSimulationContext::Lerp

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 126 · function

```
FVector3f NiagaraStateless::FParticleSimulationContext::Lerp(const FVector3f & Lhs,const FVector3f & Rhs,const FVector3f & U,bool bUniform) const
```

AST · строки 126–126

```
126 Возвращает FMath::Lerp(Lhs, Rhs, bUniform ? FVector3f(U.X, U.X, U.X) : U)
```

<a id="sym-367471"></a>

## NiagaraStateless::FParticleSimulationContext::Lerp

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 127 · function

```
FVector4f NiagaraStateless::FParticleSimulationContext::Lerp(const FVector4f & Lhs,const FVector4f & Rhs,const FVector4f & U,bool bUniform) const
```

AST · строки 127–127

```
127 Возвращает FMath::Lerp(Lhs, Rhs, bUniform ? FVector4f(U.X, U.X, U.X, U.X) : U)
```

<a id="sym-367472"></a>

## NiagaraStateless::FParticleSimulationContext::SampleCurve

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 130 · function

```
TType NiagaraStateless::FParticleSimulationContext::SampleCurve(const FNiagaraStatelessBuiltDistributionType & Distribution,float Time) const
```

AST · строки 130–139

```
132 Объявляет — const uint32 DataOffset = FNiagaraStatelessBuiltDistribution::GetBufferOffset(Distribution);
133 Объявляет — uint32 IndexA, IndexB;
134 Объявляет — float Interp;
135 Вызывает FNiagaraStatelessBuiltDistribution::ConvertTimeToLookup(Distribution, Time, IndexA, IndexB, Interp)
136 Объявляет — const TType Value0 = GetStaticFloat<TType>(DataOffset, IndexA);
137 Объявляет — const TType Value1 = GetStaticFloat<TType>(DataOffset, IndexB);
138 Возвращает FMath::Lerp(Value0, Value1, Interp)
```

<a id="sym-367473"></a>

## NiagaraStateless::FParticleSimulationContext::GetDistributionTableValues

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 143 · function

```
void NiagaraStateless::FParticleSimulationContext::GetDistributionTableValues(FNiagaraStatelessBuiltDistributionTypeIn BuiltDistribution,uint32 IndexA,uint32 IndexB,TType & OutValueA,TType & OutValueB) const
```

AST · строки 143–156

```
145 Объявляет — const uint32 BaseOffset = FNiagaraStatelessBuiltDistribution::GetBufferOffset(BuiltDistribution);
146 Если (FNiagaraStatelessBuiltDistribution::IsBufferReadModeStatic(BuiltDistribution))
148   Записывает в OutValueA значение GetStaticFloat<TType>(BaseOffset, IndexA)
149   Записывает в OutValueB значение GetStaticFloat<TType>(BaseOffset, IndexB)
151 Иначе
153   Записывает в OutValueA значение GetParameterBufferFloat<TType>(BaseOffset, IndexA)
154   Записывает в OutValueB значение GetParameterBufferFloat<TType>(BaseOffset, IndexB)
```

<a id="sym-367474"></a>

## NiagaraStateless::FParticleSimulationContext::GetDistributionRandomValue

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 159 · function

```
TType NiagaraStateless::FParticleSimulationContext::GetDistributionRandomValue(FNiagaraStatelessBuiltDistributionTypeIn BuiltDistribution,uint32 iInstance,uint32 RandomSeedOffset) const
```

AST · строки 159–179

```
161 Объявляет — const float Random = RandomFloat(iInstance, RandomSeedOffset);
163 Объявляет — uint32 Indicies[2];
164 Объявляет — float Interp;
165 Вызывает FNiagaraStatelessBuiltDistribution::ConvertRandomToLookup(BuiltDistribution, Random, Indicies[0], Indicies[1], Interp)
167 Объявляет — TType Values[2];
168 Вызывает GetDistributionTableValues(BuiltDistribution, Indicies[0], Indicies[1], Values[0], Values[1])
170 Если (FNiagaraStatelessBuiltDistribution::IsInterpolationModeLinear(BuiltDistribution))
172   Объявляет — const bool bUniformRandom = FNiagaraStatelessBuiltDistribution::IsUniformRandomEnabled(BuiltDistribution);
173   Возвращает Lerp(Values[0], Values[1], TRandomFloat<TType>(iInstance, RandomSeedOffset), bUniformRandom)
175 Иначе
177   Возвращает Values[0]
```

<a id="sym-367475"></a>

## NiagaraStateless::FParticleSimulationContext::GetDistributionTimeValue

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 182 · function

```
TType NiagaraStateless::FParticleSimulationContext::GetDistributionTimeValue(FNiagaraStatelessBuiltDistributionTypeIn BuiltDistribution,float Time) const
```

AST · строки 182–192

```
184 Объявляет — uint32 Indicies[2];
185 Объявляет — float Interp;
186 Вызывает FNiagaraStatelessBuiltDistribution::ConvertTimeToLookup(BuiltDistribution, Time, Indicies[0], Indicies[1], Interp)
188 Объявляет — TType Values[2];
189 Вызывает GetDistributionTableValues(BuiltDistribution, Indicies[0], Indicies[1], Values[0], Values[1])
191 Возвращает FMath::Lerp(Values[0], Values[1], Interp)
```

<a id="sym-367476"></a>

## NiagaraStateless::FParticleSimulationContext::SampleDistributionValue

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 196 · function

```
TType NiagaraStateless::FParticleSimulationContext::SampleDistributionValue(FNiagaraStatelessBuiltDistributionTypeIn BuiltDistribution,uint32 iInstance,uint32 RandomSeedOffset,float Time) const
```

AST · строки 196–206

```
198 Если (FNiagaraStatelessBuiltDistribution::IsLookupValueModeRandom(BuiltDistribution))
200   Возвращает GetDistributionRandomValue<TType>(BuiltDistribution, iInstance, RandomSeedOffset)
202 Иначе
204   Возвращает GetDistributionTimeValue<TType>(BuiltDistribution, Time)
```

<a id="sym-367477"></a>

## NiagaraStateless::FParticleSimulationContext::SampleDistributionValues

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 209 · function

```
void NiagaraStateless::FParticleSimulationContext::SampleDistributionValues(FNiagaraStatelessBuiltDistributionTypeIn BuiltDistribution,uint32 iInstance,uint32 RandomSeedOffset,float TimeA,float TimeB,TType & OutValueA,TType & OutValueB) const
```

AST · строки 209–221

```
211 Если (FNiagaraStatelessBuiltDistribution::IsLookupValueModeRandom(BuiltDistribution))
213   Записывает в OutValueA значение GetDistributionRandomValue<TType>(BuiltDistribution, iInstance, RandomSeedOffset)
214   Записывает в OutValueB значение OutValueA
216 Иначе
218   Записывает в OutValueA значение GetDistributionTimeValue<TType>(BuiltDistribution, TimeA)
219   Записывает в OutValueB значение GetDistributionTimeValue<TType>(BuiltDistribution, TimeB)
```

<a id="sym-367478"></a>

## NiagaraStateless::FParticleSimulationContext::TRandomFloat

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 224 · prototype

```
TType NiagaraStateless::FParticleSimulationContext::TRandomFloat(uint32 iInstance,uint32 RandomSeedOffset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-367479"></a>

## NiagaraStateless::FParticleSimulationContext::TRandomFloat

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 225 · function

```
float NiagaraStateless::FParticleSimulationContext::TRandomFloat(uint32 iInstance,uint32 RandomSeedOffset) const
```

Возвращает результат RandomFloat с аргументами iInstance, RandomSeedOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–225

```
225 Возвращает RandomFloat(iInstance, RandomSeedOffset)
```

<a id="sym-367480"></a>

## NiagaraStateless::FParticleSimulationContext::TRandomFloat

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 226 · function

```
FVector2f NiagaraStateless::FParticleSimulationContext::TRandomFloat(uint32 iInstance,uint32 RandomSeedOffset) const
```

Возвращает результат RandomFloat2 с аргументами iInstance, RandomSeedOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–226

```
226 Возвращает RandomFloat2(iInstance, RandomSeedOffset)
```

<a id="sym-367481"></a>

## NiagaraStateless::FParticleSimulationContext::TRandomFloat

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 227 · function

```
FVector3f NiagaraStateless::FParticleSimulationContext::TRandomFloat(uint32 iInstance,uint32 RandomSeedOffset) const
```

Возвращает результат RandomFloat3 с аргументами iInstance, RandomSeedOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–227

```
227 Возвращает RandomFloat3(iInstance, RandomSeedOffset)
```

<a id="sym-367482"></a>

## NiagaraStateless::FParticleSimulationContext::TRandomFloat

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 228 · function

```
FVector4f NiagaraStateless::FParticleSimulationContext::TRandomFloat(uint32 iInstance,uint32 RandomSeedOffset) const
```

Возвращает результат RandomFloat4 с аргументами iInstance, RandomSeedOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–228

```
228 Возвращает RandomFloat4(iInstance, RandomSeedOffset)
```

<a id="sym-367483"></a>

## NiagaraStateless::FParticleSimulationContext::TRandomFloat

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 229 · function

```
FLinearColor NiagaraStateless::FParticleSimulationContext::TRandomFloat(uint32 iInstance,uint32 RandomSeedOffset) const
```

AST · строки 229–229

```
229 Возвращает FLinearColor(RandomFloat4(iInstance, RandomSeedOffset))
```

<a id="sym-367484"></a>

## NiagaraStateless::FParticleSimulationContext::RandomUInt

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 231 · prototype

```
uint32 NiagaraStateless::FParticleSimulationContext::RandomUInt(uint32 iInstance,uint32 RandomSeedOffset) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376357)

<a id="sym-367485"></a>

## NiagaraStateless::FParticleSimulationContext::RandomUInt2

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 232 · prototype

```
FUintVector2 NiagaraStateless::FParticleSimulationContext::RandomUInt2(uint32 iInstance,uint32 RandomSeedOffset) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376358)

<a id="sym-367486"></a>

## NiagaraStateless::FParticleSimulationContext::RandomUInt3

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 233 · prototype

```
FUintVector3 NiagaraStateless::FParticleSimulationContext::RandomUInt3(uint32 iInstance,uint32 RandomSeedOffset) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376359)

<a id="sym-367487"></a>

## NiagaraStateless::FParticleSimulationContext::RandomUInt4

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 234 · prototype

```
FUintVector4 NiagaraStateless::FParticleSimulationContext::RandomUInt4(uint32 iInstance,uint32 RandomSeedOffset) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376360)

<a id="sym-367488"></a>

## NiagaraStateless::FParticleSimulationContext::RandomFloat

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 236 · prototype

```
float NiagaraStateless::FParticleSimulationContext::RandomFloat(uint32 iInstance,uint32 RandomSeedOffset) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376361)

<a id="sym-367489"></a>

## NiagaraStateless::FParticleSimulationContext::RandomFloat2

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 237 · prototype

```
FVector2f NiagaraStateless::FParticleSimulationContext::RandomFloat2(uint32 iInstance,uint32 RandomSeedOffset) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376362)

<a id="sym-367490"></a>

## NiagaraStateless::FParticleSimulationContext::RandomFloat3

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 238 · prototype

```
FVector3f NiagaraStateless::FParticleSimulationContext::RandomFloat3(uint32 iInstance,uint32 RandomSeedOffset) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376363)

<a id="sym-367491"></a>

## NiagaraStateless::FParticleSimulationContext::RandomFloat4

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 239 · prototype

```
FVector4f NiagaraStateless::FParticleSimulationContext::RandomFloat4(uint32 iInstance,uint32 RandomSeedOffset) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376364)

<a id="sym-367492"></a>

## NiagaraStateless::FParticleSimulationContext::RandomScaleBiasFloat

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 241 · function

```
float NiagaraStateless::FParticleSimulationContext::RandomScaleBiasFloat(uint32 iInstance,uint32 RandomSeedOffset,const float Scale,const float Bias) const
```

AST · строки 241–241

```
241 Возвращает Bias + (RandomFloat(iInstance, RandomSeedOffset) * Scale)
```

<a id="sym-367493"></a>

## NiagaraStateless::FParticleSimulationContext::RandomScaleBiasFloat

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 242 · function

```
FVector2f NiagaraStateless::FParticleSimulationContext::RandomScaleBiasFloat(uint32 iInstance,uint32 RandomSeedOffset,const FVector2f & Scale,const FVector2f & Bias) const
```

AST · строки 242–242

```
242 Возвращает Bias + (RandomFloat2(iInstance, RandomSeedOffset) * Scale)
```

<a id="sym-367494"></a>

## NiagaraStateless::FParticleSimulationContext::RandomScaleBiasFloat

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 243 · function

```
FVector3f NiagaraStateless::FParticleSimulationContext::RandomScaleBiasFloat(uint32 iInstance,uint32 RandomSeedOffset,const FVector3f & Scale,const FVector3f & Bias) const
```

AST · строки 243–243

```
243 Возвращает Bias + (RandomFloat3(iInstance, RandomSeedOffset) * Scale)
```

<a id="sym-367495"></a>

## NiagaraStateless::FParticleSimulationContext::RandomScaleBiasFloat

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 244 · function

```
FVector4f NiagaraStateless::FParticleSimulationContext::RandomScaleBiasFloat(uint32 iInstance,uint32 RandomSeedOffset,const FVector4f & Scale,const FVector4f & Bias) const
```

AST · строки 244–244

```
244 Возвращает Bias + (RandomFloat4(iInstance, RandomSeedOffset) * Scale)
```

<a id="sym-367496"></a>

## NiagaraStateless::FParticleSimulationContext::RandomScaleBiasFloat

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 245 · function

```
FLinearColor NiagaraStateless::FParticleSimulationContext::RandomScaleBiasFloat(uint32 iInstance,uint32 RandomSeedOffset,const FLinearColor & Scale,const FLinearColor & Bias) const
```

AST · строки 245–245

```
245 Возвращает Bias + (RandomFloat4(iInstance, RandomSeedOffset) * Scale)
```

<a id="sym-367497"></a>

## NiagaraStateless::FParticleSimulationContext::RandomScaleBiasFloat

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 247 · function

```
float NiagaraStateless::FParticleSimulationContext::RandomScaleBiasFloat(uint32 iInstance,uint32 RandomSeedOffset,const float Scale,const float Bias,bool bUniform) const
```

Возвращает результат RandomScaleBiasFloat с аргументами iInstance, RandomSeedOffset, Scale, Bias. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–247

```
247 Возвращает RandomScaleBiasFloat(iInstance, RandomSeedOffset, Scale, Bias)
```

<a id="sym-367498"></a>

## NiagaraStateless::FParticleSimulationContext::RandomScaleBiasFloat

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 248 · function

```
FVector2f NiagaraStateless::FParticleSimulationContext::RandomScaleBiasFloat(uint32 iInstance,uint32 RandomSeedOffset,const FVector2f & Scale,const FVector2f & Bias,bool bUniform) const
```

AST · строки 248–248

```
248 Объявляет — const FVector2f Random = RandomScaleBiasFloat(iInstance, RandomSeedOffset, Scale, Bias);
248 Возвращает bUniform ? FVector2f(Random.X, Random.X) : Random
```

<a id="sym-367499"></a>

## NiagaraStateless::FParticleSimulationContext::RandomScaleBiasFloat

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 249 · function

```
FVector3f NiagaraStateless::FParticleSimulationContext::RandomScaleBiasFloat(uint32 iInstance,uint32 RandomSeedOffset,const FVector3f & Scale,const FVector3f & Bias,bool bUniform) const
```

AST · строки 249–249

```
249 Объявляет — const FVector3f Random = RandomScaleBiasFloat(iInstance, RandomSeedOffset, Scale, Bias);
249 Возвращает bUniform ? FVector3f(Random.X, Random.X, Random.X) : Random
```

<a id="sym-367500"></a>

## NiagaraStateless::FParticleSimulationContext::RandomScaleBiasFloat

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 250 · function

```
FVector4f NiagaraStateless::FParticleSimulationContext::RandomScaleBiasFloat(uint32 iInstance,uint32 RandomSeedOffset,const FVector4f & Scale,const FVector4f & Bias,bool bUniform) const
```

AST · строки 250–250

```
250 Объявляет — const FVector4f Random = RandomScaleBiasFloat(iInstance, RandomSeedOffset, Scale, Bias);
250 Возвращает bUniform ? FVector4f(Random.X, Random.X, Random.X) : Random
```

<a id="sym-367501"></a>

## NiagaraStateless::FParticleSimulationContext::RandomScaleBiasFloat

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 251 · function

```
FLinearColor NiagaraStateless::FParticleSimulationContext::RandomScaleBiasFloat(uint32 iInstance,uint32 RandomSeedOffset,const FLinearColor & Scale,const FLinearColor & Bias,bool bUniform) const
```

AST · строки 251–251

```
251 Объявляет — const FLinearColor Random = RandomScaleBiasFloat(iInstance, RandomSeedOffset, Scale, Bias);
251 Возвращает bUniform ? FLinearColor(Random.R, Random.R, Random.R, Random.R) : Random
```

<a id="sym-367502"></a>

## NiagaraStateless::FParticleSimulationContext::RandomUnitFloat2

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 253 · function

```
FVector2f NiagaraStateless::FParticleSimulationContext::RandomUnitFloat2(uint32 iInstance,uint32 RandomSeedOffset) const
```

AST · строки 253–253

```
253 Возвращает SafeNormalize(RandomFloat2(iInstance, RandomSeedOffset) - 0.5f)
```

<a id="sym-367503"></a>

## NiagaraStateless::FParticleSimulationContext::RandomUnitFloat3

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 254 · function

```
FVector3f NiagaraStateless::FParticleSimulationContext::RandomUnitFloat3(uint32 iInstance,uint32 RandomSeedOffset) const
```

AST · строки 254–254

```
254 Возвращает SafeNormalize(RandomFloat3(iInstance, RandomSeedOffset) - 0.5f)
```

<a id="sym-367504"></a>

## NiagaraStateless::FParticleSimulationContext::SafeNormalize

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 256 · function

```
FVector2f NiagaraStateless::FParticleSimulationContext::SafeNormalize(const FVector2f & v,const FVector2f & Fallback)
```

AST · строки 256–256

```
256 Объявляет — const float l2 = v.SquaredLength();
256 Возвращает l2 < UE_KINDA_SMALL_NUMBER ? Fallback : v * (1.0f / FMath::Sqrt(l2))
```

<a id="sym-367505"></a>

## NiagaraStateless::FParticleSimulationContext::SafeNormalize

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 257 · function

```
FVector3f NiagaraStateless::FParticleSimulationContext::SafeNormalize(const FVector3f & v,const FVector3f & Fallback)
```

AST · строки 257–257

```
257 Объявляет — const float l2 = v.SquaredLength();
257 Возвращает l2 < UE_KINDA_SMALL_NUMBER ? Fallback : v * (1.0f / FMath::Sqrt(l2))
```

<a id="sym-367506"></a>

## NiagaraStateless::FParticleSimulationContext::SafeNormalize

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 258 · function

```
FVector2f NiagaraStateless::FParticleSimulationContext::SafeNormalize(const FVector2f & v)
```

AST · строки 258–258

```
258 Возвращает SafeNormalize(v, FVector2f(1.0f, 0.0f))
```

<a id="sym-367507"></a>

## NiagaraStateless::FParticleSimulationContext::SafeNormalize

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 259 · function

```
FVector3f NiagaraStateless::FParticleSimulationContext::SafeNormalize(const FVector3f & v)
```

AST · строки 259–259

```
259 Возвращает SafeNormalize(v, FVector3f(1.0f, 0.0f, 0.0f))
```

<a id="sym-367508"></a>

## NiagaraStateless::FParticleSimulationContext::SafeRcpSqrt

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 261 · function

```
float NiagaraStateless::FParticleSimulationContext::SafeRcpSqrt(const float v)
```

AST · строки 261–261

```
261 Возвращает v > UE_SMALL_NUMBER ? FMath::InvSqrt(v) : 0.0f
```

<a id="sym-367509"></a>

## NiagaraStateless::FParticleSimulationContext::SafeRcpSqrt

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 262 · function

```
FVector3f NiagaraStateless::FParticleSimulationContext::SafeRcpSqrt(const FVector3f & v)
```

AST · строки 262–262

```
262 Возвращает FVector3f(SafeRcpSqrt(v.X), SafeRcpSqrt(v.Y), SafeRcpSqrt(v.Z))
```

<a id="sym-367510"></a>

## NiagaraStateless::FParticleSimulationContext::ConvertRangeToScaleBias

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 264 · function

```
void NiagaraStateless::FParticleSimulationContext::ConvertRangeToScaleBias(const FNiagaraStatelessRangeInt & Range,int32 & OutScale,int32 & OutBias) const
```

AST · строки 264–264

```
264 Записывает в OutScale значение Range.ParameterOffset == INDEX_NONE ? Range.GetScale() : 0
264 Записывает в OutBias значение Range.ParameterOffset == INDEX_NONE ? Range.Min : GetParameterBufferValue<int32>(Range.ParameterOffset, 0)
```

<a id="sym-367511"></a>

## NiagaraStateless::FParticleSimulationContext::ConvertRangeToScaleBias

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 265 · function

```
void NiagaraStateless::FParticleSimulationContext::ConvertRangeToScaleBias(const FNiagaraStatelessRangeFloat & Range,float & OutScale,float & OutBias) const
```

AST · строки 265–265

```
265 Записывает в OutScale значение Range.ParameterOffset == INDEX_NONE ? Range.GetScale() : 0.0f
265 Записывает в OutBias значение Range.ParameterOffset == INDEX_NONE ? Range.Min : GetParameterBufferValue<float>(Range.ParameterOffset, 0)
```

<a id="sym-367512"></a>

## NiagaraStateless::FParticleSimulationContext::ConvertRangeToScaleBias

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 266 · function

```
void NiagaraStateless::FParticleSimulationContext::ConvertRangeToScaleBias(const FNiagaraStatelessRangeVector2 & Range,FVector2f & OutScale,FVector2f & OutBias) const
```

AST · строки 266–266

```
266 Записывает в OutScale значение Range.ParameterOffset == INDEX_NONE ? Range.GetScale() : FVector2f::ZeroVector
266 Записывает в OutBias значение Range.ParameterOffset == INDEX_NONE ? Range.Min : GetParameterBufferValue<FVector2f>(Range.ParameterOffset, 0)
```

<a id="sym-367513"></a>

## NiagaraStateless::FParticleSimulationContext::ConvertRangeToScaleBias

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 267 · function

```
void NiagaraStateless::FParticleSimulationContext::ConvertRangeToScaleBias(const FNiagaraStatelessRangeVector3 & Range,FVector3f & OutScale,FVector3f & OutBias) const
```

AST · строки 267–267

```
267 Записывает в OutScale значение Range.ParameterOffset == INDEX_NONE ? Range.GetScale() : FVector3f::ZeroVector
267 Записывает в OutBias значение Range.ParameterOffset == INDEX_NONE ? Range.Min : GetParameterBufferValue<FVector3f>(Range.ParameterOffset, 0)
```

<a id="sym-367514"></a>

## NiagaraStateless::FParticleSimulationContext::ConvertRangeToScaleBias

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 268 · function

```
void NiagaraStateless::FParticleSimulationContext::ConvertRangeToScaleBias(const FNiagaraStatelessRangeVector4 & Range,FVector4f & OutScale,FVector4f & OutBias) const
```

AST · строки 268–268

```
268 Записывает в OutScale значение Range.ParameterOffset == INDEX_NONE ? Range.GetScale() : FVector4f::Zero()
268 Записывает в OutBias значение Range.ParameterOffset == INDEX_NONE ? Range.Min : GetParameterBufferValue<FVector4f>(Range.ParameterOffset, 0)
```

<a id="sym-367515"></a>

## NiagaraStateless::FParticleSimulationContext::ConvertRangeToScaleBias

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 269 · function

```
void NiagaraStateless::FParticleSimulationContext::ConvertRangeToScaleBias(const FNiagaraStatelessRangeColor & Range,FLinearColor & OutScale,FLinearColor & OutBias) const
```

AST · строки 269–269

```
269 Записывает в OutScale значение Range.ParameterOffset == INDEX_NONE ? Range.GetScale() : FLinearColor(0.0f, 0.0f, 0.0f, 0.0f)
269 Записывает в OutBias значение Range.ParameterOffset == INDEX_NONE ? Range.Min : GetParameterBufferValue<FLinearColor>(Range.ParameterOffset, 0)
```

<a id="sym-367516"></a>

## NiagaraStateless::FParticleSimulationContext::ReadBuiltData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 272 · function

```
const T * NiagaraStateless::FParticleSimulationContext::ReadBuiltData() const
```

AST · строки 272–278

```
274 Объявляет — const int32 Offset = Align(BuiltDataOffset, alignof(T));
275 Записывает в BuiltDataOffset значение Offset + sizeof(T)
276 Вызывает check(BuiltDataOffset <= BuiltData.Num())
277 Возвращает reinterpret_cast<const T*>(BuiltData.GetData() + Offset)
```

<a id="sym-367517"></a>

## NiagaraStateless::FParticleSimulationContext::ReadParameterNestedStruct

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 281 · function

```
const T * NiagaraStateless::FParticleSimulationContext::ReadParameterNestedStruct() const
```

AST · строки 281–286

```
283 Объявляет — const uint32 Offset = Align(ShaderParameterOffset, TShaderParameterStructTypeInfo<T>::Alignment);
284 Записывает в ShaderParameterOffset значение Offset + TShaderParameterStructTypeInfo<T>::GetStructMetadata()->GetSize()
285 Возвращает reinterpret_cast<const T*>(ShaderParametersData + Offset)
```

<a id="sym-367518"></a>

## NiagaraStateless::FParticleSimulationContext::ReadSharedBuiltData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 289 · function

```
const T * NiagaraStateless::FParticleSimulationContext::ReadSharedBuiltData() const
```

AST · строки 289–300

```
291 Объявляет — const FName DataName = T::GetName();
292 Перебор — for (const TPair<FName, uint32>& Pair : SharedBuiltDataOffsets)
294   Если (Pair.Key == DataName)
296     Возвращает reinterpret_cast<const T*>(SharedBuiltData.GetData() + Pair.Value)
299 Возвращает nullptr
```

<a id="sym-367519"></a>

## NiagaraStateless::FParticleSimulationContext::RotatorToQuat

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimContext.h, строка 302 · function

```
FQuat4f NiagaraStateless::FParticleSimulationContext::RotatorToQuat(FVector3f Rotator)
```

AST · строки 302–319

```
304 Записывает в Rotator.X значение FMath::Fractional(Rotator.X) * UE_PI
305 Записывает в Rotator.Y значение FMath::Fractional(Rotator.Y) * UE_PI
306 Записывает в Rotator.Z значение FMath::Fractional(Rotator.Z) * UE_PI
308 Объявляет — float SP, CP, SY, CY, SR, CR;
309 Вызывает FMath::SinCos(&SR, &CR, Rotator.X)
310 Вызывает FMath::SinCos(&SP, &CP, Rotator.Y)
311 Вызывает FMath::SinCos(&SY, &CY, Rotator.Z)
313 Возвращает FQuat4f( CR * SP * SY - SR * CP * CY, -CR * SP * CY - SR * CP * SY, CR * CP * SY - SR * SP * CY, CR * CP * CY + SR * SP * SY )
```

<a id="sym-367520"></a>

## NiagaraStateless::FParticleSimulationExecData::FCallback::FCallback

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimExecData.h, строка 18 · prototype

```
NiagaraStateless::FParticleSimulationExecData::FCallback::FCallback()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-367521"></a>

## NiagaraStateless::FParticleSimulationExecData::FCallback::FCallback

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimExecData.h, строка 19 · function

```
NiagaraStateless::FParticleSimulationExecData::FCallback::FCallback(TFunction<void (const FParticleSimulationContext &)> InFunc,int32 InBuiltDataOffset,int32 InShaderParameterOffset,uint32 InRandomSeedOffset)
```

AST · строки 19–25

```
20 Инициализирует — : Function(MoveTemp(InFunc)) , BuiltDataOffset(InBuiltDataOffset) , ShaderParameterOffset(InShaderParameterOffset) , RandomSeedOffset(InRandomSeedOffset)
24 Пустое тело функции.
```

<a id="sym-367522"></a>

## NiagaraStateless::FParticleSimulationExecData::FVariableOffset::IsFloat

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimExecData.h, строка 35 · function

```
const bool NiagaraStateless::FParticleSimulationExecData::FVariableOffset::IsFloat() const
```

Результат определяет оператор == для левого операнда Type и правого операнда 0.

AST · строки 35–35

```
35 Возвращает Type == 0
```

<a id="sym-367523"></a>

## NiagaraStateless::FParticleSimulationExecData::FVariableOffset::IsInt32

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimExecData.h, строка 36 · function

```
const bool NiagaraStateless::FParticleSimulationExecData::FVariableOffset::IsInt32() const
```

Результат определяет оператор == для левого операнда Type и правого операнда 1.

AST · строки 36–36

```
36 Возвращает Type == 1
```

<a id="sym-367524"></a>

## NiagaraStateless::FParticleSimulationExecData::FVariableOffset::GetOffset

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimExecData.h, строка 37 · function

```
const uint32 NiagaraStateless::FParticleSimulationExecData::FVariableOffset::GetOffset() const
```

AST · строки 37–37

```
37 Возвращает Offset
```

<a id="sym-367525"></a>

## NiagaraStateless::FParticleSimulationExecData::FVariableOffset::GetNum

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimExecData.h, строка 38 · function

```
const uint32 NiagaraStateless::FParticleSimulationExecData::FVariableOffset::GetNum() const
```

AST · строки 38–38

```
38 Возвращает Num
```

<a id="sym-367526"></a>

## NiagaraStateless::FParticleSimulationExecData::FRequiredComponentOffset::IsTransient

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimExecData.h, строка 47 · function

```
const bool NiagaraStateless::FParticleSimulationExecData::FRequiredComponentOffset::IsTransient() const
```

Результат определяет оператор != для левого операнда bTransient и правого операнда 0.

AST · строки 47–47

```
47 Возвращает bTransient != 0
```

<a id="sym-367527"></a>

## NiagaraStateless::FParticleSimulationExecData::FRequiredComponentOffset::GetOffset

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimExecData.h, строка 48 · function

```
const uint32 NiagaraStateless::FParticleSimulationExecData::FRequiredComponentOffset::GetOffset() const
```

AST · строки 48–48

```
48 Возвращает Offset
```

<a id="sym-367528"></a>

## NiagaraStateless::FParticleSimulationExecData::FParticleSimulationExecData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessParticleSimExecData.h, строка 54 · prototype

```
NiagaraStateless::FParticleSimulationExecData::FParticleSimulationExecData(const FNiagaraDataSetCompiledData & ParticleDataSetCompiledData)
```

[Разбор связанной реализации](symbols-0377.md#sym-376365)

<a id="sym-367529"></a>

## FNiagaraStatelessSetShaderParameterContext::UE_NONCOPYABLE

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessSetShaderParameterContext.h, строка 12 · prototype

```
FNiagaraStatelessSetShaderParameterContext::UE_NONCOPYABLE(FNiagaraStatelessSetShaderParameterContext)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-367530"></a>

## FNiagaraStatelessSetShaderParameterContext::FNiagaraStatelessSetShaderParameterContext

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessSetShaderParameterContext.h, строка 14 · prototype

```
FNiagaraStatelessSetShaderParameterContext::FNiagaraStatelessSetShaderParameterContext(const FNiagaraStatelessSpaceTransforms & InSpaceTransforms,TConstArrayView<uint8> InRendererParameterData,TConstArrayView<uint8> InBuiltData,TConstArrayView<uint8> InSharedBuiltData,TConstArrayView<TPair<FName,uint32>> InSharedBuiltDataOffsets,const FShaderParametersMetadata * InShaderParametersMetadata,uint8 * InShaderParameters)
```

[Разбор связанной реализации](symbols-0377.md#sym-376366)

<a id="sym-367531"></a>

## FNiagaraStatelessSetShaderParameterContext::GetSpaceTransforms

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessSetShaderParameterContext.h, строка 16 · function

```
const FNiagaraStatelessSpaceTransforms & FNiagaraStatelessSetShaderParameterContext::GetSpaceTransforms() const
```

Границы Ctags · строки 16–16

```
16 Возвращает SpaceTransforms
```

<a id="sym-367532"></a>

## FNiagaraStatelessSetShaderParameterContext::GetParameterNestedStruct

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessSetShaderParameterContext.h, строка 19 · function

```
T * FNiagaraStatelessSetShaderParameterContext::GetParameterNestedStruct() const
```

AST · строки 19–27

```
21 Объявляет — const uint32 StructOffset = Align(ParameterOffset, TShaderParameterStructTypeInfo<T>::Alignment);
22 Ветка препроцессора — #if DO_CHECK
23   Вызывает ValidateIncludeStructType(StructOffset, TShaderParameterStructTypeInfo<T>::GetStructMetadata())
25 Записывает в ParameterOffset значение StructOffset + TShaderParameterStructTypeInfo<T>::GetStructMetadata()->GetSize()
26 Возвращает reinterpret_cast<T*>(ShaderParametersBase + StructOffset)
```

<a id="sym-367533"></a>

## FNiagaraStatelessSetShaderParameterContext::ReadBuiltData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessSetShaderParameterContext.h, строка 30 · function

```
const T * FNiagaraStatelessSetShaderParameterContext::ReadBuiltData() const
```

AST · строки 30–36

```
32 Объявляет — const int32 Offset = Align(BuiltDataOffset, alignof(T));
33 Записывает в BuiltDataOffset значение Offset + sizeof(T)
34 Вызывает check(BuiltDataOffset <= BuiltData.Num())
35 Возвращает reinterpret_cast<const T*>(BuiltData.GetData() + Offset)
```

<a id="sym-367534"></a>

## FNiagaraStatelessSetShaderParameterContext::ReadSharedBuiltData

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessSetShaderParameterContext.h, строка 39 · function

```
const T * FNiagaraStatelessSetShaderParameterContext::ReadSharedBuiltData() const
```

AST · строки 39–50

```
41 Объявляет — const FName DataName = T::GetName();
42 Перебор — for (const TPair<FName, uint32>& Pair : SharedBuiltDataOffsets)
44   Если (Pair.Key == DataName)
46     Возвращает reinterpret_cast<const T*>(SharedBuiltData.GetData() + Pair.Value)
49 Возвращает nullptr
```

<a id="sym-367535"></a>

## FNiagaraStatelessSetShaderParameterContext::GetRendererParameterValue

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessSetShaderParameterContext.h, строка 53 · function

```
TValueType FNiagaraStatelessSetShaderParameterContext::GetRendererParameterValue(int32 Offset,const TValueType & DefaultValue) const
```

AST · строки 53–64

```
55 Если (Offset != INDEX_NONE)
57   Объявляет — TValueType Value;
58   Обновляет Offset операцией *= с sizeof(uint32)
59   Вызывает check(Offset >= 0 && Offset + sizeof(TValueType) <= RendererParameterData.Num())
60   Вызывает FMemory::Memcpy(&Value, RendererParameterData.GetData() + Offset, sizeof(TValueType))
61   Возвращает Value
63 Возвращает DefaultValue
```

<a id="sym-367536"></a>

## FNiagaraStatelessSetShaderParameterContext::ConvertRangeToScaleBias

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessSetShaderParameterContext.h, строка 67 · function

```
void FNiagaraStatelessSetShaderParameterContext::ConvertRangeToScaleBias(const FNiagaraStatelessRange<TValueType> & Range,TValueType & OutScale,TValueType & OutBias) const
```

AST · строки 67–71

```
69 Записывает в OutBias значение GetRendererParameterValue(Range.ParameterOffset, Range.Min)
70 Записывает в OutScale значение Range.ParameterOffset == INDEX_NONE ? Range.GetScale() : FNiagaraStatelessRangeDefaultValue<TValueType>::Zero()
```

<a id="sym-367537"></a>

## FNiagaraStatelessSetShaderParameterContext::ConvertRangeToValue

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessSetShaderParameterContext.h, строка 74 · function

```
TValueType FNiagaraStatelessSetShaderParameterContext::ConvertRangeToValue(const FNiagaraStatelessRange<TValueType> & Range) const
```

Возвращает результат GetRendererParameterValue с аргументами Range.ParameterOffset, Range.Min. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает GetRendererParameterValue(Range.ParameterOffset, Range.Min)
```

<a id="sym-367538"></a>

## FNiagaraStatelessSetShaderParameterContext::TransformVectorRangeToScaleBias

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessSetShaderParameterContext.h, строка 79 · prototype

```
void FNiagaraStatelessSetShaderParameterContext::TransformVectorRangeToScaleBias(const FNiagaraStatelessRangeVector3 & Range,ENiagaraCoordinateSpace SourceSpace,FVector3f & OutScale,FVector3f & OutBias) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376367)

<a id="sym-367539"></a>

## FNiagaraStatelessSetShaderParameterContext::TransformVectorNoScaleRangeToScaleBias

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessSetShaderParameterContext.h, строка 80 · prototype

```
void FNiagaraStatelessSetShaderParameterContext::TransformVectorNoScaleRangeToScaleBias(const FNiagaraStatelessRangeVector3 & Range,ENiagaraCoordinateSpace SourceSpace,FVector3f & OutScale,FVector3f & OutBias) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376368)

<a id="sym-367540"></a>

## FNiagaraStatelessSetShaderParameterContext::TransformPositionRangeToScaleBias

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessSetShaderParameterContext.h, строка 81 · prototype

```
void FNiagaraStatelessSetShaderParameterContext::TransformPositionRangeToScaleBias(const FNiagaraStatelessRangeVector3 & Range,ENiagaraCoordinateSpace SourceSpace,FVector3f & OutScale,FVector3f & OutBias) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376369)

<a id="sym-367541"></a>

## FNiagaraStatelessSetShaderParameterContext::TransformRotationRangeToScaleBias

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessSetShaderParameterContext.h, строка 82 · prototype

```
void FNiagaraStatelessSetShaderParameterContext::TransformRotationRangeToScaleBias(const FNiagaraStatelessRangeVector3 & Range,ENiagaraCoordinateSpace SourceSpace,FVector3f & OutScale,FVector3f & OutBias) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376370)

<a id="sym-367542"></a>

## FNiagaraStatelessSetShaderParameterContext::TransformPositionRangeToValue

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessSetShaderParameterContext.h, строка 83 · prototype

```
FVector3f FNiagaraStatelessSetShaderParameterContext::TransformPositionRangeToValue(const FNiagaraStatelessRangeVector3 & Range,ENiagaraCoordinateSpace SourceSpace) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376371)

<a id="sym-367543"></a>

## FNiagaraStatelessSetShaderParameterContext::ValidateIncludeStructType

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessSetShaderParameterContext.h, строка 87 · prototype

```
void FNiagaraStatelessSetShaderParameterContext::ValidateIncludeStructType(uint32 StructOffset,const FShaderParametersMetadata * StructMetaData) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376372)

<a id="sym-367544"></a>

## FNiagaraStatelessShaderParametersBuilder::FNiagaraStatelessShaderParametersBuilder

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessShaderParametersBuilder.h, строка 11 · function

```
FNiagaraStatelessShaderParametersBuilder::FNiagaraStatelessShaderParametersBuilder(FShaderParametersMetadataBuilder * OptionalMetadataBuilder=nullptr)
```

AST · строки 11–14

```
12 Инициализирует — : MetadataBuilder(OptionalMetadataBuilder)
13 Пустое тело функции.
```

<a id="sym-367545"></a>

## FNiagaraStatelessShaderParametersBuilder::GetParametersStructSize

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessShaderParametersBuilder.h, строка 17 · function

```
int32 FNiagaraStatelessShaderParametersBuilder::GetParametersStructSize() const
```

AST · строки 17–20

```
19 Возвращает ParameterOffset
```

<a id="sym-367546"></a>

## FNiagaraStatelessShaderParametersBuilder::AddParameterNestedStruct

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessShaderParametersBuilder.h, строка 24 · function

```
void FNiagaraStatelessShaderParametersBuilder::AddParameterNestedStruct()
```

AST · строки 24–34

```
26 Операция — using TParamTypeInfo = TShaderParameterStructTypeInfo<T>;
28 Объявляет — const int32 StructOffset = Align(ParameterOffset, TParamTypeInfo::Alignment);
29 Если (MetadataBuilder)
31   Вызывает MetadataBuilder->AddIncludedStruct(TParamTypeInfo::GetStructMetadata())
33 Записывает в ParameterOffset значение StructOffset + TParamTypeInfo::GetStructMetadata()->GetSize()
```

<a id="sym-367547"></a>

## FNiagaraStatelessSpawnInfo::IsValid

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/NiagaraStatelessSpawnInfo.h, строка 65 · prototype

```
bool FNiagaraStatelessSpawnInfo::IsValid(TOptional<float> LoopDuration) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376373)

<a id="sym-367548"></a>

## NDIRenderTargetSimCacheDataPrivate::CanConvertPixelFormat

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NDIRenderTargetSimCacheData.cpp, строка 16 · function

```
bool NDIRenderTargetSimCacheDataPrivate::CanConvertPixelFormat(EPixelFormat Format)
```

AST · строки 16–25

```
18 Выбор ветви — switch (Format)
20   Ветка PF_FloatRGBA
20     Возвращает true
21   Ветка PF_G16R16F
22   Ветка PF_G16R16F_FILTER
22     Возвращает true
23   Ветка default
23     Возвращает false
```

<a id="sym-367549"></a>

## NDIRenderTargetSimCacheDataPrivate::ConvertPixel

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NDIRenderTargetSimCacheData.cpp, строка 27 · function

```
FLinearColor NDIRenderTargetSimCacheDataPrivate::ConvertPixel(const uint8 * SourceData,EPixelFormat Format)
```

AST · строки 27–55

```
29 Объявляет — FLinearColor Color;
30 Выбор ветви — switch (Format)
32   Ветка PF_FloatRGBA
33     Записывает в Color.R значение *reinterpret_cast<const FFloat16*>(SourceData)
34     Записывает в Color.G значение *reinterpret_cast<const FFloat16*>(SourceData + 2)
35     Записывает в Color.B значение *reinterpret_cast<const FFloat16*>(SourceData + 4)
36     Записывает в Color.A значение *reinterpret_cast<const FFloat16*>(SourceData + 6)
37     Выходит из ближайшего цикла или switch — break;
39   Ветка PF_G16R16F
40   Ветка PF_G16R16F_FILTER
41     Записывает в Color.R значение *reinterpret_cast<const FFloat16*>(SourceData)
42     Записывает в Color.G значение *reinterpret_cast<const FFloat16*>(SourceData + 2)
43     Записывает в Color.B значение 0.0f
44     Записывает в Color.A значение 1.0f
45     Выходит из ближайшего цикла или switch — break;
47   Ветка default
48     Записывает в Color.R значение 0.0f
49     Записывает в Color.G значение 0.0f
50     Записывает в Color.B значение 0.0f
51     Записывает в Color.A значение 1.0f
52     Выходит из ближайшего цикла или switch — break;
54 Возвращает Color
```

<a id="sym-367550"></a>

## UNDIRenderTargetSimCacheData::BeginDestroy

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NDIRenderTargetSimCacheData.cpp, строка 59 · function

```
void UNDIRenderTargetSimCacheData::BeginDestroy()
```

AST · строки 59–65

```
61 Вызывает Super::BeginDestroy()
63 Вызывает ReleaseAllPixelData()
64 Вызывает Frames.Empty()
```

<a id="sym-367551"></a>

## UNDIRenderTargetSimCacheData::Serialize

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NDIRenderTargetSimCacheData.cpp, строка 67 · function

```
void UNDIRenderTargetSimCacheData::Serialize(FArchive & Ar)
```

AST · строки 67–80

```
69 Вызывает Super::Serialize(Ar)
71 Перебор — for (FNDIRenderTargetSimCacheFrame& Frame : Frames)
73   Если (Frame.UncompressedSize == 0)
75     Переходит к следующей итерации — continue;
78   Вызывает Frame.BulkData.Serialize(Ar, this)
```

<a id="sym-367552"></a>

## UNDIRenderTargetSimCacheData::CompareFrame

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NDIRenderTargetSimCacheData.cpp, строка 82 · function

```
bool UNDIRenderTargetSimCacheData::CompareFrame(const UNDIRenderTargetSimCacheData * Other,int32 FrameIndex,TOptional<float> InTolerance,FString & OutErrors) const
```

AST · строки 82–155

```
84 Если (HasPixelData(FrameIndex) != Other->HasPixelData(FrameIndex))
86   Записывает в OutErrors значение TEXT("HasPixelData mismatched between caches")
87   Возвращает false
90 Объявляет — const FIntVector LhsTextureSize = GetTextureSize(FrameIndex);
91 Объявляет — const FIntVector RhsTextureSize = Other->GetTextureSize(FrameIndex);
92 Если (LhsTextureSize != RhsTextureSize)
94   Записывает в OutErrors значение FString::Printf( TEXT("TextureSizess (%dx%dx%d & %dx%dx%d) mismatched between caches"), LhsTextureSize.X, LhsTextureSize.Y, LhsTextureSize.Z, RhsTextureSize.X, RhsTextureSize.Y, RhsTextureSize.Z )
99   Возвращает false
102 Объявляет — const EPixelFormat LhsPixelFormat = GetTextureFormat(FrameIndex);
103 Объявляет — const EPixelFormat RhsPixelFormat = Other->GetTextureFormat(FrameIndex);
104 Если (LhsPixelFormat != RhsPixelFormat)
106   Записывает в OutErrors значение FString::Printf( TEXT("PixelFormats (%s & %s) mismatched between caches"), GPixelFormats[LhsPixelFormat].Name, GPixelFormats[RhsPixelFormat].Name )
111   Возвращает false
114 Если (!NDIRenderTargetSimCacheDataPrivate::CanConvertPixelFormat(LhsPixelFormat))
116   Записывает в OutErrors значение FString::Printf(TEXT("PixelFormat (%s) is not supported for comparison"), GPixelFormats[LhsPixelFormat].Name)
117   Возвращает false
120 Объявляет — const TArray<uint8> LhsPixelData = GetPixelData(FrameIndex);
121 Объявляет — const TArray<uint8> RhsPixelData = Other->GetPixelData(FrameIndex);
122 Если (LhsPixelData.Num() != RhsPixelData.Num())
124   Записывает в OutErrors значение TEXT("Arraysize mismatch between caches, but texture size matches?")
125   Возвращает false
128 Объявляет — const float Tolerance = InTolerance.Get(1.e-3f);
130 Объявляет — const uint32 BlockBytes = GPixelFormats[LhsPixelFormat].BlockBytes;
131 Объявляет — const uint32 PixelCount = LhsPixelData.Num() / BlockBytes;
133 Цикл — for ( uint32 i=0; i < PixelCount; ++i)
135   Объявляет — const uint32 Offset = i * BlockBytes;
136   Объявляет — const FLinearColor LhsPixel = NDIRenderTargetSimCacheDataPrivate::ConvertPixel(LhsPixelData.GetData() + Offset, LhsPixelFormat);
137   Объявляет — const FLinearColor RhsPixel = NDIRenderTargetSimCacheDataPrivate::ConvertPixel(RhsPixelData.GetData() + Offset, RhsPixelFormat);
138   Если (!LhsPixel.Equals(RhsPixel, Tolerance))
140     Объявляет — const int32 PixelX = i % LhsTextureSize.X;
141     Объявляет — const int32 PixelY = (i / LhsTextureSize.X) % LhsTextureSize.Y;
142     Объявляет — const int32 PixelZ = i / (LhsTextureSize.X * LhsTextureSize.Y);
144     Записывает в OutErrors значение FString::Printf( TEXT("Pixel (%dx%dx%d) is different (R:%g G:%g B:%g A:%g) vs (R:%g G:%g B:%g A:%g)"), PixelX, PixelY, PixelZ, LhsPixel.R, LhsPixel.G, LhsPixel.B, LhsPixel.A, RhsPixel.R, RhsPixel.G, RhsPixel.B, RhsPixel.A )
150     Возвращает false
154 Возвращает true
```

<a id="sym-367553"></a>

## UNDIRenderTargetSimCacheData::FrameToJson

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NDIRenderTargetSimCacheData.cpp, строка 157 · function

```
TSharedPtr<FJsonObject> UNDIRenderTargetSimCacheData::FrameToJson(int FrameIndex,TOptional<FString> TargetFolder,TOptional<FString> FilenamePrefix) const
```

AST · строки 157–207

```
159 Если (!HasPixelData(FrameIndex))
161   Возвращает TSharedPtr<FJsonObject>()
164 Объявляет — const FNDIRenderTargetSimCacheFrame& CacheFrame = Frames[FrameIndex];
166 Объявляет — TSharedPtr<FJsonObject> JsonCacheObject = MakeShared<FJsonObject>();
167 Вызывает JsonCacheObject->SetStringField(TEXT("CompressionType"), CompressionType.ToString())
168 Вызывает JsonCacheObject->SetStringField(TEXT("PixelFormat"), GPixelFormats[CacheFrame.Format].Name)
169 Вызывает JsonCacheObject->SetNumberField(TEXT("CompressedSize"), CacheFrame.CompressedSize)
170 Вызывает JsonCacheObject->SetNumberField(TEXT("UncompressedSize"), CacheFrame.UncompressedSize)
171 Вызывает JsonCacheObject->SetNumberField(TEXT("SizeX"), CacheFrame.Size.X)
172 Вызывает JsonCacheObject->SetNumberField(TEXT("SizeY"), CacheFrame.Size.Y)
173 Вызывает JsonCacheObject->SetNumberField(TEXT("SizeZ"), CacheFrame.Size.Z)
175 Объявляет — TArray<uint8> PixelData = GetPixelData(FrameIndex);
176 Если (PixelData.Num() == 0 || !TargetFolder.IsSet() || !FilenamePrefix.IsSet())
178   Возвращает JsonCacheObject
181 Объявляет — const ERawImageFormat::Type ImageFormat = FImageCoreUtils::GetRawImageFormatForPixelFormat(CacheFrame.Format);
182 Если (ImageFormat != ERawImageFormat::RGBA16F)
184   Вызывает UE_LOGF(LogNiagara, Error, "Unable to save render target to file with current pixel format")
185   Возвращает JsonCacheObject
188 Объявляет — const uint32 PixelCount = CacheFrame.Size.X * CacheFrame.Size.Y * CacheFrame.Size.Z;
189 Объявляет — const uint32 BlockBytes = GPixelFormats[CacheFrame.Format].BlockBytes;
192 Объявляет — TArray<FFloat16Color> ImagePixelData;
193 Вызывает ImagePixelData.AddZeroed(PixelCount)
195 Цикл — for (uint32 Index = 0; Index < PixelCount; Index++)
197   Объявляет — const uint32 Offset = Index * BlockBytes;
198   Записывает в ImagePixelData[Index] значение NDIRenderTargetSimCacheDataPrivate::ConvertPixel(PixelData.GetData() + Offset, CacheFrame.Format)
201 Объявляет — FImageView ImageView(ImagePixelData.GetData(), CacheFrame.Size.X, CacheFrame.Size.Y, CacheFrame.Size.Z, ImageFormat, EGammaSpace::Linear);
202 Если (FImageUtils::SaveImageByExtension(*FPaths::Combine(TargetFolder.GetValue(), FilenamePrefix.GetValue() + ".exr"), ImageView))
204   Вызывает JsonCacheObject->SetStringField(TEXT("TextureData"), FilenamePrefix.GetValue() + ".exr")
206 Возвращает JsonCacheObject
```

<a id="sym-367554"></a>

## UNDIRenderTargetSimCacheData::GetPixelData

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NDIRenderTargetSimCacheData.cpp, строка 209 · function

```
TArray<uint8> UNDIRenderTargetSimCacheData::GetPixelData(int32 FrameIndex) const
```

AST · строки 209–237

```
211 Если (!Frames.IsValidIndex(FrameIndex))
213   Возвращает TArray<uint8>()
216 Объявляет — const FNDIRenderTargetSimCacheFrame& FrameData = Frames[FrameIndex];
218 Вызывает PixelDataFrames.SetNum(Frames.Num())
219 Если (PixelDataFrames[FrameIndex] == nullptr)
221   Вызывает FrameData.BulkData.GetCopy(reinterpret_cast<void**>(&PixelDataFrames[FrameIndex]), true)
224 Объявляет — TArray<uint8> OutPixelData;
225 Вызывает OutPixelData.AddUninitialized(FrameData.UncompressedSize)
226 Если (FrameData.CompressedSize > 0)
228   Объявляет — const bool bUncompressSucceeded = FCompression::UncompressMemory(CompressionType, OutPixelData.GetData(), FrameData.UncompressedSize, PixelDataFrames[FrameIndex], FrameData.CompressedSize);
229   Вызывает check(bUncompressSucceeded)
231 Иначе
233   Вызывает FMemory::Memcpy(OutPixelData.GetData(), PixelDataFrames[FrameIndex], FrameData.UncompressedSize)
236 Возвращает OutPixelData
```

<a id="sym-367555"></a>

## UNDIRenderTargetSimCacheData::GetPixelData

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NDIRenderTargetSimCacheData.cpp, строка 239 · function

```
void UNDIRenderTargetSimCacheData::GetPixelData(int32 FrameIndex,uint8 * DestPixelData,int32 DestRowPitch,int32 DestSlicePitch) const
```

AST · строки 239–294

```
241 Если (!Frames.IsValidIndex(FrameIndex))
243   Завершает вызов без значения
246 Объявляет — const FNDIRenderTargetSimCacheFrame& FrameData = Frames[FrameIndex];
248 Вызывает PixelDataFrames.SetNum(Frames.Num())
249 Если (PixelDataFrames[FrameIndex] == nullptr)
251   Вызывает FrameData.BulkData.GetCopy(reinterpret_cast<void**>(&PixelDataFrames[FrameIndex]), true)
254 Объявляет — const uint32 BlockBytes = GPixelFormats[FrameData.Format].BlockBytes;
255 Объявляет — const int32 SrcRowPitch = FrameData.Size.X * BlockBytes;
256 Объявляет — const int32 SrcSlicePitch = FrameData.Size.Y * SrcRowPitch;
259 Если (DestRowPitch == SrcRowPitch && (FrameData.Size.Z == 1 || DestSlicePitch == SrcSlicePitch))
261   Если (FrameData.CompressedSize > 0)
263     Объявляет — const bool bUncompressSucceeded = FCompression::UncompressMemory(CompressionType, DestPixelData, FrameData.UncompressedSize, PixelDataFrames[FrameIndex], FrameData.CompressedSize);
264     Вызывает check(bUncompressSucceeded)
266   Иначе
268     Вызывает FMemory::Memcpy(DestPixelData, PixelDataFrames[FrameIndex], FrameData.UncompressedSize)
272 Иначе
274   Объявляет — TArray<uint8> Decompressed;
275   Если (FrameData.CompressedSize > 0)
277     Вызывает Decompressed.AddUninitialized(BlockBytes * FrameData.Size.X * FrameData.Size.Y * FrameData.Size.Z)
278     Объявляет — const bool bUncompressSucceeded = FCompression::UncompressMemory(CompressionType, Decompressed.GetData(), Decompressed.Num(), PixelDataFrames[FrameIndex], FrameData.CompressedSize);
279     Вызывает check(bUncompressSucceeded)
282   Объявляет — const uint8* SrcData = Decompressed.Num() > 0 ? Decompressed.GetData() : PixelDataFrames[FrameIndex];
283   Цикл — for (int32 Slice=0; Slice < FrameData.Size.Z; ++Slice)
285     Объявляет — uint8* DstData = DestPixelData + (Slice * DestSlicePitch);
286     Цикл — for (int32 Row=0; Row < FrameData.Size.Y; ++Row)
288       Вызывает FMemory::Memcpy(DstData, SrcData, SrcRowPitch)
289       Обновляет SrcData операцией += с SrcRowPitch
290       Обновляет DstData операцией += с DestRowPitch
```

<a id="sym-367556"></a>

## UNDIRenderTargetSimCacheData::ReleasePixelData

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NDIRenderTargetSimCacheData.cpp, строка 296 · function

```
void UNDIRenderTargetSimCacheData::ReleasePixelData(int32 FrameIndex)
```

AST · строки 296–303

```
298 Если (PixelDataFrames.IsValidIndex(FrameIndex))
300   Вызывает FMemory::Free(PixelDataFrames[FrameIndex])
301   Записывает в PixelDataFrames[FrameIndex] значение nullptr
```

<a id="sym-367557"></a>

## UNDIRenderTargetSimCacheData::ReleaseAllPixelData

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NDIRenderTargetSimCacheData.cpp, строка 305 · function

```
void UNDIRenderTargetSimCacheData::ReleaseAllPixelData()
```

AST · строки 305–312

```
307 Перебор — for (uint8* PixelData : PixelDataFrames)
309   Вызывает FMemory::Free(PixelData)
311 Вызывает PixelDataFrames.Empty()
```

<a id="sym-367558"></a>

## UNDIRenderTargetSimCacheData::SetPixelData

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NDIRenderTargetSimCacheData.cpp, строка 314 · function

```
void UNDIRenderTargetSimCacheData::SetPixelData(int32 FrameIndex,FIntVector Size,EPixelFormat Format,TArrayView<uint8> PixelData)
```

AST · строки 314–349

```
316 Вызывает ReleaseAllPixelData()
318 Вызывает Frames.SetNum(FMath::Max(Frames.Num(), FrameIndex) + 1)
320 Объявляет — FNDIRenderTargetSimCacheFrame& FrameData = Frames[FrameIndex];
321 Записывает в FrameData.Size значение Size
322 Записывает в FrameData.Format значение Format
323 Записывает в FrameData.UncompressedSize значение PixelData.Num()
324 Записывает в FrameData.CompressedSize значение 0
327 Если (!CompressionType.IsNone())
329   Объявляет — const ECompressionFlags CompressionFlags = COMPRESS_BiasMemory;
330   Объявляет — int CompressedSize = FCompression::CompressMemoryBound(CompressionType, PixelData.Num(), CompressionFlags);
332   Объявляет — TArray<uint8> CompressedPixelData;
333   Вызывает CompressedPixelData.AddUninitialized(CompressedSize)
334   Если (FCompression::CompressMemory(CompressionType, CompressedPixelData.GetData(), CompressedSize, PixelData.GetData(), PixelData.Num(), CompressionFlags))
336     Вызывает FrameData.BulkData.Lock(LOCK_READ_WRITE)
337     Вызывает FMemory::Memcpy(FrameData.BulkData.Realloc(CompressedSize), CompressedPixelData.GetData(), CompressedSize)
338     Вызывает FrameData.BulkData.Unlock()
340     Записывает в FrameData.CompressedSize значение CompressedSize
341     Завершает вызов без значения
346 Вызывает FrameData.BulkData.Lock(LOCK_READ_WRITE)
347 Вызывает FMemory::Memcpy(FrameData.BulkData.Realloc(PixelData.Num()), PixelData.GetData(), PixelData.Num())
348 Вызывает FrameData.BulkData.Unlock()
```

<a id="sym-367559"></a>

## NDIActorComponentLocal::FNDIProxy::PerInstanceDataPassedToRenderThreadSize

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceActorComponent.cpp, строка 77 · function

```
int32 NDIActorComponentLocal::FNDIProxy::PerInstanceDataPassedToRenderThreadSize() const
```

Возвращает результат sizeof с аргументами FGameToRenderInstanceData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает sizeof(FGameToRenderInstanceData)
```

<a id="sym-367560"></a>

## NDIActorComponentLocal::FNDIProxy::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceActorComponent.cpp, строка 79 · function

```
void NDIActorComponentLocal::FNDIProxy::ProvidePerInstanceDataForRenderThread(void * InDataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

AST · строки 79–86

```
81 Объявляет — const FInstanceData_GameThread* InstanceData = reinterpret_cast<FInstanceData_GameThread*>(PerInstanceData);
82 Объявляет — FGameToRenderInstanceData* DataForRenderThread = reinterpret_cast<FGameToRenderInstanceData*>(InDataForRenderThread);
83 Записывает в DataForRenderThread->bCachedValid значение InstanceData->bCachedValid
84 Записывает в DataForRenderThread->CachedTransform значение InstanceData->CachedTransform
85 Записывает в DataForRenderThread->CachedVelocity значение InstanceData->CachedVelocity
```

<a id="sym-367561"></a>

## NDIActorComponentLocal::FNDIProxy::ConsumePerInstanceDataFromGameThread

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceActorComponent.cpp, строка 88 · function

```
void NDIActorComponentLocal::FNDIProxy::ConsumePerInstanceDataFromGameThread(void * PerInstanceData,const FNiagaraSystemInstanceID & InstanceID)
```

AST · строки 88–96

```
90 Объявляет — FGameToRenderInstanceData* InstanceDataFromGT = reinterpret_cast<FGameToRenderInstanceData*>(PerInstanceData);
92 Объявляет — FInstanceData_RenderThread& InstanceData = SystemInstancesToInstanceData_RT.FindOrAdd(InstanceID);
93 Записывает в InstanceData.bCachedValid значение InstanceDataFromGT->bCachedValid
94 Записывает в InstanceData.CachedTransform значение InstanceDataFromGT->CachedTransform
95 Записывает в InstanceData.CachedVelocity значение InstanceDataFromGT->CachedVelocity
```

<a id="sym-367562"></a>

## NDIActorComponentLocal::FindLocalPlayer

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceActorComponent.cpp, строка 101 · function

```
USceneComponent * NDIActorComponentLocal::FindLocalPlayer(UWorld * World,int LocalPlayerIndex)
```

AST · строки 101–129

```
103 Если ( World == nullptr )
105   Возвращает nullptr
108 Цикл — for (FConstPlayerControllerIterator Iterator=World->GetPlayerControllerIterator(); Iterator; ++Iterator)
110   Объявляет — APlayerController* PlayerController = Iterator->Get();
111   Если ( PlayerController == nullptr || PlayerController->Player == nullptr )
113     Переходит к следующей итерации — continue;
116   Объявляет — ULocalPlayer* LocalPlayer = Cast<ULocalPlayer>(PlayerController->Player);
117   Если ( LocalPlayer == nullptr )
119     Переходит к следующей итерации — continue;
122   Если (LocalPlayerIndex == LocalPlayer->GetLocalPlayerIndex())
124     Объявляет — AActor* PlayerPawn = PlayerController->GetPawn();
125     Возвращает PlayerPawn ? PlayerPawn->GetRootComponent() : nullptr
128 Возвращает nullptr
```

<a id="sym-367563"></a>

## UNiagaraDataInterfaceActorComponent::UNiagaraDataInterfaceActorComponent

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceActorComponent.cpp, строка 134 · function

```
UNiagaraDataInterfaceActorComponent::UNiagaraDataInterfaceActorComponent(FObjectInitializer const & ObjectInitializer)
```

AST · строки 134–141

```
135 Инициализирует — : Super(ObjectInitializer)
137 Вызывает Proxy.Reset(new NDIActorComponentLocal::FNDIProxy())
139 Объявляет — FNiagaraTypeDefinition Def(UObject::StaticClass());
140 Вызывает ActorOrComponentParameter.Parameter.SetType(Def)
```

<a id="sym-367564"></a>

## UNiagaraDataInterfaceActorComponent::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceActorComponent.cpp, строка 143 · function

```
void UNiagaraDataInterfaceActorComponent::PostInitProperties()
```

AST · строки 143–152

```
145 Вызывает Super::PostInitProperties()
147 Если (HasAnyFlags(RF_ClassDefaultObject))
149   Объявляет — ENiagaraTypeRegistryFlags Flags = ENiagaraTypeRegistryFlags::AllowAnyVariable | ENiagaraTypeRegistryFlags::AllowParameter;
150   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(GetClass()), Flags)
```

<a id="sym-367565"></a>

## UNiagaraDataInterfaceActorComponent::ResolveComponent

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceActorComponent.cpp, строка 154 · function

```
UActorComponent * UNiagaraDataInterfaceActorComponent::ResolveComponent(FNiagaraSystemInstance * SystemInstance,const void * PerInstanceData) const
```

AST · строки 154–187

```
156 Объявляет — using namespace NDIActorComponentLocal;
158 Если (SourceMode == ENDIActorComponentSourceMode::AttachParent)
160   Если (USceneComponent* AttachComponent = SystemInstance->GetAttachComponent())
162     Возвращает AttachComponent
165 Иначе
165   Если (SourceMode == ENDIActorComponentSourceMode::LocalPlayer)
167     Если (USceneComponent* RootComponent = FindLocalPlayer(SystemInstance->GetWorldManager()->GetWorld(), LocalPlayerIndex))
169       Возвращает RootComponent
173 Объявляет — FInstanceData_GameThread* InstanceData = (FInstanceData_GameThread*)PerInstanceData;
174 Если (UObject* ObjectBinding = InstanceData->UserParamBinding.GetValue())
176   Если (UActorComponent* ComponentBinding = Cast<UActorComponent>(ObjectBinding))
178     Возвращает ComponentBinding
180   Иначе
180     Если (AActor* ActorBinding = Cast<AActor>(ObjectBinding))
182       Возвращает ActorBinding->GetRootComponent()
186 Возвращает SourceActor.IsValid() ? SourceActor->GetRootComponent() : nullptr
```

<a id="sym-367566"></a>

## UNiagaraDataInterfaceActorComponent::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceActorComponent.cpp, строка 190 · function

```
void UNiagaraDataInterfaceActorComponent::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

AST · строки 190–222

```
192 Объявляет — using namespace NDIActorComponentLocal;
193 Объявляет — FNiagaraFunctionSignature DefaultSig;
194 Вызывает DefaultSig.Inputs.Emplace(FNiagaraTypeDefinition(GetClass()), TEXT("ActorComponent"))
195 Записывает в DefaultSig.bMemberFunction значение true
196 Записывает в DefaultSig.bRequiresContext значение false
197 Записывает в DefaultSig.bSupportsGPU значение true
198 Вызывает DefaultSig.SetFunctionVersion(FNiagaraActorDIFunctionVersion::LatestVersion)
200 Объявляет — FNiagaraFunctionSignature& FunctionSignature = OutFunctions.Add_GetRef(DefaultSig);
201 Записывает в FunctionSignature.Name значение GetMatrixName
202 Вызывает FunctionSignature.Outputs.Emplace(FNiagaraTypeDefinition::GetBoolDef(), TEXT("IsValid"))
203 Вызывает FunctionSignature.Outputs.Emplace(FNiagaraTypeDefinition::GetMatrix4Def(), TEXT("Matrix"))
204 Вызывает FunctionSignature.SetDescription(LOCTEXT("GetMatrix", "Returns the actor/component to world matrix if valid, otherwise identity."))
207 Объявляет — FNiagaraFunctionSignature& FunctionSignature = OutFunctions.Add_GetRef(DefaultSig);
208 Записывает в FunctionSignature.Name значение GetTransformName
209 Вызывает FunctionSignature.Outputs.Emplace(FNiagaraTypeDefinition::GetBoolDef(), TEXT("IsValid"))
210 Вызывает FunctionSignature.Outputs.Emplace(FNiagaraTypeDefinition::GetPositionDef(), TEXT("Position"))
211 Вызывает FunctionSignature.Outputs.Emplace(FNiagaraTypeDefinition::GetQuatDef(), TEXT("Rotation"))
212 Вызывает FunctionSignature.Outputs.Emplace(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Scale"))
213 Вызывает FunctionSignature.SetDescription(LOCTEXT("GetTransform", "Returns the actor/component to world transform if valid, otherwise identity."))
216 Объявляет — FNiagaraFunctionSignature& FunctionSignature = OutFunctions.Add_GetRef(DefaultSig);
217 Записывает в FunctionSignature.Name значение GetVelocityName
218 Вызывает FunctionSignature.Outputs.Emplace(FNiagaraTypeDefinition::GetBoolDef(), TEXT("IsValid"))
219 Вызывает FunctionSignature.Outputs.Emplace(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Velocity"))
220 Вызывает FunctionSignature.SetDescription(LOCTEXT("GetVelocityDesc", "Returns the actor/component world space velocity if valid, otherwise zero."))
```

<a id="sym-367567"></a>

## UNiagaraDataInterfaceActorComponent::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceActorComponent.cpp, строка 225 · function

```
void UNiagaraDataInterfaceActorComponent::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

AST · строки 225–240

```
227 Объявляет — using namespace NDIActorComponentLocal;
228 Если (BindingInfo.Name == GetMatrixName)
230   Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceActorComponent::VMGetMatrix)
232 Иначе
232   Если (BindingInfo.Name == GetTransformName)
234     Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceActorComponent::VMGetTransform)
236   Иначе
236     Если (BindingInfo.Name == GetVelocityName)
238       Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceActorComponent::VMGetPhysicsVelocity)
```

<a id="sym-367568"></a>

## UNiagaraDataInterfaceActorComponent::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceActorComponent.cpp, строка 243 · function

```
bool UNiagaraDataInterfaceActorComponent::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

AST · строки 243–249

```
245 Объявляет — bool bSuccess = Super::AppendCompileHash(InVisitor);
246 Обновляет bSuccess операцией &= с InVisitor->UpdateShaderFile(NDIActorComponentLocal::TemplateShaderFile)
247 Обновляет bSuccess операцией &= с InVisitor->UpdateShaderParameters<FShaderParameters>()
248 Возвращает bSuccess
```

<a id="sym-367569"></a>

## UNiagaraDataInterfaceActorComponent::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceActorComponent.cpp, строка 251 · function

```
void UNiagaraDataInterfaceActorComponent::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

AST · строки 251–258

```
253 Объявляет — TMap<FString, FStringFormatArg> TemplateArgs = { {TEXT("ParameterName"), ParamInfo.DataInterfaceHLSLSymbol}, };
257 Вызывает AppendTemplateHLSL(OutHLSL, NDIActorComponentLocal::TemplateShaderFile, TemplateArgs)
```

<a id="sym-367570"></a>

## UNiagaraDataInterfaceActorComponent::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceActorComponent.cpp, строка 260 · function

```
bool UNiagaraDataInterfaceActorComponent::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

AST · строки 260–264

```
262 Объявляет — using namespace NDIActorComponentLocal;
263 Возвращает (FunctionInfo.DefinitionName == GetMatrixName) || (FunctionInfo.DefinitionName == GetTransformName) || (FunctionInfo.DefinitionName == GetVelocityName)
```

<a id="sym-367571"></a>

## UNiagaraDataInterfaceActorComponent::UpgradeFunctionCall

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceActorComponent.cpp, строка 266 · function

```
bool UNiagaraDataInterfaceActorComponent::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

AST · строки 266–283

```
269 Если (FunctionSignature.FunctionVersion < FNiagaraActorDIFunctionVersion::LWCConversion)
271   Объявляет — TArray<FNiagaraFunctionSignature> AllFunctions;
272   Вызывает GetFunctionsInternal(AllFunctions)
273   Перебор — for (const FNiagaraFunctionSignature& Sig : AllFunctions)
275     Если (FunctionSignature.Name == Sig.Name)
277       Записывает в FunctionSignature значение Sig
278       Возвращает true
282 Возвращает false
```

<a id="sym-367572"></a>

## UNiagaraDataInterfaceActorComponent::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceActorComponent.cpp, строка 286 · function

```
void UNiagaraDataInterfaceActorComponent::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

AST · строки 286–289

```
288 Вызывает ShaderParametersBuilder.AddNestedStruct<FShaderParameters>()
```

<a id="sym-367573"></a>

## UNiagaraDataInterfaceActorComponent::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceActorComponent.cpp, строка 291 · function

```
void UNiagaraDataInterfaceActorComponent::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

AST · строки 291–304

```
293 Объявляет — using namespace NDIActorComponentLocal;
295 Объявляет — FNDIProxy& DIProxy = Context.GetProxy<FNDIProxy>();
296 Объявляет — FInstanceData_RenderThread& InstanceData = DIProxy.SystemInstancesToInstanceData_RT.FindChecked(Context.GetSystemInstanceID());
298 Объявляет — FShaderParameters* ShaderParameters = Context.GetParameterNestedStruct<FShaderParameters>();
299 Записывает в ShaderParameters->Valid значение InstanceData.bCachedValid ? 1 : 0
300 Записывает в ShaderParameters->Matrix значение (FMatrix44f)InstanceData.CachedTransform.ToMatrixWithScale()
301 Записывает в ShaderParameters->Rotation значение (FQuat4f)InstanceData.CachedTransform.GetRotation()
302 Записывает в ShaderParameters->Scale значение (FVector3f)InstanceData.CachedTransform.GetScale3D()
303 Записывает в ShaderParameters->Velocity значение InstanceData.CachedVelocity
```

<a id="sym-367574"></a>

## UNiagaraDataInterfaceActorComponent::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceActorComponent.cpp, строка 306 · function

```
bool UNiagaraDataInterfaceActorComponent::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

AST · строки 306–315

```
308 Объявляет — using namespace NDIActorComponentLocal;
310 Объявляет — FInstanceData_GameThread* InstanceData = new (PerInstanceData) FInstanceData_GameThread;
311 Вызывает InstanceData->UserParamBinding.Init(SystemInstance->GetInstanceParameters(), ActorOrComponentParameter.Parameter)
312 Записывает в InstanceData->CachedActorForCalcTickGroup значение ResolveComponent(SystemInstance, InstanceData)
314 Возвращает true
```

<a id="sym-367575"></a>

## UNiagaraDataInterfaceActorComponent::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceActorComponent.cpp, строка 317 · function

```
void UNiagaraDataInterfaceActorComponent::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

AST · строки 317–331

```
319 Объявляет — using namespace NDIActorComponentLocal;
321 Объявляет — FInstanceData_GameThread* InstanceData = (FInstanceData_GameThread*)PerInstanceData;
322 Вызывает InstanceData->~FInstanceData_GameThread()
324 Вызывает ENQUEUE_RENDER_COMMAND(RemoveProxy) ( [RT_Proxy=GetProxyAs<FNDIProxy>(), InstanceID=SystemInstance->GetId()](FRHICommandListImmediate& CmdList) { RT_Proxy->SystemInstancesToInstanceData_RT.Remove(InstanceID); } )
```

<a id="sym-367576"></a>

## UNiagaraDataInterfaceActorComponent::DestroyPerInstanceData::__anon718b9a460102

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceActorComponent.cpp, строка 327 · function

```
UNiagaraDataInterfaceActorComponent::DestroyPerInstanceData::__anon718b9a460102(FRHICommandListImmediate& CmdList)
```

Лямбда AST · строки 327–329

```
326 Захват лямбды — [RT_Proxy=GetProxyAs<FNDIProxy>(), InstanceID=SystemInstance->GetId()]
328 Вызывает RT_Proxy->SystemInstancesToInstanceData_RT.Remove(InstanceID)
```

<a id="sym-367577"></a>

## UNiagaraDataInterfaceActorComponent::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceActorComponent.cpp, строка 333 · function

```
int32 UNiagaraDataInterfaceActorComponent::PerInstanceDataSize() const
```

Возвращает результат sizeof с аргументами NDIActorComponentLocal::FInstanceData_GameThread. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–336

```
335 Возвращает sizeof(NDIActorComponentLocal::FInstanceData_GameThread)
```

<a id="sym-367578"></a>

## UNiagaraDataInterfaceActorComponent::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceActorComponent.cpp, строка 338 · function

```
bool UNiagaraDataInterfaceActorComponent::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

AST · строки 338–385

```
340 Объявляет — using namespace NDIActorComponentLocal;
342 Вызывает check(SystemInstance)
343 Объявляет — FInstanceData_GameThread* InstanceData = (FInstanceData_GameThread*)PerInstanceData;
344 Если (!InstanceData)
346   Возвращает true
349 Записывает в InstanceData->bCachedValid значение false
350 Записывает в InstanceData->CachedTransform значение FTransform::Identity
351 Записывает в InstanceData->CachedVelocity значение FVector3f::ZeroVector
353 Объявляет — UActorComponent* ActorComponent = ResolveComponent(SystemInstance, PerInstanceData);
354 Если (ActorComponent)
356   Если (USceneComponent* SceneComponent = Cast<USceneComponent>(ActorComponent) )
358     Записывает в InstanceData->bCachedValid значение true
359     Записывает в InstanceData->CachedTransform значение SceneComponent->GetComponentToWorld()
360     Вызывает InstanceData->CachedTransform.AddToTranslation(FVector(SystemInstance->GetLWCTile()) * -FLargeWorldRenderScalar::GetTileSize())
361     Если ( AActor* OwnerActor = ActorComponent->GetOwner() )
363       Записывает в InstanceData->CachedVelocity значение FVector3f(OwnerActor->GetVelocity())
365     Иначе
365       Если (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(ActorComponent))
367         Записывает в InstanceData->CachedVelocity значение FVector3f(PrimitiveComponent->GetPhysicsLinearVelocity())
370   Иначе
370     Если (AActor* OwnerActor = ActorComponent->GetOwner())
372       Записывает в InstanceData->bCachedValid значение true
373       Записывает в InstanceData->CachedTransform значение OwnerActor->GetTransform()
374       Вызывает InstanceData->CachedTransform.AddToTranslation(FVector(SystemInstance->GetLWCTile()) * -FLargeWorldRenderScalar::GetTileSize())
375       Записывает в InstanceData->CachedVelocity значение FVector3f(OwnerActor->GetVelocity())
379 Если (bRequireCurrentFrameData)
381   Записывает в InstanceData->CachedActorForCalcTickGroup значение ActorComponent
384 Возвращает false
```

<a id="sym-367579"></a>

## UNiagaraDataInterfaceActorComponent::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceActorComponent.cpp, строка 387 · function

```
void UNiagaraDataInterfaceActorComponent::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

Передаёт управление NDIActorComponentLocal::FNDIProxy::ProvidePerInstanceDataForRenderThread с аргументами DataForRenderThread, PerInstanceData, SystemInstance. Сам вызов записан как отдельная инструкция.

AST · строки 387–390

```
389 Вызывает NDIActorComponentLocal::FNDIProxy::ProvidePerInstanceDataForRenderThread(DataForRenderThread, PerInstanceData, SystemInstance)
```

<a id="sym-367580"></a>

## UNiagaraDataInterfaceActorComponent::CalculateTickGroup

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceActorComponent.cpp, строка 392 · function

```
ETickingGroup UNiagaraDataInterfaceActorComponent::CalculateTickGroup(const void * PerInstanceData) const
```

AST · строки 392–414

```
394 Если ( bRequireCurrentFrameData )
396   Объявляет — const NDIActorComponentLocal::FInstanceData_GameThread* InstanceData = (NDIActorComponentLocal::FInstanceData_GameThread*)PerInstanceData;
397   Объявляет — const UActorComponent* ActorComponent = InstanceData ? InstanceData->CachedActorForCalcTickGroup.Get() : nullptr;
398   Если (ActorComponent)
400     Объявляет — ETickingGroup FinalTickGroup = FMath::Max(ActorComponent->PrimaryComponentTick.TickGroup, ActorComponent->PrimaryComponentTick.EndTickGroup);
409     Записывает в FinalTickGroup значение FMath::Clamp(ETickingGroup(FinalTickGroup + 1), NiagaraFirstTickGroup, NiagaraLastTickGroup)
410     Возвращает FinalTickGroup
413 Возвращает NiagaraFirstTickGroup
```

<a id="sym-367581"></a>

## UNiagaraDataInterfaceActorComponent::Equals

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceActorComponent.cpp, строка 416 · function

```
bool UNiagaraDataInterfaceActorComponent::Equals(const UNiagaraDataInterface * Other) const
```

AST · строки 416–429

```
418 Если (!Super::Equals(Other))
420   Возвращает false
423 Объявляет — const UNiagaraDataInterfaceActorComponent* OtherTyped = CastChecked<const UNiagaraDataInterfaceActorComponent>(Other);
424 Возвращает OtherTyped->SourceActor == SourceActor && OtherTyped->ActorOrComponentParameter == ActorOrComponentParameter && OtherTyped->SourceMode == SourceMode && OtherTyped->LocalPlayerIndex == LocalPlayerIndex && OtherTyped->bRequireCurrentFrameData == bRequireCurrentFrameData
```

<a id="sym-367582"></a>

## UNiagaraDataInterfaceActorComponent::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceActorComponent.cpp, строка 431 · function

```
bool UNiagaraDataInterfaceActorComponent::CopyToInternal(UNiagaraDataInterface * Destination) const
```

AST · строки 431–445

```
433 Если (!Super::CopyToInternal(Destination))
435   Возвращает false
438 Объявляет — UNiagaraDataInterfaceActorComponent* OtherTyped = CastChecked<UNiagaraDataInterfaceActorComponent>(Destination);
439 Записывает в OtherTyped->SourceMode значение SourceMode
440 Записывает в OtherTyped->LocalPlayerIndex значение LocalPlayerIndex
441 Записывает в OtherTyped->SourceActor значение SourceActor
442 Записывает в OtherTyped->ActorOrComponentParameter значение ActorOrComponentParameter
443 Записывает в OtherTyped->bRequireCurrentFrameData значение bRequireCurrentFrameData
444 Возвращает true
```

<a id="sym-367583"></a>

## UNiagaraDataInterfaceActorComponent::VMGetMatrix

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceActorComponent.cpp, строка 447 · function

```
void UNiagaraDataInterfaceActorComponent::VMGetMatrix(FVectorVMExternalFunctionContext & Context)
```

AST · строки 447–461

```
449 Объявляет — using namespace NDIActorComponentLocal;
451 Объявляет — VectorVM::FUserPtrHandler<FInstanceData_GameThread> InstanceData(Context);
452 Объявляет — FNDIOutputParam<bool> OutValid(Context);
453 Объявляет — FNDIOutputParam<FMatrix44f> OutMatrix(Context);
455 Объявляет — const FMatrix44f InstanceMatrix = FMatrix44f(InstanceData->CachedTransform.ToMatrixWithScale());
456 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
458   Вызывает OutValid.SetAndAdvance(InstanceData->bCachedValid)
459   Вызывает OutMatrix.SetAndAdvance(InstanceMatrix)
```

<a id="sym-367584"></a>

## UNiagaraDataInterfaceActorComponent::VMGetTransform

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceActorComponent.cpp, строка 463 · function

```
void UNiagaraDataInterfaceActorComponent::VMGetTransform(FVectorVMExternalFunctionContext & Context)
```

AST · строки 463–480

```
465 Объявляет — using namespace NDIActorComponentLocal;
467 Объявляет — VectorVM::FUserPtrHandler<FInstanceData_GameThread> InstanceData(Context);
468 Объявляет — FNDIOutputParam<bool> OutValid(Context);
469 Объявляет — FNDIOutputParam<FVector3f> OutPosition(Context);
470 Объявляет — FNDIOutputParam<FQuat4f> OutRotation(Context);
471 Объявляет — FNDIOutputParam<FVector3f> OutScale(Context);
473 Цикл — for (int32 i=0; i < Context.GetNumInstances(); ++i)
475   Вызывает OutValid.SetAndAdvance(InstanceData->bCachedValid)
476   Вызывает OutPosition.SetAndAdvance((FVector3f)InstanceData->CachedTransform.GetLocation())
477   Вызывает OutRotation.SetAndAdvance((FQuat4f)InstanceData->CachedTransform.GetRotation())
478   Вызывает OutScale.SetAndAdvance((FVector3f)InstanceData->CachedTransform.GetScale3D())
```

<a id="sym-367585"></a>

## UNiagaraDataInterfaceActorComponent::VMGetPhysicsVelocity

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceActorComponent.cpp, строка 482 · function

```
void UNiagaraDataInterfaceActorComponent::VMGetPhysicsVelocity(FVectorVMExternalFunctionContext & Context)
```

AST · строки 482–495

```
484 Объявляет — using namespace NDIActorComponentLocal;
486 Объявляет — VectorVM::FUserPtrHandler<FInstanceData_GameThread> InstanceData(Context);
487 Объявляет — FNDIOutputParam<bool> OutValid(Context);
488 Объявляет — FNDIOutputParam<FVector3f> OutVelocity(Context);
490 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
492   Вызывает OutValid.SetAndAdvance(InstanceData->bCachedValid)
493   Вызывает OutVelocity.SetAndAdvance(InstanceData->CachedVelocity)
```

<a id="sym-367586"></a>

## NDIArrayDistributionIntPrivate::SHADER_PARAMETER

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayDistributionInt.cpp, строка 24 · prototype

```
FShaderParameters, NDIArrayDistributionIntPrivate::SHADER_PARAMETER(int,Length)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-367587"></a>

## NDIArrayDistributionIntPrivate::GetBuiltTableEntrySize

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayDistributionInt.cpp, строка 30 · function

```
int32 NDIArrayDistributionIntPrivate::GetBuiltTableEntrySize()
```

AST · строки 30–33

```
32 Возвращает sizeof(int32) * 4
```

<a id="sym-367588"></a>

## NDIArrayDistributionIntPrivate::EncodeBuiltTableEntry

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayDistributionInt.cpp, строка 35 · function

```
void NDIArrayDistributionIntPrivate::EncodeBuiltTableEntry(TArray<uint8> & TableData,int32 Index,float Prob,int32 Alias,int32 Value,float Weight)
```

AST · строки 35–45

```
37 Объявляет — const int32 EntrySize = GetBuiltTableEntrySize();
38 Объявляет — const int32 Offset = Index * EntrySize;
39 Вызывает check(TableData.Num() >= Offset + EntrySize)
40 Объявляет — uint8* Data = TableData.GetData() + Offset;
41 Вызывает FMemory::Memcpy(Data + 0, &Prob, sizeof(float))
42 Вызывает FMemory::Memcpy(Data + 4, &Alias, sizeof(int32))
43 Вызывает FMemory::Memcpy(Data + 8, &Value, sizeof(int32))
44 Вызывает FMemory::Memcpy(Data + 12, &Weight, sizeof(float))
```

<a id="sym-367589"></a>

## NDIArrayDistributionIntPrivate::DecodeTableDirect

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayDistributionInt.cpp, строка 47 · function

```
void NDIArrayDistributionIntPrivate::DecodeTableDirect(const TArray<uint8> & TableData,int32 Index,int32 & OutValue,float & OutWeight)
```

AST · строки 47–55

```
49 Объявляет — const int32 EntrySize = GetBuiltTableEntrySize();
50 Объявляет — const int32 Offset = Index * EntrySize;
51 Вызывает check(TableData.Num() >= Offset + EntrySize)
52 Объявляет — const uint8* Data = TableData.GetData() + Offset;
53 Вызывает FMemory::Memcpy(&OutValue, Data + 8, sizeof(int32))
54 Вызывает FMemory::Memcpy(&OutWeight, Data + 12, sizeof(float))
```

<a id="sym-367590"></a>

## NDIArrayDistributionIntPrivate::DecodeTableProbAlias

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayDistributionInt.cpp, строка 57 · function

```
void NDIArrayDistributionIntPrivate::DecodeTableProbAlias(const TArray<uint8> & TableData,int32 Index,float & OutProb,int32 & OutAlias)
```

AST · строки 57–65

```
59 Объявляет — const int32 EntrySize = GetBuiltTableEntrySize();
60 Объявляет — const int32 Offset = Index * EntrySize;
61 Вызывает check(TableData.Num() >= Offset + EntrySize)
62 Объявляет — const uint8* Data = TableData.GetData() + Offset;
63 Вызывает FMemory::Memcpy(&OutProb, Data + 0, sizeof(float))
64 Вызывает FMemory::Memcpy(&OutAlias, Data + 4, sizeof(int32))
```

<a id="sym-367591"></a>

## NDIArrayDistributionIntPrivate::DecodeTableIndirect

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayDistributionInt.cpp, строка 67 · function

```
void NDIArrayDistributionIntPrivate::DecodeTableIndirect(const TArray<uint8> & TableData,int32 Index,float Probability,int32 & OutValue,float & OutWeight)
```

AST · строки 67–81

```
69 Объявляет — const int32 EntrySize = GetBuiltTableEntrySize();
70 Объявляет — const int32 Offset = Index * EntrySize;
71 Вызывает check(TableData.Num() >= Offset + EntrySize)
72 Объявляет — const uint8* Data = TableData.GetData() + Offset;
74 Объявляет — float EntryProb;
75 Объявляет — int32 EntryAlias;
76 Вызывает FMemory::Memcpy(&EntryProb, Data + 0, sizeof(float))
77 Вызывает FMemory::Memcpy(&EntryAlias, Data + 4, sizeof(int32))
78 Записывает в Index значение Probability > EntryProb ? EntryAlias : Index
80 Вызывает DecodeTableDirect(TableData, Index, OutValue, OutWeight)
```

<a id="sym-367592"></a>

## NDIArrayDistributionIntPrivate::FNDIProxy::PerInstanceDataPassedToRenderThreadSize

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayDistributionInt.cpp, строка 85 · function

```
int32 NDIArrayDistributionIntPrivate::FNDIProxy::PerInstanceDataPassedToRenderThreadSize() const
```

AST · строки 85–85

```
85 Возвращает 0
```

<a id="sym-367593"></a>

## NDIArrayDistributionIntPrivate::FNDIProxy::ConsumePerInstanceDataFromGameThread

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayDistributionInt.cpp, строка 86 · function

```
void NDIArrayDistributionIntPrivate::FNDIProxy::ConsumePerInstanceDataFromGameThread(void * PerInstanceData,const FNiagaraSystemInstanceID & InstanceID)
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-367594"></a>

## NDIArrayDistributionIntPrivate::FNDIProxy::UpdateGpuDataIfNeeded

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayDistributionInt.cpp, строка 88 · function

```
void NDIArrayDistributionIntPrivate::FNDIProxy::UpdateGpuDataIfNeeded(FRDGBuilder & GraphBuilder)
```

AST · строки 88–115

```
90 Если (bNeedsGpuDataUpdate == false)
92   Завершает вызов без значения
95 Объявляет — UE::TRWScopeLock ScopeLock(OwnerDI->BuiltTableDataGuard, SLT_ReadOnly);
97 Записывает в bNeedsGpuDataUpdate значение false
99 Объявляет — const bool bDataValue = OwnerDI->BuiltTableData.Num() > 0;
100 Объявляет — const int32 TableSizeBytes = bDataValue ? OwnerDI->BuiltTableData.Num() : GetBuiltTableEntrySize();
102 Записывает в BuiltTableDataLength значение TableSizeBytes / GetBuiltTableEntrySize()
103 Вызывает BuiltTableData.Initialize(GraphBuilder.RHICmdList, TEXT("NiagaraDataInterfaceArrayDistributionInt"), TableSizeBytes)
105 Объявляет — void* UploadMemory = GraphBuilder.RHICmdList.LockBuffer(BuiltTableData.Buffer, 0, TableSizeBytes, RLM_WriteOnly);
106 Если (OwnerDI->BuiltTableData.Num() > 0)
108   Вызывает FMemory::Memcpy(UploadMemory, OwnerDI->BuiltTableData.GetData(), TableSizeBytes)
110 Иначе
112   Вызывает FMemory::Memzero(UploadMemory, TableSizeBytes)
114 Вызывает GraphBuilder.RHICmdList.UnlockBuffer(BuiltTableData.Buffer)
```

<a id="sym-367595"></a>

## UNiagaraDataInterfaceArrayDistributionInt::UNiagaraDataInterfaceArrayDistributionInt

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayDistributionInt.cpp, строка 124 · function

```
UNiagaraDataInterfaceArrayDistributionInt::UNiagaraDataInterfaceArrayDistributionInt(FObjectInitializer const & ObjectInitializer)
```

AST · строки 124–131

```
125 Инициализирует — : Super(ObjectInitializer)
127 Объявляет — using namespace NDIArrayDistributionIntPrivate;
129 Вызывает Proxy.Reset(new FNDIProxy())
130 Записывает в GetProxyAs<FNDIProxy>()->OwnerDI значение this
```

<a id="sym-367596"></a>

## UNiagaraDataInterfaceArrayDistributionInt::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayDistributionInt.cpp, строка 133 · function

```
void UNiagaraDataInterfaceArrayDistributionInt::PostInitProperties()
```

AST · строки 133–143

```
135 Вызывает Super::PostInitProperties()
138 Если (HasAnyFlags(RF_ClassDefaultObject))
140   Объявляет — ENiagaraTypeRegistryFlags Flags = ENiagaraTypeRegistryFlags::AllowAnyVariable | ENiagaraTypeRegistryFlags::AllowParameter;
141   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(GetClass()), Flags)
```

<a id="sym-367597"></a>

## UNiagaraDataInterfaceArrayDistributionInt::PostLoad

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayDistributionInt.cpp, строка 145 · function

```
void UNiagaraDataInterfaceArrayDistributionInt::PostLoad()
```

AST · строки 145–151

```
147 Вызывает Super::PostLoad()
148 Ветка препроцессора — #if WITH_EDITORONLY_DATA
149   Вызывает BuildTableData()
```

<a id="sym-367598"></a>

## UNiagaraDataInterfaceArrayDistributionInt::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayDistributionInt.cpp, строка 154 · function

```
void UNiagaraDataInterfaceArrayDistributionInt::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 154–158

```
156 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
157 Вызывает BuildTableData()
```

<a id="sym-367599"></a>

## UNiagaraDataInterfaceArrayDistributionInt::Equals

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayDistributionInt.cpp, строка 161 · function

```
bool UNiagaraDataInterfaceArrayDistributionInt::Equals(const UNiagaraDataInterface * InOther) const
```

AST · строки 161–169

```
163 Объявляет — using namespace NDIArrayDistributionIntPrivate;
165 Объявляет — const UNiagaraDataInterfaceArrayDistributionInt* Other = CastChecked<const UNiagaraDataInterfaceArrayDistributionInt>(InOther);
166 Возвращает Super::Equals(Other) && Other->ArrayData == ArrayData
```

<a id="sym-367600"></a>

## UNiagaraDataInterfaceArrayDistributionInt::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayDistributionInt.cpp, строка 171 · function

```
bool UNiagaraDataInterfaceArrayDistributionInt::CopyToInternal(UNiagaraDataInterface * InDestination) const
```

AST · строки 171–184

```
173 Объявляет — using namespace NDIArrayDistributionIntPrivate;
175 Если (!Super::CopyToInternal(InDestination))
177   Возвращает false
180 Объявляет — UNiagaraDataInterfaceArrayDistributionInt* Destination = CastChecked<UNiagaraDataInterfaceArrayDistributionInt>(InDestination);
181 Записывает в Destination->ArrayData значение ArrayData
182 Вызывает Destination->BuildTableData()
183 Возвращает true
```

<a id="sym-367601"></a>

## UNiagaraDataInterfaceArrayDistributionInt::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayDistributionInt.cpp, строка 187 · function

```
void UNiagaraDataInterfaceArrayDistributionInt::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

AST · строки 187–212

```
189 Объявляет — using namespace NDIArrayDistributionIntPrivate;
191 Объявляет — FNiagaraFunctionSignature DefaultImmutableSig;
192 Записывает в DefaultImmutableSig.bMemberFunction значение true
193 Записывает в DefaultImmutableSig.bRequiresContext значение false
194 Записывает в DefaultImmutableSig.bSupportsCPU значение true
195 Записывает в DefaultImmutableSig.bSupportsGPU значение true
196 Вызывает DefaultImmutableSig.Inputs.Emplace(FNiagaraTypeDefinition(UNiagaraDataInterfaceArrayDistributionInt::StaticClass()), TEXT("Distribution Int Array"))
198 Вызывает FNiagaraDataInterfaceArrayImplInternal::GetImmutableFunctions(OutFunctions, DefaultImmutableSig, FNiagaraTypeDefinition(FNDIDistributionIntArrayEntry::StaticStruct()))
200 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.Add_GetRef(DefaultImmutableSig);
201 Записывает в Sig.Name значение NAME_GetProbabilityAlias
202 Вызывает Sig.Inputs.Emplace(FNiagaraTypeDefinition::GetIntDef(), TEXT("Index"))
203 Вызывает Sig.Outputs.Emplace(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Probability"))
204 Вызывает Sig.Outputs.Emplace(FNiagaraTypeDefinition::GetIntDef(), TEXT("Alias"))
207 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.Add_GetRef(DefaultImmutableSig);
208 Записывает в Sig.Name значение NAME_GetRandomValue
209 Вызывает Sig.Inputs.Emplace(FNiagaraTypeDefinition(FNiagaraRandInfo::StaticStruct()), TEXT("RandomInfo"))
210 Вызывает Sig.Outputs.Emplace(FNiagaraTypeDefinition::GetIntDef(), TEXT("Value"))
```

<a id="sym-367602"></a>

## UNiagaraDataInterfaceArrayDistributionInt::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayDistributionInt.cpp, строка 215 · function

```
void UNiagaraDataInterfaceArrayDistributionInt::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

AST · строки 215–243

```
217 Объявляет — using namespace NDIArrayDistributionIntPrivate;
219 Если (BindingInfo.Name == FNiagaraDataInterfaceArrayImplInternal::Function_LengthName)
221   Записывает в OutFunc значение FVMExternalFunction::CreateUObject(this, &UNiagaraDataInterfaceArrayDistributionInt::VMLength)
223 Иначе
223   Если (BindingInfo.Name == FNiagaraDataInterfaceArrayImplInternal::Function_IsValidIndexName)
225     Записывает в OutFunc значение FVMExternalFunction::CreateUObject(this, &UNiagaraDataInterfaceArrayDistributionInt::VMIsValidIndex)
227   Иначе
227     Если (BindingInfo.Name == FNiagaraDataInterfaceArrayImplInternal::Function_LastIndexName)
229       Записывает в OutFunc значение FVMExternalFunction::CreateUObject(this, &UNiagaraDataInterfaceArrayDistributionInt::VMGetLastIndex)
231     Иначе
231       Если (BindingInfo.Name == FNiagaraDataInterfaceArrayImplInternal::Function_GetName)
233         Записывает в OutFunc значение FVMExternalFunction::CreateUObject(this, &UNiagaraDataInterfaceArrayDistributionInt::VMGet)
235       Иначе
235         Если (BindingInfo.Name == NDIArrayDistributionIntPrivate::NAME_GetProbabilityAlias)
237           Записывает в OutFunc значение FVMExternalFunction::CreateUObject(this, &UNiagaraDataInterfaceArrayDistributionInt::VMGetProbAlias)
239         Иначе
239           Если (BindingInfo.Name == NDIArrayDistributionIntPrivate::NAME_GetRandomValue)
241             Записывает в OutFunc значение FVMExternalFunction::CreateUObject(this, &UNiagaraDataInterfaceArrayDistributionInt::VMGetRandomValue)
```

<a id="sym-367603"></a>

## UNiagaraDataInterfaceArrayDistributionInt::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayDistributionInt.cpp, строка 246 · function

```
void UNiagaraDataInterfaceArrayDistributionInt::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

AST · строки 246–255

```
248 Объявляет — using namespace NDIArrayDistributionIntPrivate;
250 Объявляет — const TMap<FString, FStringFormatArg> TemplateArgs = { {TEXT("ParameterName"), ParamInfo.DataInterfaceHLSLSymbol}, };
254 Вызывает AppendTemplateHLSL(OutHLSL, TemplateShaderFilePath, TemplateArgs)
```

<a id="sym-367604"></a>

## UNiagaraDataInterfaceArrayDistributionInt::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayDistributionInt.cpp, строка 257 · function

```
bool UNiagaraDataInterfaceArrayDistributionInt::GetFunctionHLSL(const FNiagaraDataInterfaceHlslGenerationContext & HlslGenContext,FString & OutHLSL)
```

AST · строки 257–262

```
259 Объявляет — using namespace NDIArrayDistributionIntPrivate;
261 Возвращает true
```

<a id="sym-367605"></a>

## UNiagaraDataInterfaceArrayDistributionInt::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayDistributionInt.cpp, строка 264 · function

```
bool UNiagaraDataInterfaceArrayDistributionInt::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

AST · строки 264–271

```
266 Объявляет — using namespace NDIArrayDistributionIntPrivate;
268 Объявляет — bool bSuccess = Super::AppendCompileHash(InVisitor);
269 Вызывает InVisitor->UpdateShaderFile(TemplateShaderFilePath)
270 Возвращает bSuccess
```

<a id="sym-367606"></a>

## UNiagaraDataInterfaceArrayDistributionInt::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayDistributionInt.cpp, строка 274 · function

```
void UNiagaraDataInterfaceArrayDistributionInt::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

AST · строки 274–279

```
276 Объявляет — using namespace NDIArrayDistributionIntPrivate;
278 Вызывает ShaderParametersBuilder.AddNestedStruct<FShaderParameters>()
```

<a id="sym-367607"></a>

## UNiagaraDataInterfaceArrayDistributionInt::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayDistributionInt.cpp, строка 281 · function

```
void UNiagaraDataInterfaceArrayDistributionInt::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

AST · строки 281–291

```
283 Объявляет — using namespace NDIArrayDistributionIntPrivate;
285 Объявляет — FNDIProxy& DIProxy = Context.GetProxy<FNDIProxy>();
286 Вызывает DIProxy.UpdateGpuDataIfNeeded(Context.GetGraphBuilder())
288 Объявляет — FShaderParameters* ShaderParameters = Context.GetParameterNestedStruct<FShaderParameters>();
289 Записывает в ShaderParameters->Length значение DIProxy.BuiltTableDataLength
290 Записывает в ShaderParameters->BuiltTableData значение DIProxy.BuiltTableData.SRV
```

<a id="sym-367608"></a>

## UNiagaraDataInterfaceArrayDistributionInt::BuildTableData

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayDistributionInt.cpp, строка 293 · function

```
void UNiagaraDataInterfaceArrayDistributionInt::BuildTableData()
```

AST · строки 293–350

```
295 Объявляет — using namespace NDIArrayDistributionIntPrivate;
297 Операция — struct FArrayWeightedSampler : public FWeightedRandomSampler { FArrayWeightedSampler(TConstArrayView<FNDIDistributionIntArrayEntry> InArrayData) : ArrayData(InArrayData) { } virtual float GetWeights(TArray<float>& OutWeights) override { float SumWeights = 0.0f; OutWeights.SetNumUninitialized(ArrayData.Num()); for (int32 i = 0; i < ArrayData.Num(); ++i) { const FNDIDistributionIntArrayEntry& Entry = ArrayData[i]; OutWeights[i] = FMath::Max(Entry.Weight, UE_SMALL_NUMBER); SumWeights += OutWeights[i]; } return SumWeights; } TConstArrayView<FNDIDistributionIntArrayEntry> ArrayData; }
322 Объявляет — FArrayWeightedSampler ArraySampler(ArrayData);
323 Вызывает ArraySampler.Initialize()
325 Объявляет — TArray<uint8> NewBuiltTableData;
326 Вызывает NewBuiltTableData.SetNumUninitialized(FMath::Max(ArrayData.Num(), 1) * GetBuiltTableEntrySize())
328 Если (ArrayData.Num() > 0)
330   Вызывает NewBuiltTableData.SetNumUninitialized(ArrayData.Num() * GetBuiltTableEntrySize())
332   Цикл — for (int32 i = 0; i < ArrayData.Num(); ++i)
334     Объявляет — const float Prob = ArraySampler.GetProb()[i];
335     Объявляет — const int32 Alias = ArraySampler.GetAlias()[i];
336     Объявляет — const int32 Value = ArrayData[i].Value;
337     Объявляет — const float Weight = ArrayData[i].Weight;
338     Вызывает EncodeBuiltTableEntry(NewBuiltTableData, i, Prob, Alias, Value, Weight)
341 Иначе
343   Вызывает EncodeBuiltTableEntry(NewBuiltTableData, 0, 0.0f, 0, 0, 0.0f)
346 Объявляет — UE::TRWScopeLock ScopeLock(BuiltTableDataGuard, SLT_Write);
347 Вызывает Swap(BuiltTableData, NewBuiltTableData)
349 Записывает в GetProxyAs<FNDIProxy>()->bNeedsGpuDataUpdate значение true
```

<a id="sym-367609"></a>

## UNiagaraDataInterfaceArrayDistributionInt::BuildTableData::FArrayWeightedSampler::FArrayWeightedSampler

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayDistributionInt.cpp, строка 299 · function

```
UNiagaraDataInterfaceArrayDistributionInt::BuildTableData::FArrayWeightedSampler::FArrayWeightedSampler(TConstArrayView<FNDIDistributionIntArrayEntry> InArrayData)
```

AST · строки 299–302

```
300 Инициализирует — : ArrayData(InArrayData)
301 Пустое тело функции.
```

<a id="sym-367610"></a>

## UNiagaraDataInterfaceArrayDistributionInt::BuildTableData::FArrayWeightedSampler::GetWeights

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayDistributionInt.cpp, строка 304 · function

```
float UNiagaraDataInterfaceArrayDistributionInt::BuildTableData::FArrayWeightedSampler::GetWeights(TArray<float> & OutWeights)
```

AST · строки 304–317

```
306 Объявляет — float SumWeights = 0.0f;
308 Вызывает OutWeights.SetNumUninitialized(ArrayData.Num())
309 Цикл — for (int32 i = 0; i < ArrayData.Num(); ++i)
311   Объявляет — const FNDIDistributionIntArrayEntry& Entry = ArrayData[i];
312   Записывает в OutWeights[i] значение FMath::Max(Entry.Weight, UE_SMALL_NUMBER)
313   Обновляет SumWeights операцией += с OutWeights[i]
316 Возвращает SumWeights
```

<a id="sym-367611"></a>

## UNiagaraDataInterfaceArrayDistributionInt::GetBuiltTableLength

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayDistributionInt.cpp, строка 352 · function

```
int32 UNiagaraDataInterfaceArrayDistributionInt::GetBuiltTableLength() const
```

AST · строки 352–358

```
354 Объявляет — using namespace NDIArrayDistributionIntPrivate;
356 Объявляет — UE::TRWScopeLock ScopeLock(BuiltTableDataGuard, SLT_ReadOnly);
357 Возвращает BuiltTableData.Num() / GetBuiltTableEntrySize()
```

<a id="sym-367612"></a>

## UNiagaraDataInterfaceArrayDistributionInt::VMLength

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayDistributionInt.cpp, строка 360 · function

```
void UNiagaraDataInterfaceArrayDistributionInt::VMLength(FVectorVMExternalFunctionContext & Context) const
```

AST · строки 360–369

```
362 Объявляет — FNDIOutputParam<int32> OutLength(Context);
364 Объявляет — const int32 Length = GetBuiltTableLength();
365 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
367   Вызывает OutLength.SetAndAdvance(Length)
```

<a id="sym-367613"></a>

## UNiagaraDataInterfaceArrayDistributionInt::VMIsValidIndex

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayDistributionInt.cpp, строка 371 · function

```
void UNiagaraDataInterfaceArrayDistributionInt::VMIsValidIndex(FVectorVMExternalFunctionContext & Context) const
```

AST · строки 371–383

```
373 Объявляет — FNDIInputParam<int32> InIndex(Context);
374 Объявляет — FNDIOutputParam<bool> OutValid(Context);
376 Объявляет — const int32 Length = GetBuiltTableLength();
377 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
379   Объявляет — const int32 Index = InIndex.GetAndAdvance();
380   Объявляет — const bool bIsValid = Index >= 0 && Index < Length;
381   Вызывает OutValid.SetAndAdvance(bIsValid)
```

<a id="sym-367614"></a>

## UNiagaraDataInterfaceArrayDistributionInt::VMGetLastIndex

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayDistributionInt.cpp, строка 385 · function

```
void UNiagaraDataInterfaceArrayDistributionInt::VMGetLastIndex(FVectorVMExternalFunctionContext & Context) const
```

AST · строки 385–394

```
387 Объявляет — FNDIOutputParam<int32> OutLastIndex(Context);
389 Объявляет — const int32 LastIndex = GetBuiltTableLength() - 1;
390 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
392   Вызывает OutLastIndex.SetAndAdvance(LastIndex)
```

<a id="sym-367615"></a>

## UNiagaraDataInterfaceArrayDistributionInt::VMGet

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayDistributionInt.cpp, строка 396 · function

```
void UNiagaraDataInterfaceArrayDistributionInt::VMGet(FVectorVMExternalFunctionContext & Context) const
```

AST · строки 396–418

```
398 Объявляет — using namespace NDIArrayDistributionIntPrivate;
400 Объявляет — FNDIInputParam<int32> InIndex(Context);
401 Объявляет — FNDIOutputParam<int32> OutIndex(Context);
402 Объявляет — FNDIOutputParam<float> OutWeight(Context);
404 Объявляет — UE::TRWScopeLock ScopeLock(BuiltTableDataGuard, SLT_ReadOnly);
405 Объявляет — const int32 LengthMinusOne = GetBuiltTableLength() - 1;
406 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
408   Объявляет — const int32 Index = InIndex.GetAndAdvance();
409   Объявляет — const int32 ClampedIndex = FMath::Clamp(Index, 0, LengthMinusOne);
411   Объявляет — int32 EntryValue = 0;
412   Объявляет — float EntryWeight = 0.0f;
413   Вызывает DecodeTableDirect(BuiltTableData, ClampedIndex, EntryValue, EntryWeight)
415   Вызывает OutIndex.SetAndAdvance(EntryValue)
416   Вызывает OutWeight.SetAndAdvance(EntryWeight)
```

<a id="sym-367616"></a>

## UNiagaraDataInterfaceArrayDistributionInt::VMGetProbAlias

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayDistributionInt.cpp, строка 420 · function

```
void UNiagaraDataInterfaceArrayDistributionInt::VMGetProbAlias(FVectorVMExternalFunctionContext & Context) const
```

AST · строки 420–442

```
422 Объявляет — using namespace NDIArrayDistributionIntPrivate;
424 Объявляет — FNDIInputParam<int32> InIndex(Context);
425 Объявляет — FNDIOutputParam<float> OutProb(Context);
426 Объявляет — FNDIOutputParam<int32> OutAlias(Context);
428 Объявляет — UE::TRWScopeLock ScopeLock(BuiltTableDataGuard, SLT_ReadOnly);
429 Объявляет — const int32 LengthMinusOne = GetBuiltTableLength() - 1;
430 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
432   Объявляет — const int32 Index = InIndex.GetAndAdvance();
433   Объявляет — const int32 ClampedIndex = FMath::Clamp(Index, 0, LengthMinusOne);
435   Объявляет — float EntryProb = 0.0f;
436   Объявляет — int32 EntryAlias = 0;
437   Вызывает DecodeTableProbAlias(BuiltTableData, ClampedIndex, EntryProb, EntryAlias)
439   Вызывает OutProb.SetAndAdvance(EntryProb)
440   Вызывает OutAlias.SetAndAdvance(EntryAlias)
```

<a id="sym-367617"></a>

## UNiagaraDataInterfaceArrayDistributionInt::VMGetRandomValue

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayDistributionInt.cpp, строка 444 · function

```
void UNiagaraDataInterfaceArrayDistributionInt::VMGetRandomValue(FVectorVMExternalFunctionContext & Context) const
```

AST · строки 444–464

```
446 Объявляет — using namespace NDIArrayDistributionIntPrivate;
448 Объявляет — FNDIRandomHelper RandHelper(Context);
449 Объявляет — FNDIOutputParam<int32> OutValue(Context);
451 Объявляет — UE::TRWScopeLock ScopeLock(BuiltTableDataGuard, SLT_ReadOnly);
452 Объявляет — const int32 LengthMinusOne = GetBuiltTableLength() - 1;
453 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
455   Вызывает RandHelper.GetAndAdvance()
456   Объявляет — int32 Index = RandHelper.RandRange(i, 0, LengthMinusOne);
458   Объявляет — int32 EntryValue = 0;
459   Объявляет — float EntryWeight = 0.0f;
460   Вызывает DecodeTableIndirect(BuiltTableData, Index, RandHelper.RandRange(i, 0.0f, 1.0f), EntryValue, EntryWeight)
462   Вызывает OutValue.SetAndAdvance(EntryValue)
```

<a id="sym-367618"></a>

## UNiagaraDataInterfaceArrayDistributionInt::SetNiagaraArrayDistributionInt

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayDistributionInt.cpp, строка 466 · function

```
void UNiagaraDataInterfaceArrayDistributionInt::SetNiagaraArrayDistributionInt(UNiagaraComponent * NiagaraComponent,FName OverrideName,const TArray<FNDIDistributionIntArrayEntry> & InArrayData)
```

AST · строки 466–476

```
468 Объявляет — UNiagaraDataInterfaceArrayDistributionInt* ArrayDI = UNiagaraFunctionLibrary::GetDataInterface<UNiagaraDataInterfaceArrayDistributionInt>(NiagaraComponent, OverrideName);
469 Если (ArrayDI == nullptr)
471   Завершает вызов без значения
474 Записывает в ArrayDI->ArrayData значение InArrayData
475 Вызывает ArrayDI->BuildTableData()
```

<a id="sym-367619"></a>

## FNDIArrayImplHelper::GetTypeDefinition

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayMesh.cpp, строка 27 · function

```
const FNiagaraTypeDefinition FNDIArrayImplHelper::GetTypeDefinition()
```

AST · строки 27–27

```
27 Возвращает FNiagaraTypeDefinition(FNiagaraMeshRendererMeshPropertiesBase::StaticStruct())
```

<a id="sym-367620"></a>

## FNDIArrayImplHelper::GetDefaultValue

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayMesh.cpp, строка 28 · function

```
const FNiagaraMeshRendererMeshPropertiesBase FNDIArrayImplHelper::GetDefaultValue()
```

Возвращает результат FNiagaraMeshRendererMeshPropertiesBase без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает FNiagaraMeshRendererMeshPropertiesBase()
```

<a id="sym-367621"></a>

## FNDIArrayImplHelper::CopyCpuToCpuMemory

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayMesh.cpp, строка 30 · function

```
void FNDIArrayImplHelper::CopyCpuToCpuMemory(FNiagaraMeshRendererMeshPropertiesBase * Dest,const FNiagaraMeshRendererMeshPropertiesBase * Src,int32 NumElements)
```

AST · строки 30–33

```
32 Вызывает FMemory::Memcpy(Dest, Src, NumElements * sizeof(FNiagaraMeshRendererMeshPropertiesBase))
```

<a id="sym-367622"></a>

## FNDIArrayImplHelper::CopyCpuToCpuMemory

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayMesh.cpp, строка 35 · function

```
void FNDIArrayImplHelper::CopyCpuToCpuMemory(FNiagaraMeshRendererMeshPropertiesBase * Dest,UStaticMesh * const * Src,int32 NumElements)
```

AST · строки 35–42

```
37 Цикл — for (int32 i = 0; i < NumElements; ++i)
39   Записывает в Dest[i] значение FNiagaraMeshRendererMeshPropertiesBase()
40   Записывает в Dest[i].Mesh значение Src[i]
```

<a id="sym-367623"></a>

## FNDIArrayImplHelper::AppendValueToString

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayMesh.cpp, строка 44 · function

```
void FNDIArrayImplHelper::AppendValueToString(const FNiagaraMeshRendererMeshPropertiesBase & Value,FString & OutString)
```

AST · строки 44–47

```
46 Вызывает GetFNameSafe(Value.Mesh).AppendString(OutString)
```

<a id="sym-367624"></a>

## FNDIArrayImplHelper::IsNearlyEqual

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayMesh.cpp, строка 49 · function

```
bool FNDIArrayImplHelper::IsNearlyEqual(const FNiagaraMeshRendererMeshPropertiesBase & Lhs,const FNiagaraMeshRendererMeshPropertiesBase & Rhs,float Tolerance)
```

Возвращает результат Lhs.IsNearlyEqual с аргументами Rhs, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает Lhs.IsNearlyEqual(Rhs, Tolerance)
```

<a id="sym-367625"></a>

## NDIARRAY_GENERATE_IMPL

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayMesh.cpp, строка 55 · function

```
NDIARRAY_GENERATE_IMPL(UNiagaraDataInterfaceArrayMesh,FNiagaraMeshRendererMeshPropertiesBase,MeshData)
```

Границы Ctags · строки 55–62

```
60 Вызывает Super::PostLoad()
61 Вызывает AddMeshChangedDelegates()
```

<a id="sym-367626"></a>

## UNiagaraDataInterfaceArrayMesh::BeginDestroy

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayMesh.cpp, строка 64 · function

```
void UNiagaraDataInterfaceArrayMesh::BeginDestroy()
```

AST · строки 64–68

```
66 Вызывает RemoveMeshChangedDelegates()
67 Вызывает Super::BeginDestroy()
```

<a id="sym-367627"></a>

## UNiagaraDataInterfaceArrayMesh::PreEditChange

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayMesh.cpp, строка 70 · function

```
void UNiagaraDataInterfaceArrayMesh::PreEditChange(class FProperty * PropertyThatWillChange)
```

AST · строки 70–74

```
72 Вызывает RemoveMeshChangedDelegates()
73 Вызывает Super::PreEditChange(PropertyThatWillChange)
```

<a id="sym-367628"></a>

## UNiagaraDataInterfaceArrayMesh::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayMesh.cpp, строка 76 · function

```
void UNiagaraDataInterfaceArrayMesh::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 76–80

```
78 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
79 Вызывает AddMeshChangedDelegates()
```

<a id="sym-367629"></a>

## UNiagaraDataInterfaceArrayMesh::OnMeshChanged

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayMesh.cpp, строка 82 · function

```
void UNiagaraDataInterfaceArrayMesh::OnMeshChanged()
```

AST · строки 82–86

```
84 Объявляет — FProxyType* ArrayProxy = static_cast<FProxyType*>(GetProxy());
85 Вызывает ArrayProxy->RecreateRenderState()
```

<a id="sym-367630"></a>

## UNiagaraDataInterfaceArrayMesh::OnMeshPostBuild

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayMesh.cpp, строка 88 · function

```
void UNiagaraDataInterfaceArrayMesh::OnMeshPostBuild(UStaticMesh *)
```

Передаёт управление OnMeshChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает OnMeshChanged()
```

<a id="sym-367631"></a>

## UNiagaraDataInterfaceArrayMesh::OnAssetReimported

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayMesh.cpp, строка 93 · function

```
void UNiagaraDataInterfaceArrayMesh::OnAssetReimported(UObject * Object)
```

AST · строки 93–103

```
95 Перебор — for (const FNiagaraMeshRendererMeshPropertiesBase& MeshProperties : MeshData)
97   Если (MeshProperties.Mesh == Object)
99     Вызывает OnMeshChanged()
100     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-367632"></a>

## UNiagaraDataInterfaceArrayMesh::AddMeshChangedDelegates

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayMesh.cpp, строка 105 · function

```
void UNiagaraDataInterfaceArrayMesh::AddMeshChangedDelegates()
```

AST · строки 105–131

```
107 Если (!GIsEditor || HasAnyFlags(RF_ClassDefaultObject))
109   Завершает вызов без значения
112 Объявляет — bool bAnyAdded = false;
113 Перебор — for (const FNiagaraMeshRendererMeshPropertiesBase& MeshProperties : MeshData)
115   Если (MeshProperties.Mesh)
117     Вызывает MeshProperties.Mesh->GetOnMeshChanged().AddUObject(this, &UNiagaraDataInterfaceArrayMesh::OnMeshChanged)
118     Вызывает MeshProperties.Mesh->OnPreMeshBuild().AddUObject(this, &UNiagaraDataInterfaceArrayMesh::OnMeshPostBuild)
119     Вызывает MeshProperties.Mesh->OnPostMeshBuild().AddUObject(this, &UNiagaraDataInterfaceArrayMesh::OnMeshPostBuild)
120     Записывает в bAnyAdded значение true
124 Если (bAnyAdded)
126   Если (UImportSubsystem* ImportSubsystem = GEditor->GetEditorSubsystem<UImportSubsystem>())
128     Вызывает ImportSubsystem->OnAssetReimport.AddUObject(this, &UNiagaraDataInterfaceArrayMesh::OnAssetReimported)
```

<a id="sym-367633"></a>

## UNiagaraDataInterfaceArrayMesh::RemoveMeshChangedDelegates

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayMesh.cpp, строка 133 · function

```
void UNiagaraDataInterfaceArrayMesh::RemoveMeshChangedDelegates()
```

AST · строки 133–154

```
135 Если (!GIsEditor || HasAnyFlags(RF_ClassDefaultObject))
137   Завершает вызов без значения
140 Если (UImportSubsystem* ImportSubsystem = GEditor->GetEditorSubsystem<UImportSubsystem>())
142   Вызывает ImportSubsystem->OnAssetReimport.RemoveAll(this)
145 Перебор — for (const FNiagaraMeshRendererMeshPropertiesBase& MeshProperties : MeshData)
147   Если (MeshProperties.Mesh)
149     Вызывает MeshProperties.Mesh->GetOnMeshChanged().RemoveAll(this)
150     Вызывает MeshProperties.Mesh->OnPreMeshBuild().RemoveAll(this)
151     Вызывает MeshProperties.Mesh->OnPostMeshBuild().RemoveAll(this)
```

<a id="sym-367634"></a>

## UNiagaraDataInterfaceArrayMesh::ForEachMesh

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayMesh.cpp, строка 157 · function

```
void UNiagaraDataInterfaceArrayMesh::ForEachMesh(FNiagaraSystemInstance * SystemInstance,TFunction<void (int32)> NumMeshesDelegate,TFunction<void (const FNiagaraMeshRendererMeshProperties &)> IterateDelegate) const
```

AST · строки 157–184

```
159 Объявляет — const FNDIArrayInstanceData_GameThread<FNiagaraMeshRendererMeshPropertiesBase>* PerInstanceData = nullptr;
160 Если (SystemInstance)
162   Записывает в PerInstanceData значение GetProxyAs<FProxyType>()->GetPerInstanceData_GameThread(SystemInstance->GetId())
165 Объявляет — FProxyType::FReadArrayRef ArrayRef(this, PerInstanceData);
166 Если (NumMeshesDelegate.IsSet())
168   Вызывает NumMeshesDelegate(ArrayRef.GetArray().Num())
171 Если (IterateDelegate.IsSet())
173   Объявляет — FNiagaraMeshRendererMeshProperties MeshProperties;
174   Перебор — for (const FNiagaraMeshRendererMeshPropertiesBase& MeshEntry : ArrayRef.GetArray())
176     Записывает в MeshProperties.Mesh значение MeshEntry.Mesh
177     Записывает в MeshProperties.Scale значение MeshEntry.Scale
178     Записывает в MeshProperties.Rotation значение MeshEntry.Rotation
179     Записывает в MeshProperties.PivotOffset значение MeshEntry.PivotOffset
180     Записывает в MeshProperties.PivotOffsetSpace значение MeshEntry.PivotOffsetSpace
181     Вызывает IterateDelegate(MeshProperties)
```

<a id="sym-367635"></a>

## UNiagaraDataInterfaceArrayMesh::SetNiagaraArrayMesh

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayMesh.cpp, строка 186 · function

```
void UNiagaraDataInterfaceArrayMesh::SetNiagaraArrayMesh(UNiagaraComponent * NiagaraComponent,FName OverrideName,const TArray<FNiagaraMeshRendererMeshPropertiesBase> & ArrayData)
```

AST · строки 186–209

```
188 Если (UNiagaraDataInterfaceArrayMesh* ArrayDI = UNiagaraFunctionLibrary::GetDataInterface<UNiagaraDataInterfaceArrayMesh>(NiagaraComponent, OverrideName))
190   Ветка препроцессора — #if WITH_EDITORONLY_DATA
191     Вызывает ArrayDI->RemoveMeshChangedDelegates()
193   Объявляет — auto* ArrayProxy = static_cast<typename UNiagaraDataInterfaceArrayMesh::FProxyType*>(ArrayDI->GetProxy());
194   Вызывает ArrayProxy->SetArrayDataAndRecreateRenderState(MakeArrayView(ArrayData))
195   Ветка препроцессора — #if WITH_EDITORONLY_DATA
196     Вызывает ArrayDI->AddMeshChangedDelegates()
198   Ветка препроцессора — #if WITH_EDITOR
199     Вызывает ArrayDI->CreateAndSetVariant( NiagaraComponent, OverrideName, [ArrayData](UNiagaraDataInterfaceArray* VariantDI) { CastChecked<UNiagaraDataInterfaceArrayMesh>(VariantDI)->SetVariantArrayData(MakeConstArrayView(ArrayData)); } )
```

<a id="sym-367636"></a>

## UNiagaraDataInterfaceArrayMesh::SetNiagaraArrayMesh::__anon0c41d6260102

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayMesh.cpp, строка 203 · function

```
UNiagaraDataInterfaceArrayMesh::SetNiagaraArrayMesh::__anon0c41d6260102(UNiagaraDataInterfaceArray* VariantDI)
```

Лямбда AST · строки 203–205

```
202 Захват лямбды — [ArrayData]
204 Вызывает CastChecked<UNiagaraDataInterfaceArrayMesh>(VariantDI)->SetVariantArrayData(MakeConstArrayView(ArrayData))
```

<a id="sym-367637"></a>

## UNiagaraDataInterfaceArrayMesh::SetNiagaraArrayMeshSM

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayMesh.cpp, строка 211 · function

```
void UNiagaraDataInterfaceArrayMesh::SetNiagaraArrayMeshSM(UNiagaraComponent * NiagaraComponent,FName OverrideName,const TArray<UStaticMesh * > & ArrayData)
```

AST · строки 211–234

```
213 Если (UNiagaraDataInterfaceArrayMesh* ArrayDI = UNiagaraFunctionLibrary::GetDataInterface<UNiagaraDataInterfaceArrayMesh>(NiagaraComponent, OverrideName))
215   Ветка препроцессора — #if WITH_EDITORONLY_DATA
216     Вызывает ArrayDI->RemoveMeshChangedDelegates()
218   Объявляет — auto* ArrayProxy = static_cast<typename UNiagaraDataInterfaceArrayMesh::FProxyType*>(ArrayDI->GetProxy());
219   Вызывает ArrayProxy->SetArrayDataAndRecreateRenderState(MakeArrayView(ArrayData))
220   Ветка препроцессора — #if WITH_EDITORONLY_DATA
221     Вызывает ArrayDI->AddMeshChangedDelegates()
223   Ветка препроцессора — #if WITH_EDITOR
224     Вызывает ArrayDI->CreateAndSetVariant( NiagaraComponent, OverrideName, [ArrayData](UNiagaraDataInterfaceArray* VariantDI) { CastChecked<UNiagaraDataInterfaceArrayMesh>(VariantDI)->SetVariantArrayData(MakeConstArrayView(ArrayData)); } )
```

<a id="sym-367638"></a>

## UNiagaraDataInterfaceArrayMesh::SetNiagaraArrayMeshSM::__anon0c41d6260202

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceArrayMesh.cpp, строка 228 · function

```
UNiagaraDataInterfaceArrayMesh::SetNiagaraArrayMeshSM::__anon0c41d6260202(UNiagaraDataInterfaceArray* VariantDI)
```

Лямбда AST · строки 228–230

```
227 Захват лямбды — [ArrayData]
229 Вызывает CastChecked<UNiagaraDataInterfaceArrayMesh>(VariantDI)->SetVariantArrayData(MakeConstArrayView(ArrayData))
```

<a id="sym-367639"></a>

## NDIAsyncGpuTraceLocal::SHADER_PARAMETER

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceAsyncGpuTrace.cpp, строка 27 · prototype

```
FShaderParameters, NDIAsyncGpuTraceLocal::SHADER_PARAMETER(uint32,MaxRayTraceCount)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-367640"></a>

## FNiagaraDataIntefaceProxyAsyncGpuTrace::~FNiagaraDataIntefaceProxyAsyncGpuTrace

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceAsyncGpuTrace.cpp, строка 73 · function

```
FNiagaraDataIntefaceProxyAsyncGpuTrace::~FNiagaraDataIntefaceProxyAsyncGpuTrace()
```

AST · строки 73–75

```
74 Пустое тело функции.
```

<a id="sym-367641"></a>

## FNiagaraDataIntefaceProxyAsyncGpuTrace::PerInstanceDataPassedToRenderThreadSize

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceAsyncGpuTrace.cpp, строка 77 · function

```
int32 FNiagaraDataIntefaceProxyAsyncGpuTrace::PerInstanceDataPassedToRenderThreadSize() const
```

AST · строки 77–80

```
79 Возвращает 0
```

<a id="sym-367642"></a>

## FNiagaraDataIntefaceProxyAsyncGpuTrace::PreStage

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceAsyncGpuTrace.cpp, строка 82 · function

```
void FNiagaraDataIntefaceProxyAsyncGpuTrace::PreStage(const FNDIGpuComputePreStageContext & Context)
```

AST · строки 82–100

```
84 Вызывает FNiagaraDataInterfaceProxy::PreStage(Context)
86 Если (const FInstanceData* InstanceData_RT = SystemInstancesToProxyData_RT.Find(Context.GetSystemInstanceID()))
88   Если (InstanceData_RT->MaxTracesPerParticle > 0)
91     Объявляет — const int32 RayRequests = InstanceData_RT->MaxTracesPerParticle * Context.GetSimStageData().DestinationNumInstances;
92     Вызывает Context.GetComputeDispatchInterface().GetAsyncGpuTraceHelper().AddToDispatch( this, RayRequests, InstanceData_RT->MaxRetraces, InstanceData_RT->ProviderType )
```

<a id="sym-367643"></a>

## FNiagaraDataIntefaceProxyAsyncGpuTrace::RequiresPreStageFinalize

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceAsyncGpuTrace.cpp, строка 102 · function

```
bool FNiagaraDataIntefaceProxyAsyncGpuTrace::RequiresPreStageFinalize() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 102–105

```
104 Возвращает true
```

<a id="sym-367644"></a>

## FNiagaraDataIntefaceProxyAsyncGpuTrace::FinalizePreStage

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceAsyncGpuTrace.cpp, строка 107 · function

```
void FNiagaraDataIntefaceProxyAsyncGpuTrace::FinalizePreStage(FRDGBuilder & GraphBuilder,const FNiagaraGpuComputeDispatchInterface & ComputeDispatchInterface)
```

AST · строки 107–118

```
109 Объявляет — FNiagaraAsyncGpuTraceHelper& TraceHelper = ComputeDispatchInterface.GetAsyncGpuTraceHelper();
110 Если (SystemInstancesToProxyData_RT.Num())
112   Вызывает TraceHelper.BuildDispatch(GraphBuilder.RHICmdList, this)
114 Иначе
116   Вызывает TraceHelper.BuildDummyDispatch(GraphBuilder.RHICmdList)
```

<a id="sym-367645"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::UNiagaraDataInterfaceAsyncGpuTrace

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceAsyncGpuTrace.cpp, строка 125 · function

```
UNiagaraDataInterfaceAsyncGpuTrace::UNiagaraDataInterfaceAsyncGpuTrace(FObjectInitializer const & ObjectInitializer)
```

AST · строки 125–129

```
126 Инициализирует — : Super(ObjectInitializer)
128 Вызывает Proxy.Reset(new FNiagaraDataIntefaceProxyAsyncGpuTrace())
```

<a id="sym-367646"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceAsyncGpuTrace.cpp, строка 131 · function

```
int32 UNiagaraDataInterfaceAsyncGpuTrace::PerInstanceDataSize() const
```

Возвращает результат sizeof с аргументами NDIAsyncGpuTraceLocal::FPerInstanceData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает sizeof(NDIAsyncGpuTraceLocal::FPerInstanceData)
```

<a id="sym-367647"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceAsyncGpuTrace.cpp, строка 136 · function

```
bool UNiagaraDataInterfaceAsyncGpuTrace::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * InSystemInstance)
```

AST · строки 136–193

```
138 Объявляет — NDIAsyncGpuTraceLocal::FPerInstanceData* PIData = new (PerInstanceData) NDIAsyncGpuTraceLocal::FPerInstanceData;
139 Записывает в PIData->InstanceID значение InSystemInstance->GetId()
140 Записывает в PIData->RequiresAsyncTraces значение false
142 Если (TraceProvider == ENDICollisionQuery_AsyncGpuTraceProvider::None)
144   Возвращает true
147 Вызывает FNiagaraDataInterfaceUtilities::ForEachGpuFunction(this, InSystemInstance, [&](const UNiagaraScript* Script, const FNiagaraDataInterfaceGeneratedFunction& Function) { if (Function.DefinitionName == NDIAsyncGpuTraceLocal::IssueAsyncRayTraceName || Function.DefinitionName == NDIAsyncGpuTraceLocal::CreateAsyncRayTraceName || Function.DefinitionName == NDIAsyncGpuTraceLocal::ReserveAsyncRayTraceName || Function.DefinitionName == NDIAsyncGpuTraceLocal::ReadAsyncRayTraceName) { PIData->RequiresAsyncTraces = true; } return !PIData->RequiresAsyncTraces; })
160 Записывает в PIData->ProviderType значение FNiagaraAsyncGpuTraceProvider::ResolveSupportedType(TraceProvider, GetDefault<UNiagaraSettings>()->NDICollisionQuery_AsyncGpuTraceProviderOrder)
163 Если (PIData->ProviderType == ENDICollisionQuery_AsyncGpuTraceProvider::None)
165   Вызывает UE_LOGF(LogNiagara, Warning, "Failed to find a supported provider when initializing %ls with TraceProvider = %ls.  Failed to initialize System %ls.", *GetPathNameSafe(this), *StaticEnum<ENDICollisionQuery_AsyncGpuTraceProvider::Type>()->GetDisplayValueAsText(TraceProvider).ToString(), *GetPathNameSafe(InSystemInstance->GetSystem()))
169   Возвращает false
172 Если (PIData->RequiresAsyncTraces && MaxTracesPerParticle)
175   Объявляет — FNiagaraDataIntefaceProxyAsyncGpuTrace* RT_Proxy = GetProxyAs<FNiagaraDataIntefaceProxyAsyncGpuTrace>();
176   Вызывает ENQUEUE_RENDER_COMMAND(FUpdateData)( [RT_Proxy, RT_MaxTraceCount = MaxTracesPerParticle, RT_MaxRetraceCount = MaxRetraces, RT_ProviderType = PIData->ProviderType, RT_InstanceID = InSystemInstance->GetId()](FRHICommandListImmediate& RHICmdList) { check(!RT_Proxy->SystemInstancesToProxyData_RT.Contains(RT_InstanceID)); FNiagaraDataIntefaceProxyAsyncGpuTrace::FInstanceData& TargetData = RT_Proxy->SystemInstancesToProxyData_RT.Add(RT_InstanceID); TargetData.MaxTracesPerParticle = RT_MaxTraceCount; TargetData.MaxRetraces = RT_MaxRetraceCount; TargetData.ProviderType = RT_ProviderType; })
192 Возвращает true
```

<a id="sym-367648"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::InitPerInstanceData::__anona75a85130102

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceAsyncGpuTrace.cpp, строка 148 · function

```
UNiagaraDataInterfaceAsyncGpuTrace::InitPerInstanceData::__anona75a85130102(const UNiagaraScript* Script, const FNiagaraDataInterfaceGeneratedFunction& Function)
```

Лямбда AST · строки 148–158

```
147 Захват лямбды — [&]
149 Если (Function.DefinitionName == NDIAsyncGpuTraceLocal::IssueAsyncRayTraceName || Function.DefinitionName == NDIAsyncGpuTraceLocal::CreateAsyncRayTraceName || Function.DefinitionName == NDIAsyncGpuTraceLocal::ReserveAsyncRayTraceName || Function.DefinitionName == NDIAsyncGpuTraceLocal::ReadAsyncRayTraceName)
154   Записывает в PIData->RequiresAsyncTraces значение true
157 Возвращает !PIData->RequiresAsyncTraces
```

<a id="sym-367649"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::InitPerInstanceData::__anona75a85130202

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceAsyncGpuTrace.cpp, строка 182 · function

```
UNiagaraDataInterfaceAsyncGpuTrace::InitPerInstanceData::__anona75a85130202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 182–189

```
177 Захват лямбды — [RT_Proxy, RT_MaxTraceCount = MaxTracesPerParticle, RT_MaxRetraceCount = MaxRetraces, RT_ProviderType = PIData->ProviderType, RT_InstanceID = InSystemInstance->GetId()]
183 Вызывает check(!RT_Proxy->SystemInstancesToProxyData_RT.Contains(RT_InstanceID))
184 Объявляет — FNiagaraDataIntefaceProxyAsyncGpuTrace::FInstanceData& TargetData = RT_Proxy->SystemInstancesToProxyData_RT.Add(RT_InstanceID);
186 Записывает в TargetData.MaxTracesPerParticle значение RT_MaxTraceCount
187 Записывает в TargetData.MaxRetraces значение RT_MaxRetraceCount
188 Записывает в TargetData.ProviderType значение RT_ProviderType
```

<a id="sym-367650"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceAsyncGpuTrace.cpp, строка 195 · function

```
void UNiagaraDataInterfaceAsyncGpuTrace::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * InSystemInstance)
```

AST · строки 195–206

```
197 Объявляет — NDIAsyncGpuTraceLocal::FPerInstanceData* PIData = reinterpret_cast<NDIAsyncGpuTraceLocal::FPerInstanceData*>(PerInstanceData);
198 Вызывает PIData->~FPerInstanceData()
200 Объявляет — FNiagaraDataIntefaceProxyAsyncGpuTrace* RT_Proxy = GetProxyAs<FNiagaraDataIntefaceProxyAsyncGpuTrace>();
201 Вызывает ENQUEUE_RENDER_COMMAND(FNiagaraDIDestroyInstanceData) ( [RT_Proxy, RT_InstanceID = InSystemInstance->GetId()](FRHICommandListImmediate& CmdList) { RT_Proxy->SystemInstancesToProxyData_RT.Remove(RT_InstanceID); })
```

<a id="sym-367651"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::DestroyPerInstanceData::__anona75a85130302

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceAsyncGpuTrace.cpp, строка 203 · function

```
UNiagaraDataInterfaceAsyncGpuTrace::DestroyPerInstanceData::__anona75a85130302(FRHICommandListImmediate& CmdList)
```

Лямбда AST · строки 203–205

```
202 Захват лямбды — [RT_Proxy, RT_InstanceID = InSystemInstance->GetId()]
204 Вызывает RT_Proxy->SystemInstancesToProxyData_RT.Remove(RT_InstanceID)
```

<a id="sym-367652"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceAsyncGpuTrace.cpp, строка 208 · function

```
void UNiagaraDataInterfaceAsyncGpuTrace::PostInitProperties()
```

AST · строки 208–218

```
210 Вызывает Super::PostInitProperties()
213 Если (HasAnyFlags(RF_ClassDefaultObject))
215   Объявляет — ENiagaraTypeRegistryFlags Flags = ENiagaraTypeRegistryFlags::AllowAnyVariable | ENiagaraTypeRegistryFlags::AllowParameter;
216   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(GetClass()), Flags)
```

<a id="sym-367653"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::PostLoad

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceAsyncGpuTrace.cpp, строка 220 · function

```
void UNiagaraDataInterfaceAsyncGpuTrace::PostLoad()
```

AST · строки 220–225

```
222 Вызывает Super::PostLoad()
224 Вызывает MarkRenderDataDirty()
```

<a id="sym-367654"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceAsyncGpuTrace.cpp, строка 228 · function

```
void UNiagaraDataInterfaceAsyncGpuTrace::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

AST · строки 228–327

```
230 Объявляет — const FText RayTraceStartWorldDescription = LOCTEXT("TraceStartWorldDescription", "Ray starting point in world space");
231 Объявляет — const FText RayTraceEndWorldDescription = LOCTEXT("TraceEndWorldDescription", "Ray end point in world space");
232 Объявляет — const FText CollisionGroupDescription = LOCTEXT("CollisionGroupDescription", "Collision group index of the primitives we wish to skip");
233 Объявляет — const FText QueryIDDescription = LOCTEXT("QueryIDDescription", "Unique (for this frame) index of the query being enqueued (used in subsequent frames to retrieve results).");
234 Объявляет — const FText CollisionPosWorldDescription = LOCTEXT("CollisionPosWorldDescription", "If the collision is valid, this returns the location of the blocking hit.");
235 Объявляет — const FText CollisionNormalDescription = LOCTEXT("CollisionNormalDescription", "The surface normal of the world geometry at the point of intersection");
236 Объявляет — const FText PreviousFrameQueryIDDescription = LOCTEXT("PreviousFrameQueryIDDescription", "The query ID returned from the last frame's async trace call.\nRegardless if it is a valid ID or not this function call with issue a new async line trace, but it will only return results with a valid ID.");
237 Объявляет — const FText ExperimentalMessage = LOCTEXT("AsyncRayTraceExperimental", "Feature remains in an experimental stage, with some features (eg. collision groups) limited to a subset of the providers.");
239 Объявляет — FNiagaraVariable CollisionGroupVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("CollisionGroup"));
240 Вызывает CollisionGroupVariable.SetValue(INDEX_NONE)
243 Объявляет — const FText IssueValidDescription = LOCTEXT("IssueValidDescription", "Returns true if the query was issued");
245 Объявляет — FNiagaraFunctionSignature& IssueRayTrace = OutFunctions.AddDefaulted_GetRef();
246 Записывает в IssueRayTrace.Name значение NDIAsyncGpuTraceLocal::IssueAsyncRayTraceName
247 Записывает в IssueRayTrace.bRequiresExecPin значение true
248 Записывает в IssueRayTrace.bMemberFunction значение true
249 Записывает в IssueRayTrace.bSupportsCPU значение false
250 Записывает в IssueRayTrace.bExperimental значение true
251 Ветка препроцессора — #if WITH_EDITORONLY_DATA
252   Записывает в IssueRayTrace.FunctionVersion значение FNiagaraAsyncGpuTraceDIFunctionVersion::LatestVersion
253   Записывает в IssueRayTrace.Description значение LOCTEXT("IssueAsyncRayTraceDescription", "Enqueues a GPU raytrace with the result being available the following frame")
254   Записывает в IssueRayTrace.ExperimentalMessage значение ExperimentalMessage
256 Вызывает IssueRayTrace.AddInput(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("AsyncGpuTrace")))
257 Вызывает IssueRayTrace.Inputs.Emplace_GetRef(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Execute")).SetValue(true)
258 Вызывает IssueRayTrace.AddInput(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("QueryID")), QueryIDDescription)
259 Вызывает IssueRayTrace.AddInput(FNiagaraVariable(FNiagaraTypeDefinition::GetPositionDef(), TEXT("TraceStartWorld")), RayTraceStartWorldDescription)
260 Вызывает IssueRayTrace.AddInput(FNiagaraVariable(FNiagaraTypeDefinition::GetPositionDef(), TEXT("TraceEndWorld")), RayTraceEndWorldDescription)
261 Вызывает IssueRayTrace.AddInput(CollisionGroupVariable, CollisionGroupDescription)
262 Вызывает IssueRayTrace.AddOutput(FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("IsQueryValid")), IssueValidDescription)
266 Объявляет — const FText CreateValidDescription = LOCTEXT("CreateValidDescription", "Returns true if the query was created");
268 Объявляет — FNiagaraFunctionSignature& CreateRayTrace = OutFunctions.AddDefaulted_GetRef();
269 Записывает в CreateRayTrace.Name значение NDIAsyncGpuTraceLocal::CreateAsyncRayTraceName
270 Записывает в CreateRayTrace.bRequiresExecPin значение true
271 Записывает в CreateRayTrace.bMemberFunction значение true
272 Записывает в CreateRayTrace.bSupportsCPU значение false
273 Записывает в CreateRayTrace.bExperimental значение true
274 Записывает в CreateRayTrace.FunctionVersion значение FNiagaraAsyncGpuTraceDIFunctionVersion::LatestVersion
275 Записывает в CreateRayTrace.Description значение LOCTEXT("CreateAsyncRayTraceDescription", "Creates a GPU raytrace with the result being available the following frame (index is returned)")
276 Записывает в CreateRayTrace.ExperimentalMessage значение ExperimentalMessage
277 Вызывает CreateRayTrace.AddInput(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("AsyncGpuTrace")))
278 Вызывает CreateRayTrace.Inputs.Emplace_GetRef(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Execute")).SetValue(true)
279 Вызывает CreateRayTrace.AddInput(FNiagaraVariable(FNiagaraTypeDefinition::GetPositionDef(), TEXT("TraceStartWorld")), RayTraceStartWorldDescription)
280 Вызывает CreateRayTrace.AddInput(FNiagaraVariable(FNiagaraTypeDefinition::GetPositionDef(), TEXT("TraceEndWorld")), RayTraceEndWorldDescription)
281 Вызывает CreateRayTrace.AddInput(CollisionGroupVariable, CollisionGroupDescription)
282 Вызывает CreateRayTrace.AddOutput(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("QueryID")), QueryIDDescription)
283 Вызывает CreateRayTrace.AddOutput(FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("IsQueryValid")), CreateValidDescription)
287 Объявляет — const FText TraceCountDescription = LOCTEXT("QueryIDDescription2", "Number of async raytrace requests to be reserved");
288 Объявляет — const FText FirstQueryIDValidDescription = LOCTEXT("FirstQueryIDValidDescription", "The first index in the block reserved through this call");
289 Объявляет — const FText ReserveValidDescription = LOCTEXT("ReserveValidDescription", "Returns true if the requested indices were reserved");
291 Объявляет — FNiagaraFunctionSignature& ReserveRayTrace = OutFunctions.AddDefaulted_GetRef();
292 Записывает в ReserveRayTrace.Name значение NDIAsyncGpuTraceLocal::ReserveAsyncRayTraceName
293 Записывает в ReserveRayTrace.bRequiresExecPin значение true
294 Записывает в ReserveRayTrace.bMemberFunction значение true
295 Записывает в ReserveRayTrace.bSupportsCPU значение false
296 Записывает в ReserveRayTrace.bExperimental значение true
297 Записывает в ReserveRayTrace.FunctionVersion значение FNiagaraAsyncGpuTraceDIFunctionVersion::LatestVersion
298 Записывает в ReserveRayTrace.Description значение LOCTEXT("ReserveAsyncRayTraceDescription", "Reserves a number of ray trace request slots")
299 Записывает в ReserveRayTrace.ExperimentalMessage значение ExperimentalMessage
300 Вызывает ReserveRayTrace.AddInput(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("AsyncGpuTrace")))
301 Вызывает ReserveRayTrace.Inputs.Emplace_GetRef(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Execute")).SetValue(true)
302 Вызывает ReserveRayTrace.AddInput(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("TraceCount")), TraceCountDescription)
303 Вызывает ReserveRayTrace.AddOutput(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("FirstQueryID")), FirstQueryIDValidDescription)
304 Вызывает ReserveRayTrace.AddOutput(FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("IsQueryValid")), ReserveValidDescription)
308 Объявляет — const FText CollisionValidDescription = LOCTEXT("AsyncCollisionValidDescription", "Returns true if the a Hit was encountered");
309 Объявляет — const FText CollisionDistanceDescription = LOCTEXT("CollisionDistanceDescription", "The distance in world space from the ray starting point to the intersection");
311 Объявляет — FNiagaraFunctionSignature& ReadRayTrace = OutFunctions.AddDefaulted_GetRef();
312 Записывает в ReadRayTrace.Name значение NDIAsyncGpuTraceLocal::ReadAsyncRayTraceName
313 Записывает в ReadRayTrace.bMemberFunction значение true
314 Записывает в ReadRayTrace.bSupportsCPU значение false
315 Записывает в ReadRayTrace.bExperimental значение true
316 Записывает в ReadRayTrace.FunctionVersion значение FNiagaraAsyncGpuTraceDIFunctionVersion::LatestVersion
317 Записывает в ReadRayTrace.Description значение LOCTEXT("ReadAsyncRayTraceDescription", "Reads the results of a previously enqueued GPU ray trace")
318 Записывает в ReadRayTrace.ExperimentalMessage значение ExperimentalMessage
319 Вызывает ReadRayTrace.AddInput(FNiagaraVariable(FNiagaraTypeDefinition(GetClass()), TEXT("AsyncGpuTrace")))
320 Вызывает ReadRayTrace.Inputs.Emplace_GetRef(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Execute")).SetValue(true)
321 Вызывает ReadRayTrace.AddInput(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("PreviousFrameQueryID")), PreviousFrameQueryIDDescription)
322 Вызывает ReadRayTrace.AddOutput(FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("CollisionValid")), CollisionValidDescription)
323 Вызывает ReadRayTrace.AddOutput(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("CollisionDistance")), CollisionDistanceDescription)
324 Вызывает ReadRayTrace.AddOutput(FNiagaraVariable(FNiagaraTypeDefinition::GetPositionDef(), TEXT("CollisionPosWorld")), CollisionPosWorldDescription)
325 Вызывает ReadRayTrace.AddOutput(FNiagaraVariable(FNiagaraTypeDefinition::GetVec3Def(), TEXT("CollisionNormal")), CollisionNormalDescription)
```

<a id="sym-367655"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::RequiresGlobalDistanceField

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceAsyncGpuTrace.cpp, строка 330 · function

```
bool UNiagaraDataInterfaceAsyncGpuTrace::RequiresGlobalDistanceField() const
```

Возвращает результат FNiagaraAsyncGpuTraceHelper::RequiresGlobalDistanceField с аргументами TraceProvider. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–333

```
332 Возвращает FNiagaraAsyncGpuTraceHelper::RequiresGlobalDistanceField(TraceProvider)
```

<a id="sym-367656"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::RequiresRayTracingScene

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceAsyncGpuTrace.cpp, строка 335 · function

```
bool UNiagaraDataInterfaceAsyncGpuTrace::RequiresRayTracingScene() const
```

Возвращает результат FNiagaraAsyncGpuTraceHelper::RequiresRayTracingScene с аргументами TraceProvider. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–338

```
337 Возвращает FNiagaraAsyncGpuTraceHelper::RequiresRayTracingScene(TraceProvider)
```

<a id="sym-367657"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceAsyncGpuTrace.cpp, строка 341 · function

```
bool UNiagaraDataInterfaceAsyncGpuTrace::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

AST · строки 341–352

```
343 Если ( (FunctionInfo.DefinitionName == NDIAsyncGpuTraceLocal::IssueAsyncRayTraceName) || (FunctionInfo.DefinitionName == NDIAsyncGpuTraceLocal::CreateAsyncRayTraceName) || (FunctionInfo.DefinitionName == NDIAsyncGpuTraceLocal::ReserveAsyncRayTraceName) || (FunctionInfo.DefinitionName == NDIAsyncGpuTraceLocal::ReadAsyncRayTraceName) )
348   Возвращает true
351 Возвращает false
```

<a id="sym-367658"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::UpgradeFunctionCall

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceAsyncGpuTrace.cpp, строка 354 · function

```
bool UNiagaraDataInterfaceAsyncGpuTrace::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

AST · строки 354–372

```
357 Если (FunctionSignature.FunctionVersion < FNiagaraAsyncGpuTraceDIFunctionVersion::LatestVersion)
359   Объявляет — TArray<FNiagaraFunctionSignature> AllFunctions;
360   Вызывает GetFunctionsInternal(AllFunctions)
361   Перебор — for (const FNiagaraFunctionSignature& Sig : AllFunctions)
363     Если (FunctionSignature.Name == Sig.Name)
365       Записывает в FunctionSignature значение Sig
366       Возвращает true
371 Возвращает false
```

<a id="sym-367659"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceAsyncGpuTrace.cpp, строка 374 · function

```
void UNiagaraDataInterfaceAsyncGpuTrace::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

AST · строки 374–382

```
376 Объявляет — const TMap<FString, FStringFormatArg> TemplateArgs = { {TEXT("ParameterName"), ParamInfo.DataInterfaceHLSLSymbol}, };
381 Вызывает AppendTemplateHLSL(OutHLSL, NDIAsyncGpuTraceLocal::TemplateShaderFile, TemplateArgs)
```

<a id="sym-367660"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::GetCommonHLSL

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceAsyncGpuTrace.cpp, строка 384 · function

```
void UNiagaraDataInterfaceAsyncGpuTrace::GetCommonHLSL(FString & OutHlsl)
```

AST · строки 384–387

```
386 Вызывает OutHlsl.Appendf(TEXT("#include \"%s\"\n"), NDIAsyncGpuTraceLocal::CommonShaderFile)
```

<a id="sym-367661"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceAsyncGpuTrace.cpp, строка 389 · function

```
bool UNiagaraDataInterfaceAsyncGpuTrace::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

AST · строки 389–401

```
391 Если (!Super::AppendCompileHash(InVisitor))
393   Возвращает false
396 Вызывает InVisitor->UpdateShaderFile(NDIAsyncGpuTraceLocal::CommonShaderFile)
397 Вызывает InVisitor->UpdateShaderFile(NDIAsyncGpuTraceLocal::TemplateShaderFile)
398 Вызывает InVisitor->UpdateShaderParameters<NDIAsyncGpuTraceLocal::FShaderParameters>()
400 Возвращает true
```

<a id="sym-367662"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceAsyncGpuTrace.cpp, строка 405 · function

```
void UNiagaraDataInterfaceAsyncGpuTrace::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

AST · строки 405–408

```
407 Вызывает ShaderParametersBuilder.AddNestedStruct<NDIAsyncGpuTraceLocal::FShaderParameters>()
```

<a id="sym-367663"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceAsyncGpuTrace.cpp, строка 410 · function

```
void UNiagaraDataInterfaceAsyncGpuTrace::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

AST · строки 410–465

```
412 Объявляет — NDIAsyncGpuTraceLocal::FShaderParameters* ShaderParameters = Context.GetParameterNestedStruct<NDIAsyncGpuTraceLocal::FShaderParameters>();
414 Объявляет — const bool bRWRayRequestsBound = Context.IsResourceBound(&ShaderParameters->RWRayRequests);
415 Объявляет — const bool bIntersectionResultsBound = Context.IsResourceBound(&ShaderParameters->IntersectionResults);
416 Объявляет — const bool bRWRayTraceCountsBound = Context.IsResourceBound(&ShaderParameters->RWRayTraceCounts);
417 Объявляет — const bool HasRayTracingParametersBound = bRWRayRequestsBound || bIntersectionResultsBound || bRWRayTraceCountsBound;
419 Если (HasRayTracingParametersBound)
421   Объявляет — FNiagaraDataIntefaceProxyAsyncGpuTrace& DIProxy = Context.GetProxy<FNiagaraDataIntefaceProxyAsyncGpuTrace>();
422   Объявляет — const FNiagaraDataIntefaceProxyAsyncGpuTrace::FInstanceData* InstanceData = DIProxy.SystemInstancesToProxyData_RT.Find(Context.GetSystemInstanceID());
424   Объявляет — FNiagaraAsyncGpuTraceHelper& TraceHelper = Context.GetComputeDispatchInterface().GetAsyncGpuTraceHelper();
425   Объявляет — const FNiagaraAsyncGpuTraceDispatchInfo* DispatchInfo = nullptr;
426   Если (InstanceData && InstanceData->MaxTracesPerParticle > 0)
428     Записывает в DispatchInfo значение &TraceHelper.GetDispatch(&DIProxy)
430   Иначе
432     Записывает в DispatchInfo значение &TraceHelper.GetDummyDispatch()
435   Записывает в ShaderParameters->MaxRayTraceCount значение DispatchInfo->MaxTraces
437   Если (bRWRayRequestsBound)
439     Вызывает check(DispatchInfo->TraceRequests.IsValid())
441     Записывает в ShaderParameters->RWRayRequests значение DispatchInfo->TraceRequests.Buffer->UAV
442     Записывает в ShaderParameters->RayRequestsOffset значение DispatchInfo->TraceRequests.Offset
445   Если (bIntersectionResultsBound)
447     Вызывает check(DispatchInfo->LastFrameTraceResults.IsValid())
449     Записывает в ShaderParameters->IntersectionResults значение DispatchInfo->LastFrameTraceResults.Buffer->SRV
450     Записывает в ShaderParameters->IntersectionResultsOffset значение DispatchInfo->LastFrameTraceResults.Offset
453   Если (bRWRayTraceCountsBound)
455     Вызывает check(DispatchInfo->TraceCounts.IsValid())
457     Записывает в ShaderParameters->RWRayTraceCounts значение DispatchInfo->TraceCounts.Buffer->UAV
458     Записывает в ShaderParameters->RayTraceCountsOffset значение DispatchInfo->TraceCounts.Offset
461 Иначе
463   Записывает в ShaderParameters->MaxRayTraceCount значение 0
```

<a id="sym-367664"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::Equals

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceAsyncGpuTrace.cpp, строка 467 · function

```
bool UNiagaraDataInterfaceAsyncGpuTrace::Equals(const UNiagaraDataInterface * Other) const
```

AST · строки 467–478

```
469 Если (!Super::Equals(Other))
471   Возвращает false
474 Объявляет — const UNiagaraDataInterfaceAsyncGpuTrace* OtherTyped = CastChecked<const UNiagaraDataInterfaceAsyncGpuTrace>(Other);
475 Возвращает OtherTyped->MaxTracesPerParticle == MaxTracesPerParticle && OtherTyped->MaxRetraces == MaxRetraces && OtherTyped->TraceProvider == TraceProvider
```

<a id="sym-367665"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceAsyncGpuTrace.cpp, строка 480 · function

```
bool UNiagaraDataInterfaceAsyncGpuTrace::CopyToInternal(UNiagaraDataInterface * Destination) const
```

AST · строки 480–493

```
482 Если (!Super::CopyToInternal(Destination))
484   Возвращает false
487 Объявляет — UNiagaraDataInterfaceAsyncGpuTrace* OtherTyped = CastChecked<UNiagaraDataInterfaceAsyncGpuTrace>(Destination);
488 Записывает в OtherTyped->MaxTracesPerParticle значение MaxTracesPerParticle
489 Записывает в OtherTyped->MaxRetraces значение MaxRetraces
490 Записывает в OtherTyped->TraceProvider значение TraceProvider
491 Вызывает OtherTyped->MarkRenderDataDirty()
492 Возвращает true
```

<a id="sym-367666"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::PushToRenderThreadImpl

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceAsyncGpuTrace.cpp, строка 495 · function

```
void UNiagaraDataInterfaceAsyncGpuTrace::PushToRenderThreadImpl()
```

AST · строки 495–522

```
497 Объявляет — FNiagaraDataIntefaceProxyAsyncGpuTrace* RT_Proxy = GetProxyAs<FNiagaraDataIntefaceProxyAsyncGpuTrace>();
499 Объявляет — ENDICollisionQuery_AsyncGpuTraceProvider::Type ResolvedType = FNiagaraAsyncGpuTraceHelper::ResolveSupportedType(TraceProvider);
501 Вызывает ENQUEUE_RENDER_COMMAND(FUpdateData)( [RT_Proxy, RT_MaxTraceCount = MaxTracesPerParticle, RT_MaxRetraceCount = MaxRetraces, RT_ProviderType = ResolvedType](FRHICommandListImmediate& RHICmdList) { for (FNiagaraDataIntefaceProxyAsyncGpuTrace::ProxyDataMap::TIterator ProxyDataIt(RT_Proxy->SystemInstancesToProxyData_RT); ProxyDataIt; ++ProxyDataIt) { if (RT_MaxTraceCount) { FNiagaraDataIntefaceProxyAsyncGpuTrace::FInstanceData& InstanceData = ProxyDataIt.Value(); InstanceData.MaxTracesPerParticle = RT_MaxTraceCount; InstanceData.MaxRetraces = RT_MaxRetraceCount; InstanceData.ProviderType = RT_ProviderType; } else { ProxyDataIt.RemoveCurrent(); } } })
```

<a id="sym-367667"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::PushToRenderThreadImpl::__anona75a85130402

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceAsyncGpuTrace.cpp, строка 506 · function

```
UNiagaraDataInterfaceAsyncGpuTrace::PushToRenderThreadImpl::__anona75a85130402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 506–521

```
502 Захват лямбды — [RT_Proxy, RT_MaxTraceCount = MaxTracesPerParticle, RT_MaxRetraceCount = MaxRetraces, RT_ProviderType = ResolvedType]
507 Цикл — for (FNiagaraDataIntefaceProxyAsyncGpuTrace::ProxyDataMap::TIterator ProxyDataIt(RT_Proxy->SystemInstancesToProxyData_RT); ProxyDataIt; ++ProxyDataIt)
509   Если (RT_MaxTraceCount)
511     Объявляет — FNiagaraDataIntefaceProxyAsyncGpuTrace::FInstanceData& InstanceData = ProxyDataIt.Value();
512     Записывает в InstanceData.MaxTracesPerParticle значение RT_MaxTraceCount
513     Записывает в InstanceData.MaxRetraces значение RT_MaxRetraceCount
514     Записывает в InstanceData.ProviderType значение RT_ProviderType
516   Иначе
518     Вызывает ProxyDataIt.RemoveCurrent()
```

<a id="sym-367668"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceAsyncGpuTrace.cpp, строка 525 · function

```
void UNiagaraDataInterfaceAsyncGpuTrace::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 525–540

```
527 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
529 Если (PropertyChangedEvent.Property)
531   Объявляет — const FName PropertyName = PropertyChangedEvent.Property->GetFName();
533   Если ((PropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraDataInterfaceAsyncGpuTrace, MaxTracesPerParticle)) || (PropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraDataInterfaceAsyncGpuTrace, MaxRetraces)) || (PropertyName == GET_MEMBER_NAME_CHECKED(UNiagaraDataInterfaceAsyncGpuTrace, TraceProvider)))
537     Вызывает MarkRenderDataDirty()
```

<a id="sym-367669"></a>

## UNiagaraDataInterfaceAsyncGpuTrace::GetFeedback

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceAsyncGpuTrace.cpp, строка 542 · function

```
void UNiagaraDataInterfaceAsyncGpuTrace::GetFeedback(UNiagaraSystem * InAsset,UNiagaraComponent * InComponent,TArray<FNiagaraDataInterfaceError> & OutErrors,TArray<FNiagaraDataInterfaceFeedback> & OutWarnings,TArray<FNiagaraDataInterfaceFeedback> & OutInfo)
```

AST · строки 542–559

```
544 Вызывает Super::GetFeedback(InAsset, InComponent, OutErrors, OutWarnings, OutInfo)
545 Объявляет — IConsoleVariable* EnableRayTrace = IConsoleManager::Get().FindConsoleVariable(TEXT("fx.Niagara.AsyncGpuTrace.HWRayTraceEnabled"));
546 Объявляет — IConsoleVariable* EnableDistanceField = IConsoleManager::Get().FindConsoleVariable(TEXT("fx.Niagara.AsyncGpuTrace.GlobalSdfEnabled"));
547 Если (TraceProvider == ENDICollisionQuery_AsyncGpuTraceProvider::HWRT && (EnableRayTrace == nullptr || !EnableRayTrace->GetBool() || !IsRayTracingEnabled()))
549   Объявляет — FText ErrorDescription = LOCTEXT("NiagaraAsyncGpuTraceNoHWRayTraceWarning", "Hardware raytracing is currently disabled");
550   Объявляет — FText ErrorSummary = LOCTEXT("NiagaraAsyncGpuTraceNoHWRayTraceWarningSummary", "The data interface is configured to use hardware raytracing, which is currently disabled.\nThe data interface will NOT work with the current project settings.\n\nTo enable ray tracing support, all of the following must be true:\n* Default RHI is DirectX 12 in the project settings\n* Ray Tracing is enabled in the project settings\n* CVar fx.Niagara.AsyncGpuTrace.HWRayTraceEnabled is set to 1\n* CVar r.Raytracing.Enable is set to 1");
551   Вызывает OutWarnings.Emplace(ErrorDescription, ErrorSummary, FNiagaraDataInterfaceFix())
553 Если (TraceProvider == ENDICollisionQuery_AsyncGpuTraceProvider::GSDF && (EnableDistanceField == nullptr || !EnableDistanceField->GetBool() || !DoesProjectSupportDistanceFields()))
555   Объявляет — FText ErrorDescription = LOCTEXT("NiagaraAsyncGpuTraceNoDFTraceWarning", "Distance field tracing is currently disabled");
556   Объявляет — FText ErrorSummary = LOCTEXT("NiagaraAsyncGpuTraceNoDFWarningSummary", "The data interface is configured to use distance fielde tracing, which is currently disabled.\nThe data interface will NOT work with the current project settings.\n\nAside from project settings, check the following cvars:\n* fx.Niagara.AsyncGpuTrace.GlobalSdfEnabled\n* r.GenerateMeshDistanceFields\n* r.DistanceFields.SupportEvenIfHardwareRayTracingSupported (only if ray tracing is disabled)");
557   Вызывает OutWarnings.Emplace(ErrorDescription, ErrorSummary, FNiagaraDataInterfaceFix())
```

<a id="sym-367670"></a>

## NDIConsoleVariableLocal::FInstanceData_GameThread::AddConsoleVariable

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.cpp, строка 36 · function

```
TPair<bool,int32> NDIConsoleVariableLocal::FInstanceData_GameThread::AddConsoleVariable(FName FunctionName,FName ConsoleVariableName)
```

AST · строки 36–72

```
38 Объявляет — bool bValid = false;
39 Объявляет — int32 ValueOffset = INDEX_NONE;
41 Если (FunctionName == GetConsoleVariableFloat)
43   Объявляет — IConsoleVariable* ConsoleVariable = IConsoleManager::Get().FindConsoleVariable(*ConsoleVariableName.ToString());
44   Записывает в bValid значение ConsoleVariable && ConsoleVariable->IsVariableFloat()
45   Записывает в ValueOffset значение ConsoleVariableData.AddZeroed(1)
46   Если (bValid)
48     Вызывает ConsoleVariableFloats.Emplace(ConsoleVariable, ValueOffset)
51 Иначе
51   Если (FunctionName == GetConsoleVariableInt)
53     Объявляет — IConsoleVariable* ConsoleVariable = IConsoleManager::Get().FindConsoleVariable(*ConsoleVariableName.ToString());
54     Записывает в bValid значение ConsoleVariable && ConsoleVariable->IsVariableInt()
55     Записывает в ValueOffset значение ConsoleVariableData.AddZeroed(1)
56     Если (bValid)
58       Вызывает ConsoleVariableInts.Emplace(ConsoleVariable, ValueOffset)
61   Иначе
61     Если (FunctionName == GetConsoleVariableBool)
63       Объявляет — IConsoleVariable* ConsoleVariable = IConsoleManager::Get().FindConsoleVariable(*ConsoleVariableName.ToString());
64       Записывает в bValid значение ConsoleVariable && ConsoleVariable->IsVariableBool()
65       Записывает в ValueOffset значение ConsoleVariableData.AddZeroed(1)
66       Если (bValid)
68         Вызывает ConsoleVariableBools.Emplace(ConsoleVariable, ValueOffset)
71 Возвращает MakeTuple(bValid, ValueOffset)
```

<a id="sym-367671"></a>

## NDIConsoleVariableLocal::FNDIProxy::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.cpp, строка 82 · function

```
void NDIConsoleVariableLocal::FNDIProxy::ProvidePerInstanceDataForRenderThread(void * InDataForRenderThread,void * InPerInstanceData,const FNiagaraSystemInstanceID & InstanceID)
```

AST · строки 82–100

```
84 Объявляет — FInstanceData_GameToRender* InstanceData_GameToRender = new (InDataForRenderThread) FInstanceData_GameToRender();
85 Объявляет — FInstanceData_GameThread* InstanceData_GT = reinterpret_cast<FInstanceData_GameThread*>(InPerInstanceData);
87 Объявляет — const int32 NumGpuVariableReads = InstanceData_GT->GpuConsoleVariableDataValidAndRemap.Num();
88 Вызывает InstanceData_GameToRender->ConsoleVariableData.AddZeroed(FMath::Max(NumGpuVariableReads, 1) * 2)
89 Цикл — for (int32 i=0; i < NumGpuVariableReads; ++i)
91   Объявляет — const bool bValid = InstanceData_GT->GpuConsoleVariableDataValidAndRemap[i].Key;
92   Объявляет — const int32 RemapIndex = InstanceData_GT->GpuConsoleVariableDataValidAndRemap[i].Value;
94   Записывает в InstanceData_GameToRender->ConsoleVariableData[i * 2 + 0] значение bValid ? 1 : 0
95   Если (RemapIndex != INDEX_NONE)
97     Записывает в InstanceData_GameToRender->ConsoleVariableData[i * 2 + 1] значение InstanceData_GT->ConsoleVariableData[RemapIndex]
```

<a id="sym-367672"></a>

## NDIConsoleVariableLocal::FNDIProxy::ConsumePerInstanceDataFromGameThread

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.cpp, строка 102 · function

```
void NDIConsoleVariableLocal::FNDIProxy::ConsumePerInstanceDataFromGameThread(void * PerInstanceData,const FNiagaraSystemInstanceID & InstanceID)
```

AST · строки 102–121

```
104 Объявляет — FInstanceData_GameToRender* InstanceData_GameToRender = static_cast<FInstanceData_GameToRender*>(PerInstanceData);
105 Объявляет — FInstanceData_RenderThread* InstanceData_RT = &PerInstanceData_RenderThread.FindOrAdd(InstanceID);
107 Объявляет — FRHICommandListBase& RHICmdList = FRHICommandListImmediate::Get();
109 Объявляет — const int32 NumBytes = InstanceData_GameToRender->ConsoleVariableData.Num() * InstanceData_GameToRender->ConsoleVariableData.GetTypeSize();
110 Если ( InstanceData_RT->ConsoleVariableData.NumBytes != NumBytes)
112   Вызывает InstanceData_RT->ConsoleVariableData.Release()
113   Вызывает InstanceData_RT->ConsoleVariableData.Initialize(RHICmdList, TEXT("NiagaraConsoleVariable"), sizeof(int32), NumBytes, EPixelFormat::PF_R32_UINT)
116 Объявляет — void* GpuMemory = RHICmdList.LockBuffer(InstanceData_RT->ConsoleVariableData.Buffer, 0, NumBytes, RLM_WriteOnly);
117 Вызывает FMemory::Memcpy(GpuMemory, InstanceData_GameToRender->ConsoleVariableData.GetData(), NumBytes)
118 Вызывает RHICmdList.UnlockBuffer(InstanceData_RT->ConsoleVariableData.Buffer)
120 Вызывает InstanceData_GameToRender->~FInstanceData_GameToRender()
```

<a id="sym-367673"></a>

## NDIConsoleVariableLocal::FNDIProxy::PerInstanceDataPassedToRenderThreadSize

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.cpp, строка 123 · function

```
int32 NDIConsoleVariableLocal::FNDIProxy::PerInstanceDataPassedToRenderThreadSize() const
```

Возвращает результат sizeof с аргументами FInstanceData_GameToRender. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает sizeof(FInstanceData_GameToRender)
```

<a id="sym-367674"></a>

## NDIConsoleVariableLocal::VMGetConsoleVariable

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.cpp, строка 132 · function

```
void NDIConsoleVariableLocal::VMGetConsoleVariable(FVectorVMExternalFunctionContext & Context,int32 ValueOffset,bool bValid)
```

AST · строки 132–145

```
134 Объявляет — VectorVM::FUserPtrHandler<FInstanceData_GameThread> InstanceData_GT(Context);
135 Объявляет — FNDIOutputParam<bool> SuccessValue(Context);
136 Объявляет — FNDIOutputParam<TVariableType> OutValue(Context);
138 Объявляет — TVariableType Value;
139 Вызывает FMemory::Memcpy(&Value, &InstanceData_GT->ConsoleVariableData[ValueOffset], sizeof(TVariableType))
140 Цикл — for (int32 i=0; i < Context.GetNumInstances(); ++i)
142   Вызывает SuccessValue.SetAndAdvance(bValid)
143   Вызывает OutValue.SetAndAdvance(Value)
```

<a id="sym-367675"></a>

## UNiagaraDataInterfaceConsoleVariable::UNiagaraDataInterfaceConsoleVariable

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.cpp, строка 150 · function

```
UNiagaraDataInterfaceConsoleVariable::UNiagaraDataInterfaceConsoleVariable(FObjectInitializer const & ObjectInitializer)
```

AST · строки 150–156

```
151 Инициализирует — : Super(ObjectInitializer)
153 Объявляет — using namespace NDIConsoleVariableLocal;
155 Вызывает Proxy.Reset(new FNDIProxy())
```

<a id="sym-367676"></a>

## UNiagaraDataInterfaceConsoleVariable::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.cpp, строка 158 · function

```
void UNiagaraDataInterfaceConsoleVariable::PostInitProperties()
```

AST · строки 158–168

```
160 Вызывает Super::PostInitProperties()
163 Если (HasAnyFlags(RF_ClassDefaultObject))
165   Объявляет — ENiagaraTypeRegistryFlags Flags = ENiagaraTypeRegistryFlags::AllowAnyVariable | ENiagaraTypeRegistryFlags::AllowParameter;
166   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(GetClass()), Flags)
```

<a id="sym-367677"></a>

## UNiagaraDataInterfaceConsoleVariable::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.cpp, строка 170 · function

```
bool UNiagaraDataInterfaceConsoleVariable::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

AST · строки 170–209

```
172 Объявляет — using namespace NDIConsoleVariableLocal;
174 Объявляет — FInstanceData_GameThread* InstanceData_GT = new(PerInstanceData) FInstanceData_GameThread();
176 Если ( IsUsedWithGPUScript() )
179   Перебор — for (const FNiagaraEmitterInstanceRef& EmitterInstance : SystemInstance->GetEmitters())
181     Если (EmitterInstance->IsDisabled() || EmitterInstance->GetEmitter() == nullptr || EmitterInstance->GetSimTarget() != ENiagaraSimTarget::GPUComputeSim)
183       Переходит к следующей итерации — continue;
185     Объявляет — const FNiagaraScriptInstanceParameterStore& ParameterStore = EmitterInstance->GetGPUContext()->CombinedParamStore;
186     Объявляет — const TArray<UNiagaraDataInterface*>& DataInterfaces = ParameterStore.GetDataInterfaces();
187     Объявляет — const TSharedRef<FNiagaraShaderScriptParametersMetadata> ScriptParametersMetadata = EmitterInstance->GetGPUContext()->GPUScript_RT->GetScriptParametersMetadata();
188     Объявляет — const TArray<FNiagaraDataInterfaceGPUParamInfo>& DataInterfaceParamInfo = ScriptParametersMetadata->DataInterfaceParamInfo;
189     Цикл — for ( int32 iDataInterface=0; iDataInterface < DataInterfaces.Num(); ++iDataInterface)
191       Если ( (DataInterfaces[iDataInterface] == this) && DataInterfaceParamInfo.IsValidIndex(iDataInterface) )
193         Объявляет — const TArray<FNiagaraDataInterfaceGeneratedFunction>& GeneratedFunctions = DataInterfaceParamInfo[iDataInterface].GeneratedFunctions;
194         Вызывает InstanceData_GT->GpuConsoleVariableDataValidAndRemap.AddZeroed(GeneratedFunctions.Num())
196         Цикл — for ( int32 iFunctionInfo=0; iFunctionInfo < GeneratedFunctions.Num(); ++iFunctionInfo )
198           Объявляет — const FNiagaraDataInterfaceGeneratedFunction& FunctionInfo = GeneratedFunctions[iFunctionInfo];
200           Объявляет — const TPair<bool, int32> ValidAndOffset = InstanceData_GT->AddConsoleVariable(FunctionInfo.DefinitionName, FunctionInfo.Specifiers.Num() > 0 ? FunctionInfo.Specifiers[0].Value : NAME_None);
201           Записывает в InstanceData_GT->GpuConsoleVariableDataValidAndRemap[iFunctionInfo] значение ValidAndOffset
208 Возвращает true
```

<a id="sym-367678"></a>

## UNiagaraDataInterfaceConsoleVariable::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.cpp, строка 211 · function

```
void UNiagaraDataInterfaceConsoleVariable::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

AST · строки 211–228

```
213 Объявляет — using namespace NDIConsoleVariableLocal;
215 Объявляет — FInstanceData_GameThread* InstanceData_GT = reinterpret_cast<FInstanceData_GameThread*>(PerInstanceData);
216 Вызывает InstanceData_GT->~FInstanceData_GameThread()
218 Если ( IsUsedWithGPUScript() )
220   Вызывает ENQUEUE_RENDER_COMMAND(NDIConsoleVariable_InitRT) ( [Proxy_RT=GetProxyAs<FNDIProxy>(), InstanceID=SystemInstance->GetId()](FRHICommandList& CmdList) { Proxy_RT->PerInstanceData_RenderThread.Remove(InstanceID); } )
```

<a id="sym-367679"></a>

## UNiagaraDataInterfaceConsoleVariable::DestroyPerInstanceData::__anon9af32e130102

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.cpp, строка 223 · function

```
UNiagaraDataInterfaceConsoleVariable::DestroyPerInstanceData::__anon9af32e130102(FRHICommandList& CmdList)
```

Лямбда AST · строки 223–225

```
222 Захват лямбды — [Proxy_RT=GetProxyAs<FNDIProxy>(), InstanceID=SystemInstance->GetId()]
224 Вызывает Proxy_RT->PerInstanceData_RenderThread.Remove(InstanceID)
```

<a id="sym-367680"></a>

## UNiagaraDataInterfaceConsoleVariable::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.cpp, строка 230 · function

```
int32 UNiagaraDataInterfaceConsoleVariable::PerInstanceDataSize() const
```

AST · строки 230–234

```
232 Объявляет — using namespace NDIConsoleVariableLocal;
233 Возвращает sizeof(FInstanceData_GameThread)
```

<a id="sym-367681"></a>

## UNiagaraDataInterfaceConsoleVariable::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.cpp, строка 236 · function

```
void UNiagaraDataInterfaceConsoleVariable::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & InstanceID)
```

AST · строки 236–241

```
238 Объявляет — using namespace NDIConsoleVariableLocal;
239 Объявляет — FNDIProxy* DIProxy = GetProxyAs<FNDIProxy>();
240 Вызывает DIProxy->ProvidePerInstanceDataForRenderThread(DataForRenderThread, PerInstanceData, InstanceID)
```

<a id="sym-367682"></a>

## UNiagaraDataInterfaceConsoleVariable::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.cpp, строка 243 · function

```
bool UNiagaraDataInterfaceConsoleVariable::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

AST · строки 243–267

```
245 Объявляет — using namespace NDIConsoleVariableLocal;
247 Вызывает check(PerInstanceData && SystemInstance)
249 Объявляет — FInstanceData_GameThread* InstanceData_GT = reinterpret_cast<FInstanceData_GameThread*>(PerInstanceData);
251 Перебор — for (const TPair<IConsoleVariable*, int32>& ConsoleVariable : InstanceData_GT->ConsoleVariableFloats)
253   Записывает в reinterpret_cast<float&>(InstanceData_GT->ConsoleVariableData[ConsoleVariable.Value]) значение ConsoleVariable.Key->GetFloat()
256 Перебор — for (const TPair<IConsoleVariable*, int32>& ConsoleVariable : InstanceData_GT->ConsoleVariableInts)
258   Записывает в reinterpret_cast<int32&>(InstanceData_GT->ConsoleVariableData[ConsoleVariable.Value]) значение ConsoleVariable.Key->GetInt()
261 Перебор — for (const TPair<IConsoleVariable*, int32>& ConsoleVariable : InstanceData_GT->ConsoleVariableBools)
263   Записывает в reinterpret_cast<bool&>(InstanceData_GT->ConsoleVariableData[ConsoleVariable.Value]) значение ConsoleVariable.Key->GetBool()
266 Возвращает false
```

<a id="sym-367683"></a>

## UNiagaraDataInterfaceConsoleVariable::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.cpp, строка 270 · function

```
void UNiagaraDataInterfaceConsoleVariable::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

AST · строки 270–299

```
272 Объявляет — using namespace NDIConsoleVariableLocal;
275 Объявляет — FNiagaraFunctionSignature DefaultSignature;
276 Записывает в DefaultSignature.bMemberFunction значение true
277 Записывает в DefaultSignature.bRequiresContext значение false
278 Записывает в DefaultSignature.bSupportsCPU значение true
279 Записывает в DefaultSignature.bSupportsGPU значение true
280 Вызывает DefaultSignature.Inputs.Emplace(FNiagaraTypeDefinition(GetClass()), TEXT("ConsoleVariable"))
281 Вызывает DefaultSignature.Outputs.Emplace(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Success"))
282 Вызывает DefaultSignature.FunctionSpecifiers.Emplace("ConsoleVariableName")
285 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.Add_GetRef(DefaultSignature);
286 Записывает в Sig.Name значение GetConsoleVariableFloat
287 Вызывает Sig.Outputs.Emplace(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Value"))
290 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.Add_GetRef(DefaultSignature);
291 Записывает в Sig.Name значение GetConsoleVariableInt
292 Вызывает Sig.Outputs.Emplace(FNiagaraTypeDefinition::GetIntDef(), TEXT("Value"))
295 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.Add_GetRef(DefaultSignature);
296 Записывает в Sig.Name значение GetConsoleVariableBool
297 Вызывает Sig.Outputs.Emplace(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Value"))
```

<a id="sym-367684"></a>

## UNiagaraDataInterfaceConsoleVariable::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.cpp, строка 302 · function

```
void UNiagaraDataInterfaceConsoleVariable::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * PerInstanceData,FVMExternalFunction & OutFunc)
```

AST · строки 302–339

```
304 Объявляет — using namespace NDIConsoleVariableLocal;
306 Объявляет — FInstanceData_GameThread* InstanceData_GT = reinterpret_cast<FInstanceData_GameThread*>(PerInstanceData);
308 Объявляет — IConsoleVariable* ConsoleVariable = IConsoleManager::Get().FindConsoleVariable(*BindingInfo.FunctionSpecifiers[0].Value.ToString());
309 Если (BindingInfo.Name == GetConsoleVariableFloat)
311   Объявляет — const bool bValid = ConsoleVariable && ConsoleVariable->IsVariableFloat();
312   Объявляет — const int32 ValueOffset = InstanceData_GT->ConsoleVariableData.AddZeroed(1);
313   Если (bValid)
315     Вызывает InstanceData_GT->ConsoleVariableFloats.Emplace(ConsoleVariable, ValueOffset)
317   Вызывает OutFunc.BindStatic(&VMGetConsoleVariable<float>, ValueOffset, bValid)
319 Иначе
319   Если (BindingInfo.Name == GetConsoleVariableInt)
321     Объявляет — const bool bValid = ConsoleVariable && ConsoleVariable->IsVariableInt();
322     Объявляет — const int32 ValueOffset = InstanceData_GT->ConsoleVariableData.AddZeroed(1);
323     Если (bValid)
325       Вызывает InstanceData_GT->ConsoleVariableInts.Emplace(ConsoleVariable, ValueOffset)
327     Вызывает OutFunc.BindStatic(&VMGetConsoleVariable<int32>, ValueOffset, bValid)
329   Иначе
329     Если (BindingInfo.Name == GetConsoleVariableBool)
331       Объявляет — const bool bValid = ConsoleVariable && ConsoleVariable->IsVariableBool();
332       Объявляет — const int32 ValueOffset = InstanceData_GT->ConsoleVariableData.AddZeroed(1);
333       Если (bValid)
335         Вызывает InstanceData_GT->ConsoleVariableBools.Emplace(ConsoleVariable, ValueOffset)
337       Вызывает OutFunc.BindStatic(&VMGetConsoleVariable<bool>, ValueOffset, bValid)
```

<a id="sym-367685"></a>

## UNiagaraDataInterfaceConsoleVariable::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.cpp, строка 342 · function

```
bool UNiagaraDataInterfaceConsoleVariable::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

AST · строки 342–347

```
344 Объявляет — bool bSuccess = Super::AppendCompileHash(InVisitor);
345 Обновляет bSuccess операцией &= с InVisitor->UpdateShaderParameters<FShaderParameters>()
346 Возвращает bSuccess
```

<a id="sym-367686"></a>

## UNiagaraDataInterfaceConsoleVariable::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.cpp, строка 349 · function

```
void UNiagaraDataInterfaceConsoleVariable::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParameterInfo,FString & OutHLSL)
```

AST · строки 349–352

```
351 Вызывает OutHLSL.Appendf(TEXT("Buffer<uint>	%s_ConsoleVariableData;\n"), *ParameterInfo.DataInterfaceHLSLSymbol)
```

<a id="sym-367687"></a>

## UNiagaraDataInterfaceConsoleVariable::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.cpp, строка 354 · function

```
bool UNiagaraDataInterfaceConsoleVariable::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

AST · строки 354–387

```
356 Объявляет — using namespace NDIConsoleVariableLocal;
358 Если (FunctionInfo.DefinitionName == GetConsoleVariableFloat)
360   Вызывает OutHLSL.Appendf(TEXT("void %s(out bool bSuccess, out float Value)\n"), *FunctionInfo.InstanceName)
361   Вызывает OutHLSL.Append(TEXT("{\n"))
362   Вызывает OutHLSL.Appendf(TEXT("	bSuccess = %s_ConsoleVariableData[%d] != 0;\n"), *ParamInfo.DataInterfaceHLSLSymbol, FunctionInstanceIndex * 2 + 0)
363   Вызывает OutHLSL.Appendf(TEXT("	Value = asfloat(%s_ConsoleVariableData[%d]);\n"), *ParamInfo.DataInterfaceHLSLSymbol, FunctionInstanceIndex * 2 + 1)
364   Вызывает OutHLSL.Append(TEXT("}\n"))
365   Возвращает true
367 Иначе
367   Если (FunctionInfo.DefinitionName == GetConsoleVariableInt)
369     Вызывает OutHLSL.Appendf(TEXT("void %s(out bool bSuccess, out int Value)\n"), *FunctionInfo.InstanceName)
370     Вызывает OutHLSL.Append(TEXT("{\n"))
371     Вызывает OutHLSL.Appendf(TEXT("	bSuccess = %s_ConsoleVariableData[%d] != 0;\n"), *ParamInfo.DataInterfaceHLSLSymbol, FunctionInstanceIndex * 2 + 0)
372     Вызывает OutHLSL.Appendf(TEXT("	Value = %s_ConsoleVariableData[%d];\n"), *ParamInfo.DataInterfaceHLSLSymbol, FunctionInstanceIndex * 2 + 1)
373     Вызывает OutHLSL.Append(TEXT("}\n"))
374     Возвращает true
376   Иначе
376     Если (FunctionInfo.DefinitionName == GetConsoleVariableBool)
378       Вызывает OutHLSL.Appendf(TEXT("void %s(out bool bSuccess, out bool Value)\n"), *FunctionInfo.InstanceName)
379       Вызывает OutHLSL.Append(TEXT("{\n"))
380       Вызывает OutHLSL.Appendf(TEXT("	bSuccess = %s_ConsoleVariableData[%d] != 0;\n"), *ParamInfo.DataInterfaceHLSLSymbol, FunctionInstanceIndex * 2 + 0)
381       Вызывает OutHLSL.Appendf(TEXT("	Value = %s_ConsoleVariableData[%d] != 0;\n"), *ParamInfo.DataInterfaceHLSLSymbol, FunctionInstanceIndex * 2 + 1)
382       Вызывает OutHLSL.Append(TEXT("}\n"))
383       Возвращает true
386 Возвращает false
```

<a id="sym-367688"></a>

## UNiagaraDataInterfaceConsoleVariable::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.cpp, строка 390 · function

```
void UNiagaraDataInterfaceConsoleVariable::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

AST · строки 390–393

```
392 Вызывает ShaderParametersBuilder.AddNestedStruct<FShaderParameters>()
```

<a id="sym-367689"></a>

## UNiagaraDataInterfaceConsoleVariable::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.cpp, строка 395 · function

```
void UNiagaraDataInterfaceConsoleVariable::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

AST · строки 395–404

```
397 Объявляет — using namespace NDIConsoleVariableLocal;
399 Объявляет — const FNDIProxy& DIProxy = Context.GetProxy<FNDIProxy>();
400 Объявляет — const FInstanceData_RenderThread& InstanceData_RT = DIProxy.PerInstanceData_RenderThread.FindChecked(Context.GetSystemInstanceID());
402 Объявляет — FShaderParameters* ShaderParameters = Context.GetParameterNestedStruct<FShaderParameters>();
403 Записывает в ShaderParameters->ConsoleVariableData значение InstanceData_RT.ConsoleVariableData.SRV
```

<a id="sym-367690"></a>

## UNiagaraDataInterfaceConsoleVariable::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.h, строка 23 · prototype

```
void UNiagaraDataInterfaceConsoleVariable::PostInitProperties()
```

[Разбор связанной реализации](symbols-0368.md#sym-367676)

Комментарий исходника

```
UNiagaraDataInterface Interface
```

<a id="sym-367691"></a>

## UNiagaraDataInterfaceConsoleVariable::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.h, строка 27 · function

```
bool UNiagaraDataInterfaceConsoleVariable::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-367692"></a>

## UNiagaraDataInterfaceConsoleVariable::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.h, строка 29 · prototype

```
bool UNiagaraDataInterfaceConsoleVariable::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0368.md#sym-367677)

<a id="sym-367693"></a>

## UNiagaraDataInterfaceConsoleVariable::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.h, строка 30 · prototype

```
void UNiagaraDataInterfaceConsoleVariable::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0368.md#sym-367678)

<a id="sym-367694"></a>

## UNiagaraDataInterfaceConsoleVariable::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.h, строка 31 · prototype

```
int32 UNiagaraDataInterfaceConsoleVariable::PerInstanceDataSize() const
```

[Разбор связанной реализации](symbols-0368.md#sym-367680)

<a id="sym-367695"></a>

## UNiagaraDataInterfaceConsoleVariable::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.h, строка 33 · prototype

```
void UNiagaraDataInterfaceConsoleVariable::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & InstanceID)
```

[Разбор связанной реализации](symbols-0368.md#sym-367681)

<a id="sym-367696"></a>

## UNiagaraDataInterfaceConsoleVariable::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.h, строка 35 · function

```
bool UNiagaraDataInterfaceConsoleVariable::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-367697"></a>

## UNiagaraDataInterfaceConsoleVariable::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.h, строка 36 · prototype

```
bool UNiagaraDataInterfaceConsoleVariable::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0368.md#sym-367682)

<a id="sym-367698"></a>

## UNiagaraDataInterfaceConsoleVariable::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.h, строка 38 · prototype

```
void UNiagaraDataInterfaceConsoleVariable::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0368.md#sym-367684)

<a id="sym-367699"></a>

## UNiagaraDataInterfaceConsoleVariable::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.h, строка 40 · prototype

```
bool UNiagaraDataInterfaceConsoleVariable::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367685)

<a id="sym-367700"></a>

## UNiagaraDataInterfaceConsoleVariable::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.h, строка 41 · prototype

```
void UNiagaraDataInterfaceConsoleVariable::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0368.md#sym-367686)

<a id="sym-367701"></a>

## UNiagaraDataInterfaceConsoleVariable::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.h, строка 42 · prototype

```
bool UNiagaraDataInterfaceConsoleVariable::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0368.md#sym-367687)

<a id="sym-367702"></a>

## UNiagaraDataInterfaceConsoleVariable::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.h, строка 44 · prototype

```
void UNiagaraDataInterfaceConsoleVariable::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367688)

<a id="sym-367703"></a>

## UNiagaraDataInterfaceConsoleVariable::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.h, строка 45 · prototype

```
void UNiagaraDataInterfaceConsoleVariable::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367689)

<a id="sym-367704"></a>

## UNiagaraDataInterfaceConsoleVariable::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceConsoleVariable.h, строка 50 · prototype

```
void UNiagaraDataInterfaceConsoleVariable::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367683)

<a id="sym-367705"></a>

## __anonbe8808160102

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelCommon.cpp, строка 18 · function

```
__anonbe8808160102(const TArray<FString>& Args, UWorld* World)
```

Лямбда AST · строки 18–20

```
17 Захват лямбды — []
19 Вызывает FNDIDataChannelLayoutManager::Get().Reset()
```

<a id="sym-367706"></a>

## FNDIDataChannel_FunctionToDataSetBinding::FNDIDataChannel_FunctionToDataSetBinding

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelCommon.cpp, строка 25 · function

```
FNDIDataChannel_FunctionToDataSetBinding::FNDIDataChannel_FunctionToDataSetBinding(const FNDIDataChannelFunctionInfo & FunctionInfo,const FNiagaraDataSetCompiledData & DataSetLayout,TArray<FNiagaraVariableBase> & OutMissingParams)
```

AST · строки 25–63

```
27 Ветка препроцессора — #if DEBUG_NDI_DATACHANNEL
28   Записывает в DebugFunctionInfo значение FunctionInfo
29   Записывает в DebugCompiledData значение DataSetLayout
32 Записывает в FunctionLayoutHash значение GetTypeHash(FunctionInfo)
33 Записывает в DataSetLayoutHash значение DataSetLayout.GetLayoutHash()
35 Вызывает VMRegisterBindings.Reset()
36 Объявляет — auto DoGenVMBindings = [&](const TArray<FNiagaraVariableBase>& Parameters) { for (int32 ParamIdx = 0; ParamIdx < Parameters.Num(); ++ParamIdx) { const FNiagaraVariableBase& Param = Parameters[ParamIdx]; uint32 DataSetFloatRegister = INDEX_NONE; uint32 DataSetIntRegister = INDEX_NONE; uint32 DataSetHalfRegister = INDEX_NONE; if (const FNiagaraVariableLayoutInfo* DataSetVariableLayout = DataSetLayout.FindVariableLayoutInfo(Param)) { DataSetFloatRegister = DataSetVariableLayout->GetFloatComponentStart(); DataSetIntRegister = DataSetVariableLayout->GetInt32ComponentStart(); DataSetHalfRegister = DataSetVariableLayout->GetHalfComponentStart(); } else { #if !UE_BUILD_SHIPPING && !UE_BUILD_TEST OutMissingParams.Emplace(Param); #endif } GenVMBindings(Param, Param.GetType().GetStruct(), NumFloatComponents, NumInt32Components, NumHalfComponents, DataSetFloatRegister, DataSetIntRegister, DataSetHalfRegister); } };
61 Вызывает DoGenVMBindings(FunctionInfo.Inputs)
62 Вызывает DoGenVMBindings(FunctionInfo.Outputs)
```

<a id="sym-367707"></a>

## FNDIDataChannel_FunctionToDataSetBinding::FNDIDataChannel_FunctionToDataSetBinding::__anonbe8808160202

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelCommon.cpp, строка 37 · function

```
FNDIDataChannel_FunctionToDataSetBinding::FNDIDataChannel_FunctionToDataSetBinding::__anonbe8808160202(const TArray<FNiagaraVariableBase>& Parameters)
```

Лямбда AST · строки 37–59

```
36 Захват лямбды — [&]
38 Цикл — for (int32 ParamIdx = 0; ParamIdx < Parameters.Num(); ++ParamIdx)
40   Объявляет — const FNiagaraVariableBase& Param = Parameters[ParamIdx];
41   Объявляет — uint32 DataSetFloatRegister = INDEX_NONE;
42   Объявляет — uint32 DataSetIntRegister = INDEX_NONE;
43   Объявляет — uint32 DataSetHalfRegister = INDEX_NONE;
44   Если (const FNiagaraVariableLayoutInfo* DataSetVariableLayout = DataSetLayout.FindVariableLayoutInfo(Param))
46     Записывает в DataSetFloatRegister значение DataSetVariableLayout->GetFloatComponentStart()
47     Записывает в DataSetIntRegister значение DataSetVariableLayout->GetInt32ComponentStart()
48     Записывает в DataSetHalfRegister значение DataSetVariableLayout->GetHalfComponentStart()
50   Иначе
52     Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_BUILD_TEST
53       Вызывает OutMissingParams.Emplace(Param)
57   Вызывает GenVMBindings(Param, Param.GetType().GetStruct(), NumFloatComponents, NumInt32Components, NumHalfComponents, DataSetFloatRegister, DataSetIntRegister, DataSetHalfRegister)
```

<a id="sym-367708"></a>

## FNDIDataChannel_FunctionToDataSetBinding::GenVMBindings

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelCommon.cpp, строка 65 · function

```
void FNDIDataChannel_FunctionToDataSetBinding::GenVMBindings(const FNiagaraVariableBase & Var,const UStruct * Struct,uint32 & FuncFloatRegister,uint32 & FuncIntRegister,uint32 & FuncHalfRegister,uint32 & DataSetFloatRegister,uint32 & DataSetIntRegister,uint32 & DataSetHalfRegister)
```

AST · строки 65–98

```
67 Цикл — for (TFieldIterator<FProperty> PropertyIt(Struct, EFieldIteratorFlags::IncludeSuper); PropertyIt; ++PropertyIt)
69   Объявляет — FProperty* Property = *PropertyIt;
70   Если (Property->IsA(FFloatProperty::StaticClass()))
72     Вызывает VMRegisterBindings.Emplace(FuncFloatRegister++, DataSetFloatRegister == INDEX_NONE ? INDEX_NONE : DataSetFloatRegister++, ENiagaraBaseTypes::Float)
74   Иначе
74     Если (Property->IsA(FUInt16Property::StaticClass()))
76       Вызывает VMRegisterBindings.Emplace(FuncHalfRegister++, DataSetHalfRegister == INDEX_NONE ? INDEX_NONE : DataSetHalfRegister++, ENiagaraBaseTypes::Half)
78     Иначе
78       Если (Property->IsA(FIntProperty::StaticClass()))
80         Вызывает VMRegisterBindings.Emplace(FuncIntRegister++, DataSetIntRegister == INDEX_NONE ? INDEX_NONE : DataSetIntRegister++, ENiagaraBaseTypes::Int32)
82       Иначе
82         Если (Property->IsA(FBoolProperty::StaticClass()))
84           Вызывает VMRegisterBindings.Emplace(FuncIntRegister++, DataSetIntRegister == INDEX_NONE ? INDEX_NONE : DataSetIntRegister++, ENiagaraBaseTypes::Bool)
87         Иначе
87           Если (FStructProperty* StructProp = CastField<FStructProperty>(Property))
89             Вызывает GenVMBindings(Var, FNiagaraTypeHelper::FindNiagaraFriendlyTopLevelStruct(StructProp->Struct, ENiagaraStructConversion::Simulation), FuncFloatRegister, FuncIntRegister, FuncHalfRegister, DataSetFloatRegister, DataSetIntRegister, DataSetHalfRegister)
91           Иначе
93             Вызывает checkf(false, TEXT("Property(%s) Class(%s) is not a supported type"), *Property->GetName(), *Property->GetClass()->GetName())
94             Записывает в DataSetLayoutHash значение 0
95             Завершает вызов без значения
```

<a id="sym-367709"></a>

## GetTypeHash

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelCommon.cpp, строка 104 · function

```
uint32 GetTypeHash(const FNDIDataChannelFunctionInfo & FuncInfo)
```

AST · строки 104–116

```
106 Объявляет — uint32 Ret = GetTypeHash(FuncInfo.FunctionName);
107 Перебор — for (const FNiagaraVariableBase& Param : FuncInfo.Inputs)
109   Записывает в Ret значение HashCombine(Ret, GetTypeHash(Param))
111 Перебор — for (const FNiagaraVariableBase& Param : FuncInfo.Outputs)
113   Записывает в Ret значение HashCombine(Ret, GetTypeHash(Param))
115 Возвращает Ret
```

<a id="sym-367710"></a>

## FNDIDataChannelFunctionInfo::operator ==

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelCommon.cpp, строка 118 · function

```
bool FNDIDataChannelFunctionInfo::operator ==(const FNDIDataChannelFunctionInfo & Other) const
```

AST · строки 118–121

```
120 Возвращает FunctionName == Other.FunctionName && Inputs == Other.Inputs && Outputs == Other.Outputs
```

<a id="sym-367711"></a>

## FNDIDataChannelFunctionInfo::CheckHashConflict

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelCommon.cpp, строка 123 · function

```
bool FNDIDataChannelFunctionInfo::CheckHashConflict(const FNDIDataChannelFunctionInfo & Other) const
```

AST · строки 123–131

```
126 Если (GetTypeHash(*this) == GetTypeHash(Other))
128   Возвращает *this != Other
130 Возвращает false
```

<a id="sym-367712"></a>

## FNDIDataChannelLayoutManager::Get

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelCommon.cpp, строка 139 · function

```
FNDIDataChannelLayoutManager & FNDIDataChannelLayoutManager::Get()
```

Границы Ctags · строки 139–142

```
141 Возвращает TLazySingleton<FNDIDataChannelLayoutManager>::Get()
```

<a id="sym-367713"></a>

## FNDIDataChannelLayoutManager::TearDown

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelCommon.cpp, строка 144 · function

```
void FNDIDataChannelLayoutManager::TearDown()
```

AST · строки 144–147

```
146 Вызывает TLazySingleton<FNDIDataChannelLayoutManager>::TearDown()
```

<a id="sym-367714"></a>

## FNDIDataChannelLayoutManager::Reset

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelCommon.cpp, строка 149 · function

```
void FNDIDataChannelLayoutManager::Reset()
```

AST · строки 149–153

```
151 Объявляет — FRWScopeLock WriteLock(FunctionToDataSetMapLock, SLT_Write);
152 Вызывает FunctionToDataSetLayoutMap.Reset()
```

<a id="sym-367715"></a>

## FNDIDataChannelLayoutManager::GetLayoutInfo

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelCommon.cpp, строка 155 · function

```
FNDIDataChannel_FuncToDataSetBindingPtr FNDIDataChannelLayoutManager::GetLayoutInfo(const FNDIDataChannelFunctionInfo & FunctionInfo,const FNiagaraDataSetCompiledData & DataSetLayout,TArray<FNiagaraVariableBase> & OutMissingParams)
```

AST · строки 155–175

```
157 Объявляет — uint32 Key = GetLayoutKey(FunctionInfo, DataSetLayout);
161 Объявляет — FRWScopeLock ReadLock(FunctionToDataSetMapLock, SLT_ReadOnly);
162 Объявляет — FNDIDataChannel_FuncToDataSetBindingPtr* FuncLayout = FunctionToDataSetLayoutMap.Find(Key);
163 Если (FuncLayout && FuncLayout->IsValid())
165   Возвращает *FuncLayout
170 Объявляет — FRWScopeLock WriteLock(FunctionToDataSetMapLock, SLT_Write);
171 Объявляет — FNDIDataChannel_FuncToDataSetBindingPtr FuncLayout = MakeShared<FNDIDataChannel_FunctionToDataSetBinding, ESPMode::ThreadSafe>(FunctionInfo, DataSetLayout, OutMissingParams);
172 Записывает в FunctionToDataSetLayoutMap.Add(Key) значение FuncLayout
174 Возвращает FuncLayout
```

<a id="sym-367716"></a>

## FNDIDataChannelCompiledData::GatherAccessInfo

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelCommon.cpp, строка 183 · function

```
void FNDIDataChannelCompiledData::GatherAccessInfo(const UNiagaraSystem * System,UNiagaraDataInterface * Owner)
```

AST · строки 183–258

```
186 Объявляет — auto HandleVMFunc = [&](const UNiagaraScript* Script, const FVMExternalFunctionBindingInfo& BindingInfo) { if (BindingInfo.VariadicInputs.Num() > 0 || BindingInfo.VariadicOutputs.Num() > 0) { //Ensure we have a binding with valid input and outputs. int32 FuncInfoIdx = FindFunctionInfoIndex(BindingInfo.Name, BindingInfo.VariadicInputs, BindingInfo.VariadicOutputs); if (FuncInfoIdx == INDEX_NONE) { FNDIDataChannelFunctionInfo& FuncInfo = FunctionInfo.AddDefaulted_GetRef(); FuncInfo.FunctionName = BindingInfo.Name; FuncInfo.Inputs = BindingInfo.VariadicInputs; FuncInfo.Outputs = BindingInfo.VariadicOutputs; } } bUsedByCPU = true; if(BindingInfo.Name == NDIDataChannelUtilities::GetNDCSpawnDataName) { bNeedsSpawnDataTable = true; } if (BindingInfo.Name == NDIDataChannelUtilities::SpawnConditionalName || BindingInfo.Name == NDIDataChannelUtilities::SpawnDirectName) { bSpawnsParticles = true; } if(BindingInfo.Name == NDIDataChannelUtilities::WriteName) { bCallsWrite = true; } return true; };
219 Вызывает FNiagaraDataInterfaceUtilities::ForEachVMFunction(Owner, System, HandleVMFunc)
223 Вызывает GPUScriptParameterInfos.Empty()
224 Записывает в TotalParams значение 0
225 Объявляет — auto HandleGpuFunc = [&](const UNiagaraScript* Script, const FNiagaraDataInterfaceGeneratedFunction& BindingInfo) { if (BindingInfo.VariadicInputs.Num() > 0 || BindingInfo.VariadicOutputs.Num() > 0) { const FNiagaraCompileHash ScriptCompileHash = Script->GetComputedVMCompilationId().BaseScriptCompileHash; FNDIDataChannel_GPUScriptParameterAccessInfo& ScriptParamAccessInfo = GPUScriptParameterInfos.FindOrAdd(ScriptCompileHash); for (const auto& Var : BindingInfo.VariadicInputs) { ScriptParamAccessInfo.SortedParameters.AddUnique(Var); } for (const auto& Var : BindingInfo.VariadicOutputs) { ScriptParamAccessInfo.SortedParameters.AddUnique(Var); } } bUsedByGPU = true; if (BindingInfo.DefinitionName == TEXT("GetNDCSpawnData")) { bNeedsSpawnDataTable = true; } return true; };
249 Вызывает FNiagaraDataInterfaceUtilities::ForEachGpuFunction(Owner, System, HandleGpuFunc)
252 Перебор — for (auto& Pair : GPUScriptParameterInfos)
254   Объявляет — FNDIDataChannel_GPUScriptParameterAccessInfo& ScriptParamAccessInfo = Pair.Value;
255   Вызывает NDIDataChannelUtilities::SortParameters(ScriptParamAccessInfo.SortedParameters)
256   Обновляет TotalParams операцией += с ScriptParamAccessInfo.SortedParameters.Num()
```

<a id="sym-367717"></a>

## FNDIDataChannelCompiledData::GatherAccessInfo::__anonbe8808160302

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelCommon.cpp, строка 187 · function

```
FNDIDataChannelCompiledData::GatherAccessInfo::__anonbe8808160302(const UNiagaraScript* Script, const FVMExternalFunctionBindingInfo& BindingInfo)
```

Лямбда AST · строки 187–218

```
186 Захват лямбды — [&]
188 Если (BindingInfo.VariadicInputs.Num() > 0 || BindingInfo.VariadicOutputs.Num() > 0)
191   Объявляет — int32 FuncInfoIdx = FindFunctionInfoIndex(BindingInfo.Name, BindingInfo.VariadicInputs, BindingInfo.VariadicOutputs);
192   Если (FuncInfoIdx == INDEX_NONE)
194     Объявляет — FNDIDataChannelFunctionInfo& FuncInfo = FunctionInfo.AddDefaulted_GetRef();
195     Записывает в FuncInfo.FunctionName значение BindingInfo.Name
196     Записывает в FuncInfo.Inputs значение BindingInfo.VariadicInputs
197     Записывает в FuncInfo.Outputs значение BindingInfo.VariadicOutputs
200 Записывает в bUsedByCPU значение true
202 Если (BindingInfo.Name == NDIDataChannelUtilities::GetNDCSpawnDataName)
204   Записывает в bNeedsSpawnDataTable значение true
207 Если (BindingInfo.Name == NDIDataChannelUtilities::SpawnConditionalName || BindingInfo.Name == NDIDataChannelUtilities::SpawnDirectName)
209   Записывает в bSpawnsParticles значение true
212 Если (BindingInfo.Name == NDIDataChannelUtilities::WriteName)
214   Записывает в bCallsWrite значение true
217 Возвращает true
```

<a id="sym-367718"></a>

## FNDIDataChannelCompiledData::GatherAccessInfo::__anonbe8808160402

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelCommon.cpp, строка 226 · function

```
FNDIDataChannelCompiledData::GatherAccessInfo::__anonbe8808160402(const UNiagaraScript* Script, const FNiagaraDataInterfaceGeneratedFunction& BindingInfo)
```

Лямбда AST · строки 226–248

```
225 Захват лямбды — [&]
227 Если (BindingInfo.VariadicInputs.Num() > 0 || BindingInfo.VariadicOutputs.Num() > 0)
229   Объявляет — const FNiagaraCompileHash ScriptCompileHash = Script->GetComputedVMCompilationId().BaseScriptCompileHash;
230   Объявляет — FNDIDataChannel_GPUScriptParameterAccessInfo& ScriptParamAccessInfo = GPUScriptParameterInfos.FindOrAdd(ScriptCompileHash);
232   Перебор — for (const auto& Var : BindingInfo.VariadicInputs)
234     Вызывает ScriptParamAccessInfo.SortedParameters.AddUnique(Var)
236   Перебор — for (const auto& Var : BindingInfo.VariadicOutputs)
238     Вызывает ScriptParamAccessInfo.SortedParameters.AddUnique(Var)
241 Записывает в bUsedByGPU значение true
243 Если (BindingInfo.DefinitionName == TEXT("GetNDCSpawnData"))
245   Записывает в bNeedsSpawnDataTable значение true
247 Возвращает true
```

<a id="sym-367719"></a>

## FNDIDataChannelCompiledData::Init

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelCommon.cpp, строка 260 · function

```
bool FNDIDataChannelCompiledData::Init(const UNiagaraSystem * System,UNiagaraDataInterface * OwnerDI)
```

AST · строки 260–269

```
262 Вызывает FunctionInfo.Empty()
264 Вызывает check(System)
265 Вызывает check(OwnerDI)
267 Вызывает GatherAccessInfo(System, OwnerDI)
268 Возвращает true
```

<a id="sym-367720"></a>

## FNDIDataChannelCompiledData::FindFunctionInfoIndex

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelCommon.cpp, строка 271 · function

```
int32 FNDIDataChannelCompiledData::FindFunctionInfoIndex(FName Name,const TArray<FNiagaraVariableBase> & VariadicInputs,const TArray<FNiagaraVariableBase> & VariadicOutputs) const
```

AST · строки 271–282

```
273 Цикл — for (int32 FuncIndex = 0; FuncIndex < FunctionInfo.Num(); ++FuncIndex)
275   Объявляет — const FNDIDataChannelFunctionInfo& FuncInfo = FunctionInfo[FuncIndex];
276   Если (FuncInfo.FunctionName == Name && VariadicInputs == FuncInfo.Inputs && VariadicOutputs == FuncInfo.Outputs)
278     Возвращает FuncIndex
281 Возвращает INDEX_NONE
```

<a id="sym-367721"></a>

## NDIDataChannelUtilities::DummyUAVFloat

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelCommon.cpp, строка 295 · prototype

```
const TGlobalResource<FNDIDummyUAV> NDIDataChannelUtilities::DummyUAVFloat(PF_R32_FLOAT,sizeof (float))
```

Реализация для этой записи пока не установлена.

<a id="sym-367722"></a>

## NDIDataChannelUtilities::DummyUAVInt32

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelCommon.cpp, строка 296 · prototype

```
const TGlobalResource<FNDIDummyUAV> NDIDataChannelUtilities::DummyUAVInt32(PF_R32_SINT,sizeof (int32))
```

Реализация для этой записи пока не установлена.

<a id="sym-367723"></a>

## NDIDataChannelUtilities::DummyUAVHalf

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelCommon.cpp, строка 297 · prototype

```
const TGlobalResource<FNDIDummyUAV> NDIDataChannelUtilities::DummyUAVHalf(PF_R16F,sizeof (FFloat16))
```

Реализация для этой записи пока не установлена.

<a id="sym-367724"></a>

## NDIDataChannelUtilities::GetDummyUAVFloat

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelCommon.cpp, строка 299 · function

```
const TGlobalResource<FNDIDummyUAV> & NDIDataChannelUtilities::GetDummyUAVFloat()
```

Границы Ctags · строки 299–302

```
301 Возвращает DummyUAVFloat
```

<a id="sym-367725"></a>

## NDIDataChannelUtilities::GetDummyUAVInt32

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelCommon.cpp, строка 304 · function

```
const TGlobalResource<FNDIDummyUAV> & NDIDataChannelUtilities::GetDummyUAVInt32()
```

Границы Ctags · строки 304–307

```
306 Возвращает DummyUAVInt32
```

<a id="sym-367726"></a>

## NDIDataChannelUtilities::GetDummyUAVHalf

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelCommon.cpp, строка 309 · function

```
const TGlobalResource<FNDIDummyUAV> & NDIDataChannelUtilities::GetDummyUAVHalf()
```

Границы Ctags · строки 309–312

```
311 Возвращает DummyUAVHalf
```

<a id="sym-367727"></a>

## NDIDataChannelUtilities::SortParameters

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelCommon.cpp, строка 314 · function

```
void NDIDataChannelUtilities::SortParameters(TArray<FNiagaraVariableBase> & Parameters)
```

AST · строки 314–325

```
316 Вызывает Parameters.Sort([](const FNiagaraVariableBase& Lhs, const FNiagaraVariableBase& Rhs) { int32 ComparisonDiff = Lhs.GetName().Compare(Rhs.GetName()); if (ComparisonDiff == 0) { ComparisonDiff = Lhs.GetType().GetFName().Compare(Rhs.GetType().GetFName()); } return ComparisonDiff < 0; })
```

<a id="sym-367728"></a>

## NDIDataChannelUtilities::SortParameters::__anonbe8808160502

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelCommon.cpp, строка 317 · function

```
NDIDataChannelUtilities::SortParameters::__anonbe8808160502(const FNiagaraVariableBase& Lhs, const FNiagaraVariableBase& Rhs)
```

Лямбда AST · строки 317–324

```
316 Захват лямбды — []
318 Объявляет — int32 ComparisonDiff = Lhs.GetName().Compare(Rhs.GetName());
319 Если (ComparisonDiff == 0)
321   Записывает в ComparisonDiff значение Lhs.GetType().GetFName().Compare(Rhs.GetType().GetFName())
323 Возвращает ComparisonDiff < 0
```

<a id="sym-367729"></a>

## NDIDataChannelUtilities::GenerateDataChannelAccessHlsl

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelCommon.cpp, строка 329 · function

```
void NDIDataChannelUtilities::GenerateDataChannelAccessHlsl(const FNiagaraDataInterfaceHlslGenerationContext & HlslGenContext,TConstArrayView<FString> CommonTemplateShaderCode,const TMap<FName,FString> & FunctionTemplateMap,FString & OutHLSL)
```

AST с фрагментами · строки 329–717

```
348 Объявляет — TMap<FString, FStringFormatArg> HlslTemplateArgs = { //Common args for all functions {TEXT("ParameterName"), HlslGenContext.ParameterInfo.DataInterfaceHLSLSymbol}, //Per function args. These will be changed with each function written {TEXT("FunctionSymbol"), FString(TEXT("FunctionSymbol"))},//Function symbol which will be a mangled form from the translator. {TEXT("FunctionInputParameters"), FString(TEXT("FunctionInputParameters"))},//Function input parameters written into the function signature. {TEXT("FunctionOutputParameters"), FString(TEXT("FunctionOutputParameters"))},//Function output parameters written into the function signature. {TEXT("DefaultOutputsShaderCode"), FString(TEXT("DefaultOutputsShaderCode"))}, {TEXT("PerParameterFunctionDefinitions"), FString(TEXT("PerParameterFunctionDefinitions"))},//Per parameter helper/access functions {TEXT("PerFunctionParameterShaderCode"), FString(TEXT("PerFunctionParameterShaderCode"))},//Per paraemter shader code embeddded in the DI function body //Per function parameter args. These will be changed with each parameter written {TEXT("FunctionParameterIndex"), TEXT("FunctionParameterIndex")},//Function parameter index allowing us to look up the layout information for the correct parameter to the function. {TEXT("FunctionParameterName"), FString(TEXT("FunctionParameterName"))},//Name of this function parameter. {TEXT("FunctionParameterType"), FString(TEXT("FunctionParameterType"))},//Type of this function parameter. {TEXT("FuncParamShaderCode"), FString(TEXT("PerParamRWCode"))},//Code that does the actual reading or writing to the data channel buffers. //Per component/base type args. These will change with every base type we I/O from the Data Channel. {TEXT("FunctionParameterComponentBufferType"), FString(TEXT("FunctionParameterComponentBufferType"))},//The actual base data buffer type being accessed by a particular DataChannel access code line. Float, Int32, Half etc {TEXT("FunctionParameterComponentName"), FString(TEXT("FunctionParameterComponentName"))},//The name/symbol of the actual member of a parameter that we can I/O from the DataChannel via a standard getter/setter. {TEXT("FunctionParameterComponentType"), FString(TEXT("FunctionParameterComponentType"))},//The type of the actual member of a parameter that we can I/O from the DataChannel via a standard getter/setter. {TEXT("FunctionParameterComponentDefault"), FString(TEXT("FunctionParameterComponentDefault"))}, };
376 Объявляет — FStringFormatArg& FunctionSymbol = HlslTemplateArgs.FindChecked(TEXT("FunctionSymbol"));
378 Объявляет — FStringFormatArg& FunctionInputParameters = HlslTemplateArgs.FindChecked(TEXT("FunctionInputParameters"));
379 Объявляет — FStringFormatArg& FunctionOutputParameters = HlslTemplateArgs.FindChecked(TEXT("FunctionOutputParameters"));
381 Объявляет — FStringFormatArg& DefaultOutputsShaderCode = HlslTemplateArgs.FindChecked(TEXT("DefaultOutputsShaderCode"));
382 Объявляет — FStringFormatArg& PerParameterFunctionDefinitions = HlslTemplateArgs.FindChecked(TEXT("PerParameterFunctionDefinitions"));
383 Объявляет — FStringFormatArg& PerFunctionParameterShaderCode = HlslTemplateArgs.FindChecked(TEXT("PerFunctionParameterShaderCode"));
386 Объявляет — FStringFormatArg& FunctionParameterIndex = HlslTemplateArgs.FindChecked(TEXT("FunctionParameterIndex"));
387 Объявляет — FStringFormatArg& FunctionParameterName = HlslTemplateArgs.FindChecked(TEXT("FunctionParameterName"));
388 Объявляет — FStringFormatArg& FunctionParameterType = HlslTemplateArgs.FindChecked(TEXT("FunctionParameterType"));
389 Объявляет — FStringFormatArg& FuncParamShaderCode = HlslTemplateArgs.FindChecked(TEXT("FuncParamShaderCode"));
392 Объявляет — FStringFormatArg& FunctionParameterComponentBufferType = HlslTemplateArgs.FindChecked(TEXT("FunctionParameterComponentBufferType"));
393 Объявляет — FStringFormatArg& FunctionParameterComponentName = HlslTemplateArgs.FindChecked(TEXT("FunctionParameterComponentName"));
394 Объявляет — FStringFormatArg& FunctionParameterComponentType = HlslTemplateArgs.FindChecked(TEXT("FunctionParameterComponentType"));
395 Объявляет — FStringFormatArg& FunctionParameterComponentDefault = HlslTemplateArgs.FindChecked(TEXT("FunctionParameterComponentDefault"));
403 Объявляет — FString PerParameterReadTemplate = TEXT("\n\
void Read_{FunctionParameterName}_{ParameterName}(FNDCAccessContext_{ParameterName} Context, inout bool bSuccess, inout {FunctionParameterType} {FunctionParameterName})\n\
{\n\
	if(Context.InitForParameter({FunctionParameterIndex}))\n\
	{\n\
		{FuncParamShaderCode}\
	}\n\
	else\n\
	{\n\
		bSuccess = false;\n\
	}\n\
}\n"); FString PerParameterReadCallTemplate = TEXT("Read_{FunctionParameterName}_{ParameterName}(Context, bOutSuccess, {FunctionParameterName});\n");
418 Объявляет — FString PerParameterWriteTemplate = TEXT("\n\
void Write_{FunctionParameterName}_{ParameterName}(FNDCAccessContext_{ParameterName} Context, inout bool bSuccess, {FunctionParameterType} {FunctionParameterName})\n\
{\n\
	if(Context.InitForParameter({FunctionParameterIndex}))\n\
	{\n\
		if(Context.InitForGPUWrite())\n\
		{\n\
			{FuncParamShaderCode}\n\
		}\n\
		if (Context.InitForCPUWrite())\n\
		{\n\
			{FuncParamShaderCode}\n\
		}\n\
	}\n\
	else\n\
	{\n\
		bSuccess = false;\n\
	}\n\
}\n");
437 Объявляет — FString PerParameterWriteCallTemplate = TEXT("Write_{FunctionParameterName}_{ParameterName}(Context, bOutSuccess, {FunctionParameterName});\n");
440 Объявляет — static const FString ReadDataTemplate = TEXT("Context.Read_{FunctionParameterComponentBufferType}({FunctionParameterComponentName});\n");
441 Объявляет — static const FString WriteDataTemplate = TEXT("Context.Write_{FunctionParameterComponentBufferType}({FunctionParameterComponentName});\n");
442 Объявляет — static const FString DefaultsDataTemplate = TEXT("{FunctionParameterComponentName} = {FunctionParameterComponentDefault};\n");
445 Объявляет — TFunction<void(bool, UScriptStruct*, FString&, FString&)> GeneratePerParamShaderCode = [&](bool bRead, UScriptStruct* Struct, FString& OutCode, FString& OutDefaultsCode) { //Intercept positions and replace with FVector3fs if (Struct == FNiagaraPosition::StaticStruct()) { Struct = FNiagaraTypeDefinition::GetVec3Struct(); } if (Struct == FNiagaraTypeDefinition::GetFloatStruct() || Struct == FNiagaraTypeDefinition::GetVec2Struct() || Struct == FNiagaraTypeDefinition::GetVec3Struct() || Struct == FNiagaraTypeDefinition::GetVec4Struct() || Struct == FNiagaraTypeDefinition::GetColorStruct() || Struct == FNiagaraTypeDefinition::GetQuatStruct()) { FunctionParameterComponentBufferType = TEXT("Float"); FNiagaraTypeDefinition Type = FNiagaraTypeDefinition(Struct); FunctionParameterComponentType = HlslGenContext.GetStructHlslTypeName(Type); OutCode += FString::Format(bRead ? *ReadDataTemplate : *WriteDataTemplate, HlslTemplateArgs); FunctionParameterComponentDefault = HlslGenContext.GetHlslDefaultForType(Type); OutDefaultsCode += FString::Format(*DefaultsDataTemplate, HlslTemplateArgs); } else if (Struct == FNiagaraTypeDefinition::GetIntStruct()) { FunctionParameterComponentBufferType = TEXT("Int32"); FNiagaraTypeDefinition Type = FNiagaraTypeDefinition(Struct); FunctionParameterComponentType = HlslGenContext.GetStructHlslTypeName(Type); OutCode += FString::Format(bRead ? *ReadDataTemplate : *WriteDataTemplate, HlslTemplateArgs); FunctionParameterComponentDefault = HlslGenContext.GetHlslDefaultForType(Type); OutDefaultsCode += FString::Format(*DefaultsDataTemplate, HlslTemplateArgs); } else if (Struct == FNiagaraTypeDefinition::GetBoolStruct()) { FunctionParameterComponentBufferType = TEXT("Bool"); FunctionParameterComponentType = HlslGenContext.GetStructHlslTypeName(FNiagaraTypeDefinition::GetIntDef()); OutCode += FString::Format(bRead ? *ReadDataTemplate : *WriteDataTemplate, HlslTemplateArgs); FunctionParameterComponentDefault = HlslGenContext.GetHlslDefaultForType(FNiagaraTypeDefinition::GetIntDef()); OutDefaultsCode += FString::Format(*DefaultsDataTemplate, HlslTemplateArgs); } else { FString PropertyBaseName = FunctionParameterComponentName.StringValue; for (TFieldIterator<FProperty> PropertyIt(Struct, EFieldIteratorFlags::IncludeSuper); PropertyIt; ++PropertyIt) { FunctionParameterComponentName.StringValue = PropertyBaseName; const FProperty* Property = *PropertyIt; if (Property->IsA(FFloatProperty::StaticClass())) { FunctionParameterComponentBufferType = TEXT("Float"); FunctionParameterComponentType = HlslGenContext.GetStructHlslTypeName(FNiagaraTypeDefinition::GetFloatDef()); FunctionParameterComponentName.StringValue += FString::Printf(TEXT(".%s"), *HlslGenContext.GetSanitizedSymbolName(Property->GetName())); OutCode += FString::Format(bRead ? *ReadDataTemplate : *WriteDataTemplate, HlslTemplateArgs); FunctionParameterComponentDefault = HlslGenContext.GetHlslDefaultForType(FNiagaraTypeDefinition::GetFloatDef()); OutDefaultsCode += FString::Format(*DefaultsDataTemplate, HlslTemplateArgs); } else if (Property->IsA(FIntProperty::StaticClass())) { FunctionParameterComponentBufferType = TEXT("Int32"); FunctionParameterComponentType = HlslGenContext.GetStructHlslTypeName(FNiagaraTypeDefinition::GetIntDef()); FunctionParameterComponentName.StringValue += FString::Printf(TEXT(".%s"), *HlslGenContext.GetSanitizedSymbolName(Property->GetName())); OutCode += FString::Format(bRead ? *ReadDataTemplate : *WriteDataTemplate, HlslTemplateArgs); FunctionParameterComponentDefault = HlslGenContext.GetHlslDefaultForType(FNiagaraTypeDefinition::GetIntDef()); OutDefaultsCode += FString::Format(*DefaultsDataTemplate, HlslTemplateArgs); } else if (const FStructProperty* StructProp = CastFieldChecked<const FStructProperty>(Property)) { FunctionParameterComponentName.StringValue += FString::Printf(TEXT(".%s"), *HlslGenContext.GetSanitizedSymbolName(Property->GetName())); FunctionParameterComponentType = HlslGenContext.GetPropertyHlslTypeName(Property); GeneratePerParamShaderCode(bRead, StructProp->Struct, OutCode, OutDefaultsCode); } else { check(false); OutCode += FString::Printf(TEXT("Error! - DataChannel Interface encountered an invalid type when generating it's function hlsl. %s"), *Property->GetName()); } } } };
532 Объявляет — TMap<uint32, FString> FunctionHlslMap;
537 Перебор — for(const FString& TemplateShader : CommonTemplateShaderCode)
539   Обновляет OutHLSL операцией += с FString::Format(*TemplateShader, HlslTemplateArgs)
542 Объявляет — auto GetSignatureHash = [](const FNiagaraFunctionSignature& Sig) { uint32 Ret = GetTypeHash(Sig.Name); for (const FNiagaraVariable& Input : Sig.Inputs) { Ret = HashCombine(Ret, GetTypeHash(Input)); } for (const FNiagaraVariableBase& Output : Sig.Outputs) { Ret = HashCombine(Ret, GetTypeHash(Output)); } return Ret; };
556 Операция — struct FParamAccessInfo { bool bRead; bool bWrite; int32 SortedOffset; }
563 Объявляет — TMap<FNiagaraVariableBase, FParamAccessInfo> ParametersAccessed;
564 Объявляет — TArray<FNiagaraVariableBase> SortedParameters;
567 Цикл — for (int32 FuncIdx = 0; FuncIdx < HlslGenContext.ParameterInfo.GeneratedFunctions.Num(); ++FuncIdx)
569   Объявляет — const FNiagaraDataInterfaceGeneratedFunction& Func = HlslGenContext.ParameterInfo.GeneratedFunctions[FuncIdx];
570   Объявляет — const FNiagaraFunctionSignature& Signature = HlslGenContext.Signatures[FuncIdx];
572   Если (Signature.VariadicInput())
574     Объявляет — int32 StartInput = Signature.VariadicInputStartIndex();
575     Цикл — for (int32 InputIdx = StartInput; InputIdx < Signature.Inputs.Num(); ++InputIdx)
577       Объявляет — const FNiagaraVariable& InputParam = Signature.Inputs[InputIdx];
578       Объявляет — FParamAccessInfo& Access = ParametersAccessed.FindOrAdd(InputParam);
579       Записывает в Access.bWrite значение true
583   Если (Signature.VariadicOutput())
585     Объявляет — int32 StartOutput = Signature.VariadicOutputStartIndex();
586     Цикл — for (int32 OutputIdx = StartOutput; OutputIdx < Signature.Outputs.Num(); ++OutputIdx)
588       Объявляет — const FNiagaraVariable& OutputParam = Signature.Outputs[OutputIdx];
589       Объявляет — FParamAccessInfo& Access = ParametersAccessed.FindOrAdd(OutputParam);
590       Записывает в Access.bRead значение true
596 Вызывает ParametersAccessed.GenerateKeyArray(SortedParameters)
597 Вызывает NDIDataChannelUtilities::SortParameters(SortedParameters)
599 Вызывает DefaultOutputsShaderCode.StringValue.Reset()
601 Вызывает PerParameterFunctionDefinitions.StringValue.Reset()
602 Вызывает FunctionInputParameters.StringValue.Reset()
603 Вызывает FunctionOutputParameters.StringValue.Reset()
608 Цикл — for (int32 ParamIdx = 0; ParamIdx < SortedParameters.Num(); ++ParamIdx)
610   Объявляет — const FNiagaraVariableBase& Param = SortedParameters[ParamIdx];
611   Объявляет — FParamAccessInfo& Access = ParametersAccessed.FindChecked(Param);
612   Записывает в Access.SortedOffset значение ParamIdx
614   Записывает в FunctionParameterIndex значение LexToString(ParamIdx)
615   Записывает в FunctionParameterName значение HlslGenContext.GetSanitizedSymbolName(Param.GetName().ToString())
616   Записывает в FunctionParameterType значение HlslGenContext.GetStructHlslTypeName(Param.GetType())
618   Записывает в FunctionParameterComponentName значение HlslGenContext.GetSanitizedSymbolName(Param.GetName().ToString())
621   Если (Access.bRead)
623     Вызывает FuncParamShaderCode.StringValue.Reset()
624     Вызывает FunctionParameterComponentType.StringValue.Reset()
625     Вызывает FunctionParameterComponentBufferType.StringValue.Reset()
627     Вызывает GeneratePerParamShaderCode(true, Param.GetType().GetScriptStruct(), FuncParamShaderCode.StringValue, DefaultOutputsShaderCode.StringValue)
628     Обновляет PerParameterFunctionDefinitions.StringValue операцией += с FString::Format(*PerParameterReadTemplate, HlslTemplateArgs)
632   Если (Access.bWrite)
634     Вызывает FuncParamShaderCode.StringValue.Reset()
635     Вызывает FunctionParameterComponentType.StringValue.Reset()
636     Вызывает FunctionParameterComponentBufferType.StringValue.Reset()
638     Вызывает GeneratePerParamShaderCode(false, Param.GetType().GetScriptStruct(), FuncParamShaderCode.StringValue, DefaultOutputsShaderCode.StringValue)
639     Обновляет PerParameterFunctionDefinitions.StringValue операцией += с FString::Format(*PerParameterWriteTemplate, HlslTemplateArgs)
644 Объявляет — static FString FirstParamPrefix = TEXT("");
645 Объявляет — static FString ParamPrefix = TEXT(", ");
646 Объявляет — static FString OutputParamPrefix = TEXT("out");
647 Объявляет — static FString InputParamPrefix = TEXT("in");
648 Объявляет — uint32 CurrParamIdx = 0;
649 Цикл — for (int32 FuncIdx = 0; FuncIdx < HlslGenContext.ParameterInfo.GeneratedFunctions.Num(); ++FuncIdx)
651   Объявляет — const FNiagaraDataInterfaceGeneratedFunction& Func = HlslGenContext.ParameterInfo.GeneratedFunctions[FuncIdx];
652   Объявляет — const FNiagaraFunctionSignature& Signature = HlslGenContext.Signatures[FuncIdx];
655   Записывает в FunctionSymbol.StringValue значение HlslGenContext.GetFunctionSignatureSymbol(Signature)
656   Вызывает PerFunctionParameterShaderCode.StringValue.Reset()
658   Объявляет — const FString* FunctionTemplate = FunctionTemplateMap.Find(Signature.Name);
661   Объявляет — uint32 FuncHash = GetSignatureHash(Signature);
662   Объявляет — FString& FunctionHlsl = FunctionHlslMap.FindOrAdd(FuncHash);
663   Если (FunctionHlsl.IsEmpty() && FunctionTemplate != nullptr)
665     Если (Signature.VariadicInput())
667       Объявляет — int32 StartInput = Signature.VariadicInputStartIndex();
668       Цикл — for (int32 InputIdx = StartInput; InputIdx < Signature.Inputs.Num(); ++InputIdx)
670         Объявляет — const FNiagaraVariable& InputParam = Signature.Inputs[InputIdx];
671         Объявляет — FParamAccessInfo& Access = ParametersAccessed.FindChecked(InputParam);
673         Записывает в FunctionParameterName значение HlslGenContext.GetSanitizedSymbolName(InputParam.GetName().ToString())
674         Записывает в FunctionParameterType значение HlslGenContext.GetStructHlslTypeName(InputParam.GetType())
675         Обновляет PerFunctionParameterShaderCode.StringValue операцией += с FString::Format(*PerParameterWriteCallTemplate, HlslTemplateArgs)
678         Объявляет — bool bFirstParam = CurrParamIdx++ == 0;
680         Обновляет FunctionInputParameters.StringValue операцией += с FString::Printf(TEXT("%s%s %s %s"), bFirstParam ? *FirstParamPrefix : *ParamPrefix, *InputParamPrefix, *FunctionParameterType.StringValue, *FunctionParameterName.StringValue)
688     Если (Signature.VariadicOutput())
690       Объявляет — int32 StartOutput = Signature.VariadicOutputStartIndex();
691       Цикл — for (int32 OutputIdx = StartOutput; OutputIdx < Signature.Outputs.Num(); ++OutputIdx)
693         Объявляет — const FNiagaraVariable& OutputParam = Signature.Outputs[OutputIdx];
694         Объявляет — FParamAccessInfo& Access = ParametersAccessed.FindChecked(OutputParam);
696         Записывает в FunctionParameterName значение HlslGenContext.GetSanitizedSymbolName(OutputParam.GetName().ToString())
697         Записывает в FunctionParameterType значение HlslGenContext.GetStructHlslTypeName(OutputParam.GetType())
698         Обновляет PerFunctionParameterShaderCode.StringValue операцией += с FString::Format(*PerParameterReadCallTemplate, HlslTemplateArgs)
701         Объявляет — bool bFirstParam = CurrParamIdx++ == 0;
703         Обновляет FunctionOutputParameters.StringValue операцией += с FString::Printf(TEXT("%s%s %s %s"), bFirstParam ? *FirstParamPrefix : *ParamPrefix, *OutputParamPrefix, *FunctionParameterType.StringValue, *FunctionParameterName.StringValue)
713     Обновляет OutHLSL операцией += с FString::Format(**FunctionTemplate, HlslTemplateArgs)
714     Обновляет OutHLSL операцией += с TEXT("\n")
```

<a id="sym-367730"></a>

## NDIDataChannelUtilities::GenerateDataChannelAccessHlsl::__anonbe8808160602

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelCommon.cpp, строка 446 · function

```
NDIDataChannelUtilities::GenerateDataChannelAccessHlsl::__anonbe8808160602(bool bRead, UScriptStruct* Struct, FString& OutCode, FString& OutDefaultsCode)
```

Лямбда AST · строки 446–527

```
445 Захват лямбды — [&]
448 Если (Struct == FNiagaraPosition::StaticStruct())
450   Записывает в Struct значение FNiagaraTypeDefinition::GetVec3Struct()
453 Если (Struct == FNiagaraTypeDefinition::GetFloatStruct() || Struct == FNiagaraTypeDefinition::GetVec2Struct() || Struct == FNiagaraTypeDefinition::GetVec3Struct() || Struct == FNiagaraTypeDefinition::GetVec4Struct() || Struct == FNiagaraTypeDefinition::GetColorStruct() || Struct == FNiagaraTypeDefinition::GetQuatStruct())
456   Записывает в FunctionParameterComponentBufferType значение TEXT("Float")
457   Объявляет — FNiagaraTypeDefinition Type = FNiagaraTypeDefinition(Struct);
459   Записывает в FunctionParameterComponentType значение HlslGenContext.GetStructHlslTypeName(Type)
460   Обновляет OutCode операцией += с FString::Format(bRead ? *ReadDataTemplate : *WriteDataTemplate, HlslTemplateArgs)
462   Записывает в FunctionParameterComponentDefault значение HlslGenContext.GetHlslDefaultForType(Type)
463   Обновляет OutDefaultsCode операцией += с FString::Format(*DefaultsDataTemplate, HlslTemplateArgs)
465 Иначе
465   Если (Struct == FNiagaraTypeDefinition::GetIntStruct())
467     Записывает в FunctionParameterComponentBufferType значение TEXT("Int32")
468     Объявляет — FNiagaraTypeDefinition Type = FNiagaraTypeDefinition(Struct);
470     Записывает в FunctionParameterComponentType значение HlslGenContext.GetStructHlslTypeName(Type)
471     Обновляет OutCode операцией += с FString::Format(bRead ? *ReadDataTemplate : *WriteDataTemplate, HlslTemplateArgs)
473     Записывает в FunctionParameterComponentDefault значение HlslGenContext.GetHlslDefaultForType(Type)
474     Обновляет OutDefaultsCode операцией += с FString::Format(*DefaultsDataTemplate, HlslTemplateArgs)
476   Иначе
476     Если (Struct == FNiagaraTypeDefinition::GetBoolStruct())
478       Записывает в FunctionParameterComponentBufferType значение TEXT("Bool")
479       Записывает в FunctionParameterComponentType значение HlslGenContext.GetStructHlslTypeName(FNiagaraTypeDefinition::GetIntDef())
480       Обновляет OutCode операцией += с FString::Format(bRead ? *ReadDataTemplate : *WriteDataTemplate, HlslTemplateArgs)
482       Записывает в FunctionParameterComponentDefault значение HlslGenContext.GetHlslDefaultForType(FNiagaraTypeDefinition::GetIntDef())
483       Обновляет OutDefaultsCode операцией += с FString::Format(*DefaultsDataTemplate, HlslTemplateArgs)
485     Иначе
487       Объявляет — FString PropertyBaseName = FunctionParameterComponentName.StringValue;
489       Цикл — for (TFieldIterator<FProperty> PropertyIt(Struct, EFieldIteratorFlags::IncludeSuper); PropertyIt; ++PropertyIt)
491         Записывает в FunctionParameterComponentName.StringValue значение PropertyBaseName
492         Объявляет — const FProperty* Property = *PropertyIt;
494         Если (Property->IsA(FFloatProperty::StaticClass()))
496           Записывает в FunctionParameterComponentBufferType значение TEXT("Float")
497           Записывает в FunctionParameterComponentType значение HlslGenContext.GetStructHlslTypeName(FNiagaraTypeDefinition::GetFloatDef())
498           Обновляет FunctionParameterComponentName.StringValue операцией += с FString::Printf(TEXT(".%s"), *HlslGenContext.GetSanitizedSymbolName(Property->GetName()))
499           Обновляет OutCode операцией += с FString::Format(bRead ? *ReadDataTemplate : *WriteDataTemplate, HlslTemplateArgs)
501           Записывает в FunctionParameterComponentDefault значение HlslGenContext.GetHlslDefaultForType(FNiagaraTypeDefinition::GetFloatDef())
502           Обновляет OutDefaultsCode операцией += с FString::Format(*DefaultsDataTemplate, HlslTemplateArgs)
504         Иначе
504           Если (Property->IsA(FIntProperty::StaticClass()))
506             Записывает в FunctionParameterComponentBufferType значение TEXT("Int32")
507             Записывает в FunctionParameterComponentType значение HlslGenContext.GetStructHlslTypeName(FNiagaraTypeDefinition::GetIntDef())
508             Обновляет FunctionParameterComponentName.StringValue операцией += с FString::Printf(TEXT(".%s"), *HlslGenContext.GetSanitizedSymbolName(Property->GetName()))
509             Обновляет OutCode операцией += с FString::Format(bRead ? *ReadDataTemplate : *WriteDataTemplate, HlslTemplateArgs)
511             Записывает в FunctionParameterComponentDefault значение HlslGenContext.GetHlslDefaultForType(FNiagaraTypeDefinition::GetIntDef())
512             Обновляет OutDefaultsCode операцией += с FString::Format(*DefaultsDataTemplate, HlslTemplateArgs)
514           Иначе
514             Если (const FStructProperty* StructProp = CastFieldChecked<const FStructProperty>(Property))
516               Обновляет FunctionParameterComponentName.StringValue операцией += с FString::Printf(TEXT(".%s"), *HlslGenContext.GetSanitizedSymbolName(Property->GetName()))
517               Записывает в FunctionParameterComponentType значение HlslGenContext.GetPropertyHlslTypeName(Property)
518               Вызывает GeneratePerParamShaderCode(bRead, StructProp->Struct, OutCode, OutDefaultsCode)
520             Иначе
522               Вызывает check(false)
523               Обновляет OutCode операцией += с FString::Printf(TEXT("Error! - DataChannel Interface encountered an invalid type when generating it's function hlsl. %s"), *Property->GetName())
```

<a id="sym-367731"></a>

## NDIDataChannelUtilities::GenerateDataChannelAccessHlsl::__anonbe8808160702

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelCommon.cpp, строка 543 · function

```
NDIDataChannelUtilities::GenerateDataChannelAccessHlsl::__anonbe8808160702(const FNiagaraFunctionSignature& Sig)
```

Лямбда AST · строки 543–554

```
542 Захват лямбды — []
544 Объявляет — uint32 Ret = GetTypeHash(Sig.Name);
545 Перебор — for (const FNiagaraVariable& Input : Sig.Inputs)
547   Записывает в Ret значение HashCombine(Ret, GetTypeHash(Input))
549 Перебор — for (const FNiagaraVariableBase& Output : Sig.Outputs)
551   Записывает в Ret значение HashCombine(Ret, GetTypeHash(Output))
553 Возвращает Ret
```

<a id="sym-367732"></a>

## DecodeVariableFromSpecifiers

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 70 · function

```
FNiagaraVariableBase DecodeVariableFromSpecifiers(const FVMExternalFunctionBindingInfo & BindingInfo)
```

AST · строки 70–87

```
72 Объявляет — const FVMFunctionSpecifier* NameSpec = BindingInfo.FindSpecifier(VarNameKey);
73 Объявляет — const FVMFunctionSpecifier* TypeSpec = BindingInfo.FindSpecifier(VarTypeKey);
74 Если (NameSpec && TypeSpec)
76   Объявляет — FStringOutputDevice ErrorOut;
77   Объявляет — const UScriptStruct* TypeStruct = FNiagaraTypeDefinition::StaticStruct();
78   Объявляет — FNiagaraTypeDefinition TypeDef;
79   Если (TypeStruct->ImportText(*TypeSpec->Value.ToString(), &TypeDef, nullptr, PPF_None, &ErrorOut, TypeStruct->GetName(), true))
81     Возвращает FNiagaraVariableBase(TypeDef, NameSpec->Value)
84   Вызывает UE_LOGF(LogNiagara, Error, "%ls", *ErrorOut)
86 Возвращает FNiagaraVariableBase()
```

<a id="sym-367733"></a>

## NDIDataChannelReadLocal::GetFunctionSig_Num

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 106 · function

```
const FNiagaraFunctionSignature & NDIDataChannelReadLocal::GetFunctionSig_Num()
```

Границы Ctags с фрагментами · строки 106–121

```
108 Объявляет — static FNiagaraFunctionSignature Sig;
109 Если (!Sig.IsValid())
111   Записывает в Sig.Name значение NAME_Num
112   Ветка препроцессора — #if WITH_EDITORONLY_DATA
113     Записывает в Sig.Description значение LOCTEXT("NumFunctionDescription", "Returns the current number of elements in the Data Channel being read.")
114     Вызывает NIAGARA_ADD_FUNCTION_SOURCE_INFO(Sig)
116   Записывает в Sig.bMemberFunction значение true
117   Вызывает Sig.AddInput(FNiagaraVariable(FNiagaraTypeDefinition(UNiagaraDataInterfaceDataChannelRead::StaticClass()), TEXT("DataChannel interface")))
118   Вызывает Sig.AddOutput(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Num")))
120 Возвращает Sig
```

<a id="sym-367734"></a>

## NDIDataChannelReadLocal::GetFunctionSig_GetNDCSpawnData

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 123 · function

```
const FNiagaraFunctionSignature & NDIDataChannelReadLocal::GetFunctionSig_GetNDCSpawnData()
```

Границы Ctags с фрагментами · строки 123–143

```
125 Объявляет — static FNiagaraFunctionSignature Sig;
126 Если (!Sig.IsValid())
128   Записывает в Sig.Name значение NDIDataChannelUtilities::GetNDCSpawnDataName
129   Ветка препроцессора — #if WITH_EDITORONLY_DATA
130     Записывает в Sig.Description значение LOCTEXT("GetNDCSpawnInfoFunctionDescription", "Returns data in relation the the NDC item that spawned this particle. Only valid for particles spawned from NDC and only on the frame in which they're spawned.")
131     Вызывает NIAGARA_ADD_FUNCTION_SOURCE_INFO(Sig)
133   Записывает в Sig.bMemberFunction значение true
134   Записывает в Sig.ModuleUsageBitmask значение ENiagaraScriptUsageMask::Particle
135   Вызывает Sig.AddInput(FNiagaraVariable(FNiagaraTypeDefinition(UNiagaraDataInterfaceDataChannelRead::StaticClass()), TEXT("DataChannel interface")))
136   Вызывает Sig.AddInputWithoutDefault(FNiagaraVariable(FNiagaraTypeDefinition(FNiagaraEmitterID::StaticStruct()), TEXT("Emitter ID")), LOCTEXT("EmitterIDDesc", "ID of the emitter we'd like to spawn into. This can be obtained from Engine.Emitter.ID."))
137   Вызывает Sig.AddInputWithDefault(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Spawned Particle Exec Index")), 0, LOCTEXT("GetNDCSpawnData_InExecIndexDesc","The execution index of the spawned particle."))
138   Вызывает Sig.AddOutput(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("NDC Index")), LOCTEXT("GetNDCSpawnData_OutNDCIndexDesc","Index of the NDC item that spawned this particle. Can be used to read the NDC data and initialize the spawning particle with data from the NDC."))
139   Вызывает Sig.AddOutput(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("NDC Spawn Index")), LOCTEXT("GetNDCSpawnData_OutNDCSpawnIndexDesc","The index of this particle in relation to all the particle spawned by the same NDC item. Similar to Exec Index but for particles spawned by the same NDC item."))
140   Вызывает Sig.AddOutput(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("NDC Spawn Count")), LOCTEXT("GetNDCSpawnData_OutNDCSpawnCountDesc","The number of particles spawned by the same NDC item."))
142 Возвращает Sig
```

<a id="sym-367735"></a>

## NDIDataChannelReadLocal::GetFunctionSig_Read

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 145 · function

```
const FNiagaraFunctionSignature & NDIDataChannelReadLocal::GetFunctionSig_Read()
```

Границы Ctags с фрагментами · строки 145–163

```
147 Объявляет — static FNiagaraFunctionSignature Sig;
148 Если (!Sig.IsValid())
150   Записывает в Sig.Name значение NAME_Read
151   Ветка препроцессора — #if WITH_EDITORONLY_DATA
152     Записывает в Sig.Description значение LOCTEXT("ReadFunctionDescription", "Reads Data Channel data at a specific index. Any values we read that are not in the Data Channel data are set to their default values. Returns success if there was a valid Data Channel entry to read from at the given index.")
153     Вызывает NIAGARA_ADD_FUNCTION_SOURCE_INFO(Sig)
155   Записывает в Sig.bMemberFunction значение true
156   Записывает в Sig.bReadFunction значение true
157   Вызывает Sig.AddInput(FNiagaraVariable(FNiagaraTypeDefinition(UNiagaraDataInterfaceDataChannelRead::StaticClass()), TEXT("DataChannel interface")))
158   Вызывает Sig.AddInputWithDefault(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Index")), 0, LOCTEXT("ConsumeIndexInputDesc", "The index to read."))
159   Вызывает Sig.AddOutput(FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Success")), LOCTEXT("ConsumeSuccessOutputDesc", "True if all reads succeeded."))
160   Записывает в Sig.RequiredOutputs значение IntCastChecked<int16>(Sig.Outputs.Num())
162 Возвращает Sig
```

<a id="sym-367736"></a>

## NDIDataChannelReadLocal::GetFunctionSig_Consume

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 165 · function

```
const FNiagaraFunctionSignature & NDIDataChannelReadLocal::GetFunctionSig_Consume()
```

Границы Ctags с фрагментами · строки 165–184

```
167 Объявляет — static FNiagaraFunctionSignature Sig;
168 Если (!Sig.IsValid())
170   Записывает в Sig.Name значение NAME_Consume
171   Ветка препроцессора — #if WITH_EDITORONLY_DATA
172     Записывает в Sig.Description значение LOCTEXT("ConsumeFunctionDescription", "Consumes an item from the Data Channel and reads the specified values. Any values we read that are not in the Data Channel data are set to their default values. Returns success if an entry was available to be consumed in the Data Channel.")
173     Вызывает NIAGARA_ADD_FUNCTION_SOURCE_INFO(Sig)
175   Записывает в Sig.bMemberFunction значение true
176   Записывает в Sig.bReadFunction значение true
177   Вызывает Sig.AddInput(FNiagaraVariable(FNiagaraTypeDefinition(UNiagaraDataInterfaceDataChannelRead::StaticClass()), TEXT("DataChannel interface")))
178   Вызывает Sig.AddInputWithDefault(FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Consume")), FNiagaraBool(true), LOCTEXT("ConsumeInputDesc", "True if this instance (particle/emitter etc) should consume data from the Data Channel in this call."))
179   Вызывает Sig.AddOutput(FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Success")), LOCTEXT("ConsumeSuccessOutputDesc", "True if all reads succeeded."))
180   Вызывает Sig.AddOutput(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Index")), LOCTEXT("ConsumeIndexOutputDesc", "The index we actually read from. If reading failed this can be -1. This allows subsequent reads of the Data Channel at this index."))
181   Записывает в Sig.RequiredOutputs значение IntCastChecked<int16>(Sig.Outputs.Num())
183 Возвращает Sig
```

<a id="sym-367737"></a>

## NDIDataChannelReadLocal::GetFunctionSig_SpawnConditional

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 192 · function

```
const FNiagaraFunctionSignature & NDIDataChannelReadLocal::GetFunctionSig_SpawnConditional()
```

Границы Ctags с фрагментами · строки 192–221

```
194 Объявляет — static FNiagaraFunctionSignature Sig;
195 Если (!Sig.IsValid())
197   Записывает в Sig.Name значение NAME_SpawnConditional
198   Ветка препроцессора — #if WITH_EDITORONLY_DATA
199     Записывает в NIAGARA_ADD_FUNCTION_SOURCE_INFO(Sig) Sig.Description значение LOCTEXT("SpawnCustomFunctionDescription", "Will Spawn particles into the given Emitter between Min and Max counts for every element in the Data Channel.\n\
		Can take optional additional parameters as conditions on spawning. The data passed into the function will be compared against the contents of each Data Channel element.\n\
		For example, you could spawn only for NDC items that match a particular value of an enum.\n\
		For compound data types that contain multiple component floats or ints, comparisons are done on a per component basis.\n\
		For example if you add a Vector condition parameter it will be compared against each component of the corresponding Vector in the Data Channel.\n\
		Result = (Param.X == ChannelValue.X) && (Param.Y == ChannelValue.Y) && (Param.Z == ChannelValue.Z)")
206     Записывает в Sig.FunctionVersion значение static_cast<uint32>(FunctionVersion_SpawnConditional::EmitterIDParameter)
208   Записывает в Sig.bMemberFunction значение true
209   Записывает в Sig.bRequiresExecPin значение true
210   Записывает в Sig.ModuleUsageBitmask значение ENiagaraScriptUsageMask::Emitter | ENiagaraScriptUsageMask::System
211   Вызывает Sig.AddInput(FNiagaraVariable(FNiagaraTypeDefinition(UNiagaraDataInterfaceDataChannelRead::StaticClass()), TEXT("DataChannel interface")))
212   Вызывает Sig.AddInputWithDefault(FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Enable")), FNiagaraBool(true), LOCTEXT("SpawnEnableInputDesc", "Enable or disable this function call. If false, this call with have no effect."))
213   Вызывает Sig.AddInputWithoutDefault(FNiagaraVariable(FNiagaraTypeDefinition(FNiagaraEmitterID::StaticStruct()), TEXT("Emitter ID")), LOCTEXT("EmitterIDDesc", "ID of the emitter we'd like to spawn into. This can be obtained from Engine.Emitter.ID."))
214   Вызывает Sig.AddInput(FNiagaraVariable(StaticEnum<ENDIDataChannelSpawnMode>(), TEXT("Mode")), LOCTEXT("SpawnCondModeInputDesc", "Controls how this function will interact with other calls to spawn functions. Spawn counts for each NDC can be accumulated or overwritten."))
215   Вызывает Sig.AddInput(FNiagaraVariable(StaticEnum<ENiagaraConditionalOperator>(), TEXT("Operator")), LOCTEXT("SpawnCondOpInputDesc", "Compare the input against the Data Channel value:\n\n[Input] [Condition] [Data Channel Value]\n\nFor example:\nSpawn if [100] is [greater than] [Data Channel 'Height' Variable]"))
216   Вызывает Sig.AddInputWithDefault(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Min Spawn Count")), 1, LOCTEXT("MinSpawnCountInputDesc", "Minimum number of particles to spawn for each element in the Data Channel."))
217   Вызывает Sig.AddInputWithDefault(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Max Spawn Count")), 1, LOCTEXT("MaxSpawnCountInputDesc", "Maximum number of particles to spawn for each element in the Data Channel."))
218   Записывает в Sig.RequiredInputs значение IntCastChecked<int16>(Sig.Inputs.Num())
220 Возвращает Sig
```

<a id="sym-367738"></a>

## NDIDataChannelReadLocal::GetFunctionSig_SpawnDirect

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 223 · function

```
const FNiagaraFunctionSignature & NDIDataChannelReadLocal::GetFunctionSig_SpawnDirect()
```

Границы Ctags с фрагментами · строки 223–248

```
225 Объявляет — static FNiagaraFunctionSignature Sig;
226 Если (!Sig.IsValid())
228   Записывает в Sig.Name значение NAME_SpawnDirect
229   Ветка препроцессора — #if WITH_EDITORONLY_DATA
230     Записывает в Sig.Description значение LOCTEXT("SpawnDirectFunctionDescription", "Spawns particles into a given emitter for each entry in the Data Channel. Spawn count is determined directly from a value in the Data Channel. Additional per NDC item random scale and a clamp is available.")
231     Вызывает NIAGARA_ADD_FUNCTION_SOURCE_INFO(Sig)
233   Вызывает Sig.FunctionSpecifiers.Add(VarNameKey)
234   Вызывает Sig.FunctionSpecifiers.Add(VarTypeKey)
235   Записывает в Sig.bMemberFunction значение true
236   Записывает в Sig.bRequiresExecPin значение true
237   Записывает в Sig.ModuleUsageBitmask значение ENiagaraScriptUsageMask::Emitter | ENiagaraScriptUsageMask::System
238   Вызывает Sig.AddInput(FNiagaraVariable(FNiagaraTypeDefinition(UNiagaraDataInterfaceDataChannelRead::StaticClass()), TEXT("DataChannel interface")))
239   Вызывает Sig.AddInputWithDefault(FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Enable")), FNiagaraBool(true), LOCTEXT("SpawnEnableInputDesc", "Enable or disable this function call. If false, this call with have no effect."))
240   Вызывает Sig.AddInputWithoutDefault(FNiagaraVariable(FNiagaraTypeDefinition(FNiagaraEmitterID::StaticStruct()), TEXT("Emitter ID")), LOCTEXT("EmitterIDDesc", "ID of the emitter we'd like to spawn into. This can be obtained from Engine.Emitter.ID."))
241   Вызывает Sig.AddInput(FNiagaraVariable(StaticEnum<ENDIDataChannelSpawnMode>(), TEXT("Mode")), LOCTEXT("SpawnCondModeInputDesc", "Controls how this function will interact with other calls to spawn functions. Spawn counts for each NDC can be accumulated or overwritten."))
242   Вызывает Sig.AddInputWithDefault(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("RandomScaleMin")), 1.0f, LOCTEXT("SpawnDirectRandomScaleMinInputDesc", "Minimum value for an additional random scale applied to each NDC spawn count."))
243   Вызывает Sig.AddInputWithDefault(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("RandomScaleMax")), 1.0f, LOCTEXT("SpawnDirectRandomScaleMaxInputDesc", "Maximum value for an additional random scale applied to each NDC spawn count."))
244   Вызывает Sig.AddInputWithDefault(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("ClampMin")), 0, LOCTEXT("SpawnDirectClampMinInputDesc", "Minimum Spawn Count to use after random scale is applied."))
245   Вызывает Sig.AddInputWithDefault(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("ClampMax")), 1, LOCTEXT("SpawnDirectClampMaxInputDesc", "Maximum Spawn Count to use after random scale is applied. If < 0, No max clamp is applied."))
247 Возвращает Sig
```

<a id="sym-367739"></a>

## NDIDataChannelReadLocal::GetFunctionSig_ScaleSpawnCount

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 250 · function

```
const FNiagaraFunctionSignature & NDIDataChannelReadLocal::GetFunctionSig_ScaleSpawnCount()
```

Границы Ctags с фрагментами · строки 250–275

```
252 Объявляет — static FNiagaraFunctionSignature Sig;
253 Если (!Sig.IsValid())
255   Записывает в Sig.Name значение NAME_ScaleSpawnCount
256   Ветка препроцессора — #if WITH_EDITORONLY_DATA
257     Записывает в Sig.Description значение LOCTEXT("ScaleSpawnCountFunctionDescription", "Applies a scaling value for each NDC Item spawn count based on a variable in the NDC data. Optional additional random scale and clamp operations to the value read from each NDC entry.")
258     Вызывает NIAGARA_ADD_FUNCTION_SOURCE_INFO(Sig)
260   Вызывает Sig.FunctionSpecifiers.Add(VarNameKey)
261   Вызывает Sig.FunctionSpecifiers.Add(VarTypeKey)
262   Записывает в Sig.bMemberFunction значение true
263   Записывает в Sig.bRequiresExecPin значение true
264   Записывает в Sig.ModuleUsageBitmask значение ENiagaraScriptUsageMask::Emitter | ENiagaraScriptUsageMask::System
265   Вызывает Sig.AddInput(FNiagaraVariable(FNiagaraTypeDefinition(UNiagaraDataInterfaceDataChannelRead::StaticClass()), TEXT("DataChannel interface")))
266   Вызывает Sig.AddInputWithDefault(FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Enable")), FNiagaraBool(true), LOCTEXT("SpawnEnableInputDesc", "Enable or disable this function call. If false, this call with have no effect."))
267   Вызывает Sig.AddInputWithoutDefault(FNiagaraVariable(FNiagaraTypeDefinition(FNiagaraEmitterID::StaticStruct()), TEXT("Emitter ID")), LOCTEXT("EmitterIDDesc", "ID of the emitter we'd like to spawn into. This can be obtained from Engine.Emitter.ID."))
268   Вызывает Sig.AddInput(FNiagaraVariable(StaticEnum<ENDIDataChannelSpawnScaleMode>(), TEXT("Mode")), LOCTEXT("SpawnScaleModeInputDesc", "Control whether to override or combine this scale with previously set scales when calling this function multiple times."))
269   Вызывает Sig.AddInputWithDefault(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("RandomScaleMin")), 1.0f, LOCTEXT("ScaleSpawnCountRandomScaleMinInputDesc", "Minimum value for a random additional scale applied to each NDC spawn."))
270   Вызывает Sig.AddInputWithDefault(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("RandomScaleMax")), 1.0f, LOCTEXT("ScaleSpawnCountRandomScaleMaxInputDesc", "Maximum value for a random additional scale applied to each NDC spawn."))
271   Вызывает Sig.AddInputWithDefault(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("ClampMin")), 0.0f, LOCTEXT("ScaleSpawnCountClampMinInputDesc", "A minimum value for the scale value. If < 0 then no minimum is applied to the final scale."))
272   Вызывает Sig.AddInputWithDefault(FNiagaraVariable(FNiagaraTypeDefinition::GetFloatDef(), TEXT("ClampMax")), 1.0f, LOCTEXT("ScaleSpawnCountClampMaxInputDesc", "A maximum value for the scale value. If < 0 then no maximum is applied to the final scale."))
274 Возвращает Sig
```

<a id="sym-367740"></a>

## NDIDataChannelReadLocal::BuildFunctionTemplateMap

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 279 · function

```
void NDIDataChannelReadLocal::BuildFunctionTemplateMap(TArray<FString> & OutCommonTemplateShaders,TMap<FName,FString> & OutMap)
```

AST · строки 279–286

```
281 Вызывает LoadShaderSourceFile(TemplateShaderFile_Common, EShaderPlatform::SP_PCD3D_SM5, &OutCommonTemplateShaders.AddDefaulted_GetRef(), nullptr)
282 Вызывает LoadShaderSourceFile(TemplateShaderFile_ReadCommon, EShaderPlatform::SP_PCD3D_SM5, &OutCommonTemplateShaders.AddDefaulted_GetRef(), nullptr)
284 Вызывает LoadShaderSourceFile(TemplateShaderFile_Read, EShaderPlatform::SP_PCD3D_SM5, &OutMap.Add(NAME_Read), nullptr)
285 Вызывает LoadShaderSourceFile(TemplateShaderFile_Consume, EShaderPlatform::SP_PCD3D_SM5, &OutMap.Add(NAME_Consume), nullptr)
```

<a id="sym-367741"></a>

## FNDIDataChannelReadInstanceData::~FNDIDataChannelReadInstanceData

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 327 · function

```
FNDIDataChannelReadInstanceData::~FNDIDataChannelReadInstanceData()
```

Передаёт управление check с аргументами DataChannelData == nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 327–331

```
330 Вызывает check(DataChannelData == nullptr)
```

<a id="sym-367742"></a>

## FNDIDataChannelReadInstanceData::GetReadBufferCPU

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 333 · function

```
FNiagaraDataBuffer * FNDIDataChannelReadInstanceData::GetReadBufferCPU(bool bPrevFrame) const
```

AST · строки 333–350

```
335 Если (DataChannelData)
337   Возвращает DataChannelData->GetCPUData(bPrevFrame)
349 Возвращает nullptr
```

<a id="sym-367743"></a>

## FNDIDataChannelReadInstanceData::Init

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 352 · function

```
bool FNDIDataChannelReadInstanceData::Init(UNiagaraDataInterfaceDataChannelRead * Interface,FNiagaraSystemInstance * Instance)
```

AST · строки 352–357

```
354 Объявляет — bool bSuccess = Tick(Interface, Instance, true);
355 Обновляет bSuccess операцией &= с PostTick(Interface, Instance)
356 Возвращает bSuccess
```

<a id="sym-367744"></a>

## FNDIDataChannelReadInstanceData::Cleanup

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 359 · function

```
void FNDIDataChannelReadInstanceData::Cleanup(UNiagaraDataInterfaceDataChannelRead * Interface,FNiagaraSystemInstance * Instance)
```

Передаёт управление SetDataChannelData с аргументами nullptr, Interface. Сам вызов записан как отдельная инструкция.

AST · строки 359–362

```
361 Вызывает SetDataChannelData(nullptr, Interface)
```

<a id="sym-367745"></a>

## FNDIDataChannelReadInstanceData::SetDataChannelData

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 364 · function

```
void FNDIDataChannelReadInstanceData::SetDataChannelData(FNiagaraDataChannelDataPtr NewData,UNiagaraDataInterfaceDataChannelRead * Interface)
```

AST · строки 364–390

```
366 Если (DataChannelData == NewData)
368   Завершает вызов без значения
371 Объявляет — FNDIDataChannelCompiledData& CompiledData = Interface->GetCompiledData();
377 Если (CompiledData.UsedByGPU() && CompiledData.SpawnsParticles())
379   Если (DataChannelData)
381     Вызывает DataChannelData->UnregisterGPUSpawningReader()
383   Если (NewData)
385     Вызывает NewData->RegisterGPUSpawningReader()
389 Записывает в DataChannelData значение NewData
```

<a id="sym-367746"></a>

## FNDIDataChannelReadInstanceData::Tick

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 392 · function

```
bool FNDIDataChannelReadInstanceData::Tick(UNiagaraDataInterfaceDataChannelRead * Interface,FNiagaraSystemInstance * Instance,bool bIsInit)
```

AST · строки 392–607

```
394 Записывает в ConsumeIndex значение 0
395 Перебор — for(auto& EmitterInstDataPair : EmitterInstanceData)
397   Вызывает EmitterInstDataPair.Value.Reset()
400 Объявляет — const FNDIDataChannelCompiledData& CompiledData = Interface->GetCompiledData();
403 Если (CompiledData.UsedByCPU() == false && CompiledData.UsedByGPU() == false)
406   Возвращает true
409 Записывает в Owner значение Instance
412 Объявляет — TArray<FNiagaraVariableBase> MissingParams;
471 Объявляет — UNiagaraDataChannelHandler* DataChannelPtr = DataChannel.Get();
472 Если (DataChannelPtr == nullptr)
474   Вызывает SetDataChannelData(nullptr, Interface)
475   Записывает в ChachedDataSetLayoutHash значение INDEX_NONE
476   Объявляет — UWorld* World = Instance->GetWorld();
477   Если (FNiagaraWorldManager* WorldMan = FNiagaraWorldManager::Get(World))
479     Если (UNiagaraDataChannelHandler* NewChannelHandler = WorldMan->GetDataChannelManager().FindDataChannelHandler(Interface->Channel))
481       Записывает в DataChannelPtr значение NewChannelHandler
482       Записывает в DataChannel значение NewChannelHandler
484     Иначе
486       Вызывает UE_LOGF(LogNiagara, Warning, "Failed to find or add Naigara DataChannel Channel: %ls", *Interface->Channel.GetName())
487       Возвращает false
493 Если (DataChannelPtr)
495   Объявляет — bool bNDCDataIsValid = DataChannelData && DataChannelData->IsLayoutValid(DataChannelPtr);
496   Если (!bIsInit && (bNDCDataIsValid == false || Interface->bUpdateSourceDataEveryTick))
498     Объявляет — FNDCAccessContextInst& AccessContext = DataChannelPtr->GetTransientAccessContext();
499     Если (AccessContext.IsValid() && AccessContext.GetScriptStruct() != FNDCAccessContextLegacy::StaticStruct())
501       Если (!Interface->bAutoLinkToSpawningNDC)
504         Записывает в AccessContext значение Interface->AccessContext
507       Объявляет — FNDCAccessContextBase& ContextTyped = AccessContext.GetChecked<FNDCAccessContextBase>();
508       Записывает в ContextTyped.OwningComponent значение Instance->GetAttachComponent()
509       Записывает в ContextTyped.bIsAutoLinkingSystem значение Interface->bAutoLinkToSpawningNDC
510       Вызывает SetDataChannelData(DataChannelPtr->FindData(AccessContext, ENiagaraResourceAccess::ReadOnly), Interface)
512     Иначе
515       Объявляет — FNiagaraDataChannelSearchParameters SearchParams(Instance->GetAttachComponent());
516       Вызывает SetDataChannelData(DataChannelPtr->FindData(SearchParams, ENiagaraResourceAccess::ReadOnly), Interface)
520   Если (const UNiagaraDataChannel* ChannelPtr = DataChannelPtr->GetDataChannel())
522     Если (!bIsInit && ChannelPtr->ShouldEnforceTickGroupReadWriteOrder() && Interface->bReadCurrentFrame)
524       Объявляет — ETickingGroup CurrTG = DataChannelPtr->GetCurrentTickGroup();
525       Объявляет — ETickingGroup MinTickGroup = Interface->CalculateTickGroup(nullptr);
526       Если (CurrTG < MinTickGroup)
528         Объявляет — static UEnum* TGEnum = StaticEnum<ETickingGroup>();
529         Вызывает UE_LOGF(LogNiagara, Warning, "NDC Read DI is required to tick on or after %ls but is reading in %ls. This may cause us to have incorrectly ordered reads and writes to this NDC and thereform miss data." , *TGEnum->GetDisplayNameTextByValue((int32)MinTickGroup).ToString() , *TGEnum->GetDisplayNameTextByValue((int32)CurrTG).ToString())
536   Объявляет — const FNiagaraDataSetCompiledData& CPUSourceDataCompiledData = DataChannelPtr->GetDataChannel()->GetLayoutInfo()->GetDataSetCompiledData();
537   Объявляет — const FNiagaraDataSetCompiledData& GPUSourceDataCompiledData = DataChannelPtr->GetDataChannel()->GetLayoutInfo()->GetDataSetCompiledDataGPU();
538   Вызывает check(CPUSourceDataCompiledData.GetLayoutHash() && CPUSourceDataCompiledData.GetLayoutHash() == GPUSourceDataCompiledData.GetLayoutHash())
539   Объявляет — uint64 SourceDataLayoutHash = CPUSourceDataCompiledData.GetLayoutHash();
540   Объявляет — bool bChanged = SourceDataLayoutHash != ChachedDataSetLayoutHash;
545   Если (bChanged)
547     Записывает в ChachedDataSetLayoutHash значение SourceDataLayoutHash
551     Записывает в bUpdateFunctionBindingRTData значение CompiledData.UsedByGPU()
552     Объявляет — int32 NumFuncs = CompiledData.GetFunctionInfo().Num();
553     Вызывает FuncToDataSetBindingInfo.SetNum(NumFuncs)
555     Цикл — for (int32 BindingIdx = 0; BindingIdx < NumFuncs; ++BindingIdx)
557       Объявляет — const FNDIDataChannelFunctionInfo& FuncInfo = CompiledData.GetFunctionInfo()[BindingIdx];
559       Объявляет — FNDIDataChannel_FuncToDataSetBindingPtr& BindingPtr = FuncToDataSetBindingInfo[BindingIdx];
560       Записывает в BindingPtr значение FNDIDataChannelLayoutManager::Get().GetLayoutInfo(FuncInfo, CPUSourceDataCompiledData, MissingParams)
566 Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_BUILD_TEST
567   Если (MissingParams.Num() > 0)
569     Объявляет — FString MissingParamsString;
570     Перебор — for (FNiagaraVariableBase& MissingParam : MissingParams)
572       Обновляет MissingParamsString операцией += с FString::Printf(TEXT("%s %s\n"), *MissingParam.GetType().GetName(), *MissingParam.GetName().ToString())
575     Вызывает UE_LOGF(LogNiagara, Warning, "Niagara Data Channel Reader Interface is trying to read parameters that do not exist in this channel.\nIt's likely that the Data Channel Definition has been changed and this system needs to be updated.\nData Channel: %ls\nSystem: %ls\nComponent:%ls\nMissing Parameters:\n%ls\n" , *DataChannel->GetDataChannel()->GetName() , *Instance->GetSystem()->GetPathName() , *Instance->GetAttachComponent()->GetPathName() , *MissingParamsString)
583 Если (!DataChannel.IsValid() /*&& !SourceDI.IsValid()*/)
585   Вызывает UE_LOGF(LogNiagara, Warning, "Niagara Data Channel Reader Interface could not find a valid Data Channel.\nData Channel: %ls\nSystem: %ls\nComponent:%ls\n" , Interface->Channel ? *Interface->Channel->GetName() : TEXT("None") , *Instance->GetSystem()->GetPathName() , *Instance->GetAttachComponent()->GetPathName())
589   Возвращает false
593 Если (FuncToDataSetBindingInfo.Num() != Interface->GetCompiledData().GetFunctionInfo().Num())
595   Возвращает false
598 Перебор — for (const FNDIDataChannel_FuncToDataSetBindingPtr& FuncBinding : FuncToDataSetBindingInfo)
600   Если (FuncBinding.IsValid() == false || FuncBinding->IsValid() == false)
602     Возвращает false
606 Возвращает true
```

<a id="sym-367747"></a>

## FNDIDataChannelReadInstanceData::PostTick

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 609 · function

```
bool FNDIDataChannelReadInstanceData::PostTick(UNiagaraDataInterfaceDataChannelRead * Interface,FNiagaraSystemInstance * Instance)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 609–612

```
611 Возвращает true
```

<a id="sym-367748"></a>

## UNiagaraDataInterfaceDataChannelRead::UNiagaraDataInterfaceDataChannelRead

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 616 · function

```
UNiagaraDataInterfaceDataChannelRead::UNiagaraDataInterfaceDataChannelRead(FObjectInitializer const & ObjectInitializer)
```

AST · строки 616–620

```
617 Инициализирует — : Super(ObjectInitializer)
619 Вызывает Proxy.Reset(new FNiagaraDataInterfaceProxy_DataChannelRead())
```

<a id="sym-367749"></a>

## UNiagaraDataInterfaceDataChannelRead::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 622 · function

```
void UNiagaraDataInterfaceDataChannelRead::PostInitProperties()
```

AST · строки 622–631

```
624 Вызывает Super::PostInitProperties()
626 Если (HasAnyFlags(RF_ClassDefaultObject) && INiagaraModule::DataChannelsEnabled())
628   Объявляет — ENiagaraTypeRegistryFlags Flags = ENiagaraTypeRegistryFlags::AllowNotUserVariable | ENiagaraTypeRegistryFlags::AllowParameter;
629   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(GetClass()), Flags)
```

<a id="sym-367750"></a>

## UNiagaraDataInterfaceDataChannelRead::BeginDestroy

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 633 · function

```
void UNiagaraDataInterfaceDataChannelRead::BeginDestroy()
```

Передаёт управление Super::BeginDestroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 633–636

```
635 Вызывает Super::BeginDestroy()
```

<a id="sym-367751"></a>

## UNiagaraDataInterfaceDataChannelRead::Serialize

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 638 · function

```
void UNiagaraDataInterfaceDataChannelRead::Serialize(FArchive & Ar)
```

AST · строки 638–650

```
640 Вызывает Ar.UsingCustomVersion(FNiagaraCustomVersion::GUID)
641 Объявляет — const int32 NiagaraVersion = Ar.CustomVer(FNiagaraCustomVersion::GUID);
644 Если (NiagaraVersion < FNiagaraCustomVersion::NDCSpawnGroupOverrideDisabledByDefault)
646   Записывает в bOverrideSpawnGroupToDataChannelIndex значение true
649 Вызывает Super::Serialize(Ar)
```

<a id="sym-367752"></a>

## UNiagaraDataInterfaceDataChannelRead::PostLoad

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 652 · function

```
void UNiagaraDataInterfaceDataChannelRead::PostLoad()
```

AST · строки 652–662

```
654 Вызывает Super::PostLoad()
656 Если (Channel)
658   Вызывает Channel->ConditionalPostLoad()
661 Вызывает InitAccessContext()
```

<a id="sym-367753"></a>

## UNiagaraDataInterfaceDataChannelRead::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 665 · function

```
void UNiagaraDataInterfaceDataChannelRead::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 665–674

```
667 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
669 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UNiagaraDataInterfaceDataChannelRead, Channel) || PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UNiagaraDataInterfaceDataChannelRead, bAutoLinkToSpawningNDC))
672   Вызывает InitAccessContext()
```

<a id="sym-367754"></a>

## UNiagaraDataInterfaceDataChannelRead::InitAccessContext

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 677 · function

```
void UNiagaraDataInterfaceDataChannelRead::InitAccessContext()
```

AST · строки 677–697

```
679 Объявляет — UNiagaraDataChannel* NDC = Channel ? Channel->Get() : nullptr;
680 Если (NDC && !bAutoLinkToSpawningNDC)
682   Объявляет — const UScriptStruct* CtxStruct = NDC->GetAccessContextType().Get();
684   Если (CtxStruct == FNDCAccessContextLegacy::StaticStruct())
686     Вызывает AccessContext.Reset()
688   Иначе
688     Если (AccessContext.IsValid() == false || CtxStruct != AccessContext.GetScriptStruct())
690       Вызывает AccessContext.Init(NDC->GetAccessContextType())
693 Иначе
695   Вызывает AccessContext.Reset()
```

<a id="sym-367755"></a>

## UNiagaraDataInterfaceDataChannelRead::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 699 · function

```
bool UNiagaraDataInterfaceDataChannelRead::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

AST · строки 699–714

```
701 Объявляет — FNDIDataChannelReadInstanceData* InstanceData = new (PerInstanceData) FNDIDataChannelReadInstanceData;
703 Если (INiagaraModule::DataChannelsEnabled() == false)
705   Возвращает false
708 Если (InstanceData->Init(this, SystemInstance) == false)
710   Возвращает false
713 Возвращает true
```

<a id="sym-367756"></a>

## UNiagaraDataInterfaceDataChannelRead::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 716 · function

```
void UNiagaraDataInterfaceDataChannelRead::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

AST · строки 716–729

```
718 Объявляет — FNDIDataChannelReadInstanceData* InstanceData = static_cast<FNDIDataChannelReadInstanceData*>(PerInstanceData);
719 Вызывает InstanceData->Cleanup(this, SystemInstance)
720 Вызывает InstanceData->~FNDIDataChannelReadInstanceData()
722 Вызывает ENQUEUE_RENDER_COMMAND(RemoveProxy) ( [RT_Proxy = GetProxyAs<FNiagaraDataInterfaceProxy_DataChannelRead>(), InstanceID = SystemInstance->GetId()](FRHICommandListImmediate& CmdList) { RT_Proxy->SystemInstancesToProxyData_RT.Remove(InstanceID); } )
```

<a id="sym-367757"></a>

## UNiagaraDataInterfaceDataChannelRead::DestroyPerInstanceData::__anon1bfcbe690102

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 725 · function

```
UNiagaraDataInterfaceDataChannelRead::DestroyPerInstanceData::__anon1bfcbe690102(FRHICommandListImmediate& CmdList)
```

Лямбда AST · строки 725–727

```
724 Захват лямбды — [RT_Proxy = GetProxyAs<FNiagaraDataInterfaceProxy_DataChannelRead>(), InstanceID = SystemInstance->GetId()]
726 Вызывает RT_Proxy->SystemInstancesToProxyData_RT.Remove(InstanceID)
```

<a id="sym-367758"></a>

## UNiagaraDataInterfaceDataChannelRead::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 731 · function

```
int32 UNiagaraDataInterfaceDataChannelRead::PerInstanceDataSize() const
```

Возвращает результат sizeof с аргументами FNDIDataChannelReadInstanceData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 731–734

```
733 Возвращает sizeof(FNDIDataChannelReadInstanceData)
```

<a id="sym-367759"></a>

## UNiagaraDataInterfaceDataChannelRead::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 736 · function

```
bool UNiagaraDataInterfaceDataChannelRead::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

AST · строки 736–758

```
738 Вызывает SCOPE_CYCLE_COUNTER(STAT_NDIDataChannelRead_Tick)
739 Вызывает check(SystemInstance)
741 Если (INiagaraModule::DataChannelsEnabled() == false)
743   Возвращает true
746 Объявляет — FNDIDataChannelReadInstanceData* InstanceData = static_cast<FNDIDataChannelReadInstanceData*>(PerInstanceData);
747 Если (!InstanceData)
749   Возвращает true
752 Если (InstanceData->Tick(this, SystemInstance) == false)
754   Возвращает true
757 Возвращает false
```

<a id="sym-367760"></a>

## UNiagaraDataInterfaceDataChannelRead::PerInstanceTickPostSimulate

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 760 · function

```
bool UNiagaraDataInterfaceDataChannelRead::PerInstanceTickPostSimulate(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

AST · строки 760–782

```
762 Вызывает SCOPE_CYCLE_COUNTER(STAT_NDIDataChannelRead_PostTick)
763 Вызывает check(SystemInstance)
765 Если (INiagaraModule::DataChannelsEnabled() == false)
767   Возвращает true
770 Объявляет — FNDIDataChannelReadInstanceData* InstanceData = static_cast<FNDIDataChannelReadInstanceData*>(PerInstanceData);
771 Если (!InstanceData)
773   Возвращает true
776 Если (InstanceData->PostTick(this, SystemInstance) == false)
778   Возвращает true
781 Возвращает false
```

<a id="sym-367761"></a>

## UNiagaraDataInterfaceDataChannelRead::PostStageTick

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 784 · function

```
void UNiagaraDataInterfaceDataChannelRead::PostStageTick(FNDICpuPostStageContext & Context)
```

AST · строки 784–905

```
786 Объявляет — FNDIDataChannelReadInstanceData* InstanceData = Context.GetPerInstanceData<FNDIDataChannelReadInstanceData>();
788 Вызывает check(InstanceData)
789 Вызывает check(Context.Usage == ENiagaraScriptUsage::EmitterUpdateScript || Context.Usage == ENiagaraScriptUsage::SystemUpdateScript)
791 Записывает в InstanceData->NDCElementCountAtSpawn значение INDEX_NONE
793 Перебор — for (auto& EmitterInstanceDataPair : InstanceData->EmitterInstanceData)
795   Объявляет — FNDIDataChannelRead_EmitterInstanceData& EmitterInstData = EmitterInstanceDataPair.Value;
796   Объявляет — FNiagaraEmitterInstance* TargetEmitter = EmitterInstanceDataPair.Key;
797   Если (TargetEmitter == nullptr || EmitterInstData.NDCSpawnCounts.Num() == 0)
799     Вызывает EmitterInstData.Reset()
800     Переходит к следующей итерации — continue;
803   Если (InstanceData->NDCElementCountAtSpawn == INDEX_NONE)
805     Записывает в InstanceData->NDCElementCountAtSpawn значение EmitterInstData.NDCSpawnCounts.Num()
808   Вызывает check(EmitterInstData.NDCSpawnCounts.Num() == InstanceData->NDCElementCountAtSpawn)
810   Объявляет — TArray<uint32> PerNDCSpawnCounts;
811   Вызывает PerNDCSpawnCounts.Reserve(EmitterInstData.NDCSpawnCounts.Num())
812   Перебор — for(FNDIDataChannelRead_EmitterSpawnInfo& Info : EmitterInstData.NDCSpawnCounts)
814     Вызывает PerNDCSpawnCounts.Add(Info.Get())
817   Вызывает EmitterInstData.Reset()
820   Если (FNiagaraEmitterInstanceImpl* StatefulEmitter = TargetEmitter->AsStateful())
822     Если (bOverrideSpawnGroupToDataChannelIndex)
825       Объявляет — FNiagaraSpawnInfo NewSpawnInfo(0, 0.0f, 0.0f, 0);
826       Цикл — for (int32 i = 0; i < PerNDCSpawnCounts.Num(); ++i)
828         Объявляет — uint32 SpawnCount = PerNDCSpawnCounts[i];
829         Если (SpawnCount > 0)
831           Записывает в NewSpawnInfo.Count значение SpawnCount
832           Записывает в NewSpawnInfo.SpawnGroup значение i
833           Вызывает StatefulEmitter->GetSpawnInfo().Emplace(NewSpawnInfo)
837     Иначе
840       Объявляет — FNiagaraSpawnInfo NewSpawnInfo(0, 0.0f, 0.0f, 0);
841       Цикл — for (int32 i = 0; i < PerNDCSpawnCounts.Num(); ++i)
843         Обновляет NewSpawnInfo.Count операцией += с PerNDCSpawnCounts[i]
845       Вызывает StatefulEmitter->GetSpawnInfo().Emplace(NewSpawnInfo)
848     Если (CompiledData.NeedSpawnDataTable())
858       Объявляет — int32* SpawnDataBuckets = EmitterInstData.NDCSpawnData.NDCSpawnDataBuckets;
860       Объявляет — TArray<int32>& NDCSpawnData = EmitterInstData.NDCSpawnData.NDCSpawnData;
863       Объявляет — uint32 TotalNDCSpawnDataSize = PerNDCSpawnCounts.Num();
865       Цикл — for (int32 i = 0; i < PerNDCSpawnCounts.Num(); ++i)
867         Объявляет — uint32 Count = PerNDCSpawnCounts[i];
870         Вызывает NDCSpawnData.Add(Count)
872         Цикл — for (uint32 Bucket = 0; Bucket < 16; ++Bucket)
874           Объявляет — uint32 BucketSize = (1 << 15) >> Bucket;
875           Объявляет — uint32 Mask = (0xFFFF >> (Bucket + 1));
876           Объявляет — uint32 CountMasked = Count & ~Mask;
877           Обновляет Count операцией &= с Mask
878           Объявляет — uint32 NumBucketEntries = CountMasked / BucketSize;
879           Обновляет SpawnDataBuckets[Bucket] операцией += с NumBucketEntries
880           Обновляет TotalNDCSpawnDataSize операцией += с NumBucketEntries
885       Цикл — for (int32 Bucket = 0; Bucket < 16; ++Bucket)
887         Объявляет — uint32 BucketSize = (1 << 15) >> Bucket;
888         Объявляет — uint32 StartSize = NDCSpawnData.Num();
889         Цикл — for (int32 i = 0; i < PerNDCSpawnCounts.Num(); ++i)
891           Объявляет — uint32& Count = PerNDCSpawnCounts[i];
892           Цикл с условием — while (Count >= BucketSize)
894             Обновляет Count операцией -= с BucketSize
895             Вызывает NDCSpawnData.Add(i)
899         Объявляет — uint32 EndSize = NDCSpawnData.Num();
900         Вызывает check(EndSize - StartSize == SpawnDataBuckets[Bucket])
```

<a id="sym-367762"></a>

## UNiagaraDataInterfaceDataChannelRead::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 907 · function

```
void UNiagaraDataInterfaceDataChannelRead::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

AST · строки 907–994

```
909 Объявляет — const FNDIDataChannelReadInstanceData& SourceData = *reinterpret_cast<const FNDIDataChannelReadInstanceData*>(PerInstanceData);
910 Объявляет — FNDIDataChannelReadInstanceData_RT* TargetData = new(DataForRenderThread) FNDIDataChannelReadInstanceData_RT();
913 Записывает в TargetData->ChannelDataRTProxy значение SourceData.DataChannelData ? SourceData.DataChannelData->GetRTProxy() : nullptr
915 Объявляет — bool bReadPrevFrame = bReadCurrentFrame == false || GNDCReadForcePrevFrame;
916 Записывает в TargetData->bReadPrevFrame значение bReadPrevFrame
917 Записывает в TargetData->NDCElementCountAtSpawn значение SourceData.NDCElementCountAtSpawn
919 Если (SourceData.bUpdateFunctionBindingRTData && INiagaraModule::DataChannelsEnabled())
921   Записывает в SourceData.bUpdateFunctionBindingRTData значение false
923   Объявляет — const FNiagaraDataSetCompiledData& GPUCompiledData = SourceData.DataChannel->GetDataChannel()->GetLayoutInfo()->GetDataSetCompiledDataGPU();
924   Вызывает TargetData->ScriptParamInfo.Init(CompiledData, GPUCompiledData)
935 Объявляет — auto GetEmitterNDCSpawnDataSize = [](const FNDIDataChannelRead_EmitterInstanceData& EmitterInstData) { return 16 + EmitterInstData.NDCSpawnData.NDCSpawnData.Num(); };
940 Объявляет — uint32 NumEmitters = SourceData.EmitterInstanceData.Num();
941 Объявляет — uint32 TotalPacckedNDCSpawnDataSize = 0;
942 Объявляет — int32 MaxEmitterIndex = 0;
943 Перебор — for (const TPair<FNiagaraEmitterInstance*, FNDIDataChannelRead_EmitterInstanceData>& EmitterInstDataPair : SourceData.EmitterInstanceData)
945   Если (const FNiagaraEmitterInstance* EmitterInst = EmitterInstDataPair.Key)
947     Объявляет — const FNDIDataChannelRead_EmitterInstanceData& EmitterInstData = EmitterInstDataPair.Value;
949     Обновляет TotalPacckedNDCSpawnDataSize операцией += с GetEmitterNDCSpawnDataSize(EmitterInstData)
950     Объявляет — FNiagaraEmitterID ID = EmitterInst->GetEmitterID();
951     Записывает в MaxEmitterIndex значение FMath::Max(MaxEmitterIndex, ID.ID)
956 Обновляет TotalPacckedNDCSpawnDataSize операцией += с (MaxEmitterIndex + 1)
958 Вызывает TargetData->NDCSpawnData.Reset(TotalPacckedNDCSpawnDataSize)
959 Объявляет — TArray<int32>& TargetNDCSpawnData = TargetData->NDCSpawnData;
962 Вызывает TargetNDCSpawnData.AddZeroed(MaxEmitterIndex + 1)
964 Объявляет — uint32 CurrentSpawnDataOffset = TargetNDCSpawnData.Num();
966 Перебор — for (const TPair<FNiagaraEmitterInstance*, FNDIDataChannelRead_EmitterInstanceData>& EmitterInstDataPair : SourceData.EmitterInstanceData)
968   Если (const FNiagaraEmitterInstance* EmitterInst = EmitterInstDataPair.Key)
970     Объявляет — const FNDIDataChannelRead_EmitterInstanceData& EmitterInstData = EmitterInstDataPair.Value;
971     Если (EmitterInst->GetGPUContext() == nullptr)
973       Переходит к следующей итерации — continue;
977     Объявляет — uint32 EmitterNDCSpawnDataSize = GetEmitterNDCSpawnDataSize(EmitterInstData);
980     Объявляет — FNiagaraEmitterID EmitterID = EmitterInst->GetEmitterID();
981     Записывает в TargetNDCSpawnData[EmitterID.ID] значение CurrentSpawnDataOffset
983     Обновляет CurrentSpawnDataOffset операцией += с EmitterNDCSpawnDataSize
986     Цикл — for (int32 i = 0; i < 16; ++i)
988       Вызывает TargetNDCSpawnData.Add(EmitterInstData.NDCSpawnData.NDCSpawnDataBuckets[i])
990     Вызывает TargetNDCSpawnData.Append(EmitterInstData.NDCSpawnData.NDCSpawnData)
```

<a id="sym-367763"></a>

## UNiagaraDataInterfaceDataChannelRead::ProvidePerInstanceDataForRenderThread::__anon1bfcbe690202

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 936 · function

```
UNiagaraDataInterfaceDataChannelRead::ProvidePerInstanceDataForRenderThread::__anon1bfcbe690202(const FNDIDataChannelRead_EmitterInstanceData& EmitterInstData)
```

Лямбда AST · строки 936–938

```
935 Захват лямбды — []
937 Возвращает 16 + EmitterInstData.NDCSpawnData.NDCSpawnData.Num()
```

<a id="sym-367764"></a>

## UNiagaraDataInterfaceDataChannelRead::GetEmitterDependencies

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 996 · function

```
void UNiagaraDataInterfaceDataChannelRead::GetEmitterDependencies(UNiagaraSystem * Asset,TArray<FVersionedNiagaraEmitter> & Dependencies) const
```

AST · строки 996–1026

```
997 Пустое тело функции.
```

<a id="sym-367765"></a>

## UNiagaraDataInterfaceDataChannelRead::HasTickGroupPrereqs

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1028 · function

```
bool UNiagaraDataInterfaceDataChannelRead::HasTickGroupPrereqs() const
```

AST · строки 1028–1039

```
1030 Если (GNDCReadForceTG >= 0 && GNDCReadForceTG < (int32)ETickingGroup::TG_MAX)
1032   Возвращает true
1034 Иначе
1034   Если (Channel && Channel->Get())
1036     Возвращает Channel->Get()->ShouldEnforceTickGroupReadWriteOrder()
1038 Возвращает false
```

<a id="sym-367766"></a>

## UNiagaraDataInterfaceDataChannelRead::CalculateTickGroup

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1041 · function

```
ETickingGroup UNiagaraDataInterfaceDataChannelRead::CalculateTickGroup(const void * PerInstanceData) const
```

AST · строки 1041–1053

```
1043 Если (GNDCReadForceTG >= 0 && GNDCReadForceTG < (int32)ETickingGroup::TG_MAX)
1045   Возвращает (ETickingGroup)GNDCReadForceTG
1047 Иначе
1047   Если (Channel && Channel->Get() && Channel->Get()->ShouldEnforceTickGroupReadWriteOrder())
1049     Возвращает (ETickingGroup)((int32)Channel->Get()->GetFinalWriteTickGroup() + 1)
1052 Возвращает NiagaraFirstTickGroup
```

<a id="sym-367767"></a>

## UNiagaraDataInterfaceDataChannelRead::PostCompile

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1057 · function

```
void UNiagaraDataInterfaceDataChannelRead::PostCompile(const UNiagaraSystem & OwningSystem)
```

Передаёт управление CompiledData.Init с аргументами &OwningSystem, this. Сам вызов записан как отдельная инструкция.

AST · строки 1057–1060

```
1059 Вызывает CompiledData.Init(&OwningSystem, this)
```

<a id="sym-367768"></a>

## UNiagaraDataInterfaceDataChannelRead::GetFeedback

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1067 · function

```
void UNiagaraDataInterfaceDataChannelRead::GetFeedback(UNiagaraSystem * InAsset,UNiagaraComponent * InComponent,TArray<FNiagaraDataInterfaceError> & OutErrors,TArray<FNiagaraDataInterfaceFeedback> & OutWarnings,TArray<FNiagaraDataInterfaceFeedback> & OutInfo)
```

AST · строки 1067–1170

```
1069 Вызывает Super::GetFeedback(InAsset, InComponent, OutErrors, OutWarnings, OutInfo)
1071 Объявляет — INiagaraModule& NiagaraModule = FModuleManager::GetModuleChecked<INiagaraModule>("Niagara");
1072 Объявляет — const INiagaraEditorOnlyDataUtilities& EditorOnlyDataUtilities = NiagaraModule.GetEditorOnlyDataUtilities();
1073 Объявляет — UNiagaraDataInterface* RuntimeInstanceOfThis = InAsset && EditorOnlyDataUtilities.IsEditorDataInterfaceInstance(this) ? EditorOnlyDataUtilities.GetResolvedRuntimeInstanceForEditorDataInterfaceInstance(*InAsset, *this) : this;
1077 Объявляет — UNiagaraDataInterfaceDataChannelRead* RuntimeReadDI = Cast<UNiagaraDataInterfaceDataChannelRead>(RuntimeInstanceOfThis);
1079 Если (!RuntimeReadDI)
1081   Завершает вызов без значения
1084 Если (RuntimeReadDI->Channel == nullptr)
1086   Вызывает OutErrors.Emplace(LOCTEXT("DataChannelMissingFmt", "Data Channel Interface has no valid Data Channel."), LOCTEXT("DataChannelMissingErrorSummaryFmt", "Missing Data Channel."), FNiagaraDataInterfaceFix())
1090   Завершает вызов без значения
1095 Если (const UNiagaraDataChannel* DataChannel = RuntimeReadDI->Channel->Get())
1098   Объявляет — TConstArrayView<FNiagaraDataChannelVariable> ChannelVars = DataChannel->GetVariables();
1099   Перебор — for (const FNDIDataChannelFunctionInfo& FuncInfo : RuntimeReadDI->GetCompiledData().GetFunctionInfo())
1101     Объявляет — TArray<FNiagaraVariableBase> MissingParams;
1103     Объявляет — auto VerifyChannelContainsParams = [&](const TArray<FNiagaraVariableBase>& Parameters) { for (const FNiagaraVariableBase& FuncParam : Parameters) { bool bParamFound = false; for (const FNiagaraDataChannelVariable& ChannelVar : ChannelVars) { //We have to convert each channel var to SWC for comparison with the function variables as there is no reliable way to go back from the SWC function var to the originating LWC var. FNiagaraVariable SWCVar(ChannelVar); if(ChannelVar.GetType().IsEnum() == false) { UScriptStruct* ChannelSWCStruct = FNiagaraTypeHelper::GetSWCStruct(ChannelVar.GetType().GetScriptStruct()); if (ChannelSWCStruct) { FNiagaraTypeDefinition SWCType(ChannelSWCStruct, FNiagaraTypeDefinition::EAllowUnfriendlyStruct::Deny); SWCVar = FNiagaraVariable(SWCType, ChannelVar.GetName()); } } if (SWCVar == FuncParam) { bParamFound = true; break; } } if (bParamFound == false) { MissingParams.Add(FuncParam); } } };
1135     Вызывает VerifyChannelContainsParams(FuncInfo.Inputs)
1136     Вызывает VerifyChannelContainsParams(FuncInfo.Outputs)
1138     Если (MissingParams.Num() > 0)
1140       Объявляет — FTextBuilder Builder;
1141       Вызывает Builder.AppendLineFormat(LOCTEXT("FuncParamMissingFromDataChannelErrorFmt", "Accessing variables that do not exist in Data Channel {0}."), FText::FromString(Channel.GetName()))
1142       Перебор — for(FNiagaraVariableBase& Param : MissingParams)
1144         Вызывает Builder.AppendLineFormat(LOCTEXT("FuncParamMissingFromDataChannelErrorLineFmt", "{0} {1}"), Param.GetType().GetNameText(), FText::FromName(Param.GetName()))
1147       Вызывает OutErrors.Emplace(Builder.ToText(), LOCTEXT("FuncParamMissingFromDataChannelErrorSummaryFmt", "Data Channel DI function is accessing invalid parameters."), FNiagaraDataInterfaceFix())
1151 Иначе
1153   Вызывает OutErrors.Emplace(FText::Format(LOCTEXT("DataChannelDoesNotExistErrorFmt", "Data Channel {0} does not exist. It may have been deleted."), FText::FromString(Channel.GetName())), LOCTEXT("DataChannelDoesNotExistErrorSummaryFmt", "Data Channel DI is accesssinga a Data Channel that doesn't exist."), FNiagaraDataInterfaceFix())
```

<a id="sym-367769"></a>

## UNiagaraDataInterfaceDataChannelRead::GetFeedback::__anon1bfcbe690302

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1104 · function

```
UNiagaraDataInterfaceDataChannelRead::GetFeedback::__anon1bfcbe690302(const TArray<FNiagaraVariableBase>& Parameters)
```

Лямбда AST · строки 1104–1134

```
1103 Захват лямбды — [&]
1105 Перебор — for (const FNiagaraVariableBase& FuncParam : Parameters)
1107   Объявляет — bool bParamFound = false;
1108   Перебор — for (const FNiagaraDataChannelVariable& ChannelVar : ChannelVars)
1111     Объявляет — FNiagaraVariable SWCVar(ChannelVar);
1112     Если (ChannelVar.GetType().IsEnum() == false)
1114       Объявляет — UScriptStruct* ChannelSWCStruct = FNiagaraTypeHelper::GetSWCStruct(ChannelVar.GetType().GetScriptStruct());
1115       Если (ChannelSWCStruct)
1117         Объявляет — FNiagaraTypeDefinition SWCType(ChannelSWCStruct, FNiagaraTypeDefinition::EAllowUnfriendlyStruct::Deny);
1118         Записывает в SWCVar значение FNiagaraVariable(SWCType, ChannelVar.GetName())
1122     Если (SWCVar == FuncParam)
1124       Записывает в bParamFound значение true
1125       Выходит из ближайшего цикла или switch — break;
1129   Если (bParamFound == false)
1131     Вызывает MissingParams.Add(FuncParam)
```

<a id="sym-367770"></a>

## UNiagaraDataInterfaceDataChannelRead::ValidateFunction

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1172 · function

```
void UNiagaraDataInterfaceDataChannelRead::ValidateFunction(const FNiagaraFunctionSignature & Function,TArray<FText> & OutValidationErrors)
```

Передаёт управление Super::ValidateFunction с аргументами Function, OutValidationErrors. Сам вызов записан как отдельная инструкция.

AST · строки 1172–1180

```
1174 Вызывает Super::ValidateFunction(Function, OutValidationErrors)
```

<a id="sym-367771"></a>

## UNiagaraDataInterfaceDataChannelRead::FindSourceDI

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1185 · function

```
UNiagaraDataInterfaceDataChannelWrite * UNiagaraDataInterfaceDataChannelRead::FindSourceDI() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1185–1215

```
1214 Возвращает nullptr
```

<a id="sym-367772"></a>

## UNiagaraDataInterfaceDataChannelRead::Equals

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1217 · function

```
bool UNiagaraDataInterfaceDataChannelRead::Equals(const UNiagaraDataInterface * Other) const
```

AST · строки 1217–1238

```
1220 Если (const UNiagaraDataInterfaceDataChannelRead* OtherTyped = CastChecked<UNiagaraDataInterfaceDataChannelRead>(Other))
1222   Если (Super::Equals(Other) && //Scope == OtherTyped->Scope && //Source == OtherTyped->Source && Channel == OtherTyped->Channel && AccessContext == OtherTyped->AccessContext && bAutoLinkToSpawningNDC == OtherTyped->bAutoLinkToSpawningNDC && bReadCurrentFrame == OtherTyped->bReadCurrentFrame && bUpdateSourceDataEveryTick == OtherTyped->bUpdateSourceDataEveryTick && bOverrideSpawnGroupToDataChannelIndex == OtherTyped->bOverrideSpawnGroupToDataChannelIndex && bOnlySpawnOnceOnSubticks == OtherTyped->bOnlySpawnOnceOnSubticks)
1233     Возвращает true
1237 Возвращает false
```

<a id="sym-367773"></a>

## UNiagaraDataInterfaceDataChannelRead::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1240 · function

```
bool UNiagaraDataInterfaceDataChannelRead::CopyToInternal(UNiagaraDataInterface * Destination) const
```

AST · строки 1240–1264

```
1243 Если (!Super::CopyToInternal(Destination))
1245   Возвращает false
1248 Если (UNiagaraDataInterfaceDataChannelRead* DestTyped = CastChecked<UNiagaraDataInterfaceDataChannelRead>(Destination))
1252   Записывает в DestTyped->Channel значение Channel
1253   Записывает в DestTyped->CompiledData значение CompiledData
1254   Записывает в DestTyped->AccessContext значение AccessContext
1255   Записывает в DestTyped->bAutoLinkToSpawningNDC значение bAutoLinkToSpawningNDC
1256   Записывает в DestTyped->bReadCurrentFrame значение bReadCurrentFrame
1257   Записывает в DestTyped->bUpdateSourceDataEveryTick значение bUpdateSourceDataEveryTick
1258   Записывает в DestTyped->bOverrideSpawnGroupToDataChannelIndex значение bOverrideSpawnGroupToDataChannelIndex
1259   Записывает в DestTyped->bOnlySpawnOnceOnSubticks значение bOnlySpawnOnceOnSubticks
1260   Возвращает true
1263 Возвращает false
```

<a id="sym-367774"></a>

## UNiagaraDataInterfaceDataChannelRead::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1267 · function

```
void UNiagaraDataInterfaceDataChannelRead::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

AST · строки 1267–1279

```
1272 Вызывает OutFunctions.Add(NDIDataChannelReadLocal::GetFunctionSig_Num())
1273 Вызывает OutFunctions.Add(NDIDataChannelReadLocal::GetFunctionSig_GetNDCSpawnData())
1274 Вызывает OutFunctions.Add(NDIDataChannelReadLocal::GetFunctionSig_Read())
1275 Вызывает OutFunctions.Add(NDIDataChannelReadLocal::GetFunctionSig_Consume())
1276 Вызывает OutFunctions.Add(NDIDataChannelReadLocal::GetFunctionSig_SpawnConditional())
1277 Вызывает OutFunctions.Add(NDIDataChannelReadLocal::GetFunctionSig_SpawnDirect())
1278 Вызывает OutFunctions.Add(NDIDataChannelReadLocal::GetFunctionSig_ScaleSpawnCount())
```

<a id="sym-367775"></a>

## UNiagaraDataInterfaceDataChannelRead::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1282 · function

```
void UNiagaraDataInterfaceDataChannelRead::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

AST · строки 1282–1377

```
1284 Если (BindingInfo.Name == NDIDataChannelReadLocal::NAME_Num)
1286   Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceDataChannelRead::Num)
1288 Иначе
1288   Если (BindingInfo.Name == NDIDataChannelUtilities::GetNDCSpawnDataName)
1290     Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceDataChannelRead::GetNDCSpawnData)
1292   Иначе
1292     Если (BindingInfo.Name == NDIDataChannelReadLocal::NAME_SpawnDirect)
1295       Объявляет — FNiagaraVariableBase FuncSpecVariable = DecodeVariableFromSpecifiers(BindingInfo);
1299       Объявляет — const FNiagaraDataChannelVariable* NDCVar = Channel->Get()->GetVariables().FindByPredicate( [&](const FNiagaraDataChannelVariable& Var) { return Var.GetName() == FuncSpecVariable.GetName() && Var.GetType() == FuncSpecVariable.GetType(); });
1305       Если (NDCVar)
1307         Объявляет — FName NDCVarName = NDCVar->GetName();
1308         Объявляет — FNiagaraTypeDefinition NDCVarType = NDCVar->GetType();
1309         Если (NDCVarType == FNiagaraTypeDefinition::GetIntDef())
1311           Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceDataChannelRead::SpawnDirect<int32>, NDCVarName)
1313         Иначе
1315           Вызывает UE_LOGF(LogTemp, Display, "Failed to bind Data Interface function as this is not a valid variable type for SpawnDirect.\nDI: %ls.\nReceived Name: %ls\nNDC: %ls", *GetPathNameSafe(this), *BindingInfo.Name.ToString(), *GetPathNameSafe(Channel))
1318       Иначе
1320         Вызывает UE_LOGF(LogTemp, Display, "Failed to bind Data Interface function due to missing NDC variable for %ls.\nReceived Name: %ls\nNDC: %ls", *GetPathNameSafe(this), *BindingInfo.Name.ToString(), *GetPathNameSafe(Channel))
1323     Иначе
1323       Если (BindingInfo.Name == NDIDataChannelReadLocal::NAME_ScaleSpawnCount)
1327         Объявляет — FNiagaraVariableBase FuncSpecVariable = DecodeVariableFromSpecifiers(BindingInfo);
1331         Объявляет — const FNiagaraDataChannelVariable* NDCVar = Channel->Get()->GetVariables().FindByPredicate( [&](const FNiagaraDataChannelVariable& Var) { return Var.GetName() == FuncSpecVariable.GetName() && Var.GetType() == FuncSpecVariable.GetType(); });
1337         Если (NDCVar)
1339           Объявляет — FName NDCVarName = NDCVar->GetName();
1340           Объявляет — FNiagaraTypeDefinition NDCVarType = NDCVar->GetType();
1341           Если (NDCVarType == FNiagaraTypeDefinition::GetIntDef())
1341             Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceDataChannelRead::ScaleSpawnCount<int32>, NDCVarName)
1342           Иначе
1342             Если (NDCVarType == FNiagaraTypeHelper::GetDoubleDef())
1342               Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceDataChannelRead::ScaleSpawnCount<double>, NDCVarName)
1343             Иначе
1343               Если (NDCVarType == FNiagaraTypeHelper::GetVector2DDef())
1343                 Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceDataChannelRead::ScaleSpawnCount<FVector2D>, NDCVarName)
1344               Иначе
1344                 Если (NDCVarType == FNiagaraTypeHelper::GetVectorDef())
1344                   Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceDataChannelRead::ScaleSpawnCount<FVector>, NDCVarName)
1345                 Иначе
1345                   Если (NDCVarType == FNiagaraTypeHelper::GetVector4Def())
1345                     Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceDataChannelRead::ScaleSpawnCount<FVector4>, NDCVarName)
1346                   Иначе
1346                     Если (NDCVarType == FNiagaraTypeDefinition::GetPositionDef())
1346                       Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceDataChannelRead::ScaleSpawnCount<FNiagaraPosition>, NDCVarName)
1347                     Иначе
1349                       Вызывает UE_LOGF(LogTemp, Display, "Failed to bind Data Interface function as this is not a valid variable type for ScaleSpawnCount.\nDI: %ls.\nReceived Name: %ls\nNDC: %ls", *GetPathNameSafe(this), *BindingInfo.Name.ToString(), *GetPathNameSafe(Channel))
1352         Иначе
1354           Вызывает UE_LOGF(LogTemp, Display, "Failed to bind Data Interface function due to missing NDC variable for %ls.\nReceived Name: %ls\nNDC: %ls", *GetPathNameSafe(this), *BindingInfo.Name.ToString(), *GetPathNameSafe(Channel))
1357       Иначе
1359         Объявляет — int32 FuncIndex = CompiledData.FindFunctionInfoIndex(BindingInfo.Name, BindingInfo.VariadicInputs, BindingInfo.VariadicOutputs);
1360         Если (BindingInfo.Name == NDIDataChannelReadLocal::NAME_Read)
1362           Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceDataChannelRead::Read, FuncIndex)
1364         Иначе
1364           Если (BindingInfo.Name == NDIDataChannelReadLocal::NAME_Consume)
1366             Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceDataChannelRead::Consume, FuncIndex)
1368           Иначе
1368             Если (BindingInfo.Name == NDIDataChannelReadLocal::NAME_SpawnConditional)
1370               Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceDataChannelRead::SpawnConditional, FuncIndex)
1372             Иначе
1374               Вызывает UE_LOGF(LogTemp, Display, "Could not find data interface external function in %ls. Received Name: %ls", *GetPathNameSafe(this), *BindingInfo.Name.ToString())
```

<a id="sym-367776"></a>

## UNiagaraDataInterfaceDataChannelRead::GetVMExternalFunction::__anon1bfcbe690402

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1301 · function

```
UNiagaraDataInterfaceDataChannelRead::GetVMExternalFunction::__anon1bfcbe690402(const FNiagaraDataChannelVariable& Var)
```

Лямбда AST · строки 1301–1303

```
1300 Захват лямбды — [&]
1302 Возвращает Var.GetName() == FuncSpecVariable.GetName() && Var.GetType() == FuncSpecVariable.GetType()
```

<a id="sym-367777"></a>

## UNiagaraDataInterfaceDataChannelRead::GetVMExternalFunction::__anon1bfcbe690502

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1333 · function

```
UNiagaraDataInterfaceDataChannelRead::GetVMExternalFunction::__anon1bfcbe690502(const FNiagaraDataChannelVariable& Var)
```

Лямбда AST · строки 1333–1335

```
1332 Захват лямбды — [&]
1334 Возвращает Var.GetName() == FuncSpecVariable.GetName() && Var.GetType() == FuncSpecVariable.GetType()
```

<a id="sym-367778"></a>

## UNiagaraDataInterfaceDataChannelRead::Num

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1379 · function

```
void UNiagaraDataInterfaceDataChannelRead::Num(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1379–1398

```
1381 Объявляет — VectorVM::FUserPtrHandler<FNDIDataChannelReadInstanceData> InstData(Context);
1383 Объявляет — FNDIOutputParam<int32> OutNum(Context);
1385 Объявляет — bool bReadPrevFrame = bReadCurrentFrame == false || GNDCReadForcePrevFrame;
1386 Объявляет — FNiagaraDataBuffer* Buffer = InstData->GetReadBufferCPU(bReadPrevFrame);
1388 Объявляет — int32 Num = 0;
1389 Если (Buffer && INiagaraModule::DataChannelsEnabled())
1391   Записывает в Num значение (int32)Buffer->GetNumInstances()
1394 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1396   Вызывает OutNum.SetAndAdvance(Num)
```

<a id="sym-367779"></a>

## UNiagaraDataInterfaceDataChannelRead::GetNDCSpawnData

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1430 · function

```
void UNiagaraDataInterfaceDataChannelRead::GetNDCSpawnData(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1430–1581

```
1432 Объявляет — VectorVM::FUserPtrHandler<FNDIDataChannelReadInstanceData> InstData(Context);
1434 Объявляет — FNDIInputParam<FNiagaraEmitterID> InEmitterID(Context);
1435 Объявляет — FNDIInputParam<int32> InExecIndex(Context);
1436 Объявляет — FNDIOutputParam<int32> OutNDCIndex(Context);
1437 Объявляет — FNDIOutputParam<int32> OutNDCSpawnIndex(Context);
1438 Объявляет — FNDIOutputParam<int32> OutNDCSpawnCount(Context);
1440 Объявляет — FNiagaraSystemInstance* SystemInstance = InstData->Owner;
1441 Вызывает check(SystemInstance)
1443 Объявляет — bool bReadPrevFrame = bReadCurrentFrame == false || GNDCReadForcePrevFrame;
1444 Объявляет — FNiagaraDataBuffer* Buffer = InstData->GetReadBufferCPU(bReadPrevFrame);
1446 Если (Buffer && INiagaraModule::DataChannelsEnabled())
1448   Объявляет — auto CalculateNDCSpawnInfo = [&](const FNDIDataChannelRead_EmitterInstanceData& EmitterInstanceData) { const int32* NDCSpawnBukets = EmitterInstanceData.NDCSpawnData.NDCSpawnDataBuckets; TConstArrayView<int32> NDCSpawnData(EmitterInstanceData.NDCSpawnData.NDCSpawnData); uint32 NumNDCEntries = InstData->NDCElementCountAtSpawn; uint32 ExecIndex = InExecIndex.GetAndAdvance(); uint32 NDCIndex = INDEX_NONE; //First we find which bucket this exec index is in. uint32 MaxBucketExecIndex = 0; uint32 BucketEntryStart = NumNDCEntries; for (uint32 BucketIdx = 0; BucketIdx < 16; ++BucketIdx) { uint32 BucketSize = (1 << 15) >> BucketIdx; uint32 NumEntriesInBucket = NDCSpawnBukets[BucketIdx]; uint32 MinBucketExecIndex = MaxBucketExecIndex; MaxBucketExecIndex += BucketSize * NumEntriesInBucket; if (ExecIndex < MaxBucketExecIndex) { //We found our bucket. //Now we need to find our NDCIndex Entry Index. uint32 NDCIndexEntry = (ExecIndex - MinBucketExecIndex) >> (15 - BucketIdx); NDCIndex = NDCSpawnData[BucketEntryStart + NDCIndexEntry]; break; } BucketEntryStart += NumEntriesInBucket; } if (NDCIndex >= 0 && NDCIndex < NumNDCEntries) { OutNDCIndex.SetAndAdvance(NDCIndex); uint32 NDCSpawnCount = NDCSpawnData[NDCIndex]; OutNDCSpawnCount.SetAndAdvance(NDCSpawnCount); //Do another pass to calculate our SpawnIndex for this NDC within the total count for this NDC. if (OutNDCSpawnIndex.IsValid()) { uint32 NDCSpawnIndex = 0; uint32 Count = NDCSpawnCount; MaxBucketExecIndex = 0; for (int32 BucketIdx = 0; BucketIdx < 16; ++BucketIdx) { uint32 BucketSize = (1 << 15) >> BucketIdx; uint32 Mask = (0xFFFF >> (BucketIdx + 1)); uint32 CountMasked = Count & ~Mask; Count &= Mask; uint32 NumNDCEntriesInBucket = CountMasked >> (15 - BucketIdx); uint32 NumEntriesInBucket = NDCSpawnBukets[BucketIdx]; uint32 NumNDCInstancesInBucket = NumNDCEntriesInBucket * BucketSize; int32 MinBucketExecIndex = MaxBucketExecIndex; MaxBucketExecIndex += BucketSize * NumEntriesInBucket; if (ExecIndex < MaxBucketExecIndex && NumNDCInstancesInBucket > 0) { //Find our NDC entry. There is one entry for each bucket load of instances. So we divide our current adjusted exec index in this bucket by the bucket size. //As buckets are power of 2 we can do this faster by just shifting down. uint32 NDCIndexEntry = (ExecIndex - MinBucketExecIndex) >> (15 - BucketIdx); uint32 MinNDCBucketExecIndex = MinBucketExecIndex + (BucketSize * NDCIndexEntry); NDCSpawnIndex += (ExecIndex - MinNDCBucketExecIndex); break; } else { NDCSpawnIndex += NumNDCInstancesInBucket; } } OutNDCSpawnIndex.SetAndAdvance(NDCSpawnIndex); } } else { OutNDCIndex.SetAndAdvance(INDEX_NONE); OutNDCSpawnCount.SetAndAdvance(INDEX_NONE); OutNDCSpawnIndex.SetAndAdvance(INDEX_NONE); } };
1531   Если (InEmitterID.IsConstant())
1534     Объявляет — const FNiagaraEmitterID EmitterID = InEmitterID.GetAndAdvance();
1535     Объявляет — FNiagaraEmitterInstance* EmitterInst = SystemInstance->GetEmitterByID(EmitterID);
1536     Если (const FNDIDataChannelRead_EmitterInstanceData* EmitterInstData = InstData->EmitterInstanceData.Find(EmitterInst))
1538       Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1540         Вызывает CalculateNDCSpawnInfo(*EmitterInstData)
1543     Иначе
1545       Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1547         Вызывает OutNDCIndex.SetAndAdvance(INDEX_NONE)
1548         Вызывает OutNDCSpawnCount.SetAndAdvance(INDEX_NONE)
1549         Вызывает OutNDCSpawnIndex.SetAndAdvance(INDEX_NONE)
1553   Иначе
1555     Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1557       Объявляет — const FNiagaraEmitterID EmitterID = InEmitterID.GetAndAdvance();
1558       Объявляет — FNiagaraEmitterInstance* EmitterInst = SystemInstance->GetEmitterByID(EmitterID);
1559       Если (const FNDIDataChannelRead_EmitterInstanceData* EmitterInstData = InstData->EmitterInstanceData.Find(EmitterInst))
1561         Вызывает CalculateNDCSpawnInfo(*EmitterInstData)
1563       Иначе
1565         Вызывает OutNDCIndex.SetAndAdvance(INDEX_NONE)
1566         Вызывает OutNDCSpawnCount.SetAndAdvance(INDEX_NONE)
1567         Вызывает OutNDCSpawnIndex.SetAndAdvance(INDEX_NONE)
1572 Иначе
1574   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1576     Вызывает OutNDCIndex.SetAndAdvance(INDEX_NONE)
1577     Вызывает OutNDCSpawnCount.SetAndAdvance(INDEX_NONE)
1578     Вызывает OutNDCSpawnIndex.SetAndAdvance(INDEX_NONE)
```

<a id="sym-367780"></a>

## UNiagaraDataInterfaceDataChannelRead::GetNDCSpawnData::__anon1bfcbe690602

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1449 · function

```
UNiagaraDataInterfaceDataChannelRead::GetNDCSpawnData::__anon1bfcbe690602(const FNDIDataChannelRead_EmitterInstanceData& EmitterInstanceData)
```

Лямбда AST · строки 1449–1529

```
1448 Захват лямбды — [&]
1450 Объявляет — const int32* NDCSpawnBukets = EmitterInstanceData.NDCSpawnData.NDCSpawnDataBuckets;
1451 Объявляет — TConstArrayView<int32> NDCSpawnData(EmitterInstanceData.NDCSpawnData.NDCSpawnData);
1452 Объявляет — uint32 NumNDCEntries = InstData->NDCElementCountAtSpawn;
1454 Объявляет — uint32 ExecIndex = InExecIndex.GetAndAdvance();
1455 Объявляет — uint32 NDCIndex = INDEX_NONE;
1458 Объявляет — uint32 MaxBucketExecIndex = 0;
1459 Объявляет — uint32 BucketEntryStart = NumNDCEntries;
1460 Цикл — for (uint32 BucketIdx = 0; BucketIdx < 16; ++BucketIdx)
1462   Объявляет — uint32 BucketSize = (1 << 15) >> BucketIdx;
1463   Объявляет — uint32 NumEntriesInBucket = NDCSpawnBukets[BucketIdx];
1464   Объявляет — uint32 MinBucketExecIndex = MaxBucketExecIndex;
1465   Обновляет MaxBucketExecIndex операцией += с BucketSize * NumEntriesInBucket
1466   Если (ExecIndex < MaxBucketExecIndex)
1470     Объявляет — uint32 NDCIndexEntry = (ExecIndex - MinBucketExecIndex) >> (15 - BucketIdx);
1472     Записывает в NDCIndex значение NDCSpawnData[BucketEntryStart + NDCIndexEntry]
1473     Выходит из ближайшего цикла или switch — break;
1476   Обновляет BucketEntryStart операцией += с NumEntriesInBucket
1479 Если (NDCIndex >= 0 && NDCIndex < NumNDCEntries)
1481   Вызывает OutNDCIndex.SetAndAdvance(NDCIndex)
1483   Объявляет — uint32 NDCSpawnCount = NDCSpawnData[NDCIndex];
1484   Вызывает OutNDCSpawnCount.SetAndAdvance(NDCSpawnCount)
1487   Если (OutNDCSpawnIndex.IsValid())
1489     Объявляет — uint32 NDCSpawnIndex = 0;
1490     Объявляет — uint32 Count = NDCSpawnCount;
1491     Записывает в MaxBucketExecIndex значение 0
1492     Цикл — for (int32 BucketIdx = 0; BucketIdx < 16; ++BucketIdx)
1494       Объявляет — uint32 BucketSize = (1 << 15) >> BucketIdx;
1495       Объявляет — uint32 Mask = (0xFFFF >> (BucketIdx + 1));
1496       Объявляет — uint32 CountMasked = Count & ~Mask;
1497       Обновляет Count операцией &= с Mask
1498       Объявляет — uint32 NumNDCEntriesInBucket = CountMasked >> (15 - BucketIdx);
1499       Объявляет — uint32 NumEntriesInBucket = NDCSpawnBukets[BucketIdx];
1500       Объявляет — uint32 NumNDCInstancesInBucket = NumNDCEntriesInBucket * BucketSize;
1502       Объявляет — int32 MinBucketExecIndex = MaxBucketExecIndex;
1503       Обновляет MaxBucketExecIndex операцией += с BucketSize * NumEntriesInBucket
1504       Если (ExecIndex < MaxBucketExecIndex && NumNDCInstancesInBucket > 0)
1508         Объявляет — uint32 NDCIndexEntry = (ExecIndex - MinBucketExecIndex) >> (15 - BucketIdx);
1510         Объявляет — uint32 MinNDCBucketExecIndex = MinBucketExecIndex + (BucketSize * NDCIndexEntry);
1512         Обновляет NDCSpawnIndex операцией += с (ExecIndex - MinNDCBucketExecIndex)
1513         Выходит из ближайшего цикла или switch — break;
1515       Иначе
1517         Обновляет NDCSpawnIndex операцией += с NumNDCInstancesInBucket
1520     Вызывает OutNDCSpawnIndex.SetAndAdvance(NDCSpawnIndex)
1523 Иначе
1525   Вызывает OutNDCIndex.SetAndAdvance(INDEX_NONE)
1526   Вызывает OutNDCSpawnCount.SetAndAdvance(INDEX_NONE)
1527   Вызывает OutNDCSpawnIndex.SetAndAdvance(INDEX_NONE)
```

<a id="sym-367781"></a>

## UNiagaraDataInterfaceDataChannelRead::Read

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1583 · function

```
void UNiagaraDataInterfaceDataChannelRead::Read(FVectorVMExternalFunctionContext & Context,int32 FuncIdx)
```

AST · строки 1583–1663

```
1585 Вызывает SCOPE_CYCLE_COUNTER(STAT_NDIDataChannelRead_Read)
1586 Объявляет — VectorVM::FUserPtrHandler<FNDIDataChannelReadInstanceData> InstData(Context);
1587 Объявляет — FNDIInputParam<int32> InIndex(Context);
1589 Объявляет — FNDIOutputParam<FNiagaraBool> OutSuccess(Context);
1591 Объявляет — const FNDIDataChannelFunctionInfo& FuncInfo = CompiledData.GetFunctionInfo()[FuncIdx];
1592 Объявляет — const FNDIDataChannel_FunctionToDataSetBinding* BindingInfo = InstData->FuncToDataSetBindingInfo.IsValidIndex(FuncIdx) ? InstData->FuncToDataSetBindingInfo[FuncIdx].Get() : nullptr;
1593 Объявляет — FNDIVariadicOutputHandler<16> VariadicOutputs(Context, BindingInfo);
1595 Объявляет — bool bReadPrevFrame = bReadCurrentFrame == false || GNDCReadForcePrevFrame;
1596 Объявляет — FNiagaraDataBuffer* Data = InstData->GetReadBufferCPU(bReadPrevFrame);
1597 Если (Data && BindingInfo && INiagaraModule::DataChannelsEnabled())
1602   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1604     Объявляет — int32 Index = InIndex.GetAndAdvance();
1606     Объявляет — bool bProcess = (uint32)Index < Data->GetNumInstances();
1607     Объявляет — bool bAllReadsSuccess = true;
1609     Объявляет — auto FloatFunc = [Data, Index, &bAllReadsSuccess](const FNDIDataChannelRegisterBinding& VMBinding, VectorVM::FExternalFuncRegisterHandler<float>& FloatData) { if (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE) { float* Src = Data->GetInstancePtrFloat(VMBinding.GetDataSetRegisterIndex(), (uint32)Index); *FloatData.GetDestAndAdvance() = *Src; } else { bAllReadsSuccess = false; *FloatData.GetDestAndAdvance() = 0.0f; } };
1622     Объявляет — auto IntFunc = [Data, Index, &bAllReadsSuccess](const FNDIDataChannelRegisterBinding& VMBinding, VectorVM::FExternalFuncRegisterHandler<int32>& IntData) { if (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE) { int32* Src = Data->GetInstancePtrInt32(VMBinding.GetDataSetRegisterIndex(), (uint32)Index); *IntData.GetDestAndAdvance() = *Src; } else { bAllReadsSuccess = false; *IntData.GetDestAndAdvance() = 0; } };
1635     Объявляет — auto HalfFunc = [Data, Index, &bAllReadsSuccess](const FNDIDataChannelRegisterBinding& VMBinding, VectorVM::FExternalFuncRegisterHandler<FFloat16>& HalfData) { if (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE) { *HalfData.GetDestAndAdvance() = *Data->GetInstancePtrHalf(VMBinding.GetDataSetRegisterIndex(), (uint32)Index); } else { bAllReadsSuccess = false; *HalfData.GetDestAndAdvance() = 0.0f; } };
1647     Объявляет — bool bFinalSuccess = VariadicOutputs.Process(bProcess, 1, BindingInfo, FloatFunc, IntFunc, HalfFunc) && bAllReadsSuccess;
1649     Если (OutSuccess.IsValid())
1651       Вызывает OutSuccess.SetAndAdvance(bFinalSuccess)
1655 Иначе
1657   Вызывает VariadicOutputs.Fallback(Context.GetNumInstances())
1658   Если (OutSuccess.IsValid())
1660     Вызывает FMemory::Memzero(OutSuccess.Data.GetDest(), sizeof(int32) * Context.GetNumInstances())
```

<a id="sym-367782"></a>

## UNiagaraDataInterfaceDataChannelRead::Read::__anon1bfcbe690702

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1610 · function

```
UNiagaraDataInterfaceDataChannelRead::Read::__anon1bfcbe690702(const FNDIDataChannelRegisterBinding& VMBinding, VectorVM::FExternalFuncRegisterHandler<float>& FloatData)
```

Лямбда AST · строки 1610–1621

```
1609 Захват лямбды — [Data, Index, &bAllReadsSuccess]
1611 Если (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE)
1613   Объявляет — float* Src = Data->GetInstancePtrFloat(VMBinding.GetDataSetRegisterIndex(), (uint32)Index);
1614   Записывает в *FloatData.GetDestAndAdvance() значение *Src
1616 Иначе
1618   Записывает в bAllReadsSuccess значение false
1619   Записывает в *FloatData.GetDestAndAdvance() значение 0.0f
```

<a id="sym-367783"></a>

## UNiagaraDataInterfaceDataChannelRead::Read::__anon1bfcbe690802

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1623 · function

```
UNiagaraDataInterfaceDataChannelRead::Read::__anon1bfcbe690802(const FNDIDataChannelRegisterBinding& VMBinding, VectorVM::FExternalFuncRegisterHandler<int32>& IntData)
```

Лямбда AST · строки 1623–1634

```
1622 Захват лямбды — [Data, Index, &bAllReadsSuccess]
1624 Если (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE)
1626   Объявляет — int32* Src = Data->GetInstancePtrInt32(VMBinding.GetDataSetRegisterIndex(), (uint32)Index);
1627   Записывает в *IntData.GetDestAndAdvance() значение *Src
1629 Иначе
1631   Записывает в bAllReadsSuccess значение false
1632   Записывает в *IntData.GetDestAndAdvance() значение 0
```

<a id="sym-367784"></a>

## UNiagaraDataInterfaceDataChannelRead::Read::__anon1bfcbe690902

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1636 · function

```
UNiagaraDataInterfaceDataChannelRead::Read::__anon1bfcbe690902(const FNDIDataChannelRegisterBinding& VMBinding, VectorVM::FExternalFuncRegisterHandler<FFloat16>& HalfData)
```

Лямбда AST · строки 1636–1646

```
1635 Захват лямбды — [Data, Index, &bAllReadsSuccess]
1637 Если (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE)
1639   Записывает в *HalfData.GetDestAndAdvance() значение *Data->GetInstancePtrHalf(VMBinding.GetDataSetRegisterIndex(), (uint32)Index)
1641 Иначе
1643   Записывает в bAllReadsSuccess значение false
1644   Записывает в *HalfData.GetDestAndAdvance() значение 0.0f
```

<a id="sym-367785"></a>

## UNiagaraDataInterfaceDataChannelRead::Consume

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1665 · function

```
void UNiagaraDataInterfaceDataChannelRead::Consume(FVectorVMExternalFunctionContext & Context,int32 FuncIdx)
```

AST · строки 1665–1781

```
1667 Вызывает SCOPE_CYCLE_COUNTER(STAT_NDIDataChannelRead_Consume)
1668 Объявляет — VectorVM::FUserPtrHandler<FNDIDataChannelReadInstanceData> InstData(Context);
1669 Объявляет — FNDIInputParam<bool> InConsume(Context);
1671 Объявляет — FNDIOutputParam<bool> OutSuccess(Context);
1672 Объявляет — FNDIOutputParam<int32> OutIndex(Context);
1674 Объявляет — const FNDIDataChannelFunctionInfo& FuncInfo = CompiledData.GetFunctionInfo()[FuncIdx];
1675 Объявляет — const FNDIDataChannel_FunctionToDataSetBinding* BindingInfo = InstData->FuncToDataSetBindingInfo.IsValidIndex(FuncIdx) ? InstData->FuncToDataSetBindingInfo[FuncIdx].Get() : nullptr;
1676 Объявляет — FNDIVariadicOutputHandler<16> VariadicOutputs(Context, BindingInfo);
1680 Объявляет — bool bReadPrevFrame = bReadCurrentFrame == false || GNDCReadForcePrevFrame;
1681 Объявляет — FNiagaraDataBuffer* Data = InstData->GetReadBufferCPU(bReadPrevFrame);
1682 Если (Data && BindingInfo && INiagaraModule::DataChannelsEnabled())
1684   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1686     Объявляет — bool bConsume = InConsume.GetAndAdvance();
1688     Объявляет — bool bSuccess = false;
1689     Объявляет — bool bNeedsFallback = true;
1690     Объявляет — int32 Index = INDEX_NONE;
1692     Если (bConsume)
1697       Записывает в Index значение InstData->ConsumeIndex++
1698       Объявляет — bool bAllReadsSuccess = true;
1700       Если (Index >= 0 && Index < (int32)Data->GetNumInstances())
1704         Объявляет — auto FloatFunc = [Data, Index, &bAllReadsSuccess](const FNDIDataChannelRegisterBinding& VMBinding, VectorVM::FExternalFuncRegisterHandler<float>& FloatData) { if (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE) { *FloatData.GetDestAndAdvance() = *Data->GetInstancePtrFloat(VMBinding.GetDataSetRegisterIndex(), (uint32)Index); } else { bAllReadsSuccess = false; *FloatData.GetDestAndAdvance() = 0.0f; } };
1716         Объявляет — auto IntFunc = [Data, Index, &bAllReadsSuccess](const FNDIDataChannelRegisterBinding& VMBinding, VectorVM::FExternalFuncRegisterHandler<int32>& IntData) { if (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE) { *IntData.GetDestAndAdvance() = *Data->GetInstancePtrInt32(VMBinding.GetDataSetRegisterIndex(), (uint32)Index); } else { bAllReadsSuccess = false; *IntData.GetDestAndAdvance() = 0; } };
1728         Объявляет — auto HalfFunc = [Data, Index, &bAllReadsSuccess](const FNDIDataChannelRegisterBinding& VMBinding, VectorVM::FExternalFuncRegisterHandler<FFloat16>& HalfData) { if (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE) { *HalfData.GetDestAndAdvance() = *Data->GetInstancePtrHalf(VMBinding.GetDataSetRegisterIndex(), (uint32)Index); } else { bAllReadsSuccess = false; *HalfData.GetDestAndAdvance() = 0.0f; } };
1741         Записывает в bNeedsFallback значение VariadicOutputs.Process(bConsume, 1, BindingInfo, FloatFunc, IntFunc, HalfFunc) == false
1742         Записывает в bSuccess значение !bNeedsFallback && bAllReadsSuccess
1744       Иначе
1746         Записывает в Index значение INDEX_NONE
1747         Записывает в bSuccess значение false
1748         Записывает в InstData->ConsumeIndex значение Data->GetNumInstances()
1752     Если (bNeedsFallback)
1754       Вызывает VariadicOutputs.Fallback(1)
1757     Если (OutSuccess.IsValid())
1759       Вызывает OutSuccess.SetAndAdvance(bSuccess)
1761     Если (OutIndex.IsValid())
1763       Вызывает OutIndex.SetAndAdvance(Index)
1767 Иначе
1769   Вызывает VariadicOutputs.Fallback(Context.GetNumInstances())
1771   Если (OutSuccess.IsValid())
1773     Вызывает FMemory::Memzero(OutSuccess.Data.GetDest(), sizeof(int32) * Context.GetNumInstances())
1776   Если (OutIndex.IsValid())
1778     Вызывает FMemory::Memset(OutIndex.Data.GetDest(), -1, sizeof(int32) * Context.GetNumInstances())
```

<a id="sym-367786"></a>

## UNiagaraDataInterfaceDataChannelRead::Consume::__anon1bfcbe690a02

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1705 · function

```
UNiagaraDataInterfaceDataChannelRead::Consume::__anon1bfcbe690a02(const FNDIDataChannelRegisterBinding& VMBinding, VectorVM::FExternalFuncRegisterHandler<float>& FloatData)
```

Лямбда AST · строки 1705–1715

```
1704 Захват лямбды — [Data, Index, &bAllReadsSuccess]
1706 Если (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE)
1708   Записывает в *FloatData.GetDestAndAdvance() значение *Data->GetInstancePtrFloat(VMBinding.GetDataSetRegisterIndex(), (uint32)Index)
1710 Иначе
1712   Записывает в bAllReadsSuccess значение false
1713   Записывает в *FloatData.GetDestAndAdvance() значение 0.0f
```

<a id="sym-367787"></a>

## UNiagaraDataInterfaceDataChannelRead::Consume::__anon1bfcbe690b02

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1717 · function

```
UNiagaraDataInterfaceDataChannelRead::Consume::__anon1bfcbe690b02(const FNDIDataChannelRegisterBinding& VMBinding, VectorVM::FExternalFuncRegisterHandler<int32>& IntData)
```

Лямбда AST · строки 1717–1727

```
1716 Захват лямбды — [Data, Index, &bAllReadsSuccess]
1718 Если (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE)
1720   Записывает в *IntData.GetDestAndAdvance() значение *Data->GetInstancePtrInt32(VMBinding.GetDataSetRegisterIndex(), (uint32)Index)
1722 Иначе
1724   Записывает в bAllReadsSuccess значение false
1725   Записывает в *IntData.GetDestAndAdvance() значение 0
```

<a id="sym-367788"></a>

## UNiagaraDataInterfaceDataChannelRead::Consume::__anon1bfcbe690c02

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1729 · function

```
UNiagaraDataInterfaceDataChannelRead::Consume::__anon1bfcbe690c02(const FNDIDataChannelRegisterBinding& VMBinding, VectorVM::FExternalFuncRegisterHandler<FFloat16>& HalfData)
```

Лямбда AST · строки 1729–1739

```
1728 Захват лямбды — [Data, Index, &bAllReadsSuccess]
1730 Если (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE)
1732   Записывает в *HalfData.GetDestAndAdvance() значение *Data->GetInstancePtrHalf(VMBinding.GetDataSetRegisterIndex(), (uint32)Index)
1734 Иначе
1736   Записывает в bAllReadsSuccess значение false
1737   Записывает в *HalfData.GetDestAndAdvance() значение 0.0f
```

<a id="sym-367789"></a>

## UNiagaraDataInterfaceDataChannelRead::SpawnConditional

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1783 · function

```
void UNiagaraDataInterfaceDataChannelRead::SpawnConditional(FVectorVMExternalFunctionContext & Context,int32 FuncIdx)
```

AST · строки 1783–1903

```
1785 Вызывает SCOPE_CYCLE_COUNTER(STAT_NDIDataChannelRead_Spawn)
1790 Вызывает check(Context.GetNumInstances() == 1)
1792 Объявляет — VectorVM::FUserPtrHandler<FNDIDataChannelReadInstanceData> InstData(Context);
1794 Объявляет — FNiagaraSystemInstance* SystemInstance = InstData->Owner;
1798 Если (!SystemInstance)
1800   Завершает вызов без значения
1804 Объявляет — const FNDIDataChannel_FunctionToDataSetBinding* BindingInfo = InstData->FuncToDataSetBindingInfo.IsValidIndex(FuncIdx) ? InstData->FuncToDataSetBindingInfo[FuncIdx].Get() : nullptr;
1806 Объявляет — FNDIInputParam<FNiagaraBool> InEnabled(Context);
1807 Объявляет — FNDIInputParam<FNiagaraEmitterID> InEmitterID(Context);
1809 Объявляет — FNDIInputParam<int32> InMode(Context);
1810 Объявляет — FNDIInputParam<int32> InOp(Context);
1811 Объявляет — FNDIInputParam<int32> InSpawnMin(Context);
1812 Объявляет — FNDIInputParam<int32> InSpawnMax(Context);
1814 Объявляет — FNDIVariadicInputHandler<16> VariadicInputs(Context, BindingInfo);
1816 Объявляет — const FNiagaraEmitterID EmitterID = InEmitterID.GetAndAdvance();
1817 Объявляет — FNiagaraEmitterInstance* EmitterInst = SystemInstance->GetEmitterByID(EmitterID);
1819 Объявляет — FNiagaraDataChannelData* DataChannelData = InstData->DataChannelData.Get();
1821 Объявляет — const bool bReadPrevFrame = bReadCurrentFrame == false || GNDCReadForcePrevFrame;
1822 Объявляет — FNiagaraDataBuffer* Data = DataChannelData ? DataChannelData->GetCPUData(bReadPrevFrame).GetReference() : nullptr;
1823 Объявляет — const FNiagaraTickInfo& TickInfo = SystemInstance->GetSystemSimulation()->GetTickInfo();
1824 Объявляет — bool bProcessCurrentTick = bOnlySpawnOnceOnSubticks ? TickInfo.TickNumber == TickInfo.TickCount - 1 : true;
1826 Объявляет — const bool bSpawn = INiagaraModule::DataChannelsEnabled() && Data && Data->GetNumInstances() > 0 && EmitterInst && EmitterInst->IsActive() && InEnabled.GetAndAdvance() && bProcessCurrentTick;
1827 Если (bSpawn)
1829   Объявляет — FNDIRandomHelperFromStream RandHelper(Context);
1831   Объявляет — ENDIDataChannelSpawnMode Mode = static_cast<ENDIDataChannelSpawnMode>(InMode.GetAndAdvance());
1832   Объявляет — ENiagaraConditionalOperator Op = static_cast<ENiagaraConditionalOperator>(InOp.GetAndAdvance());
1833   Объявляет — int32 NumDataChannelInstances = Data->GetNumInstances();
1836   Если (NumDataChannelInstances == 0 || (int32)Mode == (int32)ENDIDataChannelSpawnMode::None || (int32)Mode < 0 || (int32)Mode >= (int32)ENDIDataChannelSpawnMode::Max)
1838     Завершает вызов без значения
1841   Объявляет — int32 SpawnMin = FMath::Max(0, InSpawnMin.GetAndAdvance());
1842   Объявляет — int32 SpawnMax = FMath::Max(0, InSpawnMax.GetAndAdvance());
1845   Объявляет — FNDIDataChannelRead_EmitterInstanceData& EmitterInstData = InstData->EmitterInstanceData.FindOrAdd(EmitterInst);
1846   Объявляет — TArray<FNDIDataChannelRead_EmitterSpawnInfo>& EmitterConditionalSpawns = EmitterInstData.NDCSpawnCounts;
1847   Вызывает EmitterConditionalSpawns.SetNum(NumDataChannelInstances)
1849   Цикл — for (int32 DataChannelIdx = 0; DataChannelIdx < NumDataChannelInstances; ++DataChannelIdx)
1851     Объявляет — bool bConditionsPass = true;
1852     Объявляет — auto FloatFunc = [&bConditionsPass, Op, Data, DataChannelIdx](const FNDIDataChannelRegisterBinding& VMBinding, FNDIInputParam<float>& FloatData) { if (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE) { bConditionsPass &= EvalConditional(Op, FloatData.GetAndAdvance(), *Data->GetInstancePtrFloat(VMBinding.GetDataSetRegisterIndex(), (uint32)DataChannelIdx)); } else { bConditionsPass = false; } };
1864     Объявляет — auto IntFunc = [&bConditionsPass, Op, Data, DataChannelIdx](const FNDIDataChannelRegisterBinding& VMBinding, FNDIInputParam<int32>& IntData) { if (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE) { bConditionsPass &= EvalConditional(Op, IntData.GetAndAdvance(), *Data->GetInstancePtrInt32(VMBinding.GetDataSetRegisterIndex(), (uint32)DataChannelIdx)); } else { bConditionsPass = false; } };
1875     Объявляет — auto HalfFunc = [&bConditionsPass, Op, Data, DataChannelIdx](const FNDIDataChannelRegisterBinding& VMBinding, FNDIInputParam<FFloat16>& HalfData) { if (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE) { bConditionsPass &= EvalConditional(Op, HalfData.GetAndAdvance(), *Data->GetInstancePtrHalf(VMBinding.GetDataSetRegisterIndex(), (uint32)DataChannelIdx)); } else { bConditionsPass = false; } };
1886     Вызывает VariadicInputs.Process(true, 1, BindingInfo, FloatFunc, IntFunc, HalfFunc)
1887     Вызывает VariadicInputs.Reset()
1889     Если (bConditionsPass)
1891       Объявляет — int32 Count = RandHelper.RandRange(DataChannelIdx, SpawnMin, SpawnMax);
1892       Если (Mode == ENDIDataChannelSpawnMode::Accumulate)
1894         Вызывает EmitterConditionalSpawns[DataChannelIdx].Append(Count)
1896       Иначе
1896         Если (Mode == ENDIDataChannelSpawnMode::Override)
1898           Вызывает EmitterConditionalSpawns[DataChannelIdx].SetCount(Count)
```

<a id="sym-367790"></a>

## UNiagaraDataInterfaceDataChannelRead::SpawnConditional::__anon1bfcbe690d02

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1853 · function

```
UNiagaraDataInterfaceDataChannelRead::SpawnConditional::__anon1bfcbe690d02(const FNDIDataChannelRegisterBinding& VMBinding, FNDIInputParam<float>& FloatData)
```

Лямбда AST · строки 1853–1863

```
1852 Захват лямбды — [&bConditionsPass, Op, Data, DataChannelIdx]
1854 Если (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE)
1856   Обновляет bConditionsPass операцией &= с EvalConditional(Op, FloatData.GetAndAdvance(), *Data->GetInstancePtrFloat(VMBinding.GetDataSetRegisterIndex(), (uint32)DataChannelIdx))
1858 Иначе
1860   Записывает в bConditionsPass значение false
```

<a id="sym-367791"></a>

## UNiagaraDataInterfaceDataChannelRead::SpawnConditional::__anon1bfcbe690e02

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1865 · function

```
UNiagaraDataInterfaceDataChannelRead::SpawnConditional::__anon1bfcbe690e02(const FNDIDataChannelRegisterBinding& VMBinding, FNDIInputParam<int32>& IntData)
```

Лямбда AST · строки 1865–1874

```
1864 Захват лямбды — [&bConditionsPass, Op, Data, DataChannelIdx]
1866 Если (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE)
1868   Обновляет bConditionsPass операцией &= с EvalConditional(Op, IntData.GetAndAdvance(), *Data->GetInstancePtrInt32(VMBinding.GetDataSetRegisterIndex(), (uint32)DataChannelIdx))
1870 Иначе
1872   Записывает в bConditionsPass значение false
```

<a id="sym-367792"></a>

## UNiagaraDataInterfaceDataChannelRead::SpawnConditional::__anon1bfcbe690f02

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1876 · function

```
UNiagaraDataInterfaceDataChannelRead::SpawnConditional::__anon1bfcbe690f02(const FNDIDataChannelRegisterBinding& VMBinding, FNDIInputParam<FFloat16>& HalfData)
```

Лямбда AST · строки 1876–1885

```
1875 Захват лямбды — [&bConditionsPass, Op, Data, DataChannelIdx]
1877 Если (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE)
1879   Обновляет bConditionsPass операцией &= с EvalConditional(Op, HalfData.GetAndAdvance(), *Data->GetInstancePtrHalf(VMBinding.GetDataSetRegisterIndex(), (uint32)DataChannelIdx))
1881 Иначе
1883   Записывает в bConditionsPass значение false
```

<a id="sym-367793"></a>

## NDCValueSize

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1906 · function

```
float NDCValueSize(const T & Value)
```

AST · строки 1906–1906

```
1906 Возвращает 1.0f
```

<a id="sym-367794"></a>

## NDCValueSize

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1908 · function

```
float NDCValueSize(const int32 & Value)
```

AST · строки 1908–1908

```
1908 Возвращает static_cast<float>(FMath::Abs(Value))
```

<a id="sym-367795"></a>

## NDCValueSize

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1909 · function

```
float NDCValueSize(const float & Value)
```

Возвращает результат FMath::Abs с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1909–1909

```
1909 Возвращает FMath::Abs(Value)
```

<a id="sym-367796"></a>

## NDCValueSize

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1910 · function

```
float NDCValueSize(const FVector2f & Value)
```

Возвращает результат Value.Size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1910–1910

```
1910 Возвращает Value.Size()
```

<a id="sym-367797"></a>

## NDCValueSize

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1911 · function

```
float NDCValueSize(const FVector3f & Value)
```

Возвращает результат Value.Size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1911–1911

```
1911 Возвращает Value.Size()
```

<a id="sym-367798"></a>

## NDCValueSize

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1912 · function

```
float NDCValueSize(const FVector4f & Value)
```

Возвращает результат Value.Size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1912–1912

```
1912 Возвращает Value.Size()
```

<a id="sym-367799"></a>

## NDCValueDefault

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1915 · function

```
T NDCValueDefault()
```

AST · строки 1915–1915

```
1915 Возвращает 1.0f
```

<a id="sym-367800"></a>

## NDCValueDefault

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1916 · function

```
int32 NDCValueDefault()
```

AST · строки 1916–1916

```
1916 Возвращает 1
```

<a id="sym-367801"></a>

## NDCValueDefault

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1917 · function

```
float NDCValueDefault()
```

AST · строки 1917–1917

```
1917 Возвращает 1.0f
```

<a id="sym-367802"></a>

## NDCValueDefault

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1918 · function

```
FVector2f NDCValueDefault()
```

Возвращает результат FVector2f с аргументами 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1918–1918

```
1918 Возвращает FVector2f(1.0f)
```

<a id="sym-367803"></a>

## NDCValueDefault

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1919 · function

```
FVector3f NDCValueDefault()
```

Возвращает результат FVector3f с аргументами 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1919–1919

```
1919 Возвращает FVector3f(1.0f)
```

<a id="sym-367804"></a>

## NDCValueDefault

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1920 · function

```
FVector4f NDCValueDefault()
```

Возвращает результат FVector4f с аргументами 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1920–1920

```
1920 Возвращает FVector4f(1.0f)
```

<a id="sym-367805"></a>

## UNiagaraDataInterfaceDataChannelRead::SpawnDirect

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 1924 · function

```
void UNiagaraDataInterfaceDataChannelRead::SpawnDirect(FVectorVMExternalFunctionContext & Context,FName NDCVarName)
```

AST · строки 1924–1999

```
1927 Вызывает check(Context.GetNumInstances() == 1)
1929 Операция — using TSimType = typename TNiagaraTypeHelper<T>::TSimType;
1930 Объявляет — VectorVM::FUserPtrHandler<FNDIDataChannelReadInstanceData> InstData(Context);
1932 Объявляет — FNDIInputParam<FNiagaraBool> InEnabled(Context);
1933 Объявляет — FNDIInputParam<FNiagaraEmitterID> InEmitterID(Context);
1935 Объявляет — FNDIInputParam<int32> InMode(Context);
1937 Объявляет — FNDIInputParam<float> InRandMinScale(Context);
1938 Объявляет — FNDIInputParam<float> InRandMaxScale(Context);
1939 Объявляет — FNDIInputParam<int32> InClampMin(Context);
1940 Объявляет — FNDIInputParam<int32> InClampMax(Context);
1942 Объявляет — FNiagaraSystemInstance* SystemInstance = InstData->Owner;
1943 Вызывает check(SystemInstance)
1945 Объявляет — const FNiagaraEmitterID EmitterID = InEmitterID.GetAndAdvance();
1946 Объявляет — const int32 NumEmitters = SystemInstance->GetEmitters().Num();
1947 Объявляет — FNiagaraEmitterInstance* EmitterInst = SystemInstance->GetEmitterByID(EmitterID);
1949 Объявляет — FNiagaraDataChannelData* DataChannelData = InstData->DataChannelData.Get();
1951 Объявляет — const bool bReadPrevFrame = bReadCurrentFrame == false || GNDCReadForcePrevFrame;
1952 Объявляет — FNiagaraDataBuffer* Data = DataChannelData ? DataChannelData->GetCPUData(bReadPrevFrame).GetReference() : nullptr;
1953 Объявляет — const FNiagaraTickInfo& TickInfo = SystemInstance->GetSystemSimulation()->GetTickInfo();
1954 Объявляет — bool bProcessCurrentTick = bOnlySpawnOnceOnSubticks ? TickInfo.TickNumber == TickInfo.TickCount - 1 : true;
1956 Объявляет — const bool bApply = INiagaraModule::DataChannelsEnabled() && Data && Data->GetNumInstances() > 0 && EmitterInst && EmitterInst->IsActive() && InEnabled.GetAndAdvance() && bProcessCurrentTick;
1957 Если (bApply)
1959   Объявляет — FNDIRandomHelperFromStream RandHelper(Context);
1961   Объявляет — int32 NumDataChannelInstances = Data->GetNumInstances();
1963   Объявляет — ENDIDataChannelSpawnMode Mode = (ENDIDataChannelSpawnMode)InMode.GetAndAdvance();
1965   Объявляет — float RandMinScale = InRandMinScale.GetAndAdvance();
1966   Объявляет — float RandMaxScale = InRandMaxScale.GetAndAdvance();
1967   Объявляет — int32 ClampMin = FMath::Max(0, InClampMin.GetAndAdvance());
1968   Объявляет — int32 ClampMax = InClampMax.GetAndAdvance();
1969   Записывает в ClampMax значение ClampMax < 0 ? INT_MAX : ClampMax
1972   Объявляет — FNDIDataChannelRead_EmitterInstanceData& EmitterInstData = InstData->EmitterInstanceData.FindOrAdd(EmitterInst);
1973   Объявляет — TArray<FNDIDataChannelRead_EmitterSpawnInfo>& EmitterConditionalSpawns = EmitterInstData.NDCSpawnCounts;
1974   Вызывает EmitterConditionalSpawns.SetNum(NumDataChannelInstances)
1976   Объявляет — const auto ValueData = FNiagaraDataSetAccessor<TSimType>::CreateReader(Data, NDCVarName);
1978   Если (ValueData.IsValid())
1980     Цикл — for (int32 DataChannelIndex = 0; DataChannelIndex < NumDataChannelInstances; DataChannelIndex++)
1982       Объявляет — TSimType NDCValue = ValueData.GetSafe(DataChannelIndex, NDCValueDefault<TSimType>());
1983       Объявляет — double VarSize = NDCValueSize(NDCValue);
1984       Объявляет — float Scale = RandHelper.RandRange(DataChannelIndex, RandMinScale, RandMaxScale);
1985       Объявляет — int32 ScaledCount = FMath::TruncToInt32(VarSize * Scale);
1986       Объявляет — int32 FinalCount = FMath::Clamp(ScaledCount, ClampMin, ClampMax);
1988       Если (Mode == ENDIDataChannelSpawnMode::Accumulate)
1990         Вызывает EmitterConditionalSpawns[DataChannelIndex].Append(FinalCount)
1992       Иначе
1992         Если (Mode == ENDIDataChannelSpawnMode::Override)
1994           Вызывает EmitterConditionalSpawns[DataChannelIndex].SetCount(FinalCount)
```

<a id="sym-367806"></a>

## UNiagaraDataInterfaceDataChannelRead::ScaleSpawnCount

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 2002 · function

```
void UNiagaraDataInterfaceDataChannelRead::ScaleSpawnCount(FVectorVMExternalFunctionContext & Context,FName NDCVarName)
```

AST · строки 2002–2076

```
2005 Вызывает check(Context.GetNumInstances() == 1)
2007 Операция — using TSimType = typename TNiagaraTypeHelper<T>::TSimType;
2008 Объявляет — VectorVM::FUserPtrHandler<FNDIDataChannelReadInstanceData> InstData(Context);
2010 Объявляет — FNDIInputParam<FNiagaraBool> InEnabled(Context);
2011 Объявляет — FNDIInputParam<FNiagaraEmitterID> InEmitterID(Context);
2012 Объявляет — FNDIInputParam<int32> InMode(Context);
2014 Объявляет — FNDIInputParam<float> InRandMinScale(Context);
2015 Объявляет — FNDIInputParam<float> InRandMaxScale(Context);
2016 Объявляет — FNDIInputParam<float> InClampMin(Context);
2017 Объявляет — FNDIInputParam<float> InClampMax(Context);
2019 Объявляет — FNiagaraSystemInstance* SystemInstance = InstData->Owner;
2020 Вызывает check(SystemInstance)
2022 Объявляет — const FNiagaraEmitterID EmitterID = InEmitterID.GetAndAdvance();
2023 Объявляет — const int32 NumEmitters = SystemInstance->GetEmitters().Num();
2024 Объявляет — FNiagaraEmitterInstance* EmitterInst = SystemInstance->GetEmitterByID(EmitterID);
2026 Объявляет — FNiagaraDataChannelData* DataChannelData = InstData->DataChannelData.Get();
2028 Объявляет — const bool bReadPrevFrame = bReadCurrentFrame == false || GNDCReadForcePrevFrame;
2029 Объявляет — FNiagaraDataBuffer* Data = DataChannelData ? DataChannelData->GetCPUData(bReadPrevFrame).GetReference() : nullptr;
2031 Объявляет — const bool bApplyScale = INiagaraModule::DataChannelsEnabled() && Data && Data->GetNumInstances() > 0 && EmitterInst && EmitterInst->IsActive() && InEnabled.GetAndAdvance();
2032 Если (bApplyScale)
2034   Объявляет — int32 Mode = InMode.GetAndAdvance();
2035   Объявляет — bool bOverrideScale = Mode == (int32)ENDIDataChannelSpawnScaleMode::Override;
2037   Объявляет — FNDIRandomHelperFromStream RandHelper(Context);
2039   Объявляет — int32 NumDataChannelInstances = Data->GetNumInstances();
2041   Объявляет — float RandMinScale = InRandMinScale.GetAndAdvance();
2042   Объявляет — float RandMaxScale = InRandMaxScale.GetAndAdvance();
2043   Объявляет — float ClampMin = FMath::Max(0.0f, InClampMin.GetAndAdvance());
2044   Объявляет — float ClampMax = InClampMax.GetAndAdvance();
2045   Записывает в ClampMax значение ClampMax < 0.0f ? FLT_MAX : ClampMax
2048   Объявляет — FNDIDataChannelRead_EmitterInstanceData& EmitterInstData = InstData->EmitterInstanceData.FindOrAdd(EmitterInst);
2049   Объявляет — TArray<FNDIDataChannelRead_EmitterSpawnInfo>& EmitterConditionalSpawns = EmitterInstData.NDCSpawnCounts;
2050   Вызывает EmitterConditionalSpawns.SetNumZeroed(NumDataChannelInstances)
2052   Объявляет — const auto ValueData = FNiagaraDataSetAccessor<TSimType>::CreateReader(Data, NDCVarName);
2054   Если (ValueData.IsValid())
2056     Цикл — for (int32 DataChannelIndex = 0; DataChannelIndex < NumDataChannelInstances; DataChannelIndex++)
2058       Объявляет — TSimType NDCValue = ValueData.GetSafe(DataChannelIndex, NDCValueDefault<TSimType>());
2059       Объявляет — float VarSize = NDCValueSize(NDCValue);
2060       Объявляет — float Scale = RandHelper.RandRange(DataChannelIndex, RandMinScale, RandMaxScale);
2061       Объявляет — float FinalScale = VarSize * Scale;
2062       Записывает в FinalScale значение FMath::Clamp(FinalScale, ClampMin, ClampMax)
2065       Если (bOverrideScale)
2067         Вызывает EmitterConditionalSpawns[DataChannelIndex].SetScale(FinalScale)
2069       Иначе
2071         Вызывает EmitterConditionalSpawns[DataChannelIndex].ApplyScale(FinalScale)
```

<a id="sym-367807"></a>

## UNiagaraDataInterfaceDataChannelRead::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 2079 · function

```
bool UNiagaraDataInterfaceDataChannelRead::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

AST · строки 2079–2090

```
2081 Объявляет — bool bSuccess = Super::AppendCompileHash(InVisitor);
2082 Обновляет bSuccess операцией &= с InVisitor->UpdateShaderFile(NDIDataChannelReadLocal::CommonShaderFile)
2083 Обновляет bSuccess операцией &= с InVisitor->UpdateShaderFile(NDIDataChannelReadLocal::TemplateShaderFile_Common)
2084 Обновляет bSuccess операцией &= с InVisitor->UpdateShaderFile(NDIDataChannelReadLocal::TemplateShaderFile_ReadCommon)
2085 Обновляет bSuccess операцией &= с InVisitor->UpdateShaderFile(NDIDataChannelReadLocal::TemplateShaderFile_Read)
2086 Обновляет bSuccess операцией &= с InVisitor->UpdateShaderFile(NDIDataChannelReadLocal::TemplateShaderFile_Consume)
2088 Обновляет bSuccess операцией &= с InVisitor->UpdateShaderParameters<NDIDataChannelReadLocal::FShaderParameters>()
2089 Возвращает bSuccess
```

<a id="sym-367808"></a>

## UNiagaraDataInterfaceDataChannelRead::GetCommonHLSL

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 2092 · function

```
void UNiagaraDataInterfaceDataChannelRead::GetCommonHLSL(FString & OutHLSL)
```

AST · строки 2092–2096

```
2094 Вызывает Super::GetCommonHLSL(OutHLSL)
2095 Вызывает OutHLSL.Appendf(TEXT("#include \"%s\"\n"), NDIDataChannelReadLocal::CommonShaderFile)
```

<a id="sym-367809"></a>

## UNiagaraDataInterfaceDataChannelRead::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 2098 · function

```
bool UNiagaraDataInterfaceDataChannelRead::GetFunctionHLSL(const FNiagaraDataInterfaceHlslGenerationContext & HlslGenContext,FString & OutHLSL)
```

AST · строки 2098–2104

```
2100 Возвращает HlslGenContext.GetFunctionInfo().DefinitionName == GET_FUNCTION_NAME_CHECKED(UNiagaraDataInterfaceDataChannelRead, Num) || HlslGenContext.GetFunctionInfo().DefinitionName == GET_FUNCTION_NAME_CHECKED(UNiagaraDataInterfaceDataChannelRead, GetNDCSpawnData) || HlslGenContext.GetFunctionInfo().DefinitionName == GET_FUNCTION_NAME_CHECKED(UNiagaraDataInterfaceDataChannelRead, Read) || HlslGenContext.GetFunctionInfo().DefinitionName == GET_FUNCTION_NAME_CHECKED(UNiagaraDataInterfaceDataChannelRead, Consume)
```

<a id="sym-367810"></a>

## UNiagaraDataInterfaceDataChannelRead::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 2106 · function

```
void UNiagaraDataInterfaceDataChannelRead::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceHlslGenerationContext & HlslGenContext,FString & OutHLSL)
```

AST · строки 2106–2115

```
2108 Вызывает Super::GetParameterDefinitionHLSL(HlslGenContext, OutHLSL)
2110 Объявляет — TArray<FString> CommonTemplateShaders;
2111 Объявляет — TMap<FName, FString> TemplateShaderMap;
2112 Вызывает NDIDataChannelReadLocal::BuildFunctionTemplateMap(CommonTemplateShaders, TemplateShaderMap)
2114 Вызывает NDIDataChannelUtilities::GenerateDataChannelAccessHlsl(HlslGenContext, CommonTemplateShaders, TemplateShaderMap, OutHLSL)
```

<a id="sym-367811"></a>

## UNiagaraDataInterfaceDataChannelRead::UpgradeFunctionCall

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 2117 · function

```
bool UNiagaraDataInterfaceDataChannelRead::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

AST · строки 2117–2146

```
2119 Объявляет — TArray<FNiagaraFunctionSignature> Funcs;
2120 Вызывает GetFunctionsInternal(Funcs)
2122 Перебор — for (const FNiagaraFunctionSignature& Func : Funcs)
2124   Если (Func.Name == FunctionSignature.Name && Func.FunctionVersion > FunctionSignature.FunctionVersion)
2127     Объявляет — TArray<FNiagaraVariableBase> VariadicInputs;
2128     Вызывает FunctionSignature.GetVariadicInputs(VariadicInputs)
2129     Объявляет — TArray<FNiagaraVariableBase> VariadicOutputs;
2130     Вызывает FunctionSignature.GetVariadicOutputs(VariadicOutputs)
2132     Записывает в FunctionSignature значение Func
2133     Перебор — for (FNiagaraVariableBase& Param : VariadicInputs)
2135       Вызывает FunctionSignature.AddInput(Param)
2137     Перебор — for (FNiagaraVariableBase& Param : VariadicOutputs)
2139       Вызывает FunctionSignature.AddOutput(Param)
2141     Возвращает true
2145 Возвращает false
```

<a id="sym-367812"></a>

## UNiagaraDataInterfaceDataChannelRead::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 2150 · function

```
void UNiagaraDataInterfaceDataChannelRead::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

AST · строки 2150–2153

```
2152 Вызывает ShaderParametersBuilder.AddNestedStruct<NDIDataChannelReadLocal::FShaderParameters>()
```

<a id="sym-367813"></a>

## UNiagaraDataInterfaceDataChannelRead::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 2155 · function

```
void UNiagaraDataInterfaceDataChannelRead::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

AST · строки 2155–2227

```
2157 Объявляет — FNiagaraDataInterfaceProxy_DataChannelRead& DataInterfaceProxy = Context.GetProxy<FNiagaraDataInterfaceProxy_DataChannelRead>();
2158 Объявляет — FNiagaraDataInterfaceProxy_DataChannelRead::FInstanceData* InstanceData = DataInterfaceProxy.SystemInstancesToProxyData_RT.Find(Context.GetSystemInstanceID());
2160 Объявляет — NDIDataChannelReadLocal::FShaderParameters* InstParameters = Context.GetParameterNestedStruct<NDIDataChannelReadLocal::FShaderParameters>();
2162 Объявляет — bool bSuccess = false;
2163 Если (InstanceData)
2166   Объявляет — const FNiagaraCompileHash& ScriptCompileHash = Context.GetComputeInstanceData().Context->GPUScript_RT->GetBaseCompileHash();
2167   Объявляет — uint32 ParameterOffsetTableIndex = INDEX_NONE;
2168   Если (uint32* ParameterOffsetTableIndexPtr = InstanceData->GPUScriptParameterTableOffsets.Find(ScriptCompileHash))
2170     Записывает в ParameterOffsetTableIndex значение *ParameterOffsetTableIndexPtr
2173   Если (InstanceData->ChannelDataRTProxy && ParameterOffsetTableIndex != INDEX_NONE)
2175     Объявляет — FNiagaraDataBuffer* Data = InstanceData->GPUBuffer;
2176     Если (Data)
2178       Объявляет — const FReadBuffer& ParameterLayoutBuffer = InstanceData->ParameterLayoutBuffer;
2180       Объявляет — FRDGBufferSRVRef NDCSpawnDataBufferSRV = Context.GetGraphBuilder().CreateSRV(InstanceData->NDCSpawnDataBuffer, PF_R32_SINT);
2181       Если (NDCSpawnDataBufferSRV && ParameterLayoutBuffer.SRV.IsValid() && ParameterLayoutBuffer.NumBytes > 0)
2183         Записывает в InstParameters->ParamOffsetTable значение ParameterLayoutBuffer.SRV.IsValid() ? ParameterLayoutBuffer.SRV.GetReference() : FNiagaraRenderer::GetDummyUIntBuffer()
2184         Записывает в InstParameters->ParameterOffsetTableIndex значение ParameterOffsetTableIndex
2186         Записывает в InstParameters->FloatStride значение Data->GetFloatStride() / sizeof(float)
2187         Записывает в InstParameters->Int32Stride значение Data->GetInt32Stride() / sizeof(int32)
2190         Записывает в InstParameters->DataFloat значение Data->GetGPUBufferFloat().SRV.IsValid() ? Data->GetGPUBufferFloat().SRV.GetReference() : FNiagaraRenderer::GetDummyFloatBuffer()
2191         Записывает в InstParameters->DataInt32 значение Data->GetGPUBufferInt().SRV.IsValid() ? Data->GetGPUBufferInt().SRV.GetReference() : FNiagaraRenderer::GetDummyIntBuffer()
2193         Записывает в InstParameters->InstanceCountOffset значение Data->GetGPUInstanceCountBufferOffset()
2194         Записывает в InstParameters->ConsumeInstanceCountOffset значение InstanceData->ConsumeInstanceCountOffset
2195         Записывает в InstParameters->BufferSize значение Data ? Data->GetNumInstancesAllocated() : INDEX_NONE
2197         Записывает в InstParameters->NDCElementCountAtSpawn значение InstanceData->NDCElementCountAtSpawn
2198         Записывает в InstParameters->NDCSpawnDataBuffer значение NDCSpawnDataBufferSRV
2200         Записывает в bSuccess значение true
2206 Если (bSuccess == false)
2208   Записывает в InstParameters->ParamOffsetTable значение FNiagaraRenderer::GetDummyUIntBuffer()
2209   Записывает в InstParameters->ParameterOffsetTableIndex значение INDEX_NONE
2211   Записывает в InstParameters->FloatStride значение 0
2212   Записывает в InstParameters->Int32Stride значение 0
2215   Записывает в InstParameters->DataFloat значение FNiagaraRenderer::GetDummyFloatBuffer()
2216   Записывает в InstParameters->DataInt32 значение FNiagaraRenderer::GetDummyIntBuffer()
2219   Записывает в InstParameters->InstanceCountOffset значение INDEX_NONE
2220   Записывает в InstParameters->ConsumeInstanceCountOffset значение INDEX_NONE
2221   Записывает в InstParameters->BufferSize значение INDEX_NONE
2223   Записывает в InstParameters->NDCElementCountAtSpawn значение 0
2224   Объявляет — FRDGBufferRef DummyBuffer = GSystemTextures.GetDefaultBuffer(Context.GetGraphBuilder(), 4, 0u);
2225   Записывает в InstParameters->NDCSpawnDataBuffer значение Context.GetGraphBuilder().CreateSRV(DummyBuffer, PF_R32_SINT)
```

<a id="sym-367814"></a>

## FNiagaraDataInterfaceProxy_DataChannelRead::PreStage

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 2229 · function

```
void FNiagaraDataInterfaceProxy_DataChannelRead::PreStage(const FNDIGpuComputePreStageContext & Context)
```

AST · строки 2229–2255

```
2231 Объявляет — FNiagaraDataInterfaceProxy_DataChannelRead::FInstanceData* InstanceData = SystemInstancesToProxyData_RT.Find(Context.GetSystemInstanceID());
2233 Если (InstanceData)
2235   Если (InstanceData->ChannelDataRTProxy && InstanceData->GPUBuffer == nullptr)
2237     Записывает в InstanceData->GPUBuffer значение InstanceData->ChannelDataRTProxy->PrepareForReadAccess(Context.GetGraphBuilder(), InstanceData->bReadPrevFrame == false)
2242   Если (InstanceData->ConsumeInstanceCountOffset == INDEX_NONE)
2244     Записывает в InstanceData->ConsumeInstanceCountOffset значение Context.GetInstanceCountManager().AcquireEntry()
2247   Если (InstanceData->NDCSpawnDataBuffer == nullptr)
2249     Записывает в InstanceData->NDCSpawnDataBuffer значение CreateUploadBuffer<int32>( Context.GetGraphBuilder(), TEXT("Niagara_NDCReadDI_NDCSpawnData"), InstanceData->NDCSpawnData)
```

<a id="sym-367815"></a>

## FNiagaraDataInterfaceProxy_DataChannelRead::PostStage

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 2257 · function

```
void FNiagaraDataInterfaceProxy_DataChannelRead::PostStage(const FNDIGpuComputePostStageContext & Context)
```

AST · строки 2257–2268

```
2259 Объявляет — FNiagaraDataInterfaceProxy_DataChannelRead::FInstanceData* InstanceData = SystemInstancesToProxyData_RT.Find(Context.GetSystemInstanceID());
2260 Если (InstanceData && InstanceData->ChannelDataRTProxy)
2262   Если (InstanceData->GPUBuffer)
2264     Вызывает InstanceData->ChannelDataRTProxy->EndReadAccess(Context.GetGraphBuilder(), InstanceData->bReadPrevFrame == false)
2265     Записывает в InstanceData->GPUBuffer значение nullptr
```

<a id="sym-367816"></a>

## FNiagaraDataInterfaceProxy_DataChannelRead::PostSimulate

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 2270 · function

```
void FNiagaraDataInterfaceProxy_DataChannelRead::PostSimulate(const FNDIGpuComputePostSimulateContext & Context)
```

AST · строки 2270–2284

```
2272 Объявляет — FNiagaraDataInterfaceProxy_DataChannelRead::FInstanceData* InstanceData = SystemInstancesToProxyData_RT.Find(Context.GetSystemInstanceID());
2273 Если (InstanceData && InstanceData->ChannelDataRTProxy)
2275   Вызывает check(InstanceData->GPUBuffer == nullptr)
2277   Если (Context.IsFinalPostSimulate())
2279     Записывает в InstanceData->NDCSpawnDataBuffer значение nullptr
2280     Вызывает Context.GetInstanceCountManager().FreeEntry(InstanceData->ConsumeInstanceCountOffset)
2281     Записывает в InstanceData->ConsumeInstanceCountOffset значение INDEX_NONE
```

<a id="sym-367817"></a>

## FNiagaraDataInterfaceProxy_DataChannelRead::ConsumePerInstanceDataFromGameThread

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 2286 · function

```
void FNiagaraDataInterfaceProxy_DataChannelRead::ConsumePerInstanceDataFromGameThread(void * PerInstanceData,const FNiagaraSystemInstanceID & Instance)
```

AST · строки 2286–2325

```
2288 Объявляет — FNDIDataChannelReadInstanceData_RT& SourceData = *reinterpret_cast<FNDIDataChannelReadInstanceData_RT*>(PerInstanceData);
2289 Объявляет — FInstanceData& InstData = SystemInstancesToProxyData_RT.FindOrAdd(Instance);
2291 Объявляет — FRHICommandListBase& RHICmdList = FRHICommandListImmediate::Get();
2293 Записывает в InstData.ChannelDataRTProxy значение SourceData.ChannelDataRTProxy
2294 Записывает в InstData.bReadPrevFrame значение SourceData.bReadPrevFrame
2295 Записывает в InstData.NDCElementCountAtSpawn значение SourceData.NDCElementCountAtSpawn
2297 Записывает в InstData.NDCSpawnData значение SourceData.NDCSpawnData
2298 Записывает в InstData.NDCSpawnDataBuffer значение nullptr
2300 Если (SourceData.ScriptParamInfo.bDirty)
2305   Записывает в InstData.GPUScriptParameterTableOffsets значение MoveTemp(SourceData.ScriptParamInfo.GPUScriptParameterTableOffsets)
2311   Если (InstData.ParameterLayoutBuffer.NumBytes > 0)
2313     Вызывает InstData.ParameterLayoutBuffer.Release()
2316   Если (SourceData.ScriptParamInfo.GPUScriptParameterOffsetTable.Num() > 0)
2318     Записывает в InstData.ParameterLayoutData значение SourceData.ScriptParamInfo.GPUScriptParameterOffsetTable
2319     Вызывает InstData.ParameterLayoutBuffer.Initialize(RHICmdList, TEXT("NDIDataChannel_ParameterLayoutBuffer"), sizeof(uint32), SourceData.ScriptParamInfo.GPUScriptParameterOffsetTable.Num(), EPixelFormat::PF_R32_UINT, BUF_Static, &InstData.ParameterLayoutData)
2324 Вызывает SourceData.~FNDIDataChannelReadInstanceData_RT()
```

<a id="sym-367818"></a>

## FNiagaraDataInterfaceProxy_DataChannelRead::PerInstanceDataPassedToRenderThreadSize

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 2327 · function

```
int32 FNiagaraDataInterfaceProxy_DataChannelRead::PerInstanceDataPassedToRenderThreadSize() const
```

Возвращает результат sizeof с аргументами FNDIDataChannelReadInstanceData_RT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2327–2330

```
2329 Возвращает sizeof(FNDIDataChannelReadInstanceData_RT)
```

<a id="sym-367819"></a>

## FNiagaraDataInterfaceProxy_DataChannelRead::GetDispatchArgs

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelRead.cpp, строка 2332 · function

```
void FNiagaraDataInterfaceProxy_DataChannelRead::GetDispatchArgs(const FNDIGpuComputeDispatchArgsGenContext & Context)
```

AST · строки 2332–2346

```
2334 Объявляет — const FNiagaraDataInterfaceProxy_DataChannelRead::FInstanceData* InstanceData = SystemInstancesToProxyData_RT.Find(Context.GetSystemInstanceID());
2335 Если (InstanceData && InstanceData->ChannelDataRTProxy)
2337   Объявляет — FNiagaraDataBuffer* Data = InstanceData->bReadPrevFrame ? InstanceData->ChannelDataRTProxy->PrevFrameData.GetReference() : InstanceData->ChannelDataRTProxy->GetCurrentData().GetReference();
2338   Если (Data)
2343     Вызывает Context.SetDirect(Data->GetNumInstancesAllocated())
```

<a id="sym-367820"></a>

## NDIDataChannelWriteLocal::GetFunctionSig_Num

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 81 · function

```
const FNiagaraFunctionSignature & NDIDataChannelWriteLocal::GetFunctionSig_Num()
```

Границы Ctags с фрагментами · строки 81–96

```
83 Объявляет — static FNiagaraFunctionSignature Sig;
84 Если (!Sig.IsValid())
86   Записывает в Sig.Name значение TEXT("Num")
87   Ветка препроцессора — #if WITH_EDITORONLY_DATA
88     Записывает в NIAGARA_ADD_FUNCTION_SOURCE_INFO(Sig) Sig.Description значение LOCTEXT("NumFunctionDescription", "Returns the number of instances allocated for writing into the Data Channel from this interface. Writes at an index beyond this will fail.")
91   Записывает в Sig.bMemberFunction значение true
92   Вызывает Sig.AddInput(FNiagaraVariable(FNiagaraTypeDefinition(UNiagaraDataInterfaceDataChannelWrite::StaticClass()), TEXT("DataChannel interface")))
93   Вызывает Sig.AddOutput(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Num")))
95 Возвращает Sig
```

<a id="sym-367821"></a>

## NDIDataChannelWriteLocal::GetFunctionSig_Write

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 121 · function

```
const FNiagaraFunctionSignature & NDIDataChannelWriteLocal::GetFunctionSig_Write()
```

Границы Ctags с фрагментами · строки 121–144

```
123 Объявляет — static FNiagaraFunctionSignature Sig;
124 Если (!Sig.IsValid())
126   Объявляет — static FNiagaraVariable EmitVar(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Emit"));
127   Вызывает EmitVar.SetValue(FNiagaraBool(true))
128   Записывает в Sig.Name значение TEXT("Write")
129   Ветка препроцессора — #if WITH_EDITORONLY_DATA
130     Записывает в NIAGARA_ADD_FUNCTION_SOURCE_INFO(Sig) Sig.Description значение LOCTEXT("WriteFunctionDescription", "Writes data into the Data Channel at a specific index.  Values in the DataChannel that are not written here are set to their defaults. Returns success if the index was valid and data was written into the Data Channel.")
133   Записывает в Sig.bMemberFunction значение true
134   Записывает в Sig.bRequiresExecPin значение true
135   Записывает в Sig.bWriteFunction значение true
136   Записывает в Sig.bSupportsGPU значение false
137   Вызывает Sig.AddInput(FNiagaraVariable(FNiagaraTypeDefinition(UNiagaraDataInterfaceDataChannelWrite::StaticClass()), TEXT("DataChannel interface")))
138   Вызывает Sig.AddInput(EmitVar, LOCTEXT("ExecuteWriteFlagTooltip", "If true then the write is executed, if false then this call is ignored and no write occurs."))
139   Вызывает Sig.AddInput(FNiagaraVariable(FNiagaraTypeDefinition::GetIntDef(), TEXT("Index")))
140   Вызывает Sig.AddOutput(FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Success")))
141   Записывает в Sig.RequiredInputs значение IntCastChecked<int16>(Sig.Inputs.Num())
143 Возвращает Sig
```

<a id="sym-367822"></a>

## NDIDataChannelWriteLocal::GetFunctionSig_Append

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 146 · function

```
const FNiagaraFunctionSignature & NDIDataChannelWriteLocal::GetFunctionSig_Append()
```

Границы Ctags с фрагментами · строки 146–168

```
148 Объявляет — static FNiagaraFunctionSignature Sig;
149 Если (!Sig.IsValid())
151   Объявляет — static FNiagaraVariable EmitVar(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Emit"));
152   Вызывает EmitVar.SetValue(FNiagaraBool(true))
154   Записывает в Sig.Name значение TEXT("Append")
155   Ветка препроцессора — #if WITH_EDITORONLY_DATA
156     Записывает в NIAGARA_ADD_FUNCTION_SOURCE_INFO(Sig) Sig.Description значение LOCTEXT("AppendFunctionDescription", "Appends a new DataChannel to the end of the DataChannel array and writes the specified values. Values in the DataChannel that are not written here are set to their defaults. Returns success if an DataChannel was successfully pushed.")
159   Записывает в Sig.bMemberFunction значение true
160   Записывает в Sig.bRequiresExecPin значение true
161   Записывает в Sig.bWriteFunction значение true
162   Вызывает Sig.AddInput(FNiagaraVariable(FNiagaraTypeDefinition(UNiagaraDataInterfaceDataChannelWrite::StaticClass()), TEXT("DataChannel interface")))
163   Вызывает Sig.AddInput(EmitVar, LOCTEXT("ExecuteAppendFlagTooltip", "If true then the append is executed, if false then this call is skipped and no append occurs."))
164   Вызывает Sig.AddOutput(FNiagaraVariable(FNiagaraTypeDefinition::GetBoolDef(), TEXT("Success")))
165   Записывает в Sig.RequiredInputs значение IntCastChecked<int16>(Sig.Inputs.Num())
167 Возвращает Sig
```

<a id="sym-367823"></a>

## NDIDataChannelWriteLocal::BuildFunctionTemplateMap

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 170 · function

```
void NDIDataChannelWriteLocal::BuildFunctionTemplateMap(TArray<FString> & OutCommonTemplateShaders,TMap<FName,FString> & OutMap)
```

AST · строки 170–179

```
173 Вызывает LoadShaderSourceFile(TemplateShaderFile_Common, EShaderPlatform::SP_PCD3D_SM5, &OutCommonTemplateShaders.AddDefaulted_GetRef(), nullptr)
174 Вызывает LoadShaderSourceFile(TemplateShaderFile_WriteCommon, EShaderPlatform::SP_PCD3D_SM5, &OutCommonTemplateShaders.AddDefaulted_GetRef(), nullptr)
178 Вызывает LoadShaderSourceFile(TemplateShaderFile_Append, EShaderPlatform::SP_PCD3D_SM5, &OutMap.Add(GetFunctionSig_Append().Name), nullptr)
```

<a id="sym-367824"></a>

## FNDIDataChannelWriteCompiledData::Init

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 228 · function

```
bool FNDIDataChannelWriteCompiledData::Init(const UNiagaraSystem * System,UNiagaraDataInterfaceDataChannelWrite * OwnerDI)
```

AST · строки 228–247

```
230 Вызывает FunctionInfo.Reset()
232 Вызывает DataLayout.Empty()
234 Вызывает GatherAccessInfo(System, OwnerDI)
236 Перебор — for (FNDIDataChannelFunctionInfo& FuncInfo : FunctionInfo)
238   Перебор — for (FNiagaraVariableBase& Param : FuncInfo.Inputs)
240     Вызывает DataLayout.Variables.AddUnique(Param)
244 Вызывает DataLayout.BuildLayout()
246 Возвращает true
```

<a id="sym-367825"></a>

## FNDIDataChannelWriteInstanceData::~FNDIDataChannelWriteInstanceData

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 296 · function

```
FNDIDataChannelWriteInstanceData::~FNDIDataChannelWriteInstanceData()
```

AST · строки 296–298

```
297 Пустое тело функции.
```

<a id="sym-367826"></a>

## FNDIDataChannelWriteInstanceData::Init

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 300 · function

```
bool FNDIDataChannelWriteInstanceData::Init(UNiagaraDataInterfaceDataChannelWrite * Interface,FNiagaraSystemInstance * Instance)
```

AST · строки 300–324

```
302 Записывает в Owner значение Instance
305 Объявляет — TArray<FNiagaraVariableBase> MissingParams;
308 Объявляет — const FNDIDataChannelCompiledData& CompiledData = Interface->GetCompiledData();
309 Вызывает FunctionToDatSetBindingInfo.Reset(CompiledData.GetFunctionInfo().Num())
310 Перебор — for (const FNDIDataChannelFunctionInfo& FuncInfo : CompiledData.GetFunctionInfo())
312   Вызывает FunctionToDatSetBindingInfo.Add(FNDIDataChannelLayoutManager::Get().GetLayoutInfo(FuncInfo, Interface->GetCompiledData().DataLayout, MissingParams))
316 Если (Interface->AccessContext.IsValid())
318   Записывает в AccessContext значение Interface->AccessContext
319   Объявляет — FNDCAccessContextBase& BaseContext = AccessContext.GetChecked<FNDCAccessContextBase>();
320   Записывает в BaseContext.OwningComponent значение Instance->GetAttachComponent()
323 Возвращает true
```

<a id="sym-367827"></a>

## FNDIDataChannelWriteInstanceData::Tick

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 326 · function

```
bool FNDIDataChannelWriteInstanceData::Tick(UNiagaraDataInterfaceDataChannelWrite * Interface,FNiagaraSystemInstance * Instance)
```

AST · строки 326–471

```
328 Записывает в DynamicAllocationCount значение 0
329 Записывает в AtomicNumInstances значение 0
330 Записывает в DestinationData значение nullptr
331 Записывает в Owner значение Instance
333 Записывает в LwcTile значение Instance->GetLWCTile()
334 Если (Interface->ShouldPublish())
336   Объявляет — UNiagaraDataChannelHandler* DataChannelPtr = DataChannel.Get();
337   Если (DataChannelPtr == nullptr)
339     Объявляет — UWorld* World = Instance->GetWorld();
340     Если (FNiagaraWorldManager* WorldMan = FNiagaraWorldManager::Get(World))
342       Если (UNiagaraDataChannelHandler* NewChannelHandler = WorldMan->GetDataChannelManager().FindDataChannelHandler(Interface->Channel))
344         Записывает в DataChannelPtr значение NewChannelHandler
345         Записывает в DataChannel значение NewChannelHandler
347         Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_BUILD_TEST
349           Объявляет — TArray<FNiagaraVariableBase> MissingParams;
350           Объявляет — const FNDIDataChannelCompiledData& CompiledData = Interface->GetCompiledData();
351           Перебор — for (const FNDIDataChannelFunctionInfo& FuncInfo : CompiledData.GetFunctionInfo())
353             Вызывает FNDIDataChannelLayoutManager::Get().GetLayoutInfo(FuncInfo, DataChannelPtr->GetDataChannel()->GetLayoutInfo()->GetDataSetCompiledData(), MissingParams)
356           Если (MissingParams.Num() > 0)
358             Объявляет — FString MissingParamsString;
359             Перебор — for (FNiagaraVariableBase& MissingParam : MissingParams)
361               Обновляет MissingParamsString операцией += с FString::Printf(TEXT("%s %s\n"), *MissingParam.GetType().GetName(), *MissingParam.GetName().ToString())
364             Вызывает UE_LOGF(LogNiagara, Warning, "Niagara Data Channel Writer Interface is trying to write parameters that do not exist in this channel.\nIt's likely that the Data Channel Definition has been changed and this system needs to be updated.\nData Channel: %ls\nSystem: %ls\nComponent:%ls\nMissing Parameters:\n%ls\n" , *DataChannel->GetDataChannel()->GetName() , *Instance->GetSystem()->GetPathName() , *Instance->GetAttachComponent()->GetPathName() , *MissingParamsString)
372       Иначе
374         Вызывает UE_LOGF(LogNiagara, Warning, "Failed to find or add Naigara DataChannel Channel: %ls", *Interface->Channel.GetName())
375         Возвращает false
380   Если (DataChannelPtr)
383     Объявляет — TArray<FNiagaraVariableBase> MissingParams;
385     Объявляет — bool bNDCDataIsValid = DataChannelData && DataChannelData->IsLayoutValid(DataChannelPtr);
386     Если (bNDCDataIsValid == false || Interface->bUpdateDestinationDataEveryTick)
388       Если (AccessContext.IsValid() && AccessContext.GetScriptStruct() != FNDCAccessContextLegacy::StaticStruct())
390         Записывает в DataChannelData значение DataChannelPtr->FindData(AccessContext, ENiagaraResourceAccess::WriteOnly)
392       Иначе
395         Объявляет — FNiagaraDataChannelSearchParameters SearchParams(Instance->GetAttachComponent());
396         Записывает в DataChannelData значение DataChannelPtr->FindData(SearchParams, ENiagaraResourceAccess::WriteOnly)
400     Объявляет — const FNDIDataChannelCompiledData& CompiledData = Interface->GetCompiledData();
402     Если (DataChannelData)
404       Если (CompiledData.UsedByCPU())
407         Записывает в DestinationData значение DataChannelData->GetBufferForCPUWrite()
408         Если (DestinationData && Interface->AllocationMode == ENiagaraDataChannelAllocationMode::Static)
410           Вызывает DestinationData->Allocate(Interface->AllocationCount)
415           Объявляет — bool bZeroBuffers = GbNDCWriteDIZeroCPUBufferMode == 2 || (GbNDCWriteDIZeroCPUBufferMode == 1 && CompiledData.CallsWriteFunction());
416           Если (bZeroBuffers)
418             Вызывает DestinationData->ZeroCPUBuffers()
424     Объявляет — const FNiagaraDataSetCompiledData& CPUSourceDataCompiledData = DataChannelPtr->GetDataChannel()->GetLayoutInfo()->GetDataSetCompiledData();
425     Объявляет — const FNiagaraDataSetCompiledData& GPUSourceDataCompiledData = DataChannelPtr->GetDataChannel()->GetLayoutInfo()->GetDataSetCompiledDataGPU();
426     Вызывает check(CPUSourceDataCompiledData.GetLayoutHash() && CPUSourceDataCompiledData.GetLayoutHash() == GPUSourceDataCompiledData.GetLayoutHash())
427     Объявляет — uint64 SourceDataLayoutHash = CPUSourceDataCompiledData.GetLayoutHash();
428     Объявляет — bool bChanged = SourceDataLayoutHash != ChachedDataSetLayoutHash;
433     Если (bChanged)
435       Записывает в ChachedDataSetLayoutHash значение SourceDataLayoutHash
439       Записывает в bUpdateFunctionBindingRTData значение CompiledData.UsedByGPU()
440       Объявляет — int32 NumFuncs = CompiledData.GetFunctionInfo().Num();
441       Вызывает FunctionToDatSetBindingInfo.SetNum(NumFuncs)
443       Цикл — for (int32 BindingIdx = 0; BindingIdx < NumFuncs; ++BindingIdx)
445         Объявляет — const FNDIDataChannelFunctionInfo& FuncInfo = CompiledData.GetFunctionInfo()[BindingIdx];
447         Объявляет — FNDIDataChannel_FuncToDataSetBindingPtr& BindingPtr = FunctionToDatSetBindingInfo[BindingIdx];
448         Записывает в BindingPtr значение FNDIDataChannelLayoutManager::Get().GetLayoutInfo(FuncInfo, CPUSourceDataCompiledData, MissingParams)
455 Если (!ensure(Interface->GetCompiledData().GetFunctionInfo().Num() == FunctionToDatSetBindingInfo.Num()))
457   Вызывает UE_LOGF(LogNiagara, Warning, "Invalid Bindings for Niagara Data Interface Data Channel Write: %ls", *Interface->Channel.GetName())
458   Возвращает false
461 Перебор — for(const auto& Binding : FunctionToDatSetBindingInfo)
463   Если (Binding.IsValid() == false)
465     Вызывает UE_LOGF(LogNiagara, Warning, "Invalid Bindings for Niagara Data Interface Data Channel Write: %ls", *Interface->Channel.GetName())
466     Возвращает false
470 Возвращает true
```

<a id="sym-367828"></a>

## FNDIDataChannelWriteInstanceData::PostSimTick

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 473 · function

```
bool FNDIDataChannelWriteInstanceData::PostSimTick(UNiagaraDataInterfaceDataChannelWrite * Interface,FNiagaraSystemInstance * Instance)
```

AST · строки 473–507

```
475 Если (DestinationData)
478   Объявляет — uint32 WrittenInstances = AtomicNumInstances.load(std::memory_order_seq_cst);
479   Записывает в WrittenInstances значение FMath::Min(WrittenInstances, DestinationData->GetNumInstancesAllocated())
480   Вызывает DestinationData->SetNumInstances(WrittenInstances)
482   Если (GbDebugDumpWriter)
484     Вызывает DestinationData->Dump(0, DestinationData->GetNumInstances(), FString::Printf(TEXT("=== Data Channle Write: %d Elements --> %s ==="), DestinationData->GetNumInstances(), *Interface->Channel.GetName()))
487   Если (DataChannelData && Interface->ShouldPublish() && DestinationData->GetNumInstances() > 0)
489     Объявляет — FNiagaraDataChannelPublishRequest PublishRequest(DestinationData->UnlockForRead());
490     Записывает в PublishRequest.bVisibleToGame значение Interface->bPublishToGame
491     Записывает в PublishRequest.bVisibleToCPUSims значение Interface->bPublishToCPU
492     Записывает в PublishRequest.bVisibleToGPUSims значение Interface->bPublishToGPU
493     Записывает в PublishRequest.LwcTile значение Instance->GetLWCTile()
494     Ветка препроцессора — #if WITH_NIAGARA_DEBUGGER
495       Записывает в PublishRequest.DebugSource значение FString::Format(TEXT("{0} ({1})"), { Instance->GetSystem()->GetName(), GetPathNameSafe(Interface) })
497     Вызывает DataChannelData->Publish(PublishRequest)
499   Иначе
501     Вызывает DestinationData->Unlock()
504   Записывает в AtomicNumInstances значение 0
506 Возвращает true
```

<a id="sym-367829"></a>

## UNiagaraDataInterfaceDataChannelWrite::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 510 · function

```
bool UNiagaraDataInterfaceDataChannelWrite::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

AST · строки 510–526

```
512 Объявляет — FNDIDataChannelWriteInstanceData* InstanceData = new (PerInstanceData) FNDIDataChannelWriteInstanceData;
515 Если (INiagaraModule::DataChannelsEnabled() == false)
517   Возвращает false
520 Если (InstanceData->Init(this, SystemInstance) == false)
522   Возвращает false
525 Возвращает true
```

<a id="sym-367830"></a>

## UNiagaraDataInterfaceDataChannelWrite::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 528 · function

```
void UNiagaraDataInterfaceDataChannelWrite::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

AST · строки 528–540

```
530 Объявляет — FNDIDataChannelWriteInstanceData* InstanceData = static_cast<FNDIDataChannelWriteInstanceData*>(PerInstanceData);
531 Вызывает InstanceData->~FNDIDataChannelWriteInstanceData()
533 Вызывает ENQUEUE_RENDER_COMMAND(RemoveProxy) ( [RT_Proxy = GetProxyAs<FNiagaraDataInterfaceProxy_DataChannelWrite>(), InstanceID = SystemInstance->GetId()](FRHICommandListImmediate& CmdList) { RT_Proxy->SystemInstancesToProxyData_RT.Remove(InstanceID); } )
```

<a id="sym-367831"></a>

## UNiagaraDataInterfaceDataChannelWrite::DestroyPerInstanceData::__anon7244fcd80102

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 536 · function

```
UNiagaraDataInterfaceDataChannelWrite::DestroyPerInstanceData::__anon7244fcd80102(FRHICommandListImmediate& CmdList)
```

Лямбда AST · строки 536–538

```
535 Захват лямбды — [RT_Proxy = GetProxyAs<FNiagaraDataInterfaceProxy_DataChannelWrite>(), InstanceID = SystemInstance->GetId()]
537 Вызывает RT_Proxy->SystemInstancesToProxyData_RT.Remove(InstanceID)
```

<a id="sym-367832"></a>

## UNiagaraDataInterfaceDataChannelWrite::UNiagaraDataInterfaceDataChannelWrite

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 543 · function

```
UNiagaraDataInterfaceDataChannelWrite::UNiagaraDataInterfaceDataChannelWrite(FObjectInitializer const & ObjectInitializer)
```

AST · строки 543–547

```
544 Инициализирует — : Super(ObjectInitializer)
546 Вызывает Proxy.Reset(new FNiagaraDataInterfaceProxy_DataChannelWrite())
```

<a id="sym-367833"></a>

## UNiagaraDataInterfaceDataChannelWrite::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 549 · function

```
void UNiagaraDataInterfaceDataChannelWrite::PostInitProperties()
```

AST · строки 549–558

```
551 Вызывает Super::PostInitProperties()
553 Если (HasAnyFlags(RF_ClassDefaultObject) && INiagaraModule::DataChannelsEnabled())
555   Объявляет — ENiagaraTypeRegistryFlags Flags = ENiagaraTypeRegistryFlags::AllowNotUserVariable | ENiagaraTypeRegistryFlags::AllowParameter;
556   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(GetClass()), Flags)
```

<a id="sym-367834"></a>

## UNiagaraDataInterfaceDataChannelWrite::PostLoad

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 560 · function

```
void UNiagaraDataInterfaceDataChannelWrite::PostLoad()
```

AST · строки 560–590

```
562 Вызывает Super::PostLoad()
564 Если (Channel)
566   Вызывает Channel->ConditionalPostLoad()
567   Объявляет — UNiagaraDataChannel* NDC = Channel->Get();
568   Если (NDC)
570     Объявляет — const UScriptStruct* CtxStruct = NDC->GetAccessContextType().Get();
572     Если (CtxStruct == FNDCAccessContextLegacy::StaticStruct())
574       Вызывает AccessContext.Reset()
576     Иначе
576       Если (AccessContext.GetScriptStruct() != CtxStruct)
578         Вызывает AccessContext.Init(NDC->GetAccessContextType())
581   Иначе
583     Вызывает AccessContext.Reset()
586 Иначе
588   Вызывает AccessContext.Reset()
```

<a id="sym-367835"></a>

## UNiagaraDataInterfaceDataChannelWrite::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 593 · function

```
void UNiagaraDataInterfaceDataChannelWrite::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 593–618

```
595 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
597 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UNiagaraDataInterfaceDataChannelWrite, Channel))
599   Объявляет — UNiagaraDataChannel* NDC = Channel ? Channel->Get() : nullptr;
600   Если (NDC)
602     Объявляет — const UScriptStruct* CtxStruct = NDC->GetAccessContextType().Get();
604     Если (CtxStruct == FNDCAccessContextLegacy::StaticStruct())
606       Вызывает AccessContext.Reset()
608     Иначе
608       Если (AccessContext.GetScriptStruct() != CtxStruct)
610         Вызывает AccessContext.Init(NDC->GetAccessContextType())
613   Иначе
615     Вызывает AccessContext.Reset()
```

<a id="sym-367836"></a>

## UNiagaraDataInterfaceDataChannelWrite::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 621 · function

```
int32 UNiagaraDataInterfaceDataChannelWrite::PerInstanceDataSize() const
```

Возвращает результат sizeof с аргументами FNDIDataChannelWriteInstanceData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 621–624

```
623 Возвращает sizeof(FNDIDataChannelWriteInstanceData)
```

<a id="sym-367837"></a>

## UNiagaraDataInterfaceDataChannelWrite::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 626 · function

```
bool UNiagaraDataInterfaceDataChannelWrite::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

AST · строки 626–647

```
628 Если (INiagaraModule::DataChannelsEnabled() == false)
630   Возвращает true
633 Вызывает SCOPE_CYCLE_COUNTER(STAT_NDIDataChannelWrite_Tick)
634 Вызывает check(SystemInstance)
635 Объявляет — FNDIDataChannelWriteInstanceData* InstanceData = static_cast<FNDIDataChannelWriteInstanceData*>(PerInstanceData);
636 Если (!InstanceData)
638   Возвращает true
641 Если (InstanceData->Tick(this, SystemInstance) == false)
643   Возвращает true
646 Возвращает false
```

<a id="sym-367838"></a>

## UNiagaraDataInterfaceDataChannelWrite::PerInstanceTickPostSimulate

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 649 · function

```
bool UNiagaraDataInterfaceDataChannelWrite::PerInstanceTickPostSimulate(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

AST · строки 649–663

```
651 Объявляет — FNDIDataChannelWriteInstanceData* InstanceData = static_cast<FNDIDataChannelWriteInstanceData*>(PerInstanceData);
652 Если (!InstanceData)
654   Возвращает true
657 Если (InstanceData->PostSimTick(this, SystemInstance) == false)
659   Возвращает true
662 Возвращает false
```

<a id="sym-367839"></a>

## UNiagaraDataInterfaceDataChannelWrite::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 665 · function

```
void UNiagaraDataInterfaceDataChannelWrite::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

AST · строки 665–695

```
667 Объявляет — const FNDIDataChannelWriteInstanceData& SourceData = *reinterpret_cast<const FNDIDataChannelWriteInstanceData*>(PerInstanceData);
668 Объявляет — FNDIDataChannelWriteInstanceData_RT* TargetData = new(DataForRenderThread) FNDIDataChannelWriteInstanceData_RT();
671 Записывает в TargetData->ChannelDataRTProxy значение SourceData.DataChannelData ? SourceData.DataChannelData->GetRTProxy() : nullptr
673 Если (SourceData.bUpdateFunctionBindingRTData && INiagaraModule::DataChannelsEnabled())
675   Записывает в SourceData.bUpdateFunctionBindingRTData значение false
677   Объявляет — const FNiagaraDataSetCompiledData& GPUCompiledData = SourceData.DataChannel->GetDataChannel()->GetLayoutInfo()->GetDataSetCompiledDataGPU();
678   Вызывает TargetData->ScriptParamInfo.Init(CompiledData, GPUCompiledData)
681 Записывает в TargetData->AllocationCount значение 0
682 Если (AllocationMode == ENiagaraDataChannelAllocationMode::Static)
684   Записывает в TargetData->AllocationCount значение AllocationCount
686 Иначе
686   Если (AllocationMode == ENiagaraDataChannelAllocationMode::Dynamic)
688     Записывает в TargetData->AllocationCount значение SourceData.DynamicAllocationCount
691 Записывает в TargetData->bPublishToGame значение bPublishToGame
692 Записывает в TargetData->bPublishToCPU значение bPublishToCPU
693 Записывает в TargetData->bPublishToGPU значение bPublishToGPU
694 Записывает в TargetData->LwcTile значение SourceData.LwcTile
```

<a id="sym-367840"></a>

## UNiagaraDataInterfaceDataChannelWrite::HasTickGroupPostreqs

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 697 · function

```
bool UNiagaraDataInterfaceDataChannelWrite::HasTickGroupPostreqs() const
```

AST · строки 697–704

```
699 Если (Channel && Channel->Get())
701   Возвращает Channel->Get()->ShouldEnforceTickGroupReadWriteOrder()
703 Возвращает false
```

<a id="sym-367841"></a>

## UNiagaraDataInterfaceDataChannelWrite::CalculateFinalTickGroup

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 706 · function

```
ETickingGroup UNiagaraDataInterfaceDataChannelWrite::CalculateFinalTickGroup(const void * PerInstanceData) const
```

AST · строки 706–713

```
708 Если (Channel && Channel->Get() && Channel->Get()->ShouldEnforceTickGroupReadWriteOrder())
710   Возвращает Channel->Get()->GetFinalWriteTickGroup()
712 Возвращает NiagaraLastTickGroup
```

<a id="sym-367842"></a>

## UNiagaraDataInterfaceDataChannelWrite::PostCompile

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 717 · function

```
void UNiagaraDataInterfaceDataChannelWrite::PostCompile(const UNiagaraSystem & OwningSystem)
```

Передаёт управление CompiledData.Init с аргументами &OwningSystem, this. Сам вызов записан как отдельная инструкция.

AST · строки 717–720

```
719 Вызывает CompiledData.Init(&OwningSystem, this)
```

<a id="sym-367843"></a>

## UNiagaraDataInterfaceDataChannelWrite::GetFeedback

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 728 · function

```
void UNiagaraDataInterfaceDataChannelWrite::GetFeedback(UNiagaraSystem * InAsset,UNiagaraComponent * InComponent,TArray<FNiagaraDataInterfaceError> & OutErrors,TArray<FNiagaraDataInterfaceFeedback> & OutWarnings,TArray<FNiagaraDataInterfaceFeedback> & OutInfo)
```

AST · строки 728–824

```
730 Объявляет — INiagaraModule& NiagaraModule = FModuleManager::GetModuleChecked<INiagaraModule>("Niagara");
731 Объявляет — const INiagaraEditorOnlyDataUtilities& EditorOnlyDataUtilities = NiagaraModule.GetEditorOnlyDataUtilities();
732 Объявляет — UNiagaraDataInterface* RuntimeInstanceOfThis = InAsset && EditorOnlyDataUtilities.IsEditorDataInterfaceInstance(this) ? EditorOnlyDataUtilities.GetResolvedRuntimeInstanceForEditorDataInterfaceInstance(*InAsset, *this) : this;
736 Объявляет — UNiagaraDataInterfaceDataChannelWrite* RuntimeDI = Cast<UNiagaraDataInterfaceDataChannelWrite>(RuntimeInstanceOfThis);
738 Если (!RuntimeDI)
740   Завершает вызов без значения
743 Вызывает Super::GetFeedback(InAsset, InComponent, OutErrors, OutWarnings, OutInfo)
745 Если (Channel == nullptr || RuntimeDI->Channel == nullptr)
747   Вызывает OutErrors.Emplace(LOCTEXT("DataChannelMissingFmt", "Data Channel Interface has no valid Data Channel."), LOCTEXT("DataChannelMissingErrorSummaryFmt", "Missing Data Channel."), FNiagaraDataInterfaceFix())
751   Завершает вызов без значения
754 Если (ShouldPublish() == false)
756   Вызывает OutErrors.Emplace(FText::Format(LOCTEXT("DataChannelDoesNotPublishtErrorFmt", "Data Channel {0} does not publish it's data to the Game, CPU Simulations or GPU simulations."), FText::FromName(Channel.GetFName())), LOCTEXT("DataChannelDoesNotPublishErrorSummaryFmt", "Data Channel DI does not publish."), FNiagaraDataInterfaceFix())
761 Если (const UNiagaraDataChannel* DataChannel = RuntimeDI->Channel->Get())
764   Объявляет — TConstArrayView<FNiagaraDataChannelVariable> ChannelVars = DataChannel->GetVariables();
765   Перебор — for (const FNDIDataChannelFunctionInfo& FuncInfo : RuntimeDI->GetCompiledData().GetFunctionInfo())
767     Объявляет — TArray<FNiagaraVariableBase> MissingParams;
769     Объявляет — auto VerifyChannelContainsParams = [&](const TArray<FNiagaraVariableBase>& Parameters) { for (const FNiagaraVariableBase& FuncParam : Parameters) { bool bParamFound = false; for (const FNiagaraDataChannelVariable& ChannelVar : ChannelVars) { FNiagaraVariable SWCVar(ChannelVar); //We have to convert each channel var to SWC for comparison with the function variables as there is no reliable way to go back from the SWC function var to the originating LWC var. if (ChannelVar.GetType().IsEnum() == false) { UScriptStruct* ChannelSWCStruct = FNiagaraTypeHelper::GetSWCStruct(ChannelVar.GetType().GetScriptStruct()); if (ChannelSWCStruct) { FNiagaraTypeDefinition SWCType(ChannelSWCStruct, FNiagaraTypeDefinition::EAllowUnfriendlyStruct::Deny); SWCVar = FNiagaraVariable(SWCType, ChannelVar.GetName()); } } if (SWCVar == FuncParam) { bParamFound = true; break; } } if (bParamFound == false) { MissingParams.Add(FuncParam); } } };
802     Вызывает VerifyChannelContainsParams(FuncInfo.Inputs)
803     Вызывает VerifyChannelContainsParams(FuncInfo.Outputs)
805     Если (MissingParams.Num() > 0)
807       Объявляет — FTextBuilder Builder;
808       Вызывает Builder.AppendLineFormat(LOCTEXT("FuncParamMissingFromDataChannelWriteErrorFmt", "Accessing variables that do not exist in Data Channel {0}."), FText::FromName(Channel.GetFName()))
809       Перебор — for (FNiagaraVariableBase& Param : MissingParams)
811         Вызывает Builder.AppendLineFormat(LOCTEXT("FuncParamMissingFromDataChannelWriteErrorLineFmt", "{0} {1}"), Param.GetType().GetNameText(), FText::FromName(Param.GetName()))
814       Вызывает OutErrors.Emplace(Builder.ToText(), LOCTEXT("FuncParamMissingFromDataChannelWriteErrorSummaryFmt", "Data Channel DI function is accessing invalid parameters."), FNiagaraDataInterfaceFix())
818 Иначе
820   Вызывает OutErrors.Emplace(FText::Format(LOCTEXT("DataChannelDoesNotExistErrorFmt", "Data Channel {0} does not exist. It may have been deleted."), FText::FromName(Channel.GetFName())), LOCTEXT("DataChannelDoesNotExistErrorSummaryFmt", "Data Channel DI is accesssinga a Data Channel that doesn't exist."), FNiagaraDataInterfaceFix())
```

<a id="sym-367844"></a>

## UNiagaraDataInterfaceDataChannelWrite::GetFeedback::__anon7244fcd80202

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 770 · function

```
UNiagaraDataInterfaceDataChannelWrite::GetFeedback::__anon7244fcd80202(const TArray<FNiagaraVariableBase>& Parameters)
```

Лямбда AST · строки 770–801

```
769 Захват лямбды — [&]
771 Перебор — for (const FNiagaraVariableBase& FuncParam : Parameters)
773   Объявляет — bool bParamFound = false;
774   Перебор — for (const FNiagaraDataChannelVariable& ChannelVar : ChannelVars)
776     Объявляет — FNiagaraVariable SWCVar(ChannelVar);
779     Если (ChannelVar.GetType().IsEnum() == false)
781       Объявляет — UScriptStruct* ChannelSWCStruct = FNiagaraTypeHelper::GetSWCStruct(ChannelVar.GetType().GetScriptStruct());
782       Если (ChannelSWCStruct)
784         Объявляет — FNiagaraTypeDefinition SWCType(ChannelSWCStruct, FNiagaraTypeDefinition::EAllowUnfriendlyStruct::Deny);
785         Записывает в SWCVar значение FNiagaraVariable(SWCType, ChannelVar.GetName())
789     Если (SWCVar == FuncParam)
791       Записывает в bParamFound значение true
792       Выходит из ближайшего цикла или switch — break;
796   Если (bParamFound == false)
798     Вызывает MissingParams.Add(FuncParam)
```

<a id="sym-367845"></a>

## UNiagaraDataInterfaceDataChannelWrite::ValidateFunction

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 826 · function

```
void UNiagaraDataInterfaceDataChannelWrite::ValidateFunction(const FNiagaraFunctionSignature & Function,TArray<FText> & OutValidationErrors)
```

Передаёт управление Super::ValidateFunction с аргументами Function, OutValidationErrors. Сам вызов записан как отдельная инструкция.

AST · строки 826–834

```
828 Вызывает Super::ValidateFunction(Function, OutValidationErrors)
```

<a id="sym-367846"></a>

## UNiagaraDataInterfaceDataChannelWrite::Equals

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 838 · function

```
bool UNiagaraDataInterfaceDataChannelWrite::Equals(const UNiagaraDataInterface * Other) const
```

AST · строки 838–857

```
840 Если (const UNiagaraDataInterfaceDataChannelWrite* OtherTyped = CastChecked<UNiagaraDataInterfaceDataChannelWrite>(Other))
842   Если (Super::Equals(Other) && AllocationMode == OtherTyped->AllocationMode && AllocationCount == OtherTyped->AllocationCount && bPublishToGame == OtherTyped->bPublishToGame && bPublishToCPU == OtherTyped->bPublishToCPU && bPublishToGPU == OtherTyped->bPublishToGPU && Channel == OtherTyped->Channel && AccessContext == OtherTyped->AccessContext && bOnlyWriteOnceOnSubticks == OtherTyped->bOnlyWriteOnceOnSubticks && bUpdateDestinationDataEveryTick == OtherTyped->bUpdateDestinationDataEveryTick)
853     Возвращает true
856 Возвращает false
```

<a id="sym-367847"></a>

## UNiagaraDataInterfaceDataChannelWrite::SimCacheBeginWrite

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 859 · function

```
UObject * UNiagaraDataInterfaceDataChannelWrite::SimCacheBeginWrite(UObject * SimCache,FNiagaraSystemInstance * NiagaraSystemInstance,const void * OptionalPerInstanceData,FNiagaraSimCacheFeedbackContext & FeedbackContext) const
```

AST · строки 859–881

```
861 Объявляет — UNDIDataChannelWriteSimCacheData* NewSimCacheStorage = NewObject<UNDIDataChannelWriteSimCacheData>(SimCache);
862 Записывает в NewSimCacheStorage->DataInterface значение this
863 Записывает в NewSimCacheStorage->InstanceID значение NiagaraSystemInstance->GetId()
865 Объявляет — const FNiagaraDataInterfaceProxy_DataChannelWrite* RT_Proxy = GetProxyAs<FNiagaraDataInterfaceProxy_DataChannelWrite>();
866 Если (RT_Proxy)
868   Вызывает ENQUEUE_RENDER_COMMAND(NDISimCacheGPUBeginWrite) ( [RT_Proxy, RT_InstanceID = NiagaraSystemInstance->GetId()](FRHICommandListImmediate& RHICmdList) { const FNiagaraDataInterfaceProxy_DataChannelWrite::FInstanceData* InstanceData = RT_Proxy->SystemInstancesToProxyData_RT.Find(RT_InstanceID); if (InstanceData) { InstanceData->bCapturingSimCache = true; } } )
880 Возвращает NewSimCacheStorage
```

<a id="sym-367848"></a>

## UNiagaraDataInterfaceDataChannelWrite::SimCacheBeginWrite::__anon7244fcd80302

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 871 · function

```
UNiagaraDataInterfaceDataChannelWrite::SimCacheBeginWrite::__anon7244fcd80302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 871–877

```
870 Захват лямбды — [RT_Proxy, RT_InstanceID = NiagaraSystemInstance->GetId()]
872 Объявляет — const FNiagaraDataInterfaceProxy_DataChannelWrite::FInstanceData* InstanceData = RT_Proxy->SystemInstancesToProxyData_RT.Find(RT_InstanceID);
873 Если (InstanceData)
875   Записывает в InstanceData->bCapturingSimCache значение true
```

<a id="sym-367849"></a>

## UNiagaraDataInterfaceDataChannelWrite::SimCacheEndWrite

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 883 · function

```
bool UNiagaraDataInterfaceDataChannelWrite::SimCacheEndWrite(UObject * StorageObject) const
```

AST · строки 883–911

```
885 Если (UNDIDataChannelWriteSimCacheData* Storage = Cast<UNDIDataChannelWriteSimCacheData>(StorageObject))
887   Если (Storage->DataInterface)
889     Объявляет — const FNiagaraDataInterfaceProxy_DataChannelWrite* RT_Proxy = Storage->DataInterface->GetProxyAs<FNiagaraDataInterfaceProxy_DataChannelWrite>();
890     Если (RT_Proxy)
892       Вызывает ENQUEUE_RENDER_COMMAND(NDISimCacheGPUBeginWrite) ( [RT_Proxy, RT_InstanceID = Storage->InstanceID](FRHICommandListImmediate& RHICmdList) { const FNiagaraDataInterfaceProxy_DataChannelWrite::FInstanceData* InstanceData = RT_Proxy->SystemInstancesToProxyData_RT.Find(RT_InstanceID); if (InstanceData) { InstanceData->bCapturingSimCache = false; } } )
906   Записывает в Storage->DataInterface значение nullptr
907   Записывает в Storage->InstanceID значение 0
910 Возвращает true
```

<a id="sym-367850"></a>

## UNiagaraDataInterfaceDataChannelWrite::SimCacheEndWrite::__anon7244fcd80402

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 895 · function

```
UNiagaraDataInterfaceDataChannelWrite::SimCacheEndWrite::__anon7244fcd80402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 895–901

```
894 Захват лямбды — [RT_Proxy, RT_InstanceID = Storage->InstanceID]
896 Объявляет — const FNiagaraDataInterfaceProxy_DataChannelWrite::FInstanceData* InstanceData = RT_Proxy->SystemInstancesToProxyData_RT.Find(RT_InstanceID);
897 Если (InstanceData)
899   Записывает в InstanceData->bCapturingSimCache значение false
```

<a id="sym-367851"></a>

## UNiagaraDataInterfaceDataChannelWrite::SimCacheWriteFrame

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 913 · function

```
bool UNiagaraDataInterfaceDataChannelWrite::SimCacheWriteFrame(UObject * StorageObject,int FrameIndex,FNiagaraSystemInstance * SystemInstance,const void * OptionalPerInstanceData,FNiagaraSimCacheFeedbackContext & FeedbackContext) const
```

AST · строки 913–1013

```
915 Если (!Channel || !Channel->Get())
917   Вызывает FeedbackContext.Errors.Add(TEXT("Missing data channel asset for data channel writer DI"))
918   Возвращает false
920 Если (OptionalPerInstanceData == nullptr)
922   Вызывает FeedbackContext.Errors.Add(TEXT("Missing per instance data for data channel writer DI"))
923   Возвращает false
926 Объявляет — UWorld* World = SystemInstance->GetWorld();
927 Если (World == nullptr)
929   Вызывает FeedbackContext.Errors.Add(TEXT("Missing world for data channel writer DI's System Instace."))
930   Возвращает false
934 Объявляет — const FNDIDataChannelWriteInstanceData* InstanceData = static_cast<const FNDIDataChannelWriteInstanceData*>(OptionalPerInstanceData);
935 Если (UNDIDataChannelWriteSimCacheData* Storage = Cast<UNDIDataChannelWriteSimCacheData>(StorageObject))
937   Вызывает ensure(Storage->FrameData.Num() == FrameIndex)
938   Записывает в Storage->DataChannelReference значение Channel.Get()
939   Объявляет — FNDIDataChannelWriteSimCacheFrame& FrameData = Storage->FrameData.AddDefaulted_GetRef();
941   Если (InstanceData->DataChannelData && ShouldPublish())
943     Объявляет — FNiagaraDataChannelGameData GameData(Channel->Get()->GetLayoutInfo());
945     Если (InstanceData->DestinationData && InstanceData->DestinationData->GetNumInstances() > 0)
947       Вызывает GameData.AppendFromDataSet(InstanceData->DestinationData, SystemInstance->GetLWCTile())
950     Объявляет — FNiagaraGpuComputeDispatchInterface* DispatchInterface = FNiagaraGpuComputeDispatchInterface::Get(World);
951     Если (CompiledData.UsedByGPU() && DispatchInterface)
953       Объявляет — const FNiagaraDataInterfaceProxy_DataChannelWrite* RT_Proxy = GetProxyAs<FNiagaraDataInterfaceProxy_DataChannelWrite>();
955       Объявляет — TArray<TSharedPtr<FNiagaraDataBufferReadback, ESPMode::ThreadSafe>> FrameReadbacks;
957       Вызывает ENQUEUE_RENDER_COMMAND(NDISimCacheGPUWriteFrame) ( [RT_Proxy, RT_InstanceID = SystemInstance->GetId(), NDCData_RT = InstanceData->DataChannelData, &FrameReadbacks, DispatchInterface](FRHICommandListImmediate& RHICmdList) { const FNiagaraDataInterfaceProxy_DataChannelWrite::FInstanceData* InstanceData_RT = RT_Proxy->SystemInstancesToProxyData_RT.Find(RT_InstanceID); if (InstanceData_RT) { //Instance data already has a buffer we can use to read back this frame's data.
							for (const FNiagaraDataBufferRef& ReadbackBuffer : InstanceData_RT->PendingSimCacheReadbacks)
							{
								//We enqueue a readback for the data if we're wanting to store in the sim cache TSharedPtr<FNiagaraDataBufferReadback, ESPMode::ThreadSafe>& NewReadback = FrameReadbacks.Add_GetRef(MakeShared<FNiagaraDataBufferReadback, ESPMode::ThreadSafe>()); //TODO: Rework to avoid additional readback. With some refactoring we can just re-use the existing readback if available. NewReadback->EnqueueReadback(RHICmdList, ReadbackBuffer, DispatchInterface->GetGpuReadbackManager(), DispatchInterface->GetGPUInstanceCounterManager()); } InstanceData_RT->PendingSimCacheReadbacks.Reset(); } DispatchInterface->GetGpuReadbackManager()->WaitCompletion(RHICmdList); } )
981       Вызывает FlushRenderingCommands()
983       Перебор — for(TSharedPtr<FNiagaraDataBufferReadback, ESPMode::ThreadSafe>& Readback : FrameReadbacks)
986         Объявляет — FNiagaraDataBuffer* ReadbackBuffer = InstanceData->DataChannelData->GetBufferForCPUWrite();
987         Вызывает Readback->ReadResultsToDataBuffer(ReadbackBuffer)
988         Вызывает GameData.AppendFromDataSet(ReadbackBuffer->UnlockForRead(), SystemInstance->GetLWCTile())
992     Записывает в FrameData.NumElements значение GameData.Num()
993     Перебор — for (const FNiagaraDataChannelVariableBuffer& VarBuffer : GameData.GetVariableBuffers())
995       Объявляет — FNDIDataChannelWriteSimCacheFrameBuffer& FrameBuffer = FrameData.VariableData.AddDefaulted_GetRef();
996       Записывает в FrameBuffer.Size значение VarBuffer.Size
997       Записывает в FrameBuffer.Data значение VarBuffer.Data
999     Объявляет — const FNiagaraDataChannelGameDataLayout& Layout = Channel->Get()->GetLayoutInfo()->GetGameDataLayout();
1000     Перебор — for (const TPair<FNiagaraVariableBase, int32>& VarPair : Layout.VariableIndices)
1002       Записывает в FrameData.VariableData[VarPair.Value].SourceVar значение VarPair.Key
1005     Записывает в FrameData.bVisibleToGame значение bPublishToGame
1006     Записывает в FrameData.bVisibleToCPUSims значение bPublishToCPU
1007     Записывает в FrameData.bVisibleToGPUSims значение bPublishToGPU
1010   Возвращает true
1012 Возвращает false
```

<a id="sym-367852"></a>

## UNiagaraDataInterfaceDataChannelWrite::SimCacheWriteFrame::__anon7244fcd80502

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 960 · function

```
UNiagaraDataInterfaceDataChannelWrite::SimCacheWriteFrame::__anon7244fcd80502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 960–976

```
959 Захват лямбды — [RT_Proxy, RT_InstanceID = SystemInstance->GetId(), NDCData_RT = InstanceData->DataChannelData, &FrameReadbacks, DispatchInterface]
961 Объявляет — const FNiagaraDataInterfaceProxy_DataChannelWrite::FInstanceData* InstanceData_RT = RT_Proxy->SystemInstancesToProxyData_RT.Find(RT_InstanceID);
962 Если (InstanceData_RT)
965   Перебор — for (const FNiagaraDataBufferRef& ReadbackBuffer : InstanceData_RT->PendingSimCacheReadbacks)
968     Объявляет — TSharedPtr<FNiagaraDataBufferReadback, ESPMode::ThreadSafe>& NewReadback = FrameReadbacks.Add_GetRef(MakeShared<FNiagaraDataBufferReadback, ESPMode::ThreadSafe>());
970     Вызывает NewReadback->EnqueueReadback(RHICmdList, ReadbackBuffer, DispatchInterface->GetGpuReadbackManager(), DispatchInterface->GetGPUInstanceCounterManager())
972   Вызывает InstanceData_RT->PendingSimCacheReadbacks.Reset()
975 Вызывает DispatchInterface->GetGpuReadbackManager()->WaitCompletion(RHICmdList)
```

<a id="sym-367853"></a>

## UNiagaraDataInterfaceDataChannelWrite::SimCacheReadFrame

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 1015 · function

```
bool UNiagaraDataInterfaceDataChannelWrite::SimCacheReadFrame(const FNiagaraSimCacheDataInterfaceReadContext & ReadContext)
```

AST · строки 1015–1110

```
1017 Если (Channel == nullptr || Channel->Get() == nullptr)
1019   Возвращает false
1022 Объявляет — FNiagaraSystemInstance* SystemInstance = ReadContext.GetSystemInstance();
1023 Объявляет — UNiagaraDataChannel* NDC = Channel->Get();
1025 Объявляет — FNiagaraDataChannelDataPtr DataChannelData;
1026 Если (FNiagaraWorldManager* WorldMan = FNiagaraWorldManager::Get(SystemInstance->GetWorld()))
1028   Если (UNiagaraDataChannelHandler* Handler = WorldMan->GetDataChannelManager().FindDataChannelHandler(NDC))
1030     Если (AccessContext.IsValid() && AccessContext.GetScriptStruct() != FNDCAccessContextLegacy::StaticStruct())
1032       Объявляет — FNDCAccessContextInst& TransientAccessContext = NDC->GetTransientAccessContext();
1033       Записывает в TransientAccessContext значение AccessContext
1034       Объявляет — FNDCAccessContextBase& TypedContext = TransientAccessContext.GetChecked<FNDCAccessContextBase>();
1035       Записывает в TypedContext.OwningComponent значение SystemInstance->GetAttachComponent()
1036       Записывает в DataChannelData значение Handler->FindData(TransientAccessContext, ENiagaraResourceAccess::WriteOnly)
1038     Иначе
1040       Объявляет — FNiagaraDataChannelSearchParameters SearchParams(SystemInstance->GetAttachComponent());
1041       Записывает в DataChannelData значение Handler->FindData(SearchParams, ENiagaraResourceAccess::WriteOnly)
1045 Если (!DataChannelData.IsValid())
1047   Возвращает false
1050 Если (UNDIDataChannelWriteSimCacheData* Storage = ReadContext.GetOptionalStorageObject<UNDIDataChannelWriteSimCacheData>())
1052   Объявляет — const int32 FrameIndex = ReadContext.GetFrameIndexA();
1053   Если (Storage->FrameData.IsValidIndex(FrameIndex))
1055     Объявляет — FNDIDataChannelWriteSimCacheFrame& Frame = Storage->FrameData[FrameIndex];
1056     Объявляет — FNiagaraDataChannelPublishRequest PublishRequest;
1057     Записывает в PublishRequest.bVisibleToGame значение Frame.bVisibleToGame
1058     Записывает в PublishRequest.bVisibleToCPUSims значение Frame.bVisibleToCPUSims
1059     Записывает в PublishRequest.bVisibleToGPUSims значение Frame.bVisibleToGPUSims
1060     Ветка препроцессора — #if WITH_NIAGARA_DEBUGGER
1061       Записывает в PublishRequest.DebugSource значение FString::Format(TEXT("{0} (Sim cache {1})"), {SystemInstance->GetSystem()->GetName(), GetPathNameSafe(Storage->GetOuter())})
1064     Записывает в PublishRequest.GameData значение MakeShared<FNiagaraDataChannelGameData>(NDC->GetLayoutInfo())
1065     Вызывает PublishRequest.GameData->SetNum(Frame.NumElements)
1066     Записывает в PublishRequest.LwcTile значение ReadContext.GetLWCTileA()
1068     Если (ReadContext.ShouldRebaseData(true))
1070       Объявляет — const FNiagaraTypeDefinition& PositionTypeDef = FNiagaraTypeDefinition::GetPositionDef();
1071       Цикл — for (int32 i = 0; i < Frame.VariableData.Num(); ++i)
1073         Объявляет — const FNDIDataChannelWriteSimCacheFrameBuffer& Buffer = Frame.VariableData[i];
1074         Если (Buffer.SourceVar.GetType() == PositionTypeDef)
1076           Вызывает check(Buffer.Size == sizeof(FVector))
1079           Объявляет — TArray<uint8> TempData;
1080           Вызывает TempData.AddUninitialized(Buffer.Data.Num())
1081           Цикл — for (int32 Element=0; Element < Frame.NumElements; ++Element)
1083             Объявляет — FVector Position;
1084             Вызывает FMemory::Memcpy(&Position, Buffer.Data.GetData() + (sizeof(FVector) * Element), sizeof(FVector))
1085             Записывает в Position значение ReadContext.GetRebaseTransformA().TransformPosition(Position)
1086             Вызывает FMemory::Memcpy(TempData.GetData() + (sizeof(FVector) * Element), &Position, sizeof(FVector))
1088           Вызывает PublishRequest.GameData->SetFromSimCache(Buffer.SourceVar, TempData, sizeof(FVector))
1090         Иначе
1092           Вызывает PublishRequest.GameData->SetFromSimCache(Buffer.SourceVar, Buffer.Data, Buffer.Size)
1096     Иначе
1098       Цикл — for (int32 i = 0; i < Frame.VariableData.Num(); ++i)
1100         Объявляет — const FNDIDataChannelWriteSimCacheFrameBuffer& Buffer = Frame.VariableData[i];
1101         Вызывает PublishRequest.GameData->SetFromSimCache(Buffer.SourceVar, Buffer.Data, Buffer.Size)
1105     Вызывает DataChannelData->Publish(PublishRequest)
1106     Возвращает true
1109 Возвращает false
```

<a id="sym-367854"></a>

## UNiagaraDataInterfaceDataChannelWrite::SimCachePostReadFrame

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 1112 · function

```
void UNiagaraDataInterfaceDataChannelWrite::SimCachePostReadFrame(void * OptionalPerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

AST · строки 1112–1115

```
1113 Пустое тело функции.
```

<a id="sym-367855"></a>

## UNiagaraDataInterfaceDataChannelWrite::SimCacheCompareFrame

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 1117 · function

```
bool UNiagaraDataInterfaceDataChannelWrite::SimCacheCompareFrame(const UObject * LhsStorageObject,const UObject * RhsStorageObject,int FrameIndex,TOptional<float> Tolerance,FString & OutErrors) const
```

AST · строки 1117–1172

```
1119 Объявляет — const UNDIDataChannelWriteSimCacheData* Storage1 = Cast<const UNDIDataChannelWriteSimCacheData>(LhsStorageObject);
1120 Объявляет — const UNDIDataChannelWriteSimCacheData* Storage2 = Cast<const UNDIDataChannelWriteSimCacheData>(RhsStorageObject);
1122 Если (Storage1 == nullptr && Storage2 == nullptr)
1124   Возвращает true
1126 Если (Storage1 == nullptr || Storage2 == nullptr)
1128   Записывает в OutErrors значение TEXT("Recevied nullptr storage object for comparison")
1129   Возвращает false
1131 Если (Storage1->DataChannelReference != Storage2->DataChannelReference)
1133   Записывает в OutErrors значение TEXT("Different source data channel assets")
1134   Возвращает false
1136 Если (Storage1->FrameData.Num() != Storage2->FrameData.Num())
1138   Записывает в OutErrors значение FString::Format(TEXT("Different frame data count. {0} vs {1}"), {Storage1->FrameData.Num(), Storage2->FrameData.Num()})
1139   Возвращает false
1142 Объявляет — bool bEqual = true;
1143 Цикл — for (int i = 0; i < Storage1->FrameData.Num(); i++)
1145   Объявляет — const FNDIDataChannelWriteSimCacheFrame& Frame1 = Storage1->FrameData[i];
1146   Объявляет — const FNDIDataChannelWriteSimCacheFrame& Frame2 = Storage2->FrameData[i];
1148   Если (Frame1.NumElements != Frame2.NumElements)
1150     Записывает в bEqual значение false
1151     Обновляет OutErrors операцией += с FString::Format(TEXT("Frame {0}: different number of elements in data channel store, {1} vs {2}\n"), {i, Frame1.NumElements, Frame2.NumElements})
1153   Иначе
1153     Если (Frame1.VariableData.Num() != Frame2.VariableData.Num())
1155       Записывает в bEqual значение false
1156       Обновляет OutErrors операцией += с FString::Format(TEXT("Frame {0}: different number of variables in data channel store, {1} vs {2}\n"), {i, Frame1.VariableData.Num(), Frame2.VariableData.Num()})
1158     Иначе
1160       Цикл — for (int k = 0; k < Frame1.VariableData.Num(); k++)
1162         Объявляет — const FNDIDataChannelWriteSimCacheFrameBuffer& Buffer1 = Frame1.VariableData[k];
1163         Объявляет — const FNDIDataChannelWriteSimCacheFrameBuffer& Buffer2 = Frame2.VariableData[k];
1164         Если (Buffer1.SourceVar != Buffer2.SourceVar || Buffer1.Data != Buffer2.Data)
1166           Обновляет OutErrors операцией += с FString::Format(TEXT("Frame {0}: different buffers in data channel store for source var {1}\n"), {i, *Buffer1.SourceVar.GetName().ToString()})
1171 Возвращает bEqual
```

<a id="sym-367856"></a>

## UNiagaraDataInterfaceDataChannelWrite::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 1174 · function

```
bool UNiagaraDataInterfaceDataChannelWrite::CopyToInternal(UNiagaraDataInterface * Destination) const
```

AST · строки 1174–1197

```
1176 Если (!Super::CopyToInternal(Destination))
1178   Возвращает false
1181 Если (UNiagaraDataInterfaceDataChannelWrite* DestTyped = CastChecked<UNiagaraDataInterfaceDataChannelWrite>(Destination))
1183   Записывает в DestTyped->AllocationMode значение AllocationMode
1184   Записывает в DestTyped->AllocationCount значение AllocationCount
1185   Записывает в DestTyped->bPublishToGame значение bPublishToGame
1186   Записывает в DestTyped->bPublishToCPU значение bPublishToCPU
1187   Записывает в DestTyped->bPublishToGPU значение bPublishToGPU
1188   Записывает в DestTyped->Channel значение Channel
1189   Записывает в DestTyped->AccessContext значение AccessContext
1190   Записывает в DestTyped->CompiledData значение CompiledData
1191   Записывает в DestTyped->bUpdateDestinationDataEveryTick значение bUpdateDestinationDataEveryTick
1192   Записывает в DestTyped->bOnlyWriteOnceOnSubticks значение bOnlyWriteOnceOnSubticks
1193   Возвращает true
1196 Возвращает false
```

<a id="sym-367857"></a>

## UNiagaraDataInterfaceDataChannelWrite::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 1200 · function

```
void UNiagaraDataInterfaceDataChannelWrite::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

AST · строки 1200–1206

```
1202 Вызывает OutFunctions.Add(NDIDataChannelWriteLocal::GetFunctionSig_Num())
1204 Вызывает OutFunctions.Add(NDIDataChannelWriteLocal::GetFunctionSig_Write())
1205 Вызывает OutFunctions.Add(NDIDataChannelWriteLocal::GetFunctionSig_Append())
```

<a id="sym-367858"></a>

## UNiagaraDataInterfaceDataChannelWrite::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 1209 · function

```
void UNiagaraDataInterfaceDataChannelWrite::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

AST · строки 1209–1236

```
1211 Если (BindingInfo.Name == NDIDataChannelWriteLocal::GetFunctionSig_Num().Name)
1213   Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceDataChannelWrite::Num)
1219 Иначе
1221   Объявляет — int32 FuncIndex = CompiledData.FindFunctionInfoIndex(BindingInfo.Name, BindingInfo.VariadicInputs, BindingInfo.VariadicOutputs);
1222   Если (BindingInfo.Name == NDIDataChannelWriteLocal::GetFunctionSig_Write().Name)
1224     Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceDataChannelWrite::Write, FuncIndex)
1226   Иначе
1227     Если (BindingInfo.Name == NDIDataChannelWriteLocal::GetFunctionSig_Append().Name)
1229       Вызывает OutFunc.BindUObject(this, &UNiagaraDataInterfaceDataChannelWrite::Append, FuncIndex)
1231     Иначе
1233       Вызывает UE_LOGF(LogTemp, Display, "Could not find data interface external function in %ls. Received Name: %ls", *GetPathNameSafe(this), *BindingInfo.Name.ToString())
```

<a id="sym-367859"></a>

## UNiagaraDataInterfaceDataChannelWrite::InitAccessContext

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 1238 · function

```
void UNiagaraDataInterfaceDataChannelWrite::InitAccessContext()
```

AST · строки 1238–1258

```
1240 Объявляет — UNiagaraDataChannel* NDC = Channel ? Channel->Get() : nullptr;
1241 Если (NDC)
1243   Объявляет — const UScriptStruct* CtxStruct = NDC->GetAccessContextType().Get();
1245   Если (CtxStruct == FNDCAccessContextLegacy::StaticStruct())
1247     Вызывает AccessContext.Reset()
1249   Иначе
1249     Если (AccessContext.IsValid() == false || CtxStruct != AccessContext.GetScriptStruct())
1251       Вызывает AccessContext.Init(NDC->GetAccessContextType())
1254 Иначе
1256   Вызывает AccessContext.Reset()
```

<a id="sym-367860"></a>

## UNiagaraDataInterfaceDataChannelWrite::Num

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 1260 · function

```
void UNiagaraDataInterfaceDataChannelWrite::Num(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1260–1277

```
1262 Объявляет — VectorVM::FUserPtrHandler<FNDIDataChannelWriteInstanceData> InstData(Context);
1264 Объявляет — FNDIOutputParam<int32> OutNum(Context);
1266 Объявляет — FNiagaraDataBuffer* Buffer = InstData->DestinationData;
1267 Объявляет — int32 Num = 0;
1268 Если (Buffer && INiagaraModule::DataChannelsEnabled())
1270   Записывает в Num значение (int32)Buffer->GetNumInstancesAllocated()
1273 Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1275   Вызывает OutNum.SetAndAdvance(Num)
```

<a id="sym-367861"></a>

## UNiagaraDataInterfaceDataChannelWrite::Allocate

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 1279 · function

```
void UNiagaraDataInterfaceDataChannelWrite::Allocate(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1279–1298

```
1281 Объявляет — VectorVM::FUserPtrHandler<FNDIDataChannelWriteInstanceData> InstData(Context);
1283 Объявляет — FNDIInputParam<FNiagaraEmitterID> InEmitterID(Context);
1284 Объявляет — FNDIInputParam<int32> InAllocationCount(Context);
1286 Вызывает check(Context.GetNumInstances() == 1)
1288 Объявляет — uint32 Count = InAllocationCount.GetAndAdvance();
1291 Обновляет InstData->DynamicAllocationCount операцией += с Count
1294 Если (InstData->DestinationData)
1296   Вызывает InstData->DestinationData->Allocate(Count, true)
```

<a id="sym-367862"></a>

## UNiagaraDataInterfaceDataChannelWrite::Write

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 1300 · function

```
void UNiagaraDataInterfaceDataChannelWrite::Write(FVectorVMExternalFunctionContext & Context,int32 FuncIdx)
```

AST · строки 1300–1414

```
1302 Вызывает SCOPE_CYCLE_COUNTER(STAT_NDIDataChannelWrite_Write)
1303 Объявляет — VectorVM::FUserPtrHandler<FNDIDataChannelWriteInstanceData> InstData(Context);
1304 Объявляет — FNDIInputParam<FNiagaraBool> InEmit(Context);
1305 Объявляет — FNDIInputParam<int32> InIndex(Context);
1307 Объявляет — const FNDIDataChannel_FunctionToDataSetBinding* BindingInfo = InstData->FunctionToDatSetBindingInfo.IsValidIndex(FuncIdx) ? InstData->FunctionToDatSetBindingInfo[FuncIdx].Get() : nullptr;
1308 Объявляет — FNDIVariadicInputHandler<16> VariadicInputs(Context, BindingInfo);
1310 Объявляет — FNDIOutputParam<FNiagaraBool> OutSuccess(Context);
1312 Объявляет — std::atomic<uint32>& AtomicNumInstances = InstData->AtomicNumInstances;
1313 Объявляет — bool bProcessCurrentTick = true;
1314 Если (bOnlyWriteOnceOnSubticks && InstData->Owner)
1316   Объявляет — const FNiagaraTickInfo& TickInfo = InstData->Owner->GetSystemSimulation()->GetTickInfo();
1317   Записывает в bProcessCurrentTick значение TickInfo.TickNumber == TickInfo.TickCount - 1
1320 Объявляет — bool bAllFailedFallback = true;
1321 Если (InstData->DestinationData && BindingInfo && INiagaraModule::DataChannelsEnabled() && bProcessCurrentTick)
1323   Если (FNiagaraDataBuffer* Data = InstData->DestinationData)
1325     Записывает в bAllFailedFallback значение false
1326     Объявляет — int32 MaxLocalIndex = INDEX_NONE;
1327     Объявляет — int32 NumAllocated = IntCastChecked<int32>(Data->GetNumInstancesAllocated());
1328     Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1330       Объявляет — int32 Index = InIndex.GetAndAdvance();
1331       Объявляет — bool bEmit = InEmit.GetAndAdvance() && Index >= 0 && Index < NumAllocated;
1333       Если (!bEmit)
1335         Вызывает VariadicInputs.Advance(1)
1336         Если (OutSuccess.IsValid())
1338           Вызывает OutSuccess.SetAndAdvance(false)
1340         Переходит к следующей итерации — continue;
1343       Записывает в MaxLocalIndex значение FMath::Max(Index, MaxLocalIndex)
1345       Объявляет — bool bAllWritesSuccess = true;
1349       Объявляет — auto FloatFunc = [Data, Index, &bAllWritesSuccess](const FNDIDataChannelRegisterBinding& VMBinding, FNDIInputParam<float>& FloatData) { if (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE) { *Data->GetInstancePtrFloat(VMBinding.GetDataSetRegisterIndex(), Index) = FloatData.GetAndAdvance(); } else { bAllWritesSuccess = false; } };
1360       Объявляет — auto IntFunc = [Data, Index, &bAllWritesSuccess](const FNDIDataChannelRegisterBinding& VMBinding, FNDIInputParam<int32>& IntData) { if (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE) { *Data->GetInstancePtrInt32(VMBinding.GetDataSetRegisterIndex(), Index) = IntData.GetAndAdvance(); } else { bAllWritesSuccess = false; } };
1371       Объявляет — auto HalfFunc = [Data, Index, &bAllWritesSuccess](const FNDIDataChannelRegisterBinding& VMBinding, FNDIInputParam<FFloat16>& HalfData) { if (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE) { *Data->GetInstancePtrHalf(VMBinding.GetDataSetRegisterIndex(), Index) = HalfData.GetAndAdvance(); } else { bAllWritesSuccess = false; } };
1383       Объявляет — bool bFinalSuccess = VariadicInputs.Process(bEmit, 1, BindingInfo, FloatFunc, IntFunc, HalfFunc) && bAllWritesSuccess;
1385       Если (OutSuccess.IsValid())
1387         Вызывает OutSuccess.SetAndAdvance(bFinalSuccess)
1391     Если (MaxLocalIndex != INDEX_NONE)
1394       Объявляет — uint32 CurrNumInstances = AtomicNumInstances;
1395       Объявляет — uint32 MaxLocalNumInstances = MaxLocalIndex + 1;
1396       Цикл с условием — while (CurrNumInstances < MaxLocalNumInstances && !AtomicNumInstances.compare_exchange_weak(CurrNumInstances, MaxLocalNumInstances))
1398         Записывает в CurrNumInstances значение AtomicNumInstances
1404 Если (bAllFailedFallback)
1406   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1408     Если (OutSuccess.IsValid())
1410       Вызывает OutSuccess.SetAndAdvance(false)
```

<a id="sym-367863"></a>

## UNiagaraDataInterfaceDataChannelWrite::Write::__anon7244fcd80602

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 1350 · function

```
UNiagaraDataInterfaceDataChannelWrite::Write::__anon7244fcd80602(const FNDIDataChannelRegisterBinding& VMBinding, FNDIInputParam<float>& FloatData)
```

Лямбда AST · строки 1350–1359

```
1349 Захват лямбды — [Data, Index, &bAllWritesSuccess]
1351 Если (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE)
1353   Записывает в *Data->GetInstancePtrFloat(VMBinding.GetDataSetRegisterIndex(), Index) значение FloatData.GetAndAdvance()
1355 Иначе
1357   Записывает в bAllWritesSuccess значение false
```

<a id="sym-367864"></a>

## UNiagaraDataInterfaceDataChannelWrite::Write::__anon7244fcd80702

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 1361 · function

```
UNiagaraDataInterfaceDataChannelWrite::Write::__anon7244fcd80702(const FNDIDataChannelRegisterBinding& VMBinding, FNDIInputParam<int32>& IntData)
```

Лямбда AST · строки 1361–1370

```
1360 Захват лямбды — [Data, Index, &bAllWritesSuccess]
1362 Если (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE)
1364   Записывает в *Data->GetInstancePtrInt32(VMBinding.GetDataSetRegisterIndex(), Index) значение IntData.GetAndAdvance()
1366 Иначе
1368   Записывает в bAllWritesSuccess значение false
```

<a id="sym-367865"></a>

## UNiagaraDataInterfaceDataChannelWrite::Write::__anon7244fcd80802

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 1372 · function

```
UNiagaraDataInterfaceDataChannelWrite::Write::__anon7244fcd80802(const FNDIDataChannelRegisterBinding& VMBinding, FNDIInputParam<FFloat16>& HalfData)
```

Лямбда AST · строки 1372–1381

```
1371 Захват лямбды — [Data, Index, &bAllWritesSuccess]
1373 Если (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE)
1375   Записывает в *Data->GetInstancePtrHalf(VMBinding.GetDataSetRegisterIndex(), Index) значение HalfData.GetAndAdvance()
1377 Иначе
1379   Записывает в bAllWritesSuccess значение false
```

<a id="sym-367866"></a>

## UNiagaraDataInterfaceDataChannelWrite::Append

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 1416 · function

```
void UNiagaraDataInterfaceDataChannelWrite::Append(FVectorVMExternalFunctionContext & Context,int32 FuncIdx)
```

AST · строки 1416–1626

```
1418 Вызывает SCOPE_CYCLE_COUNTER(STAT_NDIDataChannelWrite_Append)
1419 Объявляет — VectorVM::FUserPtrHandler<FNDIDataChannelWriteInstanceData> InstData(Context);
1420 Объявляет — FNDIInputParam<FNiagaraBool> InEmit(Context);
1422 Объявляет — const FNDIDataChannel_FunctionToDataSetBinding* BindingInfo = InstData->FunctionToDatSetBindingInfo.IsValidIndex(FuncIdx) ? InstData->FunctionToDatSetBindingInfo[FuncIdx].Get() : nullptr;
1423 Объявляет — FNDIVariadicInputHandler<16> VariadicInputs(Context, BindingInfo);
1425 Объявляет — FNDIOutputParam<FNiagaraBool> OutSuccess(Context);
1427 Объявляет — std::atomic<uint32>& AtomicNumInstances = InstData->AtomicNumInstances;
1429 Объявляет — bool bProcessCurrentTick = true;
1430 Если (bOnlyWriteOnceOnSubticks && InstData->Owner)
1432   Объявляет — const FNiagaraTickInfo& TickInfo = InstData->Owner->GetSystemSimulation()->GetTickInfo();
1433   Записывает в bProcessCurrentTick значение TickInfo.TickNumber == TickInfo.TickCount - 1
1436 Объявляет — bool bAllFailedFallback = true;
1437 Если (InstData->DestinationData && BindingInfo && INiagaraModule::DataChannelsEnabled() && bProcessCurrentTick)
1439   Если (FNiagaraDataBuffer* Data = InstData->DestinationData)
1444     Объявляет — uint32 LocalNumToEmit = 0;
1445     Если (InEmit.IsConstant())
1447       Объявляет — bool bEmit = InEmit.GetAndAdvance();
1448       Записывает в LocalNumToEmit значение bEmit ? Context.GetNumInstances() : 0
1450     Иначе
1452       Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1454         Если (InEmit.GetAndAdvance())
1456           Операция — ++LocalNumToEmit
1461     Если (LocalNumToEmit > 0)
1463       Объявляет — uint32 NumAllocated = Data->GetNumInstancesAllocated();
1464       Вызывает InEmit.Reset()
1467       Объявляет — uint32 CurrNumInstances = AtomicNumInstances.fetch_add(LocalNumToEmit);
1469       Записывает в bAllFailedFallback значение false
1471       Объявляет — bool bEmitAll = LocalNumToEmit == Context.GetNumInstances();
1473       Если (bEmitAll)
1476         Объявляет — uint32 MaxWriteCount = NumAllocated - FMath::Min(CurrNumInstances, NumAllocated);
1477         Записывает в LocalNumToEmit значение FMath::Min(LocalNumToEmit, MaxWriteCount)
1480         Объявляет — bool bAllWritesSuccess = true;
1481         Объявляет — uint32 Index = CurrNumInstances;
1482         Объявляет — auto FloatFunc = [Data, Index, LocalNumToEmit, &bAllWritesSuccess](const FNDIDataChannelRegisterBinding& VMBinding, FNDIInputParam<float>& FloatData) { if (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE) { float* Dest = Data->GetInstancePtrFloat(VMBinding.GetDataSetRegisterIndex(), Index); if (FloatData.IsConstant()) { float Value = FloatData.GetAndAdvance(); for(uint32 i=0; i<LocalNumToEmit; ++i){ Dest[i] = Value; } } else { const float* Src = FloatData.Data.GetDest(); FMemory::Memcpy(Dest, Src, LocalNumToEmit * sizeof(float)); } } else { bAllWritesSuccess = false; } };
1503         Объявляет — auto IntFunc = [Data, Index, LocalNumToEmit, &bAllWritesSuccess](const FNDIDataChannelRegisterBinding& VMBinding, FNDIInputParam<int32>& IntData) { if (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE) { int32* Dest = Data->GetInstancePtrInt32(VMBinding.GetDataSetRegisterIndex(), Index); if (IntData.IsConstant()) { int32 Value = IntData.GetAndAdvance(); for (uint32 i = 0; i < LocalNumToEmit; ++i) { Dest[i] = Value; } } else { const int32* Src = IntData.Data.GetDest(); FMemory::Memcpy(Dest, Src, LocalNumToEmit * sizeof(int32)); } } else { bAllWritesSuccess = false; } };
1524         Объявляет — auto HalfFunc = [Data, Index, LocalNumToEmit, &bAllWritesSuccess](const FNDIDataChannelRegisterBinding& VMBinding, FNDIInputParam<FFloat16>& HalfData) { if (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE) { FFloat16* Dest = Data->GetInstancePtrHalf(VMBinding.GetDataSetRegisterIndex(), Index); if (HalfData.IsConstant()) { FFloat16 Value = HalfData.GetAndAdvance(); for (uint32 i = 0; i < LocalNumToEmit; ++i) { Dest[i] = Value; } } else { const FFloat16* Src = HalfData.Data.GetDest(); FMemory::Memcpy(Dest, Src, LocalNumToEmit * sizeof(FFloat16)); } } else { bAllWritesSuccess = false; } };
1546         Объявляет — bool bFinalSuccess = VariadicInputs.Process(true, Context.GetNumInstances(), BindingInfo, FloatFunc, IntFunc, HalfFunc) && bAllWritesSuccess;
1548         Если (OutSuccess.IsValid())
1550           Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1552             Вызывает OutSuccess.SetAndAdvance(bFinalSuccess)
1556       Иначе
1558         Цикл — for (int32 i = 0; i < Context.GetNumInstances() && CurrNumInstances < NumAllocated; ++i)
1560           Объявляет — uint32 Index = CurrNumInstances;
1562           Объявляет — bool bEmit = InEmit.GetAndAdvance();
1563           Объявляет — bool bAllWritesSuccess = true;
1565           Если (bEmit)
1567             Операция — ++CurrNumInstances
1570           Объявляет — auto FloatFunc = [Data, Index, &bAllWritesSuccess](const FNDIDataChannelRegisterBinding& VMBinding, FNDIInputParam<float>& FloatData) { if (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE) { *Data->GetInstancePtrFloat(VMBinding.GetDataSetRegisterIndex(), Index) = FloatData.GetAndAdvance(); } else { bAllWritesSuccess = false; } };
1581           Объявляет — auto IntFunc = [Data, Index, &bAllWritesSuccess](const FNDIDataChannelRegisterBinding& VMBinding, FNDIInputParam<int32>& IntData) { if (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE) { *Data->GetInstancePtrInt32(VMBinding.GetDataSetRegisterIndex(), Index) = IntData.GetAndAdvance(); } else { bAllWritesSuccess = false; } };
1592           Объявляет — auto HalfFunc = [Data, Index, &bAllWritesSuccess](const FNDIDataChannelRegisterBinding& VMBinding, FNDIInputParam<FFloat16>& HalfData) { if (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE) { *Data->GetInstancePtrHalf(VMBinding.GetDataSetRegisterIndex(), Index) = HalfData.GetAndAdvance(); } else { bAllWritesSuccess = false; } };
1604           Объявляет — bool bFinalSuccess = VariadicInputs.Process(bEmit, 1, BindingInfo, FloatFunc, IntFunc, HalfFunc) && bAllWritesSuccess;
1606           Если (OutSuccess.IsValid())
1608             Вызывает OutSuccess.SetAndAdvance(bFinalSuccess)
1616 Если (bAllFailedFallback)
1618   Цикл — for (int32 i = 0; i < Context.GetNumInstances(); ++i)
1620     Если (OutSuccess.IsValid())
1622       Вызывает OutSuccess.SetAndAdvance(false)
```

<a id="sym-367867"></a>

## UNiagaraDataInterfaceDataChannelWrite::Append::__anon7244fcd80902

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 1483 · function

```
UNiagaraDataInterfaceDataChannelWrite::Append::__anon7244fcd80902(const FNDIDataChannelRegisterBinding& VMBinding, FNDIInputParam<float>& FloatData)
```

Лямбда AST · строки 1483–1502

```
1482 Захват лямбды — [Data, Index, LocalNumToEmit, &bAllWritesSuccess]
1484 Если (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE)
1486   Объявляет — float* Dest = Data->GetInstancePtrFloat(VMBinding.GetDataSetRegisterIndex(), Index);
1487   Если (FloatData.IsConstant())
1489     Объявляет — float Value = FloatData.GetAndAdvance();
1490     Цикл — for(uint32 i=0; i<LocalNumToEmit; ++i)
1490       Записывает в Dest[i] значение Value
1492   Иначе
1494     Объявляет — const float* Src = FloatData.Data.GetDest();
1495     Вызывает FMemory::Memcpy(Dest, Src, LocalNumToEmit * sizeof(float))
1498 Иначе
1500   Записывает в bAllWritesSuccess значение false
```

<a id="sym-367868"></a>

## UNiagaraDataInterfaceDataChannelWrite::Append::__anon7244fcd80a02

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 1504 · function

```
UNiagaraDataInterfaceDataChannelWrite::Append::__anon7244fcd80a02(const FNDIDataChannelRegisterBinding& VMBinding, FNDIInputParam<int32>& IntData)
```

Лямбда AST · строки 1504–1523

```
1503 Захват лямбды — [Data, Index, LocalNumToEmit, &bAllWritesSuccess]
1505 Если (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE)
1507   Объявляет — int32* Dest = Data->GetInstancePtrInt32(VMBinding.GetDataSetRegisterIndex(), Index);
1508   Если (IntData.IsConstant())
1510     Объявляет — int32 Value = IntData.GetAndAdvance();
1511     Цикл — for (uint32 i = 0; i < LocalNumToEmit; ++i)
1511       Записывает в Dest[i] значение Value
1513   Иначе
1515     Объявляет — const int32* Src = IntData.Data.GetDest();
1516     Вызывает FMemory::Memcpy(Dest, Src, LocalNumToEmit * sizeof(int32))
1519 Иначе
1521   Записывает в bAllWritesSuccess значение false
```

<a id="sym-367869"></a>

## UNiagaraDataInterfaceDataChannelWrite::Append::__anon7244fcd80b02

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 1525 · function

```
UNiagaraDataInterfaceDataChannelWrite::Append::__anon7244fcd80b02(const FNDIDataChannelRegisterBinding& VMBinding, FNDIInputParam<FFloat16>& HalfData)
```

Лямбда AST · строки 1525–1544

```
1524 Захват лямбды — [Data, Index, LocalNumToEmit, &bAllWritesSuccess]
1526 Если (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE)
1528   Объявляет — FFloat16* Dest = Data->GetInstancePtrHalf(VMBinding.GetDataSetRegisterIndex(), Index);
1529   Если (HalfData.IsConstant())
1531     Объявляет — FFloat16 Value = HalfData.GetAndAdvance();
1532     Цикл — for (uint32 i = 0; i < LocalNumToEmit; ++i)
1532       Записывает в Dest[i] значение Value
1534   Иначе
1536     Объявляет — const FFloat16* Src = HalfData.Data.GetDest();
1537     Вызывает FMemory::Memcpy(Dest, Src, LocalNumToEmit * sizeof(FFloat16))
1540 Иначе
1542   Записывает в bAllWritesSuccess значение false
```

<a id="sym-367870"></a>

## UNiagaraDataInterfaceDataChannelWrite::Append::__anon7244fcd80c02

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 1571 · function

```
UNiagaraDataInterfaceDataChannelWrite::Append::__anon7244fcd80c02(const FNDIDataChannelRegisterBinding& VMBinding, FNDIInputParam<float>& FloatData)
```

Лямбда AST · строки 1571–1580

```
1570 Захват лямбды — [Data, Index, &bAllWritesSuccess]
1572 Если (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE)
1574   Записывает в *Data->GetInstancePtrFloat(VMBinding.GetDataSetRegisterIndex(), Index) значение FloatData.GetAndAdvance()
1576 Иначе
1578   Записывает в bAllWritesSuccess значение false
```

<a id="sym-367871"></a>

## UNiagaraDataInterfaceDataChannelWrite::Append::__anon7244fcd80d02

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 1582 · function

```
UNiagaraDataInterfaceDataChannelWrite::Append::__anon7244fcd80d02(const FNDIDataChannelRegisterBinding& VMBinding, FNDIInputParam<int32>& IntData)
```

Лямбда AST · строки 1582–1591

```
1581 Захват лямбды — [Data, Index, &bAllWritesSuccess]
1583 Если (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE)
1585   Записывает в *Data->GetInstancePtrInt32(VMBinding.GetDataSetRegisterIndex(), Index) значение IntData.GetAndAdvance()
1587 Иначе
1589   Записывает в bAllWritesSuccess значение false
```

<a id="sym-367872"></a>

## UNiagaraDataInterfaceDataChannelWrite::Append::__anon7244fcd80e02

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 1593 · function

```
UNiagaraDataInterfaceDataChannelWrite::Append::__anon7244fcd80e02(const FNDIDataChannelRegisterBinding& VMBinding, FNDIInputParam<FFloat16>& HalfData)
```

Лямбда AST · строки 1593–1602

```
1592 Захват лямбды — [Data, Index, &bAllWritesSuccess]
1594 Если (VMBinding.GetDataSetRegisterIndex() != INDEX_NONE)
1596   Записывает в *Data->GetInstancePtrHalf(VMBinding.GetDataSetRegisterIndex(), Index) значение HalfData.GetAndAdvance()
1598 Иначе
1600   Записывает в bAllWritesSuccess значение false
```

<a id="sym-367873"></a>

## UNiagaraDataInterfaceDataChannelWrite::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 1629 · function

```
bool UNiagaraDataInterfaceDataChannelWrite::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

AST · строки 1629–1640

```
1631 Объявляет — bool bSuccess = Super::AppendCompileHash(InVisitor);
1632 Обновляет bSuccess операцией &= с InVisitor->UpdateShaderFile(NDIDataChannelWriteLocal::CommonShaderFile)
1633 Обновляет bSuccess операцией &= с InVisitor->UpdateShaderFile(NDIDataChannelWriteLocal::TemplateShaderFile_Common)
1634 Обновляет bSuccess операцией &= с InVisitor->UpdateShaderFile(NDIDataChannelWriteLocal::TemplateShaderFile_WriteCommon)
1636 Обновляет bSuccess операцией &= с InVisitor->UpdateShaderFile(NDIDataChannelWriteLocal::TemplateShaderFile_Append)
1638 Обновляет bSuccess операцией &= с InVisitor->UpdateShaderParameters<NDIDataChannelWriteLocal::FShaderParameters>()
1639 Возвращает bSuccess
```

<a id="sym-367874"></a>

## UNiagaraDataInterfaceDataChannelWrite::GetCommonHLSL

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 1642 · function

```
void UNiagaraDataInterfaceDataChannelWrite::GetCommonHLSL(FString & OutHLSL)
```

AST · строки 1642–1646

```
1644 Вызывает Super::GetCommonHLSL(OutHLSL)
1645 Вызывает OutHLSL.Appendf(TEXT("#include \"%s\"\n"), NDIDataChannelWriteLocal::CommonShaderFile)
```

<a id="sym-367875"></a>

## UNiagaraDataInterfaceDataChannelWrite::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 1648 · function

```
bool UNiagaraDataInterfaceDataChannelWrite::GetFunctionHLSL(const FNiagaraDataInterfaceHlslGenerationContext & HlslGenContext,FString & OutHLSL)
```

AST · строки 1648–1653

```
1650 Возвращает HlslGenContext.GetFunctionInfo().DefinitionName == GET_FUNCTION_NAME_CHECKED(UNiagaraDataInterfaceDataChannelWrite, Num) || //HlslGenContext.GetFunctionInfo().DefinitionName == GET_FUNCTION_NAME_CHECKED(UNiagaraDataInterfaceDataChannelWrite, Write) || HlslGenContext.GetFunctionInfo().DefinitionName == GET_FUNCTION_NAME_CHECKED(UNiagaraDataInterfaceDataChannelWrite, Append)
```

<a id="sym-367876"></a>

## UNiagaraDataInterfaceDataChannelWrite::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 1655 · function

```
void UNiagaraDataInterfaceDataChannelWrite::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceHlslGenerationContext & HlslGenContext,FString & OutHLSL)
```

AST · строки 1655–1664

```
1657 Вызывает Super::GetParameterDefinitionHLSL(HlslGenContext, OutHLSL)
1659 Объявляет — TArray<FString> CommonTemplateShaders;
1660 Объявляет — TMap<FName, FString> TemplateShaderMap;
1661 Вызывает NDIDataChannelWriteLocal::BuildFunctionTemplateMap(CommonTemplateShaders, TemplateShaderMap)
1663 Вызывает NDIDataChannelUtilities::GenerateDataChannelAccessHlsl(HlslGenContext, CommonTemplateShaders, TemplateShaderMap, OutHLSL)
```

<a id="sym-367877"></a>

## UNiagaraDataInterfaceDataChannelWrite::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 1667 · function

```
void UNiagaraDataInterfaceDataChannelWrite::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

AST · строки 1667–1670

```
1669 Вызывает ShaderParametersBuilder.AddNestedStruct<NDIDataChannelWriteLocal::FShaderParameters>()
```

<a id="sym-367878"></a>

## UNiagaraDataInterfaceDataChannelWrite::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 1672 · function

```
void UNiagaraDataInterfaceDataChannelWrite::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

AST · строки 1672–1750

```
1674 Объявляет — FNiagaraDataInterfaceProxy_DataChannelWrite& DataInterfaceProxy = Context.GetProxy<FNiagaraDataInterfaceProxy_DataChannelWrite>();
1675 Объявляет — FNiagaraDataInterfaceProxy_DataChannelWrite::FInstanceData* InstanceData = DataInterfaceProxy.SystemInstancesToProxyData_RT.Find(Context.GetSystemInstanceID());
1677 Объявляет — NDIDataChannelWriteLocal::FShaderParameters* InstParameters = Context.GetParameterNestedStruct<NDIDataChannelWriteLocal::FShaderParameters>();
1679 Объявляет — bool bSuccess = false;
1680 Если (InstanceData)
1683   Объявляет — const FNiagaraCompileHash& ScriptCompileHash = Context.GetComputeInstanceData().Context->GPUScript_RT->GetBaseCompileHash();
1684   Объявляет — uint32 ParameterOffsetTableIndex = INDEX_NONE;
1685   Если (uint32* ParameterOffsetTableIndexPtr = InstanceData->GPUScriptParameterTableOffsets.Find(ScriptCompileHash))
1687     Записывает в ParameterOffsetTableIndex значение *ParameterOffsetTableIndexPtr
1690   Если (InstanceData->ChannelDataRTProxy && ParameterOffsetTableIndex != INDEX_NONE)
1692     Объявляет — FNiagaraDataBuffer* GPUBuffer = InstanceData->GPUBuffer.GetReference();
1693     Объявляет — FNiagaraDataBuffer* BufferForCPU = InstanceData->BufferForCPU.GetReference();
1694     Если (GPUBuffer || BufferForCPU)
1696       Объявляет — const FReadBuffer& ParameterLayoutBuffer = InstanceData->ParameterLayoutBuffer;
1698       Если (ParameterLayoutBuffer.SRV.IsValid() && ParameterLayoutBuffer.NumBytes > 0)
1700         Записывает в InstParameters->ParamOffsetTable значение ParameterLayoutBuffer.SRV.IsValid() ? ParameterLayoutBuffer.SRV.GetReference() : FNiagaraRenderer::GetDummyUIntBuffer()
1701         Записывает в InstParameters->ParameterOffsetTableIndex значение ParameterOffsetTableIndex
1702         Записывает в InstParameters->FloatStride значение (GPUBuffer ? GPUBuffer->GetFloatStride() : sizeof(float)) / sizeof(float)
1703         Записывает в InstParameters->Int32Stride значение (GPUBuffer ? GPUBuffer->GetInt32Stride() : sizeof(int32)) / sizeof(int32)
1706         Записывает в InstParameters->GPUBufferFloat значение GPUBuffer && GPUBuffer->GetGPUBufferFloat().UAV.IsValid() ? GPUBuffer->GetGPUBufferFloat().UAV : NDIDataChannelUtilities::GetDummyUAVFloat().Buffer.UAV
1707         Записывает в InstParameters->GPUBufferInt32 значение GPUBuffer && GPUBuffer->GetGPUBufferInt().UAV.IsValid() ? GPUBuffer->GetGPUBufferInt().UAV : NDIDataChannelUtilities::GetDummyUAVInt32().Buffer.UAV
1709         Записывает в InstParameters->GPUInstanceCountOffset значение GPUBuffer ? GPUBuffer->GetGPUInstanceCountBufferOffset() : INDEX_NONE
1710         Записывает в InstParameters->GPUBufferSize значение GPUBuffer ? GPUBuffer->GetNumInstancesAllocated() : INDEX_NONE
1713         Записывает в InstParameters->CPUBufferFloat значение BufferForCPU && BufferForCPU->GetGPUBufferFloat().UAV.IsValid() ? BufferForCPU->GetGPUBufferFloat().UAV : NDIDataChannelUtilities::GetDummyUAVFloat().Buffer.UAV
1714         Записывает в InstParameters->CPUBufferInt32 значение BufferForCPU && BufferForCPU->GetGPUBufferInt().UAV.IsValid() ? BufferForCPU->GetGPUBufferInt().UAV : NDIDataChannelUtilities::GetDummyUAVInt32().Buffer.UAV
1716         Записывает в InstParameters->CPUInstanceCountOffset значение BufferForCPU ? BufferForCPU->GetGPUInstanceCountBufferOffset() : INDEX_NONE
1717         Записывает в InstParameters->CPUBufferSize значение BufferForCPU ? BufferForCPU->GetNumInstancesAllocated() : INDEX_NONE
1719         Записывает в InstParameters->CPUFloatStride значение (BufferForCPU ? BufferForCPU->GetFloatStride() : sizeof(float)) / sizeof(float)
1720         Записывает в InstParameters->CPUInt32Stride значение (BufferForCPU ? BufferForCPU->GetInt32Stride() : sizeof(int32)) / sizeof(int32)
1723         Записывает в bSuccess значение true
1729 Если (bSuccess == false)
1731   Записывает в InstParameters->ParamOffsetTable значение FNiagaraRenderer::GetDummyUIntBuffer()
1732   Записывает в InstParameters->ParameterOffsetTableIndex значение INDEX_NONE
1733   Записывает в InstParameters->FloatStride значение 0
1734   Записывает в InstParameters->Int32Stride значение 0
1737   Записывает в InstParameters->GPUBufferFloat значение NDIDataChannelUtilities::GetDummyUAVFloat().Buffer.UAV
1738   Записывает в InstParameters->GPUBufferInt32 значение NDIDataChannelUtilities::GetDummyUAVInt32().Buffer.UAV
1740   Записывает в InstParameters->GPUInstanceCountOffset значение INDEX_NONE
1741   Записывает в InstParameters->GPUBufferSize значение INDEX_NONE
1744   Записывает в InstParameters->CPUBufferFloat значение NDIDataChannelUtilities::GetDummyUAVFloat().Buffer.UAV
1745   Записывает в InstParameters->CPUBufferInt32 значение NDIDataChannelUtilities::GetDummyUAVInt32().Buffer.UAV
1747   Записывает в InstParameters->CPUInstanceCountOffset значение INDEX_NONE
1748   Записывает в InstParameters->CPUBufferSize значение INDEX_NONE
```

<a id="sym-367879"></a>

## FNiagaraDataInterfaceProxy_DataChannelWrite::ConsumePerInstanceDataFromGameThread

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 1752 · function

```
void FNiagaraDataInterfaceProxy_DataChannelWrite::ConsumePerInstanceDataFromGameThread(void * PerInstanceData,const FNiagaraSystemInstanceID & Instance)
```

AST · строки 1752–1807

```
1754 Объявляет — FNDIDataChannelWriteInstanceData_RT& SourceData = *reinterpret_cast<FNDIDataChannelWriteInstanceData_RT*>(PerInstanceData);
1755 Объявляет — FInstanceData& InstData = SystemInstancesToProxyData_RT.FindOrAdd(Instance);
1757 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
1759 Если (SourceData.ChannelDataRTProxy)
1761   Записывает в InstData.ChannelDataRTProxy значение SourceData.ChannelDataRTProxy
1763   Если (SourceData.bPublishToGPU)
1766     Вызывает InstData.ChannelDataRTProxy->AddGPUAllocationForNextTick(SourceData.AllocationCount)
1769   Записывает в InstData.AllocationCount значение SourceData.AllocationCount
1770   Записывает в InstData.bPublishToGame значение SourceData.bPublishToGame
1771   Записывает в InstData.bPublishToCPU значение SourceData.bPublishToCPU
1772   Записывает в InstData.bPublishToGPU значение SourceData.bPublishToGPU
1773   Записывает в InstData.LwcTile значение SourceData.LwcTile
1775 Иначе
1777   Записывает в InstData.ChannelDataRTProxy значение nullptr
1780 Если (SourceData.ScriptParamInfo.bDirty)
1782   Записывает в SourceData.ScriptParamInfo.bDirty значение false
1787   Записывает в InstData.GPUScriptParameterTableOffsets значение MoveTemp(SourceData.ScriptParamInfo.GPUScriptParameterTableOffsets)
1793   Если (InstData.ParameterLayoutBuffer.NumBytes > 0)
1795     Вызывает InstData.ParameterLayoutBuffer.Release()
1798   Если (SourceData.ScriptParamInfo.GPUScriptParameterOffsetTable.Num() > 0)
1800     Записывает в InstData.ParameterLayoutData значение SourceData.ScriptParamInfo.GPUScriptParameterOffsetTable
1801     Вызывает InstData.ParameterLayoutBuffer.Initialize(RHICmdList, TEXT("NDIDataChannel_ParameterLayoutBuffer"), sizeof(uint32), SourceData.ScriptParamInfo.GPUScriptParameterOffsetTable.Num(), EPixelFormat::PF_R32_UINT, BUF_Static, &InstData.ParameterLayoutData)
1806 Вызывает SourceData.~FNDIDataChannelWriteInstanceData_RT()
```

<a id="sym-367880"></a>

## FNiagaraDataInterfaceProxy_DataChannelWrite::PerInstanceDataPassedToRenderThreadSize

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 1809 · function

```
int32 FNiagaraDataInterfaceProxy_DataChannelWrite::PerInstanceDataPassedToRenderThreadSize() const
```

Возвращает результат sizeof с аргументами FNDIDataChannelWriteInstanceData_RT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1809–1812

```
1811 Возвращает sizeof(FNDIDataChannelWriteInstanceData_RT)
```

<a id="sym-367881"></a>

## FNiagaraDataInterfaceProxy_DataChannelWrite::PreStage

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 1814 · function

```
void FNiagaraDataInterfaceProxy_DataChannelWrite::PreStage(const FNDIGpuComputePreStageContext & Context)
```

AST · строки 1814–1841

```
1816 Объявляет — FNiagaraDataInterfaceProxy_DataChannelWrite::FInstanceData* InstanceData = SystemInstancesToProxyData_RT.Find(Context.GetSystemInstanceID());
1818 Если (InstanceData && InstanceData->ChannelDataRTProxy)
1820   Если ( InstanceData->BufferForCPU == nullptr && (InstanceData->bPublishToGame || InstanceData->bPublishToCPU || InstanceData->bCapturingSimCache) )
1823     Записывает в InstanceData->BufferForCPU значение InstanceData->ChannelDataRTProxy->AllocateBufferForCPU(Context.GetGraphBuilder(), Context.GetComputeDispatchInterface().GetFeatureLevel(), InstanceData->AllocationCount, InstanceData->bPublishToGame, InstanceData->bPublishToCPU, InstanceData->LwcTile)
1826     Объявляет — uint32 Offset = InstanceData->BufferForCPU->GetGPUInstanceCountBufferOffset();
1827     Вызывает Context.GetInstanceCountManager().FreeEntry(Offset)
1828     Вызывает InstanceData->BufferForCPU->SetGPUInstanceCountBufferOffset(Context.GetInstanceCountManager().AcquireEntry())
1830     Если (InstanceData->bCapturingSimCache)
1832       Вызывает InstanceData->PendingSimCacheReadbacks.Emplace(InstanceData->BufferForCPU)
1836   Если (InstanceData->bPublishToGPU && InstanceData->GPUBuffer == nullptr)
1838     Записывает в InstanceData->GPUBuffer значение InstanceData->ChannelDataRTProxy->PrepareForWriteAccess(Context.GetGraphBuilder())
```

<a id="sym-367882"></a>

## FNiagaraDataInterfaceProxy_DataChannelWrite::PostStage

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 1844 · function

```
void FNiagaraDataInterfaceProxy_DataChannelWrite::PostStage(const FNDIGpuComputePostStageContext & Context)
```

AST · строки 1844–1856

```
1846 Объявляет — FNiagaraDataInterfaceProxy_DataChannelWrite::FInstanceData* InstanceData = SystemInstancesToProxyData_RT.Find(Context.GetSystemInstanceID());
1848 Если (InstanceData && InstanceData->ChannelDataRTProxy)
1850   Если (InstanceData->GPUBuffer)
1852     Вызывает InstanceData->ChannelDataRTProxy->EndWriteAccess(Context.GetGraphBuilder())
1853     Записывает в InstanceData->GPUBuffer значение nullptr
```

<a id="sym-367883"></a>

## FNiagaraDataInterfaceProxy_DataChannelWrite::PostSimulate

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataChannelWrite.cpp, строка 1858 · function

```
void FNiagaraDataInterfaceProxy_DataChannelWrite::PostSimulate(const FNDIGpuComputePostSimulateContext & Context)
```

AST · строки 1858–1870

```
1860 Объявляет — FNiagaraDataInterfaceProxy_DataChannelWrite::FInstanceData* InstanceData = SystemInstancesToProxyData_RT.Find(Context.GetSystemInstanceID());
1862 Если (InstanceData && InstanceData->ChannelDataRTProxy && Context.IsFinalPostSimulate())
1864   Если (InstanceData->BufferForCPU)
1866     Вызывает InstanceData->ChannelDataRTProxy->AddTransition(Context.GetGraphBuilder(), ERHIAccess::UAVCompute, ERHIAccess::SRVMask, InstanceData->BufferForCPU.GetReference())
1867     Записывает в InstanceData->BufferForCPU значение nullptr
```

<a id="sym-367884"></a>

## NDIDataTableLocal::SHADER_PARAMETER

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 28 · prototype

```
FShaderParameters, NDIDataTableLocal::SHADER_PARAMETER(int32,NumRows)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-367885"></a>

## NDIDataTableLocal::FShaderStorage::DECLARE_TYPE_LAYOUT

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 48 · prototype

```
NDIDataTableLocal::FShaderStorage::DECLARE_TYPE_LAYOUT(FShaderStorage,NonVirtual)
```

[Одноимённые определения макроса](macros.md#macro-380)

<a id="sym-367886"></a>

## NDIDataTableLocal::FShaderStorage::LAYOUT_FIELD

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 50 · prototype

```
NDIDataTableLocal::FShaderStorage::LAYOUT_FIELD(TMemoryImageArray<FMemoryImageName>,AttributeNames)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-367887"></a>

## NDIDataTableLocal::IMPLEMENT_TYPE_LAYOUT

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 52 · prototype

```
NDIDataTableLocal::IMPLEMENT_TYPE_LAYOUT(FShaderStorage)
```

[Одноимённые определения макроса](macros.md#macro-678)

<a id="sym-367888"></a>

## NDIDataTableLocal::FBuiltDataTable::FBuiltDataTable

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 62 · function

```
NDIDataTableLocal::FBuiltDataTable::FBuiltDataTable(UDataTable * DataTable,TOptional<TConstArrayView<FName>> FilterRowNames={})
```

AST · строки 62–81

```
63 Инициализирует — : SourceTable(DataTable)
65 Объявляет — UScriptStruct* RowStruct = DataTable ? DataTable->RowStruct.Get() : nullptr;
66 Если (RowStruct)
68   Вызывает BuildRowStructColumns(RowStruct)
69   Если (FilterRowNames.IsSet())
71     Вызывает BuildRows(DataTable, FilterRowNames.GetValue())
73   Иначе
75     Вызывает BuildRows(DataTable)
80 Вызывает TableRowData.AddZeroed(FMath::Max(RowStride, kMaxElementReadSize))
```

<a id="sym-367889"></a>

## NDIDataTableLocal::FBuiltDataTable::~FBuiltDataTable

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 83 · function

```
NDIDataTableLocal::FBuiltDataTable::~FBuiltDataTable()
```

AST · строки 83–87

```
85 Вызывает check(IsInRenderingThread())
86 Вызывает GpuTableRowData.Release()
```

<a id="sym-367890"></a>

## NDIDataTableLocal::FBuiltDataTable::GetRowNameByteOffset

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 89 · function

```
uint32 NDIDataTableLocal::FBuiltDataTable::GetRowNameByteOffset(FName RowName) const
```

AST · строки 89–93

```
91 Объявляет — const int32 RowIndex = RowNames.IndexOfByKey(RowName);
92 Возвращает (RowIndex == INDEX_NONE ? NumRows : RowIndex) * RowStride
```

<a id="sym-367891"></a>

## NDIDataTableLocal::FBuiltDataTable::GetColumnByteOffset

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 95 · function

```
uint32 NDIDataTableLocal::FBuiltDataTable::GetColumnByteOffset(const FNiagaraVariableBase & Variable) const
```

AST · строки 95–105

```
97 Перебор — for (const TPair<FNiagaraVariableBase, uint32>& Column : Columns)
99   Если (Column.Key == Variable)
101     Возвращает Column.Value
104 Возвращает INDEX_NONE
```

<a id="sym-367892"></a>

## NDIDataTableLocal::FBuiltDataTable::GetColumnByteOffset

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 107 · function

```
uint32 NDIDataTableLocal::FBuiltDataTable::GetColumnByteOffset(const FName & AttributeName) const
```

AST · строки 107–117

```
109 Перебор — for (const TPair<FNiagaraVariableBase, uint32>& Column : Columns)
111   Если (Column.Key.GetName() == AttributeName)
113     Возвращает Column.Value
116 Возвращает INDEX_NONE
```

<a id="sym-367893"></a>

## NDIDataTableLocal::FBuiltDataTable::GetRowStride

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 119 · function

```
uint32 NDIDataTableLocal::FBuiltDataTable::GetRowStride() const
```

AST · строки 119–119

```
119 Возвращает RowStride
```

<a id="sym-367894"></a>

## NDIDataTableLocal::FBuiltDataTable::GetNumRows

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 120 · function

```
uint32 NDIDataTableLocal::FBuiltDataTable::GetNumRows() const
```

AST · строки 120–120

```
120 Возвращает NumRows
```

<a id="sym-367895"></a>

## NDIDataTableLocal::FBuiltDataTable::GetInvalidRowReadOffset

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 121 · function

```
uint32 NDIDataTableLocal::FBuiltDataTable::GetInvalidRowReadOffset() const
```

AST · строки 121–121

```
121 Возвращает RowStride * NumRows
```

<a id="sym-367896"></a>

## NDIDataTableLocal::FBuiltDataTable::GetRowData

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 123 · function

```
const uint8 * NDIDataTableLocal::FBuiltDataTable::GetRowData() const
```

Возвращает результат TableRowData.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает TableRowData.GetData()
```

<a id="sym-367897"></a>

## NDIDataTableLocal::FBuiltDataTable::GetSourceTable

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 124 · function

```
TWeakObjectPtr<UDataTable> NDIDataTableLocal::FBuiltDataTable::GetSourceTable() const
```

AST · строки 124–124

```
124 Возвращает SourceTable
```

<a id="sym-367898"></a>

## NDIDataTableLocal::FBuiltDataTable::GetRowNames

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 126 · function

```
TConstArrayView<FName> NDIDataTableLocal::FBuiltDataTable::GetRowNames() const
```

AST · строки 126–126

```
126 Возвращает RowNames
```

<a id="sym-367899"></a>

## NDIDataTableLocal::FBuiltDataTable::RowNamesMatch

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 128 · function

```
bool NDIDataTableLocal::FBuiltDataTable::RowNamesMatch(TConstArrayView<FName> InRows) const
```

Результат определяет оператор == для левого операнда RowNames и правого операнда InRows.

AST · строки 128–128

```
128 Возвращает RowNames == InRows
```

<a id="sym-367900"></a>

## NDIDataTableLocal::FBuiltDataTable::GetGpuRowDataSrv

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 130 · function

```
FRHIShaderResourceView * NDIDataTableLocal::FBuiltDataTable::GetGpuRowDataSrv(FRDGBuilder & GraphBuilder)
```

AST · строки 130–141

```
132 Если (GpuTableRowData.NumBytes == 0)
134   Вызывает GpuTableRowData.Initialize(GraphBuilder.RHICmdList, TEXT("NiagaraDataTable::BuiltDataTable"), TableRowData.Num())
136   Объявляет — void* UploadMemory = GraphBuilder.RHICmdList.LockBuffer(GpuTableRowData.Buffer, 0, TableRowData.Num(), RLM_WriteOnly);
137   Вызывает FMemory::Memcpy(UploadMemory, TableRowData.GetData(), TableRowData.Num())
138   Вызывает GraphBuilder.RHICmdList.UnlockBuffer(GpuTableRowData.Buffer)
140 Возвращает GpuTableRowData.SRV
```

<a id="sym-367901"></a>

## NDIDataTableLocal::FBuiltDataTable::AddRowColum

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 145 · function

```
void NDIDataTableLocal::FBuiltDataTable::AddRowColum(UScriptStruct * RowStruct,FProperty * Property,const FNiagaraTypeDefinition & TypeDef)
```

AST · строки 145–159

```
147 Объявляет — const FName PropertyName(*RowStruct->GetAuthoredNameForField(Property));
148 Вызывает Columns.Emplace(FNiagaraVariableBase(TypeDef, PropertyName), RowStride)
149 Вызывает RowStructConversionFuncs.Emplace( [SrcOffset = Property->GetOffset_ForInternal(), DestOffset = RowStride](const uint8* Src, uint8* Dest) { TTypeFrom FromValue; FMemory::Memcpy(&FromValue, Src + SrcOffset, sizeof(TTypeFrom)); const TTypeTo ToValue = TTypeTo(FromValue); FMemory::Memcpy(Dest + DestOffset, &ToValue, sizeof(TTypeTo)); } )
158 Обновляет RowStride операцией += с sizeof(TTypeTo)
```

<a id="sym-367902"></a>

## NDIDataTableLocal::FBuiltDataTable::AddRowColum::__anon6c9e59fc0102

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 151 · function

```
NDIDataTableLocal::FBuiltDataTable::AddRowColum::__anon6c9e59fc0102(const uint8* Src, uint8* Dest)
```

Лямбда AST · строки 151–156

```
150 Захват лямбды — [SrcOffset = Property->GetOffset_ForInternal(), DestOffset = RowStride]
152 Объявляет — TTypeFrom FromValue;
153 Вызывает FMemory::Memcpy(&FromValue, Src + SrcOffset, sizeof(TTypeFrom))
154 Объявляет — const TTypeTo ToValue = TTypeTo(FromValue);
155 Вызывает FMemory::Memcpy(Dest + DestOffset, &ToValue, sizeof(TTypeTo))
```

<a id="sym-367903"></a>

## NDIDataTableLocal::FBuiltDataTable::AddRow

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 161 · function

```
void NDIDataTableLocal::FBuiltDataTable::AddRow(FName RowName,const uint8 * DataTableRowData)
```

AST · строки 161–173

```
163 Вызывает RowNames.Add(RowName)
165 Объявляет — const uint32 RowOffset = TableRowData.AddUninitialized(RowStride);
166 Объявляет — uint8* DestData = TableRowData.GetData() + RowOffset;
167 Перебор — for (const FPropertyConversionFunc& ConversionFunc : RowStructConversionFuncs)
169   Вызывает ConversionFunc(DataTableRowData, DestData)
172 Операция — ++NumRows
```

<a id="sym-367904"></a>

## NDIDataTableLocal::FBuiltDataTable::BuildRowStructColumns

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 175 · function

```
void NDIDataTableLocal::FBuiltDataTable::BuildRowStructColumns(UScriptStruct * RowStruct)
```

AST · строки 175–215

```
177 Цикл — for (FProperty* Property = RowStruct->PropertyLink; Property != nullptr; Property = Property->PropertyLinkNext)
179   Если (Property->IsA<const FIntProperty>())
181     Вызывает AddRowColum<int32, int32>(RowStruct, Property, FNiagaraTypeDefinition::GetIntDef())
183   Иначе
183     Если (Property->IsA<const FFloatProperty>())
185       Вызывает AddRowColum<float, float>(RowStruct, Property, FNiagaraTypeDefinition::GetFloatDef())
187     Иначе
187       Если (Property->IsA<const FDoubleProperty>())
189         Вызывает AddRowColum<double, float>(RowStruct, Property, FNiagaraTypeDefinition::GetFloatDef())
191       Иначе
191         Если ( const FStructProperty* StructProperty = CastField<const FStructProperty>(Property))
193           Если (StructProperty->Struct == TBaseStructure<FVector2D>::Get())
195             Вызывает AddRowColum<FVector2D, FVector2f>(RowStruct, Property, FNiagaraTypeDefinition::GetVec2Def())
197           Иначе
197             Если (StructProperty->Struct == TBaseStructure<FVector>::Get())
199               Вызывает AddRowColum<FVector, FVector3f>(RowStruct, Property, FNiagaraTypeDefinition::GetVec3Def())
201             Иначе
201               Если (StructProperty->Struct == TBaseStructure<FVector4>::Get())
203                 Вызывает AddRowColum<FVector4, FVector4f>(RowStruct, Property, FNiagaraTypeDefinition::GetVec4Def())
205               Иначе
205                 Если (StructProperty->Struct == TBaseStructure<FQuat>::Get())
207                   Вызывает AddRowColum<FQuat, FQuat4f>(RowStruct, Property, FNiagaraTypeDefinition::GetQuatDef())
209                 Иначе
209                   Если (StructProperty->Struct == TBaseStructure<FLinearColor>::Get())
211                     Вызывает AddRowColum<FLinearColor, FLinearColor>(RowStruct, Property, FNiagaraTypeDefinition::GetColorDef())
```

<a id="sym-367905"></a>

## NDIDataTableLocal::FBuiltDataTable::BuildRows

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 217 · function

```
void NDIDataTableLocal::FBuiltDataTable::BuildRows(UDataTable * DataTable)
```

AST · строки 217–228

```
219 Объявляет — const TMap<FName, uint8*>& DataTableRowMap = DataTable->GetRowMap();
221 Вызывает RowNames.Reserve(DataTableRowMap.Num())
222 Вызывает TableRowData.Reserve((DataTableRowMap.Num() + 1) * RowStride)
224 Цикл — for (auto It = DataTableRowMap.CreateConstIterator(); It; ++It)
226   Вызывает AddRow(It.Key(), It.Value())
```

<a id="sym-367906"></a>

## NDIDataTableLocal::FBuiltDataTable::BuildRows

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 230 · function

```
void NDIDataTableLocal::FBuiltDataTable::BuildRows(UDataTable * DataTable,TConstArrayView<FName> FilterRowNames)
```

AST · строки 230–242

```
232 Вызывает RowNames.Reserve(FilterRowNames.Num())
233 Вызывает TableRowData.Reserve((FilterRowNames.Num() + 1) * RowStride)
234 Перебор — for ( FName RowName : FilterRowNames )
236   Объявляет — const uint8* DataTableRowData = static_cast<const uint8*>(DataTable->FindRowUnchecked(RowName));
237   Если (DataTableRowData)
239     Вызывает AddRow(RowName, DataTableRowData)
```

<a id="sym-367907"></a>

## NDIDataTableLocal::GetOrCreateBuiltDataTable

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 257 · function

```
FBuiltDataTablePtr NDIDataTableLocal::GetOrCreateBuiltDataTable(UDataTable * DataTable,TOptional<TConstArrayView<FName>> FilteredRowNames={})
```

Границы Ctags · строки 257–285

```
260 Объявляет — static TArray<TWeakPtr<FBuiltDataTable>> GBuiltDataTables;
262 Цикл — for ( auto It=GBuiltDataTables.CreateIterator(); It; ++It )
264   Объявляет — TSharedPtr<FBuiltDataTable> ExistingTable = It->Pin();
265   Если ( ExistingTable == nullptr )
267     Вызывает It.RemoveCurrent()
268     Переходит к следующей итерации — continue;
271   Если (ExistingTable->GetSourceTable() == DataTable)
274     Если ( FilteredRowNames.IsSet() == false || ExistingTable->RowNamesMatch(FilteredRowNames.GetValue()) )
276       Возвращает ExistingTable
282 Объявляет — FBuiltDataTablePtr BuiltTable = MakeShareable(new FBuiltDataTable(DataTable, FilteredRowNames), FNiagaraRenderThreadDeletor<FBuiltDataTable>());
283 Вызывает GBuiltDataTables.Add(BuiltTable)
284 Возвращает BuiltTable
```

<a id="sym-367908"></a>

## NDIDataTableLocal::FGpuAttributeHelper::FGpuAttributeHelper

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 291 · function

```
NDIDataTableLocal::FGpuAttributeHelper::FGpuAttributeHelper(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo)
```

AST · строки 291–294

```
292 Инициализирует — : FGpuAttributeHelper(ParamInfo.GeneratedFunctions)
293 Пустое тело функции.
```

<a id="sym-367909"></a>

## NDIDataTableLocal::FGpuAttributeHelper::FGpuAttributeHelper

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 296 · function

```
NDIDataTableLocal::FGpuAttributeHelper::FGpuAttributeHelper(TConstArrayView<FNiagaraDataInterfaceGeneratedFunction> GeneratedFunctions)
```

AST · строки 296–305

```
298 Перебор — for (const FNiagaraDataInterfaceGeneratedFunction& Function : GeneratedFunctions)
300   Перебор — for (const FNiagaraVariableCommonReference& OutputVariable : Function.VariadicOutputs)
302     Вызывает Attributes.AddUnique(OutputVariable)
```

<a id="sym-367910"></a>

## NDIDataTableLocal::FGpuAttributeHelper::GetAttributeIndex

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 307 · function

```
int32 NDIDataTableLocal::FGpuAttributeHelper::GetAttributeIndex(const FNiagaraVariableBase & Variable) const
```

Возвращает результат Attributes.IndexOfByKey с аргументами Variable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–310

```
309 Возвращает Attributes.IndexOfByKey(Variable)
```

<a id="sym-367911"></a>

## NDIDataTableLocal::FInstanceData_GameThread::Initialize

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 348 · function

```
void NDIDataTableLocal::FInstanceData_GameThread::Initialize(TConstArrayView<FName> InFilteredRowNames,UDataTable * DefaultDataTable,bool bCreateFilteredTable)
```

AST · строки 348–368

```
351 Объявляет — UDataTable* DataTable = Cast<UDataTable>(UserParamBinding.GetValue());
352 Записывает в DataTable значение DataTable ? DataTable : DefaultDataTable
353 Записывает в WeakDataTable значение DataTable
356 Записывает в BuiltDataTable значение bCreateFilteredTable ? GetOrCreateBuiltDataTable(DataTable, InFilteredRowNames) : GetOrCreateBuiltDataTable(DataTable)
357 Записывает в InvalidRowReadOffset значение BuiltDataTable->GetInvalidRowReadOffset()
360 Записывает в FilteredRowNames значение InFilteredRowNames
361 Вызывает FilteredRowDataOffset.Reserve(FilteredRowNames.Num() + 1)
362 Перебор — for (FName RowName : FilteredRowNames)
364   Вызывает FilteredRowDataOffset.Add(BuiltDataTable->GetRowNameByteOffset(RowName))
366 Записывает в NumFilteredRows значение FilteredRowDataOffset.Num()
367 Вызывает FilteredRowDataOffset.Add(InvalidRowReadOffset)
```

<a id="sym-367912"></a>

## NDIDataTableLocal::FInstanceData_GameThread::CreateVariadicReadTable

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 370 · function

```
TArray<uint32> NDIDataTableLocal::FInstanceData_GameThread::CreateVariadicReadTable(const FVMExternalFunctionBindingInfo & BindingInfo) const
```

AST · строки 370–387

```
372 Объявляет — TArray<uint32> VariadicReadOffsets;
373 Вызывает VariadicReadOffsets.Reserve(BindingInfo.VariadicOutputs.Num())
374 Перебор — for (const FNiagaraVariableBase& Variable : BindingInfo.VariadicOutputs)
376   Объявляет — const uint32 ColumnOffset = BuiltDataTable->GetColumnByteOffset(Variable);
377   Объявляет — const uint32 NumRegisters = Variable.GetType().GetSize() / sizeof(uint32);
378   Вызывает check(NumRegisters * sizeof(uint32) == Variable.GetType().GetSize())
380   Цикл — for (uint32 i = 0; i < NumRegisters; ++i)
382     Объявляет — const uint32 ElementOffset = ColumnOffset == INDEX_NONE ? ColumnOffset : ColumnOffset + (i * sizeof(uint32));
383     Вызывает VariadicReadOffsets.Add(ElementOffset)
386 Возвращает VariadicReadOffsets
```

<a id="sym-367913"></a>

## NDIDataTableLocal::VMIsValid

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 390 · function

```
void NDIDataTableLocal::VMIsValid(FVectorVMExternalFunctionContext & Context)
```

AST · строки 390–400

```
392 Объявляет — VectorVM::FUserPtrHandler<FInstanceData_GameThread> InstanceData(Context);
393 Объявляет — FNDIOutputParam<bool> OutIsValid(Context);
395 Объявляет — const bool bIsValid = InstanceData->BuiltDataTable->GetNumRows() > 0;
396 Цикл — for (int32 iInstance = 0; iInstance < Context.GetNumInstances(); ++iInstance)
398   Вызывает OutIsValid.SetAndAdvance(bIsValid)
```

<a id="sym-367914"></a>

## NDIDataTableLocal::VMGetNumRows

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 403 · function

```
void NDIDataTableLocal::VMGetNumRows(FVectorVMExternalFunctionContext & Context)
```

AST · строки 403–414

```
405 Объявляет — VectorVM::FUserPtrHandler<FInstanceData_GameThread> InstanceData(Context);
406 Объявляет — FNDIOutputParam<int> OutNumRows(Context);
408 Объявляет — const bool bIsValid = InstanceData->BuiltDataTable->GetNumRows() > 0;
409 Объявляет — const int32 NumRows = bIsFilteredRow ? InstanceData->NumFilteredRows : InstanceData->BuiltDataTable->GetNumRows();
410 Цикл — for (int32 iInstance = 0; iInstance < Context.GetNumInstances(); ++iInstance)
412   Вызывает OutNumRows.SetAndAdvance(NumRows)
```

<a id="sym-367915"></a>

## NDIDataTableLocal::VMGetRow

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 417 · function

```
void NDIDataTableLocal::VMGetRow(FVectorVMExternalFunctionContext & Context,TConstArrayView<uint32> VariadicReadOffsets)
```

AST · строки 417–449

```
419 Объявляет — VectorVM::FUserPtrHandler<FInstanceData_GameThread> InstanceData(Context);
420 Объявляет — FNDIInputParam<int> InFilteredRowIndex(Context);
421 Объявляет — FNDIOutputParam<bool> OutIsValid(Context);
423 Объявляет — TArray<FNDIOutputParam<int32>, TInlineAllocator<16>> OutVariadics;
424 Вызывает OutVariadics.Reserve(VariadicReadOffsets.Num())
425 Цикл — for (int32 i=0; i < VariadicReadOffsets.Num(); ++i)
427   Вызывает OutVariadics.Emplace(Context)
430 Объявляет — const uint32 InvalidRowReadOffset = InstanceData->InvalidRowReadOffset;
431 Объявляет — const uint8* RawTableData = InstanceData->BuiltDataTable->GetRowData();
432 Объявляет — const int32 NumRows = bIsFilteredRow ? InstanceData->NumFilteredRows : InstanceData->BuiltDataTable->GetNumRows();
433 Объявляет — const uint32 RowStride = InstanceData->BuiltDataTable->GetRowStride();
434 Цикл — for (int32 iInstance=0; iInstance < Context.GetNumInstances(); ++iInstance)
436   Объявляет — const int32 RawRowIndex = InFilteredRowIndex.GetAndAdvance();
437   Объявляет — const bool bValidRowIndex = RawRowIndex >= 0 && RawRowIndex < NumRows;
438   Объявляет — const int32 RowIndex = bValidRowIndex ? RawRowIndex : NumRows;
439   Объявляет — const uint32 RowReadOffset = bIsFilteredRow ? InstanceData->FilteredRowDataOffset[RowIndex] : RowIndex * RowStride;
441   Вызывает OutIsValid.SetAndAdvance(bValidRowIndex)
442   Цикл — for (int32 iOutput = 0; iOutput < VariadicReadOffsets.Num(); ++iOutput)
444     Объявляет — const uint32 VariableReadOffset = VariadicReadOffsets[iOutput] == INDEX_NONE ? InvalidRowReadOffset : RowReadOffset + VariadicReadOffsets[iOutput];
445     Объявляет — const int32* Value = reinterpret_cast<const int32*>(RawTableData + VariableReadOffset);
446     Вызывает OutVariadics[iOutput].SetAndAdvance(*Value)
```

<a id="sym-367916"></a>

## NDIDataTableLocal::VMGetFilteredRow

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 451 · function

```
void NDIDataTableLocal::VMGetFilteredRow(FVectorVMExternalFunctionContext & Context,TConstArrayView<uint32> VariadicReadOffsets)
```

AST · строки 451–481

```
453 Объявляет — VectorVM::FUserPtrHandler<FInstanceData_GameThread> InstanceData(Context);
454 Объявляет — FNDIInputParam<int> InFilteredRowIndex(Context);
455 Объявляет — FNDIOutputParam<bool> OutIsValid(Context);
457 Объявляет — TArray<FNDIOutputParam<int32>, TInlineAllocator<16>> OutVariadics;
458 Вызывает OutVariadics.Reserve(VariadicReadOffsets.Num())
459 Цикл — for (int32 i=0; i < VariadicReadOffsets.Num(); ++i)
461   Вызывает OutVariadics.Emplace(Context)
464 Объявляет — const uint32 InvalidRowReadOffset = InstanceData->InvalidRowReadOffset;
465 Объявляет — const uint8* RawTableData = InstanceData->BuiltDataTable->GetRowData();
466 Цикл — for (int32 iInstance=0; iInstance < Context.GetNumInstances(); ++iInstance)
468   Объявляет — const int32 RawRowIndex = InFilteredRowIndex.GetAndAdvance();
469   Объявляет — const bool bValidRowIndex = RawRowIndex >= 0 && RawRowIndex < InstanceData->NumFilteredRows;
470   Объявляет — const int32 RowIndex = bValidRowIndex ? RawRowIndex : InstanceData->NumFilteredRows;
471   Объявляет — const uint32 RowReadOffset = InstanceData->FilteredRowDataOffset[RowIndex];
473   Вызывает OutIsValid.SetAndAdvance(bValidRowIndex)
474   Цикл — for (int32 iOutput = 0; iOutput < VariadicReadOffsets.Num(); ++iOutput)
476     Объявляет — const uint32 VariableReadOffset = VariadicReadOffsets[iOutput] == INDEX_NONE ? InvalidRowReadOffset : RowReadOffset + VariadicReadOffsets[iOutput];
477     Объявляет — const int32* Value = reinterpret_cast<const int32*>(RawTableData + VariableReadOffset);
478     Вызывает OutVariadics[iOutput].SetAndAdvance(*Value)
```

<a id="sym-367917"></a>

## NDIDataTableLocal::FNDIProxy::ConsumePerInstanceDataFromGameThread

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 485 · function

```
void NDIDataTableLocal::FNDIProxy::ConsumePerInstanceDataFromGameThread(void * PerInstanceData,const FNiagaraSystemInstanceID & Instance)
```

AST · строки 485–485

```
485 Пустое тело функции.
```

<a id="sym-367918"></a>

## NDIDataTableLocal::FNDIProxy::PerInstanceDataPassedToRenderThreadSize

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 486 · function

```
int32 NDIDataTableLocal::FNDIProxy::PerInstanceDataPassedToRenderThreadSize() const
```

AST · строки 486–486

```
486 Возвращает 0
```

<a id="sym-367919"></a>

## NDIDataTableLocal::FNDIProxy::SendGameToRender

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 488 · function

```
void NDIDataTableLocal::FNDIProxy::SendGameToRender(FInstanceData_GameThread * InstanceData_GT,FNiagaraSystemInstanceID SystemInstanceID)
```

AST · строки 488–520

```
490 Объявляет — FGameToRenderData GameToRenderData;
491 Записывает в GameToRenderData.SystemInstanceID значение SystemInstanceID
492 Записывает в GameToRenderData.BuiltDataTable значение InstanceData_GT->BuiltDataTable
493 Записывает в GameToRenderData.NumFilteredRows значение InstanceData_GT->NumFilteredRows
494 Записывает в GameToRenderData.FilteredRowDataOffset значение InstanceData_GT->FilteredRowDataOffset
496 Вызывает ENQUEUE_RENDER_COMMAND(FNDISimpleCounter_RemoveProxy) ( [this, GameToRenderData=MoveTemp(GameToRenderData)](FRHICommandListImmediate& RHICmdList) { FInstanceData_RenderThread* InstanceData_RT = &PerInstanceData_RenderThread.FindOrAdd(GameToRenderData.SystemInstanceID); InstanceData_RT->BuiltDataTable = GameToRenderData.BuiltDataTable; InstanceData_RT->NumFilteredRows = GameToRenderData.NumFilteredRows; InstanceData_RT->FilteredRowDataOffsetBuffer.Release(); InstanceData_RT->AttributeReadOffsets.Empty(); InstanceData_RT->FilteredRowDataOffsetBuffer.InitializeWithData( RHICmdList, TEXT("NiagaraDataTable::PerDataDI"), sizeof(uint32), GameToRenderData.FilteredRowDataOffset.Num(), PF_R32_UINT, EBufferUsageFlags::None, [&](FRHIBufferInitializer& Initializer) { Initializer.WriteData(GameToRenderData.FilteredRowDataOffset.GetData(), GameToRenderData.FilteredRowDataOffset.Num() * GameToRenderData.FilteredRowDataOffset.GetTypeSize()); } ); } )
```

<a id="sym-367920"></a>

## NDIDataTableLocal::FNDIProxy::SendGameToRender::__anon6c9e59fc0202

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 499 · function

```
NDIDataTableLocal::FNDIProxy::SendGameToRender::__anon6c9e59fc0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 499–518

```
498 Захват лямбды — [this, GameToRenderData=MoveTemp(GameToRenderData)]
500 Объявляет — FInstanceData_RenderThread* InstanceData_RT = &PerInstanceData_RenderThread.FindOrAdd(GameToRenderData.SystemInstanceID);
501 Записывает в InstanceData_RT->BuiltDataTable значение GameToRenderData.BuiltDataTable
502 Записывает в InstanceData_RT->NumFilteredRows значение GameToRenderData.NumFilteredRows
503 Вызывает InstanceData_RT->FilteredRowDataOffsetBuffer.Release()
504 Вызывает InstanceData_RT->AttributeReadOffsets.Empty()
506 Вызывает InstanceData_RT->FilteredRowDataOffsetBuffer.InitializeWithData( RHICmdList, TEXT("NiagaraDataTable::PerDataDI"), sizeof(uint32), GameToRenderData.FilteredRowDataOffset.Num(), PF_R32_UINT, EBufferUsageFlags::None, [&](FRHIBufferInitializer& Initializer) { Initializer.WriteData(GameToRenderData.FilteredRowDataOffset.GetData(), GameToRenderData.FilteredRowDataOffset.Num() * GameToRenderData.FilteredRowDataOffset.GetTypeSize()); } )
```

<a id="sym-367921"></a>

## NDIDataTableLocal::FNDIProxy::SendGameToRender::__anon6c9e59fc0202::__anon6c9e59fc0302

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 514 · function

```
NDIDataTableLocal::FNDIProxy::SendGameToRender::__anon6c9e59fc0202::__anon6c9e59fc0302(FRHIBufferInitializer& Initializer)
```

Лямбда AST · строки 514–516

```
513 Захват лямбды — [&]
515 Вызывает Initializer.WriteData(GameToRenderData.FilteredRowDataOffset.GetData(), GameToRenderData.FilteredRowDataOffset.Num() * GameToRenderData.FilteredRowDataOffset.GetTypeSize())
```

<a id="sym-367922"></a>

## UNiagaraDataInterfaceDataTable::UNiagaraDataInterfaceDataTable

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 529 · function

```
UNiagaraDataInterfaceDataTable::UNiagaraDataInterfaceDataTable(FObjectInitializer const & ObjectInitializer)
```

AST · строки 529–538

```
530 Инициализирует — : Super(ObjectInitializer)
532 Объявляет — using namespace NDIDataTableLocal;
534 Вызывает Proxy.Reset(new FNDIProxy())
536 Объявляет — FNiagaraTypeDefinition Def(UObject::StaticClass());
537 Вызывает ObjectParameterBinding.Parameter.SetType(Def)
```

<a id="sym-367923"></a>

## UNiagaraDataInterfaceDataTable::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 540 · function

```
void UNiagaraDataInterfaceDataTable::PostInitProperties()
```

AST · строки 540–550

```
542 Вызывает Super::PostInitProperties()
545 Если (HasAnyFlags(RF_ClassDefaultObject))
547   Объявляет — ENiagaraTypeRegistryFlags Flags = ENiagaraTypeRegistryFlags::AllowAnyVariable | ENiagaraTypeRegistryFlags::AllowParameter;
548   Вызывает FNiagaraTypeRegistry::Register(FNiagaraTypeDefinition(GetClass()), Flags)
```

<a id="sym-367924"></a>

## UNiagaraDataInterfaceDataTable::Equals

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 552 · function

```
bool UNiagaraDataInterfaceDataTable::Equals(const UNiagaraDataInterface * Other) const
```

AST · строки 552–564

```
554 Если (!Super::Equals(Other))
556   Возвращает false
559 Объявляет — const UNiagaraDataInterfaceDataTable* OtherTyped = CastChecked<const UNiagaraDataInterfaceDataTable>(Other);
560 Возвращает OtherTyped->DataTable == DataTable && OtherTyped->FilteredRowNames == FilteredRowNames && OtherTyped->ObjectParameterBinding == ObjectParameterBinding
```

<a id="sym-367925"></a>

## UNiagaraDataInterfaceDataTable::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 566 · function

```
bool UNiagaraDataInterfaceDataTable::CopyToInternal(UNiagaraDataInterface * Destination) const
```

AST · строки 566–580

```
568 Если (!Super::CopyToInternal(Destination))
570   Возвращает false
573 Объявляет — UNiagaraDataInterfaceDataTable* DestinationTyped = CastChecked<UNiagaraDataInterfaceDataTable>(Destination);
574 Записывает в DestinationTyped->DataTable значение DataTable
575 Записывает в DestinationTyped->FilteredRowNames значение FilteredRowNames
576 Записывает в DestinationTyped->ObjectParameterBinding значение ObjectParameterBinding
577 Записывает в DestinationTyped->bCreateFilteredTable значение bCreateFilteredTable
579 Возвращает true
```

<a id="sym-367926"></a>

## UNiagaraDataInterfaceDataTable::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 582 · function

```
bool UNiagaraDataInterfaceDataTable::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

AST · строки 582–595

```
584 Объявляет — using namespace NDIDataTableLocal;
586 Объявляет — FInstanceData_GameThread* InstanceData_GT = new(PerInstanceData) FInstanceData_GameThread();
587 Вызывает InstanceData_GT->UserParamBinding.Init(SystemInstance->GetInstanceParameters(), ObjectParameterBinding.Parameter)
588 Вызывает InstanceData_GT->Initialize(FilteredRowNames, DataTable, bCreateFilteredTable)
590 Если ( IsUsedWithGPUScript() )
592   Вызывает GetProxyAs<FNDIProxy>()->SendGameToRender(InstanceData_GT, SystemInstance->GetId())
594 Возвращает true
```

<a id="sym-367927"></a>

## UNiagaraDataInterfaceDataTable::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 597 · function

```
void UNiagaraDataInterfaceDataTable::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

AST · строки 597–614

```
599 Объявляет — using namespace NDIDataTableLocal;
601 Объявляет — FInstanceData_GameThread* InstanceData = static_cast<FInstanceData_GameThread*>(PerInstanceData);
602 Вызывает InstanceData->~FInstanceData_GameThread()
604 Если ( IsUsedWithGPUScript() )
606   Вызывает ENQUEUE_RENDER_COMMAND(FNDISimpleCounter_RemoveProxy) ( [Proxy=GetProxyAs<FNDIProxy>(), InstanceID=SystemInstance->GetId()](FRHICommandListImmediate& RHICmdList) { Proxy->PerInstanceData_RenderThread.Remove(InstanceID); } )
```

<a id="sym-367928"></a>

## UNiagaraDataInterfaceDataTable::DestroyPerInstanceData::__anon6c9e59fc0402

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 609 · function

```
UNiagaraDataInterfaceDataTable::DestroyPerInstanceData::__anon6c9e59fc0402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 609–611

```
608 Захват лямбды — [Proxy=GetProxyAs<FNDIProxy>(), InstanceID=SystemInstance->GetId()]
610 Вызывает Proxy->PerInstanceData_RenderThread.Remove(InstanceID)
```

<a id="sym-367929"></a>

## UNiagaraDataInterfaceDataTable::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 616 · function

```
int32 UNiagaraDataInterfaceDataTable::PerInstanceDataSize() const
```

AST · строки 616–621

```
618 Объявляет — using namespace NDIDataTableLocal;
620 Возвращает sizeof(FInstanceData_GameThread)
```

<a id="sym-367930"></a>

## UNiagaraDataInterfaceDataTable::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 624 · function

```
void UNiagaraDataInterfaceDataTable::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

AST · строки 624–667

```
626 Объявляет — using namespace NDIDataTableLocal;
628 Объявляет — FNiagaraFunctionSignature DefaultSig;
629 Записывает в DefaultSig.bMemberFunction значение true
630 Записывает в DefaultSig.bRequiresContext значение false
631 Вызывает DefaultSig.Inputs.Emplace(FNiagaraTypeDefinition(GetClass()), TEXT("DataTable"))
634 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.Emplace_GetRef(DefaultSig);
635 Записывает в Sig.Name значение NAME_IsValid
636 Вызывает Sig.Outputs.Emplace(FNiagaraTypeDefinition::GetBoolDef(), TEXT("IsValid"))
637 Вызывает Sig.SetDescription(LOCTEXT("IsValidDesc", "Returns true if the table is valid and has at least 1 row."))
640 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.Emplace_GetRef(DefaultSig);
641 Записывает в Sig.Name значение NAME_GetNumRows
642 Вызывает Sig.Outputs.Emplace(FNiagaraTypeDefinition::GetIntDef(), TEXT("NumRows"))
643 Вызывает Sig.SetDescription(LOCTEXT("GetNumRowsDesc", "Returns the total number of rows in table."))
646 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.Emplace_GetRef(DefaultSig);
647 Записывает в Sig.Name значение NAME_GetNumFilteredRows
648 Вызывает Sig.Outputs.Emplace(FNiagaraTypeDefinition::GetIntDef(), TEXT("NumFilteredRows"))
649 Вызывает Sig.SetDescription(LOCTEXT("GetNumFilteredRowsDesc", "Returns the number of filtered rows, this matches the number of values in the filter list even if the table data is invalid or filtered rows do not exist."))
652 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.Emplace_GetRef(DefaultSig);
653 Записывает в Sig.Name значение NAME_GetRow
654 Вызывает Sig.Inputs.Emplace(FNiagaraTypeDefinition::GetIntDef(), TEXT("RowIndex"))
655 Вызывает Sig.Outputs.Emplace(FNiagaraTypeDefinition::GetBoolDef(), TEXT("IsValid"))
656 Записывает в Sig.RequiredOutputs значение Sig.Outputs.Num()
657 Вызывает Sig.SetDescription(LOCTEXT("GetRowDesc", "Returns data from the table using the provided row index.  If the row is invalid or the column is invalid the output for the attributes will be 0."))
660 Объявляет — FNiagaraFunctionSignature& Sig = OutFunctions.Emplace_GetRef(DefaultSig);
661 Записывает в Sig.Name значение NAME_GetFilteredRow
662 Вызывает Sig.Inputs.Emplace(FNiagaraTypeDefinition::GetIntDef(), TEXT("FilteredRowIndex"))
663 Вызывает Sig.Outputs.Emplace(FNiagaraTypeDefinition::GetBoolDef(), TEXT("IsValid"))
664 Записывает в Sig.RequiredOutputs значение Sig.Outputs.Num()
665 Вызывает Sig.SetDescription(LOCTEXT("GetRowFilteredDesc", "Returns data from the table using the provided filtered row index.  If the filtered row is invalid or the column is invalid the output for the attributes will be 0."))
```

<a id="sym-367931"></a>

## UNiagaraDataInterfaceDataTable::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 670 · function

```
void UNiagaraDataInterfaceDataTable::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * PerInstanceData,FVMExternalFunction & OutFunc)
```

AST · строки 670–706

```
672 Объявляет — using namespace NDIDataTableLocal;
674 Если ( BindingInfo.Name == NAME_IsValid )
676   Вызывает OutFunc.BindStatic(&VMIsValid)
678 Иначе
678   Если ( BindingInfo.Name == NAME_GetNumRows )
680     Вызывает OutFunc.BindStatic(&VMGetNumRows<false>)
682   Иначе
682     Если (BindingInfo.Name == NAME_GetNumFilteredRows)
684       Вызывает OutFunc.BindStatic(&VMGetNumRows<true>)
686     Иначе
686       Если ( BindingInfo.Name == NAME_GetRow )
688         Объявляет — const FInstanceData_GameThread* InstanceData_GT = reinterpret_cast<FInstanceData_GameThread*>(PerInstanceData);
689         Записывает в OutFunc значение FVMExternalFunction::CreateLambda( [VariadicReadOffsets = InstanceData_GT->CreateVariadicReadTable(BindingInfo)](FVectorVMExternalFunctionContext& Context) { VMGetRow<false>(Context, VariadicReadOffsets); } )
696       Иначе
696         Если ( BindingInfo.Name == NAME_GetFilteredRow )
698           Объявляет — const FInstanceData_GameThread* InstanceData_GT = reinterpret_cast<FInstanceData_GameThread*>(PerInstanceData);
699           Записывает в OutFunc значение FVMExternalFunction::CreateLambda( [VariadicReadOffsets=InstanceData_GT->CreateVariadicReadTable(BindingInfo)](FVectorVMExternalFunctionContext& Context) { VMGetRow<true>(Context, VariadicReadOffsets); } )
```

<a id="sym-367932"></a>

## UNiagaraDataInterfaceDataTable::GetVMExternalFunction::__anon6c9e59fc0502

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 691 · function

```
UNiagaraDataInterfaceDataTable::GetVMExternalFunction::__anon6c9e59fc0502(FVectorVMExternalFunctionContext& Context)
```

Лямбда AST · строки 691–693

```
690 Захват лямбды — [VariadicReadOffsets = InstanceData_GT->CreateVariadicReadTable(BindingInfo)]
692 Вызывает VMGetRow<false>(Context, VariadicReadOffsets)
```

<a id="sym-367933"></a>

## UNiagaraDataInterfaceDataTable::GetVMExternalFunction::__anon6c9e59fc0602

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 701 · function

```
UNiagaraDataInterfaceDataTable::GetVMExternalFunction::__anon6c9e59fc0602(FVectorVMExternalFunctionContext& Context)
```

Лямбда AST · строки 701–703

```
700 Захват лямбды — [VariadicReadOffsets=InstanceData_GT->CreateVariadicReadTable(BindingInfo)]
702 Вызывает VMGetRow<true>(Context, VariadicReadOffsets)
```

<a id="sym-367934"></a>

## UNiagaraDataInterfaceDataTable::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 709 · function

```
void UNiagaraDataInterfaceDataTable::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

AST · строки 709–725

```
711 Объявляет — using namespace NDIDataTableLocal;
713 Объявляет — const FGpuAttributeHelper AttributeHelper(ParamInfo);
714 Вызывает OutHLSL.Appendf( TEXT("uint4 %s_AttributeReadOffset[%d];\n"), *ParamInfo.DataInterfaceHLSLSymbol, FMath::DivideAndRoundUp(FMath::Max(AttributeHelper.Attributes.Num(), 1), 4) )
720 Объявляет — const TMap<FString, FStringFormatArg> TemplateArgs = { {TEXT("ParameterName"), ParamInfo.DataInterfaceHLSLSymbol}, };
724 Вызывает AppendTemplateHLSL(OutHLSL, TemplateShaderFilePath, TemplateArgs)
```

<a id="sym-367935"></a>

## UNiagaraDataInterfaceDataTable::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 727 · function

```
bool UNiagaraDataInterfaceDataTable::GetFunctionHLSL(const FNiagaraDataInterfaceHlslGenerationContext & HlslGenContext,FString & OutHLSL)
```

AST · строки 727–765

```
729 Объявляет — using namespace NDIDataTableLocal;
731 Объявляет — const FNiagaraDataInterfaceGeneratedFunction& FunctionInfo = HlslGenContext.GetFunctionInfo();
732 Объявляет — const FString& DataInterfaceHLSLSymbol = HlslGenContext.ParameterInfo.DataInterfaceHLSLSymbol;
734 Если (FunctionInfo.DefinitionName == NAME_GetFilteredRow || FunctionInfo.DefinitionName == NAME_GetRow)
736   Объявляет — const FGpuAttributeHelper AttributeHelper(HlslGenContext.ParameterInfo);
738   Объявляет — const TCHAR* RowOffsetGetter = FunctionInfo.DefinitionName == NAME_GetFilteredRow ? TEXT("GetFilteredRowReadOffset_") : TEXT("GetRowReadOffset_");
739   Объявляет — const TCHAR* RowIndexValue = FunctionInfo.DefinitionName == NAME_GetFilteredRow ? TEXT("In_FilteredRowIndex") : TEXT("In_RowIndex");
741   Вызывает OutHLSL.Appendf(TEXT("void %s%s\n"), *FunctionInfo.InstanceName, *HlslGenContext.GetSanitizedFunctionParameters(HlslGenContext.GetFunctionSignature()))
742   Вызывает OutHLSL.Append(TEXT("{\n"))
743   Вызывает OutHLSL.Appendf(TEXT("\tconst uint RowReadOffset = %s%s(%s, Out_IsValid);\n"), RowOffsetGetter, *DataInterfaceHLSLSymbol, RowIndexValue)
744   Перебор — for (const FNiagaraVariableCommonReference& OutputVariable : FunctionInfo.VariadicOutputs)
746     Вызывает OutHLSL.Appendf( TEXT("\tReadValue_%s(RowReadOffset, %d, Out_%s);\n"), *DataInterfaceHLSLSymbol, AttributeHelper.GetAttributeIndex(OutputVariable), *HlslGenContext.GetSanitizedSymbolName(OutputVariable.Name.ToString()) )
753   Вызывает OutHLSL.Append(TEXT("}\n"))
754   Возвращает true
758 Объявляет — static TArray<FName> HlslTemplateFunctions = { NAME_IsValid, NAME_GetNumRows, NAME_GetNumFilteredRows, };
764 Возвращает HlslTemplateFunctions.Contains(FunctionInfo.DefinitionName)
```

<a id="sym-367936"></a>

## UNiagaraDataInterfaceDataTable::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 767 · function

```
bool UNiagaraDataInterfaceDataTable::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

AST · строки 767–775

```
769 Объявляет — using namespace NDIDataTableLocal;
771 Объявляет — bool bSuccess = Super::AppendCompileHash(InVisitor);
772 Вызывает InVisitor->UpdateShaderFile(TemplateShaderFilePath)
773 Вызывает InVisitor->UpdateShaderParameters<FShaderParameters>()
774 Возвращает bSuccess
```

<a id="sym-367937"></a>

## UNiagaraDataInterfaceDataTable::PostCompile

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 777 · function

```
void UNiagaraDataInterfaceDataTable::PostCompile(const UNiagaraSystem & OwningSystem)
```

AST · строки 777–817

```
779 Объявляет — using namespace NDIDataTableLocal;
781 Вызывает Super::PostCompile(OwningSystem)
783 Записывает в bCreateFilteredTable значение true
785 Объявляет — static const TArray<FName> AllTableFunctions = { NAME_GetRow, NAME_GetNumRows };
787 Вызывает FNiagaraDataInterfaceUtilities::ForEachVMFunction( this, &OwningSystem, [this](const UNiagaraScript* Script, const FVMExternalFunctionBindingInfo& FunctionBinding) -> bool { if (AllTableFunctions.Contains(FunctionBinding.Name)) { bCreateFilteredTable = false; return false; } return true; } )
800 Если (bCreateFilteredTable == true)
802   Вызывает FNiagaraDataInterfaceUtilities::ForEachGpuFunction( this, &OwningSystem, [this](const UNiagaraScript* Script, const FNiagaraDataInterfaceGeneratedFunction& FunctionBinding) -> bool { if (AllTableFunctions.Contains(FunctionBinding.DefinitionName)) { bCreateFilteredTable = false; return false; } return true; } )
```

<a id="sym-367938"></a>

## UNiagaraDataInterfaceDataTable::PostCompile::__anon6c9e59fc0702

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 791 · function

```
bool UNiagaraDataInterfaceDataTable::PostCompile::__anon6c9e59fc0702(const UNiagaraScript* Script, const FVMExternalFunctionBindingInfo& FunctionBinding)
```

Лямбда AST · строки 791–798

```
790 Захват лямбды — [this]
792 Если (AllTableFunctions.Contains(FunctionBinding.Name))
794   Записывает в bCreateFilteredTable значение false
795   Возвращает false
797 Возвращает true
```

<a id="sym-367939"></a>

## UNiagaraDataInterfaceDataTable::PostCompile::__anon6c9e59fc0802

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 806 · function

```
bool UNiagaraDataInterfaceDataTable::PostCompile::__anon6c9e59fc0802(const UNiagaraScript* Script, const FNiagaraDataInterfaceGeneratedFunction& FunctionBinding)
```

Лямбда AST · строки 806–813

```
805 Захват лямбды — [this]
807 Если (AllTableFunctions.Contains(FunctionBinding.DefinitionName))
809   Записывает в bCreateFilteredTable значение false
810   Возвращает false
812 Возвращает true
```

<a id="sym-367940"></a>

## UNiagaraDataInterfaceDataTable::CreateShaderStorage

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 820 · function

```
FNiagaraDataInterfaceParametersCS * UNiagaraDataInterfaceDataTable::CreateShaderStorage(const FNiagaraDataInterfaceGPUParamInfo & ParameterInfo,const FShaderParameterMap & ParameterMap) const
```

AST · строки 820–833

```
822 Объявляет — using namespace NDIDataTableLocal;
824 Объявляет — const FGpuAttributeHelper AttributeHelper(ParameterInfo);
826 Объявляет — FShaderStorage* ShaderStorage = new FShaderStorage();
827 Вызывает ShaderStorage->AttributeNames.Reserve(AttributeHelper.Attributes.Num())
828 Перебор — for (const FNiagaraVariableBase& Attribute : AttributeHelper.Attributes)
830   Вызывает ShaderStorage->AttributeNames.Add(Attribute.GetName())
832 Возвращает ShaderStorage
```

<a id="sym-367941"></a>

## UNiagaraDataInterfaceDataTable::GetShaderStorageType

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 835 · function

```
const FTypeLayoutDesc * UNiagaraDataInterfaceDataTable::GetShaderStorageType() const
```

AST · строки 835–839

```
837 Объявляет — using namespace NDIDataTableLocal;
838 Возвращает &StaticGetTypeLayoutDesc<FShaderStorage>()
```

<a id="sym-367942"></a>

## UNiagaraDataInterfaceDataTable::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 841 · function

```
void UNiagaraDataInterfaceDataTable::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

AST · строки 841–850

```
843 Объявляет — using namespace NDIDataTableLocal;
845 Объявляет — const FGpuAttributeHelper AttributeHelper(ShaderParametersBuilder.GetGeneratedFunctions());
846 Объявляет — const int32 NumAttributes = FMath::DivideAndRoundUp(FMath::Max(AttributeHelper.Attributes.Num(), 1), 4);
847 Вызывает ShaderParametersBuilder.AddLooseParamArray<FUintVector4>(TEXT("AttributeReadOffset"), NumAttributes)
849 Вызывает ShaderParametersBuilder.AddNestedStruct<FShaderParameters>()
```

<a id="sym-367943"></a>

## UNiagaraDataInterfaceDataTable::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 852 · function

```
void UNiagaraDataInterfaceDataTable::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

AST · строки 852–881

```
854 Объявляет — using namespace NDIDataTableLocal;
856 Объявляет — FNDIProxy& DIProxy = Context.GetProxy<FNDIProxy>();
857 Объявляет — FInstanceData_RenderThread& InstanceData = DIProxy.PerInstanceData_RenderThread.FindChecked(Context.GetSystemInstanceID());
859 Объявляет — const FShaderStorage& ShaderStorage = Context.GetShaderStorage<FShaderStorage>();
860 Объявляет — const uint32 NumAttributes4 = FMath::DivideAndRoundUp(FMath::Max(ShaderStorage.AttributeNames.Num(), 1), 4);
862 Объявляет — FInstanceData_RenderThread::FAttributeArray& AttributeReadOffsets = InstanceData.AttributeReadOffsets.FindOrAdd(uintptr_t(&ShaderStorage));
863 Если (AttributeReadOffsets.IsEmpty())
865   Вызывает AttributeReadOffsets.AddZeroed(NumAttributes4 * 4)
866   Цикл — for ( int32 i=0; i < ShaderStorage.AttributeNames.Num(); ++i )
868     Записывает в AttributeReadOffsets[i] значение InstanceData.BuiltDataTable->GetColumnByteOffset(ShaderStorage.AttributeNames[i])
871 Объявляет — TArrayView<FUintVector4> AttributeIndices = Context.GetParameterLooseArray<FUintVector4>(NumAttributes4);
872 Вызывает FMemory::Memcpy(AttributeIndices.GetData(), AttributeReadOffsets.GetData(), AttributeReadOffsets.Num() * AttributeReadOffsets.GetTypeSize())
874 Объявляет — FShaderParameters* ShaderParameters = Context.GetParameterNestedStruct<FShaderParameters>();
875 Записывает в ShaderParameters->NumRows значение InstanceData.BuiltDataTable->GetNumRows()
876 Записывает в ShaderParameters->RowStride значение InstanceData.BuiltDataTable->GetRowStride()
877 Записывает в ShaderParameters->InvalidRowReadOffset значение InstanceData.BuiltDataTable->GetInvalidRowReadOffset()
878 Записывает в ShaderParameters->NumFilteredRows значение InstanceData.NumFilteredRows
879 Записывает в ShaderParameters->TableDataBuffer значение InstanceData.BuiltDataTable->GetGpuRowDataSrv(Context.GetGraphBuilder())
880 Записывает в ShaderParameters->FilteredRowDataOffsetBuffer значение InstanceData.FilteredRowDataOffsetBuffer.SRV
```

<a id="sym-367944"></a>

## UNiagaraDataInterfaceDataTable::IsReadFunction

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 884 · function

```
bool UNiagaraDataInterfaceDataTable::IsReadFunction(const FNiagaraFunctionSignature & Signature)
```

AST · строки 884–889

```
886 Объявляет — using namespace NDIDataTableLocal;
888 Возвращает Signature.Name == NAME_GetRow || Signature.Name == NAME_GetFilteredRow
```

<a id="sym-367945"></a>

## UNiagaraDataInterfaceDataTable::GetVariablesFromDataTable

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDataTable.cpp, строка 891 · function

```
TArray<FNiagaraVariableBase> UNiagaraDataInterfaceDataTable::GetVariablesFromDataTable(const UDataTable * DataTable)
```

AST · строки 891–942

```
893 Объявляет — UScriptStruct* RowStruct = DataTable ? DataTable->RowStruct.Get() : nullptr;
894 Если (RowStruct == nullptr)
896   Возвращает {}
899 Объявляет — TArray<FNiagaraVariableBase> Variables;
900 Цикл — for (FProperty* Property = RowStruct->PropertyLink; Property != nullptr; Property = Property->PropertyLinkNext)
902   Объявляет — const FName PropertyName(*RowStruct->GetAuthoredNameForField(Property));
904   Если (Property->IsA<const FIntProperty>())
906     Вызывает Variables.Emplace(FNiagaraTypeDefinition::GetIntDef(), PropertyName)
908   Иначе
908     Если (Property->IsA<const FFloatProperty>())
910       Вызывает Variables.Emplace(FNiagaraTypeDefinition::GetFloatDef(), PropertyName)
912     Иначе
912       Если (Property->IsA<const FDoubleProperty>())
914         Вызывает Variables.Emplace(FNiagaraTypeDefinition::GetFloatDef(), PropertyName)
916       Иначе
916         Если (const FStructProperty* StructProperty = CastField<const FStructProperty>(Property))
918           Если (StructProperty->Struct == TBaseStructure<FVector2D>::Get())
920             Вызывает Variables.Emplace(FNiagaraTypeDefinition::GetVec2Def(), PropertyName)
922           Иначе
922             Если (StructProperty->Struct == TBaseStructure<FVector>::Get())
924               Вызывает Variables.Emplace(FNiagaraTypeDefinition::GetVec3Def(), PropertyName)
926             Иначе
926               Если (StructProperty->Struct == TBaseStructure<FVector4>::Get())
928                 Вызывает Variables.Emplace(FNiagaraTypeDefinition::GetVec4Def(), PropertyName)
930               Иначе
930                 Если (StructProperty->Struct == TBaseStructure<FQuat>::Get())
932                   Вызывает Variables.Emplace(FNiagaraTypeDefinition::GetQuatDef(), PropertyName)
934                 Иначе
934                   Если (StructProperty->Struct == TBaseStructure<FLinearColor>::Get())
936                     Вызывает Variables.Emplace(FNiagaraTypeDefinition::GetColorDef(), PropertyName)
941 Возвращает Variables
```

<a id="sym-367946"></a>

## FNDIDebugDrawInstanceData_GameThread::FNDIDebugDrawInstanceData_GameThread

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 43 · function

```
FNDIDebugDrawInstanceData_GameThread::FNDIDebugDrawInstanceData_GameThread()
```

AST · строки 43–46

```
44 Пустое тело функции.
```

<a id="sym-367947"></a>

## FNDIDebugDrawInstanceData_GameThread::AddLine

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 50 · function

```
void FNDIDebugDrawInstanceData_GameThread::AddLine(const FVector3f & Start,const FVector3f & End,const FLinearColor & Color)
```

AST · строки 50–65

```
53 Объявляет — FScopeLock RWLock(&LineBufferLock);
55 Если (OverrideMaxLineInstances == 0 || uint32(LineBuffer.Num()) < OverrideMaxLineInstances)
57   Объявляет — auto& Line = LineBuffer.AddDefaulted_GetRef();
58   Записывает в Line.Start значение Start
59   Записывает в Line.End значение End
60   Записывает в Line.Color значение uint32(FMath::Clamp(Color.R, 0.0f, 1.0f) * 255.0f) << 24
61   Обновляет Line.Color операцией |= с uint32(FMath::Clamp(Color.G, 0.0f, 1.0f) * 255.0f) << 16
62   Обновляет Line.Color операцией |= с uint32(FMath::Clamp(Color.B, 0.0f, 1.0f) * 255.0f) << 8
63   Обновляет Line.Color операцией |= с uint32(FMath::Clamp(Color.A, 0.0f, 1.0f) * 255.0f) << 0
```

<a id="sym-367948"></a>

## FNDIDebugDrawInstanceData_GameThread::AddSphere

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 67 · function

```
void FNDIDebugDrawInstanceData_GameThread::AddSphere(const FVector3f & Location,float Radius,int32 Segments,const FLinearColor & Color)
```

AST · строки 67–70

```
69 Вызывает AddSphere(Location, FVector3f(Radius), FQuat4f::Identity, FQuat4f::Identity, FVector3f::OneVector, Segments, true, true, true, Color)
```

<a id="sym-367949"></a>

## FNDIDebugDrawInstanceData_GameThread::AddSphere

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 72 · function

```
void FNDIDebugDrawInstanceData_GameThread::AddSphere(const FVector3f & Location,const FVector3f & Radius,const FQuat4f & AxisRotator,const FQuat4f & WorldRotate,const FVector3f & WorldScale,int32 Segments,bool bHemiX,bool bHemiY,bool bHemiZ,const FLinearColor & Color)
```

AST · строки 72–127

```
74 Объявляет — const float uinc = 2.0f * PI / float(Segments);
76 Объявляет — float ux = 0.0f;
77 Объявляет — float SinX0 = FMath::Sin(ux);
78 Объявляет — float CosX0 = FMath::Cos(ux);
79 Объявляет — FVector3f LerpVector = FVector3f(bHemiX ? 0.0f : 1.0f, bHemiY ? 0.0f : 1.0f, bHemiZ ? 0.0f : 1.0f);
80 Объявляет — FTransform3f LocalToWorld;
81 Вызывает LocalToWorld.SetComponents(WorldRotate, FVector3f::ZeroVector, WorldScale)
83 Цикл — for (int x = 0; x < Segments; ++x)
85   Обновляет ux операцией += с uinc
86   Объявляет — const float SinX1 = FMath::Sin(ux);
87   Объявляет — const float CosX1 = FMath::Cos(ux);
89   Объявляет — float uy = 0.0f;
90   Объявляет — float SinY0 = FMath::Sin(uy);
91   Объявляет — float CosY0 = FMath::Cos(uy);
92   Цикл — for (int y = 0; y < Segments; ++y)
94     Обновляет uy операцией += с uinc
95     Объявляет — const float SinY1 = FMath::Sin(uy);
96     Объявляет — const float CosY1 = FMath::Cos(uy);
99     Объявляет — FVector3f A = FVector3f(CosX0 * CosY0, SinY0, SinX0 * CosY0);
100     Объявляет — FVector3f B = FVector3f(CosX1 * CosY0, SinY0, SinX1 * CosY0);
101     Объявляет — FVector3f C = FVector3f(CosX0 * CosY1, SinY1, SinX0 * CosY1);
104     Записывает в A значение FMath::Lerp(A, A.GetAbs(), LerpVector) * Radius
105     Записывает в B значение FMath::Lerp(B, B.GetAbs(), LerpVector) * Radius
106     Записывает в C значение FMath::Lerp(C, C.GetAbs(), LerpVector) * Radius
109     Записывает в A значение AxisRotator.RotateVector(A)
110     Записывает в B значение AxisRotator.RotateVector(B)
111     Записывает в C значение AxisRotator.RotateVector(C)
113     Объявляет — const FVector3f Point0 = Location + LocalToWorld.TransformVector(A);
114     Объявляет — const FVector3f Point1 = Location + LocalToWorld.TransformVector(B);
115     Объявляет — const FVector3f Point2 = Location + LocalToWorld.TransformVector(C);
117     Вызывает AddLine(Point0, Point1, Color)
118     Вызывает AddLine(Point0, Point2, Color)
120     Записывает в SinY0 значение SinY1
121     Записывает в CosY0 значение CosY1
124   Записывает в SinX0 значение SinX1
125   Записывает в CosX0 значение CosX1
```

<a id="sym-367950"></a>

## FNDIDebugDrawInstanceData_GameThread::AddBox

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 129 · function

```
void FNDIDebugDrawInstanceData_GameThread::AddBox(const FVector3f & Location,const FQuat4f & Rotation,const FVector3f & Extents,const FLinearColor & Color)
```

Передаёт управление AddBox с аргументами Location, Rotation, Extents, FQuat4f::Identity, FVector3f::OneVector, Color. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает AddBox(Location, Rotation, Extents, FQuat4f::Identity, FVector3f::OneVector, Color)
```

<a id="sym-367951"></a>

## FNDIDebugDrawInstanceData_GameThread::AddBox

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 134 · function

```
void FNDIDebugDrawInstanceData_GameThread::AddBox(const FVector3f & Location,const FQuat4f & Rotation,const FVector3f & Extents,const FQuat4f & WorldRotate,const FVector3f & WorldScale,const FLinearColor & Color)
```

AST · строки 134–161

```
136 Объявляет — FTransform3f LocalToWorld;
137 Вызывает LocalToWorld.SetComponents(WorldRotate, FVector3f::ZeroVector, WorldScale)
138 Объявляет — const FVector3f Points[] = { Location + LocalToWorld.TransformVector(Rotation.RotateVector(FVector3f(Extents.X, Extents.Y, Extents.Z))), Location + LocalToWorld.TransformVector(Rotation.RotateVector(FVector3f(-Extents.X, Extents.Y, Extents.Z))), Location + LocalToWorld.TransformVector(Rotation.RotateVector(FVector3f(-Extents.X, -Extents.Y, Extents.Z))), Location + LocalToWorld.TransformVector(Rotation.RotateVector(FVector3f(Extents.X, -Extents.Y, Extents.Z))), Location + LocalToWorld.TransformVector(Rotation.RotateVector(FVector3f(Extents.X, Extents.Y, -Extents.Z))), Location + LocalToWorld.TransformVector(Rotation.RotateVector(FVector3f(-Extents.X, Extents.Y, -Extents.Z))), Location + LocalToWorld.TransformVector(Rotation.RotateVector(FVector3f(-Extents.X, -Extents.Y, -Extents.Z))), Location + LocalToWorld.TransformVector(Rotation.RotateVector(FVector3f(Extents.X, -Extents.Y, -Extents.Z))), };
149 Вызывает AddLine(Points[0], Points[1], Color)
150 Вызывает AddLine(Points[1], Points[2], Color)
151 Вызывает AddLine(Points[2], Points[3], Color)
152 Вызывает AddLine(Points[3], Points[0], Color)
153 Вызывает AddLine(Points[4], Points[5], Color)
154 Вызывает AddLine(Points[5], Points[6], Color)
155 Вызывает AddLine(Points[6], Points[7], Color)
156 Вызывает AddLine(Points[7], Points[4], Color)
157 Вызывает AddLine(Points[0], Points[4], Color)
158 Вызывает AddLine(Points[1], Points[5], Color)
159 Вызывает AddLine(Points[2], Points[6], Color)
160 Вызывает AddLine(Points[3], Points[7], Color)
```

<a id="sym-367952"></a>

## FNDIDebugDrawInstanceData_GameThread::AddCircle

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 163 · function

```
void FNDIDebugDrawInstanceData_GameThread::AddCircle(const FVector3f & Location,const FVector3f & XAxis,const FVector3f & YAxis,float Scale,int32 Segments,const FLinearColor & Color)
```

AST · строки 163–180

```
165 Объявляет — const FVector3f X = XAxis * Scale;
166 Объявляет — const FVector3f Y = YAxis * Scale;
168 Объявляет — const float d = 2.0f * PI / float(Segments);
169 Объявляет — float u = 0.0f;
171 Объявляет — FVector3f LastPoint = Location + (X * FMath::Cos(u)) + (Y * FMath::Sin(u));
173 Цикл — for (int32 x = 0; x < Segments; ++x)
175   Обновляет u операцией += с d
176   Объявляет — const FVector3f CurrPoint = Location + (X * FMath::Cos(u)) + (Y * FMath::Sin(u));
177   Вызывает AddLine(LastPoint, CurrPoint, Color)
178   Записывает в LastPoint значение CurrPoint
```

<a id="sym-367953"></a>

## FNDIDebugDrawInstanceData_GameThread::AddRectangle

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 182 · function

```
void FNDIDebugDrawInstanceData_GameThread::AddRectangle(const FVector3f & Location,const FVector3f & XAxis,const FVector3f & YAxis,const FVector2f & Extents,const FIntPoint & Segments,const FLinearColor & Color,bool bUnbounded)
```

AST · строки 182–215

```
184 Объявляет — const FVector3f XAxisNorm = XAxis.GetSafeNormal();
185 Объявляет — const FVector3f YAxisNorm = YAxis.GetSafeNormal();
187 Объявляет — const FIntPoint NumSegments = FIntPoint(FMath::Clamp(Segments.X, bUnbounded ? 2 : 1, 16), FMath::Clamp(Segments.Y, bUnbounded ? 2 : 1, 16));
189 Объявляет — const FVector3f StartPosition = Location - ((XAxisNorm * Extents.X) + (YAxisNorm * Extents.Y));
190 Объявляет — const FVector2f Step = (Extents * 2) / NumSegments;
191 Объявляет — const FVector3f StepX = XAxisNorm * Step.X;
192 Объявляет — const FVector3f StepY = YAxisNorm * Step.Y;
194 Объявляет — const int32 LowerBound = bUnbounded ? 1 : 0;
195 Объявляет — const int32 UpperBoundX = bUnbounded ? FMath::Max(NumSegments.X - 1, 1) : NumSegments.X;
196 Объявляет — const int32 UpperBoundY = bUnbounded ? FMath::Max(NumSegments.Y - 1, 1) : NumSegments.Y;
199 Цикл — for (int32 X = LowerBound; X <= UpperBoundX; X++)
201   Объявляет — FVector3f LineStart = StartPosition + (StepX * X);
202   Объявляет — FVector3f LineEnd = LineStart + (StepY * NumSegments.Y);
204   Вызывает AddLine(LineStart, LineEnd, Color)
208 Цикл — for (int32 Y = LowerBound; Y <= UpperBoundY; Y++)
210   Объявляет — FVector3f LineStart = StartPosition + (StepY * Y);
211   Объявляет — FVector3f LineEnd = LineStart + (StepX * NumSegments.X);
213   Вызывает AddLine(LineStart, LineEnd, Color)
```

<a id="sym-367954"></a>

## FNDIDebugDrawInstanceData_GameThread::AddCylinder

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 217 · function

```
void FNDIDebugDrawInstanceData_GameThread::AddCylinder(const FVector3f & Location,const FVector3f & Axis,float Height,float Radius,int32 NumHeightSegments,int32 NumRadiusSegments,const FLinearColor & Color)
```

AST · строки 217–222

```
219 Объявляет — FQuat4f Rotation = FQuat4f::FindBetweenNormals(FVector3f::UpVector, Axis);
221 Вызывает AddCylinder(Location, Rotation, Height, Radius, NumHeightSegments, NumRadiusSegments, Color, false, false, FVector3f::OneVector, true)
```

<a id="sym-367955"></a>

## FNDIDebugDrawInstanceData_GameThread::AddCylinder

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 224 · function

```
void FNDIDebugDrawInstanceData_GameThread::AddCylinder(const FVector3f & Location,const FQuat4f & Rotation,float Height,float Radius,int32 NumHeightSegments,int32 NumRadiusSegments,const FLinearColor & Color,bool bHemiXDraw,bool bHemiYDraw,const FVector3f & NonUniformScale,bool bCenterVertically)
```

AST · строки 224–268

```
226 Если (NumHeightSegments == 0 || NumRadiusSegments == 0)
228   Завершает вызов без значения
231 Объявляет — const FVector3f HeightVector = FVector3f::ZAxisVector * Height;
232 Объявляет — const FVector3f HalfHeightOffset = bCenterVertically? HeightVector * 0.5f : FVector3f::ZeroVector;
233 Объявляет — const FVector3f AxisStep = FVector3f::ZAxisVector * Height / NumHeightSegments;
235 Объявляет — const FVector3f HemisphereMask = FVector3f(bHemiXDraw ? 1.0f : 0.0f, bHemiYDraw ? 1.0f : 0.0f, 0.0f);
237 Объявляет — float CurrentRotation = 0.0f;
238 Объявляет — FVector3f LastPointNormal = (FVector3f::YAxisVector * FMath::Cos(CurrentRotation)) + (FVector3f::XAxisVector * FMath::Sin(CurrentRotation));
240 Цикл — for (int32 Idx = 1; Idx <= NumRadiusSegments; Idx++)
242   Записывает в CurrentRotation значение 2.0f * PI / float(NumRadiusSegments) * Idx
244   Объявляет — FVector3f CurrentPointNormal = (FVector3f::YAxisVector * FMath::Cos(CurrentRotation)) + (FVector3f::XAxisVector * FMath::Sin(CurrentRotation));
245   Записывает в CurrentPointNormal значение FMath::Lerp(CurrentPointNormal, CurrentPointNormal.GetAbs(), HemisphereMask)
247   Объявляет — const FVector3f LastBottom = LastPointNormal * Radius - HalfHeightOffset;
248   Объявляет — const FVector3f LastTop = LastPointNormal * Radius + HeightVector - HalfHeightOffset;
250   Объявляет — const FVector3f CurrentBottom = CurrentPointNormal * Radius - HalfHeightOffset;
251   Объявляет — const FVector3f CurrentTop = CurrentPointNormal * Radius + HeightVector - HalfHeightOffset;
255   Вызывает AddLine(Location + Rotation.RotateVector(CurrentBottom * NonUniformScale), Location + Rotation.RotateVector(CurrentTop * NonUniformScale), Color)
258   Вызывает AddLine(Location + Rotation.RotateVector(LastBottom * NonUniformScale), Location + Rotation.RotateVector(CurrentBottom * NonUniformScale), Color)
261   Цикл — for (int32 HeightIdx = 1; HeightIdx <= NumHeightSegments; HeightIdx++)
263     Вызывает AddLine(Location + Rotation.RotateVector((LastBottom + AxisStep * HeightIdx) * NonUniformScale), Location + Rotation.RotateVector((CurrentBottom + AxisStep * HeightIdx) * NonUniformScale), Color)
266   Записывает в LastPointNormal значение CurrentPointNormal
```

<a id="sym-367956"></a>

## FNDIDebugDrawInstanceData_GameThread::AddCone

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 270 · function

```
void FNDIDebugDrawInstanceData_GameThread::AddCone(const FVector3f & Location,const FVector3f & Axis,float Height,float RadiusTop,float RadiusBottom,int32 NumHeightSegments,int32 NumRadiusSegments,const FLinearColor & Color)
```

AST · строки 270–275

```
272 Объявляет — FQuat4f Rotation = FQuat4f::FindBetweenVectors(FVector3f::UpVector, Axis);
274 Вызывает AddCone(Location, Rotation, Height, RadiusTop, RadiusBottom, NumHeightSegments, NumRadiusSegments, Color, FVector3f::OneVector, true)
```

<a id="sym-367957"></a>

## FNDIDebugDrawInstanceData_GameThread::AddCone

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 277 · function

```
void FNDIDebugDrawInstanceData_GameThread::AddCone(const FVector3f & Location,const FQuat4f & Rotation,float Height,float RadiusTop,float RadiusBottom,int32 NumHeightSegments,int32 NumRadiusSegments,const FLinearColor & Color,const FVector3f & NonUniformScale,bool bCenterVertically)
```

AST · строки 277–318

```
279 Записывает в NumHeightSegments значение FMath::Clamp(NumHeightSegments, 2, 32)
280 Записывает в NumRadiusSegments значение FMath::Clamp(NumRadiusSegments, 3, 32)
282 Объявляет — const FVector3f HeightVector = FVector3f::ZAxisVector * Height;
283 Объявляет — const FVector3f HalfHeightOffset = bCenterVertically ? HeightVector * 0.5f : FVector3f::ZeroVector;
284 Объявляет — const FVector3f AxisStep = FVector3f::ZAxisVector * Height / float(NumHeightSegments - 1);
286 Объявляет — const float HeightSegmentStepAlpha = 1.0f / float(NumHeightSegments - 1);
288 Объявляет — float CurrentRotation = 0.0f;
289 Объявляет — FVector3f LastPointNormal = (FVector3f::YAxisVector * FMath::Cos(CurrentRotation)) + (FVector3f::XAxisVector * FMath::Sin(CurrentRotation));
291 Цикл — for (int32 Idx = 1; Idx <= NumRadiusSegments; Idx++)
293   Записывает в CurrentRotation значение 2.0f * PI / float(NumRadiusSegments) * Idx
295   Объявляет — FVector3f CurrentPointNormal = (FVector3f::YAxisVector * FMath::Cos(CurrentRotation)) + (FVector3f::XAxisVector * FMath::Sin(CurrentRotation));
297   Объявляет — const FVector3f CurrentBottom = CurrentPointNormal * RadiusBottom - HalfHeightOffset;
298   Объявляет — const FVector3f CurrentTop = CurrentPointNormal * RadiusTop + HeightVector - HalfHeightOffset;
301   Вызывает AddLine(Location + Rotation.RotateVector(CurrentBottom * NonUniformScale), Location + Rotation.RotateVector(CurrentTop * NonUniformScale), Color)
304   Цикл — for (int32 HeightIdx = 0; HeightIdx < NumHeightSegments; HeightIdx++)
306     Объявляет — float RingRadius = FMath::Lerp(RadiusBottom, RadiusTop, HeightSegmentStepAlpha * HeightIdx);
308     Объявляет — const FVector3f RingOffset = AxisStep * HeightIdx;
310     Объявляет — const FVector3f LastRingPosition = LastPointNormal * RingRadius + RingOffset - HalfHeightOffset;
311     Объявляет — const FVector3f CurrentRingPosition = CurrentPointNormal * RingRadius + RingOffset - HalfHeightOffset;
313     Вызывает AddLine(Location + Rotation.RotateVector(LastRingPosition * NonUniformScale), Location + Rotation.RotateVector(CurrentRingPosition * NonUniformScale), Color)
316   Записывает в LastPointNormal значение CurrentPointNormal
```

<a id="sym-367958"></a>

## FNDIDebugDrawInstanceData_GameThread::AddTorus

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 321 · function

```
void FNDIDebugDrawInstanceData_GameThread::AddTorus(const FVector3f & Location,const FVector3f & Axis,float MajorRadius,float MinorRadius,int32 MajorRadiusSegments,int32 MinorRadiusSegments,const FLinearColor & Color)
```

AST · строки 321–364

```
323 Записывает в MinorRadiusSegments значение FMath::Clamp(MinorRadiusSegments, 3, 32)
324 Записывает в MajorRadiusSegments значение FMath::Clamp(MajorRadiusSegments, 3, 32)
326 Объявляет — const FVector3f AxisNorm = Axis.GetSafeNormal();
328 Объявляет — const FQuat4f AxisRotation = FQuat4f::FindBetweenNormals(FVector3f::UpVector, AxisNorm);
330 Объявляет — const FVector3f TangentX = AxisRotation.RotateVector(FVector3f::XAxisVector);
331 Объявляет — const FVector3f TangentY = AxisRotation.RotateVector(FVector3f::YAxisVector);
333 Объявляет — const float MajorRotationDelta = 2.0f * PI / float(MajorRadiusSegments);
334 Объявляет — const float MinorRotationDelta = 2.0f * PI / float(MinorRadiusSegments);
336 Объявляет — float CurrentMajorRotation = 0.0f;
337 Объявляет — FVector3f PreviousMajorNormal = (TangentX * FMath::Cos(CurrentMajorRotation)) + (TangentY * FMath::Sin(CurrentMajorRotation));
339 Цикл — for (int32 MajorIdx = 0; MajorIdx < MajorRadiusSegments; ++MajorIdx)
341   Обновляет CurrentMajorRotation операцией += с MajorRotationDelta
342   Объявляет — const FVector3f CurrentMajorNormal = (TangentX * FMath::Cos(CurrentMajorRotation)) + (TangentY * FMath::Sin(CurrentMajorRotation));
344   Объявляет — float CurrentMinorRotation = 0.0f;
345   Объявляет — FVector3f PreviousMinorNormal = (CurrentMajorNormal * FMath::Cos(CurrentMinorRotation)) + (AxisNorm * FMath::Sin(CurrentMinorRotation));
347   Цикл — for (int32 MinorIdx = 0; MinorIdx < MinorRadiusSegments; ++MinorIdx)
349     Обновляет CurrentMinorRotation операцией += с MinorRotationDelta
350     Объявляет — FVector3f CurrentMinorNormal = (CurrentMajorNormal * FMath::Cos(CurrentMinorRotation)) + (AxisNorm * FMath::Sin(CurrentMinorRotation));
352     Вызывает AddLine(Location + CurrentMajorNormal * MajorRadius + PreviousMinorNormal * MinorRadius, Location + CurrentMajorNormal * MajorRadius + CurrentMinorNormal * MinorRadius, Color)
354     Объявляет — FVector3f PreviousMajorMinorNormal = (PreviousMajorNormal * FMath::Cos(CurrentMinorRotation)) + (AxisNorm * FMath::Sin(CurrentMinorRotation));
355     Вызывает AddLine(Location + PreviousMajorNormal * MajorRadius + PreviousMajorMinorNormal * MinorRadius, Location + CurrentMajorNormal * MajorRadius + CurrentMinorNormal * MinorRadius, Color)
358     Записывает в PreviousMinorNormal значение CurrentMinorNormal
362   Записывает в PreviousMajorNormal значение CurrentMajorNormal
```

<a id="sym-367959"></a>

## FNDIDebugDrawInstanceData_GameThread::AddCoordinateSystem

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 366 · function

```
void FNDIDebugDrawInstanceData_GameThread::AddCoordinateSystem(const FVector3f & Location,const FQuat4f & Rotation,float Scale)
```

AST · строки 366–375

```
368 Объявляет — const FVector3f XAxis = Rotation.RotateVector(FVector3f(Scale, 0.0f, 0.0f));
369 Объявляет — const FVector3f YAxis = Rotation.RotateVector(FVector3f(0.0f, Scale, 0.0f));
370 Объявляет — const FVector3f ZAxis = Rotation.RotateVector(FVector3f(0.0f, 0.0f, Scale));
372 Вызывает AddLine(Location, Location + XAxis, FLinearColor::Red)
373 Вызывает AddLine(Location, Location + YAxis, FLinearColor::Green)
374 Вызывает AddLine(Location, Location + ZAxis, FLinearColor::Blue)
```

<a id="sym-367960"></a>

## FNDIDebugDrawInstanceData_GameThread::AddGrid2D

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 377 · function

```
void FNDIDebugDrawInstanceData_GameThread::AddGrid2D(const FVector3f & Center,const FQuat4f & Rotation,const FVector2f & Extents,const FIntPoint & NumCells,const FLinearColor & Color)
```

AST · строки 377–395

```
379 Объявляет — const FVector3f Corner = Center - Rotation.RotateVector(FVector3f(Extents.X, Extents.Y, 0.0f));
380 Объявляет — const FVector3f XLength = Rotation.RotateVector(FVector3f(Extents.X * 2.0f, 0.0f, 0.0f));
381 Объявляет — const FVector3f YLength = Rotation.RotateVector(FVector3f(0.0f, Extents.Y * 2.0f, 0.0f));
382 Объявляет — const FVector3f XDelta = XLength / float(NumCells.X);
383 Объявляет — const FVector3f YDelta = YLength / float(NumCells.Y);
385 Цикл — for (int X = 0; X <= NumCells.X; ++X)
387   Объявляет — const FVector3f XOffset = XDelta * float(X);
388   Цикл — for (int Y = 0; Y <= NumCells.Y; ++Y)
390     Объявляет — const FVector3f YOffset = YDelta * float(Y);
391     Вызывает AddLine(Corner + XOffset, Corner + XOffset + YLength, Color)
392     Вызывает AddLine(Corner + YOffset, Corner + YOffset + XLength, Color)
```

<a id="sym-367961"></a>

## FNDIDebugDrawInstanceData_GameThread::AddGrid3D

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 397 · function

```
void FNDIDebugDrawInstanceData_GameThread::AddGrid3D(const FVector3f & Center,const FQuat4f & Rotation,const FVector3f & Extents,const FIntVector & NumCells,const FLinearColor & Color)
```

AST · строки 397–425

```
399 Объявляет — const FVector3f Corner = Center - Rotation.RotateVector(Extents);
400 Объявляет — const FVector3f XLength = Rotation.RotateVector(FVector3f(Extents.X * 2.0f, 0.0f, 0.0f));
401 Объявляет — const FVector3f YLength = Rotation.RotateVector(FVector3f(0.0f, Extents.Y * 2.0f, 0.0f));
402 Объявляет — const FVector3f ZLength = Rotation.RotateVector(FVector3f(0.0f, 0.0f, Extents.Z * 2.0f));
403 Объявляет — const FVector3f XDelta = XLength / float(NumCells.X);
404 Объявляет — const FVector3f YDelta = YLength / float(NumCells.Y);
405 Объявляет — const FVector3f ZDelta = ZLength / float(NumCells.Z);
407 Цикл — for (int X = 0; X <= NumCells.X; ++X)
409   Объявляет — const FVector3f XOffset = XDelta * float(X);
410   Цикл — for (int Y = 0; Y <= NumCells.Y; ++Y)
412     Объявляет — const FVector3f YOffset = YDelta * float(Y);
413     Цикл — for (int Z = 0; Z <= NumCells.Z; ++Z)
415       Объявляет — const FVector3f ZOffset = ZDelta * float(Z);
417       Вызывает AddLine(Corner + ZOffset + XOffset, Corner + ZOffset + XOffset + YLength, Color)
418       Вызывает AddLine(Corner + ZOffset + YOffset, Corner + ZOffset + YOffset + XLength, Color)
420       Вызывает AddLine(Corner + XOffset + YOffset, Corner + XOffset + YOffset + ZLength, Color)
421       Вызывает AddLine(Corner + XOffset + ZOffset, Corner + XOffset + ZOffset + YLength, Color)
```

<a id="sym-367962"></a>

## FNDIDebugDrawInstanceData_GameThread::GetCompileTag

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 433 · function

```
TOptional<TYPE> FNDIDebugDrawInstanceData_GameThread::GetCompileTag(FNiagaraSystemInstance * SystemInstance,const UNiagaraScript * Script,const FNiagaraTypeDefinition & VarType,const FName & ParameterName)
```

AST · строки 433–436

```
435 Возвращает Script->GetCompilerTag<TYPE>(FNiagaraVariable(VarType, ParameterName), SystemInstance->GetOverrideParameters())
```

<a id="sym-367963"></a>

## FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::GetConcreteSource

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 446 · function

```
ENiagaraCoordinateSpace FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::GetConcreteSource(bool bVectorWasSet,const TOptional<ENiagaraCoordinateSpace> & SourceSpace)
```

AST · строки 446–462

```
448 Объявляет — ENiagaraCoordinateSpace SourceSpaceConcrete = ENiagaraCoordinateSpace::Simulation;
449 Если (SourceSpace.IsSet())
450   Записывает в SourceSpaceConcrete значение SourceSpace.GetValue()
452 Если (SourceSpaceConcrete == ENiagaraCoordinateSpace::Simulation && bSimSpaceIsLocal)
453   Записывает в SourceSpaceConcrete значение ENiagaraCoordinateSpace::Local
454 Иначе
454   Если (SourceSpaceConcrete == ENiagaraCoordinateSpace::Simulation)
455     Записывает в SourceSpaceConcrete значение ENiagaraCoordinateSpace::World
458 Если (bVectorWasSet)
459   Возвращает SourceSpaceConcrete
460 Иначе
461   Возвращает ENiagaraCoordinateSpace::Local
```

<a id="sym-367964"></a>

## FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::TransformVector

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 464 · function

```
void FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::TransformVector(bool bVectorWasSet,FVector3f & Vector,const TOptional<ENiagaraCoordinateSpace> & SourceSpace,ENiagaraCoordinateSpace DestSpace,const FNiagaraSystemInstance * SystemInstance)
```

AST · строки 464–485

```
466 Объявляет — ENiagaraCoordinateSpace SourceSpaceConcrete = GetConcreteSource(bVectorWasSet, SourceSpace);
467 Объявляет — ENiagaraCoordinateSpace DestSpaceConcrete = GetConcreteSource(true, DestSpace);
470 Если (SourceSpaceConcrete == DestSpaceConcrete)
471   Завершает вызов без значения
473 Если (SourceSpaceConcrete == ENiagaraCoordinateSpace::Local && DestSpaceConcrete == ENiagaraCoordinateSpace::World)
475   Записывает в Vector значение (FVector3f)SystemInstance->GetWorldTransform().TransformVector((FVector)Vector)
477 Иначе
477   Если (SourceSpaceConcrete == ENiagaraCoordinateSpace::World && DestSpaceConcrete == ENiagaraCoordinateSpace::Local)
479     Записывает в Vector значение (FVector3f)SystemInstance->GetWorldTransform().InverseTransformVector((FVector)Vector)
481   Иначе
483     Вызывает UE_LOGF(LogNiagara, Warning, "Unknown space!")
```

<a id="sym-367965"></a>

## FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::ScaleVector

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 487 · function

```
void FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::ScaleVector(bool bVectorWasSet,FVector3f & Vector,const TOptional<ENiagaraCoordinateSpace> & SourceSpace,ENiagaraCoordinateSpace DestSpace,const FNiagaraSystemInstance * SystemInstance)
```

AST · строки 487–508

```
489 Объявляет — ENiagaraCoordinateSpace SourceSpaceConcrete = GetConcreteSource(bVectorWasSet, SourceSpace);
490 Объявляет — ENiagaraCoordinateSpace DestSpaceConcrete = GetConcreteSource(true, DestSpace);
493 Если (SourceSpaceConcrete == DestSpaceConcrete)
494   Завершает вызов без значения
496 Если (SourceSpaceConcrete == ENiagaraCoordinateSpace::Local && DestSpaceConcrete == ENiagaraCoordinateSpace::World)
498   Записывает в Vector значение (FVector3f)SystemInstance->GetWorldTransform().GetScale3D() * Vector
500 Иначе
500   Если (SourceSpaceConcrete == ENiagaraCoordinateSpace::World && DestSpaceConcrete == ENiagaraCoordinateSpace::Local)
502     Записывает в Vector значение Vector / (FVector3f)SystemInstance->GetWorldTransform().GetScale3D()
504   Иначе
506     Вызывает UE_LOGF(LogNiagara, Warning, "Unknown space!")
```

<a id="sym-367966"></a>

## FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::TransformPosition

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 510 · function

```
void FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::TransformPosition(bool bPointWasSet,FVector3f & Point,const TOptional<ENiagaraCoordinateSpace> & SourceSpace,ENiagaraCoordinateSpace DestSpace,const FNiagaraSystemInstance * SystemInstance)
```

AST · строки 510–531

```
512 Объявляет — ENiagaraCoordinateSpace SourceSpaceConcrete = GetConcreteSource(bPointWasSet, SourceSpace);
513 Объявляет — ENiagaraCoordinateSpace DestSpaceConcrete = GetConcreteSource(true, DestSpace);
516 Если (SourceSpaceConcrete == DestSpaceConcrete)
517   Завершает вызов без значения
519 Если (SourceSpaceConcrete == ENiagaraCoordinateSpace::Local && DestSpaceConcrete == ENiagaraCoordinateSpace::World)
521   Записывает в Point значение (FVector3f)SystemInstance->GetWorldTransform().TransformPosition((FVector)Point)
523 Иначе
523   Если (SourceSpaceConcrete == ENiagaraCoordinateSpace::World && DestSpaceConcrete == ENiagaraCoordinateSpace::Local)
525     Записывает в Point значение (FVector3f)SystemInstance->GetWorldTransform().InverseTransformPosition((FVector)Point)
527   Иначе
529     Вызывает UE_LOGF(LogNiagara, Warning, "Unknown space!")
```

<a id="sym-367967"></a>

## FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::TransformQuat

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 533 · function

```
void FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::TransformQuat(bool bRotationWasSet,FQuat4f & Quat,const TOptional<ENiagaraCoordinateSpace> & SourceSpace,ENiagaraCoordinateSpace DestSpace,const FNiagaraSystemInstance * SystemInstance)
```

AST · строки 533–554

```
535 Объявляет — ENiagaraCoordinateSpace SourceSpaceConcrete = GetConcreteSource(bRotationWasSet, SourceSpace);
536 Объявляет — ENiagaraCoordinateSpace DestSpaceConcrete = GetConcreteSource(true, DestSpace);
539 Если (SourceSpaceConcrete == DestSpaceConcrete)
540   Завершает вызов без значения
542 Если (SourceSpaceConcrete == ENiagaraCoordinateSpace::Local && DestSpaceConcrete == ENiagaraCoordinateSpace::World)
544   Записывает в Quat значение (FQuat4f)SystemInstance->GetWorldTransform().Rotator().Quaternion() * Quat
546 Иначе
546   Если (SourceSpaceConcrete == ENiagaraCoordinateSpace::World && DestSpaceConcrete == ENiagaraCoordinateSpace::Local)
548     Записывает в Quat значение (FQuat4f)SystemInstance->GetWorldTransform().Rotator().GetInverse().Quaternion() * Quat
550   Иначе
552     Вызывает UE_LOGF(LogNiagara, Warning, "Unknown space!")
```

<a id="sym-367968"></a>

## FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::Draw

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 556 · function

```
void FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::Draw(FNDIDebugDrawInstanceData_GameThread * InstanceData,const FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

AST · строки 556–595

```
558 Выбор ветви — switch (ShapeId)
560   Ветка UNiagaraDataInterfaceDebugDraw::Line
561     Вызывает DrawLine(InstanceData, SystemInstance, DeltaSeconds)
562     Выходит из ближайшего цикла или switch — break;
563   Ветка UNiagaraDataInterfaceDebugDraw::Rectangle
564     Вызывает DrawRectangle(InstanceData, SystemInstance, DeltaSeconds)
565     Выходит из ближайшего цикла или switch — break;
566   Ветка UNiagaraDataInterfaceDebugDraw::Circle
567     Вызывает DrawCircle(InstanceData, SystemInstance, DeltaSeconds)
568     Выходит из ближайшего цикла или switch — break;
569   Ветка UNiagaraDataInterfaceDebugDraw::Box
570     Вызывает DrawBox(InstanceData, SystemInstance, DeltaSeconds)
571     Выходит из ближайшего цикла или switch — break;
572   Ветка UNiagaraDataInterfaceDebugDraw::Sphere
573     Вызывает DrawSphere(InstanceData, SystemInstance, DeltaSeconds)
574     Выходит из ближайшего цикла или switch — break;
575   Ветка UNiagaraDataInterfaceDebugDraw::Cylinder
576     Вызывает DrawCylinder(InstanceData, SystemInstance, DeltaSeconds)
577     Выходит из ближайшего цикла или switch — break;
578   Ветка UNiagaraDataInterfaceDebugDraw::Cone
579     Вызывает DrawCone(InstanceData, SystemInstance, DeltaSeconds)
580     Выходит из ближайшего цикла или switch — break;
581   Ветка UNiagaraDataInterfaceDebugDraw::Torus
582     Вызывает DrawTorus(InstanceData, SystemInstance, DeltaSeconds)
583     Выходит из ближайшего цикла или switch — break;
584   Ветка UNiagaraDataInterfaceDebugDraw::CoordinateSystem
585     Вызывает DrawCoordinateSystem(InstanceData, SystemInstance, DeltaSeconds)
586     Выходит из ближайшего цикла или switch — break;
587   Ветка UNiagaraDataInterfaceDebugDraw::Grid2D
588     Вызывает DrawGrid2D(InstanceData, SystemInstance, DeltaSeconds)
589     Выходит из ближайшего цикла или switch — break;
590   Ветка UNiagaraDataInterfaceDebugDraw::Grid3D
591     Вызывает DrawGrid3D(InstanceData, SystemInstance, DeltaSeconds)
592     Выходит из ближайшего цикла или switch — break;
594 Операция — ;
```

<a id="sym-367969"></a>

## FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::GetTag

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 598 · function

```
TOptional<TYPE> FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::GetTag(const FNiagaraSystemInstance * SystemInstance,const FNiagaraTypeDefinition & VarType,int32 Index)
```

AST · строки 598–601

```
600 Возвращает Script->GetCompilerTag<TYPE>(FNiagaraVariableBase(VarType, ParameterNames[Index]), SystemInstance->GetOverrideParameters())
```

<a id="sym-367970"></a>

## FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::DrawLine

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 604 · function

```
void FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::DrawLine(FNDIDebugDrawInstanceData_GameThread * InstanceData,const FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

AST · строки 604–627

```
606 Если (Script == nullptr)
607   Завершает вызов без значения
608 Объявляет — static FNiagaraTypeDefinition CoordTypeDef = FNiagaraTypeDefinition(FNiagaraTypeDefinition::GetCoordinateSpaceEnum());
610 Объявляет — TOptional<FVector3f> StartLocation = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 0);
611 Объявляет — TOptional<ENiagaraCoordinateSpace> StartLocationCoordinateSpace = GetTag<ENiagaraCoordinateSpace>(SystemInstance, CoordTypeDef, 1);
612 Объявляет — TOptional<FVector3f> EndLocation = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 2);
613 Объявляет — TOptional<ENiagaraCoordinateSpace> EndLocationCoordinateSpace = GetTag<ENiagaraCoordinateSpace>(SystemInstance, CoordTypeDef, 3);
614 Объявляет — TOptional<FLinearColor> Color = GetTag<FLinearColor>(SystemInstance, FNiagaraTypeDefinition::GetColorDef(), 4);
616 Объявляет — FVector3f DrawStartLocation = StartLocation.Get(FVector3f::ZeroVector);
617 Объявляет — FVector3f DrawEndLocation = EndLocation.Get(FVector3f::ZeroVector);
618 Объявляет — FLinearColor DrawColor = Color.Get(FLinearColor::Red);
620 Вызывает TransformPosition(StartLocation.IsSet(), DrawStartLocation, StartLocationCoordinateSpace, ENiagaraCoordinateSpace::Simulation, SystemInstance)
621 Вызывает TransformPosition(EndLocation.IsSet(), DrawEndLocation, EndLocationCoordinateSpace, ENiagaraCoordinateSpace::Simulation, SystemInstance)
623 Если (DrawStartLocation != DrawEndLocation)
625   Вызывает InstanceData->AddLine(DrawStartLocation, DrawEndLocation, DrawColor)
```

<a id="sym-367971"></a>

## FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::DrawRectangle

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 629 · function

```
void FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::DrawRectangle(FNDIDebugDrawInstanceData_GameThread * InstanceData,const FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

AST · строки 629–674

```
631 Если (Script == nullptr)
632   Завершает вызов без значения
633 Объявляет — static FNiagaraTypeDefinition CoordTypeDef = FNiagaraTypeDefinition(FNiagaraTypeDefinition::GetCoordinateSpaceEnum());
635 Объявляет — TOptional<FVector3f> Center = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 0);
636 Объявляет — TOptional<ENiagaraCoordinateSpace> CenterWorldSpace = GetTag<ENiagaraCoordinateSpace>(SystemInstance, CoordTypeDef, 1);
637 Объявляет — TOptional<FVector3f> Offset = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 2);
638 Объявляет — TOptional<ENiagaraCoordinateSpace> OffsetWorldSpace = GetTag<ENiagaraCoordinateSpace>(SystemInstance, CoordTypeDef, 3);
639 Объявляет — TOptional<FVector2f> Extents = GetTag<FVector2f>(SystemInstance, FNiagaraTypeDefinition::GetVec2Def(), 4);
640 Объявляет — TOptional<FNiagaraBool> HalfExtents = GetTag<FNiagaraBool>(SystemInstance, FNiagaraTypeDefinition::GetBoolDef(), 5);
641 Объявляет — TOptional<FVector3f> XAxis = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 6);
642 Объявляет — TOptional<FVector3f> YAxis = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 7);
643 Объявляет — TOptional<ENiagaraCoordinateSpace> AxisCoordinateSpace = GetTag<ENiagaraCoordinateSpace>(SystemInstance, CoordTypeDef, 8);
644 Объявляет — TOptional<int32> NumXSegments = GetTag<int32>(SystemInstance, FNiagaraTypeDefinition::GetIntDef(), 9);
645 Объявляет — TOptional<int32> NumYSegments = GetTag<int32>(SystemInstance, FNiagaraTypeDefinition::GetIntDef(), 10);
646 Объявляет — TOptional<FNiagaraBool> UnboundedPlane = GetTag<FNiagaraBool>(SystemInstance, FNiagaraTypeDefinition::GetBoolDef(), 11);
647 Объявляет — TOptional<FLinearColor> Color = GetTag<FLinearColor>(SystemInstance, FNiagaraTypeDefinition::GetColorDef(), 12);
649 Объявляет — FVector3f DrawCenter = Center.Get(FVector3f::ZeroVector);
650 Объявляет — FVector3f DrawOffset = Offset.Get(FVector3f::ZeroVector);
651 Объявляет — FVector2f DrawExtents = Extents.Get(FVector2f(10));
652 Объявляет — FVector3f DrawXAxis = XAxis.Get(FVector3f::XAxisVector);
653 Объявляет — FVector3f DrawYAxis = YAxis.Get(FVector3f::YAxisVector);
654 Объявляет — int32 DrawNumXSegments = NumXSegments.Get(1);
655 Объявляет — int32 DrawNumYSegments = NumYSegments.Get(1);
656 Объявляет — bool bDrawUnbounded = UnboundedPlane.Get(FNiagaraBool(false)).GetValue();
657 Объявляет — FLinearColor DrawColor = Color.Get(FLinearColor::Green);
659 Вызывает TransformPosition(Center.IsSet(), DrawCenter, CenterWorldSpace, ENiagaraCoordinateSpace::Simulation, SystemInstance)
660 Вызывает TransformVector(Offset.IsSet(), DrawOffset, OffsetWorldSpace, ENiagaraCoordinateSpace::Simulation, SystemInstance)
662 Вызывает TransformVector(XAxis.IsSet(), DrawXAxis, AxisCoordinateSpace, ENiagaraCoordinateSpace::Simulation, SystemInstance)
663 Вызывает TransformVector(YAxis.IsSet(), DrawYAxis, AxisCoordinateSpace, ENiagaraCoordinateSpace::Simulation, SystemInstance)
665 Если ((HalfExtents.IsSet() && HalfExtents.GetValue().GetValue()) || !HalfExtents.IsSet())
667   Обновляет DrawExtents операцией *= с 0.5f
670 Если (Extents.IsSet())
672   Вызывает InstanceData->AddRectangle(DrawCenter + DrawOffset, DrawXAxis, DrawYAxis, DrawExtents, FIntPoint(DrawNumXSegments, DrawNumYSegments), DrawColor, bDrawUnbounded)
```

<a id="sym-367972"></a>

## FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::DrawCircle

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 676 · function

```
void FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::DrawCircle(FNDIDebugDrawInstanceData_GameThread * InstanceData,const FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

AST · строки 676–712

```
678 Если (Script == nullptr)
679   Завершает вызов без значения
680 Объявляет — static FNiagaraTypeDefinition CoordTypeDef = FNiagaraTypeDefinition(FNiagaraTypeDefinition::GetCoordinateSpaceEnum());
682 Объявляет — TOptional<FVector3f> Center = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 0);
683 Объявляет — TOptional<ENiagaraCoordinateSpace> CenterWorldSpace = GetTag<ENiagaraCoordinateSpace>(SystemInstance, CoordTypeDef, 1);
684 Объявляет — TOptional<FVector3f> Offset = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 2);
685 Объявляет — TOptional<ENiagaraCoordinateSpace> OffsetWorldSpace = GetTag<ENiagaraCoordinateSpace>(SystemInstance, CoordTypeDef, 3);
686 Объявляет — TOptional<float> Radius = GetTag<float>(SystemInstance, FNiagaraTypeDefinition::GetFloatDef(), 4);
687 Объявляет — TOptional<FVector3f> XAxis = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 5);
688 Объявляет — TOptional<FVector3f> YAxis = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 6);
689 Объявляет — TOptional<ENiagaraCoordinateSpace> AxisCoordinateSpace = GetTag<ENiagaraCoordinateSpace>(SystemInstance, CoordTypeDef, 7);
690 Объявляет — TOptional<int32> NumSegments = GetTag<int32>(SystemInstance, FNiagaraTypeDefinition::GetIntDef(), 8);
691 Объявляет — TOptional<FLinearColor> Color = GetTag<FLinearColor>(SystemInstance, FNiagaraTypeDefinition::GetColorDef(), 9);
693 Объявляет — FVector3f DrawCenter = Center.Get(FVector3f::ZeroVector);
694 Объявляет — FVector3f DrawOffset = Offset.Get(FVector3f::ZeroVector);
695 Объявляет — float DrawRadius = Radius.Get(10);
696 Объявляет — FVector3f DrawXAxis = XAxis.Get(FVector3f::XAxisVector);
697 Объявляет — FVector3f DrawYAxis = YAxis.Get(FVector3f::YAxisVector);
698 Объявляет — int32 DrawNumSegments = NumSegments.Get(1);
699 Объявляет — FLinearColor DrawColor = Color.Get(FLinearColor::Green);
701 Вызывает TransformPosition(Center.IsSet(), DrawCenter, CenterWorldSpace, ENiagaraCoordinateSpace::Simulation, SystemInstance)
702 Вызывает TransformVector(Offset.IsSet(), DrawOffset, OffsetWorldSpace, ENiagaraCoordinateSpace::Simulation, SystemInstance)
704 Вызывает TransformVector(XAxis.IsSet(), DrawXAxis, AxisCoordinateSpace, ENiagaraCoordinateSpace::Simulation, SystemInstance)
705 Вызывает TransformVector(YAxis.IsSet(), DrawYAxis, AxisCoordinateSpace, ENiagaraCoordinateSpace::Simulation, SystemInstance)
707 Если (Radius.IsSet())
709   Вызывает InstanceData->AddCircle(DrawCenter + DrawOffset, DrawXAxis, DrawYAxis, DrawRadius, DrawNumSegments, DrawColor)
```

<a id="sym-367973"></a>

## FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::DrawBox

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 714 · function

```
void FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::DrawBox(FNDIDebugDrawInstanceData_GameThread * InstanceData,const FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

AST · строки 714–766

```
716 Если (Script == nullptr)
717   Завершает вызов без значения
718 Объявляет — static FNiagaraTypeDefinition CoordTypeDef = FNiagaraTypeDefinition(FNiagaraTypeDefinition::GetCoordinateSpaceEnum());
720 Объявляет — TOptional<FVector3f> Center = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 0);
721 Объявляет — TOptional<ENiagaraCoordinateSpace> CenterWorldSpace = GetTag<ENiagaraCoordinateSpace>(SystemInstance, CoordTypeDef, 1);
722 Объявляет — TOptional<FVector3f> Offset = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 2);
723 Объявляет — TOptional<ENiagaraCoordinateSpace> OffsetWorldSpace = GetTag<ENiagaraCoordinateSpace>(SystemInstance, CoordTypeDef, 3);
724 Объявляет — TOptional<FVector3f> RotationAxis = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 4);
725 Объявляет — TOptional<float> RotationNormalizedAngle = GetTag<float>(SystemInstance, FNiagaraTypeDefinition::GetFloatDef(), 5);
726 Объявляет — TOptional<ENiagaraCoordinateSpace> RotationWorldSpace = GetTag<ENiagaraCoordinateSpace>(SystemInstance, CoordTypeDef, 6);
727 Объявляет — TOptional<FVector3f> Extents = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 7);
728 Объявляет — TOptional<FNiagaraBool> HalfExtents = GetTag<FNiagaraBool>(SystemInstance, FNiagaraTypeDefinition::GetBoolDef(), 8);
729 Объявляет — TOptional<FLinearColor> Color = GetTag<FLinearColor>(SystemInstance, FNiagaraTypeDefinition::GetColorDef(), 9);
732 Объявляет — FVector3f DrawCenter = Center.Get(FVector3f::ZeroVector);
733 Объявляет — FVector3f DrawOffset = Offset.Get(FVector3f::ZeroVector);
734 Объявляет — FVector3f DrawExtents = Extents.Get(FVector3f(10.0f));
735 Объявляет — FVector3f DrawRotationAxis = RotationAxis.Get(FVector3f::ZAxisVector);
736 Объявляет — float DrawRotationNormalizedAngle = RotationNormalizedAngle.Get(0.0f);
737 Объявляет — FLinearColor DrawColor = Color.Get(FLinearColor::Green);
738 Объявляет — FQuat4f DrawRotation = FQuat4f::Identity;
744 Вызывает TransformPosition(Center.IsSet(), DrawCenter, CenterWorldSpace, ENiagaraCoordinateSpace::Simulation, SystemInstance)
745 Вызывает TransformVector(Offset.IsSet(), DrawOffset, OffsetWorldSpace, ENiagaraCoordinateSpace::Simulation, SystemInstance)
747 Записывает в DrawRotation значение FQuat4f(DrawRotationAxis, FMath::DegreesToRadians(DrawRotationNormalizedAngle * 360.0f))
749 Объявляет — FQuat4f WorldRot = FQuat4f::Identity;
750 Вызывает TransformQuat(true, WorldRot, RotationWorldSpace, ENiagaraCoordinateSpace::World, SystemInstance)
751 Объявляет — FVector3f WorldScale = FVector3f::OneVector;
752 Вызывает ScaleVector(true, WorldScale, RotationWorldSpace, ENiagaraCoordinateSpace::World, SystemInstance)
754 Если ((HalfExtents.IsSet() && HalfExtents.GetValue().GetValue()) || !HalfExtents.IsSet())
756   Обновляет DrawExtents операцией /= с 2.0f
759 Если (Extents.IsSet())
761   Объявляет — FVector3f DebugPoint = DrawCenter + DrawOffset;
762   Вызывает TransformPosition(true, DebugPoint, TOptional<ENiagaraCoordinateSpace>(ENiagaraCoordinateSpace::Simulation), ENiagaraCoordinateSpace::World, SystemInstance)
764   Вызывает InstanceData->AddBox(DebugPoint, DrawRotation, DrawExtents, WorldRot, WorldScale, DrawColor)
```

<a id="sym-367974"></a>

## FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::DrawSphere

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 768 · function

```
void FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::DrawSphere(FNDIDebugDrawInstanceData_GameThread * InstanceData,const FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

AST · строки 768–824

```
770 Если (Script == nullptr)
771   Завершает вызов без значения
772 Объявляет — static FNiagaraTypeDefinition CoordTypeDef = FNiagaraTypeDefinition(FNiagaraTypeDefinition::GetCoordinateSpaceEnum());
774 Объявляет — TOptional<FVector3f> Center = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 0);
775 Объявляет — TOptional<ENiagaraCoordinateSpace> CenterWorldSpace = GetTag<ENiagaraCoordinateSpace>(SystemInstance, CoordTypeDef, 1);
776 Объявляет — TOptional<FVector3f> Offset = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 2);
777 Объявляет — TOptional<ENiagaraCoordinateSpace> OffsetWorldSpace = GetTag<ENiagaraCoordinateSpace>(SystemInstance, CoordTypeDef, 3);
778 Объявляет — TOptional<float> Radius = GetTag<float>(SystemInstance, FNiagaraTypeDefinition::GetFloatDef(), 4);
779 Объявляет — TOptional<ENiagaraCoordinateSpace> RadiusWorldSpace = GetTag<ENiagaraCoordinateSpace>(SystemInstance, CoordTypeDef, 5);
780 Объявляет — TOptional<FNiagaraBool> HemiX = GetTag<FNiagaraBool>(SystemInstance, FNiagaraTypeDefinition::GetBoolDef(), 6);
781 Объявляет — TOptional<FNiagaraBool> HemiY = GetTag<FNiagaraBool>(SystemInstance, FNiagaraTypeDefinition::GetBoolDef(), 7);
782 Объявляет — TOptional<FNiagaraBool> HemiZ = GetTag<FNiagaraBool>(SystemInstance, FNiagaraTypeDefinition::GetBoolDef(), 8);
783 Объявляет — TOptional<FVector3f> OrientationAxisForSphere = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 9);
784 Объявляет — TOptional<ENiagaraCoordinateSpace> RotationCoordinateSpace = GetTag<ENiagaraCoordinateSpace>(SystemInstance, CoordTypeDef, 10);
785 Объявляет — TOptional<FQuat4f> AdditionalRotation = GetTag<FQuat4f>(SystemInstance, FNiagaraTypeDefinition::GetQuatDef(), 11);
786 Объявляет — TOptional<FVector3f> NonUniformScale = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 12);
787 Объявляет — TOptional<int32> NumSegments = GetTag<int32>(SystemInstance, FNiagaraTypeDefinition::GetIntDef(), 13);
788 Объявляет — TOptional<FLinearColor> Color = GetTag<FLinearColor>(SystemInstance, FNiagaraTypeDefinition::GetColorDef(), 14);
790 Объявляет — FVector3f DrawCenter = Center.Get(FVector3f::ZeroVector);
791 Объявляет — FVector3f DrawOffset = Offset.Get(FVector3f::ZeroVector);
792 Объявляет — FVector3f DrawRadius = FVector3f(Radius.Get(1.0f));
793 Объявляет — FLinearColor DrawColor = Color.Get(FLinearColor::Green);
794 Объявляет — int32 DrawNumSegments = NumSegments.Get(36);
795 Объявляет — FVector3f DrawNonUniformScale = NonUniformScale.Get(FVector3f::OneVector);
797 Объявляет — FVector3f DrawOrientationAxis = OrientationAxisForSphere.Get(FVector3f::XAxisVector);
798 Объявляет — bool bHemiXDraw = HemiX.IsSet() ? HemiX.GetValue().GetValue() : true;
799 Объявляет — bool bHemiYDraw = HemiY.IsSet() ? HemiY.GetValue().GetValue() : true;
800 Объявляет — bool bHemiZDraw = HemiZ.IsSet() ? HemiZ.GetValue().GetValue() : true;
803 Объявляет — FVector3f DrawRadii = DrawNonUniformScale * DrawRadius;
806 Вызывает TransformPosition(Center.IsSet(), DrawCenter, CenterWorldSpace, ENiagaraCoordinateSpace::Simulation, SystemInstance)
807 Вызывает TransformVector(Offset.IsSet(), DrawOffset, OffsetWorldSpace, ENiagaraCoordinateSpace::Simulation, SystemInstance)
809 Объявляет — FQuat4f OrientationAxis = FQuat4f::FindBetweenVectors(FVector3f(1.0f, 0.0f, 0.0f), DrawOrientationAxis) * AdditionalRotation.Get(FQuat4f::Identity);
811 Объявляет — FQuat4f WorldRot = FQuat4f::Identity;
812 Вызывает TransformQuat(true, WorldRot, RadiusWorldSpace, ENiagaraCoordinateSpace::World, SystemInstance)
813 Объявляет — FVector3f WorldScale = FVector3f::OneVector;
814 Вызывает ScaleVector(true, WorldScale, RadiusWorldSpace, ENiagaraCoordinateSpace::World, SystemInstance)
817 Если (Radius.IsSet())
819   Объявляет — FVector3f DebugPoint = DrawCenter + DrawOffset;
820   Вызывает TransformPosition(true, DebugPoint, TOptional<ENiagaraCoordinateSpace>(ENiagaraCoordinateSpace::Simulation), ENiagaraCoordinateSpace::World, SystemInstance)
822   Вызывает InstanceData->AddSphere(DebugPoint, DrawRadii, OrientationAxis, WorldRot, WorldScale, DrawNumSegments, bHemiXDraw, bHemiYDraw, bHemiZDraw, DrawColor)
```

<a id="sym-367975"></a>

## FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::DrawCylinder

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 826 · function

```
void FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::DrawCylinder(FNDIDebugDrawInstanceData_GameThread * InstanceData,const FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

AST · строки 826–881

```
828 Если (Script == nullptr)
829   Завершает вызов без значения
830 Объявляет — static FNiagaraTypeDefinition CoordTypeDef = FNiagaraTypeDefinition(FNiagaraTypeDefinition::GetCoordinateSpaceEnum());
831 Объявляет — static FNiagaraTypeDefinition OrientationAxisTypeDef = FNiagaraTypeDefinition(FNiagaraTypeDefinition::GetOrientationAxisEnum());
833 Объявляет — TOptional<FVector3f> Center = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 0);
834 Объявляет — TOptional<ENiagaraCoordinateSpace> CenterWorldSpace = GetTag<ENiagaraCoordinateSpace>(SystemInstance, CoordTypeDef, 1);
835 Объявляет — TOptional<FVector3f> Offset = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 2);
836 Объявляет — TOptional<ENiagaraCoordinateSpace> OffsetWorldSpace = GetTag<ENiagaraCoordinateSpace>(SystemInstance, CoordTypeDef, 3);
837 Объявляет — TOptional<float> Radius = GetTag<float>(SystemInstance, FNiagaraTypeDefinition::GetFloatDef(), 4);
838 Объявляет — TOptional<float> Height = GetTag<float>(SystemInstance, FNiagaraTypeDefinition::GetFloatDef(), 5);
839 Объявляет — TOptional<bool> IsHalfHeight = GetTag<bool>(SystemInstance, FNiagaraTypeDefinition::GetBoolDef(), 6);
840 Объявляет — TOptional<FNiagaraBool> HemiX = GetTag<FNiagaraBool>(SystemInstance, FNiagaraTypeDefinition::GetBoolDef(), 7);
841 Объявляет — TOptional<FNiagaraBool> HemiY = GetTag<FNiagaraBool>(SystemInstance, FNiagaraTypeDefinition::GetBoolDef(), 8);
842 Объявляет — TOptional<ENiagaraOrientationAxis> OrientationAxis = GetTag<ENiagaraOrientationAxis>(SystemInstance, OrientationAxisTypeDef, 9);
843 Объявляет — TOptional<ENiagaraCoordinateSpace> OrientationAxisCoordinateSpace = GetTag<ENiagaraCoordinateSpace>(SystemInstance, CoordTypeDef, 10);
844 Объявляет — TOptional<FVector3f> NonUniformScale = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 11);
845 Объявляет — TOptional<int32> NumRadiusSegments = GetTag<int32>(SystemInstance, FNiagaraTypeDefinition::GetIntDef(), 12);
846 Объявляет — TOptional<int32> NumHeightSegments = GetTag<int32>(SystemInstance, FNiagaraTypeDefinition::GetIntDef(), 13);
847 Объявляет — TOptional<FLinearColor> Color = GetTag<FLinearColor>(SystemInstance, FNiagaraTypeDefinition::GetColorDef(), 14);
849 Объявляет — FVector3f DrawCenter = Center.Get(FVector3f::ZeroVector);
850 Объявляет — FVector3f DrawOffset = Offset.Get(FVector3f::ZeroVector);
851 Объявляет — float DrawRadius = Radius.Get(10.0f);
852 Объявляет — float DrawHeight = Height.Get(5.0f);
853 Объявляет — bool DrawHalfHeight = IsHalfHeight.Get(false);
854 Объявляет — bool bHemiXDraw = HemiX.Get(FNiagaraBool(false)).GetValue();
855 Объявляет — bool bHemiYDraw = HemiY.Get(FNiagaraBool(false)).GetValue();
856 Объявляет — ENiagaraOrientationAxis DrawOrientationAxisEnum = OrientationAxis.Get(ENiagaraOrientationAxis::ZAxis);
857 Объявляет — FVector3f DrawNonUniformScale = NonUniformScale.Get(FVector3f::OneVector);
858 Объявляет — int32 DrawNumRadiusSegmentss = NumRadiusSegments.Get(16);
859 Объявляет — int32 DrawNumHeightSegments = NumHeightSegments.Get(1);
860 Объявляет — FLinearColor DrawColor = Color.Get(FLinearColor::Green);
862 Вызывает TransformPosition(Center.IsSet(), DrawCenter, CenterWorldSpace, ENiagaraCoordinateSpace::World, SystemInstance)
863 Вызывает TransformVector(Offset.IsSet(), DrawOffset, OffsetWorldSpace, ENiagaraCoordinateSpace::World, SystemInstance)
865 Объявляет — FQuat4f WorldRot = DrawOrientationAxisEnum == ENiagaraOrientationAxis::XAxis ? FQuat4f(FRotator3f(0, 90, -90)) : DrawOrientationAxisEnum == ENiagaraOrientationAxis::YAxis ? FQuat4f(FRotator3f(0, 0, -90)) : FQuat4f::Identity;
870 Вызывает TransformQuat(true, WorldRot, OrientationAxisCoordinateSpace, ENiagaraCoordinateSpace::World, SystemInstance)
872 Если (DrawHalfHeight)
874   Обновляет DrawHeight операцией *= с 2.0f
877 Если (Radius.IsSet())
879   Вызывает InstanceData->AddCylinder(DrawCenter + DrawOffset, WorldRot, DrawHeight, DrawRadius, DrawNumHeightSegments, DrawNumRadiusSegmentss, DrawColor, bHemiXDraw, bHemiYDraw, DrawNonUniformScale, true)
```

<a id="sym-367976"></a>

## FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::DrawCone

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 883 · function

```
void FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::DrawCone(FNDIDebugDrawInstanceData_GameThread * InstanceData,const FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

AST · строки 883–930

```
885 Если (Script == nullptr)
886   Завершает вызов без значения
887 Объявляет — static FNiagaraTypeDefinition CoordTypeDef = FNiagaraTypeDefinition(FNiagaraTypeDefinition::GetCoordinateSpaceEnum());
889 Объявляет — TOptional<FVector3f> Center = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 0);
890 Объявляет — TOptional<ENiagaraCoordinateSpace> CenterWorldSpace = GetTag<ENiagaraCoordinateSpace>(SystemInstance, CoordTypeDef, 1);
891 Объявляет — TOptional<FVector3f> Offset = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 2);
892 Объявляет — TOptional<ENiagaraCoordinateSpace> OffsetWorldSpace = GetTag<ENiagaraCoordinateSpace>(SystemInstance, CoordTypeDef, 3);
893 Объявляет — TOptional<float> Angle = GetTag<float>(SystemInstance, FNiagaraTypeDefinition::GetFloatDef(), 4);
894 Объявляет — TOptional<float> Length = GetTag<float>(SystemInstance, FNiagaraTypeDefinition::GetFloatDef(), 5);
895 Объявляет — TOptional<FVector3f> OrientationAxis = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 6);
896 Объявляет — TOptional<ENiagaraCoordinateSpace> OrientationAxisCoordinateSpace = GetTag<ENiagaraCoordinateSpace>(SystemInstance, CoordTypeDef, 7);
897 Объявляет — TOptional<FVector3f> NonUniformScale = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 8);
898 Объявляет — TOptional<int32> NumRadiusSegments = GetTag<int32>(SystemInstance, FNiagaraTypeDefinition::GetIntDef(), 9);
899 Объявляет — TOptional<int32> NumHeightSegments = GetTag<int32>(SystemInstance, FNiagaraTypeDefinition::GetIntDef(), 10);
900 Объявляет — TOptional<FLinearColor> Color = GetTag<FLinearColor>(SystemInstance, FNiagaraTypeDefinition::GetColorDef(), 11);
902 Объявляет — FVector3f DrawCenter = Center.Get(FVector3f::ZeroVector);
903 Объявляет — FVector3f DrawOffset = Offset.Get(FVector3f::ZeroVector);
904 Объявляет — float DrawAngle = Angle.Get(25.0f);
905 Объявляет — float DrawLength = Length.Get(10.0f);
906 Объявляет — FVector3f DrawOrientationAxis = OrientationAxis.Get(FVector3f::ZAxisVector);
906 Операция — ;
907 Объявляет — int32 DrawNumRadiusSegmentss = NumRadiusSegments.Get(16);
908 Объявляет — int32 DrawNumHeightSegments = NumHeightSegments.Get(1);
909 Объявляет — FLinearColor DrawColor = Color.Get(FLinearColor::Green);
911 Объявляет — FVector3f DrawNonUniformScale = NonUniformScale.Get(FVector3f::OneVector);
912 Вызывает TransformPosition(Center.IsSet(), DrawCenter, CenterWorldSpace, ENiagaraCoordinateSpace::World, SystemInstance)
913 Вызывает TransformVector(Offset.IsSet(), DrawOffset, OffsetWorldSpace, ENiagaraCoordinateSpace::World, SystemInstance)
916 Объявляет — FQuat4f WorldRot = FQuat4f::FindBetweenNormals(FVector3f::ZAxisVector, DrawOrientationAxis);
917 Вызывает TransformQuat(true, WorldRot, OrientationAxisCoordinateSpace, ENiagaraCoordinateSpace::World, SystemInstance)
919 Объявляет — FVector3f HalfOffset = DrawOrientationAxis.GetSafeNormal() * DrawLength * 0.5f;
920 Вызывает TransformVector(Offset.IsSet(), HalfOffset, OrientationAxisCoordinateSpace, ENiagaraCoordinateSpace::World, SystemInstance)
923 Объявляет — float DrawRadius = DrawLength * FMath::Tan(FMath::DegreesToRadians(DrawAngle));
926 Если (Length.IsSet() || Angle.IsSet())
928   Вызывает InstanceData->AddCone(DrawCenter + DrawOffset, WorldRot, DrawLength, DrawRadius, 0, DrawNumHeightSegments, DrawNumRadiusSegmentss, DrawColor, DrawNonUniformScale, false)
```

<a id="sym-367977"></a>

## FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::DrawTorus

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 932 · function

```
void FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::DrawTorus(FNDIDebugDrawInstanceData_GameThread * InstanceData,const FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

AST · строки 932–974

```
934 Если (Script == nullptr)
935   Завершает вызов без значения
936 Объявляет — static FNiagaraTypeDefinition CoordTypeDef = FNiagaraTypeDefinition(FNiagaraTypeDefinition::GetCoordinateSpaceEnum());
938 Объявляет — TOptional<FVector3f> Center = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 0);
939 Объявляет — TOptional<ENiagaraCoordinateSpace> CenterWorldSpace = GetTag<ENiagaraCoordinateSpace>(SystemInstance, CoordTypeDef, 1);
940 Объявляет — TOptional<FVector3f> Offset = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 2);
941 Объявляет — TOptional<ENiagaraCoordinateSpace> OffsetWorldSpace = GetTag<ENiagaraCoordinateSpace>(SystemInstance, CoordTypeDef, 3);
942 Объявляет — TOptional<float> MajorRadius = GetTag<float>(SystemInstance, FNiagaraTypeDefinition::GetFloatDef(), 4);
943 Объявляет — TOptional<float> MinorRadius = GetTag<float>(SystemInstance, FNiagaraTypeDefinition::GetFloatDef(), 5);
944 Объявляет — TOptional<FVector3f> OrientationAxis = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 6);
945 Объявляет — TOptional<ENiagaraCoordinateSpace> OrientationAxisCoordinateSpace = GetTag<ENiagaraCoordinateSpace>(SystemInstance, CoordTypeDef, 7);
946 Объявляет — TOptional<FVector3f> NonUniformScale = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 8);
947 Объявляет — TOptional<int32> MajorRadiusSegments = GetTag<int32>(SystemInstance, FNiagaraTypeDefinition::GetFloatDef(), 9);
948 Объявляет — TOptional<int32> MinorRadiusSegments = GetTag<int32>(SystemInstance, FNiagaraTypeDefinition::GetFloatDef(), 10);
949 Объявляет — TOptional<FLinearColor> Color = GetTag<FLinearColor>(SystemInstance, FNiagaraTypeDefinition::GetColorDef(), 11);
951 Объявляет — FVector3f DrawCenter = Center.Get(FVector3f::ZeroVector);
952 Объявляет — FVector3f DrawOffset = Offset.Get(FVector3f::ZeroVector);
953 Объявляет — float DrawMajorRadius = MajorRadius.Get(25.0f);
954 Объявляет — float DrawMinorRadius = MinorRadius.Get(5.0f);
955 Объявляет — FVector3f DrawOrientationAxis = OrientationAxis.Get(FVector3f::ZAxisVector);
955 Операция — ;
956 Объявляет — int32 DrawMajorRadiusSegments = MajorRadiusSegments.Get(16);
957 Объявляет — int32 DrawMinorRadiusSegments = MinorRadiusSegments.Get(8);
958 Объявляет — FLinearColor DrawColor = Color.Get(FLinearColor::Green);
960 Объявляет — FVector3f DrawNonUniformScale = NonUniformScale.Get(FVector3f::OneVector);
961 Вызывает TransformPosition(Center.IsSet(), DrawCenter, CenterWorldSpace, ENiagaraCoordinateSpace::World, SystemInstance)
962 Вызывает TransformVector(Offset.IsSet(), DrawOffset, OffsetWorldSpace, ENiagaraCoordinateSpace::World, SystemInstance)
964 Объявляет — FQuat4f WorldRot = FQuat4f::Identity;
965 Вызывает TransformQuat(true, WorldRot, OrientationAxisCoordinateSpace, ENiagaraCoordinateSpace::World, SystemInstance)
967 Записывает в DrawOrientationAxis значение WorldRot.RotateVector(DrawOrientationAxis)
970 Если (MinorRadius.IsSet() || MajorRadius.IsSet())
972   Вызывает InstanceData->AddTorus(DrawCenter + DrawOffset, DrawOrientationAxis, DrawMajorRadius, DrawMinorRadius, DrawMajorRadiusSegments, DrawMinorRadiusSegments, DrawColor)
```

<a id="sym-367978"></a>

## FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::DrawCoordinateSystem

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 976 · function

```
void FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::DrawCoordinateSystem(FNDIDebugDrawInstanceData_GameThread * InstanceData,const FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

AST · строки 976–1003

```
978 Если (Script == nullptr)
979   Завершает вызов без значения
980 Объявляет — static FNiagaraTypeDefinition CoordTypeDef = FNiagaraTypeDefinition(FNiagaraTypeDefinition::GetCoordinateSpaceEnum());
982 Объявляет — TOptional<FVector3f> Center = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 0);
983 Объявляет — TOptional<ENiagaraCoordinateSpace> CenterWorldSpace = GetTag<ENiagaraCoordinateSpace>(SystemInstance, CoordTypeDef, 1);
984 Объявляет — TOptional<FVector3f> Offset = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 2);
985 Объявляет — TOptional<ENiagaraCoordinateSpace> OffsetWorldSpace = GetTag<ENiagaraCoordinateSpace>(SystemInstance, CoordTypeDef, 3);
986 Объявляет — TOptional<FQuat4f> Rotation = GetTag<FQuat4f>(SystemInstance, FNiagaraTypeDefinition::GetQuatDef(), 4);
987 Объявляет — TOptional<ENiagaraCoordinateSpace> RotationWorldSpace = GetTag<ENiagaraCoordinateSpace>(SystemInstance, CoordTypeDef, 5);
988 Объявляет — TOptional<float> Scale = GetTag<float>(SystemInstance, FNiagaraTypeDefinition::GetFloatDef(), 6);
990 Объявляет — FVector3f DrawCenter = Center.Get(FVector3f::ZeroVector);
991 Объявляет — FVector3f DrawOffset = Offset.Get(FVector3f::ZeroVector);
992 Объявляет — FQuat4f DrawRotation = Rotation.Get(FQuat4f::Identity);
993 Объявляет — float DrawScale = Scale.Get(1.0f);
995 Вызывает TransformPosition(Center.IsSet(), DrawCenter, CenterWorldSpace, ENiagaraCoordinateSpace::Simulation, SystemInstance)
996 Вызывает TransformVector(Offset.IsSet(), DrawOffset, OffsetWorldSpace, ENiagaraCoordinateSpace::Simulation, SystemInstance)
997 Вызывает TransformQuat(Rotation.IsSet(), DrawRotation, RotationWorldSpace, ENiagaraCoordinateSpace::Simulation, SystemInstance)
999 Если (Scale.IsSet())
1001   Вызывает InstanceData->AddCoordinateSystem(DrawCenter + DrawOffset, DrawRotation, DrawScale)
```

<a id="sym-367979"></a>

## FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::DrawGrid2D

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 1005 · function

```
void FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::DrawGrid2D(FNDIDebugDrawInstanceData_GameThread * InstanceData,const FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

AST · строки 1005–1040

```
1007 Если (Script == nullptr)
1008   Завершает вызов без значения
1009 Объявляет — static FNiagaraTypeDefinition CoordTypeDef = FNiagaraTypeDefinition(FNiagaraTypeDefinition::GetCoordinateSpaceEnum());
1011 Объявляет — TOptional<FVector3f> Center = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 0);
1012 Объявляет — TOptional<ENiagaraCoordinateSpace> CenterWorldSpace = GetTag<ENiagaraCoordinateSpace>(SystemInstance, CoordTypeDef, 1);
1013 Объявляет — TOptional<FVector3f> Offset = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 2);
1014 Объявляет — TOptional<ENiagaraCoordinateSpace> OffsetWorldSpace = GetTag<ENiagaraCoordinateSpace>(SystemInstance, CoordTypeDef, 3);
1015 Объявляет — TOptional<FQuat4f> Rotation = GetTag<FQuat4f>(SystemInstance, FNiagaraTypeDefinition::GetQuatDef(), 4);
1016 Объявляет — TOptional<ENiagaraCoordinateSpace> RotationWorldSpace = GetTag<ENiagaraCoordinateSpace>(SystemInstance, CoordTypeDef, 5);
1017 Объявляет — TOptional<FVector2f> Extents = GetTag<FVector2f>(SystemInstance, FNiagaraTypeDefinition::GetVec2Def(), 6);
1018 Объявляет — TOptional<int32> NumCellsX = GetTag<int32>(SystemInstance, FNiagaraTypeDefinition::GetIntDef(), 7);
1019 Объявляет — TOptional<int32> NumCellsY = GetTag<int32>(SystemInstance, FNiagaraTypeDefinition::GetIntDef(), 8);
1020 Объявляет — TOptional<FLinearColor> Color = GetTag<FLinearColor>(SystemInstance, FNiagaraTypeDefinition::GetColorDef(), 9);
1024 Объявляет — FVector3f DrawCenter = Center.Get(FVector3f::ZeroVector);
1025 Объявляет — FVector3f DrawOffset = Offset.Get(FVector3f::ZeroVector);
1026 Объявляет — FQuat4f DrawRotation = Rotation.Get(FQuat4f::Identity);
1027 Объявляет — FVector2f DrawExtents = Extents.Get(FVector2f(10.f));
1028 Объявляет — int32 DrawNumCellsX = NumCellsX.Get(10);
1029 Объявляет — int32 DrawNumCellsY = NumCellsY.Get(10);
1030 Объявляет — FLinearColor DrawColor = Color.Get(FLinearColor::Green);
1032 Вызывает TransformPosition(Center.IsSet(), DrawCenter, CenterWorldSpace, ENiagaraCoordinateSpace::Simulation, SystemInstance)
1033 Вызывает TransformVector(Offset.IsSet(), DrawOffset, OffsetWorldSpace, ENiagaraCoordinateSpace::Simulation, SystemInstance)
1034 Вызывает TransformQuat(Rotation.IsSet(), DrawRotation, RotationWorldSpace, ENiagaraCoordinateSpace::Simulation, SystemInstance)
1036 Если (Extents.IsSet())
1038   Вызывает InstanceData->AddGrid2D(DrawCenter + DrawOffset, DrawRotation, DrawExtents, FIntPoint(DrawNumCellsX, DrawNumCellsY), DrawColor)
```

<a id="sym-367980"></a>

## FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::DrawGrid3D

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 1042 · function

```
void FNDIDebugDrawInstanceData_GameThread::FDebugPrim_PersistentShape::DrawGrid3D(FNDIDebugDrawInstanceData_GameThread * InstanceData,const FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

AST · строки 1042–1078

```
1044 Если (Script == nullptr)
1045   Завершает вызов без значения
1046 Объявляет — static FNiagaraTypeDefinition CoordTypeDef = FNiagaraTypeDefinition(FNiagaraTypeDefinition::GetCoordinateSpaceEnum());
1048 Объявляет — TOptional<FVector3f> Center = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 0);
1049 Объявляет — TOptional<ENiagaraCoordinateSpace> CenterWorldSpace = GetTag<ENiagaraCoordinateSpace>(SystemInstance, CoordTypeDef, 1);
1050 Объявляет — TOptional<FVector3f> Offset = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 2);
1051 Объявляет — TOptional<ENiagaraCoordinateSpace> OffsetWorldSpace = GetTag<ENiagaraCoordinateSpace>(SystemInstance, CoordTypeDef, 3);
1052 Объявляет — TOptional<FQuat4f> Rotation = GetTag<FQuat4f>(SystemInstance, FNiagaraTypeDefinition::GetQuatDef(), 4);
1053 Объявляет — TOptional<ENiagaraCoordinateSpace> RotationWorldSpace = GetTag<ENiagaraCoordinateSpace>(SystemInstance, CoordTypeDef, 5);
1054 Объявляет — TOptional<FVector3f> Extents = GetTag<FVector3f>(SystemInstance, FNiagaraTypeDefinition::GetVec3Def(), 6);
1055 Объявляет — TOptional<int32> NumCellsX = GetTag<int32>(SystemInstance, FNiagaraTypeDefinition::GetIntDef(), 7);
1056 Объявляет — TOptional<int32> NumCellsY = GetTag<int32>(SystemInstance, FNiagaraTypeDefinition::GetIntDef(), 8);
1057 Объявляет — TOptional<int32> NumCellsZ = GetTag<int32>(SystemInstance, FNiagaraTypeDefinition::GetIntDef(), 9);
1058 Объявляет — TOptional<FLinearColor> Color = GetTag<FLinearColor>(SystemInstance, FNiagaraTypeDefinition::GetColorDef(), 10);
1061 Объявляет — FVector3f DrawCenter = Center.Get(FVector3f::ZeroVector);
1062 Объявляет — FVector3f DrawOffset = Offset.Get(FVector3f::ZeroVector);
1063 Объявляет — FQuat4f DrawRotation = Rotation.Get(FQuat4f::Identity);
1064 Объявляет — FVector3f DrawExtents = Extents.Get(FVector3f(10.f));
1065 Объявляет — int32 DrawNumCellsX = NumCellsX.Get(10);
1066 Объявляет — int32 DrawNumCellsY = NumCellsY.Get(10);
1067 Объявляет — int32 DrawNumCellsZ = NumCellsZ.Get(10);
1068 Объявляет — FLinearColor DrawColor = Color.Get(FLinearColor::Green);
1070 Вызывает TransformPosition(Center.IsSet(), DrawCenter, CenterWorldSpace, ENiagaraCoordinateSpace::Simulation, SystemInstance)
1071 Вызывает TransformVector(Offset.IsSet(), DrawOffset, OffsetWorldSpace, ENiagaraCoordinateSpace::Simulation, SystemInstance)
1072 Вызывает TransformQuat(Rotation.IsSet(), DrawRotation, RotationWorldSpace, ENiagaraCoordinateSpace::Simulation, SystemInstance)
1074 Если (Extents.IsSet())
1076   Вызывает InstanceData->AddGrid3D(DrawCenter + DrawOffset, DrawRotation, DrawExtents, FIntVector(DrawNumCellsX, DrawNumCellsY, DrawNumCellsZ), DrawColor)
```

<a id="sym-367981"></a>

## FNDIDebugDrawInstanceData_GameThread::GenerateParameterName

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 1084 · function

```
FName FNDIDebugDrawInstanceData_GameThread::GenerateParameterName(const TPair<FName,UNiagaraDataInterfaceDebugDraw::ShapeId> & Shape,const FString & Param)
```

AST · строки 1084–1087

```
1086 Возвращает FName(*(Shape.Key.ToString() + TEXT(".") + Param))
```

<a id="sym-367982"></a>

## FNDIDebugDrawInstanceData_GameThread::AddNamedPersistentShape

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 1093 · function

```
void FNDIDebugDrawInstanceData_GameThread::AddNamedPersistentShape(const FName & InName,UNiagaraDataInterfaceDebugDraw::ShapeId InShapeId)
```

AST · строки 1093–1104

```
1095 Перебор — for (const TPair<FName, UNiagaraDataInterfaceDebugDraw::ShapeId>& ExistingShape : PersistentShapeIds)
1097   Если (ExistingShape.Key == InName && ExistingShape.Value == InShapeId)
1098     Завершает вызов без значения
1102 Вызывает PersistentShapeIds.Add(TPair<FName, UNiagaraDataInterfaceDebugDraw::ShapeId>(InName, InShapeId))
1103 Записывает в bResolvedPersistentShapes значение false
```

<a id="sym-367983"></a>

## FNDIDebugDrawInstanceData_GameThread::HandlePersistentShapes

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 1107 · function

```
void FNDIDebugDrawInstanceData_GameThread::HandlePersistentShapes(FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

AST · строки 1107–1419

```
1110 Если (!bResolvedPersistentShapes && PersistentShapeIds.Num() != 0)
1112   Объявляет — TArray<UNiagaraScript*> Scripts;
1113   Объявляет — TArray<bool> ScriptIsLocal;
1114   Объявляет — UNiagaraSystem* System = SystemInstance->GetSystem();
1115   Если (System)
1117     Вызывает Scripts.Add(System->GetSystemSpawnScript())
1118     Вызывает Scripts.Add(System->GetSystemUpdateScript())
1119     Вызывает ScriptIsLocal.Add(false)
1120     Вызывает ScriptIsLocal.Add(false)
1122     Перебор — for (const FNiagaraEmitterHandle& Handle : System->GetEmitterHandles())
1124       Объявляет — FVersionedNiagaraEmitterData* EmitterData = Handle.GetEmitterData();
1125       Если (EmitterData)
1127         Объявляет — bool bEmitterIsLocal = EmitterData->bLocalSpace;
1128         Если (EmitterData->SimTarget == ENiagaraSimTarget::CPUSim)
1130           Объявляет — int32 ScriptCap = Scripts.Num();
1131           Вызывает EmitterData->GetScripts(Scripts, true, true)
1133           Цикл — for (int32 i = ScriptCap; i < Scripts.Num(); i++)
1134             Вызывает ScriptIsLocal.Add(bEmitterIsLocal)
1136         Иначе
1141           Вызывает Scripts.Add(EmitterData->SpawnScriptProps.Script)
1142           Вызывает Scripts.Add(EmitterData->UpdateScriptProps.Script)
1143           Вызывает ScriptIsLocal.Add(bEmitterIsLocal)
1144           Вызывает ScriptIsLocal.Add(bEmitterIsLocal)
1150   Вызывает ensure(ScriptIsLocal.Num() == Scripts.Num())
1152   Вызывает PersistentShapes.Empty()
1153   Перебор — for (const TPair<FName, UNiagaraDataInterfaceDebugDraw::ShapeId>& ExistingShape : PersistentShapeIds)
1155     Цикл — for (int32 i = 0; i< Scripts.Num(); i++)
1157       Объявляет — UNiagaraScript* Script = Scripts[i];
1158       Объявляет — bool bIsLocal = ScriptIsLocal[i];
1159       Если (Script)
1161         Объявляет — TArray<FName, TInlineAllocator<16>> ParamNames;
1162         Объявляет — bool bIsValid = false;
1164         Выбор ветви — switch (ExistingShape.Value)
1166           Ветка UNiagaraDataInterfaceDebugDraw::Line
1168             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("StartLocation")))
1169             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("StartLocationCoordinateSpace")))
1170             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("EndLocation")))
1171             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("EndLocationCoordinateSpace")))
1172             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Color")))
1174             Объявляет — TOptional<FVector3f> StartLocation = GetCompileTag<FVector3f>(SystemInstance, Script, FNiagaraTypeDefinition::GetVec3Def(), ParamNames[0]);
1175             Объявляет — TOptional<FVector3f> EndLocation = GetCompileTag<FVector3f>(SystemInstance, Script, FNiagaraTypeDefinition::GetVec3Def(), ParamNames[2]);
1177             Записывает в bIsValid значение StartLocation.IsSet() || EndLocation.IsSet()
1179             Выходит из ближайшего цикла или switch — break;
1181           Ветка UNiagaraDataInterfaceDebugDraw::Rectangle
1183             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Center")))
1184             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("CenterCoordinateSpace")))
1185             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Offset")))
1186             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("OffsetCoordinateSpace")))
1187             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Extents")))
1188             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("HalfExtents")))
1189             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("XAxis")))
1190             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("YAxis")))
1191             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("AxisVectorsCoordinateSpace")))
1192             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("NumXSegments")))
1193             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("NumYSegments")))
1194             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("UnboundedPlane")))
1195             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Color")))
1197             Объявляет — TOptional<FVector3f> Center = GetCompileTag<FVector3f>(SystemInstance, Script, FNiagaraTypeDefinition::GetVec3Def(), ParamNames[0]);
1198             Объявляет — TOptional<FVector2f> Extents = GetCompileTag<FVector2f>(SystemInstance, Script, FNiagaraTypeDefinition::GetVec2Def(), ParamNames[4]);
1200             Записывает в bIsValid значение Center.IsSet() || Extents.IsSet()
1202             Выходит из ближайшего цикла или switch — break;
1204           Ветка UNiagaraDataInterfaceDebugDraw::Circle
1206             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Center")))
1207             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("CenterCoordinateSpace")))
1208             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Offset")))
1209             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("OffsetCoordinateSpace")))
1210             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Radius")))
1211             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("XAxis")))
1212             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("YAxis")))
1213             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("AxisVectorsCoordinateSpace")))
1214             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("NumSegments")))
1215             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Color")))
1217             Объявляет — TOptional<FVector3f> Center = GetCompileTag<FVector3f>(SystemInstance, Script, FNiagaraTypeDefinition::GetVec3Def(), ParamNames[0]);
1218             Объявляет — TOptional<float> Radius = GetCompileTag<float>(SystemInstance, Script, FNiagaraTypeDefinition::GetFloatDef(), ParamNames[4]);
1220             Записывает в bIsValid значение Center.IsSet() || Radius.IsSet()
1222             Выходит из ближайшего цикла или switch — break;
1224           Ветка UNiagaraDataInterfaceDebugDraw::Box
1226             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Center")))
1227             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("CenterCoordinateSpace")))
1228             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Offset")))
1229             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("OffsetCoordinateSpace")))
1230             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("RotationAxis")))
1231             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("RotationNormalizedAngle")))
1232             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("RotationCoordinateSpace")))
1233             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Extents")))
1234             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("HalfExtents")))
1235             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Color")))
1237             Объявляет — TOptional<FVector3f> Center = GetCompileTag<FVector3f>(SystemInstance, Script, FNiagaraTypeDefinition::GetVec3Def(), ParamNames[0]);
1238             Объявляет — TOptional<FVector3f> Extents = GetCompileTag<FVector3f>(SystemInstance, Script, FNiagaraTypeDefinition::GetVec3Def(), ParamNames[7]);
1240             Записывает в bIsValid значение Center.IsSet() || Extents.IsSet()
1242             Выходит из ближайшего цикла или switch — break;
1244           Ветка UNiagaraDataInterfaceDebugDraw::Sphere
1246             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Center")))
1247             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Center Coordinate Space")))
1248             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Offset From Center")))
1249             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Offset Coordinate Space")))
1250             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Radius")))
1251             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Radius Coordinate Space")))
1252             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Hemisphere X")))
1253             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Hemisphere Y")))
1254             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Hemisphere Z")))
1255             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Sphere Orientation Axis")))
1256             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("RotationCoordinateSpace")))
1257             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Additional Rotation")))
1258             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("NonUniform Scale")))
1259             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Num Segments")))
1260             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Color")))
1262             Объявляет — TOptional<FVector3f> Center = GetCompileTag<FVector3f>(SystemInstance, Script, FNiagaraTypeDefinition::GetVec3Def(), ParamNames[0]);
1263             Объявляет — TOptional<float> Radius = GetCompileTag<float>(SystemInstance, Script, FNiagaraTypeDefinition::GetFloatDef(), ParamNames[4]);
1265             Записывает в bIsValid значение Center.IsSet() || Radius.IsSet()
1267             Выходит из ближайшего цикла или switch — break;
1269           Ветка UNiagaraDataInterfaceDebugDraw::Cylinder
1271             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Center")))
1272             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("CenterCoordinateSpace")))
1273             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Offset")))
1274             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("OffsetCoordinateSpace")))
1275             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Radius")))
1276             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Height")))
1277             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("IsHalfHeight")))
1278             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Hemisphere X")))
1279             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Hemisphere Y")))
1280             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Orientation Axis")))
1281             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("OrientationAxisCoordinateSpace")))
1282             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("NonUniform Scale")))
1283             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Num Radius Segments")))
1284             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Num Height Segments")))
1285             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Color")))
1287             Объявляет — TOptional<FVector3f> Center = GetCompileTag<FVector3f>(SystemInstance, Script, FNiagaraTypeDefinition::GetVec3Def(), ParamNames[0]);
1288             Объявляет — TOptional<float> Radius = GetCompileTag<float>(SystemInstance, Script, FNiagaraTypeDefinition::GetFloatDef(), ParamNames[4]);
1290             Записывает в bIsValid значение Center.IsSet() || Radius.IsSet()
1292             Выходит из ближайшего цикла или switch — break;
1294           Ветка UNiagaraDataInterfaceDebugDraw::Cone
1296             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Center")))
1297             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("CenterCoordinateSpace")))
1298             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Offset")))
1299             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("OffsetCoordinateSpace")))
1300             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Angle")))
1301             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Length")))
1302             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Orientation Axis")))
1303             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("OrientationAxisCoordinateSpace")))
1304             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("NonUniform Scale")))
1305             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Num Radius Segments")))
1306             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Num Height Segments")))
1307             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Color")))
1309             Объявляет — TOptional<FVector3f> Center = GetCompileTag<FVector3f>(SystemInstance, Script, FNiagaraTypeDefinition::GetVec3Def(), ParamNames[0]);
1310             Объявляет — TOptional<float> Radius = GetCompileTag<float>(SystemInstance, Script, FNiagaraTypeDefinition::GetFloatDef(), ParamNames[4]);
1312             Записывает в bIsValid значение Center.IsSet() || Radius.IsSet()
1314             Выходит из ближайшего цикла или switch — break;
1316           Ветка UNiagaraDataInterfaceDebugDraw::Torus
1318             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Center")))
1319             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("CenterCoordinateSpace")))
1320             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Offset")))
1321             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("OffsetCoordinateSpace")))
1322             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("MajorRadius")))
1323             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("MinorRadius")))
1324             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Orientation Axis")))
1325             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("OrientationAxisCoordinateSpace")))
1326             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("NonUniform Scale")))
1327             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("MajorRadiusSegments")))
1328             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("MinorRadiusSegments")))
1329             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Color")))
1331             Объявляет — TOptional<FVector3f> Center = GetCompileTag<FVector3f>(SystemInstance, Script, FNiagaraTypeDefinition::GetVec3Def(), ParamNames[0]);
1332             Объявляет — TOptional<float> MajorRadius = GetCompileTag<float>(SystemInstance, Script, FNiagaraTypeDefinition::GetFloatDef(), ParamNames[4]);
1333             Объявляет — TOptional<float> MinorRadius = GetCompileTag<float>(SystemInstance, Script, FNiagaraTypeDefinition::GetFloatDef(), ParamNames[5]);
1335             Записывает в bIsValid значение Center.IsSet() || MajorRadius.IsSet() || MinorRadius.IsSet()
1337             Выходит из ближайшего цикла или switch — break;
1339           Ветка UNiagaraDataInterfaceDebugDraw::CoordinateSystem
1341             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Center")))
1342             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("CenterCoordinateSpace")))
1343             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Offset")))
1344             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("OffsetCoordinateSpace")))
1345             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Rotation")))
1346             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("RotationCoordinateSpace")))
1347             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Scale")))
1349             Объявляет — TOptional<FVector3f> Center = GetCompileTag<FVector3f>(SystemInstance, Script, FNiagaraTypeDefinition::GetVec3Def(), ParamNames[0]);
1351             Записывает в bIsValid значение Center.IsSet()
1353             Выходит из ближайшего цикла или switch — break;
1355           Ветка UNiagaraDataInterfaceDebugDraw::Grid2D
1357             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Center")))
1358             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("CenterCoordinateSpace")))
1359             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Offset")))
1360             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("OffsetCoordinateSpace")))
1361             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Rotation")))
1362             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("RotationCoordinateSpace")))
1363             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Extents")))
1364             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("NumCellsX")))
1365             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("NumCellsY")))
1366             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Color")))
1368             Объявляет — TOptional<FVector3f> Center = GetCompileTag<FVector3f>(SystemInstance, Script, FNiagaraTypeDefinition::GetVec3Def(), ParamNames[0]);
1370             Записывает в bIsValid значение Center.IsSet()
1372             Выходит из ближайшего цикла или switch — break;
1374           Ветка UNiagaraDataInterfaceDebugDraw::Grid3D
1376             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Center")))
1377             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("CenterCoordinateSpace")))
1378             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Offset")))
1379             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("OffsetCoordinateSpace")))
1380             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Rotation")))
1381             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("RotationCoordinateSpace")))
1382             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Extents")))
1383             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("NumCellsX")))
1384             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("NumCellsY")))
1385             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("NumCellsZ")))
1386             Вызывает ParamNames.Add(GenerateParameterName(ExistingShape, TEXT("Color")))
1388             Объявляет — TOptional<FVector3f> Center = GetCompileTag<FVector3f>(SystemInstance, Script, FNiagaraTypeDefinition::GetVec3Def(), ParamNames[0]);
1390             Записывает в bIsValid значение Center.IsSet()
1392             Выходит из ближайшего цикла или switch — break;
1396         Если (bIsValid)
1398           Объявляет — int32 Index = PersistentShapes.Emplace();
1399           Записывает в PersistentShapes[Index].ShapeId значение ExistingShape.Value
1400           Записывает в PersistentShapes[Index].Script значение Script
1401           Записывает в PersistentShapes[Index].bSimSpaceIsLocal значение bIsLocal
1402           Записывает в PersistentShapes[Index].ParameterNames значение MoveTemp(ParamNames)
1409   Записывает в bResolvedPersistentShapes значение true
1412 Если (bResolvedPersistentShapes)
1414   Перебор — for (FDebugPrim_PersistentShape& Shape : PersistentShapes)
1416     Вызывает Shape.Draw(this, SystemInstance, DeltaSeconds)
```

<a id="sym-367984"></a>

## FNDIDebugDrawProxy::ConsumePerInstanceDataFromGameThread

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 1434 · function

```
void FNDIDebugDrawProxy::ConsumePerInstanceDataFromGameThread(void * PerInstanceData,const FNiagaraSystemInstanceID & Instance)
```

AST · строки 1434–1434

```
1434 Пустое тело функции.
```

<a id="sym-367985"></a>

## FNDIDebugDrawProxy::PerInstanceDataPassedToRenderThreadSize

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 1435 · function

```
int32 FNDIDebugDrawProxy::PerInstanceDataPassedToRenderThreadSize() const
```

AST · строки 1435–1435

```
1435 Возвращает 0
```

<a id="sym-367986"></a>

## NDIDebugDrawLocal::FDebugPrim_Line::VMBindings::VMBindings

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 1486 · function

```
NDIDebugDrawLocal::FDebugPrim_Line::VMBindings::VMBindings(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1486–1491

```
1487 Инициализирует — : LineStartParam(Context) , LineEndParam(Context) , ColorParam(Context)
1490 Пустое тело функции.
```

<a id="sym-367987"></a>

## NDIDebugDrawLocal::FDebugPrim_Line::PersistentVMBindings::PersistentVMBindings

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 1500 · function

```
NDIDebugDrawLocal::FDebugPrim_Line::PersistentVMBindings::PersistentVMBindings(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1500–1508

```
1501 Инициализирует — : StartLocationParam(Context) , StartLocationWSParam(Context) , EndLocationParam(Context) , EndLocationWSParam(Context) , ColorParam(Context)
1506 Пустое тело функции.
```

<a id="sym-367988"></a>

## NDIDebugDrawLocal::FDebugPrim_Line::Draw

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 1518 · function

```
void NDIDebugDrawLocal::FDebugPrim_Line::Draw(FNDIDebugDrawInstanceData_GameThread * InstanceData,VMBindings & Bindings,bool bExecute)
```

AST · строки 1518–1528

```
1520 Объявляет — const FVector3f LineStart = Bindings.LineStartParam.GetAndAdvance();
1521 Объявляет — const FVector3f LineEnd = Bindings.LineEndParam.GetAndAdvance();
1522 Объявляет — const FLinearColor Color = Bindings.ColorParam.GetAndAdvance();
1524 Если (bExecute)
1526   Вызывает InstanceData->AddLine(LineStart, LineEnd, Color)
```

<a id="sym-367989"></a>

## NDIDebugDrawLocal::FDebugPrim_Rectangle::VMBindings::VMBindings

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 1536 · function

```
NDIDebugDrawLocal::FDebugPrim_Rectangle::VMBindings::VMBindings(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1536–1546

```
1537 Инициализирует — : LocationParam(Context) , XAxisParam(Context) , YAxisParam(Context) , ExtentsParam(Context) , NumXSegments(Context) , NumYSegments(Context) , ColorParam(Context) , UnboundedParam(Context)
1545 Пустое тело функции.
```

<a id="sym-367990"></a>

## NDIDebugDrawLocal::FDebugPrim_Rectangle::PersistentVMBindings::PersistentVMBindings

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 1560 · function

```
NDIDebugDrawLocal::FDebugPrim_Rectangle::PersistentVMBindings::PersistentVMBindings(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1560–1576

```
1561 Инициализирует — : LocationParam(Context) , LocationWSParam(Context) , OffsetParam(Context) , OffsetWSParam(Context) , ExtentsParam(Context) , HalfExtentsParam(Context) , XAxisParam(Context) , YAxisParam(Context) , AxisCoordinateSpace(Context) , NumXSegmentsParam(Context) , NumYSegmentsParam(Context) , UnboundedParam(Context) , ColorParam(Context)
1574 Пустое тело функции.
```

<a id="sym-367991"></a>

## NDIDebugDrawLocal::FDebugPrim_Rectangle::Draw

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 1594 · function

```
void NDIDebugDrawLocal::FDebugPrim_Rectangle::Draw(FNDIDebugDrawInstanceData_GameThread * InstanceData,VMBindings & Bindings,bool bExecute)
```

AST · строки 1594–1609

```
1596 Объявляет — const FVector3f Location = Bindings.LocationParam.GetAndAdvance();
1597 Объявляет — const FVector3f XAxis = Bindings.XAxisParam.GetAndAdvance();
1598 Объявляет — const FVector3f YAxis = Bindings.YAxisParam.GetAndAdvance();
1599 Объявляет — const FVector2f Extents = Bindings.ExtentsParam.GetAndAdvance();
1600 Объявляет — const FIntPoint NumSegments = FIntPoint(FMath::Clamp(Bindings.NumXSegments.GetAndAdvance(), 1, 16), FMath::Clamp(Bindings.NumYSegments.GetAndAdvance(), 1, 16));
1601 Объявляет — const FLinearColor Color = Bindings.ColorParam.GetAndAdvance();
1603 Объявляет — const bool bUnbounded = Bindings.UnboundedParam.GetAndAdvance();
1605 Если (bExecute)
1607   Вызывает InstanceData->AddRectangle(Location, XAxis, YAxis, Extents, NumSegments, Color, bUnbounded)
```

<a id="sym-367992"></a>

## NDIDebugDrawLocal::FDebugPrim_Circle::VMBindings::VMBindings

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 1617 · function

```
NDIDebugDrawLocal::FDebugPrim_Circle::VMBindings::VMBindings(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1617–1625

```
1618 Инициализирует — : LocationParam(Context) , XAxisParam(Context) , YAxisParam(Context) , ScaleParam(Context) , SegmentsParam(Context) , ColorParam(Context)
1624 Пустое тело функции.
```

<a id="sym-367993"></a>

## NDIDebugDrawLocal::FDebugPrim_Circle::PersistentVMBindings::PersistentVMBindings

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 1637 · function

```
NDIDebugDrawLocal::FDebugPrim_Circle::PersistentVMBindings::PersistentVMBindings(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1637–1650

```
1638 Инициализирует — : LocationParam(Context) , LocationWSParam(Context) , OffsetParam(Context) , OffsetWSParam(Context) , RadiusParam(Context) , XAxisParam(Context) , YAxisParam(Context) , AxisCoordinateSpace(Context) , NumSegmentsParam(Context) , ColorParam(Context)
1648 Пустое тело функции.
```

<a id="sym-367994"></a>

## NDIDebugDrawLocal::FDebugPrim_Circle::Draw

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 1665 · function

```
void NDIDebugDrawLocal::FDebugPrim_Circle::Draw(FNDIDebugDrawInstanceData_GameThread * InstanceData,VMBindings & Bindings,bool bExecute)
```

AST · строки 1665–1678

```
1667 Объявляет — const FVector3f Location = Bindings.LocationParam.GetAndAdvance();
1668 Объявляет — const FVector3f XAxis = Bindings.XAxisParam.GetAndAdvance();
1669 Объявляет — const FVector3f YAxis = Bindings.YAxisParam.GetAndAdvance();
1670 Объявляет — const float Scale = Bindings.ScaleParam.GetAndAdvance();
1671 Объявляет — const int32 Segments = FMath::Clamp(Bindings.SegmentsParam.GetAndAdvance(), 4, 16);
1672 Объявляет — const FLinearColor Color = Bindings.ColorParam.GetAndAdvance();
1674 Если (bExecute)
1676   Вызывает InstanceData->AddCircle(Location, XAxis, YAxis, Scale, Segments, Color)
```

<a id="sym-367995"></a>

## NDIDebugDrawLocal::FDebugPrim_Box::VMBindings::VMBindings

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 1686 · function

```
NDIDebugDrawLocal::FDebugPrim_Box::VMBindings::VMBindings(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1686–1692

```
1687 Инициализирует — : LocationParam(Context) , RotationParam(Context) , ExtentsParam(Context) , ColorParam(Context)
1691 Пустое тело функции.
```

<a id="sym-367996"></a>

## NDIDebugDrawLocal::FDebugPrim_Box::PersistentVMBindings::PersistentVMBindings

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 1702 · function

```
NDIDebugDrawLocal::FDebugPrim_Box::PersistentVMBindings::PersistentVMBindings(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1702–1715

```
1703 Инициализирует — : LocationParam(Context) , LocationWSParam(Context) , OffsetParam(Context) , OffsetWSParam(Context) , ExtentsParam(Context) , HalfExtentsParam(Context) , RotationAxisParam(Context) , RotationAngleParam(Context) , RotationWSParam(Context) , ColorParam(Context)
1713 Пустое тело функции.
```

<a id="sym-367997"></a>

## NDIDebugDrawLocal::FDebugPrim_Box::Draw

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 1730 · function

```
void NDIDebugDrawLocal::FDebugPrim_Box::Draw(FNDIDebugDrawInstanceData_GameThread * InstanceData,VMBindings & Bindings,bool bExecute)
```

AST · строки 1730–1741

```
1732 Объявляет — const FVector3f Location = Bindings.LocationParam.GetAndAdvance();
1733 Объявляет — const FQuat4f Rotation = Bindings.RotationParam.GetAndAdvance();
1734 Объявляет — const FVector3f Extents = Bindings.ExtentsParam.GetAndAdvance();
1735 Объявляет — const FLinearColor Color = Bindings.ColorParam.GetAndAdvance();
1737 Если (bExecute)
1739   Вызывает InstanceData->AddBox(Location, Rotation, Extents, Color)
```

<a id="sym-367998"></a>

## NDIDebugDrawLocal::FDebugPrim_Sphere::VMBindings::VMBindings

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 1749 · function

```
NDIDebugDrawLocal::FDebugPrim_Sphere::VMBindings::VMBindings(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1749–1755

```
1750 Инициализирует — : LocationParam(Context) , RadiusParam(Context) , SegmentsParam(Context) , ColorParam(Context)
1754 Пустое тело функции.
```

<a id="sym-367999"></a>

## NDIDebugDrawLocal::FDebugPrim_Sphere::PersistentVMBindings::PersistentVMBindings

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 1765 · function

```
NDIDebugDrawLocal::FDebugPrim_Sphere::PersistentVMBindings::PersistentVMBindings(FVectorVMExternalFunctionContext & Context)
```

AST · строки 1765–1782

```
1766 Инициализирует — : CenterParam(Context) , CenterWSParam(Context) , OffsetParam(Context) , OffsetWSParam(Context) , RadiusParam(Context) , RadiusWSParam(Context) , HemiXParam(Context) , HemiYParam(Context) , HemiZParam(Context) , OrientationAxisParam(Context) , RotationWSParam(Context) , AdditionalRotationParam(Context) , NonUniformScaleParam(Context) , SegmentsParam(Context) , ColorParam(Context)
1781 Пустое тело функции.
```

<a id="sym-368000"></a>

## NDIDebugDrawLocal::FDebugPrim_Sphere::Draw

Plugins/FX/Niagara/Source/Niagara/Private/DataInterface/NiagaraDataInterfaceDebugDraw.cpp, строка 1802 · function

```
void NDIDebugDrawLocal::FDebugPrim_Sphere::Draw(FNDIDebugDrawInstanceData_GameThread * InstanceData,VMBindings & Bindings,bool bExecute)
```

AST · строки 1802–1813

```
1804 Объявляет — const FVector3f Location = Bindings.LocationParam.GetAndAdvance();
1805 Объявляет — const float Radius = Bindings.RadiusParam.GetAndAdvance();
1806 Объявляет — const int32 Segments = FMath::Clamp(Bindings.SegmentsParam.GetAndAdvance(), 4, 16);
1807 Объявляет — const FLinearColor Color = Bindings.ColorParam.GetAndAdvance();
1809 Если (bExecute)
1811   Вызывает InstanceData->AddSphere(Location, Radius, Segments, Color)
```

