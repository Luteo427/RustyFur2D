# Записи 376001–377000

[По модулям](README.md) · [Предыдущий том](symbols-0376.md) · [Следующий том](symbols-0378.md)

<a id="sym-376001"></a>

## UNiagaraStatelessModule_ScaleRibbonWidth::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleRibbonWidth.cpp, строка 107 · function

```
const TCHAR * UNiagaraStatelessModule_ScaleRibbonWidth::GetShaderTemplatePath() const
```

Возвращает результат TEXT с аргументами "/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleRibbonWidth.ush". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает TEXT("/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleRibbonWidth.ush")
```

<a id="sym-376002"></a>

## UNiagaraStatelessModule_ScaleRibbonWidth::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleRibbonWidth.cpp, строка 112 · function

```
void UNiagaraStatelessModule_ScaleRibbonWidth::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

AST · строки 112–119

```
114 Объявляет — using namespace NSMScaleRibbonWidthPrivate;
116 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
117 Вызывает OutVariables.AddUnique(StatelessGlobals.RibbonWidthVariable)
118 Вызывает OutVariables.AddUnique(StatelessGlobals.PreviousRibbonWidthVariable)
```

<a id="sym-376003"></a>

## NSMScaleSpriteSizePrivate::ParticleSimulate

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleSpriteSize.cpp, строка 25 · function

```
void NSMScaleSpriteSizePrivate::ParticleSimulate(const NiagaraStateless::FParticleSimulationContext & ParticleSimulationContext)
```

AST · строки 25–46

```
27 Объявляет — using namespace NiagaraStateless;
29 Объявляет — const FModuleBuiltData* ModuleBuiltData = ParticleSimulationContext.ReadBuiltData<FModuleBuiltData>();
31 Объявляет — const FVector2f ScaleFactor = ParticleSimulationContext.GetParameterBufferFloatDefaulted(ModuleBuiltData->CurveScaleOffset, ModuleBuiltData->CurveScale);
32 Объявляет — const float* NormalizedAgeData = ParticleSimulationContext.GetParticleNormalizedAge();
33 Объявляет — const float* PreviousNormalizedAgeData = ParticleSimulationContext.GetParticlePreviousNormalizedAge();
35 Цикл — for (uint32 i = 0; i < ParticleSimulationContext.GetNumInstances(); ++i)
37   Объявляет — const FVector2f SpriteSize = ParticleSimulationContext.ReadParticleVariable(ModuleBuiltData->SpriteSizeVariableOffset, i, FVector2f::ZeroVector);
38   Объявляет — const FVector2f PreviousSpriteSize = ParticleSimulationContext.ReadParticleVariable(ModuleBuiltData->PreviousSpriteSizeVariableOffset, i, FVector2f::ZeroVector);
40   Объявляет — FVector2f Scales[2];
41   Вызывает ParticleSimulationContext.SampleDistributionValues(ModuleBuiltData->DistributionParameters, i, 0, NormalizedAgeData[i], PreviousNormalizedAgeData[i], Scales[0], Scales[1])
43   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->SpriteSizeVariableOffset, i, SpriteSize * Scales[0])
44   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->PreviousSpriteSizeVariableOffset, i, PreviousSpriteSize * Scales[1])
```

<a id="sym-376004"></a>

## UNiagaraStatelessModule_ScaleSpriteSize::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleSpriteSize.cpp, строка 49 · function

```
void UNiagaraStatelessModule_ScaleSpriteSize::PostInitProperties()
```

AST · строки 49–63

```
51 Объявляет — using namespace NSMScaleSpriteSizePrivate;
53 Вызывает Super::PostInitProperties()
55 Ветка препроцессора — #if WITH_EDITORONLY_DATA
56   Если (HasAnyFlags(RF_ClassDefaultObject) == false)
58     Вызывает ScaleCurveRange.SetUsage(ENiagaraParameterBindingUsage::NotParticle)
59     Вызывает ScaleCurveRange.SetAllowedTypeDefinitions({ FNiagaraTypeDefinition::GetVec2Def() })
60     Вызывает ScaleCurveRange.SetDefaultParameter(FNiagaraTypeDefinition::GetVec2Def(), FVector2f::One())
```

<a id="sym-376005"></a>

## UNiagaraStatelessModule_ScaleSpriteSize::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleSpriteSize.cpp, строка 65 · function

```
void UNiagaraStatelessModule_ScaleSpriteSize::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 65–87

```
67 Объявляет — using namespace NSMScaleSpriteSizePrivate;
69 Объявляет — FModuleBuiltData* BuiltData = BuildContext.AllocateBuiltData<FModuleBuiltData>();
71 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
72 Записывает в BuiltData->SpriteSizeVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.SpriteSizeVariable)
73 Записывает в BuiltData->PreviousSpriteSizeVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.PreviousSpriteSizeVariable)
75 Объявляет — const bool bAttributesUsed = (BuiltData->SpriteSizeVariableOffset != INDEX_NONE || BuiltData->PreviousSpriteSizeVariableOffset != INDEX_NONE);
76 Если (IsModuleEnabled() && bAttributesUsed)
78   Записывает в BuiltData->DistributionParameters значение BuildContext.AddDistribution(ScaleDistribution)
79   Если (UseScaleCurveRange())
81     Записывает в BuiltData->CurveScaleOffset значение BuildContext.AddRendererBinding(ScaleCurveRange.ResolvedParameter)
82     Записывает в BuiltData->CurveScale значение ScaleCurveRange.GetDefaultValue<FVector2f>()
85   Вызывает BuildContext.AddParticleSimulationExecSimulate(&ParticleSimulate)
```

<a id="sym-376006"></a>

## UNiagaraStatelessModule_ScaleSpriteSize::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleSpriteSize.cpp, строка 89 · function

```
void UNiagaraStatelessModule_ScaleSpriteSize::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

AST · строки 89–94

```
91 Объявляет — using namespace NSMScaleSpriteSizePrivate;
93 Вызывает ShaderParametersBuilder.AddParameterNestedStruct<FParameters>()
```

<a id="sym-376007"></a>

## UNiagaraStatelessModule_ScaleSpriteSize::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleSpriteSize.cpp, строка 96 · function

```
void UNiagaraStatelessModule_ScaleSpriteSize::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

AST · строки 96–105

```
98 Объявляет — using namespace NSMScaleSpriteSizePrivate;
100 Объявляет — const FModuleBuiltData* ModuleBuiltData = SetShaderParameterContext.ReadBuiltData<FModuleBuiltData>();
102 Объявляет — FParameters* Parameters = SetShaderParameterContext.GetParameterNestedStruct<FParameters>();
103 Записывает в Parameters->ScaleSpriteSize_Distribution значение ModuleBuiltData->DistributionParameters
104 Записывает в Parameters->ScaleSpriteSize_CurveScale значение SetShaderParameterContext.GetRendererParameterValue(ModuleBuiltData->CurveScaleOffset, ModuleBuiltData->CurveScale)
```

<a id="sym-376008"></a>

## UNiagaraStatelessModule_ScaleSpriteSize::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleSpriteSize.cpp, строка 108 · function

```
const TCHAR * UNiagaraStatelessModule_ScaleSpriteSize::GetShaderTemplatePath() const
```

Возвращает результат TEXT с аргументами "/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleSpriteSize.ush". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает TEXT("/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleSpriteSize.ush")
```

<a id="sym-376009"></a>

## UNiagaraStatelessModule_ScaleSpriteSize::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleSpriteSize.cpp, строка 113 · function

```
void UNiagaraStatelessModule_ScaleSpriteSize::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

AST · строки 113–120

```
115 Объявляет — using namespace NSMScaleSpriteSizePrivate;
117 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
118 Вызывает OutVariables.AddUnique(StatelessGlobals.SpriteSizeVariable)
119 Вызывает OutVariables.AddUnique(StatelessGlobals.PreviousSpriteSizeVariable)
```

<a id="sym-376010"></a>

## NSMScaleSpriteSizeBySpeedPrivate::ParticleSimulate

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleSpriteSizeBySpeed.cpp, строка 24 · function

```
void NSMScaleSpriteSizeBySpeedPrivate::ParticleSimulate(const NiagaraStateless::FParticleSimulationContext & ParticleSimulationContext)
```

AST · строки 24–58

```
26 Объявляет — using namespace NiagaraStateless;
28 Объявляет — const FModuleBuiltData* ModuleBuiltData = ParticleSimulationContext.ReadBuiltData<FModuleBuiltData>();
29 Объявляет — const UNiagaraStatelessModule_ScaleSpriteSizeBySpeed::FParameters* Parameters = ParticleSimulationContext.ReadParameterNestedStruct<UNiagaraStatelessModule_ScaleSpriteSizeBySpeed::FParameters>();
31 Цикл — for (uint32 i = 0; i < ParticleSimulationContext.GetNumInstances(); ++i)
33   Объявляет — const FVector3f Position = ParticleSimulationContext.ReadParticleVariable(ModuleBuiltData->PositionVariableOffset, i, FVector3f::ZeroVector);
34   Объявляет — FVector3f Velocity;
35   Если (ModuleBuiltData->PreviousPositionVariableOffset != INDEX_NONE)
37     Объявляет — const FVector3f PreviousPosition = ParticleSimulationContext.ReadParticleVariable(ModuleBuiltData->PreviousPositionVariableOffset, i, Position);
38     Записывает в Velocity значение (Position - PreviousPosition) * ParticleSimulationContext.GetInvDeltaTime()
40   Иначе
42     Записывает в Velocity значение ParticleSimulationContext.ReadParticleVariable(ModuleBuiltData->VelocityVariableOffset, i, FVector3f::ZeroVector)
44   Объявляет — const float Speed = Velocity.SquaredLength();
45   Объявляет — const float NormSpeed = FMath::Clamp(Speed * Parameters->ScaleSpriteSizeBySpeed_VelocityNorm, 0.0f, 1.0f);
46   Объявляет — const float Interp = ParticleSimulationContext.SampleDistributionValue<float>(Parameters->ScaleSpriteSizeBySpeed_ScaleDistribution, i, 0, NormSpeed);
47   Объявляет — const FVector2f Scale = Parameters->ScaleSpriteSizeBySpeed_ScaleFactorBias + (Parameters->ScaleSpriteSizeBySpeed_ScaleFactorScale * FMath::Clamp(Interp, 0.0f, 1.0f));
49   Объявляет — FVector2f SpriteSize = ParticleSimulationContext.ReadParticleVariable(ModuleBuiltData->SpriteSizeVariableOffset, i, FVector2f::One());
50   Объявляет — FVector2f PreviousSpriteSize = ParticleSimulationContext.ReadParticleVariable(ModuleBuiltData->PreviousSpriteSizeVariableOffset, i, FVector2f::One());
52   Обновляет SpriteSize операцией *= с Scale
53   Обновляет PreviousSpriteSize операцией *= с Scale
55   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->SpriteSizeVariableOffset, i, SpriteSize)
56   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->PreviousSpriteSizeVariableOffset, i, PreviousSpriteSize)
```

<a id="sym-376011"></a>

## UNiagaraStatelessModule_ScaleSpriteSizeBySpeed::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleSpriteSizeBySpeed.cpp, строка 61 · function

```
void UNiagaraStatelessModule_ScaleSpriteSizeBySpeed::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 61–100

```
63 Объявляет — using namespace NSMScaleSpriteSizeBySpeedPrivate;
65 Объявляет — FModuleBuiltData* BuiltData = BuildContext.AllocateBuiltData<FModuleBuiltData>();
66 Если (!IsModuleEnabled())
68   Завершает вызов без значения
71 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
72 Записывает в BuiltData->PositionVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.PositionVariable)
73 Записывает в BuiltData->PreviousPositionVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.PreviousPositionVariable)
74 Записывает в BuiltData->VelocityVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.VelocityVariable)
75 Записывает в BuiltData->SpriteSizeVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.SpriteSizeVariable)
76 Записывает в BuiltData->PreviousSpriteSizeVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.PreviousSpriteSizeVariable)
78 Если (BuiltData->SpriteSizeVariableOffset == INDEX_NONE && BuiltData->PreviousSpriteSizeVariableOffset == INDEX_NONE)
80   Завершает вызов без значения
83 Записывает в BuiltData->VelocityNorm значение BuildContext.ConvertDistributionToRange(VelocityThreshold, DefaultVelocity)
84 Записывает в BuiltData->MinScaleFactor значение BuildContext.ConvertDistributionToRange(MinScaleFactor, FVector2f::One())
85 Записывает в BuiltData->MaxScaleFactor значение BuildContext.ConvertDistributionToRange(MaxScaleFactor, FVector2f::One())
86 Если (bSampleScaleFactorByCurve)
88   Записывает в BuiltData->ScaleDistribution значение BuildContext.AddDistribution(SampleFactorCurve)
90 Иначе
92   Объявляет — const FNiagaraDistributionFloat DefaultDistribution({ 0.0f, 1.0f });
93   Записывает в BuiltData->ScaleDistribution значение BuildContext.AddDistribution(DefaultDistribution)
96 Если (BuiltData->PreviousPositionVariableOffset != INDEX_NONE || BuiltData->VelocityVariableOffset != INDEX_NONE)
98   Вызывает BuildContext.AddParticleSimulationExecSimulate(&ParticleSimulate)
```

<a id="sym-376012"></a>

## UNiagaraStatelessModule_ScaleSpriteSizeBySpeed::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleSpriteSizeBySpeed.cpp, строка 102 · function

```
void UNiagaraStatelessModule_ScaleSpriteSizeBySpeed::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

AST · строки 102–105

```
104 Вызывает ShaderParametersBuilder.AddParameterNestedStruct<FParameters>()
```

<a id="sym-376013"></a>

## UNiagaraStatelessModule_ScaleSpriteSizeBySpeed::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleSpriteSizeBySpeed.cpp, строка 107 · function

```
void UNiagaraStatelessModule_ScaleSpriteSizeBySpeed::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

AST · строки 107–122

```
109 Объявляет — using namespace NSMScaleSpriteSizeBySpeedPrivate;
111 Объявляет — const FModuleBuiltData* ModuleBuiltData = SetShaderParameterContext.ReadBuiltData<FModuleBuiltData>();
113 Объявляет — const float VelocityNorm = SetShaderParameterContext.ConvertRangeToValue(ModuleBuiltData->VelocityNorm);
114 Объявляет — const FVector2f MinScale = SetShaderParameterContext.ConvertRangeToValue(ModuleBuiltData->MinScaleFactor);
115 Объявляет — const FVector2f MaxScale = SetShaderParameterContext.ConvertRangeToValue(ModuleBuiltData->MaxScaleFactor);
117 Объявляет — FParameters* Parameters = SetShaderParameterContext.GetParameterNestedStruct<FParameters>();
118 Записывает в Parameters->ScaleSpriteSizeBySpeed_ScaleFactorBias значение MinScale
119 Записывает в Parameters->ScaleSpriteSizeBySpeed_ScaleFactorScale значение MaxScale - MinScale
120 Записывает в Parameters->ScaleSpriteSizeBySpeed_VelocityNorm значение VelocityNorm > 0.0f ? 1.0f / (VelocityNorm * VelocityNorm) : 0.0f
121 Записывает в Parameters->ScaleSpriteSizeBySpeed_ScaleDistribution значение ModuleBuiltData->ScaleDistribution
```

<a id="sym-376014"></a>

## UNiagaraStatelessModule_ScaleSpriteSizeBySpeed::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleSpriteSizeBySpeed.cpp, строка 125 · function

```
const TCHAR * UNiagaraStatelessModule_ScaleSpriteSizeBySpeed::GetShaderTemplatePath() const
```

Возвращает результат TEXT с аргументами "/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleSpriteSizeBySpeed.ush". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает TEXT("/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleSpriteSizeBySpeed.ush")
```

<a id="sym-376015"></a>

## UNiagaraStatelessModule_ScaleSpriteSizeBySpeed::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ScaleSpriteSizeBySpeed.cpp, строка 130 · function

```
void UNiagaraStatelessModule_ScaleSpriteSizeBySpeed::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

AST · строки 130–135

```
132 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
133 Вызывает OutVariables.AddUnique(StatelessGlobals.SpriteSizeVariable)
134 Вызывает OutVariables.AddUnique(StatelessGlobals.PreviousSpriteSizeVariable)
```

<a id="sym-376016"></a>

## NSMShapeLocationPrivate::CalculateThicknessParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ShapeLocation.cpp, строка 64 · function

```
TTuple<float,float> NSMShapeLocationPrivate::CalculateThicknessParameters(ENSM_SurfaceExpansionMode ExpansionMode,float Thickness)
```

AST · строки 64–75

```
66 Объявляет — const float HThickness = Thickness * 0.5f;
67 Выбор ветви — switch (ExpansionMode)
69   Ветка ENSM_SurfaceExpansionMode::Inner
69     Возвращает MakeTuple(-HThickness, Thickness)
70   Ветка ENSM_SurfaceExpansionMode::Centered
70     Возвращает MakeTuple(0.0f, Thickness)
71   Ветка ENSM_SurfaceExpansionMode::Outside
71     Возвращает MakeTuple(HThickness, Thickness)
73 Вызывает checkNoEntry()
74 Возвращает MakeTuple(0.0f, 0.0f)
```

<a id="sym-376017"></a>

## NSMShapeLocationPrivate::CalculateCylinderThicknessParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ShapeLocation.cpp, строка 77 · function

```
TTuple<float,float> NSMShapeLocationPrivate::CalculateCylinderThicknessParameters(ENSM_SurfaceExpansionMode ExpansionMode,float Thickness)
```

AST · строки 77–88

```
79 Объявляет — const float HThickness = Thickness * 0.5f;
80 Выбор ветви — switch (ExpansionMode)
82   Ветка ENSM_SurfaceExpansionMode::Inner
82     Возвращает MakeTuple(Thickness, -Thickness)
83   Ветка ENSM_SurfaceExpansionMode::Centered
83     Возвращает MakeTuple(Thickness, -HThickness)
84   Ветка ENSM_SurfaceExpansionMode::Outside
84     Возвращает MakeTuple(Thickness, 0.0f)
86 Вызывает checkNoEntry()
87 Возвращает MakeTuple(0.0f, 0.0f)
```

<a id="sym-376018"></a>

## NSMShapeLocationPrivate::ShapeLocation_GetLocation

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ShapeLocation.cpp, строка 90 · function

```
FVector3f NSMShapeLocationPrivate::ShapeLocation_GetLocation(const NiagaraStateless::FParticleSimulationContext & ParticleSimulationContext,const UNiagaraStatelessModule_ShapeLocation::FParameters * ShaderParameters,uint32 iInstance)
```

AST · строки 90–190

```
93 Если ( ShaderParameters->ShapeLocation_Mode.X == 0 )
95   Объявляет — const FVector3f BoxSize = FVector3f(ShaderParameters->ShapeLocation_Parameters0);
96   Объявляет — const FQuat4f Rotation = FQuat4f(ShaderParameters->ShapeLocation_Parameters2.X, ShaderParameters->ShapeLocation_Parameters2.Y, ShaderParameters->ShapeLocation_Parameters2.Z, ShaderParameters->ShapeLocation_Parameters2.W);
97   Объявляет — const bool bOnSurface = ShaderParameters->ShapeLocation_Mode.Y == 1;
99   Объявляет — const FVector3f P0 = ParticleSimulationContext.RandomFloat3(iInstance, 0) - 0.5f;
100   Если (bOnSurface)
102     Объявляет — static const FVector3f FaceDirA[] = { FVector3f(0.0f, 1.0f, 0.0f), FVector3f(0.0f, 1.0f, 0.0f), FVector3f(0.0f, 0.0f, 1.0f), FVector3f(0.0f, 0.0f, 1.0f), FVector3f(1.0f, 0.0f, 0.0f), FVector3f(1.0f, 0.0f, 0.0f) };
103     Объявляет — static const FVector3f FaceDirB[] = { FVector3f(0.0f, 0.0f, 1.0f), FVector3f(0.0f, 0.0f, 1.0f), FVector3f(1.0f, 0.0f, 0.0f), FVector3f(1.0f, 0.0f, 0.0f), FVector3f(0.0f, 1.0f, 0.0f), FVector3f(0.0f, 1.0f, 0.0f) };
104     Объявляет — static const FVector3f FaceDirC[] = { FVector3f(1.0f, 0.0f, 0.0f), FVector3f(-1.0f, 0.0f, 0.0f), FVector3f(0.0f, 1.0f, 0.0f), FVector3f(0.0f,-1.0f, 0.0f), FVector3f(0.0f, 0.0f, 1.0f), FVector3f(0.0f, 0.0f,-1.0f) };
105     Объявляет — const uint32 NumFaces = ShaderParameters->ShapeLocation_Mode.Z;
107     Объявляет — const FVector3f Thickness = FVector3f(ShaderParameters->ShapeLocation_Parameters1);
108     Объявляет — const FVector3f LocalBoxSize = BoxSize + (Thickness * P0.Z);
110     Объявляет — const uint32 iAxis = ParticleSimulationContext.RandomUInt(iInstance, 1) % NumFaces;
111     Объявляет — FVector3f Location;
112     Записывает в Location значение LocalBoxSize * FaceDirA[iAxis] * P0.X
113     Обновляет Location операцией += с LocalBoxSize * FaceDirB[iAxis] * P0.Y
114     Обновляет Location операцией += с LocalBoxSize * FaceDirC[iAxis] * 0.5f
116     Возвращает Rotation.RotateVector(Location)
118   Иначе
120     Возвращает Rotation.RotateVector(P0 * BoxSize)
125 Если ( ShaderParameters->ShapeLocation_Mode.X == 1 )
127   Объявляет — const float HeightScale = ShaderParameters->ShapeLocation_Parameters0.W;
128   Объявляет — const float HeightBias = ShaderParameters->ShapeLocation_Parameters1.W;
129   Объявляет — const float Radius = ShaderParameters->ShapeLocation_Parameters2.W;
131   Объявляет — const FVector3f AxisX = FVector3f(ShaderParameters->ShapeLocation_Parameters0.X, ShaderParameters->ShapeLocation_Parameters0.Y, ShaderParameters->ShapeLocation_Parameters0.Z);
132   Объявляет — const FVector3f AxisY = FVector3f(ShaderParameters->ShapeLocation_Parameters1.X, ShaderParameters->ShapeLocation_Parameters1.Y, ShaderParameters->ShapeLocation_Parameters1.Z);
133   Объявляет — const FVector3f AxisZ = FVector3f(ShaderParameters->ShapeLocation_Parameters2.X, ShaderParameters->ShapeLocation_Parameters2.Y, ShaderParameters->ShapeLocation_Parameters2.Z);
135   Объявляет — const bool bOnSurface = (ShaderParameters->ShapeLocation_Mode.Y & 0x1) != 0;
136   Объявляет — const FVector4f Random = ParticleSimulationContext.RandomFloat4(iInstance, 0);
138   Объявляет — float XYOffset = Radius * Random.Z;
139   Объявляет — float ZOffset = Random.W * HeightScale + HeightBias;
140   Если (bOnSurface)
142     Объявляет — const bool bOnSurfaceIncludeEndCaps = (ShaderParameters->ShapeLocation_Mode.Y & 0x2) != 0;
143     Объявляет — const float ThicknessScale = reinterpret_cast<const float&>(ShaderParameters->ShapeLocation_Mode.Z);
144     Объявляет — const float ThicknessBias = reinterpret_cast<const float&>(ShaderParameters->ShapeLocation_Mode.W);
146     Объявляет — const uint32 Edge = (ParticleSimulationContext.RandomUInt(iInstance, 1) & 0x3) + (bOnSurfaceIncludeEndCaps ? 0 : 2);
147     Записывает в ZOffset значение Edge == 0 ? HeightBias - ThicknessBias - (ThicknessScale * Random.W) : ZOffset
148     Записывает в ZOffset значение Edge == 1 ? HeightBias + HeightScale + ThicknessBias + (ThicknessScale * Random.W) : ZOffset
149     Записывает в XYOffset значение Edge >= 2 ? Radius + ThicknessBias + (ThicknessScale * Random.Z) : (Radius + ThicknessBias + ThicknessScale) * Random.Z
151   Объявляет — const FVector2f XYLocation = ParticleSimulationContext.SafeNormalize(FVector2f(Random.X - 0.5f, Random.Y - 0.5f)) * XYOffset;
153   Объявляет — FVector3f Location;
154   Записывает в Location значение AxisX * XYLocation.X
155   Обновляет Location операцией += с AxisY * XYLocation.Y
156   Обновляет Location операцией += с AxisZ * ZOffset
157   Возвращает Location
161 Если ( ShaderParameters->ShapeLocation_Mode.X == 2 )
163   Объявляет — const float RadiusScale = ShaderParameters->ShapeLocation_Parameters0.X;
164   Объявляет — const float RadiusBias = ShaderParameters->ShapeLocation_Parameters0.Y;
165   Объявляет — const float UDistributionScale = ShaderParameters->ShapeLocation_Parameters0.Z;
166   Объявляет — const float UDistributionBias = ShaderParameters->ShapeLocation_Parameters0.W;
167   Объявляет — const FVector3f AxisX = FVector3f(ShaderParameters->ShapeLocation_Parameters1.X, ShaderParameters->ShapeLocation_Parameters1.Y, ShaderParameters->ShapeLocation_Parameters1.Z);
168   Объявляет — const FVector3f AxisY = FVector3f(ShaderParameters->ShapeLocation_Parameters2.X, ShaderParameters->ShapeLocation_Parameters2.Y, ShaderParameters->ShapeLocation_Parameters2.Z);
169   Объявляет — const float Radius = ParticleSimulationContext.RandomScaleBiasFloat(iInstance, 0, RadiusScale, RadiusBias);
170   Объявляет — const float U = ParticleSimulationContext.RandomScaleBiasFloat(iInstance, 1, UDistributionScale, UDistributionBias);
172   Объявляет — FVector3f Location;
173   Записывает в Location значение AxisX * FMath::Cos(U) * Radius
174   Обновляет Location операцией += с AxisY * FMath::Sin(U) * Radius
175   Возвращает Location
180 Объявляет — const float SphereScale = ShaderParameters->ShapeLocation_Parameters0.W;
181 Объявляет — const float SphereBias = ShaderParameters->ShapeLocation_Parameters1.W;
182 Объявляет — const FVector3f AxisX = FVector3f(ShaderParameters->ShapeLocation_Parameters0.X, ShaderParameters->ShapeLocation_Parameters0.Y, ShaderParameters->ShapeLocation_Parameters0.Z);
183 Объявляет — const FVector3f AxisY = FVector3f(ShaderParameters->ShapeLocation_Parameters1.X, ShaderParameters->ShapeLocation_Parameters1.Y, ShaderParameters->ShapeLocation_Parameters1.Z);
184 Объявляет — const FVector3f AxisZ = FVector3f(ShaderParameters->ShapeLocation_Parameters2.X, ShaderParameters->ShapeLocation_Parameters2.Y, ShaderParameters->ShapeLocation_Parameters2.Z);
186 Объявляет — const FVector3f Vector = ParticleSimulationContext.RandomUnitFloat3(iInstance, 0);
187 Объявляет — const FVector3f Location = Vector * ParticleSimulationContext.RandomScaleBiasFloat(iInstance, 1, SphereScale, SphereBias);
188 Возвращает (Location.X * AxisX) + (Location.Y * AxisY) + (Location.Z * AxisZ)
```

<a id="sym-376019"></a>

## NSMShapeLocationPrivate::ParticleSimulate

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ShapeLocation.cpp, строка 192 · function

```
void NSMShapeLocationPrivate::ParticleSimulate(const NiagaraStateless::FParticleSimulationContext & ParticleSimulationContext)
```

AST · строки 192–214

```
194 Объявляет — using namespace NiagaraStateless;
196 Объявляет — const FModuleBuiltData* ModuleBuiltData = ParticleSimulationContext.ReadBuiltData<FModuleBuiltData>();
197 Объявляет — const UNiagaraStatelessModule_ShapeLocation::FParameters* ShaderParameters = ParticleSimulationContext.ReadParameterNestedStruct<UNiagaraStatelessModule_ShapeLocation::FParameters>();
199 Объявляет — const float* ParticlesAge = ParticleSimulationContext.GetParticleNormalizedAge();
200 Объявляет — const float* ParticlesPreviousAge = ParticleSimulationContext.GetParticlePreviousNormalizedAge();
202 Цикл — for (uint32 i = 0; i < ParticleSimulationContext.GetNumInstances(); ++i)
204   Объявляет — const FVector3f ShapeLocation = ShapeLocation_GetLocation(ParticleSimulationContext, ShaderParameters, i);
205   Объявляет — const FVector3f Position = ParticleSimulationContext.ReadParticleVariable(ModuleBuiltData->PositionVariableOffset, i, FVector3f::ZeroVector);
206   Объявляет — const FVector3f PreviousPosition = ParticleSimulationContext.ReadParticleVariable(ModuleBuiltData->PreviousPositionVariableOffset, i, FVector3f::ZeroVector);
208   Объявляет — FVector3f PositionOffsets[2];
209   Вызывает ParticleSimulationContext.SampleDistributionValues(ShaderParameters->ShapeLocation_TransformOffset, i, 1, ParticlesAge[i], ParticlesPreviousAge[i], PositionOffsets[0], PositionOffsets[1])
211   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->PositionVariableOffset, i, Position + (PositionOffsets[0] * ShaderParameters->ShapeLocation_TransformOffsetScale) + ShapeLocation)
212   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->PreviousPositionVariableOffset, i, PreviousPosition + (PositionOffsets[1] * ShaderParameters->ShapeLocation_TransformOffsetScale) + ShapeLocation)
```

<a id="sym-376020"></a>

## UNiagaraStatelessModule_ShapeLocation::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ShapeLocation.cpp, строка 217 · function

```
void UNiagaraStatelessModule_ShapeLocation::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 217–295

```
219 Объявляет — using namespace NSMShapeLocationPrivate;
221 Объявляет — FModuleBuiltData* BuiltData = BuildContext.AllocateBuiltData<FModuleBuiltData>();
222 Если (!IsModuleEnabled())
224   Завершает вызов без значения
227 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
228 Записывает в BuiltData->PositionVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.PositionVariable)
229 Записывает в BuiltData->PreviousPositionVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.PreviousPositionVariable)
230 Если (BuiltData->PositionVariableOffset == INDEX_NONE && BuiltData->PreviousPositionVariableOffset == INDEX_NONE)
232   Завершает вызов без значения
235 Записывает в BuiltData->ShapePrimitive значение ShapePrimitive
236 Записывает в BuiltData->CoordinateSpace значение CoordinateSpace
237 Записывает в BuiltData->ShapeRotation значение BuildContext.ConvertDistributionToRange(ShapeRotation, FRotator3f::ZeroRotator)
238 Записывает в BuiltData->ShapeScale значение BuildContext.ConvertDistributionToRange(ShapeScale, FVector3f::OneVector)
239 Записывает в BuiltData->TransformOffset значение BuildContext.AddDistribution(TransformOffset)
240 Записывает в BuiltData->TransformOffsetScale значение BuildContext.ConvertDistributionToRange(TransformOffsetScale, FVector3f::OneVector)
242 Выбор ветви — switch (ShapePrimitive)
244   Ветка ENSM_ShapePrimitive::Box
246     Объявляет — FModuleBuiltDataBox* BuiltDataBox = BuildContext.AllocateBuiltData<FModuleBuiltDataBox>();
247     Записывает в BuiltDataBox->bOnSurfaceOnly значение bBoxSurfaceOnly
248     Записывает в BuiltDataBox->Size значение BuildContext.ConvertDistributionToRange(BoxSize, FVector3f::ZeroVector)
249     Записывает в BuiltDataBox->SurfaceExpansionMode значение BoxSurfaceExpansion
250     Записывает в BuiltDataBox->SurfaceThickness значение BuildContext.ConvertDistributionToRange(BoxSurfaceThickness, 0.0f)
251     Выходит из ближайшего цикла или switch — break;
253   Ветка ENSM_ShapePrimitive::Cylinder
255     Объявляет — FModuleBuiltDataCylinder* BuiltDataCylinder = BuildContext.AllocateBuiltData<FModuleBuiltDataCylinder>();
256     Записывает в BuiltDataCylinder->Height значение BuildContext.ConvertDistributionToRange(CylinderHeight, 0.0f)
257     Записывает в BuiltDataCylinder->Radius значение BuildContext.ConvertDistributionToRange(CylinderRadius, 0.0f)
258     Записывает в BuiltDataCylinder->MidPoint значение BuildContext.ConvertDistributionToRange(CylinderHeightMidpoint, 0.0f)
260     Записывает в BuiltDataCylinder->bDoSurfaceOnly значение bCylinderSurfaceOnly
261     Записывает в BuiltDataCylinder->bDoSurfaceOnlyIncludeEndCaps значение bCylinderSurfaceOnlyIncludeEndCaps
262     Записывает в BuiltDataCylinder->SurfaceExpansionMode значение CylinderSurfaceExpansion
263     Записывает в BuiltDataCylinder->SurfaceThickness значение BuildContext.ConvertDistributionToRange(CylinderSurfaceThickness, 0.0f)
264     Выходит из ближайшего цикла или switch — break;
266   Ветка ENSM_ShapePrimitive::Plane
268     Объявляет — FModuleBuiltDataPlane* BuiltDataPlane = BuildContext.AllocateBuiltData<FModuleBuiltDataPlane>();
269     Записывает в BuiltDataPlane->bOnEdgesOnly значение bPlaneEdgesOnly
270     Записывает в BuiltDataPlane->Size значение BuildContext.ConvertDistributionToRange(PlaneSize, FVector2f::ZeroVector)
271     Записывает в BuiltDataPlane->EdgeExpansionMode значение PlaneEdgeExpansion
272     Записывает в BuiltDataPlane->EdgeThickness значение BuildContext.ConvertDistributionToRange(PlaneEdgeThickness, 0.0f)
273     Выходит из ближайшего цикла или switch — break;
275   Ветка ENSM_ShapePrimitive::Ring
277     Объявляет — FModuleBuiltDataRing* BuiltDataRing = BuildContext.AllocateBuiltData<FModuleBuiltDataRing>();
278     Записывает в BuiltDataRing->Radius значение BuildContext.ConvertDistributionToRange(RingRadius, 0.0f)
279     Записывает в BuiltDataRing->Coverage значение BuildContext.ConvertDistributionToRange(DiscCoverage, 0.0f)
280     Записывает в BuiltDataRing->Distribution значение BuildContext.ConvertDistributionToRange(RingUDistribution, 0.0f)
281     Выходит из ближайшего цикла или switch — break;
283   Ветка ENSM_ShapePrimitive::Sphere
285     Объявляет — FModuleBuiltDataSphere* BuiltDataSphere = BuildContext.AllocateBuiltData<FModuleBuiltDataSphere>();
286     Записывает в BuiltDataSphere->Radius значение BuildContext.ConvertDistributionToRange(SphereRadius, 0.0f)
287     Выходит из ближайшего цикла или switch — break;
289   Ветка default
290     Вызывает checkNoEntry()
291     Завершает вызов без значения
294 Вызывает BuildContext.AddParticleSimulationExecSimulate(&ParticleSimulate)
```

<a id="sym-376021"></a>

## UNiagaraStatelessModule_ShapeLocation::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ShapeLocation.cpp, строка 297 · function

```
void UNiagaraStatelessModule_ShapeLocation::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

AST · строки 297–300

```
299 Вызывает ShaderParametersBuilder.AddParameterNestedStruct<FParameters>()
```

<a id="sym-376022"></a>

## UNiagaraStatelessModule_ShapeLocation::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ShapeLocation.cpp, строка 302 · function

```
void UNiagaraStatelessModule_ShapeLocation::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

AST · строки 302–408

```
304 Объявляет — using namespace NSMShapeLocationPrivate;
306 Объявляет — FParameters* Parameters = SetShaderParameterContext.GetParameterNestedStruct<FParameters>();
307 Объявляет — const FModuleBuiltData* ModuleBuiltData = SetShaderParameterContext.ReadBuiltData<FModuleBuiltData>();
309 Объявляет — const FQuat4f ResolvedShapeRotation = SetShaderParameterContext.GetRendererParameterValue(ModuleBuiltData->ShapeRotation.ParameterOffset, ModuleBuiltData->ShapeRotation.Min.Quaternion());
310 Объявляет — const FQuat4f Rotation = SetShaderParameterContext.GetSpaceTransforms().TransformRotation(ModuleBuiltData->CoordinateSpace, ResolvedShapeRotation);
312 Объявляет — const FVector3f Scale = SetShaderParameterContext.ConvertRangeToValue(ModuleBuiltData->ShapeScale);
314 Записывает в Parameters->ShapeLocation_Mode значение FUintVector4::ZeroValue
315 Записывает в Parameters->ShapeLocation_Parameters0 значение FVector4f::Zero()
316 Записывает в Parameters->ShapeLocation_Parameters1 значение FVector4f::Zero()
317 Записывает в Parameters->ShapeLocation_Parameters2 значение FVector4f::Zero()
318 Записывает в Parameters->ShapeLocation_TransformOffset значение ModuleBuiltData->TransformOffset
319 Записывает в Parameters->ShapeLocation_TransformOffsetScale значение SetShaderParameterContext.ConvertRangeToValue(ModuleBuiltData->TransformOffsetScale)
321 Выбор ветви — switch (ModuleBuiltData->ShapePrimitive)
323   Ветка ENSM_ShapePrimitive::Box
325     Объявляет — const FModuleBuiltDataBox* BuiltDataBox = SetShaderParameterContext.ReadBuiltData<FModuleBuiltDataBox>();
326     Объявляет — const FVector3f Size = SetShaderParameterContext.ConvertRangeToValue(BuiltDataBox->Size) * Scale;
327     Объявляет — const float Thickness = SetShaderParameterContext.ConvertRangeToValue(BuiltDataBox->SurfaceThickness);
328     Объявляет — const TTuple<float, float> ThicknessParameters = CalculateThicknessParameters(BuiltDataBox->SurfaceExpansionMode, Thickness);
330     Записывает в Parameters->ShapeLocation_Mode.X значение 0
331     Записывает в Parameters->ShapeLocation_Mode.Y значение BuiltDataBox->bOnSurfaceOnly ? 1 : 0
332     Записывает в Parameters->ShapeLocation_Mode.Z значение 6
333     Записывает в Parameters->ShapeLocation_Parameters0 значение FVector4f(Size + ThicknessParameters.Key, 0.0f)
334     Записывает в Parameters->ShapeLocation_Parameters1 значение FVector4f(ThicknessParameters.Value, ThicknessParameters.Value, ThicknessParameters.Value, 0.0f)
335     Записывает в Parameters->ShapeLocation_Parameters2 значение FVector4f(Rotation.X, Rotation.Y, Rotation.Z, Rotation.W)
337     Выходит из ближайшего цикла или switch — break;
339   Ветка ENSM_ShapePrimitive::Cylinder
341     Объявляет — const FModuleBuiltDataCylinder* BuiltDataCylinder = SetShaderParameterContext.ReadBuiltData<FModuleBuiltDataCylinder>();
342     Объявляет — const float Height = SetShaderParameterContext.ConvertRangeToValue(BuiltDataCylinder->Height);
343     Объявляет — const float Radius = SetShaderParameterContext.ConvertRangeToValue(BuiltDataCylinder->Radius);
344     Объявляет — const float MidPoint = SetShaderParameterContext.ConvertRangeToValue(BuiltDataCylinder->MidPoint);
345     Объявляет — const float Thickness = SetShaderParameterContext.ConvertRangeToValue(BuiltDataCylinder->SurfaceThickness);
346     Объявляет — const TTuple<float, float> ThicknessParameters = CalculateCylinderThicknessParameters(BuiltDataCylinder->SurfaceExpansionMode, Thickness);
348     Записывает в Parameters->ShapeLocation_Mode.X значение 1
349     Записывает в Parameters->ShapeLocation_Mode.Y значение (BuiltDataCylinder->bDoSurfaceOnly ? 1 : 0) | (BuiltDataCylinder->bDoSurfaceOnlyIncludeEndCaps ? 2 : 0)
350     Записывает в reinterpret_cast<float&>(Parameters->ShapeLocation_Mode.Z) значение ThicknessParameters.Key
351     Записывает в reinterpret_cast<float&>(Parameters->ShapeLocation_Mode.W) значение ThicknessParameters.Value
353     Записывает в Parameters->ShapeLocation_Parameters0 значение FVector4f(Rotation.GetAxisX() * Scale.X, Height)
354     Записывает в Parameters->ShapeLocation_Parameters1 значение FVector4f(Rotation.GetAxisY() * Scale.Y, Height * -MidPoint)
355     Записывает в Parameters->ShapeLocation_Parameters2 значение FVector4f(Rotation.GetAxisZ() * Scale.Z, Radius)
356     Выходит из ближайшего цикла или switch — break;
358   Ветка ENSM_ShapePrimitive::Plane
360     Объявляет — const FModuleBuiltDataPlane* BuiltDataPlane = SetShaderParameterContext.ReadBuiltData<FModuleBuiltDataPlane>();
361     Объявляет — const FVector2f Size = SetShaderParameterContext.ConvertRangeToValue(BuiltDataPlane->Size) * FVector2f(Scale.X, Scale.Y);
362     Объявляет — const float Thickness = SetShaderParameterContext.ConvertRangeToValue(BuiltDataPlane->EdgeThickness);
363     Объявляет — const TTuple<float, float> ThicknessParameters = CalculateThicknessParameters(BuiltDataPlane->EdgeExpansionMode, Thickness);
365     Записывает в Parameters->ShapeLocation_Mode.X значение 0
366     Записывает в Parameters->ShapeLocation_Mode.Y значение BuiltDataPlane->bOnEdgesOnly ? 1 : 0
367     Записывает в Parameters->ShapeLocation_Mode.Z значение 4
368     Записывает в Parameters->ShapeLocation_Parameters0 значение FVector4f(Size.X + ThicknessParameters.Key, Size.Y + ThicknessParameters.Key, 0.0f, 0.0f)
369     Записывает в Parameters->ShapeLocation_Parameters1 значение FVector4f(ThicknessParameters.Value, ThicknessParameters.Value, 0.0f, 0.0f)
370     Записывает в Parameters->ShapeLocation_Parameters2 значение FVector4f(Rotation.X, Rotation.Y, Rotation.Z, Rotation.W)
371     Выходит из ближайшего цикла или switch — break;
373   Ветка ENSM_ShapePrimitive::Ring
375     Объявляет — const FModuleBuiltDataRing* BuiltDataRing = SetShaderParameterContext.ReadBuiltData<FModuleBuiltDataRing>();
376     Объявляет — const float Radius = SetShaderParameterContext.ConvertRangeToValue(BuiltDataRing->Radius);
377     Объявляет — const float Coverage = SetShaderParameterContext.ConvertRangeToValue(BuiltDataRing->Coverage);
378     Объявляет — const float Distribution = SetShaderParameterContext.ConvertRangeToValue(BuiltDataRing->Distribution);
380     Объявляет — const float DC = FMath::Clamp(1.0f - Coverage, 0.0f, 1.0f);
381     Объявляет — const float SDC = DC > 0.0f ? FMath::Sqrt(DC) : 0.0f;
383     Записывает в Parameters->ShapeLocation_Mode.X значение 2
384     Записывает в Parameters->ShapeLocation_Parameters0.X значение Radius * (1.0f - SDC)
385     Записывает в Parameters->ShapeLocation_Parameters0.Y значение Radius * SDC
386     Записывает в Parameters->ShapeLocation_Parameters0.Z значение -UE_TWO_PI * (1.0f - Distribution)
387     Записывает в Parameters->ShapeLocation_Parameters0.W значение 0.0f
388     Записывает в Parameters->ShapeLocation_Parameters1 значение FVector4f(Rotation.GetAxisX() * Scale.X)
389     Записывает в Parameters->ShapeLocation_Parameters2 значение FVector4f(Rotation.GetAxisY() * Scale.Y)
390     Выходит из ближайшего цикла или switch — break;
392   Ветка ENSM_ShapePrimitive::Sphere
394     Объявляет — const FModuleBuiltDataSphere* BuiltDataSphere = SetShaderParameterContext.ReadBuiltData<FModuleBuiltDataSphere>();
395     Объявляет — float SphereScale = 0.0f;
396     Объявляет — float SphereBias = 0.0f;
397     Вызывает SetShaderParameterContext.ConvertRangeToScaleBias(BuiltDataSphere->Radius, SphereScale, SphereBias)
399     Записывает в Parameters->ShapeLocation_Mode.X значение 3
400     Записывает в Parameters->ShapeLocation_Parameters0 значение FVector4f(Rotation.GetAxisX() * Scale.X, SphereScale)
401     Записывает в Parameters->ShapeLocation_Parameters1 значение FVector4f(Rotation.GetAxisY() * Scale.Y, SphereBias)
402     Записывает в Parameters->ShapeLocation_Parameters2 значение FVector4f(Rotation.GetAxisZ() * Scale.Z, 0.0f)
403     Выходит из ближайшего цикла или switch — break;
405   Ветка default
406     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-376023"></a>

## UNiagaraStatelessModule_ShapeLocation::DrawDebug

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ShapeLocation.cpp, строка 411 · function

```
void UNiagaraStatelessModule_ShapeLocation::DrawDebug(const FNiagaraStatelessDrawDebugContext & DrawDebugContext) const
```

AST · строки 411–472

```
413 Если (ShapeRotation.IsBinding() || ShapeScale.IsBinding())
415   Завершает вызов без значения
418 Объявляет — const FQuat4f ResolvedRotation = ShapeRotation.CalculateRange().Min.Quaternion();
419 Объявляет — const FVector DrawPosition = DrawDebugContext.TransformPosition(FVector3f::ZeroVector);
420 Объявляет — const FQuat DrawRotation = DrawDebugContext.TransformRotation(CoordinateSpace, ResolvedRotation);
421 Объявляет — const FVector DrawScale = FVector(ShapeScale.CalculateRange().Min);
423 Выбор ветви — switch (ShapePrimitive)
425   Ветка ENSM_ShapePrimitive::Box
427     Если (BoxSize.IsBinding() == false)
429       Вызывает DrawDebugContext.DrawBox(DrawPosition, DrawRotation, FVector(BoxSize.Min * 0.5f) * DrawScale)
431     Выходит из ближайшего цикла или switch — break;
433   Ветка ENSM_ShapePrimitive::Plane
435     Если (PlaneSize.IsBinding() == false)
437       Вызывает DrawDebugContext.DrawBox(DrawPosition, DrawRotation, FVector(PlaneSize.Min.X * 0.5f, PlaneSize.Min.Y * 0.5f, 0.0f) * DrawScale)
439     Выходит из ближайшего цикла или switch — break;
441   Ветка ENSM_ShapePrimitive::Cylinder
443     Если (CylinderHeight.IsBinding() == false && CylinderRadius.IsBinding() == false && CylinderHeightMidpoint.IsBinding() == false)
445       Вызывает DrawDebugContext.DrawCylinder(DrawPosition, DrawRotation, DrawScale, CylinderHeight.Min, CylinderRadius.Min, CylinderHeightMidpoint.Min)
447     Выходит из ближайшего цикла или switch — break;
449   Ветка ENSM_ShapePrimitive::Ring
451     Если (RingRadius.IsBinding() == false && DiscCoverage.IsBinding() == false && RingUDistribution.IsBinding() == false)
453       Объявляет — const float DC = FMath::Clamp(1.0f - DiscCoverage.Min, 0.0f, 1.0f);
454       Объявляет — const float SDC = DC > 0.0f ? FMath::Sqrt(DC) : 0.0f;
455       Вызывает DrawDebugContext.DrawRing(DrawPosition, DrawRotation, DrawScale, RingRadius.Min * SDC, RingRadius.Min, RingUDistribution.Min)
457     Выходит из ближайшего цикла или switch — break;
459   Ветка ENSM_ShapePrimitive::Sphere
461     Если (SphereRadius.IsBinding() == false)
463       Вызывает DrawDebugContext.DrawSphere(DrawPosition, DrawRotation, DrawScale, SphereRadius.Min)
464       Если (SphereRadius.IsRange())
466         Вызывает DrawDebugContext.DrawSphere(DrawPosition, DrawRotation, DrawScale, SphereRadius.Max)
469     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-376024"></a>

## UNiagaraStatelessModule_ShapeLocation::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ShapeLocation.cpp, строка 476 · function

```
const TCHAR * UNiagaraStatelessModule_ShapeLocation::GetShaderTemplatePath() const
```

Возвращает результат TEXT с аргументами "/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ShapeLocation.ush". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 476–479

```
478 Возвращает TEXT("/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ShapeLocation.ush")
```

<a id="sym-376025"></a>

## UNiagaraStatelessModule_ShapeLocation::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ShapeLocation.cpp, строка 481 · function

```
void UNiagaraStatelessModule_ShapeLocation::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

AST · строки 481–486

```
483 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
484 Вызывает OutVariables.AddUnique(StatelessGlobals.PositionVariable)
485 Вызывает OutVariables.AddUnique(StatelessGlobals.PreviousPositionVariable)
```

<a id="sym-376026"></a>

## UNiagaraStatelessModule_ShapeLocation::PostLoad

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_ShapeLocation.cpp, строка 488 · function

```
void UNiagaraStatelessModule_ShapeLocation::PostLoad()
```

AST · строки 488–496

```
490 Вызывает Super::PostLoad()
492 Если (!FMath::IsNearlyEqual(SphereMin_DEPRECATED, 0.0f) || !FMath::IsNearlyEqual(SphereMax_DEPRECATED, 100.0f))
494   Записывает в SphereRadius значение FNiagaraDistributionRangeFloat(SphereMin_DEPRECATED, SphereMax_DEPRECATED)
```

<a id="sym-376027"></a>

## NiagaraStatelessModuleSolveVelocitiesAndForcesPrivate::IntegratePosition

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_SolveVelocitiesAndForces.cpp, строка 39 · function

```
FVector3f NiagaraStatelessModuleSolveVelocitiesAndForcesPrivate::IntegratePosition(float Age,float Drag,const FVector3f & Velocity,const FVector3f & Wind,const FVector3f & Acceleration)
```

AST · строки 39–51

```
41 Если (Drag > 0.0001f)
43   Объявляет — const FVector3f TerminalVelocity = Acceleration / Drag + Wind;
44   Объявляет — const FVector3f IntVelocity = Velocity - TerminalVelocity;
45   Объявляет — const float LambdaAge = (1.0f - FMath::Exp(-(Age * Drag))) / Drag;
46   Возвращает IntVelocity * LambdaAge + TerminalVelocity * Age
50 Возвращает Age * (Velocity + Wind) + 0.5f * Acceleration * Age * Age
```

<a id="sym-376028"></a>

## NiagaraStatelessModuleSolveVelocitiesAndForcesPrivate::EvaluateNoise

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_SolveVelocitiesAndForces.cpp, строка 53 · function

```
void NiagaraStatelessModuleSolveVelocitiesAndForcesPrivate::EvaluateNoise(TConstArrayView<FVector3f> NoiseLUT,const UNiagaraStatelessModule_SolveVelocitiesAndForces::FParameters * Parameters,float Lifetime,float NormalizedAge,const FVector3f & NoiseFieldOffset,FVector3f & Position)
```

AST · строки 53–76

```
55 Объявляет — const FVector3f SamplePosition = (Position + NoiseFieldOffset) * Parameters->SolveVelocitiesAndForces_NoiseFrequency;
57 Объявляет — const float fRow = FVector3f::DotProduct(SamplePosition.GetAbs(), FVector3f(1.0f / 8.0f, 2.0f / 8.0f, 5.0f / 8.0f));
58 Объявляет — const uint32 RowA = uint32(FMath::FloorToInt(FMath::Abs(fRow))) & Parameters->SolveVelocitiesAndForces_NoiseLUTRowMask;
59 Объявляет — const uint32 RowB = (RowA + 1) & Parameters->SolveVelocitiesAndForces_NoiseLUTRowMask;
61 Объявляет — const float TotalDistance = Lifetime * Parameters->SolveVelocitiesAndForces_NoiseStrength;
62 Объявляет — const float EndColumn = FMath::Clamp(TotalDistance * Parameters->SolveVelocitiesAndForces_NoiseLUTNormalize, 1.0f, float(Parameters->SolveVelocitiesAndForces_NoiseLUTRowWidth - 1));
64 Объявляет — const float fColumn = NormalizedAge * EndColumn;
65 Объявляет — const uint32 iColumnA = FMath::Min(uint32(FMath::FloorToInt(fColumn)), Parameters->SolveVelocitiesAndForces_NoiseLUTRowWidth - 1);
66 Объявляет — const uint32 iColumnB = FMath::Min(iColumnA + 1, Parameters->SolveVelocitiesAndForces_NoiseLUTRowWidth - 1);
68 Объявляет — const FVector3f ValueA0 = NoiseLUT[(Parameters->SolveVelocitiesAndForces_NoiseLUTRowWidth * RowA) + iColumnA];
69 Объявляет — const FVector3f ValueA1 = NoiseLUT[(Parameters->SolveVelocitiesAndForces_NoiseLUTRowWidth * RowB) + iColumnA];
70 Объявляет — const FVector3f ValueB0 = NoiseLUT[(Parameters->SolveVelocitiesAndForces_NoiseLUTRowWidth * RowA) + iColumnB];
71 Объявляет — const FVector3f ValueB1 = NoiseLUT[(Parameters->SolveVelocitiesAndForces_NoiseLUTRowWidth * RowB) + iColumnB];
72 Объявляет — const FVector3f ValueA = FMath::Lerp(ValueA0, ValueA1, FMath::Fractional(fRow));
73 Объявляет — const FVector3f ValueB = FMath::Lerp(ValueB0, ValueB1, FMath::Fractional(fRow));
75 Обновляет Position операцией += с FMath::Lerp(ValueA, ValueB, FMath::Fractional(fColumn)) * TotalDistance / EndColumn
```

<a id="sym-376029"></a>

## NiagaraStatelessModuleSolveVelocitiesAndForcesPrivate::ParticleSimulate

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_SolveVelocitiesAndForces.cpp, строка 78 · function

```
void NiagaraStatelessModuleSolveVelocitiesAndForcesPrivate::ParticleSimulate(const NiagaraStateless::FParticleSimulationContext & ParticleSimulationContext)
```

AST · строки 78–158

```
80 Объявляет — const FModuleBuiltData* ModuleBuiltData = ParticleSimulationContext.ReadBuiltData<FModuleBuiltData>();
81 Объявляет — const UNiagaraStatelessModule_SolveVelocitiesAndForces::FParameters* Parameters = ParticleSimulationContext.ReadParameterNestedStruct<UNiagaraStatelessModule_SolveVelocitiesAndForces::FParameters>();
83 Объявляет — const float* LifetimeData = ParticleSimulationContext.GetParticleLifetime();
84 Объявляет — const float* AgeData = ParticleSimulationContext.GetParticleAge();
85 Объявляет — const float* PreviousAgeData = ParticleSimulationContext.GetParticlePreviousAge();
86 Объявляет — const float* NormalizedAgeData = ParticleSimulationContext.GetParticleNormalizedAge();
87 Объявляет — const float* PreviousNormalizedAgeData = ParticleSimulationContext.GetParticlePreviousNormalizedAge();
88 Объявляет — const int32* UniqueIDData = ParticleSimulationContext.GetParticleUniqueID();
89 Объявляет — const float InvDeltaTime = ParticleSimulationContext.GetInvDeltaTime();
91 Объявляет — TConstArrayView<FVector3f> NoiseLUT = NiagaraStateless::FNoiseLUT::GetGlobalLUT().GetCpuData();
93 Цикл — for (uint32 i = 0; i < ParticleSimulationContext.GetNumInstances(); ++i)
95   Объявляет — const float Mass = ParticleSimulationContext.RandomScaleBiasFloat(i, 0, Parameters->SolveVelocitiesAndForces_MassScale, Parameters->SolveVelocitiesAndForces_MassBias);
96   Объявляет — float Drag = ParticleSimulationContext.RandomScaleBiasFloat(i, 1, Parameters->SolveVelocitiesAndForces_DragScale, Parameters->SolveVelocitiesAndForces_DragBias);
97   Объявляет — FVector3f InitialVelocity = ParticleSimulationContext.RandomScaleBiasFloat(i, 2, Parameters->SolveVelocitiesAndForces_VelocityScale, Parameters->SolveVelocitiesAndForces_VelocityBias);
98   Объявляет — FVector3f Wind = ParticleSimulationContext.RandomScaleBiasFloat(i, 3, Parameters->SolveVelocitiesAndForces_WindScale, Parameters->SolveVelocitiesAndForces_WindBias);
100   Объявляет — const float MassFactor = 1 / (FMath::Max(Mass, UE_KINDA_SMALL_NUMBER));
101   Объявляет — FVector3f Acceleration = MassFactor * ParticleSimulationContext.RandomScaleBiasFloat(i, 4, Parameters->SolveVelocitiesAndForces_AccelerationScale, Parameters->SolveVelocitiesAndForces_AccelerationBias);
102   Обновляет Acceleration операцией += с ParticleSimulationContext.RandomScaleBiasFloat(i, 41, Parameters->SolveVelocitiesAndForces_GravityScale, Parameters->SolveVelocitiesAndForces_GravityBias)
104   Объявляет — FVector3f Position = ParticleSimulationContext.ReadParticleVariable(ModuleBuiltData->PositionVariableOffset, i, FVector3f::ZeroVector);
105   Объявляет — FVector3f PreviousPosition = ParticleSimulationContext.ReadParticleVariable(ModuleBuiltData->PreviousPositionVariableOffset, i, Position);
107   Если (Parameters->SolveVelocitiesAndForces_ConeVelocityEnabled != 0)
109     Объявляет — const float ConeAngle = ParticleSimulationContext.RandomScaleBiasFloat(i, 5, Parameters->SolveVelocitiesAndForces_ConeAngleScale, Parameters->SolveVelocitiesAndForces_ConeAngleBias);
110     Объявляет — const float ConeRotation = ParticleSimulationContext.RandomFloat(i, 6) * UE_TWO_PI;
111     Объявляет — const FVector2f scAng = FVector2f(FMath::Sin(ConeAngle), FMath::Cos(ConeAngle));
112     Объявляет — const FVector2f scRot = FVector2f(FMath::Sin(ConeRotation), FMath::Cos(ConeRotation));
113     Объявляет — const FVector3f Direction = FVector3f(scRot.X * scAng.X, scRot.Y * scAng.X, scAng.Y);
115     Объявляет — float VelocityScale = ParticleSimulationContext.RandomScaleBiasFloat(i, 7, Parameters->SolveVelocitiesAndForces_ConeVelocityScale, Parameters->SolveVelocitiesAndForces_ConeVelocityBias);
116     Если (Parameters->SolveVelocitiesAndForces_ConeVelocityFalloff > 0.0f)
118       Объявляет — const float pf = FMath::Pow(FMath::Clamp(scAng.Y, 0.0f, 1.0f), Parameters->SolveVelocitiesAndForces_ConeVelocityFalloff * 10.0f);
119       Обновляет VelocityScale операцией *= с FMath::Lerp(1.0f, pf, Parameters->SolveVelocitiesAndForces_ConeVelocityFalloff)
122     Обновляет InitialVelocity операцией += с Parameters->SolveVelocitiesAndForces_ConeQuat.RotateVector(Direction) * VelocityScale
125   Если (Parameters->SolveVelocitiesAndForces_PointVelocityEnabled != 0)
127     Объявляет — const FVector3f FallbackDir = ParticleSimulationContext.RandomUnitFloat3(i, 8);
128     Объявляет — const FVector3f Delta = Position - Parameters->SolveVelocitiesAndForces_PointOrigin;
129     Объявляет — const FVector3f Direction = ParticleSimulationContext.SafeNormalize(Delta, FallbackDir);
130     Объявляет — const float VelocityScale = ParticleSimulationContext.RandomScaleBiasFloat(i, 9, Parameters->SolveVelocitiesAndForces_PointVelocityScale, Parameters->SolveVelocitiesAndForces_PointVelocityBias);
132     Обновляет InitialVelocity операцией += с Direction * VelocityScale
135   Если (Parameters->SolveVelocitiesAndForces_NoiseEnabled != 0)
137     Объявляет — const FVector3f NoiseFieldOffset = ParticleSimulationContext.RandomScaleBiasFloat(i, 10, Parameters->SolveVelocitiesAndForces_NoiseFieldOffsetScale, Parameters->SolveVelocitiesAndForces_NoiseFieldOffsetBias);
138     Вызывает EvaluateNoise(NoiseLUT, Parameters, LifetimeData[i], NormalizedAgeData[i], NoiseFieldOffset, Position)
139     Вызывает EvaluateNoise(NoiseLUT, Parameters, LifetimeData[i], PreviousNormalizedAgeData[i], NoiseFieldOffset, PreviousPosition)
144   Обновляет InitialVelocity операцией *= с Parameters->SolveVelocitiesAndForces_OwnerVelocityScale
145   Обновляет Wind операцией *= с Parameters->SolveVelocitiesAndForces_OwnerAccelerationScale
146   Обновляет Acceleration операцией *= с Parameters->SolveVelocitiesAndForces_OwnerAccelerationScale
148   Обновляет Position операцией += с IntegratePosition(FMath::Max(AgeData[i], UE_KINDA_SMALL_NUMBER), Drag, InitialVelocity, Wind, Acceleration)
149   Обновляет PreviousPosition операцией += с IntegratePosition(PreviousAgeData[i], Drag, InitialVelocity, Wind, Acceleration)
151   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->PositionVariableOffset, i, Position)
152   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->PreviousPositionVariableOffset, i, PreviousPosition)
154   Объявляет — const FVector3f Velocity = (Position - PreviousPosition) * InvDeltaTime;
155   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->VelocityVariableOffset, i, Velocity)
156   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->PreviousVelocityVariableOffset, i, Velocity)
```

<a id="sym-376030"></a>

## UNiagaraStatelessModule_SolveVelocitiesAndForces::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_SolveVelocitiesAndForces.cpp, строка 161 · function

```
void UNiagaraStatelessModule_SolveVelocitiesAndForces::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 161–186

```
163 Объявляет — using namespace NiagaraStatelessModuleSolveVelocitiesAndForcesPrivate;
165 Объявляет — NiagaraStateless::FPhysicsBuildData& PhysicsBuildData = BuildContext.GetTransientBuildData<NiagaraStateless::FPhysicsBuildData>();
167 Объявляет — FModuleBuiltData* BuiltData = BuildContext.AllocateBuiltData<FModuleBuiltData>();
168 Записывает в BuiltData->PhysicsData значение PhysicsBuildData
170 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
171 Записывает в BuiltData->PositionVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.PositionVariable)
172 Записывает в BuiltData->VelocityVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.VelocityVariable)
173 Записывает в BuiltData->PreviousPositionVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.PreviousPositionVariable)
174 Записывает в BuiltData->PreviousVelocityVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.PreviousVelocityVariable)
176 Объявляет — const bool bAttributesUsed = BuiltData->PositionVariableOffset != INDEX_NONE || BuiltData->VelocityVariableOffset != INDEX_NONE || BuiltData->PreviousPositionVariableOffset != INDEX_NONE || BuiltData->PreviousVelocityVariableOffset != INDEX_NONE;
182 Если (bAttributesUsed)
184   Вызывает BuildContext.AddParticleSimulationExecSimulate(&ParticleSimulate)
```

<a id="sym-376031"></a>

## UNiagaraStatelessModule_SolveVelocitiesAndForces::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_SolveVelocitiesAndForces.cpp, строка 188 · function

```
void UNiagaraStatelessModule_SolveVelocitiesAndForces::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

AST · строки 188–191

```
190 Вызывает ShaderParametersBuilder.AddParameterNestedStruct<FParameters>()
```

<a id="sym-376032"></a>

## UNiagaraStatelessModule_SolveVelocitiesAndForces::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_SolveVelocitiesAndForces.cpp, строка 193 · function

```
void UNiagaraStatelessModule_SolveVelocitiesAndForces::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

AST · строки 193–300

```
195 Объявляет — using namespace NiagaraStatelessModuleSolveVelocitiesAndForcesPrivate;
197 Объявляет — const FModuleBuiltData* ModuleBuiltData = SetShaderParameterContext.ReadBuiltData<FModuleBuiltData>();
198 Объявляет — const NiagaraStateless::FPhysicsBuildData& PhysicsData = ModuleBuiltData->PhysicsData;
200 Объявляет — const FNiagaraStatelessSpaceTransforms& SpaceTransforms = SetShaderParameterContext.GetSpaceTransforms();
202 Объявляет — FParameters* Parameters = SetShaderParameterContext.GetParameterNestedStruct<FParameters>();
203 Записывает в Parameters->SolveVelocitiesAndForces_OwnerAccelerationScale значение FVector3f::OneVector
205 Записывает в Parameters->SolveVelocitiesAndForces_OwnerVelocityScale значение FVector3f::OneVector
206 Если (const FNiagaraStatelessSystemScaleBuildData* SystemScaleBuildData = SetShaderParameterContext.ReadSharedBuiltData<FNiagaraStatelessSystemScaleBuildData>())
208   Если (SystemScaleBuildData->bScaleForces)
210     Объявляет — const FVector3f ComponentScale = SpaceTransforms.GetLocalToWorld().GetScale3D();
211     Объявляет — const FVector3f U = SystemScaleBuildData->bScaleForcesInverseScaling ? NiagaraStateless::FParticleSimulationContext::SafeRcpSqrt(SystemScaleBuildData->ScaleForcesScaleAmount) : SystemScaleBuildData->ScaleForcesScaleAmount;
212     Записывает в Parameters->SolveVelocitiesAndForces_OwnerAccelerationScale значение FMath::Lerp(FVector3f::OneVector, ComponentScale, U)
220   Если (SystemScaleBuildData->bScaleInitialVelocity)
222     Объявляет — const FVector3f ComponentScale = SpaceTransforms.GetLocalToWorld().GetScale3D();
223     Записывает в Parameters->SolveVelocitiesAndForces_OwnerVelocityScale значение FMath::Lerp(FVector3f::OneVector, ComponentScale, SystemScaleBuildData->ScaleInitialVelocityScaleAmount)
227 Вызывает SetShaderParameterContext.ConvertRangeToScaleBias(PhysicsData.MassRange, Parameters->SolveVelocitiesAndForces_MassScale, Parameters->SolveVelocitiesAndForces_MassBias)
228 Вызывает SetShaderParameterContext.ConvertRangeToScaleBias(PhysicsData.DragRange, Parameters->SolveVelocitiesAndForces_DragScale, Parameters->SolveVelocitiesAndForces_DragBias)
232 Вызывает SetShaderParameterContext.TransformVectorNoScaleRangeToScaleBias(PhysicsData.LinearVelocityRange, PhysicsData.LinearVelocityCoordinateSpace, Parameters->SolveVelocitiesAndForces_VelocityScale, Parameters->SolveVelocitiesAndForces_VelocityBias)
233 Объявляет — const float LinearVelocityScale = SetShaderParameterContext.ConvertRangeToValue(PhysicsData.LinearVelocityScale);
234 Обновляет Parameters->SolveVelocitiesAndForces_VelocityScale операцией *= с LinearVelocityScale
235 Обновляет Parameters->SolveVelocitiesAndForces_VelocityBias операцией *= с LinearVelocityScale
239 Вызывает SetShaderParameterContext.TransformVectorNoScaleRangeToScaleBias(PhysicsData.WindRange, PhysicsData.WindCoordinateSpace, Parameters->SolveVelocitiesAndForces_WindScale, Parameters->SolveVelocitiesAndForces_WindBias)
241 Объявляет — FVector3f AccelerationScale, AccelerationBias;
242 Объявляет — FVector3f GravityScale, GravityBias;
243 Вызывает SetShaderParameterContext.ConvertRangeToScaleBias(PhysicsData.AccelerationRange, AccelerationScale, AccelerationBias)
244 Вызывает SetShaderParameterContext.ConvertRangeToScaleBias(PhysicsData.GravityRange, GravityScale, GravityBias)
245 Записывает в Parameters->SolveVelocitiesAndForces_AccelerationScale значение SpaceTransforms.TransformVectorNoScale(PhysicsData.AccelerationCoordinateSpace, AccelerationScale)
246 Записывает в Parameters->SolveVelocitiesAndForces_AccelerationBias значение SpaceTransforms.TransformVectorNoScale(PhysicsData.AccelerationCoordinateSpace, AccelerationBias)
247 Записывает в Parameters->SolveVelocitiesAndForces_GravityScale значение SpaceTransforms.TransformVectorNoScale(ENiagaraCoordinateSpace::World, GravityScale)
248 Записывает в Parameters->SolveVelocitiesAndForces_GravityBias значение SpaceTransforms.TransformVectorNoScale(ENiagaraCoordinateSpace::World, GravityBias)
252 Записывает в Parameters->SolveVelocitiesAndForces_ConeVelocityEnabled значение PhysicsData.bConeVelocity ? 1 : 0
254 Объявляет — FQuat4f LocalConeQuat;
255 Если (PhysicsData.bUseConeConeRotator)
257   Записывает в LocalConeQuat значение SetShaderParameterContext.ConvertRangeToValue(PhysicsData.ConeRotator).Quaternion()
259 Иначе
261   Объявляет — const FVector3f ConeDirection = SetShaderParameterContext.ConvertRangeToValue(PhysicsData.ConeDirection);
262   Записывает в LocalConeQuat значение NiagaraStateless::DirectionToQuat(ConeDirection)
265 Записывает в Parameters->SolveVelocitiesAndForces_ConeQuat значение SpaceTransforms.TransformRotation(PhysicsData.ConeCoordinateSpace, LocalConeQuat)
266 Вызывает SetShaderParameterContext.ConvertRangeToScaleBias(PhysicsData.ConeVelocityRange, Parameters->SolveVelocitiesAndForces_ConeVelocityScale, Parameters->SolveVelocitiesAndForces_ConeVelocityBias)
267 Записывает в Parameters->SolveVelocitiesAndForces_ConeAngleScale значение (PhysicsData.ConeOuterAngle - PhysicsData.ConeInnerAngle) * (UE_PI / 360.0f)
268 Записывает в Parameters->SolveVelocitiesAndForces_ConeAngleBias значение PhysicsData.ConeInnerAngle * (UE_PI / 360.0f)
269 Записывает в Parameters->SolveVelocitiesAndForces_ConeVelocityFalloff значение PhysicsData.ConeVelocityFalloff
271 Объявляет — const float ConeVelocityScale = SetShaderParameterContext.ConvertRangeToValue(PhysicsData.ConeVelocityScale);
272 Обновляет Parameters->SolveVelocitiesAndForces_ConeVelocityScale операцией *= с ConeVelocityScale
273 Обновляет Parameters->SolveVelocitiesAndForces_ConeVelocityBias операцией *= с ConeVelocityScale
277 Записывает в Parameters->SolveVelocitiesAndForces_PointVelocityEnabled значение PhysicsData.bPointVelocity ? 1 : 0
279 Вызывает SetShaderParameterContext.ConvertRangeToScaleBias(PhysicsData.PointVelocityRange, Parameters->SolveVelocitiesAndForces_PointVelocityScale, Parameters->SolveVelocitiesAndForces_PointVelocityBias)
280 Записывает в Parameters->SolveVelocitiesAndForces_PointOrigin значение SpaceTransforms.TransformPosition(PhysicsData.PointCoordinateSpace, PhysicsData.PointOrigin)
282 Объявляет — const float PointVelocityScale = SetShaderParameterContext.ConvertRangeToValue(PhysicsData.PointVelocityScale);
283 Обновляет Parameters->SolveVelocitiesAndForces_PointVelocityScale операцией *= с PointVelocityScale
284 Обновляет Parameters->SolveVelocitiesAndForces_PointVelocityBias операцией *= с PointVelocityScale
288 Объявляет — const NiagaraStateless::FNoiseLUT& NoiseLUT = NiagaraStateless::FNoiseLUT::GetGlobalLUT();
289 Вызывает checkf(FMath::IsPowerOfTwo(NoiseLUT.GetNumRows()), TEXT("Noise LUT must be PoT"))
291 Записывает в Parameters->SolveVelocitiesAndForces_NoiseEnabled значение PhysicsData.bNoiseEnabled ? 1 : 0
292 Записывает в Parameters->SolveVelocitiesAndForces_NoiseStrength значение PhysicsData.NoiseStrength
293 Записывает в Parameters->SolveVelocitiesAndForces_NoiseFrequency значение PhysicsData.NoiseFrequency / GFrequencyNormalize
294 Вызывает SetShaderParameterContext.ConvertRangeToScaleBias(PhysicsData.NoiseFieldOffset, Parameters->SolveVelocitiesAndForces_NoiseFieldOffsetScale, Parameters->SolveVelocitiesAndForces_NoiseFieldOffsetBias)
295 Записывает в Parameters->SolveVelocitiesAndForces_NoiseLUTNormalize значение (PhysicsData.NoiseFrequency / GFrequencyNormalize) * GFrequencyLUTNormalize
296 Записывает в Parameters->SolveVelocitiesAndForces_NoiseLUTRowMask значение NoiseLUT.GetNumRows() - 1
297 Записывает в Parameters->SolveVelocitiesAndForces_NoiseLUTRowWidth значение NoiseLUT.GetRowWidth()
298 Записывает в Parameters->SolveVelocitiesAndForces_NoiseLUT значение NoiseLUT.GetGpuData()
```

<a id="sym-376033"></a>

## UNiagaraStatelessModule_SolveVelocitiesAndForces::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_SolveVelocitiesAndForces.cpp, строка 303 · function

```
const TCHAR * UNiagaraStatelessModule_SolveVelocitiesAndForces::GetShaderTemplatePath() const
```

Возвращает результат TEXT с аргументами "/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_SolveVelocitiesAndForces.ush". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–306

```
305 Возвращает TEXT("/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_SolveVelocitiesAndForces.ush")
```

<a id="sym-376034"></a>

## UNiagaraStatelessModule_SolveVelocitiesAndForces::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_SolveVelocitiesAndForces.cpp, строка 308 · function

```
void UNiagaraStatelessModule_SolveVelocitiesAndForces::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

AST · строки 308–315

```
310 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
311 Вызывает OutVariables.AddUnique(StatelessGlobals.PositionVariable)
312 Вызывает OutVariables.AddUnique(StatelessGlobals.VelocityVariable)
313 Вызывает OutVariables.AddUnique(StatelessGlobals.PreviousPositionVariable)
314 Вызывает OutVariables.AddUnique(StatelessGlobals.PreviousVelocityVariable)
```

<a id="sym-376035"></a>

## NSMSpriteFacingAndAlignmentPrivate::ParticleSimulate

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_SpriteFacingAndAlignment.cpp, строка 26 · function

```
void NSMSpriteFacingAndAlignmentPrivate::ParticleSimulate(const NiagaraStateless::FParticleSimulationContext & ParticleSimulationContext)
```

AST · строки 26–41

```
28 Объявляет — using namespace NiagaraStateless;
30 Объявляет — const FModuleBuiltData* ModuleBuiltData = ParticleSimulationContext.ReadBuiltData<FModuleBuiltData>();
31 Объявляет — const FParameters* Parameters = ParticleSimulationContext.ReadParameterNestedStruct<FParameters>();
33 Цикл — for (uint32 i = 0; i < ParticleSimulationContext.GetNumInstances(); ++i)
35   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->SpriteFacingVariableOffset, i, Parameters->SpriteFacingAndAlignment_SpriteFacing)
36   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->PreviousSpriteFacingVariableOffset, i, Parameters->SpriteFacingAndAlignment_SpriteFacing)
38   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->SpriteAlignmentVariable, i, Parameters->SpriteFacingAndAlignment_SpriteAlignment)
39   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->PreviousSpriteAlignmentVariable, i, Parameters->SpriteFacingAndAlignment_SpriteAlignment)
```

<a id="sym-376036"></a>

## UNiagaraStatelessModule_SpriteFacingAndAlignment::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_SpriteFacingAndAlignment.cpp, строка 44 · function

```
void UNiagaraStatelessModule_SpriteFacingAndAlignment::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 44–82

```
46 Объявляет — using namespace NSMSpriteFacingAndAlignmentPrivate;
48 Объявляет — FModuleBuiltData* BuiltData = BuildContext.AllocateBuiltData<FModuleBuiltData>();
49 Если (!IsModuleEnabled())
51   Завершает вызов без значения
54 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
55 Если (bSpriteFacingEnabled)
57   Записывает в BuiltData->SpriteFacingVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.SpriteFacingVariable)
58   Записывает в BuiltData->PreviousSpriteFacingVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.PreviousSpriteFacingVariable)
60 Если (bSpriteAlignmentEnabled)
62   Записывает в BuiltData->SpriteAlignmentVariable значение BuildContext.FindParticleVariableIndex(StatelessGlobals.SpriteAlignmentVariable)
63   Записывает в BuiltData->PreviousSpriteAlignmentVariable значение BuildContext.FindParticleVariableIndex(StatelessGlobals.PreviousSpriteAlignmentVariable)
66 Если ((BuiltData->SpriteFacingVariableOffset == INDEX_NONE) && (BuiltData->PreviousSpriteFacingVariableOffset == INDEX_NONE) && (BuiltData->SpriteAlignmentVariable == INDEX_NONE) && (BuiltData->PreviousSpriteAlignmentVariable == INDEX_NONE))
69   Завершает вызов без значения
72 Если (bSpriteFacingEnabled)
74   Записывает в BuiltData->SpriteFacing значение BuildContext.ConvertDistributionToRange(SpriteFacing, FVector3f::ZeroVector)
76 Если (bSpriteAlignmentEnabled)
78   Записывает в BuiltData->SpriteAlignment значение BuildContext.ConvertDistributionToRange(SpriteAlignment, FVector3f::ZeroVector)
81 Вызывает BuildContext.AddParticleSimulationExecSimulate(&ParticleSimulate)
```

<a id="sym-376037"></a>

## UNiagaraStatelessModule_SpriteFacingAndAlignment::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_SpriteFacingAndAlignment.cpp, строка 84 · function

```
void UNiagaraStatelessModule_SpriteFacingAndAlignment::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

AST · строки 84–89

```
86 Объявляет — using namespace NSMSpriteFacingAndAlignmentPrivate;
88 Вызывает ShaderParametersBuilder.AddParameterNestedStruct<FParameters>()
```

<a id="sym-376038"></a>

## UNiagaraStatelessModule_SpriteFacingAndAlignment::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_SpriteFacingAndAlignment.cpp, строка 91 · function

```
void UNiagaraStatelessModule_SpriteFacingAndAlignment::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

AST · строки 91–100

```
93 Объявляет — using namespace NSMSpriteFacingAndAlignmentPrivate;
95 Объявляет — FParameters* Parameters = SetShaderParameterContext.GetParameterNestedStruct<FParameters>();
96 Объявляет — const FModuleBuiltData* ModuleBuiltData = SetShaderParameterContext.ReadBuiltData<FModuleBuiltData>();
98 Записывает в Parameters->SpriteFacingAndAlignment_SpriteFacing значение SetShaderParameterContext.ConvertRangeToValue(ModuleBuiltData->SpriteFacing)
99 Записывает в Parameters->SpriteFacingAndAlignment_SpriteAlignment значение SetShaderParameterContext.ConvertRangeToValue(ModuleBuiltData->SpriteAlignment)
```

<a id="sym-376039"></a>

## UNiagaraStatelessModule_SpriteFacingAndAlignment::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_SpriteFacingAndAlignment.cpp, строка 103 · function

```
const TCHAR * UNiagaraStatelessModule_SpriteFacingAndAlignment::GetShaderTemplatePath() const
```

Возвращает результат TEXT с аргументами "/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_SpriteFacingAndAlignment.ush". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает TEXT("/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_SpriteFacingAndAlignment.ush")
```

<a id="sym-376040"></a>

## UNiagaraStatelessModule_SpriteFacingAndAlignment::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_SpriteFacingAndAlignment.cpp, строка 108 · function

```
void UNiagaraStatelessModule_SpriteFacingAndAlignment::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

AST · строки 108–123

```
110 Объявляет — using namespace NSMSpriteFacingAndAlignmentPrivate;
112 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
113 Если (bSpriteFacingEnabled || Filter == EVariableFilter::None)
115   Вызывает OutVariables.AddUnique(StatelessGlobals.SpriteFacingVariable)
116   Вызывает OutVariables.AddUnique(StatelessGlobals.PreviousSpriteFacingVariable)
118 Если (bSpriteAlignmentEnabled || Filter == EVariableFilter::None)
120   Вызывает OutVariables.AddUnique(StatelessGlobals.SpriteAlignmentVariable)
121   Вызывает OutVariables.AddUnique(StatelessGlobals.PreviousSpriteAlignmentVariable)
```

<a id="sym-376041"></a>

## NSMSpriteRotationRatePrivate::ParticleSimulate

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_SpriteRotationRate.cpp, строка 23 · function

```
void NSMSpriteRotationRatePrivate::ParticleSimulate(const NiagaraStateless::FParticleSimulationContext & ParticleSimulationContext)
```

AST · строки 23–49

```
25 Объявляет — using namespace NiagaraStateless;
27 Объявляет — const FModuleBuiltData* ModuleBuiltData = ParticleSimulationContext.ReadBuiltData<FModuleBuiltData>();
28 Объявляет — const FParameters* ShaderParameters = ParticleSimulationContext.ReadParameterNestedStruct<FParameters>();
30 Объявляет — const float* LifetimeData = ParticleSimulationContext.GetParticleLifetime();
31 Объявляет — const float* AgeData = ParticleSimulationContext.GetParticleNormalizedAge();
32 Объявляет — const float* PreviousAgeData = ParticleSimulationContext.GetParticlePreviousNormalizedAge();
34 Цикл — for (uint32 i = 0; i < ParticleSimulationContext.GetNumInstances(); ++i)
36   Объявляет — const float RotationRate = ParticleSimulationContext.RandomScaleBiasFloat(i, 0, ShaderParameters->SpriteRotationRate_Scale, ShaderParameters->SpriteRotationRate_Bias);
37   Объявляет — const float MultiplyRate = ParticleSimulationContext.SampleCurve<float>(ShaderParameters->SpriteRotationRate_RateScaleParameters, AgeData[i]);
38   Объявляет — const float PreviousMultiplyRate = ParticleSimulationContext.SampleCurve<float>(ShaderParameters->SpriteRotationRate_RateScaleParameters, PreviousAgeData[i]);
40   Объявляет — float SpriteRotation = ParticleSimulationContext.ReadParticleVariable(ModuleBuiltData->SpriteRotationVariableOffset, i, 0.0f);
41   Объявляет — float PreviousSpriteRotation = ParticleSimulationContext.ReadParticleVariable(ModuleBuiltData->PreviousSpriteRotationVariableOffset, i, 0.0f);
43   Обновляет SpriteRotation операцией += с LifetimeData[i] * RotationRate * MultiplyRate
44   Обновляет PreviousSpriteRotation операцией += с LifetimeData[i] * RotationRate * PreviousMultiplyRate
46   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->SpriteRotationVariableOffset, i, SpriteRotation)
47   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->PreviousSpriteRotationVariableOffset, i, PreviousSpriteRotation)
```

<a id="sym-376042"></a>

## UNiagaraStatelessModule_SpriteRotationRate::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_SpriteRotationRate.cpp, строка 52 · function

```
void UNiagaraStatelessModule_SpriteRotationRate::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 52–83

```
54 Объявляет — using namespace NSMSpriteRotationRatePrivate;
56 Объявляет — FModuleBuiltData* BuiltData = BuildContext.AllocateBuiltData<FModuleBuiltData>();
57 Если (!IsModuleEnabled())
59   Завершает вызов без значения
62 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
63 Записывает в BuiltData->SpriteRotationVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.SpriteRotationVariable)
64 Записывает в BuiltData->PreviousSpriteRotationVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.PreviousSpriteRotationVariable)
66 Если (BuiltData->SpriteRotationVariableOffset == INDEX_NONE && BuiltData->PreviousSpriteRotationVariableOffset == INDEX_NONE)
68   Завершает вызов без значения
71 Записывает в BuiltData->ModuleEnabled значение true
72 Записывает в BuiltData->RotationRange значение BuildContext.ConvertDistributionToRange(RotationRateDistribution, 0.0f)
73 Если (bUseRateScale)
75   Записывает в BuiltData->RateScaleParameters значение BuildContext.AddDistributionAsCurve(RateScaleDistribution, 1.0f)
77 Иначе
79   Записывает в BuiltData->RateScaleParameters значение BuildContext.AddDistributionAsCurve(FNiagaraDistributionCurveFloat(ENiagaraDistributionCurveLUTMode::Accumulate), 1.0f)
82 Вызывает BuildContext.AddParticleSimulationExecSimulate(&ParticleSimulate)
```

<a id="sym-376043"></a>

## UNiagaraStatelessModule_SpriteRotationRate::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_SpriteRotationRate.cpp, строка 85 · function

```
void UNiagaraStatelessModule_SpriteRotationRate::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

AST · строки 85–90

```
87 Объявляет — using namespace NSMSpriteRotationRatePrivate;
89 Вызывает ShaderParametersBuilder.AddParameterNestedStruct<FParameters>()
```

<a id="sym-376044"></a>

## UNiagaraStatelessModule_SpriteRotationRate::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_SpriteRotationRate.cpp, строка 92 · function

```
void UNiagaraStatelessModule_SpriteRotationRate::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

AST · строки 92–102

```
94 Объявляет — using namespace NSMSpriteRotationRatePrivate;
96 Объявляет — FParameters* Parameters = SetShaderParameterContext.GetParameterNestedStruct<FParameters>();
97 Объявляет — const FModuleBuiltData* ModuleBuiltData = SetShaderParameterContext.ReadBuiltData<FModuleBuiltData>();
99 Записывает в Parameters->SpriteRotationRate_Enabled значение ModuleBuiltData->ModuleEnabled
100 Вызывает SetShaderParameterContext.ConvertRangeToScaleBias(ModuleBuiltData->RotationRange, Parameters->SpriteRotationRate_Scale, Parameters->SpriteRotationRate_Bias)
101 Записывает в Parameters->SpriteRotationRate_RateScaleParameters значение ModuleBuiltData->RateScaleParameters
```

<a id="sym-376045"></a>

## UNiagaraStatelessModule_SpriteRotationRate::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_SpriteRotationRate.cpp, строка 105 · function

```
const TCHAR * UNiagaraStatelessModule_SpriteRotationRate::GetShaderTemplatePath() const
```

Возвращает результат TEXT с аргументами "/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_SpriteRotationRate.ush". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает TEXT("/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_SpriteRotationRate.ush")
```

<a id="sym-376046"></a>

## UNiagaraStatelessModule_SpriteRotationRate::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_SpriteRotationRate.cpp, строка 110 · function

```
void UNiagaraStatelessModule_SpriteRotationRate::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

AST · строки 110–117

```
112 Объявляет — using namespace NSMSpriteRotationRatePrivate;
114 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
115 Вызывает OutVariables.AddUnique(StatelessGlobals.SpriteRotationVariable)
116 Вызывает OutVariables.AddUnique(StatelessGlobals.PreviousSpriteRotationVariable)
```

<a id="sym-376047"></a>

## NSMSubUVAnimationPrivate::ParticleSimulate

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_SubUVAnimation.cpp, строка 30 · function

```
void NSMSubUVAnimationPrivate::ParticleSimulate(const NiagaraStateless::FParticleSimulationContext & ParticleSimulationContext)
```

AST · строки 30–62

```
32 Объявляет — using namespace NiagaraStateless;
34 Объявляет — const FModuleBuiltData* ModuleBuiltData = ParticleSimulationContext.ReadBuiltData<FModuleBuiltData>();
35 Объявляет — const FParameters* ShaderParameters = ParticleSimulationContext.ReadParameterNestedStruct<FParameters>();
37 Объявляет — const float* ParticleAges = ParticleSimulationContext.GetParticleAge();
38 Объявляет — const float* ParticleNormalizedAges = ParticleSimulationContext.GetParticleNormalizedAge();
40 Цикл — for (uint32 i = 0; i < ParticleSimulationContext.GetNumInstances(); ++i)
42   Объявляет — const float Particle_Age = ParticleAges[i];
43   Объявляет — const float Particle_NormalizedAge = ParticleNormalizedAges[i];
45   Объявляет — const uint32 SeedOffset = uint32(Particle_Age * ShaderParameters->SubUVAnimation_InitialFrameRateChange);
46   Объявляет — float Frame = ParticleSimulationContext.RandomFloat(i, SeedOffset) * ShaderParameters->SubUVAnimation_InitialFrameScale + ShaderParameters->SubUVAnimation_InitialFrameBias;
48   Если (ShaderParameters->SubUVAnimation_Mode == 1)
50     Объявляет — const float Interp = Particle_Age * ShaderParameters->SubUVAnimation_RateScale;
51     Записывает в Frame значение FMath::Fractional(Frame + ShaderParameters->SubUVAnimation_AnimFrameStart + (Interp * ShaderParameters->SubUVAnimation_AnimFrameRange))
53   Иначе
53     Если (ShaderParameters->SubUVAnimation_Mode == 2)
55       Объявляет — const float Interp = Particle_NormalizedAge * ShaderParameters->SubUVAnimation_RateScale;
56       Записывает в Frame значение FMath::Clamp(Frame + ShaderParameters->SubUVAnimation_AnimFrameStart + (Interp * ShaderParameters->SubUVAnimation_AnimFrameRange), 0.0f, 1.0f)
58   Объявляет — const float SubImageIndex = Frame * ShaderParameters->SubUVAnimation_NumFrames;
60   Вызывает ParticleSimulationContext.WriteParticleVariable(ModuleBuiltData->SubImageIndexVariableOffset, i, SubImageIndex)
```

<a id="sym-376048"></a>

## UNiagaraStatelessModule_SubUVAnimation::BuildEmitterData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_SubUVAnimation.cpp, строка 65 · function

```
void UNiagaraStatelessModule_SubUVAnimation::BuildEmitterData(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 65–118

```
67 Объявляет — using namespace NSMSubUVAnimationPrivate;
69 Объявляет — FModuleBuiltData* BuiltData = BuildContext.AllocateBuiltData<FModuleBuiltData>();
70 Если (!IsModuleEnabled())
72   Завершает вызов без значения
75 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
76 Записывает в BuiltData->SubImageIndexVariableOffset значение BuildContext.FindParticleVariableIndex(StatelessGlobals.SubImageIndexVariable)
77 Если (BuiltData->SubImageIndexVariableOffset == INDEX_NONE)
79   Завершает вызов без значения
82 Если (NumFrames <= 1)
84   Завершает вызов без значения
87 Объявляет — const int32 NumFramesMinusOne = NumFrames - 1;
88 Объявляет — const int32 FrameRangeStart = bStartFrameRangeOverride_Enabled ? FMath::Clamp(StartFrameRangeOverride, 0, NumFramesMinusOne) : 0;
89 Объявляет — const int32 FrameRangeEnd = bEndFrameRangeOverride_Enabled ? FMath::Clamp(EndFrameRangeOverride, 0, NumFramesMinusOne) : NumFramesMinusOne;
91 Записывает в BuiltData->Mode значение int(AnimationMode)
92 Записывает в BuiltData->NumFrames значение float(NumFrames)
93 Выбор ветви — switch (AnimationMode)
95   Ветка ENSMSubUVAnimation_Mode::DirectSet
96     Записывает в BuiltData->InitialFrame значение BuildContext.ConvertDistributionToRange(FrameIndex, 0)
97     Выходит из ближайшего цикла или switch — break;
99   Ветка ENSMSubUVAnimation_Mode::InfiniteLoop
100     Записывает в BuiltData->AnimFrameStart значение FrameRangeStart
101     Записывает в BuiltData->AnimFrameRange значение FrameRangeEnd - FrameRangeStart
102     Записывает в BuiltData->RateScale значение LoopsPerSecond
103     Выходит из ближайшего цикла или switch — break;
105   Ветка ENSMSubUVAnimation_Mode::Linear
106     Записывает в BuiltData->AnimFrameStart значение FrameRangeStart
107     Записывает в BuiltData->AnimFrameRange значение FrameRangeEnd - FrameRangeStart
108     Записывает в BuiltData->RateScale значение 1.0f
109     Выходит из ближайшего цикла или switch — break;
111   Ветка ENSMSubUVAnimation_Mode::Random
112     Записывает в BuiltData->InitialFrame значение FNiagaraStatelessRangeInt(FrameRangeStart, FrameRangeEnd)
113     Записывает в BuiltData->InitialFrameRateChange значение RandomChangeInterval > 0.0f ? 1.0f / RandomChangeInterval : 0.0f
114     Выходит из ближайшего цикла или switch — break;
117 Вызывает BuildContext.AddParticleSimulationExecSimulate(&NSMSubUVAnimationPrivate::ParticleSimulate)
```

<a id="sym-376049"></a>

## UNiagaraStatelessModule_SubUVAnimation::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_SubUVAnimation.cpp, строка 120 · function

```
void UNiagaraStatelessModule_SubUVAnimation::BuildShaderParameters(FNiagaraStatelessShaderParametersBuilder & ShaderParametersBuilder) const
```

AST · строки 120–125

```
122 Объявляет — using namespace NSMSubUVAnimationPrivate;
124 Вызывает ShaderParametersBuilder.AddParameterNestedStruct<FParameters>()
```

<a id="sym-376050"></a>

## UNiagaraStatelessModule_SubUVAnimation::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_SubUVAnimation.cpp, строка 127 · function

```
void UNiagaraStatelessModule_SubUVAnimation::SetShaderParameters(const FNiagaraStatelessSetShaderParameterContext & SetShaderParameterContext) const
```

AST · строки 127–163

```
129 Объявляет — using namespace NSMSubUVAnimationPrivate;
131 Объявляет — FParameters* Parameters = SetShaderParameterContext.GetParameterNestedStruct<FParameters>();
132 Объявляет — const FModuleBuiltData* ModuleBuiltData = SetShaderParameterContext.ReadBuiltData<FModuleBuiltData>();
134 Если (ModuleBuiltData->NumFrames > 1)
137   Объявляет — const float fNumFrames = float(ModuleBuiltData->NumFrames);
139   Объявляет — int32 InitialFrameScale = 0;
140   Объявляет — int32 InitialFrameBias = 0;
141   Вызывает SetShaderParameterContext.ConvertRangeToScaleBias(ModuleBuiltData->InitialFrame, InitialFrameScale, InitialFrameBias)
143   Записывает в Parameters->SubUVAnimation_Mode значение ModuleBuiltData->Mode
144   Записывает в Parameters->SubUVAnimation_NumFrames значение fNumFrames
145   Записывает в Parameters->SubUVAnimation_InitialFrameScale значение float(InitialFrameScale) / fNumFrames
146   Записывает в Parameters->SubUVAnimation_InitialFrameBias значение float(InitialFrameBias) / fNumFrames
147   Записывает в Parameters->SubUVAnimation_InitialFrameRateChange значение ModuleBuiltData->InitialFrameRateChange
148   Записывает в Parameters->SubUVAnimation_AnimFrameStart значение ModuleBuiltData->AnimFrameStart / fNumFrames
149   Записывает в Parameters->SubUVAnimation_AnimFrameRange значение ModuleBuiltData->AnimFrameRange / fNumFrames
150   Записывает в Parameters->SubUVAnimation_RateScale значение ModuleBuiltData->RateScale
152 Иначе
154   Записывает в Parameters->SubUVAnimation_Mode значение 0
155   Записывает в Parameters->SubUVAnimation_NumFrames значение 0.0f
156   Записывает в Parameters->SubUVAnimation_InitialFrameScale значение 0.0f
157   Записывает в Parameters->SubUVAnimation_InitialFrameBias значение 0.0f
158   Записывает в Parameters->SubUVAnimation_InitialFrameRateChange значение 0.0f
159   Записывает в Parameters->SubUVAnimation_AnimFrameStart значение 0.0f
160   Записывает в Parameters->SubUVAnimation_AnimFrameRange значение 0.0f
161   Записывает в Parameters->SubUVAnimation_RateScale значение 0.0f
```

<a id="sym-376051"></a>

## UNiagaraStatelessModule_SubUVAnimation::GetShaderTemplatePath

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_SubUVAnimation.cpp, строка 167 · function

```
const TCHAR * UNiagaraStatelessModule_SubUVAnimation::GetShaderTemplatePath() const
```

Возвращает результат TEXT с аргументами "/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_SubUVAnimation.ush". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает TEXT("/Plugin/FX/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_SubUVAnimation.ush")
```

<a id="sym-376052"></a>

## UNiagaraStatelessModule_SubUVAnimation::GetOutputVariables

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/Modules/NiagaraStatelessModule_SubUVAnimation.cpp, строка 172 · function

```
void UNiagaraStatelessModule_SubUVAnimation::GetOutputVariables(TArray<FNiagaraVariableBase> & OutVariables,EVariableFilter Filter) const
```

AST · строки 172–176

```
174 Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
175 Вызывает OutVariables.AddUnique(StatelessGlobals.SubImageIndexVariable)
```

<a id="sym-376053"></a>

## FNiagaraStatelessSpaceTransforms::InitializeTransforms

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessCommon.cpp, строка 17 · function

```
void FNiagaraStatelessSpaceTransforms::InitializeTransforms(bool bIsLocalSpace,const FTransform3f & LocalToWorld)
```

AST · строки 17–33

```
19 Записывает в TransformRemap[int(ENiagaraCoordinateSpace::Local)][int(ENiagaraCoordinateSpace::Local)] значение INDEX_NONE
20 Записывает в TransformRemap[int(ENiagaraCoordinateSpace::Local)][int(ENiagaraCoordinateSpace::World)] значение LocalToWorldIndex
21 Записывает в TransformRemap[int(ENiagaraCoordinateSpace::Local)][int(ENiagaraCoordinateSpace::Simulation)] значение bIsLocalSpace ? INDEX_NONE : LocalToWorldIndex
23 Записывает в TransformRemap[int(ENiagaraCoordinateSpace::World)][int(ENiagaraCoordinateSpace::Local)] значение WorldToLocalIndex
24 Записывает в TransformRemap[int(ENiagaraCoordinateSpace::World)][int(ENiagaraCoordinateSpace::World)] значение INDEX_NONE
25 Записывает в TransformRemap[int(ENiagaraCoordinateSpace::World)][int(ENiagaraCoordinateSpace::Simulation)] значение bIsLocalSpace ? WorldToLocalIndex : INDEX_NONE
27 Записывает в TransformRemap[int(ENiagaraCoordinateSpace::Simulation)][int(ENiagaraCoordinateSpace::Local)] значение bIsLocalSpace ? INDEX_NONE : WorldToLocalIndex
28 Записывает в TransformRemap[int(ENiagaraCoordinateSpace::Simulation)][int(ENiagaraCoordinateSpace::World)] значение bIsLocalSpace ? LocalToWorldIndex : INDEX_NONE
29 Записывает в TransformRemap[int(ENiagaraCoordinateSpace::Simulation)][int(ENiagaraCoordinateSpace::Simulation)] значение INDEX_NONE
31 Записывает в Transforms[LocalToWorldIndex] значение LocalToWorld
32 Записывает в Transforms[WorldToLocalIndex] значение LocalToWorld.Inverse()
```

<a id="sym-376054"></a>

## FNiagaraStatelessSpaceTransforms::UpdateTransforms

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessCommon.cpp, строка 35 · function

```
bool FNiagaraStatelessSpaceTransforms::UpdateTransforms(const FTransform3f & LocalToWorld)
```

AST · строки 35–44

```
37 Если (LocalToWorld.Equals(Transforms[0]))
39   Возвращает false
41 Записывает в Transforms[LocalToWorldIndex] значение LocalToWorld
42 Записывает в Transforms[WorldToLocalIndex] значение LocalToWorld.Inverse()
43 Возвращает true
```

<a id="sym-376055"></a>

## FNiagaraStatelessSpaceTransforms::GetTransform

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessCommon.cpp, строка 46 · function

```
const FTransform3f & FNiagaraStatelessSpaceTransforms::GetTransform(ENiagaraCoordinateSpace SourceSpace,ENiagaraCoordinateSpace DestinationSpace) const
```

Границы Ctags · строки 46–51

```
48 Вызывает check(int(SourceSpace) >= 0 && int(SourceSpace) < TransformRemapSize && int(DestinationSpace) >= 0 && int(DestinationSpace) < TransformRemapSize)
49 Объявляет — const int8 i = TransformRemap[int(SourceSpace)][int(DestinationSpace)];
50 Возвращает i == INDEX_NONE ? FTransform3f::Identity : Transforms[i]
```

<a id="sym-376056"></a>

## FNiagaraStatelessSpaceTransforms::TransformRotation

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessCommon.cpp, строка 53 · function

```
FQuat4f FNiagaraStatelessSpaceTransforms::TransformRotation(ENiagaraCoordinateSpace SourceSpace,ENiagaraCoordinateSpace DestinationSpace,FQuat4f Rotation) const
```

AST · строки 53–58

```
55 Вызывает check(int(SourceSpace) >= 0 && int(SourceSpace) < TransformRemapSize && int(DestinationSpace) >= 0 && int(DestinationSpace) < TransformRemapSize)
56 Объявляет — const int8 i = TransformRemap[int(SourceSpace)][int(DestinationSpace)];
57 Возвращает i == INDEX_NONE ? Rotation : Transforms[i].TransformRotation(Rotation)
```

<a id="sym-376057"></a>

## FNiagaraStatelessSpaceTransforms::TransformPosition

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessCommon.cpp, строка 60 · function

```
FVector3f FNiagaraStatelessSpaceTransforms::TransformPosition(ENiagaraCoordinateSpace SourceSpace,ENiagaraCoordinateSpace DestinationSpace,FVector3f Position) const
```

AST · строки 60–65

```
62 Вызывает check(int(SourceSpace) >= 0 && int(SourceSpace) < TransformRemapSize && int(DestinationSpace) >= 0 && int(DestinationSpace) < TransformRemapSize)
63 Объявляет — const int8 i = TransformRemap[int(SourceSpace)][int(DestinationSpace)];
64 Возвращает i == INDEX_NONE ? Position : Transforms[i].TransformPosition(Position)
```

<a id="sym-376058"></a>

## FNiagaraStatelessSpaceTransforms::TransformVector

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessCommon.cpp, строка 67 · function

```
FVector3f FNiagaraStatelessSpaceTransforms::TransformVector(ENiagaraCoordinateSpace SourceSpace,ENiagaraCoordinateSpace DestinationSpace,FVector3f Vector) const
```

AST · строки 67–72

```
69 Вызывает check(int(SourceSpace) >= 0 && int(SourceSpace) < TransformRemapSize && int(DestinationSpace) >= 0 && int(DestinationSpace) < TransformRemapSize)
70 Объявляет — const int8 i = TransformRemap[int(SourceSpace)][int(DestinationSpace)];
71 Возвращает i == INDEX_NONE ? Vector : Transforms[i].TransformVector(Vector)
```

<a id="sym-376059"></a>

## FNiagaraStatelessSpaceTransforms::TransformVectorNoScale

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessCommon.cpp, строка 74 · function

```
FVector3f FNiagaraStatelessSpaceTransforms::TransformVectorNoScale(ENiagaraCoordinateSpace SourceSpace,ENiagaraCoordinateSpace DestinationSpace,FVector3f Vector) const
```

AST · строки 74–79

```
76 Вызывает check(int(SourceSpace) >= 0 && int(SourceSpace) < TransformRemapSize && int(DestinationSpace) >= 0 && int(DestinationSpace) < TransformRemapSize)
77 Объявляет — const int8 i = TransformRemap[int(SourceSpace)][int(DestinationSpace)];
78 Возвращает i == INDEX_NONE ? Vector : Transforms[i].TransformVectorNoScale(Vector)
```

<a id="sym-376060"></a>

## NiagaraStatelessCommon::SetUpdateFeatureMask

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessCommon.cpp, строка 86 · function

```
void NiagaraStatelessCommon::SetUpdateFeatureMask(ENiagaraStatelessFeatureMask Mask,bool bEnabled)
```

AST · строки 86–98

```
88 Объявляет — ENiagaraStatelessFeatureMask NewMask = GUpdatedFeatureMask.Get(GGlobals.FeatureMask);
89 Если (bEnabled)
91   Вызывает EnumAddFlags(NewMask, Mask)
93 Иначе
95   Вызывает EnumRemoveFlags(NewMask, Mask)
97 Записывает в GUpdatedFeatureMask значение NewMask
```

<a id="sym-376061"></a>

## NiagaraStatelessCommon::Initialize

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessCommon.cpp, строка 115 · function

```
void NiagaraStatelessCommon::Initialize()
```

AST · строки 115–151

```
117 Записывает в GGlobals.CameraOffsetVariable значение FNiagaraVariableBase(FNiagaraTypeDefinition::GetFloatDef(), TEXT("CameraOffset"))
118 Записывает в GGlobals.ColorVariable значение FNiagaraVariableBase(FNiagaraTypeDefinition::GetColorDef(), TEXT("Color"))
119 Записывает в GGlobals.DynamicMaterialParameters0Variable значение FNiagaraVariableBase(FNiagaraTypeDefinition::GetVec4Def(), TEXT("DynamicMaterialParameter"))
120 Записывает в GGlobals.DynamicMaterialParameters1Variable значение FNiagaraVariableBase(FNiagaraTypeDefinition::GetVec4Def(), TEXT("DynamicMaterialParameter1"))
121 Записывает в GGlobals.DynamicMaterialParameters2Variable значение FNiagaraVariableBase(FNiagaraTypeDefinition::GetVec4Def(), TEXT("DynamicMaterialParameter2"))
122 Записывает в GGlobals.DynamicMaterialParameters3Variable значение FNiagaraVariableBase(FNiagaraTypeDefinition::GetVec4Def(), TEXT("DynamicMaterialParameter3"))
123 Записывает в GGlobals.MaterialRandomVariable значение FNiagaraVariableBase(FNiagaraTypeDefinition::GetFloatDef(), TEXT("MaterialRandom"))
124 Записывает в GGlobals.MeshIndexVariable значение FNiagaraVariableBase(FNiagaraTypeDefinition::GetIntDef(), TEXT("MeshIndex"))
125 Записывает в GGlobals.MeshOrientationVariable значение FNiagaraVariableBase(FNiagaraTypeDefinition::GetQuatDef(), TEXT("MeshOrientation"))
126 Записывает в GGlobals.PositionVariable значение FNiagaraVariableBase(FNiagaraTypeDefinition::GetPositionDef(), TEXT("Position"))
127 Записывает в GGlobals.RibbonWidthVariable значение FNiagaraVariableBase(FNiagaraTypeDefinition::GetFloatDef(), TEXT("RibbonWidth"))
128 Записывает в GGlobals.ScaleVariable значение FNiagaraVariableBase(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Scale"))
129 Записывает в GGlobals.SpriteAlignmentVariable значение FNiagaraVariableBase(FNiagaraTypeDefinition::GetVec3Def(), TEXT("SpriteAlignment"))
130 Записывает в GGlobals.SpriteFacingVariable значение FNiagaraVariableBase(FNiagaraTypeDefinition::GetVec3Def(), TEXT("SpriteFacing"))
131 Записывает в GGlobals.SpriteSizeVariable значение FNiagaraVariableBase(FNiagaraTypeDefinition::GetVec2Def(), TEXT("SpriteSize"))
132 Записывает в GGlobals.SpriteRotationVariable значение FNiagaraVariableBase(FNiagaraTypeDefinition::GetFloatDef(), TEXT("SpriteRotation"))
133 Записывает в GGlobals.SubImageIndexVariable значение FNiagaraVariableBase(FNiagaraTypeDefinition::GetFloatDef(), TEXT("SubImageIndex"))
134 Записывает в GGlobals.UniqueIDVariable значение FNiagaraVariableBase(FNiagaraTypeDefinition::GetIntDef(), TEXT("UniqueID"))
135 Записывает в GGlobals.VelocityVariable значение FNiagaraVariableBase(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Velocity"))
137 Записывает в GGlobals.PreviousCameraOffsetVariable значение FNiagaraVariableBase(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Previous.CameraOffset"))
140 Записывает в GGlobals.PreviousMeshOrientationVariable значение FNiagaraVariableBase(FNiagaraTypeDefinition::GetQuatDef(), TEXT("Previous.MeshOrientation"))
141 Записывает в GGlobals.PreviousPositionVariable значение FNiagaraVariableBase(FNiagaraTypeDefinition::GetPositionDef(), TEXT("Previous.Position"))
142 Записывает в GGlobals.PreviousRibbonWidthVariable значение FNiagaraVariableBase(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Previous.RibbonWidth"))
143 Записывает в GGlobals.PreviousScaleVariable значение FNiagaraVariableBase(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Previous.Scale"))
144 Записывает в GGlobals.PreviousSpriteAlignmentVariable значение FNiagaraVariableBase(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Previous.SpriteAlignment"))
145 Записывает в GGlobals.PreviousSpriteFacingVariable значение FNiagaraVariableBase(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Previous.SpriteFacing"))
146 Записывает в GGlobals.PreviousSpriteSizeVariable значение FNiagaraVariableBase(FNiagaraTypeDefinition::GetVec2Def(), TEXT("Previous.SpriteSize"))
147 Записывает в GGlobals.PreviousSpriteRotationVariable значение FNiagaraVariableBase(FNiagaraTypeDefinition::GetFloatDef(), TEXT("Previous.SpriteRotation"))
148 Записывает в GGlobals.PreviousVelocityVariable значение FNiagaraVariableBase(FNiagaraTypeDefinition::GetVec3Def(), TEXT("Previous.Velocity"))
150 Вызывает UNiagaraStatelessEmitterTemplate::InitCDOPropertiesAfterModuleStartup()
```

<a id="sym-376062"></a>

## NiagaraStatelessCommon::UpdateSettings

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessCommon.cpp, строка 153 · function

```
void NiagaraStatelessCommon::UpdateSettings()
```

AST · строки 153–173

```
155 Если (!GUpdatedFeatureMask.IsSet())
157   Завершает вызов без значения
160 Если (GUpdatedFeatureMask.GetValue() != GGlobals.FeatureMask)
162   Записывает в GGlobals.FeatureMask значение GUpdatedFeatureMask.GetValue()
164   Цикл — for (TObjectIterator<UNiagaraSystem> It; It; ++It)
166     Если (UNiagaraSystem* System = *It)
168       Вызывает System->UpdateScalability()
172 Вызывает GUpdatedFeatureMask.Reset()
```

<a id="sym-376063"></a>

## NiagaraStatelessCommon::ConvertParticleVariableToStateless

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessCommon.cpp, строка 175 · function

```
FNiagaraVariableBase NiagaraStatelessCommon::ConvertParticleVariableToStateless(const FNiagaraVariableBase & InVariable)
```

AST · строки 175–180

```
177 Объявляет — FNiagaraVariableBase Variable = InVariable;
178 Вызывает Variable.RemoveRootNamespace(FNiagaraConstants::ParticleAttributeNamespaceString)
179 Возвращает Variable
```

<a id="sym-376064"></a>

## FNiagaraStatelessGlobals::Get

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessCommon.cpp, строка 183 · function

```
const FNiagaraStatelessGlobals & FNiagaraStatelessGlobals::Get()
```

Границы Ctags · строки 183–186

```
185 Возвращает NiagaraStatelessCommon::GGlobals
```

<a id="sym-376065"></a>

## NiagaraStatelessComputeManagerPrivate::DetermineComputeExecutionPath

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessComputeManager.cpp, строка 57 · function

```
EComputeExecutionPath NiagaraStatelessComputeManagerPrivate::DetermineComputeExecutionPath(const FNiagaraStatelessEmitterData * EmitterData,uint32 ActiveParticlesEstimate,bool bAllowGPUGeneration)
```

AST · строки 57–71

```
59 Объявляет — const bool bAllowGPUExec = EnumHasAnyFlags(EmitterData->FeatureMask, ENiagaraStatelessFeatureMask::ExecuteGPU) && bAllowGPUGeneration;
60 Объявляет — const bool bUseCPUExec = EnumHasAnyFlags(EmitterData->FeatureMask, ENiagaraStatelessFeatureMask::ExecuteCPU) && (!bAllowGPUExec || (ActiveParticlesEstimate <= uint32(GParticleCountCPUThreshold)));
61 Если (bUseCPUExec)
63   Возвращает EComputeExecutionPath::CPU
65 Если (bAllowGPUExec)
67   Вызывает check(EmitterData->GetShader().IsValid())
68   Возвращает EComputeExecutionPath::GPU
70 Возвращает EComputeExecutionPath::None
```

<a id="sym-376066"></a>

## NiagaraStatelessComputeManagerPrivate::GenerateCPUDataForCPUSim

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessComputeManager.cpp, строка 73 · function

```
bool NiagaraStatelessComputeManagerPrivate::GenerateCPUDataForCPUSim(const NiagaraStateless::FEmitterInstance_RT * EmitterInstance,FNiagaraDataBuffer * DestinationBuffer)
```

AST · строки 73–85

```
75 Объявляет — using namespace NiagaraStateless;
77 Объявляет — const FNiagaraStatelessEmitterData* EmitterData = EmitterInstance->EmitterData.Get();
79 Объявляет — FParticleSimulationContext ParticleSimulation(EmitterData, EmitterInstance->ShaderParameters.Get(), EmitterInstance->BindingBufferData);
80 Вызывает ParticleSimulation.Simulate(EmitterInstance->RandomSeed, EmitterInstance->Age, EmitterInstance->DeltaTime, EmitterInstance->SpawnInfos, DestinationBuffer)
82 Вызывает INC_DWORD_STAT_BY(STAT_NiagaraStateless_CPUSimulate, 1)
83 Вызывает INC_DWORD_STAT_BY(STAT_NiagaraStateless_CPUParticleCount, ParticleSimulation.GetNumInstances())
84 Возвращает ParticleSimulation.GetNumInstances() > 0
```

<a id="sym-376067"></a>

## NiagaraStatelessComputeManagerPrivate::GenerateCPUDataForGPUSim

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessComputeManager.cpp, строка 87 · function

```
bool NiagaraStatelessComputeManagerPrivate::GenerateCPUDataForGPUSim(FRHICommandListBase & RHICmdList,const NiagaraStateless::FEmitterInstance_RT * EmitterInstance,FNiagaraDataBuffer * DestinationBuffer)
```

AST · строки 87–99

```
89 Объявляет — using namespace NiagaraStateless;
91 Объявляет — const FNiagaraStatelessEmitterData* EmitterData = EmitterInstance->EmitterData.Get();
93 Объявляет — FParticleSimulationContext ParticleSimulation(EmitterData, EmitterInstance->ShaderParameters.Get(), EmitterInstance->BindingBufferData);
94 Вызывает ParticleSimulation.SimulateGPU(RHICmdList, EmitterInstance->RandomSeed, EmitterInstance->Age, EmitterInstance->DeltaTime, EmitterInstance->SpawnInfos, DestinationBuffer)
96 Вызывает INC_DWORD_STAT_BY(STAT_NiagaraStateless_CPUSimulate, 1)
97 Вызывает INC_DWORD_STAT_BY(STAT_NiagaraStateless_CPUParticleCount, ParticleSimulation.GetNumInstances())
98 Возвращает ParticleSimulation.GetNumInstances() > 0
```

<a id="sym-376068"></a>

## NiagaraStatelessComputeManagerPrivate::GenerateGPUData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessComputeManager.cpp, строка 101 · function

```
void NiagaraStatelessComputeManagerPrivate::GenerateGPUData(FRHICommandList & RHICmdList,FNiagaraGpuComputeDispatchInterface * ComputeInterface,TConstArrayView<FNiagaraStatelessComputeManager::FStatelessDataGenerationRequest> GenerationRequests)
```

AST · строки 101–194

```
103 Объявляет — const int32 NumJobs = GenerationRequests.Num();
104 Вызывает INC_DWORD_STAT_BY(STAT_NiagaraStateless_GPUSimulate, NumJobs)
105 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraStateless_GenerateGPUData)
108 Объявляет — FNiagaraGPUInstanceCountManager& CountManager = ComputeInterface->GetGPUInstanceCounterManager();
109 Объявляет — FRHIUnorderedAccessView* CountBufferUAV = CountManager.GetInstanceCountBuffer().UAV;
112 Объявляет — TArray<FRHITransitionInfo> TransitionsBefore;
113 Объявляет — TArray<FRHITransitionInfo> TransitionsAfter;
115 Вызывает TransitionsBefore.Reserve(1 + (NumJobs * 2))
116 Вызывает TransitionsAfter.Reserve(1 + (NumJobs * 2))
118 Вызывает TransitionsBefore.Emplace(CountManager.GetInstanceCountBuffer().Buffer, FNiagaraGPUInstanceCountManager::kCountBufferDefaultState, ERHIAccess::UAVCompute)
119 Вызывает TransitionsAfter.Emplace(CountManager.GetInstanceCountBuffer().Buffer, ERHIAccess::UAVCompute, FNiagaraGPUInstanceCountManager::kCountBufferDefaultState)
121 Перебор — for (const FNiagaraStatelessComputeManager::FStatelessDataGenerationRequest& GenerationRequest : GenerationRequests)
123   Объявляет — FNiagaraDataBuffer* DestinationData = GenerationRequest.DestinationData;
125   Объявляет — const FRWBuffer& FloatBuffer = DestinationData->GetGPUBufferFloat();
126   Если (FloatBuffer.NumBytes > 0)
128     Вызывает TransitionsBefore.Emplace(FloatBuffer.Buffer, ERHIAccess::SRVMask, ERHIAccess::UAVCompute)
129     Вызывает TransitionsAfter.Emplace(FloatBuffer.Buffer, ERHIAccess::UAVCompute, ERHIAccess::SRVMask)
131   Объявляет — const FRWBuffer& IntBuffer = DestinationData->GetGPUBufferInt();
132   Если (IntBuffer.NumBytes > 0)
134     Вызывает TransitionsBefore.Emplace(IntBuffer.Buffer, ERHIAccess::SRVMask, ERHIAccess::UAVCompute)
135     Вызывает TransitionsAfter.Emplace(IntBuffer.Buffer, ERHIAccess::UAVCompute, ERHIAccess::SRVMask)
139   Объявляет — const NiagaraStateless::FEmitterInstance_RT* EmitterInstance = GenerationRequest.EmitterInstance;
140   Если (EmitterInstance->bBindingBufferDirty)
142     Записывает в EmitterInstance->bBindingBufferDirty значение false
143     Вызывает EmitterInstance->BindingBuffer.Release()
145     Если (EmitterInstance->BindingBufferData.Num())
147       Вызывает EmitterInstance->BindingBuffer.Initialize(RHICmdList, TEXT("FNiagaraStatelessEmitterInstance::BindingBuffer"), EmitterInstance->BindingBufferData.Num(), EBufferUsageFlags::Static)
148       Объявляет — void* LockedBuffer = RHICmdList.LockBuffer(EmitterInstance->BindingBuffer.Buffer, 0, EmitterInstance->BindingBuffer.NumBytes, RLM_WriteOnly);
149       Вызывает FMemory::Memcpy(LockedBuffer, EmitterInstance->BindingBufferData.GetData(), EmitterInstance->BindingBuffer.NumBytes)
150       Вызывает RHICmdList.UnlockBuffer(EmitterInstance->BindingBuffer.Buffer)
156 Объявляет — FNiagaraEmptyUAVPoolScopedAccess UAVPoolAccessScope(ComputeInterface->GetEmptyUAVPool());
157 Объявляет — FRHIUnorderedAccessView* EmptyFloatBufferUAV = ComputeInterface->GetEmptyUAVFromPool(RHICmdList, PF_R32_FLOAT, ENiagaraEmptyUAVType::Buffer);
158 Объявляет — FRHIUnorderedAccessView* EmptyIntBufferUAV = ComputeInterface->GetEmptyUAVFromPool(RHICmdList, PF_R32_SINT, ENiagaraEmptyUAVType::Buffer);
161 Вызывает RHICmdList.Transition(TransitionsBefore)
162 Вызывает RHICmdList.BeginUAVOverlap(CountBufferUAV)
163 Перебор — for (const FNiagaraStatelessComputeManager::FStatelessDataGenerationRequest& GenerationRequest : GenerationRequests)
165   Объявляет — const NiagaraStateless::FEmitterInstance_RT* EmitterInstance = GenerationRequest.EmitterInstance;
166   Объявляет — const FNiagaraStatelessEmitterData* EmitterData = EmitterInstance->EmitterData.Get();
167   Объявляет — FNiagaraDataBuffer* DestinationData = GenerationRequest.DestinationData;
170   Объявляет — NiagaraStateless::FCommonShaderParameters* ShaderParameters = EmitterInstance->ShaderParameters.Get();
171   Записывает в ShaderParameters->Common_SimulationTime значение EmitterInstance->Age
172   Записывает в ShaderParameters->Common_SimulationDeltaTime значение EmitterInstance->DeltaTime
173   Записывает в ShaderParameters->Common_SimulationInvDeltaTime значение EmitterInstance->DeltaTime > 0.0f ? (1.0f / EmitterInstance->DeltaTime) : 0.0f
174   Записывает в ShaderParameters->Common_OutputBufferStride значение DestinationData->GetFloatStride() / sizeof(float)
175   Записывает в ShaderParameters->Common_GPUCountBufferOffset значение DestinationData->GetGPUInstanceCountBufferOffset()
176   Записывает в ShaderParameters->Common_FloatOutputBuffer значение DestinationData->GetGPUBufferFloat().UAV.IsValid() ? DestinationData->GetGPUBufferFloat().UAV.GetReference() : EmptyFloatBufferUAV
178   Записывает в ShaderParameters->Common_IntOutputBuffer значение DestinationData->GetGPUBufferInt().UAV.IsValid() ? DestinationData->GetGPUBufferInt().UAV.GetReference() : EmptyIntBufferUAV
179   Записывает в ShaderParameters->Common_GPUCountBuffer значение CountBufferUAV
180   Записывает в ShaderParameters->Common_StaticDataBuffer значение EmitterData->StaticDataBufferGpu.SRV
181   Записывает в ShaderParameters->Common_DynamicDataBuffer значение FNiagaraRenderer::GetSrvOrDefaultByteAddress(EmitterInstance->BindingBuffer.SRV)
184   Объявляет — TShaderRef<NiagaraStateless::FSimulationShader> ComputeShader = EmitterData->GetShader();
185   Объявляет — FRHIComputeShader* ComputeShaderRHI = ComputeShader.GetComputeShader();
186   Объявляет — const uint32 NumThreadGroups = FMath::DivideAndRoundUp<uint32>(GenerationRequest.ActiveParticles, NiagaraStateless::FSimulationShader::ThreadGroupSize);
188   Объявляет — const FIntVector NumWrappedThreadGroups = FComputeShaderUtils::GetGroupCountWrapped(NumThreadGroups);
189   Вызывает FComputeShaderUtils::Dispatch(RHICmdList, ComputeShader, EmitterData->GetShaderParametersMetadata(), *ShaderParameters, NumWrappedThreadGroups)
191 Вызывает RHICmdList.EndUAVOverlap(CountBufferUAV)
193 Вызывает RHICmdList.Transition(TransitionsAfter)
```

<a id="sym-376069"></a>

## FNiagaraStatelessComputeManager::FStatelessDataCache::~FStatelessDataCache

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessComputeManager.cpp, строка 197 · function

```
FNiagaraStatelessComputeManager::FStatelessDataCache::~FStatelessDataCache()
```

Границы Ctags · строки 197–204

```
199 Если (DataBuffer)
201   Вызывает DataBuffer->Destroy()
202   Записывает в DataBuffer значение nullptr
```

<a id="sym-376070"></a>

## FNiagaraStatelessComputeManager::FNiagaraStatelessComputeManager

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessComputeManager.cpp, строка 206 · function

```
FNiagaraStatelessComputeManager::FNiagaraStatelessComputeManager(FNiagaraGpuComputeDispatchInterface * InOwnerInterface)
```

AST · строки 206–212

```
207 Инициализирует — : FNiagaraGpuComputeDataManager(InOwnerInterface)
209 Вызывает InOwnerInterface->GetOnPreInitViewsEvent().AddRaw(this, &FNiagaraStatelessComputeManager::OnPreInitViews)
210 Вызывает InOwnerInterface->GetOnPreRenderEvent().AddRaw(this, &FNiagaraStatelessComputeManager::OnPreRender)
211 Вызывает InOwnerInterface->GetOnPostRenderEvent().AddRaw(this, &FNiagaraStatelessComputeManager::OnPostPostRender)
```

<a id="sym-376071"></a>

## FNiagaraStatelessComputeManager::~FNiagaraStatelessComputeManager

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessComputeManager.cpp, строка 214 · function

```
FNiagaraStatelessComputeManager::~FNiagaraStatelessComputeManager()
```

AST · строки 214–223

```
216 Ветка препроцессора — #if NIAGARA_MEMORY_TRACKING && STATS
217   Перебор — for (const TUniquePtr<FStatelessDataCache>& CacheData : FreeData)
219     Вызывает DEC_MEMORY_STAT_BY(STAT_NiagaraStateless_BufferMemory, CacheData->DataBuffer->GetAllocationSizeBytes())
221   Вызывает ensure(UsedData.Num() == 0)
```

<a id="sym-376072"></a>

## FNiagaraStatelessComputeManager::GetDataBuffer

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessComputeManager.cpp, строка 225 · function

```
FNiagaraDataBuffer * FNiagaraStatelessComputeManager::GetDataBuffer(FRHICommandListBase & RHICmdList,uintptr_t EmitterKey,const NiagaraStateless::FEmitterInstance_RT * EmitterInstance)
```

AST · строки 225–363

```
227 Объявляет — using namespace NiagaraStateless;
228 Объявляет — using namespace NiagaraStatelessComputeManagerPrivate;
230 Вызывает SCOPE_CYCLE_COUNTER(STAT_NiagaraStateless_GetDataBuffer)
233 Если (EmitterInstance->ExecutionState == ENiagaraExecutionState::Complete || EmitterInstance->ExecutionState == ENiagaraExecutionState::Disabled)
235   Возвращает nullptr
238 Объявляет — const FNiagaraStatelessEmitterData* EmitterData = EmitterInstance->EmitterData.Get();
240 Объявляет — uint32 ActiveParticles = 0;
242 Объявляет — NiagaraStateless::FCommonShaderParameters* ShaderParameters = EmitterInstance->ShaderParameters.Get();
243 Записывает в ActiveParticles значение EmitterData->CalculateActiveParticles( EmitterInstance->RandomSeed, EmitterInstance->SpawnInfos, EmitterInstance->Age, &ShaderParameters->SpawnParameters )
250 Если (ActiveParticles == 0)
252   Возвращает nullptr
255 Объявляет — FNiagaraGpuComputeDispatchInterface* ComputeInterface = GetOwnerInterface();
260 Объявляет — const bool bAllowGPUGeneration = bAllowDeferredGeneration;
261 Объявляет — const EComputeExecutionPath ComputeExecutionPath = DetermineComputeExecutionPath(EmitterData, ActiveParticles, bAllowGPUGeneration);
262 Объявляет — uint32 CountOffset = INDEX_NONE;
265 Объявляет — FStatelessDataCache* CacheData = nullptr;
267 Объявляет — const uint32 DataSetLayoutHash = EmitterInstance->EmitterData->ParticleDataSetCompiledData->GetLayoutHash();
269 Объявляет — UE::TScopeLock ScopeLock(GetDataBufferGuard);
270 Если (TUniquePtr<FStatelessDataCache>* ExistingData = UsedData.Find(EmitterKey))
272   Возвращает (*ExistingData)->DataBuffer
275 Если (GUseDataBufferCache)
277   Цикл — for (int32 i = 0; i < FreeData.Num(); ++i)
279     Если (FreeData[i]->DataSetLayoutHash == DataSetLayoutHash)
281       Записывает в CacheData значение FreeData[i].Release()
282       Вызывает FreeData.RemoveAtSwap(i, EAllowShrinking::No)
283       Выходит из ближайшего цикла или switch — break;
288 Если (CacheData == nullptr)
290   Записывает в CacheData значение new FStatelessDataCache()
291   Записывает в CacheData->DataSetLayoutHash значение DataSetLayoutHash
292   Записывает в CacheData->DataSetCompiledData значение EmitterInstance->EmitterData->ParticleDataSetCompiledData
293   Вызывает CacheData->DataSet.Init(CacheData->DataSetCompiledData.Get())
294   Записывает в CacheData->DataBuffer значение new FNiagaraDataBuffer(&CacheData->DataSet)
299 Вызывает UsedData.Emplace(EmitterKey, CacheData)
301 Если (ComputeExecutionPath == EComputeExecutionPath::GPU)
303   Объявляет — FNiagaraGPUInstanceCountManager& CountManager = ComputeInterface->GetGPUInstanceCounterManager();
304   Записывает в CountOffset значение CountManager.AcquireEntry()
305   Если (CountOffset != INDEX_NONE)
307     Вызывает GPUGenerationRequests.Emplace(CacheData->DataBuffer, EmitterInstance, ActiveParticles)
308     Вызывает CountsToRelease.Add(CountOffset)
313 Ветка препроцессора — #if NIAGARA_MEMORY_TRACKING && STATS
314   Вызывает DEC_MEMORY_STAT_BY(STAT_NiagaraStateless_BufferMemory, CacheData->DataBuffer->GetAllocationSizeBytes())
317 Вызывает CacheData->DataBuffer->AllocateGPU(RHICmdList, ActiveParticles, ComputeInterface->GetFeatureLevel(), TEXT("StatelessSimBuffer"))
319 Ветка препроцессора — #if NIAGARA_MEMORY_TRACKING && STATS
320   Вызывает INC_MEMORY_STAT_BY(STAT_NiagaraStateless_BufferMemory, CacheData->DataBuffer->GetAllocationSizeBytes())
323 Объявляет — bool bDidGenerateData = false;
325 Выбор ветви — switch (ComputeExecutionPath)
327   Ветка EComputeExecutionPath::CPU
329     Записывает в bDidGenerateData значение GenerateCPUDataForGPUSim(RHICmdList, EmitterInstance, CacheData->DataBuffer)
330     Выходит из ближайшего цикла или switch — break;
333   Ветка EComputeExecutionPath::GPU
335     Если (CountOffset != INDEX_NONE)
337       Вызывает CacheData->DataBuffer->SetNumInstances(ActiveParticles)
338       Вызывает CacheData->DataBuffer->SetGPUInstanceCountBufferOffset(CountOffset)
339       Записывает в bDidGenerateData значение true
344     Иначе
346       Если (FNiagaraUtilities::LogVerboseWarnings())
348         Вызывает ensureMsgf(false, TEXT("Count reserved for stateless was not available, attemping to generate on the CPU."))
351       Объявляет — const bool bAllowCPUExec = EnumHasAnyFlags(EmitterInstance->EmitterData->FeatureMask, ENiagaraStatelessFeatureMask::ExecuteCPU);
352       Записывает в bDidGenerateData значение bAllowCPUExec && GenerateCPUDataForGPUSim(RHICmdList, EmitterInstance, CacheData->DataBuffer)
354     Выходит из ближайшего цикла или switch — break;
357   Ветка default
358     Вызывает ensureMsgf(false, TEXT("No execution path was found for stateless emitter, data will not be generated"))
359     Выходит из ближайшего цикла или switch — break;
362 Возвращает bDidGenerateData ? CacheData->DataBuffer : nullptr
```

<a id="sym-376073"></a>

## FNiagaraStatelessComputeManager::GenerateDataBufferForDebugging

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessComputeManager.cpp, строка 365 · function

```
void FNiagaraStatelessComputeManager::GenerateDataBufferForDebugging(FRHICommandListImmediate & RHICmdList,FNiagaraDataBuffer * DataBuffer,const NiagaraStateless::FEmitterInstance_RT * EmitterInstance) const
```

AST · строки 365–429

```
367 Объявляет — using namespace NiagaraStateless;
368 Объявляет — using namespace NiagaraStatelessComputeManagerPrivate;
370 Вызывает check(IsInRenderingThread())
372 Объявляет — const FNiagaraStatelessEmitterData* EmitterData = EmitterInstance->EmitterData.Get();
373 Объявляет — const uint32 ActiveParticlesEstimate = EmitterData->CalculateActiveParticles( EmitterInstance->RandomSeed, EmitterInstance->SpawnInfos, EmitterInstance->Age, &EmitterInstance->ShaderParameters->SpawnParameters );
380 Если (ActiveParticlesEstimate == 0)
382   Вызывает DataBuffer->SetNumInstances(0)
383   Завершает вызов без значения
386 Объявляет — const bool bAllowGPUGeneration = true;
387 Объявляет — const EComputeExecutionPath ComputeExecutionPath = DetermineComputeExecutionPath(EmitterData, ActiveParticlesEstimate, bAllowGPUGeneration);
388 Выбор ветви — switch (ComputeExecutionPath)
390   Ветка EComputeExecutionPath::CPU
392     Вызывает GenerateCPUDataForCPUSim(EmitterInstance, DataBuffer)
393     Выходит из ближайшего цикла или switch — break;
396   Ветка EComputeExecutionPath::GPU
398     Объявляет — FNiagaraGpuComputeDispatchInterface* ComputeInterface = GetOwnerInterface();
399     Объявляет — FNiagaraGPUInstanceCountManager& CountManager = ComputeInterface->GetGPUInstanceCounterManager();
402     Объявляет — FNiagaraDataBufferRef GPUDataBuffer = new FNiagaraDataBuffer(DataBuffer->GetOwner());
404     Объявляет — uint32 CountIndex = CountManager.AcquireOrAllocateEntry(RHICmdList);
405     Вызывает GPUDataBuffer->AllocateGPU(RHICmdList, ActiveParticlesEstimate, ComputeInterface->GetFeatureLevel(), TEXT("StatelessSimBuffer"))
406     Вызывает GPUDataBuffer->SetGPUInstanceCountBufferOffset(CountIndex)
409     Объявляет — FStatelessDataGenerationRequest GenerationRequest(GPUDataBuffer, EmitterInstance, ActiveParticlesEstimate);
411     Вызывает RHICmdList.BeginUAVOverlap()
412     Вызывает GenerateGPUData(RHICmdList, ComputeInterface, MakeConstArrayView(&GenerationRequest, 1))
413     Вызывает RHICmdList.EndUAVOverlap()
417     Вызывает GPUDataBuffer->TransferGPUToCPUImmediate(RHICmdList, ComputeInterface, DataBuffer)
420     Вызывает GPUDataBuffer->ReleaseGPU()
421     Вызывает GPUDataBuffer->SetGPUInstanceCountBufferOffset(INDEX_NONE)
422     Вызывает CountManager.FreeEntry(CountIndex)
423     Выходит из ближайшего цикла или switch — break;
426   Ветка default
427     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-376074"></a>

## FNiagaraStatelessComputeManager::OnPreInitViews

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessComputeManager.cpp, строка 431 · function

```
void FNiagaraStatelessComputeManager::OnPreInitViews(FRDGBuilder & GraphBuilder)
```

Выполняет присваивание bAllowDeferredGeneration из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 431–434

```
433 Записывает в bAllowDeferredGeneration значение true
```

<a id="sym-376075"></a>

## FNiagaraStatelessComputeManager::OnPreRender

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessComputeManager.cpp, строка 436 · function

```
void FNiagaraStatelessComputeManager::OnPreRender(FRDGBuilder & GraphBuilder)
```

AST · строки 436–463

```
438 Записывает в bAllowDeferredGeneration значение false
441 Если (GPUGenerationRequests.Num() == 0)
443   Завершает вызов без значения
446 Вызывает RDG_CSV_STAT_EXCLUSIVE_SCOPE(GraphBuilder, NiagaraStateless)
447 Вызывает RDG_RHI_EVENT_SCOPE_STAT(GraphBuilder, NiagaraStatelessGPUSimulation, NiagaraStateless)
448 Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, FRHIGPUMask::All())
451 Вызывает AddPass( GraphBuilder, RDG_EVENT_NAME("FNiagaraStatelessComputeManager::OnPreRender"), [GPUGenerationRequests_RDG=MoveTemp(GPUGenerationRequests), ComputeInterface=GetOwnerInterface()](FRHICommandListImmediate& RHICmdList) { SCOPED_DRAW_EVENT(RHICmdList, FNiagaraStatelessComputeManager_OnPreRender); FNiagaraGPUInstanceCountManager& CountManager = ComputeInterface->GetGPUInstanceCounterManager(); NiagaraStatelessComputeManagerPrivate::GenerateGPUData(RHICmdList, ComputeInterface, GPUGenerationRequests_RDG); } )
462 Вызывает GPUGenerationRequests.Empty()
```

<a id="sym-376076"></a>

## FNiagaraStatelessComputeManager::OnPreRender::__anon3e68c08c0102

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessComputeManager.cpp, строка 455 · function

```
FNiagaraStatelessComputeManager::OnPreRender::__anon3e68c08c0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 455–460

```
454 Захват лямбды — [GPUGenerationRequests_RDG=MoveTemp(GPUGenerationRequests), ComputeInterface=GetOwnerInterface()]
456 Вызывает SCOPED_DRAW_EVENT(RHICmdList, FNiagaraStatelessComputeManager_OnPreRender)
458 Объявляет — FNiagaraGPUInstanceCountManager& CountManager = ComputeInterface->GetGPUInstanceCounterManager();
459 Вызывает NiagaraStatelessComputeManagerPrivate::GenerateGPUData(RHICmdList, ComputeInterface, GPUGenerationRequests_RDG)
```

<a id="sym-376077"></a>

## FNiagaraStatelessComputeManager::OnPostPostRender

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessComputeManager.cpp, строка 465 · function

```
void FNiagaraStatelessComputeManager::OnPostPostRender(FRDGBuilder & GraphBuilder)
```

AST · строки 465–506

```
468 Если (UsedData.Num() + FreeData.Num() + CountsToRelease.Num() == 0)
470   Завершает вызов без значения
473 Вызывает RDG_CSV_STAT_EXCLUSIVE_SCOPE(GraphBuilder, NiagaraStateless)
474 Вызывает RDG_RHI_EVENT_SCOPE_STAT(GraphBuilder, NiagaraStatelessGPUSimulation, NiagaraStateless)
475 Вызывает RDG_GPU_MASK_SCOPE(GraphBuilder, FRHIGPUMask::All())
477 Вызывает AddPass( GraphBuilder, RDG_EVENT_NAME("FNiagaraStatelessComputeManager::OnPostPostRender"), [this](FRHICommandListImmediate& RHICmdList) { #if NIAGARA_MEMORY_TRACKING && STATS for (const TUniquePtr<FStatelessDataCache>& CacheData : FreeData) { DEC_MEMORY_STAT_BY(STAT_NiagaraStateless_BufferMemory, CacheData->DataBuffer->GetAllocationSizeBytes()); } #endif FreeData.Empty(UsedData.Num()); for (auto it=UsedData.CreateIterator(); it; ++it) { it.Value()->DataBuffer->SetGPUInstanceCountBufferOffset(INDEX_NONE); FreeData.Emplace(it.Value().Release()); } UsedData.Empty(); if (CountsToRelease.Num() > 0) { FNiagaraGpuComputeDispatchInterface* ComputeInterface = GetOwnerInterface(); FNiagaraGPUInstanceCountManager& CountManager = ComputeInterface->GetGPUInstanceCounterManager(); CountManager.FreeEntryArray(CountsToRelease); CountsToRelease.Reset(); } } )
```

<a id="sym-376078"></a>

## FNiagaraStatelessComputeManager::OnPostPostRender::__anon3e68c08c0202

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessComputeManager.cpp, строка 481 · function

```
FNiagaraStatelessComputeManager::OnPostPostRender::__anon3e68c08c0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 481–504

```
480 Захват лямбды — [this]
482 Ветка препроцессора — #if NIAGARA_MEMORY_TRACKING && STATS
483   Перебор — for (const TUniquePtr<FStatelessDataCache>& CacheData : FreeData)
485     Вызывает DEC_MEMORY_STAT_BY(STAT_NiagaraStateless_BufferMemory, CacheData->DataBuffer->GetAllocationSizeBytes())
489 Вызывает FreeData.Empty(UsedData.Num())
490 Цикл — for (auto it=UsedData.CreateIterator(); it; ++it)
492   Вызывает it.Value()->DataBuffer->SetGPUInstanceCountBufferOffset(INDEX_NONE)
493   Вызывает FreeData.Emplace(it.Value().Release())
495 Вызывает UsedData.Empty()
497 Если (CountsToRelease.Num() > 0)
499   Объявляет — FNiagaraGpuComputeDispatchInterface* ComputeInterface = GetOwnerInterface();
500   Объявляет — FNiagaraGPUInstanceCountManager& CountManager = ComputeInterface->GetGPUInstanceCounterManager();
501   Вызывает CountManager.FreeEntryArray(CountsToRelease)
502   Вызывает CountsToRelease.Reset()
```

<a id="sym-376079"></a>

## FNiagaraStatelessComputeManager::FStatelessDataCache::~FStatelessDataCache

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessComputeManager.h, строка 24 · prototype

```
FNiagaraStatelessComputeManager::FStatelessDataCache::~FStatelessDataCache()
```

[Разбор связанной реализации](symbols-0377.md#sym-376069)

<a id="sym-376080"></a>

## FNiagaraStatelessComputeManager::FStatelessDataGenerationRequest::FStatelessDataGenerationRequest

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessComputeManager.h, строка 34 · prototype

```
FNiagaraStatelessComputeManager::FStatelessDataGenerationRequest::FStatelessDataGenerationRequest()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-376081"></a>

## FNiagaraStatelessComputeManager::FStatelessDataGenerationRequest::FStatelessDataGenerationRequest

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessComputeManager.h, строка 35 · function

```
FNiagaraStatelessComputeManager::FStatelessDataGenerationRequest::FStatelessDataGenerationRequest(FNiagaraDataBuffer * InDestinationData,const NiagaraStateless::FEmitterInstance_RT * InEmitterInstance,uint32 InActiveParticles)
```

AST · строки 35–40

```
36 Инициализирует — : DestinationData(InDestinationData) , EmitterInstance(InEmitterInstance) , ActiveParticles(InActiveParticles)
39 Пустое тело функции.
```

<a id="sym-376082"></a>

## FNiagaraStatelessComputeManager::FNiagaraStatelessComputeManager

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessComputeManager.h, строка 48 · prototype

```
FNiagaraStatelessComputeManager::FNiagaraStatelessComputeManager(FNiagaraGpuComputeDispatchInterface * InOwnerInterface)
```

[Разбор связанной реализации](symbols-0377.md#sym-376070)

<a id="sym-376083"></a>

## FNiagaraStatelessComputeManager::~FNiagaraStatelessComputeManager

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessComputeManager.h, строка 49 · prototype

```
FNiagaraStatelessComputeManager::~FNiagaraStatelessComputeManager()
```

[Разбор связанной реализации](symbols-0377.md#sym-376071)

<a id="sym-376084"></a>

## FNiagaraStatelessComputeManager::GetManagerName

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessComputeManager.h, строка 51 · function

```
FName FNiagaraStatelessComputeManager::GetManagerName()
```

AST · строки 51–55

```
53 Объявляет — static FName ManagerName("FNiagaraStatelessComputeManager");
54 Возвращает ManagerName
```

<a id="sym-376085"></a>

## FNiagaraStatelessComputeManager::GetDataBuffer

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessComputeManager.h, строка 57 · prototype

```
FNiagaraDataBuffer * FNiagaraStatelessComputeManager::GetDataBuffer(FRHICommandListBase & RHICmdList,uintptr_t EmitterKey,const NiagaraStateless::FEmitterInstance_RT * EmitterInstance)
```

[Разбор связанной реализации](symbols-0377.md#sym-376072)

<a id="sym-376086"></a>

## FNiagaraStatelessComputeManager::GenerateDataBufferForDebugging

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessComputeManager.h, строка 60 · prototype

```
void FNiagaraStatelessComputeManager::GenerateDataBufferForDebugging(FRHICommandListImmediate & RHICmdList,FNiagaraDataBuffer * DataBuffer,const NiagaraStateless::FEmitterInstance_RT * EmitterInstance) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376073)

Комментарий исходника

```
Used to execute the simulation immediately into a CPU side data buffer
```

<a id="sym-376087"></a>

## FNiagaraStatelessComputeManager::OnPreInitViews

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessComputeManager.h, строка 63 · prototype

```
void FNiagaraStatelessComputeManager::OnPreInitViews(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0377.md#sym-376074)

<a id="sym-376088"></a>

## FNiagaraStatelessComputeManager::OnPreRender

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessComputeManager.h, строка 64 · prototype

```
void FNiagaraStatelessComputeManager::OnPreRender(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0377.md#sym-376075)

<a id="sym-376089"></a>

## FNiagaraStatelessComputeManager::OnPostPostRender

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessComputeManager.h, строка 65 · prototype

```
void FNiagaraStatelessComputeManager::OnPostPostRender(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-0377.md#sym-376077)

<a id="sym-376090"></a>

## NiagaraStatelessDistributionPrivate::CurvesToLUT

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 28 · function

```
TArray<float> NiagaraStatelessDistributionPrivate::CurvesToLUT(TArrayView<const FRichCurve> Curves,int32 NumSamples,const FVector2f & TimeRange,ENiagaraDistributionCurveLUTMode LUTMode)
```

AST · строки 28–65

```
30 Объявляет — const int32 NumChannels = Curves.Num();
32 Объявляет — const float Duration = TimeRange.Y - TimeRange.X;
33 Объявляет — const float SampleToDuration = Duration > 0.0f ? Duration / float(NumSamples - 1) : 0.0f;
35 Объявляет — TArray<float> LUT;
36 Вызывает LUT.SetNumUninitialized(NumChannels * NumSamples)
37 Если (LUTMode == ENiagaraDistributionCurveLUTMode::Sample)
39   Цикл — for (int32 iSample = 0; iSample < NumSamples; ++iSample)
41     Объявляет — const float Time = (float(iSample) * SampleToDuration) + TimeRange.X;
42     Цикл — for (int32 iChannel = 0; iChannel < NumChannels; ++iChannel)
44       Записывает в LUT[(iSample * NumChannels) + iChannel] значение Curves[iChannel].Eval(Time)
48 Иначе
50   Объявляет — const float SampleDelta = NumSamples > 1 ? float(NumSamples - 1) : 1.0f;
52   Объявляет — TArray<float> ChannelSum;
53   Вызывает ChannelSum.AddZeroed(Curves.Num())
54   Цикл — for (int32 iSample = 0; iSample < NumSamples; ++iSample)
56     Объявляет — const float Time = (float(iSample) * SampleToDuration) + TimeRange.X;
57     Цикл — for (int32 iChannel = 0; iChannel < NumChannels; ++iChannel)
59       Записывает в LUT[(iSample * NumChannels) + iChannel] значение ChannelSum[iChannel]
60       Обновляет ChannelSum[iChannel] операцией += с Curves[iChannel].Eval(Time) / SampleDelta
64 Возвращает LUT
```

<a id="sym-376091"></a>

## NiagaraStatelessDistributionPrivate::CurvesFindTimeRange

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 67 · function

```
FVector2f NiagaraStatelessDistributionPrivate::CurvesFindTimeRange(TArrayView<const FRichCurve> Curves,int32 NumSamples,ENiagaraDistributionCurveLUTMode LUTMode)
```

AST · строки 67–128

```
69 Объявляет — const int32 NumChannels = Curves.Num();
70 Вызывает check(NumChannels > 0)
73 Объявляет — FVector2f TimeRange = FVector2f(0.0f, 1.0f);
74 Вызывает Curves[0].GetTimeRange(TimeRange.X, TimeRange.Y)
75 Цикл — for (int32 iChannel = 1; iChannel < NumChannels; ++iChannel)
77   Объявляет — FVector2f ChannelTimeRange = TimeRange;
78   Вызывает Curves[iChannel].GetTimeRange(ChannelTimeRange.X, ChannelTimeRange.Y)
79   Записывает в TimeRange.X значение FMath::Min(TimeRange.X, ChannelTimeRange.X)
80   Записывает в TimeRange.Y значение FMath::Max(TimeRange.Y, ChannelTimeRange.Y)
84 Если (GReduceLUTTimeRange)
86   Объявляет — TArray<float> LUT = CurvesToLUT(Curves, NumSamples, TimeRange, LUTMode);
88   Объявляет — auto DoKeysMatch = [&LUT, &NumChannels](int iCurrKey, int iNextKey) { for (int32 iChannel = 0; iChannel < NumChannels; ++iChannel) { if (!FMath::IsNearlyEqual(LUT[(iCurrKey * NumChannels) + iChannel], LUT[(iNextKey * NumChannels) + iChannel])) { return false; } } return true; };
101   Объявляет — int32 iFirstKey = 0;
102   Цикл с условием — while (iFirstKey < NumSamples - 1 && DoKeysMatch(iFirstKey, iFirstKey + 1))
104     Операция — ++iFirstKey
107   Объявляет — int32 iLastKey = NumSamples - 1;
108   Цикл с условием — while (iLastKey > 0 && DoKeysMatch(iLastKey, iLastKey - 1))
110     Операция — --iLastKey
113   Если (iFirstKey >= iLastKey)
115     Записывает в TimeRange.Y значение TimeRange.X
117   Иначе
119     Объявляет — const float StartTime = TimeRange.X;
120     Объявляет — const float Duration = TimeRange.Y - TimeRange.X;
121     Объявляет — const float SampleToDuration = Duration > 0.0f ? Duration / float(NumSamples - 1) : 0.0f;
122     Записывает в TimeRange.X значение StartTime + (float(iFirstKey) * SampleToDuration)
123     Записывает в TimeRange.Y значение StartTime + (float(iLastKey) * SampleToDuration)
127 Возвращает TimeRange
```

<a id="sym-376092"></a>

## NiagaraStatelessDistributionPrivate::CurvesFindTimeRange::__anon7b029dd40102

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 90 · function

```
NiagaraStatelessDistributionPrivate::CurvesFindTimeRange::__anon7b029dd40102(int iCurrKey, int iNextKey)
```

Лямбда AST · строки 90–99

```
89 Захват лямбды — [&LUT, &NumChannels]
91 Цикл — for (int32 iChannel = 0; iChannel < NumChannels; ++iChannel)
93   Если (!FMath::IsNearlyEqual(LUT[(iCurrKey * NumChannels) + iChannel], LUT[(iNextKey * NumChannels) + iChannel]))
95     Возвращает false
98 Возвращает true
```

<a id="sym-376093"></a>

## NiagaraStatelessDistributionPrivate::AreLUTsAlmostEqual

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 130 · function

```
bool NiagaraStatelessDistributionPrivate::AreLUTsAlmostEqual(TArrayView<float> Lhs,TArrayView<float> Rhs,int32 NumChannels,float ErrorThreshold=0.01f)
```

AST · строки 130–161

```
132 Объявляет — const int32 LhsNumSamples = Lhs.Num() / NumChannels;
133 Объявляет — const int32 RhsNumSamples = Rhs.Num() / NumChannels;
134 Объявляет — const int32 MaxSamples = FMath::Max(LhsNumSamples, RhsNumSamples);
135 Цикл — for ( int32 i=0; i < MaxSamples; ++i )
137   Объявляет — const float U = float(i) / float(MaxSamples - 1);
139   Объявляет — const float LhsT = U * float(LhsNumSamples - 1);
140   Объявляет — const float LhsU = FMath::Frac(LhsT);
141   Объявляет — const int32 LhsA = FMath::Min(FMath::FloorToInt(LhsT), LhsNumSamples - 1);
142   Объявляет — const int32 LhsB = FMath::Min(LhsA + 1, LhsNumSamples - 1);
144   Объявляет — const float RhsT = U * float(RhsNumSamples - 1);
145   Объявляет — const float RhsU = FMath::Frac(RhsT);
146   Объявляет — const int32 RhsA = FMath::Min(FMath::FloorToInt(RhsT), RhsNumSamples - 1);
147   Объявляет — const int32 RhsB = FMath::Min(RhsA + 1, RhsNumSamples - 1);
149   Цикл — for (int iChannel=0; iChannel < NumChannels; ++iChannel)
151     Объявляет — const float LhsValue = FMath::Lerp(Lhs[LhsA * NumChannels + iChannel], Lhs[LhsB * NumChannels + iChannel], LhsU);
152     Объявляет — const float RhsValue = FMath::Lerp(Rhs[RhsA * NumChannels + iChannel], Rhs[RhsB * NumChannels + iChannel], RhsU);
153     Объявляет — const float Error = FMath::Abs(LhsValue - RhsValue);
154     Если (Error > ErrorThreshold)
156       Возвращает false
160 Возвращает true
```

<a id="sym-376094"></a>

## NiagaraStatelessDistributionPrivate::CurvesToOptimizedLUT

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 163 · function

```
TArray<float> NiagaraStatelessDistributionPrivate::CurvesToOptimizedLUT(TArrayView<const FRichCurve> Curves,int32 MaxLutSampleCount,ENiagaraDistributionCurveLUTMode LUTMode,FVector2f & OutTimeRange)
```

AST · строки 163–188

```
165 Если (LUTMode == ENiagaraDistributionCurveLUTMode::Sample)
167   Записывает в OutTimeRange значение CurvesFindTimeRange(Curves, MaxLutSampleCount, LUTMode)
168   Если (FMath::IsNearlyEqual(OutTimeRange.X, OutTimeRange.Y))
170     Объявляет — TArray<float> LUT = CurvesToLUT(Curves, 2, OutTimeRange, LUTMode);
171     Возвращает LUT
175 Объявляет — TArray<float> LUT = CurvesToLUT(Curves, MaxLutSampleCount, OutTimeRange, LUTMode);
176 Если (GOptimizeLUTs)
178   Цикл — for (int32 iSamples = 2; iSamples < MaxLutSampleCount; ++iSamples)
180     Объявляет — TArray<float> NewLUT = CurvesToLUT(Curves, iSamples, OutTimeRange, LUTMode);
181     Если (AreLUTsAlmostEqual(NewLUT, LUT, Curves.Num()))
183       Возвращает NewLUT
187 Возвращает LUT
```

<a id="sym-376095"></a>

## NiagaraStatelessDistributionPrivate::InternalCreateCurveFromValues

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 190 · function

```
void NiagaraStatelessDistributionPrivate::InternalCreateCurveFromValues(TConstArrayView<float> Values,TArray<FRichCurve> & ChannelCurves,TArray<float> & ChannelConstantsAndRanges,int NumChannels)
```

AST · строки 190–215

```
192 Вызывает check((Values.Num() % NumChannels) == 0)
194 Вызывает ChannelCurves.Reset(NumChannels)
195 Вызывает ChannelCurves.AddDefaulted(NumChannels)
197 Записывает в ChannelConstantsAndRanges значение Values
199 Объявляет — const int32 NumValues = Values.Num() / NumChannels;
200 Если (NumValues > 0)
202   Объявляет — const float UInc = NumValues > 1 ? 1.0f / float(NumValues - 1) : 0.0f;
203   Объявляет — float U = 0.0f;
205   Цикл — for (int32 iValueIndex = 0; iValueIndex < NumValues; ++iValueIndex)
207     Цикл — for (int32 iChannel = 0; iChannel < NumChannels; ++iChannel)
209       Вызывает ChannelCurves[iChannel].AddKey(U, Values[(iValueIndex * NumChannels) + iChannel])
212     Обновляет U операцией += с UInc
```

<a id="sym-376096"></a>

## NiagaraStatelessDistributionPrivate::CreateCurveFromValues

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 217 · function

```
void NiagaraStatelessDistributionPrivate::CreateCurveFromValues(TConstArrayView<float> Values,TArray<FRichCurve> & ChannelCurves,TArray<float> & ChannelConstantsAndRanges)
```

Передаёт управление InternalCreateCurveFromValues с аргументами Values, ChannelCurves, ChannelConstantsAndRanges, 1. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает InternalCreateCurveFromValues(Values, ChannelCurves, ChannelConstantsAndRanges, 1)
```

<a id="sym-376097"></a>

## NiagaraStatelessDistributionPrivate::CreateCurveFromValues

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 222 · function

```
void NiagaraStatelessDistributionPrivate::CreateCurveFromValues(TConstArrayView<FVector3f> Values,TArray<FRichCurve> & ChannelCurves,TArray<float> & ChannelConstantsAndRanges)
```

AST · строки 222–225

```
224 Вызывает InternalCreateCurveFromValues(MakeArrayView<const float>(reinterpret_cast<const float*>(Values.GetData()), Values.Num() * 3), ChannelCurves, ChannelConstantsAndRanges, 3)
```

<a id="sym-376098"></a>

## NiagaraStatelessDistributionPrivate::UpdateDistributionValues

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 228 · function

```
void NiagaraStatelessDistributionPrivate::UpdateDistributionValues(ENiagaraDistributionMode InMode,const TArray<float> & InChannelConstantsAndRanges,const TArray<FRichCurve> & InChannelCurves,int32 InChannelCount,FVector2f & OutTimeRange,FValueContainerSetNum InContainerNum,FValueAndChannelAccessor InValueAndChannelAccessor,int32 MaxLutSampleCount)
```

AST · строки 228–323

```
230 Объявляет — const ENiagaraDistributionCurveLUTMode LUTMode = ENiagaraDistributionCurveLUTMode::Sample;
231 Выбор ветви — switch(InMode)
233   Ветка ENiagaraDistributionMode::Array
234     Если ((InChannelConstantsAndRanges.Num() % InChannelCount) == 0)
236       Объявляет — const int32 NumEntries = InChannelConstantsAndRanges.Num() / InChannelCount;
238       Вызывает InContainerNum(NumEntries)
239       Записывает в OutTimeRange значение FVector2f(0.0f, 1.0f)
240       Цикл — for (int32 iEntry=0; iEntry < NumEntries; ++iEntry)
242         Цикл — for (int32 iChannel=0; iChannel < InChannelCount; ++iChannel)
244           Записывает в InValueAndChannelAccessor(iEntry, iChannel) значение InChannelConstantsAndRanges[(iEntry * InChannelCount) + iChannel]
248     Выходит из ближайшего цикла или switch — break;
249   Ветка ENiagaraDistributionMode::UniformConstant
250     Если (InChannelConstantsAndRanges.Num() >= 1)
253       Вызывает InContainerNum(2)
254       Записывает в OutTimeRange значение FVector2f(0.0f, 1.0f)
255       Цикл — for (int32 ChannelIndex = 0; ChannelIndex < InChannelCount; ChannelIndex++)
257         Записывает в InValueAndChannelAccessor(0, ChannelIndex) значение InChannelConstantsAndRanges[0]
258         Записывает в InValueAndChannelAccessor(1, ChannelIndex) значение InChannelConstantsAndRanges[0]
261     Выходит из ближайшего цикла или switch — break;
262   Ветка ENiagaraDistributionMode::NonUniformConstant
263     Если (InChannelConstantsAndRanges.Num() >= InChannelCount)
266       Вызывает InContainerNum(2)
267       Записывает в OutTimeRange значение FVector2f(0.0f, 1.0f)
268       Цикл — for (int32 ChannelIndex = 0; ChannelIndex < InChannelCount; ChannelIndex++)
270         Записывает в InValueAndChannelAccessor(0, ChannelIndex) значение InChannelConstantsAndRanges[ChannelIndex]
271         Записывает в InValueAndChannelAccessor(1, ChannelIndex) значение InChannelConstantsAndRanges[ChannelIndex]
274     Выходит из ближайшего цикла или switch — break;
275   Ветка ENiagaraDistributionMode::UniformRange
276     Если (InChannelConstantsAndRanges.Num() >= 2)
278       Вызывает InContainerNum(2)
279       Записывает в OutTimeRange значение FVector2f(0.0f, 1.0f)
280       Цикл — for (int32 ChannelIndex = 0; ChannelIndex < InChannelCount; ChannelIndex++)
282         Записывает в InValueAndChannelAccessor(0, ChannelIndex) значение InChannelConstantsAndRanges[0]
283         Записывает в InValueAndChannelAccessor(1, ChannelIndex) значение InChannelConstantsAndRanges[1]
286     Выходит из ближайшего цикла или switch — break;
287   Ветка ENiagaraDistributionMode::NonUniformRange
288     Если (InChannelConstantsAndRanges.Num() >= 2 * InChannelCount)
290       Вызывает InContainerNum(2)
291       Записывает в OutTimeRange значение FVector2f(0.0f, 1.0f)
292       Цикл — for (int32 ChannelIndex = 0; ChannelIndex < InChannelCount; ChannelIndex++)
294         Записывает в InValueAndChannelAccessor(0, ChannelIndex) значение InChannelConstantsAndRanges[ChannelIndex]
295         Записывает в InValueAndChannelAccessor(1, ChannelIndex) значение InChannelConstantsAndRanges[InChannelCount + ChannelIndex]
298     Выходит из ближайшего цикла или switch — break;
299   Ветка ENiagaraDistributionMode::UniformCurve
300   Ветка ENiagaraDistributionMode::NonUniformCurve
301   Ветка ENiagaraDistributionMode::ColorGradient
303     Объявляет — const int32 ExpectedChannels = InMode == ENiagaraDistributionMode::UniformCurve ? 1 : InChannelCount;
304     Если (InChannelCurves.Num() >= ExpectedChannels)
306       Записывает в MaxLutSampleCount значение FMath::Max(MaxLutSampleCount, 2)
307       Объявляет — const TArray<float> LUT = CurvesToOptimizedLUT(MakeArrayView(InChannelCurves.GetData(), ExpectedChannels), MaxLutSampleCount, LUTMode, OutTimeRange);
308       Объявляет — const int32 NumSamples = LUT.Num() / ExpectedChannels;
310       Вызывает InContainerNum(NumSamples)
311       Цикл — for (int32 SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex)
313         Цикл — for (int32 ChannelIndex=0; ChannelIndex < InChannelCount; ++ChannelIndex)
315           Объявляет — const int32 LUTChannelIndex = InMode == ENiagaraDistributionMode::UniformCurve ? 0 : ChannelIndex;
316           Записывает в InValueAndChannelAccessor(SampleIndex, ChannelIndex) значение LUT[(SampleIndex * ExpectedChannels) + LUTChannelIndex]
320     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-376099"></a>

## NiagaraStatelessDistributionPrivate::UpdateDistributionCurveValues

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 326 · function

```
void NiagaraStatelessDistributionPrivate::UpdateDistributionCurveValues(ENiagaraDistributionMode InMode,const TArray<float> & InChannelConstantsAndRanges,const TArray<FRichCurve> & InChannelCurves,int32 InChannelCount,FVector2f & OutTimeRange,FValueContainerSetNum InContainerNum,FValueAndChannelAccessor InValueAndChannelAccessor,int32 MaxLutSampleCount,ENiagaraDistributionCurveLUTMode LUTMode)
```

AST · строки 326–347

```
328 Вызывает check(InMode == ENiagaraDistributionMode::UniformCurve || InMode == ENiagaraDistributionMode::NonUniformCurve || InMode == ENiagaraDistributionMode::ColorGradient)
330 Объявляет — const int32 ExpectedChannels = InMode == ENiagaraDistributionMode::UniformCurve ? 1 : InChannelCount;
331 Если (InChannelCurves.Num() >= ExpectedChannels)
333   Записывает в MaxLutSampleCount значение FMath::Max(MaxLutSampleCount, 2)
334   Объявляет — const TArray<float> LUT = CurvesToOptimizedLUT(MakeArrayView(InChannelCurves.GetData(), ExpectedChannels), MaxLutSampleCount, LUTMode, OutTimeRange);
335   Объявляет — const int32 NumSamples = LUT.Num() / ExpectedChannels;
337   Вызывает InContainerNum(NumSamples)
338   Цикл — for (int32 SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex)
340     Цикл — for (int32 ChannelIndex=0; ChannelIndex < InChannelCount; ++ChannelIndex)
342       Объявляет — const int32 LUTChannelIndex = InMode == ENiagaraDistributionMode::UniformCurve ? 0 : ChannelIndex;
343       Записывает в InValueAndChannelAccessor(SampleIndex, ChannelIndex) значение LUT[(SampleIndex * ExpectedChannels) + LUTChannelIndex]
```

<a id="sym-376100"></a>

## NiagaraStatelessDistributionPrivate::UpdateDistributionTimeRange

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 349 · function

```
void NiagaraStatelessDistributionPrivate::UpdateDistributionTimeRange(ENiagaraDistributionTimeRangeMode TimeRangeMode,const FVector2f & CustomTimeRange,int32 NumEntries,FVector2f & OutTimeRange)
```

AST · строки 349–377

```
351 Выбор ветви — switch (TimeRangeMode)
355   Ветка ENiagaraDistributionTimeRangeMode::Direct
356     Записывает в OutTimeRange.X значение 1.0f
357     Записывает в OutTimeRange.Y значение 0.0f
358     Выходит из ближайшего цикла или switch — break;
362   Ветка ENiagaraDistributionTimeRangeMode::Normalized
363     Записывает в OutTimeRange.X значение float(NumEntries - 1)
364     Записывает в OutTimeRange.Y значение 0.0f
365     Выходит из ближайшего цикла или switch — break;
368   Ветка ENiagaraDistributionTimeRangeMode::Custom
369     Записывает в OutTimeRange значение CustomTimeRange
370     Выходит из ближайшего цикла или switch — break;
372   Ветка default
373     Вызывает checkNoEntry()
374     Записывает в OutTimeRange значение FVector2f::ZeroVector
375     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-376101"></a>

## FNiagaraDistributionRangeInt::InitConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 382 · function

```
void FNiagaraDistributionRangeInt::InitConstant(int32 Value)
```

AST · строки 382–387

```
384 Записывает в Mode значение ENiagaraDistributionMode::UniformConstant
385 Записывает в Min значение Value
386 Записывает в Max значение Value
```

<a id="sym-376102"></a>

## FNiagaraDistributionRangeInt::CalculateRange

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 389 · function

```
FNiagaraStatelessRangeInt FNiagaraDistributionRangeInt::CalculateRange(const int32 Default) const
```

AST · строки 389–392

```
391 Возвращает Mode == ENiagaraDistributionMode::UniformConstant ? FNiagaraStatelessRangeInt(Min, Min) : FNiagaraStatelessRangeInt(Min, Max)
```

<a id="sym-376103"></a>

## FNiagaraDistributionRangeFloat::InitConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 394 · function

```
void FNiagaraDistributionRangeFloat::InitConstant(float Value)
```

AST · строки 394–402

```
396 Записывает в Mode значение ENiagaraDistributionMode::UniformConstant
397 Записывает в Min значение Value
398 Записывает в Max значение Value
399 Ветка препроцессора — #if WITH_EDITORONLY_DATA
400   Записывает в ChannelConstantsAndRanges значение TArray<float>({ Value })
```

<a id="sym-376104"></a>

## FNiagaraDistributionRangeFloat::InitRange

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 404 · function

```
void FNiagaraDistributionRangeFloat::InitRange(float MinValue,float MaxValue)
```

AST · строки 404–412

```
406 Записывает в Mode значение ENiagaraDistributionMode::UniformRange
407 Записывает в Min значение MinValue
408 Записывает в Max значение MaxValue
409 Ветка препроцессора — #if WITH_EDITORONLY_DATA
410   Записывает в ChannelConstantsAndRanges значение TArray<float>({ MinValue, MaxValue })
```

<a id="sym-376105"></a>

## FNiagaraDistributionRangeFloat::CalculateRange

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 414 · function

```
FNiagaraStatelessRangeFloat FNiagaraDistributionRangeFloat::CalculateRange(const float Default) const
```

AST · строки 414–417

```
416 Возвращает Mode == ENiagaraDistributionMode::UniformConstant ? FNiagaraStatelessRangeFloat(Min, Min) : FNiagaraStatelessRangeFloat(Min, Max)
```

<a id="sym-376106"></a>

## FNiagaraDistributionRangeVector2::InitConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 419 · function

```
void FNiagaraDistributionRangeVector2::InitConstant(const FVector2f & Value)
```

AST · строки 419–427

```
421 Записывает в Mode значение ENiagaraDistributionMode::NonUniformConstant
422 Записывает в Min значение Value
423 Записывает в Max значение Value
424 Ветка препроцессора — #if WITH_EDITORONLY_DATA
425   Записывает в ChannelConstantsAndRanges значение TArray<float>({ Value.X, Value.Y })
```

<a id="sym-376107"></a>

## FNiagaraDistributionRangeVector2::CalculateRange

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 429 · function

```
FNiagaraStatelessRangeVector2 FNiagaraDistributionRangeVector2::CalculateRange(const FVector2f & Default) const
```

AST · строки 429–432

```
431 Возвращает Mode == ENiagaraDistributionMode::UniformConstant ? FNiagaraStatelessRangeVector2(Min, Min) : FNiagaraStatelessRangeVector2(Min, Max)
```

<a id="sym-376108"></a>

## FNiagaraDistributionRangeVector3::InitConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 434 · function

```
void FNiagaraDistributionRangeVector3::InitConstant(const FVector3f & Value)
```

AST · строки 434–442

```
436 Записывает в Mode значение ENiagaraDistributionMode::NonUniformConstant
437 Записывает в Min значение Value
438 Записывает в Max значение Value
439 Ветка препроцессора — #if WITH_EDITORONLY_DATA
440   Записывает в ChannelConstantsAndRanges значение TArray<float>({ Value.X, Value.Y, Value.Z })
```

<a id="sym-376109"></a>

## FNiagaraDistributionRangeVector3::CalculateRange

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 444 · function

```
FNiagaraStatelessRangeVector3 FNiagaraDistributionRangeVector3::CalculateRange(const FVector3f & Default) const
```

AST · строки 444–447

```
446 Возвращает Mode == ENiagaraDistributionMode::UniformConstant ? FNiagaraStatelessRangeVector3(Min, Min) : FNiagaraStatelessRangeVector3(Min, Max)
```

<a id="sym-376110"></a>

## FNiagaraDistributionRangeColor::InitConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 449 · function

```
void FNiagaraDistributionRangeColor::InitConstant(const FLinearColor & Value)
```

AST · строки 449–457

```
451 Записывает в Mode значение ENiagaraDistributionMode::NonUniformConstant
452 Записывает в Min значение Value
453 Записывает в Max значение Value
454 Ветка препроцессора — #if WITH_EDITORONLY_DATA
455   Записывает в ChannelConstantsAndRanges значение TArray<float>({ Value.R, Value.G, Value.B, Value.A })
```

<a id="sym-376111"></a>

## FNiagaraDistributionRangeColor::CalculateRange

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 459 · function

```
FNiagaraStatelessRangeColor FNiagaraDistributionRangeColor::CalculateRange(const FLinearColor & Default) const
```

AST · строки 459–462

```
461 Возвращает Mode == ENiagaraDistributionMode::UniformConstant ? FNiagaraStatelessRangeColor(Min, Min) : FNiagaraStatelessRangeColor(Min, Max)
```

<a id="sym-376112"></a>

## FNiagaraDistributionRangeRotator::InitConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 464 · function

```
void FNiagaraDistributionRangeRotator::InitConstant(const FRotator3f & Value)
```

AST · строки 464–472

```
466 Записывает в Mode значение ENiagaraDistributionMode::NonUniformConstant
467 Записывает в Min значение Value
468 Записывает в Max значение Value
469 Ветка препроцессора — #if WITH_EDITORONLY_DATA
470   Записывает в ChannelConstantsAndRanges значение TArray<float>({ Value.Roll, Value.Pitch, Value.Yaw })
```

<a id="sym-376113"></a>

## FNiagaraDistributionRangeRotator::CalculateRange

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 474 · function

```
FNiagaraStatelessRangeRotator FNiagaraDistributionRangeRotator::CalculateRange(const FRotator3f & Default) const
```

AST · строки 474–477

```
476 Возвращает Mode == ENiagaraDistributionMode::UniformConstant ? FNiagaraStatelessRangeRotator(Min, Min) : FNiagaraStatelessRangeRotator(Min, Max)
```

<a id="sym-376114"></a>

## FNiagaraDistributionFloat::InitConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 479 · function

```
void FNiagaraDistributionFloat::InitConstant(float Value)
```

AST · строки 479–486

```
481 Записывает в Mode значение ENiagaraDistributionMode::UniformConstant
482 Записывает в Values значение TArray<float>({ Value, Value })
483 Ветка препроцессора — #if WITH_EDITORONLY_DATA
484   Записывает в ChannelConstantsAndRanges значение TArray<float>({ Value })
```

<a id="sym-376115"></a>

## FNiagaraDistributionFloat::InitCurve

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 488 · function

```
void FNiagaraDistributionFloat::InitCurve(std::initializer_list<float> CurvePoints)
```

AST · строки 488–496

```
490 Записывает в Mode значение ENiagaraDistributionMode::UniformCurve
491 Записывает в Values значение CurvePoints
493 Ветка препроцессора — #if WITH_EDITORONLY_DATA
494   Вызывает NiagaraStatelessDistributionPrivate::CreateCurveFromValues(Values, ChannelCurves, ChannelConstantsAndRanges)
```

<a id="sym-376116"></a>

## FNiagaraDistributionFloat::InitCurve

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 499 · function

```
void FNiagaraDistributionFloat::InitCurve(const TArray<FRichCurveKey> & CurveKeys)
```

AST · строки 499–515

```
501 Записывает в Mode значение ENiagaraDistributionMode::UniformCurve
503 Вызывает ChannelCurves.Reset(1)
504 Вызывает ChannelCurves.AddDefaulted_GetRef().SetKeys(CurveKeys)
506 Вызывает Values.SetNumUninitialized(CurveKeys.Num())
507 Вызывает ChannelConstantsAndRanges.SetNumUninitialized(CurveKeys.Num())
509 Цикл — for (int32 iKey=0; iKey < CurveKeys.Num(); ++iKey)
511   Объявляет — const float KeyValue = CurveKeys[iKey].Value;
512   Записывает в Values[iKey] значение KeyValue
513   Записывает в ChannelConstantsAndRanges[iKey] значение KeyValue
```

<a id="sym-376117"></a>

## FNiagaraDistributionFloat::CalculateRange

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 518 · function

```
FNiagaraStatelessRangeFloat FNiagaraDistributionFloat::CalculateRange(const float Default) const
```

AST · строки 518–532

```
520 Объявляет — FNiagaraStatelessRangeFloat Range(Default, Default);
521 Если (Values.Num() > 0)
523   Записывает в Range.Min значение Values[0]
524   Записывает в Range.Max значение Values[0]
525   Цикл — for (int i=1; i < Values.Num(); ++i)
527     Записывает в Range.Min значение FMath::Min(Range.Min, Values[i])
528     Записывает в Range.Max значение FMath::Max(Range.Max, Values[i])
531 Возвращает Range
```

<a id="sym-376118"></a>

## FNiagaraDistributionVector2::InitConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 534 · function

```
void FNiagaraDistributionVector2::InitConstant(const float Value)
```

AST · строки 534–541

```
536 Записывает в Mode значение ENiagaraDistributionMode::UniformConstant
537 Записывает в Values значение TArray<FVector2f>({ FVector2f(Value, Value), FVector2f(Value, Value) })
538 Ветка препроцессора — #if WITH_EDITORONLY_DATA
539   Записывает в ChannelConstantsAndRanges значение TArray<float>({ Value, Value })
```

<a id="sym-376119"></a>

## FNiagaraDistributionVector2::InitConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 543 · function

```
void FNiagaraDistributionVector2::InitConstant(const FVector2f & Value)
```

AST · строки 543–550

```
545 Записывает в Mode значение ENiagaraDistributionMode::NonUniformConstant
546 Записывает в Values значение TArray<FVector2f>({ Value, Value })
547 Ветка препроцессора — #if WITH_EDITORONLY_DATA
548   Записывает в ChannelConstantsAndRanges значение TArray<float>({ Value.X, Value.Y })
```

<a id="sym-376120"></a>

## FNiagaraDistributionVector2::CalculateRange

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 552 · function

```
FNiagaraStatelessRangeVector2 FNiagaraDistributionVector2::CalculateRange(const FVector2f & Default) const
```

AST · строки 552–566

```
554 Объявляет — FNiagaraStatelessRangeVector2 Range(Default, Default);
555 Если (Values.Num() > 0)
557   Записывает в Range.Min значение Values[0]
558   Записывает в Range.Max значение Values[0]
559   Цикл — for (int i = 1; i < Values.Num(); ++i)
561     Записывает в Range.Min значение FVector2f::Min(Range.Min, Values[i])
562     Записывает в Range.Max значение FVector2f::Max(Range.Max, Values[i])
565 Возвращает Range
```

<a id="sym-376121"></a>

## FNiagaraDistributionVector3::InitConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 568 · function

```
void FNiagaraDistributionVector3::InitConstant(const float Value)
```

AST · строки 568–575

```
570 Записывает в Mode значение ENiagaraDistributionMode::UniformConstant
571 Записывает в Values значение TArray<FVector3f>({ FVector3f(Value, Value, Value), FVector3f(Value, Value, Value) })
572 Ветка препроцессора — #if WITH_EDITORONLY_DATA
573   Записывает в ChannelConstantsAndRanges значение TArray<float>({ Value, Value })
```

<a id="sym-376122"></a>

## FNiagaraDistributionVector3::InitConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 577 · function

```
void FNiagaraDistributionVector3::InitConstant(const FVector3f & Value)
```

AST · строки 577–584

```
579 Записывает в Mode значение ENiagaraDistributionMode::NonUniformConstant
580 Записывает в Values значение TArray<FVector3f>({ Value, Value })
581 Ветка препроцессора — #if WITH_EDITORONLY_DATA
582   Записывает в ChannelConstantsAndRanges значение TArray<float>({ Value.X, Value.Y, Value.Z })
```

<a id="sym-376123"></a>

## FNiagaraDistributionVector3::InitCurve

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 586 · function

```
void FNiagaraDistributionVector3::InitCurve(std::initializer_list<float> CurvePoints)
```

AST · строки 586–600

```
588 Объявляет — const int32 NumValues = CurvePoints.size();
590 Записывает в Mode значение ENiagaraDistributionMode::UniformCurve
591 Вызывает Values.Reset(NumValues)
592 Перебор — for (float Value : CurvePoints)
594   Вызывает Values.Emplace(Value)
597 Ветка препроцессора — #if WITH_EDITORONLY_DATA
598   Вызывает NiagaraStatelessDistributionPrivate::CreateCurveFromValues(Values, ChannelCurves, ChannelConstantsAndRanges)
```

<a id="sym-376124"></a>

## FNiagaraDistributionVector3::InitCurve

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 602 · function

```
void FNiagaraDistributionVector3::InitCurve(std::initializer_list<FVector3f> CurvePoints)
```

AST · строки 602–612

```
604 Объявляет — const int32 NumValues = CurvePoints.size();
606 Записывает в Mode значение ENiagaraDistributionMode::NonUniformCurve
607 Записывает в Values значение TArray<FVector3f>(CurvePoints)
609 Ветка препроцессора — #if WITH_EDITORONLY_DATA
610   Вызывает NiagaraStatelessDistributionPrivate::CreateCurveFromValues(Values, ChannelCurves, ChannelConstantsAndRanges)
```

<a id="sym-376125"></a>

## FNiagaraDistributionVector3::CalculateRange

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 614 · function

```
FNiagaraStatelessRangeVector3 FNiagaraDistributionVector3::CalculateRange(const FVector3f & Default) const
```

AST · строки 614–628

```
616 Объявляет — FNiagaraStatelessRangeVector3 Range(Default, Default);
617 Если (Values.Num() > 0)
619   Записывает в Range.Min значение Values[0]
620   Записывает в Range.Max значение Values[0]
621   Цикл — for (int i = 1; i < Values.Num(); ++i)
623     Записывает в Range.Min значение FVector3f::Min(Range.Min, Values[i])
624     Записывает в Range.Max значение FVector3f::Max(Range.Max, Values[i])
627 Возвращает Range
```

<a id="sym-376126"></a>

## FNiagaraDistributionColor::InitConstant

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 630 · function

```
void FNiagaraDistributionColor::InitConstant(const FLinearColor & Value)
```

AST · строки 630–637

```
632 Записывает в Mode значение ENiagaraDistributionMode::NonUniformConstant
633 Записывает в Values значение TArray<FLinearColor>({ Value, Value })
634 Ветка препроцессора — #if WITH_EDITORONLY_DATA
635   Записывает в ChannelConstantsAndRanges значение TArray<float>({ Value.R, Value.G, Value.B, Value.A })
```

<a id="sym-376127"></a>

## FNiagaraDistributionColor::CalculateRange

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 639 · function

```
FNiagaraStatelessRangeColor FNiagaraDistributionColor::CalculateRange(const FLinearColor & Default) const
```

AST · строки 639–660

```
641 Объявляет — FNiagaraStatelessRangeColor Range(Default, Default);
642 Если (Values.Num() > 0)
644   Записывает в Range.Min значение Values[0]
645   Записывает в Range.Max значение Values[0]
646   Цикл — for (int i = 1; i < Values.Num(); ++i)
648     Записывает в Range.Min.R значение FMath::Min(Range.Min.R, Values[i].R)
649     Записывает в Range.Min.G значение FMath::Min(Range.Min.G, Values[i].G)
650     Записывает в Range.Min.B значение FMath::Min(Range.Min.B, Values[i].B)
651     Записывает в Range.Min.A значение FMath::Min(Range.Min.A, Values[i].A)
653     Записывает в Range.Max.R значение FMath::Max(Range.Max.R, Values[i].R)
654     Записывает в Range.Max.G значение FMath::Max(Range.Max.G, Values[i].G)
655     Записывает в Range.Max.B значение FMath::Max(Range.Max.B, Values[i].B)
656     Записывает в Range.Max.A значение FMath::Max(Range.Max.A, Values[i].A)
659 Возвращает Range
```

<a id="sym-376128"></a>

## FNiagaraDistributionCurveFloat::FNiagaraDistributionCurveFloat

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 662 · function

```
FNiagaraDistributionCurveFloat::FNiagaraDistributionCurveFloat()
```

AST · строки 662–665

```
663 Инициализирует — : FNiagaraDistributionCurveFloat(ENiagaraDistributionCurveLUTMode::Sample)
664 Пустое тело функции.
```

<a id="sym-376129"></a>

## FNiagaraDistributionCurveFloat::FNiagaraDistributionCurveFloat

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 667 · function

```
FNiagaraDistributionCurveFloat::FNiagaraDistributionCurveFloat(ENiagaraDistributionCurveLUTMode InLUTMode)
```

Границы Ctags · строки 667–684

```
672 Записывает в Mode значение ENiagaraDistributionMode::UniformCurve
673 Если (InLUTMode == ENiagaraDistributionCurveLUTMode::Sample)
675   Записывает в Values значение { 1.0f, 1.0f }
677 Иначе
679   Записывает в Values значение { 0.0f, 1.0f }
681 Ветка препроцессора — #if WITH_EDITORONLY_DATA
682   Вызывает NiagaraStatelessDistributionPrivate::CreateCurveFromValues({ 1.0f, 1.0f }, ChannelCurves, ChannelConstantsAndRanges)
```

<a id="sym-376130"></a>

## FNiagaraDistributionCurveFloat::FNiagaraDistributionCurveFloat

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 686 · function

```
FNiagaraDistributionCurveFloat::FNiagaraDistributionCurveFloat(std::initializer_list<float> CurvePoints)
```

AST · строки 686–694

```
688 Записывает в Mode значение ENiagaraDistributionMode::UniformCurve
689 Записывает в Values значение CurvePoints
691 Ветка препроцессора — #if WITH_EDITORONLY_DATA
692   Вызывает NiagaraStatelessDistributionPrivate::CreateCurveFromValues(Values, ChannelCurves, ChannelConstantsAndRanges)
```

<a id="sym-376131"></a>

## FNiagaraDistributionCurveVector3::FNiagaraDistributionCurveVector3

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 696 · function

```
FNiagaraDistributionCurveVector3::FNiagaraDistributionCurveVector3()
```

AST · строки 696–699

```
697 Инициализирует — : FNiagaraDistributionCurveVector3(ENiagaraDistributionCurveLUTMode::Sample)
698 Пустое тело функции.
```

<a id="sym-376132"></a>

## FNiagaraDistributionCurveVector3::FNiagaraDistributionCurveVector3

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 701 · function

```
FNiagaraDistributionCurveVector3::FNiagaraDistributionCurveVector3(ENiagaraDistributionCurveLUTMode InLUTMode)
```

Границы Ctags · строки 701–718

```
706 Записывает в Mode значение ENiagaraDistributionMode::UniformCurve
707 Если (InLUTMode == ENiagaraDistributionCurveLUTMode::Sample)
709   Записывает в Values значение { FVector3f::OneVector, FVector3f::OneVector }
711 Иначе
713   Записывает в Values значение { FVector3f::ZeroVector, FVector3f::OneVector }
715 Ветка препроцессора — #if WITH_EDITORONLY_DATA
716   Вызывает NiagaraStatelessDistributionPrivate::CreateCurveFromValues({ FVector3f::OneVector, FVector3f::OneVector }, ChannelCurves, ChannelConstantsAndRanges)
```

<a id="sym-376133"></a>

## FNiagaraDistributionBase::operator ==

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 721 · function

```
bool FNiagaraDistributionBase::operator ==(const FNiagaraDistributionBase & Other) const
```

AST · строки 721–730

```
723 Возвращает Mode == Other.Mode && ParameterBinding == Other.ParameterBinding && ParameterExpression.Identical(&Other.ParameterExpression, PPF_DeepComparison) && ChannelConstantsAndRanges == Other.ChannelConstantsAndRanges && ChannelCurves == Other.ChannelCurves && MaxLutSampleCount == Other.MaxLutSampleCount
```

<a id="sym-376134"></a>

## FNiagaraDistributionBase::ForEachParameterBinding

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 732 · function

```
void FNiagaraDistributionBase::ForEachParameterBinding(TFunction<void (const FNiagaraVariableBase &)> Delegate) const
```

AST · строки 732–742

```
734 Если (IsBinding())
736   Вызывает Delegate(ParameterBinding)
738 Иначе
738   Если (IsExpression())
740     Вызывает FNiagaraStatelessExpression::ForEachBinding(ParameterExpression, Delegate)
```

<a id="sym-376135"></a>

## FNiagaraDistributionBase::ForEachParameterBinding

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 744 · function

```
void FNiagaraDistributionBase::ForEachParameterBinding(const UStruct * ObjectStruct,const void * Object,TFunction<void (const FNiagaraVariableBase &)> Delegate)
```

AST · строки 744–769

```
746 Цикл — for (TFieldIterator<FStructProperty> PropIt(ObjectStruct); PropIt; ++PropIt)
748   Если (FStructProperty* StructProp = *PropIt)
750     Если (StructProp->Struct && StructProp->Struct->IsChildOf(FNiagaraDistributionBase::StaticStruct()))
752       Объявляет — const FNiagaraDistributionBase* Distribution = StructProp->ContainerPtrToValuePtr<const FNiagaraDistributionBase>(Object);
753       Вызывает Distribution->ForEachParameterBinding(Delegate)
755     Иначе
755       Если (StructProp->Struct && StructProp->Struct->IsChildOf(FNiagaraDistributionRangeInt::StaticStruct()))
757         Объявляет — const FNiagaraDistributionRangeInt* Distribution = StructProp->ContainerPtrToValuePtr<const FNiagaraDistributionRangeInt>(Object);
758         Если (Distribution->IsBinding())
760           Вызывает Delegate(Distribution->ParameterBinding)
762         Иначе
762           Если (Distribution->IsExpression())
764             Вызывает FNiagaraStatelessExpression::ForEachBinding(Distribution->ParameterExpression, Delegate)
```

<a id="sym-376136"></a>

## FNiagaraDistributionBase::ForEachParameterBinding

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 771 · function

```
void FNiagaraDistributionBase::ForEachParameterBinding(const UObject * InObject,TFunction<void (const FNiagaraVariableBase &)> Delegate)
```

AST · строки 771–774

```
773 Вызывает ForEachParameterBinding(InObject->GetClass(), InObject, Delegate)
```

<a id="sym-376137"></a>

## FNiagaraDistributionBase::AllowDistributionMode

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 776 · function

```
bool FNiagaraDistributionBase::AllowDistributionMode(ENiagaraDistributionMode InMode,const FProperty * Property) const
```

AST · строки 776–831

```
778 Объявляет — static const FName DisableArrayDistributionName("DisableArrayDistribution");
779 Объявляет — static const FName DisableBindingDistributionName("DisableBindingDistribution");
780 Объявляет — static const FName DisableCurveDistributionName("DisableCurveDistribution");
781 Объявляет — static const FName DisableUniformDistributionName("DisableUniformDistribution");
782 Объявляет — static const FName DisableNonUniformDistributionName("DisableNonUniformDistribution");
783 Объявляет — static const FName DisableRangeDistributionName("DisableRangeDistribution");
784 Объявляет — static const FName DisableColorGradientDistributionName("DisableColorGradientDistribution");
786 Объявляет — bool bAllowed = true;
787 Выбор ветви — switch (InMode)
789   Ветка ENiagaraDistributionMode::Array
790     Обновляет bAllowed операцией &= с !Property || !Property->HasMetaData(DisableArrayDistributionName)
791     Выходит из ближайшего цикла или switch — break;
793   Ветка ENiagaraDistributionMode::Binding
794   Ветка ENiagaraDistributionMode::Expression
795     Обновляет bAllowed операцией &= с !Property || !Property->HasMetaData(DisableBindingDistributionName)
796     Обновляет bAllowed операцией &= с GetBindingTypeDef().IsValid()
797     Выходит из ближайшего цикла или switch — break;
799   Ветка ENiagaraDistributionMode::UniformConstant
800     Обновляет bAllowed операцией &= с !Property || !Property->HasMetaData(DisableUniformDistributionName)
801     Выходит из ближайшего цикла или switch — break;
803   Ветка ENiagaraDistributionMode::NonUniformConstant
804     Обновляет bAllowed операцией &= с !Property || !Property->HasMetaData(DisableNonUniformDistributionName)
805     Выходит из ближайшего цикла или switch — break;
807   Ветка ENiagaraDistributionMode::UniformRange
808     Обновляет bAllowed операцией &= с !Property || (!Property->HasMetaData(DisableRangeDistributionName) && !Property->HasMetaData(DisableUniformDistributionName))
809     Выходит из ближайшего цикла или switch — break;
811   Ветка ENiagaraDistributionMode::NonUniformRange
812     Обновляет bAllowed операцией &= с !Property || (!Property->HasMetaData(DisableRangeDistributionName) && !Property->HasMetaData(DisableNonUniformDistributionName))
813     Выходит из ближайшего цикла или switch — break;
815   Ветка ENiagaraDistributionMode::UniformCurve
816     Обновляет bAllowed операцией &= с !Property || (!Property->HasMetaData(DisableCurveDistributionName) && !Property->HasMetaData(DisableUniformDistributionName))
817     Выходит из ближайшего цикла или switch — break;
819   Ветка ENiagaraDistributionMode::NonUniformCurve
820     Обновляет bAllowed операцией &= с !Property || (!Property->HasMetaData(DisableCurveDistributionName) && !Property->HasMetaData(DisableNonUniformDistributionName))
821     Выходит из ближайшего цикла или switch — break;
823   Ветка ENiagaraDistributionMode::ColorGradient
824     Обновляет bAllowed операцией &= с !Property || !Property->HasMetaData(DisableColorGradientDistributionName)
825     Выходит из ближайшего цикла или switch — break;
827   Ветка default
828     Выходит из ближайшего цикла или switch — break;
830 Возвращает bAllowed
```

<a id="sym-376138"></a>

## FNiagaraDistributionBase::InternalAllowRangeDistribution

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 833 · function

```
bool FNiagaraDistributionBase::InternalAllowRangeDistribution(ENiagaraDistributionMode InMode,const FProperty * Property) const
```

AST · строки 833–848

```
835 Выбор ветви — switch (InMode)
837   Ветка ENiagaraDistributionMode::Binding
838   Ветка ENiagaraDistributionMode::Expression
839   Ветка ENiagaraDistributionMode::UniformConstant
840   Ветка ENiagaraDistributionMode::NonUniformConstant
841   Ветка ENiagaraDistributionMode::UniformRange
842   Ветка ENiagaraDistributionMode::NonUniformRange
843     Возвращает FNiagaraDistributionBase::AllowDistributionMode(InMode, Property)
845   Ветка default
846     Возвращает false
```

<a id="sym-376139"></a>

## FNiagaraDistributionBase::InternalAllowCurveDistribution

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 850 · function

```
bool FNiagaraDistributionBase::InternalAllowCurveDistribution(ENiagaraDistributionMode InMode,const FProperty * Property) const
```

AST · строки 850–862

```
852 Выбор ветви — switch (InMode)
854   Ветка ENiagaraDistributionMode::UniformCurve
855   Ветка ENiagaraDistributionMode::NonUniformCurve
856   Ветка ENiagaraDistributionMode::ColorGradient
857     Возвращает FNiagaraDistributionBase::AllowDistributionMode(InMode, Property)
859   Ветка default
860     Возвращает false
```

<a id="sym-376140"></a>

## FNiagaraDistributionBase::AllowAddressMode

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 864 · function

```
bool FNiagaraDistributionBase::AllowAddressMode(const FProperty * Property) const
```

AST · строки 864–879

```
866 Объявляет — static const FName DisableDistributionAddressModeName("DisableDistributionAddressMode");
868 Если (Mode != ENiagaraDistributionMode::Array)
870   Возвращает false
873 Если (Property && Property->HasMetaData(DisableDistributionAddressModeName))
875   Возвращает false
878 Возвращает true
```

<a id="sym-376141"></a>

## FNiagaraDistributionBase::AllowInterpolationMode

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 881 · function

```
bool FNiagaraDistributionBase::AllowInterpolationMode(const FProperty * Property) const
```

AST · строки 881–896

```
883 Объявляет — static const FName DisableDistributionInterpolationModeName("DisableDistributionInterpolationMode");
885 Если (Mode != ENiagaraDistributionMode::Array)
887   Возвращает false
890 Если (Property && Property->HasMetaData(DisableDistributionInterpolationModeName))
892   Возвращает false
895 Возвращает true
```

<a id="sym-376142"></a>

## FNiagaraDistributionBase::AllowLookupValueMode

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 898 · function

```
bool FNiagaraDistributionBase::AllowLookupValueMode(const FProperty * Property) const
```

AST · строки 898–913

```
900 Объявляет — static const FName DisableDistributionLookupValueModeName("DisableDistributionLookupValueMode");
902 Если (Mode != ENiagaraDistributionMode::Array && Mode != ENiagaraDistributionMode::ColorGradient && Mode != ENiagaraDistributionMode::NonUniformCurve && Mode != ENiagaraDistributionMode::UniformCurve)
904   Возвращает false
907 Если (Property && Property->HasMetaData(DisableDistributionLookupValueModeName))
909   Возвращает false
912 Возвращает true
```

<a id="sym-376143"></a>

## FNiagaraDistributionBase::GetLookupValueModeEnum

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 915 · function

```
const UEnum * FNiagaraDistributionBase::GetLookupValueModeEnum(const FProperty * Property)
```

AST · строки 915–929

```
917 Объявляет — const UEnum* LookupEnum = nullptr;
918 Если (ensure(Property))
920   Объявляет — const FName NAME_DistributionLookupValueEnumPath("DistributionLookupValueEnumPath");
921   Объявляет — const FString& EnumPath = Property->GetMetaData(NAME_DistributionLookupValueEnumPath);
922   Если (!EnumPath.IsEmpty())
924     Записывает в LookupEnum значение FindObject<const UEnum>(FTopLevelAssetPath(EnumPath))
925     Вызывает checkf(LookupEnum != nullptr, TEXT("Failed to find enum '%s' from property"), *EnumPath)
928 Возвращает LookupEnum ? LookupEnum : StaticEnum<ENiagaraDistributionLookupValueMode>()
```

<a id="sym-376144"></a>

## FNiagaraDistributionBase::ForEachDistribution

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 931 · function

```
void FNiagaraDistributionBase::ForEachDistribution(const UStruct * ObjectStruct,const void * Object,TFunction<void (const FNiagaraDistributionBase &)> Delegate)
```

AST · строки 931–944

```
933 Цикл — for (TFieldIterator<FStructProperty> PropIt(ObjectStruct); PropIt; ++PropIt)
935   Если (FStructProperty* StructProp = *PropIt)
937     Если (StructProp->Struct && StructProp->Struct->IsChildOf(FNiagaraDistributionBase::StaticStruct()))
939       Объявляет — const FNiagaraDistributionBase* Distribution = StructProp->ContainerPtrToValuePtr<const FNiagaraDistributionBase>(Object);
940       Вызывает Delegate(*Distribution)
```

<a id="sym-376145"></a>

## FNiagaraDistributionBase::ForEachDistribution

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 946 · function

```
void FNiagaraDistributionBase::ForEachDistribution(const UStruct * ObjectStruct,void * Object,TFunction<void (FNiagaraDistributionBase &)> Delegate)
```

AST · строки 946–959

```
948 Цикл — for (TFieldIterator<FStructProperty> PropIt(ObjectStruct); PropIt; ++PropIt)
950   Если (FStructProperty* StructProp = *PropIt)
952     Если (StructProp->Struct && StructProp->Struct->IsChildOf(FNiagaraDistributionBase::StaticStruct()))
954       Объявляет — FNiagaraDistributionBase* Distribution = StructProp->ContainerPtrToValuePtr<FNiagaraDistributionBase>(Object);
955       Вызывает Delegate(*Distribution)
```

<a id="sym-376146"></a>

## FNiagaraDistributionBase::ForEachDistribution

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 961 · function

```
void FNiagaraDistributionBase::ForEachDistribution(const UObject * InObject,TFunction<void (const FNiagaraDistributionBase &)> Delegate)
```

AST · строки 961–964

```
963 Вызывает ForEachDistribution(InObject->GetClass(), InObject, Delegate)
```

<a id="sym-376147"></a>

## FNiagaraDistributionBase::ForEachDistribution

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 966 · function

```
void FNiagaraDistributionBase::ForEachDistribution(UObject * InObject,TFunction<void (FNiagaraDistributionBase &)> Delegate)
```

AST · строки 966–969

```
968 Вызывает ForEachDistribution(InObject->GetClass(), InObject, Delegate)
```

<a id="sym-376148"></a>

## FNiagaraDistributionBase::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 971 · function

```
void FNiagaraDistributionBase::PostEditChangeProperty(UObject * OwnerObject,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 971–1036

```
973 Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(PropertyChangedEvent.Property);
974 Если (StructProperty && StructProperty->Struct && StructProperty->Struct->IsChildOf(FNiagaraDistributionBase::StaticStruct()))
976   Объявляет — FProperty* ValueProperty = StructProperty;
977   Объявляет — FNiagaraDistributionBase* ValuePtr = nullptr;
978   Если (PropertyChangedEvent.Property != PropertyChangedEvent.MemberProperty)
981     Объявляет — FStructProperty* MemberStructProperty = CastField<FStructProperty>(PropertyChangedEvent.MemberProperty);
982     Объявляет — void* StructPtr = MemberStructProperty->ContainerPtrToValuePtr<void>(OwnerObject);
983     Записывает в ValueProperty значение MemberStructProperty
984     Записывает в ValuePtr значение StructProperty->ContainerPtrToValuePtr<FNiagaraDistributionBase>(StructPtr)
986   Иначе
988     Записывает в ValuePtr значение StructProperty->ContainerPtrToValuePtr<FNiagaraDistributionBase>(OwnerObject)
991   Если (ValuePtr != nullptr)
993     Вызывает ValuePtr->UpdateValuesFromDistribution()
997     Если (ValuePtr->Mode == ENiagaraDistributionMode::Array)
999       Объявляет — ENiagaraDistributionTimeRangeMode TimeRangeMode = ENiagaraDistributionTimeRangeMode::Normalized;
1001       Если (ValuePtr->AllowLookupValueMode(ValueProperty))
1003         Если (const UEnum* LookupEnum = FNiagaraDistributionBase::GetLookupValueModeEnum(ValueProperty))
1005           Объявляет — const int32 ValueIndex = LookupEnum->GetIndexByValue(ValuePtr->GetLookupValueMode());
1006           Объявляет — const FString TimeRangeModeStr = ValueIndex != INDEX_NONE ? LookupEnum->GetMetaData(TEXT("TimeRangeMode"), ValueIndex) : FString();
1007           Если (!TimeRangeModeStr.IsEmpty())
1009             Объявляет — const int64 TimeRangeModeValue = StaticEnum<ENiagaraDistributionTimeRangeMode>()->GetValueByNameString(TimeRangeModeStr);
1010             Если (ensureMsgf(TimeRangeModeValue != INDEX_NONE, TEXT("Time Range metadata(%s) on Enum(%s) is invalid."), *TimeRangeModeStr, *LookupEnum->GetName()))
1012               Записывает в TimeRangeMode значение ENiagaraDistributionTimeRangeMode(TimeRangeModeValue)
1018       Вызывает ValuePtr->UpdateTimeRangeFromDistribution(TimeRangeMode)
1022     Если (!ValuePtr->AllowLookupValueMode(ValueProperty))
1024       Вызывает ValuePtr->SetLookupValueMode(uint8(ENiagaraDistributionLookupValueMode::ParticlesNormalizedAge))
1026     Если (!ValuePtr->AllowInterpolationMode(ValueProperty))
1028       Вызывает ValuePtr->SetInterpolationMode(ENiagaraDistributionInterpolationMode::Linear)
1030     Если (!ValuePtr->AllowAddressMode(ValueProperty))
1032       Вызывает ValuePtr->SetAddressMode(ENiagaraDistributionAddressMode::Clamp)
```

<a id="sym-376149"></a>

## FNiagaraDistributionRangeFloat::UpdateValuesFromDistribution

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1038 · function

```
void FNiagaraDistributionRangeFloat::UpdateValuesFromDistribution()
```

AST · строки 1038–1051

```
1040 Объявляет — FVector2f ValuesTimeRange;
1041 Вызывает NiagaraStatelessDistributionPrivate::UpdateDistributionValues( Mode, ChannelConstantsAndRanges, ChannelCurves, 1, ValuesTimeRange, [this](int32 Num) {}, [this](int32 ValueIndex, int32 ChannelIndex) -> float& { return ValueIndex == 0 ? Min : Max; }, MaxLutSampleCount )
```

<a id="sym-376150"></a>

## FNiagaraDistributionRangeFloat::UpdateValuesFromDistribution::__anon7b029dd40202

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1047 · function

```
FNiagaraDistributionRangeFloat::UpdateValuesFromDistribution::__anon7b029dd40202(int32 Num)
```

Лямбда AST · строки 1047–1047

```
1047 Захват лямбды — [this]
1047 Пустое тело функции.
```

<a id="sym-376151"></a>

## FNiagaraDistributionRangeFloat::UpdateValuesFromDistribution::__anon7b029dd40302

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1048 · function

```
float & FNiagaraDistributionRangeFloat::UpdateValuesFromDistribution::__anon7b029dd40302(int32 ValueIndex, int32 ChannelIndex)
```

Лямбда AST · строки 1048–1048

```
1048 Захват лямбды — [this]
1048 Возвращает ValueIndex == 0 ? Min : Max
```

<a id="sym-376152"></a>

## FNiagaraDistributionRangeVector2::UpdateValuesFromDistribution

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1053 · function

```
void FNiagaraDistributionRangeVector2::UpdateValuesFromDistribution()
```

AST · строки 1053–1066

```
1055 Объявляет — FVector2f ValuesTimeRange;
1056 Вызывает NiagaraStatelessDistributionPrivate::UpdateDistributionValues( Mode, ChannelConstantsAndRanges, ChannelCurves, 2, ValuesTimeRange, [this](int32 Num) {}, [this](int32 ValueIndex, int32 ChannelIndex) -> float& { return ValueIndex == 0 ? Min[ChannelIndex] : Max[ChannelIndex]; }, MaxLutSampleCount )
```

<a id="sym-376153"></a>

## FNiagaraDistributionRangeVector2::UpdateValuesFromDistribution::__anon7b029dd40402

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1062 · function

```
FNiagaraDistributionRangeVector2::UpdateValuesFromDistribution::__anon7b029dd40402(int32 Num)
```

Лямбда AST · строки 1062–1062

```
1062 Захват лямбды — [this]
1062 Пустое тело функции.
```

<a id="sym-376154"></a>

## FNiagaraDistributionRangeVector2::UpdateValuesFromDistribution::__anon7b029dd40502

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1063 · function

```
float & FNiagaraDistributionRangeVector2::UpdateValuesFromDistribution::__anon7b029dd40502(int32 ValueIndex, int32 ChannelIndex)
```

Лямбда AST · строки 1063–1063

```
1063 Захват лямбды — [this]
1063 Возвращает ValueIndex == 0 ? Min[ChannelIndex] : Max[ChannelIndex]
```

<a id="sym-376155"></a>

## FNiagaraDistributionRangeVector3::UpdateValuesFromDistribution

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1068 · function

```
void FNiagaraDistributionRangeVector3::UpdateValuesFromDistribution()
```

AST · строки 1068–1081

```
1070 Объявляет — FVector2f ValuesTimeRange;
1071 Вызывает NiagaraStatelessDistributionPrivate::UpdateDistributionValues( Mode, ChannelConstantsAndRanges, ChannelCurves, 3, ValuesTimeRange, [this](int32 Num) {}, [this](int32 ValueIndex, int32 ChannelIndex) -> float& { return ValueIndex == 0 ? Min[ChannelIndex] : Max[ChannelIndex]; }, MaxLutSampleCount )
```

<a id="sym-376156"></a>

## FNiagaraDistributionRangeVector3::UpdateValuesFromDistribution::__anon7b029dd40602

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1077 · function

```
FNiagaraDistributionRangeVector3::UpdateValuesFromDistribution::__anon7b029dd40602(int32 Num)
```

Лямбда AST · строки 1077–1077

```
1077 Захват лямбды — [this]
1077 Пустое тело функции.
```

<a id="sym-376157"></a>

## FNiagaraDistributionRangeVector3::UpdateValuesFromDistribution::__anon7b029dd40702

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1078 · function

```
float & FNiagaraDistributionRangeVector3::UpdateValuesFromDistribution::__anon7b029dd40702(int32 ValueIndex, int32 ChannelIndex)
```

Лямбда AST · строки 1078–1078

```
1078 Захват лямбды — [this]
1078 Возвращает ValueIndex == 0 ? Min[ChannelIndex] : Max[ChannelIndex]
```

<a id="sym-376158"></a>

## FNiagaraDistributionRangeColor::UpdateValuesFromDistribution

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1083 · function

```
void FNiagaraDistributionRangeColor::UpdateValuesFromDistribution()
```

AST · строки 1083–1096

```
1085 Объявляет — FVector2f ValuesTimeRange;
1086 Вызывает NiagaraStatelessDistributionPrivate::UpdateDistributionValues( Mode, ChannelConstantsAndRanges, ChannelCurves, 4, ValuesTimeRange, [this](int32 Num) {}, [this](int32 ValueIndex, int32 ChannelIndex) -> float& { return ValueIndex == 0 ? Min.Component(ChannelIndex) : Max.Component(ChannelIndex); }, MaxLutSampleCount )
```

<a id="sym-376159"></a>

## FNiagaraDistributionRangeColor::UpdateValuesFromDistribution::__anon7b029dd40802

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1092 · function

```
FNiagaraDistributionRangeColor::UpdateValuesFromDistribution::__anon7b029dd40802(int32 Num)
```

Лямбда AST · строки 1092–1092

```
1092 Захват лямбды — [this]
1092 Пустое тело функции.
```

<a id="sym-376160"></a>

## FNiagaraDistributionRangeColor::UpdateValuesFromDistribution::__anon7b029dd40902

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1093 · function

```
float & FNiagaraDistributionRangeColor::UpdateValuesFromDistribution::__anon7b029dd40902(int32 ValueIndex, int32 ChannelIndex)
```

Лямбда AST · строки 1093–1093

```
1093 Захват лямбды — [this]
1093 Возвращает ValueIndex == 0 ? Min.Component(ChannelIndex) : Max.Component(ChannelIndex)
```

<a id="sym-376161"></a>

## FNiagaraDistributionRangeRotator::UpdateValuesFromDistribution

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1098 · function

```
void FNiagaraDistributionRangeRotator::UpdateValuesFromDistribution()
```

AST · строки 1098–1121

```
1100 Объявляет — FVector2f ValuesTimeRange;
1101 Вызывает NiagaraStatelessDistributionPrivate::UpdateDistributionValues( Mode, ChannelConstantsAndRanges, ChannelCurves, 3, ValuesTimeRange, [this](int32 Num) {}, [this](int32 ValueIndex, int32 ChannelIndex) -> float& { FRotator3f& Target = ValueIndex == 0 ? Min : Max; switch (ChannelIndex) { default: checkNoEntry(); // Intentional fall through case 0: return Target.Roll; case 1: return Target.Pitch; case 2: return Target.Yaw; } }, MaxLutSampleCount )
```

<a id="sym-376162"></a>

## FNiagaraDistributionRangeRotator::UpdateValuesFromDistribution::__anon7b029dd40a02

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1107 · function

```
FNiagaraDistributionRangeRotator::UpdateValuesFromDistribution::__anon7b029dd40a02(int32 Num)
```

Лямбда AST · строки 1107–1107

```
1107 Захват лямбды — [this]
1107 Пустое тело функции.
```

<a id="sym-376163"></a>

## FNiagaraDistributionRangeRotator::UpdateValuesFromDistribution::__anon7b029dd40b02

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1109 · function

```
float & FNiagaraDistributionRangeRotator::UpdateValuesFromDistribution::__anon7b029dd40b02(int32 ValueIndex, int32 ChannelIndex)
```

Лямбда AST · строки 1109–1118

```
1108 Захват лямбды — [this]
1110 Объявляет — FRotator3f& Target = ValueIndex == 0 ? Min : Max;
1111 Выбор ветви — switch (ChannelIndex)
1113   Ветка default
1113     Вызывает checkNoEntry()
1114   Ветка 0
1114     Возвращает Target.Roll
1115   Ветка 1
1115     Возвращает Target.Pitch
1116   Ветка 2
1116     Возвращает Target.Yaw
```

<a id="sym-376164"></a>

## FNiagaraDistributionFloat::UpdateValuesFromDistribution

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1123 · function

```
void FNiagaraDistributionFloat::UpdateValuesFromDistribution()
```

AST · строки 1123–1135

```
1125 Вызывает NiagaraStatelessDistributionPrivate::UpdateDistributionValues( Mode, ChannelConstantsAndRanges, ChannelCurves, 1, ValuesTimeRange, [this](int32 NumValues) { Values.SetNum(NumValues); }, [this](int32 ValueIndex, int32 ChannelIndex) -> float& { return Values[ValueIndex]; }, MaxLutSampleCount )
```

<a id="sym-376165"></a>

## FNiagaraDistributionFloat::UpdateValuesFromDistribution::__anon7b029dd40c02

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1131 · function

```
FNiagaraDistributionFloat::UpdateValuesFromDistribution::__anon7b029dd40c02(int32 NumValues)
```

Лямбда AST · строки 1131–1131

```
1131 Захват лямбды — [this]
1131 Вызывает Values.SetNum(NumValues)
```

<a id="sym-376166"></a>

## FNiagaraDistributionFloat::UpdateValuesFromDistribution::__anon7b029dd40d02

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1132 · function

```
float & FNiagaraDistributionFloat::UpdateValuesFromDistribution::__anon7b029dd40d02(int32 ValueIndex, int32 ChannelIndex)
```

Лямбда AST · строки 1132–1132

```
1132 Захват лямбды — [this]
1132 Возвращает Values[ValueIndex]
```

<a id="sym-376167"></a>

## FNiagaraDistributionFloat::UpdateTimeRangeFromDistribution

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1137 · function

```
void FNiagaraDistributionFloat::UpdateTimeRangeFromDistribution(ENiagaraDistributionTimeRangeMode TimeRangeMode,const FVector2f & CustomTimeRange)
```

AST · строки 1137–1145

```
1139 Вызывает NiagaraStatelessDistributionPrivate::UpdateDistributionTimeRange( TimeRangeMode, CustomTimeRange, Values.Num(), ValuesTimeRange )
```

<a id="sym-376168"></a>

## FNiagaraDistributionVector2::UpdateValuesFromDistribution

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1147 · function

```
void FNiagaraDistributionVector2::UpdateValuesFromDistribution()
```

AST · строки 1147–1159

```
1149 Вызывает NiagaraStatelessDistributionPrivate::UpdateDistributionValues( Mode, ChannelConstantsAndRanges, ChannelCurves, 2, ValuesTimeRange, [this](int32 NumValues) { Values.SetNum(NumValues); }, [this](int32 ValueIndex, int32 ChannelIndex) -> float& { return Values[ValueIndex][ChannelIndex]; }, MaxLutSampleCount )
```

<a id="sym-376169"></a>

## FNiagaraDistributionVector2::UpdateValuesFromDistribution::__anon7b029dd40e02

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1155 · function

```
FNiagaraDistributionVector2::UpdateValuesFromDistribution::__anon7b029dd40e02(int32 NumValues)
```

Лямбда AST · строки 1155–1155

```
1155 Захват лямбды — [this]
1155 Вызывает Values.SetNum(NumValues)
```

<a id="sym-376170"></a>

## FNiagaraDistributionVector2::UpdateValuesFromDistribution::__anon7b029dd40f02

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1156 · function

```
float & FNiagaraDistributionVector2::UpdateValuesFromDistribution::__anon7b029dd40f02(int32 ValueIndex, int32 ChannelIndex)
```

Лямбда AST · строки 1156–1156

```
1156 Захват лямбды — [this]
1156 Возвращает Values[ValueIndex][ChannelIndex]
```

<a id="sym-376171"></a>

## FNiagaraDistributionVector2::UpdateTimeRangeFromDistribution

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1161 · function

```
void FNiagaraDistributionVector2::UpdateTimeRangeFromDistribution(ENiagaraDistributionTimeRangeMode TimeRangeMode,const FVector2f & CustomTimeRange)
```

AST · строки 1161–1169

```
1163 Вызывает NiagaraStatelessDistributionPrivate::UpdateDistributionTimeRange( TimeRangeMode, CustomTimeRange, Values.Num(), ValuesTimeRange )
```

<a id="sym-376172"></a>

## FNiagaraDistributionVector3::UpdateValuesFromDistribution

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1171 · function

```
void FNiagaraDistributionVector3::UpdateValuesFromDistribution()
```

AST · строки 1171–1183

```
1173 Вызывает NiagaraStatelessDistributionPrivate::UpdateDistributionValues( Mode, ChannelConstantsAndRanges, ChannelCurves, 3, ValuesTimeRange, [this](int32 NumValues) { Values.SetNum(NumValues); }, [this](int32 ValueIndex, int32 ChannelIndex) -> float& { return Values[ValueIndex][ChannelIndex]; }, MaxLutSampleCount )
```

<a id="sym-376173"></a>

## FNiagaraDistributionVector3::UpdateValuesFromDistribution::__anon7b029dd41002

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1179 · function

```
FNiagaraDistributionVector3::UpdateValuesFromDistribution::__anon7b029dd41002(int32 NumValues)
```

Лямбда AST · строки 1179–1179

```
1179 Захват лямбды — [this]
1179 Вызывает Values.SetNum(NumValues)
```

<a id="sym-376174"></a>

## FNiagaraDistributionVector3::UpdateValuesFromDistribution::__anon7b029dd41102

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1180 · function

```
float & FNiagaraDistributionVector3::UpdateValuesFromDistribution::__anon7b029dd41102(int32 ValueIndex, int32 ChannelIndex)
```

Лямбда AST · строки 1180–1180

```
1180 Захват лямбды — [this]
1180 Возвращает Values[ValueIndex][ChannelIndex]
```

<a id="sym-376175"></a>

## FNiagaraDistributionVector3::UpdateTimeRangeFromDistribution

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1185 · function

```
void FNiagaraDistributionVector3::UpdateTimeRangeFromDistribution(ENiagaraDistributionTimeRangeMode TimeRangeMode,const FVector2f & CustomTimeRange)
```

AST · строки 1185–1193

```
1187 Вызывает NiagaraStatelessDistributionPrivate::UpdateDistributionTimeRange( TimeRangeMode, CustomTimeRange, Values.Num(), ValuesTimeRange )
```

<a id="sym-376176"></a>

## FNiagaraDistributionColor::UpdateValuesFromDistribution

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1195 · function

```
void FNiagaraDistributionColor::UpdateValuesFromDistribution()
```

AST · строки 1195–1207

```
1197 Вызывает NiagaraStatelessDistributionPrivate::UpdateDistributionValues( Mode, ChannelConstantsAndRanges, ChannelCurves, 4, ValuesTimeRange, [this](int32 NumValues) { Values.SetNum(NumValues); }, [this](int32 ValueIndex, int32 ChannelIndex) -> float& { return Values[ValueIndex].Component(ChannelIndex); }, MaxLutSampleCount )
```

<a id="sym-376177"></a>

## FNiagaraDistributionColor::UpdateValuesFromDistribution::__anon7b029dd41202

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1203 · function

```
FNiagaraDistributionColor::UpdateValuesFromDistribution::__anon7b029dd41202(int32 NumValues)
```

Лямбда AST · строки 1203–1203

```
1203 Захват лямбды — [this]
1203 Вызывает Values.SetNum(NumValues)
```

<a id="sym-376178"></a>

## FNiagaraDistributionColor::UpdateValuesFromDistribution::__anon7b029dd41302

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1204 · function

```
float & FNiagaraDistributionColor::UpdateValuesFromDistribution::__anon7b029dd41302(int32 ValueIndex, int32 ChannelIndex)
```

Лямбда AST · строки 1204–1204

```
1204 Захват лямбды — [this]
1204 Возвращает Values[ValueIndex].Component(ChannelIndex)
```

<a id="sym-376179"></a>

## FNiagaraDistributionColor::UpdateTimeRangeFromDistribution

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1209 · function

```
void FNiagaraDistributionColor::UpdateTimeRangeFromDistribution(ENiagaraDistributionTimeRangeMode TimeRangeMode,const FVector2f & CustomTimeRange)
```

AST · строки 1209–1217

```
1211 Вызывает NiagaraStatelessDistributionPrivate::UpdateDistributionTimeRange( TimeRangeMode, CustomTimeRange, Values.Num(), ValuesTimeRange )
```

<a id="sym-376180"></a>

## FNiagaraDistributionCurveFloat::UpdateValuesFromDistribution

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1219 · function

```
void FNiagaraDistributionCurveFloat::UpdateValuesFromDistribution()
```

AST · строки 1219–1232

```
1221 Вызывает NiagaraStatelessDistributionPrivate::UpdateDistributionCurveValues( Mode, ChannelConstantsAndRanges, ChannelCurves, 1, ValuesTimeRange, [this](int32 NumValues) { Values.SetNum(NumValues); }, [this](int32 ValueIndex, int32 ChannelIndex) -> float& { return Values[ValueIndex]; }, MaxLutSampleCount, LUTMode )
```

<a id="sym-376181"></a>

## FNiagaraDistributionCurveFloat::UpdateValuesFromDistribution::__anon7b029dd41402

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1227 · function

```
FNiagaraDistributionCurveFloat::UpdateValuesFromDistribution::__anon7b029dd41402(int32 NumValues)
```

Лямбда AST · строки 1227–1227

```
1227 Захват лямбды — [this]
1227 Вызывает Values.SetNum(NumValues)
```

<a id="sym-376182"></a>

## FNiagaraDistributionCurveFloat::UpdateValuesFromDistribution::__anon7b029dd41502

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1228 · function

```
float & FNiagaraDistributionCurveFloat::UpdateValuesFromDistribution::__anon7b029dd41502(int32 ValueIndex, int32 ChannelIndex)
```

Лямбда AST · строки 1228–1228

```
1228 Захват лямбды — [this]
1228 Возвращает Values[ValueIndex]
```

<a id="sym-376183"></a>

## FNiagaraDistributionCurveVector3::UpdateValuesFromDistribution

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1234 · function

```
void FNiagaraDistributionCurveVector3::UpdateValuesFromDistribution()
```

AST · строки 1234–1247

```
1236 Вызывает NiagaraStatelessDistributionPrivate::UpdateDistributionCurveValues( Mode, ChannelConstantsAndRanges, ChannelCurves, 3, ValuesTimeRange, [this](int32 NumValues) { Values.SetNum(NumValues); }, [this](int32 ValueIndex, int32 ChannelIndex) -> float& { return Values[ValueIndex].Component(ChannelIndex); }, MaxLutSampleCount, LUTMode )
```

<a id="sym-376184"></a>

## FNiagaraDistributionCurveVector3::UpdateValuesFromDistribution::__anon7b029dd41602

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1242 · function

```
FNiagaraDistributionCurveVector3::UpdateValuesFromDistribution::__anon7b029dd41602(int32 NumValues)
```

Лямбда AST · строки 1242–1242

```
1242 Захват лямбды — [this]
1242 Вызывает Values.SetNum(NumValues)
```

<a id="sym-376185"></a>

## FNiagaraDistributionCurveVector3::UpdateValuesFromDistribution::__anon7b029dd41702

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1243 · function

```
float & FNiagaraDistributionCurveVector3::UpdateValuesFromDistribution::__anon7b029dd41702(int32 ValueIndex, int32 ChannelIndex)
```

Лямбда AST · строки 1243–1243

```
1243 Захват лямбды — [this]
1243 Возвращает Values[ValueIndex].Component(ChannelIndex)
```

<a id="sym-376186"></a>

## FNiagaraDistributionColor::SerializeFromMismatchedTag

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1251 · function

```
bool FNiagaraDistributionColor::SerializeFromMismatchedTag(const struct FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 1251–1280

```
1253 Если (Tag.GetType().IsStruct(FNiagaraDistributionRangeColor::StaticStruct()->GetFName()))
1255   Объявляет — FNiagaraDistributionRangeColor RangeValue;
1256   Вызывает FNiagaraDistributionRangeColor::StaticStruct()->SerializeItem(Slot, &RangeValue, nullptr)
1258   Записывает в *static_cast<FNiagaraDistributionBase*>(this) значение static_cast<FNiagaraDistributionBase&>(RangeValue)
1261   Выбор ветви — switch (Mode)
1263     Ветка ENiagaraDistributionMode::UniformConstant
1264     Ветка ENiagaraDistributionMode::NonUniformConstant
1265       Записывает в Mode значение ENiagaraDistributionMode::NonUniformConstant
1266       Выходит из ближайшего цикла или switch — break;
1268     Ветка ENiagaraDistributionMode::UniformRange
1269     Ветка ENiagaraDistributionMode::NonUniformRange
1270       Записывает в Mode значение ENiagaraDistributionMode::NonUniformRange
1271       Выходит из ближайшего цикла или switch — break;
1274   Вызывает UpdateValuesFromDistribution()
1276   Возвращает true
1279 Возвращает false
```

<a id="sym-376187"></a>

## FNiagaraDistributionRangeFloat::SerializeFromMismatchedTag

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1283 · function

```
bool FNiagaraDistributionRangeFloat::SerializeFromMismatchedTag(const struct FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 1283–1294

```
1285 Если (Tag.Type == NAME_FloatProperty)
1287   Объявляет — float Value;
1288   Операция — Slot << Value
1289   Записывает в *this значение FNiagaraDistributionRangeFloat(Value)
1290   Возвращает true
1293 Возвращает false
```

<a id="sym-376188"></a>

## FNiagaraDistributionRangeVector2::SerializeFromMismatchedTag

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1296 · function

```
bool FNiagaraDistributionRangeVector2::SerializeFromMismatchedTag(const struct FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 1296–1307

```
1298 Если (Tag.GetType().IsStruct(NAME_Vector2f))
1300   Объявляет — FVector2f Value;
1301   Операция — Slot << Value
1302   Записывает в *this значение FNiagaraDistributionRangeVector2(Value)
1303   Возвращает true
1306 Возвращает false
```

<a id="sym-376189"></a>

## FNiagaraDistributionRangeVector3::SerializeFromMismatchedTag

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1309 · function

```
bool FNiagaraDistributionRangeVector3::SerializeFromMismatchedTag(const struct FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 1309–1320

```
1311 Если (Tag.GetType().IsStruct(NAME_Vector3f))
1313   Объявляет — FVector3f Value;
1314   Операция — Slot << Value
1315   Записывает в *this значение FNiagaraDistributionRangeVector3(Value)
1316   Возвращает true
1319 Возвращает false
```

<a id="sym-376190"></a>

## FNiagaraDistributionRangeRotator::SerializeFromMismatchedTag

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDistribution.cpp, строка 1322 · function

```
bool FNiagaraDistributionRangeRotator::SerializeFromMismatchedTag(const struct FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 1322–1341

```
1324 Если (Tag.GetType().IsStruct(NAME_Rotator3f))
1326   Объявляет — FRotator3f Value;
1327   Операция — Slot << Value
1328   Записывает в *this значение FNiagaraDistributionRangeRotator(Value)
1329   Возвращает true
1332 Если (Tag.GetType().IsStruct(NAME_Rotator))
1334   Объявляет — FRotator Value;
1335   Операция — Slot << Value
1336   Записывает в *this значение FNiagaraDistributionRangeRotator(FRotator3f(Value))
1337   Возвращает true
1340 Возвращает false
```

<a id="sym-376191"></a>

## FNiagaraStatelessDrawDebugContext::FNiagaraStatelessDrawDebugContext

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDrawDebugContext.cpp, строка 11 · function

```
FNiagaraStatelessDrawDebugContext::FNiagaraStatelessDrawDebugContext(UWorld * InWorld,const FTransform & InLocalToWorld,bool bIsLocalSpace)
```

AST · строки 11–20

```
12 Инициализирует — : World(InWorld) , LocalToWorld(InLocalToWorld)
15 Записывает в bApplyLocalToWorld[int(ENiagaraCoordinateSpace::Simulation)] значение bIsLocalSpace
16 Записывает в bApplyLocalToWorld[int(ENiagaraCoordinateSpace::World)] значение false
17 Записывает в bApplyLocalToWorld[int(ENiagaraCoordinateSpace::Local)] значение true
19 Записывает в LWCTileOffset значение FVector(FLargeWorldRenderScalar::GetTileFor(LocalToWorld.GetTranslation())) * UE_LWC_RENDER_TILE_SIZE
```

<a id="sym-376192"></a>

## FNiagaraStatelessDrawDebugContext::DrawAxis

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDrawDebugContext.cpp, строка 22 · function

```
void FNiagaraStatelessDrawDebugContext::DrawAxis(const FVector & Origin,const FQuat & Rotation,float Scale) const
```

AST · строки 22–25

```
24 Вызывает DrawDebugCoordinateSystem(World, Origin, FRotator(Rotation), Scale)
```

<a id="sym-376193"></a>

## FNiagaraStatelessDrawDebugContext::DrawArrow

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDrawDebugContext.cpp, строка 27 · function

```
void FNiagaraStatelessDrawDebugContext::DrawArrow(const FVector & Origin,const FVector & DirectionWithLength,const FColor & Color) const
```

AST · строки 27–40

```
29 Объявляет — const float Len = static_cast<float>(DirectionWithLength.Length());
30 Если (Len > UE_SMALL_NUMBER)
32   Вызывает DrawDebugDirectionalArrow( World, Origin, Origin + DirectionWithLength, Len, Color )
```

<a id="sym-376194"></a>

## FNiagaraStatelessDrawDebugContext::DrawBox

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDrawDebugContext.cpp, строка 42 · function

```
void FNiagaraStatelessDrawDebugContext::DrawBox(const FVector & Center,const FQuat & Rotation,const FVector & Extent,const FColor & Color) const
```

Передаёт управление DrawDebugBox с аргументами  World, Center, Extent, Rotation, Color . Сам вызов записан как отдельная инструкция.

AST · строки 42–51

```
44 Вызывает DrawDebugBox( World, Center, Extent, Rotation, Color )
```

<a id="sym-376195"></a>

## FNiagaraStatelessDrawDebugContext::DrawCone

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDrawDebugContext.cpp, строка 53 · function

```
void FNiagaraStatelessDrawDebugContext::DrawCone(const FVector & Origin,const FQuat & Rotation,float Angle,float Length,const FColor & Color) const
```

AST · строки 53–65

```
55 Вызывает DrawDebugCone( World, Origin, Rotation.GetAxisZ(), Length, FMath::DegreesToRadians(Angle), FMath::DegreesToRadians(Angle), 16, Color )
```

<a id="sym-376196"></a>

## FNiagaraStatelessDrawDebugContext::DrawCylinder

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDrawDebugContext.cpp, строка 67 · function

```
void FNiagaraStatelessDrawDebugContext::DrawCylinder(const FVector & Center,const FQuat & Rotation,const FVector & Scale,float CylinderHeight,float CylinderRadius,float CylinderHeightMidpoint,const FColor & Color) const
```

AST · строки 67–101

```
69 Объявляет — ULineBatchComponent* LineBatcher = World->GetLineBatcher(UWorld::ELineBatcherType::World);
70 Если (LineBatcher == nullptr)
72   Завершает вызов без значения
75 Объявляет — constexpr int NumSegments = 12;
76 Объявляет — constexpr float AngleStep = 2.f * UE_PI / float(NumSegments);
78 Объявляет — const FVector AxisX = Rotation.RotateVector(FVector::XAxisVector) * Scale.X * CylinderRadius;
79 Объявляет — const FVector AxisY = Rotation.RotateVector(FVector::YAxisVector) * Scale.Y * CylinderRadius;
80 Объявляет — const FVector AxisZ = Rotation.RotateVector(FVector::ZAxisVector) * Scale.Z;
82 Объявляет — const float Offset = -CylinderHeightMidpoint * CylinderHeight;
83 Объявляет — const FVector Start = Center + (AxisZ * Offset);
84 Объявляет — const FVector End = Center + (AxisZ * (Offset + CylinderHeight));
86 Объявляет — TArray<FBatchedLine> Lines;
87 Вызывает Lines.Empty(NumSegments * 3)
89 Объявляет — float Angle = 0.f;
90 Цикл — for (int iSegment=0; iSegment < NumSegments; ++iSegment)
92   Объявляет — const FVector Offset1 = (AxisX * FMath::Cos(Angle) + AxisY * FMath::Sin(Angle));
93   Обновляет Angle операцией += с AngleStep
94   Объявляет — const FVector Offset2 = (AxisX * FMath::Cos(Angle) + AxisY * FMath::Sin(Angle));
96   Вызывает Lines.Emplace(Start + Offset1, Start + Offset2, Color, -1.0f, 0.0f, 0)
97   Вызывает Lines.Emplace(Start + Offset1, End + Offset1, Color, -1.0f, 0.0f, 0)
98   Вызывает Lines.Emplace(End + Offset1, End + Offset2, Color, -1.0f, 0.0f, 0)
100 Вызывает LineBatcher->DrawLines(Lines)
```

<a id="sym-376197"></a>

## FNiagaraStatelessDrawDebugContext::DrawCircle

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDrawDebugContext.cpp, строка 103 · function

```
void FNiagaraStatelessDrawDebugContext::DrawCircle(const FVector & Center,const FQuat & Rotation,const FVector & Scale,const float Radius,const FColor & Color) const
```

AST · строки 103–129

```
105 Объявляет — ULineBatchComponent* LineBatcher = World->GetLineBatcher(UWorld::ELineBatcherType::World);
106 Если (LineBatcher == nullptr)
108   Завершает вызов без значения
111 Объявляет — int32 Segments = 16;
112 Объявляет — const float AngleStep = 2.f * UE_PI / float(Segments);
114 Объявляет — const FVector AxisX = Rotation.RotateVector(FVector::XAxisVector) * Scale.X;
115 Объявляет — const FVector AxisY = Rotation.RotateVector(FVector::YAxisVector) * Scale.Y;
117 Объявляет — TArray<FBatchedLine> Lines;
118 Вызывает Lines.Empty(Segments)
120 Объявляет — float Angle = 0.f;
121 Цикл с условием — while (Segments--)
123   Объявляет — const FVector Vertex1 = Center + Radius * (AxisX * FMath::Cos(Angle) + AxisY * FMath::Sin(Angle));
124   Обновляет Angle операцией += с AngleStep
125   Объявляет — const FVector Vertex2 = Center + Radius * (AxisX * FMath::Cos(Angle) + AxisY * FMath::Sin(Angle));
126   Вызывает Lines.Emplace(Vertex1, Vertex2, Color, -1.0f, 0.0f, 0)
128 Вызывает LineBatcher->DrawLines(Lines)
```

<a id="sym-376198"></a>

## FNiagaraStatelessDrawDebugContext::DrawRing

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDrawDebugContext.cpp, строка 131 · function

```
void FNiagaraStatelessDrawDebugContext::DrawRing(const FVector & Center,const FQuat & Rotation,const FVector & Scale,const float InnerRadius,const float OuterRadius,float Distribution,const FColor & Color) const
```

AST · строки 131–168

```
133 Если (ULineBatchComponent* LineBatcher = World->GetLineBatcher(UWorld::ELineBatcherType::World))
135   Объявляет — const int32 NumSegments = 16;
136   Объявляет — const float AngleStep = -2.f * UE_PI * FMath::Clamp(1.0f - Distribution, 0.0f, 1.0f) / float(NumSegments);
138   Объявляет — const FVector AxisX = Rotation.RotateVector(FVector::XAxisVector) * Scale.X;
139   Объявляет — const FVector AxisY = Rotation.RotateVector(FVector::YAxisVector) * Scale.Y;
141   Объявляет — TArray<FBatchedLine> Lines;
142   Вызывает Lines.Empty(2 + (NumSegments * 2))
144   Объявляет — const bool bDrawCaps = FMath::IsNearlyEqual(Distribution, 0.0f) == false;
145   Цикл — for (int32 i=0; i < NumSegments; ++i)
147     Объявляет — const FVector Curr = AxisX * FMath::Cos(AngleStep * float(i + 0)) + AxisY * FMath::Sin(AngleStep * float(i + 0));
148     Объявляет — const FVector Next = AxisX * FMath::Cos(AngleStep * float(i + 1)) + AxisY * FMath::Sin(AngleStep * float(i + 1));
149     Объявляет — const FVector CurrInner = Center + InnerRadius * Curr;
150     Объявляет — const FVector NextInner = Center + InnerRadius * Next;
151     Объявляет — const FVector CurrOuter = Center + OuterRadius * Curr;
152     Объявляет — const FVector NextOuter = Center + OuterRadius * Next;
154     Если (bDrawCaps && i == 0)
156       Вызывает Lines.Emplace(CurrInner, CurrOuter, Color, -1.0f, 0.0f, 0)
158     Если (bDrawCaps && i == NumSegments - 1)
160       Вызывает Lines.Emplace(NextInner, NextOuter, Color, -1.0f, 0.0f, 0)
163     Вызывает Lines.Emplace(CurrInner, NextInner, Color, -1.0f, 0.0f, 0)
164     Вызывает Lines.Emplace(CurrOuter, NextOuter, Color, -1.0f, 0.0f, 0)
166   Вызывает LineBatcher->DrawLines(Lines)
```

<a id="sym-376199"></a>

## FNiagaraStatelessDrawDebugContext::DrawSphere

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDrawDebugContext.cpp, строка 170 · function

```
void FNiagaraStatelessDrawDebugContext::DrawSphere(const FVector & Center,const FQuat & Rotation,const FVector & Scale,const float Radius,const FColor & Color) const
```

AST · строки 170–228

```
172 Объявляет — ULineBatchComponent* LineBatcher = World->GetLineBatcher(UWorld::ELineBatcherType::World);
173 Если (LineBatcher == nullptr)
175   Завершает вызов без значения
178 Объявляет — constexpr int NumSegments = 16;
180 Объявляет — const FVector AxisX = Rotation.RotateVector(FVector::XAxisVector) * Scale.X;
181 Объявляет — const FVector AxisY = Rotation.RotateVector(FVector::YAxisVector) * Scale.Y;
182 Объявляет — const FVector AxisZ = Rotation.RotateVector(FVector::ZAxisVector) * Scale.Z;
184 Объявляет — const float AngleInc = 2.f * UE_PI / NumSegments;
185 Объявляет — int32 NumSegmentsY = NumSegments;
186 Объявляет — float Latitude = AngleInc;
187 Объявляет — float SinY1 = 0.0f, CosY1 = 1.0f;
189 Объявляет — TArray<FBatchedLine> Lines;
190 Вызывает Lines.Empty(NumSegments * NumSegments)
192 Цикл с условием — while (NumSegmentsY--)
194   Объявляет — const float SinY2 = FMath::Sin(Latitude);
195   Объявляет — const float CosY2 = FMath::Cos(Latitude);
197   Объявляет — FVector Vertex1 = FVector(SinY1, 0.0f, CosY1) * Radius + Center;
198   Объявляет — FVector Vertex3 = FVector(SinY2, 0.0f, CosY2) * Radius + Center;
199   Записывает в Vertex1 значение (AxisX * Vertex1.X) + (AxisY * Vertex1.Y) + (AxisZ * Vertex1.Z)
200   Записывает в Vertex3 значение (AxisX * Vertex3.X) + (AxisY * Vertex3.Y) + (AxisZ * Vertex3.Z)
202   Объявляет — float Longitude = AngleInc;
204   Объявляет — int32 NumSegmentsX = NumSegments;
205   Цикл с условием — while (NumSegmentsX--)
207     Объявляет — const float SinX = FMath::Sin(Longitude);
208     Объявляет — const float CosX = FMath::Cos(Longitude);
210     Объявляет — FVector Vertex2 = FVector((CosX * SinY1), (SinX * SinY1), CosY1) * Radius + Center;
211     Объявляет — FVector Vertex4 = FVector((CosX * SinY2), (SinX * SinY2), CosY2) * Radius + Center;
212     Записывает в Vertex2 значение (AxisX * Vertex2.X) + (AxisY * Vertex2.Y) + (AxisZ * Vertex2.Z)
213     Записывает в Vertex4 значение (AxisX * Vertex4.X) + (AxisY * Vertex4.Y) + (AxisZ * Vertex4.Z)
215     Вызывает Lines.Emplace(Vertex1, Vertex2, Color, -1.0f, 0.0f, 0)
216     Вызывает Lines.Emplace(Vertex1, Vertex3, Color, -1.0f, 0.0f, 0)
218     Записывает в Vertex1 значение Vertex2
219     Записывает в Vertex3 значение Vertex4
220     Обновляет Longitude операцией += с AngleInc
222   Записывает в SinY1 значение SinY2
223   Записывает в CosY1 значение CosY2
224   Обновляет Latitude операцией += с AngleInc
227 Вызывает LineBatcher->DrawLines(Lines)
```

<a id="sym-376200"></a>

## FNiagaraStatelessDrawDebugContext::TransformRotation

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDrawDebugContext.cpp, строка 230 · function

```
FQuat FNiagaraStatelessDrawDebugContext::TransformRotation(ENiagaraCoordinateSpace SourceSpace,const FQuat4f & Rotation) const
```

AST · строки 230–233

```
232 Возвращает bApplyLocalToWorld[int(SourceSpace)] ? LocalToWorld.TransformRotation(FQuat(Rotation)) : FQuat(Rotation)
```

<a id="sym-376201"></a>

## FNiagaraStatelessDrawDebugContext::TransformPosition

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDrawDebugContext.cpp, строка 235 · function

```
FVector FNiagaraStatelessDrawDebugContext::TransformPosition(ENiagaraCoordinateSpace SourceSpace,const FVector3f & Position) const
```

AST · строки 235–238

```
237 Возвращает bApplyLocalToWorld[int(SourceSpace)] ? LocalToWorld.TransformPosition(FVector(Position)) : FVector(Position) + LWCTileOffset
```

<a id="sym-376202"></a>

## FNiagaraStatelessDrawDebugContext::TransformVector

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDrawDebugContext.cpp, строка 240 · function

```
FVector FNiagaraStatelessDrawDebugContext::TransformVector(ENiagaraCoordinateSpace SourceSpace,const FVector3f & Vector) const
```

AST · строки 240–243

```
242 Возвращает bApplyLocalToWorld[int(SourceSpace)] ? LocalToWorld.TransformVector(FVector(Vector)) : FVector(Vector)
```

<a id="sym-376203"></a>

## FNiagaraStatelessDrawDebugContext::TransformVectorNoScale

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessDrawDebugContext.cpp, строка 245 · function

```
FVector FNiagaraStatelessDrawDebugContext::TransformVectorNoScale(ENiagaraCoordinateSpace SourceSpace,const FVector3f & Vector) const
```

AST · строки 245–248

```
247 Возвращает bApplyLocalToWorld[int(SourceSpace)] ? LocalToWorld.TransformVectorNoScale(FVector(Vector)) : FVector(Vector)
```

<a id="sym-376204"></a>

## NiagaraStatelessInternal::GetDataSetIntOffset

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 26 · function

```
int32 NiagaraStatelessInternal::GetDataSetIntOffset(const FNiagaraDataSetCompiledData & CompiledData,const FNiagaraVariableBase & Variable)
```

AST · строки 26–36

```
28 Если (const FNiagaraVariableLayoutInfo* Layout = CompiledData.FindVariableLayoutInfo(Variable))
30   Если (Layout->GetNumInt32Components() > 0)
32     Возвращает Layout->GetInt32ComponentStart()
35 Возвращает INDEX_NONE
```

<a id="sym-376205"></a>

## NiagaraStatelessInternal::GetDataSetFloatOffset

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 38 · function

```
int32 NiagaraStatelessInternal::GetDataSetFloatOffset(const FNiagaraDataSetCompiledData & CompiledData,const FNiagaraVariableBase & Variable)
```

AST · строки 38–48

```
40 Если (const FNiagaraVariableLayoutInfo* Layout = CompiledData.FindVariableLayoutInfo(Variable))
42   Если (Layout->GetNumFloatComponents() > 0)
44     Возвращает Layout->GetFloatComponentStart()
47 Возвращает INDEX_NONE
```

<a id="sym-376206"></a>

## NiagaraStatelessInternal::IsValid

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 50 · function

```
bool NiagaraStatelessInternal::IsValid(const FNiagaraStatelessEmitterData & EmitterData)
```

AST · строки 50–97

```
54 Если (!EmitterData.SpawnInfos.Num() || !EmitterData.RendererProperties.Num())
56   Возвращает false
60 Если (!EmitterData.EmitterTemplate)
62   Возвращает false
66 Если (!EmitterData.ParticleDataSetCompiledData.Get() || !EmitterData.ParticleDataSetCompiledData->Variables.Num())
68   Возвращает false
72 Объявляет — const FShaderParametersMetadata* ShaderParametersMetadata = EmitterData.GetShaderParametersMetadata();
73 Если (!ShaderParametersMetadata)
75   Возвращает false
78 Если (!ensureMsgf(ShaderParametersMetadata->GetLayout().UniformBuffers.Num() == 0, TEXT("UniformBuffers are not supported in stateless simulations currently")))
81   Возвращает false
86 Объявляет — const TArray<FShaderParametersMetadata::FMember> ShaderParameterMembers = ShaderParametersMetadata->GetMembers();
87 Если (ShaderParameterMembers.Num() == 0 || ShaderParameterMembers[0].GetBaseType() != UBMT_INCLUDED_STRUCT || ShaderParameterMembers[0].GetStructMetadata()->GetLayout() != NiagaraStateless::FCommonShaderParameters::FTypeInfo::GetStructMetadata()->GetLayout() )
91   Вызывает ensureMsgf(false, TEXT("NiagaraStateless::FCommonShaderParameters must be included first in your shader parameters structure"))
92   Возвращает false
96 Возвращает true
```

<a id="sym-376207"></a>

## UNiagaraStatelessEmitter::Serialize

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 100 · function

```
void UNiagaraStatelessEmitter::Serialize(FArchive & Ar)
```

AST · строки 100–134

```
102 Ветка препроцессора — #if WITH_EDITORONLY_DATA
104   Объявляет — TOptional<TGuardValue<TArray<TObjectPtr<UNiagaraStatelessModule>>>> ModulesGuard;
105   Если (Ar.IsCooking() && Ar.CookingTarget()->RequiresCookedData())
107     Объявляет — TArray<TObjectPtr<UNiagaraStatelessModule>> TrimmedModules;
108     Вызывает TrimmedModules.Reserve(Modules.Num())
109     Перебор — for (UNiagaraStatelessModule* Module : Modules)
111       Вызывает TrimmedModules.Add(Module->IsModuleEnabled() ? Module : nullptr)
113     Вызывает ModulesGuard.Emplace(Modules, TrimmedModules)
117 Вызывает Super::Serialize(Ar)
120 Если (Ar.IsLoading() && FPlatformProperties::RequiresCookedData())
122   Если (EmitterTemplate)
124     Объявляет — TConstArrayView<TObjectPtr<UClass>> ModuleClass = EmitterTemplate->GetModules();
125     Цикл — for (int32 i = 0; i < Modules.Num(); ++i)
127       Если (Modules[i] == nullptr)
129         Записывает в Modules[i] значение CastChecked<UNiagaraStatelessModule>(ModuleClass[i]->GetDefaultObject())
```

<a id="sym-376208"></a>

## UNiagaraStatelessEmitter::PostLoad

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 136 · function

```
void UNiagaraStatelessEmitter::PostLoad()
```

AST · строки 136–152

```
138 Вызывает Super::PostLoad()
140 Ветка препроцессора — #if WITH_EDITORONLY_DATA
141   Если (EmitterTemplateClass_DEPRECATED)
143     Записывает в EmitterTemplate значение Cast<UNiagaraStatelessEmitterTemplate>(EmitterTemplateClass_DEPRECATED->GetDefaultObject())
147 Ветка препроцессора — #if WITH_EDITOR
149   Вызывает PostTemplateChanged()
```

<a id="sym-376209"></a>

## UNiagaraStatelessEmitter::NeedsLoadForTargetPlatform

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 154 · function

```
bool UNiagaraStatelessEmitter::NeedsLoadForTargetPlatform(const ITargetPlatform * TargetPlatform) const
```

AST с фрагментами · строки 154–191

```
158 Объявляет — const UNiagaraSystem* OwnerSystem = GetTypedOuter<const UNiagaraSystem>();
159 Если (OwnerSystem)
161   Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : OwnerSystem->GetEmitterHandles())
163     Если (EmitterHandle.GetStatelessEmitter() == this)
165       Если (!EmitterHandle.GetIsEnabled())
167         Возвращает false
169       Выходит из ближайшего цикла или switch — break;
174 Если (!FNiagaraPlatformSet::ShouldPruneEmittersOnCook(TargetPlatform->IniPlatformName()))
176   Возвращает true
179 Если (OwnerSystem && !OwnerSystem->GetScalabilityPlatformSet().IsEnabledForPlatform(TargetPlatform->IniPlatformName()))
181   Вызывает UE_LOGF(LogNiagara, Verbose, "Pruned emitter %ls for platform %ls from system scalability", *GetFullName(), *TargetPlatform->DisplayName().ToString())
182   Возвращает false
185 Объявляет — const bool bIsEnabled = Platforms.IsEnabledForPlatform(TargetPlatform->IniPlatformName());
186 Если (!bIsEnabled)
188   Вызывает UE_LOGF(LogNiagara, Verbose, "Pruned emitter %ls for platform %ls", *GetFullName(), *TargetPlatform->DisplayName().ToString())
190 Возвращает bIsEnabled
```

<a id="sym-376210"></a>

## UNiagaraStatelessEmitter::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 194 · function

```
void UNiagaraStatelessEmitter::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 194–212

```
196 Вызывает FNiagaraDistributionBase::PostEditChangeProperty(this, PropertyChangedEvent)
198 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
201 Если (UNiagaraSystem* NiagaraSystem = GetTypedOuter<UNiagaraSystem>())
203   Объявляет — FNiagaraSystemUpdateContext UpdateContext(NiagaraSystem, true);
206   Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UNiagaraStatelessEmitter, EmitterTemplate))
208     Вызывает PostTemplateChanged()
210   Вызывает CacheParameterCollectionReferences()
```

<a id="sym-376211"></a>

## UNiagaraStatelessEmitter::CanObtainParticleAttribute

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 215 · function

```
bool UNiagaraStatelessEmitter::CanObtainParticleAttribute(const FNiagaraVariableBase & InVar,const FGuid & EmitterVersion,FNiagaraTypeDefinition & OutBoundType) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 215–218

```
217 Возвращает false
```

<a id="sym-376212"></a>

## UNiagaraStatelessEmitter::CanObtainEmitterAttribute

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 220 · function

```
bool UNiagaraStatelessEmitter::CanObtainEmitterAttribute(const FNiagaraVariableBase & InVarWithUniqueNameNamespace,FNiagaraTypeDefinition & OutBoundType) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 220–223

```
222 Возвращает false
```

<a id="sym-376213"></a>

## UNiagaraStatelessEmitter::HandleVariableRenamed

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 226 · function

```
void UNiagaraStatelessEmitter::HandleVariableRenamed(const FNiagaraVariable & InOldVariable,const FNiagaraVariable & InNewVariable,bool bUpdateContexts,FGuid EmitterVersion)
```

AST · строки 226–238

```
228 Перебор — for (UNiagaraRendererProperties* Renderer : RendererProperties)
230   Вызывает Renderer->Modify(false)
231   Вызывает Renderer->RenameVariable(InOldVariable, InNewVariable, FVersionedNiagaraEmitterBase(this, EmitterVersion))
```

<a id="sym-376214"></a>

## UNiagaraStatelessEmitter::HandleVariableRemoved

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 240 · function

```
void UNiagaraStatelessEmitter::HandleVariableRemoved(const FNiagaraVariable & InOldVariable,bool bUpdateContexts,FGuid EmitterVersion)
```

AST · строки 240–252

```
242 Перебор — for (UNiagaraRendererProperties* Renderer : RendererProperties)
244   Вызывает Renderer->Modify(false)
245   Вызывает Renderer->RemoveVariable(InOldVariable, FVersionedNiagaraEmitterBase(this, EmitterVersion))
```

<a id="sym-376215"></a>

## UNiagaraStatelessEmitter::GatherSimulationAttributeReferences

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 254 · function

```
void UNiagaraStatelessEmitter::GatherSimulationAttributeReferences(const FNiagaraStatelessSpawnInfo & SpawnInfo,TFunction<void (FName,const FNiagaraVariableBase &,bool,bool)> ReferenceFound) const
```

AST · строки 254–266

```
256 Вызывает FNiagaraDistributionBase::ForEachParameterBinding( FNiagaraStatelessSpawnInfo::StaticStruct(), &SpawnInfo, [&ReferenceFound, &SpawnInfo](const FNiagaraVariableBase& Variable) { const UEnum* SpawnTypeEnum = StaticEnum<ENiagaraStatelessSpawnInfoType>(); const FName SpawnTypeName(*SpawnTypeEnum->GetDisplayNameTextByValue(int64(SpawnInfo.Type)).ToString()); ReferenceFound(SpawnTypeName, Variable, true, false); } )
```

<a id="sym-376216"></a>

## UNiagaraStatelessEmitter::GatherSimulationAttributeReferences::__anon1566344e0102

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 260 · function

```
UNiagaraStatelessEmitter::GatherSimulationAttributeReferences::__anon1566344e0102(const FNiagaraVariableBase& Variable)
```

Лямбда AST · строки 260–264

```
259 Захват лямбды — [&ReferenceFound, &SpawnInfo]
261 Объявляет — const UEnum* SpawnTypeEnum = StaticEnum<ENiagaraStatelessSpawnInfoType>();
262 Объявляет — const FName SpawnTypeName(*SpawnTypeEnum->GetDisplayNameTextByValue(int64(SpawnInfo.Type)).ToString());
263 Вызывает ReferenceFound(SpawnTypeName, Variable, true, false)
```

<a id="sym-376217"></a>

## UNiagaraStatelessEmitter::GatherSimulationAttributeReferences

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 268 · function

```
void UNiagaraStatelessEmitter::GatherSimulationAttributeReferences(const UNiagaraStatelessModule * Module,TFunction<void (FName,const FNiagaraVariableBase &,bool,bool)> ReferenceFound) const
```

AST · строки 268–304

```
270 Если (StatelessEmitterData == nullptr || !StatelessEmitterData->ParticleDataSetCompiledData.IsValid() || !Module || !Module->IsModuleEnabled())
272   Завершает вызов без значения
275 Вызывает FNiagaraDistributionBase::ForEachParameterBinding( Module, [this, Module, &ReferenceFound](const FNiagaraVariableBase& Variable) { const FText ModuleDisplayText = Module->GetClass()->GetDisplayNameText(); ReferenceFound(FName(*ModuleDisplayText.ToString()), Variable, true, false); } )
285 Объявляет — TArray<FNiagaraVariableBase> ModuleOutputVariables;
286 Вызывает Module->GetOutputVariables(ModuleOutputVariables, UNiagaraStatelessModule::EVariableFilter::Used)
288 Перебор — for (const FNiagaraVariableBase& DataSetVariable : StatelessEmitterData->ParticleDataSetCompiledData->Variables)
290   Если (!ModuleOutputVariables.Contains(DataSetVariable))
292     Переходит к следующей итерации — continue;
295   Объявляет — FNameBuilder VariableNameBuilder;
296   Вызывает FNiagaraConstants::ParticleAttributeNamespace.ToString(VariableNameBuilder)
297   Вызывает VariableNameBuilder.AppendChar('.')
298   Вызывает DataSetVariable.GetName().AppendString(VariableNameBuilder)
300   Объявляет — const FNiagaraVariableBase ParticleVariable(DataSetVariable.GetType(), FName(VariableNameBuilder.ToString()));
301   Объявляет — const FText ModuleDisplayText = Module->GetClass()->GetDisplayNameText();
302   Вызывает ReferenceFound(FName(*ModuleDisplayText.ToString()), ParticleVariable, false, true)
```

<a id="sym-376218"></a>

## UNiagaraStatelessEmitter::GatherSimulationAttributeReferences::__anon1566344e0202

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 278 · function

```
UNiagaraStatelessEmitter::GatherSimulationAttributeReferences::__anon1566344e0202(const FNiagaraVariableBase& Variable)
```

Лямбда AST · строки 278–281

```
277 Захват лямбды — [this, Module, &ReferenceFound]
279 Объявляет — const FText ModuleDisplayText = Module->GetClass()->GetDisplayNameText();
280 Вызывает ReferenceFound(FName(*ModuleDisplayText.ToString()), Variable, true, false)
```

<a id="sym-376219"></a>

## UNiagaraStatelessEmitter::GatherSimulationAttributeReferences

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 306 · function

```
void UNiagaraStatelessEmitter::GatherSimulationAttributeReferences(TFunction<void (FName,const FNiagaraVariableBase &,bool,bool)> ReferenceFound) const
```

AST · строки 306–317

```
308 Перебор — for (const FNiagaraStatelessSpawnInfo& SpawnInfo : SpawnInfos)
310   Вызывает GatherSimulationAttributeReferences(SpawnInfo, ReferenceFound)
313 Перебор — for (const UNiagaraStatelessModule* Module : Modules)
315   Вызывает GatherSimulationAttributeReferences(Module, ReferenceFound)
```

<a id="sym-376220"></a>

## UNiagaraStatelessEmitter::PostTemplateChanged

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 321 · function

```
void UNiagaraStatelessEmitter::PostTemplateChanged()
```

AST · строки 321–358

```
324 Если (EmitterTemplate == nullptr)
326   Вызывает Modules.Empty()
327   Вызывает OnTemplateChanged.Broadcast()
328   Завершает вызов без значения
332 Вызывает Modules.RemoveAll([](UNiagaraStatelessModule* Module) { return Module == nullptr; })
336 Объявляет — TArray<TObjectPtr<UNiagaraStatelessModule>> NewModules;
337 Вызывает NewModules.Reserve(EmitterTemplate->GetModules().Num())
338 Перебор — for (UClass* ModuleClass : EmitterTemplate->GetModules())
340   Объявляет — const int32 ExistingIndex = Modules.IndexOfByPredicate([ModuleClass](UNiagaraStatelessModule* Existing) { return Existing->GetClass() == ModuleClass; });
341   Если (ExistingIndex == INDEX_NONE)
343     Объявляет — UNiagaraStatelessModule* NewModule = NewObject<UNiagaraStatelessModule>(this, ModuleClass, NAME_None, RF_Transactional);
344     Если (NewModule->CanDisableModule())
346       Вызывает NewModule->SetIsModuleEnabled(false)
348     Вызывает NewModules.Add(NewModule)
350   Иначе
352     Вызывает NewModules.Add(Modules[ExistingIndex])
353     Вызывает Modules.RemoveAtSwap(ExistingIndex, EAllowShrinking::No)
356 Записывает в Modules значение MoveTemp(NewModules)
357 Вызывает OnTemplateChanged.Broadcast()
```

<a id="sym-376221"></a>

## UNiagaraStatelessEmitter::PostTemplateChanged::__anon1566344e0302

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 332 · function

```
UNiagaraStatelessEmitter::PostTemplateChanged::__anon1566344e0302(UNiagaraStatelessModule* Module)
```

Лямбда AST · строки 332–332

```
332 Захват лямбды — []
332 Возвращает Module == nullptr
```

<a id="sym-376222"></a>

## UNiagaraStatelessEmitter::PostTemplateChanged::__anon1566344e0402

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 340 · function

```
UNiagaraStatelessEmitter::PostTemplateChanged::__anon1566344e0402(UNiagaraStatelessModule* Existing)
```

Лямбда AST · строки 340–340

```
340 Захват лямбды — [ModuleClass]
340 Возвращает Existing->GetClass() == ModuleClass
```

<a id="sym-376223"></a>

## UNiagaraStatelessEmitter::CacheParameterCollectionReferences

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 360 · function

```
void UNiagaraStatelessEmitter::CacheParameterCollectionReferences()
```

AST · строки 360–400

```
362 Объявляет — TArray<TObjectPtr<UNiagaraParameterCollection>> OriginalReferences;
363 Вызывает Swap(OriginalReferences, CachedParameterCollectionReferences)
365 Перебор — for (const UNiagaraStatelessModule* Module : Modules)
367   Цикл — for (TFieldIterator<FStructProperty> PropIt(Module->GetClass()); PropIt; ++PropIt)
369     Объявляет — FStructProperty* StructProp = *PropIt;
370     Если (!StructProp || !StructProp->Struct || !StructProp->Struct->IsChildOf(FNiagaraDistributionBase::StaticStruct()))
372       Переходит к следующей итерации — continue;
375     Объявляет — const FNiagaraDistributionBase* DistributionBase = StructProp->ContainerPtrToValuePtr<const FNiagaraDistributionBase>(Module);
376     Вызывает DistributionBase->ForEachParameterBinding( [this](const FNiagaraVariableBase& Variable) { if (Variable.IsInNameSpace(FNiagaraConstants::ParameterCollectionNamespaceString)) { for (TObjectIterator<UNiagaraParameterCollection> NPCIt; NPCIt; ++NPCIt) { UNiagaraParameterCollection* NPC = *NPCIt; if (NPC->GetParameters().Contains(Variable)) { CachedParameterCollectionReferences.AddUnique(NPC); break; } } } } )
396 Если ( OriginalReferences != CachedParameterCollectionReferences )
398   Вызывает Modify()
```

<a id="sym-376224"></a>

## UNiagaraStatelessEmitter::CacheParameterCollectionReferences::__anon1566344e0502

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 378 · function

```
UNiagaraStatelessEmitter::CacheParameterCollectionReferences::__anon1566344e0502(const FNiagaraVariableBase& Variable)
```

Лямбда AST · строки 378–391

```
377 Захват лямбды — [this]
379 Если (Variable.IsInNameSpace(FNiagaraConstants::ParameterCollectionNamespaceString))
381   Цикл — for (TObjectIterator<UNiagaraParameterCollection> NPCIt; NPCIt; ++NPCIt)
383     Объявляет — UNiagaraParameterCollection* NPC = *NPCIt;
384     Если (NPC->GetParameters().Contains(Variable))
386       Вызывает CachedParameterCollectionReferences.AddUnique(NPC)
387       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-376225"></a>

## UNiagaraStatelessEmitter::UsesCollection

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 403 · function

```
bool UNiagaraStatelessEmitter::UsesCollection(const UNiagaraParameterCollection * Collection) const
```

Возвращает результат CachedParameterCollectionReferences.Contains с аргументами Collection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–406

```
405 Возвращает CachedParameterCollectionReferences.Contains(Collection)
```

<a id="sym-376226"></a>

## UNiagaraStatelessEmitter::GetEmitterTemplate

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 408 · function

```
const UNiagaraStatelessEmitterTemplate * UNiagaraStatelessEmitter::GetEmitterTemplate() const
```

AST · строки 408–411

```
410 Возвращает EmitterTemplate
```

<a id="sym-376227"></a>

## UNiagaraStatelessEmitter::CacheFromCompiledData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 413 · function

```
void UNiagaraStatelessEmitter::CacheFromCompiledData()
```

AST · строки 413–585

```
415 Записывает в StatelessEmitterData значение MakeShareable(new FNiagaraStatelessEmitterData(), FNiagaraRenderThreadDeletor<FNiagaraStatelessEmitterData>())
416 Записывает в StatelessEmitterData->bCanEverExecute значение true
418 Ветка препроцессора — #if WITH_NIAGARA_DEBUG_EMITTER_NAME
419   Записывает в StatelessEmitterData->DebugSimulationName значение GetPackage()->GetFName()
420   Записывает в StatelessEmitterData->DebugEmitterName значение GetFName()
422 Записывает в StatelessEmitterData->EmitterTemplate значение GetEmitterTemplate()
427 Записывает в StatelessEmitterData->FeatureMask значение FNiagaraStatelessGlobals::Get().FeatureMask
428 Обновляет StatelessEmitterData->FeatureMask операцией &= с ENiagaraStatelessFeatureMask(AllowedFeatureMask)
430 Перебор — for (const UNiagaraStatelessModule* Module : Modules)
432   Если (Module->IsModuleEnabled())
434     Обновляет StatelessEmitterData->FeatureMask операцией &= с Module->GetFeatureMask()
438 Если (!StatelessEmitterData->GetShader().IsValid())
441   Обновляет StatelessEmitterData->FeatureMask операцией &= с ~ENiagaraStatelessFeatureMask::ExecuteGPU
444 Если (StatelessEmitterData->FeatureMask == ENiagaraStatelessFeatureMask::None)
446   Записывает в StatelessEmitterData->bCanEverExecute значение false
447   Вызывает UE_LOGF(LogNiagara, Log, "Stateless Emitter (%ls) can not execute on any available path and will be disabled.", *GetFullName())
452 Записывает в StatelessEmitterData->SimTarget значение ComputeSimTarget()
455 Вызывает BuildCompiledDataSet()
458 Записывает в StatelessEmitterData->EmitterState значение EmitterState
460 Если (StatelessEmitterData->EmitterState.bEnableDistanceCulling)
462   Записывает в StatelessEmitterData->EmitterState.bEnableDistanceCulling значение StatelessEmitterData->EmitterState.bMinDistanceEnabled | StatelessEmitterData->EmitterState.bMaxDistanceEnabled
465 Записывает в StatelessEmitterData->EmitterState.LoopDuration.Min значение FMath::Max(StatelessEmitterData->EmitterState.LoopDuration.Min, UE_KINDA_SMALL_NUMBER)
466 Записывает в StatelessEmitterData->EmitterState.LoopDuration.Max значение FMath::Max(StatelessEmitterData->EmitterState.LoopDuration.Max, UE_KINDA_SMALL_NUMBER)
469 Записывает в StatelessEmitterData->bDeterministic значение bDeterministic
470 Записывает в StatelessEmitterData->RandomSeed значение RandomSeed ^ 0xdefa081
471 Записывает в StatelessEmitterData->FixedBounds значение FixedBounds
473 Вызывает StatelessEmitterData->SpawnInfos.Reserve(SpawnInfos.Num())
474 Вызывает Algo::CopyIf( SpawnInfos, StatelessEmitterData->SpawnInfos, [this](const FNiagaraStatelessSpawnInfo& SpawnInfo) { return SpawnInfo.IsValid(EmitterState.LoopDuration.Max); } )
484 Записывает в StatelessEmitterData->RendererProperties значение RendererProperties
485 Перебор — for (UNiagaraRendererProperties* Renderer : RendererProperties)
487   Если (Renderer && Renderer->GetIsEnabled())
489     Вызывает Renderer->CacheFromCompiledData(StatelessEmitterData->ParticleDataSetCompiledData.Get())
493 Обновляет StatelessEmitterData->bCanEverExecute операцией &= с NiagaraStatelessInternal::IsValid(*StatelessEmitterData)
494 Обновляет StatelessEmitterData->bCanEverExecute операцией &= с IsAllowedByScalability()
497 Вызывает ResolveScalabilitySettings()
501 Если (StatelessEmitterData->bCanEverExecute)
503   Если (EnumHasAnyFlags(StatelessEmitterData->FeatureMask, ENiagaraStatelessFeatureMask::ExecuteCPU))
505     Записывает в StatelessEmitterData->ParticleSimExecData значение new NiagaraStateless::FParticleSimulationExecData(*StatelessEmitterData->ParticleDataSetCompiledData.Get())
508   Объявляет — FNiagaraStatelessEmitterDataBuildContext EmitterBuildContext(*StatelessEmitterData);
509   Объявляет — FNiagaraStatelessShaderParametersBuilder ShaderParametersBuilder;
510   Вызывает ShaderParametersBuilder.AddParameterNestedStruct<NiagaraStateless::FCommonShaderParameters>()
512   Перебор — for (const UNiagaraStatelessModule* Module : Modules)
514     Вызывает EmitterBuildContext.PreModuleBuild(ShaderParametersBuilder.GetParametersStructSize())
515     Вызывает Module->BuildShaderParameters(ShaderParametersBuilder)
516     Вызывает Module->BuildEmitterData(EmitterBuildContext)
518   Записывает в StatelessEmitterData->bModulesHaveRendererBindings значение StatelessEmitterData->RendererBindings.Num() > 0
521   Ветка препроцессора — #if WITH_EDITOR
524     Вызывает CacheParameterCollectionReferences()
526   Вызывает StatelessEmitterData->BoundParameterCollections.Reset(CachedParameterCollectionReferences.Num())
527   Перебор — for (UNiagaraParameterCollection* ParameterCollection : CachedParameterCollectionReferences)
529     Если (ParameterCollection)
531       Вызывает StatelessEmitterData->BoundParameterCollections.Add(ParameterCollection)
537   Объявляет — UNiagaraStatelessModule_InitializeParticle* InitializeParticleModule = nullptr;
538   Если (StatelessEmitterData->EmitterTemplate)
540     Вызывает Modules.FindItemByClass(&InitializeParticleModule)
541     Если (ensure(InitializeParticleModule))
543       Записывает в StatelessEmitterData->LifetimeRange значение EmitterBuildContext.ConvertDistributionToRange(InitializeParticleModule->LifetimeDistribution, 0.0f)
545       Если ((StatelessEmitterData->LifetimeRange.Min <= 0.0f) && (StatelessEmitterData->LifetimeRange.Max <= 0.0f) && StatelessEmitterData->LifetimeRange.ParameterOffset == INDEX_NONE)
547         Записывает в StatelessEmitterData->bCanEverExecute значение false
553   Вызывает EmitterBuildContext.ConvertDistributionToRange(StatelessEmitterData->EmitterState.LoopDuration, 0.0f)
554   Вызывает EmitterBuildContext.ConvertDistributionToRange(StatelessEmitterData->EmitterState.LoopDelay, 0.0f)
555   Перебор — for ( const FNiagaraStatelessSpawnInfo& SpawnInfo : StatelessEmitterData->SpawnInfos )
557     Если (SpawnInfo.Type == ENiagaraStatelessSpawnInfoType::Rate)
559       Вызывает EmitterBuildContext.ConvertDistributionToRange(SpawnInfo.Rate, 0.0f)
561     Иначе
563       Вызывает EmitterBuildContext.ConvertDistributionToRange(SpawnInfo.Amount, 0)
565     Вызывает EmitterBuildContext.ConvertDistributionToRange(SpawnInfo.SpawnProbability, 0.0f)
566     Вызывает EmitterBuildContext.ConvertDistributionToRange(SpawnInfo.LoopCountLimit, 0)
571   Перебор — for (UNiagaraRendererProperties* Renderer : RendererProperties )
573     Если (Renderer && Renderer->GetIsEnabled())
575       Вызывает Renderer->PopulateRequiredBindings(StatelessEmitterData->RendererBindings)
580   Если (StatelessEmitterData->SimTarget == ENiagaraSimTarget::CPUSim && !EnumHasAnyFlags(StatelessEmitterData->FeatureMask, ENiagaraStatelessFeatureMask::ExecuteCPU))
582     Записывает в StatelessEmitterData->bCanEverExecute значение false
```

<a id="sym-376228"></a>

## UNiagaraStatelessEmitter::CacheFromCompiledData::__anon1566344e0602

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 478 · function

```
UNiagaraStatelessEmitter::CacheFromCompiledData::__anon1566344e0602(const FNiagaraStatelessSpawnInfo& SpawnInfo)
```

Лямбда AST · строки 478–480

```
477 Захват лямбды — [this]
479 Возвращает SpawnInfo.IsValid(EmitterState.LoopDuration.Max)
```

<a id="sym-376229"></a>

## UNiagaraStatelessEmitter::ComputeSimTarget

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 587 · function

```
ENiagaraSimTarget UNiagaraStatelessEmitter::ComputeSimTarget() const
```

AST · строки 587–600

```
589 Перебор — for (UNiagaraRendererProperties* Renderer : RendererProperties)
591   Если (Renderer && Renderer->GetIsEnabled())
593     Если (Renderer->IsSimTargetSupported(ENiagaraSimTarget::GPUComputeSim) == false)
595       Возвращает ENiagaraSimTarget::CPUSim
599 Возвращает ENiagaraSimTarget::GPUComputeSim
```

<a id="sym-376230"></a>

## UNiagaraStatelessEmitter::BuildCompiledDataSet

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 602 · function

```
void UNiagaraStatelessEmitter::BuildCompiledDataSet()
```

AST · строки 602–704

```
604 Ветка препроцессора — #if WITH_EDITORONLY_DATA
605   Вызывает ParticleDataSetCompiledData.Empty()
606   Записывает в ParticleDataSetCompiledData.SimTarget значение StatelessEmitterData->SimTarget
608   Если (EmitterTemplate)
611     Объявляет — TArray<FNiagaraVariableBase> AvailableVariables;
612     Вызывает AvailableVariables.Append(EmitterTemplate->GetImplicitVariables())
614     Перебор — for (UNiagaraStatelessModule* Module : Modules)
616       Если (Module->IsModuleEnabled())
618         Вызывает Module->GetOutputVariables(AvailableVariables, UNiagaraStatelessModule::EVariableFilter::Used)
623     Объявляет — TConstArrayView<FNiagaraVariableBase> ShaderOutputVariables = EmitterTemplate->GetShaderOutputVariables();
624     Если (EnumHasAnyFlags(StatelessEmitterData->FeatureMask, ENiagaraStatelessFeatureMask::ExecuteGPU))
626       Цикл — for (auto it=AvailableVariables.CreateIterator(); it; ++it)
628         Если (!ShaderOutputVariables.Contains(*it))
630           Вызывает UE_LOGF(LogNiagara, Log, "Removed variable '%ls' for emitter '%ls' as it's not part of the output components", *it->GetName().ToString(), *GetFullName())
631           Вызывает it.RemoveCurrent()
637     Если (bForceOutputAllAttributes)
639       Перебор — for (const FNiagaraVariableBase& Variable : AvailableVariables)
641         Вызывает ParticleDataSetCompiledData.Variables.Emplace(Variable)
645     Иначе
647       Вызывает ForEachEnabledRenderer( [this, &AvailableVariables](UNiagaraRendererProperties* RendererProps) { if (AvailableVariables.Num() == 0) { return; } for (FNiagaraVariableBase BoundAttribute : RendererProps->GetBoundAttributes()) { // Edge condition with UniqueID which does not contain the Particle namespace from Ribbon Renderer BoundAttribute.RemoveRootNamespace(FNiagaraConstants::ParticleAttributeNamespaceString); const int32 Index = AvailableVariables.IndexOfByKey(BoundAttribute); if (Index != INDEX_NONE) { AvailableVariables.RemoveAtSwap(Index, EAllowShrinking::No); ParticleDataSetCompiledData.Variables.Emplace(BoundAttribute); if (AvailableVariables.Num() == 0) { return; } } } } )
674       Если (bForceOutputUniqueID)
676         Если (AvailableVariables.Contains(FNiagaraStatelessGlobals::Get().UniqueIDVariable))
678           Вызывает ParticleDataSetCompiledData.Variables.Emplace(FNiagaraStatelessGlobals::Get().UniqueIDVariable)
684     Вызывает ParticleDataSetCompiledData.BuildLayout()
687     Вызывает ShaderOutputVariableOffsets.Empty(ShaderOutputVariables.Num())
688     Перебор — for (const FNiagaraVariableBase& OutputVariable : ShaderOutputVariables)
690       Если (OutputVariable.GetType() == FNiagaraTypeDefinition::GetIntDef())
692         Вызывает ShaderOutputVariableOffsets.Add(NiagaraStatelessInternal::GetDataSetIntOffset(ParticleDataSetCompiledData, OutputVariable))
694       Иначе
696         Вызывает ShaderOutputVariableOffsets.Add(NiagaraStatelessInternal::GetDataSetFloatOffset(ParticleDataSetCompiledData, OutputVariable))
699     Вызывает ShaderOutputVariableOffsets.Shrink()
702 Записывает в StatelessEmitterData->ParticleDataSetCompiledData значение MakeShared<FNiagaraDataSetCompiledData>(ParticleDataSetCompiledData)
703 Записывает в StatelessEmitterData->ShaderOutputVariableOffsets значение ShaderOutputVariableOffsets
```

<a id="sym-376231"></a>

## UNiagaraStatelessEmitter::BuildCompiledDataSet::__anon1566344e0702

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 649 · function

```
UNiagaraStatelessEmitter::BuildCompiledDataSet::__anon1566344e0702(UNiagaraRendererProperties* RendererProps)
```

Лямбда AST · строки 649–671

```
648 Захват лямбды — [this, &AvailableVariables]
650 Если (AvailableVariables.Num() == 0)
652   Завершает вызов без значения
655 Перебор — for (FNiagaraVariableBase BoundAttribute : RendererProps->GetBoundAttributes())
658   Вызывает BoundAttribute.RemoveRootNamespace(FNiagaraConstants::ParticleAttributeNamespaceString)
660   Объявляет — const int32 Index = AvailableVariables.IndexOfByKey(BoundAttribute);
661   Если (Index != INDEX_NONE)
663     Вызывает AvailableVariables.RemoveAtSwap(Index, EAllowShrinking::No)
664     Вызывает ParticleDataSetCompiledData.Variables.Emplace(BoundAttribute)
665     Если (AvailableVariables.Num() == 0)
667       Завершает вызов без значения
```

<a id="sym-376232"></a>

## UNiagaraStatelessEmitter::ResolveScalabilitySettings

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 706 · function

```
void UNiagaraStatelessEmitter::ResolveScalabilitySettings()
```

AST · строки 706–733

```
708 Объявляет — const float DefaultSpawnCountScale = 1.0f;
709 Записывает в StatelessEmitterData->SpawnCountScale значение DefaultSpawnCountScale
711 Если (UNiagaraSystem* OwnerSystem = GetTypedOuter<UNiagaraSystem>())
713   Если (UNiagaraEffectType* ActualEffectType = OwnerSystem->GetEffectType())
715     Объявляет — const FNiagaraEmitterScalabilitySettings& ScalabilitySettings = ActualEffectType->GetActiveEmitterScalabilitySettings();
716     Если (ScalabilitySettings.bScaleSpawnCount)
718       Записывает в StatelessEmitterData->SpawnCountScale значение ScalabilitySettings.SpawnCountScale
723 Перебор — for (FNiagaraEmitterScalabilityOverride& Override : ScalabilityOverrides.Overrides)
725   Если (Override.Platforms.IsActive())
727     Если (Override.bOverrideSpawnCountScale)
729       Записывает в StatelessEmitterData->SpawnCountScale значение Override.bScaleSpawnCount ? Override.SpawnCountScale : DefaultSpawnCountScale
```

<a id="sym-376233"></a>

## UNiagaraStatelessEmitter::AllocateShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 735 · function

```
NiagaraStateless::FCommonShaderParameters * UNiagaraStatelessEmitter::AllocateShaderParameters(const FNiagaraStatelessSpaceTransforms & SpaceTransforms,const FNiagaraParameterStore & RendererBindings) const
```

AST · строки 735–765

```
738 Объявляет — const FShaderParametersMetadata* ShaderParametersMetadata = StatelessEmitterData->GetShaderParametersMetadata();
739 Объявляет — const int32 ShaderParametersSize = ShaderParametersMetadata->GetSize();
740 Объявляет — void* UntypedShaderParameters = FMemory::Malloc(ShaderParametersSize, SHADER_PARAMETER_STRUCT_ALIGNMENT);
741 Вызывает FMemory::Memset(UntypedShaderParameters, 0, ShaderParametersSize)
744 Объявляет — FNiagaraStatelessSetShaderParameterContext SetShaderParametersContext( SpaceTransforms, RendererBindings.GetParameterDataArray(), StatelessEmitterData->BuiltData, StatelessEmitterData->SharedBuiltData, StatelessEmitterData->SharedBuiltDataOffsets, ShaderParametersMetadata, static_cast<uint8*>(UntypedShaderParameters) );
754 Объявляет — NiagaraStateless::FCommonShaderParameters* CommonParameters = SetShaderParametersContext.GetParameterNestedStruct<NiagaraStateless::FCommonShaderParameters>();
756 Перебор — for (UNiagaraStatelessModule* Module : Modules)
758   Вызывает Module->SetShaderParameters(SetShaderParametersContext)
762 Вызывает GetEmitterTemplate()->SetShaderParameters(static_cast<uint8*>(UntypedShaderParameters), StatelessEmitterData->ShaderOutputVariableOffsets)
764 Возвращает CommonParameters
```

<a id="sym-376234"></a>

## UNiagaraStatelessEmitter::IsAllowedByScalability

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 767 · function

```
bool UNiagaraStatelessEmitter::IsAllowedByScalability() const
```

Возвращает результат Platforms.IsActive без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 767–770

```
769 Возвращает Platforms.IsActive()
```

<a id="sym-376235"></a>

## UNiagaraStatelessEmitter::SetEmitterTemplate

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 773 · function

```
void UNiagaraStatelessEmitter::SetEmitterTemplate(UNiagaraStatelessEmitterTemplate * Template)
```

AST · строки 773–784

```
775 Объявляет — FNiagaraSystemUpdateContext UpdateContext;
776 Вызывает UpdateContext.SetDestroyOnAdd(true)
777 Если (UNiagaraSystem* Owner = GetTypedOuter<UNiagaraSystem>())
779   Вызывает UpdateContext.Add(Owner, true)
782 Записывает в EmitterTemplate значение Template
783 Вызывает PostTemplateChanged()
```

<a id="sym-376236"></a>

## UNiagaraStatelessEmitter::AddRenderer

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 786 · function

```
void UNiagaraStatelessEmitter::AddRenderer(UNiagaraRendererProperties * Renderer,FGuid EmitterVersion)
```

AST · строки 786–820

```
788 Объявляет — FNiagaraSystemUpdateContext UpdateContext;
789 Вызывает UpdateContext.SetDestroyOnAdd(true)
790 Если (UNiagaraSystem* Owner = GetTypedOuter<UNiagaraSystem>())
792   Вызывает UpdateContext.Add(Owner, true)
795 Вызывает Modify()
796 Записывает в Renderer->OuterEmitterVersion значение EmitterVersion
797 Вызывает RendererProperties.Add(Renderer)
798 Ветка препроцессора — #if WITH_EDITOR
800   Если (UNiagaraRendererProperties* RendererCDO = Renderer->GetClass()->GetDefaultObject<UNiagaraRendererProperties>())
802     Цикл — for (TFieldIterator<FStructProperty> PropIt(Renderer->GetClass()); PropIt; ++PropIt)
804       Объявляет — FStructProperty* StructProp = *PropIt;
805       Если (!StructProp || !StructProp->Struct || !StructProp->Struct->IsChildOf(FNiagaraVariableAttributeBinding::StaticStruct()))
807         Переходит к следующей итерации — continue;
809       Объявляет — FNiagaraVariableAttributeBinding* ParameterBinding = StructProp->ContainerPtrToValuePtr<FNiagaraVariableAttributeBinding>(Renderer);
810       Если ( ParameterBinding->GetBindingSourceMode() == ENiagaraBindingSource::ExplicitEmitter )
812         Объявляет — FNiagaraVariableAttributeBinding* ParameterBindingDefault = StructProp->ContainerPtrToValuePtr<FNiagaraVariableAttributeBinding>(RendererCDO);
813         Записывает в *ParameterBinding значение *ParameterBindingDefault
818   Вызывает OnRenderersChangedDelegate.Broadcast()
```

<a id="sym-376237"></a>

## UNiagaraStatelessEmitter::RemoveRenderer

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 822 · function

```
void UNiagaraStatelessEmitter::RemoveRenderer(UNiagaraRendererProperties * Renderer,FGuid EmitterVersion)
```

AST · строки 822–840

```
824 Объявляет — FNiagaraSystemUpdateContext UpdateContext;
825 Вызывает UpdateContext.SetDestroyOnAdd(true)
826 Если (UNiagaraSystem* Owner = GetTypedOuter<UNiagaraSystem>())
828   Вызывает UpdateContext.Add(Owner, true)
831 Вызывает Modify()
833 Вызывает RendererProperties.Remove(Renderer)
834 Ветка препроцессора — #if WITH_EDITOR
837   Вызывает OnRenderersChangedDelegate.Broadcast()
```

<a id="sym-376238"></a>

## UNiagaraStatelessEmitter::MoveRenderer

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 842 · function

```
void UNiagaraStatelessEmitter::MoveRenderer(UNiagaraRendererProperties * Renderer,int32 NewIndex,FGuid EmitterVersion)
```

AST · строки 842–866

```
845 Объявляет — int32 CurrentIndex = RendererProperties.IndexOfByKey(Renderer);
846 Если (CurrentIndex == INDEX_NONE || CurrentIndex == NewIndex || !RendererProperties.IsValidIndex(NewIndex))
848   Завершает вызов без значения
851 Объявляет — FNiagaraSystemUpdateContext UpdateContext;
852 Вызывает UpdateContext.SetDestroyOnAdd(true)
853 Если (UNiagaraSystem* Owner = GetTypedOuter<UNiagaraSystem>())
855   Вызывает UpdateContext.Add(Owner, true)
858 Вызывает Modify()
859 Вызывает RendererProperties.RemoveAt(CurrentIndex)
860 Вызывает RendererProperties.Insert(Renderer, NewIndex)
861 Ветка препроцессора — #if WITH_EDITOR
863   Вызывает OnRenderersChangedDelegate.Broadcast()
```

<a id="sym-376239"></a>

## UNiagaraStatelessEmitter::AddSpawnInfo

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 868 · function

```
FNiagaraStatelessSpawnInfo & UNiagaraStatelessEmitter::AddSpawnInfo()
```

Границы Ctags · строки 868–878

```
870 Объявляет — FNiagaraSystemUpdateContext UpdateContext;
871 Вызывает UpdateContext.SetDestroyOnAdd(true)
872 Если (UNiagaraSystem* Owner = GetTypedOuter<UNiagaraSystem>())
874   Вызывает UpdateContext.Add(Owner, true)
877 Возвращает SpawnInfos.AddDefaulted_GetRef()
```

<a id="sym-376240"></a>

## UNiagaraStatelessEmitter::RemoveSpawnInfoBySourceId

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 880 · function

```
void UNiagaraStatelessEmitter::RemoveSpawnInfoBySourceId(FGuid & InSourceIdToRemove)
```

AST · строки 880–890

```
882 Объявляет — FNiagaraSystemUpdateContext UpdateContext;
883 Вызывает UpdateContext.SetDestroyOnAdd(true)
884 Если (UNiagaraSystem* Owner = GetTypedOuter<UNiagaraSystem>())
886   Вызывает UpdateContext.Add(Owner, true)
889 Вызывает SpawnInfos.RemoveAll([InSourceIdToRemove](const FNiagaraStatelessSpawnInfo& SpawnInfo) { return SpawnInfo.SourceId == InSourceIdToRemove; })
```

<a id="sym-376241"></a>

## UNiagaraStatelessEmitter::RemoveSpawnInfoBySourceId::__anon1566344e0802

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 889 · function

```
UNiagaraStatelessEmitter::RemoveSpawnInfoBySourceId::__anon1566344e0802(const FNiagaraStatelessSpawnInfo& SpawnInfo)
```

Лямбда AST · строки 889–889

```
889 Захват лямбды — [InSourceIdToRemove]
889 Возвращает SpawnInfo.SourceId == InSourceIdToRemove
```

<a id="sym-376242"></a>

## UNiagaraStatelessEmitter::IndexOfSpawnInfoBySourceId

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 892 · function

```
int32 UNiagaraStatelessEmitter::IndexOfSpawnInfoBySourceId(const FGuid & InSourceId)
```

AST · строки 892–895

```
894 Возвращает SpawnInfos.IndexOfByPredicate([InSourceId](const FNiagaraStatelessSpawnInfo& SpawnInfo) { return SpawnInfo.SourceId == InSourceId; })
```

<a id="sym-376243"></a>

## UNiagaraStatelessEmitter::IndexOfSpawnInfoBySourceId::__anon1566344e0902

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 894 · function

```
UNiagaraStatelessEmitter::IndexOfSpawnInfoBySourceId::__anon1566344e0902(const FNiagaraStatelessSpawnInfo& SpawnInfo)
```

Лямбда AST · строки 894–894

```
894 Захват лямбды — [InSourceId]
894 Возвращает SpawnInfo.SourceId == InSourceId
```

<a id="sym-376244"></a>

## UNiagaraStatelessEmitter::FindSpawnInfoBySourceId

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 897 · function

```
FNiagaraStatelessSpawnInfo * UNiagaraStatelessEmitter::FindSpawnInfoBySourceId(const FGuid & InSourceId)
```

AST · строки 897–900

```
899 Возвращает SpawnInfos.FindByPredicate([InSourceId](const FNiagaraStatelessSpawnInfo& SpawnInfo) { return SpawnInfo.SourceId == InSourceId; })
```

<a id="sym-376245"></a>

## UNiagaraStatelessEmitter::FindSpawnInfoBySourceId::__anon1566344e0a02

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 899 · function

```
UNiagaraStatelessEmitter::FindSpawnInfoBySourceId::__anon1566344e0a02(const FNiagaraStatelessSpawnInfo& SpawnInfo)
```

Лямбда AST · строки 899–899

```
899 Захват лямбды — [InSourceId]
899 Возвращает SpawnInfo.SourceId == InSourceId
```

<a id="sym-376246"></a>

## UNiagaraStatelessEmitter::GetSpawnInfoByIndex

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 902 · function

```
FNiagaraStatelessSpawnInfo * UNiagaraStatelessEmitter::GetSpawnInfoByIndex(int32 Index)
```

AST · строки 902–910

```
904 Объявляет — FNiagaraStatelessSpawnInfo* SpawnInfo = nullptr;
905 Если (Index >= 0 && Index < SpawnInfos.Num())
907   Записывает в SpawnInfo значение &SpawnInfos[Index]
909 Возвращает SpawnInfo
```

<a id="sym-376247"></a>

## UNiagaraStatelessEmitter::GetModule

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 912 · function

```
UNiagaraStatelessModule * UNiagaraStatelessEmitter::GetModule(UClass * Class) const
```

AST · строки 912–922

```
914 Перебор — for (UNiagaraStatelessModule* Module : Modules)
916   Если (Module && Module->GetClass() == Class)
918     Возвращает Module
921 Возвращает nullptr
```

<a id="sym-376248"></a>

## UNiagaraStatelessEmitter::CreateAsDuplicate

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 924 · function

```
UNiagaraStatelessEmitter * UNiagaraStatelessEmitter::CreateAsDuplicate(FName InDuplicateName,UNiagaraSystem & InDuplicateOwnerSystem) const
```

AST · строки 924–931

```
926 Объявляет — UNiagaraStatelessEmitter* NewEmitter = Cast<UNiagaraStatelessEmitter>(StaticDuplicateObject(this, &InDuplicateOwnerSystem));
927 Вызывает NewEmitter->ClearFlags(RF_Standalone | RF_Public)
928 Вызывает NewEmitter->SetUniqueEmitterName(InDuplicateName.GetPlainNameString())
930 Возвращает NewEmitter
```

<a id="sym-376249"></a>

## UNiagaraStatelessEmitter::DrawModuleDebug

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitter.cpp, строка 933 · function

```
void UNiagaraStatelessEmitter::DrawModuleDebug(UWorld * World,const FTransform & LocalToWorld) const
```

AST · строки 933–944

```
935 Объявляет — FNiagaraStatelessDrawDebugContext DrawDebugContext(World, LocalToWorld, true/*bLocalSpace*/);
937 Перебор — for (const UNiagaraStatelessModule* Module : Modules)
939   Если (Module->IsDebugDrawEnabled())
941     Вызывает Module->DrawDebug(DrawDebugContext)
```

<a id="sym-376250"></a>

## FNiagaraStatelessEmitterData::~FNiagaraStatelessEmitterData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterData.cpp, строка 10 · function

```
FNiagaraStatelessEmitterData::~FNiagaraStatelessEmitterData()
```

AST · строки 10–20

```
12 Вызывает check(IsInRenderingThread())
13 Вызывает StaticDataBufferGpu.Release()
15 Если (ParticleSimExecData)
17   Операция — delete ParticleSimExecData
18   Записывает в ParticleSimExecData значение nullptr
```

<a id="sym-376251"></a>

## FNiagaraStatelessEmitterData::InitRenderResources

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterData.cpp, строка 22 · function

```
void FNiagaraStatelessEmitterData::InitRenderResources()
```

AST · строки 22–34

```
24 Вызывает ENQUEUE_RENDER_COMMAND(InitNiagaraStatelessEmitterData) ( [this](FRHICommandListImmediate& RHICmdList) { StaticDataBufferGpu.Initialize(RHICmdList, TEXT("NiagaraStatelessEmitterData_StaticDataBuffer"), StaticDataBufferCpu.Num(), EBufferUsageFlags::Static); void* BufferData = RHICmdList.LockBuffer(StaticDataBufferGpu.Buffer, 0, StaticDataBufferGpu.NumBytes, RLM_WriteOnly); FMemory::Memcpy(BufferData, StaticDataBufferCpu.GetData(), StaticDataBufferGpu.NumBytes); RHICmdList.UnlockBuffer(StaticDataBufferGpu.Buffer); } )
```

<a id="sym-376252"></a>

## FNiagaraStatelessEmitterData::InitRenderResources::__anonc6f79d880102

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterData.cpp, строка 27 · function

```
FNiagaraStatelessEmitterData::InitRenderResources::__anonc6f79d880102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 27–32

```
26 Захват лямбды — [this]
28 Вызывает StaticDataBufferGpu.Initialize(RHICmdList, TEXT("NiagaraStatelessEmitterData_StaticDataBuffer"), StaticDataBufferCpu.Num(), EBufferUsageFlags::Static)
29 Объявляет — void* BufferData = RHICmdList.LockBuffer(StaticDataBufferGpu.Buffer, 0, StaticDataBufferGpu.NumBytes, RLM_WriteOnly);
30 Вызывает FMemory::Memcpy(BufferData, StaticDataBufferCpu.GetData(), StaticDataBufferGpu.NumBytes)
31 Вызывает RHICmdList.UnlockBuffer(StaticDataBufferGpu.Buffer)
```

<a id="sym-376253"></a>

## FNiagaraStatelessEmitterData::GetShader

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterData.cpp, строка 36 · function

```
TShaderRef<NiagaraStateless::FSimulationShader> FNiagaraStatelessEmitterData::GetShader() const
```

AST · строки 36–43

```
38 Если (FApp::CanEverRender() && EmitterTemplate)
40   Возвращает EmitterTemplate->GetSimulationShader()
42 Возвращает TShaderRef<NiagaraStateless::FSimulationShader>()
```

<a id="sym-376254"></a>

## FNiagaraStatelessEmitterData::GetShaderParametersMetadata

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterData.cpp, строка 45 · function

```
const FShaderParametersMetadata * FNiagaraStatelessEmitterData::GetShaderParametersMetadata() const
```

AST · строки 45–49

```
47 Вызывает check(EmitterTemplate)
48 Возвращает EmitterTemplate->GetShaderParametersMetadata()
```

<a id="sym-376255"></a>

## FNiagaraStatelessEmitterData::CalculateActiveParticles

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterData.cpp, строка 62 · function

```
uint32 FNiagaraStatelessEmitterData::CalculateActiveParticles(int32 InRandomSeed,TConstArrayView<FNiagaraStatelessRuntimeSpawnInfo> RuntimeSpawnInfos,TOptional<float> Age,NiagaraStateless::FSpawnInfoShaderParameters * SpawnParameters) const
```

AST · строки 62–173

```
64 Объявляет — int32 GpuSpawnIndex = 0;
65 Объявляет — uint32 TotalActiveParticles = 0;
67 Ветка препроцессора — #if WITH_EDITOR && WITH_NIAGARA_DEBUG_EMITTER_NAME
68   Объявляет — uint32 AmountOverLimit = 0;
71 Перебор — for (const FNiagaraStatelessRuntimeSpawnInfo& SpawnInfo : RuntimeSpawnInfos)
73   Объявляет — uint32 SpawnInfoTotalParticles = 0;
75   Объявляет — const bool bIsValidForAge = !Age.IsSet() || (Age.GetValue() >= SpawnInfo.SpawnTimeStart && Age.GetValue() < SpawnInfo.SpawnTimeEnd + SpawnInfo.LifetimeMax);
76   Если (bIsValidForAge == false)
78     Переходит к следующей итерации — continue;
81   Объявляет — uint32 NumActive = SpawnInfo.Amount;
82   Объявляет — uint32 ParticleOffset = 0;
83   Объявляет — float SpawnRate = 0.0f;
84   Объявляет — float SpawnTimeStart = SpawnInfo.SpawnTimeStart;
85   Выбор ветви — switch (SpawnInfo.Type)
87     Ветка ENiagaraStatelessSpawnInfoType::Burst
88       Выходит из ближайшего цикла или switch — break;
90     Ветка ENiagaraStatelessSpawnInfoType::Rate
92       Если (Age.IsSet())
94         Объявляет — const uint32 MaxActive = SpawnInfo.Amount;
95         Записывает в ParticleOffset значение FMath::FloorToInt(FMath::Max(Age.GetValue() - SpawnInfo.SpawnTimeStart - SpawnInfo.LifetimeMax, 0.0f) * SpawnInfo.Rate)
96         Записывает в ParticleOffset значение FMath::Min(ParticleOffset, MaxActive)
97         Записывает в NumActive значение FMath::FloorToInt(FMath::Max(Age.GetValue() - SpawnInfo.SpawnTimeStart, 0.0f) * SpawnInfo.Rate)
98         Записывает в NumActive значение FMath::Min(NumActive, MaxActive)
99         Обновляет NumActive операцией -= с ParticleOffset
101       Записывает в SpawnRate значение 1.0f / SpawnInfo.Rate
102       Обновляет SpawnTimeStart операцией += с SpawnRate
103       Выходит из ближайшего цикла или switch — break;
105     Ветка default
106       Вызывает checkNoEntry()
107       Выходит из ближайшего цикла или switch — break;
110   Если (NumActive == 0)
112     Переходит к следующей итерации — continue;
115   Если (GpuSpawnIndex >= NiagaraStateless::MaxGpuSpawnInfos)
117     Ветка препроцессора — #if WITH_EDITOR && WITH_NIAGARA_DEBUG_EMITTER_NAME
118       Операция — ++AmountOverLimit
119       Переходит к следующей итерации — continue;
120       Ветка препроцессора — #else
121         Выходит из ближайшего цикла или switch — break;
125   Если (SpawnParameters)
127     Записывает в GET_SCALAR_ARRAY_ELEMENT(SpawnParameters->SpawnInfo_NumActive, GpuSpawnIndex) значение NumActive
128     Записывает в GET_SCALAR_ARRAY_ELEMENT(SpawnParameters->SpawnInfo_ParticleOffset, GpuSpawnIndex) значение ParticleOffset
129     Записывает в GET_SCALAR_ARRAY_ELEMENT(SpawnParameters->SpawnInfo_UniqueOffset, GpuSpawnIndex) значение SpawnInfo.UniqueOffset
130     Записывает в GET_SCALAR_ARRAY_ELEMENT(SpawnParameters->SpawnInfo_Time, GpuSpawnIndex) значение SpawnTimeStart
131     Записывает в GET_SCALAR_ARRAY_ELEMENT(SpawnParameters->SpawnInfo_Rate, GpuSpawnIndex) значение SpawnRate
132     Записывает в GET_SCALAR_ARRAY_ELEMENT(SpawnParameters->SpawnInfo_Probability, GpuSpawnIndex) значение SpawnInfo.Probability
133     Записывает в GET_SCALAR_ARRAY_ELEMENT(SpawnParameters->SpawnInfo_LifetimeScale, GpuSpawnIndex) значение SpawnInfo.LifetimeMax - SpawnInfo.LifetimeMin
134     Записывает в GET_SCALAR_ARRAY_ELEMENT(SpawnParameters->SpawnInfo_LifetimeBias, GpuSpawnIndex) значение SpawnInfo.LifetimeMin
135     Операция — ++GpuSpawnIndex
137   Обновляет TotalActiveParticles операцией += с NumActive
140 Ветка препроцессора — #if WITH_EDITOR && WITH_NIAGARA_DEBUG_EMITTER_NAME
141   Если (AmountOverLimit > 0)
143     Вызывает GEngine->AddOnScreenDebugMessage( uint64(this), 1.f, FColor::White, *FString::Printf( TEXT("Stateless Simulation (%s:%s) has overflowed spawn infos (%d of %d), this can result in flickering / missing particles.  Reduce the number of spawn infos / loop time / particle age / increase code limit to fix."), *DebugSimulationName.ToString(), *DebugEmitterName.ToString(), NiagaraStateless::MaxGpuSpawnInfos + AmountOverLimit, NiagaraStateless::MaxGpuSpawnInfos ) )
157 Если (SpawnParameters)
159   Цикл с условием — while (GpuSpawnIndex < NiagaraStateless::MaxGpuSpawnInfos)
161     Записывает в GET_SCALAR_ARRAY_ELEMENT(SpawnParameters->SpawnInfo_NumActive, GpuSpawnIndex) значение 0
162     Записывает в GET_SCALAR_ARRAY_ELEMENT(SpawnParameters->SpawnInfo_ParticleOffset, GpuSpawnIndex) значение 0
163     Записывает в GET_SCALAR_ARRAY_ELEMENT(SpawnParameters->SpawnInfo_UniqueOffset, GpuSpawnIndex) значение 0
164     Записывает в GET_SCALAR_ARRAY_ELEMENT(SpawnParameters->SpawnInfo_Time, GpuSpawnIndex) значение 0.0f
165     Записывает в GET_SCALAR_ARRAY_ELEMENT(SpawnParameters->SpawnInfo_Rate, GpuSpawnIndex) значение 0.0f
166     Записывает в GET_SCALAR_ARRAY_ELEMENT(SpawnParameters->SpawnInfo_Probability, GpuSpawnIndex) значение 0.0f
167     Записывает в GET_SCALAR_ARRAY_ELEMENT(SpawnParameters->SpawnInfo_LifetimeScale, GpuSpawnIndex) значение 0.0f
168     Записывает в GET_SCALAR_ARRAY_ELEMENT(SpawnParameters->SpawnInfo_LifetimeBias, GpuSpawnIndex) значение 0.0f
169     Операция — ++GpuSpawnIndex
172 Возвращает TotalActiveParticles
```

<a id="sym-376256"></a>

## NiagaraStatelessEmitterDataBuildContextPrivate::AddStaticData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterDataBuildContext.cpp, строка 14 · function

```
uint32 NiagaraStatelessEmitterDataBuildContextPrivate::AddStaticData(TArray<uint8> & Buffer,const void * Data,uint32 DataSize)
```

AST · строки 14–40

```
16 Если (DataSize == 0)
18   Возвращает 0
21 Объявляет — constexpr uint32 BlockSize = 4;
22 Вызывает check((DataSize % BlockSize) == 0)
24 Объявляет — constexpr bool bDeduplicateData = true;
25 Если (bDeduplicateData)
27   Объявляет — const uint32 iEndOffset = Buffer.Num();
28   Цикл — for (uint32 iOffset = 0; iOffset + DataSize <= iEndOffset; iOffset += BlockSize)
30     Если (FMemory::Memcmp(&Buffer[iOffset], Data, DataSize) == 0)
32       Возвращает iOffset / BlockSize
37 Объявляет — const uint32 OutIndex = Buffer.AddUninitialized(DataSize);
38 Вызывает FMemory::Memcpy(&Buffer[OutIndex], Data, DataSize)
39 Возвращает OutIndex / BlockSize
```

<a id="sym-376257"></a>

## FNiagaraStatelessEmitterDataBuildContext::FNiagaraStatelessEmitterDataBuildContext

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterDataBuildContext.cpp, строка 44 · function

```
FNiagaraStatelessEmitterDataBuildContext::FNiagaraStatelessEmitterDataBuildContext(FNiagaraStatelessEmitterData & InEmitterData)
```

AST · строки 44–48

```
45 Инициализирует — : EmitterData(InEmitterData)
47 Вызывает check(EmitterData.ParticleDataSetCompiledData.IsValid())
```

<a id="sym-376258"></a>

## FNiagaraStatelessEmitterDataBuildContext::~FNiagaraStatelessEmitterDataBuildContext

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterDataBuildContext.cpp, строка 50 · function

```
FNiagaraStatelessEmitterDataBuildContext::~FNiagaraStatelessEmitterDataBuildContext()
```

AST · строки 50–67

```
52 Вызывает EmitterData.Expressions.Shrink()
53 Вызывает EmitterData.BuiltData.Shrink()
54 Вызывает EmitterData.SharedBuiltData.Shrink()
58 Объявляет — constexpr int MinSafeBufferSize = 16;
59 Если (EmitterData.StaticDataBufferCpu.Num() < MinSafeBufferSize)
61   Вызывает EmitterData.StaticDataBufferCpu.AddZeroed(MinSafeBufferSize - EmitterData.StaticDataBufferCpu.Num())
63 Вызывает EmitterData.StaticDataBufferCpu.Shrink()
66 Вызывает EmitterData.InitRenderResources()
```

<a id="sym-376259"></a>

## FNiagaraStatelessEmitterDataBuildContext::PreModuleBuild

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterDataBuildContext.cpp, строка 69 · function

```
void FNiagaraStatelessEmitterDataBuildContext::PreModuleBuild(int32 InShaderParameterOffset)
```

AST · строки 69–74

```
71 Записывает в ModuleBuiltDataOffset значение EmitterData.BuiltData.Num()
72 Записывает в ShaderParameterOffset значение InShaderParameterOffset
73 Операция — ++RandomSeedOffest
```

<a id="sym-376260"></a>

## FNiagaraStatelessEmitterDataBuildContext::AddStaticData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterDataBuildContext.cpp, строка 76 · function

```
uint32 FNiagaraStatelessEmitterDataBuildContext::AddStaticData(TConstArrayView<uint32> StaticData) const
```

AST · строки 76–79

```
78 Возвращает NiagaraStatelessEmitterDataBuildContextPrivate::AddStaticData(EmitterData.StaticDataBufferCpu, StaticData.GetData(), StaticData.GetTypeSize() * StaticData.Num())
```

<a id="sym-376261"></a>

## FNiagaraStatelessEmitterDataBuildContext::AddStaticData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterDataBuildContext.cpp, строка 81 · function

```
uint32 FNiagaraStatelessEmitterDataBuildContext::AddStaticData(TConstArrayView<int32> StaticData) const
```

AST · строки 81–84

```
83 Возвращает NiagaraStatelessEmitterDataBuildContextPrivate::AddStaticData(EmitterData.StaticDataBufferCpu, StaticData.GetData(), StaticData.GetTypeSize() * StaticData.Num())
```

<a id="sym-376262"></a>

## FNiagaraStatelessEmitterDataBuildContext::AddStaticData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterDataBuildContext.cpp, строка 86 · function

```
uint32 FNiagaraStatelessEmitterDataBuildContext::AddStaticData(TConstArrayView<float> StaticData) const
```

AST · строки 86–89

```
88 Возвращает NiagaraStatelessEmitterDataBuildContextPrivate::AddStaticData(EmitterData.StaticDataBufferCpu, StaticData.GetData(), StaticData.GetTypeSize() * StaticData.Num())
```

<a id="sym-376263"></a>

## FNiagaraStatelessEmitterDataBuildContext::AddStaticData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterDataBuildContext.cpp, строка 91 · function

```
uint32 FNiagaraStatelessEmitterDataBuildContext::AddStaticData(TConstArrayView<FVector2f> StaticData) const
```

AST · строки 91–94

```
93 Возвращает NiagaraStatelessEmitterDataBuildContextPrivate::AddStaticData(EmitterData.StaticDataBufferCpu, StaticData.GetData(), StaticData.GetTypeSize() * StaticData.Num())
```

<a id="sym-376264"></a>

## FNiagaraStatelessEmitterDataBuildContext::AddStaticData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterDataBuildContext.cpp, строка 96 · function

```
uint32 FNiagaraStatelessEmitterDataBuildContext::AddStaticData(TConstArrayView<FVector3f> StaticData) const
```

AST · строки 96–99

```
98 Возвращает NiagaraStatelessEmitterDataBuildContextPrivate::AddStaticData(EmitterData.StaticDataBufferCpu, StaticData.GetData(), StaticData.GetTypeSize() * StaticData.Num())
```

<a id="sym-376265"></a>

## FNiagaraStatelessEmitterDataBuildContext::AddStaticData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterDataBuildContext.cpp, строка 101 · function

```
uint32 FNiagaraStatelessEmitterDataBuildContext::AddStaticData(TConstArrayView<FVector4f> StaticData) const
```

AST · строки 101–104

```
103 Возвращает NiagaraStatelessEmitterDataBuildContextPrivate::AddStaticData(EmitterData.StaticDataBufferCpu, StaticData.GetData(), StaticData.GetTypeSize() * StaticData.Num())
```

<a id="sym-376266"></a>

## FNiagaraStatelessEmitterDataBuildContext::AddStaticData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterDataBuildContext.cpp, строка 106 · function

```
uint32 FNiagaraStatelessEmitterDataBuildContext::AddStaticData(TConstArrayView<FLinearColor> StaticData) const
```

AST · строки 106–109

```
108 Возвращает NiagaraStatelessEmitterDataBuildContextPrivate::AddStaticData(EmitterData.StaticDataBufferCpu, StaticData.GetData(), StaticData.GetTypeSize() * StaticData.Num())
```

<a id="sym-376267"></a>

## FNiagaraStatelessEmitterDataBuildContext::AllocateBuiltData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterDataBuildContext.cpp, строка 111 · function

```
void * FNiagaraStatelessEmitterDataBuildContext::AllocateBuiltData(uint32 Size,uint32 Alingment) const
```

AST · строки 111–116

```
113 Объявляет — const int32 Offset = Align(EmitterData.BuiltData.Num(), Alingment);
114 Вызывает EmitterData.BuiltData.AddZeroed(Offset + Size - EmitterData.BuiltData.Num())
115 Возвращает EmitterData.BuiltData.GetData() + Offset
```

<a id="sym-376268"></a>

## FNiagaraStatelessEmitterDataBuildContext::AllocateSharedBuiltData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterDataBuildContext.cpp, строка 118 · function

```
void * FNiagaraStatelessEmitterDataBuildContext::AllocateSharedBuiltData(FName DataName,uint32 Size,uint32 Alingment) const
```

AST · строки 118–128

```
120 Вызывает check(EmitterData.SharedBuiltDataOffsets.ContainsByPredicate([DataName](const TPair<FName, uint32>& Pair) { return Pair.Key == DataName; }) == false)
122 Объявляет — const int32 Offset = Align(EmitterData.SharedBuiltData.Num(), Alingment);
123 Вызывает EmitterData.SharedBuiltData.AddZeroed(Offset + Size - EmitterData.SharedBuiltData.Num())
124 Объявляет — void* NewData = EmitterData.SharedBuiltData.GetData() + Offset;
126 Вызывает EmitterData.SharedBuiltDataOffsets.Emplace(DataName, reinterpret_cast<uintptr_t>(NewData) - reinterpret_cast<uintptr_t>(EmitterData.SharedBuiltData.GetData()))
127 Возвращает NewData
```

<a id="sym-376269"></a>

## FNiagaraStatelessEmitterDataBuildContext::AllocateSharedBuiltData::__anon58e0045d0102

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterDataBuildContext.cpp, строка 120 · function

```
FNiagaraStatelessEmitterDataBuildContext::AllocateSharedBuiltData::__anon58e0045d0102(const TPair<FName, uint32>& Pair)
```

Лямбда AST · строки 120–120

```
120 Захват лямбды — [DataName]
120 Возвращает Pair.Key == DataName
```

<a id="sym-376270"></a>

## FNiagaraStatelessEmitterDataBuildContext::AddRendererBinding

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterDataBuildContext.cpp, строка 130 · function

```
int32 FNiagaraStatelessEmitterDataBuildContext::AddRendererBinding(const FNiagaraVariableBase & Variable) const
```

AST · строки 130–141

```
132 Объявляет — int32 DataOffset = INDEX_NONE;
133 Если (Variable.IsValid())
135   Объявляет — FNiagaraVariable Var(Variable);
136   Вызывает EmitterData.RendererBindings.AddParameter(Var, false, false, &DataOffset)
137   Обновляет DataOffset операцией /= с sizeof(uint32)
140 Возвращает DataOffset
```

<a id="sym-376271"></a>

## FNiagaraStatelessEmitterDataBuildContext::AddRendererBinding

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterDataBuildContext.cpp, строка 143 · function

```
int32 FNiagaraStatelessEmitterDataBuildContext::AddRendererBinding(const FNiagaraParameterBinding & Binding) const
```

AST · строки 143–154

```
145 Объявляет — int32 DataOffset = INDEX_NONE;
146 Если (Binding.ResolvedParameter.IsValid())
148   Объявляет — FNiagaraVariable Var(Binding.ResolvedParameter);
149   Вызывает EmitterData.RendererBindings.AddParameter(Var, false, false, &DataOffset)
150   Обновляет DataOffset операцией /= с sizeof(uint32)
153 Возвращает DataOffset
```

<a id="sym-376272"></a>

## FNiagaraStatelessEmitterDataBuildContext::AddRendererBinding

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterDataBuildContext.cpp, строка 156 · function

```
int32 FNiagaraStatelessEmitterDataBuildContext::AddRendererBinding(const FNiagaraParameterBindingWithValue & Binding) const
```

AST · строки 156–176

```
158 Объявляет — int32 DataOffset = INDEX_NONE;
159 Если (Binding.ResolvedParameter.IsValid())
161   Объявляет — FNiagaraVariable Var(Binding.ResolvedParameter);
162   Вызывает EmitterData.RendererBindings.AddParameter(Var, false, false, &DataOffset)
164   Объявляет — TConstArrayView<uint8> DefaultValue = Binding.GetDefaultValueArray();
165   Если (DefaultValue.Num() > 0)
167     Вызывает check(DataOffset != INDEX_NONE)
168     Вызывает check(DefaultValue.Num() == Var.GetSizeInBytes())
169     Вызывает EmitterData.RendererBindings.SetParameterData(DefaultValue.GetData(), DataOffset, DefaultValue.Num())
172   Обновляет DataOffset операцией /= с sizeof(uint32)
175 Возвращает DataOffset
```

<a id="sym-376273"></a>

## FNiagaraStatelessEmitterDataBuildContext::AddExpression

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterDataBuildContext.cpp, строка 179 · function

```
int32 FNiagaraStatelessEmitterDataBuildContext::AddExpression(const FInstancedStruct & ExpressionStruct) const
```

AST · строки 179–192

```
181 Объявляет — int32 DataOffset = INDEX_NONE;
182 Если (const FNiagaraStatelessExpression* Expression = ExpressionStruct.GetPtr<FNiagaraStatelessExpression>())
184   Объявляет — const FName ExpressionName("__StatelessInternal__.Expression", EmitterData.Expressions.Num());
185   Объявляет — const FNiagaraVariable ExpressionVariable(Expression->GetOutputTypeDef(), ExpressionName);
186   Вызывает EmitterData.RendererBindings.AddParameter(ExpressionVariable, false, false, &DataOffset)
188   Вызывает EmitterData.Expressions.Emplace(DataOffset, Expression->Build(*this))
189   Обновляет DataOffset операцией /= с sizeof(uint32)
191 Возвращает DataOffset
```

<a id="sym-376274"></a>

## FNiagaraStatelessEmitterDataBuildContext::AddParticleSimulationExecSimulate

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterDataBuildContext.cpp, строка 194 · function

```
void FNiagaraStatelessEmitterDataBuildContext::AddParticleSimulationExecSimulate(TFunction<void (const NiagaraStateless::FParticleSimulationContext &)> Func) const
```

AST · строки 194–202

```
196 Если (!EmitterData.ParticleSimExecData)
198   Завершает вызов без значения
201 Вызывает EmitterData.ParticleSimExecData->SimulateFunctions.Emplace(MoveTemp(Func), ModuleBuiltDataOffset, ShaderParameterOffset, RandomSeedOffest)
```

<a id="sym-376275"></a>

## FNiagaraStatelessEmitterDataBuildContext::FindParticleVariableIndex

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterDataBuildContext.cpp, строка 204 · function

```
int32 FNiagaraStatelessEmitterDataBuildContext::FindParticleVariableIndex(const FNiagaraVariableBase & Variable) const
```

Возвращает результат EmitterData.ParticleDataSetCompiledData->Variables.IndexOfByKey с аргументами Variable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает EmitterData.ParticleDataSetCompiledData->Variables.IndexOfByKey(Variable)
```

<a id="sym-376276"></a>

## NiagaraStatelessEmitterInstancePrivate::EvaluateDistribution

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 26 · function

```
float NiagaraStatelessEmitterInstancePrivate::EvaluateDistribution(const FNiagaraDistributionRangeFloat & Distribution,FRandomStream & RandomStream,const FNiagaraParameterStore & ParameterStore,const float DefaultValue)
```

AST · строки 26–41

```
28 Если (Distribution.IsBinding())
30   Возвращает Distribution.ParameterBinding.IsValid() ? ParameterStore.GetParameterValueOrDefault(Distribution.ParameterBinding, DefaultValue) : DefaultValue
32 Иначе
32   Если (Distribution.IsExpression())
34     Вызывает check(Distribution.ParameterExpression.Get<FNiagaraStatelessExpression>().GetOutputTypeDef() == FNiagaraTypeDefinition::GetFloatDef())
35     Объявляет — float ExpressionValue = DefaultValue;
36     Вызывает Distribution.ParameterExpression.Get<FNiagaraStatelessExpression>().Evaluate(FNiagaraStatelessExpression::FEvaluateContext(ParameterStore), &ExpressionValue)
37     Возвращает ExpressionValue
39 Объявляет — const float Fraction = RandomStream.GetFraction();
40 Возвращает ((Distribution.Max - Distribution.Min) * Fraction) + Distribution.Min
```

<a id="sym-376277"></a>

## NiagaraStatelessEmitterInstancePrivate::EvaluateDistribution

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 43 · function

```
int32 NiagaraStatelessEmitterInstancePrivate::EvaluateDistribution(const FNiagaraDistributionRangeInt & Distribution,FRandomStream & RandomStream,const FNiagaraParameterStore & ParameterStore,const int32 DefaultValue)
```

AST · строки 43–57

```
45 Если (Distribution.IsBinding())
47   Возвращает Distribution.ParameterBinding.IsValid() ? ParameterStore.GetParameterValueOrDefault(Distribution.ParameterBinding, DefaultValue) : DefaultValue
49 Иначе
49   Если (Distribution.IsExpression())
51     Вызывает check(Distribution.ParameterExpression.Get<FNiagaraStatelessExpression>().GetOutputTypeDef() == FNiagaraTypeDefinition::GetIntDef())
52     Объявляет — int32 ExpressionValue = DefaultValue;
53     Вызывает Distribution.ParameterExpression.Get<FNiagaraStatelessExpression>().Evaluate(FNiagaraStatelessExpression::FEvaluateContext(ParameterStore), &ExpressionValue)
54     Возвращает ExpressionValue
56 Возвращает RandomStream.RandRange(Distribution.Min, Distribution.Max)
```

<a id="sym-376278"></a>

## NiagaraStatelessEmitterInstancePrivate::EvaluateLifetime

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 59 · function

```
bool NiagaraStatelessEmitterInstancePrivate::EvaluateLifetime(const FNiagaraStatelessRangeFloat & Distribution,FRandomStream & RandomStream,const FNiagaraParameterStore & ParameterStore,float & OutMin,float & OutMax)
```

AST · строки 59–72

```
61 Если (Distribution.ParameterOffset != INDEX_NONE)
63   Записывает в OutMin значение ParameterStore.GetParameterValueFromOffset<float>(Distribution.ParameterOffset * sizeof(int32))
64   Записывает в OutMax значение OutMin
66 Иначе
68   Записывает в OutMin значение Distribution.Min
69   Записывает в OutMax значение Distribution.Max
71 Возвращает (OutMin > 0.0f) || (OutMax > 0.0f)
```

<a id="sym-376279"></a>

## NiagaraStatelessEmitterInstancePrivate::SetShaderParameterTransforms

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 74 · function

```
void NiagaraStatelessEmitterInstancePrivate::SetShaderParameterTransforms(const FNiagaraStatelessSpaceTransforms & Transforms,NiagaraStateless::FCommonShaderParameters * ShaderParameters)
```

AST · строки 74–80

```
76 Записывает в ShaderParameters->Common_LocalToWorldScale значение Transforms.GetLocalToWorld().GetScale3D()
77 Записывает в ShaderParameters->Common_ToSimulationRotations[int(ENiagaraCoordinateSpace::Simulation)] значение Transforms.GetTransform(ENiagaraCoordinateSpace::Simulation, ENiagaraCoordinateSpace::Simulation).GetRotation()
78 Записывает в ShaderParameters->Common_ToSimulationRotations[int(ENiagaraCoordinateSpace::World)] значение Transforms.GetTransform(ENiagaraCoordinateSpace::World, ENiagaraCoordinateSpace::Simulation).GetRotation()
79 Записывает в ShaderParameters->Common_ToSimulationRotations[int(ENiagaraCoordinateSpace::Local)] значение Transforms.GetTransform(ENiagaraCoordinateSpace::Local, ENiagaraCoordinateSpace::Simulation).GetRotation()
```

<a id="sym-376280"></a>

## NiagaraStateless::FEmitterInstance_RT::GetDataToRender

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 83 · function

```
FNiagaraDataBuffer * NiagaraStateless::FEmitterInstance_RT::GetDataToRender(FRHICommandListBase & RHICmdList,bool bIsLowLatencyTranslucent) const
```

Границы Ctags · строки 83–86

```
85 Возвращает ComputeManager ? ComputeManager->GetDataBuffer(RHICmdList, uintptr_t(this), this) : nullptr
```

<a id="sym-376281"></a>

## FNiagaraStatelessEmitterInstance::FNiagaraStatelessEmitterInstance

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 88 · function

```
FNiagaraStatelessEmitterInstance::FNiagaraStatelessEmitterInstance(FNiagaraSystemInstance * InParentSystemInstance)
```

AST · строки 88–96

```
89 Инициализирует — : Super(InParentSystemInstance)
92 Записывает в bLocalSpace значение true
93 Записывает в SimTarget значение ENiagaraSimTarget::GPUComputeSim
94 Записывает в bNeedsPartialDepthTexture значение false
95 Записывает в ParticleDataSet значение new FNiagaraDataSet()
```

<a id="sym-376282"></a>

## FNiagaraStatelessEmitterInstance::~FNiagaraStatelessEmitterInstance

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 98 · function

```
FNiagaraStatelessEmitterInstance::~FNiagaraStatelessEmitterInstance()
```

AST · строки 98–121

```
101 Вызывает UnbindParameters(false)
103 Объявляет — NiagaraStateless::FEmitterInstance_RT* RenderThreadData = RenderThreadDataPtr.Release();
104 Если (RenderThreadData || ParticleDataSet)
106   Вызывает ENQUEUE_RENDER_COMMAND(FReleaseStatelessEmitter)( [RenderThreadData, ParticleDataSet=ParticleDataSet](FRHICommandListImmediate& RHICmdList) { if (RenderThreadData != nullptr) { delete RenderThreadData; } if (ParticleDataSet != nullptr ) { delete ParticleDataSet; } } )
119   Записывает в ParticleDataSet значение nullptr
```

<a id="sym-376283"></a>

## FNiagaraStatelessEmitterInstance::~FNiagaraStatelessEmitterInstance::__anon29a1cf830102

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 108 · function

```
FNiagaraStatelessEmitterInstance::~FNiagaraStatelessEmitterInstance::__anon29a1cf830102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 108–117

```
107 Захват лямбды — [RenderThreadData, ParticleDataSet=ParticleDataSet]
109 Если (RenderThreadData != nullptr)
111   Операция — delete RenderThreadData
113 Если (ParticleDataSet != nullptr )
115   Операция — delete ParticleDataSet
```

<a id="sym-376284"></a>

## FNiagaraStatelessEmitterInstance::Init

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 123 · function

```
void FNiagaraStatelessEmitterInstance::Init(int32 InEmitterIndex)
```

AST · строки 123–183

```
125 Вызывает Super::Init(InEmitterIndex)
128 Вызывает InitEmitterData()
129 Если (!bCanEverExecute)
131   Записывает в InternalExecutionState значение ENiagaraExecutionState::Disabled
132   Записывает в ExecutionState значение InternalExecutionState
133   Завершает вызов без значения
137 Записывает в RandomSeed значение EmitterData->RandomSeed + ParentSystemInstance->GetRandomSeedOffset()
138 Если (!EmitterData->bDeterministic)
140   Обновляет RandomSeed операцией ^= с FPlatformTime::Cycles()
142 Вызывает RandomStream.Initialize(RandomSeed)
146 Вызывает ParticleDataSet->Init(EmitterData->ParticleDataSetCompiledData.Get())
149 Записывает в RendererBindings значение EmitterData->RendererBindings
151 Вызывает EmitterTransforms.InitializeTransforms(IsLocalSpace(), FTransform3f(ParentSystemInstance->GetWorldTransform()))
154 Если (SimTarget == ENiagaraSimTarget::CPUSim)
156   Вызывает ShaderParameters.Reset(WeakStatelessEmitter->AllocateShaderParameters(EmitterTransforms, RendererBindings))
157   Записывает в ShaderParameters->Common_RandomSeed значение RandomSeed
158   Вызывает NiagaraStatelessEmitterInstancePrivate::SetShaderParameterTransforms(EmitterTransforms, ShaderParameters.Get())
160 Иначе
162   Вызывает RenderThreadDataPtr.Reset(new NiagaraStateless::FEmitterInstance_RT())
163   Записывает в RenderThreadDataPtr->EmitterData значение EmitterData
164   Записывает в RenderThreadDataPtr->RandomSeed значение RandomSeed
165   Записывает в RenderThreadDataPtr->Age значение 0.0f
166   Записывает в RenderThreadDataPtr->DeltaTime значение 0.0f
167   Записывает в RenderThreadDataPtr->ExecutionState значение ENiagaraExecutionState::Active
168   Вызывает RenderThreadDataPtr->ShaderParameters.Reset(WeakStatelessEmitter->AllocateShaderParameters(EmitterTransforms, RendererBindings))
169   Записывает в RenderThreadDataPtr->ShaderParameters->Common_RandomSeed значение RandomSeed
170   Вызывает NiagaraStatelessEmitterInstancePrivate::SetShaderParameterTransforms(EmitterTransforms, RenderThreadDataPtr->ShaderParameters.Get())
172   Вызывает ENQUEUE_RENDER_COMMAND(FInitStatelessEmitter)( [RenderThreadData=RenderThreadDataPtr.Get(), ComputeInterface = ParentSystemInstance->GetComputeDispatchInterface()](FRHICommandListImmediate& RHICmdList) { RenderThreadData->ComputeManager = &ComputeInterface->GetOrCreateDataManager<FNiagaraStatelessComputeManager>(); } )
179   Записывает в GPUDataBufferInterfaces значение RenderThreadDataPtr.Get()
182 Записывает в bNeedsEmitterStateInit значение true
```

<a id="sym-376285"></a>

## FNiagaraStatelessEmitterInstance::Init::__anon29a1cf830202

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 174 · function

```
FNiagaraStatelessEmitterInstance::Init::__anon29a1cf830202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 174–176

```
173 Захват лямбды — [RenderThreadData=RenderThreadDataPtr.Get(), ComputeInterface = ParentSystemInstance->GetComputeDispatchInterface()]
175 Записывает в RenderThreadData->ComputeManager значение &ComputeInterface->GetOrCreateDataManager<FNiagaraStatelessComputeManager>()
```

<a id="sym-376286"></a>

## FNiagaraStatelessEmitterInstance::ResetSimulation

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 185 · function

```
void FNiagaraStatelessEmitterInstance::ResetSimulation(bool bKillExisting)
```

AST · строки 185–250

```
187 Если (!bCanEverExecute)
189   Завершает вызов без значения
192 Если (bKillExisting)
194   Вызывает SpawnInfos.Empty()
196   Записывает в UniqueIndexOffset значение 0
197   Если (!EmitterData->bDeterministic)
199     Обновляет RandomSeed операцией ^= с FPlatformTime::Cycles()
202 Иначе
204   Перебор — for (FNiagaraStatelessRuntimeSpawnInfo& SpawnInfo : SpawnInfos)
206     Обновляет SpawnInfo.SpawnTimeStart операцией -= с Age
207     Обновляет SpawnInfo.SpawnTimeEnd операцией -= с Age
210 Вызывает ActiveSpawnRates.Empty()
211 Записывает в bSpawnInfosDirty значение true
213 Вызывает RandomStream.Initialize(RandomSeed)
215 Записывает в Age значение 0.0f
216 Записывает в bEmitterEnabled_CNC значение bEmitterEnabled_GT
218 Записывает в bNeedsEmitterStateInit значение true
220 Записывает в InternalExecutionState значение ENiagaraExecutionState::Active
221 Записывает в ExecutionState значение InternalExecutionState
222 Записывает в ScalabilityState значение ENiagaraExecutionStateManagement::Awaken
224 Если (SimTarget == ENiagaraSimTarget::CPUSim)
226   Если (ShaderParameters.IsValid())
228     Записывает в ShaderParameters->Common_RandomSeed значение RandomSeed
231 Иначе
233   Если (NiagaraStateless::FEmitterInstance_RT* RenderThreadData = RenderThreadDataPtr.Get())
235     Вызывает ENQUEUE_RENDER_COMMAND(UpdateStatelessAge)( [RenderThreadData, RandomSeed_RT=RandomSeed](FRHICommandListImmediate& RHICmdList) { RenderThreadData->Age = 0.0f; RenderThreadData->DeltaTime = 0.0f; RenderThreadData->ExecutionState = ENiagaraExecutionState::Active; RenderThreadData->RandomSeed = RandomSeed_RT; if (RenderThreadData->ShaderParameters.IsValid()) { RenderThreadData->ShaderParameters->Common_RandomSeed = RandomSeed_RT; } } )
```

<a id="sym-376287"></a>

## FNiagaraStatelessEmitterInstance::ResetSimulation::__anon29a1cf830302

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 237 · function

```
FNiagaraStatelessEmitterInstance::ResetSimulation::__anon29a1cf830302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 237–246

```
236 Захват лямбды — [RenderThreadData, RandomSeed_RT=RandomSeed]
238 Записывает в RenderThreadData->Age значение 0.0f
239 Записывает в RenderThreadData->DeltaTime значение 0.0f
240 Записывает в RenderThreadData->ExecutionState значение ENiagaraExecutionState::Active
241 Записывает в RenderThreadData->RandomSeed значение RandomSeed_RT
242 Если (RenderThreadData->ShaderParameters.IsValid())
244   Записывает в RenderThreadData->ShaderParameters->Common_RandomSeed значение RandomSeed_RT
```

<a id="sym-376288"></a>

## FNiagaraStatelessEmitterInstance::SetEmitterEnable

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 252 · function

```
void FNiagaraStatelessEmitterInstance::SetEmitterEnable(bool bNewEnableState)
```

Выполняет присваивание bEmitterEnabled_GT из bNewEnableState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 252–255

```
254 Записывает в bEmitterEnabled_GT значение bNewEnableState
```

<a id="sym-376289"></a>

## FNiagaraStatelessEmitterInstance::HandleCompletion

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 257 · function

```
bool FNiagaraStatelessEmitterInstance::HandleCompletion(bool bForce)
```

AST · строки 257–278

```
259 Объявляет — bool bIsComplete = IsComplete();
260 Если (!bIsComplete && bForce)
262   Записывает в InternalExecutionState значение ENiagaraExecutionState::Complete
263   Записывает в ExecutionState значение InternalExecutionState
264   Записывает в bIsComplete значение true
266   Если (NiagaraStateless::FEmitterInstance_RT* RenderThreadData = RenderThreadDataPtr.Get())
268     Вызывает ENQUEUE_RENDER_COMMAND(CompleteStatelessEmitter)( [RenderThreadData](FRHICommandListImmediate& RHICmdList) { RenderThreadData->ExecutionState = ENiagaraExecutionState::Complete; } )
277 Возвращает bIsComplete
```

<a id="sym-376290"></a>

## FNiagaraStatelessEmitterInstance::HandleCompletion::__anon29a1cf830402

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 270 · function

```
FNiagaraStatelessEmitterInstance::HandleCompletion::__anon29a1cf830402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 270–272

```
269 Захват лямбды — [RenderThreadData]
271 Записывает в RenderThreadData->ExecutionState значение ENiagaraExecutionState::Complete
```

<a id="sym-376291"></a>

## FNiagaraStatelessEmitterInstance::GetNumParticles

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 280 · function

```
int32 FNiagaraStatelessEmitterInstance::GetNumParticles() const
```

AST · строки 280–283

```
282 Возвращает bCanEverExecute && (SpawnInfos.Num() > 0) ? EmitterData->CalculateActiveParticles(RandomSeed, SpawnInfos, Age) : 0
```

<a id="sym-376292"></a>

## FNiagaraStatelessEmitterInstance::GetRenderers

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 285 · function

```
TConstArrayView<UNiagaraRendererProperties * > FNiagaraStatelessEmitterInstance::GetRenderers() const
```

AST · строки 285–288

```
287 Возвращает EmitterData ? EmitterData->RendererProperties : TConstArrayView<UNiagaraRendererProperties*>()
```

<a id="sym-376293"></a>

## FNiagaraStatelessEmitterInstance::BindParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 290 · function

```
void FNiagaraStatelessEmitterInstance::BindParameters(bool bExternalOnly)
```

AST · строки 290–302

```
292 Если (!RendererBindings.IsEmpty())
294   Если (ParentSystemInstance)
296     Вызывает ParentSystemInstance->BindToParameterStore(RendererBindings)
298     Объявляет — const FNiagaraParameterCollectionResolver ParameterCollectionResolver = ParentSystemInstance->CreateParameterCollectionResolver();
299     Вызывает ParameterCollectionResolver.BindCollections(MakeArrayView(EmitterData->BoundParameterCollections), RendererBindings)
```

<a id="sym-376294"></a>

## FNiagaraStatelessEmitterInstance::UnbindParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 304 · function

```
void FNiagaraStatelessEmitterInstance::UnbindParameters(bool bExternalOnly)
```

AST · строки 304–316

```
306 Если (!RendererBindings.IsEmpty())
308   Если (ParentSystemInstance)
310     Вызывает ParentSystemInstance->UnbindFromParameterStore(RendererBindings)
312     Объявляет — const FNiagaraParameterCollectionResolver ParameterCollectionResolver = ParentSystemInstance->CreateParameterCollectionResolver();
313     Вызывает ParameterCollectionResolver.UnbindCollections(MakeArrayView(EmitterData->BoundParameterCollections), RendererBindings)
```

<a id="sym-376295"></a>

## FNiagaraStatelessEmitterInstance::RebindParameterCollection

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 318 · function

```
void FNiagaraStatelessEmitterInstance::RebindParameterCollection(UNiagaraParameterCollectionInstance * OldCollection,UNiagaraParameterCollectionInstance * NewCollection)
```

AST · строки 318–332

```
320 Если (RendererBindings.IsEmpty() || !ParentSystemInstance)
322   Завершает вызов без значения
325 Если (!EmitterData->BoundParameterCollections.Contains(OldCollection->GetParent()))
327   Завершает вызов без значения
330 Вызывает OldCollection->GetParameterStore().Unbind(&RendererBindings)
331 Вызывает NewCollection->GetParameterStore().Bind(&RendererBindings)
```

<a id="sym-376296"></a>

## FNiagaraStatelessEmitterInstance::ShouldTick

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 334 · function

```
bool FNiagaraStatelessEmitterInstance::ShouldTick() const
```

Результат определяет оператор <= для левого операнда InternalExecutionState и правого операнда ENiagaraExecutionState::Inactive.

AST · строки 334–337

```
336 Возвращает InternalExecutionState <= ENiagaraExecutionState::Inactive
```

<a id="sym-376297"></a>

## FNiagaraStatelessEmitterInstance::Tick

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 339 · function

```
void FNiagaraStatelessEmitterInstance::Tick(float DeltaSeconds)
```

AST · строки 339–355

```
341 Объявляет — const bool bForceParametersUpdate = bNeedsEmitterStateInit;
342 Если ( bNeedsEmitterStateInit )
344   Записывает в bNeedsEmitterStateInit значение false
345   Вызывает InitEmitterState()
346   Вызывает InitSpawnInfos(0.0f)
349 Обновляет Age операцией += с DeltaSeconds
351 Вызывает TickSpawnInfos()
352 Вызывает TickEmitterState()
353 Вызывает CalculateBounds()
354 Вызывает UpdateSimulationData(DeltaSeconds, bForceParametersUpdate)
```

<a id="sym-376298"></a>

## FNiagaraStatelessEmitterInstance::InitEmitterState

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 357 · function

```
void FNiagaraStatelessEmitterInstance::InitEmitterState()
```

AST · строки 357–386

```
359 Объявляет — using namespace NiagaraStatelessEmitterInstancePrivate;
361 Объявляет — const FNiagaraEmitterStateData& EmitterState = EmitterData->EmitterState;
362 Записывает в LoopCount значение 0
364 Записывает в CurrentLoopDelay значение 0.0f
365 Если (EmitterState.bLoopDelayEnabled)
367   Записывает в CurrentLoopDelay значение EvaluateDistribution(EmitterState.LoopDelay, RandomStream, RendererBindings, DefaultLoopDelay)
368   Записывает в CurrentLoopDelay значение FMath::Max(CurrentLoopDelay, 0.0f)
370 Записывает в CurrentLoopAgeStart значение 0.0f
372 Если (EmitterState.LoopBehavior == ENiagaraLoopBehavior::Once && EmitterState.LoopDurationMode == ENiagaraLoopDurationMode::Infinite)
376   Объявляет — constexpr float LongDuration = 60.0f * 60.0f * 24.0f;
377   Записывает в CurrentLoopDuration значение LongDuration
378   Записывает в CurrentLoopAgeEnd значение LongDuration
380 Иначе
382   Записывает в CurrentLoopDuration значение EvaluateDistribution(EmitterState.LoopDuration, RandomStream, RendererBindings, DefaultLoopDuration)
383   Записывает в CurrentLoopDuration значение FMath::Max(CurrentLoopDuration, DefaultLoopDuration)
384   Записывает в CurrentLoopAgeEnd значение CurrentLoopAgeStart + CurrentLoopDelay + CurrentLoopDuration
```

<a id="sym-376299"></a>

## FNiagaraStatelessEmitterInstance::TickEmitterState

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 388 · function

```
void FNiagaraStatelessEmitterInstance::TickEmitterState()
```

AST · строки 388–535

```
390 Объявляет — using namespace NiagaraStatelessEmitterInstancePrivate;
394 Объявляет — const ENiagaraExecutionState ParentExecutionState = ParentSystemInstance ? ParentSystemInstance->GetActualExecutionState() : ENiagaraExecutionState::Complete;
395 Если (ParentExecutionState > InternalExecutionState)
397   Вызывает SetExecutionStateInternal(ParentExecutionState)
402 Если (InternalExecutionState == ENiagaraExecutionState::Inactive)
404   Если (GetNumParticles() == 0)
406     Вызывает SetExecutionStateInternal(ENiagaraExecutionState::Complete)
411 Если (InternalExecutionState != ENiagaraExecutionState::Active )
413   Завершает вызов без значения
416 Объявляет — const FNiagaraEmitterStateData& EmitterState = EmitterData->EmitterState;
420 Объявляет — ENiagaraExecutionStateManagement RequestedScalabilityState = ENiagaraExecutionStateManagement::Awaken;
421 Если (EmitterState.bEnableVisibilityCulling)
423   Объявляет — const FNiagaraSystemParameters& SystemParameters = ParentSystemInstance->GetSystemParameters();
424   Если (SystemParameters.EngineTimeSinceRendered > EmitterState.VisibilityCullDelay)
426     Записывает в RequestedScalabilityState значение EmitterState.VisibilityCullReaction
430 Если (EmitterState.bEnableDistanceCulling)
432   Объявляет — const float LODDistance = ParentSystemInstance->GetLODDistance();
434   Если (LODDistance > EmitterState.MaxDistance)
436     Записывает в RequestedScalabilityState значение EmitterState.MaxDistanceReaction
438   Иначе
438     Если (LODDistance < EmitterState.MinDistance)
440       Записывает в RequestedScalabilityState значение EmitterState.MinDistanceReaction
445 Если (RequestedScalabilityState != ScalabilityState)
447   Записывает в ExecutionState значение InternalExecutionState
448   Записывает в ScalabilityState значение RequestedScalabilityState
449   Выбор ветви — switch (RequestedScalabilityState)
451     Ветка ENiagaraExecutionStateManagement::Awaken
452       Если (EmitterState.bResetAgeOnAwaken)
454         Вызывает ResetSimulation(false)
456       Выходит из ближайшего цикла или switch — break;
458     Ветка ENiagaraExecutionStateManagement::SleepAndLetParticlesFinish
459     Ветка ENiagaraExecutionStateManagement::KillAfterParticlesFinish
460       Записывает в ExecutionState значение ENiagaraExecutionState::Inactive
461       Вызывает CropSpawnInfos()
462       Выходит из ближайшего цикла или switch — break;
464     Ветка ENiagaraExecutionStateManagement::SleepAndClearParticles
465       Записывает в ExecutionState значение ENiagaraExecutionState::Inactive
466       Вызывает KillSpawnInfos()
467       Выходит из ближайшего цикла или switch — break;
469     Ветка ENiagaraExecutionStateManagement::KillImmediately
470       Вызывает SetExecutionStateInternal(ENiagaraExecutionState::Complete)
471       Завершает вызов без значения
476 Выбор ветви — switch (ScalabilityState)
478   Ветка ENiagaraExecutionStateManagement::KillAfterParticlesFinish
479     Если ( GetNumParticles() == 0 )
481       Вызывает SetExecutionStateInternal(ENiagaraExecutionState::Complete)
482       Завершает вызов без значения
484     Выходит из ближайшего цикла или switch — break;
489 Если ( Age >= CurrentLoopAgeEnd )
492   Если (EmitterState.LoopBehavior == ENiagaraLoopBehavior::Once)
494     Вызывает SetExecutionStateInternal(ENiagaraExecutionState::Inactive)
497   Иначе
500     Тело цикла — do
502       Операция — ++LoopCount
503       Если (EmitterState.LoopBehavior == ENiagaraLoopBehavior::Multiple && LoopCount >= EmitterState.LoopCount)
505         Вызывает SetExecutionStateInternal(ENiagaraExecutionState::Inactive)
506         Выходит из ближайшего цикла или switch — break;
509       Если (EmitterState.bRecalculateDurationEachLoop)
511         Записывает в CurrentLoopDuration значение EvaluateDistribution(EmitterState.LoopDuration, RandomStream, RendererBindings, DefaultLoopDuration)
512         Записывает в CurrentLoopDuration значение FMath::Max(CurrentLoopDuration, DefaultLoopDuration)
515       Если (EmitterState.bLoopDelayEnabled)
517         Если (EmitterState.bDelayFirstLoopOnly)
519           Записывает в CurrentLoopDelay значение 0.0f
521         Иначе
521           Если (EmitterState.bRecalculateDelayEachLoop)
523             Записывает в CurrentLoopDelay значение EvaluateDistribution(EmitterState.LoopDelay, RandomStream, RendererBindings, DefaultLoopDelay)
524             Записывает в CurrentLoopDelay значение FMath::Max(CurrentLoopDelay, 0.0f)
528       Записывает в CurrentLoopAgeStart значение CurrentLoopAgeEnd
529       Записывает в CurrentLoopAgeEnd значение CurrentLoopAgeStart + CurrentLoopDelay + CurrentLoopDuration
531       Вызывает InitSpawnInfosForLoop(CurrentLoopAgeStart)
500     Условие продолжения — (Age >= CurrentLoopAgeEnd)
```

<a id="sym-376300"></a>

## FNiagaraStatelessEmitterInstance::CalculateBounds

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 537 · function

```
void FNiagaraStatelessEmitterInstance::CalculateBounds()
```

AST · строки 537–553

```
539 Вызывает CachedBounds.Init()
540 Объявляет — FRWScopeLock ScopeLock(FixedBoundsGuard, SLT_ReadOnly);
541 Если (FixedBounds.IsValid)
543   Записывает в CachedBounds значение FixedBounds
545 Иначе
545   Если (CachedSystemFixedBounds.IsValid)
547     Записывает в CachedBounds значение CachedSystemFixedBounds
549   Иначе
551     Записывает в CachedBounds значение EmitterData->FixedBounds
```

<a id="sym-376301"></a>

## FNiagaraStatelessEmitterInstance::UpdateSimulationData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 555 · function

```
void FNiagaraStatelessEmitterInstance::UpdateSimulationData(float DeltaSeconds,bool bForceParametersUpdate)
```

AST · строки 555–667

```
557 Объявляет — using namespace NiagaraStateless;
560 Объявляет — bool bNeedsShaderParametersUpdate = false;
561 Объявляет — bool bNeedsParametersUpdate = bForceParametersUpdate;
562 Если (RendererBindings.GetParametersDirty())
564   Перебор — for (const TPair<int32, FInstancedStruct>& ExpressionMapping : EmitterData->Expressions)
566     Объявляет — const FNiagaraStatelessExpression& Expression = ExpressionMapping.Value.Get<FNiagaraStatelessExpression>();
567     Объявляет — uint8* ValueDestination = RendererBindings.GetMutableParameterData(ExpressionMapping.Key, Expression.GetOutputTypeDef());
568     Вызывает Expression.Evaluate(FNiagaraStatelessExpression::FEvaluateContext(RendererBindings), ValueDestination)
570   Вызывает RendererBindings.Tick()
572   Если (EmitterData->bModulesHaveRendererBindings)
574     Записывает в bNeedsShaderParametersUpdate значение true
575     Записывает в bNeedsParametersUpdate значение true
580 Объявляет — const FTransform3f ParentTransform = FTransform3f(ParentSystemInstance->GetWorldTransform());
581 Обновляет bNeedsShaderParametersUpdate операцией |= с EmitterTransforms.UpdateTransforms(ParentTransform)
584 Если (SimTarget == ENiagaraSimTarget::CPUSim)
586   Если (bNeedsShaderParametersUpdate)
588     Вызывает ShaderParameters.Reset(WeakStatelessEmitter->AllocateShaderParameters(EmitterTransforms, RendererBindings))
589     Записывает в ShaderParameters->Common_RandomSeed значение RandomSeed
590     Вызывает NiagaraStatelessEmitterInstancePrivate::SetShaderParameterTransforms(EmitterTransforms, ShaderParameters.Get())
593   Объявляет — FNiagaraDataBuffer& DataBuffer = ParticleDataSet->BeginSimulate();
595   Объявляет — FParticleSimulationContext ParticleSimulation(EmitterData.Get(), ShaderParameters.Get(), RendererBindings.GetParameterDataArray());
596   Вызывает ParticleSimulation.Simulate(RandomSeed, Age, DeltaSeconds, SpawnInfos, &DataBuffer)
598   Вызывает ParticleDataSet->EndSimulate()
601 Иначе
601   Если ( FEmitterInstance_RT* RenderThreadData = RenderThreadDataPtr.Get() )
603     Операция — struct FDataForRenderThread { float Age = 0.0f; ENiagaraExecutionState ExecutionState = ENiagaraExecutionState::Disabled; FCommonShaderParameters* ShaderParameters = nullptr; bool bHasBindingBufferData = false; TArray<uint8> BindingBufferData; bool bHasSpawnInfoData = false; TArray<FNiagaraStatelessRuntimeSpawnInfo> SpawnInfos; }
617     Объявляет — FDataForRenderThread DataForRenderThread;
618     Записывает в DataForRenderThread.Age значение Age
619     Записывает в DataForRenderThread.ExecutionState значение InternalExecutionState
621     Если (bNeedsParametersUpdate)
623       Записывает в DataForRenderThread.bHasBindingBufferData значение true
624       Записывает в DataForRenderThread.BindingBufferData значение RendererBindings.GetParameterDataArray()
625       Вызывает check((DataForRenderThread.BindingBufferData.Num() % sizeof(uint32)) == 0)
628     Если (bNeedsShaderParametersUpdate)
630       Записывает в DataForRenderThread.ShaderParameters значение WeakStatelessEmitter->AllocateShaderParameters(EmitterTransforms, RendererBindings)
631       Записывает в DataForRenderThread.ShaderParameters->Common_RandomSeed значение RandomSeed
632       Вызывает NiagaraStatelessEmitterInstancePrivate::SetShaderParameterTransforms(EmitterTransforms, DataForRenderThread.ShaderParameters)
635     Если (bSpawnInfosDirty)
637       Записывает в DataForRenderThread.bHasSpawnInfoData значение true
638       Записывает в DataForRenderThread.SpawnInfos значение SpawnInfos
639       Записывает в bSpawnInfosDirty значение false
642     Вызывает ENQUEUE_RENDER_COMMAND(UpdateStatelessAge)( [RenderThreadData, EmitterData=MoveTemp(DataForRenderThread)](FRHICommandListImmediate& RHICmdList) mutable { RenderThreadData->DeltaTime = FMath::Max(EmitterData.Age - RenderThreadData->Age, 0.0f); RenderThreadData->Age = EmitterData.Age; RenderThreadData->ExecutionState = EmitterData.ExecutionState; if (EmitterData.ShaderParameters) { RenderThreadData->ShaderParameters.Reset(EmitterData.ShaderParameters); } if (EmitterData.bHasBindingBufferData) { RenderThreadData->bBindingBufferDirty = true; RenderThreadData->BindingBufferData = MoveTemp(EmitterData.BindingBufferData); } if (EmitterData.bHasSpawnInfoData) { RenderThreadData->SpawnInfos = MoveTemp(EmitterData.SpawnInfos); } } )
```

<a id="sym-376302"></a>

## FNiagaraStatelessEmitterInstance::UpdateSimulationData::__anon29a1cf830502

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 644 · function

```
FNiagaraStatelessEmitterInstance::UpdateSimulationData::__anon29a1cf830502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 644–664

```
643 Захват лямбды — [RenderThreadData, EmitterData=MoveTemp(DataForRenderThread)]
645 Записывает в RenderThreadData->DeltaTime значение FMath::Max(EmitterData.Age - RenderThreadData->Age, 0.0f)
646 Записывает в RenderThreadData->Age значение EmitterData.Age
647 Записывает в RenderThreadData->ExecutionState значение EmitterData.ExecutionState
649 Если (EmitterData.ShaderParameters)
651   Вызывает RenderThreadData->ShaderParameters.Reset(EmitterData.ShaderParameters)
654 Если (EmitterData.bHasBindingBufferData)
656   Записывает в RenderThreadData->bBindingBufferDirty значение true
657   Записывает в RenderThreadData->BindingBufferData значение MoveTemp(EmitterData.BindingBufferData)
660 Если (EmitterData.bHasSpawnInfoData)
662   Записывает в RenderThreadData->SpawnInfos значение MoveTemp(EmitterData.SpawnInfos)
```

<a id="sym-376303"></a>

## FNiagaraStatelessEmitterInstance::InitSpawnInfos

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 669 · function

```
void FNiagaraStatelessEmitterInstance::InitSpawnInfos(float InitializationAge)
```

AST · строки 669–693

```
671 Объявляет — using namespace NiagaraStatelessEmitterInstancePrivate;
674 Если (!bEmitterEnabled_GT || (ScalabilityState != ENiagaraExecutionStateManagement::Awaken))
676   Завершает вызов без значения
679 Перебор — for (const FNiagaraStatelessSpawnInfo& SpawnInfo : EmitterData->SpawnInfos)
681   Если (SpawnInfo.Type == ENiagaraStatelessSpawnInfoType::Rate)
683     Объявляет — FActiveSpawnRate& ActiveSpawnRate = ActiveSpawnRates.AddDefaulted_GetRef();
684     Записывает в ActiveSpawnRate.SpawnRate значение SpawnInfo.Rate
685     Если (SpawnInfo.bSpawnProbabilityEnabled)
687       Записывает в ActiveSpawnRate.SpawnProbability значение SpawnInfo.SpawnProbability
692 Вызывает InitSpawnInfosForLoop(InitializationAge)
```

<a id="sym-376304"></a>

## FNiagaraStatelessEmitterInstance::InitSpawnInfosForLoop

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 695 · function

```
void FNiagaraStatelessEmitterInstance::InitSpawnInfosForLoop(float InitializationAge)
```

AST · строки 695–844

```
697 Объявляет — using namespace NiagaraStatelessEmitterInstancePrivate;
700 Если (!bEmitterEnabled_GT || (ScalabilityState != ENiagaraExecutionStateManagement::Awaken))
702   Завершает вызов без значения
706 Перебор — for (FActiveSpawnRate& SpawnInfo : ActiveSpawnRates)
709   Объявляет — float SpawnProbability = 1.0f;
710   Если (SpawnInfo.SpawnProbability.IsSet())
712     Записывает в SpawnProbability значение EvaluateDistribution(SpawnInfo.SpawnProbability.GetValue(), RandomStream, RendererBindings, DefaultSpawnProbability)
713     Записывает в SpawnProbability значение FMath::Clamp(SpawnProbability, 0.0f, 1.0f)
714     Если (FMath::IsNearlyZero(SpawnProbability))
716       Переходит к следующей итерации — continue;
720   Объявляет — const float SpawnRate = EvaluateDistribution(SpawnInfo.SpawnRate, RandomStream, RendererBindings, DefaultSpawnRate) * EmitterData->SpawnCountScale;
721   Если (SpawnRate <= 0.0f)
723     Переходит к следующей итерации — continue;
726   Объявляет — float LifetimeMin = 0.0f;
727   Объявляет — float LifetimeMax = 0.0f;
728   Если ( EvaluateLifetime(EmitterData->LifetimeRange, RandomStream, RendererBindings, LifetimeMin, LifetimeMax) == false )
730     Переходит к следующей итерации — continue;
733   Объявляет — const float SpawnAgeStart = FMath::Min(InitializationAge + CurrentLoopDelay - SpawnInfo.ResidualSpawnTime, CurrentLoopAgeEnd);
734   Объявляет — const float ActiveDuration = CurrentLoopAgeEnd - SpawnAgeStart;
735   Объявляет — const int32 NumSpawned = FMath::FloorToInt(ActiveDuration * SpawnRate);
736   Объявляет — const float SpawnAgeEnd = SpawnAgeStart + (float(NumSpawned) / SpawnRate);
738   Если ( NumSpawned > 0 )
742     Объявляет — bool bDidAppend = false;
743     Если ( SpawnInfos.Num() > 0 )
745       Объявляет — FNiagaraStatelessRuntimeSpawnInfo& ExistingInfo = SpawnInfos.Last();
746       Если ( (ExistingInfo.Type == ENiagaraStatelessSpawnInfoType::Rate) && (ExistingInfo.Rate == SpawnRate) && (ExistingInfo.SpawnTimeEnd == SpawnAgeStart) && FMath::IsNearlyEqual(ExistingInfo.Probability, SpawnProbability) && FMath::IsNearlyEqual(ExistingInfo.LifetimeMin, LifetimeMin) && FMath::IsNearlyEqual(ExistingInfo.LifetimeMax, LifetimeMax) )
754         Если (ExistingInfo.UniqueOffset + ExistingInfo.Amount == UniqueIndexOffset)
756           Записывает в ExistingInfo.SpawnTimeEnd значение SpawnAgeEnd
757           Обновляет ExistingInfo.Amount операцией += с NumSpawned
758           Записывает в bDidAppend значение true
764     Если (!bDidAppend)
766       Объявляет — FNiagaraStatelessRuntimeSpawnInfo& NewSpawnInfo = SpawnInfos.AddDefaulted_GetRef();
767       Записывает в NewSpawnInfo.Type значение ENiagaraStatelessSpawnInfoType::Rate
768       Записывает в NewSpawnInfo.UniqueOffset значение UniqueIndexOffset
769       Записывает в NewSpawnInfo.SpawnTimeStart значение SpawnAgeStart
770       Записывает в NewSpawnInfo.SpawnTimeEnd значение SpawnAgeEnd
771       Записывает в NewSpawnInfo.Rate значение SpawnRate
772       Записывает в NewSpawnInfo.Amount значение NumSpawned
773       Записывает в NewSpawnInfo.Probability значение SpawnProbability
774       Записывает в NewSpawnInfo.LifetimeMin значение LifetimeMin
775       Записывает в NewSpawnInfo.LifetimeMax значение LifetimeMax
778     Обновляет UniqueIndexOffset операцией += с NumSpawned
779     Записывает в bSpawnInfosDirty значение true
782   Записывает в SpawnInfo.ResidualSpawnTime значение CurrentLoopAgeEnd - SpawnAgeEnd
786 Перебор — for (const FNiagaraStatelessSpawnInfo& SpawnInfo : EmitterData->SpawnInfos)
788   Если (SpawnInfo.Type == ENiagaraStatelessSpawnInfoType::Rate || !SpawnInfo.IsValid(CurrentLoopDuration))
790     Переходит к следующей итерации — continue;
793   Если (SpawnInfo.bLoopCountLimitEnabled)
795     Объявляет — const int32 LoopCountLimit = EvaluateDistribution(SpawnInfo.LoopCountLimit, RandomStream, RendererBindings, DefaultLoopCountLimit);
796     Если (LoopCount >= LoopCountLimit)
798       Переходит к следующей итерации — continue;
802   Если (SpawnInfo.bSpawnProbabilityEnabled)
804     Объявляет — float SpawnProbability = EvaluateDistribution(SpawnInfo.SpawnProbability, RandomStream, RendererBindings, DefaultSpawnProbability);
805     Записывает в SpawnProbability значение FMath::Clamp(SpawnProbability, 0.0f, 1.0f)
806     Если (SpawnProbability < RandomStream.FRand())
808       Переходит к следующей итерации — continue;
812   Объявляет — const int32 UnscaledSpawnAmount = EvaluateDistribution(SpawnInfo.Amount, RandomStream, RendererBindings, DefaultSpawnAmount);
813   Объявляет — const int32 SpawnAmount = UnscaledSpawnAmount > 0 ? FMath::Max(FMath::FloorToInt(float(UnscaledSpawnAmount) * EmitterData->SpawnCountScale), 1) : 0;
814   Если (SpawnAmount <= 0)
816     Переходит к следующей итерации — continue;
819   Объявляет — const float SpawnTime = CurrentLoopAgeStart + CurrentLoopDelay + SpawnInfo.SpawnTime;
820   Если (SpawnTime < InitializationAge)
822     Переходит к следующей итерации — continue;
825   Объявляет — float LifetimeMin = 0.0f;
826   Объявляет — float LifetimeMax = 0.0f;
827   Если ( EvaluateLifetime(EmitterData->LifetimeRange, RandomStream, RendererBindings, LifetimeMin, LifetimeMax) == false )
829     Переходит к следующей итерации — continue;
832   Объявляет — FNiagaraStatelessRuntimeSpawnInfo& NewSpawnInfo = SpawnInfos.AddDefaulted_GetRef();
833   Записывает в NewSpawnInfo.Type значение ENiagaraStatelessSpawnInfoType::Burst
834   Записывает в NewSpawnInfo.UniqueOffset значение UniqueIndexOffset
835   Записывает в NewSpawnInfo.SpawnTimeStart значение SpawnTime
836   Записывает в NewSpawnInfo.SpawnTimeEnd значение SpawnTime
837   Записывает в NewSpawnInfo.Amount значение SpawnAmount
838   Записывает в NewSpawnInfo.LifetimeMin значение LifetimeMin
839   Записывает в NewSpawnInfo.LifetimeMax значение LifetimeMax
841   Обновляет UniqueIndexOffset операцией += с SpawnAmount
842   Записывает в bSpawnInfosDirty значение true
```

<a id="sym-376305"></a>

## FNiagaraStatelessEmitterInstance::TickSpawnInfos

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 846 · function

```
void FNiagaraStatelessEmitterInstance::TickSpawnInfos()
```

AST · строки 846–870

```
848 Объявляет — const bool bNewEmitterEnabled = bEmitterEnabled_GT && (ScalabilityState == ENiagaraExecutionStateManagement::Awaken);
850 Если (bEmitterEnabled_CNC != bNewEmitterEnabled)
852   Записывает в bEmitterEnabled_CNC значение bNewEmitterEnabled
854   Если (bEmitterEnabled_CNC)
856     Вызывает RestartSpawnInfos()
858   Иначе
860     Вызывает CropSpawnInfos()
864 Вызывает SpawnInfos.RemoveAll( [this](const FNiagaraStatelessRuntimeSpawnInfo& SpawnInfo) { return Age >= SpawnInfo.SpawnTimeEnd + SpawnInfo.LifetimeMax; } )
```

<a id="sym-376306"></a>

## FNiagaraStatelessEmitterInstance::TickSpawnInfos::__anon29a1cf830602

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 866 · function

```
FNiagaraStatelessEmitterInstance::TickSpawnInfos::__anon29a1cf830602(const FNiagaraStatelessRuntimeSpawnInfo& SpawnInfo)
```

Лямбда AST · строки 866–868

```
865 Захват лямбды — [this]
867 Возвращает Age >= SpawnInfo.SpawnTimeEnd + SpawnInfo.LifetimeMax
```

<a id="sym-376307"></a>

## FNiagaraStatelessEmitterInstance::CropSpawnInfos

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 872 · function

```
void FNiagaraStatelessEmitterInstance::CropSpawnInfos()
```

AST · строки 872–896

```
874 Если (!SpawnInfos.Num() && !ActiveSpawnRates.Num())
876   Завершает вызов без значения
879 Вызывает ActiveSpawnRates.Empty(SpawnInfos.Num())
881 Цикл — for (auto it = SpawnInfos.CreateIterator(); it; ++it)
883   Объявляет — FNiagaraStatelessRuntimeSpawnInfo& SpawnInfo = *it;
884   Если (SpawnInfo.Type == ENiagaraStatelessSpawnInfoType::Rate)
886     Записывает в SpawnInfo.SpawnTimeEnd значение FMath::Min(SpawnInfo.SpawnTimeEnd, Age)
887     Записывает в SpawnInfo.Amount значение FMath::FloorToInt((SpawnInfo.SpawnTimeEnd - SpawnInfo.SpawnTimeStart) * SpawnInfo.Rate)
889   Если (Age < SpawnInfo.SpawnTimeStart || Age >= SpawnInfo.SpawnTimeEnd + SpawnInfo.LifetimeMax)
891     Вызывает it.RemoveCurrent()
895 Записывает в bSpawnInfosDirty значение true
```

<a id="sym-376308"></a>

## FNiagaraStatelessEmitterInstance::KillSpawnInfos

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 898 · function

```
void FNiagaraStatelessEmitterInstance::KillSpawnInfos()
```

AST · строки 898–908

```
900 Если (!SpawnInfos.Num() && !ActiveSpawnRates.Num())
902   Завершает вызов без значения
905 Вызывает SpawnInfos.Empty()
906 Вызывает ActiveSpawnRates.Empty()
907 Записывает в bSpawnInfosDirty значение true
```

<a id="sym-376309"></a>

## FNiagaraStatelessEmitterInstance::RestartSpawnInfos

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 910 · function

```
void FNiagaraStatelessEmitterInstance::RestartSpawnInfos()
```

Передаёт управление InitSpawnInfos с аргументами Age. Сам вызов записан как отдельная инструкция.

AST · строки 910–913

```
912 Вызывает InitSpawnInfos(Age)
```

<a id="sym-376310"></a>

## FNiagaraStatelessEmitterInstance::SetExecutionStateInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 915 · function

```
void FNiagaraStatelessEmitterInstance::SetExecutionStateInternal(ENiagaraExecutionState RequestedExecutionState)
```

AST · строки 915–950

```
917 Если (InternalExecutionState == RequestedExecutionState)
919   Завершает вызов без значения
922 Выбор ветви — switch (RequestedExecutionState)
924   Ветка ENiagaraExecutionState::Active
925     Вызывает UE_LOGF(LogNiagara, Error, "Lightweight Emitter: Was requested to go Active and we do not supoprt that.")
926     Выходит из ближайшего цикла или switch — break;
928   Ветка ENiagaraExecutionState::Inactive
929     Если (EmitterData->EmitterState.InactiveResponse == ENiagaraEmitterInactiveResponse::Kill)
931       Вызывает KillSpawnInfos()
932       Записывает в InternalExecutionState значение ENiagaraExecutionState::Complete
933       Записывает в ExecutionState значение InternalExecutionState
935     Иначе
937       Вызывает CropSpawnInfos()
938       Записывает в InternalExecutionState значение SpawnInfos.Num() > 0 ? ENiagaraExecutionState::Inactive : ENiagaraExecutionState::Complete
939       Записывает в ExecutionState значение InternalExecutionState
941     Выходит из ближайшего цикла или switch — break;
943   Ветка ENiagaraExecutionState::InactiveClear
944   Ветка ENiagaraExecutionState::Complete
945     Вызывает KillSpawnInfos()
946     Записывает в InternalExecutionState значение ENiagaraExecutionState::Complete
947     Записывает в ExecutionState значение InternalExecutionState
948     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-376311"></a>

## FNiagaraStatelessEmitterInstance::InitEmitterData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 952 · function

```
void FNiagaraStatelessEmitterInstance::InitEmitterData()
```

AST · строки 952–977

```
954 Записывает в bCanEverExecute значение false
955 Записывает в EmitterData значение nullptr
956 Записывает в WeakStatelessEmitter значение nullptr
958 Объявляет — const FNiagaraEmitterHandle& EmitterHandle = GetEmitterHandle();
959 Объявляет — UNiagaraStatelessEmitter* StatelessEmitter = GetEmitterHandle().GetStatelessEmitter();
960 Записывает в WeakStatelessEmitter значение StatelessEmitter
961 Если (!StatelessEmitter)
963   Завершает вызов без значения
965 Записывает в EmitterData значение StatelessEmitter->GetEmitterData()
967 Если (EmitterData != nullptr)
970   Записывает в SimTarget значение EmitterData->SimTarget
971   Записывает в bCanEverExecute значение EmitterData->bCanEverExecute && EmitterHandle.GetIsEnabled()
973 Иначе
975   Записывает в bCanEverExecute значение false
```

<a id="sym-376312"></a>

## FNiagaraStatelessEmitterInstance::EnqueueParticleDataBufferReadback

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 979 · function

```
void FNiagaraStatelessEmitterInstance::EnqueueParticleDataBufferReadback(FNiagaraDataBuffer * DataBuffer,TFunction<void ()> OnReadbackComplete) const
```

AST · строки 979–1015

```
981 Вызывает check(IsInGameThread())
982 Вызывает check(DataBuffer)
985 Вызывает DataBuffer->SetNumInstances(0)
986 Если (!bCanEverExecute || IsComplete())
988   Вызывает OnReadbackComplete()
989   Завершает вызов без значения
993 Если (SimTarget == ENiagaraSimTarget::CPUSim)
995   Если (FNiagaraDataBuffer* CurrentDataBuffer = ParticleDataSet->GetCurrentData())
997     Вызывает CurrentDataBuffer->CopyTo(*DataBuffer, 0, 0, INDEX_NONE)
999   Вызывает OnReadbackComplete()
1002 Иначе
1004   Вызывает ENQUEUE_RENDER_COMMAND(CaptureStatelessForDebugging)( [RenderThreadData=RenderThreadDataPtr.Get(), DataBuffer, OnReadbackComplete_RT=MoveTemp(OnReadbackComplete)](FRHICommandListImmediate& RHICmdList) { if ( RenderThreadData->ComputeManager ) { RenderThreadData->ComputeManager->GenerateDataBufferForDebugging(RHICmdList, DataBuffer, RenderThreadData); } OnReadbackComplete_RT(); } )
```

<a id="sym-376313"></a>

## FNiagaraStatelessEmitterInstance::EnqueueParticleDataBufferReadback::__anon29a1cf830702

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 1006 · function

```
FNiagaraStatelessEmitterInstance::EnqueueParticleDataBufferReadback::__anon29a1cf830702(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1006–1012

```
1005 Захват лямбды — [RenderThreadData=RenderThreadDataPtr.Get(), DataBuffer, OnReadbackComplete_RT=MoveTemp(OnReadbackComplete)]
1007 Если ( RenderThreadData->ComputeManager )
1009   Вызывает RenderThreadData->ComputeManager->GenerateDataBufferForDebugging(RHICmdList, DataBuffer, RenderThreadData)
1011 Вызывает OnReadbackComplete_RT()
```

<a id="sym-376314"></a>

## FNiagaraStatelessEmitterInstance::CaptureForDebugging

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 1017 · function

```
void FNiagaraStatelessEmitterInstance::CaptureForDebugging(FNiagaraDataBuffer * DataBuffer) const
```

AST · строки 1017–1028

```
1019 Объявляет — bool bIsComplete = false;
1021 Вызывает EnqueueParticleDataBufferReadback(DataBuffer, [&bIsComplete]() { bIsComplete = true; } )
1023 Если (bIsComplete == false)
1025   Вызывает FlushRenderingCommands()
1026   Вызывает check(bIsComplete == true)
```

<a id="sym-376315"></a>

## FNiagaraStatelessEmitterInstance::CaptureForDebugging::__anon29a1cf830802

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterInstance.cpp, строка 1021 · function

```
FNiagaraStatelessEmitterInstance::CaptureForDebugging::__anon29a1cf830802()
```

Лямбда AST · строки 1021–1021

```
1021 Захват лямбды — [&bIsComplete]
1021 Записывает в bIsComplete значение true
```

<a id="sym-376316"></a>

## UNiagaraStatelessEmitterTemplate::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterTemplate.cpp, строка 61 · function

```
void UNiagaraStatelessEmitterTemplate::PostInitProperties()
```

AST · строки 61–78

```
63 Вызывает Super::PostInitProperties()
66 Если (GetClass() != UNiagaraStatelessEmitterTemplate::StaticClass())
68   Если (FModuleManager::Get().IsModuleLoaded("Niagara") == false)
70     Вызывает NiagaraStatelessEmitterTemplatePrivate::ObjectsToDeferredInit.Add(this)
72   Иначе
74     Вызывает InitModulesAndAttributes()
75     Вызывает checkf(Modules.Num() != 0, TEXT("StatelessTemplate(%s) has no modules, this is likely a code error"), *GetNameSafe(this))
```

<a id="sym-376317"></a>

## UNiagaraStatelessEmitterTemplate::PostLoad

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterTemplate.cpp, строка 80 · function

```
void UNiagaraStatelessEmitterTemplate::PostLoad()
```

AST · строки 80–84

```
82 Вызывает Super::PostLoad()
83 Вызывает InitModulesAndAttributes()
```

<a id="sym-376318"></a>

## UNiagaraStatelessEmitterTemplate::GetAssetRegistryTags

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterTemplate.cpp, строка 86 · function

```
void UNiagaraStatelessEmitterTemplate::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 86–94

```
88 Объявляет — using namespace NiagaraStatelessEmitterTemplatePrivate;
90 Вызывает Super::GetAssetRegistryTags(Context)
91 Ветка препроцессора — #if WITH_EDITORONLY_DATA
92   Вызывает Context.AddTag(FAssetRegistryTag(NAME_ExposedToLibrary, LexToString(bExposedToLibrary), FAssetRegistryTag::TT_Hidden))
```

<a id="sym-376319"></a>

## UNiagaraStatelessEmitterTemplate::InitCDOPropertiesAfterModuleStartup

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterTemplate.cpp, строка 96 · function

```
void UNiagaraStatelessEmitterTemplate::InitCDOPropertiesAfterModuleStartup()
```

AST · строки 96–107

```
98 Перебор — for (TWeakObjectPtr<UNiagaraStatelessEmitterTemplate>& WeakObject : NiagaraStatelessEmitterTemplatePrivate::ObjectsToDeferredInit)
100   Если (UNiagaraStatelessEmitterTemplate* EmitterObject = WeakObject.Get())
102     Вызывает EmitterObject->InitModulesAndAttributes()
103     Вызывает checkf(EmitterObject->Modules.Num() != 0, TEXT("StatelessTemplate(%s) has no modules, this is likely a code error"), *GetNameSafe(EmitterObject))
106 Вызывает NiagaraStatelessEmitterTemplatePrivate::ObjectsToDeferredInit.Empty()
```

<a id="sym-376320"></a>

## UNiagaraStatelessEmitterTemplate::InitModulesAndAttributes

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterTemplate.cpp, строка 109 · function

```
void UNiagaraStatelessEmitterTemplate::InitModulesAndAttributes()
```

AST · строки 109–116

```
112 Вызывает Modules.RemoveAll([](UClass* ModuleClass) { return ModuleClass == nullptr || !ModuleClass->IsChildOf(UNiagaraStatelessModule::StaticClass()); })
114 Вызывает BuildVariables()
115 Вызывает BuildShaderParameters()
```

<a id="sym-376321"></a>

## UNiagaraStatelessEmitterTemplate::InitModulesAndAttributes::__anon0f6a0b2a0102

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterTemplate.cpp, строка 112 · function

```
UNiagaraStatelessEmitterTemplate::InitModulesAndAttributes::__anon0f6a0b2a0102(UClass* ModuleClass)
```

Лямбда AST · строки 112–112

```
112 Захват лямбды — []
112 Возвращает ModuleClass == nullptr || !ModuleClass->IsChildOf(UNiagaraStatelessModule::StaticClass())
```

<a id="sym-376322"></a>

## UNiagaraStatelessEmitterTemplate::ModifyTemplate

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterTemplate.cpp, строка 119 · function

```
void UNiagaraStatelessEmitterTemplate::ModifyTemplate(UNiagaraStatelessEmitterTemplate * FromTemplate)
```

AST · строки 119–155

```
122 Вызывает Modify()
125 Объявляет — FNiagaraSystemUpdateContext UpdateContext;
127 Объявляет — TArray<UNiagaraStatelessEmitter*> EmittersToUpdate;
128 Цикл — for (TObjectIterator<UNiagaraStatelessEmitter> It; It; ++It)
130   Объявляет — UNiagaraStatelessEmitter* Emitter = *It;
131   Если (Emitter && Emitter->GetEmitterTemplate() == this)
133     Вызывает EmittersToUpdate.Add(Emitter)
135     Если (UNiagaraSystem* System = Emitter->GetTypedOuter<UNiagaraSystem>())
137       Вызывает UpdateContext.Add(System, true)
143 Объявляет — UEngine::FCopyPropertiesForUnrelatedObjectsParams CopyParams;
144 Записывает в CopyParams.bDoDelta значение false
145 Вызывает UEngine::CopyPropertiesForUnrelatedObjects(FromTemplate, this, CopyParams)
148 Вызывает InitModulesAndAttributes()
150 Перебор — for (UNiagaraStatelessEmitter* Emitter : EmittersToUpdate)
152   Вызывает Emitter->PostTemplateChanged()
153   Вызывает Emitter->CacheFromCompiledData()
```

<a id="sym-376323"></a>

## UNiagaraStatelessEmitterTemplate::IsExposedToLibrary

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterTemplate.cpp, строка 157 · function

```
bool UNiagaraStatelessEmitterTemplate::IsExposedToLibrary(const FAssetData & AssetData)
```

AST · строки 157–164

```
159 Объявляет — using namespace NiagaraStatelessEmitterTemplatePrivate;
161 Объявляет — bool bExposedToLibrary = false;
162 Вызывает AssetData.GetTagValue(NAME_ExposedToLibrary, bExposedToLibrary)
163 Возвращает bExposedToLibrary
```

<a id="sym-376324"></a>

## UNiagaraStatelessEmitterTemplate::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterTemplate.cpp, строка 167 · function

```
void UNiagaraStatelessEmitterTemplate::SetShaderParameters(uint8 * ShaderParametersBase,TConstArrayView<int32> ShaderOutputVariableOffsets) const
```

AST · строки 167–170

```
168 Пустое тело функции.
```

<a id="sym-376325"></a>

## UNiagaraStatelessEmitterTemplate::BuildVariables

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterTemplate.cpp, строка 172 · function

```
void UNiagaraStatelessEmitterTemplate::BuildVariables()
```

AST · строки 172–208

```
174 Ветка препроцессора — #if WITH_EDITORONLY_DATA
176   Вызывает ImplicitVariables.Empty()
177   Вызывает ModuleVariables.Empty()
178   Вызывает ShaderOutputVariables.Empty()
181   Объявляет — const FNiagaraStatelessGlobals& StatelessGlobals = FNiagaraStatelessGlobals::Get();
182   Вызывает ImplicitVariables.Add(StatelessGlobals.UniqueIDVariable)
183   Вызывает ImplicitVariables.Add(StatelessGlobals.MaterialRandomVariable)
185   Записывает в ShaderOutputVariables значение ImplicitVariables
189   Объявляет — TArray<FNiagaraVariableBase> TempVariables;
190   Перебор — for (UClass* ModuleClass : Modules)
192     Объявляет — UNiagaraStatelessModule* Module = CastChecked<UNiagaraStatelessModule>(ModuleClass->GetDefaultObject());
193     Вызывает Module->GetOutputVariables(TempVariables, UNiagaraStatelessModule::EVariableFilter::None)
195     Объявляет — const bool bShaderOutput = EnumHasAnyFlags(Module->GetFeatureMask(), ENiagaraStatelessFeatureMask::ExecuteGPU);
196     Перебор — for (const FNiagaraVariableBase& Variable : TempVariables)
198       Вызывает ModuleVariables.AddUnique(Variable)
199       Если (bShaderOutput)
201         Вызывает ShaderOutputVariables.AddUnique(Variable)
204     Вызывает TempVariables.Reset()
```

<a id="sym-376326"></a>

## UNiagaraStatelessEmitterTemplate::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterTemplate.cpp, строка 210 · function

```
void UNiagaraStatelessEmitterTemplate::BuildShaderParameters()
```

AST · строки 210–224

```
212 Объявляет — FShaderParametersMetadataBuilder ShaderMetadataBuilder;
213 Объявляет — FNiagaraStatelessShaderParametersBuilder ShaderParametersBuilder(&ShaderMetadataBuilder);
215 Вызывает ShaderParametersBuilder.AddParameterNestedStruct<NiagaraStateless::FCommonShaderParameters>()
216 Перебор — for (UClass* ModuleClass : Modules)
218   Объявляет — UNiagaraStatelessModule* Module = CastChecked<UNiagaraStatelessModule>(ModuleClass->GetDefaultObject());
219   Вызывает Module->BuildShaderParameters(ShaderParametersBuilder)
223 Записывает в ShaderParametersMetadata значение MakeShareable<FShaderParametersMetadata>(ShaderMetadataBuilder.Build(FShaderParametersMetadata::EUseCase::ShaderParameterStruct, TEXT("NiagaraStatelessEmitterTemplate")))
```

<a id="sym-376327"></a>

## UNiagaraStatelessEmitterDefault::InitModulesAndAttributes

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterTemplate.cpp, строка 228 · function

```
void UNiagaraStatelessEmitterDefault::InitModulesAndAttributes()
```

AST · строки 228–263

```
230 Записывает в Modules значение { // Initializer Modules UNiagaraStatelessModule_InitializeParticle::StaticClass(), UNiagaraStatelessModule_InitialMeshOrientation::StaticClass(), UNiagaraStatelessModule_ShapeLocation::StaticClass(), // Before Solve UNiagaraStatelessModule_AddVelocity::StaticClass(), UNiagaraStatelessModule_AccelerationForce::StaticClass(), UNiagaraStatelessModule_CurlNoiseForce::StaticClass(), UNiagaraStatelessModule_Drag::StaticClass(), UNiagaraStatelessModule_GravityForce::StaticClass(), UNiagaraStatelessModule_ApplyOwnerScaleToAttributes::StaticClass(), UNiagaraStatelessModule_SolveVelocitiesAndForces::StaticClass(), // Post Solve UNiagaraStatelessModule_CameraOffset::StaticClass(), UNiagaraStatelessModule_DecalAttributes::StaticClass(), UNiagaraStatelessModule_DynamicMaterialParameters::StaticClass(), UNiagaraStatelessModule_LightAttributes::StaticClass(), UNiagaraStatelessModule_MeshIndex::StaticClass(), UNiagaraStatelessModule_MeshRotationRate::StaticClass(), UNiagaraStatelessModule_ScaleColor::StaticClass(), UNiagaraStatelessModule_ScaleRibbonWidth::StaticClass(), UNiagaraStatelessModule_ScaleSpriteSize::StaticClass(), UNiagaraStatelessModule_ScaleSpriteSizeBySpeed::StaticClass(), UNiagaraStatelessModule_ScaleMeshSize::StaticClass(), UNiagaraStatelessModule_ScaleMeshSizeBySpeed::StaticClass(), UNiagaraStatelessModule_SpriteFacingAndAlignment::StaticClass(), UNiagaraStatelessModule_SpriteRotationRate::StaticClass(), UNiagaraStatelessModule_SubUVAnimation::StaticClass(), }
262 Вызывает BuildVariables()
```

<a id="sym-376328"></a>

## UNiagaraStatelessEmitterDefault::GetShaderParametersMetadata

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterTemplate.cpp, строка 265 · function

```
const FShaderParametersMetadata * UNiagaraStatelessEmitterDefault::GetShaderParametersMetadata() const
```

AST · строки 265–269

```
267 Объявляет — using namespace NiagaraStateless;
268 Возвращает FSimulationShaderDefaultCS::FParameters::FTypeInfo::GetStructMetadata()
```

<a id="sym-376329"></a>

## UNiagaraStatelessEmitterDefault::GetSimulationShader

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterTemplate.cpp, строка 271 · function

```
TShaderRef<NiagaraStateless::FSimulationShader> UNiagaraStatelessEmitterDefault::GetSimulationShader() const
```

AST · строки 271–275

```
273 Объявляет — using namespace NiagaraStateless;
274 Возвращает TShaderMapRef<FSimulationShaderDefaultCS>(GetGlobalShaderMap(GMaxRHIFeatureLevel))
```

<a id="sym-376330"></a>

## UNiagaraStatelessEmitterDefault::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessEmitterTemplate.cpp, строка 278 · function

```
void UNiagaraStatelessEmitterDefault::SetShaderParameters(uint8 * ShaderParametersBase,TConstArrayView<int32> ShaderOutputVariableOffsets) const
```

AST · строки 278–312

```
280 Объявляет — using namespace NiagaraStateless;
281 Объявляет — FSimulationShaderDefaultCS::FParameters* ShaderParameters = reinterpret_cast<FSimulationShaderDefaultCS::FParameters*>(ShaderParametersBase);
282 Объявляет — int iComponent = 0;
283 Записывает в ShaderParameters->Permutation_UniqueIDComponent значение ShaderOutputVariableOffsets[iComponent++]
284 Записывает в ShaderParameters->Permutation_MaterialRandomComponent значение ShaderOutputVariableOffsets[iComponent++]
285 Записывает в ShaderParameters->Permutation_PositionComponent значение ShaderOutputVariableOffsets[iComponent++]
286 Записывает в ShaderParameters->Permutation_ColorComponent значение ShaderOutputVariableOffsets[iComponent++]
287 Записывает в ShaderParameters->Permutation_SpriteSizeComponent значение ShaderOutputVariableOffsets[iComponent++]
288 Записывает в ShaderParameters->Permutation_SpriteRotationComponent значение ShaderOutputVariableOffsets[iComponent++]
289 Записывает в ShaderParameters->Permutation_ScaleComponent значение ShaderOutputVariableOffsets[iComponent++]
290 Записывает в ShaderParameters->Permutation_PreviousPositionComponent значение ShaderOutputVariableOffsets[iComponent++]
291 Записывает в ShaderParameters->Permutation_PreviousSpriteSizeComponent значение ShaderOutputVariableOffsets[iComponent++]
292 Записывает в ShaderParameters->Permutation_PreviousSpriteRotationComponent значение ShaderOutputVariableOffsets[iComponent++]
293 Записывает в ShaderParameters->Permutation_PreviousScaleComponent значение ShaderOutputVariableOffsets[iComponent++]
294 Записывает в ShaderParameters->Permutation_RibbonWidthComponent значение ShaderOutputVariableOffsets[iComponent++]
295 Записывает в ShaderParameters->Permutation_PreviousRibbonWidthComponent значение ShaderOutputVariableOffsets[iComponent++]
296 Записывает в ShaderParameters->Permutation_MeshOrientationComponent значение ShaderOutputVariableOffsets[iComponent++]
297 Записывает в ShaderParameters->Permutation_PreviousMeshOrientationComponent значение ShaderOutputVariableOffsets[iComponent++]
298 Записывает в ShaderParameters->Permutation_VelocityComponent значение ShaderOutputVariableOffsets[iComponent++]
299 Записывает в ShaderParameters->Permutation_PreviousVelocityComponent значение ShaderOutputVariableOffsets[iComponent++]
300 Записывает в ShaderParameters->Permutation_CameraOffsetComponent значение ShaderOutputVariableOffsets[iComponent++]
301 Записывает в ShaderParameters->Permutation_PreviousCameraOffsetComponent значение ShaderOutputVariableOffsets[iComponent++]
302 Записывает в ShaderParameters->Permutation_DynamicMaterialParameterComponent значение ShaderOutputVariableOffsets[iComponent++]
303 Записывает в ShaderParameters->Permutation_DynamicMaterialParameter1Component значение ShaderOutputVariableOffsets[iComponent++]
304 Записывает в ShaderParameters->Permutation_DynamicMaterialParameter2Component значение ShaderOutputVariableOffsets[iComponent++]
305 Записывает в ShaderParameters->Permutation_DynamicMaterialParameter3Component значение ShaderOutputVariableOffsets[iComponent++]
306 Записывает в ShaderParameters->Permutation_MeshIndexComponent значение ShaderOutputVariableOffsets[iComponent++]
307 Записывает в ShaderParameters->Permutation_SpriteFacingComponent значение ShaderOutputVariableOffsets[iComponent++]
308 Записывает в ShaderParameters->Permutation_PreviousSpriteFacingComponent значение ShaderOutputVariableOffsets[iComponent++]
309 Записывает в ShaderParameters->Permutation_SpriteAlignmentComponent значение ShaderOutputVariableOffsets[iComponent++]
310 Записывает в ShaderParameters->Permutation_PreviousSpriteAlignmentComponent значение ShaderOutputVariableOffsets[iComponent++]
311 Записывает в ShaderParameters->Permutation_SubImageIndexComponent значение ShaderOutputVariableOffsets[iComponent++]
```

<a id="sym-376331"></a>

## FNiagaraStatelessExpression::ForEachBinding

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessExpression.cpp, строка 8 · function

```
void FNiagaraStatelessExpression::ForEachBinding(const FInstancedStruct & ExpressionStruct,const TFunction<void (const FNiagaraVariableBase &)> & Delegate)
```

AST · строки 8–38

```
10 Объявляет — const FNiagaraStatelessExpression* Expression = ExpressionStruct.GetPtr<const FNiagaraStatelessExpression>();
11 Если ( Expression == nullptr)
13   Завершает вызов без значения
17 Объявляет — static const FName NAME_BindingExpression("BindingExpression");
18 Объявляет — const UScriptStruct* ExpressionScriptStruct = ExpressionStruct.GetScriptStruct();
19 Если (ExpressionScriptStruct->HasMetaData(NAME_BindingExpression))
21   Объявляет — FNameProperty* NameProperty = CastField<FNameProperty>(ExpressionScriptStruct->ChildProperties);
22   Если (ensure(NameProperty && NameProperty->Next == nullptr))
24     Объявляет — const FName BindingName = NameProperty->GetPropertyValue_InContainer(Expression);
25     Вызывает Delegate(FNiagaraVariableBase(Expression->GetOutputTypeDef(), BindingName))
29 Цикл — for (TFieldIterator<FProperty> PropertyIt(ExpressionStruct.GetScriptStruct()); PropertyIt; ++PropertyIt)
31   Объявляет — const FStructProperty* StructProperty = CastField<const FStructProperty>(*PropertyIt);
32   Если (StructProperty && StructProperty->Struct == FInstancedStruct::StaticStruct())
34     Объявляет — const FInstancedStruct* InnerExpressionStruct = StructProperty->ContainerPtrToValuePtr<const FInstancedStruct>(ExpressionStruct.GetMemory());
35     Вызывает ForEachBinding(*InnerExpressionStruct, Delegate)
```

<a id="sym-376332"></a>

## UNiagaraStatelessModule::IsModuleEnabled

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessModule.cpp, строка 12 · function

```
bool UNiagaraStatelessModule::IsModuleEnabled() const
```

AST · строки 12–15

```
14 Возвращает bModuleEnabled && !HasAnyFlags(RF_ClassDefaultObject)
```

<a id="sym-376333"></a>

## UNiagaraStatelessModule::CanEditChange

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessModule.cpp, строка 18 · function

```
bool UNiagaraStatelessModule::CanEditChange(const FProperty * InProperty) const
```

AST · строки 18–43

```
20 Если (!Super::CanEditChange(InProperty))
22   Возвращает false
25 Если (InProperty != nullptr)
27   Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UNiagaraStatelessModule, bModuleEnabled))
29     Возвращает CanDisableModule()
31   Иначе
31     Если (CanDisableModule() && !IsModuleEnabled())
33       Возвращает false
36   Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UNiagaraStatelessModule, bDebugDrawEnabled))
38     Возвращает CanDebugDraw()
42 Возвращает true
```

<a id="sym-376334"></a>

## UNiagaraStatelessModule::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessModule.cpp, строка 45 · function

```
void UNiagaraStatelessModule::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 45–50

```
47 Вызывает FNiagaraDistributionBase::PostEditChangeProperty(this, PropertyChangedEvent)
49 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-376335"></a>

## NiagaraStateless::FNoiseLUT::FNoiseLUT

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessNoiseLUT.cpp, строка 10 · function

```
NiagaraStateless::FNoiseLUT::FNoiseLUT(uint32 Rows,uint32 RowWidth,float InFieldTravelSpeed)
```

AST · строки 10–33

```
11 Инициализирует — : LUTRows(Rows) , LUTRowWidth(RowWidth) , FieldTravelSpeed(InFieldTravelSpeed)
15 Вызывает CpuData.AddUninitialized(LUTRows * LUTRowWidth)
16 Цикл — for (uint32 Row = 0; Row < LUTRows; ++Row)
18   Объявляет — const float fRow = float(Row) - (float(LUTRows) * 0.5f);
19   Объявляет — FVector3f SamplePosition = FVector3f(fRow, fRow * 3.0f, fRow * 9.0f);
20   Объявляет — FVector3f PositionOffset = FVector3f::ZeroVector;
22   Объявляет — uint32 RowOutputOffset = Row * LUTRowWidth;
23   Записывает в CpuData[RowOutputOffset++] значение PositionOffset
24   Цикл — for (uint32 Column = 1; Column < LUTRowWidth; ++Column)
26     Объявляет — const FNiagaraMatrix3x4 J = JacobianSimplex_ALU(SamplePosition);
27     Объявляет — const FVector3f Dir = FVector3f(J[1][2] - J[2][1], J[2][0] - J[0][2], J[0][1] - J[1][0]).GetSafeNormal();
28     Обновляет SamplePosition операцией += с Dir * FieldTravelSpeed
29     Обновляет PositionOffset операцией += с Dir
30     Записывает в CpuData[RowOutputOffset++] значение PositionOffset
```

<a id="sym-376336"></a>

## NiagaraStateless::FNoiseLUT::InitRHI

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessNoiseLUT.cpp, строка 35 · function

```
void NiagaraStateless::FNoiseLUT::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 35–43

```
37 Объявляет — const uint32 BufferByteSize = CpuData.Num() * CpuData.GetTypeSize();
38 Вызывает GpuData.Initialize(RHICmdList, TEXT("NiagaraStateless::FNoiseLUT"), BufferByteSize, EBufferUsageFlags::Static)
40 Объявляет — void* UploadMemory = RHICmdList.LockBuffer(GpuData.Buffer, 0, BufferByteSize, RLM_WriteOnly);
41 Вызывает FMemory::Memcpy(UploadMemory, CpuData.GetData(), BufferByteSize)
42 Вызывает RHICmdList.UnlockBuffer(GpuData.Buffer)
```

<a id="sym-376337"></a>

## NiagaraStateless::FNoiseLUT::ReleaseRHI

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessNoiseLUT.cpp, строка 45 · function

```
void NiagaraStateless::FNoiseLUT::ReleaseRHI()
```

Передаёт управление GpuData.Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает GpuData.Release()
```

<a id="sym-376338"></a>

## NiagaraStateless::FNoiseLUT::GetGlobalLUT

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessNoiseLUT.cpp, строка 50 · function

```
const FNoiseLUT & NiagaraStateless::FNoiseLUT::GetGlobalLUT()
```

Границы Ctags · строки 50–53

```
52 Возвращает GGlobalLUT
```

<a id="sym-376339"></a>

## NiagaraStateless::FNoiseLUT::FNoiseLUT

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessNoiseLUT.h, строка 14 · prototype

```
NiagaraStateless::FNoiseLUT::FNoiseLUT(uint32 Rows,uint32 RowWidth,float FieldTravelSpeed)
```

[Разбор связанной реализации](symbols-0377.md#sym-376335)

<a id="sym-376340"></a>

## NiagaraStateless::FNoiseLUT::InitRHI

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessNoiseLUT.h, строка 16 · prototype

```
void NiagaraStateless::FNoiseLUT::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0377.md#sym-376336)

<a id="sym-376341"></a>

## NiagaraStateless::FNoiseLUT::ReleaseRHI

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessNoiseLUT.h, строка 17 · prototype

```
void NiagaraStateless::FNoiseLUT::ReleaseRHI()
```

[Разбор связанной реализации](symbols-0377.md#sym-376337)

<a id="sym-376342"></a>

## NiagaraStateless::FNoiseLUT::GetNumRows

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessNoiseLUT.h, строка 19 · function

```
uint32 NiagaraStateless::FNoiseLUT::GetNumRows() const
```

AST · строки 19–19

```
19 Возвращает LUTRows
```

<a id="sym-376343"></a>

## NiagaraStateless::FNoiseLUT::GetRowWidth

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessNoiseLUT.h, строка 20 · function

```
uint32 NiagaraStateless::FNoiseLUT::GetRowWidth() const
```

AST · строки 20–20

```
20 Возвращает LUTRowWidth
```

<a id="sym-376344"></a>

## NiagaraStateless::FNoiseLUT::GetFieldTravelSpeed

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessNoiseLUT.h, строка 21 · function

```
float NiagaraStateless::FNoiseLUT::GetFieldTravelSpeed() const
```

AST · строки 21–21

```
21 Возвращает FieldTravelSpeed
```

<a id="sym-376345"></a>

## NiagaraStateless::FNoiseLUT::GetCpuData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessNoiseLUT.h, строка 22 · function

```
TConstArrayView<FVector3f> NiagaraStateless::FNoiseLUT::GetCpuData() const
```

AST · строки 22–22

```
22 Возвращает CpuData
```

<a id="sym-376346"></a>

## NiagaraStateless::FNoiseLUT::GetGpuData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessNoiseLUT.h, строка 23 · function

```
FRHIShaderResourceView * NiagaraStateless::FNoiseLUT::GetGpuData() const
```

AST · строки 23–23

```
23 Возвращает GpuData.SRV
```

<a id="sym-376347"></a>

## NiagaraStateless::FNoiseLUT::GetGlobalLUT

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessNoiseLUT.h, строка 25 · prototype

```
const FNoiseLUT & NiagaraStateless::FNoiseLUT::GetGlobalLUT()
```

[Разбор связанной реализации](symbols-0377.md#sym-376338)

<a id="sym-376348"></a>

## NiagaraStateless::Rand4DPCG32

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessParticleSimContext.cpp, строка 11 · function

```
FUintVector4 NiagaraStateless::Rand4DPCG32(FUintVector4 v)
```

AST · строки 11–38

```
14 Записывает в v.X значение v.X * 1664525u + 1013904223u
15 Записывает в v.Y значение v.Y * 1664525u + 1013904223u
16 Записывает в v.Z значение v.Z * 1664525u + 1013904223u
17 Записывает в v.W значение v.W * 1664525u + 1013904223u
20 Обновляет v.X операцией += с v.Y * v.W
21 Обновляет v.Y операцией += с v.Z * v.X
22 Обновляет v.Z операцией += с v.X * v.Y
23 Обновляет v.W операцией += с v.Y * v.Z
26 Обновляет v.X операцией ^= с (v.X >> 16u)
27 Обновляет v.Y операцией ^= с (v.Y >> 16u)
28 Обновляет v.Z операцией ^= с (v.Z >> 16u)
29 Обновляет v.W операцией ^= с (v.W >> 16u)
32 Обновляет v.X операцией += с v.Y * v.W
33 Обновляет v.Y операцией += с v.Z * v.X
34 Обновляет v.Z операцией += с v.X * v.Y
35 Обновляет v.W операцией += с v.Y * v.Z
37 Возвращает v
```

<a id="sym-376349"></a>

## NiagaraStateless::FParticleSimulationContext::FParticleSimulationContext

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessParticleSimContext.cpp, строка 40 · function

```
NiagaraStateless::FParticleSimulationContext::FParticleSimulationContext(const FNiagaraStatelessEmitterData * InEmitterData,const void * InShaderParametersData,TConstArrayView<uint8> InDynamicBufferData)
```

AST · строки 40–50

```
41 Инициализирует — : EmitterData(InEmitterData) , BuiltData(EmitterData->BuiltData) , SharedBuiltData(EmitterData->SharedBuiltData) , SharedBuiltDataOffsets(EmitterData->SharedBuiltDataOffsets) , ShaderParametersData(static_cast<const uint8*>(InShaderParametersData)) , StaticFloatData(MakeConstArrayView(reinterpret_cast<const float*>(EmitterData->StaticDataBufferCpu.GetData()), EmitterData->StaticDataBufferCpu.Num() / sizeof(float))) , DynamicBufferData(InDynamicBufferData)
49 Вызывает check(EmitterData->ParticleSimExecData)
```

<a id="sym-376350"></a>

## NiagaraStateless::FParticleSimulationContext::GetRequiredComponents

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessParticleSimContext.cpp, строка 52 · function

```
TConstArrayView<FNiagaraVariableBase> NiagaraStateless::FParticleSimulationContext::GetRequiredComponents()
```

AST · строки 52–66

```
54 Объявляет — static const FNiagaraVariableBase RequireComponents[int(EParticleComponent::Num)] = { {}, // uint32 - Alive {}, // float - Lifetime {}, // float - Age {}, // float - NormalizedAge {}, // float - PreviousAge {}, // float - PreviousNormalizedAge FNiagaraStatelessGlobals::Get().UniqueIDVariable, // int32 - UniqueID FNiagaraStatelessGlobals::Get().MaterialRandomVariable, // float - MaterialRandom };
65 Возвращает MakeArrayView(RequireComponents)
```

<a id="sym-376351"></a>

## NiagaraStateless::FParticleSimulationContext::Simulate

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessParticleSimContext.cpp, строка 68 · function

```
void NiagaraStateless::FParticleSimulationContext::Simulate(int32 InEmitterRandomSeed,float EmitterAge,float InDeltaTime,TConstArrayView<FNiagaraStatelessRuntimeSpawnInfo> SpawnInfos,FNiagaraDataBuffer * DestinationData)
```

AST · строки 68–88

```
70 Записывает в NumInstances значение 0
72 Объявляет — FSpawnInfoShaderParameters SpawnParameters;
73 Объявляет — const uint32 ActiveParticles = EmitterData->CalculateActiveParticles(InEmitterRandomSeed, SpawnInfos, EmitterAge, &SpawnParameters);
74 Если (ActiveParticles > 0)
77   Вызывает DestinationData->Allocate(ActiveParticles)
78   Записывает в BufferStride значение DestinationData->GetFloatStride()
79   Записывает в BufferFloatData значение DestinationData->GetComponentPtrFloat(0)
80   Записывает в BufferInt32Data значение DestinationData->GetComponentPtrInt32(0)
83   Вызывает SimulateInternal(InEmitterRandomSeed, EmitterAge, InDeltaTime, SpawnParameters, ActiveParticles)
87 Вызывает DestinationData->SetNumInstances(NumInstances)
```

<a id="sym-376352"></a>

## NiagaraStateless::FParticleSimulationContext::SimulateGPU

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessParticleSimContext.cpp, строка 90 · function

```
void NiagaraStateless::FParticleSimulationContext::SimulateGPU(FRHICommandListBase & RHICmdList,int32 InEmitterRandomSeed,float EmitterAge,float InDeltaTime,TConstArrayView<FNiagaraStatelessRuntimeSpawnInfo> SpawnInfos,FNiagaraDataBuffer * DestinationData)
```

AST · строки 90–124

```
92 Записывает в NumInstances значение 0
94 Объявляет — FSpawnInfoShaderParameters SpawnParameters;
95 Объявляет — const uint32 ActiveParticles = EmitterData->CalculateActiveParticles(InEmitterRandomSeed, SpawnInfos, EmitterAge, &SpawnParameters);
96 Если (ActiveParticles > 0)
98   Вызывает check(DestinationData->GetNumInstancesAllocated() <= ActiveParticles)
100   Объявляет — FRWBuffer& FloatBuffer = DestinationData->GetGPUBufferFloat();
101   Объявляет — FRWBuffer& Int32Buffer = DestinationData->GetGPUBufferInt();
104   Записывает в BufferStride значение DestinationData->GetFloatStride()
105   Записывает в BufferFloatData значение FloatBuffer.NumBytes > 0 ? reinterpret_cast<uint8*>(RHICmdList.LockBuffer(FloatBuffer.Buffer, 0, FloatBuffer.NumBytes, RLM_WriteOnly)) : nullptr
106   Записывает в BufferInt32Data значение Int32Buffer.NumBytes > 0 ? reinterpret_cast<uint8*>(RHICmdList.LockBuffer(Int32Buffer.Buffer, 0, Int32Buffer.NumBytes, RLM_WriteOnly)) : nullptr
109   Вызывает SimulateInternal(InEmitterRandomSeed, EmitterAge, InDeltaTime, SpawnParameters, ActiveParticles)
112   Если (BufferFloatData)
114     Вызывает RHICmdList.UnlockBuffer(FloatBuffer.Buffer)
116   Если (BufferInt32Data)
118     Вызывает RHICmdList.UnlockBuffer(Int32Buffer.Buffer)
123 Вызывает DestinationData->SetNumInstances(NumInstances)
```

<a id="sym-376353"></a>

## NiagaraStateless::FParticleSimulationContext::SimulateInternal

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessParticleSimContext.cpp, строка 126 · function

```
void NiagaraStateless::FParticleSimulationContext::SimulateInternal(int32 InEmitterRandomSeed,float EmitterAge,float InDeltaTime,FSpawnInfoShaderParameters & SpawnParameters,uint32 ActiveParticles)
```

AST с фрагментами · строки 126–246

```
129 Записывает в NumInstances значение 0
130 Записывает в DeltaTime значение InDeltaTime
131 Записывает в InvDeltaTime значение DeltaTime > 0.0f ? 1.0f / DeltaTime : 0.0f
132 Записывает в EmitterRandomSeed значение InEmitterRandomSeed
133 Записывает в ModuleRandomSeed значение 0
136 Объявляет — const FParticleSimulationExecData* ExecData = EmitterData->ParticleSimExecData;
137 Вызывает VariableComponents.AddDefaulted(ExecData->VariableComponentOffsets.Num())
138 Цикл — for (int32 i = 0; i < ExecData->VariableComponentOffsets.Num(); ++i)
140   Объявляет — const uint32 VariableOffset = ExecData->VariableComponentOffsets[i].GetOffset();
141   Если (ExecData->VariableComponentOffsets[i].IsFloat())
143     Записывает в VariableComponents[i] значение BufferFloatData + (VariableOffset * BufferStride)
145   Иначе
147     Записывает в VariableComponents[i] значение BufferInt32Data + (VariableOffset * BufferStride)
152 Объявляет — const uint32 TransientStorageSize = ExecData->RequiredComponentByteSize * BufferStride;
153 Объявляет — uint8* TransientStorage = static_cast<uint8*>(FMemory::Malloc(TransientStorageSize));
154 Операция — ON_SCOPE_EXIT { FMemory::Free(TransientStorage); }
156 Цикл — for (int32 i = 0; i < int32(EParticleComponent::Num); ++i)
158   Если (ExecData->RequiredComponentOffsets[i].IsTransient())
160     Записывает в RequiredComponents[i] значение TransientStorage + (ExecData->RequiredComponentOffsets[i].GetOffset() * BufferStride)
162   Иначе
164     Записывает в RequiredComponents[i] значение VariableComponents[ExecData->RequiredComponentOffsets[i].GetOffset()]
169 Цикл — for (uint32 iParticle = 0; iParticle < ActiveParticles; ++iParticle)
171   Объявляет — uint32 Particle_UniqueID = 0;
172   Объявляет — float Particle_Age = -1.0f;
173   Объявляет — float Particle_Lifetime = 0.0f;
175   Объявляет — uint32 SpawnInfoIndex = iParticle;
176   Цикл — for (int32 GpuSpawnIndex = 0; GpuSpawnIndex < NiagaraStateless::MaxGpuSpawnInfos; ++GpuSpawnIndex)
178     Объявляет — const uint32 SpawnInfoNumActive = GET_SCALAR_ARRAY_ELEMENT(SpawnParameters.SpawnInfo_NumActive, GpuSpawnIndex);
179     Объявляет — const uint32 SpawnInfoParticleOffset = GET_SCALAR_ARRAY_ELEMENT(SpawnParameters.SpawnInfo_ParticleOffset, GpuSpawnIndex);
180     Объявляет — const uint32 SpawnInfoUniqueOffset = GET_SCALAR_ARRAY_ELEMENT(SpawnParameters.SpawnInfo_UniqueOffset, GpuSpawnIndex);
181     Объявляет — const float SpawnInfoTime = GET_SCALAR_ARRAY_ELEMENT(SpawnParameters.SpawnInfo_Time, GpuSpawnIndex);
182     Объявляет — const float SpawnInfoRate = GET_SCALAR_ARRAY_ELEMENT(SpawnParameters.SpawnInfo_Rate, GpuSpawnIndex);
183     Объявляет — const float SpawnInfoProbability = GET_SCALAR_ARRAY_ELEMENT(SpawnParameters.SpawnInfo_Probability, GpuSpawnIndex);
184     Объявляет — const float SpawnInfoLifetimeScale = GET_SCALAR_ARRAY_ELEMENT(SpawnParameters.SpawnInfo_LifetimeScale, GpuSpawnIndex);
185     Объявляет — const float SpawnInfoLifetimeBias = GET_SCALAR_ARRAY_ELEMENT(SpawnParameters.SpawnInfo_LifetimeBias, GpuSpawnIndex);
186     Если (SpawnInfoIndex < SpawnInfoNumActive)
188       Объявляет — const uint32 SpawnParticleIndex = SpawnInfoIndex + SpawnInfoParticleOffset;
189       Записывает в Particle_UniqueID значение SpawnInfoIndex + SpawnInfoUniqueOffset + SpawnInfoParticleOffset
190       Записывает в Particle_Age значение EmitterAge - (SpawnInfoTime + float(SpawnParticleIndex) * SpawnInfoRate)
193       Записывает в GetParticleUniqueID()[NumInstances] значение Particle_UniqueID
195       Записывает в Particle_Lifetime значение RandomScaleBiasFloat(NumInstances, 0, SpawnInfoLifetimeScale, SpawnInfoLifetimeBias)
196       Записывает в Particle_Lifetime значение RandomFloat(NumInstances, 2) <= SpawnInfoProbability ? Particle_Lifetime : -1.0f
197       Выходит из ближайшего цикла или switch — break;
200     Обновляет SpawnInfoIndex операцией -= с SpawnInfoNumActive
202   Если (Particle_Age < 0.0f)
204     Переходит к следующей итерации — continue;
208   Если (Particle_Lifetime <= 0.0f || Particle_Age >= Particle_Lifetime)
210     Переходит к следующей итерации — continue;
213   Объявляет — const float PreviousAge = FMath::Max(Particle_Age - DeltaTime, 0.0f);
216   Записывает в GetParticleAlive()[NumInstances] значение 1
217   Записывает в GetParticleLifetime()[NumInstances] значение Particle_Lifetime
218   Записывает в GetParticleAge()[NumInstances] значение Particle_Age
219   Записывает в GetParticleNormalizedAge()[NumInstances] значение Particle_Age / Particle_Lifetime
220   Записывает в GetParticlePreviousAge()[NumInstances] значение PreviousAge
221   Записывает в GetParticlePreviousNormalizedAge()[NumInstances] значение PreviousAge / Particle_Lifetime
222   Записывает в GetParticleMaterialRandom()[NumInstances] значение RandomFloat(NumInstances, 1)
224   Операция — ++NumInstances
227 Если (NumInstances == 0)
229   Завершает вызов без значения
233 Перебор — for (const auto& Callback : ExecData->SimulateFunctions)
235   Записывает в BuiltDataOffset значение Callback.BuiltDataOffset
236   Записывает в ShaderParameterOffset значение Callback.ShaderParameterOffset
237   Записывает в ModuleRandomSeed значение Callback.RandomSeedOffset
238   Вызывает Callback.Function(*this)
242 Если (bNeedsParticleKillCompaction)
244   Вызывает CompactDeadParticles()
```

<a id="sym-376354"></a>

## NiagaraStateless::FParticleSimulationContext::CompactDeadParticles

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessParticleSimContext.cpp, строка 248 · function

```
void NiagaraStateless::FParticleSimulationContext::CompactDeadParticles()
```

AST · строки 248–284

```
250 Объявляет — const FParticleSimulationExecData* ExecData = EmitterData->ParticleSimExecData;
252 Объявляет — int32* ParticleAlive = GetParticleAlive();
253 Цикл — for (int32 iParticle=int32(NumInstances-1); iParticle >= 0; --iParticle)
255   Если (ParticleAlive[iParticle] != 0)
257     Переходит к следующей итерации — continue;
260   Операция — --NumInstances
261   Если (iParticle >= int32(NumInstances))
263     Переходит к следующей итерации — continue;
266   Цикл — for ( int32 iComponent=0; iComponent < int32(EParticleComponent::Num); ++iComponent )
268     Объявляет — uint32* ComponentData = static_cast<uint32*>(RequiredComponents[iComponent]);
269     Записывает в ComponentData[iParticle] значение ComponentData[NumInstances]
271   Цикл — for (int32 iVariable=0; iVariable < VariableComponents.Num(); ++iVariable)
273     Объявляет — uint8* VariableOutput = VariableComponents[iVariable];
275     Объявляет — const uint32 NumComponents = ExecData->VariableComponentOffsets[iVariable].GetNum();
276     Цикл — for (uint32 iComponent=0; iComponent < NumComponents; ++iComponent)
278       Объявляет — uint32* ComponentData = reinterpret_cast<uint32*>(VariableOutput);
279       Записывает в ComponentData[iParticle] значение ComponentData[NumInstances]
280       Обновляет VariableOutput операцией += с BufferStride
```

<a id="sym-376355"></a>

## NiagaraStateless::FParticleSimulationContext::GetLocalToWorldScale

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessParticleSimContext.cpp, строка 286 · function

```
const FVector3f NiagaraStateless::FParticleSimulationContext::GetLocalToWorldScale() const
```

AST · строки 286–291

```
288 Объявляет — using namespace NiagaraStateless;
289 Объявляет — const FCommonShaderParameters* CommonShaderParameters = reinterpret_cast<const FCommonShaderParameters*>(ShaderParametersData);
290 Возвращает CommonShaderParameters->Common_LocalToWorldScale
```

<a id="sym-376356"></a>

## NiagaraStateless::FParticleSimulationContext::GetToSimulationRotation

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessParticleSimContext.cpp, строка 293 · function

```
const FQuat4f & NiagaraStateless::FParticleSimulationContext::GetToSimulationRotation(ENiagaraCoordinateSpace SourceSpace) const
```

Границы Ctags · строки 293–298

```
295 Объявляет — using namespace NiagaraStateless;
296 Объявляет — const FCommonShaderParameters* CommonShaderParameters = reinterpret_cast<const FCommonShaderParameters*>(ShaderParametersData);
297 Возвращает CommonShaderParameters->Common_ToSimulationRotations[int(SourceSpace)]
```

<a id="sym-376357"></a>

## NiagaraStateless::FParticleSimulationContext::RandomUInt

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessParticleSimContext.cpp, строка 300 · function

```
uint32 NiagaraStateless::FParticleSimulationContext::RandomUInt(uint32 iInstance,uint32 RandomSeedOffset) const
```

AST · строки 300–306

```
302 Объявляет — const uint32 UniqueID = uint32(GetParticleUniqueID()[iInstance]);
303 Объявляет — const FUintVector4 RandomSeed = FNiagaraStatelessDefinitions::MakeRandomSeed(EmitterRandomSeed, UniqueID, ModuleRandomSeed, RandomSeedOffset);
304 Объявляет — const FUintVector4 RandomValue = Rand4DPCG32(RandomSeed);
305 Возвращает RandomValue.X
```

<a id="sym-376358"></a>

## NiagaraStateless::FParticleSimulationContext::RandomUInt2

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessParticleSimContext.cpp, строка 308 · function

```
FUintVector2 NiagaraStateless::FParticleSimulationContext::RandomUInt2(uint32 iInstance,uint32 RandomSeedOffset) const
```

AST · строки 308–314

```
310 Объявляет — const uint32 UniqueID = uint32(GetParticleUniqueID()[iInstance]);
311 Объявляет — const FUintVector4 RandomSeed = FNiagaraStatelessDefinitions::MakeRandomSeed(EmitterRandomSeed, UniqueID, ModuleRandomSeed, RandomSeedOffset);
312 Объявляет — const FUintVector4 RandomValue = Rand4DPCG32(RandomSeed);
313 Возвращает FUintVector2(RandomValue.X, RandomValue.Y)
```

<a id="sym-376359"></a>

## NiagaraStateless::FParticleSimulationContext::RandomUInt3

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessParticleSimContext.cpp, строка 316 · function

```
FUintVector3 NiagaraStateless::FParticleSimulationContext::RandomUInt3(uint32 iInstance,uint32 RandomSeedOffset) const
```

AST · строки 316–322

```
318 Объявляет — const uint32 UniqueID = uint32(GetParticleUniqueID()[iInstance]);
319 Объявляет — const FUintVector4 RandomSeed = FNiagaraStatelessDefinitions::MakeRandomSeed(EmitterRandomSeed, UniqueID, ModuleRandomSeed, RandomSeedOffset);
320 Объявляет — const FUintVector4 RandomValue = Rand4DPCG32(RandomSeed);
321 Возвращает FUintVector3(RandomValue.X, RandomValue.Y, RandomValue.Z)
```

<a id="sym-376360"></a>

## NiagaraStateless::FParticleSimulationContext::RandomUInt4

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessParticleSimContext.cpp, строка 324 · function

```
FUintVector4 NiagaraStateless::FParticleSimulationContext::RandomUInt4(uint32 iInstance,uint32 RandomSeedOffset) const
```

AST · строки 324–330

```
326 Объявляет — const uint32 UniqueID = uint32(GetParticleUniqueID()[iInstance]);
327 Объявляет — const FUintVector4 RandomSeed = FNiagaraStatelessDefinitions::MakeRandomSeed(EmitterRandomSeed, UniqueID, ModuleRandomSeed, RandomSeedOffset);
328 Объявляет — const FUintVector4 RandomValue = Rand4DPCG32(RandomSeed);
329 Возвращает RandomValue
```

<a id="sym-376361"></a>

## NiagaraStateless::FParticleSimulationContext::RandomFloat

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessParticleSimContext.cpp, строка 332 · function

```
float NiagaraStateless::FParticleSimulationContext::RandomFloat(uint32 iInstance,uint32 RandomSeedOffset) const
```

AST · строки 332–336

```
334 Объявляет — const uint32 V = RandomUInt(iInstance, RandomSeedOffset);
335 Возвращает float((V >> 8) & 0x00ffffff) / 16777216.0f
```

<a id="sym-376362"></a>

## NiagaraStateless::FParticleSimulationContext::RandomFloat2

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessParticleSimContext.cpp, строка 338 · function

```
FVector2f NiagaraStateless::FParticleSimulationContext::RandomFloat2(uint32 iInstance,uint32 RandomSeedOffset) const
```

AST · строки 338–345

```
340 Объявляет — const FUintVector2 V = RandomUInt2(iInstance, RandomSeedOffset);
341 Возвращает FVector2f( float((V.X >> 8) & 0x00ffffff) / 16777216.0f, float((V.Y >> 8) & 0x00ffffff) / 16777216.0f )
```

<a id="sym-376363"></a>

## NiagaraStateless::FParticleSimulationContext::RandomFloat3

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessParticleSimContext.cpp, строка 347 · function

```
FVector3f NiagaraStateless::FParticleSimulationContext::RandomFloat3(uint32 iInstance,uint32 RandomSeedOffset) const
```

AST · строки 347–355

```
349 Объявляет — const FUintVector3 V = RandomUInt3(iInstance, RandomSeedOffset);
350 Возвращает FVector3f( float((V.X >> 8) & 0x00ffffff) / 16777216.0f, float((V.Y >> 8) & 0x00ffffff) / 16777216.0f, float((V.Z >> 8) & 0x00ffffff) / 16777216.0f )
```

<a id="sym-376364"></a>

## NiagaraStateless::FParticleSimulationContext::RandomFloat4

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessParticleSimContext.cpp, строка 357 · function

```
FVector4f NiagaraStateless::FParticleSimulationContext::RandomFloat4(uint32 iInstance,uint32 RandomSeedOffset) const
```

AST · строки 357–366

```
359 Объявляет — const FUintVector4 V = RandomUInt4(iInstance, RandomSeedOffset);
360 Возвращает FVector4f( float((V.X >> 8) & 0x00ffffff) / 16777216.0f, float((V.Y >> 8) & 0x00ffffff) / 16777216.0f, float((V.Z >> 8) & 0x00ffffff) / 16777216.0f, float((V.W >> 8) & 0x00ffffff) / 16777216.0f )
```

<a id="sym-376365"></a>

## NiagaraStateless::FParticleSimulationExecData::FParticleSimulationExecData

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessParticleSimExecData.cpp, строка 10 · function

```
NiagaraStateless::FParticleSimulationExecData::FParticleSimulationExecData(const FNiagaraDataSetCompiledData & ParticleDataSetCompiledData)
```

AST · строки 10–58

```
12 Объявляет — const int32 NumVariables = FMath::Min(ParticleDataSetCompiledData.Variables.Num(), ParticleDataSetCompiledData.VariableLayouts.Num());
13 Вызывает VariableComponentOffsets.AddDefaulted(NumVariables)
15 Цикл — for (int32 i = 0; i < NumVariables; ++i)
17   Объявляет — const FNiagaraVariableLayoutInfo& VariableLayout = ParticleDataSetCompiledData.VariableLayouts[i];
18   Объявляет — const FNiagaraVariableBase& Variable = ParticleDataSetCompiledData.Variables[i];
19   Если (VariableLayout.GetNumFloatComponents() > 0)
21     Вызывает check(VariableLayout.GetNumInt32Components() == 0 && VariableLayout.GetNumHalfComponents() == 0)
22     Записывает в VariableComponentOffsets[i].Type значение 0
23     Записывает в VariableComponentOffsets[i].Offset значение VariableLayout.GetFloatComponentStart()
24     Записывает в VariableComponentOffsets[i].Num значение VariableLayout.GetNumFloatComponents()
26   Иначе
26     Если (VariableLayout.GetNumInt32Components() > 0)
28       Вызывает check(VariableLayout.GetNumFloatComponents() == 0 && VariableLayout.GetNumHalfComponents() == 0)
29       Записывает в VariableComponentOffsets[i].Type значение 1
30       Записывает в VariableComponentOffsets[i].Offset значение VariableLayout.GetInt32ComponentStart()
31       Записывает в VariableComponentOffsets[i].Num значение VariableLayout.GetNumInt32Components()
33     Иначе
36       Вызывает checkNoEntry()
40 Объявляет — TConstArrayView<FNiagaraVariableBase> RequiredComponents = FParticleSimulationContext::GetRequiredComponents();
41 Вызывает RequiredComponentOffsets.Reserve(RequiredComponents.Num())
42 Перебор — for (const FNiagaraVariableBase& RequiredComponent : RequiredComponents)
44   Объявляет — const int32 OutputIndex = RequiredComponent.IsValid() ? ParticleDataSetCompiledData.Variables.IndexOfByKey(RequiredComponent) : INDEX_NONE;
45   Объявляет — FRequiredComponentOffset& RequiredComponentOffset = RequiredComponentOffsets.AddDefaulted_GetRef();
46   Если (OutputIndex == INDEX_NONE)
48     Записывает в RequiredComponentOffset.bTransient значение 1
49     Записывает в RequiredComponentOffset.Offset значение RequiredComponentByteSize
50     Обновляет RequiredComponentByteSize операцией += с sizeof(float)
52   Иначе
54     Записывает в RequiredComponentOffset.bTransient значение 0
55     Записывает в RequiredComponentOffset.Offset значение OutputIndex
```

<a id="sym-376366"></a>

## FNiagaraStatelessSetShaderParameterContext::FNiagaraStatelessSetShaderParameterContext

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessSetShaderParameterContext.cpp, строка 5 · function

```
FNiagaraStatelessSetShaderParameterContext::FNiagaraStatelessSetShaderParameterContext(const FNiagaraStatelessSpaceTransforms & InSpaceTransforms,TConstArrayView<uint8> InRendererParameterData,TConstArrayView<uint8> InBuiltData,TConstArrayView<uint8> InSharedBuiltData,TConstArrayView<TPair<FName,uint32>> InSharedBuiltDataOffsets,const FShaderParametersMetadata * InShaderParametersMetadata,uint8 * InShaderParameters)
```

AST · строки 5–15

```
6 Инициализирует — : SpaceTransforms(InSpaceTransforms) , RendererParameterData(InRendererParameterData) , BuiltData(InBuiltData) , SharedBuiltData(InSharedBuiltData) , SharedBuiltDataOffsets(InSharedBuiltDataOffsets) , ShaderParametersBase(InShaderParameters) , ParameterOffset(0) , ShaderParametersMetadata(InShaderParametersMetadata)
14 Пустое тело функции.
```

<a id="sym-376367"></a>

## FNiagaraStatelessSetShaderParameterContext::TransformVectorRangeToScaleBias

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessSetShaderParameterContext.cpp, строка 17 · function

```
void FNiagaraStatelessSetShaderParameterContext::TransformVectorRangeToScaleBias(const FNiagaraStatelessRangeVector3 & Range,ENiagaraCoordinateSpace SourceSpace,FVector3f & OutScale,FVector3f & OutBias) const
```

AST · строки 17–29

```
19 Если (Range.ParameterOffset == INDEX_NONE)
21   Записывает в OutScale значение SpaceTransforms.TransformVector(SourceSpace, Range.GetScale())
22   Записывает в OutBias значение SpaceTransforms.TransformVector(SourceSpace, Range.Min)
24 Иначе
26   Записывает в OutScale значение FNiagaraStatelessRangeDefaultValue<FVector3f>::Zero()
27   Записывает в OutBias значение SpaceTransforms.TransformVector(SourceSpace, GetRendererParameterValue(Range.ParameterOffset, Range.Min))
```

<a id="sym-376368"></a>

## FNiagaraStatelessSetShaderParameterContext::TransformVectorNoScaleRangeToScaleBias

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessSetShaderParameterContext.cpp, строка 31 · function

```
void FNiagaraStatelessSetShaderParameterContext::TransformVectorNoScaleRangeToScaleBias(const FNiagaraStatelessRangeVector3 & Range,ENiagaraCoordinateSpace SourceSpace,FVector3f & OutScale,FVector3f & OutBias) const
```

AST · строки 31–43

```
33 Если (Range.ParameterOffset == INDEX_NONE)
35   Записывает в OutScale значение SpaceTransforms.TransformVectorNoScale(SourceSpace, Range.GetScale())
36   Записывает в OutBias значение SpaceTransforms.TransformVectorNoScale(SourceSpace, Range.Min)
38 Иначе
40   Записывает в OutScale значение FNiagaraStatelessRangeDefaultValue<FVector3f>::Zero()
41   Записывает в OutBias значение SpaceTransforms.TransformVectorNoScale(SourceSpace, GetRendererParameterValue(Range.ParameterOffset, Range.Min))
```

<a id="sym-376369"></a>

## FNiagaraStatelessSetShaderParameterContext::TransformPositionRangeToScaleBias

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessSetShaderParameterContext.cpp, строка 45 · function

```
void FNiagaraStatelessSetShaderParameterContext::TransformPositionRangeToScaleBias(const FNiagaraStatelessRangeVector3 & Range,ENiagaraCoordinateSpace SourceSpace,FVector3f & OutScale,FVector3f & OutBias) const
```

AST · строки 45–57

```
47 Если (Range.ParameterOffset == INDEX_NONE)
49   Записывает в OutScale значение SpaceTransforms.TransformVector(SourceSpace, Range.GetScale())
50   Записывает в OutBias значение SpaceTransforms.TransformPosition(SourceSpace, Range.Min)
52 Иначе
54   Записывает в OutScale значение FNiagaraStatelessRangeDefaultValue<FVector3f>::Zero()
55   Записывает в OutBias значение SpaceTransforms.TransformPosition(SourceSpace, GetRendererParameterValue(Range.ParameterOffset, Range.Min))
```

<a id="sym-376370"></a>

## FNiagaraStatelessSetShaderParameterContext::TransformRotationRangeToScaleBias

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessSetShaderParameterContext.cpp, строка 59 · function

```
void FNiagaraStatelessSetShaderParameterContext::TransformRotationRangeToScaleBias(const FNiagaraStatelessRangeVector3 & Range,ENiagaraCoordinateSpace SourceSpace,FVector3f & OutScale,FVector3f & OutBias) const
```

AST · строки 59–73

```
61 Если (Range.ParameterOffset == INDEX_NONE)
63   Записывает в OutScale значение Range.GetScale()
64   Записывает в OutBias значение Range.Min
66 Иначе
68   Записывает в OutScale значение FNiagaraStatelessRangeDefaultValue<FVector3f>::Zero()
69   Записывает в OutBias значение GetRendererParameterValue(Range.ParameterOffset, Range.Min)
71 Объявляет — const FQuat4f Rotation = SpaceTransforms.TransformRotation(SourceSpace, FQuat4f::MakeFromEuler(OutBias));
72 Записывает в OutBias значение Rotation.Euler()
```

<a id="sym-376371"></a>

## FNiagaraStatelessSetShaderParameterContext::TransformPositionRangeToValue

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessSetShaderParameterContext.cpp, строка 75 · function

```
FVector3f FNiagaraStatelessSetShaderParameterContext::TransformPositionRangeToValue(const FNiagaraStatelessRangeVector3 & Range,ENiagaraCoordinateSpace SourceSpace) const
```

AST · строки 75–78

```
77 Возвращает SpaceTransforms.TransformPosition(SourceSpace, GetRendererParameterValue(Range.ParameterOffset, Range.Min))
```

<a id="sym-376372"></a>

## FNiagaraStatelessSetShaderParameterContext::ValidateIncludeStructType

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessSetShaderParameterContext.cpp, строка 81 · function

```
void FNiagaraStatelessSetShaderParameterContext::ValidateIncludeStructType(uint32 StructOffset,const FShaderParametersMetadata * StructMetaData) const
```

AST · строки 81–101

```
83 Перебор — for (const FShaderParametersMetadata::FMember& Member : ShaderParametersMetadata->GetMembers())
85   Если (Member.GetOffset() != StructOffset)
87     Переходит к следующей итерации — continue;
90   Если (Member.GetBaseType() == UBMT_INCLUDED_STRUCT && Member.GetStructMetadata() && Member.GetStructMetadata()->GetLayout() == StructMetaData->GetLayout())
92     Завершает вызов без значения
95   Объявляет — const TCHAR* StructType = Member.GetStructMetadata() ? Member.GetStructMetadata()->GetStructTypeName() : TEXT("null");
96   Вызывает UE_LOGF(LogNiagara, Fatal, "Shader parameter struct member (%ls) at offset (%u) is not of type (%ls) struct type is (%ls)", Member.GetName(), StructOffset, StructMetaData->GetStructTypeName(), StructType)
97   Завершает вызов без значения
100 Вызывает UE_LOGF(LogNiagara, Fatal, "Failed to find shader parameter struct member type (%ls) at offset (%u)", StructMetaData->GetStructTypeName(), StructOffset)
```

<a id="sym-376373"></a>

## FNiagaraStatelessSpawnInfo::IsValid

Plugins/FX/Niagara/Source/Niagara/Private/Stateless/NiagaraStatelessSpawnInfo.cpp, строка 7 · function

```
bool FNiagaraStatelessSpawnInfo::IsValid(TOptional<float> LoopDuration) const
```

AST · строки 7–25

```
9 Если (bEnabled)
11   Выбор ветви — switch (Type)
13     Ветка ENiagaraStatelessSpawnInfoType::Burst
14       Возвращает (Amount.Min + Amount.Max) > 0 && SpawnTime >= 0.0f && SpawnTime < LoopDuration.Get(SpawnTime + UE_SMALL_NUMBER)
16     Ветка ENiagaraStatelessSpawnInfoType::Rate
17       Возвращает (Rate.Min + Rate.Max) > 0.0f
19     Ветка default
20       Вызывает checkNoEntry()
21       Возвращает false
24 Возвращает false
```

<a id="sym-376374"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/FX/Niagara/Source/Niagara/Private/VolumeCache.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogVolumeCache,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-376375"></a>

## FOpenVDBCacheData::FOpenVDBCacheData

Plugins/FX/Niagara/Source/Niagara/Private/VolumeCache.cpp, строка 25 · function

```
FOpenVDBCacheData::FOpenVDBCacheData()
```

AST · строки 25–25

```
25 Инициализирует — : TotalMemoryUsage(0)
25 Пустое тело функции.
```

<a id="sym-376376"></a>

## FOpenVDBCacheData::~FOpenVDBCacheData

Plugins/FX/Niagara/Source/Niagara/Private/VolumeCache.cpp, строка 27 · function

```
FOpenVDBCacheData::~FOpenVDBCacheData()
```

AST · строки 27–31

```
29 Вызывает OpenVDBGrids.Reset()
30 Записывает в DenseGridPtr значение nullptr
```

<a id="sym-376377"></a>

## FOpenVDBCacheData::Init

Plugins/FX/Niagara/Source/Niagara/Private/VolumeCache.cpp, строка 33 · prototype

```
void FOpenVDBCacheData::Init(FIntVector Resolution)
```

[Разбор связанной реализации](symbols-0377.md#sym-376392)

<a id="sym-376378"></a>

## FOpenVDBCacheData::LoadFile

Plugins/FX/Niagara/Source/Niagara/Private/VolumeCache.cpp, строка 34 · prototype

```
bool FOpenVDBCacheData::LoadFile(FString Path,int frame)
```

[Разбор связанной реализации](symbols-0377.md#sym-376393)

<a id="sym-376379"></a>

## FOpenVDBCacheData::UnloadFile

Plugins/FX/Niagara/Source/Niagara/Private/VolumeCache.cpp, строка 35 · prototype

```
bool FOpenVDBCacheData::UnloadFile(int frame)
```

[Разбор связанной реализации](symbols-0377.md#sym-376394)

<a id="sym-376380"></a>

## FOpenVDBCacheData::LoadRange

Plugins/FX/Niagara/Source/Niagara/Private/VolumeCache.cpp, строка 36 · prototype

```
bool FOpenVDBCacheData::LoadRange(FString Path,int Start,int End)
```

[Разбор связанной реализации](symbols-0377.md#sym-376395)

<a id="sym-376381"></a>

## FOpenVDBCacheData::UnloadAll

Plugins/FX/Niagara/Source/Niagara/Private/VolumeCache.cpp, строка 37 · prototype

```
void FOpenVDBCacheData::UnloadAll()
```

[Разбор связанной реализации](symbols-0377.md#sym-376396)

<a id="sym-376382"></a>

## FOpenVDBCacheData::Fill3DTexture_RenderThread

Plugins/FX/Niagara/Source/Niagara/Private/VolumeCache.cpp, строка 38 · prototype

```
bool FOpenVDBCacheData::Fill3DTexture_RenderThread(int frame,FTextureRHIRef TextureToFill,FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-0377.md#sym-376397)

<a id="sym-376383"></a>

## FOpenVDBCacheData::Fill3DTexture

Plugins/FX/Niagara/Source/Niagara/Private/VolumeCache.cpp, строка 39 · prototype

```
bool FOpenVDBCacheData::Fill3DTexture(int frame,FTextureRHIRef TextureToFill)
```

[Разбор связанной реализации](symbols-0377.md#sym-376398)

<a id="sym-376384"></a>

## UVolumeCache::UVolumeCache

Plugins/FX/Niagara/Source/Niagara/Private/VolumeCache.cpp, строка 57 · function

```
UVolumeCache::UVolumeCache(const FObjectInitializer & ObjectInitializer)
```

AST · строки 57–60

```
58 Инициализирует — : Super(ObjectInitializer), CachedVolumeFiles(nullptr)
59 Пустое тело функции.
```

<a id="sym-376385"></a>

## UVolumeCache::InitData

Plugins/FX/Niagara/Source/Niagara/Private/VolumeCache.cpp, строка 62 · function

```
void UVolumeCache::InitData()
```

AST · строки 62–86

```
64 Если (CachedVolumeFiles != nullptr)
66   Вызывает CachedVolumeFiles.Reset()
69 Выбор ветви — switch (CacheType)
71   Ветка EVolumeCacheType::OpenVDB
73     Ветка препроцессора — #if UE_USE_OPENVDB
74       Записывает в CachedVolumeFiles значение TSharedPtr<FVolumeCacheData>(new FOpenVDBCacheData())
75       Ветка препроцессора — #else
76         Вызывает UE_LOGF(LogVolumeCache, Warning, "OpenVDB not supported on the platform")
79     Выходит из ближайшего цикла или switch — break;
81   Ветка default
82     Вызывает UE_LOGF(LogVolumeCache, Warning, "Invalid Volume Cache type")
85 Вызывает CachedVolumeFiles->Init(Resolution)
```

<a id="sym-376386"></a>

## UVolumeCache::LoadRange

Plugins/FX/Niagara/Source/Niagara/Private/VolumeCache.cpp, строка 88 · function

```
bool UVolumeCache::LoadRange()
```

AST · строки 88–96

```
90 Если (CachedVolumeFiles == nullptr)
92   Вызывает InitData()
95 Возвращает CachedVolumeFiles->LoadRange(FilePath, FrameRangeStart, FrameRangeEnd)
```

<a id="sym-376387"></a>

## UVolumeCache::UnloadAll

Plugins/FX/Niagara/Source/Niagara/Private/VolumeCache.cpp, строка 98 · function

```
void UVolumeCache::UnloadAll()
```

AST · строки 98–104

```
100 Если (CachedVolumeFiles != nullptr)
102   Вызывает CachedVolumeFiles->UnloadAll()
```

<a id="sym-376388"></a>

## UVolumeCache::GetAssetPath

Plugins/FX/Niagara/Source/Niagara/Private/VolumeCache.cpp, строка 106 · function

```
FString UVolumeCache::GetAssetPath(int frame)
```

AST · строки 106–111

```
108 Вызывает check(CachedVolumeFiles != nullptr)
110 Возвращает CachedVolumeFiles->GetAssetPath(FilePath, frame)
```

<a id="sym-376389"></a>

## UVolumeCache::LoadFile

Plugins/FX/Niagara/Source/Niagara/Private/VolumeCache.cpp, строка 113 · function

```
bool UVolumeCache::LoadFile(int frame)
```

AST · строки 113–121

```
115 Если (CachedVolumeFiles == nullptr)
117   Вызывает InitData()
120 Возвращает CachedVolumeFiles->LoadFile(FilePath, frame)
```

<a id="sym-376390"></a>

## UVolumeCache::UnloadFile

Plugins/FX/Niagara/Source/Niagara/Private/VolumeCache.cpp, строка 123 · function

```
bool UVolumeCache::UnloadFile(int frame)
```

AST · строки 123–131

```
125 Если (CachedVolumeFiles == nullptr)
127   Вызывает InitData()
130 Возвращает CachedVolumeFiles->UnloadFile(frame)
```

<a id="sym-376391"></a>

## FVolumeCacheData::GetAssetPath

Plugins/FX/Niagara/Source/Niagara/Private/VolumeCache.cpp, строка 133 · function

```
FString FVolumeCacheData::GetAssetPath(FString PathFormat,int32 FrameIndex) const
```

AST · строки 133–142

```
135 Объявляет — const TMap<FString, FStringFormatArg> PathFormatArgs = { {TEXT("FrameIndex"), FString::Printf(TEXT("%03d"), FrameIndex)}, };
139 Объявляет — FString AssetPath = FString::Format(*PathFormat, PathFormatArgs);
140 Вызывает AssetPath.ReplaceInline(TEXT("//"), TEXT("/"))
141 Возвращает AssetPath
```

<a id="sym-376392"></a>

## FOpenVDBCacheData::Init

Plugins/FX/Niagara/Source/Niagara/Private/VolumeCache.cpp, строка 145 · function

```
void FOpenVDBCacheData::Init(FIntVector Resolution)
```

AST · строки 145–155

```
147 Объявляет — FScopeLock ScopeLock(&DenseGridGuard);
149 Вызывает DenseGridPtr.reset(new Vec4Dense(openvdb::CoordBBox(0, 0, 0, Resolution.X - 1, Resolution.Y - 1, Resolution.Z - 1), Vec4(0.0, 0.0, 0.0, 0.0)))
151 Если (OpenVDBGrids.Num() == 0)
153   Записывает в TotalMemoryUsage значение 0
```

<a id="sym-376393"></a>

## FOpenVDBCacheData::LoadFile

Plugins/FX/Niagara/Source/Niagara/Private/VolumeCache.cpp, строка 157 · function

```
bool FOpenVDBCacheData::LoadFile(FString Path,int frame)
```

AST · строки 157–268

```
161 Если (OpenVDBGrids.Contains(frame) && OpenVDBGrids[frame] != nullptr)
164   Объявляет — FScopeLock ScopeLock(&DenseGridGuard);
165   Если (DenseGridPtr == nullptr || (DenseGridPtr->bbox().dim() != openvdb::Coord(DenseResolution.X - 1, DenseResolution.Y - 1, DenseResolution.Z - 1)))
167     Вызывает Init(DenseResolution)
170   Объявляет — openvdb::tools::CopyToDense<Vec4Tree, Vec4Dense> Copier(OpenVDBGrids[frame]->tree(), *DenseGridPtr);
171   Вызывает Copier.copy()
173   Возвращает true
175 Иначе
177   Объявляет — FString FullPath = GetAssetPath(Path, frame);
178   Объявляет — std::string FileNameStr(TCHAR_TO_ANSI(*FullPath));
181   Объявляет — openvdb::io::File file(FileNameStr);
184   Защищённый блок — try
186     Вызывает file.open(false)
188     Обработчик исключения — catch (openvdb::Exception e)
190       Вызывает UE_LOGF(LogVolumeCache, Warning, "Cache File not Found: %ls", *FullPath)
191       Возвращает false
194   Объявляет — openvdb::MetaMap::Ptr Metadata = file.getMetadata();
196   Защищённый блок — try
198     Объявляет — FIntVector Size;
200     Записывает в Size.X значение Metadata->metaValue<int>("DenseResolutionX")
201     Записывает в Size.Y значение Metadata->metaValue<int>("DenseResolutionY")
202     Записывает в Size.Z значение Metadata->metaValue<int>("DenseResolutionZ")
203     Если (DenseResolution == FIntVector(-1, -1, -1))
205       Записывает в DenseResolution значение Size
207     Иначе
207       Если (DenseResolution != Size)
209         Вызывает UE_LOGF(LogVolumeCache, Warning, "Grids are not the same size: %ls", *FullPath)
210         Возвращает false
213     Объявляет — bool UseFloatGrids = Metadata->metaValue<bool>("FloatGridStorage");
215     Если (UseFloatGrids)
217       Вызывает UE_LOGF(LogVolumeCache, Warning, "Cache has float grids, which are not used for cache reading: %ls", *FullPath)
218       Возвращает false
220     Иначе
222       Объявляет — Vec4Grid::Ptr ColorGrid;
223       Записывает в ColorGrid значение openvdb::gridPtrCast<Vec4Grid>(file.readGrid(openvdb::Name("Color")))
225       Если (ColorGrid == nullptr)
227         Вызывает UE_LOGF(LogVolumeCache, Warning, "Cache has invalid grids: %ls", *FullPath)
228         Возвращает false
231       Вызывает OpenVDBGrids.Add(frame, ColorGrid)
234       Обновляет TotalMemoryUsage операцией += с ColorGrid->memUsage() / 1000000
237       Вызывает CacheQueue.Enqueue(frame)
240       Объявляет — int64 MaxMemory = GetDefault<UNiagaraSettings>()->SimCacheMaxCPUMemoryVolumetrics;
241       Если (TotalMemoryUsage > MaxMemory && !CacheQueue.IsEmpty())
243         Объявляет — int FrameToRemove = CacheQueue.Pop();
244         Вызывает UnloadFile(FrameToRemove)
248       Объявляет — FScopeLock ScopeLock(&DenseGridGuard);
249       Если (DenseGridPtr == nullptr || (DenseGridPtr->bbox().dim() != openvdb::Coord(DenseResolution.X - 1, DenseResolution.Y - 1, DenseResolution.Z - 1)))
251         Вызывает Init(DenseResolution)
255       Объявляет — openvdb::tools::CopyToDense<Vec4Tree, Vec4Dense> Copier(ColorGrid->tree(), *DenseGridPtr);
256       Вызывает Copier.copy()
259     Обработчик исключения — catch (openvdb::Exception e)
261       Вызывает UE_LOGF(LogVolumeCache, Warning, "No cache metadata found: %ls", *FullPath)
262       Возвращает false
265   Вызывает file.close()
267 Возвращает true
```

<a id="sym-376394"></a>

## FOpenVDBCacheData::UnloadFile

Plugins/FX/Niagara/Source/Niagara/Private/VolumeCache.cpp, строка 270 · function

```
bool FOpenVDBCacheData::UnloadFile(int frame)
```

AST · строки 270–282

```
272 Если (OpenVDBGrids.Contains(frame) && OpenVDBGrids[frame] != nullptr)
274   Обновляет TotalMemoryUsage операцией -= с OpenVDBGrids[frame]->memUsage() / 100000
275   Записывает в OpenVDBGrids[frame] значение nullptr
276   Вызывает OpenVDBGrids.Remove(frame)
278   Возвращает true
281 Возвращает false
```

<a id="sym-376395"></a>

## FOpenVDBCacheData::LoadRange

Plugins/FX/Niagara/Source/Niagara/Private/VolumeCache.cpp, строка 284 · function

```
bool FOpenVDBCacheData::LoadRange(FString Path,int Start,int End)
```

AST · строки 284–295

```
286 Цикл — for (int i = Start; i <= End; ++i)
288   Если (!LoadFile(Path, i))
290     Возвращает false
294 Возвращает true
```

<a id="sym-376396"></a>

## FOpenVDBCacheData::UnloadAll

Plugins/FX/Niagara/Source/Niagara/Private/VolumeCache.cpp, строка 297 · function

```
void FOpenVDBCacheData::UnloadAll()
```

AST · строки 297–303

```
299 Вызывает OpenVDBGrids.Reset()
300 Вызывает CacheQueue.Empty()
302 Записывает в TotalMemoryUsage значение 0
```

<a id="sym-376397"></a>

## FOpenVDBCacheData::Fill3DTexture_RenderThread

Plugins/FX/Niagara/Source/Niagara/Private/VolumeCache.cpp, строка 305 · function

```
bool FOpenVDBCacheData::Fill3DTexture_RenderThread(int frame,FTextureRHIRef TextureToFill,FRHICommandListImmediate & RHICmdList)
```

AST · строки 305–350

```
307 Если (OpenVDBGrids.Contains(frame) && OpenVDBGrids[frame] != nullptr)
309   Объявляет — FScopeLock ScopeLock(&DenseGridGuard);
310   Объявляет — uint8* DataPtr = (uint8*)DenseGridPtr->data();
312   Объявляет — const int32 FormatSize = GPixelFormats[TextureToFill->GetFormat()].BlockBytes;
314   Если (TextureToFill->GetSizeXYZ() != DenseResolution)
316     Вызывает UE_LOGF(LogVolumeCache, Warning, "Target texture resolution %ls doesn't match OpenVDB grid resolution %ls.  Regenerate your cache", *TextureToFill->GetSizeXYZ().ToString(), *DenseResolution.ToString())
318   Иначе
320     Объявляет — const FUpdateTextureRegion3D UpdateRegion(0, 0, 0, 0, 0, 0, DenseResolution.X, DenseResolution.Y, DenseResolution.Z);
321     Объявляет — FUpdateTexture3DData TheData = RHICmdList.BeginUpdateTexture3D(TextureToFill, 0, UpdateRegion);
323     Объявляет — const SIZE_T RowSize = static_cast<SIZE_T>(UpdateRegion.Width) * static_cast<SIZE_T>(FormatSize);
324     Объявляет — const SIZE_T SliceSize = static_cast<SIZE_T>(UpdateRegion.Height) * RowSize;
325     Если (TheData.RowPitch != RowSize || TheData.DepthPitch != SliceSize)
327       Цикл — for (int32 z=0; z < DenseResolution.Z; ++z)
329         Объявляет — uint8* DestRow = TheData.Data + (SIZE_T(TheData.DepthPitch) * SIZE_T(z));
330         Цикл — for (int32 y=0; y < DenseResolution.Y; ++y)
332           Вызывает FMemory::Memcpy(DestRow, DataPtr, RowSize)
333           Обновляет DestRow операцией += с TheData.RowPitch
334           Обновляет DataPtr операцией += с RowSize
338     Иначе
340       Объявляет — const SIZE_T MemorySize = static_cast<SIZE_T>(UpdateRegion.Depth) * SliceSize;
341       Вызывает FMemory::Memcpy(TheData.Data, DataPtr, MemorySize)
343     Вызывает RHICmdList.EndUpdateTexture3D(TheData)
346   Возвращает true
349 Возвращает false
```

<a id="sym-376398"></a>

## FOpenVDBCacheData::Fill3DTexture

Plugins/FX/Niagara/Source/Niagara/Private/VolumeCache.cpp, строка 352 · function

```
bool FOpenVDBCacheData::Fill3DTexture(int frame,FTextureRHIRef TextureToFill)
```

AST · строки 352–365

```
354 Если (OpenVDBGrids.Contains(frame) && OpenVDBGrids[frame] != nullptr)
356   Вызывает ENQUEUE_RENDER_COMMAND(FUpdateData)( [this, frame, TextureToFill](FRHICommandListImmediate& RHICmdList) { Fill3DTexture_RenderThread(frame, TextureToFill, RHICmdList); } )
362   Возвращает true
364 Возвращает false
```

<a id="sym-376399"></a>

## FOpenVDBCacheData::Fill3DTexture::__anon7ce5e1ce0102

Plugins/FX/Niagara/Source/Niagara/Private/VolumeCache.cpp, строка 358 · function

```
FOpenVDBCacheData::Fill3DTexture::__anon7ce5e1ce0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 358–360

```
357 Захват лямбды — [this, frame, TextureToFill]
359 Вызывает Fill3DTexture_RenderThread(frame, TextureToFill, RHICmdList)
```

<a id="sym-376400"></a>

## OpenVDBTools::WriteImageDataToOpenVDBFile

Plugins/FX/Niagara/Source/Niagara/Private/VolumeCache.cpp, строка 367 · function

```
bool OpenVDBTools::WriteImageDataToOpenVDBFile(FStringView FilePath,FIntVector ImageSize,TArrayView<FFloat16Color> ImageData,bool UseFloatGrids)
```

AST · строки 367–495

```
369 Объявляет — openvdb::math::Transform::Ptr TransformPtr = openvdb::math::Transform::createLinearTransform(/*voxel size=*/1.0);
371 Объявляет — openvdb::FloatGrid::Ptr RGrid;
372 Объявляет — openvdb::FloatGrid::Ptr GGrid;
373 Объявляет — openvdb::FloatGrid::Ptr BGrid;
374 Объявляет — openvdb::FloatGrid::Ptr AGrid;
376 Объявляет — Vec4Grid::Ptr ColorGrid;
378 Если (UseFloatGrids)
380   Записывает в RGrid значение openvdb::FloatGrid::create(0.0)
381   Записывает в GGrid значение openvdb::FloatGrid::create(0.0)
382   Записывает в BGrid значение openvdb::FloatGrid::create(0.0)
383   Записывает в AGrid значение openvdb::FloatGrid::create(0.0)
385   Вызывает RGrid->setTransform(TransformPtr)
386   Вызывает GGrid->setTransform(TransformPtr)
387   Вызывает BGrid->setTransform(TransformPtr)
388   Вызывает AGrid->setTransform(TransformPtr)
390   Вызывает RGrid->setGridClass(openvdb::GRID_FOG_VOLUME)
391   Вызывает GGrid->setGridClass(openvdb::GRID_FOG_VOLUME)
392   Вызывает BGrid->setGridClass(openvdb::GRID_FOG_VOLUME)
393   Вызывает AGrid->setGridClass(openvdb::GRID_FOG_VOLUME)
395   Вызывает RGrid->setName("R")
396   Вызывает GGrid->setName("G")
397   Вызывает BGrid->setName("B")
398   Вызывает AGrid->setName("A")
400   Объявляет — openvdb::FloatGrid::Accessor Raccessor = RGrid->getAccessor();
401   Объявляет — openvdb::FloatGrid::Accessor Gaccessor = GGrid->getAccessor();
402   Объявляет — openvdb::FloatGrid::Accessor Baccessor = BGrid->getAccessor();
403   Объявляет — openvdb::FloatGrid::Accessor Aaccessor = AGrid->getAccessor();
405   Цикл — for (int z = 0; z < ImageSize.Z; ++z)
406     Цикл — for (int y = 0; y < ImageSize.Y; ++y)
407       Цикл — for (int x = 0; x < ImageSize.X; ++x)
408         Объявляет — uint32 LinearIndex = x + y * ImageSize.X + z * ImageSize.X * ImageSize.Y;
409         Объявляет — FFloat16Color CurrValue = ImageData[LinearIndex];
411         Вызывает Raccessor.setValue(openvdb::Coord(x, y, z), CurrValue.R.GetFloat())
412         Вызывает Gaccessor.setValue(openvdb::Coord(x, y, z), CurrValue.G.GetFloat())
413         Вызывает Baccessor.setValue(openvdb::Coord(x, y, z), CurrValue.B.GetFloat())
414         Вызывает Aaccessor.setValue(openvdb::Coord(x, y, z), CurrValue.A.GetFloat())
419 Иначе
421   Записывает в ColorGrid значение Vec4Grid::create(Vec4(0.0))
422   Вызывает ColorGrid->setTransform(TransformPtr)
423   Вызывает ColorGrid->setGridClass(openvdb::GRID_FOG_VOLUME)
424   Вызывает ColorGrid->setName("Color")
425   Объявляет — Vec4Grid::Accessor ColorAccessor = ColorGrid->getAccessor();
427   Цикл — for (int z = 0; z < ImageSize.Z; ++z)
428     Цикл — for (int y = 0; y < ImageSize.Y; ++y)
429       Цикл — for (int x = 0; x < ImageSize.X; ++x)
430         Объявляет — uint32 LinearIndex = x + y * ImageSize.X + z * ImageSize.X * ImageSize.Y;
431         Объявляет — FFloat16Color CurrValue = ImageData[LinearIndex];
433         Вызывает ColorAccessor.setValue(openvdb::Coord(x, y, z), Vec4(CurrValue.R.GetFloat(), CurrValue.G.GetFloat(), CurrValue.B.GetFloat(), CurrValue.A.GetFloat()))
440 Объявляет — FString Filename(FilePath);
441 Объявляет — std::string FileNameStr(TCHAR_TO_ANSI(*Filename));
443 Объявляет — openvdb::io::File file(FileNameStr);
446 Объявляет — openvdb::GridPtrVec grids;
448 Если (UseFloatGrids)
450   Вызывает openvdb::tools::pruneInactive(RGrid->tree())
451   Вызывает openvdb::tools::pruneInactive(GGrid->tree())
452   Вызывает openvdb::tools::pruneInactive(BGrid->tree())
453   Вызывает openvdb::tools::pruneInactive(AGrid->tree())
455   Вызывает RGrid->pruneGrid(0)
456   Вызывает GGrid->pruneGrid(0)
457   Вызывает BGrid->pruneGrid(0)
458   Вызывает AGrid->pruneGrid(0)
460   Вызывает grids.push_back(RGrid)
461   Вызывает grids.push_back(GGrid)
462   Вызывает grids.push_back(BGrid)
463   Вызывает grids.push_back(AGrid)
465 Иначе
467   Вызывает openvdb::tools::pruneInactive(ColorGrid->tree())
468   Вызывает ColorGrid->pruneGrid(0)
469   Вызывает grids.push_back(ColorGrid)
473 Объявляет — openvdb::MetaMap outMeta;
474 Вызывает outMeta.insertMeta("creator", openvdb::StringMetadata("Unreal Engine"))
477 Вызывает outMeta.insertMeta("FloatGridStorage", openvdb::BoolMetadata(UseFloatGrids))
480 Вызывает outMeta.insertMeta("DenseResolutionX", openvdb::Int32Metadata(ImageSize.X))
482 Вызывает outMeta.insertMeta("DenseResolutionY", openvdb::Int32Metadata(ImageSize.Y))
484 Вызывает outMeta.insertMeta("DenseResolutionZ", openvdb::Int32Metadata(ImageSize.Z))
488 Объявляет — uint32_t compressionFlags = openvdb::io::COMPRESS_BLOSC;
489 Вызывает file.setCompression(compressionFlags)
491 Вызывает file.write(grids, outMeta)
492 Вызывает file.close()
494 Возвращает true
```

<a id="sym-376401"></a>

## FMeshUvMappingUsage::FMeshUvMappingUsage

Plugins/FX/Niagara/Source/Niagara/Public/Experimental/NiagaraMeshUvMappingHandle.h, строка 13 · prototype

```
FMeshUvMappingUsage::FMeshUvMappingUsage()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-376402"></a>

## FMeshUvMappingUsage::FMeshUvMappingUsage

Plugins/FX/Niagara/Source/Niagara/Public/Experimental/NiagaraMeshUvMappingHandle.h, строка 14 · function

```
FMeshUvMappingUsage::FMeshUvMappingUsage(bool InRequiresCpuAccess,bool InrequiresGpuAccess)
```

AST · строки 14–17

```
15 Инициализирует — : RequiresCpuAccess(InRequiresCpuAccess) , RequiresGpuAccess(InrequiresGpuAccess)
17 Пустое тело функции.
```

<a id="sym-376403"></a>

## FMeshUvMappingUsage::IsValid

Plugins/FX/Niagara/Source/Niagara/Public/Experimental/NiagaraMeshUvMappingHandle.h, строка 19 · function

```
bool FMeshUvMappingUsage::IsValid() const
```

AST · строки 19–19

```
19 Возвращает RequiresCpuAccess || RequiresGpuAccess
```

<a id="sym-376404"></a>

## FMeshUvMappingHandleBase::FMeshUvMappingHandleBase

Plugins/FX/Niagara/Source/Niagara/Public/Experimental/NiagaraMeshUvMappingHandle.h, строка 27 · prototype

```
FMeshUvMappingHandleBase::FMeshUvMappingHandleBase()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-376405"></a>

## FMeshUvMappingHandleBase::FMeshUvMappingHandleBase

Plugins/FX/Niagara/Source/Niagara/Public/Experimental/NiagaraMeshUvMappingHandle.h, строка 28 · prototype

```
FMeshUvMappingHandleBase::FMeshUvMappingHandleBase(const FMeshUvMappingHandleBase & Other)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-376406"></a>

## FMeshUvMappingHandleBase::~FMeshUvMappingHandleBase

Plugins/FX/Niagara/Source/Niagara/Public/Experimental/NiagaraMeshUvMappingHandle.h, строка 29 · prototype

```
FMeshUvMappingHandleBase::~FMeshUvMappingHandleBase()
```

[Разбор связанной реализации](symbols-0370.md#sym-369059)

<a id="sym-376407"></a>

## FMeshUvMappingHandleBase::operator =

Plugins/FX/Niagara/Source/Niagara/Public/Experimental/NiagaraMeshUvMappingHandle.h, строка 30 · prototype

```
FMeshUvMappingHandleBase & FMeshUvMappingHandleBase::operator =(const FMeshUvMappingHandleBase & Other)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-376408"></a>

## FMeshUvMappingHandleBase::operator bool

Plugins/FX/Niagara/Source/Niagara/Public/Experimental/NiagaraMeshUvMappingHandle.h, строка 31 · prototype

```
FMeshUvMappingHandleBase::operator bool() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369061)

<a id="sym-376409"></a>

## FMeshUvMappingHandleBase::GetQuadTreeProxy

Plugins/FX/Niagara/Source/Niagara/Public/Experimental/NiagaraMeshUvMappingHandle.h, строка 33 · prototype

```
const FMeshUvMappingBufferProxy * FMeshUvMappingHandleBase::GetQuadTreeProxy() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369062)

<a id="sym-376410"></a>

## FMeshUvMappingHandleBase::GetUvSetIndex

Plugins/FX/Niagara/Source/Niagara/Public/Experimental/NiagaraMeshUvMappingHandle.h, строка 34 · prototype

```
int32 FMeshUvMappingHandleBase::GetUvSetIndex() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369063)

<a id="sym-376411"></a>

## FMeshUvMappingHandleBase::GetLodIndex

Plugins/FX/Niagara/Source/Niagara/Public/Experimental/NiagaraMeshUvMappingHandle.h, строка 35 · prototype

```
int32 FMeshUvMappingHandleBase::GetLodIndex() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369064)

<a id="sym-376412"></a>

## FMeshUvMappingHandleBase::PinAndInvalidateHandle

Plugins/FX/Niagara/Source/Niagara/Public/Experimental/NiagaraMeshUvMappingHandle.h, строка 36 · prototype

```
void FMeshUvMappingHandleBase::PinAndInvalidateHandle()
```

[Разбор связанной реализации](symbols-0370.md#sym-369065)

<a id="sym-376413"></a>

## FMeshUvMappingHandleBase::FMeshUvMappingHandleBase

Plugins/FX/Niagara/Source/Niagara/Public/Experimental/NiagaraMeshUvMappingHandle.h, строка 41 · prototype

```
FMeshUvMappingHandleBase::FMeshUvMappingHandleBase(FMeshUvMappingUsage InUsage,const TSharedPtr<FMeshUvMapping> & InUvMappingData,bool bNeedsDataImmediately)
```

[Разбор связанной реализации](symbols-0370.md#sym-369057)

<a id="sym-376414"></a>

## FMeshUvMappingHandleBase::FMeshUvMappingHandleBase

Plugins/FX/Niagara/Source/Niagara/Public/Experimental/NiagaraMeshUvMappingHandle.h, строка 42 · prototype

```
FMeshUvMappingHandleBase::FMeshUvMappingHandleBase(FMeshUvMappingHandleBase && Other)
```

[Разбор связанной реализации](symbols-0370.md#sym-369058)

<a id="sym-376415"></a>

## FMeshUvMappingHandleBase::operator =

Plugins/FX/Niagara/Source/Niagara/Public/Experimental/NiagaraMeshUvMappingHandle.h, строка 43 · prototype

```
FMeshUvMappingHandleBase & FMeshUvMappingHandleBase::operator =(FMeshUvMappingHandleBase && Other)
```

[Разбор связанной реализации](symbols-0370.md#sym-369060)

<a id="sym-376416"></a>

## TTypedMeshUvMappingHandle::TTypedMeshUvMappingHandle

Plugins/FX/Niagara/Source/Niagara/Public/Experimental/NiagaraMeshUvMappingHandle.h, строка 52 · prototype

```
TTypedMeshUvMappingHandle::TTypedMeshUvMappingHandle()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-376417"></a>

## TTypedMeshUvMappingHandle::TTypedMeshUvMappingHandle

Plugins/FX/Niagara/Source/Niagara/Public/Experimental/NiagaraMeshUvMappingHandle.h, строка 53 · function

```
TTypedMeshUvMappingHandle::TTypedMeshUvMappingHandle(FMeshUvMappingUsage InUsage,const TSharedPtr<MappingType> & InUvMappingData,bool bNeedsDataImmediately)
```

AST · строки 53–54

```
54 Инициализирует — : FMeshUvMappingHandleBase(InUsage, InUvMappingData, bNeedsDataImmediately)
54 Пустое тело функции.
```

<a id="sym-376418"></a>

## TTypedMeshUvMappingHandle::TTypedMeshUvMappingHandle

Plugins/FX/Niagara/Source/Niagara/Public/Experimental/NiagaraMeshUvMappingHandle.h, строка 56 · function

```
TTypedMeshUvMappingHandle::TTypedMeshUvMappingHandle(TTypedMeshUvMappingHandle<MappingType> && Other)
```

AST · строки 56–57

```
57 Инициализирует — : FMeshUvMappingHandleBase(Other)
57 Пустое тело функции.
```

<a id="sym-376419"></a>

## TTypedMeshUvMappingHandle::operator =

Plugins/FX/Niagara/Source/Niagara/Public/Experimental/NiagaraMeshUvMappingHandle.h, строка 59 · function

```
TTypedMeshUvMappingHandle<MappingType> & TTypedMeshUvMappingHandle::operator =(TTypedMeshUvMappingHandle<MappingType> && Other)
```

Границы Ctags · строки 59–63

```
61 Вызывает FMeshUvMappingHandleBase::operator=(MoveTemp(Other))
62 Возвращает *this
```

<a id="sym-376420"></a>

## TTypedMeshUvMappingHandle::GetMappingData

Plugins/FX/Niagara/Source/Niagara/Public/Experimental/NiagaraMeshUvMappingHandle.h, строка 65 · function

```
const MappingType * TTypedMeshUvMappingHandle::GetMappingData() const
```

AST · строки 65–73

```
67 Если (UvMappingData)
69   Возвращает static_cast<const MappingType*>(UvMappingData.Get())
72 Возвращает nullptr
```

<a id="sym-376421"></a>

## INiagaraEditorOnlyDataUtilities::CreateDefaultScriptSource

Plugins/FX/Niagara/Source/Niagara/Public/INiagaraEditorOnlyDataUtlities.h, строка 19 · prototype

```
UNiagaraScriptSourceBase * INiagaraEditorOnlyDataUtilities::CreateDefaultScriptSource(UObject * InOuter) const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-376422"></a>

## INiagaraEditorOnlyDataUtilities::CreateDefaultEditorData

Plugins/FX/Niagara/Source/Niagara/Public/INiagaraEditorOnlyDataUtlities.h, строка 21 · prototype

```
UNiagaraEditorDataBase * INiagaraEditorOnlyDataUtilities::CreateDefaultEditorData(UObject * InOuter) const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-376423"></a>

## INiagaraEditorOnlyDataUtilities::CreateDefaultEditorParameters

Plugins/FX/Niagara/Source/Niagara/Public/INiagaraEditorOnlyDataUtlities.h, строка 23 · prototype

```
UNiagaraEditorParametersAdapterBase * INiagaraEditorOnlyDataUtilities::CreateDefaultEditorParameters(UObject * InOuter) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-376424"></a>

## INiagaraEditorOnlyDataUtilities::CreateClassUsageAssetRegistryTag

Plugins/FX/Niagara/Source/Niagara/Public/INiagaraEditorOnlyDataUtlities.h, строка 25 · prototype

```
UObject::FAssetRegistryTag INiagaraEditorOnlyDataUtilities::CreateClassUsageAssetRegistryTag(const UObject * SourceObject) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-376425"></a>

## INiagaraEditorOnlyDataUtilities::CreateErrorMessage

Plugins/FX/Niagara/Source/Niagara/Public/INiagaraEditorOnlyDataUtlities.h, строка 27 · prototype

```
UNiagaraMessageDataBase * INiagaraEditorOnlyDataUtilities::CreateErrorMessage(UObject * InOuter,FText InMessageShort,FText InMessageLong,FName InTopicName,bool bInAllowDismissal=false) const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-376426"></a>

## INiagaraEditorOnlyDataUtilities::CreateWarningMessage

Plugins/FX/Niagara/Source/Niagara/Public/INiagaraEditorOnlyDataUtlities.h, строка 29 · prototype

```
UNiagaraMessageDataBase * INiagaraEditorOnlyDataUtilities::CreateWarningMessage(UObject * InOuter,FText InMessageShort,FText InMessageLong,FName InTopicName,bool bInAllowDismissal=false) const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-376427"></a>

## INiagaraEditorOnlyDataUtilities::IsEditorDataInterfaceInstance

Plugins/FX/Niagara/Source/Niagara/Public/INiagaraEditorOnlyDataUtlities.h, строка 31 · prototype

```
bool INiagaraEditorOnlyDataUtilities::IsEditorDataInterfaceInstance(const UNiagaraDataInterface * DataInterface) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-376428"></a>

## INiagaraEditorOnlyDataUtilities::GetResolvedRuntimeInstanceForEditorDataInterfaceInstance

Plugins/FX/Niagara/Source/Niagara/Public/INiagaraEditorOnlyDataUtlities.h, строка 33 · prototype

```
UNiagaraDataInterface * INiagaraEditorOnlyDataUtilities::GetResolvedRuntimeInstanceForEditorDataInterfaceInstance(const UNiagaraSystem & OwningSystem,UNiagaraDataInterface & EditorDataInterfaceInstance) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-376429"></a>

## INiagaraEditorOnlyDataUtilities::GetSystemStateData

Plugins/FX/Niagara/Source/Niagara/Public/INiagaraEditorOnlyDataUtlities.h, строка 35 · prototype

```
TOptional<FNiagaraSystemStateData> INiagaraEditorOnlyDataUtilities::GetSystemStateData(const UNiagaraSystem & System) const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-376430"></a>

## INiagaraEditorOnlyDataUtilities::GetResetSimulationOnParameterChange

Plugins/FX/Niagara/Source/Niagara/Public/INiagaraEditorOnlyDataUtlities.h, строка 37 · prototype

```
bool INiagaraEditorOnlyDataUtilities::GetResetSimulationOnParameterChange() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-376431"></a>

## INiagaraEditorOnlyDataUtilities::MoveUserAssetTagsToMetaData

Plugins/FX/Niagara/Source/Niagara/Public/INiagaraEditorOnlyDataUtlities.h, строка 39 · prototype

```
void INiagaraEditorOnlyDataUtilities::MoveUserAssetTagsToMetaData(UObject * NiagaraAsset) const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-376432"></a>

## INiagaraMergeManager::FMergeEmitterResults::FMergeEmitterResults

Plugins/FX/Niagara/Source/Niagara/Public/INiagaraMergeManager.h, строка 26 · function

```
INiagaraMergeManager::FMergeEmitterResults::FMergeEmitterResults()
```

AST · строки 26–32

```
27 Инициализирует — : MergeResult(EMergeEmitterResult::None) , MergeNiagaraMessage(nullptr) , bModifiedGraph(false) , MergedInstance(nullptr)
31 Пустое тело функции.
```

<a id="sym-376433"></a>

## INiagaraMergeManager::FMergeEmitterResults::GetErrorMessagesString

Plugins/FX/Niagara/Source/Niagara/Public/INiagaraMergeManager.h, строка 40 · function

```
FString INiagaraMergeManager::FMergeEmitterResults::GetErrorMessagesString() const
```

AST · строки 40–48

```
42 Объявляет — TArray<FString> ErrorMessageStrings;
43 Перебор — for (FText ErrorMessage : ErrorMessages)
45   Вызывает ErrorMessageStrings.Add(ErrorMessage.ToString())
47 Возвращает FString::Join(ErrorMessageStrings, TEXT("\n"))
```

<a id="sym-376434"></a>

## INiagaraMergeManager::MergeEmitter

Plugins/FX/Niagara/Source/Niagara/Public/INiagaraMergeManager.h, строка 51 · prototype

```
FMergeEmitterResults INiagaraMergeManager::MergeEmitter(const FVersionedNiagaraEmitter & Parent,const FVersionedNiagaraEmitter & ParentAtLastMerge,const FVersionedNiagaraEmitter & Instance) const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-376435"></a>

## INiagaraMergeManager::DiffEditableProperties

Plugins/FX/Niagara/Source/Niagara/Public/INiagaraMergeManager.h, строка 53 · prototype

```
void INiagaraMergeManager::DiffEditableProperties(const void * BaseDataAddress,const void * OtherDataAddress,UStruct & Struct,TArray<FProperty * > & OutDifferentProperties) const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-376436"></a>

## INiagaraMergeManager::CopyPropertiesToBase

Plugins/FX/Niagara/Source/Niagara/Public/INiagaraMergeManager.h, строка 55 · prototype

```
void INiagaraMergeManager::CopyPropertiesToBase(void * BaseDataAddress,const void * OtherDataAddress,TArray<FProperty * > PropertiesToCopy) const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-376437"></a>

## INiagaraMergeManager::~INiagaraMergeManager

Plugins/FX/Niagara/Source/Niagara/Public/INiagaraMergeManager.h, строка 57 · prototype

```
INiagaraMergeManager::~INiagaraMergeManager()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-376438"></a>

## INiagaraVerseReflectionUtilities::~INiagaraVerseReflectionUtilities

Plugins/FX/Niagara/Source/Niagara/Public/INiagaraVerseReflectionUtilities.h, строка 14 · prototype

```
INiagaraVerseReflectionUtilities::~INiagaraVerseReflectionUtilities()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-376439"></a>

## INiagaraVerseReflectionUtilities::GetDefaultAccessLevelForVariable

Plugins/FX/Niagara/Source/Niagara/Public/INiagaraVerseReflectionUtilities.h, строка 16 · prototype

```
ENiagaraParameterAccessLevel INiagaraVerseReflectionUtilities::GetDefaultAccessLevelForVariable(const FNiagaraVariableBase & Variable) const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-376440"></a>

## INiagaraVerseReflectionUtilities::IsValidVariableName

Plugins/FX/Niagara/Source/Niagara/Public/INiagaraVerseReflectionUtilities.h, строка 19 · prototype

```
TOptional<FText> INiagaraVerseReflectionUtilities::IsValidVariableName(const FString & VariableName) const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-376441"></a>

## INiagaraVerseReflectionUtilities::IsValidVariableType

Plugins/FX/Niagara/Source/Niagara/Public/INiagaraVerseReflectionUtilities.h, строка 22 · prototype

```
TOptional<FText> INiagaraVerseReflectionUtilities::IsValidVariableType(const FNiagaraTypeDefinition & TypeDef) const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-376442"></a>

## INiagaraVerseReflectionUtilities::IsValidVariable

Plugins/FX/Niagara/Source/Niagara/Public/INiagaraVerseReflectionUtilities.h, строка 25 · prototype

```
TOptional<FText> INiagaraVerseReflectionUtilities::IsValidVariable(const FNiagaraVariableBase & Variable) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-376443"></a>

## UMovieSceneNiagaraSystemSpawnSection::UMovieSceneNiagaraSystemSpawnSection

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/MovieSceneNiagaraSystemSpawnSection.h, строка 46 · prototype

```
UMovieSceneNiagaraSystemSpawnSection::UMovieSceneNiagaraSystemSpawnSection()
```

[Разбор связанной реализации](symbols-0370.md#sym-369096)

<a id="sym-376444"></a>

## UMovieSceneNiagaraSystemSpawnSection::GetSectionStartBehavior

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/MovieSceneNiagaraSystemSpawnSection.h, строка 49 · prototype

```
ENiagaraSystemSpawnSectionStartBehavior UMovieSceneNiagaraSystemSpawnSection::GetSectionStartBehavior() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369097)

<a id="sym-376445"></a>

## UMovieSceneNiagaraSystemSpawnSection::SetSectionStartBehavior

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/MovieSceneNiagaraSystemSpawnSection.h, строка 51 · prototype

```
void UMovieSceneNiagaraSystemSpawnSection::SetSectionStartBehavior(ENiagaraSystemSpawnSectionStartBehavior InBehavior)
```

[Разбор связанной реализации](symbols-0370.md#sym-369098)

<a id="sym-376446"></a>

## UMovieSceneNiagaraSystemSpawnSection::GetSectionEvaluateBehavior

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/MovieSceneNiagaraSystemSpawnSection.h, строка 54 · prototype

```
ENiagaraSystemSpawnSectionEvaluateBehavior UMovieSceneNiagaraSystemSpawnSection::GetSectionEvaluateBehavior() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369099)

<a id="sym-376447"></a>

## UMovieSceneNiagaraSystemSpawnSection::SetSectionEvaluateBehavior

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/MovieSceneNiagaraSystemSpawnSection.h, строка 56 · prototype

```
void UMovieSceneNiagaraSystemSpawnSection::SetSectionEvaluateBehavior(ENiagaraSystemSpawnSectionEvaluateBehavior InBehavior)
```

[Разбор связанной реализации](symbols-0370.md#sym-369100)

<a id="sym-376448"></a>

## UMovieSceneNiagaraSystemSpawnSection::GetSectionEndBehavior

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/MovieSceneNiagaraSystemSpawnSection.h, строка 59 · prototype

```
ENiagaraSystemSpawnSectionEndBehavior UMovieSceneNiagaraSystemSpawnSection::GetSectionEndBehavior() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369101)

<a id="sym-376449"></a>

## UMovieSceneNiagaraSystemSpawnSection::SetSectionEndBehavior

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/MovieSceneNiagaraSystemSpawnSection.h, строка 61 · prototype

```
void UMovieSceneNiagaraSystemSpawnSection::SetSectionEndBehavior(ENiagaraSystemSpawnSectionEndBehavior InBehavior)
```

[Разбор связанной реализации](symbols-0370.md#sym-369102)

<a id="sym-376450"></a>

## UMovieSceneNiagaraSystemSpawnSection::GetAgeUpdateMode

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/MovieSceneNiagaraSystemSpawnSection.h, строка 64 · prototype

```
ENiagaraAgeUpdateMode UMovieSceneNiagaraSystemSpawnSection::GetAgeUpdateMode() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369103)

<a id="sym-376451"></a>

## UMovieSceneNiagaraSystemSpawnSection::SetAgeUpdateMode

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/MovieSceneNiagaraSystemSpawnSection.h, строка 66 · prototype

```
void UMovieSceneNiagaraSystemSpawnSection::SetAgeUpdateMode(ENiagaraAgeUpdateMode InMode)
```

[Разбор связанной реализации](symbols-0370.md#sym-369104)

<a id="sym-376452"></a>

## UMovieSceneNiagaraSystemSpawnSection::GetAllowScalability

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/MovieSceneNiagaraSystemSpawnSection.h, строка 69 · prototype

```
bool UMovieSceneNiagaraSystemSpawnSection::GetAllowScalability() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369105)

<a id="sym-376453"></a>

## UMovieSceneNiagaraSystemSpawnSection::SetAllowScalability

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/MovieSceneNiagaraSystemSpawnSection.h, строка 71 · prototype

```
void UMovieSceneNiagaraSystemSpawnSection::SetAllowScalability(bool bInAllowScalability)
```

[Разбор связанной реализации](symbols-0370.md#sym-369106)

<a id="sym-376454"></a>

## FNiagaraSharedMarkerToken::Execute

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/MovieSceneNiagaraSystemTrack.h, строка 12 · function

```
void FNiagaraSharedMarkerToken::Execute(FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player)
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-376455"></a>

## UMovieSceneNiagaraSystemTrack::SupportsType

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/MovieSceneNiagaraSystemTrack.h, строка 23 · prototype

```
bool UMovieSceneNiagaraSystemTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369107)

<a id="sym-376456"></a>

## UMovieSceneNiagaraSystemTrack::CreateNewSection

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/MovieSceneNiagaraSystemTrack.h, строка 24 · prototype

```
UMovieSceneSection * UMovieSceneNiagaraSystemTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0370.md#sym-369108)

<a id="sym-376457"></a>

## UMovieSceneNiagaraSystemTrack::CreateTemplateForSection

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/MovieSceneNiagaraSystemTrack.h, строка 25 · prototype

```
FMovieSceneEvalTemplatePtr UMovieSceneNiagaraSystemTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369109)

<a id="sym-376458"></a>

## UMovieSceneNiagaraSystemTrack::PostCompile

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/MovieSceneNiagaraSystemTrack.h, строка 26 · prototype

```
void UMovieSceneNiagaraSystemTrack::PostCompile(FMovieSceneEvaluationTrack & OutTrack,const FMovieSceneTrackCompilerArgs & Args) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369110)

<a id="sym-376459"></a>

## UMovieSceneNiagaraSystemTrack::PopulateEvaluationTree

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/MovieSceneNiagaraSystemTrack.h, строка 27 · prototype

```
bool UMovieSceneNiagaraSystemTrack::PopulateEvaluationTree(TMovieSceneEvaluationTree<FMovieSceneTrackEvaluationData> & OutData) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369112)

<a id="sym-376460"></a>

## UMovieSceneNiagaraTrack::AddSection

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/MovieSceneNiagaraTrack.h, строка 14 · prototype

```
void UMovieSceneNiagaraTrack::AddSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0370.md#sym-369128)

<a id="sym-376461"></a>

## UMovieSceneNiagaraTrack::GetAllSections

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/MovieSceneNiagaraTrack.h, строка 15 · prototype

```
const TArray<UMovieSceneSection * > & UMovieSceneNiagaraTrack::GetAllSections() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369129)

<a id="sym-376462"></a>

## UMovieSceneNiagaraTrack::HasSection

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/MovieSceneNiagaraTrack.h, строка 16 · prototype

```
bool UMovieSceneNiagaraTrack::HasSection(const UMovieSceneSection & Section) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369130)

<a id="sym-376463"></a>

## UMovieSceneNiagaraTrack::IsEmpty

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/MovieSceneNiagaraTrack.h, строка 17 · prototype

```
bool UMovieSceneNiagaraTrack::IsEmpty() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369131)

<a id="sym-376464"></a>

## UMovieSceneNiagaraTrack::RemoveAllAnimationData

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/MovieSceneNiagaraTrack.h, строка 18 · prototype

```
void UMovieSceneNiagaraTrack::RemoveAllAnimationData()
```

[Разбор связанной реализации](symbols-0370.md#sym-369132)

<a id="sym-376465"></a>

## UMovieSceneNiagaraTrack::RemoveSection

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/MovieSceneNiagaraTrack.h, строка 19 · prototype

```
void UMovieSceneNiagaraTrack::RemoveSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0370.md#sym-369133)

<a id="sym-376466"></a>

## UMovieSceneNiagaraTrack::RemoveSectionAt

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/MovieSceneNiagaraTrack.h, строка 20 · prototype

```
void UMovieSceneNiagaraTrack::RemoveSectionAt(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0370.md#sym-369134)

<a id="sym-376467"></a>

## UMovieSceneNiagaraBoolParameterTrack::SupportsType

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/Parameters/MovieSceneNiagaraBoolParameterTrack.h, строка 17 · prototype

```
bool UMovieSceneNiagaraBoolParameterTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369142)

Комментарий исходника

```
UMovieSceneTrack interface.
```

<a id="sym-376468"></a>

## UMovieSceneNiagaraBoolParameterTrack::CreateNewSection

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/Parameters/MovieSceneNiagaraBoolParameterTrack.h, строка 18 · prototype

```
UMovieSceneSection * UMovieSceneNiagaraBoolParameterTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0370.md#sym-369143)

<a id="sym-376469"></a>

## UMovieSceneNiagaraBoolParameterTrack::SetSectionChannelDefaults

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/Parameters/MovieSceneNiagaraBoolParameterTrack.h, строка 19 · prototype

```
void UMovieSceneNiagaraBoolParameterTrack::SetSectionChannelDefaults(UMovieSceneSection * Section,const TArray<uint8> & DefaultValueData) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369144)

<a id="sym-376470"></a>

## UMovieSceneNiagaraBoolParameterTrack::CreateTemplateForSection

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/Parameters/MovieSceneNiagaraBoolParameterTrack.h, строка 20 · prototype

```
FMovieSceneEvalTemplatePtr UMovieSceneNiagaraBoolParameterTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369145)

<a id="sym-376471"></a>

## UMovieSceneNiagaraColorParameterTrack::SupportsType

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/Parameters/MovieSceneNiagaraColorParameterTrack.h, строка 17 · prototype

```
bool UMovieSceneNiagaraColorParameterTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369153)

Комментарий исходника

```
UMovieSceneTrack interface.
```

<a id="sym-376472"></a>

## UMovieSceneNiagaraColorParameterTrack::CreateNewSection

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/Parameters/MovieSceneNiagaraColorParameterTrack.h, строка 18 · prototype

```
UMovieSceneSection * UMovieSceneNiagaraColorParameterTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0370.md#sym-369154)

<a id="sym-376473"></a>

## UMovieSceneNiagaraColorParameterTrack::SetSectionChannelDefaults

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/Parameters/MovieSceneNiagaraColorParameterTrack.h, строка 19 · prototype

```
void UMovieSceneNiagaraColorParameterTrack::SetSectionChannelDefaults(UMovieSceneSection * Section,const TArray<uint8> & DefaultValueData) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369155)

<a id="sym-376474"></a>

## UMovieSceneNiagaraColorParameterTrack::CreateTemplateForSection

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/Parameters/MovieSceneNiagaraColorParameterTrack.h, строка 20 · prototype

```
FMovieSceneEvalTemplatePtr UMovieSceneNiagaraColorParameterTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369156)

<a id="sym-376475"></a>

## UMovieSceneNiagaraFloatParameterTrack::SupportsType

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/Parameters/MovieSceneNiagaraFloatParameterTrack.h, строка 17 · prototype

```
bool UMovieSceneNiagaraFloatParameterTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369164)

Комментарий исходника

```
UMovieSceneTrack interface.
```

<a id="sym-376476"></a>

## UMovieSceneNiagaraFloatParameterTrack::CreateNewSection

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/Parameters/MovieSceneNiagaraFloatParameterTrack.h, строка 18 · prototype

```
UMovieSceneSection * UMovieSceneNiagaraFloatParameterTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0370.md#sym-369165)

<a id="sym-376477"></a>

## UMovieSceneNiagaraFloatParameterTrack::SetSectionChannelDefaults

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/Parameters/MovieSceneNiagaraFloatParameterTrack.h, строка 19 · prototype

```
void UMovieSceneNiagaraFloatParameterTrack::SetSectionChannelDefaults(UMovieSceneSection * Section,const TArray<uint8> & DefaultValueData) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369166)

<a id="sym-376478"></a>

## UMovieSceneNiagaraFloatParameterTrack::CreateTemplateForSection

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/Parameters/MovieSceneNiagaraFloatParameterTrack.h, строка 20 · prototype

```
FMovieSceneEvalTemplatePtr UMovieSceneNiagaraFloatParameterTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369167)

<a id="sym-376479"></a>

## UMovieSceneNiagaraIntegerParameterTrack::SupportsType

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/Parameters/MovieSceneNiagaraIntegerParameterTrack.h, строка 17 · prototype

```
bool UMovieSceneNiagaraIntegerParameterTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369175)

Комментарий исходника

```
UMovieSceneTrack interface.
```

<a id="sym-376480"></a>

## UMovieSceneNiagaraIntegerParameterTrack::CreateNewSection

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/Parameters/MovieSceneNiagaraIntegerParameterTrack.h, строка 18 · prototype

```
UMovieSceneSection * UMovieSceneNiagaraIntegerParameterTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0370.md#sym-369176)

<a id="sym-376481"></a>

## UMovieSceneNiagaraIntegerParameterTrack::SetSectionChannelDefaults

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/Parameters/MovieSceneNiagaraIntegerParameterTrack.h, строка 19 · prototype

```
void UMovieSceneNiagaraIntegerParameterTrack::SetSectionChannelDefaults(UMovieSceneSection * Section,const TArray<uint8> & DefaultValueData) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369177)

<a id="sym-376482"></a>

## UMovieSceneNiagaraIntegerParameterTrack::CreateTemplateForSection

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/Parameters/MovieSceneNiagaraIntegerParameterTrack.h, строка 20 · prototype

```
FMovieSceneEvalTemplatePtr UMovieSceneNiagaraIntegerParameterTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369178)

<a id="sym-376483"></a>

## UMovieSceneNiagaraParameterTrack::GetParameter

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/Parameters/MovieSceneNiagaraParameterTrack.h, строка 18 · prototype

```
const FNiagaraVariable & UMovieSceneNiagaraParameterTrack::GetParameter() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369197)

Комментарий исходника

```
Gets the parameter for this parameter track.
```

<a id="sym-376484"></a>

## UMovieSceneNiagaraParameterTrack::SetParameter

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/Parameters/MovieSceneNiagaraParameterTrack.h, строка 21 · prototype

```
void UMovieSceneNiagaraParameterTrack::SetParameter(FNiagaraVariable InParameter)
```

[Разбор связанной реализации](symbols-0370.md#sym-369198)

Комментарий исходника

```
Sets the parameter for this parameter track .
```

<a id="sym-376485"></a>

## UMovieSceneNiagaraParameterTrack::SetSectionChannelDefaults

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/Parameters/MovieSceneNiagaraParameterTrack.h, строка 23 · function

```
void UMovieSceneNiagaraParameterTrack::SetSectionChannelDefaults(UMovieSceneSection * Section,const TArray<uint8> & DefaultValueData) const
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-376486"></a>

## UMovieSceneNiagaraParameterTrack::GetEditableChannelFromProxy

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/Parameters/MovieSceneNiagaraParameterTrack.h, строка 27 · function

```
ChannelType * UMovieSceneNiagaraParameterTrack::GetEditableChannelFromProxy(FMovieSceneChannelProxy & ChannelProxy,const ChannelType & Channel)
```

AST · строки 27–35

```
29 Объявляет — int32 ChannelIndex = ChannelProxy.FindIndex(Channel.StaticStruct()->GetFName(), &Channel);
30 Если (ChannelIndex != INDEX_NONE)
32   Возвращает ChannelProxy.GetChannel<ChannelType>(ChannelIndex)
34 Возвращает nullptr
```

<a id="sym-376487"></a>

## UMovieSceneNiagaraParameterTrack::SetChannelDefault

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/Parameters/MovieSceneNiagaraParameterTrack.h, строка 38 · function

```
void UMovieSceneNiagaraParameterTrack::SetChannelDefault(FMovieSceneChannelProxy & ChannelProxy,const ChannelType & TargetChannel,ValueType DefaultValue)
```

AST · строки 38–45

```
40 Объявляет — ChannelType* EditableTargetChannel = GetEditableChannelFromProxy(ChannelProxy, TargetChannel);
41 Если (EditableTargetChannel != nullptr)
43   Вызывает EditableTargetChannel->SetDefault(DefaultValue)
```

<a id="sym-376488"></a>

## UMovieSceneNiagaraVectorParameterTrack::SupportsType

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/Parameters/MovieSceneNiagaraVectorParameterTrack.h, строка 17 · prototype

```
bool UMovieSceneNiagaraVectorParameterTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369208)

Комментарий исходника

```
UMovieSceneTrack interface.
```

<a id="sym-376489"></a>

## UMovieSceneNiagaraVectorParameterTrack::CreateNewSection

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/Parameters/MovieSceneNiagaraVectorParameterTrack.h, строка 18 · prototype

```
UMovieSceneSection * UMovieSceneNiagaraVectorParameterTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0370.md#sym-369209)

<a id="sym-376490"></a>

## UMovieSceneNiagaraVectorParameterTrack::SetSectionChannelDefaults

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/Parameters/MovieSceneNiagaraVectorParameterTrack.h, строка 19 · prototype

```
void UMovieSceneNiagaraVectorParameterTrack::SetSectionChannelDefaults(UMovieSceneSection * Section,const TArray<uint8> & DefaultValueData) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369210)

<a id="sym-376491"></a>

## UMovieSceneNiagaraVectorParameterTrack::CreateTemplateForSection

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/Parameters/MovieSceneNiagaraVectorParameterTrack.h, строка 20 · prototype

```
FMovieSceneEvalTemplatePtr UMovieSceneNiagaraVectorParameterTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369211)

<a id="sym-376492"></a>

## UMovieSceneNiagaraVectorParameterTrack::GetChannelsUsed

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/Parameters/MovieSceneNiagaraVectorParameterTrack.h, строка 22 · prototype

```
int32 UMovieSceneNiagaraVectorParameterTrack::GetChannelsUsed() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369212)

<a id="sym-376493"></a>

## UMovieSceneNiagaraVectorParameterTrack::SetChannelsUsed

Plugins/FX/Niagara/Source/Niagara/Public/MovieScene/Parameters/MovieSceneNiagaraVectorParameterTrack.h, строка 23 · prototype

```
void UMovieSceneNiagaraVectorParameterTrack::SetChannelsUsed(int32 InChannelsUsed)
```

[Разбор связанной реализации](symbols-0370.md#sym-369213)

<a id="sym-376494"></a>

## ANiagaraActor::ANiagaraActor

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraActor.h, строка 22 · prototype

```
ANiagaraActor::ANiagaraActor(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0370.md#sym-369333)

<a id="sym-376495"></a>

## ANiagaraActor::PostRegisterAllComponents

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraActor.h, строка 26 · prototype

```
void ANiagaraActor::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-0370.md#sym-369335)

<a id="sym-376496"></a>

## ANiagaraActor::PostUnregisterAllComponents

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraActor.h, строка 28 · prototype

```
void ANiagaraActor::PostUnregisterAllComponents()
```

[Разбор связанной реализации](symbols-0370.md#sym-369336)

<a id="sym-376497"></a>

## ANiagaraActor::SetDestroyOnSystemFinish

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraActor.h, строка 32 · prototype

```
void ANiagaraActor::SetDestroyOnSystemFinish(bool bShouldDestroyOnSystemFinish)
```

[Разбор связанной реализации](symbols-0370.md#sym-369337)

Комментарий исходника

```
Set true for this actor to self-destruct when the Niagara system finishes, false otherwise
```

<a id="sym-376498"></a>

## ANiagaraActor::GetDestroyOnSystemFinish

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraActor.h, строка 36 · function

```
bool ANiagaraActor::GetDestroyOnSystemFinish() const
```

AST · строки 36–36

```
36 Возвращает bDestroyOnSystemFinish
```

<a id="sym-376499"></a>

## ANiagaraActor::OnNiagaraSystemFinished

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraActor.h, строка 60 · prototype

```
void ANiagaraActor::OnNiagaraSystemFinished(UNiagaraComponent * FinishedComponent)
```

[Разбор связанной реализации](symbols-0370.md#sym-369338)

Комментарий исходника

```
Callback when Niagara system finishes.
```

<a id="sym-376500"></a>

## ANiagaraActor::GetNiagaraComponent

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraActor.h, строка 64 · function

```
class:UNiagaraComponent * ANiagaraActor::GetNiagaraComponent() const
```

AST · строки 64–64

```
64 Возвращает NiagaraComponent
```

<a id="sym-376501"></a>

## ANiagaraActor::GetSpriteComponent

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraActor.h, строка 67 · function

```
class:UBillboardComponent * ANiagaraActor::GetSpriteComponent() const
```

AST · строки 67–67

```
67 Возвращает SpriteComponent
```

<a id="sym-376502"></a>

## ANiagaraActor::GetArrowComponent

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraActor.h, строка 69 · function

```
class:UArrowComponent * ANiagaraActor::GetArrowComponent() const
```

AST · строки 69–69

```
69 Возвращает ArrowComponent
```

<a id="sym-376503"></a>

## ANiagaraActor::GetReferencedContentObjects

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraActor.h, строка 74 · prototype

```
bool ANiagaraActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369339)

Комментарий исходника

```
AActor interface
```

<a id="sym-376504"></a>

## ANiagaraActor::ResetInLevel

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraActor.h, строка 78 · prototype

```
void ANiagaraActor::ResetInLevel()
```

[Разбор связанной реализации](symbols-0370.md#sym-369340)

Комментарий исходника

```
Reset this actor in the level.
```

<a id="sym-376505"></a>

## FNiagaraAssetTagDefinition::FNiagaraAssetTagDefinition

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraAssetTagDefinitions.h, строка 38 · prototype

```
FNiagaraAssetTagDefinition::FNiagaraAssetTagDefinition()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-376506"></a>

## FNiagaraAssetTagDefinition::FNiagaraAssetTagDefinition

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraAssetTagDefinitions.h, строка 40 · prototype

```
FNiagaraAssetTagDefinition::FNiagaraAssetTagDefinition(FText InAssetTag,int32 InAssetFlags,FText InDescription,ENiagaraAssetTagDefinitionImportance InDisplayType,FLinearColor InColor,FGuid InTagGuid)
```

[Разбор связанной реализации](symbols-0370.md#sym-369347)

<a id="sym-376507"></a>

## FNiagaraAssetTagDefinition::operator <

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraAssetTagDefinitions.h, строка 66 · function

```
bool FNiagaraAssetTagDefinition::operator <(const FNiagaraAssetTagDefinition & Other) const
```

AST · строки 66–69

```
68 Возвращает AssetTag.ToString() < Other.AssetTag.ToString()
```

<a id="sym-376508"></a>

## FNiagaraAssetTagDefinition::operator ==

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraAssetTagDefinitions.h, строка 71 · function

```
bool FNiagaraAssetTagDefinition::operator ==(const FNiagaraAssetTagDefinition & Other) const
```

Результат определяет оператор == для левого операнда TagGuid и правого операнда Other.TagGuid.

AST · строки 71–74

```
73 Возвращает TagGuid == Other.TagGuid
```

<a id="sym-376509"></a>

## FNiagaraAssetTagDefinition::IsValid

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraAssetTagDefinitions.h, строка 76 · prototype

```
bool FNiagaraAssetTagDefinition::IsValid() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369348)

<a id="sym-376510"></a>

## FNiagaraAssetTagDefinition::SupportsEmitters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraAssetTagDefinitions.h, строка 78 · prototype

```
bool FNiagaraAssetTagDefinition::SupportsEmitters() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369349)

<a id="sym-376511"></a>

## FNiagaraAssetTagDefinition::SupportsSystems

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraAssetTagDefinitions.h, строка 79 · prototype

```
bool FNiagaraAssetTagDefinition::SupportsSystems() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369350)

<a id="sym-376512"></a>

## FNiagaraAssetTagDefinition::SupportsScripts

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraAssetTagDefinitions.h, строка 80 · prototype

```
bool FNiagaraAssetTagDefinition::SupportsScripts() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369351)

<a id="sym-376513"></a>

## FNiagaraAssetTagDefinition::GetSupportedClasses

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraAssetTagDefinitions.h, строка 81 · prototype

```
TArray<UClass * > FNiagaraAssetTagDefinition::GetSupportedClasses() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369352)

<a id="sym-376514"></a>

## FNiagaraAssetTagDefinition::DoesAssetDataContainTag

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraAssetTagDefinitions.h, строка 82 · prototype

```
bool FNiagaraAssetTagDefinition::DoesAssetDataContainTag(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369353)

<a id="sym-376515"></a>

## FNiagaraAssetTagDefinition::GetGuidAsString

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraAssetTagDefinitions.h, строка 84 · prototype

```
FString FNiagaraAssetTagDefinition::GetGuidAsString() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369354)

<a id="sym-376516"></a>

## GetTypeHash

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraAssetTagDefinitions.h, строка 87 · function

```
uint32 GetTypeHash(const FNiagaraAssetTagDefinition & AssetTagDefinition)
```

Возвращает результат GetTypeHash с аргументами AssetTagDefinition.TagGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает GetTypeHash(AssetTagDefinition.TagGuid)
```

<a id="sym-376517"></a>

## FNiagaraAssetTagDefinitionReference::FNiagaraAssetTagDefinitionReference

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraAssetTagDefinitions.h, строка 99 · prototype

```
FNiagaraAssetTagDefinitionReference::FNiagaraAssetTagDefinitionReference()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-376518"></a>

## FNiagaraAssetTagDefinitionReference::FNiagaraAssetTagDefinitionReference

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraAssetTagDefinitions.h, строка 100 · prototype

```
UE_API FNiagaraAssetTagDefinitionReference::FNiagaraAssetTagDefinitionReference(const FNiagaraAssetTagDefinition & InTagDefinition)
```

[Разбор связанной реализации](symbols-0370.md#sym-369355)

<a id="sym-376519"></a>

## FNiagaraAssetTagDefinitionReference::GetGuidAsString

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraAssetTagDefinitions.h, строка 102 · prototype

```
UE_API FString FNiagaraAssetTagDefinitionReference::GetGuidAsString() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369356)

<a id="sym-376520"></a>

## FNiagaraAssetTagDefinitionReference::AddTagToAssetRegistryTags

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraAssetTagDefinitions.h, строка 103 · prototype

```
UE_API void FNiagaraAssetTagDefinitionReference::AddTagToAssetRegistryTags(FAssetRegistryTagsContext & Context) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369357)

<a id="sym-376521"></a>

## FNiagaraAssetTagDefinitionReference::SetTagDefinitionReference

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraAssetTagDefinitions.h, строка 105 · function

```
void FNiagaraAssetTagDefinitionReference::SetTagDefinitionReference(const FNiagaraAssetTagDefinition & InTagDefinition)
```

Передаёт управление SetTagDefinitionReferenceGuid с аргументами InTagDefinition.TagGuid. Сам вызов записан как отдельная инструкция.

AST · строки 105–105

```
105 Вызывает SetTagDefinitionReferenceGuid(InTagDefinition.TagGuid)
```

<a id="sym-376522"></a>

## FNiagaraAssetTagDefinitionReference::SetTagDefinitionReferenceGuid

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraAssetTagDefinitions.h, строка 106 · function

```
void FNiagaraAssetTagDefinitionReference::SetTagDefinitionReferenceGuid(const FGuid & InTagDefinitionGuid)
```

Выполняет присваивание AssetTagDefinitionGuid из InTagDefinitionGuid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–106

```
106 Записывает в AssetTagDefinitionGuid значение InTagDefinitionGuid
```

<a id="sym-376523"></a>

## FNiagaraAssetTagDefinitionReference::GetTagDefinitionReferenceGuid

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraAssetTagDefinitions.h, строка 107 · function

```
FGuid FNiagaraAssetTagDefinitionReference::GetTagDefinitionReferenceGuid() const
```

AST · строки 107–107

```
107 Возвращает AssetTagDefinitionGuid
```

<a id="sym-376524"></a>

## FNiagaraAssetTagDefinitionReference::operator ==

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraAssetTagDefinitions.h, строка 109 · function

```
bool FNiagaraAssetTagDefinitionReference::operator ==(const FNiagaraAssetTagDefinitionReference & Other) const
```

Результат определяет оператор == для левого операнда AssetTagDefinitionGuid и правого операнда Other.AssetTagDefinitionGuid.

AST · строки 109–112

```
111 Возвращает AssetTagDefinitionGuid == Other.AssetTagDefinitionGuid
```

<a id="sym-376525"></a>

## UDEPRECATED_NiagaraAssetTagDefinitions::GetAssetTagDefinitions

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraAssetTagDefinitions.h, строка 130 · function

```
const TArray<FNiagaraAssetTagDefinition> & UDEPRECATED_NiagaraAssetTagDefinitions::GetAssetTagDefinitions() const
```

Границы Ctags · строки 130–130

```
130 Возвращает TagDefinitions
```

<a id="sym-376526"></a>

## UDEPRECATED_NiagaraAssetTagDefinitions::GetDisplayName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraAssetTagDefinitions.h, строка 132 · prototype

```
UE_API FText UDEPRECATED_NiagaraAssetTagDefinitions::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369358)

<a id="sym-376527"></a>

## UDEPRECATED_NiagaraAssetTagDefinitions::GetDescription

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraAssetTagDefinitions.h, строка 134 · prototype

```
UE_API FText UDEPRECATED_NiagaraAssetTagDefinitions::GetDescription() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369359)

<a id="sym-376528"></a>

## UDEPRECATED_NiagaraAssetTagDefinitions::DisplayTagsAsFlatList

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraAssetTagDefinitions.h, строка 136 · function

```
bool UDEPRECATED_NiagaraAssetTagDefinitions::DisplayTagsAsFlatList() const
```

AST · строки 136–136

```
136 Возвращает bDisplayTagsAsFlatList
```

<a id="sym-376529"></a>

## UDEPRECATED_NiagaraAssetTagDefinitions::DoesAssetDataContainAnyTag

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraAssetTagDefinitions.h, строка 138 · prototype

```
UE_API bool UDEPRECATED_NiagaraAssetTagDefinitions::DoesAssetDataContainAnyTag(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369360)

<a id="sym-376530"></a>

## UDEPRECATED_NiagaraAssetTagDefinitions::GetSortOrder

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraAssetTagDefinitions.h, строка 140 · function

```
int32 UDEPRECATED_NiagaraAssetTagDefinitions::GetSortOrder() const
```

AST · строки 140–140

```
140 Возвращает SortOrder
```

<a id="sym-376531"></a>

## FNiagaraBoundsCalculator::~FNiagaraBoundsCalculator

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraBoundsCalculator.h, строка 13 · prototype

```
FNiagaraBoundsCalculator::~FNiagaraBoundsCalculator()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-376532"></a>

## FNiagaraBoundsCalculator::InitAccessors

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraBoundsCalculator.h, строка 14 · function

```
void FNiagaraBoundsCalculator::InitAccessors(const FNiagaraDataSet & DataSet)
```

AST · строки 14–14

```
14 Вызывает InitAccessors(&DataSet.GetCompiledData())
```

<a id="sym-376533"></a>

## FNiagaraBoundsCalculator::InitAccessors

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraBoundsCalculator.h, строка 15 · prototype

```
void FNiagaraBoundsCalculator::InitAccessors(const FNiagaraDataSetCompiledData * CompiledData)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-376534"></a>

## FNiagaraBoundsCalculator::CalculateBounds

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraBoundsCalculator.h, строка 16 · prototype

```
FBox FNiagaraBoundsCalculator::CalculateBounds(const FTransform & SystemTransform,const FNiagaraDataSet & DataSet,const int32 NumInstances) const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-376535"></a>

## FNiagaraDataSetID::FNiagaraDataSetID

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 272 · function

```
GENERATED_USTRUCT_BODY () FNiagaraDataSetID::FNiagaraDataSetID()
```

AST · строки 272–275

```
273 Инициализирует — : Name(NAME_None) , Type(ENiagaraDataSetType::Event)
275 Пустое тело функции.
```

<a id="sym-376536"></a>

## FNiagaraDataSetID::FNiagaraDataSetID

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 277 · function

```
FNiagaraDataSetID::FNiagaraDataSetID(FName InName,ENiagaraDataSetType InType)
```

AST · строки 277–280

```
278 Инициализирует — : Name(InName) , Type(InType)
280 Пустое тело функции.
```

<a id="sym-376537"></a>

## FNiagaraDataSetID::operator ==

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 288 · function

```
bool FNiagaraDataSetID::operator ==(const FNiagaraDataSetID & Other) const
```

AST · строки 288–291

```
290 Возвращает Name == Other.Name && Type == Other.Type
```

<a id="sym-376538"></a>

## FNiagaraDataSetID::operator !=

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 293 · function

```
bool FNiagaraDataSetID::operator !=(const FNiagaraDataSetID & Other) const
```

AST · строки 293–296

```
295 Возвращает !(*this == Other)
```

<a id="sym-376539"></a>

## operator <<

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 300 · function

```
FArchive & operator <<(FArchive & Ar,FNiagaraDataSetID & VarInfo)
```

Границы Ctags · строки 300–304

```
302 Операция — Ar << VarInfo.Name << VarInfo.Type
303 Возвращает Ar
```

<a id="sym-376540"></a>

## GetTypeHash

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 306 · function

```
uint32 GetTypeHash(const FNiagaraDataSetID & Var)
```

AST · строки 306–309

```
308 Возвращает HashCombine(GetTypeHash(Var.Name), (uint32)Var.Type)
```

<a id="sym-376541"></a>

## FNiagaraOpInOutInfo::FNiagaraOpInOutInfo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 334 · function

```
FNiagaraOpInOutInfo::FNiagaraOpInOutInfo(FName InName,FNiagaraTypeDefinition InType,FText InFriendlyName,FText InDescription,FString InDefault,FString InHlslSnippet=TEXT (""))
```

AST · строки 334–343

```
335 Инициализирует — : Name(InName) , DataType(InType) , FriendlyName(InFriendlyName) , Description(InDescription) , Default(InDefault) , HlslSnippet(InHlslSnippet)
341 Пустое тело функции.
```

<a id="sym-376542"></a>

## FNiagaraScriptDataUsageInfo::FNiagaraScriptDataUsageInfo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 353 · function

```
FNiagaraScriptDataUsageInfo::FNiagaraScriptDataUsageInfo()
```

AST · строки 353–355

```
354 Инициализирует — : bReadsAttributeData(false)
355 Пустое тело функции.
```

<a id="sym-376543"></a>

## FNiagaraFunctionSignature::FNiagaraFunctionSignature

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 480 · function

```
FNiagaraFunctionSignature::FNiagaraFunctionSignature()
```

AST · строки 480–498

```
481 Инициализирует — : bRequiresContext(false) , bRequiresExecPin(false) , bMemberFunction(false) , bExperimental(false) , bSupportsCPU(true) , bSupportsGPU(true) , bWriteFunction(false) , bReadFunction(false) , bSoftDeprecatedFunction(false) , bIsCompileTagGenerator(false) , bHidden(false) , ModuleUsageBitmask(0) , MiscUsageBitMask(0) , ContextStageIndex(INDEX_NONE) , RequiredInputs(INDEX_NONE) , RequiredOutputs(INDEX_NONE)
497 Пустое тело функции.
```

<a id="sym-376544"></a>

## FNiagaraFunctionSignature::FNiagaraFunctionSignature

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 500 · function

```
FNiagaraFunctionSignature::FNiagaraFunctionSignature(FName InName,TConstArrayView<FNiagaraVariable> InInputs,TConstArrayView<FNiagaraVariableBase> InOutputs,bool bInRequiresContext,bool bInMemberFunction)
```

AST · строки 500–521

```
501 Инициализирует — : Name(InName) , Inputs(InInputs) , Outputs(InOutputs) , bRequiresContext(bInRequiresContext) , bRequiresExecPin(false) , bMemberFunction(bInMemberFunction) , bExperimental(false) , bSupportsCPU(true) , bSupportsGPU(true) , bWriteFunction(false) , bReadFunction(false) , bSoftDeprecatedFunction(false) , bIsCompileTagGenerator(false) , bHidden(false) , ModuleUsageBitmask(0) , MiscUsageBitMask(0) , ContextStageIndex(INDEX_NONE) , RequiredInputs(INDEX_NONE) , RequiredOutputs(INDEX_NONE)
520 Пустое тело функции.
```

<a id="sym-376545"></a>

## FNiagaraFunctionSignature::operator !=

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 523 · function

```
bool FNiagaraFunctionSignature::operator !=(const FNiagaraFunctionSignature & Other) const
```

AST · строки 523–526

```
525 Возвращает !(*this == Other)
```

<a id="sym-376546"></a>

## FNiagaraFunctionSignature::operator ==

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 528 · function

```
bool FNiagaraFunctionSignature::operator ==(const FNiagaraFunctionSignature & Other) const
```

AST · строки 528–567

```
530 Объявляет — bool bFunctionSpecifiersEqual = [&]() { if (Other.FunctionSpecifiers.Num() != FunctionSpecifiers.Num()) { return false; } for (const TTuple<FName, FName>& Specifier : FunctionSpecifiers) { if (Other.FunctionSpecifiers.FindRef(Specifier.Key) != Specifier.Value) { return false; } } return true; }();
546 Объявляет — bool bMatchingVariadics = true;
547 Если (VariadicInput() || VariadicOutput())
549   Обновляет bMatchingVariadics операцией &= с Other.Inputs.Num() == Inputs.Num() && RequiredInputs == Other.RequiredInputs
550   Обновляет bMatchingVariadics операцией &= с Other.Outputs.Num() == Outputs.Num() && RequiredOutputs == Other.RequiredOutputs
551   Если (bMatchingVariadics && RequiredInputs != INDEX_NONE)
553     Цикл — for (int32 i = RequiredInputs; i < Inputs.Num(); ++i)
555       Обновляет bMatchingVariadics операцией &= с Inputs[i] == Other.Inputs[i]
558   Если (bMatchingVariadics && RequiredOutputs != INDEX_NONE)
560     Цикл — for (int32 i = RequiredOutputs; i < Outputs.Num(); ++i)
562       Обновляет bMatchingVariadics операцией &= с Outputs[i] == Other.Outputs[i]
566 Возвращает EqualsIgnoringSpecifiers(Other) && bFunctionSpecifiersEqual && bMatchingVariadics
```

<a id="sym-376547"></a>

## FNiagaraFunctionSignature::operator ==::__anonf74ff5e70102

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 531 · function

```
FNiagaraFunctionSignature::operator ==::__anonf74ff5e70102()
```

Лямбда AST · строки 531–544

```
530 Захват лямбды — [&]
532 Если (Other.FunctionSpecifiers.Num() != FunctionSpecifiers.Num())
534   Возвращает false
536 Перебор — for (const TTuple<FName, FName>& Specifier : FunctionSpecifiers)
538   Если (Other.FunctionSpecifiers.FindRef(Specifier.Key) != Specifier.Value)
540     Возвращает false
543 Возвращает true
```

<a id="sym-376548"></a>

## FNiagaraFunctionSignature::EqualsIgnoringSpecifiers

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 569 · function

```
bool FNiagaraFunctionSignature::EqualsIgnoringSpecifiers(const FNiagaraFunctionSignature & Other) const
```

AST · строки 569–618

```
571 Объявляет — bool bMatches = Name.ToString().Equals(Other.Name.ToString());
574 Если (VariadicInput() && bMatches)
576   Если (Other.Inputs.Num() >= RequiredInputs)
578     Цикл — for (int32 i = 0; i < RequiredInputs; ++i)
580       Обновляет bMatches операцией &= с Inputs[i] == Other.Inputs[i]
583   Иначе
585     Записывает в bMatches значение false
588 Иначе
590   Обновляет bMatches операцией &= с Inputs == Other.Inputs
593 Если (VariadicOutput() && bMatches)
595   Если (Other.Inputs.Num() >= RequiredInputs)
597     Цикл — for (int32 i = 0; i < RequiredOutputs; ++i)
599       Обновляет bMatches операцией &= с Outputs[i] == Other.Outputs[i]
602   Иначе
604     Записывает в bMatches значение false
607 Иначе
609   Обновляет bMatches операцией &= с Outputs == Other.Outputs
611 Обновляет bMatches операцией &= с bRequiresContext == Other.bRequiresContext
612 Обновляет bMatches операцией &= с bRequiresExecPin == Other.bRequiresExecPin
613 Обновляет bMatches операцией &= с bMemberFunction == Other.bMemberFunction
614 Обновляет bMatches операцией &= с OwnerName == Other.OwnerName
615 Обновляет bMatches операцией &= с ContextStageIndex == Other.ContextStageIndex
616 Обновляет bMatches операцией &= с bIsCompileTagGenerator == Other.bIsCompileTagGenerator
617 Возвращает bMatches
```

<a id="sym-376549"></a>

## FNiagaraFunctionSignature::GetNameString

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 620 · function

```
FString FNiagaraFunctionSignature::GetNameString() const
```

Возвращает результат Name.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 620–620

```
620 Возвращает Name.ToString()
```

<a id="sym-376550"></a>

## FNiagaraFunctionSignature::AddInput

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 622 · function

```
void FNiagaraFunctionSignature::AddInput(const FNiagaraVariable & InputVar,const FText & Tooltip=FText ())
```

AST · строки 622–631

```
624 Вызывает Inputs.Add(InputVar)
625 Ветка препроцессора — #if WITH_EDITORONLY_DATA
626   Если (!Tooltip.IsEmpty())
628     Вызывает InputDescriptions.Add(InputVar, Tooltip)
```

<a id="sym-376551"></a>

## FNiagaraFunctionSignature::AddInputWithDefault

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 634 · function

```
void FNiagaraFunctionSignature::AddInputWithDefault(FNiagaraVariable InputVar,const T & Default,const FText & Tooltip=FText ())
```

AST · строки 634–643

```
636 Вызывает Inputs.Add_GetRef(InputVar).SetData((uint8*)&Default)
637 Ветка препроцессора — #if WITH_EDITORONLY_DATA
638   Если (!Tooltip.IsEmpty())
640     Вызывает InputDescriptions.Add(InputVar, Tooltip)
```

<a id="sym-376552"></a>

## FNiagaraFunctionSignature::AddInputWithoutDefault

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 645 · function

```
void FNiagaraFunctionSignature::AddInputWithoutDefault(const FNiagaraVariable & InputVar,const FText & Tooltip=FText ())
```

AST · строки 645–655

```
647 Вызывает Inputs.Add(InputVar)
648 Ветка препроцессора — #if WITH_EDITORONLY_DATA
649   Если (!Tooltip.IsEmpty())
651     Вызывает InputDescriptions.Add(InputVar, Tooltip)
653   Вызывает NoDefaultValueInputs.AddUnique(InputVar)
```

<a id="sym-376553"></a>

## FNiagaraFunctionSignature::AddOutput

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 657 · function

```
void FNiagaraFunctionSignature::AddOutput(const FNiagaraVariable & OutputVar,const FText & Tooltip=FText ())
```

AST · строки 657–666

```
659 Вызывает Outputs.Add(OutputVar)
660 Ветка препроцессора — #if WITH_EDITORONLY_DATA
661   Если (!Tooltip.IsEmpty())
663     Вызывает OutputDescriptions.Add(OutputVar, Tooltip)
```

<a id="sym-376554"></a>

## FNiagaraFunctionSignature::SetFunctionVersion

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 668 · function

```
void FNiagaraFunctionSignature::SetFunctionVersion(uint32 Version)
```

AST · строки 668–673

```
670 Ветка препроцессора — #if WITH_EDITORONLY_DATA
671   Записывает в FunctionVersion значение Version
```

<a id="sym-376555"></a>

## FNiagaraFunctionSignature::SetInputDescription

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 675 · function

```
void FNiagaraFunctionSignature::SetInputDescription(const FNiagaraVariableBase & Variable,const FText & Desc)
```

AST · строки 675–680

```
677 Ветка препроцессора — #if WITH_EDITORONLY_DATA
678   Записывает в InputDescriptions.FindOrAdd(Variable) значение Desc
```

<a id="sym-376556"></a>

## FNiagaraFunctionSignature::SetOutputDescription

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 682 · function

```
void FNiagaraFunctionSignature::SetOutputDescription(const FNiagaraVariableBase & Variable,const FText & Desc)
```

AST · строки 682–687

```
684 Ветка препроцессора — #if WITH_EDITORONLY_DATA
685   Записывает в OutputDescriptions.FindOrAdd(Variable) значение Desc
```

<a id="sym-376557"></a>

## FNiagaraFunctionSignature::SetDescription

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 689 · function

```
void FNiagaraFunctionSignature::SetDescription(const FText & Desc)
```

AST · строки 689–694

```
691 Ветка препроцессора — #if WITH_EDITORONLY_DATA
692   Записывает в Description значение Desc
```

<a id="sym-376558"></a>

## FNiagaraFunctionSignature::GetDescription

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 696 · function

```
FText FNiagaraFunctionSignature::GetDescription() const
```

AST · строки 696–703

```
698 Ветка препроцессора — #if WITH_EDITORONLY_DATA
699   Возвращает Description
700   Ветка препроцессора — #else
701     Возвращает FText::FromName(Name)
```

<a id="sym-376559"></a>

## FNiagaraFunctionSignature::IsValid

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 705 · function

```
bool FNiagaraFunctionSignature::IsValid() const
```

AST · строки 705–705

```
705 Возвращает Name != NAME_None && (Inputs.Num() > 0 || Outputs.Num() > 0)
```

<a id="sym-376560"></a>

## FNiagaraFunctionSignature::VariadicInput

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 707 · function

```
bool FNiagaraFunctionSignature::VariadicInput() const
```

Результат определяет оператор != для левого операнда RequiredInputs и правого операнда INDEX_NONE.

AST · строки 707–707

```
707 Возвращает RequiredInputs != INDEX_NONE
```

<a id="sym-376561"></a>

## FNiagaraFunctionSignature::VariadicOutput

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 708 · function

```
bool FNiagaraFunctionSignature::VariadicOutput() const
```

Результат определяет оператор != для левого операнда RequiredOutputs и правого операнда INDEX_NONE.

AST · строки 708–708

```
708 Возвращает RequiredOutputs != INDEX_NONE
```

<a id="sym-376562"></a>

## FNiagaraFunctionSignature::VariadicInputStartIndex

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 710 · function

```
int32 FNiagaraFunctionSignature::VariadicInputStartIndex() const
```

AST · строки 710–710

```
710 Возвращает VariadicInput() ? NumRequiredInputs() + (bRequiresExecPin ? 1 : 0) : INDEX_NONE
```

<a id="sym-376563"></a>

## FNiagaraFunctionSignature::VariadicOutputStartIndex

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 711 · function

```
int32 FNiagaraFunctionSignature::VariadicOutputStartIndex() const
```

AST · строки 711–711

```
711 Возвращает VariadicOutput() ? NumRequiredOutputs() + (bRequiresExecPin ? 1 : 0) : INDEX_NONE
```

<a id="sym-376564"></a>

## FNiagaraFunctionSignature::NumRequiredInputs

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 713 · function

```
int32 FNiagaraFunctionSignature::NumRequiredInputs() const
```

AST · строки 713–713

```
713 Возвращает RequiredInputs == INDEX_NONE ? Inputs.Num() : RequiredInputs
```

<a id="sym-376565"></a>

## FNiagaraFunctionSignature::NumOptionalInputs

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 714 · function

```
int32 FNiagaraFunctionSignature::NumOptionalInputs() const
```

AST · строки 714–714

```
714 Возвращает Inputs.Num() - NumRequiredInputs()
```

<a id="sym-376566"></a>

## FNiagaraFunctionSignature::NumRequiredOutputs

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 716 · function

```
int32 FNiagaraFunctionSignature::NumRequiredOutputs() const
```

AST · строки 716–716

```
716 Возвращает RequiredOutputs == INDEX_NONE ? Outputs.Num() : RequiredOutputs
```

<a id="sym-376567"></a>

## FNiagaraFunctionSignature::NumOptionalOutputs

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 717 · function

```
int32 FNiagaraFunctionSignature::NumOptionalOutputs() const
```

AST · строки 717–717

```
717 Возвращает Outputs.Num() - NumRequiredOutputs()
```

<a id="sym-376568"></a>

## FNiagaraFunctionSignature::GetInputs

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 720 · function

```
TArray<FNiagaraVariableBase> FNiagaraFunctionSignature::GetInputs() const
```

AST · строки 720–725

```
722 Объявляет — TArray<FNiagaraVariableBase> AllInputs;
723 Вызывает AllInputs.Append(Inputs)
724 Возвращает AllInputs
```

<a id="sym-376569"></a>

## FNiagaraFunctionSignature::GetOutputs

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 726 · function

```
TConstArrayView<FNiagaraVariableBase> FNiagaraFunctionSignature::GetOutputs() const
```

AST · строки 726–726

```
726 Возвращает Outputs
```

<a id="sym-376570"></a>

## FNiagaraFunctionSignature::GetVariadicInputs

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 729 · prototype

```
void FNiagaraFunctionSignature::GetVariadicInputs(TArray<FNiagaraVariableBase> & OutVariadicInputs) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369637)

<a id="sym-376571"></a>

## FNiagaraFunctionSignature::GetVariadicOutputs

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 730 · prototype

```
void FNiagaraFunctionSignature::GetVariadicOutputs(TArray<FNiagaraVariableBase> & OutVariadicOutputs) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369638)

<a id="sym-376572"></a>

## FNiagaraExternalUObjectInfo::GetExternalVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 783 · function

```
FNiagaraVariableBase FNiagaraExternalUObjectInfo::GetExternalVariable() const
```

AST · строки 783–783

```
783 Возвращает FNiagaraVariableBase(Variable.GetType(), ExternalName)
```

<a id="sym-376573"></a>

## FNiagaraScriptDataInterfaceInfo::FNiagaraScriptDataInterfaceInfo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 791 · function

```
FNiagaraScriptDataInterfaceInfo::FNiagaraScriptDataInterfaceInfo()
```

AST · строки 791–797

```
792 Инициализирует — : DataInterface(nullptr) , Name(NAME_None) , UserPtrIdx(INDEX_NONE)
795 Пустое тело функции.
```

<a id="sym-376574"></a>

## FNiagaraScriptDataInterfaceInfo::IsUserDataInterface

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 824 · prototype

```
bool FNiagaraScriptDataInterfaceInfo::IsUserDataInterface() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369602)

<a id="sym-376575"></a>

## FNiagaraResolvedUserDataInterfaceBinding::FNiagaraResolvedUserDataInterfaceBinding

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 838 · function

```
FNiagaraResolvedUserDataInterfaceBinding::FNiagaraResolvedUserDataInterfaceBinding()
```

AST · строки 838–842

```
839 Инициализирует — : UserParameterStoreDataInterfaceIndex(INDEX_NONE) , ScriptParameterStoreDataInterfaceIndex(INDEX_NONE)
841 Пустое тело функции.
```

<a id="sym-376576"></a>

## FNiagaraResolvedUserDataInterfaceBinding::FNiagaraResolvedUserDataInterfaceBinding

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 844 · function

```
FNiagaraResolvedUserDataInterfaceBinding::FNiagaraResolvedUserDataInterfaceBinding(int32 InUserParameterStoreDataInterfaceIndex,int32 InScriptParameterStoreDataInterfaceIndex)
```

AST · строки 844–848

```
845 Инициализирует — : UserParameterStoreDataInterfaceIndex(InUserParameterStoreDataInterfaceIndex) , ScriptParameterStoreDataInterfaceIndex(InScriptParameterStoreDataInterfaceIndex)
847 Пустое тело функции.
```

<a id="sym-376577"></a>

## FNiagaraScriptResolvedDataInterfaceInfo::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 854 · prototype

```
FNiagaraScriptResolvedDataInterfaceInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-376578"></a>

## FNiagaraScriptResolvedDataInterfaceInfo::FNiagaraScriptResolvedDataInterfaceInfo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 856 · function

```
FNiagaraScriptResolvedDataInterfaceInfo::FNiagaraScriptResolvedDataInterfaceInfo()
```

AST · строки 856–861

```
857 Инициализирует — : bIsInternal(false) , ResolvedDataInterface(nullptr) , UserPtrIdx(-1)
860 Пустое тело функции.
```

<a id="sym-376579"></a>

## FNiagaraScriptResolvedDataInterfaceInfo::NeedsPerInstanceBinding

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 887 · prototype

```
bool FNiagaraScriptResolvedDataInterfaceInfo::NeedsPerInstanceBinding() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369603)

<a id="sym-376580"></a>

## FNiagaraScriptDataInterfaceCompileInfo::FNiagaraScriptDataInterfaceCompileInfo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 895 · function

```
FNiagaraScriptDataInterfaceCompileInfo::FNiagaraScriptDataInterfaceCompileInfo()
```

AST · строки 895–901

```
896 Инициализирует — : Name(NAME_None) , UserPtrIdx(INDEX_NONE) , bIsPlaceholder(false)
899 Пустое тело функции.
```

<a id="sym-376581"></a>

## FNiagaraScriptDataInterfaceCompileInfo::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 932 · prototype

```
bool FNiagaraScriptDataInterfaceCompileInfo::CanExecuteOnTarget(ENiagaraSimTarget SimTarget) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369604)

Комментарий исходника

```
Would this data interface work on the target execution type? Only call this on the game thread.
```

<a id="sym-376582"></a>

## FNiagaraScriptDataInterfaceCompileInfo::GetDefaultDataInterface

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 935 · prototype

```
UNiagaraDataInterface * FNiagaraScriptDataInterfaceCompileInfo::GetDefaultDataInterface() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369605)

Комментарий исходника

```
Note that this is the CDO for this type of data interface, as we often cannot guarantee that the same instance of the data interface we compiled with is the one the user ultimately executes.  Only call this on the game thread.
```

<a id="sym-376583"></a>

## FNiagaraScriptDataInterfaceCompileInfo::NeedsPerInstanceBinding

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 937 · prototype

```
bool FNiagaraScriptDataInterfaceCompileInfo::NeedsPerInstanceBinding() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369606)

<a id="sym-376584"></a>

## FNiagaraScriptDataInterfaceCompileInfo::MatchesClass

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 939 · prototype

```
bool FNiagaraScriptDataInterfaceCompileInfo::MatchesClass(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369607)

<a id="sym-376585"></a>

## FNiagaraStatScope::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 945 · prototype

```
FNiagaraStatScope::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-376586"></a>

## FNiagaraStatScope::FNiagaraStatScope

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 947 · function

```
FNiagaraStatScope::FNiagaraStatScope()
```

AST · строки 947–947

```
947 Пустое тело функции.
```

<a id="sym-376587"></a>

## FNiagaraStatScope::FNiagaraStatScope

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 948 · function

```
FNiagaraStatScope::FNiagaraStatScope(FName InFullName,FName InFriendlyName)
```

AST · строки 948–948

```
948 Инициализирует — :FullName(InFullName), FriendlyName(InFriendlyName)
948 Пустое тело функции.
```

<a id="sym-376588"></a>

## FNiagaraStatScope::operator ==

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 956 · function

```
bool FNiagaraStatScope::operator ==(const FNiagaraStatScope & Other) const
```

Результат определяет оператор == для левого операнда FullName и правого операнда Other.FullName.

AST · строки 956–956

```
956 Возвращает FullName == Other.FullName
```

<a id="sym-376589"></a>

## FVMFunctionSpecifier::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 962 · prototype

```
FVMFunctionSpecifier::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-376590"></a>

## FVMFunctionSpecifier::FVMFunctionSpecifier

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 964 · function

```
FVMFunctionSpecifier::FVMFunctionSpecifier()
```

AST · строки 964–964

```
964 Пустое тело функции.
```

<a id="sym-376591"></a>

## FVMFunctionSpecifier::FVMFunctionSpecifier

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 965 · function

```
FVMFunctionSpecifier::FVMFunctionSpecifier(FName InKey,FName InValue)
```

AST · строки 965–965

```
965 Инициализирует — : Key(InKey), Value(InValue)
965 Пустое тело функции.
```

<a id="sym-376592"></a>

## FVMExternalFunctionBindingInfo::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 977 · prototype

```
FVMExternalFunctionBindingInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-376593"></a>

## FVMExternalFunctionBindingInfo::GetNumInputs

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1000 · function

```
int32 FVMExternalFunctionBindingInfo::GetNumInputs() const
```

Возвращает результат InputParamLocations.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1000–1000

```
1000 Возвращает InputParamLocations.Num()
```

<a id="sym-376594"></a>

## FVMExternalFunctionBindingInfo::GetNumOutputs

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1001 · function

```
int32 FVMExternalFunctionBindingInfo::GetNumOutputs() const
```

AST · строки 1001–1001

```
1001 Возвращает NumOutputs
```

<a id="sym-376595"></a>

## FVMExternalFunctionBindingInfo::FindSpecifier

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1003 · function

```
const FVMFunctionSpecifier * FVMExternalFunctionBindingInfo::FindSpecifier(const FName & Key) const
```

AST · строки 1003–1006

```
1005 Возвращает FunctionSpecifiers.FindByPredicate([&](const FVMFunctionSpecifier& v) -> bool { return v.Key == Key; })
```

<a id="sym-376596"></a>

## FVMExternalFunctionBindingInfo::FindSpecifier::__anonf74ff5e70202

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1005 · function

```
bool FVMExternalFunctionBindingInfo::FindSpecifier::__anonf74ff5e70202(const FVMFunctionSpecifier& v)
```

Лямбда AST · строки 1005–1005

```
1005 Захват лямбды — [&]
1005 Возвращает v.Key == Key
```

<a id="sym-376597"></a>

## FVMExternalFunctionBindingInfo::Serialize

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1008 · prototype

```
bool FVMExternalFunctionBindingInfo::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0370.md#sym-369633)

<a id="sym-376598"></a>

## FNiagaraSystemUpdateContext::FNiagaraSystemUpdateContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1038 · function

```
FNiagaraSystemUpdateContext::FNiagaraSystemUpdateContext(AddableType && Addable,bool bReInit,bool bInDestroyOnAdd=false,bool bInOnlyActive=false,bool bInDestroySystemSim=true)
```

AST · строки 1038–1043

```
1040 Инициализирует — : bDestroyOnAdd(bInDestroyOnAdd), bOnlyActive(bInOnlyActive), bDestroySystemSim(bInDestroySystemSim)
1042 Вызывает Add(Forward<AddableType>(Addable), bReInit)
```

<a id="sym-376599"></a>

## FNiagaraSystemUpdateContext::FNiagaraSystemUpdateContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1044 · function

```
FNiagaraSystemUpdateContext::FNiagaraSystemUpdateContext()
```

AST · строки 1044–1044

```
1044 Инициализирует — :bDestroyOnAdd(false), bOnlyActive(false), bDestroySystemSim(true)
1044 Пустое тело функции.
```

<a id="sym-376600"></a>

## FNiagaraSystemUpdateContext::FNiagaraSystemUpdateContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1045 · prototype

```
FNiagaraSystemUpdateContext::FNiagaraSystemUpdateContext(FNiagaraSystemUpdateContext & Other)
```

Явное объявление · строки 1045–1045

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-376601"></a>

## FNiagaraSystemUpdateContext::~FNiagaraSystemUpdateContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1047 · prototype

```
FNiagaraSystemUpdateContext::~FNiagaraSystemUpdateContext()
```

[Разбор связанной реализации](symbols-0370.md#sym-369540)

<a id="sym-376602"></a>

## FNiagaraSystemUpdateContext::SetDestroyOnAdd

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1049 · function

```
void FNiagaraSystemUpdateContext::SetDestroyOnAdd(bool bInDestroyOnAdd)
```

Выполняет присваивание bDestroyOnAdd из bInDestroyOnAdd. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1049–1049

```
1049 Записывает в bDestroyOnAdd значение bInDestroyOnAdd
```

<a id="sym-376603"></a>

## FNiagaraSystemUpdateContext::SetOnlyActive

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1050 · function

```
void FNiagaraSystemUpdateContext::SetOnlyActive(bool bInOnlyActive)
```

Выполняет присваивание bOnlyActive из bInOnlyActive. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1050–1050

```
1050 Записывает в bOnlyActive значение bInOnlyActive
```

<a id="sym-376604"></a>

## FNiagaraSystemUpdateContext::SetDestroySystemSim

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1051 · function

```
void FNiagaraSystemUpdateContext::SetDestroySystemSim(bool bInDestroySystemSim)
```

Выполняет присваивание bDestroySystemSim из bInDestroySystemSim. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1051–1051

```
1051 Записывает в bDestroySystemSim значение bInDestroySystemSim
```

<a id="sym-376605"></a>

## FNiagaraSystemUpdateContext::AddSoloComponent

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1053 · prototype

```
void FNiagaraSystemUpdateContext::AddSoloComponent(UNiagaraComponent * Component,bool bReInit)
```

[Разбор связанной реализации](symbols-0370.md#sym-369544)

<a id="sym-376606"></a>

## FNiagaraSystemUpdateContext::Add

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1054 · prototype

```
void FNiagaraSystemUpdateContext::Add(const UNiagaraSystem * System,bool bReInit)
```

[Разбор связанной реализации](symbols-0370.md#sym-369545)

<a id="sym-376607"></a>

## FNiagaraSystemUpdateContext::Add

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1056 · prototype

```
void FNiagaraSystemUpdateContext::Add(const FVersionedNiagaraEmitterBase & Emitter,bool bReInit)
```

[Разбор связанной реализации](symbols-0370.md#sym-369547)

<a id="sym-376608"></a>

## FNiagaraSystemUpdateContext::Add

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1057 · prototype

```
void FNiagaraSystemUpdateContext::Add(const FVersionedNiagaraEmitter & Emitter,bool bReInit)
```

[Разбор связанной реализации](symbols-0370.md#sym-369549)

<a id="sym-376609"></a>

## FNiagaraSystemUpdateContext::Add

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1058 · prototype

```
void FNiagaraSystemUpdateContext::Add(const UNiagaraScript * Script,bool bReInit)
```

[Разбор связанной реализации](symbols-0370.md#sym-369551)

<a id="sym-376610"></a>

## FNiagaraSystemUpdateContext::Add

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1059 · prototype

```
void FNiagaraSystemUpdateContext::Add(const UNiagaraParameterCollection * Collection,bool bReInit)
```

[Разбор связанной реализации](symbols-0370.md#sym-369553)

<a id="sym-376611"></a>

## FNiagaraSystemUpdateContext::AddAll

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1063 · prototype

```
void FNiagaraSystemUpdateContext::AddAll(bool bReInit)
```

[Разбор связанной реализации](symbols-0370.md#sym-369543)

Комментарий исходника

```
Adds all currently active systems.
```

<a id="sym-376612"></a>

## FNiagaraSystemUpdateContext::CommitUpdate

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1066 · prototype

```
void FNiagaraSystemUpdateContext::CommitUpdate()
```

[Разбор связанной реализации](symbols-0370.md#sym-369541)

Комментарий исходника

```
Handles any pending reinits or resets of system instances in this update context.
```

<a id="sym-376613"></a>

## FNiagaraSystemUpdateContext::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1068 · prototype

```
FNiagaraSystemUpdateContext::DECLARE_DELEGATE_OneParam(FCustomWorkDelegate,UNiagaraComponent *)
```

Явное объявление · строки 1068–1068

```
Объявляет одноадресный делегат. Аргументы объявления — (FCustomWorkDelegate,UNiagaraComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-376614"></a>

## FNiagaraSystemUpdateContext::GetPreWork

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1069 · function

```
FCustomWorkDelegate & FNiagaraSystemUpdateContext::GetPreWork()
```

Границы Ctags · строки 1069–1069

```
1069 Возвращает PreWork
```

<a id="sym-376615"></a>

## FNiagaraSystemUpdateContext::GetPostWork

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1070 · function

```
FCustomWorkDelegate & FNiagaraSystemUpdateContext::GetPostWork()
```

Границы Ctags · строки 1070–1070

```
1070 Возвращает PostWork
```

<a id="sym-376616"></a>

## FNiagaraSystemUpdateContext::AddComponentsWithMatchingSystem

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1074 · prototype

```
void FNiagaraSystemUpdateContext::AddComponentsWithMatchingSystem(bool bReinit,SystemMatchesFunc && SystemMatches)
```

[Разбор связанной реализации](symbols-0370.md#sym-369555)

<a id="sym-376617"></a>

## FNiagaraSystemUpdateContext::AddInternal

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1075 · prototype

```
void FNiagaraSystemUpdateContext::AddInternal(class UNiagaraComponent * Comp,bool bReInit,bool bAllowDestroySystemSim)
```

[Разбор связанной реализации](symbols-0370.md#sym-369556)

<a id="sym-376618"></a>

## FNiagaraScriptDataKey::FNiagaraScriptDataKey

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1224 · function

```
FNiagaraScriptDataKey::FNiagaraScriptDataKey()
```

AST · строки 1224–1227

```
1225 Инициализирует — : ScriptUsage(ENiagaraScriptUsage::Function)
1226 Пустое тело функции.
```

<a id="sym-376619"></a>

## FNiagaraScriptDataKey::FNiagaraScriptDataKey

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1229 · function

```
FNiagaraScriptDataKey::FNiagaraScriptDataKey(const FGuid & InEmitterHandleId,ENiagaraScriptUsage InScriptUsage,const FGuid & InScriptUsageId)
```

AST · строки 1229–1234

```
1230 Инициализирует — : EmitterHandleId(InEmitterHandleId) , ScriptUsage(InScriptUsage) , ScriptUsageId(InScriptUsageId)
1233 Пустое тело функции.
```

<a id="sym-376620"></a>

## FNiagaraScriptDataKey::FNiagaraScriptDataKey

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1236 · prototype

```
FNiagaraScriptDataKey::FNiagaraScriptDataKey(const FNiagaraEmitterHandle * EmitterHandle,const UNiagaraScript & Script)
```

[Разбор связанной реализации](symbols-0370.md#sym-369557)

<a id="sym-376621"></a>

## FNiagaraScriptDataKey::operator ==

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1238 · function

```
bool FNiagaraScriptDataKey::operator ==(const FNiagaraScriptDataKey & Other) const
```

AST · строки 1238–1243

```
1240 Возвращает EmitterHandleId == Other.EmitterHandleId && ScriptUsage == Other.ScriptUsage && ScriptUsageId == Other.ScriptUsageId
```

<a id="sym-376622"></a>

## GetTypeHash

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1245 · function

```
uint32 GetTypeHash(const FNiagaraScriptDataKey & Ref)
```

AST · строки 1245–1251

```
1247 Объявляет — uint32 Hash = GetTypeHash(Ref.EmitterHandleId);
1248 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Ref.ScriptUsage))
1249 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Ref.ScriptUsageId))
1250 Возвращает Hash
```

<a id="sym-376623"></a>

## FStatExecutionTimer::FStatExecutionTimer

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1269 · prototype

```
FStatExecutionTimer::FStatExecutionTimer()
```

[Разбор связанной реализации](symbols-0370.md#sym-369558)

<a id="sym-376624"></a>

## FStatExecutionTimer::AddTiming

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1271 · prototype

```
void FStatExecutionTimer::AddTiming(float NewTiming)
```

[Разбор связанной реализации](symbols-0370.md#sym-369559)

<a id="sym-376625"></a>

## FNiagaraStatDatabase::AddStatCapture

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1287 · prototype

```
void FNiagaraStatDatabase::AddStatCapture(FStatReportKey ReportKey,TMap<TStatIdData const *,float> CapturedData)
```

[Разбор связанной реализации](symbols-0370.md#sym-369560)

Комментарий исходника

```
Used by emitter and system instances to add the recorded data of a frame to this emitter's data store.
```

<a id="sym-376626"></a>

## FNiagaraStatDatabase::ClearStatCaptures

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1290 · prototype

```
void FNiagaraStatDatabase::ClearStatCaptures()
```

[Разбор связанной реализации](symbols-0370.md#sym-369561)

Комментарий исходника

```
Removes all captured stats.
```

<a id="sym-376627"></a>

## FNiagaraStatDatabase::GetRuntimeStat

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1293 · prototype

```
float FNiagaraStatDatabase::GetRuntimeStat(FName StatName,ENiagaraScriptUsage Usage,ENiagaraStatEvaluationType EvaluationType)
```

[Разбор связанной реализации](symbols-0370.md#sym-369562)

Комментарий исходника

```
Returns the average runtime cost of a specific module call inside the script for the given usage. Returns 0 if no data was found.
```

<a id="sym-376628"></a>

## FNiagaraStatDatabase::GetRuntimeStat

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1296 · prototype

```
float FNiagaraStatDatabase::GetRuntimeStat(ENiagaraScriptUsage Usage,ENiagaraStatEvaluationType EvaluationType)
```

[Разбор связанной реализации](symbols-0370.md#sym-369563)

Комментарий исходника

```
Returns the average runtime cost of a script for the given usage. Returns 0 if no data was recorded for that usage.
```

<a id="sym-376629"></a>

## FNiagaraStatDatabase::GetAvailableStatNames

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1299 · prototype

```
TMap<ENiagaraScriptUsage,TSet<FName>> FNiagaraStatDatabase::GetAvailableStatNames()
```

[Разбор связанной реализации](symbols-0370.md#sym-369564)

Комментарий исходника

```
Returns the names of all captures stat data points. Useful for debugging and to dump the stat data.
```

<a id="sym-376630"></a>

## FNiagaraStatDatabase::Init

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1301 · prototype

```
void FNiagaraStatDatabase::Init()
```

[Разбор связанной реализации](symbols-0370.md#sym-369565)

<a id="sym-376631"></a>

## FNiagaraStatDatabase::GetCriticalSection

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1307 · prototype

```
FCriticalSection * FNiagaraStatDatabase::GetCriticalSection() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369566)

<a id="sym-376632"></a>

## FNiagaraVariableInfo::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1316 · prototype

```
FNiagaraVariableInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-376633"></a>

## FNiagaraVariableInfo::FNiagaraVariableInfo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1318 · function

```
FNiagaraVariableInfo::FNiagaraVariableInfo()
```

AST · строки 1318–1318

```
1318 Инициализирует — : DataInterface(nullptr)
1318 Пустое тело функции.
```

<a id="sym-376634"></a>

## FNiagaraVariableAttributeBinding::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1343 · prototype

```
FNiagaraVariableAttributeBinding::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-376635"></a>

## FNiagaraVariableAttributeBinding::FNiagaraVariableAttributeBinding

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1345 · function

```
FNiagaraVariableAttributeBinding::FNiagaraVariableAttributeBinding()
```

AST · строки 1345–1345

```
1345 Инициализирует — : BindingSourceMode(ENiagaraBindingSource::ImplicitFromSource), bBindingExistsOnSource(false), bIsCachedParticleValue(true)
1345 Пустое тело функции.
```

<a id="sym-376636"></a>

## FNiagaraVariableAttributeBinding::IsParticleBinding

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1347 · function

```
bool FNiagaraVariableAttributeBinding::IsParticleBinding() const
```

AST · строки 1347–1347

```
1347 Возвращает bIsCachedParticleValue
```

<a id="sym-376637"></a>

## FNiagaraVariableAttributeBinding::DoesBindingExistOnSource

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1348 · function

```
bool FNiagaraVariableAttributeBinding::DoesBindingExistOnSource() const
```

AST · строки 1348–1348

```
1348 Возвращает bBindingExistsOnSource
```

<a id="sym-376638"></a>

## FNiagaraVariableAttributeBinding::CanBindToHostParameterMap

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1349 · function

```
bool FNiagaraVariableAttributeBinding::CanBindToHostParameterMap() const
```

AST · строки 1349–1349

```
1349 Возвращает bBindingExistsOnSource && !bIsCachedParticleValue
```

<a id="sym-376639"></a>

## FNiagaraVariableAttributeBinding::SetValue

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1350 · prototype

```
void FNiagaraVariableAttributeBinding::SetValue(const FName & InValue,const FVersionedNiagaraEmitterBase & InEmitter,ENiagaraRendererSourceDataMode InSourceMode)
```

[Разбор связанной реализации](symbols-0370.md#sym-369567)

<a id="sym-376640"></a>

## FNiagaraVariableAttributeBinding::SetAsPreviousValue

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1351 · prototype

```
void FNiagaraVariableAttributeBinding::SetAsPreviousValue(const FNiagaraVariableBase & Src,const FVersionedNiagaraEmitterBase & InEmitter,ENiagaraRendererSourceDataMode InSourceMode)
```

[Разбор связанной реализации](symbols-0370.md#sym-369568)

<a id="sym-376641"></a>

## FNiagaraVariableAttributeBinding::SetAsPreviousValue

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1352 · prototype

```
void FNiagaraVariableAttributeBinding::SetAsPreviousValue(const FNiagaraVariableAttributeBinding & Src,const FVersionedNiagaraEmitterBase & InEmitter,ENiagaraRendererSourceDataMode InSourceMode)
```

[Разбор связанной реализации](symbols-0370.md#sym-369569)

<a id="sym-376642"></a>

## FNiagaraVariableAttributeBinding::CacheValues

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1353 · prototype

```
void FNiagaraVariableAttributeBinding::CacheValues(const FVersionedNiagaraEmitterBase & InEmitter,ENiagaraRendererSourceDataMode InSourceMode)
```

[Разбор связанной реализации](symbols-0370.md#sym-369579)

<a id="sym-376643"></a>

## FNiagaraVariableAttributeBinding::RenameVariableIfMatching

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1354 · prototype

```
bool FNiagaraVariableAttributeBinding::RenameVariableIfMatching(const FNiagaraVariableBase & OldVariable,const FNiagaraVariableBase & NewVariable,const FVersionedNiagaraEmitterBase & InEmitter,ENiagaraRendererSourceDataMode InSourceMode)
```

[Разбор связанной реализации](symbols-0370.md#sym-369577)

<a id="sym-376644"></a>

## FNiagaraVariableAttributeBinding::Matches

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1355 · prototype

```
bool FNiagaraVariableAttributeBinding::Matches(const FNiagaraVariableBase & OldVariable,const FVersionedNiagaraEmitterBase & InEmitter,ENiagaraRendererSourceDataMode InSourceMode) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369578)

<a id="sym-376645"></a>

## FNiagaraVariableAttributeBinding::SetValue

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1358 · prototype

```
void FNiagaraVariableAttributeBinding::SetValue(const FName & InValue,const FVersionedNiagaraEmitter & InEmitter,ENiagaraRendererSourceDataMode InSourceMode)
```

[Разбор связанной реализации](symbols-0370.md#sym-369580)

<a id="sym-376646"></a>

## FNiagaraVariableAttributeBinding::SetAsPreviousValue

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1360 · prototype

```
void FNiagaraVariableAttributeBinding::SetAsPreviousValue(const FNiagaraVariableBase & Src,const FVersionedNiagaraEmitter & InEmitter,ENiagaraRendererSourceDataMode InSourceMode)
```

[Разбор связанной реализации](symbols-0370.md#sym-369581)

<a id="sym-376647"></a>

## FNiagaraVariableAttributeBinding::SetAsPreviousValue

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1362 · prototype

```
void FNiagaraVariableAttributeBinding::SetAsPreviousValue(const FNiagaraVariableAttributeBinding & Src,const FVersionedNiagaraEmitter & InEmitter,ENiagaraRendererSourceDataMode InSourceMode)
```

[Разбор связанной реализации](symbols-0370.md#sym-369582)

<a id="sym-376648"></a>

## FNiagaraVariableAttributeBinding::CacheValues

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1364 · prototype

```
void FNiagaraVariableAttributeBinding::CacheValues(const FVersionedNiagaraEmitter & InEmitter,ENiagaraRendererSourceDataMode InSourceMode)
```

[Разбор связанной реализации](symbols-0370.md#sym-369583)

<a id="sym-376649"></a>

## FNiagaraVariableAttributeBinding::RenameVariableIfMatching

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1366 · prototype

```
bool FNiagaraVariableAttributeBinding::RenameVariableIfMatching(const FNiagaraVariableBase & OldVariable,const FNiagaraVariableBase & NewVariable,const FVersionedNiagaraEmitter & InEmitter,ENiagaraRendererSourceDataMode InSourceMode)
```

[Разбор связанной реализации](symbols-0370.md#sym-369584)

<a id="sym-376650"></a>

## FNiagaraVariableAttributeBinding::Matches

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1368 · prototype

```
bool FNiagaraVariableAttributeBinding::Matches(const FNiagaraVariableBase & OldVariable,const FVersionedNiagaraEmitter & InEmitter,ENiagaraRendererSourceDataMode InSourceMode) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369585)

<a id="sym-376651"></a>

## FNiagaraVariableAttributeBinding::ResetToDefault

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1370 · prototype

```
void FNiagaraVariableAttributeBinding::ResetToDefault(const FNiagaraVariableAttributeBinding & InOther,const FVersionedNiagaraEmitter & InEmitter,ENiagaraRendererSourceDataMode InSourceMode)
```

[Разбор связанной реализации](symbols-0370.md#sym-369586)

<a id="sym-376652"></a>

## FNiagaraVariableAttributeBinding::GetName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1373 · function

```
const FName & FNiagaraVariableAttributeBinding::GetName() const
```

Границы Ctags · строки 1373–1373

```
1373 Возвращает CachedDisplayName
```

<a id="sym-376653"></a>

## FNiagaraVariableAttributeBinding::GetDefaultValueString

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1375 · prototype

```
FString FNiagaraVariableAttributeBinding::GetDefaultValueString() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369572)

<a id="sym-376654"></a>

## FNiagaraVariableAttributeBinding::GetParamMapBindableVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1377 · function

```
const FNiagaraVariableBase & FNiagaraVariableAttributeBinding::GetParamMapBindableVariable() const
```

Границы Ctags · строки 1377–1377

```
1377 Возвращает ParamMapVariable
```

<a id="sym-376655"></a>

## FNiagaraVariableAttributeBinding::GetDataSetBindableVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1378 · function

```
FNiagaraVariableBase FNiagaraVariableAttributeBinding::GetDataSetBindableVariable() const
```

AST · строки 1378–1378

```
1378 Возвращает FNiagaraVariableBase(ParamMapVariable.GetType(), DataSetName)
```

<a id="sym-376656"></a>

## FNiagaraVariableAttributeBinding::GetType

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1379 · function

```
const FNiagaraTypeDefinition & FNiagaraVariableAttributeBinding::GetType() const
```

Возвращает результат ParamMapVariable.GetType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1379–1379

```
1379 Возвращает ParamMapVariable.GetType()
```

<a id="sym-376657"></a>

## FNiagaraVariableAttributeBinding::GetBindingSourceMode

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1380 · function

```
ENiagaraBindingSource FNiagaraVariableAttributeBinding::GetBindingSourceMode() const
```

AST · строки 1380–1380

```
1380 Возвращает BindingSourceMode
```

<a id="sym-376658"></a>

## FNiagaraVariableAttributeBinding::IsValid

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1382 · function

```
bool FNiagaraVariableAttributeBinding::IsValid() const
```

AST · строки 1382–1382

```
1382 Возвращает !DataSetName.IsNone() && ParamMapVariable.GetType().IsValid()
```

<a id="sym-376659"></a>

## FNiagaraVariableAttributeBinding::GetDefaultValue

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1386 · function

```
T FNiagaraVariableAttributeBinding::GetDefaultValue() const
```

AST · строки 1386–1389

```
1388 Возвращает T{}
```

<a id="sym-376660"></a>

## FNiagaraVariableAttributeBinding::Setup

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1391 · prototype

```
void FNiagaraVariableAttributeBinding::Setup(const FNiagaraVariableBase & InRootVar,const FNiagaraVariable & InDefaultValue,ENiagaraRendererSourceDataMode InSourceMode=ENiagaraRendererSourceDataMode::Particles)
```

[Разбор связанной реализации](symbols-0370.md#sym-369571)

<a id="sym-376661"></a>

## FNiagaraVariableAttributeBinding::PostLoad

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1393 · prototype

```
void FNiagaraVariableAttributeBinding::PostLoad(ENiagaraRendererSourceDataMode InSourceMode)
```

[Разбор связанной реализации](symbols-0370.md#sym-369573)

<a id="sym-376662"></a>

## FNiagaraVariableAttributeBinding::Dump

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1394 · prototype

```
void FNiagaraVariableAttributeBinding::Dump() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369574)

<a id="sym-376663"></a>

## FNiagaraVariableAttributeBinding::ResetToDefault

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1396 · prototype

```
void FNiagaraVariableAttributeBinding::ResetToDefault(const FNiagaraVariableAttributeBinding & InOther,const FVersionedNiagaraEmitterBase & InEmitter,ENiagaraRendererSourceDataMode InSourceMode)
```

[Разбор связанной реализации](symbols-0370.md#sym-369575)

<a id="sym-376664"></a>

## FNiagaraVariableAttributeBinding::MatchesDefault

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1397 · prototype

```
bool FNiagaraVariableAttributeBinding::MatchesDefault(const FNiagaraVariableAttributeBinding & InOther,ENiagaraRendererSourceDataMode InSourceMode) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369576)

<a id="sym-376665"></a>

## FNiagaraVariableAttributeBinding::GetRootVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1400 · function

```
FNiagaraVariableBase FNiagaraVariableAttributeBinding::GetRootVariable() const
```

AST · строки 1400–1400

```
1400 Возвращает FNiagaraVariableBase(ParamMapVariable.GetType(), RootName)
```

<a id="sym-376666"></a>

## FNiagaraMaterialAttributeBinding::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1452 · prototype

```
FNiagaraMaterialAttributeBinding::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-376667"></a>

## FNiagaraMaterialAttributeBinding::CacheValues

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1466 · prototype

```
void FNiagaraMaterialAttributeBinding::CacheValues(const UNiagaraEmitterBase * InEmitter)
```

[Разбор связанной реализации](symbols-0370.md#sym-369590)

<a id="sym-376668"></a>

## FNiagaraMaterialAttributeBinding::GetParamMapBindableVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1467 · prototype

```
const FNiagaraVariableBase & FNiagaraMaterialAttributeBinding::GetParamMapBindableVariable() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369587)

<a id="sym-376669"></a>

## FNiagaraMaterialAttributeBinding::RenameVariableIfMatching

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1469 · prototype

```
bool FNiagaraMaterialAttributeBinding::RenameVariableIfMatching(const FNiagaraVariableBase & OldVariable,const FNiagaraVariableBase & NewVariable,const UNiagaraEmitterBase * InEmitter,ENiagaraRendererSourceDataMode InSourceMode)
```

[Разбор связанной реализации](symbols-0370.md#sym-369588)

<a id="sym-376670"></a>

## FNiagaraMaterialAttributeBinding::Matches

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1470 · prototype

```
bool FNiagaraMaterialAttributeBinding::Matches(const FNiagaraVariableBase & OldVariable,const UNiagaraEmitterBase * InEmitter,ENiagaraRendererSourceDataMode InSourceMode)
```

[Разбор связанной реализации](symbols-0370.md#sym-369589)

<a id="sym-376671"></a>

## FNiagaraVariableDataInterfaceBinding::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1476 · prototype

```
FNiagaraVariableDataInterfaceBinding::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-376672"></a>

## FNiagaraVariableDataInterfaceBinding::FNiagaraVariableDataInterfaceBinding

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1478 · function

```
FNiagaraVariableDataInterfaceBinding::FNiagaraVariableDataInterfaceBinding()
```

AST · строки 1478–1478

```
1478 Пустое тело функции.
```

<a id="sym-376673"></a>

## FNiagaraVariableDataInterfaceBinding::FNiagaraVariableDataInterfaceBinding

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1479 · function

```
FNiagaraVariableDataInterfaceBinding::FNiagaraVariableDataInterfaceBinding(const FNiagaraVariable & InVar)
```

AST · строки 1479–1482

```
1479 Инициализирует — : BoundVariable(InVar)
1481 Вызывает ensure(InVar.IsDataInterface() == true)
```

<a id="sym-376674"></a>

## FNiagaraScriptVariableBinding::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1495 · prototype

```
FNiagaraScriptVariableBinding::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-376675"></a>

## FNiagaraScriptVariableBinding::FNiagaraScriptVariableBinding

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1497 · function

```
FNiagaraScriptVariableBinding::FNiagaraScriptVariableBinding()
```

AST · строки 1497–1497

```
1497 Пустое тело функции.
```

<a id="sym-376676"></a>

## FNiagaraScriptVariableBinding::FNiagaraScriptVariableBinding

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1498 · function

```
FNiagaraScriptVariableBinding::FNiagaraScriptVariableBinding(const FNiagaraVariable & InVar)
```

AST · строки 1498–1501

```
1498 Инициализирует — : Name(InVar.GetName())
1499 Пустое тело функции.
```

<a id="sym-376677"></a>

## FNiagaraScriptVariableBinding::FNiagaraScriptVariableBinding

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1502 · function

```
FNiagaraScriptVariableBinding::FNiagaraScriptVariableBinding(const FName & InName)
```

AST · строки 1502–1505

```
1502 Инициализирует — : Name(InName)
1503 Пустое тело функции.
```

<a id="sym-376678"></a>

## FNiagaraScriptVariableBinding::GetName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1510 · function

```
FName FNiagaraScriptVariableBinding::GetName() const
```

AST · строки 1510–1510

```
1510 Возвращает Name
```

<a id="sym-376679"></a>

## FNiagaraScriptVariableBinding::SetName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1511 · function

```
void FNiagaraScriptVariableBinding::SetName(FName InName)
```

Выполняет присваивание Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1511–1511

```
1511 Записывает в Name значение InName
```

<a id="sym-376680"></a>

## FNiagaraScriptVariableBinding::IsValid

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1512 · function

```
bool FNiagaraScriptVariableBinding::IsValid() const
```

Результат определяет оператор != для левого операнда Name и правого операнда NAME_None.

AST · строки 1512–1512

```
1512 Возвращает Name != NAME_None
```

<a id="sym-376681"></a>

## FNiagaraAliasContext::FNiagaraAliasContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1530 · function

```
FNiagaraAliasContext::FNiagaraAliasContext(ERapidIterationParameterMode InRapidIterationParameterMode=ERapidIterationParameterMode::None)
```

AST · строки 1530–1533

```
1531 Инициализирует — : RapidIterationParameterMode(InRapidIterationParameterMode)
1532 Пустое тело функции.
```

<a id="sym-376682"></a>

## FNiagaraAliasContext::FNiagaraAliasContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1535 · function

```
FNiagaraAliasContext::FNiagaraAliasContext(ENiagaraScriptUsage InScriptUsage)
```

AST · строки 1535–1539

```
1536 Инициализирует — : RapidIterationParameterMode(InScriptUsage == ENiagaraScriptUsage::SystemSpawnScript || InScriptUsage == ENiagaraScriptUsage::SystemUpdateScript ? ERapidIterationParameterMode::SystemScript : ERapidIterationParameterMode::EmitterOrParticleScript)
1538 Пустое тело функции.
```

<a id="sym-376683"></a>

## FNiagaraAliasContext::ChangeEmitterToEmitterName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1542 · prototype

```
FNiagaraAliasContext & FNiagaraAliasContext::ChangeEmitterToEmitterName(const FString & InEmitterName)
```

[Разбор связанной реализации](symbols-0370.md#sym-369615)

Комментарий исходника

```
Configures the context to replace the unaliased emitter namespace with an emitter name namespace in parameter map parameters and rapid iteration parameters.
```

<a id="sym-376684"></a>

## FNiagaraAliasContext::ChangeEmitterNameToEmitter

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1545 · prototype

```
FNiagaraAliasContext & FNiagaraAliasContext::ChangeEmitterNameToEmitter(const FString & InEmitterName)
```

[Разбор связанной реализации](symbols-0370.md#sym-369616)

Комментарий исходника

```
Configures the context to replace an emitter name namespace with the unaliased emitter namespace in parameter map parameters and rapid iteration parameters.
```

<a id="sym-376685"></a>

## FNiagaraAliasContext::ChangeEmitterName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1548 · prototype

```
FNiagaraAliasContext & FNiagaraAliasContext::ChangeEmitterName(const FString & InOldEmitterName,const FString & InNewEmitterName)
```

[Разбор связанной реализации](symbols-0370.md#sym-369617)

Комментарий исходника

```
Configures the context to replace an old emitter name namespace with a new emitter name namespace in parameter map parameters and rapid iteration parameters.
```

<a id="sym-376686"></a>

## FNiagaraAliasContext::ChangeModuleToModuleName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1551 · prototype

```
FNiagaraAliasContext & FNiagaraAliasContext::ChangeModuleToModuleName(const FString & InModuleName)
```

[Разбор связанной реализации](symbols-0370.md#sym-369618)

Комментарий исходника

```
Configures the context to replace the unaliased module namespace with a module name namespace in parameter map parameters and rapid iteration parameters.
```

<a id="sym-376687"></a>

## FNiagaraAliasContext::ChangeModuleNameToModule

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1554 · prototype

```
FNiagaraAliasContext & FNiagaraAliasContext::ChangeModuleNameToModule(const FString & InModuleName)
```

[Разбор связанной реализации](symbols-0370.md#sym-369619)

Комментарий исходника

```
Configures the context to replace a module name namespace with the unaliased module namespace in parameter map parameters and rapid iteration parameters.
```

<a id="sym-376688"></a>

## FNiagaraAliasContext::ChangeModuleName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1557 · prototype

```
FNiagaraAliasContext & FNiagaraAliasContext::ChangeModuleName(const FString & InOldModuleName,const FString & InNewModuleName)
```

[Разбор связанной реализации](symbols-0370.md#sym-369620)

Комментарий исходника

```
Configures the context to replace an old module name namespace with a new module name namespace in parameter map parameters and rapid iteration parameters.
```

<a id="sym-376689"></a>

## FNiagaraAliasContext::ChangeStackContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1560 · prototype

```
FNiagaraAliasContext & FNiagaraAliasContext::ChangeStackContext(const FString & InStackContextName)
```

[Разбор связанной реализации](symbols-0370.md#sym-369621)

Комментарий исходника

```
Configures the context to replace the stack context namespace with the specified named stack context in parameter map parameters.
```

<a id="sym-376690"></a>

## FNiagaraAliasContext::GetRapidIterationParameterMode

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1562 · function

```
ERapidIterationParameterMode FNiagaraAliasContext::GetRapidIterationParameterMode() const
```

AST · строки 1562–1562

```
1562 Возвращает RapidIterationParameterMode
```

<a id="sym-376691"></a>

## FNiagaraAliasContext::ChangeRapidIterationParameterMode

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1563 · prototype

```
FNiagaraAliasContext & FNiagaraAliasContext::ChangeRapidIterationParameterMode(ERapidIterationParameterMode InMode)
```

[Разбор связанной реализации](symbols-0370.md#sym-369622)

<a id="sym-376692"></a>

## FNiagaraAliasContext::GetEmitterName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1565 · function

```
const TOptional<FString> & FNiagaraAliasContext::GetEmitterName() const
```

Границы Ctags · строки 1565–1565

```
1565 Возвращает EmitterName
```

<a id="sym-376693"></a>

## FNiagaraAliasContext::GetEmitterMapping

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1566 · function

```
const TOptional<TPair<FString,FString>> & FNiagaraAliasContext::GetEmitterMapping() const
```

Границы Ctags · строки 1566–1566

```
1566 Возвращает EmitterMapping
```

<a id="sym-376694"></a>

## FNiagaraAliasContext::GetModuleName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1568 · function

```
const TOptional<FString> & FNiagaraAliasContext::GetModuleName() const
```

Границы Ctags · строки 1568–1568

```
1568 Возвращает ModuleName
```

<a id="sym-376695"></a>

## FNiagaraAliasContext::GetModuleMapping

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1569 · function

```
const TOptional<TPair<FString,FString>> & FNiagaraAliasContext::GetModuleMapping() const
```

Границы Ctags · строки 1569–1569

```
1569 Возвращает ModuleMapping
```

<a id="sym-376696"></a>

## FNiagaraAliasContext::GetStackContextName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1571 · function

```
const TOptional<FString> & FNiagaraAliasContext::GetStackContextName() const
```

Границы Ctags · строки 1571–1571

```
1571 Возвращает StackContextName
```

<a id="sym-376697"></a>

## FNiagaraAliasContext::GetStackContextMapping

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1572 · function

```
const TOptional<TPair<FString,FString>> & FNiagaraAliasContext::GetStackContextMapping() const
```

Границы Ctags · строки 1572–1572

```
1572 Возвращает StackContextMapping
```

<a id="sym-376698"></a>

## FNiagaraUtilities::GetUniqueName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1591 · prototype

```
FName FNiagaraUtilities::GetUniqueName(FName CandidateName,const TSet<FName> & ExistingNames)
```

[Разбор связанной реализации](symbols-0370.md#sym-369599)

Комментарий исходника

```
Builds a unique name from a candidate name and a set of existing names.  The candidate name will be made unique
if necessary by adding a 3 digit index to the end.
```

<a id="sym-376699"></a>

## FNiagaraUtilities::CreateRapidIterationConstantName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1593 · prototype

```
FString FNiagaraUtilities::CreateRapidIterationConstantName(FName InVariableName,const TCHAR * InEmitterName,ENiagaraScriptUsage InUsage)
```

[Разбор связанной реализации](symbols-0370.md#sym-369600)

<a id="sym-376700"></a>

## FNiagaraUtilities::ConvertVariableToRapidIterationConstantName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1594 · prototype

```
FNiagaraVariable FNiagaraUtilities::ConvertVariableToRapidIterationConstantName(FNiagaraVariable InVar,const TCHAR * InEmitterName,ENiagaraScriptUsage InUsage)
```

[Разбор связанной реализации](symbols-0370.md#sym-369601)

<a id="sym-376701"></a>

## FNiagaraUtilities::SupportsNiagaraRendering

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1596 · function

```
bool FNiagaraUtilities::SupportsNiagaraRendering(ERHIFeatureLevel::Type FeatureLevel)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1596–1599

```
1598 Возвращает true
```

<a id="sym-376702"></a>

## FNiagaraUtilities::SupportsNiagaraRendering

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1601 · function

```
bool FNiagaraUtilities::SupportsNiagaraRendering(EShaderPlatform ShaderPlatform)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1601–1606

```
1605 Возвращает true
```

<a id="sym-376703"></a>

## FNiagaraUtilities::LogVerboseWarnings

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1610 · prototype

```
bool FNiagaraUtilities::LogVerboseWarnings()
```

[Разбор связанной реализации](symbols-0370.md#sym-369591)

<a id="sym-376704"></a>

## FNiagaraUtilities::LogVerboseWarnings

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1612 · function

```
bool FNiagaraUtilities::LogVerboseWarnings()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1612–1612

```
1612 Возвращает false
```

<a id="sym-376705"></a>

## FNiagaraUtilities::AllowGPUParticles

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1616 · prototype

```
bool FNiagaraUtilities::AllowGPUParticles()
```

[Разбор связанной реализации](symbols-0370.md#sym-369592)

Комментарий исходника

```
Whether GPU particles are currently allowed. Could change depending on config and runtime switches.
```

<a id="sym-376706"></a>

## FNiagaraUtilities::AllowComputeShaders

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1619 · prototype

```
bool FNiagaraUtilities::AllowComputeShaders()
```

[Разбор связанной реализации](symbols-0370.md#sym-369593)

Комментарий исходника

```
Whether compute shaders are allowed. Could change depending on config and runtime switches.
```

<a id="sym-376707"></a>

## FNiagaraUtilities::AllowGPUCulling

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1622 · prototype

```
bool FNiagaraUtilities::AllowGPUCulling()
```

[Разбор связанной реализации](symbols-0370.md#sym-369595)

Комментарий исходника

```
Are we able to use the GPU for culling?
```

<a id="sym-376708"></a>

## FNiagaraUtilities::AllowGPUSorting

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1625 · prototype

```
bool FNiagaraUtilities::AllowGPUSorting()
```

[Разбор связанной реализации](symbols-0370.md#sym-369594)

Комментарий исходника

```
Are we able to use the GPU for sorting?
```

<a id="sym-376709"></a>

## FNiagaraUtilities::AllowGPUParticles

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1628 · function

```
bool FNiagaraUtilities::AllowGPUParticles(EShaderPlatform ShaderPlatform)
```

Возвращает результат AllowGPUParticles без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1628–1628

```
1628 Возвращает AllowGPUParticles()
```

<a id="sym-376710"></a>

## FNiagaraUtilities::AllowComputeShaders

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1629 · function

```
bool FNiagaraUtilities::AllowComputeShaders(EShaderPlatform ShaderPlatform)
```

Возвращает результат AllowComputeShaders без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1629–1629

```
1629 Возвращает AllowComputeShaders()
```

<a id="sym-376711"></a>

## FNiagaraUtilities::AllowGPUCulling

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1630 · function

```
bool FNiagaraUtilities::AllowGPUCulling(EShaderPlatform ShaderPlatform)
```

Возвращает результат AllowGPUCulling без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1630–1630

```
1630 Возвращает AllowGPUCulling()
```

<a id="sym-376712"></a>

## FNiagaraUtilities::AllowGPUSorting

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1631 · function

```
bool FNiagaraUtilities::AllowGPUSorting(EShaderPlatform ShaderPlatform)
```

Возвращает результат AllowGPUSorting без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1631–1631

```
1631 Возвращает AllowGPUSorting()
```

<a id="sym-376713"></a>

## FNiagaraUtilities::AreBufferSRVsAlwaysCreated

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1634 · prototype

```
bool FNiagaraUtilities::AreBufferSRVsAlwaysCreated(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-0370.md#sym-369596)

Комментарий исходника

```
Helper function to detect if SRVs are always created for buffers or not
```

<a id="sym-376714"></a>

## FNiagaraUtilities::ShouldSyncCpuToGpu

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1637 · function

```
bool FNiagaraUtilities::ShouldSyncCpuToGpu(ENiagaraGpuSyncMode SyncMode)
```

AST · строки 1637–1640

```
1639 Возвращает SyncMode == ENiagaraGpuSyncMode::SyncBoth || SyncMode == ENiagaraGpuSyncMode::SyncCpuToGpu
```

<a id="sym-376715"></a>

## FNiagaraUtilities::ShouldSyncGpuToCpu

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1643 · function

```
bool FNiagaraUtilities::ShouldSyncGpuToCpu(ENiagaraGpuSyncMode SyncMode)
```

AST · строки 1643–1646

```
1645 Возвращает SyncMode == ENiagaraGpuSyncMode::SyncBoth || SyncMode == ENiagaraGpuSyncMode::SyncGpuToCpu
```

<a id="sym-376716"></a>

## FNiagaraUtilities::ConvertScriptUsageToStaticSwitchUsage

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1648 · prototype

```
ENiagaraCompileUsageStaticSwitch FNiagaraUtilities::ConvertScriptUsageToStaticSwitchUsage(ENiagaraScriptUsage ScriptUsage)
```

[Разбор связанной реализации](symbols-0370.md#sym-369597)

<a id="sym-376717"></a>

## FNiagaraUtilities::ConvertScriptUsageToStaticSwitchContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1649 · prototype

```
ENiagaraScriptContextStaticSwitch FNiagaraUtilities::ConvertScriptUsageToStaticSwitchContext(ENiagaraScriptUsage ScriptUsage)
```

[Разбор связанной реализации](symbols-0370.md#sym-369598)

<a id="sym-376718"></a>

## FNiagaraUtilities::PrepareRapidIterationParameters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1661 · prototype

```
void FNiagaraUtilities::PrepareRapidIterationParameters(const TArray<UNiagaraScript * > & Scripts,const TMap<UNiagaraScript *,UNiagaraScript * > & ScriptDependencyMap,const TMap<UNiagaraScript *,FVersionedNiagaraEmitter> & ScriptToEmitterNameMap)
```

[Разбор связанной реализации](symbols-0370.md#sym-369629)

Комментарий исходника

```
Prepares rapid iteration parameter stores for simulation by removing old parameters no longer used by functions, by initializing new parameters
added to functions, and by copying parameters across parameter stores for interscript dependencies.
@param Scripts The scripts who's rapid iteration parameter stores will be processed.
@param ScriptDependencyMap A map of script dependencies where the key is the source script and the value is the script which depends on the source.  All scripts in this
map must be contained in the Scripts array, both keys and values.
@param ScriptToEmitterNameMap An array of scripts to the name of the emitter than owns them.  If this is a system script the name can be empty.  All scripts in the
scripts array must have an entry in this map.
```

<a id="sym-376719"></a>

## FNiagaraUtilities::AreTypesAssignable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1663 · prototype

```
bool FNiagaraUtilities::AreTypesAssignable(const FNiagaraTypeDefinition & FromType,const FNiagaraTypeDefinition & ToType)
```

[Разбор связанной реализации](symbols-0370.md#sym-369630)

<a id="sym-376720"></a>

## FNiagaraUtilities::DumpHLSLText

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1666 · prototype

```
void FNiagaraUtilities::DumpHLSLText(const FString & SourceCode,const FString & DebugName)
```

[Разбор связанной реализации](symbols-0370.md#sym-369608)

<a id="sym-376721"></a>

## FNiagaraUtilities::SystemInstanceIDToString

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1668 · prototype

```
FString FNiagaraUtilities::SystemInstanceIDToString(FNiagaraSystemInstanceID ID)
```

[Разбор связанной реализации](symbols-0370.md#sym-369609)

<a id="sym-376722"></a>

## FNiagaraUtilities::BufferFormatToPixelFormat

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1674 · prototype

```
TOptional<EPixelFormat> FNiagaraUtilities::BufferFormatToPixelFormat(ENiagaraGpuBufferFormat NiagaraFormat,EPixelFormatCapabilities RequiredCapabilities,int NumberOfChannels,UObject * RequesterForDebugging)
```

[Разбор связанной реализации](symbols-0370.md#sym-369610)

Комментарий исходника

```
Converts a Niagara format into a EPixelFormat, will look for fallback options if the requested format can not be satisfied based on the RequiredCapabilities.
If the return value optional is invalid that means no format was found.
```

<a id="sym-376723"></a>

## FNiagaraUtilities::BufferFormatToRenderTargetFormat

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1680 · prototype

```
TOptional<ETextureRenderTargetFormat> FNiagaraUtilities::BufferFormatToRenderTargetFormat(ENiagaraGpuBufferFormat NiagaraFormat,EPixelFormatCapabilities RequiredCapabilities,UObject * RequesterForDebugging)
```

[Разбор связанной реализации](symbols-0370.md#sym-369611)

Комментарий исходника

```
Converts a Niagara format into a ETextureRenderTargetFormat, will look for fallback options if the requested format can not be satisfied based on the RequiredCapabilities.
If the return value optional is invalid that means no format was found.
```

<a id="sym-376724"></a>

## FNiagaraUtilities::SanitizeNameForObjectsAndPackages

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1682 · prototype

```
FString FNiagaraUtilities::SanitizeNameForObjectsAndPackages(const FString & InName)
```

[Разбор связанной реализации](symbols-0370.md#sym-369614)

<a id="sym-376725"></a>

## FNiagaraUtilities::ResolveAliases

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1684 · prototype

```
FNiagaraVariable FNiagaraUtilities::ResolveAliases(const FNiagaraVariable & InVar,const FNiagaraAliasContext & InContext)
```

[Разбор связанной реализации](symbols-0370.md#sym-369627)

<a id="sym-376726"></a>

## FNiagaraUtilities::BufferFormatToPixelFormat

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1687 · prototype

```
TOptional<EPixelFormat> FNiagaraUtilities::BufferFormatToPixelFormat(ENiagaraGpuBufferFormat NiagaraFormat,EPixelFormatCapabilities RequiredCapabilities,int NumberOfChannels=1)
```

[Разбор связанной реализации](symbols-0370.md#sym-369612)

<a id="sym-376727"></a>

## FNiagaraUtilities::BufferFormatToRenderTargetFormat

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1689 · prototype

```
TOptional<ETextureRenderTargetFormat> FNiagaraUtilities::BufferFormatToRenderTargetFormat(ENiagaraGpuBufferFormat NiagaraFormat,EPixelFormatCapabilities RequiredCapabilities)
```

[Разбор связанной реализации](symbols-0370.md#sym-369613)

<a id="sym-376728"></a>

## FNiagaraUserParameterBinding::FNiagaraUserParameterBinding

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1697 · prototype

```
GENERATED_USTRUCT_BODY () FNiagaraUserParameterBinding::FNiagaraUserParameterBinding()
```

Реализация для этой записи пока не установлена.

<a id="sym-376729"></a>

## FNiagaraUserParameterBinding::FNiagaraUserParameterBinding

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1699 · prototype

```
FNiagaraUserParameterBinding::FNiagaraUserParameterBinding(const FNiagaraTypeDefinition & InMaterialDef)
```

[Разбор связанной реализации](symbols-0370.md#sym-369632)

<a id="sym-376730"></a>

## FNiagaraUserParameterBinding::operator ==

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1705 · function

```
bool FNiagaraUserParameterBinding::operator ==(const FNiagaraUserParameterBinding & Other) const
```

Результат определяет оператор == для левого операнда Other.Parameter и правого операнда Parameter.

AST · строки 1705–1708

```
1707 Возвращает Other.Parameter == Parameter
```

<a id="sym-376731"></a>

## FNiagaraCompiledDataReference::Init

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1749 · function

```
void FNiagaraCompiledDataReference::Init(const T * SourceValue)
```

AST · строки 1749–1756

```
1751 Ветка препроцессора — #if WITH_EDITOR
1752   Записывает в OptionalStructValue значение *SourceValue
1753   Ветка препроцессора — #else
1754     Записывает в StructPtr значение SourceValue
```

<a id="sym-376732"></a>

## FNiagaraCompiledDataReference::operator ->

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1758 · function

```
const T * FNiagaraCompiledDataReference::operator ->() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1758–1761

```
1760 Возвращает Get()
```

<a id="sym-376733"></a>

## FNiagaraCompiledDataReference::Get

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1763 · function

```
const T * FNiagaraCompiledDataReference::Get() const
```

AST · строки 1763–1774

```
1765 Ветка препроцессора — #if WITH_EDITOR
1766   Если (OptionalStructValue.IsSet())
1768     Возвращает &OptionalStructValue.GetValue()
1770   Возвращает nullptr
1771   Ветка препроцессора — #else
1772     Возвращает StructPtr
```

<a id="sym-376734"></a>

## FNiagaraCompiledDataReference::Reset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1776 · function

```
void FNiagaraCompiledDataReference::Reset()
```

AST · строки 1776–1783

```
1778 Ветка препроцессора — #if WITH_EDITOR
1779   Вызывает OptionalStructValue.Reset()
1780   Ветка препроцессора — #else
1781     Записывает в StructPtr значение nullptr
```

<a id="sym-376735"></a>

## FNiagaraCompileDependency::FNiagaraCompileDependency

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1800 · function

```
FNiagaraCompileDependency::FNiagaraCompileDependency()
```

AST · строки 1800–1807

```
1802 Записывает в LinkerErrorMessage значение FString()
1803 Записывает в NodeGuid значение FGuid()
1804 Записывает в PinGuid значение FGuid()
1805 Вызывает StackGuids.Empty()
1806 Записывает в bDependentVariableFromCustomIterationNamespace значение false
```

<a id="sym-376736"></a>

## FNiagaraCompileDependency::FNiagaraCompileDependency

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1809 · function

```
FNiagaraCompileDependency::FNiagaraCompileDependency(const FNiagaraVariableBase & InVar,const FString & InLinkerErrorMessage,FGuid InNodeGuid=FGuid (),FGuid InPinGuid=FGuid (),const TArray<FGuid> & InCallstackGuids=TArray<FGuid> (),bool bInDependentVariableFromCustomIterationNamespace=false)
```

AST · строки 1809–1823

```
1817 Инициализирует — : LinkerErrorMessage(InLinkerErrorMessage) , NodeGuid(InNodeGuid) , PinGuid(InPinGuid) , StackGuids(InCallstackGuids) , DependentVariable(InVar) , bDependentVariableFromCustomIterationNamespace(bInDependentVariableFromCustomIterationNamespace)
1823 Пустое тело функции.
```

<a id="sym-376737"></a>

## FNiagaraCompileDependency::operator ==

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1848 · function

```
bool FNiagaraCompileDependency::operator ==(const FNiagaraCompileDependency & Other) const
```

AST · строки 1848–1851

```
1850 Возвращает DependentVariable == Other.DependentVariable && NodeGuid == Other.NodeGuid && PinGuid == Other.PinGuid && StackGuids == Other.StackGuids
```

<a id="sym-376738"></a>

## FNiagaraCompileDependency::operator !=

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1853 · function

```
bool FNiagaraCompileDependency::operator !=(const FNiagaraCompileDependency & Other) const
```

AST · строки 1853–1856

```
1855 Возвращает !(*this == Other)
```

<a id="sym-376739"></a>

## ToNiagaraPooling

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1860 · prototype

```
ENCPoolMethod ToNiagaraPooling(EPSCPoolMethod PoolingMethod)
```

[Разбор связанной реализации](symbols-0370.md#sym-369635)

<a id="sym-376740"></a>

## ToPSCPoolMethod

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1861 · prototype

```
EPSCPoolMethod ToPSCPoolMethod(ENCPoolMethod PoolingMethod)
```

[Разбор связанной реализации](symbols-0370.md#sym-369636)

<a id="sym-376741"></a>

## FSynchronizeWithParameterDefinitionsArgs::FSynchronizeWithParameterDefinitionsArgs

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1885 · prototype

```
FSynchronizeWithParameterDefinitionsArgs::FSynchronizeWithParameterDefinitionsArgs()
```

[Разбор связанной реализации](symbols-0370.md#sym-369634)

<a id="sym-376742"></a>

## EvalConditional

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCommon.h, строка 1954 · function

```
bool EvalConditional(ENiagaraConditionalOperator Op,const T & A,const T & B)
```

AST · строки 1954–1968

```
1956 Выбор ветви — switch (Op)
1958   Ветка ENiagaraConditionalOperator::Equals
1958     Возвращает A == B
1959   Ветка ENiagaraConditionalOperator::NotEqual
1959     Возвращает A != B
1960   Ветка ENiagaraConditionalOperator::LessThan
1960     Возвращает A < B
1961   Ветка ENiagaraConditionalOperator::LessThanOrEqual
1961     Возвращает A <= B
1962   Ветка ENiagaraConditionalOperator::GreaterThan
1962     Возвращает A > B
1963   Ветка ENiagaraConditionalOperator::GreaterThanOrEqual
1963     Возвращает A >= B
1964   Ветка default
1964     Вызывает check(0)
1965 Операция — ;
1967 Возвращает false
```

<a id="sym-376743"></a>

## FNiagaraScriptAsyncCompileData::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCompilationTypes.h, строка 48 · prototype

```
FNiagaraScriptAsyncCompileData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-376744"></a>

## FNiagaraSystemAsyncCompileResults::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCompilationTypes.h, строка 69 · prototype

```
FNiagaraSystemAsyncCompileResults::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-376745"></a>

## FNiagaraQueryCompilationOptions::FNiagaraQueryCompilationOptions

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCompilationTypes.h, строка 97 · prototype

```
FNiagaraQueryCompilationOptions::FNiagaraQueryCompilationOptions()
```

[Разбор связанной реализации](symbols-0370.md#sym-369682)

<a id="sym-376746"></a>

## FNiagaraActiveCompilation::CreateCompilation

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCompilationTypes.h, строка 108 · prototype

```
TUniquePtr<FNiagaraActiveCompilation> FNiagaraActiveCompilation::CreateCompilation()
```

[Разбор связанной реализации](symbols-0370.md#sym-369679)

<a id="sym-376747"></a>

## FNiagaraActiveCompilation::Launch

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCompilationTypes.h, строка 110 · prototype

```
bool FNiagaraActiveCompilation::Launch(const FNiagaraCompilationOptions & Options)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-376748"></a>

## FNiagaraActiveCompilation::Abort

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCompilationTypes.h, строка 111 · prototype

```
void FNiagaraActiveCompilation::Abort()
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-376749"></a>

## FNiagaraActiveCompilation::QueryCompileComplete

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCompilationTypes.h, строка 112 · prototype

```
bool FNiagaraActiveCompilation::QueryCompileComplete(const FNiagaraQueryCompilationOptions & Options)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-376750"></a>

## FNiagaraActiveCompilation::ValidateConsistentResults

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCompilationTypes.h, строка 113 · prototype

```
bool FNiagaraActiveCompilation::ValidateConsistentResults(const FNiagaraQueryCompilationOptions & Options) const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-376751"></a>

## FNiagaraActiveCompilation::Apply

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCompilationTypes.h, строка 114 · prototype

```
void FNiagaraActiveCompilation::Apply(const FNiagaraQueryCompilationOptions & Options)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-376752"></a>

## FNiagaraActiveCompilation::ReportResults

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCompilationTypes.h, строка 115 · prototype

```
void FNiagaraActiveCompilation::ReportResults(const FNiagaraQueryCompilationOptions & Options) const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-376753"></a>

## FNiagaraActiveCompilation::BlocksBeginCacheForCooked

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCompilationTypes.h, строка 116 · function

```
bool FNiagaraActiveCompilation::BlocksBeginCacheForCooked() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 116–116

```
116 Возвращает false
```

<a id="sym-376754"></a>

## FNiagaraActiveCompilation::BlocksGarbageCollection

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCompilationTypes.h, строка 117 · function

```
bool FNiagaraActiveCompilation::BlocksGarbageCollection() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 117–117

```
117 Возвращает true
```

<a id="sym-376755"></a>

## FNiagaraActiveCompilation::Invalidate

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCompilationTypes.h, строка 119 · function

```
void FNiagaraActiveCompilation::Invalidate()
```

Выполняет присваивание bShouldApply из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 119–122

```
121 Записывает в bShouldApply значение false
```

<a id="sym-376756"></a>

## FNiagaraActiveCompilation::ShouldApply

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCompilationTypes.h, строка 124 · function

```
bool FNiagaraActiveCompilation::ShouldApply() const
```

AST · строки 124–127

```
126 Возвращает bShouldApply
```

<a id="sym-376757"></a>

## FNiagaraActiveCompilation::WasForced

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCompilationTypes.h, строка 129 · function

```
bool FNiagaraActiveCompilation::WasForced() const
```

AST · строки 129–132

```
131 Возвращает bForced
```

<a id="sym-376758"></a>

## FNiagaraActiveCompilation::WriteTimingsEntry

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCompilationTypes.h, строка 135 · prototype

```
void FNiagaraActiveCompilation::WriteTimingsEntry(const TCHAR * TimingsSource,const FNiagaraQueryCompilationOptions & Options,const FNiagaraSystemCompileMetrics & SystemMetrics) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369680)

<a id="sym-376759"></a>

## FNiagaraCompileHashVisitorDebugInfo::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCompileHashVisitor.h, строка 11 · prototype

```
FNiagaraCompileHashVisitorDebugInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-376760"></a>

## FNiagaraCompileHashVisitor::FNiagaraCompileHashVisitor

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCompileHashVisitor.h, строка 29 · function

```
FNiagaraCompileHashVisitor::FNiagaraCompileHashVisitor(FSHA1 & InHashState)
```

AST · строки 29–29

```
29 Инициализирует — : HashState(InHashState)
29 Пустое тело функции.
```

<a id="sym-376761"></a>

## FNiagaraCompileHashVisitor::AddDebugInfo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCompileHashVisitor.h, строка 37 · function

```
FNiagaraCompileHashVisitorDebugInfo * FNiagaraCompileHashVisitor::AddDebugInfo()
```

AST · строки 37–44

```
39 Если (LogCompileIdGeneration != 0)
41   Возвращает &Values.AddDefaulted_GetRef()
43 Возвращает nullptr
```

<a id="sym-376762"></a>

## FNiagaraCompileHashVisitor::ToDebugString

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCompileHashVisitor.h, строка 50 · function

```
void FNiagaraCompileHashVisitor::ToDebugString(const T * InData,uint64 InDataCount,FString & OutStr)
```

AST · строки 50–57

```
52 Цикл — for (int32 i = 0; i < InDataCount; i++)
54   Объявляет — FString DataStr = LexToString(InData[i]);
55   Вызывает OutStr.Appendf(TEXT("%s "), *DataStr)
```

<a id="sym-376763"></a>

## FNiagaraCompileHashVisitor::RegisterReference

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCompileHashVisitor.h, строка 62 · function

```
int32 FNiagaraCompileHashVisitor::RegisterReference(const void * InObject)
```

AST · строки 62–75

```
64 Если (InObject == nullptr)
66   Возвращает -1
69 Объявляет — int32 Index = ObjectList.Find(InObject);
70 Если (Index < 0)
72   Записывает в Index значение ObjectList.Add(InObject)
74 Возвращает Index
```

<a id="sym-376764"></a>

## FNiagaraCompileHashVisitor::UpdateReference

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCompileHashVisitor.h, строка 83 · function

```
bool FNiagaraCompileHashVisitor::UpdateReference(const TCHAR * InDebugName,const void * InObject)
```

AST · строки 83–87

```
85 Объявляет — int32 Index = RegisterReference(InObject);
86 Возвращает UpdatePOD(InDebugName, Index)
```

<a id="sym-376765"></a>

## FNiagaraCompileHashVisitor::UpdateArray

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCompileHashVisitor.h, строка 93 · function

```
bool FNiagaraCompileHashVisitor::UpdateArray(const TCHAR * InDebugName,const T * InData,uint64 InDataCount=1)
```

AST · строки 93–108

```
95 Операция — static_assert(TIsPODType<T>::Value, "UpdateArray does not support a constructor / destructor on the element class.");
96 Вызывает HashState.Update((const uint8 *)InData, sizeof(T)*InDataCount)
97 Ветка препроцессора — #if WITH_EDITORONLY_DATA
98   Если (LogCompileIdGeneration != 0)
100     Объявляет — FString ValuesStr = InDebugName;
101     Вызывает ValuesStr.Append(TEXT(" = "))
102     Вызывает ToDebugString(InData, InDataCount, ValuesStr)
103     Вызывает Values.Top().PropertyKeys.Push(InDebugName)
104     Вызывает Values.Top().PropertyValues.Push(ValuesStr)
107 Возвращает true
```

<a id="sym-376766"></a>

## FNiagaraCompileHashVisitor::UpdateName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCompileHashVisitor.h, строка 113 · function

```
bool FNiagaraCompileHashVisitor::UpdateName(const TCHAR * InDebugName,FName InName)
```

AST · строки 113–117

```
115 Объявляет — FNameBuilder NameString(InName);
116 Возвращает UpdateString(InDebugName, NameString.ToView())
```

<a id="sym-376767"></a>

## FNiagaraCompileHashVisitor::UpdatePOD

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCompileHashVisitor.h, строка 123 · function

```
bool FNiagaraCompileHashVisitor::UpdatePOD(const TCHAR * InDebugName,const T & InData)
```

AST · строки 123–138

```
125 Операция — static_assert(TIsPODType<T>::Value, "Update does not support a constructor / destructor on the element class.");
126 Операция — static_assert(!TIsPointer<T>::Value, "Update does not support pointer types.");
127 Вызывает HashState.Update((const uint8 *)&InData, sizeof(T))
128 Ветка препроцессора — #if WITH_EDITORONLY_DATA
129   Если (LogCompileIdGeneration != 0)
131     Объявляет — FString ValuesStr;
132     Вызывает ToDebugString(&InData, 1, ValuesStr)
133     Вызывает Values.Top().PropertyKeys.Push(InDebugName)
134     Вызывает Values.Top().PropertyValues.Push(ValuesStr)
137 Возвращает true
```

<a id="sym-376768"></a>

## FNiagaraCompileHashVisitor::UpdateShaderParameters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCompileHashVisitor.h, строка 141 · function

```
bool FNiagaraCompileHashVisitor::UpdateShaderParameters()
```

AST · строки 141–145

```
143 Объявляет — const FShaderParametersMetadata* ShaderParametersMetadata = TShaderParameterStructTypeInfo<T>::GetStructMetadata();
144 Возвращает UpdatePOD(ShaderParametersMetadata->GetStructTypeName(), ShaderParametersMetadata->GetLayoutHash())
```

<a id="sym-376769"></a>

## FNiagaraCompileHashVisitor::UpdateShaderFile

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCompileHashVisitor.h, строка 147 · prototype

```
bool FNiagaraCompileHashVisitor::UpdateShaderFile(const TCHAR * ShaderFilePath)
```

[Разбор связанной реализации](symbols-0370.md#sym-369685)

<a id="sym-376770"></a>

## FNiagaraCompileHashVisitor::UpdateString

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraCompileHashVisitor.h, строка 152 · prototype

```
bool FNiagaraCompileHashVisitor::UpdateString(const TCHAR * InDebugName,FStringView InData)
```

[Разбор связанной реализации](symbols-0370.md#sym-369686)

Комментарий исходника

```
Adds an string value to the hash.
```

<a id="sym-376771"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 49 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnNiagaraSystemFinished,class UNiagaraComponent *,PSystem)
```

Явное объявление · строки 49–49

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNiagaraSystemFinished,class UNiagaraComponent *,PSystem). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-376772"></a>

## UNiagaraComponent::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 63 · prototype

```
UNiagaraComponent::DECLARE_MULTICAST_DELEGATE(FOnSystemInstanceChanged)
```

Явное объявление · строки 63–63

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSystemInstanceChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-376773"></a>

## UNiagaraComponent::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 64 · prototype

```
UNiagaraComponent::DECLARE_MULTICAST_DELEGATE(FOnSynchronizedWithAssetParameters)
```

Явное объявление · строки 64–64

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSynchronizedWithAssetParameters). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-376774"></a>

## UNiagaraComponent::SetBoolParameter

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 70 · prototype

```
void UNiagaraComponent::SetBoolParameter(FName ParameterName,bool Param)
```

[Разбор связанной реализации](symbols-0370.md#sym-369720)

Комментарий исходника

```
******* UFXSystemComponent ********
```

<a id="sym-376775"></a>

## UNiagaraComponent::SetIntParameter

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 71 · prototype

```
void UNiagaraComponent::SetIntParameter(FName ParameterName,int Param)
```

[Разбор связанной реализации](symbols-0370.md#sym-369721)

<a id="sym-376776"></a>

## UNiagaraComponent::SetFloatParameter

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 72 · prototype

```
void UNiagaraComponent::SetFloatParameter(FName ParameterName,float Param)
```

[Разбор связанной реализации](symbols-0370.md#sym-369722)

<a id="sym-376777"></a>

## UNiagaraComponent::SetVectorParameter

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 73 · prototype

```
void UNiagaraComponent::SetVectorParameter(FName ParameterName,FVector Param)
```

[Разбор связанной реализации](symbols-0370.md#sym-369723)

<a id="sym-376778"></a>

## UNiagaraComponent::SetColorParameter

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 74 · prototype

```
void UNiagaraComponent::SetColorParameter(FName ParameterName,FLinearColor Param)
```

[Разбор связанной реализации](symbols-0370.md#sym-369724)

<a id="sym-376779"></a>

## UNiagaraComponent::SetActorParameter

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 75 · prototype

```
void UNiagaraComponent::SetActorParameter(FName ParameterName,class AActor * Param)
```

[Разбор связанной реализации](symbols-0370.md#sym-369725)

<a id="sym-376780"></a>

## UNiagaraComponent::GetFXSystemAsset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 77 · prototype

```
UFXSystemAsset * UNiagaraComponent::GetFXSystemAsset() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369726)

<a id="sym-376781"></a>

## UNiagaraComponent::SetEmitterEnable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 78 · prototype

```
void UNiagaraComponent::SetEmitterEnable(FName EmitterName,bool bNewEnableState)
```

[Разбор связанной реализации](symbols-0370.md#sym-369729)

<a id="sym-376782"></a>

## UNiagaraComponent::ReleaseToPool

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 79 · prototype

```
void UNiagaraComponent::ReleaseToPool()
```

[Разбор связанной реализации](symbols-0370.md#sym-369736)

<a id="sym-376783"></a>

## UNiagaraComponent::GetApproxMemoryUsage

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 80 · prototype

```
uint32 UNiagaraComponent::GetApproxMemoryUsage() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369737)

<a id="sym-376784"></a>

## UNiagaraComponent::ActivateSystem

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 81 · prototype

```
void UNiagaraComponent::ActivateSystem(bool bFlagAsJustAttached=false)
```

[Разбор связанной реализации](symbols-0370.md#sym-369738)

<a id="sym-376785"></a>

## UNiagaraComponent::GetFNameForStatID

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 84 · prototype

```
FName UNiagaraComponent::GetFNameForStatID() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369739)

<a id="sym-376786"></a>

## UNiagaraComponent::RequiresGameThreadEndOfFrameRecreate

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 86 · prototype

```
bool UNiagaraComponent::RequiresGameThreadEndOfFrameRecreate() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369740)

<a id="sym-376787"></a>

## UNiagaraComponent::OnRegister

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 183 · prototype

```
void UNiagaraComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0370.md#sym-369776)

<a id="sym-376788"></a>

## UNiagaraComponent::OnUnregister

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 184 · prototype

```
void UNiagaraComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0370.md#sym-369781)

<a id="sym-376789"></a>

## UNiagaraComponent::ApplyWorldOffset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 185 · prototype

```
void UNiagaraComponent::ApplyWorldOffset(const FVector & InOffset,bool bWorldShift)
```

[Разбор связанной реализации](symbols-0370.md#sym-369782)

<a id="sym-376790"></a>

## UNiagaraComponent::OnEndOfFrameUpdateDuringTick

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 186 · prototype

```
void UNiagaraComponent::OnEndOfFrameUpdateDuringTick()
```

[Разбор связанной реализации](symbols-0370.md#sym-369792)

<a id="sym-376791"></a>

## UNiagaraComponent::CreateRenderState_Concurrent

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 187 · prototype

```
void UNiagaraComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

[Разбор связанной реализации](symbols-0370.md#sym-369793)

<a id="sym-376792"></a>

## UNiagaraComponent::DestroyRenderState_Concurrent

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 188 · prototype

```
void UNiagaraComponent::DestroyRenderState_Concurrent()
```

[Разбор связанной реализации](symbols-0370.md#sym-369794)

<a id="sym-376793"></a>

## UNiagaraComponent::SendRenderDynamicData_Concurrent

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 189 · prototype

```
void UNiagaraComponent::SendRenderDynamicData_Concurrent()
```

[Разбор связанной реализации](symbols-0370.md#sym-369795)

<a id="sym-376794"></a>

## UNiagaraComponent::BeginDestroy

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 190 · prototype

```
void UNiagaraComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-0370.md#sym-369783)

<a id="sym-376795"></a>

## UNiagaraComponent::Activate

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 226 · prototype

```
void UNiagaraComponent::Activate(bool bReset=false)
```

[Разбор связанной реализации](symbols-0370.md#sym-369756)

<a id="sym-376796"></a>

## UNiagaraComponent::Deactivate

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 227 · prototype

```
void UNiagaraComponent::Deactivate()
```

[Разбор связанной реализации](symbols-0370.md#sym-369760)

<a id="sym-376797"></a>

## UNiagaraComponent::DeactivateImmediate

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 228 · prototype

```
void UNiagaraComponent::DeactivateImmediate()
```

[Разбор связанной реализации](symbols-0370.md#sym-369762)

<a id="sym-376798"></a>

## UNiagaraComponent::GetResourceSizeEx

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 229 · prototype

```
void UNiagaraComponent::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-0370.md#sym-369784)

<a id="sym-376799"></a>

## UNiagaraComponent::GetRequestedExecutionState

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 231 · prototype

```
ENiagaraExecutionState UNiagaraComponent::GetRequestedExecutionState() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369763)

<a id="sym-376800"></a>

## UNiagaraComponent::GetExecutionState

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 232 · prototype

```
ENiagaraExecutionState UNiagaraComponent::GetExecutionState() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369764)

<a id="sym-376801"></a>

## UNiagaraComponent::IsComplete

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 234 · prototype

```
bool UNiagaraComponent::IsComplete() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369765)

<a id="sym-376802"></a>

## UNiagaraComponent::ActivateInternal

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 239 · prototype

```
void UNiagaraComponent::ActivateInternal(bool bReset,bool bIsScalabilityCull)
```

[Разбор связанной реализации](symbols-0370.md#sym-369757)

Комментарий исходника

```
Internal versions that can be called from the scalability code.
These will behave as expected but will keep the component registered with the scalability manager.
```

<a id="sym-376803"></a>

## UNiagaraComponent::DeactivateInternal

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 240 · prototype

```
void UNiagaraComponent::DeactivateInternal(bool bIsScalabilityCull)
```

[Разбор связанной реализации](symbols-0370.md#sym-369761)

<a id="sym-376804"></a>

## UNiagaraComponent::DeactivateImmediateInternal

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 241 · prototype

```
void UNiagaraComponent::DeactivateImmediateInternal(bool bIsScalabilityCull)
```

[Разбор связанной реализации](symbols-0370.md#sym-369766)

<a id="sym-376805"></a>

## UNiagaraComponent::SetPausedInternal

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 242 · prototype

```
void UNiagaraComponent::SetPausedInternal(bool bInPaused,bool bIsScalabilityCull)
```

[Разбор связанной реализации](symbols-0370.md#sym-369751)

<a id="sym-376806"></a>

## UNiagaraComponent::ShouldPreCull

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 245 · prototype

```
bool UNiagaraComponent::ShouldPreCull()
```

[Разбор связанной реализации](symbols-0370.md#sym-369767)

<a id="sym-376807"></a>

## UNiagaraComponent::RegisterWithScalabilityManager

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 246 · prototype

```
void UNiagaraComponent::RegisterWithScalabilityManager()
```

[Разбор связанной реализации](symbols-0370.md#sym-369768)

<a id="sym-376808"></a>

## UNiagaraComponent::UnregisterWithScalabilityManager

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 247 · prototype

```
void UNiagaraComponent::UnregisterWithScalabilityManager()
```

[Разбор связанной реализации](symbols-0370.md#sym-369769)

<a id="sym-376809"></a>

## UNiagaraComponent::PostSystemTick_GameThread

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 249 · prototype

```
void UNiagaraComponent::PostSystemTick_GameThread()
```

[Разбор связанной реализации](symbols-0370.md#sym-369770)

<a id="sym-376810"></a>

## UNiagaraComponent::OnSystemComplete

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 250 · prototype

```
void UNiagaraComponent::OnSystemComplete(bool bExternalCompletion)
```

[Разбор связанной реализации](symbols-0370.md#sym-369771)

<a id="sym-376811"></a>

## UNiagaraComponent::TickComponent

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 254 · prototype

```
void UNiagaraComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0370.md#sym-369741)

<a id="sym-376812"></a>

## UNiagaraComponent::AdditionalStatObject

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 255 · prototype

```
const UObject * UNiagaraComponent::AdditionalStatObject() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369742)

<a id="sym-376813"></a>

## UNiagaraComponent::IsReadyForOwnerToAutoDestroy

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 256 · prototype

```
bool UNiagaraComponent::IsReadyForOwnerToAutoDestroy() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369777)

<a id="sym-376814"></a>

## UNiagaraComponent::OnComponentDestroyed

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 257 · prototype

```
void UNiagaraComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-0370.md#sym-369778)

<a id="sym-376815"></a>

## UNiagaraComponent::OnComponentCreated

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 258 · prototype

```
void UNiagaraComponent::OnComponentCreated()
```

[Разбор связанной реализации](symbols-0370.md#sym-369779)

<a id="sym-376816"></a>

## UNiagaraComponent::PostApplyToComponent

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 259 · prototype

```
void UNiagaraComponent::PostApplyToComponent()
```

[Разбор связанной реализации](symbols-0370.md#sym-369780)

<a id="sym-376817"></a>

## UNiagaraComponent::GetNumMaterials

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 263 · prototype

```
int32 UNiagaraComponent::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369797)

Комментарий исходника

```
~ Begin UPrimitiveComponent Interface
```

<a id="sym-376818"></a>

## UNiagaraComponent::CalcBounds

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 264 · prototype

```
FBoxSphereBounds UNiagaraComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369798)

<a id="sym-376819"></a>

## UNiagaraComponent::CreateSceneProxy

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 265 · prototype

```
FPrimitiveSceneProxy * UNiagaraComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0370.md#sym-369799)

<a id="sym-376820"></a>

## UNiagaraComponent::GetUsedMaterials

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 266 · prototype

```
void UNiagaraComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369802)

<a id="sym-376821"></a>

## UNiagaraComponent::GetStreamingRenderAssetInfo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 267 · prototype

```
void UNiagaraComponent::GetStreamingRenderAssetInfo(FStreamingTextureLevelContext & LevelContext,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369803)

<a id="sym-376822"></a>

## UNiagaraComponent::OnAttachmentChanged

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 268 · prototype

```
void UNiagaraComponent::OnAttachmentChanged()
```

[Разбор связанной реализации](symbols-0370.md#sym-369805)

<a id="sym-376823"></a>

## UNiagaraComponent::CollectPSOPrecacheData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 269 · prototype

```
void UNiagaraComponent::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

[Разбор связанной реализации](symbols-0370.md#sym-369801)

<a id="sym-376824"></a>

## UNiagaraComponent::OnChildAttached

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 273 · prototype

```
void UNiagaraComponent::OnChildAttached(USceneComponent * ChildComponent)
```

[Разбор связанной реализации](symbols-0370.md#sym-369806)

Комментарий исходника

```
~ Begin USceneComponent Interface
```

<a id="sym-376825"></a>

## UNiagaraComponent::OnChildDetached

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 274 · prototype

```
void UNiagaraComponent::OnChildDetached(USceneComponent * ChildComponent)
```

[Разбор связанной реализации](symbols-0370.md#sym-369807)

<a id="sym-376826"></a>

## UNiagaraComponent::IsVisible

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 275 · prototype

```
bool UNiagaraComponent::IsVisible() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369808)

<a id="sym-376827"></a>

## UNiagaraComponent::GetSystemSimulation

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 279 · prototype

```
TSharedPtr<FNiagaraSystemSimulation,ESPMode::ThreadSafe> UNiagaraComponent::GetSystemSimulation()
```

[Разбор связанной реализации](symbols-0370.md#sym-369791)

<a id="sym-376828"></a>

## UNiagaraComponent::InitializeSystem

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 281 · prototype

```
bool UNiagaraComponent::InitializeSystem()
```

[Разбор связанной реализации](symbols-0370.md#sym-369755)

<a id="sym-376829"></a>

## UNiagaraComponent::DestroyInstance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 282 · prototype

```
void UNiagaraComponent::DestroyInstance()
```

[Разбор связанной реализации](symbols-0370.md#sym-369772)

<a id="sym-376830"></a>

## UNiagaraComponent::DestroyInstanceNotComponent

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 283 · prototype

```
void UNiagaraComponent::DestroyInstanceNotComponent()
```

[Разбор связанной реализации](symbols-0370.md#sym-369773)

<a id="sym-376831"></a>

## UNiagaraComponent::OnPooledReuse

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 285 · prototype

```
void UNiagaraComponent::OnPooledReuse(UWorld * NewWorld)
```

[Разбор связанной реализации](symbols-0370.md#sym-369774)

<a id="sym-376832"></a>

## UNiagaraComponent::IsActiveForUpdateContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 287 · prototype

```
bool UNiagaraComponent::IsActiveForUpdateContext() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369775)

<a id="sym-376833"></a>

## UNiagaraComponent::SetAsset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 295 · prototype

```
void UNiagaraComponent::SetAsset(UNiagaraSystem * InAsset,bool bResetExistingOverrideParameters=true)
```

[Разбор связанной реализации](symbols-0370.md#sym-369916)

Комментарий исходника

```
Switch which asset the component is using.
This requires Niagara to wait for concurrent execution and the override parameter store to be synchronized with the new asset.
By default existing parameters are reset when we call SetAsset, modify bResetExistingOverrideParameters to leave existing parameter data as is.
```

<a id="sym-376834"></a>

## UNiagaraComponent::GetAsset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 298 · function

```
UNiagaraSystem * UNiagaraComponent::GetAsset() const
```

AST · строки 298–298

```
298 Возвращает Asset
```

<a id="sym-376835"></a>

## UNiagaraComponent::SetOcclusionQueryMode

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 301 · prototype

```
void UNiagaraComponent::SetOcclusionQueryMode(ENiagaraOcclusionQueryMode Mode)
```

[Разбор связанной реализации](symbols-0370.md#sym-369917)

<a id="sym-376836"></a>

## UNiagaraComponent::GetOcclusionQueryMode

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 304 · function

```
ENiagaraOcclusionQueryMode UNiagaraComponent::GetOcclusionQueryMode() const
```

AST · строки 304–304

```
304 Возвращает OcclusionQueryMode
```

<a id="sym-376837"></a>

## UNiagaraComponent::SetForceSolo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 307 · prototype

```
void UNiagaraComponent::SetForceSolo(bool bInForceSolo)
```

[Разбор связанной реализации](symbols-0370.md#sym-369918)

<a id="sym-376838"></a>

## UNiagaraComponent::GetForceSolo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 310 · function

```
bool UNiagaraComponent::GetForceSolo() const
```

AST · строки 310–310

```
310 Возвращает bForceSolo
```

<a id="sym-376839"></a>

## UNiagaraComponent::RequiresSoloMode

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 313 · prototype

```
bool UNiagaraComponent::RequiresSoloMode() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369919)

<a id="sym-376840"></a>

## UNiagaraComponent::UpdateInstanceSoloMode

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 314 · prototype

```
void UNiagaraComponent::UpdateInstanceSoloMode()
```

[Разбор связанной реализации](symbols-0370.md#sym-369920)

<a id="sym-376841"></a>

## UNiagaraComponent::GetReadinessSettings

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 317 · prototype

```
const FNiagaraReadinessSettings & UNiagaraComponent::GetReadinessSettings() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369921)

<a id="sym-376842"></a>

## UNiagaraComponent::GetHighestEmitterImportance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 318 · prototype

```
ENiagaraEmitterImportance UNiagaraComponent::GetHighestEmitterImportance() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369922)

<a id="sym-376843"></a>

## UNiagaraComponent::CheckEmitterPSOStillRunning

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 321 · prototype

```
bool UNiagaraComponent::CheckEmitterPSOStillRunning() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369923)

Комментарий исходника

```
returns true if the pso job is still running
```

<a id="sym-376844"></a>

## UNiagaraComponent::CheckPSOCacheIsReadyToRun

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 322 · prototype

```
bool UNiagaraComponent::CheckPSOCacheIsReadyToRun()
```

[Разбор связанной реализации](symbols-0370.md#sym-369925)

<a id="sym-376845"></a>

## UNiagaraComponent::PrecachePSOs

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 325 · prototype

```
void UNiagaraComponent::PrecachePSOs()
```

[Разбор связанной реализации](symbols-0370.md#sym-369926)

<a id="sym-376846"></a>

## UNiagaraComponent::SetGpuComputeDebug

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 328 · prototype

```
void UNiagaraComponent::SetGpuComputeDebug(bool bEnableDebug)
```

[Разбор связанной реализации](symbols-0370.md#sym-369927)

<a id="sym-376847"></a>

## UNiagaraComponent::SetCustomTimeDilation

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 335 · prototype

```
void UNiagaraComponent::SetCustomTimeDilation(float Dilation=1.0f)
```

[Разбор связанной реализации](symbols-0370.md#sym-369928)

Комментарий исходника

```
Sets the custom time dilation value for the component.
Note: This is only available on components that are in solo mode currently.
```

<a id="sym-376848"></a>

## UNiagaraComponent::GetCustomTimeDilation

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 338 · function

```
float UNiagaraComponent::GetCustomTimeDilation() const
```

AST · строки 338–338

```
338 Возвращает CustomTimeDilation
```

<a id="sym-376849"></a>

## UNiagaraComponent::GetAgeUpdateMode

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 341 · prototype

```
ENiagaraAgeUpdateMode UNiagaraComponent::GetAgeUpdateMode() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369893)

<a id="sym-376850"></a>

## UNiagaraComponent::SetAgeUpdateMode

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 345 · prototype

```
void UNiagaraComponent::SetAgeUpdateMode(ENiagaraAgeUpdateMode InAgeUpdateMode)
```

[Разбор связанной реализации](symbols-0370.md#sym-369894)

Комментарий исходника

```
Sets the age update mode for the System instance.
```

<a id="sym-376851"></a>

## UNiagaraComponent::GetDesiredAge

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 349 · prototype

```
float UNiagaraComponent::GetDesiredAge() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369895)

Комментарий исходника

```
Gets the desired age of the System instance.  This is only relevant when using the DesiredAge age update mode.
```

<a id="sym-376852"></a>

## UNiagaraComponent::SetDesiredAge

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 353 · prototype

```
void UNiagaraComponent::SetDesiredAge(float InDesiredAge)
```

[Разбор связанной реализации](symbols-0370.md#sym-369896)

Комментарий исходника

```
Sets the desired age of the System instance.  This is only relevant when using the DesiredAge age update mode.
```

<a id="sym-376853"></a>

## UNiagaraComponent::SeekToDesiredAge

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 358 · prototype

```
void UNiagaraComponent::SeekToDesiredAge(float InDesiredAge)
```

[Разбор связанной реализации](symbols-0370.md#sym-369897)

Комментарий исходника

```
Sets the desired age of the System instance and designates that this change is a seek.  When seeking to a desired age the
The component can optionally prevent rendering.
```

<a id="sym-376854"></a>

## UNiagaraComponent::SetCanRenderWhileSeeking

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 362 · prototype

```
void UNiagaraComponent::SetCanRenderWhileSeeking(bool bInCanRenderWhileSeeking)
```

[Разбор связанной реализации](symbols-0370.md#sym-369898)

Комментарий исходника

```
Sets whether or not the system can render while seeking.
```

<a id="sym-376855"></a>

## UNiagaraComponent::GetSeekDelta

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 367 · prototype

```
float UNiagaraComponent::GetSeekDelta() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369899)

Комментарий исходника

```
Gets the delta value which is used when seeking from the current age, to the desired age.  This is only relevant
when using the DesiredAge age update mode.
```

<a id="sym-376856"></a>

## UNiagaraComponent::SetSeekDelta

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 372 · prototype

```
void UNiagaraComponent::SetSeekDelta(float InSeekDelta)
```

[Разбор связанной реализации](symbols-0370.md#sym-369900)

Комментарий исходника

```
Sets the delta value which is used when seeking from the current age, to the desired age.  This is only relevant
when using the DesiredAge age update mode.
```

<a id="sym-376857"></a>

## UNiagaraComponent::GetLockDesiredAgeDeltaTimeToSeekDelta

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 378 · prototype

```
bool UNiagaraComponent::GetLockDesiredAgeDeltaTimeToSeekDelta() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369901)

Комментарий исходника

```
Gets whether or not the delta time used to tick the system instance when using desired age is locked to the seek delta.  When true, the system instance
will only be ticked when the desired age has changed by more than the seek delta.  When false the system instance will be ticked by the change in desired
age when not seeking.
```

<a id="sym-376858"></a>

## UNiagaraComponent::SetLockDesiredAgeDeltaTimeToSeekDelta

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 384 · prototype

```
void UNiagaraComponent::SetLockDesiredAgeDeltaTimeToSeekDelta(bool bLock)
```

[Разбор связанной реализации](symbols-0370.md#sym-369902)

Комментарий исходника

```
Sets whether or not the delta time used to tick the system instance when using desired age is locked to the seek delta.  When true, the system instance
will only be ticked when the desired age has changed by more than the seek delta.  When false the system instance will be ticked by the change in desired
age when not seeking.
```

<a id="sym-376859"></a>

## UNiagaraComponent::GetMaxSimTime

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 392 · prototype

```
float UNiagaraComponent::GetMaxSimTime() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369903)

Комментарий исходника

```
Get the maximum CPU time in seconds we will simulate to the desired age, when we go beyond this limit ticks will be processed in the next frame.
This is only relevant when using the DesiredAge age update mode.
Note: The componet will not be visibile if we have ticks to process and SetCanRenderWhileSeeking is set to true
```

<a id="sym-376860"></a>

## UNiagaraComponent::SetMaxSimTime

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 400 · prototype

```
void UNiagaraComponent::SetMaxSimTime(float InMaxTime)
```

[Разбор связанной реализации](symbols-0370.md#sym-369904)

Комментарий исходника

```
Sets the maximum CPU time in seconds we will simulate to the desired age, when we go beyond this limit ticks will be processed in the next frame.
This is only relevant when using the DesiredAge age update mode.
Note: The componet will not be visibile if we have ticks to process and SetCanRenderWhileSeeking is set to true
```

<a id="sym-376861"></a>

## UNiagaraComponent::SetAutoDestroy

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 403 · prototype

```
void UNiagaraComponent::SetAutoDestroy(bool bInAutoDestroy)
```

[Разбор связанной реализации](symbols-0370.md#sym-369905)

<a id="sym-376862"></a>

## UNiagaraComponent::GetSystemInstance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 406 · prototype

```
FNiagaraSystemInstance * UNiagaraComponent::GetSystemInstance() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369906)

<a id="sym-376863"></a>

## UNiagaraComponent::GetSystemInstanceController

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 408 · function

```
FNiagaraSystemInstanceControllerPtr UNiagaraComponent::GetSystemInstanceController()
```

AST · строки 408–408

```
408 Возвращает SystemInstanceController
```

<a id="sym-376864"></a>

## UNiagaraComponent::GetSystemInstanceController

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 409 · function

```
FNiagaraSystemInstanceControllerConstPtr UNiagaraComponent::GetSystemInstanceController() const
```

AST · строки 409–409

```
409 Возвращает SystemInstanceController
```

<a id="sym-376865"></a>

## UNiagaraComponent::SetTickBehavior

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 412 · prototype

```
void UNiagaraComponent::SetTickBehavior(ENiagaraTickBehavior NewTickBehavior)
```

[Разбор связанной реализации](symbols-0370.md#sym-369809)

<a id="sym-376866"></a>

## UNiagaraComponent::GetTickBehavior

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 415 · function

```
ENiagaraTickBehavior UNiagaraComponent::GetTickBehavior() const
```

AST · строки 415–415

```
415 Возвращает TickBehavior
```

<a id="sym-376867"></a>

## UNiagaraComponent::SetSystemFixedBounds

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 423 · prototype

```
void UNiagaraComponent::SetSystemFixedBounds(FBox LocalBounds)
```

[Разбор связанной реализации](symbols-0370.md#sym-369730)

Комментарий исходника

```
Sets the fixed bounds for the system instance, this overrides all other bounds.
The box is expected to be in local space not world space.
A default uninitialized box will clear the fixed bounds and revert back to system fixed / dynamic bounds.
```

<a id="sym-376868"></a>

## UNiagaraComponent::GetSystemFixedBounds

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 431 · prototype

```
FBox UNiagaraComponent::GetSystemFixedBounds() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369731)

Комментарий исходника

```
Gets the fixed bounds for the system instance.
This will return the user set fixed bounds if set, or the systems fixed bounds if set.
Note: The returned box may be invalid if no fixed bounds exist
```

<a id="sym-376869"></a>

## UNiagaraComponent::ClearSystemFixedBounds

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 435 · prototype

```
void UNiagaraComponent::ClearSystemFixedBounds()
```

[Разбор связанной реализации](symbols-0370.md#sym-369732)

Комментарий исходника

```
Clear any previously set fixed bounds for the system instance.
```

<a id="sym-376870"></a>

## UNiagaraComponent::SetEmitterFixedBounds

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 443 · prototype

```
void UNiagaraComponent::SetEmitterFixedBounds(FName EmitterName,FBox LocalBounds)
```

[Разбор связанной реализации](symbols-0370.md#sym-369733)

Комментарий исходника

```
Sets the fixed bounds for an emitter instance, this overrides all other bounds.
The box is expected to be in local space not world space.
A default uninitialized box will clear the fixed bounds and revert back to emitter fixed / dynamic bounds.
```

<a id="sym-376871"></a>

## UNiagaraComponent::GetEmitterFixedBounds

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 451 · prototype

```
FBox UNiagaraComponent::GetEmitterFixedBounds(FName EmitterName) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369734)

Комментарий исходника

```
Gets the fixed bounds for an emitter instance.
This will return the user set fixed bounds if set, or the emitters fixed bounds if set.
Note: The returned box may be invalid if no fixed bounds exist
```

<a id="sym-376872"></a>

## UNiagaraComponent::ClearEmitterFixedBounds

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 455 · prototype

```
void UNiagaraComponent::ClearEmitterFixedBounds(FName EmitterName)
```

[Разбор связанной реализации](symbols-0370.md#sym-369735)

Комментарий исходника

```
Clear any previously set fixed bounds for the emitter instance.
```

<a id="sym-376873"></a>

## UNiagaraComponent::SetRandomSeedOffset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 458 · prototype

```
void UNiagaraComponent::SetRandomSeedOffset(int32 NewRandomSeedOffset)
```

[Разбор связанной реализации](symbols-0370.md#sym-369810)

<a id="sym-376874"></a>

## UNiagaraComponent::GetRandomSeedOffset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 461 · function

```
int32 UNiagaraComponent::GetRandomSeedOffset() const
```

AST · строки 461–461

```
461 Возвращает RandomSeedOffset
```

<a id="sym-376875"></a>

## UNiagaraComponent::SetNiagaraVariableLinearColor

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 466 · prototype

```
void UNiagaraComponent::SetNiagaraVariableLinearColor(const FString & InVariableName,const FLinearColor & InValue)
```

[Разбор связанной реализации](symbols-0370.md#sym-369812)

Комментарий исходника

```
Sets a Niagara FLinearColor parameter by name, overriding locally if necessary.
```

<a id="sym-376876"></a>

## UNiagaraComponent::SetVariableLinearColor

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 470 · prototype

```
void UNiagaraComponent::SetVariableLinearColor(FName InVariableName,const FLinearColor & InValue)
```

[Разбор связанной реализации](symbols-0370.md#sym-369811)

Комментарий исходника

```
Sets a Niagara FLinearColor parameter by name, overriding locally if necessary.
```

<a id="sym-376877"></a>

## UNiagaraComponent::SetNiagaraVariableVec4

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 475 · prototype

```
void UNiagaraComponent::SetNiagaraVariableVec4(const FString & InVariableName,const FVector4 & InValue)
```

[Разбор связанной реализации](symbols-0370.md#sym-369818)

Комментарий исходника

```
Sets a Niagara Vector4 parameter by name, overriding locally if necessary.
```

<a id="sym-376878"></a>

## UNiagaraComponent::SetVariableVec4

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 479 · prototype

```
void UNiagaraComponent::SetVariableVec4(FName InVariableName,const FVector4 & InValue)
```

[Разбор связанной реализации](symbols-0370.md#sym-369817)

Комментарий исходника

```
Sets a Niagara Vector4 parameter by name, overriding locally if necessary.
```

<a id="sym-376879"></a>

## UNiagaraComponent::SetNiagaraVariableQuat

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 484 · prototype

```
void UNiagaraComponent::SetNiagaraVariableQuat(const FString & InVariableName,const FQuat & InValue)
```

[Разбор связанной реализации](symbols-0370.md#sym-369814)

Комментарий исходника

```
Sets a Niagara quaternion parameter by name, overriding locally if necessary.
```

<a id="sym-376880"></a>

## UNiagaraComponent::SetVariableQuat

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 488 · prototype

```
void UNiagaraComponent::SetVariableQuat(FName InVariableName,const FQuat & InValue)
```

[Разбор связанной реализации](symbols-0370.md#sym-369813)

Комментарий исходника

```
Sets a Niagara quaternion parameter by name, overriding locally if necessary.
```

<a id="sym-376881"></a>

## UNiagaraComponent::SetNiagaraVariableMatrix

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 493 · prototype

```
void UNiagaraComponent::SetNiagaraVariableMatrix(const FString & InVariableName,const FMatrix & InValue)
```

[Разбор связанной реализации](symbols-0370.md#sym-369815)

Комментарий исходника

```
Sets a Niagara matrix parameter by name, overriding locally if necessary.
```

<a id="sym-376882"></a>

## UNiagaraComponent::SetVariableMatrix

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 497 · prototype

```
void UNiagaraComponent::SetVariableMatrix(FName InVariableName,const FMatrix & InValue)
```

[Разбор связанной реализации](symbols-0370.md#sym-369816)

Комментарий исходника

```
Sets a Niagara matrix parameter by name, overriding locally if necessary.
```

<a id="sym-376883"></a>

## UNiagaraComponent::SetNiagaraVariableVec3

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 502 · prototype

```
void UNiagaraComponent::SetNiagaraVariableVec3(const FString & InVariableName,FVector InValue)
```

[Разбор связанной реализации](symbols-0370.md#sym-369820)

Комментарий исходника

```
Sets a Niagara Vector3 parameter by name, overriding locally if necessary.
```

<a id="sym-376884"></a>

## UNiagaraComponent::SetVariableVec3

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 506 · prototype

```
void UNiagaraComponent::SetVariableVec3(FName InVariableName,FVector InValue)
```

[Разбор связанной реализации](symbols-0370.md#sym-369819)

Комментарий исходника

```
Sets a Niagara Vector3 parameter by name, overriding locally if necessary.
```

<a id="sym-376885"></a>

## UNiagaraComponent::SetNiagaraVariablePosition

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 511 · prototype

```
void UNiagaraComponent::SetNiagaraVariablePosition(const FString & InVariableName,FVector InValue)
```

[Разбор связанной реализации](symbols-0370.md#sym-369822)

Комментарий исходника

```
Sets a Niagara Position parameter by name, overriding locally if necessary.
```

<a id="sym-376886"></a>

## UNiagaraComponent::SetVariablePosition

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 515 · prototype

```
void UNiagaraComponent::SetVariablePosition(FName InVariableName,FVector InValue)
```

[Разбор связанной реализации](symbols-0370.md#sym-369821)

Комментарий исходника

```
Sets a Niagara Position parameter by name, overriding locally if necessary.
```

<a id="sym-376887"></a>

## UNiagaraComponent::SetNiagaraVariableVec2

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 520 · prototype

```
void UNiagaraComponent::SetNiagaraVariableVec2(const FString & InVariableName,FVector2D InValue)
```

[Разбор связанной реализации](symbols-0370.md#sym-369824)

Комментарий исходника

```
Sets a Niagara Vector2 parameter by name, overriding locally if necessary.
```

<a id="sym-376888"></a>

## UNiagaraComponent::SetVariableVec2

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 524 · prototype

```
void UNiagaraComponent::SetVariableVec2(FName InVariableName,FVector2D InValue)
```

[Разбор связанной реализации](symbols-0370.md#sym-369823)

Комментарий исходника

```
Sets a Niagara Vector2 parameter by name, overriding locally if necessary.
```

<a id="sym-376889"></a>

## UNiagaraComponent::SetNiagaraVariableFloat

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 529 · prototype

```
void UNiagaraComponent::SetNiagaraVariableFloat(const FString & InVariableName,float InValue)
```

[Разбор связанной реализации](symbols-0370.md#sym-369826)

Комментарий исходника

```
Sets a Niagara float parameter by name, overriding locally if necessary.
```

<a id="sym-376890"></a>

## UNiagaraComponent::SetVariableFloat

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 533 · prototype

```
void UNiagaraComponent::SetVariableFloat(FName InVariableName,float InValue)
```

[Разбор связанной реализации](symbols-0370.md#sym-369825)

Комментарий исходника

```
Sets a Niagara float parameter by name, overriding locally if necessary.
```

<a id="sym-376891"></a>

## UNiagaraComponent::SetNiagaraVariableInt

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 538 · prototype

```
void UNiagaraComponent::SetNiagaraVariableInt(const FString & InVariableName,int32 InValue)
```

[Разбор связанной реализации](symbols-0370.md#sym-369828)

Комментарий исходника

```
Sets a Niagara int parameter by name, overriding locally if necessary.
```

<a id="sym-376892"></a>

## UNiagaraComponent::SetVariableInt

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 542 · prototype

```
void UNiagaraComponent::SetVariableInt(FName InVariableName,int32 InValue)
```

[Разбор связанной реализации](symbols-0370.md#sym-369827)

Комментарий исходника

```
Sets a Niagara int parameter by name, overriding locally if necessary.
```

<a id="sym-376893"></a>

## UNiagaraComponent::SetNiagaraVariableBool

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 547 · prototype

```
void UNiagaraComponent::SetNiagaraVariableBool(const FString & InVariableName,bool InValue)
```

[Разбор связанной реализации](symbols-0370.md#sym-369830)

Комментарий исходника

```
Sets a Niagara bool parameter by name, overriding locally if necessary.
```

<a id="sym-376894"></a>

## UNiagaraComponent::SetVariableBool

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 551 · prototype

```
void UNiagaraComponent::SetVariableBool(FName InVariableName,bool InValue)
```

[Разбор связанной реализации](symbols-0370.md#sym-369829)

Комментарий исходника

```
Sets a Niagara bool parameter by name, overriding locally if necessary.
```

<a id="sym-376895"></a>

## UNiagaraComponent::SetNiagaraVariableActor

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 555 · prototype

```
void UNiagaraComponent::SetNiagaraVariableActor(const FString & InVariableName,AActor * Actor)
```

[Разбор связанной реализации](symbols-0370.md#sym-369832)

<a id="sym-376896"></a>

## UNiagaraComponent::SetVariableActor

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 558 · prototype

```
void UNiagaraComponent::SetVariableActor(FName InVariableName,AActor * Actor)
```

[Разбор связанной реализации](symbols-0370.md#sym-369831)

<a id="sym-376897"></a>

## UNiagaraComponent::SetNiagaraVariableObject

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 562 · prototype

```
void UNiagaraComponent::SetNiagaraVariableObject(const FString & InVariableName,UObject * Object)
```

[Разбор связанной реализации](symbols-0370.md#sym-369834)

<a id="sym-376898"></a>

## UNiagaraComponent::SetVariableObject

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 565 · prototype

```
void UNiagaraComponent::SetVariableObject(FName InVariableName,UObject * Object)
```

[Разбор связанной реализации](symbols-0370.md#sym-369833)

<a id="sym-376899"></a>

## UNiagaraComponent::SetVariableMaterial

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 568 · prototype

```
void UNiagaraComponent::SetVariableMaterial(FName InVariableName,UMaterialInterface * Object)
```

[Разбор связанной реализации](symbols-0370.md#sym-369835)

<a id="sym-376900"></a>

## UNiagaraComponent::SetVariableStaticMesh

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 571 · prototype

```
void UNiagaraComponent::SetVariableStaticMesh(FName InVariableName,UStaticMesh * InValue)
```

[Разбор связанной реализации](symbols-0370.md#sym-369836)

<a id="sym-376901"></a>

## UNiagaraComponent::SetVariableTexture

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 574 · prototype

```
void UNiagaraComponent::SetVariableTexture(FName InVariableName,class UTexture * Texture)
```

[Разбор связанной реализации](symbols-0370.md#sym-369837)

<a id="sym-376902"></a>

## UNiagaraComponent::SetVariableTextureRenderTarget

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 577 · prototype

```
void UNiagaraComponent::SetVariableTextureRenderTarget(FName InVariableName,class UTextureRenderTarget * TextureRenderTarget)
```

[Разбор связанной реализации](symbols-0370.md#sym-369838)

<a id="sym-376903"></a>

## UNiagaraComponent::GetVariableBool

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 581 · prototype

```
bool UNiagaraComponent::GetVariableBool(FName InVariableName,bool & bIsValid) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369841)

Комментарий исходника

```
Gets a Niagara bool parameter by name.
```

<a id="sym-376904"></a>

## UNiagaraComponent::GetVariableInt

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 585 · prototype

```
int32 UNiagaraComponent::GetVariableInt(FName InVariableName,bool & bIsValid) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369842)

Комментарий исходника

```
Gets a Niagara int parameter by name.
```

<a id="sym-376905"></a>

## UNiagaraComponent::GetVariableFloat

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 589 · prototype

```
float UNiagaraComponent::GetVariableFloat(FName InVariableName,bool & bIsValid) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369843)

Комментарий исходника

```
Gets a Niagara float parameter by name.
```

<a id="sym-376906"></a>

## UNiagaraComponent::GetVariableVec2

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 593 · prototype

```
FVector2D UNiagaraComponent::GetVariableVec2(FName InVariableName,bool & bIsValid) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369844)

Комментарий исходника

```
Gets a Niagara Vector2 parameter by name.
```

<a id="sym-376907"></a>

## UNiagaraComponent::GetVariableVec3

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 597 · prototype

```
FVector UNiagaraComponent::GetVariableVec3(FName InVariableName,bool & bIsValid) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369845)

Комментарий исходника

```
Gets a Niagara Vector3 parameter by name.
```

<a id="sym-376908"></a>

## UNiagaraComponent::GetVariableVec4

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 601 · prototype

```
FVector4 UNiagaraComponent::GetVariableVec4(FName InVariableName,bool & bIsValid) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369846)

Комментарий исходника

```
Gets a Niagara Vector4 parameter by name.
```

<a id="sym-376909"></a>

## UNiagaraComponent::GetVariablePosition

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 605 · prototype

```
FVector UNiagaraComponent::GetVariablePosition(FName InVariableName,bool & bIsValid) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369847)

Комментарий исходника

```
Gets a Niagara Position parameter by name.
```

<a id="sym-376910"></a>

## UNiagaraComponent::GetVariableColor

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 609 · prototype

```
FLinearColor UNiagaraComponent::GetVariableColor(FName InVariableName,bool & bIsValid) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369848)

Комментарий исходника

```
Gets a Niagara Linear Color parameter by name.
```

<a id="sym-376911"></a>

## UNiagaraComponent::GetVariableQuat

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 613 · prototype

```
FQuat UNiagaraComponent::GetVariableQuat(FName InVariableName,bool & bIsValid) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369849)

Комментарий исходника

```
Gets a Niagara quaternion parameter by name.
```

<a id="sym-376912"></a>

## UNiagaraComponent::GetVariableMatrix

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 617 · prototype

```
FMatrix UNiagaraComponent::GetVariableMatrix(FName InVariableName,bool & bIsValid) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369850)

Комментарий исходника

```
Gets a Niagara matrix parameter by name.
```

<a id="sym-376913"></a>

## UNiagaraComponent::SetVariable_InternalUseOnly

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 620 · prototype

```
void UNiagaraComponent::SetVariable_InternalUseOnly(const FNiagaraVariableBase & Variable,const FNiagaraVariant & Variant)
```

[Разбор связанной реализации](symbols-0370.md#sym-369839)

Комментарий исходника

```
For internal use only. Do not use.
```

<a id="sym-376914"></a>

## UNiagaraComponent::GetVariable_InternalUseOnly

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 623 · prototype

```
void UNiagaraComponent::GetVariable_InternalUseOnly(const FNiagaraVariableBase & Variable,FNiagaraVariant & Variant) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369840)

Комментарий исходника

```
For internal use only. Do not use.
```

<a id="sym-376915"></a>

## UNiagaraComponent::SetParameterCollectionOverride

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 631 · prototype

```
void UNiagaraComponent::SetParameterCollectionOverride(UNiagaraParameterCollectionInstance * ParameterCollection)
```

[Разбор связанной реализации](symbols-0370.md#sym-369851)

Комментарий исходника

```
Override the parameter collection to use.
The order for resolving collections is Component -> System -> World.
Note that when using a collection override the simulation may be forced in solo mode which is less performant.
```

<a id="sym-376916"></a>

## UNiagaraComponent::RemoveParameterCollectionOverride

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 635 · prototype

```
void UNiagaraComponent::RemoveParameterCollectionOverride(UNiagaraParameterCollectionInstance * OverrideCollection)
```

[Разбор связанной реализации](symbols-0370.md#sym-369853)

Комментарий исходника

```
Remove the override collection, this will revert back to the default instance.
```

<a id="sym-376917"></a>

## UNiagaraComponent::ClearParameterCollectionOverrides

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 639 · prototype

```
void UNiagaraComponent::ClearParameterCollectionOverrides()
```

[Разбор связанной реализации](symbols-0370.md#sym-369854)

Комментарий исходника

```
Clear all parameter collection overrides.
```

<a id="sym-376918"></a>

## UNiagaraComponent::GetParameterCollectionOverride

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 642 · prototype

```
UNiagaraParameterCollectionInstance * UNiagaraComponent::GetParameterCollectionOverride(UNiagaraParameterCollection * ParameterCollection) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369855)

Комментарий исходника

```
Get the current parameter collection override if one exists.
```

<a id="sym-376919"></a>

## UNiagaraComponent::ResetSystem

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 646 · prototype

```
void UNiagaraComponent::ResetSystem()
```

[Разбор связанной реализации](symbols-0370.md#sym-369743)

Комментарий исходника

```
Resets the System to it's initial pre-simulated state.
```

<a id="sym-376920"></a>

## UNiagaraComponent::ReinitializeSystem

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 650 · prototype

```
void UNiagaraComponent::ReinitializeSystem()
```

[Разбор связанной реализации](symbols-0370.md#sym-369744)

Комментарий исходника

```
Called on when an external object wishes to force this System to reinitialize itself from the System data.
```

<a id="sym-376921"></a>

## UNiagaraComponent::GetRenderingEnabled

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 653 · prototype

```
bool UNiagaraComponent::GetRenderingEnabled() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369745)

Комментарий исходника

```
Gets whether or not rendering is enabled for this component.
```

<a id="sym-376922"></a>

## UNiagaraComponent::SetRenderingEnabled

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 657 · prototype

```
void UNiagaraComponent::SetRenderingEnabled(bool bInRenderingEnabled)
```

[Разбор связанной реализации](symbols-0370.md#sym-369746)

Комментарий исходника

```
Sets whether or not rendering is enabled for this component.
```

<a id="sym-376923"></a>

## UNiagaraComponent::AdvanceSimulation

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 661 · prototype

```
void UNiagaraComponent::AdvanceSimulation(int32 TickCount,float TickDeltaSeconds)
```

[Разбор связанной реализации](symbols-0370.md#sym-369747)

Комментарий исходника

```
Advances this system's simulation by the specified number of ticks and delta time.
```

<a id="sym-376924"></a>

## UNiagaraComponent::AdvanceSimulationByTime

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 665 · prototype

```
void UNiagaraComponent::AdvanceSimulationByTime(float SimulateTime,float TickDeltaSeconds)
```

[Разбор связанной реализации](symbols-0370.md#sym-369748)

Комментарий исходника

```
Advances this system's simulation by the specified time in seconds and delta time. Advancement is done in whole ticks of TickDeltaSeconds so actual simulated time will be the nearest lower multiple of TickDeltaSeconds.
```

<a id="sym-376925"></a>

## UNiagaraComponent::SetPaused

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 668 · prototype

```
void UNiagaraComponent::SetPaused(bool bInPaused)
```

[Разбор связанной реализации](symbols-0370.md#sym-369749)

<a id="sym-376926"></a>

## UNiagaraComponent::IsPaused

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 671 · prototype

```
bool UNiagaraComponent::IsPaused() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369750)

<a id="sym-376927"></a>

## UNiagaraComponent::GetDataInterface

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 675 · prototype

```
UNiagaraDataInterface * UNiagaraComponent::GetDataInterface(const FString & Name)
```

[Разбор связанной реализации](symbols-0370.md#sym-369752)

<a id="sym-376928"></a>

## UNiagaraComponent::SetSystemSignificanceIndex

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 681 · prototype

```
void UNiagaraComponent::SetSystemSignificanceIndex(int32 InIndex)
```

[Разбор связанной реализации](symbols-0370.md#sym-369753)

Комментарий исходника

```
The significant index for this component. i.e. this is the Nth most significant instance of it's system in the scene.
Passed to the script to allow us to scale down internally for less significant systems instances.
```

<a id="sym-376929"></a>

## UNiagaraComponent::Serialize

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 684 · prototype

```
void UNiagaraComponent::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-0370.md#sym-369858)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-376930"></a>

## UNiagaraComponent::PostLoad

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 685 · prototype

```
void UNiagaraComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0370.md#sym-369859)

<a id="sym-376931"></a>

## UNiagaraComponent::DeclareConstructClasses

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 687 · prototype

```
void UNiagaraComponent::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-0370.md#sym-369861)

<a id="sym-376932"></a>

## UNiagaraComponent::CanEditChange

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 691 · prototype

```
bool UNiagaraComponent::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369863)

<a id="sym-376933"></a>

## UNiagaraComponent::PreEditChange

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 693 · prototype

```
void UNiagaraComponent::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0370.md#sym-369864)

<a id="sym-376934"></a>

## UNiagaraComponent::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 694 · prototype

```
void UNiagaraComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0370.md#sym-369865)

<a id="sym-376935"></a>

## UNiagaraComponent::FindParameterOverride

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 702 · prototype

```
FNiagaraVariant UNiagaraComponent::FindParameterOverride(const FNiagaraVariableBase & InKey) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369884)

Комментарий исходника

```
Find the value of an overridden parameter.  The value returned may not be the current value being used by the simulation but
will reflect the last value which has been set through the editor on a component placed in a level, or on a component in the 
blueprint editor.
Returns null if the parameter isn't overridden by this component.
```

<a id="sym-376936"></a>

## UNiagaraComponent::GetCurrentParameterValue

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 706 · prototype

```
FNiagaraVariant UNiagaraComponent::GetCurrentParameterValue(const FNiagaraVariableBase & InKey) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369885)

Комментарий исходника

```
Gets the current value of a parameter which is being used by the simulation.  This value will reflect runtime changes such as
those made by sequencer, or in PIE through code or blueprint.
```

<a id="sym-376937"></a>

## UNiagaraComponent::HasParameterOverride

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 708 · prototype

```
bool UNiagaraComponent::HasParameterOverride(const FNiagaraVariableBase & InKey) const
```

[Разбор связанной реализации](symbols-0370.md#sym-369883)

<a id="sym-376938"></a>

## UNiagaraComponent::SetParameterOverride

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 709 · prototype

```
void UNiagaraComponent::SetParameterOverride(const FNiagaraVariableBase & InKey,const FNiagaraVariant & InValue)
```

[Разбор связанной реализации](symbols-0370.md#sym-369891)

<a id="sym-376939"></a>

## UNiagaraComponent::RemoveParameterOverride

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 712 · prototype

```
void UNiagaraComponent::RemoveParameterOverride(const FNiagaraVariableBase & InKey)
```

[Разбор связанной реализации](symbols-0370.md#sym-369892)

Комментарий исходника

```
Remove an override for a given parameter if one exists.
```

<a id="sym-376940"></a>

## UNiagaraComponent::UpgradeDeprecatedParameterOverrides

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 714 · prototype

```
void UNiagaraComponent::UpgradeDeprecatedParameterOverrides()
```

[Разбор связанной реализации](symbols-0370.md#sym-369868)

<a id="sym-376941"></a>

## UNiagaraComponent::EnsureOverrideParametersConsistent

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 715 · prototype

```
void UNiagaraComponent::EnsureOverrideParametersConsistent() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369870)

<a id="sym-376942"></a>

## UNiagaraComponent::SetPreviewLODDistance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 720 · prototype

```
void UNiagaraComponent::SetPreviewLODDistance(bool bEnablePreviewLODDistance,float PreviewLODDistance,float PreviewMaxDistance)
```

[Разбор связанной реализации](symbols-0370.md#sym-369907)

<a id="sym-376943"></a>

## UNiagaraComponent::GetPreviewLODDistanceEnabled

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 723 · prototype

```
bool UNiagaraComponent::GetPreviewLODDistanceEnabled() const
```

[Разбор связанной реализации](symbols-0377.md#sym-376990)

<a id="sym-376944"></a>

## UNiagaraComponent::GetPreviewLODDistance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 726 · prototype

```
float UNiagaraComponent::GetPreviewLODDistance() const
```

[Разбор связанной реализации](symbols-0377.md#sym-376991)

<a id="sym-376945"></a>

## UNiagaraComponent::InitForPerformanceBaseline

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 733 · prototype

```
void UNiagaraComponent::InitForPerformanceBaseline()
```

[Разбор связанной реализации](symbols-0370.md#sym-369727)

Комментарий исходника

```
Initializes this component for capturing a performance baseline.
This will do things such as disabling distance culling and setting a LODDistance of 0 to ensure the effect is at it's maximum cost.
```

<a id="sym-376946"></a>

## UNiagaraComponent::SetLODDistance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 735 · prototype

```
void UNiagaraComponent::SetLODDistance(float InLODDistance,float InMaxLODDistance)
```

[Разбор связанной реализации](symbols-0370.md#sym-369728)

<a id="sym-376947"></a>

## UNiagaraComponent::PostLoadNormalizeOverrideNames

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 738 · prototype

```
void UNiagaraComponent::PostLoadNormalizeOverrideNames()
```

[Разбор связанной реализации](symbols-0370.md#sym-369915)

<a id="sym-376948"></a>

## UNiagaraComponent::OnSystemInstanceChanged

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 739 · function

```
FOnSystemInstanceChanged & UNiagaraComponent::OnSystemInstanceChanged()
```

Границы Ctags · строки 739–739

```
739 Возвращает OnSystemInstanceChangedDelegate
```

<a id="sym-376949"></a>

## UNiagaraComponent::OnSynchronizedWithAssetParameters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 741 · function

```
FOnSynchronizedWithAssetParameters & UNiagaraComponent::OnSynchronizedWithAssetParameters()
```

Границы Ctags · строки 741–741

```
741 Возвращает OnSynchronizedWithAssetParametersDelegate
```

<a id="sym-376950"></a>

## UNiagaraComponent::GetOverrideParameters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 744 · function

```
FNiagaraUserRedirectionParameterStore & UNiagaraComponent::GetOverrideParameters()
```

Границы Ctags · строки 744–744

```
744 Возвращает OverrideParameters
```

<a id="sym-376951"></a>

## UNiagaraComponent::GetOverrideParameters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 746 · function

```
const FNiagaraParameterStore & UNiagaraComponent::GetOverrideParameters() const
```

Границы Ctags · строки 746–746

```
746 Возвращает OverrideParameters
```

<a id="sym-376952"></a>

## UNiagaraComponent::IsWorldReadyToRun

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 748 · prototype

```
bool UNiagaraComponent::IsWorldReadyToRun() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369754)

<a id="sym-376953"></a>

## UNiagaraComponent::SetUserParametersToDefaultValues

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 757 · prototype

```
void UNiagaraComponent::SetUserParametersToDefaultValues()
```

[Разбор связанной реализации](symbols-0370.md#sym-369866)

Комментарий исходника

```
Removes all local overrides and replaces them with the values from the source System - note: this also removes the editor overrides from the component as it is used by the pooling mechanism to prevent values leaking between different instances.
```

<a id="sym-376954"></a>

## UNiagaraComponent::IsLocalPlayerEffect

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 760 · prototype

```
bool UNiagaraComponent::IsLocalPlayerEffect() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369867)

Комментарий исходника

```
Is this an effect on or linked to the local player.
```

<a id="sym-376955"></a>

## UNiagaraComponent::SynchronizeWithSourceSystem

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 764 · prototype

```
void UNiagaraComponent::SynchronizeWithSourceSystem()
```

[Разбор связанной реализации](symbols-0370.md#sym-369878)

Комментарий исходника

```
Compare local overrides with the source System. Remove any that have mismatched types or no longer exist on the System.
```

<a id="sym-376956"></a>

## UNiagaraComponent::FixInvalidUserParameterOverrideData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 766 · prototype

```
void UNiagaraComponent::FixInvalidUserParameterOverrideData()
```

[Разбор связанной реализации](symbols-0370.md#sym-369880)

<a id="sym-376957"></a>

## UNiagaraComponent::AssetExposedParametersChanged

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 768 · prototype

```
void UNiagaraComponent::AssetExposedParametersChanged()
```

[Разбор связанной реализации](symbols-0370.md#sym-369882)

<a id="sym-376958"></a>

## UNiagaraComponent::CopyParametersFromAsset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 770 · prototype

```
void UNiagaraComponent::CopyParametersFromAsset(bool bResetExistingOverrideParameters=true)
```

[Разбор связанной реализации](symbols-0370.md#sym-369877)

<a id="sym-376959"></a>

## UNiagaraComponent::CacheAndClearEditorParameterOverrides

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 773 · prototype

```
void UNiagaraComponent::CacheAndClearEditorParameterOverrides()
```

[Разбор связанной реализации](symbols-0370.md#sym-369886)

<a id="sym-376960"></a>

## UNiagaraComponent::CopyCachedEditorParameterOverrides

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 774 · prototype

```
void UNiagaraComponent::CopyCachedEditorParameterOverrides()
```

[Разбор связанной реализации](symbols-0370.md#sym-369888)

<a id="sym-376961"></a>

## UNiagaraComponent::SetOverrideParameterStoreValue

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 776 · prototype

```
void UNiagaraComponent::SetOverrideParameterStoreValue(const FNiagaraVariableBase & InKey,const FNiagaraVariant & InValue)
```

[Разбор связанной реализации](symbols-0370.md#sym-369890)

<a id="sym-376962"></a>

## UNiagaraComponent::ApplyOverridesToParameterStore

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 777 · prototype

```
void UNiagaraComponent::ApplyOverridesToParameterStore()
```

[Разбор связанной реализации](symbols-0370.md#sym-369871)

<a id="sym-376963"></a>

## UNiagaraComponent::FixDataInterfaceOuters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 784 · prototype

```
void UNiagaraComponent::FixDataInterfaceOuters()
```

[Разбор связанной реализации](symbols-0370.md#sym-369872)

Комментарий исходника

```
Ensures that the data interfaces in the template parameter overrides, instance parameter overrides, and in the override parameters
parameter store have this component as their outer and have their archetype cleared.  This is required to hack around issues with
subobject handling on components when they're spawned from templates which can cause invalid cross package references.
```

<a id="sym-376964"></a>

## UNiagaraComponent::FixDataInterfaceObjectFlags

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 786 · prototype

```
void UNiagaraComponent::FixDataInterfaceObjectFlags()
```

[Разбор связанной реализации](symbols-0370.md#sym-369875)

<a id="sym-376965"></a>

## UNiagaraComponent::SetAutoAttachmentParameters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 836 · prototype

```
void UNiagaraComponent::SetAutoAttachmentParameters(USceneComponent * Parent,FName SocketName,EAttachmentRule LocationRule,EAttachmentRule RotationRule,EAttachmentRule ScaleRule)
```

[Разбор связанной реализации](symbols-0370.md#sym-369929)

Комментарий исходника

```
Set AutoAttachParent, AutoAttachSocketName, AutoAttachLocationRule, AutoAttachRotationRule, AutoAttachScaleRule to the specified parameters. Does not change bAutoManageAttachment; that must be set separately.
@param  Parent			Component to attach to.
@param  SocketName		Socket on Parent to attach to.
@param  LocationRule		Option for how we handle our location when we attach to Parent.
@param  RotationRule		Option for how we handle our rotation when we attach to Parent.
@param  ScaleRule		Option for how we handle our scale when we attach to Parent.
@see bAutoManageAttachment, AutoAttachParent, AutoAttachSocketName, AutoAttachLocationRule, AutoAttachRotationRule, AutoAttachScaleRule
```

<a id="sym-376966"></a>

## UNiagaraComponent::SetUseAutoManageAttachment

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 838 · function

```
void UNiagaraComponent::SetUseAutoManageAttachment(bool bAutoManage)
```

Выполняет присваивание bAutoManageAttachment из bAutoManage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 838–838

```
838 Записывает в bAutoManageAttachment значение bAutoManage
```

<a id="sym-376967"></a>

## UNiagaraComponent::SetSimCache

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 860 · prototype

```
void UNiagaraComponent::SetSimCache(UNiagaraSimCache * SimCache,bool bResetSystem=false)
```

[Разбор связанной реализации](symbols-0370.md#sym-369908)

Комментарий исходника

```
Sets the simulation cache to use for the component.
A null SimCache parameter will clear the active simulation cache.
When clearing a simulation cache that has been running you may wish to reset or continue, this option is only
valid when using a full simulation cache.  A renderer only cache will always reset as we can not continue the
simulation due to missing simulation data.
```

<a id="sym-376968"></a>

## UNiagaraComponent::GetSimCache

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 866 · prototype

```
UNiagaraSimCache * UNiagaraComponent::GetSimCache() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369909)

Комментарий исходника

```
Get the active simulation cache, will return null if we do not have an active one.
```

<a id="sym-376969"></a>

## UNiagaraComponent::ClearSimCache

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 875 · function

```
void UNiagaraComponent::ClearSimCache(bool bResetSystem=false)
```

Передаёт управление SetSimCache с аргументами nullptr, bResetSystem. Сам вызов записан как отдельная инструкция.

AST · строки 875–875

```
875 Вызывает SetSimCache(nullptr, bResetSystem)
```

<a id="sym-376970"></a>

## UNiagaraComponent::CreateSceneComponentUtils

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 880 · prototype

```
INiagaraSceneComponentUtils * UNiagaraComponent::CreateSceneComponentUtils()
```

[Разбор связанной реализации](symbols-0370.md#sym-369910)

Комментарий исходника

```
DO NOT USE THIS IN EXTERNAL CODE as it is subject to change
Methods to handle interop between Actor/Entity/Desc
```

<a id="sym-376971"></a>

## UNiagaraComponent::SetCreateSceneComponentUtilsFunction

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 882 · function

```
void UNiagaraComponent::SetCreateSceneComponentUtilsFunction(TFunction<INiagaraSceneComponentUtils * ()> Function)
```

Выполняет присваивание CreateSceneComponentUtilsFunction из Function. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 882–882

```
882 Записывает в CreateSceneComponentUtilsFunction значение Function
```

<a id="sym-376972"></a>

## UNiagaraComponent::SetAllowScalability

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 887 · prototype

```
void UNiagaraComponent::SetAllowScalability(bool bAllow)
```

[Разбор связанной реализации](symbols-0370.md#sym-369911)

Комментарий исходника

```
Set whether this component is allowed to perform scalability checks and potentially be culled etc. Occasionally it is useful to disable this for specific components. E.g. Effects on the local player.
```

<a id="sym-376973"></a>

## UNiagaraComponent::GetAllowScalability

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 890 · prototype

```
bool UNiagaraComponent::GetAllowScalability() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369912)

<a id="sym-376974"></a>

## UNiagaraComponent::SetForceLocalPlayerEffect

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 893 · prototype

```
void UNiagaraComponent::SetForceLocalPlayerEffect(bool bIsPlayerEffect)
```

[Разбор связанной реализации](symbols-0370.md#sym-369913)

<a id="sym-376975"></a>

## UNiagaraComponent::GetForceLocalPlayerEffect

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 896 · prototype

```
bool UNiagaraComponent::GetForceLocalPlayerEffect() const
```

[Разбор связанной реализации](symbols-0370.md#sym-369914)

<a id="sym-376976"></a>

## UNiagaraComponent::IsRegisteredWithScalabilityManager

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 898 · function

```
bool UNiagaraComponent::IsRegisteredWithScalabilityManager() const
```

Результат определяет оператор != для левого операнда ScalabilityManagerHandle и правого операнда INDEX_NONE.

AST · строки 898–898

```
898 Возвращает ScalabilityManagerHandle != INDEX_NONE
```

<a id="sym-376977"></a>

## UNiagaraComponent::GetScalabilityManagerHandle

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 899 · function

```
int32 UNiagaraComponent::GetScalabilityManagerHandle() const
```

AST · строки 899–899

```
899 Возвращает ScalabilityManagerHandle
```

<a id="sym-376978"></a>

## UNiagaraComponent::BeginUpdateContextReset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 901 · function

```
void UNiagaraComponent::BeginUpdateContextReset()
```

Выполняет присваивание bDuringUpdateContextReset из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 901–901

```
901 Записывает в bDuringUpdateContextReset значение true
```

<a id="sym-376979"></a>

## UNiagaraComponent::EndUpdateContextReset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 902 · function

```
void UNiagaraComponent::EndUpdateContextReset()
```

Выполняет присваивание bDuringUpdateContextReset из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 902–902

```
902 Записывает в bDuringUpdateContextReset значение false
```

<a id="sym-376980"></a>

## UNiagaraComponent::IsUsingCullProxy

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 909 · function

```
bool UNiagaraComponent::IsUsingCullProxy() const
```

Результат определяет оператор != для левого операнда CullProxy и правого операнда nullptr.

AST · строки 909–909

```
909 Возвращает CullProxy != nullptr
```

<a id="sym-376981"></a>

## UNiagaraComponent::ResolveOwnerAllowsScalability

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 911 · prototype

```
bool UNiagaraComponent::ResolveOwnerAllowsScalability(bool bRegister=true)
```

[Разбор связанной реализации](symbols-0370.md#sym-369804)

<a id="sym-376982"></a>

## UNiagaraComponent::CancelAutoAttachment

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 952 · prototype

```
void UNiagaraComponent::CancelAutoAttachment(bool bDetachFromParent)
```

[Разбор связанной реализации](symbols-0370.md#sym-369930)

Комментарий исходника

```
Restore relative transform from auto attachment and optionally detach from parent (regardless of whether it was an auto attachment).
```

<a id="sym-376983"></a>

## UNiagaraComponent::FEmitterOverrideInfo::FEmitterOverrideInfo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 971 · function

```
UNiagaraComponent::FEmitterOverrideInfo::FEmitterOverrideInfo(FName InEmitterName)
```

AST · строки 971–971

```
971 Инициализирует — : EmitterName(InEmitterName)
971 Пустое тело функции.
```

<a id="sym-376984"></a>

## UNiagaraComponent::FindEmitterOverrideInfo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 978 · prototype

```
const FEmitterOverrideInfo * UNiagaraComponent::FindEmitterOverrideInfo(FName EmitterName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-376985"></a>

## UNiagaraComponent::FindEmitterOverrideInfo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 979 · prototype

```
FEmitterOverrideInfo * UNiagaraComponent::FindEmitterOverrideInfo(FName EmitterName)
```

[Разбор связанной реализации](symbols-0370.md#sym-369786)

<a id="sym-376986"></a>

## UNiagaraComponent::FindOrAddEmitterOverrideInfo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 980 · prototype

```
FEmitterOverrideInfo & UNiagaraComponent::FindOrAddEmitterOverrideInfo(FName EmitterName)
```

[Разбор связанной реализации](symbols-0370.md#sym-369787)

<a id="sym-376987"></a>

## UNiagaraComponent::CreateCullProxy

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 995 · prototype

```
void UNiagaraComponent::CreateCullProxy(bool bForce=false)
```

[Разбор связанной реализации](symbols-0370.md#sym-369788)

<a id="sym-376988"></a>

## UNiagaraComponent::DestroyCullProxy

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 996 · prototype

```
void UNiagaraComponent::DestroyCullProxy()
```

[Разбор связанной реализации](symbols-0370.md#sym-369789)

<a id="sym-376989"></a>

## UNiagaraComponent::GetPerfStatsContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 999 · prototype

```
FParticlePerfStatsContext UNiagaraComponent::GetPerfStatsContext()
```

[Разбор связанной реализации](symbols-0370.md#sym-369790)

<a id="sym-376990"></a>

## UNiagaraComponent::GetPreviewLODDistanceEnabled

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 1002 · function

```
bool UNiagaraComponent::GetPreviewLODDistanceEnabled() const
```

AST · строки 1002–1002

```
1002 Возвращает bEnablePreviewLODDistance
```

<a id="sym-376991"></a>

## UNiagaraComponent::GetPreviewLODDistance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponent.h, строка 1003 · function

```
float UNiagaraComponent::GetPreviewLODDistance() const
```

Выбирает возвращаемое выражение по условию bEnablePreviewLODDistance. При истинном условии вычисляется PreviewLODDistance, при ложном — 0.0f.

AST · строки 1003–1003

```
1003 Возвращает bEnablePreviewLODDistance ? PreviewLODDistance : 0.0f
```

<a id="sym-376992"></a>

## FNCPoolElement::FNCPoolElement

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentPool.h, строка 23 · function

```
FNCPoolElement::FNCPoolElement()
```

AST · строки 23–27

```
24 Инициализирует — : Component(nullptr), LastUsedTime(0.0f)
25 Пустое тело функции.
```

<a id="sym-376993"></a>

## FNCPoolElement::FNCPoolElement

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentPool.h, строка 28 · function

```
FNCPoolElement::FNCPoolElement(UNiagaraComponent * InNC,double InLastUsedTime)
```

AST · строки 28–32

```
29 Инициализирует — : Component(InNC), LastUsedTime(InLastUsedTime)
30 Пустое тело функции.
```

<a id="sym-376994"></a>

## FNCPool::Cleanup

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentPool.h, строка 48 · prototype

```
void FNCPool::Cleanup()
```

[Разбор связанной реализации](symbols-0370.md#sym-369939)

<a id="sym-376995"></a>

## FNCPool::Acquire

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentPool.h, строка 51 · prototype

```
UNiagaraComponent * FNCPool::Acquire(UWorld * World,UNiagaraSystem * Template,ENCPoolMethod PoolingMethod,bool bForceNew=false)
```

[Разбор связанной реализации](symbols-0370.md#sym-369940)

Комментарий исходника

```
Gets a component from the pool ready for use.
```

<a id="sym-376996"></a>

## FNCPool::Reclaim

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentPool.h, строка 54 · prototype

```
void FNCPool::Reclaim(UNiagaraComponent * NC,const double CurrentTimeSeconds)
```

[Разбор связанной реализации](symbols-0370.md#sym-369941)

Комментарий исходника

```
Returns a component to the pool.
```

<a id="sym-376997"></a>

## FNCPool::RemoveComponent

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentPool.h, строка 57 · prototype

```
bool FNCPool::RemoveComponent(UNiagaraComponent * Component)
```

[Разбор связанной реализации](symbols-0370.md#sym-369942)

Комментарий исходника

```
Forces us to remove a component, returns true if the component exists inside the pool.
```

<a id="sym-376998"></a>

## FNCPool::KillUnusedComponents

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentPool.h, строка 60 · prototype

```
void FNCPool::KillUnusedComponents(double KillTime,UNiagaraSystem * Template)
```

[Разбор связанной реализации](symbols-0370.md#sym-369943)

Комментарий исходника

```
Kills any components that have not been used since the passed KillTime.
```

<a id="sym-376999"></a>

## FNCPool::NumComponents

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentPool.h, строка 62 · function

```
int32 FNCPool::NumComponents()
```

Возвращает результат FreeElements.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает FreeElements.Num()
```

<a id="sym-377000"></a>

## UNiagaraComponentPool::Enabled

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraComponentPool.h, строка 76 · prototype

```
bool UNiagaraComponentPool::Enabled()
```

[Разбор связанной реализации](symbols-0370.md#sym-369944)

