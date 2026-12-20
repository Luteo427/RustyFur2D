# Записи 1166001–1167000

[По модулям](README.md) · [Предыдущий том](symbols-1166.md) · [Следующий том](symbols-1168.md)

<a id="sym-1166001"></a>

## RBFDistanceMetric::ArcLength

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFInterpolator.h, строка 68 · function

```
double RBFDistanceMetric::ArcLength(const FQuat & A,const FQuat & B)
```

AST · строки 68–71

```
70 Возвращает A.GetNormalized().AngularDistance(B.GetNormalized())
```

<a id="sym-1166002"></a>

## RBFDistanceMetric::SwingAngle

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFInterpolator.h, строка 76 · function

```
double RBFDistanceMetric::SwingAngle(const FQuat & A,const FQuat & B,const FVector & TwistAxis)
```

AST · строки 76–82

```
78 Объявляет — FQuat ASwing, BSwing, DummyTwist;
79 Вызывает A.ToSwingTwist(TwistAxis, ASwing, DummyTwist)
80 Вызывает B.ToSwingTwist(TwistAxis, BSwing, DummyTwist)
81 Возвращает ASwing.AngularDistance(BSwing)
```

<a id="sym-1166003"></a>

## RBFDistanceMetric::TwistAngle

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFInterpolator.h, строка 87 · function

```
double RBFDistanceMetric::TwistAngle(const FQuat & A,const FQuat & B,const FVector & TwistAxis)
```

AST · строки 87–90

```
89 Возвращает FMath::Abs(A.GetTwistAngle(TwistAxis) - B.GetTwistAngle(TwistAxis))
```

<a id="sym-1166004"></a>

## RBFKernel::Linear

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFInterpolator.h, строка 101 · function

```
float RBFKernel::Linear(float Value,float Sigma)
```

AST · строки 101–104

```
103 Возвращает (Sigma - FMath::Clamp(Value, 0.0f, Sigma)) / Sigma
```

<a id="sym-1166005"></a>

## RBFKernel::Gaussian

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFInterpolator.h, строка 107 · function

```
float RBFKernel::Gaussian(float Value,float Sigma)
```

AST · строки 107–110

```
109 Возвращает FMath::Exp(-Value * FMath::Square(1.0f / Sigma))
```

<a id="sym-1166006"></a>

## RBFKernel::Exponential

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFInterpolator.h, строка 113 · function

```
float RBFKernel::Exponential(float Value,float Sigma)
```

Возвращает результат FMath::Exp с аргументами -2.0f * Value / Sigma. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает FMath::Exp(-2.0f * Value / Sigma)
```

<a id="sym-1166007"></a>

## RBFKernel::Cubic

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFInterpolator.h, строка 120 · function

```
float RBFKernel::Cubic(float Value,float Sigma)
```

AST · строки 120–124

```
122 Обновляет Value операцией /= с Sigma
123 Возвращает FMath::Max(1.f - (Value * Value * Value), 0.f)
```

<a id="sym-1166008"></a>

## RBFKernel::Quintic

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFInterpolator.h, строка 128 · function

```
float RBFKernel::Quintic(float Value,float Sigma)
```

AST · строки 128–132

```
130 Обновляет Value операцией /= с Sigma
131 Возвращает FMath::Max(1.f - FMath::Pow(Value, 5.0f), 0.f)
```

<a id="sym-1166009"></a>

## FRBFInterpolatorBase::SetUpperKernel

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFInterpolator.h, строка 141 · prototype

```
bool FRBFInterpolatorBase::SetUpperKernel(const TArrayView<float> & UpperKernel,int32 Size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1166010"></a>

## TRBFInterpolator::TRBFInterpolator

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFInterpolator.h, строка 157 · prototype

```
TRBFInterpolator::TRBFInterpolator()
```

Явное объявление · строки 157–157

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1166011"></a>

## TRBFInterpolator::TRBFInterpolator

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFInterpolator.h, строка 163 · function

```
TRBFInterpolator::TRBFInterpolator(const TArrayView<T> & InNodes,WeightFuncT InWeightFunc)
```

AST · строки 163–170

```
166 Инициализирует — : Nodes(InNodes) , WeightFunc(InWeightFunc)
169 Вызывает MakeUpperKernel()
```

<a id="sym-1166012"></a>

## TRBFInterpolator::TRBFInterpolator

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFInterpolator.h, строка 172 · prototype

```
TRBFInterpolator::TRBFInterpolator(const TRBFInterpolator<T> &)
```

Явное объявление · строки 172–172

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1166013"></a>

## TRBFInterpolator::TRBFInterpolator

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFInterpolator.h, строка 173 · prototype

```
TRBFInterpolator::TRBFInterpolator(TRBFInterpolator<T> &&)
```

Явное объявление · строки 173–173

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1166014"></a>

## TRBFInterpolator::operator =

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFInterpolator.h, строка 174 · prototype

```
TRBFInterpolator<T> & TRBFInterpolator::operator =(const TRBFInterpolator<T> &)
```

Явное объявление · строки 174–174

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1166015"></a>

## TRBFInterpolator::operator =

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFInterpolator.h, строка 175 · prototype

```
TRBFInterpolator<T> & TRBFInterpolator::operator =(TRBFInterpolator<T> &&)
```

Явное объявление · строки 175–175

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1166016"></a>

## TRBFInterpolator::Interpolate

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFInterpolator.h, строка 181 · function

```
void TRBFInterpolator::Interpolate(TArray<float,InAllocator> & OutWeights,const U & Value,bool bClip=true,bool bNormalize=false) const
```

AST · строки 181–271

```
187 Объявляет — int NumNodes = Nodes.Num();
189 Если (!bIsValid)
191   Вызывает OutWeights.Init(0.0f, NumNodes)
192   Завершает вызов без значения
195 Если (NumNodes > 1)
197   Объявляет — TArray<float, TMemStackAllocator<> > ValueWeights;
198   Вызывает ValueWeights.SetNum(Nodes.Num())
200   Цикл — for (int32 i = 0; i < NumNodes; i++)
202     Записывает в ValueWeights[i] значение WeightFunc(Value, Nodes[i])
205   Вызывает OutWeights.Reset(NumNodes)
206   Цикл — for (int32 i = 0; i < NumNodes; i++)
208     Объявляет — const float* C = &Coeffs[i * NumNodes];
209     Объявляет — float W = 0.0f;
211     Цикл — for (int32 j = 0; j < NumNodes; j++)
213       Обновляет W операцией += с C[j] * ValueWeights[j]
216     Вызывает OutWeights.Add(W)
220   Если (bNormalize)
226     Если (bClip)
228       Объявляет — float MaxNegative = 0.0f;
229       Цикл — for (int32 i = 0; i < NumNodes; i++)
231         Если (OutWeights[i] < MaxNegative)
232           Записывает в MaxNegative значение OutWeights[i]
234       Цикл — for (int32 i = 0; i < NumNodes; i++)
236         Обновляет OutWeights[i] операцией -= с MaxNegative
240     Объявляет — float TotalWeight = 0.0f;
241     Цикл — for (int32 i = 0; i < NumNodes; i++)
243       Обновляет TotalWeight операцией += с OutWeights[i]
245     Цикл — for (int32 i = 0; i < NumNodes; i++)
249       Записывает в OutWeights[i] значение FMath::Clamp(OutWeights[i] / TotalWeight, 0.0f, 1.0f)
252   Иначе
252     Если (bClip)
256       Цикл — for (int32 i = 0; i < NumNodes; i++)
258         Записывает в OutWeights[i] значение FMath::Clamp(OutWeights[i], 0.0f, 1.0f)
262 Иначе
262   Если (NumNodes == 1)
264     Вызывает OutWeights.Reset(1)
265     Вызывает OutWeights.Add(1)
267   Иначе
269     Вызывает OutWeights.Reset(0)
```

<a id="sym-1166017"></a>

## TRBFInterpolator::GetIdenticalNodePairs

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFInterpolator.h, строка 277 · function

```
bool TRBFInterpolator::GetIdenticalNodePairs(const TArrayView<T> & InNodes,WeightFuncT InWeightFunc,TArray<TTuple<int,int>> & OutInvalidPairs)
```

AST · строки 277–310

```
283 Объявляет — int NumNodes = InNodes.Num();
284 Если (NumNodes < 2)
286   Возвращает false
292 Объявляет — float IdentityWeight = InWeightFunc(InNodes[0], InNodes[0]);
294 Вызывает OutInvalidPairs.Empty()
295 Цикл — for (int32 i = 0; i < (NumNodes - 1); i++)
297   Цикл — for (int32 j = i + 1; j < NumNodes; j++)
299     Объявляет — float Weight = InWeightFunc(InNodes[i], InNodes[j]);
303     Если (FMath::IsNearlyEqualByULP(Weight, IdentityWeight, 32))
305       Вызывает OutInvalidPairs.Add(MakeTuple(i, j))
309 Возвращает OutInvalidPairs.Num() != 0
```

<a id="sym-1166018"></a>

## TRBFInterpolator::MakeUpperKernel

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFInterpolator.h, строка 313 · function

```
void TRBFInterpolator::MakeUpperKernel()
```

AST · строки 313–340

```
317 Объявляет — int32 NumNodes = Nodes.Num();
318 Если (NumNodes < 2)
320   Записывает в bIsValid значение true
321   Завершает вызов без значения
325 Объявляет — TArray<float, TMemStackAllocator<> > UpperKernel;
326 Вызывает UpperKernel.Reserve(NumNodes * (NumNodes - 1) / 2)
330 Цикл — for (int32 i = 0; i < NumNodes; i++)
333   Цикл — for (int32 j = i; j < NumNodes; j++) //-V791
335     Вызывает UpperKernel.Add(WeightFunc(Nodes[i], Nodes[j]))
339 Записывает в bIsValid значение SetUpperKernel(UpperKernel, NumNodes)
```

<a id="sym-1166019"></a>

## FRBFEntry::AsRotator

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFSolver.h, строка 120 · prototype

```
FRotator FRBFEntry::AsRotator(int32 Index) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164941)

Комментарий исходника

```
Return a target as an rotator, assuming Values is a sequence of Euler entries. Index is which Euler to convert.
```

<a id="sym-1166020"></a>

## FRBFEntry::AsQuat

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFSolver.h, строка 123 · prototype

```
FQuat FRBFEntry::AsQuat(int32 Index) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164942)

Комментарий исходника

```
Return a target as a quaternion, assuming Values is a sequence of Euler entries. Index is which Euler to convert.
```

<a id="sym-1166021"></a>

## FRBFEntry::AsVector

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFSolver.h, строка 125 · prototype

```
FVector FRBFEntry::AsVector(int32 Index) const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164943)

<a id="sym-1166022"></a>

## FRBFEntry::AddFromRotator

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFSolver.h, строка 129 · prototype

```
void FRBFEntry::AddFromRotator(const FRotator & InRot)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164944)

Комментарий исходника

```
Set this entry to 3 floats from supplied rotator
```

<a id="sym-1166023"></a>

## FRBFEntry::AddFromVector

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFSolver.h, строка 131 · prototype

```
void FRBFEntry::AddFromVector(const FVector & InVector)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164945)

Комментарий исходника

```
Set this entry to 3 floats from supplied vector
```

<a id="sym-1166024"></a>

## FRBFEntry::GetDimensions

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFSolver.h, строка 134 · function

```
int32 FRBFEntry::GetDimensions() const
```

Возвращает результат Values.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает Values.Num()
```

<a id="sym-1166025"></a>

## FRBFTarget::FRBFTarget

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFSolver.h, строка 171 · function

```
FRBFTarget::FRBFTarget()
```

AST · строки 171–176

```
172 Инициализирует — : ScaleFactor(1.f) , bApplyCustomCurve(false) , DistanceMethod(ERBFDistanceMethod::DefaultMethod) , FunctionType(ERBFFunctionType::DefaultFunction)
176 Пустое тело функции.
```

<a id="sym-1166026"></a>

## FRBFOutputWeight::FRBFOutputWeight

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFSolver.h, строка 187 · function

```
FRBFOutputWeight::FRBFOutputWeight(int32 InTargetIndex,float InTargetWeight)
```

AST · строки 187–190

```
188 Инициализирует — : TargetIndex(InTargetIndex) , TargetWeight(InTargetWeight)
190 Пустое тело функции.
```

<a id="sym-1166027"></a>

## FRBFOutputWeight::FRBFOutputWeight

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFSolver.h, строка 192 · function

```
FRBFOutputWeight::FRBFOutputWeight()
```

AST · строки 192–195

```
193 Инициализирует — : TargetIndex(0) , TargetWeight(0.f)
195 Пустое тело функции.
```

<a id="sym-1166028"></a>

## FRBFParams::FRBFParams

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFSolver.h, строка 255 · prototype

```
FRBFParams::FRBFParams()
```

[Разбор связанной реализации](symbols-1165.md#sym-1164946)

<a id="sym-1166029"></a>

## FRBFParams::GetTwistAxisVector

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFSolver.h, строка 258 · prototype

```
FVector FRBFParams::GetTwistAxisVector() const
```

[Разбор связанной реализации](symbols-1165.md#sym-1164947)

Комментарий исходника

```
Util for returning unit direction vector for swing axis
```

<a id="sym-1166030"></a>

## FRBFSolver::ValidateTargets

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFSolver.h, строка 268 · prototype

```
bool FRBFSolver::ValidateTargets(const FRBFParams & Params,const TArray<FRBFTarget> & Targets,TArray<int> & InvalidTargets)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164955)

Комментарий исходника

```
Given a list of targets, verify which ones are valid for solving the RBF setup. This is mostly about removing identical targets
which invalidates the interpolative solver. Returns true if all targets are valid.
```

<a id="sym-1166031"></a>

## FRBFSolver::InitSolver

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFSolver.h, строка 271 · prototype

```
TSharedPtr<const FRBFSolverData> FRBFSolver::InitSolver(const FRBFParams & Params,const TArray<FRBFTarget> & Targets)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164957)

Комментарий исходника

```
Given a set of targets and new input entry, give list of activated targets with weights
```

<a id="sym-1166032"></a>

## FRBFSolver::IsSolverDataValid

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFSolver.h, строка 273 · prototype

```
bool FRBFSolver::IsSolverDataValid(const FRBFSolverData & SolverData,const FRBFParams & Params,const TArray<FRBFTarget> & Targets)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164958)

<a id="sym-1166033"></a>

## FRBFSolver::Solve

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFSolver.h, строка 276 · prototype

```
void FRBFSolver::Solve(const FRBFSolverData & SolverData,const FRBFParams & Params,const TArray<FRBFTarget> & Targets,const FRBFEntry & Input,TArray<FRBFOutputWeight> & OutputWeights)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164959)

Комментарий исходника

```
Given a set of targets and new input entry, give list of activated targets with weights
```

<a id="sym-1166034"></a>

## FRBFSolver::FindTargetNeighbourDistances

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFSolver.h, строка 279 · prototype

```
bool FRBFSolver::FindTargetNeighbourDistances(const FRBFParams & Params,const TArray<FRBFTarget> & Targets,TArray<float> & NeighbourDists)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164960)

Комментарий исходника

```
Util to find distance to nearest neighbour target for each target
```

<a id="sym-1166035"></a>

## FRBFSolver::FindDistanceBetweenEntries

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFSolver.h, строка 282 · prototype

```
float FRBFSolver::FindDistanceBetweenEntries(const FRBFEntry & A,const FRBFEntry & B,const FRBFParams & Params,ERBFDistanceMethod OverrideMethod=ERBFDistanceMethod::DefaultMethod)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164949)

Комментарий исходника

```
Util to find distance between two entries, using provided params
```

<a id="sym-1166036"></a>

## FRBFSolver::GetRadiusForTarget

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFSolver.h, строка 285 · prototype

```
float FRBFSolver::GetRadiusForTarget(const FRBFTarget & Target,const FRBFParams & Params)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164961)

Комментарий исходника

```
Returns the radius for a given target
```

<a id="sym-1166037"></a>

## FRBFSolver::GetOptimalRadiusForTargets

Source/Runtime/AnimGraphRuntime/Public/RBF/RBFSolver.h, строка 288 · prototype

```
float FRBFSolver::GetOptimalRadiusForTargets(const FRBFParams & Params,const TArray<FRBFTarget> & Targets)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164962)

Комментарий исходника

```
Compute the optimal radius for the given targets. Returns the radius
```

<a id="sym-1166038"></a>

## USequenceEvaluatorLibrary::ConvertToSequenceEvaluator

Source/Runtime/AnimGraphRuntime/Public/SequenceEvaluatorLibrary.h, строка 32 · prototype

```
FSequenceEvaluatorReference USequenceEvaluatorLibrary::ConvertToSequenceEvaluator(const FAnimNodeReference & Node,EAnimNodeReferenceConversionResult & Result)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164964)

Комментарий исходника

```
Get a sequence evaluator context from an anim node context
```

<a id="sym-1166039"></a>

## USequenceEvaluatorLibrary::ConvertToSequenceEvaluatorPure

Source/Runtime/AnimGraphRuntime/Public/SequenceEvaluatorLibrary.h, строка 36 · function

```
void USequenceEvaluatorLibrary::ConvertToSequenceEvaluatorPure(const FAnimNodeReference & Node,FSequenceEvaluatorReference & SequenceEvaluator,bool & Result)
```

AST · строки 36–41

```
38 Объявляет — EAnimNodeReferenceConversionResult ConversionResult;
39 Записывает в SequenceEvaluator значение ConvertToSequenceEvaluator(Node, ConversionResult)
40 Записывает в Result значение (ConversionResult == EAnimNodeReferenceConversionResult::Succeeded)
```

<a id="sym-1166040"></a>

## USequenceEvaluatorLibrary::SetExplicitTime

Source/Runtime/AnimGraphRuntime/Public/SequenceEvaluatorLibrary.h, строка 45 · prototype

```
FSequenceEvaluatorReference USequenceEvaluatorLibrary::SetExplicitTime(const FSequenceEvaluatorReference & SequenceEvaluator,float Time)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164965)

Комментарий исходника

```
Set the current accumulated time of the sequence evaluator
```

<a id="sym-1166041"></a>

## USequenceEvaluatorLibrary::SetExplicitFrame

Source/Runtime/AnimGraphRuntime/Public/SequenceEvaluatorLibrary.h, строка 49 · prototype

```
FSequenceEvaluatorReference USequenceEvaluatorLibrary::SetExplicitFrame(const FSequenceEvaluatorReference & SequenceEvaluator,int32 Frame)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164967)

Комментарий исходника

```
Set the current accumulated time, using a frame number, of the sequence evaluator
```

<a id="sym-1166042"></a>

## USequenceEvaluatorLibrary::AdvanceTime

Source/Runtime/AnimGraphRuntime/Public/SequenceEvaluatorLibrary.h, строка 53 · prototype

```
FSequenceEvaluatorReference USequenceEvaluatorLibrary::AdvanceTime(const FAnimUpdateContext & UpdateContext,const FSequenceEvaluatorReference & SequenceEvaluator,float PlayRate=1.0f)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164969)

Комментарий исходника

```
Advance the current accumulated time of the sequence evaluator
```

<a id="sym-1166043"></a>

## USequenceEvaluatorLibrary::SetSequence

Source/Runtime/AnimGraphRuntime/Public/SequenceEvaluatorLibrary.h, строка 57 · prototype

```
FSequenceEvaluatorReference USequenceEvaluatorLibrary::SetSequence(const FSequenceEvaluatorReference & SequenceEvaluator,UAnimSequenceBase * Sequence)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164971)

Комментарий исходника

```
Set the current sequence of the sequence evaluator
```

<a id="sym-1166044"></a>

## USequenceEvaluatorLibrary::SetSequenceWithInertialBlending

Source/Runtime/AnimGraphRuntime/Public/SequenceEvaluatorLibrary.h, строка 61 · prototype

```
FSequenceEvaluatorReference USequenceEvaluatorLibrary::SetSequenceWithInertialBlending(const FAnimUpdateContext & UpdateContext,const FSequenceEvaluatorReference & SequenceEvaluator,UAnimSequenceBase * Sequence,float BlendTime=0.2f)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164973)

Комментарий исходника

```
Set the current sequence of the sequence evaluator with an inertial blend time
```

<a id="sym-1166045"></a>

## USequenceEvaluatorLibrary::GetAccumulatedTime

Source/Runtime/AnimGraphRuntime/Public/SequenceEvaluatorLibrary.h, строка 65 · prototype

```
float USequenceEvaluatorLibrary::GetAccumulatedTime(const FSequenceEvaluatorReference & SequenceEvaluator)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164975)

Комментарий исходника

```
Gets the current accumulated time of the sequence evaluator
```

<a id="sym-1166046"></a>

## USequenceEvaluatorLibrary::GetSequence

Source/Runtime/AnimGraphRuntime/Public/SequenceEvaluatorLibrary.h, строка 69 · prototype

```
UAnimSequenceBase * USequenceEvaluatorLibrary::GetSequence(const FSequenceEvaluatorReference & SequenceEvaluator)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164977)

Комментарий исходника

```
Gets the current sequence of the sequence evaluator
```

<a id="sym-1166047"></a>

## USequencePlayerLibrary::ConvertToSequencePlayer

Source/Runtime/AnimGraphRuntime/Public/SequencePlayerLibrary.h, строка 32 · prototype

```
FSequencePlayerReference USequencePlayerLibrary::ConvertToSequencePlayer(const FAnimNodeReference & Node,EAnimNodeReferenceConversionResult & Result)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164980)

Комментарий исходника

```
Get a sequence player context from an anim node context
```

<a id="sym-1166048"></a>

## USequencePlayerLibrary::ConvertToSequencePlayerPure

Source/Runtime/AnimGraphRuntime/Public/SequencePlayerLibrary.h, строка 36 · function

```
void USequencePlayerLibrary::ConvertToSequencePlayerPure(const FAnimNodeReference & Node,FSequencePlayerReference & SequencePlayer,bool & Result)
```

AST · строки 36–41

```
38 Объявляет — EAnimNodeReferenceConversionResult ConversionResult;
39 Записывает в SequencePlayer значение ConvertToSequencePlayer(Node, ConversionResult)
40 Записывает в Result значение (ConversionResult == EAnimNodeReferenceConversionResult::Succeeded)
```

<a id="sym-1166049"></a>

## USequencePlayerLibrary::SetAccumulatedTime

Source/Runtime/AnimGraphRuntime/Public/SequencePlayerLibrary.h, строка 45 · prototype

```
FSequencePlayerReference USequencePlayerLibrary::SetAccumulatedTime(const FSequencePlayerReference & SequencePlayer,float Time)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164981)

Комментарий исходника

```
Set the current accumulated time of the sequence player
```

<a id="sym-1166050"></a>

## USequencePlayerLibrary::SetStartPosition

Source/Runtime/AnimGraphRuntime/Public/SequencePlayerLibrary.h, строка 53 · prototype

```
FSequencePlayerReference USequencePlayerLibrary::SetStartPosition(const FSequencePlayerReference & SequencePlayer,float StartPosition)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164983)

Комментарий исходника

```
Set the start position of the sequence player. 
If this is called from On Become Relevant or On Initial Update then it should be accompanied by a call to
SetAccumulatedTime to achieve the desired effect of resetting the play time of a sequence player.
```

<a id="sym-1166051"></a>

## USequencePlayerLibrary::SetPlayRate

Source/Runtime/AnimGraphRuntime/Public/SequencePlayerLibrary.h, строка 57 · prototype

```
FSequencePlayerReference USequencePlayerLibrary::SetPlayRate(const FSequencePlayerReference & SequencePlayer,float PlayRate)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164985)

Комментарий исходника

```
Set the play rate of the sequence player
```

<a id="sym-1166052"></a>

## USequencePlayerLibrary::SetSequence

Source/Runtime/AnimGraphRuntime/Public/SequencePlayerLibrary.h, строка 61 · prototype

```
FSequencePlayerReference USequencePlayerLibrary::SetSequence(const FSequencePlayerReference & SequencePlayer,UAnimSequenceBase * Sequence)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164987)

Комментарий исходника

```
Set the current sequence of the sequence player
```

<a id="sym-1166053"></a>

## USequencePlayerLibrary::SetSequenceWithInertialBlending

Source/Runtime/AnimGraphRuntime/Public/SequencePlayerLibrary.h, строка 65 · prototype

```
FSequencePlayerReference USequencePlayerLibrary::SetSequenceWithInertialBlending(const FAnimUpdateContext & UpdateContext,const FSequencePlayerReference & SequencePlayer,UAnimSequenceBase * Sequence,float BlendTime=0.2f)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164989)

Комментарий исходника

```
Set the current sequence of the sequence player with an inertial blend time
```

<a id="sym-1166054"></a>

## USequencePlayerLibrary::GetSequence

Source/Runtime/AnimGraphRuntime/Public/SequencePlayerLibrary.h, строка 69 · prototype

```
FSequencePlayerReference USequencePlayerLibrary::GetSequence(const FSequencePlayerReference & SequencePlayer,UAnimSequenceBase * & SequenceBase)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164991)

Комментарий исходника

```
Get the current sequence of the sequence player - DEPRECATED, please use pure version
```

<a id="sym-1166055"></a>

## USequencePlayerLibrary::GetSequencePure

Source/Runtime/AnimGraphRuntime/Public/SequencePlayerLibrary.h, строка 73 · prototype

```
UAnimSequenceBase * USequencePlayerLibrary::GetSequencePure(const FSequencePlayerReference & SequencePlayer)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164993)

Комментарий исходника

```
Get the current sequence of the sequence player
```

<a id="sym-1166056"></a>

## USequencePlayerLibrary::GetAccumulatedTime

Source/Runtime/AnimGraphRuntime/Public/SequencePlayerLibrary.h, строка 77 · prototype

```
float USequencePlayerLibrary::GetAccumulatedTime(const FSequencePlayerReference & SequencePlayer)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164995)

Комментарий исходника

```
Gets the current accumulated time of the sequence player
```

<a id="sym-1166057"></a>

## USequencePlayerLibrary::GetStartPosition

Source/Runtime/AnimGraphRuntime/Public/SequencePlayerLibrary.h, строка 81 · prototype

```
float USequencePlayerLibrary::GetStartPosition(const FSequencePlayerReference & SequencePlayer)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164997)

Комментарий исходника

```
Get the start position of the sequence player
```

<a id="sym-1166058"></a>

## USequencePlayerLibrary::GetPlayRate

Source/Runtime/AnimGraphRuntime/Public/SequencePlayerLibrary.h, строка 85 · prototype

```
float USequencePlayerLibrary::GetPlayRate(const FSequencePlayerReference & SequencePlayer)
```

[Разбор связанной реализации](symbols-1165.md#sym-1164999)

Комментарий исходника

```
Get the play rate of the sequence player
```

<a id="sym-1166059"></a>

## USequencePlayerLibrary::GetLoopAnimation

Source/Runtime/AnimGraphRuntime/Public/SequencePlayerLibrary.h, строка 89 · prototype

```
bool USequencePlayerLibrary::GetLoopAnimation(const FSequencePlayerReference & SequencePlayer)
```

[Разбор связанной реализации](symbols-1166.md#sym-1165001)

Комментарий исходника

```
Get the looping state of the sequence player
```

<a id="sym-1166060"></a>

## USequencePlayerLibrary::ComputePlayRateFromDuration

Source/Runtime/AnimGraphRuntime/Public/SequencePlayerLibrary.h, строка 93 · prototype

```
float USequencePlayerLibrary::ComputePlayRateFromDuration(const FSequencePlayerReference & SequencePlayer,float Duration=1.f)
```

[Разбор связанной реализации](symbols-1166.md#sym-1165003)

Комментарий исходника

```
Returns the Play Rate to provide when playing this animation if a specific animation duration is desired
```

<a id="sym-1166061"></a>

## ISequencerAnimationOverride::AllowsCinematicOverride

Source/Runtime/AnimGraphRuntime/Public/SequencerAnimationOverride.h, строка 34 · prototype

```
UE_API bool ISequencerAnimationOverride::AllowsCinematicOverride() const
```

Явное объявление · строки 34–34

```
34 Событие ISequencerAnimationOverride::AllowsCinematicOverride допускает переопределение в Blueprint. Нативная точка реализации — AllowsCinematicOverride_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1167.md#sym-1166062)

<a id="sym-1166062"></a>

## ISequencerAnimationOverride::AllowsCinematicOverride_Implementation

Source/Runtime/AnimGraphRuntime/Public/SequencerAnimationOverride.h, строка 36 · function

```
bool ISequencerAnimationOverride::AllowsCinematicOverride_Implementation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-1166063"></a>

## ISequencerAnimationOverride::GetSequencerAnimSlotNames

Source/Runtime/AnimGraphRuntime/Public/SequencerAnimationOverride.h, строка 42 · prototype

```
UE_API TArray<FName> ISequencerAnimationOverride::GetSequencerAnimSlotNames() const
```

Явное объявление · строки 42–42

```
42 Событие ISequencerAnimationOverride::GetSequencerAnimSlotNames допускает переопределение в Blueprint. Нативная точка реализации — GetSequencerAnimSlotNames_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-1166064"></a>

## ISequencerAnimationOverride::GetSequencerAnimSlotName_Implementation

Source/Runtime/AnimGraphRuntime/Public/SequencerAnimationOverride.h, строка 44 · function

```
TArray<FName> ISequencerAnimationOverride::GetSequencerAnimSlotName_Implementation() const
```

AST · строки 44–44

```
44 Возвращает TArray<FName>()
```

<a id="sym-1166065"></a>

## ISequencerAnimationOverride::GetSequencerAnimOverride

Source/Runtime/AnimGraphRuntime/Public/SequencerAnimationOverride.h, строка 46 · function

```
TScriptInterface<ISequencerAnimationOverride> ISequencerAnimationOverride::GetSequencerAnimOverride(USkeletalMeshComponent * SkeletalMeshComponent)
```

AST · строки 46–63

```
48 Если (TSubclassOf<UAnimInstance> AnimInstanceClass = SkeletalMeshComponent->GetAnimClass())
50   Если (UAnimInstance* AnimInstance = AnimInstanceClass->GetDefaultObject<UAnimInstance>())
52     Если (AnimInstance->Implements<USequencerAnimationOverride>())
54       Объявляет — TScriptInterface<ISequencerAnimationOverride> AnimOverride = AnimInstance;
55       Если (AnimOverride.GetObject())
57         Возвращает AnimOverride
62 Возвращает nullptr
```

<a id="sym-1166066"></a>

## ISequencerAnimationSupport::GENERATED_IINTERFACE_BODY

Source/Runtime/AnimGraphRuntime/Public/SequencerAnimationSupport.h, строка 29 · prototype

```
ISequencerAnimationSupport::GENERATED_IINTERFACE_BODY()
```

[Одноимённые определения макроса](macros.md#macro-575)

<a id="sym-1166067"></a>

## ISequencerAnimationSupport::SetSourceAnimInstance

Source/Runtime/AnimGraphRuntime/Public/SequencerAnimationSupport.h, строка 33 · prototype

```
void ISequencerAnimationSupport::SetSourceAnimInstance(UAnimInstance * SourceAnimInstance)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1166068"></a>

## ISequencerAnimationSupport::DoesSupportDifferentSourceAnimInstance

Source/Runtime/AnimGraphRuntime/Public/SequencerAnimationSupport.h, строка 34 · prototype

```
bool ISequencerAnimationSupport::DoesSupportDifferentSourceAnimInstance() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1166069"></a>

## ISequencerAnimationSupport::UpdateAnimTrack

Source/Runtime/AnimGraphRuntime/Public/SequencerAnimationSupport.h, строка 36 · prototype

```
void ISequencerAnimationSupport::UpdateAnimTrack(UAnimSequenceBase * InAnimSequence,int32 SequenceId,float InPosition,float Weight,bool bFireNotifies)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1166070"></a>

## ISequencerAnimationSupport::UpdateAnimTrack

Source/Runtime/AnimGraphRuntime/Public/SequencerAnimationSupport.h, строка 37 · prototype

```
void ISequencerAnimationSupport::UpdateAnimTrack(UAnimSequenceBase * InAnimSequence,int32 SequenceId,float InFromPosition,float InToPosition,float Weight,bool bFireNotifies)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1166071"></a>

## ISequencerAnimationSupport::ConstructNodes

Source/Runtime/AnimGraphRuntime/Public/SequencerAnimationSupport.h, строка 40 · prototype

```
void ISequencerAnimationSupport::ConstructNodes()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1166072"></a>

## ISequencerAnimationSupport::ResetNodes

Source/Runtime/AnimGraphRuntime/Public/SequencerAnimationSupport.h, строка 43 · prototype

```
void ISequencerAnimationSupport::ResetNodes()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1166073"></a>

## ISequencerAnimationSupport::ResetPose

Source/Runtime/AnimGraphRuntime/Public/SequencerAnimationSupport.h, строка 46 · prototype

```
void ISequencerAnimationSupport::ResetPose()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1166074"></a>

## ISequencerAnimationSupport::SavePose

Source/Runtime/AnimGraphRuntime/Public/SequencerAnimationSupport.h, строка 49 · prototype

```
void ISequencerAnimationSupport::SavePose()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1166075"></a>

## USkeletalControlLibrary::ConvertToSkeletalControl

Source/Runtime/AnimGraphRuntime/Public/SkeletalControlLibrary.h, строка 31 · prototype

```
FSkeletalControlReference USkeletalControlLibrary::ConvertToSkeletalControl(const FAnimNodeReference & Node,EAnimNodeReferenceConversionResult & Result)
```

[Разбор связанной реализации](symbols-1166.md#sym-1165007)

Комментарий исходника

```
Get a skeletal control from an anim node
```

<a id="sym-1166076"></a>

## USkeletalControlLibrary::ConvertToSkeletalControlPure

Source/Runtime/AnimGraphRuntime/Public/SkeletalControlLibrary.h, строка 35 · function

```
void USkeletalControlLibrary::ConvertToSkeletalControlPure(const FAnimNodeReference & Node,FSkeletalControlReference & SkeletalControl,bool & Result)
```

AST · строки 35–40

```
37 Объявляет — EAnimNodeReferenceConversionResult ConversionResult;
38 Записывает в SkeletalControl значение ConvertToSkeletalControl(Node, ConversionResult)
39 Записывает в Result значение (ConversionResult == EAnimNodeReferenceConversionResult::Succeeded)
```

<a id="sym-1166077"></a>

## USkeletalControlLibrary::SetAlpha

Source/Runtime/AnimGraphRuntime/Public/SkeletalControlLibrary.h, строка 44 · prototype

```
FSkeletalControlReference USkeletalControlLibrary::SetAlpha(const FSkeletalControlReference & SkeletalControl,float Alpha)
```

[Разбор связанной реализации](symbols-1166.md#sym-1165008)

Комментарий исходника

```
Set the alpha value of this skeletal control
```

<a id="sym-1166078"></a>

## USkeletalControlLibrary::GetAlpha

Source/Runtime/AnimGraphRuntime/Public/SkeletalControlLibrary.h, строка 48 · prototype

```
float USkeletalControlLibrary::GetAlpha(const FSkeletalControlReference & SkeletalControl)
```

[Разбор связанной реализации](symbols-1166.md#sym-1165010)

Комментарий исходника

```
Get the alpha value of this skeletal control
```

<a id="sym-1166079"></a>

## AnimationCore::ConstrainAngularRangeUsingEuler

Source/Runtime/AnimationCore/Private/AngularLimit.cpp, строка 7 · function

```
bool AnimationCore::ConstrainAngularRangeUsingEuler(FQuat & InOutQuatRotation,const FQuat & InRefRotation,const FVector & InLimitMinDegrees,const FVector & InLimitMaxDegrees)
```

AST · строки 7–21

```
10 Объявляет — FQuat DeltaQuat = InRefRotation * InOutQuatRotation.Inverse();
11 Объявляет — FRotator DeltaRotator = DeltaQuat.Rotator();
12 Объявляет — FRotator NewRotator;
13 Записывает в NewRotator.Pitch значение FMath::Clamp(DeltaRotator.Pitch, InLimitMinDegrees.Y, InLimitMaxDegrees.Y)
14 Записывает в NewRotator.Yaw значение FMath::Clamp(DeltaRotator.Yaw, InLimitMinDegrees.X, InLimitMaxDegrees.X)
15 Записывает в NewRotator.Roll значение FMath::Clamp(DeltaRotator.Roll, InLimitMinDegrees.Z, InLimitMaxDegrees.Z)
16 Записывает в DeltaQuat значение FQuat(NewRotator)
18 Записывает в InOutQuatRotation значение DeltaQuat.Inverse() * InRefRotation
20 Возвращает !NewRotator.Equals(DeltaRotator)
```

<a id="sym-1166080"></a>

## IMPLEMENT_MODULE

Source/Runtime/AnimationCore/Private/AnimationCore.cpp, строка 10 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,AnimationCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1166081"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/AnimationCore/Private/AnimationCore.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogAnimationCore)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1166082"></a>

## AnimationCore::AccumulateConstraintTransform

Source/Runtime/AnimationCore/Private/AnimationCoreLibrary.cpp, строка 14 · function

```
void AnimationCore::AccumulateConstraintTransform(const FTransform & TargetTransform,const FConstraintDescription & Operator,float Weight,FComponentBlendHelper & BlendHelper)
```

AST · строки 14–44

```
17 Если (Operator.bParent)
19   Вызывает BlendHelper.AddParent(TargetTransform, Weight)
21 Иначе
23   Если (Operator.bTranslation)
25     Объявляет — FVector Translation = TargetTransform.GetTranslation();
26     Вызывает Operator.TranslationAxes.FilterVector(Translation)
27     Вызывает BlendHelper.AddTranslation(Translation, Weight)
30   Если (Operator.bRotation)
32     Объявляет — FQuat DeltaRotation = TargetTransform.GetRotation();
33     Вызывает Operator.RotationAxes.FilterQuat(DeltaRotation)
34     Вызывает BlendHelper.AddRotation(DeltaRotation, Weight)
37   Если (Operator.bScale)
39     Объявляет — FVector Scale = TargetTransform.GetScale3D();
40     Вызывает Operator.ScaleAxes.FilterVector(Scale)
41     Вызывает BlendHelper.AddScale(Scale, Weight)
```

<a id="sym-1166083"></a>

## AnimationCore::SolveConstraints

Source/Runtime/AnimationCore/Private/AnimationCoreLibrary.cpp, строка 46 · function

```
FTransform AnimationCore::SolveConstraints(const FTransform & CurrentTransform,const FTransform & BaseTransform,const TArray<struct FTransformConstraint> & Constraints,const FGetGlobalTransform & OnGetGlobalTransform)
```

AST · строки 46–96

```
48 Объявляет — int32 TotalNum = Constraints.Num();
49 Вызывает ensureAlways(TotalNum > 0)
50 Вызывает check(OnGetGlobalTransform.IsBound())
52 Объявляет — FComponentBlendHelper BlendHelper;
53 Объявляет — FTransform BlendedTransform = CurrentTransform;
55 Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < TotalNum; ++ConstraintIndex)
57   Объявляет — const FTransformConstraint& Constraint = Constraints[ConstraintIndex];
59   Если (Constraint.Weight > ZERO_ANIMWEIGHT_THRESH)
63     Объявляет — FTransform ConstraintTransform = OnGetGlobalTransform.Execute(Constraint.TargetNode);
64     Объявляет — FTransform ConstraintToParent = ConstraintTransform.GetRelativeTransform(BaseTransform);
65     Вызывает AccumulateConstraintTransform(ConstraintToParent, Constraint.Operator, Constraint.Weight, BlendHelper)
70 Объявляет — FTransform ParentTransform;
71 Если (BlendHelper.GetBlendedParent(ParentTransform))
73   Записывает в BlendedTransform значение ParentTransform
75 Иначе
77   Объявляет — FVector BlendedTranslation;
78   Если (BlendHelper.GetBlendedTranslation(BlendedTranslation))
81     Вызывает BlendedTransform.SetTranslation(BlendedTranslation)
83   Объявляет — FQuat BlendedRotation;
84   Если (BlendHelper.GetBlendedRotation(BlendedRotation))
86     Вызывает BlendedTransform.SetRotation(BlendedRotation)
88   Объявляет — FVector BlendedScale;
89   Если (BlendHelper.GetBlendedScale(BlendedScale))
91     Вызывает BlendedTransform.SetScale3D(BlendedScale)
95 Возвращает BlendedTransform
```

<a id="sym-1166084"></a>

## AnimationCore::SolveAim

Source/Runtime/AnimationCore/Private/AnimationCoreLibrary.cpp, строка 98 · function

```
FQuat AnimationCore::SolveAim(const FTransform & CurrentTransform,const FVector & TargetPosition,const FVector & AimVector,bool bUseUpVector,const FVector & UpVector,float AimClampInDegree)
```

AST · строки 98–136

```
100 Если (!ensure(AimVector.IsNormalized()) || !ensure(!bUseUpVector || UpVector.IsNormalized()))
102   Возвращает FQuat::Identity
105 Объявляет — FTransform NewTransform = CurrentTransform;
106 Объявляет — FVector ToTarget = TargetPosition - NewTransform.GetLocation();
107 Вызывает ToTarget.Normalize()
109 Если (AimClampInDegree > ZERO_ANIMWEIGHT_THRESH)
111   Объявляет — double AimClampInRadians = FMath::DegreesToRadians(FMath::Min(AimClampInDegree, 180.0));
112   Объявляет — double DiffAngle = FMath::Acos(FVector::DotProduct(AimVector, ToTarget));
114   Если (DiffAngle > AimClampInRadians)
116     Вызывает check(DiffAngle > 0.0)
118     Объявляет — FVector DeltaTarget = ToTarget - AimVector;
120     Обновляет DeltaTarget операцией *= с (AimClampInRadians / DiffAngle)
122     Записывает в ToTarget значение AimVector + DeltaTarget
123     Вызывает ToTarget.Normalize()
128 Если (bUseUpVector)
131   Записывает в ToTarget значение FVector::VectorPlaneProject(ToTarget, UpVector)
132   Вызывает ToTarget.Normalize()
135 Возвращает FQuat::FindBetweenNormals(AimVector, ToTarget)
```

<a id="sym-1166085"></a>

## AnimationCore::SolveConstraints

Source/Runtime/AnimationCore/Private/AnimationCoreLibrary.cpp, строка 141 · function

```
FTransform AnimationCore::SolveConstraints(const FTransform & CurrentTransform,const FTransform & CurrentParentTransform,const TArray<struct FConstraintData> & Constraints)
```

AST · строки 141–189

```
143 Объявляет — int32 TotalNum = Constraints.Num();
144 Вызывает ensure(TotalNum > 0)
146 Объявляет — FMultiTransformBlendHelper BlendHelperInLocalSpace;
147 Объявляет — FTransform BlendedLocalTransform = CurrentTransform.GetRelativeTransform(CurrentParentTransform);
149 Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < TotalNum; ++ConstraintIndex)
151   Объявляет — const FConstraintData& Constraint = Constraints[ConstraintIndex];
153   Если (Constraint.Weight > ZERO_ANIMWEIGHT_THRESH)
157     Объявляет — FTransform ConstraintTransform = Constraint.CurrentTransform;
158     Вызывает Constraint.ApplyConstraintTransform(ConstraintTransform, CurrentTransform, CurrentParentTransform, BlendHelperInLocalSpace)
163 Объявляет — FTransform ParentTransform;
164 Если (BlendHelperInLocalSpace.GetBlendedParent(ParentTransform))
166   Записывает в BlendedLocalTransform значение ParentTransform
168 Иначе
170   Объявляет — FVector BlendedTranslation;
171   Если (BlendHelperInLocalSpace.GetBlendedTranslation(BlendedTranslation))
174     Вызывает BlendedLocalTransform.SetTranslation(BlendedTranslation)
176   Объявляет — FQuat BlendedRotation;
177   Если (BlendHelperInLocalSpace.GetBlendedRotation(BlendedRotation))
179     Вызывает BlendedLocalTransform.SetRotation(BlendedRotation)
181   Объявляет — FVector BlendedScale;
182   Если (BlendHelperInLocalSpace.GetBlendedScale(BlendedScale))
184     Вызывает BlendedLocalTransform.SetScale3D(BlendedScale)
188 Возвращает BlendedLocalTransform * CurrentParentTransform
```

<a id="sym-1166086"></a>

## AnimationCore::QuatFromEuler

Source/Runtime/AnimationCore/Private/AnimationCoreLibrary.cpp, строка 191 · function

```
FQuat AnimationCore::QuatFromEuler(const FVector & XYZAnglesInDegrees,EEulerRotationOrder RotationOrder,bool bUseUEHandyness)
```

AST · строки 191–261

```
193 Объявляет — double X = FMath::DegreesToRadians(XYZAnglesInDegrees.X);
194 Объявляет — double Y = FMath::DegreesToRadians(XYZAnglesInDegrees.Y);
195 Объявляет — double Z = FMath::DegreesToRadians(XYZAnglesInDegrees.Z);
197 Если (bUseUEHandyness)
199   Записывает в X значение -X
200   Записывает в Y значение -Y
203 Объявляет — double CosX = FMath::Cos( X * 0.5 );
204 Объявляет — double CosY = FMath::Cos( Y * 0.5 );
205 Объявляет — double CosZ = FMath::Cos( Z * 0.5 );
207 Объявляет — double SinX = FMath::Sin( X * 0.5 );
208 Объявляет — double SinY = FMath::Sin( Y * 0.5 );
209 Объявляет — double SinZ = FMath::Sin( Z * 0.5 );
211 Если ( RotationOrder == EEulerRotationOrder::XYZ )
213   Возвращает FQuat(SinX * CosY * CosZ - CosX * SinY * SinZ, CosX * SinY * CosZ + SinX * CosY * SinZ, CosX * CosY * SinZ - SinX * SinY * CosZ, CosX * CosY * CosZ + SinX * SinY * SinZ)
219 Иначе
219   Если ( RotationOrder == EEulerRotationOrder::XZY )
221     Возвращает FQuat(SinX * CosY * CosZ + CosX * SinY * SinZ, CosX * SinY * CosZ + SinX * CosY * SinZ, CosX * CosY * SinZ - SinX * SinY * CosZ, CosX * CosY * CosZ - SinX * SinY * SinZ)
227   Иначе
227     Если ( RotationOrder == EEulerRotationOrder::YXZ )
229       Возвращает FQuat(SinX * CosY * CosZ - CosX * SinY * SinZ, CosX * SinY * CosZ + SinX * CosY * SinZ, CosX * CosY * SinZ + SinX * SinY * CosZ, CosX * CosY * CosZ - SinX * SinY * SinZ)
235     Иначе
235       Если ( RotationOrder == EEulerRotationOrder::YZX )
237         Возвращает FQuat(SinX * CosY * CosZ - CosX * SinY * SinZ, CosX * SinY * CosZ - SinX * CosY * SinZ, CosX * CosY * SinZ + SinX * SinY * CosZ, CosX * CosY * CosZ + SinX * SinY * SinZ)
242       Иначе
242         Если ( RotationOrder == EEulerRotationOrder::ZXY )
244           Возвращает FQuat(SinX * CosY * CosZ + CosX * SinY * SinZ, CosX * SinY * CosZ - SinX * CosY * SinZ, CosX * CosY * SinZ - SinX * SinY * CosZ, CosX * CosY * CosZ + SinX * SinY * SinZ)
250         Иначе
250           Если ( RotationOrder == EEulerRotationOrder::ZYX )
252             Возвращает FQuat(SinX * CosY * CosZ + CosX * SinY * SinZ, CosX * SinY * CosZ - SinX * CosY * SinZ, CosX * CosY * SinZ + SinX * SinY * CosZ, CosX * CosY * CosZ - SinX * SinY * SinZ)
260 Возвращает FQuat::Identity
```

<a id="sym-1166087"></a>

## AnimationCore::EulerFromQuat

Source/Runtime/AnimationCore/Private/AnimationCoreLibrary.cpp, строка 263 · function

```
FVector AnimationCore::EulerFromQuat(const FQuat & Rotation,EEulerRotationOrder RotationOrder,bool bUseUEHandyness)
```

AST · строки 263–398

```
265 Объявляет — double X = Rotation.X;
266 Объявляет — double Y = Rotation.Y;
267 Объявляет — double Z = Rotation.Z;
268 Объявляет — double W = Rotation.W;
269 Объявляет — double X2 = X * 2.0;
270 Объявляет — double Y2 = Y * 2.0;
271 Объявляет — double Z2 = Z * 2.0;
272 Объявляет — double XX2 = X * X2;
273 Объявляет — double XY2 = X * Y2;
274 Объявляет — double XZ2 = X * Z2;
275 Объявляет — double YX2 = Y * X2;
276 Объявляет — double YY2 = Y * Y2;
277 Объявляет — double YZ2 = Y * Z2;
278 Объявляет — double ZX2 = Z * X2;
279 Объявляет — double ZY2 = Z * Y2;
280 Объявляет — double ZZ2 = Z * Z2;
281 Объявляет — double WX2 = W * X2;
282 Объявляет — double WY2 = W * Y2;
283 Объявляет — double WZ2 = W * Z2;
285 Объявляет — FVector AxisX, AxisY, AxisZ;
286 Записывает в AxisX.X значение (1.0 - (YY2 + ZZ2))
287 Записывает в AxisY.X значение (XY2 + WZ2)
288 Записывает в AxisZ.X значение (XZ2 - WY2)
289 Записывает в AxisX.Y значение (XY2 - WZ2)
290 Записывает в AxisY.Y значение (1.0 - (XX2 + ZZ2))
291 Записывает в AxisZ.Y значение (YZ2 + WX2)
292 Записывает в AxisX.Z значение (XZ2 + WY2)
293 Записывает в AxisY.Z значение (YZ2 - WX2)
294 Записывает в AxisZ.Z значение (1.0 - (XX2 + YY2))
296 Объявляет — FVector Result = FVector::ZeroVector;
298 Если ( RotationOrder == EEulerRotationOrder::XYZ )
300   Записывает в Result.Y значение FMath::Asin( - FMath::Clamp( AxisZ.X, -1.0, 1.0 ) )
302   Если ( FMath::Abs( AxisZ.X ) < 1.0 - DOUBLE_KINDA_SMALL_NUMBER)
304     Записывает в Result.X значение FMath::Atan2( AxisZ.Y, AxisZ.Z )
305     Записывает в Result.Z значение FMath::Atan2( AxisY.X, AxisX.X )
307   Иначе
309     Записывает в Result.X значение 0.0
310     Записывает в Result.Z значение FMath::Atan2( -AxisX.Y, AxisY.Y )
313 Иначе
313   Если ( RotationOrder == EEulerRotationOrder::XZY )
318     Записывает в Result.Z значение FMath::Asin( FMath::Clamp( AxisY.X, -1.0, 1.0 ) )
320     Если ( FMath::Abs( AxisY.X ) < 1.0 - DOUBLE_KINDA_SMALL_NUMBER)
322       Записывает в Result.X значение FMath::Atan2( -AxisY.Z, AxisY.Y )
323       Записывает в Result.Y значение FMath::Atan2( -AxisZ.X, AxisX.X )
325     Иначе
327       Записывает в Result.X значение 0.0
328       Записывает в Result.Y значение FMath::Atan2( AxisX.Z, AxisZ.Z )
331   Иначе
331     Если ( RotationOrder == EEulerRotationOrder::YXZ )
333       Записывает в Result.X значение FMath::Asin( FMath::Clamp( AxisZ.Y, -1.0, 1.0 ) )
335       Если ( FMath::Abs( AxisZ.Y ) < 1.0 - DOUBLE_KINDA_SMALL_NUMBER)
337         Записывает в Result.Y значение FMath::Atan2( -AxisZ.X, AxisZ.Z )
338         Записывает в Result.Z значение FMath::Atan2( -AxisX.Y, AxisY.Y )
340       Иначе
342         Записывает в Result.Y значение 0.0
343         Записывает в Result.Z значение FMath::Atan2( AxisY.X, AxisX.X )
346     Иначе
346       Если ( RotationOrder == EEulerRotationOrder::YZX )
348         Записывает в Result.Z значение FMath::Asin( - FMath::Clamp( AxisX.Y, -1.0, 1.0 ) )
350         Если ( FMath::Abs( AxisX.Y ) < 1.0 - DOUBLE_KINDA_SMALL_NUMBER)
352           Записывает в Result.X значение FMath::Atan2( AxisZ.Y, AxisY.Y )
353           Записывает в Result.Y значение FMath::Atan2( AxisX.Z, AxisX.X )
355         Иначе
357           Записывает в Result.X значение FMath::Atan2( -AxisY.Z, AxisZ.Z )
358           Записывает в Result.Y значение 0.0
361       Иначе
361         Если ( RotationOrder == EEulerRotationOrder::ZXY )
363           Записывает в Result.X значение FMath::Asin( - FMath::Clamp( AxisY.Z, -1.0, 1.0 ) )
365           Если ( FMath::Abs( AxisY.Z ) < 1.0 - DOUBLE_KINDA_SMALL_NUMBER)
367             Записывает в Result.Y значение FMath::Atan2( AxisX.Z, AxisZ.Z )
368             Записывает в Result.Z значение FMath::Atan2( AxisY.X, AxisY.Y )
370           Иначе
372             Записывает в Result.Y значение FMath::Atan2( -AxisZ.X, AxisX.X )
373             Записывает в Result.Z значение 0.0
376         Иначе
376           Если ( RotationOrder == EEulerRotationOrder::ZYX )
378             Записывает в Result.Y значение FMath::Asin( FMath::Clamp( AxisX.Z, -1.0, 1.0 ) )
380             Если ( FMath::Abs( AxisX.Z ) < 1.0 - DOUBLE_KINDA_SMALL_NUMBER)
382               Записывает в Result.X значение FMath::Atan2( -AxisY.Z, AxisZ.Z )
383               Записывает в Result.Z значение FMath::Atan2( -AxisX.Y, AxisX.X )
385             Иначе
387               Записывает в Result.X значение FMath::Atan2( AxisZ.Y, AxisY.Y )
388               Записывает в Result.Z значение 0.0
391 Если (bUseUEHandyness)
393   Записывает в Result.X значение -Result.X
394   Записывает в Result.Y значение -Result.Y
397 Возвращает Result * 180.0 / DOUBLE_PI
```

<a id="sym-1166088"></a>

## AnimationCore::ChangeEulerRotationOrder

Source/Runtime/AnimationCore/Private/AnimationCoreLibrary.cpp, строка 400 · function

```
FVector AnimationCore::ChangeEulerRotationOrder(const FVector & XYZAnglesInDegrees,EEulerRotationOrder SourceRotationOrder,EEulerRotationOrder TargetRotationOrder,bool bUseUEHandyness)
```

AST · строки 400–410

```
402 Если (SourceRotationOrder == TargetRotationOrder)
404   Возвращает XYZAnglesInDegrees
407 Объявляет — const FQuat Quaternion = QuatFromEuler(XYZAnglesInDegrees, SourceRotationOrder, bUseUEHandyness);
408 Возвращает EulerFromQuat(Quaternion, TargetRotationOrder, bUseUEHandyness)
```

<a id="sym-1166089"></a>

## FComponentBlendHelper::Reset

Source/Runtime/AnimationCore/Private/AnimationCoreUtil.h, строка 13 · function

```
void FComponentBlendHelper::Reset()
```

AST · строки 13–22

```
15 Вызывает Transforms.Reset()
16 Вызывает Translations.Reset()
17 Вызывает Rotations.Reset()
18 Вызывает Scales.Reset()
19 Вызывает TranslationWeights.Reset()
20 Вызывает RotationWeights.Reset()
21 Вызывает ScaleWeights.Reset()
```

<a id="sym-1166090"></a>

## FComponentBlendHelper::AddParent

Source/Runtime/AnimationCore/Private/AnimationCoreUtil.h, строка 24 · function

```
void FComponentBlendHelper::AddParent(const FTransform & InTransform,float Weight)
```

AST · строки 24–29

```
26 Вызывает Transforms.Add(InTransform)
27 Вызывает ParentWeights.Add(Weight)
28 Вызывает ensureAlways(Transforms.Num() == ParentWeights.Num())
```

<a id="sym-1166091"></a>

## FComponentBlendHelper::AddTranslation

Source/Runtime/AnimationCore/Private/AnimationCoreUtil.h, строка 31 · function

```
void FComponentBlendHelper::AddTranslation(const FVector & Translation,float Weight)
```

AST · строки 31–36

```
33 Вызывает Translations.Add(Translation)
34 Вызывает TranslationWeights.Add(Weight)
35 Вызывает ensureAlways(Translations.Num() == TranslationWeights.Num())
```

<a id="sym-1166092"></a>

## FComponentBlendHelper::AddRotation

Source/Runtime/AnimationCore/Private/AnimationCoreUtil.h, строка 38 · function

```
void FComponentBlendHelper::AddRotation(const FQuat & Rotation,float Weight)
```

AST · строки 38–43

```
40 Вызывает Rotations.Add(Rotation)
41 Вызывает RotationWeights.Add(Weight)
42 Вызывает ensureAlways(Rotations.Num() == RotationWeights.Num())
```

<a id="sym-1166093"></a>

## FComponentBlendHelper::AddScale

Source/Runtime/AnimationCore/Private/AnimationCoreUtil.h, строка 45 · function

```
void FComponentBlendHelper::AddScale(const FVector & Scale,float Weight)
```

AST · строки 45–50

```
47 Вызывает Scales.Add(Scale)
48 Вызывает ScaleWeights.Add(Weight)
49 Вызывает ensureAlways(Scales.Num() == ScaleWeights.Num())
```

<a id="sym-1166094"></a>

## FComponentBlendHelper::GetBlendedParent

Source/Runtime/AnimationCore/Private/AnimationCoreUtil.h, строка 52 · function

```
bool FComponentBlendHelper::GetBlendedParent(FTransform & OutTransform)
```

AST · строки 52–89

```
56 Если (Transforms.Num() > 0)
58   Объявляет — float TotalWeight = GetTotalWeight(ParentWeights);
60   Если (TotalWeight > ZERO_ANIMWEIGHT_THRESH)
62     Объявляет — float MultiplyWeight = (TotalWeight > 1.f) ? 1.f / TotalWeight : 1.f;
64     Объявляет — int32 NumBlends = Transforms.Num();
66     Объявляет — float ParentWeight = ParentWeights[0] * MultiplyWeight;
67     Объявляет — FVector OutTranslation = Transforms[0].GetTranslation() * ParentWeight;
68     Объявляет — FQuat OutRotation = Transforms[0].GetRotation() * ParentWeight;
69     Объявляет — FVector OutScale = Transforms[0].GetScale3D() * ParentWeight;
72     Цикл — for (int32 Index = 1; Index < NumBlends; ++Index)
75       Записывает в ParentWeight значение ParentWeights[Index] * MultiplyWeight
76       Записывает в OutTranslation значение FMath::Lerp(OutTranslation, Transforms[Index].GetTranslation(), ParentWeight)
77       Записывает в OutScale значение OutScale + Transforms[Index].GetScale3D()*ParentWeight
78       Записывает в OutRotation значение FQuat::FastLerp(OutRotation, Transforms[Index].GetRotation(), ParentWeight)
81     Вызывает OutRotation.Normalize()
82     Записывает в OutTransform значение FTransform(OutRotation, OutTranslation, OutScale)
84     Возвращает true
88 Возвращает false
```

<a id="sym-1166095"></a>

## FComponentBlendHelper::GetBlendedTranslation

Source/Runtime/AnimationCore/Private/AnimationCoreUtil.h, строка 91 · function

```
bool FComponentBlendHelper::GetBlendedTranslation(FVector & Output)
```

AST · строки 91–115

```
95 Если (Translations.Num() > 0)
97   Объявляет — float TotalWeight = GetTotalWeight(TranslationWeights);
99   Если (TotalWeight > ZERO_ANIMWEIGHT_THRESH)
101     Объявляет — float MultiplyWeight = (TotalWeight > 1.f) ? 1.f / TotalWeight : 1.f;
103     Записывает в Output значение Translations[0] * (TranslationWeights[0] * MultiplyWeight)
105     Цикл — for (int32 Index = 1; Index < Translations.Num(); ++Index)
107       Обновляет Output операцией += с Translations[Index] * (TranslationWeights[Index] * MultiplyWeight)
110     Возвращает true
114 Возвращает false
```

<a id="sym-1166096"></a>

## FComponentBlendHelper::GetBlendedRotation

Source/Runtime/AnimationCore/Private/AnimationCoreUtil.h, строка 117 · function

```
bool FComponentBlendHelper::GetBlendedRotation(FQuat & Output)
```

AST · строки 117–156

```
121 Если (Rotations.Num() > 0)
123   Объявляет — float TotalWeight = GetTotalWeight(RotationWeights);
125   Если (TotalWeight > ZERO_ANIMWEIGHT_THRESH)
127     Объявляет — float MultiplyWeight = (TotalWeight > 1.f) ? 1.f / TotalWeight : 1.f;
129     Записывает в Output значение Rotations[0] * (RotationWeights[0] * MultiplyWeight)
131     Цикл — for (int32 Index = 1; Index < Rotations.Num(); ++Index)
133       Объявляет — FQuat BlendRotation = Rotations[Index] * (RotationWeights[Index] * MultiplyWeight);
134       Если ((Output | BlendRotation) < 0)
136         Обновляет Output.X операцией -= с BlendRotation.X
137         Обновляет Output.Y операцией -= с BlendRotation.Y
138         Обновляет Output.Z операцией -= с BlendRotation.Z
139         Обновляет Output.W операцией -= с BlendRotation.W
141       Иначе
143         Обновляет Output.X операцией += с BlendRotation.X
144         Обновляет Output.Y операцией += с BlendRotation.Y
145         Обновляет Output.Z операцией += с BlendRotation.Z
146         Обновляет Output.W операцией += с BlendRotation.W
150     Вызывает Output.Normalize()
151     Возвращает true
155 Возвращает false
```

<a id="sym-1166097"></a>

## FComponentBlendHelper::GetBlendedScale

Source/Runtime/AnimationCore/Private/AnimationCoreUtil.h, строка 157 · function

```
bool FComponentBlendHelper::GetBlendedScale(FVector & Output)
```

AST · строки 157–181

```
161 Если (Scales.Num() > 0)
163   Объявляет — float TotalWeight = GetTotalWeight(ScaleWeights);
165   Если (TotalWeight > ZERO_ANIMWEIGHT_THRESH)
167     Объявляет — float MultiplyWeight = (TotalWeight > 1.f) ? 1.f / TotalWeight : 1.f;
169     Записывает в Output значение FVector::ZeroVector
171     Цикл — for (int32 Index = 0; Index < Scales.Num(); ++Index)
173       Обновляет Output операцией += с Scales[Index] * (ScaleWeights[Index] * MultiplyWeight)
176     Возвращает true
180 Возвращает false
```

<a id="sym-1166098"></a>

## FComponentBlendHelper::GetTotalWeight

Source/Runtime/AnimationCore/Private/AnimationCoreUtil.h, строка 194 · function

```
float FComponentBlendHelper::GetTotalWeight(const TArray<float> & Weights)
```

AST · строки 194–203

```
196 Объявляет — float TotalWeight = 0.f;
197 Перебор — for (float Weight : Weights)
199   Обновляет TotalWeight операцией += с Weight
202 Возвращает TotalWeight
```

<a id="sym-1166099"></a>

## FMultiTransformBlendHelper::Reset

Source/Runtime/AnimationCore/Private/AnimationCoreUtil.h, строка 208 · function

```
void FMultiTransformBlendHelper::Reset()
```

AST · строки 208–217

```
210 Вызывает Transforms.Reset()
211 Вызывает Translations.Reset()
212 Вызывает Rotations.Reset()
213 Вызывает Scales.Reset()
214 Вызывает TranslationWeights.Reset()
215 Вызывает RotationWeights.Reset()
216 Вызывает ScaleWeights.Reset()
```

<a id="sym-1166100"></a>

## FMultiTransformBlendHelper::AddParent

Source/Runtime/AnimationCore/Private/AnimationCoreUtil.h, строка 219 · function

```
void FMultiTransformBlendHelper::AddParent(const FTransform & InTransform,float Weight)
```

AST · строки 219–224

```
221 Вызывает Transforms.Add(InTransform)
222 Вызывает ParentWeights.Add(Weight)
223 Вызывает ensureAlways(Transforms.Num() == ParentWeights.Num())
```

<a id="sym-1166101"></a>

## FMultiTransformBlendHelper::AddTranslation

Source/Runtime/AnimationCore/Private/AnimationCoreUtil.h, строка 226 · function

```
void FMultiTransformBlendHelper::AddTranslation(const FVector & Translation,float Weight)
```

AST · строки 226–231

```
228 Вызывает Translations.Add(Translation)
229 Вызывает TranslationWeights.Add(Weight)
230 Вызывает ensureAlways(Translations.Num() == TranslationWeights.Num())
```

<a id="sym-1166102"></a>

## FMultiTransformBlendHelper::AddRotation

Source/Runtime/AnimationCore/Private/AnimationCoreUtil.h, строка 233 · function

```
void FMultiTransformBlendHelper::AddRotation(const FQuat & Rotation,float Weight)
```

AST · строки 233–238

```
235 Вызывает Rotations.Add(Rotation)
236 Вызывает RotationWeights.Add(Weight)
237 Вызывает ensureAlways(Rotations.Num() == RotationWeights.Num())
```

<a id="sym-1166103"></a>

## FMultiTransformBlendHelper::AddScale

Source/Runtime/AnimationCore/Private/AnimationCoreUtil.h, строка 240 · function

```
void FMultiTransformBlendHelper::AddScale(const FVector & Scale,float Weight)
```

AST · строки 240–245

```
242 Вызывает Scales.Add(Scale)
243 Вызывает ScaleWeights.Add(Weight)
244 Вызывает ensureAlways(Scales.Num() == ScaleWeights.Num())
```

<a id="sym-1166104"></a>

## FMultiTransformBlendHelper::GetBlendedParent

Source/Runtime/AnimationCore/Private/AnimationCoreUtil.h, строка 247 · function

```
bool FMultiTransformBlendHelper::GetBlendedParent(FTransform & OutTransform)
```

AST · строки 247–277

```
251 Если (Transforms.Num() > 0)
253   Объявляет — float TotalWeight = GetTotalWeight(ParentWeights);
255   Если (TotalWeight > ZERO_ANIMWEIGHT_THRESH)
257     Объявляет — float MultiplyWeight = (TotalWeight > 1.f) ? 1.f / TotalWeight : 1.f;
259     Объявляет — int32 NumBlends = Transforms.Num();
261     Записывает в OutTransform значение Transforms[0] * ScalarRegister(ParentWeights[0] * MultiplyWeight)
264     Цикл — for (int32 Index = 1; Index < NumBlends; ++Index)
267       Вызывает OutTransform.AccumulateWithShortestRotation(Transforms[Index], ScalarRegister(ParentWeights[Index] * MultiplyWeight))
270     Вызывает OutTransform.NormalizeRotation()
272     Возвращает true
276 Возвращает false
```

<a id="sym-1166105"></a>

## FMultiTransformBlendHelper::GetBlendedTranslation

Source/Runtime/AnimationCore/Private/AnimationCoreUtil.h, строка 279 · function

```
bool FMultiTransformBlendHelper::GetBlendedTranslation(FVector & Output)
```

AST · строки 279–303

```
283 Если (Translations.Num() > 0)
285   Объявляет — float TotalWeight = GetTotalWeight(TranslationWeights);
287   Если (TotalWeight > ZERO_ANIMWEIGHT_THRESH)
289     Объявляет — float MultiplyWeight = (TotalWeight > 1.f) ? 1.f / TotalWeight : 1.f;
291     Записывает в Output значение Translations[0] * (TranslationWeights[0] * MultiplyWeight)
293     Цикл — for (int32 Index = 1; Index < Translations.Num(); ++Index)
295       Обновляет Output операцией += с Translations[Index] * (TranslationWeights[Index] * MultiplyWeight)
298     Возвращает true
302 Возвращает false
```

<a id="sym-1166106"></a>

## FMultiTransformBlendHelper::GetBlendedRotation

Source/Runtime/AnimationCore/Private/AnimationCoreUtil.h, строка 305 · function

```
bool FMultiTransformBlendHelper::GetBlendedRotation(FQuat & Output)
```

AST · строки 305–344

```
309 Если (Rotations.Num() > 0)
311   Объявляет — float TotalWeight = GetTotalWeight(RotationWeights);
313   Если (TotalWeight > ZERO_ANIMWEIGHT_THRESH)
315     Объявляет — float MultiplyWeight = (TotalWeight > 1.f) ? 1.f / TotalWeight : 1.f;
317     Записывает в Output значение Rotations[0] * (RotationWeights[0] * MultiplyWeight)
319     Цикл — for (int32 Index = 1; Index < Rotations.Num(); ++Index)
321       Объявляет — FQuat BlendRotation = Rotations[Index] * (RotationWeights[Index] * MultiplyWeight);
322       Если ((Output | BlendRotation) < 0)
324         Обновляет Output.X операцией -= с BlendRotation.X
325         Обновляет Output.Y операцией -= с BlendRotation.Y
326         Обновляет Output.Z операцией -= с BlendRotation.Z
327         Обновляет Output.W операцией -= с BlendRotation.W
329       Иначе
331         Обновляет Output.X операцией += с BlendRotation.X
332         Обновляет Output.Y операцией += с BlendRotation.Y
333         Обновляет Output.Z операцией += с BlendRotation.Z
334         Обновляет Output.W операцией += с BlendRotation.W
338     Вызывает Output.Normalize()
339     Возвращает true
343 Возвращает false
```

<a id="sym-1166107"></a>

## FMultiTransformBlendHelper::GetBlendedScale

Source/Runtime/AnimationCore/Private/AnimationCoreUtil.h, строка 345 · function

```
bool FMultiTransformBlendHelper::GetBlendedScale(FVector & Output)
```

AST · строки 345–369

```
349 Если (Scales.Num() > 0)
351   Объявляет — float TotalWeight = GetTotalWeight(ScaleWeights);
353   Если (TotalWeight > ZERO_ANIMWEIGHT_THRESH)
355     Объявляет — float MultiplyWeight = (TotalWeight > 1.f) ? 1.f / TotalWeight : 1.f;
357     Записывает в Output значение FVector::ZeroVector
359     Цикл — for (int32 Index = 0; Index < Scales.Num(); ++Index)
361       Обновляет Output операцией += с Scales[Index] * (ScaleWeights[Index] * MultiplyWeight)
364     Возвращает true
368 Возвращает false
```

<a id="sym-1166108"></a>

## FMultiTransformBlendHelper::GetTotalWeight

Source/Runtime/AnimationCore/Private/AnimationCoreUtil.h, строка 382 · function

```
float FMultiTransformBlendHelper::GetTotalWeight(const TArray<float> & Weights)
```

AST · строки 382–391

```
384 Объявляет — float TotalWeight = 0.f;
385 Перебор — for (float Weight : Weights)
387   Обновляет TotalWeight операцией += с Weight
390 Возвращает TotalWeight
```

<a id="sym-1166109"></a>

## UAnimationDataSourceRegistry::RegisterDataSource

Source/Runtime/AnimationCore/Private/AnimationDataSource.cpp, строка 7 · function

```
bool UAnimationDataSourceRegistry::RegisterDataSource(const FName & InName,UObject * InDataSource)
```

AST · строки 7–17

```
9 Вызывает ClearInvalidDataSource()
11 Если (DataSources.Contains(InName))
13   Возвращает false
15 Вызывает DataSources.Add(InName, InDataSource)
16 Возвращает true
```

<a id="sym-1166110"></a>

## UAnimationDataSourceRegistry::UnregisterDataSource

Source/Runtime/AnimationCore/Private/AnimationDataSource.cpp, строка 19 · function

```
bool UAnimationDataSourceRegistry::UnregisterDataSource(const FName & InName)
```

AST · строки 19–23

```
21 Вызывает ClearInvalidDataSource()
22 Возвращает DataSources.Remove(InName) > 0
```

<a id="sym-1166111"></a>

## UAnimationDataSourceRegistry::ContainsSource

Source/Runtime/AnimationCore/Private/AnimationDataSource.cpp, строка 25 · function

```
bool UAnimationDataSourceRegistry::ContainsSource(const FName & InName) const
```

Возвращает результат DataSources.Contains с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает DataSources.Contains(InName)
```

<a id="sym-1166112"></a>

## UAnimationDataSourceRegistry::RequestSource

Source/Runtime/AnimationCore/Private/AnimationDataSource.cpp, строка 30 · function

```
UObject * UAnimationDataSourceRegistry::RequestSource(const FName & InName,UClass * InExpectedClass) const
```

AST · строки 30–49

```
32 Объявляет — TWeakObjectPtr<UObject> const* DataSource = DataSources.Find(InName);
33 Если (DataSource == nullptr)
35   Возвращает nullptr
38 Объявляет — UObject* DataSourcePtr = DataSource->Get();
39 Если (!DataSourcePtr)
41   Возвращает nullptr
43 Если (!DataSourcePtr->IsA(InExpectedClass))
45   Возвращает nullptr
48 Возвращает DataSourcePtr
```

<a id="sym-1166113"></a>

## UAnimationDataSourceRegistry::ClearInvalidDataSource

Source/Runtime/AnimationCore/Private/AnimationDataSource.cpp, строка 51 · function

```
void UAnimationDataSourceRegistry::ClearInvalidDataSource()
```

AST · строки 51–66

```
53 Объявляет — TArray<FName> InvalidNames;
54 Цикл — for (auto Iter = DataSources.CreateIterator(); Iter; ++Iter)
56   Если (!Iter.Value().IsValid())
58     Вызывает InvalidNames.Add(Iter.Key())
62 Перебор — for (const FName& NameToRemove : InvalidNames)
64   Вызывает DataSources.Remove(NameToRemove)
```

<a id="sym-1166114"></a>

## AnimationCore::SolveCCDIK

Source/Runtime/AnimationCore/Private/CCDIK.cpp, строка 10 · function

```
bool AnimationCore::SolveCCDIK(TArray<FCCDIKChainLink> & InOutChain,const FVector & TargetPosition,float Precision,int32 MaxIteration,bool bStartFromTail,bool bEnableRotationLimit,const TArray<float> & RotationLimitPerJoints)
```

AST · строки 10–137

```
12 Операция — struct Local { static bool UpdateChainLink(TArray<FCCDIKChainLink>& Chain, int32 LinkIndex, const FVector& TargetPos, bool bInEnableRotationLimit, const TArray<float>& InRotationLimitPerJoints) { int32 const TipBoneLinkIndex = Chain.Num() - 1; ensure(Chain.IsValidIndex(TipBoneLinkIndex)); FCCDIKChainLink& CurrentLink = Chain[LinkIndex]; // update new tip pos FVector TipPos = Chain[TipBoneLinkIndex].Transform.GetLocation(); FTransform& CurrentLinkTransform = CurrentLink.Transform; FVector ToEnd = TipPos - CurrentLinkTransform.GetLocation(); FVector ToTarget = TargetPos - CurrentLinkTransform.GetLocation(); ToEnd.Normalize(); ToTarget.Normalize(); double RotationLimitPerJointInRadian = FMath::DegreesToRadians(InRotationLimitPerJoints[LinkIndex]); double Angle = FMath::ClampAngle(FMath::Acos(FVector::DotProduct(ToEnd, ToTarget)), -RotationLimitPerJointInRadian, RotationLimitPerJointInRadian); bool bCanRotate = (FMath::Abs(Angle) > DOUBLE_KINDA_SMALL_NUMBER) && (!bInEnableRotationLimit || RotationLimitPerJointInRadian > CurrentLink.CurrentAngleDelta); if (bCanRotate) { // check rotation limit first, if fails, just abort if (bInEnableRotationLimit) { if (RotationLimitPerJointInRadian < CurrentLink.CurrentAngleDelta + Angle) { Angle = RotationLimitPerJointInRadian - CurrentLink.CurrentAngleDelta; if (Angle <= DOUBLE_KINDA_SMALL_NUMBER) { return false; } } CurrentLink.CurrentAngleDelta += Angle; } // continue with rotating toward to target FVector RotationAxis = FVector::CrossProduct(ToEnd, ToTarget); if (RotationAxis.SizeSquared() > 0.f) { RotationAxis.Normalize(); // Delta Rotation is the rotation to target FQuat DeltaRotation(RotationAxis, Angle); FQuat NewRotation = DeltaRotation * CurrentLinkTransform.GetRotation(); NewRotation.Normalize(); CurrentLinkTransform.SetRotation(NewRotation); // if I have parent, make sure to refresh local transform since my current transform has changed if (LinkIndex > 0) { FCCDIKChainLink const & Parent = Chain[LinkIndex - 1]; CurrentLink.LocalTransform = CurrentLinkTransform.GetRelativeTransform(Parent.Transform); CurrentLink.LocalTransform.NormalizeRotation(); } // now update all my children to have proper transform FTransform CurrentParentTransform = CurrentLinkTransform; // now update all chain for (int32 ChildLinkIndex = LinkIndex + 1; ChildLinkIndex <= TipBoneLinkIndex; ++ChildLinkIndex) { FCCDIKChainLink& ChildIterLink = Chain[ChildLinkIndex]; const FTransform LocalTransform = ChildIterLink.LocalTransform; ChildIterLink.Transform = LocalTransform * CurrentParentTransform; ChildIterLink.Transform.NormalizeRotation(); CurrentParentTransform = ChildIterLink.Transform; } return true; } } return false; } }
92 Объявляет — bool bBoneLocationUpdated = false;
93 Объявляет — int32 const NumChainLinks = InOutChain.Num();
97 Объявляет — int32 const TipBoneLinkIndex = NumChainLinks - 1;
100 Объявляет — bool bLocalUpdated = false;
102 Объявляет — const FVector TargetPos = TargetPosition;
103 Объявляет — FVector TipPos = InOutChain[TipBoneLinkIndex].Transform.GetLocation();
104 Объявляет — double Distance = FVector::Dist(TargetPos, TipPos);
105 Объявляет — int32 IterationCount = 0;
106 Цикл с условием — while ((Distance > Precision) && (IterationCount++ < MaxIteration))
109   Если (bStartFromTail)
111     Цикл — for (int32 LinkIndex = TipBoneLinkIndex - 1; LinkIndex > 0; --LinkIndex)
113       Обновляет bLocalUpdated операцией |= с Local::UpdateChainLink(InOutChain, LinkIndex, TargetPos, bEnableRotationLimit, RotationLimitPerJoints)
116   Иначе
118     Цикл — for (int32 LinkIndex = 1; LinkIndex < TipBoneLinkIndex; ++LinkIndex)
120       Обновляет bLocalUpdated операцией |= с Local::UpdateChainLink(InOutChain, LinkIndex, TargetPos, bEnableRotationLimit, RotationLimitPerJoints)
124   Записывает в Distance значение FVector::Dist(InOutChain[TipBoneLinkIndex].Transform.GetLocation(), TargetPosition)
126   Обновляет bBoneLocationUpdated операцией |= с bLocalUpdated
129   Если (!bLocalUpdated)
131     Выходит из ближайшего цикла или switch — break;
136 Возвращает bBoneLocationUpdated
```

<a id="sym-1166115"></a>

## AnimationCore::SolveCCDIK::Local::UpdateChainLink

Source/Runtime/AnimationCore/Private/CCDIK.cpp, строка 14 · function

```
bool AnimationCore::SolveCCDIK::Local::UpdateChainLink(TArray<FCCDIKChainLink> & Chain,int32 LinkIndex,const FVector & TargetPos,bool bInEnableRotationLimit,const TArray<float> & InRotationLimitPerJoints)
```

AST · строки 14–89

```
16 Объявляет — int32 const TipBoneLinkIndex = Chain.Num() - 1;
18 Вызывает ensure(Chain.IsValidIndex(TipBoneLinkIndex))
19 Объявляет — FCCDIKChainLink& CurrentLink = Chain[LinkIndex];
22 Объявляет — FVector TipPos = Chain[TipBoneLinkIndex].Transform.GetLocation();
24 Объявляет — FTransform& CurrentLinkTransform = CurrentLink.Transform;
25 Объявляет — FVector ToEnd = TipPos - CurrentLinkTransform.GetLocation();
26 Объявляет — FVector ToTarget = TargetPos - CurrentLinkTransform.GetLocation();
28 Вызывает ToEnd.Normalize()
29 Вызывает ToTarget.Normalize()
31 Объявляет — double RotationLimitPerJointInRadian = FMath::DegreesToRadians(InRotationLimitPerJoints[LinkIndex]);
32 Объявляет — double Angle = FMath::ClampAngle(FMath::Acos(FVector::DotProduct(ToEnd, ToTarget)), -RotationLimitPerJointInRadian, RotationLimitPerJointInRadian);
33 Объявляет — bool bCanRotate = (FMath::Abs(Angle) > DOUBLE_KINDA_SMALL_NUMBER) && (!bInEnableRotationLimit || RotationLimitPerJointInRadian > CurrentLink.CurrentAngleDelta);
34 Если (bCanRotate)
37   Если (bInEnableRotationLimit)
39     Если (RotationLimitPerJointInRadian < CurrentLink.CurrentAngleDelta + Angle)
41       Записывает в Angle значение RotationLimitPerJointInRadian - CurrentLink.CurrentAngleDelta
42       Если (Angle <= DOUBLE_KINDA_SMALL_NUMBER)
44         Возвращает false
48     Обновляет CurrentLink.CurrentAngleDelta операцией += с Angle
52   Объявляет — FVector RotationAxis = FVector::CrossProduct(ToEnd, ToTarget);
53   Если (RotationAxis.SizeSquared() > 0.f)
55     Вызывает RotationAxis.Normalize()
57     Объявляет — FQuat DeltaRotation(RotationAxis, Angle);
59     Объявляет — FQuat NewRotation = DeltaRotation * CurrentLinkTransform.GetRotation();
60     Вызывает NewRotation.Normalize()
61     Вызывает CurrentLinkTransform.SetRotation(NewRotation)
64     Если (LinkIndex > 0)
66       Объявляет — FCCDIKChainLink const & Parent = Chain[LinkIndex - 1];
67       Записывает в CurrentLink.LocalTransform значение CurrentLinkTransform.GetRelativeTransform(Parent.Transform)
68       Вызывает CurrentLink.LocalTransform.NormalizeRotation()
72     Объявляет — FTransform CurrentParentTransform = CurrentLinkTransform;
75     Цикл — for (int32 ChildLinkIndex = LinkIndex + 1; ChildLinkIndex <= TipBoneLinkIndex; ++ChildLinkIndex)
77       Объявляет — FCCDIKChainLink& ChildIterLink = Chain[ChildLinkIndex];
78       Объявляет — const FTransform LocalTransform = ChildIterLink.LocalTransform;
79       Записывает в ChildIterLink.Transform значение LocalTransform * CurrentParentTransform
80       Вызывает ChildIterLink.Transform.NormalizeRotation()
81       Записывает в CurrentParentTransform значение ChildIterLink.Transform
84     Возвращает true
88 Возвращает false
```

<a id="sym-1166116"></a>

## FConstraintOffset::ApplyInverseOffset

Source/Runtime/AnimationCore/Private/Constraint.cpp, строка 13 · function

```
void FConstraintOffset::ApplyInverseOffset(const FTransform & InTarget,FTransform & OutSource) const
```

AST · строки 13–35

```
18 Записывает в OutSource значение Parent.GetRelativeTransformReverse(InTarget)
20 Если (Translation != FVector::ZeroVector)
22   Вызывает OutSource.AddToTranslation(Translation)
25 Если (Rotation != FQuat::Identity)
27   Вызывает OutSource.SetRotation(OutSource.GetRotation() * Rotation)
31 Если (Scale != FVector::OneVector)
33   Вызывает OutSource.SetScale3D(OutSource.GetScale3D() * Scale)
```

<a id="sym-1166117"></a>

## FConstraintOffset::SaveInverseOffset

Source/Runtime/AnimationCore/Private/Constraint.cpp, строка 37 · function

```
void FConstraintOffset::SaveInverseOffset(const FTransform & Source,const FTransform & Target,const FConstraintDescription & Operator)
```

AST · строки 37–64

```
39 Вызывает Reset()
42 Если (Operator.bParent)
44   Записывает в Parent значение Target.GetRelativeTransform(Source)
46 Иначе
48   Если (Operator.bTranslation)
50     Записывает в Translation значение Source.GetTranslation() - Target.GetTranslation()
53   Если (Operator.bRotation)
55     Записывает в Rotation значение Source.GetRotation() * Target.GetRotation().Inverse()
58   Если (Operator.bScale)
60     Объявляет — FVector RecipTarget = FTransform::GetSafeScaleReciprocal(Target.GetScale3D());
61     Записывает в Scale значение Source.GetScale3D() * RecipTarget
```

<a id="sym-1166118"></a>

## FConstraintData::ApplyInverseOffset

Source/Runtime/AnimationCore/Private/Constraint.cpp, строка 69 · function

```
void FConstraintData::ApplyInverseOffset(const FTransform & InTarget,FTransform & OutSource,const FTransform & InBaseTransform) const
```

AST · строки 69–106

```
71 Если (bMaintainOffset)
79   Если (Constraint.DoesAffectTransform())
81     Записывает в OutSource значение (Offset * InBaseTransform) * InTarget
83   Иначе
85     Если (Constraint.DoesAffectTranslation())
87       Вызывает OutSource.SetTranslation(InTarget.GetTranslation() + InBaseTransform.TransformVectorNoScale(Offset.GetTranslation()))
90     Если (Constraint.DoesAffectRotation())
92       Вызывает OutSource.SetRotation(InTarget.GetRotation() * InBaseTransform.GetRotation() * Offset.GetRotation())
93       Вызывает OutSource.NormalizeRotation()
96     Если (Constraint.DoesAffectScale())
98       Вызывает OutSource.SetScale3D(InTarget.GetScale3D() * InBaseTransform.GetScale3D() * Offset.GetScale3D())
102 Иначе
104   Записывает в OutSource значение InTarget
```

<a id="sym-1166119"></a>

## FConstraintData::SaveInverseOffset

Source/Runtime/AnimationCore/Private/Constraint.cpp, строка 108 · function

```
void FConstraintData::SaveInverseOffset(const FTransform & Source,const FTransform & Target,const FTransform & InBaseTransform)
```

AST · строки 108–153

```
110 Вызывает ResetOffset()
112 Если (bMaintainOffset)
120   Если (Constraint.DoesAffectTransform())
122     Объявляет — FTransform ToSource = Source.GetRelativeTransform(Target);
123     Записывает в Offset значение ToSource.GetRelativeTransform(InBaseTransform)
125   Иначе
127     Если (Constraint.DoesAffectTranslation())
129       Объявляет — FVector DeltaLocation = Source.GetTranslation() - Target.GetTranslation();
130       Вызывает Offset.SetLocation(InBaseTransform.InverseTransformVectorNoScale(DeltaLocation))
133     Если (Constraint.DoesAffectRotation())
139       Объявляет — FQuat DeltaRotation = Target.GetRotation().Inverse() * Source.GetRotation();
140       Вызывает Offset.SetRotation(InBaseTransform.GetRotation().Inverse() * DeltaRotation)
141       Вызывает Offset.NormalizeRotation()
144     Если (Constraint.DoesAffectScale())
146       Объявляет — FVector RecipTarget = FTransform::GetSafeScaleReciprocal(Target.GetScale3D());
147       Объявляет — FVector DeltaScale = Source.GetScale3D() * RecipTarget;
148       Объявляет — FVector RecipBase = FTransform::GetSafeScaleReciprocal(InBaseTransform.GetScale3D());
149       Вызывает Offset.SetScale3D(DeltaScale * RecipBase)
```

<a id="sym-1166120"></a>

## FConstraintData::ApplyConstraintTransform

Source/Runtime/AnimationCore/Private/Constraint.cpp, строка 155 · function

```
void FConstraintData::ApplyConstraintTransform(const FTransform & TargetTransform,const FTransform & InCurrentTransform,const FTransform & CurrentParentTransform,FMultiTransformBlendHelper & BlendHelperInLocalSpace) const
```

AST · строки 155–164

```
157 Объявляет — FTransform OffsetTargetTransform;
160 Вызывает ApplyInverseOffset(TargetTransform, OffsetTargetTransform, CurrentParentTransform)
163 Вызывает Constraint.ApplyConstraintTransform(OffsetTargetTransform, InCurrentTransform, CurrentParentTransform, Weight, BlendHelperInLocalSpace)
```

<a id="sym-1166121"></a>

## FTransformConstraintDescription::AccumulateConstraintTransform

Source/Runtime/AnimationCore/Private/Constraint.cpp, строка 166 · function

```
void FTransformConstraintDescription::AccumulateConstraintTransform(const FTransform & TargetTransform,const FTransform & CurrentTransform,const FTransform & CurrentParentTransform,float Weight,FMultiTransformBlendHelper & BlendHelperInLocalSpace) const
```

AST · строки 166–197

```
168 Объявляет — FTransform TargetLocalTransform = TargetTransform.GetRelativeTransform(CurrentParentTransform);
170 Если (DoesAffectTransform())
172   Вызывает BlendHelperInLocalSpace.AddParent(TargetLocalTransform, Weight)
174 Иначе
176   Если (DoesAffectTranslation())
178     Объявляет — FVector Translation = TargetLocalTransform.GetTranslation();
179     Вызывает AxesFilterOption.FilterVector(Translation)
180     Вызывает BlendHelperInLocalSpace.AddTranslation(Translation, Weight)
183   Если (DoesAffectRotation())
185     Объявляет — FQuat DeltaRotation = TargetLocalTransform.GetRotation();
186     Вызывает AxesFilterOption.FilterQuat(DeltaRotation)
187     Вызывает BlendHelperInLocalSpace.AddRotation(DeltaRotation, Weight)
190   Если (DoesAffectScale())
192     Объявляет — FVector Scale = TargetLocalTransform.GetScale3D();
193     Вызывает AxesFilterOption.FilterVector(Scale)
194     Вызывает BlendHelperInLocalSpace.AddScale(Scale, Weight)
```

<a id="sym-1166122"></a>

## FAimConstraintDescription::AccumulateConstraintTransform

Source/Runtime/AnimationCore/Private/Constraint.cpp, строка 199 · function

```
void FAimConstraintDescription::AccumulateConstraintTransform(const FTransform & TargetTransform,const FTransform & CurrentTransform,const FTransform & CurrentParentTransform,float Weight,FMultiTransformBlendHelper & BlendHelperInLocalSpace) const
```

AST · строки 199–217

```
202 Объявляет — FTransform NewTransform = CurrentTransform;
204 Если (bUseLookUp)
206   Объявляет — FQuat DeltaRotation = AnimationCore::SolveAim(NewTransform, LookUpTarget, LookUp_Axis.GetTransformedAxis(NewTransform), false, FVector::ZeroVector);
207   Вызывает NewTransform.SetRotation(DeltaRotation * NewTransform.GetRotation())
210 Объявляет — FQuat DeltaRotation = AnimationCore::SolveAim(NewTransform, TargetTransform.GetLocation(), LookAt_Axis.GetTransformedAxis(NewTransform), false, FVector::ZeroVector);
211 Вызывает NewTransform.SetRotation(DeltaRotation * NewTransform.GetRotation())
213 Объявляет — FTransform LocalTransform = NewTransform.GetRelativeTransform(CurrentParentTransform);
214 Объявляет — FQuat LocalRotation = LocalTransform.GetRotation();
215 Вызывает AxesFilterOption.FilterQuat(LocalRotation)
216 Вызывает BlendHelperInLocalSpace.AddRotation(LocalRotation, Weight)
```

<a id="sym-1166123"></a>

## AnimationCore::SolveFabrik

Source/Runtime/AnimationCore/Private/FABRIK.cpp, строка 13 · function

```
bool AnimationCore::SolveFabrik(TArray<FFABRIKChainLink> & InOutChain,const FVector & TargetPosition,double MaximumReach,double Precision,int32 MaxIterations)
```

AST · строки 13–81

```
15 Объявляет — bool bBoneLocationUpdated = false;
16 Объявляет — double const RootToTargetDistSq = FVector::DistSquared(InOutChain[0].Position, TargetPosition);
17 Объявляет — int32 const NumChainLinks = InOutChain.Num();
21 Если (RootToTargetDistSq > FMath::Square(MaximumReach))
23   Цикл — for (int32 LinkIndex = 1; LinkIndex < NumChainLinks; LinkIndex++)
25     Объявляет — FFABRIKChainLink const & ParentLink = InOutChain[LinkIndex - 1];
26     Объявляет — FFABRIKChainLink & CurrentLink = InOutChain[LinkIndex];
27     Записывает в CurrentLink.Position значение ParentLink.Position + (TargetPosition - ParentLink.Position).GetUnsafeNormal() * CurrentLink.Length
29   Записывает в bBoneLocationUpdated значение true
31 Иначе
33   Объявляет — int32 const TipBoneLinkIndex = NumChainLinks - 1;
36   Объявляет — double Slop = FVector::Dist(InOutChain[TipBoneLinkIndex].Position, TargetPosition);
37   Если (Slop > Precision)
40     Записывает в InOutChain[TipBoneLinkIndex].Position значение TargetPosition
42     Объявляет — int32 IterationCount = 0;
43     Цикл с условием — while ((Slop > Precision) && (IterationCount++ < MaxIterations))
46       Цикл — for (int32 LinkIndex = TipBoneLinkIndex - 1; LinkIndex > 0; LinkIndex--)
48         Объявляет — FFABRIKChainLink & CurrentLink = InOutChain[LinkIndex];
49         Объявляет — FFABRIKChainLink const & ChildLink = InOutChain[LinkIndex + 1];
51         Записывает в CurrentLink.Position значение ChildLink.Position + (CurrentLink.Position - ChildLink.Position).GetUnsafeNormal() * ChildLink.Length
55       Цикл — for (int32 LinkIndex = 1; LinkIndex < TipBoneLinkIndex; LinkIndex++)
57         Объявляет — FFABRIKChainLink const & ParentLink = InOutChain[LinkIndex - 1];
58         Объявляет — FFABRIKChainLink & CurrentLink = InOutChain[LinkIndex];
60         Записывает в CurrentLink.Position значение ParentLink.Position + (CurrentLink.Position - ParentLink.Position).GetUnsafeNormal() * CurrentLink.Length
65       Записывает в Slop значение FMath::Abs(InOutChain[TipBoneLinkIndex].Length - FVector::Dist(InOutChain[TipBoneLinkIndex - 1].Position, TargetPosition))
70     Объявляет — FFABRIKChainLink const & ParentLink = InOutChain[TipBoneLinkIndex - 1];
71     Объявляет — FFABRIKChainLink & CurrentLink = InOutChain[TipBoneLinkIndex];
73     Записывает в CurrentLink.Position значение ParentLink.Position + (CurrentLink.Position - ParentLink.Position).GetUnsafeNormal() * CurrentLink.Length
76     Записывает в bBoneLocationUpdated значение true
80 Возвращает bBoneLocationUpdated
```

<a id="sym-1166124"></a>

## AnimationCore::SoftenIKEffectorPosition

Source/Runtime/AnimationCore/Private/SoftIK.cpp, строка 7 · function

```
void AnimationCore::SoftenIKEffectorPosition(const FVector & RootLocation,const float TotalChainLength,const float SoftLengthPercent,const float Alpha,FVector & InOutEffectorPosition)
```

AST · строки 7–59

```
14 Если (FMath::Abs(1.0f - SoftLengthPercent) < KINDA_SMALL_NUMBER)
17   Завершает вызов без значения
20 Если (TotalChainLength <= KINDA_SMALL_NUMBER)
23   Завершает вызов без значения
27 Объявляет — FVector StartToEffector = InOutEffectorPosition - RootLocation;
28 Объявляет — float CurrentLength;
29 Вызывает StartToEffector.ToDirectionAndLength(StartToEffector, CurrentLength)
32 Объявляет — const float SoftDistance = TotalChainLength * (1.0f - FMath::Min(1.0f, SoftLengthPercent));
33 Объявляет — const float HardLength = TotalChainLength - SoftDistance;
34 Объявляет — const float CurrentDelta = CurrentLength - HardLength;
35 Если (CurrentDelta <= KINDA_SMALL_NUMBER || SoftDistance <= KINDA_SMALL_NUMBER)
38   Завершает вызов без значения
42 Объявляет — const float PercentIntoSoftLength = CurrentDelta / SoftDistance;
43 Объявляет — const float SoftenedLength = HardLength + SoftDistance * (1.0 - FMath::Exp(-PercentIntoSoftLength));
46 Объявляет — float FinalAlpha = FMath::Clamp(Alpha, 0.0, 1.0f);
47 Если (FinalAlpha < 1.0f)
50   Объявляет — const float MaxLength = FMath::Min(CurrentLength, TotalChainLength);
51   Объявляет — const float AlphaBlendedLength = FMath::Lerp(MaxLength, SoftenedLength, Alpha);
52   Записывает в InOutEffectorPosition значение RootLocation + StartToEffector * AlphaBlendedLength
54 Иначе
57   Записывает в InOutEffectorPosition значение RootLocation + StartToEffector * SoftenedLength
```

<a id="sym-1166125"></a>

## AnimationCore::SolveSplineIK

Source/Runtime/AnimationCore/Private/SplineIK.cpp, строка 13 · function

```
void AnimationCore::SolveSplineIK(const TArray<FTransform> & BoneTransforms,const FInterpCurveVector & PositionSpline,const FInterpCurveQuat & RotationSpline,const FInterpCurveVector & ScaleSpline,const float TotalSplineAlpha,const float TotalSplineLength,const FFloatMapping & Twist,const float Roll,const float Stretch,const float Offset,const EAxis::Type BoneAxis,const FFindParamAtFirstSphereIntersection & FindParamAtFirstSphereIntersection,const TArray<FQuat> & BoneOffsetRotations,const TArray<float> & BoneLengths,const float OriginalSplineLength,TArray<FTransform> & OutBoneTransforms)
```

AST · строки 13–89

```
15 Вызывает check(BoneTransforms.Num() == BoneLengths.Num())
16 Вызывает check(BoneTransforms.Num() == BoneOffsetRotations.Num())
17 Вызывает check(Twist.IsBound())
18 Вызывает check(FindParamAtFirstSphereIntersection.IsBound())
20 Вызывает OutBoneTransforms.Reset()
22 Объявляет — const float TotalStretchRatio = FMath::Lerp(OriginalSplineLength, TotalSplineLength, Stretch) / OriginalSplineLength;
24 Объявляет — FVector PreviousPoint;
25 Объявляет — int32 StartingLinearIndex = 0;
26 Объявляет — float InitialAlpha = 0.0f;
27 Если (Offset == 0.0f)
29   Записывает в PreviousPoint значение PositionSpline.Points[0].OutVal
31 Иначе
33   Записывает в InitialAlpha значение FindParamAtFirstSphereIntersection.Execute(PositionSpline.Points[0].OutVal, Offset, StartingLinearIndex)
34   Записывает в PreviousPoint значение PositionSpline.Eval(InitialAlpha)
37 Объявляет — const int32 BoneCount = BoneTransforms.Num();
39 Объявляет — TArray<float>& SplineAlphas = FSplineIKSolverScratchArea::Get().SplineAlphas;
40 Вызывает SplineAlphas.SetNum(BoneCount)
41 Вызывает OutBoneTransforms.SetNum(BoneCount)
44 Цикл — for (int32 BoneIndex = 0; BoneIndex < BoneCount; BoneIndex++)
46   Записывает в SplineAlphas[BoneIndex] значение BoneIndex > 0 ? FindParamAtFirstSphereIntersection.Execute(PreviousPoint, BoneLengths[BoneIndex] * TotalStretchRatio, StartingLinearIndex) : InitialAlpha
48   Объявляет — FTransform& BoneTransform = OutBoneTransforms[BoneIndex];
49   Вызывает BoneTransform.SetLocation(PositionSpline.Eval(SplineAlphas[BoneIndex]))
50   Вызывает BoneTransform.SetScale3D(ScaleSpline.Eval(SplineAlphas[BoneIndex]))
52   Записывает в PreviousPoint значение BoneTransform.GetLocation()
56 Цикл — for (int32 BoneIndex = 0; BoneIndex < BoneCount; BoneIndex++)
58   Объявляет — FTransform& BoneTransform = OutBoneTransforms[BoneIndex];
61   Объявляет — FQuat SplineRotation = RotationSpline.Eval(SplineAlphas[BoneIndex]);
64   Объявляет — const float TotalRoll = Roll + Twist.Execute(SplineAlphas[BoneIndex] / TotalSplineAlpha);
65   Объявляет — FQuat RollRotation = FRotator(BoneAxis == EAxis::Y ? TotalRoll : 0.0f, BoneAxis == EAxis::X ? TotalRoll : 0.0f, BoneAxis == EAxis::Z ? TotalRoll : 0.0f).Quaternion();
68   Объявляет — FQuat DirectionCorrectingRotation(FQuat::Identity);
69   Объявляет — FQuat BoneOffsetRotation(FQuat::Identity);
70   Если (BoneIndex < BoneCount - 1)
72     Объявляет — FVector NewBoneDir = OutBoneTransforms[BoneIndex + 1].GetLocation() - BoneTransform.GetLocation();
75     Если (NewBoneDir.Normalize())
78       Объявляет — const FVector CurrentBoneDir = BoneTransforms[BoneIndex + 1].GetUnitAxis(BoneAxis).GetSafeNormal();
81       Записывает в DirectionCorrectingRotation значение FQuat::FindBetweenNormals(CurrentBoneDir, NewBoneDir)
84     Записывает в BoneOffsetRotation значение BoneOffsetRotations[BoneIndex + 1]
87   Вызывает BoneTransform.SetRotation(RollRotation * DirectionCorrectingRotation * BoneOffsetRotation * SplineRotation)
```

<a id="sym-1166126"></a>

## FBoneWeightTestBasic::RunTest

Source/Runtime/AnimationCore/Private/Tests/BoneWeightsTests.cpp, строка 13 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FBoneWeightTestBasic,"System.AnimationCore.BoneWeight.Basic",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FBoneWeightTestBasic::RunTest(const FString & Parameters)
```

AST · строки 13–75

```
15 Объявляет — using namespace UE::AnimationCore;
19 Объявляет — FBoneWeight BWMin(FBoneIndexType(2), uint8(0));
20 Вызывает UTEST_EQUAL(TEXT("FBoneWeight index (uint8)"), BWMin.GetBoneIndex(), 2)
21 Вызывает UTEST_EQUAL(TEXT("FBoneWeight min value (uint8)"), BWMin.GetWeight(), 0.0f)
22 Вызывает UTEST_EQUAL(TEXT("FBoneWeight min raw value (uint8)"), BWMin.GetRawWeight(), uint16(0))
27 Объявляет — FBoneWeight BWMid(FBoneIndexType(0), uint8(127));
28 Вызывает UTEST_EQUAL(TEXT("FBoneWeight mid value (uint8)"), BWMid.GetWeight(), 0x7F7F / 65535.0f)
29 Вызывает UTEST_EQUAL(TEXT("FBoneWeight mid raw value (uint8)"), BWMid.GetRawWeight(), 0x7F7FU)
31 Объявляет — FBoneWeight BWMax(FBoneIndexType(0), uint8(255));
32 Вызывает UTEST_EQUAL(TEXT("FBoneWeight max value (uint8)"), BWMax.GetWeight(), 1.0f)
33 Вызывает UTEST_EQUAL(TEXT("FBoneWeight max raw value (uint8)"), BWMax.GetRawWeight(), FBoneWeight::GetMaxRawWeight())
38 Объявляет — FBoneWeight BWMin(FBoneIndexType(2), uint16(0));
39 Вызывает UTEST_EQUAL(TEXT("FBoneWeight index (uint8)"), BWMin.GetBoneIndex(), 2)
40 Вызывает UTEST_EQUAL(TEXT("FBoneWeight min value (uint16)"), BWMin.GetWeight(), 0.0f)
41 Вызывает UTEST_EQUAL(TEXT("FBoneWeight min raw value (uint16)"), BWMin.GetRawWeight(), uint16(0))
44 Объявляет — FBoneWeight BWMid(FBoneIndexType(0), uint16(0x7FFF));
45 Вызывает UTEST_EQUAL(TEXT("FBoneWeight mid value (uint16)"), BWMid.GetWeight(), 0x7FFF / float(FBoneWeight::GetMaxRawWeight()))
46 Вызывает UTEST_EQUAL(TEXT("FBoneWeight mid raw value (uint16)"), BWMid.GetRawWeight(), 0x7FFF)
48 Объявляет — FBoneWeight BWMax(FBoneIndexType(0), uint16(FBoneWeight::GetMaxRawWeight()));
49 Вызывает UTEST_EQUAL(TEXT("FBoneWeight max value (uint16)"), BWMax.GetWeight(), 1.0f)
50 Вызывает UTEST_EQUAL(TEXT("FBoneWeight max raw value (uint16)"), BWMax.GetRawWeight(), FBoneWeight::GetMaxRawWeight())
55 Объявляет — FBoneWeight BWOrig(FBoneIndexType(2), uint16(0x8000));
56 Объявляет — FBoneWeight BWCopy(BWOrig);
57 Вызывает UTEST_EQUAL(TEXT("FBoneWeight copied index"), BWCopy.GetBoneIndex(), 2)
58 Вызывает UTEST_EQUAL(TEXT("FBoneWeight copied value"), BWCopy.GetRawWeight(), 0x8000)
63 Объявляет — FBufferArchive BA;
64 Объявляет — FBoneWeight BWOrig(FBoneIndexType(2), uint16(0x8000));
65 Операция — BA << BWOrig
67 Объявляет — FBoneWeight BWRead;
68 Объявляет — FBufferReader BR(BA.GetData(), BA.Num(), /*bFreeOnClose=*/false);
69 Операция — BR << BWRead
70 Вызывает UTEST_EQUAL(TEXT("FBoneWeight::Archive[Index]"), BWRead.GetBoneIndex(), 2)
71 Вызывает UTEST_EQUAL(TEXT("FBoneWeight::Archive[Weight]"), BWRead.GetRawWeight(), 0x8000)
74 Возвращает true
```

<a id="sym-1166127"></a>

## FBoneWeightsSettingsTest::RunTest

Source/Runtime/AnimationCore/Private/Tests/BoneWeightsTests.cpp, строка 78 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FBoneWeightsSettingsTest,"System.AnimationCore.BoneWeights.Settings",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FBoneWeightsSettingsTest::RunTest(const FString & Parameters)
```

AST · строки 78–90

```
80 Объявляет — using namespace UE::AnimationCore;
83 Объявляет — FBoneWeightsSettings S;
85 Вызывает UTEST_EQUAL(TEXT("FBoneWeightsSettings NormalizeType"), S.GetNormalizeType(), EBoneWeightNormalizeType::Always)
86 Вызывает UTEST_EQUAL(TEXT("FBoneWeightsSettings MaxWeightCount"), S.GetMaxWeightCount(), MaxInlineBoneWeightCount)
87 Вызывает UTEST_EQUAL(TEXT("FBoneWeightsSettings Weight Threshold"), S.GetRawWeightThreshold(), 1)
89 Возвращает true
```

<a id="sym-1166128"></a>

## FBoneWeightsTestBasic::RunTest

Source/Runtime/AnimationCore/Private/Tests/BoneWeightsTests.cpp, строка 93 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FBoneWeightsTestBasic,"System.AnimationCore.BoneWeights.Basic",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FBoneWeightsTestBasic::RunTest(const FString & Parameters)
```

AST · строки 93–352

```
95 Объявляет — using namespace UE::AnimationCore;
98 Объявляет — const TCHAR* Name = TEXT("FBoneWeights::FBoneWeights");
100 Объявляет — FBoneWeights A;
101 Вызывает UTEST_EQUAL(Name, A.Num(), 0)
103 Объявляет — FBoneWeights B(A);
104 Вызывает UTEST_EQUAL(Name, B.Num(), 0)
108 Объявляет — const TCHAR* Name = TEXT("FBoneWeights::SetBoneWeight");
110 Объявляет — FBoneWeights A;
111 Вызывает A.SetBoneWeight(FBoneIndexType(0), 1.0f)
112 Вызывает UTEST_EQUAL(Name, A.Num(), 1)
114 Объявляет — FBoneWeights B(A);
115 Вызывает UTEST_EQUAL(Name, B.Num(), 1)
119 Объявляет — const TCHAR* Name = TEXT("FBoneWeights::SetBoneWeight");
121 Объявляет — FBoneWeights A;
122 Вызывает A.SetBoneWeight(FBoneIndexType(0), 1.0f)
124 Вызывает UTEST_EQUAL(Name, A.Num(), 1)
126 Объявляет — FBoneWeight BI = A[0];
127 Вызывает UTEST_EQUAL(Name, BI.GetWeight(), 1.0f)
128 Вызывает UTEST_EQUAL(Name, BI.GetRawWeight(), FBoneWeight::GetMaxRawWeight())
133 Объявляет — const TCHAR* Name = TEXT("FBoneWeights::SetBoneWeight[MaxWNormalize=AboveOne]");
135 Объявляет — FBoneWeightsSettings S;
136 Вызывает S.SetNormalizeType(EBoneWeightNormalizeType::AboveOne)
138 Объявляет — FBoneWeights A;
139 Вызывает A.SetBoneWeight(FBoneIndexType(0), 1.0f, S)
140 Вызывает A.SetBoneWeight(FBoneIndexType(1), 1.0f, S)
142 Вызывает UTEST_EQUAL(Name, A.Num(), 2)
143 Вызывает UTEST_EQUAL(Name, A[0].GetWeight(), 0.5f)
146 Объявляет — const TCHAR* Name = TEXT("FBoneWeights::SetBoneWeight[Normalize=Always]");
148 Объявляет — FBoneWeightsSettings S;
149 Вызывает S.SetNormalizeType(EBoneWeightNormalizeType::Always)
151 Объявляет — FBoneWeights A;
153 Вызывает A.SetBoneWeight(FBoneIndexType(0), 0.25f, S)
156 Вызывает A.SetBoneWeight(FBoneIndexType(1), 0.25f, S)
158 Вызывает UTEST_EQUAL(Name, A.Num(), 2)
159 Вызывает UTEST_EQUAL(Name, A[0].GetWeight(), 0.8f)
162 Объявляет — const TCHAR* Name = TEXT("FBoneWeights::SetBoneWeight[Normalize=None]");
164 Объявляет — FBoneWeightsSettings S;
165 Вызывает S.SetNormalizeType(EBoneWeightNormalizeType::None)
167 Объявляет — FBoneWeights A;
168 Вызывает A.SetBoneWeight(FBoneIndexType(0), 0.25f, S)
169 Вызывает A.SetBoneWeight(FBoneIndexType(1), 0.25f, S)
171 Вызывает UTEST_EQUAL(Name, A.Num(), 2)
172 Вызывает UTEST_EQUAL(Name, A[0].GetWeight(), 0.25f)
177 Объявляет — const TCHAR* Name = TEXT("FBoneWeights::SetBoneWeight[Normalize=AboveOne, Overwrite]");
179 Объявляет — FBoneWeightsSettings S;
180 Вызывает S.SetNormalizeType(EBoneWeightNormalizeType::AboveOne)
182 Объявляет — FBoneWeights A;
183 Вызывает A.SetBoneWeight(FBoneIndexType(0), 0.25f, S)
184 Вызывает A.SetBoneWeight(FBoneIndexType(1), 0.25f, S)
186 Вызывает UTEST_EQUAL(Name, A.Num(), 2)
187 Вызывает UTEST_EQUAL(Name, A[0].GetWeight(), 0.25f)
190 Вызывает A.SetBoneWeight(FBoneIndexType(1), 1.0f, S)
191 Вызывает UTEST_EQUAL(Name, A[0].GetWeight(), 0.8f)
196 Объявляет — const TCHAR* Name = TEXT("FBoneWeights::SetBoneWeight[Normalize=Always, Distribute]");
199 Объявляет — FBoneWeightsSettings SN, SA;
200 Вызывает SN.SetNormalizeType(EBoneWeightNormalizeType::None)
201 Вызывает SN.SetWeightThreshold(0.0f)
202 Вызывает SA.SetNormalizeType(EBoneWeightNormalizeType::Always)
203 Вызывает SA.SetWeightThreshold(0.0f)
205 Объявляет — FBoneWeights A;
206 Цикл — for (uint32 Index = 0; Index < MaxInlineBoneWeightCount; Index++)
208   Вызывает A.SetBoneWeight(FBoneIndexType(Index), Index == 0 ? 1.0f : 2.0f / float(FBoneWeight::GetMaxRawWeight()), SN)
211 Вызывает A.Renormalize(SA)
213 Вызывает UTEST_EQUAL(Name, A.Num(), MaxInlineBoneWeightCount)
218 Объявляет — int32 WeightSum = 0;
219 Цикл — for (int32 Index = 0; Index < A.Num(); Index++)
221   Обновляет WeightSum операцией += с int32(A[Index].GetRawWeight())
222   Если (Index > 0)
224     Объявляет — FString NameSub = FString::Printf(TEXT("%s[%d]"), Name, Index);
225     Вызывает UTEST_EQUAL(NameSub, int32(A[Index].GetRawWeight()), 2)
228 Вызывает UTEST_EQUAL(Name, WeightSum, int32(FBoneWeight::GetMaxRawWeight()))
235 Объявляет — const TCHAR* Name = TEXT("FBoneWeights::SetBoneWeight[Ordering]");
237 Объявляет — FBoneWeightsSettings S;
238 Вызывает S.SetNormalizeType(EBoneWeightNormalizeType::None)
240 Объявляет — FBoneWeights A;
241 Вызывает A.SetBoneWeight(FBoneIndexType(0), 0.25f, S)
242 Вызывает A.SetBoneWeight(FBoneIndexType(1), 0.5f, S)
244 Вызывает UTEST_EQUAL(Name, A.Num(), 2)
245 Вызывает UTEST_EQUAL(Name, A[0].GetBoneIndex(), 1)
250 Объявляет — const TCHAR* Name = TEXT("FBoneWeights::SetBoneWeight[MaxWeights]");
252 Объявляет — FBoneWeightsSettings S;
253 Вызывает S.SetMaxWeightCount(3)
254 Вызывает S.SetNormalizeType(EBoneWeightNormalizeType::None)
256 Объявляет — FBoneWeights A;
257 Вызывает A.SetBoneWeight(FBoneIndexType(0), 0.25f, S)
258 Вызывает A.SetBoneWeight(FBoneIndexType(1), 0.20f, S)
259 Вызывает A.SetBoneWeight(FBoneIndexType(2), 0.15f, S)
260 Вызывает A.SetBoneWeight(FBoneIndexType(3), 0.10f, S)
261 Вызывает A.SetBoneWeight(FBoneIndexType(4), 0.05f, S)
263 Вызывает UTEST_EQUAL(Name, A.Num(), 3)
264 Вызывает UTEST_EQUAL(Name, A[2].GetBoneIndex(), 2)
267 Вызывает A.SetBoneWeight(FBoneIndexType(5), 0.17f, S)
268 Вызывает UTEST_EQUAL(Name, A.Num(), 3)
269 Вызывает UTEST_EQUAL(Name, A[2].GetBoneIndex(), 5)
274 Объявляет — const TCHAR* Name = TEXT("FBoneWeights::SetBoneWeight[Threshold, Normalize=None]");
275 Объявляет — FBoneWeightsSettings S;
276 Вызывает S.SetWeightThreshold(0.40f)
277 Вызывает S.SetNormalizeType(EBoneWeightNormalizeType::None)
279 Объявляет — FBoneWeights A;
280 Вызывает A.SetBoneWeight(FBoneIndexType(0), 1.00f, S)
281 Вызывает A.SetBoneWeight(FBoneIndexType(1), 0.75f, S)
282 Вызывает A.SetBoneWeight(FBoneIndexType(2), 0.50f, S)
284 Вызывает UTEST_EQUAL(Name, A.Num(), 3)
285 Вызывает UTEST_EQUAL(Name, A[2].GetBoneIndex(), 2)
287 Вызывает A.SetBoneWeight(FBoneIndexType(3), 0.25f, S)
288 Вызывает UTEST_EQUAL(Name, A.Num(), 3)
289 Вызывает UTEST_EQUAL(Name, A[2].GetBoneIndex(), 2)
291 Вызывает A.SetBoneWeight(FBoneIndexType(4), 0.45f, S)
292 Вызывает UTEST_EQUAL(Name, A.Num(), 4)
293 Вызывает UTEST_EQUAL(Name, A[3].GetBoneIndex(), 4)
296 Вызывает A.SetBoneWeight(FBoneIndexType(1), 0.1f, S)
297 Вызывает UTEST_EQUAL(Name, A.Num(), 3)
298 Вызывает UTEST_EQUAL(Name, A[2].GetBoneIndex(), 4)
302 Объявляет — const TCHAR* Name = TEXT("FBoneWeights::SetBoneWeight[Threshold, Normalize=Always]");
303 Объявляет — FBoneWeightsSettings S;
304 Вызывает S.SetWeightThreshold(0.25f)
305 Вызывает S.SetNormalizeType(EBoneWeightNormalizeType::Always)
307 Объявляет — FBoneWeights A;
308 Вызывает A.SetBoneWeight(FBoneIndexType(0), 1.00f, S)
310 Вызывает UTEST_EQUAL(Name, A.Num(), 1)
311 Вызывает UTEST_EQUAL(Name, A[0].GetBoneIndex(), 0)
315 Вызывает A.SetBoneWeight(FBoneIndexType(1), 0.5f, S)
317 Вызывает UTEST_EQUAL(Name, A.Num(), 2)
318 Вызывает UTEST_EQUAL(Name, A[1].GetBoneIndex(), 1)
322 Вызывает A.SetBoneWeight(FBoneIndexType(2), 0.25f, S)
324 Вызывает UTEST_EQUAL(Name, A.Num(), 2)
325 Вызывает UTEST_EQUAL(Name, A[1].GetBoneIndex(), 1)
330 Объявляет — const TCHAR* Name = TEXT("FBoneWeights::RemoveBoneWeight");
333 Объявляет — FBoneWeights A;
334 Вызывает A.SetBoneWeight(FBoneIndexType(0), 0.5f)
335 Вызывает A.SetBoneWeight(FBoneIndexType(1), 0.5f)
337 Вызывает UTEST_EQUAL(Name, A.Num(), 2)
339 Вызывает A.RemoveBoneWeight(FBoneIndexType(2))
340 Вызывает UTEST_EQUAL(Name, A.Num(), 2)
343 Объявляет — FBoneWeightsSettings S;
344 Вызывает S.SetNormalizeType(EBoneWeightNormalizeType::Always)
345 Вызывает A.RemoveBoneWeight(FBoneIndexType(0), S)
347 Вызывает UTEST_EQUAL(Name, A.Num(), 1)
348 Вызывает UTEST_EQUAL(Name, A[0].GetWeight(), 1.0f)
351 Возвращает true
```

<a id="sym-1166129"></a>

## FBoneWeightsTestCreate::RunTest

Source/Runtime/AnimationCore/Private/Tests/BoneWeightsTests.cpp, строка 355 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FBoneWeightsTestCreate,"System.AnimationCore.BoneWeights.Create",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FBoneWeightsTestCreate::RunTest(const FString & Parameters)
```

AST · строки 355–409

```
357 Объявляет — using namespace UE::AnimationCore;
360 Объявляет — static const FBoneIndexType Bones[MaxInlineBoneWeightCount] = { 0, 1, 2, 3, 0, 0, 0, 0, 0, 0, 0, 0 };
361 Объявляет — static const uint16 Influences[MaxInlineBoneWeightCount] = { 65535, 8191, 16383, 32767, 0, 0, 0, 0, 0, 0, 0, 0 };
364 Объявляет — const TCHAR* Name = TEXT("FBoneWeights::Create[FSoftSkinVertex, Threshold]");
365 Объявляет — FBoneWeightsSettings S;
366 Вызывает S.SetWeightThreshold(0.20f)
367 Объявляет — FBoneWeights BW = FBoneWeights::Create(Bones, Influences, S);
369 Вызывает UTEST_EQUAL(Name, BW.Num(), 3)
370 Вызывает UTEST_EQUAL(Name, BW[2].GetBoneIndex(), 2)
373 Объявляет — const TCHAR* Name = TEXT("FBoneWeights::Create[FSoftSkinVertex, MaxWeights]");
374 Объявляет — FBoneWeightsSettings S;
375 Вызывает S.SetMaxWeightCount(2)
376 Объявляет — FBoneWeights BW = FBoneWeights::Create(Bones, Influences, S);
378 Вызывает UTEST_EQUAL(Name, BW.Num(), 2)
379 Вызывает UTEST_EQUAL(Name, BW[1].GetBoneIndex(), 3)
384 Объявляет — static const FBoneIndexType Bones[] = { 0, 1, 2, 3};
385 Объявляет — static const float Influences[] = { 1.0f, 0.125f, 0.25f, 0.5f};
387 Объявляет — static const int32 ArraySize = sizeof(Bones) / sizeof(Bones[0]);
390 Объявляет — const TCHAR* Name = TEXT("FBoneWeights::Create[Arrays, Threshold]");
391 Объявляет — FBoneWeightsSettings S;
392 Вызывает S.SetWeightThreshold(0.20f)
393 Объявляет — FBoneWeights BW = FBoneWeights::Create(Bones, Influences, ArraySize, S);
395 Вызывает UTEST_EQUAL(Name, BW.Num(), 3)
396 Вызывает UTEST_EQUAL(Name, BW[2].GetBoneIndex(), 2)
399 Объявляет — const TCHAR* Name = TEXT("FBoneWeights::Create[Arrays, MaxWeights]");
400 Объявляет — FBoneWeightsSettings S;
401 Вызывает S.SetMaxWeightCount(2)
402 Объявляет — FBoneWeights BW = FBoneWeights::Create(Bones, Influences, ArraySize, S);
404 Вызывает UTEST_EQUAL(Name, BW.Num(), 2)
405 Вызывает UTEST_EQUAL(Name, BW[1].GetBoneIndex(), 3)
408 Возвращает true
```

<a id="sym-1166130"></a>

## FSimpleWeight::FSimpleWeight

Source/Runtime/AnimationCore/Private/Tests/BoneWeightsTests.cpp, строка 413 · function

```
FSimpleWeight::FSimpleWeight(int Index,float Weight)
```

AST · строки 413–413

```
413 Инициализирует — : Index(Index), Weight(Weight)
413 Пустое тело функции.
```

<a id="sym-1166131"></a>

## CreateWeights

Source/Runtime/AnimationCore/Private/Tests/BoneWeightsTests.cpp, строка 418 · function

```
UE::AnimationCore::FBoneWeights CreateWeights(std::initializer_list<FSimpleWeight> InWeights)
```

AST · строки 418–436

```
422 Объявляет — using namespace UE::AnimationCore;
425 Объявляет — FBoneWeightsSettings S;
426 Вызывает S.SetNormalizeType(EBoneWeightNormalizeType::None)
428 Объявляет — TArray<FBoneWeight> BWS;
429 Вызывает BWS.Reserve(InWeights.size())
430 Перебор — for (const FSimpleWeight& SW : InWeights)
432   Вызывает BWS.Add(FBoneWeight(FBoneIndexType(SW.Index), SW.Weight))
435 Возвращает FBoneWeights::Create(BWS, S)
```

<a id="sym-1166132"></a>

## FBoneWeightsTestBlend::RunTest

Source/Runtime/AnimationCore/Private/Tests/BoneWeightsTests.cpp, строка 440 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FBoneWeightsTestBlend,"System.AnimationCore.BoneWeights.Blend",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FBoneWeightsTestBlend::RunTest(const FString & Parameters)
```

AST · строки 440–591

```
442 Объявляет — using namespace UE::AnimationCore;
445 Объявляет — const TCHAR* Name = TEXT("FBoneWeights::Blend[Both Empty]");
446 Объявляет — auto BWA = CreateWeights({});
447 Объявляет — auto BWB = CreateWeights({});
449 Объявляет — auto BW = FBoneWeights::Blend(BWA, BWB, 0.5f);
450 Вызывает UTEST_EQUAL(Name, BW.Num(), 0)
453 Объявляет — const TCHAR* Name = TEXT("FBoneWeights::Blend[One Empty]");
454 Объявляет — auto BW0 = CreateWeights({});
455 Объявляет — auto BW1 = CreateWeights({{0, 0.6f}});
456 Объявляет — auto BW2 = CreateWeights({ {1, 0.5f}, {2, 0.25f} });
458 Объявляет — auto BWA = FBoneWeights::Blend(BW0, BW1, 0.5f);
459 Вызывает UTEST_EQUAL(Name, BWA.Num(), 1)
461 Объявляет — auto BWB = FBoneWeights::Blend(BW2, BW0, 0.5f);
462 Вызывает UTEST_EQUAL(Name, BWB.Num(), 2)
467 Объявляет — const TCHAR* Name = TEXT("FBoneWeights::Blend[One Each, Disjoint]");
469 Объявляет — auto BW1 = CreateWeights({ {0, 0.6f} });
470 Объявляет — auto BW2 = CreateWeights({ {1, 0.4f} });
472 Объявляет — auto BW = FBoneWeights::Blend(BW1, BW2, 0.5f);
474 Вызывает UTEST_EQUAL(Name, BW.Num(), 2)
475 Вызывает UTEST_EQUAL(Name, BW[0].GetBoneIndex(), 0)
476 Вызывает UTEST_EQUAL(Name, BW[1].GetBoneIndex(), 1)
480 Объявляет — const TCHAR* Name = TEXT("FBoneWeights::Blend[One Each, Overlap]");
482 Объявляет — auto BW1 = CreateWeights({ {0, 0.9f} });
483 Объявляет — auto BW2 = CreateWeights({ {0, 0.1f} });
485 Объявляет — FBoneWeightsSettings SN;
486 Вызывает SN.SetNormalizeType(EBoneWeightNormalizeType::None)
487 Объявляет — auto BWN = FBoneWeights::Blend(BW1, BW2, 0.5f, SN);
490 Вызывает UTEST_EQUAL(Name, BWN.Num(), 1)
491 Вызывает UTEST_EQUAL(Name, BWN[0].GetWeight(), 0.5f)
493 Объявляет — FBoneWeightsSettings SA;
494 Вызывает SA.SetNormalizeType(EBoneWeightNormalizeType::Always)
495 Объявляет — auto BWA = FBoneWeights::Blend(BW1, BW2, 0.5f, SA);
498 Вызывает UTEST_EQUAL(Name, BWA.Num(), 1)
499 Вызывает UTEST_EQUAL(Name, BWA[0].GetWeight(), 1.0f)
503 Объявляет — const TCHAR* Name = TEXT("FBoneWeights::Blend[Two Each, One Overlap]");
505 Объявляет — auto BW1 = CreateWeights({ {0, 1.0f}, {1, 0.5f} });
506 Объявляет — auto BW2 = CreateWeights({ {1, 0.5f}, {2, 0.25f} });
508 Объявляет — FBoneWeightsSettings S;
509 Вызывает S.SetNormalizeType(EBoneWeightNormalizeType::None)
510 Вызывает S.SetBlendZeroInfluence(false)
512 Объявляет — auto BW = FBoneWeights::Blend(BW1, BW2, 0.5f, S);
514 Вызывает UTEST_EQUAL(Name, BW.Num(), 3)
515 Вызывает UTEST_EQUAL(Name, BW[0].GetBoneIndex(), 0)
516 Вызывает UTEST_EQUAL(Name, BW[0].GetWeight(), 1.0f)
517 Вызывает UTEST_EQUAL(Name, BW[1].GetBoneIndex(), 1)
518 Вызывает UTEST_EQUAL(Name, BW[1].GetWeight(), 0.5f)
519 Вызывает UTEST_EQUAL(Name, BW[2].GetBoneIndex(), 2)
520 Вызывает UTEST_EQUAL(Name, BW[2].GetWeight(), 0.25f)
522 Вызывает S.SetBlendZeroInfluence(true)
523 Записывает в BW значение FBoneWeights::Blend(BW1, BW2, 0.3f, S)
525 Вызывает UTEST_EQUAL(Name, BW.Num(), 3)
526 Вызывает UTEST_EQUAL(Name, BW[0].GetBoneIndex(), 0)
527 Вызывает UTEST_EQUAL(Name, BW[0].GetWeight(), 0.7f)
528 Вызывает UTEST_EQUAL(Name, BW[1].GetBoneIndex(), 1)
529 Вызывает UTEST_EQUAL(Name, BW[1].GetWeight(), 0.5f)
530 Вызывает UTEST_EQUAL(Name, BW[2].GetBoneIndex(), 2)
531 Вызывает UTEST_EQUAL(Name, BW[2].GetWeight(), 0.075f)
535 Объявляет — const TCHAR* Name = TEXT("FBoneWeights::Blend[Two/Three, Two Overlap]");
537 Объявляет — auto BW1 = CreateWeights({ {0, 1.0f}, {1, 0.5f} });
538 Объявляет — auto BW2 = CreateWeights({ {0, 0.5f}, {2, 0.5f}, {1, 0.25f} });
540 Объявляет — FBoneWeightsSettings S;
541 Вызывает S.SetNormalizeType(EBoneWeightNormalizeType::None)
542 Вызывает S.SetBlendZeroInfluence(false)
544 Объявляет — auto BW = FBoneWeights::Blend(BW1, BW2, 0.5f, S);
546 Вызывает UTEST_EQUAL(Name, BW.Num(), 3)
547 Вызывает UTEST_EQUAL(Name, BW[0].GetBoneIndex(), 0)
548 Вызывает UTEST_EQUAL(Name, BW[0].GetWeight(), 0.75f)
549 Вызывает UTEST_EQUAL(Name, BW[1].GetBoneIndex(), 2)
550 Вызывает UTEST_EQUAL(Name, BW[1].GetWeight(), 0.5f)
551 Вызывает UTEST_EQUAL(Name, BW[2].GetBoneIndex(), 1)
552 Вызывает UTEST_EQUAL(Name, BW[2].GetWeight(), 0.375f)
554 Вызывает S.SetBlendZeroInfluence(true)
556 Записывает в BW значение FBoneWeights::Blend(BW1, BW2, 0.5f, S)
558 Вызывает UTEST_EQUAL(Name, BW.Num(), 3)
559 Вызывает UTEST_EQUAL(Name, BW[0].GetBoneIndex(), 0)
560 Вызывает UTEST_EQUAL(Name, BW[0].GetWeight(), 0.75f)
561 Вызывает UTEST_EQUAL(Name, BW[1].GetBoneIndex(), 1)
562 Вызывает UTEST_EQUAL(Name, BW[1].GetWeight(), 0.375f)
563 Вызывает UTEST_EQUAL(Name, BW[2].GetBoneIndex(), 2)
564 Вызывает UTEST_EQUAL(Name, BW[2].GetWeight(), 0.25f)
568 Объявляет — const TCHAR* Name = TEXT("FBoneWeights::Blend[Barycentric, Two/Two/Three, Two Overlap]");
570 Объявляет — auto BW1 = CreateWeights({ {0, 1.0f}, {1, 0.5f} });
571 Объявляет — auto BW2 = CreateWeights({ {0, 0.5f}, {2, 0.5f} });
572 Объявляет — auto BW3 = CreateWeights({ {0, 0.5f}, {1, 0.5f}, {3, 0.1f} });
574 Объявляет — FBoneWeightsSettings S;
575 Вызывает S.SetNormalizeType(EBoneWeightNormalizeType::None)
576 Вызывает S.SetBlendZeroInfluence(true)
577 Объявляет — auto BW = FBoneWeights::Blend(BW1, BW2, BW3, 0.2f, 0.3f, 0.5f, S);
579 Вызывает UTEST_EQUAL(Name, BW.Num(), 4)
580 Вызывает UTEST_EQUAL(Name, BW[0].GetBoneIndex(), 0)
581 Вызывает UTEST_EQUAL(Name, BW[0].GetWeight(), 0.6f)
582 Вызывает UTEST_EQUAL(Name, BW[1].GetBoneIndex(), 1)
583 Вызывает UTEST_EQUAL(Name, BW[1].GetWeight(), 0.35f)
584 Вызывает UTEST_EQUAL(Name, BW[2].GetBoneIndex(), 2)
585 Вызывает UTEST_EQUAL(Name, BW[2].GetWeight(), 0.15f)
586 Вызывает UTEST_EQUAL(Name, BW[3].GetBoneIndex(), 3)
587 Вызывает UTEST_EQUAL(Name, BW[3].GetWeight(), 0.05f)
590 Возвращает true
```

<a id="sym-1166133"></a>

## AnimationCore::SolveTwoBoneIK

Source/Runtime/AnimationCore/Private/TwoBoneIK.cpp, строка 8 · function

```
void AnimationCore::SolveTwoBoneIK(FTransform & InOutRootTransform,FTransform & InOutJointTransform,FTransform & InOutEndTransform,const FVector & JointTarget,const FVector & Effector,bool bAllowStretching,double StartStretchRatio,double MaxStretchScale)
```

AST · строки 8–13

```
10 Объявляет — double LowerLimbLength = (InOutEndTransform.GetLocation() - InOutJointTransform.GetLocation()).Size();
11 Объявляет — double UpperLimbLength = (InOutJointTransform.GetLocation() - InOutRootTransform.GetLocation()).Size();
12 Вызывает SolveTwoBoneIK(InOutRootTransform, InOutJointTransform, InOutEndTransform, JointTarget, Effector, UpperLimbLength, LowerLimbLength, bAllowStretching, StartStretchRatio, MaxStretchScale)
```

<a id="sym-1166134"></a>

## AnimationCore::SolveTwoBoneIK

Source/Runtime/AnimationCore/Private/TwoBoneIK.cpp, строка 15 · function

```
void AnimationCore::SolveTwoBoneIK(FTransform & InOutRootTransform,FTransform & InOutJointTransform,FTransform & InOutEndTransform,const FVector & JointTarget,const FVector & Effector,double UpperLimbLength,double LowerLimbLength,bool bAllowStretching,double StartStretchRatio,double MaxStretchScale)
```

AST · строки 15–60

```
17 Объявляет — FVector OutJointPos, OutEndPos;
19 Объявляет — FVector RootPos = InOutRootTransform.GetLocation();
20 Объявляет — FVector JointPos = InOutJointTransform.GetLocation();
21 Объявляет — FVector EndPos = InOutEndTransform.GetLocation();
24 Вызывает AnimationCore::SolveTwoBoneIK(RootPos, JointPos, EndPos, JointTarget, Effector, OutJointPos, OutEndPos, UpperLimbLength, LowerLimbLength, bAllowStretching, StartStretchRatio, MaxStretchScale)
29 Объявляет — FVector const OldDir = (JointPos - RootPos).GetSafeNormal();
30 Объявляет — FVector const NewDir = (OutJointPos - RootPos).GetSafeNormal();
32 Объявляет — FQuat const DeltaRotation = FQuat::FindBetweenNormals(OldDir, NewDir);
34 Вызывает InOutRootTransform.SetRotation(DeltaRotation * InOutRootTransform.GetRotation())
36 Вызывает InOutRootTransform.SetTranslation(RootPos)
43 Объявляет — FVector const OldDir = (EndPos - JointPos).GetSafeNormal();
44 Объявляет — FVector const NewDir = (OutEndPos - OutJointPos).GetSafeNormal();
47 Объявляет — FQuat const DeltaRotation = FQuat::FindBetweenNormals(OldDir, NewDir);
49 Вызывает InOutJointTransform.SetRotation(DeltaRotation * InOutJointTransform.GetRotation())
51 Вызывает InOutJointTransform.SetTranslation(OutJointPos)
59 Вызывает InOutEndTransform.SetTranslation(OutEndPos)
```

<a id="sym-1166135"></a>

## AnimationCore::SolveTwoBoneIK

Source/Runtime/AnimationCore/Private/TwoBoneIK.cpp, строка 62 · function

```
void AnimationCore::SolveTwoBoneIK(const FVector & RootPos,const FVector & JointPos,const FVector & EndPos,const FVector & JointTarget,const FVector & Effector,FVector & OutJointPos,FVector & OutEndPos,bool bAllowStretching,double StartStretchRatio,double MaxStretchScale)
```

AST · строки 62–68

```
64 Объявляет — const double LowerLimbLength = (EndPos - JointPos).Size();
65 Объявляет — const double UpperLimbLength = (JointPos - RootPos).Size();
67 Вызывает SolveTwoBoneIK(RootPos, JointPos, EndPos, JointTarget, Effector, OutJointPos, OutEndPos, UpperLimbLength, LowerLimbLength, bAllowStretching, StartStretchRatio, MaxStretchScale)
```

<a id="sym-1166136"></a>

## AnimationCore::SolveTwoBoneIK

Source/Runtime/AnimationCore/Private/TwoBoneIK.cpp, строка 70 · function

```
void AnimationCore::SolveTwoBoneIK(const FVector & RootPos,const FVector & JointPos,const FVector & EndPos,const FVector & JointTarget,const FVector & Effector,FVector & OutJointPos,FVector & OutEndPos,double UpperLimbLength,double LowerLimbLength,bool bAllowStretching,double StartStretchRatio,double MaxStretchScale)
```

AST · строки 70–185

```
73 Объявляет — FVector DesiredPos = Effector;
74 Объявляет — FVector DesiredDelta = DesiredPos - RootPos;
75 Объявляет — double DesiredLength = DesiredDelta.Size();
79 Объявляет — double MaxLimbLength = LowerLimbLength + UpperLimbLength;
82 Объявляет — FVector DesiredDir;
83 Если (DesiredLength < DOUBLE_KINDA_SMALL_NUMBER)
85   Записывает в DesiredLength значение DOUBLE_KINDA_SMALL_NUMBER
86   Записывает в DesiredDir значение FVector(1, 0, 0)
88 Иначе
90   Записывает в DesiredDir значение DesiredDelta.GetSafeNormal()
94 Объявляет — FVector JointTargetDelta = JointTarget - RootPos;
95 Объявляет — const double JointTargetLengthSqr = JointTargetDelta.SizeSquared();
98 Объявляет — FVector JointPlaneNormal, JointBendDir;
99 Если (JointTargetLengthSqr < FMath::Square(DOUBLE_KINDA_SMALL_NUMBER))
101   Записывает в JointBendDir значение FVector(0, 1, 0)
102   Записывает в JointPlaneNormal значение FVector(0, 0, 1)
104 Иначе
106   Записывает в JointPlaneNormal значение DesiredDir ^ JointTargetDelta
110   Если (JointPlaneNormal.SizeSquared() < FMath::Square(DOUBLE_KINDA_SMALL_NUMBER))
112     Вызывает DesiredDir.FindBestAxisVectors(JointPlaneNormal, JointBendDir)
114   Иначе
116     Вызывает JointPlaneNormal.Normalize()
120     Записывает в JointBendDir значение JointTargetDelta - ((JointTargetDelta | DesiredDir) * DesiredDir)
121     Вызывает JointBendDir.Normalize()
127 Если (bAllowStretching)
129   Объявляет — const double ScaleRange = MaxStretchScale - StartStretchRatio;
130   Если (ScaleRange > DOUBLE_KINDA_SMALL_NUMBER && MaxLimbLength > DOUBLE_KINDA_SMALL_NUMBER)
132     Объявляет — const double ReachRatio = DesiredLength / MaxLimbLength;
133     Объявляет — const double ScalingFactor = (MaxStretchScale - 1.0) * FMath::Clamp((ReachRatio - StartStretchRatio) / ScaleRange, 0.0, 1.0);
134     Если (ScalingFactor > DOUBLE_KINDA_SMALL_NUMBER)
136       Обновляет LowerLimbLength операцией *= с (1.0 + ScalingFactor)
137       Обновляет UpperLimbLength операцией *= с (1.0 + ScalingFactor)
138       Обновляет MaxLimbLength операцией *= с (1.0 + ScalingFactor)
143 Записывает в OutEndPos значение DesiredPos
144 Записывает в OutJointPos значение JointPos
147 Если (DesiredLength >= MaxLimbLength)
149   Записывает в OutEndPos значение RootPos + (MaxLimbLength * DesiredDir)
150   Записывает в OutJointPos значение RootPos + (UpperLimbLength * DesiredDir)
152 Иначе
156   Объявляет — const double TwoAB = 2.0 * UpperLimbLength * DesiredLength;
158   Объявляет — const double CosAngle = (TwoAB != 0.0) ? ((UpperLimbLength*UpperLimbLength) + (DesiredLength*DesiredLength) - (LowerLimbLength*LowerLimbLength)) / TwoAB : 0.0;
161   Объявляет — const bool bReverseUpperBone = (CosAngle < 0.0);
165   Объявляет — const double Angle = FMath::Acos(CosAngle);
169   Объявляет — const double JointLineDist = UpperLimbLength * FMath::Sin(Angle);
173   Объявляет — const double ProjJointDistSqr = (UpperLimbLength*UpperLimbLength) - (JointLineDist*JointLineDist);
176   Объявляет — double ProjJointDist = (ProjJointDistSqr > 0.0) ? FMath::Sqrt(ProjJointDistSqr) : 0.0;
177   Если (bReverseUpperBone)
179     Обновляет ProjJointDist операцией *= с -1.f
183   Записывает в OutJointPos значение RootPos + (ProjJointDist * DesiredDir) + (JointLineDist * JointBendDir)
```

<a id="sym-1166137"></a>

## AnimationCore::ConstrainAngularRangeUsingEuler

Source/Runtime/AnimationCore/Public/AngularLimit.h, строка 17 · prototype

```
bool AnimationCore::ConstrainAngularRangeUsingEuler(FQuat & InOutQuatRotation,const FQuat & InRefRotation,const FVector & InLimitMinDegrees,const FVector & InLimitMaxDegrees)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166079)

<a id="sym-1166138"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AnimationCore/Public/AnimationCore.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAnimationCore,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1166139"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/AnimationCore/Public/AnimationCoreLibrary.h, строка 22 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FTransform,FGetGlobalTransform,FName)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FTransform,FGetGlobalTransform,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1166140"></a>

## AnimationCore::SolveConstraints

Source/Runtime/AnimationCore/Public/AnimationCoreLibrary.h, строка 36 · prototype

```
FTransform AnimationCore::SolveConstraints(const FTransform & CurrentTransform,const FTransform & BaseTransform,const TArray<FTransformConstraint> & Constraints,const FGetGlobalTransform & OnGetGlobalTransform)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166083)

Комментарий исходника

```
Resolve Constraints based on input constraints data and current transform

@param	CurrentTransform		Current transform, based on BaseTransform
@param	BaseTransform			Base transform of the current transform, where Constraint transform would be converted
@param	Constraints				List of constraints to be used by this transform 
@param	OnGetGlobalTransform	Delegate to get transform data for constraints

@return resolved transform
```

<a id="sym-1166141"></a>

## AnimationCore::SolveConstraints

Source/Runtime/AnimationCore/Public/AnimationCoreLibrary.h, строка 46 · prototype

```
FTransform AnimationCore::SolveConstraints(const FTransform & CurrentTransform,const FTransform & CurrentParentTransform,const TArray<FConstraintData> & Constraints)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166085)

Комментарий исходника

```
Resolve Constraints based on input constraints data and current transform

@param	CurrentTransform		Current transform, based on BaseTransform
@param	BaseTransform			Base transform of the current transform, where Constraint transform would be converted
@param	Constraints				List of constraints - should contains latest transform

@return resolved transform
```

<a id="sym-1166142"></a>

## AnimationCore::SolveAim

Source/Runtime/AnimationCore/Public/AnimationCoreLibrary.h, строка 61 · prototype

```
FQuat AnimationCore::SolveAim(const FTransform & CurrentTransform,const FVector & TargetPosition,const FVector & AimVector,bool bUseUpVector=false,const FVector & UpVector=FVector::UpVector,float AimClampInDegree=0.f)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166084)

Комментарий исходника

```
Aim solver

This solves new transform that aims at the target based on inputs

@param	CurrentTransform	Current Transform
@param	TargetPosition		Target to look at
@param	AimVector			Aim vector in Current Transform
@param	bUseUpVector		Whether or not to use Up vector
@param	UpVector			Up Vector in Current Transform if bUseUpVector is true
@param	AimClampInDegree	Clamp cone around the AimVector

@return  Delta Rotation to turn
```

<a id="sym-1166143"></a>

## AnimationCore::QuatFromEuler

Source/Runtime/AnimationCore/Public/AnimationCoreLibrary.h, строка 67 · prototype

```
FQuat AnimationCore::QuatFromEuler(const FVector & XYZAnglesInDegrees,EEulerRotationOrder RotationOrderr=EEulerRotationOrder::ZYX,bool bUseUEHandyness=false)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166086)

Комментарий исходника

```
Converts a euler rotation represented by a vector of rotations in degrees and a rotation order to a quaternion
bUseUEHandyness If True will use UE handyness with right handed X and Y angles left handed Z, if False all are left handed
```

<a id="sym-1166144"></a>

## AnimationCore::EulerFromQuat

Source/Runtime/AnimationCore/Public/AnimationCoreLibrary.h, строка 73 · prototype

```
FVector AnimationCore::EulerFromQuat(const FQuat & Rotation,EEulerRotationOrder RotationOrder=EEulerRotationOrder::ZYX,bool bUseUEHandyness=false)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166087)

Комментарий исходника

```
Converts a quaternion to a euler rotation represented by a vector of rotations in degrees and a rotation order
bUseUEHandyness If True will use UE handyness with right handed X and Y angles left handed Z, if False all are left handed
```

<a id="sym-1166145"></a>

## AnimationCore::ChangeEulerRotationOrder

Source/Runtime/AnimationCore/Public/AnimationCoreLibrary.h, строка 78 · prototype

```
FVector AnimationCore::ChangeEulerRotationOrder(const FVector & XYZAnglesInDegrees,EEulerRotationOrder SourceRotationOrder,EEulerRotationOrder TargetRotationOrder,bool bUseUEHandyness=false)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166088)

Комментарий исходника

```
Converts a euler rotation from one rotation order to another
```

<a id="sym-1166146"></a>

## UAnimationDataSourceRegistry::RegisterDataSource

Source/Runtime/AnimationCore/Public/AnimationDataSource.h, строка 34 · prototype

```
bool UAnimationDataSourceRegistry::RegisterDataSource(const FName & InName,UObject * InDataSource)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166109)

Комментарий исходника

```
Registers a new data source under a given name.
Returns false in case the data source has already been registered.

@param InName         The name to register the data source under
@param InDataSource   The data source to register
@return true if succeeded
```

<a id="sym-1166147"></a>

## UAnimationDataSourceRegistry::UnregisterDataSource

Source/Runtime/AnimationCore/Public/AnimationDataSource.h, строка 43 · prototype

```
bool UAnimationDataSourceRegistry::UnregisterDataSource(const FName & InName)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166110)

Комментарий исходника

```
Unregisters / removes an existing data source under a given name.
Returns false in case the data source has already been unregistered.

@param InName The name of the data source to remove
@return true if succeeded
```

<a id="sym-1166148"></a>

## UAnimationDataSourceRegistry::ContainsSource

Source/Runtime/AnimationCore/Public/AnimationDataSource.h, строка 51 · prototype

```
bool UAnimationDataSourceRegistry::ContainsSource(const FName & InName) const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166111)

Комментарий исходника

```
Returns true if this registry contains a source with the given name

@param InName The name of the data source to look up.
@return true if a source with the given name exists
```

<a id="sym-1166149"></a>

## UAnimationDataSourceRegistry::RequestSource

Source/Runtime/AnimationCore/Public/AnimationDataSource.h, строка 60 · prototype

```
UObject * UAnimationDataSourceRegistry::RequestSource(const FName & InName,UClass * InExpectedClass) const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166112)

Комментарий исходника

```
Returns a given data source and cast it to the expected class.

@param InName The name of the data source to look up.
@param InExpectedClass The class expected from the data source
@return The requested data source
```

<a id="sym-1166150"></a>

## UAnimationDataSourceRegistry::RequestSource

Source/Runtime/AnimationCore/Public/AnimationDataSource.h, строка 69 · function

```
T * UAnimationDataSourceRegistry::RequestSource(const FName & InName) const
```

AST · строки 69–77

```
71 Объявляет — UObject* DataSource = RequestSource(InName, T::StaticClass());
72 Если (DataSource == nullptr)
74   Возвращает nullptr
76 Возвращает Cast<T>(DataSource)
```

<a id="sym-1166151"></a>

## UAnimationDataSourceRegistry::ClearInvalidDataSource

Source/Runtime/AnimationCore/Public/AnimationDataSource.h, строка 85 · prototype

```
void UAnimationDataSourceRegistry::ClearInvalidDataSource()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166113)

Комментарий исходника

```
Clear Invalid Data Sources that are GC-ed
```

<a id="sym-1166152"></a>

## FBoneIndexBase::FBoneIndexBase

Source/Runtime/AnimationCore/Public/BoneIndices.h, строка 15 · function

```
FBoneIndexBase::FBoneIndexBase()
```

AST · строки 15–15

```
15 Инициализирует — : BoneIndex(INDEX_NONE)
15 Пустое тело функции.
```

<a id="sym-1166153"></a>

## FBoneIndexBase::GetInt

Source/Runtime/AnimationCore/Public/BoneIndices.h, строка 17 · function

```
int32 FBoneIndexBase::GetInt() const
```

AST · строки 17–17

```
17 Возвращает BoneIndex
```

<a id="sym-1166154"></a>

## FBoneIndexBase::GetBoneIndex

Source/Runtime/AnimationCore/Public/BoneIndices.h, строка 18 · function

```
FBoneIndexType FBoneIndexBase::GetBoneIndex() const
```

AST · строки 18–18

```
18 Возвращает static_cast<FBoneIndexType>(BoneIndex)
```

<a id="sym-1166155"></a>

## FBoneIndexBase::IsRootBone

Source/Runtime/AnimationCore/Public/BoneIndices.h, строка 20 · function

```
bool FBoneIndexBase::IsRootBone() const
```

Результат определяет оператор == для левого операнда BoneIndex и правого операнда 0.

AST · строки 20–20

```
20 Возвращает BoneIndex == 0
```

<a id="sym-1166156"></a>

## FBoneIndexBase::IsValid

Source/Runtime/AnimationCore/Public/BoneIndices.h, строка 22 · function

```
bool FBoneIndexBase::IsValid() const
```

Результат определяет оператор != для левого операнда BoneIndex и правого операнда INDEX_NONE.

AST · строки 22–22

```
22 Возвращает BoneIndex != INDEX_NONE
```

<a id="sym-1166157"></a>

## FBoneIndexBase::operator int32

Source/Runtime/AnimationCore/Public/BoneIndices.h, строка 24 · function

```
FBoneIndexBase::operator int32() const
```

Границы Ctags · строки 24–24

```
24 Возвращает BoneIndex
```

<a id="sym-1166158"></a>

## FBoneIndexBase::operator bool

Source/Runtime/AnimationCore/Public/BoneIndices.h, строка 26 · function

```
FBoneIndexBase::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 26–26

```
26 Возвращает IsValid()
```

<a id="sym-1166159"></a>

## GetTypeHash

Source/Runtime/AnimationCore/Public/BoneIndices.h, строка 28 · function

```
uint32 GetTypeHash(const FBoneIndexBase & Index)
```

Возвращает результат GetTypeHash с аргументами Index.BoneIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает GetTypeHash(Index.BoneIndex)
```

<a id="sym-1166160"></a>

## GetIntFromComp

Source/Runtime/AnimationCore/Public/BoneIndices.h, строка 34 · function

```
int32 GetIntFromComp(const int32 InComp)
```

AST · строки 34–37

```
36 Возвращает InComp
```

<a id="sym-1166161"></a>

## GetIntFromComp

Source/Runtime/AnimationCore/Public/BoneIndices.h, строка 39 · function

```
int32 GetIntFromComp(const FBoneIndexBase & InComp)
```

Возвращает результат InComp.GetInt без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает InComp.GetInt()
```

<a id="sym-1166162"></a>

## FCompactPoseBoneIndex::FCompactPoseBoneIndex

Source/Runtime/AnimationCore/Public/BoneIndices.h, строка 69 · prototype

```
FCompactPoseBoneIndex::FCompactPoseBoneIndex()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1166163"></a>

## FCompactPoseBoneIndex::FCompactPoseBoneIndex

Source/Runtime/AnimationCore/Public/BoneIndices.h, строка 70 · function

```
FCompactPoseBoneIndex::FCompactPoseBoneIndex(int32 InBoneIndex)
```

Выполняет присваивание BoneIndex из InBoneIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–70

```
70 Записывает в BoneIndex значение InBoneIndex
```

<a id="sym-1166164"></a>

## FCompactPoseBoneIndex::FCompactPoseBoneIndex

Source/Runtime/AnimationCore/Public/BoneIndices.h, строка 71 · function

```
FCompactPoseBoneIndex::FCompactPoseBoneIndex(FBoneIndexType InBoneIndex)
```

AST · строки 71–71

```
71 Записывает в BoneIndex значение (InBoneIndex != INVALID_BONE_INDEX) ? InBoneIndex : INDEX_NONE
```

<a id="sym-1166165"></a>

## FMeshPoseBoneIndex::FMeshPoseBoneIndex

Source/Runtime/AnimationCore/Public/BoneIndices.h, строка 79 · prototype

```
FMeshPoseBoneIndex::FMeshPoseBoneIndex()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1166166"></a>

## FMeshPoseBoneIndex::FMeshPoseBoneIndex

Source/Runtime/AnimationCore/Public/BoneIndices.h, строка 80 · function

```
FMeshPoseBoneIndex::FMeshPoseBoneIndex(int32 InBoneIndex)
```

Выполняет присваивание BoneIndex из InBoneIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–80

```
80 Записывает в BoneIndex значение InBoneIndex
```

<a id="sym-1166167"></a>

## FMeshPoseBoneIndex::FMeshPoseBoneIndex

Source/Runtime/AnimationCore/Public/BoneIndices.h, строка 81 · function

```
FMeshPoseBoneIndex::FMeshPoseBoneIndex(FBoneIndexType InBoneIndex)
```

AST · строки 81–81

```
81 Записывает в BoneIndex значение (InBoneIndex != INVALID_BONE_INDEX) ? InBoneIndex : INDEX_NONE
```

<a id="sym-1166168"></a>

## FSkeletonPoseBoneIndex::FSkeletonPoseBoneIndex

Source/Runtime/AnimationCore/Public/BoneIndices.h, строка 89 · prototype

```
FSkeletonPoseBoneIndex::FSkeletonPoseBoneIndex()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1166169"></a>

## FSkeletonPoseBoneIndex::FSkeletonPoseBoneIndex

Source/Runtime/AnimationCore/Public/BoneIndices.h, строка 90 · function

```
FSkeletonPoseBoneIndex::FSkeletonPoseBoneIndex(int32 InBoneIndex)
```

Выполняет присваивание BoneIndex из InBoneIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–90

```
90 Записывает в BoneIndex значение InBoneIndex
```

<a id="sym-1166170"></a>

## FSkeletonPoseBoneIndex::FSkeletonPoseBoneIndex

Source/Runtime/AnimationCore/Public/BoneIndices.h, строка 91 · function

```
FSkeletonPoseBoneIndex::FSkeletonPoseBoneIndex(FBoneIndexType InBoneIndex)
```

AST · строки 91–91

```
91 Записывает в BoneIndex значение (InBoneIndex != INVALID_BONE_INDEX) ? InBoneIndex : INDEX_NONE
```

<a id="sym-1166171"></a>

## TCompactPoseBoneIndexMapKeyFuncs::GetSetKey

Source/Runtime/AnimationCore/Public/BoneIndices.h, строка 98 · function

```
FCompactPoseBoneIndex TCompactPoseBoneIndexMapKeyFuncs::GetSetKey(TPair<FCompactPoseBoneIndex,ValueType> const & Element)
```

AST · строки 98–98

```
98 Возвращает Element.Key
```

<a id="sym-1166172"></a>

## TCompactPoseBoneIndexMapKeyFuncs::GetKeyHash

Source/Runtime/AnimationCore/Public/BoneIndices.h, строка 99 · function

```
uint32 TCompactPoseBoneIndexMapKeyFuncs::GetKeyHash(FCompactPoseBoneIndex const & Key)
```

AST · строки 99–99

```
99 Возвращает GetTypeHash(Key.GetInt())
```

<a id="sym-1166173"></a>

## TCompactPoseBoneIndexMapKeyFuncs::Matches

Source/Runtime/AnimationCore/Public/BoneIndices.h, строка 100 · function

```
bool TCompactPoseBoneIndexMapKeyFuncs::Matches(FCompactPoseBoneIndex const & A,FCompactPoseBoneIndex const & B)
```

AST · строки 100–100

```
100 Возвращает (A.GetInt() == B.GetInt())
```

<a id="sym-1166174"></a>

## UE::AnimationCore::FBoneWeight::operator ==

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 54 · function

```
bool UE::AnimationCore::FBoneWeight::operator ==(const FBoneWeight & InBoneWeight) const
```

AST · строки 54–57

```
56 Возвращает BoneIndex == InBoneWeight.BoneIndex && RawWeight == InBoneWeight.RawWeight
```

<a id="sym-1166175"></a>

## UE::AnimationCore::FBoneWeight::operator !=

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 63 · function

```
bool UE::AnimationCore::FBoneWeight::operator !=(const FBoneWeight & InBoneWeight) const
```

AST · строки 63–66

```
65 Возвращает BoneIndex != InBoneWeight.BoneIndex || RawWeight != InBoneWeight.RawWeight
```

<a id="sym-1166176"></a>

## UE::AnimationCore::FBoneWeight::GetMaxRawWeight

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 71 · function

```
uint16 UE::AnimationCore::FBoneWeight::GetMaxRawWeight()
```

AST · строки 71–74

```
73 Возвращает TNumericLimits<uint16>::Max()
```

<a id="sym-1166177"></a>

## UE::AnimationCore::FBoneWeight::DescSortByWeightPredicate

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 77 · function

```
bool UE::AnimationCore::FBoneWeight::DescSortByWeightPredicate(const FBoneWeight & A,const FBoneWeight & B)
```

AST · строки 77–80

```
79 Возвращает A.GetRawWeight() > B.GetRawWeight()
```

<a id="sym-1166178"></a>

## UE::AnimationCore::FBoneWeight::FBoneWeight

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 83 · prototype

```
UE::AnimationCore::FBoneWeight::FBoneWeight()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1166179"></a>

## UE::AnimationCore::FBoneWeight::FBoneWeight

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 89 · function

```
UE::AnimationCore::FBoneWeight::FBoneWeight(FBoneIndexType InBoneIndex,uint8 InWeight)
```

AST · строки 89–93

```
90 Инициализирует — : BoneIndex(InBoneIndex)
92 Записывает в RawWeight значение uint16( (InWeight << 8) | InWeight )
```

<a id="sym-1166180"></a>

## UE::AnimationCore::FBoneWeight::FBoneWeight

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 99 · function

```
UE::AnimationCore::FBoneWeight::FBoneWeight(FBoneIndexType InBoneIndex,uint16 InRawWeight)
```

AST · строки 99–102

```
100 Инициализирует — : BoneIndex(InBoneIndex), RawWeight(InRawWeight)
101 Пустое тело функции.
```

<a id="sym-1166181"></a>

## UE::AnimationCore::FBoneWeight::FBoneWeight

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 108 · function

```
UE::AnimationCore::FBoneWeight::FBoneWeight(FBoneIndexType InBoneIndex,float InWeight)
```

AST · строки 108–112

```
109 Инициализирует — : BoneIndex(InBoneIndex)
111 Вызывает SetWeight(InWeight)
```

<a id="sym-1166182"></a>

## UE::AnimationCore::FBoneWeight::SetBoneIndex

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 117 · function

```
void UE::AnimationCore::FBoneWeight::SetBoneIndex(FBoneIndexType InBoneIndex)
```

Выполняет присваивание BoneIndex из InBoneIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–120

```
119 Записывает в BoneIndex значение InBoneIndex
```

<a id="sym-1166183"></a>

## UE::AnimationCore::FBoneWeight::GetBoneIndex

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 125 · function

```
FBoneIndexType UE::AnimationCore::FBoneWeight::GetBoneIndex() const
```

AST · строки 125–128

```
127 Возвращает BoneIndex
```

<a id="sym-1166184"></a>

## UE::AnimationCore::FBoneWeight::SetWeight

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 134 · function

```
void UE::AnimationCore::FBoneWeight::SetWeight(float InWeight)
```

AST · строки 134–138

```
136 Записывает в InWeight значение FMath::Clamp(InWeight, 0.0f, 1.0f)
137 Записывает в RawWeight значение static_cast<uint16>(InWeight * static_cast<float>(GetMaxRawWeight()) + 0.5f)
```

<a id="sym-1166185"></a>

## UE::AnimationCore::FBoneWeight::GetWeight

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 143 · function

```
float UE::AnimationCore::FBoneWeight::GetWeight() const
```

AST · строки 143–146

```
145 Возвращает RawWeight / static_cast<float>(GetMaxRawWeight())
```

<a id="sym-1166186"></a>

## UE::AnimationCore::FBoneWeight::SetRawWeight

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 151 · function

```
void UE::AnimationCore::FBoneWeight::SetRawWeight(const uint16 InRawWeight)
```

Выполняет присваивание RawWeight из InRawWeight. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 151–154

```
153 Записывает в RawWeight значение InRawWeight
```

<a id="sym-1166187"></a>

## UE::AnimationCore::FBoneWeight::GetRawWeight

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 160 · function

```
uint16 UE::AnimationCore::FBoneWeight::GetRawWeight() const
```

AST · строки 160–163

```
162 Возвращает RawWeight
```

<a id="sym-1166188"></a>

## UE::AnimationCore::FBoneWeight::Serialize

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 165 · function

```
void UE::AnimationCore::FBoneWeight::Serialize(FArchive & InArchive)
```

AST · строки 165–169

```
167 Операция — InArchive << BoneIndex
168 Операция — InArchive << RawWeight
```

<a id="sym-1166189"></a>

## UE::AnimationCore::FBoneWeight::GetTypeHash

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 172 · function

```
uint32 UE::AnimationCore::FBoneWeight::GetTypeHash() const
```

AST · строки 172–175

```
174 Возвращает HashCombine(::GetTypeHash(static_cast<uint16>(BoneIndex)), ::GetTypeHash(RawWeight))
```

<a id="sym-1166190"></a>

## UE::AnimationCore::FBoneWeight::ToString

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 180 · function

```
FString UE::AnimationCore::FBoneWeight::ToString() const
```

AST · строки 180–183

```
182 Возвращает FString::Printf(TEXT("<%d, %g>"), BoneIndex, GetWeight())
```

<a id="sym-1166191"></a>

## UE::AnimationCore::FBoneWeight::ToInt32

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 189 · function

```
int32 UE::AnimationCore::FBoneWeight::ToInt32() const
```

AST · строки 189–192

```
191 Возвращает static_cast<int32>(static_cast<uint16>(BoneIndex) << 16 | RawWeight)
```

<a id="sym-1166192"></a>

## UE::AnimationCore::FBoneWeight::FromInt32

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 197 · function

```
FBoneWeight UE::AnimationCore::FBoneWeight::FromInt32(int32 InBoneWeight)
```

AST · строки 197–203

```
199 Объявляет — FBoneWeight BW;
200 Записывает в BW.RawWeight значение static_cast<uint16>(static_cast<uint32>(InBoneWeight) & 0xFFFFU)
201 Записывает в BW.BoneIndex значение static_cast<FBoneIndexType>(static_cast<uint32>(InBoneWeight) >> 16)
202 Возвращает BW
```

<a id="sym-1166193"></a>

## UE::AnimationCore::FBoneWeightsSettings::FBoneWeightsSettings

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 231 · prototype

```
UE::AnimationCore::FBoneWeightsSettings::FBoneWeightsSettings()
```

Явное объявление · строки 231–231

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1166194"></a>

## UE::AnimationCore::FBoneWeightsSettings::SetNormalizeType

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 234 · function

```
FBoneWeightsSettings & UE::AnimationCore::FBoneWeightsSettings::SetNormalizeType(EBoneWeightNormalizeType InNormalizeType)
```

Границы Ctags · строки 234–238

```
236 Записывает в NormalizeType значение InNormalizeType
237 Возвращает *this
```

<a id="sym-1166195"></a>

## UE::AnimationCore::FBoneWeightsSettings::GetNormalizeType

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 241 · function

```
EBoneWeightNormalizeType UE::AnimationCore::FBoneWeightsSettings::GetNormalizeType() const
```

AST · строки 241–241

```
241 Возвращает NormalizeType
```

<a id="sym-1166196"></a>

## UE::AnimationCore::FBoneWeightsSettings::SetMaxWeightCount

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 246 · function

```
FBoneWeightsSettings & UE::AnimationCore::FBoneWeightsSettings::SetMaxWeightCount(int32 InMaxWeightCount)
```

Границы Ctags · строки 246–250

```
248 Записывает в MaxWeightCount значение FMath::Max(1, InMaxWeightCount)
249 Возвращает *this
```

<a id="sym-1166197"></a>

## UE::AnimationCore::FBoneWeightsSettings::GetMaxWeightCount

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 253 · function

```
int32 UE::AnimationCore::FBoneWeightsSettings::GetMaxWeightCount() const
```

AST · строки 253–253

```
253 Возвращает MaxWeightCount
```

<a id="sym-1166198"></a>

## UE::AnimationCore::FBoneWeightsSettings::SetWeightThreshold

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 260 · function

```
FBoneWeightsSettings & UE::AnimationCore::FBoneWeightsSettings::SetWeightThreshold(float InWeightThreshold)
```

Границы Ctags · строки 260–266

```
262 Записывает в InWeightThreshold значение FMath::Clamp(InWeightThreshold, 0.0f, 1.0f)
263 Записывает в WeightThreshold значение static_cast<uint16>(InWeightThreshold * FBoneWeight::GetMaxRawWeight() + 0.5f)
264 Записывает в WeightThreshold значение FMath::Max(WeightThreshold, static_cast<uint16>(1))
265 Возвращает *this
```

<a id="sym-1166199"></a>

## UE::AnimationCore::FBoneWeightsSettings::GetWeightThreshold

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 269 · function

```
float UE::AnimationCore::FBoneWeightsSettings::GetWeightThreshold() const
```

AST · строки 269–272

```
271 Возвращает WeightThreshold / static_cast<float>(TNumericLimits<uint16>::Max())
```

<a id="sym-1166200"></a>

## UE::AnimationCore::FBoneWeightsSettings::GetRawWeightThreshold

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 277 · function

```
uint16 UE::AnimationCore::FBoneWeightsSettings::GetRawWeightThreshold() const
```

AST · строки 277–280

```
279 Возвращает WeightThreshold
```

<a id="sym-1166201"></a>

## UE::AnimationCore::FBoneWeightsSettings::SetDefaultBoneIndex

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 284 · function

```
void UE::AnimationCore::FBoneWeightsSettings::SetDefaultBoneIndex(FBoneIndexType InBoneIndex)
```

AST · строки 284–288

```
286 Записывает в DefaultBoneIndex значение InBoneIndex
287 Записывает в bHasDefaultBoneIndex значение true
```

<a id="sym-1166202"></a>

## UE::AnimationCore::FBoneWeightsSettings::GetDefaultBoneIndex

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 293 · function

```
FBoneIndexType UE::AnimationCore::FBoneWeightsSettings::GetDefaultBoneIndex() const
```

AST · строки 293–296

```
295 Возвращает DefaultBoneIndex
```

<a id="sym-1166203"></a>

## UE::AnimationCore::FBoneWeightsSettings::ClearDefaultBoneIndex

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 300 · function

```
void UE::AnimationCore::FBoneWeightsSettings::ClearDefaultBoneIndex()
```

Выполняет присваивание bHasDefaultBoneIndex из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 300–303

```
302 Записывает в bHasDefaultBoneIndex значение false
```

<a id="sym-1166204"></a>

## UE::AnimationCore::FBoneWeightsSettings::HasDefaultBoneIndex

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 307 · function

```
bool UE::AnimationCore::FBoneWeightsSettings::HasDefaultBoneIndex() const
```

AST · строки 307–310

```
309 Возвращает bHasDefaultBoneIndex
```

<a id="sym-1166205"></a>

## UE::AnimationCore::FBoneWeightsSettings::SetBlendZeroInfluence

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 316 · function

```
void UE::AnimationCore::FBoneWeightsSettings::SetBlendZeroInfluence(bool bInBlendZeroInfluence)
```

Выполняет присваивание bBlendZeroInfluence из bInBlendZeroInfluence. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 316–319

```
318 Записывает в bBlendZeroInfluence значение bInBlendZeroInfluence
```

<a id="sym-1166206"></a>

## UE::AnimationCore::FBoneWeightsSettings::GetBlendZeroInfluence

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 323 · function

```
bool UE::AnimationCore::FBoneWeightsSettings::GetBlendZeroInfluence() const
```

AST · строки 323–326

```
325 Возвращает bBlendZeroInfluence
```

<a id="sym-1166207"></a>

## UE::AnimationCore::FBoneWeightNullAdapter::SetNum

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 347 · function

```
void UE::AnimationCore::FBoneWeightNullAdapter::SetNum(ContainerType & InContainer,int32 InNum)
```

AST · строки 347–349

```
348 Пустое тело функции.
```

<a id="sym-1166208"></a>

## UE::AnimationCore::FBoneWeightNullAdapter::Num

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 351 · function

```
int32 UE::AnimationCore::FBoneWeightNullAdapter::Num(const ContainerType & InContainer)
```

AST · строки 351–354

```
353 Возвращает INDEX_NONE
```

<a id="sym-1166209"></a>

## UE::AnimationCore::FBoneWeightNullAdapter::Get

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 356 · function

```
FBoneWeight UE::AnimationCore::FBoneWeightNullAdapter::Get(const ContainerType & InContainer,int32 InIndex)
```

AST · строки 356–359

```
358 Возвращает {}
```

<a id="sym-1166210"></a>

## UE::AnimationCore::FBoneWeightNullAdapter::Set

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 361 · function

```
void UE::AnimationCore::FBoneWeightNullAdapter::Set(ContainerType & InContainer,int32 InIndex,FBoneWeight InBoneWeight)
```

AST · строки 361–363

```
362 Пустое тело функции.
```

<a id="sym-1166211"></a>

## UE::AnimationCore::FBoneWeightNullAdapter::Add

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 365 · function

```
void UE::AnimationCore::FBoneWeightNullAdapter::Add(ContainerType & InContainer,FBoneWeight InBoneWeight)
```

AST · строки 365–367

```
366 Пустое тело функции.
```

<a id="sym-1166212"></a>

## UE::AnimationCore::FBoneWeightNullAdapter::Remove

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 369 · function

```
void UE::AnimationCore::FBoneWeightNullAdapter::Remove(ContainerType & InContainer,int32 InIndex)
```

AST · строки 369–371

```
370 Пустое тело функции.
```

<a id="sym-1166213"></a>

## UE::AnimationCore::FBoneWeightNullAdapter::Sort

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 374 · function

```
void UE::AnimationCore::FBoneWeightNullAdapter::Sort(ContainerType & InContainer,Predicate InPredicate)
```

AST · строки 374–376

```
375 Пустое тело функции.
```

<a id="sym-1166214"></a>

## UE::AnimationCore::FBoneWeightNullAdapter::IndexOf

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 379 · function

```
int32 UE::AnimationCore::FBoneWeightNullAdapter::IndexOf(const ContainerType & InContainer,Predicate InPredicate)
```

AST · строки 379–382

```
381 Возвращает INDEX_NONE
```

<a id="sym-1166215"></a>

## UE::AnimationCore::TBoneWeights::TBoneWeights

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 394 · function

```
UE::AnimationCore::TBoneWeights::TBoneWeights(ContainerType & InContainer)
```

AST · строки 394–396

```
394 Инициализирует — : Container(InContainer)
396 Пустое тело функции.
```

<a id="sym-1166216"></a>

## UE::AnimationCore::TBoneWeights::SetBoneWeights

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 400 · prototype

```
std::enable_if<!std::is_const<CT>::value,void>::type UE::AnimationCore::TBoneWeights::SetBoneWeights(const TBoneWeights<OtherContainerAdapter> & InBoneWeights,const FBoneWeightsSettings & InSettings={})
```

[Разбор связанной реализации](symbols-1167.md#sym-1166268)

<a id="sym-1166217"></a>

## UE::AnimationCore::TBoneWeights::SetBoneWeights

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 406 · prototype

```
std::enable_if<!std::is_const<CT>::value,void>::type UE::AnimationCore::TBoneWeights::SetBoneWeights(TArrayView<const FBoneWeight> BoneWeights,const FBoneWeightsSettings & InSettings={})
```

[Разбор связанной реализации](symbols-1167.md#sym-1166269)

<a id="sym-1166218"></a>

## UE::AnimationCore::TBoneWeights::SetBoneWeights

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 412 · prototype

```
std::enable_if<!std::is_const<CT>::value,void>::type UE::AnimationCore::TBoneWeights::SetBoneWeights(const FBoneIndexType * InBones,const float * InInfluences,int32 NumEntries,const FBoneWeightsSettings & InSettings={} )
```

[Разбор связанной реализации](symbols-1167.md#sym-1166270)

<a id="sym-1166219"></a>

## UE::AnimationCore::TBoneWeights::SetBoneWeights

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 421 · prototype

```
std::enable_if<!std::is_const<CT>::value,void>::type UE::AnimationCore::TBoneWeights::SetBoneWeights(const FBoneIndexType InBones[MaxInlineBoneWeightCount],const uint16 InInfluences[MaxInlineBoneWeightCount],const FBoneWeightsSettings & InSettings={})
```

[Разбор связанной реализации](symbols-1167.md#sym-1166271)

<a id="sym-1166220"></a>

## UE::AnimationCore::TBoneWeights::AddBoneWeight

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 428 · prototype

```
std::enable_if<!std::is_const<CT>::value,bool>::type UE::AnimationCore::TBoneWeights::AddBoneWeight(FBoneWeight InBoneWeight,const FBoneWeightsSettings & InSettings={} )
```

[Разбор связанной реализации](symbols-1167.md#sym-1166273)

<a id="sym-1166221"></a>

## UE::AnimationCore::TBoneWeights::RemoveBoneWeight

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 435 · prototype

```
std::enable_if<!std::is_const<CT>::value,bool>::type UE::AnimationCore::TBoneWeights::RemoveBoneWeight(FBoneIndexType InBoneIndex,const FBoneWeightsSettings & InSettings={} )
```

[Разбор связанной реализации](symbols-1167.md#sym-1166274)

<a id="sym-1166222"></a>

## UE::AnimationCore::TBoneWeights::Renormalize

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 442 · prototype

```
std::enable_if<!std::is_const<CT>::value,void>::type UE::AnimationCore::TBoneWeights::Renormalize(const FBoneWeightsSettings & InSettings={} )
```

[Разбор связанной реализации](symbols-1167.md#sym-1166275)

<a id="sym-1166223"></a>

## UE::AnimationCore::TBoneWeights::Blend

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 453 · prototype

```
std::enable_if<!std::is_const<CT>::value,void>::type UE::AnimationCore::TBoneWeights::Blend(const TBoneWeights<ContainerTypeA> & InBoneWeightsA,const TBoneWeights<ContainerTypeB> & InBoneWeightsB,float InBias,const FBoneWeightsSettings & InSettings={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1166224"></a>

## UE::AnimationCore::TBoneWeights::Num

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 459 · function

```
int32 UE::AnimationCore::TBoneWeights::Num() const
```

Возвращает результат ContainerAdapter::Num с аргументами Container. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 459–462

```
461 Возвращает ContainerAdapter::Num(Container)
```

<a id="sym-1166225"></a>

## UE::AnimationCore::TBoneWeights::Get

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 464 · function

```
FBoneWeight UE::AnimationCore::TBoneWeights::Get(int32 Index) const
```

Возвращает результат ContainerAdapter::Get с аргументами Container, Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–467

```
466 Возвращает ContainerAdapter::Get(Container, Index)
```

<a id="sym-1166226"></a>

## UE::AnimationCore::TBoneWeights::operator []

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 469 · function

```
FBoneWeight UE::AnimationCore::TBoneWeights::operator [](int32 Index) const
```

Возвращает результат ContainerAdapter::Get с аргументами Container, Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 469–472

```
471 Возвращает ContainerAdapter::Get(Container, Index)
```

<a id="sym-1166227"></a>

## UE::AnimationCore::TBoneWeights::FindWeightIndexByBone

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 474 · function

```
int32 UE::AnimationCore::TBoneWeights::FindWeightIndexByBone(FBoneIndexType InBoneIndex) const
```

AST · строки 474–479

```
478 Возвращает ContainerAdapter::IndexOf(Container, [InBoneIndex](const FBoneWeight& BW) { return InBoneIndex == BW.GetBoneIndex(); })
```

<a id="sym-1166228"></a>

## UE::AnimationCore::TBoneWeights::FindWeightIndexByBone::__anon37357a730102

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 478 · function

```
UE::AnimationCore::TBoneWeights::FindWeightIndexByBone::__anon37357a730102(const FBoneWeight& BW)
```

Лямбда AST · строки 478–478

```
478 Захват лямбды — [InBoneIndex]
478 Возвращает InBoneIndex == BW.GetBoneIndex()
```

<a id="sym-1166229"></a>

## UE::AnimationCore::TBoneWeights::GetTypeHash

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 481 · function

```
int32 UE::AnimationCore::TBoneWeights::GetTypeHash() const
```

AST · строки 481–489

```
483 Объявляет — uint32 Hash = ::GetTypeHash(Num());
484 Цикл — for (int32 Index = 0; Index < Num(); Index++)
486   Записывает в Hash значение HashCombine(Hash, Get(Index).GetTypeHash())
488 Возвращает Hash
```

<a id="sym-1166230"></a>

## UE::AnimationCore::TBoneWeights::ToString

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 491 · function

```
FString UE::AnimationCore::TBoneWeights::ToString() const
```

AST · строки 491–505

```
493 Объявляет — FString Result("[");
494 Если (Num())
496   Обновляет Result операцией += с Get(0).ToString()
497   Цикл — for (int32 Index = 1; Index < Num(); Index++)
499     Обновляет Result операцией += с TEXT(", ")
500     Обновляет Result операцией += с Get(Index).ToString()
503 Вызывает Result.Append(TEXT("]"))
504 Возвращает Result
```

<a id="sym-1166231"></a>

## UE::AnimationCore::TBoneWeights::SetBoneWeightsInternal

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 508 · prototype

```
void UE::AnimationCore::TBoneWeights::SetBoneWeightsInternal(TArrayView<FBoneWeight> BoneWeights,const FBoneWeightsSettings & InSettings={})
```

[Разбор связанной реализации](symbols-1167.md#sym-1166272)

<a id="sym-1166232"></a>

## UE::AnimationCore::TBoneWeights::SortWeights

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 512 · prototype

```
void UE::AnimationCore::TBoneWeights::SortWeights()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166280)

<a id="sym-1166233"></a>

## UE::AnimationCore::TBoneWeights::CullWeights

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 513 · prototype

```
bool UE::AnimationCore::TBoneWeights::CullWeights(const FBoneWeightsSettings & InSettings)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166281)

<a id="sym-1166234"></a>

## UE::AnimationCore::TBoneWeights::NormalizeWeights

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 514 · prototype

```
void UE::AnimationCore::TBoneWeights::NormalizeWeights(EBoneWeightNormalizeType InNormalizeType)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166282)

<a id="sym-1166235"></a>

## UE::AnimationCore::TBoneWeights::Verify

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 516 · prototype

```
bool UE::AnimationCore::TBoneWeights::Verify() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1166236"></a>

## UE::AnimationCore::FBoneWeights::TArrayAdapter::SetNum

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 534 · function

```
void UE::AnimationCore::FBoneWeights::TArrayAdapter::SetNum(ContainerType & InContainer,int32 InNum)
```

Передаёт управление InContainer.SetNumUninitialized с аргументами InNum, EAllowShrinking::No. Сам вызов записан как отдельная инструкция.

AST · строки 534–537

```
536 Вызывает InContainer.SetNumUninitialized(InNum, EAllowShrinking::No)
```

<a id="sym-1166237"></a>

## UE::AnimationCore::FBoneWeights::TArrayAdapter::Num

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 539 · function

```
int32 UE::AnimationCore::FBoneWeights::TArrayAdapter::Num(const ContainerType & InContainer)
```

Возвращает результат InContainer.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 539–542

```
541 Возвращает InContainer.Num()
```

<a id="sym-1166238"></a>

## UE::AnimationCore::FBoneWeights::TArrayAdapter::Get

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 544 · function

```
FBoneWeight UE::AnimationCore::FBoneWeights::TArrayAdapter::Get(const ContainerType & InContainer,int32 InIndex)
```

AST · строки 544–547

```
546 Возвращает InContainer.GetData()[InIndex]
```

<a id="sym-1166239"></a>

## UE::AnimationCore::FBoneWeights::TArrayAdapter::Set

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 549 · function

```
void UE::AnimationCore::FBoneWeights::TArrayAdapter::Set(ContainerType & InContainer,int32 InIndex,FBoneWeight InBoneWeight)
```

AST · строки 549–552

```
551 Записывает в InContainer.GetData()[InIndex] значение InBoneWeight
```

<a id="sym-1166240"></a>

## UE::AnimationCore::FBoneWeights::TArrayAdapter::Add

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 554 · function

```
void UE::AnimationCore::FBoneWeights::TArrayAdapter::Add(ContainerType & InContainer,FBoneWeight InBoneWeight)
```

Передаёт управление InContainer.Add с аргументами InBoneWeight. Сам вызов записан как отдельная инструкция.

AST · строки 554–557

```
556 Вызывает InContainer.Add(InBoneWeight)
```

<a id="sym-1166241"></a>

## UE::AnimationCore::FBoneWeights::TArrayAdapter::Remove

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 559 · function

```
void UE::AnimationCore::FBoneWeights::TArrayAdapter::Remove(ContainerType & InContainer,int32 InIndex)
```

Передаёт управление InContainer.RemoveAt с аргументами InIndex. Сам вызов записан как отдельная инструкция.

AST · строки 559–562

```
561 Вызывает InContainer.RemoveAt(InIndex)
```

<a id="sym-1166242"></a>

## UE::AnimationCore::FBoneWeights::TArrayAdapter::Sort

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 565 · function

```
void UE::AnimationCore::FBoneWeights::TArrayAdapter::Sort(ContainerType & InContainer,Predicate InPredicate)
```

Передаёт управление InContainer.Sort с аргументами InPredicate. Сам вызов записан как отдельная инструкция.

AST · строки 565–568

```
567 Вызывает InContainer.Sort(InPredicate)
```

<a id="sym-1166243"></a>

## UE::AnimationCore::FBoneWeights::TArrayAdapter::IndexOf

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 571 · function

```
int32 UE::AnimationCore::FBoneWeights::TArrayAdapter::IndexOf(const ContainerType & InContainer,Predicate InPredicate)
```

Возвращает результат InContainer.IndexOfByPredicate с аргументами InPredicate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 571–574

```
573 Возвращает InContainer.IndexOfByPredicate(InPredicate)
```

<a id="sym-1166244"></a>

## UE::AnimationCore::FBoneWeights::FBoneWeights

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 579 · prototype

```
UE::AnimationCore::FBoneWeights::FBoneWeights()
```

Явное объявление · строки 579–579

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1166245"></a>

## UE::AnimationCore::FBoneWeights::operator ==

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 586 · function

```
bool UE::AnimationCore::FBoneWeights::operator ==(const FBoneWeights & InBoneWeight) const
```

Результат определяет оператор == для левого операнда BoneWeights и правого операнда InBoneWeight.BoneWeights.

AST · строки 586–589

```
588 Возвращает BoneWeights == InBoneWeight.BoneWeights
```

<a id="sym-1166246"></a>

## UE::AnimationCore::FBoneWeights::operator !=

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 595 · function

```
bool UE::AnimationCore::FBoneWeights::operator !=(const FBoneWeights & InBoneWeight) const
```

Результат определяет оператор != для левого операнда BoneWeights и правого операнда InBoneWeight.BoneWeights.

AST · строки 595–598

```
597 Возвращает BoneWeights != InBoneWeight.BoneWeights
```

<a id="sym-1166247"></a>

## UE::AnimationCore::FBoneWeights::SetBoneWeight

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 607 · prototype

```
bool UE::AnimationCore::FBoneWeights::SetBoneWeight(FBoneWeight InBoneWeight,const FBoneWeightsSettings & InSettings={})
```

[Разбор связанной реализации](symbols-1167.md#sym-1166285)

Комментарий исходника

```
Set a new bone weight. If an existing weight exists with the same bone index, it's
weight value is replaced with the weight value of the given entry. Otherwise a 
new index is added. In both cases the new entry is subject to the given settings, which
may influence what the entry's final weight value is and whether it gets thrown away
for not passing the threshold value. If the weight was successfully incorporated, then
this function returns true. Otherwise it returns false.
```

<a id="sym-1166248"></a>

## UE::AnimationCore::FBoneWeights::SetBoneWeight

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 611 · function

```
bool UE::AnimationCore::FBoneWeights::SetBoneWeight(FBoneIndexType InBone,float InWeight,const FBoneWeightsSettings & InSettings={})
```

Возвращает результат SetBoneWeight с аргументами FBoneWeight{InBone, InWeight}, InSettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 611–617

```
616 Возвращает SetBoneWeight(FBoneWeight{InBone, InWeight}, InSettings)
```

<a id="sym-1166249"></a>

## UE::AnimationCore::FBoneWeights::RemoveBoneWeight

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 622 · prototype

```
bool UE::AnimationCore::FBoneWeights::RemoveBoneWeight(FBoneIndexType InBone,const FBoneWeightsSettings & InSettings={})
```

[Разбор связанной реализации](symbols-1167.md#sym-1166286)

Комментарий исходника

```
Removes a specific bone from the list of weights, re-normalizing and pruning bones,
if needed.
```

<a id="sym-1166250"></a>

## UE::AnimationCore::FBoneWeights::Renormalize

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 629 · prototype

```
void UE::AnimationCore::FBoneWeights::Renormalize(const FBoneWeightsSettings & InSettings={})
```

[Разбор связанной реализации](symbols-1167.md#sym-1166287)

Комментарий исходника

```
Force normalization of weights. This is useful if a set of operations were performed
with no normalization, for efficiency, and normalization is needed post-operation.
```

<a id="sym-1166251"></a>

## UE::AnimationCore::FBoneWeights::Create

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 632 · prototype

```
FBoneWeights UE::AnimationCore::FBoneWeights::Create(const FBoneIndexType InBones[MaxInlineBoneWeightCount],const uint16 InWeights[MaxInlineBoneWeightCount],const FBoneWeightsSettings & InSettings={})
```

Комментарий исходника

```
A helper to create a FBoneWeights container from FSoftSkinVertex data structure.
```

<a id="sym-1166252"></a>

## UE::AnimationCore::FBoneWeights::Create

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 640 · prototype

```
FBoneWeights UE::AnimationCore::FBoneWeights::Create(const FBoneIndexType * InBones,const float * InWeights,int32 NumEntries,const FBoneWeightsSettings & InSettings={})
```

[Разбор связанной реализации](symbols-1167.md#sym-1166289)

Комментарий исходника

```
A helper to create a FBoneWeights container from separated bone index and weight arrays.
The size of the two arrays *must* be the same -- otherwise the behavior is undefined.
```

<a id="sym-1166253"></a>

## UE::AnimationCore::FBoneWeights::Create

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 647 · prototype

```
FBoneWeights UE::AnimationCore::FBoneWeights::Create(TArrayView<const FBoneWeight> BoneWeights,const FBoneWeightsSettings & InSettings={})
```

[Разбор связанной реализации](symbols-1167.md#sym-1166290)

Комментарий исходника

```
A helper to create FBoneWeights container from a TArray of FBoneWeight objects.
```

<a id="sym-1166254"></a>

## UE::AnimationCore::FBoneWeights::Create

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 653 · function

```
FBoneWeights UE::AnimationCore::FBoneWeights::Create(TBoneWeights<OtherContainerAdapter> InBoneWeights,const FBoneWeightsSettings & InSettings={})
```

AST · строки 653–661

```
657 Объявляет — FBoneWeights Result;
658 Объявляет — FArrayWrapper W(Result.BoneWeights);
659 Вызывает W.SetBoneWeights(InBoneWeights, InSettings)
660 Возвращает Result
```

<a id="sym-1166255"></a>

## UE::AnimationCore::FBoneWeights::Blend

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 667 · prototype

```
FBoneWeights UE::AnimationCore::FBoneWeights::Blend(const FBoneWeights & InA,const FBoneWeights & InB,float InBias,const FBoneWeightsSettings & InSettings={})
```

[Разбор связанной реализации](symbols-1167.md#sym-1166291)

Комментарий исходника

```
Blend two bone weights together, making sure to add in every influence from both,
using the given settings. The bias value should lie on the [0,1] interval. Values outside
that range may give unwanted results.
```

<a id="sym-1166256"></a>

## UE::AnimationCore::FBoneWeights::Blend

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 676 · prototype

```
FBoneWeights UE::AnimationCore::FBoneWeights::Blend(const FBoneWeights & InA,const FBoneWeights & InB,const FBoneWeights & InC,float InBaryX,float InBaryY,float InBaryZ,const FBoneWeightsSettings & InSettings={})
```

[Разбор связанной реализации](symbols-1167.md#sym-1166292)

Комментарий исходника

```
Blend three bone weights via barycentric coordinates using the given settings. 
Considers the influence from all of the bones. Coordinates should sum to one.
```

<a id="sym-1166257"></a>

## UE::AnimationCore::FBoneWeights::begin

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 688 · function

```
RangedForConstIteratorType UE::AnimationCore::FBoneWeights::begin() const
```

Возвращает результат BoneWeights.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 688–688

```
688 Возвращает BoneWeights.begin()
```

<a id="sym-1166258"></a>

## UE::AnimationCore::FBoneWeights::end

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 689 · function

```
RangedForConstIteratorType UE::AnimationCore::FBoneWeights::end() const
```

Возвращает результат BoneWeights.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 689–689

```
689 Возвращает BoneWeights.end()
```

<a id="sym-1166259"></a>

## UE::AnimationCore::FBoneWeights::Num

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 694 · function

```
int32 UE::AnimationCore::FBoneWeights::Num() const
```

Возвращает результат BoneWeights.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 694–694

```
694 Возвращает BoneWeights.Num()
```

<a id="sym-1166260"></a>

## UE::AnimationCore::FBoneWeights::operator []

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 701 · function

```
const FBoneWeight & UE::AnimationCore::FBoneWeights::operator [](int32 Index) const
```

Границы Ctags с фрагментами · строки 701–701

```
701 Возвращает BoneWeights.operator[](Index)
```

<a id="sym-1166261"></a>

## UE::AnimationCore::FBoneWeights::ToArrayView

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 704 · function

```
TArrayView<const FBoneWeight> UE::AnimationCore::FBoneWeights::ToArrayView() const
```

AST · строки 704–707

```
706 Возвращает BoneWeights
```

<a id="sym-1166262"></a>

## UE::AnimationCore::FBoneWeights::FindWeightIndexByBone

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 714 · function

```
int32 UE::AnimationCore::FBoneWeights::FindWeightIndexByBone(FBoneIndexType InBoneIndex) const
```

AST · строки 714–718

```
716 Возвращает BoneWeights.IndexOfByPredicate( [InBoneIndex](const FBoneWeight& BW) { return InBoneIndex == BW.GetBoneIndex(); })
```

<a id="sym-1166263"></a>

## UE::AnimationCore::FBoneWeights::FindWeightIndexByBone::__anon37357a730202

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 717 · function

```
UE::AnimationCore::FBoneWeights::FindWeightIndexByBone::__anon37357a730202(const FBoneWeight& BW)
```

Лямбда AST · строки 717–717

```
717 Захват лямбды — [InBoneIndex]
717 Возвращает InBoneIndex == BW.GetBoneIndex()
```

<a id="sym-1166264"></a>

## UE::AnimationCore::FBoneWeights::Serialize

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 720 · function

```
void UE::AnimationCore::FBoneWeights::Serialize(FArchive & InArchive)
```

AST · строки 720–723

```
722 Операция — InArchive << BoneWeights
```

<a id="sym-1166265"></a>

## UE::AnimationCore::FBoneWeights::GetTypeHash

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 725 · function

```
int32 UE::AnimationCore::FBoneWeights::GetTypeHash() const
```

AST · строки 725–733

```
727 Объявляет — uint32 Hash = ::GetTypeHash(BoneWeights.Num());
728 Перебор — for (const FBoneWeight& BoneWeight : BoneWeights)
730   Записывает в Hash значение HashCombine(Hash, BoneWeight.GetTypeHash())
732 Возвращает Hash
```

<a id="sym-1166266"></a>

## UE::AnimationCore::FBoneWeights::ToString

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 735 · function

```
FString UE::AnimationCore::FBoneWeights::ToString() const
```

AST · строки 735–741

```
737 Объявляет — FString Result("[");
738 Вызывает Result.Append(FString::JoinBy(BoneWeights, TEXT(", "), [](const FBoneWeight& V) { return V.ToString(); }))
739 Вызывает Result.Append(TEXT("]"))
740 Возвращает Result
```

<a id="sym-1166267"></a>

## UE::AnimationCore::FBoneWeights::ToString::__anon37357a730302

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 738 · function

```
UE::AnimationCore::FBoneWeights::ToString::__anon37357a730302(const FBoneWeight& V)
```

Лямбда AST · строки 738–738

```
738 Захват лямбды — []
738 Возвращает V.ToString()
```

<a id="sym-1166268"></a>

## UE::AnimationCore::TBoneWeights::SetBoneWeights

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 755 · function

```
std::enable_if<!std::is_const<CT>::value,void>::type UE::AnimationCore::TBoneWeights::SetBoneWeights(const TBoneWeights<OtherContainerAdapter> & InBoneWeights,const FBoneWeightsSettings & InSettings)
```

AST · строки 755–771

```
759 Объявляет — TArray<FBoneWeight, TInlineAllocator<MaxInlineBoneWeightCount>> StackBoneWeights;
760 Вызывает StackBoneWeights.Reserve(InBoneWeights.Num())
761 Цикл — for (int32 Index = 0; Index < InBoneWeights.Num(); Index++)
763   Объявляет — FBoneWeight BW = InBoneWeights.Get(Index);
764   Если (BW.GetRawWeight() >= InSettings.GetRawWeightThreshold())
766     Вызывает StackBoneWeights.Add(BW)
770 Вызывает SetBoneWeightsInternal(StackBoneWeights, InSettings)
```

<a id="sym-1166269"></a>

## UE::AnimationCore::TBoneWeights::SetBoneWeights

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 776 · function

```
std::enable_if<!std::is_const<CT>::value,void>::type UE::AnimationCore::TBoneWeights::SetBoneWeights(TArrayView<const FBoneWeight> InBoneWeights,const FBoneWeightsSettings & InSettings)
```

AST · строки 776–792

```
780 Объявляет — TArray<FBoneWeight, TInlineAllocator<MaxInlineBoneWeightCount>> StackBoneWeights;
782 Вызывает StackBoneWeights.Reserve(InBoneWeights.Num())
783 Перебор — for (const FBoneWeight& BW : InBoneWeights)
785   Если (BW.GetRawWeight() >= InSettings.GetRawWeightThreshold())
787     Вызывает StackBoneWeights.Add(BW)
791 Вызывает SetBoneWeightsInternal(StackBoneWeights, InSettings)
```

<a id="sym-1166270"></a>

## UE::AnimationCore::TBoneWeights::SetBoneWeights

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 798 · function

```
std::enable_if<!std::is_const<CT>::value,void>::type UE::AnimationCore::TBoneWeights::SetBoneWeights(const FBoneIndexType * InBones,const float * InInfluences,int32 NumEntries,const FBoneWeightsSettings & InSettings)
```

AST · строки 798–817

```
804 Объявляет — TArray<FBoneWeight, TInlineAllocator<MaxInlineBoneWeightCount>> StackBoneWeights;
806 Вызывает StackBoneWeights.Reserve(NumEntries)
807 Цикл — for (int32 Index = 0; Index < NumEntries; Index++)
809   Объявляет — FBoneWeight BW(InBones[Index], InInfluences[Index]);
810   Если (BW.GetRawWeight() >= InSettings.GetRawWeightThreshold())
812     Вызывает StackBoneWeights.Add(BW)
816 Вызывает SetBoneWeightsInternal(StackBoneWeights, InSettings)
```

<a id="sym-1166271"></a>

## UE::AnimationCore::TBoneWeights::SetBoneWeights

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 823 · function

```
std::enable_if<!std::is_const<CT>::value,void>::type UE::AnimationCore::TBoneWeights::SetBoneWeights(const FBoneIndexType InBones[MaxInlineBoneWeightCount],const uint16 InInfluences[MaxInlineBoneWeightCount],const FBoneWeightsSettings & InSettings)
```

AST · строки 823–860

```
829 Объявляет — int32 NumWeights = 0;
830 Цикл — for (int32 Index = 0; Index < MaxInlineBoneWeightCount && InInfluences[Index]; Index++)
832   Объявляет — FBoneWeight BW(InBones[Index], InInfluences[Index]);
833   Если (BW.GetRawWeight() >= InSettings.GetRawWeightThreshold())
835     Операция — NumWeights++
839 Вызывает ContainerAdapter::SetNum(Container, NumWeights)
841 Объявляет — int32 WeightIndex = 0;
842 Цикл — for (int32 Index = 0; Index < MaxInlineBoneWeightCount && InInfluences[Index]; Index++)
844   Объявляет — FBoneWeight BW(InBones[Index], InInfluences[Index]);
845   Если (BW.GetRawWeight() >= InSettings.GetRawWeightThreshold())
847     Вызывает ContainerAdapter::Set(Container, WeightIndex++, BW)
852 Вызывает SortWeights()
854 Если (WeightIndex > InSettings.GetMaxWeightCount())
856   Вызывает ContainerAdapter::SetNum(Container, InSettings.GetMaxWeightCount())
859 Вызывает NormalizeWeights(InSettings.GetNormalizeType())
```

<a id="sym-1166272"></a>

## UE::AnimationCore::TBoneWeights::SetBoneWeightsInternal

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 864 · function

```
void UE::AnimationCore::TBoneWeights::SetBoneWeightsInternal(TArrayView<FBoneWeight> BoneWeights,const FBoneWeightsSettings & InSettings)
```

AST · строки 864–886

```
869 Вызывает BoneWeights.Sort(FBoneWeight::DescSortByWeightPredicate)
871 Объявляет — int32 NumEntries = FMath::Min(BoneWeights.Num(), InSettings.GetMaxWeightCount());
872 Если (NumEntries == 0 && InSettings.HasDefaultBoneIndex())
874   Вызывает ContainerAdapter::SetNum(Container, 1)
875   Вызывает ContainerAdapter::Set(Container, 0, FBoneWeight(InSettings.GetDefaultBoneIndex(), FBoneWeight::GetMaxRawWeight()))
876   Завершает вызов без значения
879 Вызывает ContainerAdapter::SetNum(Container, NumEntries)
881 Цикл — for (int32 Index = 0; Index < NumEntries; Index++)
883   Вызывает ContainerAdapter::Set(Container, Index, BoneWeights[Index])
885 Вызывает NormalizeWeights(InSettings.GetNormalizeType())
```

<a id="sym-1166273"></a>

## UE::AnimationCore::TBoneWeights::AddBoneWeight

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 891 · function

```
std::enable_if<!std::is_const<CT>::value,bool>::type UE::AnimationCore::TBoneWeights::AddBoneWeight(FBoneWeight InBoneWeight,const FBoneWeightsSettings & InSettings)
```

AST · строки 891–971

```
896 Объявляет — int32 WeightIndex = FindWeightIndexByBone(InBoneWeight.GetBoneIndex());
900 Объявляет — bool bMayNeedNormalization;
902 Если (WeightIndex != INDEX_NONE)
904   Объявляет — FBoneWeight ExistingBoneWeight = ContainerAdapter::Get(Container, WeightIndex);
907   Если (InBoneWeight.GetRawWeight() < InSettings.GetRawWeightThreshold())
909     Вызывает ContainerAdapter::Remove(Container, WeightIndex)
912     Если (InSettings.GetNormalizeType() == EBoneWeightNormalizeType::Always)
914       Вызывает NormalizeWeights(EBoneWeightNormalizeType::Always)
917     Возвращает false
920   Если (ExistingBoneWeight.GetRawWeight() == InBoneWeight.GetRawWeight())
922     Возвращает true
925   Записывает в bMayNeedNormalization значение (ExistingBoneWeight.GetRawWeight() < InBoneWeight.GetRawWeight())
927   Вызывает ExistingBoneWeight.SetRawWeight(InBoneWeight.GetRawWeight())
929   Вызывает ContainerAdapter::Set(Container, WeightIndex, ExistingBoneWeight)
931 Иначе
934   Если (InBoneWeight.GetRawWeight() < InSettings.GetRawWeightThreshold())
936     Возвращает false
940   Объявляет — const int32 NumWeights = ContainerAdapter::Num(Container);
941   Если (NumWeights == InSettings.GetMaxWeightCount())
944     Если (InBoneWeight.GetRawWeight() < ContainerAdapter::Get(Container, NumWeights - 1).GetRawWeight())
946       Возвращает false
950     Вызывает ContainerAdapter::Set(Container, NumWeights - 1, InBoneWeight)
952   Иначе
954     Вызывает ContainerAdapter::Add(Container, InBoneWeight)
957   Записывает в bMayNeedNormalization значение true
962 Вызывает SortWeights()
964 Если ((InSettings.GetNormalizeType() == EBoneWeightNormalizeType::Always) || (InSettings.GetNormalizeType() == EBoneWeightNormalizeType::AboveOne && bMayNeedNormalization))
967   Вызывает Renormalize(InSettings)
970 Возвращает true
```

<a id="sym-1166274"></a>

## UE::AnimationCore::TBoneWeights::RemoveBoneWeight

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 977 · function

```
std::enable_if<!std::is_const<CT>::value,bool>::type UE::AnimationCore::TBoneWeights::RemoveBoneWeight(FBoneIndexType InBoneIndex,const FBoneWeightsSettings & InSettings)
```

AST · строки 977–1001

```
982 Объявляет — int32 WeightIndex = FindWeightIndexByBone(InBoneIndex);
983 Если (WeightIndex == INDEX_NONE)
985   Возвращает false
988 Вызывает ContainerAdapter::Remove(Container, WeightIndex)
991 Вызывает CullWeights(InSettings)
995 Если (InSettings.GetNormalizeType() == EBoneWeightNormalizeType::Always)
997   Вызывает NormalizeWeights(EBoneWeightNormalizeType::Always)
1000 Возвращает true
```

<a id="sym-1166275"></a>

## UE::AnimationCore::TBoneWeights::Renormalize

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 1007 · function

```
std::enable_if<!std::is_const<CT>::value,void>::type UE::AnimationCore::TBoneWeights::Renormalize(const FBoneWeightsSettings & InSettings)
```

AST · строки 1007–1018

```
1011 Вызывает NormalizeWeights(InSettings.GetNormalizeType())
1014 Если (InSettings.GetNormalizeType() == EBoneWeightNormalizeType::Always && CullWeights(InSettings))
1016   Вызывает NormalizeWeights(EBoneWeightNormalizeType::Always)
```

<a id="sym-1166276"></a>

## UE::AnimationCore::TBoneWeights::Blend

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 1024 · function

```
std::enable_if<!std::is_const<CT>::value,void>::type UE::AnimationCore::TBoneWeights::Blend(const TBoneWeights<ContainerAdapterA> & InBoneWeightsA,const TBoneWeights<ContainerAdapterB> & InBoneWeightsB,const float InBias,const FBoneWeightsSettings & InSettings)
```

AST · строки 1024–1134

```
1031 Вызывает checkSlow(InBoneWeightsA.Verify())
1032 Вызывает checkSlow(InBoneWeightsB.Verify())
1035 Если (InBoneWeightsA.Num() == 0 && InBoneWeightsB.Num() == 0)
1037   Если (InSettings.HasDefaultBoneIndex())
1039     Вызывает ContainerAdapter::SetNum(Container, 1)
1040     Вызывает ContainerAdapter::Set(Container, 0, FBoneWeight{InSettings.GetDefaultBoneIndex(), FBoneWeight::GetMaxRawWeight()})
1042   Иначе
1044     Вызывает ContainerAdapter::SetNum(Container, 0)
1046   Завершает вызов без значения
1055 Объявляет — auto CreateIndirectIndex = [](const auto &InBoneWeights, TArrayView<int32> InIndexIndirect) { for (int32 Index = 0; Index < InIndexIndirect.Num(); Index++) { InIndexIndirect[Index] = Index; } InIndexIndirect.Sort([InBoneWeights](int32 A, int32 B) { return InBoneWeights[A].GetBoneIndex() < InBoneWeights[B].GetBoneIndex(); }); };
1065 Объявляет — TArray<int32, TInlineAllocator<MaxInlineBoneWeightCount>> IndirectIndexA;
1066 Вызывает IndirectIndexA.SetNumUninitialized(InBoneWeightsA.Num())
1067 Вызывает CreateIndirectIndex(InBoneWeightsA, IndirectIndexA)
1069 Объявляет — TArray<int32, TInlineAllocator<MaxInlineBoneWeightCount>> IndirectIndexB;
1070 Вызывает IndirectIndexB.SetNumUninitialized(InBoneWeightsB.Num())
1071 Вызывает CreateIndirectIndex(InBoneWeightsB, IndirectIndexB)
1073 Объявляет — TArray<FBoneWeight, TInlineAllocator<MaxInlineBoneWeightCount * 2>> BoneWeights;
1074 Вызывает BoneWeights.Reserve(InBoneWeightsA.Num() + InBoneWeightsB.Num())
1076 Объявляет — const int32 RawBiasB = static_cast<int32>(InBias * static_cast<float>(FBoneWeight::GetMaxRawWeight()));
1077 Объявляет — const int32 RawBiasA = FBoneWeight::GetMaxRawWeight() - RawBiasB;
1079 Объявляет — auto BlendWithZeroInfluenceBone = [&InSettings, &BoneWeights](const FBoneWeight& BW, const int32 RawBias) { if (InSettings.GetBlendZeroInfluence()) { // Treat the missing bone as having a zero weight uint16 RawWeight = uint16( (int32)BW.GetRawWeight() * RawBias / FBoneWeight::GetMaxRawWeight() ); BoneWeights.Emplace(BW.GetBoneIndex(), RawWeight); } else { // Ignore the missing bone BoneWeights.Add(BW); } };
1094 Объявляет — int32 IndexA = 0, IndexB = 0;
1095 Цикл — for (; IndexA < InBoneWeightsA.Num() && IndexB < InBoneWeightsB.Num(); /* */ )
1097   Объявляет — const FBoneWeight& BWA = InBoneWeightsA[IndirectIndexA[IndexA]];
1098   Объявляет — const FBoneWeight& BWB = InBoneWeightsB[IndirectIndexB[IndexB]];
1104   Если (BWA.GetBoneIndex() == BWB.GetBoneIndex())
1106     Объявляет — uint16 RawWeight = uint16( ((int32)BWA.GetRawWeight() * RawBiasA + (int32)BWB.GetRawWeight() * RawBiasB) / FBoneWeight::GetMaxRawWeight() );
1108     Вызывает BoneWeights.Emplace(BWA.GetBoneIndex(), RawWeight)
1109     Операция — IndexA++
1110     Операция — IndexB++
1112   Иначе
1112     Если (BWA.GetBoneIndex() < BWB.GetBoneIndex())
1114       Вызывает BlendWithZeroInfluenceBone(BWA, RawBiasA)
1115       Операция — IndexA++
1117     Иначе
1119       Вызывает BlendWithZeroInfluenceBone(BWB, RawBiasB)
1120       Операция — IndexB++
1124 Цикл — for (; IndexA < InBoneWeightsA.Num(); IndexA++)
1126   Вызывает BlendWithZeroInfluenceBone(InBoneWeightsA[IndirectIndexA[IndexA]], RawBiasA)
1128 Цикл — for (; IndexB < InBoneWeightsB.Num(); IndexB++)
1130   Вызывает BlendWithZeroInfluenceBone(InBoneWeightsB[IndirectIndexB[IndexB]], RawBiasB)
1133 Вызывает SetBoneWeightsInternal(BoneWeights, InSettings)
```

<a id="sym-1166277"></a>

## UE::AnimationCore::TBoneWeights::Blend::__anon37357a730402

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 1055 · function

```
UE::AnimationCore::TBoneWeights::Blend::__anon37357a730402(const auto &InBoneWeights, TArrayView<int32> InIndexIndirect)
```

Лямбда AST · строки 1055–1063

```
1055 Захват лямбды — []
1056 Цикл — for (int32 Index = 0; Index < InIndexIndirect.Num(); Index++)
1058   Записывает в InIndexIndirect[Index] значение Index
1060 Вызывает InIndexIndirect.Sort([InBoneWeights](int32 A, int32 B) { return InBoneWeights[A].GetBoneIndex() < InBoneWeights[B].GetBoneIndex(); })
```

<a id="sym-1166278"></a>

## UE::AnimationCore::TBoneWeights::Blend::__anon37357a730402::__anon37357a730502

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 1060 · function

```
UE::AnimationCore::TBoneWeights::Blend::__anon37357a730402::__anon37357a730502(int32 A, int32 B)
```

Лямбда AST · строки 1060–1062

```
1060 Захват лямбды — [InBoneWeights]
1061 Возвращает InBoneWeights[A].GetBoneIndex() < InBoneWeights[B].GetBoneIndex()
```

<a id="sym-1166279"></a>

## UE::AnimationCore::TBoneWeights::Blend::__anon37357a730602

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 1080 · function

```
UE::AnimationCore::TBoneWeights::Blend::__anon37357a730602(const FBoneWeight& BW, const int32 RawBias)
```

Лямбда AST · строки 1080–1092

```
1079 Захват лямбды — [&InSettings, &BoneWeights]
1081 Если (InSettings.GetBlendZeroInfluence())
1084   Объявляет — uint16 RawWeight = uint16( (int32)BW.GetRawWeight() * RawBias / FBoneWeight::GetMaxRawWeight() );
1085   Вызывает BoneWeights.Emplace(BW.GetBoneIndex(), RawWeight)
1087 Иначе
1090   Вызывает BoneWeights.Add(BW)
```

<a id="sym-1166280"></a>

## UE::AnimationCore::TBoneWeights::SortWeights

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 1138 · function

```
void UE::AnimationCore::TBoneWeights::SortWeights()
```

Передаёт управление ContainerAdapter::Sort с аргументами Container, FBoneWeight::DescSortByWeightPredicate. Сам вызов записан как отдельная инструкция.

AST · строки 1138–1141

```
1140 Вызывает ContainerAdapter::Sort(Container, FBoneWeight::DescSortByWeightPredicate)
```

<a id="sym-1166281"></a>

## UE::AnimationCore::TBoneWeights::CullWeights

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 1145 · function

```
bool UE::AnimationCore::TBoneWeights::CullWeights(const FBoneWeightsSettings & InSettings)
```

AST · строки 1145–1169

```
1149 Объявляет — bool bCulled = false;
1150 Объявляет — int32 NumWeights = ContainerAdapter::Num(Container);
1154 Если (NumWeights > InSettings.GetMaxWeightCount())
1156   Вызывает ContainerAdapter::SetNum(Container, InSettings.GetMaxWeightCount())
1157   Записывает в NumWeights значение InSettings.GetMaxWeightCount()
1158   Записывает в bCulled значение true
1162 Цикл с условием — while (NumWeights > 0 && ContainerAdapter::Get(Container, NumWeights - 1).GetRawWeight() < InSettings.GetRawWeightThreshold())
1164   Вызывает ContainerAdapter::SetNum(Container, --NumWeights)
1165   Записывает в bCulled значение true
1168 Возвращает bCulled
```

<a id="sym-1166282"></a>

## UE::AnimationCore::TBoneWeights::NormalizeWeights

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 1173 · function

```
void UE::AnimationCore::TBoneWeights::NormalizeWeights(EBoneWeightNormalizeType InNormalizeType)
```

AST · строки 1173–1252

```
1177 Объявляет — const int32 NumWeights = ContainerAdapter::Num(Container);
1180 Если (InNormalizeType == EBoneWeightNormalizeType::None || NumWeights == 0)
1182   Завершает вызов без значения
1186 Если (NumWeights == 1)
1188   Если (InNormalizeType == EBoneWeightNormalizeType::Always)
1191     Объявляет — FBoneWeight BoneWeight = ContainerAdapter::Get(Container, 0);
1192     Вызывает BoneWeight.SetRawWeight(FBoneWeight::GetMaxRawWeight())
1193     Вызывает ContainerAdapter::Set(Container, 0, BoneWeight)
1195   Завершает вызов без значения
1200 Объявляет — int64 WeightSum = 0;
1201 Объявляет — bool bNeedResort = false;
1202 Объявляет — uint16 LastWeight = std::numeric_limits<uint16>::max();
1204 Цикл — for (int32 Index = 0; Index < NumWeights; Index++)
1206   Объявляет — const uint16 NewWeight = ContainerAdapter::Get(Container, Index).GetRawWeight();
1207   Обновляет WeightSum операцией += с NewWeight
1209   Если (NewWeight > LastWeight)
1211     Записывает в bNeedResort значение true
1213   Записывает в LastWeight значение NewWeight
1217 Если ((InNormalizeType == EBoneWeightNormalizeType::Always && WeightSum != FBoneWeight::GetMaxRawWeight() && ensure(WeightSum != 0)) || WeightSum > FBoneWeight::GetMaxRawWeight())
1220   Объявляет — int64 Correction = 0;
1230   Записывает в LastWeight значение std::numeric_limits<uint16>::max()
1231   Цикл — for (int32 Index = 0; Index < NumWeights; Index++)
1233     Объявляет — FBoneWeight BW = ContainerAdapter::Get(Container, Index);
1234     Объявляет — const int64 ScaledWeight = static_cast<int64>(BW.GetRawWeight()) * FBoneWeight::GetMaxRawWeight() + Correction;
1235     Объявляет — const uint16 NewWeight = static_cast<uint16>(FMath::Min(ScaledWeight / WeightSum, static_cast<int64>(FBoneWeight::GetMaxRawWeight())));
1236     Вызывает BW.SetRawWeight(NewWeight)
1237     Записывает в Correction значение ScaledWeight - BW.GetRawWeight() * WeightSum
1238     Вызывает ContainerAdapter::Set(Container, Index, BW)
1241     Если (NewWeight > LastWeight)
1243       Записывает в bNeedResort значение true
1245     Записывает в LastWeight значение NewWeight
1248 Если (bNeedResort)
1250   Вызывает SortWeights()
```

<a id="sym-1166283"></a>

## UE::AnimationCore::UE::AnimationCore::TBoneWeights::Verify

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 1256 · function

```
bool UE::AnimationCore::UE::AnimationCore::TBoneWeights::Verify() const
```

Границы Ctags · строки 1256–1294

```
1258 Объявляет — const int32 NumEntries = Num();
1259 Если (NumEntries == 0)
1261   Возвращает true
1265 Объявляет — TSet<FBoneIndexType> BoneIndexes;
1266 Вызывает BoneIndexes.Reserve(NumEntries)
1267 Цикл — for (int32 Index = 0; Index < NumEntries; Index++)
1269   Объявляет — FBoneWeight BW = Get(Index);
1270   Если (BoneIndexes.Find(BW.GetBoneIndex()) != nullptr)
1274     Возвращает false
1276   Вызывает BoneIndexes.Add(BW.GetBoneIndex())
1280 Объявляет — float LastWeight = Get(0).GetWeight();
1281 Цикл — for (int32 Index = 1; Index < NumEntries; Index++)
1283   Объявляет — const float Weight = Get(Index).GetWeight();
1284   Если (Weight > LastWeight)
1288     Возвращает false
1290   Записывает в LastWeight значение Weight
1293 Возвращает true
```

<a id="sym-1166284"></a>

## UE::AnimationCore::__anon37357a730702

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 1298 · function

```
UE::AnimationCore::__anon37357a730702(const FBoneWeight& A, const FBoneWeight& B)
```

Лямбда AST · строки 1298–1300

```
1298 Захват лямбды — []
1299 Возвращает A.GetRawWeight() > B.GetRawWeight()
```

<a id="sym-1166285"></a>

## UE::AnimationCore::FBoneWeights::SetBoneWeight

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 1303 · function

```
bool UE::AnimationCore::FBoneWeights::SetBoneWeight(FBoneWeight InBoneWeight,const FBoneWeightsSettings & InSettings)
```

AST · строки 1303–1310

```
1308 Объявляет — FArrayWrapper W(BoneWeights);
1309 Возвращает W.AddBoneWeight(InBoneWeight, InSettings)
```

<a id="sym-1166286"></a>

## UE::AnimationCore::FBoneWeights::RemoveBoneWeight

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 1313 · function

```
bool UE::AnimationCore::FBoneWeights::RemoveBoneWeight(FBoneIndexType InBoneIndex,const FBoneWeightsSettings & InSettings)
```

AST · строки 1313–1320

```
1318 Объявляет — FArrayWrapper W(BoneWeights);
1319 Возвращает W.RemoveBoneWeight(InBoneIndex, InSettings)
```

<a id="sym-1166287"></a>

## UE::AnimationCore::FBoneWeights::Renormalize

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 1323 · function

```
void UE::AnimationCore::FBoneWeights::Renormalize(const FBoneWeightsSettings & InSettings)
```

AST · строки 1323–1327

```
1325 Объявляет — FArrayWrapper W(BoneWeights);
1326 Возвращает W.Renormalize(InSettings)
```

<a id="sym-1166288"></a>

## UE::AnimationCore::FBoneWeights::Create

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 1330 · function

```
FBoneWeights UE::AnimationCore::FBoneWeights::Create(const FBoneIndexType InBones[MaxInlineBoneWeightCount],const uint16 InInfluences[MaxInlineBoneWeightCount],const FBoneWeightsSettings & InSettings)
```

AST · строки 1330–1340

```
1336 Объявляет — FBoneWeights Result;
1337 Объявляет — FArrayWrapper W(Result.BoneWeights);
1338 Вызывает W.SetBoneWeights(InBones, InInfluences, InSettings)
1339 Возвращает Result
```

<a id="sym-1166289"></a>

## UE::AnimationCore::FBoneWeights::Create

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 1343 · function

```
FBoneWeights UE::AnimationCore::FBoneWeights::Create(const FBoneIndexType * InBones,const float * InInfluences,int32 NumEntries,const FBoneWeightsSettings & InSettings)
```

AST · строки 1343–1354

```
1350 Объявляет — FBoneWeights Result;
1351 Объявляет — FArrayWrapper W(Result.BoneWeights);
1352 Вызывает W.SetBoneWeights(InBones, InInfluences, NumEntries, InSettings)
1353 Возвращает Result
```

<a id="sym-1166290"></a>

## UE::AnimationCore::FBoneWeights::Create

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 1357 · function

```
FBoneWeights UE::AnimationCore::FBoneWeights::Create(TArrayView<const FBoneWeight> InBoneWeights,const FBoneWeightsSettings & InSettings)
```

AST · строки 1357–1365

```
1362 Объявляет — FBoneWeights Result;
1363 Вызывает FArrayWrapper(Result.BoneWeights).SetBoneWeights(InBoneWeights, InSettings)
1364 Возвращает Result
```

<a id="sym-1166291"></a>

## UE::AnimationCore::FBoneWeights::Blend

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 1368 · function

```
FBoneWeights UE::AnimationCore::FBoneWeights::Blend(const FBoneWeights & InA,const FBoneWeights & InB,float InBias,const FBoneWeightsSettings & InSettings)
```

AST · строки 1368–1381

```
1375 Объявляет — FBoneWeights Result;
1376 Объявляет — FArrayWrapper W(Result.BoneWeights);
1377 Объявляет — FArrayWrapper A(const_cast<FBoneWeights&>(InA).BoneWeights);
1378 Объявляет — FArrayWrapper B(const_cast<FBoneWeights&>(InB).BoneWeights);
1379 Вызывает W.Blend(A, B, InBias, InSettings)
1380 Возвращает Result
```

<a id="sym-1166292"></a>

## UE::AnimationCore::FBoneWeights::Blend

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 1383 · function

```
FBoneWeights UE::AnimationCore::FBoneWeights::Blend(const FBoneWeights & InA,const FBoneWeights & InB,const FBoneWeights & InC,float InBaryX,float InBaryY,float InBaryZ,const FBoneWeightsSettings & InSettings)
```

AST · строки 1383–1410

```
1392 Если (FMath::IsNearlyZero(InBaryY + InBaryZ) == false)
1394   Объявляет — const float BCW = InBaryZ / (InBaryY + InBaryZ);
1398   Объявляет — FBoneWeightsSettings FirstBlendSettings;
1399   Вызывает FirstBlendSettings.SetNormalizeType(UE::AnimationCore::EBoneWeightNormalizeType::None)
1400   Вызывает FirstBlendSettings.SetMaxWeightCount(InB.Num() + InC.Num())
1402   Объявляет — const FBoneWeights BC = FBoneWeights::Blend(InB, InC, BCW, FirstBlendSettings);
1403   Объявляет — const FBoneWeights BCA = FBoneWeights::Blend(BC, InA, InBaryX, InSettings);
1404   Возвращает BCA
1406 Иначе
1408   Возвращает InA
```

<a id="sym-1166293"></a>

## GetTypeHash

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 1421 · function

```
uint32 GetTypeHash(const UE::AnimationCore::FBoneWeight & InBoneWeight)
```

Возвращает результат InBoneWeight.GetTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1421–1426

```
1425 Возвращает InBoneWeight.GetTypeHash()
```

<a id="sym-1166294"></a>

## operator <<

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 1428 · function

```
FArchive & operator <<(FArchive & InArchive,UE::AnimationCore::FBoneWeight & InOutBoneWeight)
```

Границы Ctags · строки 1428–1435

```
1433 Вызывает InOutBoneWeight.Serialize(InArchive)
1434 Возвращает InArchive
```

<a id="sym-1166295"></a>

## GetTypeHash

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 1437 · function

```
uint32 GetTypeHash(const UE::AnimationCore::FBoneWeights & InBoneWeights)
```

Возвращает результат InBoneWeights.GetTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1437–1440

```
1439 Возвращает InBoneWeights.GetTypeHash()
```

<a id="sym-1166296"></a>

## operator <<

Source/Runtime/AnimationCore/Public/BoneWeights.h, строка 1442 · function

```
FArchive & operator <<(FArchive & InArchive,UE::AnimationCore::FBoneWeights & InOutBoneWeights)
```

Границы Ctags · строки 1442–1448

```
1446 Вызывает InOutBoneWeights.Serialize(InArchive)
1447 Возвращает InArchive
```

<a id="sym-1166297"></a>

## FCCDIKChainLink::GENERATED_USTRUCT_BODY

Source/Runtime/AnimationCore/Public/CCDIK.h, строка 19 · prototype

```
FCCDIKChainLink::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1166298"></a>

## FCCDIKChainLink::FCCDIKChainLink

Source/Runtime/AnimationCore/Public/CCDIK.h, строка 37 · function

```
FCCDIKChainLink::FCCDIKChainLink()
```

AST · строки 37–41

```
38 Инициализирует — : TransformIndex(INDEX_NONE) , CurrentAngleDelta(0.0)
40 Пустое тело функции.
```

<a id="sym-1166299"></a>

## FCCDIKChainLink::FCCDIKChainLink

Source/Runtime/AnimationCore/Public/CCDIK.h, строка 43 · function

```
FCCDIKChainLink::FCCDIKChainLink(const FTransform & InTransform,const FTransform & InLocalTransform,const int32 & InTransformIndex)
```

AST · строки 43–49

```
44 Инициализирует — : Transform(InTransform) , LocalTransform(InLocalTransform) , TransformIndex(InTransformIndex) , CurrentAngleDelta(0.0)
48 Пустое тело функции.
```

<a id="sym-1166300"></a>

## AnimationCore::SolveCCDIK

Source/Runtime/AnimationCore/Public/CCDIK.h, строка 54 · prototype

```
bool AnimationCore::SolveCCDIK(TArray<FCCDIKChainLink> & InOutChain,const FVector & TargetPosition,float Precision,int32 MaxIteration,bool bStartFromTail,bool bEnableRotationLimit,const TArray<float> & RotationLimitPerJoints)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166114)

<a id="sym-1166301"></a>

## FAxis::GENERATED_USTRUCT_BODY

Source/Runtime/AnimationCore/Public/CommonAnimTypes.h, строка 15 · prototype

```
FAxis::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1166302"></a>

## FAxis::FAxis

Source/Runtime/AnimationCore/Public/CommonAnimTypes.h, строка 23 · function

```
FAxis::FAxis(const FVector & InAxis=FVector::ForwardVector)
```

AST · строки 23–27

```
24 Инициализирует — : bInLocalSpace(true)
26 Записывает в Axis значение InAxis.GetSafeNormal()
```

<a id="sym-1166303"></a>

## FAxis::GetTransformedAxis

Source/Runtime/AnimationCore/Public/CommonAnimTypes.h, строка 30 · function

```
FVector FAxis::GetTransformedAxis(const FTransform & ComponentSpaceTransform) const
```

AST · строки 30–39

```
32 Если (bInLocalSpace)
34   Возвращает ComponentSpaceTransform.TransformVectorNoScale(Axis)
38 Возвращает Axis
```

<a id="sym-1166304"></a>

## FAxis::Initialize

Source/Runtime/AnimationCore/Public/CommonAnimTypes.h, строка 42 · function

```
void FAxis::Initialize()
```

AST · строки 42–45

```
44 Записывает в Axis значение Axis.GetSafeNormal()
```

<a id="sym-1166305"></a>

## FAxis::IsValid

Source/Runtime/AnimationCore/Public/CommonAnimTypes.h, строка 48 · function

```
bool FAxis::IsValid() const
```

Возвращает результат Axis.IsNormalized без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает Axis.IsNormalized()
```

<a id="sym-1166306"></a>

## operator <<

Source/Runtime/AnimationCore/Public/CommonAnimTypes.h, строка 53 · function

```
FArchive & operator <<(FArchive & Ar,FAxis & D)
```

Границы Ctags · строки 53–59

```
55 Операция — Ar << D.Axis
56 Операция — Ar << D.bInLocalSpace
58 Возвращает Ar
```

<a id="sym-1166307"></a>

## FFilterOptionPerAxis::GENERATED_USTRUCT_BODY

Source/Runtime/AnimationCore/Public/Constraint.h, строка 44 · prototype

```
FFilterOptionPerAxis::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1166308"></a>

## FFilterOptionPerAxis::FFilterOptionPerAxis

Source/Runtime/AnimationCore/Public/Constraint.h, строка 55 · function

```
FFilterOptionPerAxis::FFilterOptionPerAxis()
```

AST · строки 55–59

```
56 Инициализирует — : bX(true) , bY(true) , bZ(true)
59 Пустое тело функции.
```

<a id="sym-1166309"></a>

## FFilterOptionPerAxis::FFilterOptionPerAxis

Source/Runtime/AnimationCore/Public/Constraint.h, строка 61 · function

```
FFilterOptionPerAxis::FFilterOptionPerAxis(bool X,bool Y,bool Z)
```

AST · строки 61–65

```
62 Инициализирует — : bX(X) , bY(Y) , bZ(Z)
65 Пустое тело функции.
```

<a id="sym-1166310"></a>

## FFilterOptionPerAxis::FilterVector

Source/Runtime/AnimationCore/Public/Constraint.h, строка 67 · function

```
void FFilterOptionPerAxis::FilterVector(FVector & Input,const FVector & ResetValue=FVector::ZeroVector) const
```

AST · строки 67–83

```
69 Если (!bX)
71   Записывает в Input.X значение ResetValue.X
74 Если (!bY)
76   Записывает в Input.Y значение ResetValue.Y
79 Если (!bZ)
81   Записывает в Input.Z значение ResetValue.Z
```

<a id="sym-1166311"></a>

## FFilterOptionPerAxis::FilterQuat

Source/Runtime/AnimationCore/Public/Constraint.h, строка 85 · function

```
void FFilterOptionPerAxis::FilterQuat(FQuat & Input,const FQuat & ResetValue=FQuat::Identity) const
```

AST · строки 85–92

```
87 Объявляет — FRotator Rotator = Input.Rotator();
89 Вызывает FilterRotator(Rotator, ResetValue.Rotator())
91 Записывает в Input значение Rotator.Quaternion()
```

<a id="sym-1166312"></a>

## FFilterOptionPerAxis::FilterRotator

Source/Runtime/AnimationCore/Public/Constraint.h, строка 94 · function

```
void FFilterOptionPerAxis::FilterRotator(FRotator & Input,const FRotator & ResetValue=FRotator::ZeroRotator) const
```

AST · строки 94–110

```
96 Если (!bX)
98   Записывает в Input.Roll значение ResetValue.Roll
101 Если (!bY)
103   Записывает в Input.Pitch значение ResetValue.Pitch
106 Если (!bZ)
108   Записывает в Input.Yaw значение ResetValue.Yaw
```

<a id="sym-1166313"></a>

## operator <<

Source/Runtime/AnimationCore/Public/Constraint.h, строка 112 · function

```
FArchive & operator <<(FArchive & Ar,FFilterOptionPerAxis & D)
```

Границы Ctags · строки 112–119

```
114 Операция — Ar << D.bX
115 Операция — Ar << D.bY
116 Операция — Ar << D.bZ
118 Возвращает Ar
```

<a id="sym-1166314"></a>

## FFilterOptionPerAxis::IsValid

Source/Runtime/AnimationCore/Public/Constraint.h, строка 121 · function

```
bool FFilterOptionPerAxis::IsValid() const
```

AST · строки 121–125

```
124 Возвращает bX || bY || bZ
```

<a id="sym-1166315"></a>

## FFilterOptionPerAxis::HasNoEffect

Source/Runtime/AnimationCore/Public/Constraint.h, строка 127 · function

```
bool FFilterOptionPerAxis::HasNoEffect() const
```

AST · строки 127–131

```
130 Возвращает bX && bY && bZ
```

<a id="sym-1166316"></a>

## FTransformFilter::FilterTransform

Source/Runtime/AnimationCore/Public/Constraint.h, строка 149 · function

```
void FTransformFilter::FilterTransform(FTransform & Input) const
```

AST · строки 149–162

```
151 Объявляет — FVector Location = Input.GetLocation();
152 Вызывает TranslationFilter.FilterVector(Location)
153 Вызывает Input.SetLocation(Location)
155 Объявляет — FQuat Rotation = Input.GetRotation();
156 Вызывает RotationFilter.FilterQuat(Rotation)
157 Вызывает Input.SetRotation(Rotation)
159 Объявляет — FVector Scale3D = Input.GetScale3D();
160 Вызывает ScaleFilter.FilterVector(Scale3D, FVector::OneVector)
161 Вызывает Input.SetScale3D(Scale3D)
```

<a id="sym-1166317"></a>

## FTransformFilter::FilterTransform

Source/Runtime/AnimationCore/Public/Constraint.h, строка 164 · function

```
void FTransformFilter::FilterTransform(FEulerTransform & Input) const
```

AST · строки 164–177

```
166 Объявляет — FVector Location = Input.Location;
167 Вызывает TranslationFilter.FilterVector(Location)
168 Записывает в Input.Location значение Location
170 Объявляет — FRotator Rotation = Input.Rotation;
171 Вызывает RotationFilter.FilterRotator(Rotation)
172 Записывает в Input.Rotation значение Rotation
174 Объявляет — FVector Scale = Input.Scale;
175 Вызывает ScaleFilter.FilterVector(Scale, FVector::OneVector)
176 Записывает в Input.Scale значение Scale
```

<a id="sym-1166318"></a>

## FConstraintDescription::GENERATED_USTRUCT_BODY

Source/Runtime/AnimationCore/Public/Constraint.h, строка 184 · prototype

```
FConstraintDescription::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1166319"></a>

## FConstraintDescription::FConstraintDescription

Source/Runtime/AnimationCore/Public/Constraint.h, строка 208 · function

```
FConstraintDescription::FConstraintDescription()
```

AST · строки 208–214

```
209 Инициализирует — : bTranslation(true) , bRotation(true) , bScale(false) , bParent(false)
213 Пустое тело функции.
```

<a id="sym-1166320"></a>

## operator <<

Source/Runtime/AnimationCore/Public/Constraint.h, строка 216 · function

```
FArchive & operator <<(FArchive & Ar,FConstraintDescription & D)
```

Границы Ctags · строки 216–227

```
218 Операция — Ar << D.bTranslation
219 Операция — Ar << D.bRotation
220 Операция — Ar << D.bScale
221 Операция — Ar << D.bParent
222 Операция — Ar << D.TranslationAxes
223 Операция — Ar << D.RotationAxes
224 Операция — Ar << D.ScaleAxes
226 Возвращает Ar
```

<a id="sym-1166321"></a>

## FConstraintOffset::GENERATED_USTRUCT_BODY

Source/Runtime/AnimationCore/Public/Constraint.h, строка 239 · prototype

```
FConstraintOffset::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1166322"></a>

## FConstraintOffset::FConstraintOffset

Source/Runtime/AnimationCore/Public/Constraint.h, строка 253 · function

```
FConstraintOffset::FConstraintOffset()
```

AST · строки 253–258

```
254 Инициализирует — : Translation(FVector::ZeroVector) , Rotation(FQuat::Identity) , Scale(FVector::OneVector) , Parent(FTransform::Identity)
258 Пустое тело функции.
```

<a id="sym-1166323"></a>

## FConstraintOffset::ApplyInverseOffset

Source/Runtime/AnimationCore/Public/Constraint.h, строка 261 · prototype

```
void FConstraintOffset::ApplyInverseOffset(const FTransform & InTarget,FTransform & OutSource) const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166116)

Комментарий исходника

```
Apply the Inverse offset
```

<a id="sym-1166324"></a>

## FConstraintOffset::SaveInverseOffset

Source/Runtime/AnimationCore/Public/Constraint.h, строка 263 · prototype

```
void FConstraintOffset::SaveInverseOffset(const FTransform & Source,const FTransform & Target,const FConstraintDescription & Operator)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166117)

Комментарий исходника

```
Save the Inverse offset
```

<a id="sym-1166325"></a>

## FConstraintOffset::Reset

Source/Runtime/AnimationCore/Public/Constraint.h, строка 265 · function

```
void FConstraintOffset::Reset()
```

AST · строки 265–271

```
267 Записывает в Translation значение FVector::ZeroVector
268 Записывает в Rotation значение FQuat::Identity
269 Записывает в Scale значение FVector::OneVector
270 Записывает в Parent значение FTransform::Identity
```

<a id="sym-1166326"></a>

## operator <<

Source/Runtime/AnimationCore/Public/Constraint.h, строка 273 · function

```
FArchive & operator <<(FArchive & Ar,FConstraintOffset & D)
```

Границы Ctags · строки 273–281

```
275 Операция — Ar << D.Translation
276 Операция — Ar << D.Rotation
277 Операция — Ar << D.Scale
278 Операция — Ar << D.Parent
280 Возвращает Ar
```

<a id="sym-1166327"></a>

## FTransformConstraint::GENERATED_USTRUCT_BODY

Source/Runtime/AnimationCore/Public/Constraint.h, строка 287 · prototype

```
FTransformConstraint::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1166328"></a>

## FTransformConstraint::FTransformConstraint

Source/Runtime/AnimationCore/Public/Constraint.h, строка 307 · function

```
FTransformConstraint::FTransformConstraint()
```

AST · строки 307–312

```
308 Инициализирует — : SourceNode(NAME_None) , TargetNode(NAME_None) , Weight(1.f) , bMaintainOffset(true)
312 Пустое тело функции.
```

<a id="sym-1166329"></a>

## operator <<

Source/Runtime/AnimationCore/Public/Constraint.h, строка 314 · function

```
FArchive & operator <<(FArchive & Ar,FTransformConstraint & D)
```

Границы Ctags · строки 314–323

```
316 Операция — Ar << D.Operator
317 Операция — Ar << D.SourceNode
318 Операция — Ar << D.TargetNode
319 Операция — Ar << D.Weight
320 Операция — Ar << D.bMaintainOffset
322 Возвращает Ar
```

<a id="sym-1166330"></a>

## FConstraintDescriptionEx::GENERATED_USTRUCT_BODY

Source/Runtime/AnimationCore/Public/Constraint.h, строка 347 · prototype

```
FConstraintDescriptionEx::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1166331"></a>

## FConstraintDescriptionEx::~FConstraintDescriptionEx

Source/Runtime/AnimationCore/Public/Constraint.h, строка 352 · prototype

```
FConstraintDescriptionEx::~FConstraintDescriptionEx()
```

Явное объявление · строки 352–352

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1166332"></a>

## FConstraintDescriptionEx::AccumulateConstraintTransform

Source/Runtime/AnimationCore/Public/Constraint.h, строка 365 · prototype

```
void FConstraintDescriptionEx::AccumulateConstraintTransform(const FTransform & TargetTransform,const FTransform & CurrentTransform,const FTransform & CurrentParentTransform,float Weight,FMultiTransformBlendHelper & BlendHelperInLocalSpace) const
```

Явное объявление · строки 365–365

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1166333"></a>

## FConstraintDescriptionEx::DoesAffectRotation

Source/Runtime/AnimationCore/Public/Constraint.h, строка 372 · function

```
bool FConstraintDescriptionEx::DoesAffectRotation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 372–372

```
372 Возвращает false
```

<a id="sym-1166334"></a>

## FConstraintDescriptionEx::DoesAffectTranslation

Source/Runtime/AnimationCore/Public/Constraint.h, строка 373 · function

```
bool FConstraintDescriptionEx::DoesAffectTranslation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 373–373

```
373 Возвращает false
```

<a id="sym-1166335"></a>

## FConstraintDescriptionEx::DoesAffectScale

Source/Runtime/AnimationCore/Public/Constraint.h, строка 374 · function

```
bool FConstraintDescriptionEx::DoesAffectScale() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 374–374

```
374 Возвращает false
```

<a id="sym-1166336"></a>

## FConstraintDescriptionEx::DoesAffectTransform

Source/Runtime/AnimationCore/Public/Constraint.h, строка 379 · function

```
bool FConstraintDescriptionEx::DoesAffectTransform() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 379–379

```
379 Возвращает false
```

<a id="sym-1166337"></a>

## FConstraintDescriptionEx::GetDisplayString

Source/Runtime/AnimationCore/Public/Constraint.h, строка 381 · prototype

```
FString FConstraintDescriptionEx::GetDisplayString() const
```

Явное объявление · строки 381–381

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1166338"></a>

## FConstraintDescriptionEx::Serialize

Source/Runtime/AnimationCore/Public/Constraint.h, строка 386 · function

```
void FConstraintDescriptionEx::Serialize(FArchive & Ar)
```

AST · строки 386–389

```
388 Операция — Ar << AxesFilterOption
```

<a id="sym-1166339"></a>

## operator <<

Source/Runtime/AnimationCore/Public/Constraint.h, строка 391 · function

```
FArchive & operator <<(FArchive & Ar,FConstraintDescriptionEx & D)
```

Границы Ctags · строки 391–395

```
393 Вызывает D.Serialize(Ar)
394 Возвращает Ar
```

<a id="sym-1166340"></a>

## FTransformConstraintDescription::GENERATED_USTRUCT_BODY

Source/Runtime/AnimationCore/Public/Constraint.h, строка 421 · prototype

```
FTransformConstraintDescription::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1166341"></a>

## FTransformConstraintDescription::FTransformConstraintDescription

Source/Runtime/AnimationCore/Public/Constraint.h, строка 426 · function

```
FTransformConstraintDescription::FTransformConstraintDescription(const ETransformConstraintType InType=ETransformConstraintType::Translation)
```

AST · строки 426–428

```
427 Инициализирует — :TransformType (InType)
428 Пустое тело функции.
```

<a id="sym-1166342"></a>

## FTransformConstraintDescription::AccumulateConstraintTransform

Source/Runtime/AnimationCore/Public/Constraint.h, строка 430 · prototype

```
void FTransformConstraintDescription::AccumulateConstraintTransform(const FTransform & TargetTransform,const FTransform & CurrentTransform,const FTransform & CurrentParentTransform,float Weight,FMultiTransformBlendHelper & BlendHelperInLocalSpace) const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166121)

<a id="sym-1166343"></a>

## FTransformConstraintDescription::DoesAffectRotation

Source/Runtime/AnimationCore/Public/Constraint.h, строка 431 · function

```
bool FTransformConstraintDescription::DoesAffectRotation() const
```

Результат определяет оператор == для левого операнда TransformType и правого операнда ETransformConstraintType::Rotation.

AST · строки 431–431

```
431 Возвращает TransformType == ETransformConstraintType::Rotation
```

<a id="sym-1166344"></a>

## FTransformConstraintDescription::DoesAffectTranslation

Source/Runtime/AnimationCore/Public/Constraint.h, строка 432 · function

```
bool FTransformConstraintDescription::DoesAffectTranslation() const
```

Результат определяет оператор == для левого операнда TransformType и правого операнда ETransformConstraintType::Translation.

AST · строки 432–432

```
432 Возвращает TransformType == ETransformConstraintType::Translation
```

<a id="sym-1166345"></a>

## FTransformConstraintDescription::DoesAffectScale

Source/Runtime/AnimationCore/Public/Constraint.h, строка 433 · function

```
bool FTransformConstraintDescription::DoesAffectScale() const
```

Результат определяет оператор == для левого операнда TransformType и правого операнда ETransformConstraintType::Scale.

AST · строки 433–433

```
433 Возвращает TransformType == ETransformConstraintType::Scale
```

<a id="sym-1166346"></a>

## FTransformConstraintDescription::DoesAffectTransform

Source/Runtime/AnimationCore/Public/Constraint.h, строка 434 · function

```
bool FTransformConstraintDescription::DoesAffectTransform() const
```

Результат определяет оператор == для левого операнда TransformType и правого операнда ETransformConstraintType::Parent.

AST · строки 434–434

```
434 Возвращает TransformType == ETransformConstraintType::Parent
```

<a id="sym-1166347"></a>

## FTransformConstraintDescription::GetDisplayString

Source/Runtime/AnimationCore/Public/Constraint.h, строка 436 · function

```
FString FTransformConstraintDescription::GetDisplayString() const
```

AST · строки 436–453

```
438 Выбор ветви — switch (TransformType)
440   Ветка ETransformConstraintType::Parent
441     Возвращает TEXT("Parent")
442   Ветка ETransformConstraintType::Translation
443     Возвращает TEXT("Translation")
444   Ветка ETransformConstraintType::Rotation
445     Возвращает TEXT("Rotation")
446   Ветка ETransformConstraintType::Scale
447     Возвращает TEXT("Scale")
448   Ветка default
449     Вызывает ensure(false)
452 Возвращает TEXT("None")
```

<a id="sym-1166348"></a>

## FTransformConstraintDescription::Serialize

Source/Runtime/AnimationCore/Public/Constraint.h, строка 455 · function

```
void FTransformConstraintDescription::Serialize(FArchive & Ar)
```

AST · строки 455–459

```
457 Вызывает FConstraintDescriptionEx::Serialize(Ar)
458 Операция — Ar << TransformType
```

<a id="sym-1166349"></a>

## FAimConstraintDescription::GENERATED_USTRUCT_BODY

Source/Runtime/AnimationCore/Public/Constraint.h, строка 466 · prototype

```
FAimConstraintDescription::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1166350"></a>

## FAimConstraintDescription::FAimConstraintDescription

Source/Runtime/AnimationCore/Public/Constraint.h, строка 477 · function

```
FAimConstraintDescription::FAimConstraintDescription()
```

AST · строки 477–483

```
478 Инициализирует — : LookAt_Axis() , LookUp_Axis(FVector::UpVector) , bUseLookUp(false) , LookUpTarget(ForceInitToZero)
482 Пустое тело функции.
```

<a id="sym-1166351"></a>

## FAimConstraintDescription::AccumulateConstraintTransform

Source/Runtime/AnimationCore/Public/Constraint.h, строка 485 · prototype

```
void FAimConstraintDescription::AccumulateConstraintTransform(const FTransform & TargetTransform,const FTransform & CurrentTransform,const FTransform & CurrentParentTransform,float Weight,FMultiTransformBlendHelper & BlendHelperInLocalSpace) const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166122)

<a id="sym-1166352"></a>

## FAimConstraintDescription::DoesAffectRotation

Source/Runtime/AnimationCore/Public/Constraint.h, строка 486 · function

```
bool FAimConstraintDescription::DoesAffectRotation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 486–486

```
486 Возвращает true
```

<a id="sym-1166353"></a>

## FAimConstraintDescription::GetDisplayString

Source/Runtime/AnimationCore/Public/Constraint.h, строка 487 · function

```
FString FAimConstraintDescription::GetDisplayString() const
```

Возвращает результат TEXT с аргументами "Aim". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 487–490

```
489 Возвращает TEXT("Aim")
```

<a id="sym-1166354"></a>

## FAimConstraintDescription::Serialize

Source/Runtime/AnimationCore/Public/Constraint.h, строка 492 · function

```
void FAimConstraintDescription::Serialize(FArchive & Ar)
```

AST · строки 492–499

```
494 Вызывает FConstraintDescriptionEx::Serialize(Ar)
496 Операция — Ar << LookAt_Axis
497 Операция — Ar << LookUp_Axis
498 Операция — Ar << bUseLookUp
```

<a id="sym-1166355"></a>

## FConstraintDescriptor::GENERATED_USTRUCT_BODY

Source/Runtime/AnimationCore/Public/Constraint.h, строка 511 · prototype

```
FConstraintDescriptor::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1166356"></a>

## FConstraintDescriptor::FConstraintDescriptor

Source/Runtime/AnimationCore/Public/Constraint.h, строка 518 · function

```
FConstraintDescriptor::FConstraintDescriptor()
```

AST · строки 518–522

```
519 Инициализирует — : Type(EConstraintType::MAX) , ConstraintDescription(nullptr)
521 Пустое тело функции.
```

<a id="sym-1166357"></a>

## FConstraintDescriptor::FConstraintDescriptor

Source/Runtime/AnimationCore/Public/Constraint.h, строка 524 · function

```
FConstraintDescriptor::FConstraintDescriptor(const FTransformConstraintDescription & InT)
```

AST · строки 524–529

```
525 Инициализирует — : Type(EConstraintType::Transform) , ConstraintDescription(nullptr)
528 Вызывает Set(InT)
```

<a id="sym-1166358"></a>

## FConstraintDescriptor::FConstraintDescriptor

Source/Runtime/AnimationCore/Public/Constraint.h, строка 531 · function

```
FConstraintDescriptor::FConstraintDescriptor(const FAimConstraintDescription & InA)
```

AST · строки 531–536

```
532 Инициализирует — : Type(EConstraintType::Aim) , ConstraintDescription(nullptr)
535 Вызывает Set(InA)
```

<a id="sym-1166359"></a>

## FConstraintDescriptor::FConstraintDescriptor

Source/Runtime/AnimationCore/Public/Constraint.h, строка 538 · function

```
FConstraintDescriptor::FConstraintDescriptor(const FConstraintDescriptor & InOther)
```

AST · строки 538–542

```
539 Инициализирует — : ConstraintDescription(nullptr)
541 Записывает в *this значение InOther
```

<a id="sym-1166360"></a>

## FConstraintDescriptor::GetDisplayString

Source/Runtime/AnimationCore/Public/Constraint.h, строка 544 · function

```
FString FConstraintDescriptor::GetDisplayString() const
```

AST · строки 544–552

```
546 Если (ConstraintDescription)
548   Возвращает ConstraintDescription->GetDisplayString()
551 Возвращает TEXT("Null")
```

<a id="sym-1166361"></a>

## FConstraintDescriptor::operator =

Source/Runtime/AnimationCore/Public/Constraint.h, строка 554 · function

```
FConstraintDescriptor & FConstraintDescriptor::operator =(const FConstraintDescriptor & Other)
```

Границы Ctags · строки 554–572

```
556 Вызывает this->Clear()
558 Записывает в this->Type значение Other.Type
559 Если (Other.IsValid())
561   Если (Other.Type == EConstraintType::Transform)
563     Вызывает this->Set(*Other.GetTypedConstraint<FTransformConstraintDescription>())
565   Иначе
565     Если (Other.Type == EConstraintType::Aim)
567       Вызывает this->Set(*Other.GetTypedConstraint<FAimConstraintDescription>())
571 Возвращает *this
```

<a id="sym-1166362"></a>

## FConstraintDescriptor::Set

Source/Runtime/AnimationCore/Public/Constraint.h, строка 575 · function

```
void FConstraintDescriptor::Set(const FAimConstraintDescription & InA)
```

AST · строки 575–579

```
577 Вызывает Clear()
578 Записывает в ConstraintDescription значение new FAimConstraintDescription(InA)
```

<a id="sym-1166363"></a>

## FConstraintDescriptor::Set

Source/Runtime/AnimationCore/Public/Constraint.h, строка 581 · function

```
void FConstraintDescriptor::Set(const FTransformConstraintDescription & InT)
```

AST · строки 581–585

```
583 Вызывает Clear()
584 Записывает в ConstraintDescription значение new FTransformConstraintDescription(InT)
```

<a id="sym-1166364"></a>

## FConstraintDescriptor::Clear

Source/Runtime/AnimationCore/Public/Constraint.h, строка 587 · function

```
void FConstraintDescriptor::Clear()
```

AST · строки 587–594

```
589 Если (ConstraintDescription)
591   Операция — delete ConstraintDescription
592   Записывает в ConstraintDescription значение nullptr
```

<a id="sym-1166365"></a>

## FConstraintDescriptor::GetTypedConstraint

Source/Runtime/AnimationCore/Public/Constraint.h, строка 599 · function

```
T * FConstraintDescriptor::GetTypedConstraint() const
```

AST · строки 599–602

```
601 Возвращает static_cast<T*>(ConstraintDescription)
```

<a id="sym-1166366"></a>

## FConstraintDescriptor::~FConstraintDescriptor

Source/Runtime/AnimationCore/Public/Constraint.h, строка 604 · function

```
FConstraintDescriptor::~FConstraintDescriptor()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 604–607

```
606 Вызывает Clear()
```

<a id="sym-1166367"></a>

## operator <<

Source/Runtime/AnimationCore/Public/Constraint.h, строка 608 · function

```
FArchive & operator <<(FArchive & Ar,FConstraintDescriptor & D)
```

Границы Ctags · строки 608–630

```
610 Операция — Ar << D.Type
612 Если (D.Type == EConstraintType::Transform)
614   Объявляет — FTransformConstraintDescription Trans;
615   Операция — Ar << Trans
616   Вызывает D.Set(Trans)
618 Иначе
618   Если (D.Type == EConstraintType::Aim)
620     Объявляет — FAimConstraintDescription Aim;
621     Операция — Ar << Aim
622     Вызывает D.Set(Aim)
624   Иначе
626     Вызывает ensure(false)
629 Возвращает Ar
```

<a id="sym-1166368"></a>

## FConstraintDescriptor::IsValid

Source/Runtime/AnimationCore/Public/Constraint.h, строка 632 · function

```
bool FConstraintDescriptor::IsValid() const
```

AST · строки 632–635

```
634 Возвращает (ConstraintDescription != nullptr)
```

<a id="sym-1166369"></a>

## FConstraintDescriptor::DoesAffectRotation

Source/Runtime/AnimationCore/Public/Constraint.h, строка 636 · function

```
bool FConstraintDescriptor::DoesAffectRotation() const
```

AST · строки 636–643

```
638 Если (ConstraintDescription)
640   Возвращает ConstraintDescription->DoesAffectRotation()
642 Возвращает false
```

<a id="sym-1166370"></a>

## FConstraintDescriptor::DoesAffectTranslation

Source/Runtime/AnimationCore/Public/Constraint.h, строка 645 · function

```
bool FConstraintDescriptor::DoesAffectTranslation() const
```

AST · строки 645–652

```
647 Если (ConstraintDescription)
649   Возвращает ConstraintDescription->DoesAffectTranslation()
651 Возвращает false
```

<a id="sym-1166371"></a>

## FConstraintDescriptor::DoesAffectScale

Source/Runtime/AnimationCore/Public/Constraint.h, строка 654 · function

```
bool FConstraintDescriptor::DoesAffectScale() const
```

AST · строки 654–661

```
656 Если (ConstraintDescription)
658   Возвращает ConstraintDescription->DoesAffectScale()
660 Возвращает false
```

<a id="sym-1166372"></a>

## FConstraintDescriptor::DoesAffectTransform

Source/Runtime/AnimationCore/Public/Constraint.h, строка 663 · function

```
bool FConstraintDescriptor::DoesAffectTransform() const
```

AST · строки 663–670

```
665 Если (ConstraintDescription)
667   Возвращает ConstraintDescription->DoesAffectTransform()
669 Возвращает false
```

<a id="sym-1166373"></a>

## FConstraintDescriptor::ApplyConstraintTransform

Source/Runtime/AnimationCore/Public/Constraint.h, строка 672 · function

```
void FConstraintDescriptor::ApplyConstraintTransform(const FTransform & TargetTransform,const FTransform & CurrentTransform,const FTransform & CurrentParentTransform,float Weight,FMultiTransformBlendHelper & BlendHelperInLocalSpace) const
```

AST · строки 672–678

```
674 Если (ConstraintDescription)
676   Возвращает ConstraintDescription->AccumulateConstraintTransform(TargetTransform, CurrentTransform, CurrentParentTransform, Weight, BlendHelperInLocalSpace)
```

<a id="sym-1166374"></a>

## FConstraintData::GENERATED_USTRUCT_BODY

Source/Runtime/AnimationCore/Public/Constraint.h, строка 688 · prototype

```
FConstraintData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1166375"></a>

## FConstraintData::FConstraintData

Source/Runtime/AnimationCore/Public/Constraint.h, строка 706 · function

```
FConstraintData::FConstraintData()
```

AST · строки 706–710

```
707 Инициализирует — : Weight(1.f) , bMaintainOffset(true) , Offset(FTransform::Identity)
710 Пустое тело функции.
```

<a id="sym-1166376"></a>

## FConstraintData::FConstraintData

Source/Runtime/AnimationCore/Public/Constraint.h, строка 712 · function

```
FConstraintData::FConstraintData(const FTransformConstraintDescription & InTrans,FName InTargetNode=NAME_None,float InWeight=1.f,bool bInMaintainOffset=true,const FTransform & InOffset=FTransform::Identity)
```

AST · строки 712–717

```
713 Инициализирует — : Constraint(InTrans) , Weight(InWeight) , bMaintainOffset(bInMaintainOffset) , Offset(InOffset)
717 Пустое тело функции.
```

<a id="sym-1166377"></a>

## FConstraintData::FConstraintData

Source/Runtime/AnimationCore/Public/Constraint.h, строка 719 · function

```
FConstraintData::FConstraintData(const FAimConstraintDescription & InAim,FName InTargetNode=NAME_None,float InWeight=1.f,bool bInMaintainOffset=true,const FTransform & InOffset=FTransform::Identity)
```

AST · строки 719–724

```
720 Инициализирует — : Constraint(InAim) , Weight(InWeight) , bMaintainOffset(bInMaintainOffset) , Offset(InOffset)
724 Пустое тело функции.
```

<a id="sym-1166378"></a>

## operator <<

Source/Runtime/AnimationCore/Public/Constraint.h, строка 726 · function

```
FArchive & operator <<(FArchive & Ar,FConstraintData & D)
```

Границы Ctags · строки 726–734

```
728 Операция — Ar << D.Constraint
729 Операция — Ar << D.Weight
730 Операция — Ar << D.bMaintainOffset
731 Операция — Ar << D.Offset
733 Возвращает Ar
```

<a id="sym-1166379"></a>

## FConstraintData::ApplyInverseOffset

Source/Runtime/AnimationCore/Public/Constraint.h, строка 736 · prototype

```
void FConstraintData::ApplyInverseOffset(const FTransform & InTarget,FTransform & OutSource,const FTransform & InBaseTransform) const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166118)

<a id="sym-1166380"></a>

## FConstraintData::SaveInverseOffset

Source/Runtime/AnimationCore/Public/Constraint.h, строка 737 · prototype

```
void FConstraintData::SaveInverseOffset(const FTransform & Source,const FTransform & Target,const FTransform & InBaseTransform)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166119)

<a id="sym-1166381"></a>

## FConstraintData::ResetOffset

Source/Runtime/AnimationCore/Public/Constraint.h, строка 738 · function

```
void FConstraintData::ResetOffset()
```

Выполняет присваивание Offset из FTransform::Identity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 738–741

```
740 Записывает в Offset значение FTransform::Identity
```

<a id="sym-1166382"></a>

## FConstraintData::ApplyConstraintTransform

Source/Runtime/AnimationCore/Public/Constraint.h, строка 743 · prototype

```
void FConstraintData::ApplyConstraintTransform(const FTransform & TargetTransform,const FTransform & InCurrentTransform,const FTransform & CurrentParentTransform,FMultiTransformBlendHelper & BlendHelperInLocalSpace) const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166120)

<a id="sym-1166383"></a>

## FEulerTransform::FEulerTransform

Source/Runtime/AnimationCore/Public/EulerTransform.h, строка 42 · function

```
FEulerTransform::FEulerTransform()
```

AST · строки 42–47

```
43 Инициализирует — : Location(ForceInitToZero) , Rotation(ForceInitToZero) , Scale(FVector::OneVector)
46 Пустое тело функции.
```

<a id="sym-1166384"></a>

## FEulerTransform::FEulerTransform

Source/Runtime/AnimationCore/Public/EulerTransform.h, строка 49 · function

```
FEulerTransform::FEulerTransform(const FVector & InLocation,const FRotator & InRotation,const FVector & InScale)
```

AST · строки 49–54

```
50 Инициализирует — : Location(InLocation) , Rotation(InRotation) , Scale(InScale)
53 Пустое тело функции.
```

<a id="sym-1166385"></a>

## FEulerTransform::FEulerTransform

Source/Runtime/AnimationCore/Public/EulerTransform.h, строка 56 · function

```
FEulerTransform::FEulerTransform(const FRotator & InRotation,const FVector & InLocation,const FVector & InScale)
```

AST · строки 56–61

```
57 Инициализирует — : Location(InLocation) , Rotation(InRotation) , Scale(InScale)
60 Пустое тело функции.
```

<a id="sym-1166386"></a>

## FEulerTransform::FEulerTransform

Source/Runtime/AnimationCore/Public/EulerTransform.h, строка 63 · function

```
FEulerTransform::FEulerTransform(const FTransform & InTransform)
```

AST · строки 63–69

```
64 Инициализирует — : Location(InTransform.GetLocation()) , Rotation(InTransform.GetRotation().Rotator()) , Scale(InTransform.GetScale3D())
67 Пустое тело функции.
```

<a id="sym-1166387"></a>

## FEulerTransform::ToFTransform

Source/Runtime/AnimationCore/Public/EulerTransform.h, строка 84 · function

```
FTransform FEulerTransform::ToFTransform() const
```

AST · строки 84–87

```
86 Возвращает FTransform(Rotation.Quaternion(), Location, Scale)
```

<a id="sym-1166388"></a>

## FEulerTransform::FromFTransform

Source/Runtime/AnimationCore/Public/EulerTransform.h, строка 90 · function

```
void FEulerTransform::FromFTransform(const FTransform & InTransform)
```

AST · строки 90–95

```
92 Записывает в Location значение InTransform.GetLocation()
93 Записывает в Rotation значение InTransform.GetRotation().Rotator()
94 Записывает в Scale значение InTransform.GetScale3D()
```

<a id="sym-1166389"></a>

## FEulerTransform::Equals

Source/Runtime/AnimationCore/Public/EulerTransform.h, строка 98 · function

```
bool FEulerTransform::Equals(const FEulerTransform & Other,FReal Tolerance=KINDA_SMALL_NUMBER) const
```

AST · строки 98–103

```
100 Возвращает Location.Equals(Other.Location, Tolerance) && Rotation.Equals(Other.Rotation, Tolerance) && Scale.Equals(Other.Scale, Tolerance)
```

<a id="sym-1166390"></a>

## FEulerTransform::GetLocation

Source/Runtime/AnimationCore/Public/EulerTransform.h, строка 105 · function

```
const FVector & FEulerTransform::GetLocation() const
```

Границы Ctags · строки 105–105

```
105 Возвращает Location
```

<a id="sym-1166391"></a>

## FEulerTransform::GetRotation

Source/Runtime/AnimationCore/Public/EulerTransform.h, строка 106 · function

```
FQuat FEulerTransform::GetRotation() const
```

Возвращает результат Rotation.Quaternion без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает Rotation.Quaternion()
```

<a id="sym-1166392"></a>

## FEulerTransform::Rotator

Source/Runtime/AnimationCore/Public/EulerTransform.h, строка 107 · function

```
const FRotator & FEulerTransform::Rotator() const
```

Границы Ctags · строки 107–107

```
107 Возвращает Rotation
```

<a id="sym-1166393"></a>

## FEulerTransform::GetScale3D

Source/Runtime/AnimationCore/Public/EulerTransform.h, строка 108 · function

```
const FVector & FEulerTransform::GetScale3D() const
```

Границы Ctags · строки 108–108

```
108 Возвращает Scale
```

<a id="sym-1166394"></a>

## FEulerTransform::SetLocation

Source/Runtime/AnimationCore/Public/EulerTransform.h, строка 109 · function

```
void FEulerTransform::SetLocation(const FVector & InValue)
```

Выполняет присваивание Location из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–109

```
109 Записывает в Location значение InValue
```

<a id="sym-1166395"></a>

## FEulerTransform::SetRotation

Source/Runtime/AnimationCore/Public/EulerTransform.h, строка 110 · function

```
void FEulerTransform::SetRotation(const FQuat & InValue)
```

AST · строки 110–110

```
110 Записывает в Rotation значение InValue.Rotator()
```

<a id="sym-1166396"></a>

## FEulerTransform::SetRotator

Source/Runtime/AnimationCore/Public/EulerTransform.h, строка 111 · function

```
void FEulerTransform::SetRotator(const FRotator & InValue)
```

Выполняет присваивание Rotation из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–111

```
111 Записывает в Rotation значение InValue
```

<a id="sym-1166397"></a>

## FEulerTransform::SetScale3D

Source/Runtime/AnimationCore/Public/EulerTransform.h, строка 112 · function

```
void FEulerTransform::SetScale3D(const FVector & InValue)
```

Выполняет присваивание Scale из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 112–112

```
112 Записывает в Scale значение InValue
```

<a id="sym-1166398"></a>

## FEulerTransform::NormalizeRotation

Source/Runtime/AnimationCore/Public/EulerTransform.h, строка 113 · function

```
void FEulerTransform::NormalizeRotation()
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-1166399"></a>

## TBaseStructure::Get

Source/Runtime/AnimationCore/Public/EulerTransform.h, строка 118 · function

```
UScriptStruct * TBaseStructure::Get()
```

Возвращает результат FEulerTransform::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает FEulerTransform::StaticStruct()
```

<a id="sym-1166400"></a>

## FFABRIKChainLink::GENERATED_USTRUCT_BODY

Source/Runtime/AnimationCore/Public/FABRIK.h, строка 26 · prototype

```
FFABRIKChainLink::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1166401"></a>

## FFABRIKChainLink::FFABRIKChainLink

Source/Runtime/AnimationCore/Public/FABRIK.h, строка 48 · function

```
FFABRIKChainLink::FFABRIKChainLink()
```

AST · строки 48–55

```
49 Инициализирует — : Position(FVector::ZeroVector) , Length(0.0) , BoneIndex(INDEX_NONE) , TransformIndex(INDEX_NONE) , DefaultDirToParent(FVector(-1.0, 0.0, 0.0))
54 Пустое тело функции.
```

<a id="sym-1166402"></a>

## FFABRIKChainLink::FFABRIKChainLink

Source/Runtime/AnimationCore/Public/FABRIK.h, строка 57 · function

```
FFABRIKChainLink::FFABRIKChainLink(const FVector & InPosition,const double InLength,const FCompactPoseBoneIndex & InBoneIndex,const int32 & InTransformIndex)
```

AST · строки 57–64

```
58 Инициализирует — : Position(InPosition) , Length(InLength) , BoneIndex(InBoneIndex.GetInt()) , TransformIndex(InTransformIndex) , DefaultDirToParent(FVector(-1.0, 0.0, 0.0))
63 Пустое тело функции.
```

<a id="sym-1166403"></a>

## FFABRIKChainLink::FFABRIKChainLink

Source/Runtime/AnimationCore/Public/FABRIK.h, строка 66 · function

```
FFABRIKChainLink::FFABRIKChainLink(const FVector & InPosition,const double InLength,const FCompactPoseBoneIndex & InBoneIndex,const int32 & InTransformIndex,const FVector & InDefaultDirToParent)
```

AST · строки 66–73

```
67 Инициализирует — : Position(InPosition) , Length(InLength) , BoneIndex(InBoneIndex.GetInt()) , TransformIndex(InTransformIndex) , DefaultDirToParent(InDefaultDirToParent)
72 Пустое тело функции.
```

<a id="sym-1166404"></a>

## FFABRIKChainLink::FFABRIKChainLink

Source/Runtime/AnimationCore/Public/FABRIK.h, строка 75 · function

```
FFABRIKChainLink::FFABRIKChainLink(const FVector & InPosition,const double InLength,const int32 InBoneIndex,const int32 InTransformIndex)
```

AST · строки 75–82

```
76 Инициализирует — : Position(InPosition) , Length(InLength) , BoneIndex(InBoneIndex) , TransformIndex(InTransformIndex) , DefaultDirToParent(FVector(-1.0, 0.0, 0.0))
81 Пустое тело функции.
```

<a id="sym-1166405"></a>

## AnimationCore::SolveFabrik

Source/Runtime/AnimationCore/Public/FABRIK.h, строка 100 · prototype

```
bool AnimationCore::SolveFabrik(TArray<FFABRIKChainLink> & InOutChain,const FVector & TargetPosition,double MaximumReach,double Precision,int32 MaxIteration)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166123)

Комментарий исходника

```
Fabrik solver

This solves FABRIK

@param	Chain				Array of chain data
@param	TargetPosition		Target for the IK
@param	MaximumReach		Maximum Reach
@param	Precision			Precision
@param	MaxIteration		Number of Max Iteration

@return  true if modified. False if not.
```

<a id="sym-1166406"></a>

## FNodeObject::FNodeObject

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 17 · function

```
FNodeObject::FNodeObject()
```

AST · строки 17–20

```
18 Инициализирует — : Name(NAME_None) , ParentName(NAME_None)
20 Пустое тело функции.
```

<a id="sym-1166407"></a>

## FNodeObject::FNodeObject

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 22 · function

```
FNodeObject::FNodeObject(const FName & InName,const FName & InParentName)
```

AST · строки 22–25

```
23 Инициализирует — : Name(InName) , ParentName(InParentName)
25 Пустое тело функции.
```

<a id="sym-1166408"></a>

## FNodeHierarchyData::GetTransform

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 55 · function

```
const FTransform & FNodeHierarchyData::GetTransform(int32 Index) const
```

Возвращает результат индексирования Transforms значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Transforms.

Границы Ctags · строки 55–58

```
57 Возвращает Transforms[Index]
```

<a id="sym-1166409"></a>

## FNodeHierarchyData::GetTransform

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 60 · function

```
FTransform & FNodeHierarchyData::GetTransform(int32 Index)
```

Возвращает результат индексирования Transforms значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Transforms.

Границы Ctags · строки 60–63

```
62 Возвращает Transforms[Index]
```

<a id="sym-1166410"></a>

## FNodeHierarchyData::SetTransform

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 65 · function

```
void FNodeHierarchyData::SetTransform(int32 Index,const FTransform & NewTransform)
```

AST · строки 65–69

```
67 Записывает в Transforms[Index] значение NewTransform
68 Вызывает Transforms[Index].NormalizeRotation()
```

<a id="sym-1166411"></a>

## FNodeHierarchyData::GetParentIndex

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 71 · function

```
int32 FNodeHierarchyData::GetParentIndex(int32 Index) const
```

Возвращает результат GetNodeIndex с аргументами Nodes[Index].ParentName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает GetNodeIndex(Nodes[Index].ParentName)
```

<a id="sym-1166412"></a>

## FNodeHierarchyData::GetParentName

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 76 · function

```
FName FNodeHierarchyData::GetParentName(int32 Index) const
```

AST · строки 76–79

```
78 Возвращает Nodes[Index].ParentName
```

<a id="sym-1166413"></a>

## FNodeHierarchyData::SetParentName

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 81 · function

```
void FNodeHierarchyData::SetParentName(int32 Index,FName NewParent)
```

AST · строки 81–84

```
83 Записывает в Nodes[Index].ParentName значение NewParent
```

<a id="sym-1166414"></a>

## FNodeHierarchyData::GetNodeIndex

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 86 · function

```
int32 FNodeHierarchyData::GetNodeIndex(const FName & NodeName) const
```

AST · строки 86–90

```
88 Объявляет — const int32* NodeIndex = NodeNameToIndexMapping.Find(NodeName);
89 Возвращает (NodeIndex)? *NodeIndex : INDEX_NONE
```

<a id="sym-1166415"></a>

## FNodeHierarchyData::GetNodeName

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 92 · function

```
FName FNodeHierarchyData::GetNodeName(int32 Index) const
```

AST · строки 92–95

```
94 Возвращает Nodes[Index].Name
```

<a id="sym-1166416"></a>

## FNodeHierarchyData::SetNodeName

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 97 · function

```
void FNodeHierarchyData::SetNodeName(int32 Index,const FName & NewNodeName)
```

AST · строки 97–112

```
99 Объявляет — FName OldName = Nodes[Index].Name;
100 Записывает в Nodes[Index].Name значение NewNodeName
103 Цикл — for (int32 NodeIndex = 0; NodeIndex < Nodes.Num(); ++NodeIndex)
105   Если (Nodes[NodeIndex].ParentName == OldName)
107     Записывает в Nodes[NodeIndex].ParentName значение NewNodeName
111 Вызывает BuildNodeNameToIndexMapping()
```

<a id="sym-1166417"></a>

## FNodeHierarchyData::Add

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 114 · function

```
int32 FNodeHierarchyData::Add(const FName & InNodeName,const FName & InParentName,const FTransform & InTransform)
```

AST · строки 114–136

```
117 Если (NodeNameToIndexMapping.Contains(InNodeName))
119   Возвращает INDEX_NONE
123 Если (InParentName != NAME_None && !NodeNameToIndexMapping.Contains(InParentName))
128 Вызывает check(Nodes.Num() == Transforms.Num())
130 Объявляет — int32 NewIndex = Nodes.Add(FNodeObject(InNodeName, InParentName));
131 Вызывает Transforms.Add(InTransform)
133 Вызывает BuildNodeNameToIndexMapping()
135 Возвращает NewIndex
```

<a id="sym-1166418"></a>

## FNodeHierarchyData::Empty

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 138 · function

```
void FNodeHierarchyData::Empty(int32 Size=0)
```

AST · строки 138–143

```
140 Вызывает Nodes.Empty(Size)
141 Вызывает Transforms.Empty(Size)
142 Вызывает NodeNameToIndexMapping.Reset()
```

<a id="sym-1166419"></a>

## FNodeHierarchyData::Allocate

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 145 · function

```
void FNodeHierarchyData::Allocate(int32 Size)
```

Передаёт управление Empty с аргументами Size. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает Empty(Size)
```

<a id="sym-1166420"></a>

## FNodeHierarchyData::Num

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 151 · function

```
int32 FNodeHierarchyData::Num() const
```

Возвращает результат Nodes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает Nodes.Num()
```

<a id="sym-1166421"></a>

## FNodeHierarchyData::IsValidIndex

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 156 · function

```
bool FNodeHierarchyData::IsValidIndex(int32 Index) const
```

Возвращает результат Nodes.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает Nodes.IsValidIndex(Index)
```

<a id="sym-1166422"></a>

## FNodeHierarchyData::Remove

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 161 · function

```
int32 FNodeHierarchyData::Remove(const FName & InNodeName)
```

AST · строки 161–181

```
163 Объявляет — int32* NodeIndex = NodeNameToIndexMapping.Find(InNodeName);
164 Объявляет — int32 ReturnIndex = INDEX_NONE;
165 Если (NodeIndex)
167   Вызывает check(Nodes.Num() == Transforms.Num())
169   Вызывает Nodes.RemoveAt(*NodeIndex)
170   Вызывает Transforms.RemoveAt(*NodeIndex)
171   Записывает в ReturnIndex значение *NodeIndex
173 Иначе
178 Вызывает BuildNodeNameToIndexMapping()
180 Возвращает ReturnIndex
```

<a id="sym-1166423"></a>

## FNodeHierarchyData::BuildNodeNameToIndexMapping

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 183 · function

```
void FNodeHierarchyData::BuildNodeNameToIndexMapping()
```

AST · строки 183–194

```
185 Вызывает NodeNameToIndexMapping.Empty()
187 Цикл — for (int32 NodeIndex = 0; NodeIndex < Nodes.Num(); ++NodeIndex)
189   Объявляет — int32& Index = NodeNameToIndexMapping.Add(Nodes[NodeIndex].Name);
190   Записывает в Index значение NodeIndex
193 Вызывает check(Nodes.Num() == NodeNameToIndexMapping.Num())
```

<a id="sym-1166424"></a>

## FNodeHierarchyWithUserData::~FNodeHierarchyWithUserData

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 207 · prototype

```
FNodeHierarchyWithUserData::~FNodeHierarchyWithUserData()
```

Явное объявление · строки 207–207

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1166425"></a>

## FNodeHierarchyWithUserData::GetHierarchy

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 209 · function

```
const FNodeHierarchyData & FNodeHierarchyWithUserData::GetHierarchy() const
```

Границы Ctags · строки 209–209

```
209 Возвращает Hierarchy
```

<a id="sym-1166426"></a>

## FNodeHierarchyWithUserData::GetTransforms

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 210 · function

```
const TArray<FTransform> & FNodeHierarchyWithUserData::GetTransforms() const
```

Границы Ctags · строки 210–210

```
210 Возвращает Hierarchy.Transforms
```

<a id="sym-1166427"></a>

## FNodeHierarchyWithUserData::GetTransforms

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 211 · function

```
TArray<FTransform> & FNodeHierarchyWithUserData::GetTransforms()
```

Границы Ctags · строки 211–211

```
211 Возвращает Hierarchy.Transforms
```

<a id="sym-1166428"></a>

## FNodeHierarchyWithUserData::GetNodes

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 212 · function

```
const TArray<FNodeObject> & FNodeHierarchyWithUserData::GetNodes() const
```

Границы Ctags · строки 212–212

```
212 Возвращает Hierarchy.Nodes
```

<a id="sym-1166429"></a>

## FNodeHierarchyWithUserData::GetNodeData

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 215 · function

```
const DataType & FNodeHierarchyWithUserData::GetNodeData(int32 Index) const
```

Границы Ctags · строки 215–215

```
215 Возвращает *reinterpret_cast<const DataType*>(GetUserDataImpl(Index))
```

<a id="sym-1166430"></a>

## FNodeHierarchyWithUserData::GetNodeData

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 218 · function

```
DataType & FNodeHierarchyWithUserData::GetNodeData(int32 Index)
```

Границы Ctags · строки 218–218

```
218 Возвращает *reinterpret_cast<DataType*>(GetUserDataImpl(Index))
```

<a id="sym-1166431"></a>

## FNodeHierarchyWithUserData::GetLocalTransform

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 221 · function

```
const FTransform & FNodeHierarchyWithUserData::GetLocalTransform(int32 Index) const
```

Границы Ctags · строки 221–225

```
225 Пустое тело функции.
```

<a id="sym-1166432"></a>

## FNodeHierarchyWithUserData::SetGlobalTransform

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 226 · function

```
void FNodeHierarchyWithUserData::SetGlobalTransform(int32 Index,const FTransform & NewTransform)
```

AST · строки 226–226

```
226 Пустое тело функции.
```

<a id="sym-1166433"></a>

## FNodeHierarchyWithUserData::GetChildren

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 229 · function

```
TArray<FName> FNodeHierarchyWithUserData::GetChildren(int32 Index) const
```

AST · строки 229–242

```
231 Объявляет — TArray<FName> ChildrenNames;
232 Объявляет — FName NodeName = Hierarchy.Nodes[Index].Name;
233 Цикл — for (int32 NodeIndex = 0; NodeIndex < Hierarchy.Nodes.Num(); ++NodeIndex)
235   Если (Hierarchy.Nodes[NodeIndex].ParentName == NodeName)
237     Вызывает ChildrenNames.Add(Hierarchy.Nodes[NodeIndex].Name)
241 Возвращает ChildrenNames
```

<a id="sym-1166434"></a>

## FNodeHierarchyWithUserData::GetLocalTransformByName

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 244 · function

```
FTransform FNodeHierarchyWithUserData::GetLocalTransformByName(const FName & NodeName) const
```

AST · строки 244–253

```
246 Объявляет — int32 Index = GetNodeIndex(NodeName);
247 Если (IsValidIndex(Index))
249   Возвращает GetLocalTransform(Index)
252 Возвращает FTransform::Identity
```

<a id="sym-1166435"></a>

## FNodeHierarchyWithUserData::GetGlobalTransformByName

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 255 · function

```
FTransform FNodeHierarchyWithUserData::GetGlobalTransformByName(const FName & NodeName) const
```

AST · строки 255–264

```
257 Объявляет — int32 Index = GetNodeIndex(NodeName);
258 Если (IsValidIndex(Index))
260   Возвращает GetGlobalTransform(Index)
263 Возвращает FTransform::Identity
```

<a id="sym-1166436"></a>

## FNodeHierarchyWithUserData::SetLocalTransformByName

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 266 · function

```
void FNodeHierarchyWithUserData::SetLocalTransformByName(const FName & NodeName,const FTransform & NewTransform)
```

AST · строки 266–273

```
268 Объявляет — int32 Index = GetNodeIndex(NodeName);
269 Если (IsValidIndex(Index))
271   Вызывает SetLocalTransform(Index, NewTransform)
```

<a id="sym-1166437"></a>

## FNodeHierarchyWithUserData::SetGlobalTransformByName

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 275 · function

```
void FNodeHierarchyWithUserData::SetGlobalTransformByName(const FName & NodeName,const FTransform & NewTransform)
```

AST · строки 275–282

```
277 Объявляет — int32 Index = GetNodeIndex(NodeName);
278 Если (IsValidIndex(Index))
280   Вызывает SetGlobalTransform(Index, NewTransform)
```

<a id="sym-1166438"></a>

## FNodeHierarchyWithUserData::Initialize

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 284 · function

```
void FNodeHierarchyWithUserData::Initialize()
```

Передаёт управление Hierarchy.BuildNodeNameToIndexMapping без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 284–287

```
286 Вызывает Hierarchy.BuildNodeNameToIndexMapping()
```

<a id="sym-1166439"></a>

## FNodeHierarchyWithUserData::GetParentIndex

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 289 · function

```
int32 FNodeHierarchyWithUserData::GetParentIndex(int32 Index) const
```

Возвращает результат Hierarchy.GetParentIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–292

```
291 Возвращает Hierarchy.GetParentIndex(Index)
```

<a id="sym-1166440"></a>

## FNodeHierarchyWithUserData::GetParentName

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 294 · function

```
FName FNodeHierarchyWithUserData::GetParentName(int32 Index) const
```

Возвращает результат Hierarchy.GetParentName с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–297

```
296 Возвращает Hierarchy.GetParentName(Index)
```

<a id="sym-1166441"></a>

## FNodeHierarchyWithUserData::GetParentName

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 299 · function

```
FName FNodeHierarchyWithUserData::GetParentName(const FName & NodeName) const
```

AST · строки 299–308

```
301 Объявляет — int32 Index = GetNodeIndex(NodeName);
302 Если (IsValidIndex(Index))
304   Возвращает Hierarchy.GetParentName(Index)
307 Возвращает NAME_None
```

<a id="sym-1166442"></a>

## FNodeHierarchyWithUserData::SetParentName

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 310 · function

```
void FNodeHierarchyWithUserData::SetParentName(int32 Index,FName NewParent)
```

AST · строки 310–317

```
313 Если (NewParent == NAME_None || Contains(NewParent))
315   Вызывает Hierarchy.SetParentName(Index, NewParent)
```

<a id="sym-1166443"></a>

## FNodeHierarchyWithUserData::GetNodeIndex

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 319 · function

```
int32 FNodeHierarchyWithUserData::GetNodeIndex(const FName & InNodeName) const
```

Возвращает результат Hierarchy.GetNodeIndex с аргументами InNodeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–322

```
321 Возвращает Hierarchy.GetNodeIndex(InNodeName)
```

<a id="sym-1166444"></a>

## FNodeHierarchyWithUserData::GetNodeName

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 324 · function

```
FName FNodeHierarchyWithUserData::GetNodeName(int32 Index) const
```

Возвращает результат Hierarchy.GetNodeName с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 324–327

```
326 Возвращает Hierarchy.GetNodeName(Index)
```

<a id="sym-1166445"></a>

## FNodeHierarchyWithUserData::SetNodeName

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 329 · function

```
void FNodeHierarchyWithUserData::SetNodeName(int32 Index,const FName & NewNode)
```

Передаёт управление Hierarchy.SetNodeName с аргументами Index, NewNode. Сам вызов записан как отдельная инструкция.

AST · строки 329–332

```
331 Вызывает Hierarchy.SetNodeName(Index, NewNode)
```

<a id="sym-1166446"></a>

## FNodeHierarchyWithUserData::Add

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 334 · function

```
int32 FNodeHierarchyWithUserData::Add(const FName & InNodeName,const FName & InParentName,const FTransform & InTransform)
```

AST · строки 334–338

```
336 Вызывает check(!HasUserData())
337 Возвращает Hierarchy.Add(InNodeName, InParentName, InTransform)
```

<a id="sym-1166447"></a>

## FNodeHierarchyWithUserData::Add

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 341 · function

```
int32 FNodeHierarchyWithUserData::Add(const FName & InNodeName,const FName & InParentName,const FTransform & InTransform,const DataType & InNodeData)
```

AST · строки 341–353

```
343 Объявляет — int32 Index = Hierarchy.Add(InNodeName, InParentName, InTransform);
344 Если (Index != INDEX_NONE && HasUserData())
346   Объявляет — int32 UserDataIndex = AddUserDataImpl(&InNodeData);
348   Вызывает check(UserDataIndex == Index)
349   Вызывает check(Hierarchy.Nodes.Num() == Hierarchy.Transforms.Num() && Hierarchy.Transforms.Num() == GetNumUserData())
352 Возвращает Index
```

<a id="sym-1166448"></a>

## FNodeHierarchyWithUserData::Remove

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 355 · function

```
void FNodeHierarchyWithUserData::Remove(const FName & InNodeName)
```

AST · строки 355–367

```
357 Объявляет — int32 RemovedIndex = Hierarchy.Remove(InNodeName);
358 Если (HasUserData())
360   Если (RemovedIndex != INDEX_NONE)
362     Вызывает RemoveUserData(RemovedIndex)
365   Вызывает check(Hierarchy.Nodes.Num() == Hierarchy.Transforms.Num() && Hierarchy.Transforms.Num() == GetNumUserData())
```

<a id="sym-1166449"></a>

## FNodeHierarchyWithUserData::Empty

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 369 · function

```
void FNodeHierarchyWithUserData::Empty(int32 Size=0)
```

AST · строки 369–378

```
371 Вызывает Hierarchy.Empty(Size)
372 Если (HasUserData())
374   Вызывает EmptyUserData(Size)
376   Вызывает check(Hierarchy.Nodes.Num() == Hierarchy.Transforms.Num() && Hierarchy.Transforms.Num() == GetNumUserData())
```

<a id="sym-1166450"></a>

## FNodeHierarchyWithUserData::GetNum

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 380 · function

```
int32 FNodeHierarchyWithUserData::GetNum() const
```

Возвращает результат Hierarchy.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–383

```
382 Возвращает Hierarchy.Num()
```

<a id="sym-1166451"></a>

## FNodeHierarchyWithUserData::IsValidIndex

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 385 · function

```
bool FNodeHierarchyWithUserData::IsValidIndex(int32 Index) const
```

Возвращает результат Hierarchy.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–388

```
387 Возвращает Hierarchy.IsValidIndex(Index)
```

<a id="sym-1166452"></a>

## FNodeHierarchyWithUserData::Contains

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 390 · function

```
bool FNodeHierarchyWithUserData::Contains(const FName InNodeName) const
```

AST · строки 390–393

```
392 Возвращает GetNodeIndex(InNodeName) != INDEX_NONE
```

<a id="sym-1166453"></a>

## FNodeHierarchyWithUserData::GetUserDataImpl

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 397 · function

```
const void * FNodeHierarchyWithUserData::GetUserDataImpl(int32 Index) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 397–397

```
397 Возвращает nullptr
```

<a id="sym-1166454"></a>

## FNodeHierarchyWithUserData::GetUserDataImpl

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 398 · function

```
void * FNodeHierarchyWithUserData::GetUserDataImpl(int32 Index)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 398–398

```
398 Возвращает nullptr
```

<a id="sym-1166455"></a>

## FNodeHierarchyWithUserData::AddUserDataImpl

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 399 · function

```
int32 FNodeHierarchyWithUserData::AddUserDataImpl(const void * InData)
```

AST · строки 399–399

```
399 Возвращает INDEX_NONE
```

<a id="sym-1166456"></a>

## FNodeHierarchyWithUserData::GetNumUserData

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 400 · function

```
int32 FNodeHierarchyWithUserData::GetNumUserData() const
```

AST · строки 400–400

```
400 Возвращает 0
```

<a id="sym-1166457"></a>

## FNodeHierarchyWithUserData::EmptyUserData

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 401 · function

```
void FNodeHierarchyWithUserData::EmptyUserData(int32 Size=0)
```

AST · строки 401–401

```
401 Пустое тело функции.
```

<a id="sym-1166458"></a>

## FNodeHierarchyWithUserData::RemoveUserData

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 402 · function

```
void FNodeHierarchyWithUserData::RemoveUserData(int32 Index)
```

AST · строки 402–402

```
402 Пустое тело функции.
```

<a id="sym-1166459"></a>

## FNodeHierarchyWithUserData::HasUserData

Source/Runtime/AnimationCore/Public/NodeHierarchy.h, строка 403 · function

```
bool FNodeHierarchyWithUserData::HasUserData() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 403–403

```
403 Возвращает false
```

<a id="sym-1166460"></a>

## AnimationCore::SoftenIKEffectorPosition

Source/Runtime/AnimationCore/Public/SoftIK.h, строка 24 · prototype

```
void AnimationCore::SoftenIKEffectorPosition(const FVector & RootLocation,const float TotalChainLength,const float SoftLengthPercent,const float Alpha,FVector & InOutEffectorPosition)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166124)

Комментарий исходника

```
Soft IK

This modifies the effector position for a chain of joints being controlled by IK by making the effector softly approach full extension.
It takes the desired effector position and adjusts it according to an exponential falloff as the effector approach the full length of the chain.

The technique used is described here: https://web.archive.org/web/20160610183037/https://softimageblog.com/archives/108

@param RootLocation			The location of the bone at the root of the chain
@param TotalChainLength		The total length of the chain from root to tip, along the bones (not straight line).
@param SoftLengthPercent		The percentage of the chain length to begin softening the effector motion (typically set to 0.97)
@param Alpha					The amount of softness to apply (0 is none, 1 is full amount). Default is 1.
@param InOutEffectorPosition	The input position of the end effector. This is modified by this function to "soften" the IK.
```

<a id="sym-1166461"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/AnimationCore/Public/SplineIK.h, строка 18 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(float,FFloatMapping,float)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (float,FFloatMapping,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1166462"></a>

## AnimationCore::SolveSplineIK

Source/Runtime/AnimationCore/Public/SplineIK.h, строка 35 · prototype

```
void AnimationCore::SolveSplineIK(const TArray<FTransform> & BoneTransforms,const FInterpCurveVector & PositionSpline,const FInterpCurveQuat & RotationSpline,const FInterpCurveVector & ScaleSpline,const float TotalSplineAlpha,const float TotalSplineLength,const FFloatMapping & Twist,const float Roll,const float Stretch,const float Offset,const EAxis::Type BoneAxis,const FFindParamAtFirstSphereIntersection & FindParamAtFirstSphereIntersection,const TArray<FQuat> & BoneOffsetRotations,const TArray<float> & BoneLengths,const float OriginalSplineLength,TArray<FTransform> & OutBoneTransforms)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166125)

Комментарий исходника

```
Spline IK
```

<a id="sym-1166463"></a>

## FTransformNoScale::FTransformNoScale

Source/Runtime/AnimationCore/Public/TransformNoScale.h, строка 25 · function

```
FTransformNoScale::FTransformNoScale()
```

AST · строки 25–29

```
26 Инициализирует — : Location(ForceInitToZero) , Rotation(ForceInitToZero)
28 Пустое тело функции.
```

<a id="sym-1166464"></a>

## FTransformNoScale::FTransformNoScale

Source/Runtime/AnimationCore/Public/TransformNoScale.h, строка 31 · function

```
FTransformNoScale::FTransformNoScale(const FVector & InLocation,const FQuat & InRotation)
```

AST · строки 31–35

```
32 Инициализирует — : Location(InLocation) , Rotation(InRotation)
34 Пустое тело функции.
```

<a id="sym-1166465"></a>

## FTransformNoScale::FTransformNoScale

Source/Runtime/AnimationCore/Public/TransformNoScale.h, строка 37 · function

```
FTransformNoScale::FTransformNoScale(const FTransform & InTransform)
```

AST · строки 37–41

```
38 Инициализирует — : Location(InTransform.GetLocation()) , Rotation(InTransform.GetRotation())
40 Пустое тело функции.
```

<a id="sym-1166466"></a>

## FTransformNoScale::operator =

Source/Runtime/AnimationCore/Public/TransformNoScale.h, строка 43 · function

```
FTransformNoScale & FTransformNoScale::operator =(const FTransform & InTransform)
```

Границы Ctags · строки 43–47

```
45 Вызывает FromFTransform(InTransform)
46 Возвращает *this
```

<a id="sym-1166467"></a>

## FTransformNoScale::operator FTransform

Source/Runtime/AnimationCore/Public/TransformNoScale.h, строка 49 · function

```
FTransformNoScale::operator FTransform() const
```

Возвращает результат ToFTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 49–52

```
51 Возвращает ToFTransform()
```

<a id="sym-1166468"></a>

## FTransformNoScale::ToFTransform

Source/Runtime/AnimationCore/Public/TransformNoScale.h, строка 63 · function

```
FTransform FTransformNoScale::ToFTransform() const
```

Возвращает результат FTransform с аргументами Rotation, Location, FVector::OneVector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает FTransform(Rotation, Location, FVector::OneVector)
```

<a id="sym-1166469"></a>

## FTransformNoScale::FromFTransform

Source/Runtime/AnimationCore/Public/TransformNoScale.h, строка 69 · function

```
void FTransformNoScale::FromFTransform(const FTransform & InTransform)
```

AST · строки 69–73

```
71 Записывает в Location значение InTransform.GetLocation()
72 Записывает в Rotation значение InTransform.GetRotation()
```

<a id="sym-1166470"></a>

## AnimationCore::SolveTwoBoneIK

Source/Runtime/AnimationCore/Public/TwoBoneIK.h, строка 29 · prototype

```
void AnimationCore::SolveTwoBoneIK(const FVector & RootPos,const FVector & JointPos,const FVector & EndPos,const FVector & JointTarget,const FVector & Effector,FVector & OutJointPos,FVector & OutEndPos,bool bAllowStretching,double StartStretchRatio,double MaxStretchScale)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166135)

Комментарий исходника

```
Two Bone IK

This handles two bone chain link excluding root bone. This will solve the solution for joint/end when given root, joint, end position (root->joint->end in the hierarchy)
based on effector, joint target location
This only solves for location, if you want to rotate them to face target, this doesn't do it for you

@param	RootPos				Root position
@param	JointPos			Joint position
@param	EndPos				End position
@param	JointTarget			Joint Target position (where joint is facing while creating plane between joint pos, joint target, root pos(rotate-plane ik))
@param	Effector			Effector position (target position)
@param	OutJointPos			(out) adjusted joint pos
@param	OutEndPos			(out) adjusted end pos
@param	bAllowStretching	whether or not to allow stretching or not
@param	StartStretchRatio	When should it start stretch -i.e. 1 means its own length without any stretch
@param	MaxStretchScale		How much it can stretch to in ratio
```

<a id="sym-1166471"></a>

## AnimationCore::SolveTwoBoneIK

Source/Runtime/AnimationCore/Public/TwoBoneIK.h, строка 49 · prototype

```
void AnimationCore::SolveTwoBoneIK(const FVector & RootPos,const FVector & JointPos,const FVector & EndPos,const FVector & JointTarget,const FVector & Effector,FVector & OutJointPos,FVector & OutEndPos,double UpperLimbLength,double LowerLimbLength,bool bAllowStretching,double StartStretchRatio,double MaxStretchScale)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166136)

Комментарий исходника

```
Two Bone IK

This handles two bone chain link excluding root bone. This will solve the solution for joint/end when given root, joint, end position (root->joint->end in the hierarchy)
based on effector, joint target location
This only solves for location, if you want to rotate them to face target, this doesn't do it for you

@param	RootPos				Root position
@param	JointPos			Joint position
@param	EndPos				End position
@param	JointTarget			Joint Target position (where joint is facing while creating plane between joint pos, joint target, root pos(rotate-plane ik))
@param	Effector			Effector position (target position)
@param	OutJointPos			(out) adjusted joint pos
@param	OutEndPos			(out) adjusted end pos
@param	bAllowStretching	whether or not to allow stretching or not								  O
@param	StartStretchRatio	When should it start stretch -i.e. 1 means its own length without any stretch
@param	MaxStretchScale		How much it can stretch to in ratio
```

<a id="sym-1166472"></a>

## AnimationCore::SolveTwoBoneIK

Source/Runtime/AnimationCore/Public/TwoBoneIK.h, строка 69 · prototype

```
void AnimationCore::SolveTwoBoneIK(FTransform & InOutRootTransform,FTransform & InOutJointTransform,FTransform & InOutEndTransform,const FVector & JointTarget,const FVector & Effector,bool bAllowStretching,double StartStretchRatio,double MaxStretchScale)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166133)

Комментарий исходника

```
Two Bone IK

This handles two bone chain link excluding root bone. This will solve the solution for joint/end when given root, joint, end position (root->joint->end in the hierarchy)
based on effector, joint target location
This only solves for location, if you want to rotate them to face target, this doesn't do it for you

@param	RootPos				Root position
@param	JointPos			Joint position
@param	EndPos				End position
@param	JointTarget			Joint Target position (where joint is facing while creating plane between joint pos, joint target, root pos(rotate-plane ik))
@param	Effector			Effector position (target position)
@param	OutJointPos			(out) adjusted joint pos
@param	OutEndPos			(out) adjusted end pos
@param	bAllowStretching	whether or not to allow stretching or not
@param	StartStretchRatio	When should it start stretch -i.e. 1 means its own length without any stretch
@param	MaxStretchScale		How much it can stretch to in ratio
```

<a id="sym-1166473"></a>

## AnimationCore::SolveTwoBoneIK

Source/Runtime/AnimationCore/Public/TwoBoneIK.h, строка 89 · prototype

```
void AnimationCore::SolveTwoBoneIK(FTransform & InOutRootTransform,FTransform & InOutJointTransform,FTransform & InOutEndTransform,const FVector & JointTarget,const FVector & Effector,double UpperLimbLength,double LowerLimbLength,bool bAllowStretching,double StartStretchRatio,double MaxStretchScale)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166134)

Комментарий исходника

```
Two Bone IK

This handles two bone chain link excluding root bone. This will solve the solution for joint/end when given root, joint, end position (root->joint->end in the hierarchy)
based on effector, joint target location
This only solves for location, if you want to rotate them to face target, this doesn't do it for you

@param	RootPos				Root position
@param	JointPos			Joint position
@param	EndPos				End position
@param	JointTarget			Joint Target position (where joint is facing while creating plane between joint pos, joint target, root pos(rotate-plane ik))
@param	Effector			Effector position (target position)
@param	OutJointPos			(out) adjusted joint pos
@param	OutEndPos			(out) adjusted end pos
@param	bAllowStretching	whether or not to allow stretching or not
@param	StartStretchRatio	When should it start stretch -i.e. 1 means its own length without any stretch
@param	MaxStretchScale		How much it can stretch to in ratio
```

<a id="sym-1166474"></a>

## FAppFrameworkModule::StartupModule

Source/Runtime/AppFramework/Private/AppFrameworkModule.cpp, строка 22 · function

```
void FAppFrameworkModule::StartupModule()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-1166475"></a>

## FAppFrameworkModule::ShutdownModule

Source/Runtime/AppFramework/Private/AppFrameworkModule.cpp, строка 26 · function

```
void FAppFrameworkModule::ShutdownModule()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-1166476"></a>

## IMPLEMENT_MODULE

Source/Runtime/AppFramework/Private/AppFrameworkModule.cpp, строка 32 · prototype

```
IMPLEMENT_MODULE(FAppFrameworkModule,AppFramework)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1166477"></a>

## SExampleLayout::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Private/Framework/Testing/SLayoutExample.cpp, строка 32 · function

```
SExampleLayout::SLATE_BEGIN_ARGS(SExampleLayout)
```

AST · строки 32–33

```
33 Пустое тело функции.
```

<a id="sym-1166478"></a>

## SExampleLayout::SLATE_END_ARGS

Source/Runtime/AppFramework/Private/Framework/Testing/SLayoutExample.cpp, строка 34 · function

```
SExampleLayout::SLATE_END_ARGS()
```

Границы Ctags · строки 34–405

```
44 Объявляет — const FVector2D HeadingShadowOffset(2,2);
46 Объявляет — TSharedPtr<int32> SharedSizeValue = MakeShared<int32>(1);
47 Объявляет — TAttribute<float> SizeAttrib = TAttribute<float>::Create(TAttribute<float>::FGetter::CreateLambda([SharedSizeValue] { return (float)*SharedSizeValue.Get(); }));
49 Объявляет — FSlateFontInfo LargeLayoutFont = FCoreStyle::GetDefaultFontStyle("Regular", 16);
50 Объявляет — FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Regular", 10);
51 Операция — this->ChildSlot [ SNew(SScrollBox) // Default settings example +SScrollBox::Slot() .Padding(5) [ SNew(STextBlock) .ShadowOffset(HeadingShadowOffset) .Font( LargeLayoutFont ) .Text( LOCTEXT("ExampleLayout-DefaultSettingsLabel", "Default Settings (AutoSize):") ) ] +SScrollBox::Slot() .Padding(10,5) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text( LOCTEXT("ExampleLayout-TextLabel01", "Default.\n Slot is auto-sized.") ) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text( LOCTEXT("ExampleLayout-TextLabel02", "Slots are packed tightly.") ) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text( LOCTEXT("ExampleLayout-TextLabel03", "Alignment within the slot\n does not matter.") ) ] ] // Fill Size example +SScrollBox::Slot() .Padding(5) [ SNew(STextBlock) .ShadowOffset(HeadingShadowOffset) .Font( LargeLayoutFont ) .Text( LOCTEXT("ExampleLayout-FillSizeLabel", "Fill Size:") ) ] +SScrollBox::Slot() .Padding(10,5) [ SNew(STextBlock) .Font(SmallLayoutFont) .Text( LOCTEXT("ExampleLayout-TextLabel04", "Will stretch to fill any available room based on the fill coefficients.") ) ] +SScrollBox::Slot() .Padding(10,5) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(2) [ SNew(SButton) .Text( LOCTEXT("ExampleLayout-TextLabel05", ".FillWidth(2)") ) ] +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SButton) .Text( LOCTEXT("ExampleLayout-TextLabel06", ".FillWidth(1)") ) ] +SHorizontalBox::Slot() .FillWidth(3) [ SNew(SButton) .Text( LOCTEXT("ExampleLayout-TextLabel07", ".FillWidth(3)") ) ] ] // Fill Contents example +SScrollBox::Slot() .Padding(5.f) [ SNew(STextBlock) .ShadowOffset(HeadingShadowOffset) .Font( LargeLayoutFont ) .Text( LOCTEXT("ExampleLayout-FillContentsLabel", "Fill Content Size:") ) ] +SScrollBox::Slot() .Padding(10.f,5.f) [ SNew(STextBlock) .Font(SmallLayoutFont) .Text( LOCTEXT("ExampleLayout-FillContent0", "Calculated size tarts with content size (like auto), but allows to control shrinking and growing.") ) ] +SScrollBox::Slot() .Padding(10.f,5.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillContentWidth(0.f, 1.f) [ SNew(SButton) .Text( LOCTEXT("ExampleLayout-FillContent1", "No grow, allow shrink.\n.FillContentWidth(0, 1)") ) ] +SHorizontalBox::Slot() .FillContentWidth(SizeAttrib) [ SNew(SButton) .Text_Lambda([SharedSizeValue]() { return FText::Format(LOCTEXT("ExampleLayout-FillContent2", "Allow grow and Shrink\n.FillContentWidth({0})"), *SharedSizeValue.Get()); }) .OnClicked_Lambda([SharedSizeValue]() { int32& Value = *SharedSizeValue; Value = (Value + 1) % 4; return FReply::Handled(); }) ] +SHorizontalBox::Slot() .FillContentWidth(1.f, 0.f) [ SNew(SButton) .Text( LOCTEXT("ExampleLayout-FillContent3", "Allow grow, no shrink\n.FillContentWidth(1, 0)") ) ] ] // Aspect Ratio example +SScrollBox::Slot() .Padding(5) [ SNew(STextBlock) .ShadowOffset(HeadingShadowOffset) .Font( LargeLayoutFont ) .Text( LOCTEXT("ExampleLayout-AspectRatiolabel", "Aspect Ratio:") ) ] +SScrollBox::Slot() .Padding(5) .HAlign(HAlign_Left) [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .AutoWidth() .Padding( 2.0f, 1.0f, 4.0f, 1.0f ) [ SNew( SSpacer ) .Size( FVector2D(16.0f, 16.0f) ) ] // Label text + SHorizontalBox::Slot() .FillWidth( 1.0f ) .Padding( 2.0f, 1.0f, 2.0f, 1.0f ) [ SNew( STextBlock ) .Text( LOCTEXT("ExampleLayout-TextLabel08", "Somewhat lengthy text. Apricot." ) ) ] + SHorizontalBox::Slot() .AutoWidth() .Padding( 2.0f, 1.0f, 2.0f, 1.0f ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew( SImage ) .Image( FCoreStyle::Get().GetBrush( "Menu.SubMenuIndicator" ) ) ] ] +SScrollBox::Slot() .Padding(5) [ SNew(STextBlock) .Text( LOCTEXT("ExampleLayout-TextLabel09", "A somewhat long piece of text.") ) ] // Fixed Size example +SScrollBox::Slot() .Padding(5) [ SNew(STextBlock) .ShadowOffset(HeadingShadowOffset) .Font( LargeLayoutFont ) .Text( LOCTEXT("ExampleLayout-AlignmentLabel", "Alignment:") ) ] +SScrollBox::Slot() .Padding(5) [ SNew(STextBlock) .Font(SmallLayoutFont) .WrapTextAt(400.0f) .Text( LOCTEXT("ExampleLayout-TextLabel10", "SBox supports various alignments, padding and a fixed override for the content's desired size. FixedSize is rarely needed. If your content appears too large, never crush it by forcing a fixed size. Instead, figure out why the content's DesiredSize is too large! Making extra room via FixedSize is not as bad.") ) ] +SScrollBox::Slot() [ // Align example SNew(SVerticalBox) // Top-Aligned Fixed Size +SVerticalBox::Slot() .FillHeight(1) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) .Size(FVector2D(0.0f, 128.0f)) ] +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SButton) .ToolTipText( LOCTEXT("ExampleLayout-TopLeftTextLabel", "Top Left") ) .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ SNew(SBorder) .Content()[ SNew(STextBlock) .Text( LOCTEXT("ExampleLayout-TopLeftTextLabel", "Top Left") ) ] ] ] +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SButton) .ToolTipText( LOCTEXT("ExampleLayout-TopCenterTextLabel", "Top Center") ) .HAlign(HAlign_Center) .VAlign(VAlign_Top) [ SNew(SBorder) .Content()[ SNew(STextBlock) .Text( LOCTEXT("ExampleLayout-TopCenterTextLabel", "Top Center") ) ] ] ] +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SButton) .ToolTipText( LOCTEXT("ExampleLayout-TopRightTextLabel", "Top Right") ) .HAlign(HAlign_Right) .VAlign(VAlign_Top) [ SNew(SBorder) .Content()[ SNew(STextBlock) .Text( LOCTEXT("ExampleLayout-TopRightTextLabel", "Top Right") ) ] ] ] +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SButton) .ToolTipText( LOCTEXT("ExampleLayout-TopFillTextLabel", "Top Fill") ) .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SBorder) .Content()[ SNew(STextBlock) .Text( LOCTEXT("ExampleLayout-TopFillTextLabel", "Top Fill") ) ] ] ] ] // Center-Aligned Fixed Size +SVerticalBox::Slot() .FillHeight(1) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) .Size(FVector2D(0.0f, 128.0f)) ] +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SButton) .ToolTipText( LOCTEXT("ExampleLayout-CenterLeftTextLabel", "Center Left") ) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SBorder) .Content()[ SNew(STextBlock) .Text( LOCTEXT("ExampleLayout-CenterLeftTextLabel", "Center Left") ) ] ] ] +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SButton) .ToolTipText( LOCTEXT("ExampleLayout-CenterCenterTextLabel", "Center Center") ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBorder) .Content()[ SNew(STextBlock) .Text( LOCTEXT("ExampleLayout-CenterCenterTextLabel", "Center Center") ) ] ] ] +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SButton) .ToolTipText( LOCTEXT("ExampleLayout-CenterRightTextLabel", "Center Right") ) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SBorder) .Content()[ SNew(STextBlock) .Text( LOCTEXT("ExampleLayout-CenterRightTextLabel", "Center Right") ) ] ] ] +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SButton) .ToolTipText( LOCTEXT("ExampleLayout-CenterFillTextLabel", "Center Fill") ) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SBorder) .Content()[ SNew(STextBlock) .Text( LOCTEXT("ExampleLayout-CenterFillTextLabel", "Center Fill") ) ] ] ] ] // Bottom-Aligned Fixed Size +SVerticalBox::Slot() .FillHeight(1) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) .Size(FVector2D(0.0f, 128.0f)) ] +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SButton) .ToolTipText( LOCTEXT("ExampleLayout-BottomLeftTextLabel", "Bottom Left") ) .HAlign(HAlign_Left) .VAlign(VAlign_Bottom) [ SNew(SBorder) .Content()[ SNew(STextBlock) .Text( LOCTEXT("ExampleLayout-BottomLeftTextLabel", "Bottom Left") ) ] ] ] +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SButton) .ToolTipText( LOCTEXT("ExampleLayout-BottomCenterTextLabel", "Bottom Center") ) .HAlign(HAlign_Center) .VAlign(VAlign_Bottom) [ SNew(SBorder) .Content()[ SNew(STextBlock) .Text( LOCTEXT("ExampleLayout-BottomCenterTextLabel", "Bottom Center") ) ] ] ] +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SButton) .ToolTipText( LOCTEXT("ExampleLayout-BottomRightTextLabel", "Bottom Right") ) .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) [ SNew(SBorder) .Content()[ SNew(STextBlock) .Text( LOCTEXT("ExampleLayout-BottomRightTextLabel", "Bottom Right") ) ] ] ] +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SButton) .ToolTipText( LOCTEXT("ExampleLayout-BottomFillTextLabel", "Bottom Fill") ) .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) [ SNew(SBorder) .Content()[ SNew(STextBlock) .Text( LOCTEXT("ExampleLayout-BottomFillTextLabel", "Bottom Fill") ) ] ] ] ] // Fill-Aligned Fixed Size +SVerticalBox::Slot() .FillHeight(1) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) .Size(FVector2D(0.0f, 128.0f)) ] +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SButton) .ToolTipText( LOCTEXT("ExampleLayout-FillLeftTextLabel", "Fill Left") ) .HAlign(HAlign_Left) .VAlign(VAlign_Fill) [ SNew(SBorder) .Content()[ SNew(STextBlock) .Text( LOCTEXT("ExampleLayout-FillLeftTextLabel", "Fill Left") ) ] ] ] +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SButton) .ToolTipText( LOCTEXT("ExampleLayout-FillCenterTextLabel", "Fill Center") ) .HAlign(HAlign_Center) .VAlign(VAlign_Fill) [ SNew(SBorder) .Content()[ SNew(STextBlock) .Text( LOCTEXT("ExampleLayout-FillCenterTextLabel", "Fill Center") ) ] ] ] +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SButton) .ToolTipText( LOCTEXT("ExampleLayout-FillRightTextLabel", "Fill Right") ) .HAlign(HAlign_Right) .VAlign(VAlign_Fill) [ SNew(SBorder) .Content()[ SNew(STextBlock) .Text( LOCTEXT("ExampleLayout-FillRightTextLabel", "Fill Right") ) ] ] ] +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SButton) .ToolTipText( LOCTEXT("ExampleLayout-FillFillTextLabel", "Fill Fill") ) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SBorder) .Content()[ SNew(STextBlock) .Text( LOCTEXT("ExampleLayout-FillFillTextLabel", "Fill Fill") ) ] ] ] ] // End Align Example ] +SScrollBox::Slot() [ SAssignNew(TooltipArea, SBorder) ] ]
```

<a id="sym-1166479"></a>

## SExampleLayout::SLATE_END_ARGS::__anonea12f2d80102

Source/Runtime/AppFramework/Private/Framework/Testing/SLayoutExample.cpp, строка 47 · function

```
SExampleLayout::SLATE_END_ARGS::__anonea12f2d80102
```

Лямбда AST · строки 47–47

```
47 Захват лямбды — [SharedSizeValue]
47 Возвращает (float)*SharedSizeValue.Get()
```

<a id="sym-1166480"></a>

## SExampleLayout::SLATE_END_ARGS::__anonea12f2d80202

Source/Runtime/AppFramework/Private/Framework/Testing/SLayoutExample.cpp, строка 123 · function

```
SExampleLayout::SLATE_END_ARGS::__anonea12f2d80202()
```

Лямбда AST · строки 123–125

```
122 Захват лямбды — [SharedSizeValue]
124 Возвращает FText::Format(LOCTEXT("ExampleLayout-FillContent2", "Allow grow and Shrink\n.FillContentWidth({0})"), *SharedSizeValue.Get())
```

<a id="sym-1166481"></a>

## SExampleLayout::SLATE_END_ARGS::__anonea12f2d80302

Source/Runtime/AppFramework/Private/Framework/Testing/SLayoutExample.cpp, строка 127 · function

```
SExampleLayout::SLATE_END_ARGS::__anonea12f2d80302()
```

Лямбда AST · строки 127–131

```
126 Захват лямбды — [SharedSizeValue]
128 Объявляет — int32& Value = *SharedSizeValue;
129 Записывает в Value значение (Value + 1) % 4
130 Возвращает FReply::Handled()
```

<a id="sym-1166482"></a>

## SExampleLayout::OnVisualizeTooltip

Source/Runtime/AppFramework/Private/Framework/Testing/SLayoutExample.cpp, строка 410 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION bool SExampleLayout::OnVisualizeTooltip(const TSharedPtr<SWidget> & TooltipContent)
```

AST · строки 410–430

```
414 Если (TooltipContent.IsValid())
416   Вызывает TooltipArea->SetContent ( // It is crucial to present the tooltip content using an SWeakWidget // because we are merely showing the content; the hovered widget is // the tooltip owner. SNew(SWeakWidget).PossiblyNullContent( TooltipContent ) )
424 Иначе
426   Вызывает TooltipArea->SetContent( SNullWidget::NullWidget )
429 Возвращает true
```

<a id="sym-1166483"></a>

## MakeLayoutExample

Source/Runtime/AppFramework/Private/Framework/Testing/SLayoutExample.cpp, строка 439 · function

```
TSharedRef<SWidget> MakeLayoutExample()
```

AST · строки 439–447

```
441 Объявляет — extern TOptional<FSlateRenderTransform> GetTestRenderTransform();
442 Объявляет — extern FVector2D GetTestRenderTransformPivot();
443 Возвращает SNew(SExampleLayout) .RenderTransform_Static(&GetTestRenderTransform) .RenderTransformPivot_Static(&GetTestRenderTransformPivot)
```

<a id="sym-1166484"></a>

## MakeLayoutExample

Source/Runtime/AppFramework/Private/Framework/Testing/SLayoutExample.h, строка 11 · prototype

```
TSharedRef<SWidget> MakeLayoutExample()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166483)

<a id="sym-1166485"></a>

## SStarshipGallery::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 92 · function

```
SStarshipGallery::SLATE_BEGIN_ARGS(SStarshipGallery)
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-1166486"></a>

## SStarshipGallery::Construct

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 104 · function

```
void SStarshipGallery::Construct(const FArguments & InArgs)
```

AST · строки 104–217

```
107 Объявляет — TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout("StarshipStyleGallery") ->AddArea ( FTabManager::NewPrimaryArea() ->Split ( FTabManager::NewStack() ->AddTab("Colors", ETabState::OpenedTab) ->AddTab("Text", ETabState::OpenedTab) ->AddTab("Icons", ETabState::OpenedTab) ->AddTab("Starship Widgets", ETabState::OpenedTab) ->AddTab("List Widgets", ETabState::OpenedTab) // ->AddTab("SLATE WIDGETS", ETabState::OpenedTab) ->SetForegroundTab(FName("Starship Widgets")) ) );
124 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner("Colors", FOnSpawnTab::CreateLambda( [this](const FSpawnTabArgs&) -> TSharedRef<SDockTab> { return SNew(SDockTab) .TabRole(ETabRole::PanelTab) .ContentPadding(0) [ ConstructColorsGallery() ]; } ) )
138 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner("Text", FOnSpawnTab::CreateLambda( [this](const FSpawnTabArgs&) -> TSharedRef<SDockTab> { return SNew(SDockTab) .TabRole(ETabRole::PanelTab) .ContentPadding(0) [ ConstructTextGallery() ]; } ) )
153 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner("Icons", FOnSpawnTab::CreateLambda( [this](const FSpawnTabArgs&) -> TSharedRef<SDockTab> { return SNew(SDockTab) .TabRole(ETabRole::PanelTab) .ContentPadding(0) [ ConstructIconsGallery() ]; } ) )
168 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner("Starship Widgets", FOnSpawnTab::CreateLambda( [this](const FSpawnTabArgs&) -> TSharedRef<SDockTab> { return SNew(SDockTab) .TabRole(ETabRole::PanelTab) .ContentPadding(0) .ForegroundColor(FSlateColor::UseStyle()) [ ConstructWidgetGallery() ]; } ) )
183 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner("List Widgets", FOnSpawnTab::CreateLambda( [this](const FSpawnTabArgs&) -> TSharedRef<SDockTab> { return SNew(SDockTab) .TabRole(ETabRole::PanelTab) .ContentPadding(0) .ForegroundColor(FSlateColor::UseStyle()) [ ConstructListGallery() ]; } ) )
213 Операция — ChildSlot [ FGlobalTabmanager::Get()->RestoreFrom(Layout, TSharedPtr<SWindow>() ).ToSharedRef() ]
```

<a id="sym-1166487"></a>

## SStarshipGallery::Construct::__anon42c90cec0102

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 127 · function

```
TSharedRef<SDockTab> SStarshipGallery::Construct::__anon42c90cec0102(const FSpawnTabArgs&)
```

Лямбда AST · строки 127–134

```
126 Захват лямбды — [this]
128 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) .ContentPadding(0) [ ConstructColorsGallery() ]
```

<a id="sym-1166488"></a>

## SStarshipGallery::Construct::__anon42c90cec0202

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 141 · function

```
TSharedRef<SDockTab> SStarshipGallery::Construct::__anon42c90cec0202(const FSpawnTabArgs&)
```

Лямбда AST · строки 141–148

```
140 Захват лямбды — [this]
142 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) .ContentPadding(0) [ ConstructTextGallery() ]
```

<a id="sym-1166489"></a>

## SStarshipGallery::Construct::__anon42c90cec0302

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 156 · function

```
TSharedRef<SDockTab> SStarshipGallery::Construct::__anon42c90cec0302(const FSpawnTabArgs&)
```

Лямбда AST · строки 156–163

```
155 Захват лямбды — [this]
157 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) .ContentPadding(0) [ ConstructIconsGallery() ]
```

<a id="sym-1166490"></a>

## SStarshipGallery::Construct::__anon42c90cec0402

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 171 · function

```
TSharedRef<SDockTab> SStarshipGallery::Construct::__anon42c90cec0402(const FSpawnTabArgs&)
```

Лямбда AST · строки 171–179

```
170 Захват лямбды — [this]
172 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) .ContentPadding(0) .ForegroundColor(FSlateColor::UseStyle()) [ ConstructWidgetGallery() ]
```

<a id="sym-1166491"></a>

## SStarshipGallery::Construct::__anon42c90cec0502

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 186 · function

```
TSharedRef<SDockTab> SStarshipGallery::Construct::__anon42c90cec0502(const FSpawnTabArgs&)
```

Лямбда AST · строки 186–194

```
185 Захват лямбды — [this]
187 Возвращает SNew(SDockTab) .TabRole(ETabRole::PanelTab) .ContentPadding(0) .ForegroundColor(FSlateColor::UseStyle()) [ ConstructListGallery() ]
```

<a id="sym-1166492"></a>

## SStarshipGallery::ConstructColorsGallery

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 219 · function

```
TSharedRef<SWidget> SStarshipGallery::ConstructColorsGallery()
```

AST · строки 219–381

```
222 Объявляет — auto GenerateColorButton = [] (FText InTitle, FName StyleColorName, bool Inverted = false, bool Outline = false) -> TSharedRef<SWidget> { FSlateColor InSlateColor = FAppStyle::Get().GetSlateColor( StyleColorName ); FSlateColor OutlineColor = FAppStyle::Get().GetSlateColor("Colors.Foldout"); // TSharedRef<SButton> ColorButton; // = SNew(SButton) return SNew(SBox) .Padding(8) .WidthOverride(120) .HeightOverride(100) [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SBorder) .BorderImage(Outline ? new FSlateRoundedBoxBrush(InSlateColor, 6.f, OutlineColor, 1.0f) : new FSlateRoundedBoxBrush(InSlateColor, 6.0f)) // .Color(InSlateColor.GetSpecifiedColor()) ] +SOverlay::Slot() .Padding(12) [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1) .VAlign(VAlign_Bottom) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("SmallFontBold")) .ColorAndOpacity( FAppStyle::Get().GetSlateColor( Inverted ? "Colors.Background": "Colors.White" ) ) .Text(InTitle) ] +SVerticalBox::Slot() .VAlign(VAlign_Bottom) .AutoHeight() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("SmallFont")) .ColorAndOpacity( FAppStyle::Get().GetSlateColor( Inverted ? "Colors.Background" : "Colors.White" ) ) .Text( FText::FromString( InSlateColor.GetSpecifiedColor().ToFColor(true).ToHex() ) ) ] ] ]; };
270 Объявляет — FSlateColor LabelColor = FAppStyle::Get().GetSlateColor("Colors.White50");
272 Возвращает SNew(SBorder) [ SNew(SScrollBox) + SScrollBox::Slot() .Padding(48) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(8.f, 24.f, 8.f, 8.f) [ SNew(STextBlock).ColorAndOpacity(LabelColor).Text(NSLOCTEXT("StarshipGallery", "BaseColors", "BASE COLORS")) ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SUniformWrapPanel) +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("BLACK"), "Colors.Black")] +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("TITLE"), "Colors.Title")] +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("WINDOW\nBORDER"), "Colors.WindowBorder")] +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("FOLDOUT"), "Colors.Foldout")] +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("INPUT"), "Colors.Input")] +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("RECESSED"), "Colors.Recessed")] +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("BACKGROUND"), "Colors.Background", false, true)] +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("HEADER"), "Colors.Header")] +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("DROPDOWN"), "Colors.Dropdown")] +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("HOVER"), "Colors.Hover")] +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("HOVER2"), "Colors.Hover2")] +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("WHITE"), "Colors.White", true)] +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("WHITE25"), "Colors.White25")] /* ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SUniformWrapPanel) */ +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("PRIMARY"), "Colors.Primary", true)] +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("PRIMARY\nHOVER"), "Colors.PrimaryHover", true)] +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("PRIMARY\nPRESS"), "Colors.PrimaryPress", true)] +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("SECONDARY"), "Colors.Secondary", true)] ] +SVerticalBox::Slot() .Padding(8.f, 24.f, 8.f, 8.f) .AutoHeight() [ SNew(STextBlock).ColorAndOpacity(LabelColor).Text(NSLOCTEXT("StarshipGallery", "TextIconColors", "FOREGROUND COLORS")) ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SUniformWrapPanel) +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("FOREGROUND"), "Colors.Foreground")] +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("FOREGROUND\nHOVER"), "Colors.ForegroundHover", true)] +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("FOREGROUND\nINVERTED"), "Colors.ForegroundInverted")] +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("HIGHLIGHT"), "Colors.Highlight")] +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("FOREGROUND\nHEADER"), "Colors.ForegroundHeader", true)] /* ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SUniformWrapPanel) */ +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("SELECT"), "Colors.Select", true)] +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("SELECT\nHOVER"), "Colors.SelectHover")] +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("SELECT\nPARENT"), "Colors.SelectParent")] +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("SELECT\nINACTIVE"),"Colors.SelectInactive")] ] +SVerticalBox::Slot() .Padding(8.f, 24.f, 8.f, 8.f) .AutoHeight() [ SNew(STextBlock).ColorAndOpacity(LabelColor).Text(NSLOCTEXT("StarshipGallery", "AccentColors", "ACCENT COLORS")) ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SUniformWrapPanel) +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("BLUE"), "Colors.AccentBlue", true)] +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("PURPLE"), "Colors.AccentPurple")] +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("PINK"), "Colors.AccentPink", true)] +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("RED"), "Colors.AccentRed", true)] +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("ORANGE"), "Colors.AccentOrange", true)] +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("YELLOW"), "Colors.AccentYellow", true)] +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("GREEN"), "Colors.AccentGreen", true)] +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("BROWN"), "Colors.AccentBrown")] +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("FOLDER"), "Colors.AccentFolder")] +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("BLACK"), "Colors.AccentBlack", false, true)] +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("GRAY"), "Colors.AccentGray")] +SUniformWrapPanel::Slot()[ GenerateColorButton( FText::FromString("WHITE"), "Colors.AccentWhite", true)] ] ]]
```

<a id="sym-1166493"></a>

## SStarshipGallery::ConstructColorsGallery::__anon42c90cec0602

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 223 · function

```
TSharedRef<SWidget> SStarshipGallery::ConstructColorsGallery::__anon42c90cec0602(FText InTitle, FName StyleColorName, bool Inverted = false, bool Outline = false)
```

Лямбда AST · строки 223–268

```
222 Захват лямбды — []
225 Объявляет — FSlateColor InSlateColor = FAppStyle::Get().GetSlateColor( StyleColorName );
226 Объявляет — FSlateColor OutlineColor = FAppStyle::Get().GetSlateColor("Colors.Foldout");
229 Возвращает SNew(SBox) .Padding(8) .WidthOverride(120) .HeightOverride(100) [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SBorder) .BorderImage(Outline ? new FSlateRoundedBoxBrush(InSlateColor, 6.f, OutlineColor, 1.0f) : new FSlateRoundedBoxBrush(InSlateColor, 6.0f)) // .Color(InSlateColor.GetSpecifiedColor()) ] +SOverlay::Slot() .Padding(12) [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1) .VAlign(VAlign_Bottom) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("SmallFontBold")) .ColorAndOpacity( FAppStyle::Get().GetSlateColor( Inverted ? "Colors.Background": "Colors.White" ) ) .Text(InTitle) ] +SVerticalBox::Slot() .VAlign(VAlign_Bottom) .AutoHeight() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("SmallFont")) .ColorAndOpacity( FAppStyle::Get().GetSlateColor( Inverted ? "Colors.Background" : "Colors.White" ) ) .Text( FText::FromString( InSlateColor.GetSpecifiedColor().ToFColor(true).ToHex() ) ) ] ] ]
```

<a id="sym-1166494"></a>

## SStarshipGallery::IsIconVisible

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 384 · function

```
bool SStarshipGallery::IsIconVisible(const FString & IconPath) const
```

AST · строки 384–391

```
386 Если (!IconSearchBox.IsValid() || IconSearchBox->GetText().IsEmpty())
388   Возвращает true
390 Возвращает IconPath.Contains(IconSearchBox->GetText().ToString())
```

<a id="sym-1166495"></a>

## SStarshipGallery::ConstructIconsGallery

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 394 · function

```
TSharedRef<SWidget> SStarshipGallery::ConstructIconsGallery()
```

AST · строки 394–517

```
398 Объявляет — auto GenerateIconLibrary = [this] (FText InTitle, FString InPath) -> TSharedRef<SWidget> { const FVector2D IconSize(20.f, 20.f); TSharedPtr<SUniformWrapPanel> UniformWrapPanel = SNew(SUniformWrapPanel) .HAlign(HAlign_Left) .SlotPadding( FMargin(12.f, 12.f) ); TArray<FString> FoundIcons; FString SearchDirectory = FPaths::EngineDir() / InPath;// TEXT("Editor/Slate/Icons/GeneralTools"); // IFileManager::Get().FindFiles(FoundIcons, *SearchDirectory, TEXT(".png"));//, true, true, false); IFileManager::Get().FindFilesRecursive(FoundIcons, *SearchDirectory, TEXT("*.png"), true, false); for (const FString& Filename : FoundIcons) { // FString IconPath = SearchDirectory / Filename; FString IconPath = Filename; DynamicBrushes.Add( TUniquePtr<FSlateDynamicImageBrush>(new FSlateDynamicImageBrush( FName(*IconPath), IconSize ))); UniformWrapPanel->AddSlot() [ SNew(SImage) .Image(DynamicBrushes.Last().Get()) .ToolTipText( FText::FromString( IconPath ) ) .Visibility_Lambda([this, IconPath]() { return IsIconVisible(IconPath) ? EVisibility::Visible : EVisibility::Collapsed; }) ]; } return SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock).Text(InTitle) ] +SVerticalBox::Slot( ) [ UniformWrapPanel.ToSharedRef() ]; };
438 Объявляет — auto GenerateIconLibrarySVG = [this] (FText InTitle, FString InPath) -> TSharedRef<SWidget> { const FVector2D IconSize(20.f, 20.f); TSharedPtr<SUniformWrapPanel> UniformWrapPanel = SNew(SUniformWrapPanel) .HAlign(HAlign_Left) .SlotPadding( FMargin(12.f, 12.f) ); TArray<FString> FoundIcons; FString SearchDirectory = FPaths::EngineDir() / InPath;// TEXT("Editor/Slate/Icons/GeneralTools"); // IFileManager::Get().FindFiles(FoundIcons, *SearchDirectory, TEXT(".png"));//, true, true, false); IFileManager::Get().FindFilesRecursive(FoundIcons, *SearchDirectory, TEXT("*.svg"), true, false); for (const FString& Filename : FoundIcons) { // FString IconPath = SearchDirectory / Filename; FString IconPath = Filename; DynamicBrushes.Add( TUniquePtr<FSlateVectorImageBrush>(new FSlateVectorImageBrush( IconPath, IconSize ))); UniformWrapPanel->AddSlot() [ SNew(SImage) .Image(DynamicBrushes.Last().Get()) .ToolTipText( FText::FromString( IconPath ) ) .Visibility_Lambda([this, IconPath]() { return IsIconVisible(IconPath) ? EVisibility::Visible : EVisibility::Collapsed; }) ]; } return SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock).Text(InTitle) ] +SVerticalBox::Slot( ) [ UniformWrapPanel.ToSharedRef() ]; };
480 Возвращает SNew(SBorder) .BorderImage( FAppStyle::Get().GetBrush("ToolPanel.GroupBorder") ) [ SNew(SScrollBox) + SScrollBox::Slot() .Padding(48) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 4.0f) [ SAssignNew(IconSearchBox, SSearchBox) .HintText(LOCTEXT("IconSearchHint", "Enter text to filter icons by path...")) ] +SVerticalBox::Slot().AutoHeight()[ GenerateIconLibrarySVG(NSLOCTEXT("StarshipGallery", "SlateCore", "Core"), "Content/Slate/Starship/Common")] +SVerticalBox::Slot().AutoHeight()[ GenerateIconLibrarySVG(NSLOCTEXT("StarshipGallery", "Editor Common", "Editor"), "Content/Editor/Slate/Starship/Common")] +SVerticalBox::Slot().AutoHeight()[ GenerateIconLibrarySVG(NSLOCTEXT("StarshipGallery", "SceneOutliner", "SceneOutliner"), "Content/Editor/Slate/Starship/SceneOutliner")] +SVerticalBox::Slot().AutoHeight()[ GenerateIconLibrarySVG(NSLOCTEXT("StarshipGallery", "GraphEditors", "GraphEditors"), "Content/Editor/Slate/Starship/GraphEditors")] // +SVerticalBox::Slot().AutoHeight()[ GenerateIconLibrarySVG(NSLOCTEXT("StarshipGallery", "LevelEditor", "LevelEditor"), "Content/Editor/Slate/Starship/LevelEditor/Menus")] +SVerticalBox::Slot().AutoHeight()[ GenerateIconLibrarySVG(NSLOCTEXT("StarshipGallery", "MainToolbar", "MainToolbar"), "Content/Editor/Slate/Starship/MainToolbar")] // +SVerticalBox::Slot().AutoHeight()[ GenerateIconLibrarySVG(NSLOCTEXT("StarshipGallery", "FileMenu", "FileMenu"), "Content/Editor/Slate/Starship/Menus/File")] // +SVerticalBox::Slot().AutoHeight()[ GenerateIconLibrarySVG(NSLOCTEXT("StarshipGallery", "EditMenu", "EditMenu"), "Content/Editor/Slate/Starship/Menus/Edit")] // +SVerticalBox::Slot().AutoHeight()[ GenerateIconLibrarySVG(NSLOCTEXT("StarshipGallery", "HelpMenu", "HelpMenu"), "Content/Editor/Slate/Starship/Menus/Help")] +SVerticalBox::Slot().AutoHeight()[ GenerateIconLibrary(NSLOCTEXT("StarshipGallery", "PaintIconTitle", "Paint"), "Content/Editor/Slate/Icons/Paint")] +SVerticalBox::Slot().AutoHeight()[ GenerateIconLibrary(NSLOCTEXT("StarshipGallery", "LandscapeIconTitle", "Landscape"), "Content/Editor/Slate/Icons/Landscape")] +SVerticalBox::Slot().AutoHeight()[ GenerateIconLibrary(NSLOCTEXT("StarshipGallery", "ModelingIconTitle", "Modeling"), "/Plugins/Editor/ModelingToolsEditorMode/Content/Icons")] +SVerticalBox::Slot().AutoHeight()[ GenerateIconLibrary(NSLOCTEXT("StarshipGallery", "FractureIconTitle", "Fracture"), "/Plugins/Experimental/ChaosEditor/Content")] +SVerticalBox::Slot().AutoHeight()[ GenerateIconLibrary(NSLOCTEXT("StarshipGallery", "CurveEditorIconTitle", "CurveEditor"), "Content/Editor/Slate/GenericCurveEditor/Icons")] +SVerticalBox::Slot().AutoHeight()[ GenerateIconLibrary(NSLOCTEXT("StarshipGallery", "GeneralIconTitle", "General"), "Content/Editor/Slate/Icons/GeneralTools")] +SVerticalBox::Slot().AutoHeight()[ GenerateIconLibrarySVG(NSLOCTEXT("StarshipGallery", "TimelineEditorIconTitle", "TimelineEditor"), "Content/Editor/Slate/Starship/TimelineEditor")] ] ]
```

<a id="sym-1166496"></a>

## SStarshipGallery::ConstructIconsGallery::__anon42c90cec0702

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 399 · function

```
TSharedRef<SWidget> SStarshipGallery::ConstructIconsGallery::__anon42c90cec0702(FText InTitle, FString InPath)
```

Лямбда AST · строки 399–436

```
398 Захват лямбды — [this]
400 Объявляет — const FVector2D IconSize(20.f, 20.f);
401 Объявляет — TSharedPtr<SUniformWrapPanel> UniformWrapPanel = SNew(SUniformWrapPanel) .HAlign(HAlign_Left) .SlotPadding( FMargin(12.f, 12.f) );
405 Объявляет — TArray<FString> FoundIcons;
406 Объявляет — FString SearchDirectory = FPaths::EngineDir() / InPath;
408 Вызывает IFileManager::Get().FindFilesRecursive(FoundIcons, *SearchDirectory, TEXT("*.png"), true, false)
409 Перебор — for (const FString& Filename : FoundIcons)
412   Объявляет — FString IconPath = Filename;
414   Вызывает DynamicBrushes.Add( TUniquePtr<FSlateDynamicImageBrush>(new FSlateDynamicImageBrush( FName(*IconPath), IconSize )))
416   Операция — UniformWrapPanel->AddSlot() [ SNew(SImage) .Image(DynamicBrushes.Last().Get()) .ToolTipText( FText::FromString( IconPath ) ) .Visibility_Lambda([this, IconPath]() { return IsIconVisible(IconPath) ? EVisibility::Visible : EVisibility::Collapsed; }) ]
425 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock).Text(InTitle) ] +SVerticalBox::Slot( ) [ UniformWrapPanel.ToSharedRef() ]
```

<a id="sym-1166497"></a>

## SStarshipGallery::ConstructIconsGallery::__anon42c90cec0702::__anon42c90cec0802

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 421 · function

```
SStarshipGallery::ConstructIconsGallery::__anon42c90cec0702::__anon42c90cec0802()
```

Лямбда AST · строки 421–421

```
421 Захват лямбды — [this, IconPath]
421 Возвращает IsIconVisible(IconPath) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1166498"></a>

## SStarshipGallery::ConstructIconsGallery::__anon42c90cec0902

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 439 · function

```
TSharedRef<SWidget> SStarshipGallery::ConstructIconsGallery::__anon42c90cec0902(FText InTitle, FString InPath)
```

Лямбда AST · строки 439–476

```
438 Захват лямбды — [this]
440 Объявляет — const FVector2D IconSize(20.f, 20.f);
441 Объявляет — TSharedPtr<SUniformWrapPanel> UniformWrapPanel = SNew(SUniformWrapPanel) .HAlign(HAlign_Left) .SlotPadding( FMargin(12.f, 12.f) );
445 Объявляет — TArray<FString> FoundIcons;
446 Объявляет — FString SearchDirectory = FPaths::EngineDir() / InPath;
448 Вызывает IFileManager::Get().FindFilesRecursive(FoundIcons, *SearchDirectory, TEXT("*.svg"), true, false)
449 Перебор — for (const FString& Filename : FoundIcons)
452   Объявляет — FString IconPath = Filename;
454   Вызывает DynamicBrushes.Add( TUniquePtr<FSlateVectorImageBrush>(new FSlateVectorImageBrush( IconPath, IconSize )))
456   Операция — UniformWrapPanel->AddSlot() [ SNew(SImage) .Image(DynamicBrushes.Last().Get()) .ToolTipText( FText::FromString( IconPath ) ) .Visibility_Lambda([this, IconPath]() { return IsIconVisible(IconPath) ? EVisibility::Visible : EVisibility::Collapsed; }) ]
465 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock).Text(InTitle) ] +SVerticalBox::Slot( ) [ UniformWrapPanel.ToSharedRef() ]
```

<a id="sym-1166499"></a>

## SStarshipGallery::ConstructIconsGallery::__anon42c90cec0902::__anon42c90cec0a02

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 461 · function

```
SStarshipGallery::ConstructIconsGallery::__anon42c90cec0902::__anon42c90cec0a02()
```

Лямбда AST · строки 461–461

```
461 Захват лямбды — [this, IconPath]
461 Возвращает IsIconVisible(IconPath) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1166500"></a>

## SStarshipGallery::ConstructTextGallery

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 519 · function

```
TSharedRef<SWidget> SStarshipGallery::ConstructTextGallery()
```

AST · строки 519–620

```
522 Объявляет — FSlateColor LabelColor = FAppStyle::Get().GetSlateColor("Colors.White50");
524 Возвращает SNew(SBorder) .Padding(48.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(64.f, 0.0f) [ SNew(SVerticalBox) // Normal +SVerticalBox::Slot().Padding(0.f, 64.f, 0.f, 4.f).AutoHeight() [ SNew(STextBlock).ColorAndOpacity(LabelColor).Text( NSLOCTEXT("StarshipGallery", "NormalBodyTextDesc", "ROBOTO 10 SLATE    [ ROBOTO 13 FIGMA ]") ) ] +SVerticalBox::Slot().Padding(0.f, 4.f).AutoHeight() [ SNew(STextBlock) .Text(NSLOCTEXT("StarshipGallery", "NormalBodyText", "Normal Text\n\nThe quick brown fox jumps over the lazy dog.\n\nNORMAL TEXT CAPITAL") ) ] // Small +SVerticalBox::Slot().Padding(0.f, 64.f, 0.f, 4.f).AutoHeight()[ SNew(STextBlock).ColorAndOpacity(LabelColor).Text(NSLOCTEXT("StarshipGallery", "SmallBodyTextDesc", "ROBOTO 8 SLATE   [ ROBOTO 11 FIGMA ]" ) ) ] +SVerticalBox::Slot().Padding(0.f, 4.f).AutoHeight()[ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("SmallFont")) .Text(NSLOCTEXT("StarshipGallery", "SmallBodyText", "Small Text\n\nThe quick brown fox jumps over the lazy dog.\n\nSMALL TEXT CAPITAL") ) ] ] /* // Extra Large +SVerticalBox::Slot().Padding(0.f, 32.f, 0.f, 4.f).AutoHeight()[ SNew(STextBlock).ColorAndOpacity(LabelColor).Text(NSLOCTEXT("StarshipGallery", "ExtraLargeBodyTextDesc", "ROBOTO 14") ) ] +SVerticalBox::Slot().Padding(0.f, 4.f).AutoHeight()[ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("ExtraLargeFont")) .Text(NSLOCTEXT("StarshipGallery", "ExtraLargeBodyText", "Extra Large Body Text\n\nThe quick brown fox jumps over the lazy dog.\n\nEXTRA LARGE TEXT CAPITAL") ) ] // Large +SVerticalBox::Slot().Padding(0.f, 32.f, 0.f, 4.f).AutoHeight()[ SNew(STextBlock).ColorAndOpacity(LabelColor).Text(NSLOCTEXT("StarshipGallery", "LargeBodyTextDesc", "ROBOTO 11") ) ] +SVerticalBox::Slot().Padding(0.f, 4.f).AutoHeight()[ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("LargeFont")) .Text(NSLOCTEXT("StarshipGallery", "LargeBodyText", "Large Text\n\nThe quick brown fox jumps over the lazy dog.\n\nLARGE TEXT CAPITAL") ) ] */ +SHorizontalBox::Slot() .AutoWidth() .Padding(64.f, 0.0f) [ SNew(SVerticalBox) // Normal Bold +SVerticalBox::Slot().Padding(0.f, 64.f, 0.f, 4.f).AutoHeight() [ SNew(STextBlock).ColorAndOpacity(LabelColor).Text( NSLOCTEXT("StarshipGallery", "NormalBoldTextDesc", "ROBOTO BOLD 10 SLATE   [ ROBOTO 13 FIGMA ]") ) ] +SVerticalBox::Slot().Padding(0.f, 4.f).AutoHeight() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) .Text(NSLOCTEXT("StarshipGallery", "NormalBodyBoldText", "Normal Text Bold \n\nThe quick brown fox jumps over the lazy dog.\n\nNORMAL TEXT BOLD CAPITAL") ) ] // Small Bold +SVerticalBox::Slot().Padding(0.f, 64.f, 0.f, 4.f).AutoHeight()[ SNew(STextBlock).ColorAndOpacity(LabelColor).Text(NSLOCTEXT("StarshipGallery", "SmallBoldTextDesc", "ROBOTO BOLD 8 SLATE   [ ROBOTO 11 FIGMA ]") ) ] +SVerticalBox::Slot().Padding(0.f, 4.f).AutoHeight()[ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("SmallFontBold")) .Text(NSLOCTEXT("StarshipGallery", "SmallBodyBoldText", "Small Text Bold \n\nThe quick brown fox jumps over the lazy dog.\n\nSMALL TEXT BOLD CAPITAL") ) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(64.f, 0.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot().Padding(0.f, 64.f, 0.f, 4.f).AutoHeight()[SNew(STextBlock).ColorAndOpacity(LabelColor).Text(NSLOCTEXT("StarshipGallery", "SubMathTextDesc", "SUB-TYPEFACES - MATH"))] + SVerticalBox::Slot().Padding(0.f, 4.f).AutoHeight() [ SNew(STextBlock) .Text(NSLOCTEXT("StarshipGallery", "MathematicalTextSpecimen", "Mathematical Alphanumeric Symbols, U+1D400 - U+1D7FF\n\U0001D400\U0001D401\U0001D402 \U0001D434\U0001D435\U0001D436 \U0001D4D0\U0001D4D1\U0001D4D2")) ] + SVerticalBox::Slot().Padding(0.f, 64.f, 0.f, 4.f).AutoHeight()[SNew(STextBlock).ColorAndOpacity(LabelColor).Text(NSLOCTEXT("StarshipGallery", "SubEmojiTextDesc", "SUB-TYPEFACES - EMOJI"))] + SVerticalBox::Slot().Padding(0.f, 4.f).AutoHeight() [ SNew(STextBlock) .Text(NSLOCTEXT("StarshipGallery", "EmoticonsTextSpecimen", "Emoticons, U+1F600 - U+1F64F\n\U0001F60E\U0001F643\U0001F648")) ] + SVerticalBox::Slot().Padding(0.f, 4.f).AutoHeight() [ SNew(STextBlock) .Text(NSLOCTEXT("StarshipGallery", "SupplementalSymbolsPictographsTextSpecimen", "Supplemental Symbols and Pictographs, U+1F900 - U+1F9FF\n\U0001F914\U0001F916\U0001F9F2")) ] ] ]
```

<a id="sym-1166501"></a>

## SStarshipGallery::MakeMenuEntries

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 629 · function

```
void SStarshipGallery::MakeMenuEntries(FMenuBuilder & MenuBuilder)
```

AST · строки 629–635

```
631 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("MenuEntry1", "Menu Entry 1"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.box-perspective"), FUIAction())
632 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("MenuEntry2", "Menu Entry 2"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.box-perspective"), FUIAction())
633 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("MenuEntry3", "Menu Entry 3"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.box-perspective"), FUIAction())
634 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("MenuEntry4", "Menu Entry 4"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.box-perspective"), FUIAction())
```

<a id="sym-1166502"></a>

## SStarshipGallery::BuildToolbar

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 637 · function

```
TSharedRef<SWidget> SStarshipGallery::BuildToolbar(bool bIncludeSettingsButtons)
```

AST · строки 637–712

```
639 Объявляет — FSlimHorizontalToolBarBuilder Toolbar(nullptr, FMultiBoxCustomization::None);
641 Объявляет — FUIAction ButtonAction;
642 Вызывает Toolbar.AddToolBarButton(ButtonAction, NAME_None, LOCTEXT("ToolBarButton1", "Button"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.box-perspective"))
644 Объявляет — static bool IsChecked = false;
645 Объявляет — FUIAction ToggleButtonAction;
646 Вызывает ToggleButtonAction.GetActionCheckState.BindLambda([&] {return IsChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })
647 Вызывает ToggleButtonAction.ExecuteAction.BindLambda([&] {IsChecked = !IsChecked; })
649 Вызывает Toolbar.AddToolBarButton(ToggleButtonAction, NAME_None, LOCTEXT("ToolBarButtonToggle", "Toggle"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.box-perspective"), EUserInterfaceActionType::ToggleButton)
651 Объявляет — FUIAction ComboAction;
652 Вызывает Toolbar.AddComboButton(ComboAction, FOnGetContent::CreateLambda( [&]() { FMenuBuilder Menu(true, nullptr); MakeMenuEntries(Menu); return Menu.MakeWidget(); }), LOCTEXT("Dropdown","Dropdown"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.box-perspective") )
665 Если (bIncludeSettingsButtons)
667   Вызывает Toolbar.BeginSection("SettingsTest")
669   Вызывает Toolbar.AddToolBarButton(ButtonAction, NAME_None, LOCTEXT("ToolBarButton1", "Button"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.box-perspective"))
671   Вызывает Toolbar.AddComboButton( FUIAction(), FOnGetContent::CreateLambda( [&]() { FMenuBuilder Menu(true, nullptr); MakeMenuEntries(Menu); return Menu.MakeWidget(); }), TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(), true )
688   Вызывает Toolbar.AddToolBarButton(ToggleButtonAction, NAME_None, LOCTEXT("ToolBarButtonToggle", "Toggle"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.box-perspective"), EUserInterfaceActionType::ToggleButton)
690   Вызывает Toolbar.AddComboButton( FUIAction(), FOnGetContent::CreateLambda( [&]() { FMenuBuilder Menu(true, nullptr); MakeMenuEntries(Menu); return Menu.MakeWidget(); }), TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>(), true )
708   Вызывает Toolbar.EndSection()
711 Возвращает Toolbar.MakeWidget()
```

<a id="sym-1166503"></a>

## SStarshipGallery::BuildToolbar::__anon42c90cec0b02

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 646 · function

```
SStarshipGallery::BuildToolbar::__anon42c90cec0b02
```

Лямбда AST · строки 646–646

```
646 Захват лямбды — [&]
646 Возвращает IsChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1166504"></a>

## SStarshipGallery::BuildToolbar::__anon42c90cec0c02

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 647 · function

```
SStarshipGallery::BuildToolbar::__anon42c90cec0c02
```

Лямбда AST · строки 647–647

```
647 Захват лямбды — [&]
647 Записывает в IsChecked значение !IsChecked
```

<a id="sym-1166505"></a>

## SStarshipGallery::BuildToolbar::__anon42c90cec0d02

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 654 · function

```
SStarshipGallery::BuildToolbar::__anon42c90cec0d02()
```

Лямбда AST · строки 654–659

```
653 Захват лямбды — [&]
655 Объявляет — FMenuBuilder Menu(true, nullptr);
656 Вызывает MakeMenuEntries(Menu)
658 Возвращает Menu.MakeWidget()
```

<a id="sym-1166506"></a>

## SStarshipGallery::BuildToolbar::__anon42c90cec0e02

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 675 · function

```
SStarshipGallery::BuildToolbar::__anon42c90cec0e02()
```

Лямбда AST · строки 675–680

```
674 Захват лямбды — [&]
676 Объявляет — FMenuBuilder Menu(true, nullptr);
677 Вызывает MakeMenuEntries(Menu)
679 Возвращает Menu.MakeWidget()
```

<a id="sym-1166507"></a>

## SStarshipGallery::BuildToolbar::__anon42c90cec0f02

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 694 · function

```
SStarshipGallery::BuildToolbar::__anon42c90cec0f02()
```

Лямбда AST · строки 694–699

```
693 Захват лямбды — [&]
695 Объявляет — FMenuBuilder Menu(true, nullptr);
696 Вызывает MakeMenuEntries(Menu)
698 Возвращает Menu.MakeWidget()
```

<a id="sym-1166508"></a>

## SStarshipGallery::ConstructWidgetGallery

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 716 · function

```
TSharedRef<SWidget> SStarshipGallery::ConstructWidgetGallery()
```

AST · строки 716–1497

```
720 Записывает в RadioChoice значение 3
722 Записывает в SegmentedBoxChoice значение 2
724 Вызывает ComboItems.Add(MakeShareable(new FString("Option A One")))
725 Вызывает ComboItems.Add(MakeShareable(new FString("Option A Two")))
726 Вызывает ComboItems.Add(MakeShareable(new FString("Option A Three")))
727 Вызывает ComboItems.Add(MakeShareable(new FString("Option A Four")))
728 Вызывает ComboItems.Add(MakeShareable(new FString("Option A Five")))
729 Вызывает ComboItems.Add(MakeShareable(new FString("Option A Six")))
730 Вызывает ComboItems.Add(MakeShareable(new FString("Option A Seven")))
731 Вызывает ComboItems.Add(MakeShareable(new FString("Option A Eight")))
732 Вызывает ComboItems.Add(MakeShareable(new FString("Option A Nine")))
733 Вызывает ComboItems.Add(MakeShareable(new FString("Option A Ten")))
734 Вызывает ComboItems.Add(MakeShareable(new FString("Option A Eleven")))
735 Вызывает ComboItems.Add(MakeShareable(new FString("Option A Twelve")))
736 Вызывает ComboItems.Add(MakeShareable(new FString("Option A Thirteen")))
737 Вызывает ComboItems.Add(MakeShareable(new FString("Option A Fourteen")))
740 Объявляет — TSharedPtr<SGridPanel> WidgetGrid = SNew(SGridPanel);
742 Объявляет — int32 WidgetNum = 0, RowCount = 15, Cols = 3;
743 Объявляет — auto NextSlot = [WidgetNum, RowCount, Cols](TSharedPtr<SGridPanel> Grid, const FText& InLabel) mutable -> SHorizontalBox::FScopedWidgetSlotArguments { TSharedRef<SHorizontalBox> HBox = SNew(SHorizontalBox); // Checkbox to show disabled state Grid->AddSlot((WidgetNum / RowCount) * Cols, WidgetNum % RowCount) .Padding(12.f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked_Lambda([HBox] { return HBox->IsEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([HBox](ECheckBoxState NewState) { HBox->SetEnabled(NewState == ECheckBoxState::Checked); }) ]; // Add the Label Grid->AddSlot((WidgetNum / RowCount) * Cols + 1, WidgetNum % RowCount) .Padding(24.f, 16.f, 12.f, 16.f) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("NormalFont")) .ColorAndOpacity(FAppStyle::Get().GetSlateColor("Colors.White50")) .Text(InLabel) ]; //auto& Ret = Grid->AddSlot((WidgetNum / RowCount)*2 + 1, WidgetNum % RowCount) Grid->AddSlot((WidgetNum / RowCount) * Cols + 2, WidgetNum % RowCount) .Padding(12.f, 16.f, 12.f, 16.f) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ HBox ]; ++WidgetNum; SHorizontalBox::FScopedWidgetSlotArguments NewSlot = HBox->AddSlot(); NewSlot.VAlign(VAlign_Center) .HAlign(HAlign_Fill) .AutoWidth(); return MoveTemp(NewSlot); };
789 Объявляет — auto LeftRightLabel = [](const FName& InIconName = FName(), const FText& InLabel = FText::GetEmpty(), const FName& InTextStyle = TEXT("ButtonText")) -> TSharedRef<SWidget> { TSharedPtr<SHorizontalBox> HBox = SNew(SHorizontalBox); float Space = InIconName.IsNone() ? 0.0f : 8.f; if (!InIconName.IsNone()) { HBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush(InIconName)) ]; } if (!InLabel.IsEmpty()) { HBox->AddSlot() .VAlign(VAlign_Center) .Padding(Space, 0.5f, 0.f, 0.f) // Compensate down for the baseline since we're using all caps .AutoWidth() [ SNew(STextBlock) .TextStyle( &FAppStyle::Get().GetWidgetStyle< FTextBlockStyle >( InTextStyle )) .Justification(ETextJustify::Center) .Text(InLabel) ]; } return SNew(SBox).HeightOverride(16.f)[ HBox.ToSharedRef() ]; };
824 Операция — NextSlot(WidgetGrid, LOCTEXT("SButtonPrimaryExampleLabelRounded", "Primary Button")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(8.f, 0.0f) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle( &FAppStyle::Get().GetWidgetStyle< FButtonStyle >( "PrimaryButton" ) ) .TextStyle( &FAppStyle::Get().GetWidgetStyle< FTextBlockStyle >("ButtonText")) [ LeftRightLabel(NAME_None, LOCTEXT("Label", "Label")) ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(8.f, 0.0f) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle( &FAppStyle::Get().GetWidgetStyle< FButtonStyle >( "PrimaryButton" ) ) [ LeftRightLabel("Icons.box-perspective", LOCTEXT("Label", "Label")) ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8.f, 0.0f) [ SNew(SButton) .ButtonStyle( &FAppStyle::Get().GetWidgetStyle< FButtonStyle >( "PrimaryButton" ) ) .VAlign(VAlign_Center) [ LeftRightLabel("Icons.box-perspective") ] ] ]
868 Операция — NextSlot(WidgetGrid, LOCTEXT("SButtonLabelRounded", "Default/Secondary Button")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(8.f, 0.0f) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>( "Button" )) [ LeftRightLabel(NAME_None, LOCTEXT("Label", "Label"), "SmallButtonText") ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(8.f, 0.0f) [ SNew(SButton) .ButtonStyle( &FAppStyle::Get().GetWidgetStyle< FButtonStyle >( "Button" ) ) [ LeftRightLabel("Icons.box-perspective", LOCTEXT("Label", "Label"), "SmallButtonText") ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(8.f, 0.0f) [ SNew(SButton) .ButtonStyle( &FAppStyle::Get().GetWidgetStyle< FButtonStyle >( "Button" ) ) .VAlign(VAlign_Center) [ LeftRightLabel("Icons.box-perspective") ] ] ]
910 Операция — NextSlot(WidgetGrid, LOCTEXT("TextButton", "Simple Button")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(8.f, 0.0f) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) [ LeftRightLabel(NAME_None, LOCTEXT("Label", "Label"), "SmallButtonText") ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(8.f, 0.0f) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) [ LeftRightLabel("Icons.box-perspective", LOCTEXT("Label", "Label"), "SmallButtonText") ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(8.f, 0.0f) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) [ LeftRightLabel("Icons.box-perspective") ] ] ]
950 Операция — NextSlot(WidgetGrid, LOCTEXT("ToggleButton", "Toggle Button")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(8.f) [ SNew(SCheckBox) .Style( &FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckBox")) .IsChecked(ECheckBoxState::Checked) [ LeftRightLabel(NAME_None, LOCTEXT("Label", "Label"), "SmallButtonText") ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(8.f) [ SNew(SCheckBox) .Style( &FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckBox")) .IsChecked(ECheckBoxState::Checked) [ LeftRightLabel("Icons.pyramid", LOCTEXT("Label", "Label"), "SmallButtonText") ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(8.f) [ SNew(SCheckBox) .Style( &FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckBox")) [ LeftRightLabel("Icons.cylinder") ] ] ]
992 Операция — NextSlot(WidgetGrid, LOCTEXT("SegmentedControl", "SegmentedControl")) [ SNew(SSegmentedControl<int32>) .Value(0) // InitialValue // .OnValueChanged_Lambda( [this] (int32 InValue) { SegmentedBoxChoice = InValue; } ) // .Value_Lambda( [this] { return SegmentedBoxChoice; } ) // Bound +SSegmentedControl<int32>::Slot(0) .Icon(FAppStyle::Get().GetBrush("Icons.box-perspective")) .Text(LOCTEXT("Box", "Box")) +SSegmentedControl<int32>::Slot(1) .Icon(FAppStyle::Get().GetBrush("Icons.cylinder")) .Text(LOCTEXT("Cylinder", "Cylinder")) +SSegmentedControl<int32>::Slot(2) .Icon(FAppStyle::Get().GetBrush("Icons.pyramid")) .Text(LOCTEXT("Pyramid", "Pyramid")) +SSegmentedControl<int32>::Slot(3) .Icon(FAppStyle::Get().GetBrush("Icons.sphere")) .Text(LOCTEXT("Sphere", "Sphere")) ]
1018 Операция — NextSlot(WidgetGrid, LOCTEXT("SegmentedControlWithChildren", "SegmentedControl Alt")) [ SNew(SSegmentedControl<int32>) .Value(2) +SSegmentedControl<int32>::Slot(0) [ LeftRightLabel("Icons.box-perspective") ] +SSegmentedControl<int32>::Slot(1) [ LeftRightLabel("Icons.cylinder") ] +SSegmentedControl<int32>::Slot(2) [ LeftRightLabel("Icons.pyramid") ] +SSegmentedControl<int32>::Slot(3) [ LeftRightLabel("Icons.sphere") ] ]
1030 Операция — NextSlot(WidgetGrid, LOCTEXT("SCheckBoxLabel", "Check Box")) [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot().Padding(8.f) [ SNew(SCheckBox).IsChecked(ECheckBoxState::Unchecked) ] + SHorizontalBox::Slot().Padding(8.f) [ SNew(SCheckBox).IsChecked(ECheckBoxState::Unchecked) ] + SHorizontalBox::Slot().Padding(8.f) [ SNew(SCheckBox).IsChecked(ECheckBoxState::Checked) ] + SHorizontalBox::Slot().Padding(8.f) [ SNew(SCheckBox).IsChecked(ECheckBoxState::Undetermined) ] ] ]
1046 Объявляет — TSharedPtr<SHorizontalBox> RadioBox = SNew(SHorizontalBox);
1047 Цикл — for (int i = 0; i < 5; i++)
1049   Операция — RadioBox->AddSlot() .Padding(8.f) [ SNew(SCheckBox).Style(FAppStyle::Get(), "RadioButton") .IsChecked_Lambda( [this, i] () -> ECheckBoxState { return RadioChoice == i ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda( [this, i] (ECheckBoxState InState) { if (InState == ECheckBoxState::Checked ) RadioChoice = i; } ) ]
1058 Операция — RadioBox->AddSlot() .Padding(8.f) [ SNew(STextBlock).Text_Lambda( [this] () { return FText::AsNumber(RadioChoice); } ) ]
1064 Операция — NextSlot(WidgetGrid, LOCTEXT("SRadioButtonLabel", "Radio Button")) [ SNew(SVerticalBox) +SVerticalBox::Slot() [ RadioBox.ToSharedRef() ] ]
1076 Операция — NextSlot(WidgetGrid, LOCTEXT("SComboBoxIconLabel", "SimpleComboBox")) [ SNew(SComboBox<TSharedPtr<FString> >) .ComboBoxStyle( FAppStyle::Get(), "SimpleComboBox") .OptionsSource(&ComboItems) .OnGenerateWidget_Lambda([](TSharedPtr<FString> Item) { return SNew(STextBlock).Text( FText::FromString(*Item)); } ) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.box-perspective")) ] ]
1095 Операция — NextSlot(WidgetGrid, LOCTEXT("SComboBoxLabel", "ComboBox")) .AutoWidth() // .FillWidth(1.0) [ SNew(SComboBox<TSharedPtr<FString> >) .OptionsSource(&ComboItems) .OnGenerateWidget_Lambda([](TSharedPtr<FString> Item) { return SNew(STextBlock).Text( FText::FromString(*Item)); } ) .OnSelectionChanged_Lambda([this] (TSharedPtr<FString> InSelection, ESelectInfo::Type InSelectInfo) { if (InSelection.IsValid() && ComboBoxTitleBlock.IsValid()) { ComboBoxTitleBlock->SetText( FText::FromString(*InSelection)); } } ) [ SAssignNew(ComboBoxTitleBlock, STextBlock).Text(LOCTEXT("ComboLabel", "Label")) ] ]
1258 Операция — NextSlot(WidgetGrid, LOCTEXT("SSliderLabel", "SSlider")) .FillWidth(1.0) [ SNew(SSlider) // .IndentHandle(false) .Orientation(Orient_Horizontal) .Value(0.5f) /* + SHorizontalBox::Slot() .HAlign(HAlign_Center) .FillWidth(0.25f) [ SNew(SSlider) .Orientation(Orient_Vertical) .Value(0.5f) ] */ ]
1313 Операция — NextSlot(WidgetGrid, LOCTEXT("SSpinBoxLabel", "SSpinBox")) .FillWidth(1.0) [ SNew(SBox) .MinDesiredWidth(220) [ SNew(SSpinBox<float>) .MinValue(0.0f) .MaxValue(500.0f) .MinSliderValue(TAttribute< TOptional<float> >(-500.0f)) .MaxSliderValue(TAttribute< TOptional<float> >(500.0f)) .Value(123.0456789) .Delta(0.5f) ] ]
1330 Операция — NextSlot(WidgetGrid, LOCTEXT("SNumericEntryBoxLabel", "SNumericEntryBox")) .FillWidth(1.0) [ SNew(SNumericEntryBox<float>) .MinValue(-1000.0f) .MaxValue(1000.0f) .MinSliderValue(TAttribute< TOptional<float> >(-500.0f)) .MaxSliderValue(TAttribute< TOptional<float> >(500.0f)) .Delta(0.5f) .Value(500.0f) .AllowSpin(true) .OnValueChanged_Lambda( [this] (float InValue) { NumericEntryBoxChoice = InValue; } ) .OnValueCommitted_Lambda( [this] (float InValue, ETextCommit::Type CommitInfo) { NumericEntryBoxChoice = InValue; } ) .Value_Lambda( [this] { return TOptional<float>(NumericEntryBoxChoice); } ) ]
1348 Операция — NextSlot(WidgetGrid, LOCTEXT("SNumericEntryBoxNoSpinLabel", "SNumericEntryBox (No Spin)")) .FillWidth(1.0) [ SNew(SNumericEntryBox<float>) .MinValue(-1000.0f) .MaxValue(1000.0f) .MinSliderValue(TAttribute< TOptional<float> >(-500.0f)) .MaxSliderValue(TAttribute< TOptional<float> >(500.0f)) .Delta(0.5f) .Value(500.0f) .OnValueChanged_Lambda( [this] (float InValue) { NumericEntryBoxChoice = InValue; } ) .OnValueCommitted_Lambda( [this] (float InValue, ETextCommit::Type CommitInfo) { NumericEntryBoxChoice = InValue; } ) .Value_Lambda( [this] { return TOptional<float>(NumericEntryBoxChoice); } ) ]
1366 Операция — NextSlot(WidgetGrid, LOCTEXT("SEditableTextLabel", "SEditableText")) .FillWidth(1.0) [ SNew(SEditableText) .HintText(LOCTEXT("SEditableTextHint", "This is editable text")) ]
1374 Операция — NextSlot(WidgetGrid, LOCTEXT("SEditableTextBoxLabel", "SEditableTextBox")) .FillWidth(1.0) [ SNew(SEditableTextBox) .HintText(LOCTEXT("SEditableTextBoxHint", "This is an editable text box")) ]
1383 Операция — NextSlot(WidgetGrid, LOCTEXT("SMultiLineEditableTextLabel", "SMultiLineEditableText")) .FillWidth(1.0) [ SNew(SBox).MinDesiredHeight(48.f).MinDesiredWidth(200.f) [ SNew(SMultiLineEditableText) .HintText(LOCTEXT("SMultiLineEditableTextHint", "This is multi-line \n\t\t\t editable text")) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ] ]
1395 Операция — NextSlot(WidgetGrid, LOCTEXT("SMultiLineEditableTextBoxLabel", "SMultiLineEditableTextBox")) .FillWidth(1.0) [ SNew(SBox).MinDesiredHeight(48.f).MinDesiredWidth(200.f) [ SNew(SMultiLineEditableTextBox) .HintText(LOCTEXT("SMultiLineEditableTextBoxHint", "This is a multi-line editable text box")) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ] ]
1408 Операция — NextSlot(WidgetGrid, LOCTEXT("SInlineLineEditableTextLabel", "SInlineEditableText")) .FillWidth(1.0) [ SNew(SInlineEditableTextBlock) .Text(LOCTEXT("SInlineEditableTextHint", "Inline Editable Text")) ]
1417 Операция — NextSlot(WidgetGrid, LOCTEXT("SSearchBoxLabel", "SSearchBox")) .FillWidth(1.0) [ SNew(SSearchBox) ]
1424 Операция — NextSlot(WidgetGrid, LOCTEXT("SSProgressBar", "SProgressBar")) .FillWidth(1.0) [ SNew(SProgressBar) .Percent(.5f) ]
1432 Операция — NextSlot(WidgetGrid, LOCTEXT("SSProgressBarMarquee", "SProgressBar marquee")) .FillWidth(1.0) [ SNew(SProgressBar) ]
1439 Операция — NextSlot(WidgetGrid, LOCTEXT("WindowFlashAction", "Window Flash Button")) [ SNew(SButton) .Text(LOCTEXT("WindowFlashLabel", "Window Flash")) .OnClicked_Lambda( [] () -> FReply { FSlateApplication::Get().GetActiveTopLevelWindow()->FlashWindow(); return FReply::Handled(); } ) ]
1448 Объявляет — auto NewMenuDelegate = FNewMenuDelegate::CreateLambda( [&](FMenuBuilder& MenuBuilder) { MenuBuilder.BeginSection(NAME_None, LOCTEXT("MenuHeader1", "Menu Header 1")); MakeMenuEntries(MenuBuilder); MenuBuilder.AddSubMenu(LOCTEXT("SubMenu1", "Sub Menu 1"), FText::GetEmpty(), FNewMenuDelegate::CreateRaw(this, &SStarshipGallery::MakeMenuEntries)); MenuBuilder.EndSection(); MenuBuilder.BeginSection(NAME_None, LOCTEXT("MenuHeader2", "Menu Header 2")); MenuBuilder.AddMenuEntry(LOCTEXT("MenuEntry5", "Menu Entry 5"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.box-perspective"), FUIAction()); MenuBuilder.AddMenuEntry(LOCTEXT("MenuEntry6", "Menu Entry 6"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.box-perspective"), FUIAction()); MenuBuilder.AddMenuEntry(LOCTEXT("MenuEntry7", "Menu Entry 7"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.box-perspective"), FUIAction()); MenuBuilder.AddMenuEntry(LOCTEXT("MenuEntry8", "Menu Entry 8"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.box-perspective"), FUIAction()); MenuBuilder.EndSection(); });
1464 Объявляет — FMenuBarBuilder MenuBar(nullptr);
1466 Вызывает MenuBar.AddPullDownMenu(LOCTEXT("Menu1", "Menu 1"), FText::GetEmpty(), NewMenuDelegate)
1467 Вызывает MenuBar.AddPullDownMenu(LOCTEXT("Menu2", "Menu 2"), FText::GetEmpty(), NewMenuDelegate)
1469 Операция — NextSlot(WidgetGrid, LOCTEXT("MenuBar", "Menu Bar")) [ MenuBar.MakeWidget() ]
1475 Операция — NextSlot(WidgetGrid, LOCTEXT("Toolbar", "Toolbar")) [ BuildToolbar(true) ]
1480 Операция — NextSlot(WidgetGrid, LOCTEXT("Toolbar2", "Toolbar 2")) [ BuildToolbar(false) ]
1485 Возвращает SNew(SBorder) .BorderImage( FAppStyle::Get().GetBrush("ToolPanel.GroupBorder") ) [ SNew(SScrollBox) + SScrollBox::Slot() .Padding(48.0f) [ WidgetGrid.ToSharedRef() ] ]
```

<a id="sym-1166509"></a>

## SStarshipGallery::ConstructWidgetGallery::__anon42c90cec1002

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 744 · function

```
SHorizontalBox::FScopedWidgetSlotArguments SStarshipGallery::ConstructWidgetGallery::__anon42c90cec1002(TSharedPtr<SGridPanel> Grid, const FText& InLabel)
```

Лямбда AST · строки 744–786

```
743 Захват лямбды — [WidgetNum, RowCount, Cols]
745 Объявляет — TSharedRef<SHorizontalBox> HBox = SNew(SHorizontalBox);
748 Операция — Grid->AddSlot((WidgetNum / RowCount) * Cols, WidgetNum % RowCount) .Padding(12.f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked_Lambda([HBox] { return HBox->IsEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([HBox](ECheckBoxState NewState) { HBox->SetEnabled(NewState == ECheckBoxState::Checked); }) ]
759 Операция — Grid->AddSlot((WidgetNum / RowCount) * Cols + 1, WidgetNum % RowCount) .Padding(24.f, 16.f, 12.f, 16.f) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("NormalFont")) .ColorAndOpacity(FAppStyle::Get().GetSlateColor("Colors.White50")) .Text(InLabel) ]
771 Операция — Grid->AddSlot((WidgetNum / RowCount) * Cols + 2, WidgetNum % RowCount) .Padding(12.f, 16.f, 12.f, 16.f) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ HBox ]
779 Операция — ++WidgetNum
781 Объявляет — SHorizontalBox::FScopedWidgetSlotArguments NewSlot = HBox->AddSlot();
782 Вызывает NewSlot.VAlign(VAlign_Center) .HAlign(HAlign_Fill) .AutoWidth()
785 Возвращает MoveTemp(NewSlot)
```

<a id="sym-1166510"></a>

## SStarshipGallery::ConstructWidgetGallery::__anon42c90cec1002::__anon42c90cec1102

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 754 · function

```
SStarshipGallery::ConstructWidgetGallery::__anon42c90cec1002::__anon42c90cec1102
```

Лямбда AST · строки 754–754

```
754 Захват лямбды — [HBox]
754 Возвращает HBox->IsEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1166511"></a>

## SStarshipGallery::ConstructWidgetGallery::__anon42c90cec1002::__anon42c90cec1202

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 755 · function

```
SStarshipGallery::ConstructWidgetGallery::__anon42c90cec1002::__anon42c90cec1202(ECheckBoxState NewState)
```

Лямбда AST · строки 755–755

```
755 Захват лямбды — [HBox]
755 Вызывает HBox->SetEnabled(NewState == ECheckBoxState::Checked)
```

<a id="sym-1166512"></a>

## SStarshipGallery::ConstructWidgetGallery::__anon42c90cec1302

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 790 · function

```
TSharedRef<SWidget> SStarshipGallery::ConstructWidgetGallery::__anon42c90cec1302(const FName& InIconName = FName(), const FText& InLabel = FText::GetEmpty(), const FName& InTextStyle = TEXT("ButtonText"))
```

Лямбда AST · строки 790–821

```
789 Захват лямбды — []
791 Объявляет — TSharedPtr<SHorizontalBox> HBox = SNew(SHorizontalBox);
792 Объявляет — float Space = InIconName.IsNone() ? 0.0f : 8.f;
794 Если (!InIconName.IsNone())
796   Операция — HBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush(InIconName)) ]
806 Если (!InLabel.IsEmpty())
808   Операция — HBox->AddSlot() .VAlign(VAlign_Center) .Padding(Space, 0.5f, 0.f, 0.f) // Compensate down for the baseline since we're using all caps .AutoWidth() [ SNew(STextBlock) .TextStyle( &FAppStyle::Get().GetWidgetStyle< FTextBlockStyle >( InTextStyle )) .Justification(ETextJustify::Center) .Text(InLabel) ]
820 Возвращает SNew(SBox).HeightOverride(16.f)[ HBox.ToSharedRef() ]
```

<a id="sym-1166513"></a>

## SStarshipGallery::ConstructWidgetGallery::__anon42c90cec1402

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 1053 · function

```
ECheckBoxState SStarshipGallery::ConstructWidgetGallery::__anon42c90cec1402()
```

Лямбда AST · строки 1053–1053

```
1053 Захват лямбды — [this, i]
1053 Возвращает RadioChoice == i ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1166514"></a>

## SStarshipGallery::ConstructWidgetGallery::__anon42c90cec1502

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 1054 · function

```
SStarshipGallery::ConstructWidgetGallery::__anon42c90cec1502(ECheckBoxState InState)
```

Лямбда AST · строки 1054–1054

```
1054 Захват лямбды — [this, i]
1054 Если (InState == ECheckBoxState::Checked )
1054   Записывает в RadioChoice значение i
```

<a id="sym-1166515"></a>

## SStarshipGallery::ConstructWidgetGallery::__anon42c90cec1602

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 1061 · function

```
SStarshipGallery::ConstructWidgetGallery::__anon42c90cec1602()
```

Лямбда AST · строки 1061–1061

```
1061 Захват лямбды — [this]
1061 Возвращает FText::AsNumber(RadioChoice)
```

<a id="sym-1166516"></a>

## SStarshipGallery::ConstructWidgetGallery::__anon42c90cec1702

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 1082 · function

```
SStarshipGallery::ConstructWidgetGallery::__anon42c90cec1702(TSharedPtr<FString> Item)
```

Лямбда AST · строки 1082–1084

```
1081 Захват лямбды — []
1083 Возвращает SNew(STextBlock).Text( FText::FromString(*Item))
```

<a id="sym-1166517"></a>

## SStarshipGallery::ConstructWidgetGallery::__anon42c90cec1802

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 1102 · function

```
SStarshipGallery::ConstructWidgetGallery::__anon42c90cec1802(TSharedPtr<FString> Item)
```

Лямбда AST · строки 1102–1104

```
1101 Захват лямбды — []
1103 Возвращает SNew(STextBlock).Text( FText::FromString(*Item))
```

<a id="sym-1166518"></a>

## SStarshipGallery::ConstructWidgetGallery::__anon42c90cec1902

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 1106 · function

```
SStarshipGallery::ConstructWidgetGallery::__anon42c90cec1902(TSharedPtr<FString> InSelection, ESelectInfo::Type InSelectInfo)
```

Лямбда AST · строки 1106–1111

```
1105 Захват лямбды — [this]
1107 Если (InSelection.IsValid() && ComboBoxTitleBlock.IsValid())
1109   Вызывает ComboBoxTitleBlock->SetText( FText::FromString(*InSelection))
```

<a id="sym-1166519"></a>

## SStarshipGallery::ConstructWidgetGallery::__anon42c90cec1a02

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 1342 · function

```
SStarshipGallery::ConstructWidgetGallery::__anon42c90cec1a02(float InValue)
```

Лямбда AST · строки 1342–1342

```
1342 Захват лямбды — [this]
1342 Записывает в NumericEntryBoxChoice значение InValue
```

<a id="sym-1166520"></a>

## SStarshipGallery::ConstructWidgetGallery::__anon42c90cec1b02

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 1343 · function

```
SStarshipGallery::ConstructWidgetGallery::__anon42c90cec1b02(float InValue, ETextCommit::Type CommitInfo)
```

Лямбда AST · строки 1343–1343

```
1343 Захват лямбды — [this]
1343 Записывает в NumericEntryBoxChoice значение InValue
```

<a id="sym-1166521"></a>

## SStarshipGallery::ConstructWidgetGallery::__anon42c90cec1c02

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 1344 · function

```
SStarshipGallery::ConstructWidgetGallery::__anon42c90cec1c02
```

Лямбда AST · строки 1344–1344

```
1344 Захват лямбды — [this]
1344 Возвращает TOptional<float>(NumericEntryBoxChoice)
```

<a id="sym-1166522"></a>

## SStarshipGallery::ConstructWidgetGallery::__anon42c90cec1d02

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 1360 · function

```
SStarshipGallery::ConstructWidgetGallery::__anon42c90cec1d02(float InValue)
```

Лямбда AST · строки 1360–1360

```
1360 Захват лямбды — [this]
1360 Записывает в NumericEntryBoxChoice значение InValue
```

<a id="sym-1166523"></a>

## SStarshipGallery::ConstructWidgetGallery::__anon42c90cec1e02

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 1361 · function

```
SStarshipGallery::ConstructWidgetGallery::__anon42c90cec1e02(float InValue, ETextCommit::Type CommitInfo)
```

Лямбда AST · строки 1361–1361

```
1361 Захват лямбды — [this]
1361 Записывает в NumericEntryBoxChoice значение InValue
```

<a id="sym-1166524"></a>

## SStarshipGallery::ConstructWidgetGallery::__anon42c90cec1f02

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 1362 · function

```
SStarshipGallery::ConstructWidgetGallery::__anon42c90cec1f02
```

Лямбда AST · строки 1362–1362

```
1362 Захват лямбды — [this]
1362 Возвращает TOptional<float>(NumericEntryBoxChoice)
```

<a id="sym-1166525"></a>

## SStarshipGallery::ConstructWidgetGallery::__anon42c90cec2002

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 1443 · function

```
FReply SStarshipGallery::ConstructWidgetGallery::__anon42c90cec2002()
```

Лямбда AST · строки 1443–1443

```
1443 Захват лямбды — []
1443 Вызывает FSlateApplication::Get().GetActiveTopLevelWindow()->FlashWindow()
1443 Возвращает FReply::Handled()
```

<a id="sym-1166526"></a>

## SStarshipGallery::ConstructWidgetGallery::__anon42c90cec2102

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 1450 · function

```
SStarshipGallery::ConstructWidgetGallery::__anon42c90cec2102(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 1450–1462

```
1449 Захват лямбды — [&]
1451 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("MenuHeader1", "Menu Header 1"))
1452 Вызывает MakeMenuEntries(MenuBuilder)
1453 Вызывает MenuBuilder.AddSubMenu(LOCTEXT("SubMenu1", "Sub Menu 1"), FText::GetEmpty(), FNewMenuDelegate::CreateRaw(this, &SStarshipGallery::MakeMenuEntries))
1454 Вызывает MenuBuilder.EndSection()
1456 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("MenuHeader2", "Menu Header 2"))
1457 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("MenuEntry5", "Menu Entry 5"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.box-perspective"), FUIAction())
1458 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("MenuEntry6", "Menu Entry 6"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.box-perspective"), FUIAction())
1459 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("MenuEntry7", "Menu Entry 7"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.box-perspective"), FUIAction())
1460 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("MenuEntry8", "Menu Entry 8"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.box-perspective"), FUIAction())
1461 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1166527"></a>

## SStarshipGallery::SListGalleryWidget::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 1510 · function

```
SStarshipGallery::SListGalleryWidget::SLATE_BEGIN_ARGS(SListGalleryWidget)
```

AST · строки 1510–1510

```
1510 Пустое тело функции.
```

<a id="sym-1166528"></a>

## SStarshipGallery::SListGalleryWidget::SLATE_END_ARGS

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 1511 · function

```
SStarshipGallery::SListGalleryWidget::SLATE_END_ARGS()
```

Границы Ctags · строки 1511–1620

```
1514 Объявляет — TSharedRef<SHorizontalBox> TheBox = SNew(SHorizontalBox);
1516 Записывает в SharedListViewItemsInObservableArray значение MakeShared<UE::Slate::Containers::TObservableArray<TSharedPtr<int32>>>()
1517 Цикл — for (int32 Index = 0; Index < 15; ++Index)
1519   Вызывает ListViewItemsInArray.Add(MakeShared<int32>(Index))
1520   Вызывает ListViewItemsInObservableArray.Add(MakeShared<int32>(Index))
1521   Вызывает SharedListViewItemsInObservableArray->Add(MakeShared<int32>(Index))
1524 Операция — TheBox->AddSlot() [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SButton) .OnClicked_Lambda([this]() { ListViewItemsInArray.Add(MakeShared<int32>(ListViewItemsInArray.Num())); ListViewItemsInObservableArray.Add(MakeShared<int32>(ListViewItemsInObservableArray.Num())); SharedListViewItemsInObservableArray->Add(MakeShared<int32>(SharedListViewItemsInObservableArray->Num())); return FReply::Handled(); }) .Content() [ SNew(STextBlock) .Text(LOCTEXT("Add", "Add")) ] ] + SVerticalBox::Slot() [ SNew(SButton) .OnClicked_Lambda([this]() { int32 Rand = FMath::RandHelper(ListViewItemsInArray.Num()); ListViewItemsInArray.RemoveAt(Rand); ListViewItemsInObservableArray.RemoveAt(Rand); SharedListViewItemsInObservableArray->RemoveAt(Rand); return FReply::Handled(); }) .Content() [ SNew(STextBlock) .Text(LOCTEXT("Remove", "Remove")) ] ] ]
1562 Операция — TheBox->AddSlot() [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SAssignNew(ListView_List, SListView<TSharedPtr<int32>>) .ListItemsSource(&ListViewItemsInArray) .ListItemsSource(&ListViewItemsInObservableArray) .ListItemsSource(SharedListViewItemsInObservableArray) .OnGenerateRow_Lambda([](TSharedPtr<int32> Value, const TSharedRef<STableViewBase>& OwnerTable) { typedef STableRow<TSharedPtr<int32>> RowType; TSharedRef<RowType> NewRow = SNew(RowType, OwnerTable); NewRow->SetContent(SNew(STextBlock).Text(FText::AsNumber(*Value.Get()))); return NewRow; }) ] + SVerticalBox::Slot() [ SAssignNew(ListView_Tile, STileView<TSharedPtr<int32>>) .ListItemsSource(&ListViewItemsInArray) .ListItemsSource(&ListViewItemsInObservableArray) .ListItemsSource(SharedListViewItemsInObservableArray) .OnGenerateTile_Lambda([](TSharedPtr<int32> Value, const TSharedRef<STableViewBase>& OwnerTable) { typedef STableRow<TSharedPtr<int32>> RowType; TSharedRef<RowType> NewRow = SNew(RowType, OwnerTable); NewRow->SetContent(SNew(STextBlock).Text(FText::AsNumber(*Value.Get()))); return NewRow; }) ] + SVerticalBox::Slot() [ SAssignNew(ListView_Tree, STreeView<TSharedPtr<int32>>) .TreeItemsSource(&ListViewItemsInArray) .TreeItemsSource(&ListViewItemsInObservableArray) .TreeItemsSource(SharedListViewItemsInObservableArray) .OnGenerateRow_Lambda([](TSharedPtr<int32> Value, const TSharedRef<STableViewBase>& OwnerTable) { typedef STableRow<TSharedPtr<int32>> RowType; TSharedRef<RowType> NewRow = SNew(RowType, OwnerTable); NewRow->SetContent(SNew(STextBlock).Text(FText::AsNumber(*Value.Get()))); return NewRow; }) .OnGetChildren_Lambda([](TSharedPtr<int32> Parent, TArray<TSharedPtr<int32>>& OutParent) { OutParent.Add(MakeShared<int32>(99)); }) ] ]
1619 Операция — ChildSlot[TheBox]
```

<a id="sym-1166529"></a>

## SStarshipGallery::SListGalleryWidget::SLATE_END_ARGS::__anon42c90cec2202

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 1531 · function

```
SStarshipGallery::SListGalleryWidget::SLATE_END_ARGS::__anon42c90cec2202()
```

Лямбда AST · строки 1531–1536

```
1530 Захват лямбды — [this]
1532 Вызывает ListViewItemsInArray.Add(MakeShared<int32>(ListViewItemsInArray.Num()))
1533 Вызывает ListViewItemsInObservableArray.Add(MakeShared<int32>(ListViewItemsInObservableArray.Num()))
1534 Вызывает SharedListViewItemsInObservableArray->Add(MakeShared<int32>(SharedListViewItemsInObservableArray->Num()))
1535 Возвращает FReply::Handled()
```

<a id="sym-1166530"></a>

## SStarshipGallery::SListGalleryWidget::SLATE_END_ARGS::__anon42c90cec2302

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 1547 · function

```
SStarshipGallery::SListGalleryWidget::SLATE_END_ARGS::__anon42c90cec2302()
```

Лямбда AST · строки 1547–1553

```
1546 Захват лямбды — [this]
1548 Объявляет — int32 Rand = FMath::RandHelper(ListViewItemsInArray.Num());
1549 Вызывает ListViewItemsInArray.RemoveAt(Rand)
1550 Вызывает ListViewItemsInObservableArray.RemoveAt(Rand)
1551 Вызывает SharedListViewItemsInObservableArray->RemoveAt(Rand)
1552 Возвращает FReply::Handled()
```

<a id="sym-1166531"></a>

## SStarshipGallery::SListGalleryWidget::SLATE_END_ARGS::__anon42c90cec2402

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 1572 · function

```
SStarshipGallery::SListGalleryWidget::SLATE_END_ARGS::__anon42c90cec2402(TSharedPtr<int32> Value, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 1572–1579

```
1571 Захват лямбды — []
1573 Операция — typedef STableRow<TSharedPtr<int32>> RowType;
1575 Объявляет — TSharedRef<RowType> NewRow = SNew(RowType, OwnerTable);
1576 Вызывает NewRow->SetContent(SNew(STextBlock).Text(FText::AsNumber(*Value.Get())))
1578 Возвращает NewRow
```

<a id="sym-1166532"></a>

## SStarshipGallery::SListGalleryWidget::SLATE_END_ARGS::__anon42c90cec2502

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 1588 · function

```
SStarshipGallery::SListGalleryWidget::SLATE_END_ARGS::__anon42c90cec2502(TSharedPtr<int32> Value, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 1588–1595

```
1587 Захват лямбды — []
1589 Операция — typedef STableRow<TSharedPtr<int32>> RowType;
1591 Объявляет — TSharedRef<RowType> NewRow = SNew(RowType, OwnerTable);
1592 Вызывает NewRow->SetContent(SNew(STextBlock).Text(FText::AsNumber(*Value.Get())))
1594 Возвращает NewRow
```

<a id="sym-1166533"></a>

## SStarshipGallery::SListGalleryWidget::SLATE_END_ARGS::__anon42c90cec2602

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 1604 · function

```
SStarshipGallery::SListGalleryWidget::SLATE_END_ARGS::__anon42c90cec2602(TSharedPtr<int32> Value, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 1604–1611

```
1603 Захват лямбды — []
1605 Операция — typedef STableRow<TSharedPtr<int32>> RowType;
1607 Объявляет — TSharedRef<RowType> NewRow = SNew(RowType, OwnerTable);
1608 Вызывает NewRow->SetContent(SNew(STextBlock).Text(FText::AsNumber(*Value.Get())))
1610 Возвращает NewRow
```

<a id="sym-1166534"></a>

## SStarshipGallery::SListGalleryWidget::SLATE_END_ARGS::__anon42c90cec2702

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 1613 · function

```
SStarshipGallery::SListGalleryWidget::SLATE_END_ARGS::__anon42c90cec2702(TSharedPtr<int32> Parent, TArray<TSharedPtr<int32>>& OutParent)
```

Лямбда AST · строки 1613–1615

```
1612 Захват лямбды — []
1614 Вызывает OutParent.Add(MakeShared<int32>(99))
```

<a id="sym-1166535"></a>

## SStarshipGallery::SListGalleryWidget::~SListGalleryWidget

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 1621 · function

```
SStarshipGallery::SListGalleryWidget::~SListGalleryWidget()
```

AST · строки 1621–1639

```
1623 Если (ListView_List)
1625   Вызывает ListView_List->ClearItemsSource()
1626   Вызывает ListView_List.Reset()
1628 Если (ListView_Tile)
1630   Вызывает ListView_Tile->ClearItemsSource()
1631   Вызывает ListView_Tile.Reset()
1633 Если (ListView_Tree)
1635   Вызывает ListView_Tree->ClearRootItemsSource()
1636   Вызывает ListView_Tree.Reset()
1638 Операция — ChildSlot[SNullWidget::NullWidget]
```

<a id="sym-1166536"></a>

## SStarshipGallery::ConstructListGallery

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 1642 · function

```
TSharedRef<SWidget> SStarshipGallery::ConstructListGallery()
```

Возвращает результат SNew с аргументами SListGalleryWidget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1642–1645

```
1644 Возвращает SNew(SListGalleryWidget)
```

<a id="sym-1166537"></a>

## MakeStarshipGallery

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.cpp, строка 1657 · function

```
TSharedRef<SWidget> MakeStarshipGallery()
```

Возвращает результат SNew с аргументами SStarshipGallery. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1657–1660

```
1659 Возвращает SNew(SStarshipGallery)
```

<a id="sym-1166538"></a>

## MakeStarshipGallery

Source/Runtime/AppFramework/Private/Framework/Testing/SStarshipGallery.h, строка 11 · prototype

```
TSharedRef<SWidget> MakeStarshipGallery()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166537)

Комментарий исходника

```
@return a new Starship Widget Test Gallery
```

<a id="sym-1166539"></a>

## FTableViewDragDrop::DRAG_DROP_OPERATOR_TYPE

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 45 · prototype

```
FTableViewDragDrop::DRAG_DROP_OPERATOR_TYPE(FTableViewDragDrop,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1166540"></a>

## FTableViewDragDrop::New

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 47 · function

```
TSharedRef<FTableViewDragDrop> FTableViewDragDrop::New(const TSharedRef<FTestData> & InTestData)
```

AST · строки 47–50

```
49 Возвращает MakeShareable(new FTableViewDragDrop(InTestData))
```

<a id="sym-1166541"></a>

## FTableViewDragDrop::GetDraggedItem

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 52 · function

```
const TSharedRef<FTestData> & FTableViewDragDrop::GetDraggedItem() const
```

Границы Ctags · строки 52–52

```
52 Возвращает TestData
```

<a id="sym-1166542"></a>

## FTableViewDragDrop::FTableViewDragDrop

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 55 · function

```
FTableViewDragDrop::FTableViewDragDrop(const TSharedRef<FTestData> & InTestData)
```

AST · строки 55–58

```
56 Инициализирует — : TestData( InTestData )
57 Пустое тело функции.
```

<a id="sym-1166543"></a>

## FTestData::Make

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 70 · function

```
TSharedRef<FTestData> FTestData::Make(const FText & ChildName)
```

AST · строки 70–73

```
72 Возвращает MakeShareable( new FTestData( ChildName, MakeRandomItemHeight() ) )
```

<a id="sym-1166544"></a>

## FTestData::RemoveRecursive

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 79 · function

```
bool FTestData::RemoveRecursive(TArray<TSharedPtr<FTestData>> & RemoveFrom,const TSharedPtr<FTestData> & ItemToRemove)
```

AST · строки 79–98

```
81 Объявляет — int32 ItemIndex = RemoveFrom.Find(ItemToRemove);
82 Если (ItemIndex != INDEX_NONE)
84   Вызывает RemoveFrom.RemoveAt(ItemIndex)
85   Возвращает true
89 Цикл — for (ItemIndex = 0; ItemIndex < RemoveFrom.Num(); ++ItemIndex)
91   Если (RemoveRecursive(RemoveFrom[ItemIndex]->Children, ItemToRemove))
93     Возвращает true
97 Возвращает false
```

<a id="sym-1166545"></a>

## FTestData::InsertRecursive

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 107 · function

```
bool FTestData::InsertRecursive(TArray<TSharedPtr<FTestData>> & InsertInto,const TSharedRef<FTestData> & ItemToInsert,const TSharedRef<FTestData> & TargetItem,EItemDropZone RelativeLocation)
```

AST · строки 107–138

```
109 Объявляет — const int32 TargetIndex = InsertInto.Find(TargetItem);
110 Если (TargetIndex != INDEX_NONE)
112   Если (RelativeLocation == EItemDropZone::AboveItem)
114     Вызывает InsertInto.Insert(ItemToInsert, TargetIndex)
116   Иначе
116     Если (RelativeLocation == EItemDropZone::BelowItem)
118       Вызывает InsertInto.Insert(ItemToInsert, TargetIndex + 1)
120     Иначе
122       Вызывает ensure(RelativeLocation == EItemDropZone::OntoItem)
123       Вызывает InsertInto[TargetIndex]->Children.Insert(ItemToInsert, 0)
125   Возвращает true
129 Цикл — for (int32 ItemIndex = 0; ItemIndex < InsertInto.Num(); ++ItemIndex)
131   Если (InsertRecursive(InsertInto[ItemIndex]->Children, ItemToInsert, TargetItem, RelativeLocation))
133     Возвращает true
137 Возвращает false
```

<a id="sym-1166546"></a>

## FTestData::MakeRandomItemHeight

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 140 · function

```
float FTestData::MakeRandomItemHeight()
```

AST · строки 140–143

```
142 Возвращает static_cast<float>(rand()) / static_cast<float>(RAND_MAX) * 50.0f
```

<a id="sym-1166547"></a>

## FTestData::BinaryProbability

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 153 · function

```
bool FTestData::BinaryProbability(int32 Level)
```

AST · строки 153–167

```
155 Если (Level < 0)
157   Возвращает true
159 Иначе
159   Если ( rand() < RAND_MAX / 2 )
161     Возвращает BinaryProbability(Level - 1)
163   Иначе
165     Возвращает false
```

<a id="sym-1166548"></a>

## FTestData::GenerateChildren

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 178 · function

```
int32 FTestData::GenerateChildren(TSharedRef<FTestData> MakeChildrenForMe,int32 DescendantsLeftToMake,int32 NestingDepth)
```

AST · строки 178–208

```
180 Цикл — for ( ; DescendantsLeftToMake >= 0; )
182   Объявляет — TSharedRef<FTestData> NewChild = FTestData::Make( LOCTEXT("ChildItem", "Child Item" ) );
183   Вызывает MakeChildrenForMe->AddChild( NewChild )
184   Операция — --DescendantsLeftToMake
187   Объявляет — const bool bAscend = BinaryProbability(5-NestingDepth);
189   Объявляет — const bool bDescend = !bAscend && BinaryProbability(NestingDepth);
191   Если ( bAscend )
194     Возвращает DescendantsLeftToMake
196   Иначе
196     Если ( bDescend )
199       Записывает в DescendantsLeftToMake значение GenerateChildren( NewChild, DescendantsLeftToMake, NestingDepth+1 )
201     Иначе
207 Возвращает DescendantsLeftToMake
```

<a id="sym-1166549"></a>

## FTestData::AddChild

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 217 · function

```
void FTestData::AddChild(TSharedRef<FTestData> InChild)
```

Передаёт управление Children.Add с аргументами  InChild . Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает Children.Add( InChild )
```

<a id="sym-1166550"></a>

## FTestData::GetName

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 223 · function

```
const FText & FTestData::GetName() const
```

Границы Ctags · строки 223–226

```
225 Возвращает Name
```

<a id="sym-1166551"></a>

## FTestData::SetName

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 233 · function

```
void FTestData::SetName(const FText & InNewName)
```

Выполняет присваивание Name из InNewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 233–236

```
235 Записывает в Name значение InNewName
```

<a id="sym-1166552"></a>

## FTestData::GetChildren

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 243 · function

```
void FTestData::GetChildren(TArray<TSharedPtr<FTestData>> & OutChildren)
```

Выполняет присваивание OutChildren из Children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 243–246

```
245 Записывает в OutChildren значение Children
```

<a id="sym-1166553"></a>

## FTestData::GetNumber

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 249 · function

```
float FTestData::GetNumber() const
```

AST · строки 249–252

```
251 Возвращает Number
```

<a id="sym-1166554"></a>

## FTestData::SetNumber

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 255 · function

```
void FTestData::SetNumber(float NewValue)
```

Выполняет присваивание Number из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 255–258

```
257 Записывает в Number значение NewValue
```

<a id="sym-1166555"></a>

## FTestData::FTestData

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 266 · function

```
FTestData::FTestData(const FText & InName,float InValue)
```

AST · строки 266–270

```
267 Инициализирует — : Name( InName ) , Number( InValue )
269 Пустое тело функции.
```

<a id="sym-1166556"></a>

## STestMenu::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 284 · function

```
STestMenu::SLATE_BEGIN_ARGS(STestMenu)
```

AST · строки 284–284

```
284 Пустое тело функции.
```

<a id="sym-1166557"></a>

## STestMenu::SLATE_END_ARGS

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 285 · function

```
STestMenu::SLATE_END_ARGS()
```

Границы Ctags · строки 285–336

```
294 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("Menu.Background")) .Padding( FMargin(5) ) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SButton) .Text(LOCTEXT("TestMenuButtonText00", "Option 00")) .ToolTipText(LOCTEXT("TestMenuButtonToolTip00", "The first option text.")) ] +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(PopupAnchor, SMenuAnchor) .Placement(MenuPlacement_MenuRight) .OnGetMenuContent( this, &STestMenu::OnGetContent ) [ SNew(SButton) .Text(LOCTEXT("TestMenuButtonText01", "Option 01 >")) .ToolTipText(LOCTEXT("TestMenuButtonToolTip01", "The first option text.")) .OnClicked( this, &STestMenu::OpenSubmenu ) ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SButton) .Text(LOCTEXT("TestMenuButtonText02", "Option 02") ) ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SButton) .Text(LOCTEXT("TestMenuButtonText03", "Option 03")) .ToolTipText(LOCTEXT("TestMenuButtonToolTip03", "The fourth option text.")) ] ] ]
```

<a id="sym-1166558"></a>

## STestMenu::OpenSubmenu

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 339 · function

```
FReply STestMenu::OpenSubmenu()
```

AST · строки 339–343

```
341 Вызывает PopupAnchor->SetIsOpen( ! PopupAnchor->IsOpen() )
342 Возвращает FReply::Handled()
```

<a id="sym-1166559"></a>

## STestMenu::OnGetContent

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 345 · function

```
TSharedRef<SWidget> STestMenu::OnGetContent() const
```

Возвращает результат SNew с аргументами STestMenu. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 345–348

```
347 Возвращает SNew(STestMenu)
```

<a id="sym-1166560"></a>

## SItemEditor::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 360 · function

```
SItemEditor::SLATE_BEGIN_ARGS(SItemEditor)
```

AST · строки 360–362

```
361 Инициализирует — : _ItemToEdit()
362 Пустое тело функции.
```

<a id="sym-1166561"></a>

## SItemEditor::SLATE_EVENT

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 364 · function

```
SItemEditor::SLATE_EVENT(FOnCanAcceptDrop,OnCanAcceptDrop)
```

Границы Ctags · строки 364–453

```
374 Объявляет — FSlateFontInfo ItemEditorFont = FCoreStyle::Get().GetFontStyle(TEXT("NormalFont"));
376 Если ( ColumnName == TEXT("Name") )
381   Объявляет — TSharedRef<SWidget> CellContent = SNew( STextBlock ) .Font( ItemEditorFont ) .Text( this, &SItemEditor::OnReadText );
386   Если ( OwnerTablePtr.Pin()->GetTableViewMode() == ETableViewMode::Tree )
389     Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew( SExpanderArrow, SharedThis(this) ) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ CellContent ]
403   Иначе
406     Возвращает CellContent
409 Иначе
409   Если (ColumnName == TEXT("Number"))
411     Возвращает SNew(SSpinBox<float>) .MinValue(-5) .MaxValue(800) .Font( ItemEditorFont ) .Value( this, &SItemEditor::OnReadValue ) .OnValueChanged( this, &SItemEditor::OnWriteValue )
419   Иначе
419     Если (ColumnName == TEXT("TextField"))
421       Возвращает SAssignNew( MyTextBox, SEditableTextBox ) .Font( ItemEditorFont ) .Text( this, &SItemEditor::OnReadText ) .OnTextChanged( this, &SItemEditor::OnTextChanged )
427     Иначе
427       Если (ColumnName == TEXT("TextBlock"))
429         Возвращает SNew( STextBlock ) .Font( ItemEditorFont ) .Text( this, &SItemEditor::OnReadText )
431       Иначе
431         Если (ColumnName == TEXT("AddChild"))
433           Возвращает SNew(SBorder) .HAlign(HAlign_Center) .Padding(this, &SItemEditor::GetVariableHeight) [ SNew( SButton ) .TouchMethod( EButtonTouchMethod::PreciseTap ) .OnClicked( this, &SItemEditor::OnAddChild ) [ SNew(STextBlock) .Text( LOCTEXT("AddChildButtonText", "+") ) ] ]
447         Иначе
449           Возвращает SNew(STextBlock) . Text( FText::Format( LOCTEXT("UnsupprtedColumnText", "Unsupported Column: {0}"), FText::FromName( ColumnName ) ) )
```

<a id="sym-1166562"></a>

## SItemEditor::Construct

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 460 · function

```
void SItemEditor::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 460–470

```
462 Записывает в ItemToEdit значение InArgs._ItemToEdit
464 Вызывает FSuperRowType::Construct( FSuperRowType::FArguments() .OnCanAcceptDrop(InArgs._OnCanAcceptDrop) .OnAcceptDrop(InArgs._OnAcceptDrop) .OnDragDetected(InArgs._OnDragDetected) .Padding(0) , InOwnerTableView)
```

<a id="sym-1166563"></a>

## SItemEditor::SpawnContextMenu

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 472 · function

```
void SItemEditor::SpawnContextMenu(const FVector2D & SpawnLocation)
```

AST · строки 472–482

```
474 Вызывает FSlateApplication::Get().PushMenu ( SharedThis( this ), FWidgetPath(), GetPopupContent(), SpawnLocation, FPopupTransitionEffect( FPopupTransitionEffect::ContextMenu ) )
```

<a id="sym-1166564"></a>

## SItemEditor::GetVariableHeight

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 486 · function

```
FMargin SItemEditor::GetVariableHeight() const
```

AST · строки 486–489

```
488 Возвращает FMargin( 0,0,0,this->ItemToEdit->GetNumber() )
```

<a id="sym-1166565"></a>

## SItemEditor::GetPopupContent

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 491 · function

```
TSharedRef<SWidget> SItemEditor::GetPopupContent()
```

Возвращает результат SNew с аргументами STestMenu. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 491–494

```
493 Возвращает SNew(STestMenu)
```

<a id="sym-1166566"></a>

## SItemEditor::OnAddChild

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 496 · function

```
FReply SItemEditor::OnAddChild()
```

AST · строки 496–500

```
498 Вызывает ItemToEdit->AddChild( FTestData::Make( LOCTEXT("NewChild", "New Child") ) )
499 Возвращает FReply::Handled()
```

<a id="sym-1166567"></a>

## SItemEditor::OnTextChanged

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 503 · function

```
void SItemEditor::OnTextChanged(const FText & NewText)
```

AST · строки 503–509

```
505 Если (ItemToEdit.IsValid())
507   Вызывает ItemToEdit->SetName( NewText )
```

<a id="sym-1166568"></a>

## SItemEditor::OnReadText

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 512 · function

```
FText SItemEditor::OnReadText() const
```

AST · строки 512–522

```
514 Если (ItemToEdit.IsValid())
516   Возвращает ItemToEdit->GetName()
518 Иначе
520   Возвращает FText::GetEmpty()
```

<a id="sym-1166569"></a>

## SItemEditor::OnReadValue

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 524 · function

```
float SItemEditor::OnReadValue() const
```

Возвращает результат ItemToEdit->GetNumber без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 524–527

```
526 Возвращает ItemToEdit->GetNumber()
```

<a id="sym-1166570"></a>

## SItemEditor::OnWriteValue

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 529 · function

```
void SItemEditor::OnWriteValue(float NewValue)
```

Передаёт управление ItemToEdit->SetNumber с аргументами NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 529–532

```
531 Вызывает ItemToEdit->SetNumber(NewValue)
```

<a id="sym-1166571"></a>

## STileItemEditor::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 550 · function

```
STileItemEditor::SLATE_BEGIN_ARGS(STileItemEditor)
```

AST · строки 550–552

```
551 Инициализирует — : _ItemToEdit()
552 Пустое тело функции.
```

<a id="sym-1166572"></a>

## STileItemEditor::SLATE_EVENT

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 554 · function

```
STileItemEditor::SLATE_EVENT(FOnCanAcceptDrop,OnCanAcceptDrop)
```

Границы Ctags · строки 554–630

```
568 Вызывает STableRow<TSharedPtr<FTestData> >::ConstructInternal( STableRow::FArguments() .OnCanAcceptDrop(InArgs._OnCanAcceptDrop) .OnAcceptDrop(InArgs._OnAcceptDrop) .OnDragDetected(InArgs._OnDragDetected) .ShowSelection(true) , InOwnerTableView)
575 Записывает в ItemToEdit значение InArgs._ItemToEdit
577 Объявляет — FSlateFontInfo ItemEditorFont = FCoreStyle::Get().GetFontStyle(TEXT("NormalFont"));
579 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage( FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder") ) .BorderBackgroundColor(FLinearColor(1,1,1,0.45f)) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(4) [ // Name SNew( STextBlock ) .Font( ItemEditorFont ) .Text( this, &STileItemEditor::OnReadText ) ] +SVerticalBox::Slot() .AutoHeight() .Padding(2) [ // Number SNew(SSpinBox<float>) .MinValue(-5) .MaxValue(15) .Font( ItemEditorFont ) .Value( this, &STileItemEditor::OnReadValue ) .OnValueChanged( this, &STileItemEditor::OnWriteValue ) ] +SVerticalBox::Slot() .AutoHeight() .Padding(2) [ //TextField SNew( SEditableTextBox ) .Font( ItemEditorFont ) .Text( this, &STileItemEditor::OnReadText ) .OnTextChanged( this, &STileItemEditor::OnTextChanged ) ] +SVerticalBox::Slot() .AutoHeight() .Padding(2) [ //TextBlock SNew( STextBlock ) .Font( ItemEditorFont ) .Text( this, &STileItemEditor::OnReadText ) ] ] ]
```

<a id="sym-1166573"></a>

## STileItemEditor::SpawnContextMenu

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 632 · function

```
void STileItemEditor::SpawnContextMenu(const FVector2D & SpawnLocation)
```

AST · строки 632–642

```
634 Вызывает FSlateApplication::Get().PushMenu ( SharedThis( this ), FWidgetPath(), GetPopupContent(), SpawnLocation, FPopupTransitionEffect( FPopupTransitionEffect::ContextMenu ) )
```

<a id="sym-1166574"></a>

## STileItemEditor::GetPopupContent

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 646 · function

```
TSharedRef<SWidget> STileItemEditor::GetPopupContent()
```

Возвращает результат SNew с аргументами STestMenu. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 646–649

```
648 Возвращает SNew(STestMenu)
```

<a id="sym-1166575"></a>

## STileItemEditor::OnTextChanged

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 652 · function

```
void STileItemEditor::OnTextChanged(const FText & NewText)
```

AST · строки 652–658

```
654 Если (ItemToEdit.IsValid())
656   Вызывает ItemToEdit->SetName( NewText )
```

<a id="sym-1166576"></a>

## STileItemEditor::OnReadText

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 661 · function

```
FText STileItemEditor::OnReadText() const
```

AST · строки 661–669

```
663 Если ( ItemToEdit.IsValid() )
665   Возвращает ItemToEdit->GetName()
668 Возвращает FText::GetEmpty()
```

<a id="sym-1166577"></a>

## STileItemEditor::OnReadValue

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 671 · function

```
float STileItemEditor::OnReadValue() const
```

Возвращает результат ItemToEdit->GetNumber без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 671–674

```
673 Возвращает ItemToEdit->GetNumber()
```

<a id="sym-1166578"></a>

## STileItemEditor::OnWriteValue

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 676 · function

```
void STileItemEditor::OnWriteValue(float NewValue)
```

Передаёт управление ItemToEdit->SetNumber с аргументами NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 676–679

```
678 Вызывает ItemToEdit->SetNumber(NewValue)
```

<a id="sym-1166579"></a>

## SHorizontalListItemEditor::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 693 · function

```
SHorizontalListItemEditor::SLATE_BEGIN_ARGS(SHorizontalListItemEditor)
```

AST · строки 693–695

```
694 Инициализирует — : _ItemToEdit()
695 Пустое тело функции.
```

<a id="sym-1166580"></a>

## SHorizontalListItemEditor::SLATE_EVENT

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 697 · function

```
SHorizontalListItemEditor::SLATE_EVENT(FOnCanAcceptDrop,OnCanAcceptDrop)
```

Границы Ctags · строки 697–774

```
711 Вызывает STableRow<TSharedPtr<FTestData> >::ConstructInternal( STableRow::FArguments() .OnCanAcceptDrop(InArgs._OnCanAcceptDrop) .OnAcceptDrop(InArgs._OnAcceptDrop) .OnDragDetected(InArgs._OnDragDetected) .ShowSelection(true) , InOwnerTableView)
718 Записывает в ItemToEdit значение InArgs._ItemToEdit
720 Объявляет — FSlateFontInfo ItemEditorFont = FCoreStyle::Get().GetFontStyle(TEXT("NormalFont"));
722 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage( FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder") ) .BorderBackgroundColor(FLinearColor(1,1,1,0.45f)) .Padding(this, &SHorizontalListItemEditor::GetVariableWidth) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(4) [ // Name SNew( STextBlock ) .Font( ItemEditorFont ) .Text( this, &SHorizontalListItemEditor::OnReadText ) ] +SVerticalBox::Slot() .AutoHeight() .Padding(2) [ // Number SNew(SSpinBox<float>) .MinValue(-5) .MaxValue(800) .Font( ItemEditorFont ) .Value( this, &SHorizontalListItemEditor::OnReadValue ) .OnValueChanged( this, &SHorizontalListItemEditor::OnWriteValue ) ] +SVerticalBox::Slot() .AutoHeight() .Padding(2) [ //TextField SNew( SEditableTextBox ) .Font( ItemEditorFont ) .Text( this, &SHorizontalListItemEditor::OnReadText ) .OnTextChanged( this, &SHorizontalListItemEditor::OnTextChanged ) ] +SVerticalBox::Slot() .AutoHeight() .Padding(2) [ //TextBlock SNew( STextBlock ) .Font( ItemEditorFont ) .Text( this, &SHorizontalListItemEditor::OnReadText ) ] ] ]
```

<a id="sym-1166581"></a>

## SHorizontalListItemEditor::SpawnContextMenu

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 776 · function

```
void SHorizontalListItemEditor::SpawnContextMenu(const FVector2D & SpawnLocation)
```

AST · строки 776–786

```
778 Вызывает FSlateApplication::Get().PushMenu ( SharedThis( this ), FWidgetPath(), GetPopupContent(), SpawnLocation, FPopupTransitionEffect( FPopupTransitionEffect::ContextMenu ) )
```

<a id="sym-1166582"></a>

## SHorizontalListItemEditor::GetVariableWidth

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 789 · function

```
FMargin SHorizontalListItemEditor::GetVariableWidth() const
```

AST · строки 789–792

```
791 Возвращает FMargin(0, 0, this->ItemToEdit->GetNumber(), 0)
```

<a id="sym-1166583"></a>

## SHorizontalListItemEditor::GetPopupContent

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 794 · function

```
TSharedRef<SWidget> SHorizontalListItemEditor::GetPopupContent()
```

Возвращает результат SNew с аргументами STestMenu. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 794–797

```
796 Возвращает SNew(STestMenu)
```

<a id="sym-1166584"></a>

## SHorizontalListItemEditor::OnTextChanged

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 800 · function

```
void SHorizontalListItemEditor::OnTextChanged(const FText & NewText)
```

AST · строки 800–806

```
802 Если (ItemToEdit.IsValid())
804   Вызывает ItemToEdit->SetName( NewText )
```

<a id="sym-1166585"></a>

## SHorizontalListItemEditor::OnReadText

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 809 · function

```
FText SHorizontalListItemEditor::OnReadText() const
```

AST · строки 809–817

```
811 Если ( ItemToEdit.IsValid() )
813   Возвращает ItemToEdit->GetName()
816 Возвращает FText::GetEmpty()
```

<a id="sym-1166586"></a>

## SHorizontalListItemEditor::OnReadValue

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 819 · function

```
float SHorizontalListItemEditor::OnReadValue() const
```

Возвращает результат ItemToEdit->GetNumber без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 819–822

```
821 Возвращает ItemToEdit->GetNumber()
```

<a id="sym-1166587"></a>

## SHorizontalListItemEditor::OnWriteValue

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 824 · function

```
void SHorizontalListItemEditor::OnWriteValue(float NewValue)
```

Передаёт управление ItemToEdit->SetNumber с аргументами NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 824–827

```
826 Вызывает ItemToEdit->SetNumber(NewValue)
```

<a id="sym-1166588"></a>

## STableViewTesting::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 844 · function

```
STableViewTesting::SLATE_BEGIN_ARGS(STableViewTesting)
```

AST · строки 844–844

```
844 Пустое тело функции.
```

<a id="sym-1166589"></a>

## STableViewTesting::SLATE_END_ARGS

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 846 · function

```
STableViewTesting::SLATE_END_ARGS()
```

Границы Ctags · строки 846–1165

```
856 Объявляет — TSharedRef<SScrollBar> ExternalScrollbar = SNew(SScrollBar);
860 Операция — this->ChildSlot [ // Start by making a vertical box panel SNew( SVerticalBox ) // The first slot is a row of information about the test case. +SVerticalBox::Slot() .AutoHeight() .Padding( 5.0f ) [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock).Text( this, &STableViewTesting::GetNumGeneratedChildren ) ] +SHorizontalBox::Slot().AutoWidth() .Padding(20,0,0,0) .VAlign(VAlign_Center) [ SNew(STextBlock).Text( LOCTEXT("TotalChildrenLabel", "Total children:") ) ] +SHorizontalBox::Slot().AutoWidth() [ // We set how many data items we want in our test case. SNew(SNumericEntryBox<int32>) .Value( this, &STableViewTesting::GetNumTotalItems ) .OnValueChanged( this, &STableViewTesting::NumItems_OnValueChanged ) ] +SHorizontalBox::Slot().AutoWidth() [ // Press rebuild to clear out the old data items and create the new ones (however many are specified by SEditableTextBox) SNew(SButton) .Text( LOCTEXT("RebuildDataButtonLabel", "Rebuild Data") ) .OnClicked( this, &STableViewTesting::Rebuild_OnClicked ) ] +SHorizontalBox::Slot().AutoWidth() .Padding(10, 0, 0, 0) [ // We set how many data items we want in our test case. SNew(SNumericEntryBox<int32>) .Value( this, &STableViewTesting::GetScrollToIndex ) .OnValueChanged( this, &STableViewTesting::ScrollToIndex_OnValueChanged ) ] +SHorizontalBox::Slot().AutoWidth() [ // Press rebuild to clear out the old data items and create the new ones (however many are specified by SEditableTextBox) SNew(SButton) .Text(LOCTEXT("ScrollToItemButtonLabel", "Scroll to Item")) .OnClicked( this, &STableViewTesting::ScrollToIndex_OnClicked ) ] +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SSpacer) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &STableViewTesting::IsScrollAnimChecked) .OnCheckStateChanged(this, &STableViewTesting::HandleScrollAnimCheckStateChanged) ] +SHorizontalBox::Slot().AutoWidth() .Padding(2,0,0,0) .VAlign(VAlign_Center) [ SNew(STextBlock).Text( LOCTEXT("AnimateScrollingLabel", "Animate Scrolling") ) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(10, 0, 0, 0) [ SNew(SCheckBox) .IsChecked(this, &STableViewTesting::IsFixedItemOffsetChecked) .OnCheckStateChanged(this, &STableViewTesting::HandleFixedItemOffsetCheckStateChanged) ] +SHorizontalBox::Slot().AutoWidth() [ SNew(SHorizontalBox) .IsEnabled(this, &STableViewTesting::GetIsFixedItemOffsetEnabled) +SHorizontalBox::Slot().AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock).Text(LOCTEXT("FixedLineScrollOffsetLabel", "Fixed Item Scroll Offset: ")) ] +SHorizontalBox::Slot().AutoWidth() [ // We set how many data items we want in our test case. SNew(SNumericEntryBox<double>) .MinValue(0.) .MaxValue(0.5) .Value(this, &STableViewTesting::GetFixedItemOffsetValue) .OnValueChanged(this, &STableViewTesting::HandleFixedItemOffsetValueChanged) ] ] +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SSpacer) ] +SHorizontalBox::Slot().AutoWidth() [ SAssignNew(SelectionModeCombo, SComboBox< TSharedPtr<ESelectionMode::Type> >) .OptionsSource( &SelectionModes ) .OnSelectionChanged( this, &STableViewTesting::OnSelectionModeChanged ) .OnGenerateWidget( this, &STableViewTesting::GenerateSelectionModeMenuItem ) [ SNew(STextBlock) .Text( this, &STableViewTesting::GetSelectedModeText ) ] ] +SHorizontalBox::Slot().AutoWidth() [ SNew(SButton) .Text( LOCTEXT("RefreshButtonLabel", "Refresh!") ) .OnClicked( this, &STableViewTesting::RequestRefresh ) ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text( LOCTEXT("ExpansionTestingLabel", "Expansion: ") ) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .Text( LOCTEXT("RememberExpansionButton", "Remember") ) .OnClicked( this, &STableViewTesting::RememberExpansion ) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .Text( LOCTEXT("CollapseExpansionsButton", "Collapse All") ) .OnClicked( this, &STableViewTesting::CollapseAll ) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .Text( LOCTEXT("RestoreExpansionsButton", "Restore") ) .OnClicked( this, &STableViewTesting::RestoreExpansion ) ] ] +SVerticalBox::Slot() .FillHeight(1) [ SNew(SBox) .HeightOverride(800.0f) [ SNew(SSplitter) .Orientation(Orient_Vertical) + SSplitter::Slot() .Value(.6f) [ SNew( SSplitter ) + SSplitter::Slot() . Value(1) [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ ExternalScrollbar ] +SHorizontalBox::Slot() .FillWidth(1) [ // The list view being tested SAssignNew( ListBeingTested, SListView< TSharedPtr<FTestData> > ) .ExternalScrollbar( ExternalScrollbar ) // Tell the list view where to get its source data .ListItemsSource( &Items ) // When the list view needs to generate a widget for some data item, use this method .OnGenerateRow( this, &STableViewTesting::OnGenerateWidgetForList ) // What to put in the context menu .OnContextMenuOpening( this, &STableViewTesting::GetListContextMenu ) // Single, multi or no selection .SelectionMode( this, &STableViewTesting::GetSelectionMode ) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column("Name") [ SNew(SBorder) .Padding(5) [ SNew(STextBlock) .Text(LOCTEXT("TestNameColumn", "Name")) ] ] + SHeaderRow::Column("Number") .DefaultLabel(LOCTEXT("TestNumberColumn", "Number")) + SHeaderRow::Column("TextField") .DefaultLabel(LOCTEXT("TestTextFieldColumn", "Text Field")) + SHeaderRow::Column("TextBlock") .DefaultLabel(LOCTEXT("TestTextBlockColumn", "Text Block")) + SHeaderRow::Column("AddChild") .DefaultLabel(LOCTEXT("TestAddChildColumn", "Add Child")) ) ] ] ] + SSplitter::Slot() . Value(1) [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder")) [ // The tile view being tested SAssignNew( TileViewBeingTested, STileView< TSharedPtr<FTestData> > ) // Tile view items are this wide .ItemWidth(128) // Tile view items are this tall .ItemHeight(90) // Tell the tile view where to get its source data .ListItemsSource( &Items ) // When the list view needs to generate a widget for some data item, use this method .OnGenerateTile( this, &STableViewTesting::OnGenerateWidgetForTileView ) // What to put in the context menu .OnContextMenuOpening( this, &STableViewTesting::GetTileViewContextMenu ) // Single, multi or no selection .SelectionMode( this, &STableViewTesting::GetSelectionMode ) ] ] + SSplitter::Slot() . Value(1) [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder")) [ // The TreeView being tested; mostly identical to ListView except for OnGetChildren SAssignNew( TreeBeingTested, STreeView< TSharedPtr<FTestData> > ) .TreeItemsSource( &Items ) .OnGenerateRow( this, &STableViewTesting::OnGenerateWidgetForTree ) // Given some DataItem, this is how we find out if it has any children and what they are. .OnGetChildren( this, &STableViewTesting::OnGetChildrenForTree ) // What to put in the context menu .OnContextMenuOpening( this, &STableViewTesting::GetTreeContextMenu ) // Single, multi or no selection .SelectionMode( this, &STableViewTesting::GetSelectionMode ) .WheelScrollMultiplier(60.f) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column("Name") .DefaultLabel(LOCTEXT("TestNameColumn","Name")) + SHeaderRow::Column("Number") .DefaultLabel(LOCTEXT("TestNumberColumn", "Number")) + SHeaderRow::Column("TextField") .DefaultLabel(LOCTEXT("TestTextFieldColumn", "Text Field")) + SHeaderRow::Column("TextBlock") .DefaultLabel(LOCTEXT("TestTextBlockColumn", "Text Block")) + SHeaderRow::Column("AddChild") .DefaultLabel(LOCTEXT("TestAddChildColumn", "Add Child")) ) ] ] ] + SSplitter::Slot() .Value(.15f) [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder")) [ // The horizontally-oriented list view being tested SAssignNew(HorizontalListBeingTested, SListView< TSharedPtr<FTestData> > ) // This is a horizontally scrolling list view .Orientation(Orient_Horizontal) // List view items are this tall //.ItemHeight(24) // Tell the list view where to get its source data .ListItemsSource( &Items ) // When the list view needs to generate a widget for some data item, use this method .OnGenerateRow( this, &STableViewTesting::OnGenerateWidgetForHorizontalList ) // What to put in the context menu .OnContextMenuOpening( this, &STableViewTesting::GetListContextMenu ) // Single, multi or no selection .SelectionMode( this, &STableViewTesting::GetSelectionMode ) ] ] + SSplitter::Slot() .Value(.25f) [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder")) [ // The horizontally-oriented tile view being tested SAssignNew( HorizontalTileViewBeingTested, STileView< TSharedPtr<FTestData> > ) // This is a horizontally scrolling tile view .Orientation(Orient_Horizontal) // Tile view items are this wide .ItemWidth(128) // Tile view items are this tall .ItemHeight(90) // Tell the tile view where to get its source data .ListItemsSource( &Items ) // When the list view needs to generate a widget for some data item, use this method .OnGenerateTile( this, &STableViewTesting::OnGenerateWidgetForTileView ) // What to put in the context menu .OnContextMenuOpening( this, &STableViewTesting::GetTileViewContextMenu ) // Single, multi or no selection .SelectionMode( this, &STableViewTesting::GetSelectionMode ) ] ] ] ] ]
1155 Вызывает SelectionModes.Add( MakeShareable( new ESelectionMode::Type(ESelectionMode::None) ) )
1156 Вызывает SelectionModes.Add( MakeShareable( new ESelectionMode::Type(ESelectionMode::Single) ) )
1157 Вызывает SelectionModes.Add( MakeShareable( new ESelectionMode::Type(ESelectionMode::SingleToggle) ) )
1158 Вызывает SelectionModes.Add( MakeShareable( new ESelectionMode::Type(ESelectionMode::Multi) ) )
1159 Записывает в CurSelectionMode значение SelectionModes.Last()
1160 Вызывает SelectionModeCombo->SetSelectedItem(CurSelectionMode)
1164 Вызывает Rebuild_OnClicked()
```

<a id="sym-1166590"></a>

## STableViewTesting::STableViewTesting

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1168 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION STableViewTesting::STableViewTesting()
```

AST · строки 1168–1172

```
1169 Инициализирует — : TotalItems( 5000 ) , ScrollToIndex( 0 )
1171 Пустое тело функции.
```

<a id="sym-1166591"></a>

## STableViewTesting::OnDragDetected_Handler

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1176 · function

```
FReply STableViewTesting::OnDragDetected_Handler(const FGeometry &,const FPointerEvent &,TWeakPtr<FTestData> TestData)
```

AST · строки 1176–1179

```
1178 Возвращает FReply::Handled().BeginDragDrop(FTableViewDragDrop::New(TestData.Pin().ToSharedRef()))
```

<a id="sym-1166592"></a>

## STableViewTesting::OnCanAcceptDrop_Handler

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1182 · function

```
TOptional<EItemDropZone> STableViewTesting::OnCanAcceptDrop_Handler(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FTestData> TargetItem)
```

AST · строки 1182–1193

```
1184 Объявляет — TSharedPtr<FTableViewDragDrop> DragDropOperation = DragDropEvent.GetOperationAs<FTableViewDragDrop>();
1185 Если (DragDropOperation.IsValid())
1187   Возвращает DropZone
1189 Иначе
1191   Возвращает TOptional<EItemDropZone>()
```

<a id="sym-1166593"></a>

## STableViewTesting::OnAcceptDrop_Handler

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1196 · function

```
FReply STableViewTesting::OnAcceptDrop_Handler(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FTestData> TargetItem)
```

AST · строки 1196–1216

```
1198 Объявляет — TSharedPtr<FTableViewDragDrop> DragDropOperation = DragDropEvent.GetOperationAs<FTableViewDragDrop>();
1199 Если (DragDropOperation.IsValid())
1201   Объявляет — const TSharedRef<FTestData>& ItemBeingDragged = DragDropOperation->GetDraggedItem();
1202   Вызывает FTestData::RemoveRecursive(Items, ItemBeingDragged)
1203   Вызывает FTestData::InsertRecursive(Items, ItemBeingDragged, TargetItem.ToSharedRef(), DropZone)
1204   Вызывает ListBeingTested->RequestListRefresh()
1205   Вызывает HorizontalListBeingTested->RequestListRefresh()
1206   Вызывает TreeBeingTested->RequestTreeRefresh()
1207   Вызывает TileViewBeingTested->RequestListRefresh()
1208   Вызывает HorizontalTileViewBeingTested->RequestListRefresh()
1210   Возвращает FReply::Handled()
1212 Иначе
1214   Возвращает FReply::Unhandled()
```

<a id="sym-1166594"></a>

## STableViewTesting::GetListContextMenu

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1218 · function

```
TSharedPtr<SWidget> STableViewTesting::GetListContextMenu()
```

AST · строки 1218–1238

```
1220 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("Menu.Background")) .Padding( FMargin(5) ) [ SNew(STextBlock) .Text( LOCTEXT("ListContextMenuLabel", "List Context Menu" ) ) ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(STestMenu) ]
```

<a id="sym-1166595"></a>

## STableViewTesting::GetTileViewContextMenu

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1240 · function

```
TSharedPtr<SWidget> STableViewTesting::GetTileViewContextMenu()
```

AST · строки 1240–1260

```
1242 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("Menu.Background")) .Padding( FMargin(5) ) [ SNew(STextBlock) .Text( LOCTEXT("TileViewContextMenuLabel", "Tile view Context Menu" ) ) ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(STestMenu) ]
```

<a id="sym-1166596"></a>

## STableViewTesting::GetTreeContextMenu

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1262 · function

```
TSharedPtr<SWidget> STableViewTesting::GetTreeContextMenu()
```

AST · строки 1262–1281

```
1264 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("Menu.Background")) .Padding( FMargin(5) ) [ SNew(STextBlock) .Text( LOCTEXT("TreeContextMenuLabel", "Tree Context Menu" ) ) ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(STestMenu) ]
```

<a id="sym-1166597"></a>

## STableViewTesting::RememberExpansion

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1283 · function

```
FReply STableViewTesting::RememberExpansion()
```

AST · строки 1283–1288

```
1285 Вызывает StoredExpandedItems.Empty()
1286 Вызывает TreeBeingTested->GetExpandedItems(StoredExpandedItems)
1287 Возвращает FReply::Handled()
```

<a id="sym-1166598"></a>

## STableViewTesting::CollapseAll

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1291 · function

```
FReply STableViewTesting::CollapseAll()
```

AST · строки 1291–1296

```
1293 Вызывает TreeBeingTested->ClearExpandedItems()
1294 Вызывает TreeBeingTested->RequestTreeRefresh()
1295 Возвращает FReply::Handled()
```

<a id="sym-1166599"></a>

## STableViewTesting::RestoreExpansion

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1298 · function

```
FReply STableViewTesting::RestoreExpansion()
```

AST · строки 1298–1306

```
1300 Перебор — for ( const TSharedPtr<FTestData>& Item : StoredExpandedItems )
1302   Вызывает TreeBeingTested->SetItemExpansion( Item, true )
1304 Вызывает TreeBeingTested->RequestTreeRefresh()
1305 Возвращает FReply::Handled()
```

<a id="sym-1166600"></a>

## STableViewTesting::GetNumGeneratedChildren

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1311 · function

```
FText STableViewTesting::GetNumGeneratedChildren() const
```

AST · строки 1311–1323

```
1313 Если (TreeBeingTested.IsValid())
1315   Объявляет — FFormatNamedArguments Args;
1316   Вызывает Args.Add( TEXT("NumberOfWidgets"), ListBeingTested->GetNumGeneratedChildren() )
1317   Возвращает FText::Format( LOCTEXT("NumberOfWidgetsLabel", "Number of widgets in list: {NumberOfWidgets}"), Args )
1319 Иначе
1321   Возвращает FText::GetEmpty()
```

<a id="sym-1166601"></a>

## STableViewTesting::NumItems_OnValueChanged

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1326 · function

```
void STableViewTesting::NumItems_OnValueChanged(int32 InNewValue)
```

Выполняет присваивание TotalItems из InNewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1326–1329

```
1328 Записывает в TotalItems значение InNewValue
```

<a id="sym-1166602"></a>

## STableViewTesting::GetScrollToIndex

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1331 · function

```
TOptional<int32> STableViewTesting::GetScrollToIndex() const
```

AST · строки 1331–1334

```
1333 Возвращает ScrollToIndex
```

<a id="sym-1166603"></a>

## STableViewTesting::ScrollToIndex_OnValueChanged

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1336 · function

```
void STableViewTesting::ScrollToIndex_OnValueChanged(int32 NewScrollToIndex)
```

Выполняет присваивание ScrollToIndex из NewScrollToIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1336–1339

```
1338 Записывает в ScrollToIndex значение NewScrollToIndex
```

<a id="sym-1166604"></a>

## STableViewTesting::ScrollToIndex_OnClicked

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1341 · function

```
FReply STableViewTesting::ScrollToIndex_OnClicked()
```

AST · строки 1341–1362

```
1343 Если (Items.IsValidIndex(ScrollToIndex))
1345   Вызывает ListBeingTested->RequestScrollIntoView(Items[ScrollToIndex])
1346   Вызывает ListBeingTested->SetSelection(Items[ScrollToIndex])
1348   Вызывает HorizontalListBeingTested->RequestScrollIntoView(Items[ScrollToIndex])
1349   Вызывает HorizontalListBeingTested->SetSelection(Items[ScrollToIndex])
1351   Вызывает TreeBeingTested->RequestScrollIntoView( Items[ ScrollToIndex ] )
1352   Вызывает TreeBeingTested->SetSelection( Items[ ScrollToIndex ] )
1354   Вызывает TileViewBeingTested->RequestScrollIntoView( Items[ ScrollToIndex ] )
1355   Вызывает TileViewBeingTested->SetSelection( Items[ ScrollToIndex ] )
1357   Вызывает HorizontalTileViewBeingTested->RequestScrollIntoView(Items[ScrollToIndex])
1358   Вызывает HorizontalTileViewBeingTested->SetSelection(Items[ScrollToIndex])
1361 Возвращает FReply::Handled()
```

<a id="sym-1166605"></a>

## STableViewTesting::RequestRefresh

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1365 · function

```
FReply STableViewTesting::RequestRefresh()
```

AST · строки 1365–1374

```
1367 Вызывает ListBeingTested->RequestListRefresh()
1368 Вызывает HorizontalListBeingTested->RequestListRefresh()
1369 Вызывает TileViewBeingTested->RequestListRefresh()
1370 Вызывает HorizontalTileViewBeingTested->RequestListRefresh()
1371 Вызывает TreeBeingTested->RequestTreeRefresh()
1373 Возвращает FReply::Handled()
```

<a id="sym-1166606"></a>

## STableViewTesting::Rebuild_OnClicked

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1377 · function

```
FReply STableViewTesting::Rebuild_OnClicked()
```

AST · строки 1377–1392

```
1379 Если ( Items.Num() != TotalItems )
1381   Вызывает Items.Empty()
1382   Цикл — for( int32 ItemIndex = 0; ItemIndex < TotalItems; ++ItemIndex )
1384     Объявляет — TSharedRef<FTestData> NewItem = FTestData::Make( FText::Format( LOCTEXT( "TestWidget", "Text Wgt {0}"), FText::AsNumber( ItemIndex ) ) );
1385     Вызывает Items.Add( NewItem )
1386     Вызывает FTestData::GenerateChildren( NewItem, 20, 0 )
1389   Вызывает RequestRefresh()
1391 Возвращает FReply::Handled()
```

<a id="sym-1166607"></a>

## STableViewTesting::GetNumTotalItems

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1395 · function

```
TOptional<int32> STableViewTesting::GetNumTotalItems() const
```

AST · строки 1395–1398

```
1397 Возвращает TotalItems
```

<a id="sym-1166608"></a>

## STableViewTesting::OnGenerateWidgetForList

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1401 · function

```
TSharedRef<ITableRow> STableViewTesting::OnGenerateWidgetForList(TSharedPtr<FTestData> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1401–1416

```
1403 Возвращает SNew( SItemEditor, OwnerTable ) // Triggered when a user is attempting to drag, so initiate a DragDropOperation. .OnDragDetected(this, &STableViewTesting::OnDragDetected_Handler, TWeakPtr<FTestData>(InItem)) // Given a hovered drop zone (above, onto, or below) respond with a zone where we would actually drop the item. // Respond with an un-set TOptional<EItemDropZone> if we cannot drop here at all. .OnCanAcceptDrop(this, &STableViewTesting::OnCanAcceptDrop_Handler) // Actually perform the drop into the given drop zone. .OnAcceptDrop(this, &STableViewTesting::OnAcceptDrop_Handler) .ItemToEdit( InItem )
```

<a id="sym-1166609"></a>

## STableViewTesting::OnGenerateWidgetForHorizontalList

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1419 · function

```
TSharedRef<ITableRow> STableViewTesting::OnGenerateWidgetForHorizontalList(TSharedPtr<FTestData> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1419–1427

```
1421 Возвращает SNew(SHorizontalListItemEditor, OwnerTable) .OnCanAcceptDrop(this, &STableViewTesting::OnCanAcceptDrop_Handler) .OnAcceptDrop(this, &STableViewTesting::OnAcceptDrop_Handler) .OnDragDetected(this, &STableViewTesting::OnDragDetected_Handler, TWeakPtr<FTestData>(InItem)) .ItemToEdit(InItem)
```

<a id="sym-1166610"></a>

## STableViewTesting::OnGenerateWidgetForTileView

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1432 · function

```
TSharedRef<ITableRow> STableViewTesting::OnGenerateWidgetForTileView(TSharedPtr<FTestData> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1432–1440

```
1434 Возвращает SNew( STileItemEditor, OwnerTable ) .OnCanAcceptDrop(this, &STableViewTesting::OnCanAcceptDrop_Handler) .OnAcceptDrop(this, &STableViewTesting::OnAcceptDrop_Handler) .OnDragDetected(this, &STableViewTesting::OnDragDetected_Handler, TWeakPtr<FTestData>(InItem)) .ItemToEdit( InItem )
```

<a id="sym-1166611"></a>

## STableViewTesting::OnGenerateWidgetForTree

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1446 · function

```
TSharedRef<ITableRow> STableViewTesting::OnGenerateWidgetForTree(TSharedPtr<FTestData> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1446–1454

```
1448 Возвращает SNew( SItemEditor, OwnerTable ) .OnCanAcceptDrop( this, &STableViewTesting::OnCanAcceptDrop_Handler ) .OnAcceptDrop( this, &STableViewTesting::OnAcceptDrop_Handler ) .OnDragDetected(this, &STableViewTesting::OnDragDetected_Handler, TWeakPtr<FTestData>(InItem)) .ItemToEdit( InItem )
```

<a id="sym-1166612"></a>

## STableViewTesting::OnGetChildrenForTree

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1457 · function

```
void STableViewTesting::OnGetChildrenForTree(TSharedPtr<FTestData> InItem,TArray<TSharedPtr<FTestData>> & OutChildren)
```

Передаёт управление InItem->GetChildren с аргументами  OutChildren . Сам вызов записан как отдельная инструкция.

AST · строки 1457–1460

```
1459 Вызывает InItem->GetChildren( OutChildren )
```

<a id="sym-1166613"></a>

## STableViewTesting::GetSelectedModeText

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1462 · function

```
FText STableViewTesting::GetSelectedModeText() const
```

AST · строки 1462–1468

```
1464 Объявляет — ESelectionModePtr Mode = SelectionModeCombo->GetSelectedItem();
1465 Возвращает (Mode.IsValid()) ? GetSelectedModeText(Mode) : FText::GetEmpty()
```

<a id="sym-1166614"></a>

## STableViewTesting::IsScrollAnimChecked

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1470 · function

```
ECheckBoxState STableViewTesting::IsScrollAnimChecked() const
```

Выбирает возвращаемое выражение по условию bIsScrollAnimEnabled. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 1470–1473

```
1472 Возвращает bIsScrollAnimEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1166615"></a>

## STableViewTesting::HandleScrollAnimCheckStateChanged

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1475 · function

```
void STableViewTesting::HandleScrollAnimCheckStateChanged(ECheckBoxState NewState)
```

AST · строки 1475–1484

```
1477 Записывает в bIsScrollAnimEnabled значение NewState == ECheckBoxState::Checked
1479 Вызывает ListBeingTested->SetIsScrollAnimationEnabled(bIsScrollAnimEnabled)
1480 Вызывает HorizontalListBeingTested->SetIsScrollAnimationEnabled(bIsScrollAnimEnabled)
1481 Вызывает TileViewBeingTested->SetIsScrollAnimationEnabled(bIsScrollAnimEnabled)
1482 Вызывает HorizontalTileViewBeingTested->SetIsScrollAnimationEnabled(bIsScrollAnimEnabled)
1483 Вызывает TreeBeingTested->SetIsScrollAnimationEnabled(bIsScrollAnimEnabled)
```

<a id="sym-1166616"></a>

## STableViewTesting::IsFixedItemOffsetChecked

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1486 · function

```
ECheckBoxState STableViewTesting::IsFixedItemOffsetChecked() const
```

Выбирает возвращаемое выражение по условию bIsFixedLineScrollOffsetEnabled. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 1486–1489

```
1488 Возвращает bIsFixedLineScrollOffsetEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1166617"></a>

## STableViewTesting::HandleFixedItemOffsetCheckStateChanged

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1491 · function

```
void STableViewTesting::HandleFixedItemOffsetCheckStateChanged(ECheckBoxState NewState)
```

AST · строки 1491–1495

```
1493 Записывает в bIsFixedLineScrollOffsetEnabled значение NewState == ECheckBoxState::Checked
1494 Вызывает UpdateFixedItemOffset()
```

<a id="sym-1166618"></a>

## STableViewTesting::GetIsFixedItemOffsetEnabled

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1497 · function

```
bool STableViewTesting::GetIsFixedItemOffsetEnabled() const
```

AST · строки 1497–1500

```
1499 Возвращает bIsFixedLineScrollOffsetEnabled
```

<a id="sym-1166619"></a>

## STableViewTesting::GetFixedItemOffsetValue

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1502 · function

```
TOptional<double> STableViewTesting::GetFixedItemOffsetValue() const
```

AST · строки 1502–1505

```
1504 Возвращает FixedLineScrollOffset
```

<a id="sym-1166620"></a>

## STableViewTesting::HandleFixedItemOffsetValueChanged

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1507 · function

```
void STableViewTesting::HandleFixedItemOffsetValueChanged(double NewValue)
```

AST · строки 1507–1511

```
1509 Записывает в FixedLineScrollOffset значение NewValue
1510 Вызывает UpdateFixedItemOffset()
```

<a id="sym-1166621"></a>

## STableViewTesting::UpdateFixedItemOffset

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1513 · function

```
void STableViewTesting::UpdateFixedItemOffset()
```

AST · строки 1513–1522

```
1515 Объявляет — TOptional<double> FixedOffset = bIsFixedLineScrollOffsetEnabled ? FixedLineScrollOffset : TOptional<double>();
1517 Вызывает ListBeingTested->SetFixedLineScrollOffset(FixedOffset)
1518 Вызывает HorizontalListBeingTested->SetFixedLineScrollOffset(FixedOffset)
1519 Вызывает TileViewBeingTested->SetFixedLineScrollOffset(FixedOffset)
1520 Вызывает HorizontalTileViewBeingTested->SetFixedLineScrollOffset(FixedOffset)
1521 Вызывает TreeBeingTested->SetFixedLineScrollOffset(FixedOffset)
```

<a id="sym-1166622"></a>

## STableViewTesting::OnSelectionModeChanged

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1524 · function

```
void STableViewTesting::OnSelectionModeChanged(ESelectionModePtr InMode,ESelectInfo::Type)
```

AST · строки 1524–1530

```
1526 Если (InMode.IsValid())
1528   Записывает в CurSelectionMode значение InMode
```

<a id="sym-1166623"></a>

## STableViewTesting::GetSelectedModeText

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1532 · function

```
FText STableViewTesting::GetSelectedModeText(ESelectionModePtr InMode) const
```

AST · строки 1532–1556

```
1534 Объявляет — FText EnumText;
1536 Выбор ветви — switch( *InMode )
1538   Ветка default
1539   Ветка ESelectionMode::None
1540     Записывает в EnumText значение LOCTEXT("ESelectionMode::None", "None")
1541     Выходит из ближайшего цикла или switch — break;
1543   Ветка ESelectionMode::Single
1544     Записывает в EnumText значение LOCTEXT("ESelectionMode::Single", "Single")
1545     Выходит из ближайшего цикла или switch — break;
1547   Ветка ESelectionMode::SingleToggle
1548     Записывает в EnumText значение LOCTEXT("ESelectionMode::SingleToggle", "SingleToggle")
1549     Выходит из ближайшего цикла или switch — break;
1551   Ветка ESelectionMode::Multi
1552     Записывает в EnumText значение LOCTEXT("ESelectionMode::Multi", "Multi")
1553     Выходит из ближайшего цикла или switch — break;
1555 Возвращает EnumText
```

<a id="sym-1166624"></a>

## STableViewTesting::GenerateSelectionModeMenuItem

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1558 · function

```
TSharedRef<SWidget> STableViewTesting::GenerateSelectionModeMenuItem(ESelectionModePtr InMode)
```

AST · строки 1558–1562

```
1560 Возвращает SNew(STextBlock) .Text( GetSelectedModeText(InMode) )
```

<a id="sym-1166625"></a>

## STableViewTesting::GetSelectionMode

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1564 · function

```
ESelectionMode::Type STableViewTesting::GetSelectionMode() const
```

AST · строки 1564–1567

```
1566 Возвращает *CurSelectionMode
```

<a id="sym-1166626"></a>

## STableViewTesting::GetSelected

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1569 · function

```
ESelectionModePtr STableViewTesting::GetSelected() const
```

AST · строки 1569–1572

```
1571 Возвращает CurSelectionMode
```

<a id="sym-1166627"></a>

## MakeTableViewTesting

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.cpp, строка 1605 · function

```
TSharedRef<SWidget> MakeTableViewTesting()
```

AST · строки 1605–1613

```
1607 Объявляет — extern TOptional<FSlateRenderTransform> GetTestRenderTransform();
1608 Объявляет — extern FVector2D GetTestRenderTransformPivot();
1609 Возвращает SNew(STableViewTesting) .RenderTransform_Static(&GetTestRenderTransform) .RenderTransformPivot_Static(&GetTestRenderTransformPivot)
```

<a id="sym-1166628"></a>

## MakeTableViewTesting

Source/Runtime/AppFramework/Private/Framework/Testing/STableViewTesting.h, строка 10 · prototype

```
TSharedRef<SWidget> MakeTableViewTesting()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166627)

<a id="sym-1166629"></a>

## SUserWidgetExampleImpl::Construct

Source/Runtime/AppFramework/Private/Framework/Testing/SUserWidgetTest.cpp, строка 13 · function

```
void SUserWidgetExampleImpl::Construct(const FArguments & InArgs)
```

AST · строки 13–20

```
15 Вызывает SUserWidget::Construct( SUserWidget::FArguments() [ SNew(STextBlock) .Text( FText::Format( NSLOCTEXT("SlateTestSuite","UserWidgetExampleTitle"," Implemented in the .cpp : {0}"), InArgs._Title ) ) ])
```

<a id="sym-1166630"></a>

## SUserWidgetExampleImpl::DoStuff

Source/Runtime/AppFramework/Private/Framework/Testing/SUserWidgetTest.cpp, строка 22 · function

```
void SUserWidgetExampleImpl::DoStuff()
```

AST · строки 22–25

```
23 Пустое тело функции.
```

<a id="sym-1166631"></a>

## SUserWidgetExample::New

Source/Runtime/AppFramework/Private/Framework/Testing/SUserWidgetTest.cpp, строка 29 · function

```
TSharedRef<SUserWidgetExample> SUserWidgetExample::New()
```

AST · строки 29–32

```
31 Возвращает MakeShareable(new SUserWidgetExampleImpl())
```

<a id="sym-1166632"></a>

## SUserWidgetExample::SLATE_USER_ARGS

Source/Runtime/AppFramework/Private/Framework/Testing/SUserWidgetTest.h, строка 17 · function

```
SUserWidgetExample::SLATE_USER_ARGS(SUserWidgetExample)
```

AST · строки 17–19

```
18 Инициализирует — : _Title()
19 Пустое тело функции.
```

<a id="sym-1166633"></a>

## SUserWidgetExample::SLATE_ARGUMENT

Source/Runtime/AppFramework/Private/Framework/Testing/SUserWidgetTest.h, строка 20 · prototype

```
SUserWidgetExample::SLATE_ARGUMENT(FText,Title)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1166634"></a>

## SUserWidgetExample::DoStuff

Source/Runtime/AppFramework/Private/Framework/Testing/SUserWidgetTest.h, строка 25 · prototype

```
void SUserWidgetExample::DoStuff()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1166635"></a>

## SWidgetGallery::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Private/Framework/Testing/SWidgetGallery.cpp, строка 78 · function

```
SWidgetGallery::SLATE_BEGIN_ARGS(SWidgetGallery)
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-1166636"></a>

## SWidgetGallery::Construct

Source/Runtime/AppFramework/Private/Framework/Testing/SWidgetGallery.cpp, строка 88 · function

```
void SWidgetGallery::Construct(const FArguments & InArgs)
```

AST · строки 88–995

```
90 Записывает в PopupMethod значение EPopupMethod::CreateNewWindow
94 Записывает в IsActiveTabVisibility значение EVisibility::Visible
95 Вызывает FGlobalTabmanager::Get()->OnActiveTabChanged_Subscribe(FOnActiveTabChanged::FDelegate::CreateSP(this, &SWidgetGallery::HandleTabmanagerActiveTabChanged))
100 Записывает в TextComboBoxSelectedItem значение MakeShareable(new FString("Option i"))
101 Вызывает TextComboBoxOptions.Add(TextComboBoxSelectedItem)
102 Вызывает TextComboBoxOptions.Add(MakeShareable(new FString("Option ii")))
103 Вызывает TextComboBoxOptions.Add(MakeShareable(new FString("Option iii")))
105 Записывает в ProgressCurve значение FCurveSequence(0.0f,15.0f)
106 Вызывает ProgressCurve.Play(this->AsShared())
109 Объявляет — TSharedPtr<SMenuAnchor> StacklessAnchor1, StacklessAnchor2;
111 Операция — ChildSlot [ SNew(SBorder) .BorderImage( FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder") ) [ SNew(SScrollBox) + SScrollBox::Slot() .Padding(5.0f) [ SNew(SGridPanel) .FillColumn(0, 0.5f) .FillColumn(1, 0.5f) // SBorder + SGridPanel::Slot(0, 0) [ SNew(STextBlock) .Text(LOCTEXT("SBorderLabel", "SBorder")) ] + SGridPanel::Slot(1, 0) .Padding(0.0f, 5.0f) [ SNew(SBorder) [ SNew(SSpacer) .Size(FVector2D(100.0f, 50.0f)) ] ] // SBreadcrumbTrailLabel + SGridPanel::Slot(0, 1) [ SNew(STextBlock) .Text(LOCTEXT("SBreadcrumbTrailLabel", "SBreadcrumbTrail")) ] + SGridPanel::Slot(1, 1) .Padding(0.0f, 5.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(BreadcrumbTrail, SBreadcrumbTrail<int32>) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("AddBreadCrumbLabel", "Add")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &SWidgetGallery::HandleBreadcrumbTrailAddButtonClicked) ] ] // SButton + SGridPanel::Slot(0, 2) [ SNew(STextBlock) .Text(LOCTEXT("SButtonLabel", "SButton")) ] + SGridPanel::Slot(1, 2) .HAlign(HAlign_Left) .Padding(0.0f, 5.0f) [ SNew(SButton) .Text(LOCTEXT("ButtonExampleLabel", "Button")) ] // SButton (no content) + SGridPanel::Slot(0, 3) [ SNew(STextBlock) .Text(LOCTEXT("SButtonExampleLabel", "SButton (no content)")) ] + SGridPanel::Slot(1, 3) .HAlign(HAlign_Left) .Padding(0.0f, 5.0f) [ SNew(SButton) ] // SCheckBox + SGridPanel::Slot(0, 4) [ SNew(STextBlock) .Text(LOCTEXT("SCheckBoxLabel", "SCheckBox")) ] + SGridPanel::Slot(1, 4) .HAlign(HAlign_Left) .Padding(0.0f, 5.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ CreateCheckBox(LOCTEXT("SCheckBoxItemLabel01", "Option 1"), &CheckBox1Choice) ] + SVerticalBox::Slot() .AutoHeight() [ CreateCheckBox(LOCTEXT("SCheckBoxItemLabel02", "Option 2"), &CheckBox2Choice) ] + SVerticalBox::Slot() .AutoHeight() [ CreateCheckBox(LOCTEXT("SCheckBoxItemLabel03", "Option 3"), &CheckBox3Choice) ] ] // SCheckBox (as radio button) + SGridPanel::Slot(0, 5) [ SNew(STextBlock) .Text(LOCTEXT("SRadioButtonLabel", "SCheckBox (as radio buttons)")) ] + SGridPanel::Slot(1, 5) .HAlign(HAlign_Left) .Padding(0.0f, 5.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ CreateRadioButton(LOCTEXT("SRadioButtonItemLabel01", "Option 1"), Radio0) ] + SVerticalBox::Slot() .AutoHeight() [ CreateRadioButton(LOCTEXT("SRadioButtonItemLabel02", "Option 2"), Radio1) ] + SVerticalBox::Slot() .AutoHeight() [ CreateRadioButton(LOCTEXT("SRadioButtonItemLabel03", "Option 3"), Radio2) ] ] // SCircularThrobber + SGridPanel::Slot(0, 6) [ SNew(STextBlock) .Text(LOCTEXT("SCircularThrobberLabel", "SCircularThrobber")) ] + SGridPanel::Slot(1, 6) .HAlign(HAlign_Left) .Padding(0.0f, 5.0f) [ SNew(SCircularThrobber) ] // SColorBlock + SGridPanel::Slot(0, 7) [ SNew(STextBlock) .Text(LOCTEXT("SColorBlockLabel", "SColorBlock")) ] + SGridPanel::Slot(1, 7) .Padding(0.0f, 5.0f) [ SNew(SColorBlock) .Color(FLinearColor(1.0f, 0.0f, 0.0f)) ] // SComboBox + SGridPanel::Slot(0, 8) [ SNew(STextBlock) .Text(LOCTEXT("SComboBoxLabel", "SComboBox")) ] + SGridPanel::Slot(1, 8) .HAlign(HAlign_Left) .Padding(0.0f, 5.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SCheckBox) .IsChecked(this, &SWidgetGallery::IsCreateNewWindowChecked) .OnCheckStateChanged( this, &SWidgetGallery::CreateNewWindowToggled ) [ SNew(STextBlock).Text(LOCTEXT("CreateNewWindowCheckbox", "Create new window for popups.")) ] ] + SVerticalBox::Slot() .AutoHeight() [ // selector combo box SAssignNew(SelectorComboBox, SComboBox<TSharedPtr<FString> >) .OptionsSource(&SelectorComboBoxOptions) .OnSelectionChanged(this, &SWidgetGallery::HandleSelectorComboBoxSelectionChanged) .OnGenerateWidget(this, &SWidgetGallery::HandleComboBoxGenerateWidget) [ SNew(STextBlock) .Text(this, &SWidgetGallery::HandleSelectorComboBoxText) ] ] + SVerticalBox::Slot() .AutoHeight() [ // second combo box SAssignNew(SecondComboBox, SComboBox<TSharedPtr<FString> >) .OptionsSource(&SecondComboBoxOptions) .OnSelectionChanged(this, &SWidgetGallery::HandleSecondComboBoxSelectionChanged) .OnGenerateWidget(this, &SWidgetGallery::HandleComboBoxGenerateWidget) [ SNew(STextBlock) .Text(this, &SWidgetGallery::HandleSecondComboBoxText) ] ] ] // SComboButton + SGridPanel::Slot(0, 9) [ SNew(STextBlock) .Text(LOCTEXT("SComboButtonLabel", "SComboButton")) ] + SGridPanel::Slot(1, 9) .HAlign(HAlign_Left) .Padding(0.0f, 5.0f) [ SNew(SFxWidget).IgnoreClipping(false) [ SNew(SComboButton) .ButtonContent() [ SNew(STextBlock) .Text(LOCTEXT("ComboButtonLabel", "Combo Button")) ] .MenuContent() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("ComboButtonItemLabel01", "Combo\n     Button\n  menu\n       content supports")) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(SButton) [ SNew(STextBlock) .Text(LOCTEXT("ComboButtonItemLabel02", "arbitrary")) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("ComboButtonItemLabel03", "widgets")) ] ] ] ] // SEditableText + SGridPanel::Slot(0, 10) [ SNew(STextBlock) .Text(LOCTEXT("SEditableTextLabel", "SEditableText")) ] + SGridPanel::Slot(1, 10) .HAlign(HAlign_Left) .Padding(0.0f, 5.0f) [ SNew(SEditableText) .HintText(LOCTEXT("SEditableTextHint", "This is editable text")) ] // SEditableTextBox + SGridPanel::Slot(0, 11) [ SNew(STextBlock) .Text(LOCTEXT("SEditableTextBoxLabel", "SEditableTextBox")) ] + SGridPanel::Slot(1, 11) .HAlign(HAlign_Left) .Padding(0.0f, 5.0f) [ SNew(SEditableTextBox) .HintText(LOCTEXT("SEditableTextBoxHint", "This is an editable text box")) ] // SMultiLineEditableText + SGridPanel::Slot(0, 12) [ SNew(STextBlock) .Text(LOCTEXT("SMultiLineEditableTextLabel", "SMultiLineEditableText")) ] + SGridPanel::Slot(1, 12) .HAlign(HAlign_Left) .Padding(0.0f, 5.0f) [ SNew(SMultiLineEditableText) .HintText(LOCTEXT("SMultiLineEditableTextHint", "This is multi-line editable text")) ] // SMultiLineEditableTextBox + SGridPanel::Slot(0, 13) [ SNew(STextBlock) .Text(LOCTEXT("SMultiLineEditableTextBoxLabel", "SMultiLineEditableTextBox")) ] + SGridPanel::Slot(1, 13) .HAlign(HAlign_Left) .Padding(0.0f, 5.0f) [ SNew(SMultiLineEditableTextBox) .HintText(LOCTEXT("SMultiLineEditableTextBoxHint", "This is a multi-line editable text box")) ] // SHeader + SGridPanel::Slot(0, 14) [ SNew(STextBlock) .Text(LOCTEXT("SHeaderLabel", "SHeader")) ] + SGridPanel::Slot(1, 14) .Padding(0.0f, 5.0f) [ SNew(SHeader) .Content() [ SNew(STextBlock) .Text(LOCTEXT("HeaderContentLabel", "Header Content")) ] ] // SHyperlink + SGridPanel::Slot(0, 15) [ SNew(STextBlock) .Text(LOCTEXT("SHyperlinkLabel", "SHyperlink")) ] + SGridPanel::Slot(1, 15) .HAlign(HAlign_Left) .Padding(0.0f, 5.0f) [ SNew(SHyperlink) .Text(LOCTEXT("SHyperlinkText", "Text to appear in the Hyperlink widget.")) ] // SImage + SGridPanel::Slot(0, 16) [ SNew(STextBlock) .Text(LOCTEXT("SImageLabel", "SImage")) ] + SGridPanel::Slot(1, 16) .Padding(0.0f, 5.0f) [ SNew(SImage) .Image(FTestStyle::Get().GetBrush(TEXT("NewLevelBlank"))) ] /* // SNumericEntryBox + SGridPanel::Slot(0, 17) [ SNew(STextBlock) .Text(LOCTEXT("SNumericEntryBoxLabel", "SNumericEntryBox")) ] + SGridPanel::Slot(1, 17) [ New(SNumericEntryBox<float>) ] */ // SProgressBar + SGridPanel::Slot(0, 18) [ SNew(STextBlock) .Text(LOCTEXT("SProgressBarLabel", "SProgressBar")) ] + SGridPanel::Slot(1, 18) .Padding(0.0f, 5.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SProgressBar) .Percent(this, &SWidgetGallery::HandleProgressBarPercent) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SProgressBar) ] ] /* // SRotatorInputBox + SGridPanel::Slot(0, 19) [ SNew(STextBlock) .Text(LOCTEXT("SRotatorInputBoxLabel", "SRotatorInputBox")) ] + SGridPanel::Slot(1, 19) .Padding(0.0f, 5.0f) [ SNew(SRotatorInputBox) .Roll(0.5f) .Pitch(0.0f) .Yaw(1.0f) ] */ // SSearchBox + SGridPanel::Slot(0, 20) [ SNew(STextBlock) .Text(LOCTEXT("SSearchBoxLabel", "SSearchBox")) ] + SGridPanel::Slot(1, 20) .Padding(0.0f, 5.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) [ SNew(SSearchBox) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SNew(SSearchBox) .DelayChangeNotificationsWhileTyping(true) .OnSearch(this, &SWidgetGallery::HandleSearchBoxSearch) ] ] // SSeparator + SGridPanel::Slot(0, 21) [ SNew(STextBlock) .Text(LOCTEXT("SSeparatorLabel", "SSeparator")) ] + SGridPanel::Slot(1, 21) .HAlign(HAlign_Left) .Padding(0.0f, 5.0f) [ SNew(SBox) .HeightOverride(100.0f) .WidthOverride(150.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(0.75f) [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] + SHorizontalBox::Slot() .HAlign(HAlign_Center) .FillWidth(0.25f) [ SNew(SSeparator) .Orientation(Orient_Vertical) ] ] ] // SSlider + SGridPanel::Slot(0, 22) [ SNew(STextBlock) .Text(LOCTEXT("SSliderLabel", "SSlider")) ] + SGridPanel::Slot(1, 22) .HAlign(HAlign_Left) .Padding(0.0f, 5.0f) [ SNew(SBox) .HeightOverride(100.0f) .WidthOverride(150.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(0.75f) [ SNew(SSlider) .Orientation(Orient_Horizontal) .Value(0.5f) ] + SHorizontalBox::Slot() .HAlign(HAlign_Center) .FillWidth(0.25f) [ SNew(SSlider) .Orientation(Orient_Vertical) .Value(0.5f) ] ] ] // SSlider (no indentation) + SGridPanel::Slot(0, 23) [ SNew(STextBlock) .Text(LOCTEXT("SSliderNoIndentLabel", "SSlider (no indentation)")) ] + SGridPanel::Slot(1, 23) .Padding(0.0f, 5.0f) [ SNew(SBox) .HeightOverride(100.0f) .WidthOverride(150.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(0.75f) [ SNew(SSlider) .IndentHandle(false) .Orientation(Orient_Horizontal) .Value(0.5f) ] + SHorizontalBox::Slot() .HAlign(HAlign_Center) .FillWidth(0.25f) [ SNew(SSlider) .IndentHandle(false) .Orientation(Orient_Vertical) .Value(0.5f) ] ] ] // SSpacer + SGridPanel::Slot(0, 24) [ SNew(STextBlock) .Text(LOCTEXT("SSpacerLabel", "SSpacer")) ] + SGridPanel::Slot(1, 24) .Padding(0.0f, 5.0f) [ SNew(SSpacer) .Size(FVector2D(100, 100)) ] // SSpinningImage + SGridPanel::Slot(0, 25) [ SNew(STextBlock) .Text(LOCTEXT("SSpinningImageLabel", "SSpinningImage")) ] + SGridPanel::Slot(1, 25) .HAlign(HAlign_Left) .Padding(0.0f, 5.0f) [ SNew(SSpinningImage) .Image(FTestStyle::Get().GetBrush("TestRotation16px")) ] // SSpinBox + SGridPanel::Slot(0, 26) [ SNew(STextBlock) .Text(LOCTEXT("SSpinBoxLabel", "SSpinBox")) ] + SGridPanel::Slot(1, 26) .HAlign(HAlign_Left) .Padding(0.0f, 5.0f) [ SNew(SSpinBox<float>) .MinValue(-1000.0f) .MaxValue(1000.0f) .MinSliderValue(TAttribute< TOptional<float> >(-500.0f)) .MaxSliderValue(TAttribute< TOptional<float> >(500.0f)) .Delta(0.5f) ] // STextBlock + SGridPanel::Slot(0, 27) [ SNew(STextBlock) .Text(LOCTEXT("STextBlockLabel", "STextBlock")) ] + SGridPanel::Slot(1, 27) .Padding(0.0f, 5.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("STextBlockLeftExampleLabel", "This is a left-justified text block")) .Justification(ETextJustify::Left) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("STextBlockCenterExampleLabel", "This is a center-justified text block")) .Justification(ETextJustify::Center) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("STextBlockRightExampleLabel", "This is a right-justified text block")) .Justification(ETextJustify::Right) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .TextStyle(FCoreStyle::Get(), "NormalUnderlinedText") .Text(LOCTEXT("STextBlockUnderlineLabel", "This is text is underlined using a line highlighter!")) ] ] // STextComboBox + SGridPanel::Slot(0, 28) [ SNew(STextBlock) .Text(LOCTEXT("STextComboBoxLabel", "STextComboBox")) ] + SGridPanel::Slot(1, 28) .Padding(0.0f, 5.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SAssignNew(TextComboBox, STextComboBox) .OptionsSource(&TextComboBoxOptions) .OnSelectionChanged(this, &SWidgetGallery::HandleTextComboBoxSelectionChanged) .OnGetTextLabelForItem(this, &SWidgetGallery::HandleTextComboBoxGetTextLabelForItem) .InitiallySelectedItem(TextComboBoxSelectedItem) ] // STextComboPopup + SGridPanel::Slot(0, 29) [ SNew(STextBlock) .Text(LOCTEXT("STextComboPopupLabel", "STextComboPopup")) ] + SGridPanel::Slot(1, 29) .Padding(0.0f, 5.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("ButtonTestLabel", "Test")) .OnClicked(this, &SWidgetGallery::HandleTextComboPopupClicked) ] // SThrobber + SGridPanel::Slot(0, 30) [ SNew(STextBlock) .Text(LOCTEXT("SThrobberLabel", "SThrobber")) ] + SGridPanel::Slot(1, 30) .Padding(0.0f, 5.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SThrobber) .Animate(SThrobber::Horizontal) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SThrobber) .Animate(SThrobber::Opacity) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SThrobber) .Animate(SThrobber::VerticalAndOpacity) .NumPieces(5) ] ] /* // SVectorInputBox + SGridPanel::Slot(0, 31) [ SNew(STextBlock) .Text(LOCTEXT("SVectorInputBoxLabel", "SVectorInputBox")) ] + SGridPanel::Slot(1, 31) .Padding(0.0f, 5.0f) [ SNew(SVectorInputBox) .X(-5) .Y(0) .Z(5) ] */ // SVolumeControl + SGridPanel::Slot(0, 32) [ SNew(STextBlock) .Text(LOCTEXT("SVolumeControlLabel", "SVolumeControl")) ] + SGridPanel::Slot(1, 32) .HAlign(HAlign_Left) .Padding(0.0f, 5.0f) [ SNew(SBox) .WidthOverride(150.0f) [ SNew(SVolumeControl) .Volume(0.6f) ] ] + SGridPanel::Slot(0, 33) [ SNew(STextBlock) .Text(LOCTEXT("SUserWidgetLabel", "SUserWidgetExample")) ] + SGridPanel::Slot(1, 33) .HAlign(HAlign_Left) .Padding(0.0f, 5.0f) [ SNew(SUserWidgetExample) .Title( LOCTEXT("SUserWidgetTest", "UserWidgetTest.cpp") ) ] // Menu anchors that don't use the menu stack
						+ SGridPanel::Slot(0, 34)
						[
							SNew(STextBlock)
							.Text(LOCTEXT("StacklessAnchorLabel", "SMenuAnchor with UseApplicationMenuStack=false"))
						]
						+ SGridPanel::Slot(1, 34)
						.HAlign(HAlign_Left)
						.Padding(0.0f, 5.0f)
						[
							SNew(SButton)
							.OnClicked(this, &SWidgetGallery::OnClickStacklessAnchor, StacklessAnchor1)
							[
								SAssignNew(StacklessAnchor1, SMenuAnchor)
								.Placement(MenuPlacement_BelowAnchor)
								.Method(EPopupMethod::UseCurrentWindow)
								.UseApplicationMenuStack(false)
								.OnGetMenuContent(this, &SWidgetGallery::MakeAnchorMenuContent, LOCTEXT("StacklessContentLabel1", "Stackless Content 1"))
								[
									SNew(STextBlock)
									.Text(LOCTEXT("ClickMeLabel", "Click Me!"))
								]
							]
						]

						// Menu anchors that don't use the menu stack + SGridPanel::Slot(0, 35) [ SNew(STextBlock) .Text(LOCTEXT("StacklessAnchorLabel", "SMenuAnchor with UseApplicationMenuStack=false")) ] + SGridPanel::Slot(1, 35) .HAlign(HAlign_Left) .Padding(0.0f, 5.0f) [ SNew(SButton) .OnClicked(this, &SWidgetGallery::OnClickStacklessAnchor, StacklessAnchor2) [ SAssignNew(StacklessAnchor2, SMenuAnchor) .Placement(MenuPlacement_BelowAnchor) .Method(EPopupMethod::CreateNewWindow) .UseApplicationMenuStack(false) .OnGetMenuContent(this, &SWidgetGallery::MakeAnchorMenuContent, LOCTEXT("StacklessContentLabel2", "Stackless Content 2")) [ SNew(STextBlock) .Text(LOCTEXT("ClickMeLabel", "Click Me!")) ] ] ] ] ] ]
965 Вызывает BreadcrumbTrail->PushCrumb(LOCTEXT("PlaceholderRootBreadcrumb", "RootCrumb"), 0)
966 Вызывает BreadcrumbTrail->PushCrumb(LOCTEXT("PlaceholderBreadcrumb", "SomeCrumb"), 549)
967 Вызывает BreadcrumbTrail->PushCrumb(LOCTEXT("PlaceholderBreadcrumb", "SomeCrumb"), 33)
972 Записывает в CheckBox1Choice значение false
973 Записывает в CheckBox2Choice значение true
974 Записывает в CheckBox3Choice значение false
980 Записывает в RadioChoice значение Radio0
985 Объявляет — TSharedPtr<FString> SelectedItem = MakeShareable(new FString( "Options List A"));
986 Вызывает SelectorComboBoxOptions.Add(SelectedItem )
987 Вызывает SelectorComboBoxOptions.Add(MakeShareable(new FString("Options List B")))
988 Записывает в SelectorComboBoxSelectedItem значение SelectedItem
990 Вызывает SelectorComboBox->RefreshOptions()
991 Вызывает SelectorComboBox->SetSelectedItem(SelectedItem)
993 Вызывает SwitchSecondComboToOptionSetA()
```

<a id="sym-1166637"></a>

## SWidgetGallery::CreateCheckBox

Source/Runtime/AppFramework/Private/Framework/Testing/SWidgetGallery.cpp, строка 1006 · function

```
TSharedRef<SWidget> SWidgetGallery::CreateCheckBox(const FText & CheckBoxText,bool * CheckBoxChoice)
```

AST · строки 1006–1015

```
1008 Возвращает SNew(SCheckBox) .IsChecked(this, &SWidgetGallery::HandleCheckBoxIsChecked, CheckBoxChoice) .OnCheckStateChanged(this, &SWidgetGallery::HandleCheckBoxCheckedStateChanged, CheckBoxChoice) [ SNew(STextBlock) .Text(CheckBoxText) ]
```

<a id="sym-1166638"></a>

## SWidgetGallery::CreateRadioButton

Source/Runtime/AppFramework/Private/Framework/Testing/SWidgetGallery.cpp, строка 1023 · function

```
TSharedRef<SWidget> SWidgetGallery::CreateRadioButton(const FText & RadioText,ERadioChoice RadioButtonChoice)
```

AST · строки 1023–1033

```
1025 Возвращает SNew(SCheckBox) .Style(FCoreStyle::Get(), "RadioButton") .IsChecked(this, &SWidgetGallery::HandleRadioButtonIsChecked, RadioButtonChoice) .OnCheckStateChanged(this, &SWidgetGallery::HandleRadioButtonCheckStateChanged, RadioButtonChoice) [ SNew(STextBlock) .Text(RadioText) ]
```

<a id="sym-1166639"></a>

## SWidgetGallery::SwitchSecondComboToOptionSetA

Source/Runtime/AppFramework/Private/Framework/Testing/SWidgetGallery.cpp, строка 1040 · function

```
void SWidgetGallery::SwitchSecondComboToOptionSetA()
```

AST · строки 1040–1051

```
1042 Вызывает SecondComboBoxOptions.Empty()
1044 Цикл — for (int32 ItemIndex=0; ItemIndex < 500; ++ItemIndex)
1046   Вызывает SecondComboBoxOptions.Add(MakeShareable(new FString(FString::Printf(TEXT("Item A %3d"), ItemIndex))))
1049 Вызывает SecondComboBox->RefreshOptions()
1050 Вызывает SecondComboBox->SetSelectedItem(SecondComboBoxOptions[0])
```

<a id="sym-1166640"></a>

## SWidgetGallery::SwitchSecondComboToOptionSetB

Source/Runtime/AppFramework/Private/Framework/Testing/SWidgetGallery.cpp, строка 1058 · function

```
void SWidgetGallery::SwitchSecondComboToOptionSetB()
```

AST · строки 1058–1078

```
1060 Вызывает SecondComboBoxOptions.Empty()
1061 Вызывает SecondComboBoxOptions.Add(MakeShareable(new FString("Item B One")))
1062 Вызывает SecondComboBoxOptions.Add(MakeShareable(new FString("Item B Two")))
1063 Вызывает SecondComboBoxOptions.Add(MakeShareable(new FString("Item B Three")))
1064 Вызывает SecondComboBoxOptions.Add(MakeShareable(new FString("Item B Four")))
1065 Вызывает SecondComboBoxOptions.Add(MakeShareable(new FString("Item B Five")))
1066 Вызывает SecondComboBoxOptions.Add(MakeShareable(new FString("Item B Six")))
1067 Вызывает SecondComboBoxOptions.Add(MakeShareable(new FString("Item B Seven")))
1068 Вызывает SecondComboBoxOptions.Add(MakeShareable(new FString("Item B Eight")))
1069 Вызывает SecondComboBoxOptions.Add(MakeShareable(new FString("Item B Nine")))
1070 Вызывает SecondComboBoxOptions.Add(MakeShareable(new FString("Item B Ten")))
1071 Вызывает SecondComboBoxOptions.Add(MakeShareable(new FString("Item B Eleven")))
1072 Вызывает SecondComboBoxOptions.Add(MakeShareable(new FString("Item B Twelve")))
1073 Вызывает SecondComboBoxOptions.Add(MakeShareable(new FString("Item B Thirteen")))
1074 Вызывает SecondComboBoxOptions.Add(MakeShareable(new FString("Item B Fourteen")))
1076 Вызывает SecondComboBox->RefreshOptions()
1077 Вызывает SecondComboBox->SetSelectedItem(SecondComboBoxOptions[0])
```

<a id="sym-1166641"></a>

## SWidgetGallery::IsCreateNewWindowChecked

Source/Runtime/AppFramework/Private/Framework/Testing/SWidgetGallery.cpp, строка 1084 · function

```
ECheckBoxState SWidgetGallery::IsCreateNewWindowChecked() const
```

AST · строки 1084–1087

```
1086 Возвращает this->PopupMethod == EPopupMethod::CreateNewWindow ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1166642"></a>

## SWidgetGallery::CreateNewWindowToggled

Source/Runtime/AppFramework/Private/Framework/Testing/SWidgetGallery.cpp, строка 1089 · function

```
void SWidgetGallery::CreateNewWindowToggled(ECheckBoxState NewState)
```

AST · строки 1089–1094

```
1091 Записывает в this->PopupMethod значение (PopupMethod == EPopupMethod::CreateNewWindow) ? EPopupMethod::UseCurrentWindow : EPopupMethod::CreateNewWindow
```

<a id="sym-1166643"></a>

## SWidgetGallery::HandleBreadcrumbTrailAddButtonClicked

Source/Runtime/AppFramework/Private/Framework/Testing/SWidgetGallery.cpp, строка 1098 · function

```
FReply SWidgetGallery::HandleBreadcrumbTrailAddButtonClicked()
```

AST · строки 1098–1103

```
1100 Вызывает BreadcrumbTrail->PushCrumb(LOCTEXT("PlaceholderBreadcrumb02", "SomeNewCrumb"), 0)
1102 Возвращает FReply::Handled()
```

<a id="sym-1166644"></a>

## SWidgetGallery::HandleCheckBoxCheckedStateChanged

Source/Runtime/AppFramework/Private/Framework/Testing/SWidgetGallery.cpp, строка 1106 · function

```
void SWidgetGallery::HandleCheckBoxCheckedStateChanged(ECheckBoxState NewState,bool * CheckBoxThatChanged)
```

AST · строки 1106–1109

```
1108 Записывает в *CheckBoxThatChanged значение (NewState == ECheckBoxState::Checked)
```

<a id="sym-1166645"></a>

## SWidgetGallery::HandleCheckBoxIsChecked

Source/Runtime/AppFramework/Private/Framework/Testing/SWidgetGallery.cpp, строка 1112 · function

```
ECheckBoxState SWidgetGallery::HandleCheckBoxIsChecked(bool * CheckBox) const
```

AST · строки 1112–1117

```
1114 Возвращает (*CheckBox) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1166646"></a>

## SWidgetGallery::HandleComboBoxGenerateWidget

Source/Runtime/AppFramework/Private/Framework/Testing/SWidgetGallery.cpp, строка 1120 · function

```
TSharedRef<SWidget> SWidgetGallery::HandleComboBoxGenerateWidget(TSharedPtr<FString> InItem)
```

AST · строки 1120–1124

```
1122 Возвращает SNew(STextBlock) .Text(FText::FromString(*InItem))
```

<a id="sym-1166647"></a>

## SWidgetGallery::HandleProgressBarPercent

Source/Runtime/AppFramework/Private/Framework/Testing/SWidgetGallery.cpp, строка 1127 · function

```
TOptional<float> SWidgetGallery::HandleProgressBarPercent() const
```

AST · строки 1127–1136

```
1130 Объявляет — const float Progress = ProgressCurve.GetLerp();
1131 Объявляет — const float MarqueeTimeFraction = 0.5f;
1133 Возвращает (Progress < MarqueeTimeFraction) ? TOptional<float>() : (Progress - MarqueeTimeFraction)/(MarqueeTimeFraction * 0.75f)
```

<a id="sym-1166648"></a>

## SWidgetGallery::HandleRadioButtonCheckStateChanged

Source/Runtime/AppFramework/Private/Framework/Testing/SWidgetGallery.cpp, строка 1139 · function

```
void SWidgetGallery::HandleRadioButtonCheckStateChanged(ECheckBoxState NewRadioState,ERadioChoice RadioThatChanged)
```

AST · строки 1139–1145

```
1141 Если (NewRadioState == ECheckBoxState::Checked)
1143   Записывает в RadioChoice значение RadioThatChanged
```

<a id="sym-1166649"></a>

## SWidgetGallery::HandleRadioButtonIsChecked

Source/Runtime/AppFramework/Private/Framework/Testing/SWidgetGallery.cpp, строка 1148 · function

```
ECheckBoxState SWidgetGallery::HandleRadioButtonIsChecked(ERadioChoice ButtonId) const
```

AST · строки 1148–1153

```
1150 Возвращает (RadioChoice == ButtonId) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1166650"></a>

## SWidgetGallery::HandleSearchBoxSearch

Source/Runtime/AppFramework/Private/Framework/Testing/SWidgetGallery.cpp, строка 1156 · function

```
void SWidgetGallery::HandleSearchBoxSearch(SSearchBox::SearchDirection Direction)
```

AST · строки 1156–1158

```
1157 Пустое тело функции.
```

<a id="sym-1166651"></a>

## SWidgetGallery::HandleSecondComboBoxSelectionChanged

Source/Runtime/AppFramework/Private/Framework/Testing/SWidgetGallery.cpp, строка 1161 · function

```
void SWidgetGallery::HandleSecondComboBoxSelectionChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

Выполняет присваивание ComboString из NewSelection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1161–1164

```
1163 Записывает в ComboString значение NewSelection
```

<a id="sym-1166652"></a>

## SWidgetGallery::HandleSecondComboBoxText

Source/Runtime/AppFramework/Private/Framework/Testing/SWidgetGallery.cpp, строка 1167 · function

```
FText SWidgetGallery::HandleSecondComboBoxText() const
```

AST · строки 1167–1170

```
1169 Возвращает ComboString.IsValid() ? FText::FromString(*ComboString) : FText::GetEmpty()
```

<a id="sym-1166653"></a>

## SWidgetGallery::HandleSelectorComboBoxSelectionChanged

Source/Runtime/AppFramework/Private/Framework/Testing/SWidgetGallery.cpp, строка 1173 · function

```
void SWidgetGallery::HandleSelectorComboBoxSelectionChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 1173–1185

```
1175 Если (SelectorComboBoxOptions[0] == NewSelection)
1177   Вызывает SwitchSecondComboToOptionSetA()
1179 Иначе
1181   Вызывает SwitchSecondComboToOptionSetB()
1184 Записывает в SelectorComboBoxSelectedItem значение NewSelection
```

<a id="sym-1166654"></a>

## SWidgetGallery::HandleSelectorComboBoxText

Source/Runtime/AppFramework/Private/Framework/Testing/SWidgetGallery.cpp, строка 1188 · function

```
FText SWidgetGallery::HandleSelectorComboBoxText() const
```

AST · строки 1188–1191

```
1190 Возвращает SelectorComboBoxSelectedItem.IsValid() ? FText::FromString(*SelectorComboBoxSelectedItem) : FText::GetEmpty()
```

<a id="sym-1166655"></a>

## SWidgetGallery::HandleTabmanagerActiveTabChanged

Source/Runtime/AppFramework/Private/Framework/Testing/SWidgetGallery.cpp, строка 1194 · function

```
void SWidgetGallery::HandleTabmanagerActiveTabChanged(TSharedPtr<SDockTab> PreviouslyActive,TSharedPtr<SDockTab> NewlyActivated)
```

AST · строки 1194–1199

```
1196 Записывает в IsActiveTabVisibility значение (NewlyActivated.IsValid() && NewlyActivated->GetContent() == SharedThis(this)) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1166656"></a>

## SWidgetGallery::HandleTextComboBoxGetTextLabelForItem

Source/Runtime/AppFramework/Private/Framework/Testing/SWidgetGallery.cpp, строка 1202 · function

```
FString SWidgetGallery::HandleTextComboBoxGetTextLabelForItem(TSharedPtr<FString> StringItem)
```

AST · строки 1202–1205

```
1204 Возвращает FString::Printf(TEXT("> %s"), **StringItem)
```

<a id="sym-1166657"></a>

## SWidgetGallery::HandleTextComboBoxSelectionChanged

Source/Runtime/AppFramework/Private/Framework/Testing/SWidgetGallery.cpp, строка 1208 · function

```
void SWidgetGallery::HandleTextComboBoxSelectionChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 1208–1210

```
1209 Пустое тело функции.
```

<a id="sym-1166658"></a>

## SWidgetGallery::HandleTextComboPopupClicked

Source/Runtime/AppFramework/Private/Framework/Testing/SWidgetGallery.cpp, строка 1213 · function

```
FReply SWidgetGallery::HandleTextComboPopupClicked()
```

AST · строки 1213–1230

```
1215 Объявляет — TArray<FString> TextOptions;
1216 Вызывает TextOptions.Add(TEXT("Option 1"))
1217 Вызывает TextOptions.Add(TEXT("Option 2"))
1219 Вызывает FSlateApplication::Get().PushMenu( SharedThis(this), FWidgetPath(), SNew(STextComboPopup) .TextOptions(TextOptions) .OnTextChosen(this, &SWidgetGallery::HandleTextComboPopupTextChosen), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::TypeInPopup) )
1229 Возвращает FReply::Handled()
```

<a id="sym-1166659"></a>

## SWidgetGallery::HandleTextComboPopupTextChosen

Source/Runtime/AppFramework/Private/Framework/Testing/SWidgetGallery.cpp, строка 1233 · function

```
void SWidgetGallery::HandleTextComboPopupTextChosen(const FString & ChosenText)
```

AST · строки 1233–1236

```
1235 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1166660"></a>

## SWidgetGallery::OnQueryPopupMethod

Source/Runtime/AppFramework/Private/Framework/Testing/SWidgetGallery.cpp, строка 1238 · function

```
FPopupMethodReply SWidgetGallery::OnQueryPopupMethod() const
```

Возвращает результат FPopupMethodReply::UseMethod с аргументами PopupMethod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1238–1241

```
1240 Возвращает FPopupMethodReply::UseMethod(PopupMethod)
```

<a id="sym-1166661"></a>

## SWidgetGallery::MakeAnchorMenuContent

Source/Runtime/AppFramework/Private/Framework/Testing/SWidgetGallery.cpp, строка 1243 · function

```
TSharedRef<SWidget> SWidgetGallery::MakeAnchorMenuContent(FText ContentLabel) const
```

AST · строки 1243–1263

```
1245 Возвращает SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder")) .BorderBackgroundColor(FLinearColor(0.0f, 0.0f, 0.0f, 1.0f)) .Padding(2) [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder")) .BorderBackgroundColor(FLinearColor(0.5f, 0.5f, 0.5f, 1.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(50) [ SNew(STextBlock) .Text(ContentLabel) ] ] ]
```

<a id="sym-1166662"></a>

## SWidgetGallery::OnClickStacklessAnchor

Source/Runtime/AppFramework/Private/Framework/Testing/SWidgetGallery.cpp, строка 1265 · function

```
FReply SWidgetGallery::OnClickStacklessAnchor(TSharedPtr<SMenuAnchor> ClickedAnchor)
```

AST · строки 1265–1269

```
1267 Вызывает ClickedAnchor->SetIsOpen(!ClickedAnchor->IsOpen())
1268 Возвращает FReply::Handled()
```

<a id="sym-1166663"></a>

## MakeWidgetGallery

Source/Runtime/AppFramework/Private/Framework/Testing/SWidgetGallery.cpp, строка 1327 · function

```
TSharedRef<SWidget> MakeWidgetGallery()
```

AST · строки 1327–1335

```
1329 Объявляет — extern TOptional<FSlateRenderTransform> GetTestRenderTransform();
1330 Объявляет — extern FVector2D GetTestRenderTransformPivot();
1331 Возвращает SNew(SWidgetGallery) .RenderTransform_Static(&GetTestRenderTransform) .RenderTransformPivot_Static(&GetTestRenderTransformPivot)
```

<a id="sym-1166664"></a>

## MakeWidgetGallery

Source/Runtime/AppFramework/Private/Framework/Testing/SWidgetGallery.h, строка 11 · prototype

```
TSharedRef<SWidget> MakeWidgetGallery()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166663)

Комментарий исходника

```
@return a new Drag and Drop test widget
```

<a id="sym-1166665"></a>

## FTestStyle::ResetToDefault

Source/Runtime/AppFramework/Private/Framework/Testing/TestStyle.cpp, строка 21 · function

```
void FTestStyle::ResetToDefault()
```

AST · строки 21–24

```
23 Вызывает SetStyle( FTestStyle::Create() )
```

<a id="sym-1166666"></a>

## FTestStyle::SetStyle

Source/Runtime/AppFramework/Private/Framework/Testing/TestStyle.cpp, строка 26 · function

```
void FTestStyle::SetStyle(const TSharedRef<ISlateStyle> & NewStyle)
```

AST · строки 26–43

```
28 Если ( Instance.IsValid() )
30   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle( *Instance.Get() )
33 Записывает в Instance значение NewStyle
35 Если ( Instance.IsValid() )
37   Вызывает FSlateStyleRegistry::RegisterSlateStyle( *Instance.Get() )
39 Иначе
41   Вызывает ResetToDefault()
```

<a id="sym-1166667"></a>

## FTestStyle::Create

Source/Runtime/AppFramework/Private/Framework/Testing/TestStyle.cpp, строка 45 · function

```
TSharedRef<ISlateStyle> FTestStyle::Create()
```

AST · строки 45–403

```
47 Объявляет — TSharedRef< FSlateStyleSet > Style = MakeShareable( new FSlateStyleSet("TestStyle") );
48 Вызывает Style->SetContentRoot( FPaths::EngineContentDir() / TEXT("Slate") )
52 Объявляет — const FVector2D Icon5x16(5.0f, 16.0f);
53 Объявляет — const FVector2D Icon8x4(8.0f, 4.0f);
54 Объявляет — const FVector2D Icon8x8(8.0f, 8.0f);
55 Объявляет — const FVector2D Icon10x10(10.0f, 10.0f);
56 Объявляет — const FVector2D Icon12x12(12.0f, 12.0f);
57 Объявляет — const FVector2D Icon12x16(12.0f, 16.0f);
58 Объявляет — const FVector2D Icon14x14(14.0f, 14.0f);
59 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
60 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
61 Объявляет — const FVector2D Icon22x22(22.0f, 22.0f);
62 Объявляет — const FVector2D Icon24x24(24.0f, 24.0f);
63 Объявляет — const FVector2D Icon25x25(25.0f, 25.0f);
64 Объявляет — const FVector2D Icon32x32(32.0f, 32.0f);
65 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
66 Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
67 Объявляет — const FVector2D Icon36x24(36.0f, 24.0f);
68 Объявляет — const FVector2D Icon128x128(128.0f, 128.0f);
71 Объявляет — const FTextBlockStyle NormalText = FTextBlockStyle() .SetFont( DEFAULT_FONT("Regular", 9) ) .SetColorAndOpacity(FSlateColor::UseForeground()) .SetShadowOffset(FVector2D::ZeroVector) .SetShadowColorAndOpacity(FLinearColor::Black) .SetHighlightColor( FLinearColor( 0.02f, 0.3f, 0.0f ) ) .SetHighlightShape( BOX_BRUSH("Common/TextBlockHighlightShape", FMargin(3.f/8.f) ) );
79 Вызывает Style->Set( "TestRotation40px", new IMAGE_BRUSH( "Testing/TestRotation", Icon40x40 ) )
80 Вызывает Style->Set( "TestRotation20px", new IMAGE_BRUSH( "Testing/TestRotation", Icon20x20 ) )
81 Вызывает Style->Set( "TestRotation16px", new IMAGE_BRUSH( "Testing/TestRotation", Icon16x16 ) )
83 Вызывает Style->Set( "GammaReference", new IMAGE_BRUSH( "Testing/GammaReference", FVector2D(256,128) ) )
85 Вызывает Style->Set( "UEIcon", new IMAGE_BRUSH_SVG( "Starship/Common/unreal", FVector2D(50,50) ) )
87 Вызывает Style->Set( "NewLevelBlank", new IMAGE_BRUSH( "Testing/NewLevelBlank", FVector2D(256,256) ) )
89 Вызывает Style->Set("White", new BOX_BRUSH("Testing/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), FLinearColor::White))
90 Вызывает Style->Set("Gray", new BOX_BRUSH("Testing/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), FLinearColor::Gray))
91 Вызывает Style->Set("Black", new BOX_BRUSH("Testing/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), FLinearColor::Black))
95 Вызывает Style->Set( "MultiBoxTest.FirstCommandInfo", new IMAGE_BRUSH( "Testing/BrushWireframe", Icon16x16 ) )
96 Вызывает Style->Set( "MultiBoxTest.SecondCommandInfo", new IMAGE_BRUSH( "Testing/Wireframe", Icon16x16 ) )
97 Вызывает Style->Set( "MultiBoxTest.ThirdCommandInfo", new IMAGE_BRUSH( "Testing/Unlit", Icon16x16 ) )
98 Вызывает Style->Set( "MultiBoxTest.FourthCommandInfo", new IMAGE_BRUSH( "Testing/Lit", Icon16x16 ) )
103 Вызывает Style->Set( "RichText.Background", new BOX_BRUSH( "Testing/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(0), FLinearColor(FColor(0xffeff3f3))) )
105 Вызывает Style->Set( "RichText.RoundedBackground", new BOX_BRUSH( "Common/RoundedSelection_16x", 4.0f/16.0f, FLinearColor(FColor(0xffeff3f3)) ) )
107 Объявляет — const FTextBlockStyle NormalRichTextStyle = FTextBlockStyle(NormalText) .SetFont( DEFAULT_FONT("Regular", 14) ) .SetColorAndOpacity(FLinearColor(FColor( 0xff2c3e50 )));
111 Вызывает Style->Set( "RichText.Text", NormalRichTextStyle)
112 Вызывает Style->Set( "RichText.TextHighlight", FTextBlockStyle(NormalRichTextStyle) .SetColorAndOpacity(FLinearColor(FColor( 0xff19bc9c ))) )
116 Вызывает Style->Set( "RichText.Text.Fancy", FTextBlockStyle(NormalRichTextStyle) .SetFont( DEFAULT_FONT("BlackItalic", 14) ) .SetColorAndOpacity(FLinearColor(FColor( 0xff19bc9c ))) )
121 Вызывает Style->Set( "RichText.Header", FTextBlockStyle(NormalText) .SetFont( DEFAULT_FONT("Bold", 20) ) .SetColorAndOpacity(FLinearColor(FColor( 0xff2c3e50 ))) )
126 Объявляет — const FButtonStyle DarkHyperlinkButton = FButtonStyle() .SetNormal ( BORDER_BRUSH( "Old/HyperlinkDotted", FMargin(0,0,0,3/16.0f), FLinearColor(FColor( 0xff2c3e50 )) ) ) .SetPressed( FSlateNoResource() ) .SetHovered( BORDER_BRUSH( "Old/HyperlinkUnderline", FMargin(0,0,0,3/16.0f), FLinearColor(FColor( 0xff2c3e50 )) ) );
131 Объявляет — const FHyperlinkStyle DarkHyperlink = FHyperlinkStyle() .SetUnderlineStyle(DarkHyperlinkButton) .SetTextStyle(NormalRichTextStyle) .SetPadding(FMargin(0.0f));
136 Вызывает Style->Set( "RichText.Hyperlink", DarkHyperlink )
138 Вызывает Style->Set( "RichText.ImageDecorator", FInlineTextImageStyle() .SetImage( IMAGE_BRUSH( "Testing/DefaultPawn_16px", Icon16x16 ) ) .SetBaseline( 0 ) )
150 Вызывает Style->Set("RichText.Tagline.Background", new BOX_BRUSH("Testing/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), FLinearColor(FColor(0xffdbe4e4))))
151 Вызывает Style->Set("RichText.Tagline.DarkBackground", new BOX_BRUSH("Testing/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), FLinearColor(0.55423f, 0.60548f, 0.60548f)))
152 Вызывает Style->Set( "RichText.Tagline.Text", FTextBlockStyle(NormalText) .SetFont( DEFAULT_FONT("Bold", 24) ) .SetColorAndOpacity(FLinearColor(FColor( 0xff2c3e50 ))) )
157 Вызывает Style->Set( "RichText.Tagline.TextHighlight", FTextBlockStyle(NormalText) .SetFont( DEFAULT_FONT("Bold", 24) ) .SetColorAndOpacity(FLinearColor(FColor( 0xff19bc9c ))) )
162 Вызывает Style->Set( "RichText.Tagline.SubtleText", FTextBlockStyle(NormalText) .SetFont( DEFAULT_FONT( "Regular", 16 ) ) .SetColorAndOpacity(FLinearColor(FColor( 0xff2c3e50 ))) )
167 Вызывает Style->Set( "RichText.Tagline.SubtleTextHighlight", FTextBlockStyle(NormalText) .SetFont( DEFAULT_FONT( "Regular", 16 ) ) .SetColorAndOpacity(FLinearColor(FColor( 0xff19bc9c ))) )
175 Вызывает Style->Set( "RichText.Interactive.Details.Background", new BOX_BRUSH( "Testing/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(0), FLinearColor(FColor(0xffdbe4e4))) )
177 Объявляет — const FTextBlockStyle NormalInteractiveRichText = FTextBlockStyle(NormalText) .SetFont( DEFAULT_FONT( "Regular", 12 ) ) .SetColorAndOpacity(FLinearColor(FColor( 0xff2c3e50 )));
181 Вызывает Style->Set( "RichText.Interactive.Text", NormalInteractiveRichText )
183 Объявляет — const FButtonStyle HyperlinkButton = FButtonStyle() .SetNormal ( BORDER_BRUSH( "Old/HyperlinkDotted", FMargin(0,0,0,3/16.0f), FLinearColor(FColor( 0xff2c3e50 )) ) ) .SetPressed( FSlateNoResource() ) .SetHovered( BORDER_BRUSH( "Old/HyperlinkUnderline", FMargin(0,0,0,3/16.0f), FLinearColor(FColor( 0xff2c3e50 )) ) );
188 Объявляет — const FHyperlinkStyle Hyperlink = FHyperlinkStyle() .SetUnderlineStyle(HyperlinkButton) .SetTextStyle(NormalInteractiveRichText) .SetPadding(FMargin(0.0f));
193 Вызывает Style->Set( "RichText.Interactive.Text.Hyperlink", Hyperlink )
197 Объявляет — const FTextBlockStyle NormalInteractiveRichDialogueText = FTextBlockStyle(NormalText) .SetFont( DEFAULT_FONT( "Italic", 12 ) ) .SetColorAndOpacity(FLinearColor(FColor( 0xff2c3e50 )));
200 Вызывает Style->Set( "RichText.Interactive.Text.Dialogue", NormalInteractiveRichDialogueText )
202 Вызывает Style->Set( "RichText.Interactive.Text.StrongDialogue", FTextBlockStyle(NormalInteractiveRichDialogueText) .SetFont( DEFAULT_FONT( "BoldItalic", 12 ) ) .SetColorAndOpacity(FLinearColor(FColor( 0xff2c3e50 ))) )
207 Объявляет — const FButtonStyle DialogueHyperlinkButton = FButtonStyle() .SetNormal ( BORDER_BRUSH( "Old/HyperlinkDotted", FMargin(0,0,0,3/16.0f), FLinearColor(FColor( 0xff2c3e50 )) ) ) .SetPressed( FSlateNoResource() ) .SetHovered( BORDER_BRUSH( "Old/HyperlinkUnderline", FMargin(0,0,0,3/16.0f), FLinearColor(FColor( 0xff2c3e50 )) ) );
212 Объявляет — const FHyperlinkStyle DialogueHyperlink = FHyperlinkStyle() .SetUnderlineStyle(DialogueHyperlinkButton) .SetTextStyle(NormalInteractiveRichDialogueText) .SetPadding(FMargin(0.0f));
217 Вызывает Style->Set( "RichText.Interactive.Text.DialogueHyperlink", DialogueHyperlink )
222 Вызывает Style->Set( "RichText.Interactive.Details.Name.Text", FTextBlockStyle(NormalText) .SetFont( DEFAULT_FONT("Bold", 10) ) .SetColorAndOpacity(FLinearColor(FColor( 0xff2c3e50 ))) )
227 Вызывает Style->Set( "RichText.Interactive.Details.Value.Text", FTextBlockStyle(NormalText) .SetFont( DEFAULT_FONT( "Regular", 10) ) .SetColorAndOpacity(FLinearColor(FColor( 0xff2c3e50 ))) )
233 Объявляет — const FCheckBoxStyle CheckBoxStyle = FCheckBoxStyle() .SetCheckBoxType(ESlateCheckBoxType::CheckBox) .SetUncheckedImage( IMAGE_BRUSH( "Common/Checkbox", Icon16x16, FLinearColor( 0.5f, 0.5f, 0.5f ) ) ) .SetUncheckedHoveredImage( IMAGE_BRUSH( "Common/Checkbox", Icon16x16, FLinearColor( 0.5f, 0.5f, 0.5f ) ) ) .SetUncheckedPressedImage( IMAGE_BRUSH( "Common/Checkbox_Hovered", Icon16x16, FLinearColor( 0.75f, 0.75f, 0.75f ) ) ) .SetCheckedImage( IMAGE_BRUSH( "Common/Checkbox_Checked_Hovered", Icon16x16, FLinearColor( 0.5f, 0.5f, 0.5f ) ) ) .SetCheckedHoveredImage( IMAGE_BRUSH( "Common/Checkbox_Checked_Hovered", Icon16x16, FLinearColor( 0.5f, 0.5f, 0.5f ) ) ) .SetCheckedPressedImage( IMAGE_BRUSH( "Common/Checkbox_Checked", Icon16x16, FLinearColor( 0.75f, 0.75f, 0.75f ) ) ) .SetUndeterminedImage( IMAGE_BRUSH( "Common/Checkbox_Undetermined", Icon16x16, FLinearColor( 0.5f, 0.5f, 0.5f ) ) ) .SetUndeterminedHoveredImage( IMAGE_BRUSH( "Common/Checkbox_Undetermined_Hovered", Icon16x16, FLinearColor( 0.5f, 0.5f, 0.5f ) ) ) .SetUndeterminedPressedImage( IMAGE_BRUSH( "Common/Checkbox_Undetermined_Hovered", Icon16x16, FLinearColor( 0.75f, 0.75f, 0.75f ) ) );
245 Вызывает Style->Set( "RichText.Interactive.Details.Checkbox", CheckBoxStyle )
253 Объявляет — const FTextBlockStyle RichTextNormal = FTextBlockStyle() .SetFont(DEFAULT_FONT("Regular", 11)) .SetColorAndOpacity(FSlateColor::UseForeground()) .SetShadowOffset(FVector2D::ZeroVector) .SetShadowColorAndOpacity(FLinearColor::Black) .SetHighlightColor(FLinearColor(0.02f, 0.3f, 0.0f)) .SetHighlightShape(BOX_BRUSH("Common/TextBlockHighlightShape", FMargin(3.f /8.f)));
260 Вызывает Style->Set( "RichText.Editor.Text", RichTextNormal )
263 Объявляет — const FButtonStyle RichTextHyperlinkButton = FButtonStyle() .SetNormal(BORDER_BRUSH("Old/HyperlinkDotted", FMargin(0,0,0,3/16.0f), FSlateColor::UseForeground() ) ) .SetPressed(FSlateNoResource() ) .SetHovered(BORDER_BRUSH("Old/HyperlinkUnderline", FMargin(0,0,0,3/16.0f), FSlateColor::UseForeground() ) );
268 Объявляет — const FHyperlinkStyle RichTextHyperlink = FHyperlinkStyle() .SetUnderlineStyle(RichTextHyperlinkButton) .SetTextStyle(RichTextNormal) .SetPadding(FMargin(0.0f));
272 Вызывает Style->Set( "RichText.Editor.Hyperlink", RichTextHyperlink )
278 Объявляет — const FLinearColor NormalColor(FColor(0xffeff3f3));
279 Объявляет — const FLinearColor SelectedColor(FColor(0xffdbe4d5));
280 Объявляет — const FLinearColor HoverColor(FColor(0xffdbe4e4));
281 Объявляет — const FLinearColor DisabledColor(FColor(0xaaaaaa));
282 Объявляет — const FLinearColor TextColor(FColor(0xff2c3e50));
284 Вызывает Style->Set( "RichText.Toolbar.HyperlinkImage", new IMAGE_BRUSH( "Testing/hyperlink", Icon16x16, TextColor ) )
286 Вызывает Style->Set( "RichText.Toolbar.TextColor", TextColor )
288 Вызывает Style->Set( "RichText.Toolbar.Text", FTextBlockStyle(NormalText) .SetFont( DEFAULT_FONT( "Regular", 10 ) ) .SetColorAndOpacity( TextColor ) )
293 Вызывает Style->Set( "RichText.Toolbar.BoldText", FTextBlockStyle(NormalText) .SetFont( DEFAULT_FONT( "Bold", 10 ) ) .SetColorAndOpacity( TextColor ) )
298 Вызывает Style->Set( "RichText.Toolbar.ItalicText", FTextBlockStyle(NormalText) .SetFont( DEFAULT_FONT( "Italic", 10 ) ) .SetColorAndOpacity( TextColor ) )
303 Вызывает Style->Set( "RichText.Toolbar.Checkbox", FCheckBoxStyle() .SetCheckBoxType(ESlateCheckBoxType::CheckBox) .SetUncheckedImage( IMAGE_BRUSH( "Common/CheckBox", Icon16x16, FLinearColor::White ) ) .SetUncheckedHoveredImage( IMAGE_BRUSH( "Common/CheckBox", Icon16x16, HoverColor ) ) .SetUncheckedPressedImage( IMAGE_BRUSH( "Common/CheckBox_Hovered", Icon16x16, HoverColor ) ) .SetCheckedImage( IMAGE_BRUSH( "Common/CheckBox_Checked_Hovered", Icon16x16, FLinearColor::White ) ) .SetCheckedHoveredImage( IMAGE_BRUSH( "Common/CheckBox_Checked_Hovered", Icon16x16, HoverColor ) ) .SetCheckedPressedImage( IMAGE_BRUSH( "Common/CheckBox_Checked", Icon16x16, HoverColor ) ) .SetUndeterminedImage( IMAGE_BRUSH( "Common/CheckBox_Undetermined", Icon16x16, FLinearColor::White ) ) .SetUndeterminedHoveredImage( IMAGE_BRUSH( "Common/CheckBox_Undetermined_Hovered", Icon16x16, HoverColor ) ) .SetUndeterminedPressedImage( IMAGE_BRUSH( "Common/CheckBox_Undetermined_Hovered", Icon16x16, FLinearColor::White ) ) )
316 Вызывает Style->Set( "RichText.Toolbar.ToggleButtonCheckbox", FCheckBoxStyle() .SetCheckBoxType(ESlateCheckBoxType::ToggleButton) .SetUncheckedImage( BOX_BRUSH("Testing/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), NormalColor ) ) .SetUncheckedHoveredImage( BOX_BRUSH("Testing/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), HoverColor ) ) .SetUncheckedPressedImage( BOX_BRUSH("Testing/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), HoverColor ) ) .SetCheckedImage( BOX_BRUSH("Testing/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), SelectedColor ) ) .SetCheckedHoveredImage( BOX_BRUSH("Testing/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), HoverColor ) ) .SetCheckedPressedImage( BOX_BRUSH("Testing/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), HoverColor ) ) )
326 Объявляет — const FButtonStyle Button = FButtonStyle() .SetNormal( BOX_BRUSH("Testing/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), NormalColor ) ) .SetHovered( BOX_BRUSH("Testing/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), HoverColor ) ) .SetPressed( BOX_BRUSH("Testing/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), SelectedColor ) ) .SetNormalPadding( FMargin( 2,2,2,2 ) ) .SetPressedPadding( FMargin( 2,3,2,1 ) );
332 Вызывает Style->Set( "RichText.Toolbar.Button", Button )
334 Объявляет — const FComboButtonStyle ComboButton = FComboButtonStyle() .SetButtonStyle(Button) .SetDownArrowImage(IMAGE_BRUSH("Common/ComboArrow", Icon8x8)) .SetMenuBorderBrush(BOX_BRUSH( "Testing/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), NormalColor )) .SetMenuBorderPadding(FMargin(0.0f));
339 Вызывает Style->Set( "RichText.Toolbar.ComboButton", ComboButton )
342 Объявляет — const FButtonStyle ComboBoxButton = FButtonStyle() .SetNormal( BOX_BRUSH("Testing/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), FLinearColor::White ) ) .SetHovered( BOX_BRUSH("Testing/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), FLinearColor::White ) ) .SetPressed( BOX_BRUSH("Testing/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), FLinearColor::White ) ) .SetNormalPadding( FMargin( 2,2,2,2 ) ) .SetPressedPadding( FMargin( 2,3,2,1 ) );
349 Объявляет — const FComboButtonStyle ComboBoxComboButton = FComboButtonStyle(ComboButton) .SetButtonStyle(ComboBoxButton) .SetMenuBorderPadding(FMargin(1.0));
353 Вызывает Style->Set( "RichText.Toolbar.ComboBox", FComboBoxStyle() .SetComboButtonStyle(ComboBoxComboButton) )
362 Вызывает Style->Set( "TheWarOfTheWorlds.Text", FTextBlockStyle(NormalText) .SetFont( DEFAULT_FONT( "Regular", 10 ) ) .SetColorAndOpacity(FLinearColor(FColor( 0xff2c3e50 ))) )
370 Вызывает Style->Set( "Rainbow.Text", FTextBlockStyle(NormalText) .SetFont( DEFAULT_FONT( "Regular", 12 ) ) .SetColorAndOpacity(FLinearColor(FColor( 0xff2c3e50 ))) )
375 Вызывает Style->Set( "Rainbow.Text.Red", FTextBlockStyle(NormalText) .SetFont( DEFAULT_FONT( "Regular", 12 ) ) .SetColorAndOpacity(FLinearColor(FColor( 0xffb40000 ))) )
380 Вызывает Style->Set( "Rainbow.Text.Orange", FTextBlockStyle(NormalText) .SetFont( DEFAULT_FONT( "Regular", 12 ) ) .SetColorAndOpacity(FLinearColor(FColor( 0xffb46100 ))) )
385 Вызывает Style->Set( "Rainbow.Text.Yellow", FTextBlockStyle(NormalText) .SetFont( DEFAULT_FONT( "Regular", 12 ) ) .SetColorAndOpacity(FLinearColor(FColor( 0xffb2b400 ))) )
390 Вызывает Style->Set( "Rainbow.Text.Green", FTextBlockStyle(NormalText) .SetFont( DEFAULT_FONT( "Regular", 12 ) ) .SetColorAndOpacity(FLinearColor(FColor( 0xff22b400 ))) )
395 Вызывает Style->Set( "Rainbow.Text.Blue", FTextBlockStyle(NormalText) .SetFont( DEFAULT_FONT( "Regular", 12 ) ) .SetColorAndOpacity(FLinearColor(FColor( 0xff006ab4 ))) )
402 Возвращает Style
```

<a id="sym-1166668"></a>

## FTestStyle::Create

Source/Runtime/AppFramework/Private/Framework/Testing/TestStyle.h, строка 16 · prototype

```
TSharedRef<class ISlateStyle> FTestStyle::Create()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166667)

<a id="sym-1166669"></a>

## FTestStyle::Get

Source/Runtime/AppFramework/Private/Framework/Testing/TestStyle.h, строка 19 · function

```
const ISlateStyle & FTestStyle::Get()
```

Границы Ctags · строки 19–22

```
21 Возвращает *( Instance.Get() )
```

<a id="sym-1166670"></a>

## FTestStyle::ResetToDefault

Source/Runtime/AppFramework/Private/Framework/Testing/TestStyle.h, строка 24 · prototype

```
void FTestStyle::ResetToDefault()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166665)

<a id="sym-1166671"></a>

## FTestStyle::SetStyle

Source/Runtime/AppFramework/Private/Framework/Testing/TestStyle.h, строка 28 · prototype

```
void FTestStyle::SetStyle(const TSharedRef<class ISlateStyle> & NewStyle)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166666)

<a id="sym-1166672"></a>

## SColorGradingPicker::~SColorGradingPicker

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorGradingPicker.cpp, строка 10 · function

```
SColorGradingPicker::~SColorGradingPicker()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-1166673"></a>

## SColorGradingPicker::Construct

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorGradingPicker.cpp, строка 14 · function

```
void SColorGradingPicker::Construct(const FArguments & InArgs)
```

AST с фрагментами · строки 14–107

```
16 Если (!InArgs._SliderValueMin.IsSet())
18   Записывает в SliderValueMin значение TNumericLimits<float>::Lowest()
20 Иначе
22   Записывает в SliderValueMin значение InArgs._SliderValueMin.GetValue()
25 Если (!InArgs._SliderValueMax.IsSet())
27   Записывает в SliderValueMax значение TNumericLimits<float>::Max()
29 Иначе
31   Записывает в SliderValueMax значение InArgs._SliderValueMax.GetValue()
34 Вызывает check(SliderValueMin < SliderValueMax)
36 Записывает в MainDelta значение InArgs._MainDelta
37 Записывает в MainShiftMultiplier значение InArgs._MainShiftMultiplier
38 Записывает в MainCtrlMultiplier значение InArgs._MainCtrlMultiplier
39 Записывает в ColorGradingModes значение InArgs._ColorGradingModes
40 Записывает в OnColorCommitted значение InArgs._OnColorCommitted
41 Записывает в OnQueryCurrentColor значение InArgs._OnQueryCurrentColor
43 Объявляет — float ColorGradingWheelExponent = 2.4f;
44 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
51 Записывает в ExternalBeginSliderMovementDelegate значение InArgs._OnBeginSliderMovement
52 Записывает в ExternalEndSliderMovementDelegate значение InArgs._OnEndSliderMovement
53 Записывает в ExternalBeginMouseCaptureDelegate значение InArgs._OnBeginMouseCapture
54 Записывает в ExternalEndMouseCaptureDelegate значение InArgs._OnEndMouseCapture
56 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(125.0f) .HeightOverride(125.0f) .MinDesiredWidth(125.0f) .MaxDesiredWidth(125.0f) [ PRAGMA_DISABLE_DEPRECATION_WARNINGS SNew(SColorGradingWheel) PRAGMA_ENABLE_DEPRECATION_WARNINGS .SelectedColor(TAttribute<FLinearColor>::Create(TAttribute<FLinearColor>::FGetter::CreateSP(this, &SColorGradingPicker::GetCurrentLinearColor))) .DesiredWheelSize(125) .ExponentDisplacement(ColorGradingWheelExponent) .OnValueChanged(this, &SColorGradingPicker::HandleCurrentColorValueChanged, false) .OnMouseCaptureBegin(this, &SColorGradingPicker::HandleColorWheelMouseCaptureBegin) .OnMouseCaptureEnd(this, &SColorGradingPicker::HandleColorWheelMouseCaptureEnd) ] ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(NumericEntryBoxWidget, SNumericEntryBox<float>) .EditableTextBoxStyle(&FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("DarkEditableTextBox")) .Value(this, &SColorGradingPicker::OnGetMainValue) .OnValueCommitted(this, &SColorGradingPicker::OnMainValueCommitted) .OnValueChanged(this, &SColorGradingPicker::OnMainValueChanged, false) .AllowSpin(InArgs._AllowSpin.Get()) .SupportDynamicSliderMaxValue(InArgs._SupportDynamicSliderMaxValue) .SupportDynamicSliderMinValue(InArgs._SupportDynamicSliderMinValue) .OnDynamicSliderMaxValueChanged(this, &SColorGradingPicker::OnDynamicSliderMaxValueChanged) .OnDynamicSliderMinValueChanged(this, &SColorGradingPicker::OnDynamicSliderMinValueChanged) .MinValue(InArgs._ValueMin) .MaxValue(InArgs._ValueMax) .MinSliderValue(SliderValueMin) .MaxSliderValue(SliderValueMax) .Delta(MainDelta) .ShiftMultiplier(MainShiftMultiplier) .CtrlMultiplier(MainCtrlMultiplier) .OnBeginSliderMovement(this, &SColorGradingPicker::OnBeginSliderMovement) .OnEndSliderMovement(this, &SColorGradingPicker::OnEndSliderMovement) .UndeterminedString(NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values")) .IsEnabled(this, &SColorGradingPicker::IsEntryBoxEnabled) ] ]
```

<a id="sym-1166674"></a>

## SColorGradingPicker::IsEntryBoxEnabled

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorGradingPicker.cpp, строка 109 · function

```
bool SColorGradingPicker::IsEntryBoxEnabled() const
```

AST · строки 109–112

```
111 Возвращает OnGetMainValue() != TOptional<float>()
```

<a id="sym-1166675"></a>

## SColorGradingPicker::HandleColorWheelMouseCaptureBegin

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorGradingPicker.cpp, строка 114 · function

```
void SColorGradingPicker::HandleColorWheelMouseCaptureBegin(const FLinearColor & InValue)
```

AST · строки 114–118

```
116 Записывает в bIsMouseDragging значение true
117 Вызывает ExternalBeginMouseCaptureDelegate.ExecuteIfBound()
```

<a id="sym-1166676"></a>

## SColorGradingPicker::HandleColorWheelMouseCaptureEnd

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorGradingPicker.cpp, строка 120 · function

```
void SColorGradingPicker::HandleColorWheelMouseCaptureEnd(const FLinearColor & InValue)
```

AST · строки 120–125

```
122 Записывает в bIsMouseDragging значение false
123 Вызывает HandleCurrentColorValueChanged(InValue, false)
124 Вызывает ExternalEndMouseCaptureDelegate.ExecuteIfBound()
```

<a id="sym-1166677"></a>

## SColorGradingPicker::OnBeginSliderMovement

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorGradingPicker.cpp, строка 127 · function

```
void SColorGradingPicker::OnBeginSliderMovement()
```

AST · строки 127–149

```
129 Вызывает ExternalBeginSliderMovementDelegate.ExecuteIfBound()
130 Записывает в bIsMouseDragging значение true
133 Если (OnQueryCurrentColor.IsBound())
135   Если (OnQueryCurrentColor.Execute(StartDragRatio))
137     Вызывает TransformColorGradingRangeToLinearColorRange(StartDragRatio)
138     Объявляет — float MaxCurrentValue = FMath::Max3(StartDragRatio.X, StartDragRatio.Y, StartDragRatio.Z);
139     Объявляет — FVector4 RatioValue(1.0f, 1.0f, 1.0f, 1.0f);
140     Если (MaxCurrentValue > SMALL_NUMBER)
142       Записывает в RatioValue.X значение StartDragRatio.X / MaxCurrentValue
143       Записывает в RatioValue.Y значение StartDragRatio.Y / MaxCurrentValue
144       Записывает в RatioValue.Z значение StartDragRatio.Z / MaxCurrentValue
146     Записывает в StartDragRatio значение RatioValue
```

<a id="sym-1166678"></a>

## SColorGradingPicker::OnEndSliderMovement

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorGradingPicker.cpp, строка 151 · function

```
void SColorGradingPicker::OnEndSliderMovement(float NewValue)
```

AST · строки 151–161

```
153 Записывает в bIsMouseDragging значение false
154 Записывает в StartDragRatio.X значение 1.0f
155 Записывает в StartDragRatio.Y значение 1.0f
156 Записывает в StartDragRatio.Z значение 1.0f
158 Вызывает OnMainValueChanged(NewValue, false)
160 Вызывает ExternalEndSliderMovementDelegate.ExecuteIfBound()
```

<a id="sym-1166679"></a>

## SColorGradingPicker::AdjustRatioValue

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorGradingPicker.cpp, строка 163 · function

```
void SColorGradingPicker::AdjustRatioValue(FVector4 & NewValue)
```

AST · строки 163–176

```
165 Если (!bIsMouseDragging)
167   Завершает вызов без значения
169 Объявляет — float MaxCurrentValue = FMath::Max3(NewValue.X, NewValue.Y, NewValue.Z);
170 Если (MaxCurrentValue > SMALL_NUMBER)
172   Записывает в NewValue.X значение StartDragRatio.X * MaxCurrentValue
173   Записывает в NewValue.Y значение StartDragRatio.Y * MaxCurrentValue
174   Записывает в NewValue.Z значение StartDragRatio.Z * MaxCurrentValue
```

<a id="sym-1166680"></a>

## SColorGradingPicker::OnMainValueChanged

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorGradingPicker.cpp, строка 178 · function

```
void SColorGradingPicker::OnMainValueChanged(float InValue,bool ShouldCommitValueChanges)
```

AST · строки 178–210

```
180 Если (bIsMouseDragging || ShouldCommitValueChanges)
182   Вызывает TransformColorGradingRangeToLinearColorRange(InValue)
184   Объявляет — FVector4 CurrentValue(0.0f, 0.0f, 0.0f, 0.0f);
186   Если (OnQueryCurrentColor.IsBound())
188     Если (OnQueryCurrentColor.Execute(CurrentValue))
190       Вызывает TransformColorGradingRangeToLinearColorRange(CurrentValue)
193       Объявляет — float MaxCurrentValue = FMath::Max3(CurrentValue.X, CurrentValue.Y, CurrentValue.Z);
194       Если (MaxCurrentValue <= SMALL_NUMBER)
197         Записывает в CurrentValue значение FVector4(InValue, InValue, InValue, CurrentValue.W)
199       Иначе
201         Объявляет — float Ratio = InValue / MaxCurrentValue;
202         Обновляет CurrentValue операцией *= с FVector4(Ratio, Ratio, Ratio, 1.0f)
203         Вызывает AdjustRatioValue(CurrentValue)
205       Вызывает TransformLinearColorRangeToColorGradingRange(CurrentValue)
206       Вызывает OnColorCommitted.ExecuteIfBound(CurrentValue, ShouldCommitValueChanges)
```

<a id="sym-1166681"></a>

## SColorGradingPicker::OnMainValueCommitted

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorGradingPicker.cpp, строка 212 · function

```
void SColorGradingPicker::OnMainValueCommitted(float InValue,ETextCommit::Type CommitType)
```

Передаёт управление OnMainValueChanged с аргументами InValue, true. Сам вызов записан как отдельная инструкция.

AST · строки 212–215

```
214 Вызывает OnMainValueChanged(InValue, true)
```

<a id="sym-1166682"></a>

## SColorGradingPicker::OnGetMainValue

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorGradingPicker.cpp, строка 217 · function

```
TOptional<float> SColorGradingPicker::OnGetMainValue() const
```

AST · строки 217–232

```
219 Объявляет — FVector4 CurrentValue(0.0f, 0.0f, 0.0f, 0.0f);
221 Если (OnQueryCurrentColor.IsBound())
223   Если (OnQueryCurrentColor.Execute(CurrentValue))
226     Объявляет — TOptional<float> CurrentValueOption = FMath::Max3(CurrentValue.X, CurrentValue.Y, CurrentValue.Z);
227     Возвращает CurrentValueOption
231 Возвращает TOptional<float>()
```

<a id="sym-1166683"></a>

## SColorGradingPicker::TransformLinearColorRangeToColorGradingRange

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorGradingPicker.cpp, строка 234 · function

```
void SColorGradingPicker::TransformLinearColorRangeToColorGradingRange(FVector4 & VectorValue) const
```

AST · строки 234–239

```
236 Объявляет — float Ratio = (SliderValueMax - SliderValueMin);
237 Обновляет VectorValue операцией *= с Ratio
238 Обновляет VectorValue операцией += с FVector4(SliderValueMin, SliderValueMin, SliderValueMin, SliderValueMin)
```

<a id="sym-1166684"></a>

## SColorGradingPicker::TransformColorGradingRangeToLinearColorRange

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorGradingPicker.cpp, строка 241 · function

```
void SColorGradingPicker::TransformColorGradingRangeToLinearColorRange(FVector4 & VectorValue) const
```

AST · строки 241–246

```
243 Обновляет VectorValue операцией += с -FVector4(SliderValueMin, SliderValueMin, SliderValueMin, SliderValueMin)
244 Объявляет — float Ratio = 1.0f/(SliderValueMax - SliderValueMin);
245 Обновляет VectorValue операцией *= с Ratio
```

<a id="sym-1166685"></a>

## SColorGradingPicker::TransformColorGradingRangeToLinearColorRange

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorGradingPicker.cpp, строка 248 · function

```
void SColorGradingPicker::TransformColorGradingRangeToLinearColorRange(float & FloatValue)
```

AST · строки 248–253

```
250 Обновляет FloatValue операцией -= с SliderValueMin
251 Объявляет — float Ratio = 1.0f/(SliderValueMax - SliderValueMin);
252 Обновляет FloatValue операцией *= с Ratio
```

<a id="sym-1166686"></a>

## SColorGradingPicker::GetCurrentLinearColor

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorGradingPicker.cpp, строка 255 · function

```
FLinearColor SColorGradingPicker::GetCurrentLinearColor()
```

AST · строки 255–270

```
257 Объявляет — FLinearColor CurrentColor = FLinearColor::Black;
258 Объявляет — FVector4 CurrentValue;
260 Если (OnQueryCurrentColor.IsBound())
262   Если (OnQueryCurrentColor.Execute(CurrentValue))
264     Вызывает TransformColorGradingRangeToLinearColorRange(CurrentValue)
265     Записывает в CurrentColor значение FLinearColor(CurrentValue.X, CurrentValue.Y, CurrentValue.Z)
269 Возвращает CurrentColor.LinearRGBToHSV()
```

<a id="sym-1166687"></a>

## SColorGradingPicker::HandleCurrentColorValueChanged

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorGradingPicker.cpp, строка 272 · function

```
void SColorGradingPicker::HandleCurrentColorValueChanged(const FLinearColor & NewValue,bool ShouldCommitValueChanges)
```

AST · строки 272–288

```
275 Объявляет — FVector4 CurrentValue(0.0f, 0.0f, 0.0f, 0.0f);
276 Если (OnQueryCurrentColor.IsBound())
278   Если (OnQueryCurrentColor.Execute(CurrentValue))
280     Объявляет — FLinearColor NewValueRGB = NewValue.HSVToLinearRGB();
281     Объявляет — FVector4 NewValueVector(NewValueRGB.R, NewValueRGB.G, NewValueRGB.B);
282     Вызывает TransformLinearColorRangeToColorGradingRange(NewValueVector)
284     Записывает в NewValueVector.W значение CurrentValue.W
285     Вызывает OnColorCommitted.ExecuteIfBound(NewValueVector, ShouldCommitValueChanges)
```

<a id="sym-1166688"></a>

## SColorGradingPicker::OnDynamicSliderMaxValueChanged

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorGradingPicker.cpp, строка 290 · function

```
void SColorGradingPicker::OnDynamicSliderMaxValueChanged(float NewMaxSliderValue,TWeakPtr<SWidget> InValueChangedSourceWidget,bool IsOriginator,bool UpdateOnlyIfHigher)
```

AST · строки 290–310

```
292 Объявляет — TSharedPtr<SSpinBox<float>> SpinBox = StaticCastSharedPtr<SSpinBox<float>>(NumericEntryBoxWidget->GetSpinBox());
294 Если (SpinBox.IsValid())
296   Если (SpinBox != InValueChangedSourceWidget)
298     Если ((NewMaxSliderValue > SpinBox->GetMaxSliderValue() && UpdateOnlyIfHigher) || !UpdateOnlyIfHigher)
300       Вызывает SpinBox->SetMaxSliderValue(NewMaxSliderValue)
301       Записывает в SliderValueMax значение NewMaxSliderValue
306 Если (IsOriginator)
308   Вызывает OnNumericEntryBoxDynamicSliderMaxValueChanged.Broadcast(NewMaxSliderValue, InValueChangedSourceWidget, false, UpdateOnlyIfHigher)
```

<a id="sym-1166689"></a>

## SColorGradingPicker::OnDynamicSliderMinValueChanged

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorGradingPicker.cpp, строка 312 · function

```
void SColorGradingPicker::OnDynamicSliderMinValueChanged(float NewMinSliderValue,TWeakPtr<SWidget> InValueChangedSourceWidget,bool IsOriginator,bool UpdateOnlyIfLower)
```

AST · строки 312–332

```
314 Объявляет — TSharedPtr<SSpinBox<float>> SpinBox = StaticCastSharedPtr<SSpinBox<float>>(NumericEntryBoxWidget->GetSpinBox());
316 Если (SpinBox.IsValid())
318   Если (SpinBox != InValueChangedSourceWidget)
320     Если ((NewMinSliderValue < SpinBox->GetMinSliderValue() && UpdateOnlyIfLower) || !UpdateOnlyIfLower)
322       Вызывает SpinBox->SetMinSliderValue(NewMinSliderValue)
323       Записывает в SliderValueMin значение NewMinSliderValue
328 Если (IsOriginator)
330   Вызывает OnNumericEntryBoxDynamicSliderMinValueChanged.Broadcast(NewMinSliderValue, InValueChangedSourceWidget, false, UpdateOnlyIfLower)
```

<a id="sym-1166690"></a>

## SColorPicker::~SColorPicker

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 46 · function

```
SColorPicker::~SColorPicker()
```

AST · строки 46–48

```
47 Пустое тело функции.
```

<a id="sym-1166691"></a>

## SColorPicker::Construct

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 54 · function

```
void SColorPicker::Construct(const FArguments & InArgs)
```

AST · строки 54–121

```
56 Записывает в TargetColorAttribute значение InArgs._TargetColorAttribute
57 Записывает в ColorWheelBrush значение InArgs._ColorWheelBrush
58 Записывает в CurrentColorHSV значение OldColor = TargetColorAttribute.Get().LinearRGBToHSV()
59 Записывает в CurrentColorRGB значение TargetColorAttribute.Get()
60 Записывает в CurrentMode значение EColorPickerModes::Wheel
61 Записывает в bUseAlpha значение InArgs._UseAlpha
62 Записывает в bOnlyRefreshOnMouseUp значение InArgs._OnlyRefreshOnMouseUp.Get()
63 Записывает в bOnlyRefreshOnOk значение InArgs._OnlyRefreshOnOk.Get()
64 Записывает в OnColorCommitted значение InArgs._OnColorCommitted
65 Записывает в OnColorPickerCancelled значение InArgs._OnColorPickerCancelled
66 Записывает в OnInteractivePickBegin значение InArgs._OnInteractivePickBegin
67 Записывает в OnInteractivePickEnd значение InArgs._OnInteractivePickEnd
68 Записывает в OnColorPickerWindowClosed значение InArgs._OnColorPickerWindowClosed
69 Записывает в ParentWindowPtr значение InArgs._ParentWindow.Get()
70 Записывает в DisplayGamma значение InArgs._DisplayGamma
71 Записывает в bClosedViaOkOrCancel значение false
72 Записывает в bValidCreationOverrideExists значение InArgs._OverrideColorPickerCreation
73 Записывает в bClampValue значение InArgs._ClampValue
74 Записывает в OptionalOwningDetailsView значение InArgs._OptionalOwningDetailsView.Get().IsValid() ? InArgs._OptionalOwningDetailsView.Get() : nullptr
76 Вызывает RegisterActiveTimer( 0.f, FWidgetActiveTimerDelegate::CreateSP( this, &SColorPicker::AnimatePostConstruct ) )
79 Если (ParentWindowPtr.IsValid())
81   Вызывает ParentWindowPtr.Pin()->SetOnWindowClosed(FOnWindowClosed::CreateSP(this, &SColorPicker::HandleParentWindowClosed))
84 Записывает в bColorPickerIsInlineVersion значение InArgs._DisplayInlineVersion
85 Записывает в bIsInteractive значение false
86 Записывает в bPerfIsTooSlowToUpdate значение false
87 Записывает в bIsThemePanelVisible значение true
89 Записывает в NewColorPreviewImageVisibility значение EVisibility::Hidden
90 Записывает в OldColorPreviewImageVisibility значение EVisibility::Hidden
92 Вызывает BeginAnimation(FLinearColor(ForceInit), CurrentColorHSV)
94 Если (FPaths::FileExists(GEditorPerProjectIni))
96   Объявляет — bool WheelMode = true;
97   Объявляет — bool bHexSRGB = true;
99   Вызывает GConfig->GetBool(TEXT("ColorPickerUI"), TEXT("bWheelMode"), WheelMode, GEditorPerProjectIni)
100   Вызывает GConfig->GetBool(TEXT("ColorPickerUI"), TEXT("bSRGBEnabled"), bUseSRGB, GEditorPerProjectIni)
101   Вызывает GConfig->GetBool(TEXT("ColorPickerUI"), TEXT("bHexSRGB"), bHexSRGB, GEditorPerProjectIni)
102   Вызывает GConfig->GetBool(TEXT("ColorPickerUI"), TEXT("bIsThemePanelVisible"), bIsThemePanelVisible, GEditorPerProjectIni)
104   Записывает в CurrentMode значение WheelMode ? EColorPickerModes::Wheel : EColorPickerModes::Spectrum
105   Записывает в HexMode значение bHexSRGB ? EColorPickerHexMode::SRGB : EColorPickerHexMode::Linear
108 Если (InArgs._sRGBOverride.IsSet())
110   Записывает в bUseSRGB значение InArgs._sRGBOverride.GetValue()
113 Если (bColorPickerIsInlineVersion)
115   Вызывает GenerateInlineColorPickerContent()
117 Иначе
119   Вызывает GenerateDefaultColorPickerContent(true /*bAdvancedSectionExpanded*/)
```

<a id="sym-1166692"></a>

## SColorPicker::GenerateDefaultColorPickerContent

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 129 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SColorPicker::GenerateDefaultColorPickerContent(bool bAdvancedSectionExpanded)
```

AST · строки 129–478

```
132 Объявляет — const FSlateFontInfo SmallFont = FAppStyle::Get().GetFontStyle("ColorPicker.SmallFont");
134 Операция — this->ChildSlot [ SNew(SVerticalBox) // Top Panel, with Color Wheel / Spectrum, Old/New color swatches, and color picker buttons + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) // Overlay displaying either the Color Wheel with Saturation and Value vertical sliders, or just the Color Spectrum widget + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("NoBorder")) .Padding(0.0f) .OnMouseButtonDown(this, &SColorPicker::HandleColorAreaMouseDown) [ SNew(SOverlay) // color wheel + SOverlay::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .MinWidth(200.0f) .MaxWidth(200.0f) [ SAssignNew(ColorWheel, SColorWheel) .SelectedColor(this, &SColorPicker::GetCurrentColor) .ColorWheelBrush(ColorWheelBrush) .Visibility(this, &SColorPicker::HandleColorPickerModeVisibility, EColorPickerModes::Wheel) .OnValueChanged(this, &SColorPicker::HandleColorWheelValueChanged) .OnMouseCaptureBegin(this, &SColorPicker::HandleInteractiveChangeBegin) .OnMouseCaptureEnd(this, &SColorPicker::HandleInteractiveChangeEnd) .PreventThrottling(true) .ProcessMouseMoveImmediate(bOnlyRefreshOnMouseUp || bOnlyRefreshOnOk) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(20.0f, 0.0f, 0.0f, 0.0f) [ // saturation slider MakeColorSlider(EColorPickerChannels::Saturation) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(20.0f, 0.0f, 0.0f, 0.0f) [ // value slider MakeColorSlider(EColorPickerChannels::Value) ] ] // color spectrum + SOverlay::Slot() [ SNew(SBox) .HeightOverride(200.0f) .WidthOverride(304.0f) [ SNew(SColorSpectrum) .SelectedColor(this, &SColorPicker::GetCurrentColor) .Visibility(this, &SColorPicker::HandleColorPickerModeVisibility, EColorPickerModes::Spectrum) .OnValueChanged(this, &SColorPicker::HandleColorSpectrumValueChanged) .OnMouseCaptureBegin(this, &SColorPicker::HandleInteractiveChangeBegin) .OnMouseCaptureEnd(this, &SColorPicker::HandleInteractiveChangeEnd) .PreventThrottling(true) .ProcessMouseMoveImmediate(bOnlyRefreshOnMouseUp || bOnlyRefreshOnOk) ] ] ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(20.0f, 0.0f, 0.0f, 0.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ // color preview MakeColorPreviewBox() ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 8.0f, 0.0f, 0.0f) [ // sRGB check box SNew(SCheckBox) .ToolTipText(LOCTEXT("SRGBCheckboxToolTip", "When enabled, the preview swatch uses sRGB encoding to correct the colors for display.\n" "When disabled, the preview shows uncorrected linear colors.")) .IsChecked(this, &SColorPicker::HandleSRGBCheckBoxIsChecked) .OnCheckStateChanged(this, &SColorPicker::HandleSRGBCheckBoxCheckStateChanged) [ SNew(STextBlock) .Text(LOCTEXT("SRGBCheckboxLabel", "sRGB Preview")) ] ] + SVerticalBox::Slot() .MinHeight(28.0f) .MaxHeight(28.0f) .Padding(0.0f, 8.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .MinWidth(48.0f) .MaxWidth(48.0f) [ // mode selector SNew(SButton) .OnClicked(this, &SColorPicker::HandleColorPickerModeButtonClicked) .ContentPadding(FMargin(2.0f, 2.5f)) .Content() [ SNew(SOverlay) .ToolTipText(LOCTEXT("ColorPickerModeEToolTip", "Toggle between color wheel and color spectrum.")) + SOverlay::Slot() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("ColorPicker.ModeWheel")) .Visibility(this, &SColorPicker::HandleColorPickerModeVisibility, EColorPickerModes::Spectrum) ] + SOverlay::Slot() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("ColorPicker.ModeSpectrum")) .Visibility(this, &SColorPicker::HandleColorPickerModeVisibility, EColorPickerModes::Wheel) ] ] ] + SHorizontalBox::Slot() .MinWidth(48.0f) .MaxWidth(48.0f) .Padding(10.0f, 0.0f, 0.0f, 0.0f) [ // eye dropper SNew(SEyeDropperButton) .OnValueChanged(this, &SColorPicker::HandleRGBColorChanged) .OnBegin(this, &SColorPicker::HandleEyeDropperButtonBegin) .OnComplete(this, &SColorPicker::HandleEyeDropperButtonComplete) .DisplayGamma(DisplayGamma) .Visibility(bValidCreationOverrideExists ? EVisibility::Collapsed : EVisibility::Visible) ] ] + SVerticalBox::Slot() .MinHeight(28.0f) .MaxHeight(28.0f) .Padding(0.0f, 8.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .MinWidth(48.0f) .MaxWidth(48.0f) [ // Show/Hide Themes Panel SNew(SButton) .OnClicked(this, &SColorPicker::ToggleThemePanelVisibility) .ContentPadding(FMargin(2.0f, 2.5f)) .ToolTipText(LOCTEXT("ShowHideThemesButtonTooltip", "Toggle visibility of color themes")) .Content() [ SNew(SImage) .Image(this, &SColorPicker::HandleThemePanelButtonImageBrush) ] ] ] ] ] // Color Sliders Panel + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 16.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) // RGBA Color Sliders + SHorizontalBox::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ MakeColorSpinBox(EColorPickerChannels::Red) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 8.0f, 0.0f, 0.0f) [ MakeColorSpinBox(EColorPickerChannels::Green) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 8.0f, 0.0f, 0.0f) [ MakeColorSpinBox(EColorPickerChannels::Blue) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 8.0f, 0.0f, 0.0f) [ MakeColorSpinBox(EColorPickerChannels::Alpha) ] ] // HSV Color Sliders and & Hexadecimal TextBoxes + SHorizontalBox::Slot() .Padding(16.0f, 0.0f, 0.0f, 0.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ MakeColorSpinBox(EColorPickerChannels::Hue) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 8.0f, 0.0f, 0.0f) [ MakeColorSpinBox(EColorPickerChannels::Saturation) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 8.0f, 0.0f, 0.0f) [ MakeColorSpinBox(EColorPickerChannels::Value) ] // Hexadecimal Dropdown and TextBox + SVerticalBox::Slot() .MinHeight(20) .MaxHeight(20) .Padding(0.0f, 8.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SComboButton) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("ColorPicker.HexMode")) .MenuContent() [ MakeHexModeMenu() ] .ButtonContent() [ SNew(STextBlock) .Font(SmallFont) .Text(this, &SColorPicker::HandleHexModeButtonText) ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ SNew(SEditableTextBox) .MinDesiredWidth(109.0f) .Text(this, &SColorPicker::HandleHexBoxText) .Font(SmallFont) .Padding(FMargin(8.0f, 4.0f, 8.0f, 4.0f)) .OnTextCommitted(this, &SColorPicker::HandleHexInputTextCommitted) ] ] ] ] // Color Themes Panel + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 16.0f, 0.0f, 0.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ColorPicker.RecessedBackground")) .Padding(FMargin(8.0f, 8.0f)) .Visibility(this, &SColorPicker::HandleThemesPanelVisibility) [ // color theme bar SAssignNew(CurrentThemeBar, SThemeColorBlocksBar) .ToolTipText(this, &SColorPicker::GetColorThemePanelToolTipText) .UseAlpha(bUseAlpha.Get()) .UseSRGB(SharedThis(this), &SColorPicker::HandleColorPickerUseSRGB) .OnSelectColor(this, &SColorPicker::HandleThemeBarColorSelected) .OnGetActiveColor(this, &SColorPicker::GetCurrentColor) ] ] // dialog buttons + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(0.0f, 16.0f, 0.0f, 0.0f) [ SNew(SUniformGridPanel) .MinDesiredSlotHeight(FAppStyle::Get().GetFloat("StandardDialog.MinDesiredSlotHeight")) .MinDesiredSlotWidth(FAppStyle::Get().GetFloat("StandardDialog.MinDesiredSlotWidth")) .SlotPadding(FAppStyle::Get().GetMargin("StandardDialog.SlotPadding")) .Visibility((ParentWindowPtr.IsValid() || bValidCreationOverrideExists) ? EVisibility::Visible : EVisibility::Collapsed) + SUniformGridPanel::Slot(0, 0) [ // ok button SNew(SButton) .ContentPadding(FAppStyle::Get().GetMargin("StandardDialog.ContentPadding") ) .HAlign(HAlign_Center) .Text(LOCTEXT("OKButton", "OK")) .OnClicked(this, &SColorPicker::HandleOkButtonClicked) ] + SUniformGridPanel::Slot(1, 0) [ // cancel button SNew(SButton) .ContentPadding(FAppStyle::Get().GetMargin("StandardDialog.ContentPadding") ) .HAlign(HAlign_Center) .Text(LOCTEXT("CancelButton", "Cancel")) .OnClicked(this, &SColorPicker::HandleCancelButtonClicked) ] ] ]
```

<a id="sym-1166693"></a>

## SColorPicker::AnimatePostConstruct

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 481 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION EActiveTimerReturnType SColorPicker::AnimatePostConstruct(double InCurrentTime,float InDeltaTime)
```

AST · строки 481–509

```
483 Объявляет — static const float AnimationTime = 0.25f;
485 Объявляет — EActiveTimerReturnType TickReturnVal = EActiveTimerReturnType::Continue;
486 Если ( CurrentTime < AnimationTime )
488   Записывает в CurrentColorHSV значение FMath::Lerp( ColorBegin, ColorEnd, CurrentTime / AnimationTime )
489   Если ( CurrentColorHSV.R < 0.f )
491     Обновляет CurrentColorHSV.R операцией += с 360.f
493   Иначе
493     Если ( CurrentColorHSV.R > 360.f )
495       Обновляет CurrentColorHSV.R операцией -= с 360.f
498   Обновляет CurrentTime операцией += с InDeltaTime
499   Если ( CurrentTime >= AnimationTime )
501     Записывает в CurrentColorHSV значение ColorEnd
502     Записывает в TickReturnVal значение EActiveTimerReturnType::Stop
505   Записывает в CurrentColorRGB значение CurrentColorHSV.HSVToLinearRGB()
508 Возвращает TickReturnVal
```

<a id="sym-1166694"></a>

## SColorPicker::GenerateInlineColorPickerContent

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 511 · function

```
void SColorPicker::GenerateInlineColorPickerContent()
```

AST · строки 511–561

```
513 Объявляет — TSharedRef<SWidget> AlphaSlider = SNullWidget::NullWidget;
514 Если (bUseAlpha.Get())
516   Записывает в AlphaSlider значение MakeColorSlider(EColorPickerChannels::Alpha)
519 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(ColorWheel, SColorWheel) .SelectedColor(this, &SColorPicker::GetCurrentColor) .ColorWheelBrush(ColorWheelBrush) .Visibility(this, &SColorPicker::HandleColorPickerModeVisibility, EColorPickerModes::Wheel) .OnValueChanged(this, &SColorPicker::HandleColorWheelValueChanged) .OnMouseCaptureBegin(this, &SColorPicker::HandleInteractiveChangeBegin) .OnMouseCaptureEnd(this, &SColorPicker::HandleInteractiveChangeEnd) .PreventThrottling(true) .ProcessMouseMoveImmediate(bOnlyRefreshOnMouseUp || bOnlyRefreshOnOk) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ // saturation slider MakeColorSlider(EColorPickerChannels::Saturation) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ // value slider MakeColorSlider(EColorPickerChannels::Value) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ // Alpha slider AlphaSlider ] ]
```

<a id="sym-1166695"></a>

## SColorPicker::DiscardColor

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 567 · function

```
void SColorPicker::DiscardColor()
```

AST · строки 567–578

```
569 Если (OnColorPickerCancelled.IsBound())
572   Вызывает OnColorPickerCancelled.Execute( OldColor.HSVToLinearRGB() )
574 Иначе
576   Вызывает SetNewTargetColorHSV(OldColor, true)
```

<a id="sym-1166696"></a>

## SColorPicker::SetNewTargetColorHSV

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 581 · function

```
bool SColorPicker::SetNewTargetColorHSV(const FLinearColor & NewValue,bool bForceUpdate)
```

AST · строки 581–587

```
583 Записывает в CurrentColorHSV значение NewValue
584 Записывает в CurrentColorRGB значение NewValue.HSVToLinearRGB().GetClamped(0.0f, FLT_MAX)
586 Возвращает ApplyNewTargetColor(bForceUpdate)
```

<a id="sym-1166697"></a>

## SColorPicker::SetNewTargetColorRGB

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 590 · function

```
bool SColorPicker::SetNewTargetColorRGB(const FLinearColor & NewValue,bool bForceUpdate)
```

AST · строки 590–596

```
592 Записывает в CurrentColorRGB значение NewValue.GetClamped(0.0f, FLT_MAX)
593 Записывает в CurrentColorHSV значение NewValue.LinearRGBToHSV()
595 Возвращает ApplyNewTargetColor(bForceUpdate)
```

<a id="sym-1166698"></a>

## SColorPicker::CreateStandaloneEyeDropperButton

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 599 · function

```
TSharedRef<SButton> SColorPicker::CreateStandaloneEyeDropperButton(const FEyeDropperButtonArgs & InArgs)
```

AST · строки 599–606

```
601 Возвращает SNew(SEyeDropperButton) .OnValueChanged(InArgs.OnValueChanged) .OnBegin(InArgs.OnBegin) .OnComplete(InArgs.OnComplete) .DisplayGamma(InArgs.DisplayGamma)
```

<a id="sym-1166699"></a>

## SColorPicker::ApplyNewTargetColor

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 608 · function

```
bool SColorPicker::ApplyNewTargetColor(bool bForceUpdate)
```

AST · строки 608–627

```
610 Объявляет — bool bUpdated = false;
612 Если ((bForceUpdate || (!bOnlyRefreshOnMouseUp && !bPerfIsTooSlowToUpdate)) && (!bOnlyRefreshOnOk || bColorPickerIsInlineVersion))
614   Объявляет — double StartUpdateTime = FPlatformTime::Seconds();
615   Вызывает UpdateColorPickMouseUp()
616   Объявляет — double EndUpdateTime = FPlatformTime::Seconds();
618   Если (EndUpdateTime - StartUpdateTime > MAX_ALLOWED_UPDATE_TIME)
620     Записывает в bPerfIsTooSlowToUpdate значение true
623   Записывает в bUpdated значение true
626 Возвращает bUpdated
```

<a id="sym-1166700"></a>

## SColorPicker::UpdateColorPickMouseUp

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 630 · function

```
void SColorPicker::UpdateColorPickMouseUp()
```

AST · строки 630–636

```
632 Если (!bOnlyRefreshOnOk || bColorPickerIsInlineVersion)
634   Вызывает UpdateColorPick()
```

<a id="sym-1166701"></a>

## SColorPicker::UpdateColorPick

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 639 · function

```
void SColorPicker::UpdateColorPick()
```

AST · строки 639–648

```
641 Записывает в bPerfIsTooSlowToUpdate значение false
642 Объявляет — FLinearColor OutColor = CurrentColorRGB;
644 Вызывает OnColorCommitted.ExecuteIfBound(OutColor)
647 Вызывает FCoreDelegates::ColorPickerChanged.Broadcast()
```

<a id="sym-1166702"></a>

## SColorPicker::BeginAnimation

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 651 · function

```
void SColorPicker::BeginAnimation(FLinearColor Start,FLinearColor End)
```

AST · строки 651–667

```
653 Записывает в ColorEnd значение End
654 Записывает в ColorBegin значение Start
655 Записывает в CurrentTime значение 0.f
658 Объявляет — float HueDif = FMath::Abs(ColorBegin.R - ColorEnd.R);
659 Если (FMath::Abs(ColorBegin.R + 360.f - ColorEnd.R) < HueDif)
661   Обновляет ColorBegin.R операцией += с 360.f
663 Иначе
663   Если (FMath::Abs(ColorBegin.R - 360.f - ColorEnd.R) < HueDif)
665     Обновляет ColorBegin.R операцией -= с 360.f
```

<a id="sym-1166703"></a>

## SColorPicker::HideSmallTrash

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 670 · function

```
void SColorPicker::HideSmallTrash()
```

AST · строки 670–673

```
671 Пустое тело функции.
```

<a id="sym-1166704"></a>

## SColorPicker::ShowSmallTrash

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 676 · function

```
void SColorPicker::ShowSmallTrash()
```

AST · строки 676–679

```
677 Пустое тело функции.
```

<a id="sym-1166705"></a>

## SColorPicker::CycleMode

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 685 · function

```
void SColorPicker::CycleMode()
```

AST · строки 685–695

```
687 Если (CurrentMode == EColorPickerModes::Spectrum)
689   Записывает в CurrentMode значение EColorPickerModes::Wheel
691 Иначе
693   Записывает в CurrentMode значение EColorPickerModes::Spectrum
```

<a id="sym-1166706"></a>

## SColorPicker::MakeColorSlider

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 699 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SColorPicker::MakeColorSlider(EColorPickerChannels Channel) const
```

AST · строки 699–732

```
701 Объявляет — FText SliderTooltip;
703 Выбор ветви — switch (Channel)
705   Ветка EColorPickerChannels::Red
705     Записывает в SliderTooltip значение LOCTEXT("RedSliderToolTip", "Red")
705     Выходит из ближайшего цикла или switch — break;
706   Ветка EColorPickerChannels::Green
706     Записывает в SliderTooltip значение LOCTEXT("GreenSliderToolTip", "Green")
706     Выходит из ближайшего цикла или switch — break;
707   Ветка EColorPickerChannels::Blue
707     Записывает в SliderTooltip значение LOCTEXT("BlueSliderToolTip", "Blue")
707     Выходит из ближайшего цикла или switch — break;
708   Ветка EColorPickerChannels::Alpha
708     Записывает в SliderTooltip значение LOCTEXT("AlphaSliderToolTip", "Alpha")
708     Выходит из ближайшего цикла или switch — break;
709   Ветка EColorPickerChannels::Hue
709     Записывает в SliderTooltip значение LOCTEXT("HueSliderToolTip", "Hue")
709     Выходит из ближайшего цикла или switch — break;
710   Ветка EColorPickerChannels::Saturation
710     Записывает в SliderTooltip значение LOCTEXT("SaturationSliderToolTip", "Saturation")
710     Выходит из ближайшего цикла или switch — break;
711   Ветка EColorPickerChannels::Value
711     Записывает в SliderTooltip значение LOCTEXT("ValueSliderToolTip", "Value")
711     Выходит из ближайшего цикла или switch — break;
712   Ветка default
713     Возвращает SNullWidget::NullWidget
716 Возвращает SNew(SColorSlider) .Orientation(Orient_Vertical) .ToolTipText(SliderTooltip) .MinSliderValue(0.0f) .MaxSliderValue(Channel == EColorPickerChannels::Hue ? 359.999f : 1.0f) .Delta(Channel == EColorPickerChannels::Hue ? 1.0f : 0.001f) .SupportDynamicSliderMaxValue(Channel == EColorPickerChannels::Hue ? false : true) .HasAlphaBackground(Channel == EColorPickerChannels::Alpha) .UseSRGB(this, &SColorPicker::HandleColorPickerUseSRGB) .GradientColors(this, &SColorPicker::GetGradientColors, Channel) .Value(this, &SColorPicker::HandleColorSpinBoxValue, Channel) .Visibility(this, &SColorPicker::HandleColorPickerModeVisibility, EColorPickerModes::Wheel) .OnBeginSliderMovement(const_cast<SColorPicker*>(this), &SColorPicker::HandleInteractiveChangeBegin) .OnEndSliderMovement(const_cast<SColorPicker*>(this), &SColorPicker::HandleInteractiveChangeEnd) .OnValueChanged(const_cast<SColorPicker*>(this), &SColorPicker::HandleColorSpinBoxValueChanged, Channel) .PreventThrottling(true)
```

<a id="sym-1166707"></a>

## SColorPicker::MakeColorSpinBox

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 735 · function

```
TSharedRef<SWidget> SColorPicker::MakeColorSpinBox(EColorPickerChannels Channel) const
```

AST · строки 735–814

```
737 Если ((Channel == EColorPickerChannels::Alpha) && !bUseAlpha.Get())
739   Возвращает SNullWidget::NullWidget
742 Объявляет — const float HDRMaxValue = bClampValue ? 1.f : FLT_MAX;
744 Объявляет — float MaxValue;
745 Объявляет — FText SliderLabel;
746 Объявляет — FText SliderTooltip;
748 Выбор ветви — switch (Channel)
750   Ветка EColorPickerChannels::Red
751     Записывает в MaxValue значение HDRMaxValue
752     Записывает в SliderLabel значение LOCTEXT("RedSliderLabel", "R")
753     Записывает в SliderTooltip значение LOCTEXT("RedSliderToolTip", "Red")
754     Выходит из ближайшего цикла или switch — break;
756   Ветка EColorPickerChannels::Green
757     Записывает в MaxValue значение HDRMaxValue
758     Записывает в SliderLabel значение LOCTEXT("GreenSliderLabel", "G")
759     Записывает в SliderTooltip значение LOCTEXT("GreenSliderToolTip", "Green")
760     Выходит из ближайшего цикла или switch — break;
762   Ветка EColorPickerChannels::Blue
763     Записывает в MaxValue значение HDRMaxValue
764     Записывает в SliderLabel значение LOCTEXT("BlueSliderLabel", "B")
765     Записывает в SliderTooltip значение LOCTEXT("BlueSliderToolTip", "Blue")
766     Выходит из ближайшего цикла или switch — break;
768   Ветка EColorPickerChannels::Alpha
769     Записывает в MaxValue значение HDRMaxValue
770     Записывает в SliderLabel значение LOCTEXT("AlphaSliderLabel", "A")
771     Записывает в SliderTooltip значение LOCTEXT("AlphaSliderToolTip", "Alpha")
772     Выходит из ближайшего цикла или switch — break;
774   Ветка EColorPickerChannels::Hue
775     Записывает в MaxValue значение HDRMaxValue
776     Записывает в SliderLabel значение LOCTEXT("HueSliderLabel", "H")
777     Записывает в SliderTooltip значение LOCTEXT("HueSliderToolTip", "Hue")
778     Выходит из ближайшего цикла или switch — break;
780   Ветка EColorPickerChannels::Saturation
781     Записывает в MaxValue значение HDRMaxValue
782     Записывает в SliderLabel значение LOCTEXT("SaturationSliderLabel", "S")
783     Записывает в SliderTooltip значение LOCTEXT("SaturationSliderToolTip", "Saturation")
784     Выходит из ближайшего цикла или switch — break;
786   Ветка EColorPickerChannels::Value
787     Записывает в MaxValue значение HDRMaxValue
788     Записывает в SliderLabel значение LOCTEXT("ValueSliderLabel", "V")
789     Записывает в SliderTooltip значение LOCTEXT("ValueSliderToolTip", "Value")
790     Выходит из ближайшего цикла или switch — break;
792   Ветка default
793     Возвращает SNullWidget::NullWidget
796 Возвращает SNew(SColorSlider) .Label(SliderLabel) .ToolTipText(SliderTooltip) .MinSpinBoxValue(0.0f) .MaxSpinBoxValue(MaxValue) .MinSliderValue(0.0f) .MaxSliderValue(Channel == EColorPickerChannels::Hue ? 359.999f : 1.0f) .Delta(Channel == EColorPickerChannels::Hue ? 1.0f : 0.001f) .SupportDynamicSliderMaxValue(Channel == EColorPickerChannels::Hue ? false : true) .HasAlphaBackground(Channel == EColorPickerChannels::Alpha) .UseSRGB(this, &SColorPicker::HandleColorPickerUseSRGB) .GradientColors(this, &SColorPicker::GetGradientColors, Channel) .Value(this, &SColorPicker::HandleColorSpinBoxValue, Channel) .OnBeginSliderMovement(const_cast<SColorPicker*>(this), &SColorPicker::HandleInteractiveChangeBegin) .OnEndSliderMovement(const_cast<SColorPicker*>(this), &SColorPicker::HandleInteractiveChangeEnd) .OnBeginSpinBoxMovement(const_cast<SColorPicker*>(this), &SColorPicker::HandleInteractiveChangeBegin) .OnEndSpinBoxMovement(const_cast<SColorPicker*>(this), &SColorPicker::HandleInteractiveChangeEnd) .OnValueChanged(const_cast<SColorPicker*>(this), &SColorPicker::HandleColorSpinBoxValueChanged, Channel)
```

<a id="sym-1166708"></a>

## SColorPicker::MakeColorPreviewBox

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 817 · function

```
TSharedRef<SWidget> SColorPicker::MakeColorPreviewBox() const
```

AST · строки 817–899

```
819 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SOverlay) + SOverlay::Slot() [ // new color (alpha) SNew(SColorBlock) .ColorIsHSV(true) .ShowBackgroundForAlpha(true) .AlphaDisplayMode(SharedThis(this), &SColorPicker::HandleColorPreviewAlphaMode) .Color(this, &SColorPicker::GetCurrentColor) .ToolTipText(LOCTEXT("NewColorBlockToolTip", "Preview of the currently selected color")) .UseSRGB(SharedThis(this), &SColorPicker::HandleColorPickerUseSRGB) .Size(FVector2D(106.0, 32.0)) .CornerRadius(FVector4(4.0, 4.0, 4.0, 4.0)) ] + SOverlay::Slot() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "ColorPicker.ColorPreviewButton") .OnClicked(const_cast<SColorPicker*>(this), &SColorPicker::HandleNewColorPreviewClicked) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("NewColorButtonToolTip", "Add the currently selected color to the current color theme")) .Visibility(this, &SColorPicker::HandleColorPreviewButtonVisibility) .OnHovered(const_cast<SColorPicker*>(this), &SColorPicker::SetNewColorPreviewImageVisibility, EVisibility::Visible) .OnUnhovered(const_cast<SColorPicker*>(this), &SColorPicker::SetNewColorPreviewImageVisibility, EVisibility::Hidden) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Plus")) .Visibility(const_cast<SColorPicker*>(this), &SColorPicker::GetNewColorPreviewImageVisibility) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ SNew(SOverlay) + SOverlay::Slot() [ // Old color SNew(SColorBlock) .ColorIsHSV(true) .ShowBackgroundForAlpha(true) .AlphaDisplayMode(SharedThis(this), &SColorPicker::HandleColorPreviewAlphaMode) .Color(OldColor) .ToolTipText(LOCTEXT("OldColorBlockToolTip", "Preview of the previously selected color")) .UseSRGB(SharedThis(this), &SColorPicker::HandleColorPickerUseSRGB) .Size(FVector2D(106.0, 32.0)) .CornerRadius(FVector4(4.0, 4.0, 4.0, 4.0)) ] + SOverlay::Slot() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "ColorPicker.ColorPreviewButton") .OnClicked(const_cast<SColorPicker*>(this), &SColorPicker::HandleOldColorPreviewClicked) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("OldColorButtonToolTip", "Add the previously selected color to the current color theme")) .Visibility(this, &SColorPicker::HandleColorPreviewButtonVisibility) .OnHovered(const_cast<SColorPicker*>(this), &SColorPicker::SetOldColorPreviewImageVisibility, EVisibility::Visible) .OnUnhovered(const_cast<SColorPicker*>(this), &SColorPicker::SetOldColorPreviewImageVisibility, EVisibility::Hidden) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Plus")) .Visibility(const_cast<SColorPicker*>(this), &SColorPicker::GetOldColorPreviewImageVisibility) ] ] ]
```

<a id="sym-1166709"></a>

## SColorPicker::GetGradientEndColor

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 906 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FLinearColor SColorPicker::GetGradientEndColor(EColorPickerChannels Channel) const
```

AST · строки 906–918

```
908 Выбор ветви — switch (Channel)
910   Ветка EColorPickerChannels::Red
910     Возвращает FLinearColor::Red
911   Ветка EColorPickerChannels::Green
911     Возвращает FLinearColor::Green
912   Ветка EColorPickerChannels::Blue
912     Возвращает FLinearColor::Blue
913   Ветка EColorPickerChannels::Alpha
913     Возвращает FLinearColor(CurrentColorHSV.R, CurrentColorHSV.G, CurrentColorHSV.B, 1.0f).HSVToLinearRGB()
914   Ветка EColorPickerChannels::Saturation
914     Возвращает FLinearColor(CurrentColorHSV.R, 1.0f, 1.0f, 1.0f).HSVToLinearRGB()
915   Ветка EColorPickerChannels::Value
915     Возвращает FLinearColor(CurrentColorHSV.R, CurrentColorHSV.G, 1.0f, 1.0f).HSVToLinearRGB()
916   Ветка default
916     Возвращает FLinearColor()
```

<a id="sym-1166710"></a>

## SColorPicker::GetGradientStartColor

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 921 · function

```
FLinearColor SColorPicker::GetGradientStartColor(EColorPickerChannels Channel) const
```

AST · строки 921–933

```
923 Выбор ветви — switch (Channel)
925   Ветка EColorPickerChannels::Red
925     Возвращает FLinearColor::Black
926   Ветка EColorPickerChannels::Green
926     Возвращает FLinearColor::Black
927   Ветка EColorPickerChannels::Blue
927     Возвращает FLinearColor::Black
928   Ветка EColorPickerChannels::Alpha
928     Возвращает FLinearColor::Transparent
929   Ветка EColorPickerChannels::Saturation
929     Возвращает FLinearColor(CurrentColorHSV.R, 0.0f, 1.0f, 1.0f).HSVToLinearRGB()
930   Ветка EColorPickerChannels::Value
930     Возвращает FLinearColor(CurrentColorHSV.R, CurrentColorHSV.G, 0.0f, 1.0f).HSVToLinearRGB()
931   Ветка default
931     Возвращает FLinearColor()
```

<a id="sym-1166711"></a>

## SColorPicker::GetGradientColors

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 935 · function

```
TArray<FLinearColor> SColorPicker::GetGradientColors(EColorPickerChannels Channel) const
```

AST · строки 935–959

```
937 Объявляет — TArray<FLinearColor> Colors;
938 Если (Channel == EColorPickerChannels::Hue)
940   Цикл — for (int32 i = 0; i < 10; ++i)
942     Вызывает Colors.Add(FLinearColor((i % 9) * 40.f, 1.f, 1.f).HSVToLinearRGB())
945 Иначе
947   Объявляет — const FLinearColor StartColor = GetGradientStartColor(Channel);
948   Объявляет — const FLinearColor EndColor = GetGradientEndColor(Channel);
950   Объявляет — constexpr int32 NumSteps = 10;
951   Объявляет — constexpr float StepSize = 1.0f / NumSteps;
952   Цикл — for (int32 Step = 0; Step <= NumSteps; ++Step)
954     Объявляет — const float Alpha = Step * StepSize;
955     Вызывает Colors.Add(FMath::Lerp(StartColor, EndColor, Alpha))
958 Возвращает Colors
```

<a id="sym-1166712"></a>

## SColorPicker::HandleColorPreviewAlphaMode

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 962 · function

```
EColorBlockAlphaDisplayMode SColorPicker::HandleColorPreviewAlphaMode() const
```

AST · строки 962–965

```
964 Возвращает bUseAlpha.Get() ? EColorBlockAlphaDisplayMode::SeparateReverse : EColorBlockAlphaDisplayMode::Ignore
```

<a id="sym-1166713"></a>

## SColorPicker::HandleCancelButtonClicked

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 968 · function

```
FReply SColorPicker::HandleCancelButtonClicked()
```

AST · строки 968–983

```
970 Записывает в bClosedViaOkOrCancel значение true
972 Вызывает DiscardColor()
973 Если (SColorPicker::OnColorPickerDestroyOverride.IsBound())
975   Вызывает SColorPicker::OnColorPickerDestroyOverride.Execute()
977 Иначе
979   Вызывает ParentWindowPtr.Pin()->RequestDestroyWindow()
982 Возвращает FReply::Handled()
```

<a id="sym-1166714"></a>

## SColorPicker::HandleColorPickerModeVisibility

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 986 · function

```
EVisibility SColorPicker::HandleColorPickerModeVisibility(EColorPickerModes Mode) const
```

AST · строки 986–989

```
988 Возвращает (CurrentMode == Mode) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1166715"></a>

## SColorPicker::HandleThemesPanelVisibility

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 992 · function

```
EVisibility SColorPicker::HandleThemesPanelVisibility() const
```

Выбирает возвращаемое выражение по условию bIsThemePanelVisible. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 992–995

```
994 Возвращает bIsThemePanelVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1166716"></a>

## SColorPicker::GetColorThemePanelToolTipText

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 997 · function

```
FText SColorPicker::GetColorThemePanelToolTipText() const
```

AST · строки 997–1000

```
999 Возвращает (CurrentThemeBar->IsRecentsThemeActive()) ? LOCTEXT("RecentsThemeToolTipText", "Recently used colors") : LOCTEXT("ColorThemeToolTipText", "Current Color Theme")
```

<a id="sym-1166717"></a>

## SColorPicker::HandleThemePanelButtonImageBrush

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1002 · function

```
const FSlateBrush * SColorPicker::HandleThemePanelButtonImageBrush() const
```

AST · строки 1002–1005

```
1004 Возвращает bIsThemePanelVisible ? FAppStyle::Get().GetBrush("ColorPicker.ColorThemes") : FAppStyle::Get().GetBrush("ColorPicker.ColorThemesOff")
```

<a id="sym-1166718"></a>

## SColorPicker::HandleThemeBarColorSelected

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1007 · function

```
void SColorPicker::HandleThemeBarColorSelected(FLinearColor NewValue)
```

AST · строки 1007–1017

```
1010 Если (!bUseAlpha.Get())
1012   Записывает в NewValue.A значение 1.0f
1015 Вызывает BeginAnimation(CurrentColorHSV, NewValue)
1016 Вызывает SetNewTargetColorHSV(NewValue, true)
```

<a id="sym-1166719"></a>

## SColorPicker::HandleColorSliderEndColor

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1020 · function

```
FLinearColor SColorPicker::HandleColorSliderEndColor(EColorPickerChannels Channel) const
```

AST · строки 1020–1032

```
1022 Выбор ветви — switch (Channel)
1024   Ветка EColorPickerChannels::Red
1024     Возвращает FLinearColor(0.0f, 0.0f, 0.0f, 1.0f)
1025   Ветка EColorPickerChannels::Green
1025     Возвращает FLinearColor(0.0f, 0.0f, 0.0f, 1.0f)
1026   Ветка EColorPickerChannels::Blue
1026     Возвращает FLinearColor(0.0f, 0.0f, 0.0f, 1.0f)
1027   Ветка EColorPickerChannels::Alpha
1027     Возвращает FLinearColor(CurrentColorRGB.R, CurrentColorRGB.G, CurrentColorRGB.B, 0.0f)
1028   Ветка EColorPickerChannels::Saturation
1028     Возвращает FLinearColor(CurrentColorHSV.R, 0.0f, 1.0f, 1.0f).HSVToLinearRGB()
1029   Ветка EColorPickerChannels::Value
1029     Возвращает FLinearColor(CurrentColorHSV.R, CurrentColorHSV.G, 0.0f, 1.0f).HSVToLinearRGB()
1030   Ветка default
1030     Возвращает FLinearColor()
```

<a id="sym-1166720"></a>

## SColorPicker::HandleColorSliderStartColor

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1035 · function

```
FLinearColor SColorPicker::HandleColorSliderStartColor(EColorPickerChannels Channel) const
```

AST · строки 1035–1047

```
1037 Выбор ветви — switch (Channel)
1039   Ветка EColorPickerChannels::Red
1039     Возвращает FLinearColor(1.0f, 0.0f, 0.0f, 1.0f)
1040   Ветка EColorPickerChannels::Green
1040     Возвращает FLinearColor(0.0f, 1.0f, 0.0f, 1.0f)
1041   Ветка EColorPickerChannels::Blue
1041     Возвращает FLinearColor(0.0f, 0.0f, 1.0f, 1.0f)
1042   Ветка EColorPickerChannels::Alpha
1042     Возвращает FLinearColor(CurrentColorRGB.R, CurrentColorRGB.G, CurrentColorRGB.B, 1.0f)
1043   Ветка EColorPickerChannels::Saturation
1043     Возвращает FLinearColor(CurrentColorHSV.R, 1.0f, 1.0f, 1.0f).HSVToLinearRGB()
1044   Ветка EColorPickerChannels::Value
1044     Возвращает FLinearColor(CurrentColorHSV.R, CurrentColorHSV.G, 1.0f, 1.0f).HSVToLinearRGB()
1045   Ветка default
1045     Возвращает FLinearColor()
```

<a id="sym-1166721"></a>

## SColorPicker::HandleColorWheelValueChanged

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1050 · function

```
void SColorPicker::HandleColorWheelValueChanged(FLinearColor NewValue)
```

AST · строки 1050–1062

```
1053 Если (FMath::IsNearlyZero(NewValue.B))
1055   Записывает в NewValue.B значение 1.0f
1057 Если (!bUseAlpha.Get() || FMath::IsNearlyZero(NewValue.A))
1059   Записывает в NewValue.A значение 1.0f
1061 Вызывает SetNewTargetColorHSV(NewValue)
```

<a id="sym-1166722"></a>

## SColorPicker::HandleColorSpectrumValueChanged

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1065 · function

```
void SColorPicker::HandleColorSpectrumValueChanged(FLinearColor NewValue)
```

Передаёт управление SetNewTargetColorHSV с аргументами NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 1065–1068

```
1067 Вызывает SetNewTargetColorHSV(NewValue)
```

<a id="sym-1166723"></a>

## SColorPicker::HandleColorSpinBoxValue

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1071 · function

```
float SColorPicker::HandleColorSpinBoxValue(EColorPickerChannels Channel) const
```

AST · строки 1071–1084

```
1073 Выбор ветви — switch (Channel)
1075   Ветка EColorPickerChannels::Red
1075     Возвращает CurrentColorRGB.R
1076   Ветка EColorPickerChannels::Green
1076     Возвращает CurrentColorRGB.G
1077   Ветка EColorPickerChannels::Blue
1077     Возвращает CurrentColorRGB.B
1078   Ветка EColorPickerChannels::Alpha
1078     Возвращает CurrentColorRGB.A
1079   Ветка EColorPickerChannels::Hue
1079     Возвращает CurrentColorHSV.R
1080   Ветка EColorPickerChannels::Saturation
1080     Возвращает CurrentColorHSV.G
1081   Ветка EColorPickerChannels::Value
1081     Возвращает CurrentColorHSV.B
1082   Ветка default
1082     Возвращает 0.0f
```

<a id="sym-1166724"></a>

## SColorPicker::HandleColorSpinBoxValueChanged

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1087 · function

```
void SColorPicker::HandleColorSpinBoxValueChanged(float NewValue,EColorPickerChannels Channel)
```

AST · строки 1087–1122

```
1089 Объявляет — int32 ComponentIndex;
1090 Объявляет — bool IsHSV = false;
1092 Выбор ветви — switch (Channel)
1094   Ветка EColorPickerChannels::Red
1094     Записывает в ComponentIndex значение 0
1094     Выходит из ближайшего цикла или switch — break;
1095   Ветка EColorPickerChannels::Green
1095     Записывает в ComponentIndex значение 1
1095     Выходит из ближайшего цикла или switch — break;
1096   Ветка EColorPickerChannels::Blue
1096     Записывает в ComponentIndex значение 2
1096     Выходит из ближайшего цикла или switch — break;
1097   Ветка EColorPickerChannels::Alpha
1097     Записывает в ComponentIndex значение 3
1097     Выходит из ближайшего цикла или switch — break;
1098   Ветка EColorPickerChannels::Hue
1098     Записывает в ComponentIndex значение 0
1098     Записывает в IsHSV значение true
1098     Записывает в NewValue значение FMath::Modulo(NewValue, 360.0f)
1098     Выходит из ближайшего цикла или switch — break;
1099   Ветка EColorPickerChannels::Saturation
1099     Записывает в ComponentIndex значение 1
1099     Записывает в IsHSV значение true
1099     Выходит из ближайшего цикла или switch — break;
1100   Ветка EColorPickerChannels::Value
1100     Записывает в ComponentIndex значение 2
1100     Записывает в IsHSV значение true
1100     Выходит из ближайшего цикла или switch — break;
1101   Ветка default
1102     Завершает вызов без значения
1105 Объявляет — FLinearColor& NewColor = IsHSV ? CurrentColorHSV : CurrentColorRGB;
1107 Если (FMath::IsNearlyEqual(NewValue, NewColor.Component(ComponentIndex), KINDA_SMALL_NUMBER))
1109   Завершает вызов без значения
1112 Записывает в NewColor.Component(ComponentIndex) значение NewValue
1114 Если (IsHSV)
1116   Вызывает SetNewTargetColorHSV(NewColor, !bIsInteractive)
1118 Иначе
1120   Вызывает SetNewTargetColorRGB(NewColor, !bIsInteractive)
```

<a id="sym-1166725"></a>

## SColorPicker::HandleEyeDropperButtonBegin

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1124 · function

```
void SColorPicker::HandleEyeDropperButtonBegin()
```

AST · строки 1124–1132

```
1126 Если (ColorWheel)
1128   Вызывает ColorWheel->ShowSelector(false)
1131 Вызывает HandleInteractiveChangeBegin()
```

<a id="sym-1166726"></a>

## SColorPicker::HandleEyeDropperButtonComplete

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1134 · function

```
void SColorPicker::HandleEyeDropperButtonComplete(bool bCancelled)
```

AST · строки 1134–1154

```
1136 Если (ColorWheel)
1138   Вызывает ColorWheel->ShowSelector(true)
1141 Записывает в bIsInteractive значение false
1143 Если (bCancelled)
1145   Вызывает SetNewTargetColorHSV(OldColor, true)
1148 Если (bOnlyRefreshOnMouseUp || bPerfIsTooSlowToUpdate)
1150   Вызывает UpdateColorPick()
1153 Вызывает OnInteractivePickEnd.ExecuteIfBound()
```

<a id="sym-1166727"></a>

## SColorPicker::HandleHexBoxText

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1157 · function

```
FText SColorPicker::HandleHexBoxText() const
```

AST · строки 1157–1161

```
1159 Объявляет — const bool bSRGB = (HexMode == EColorPickerHexMode::SRGB);
1160 Возвращает FText::FromString(CurrentColorRGB.ToFColor(bSRGB).ToHex())
```

<a id="sym-1166728"></a>

## SColorPicker::HandleHexInputTextCommitted

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1164 · function

```
void SColorPicker::HandleHexInputTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

AST · строки 1164–1183

```
1166 Если (!Text.IsEmpty() && ((CommitType == ETextCommit::OnEnter) || (CommitType == ETextCommit::OnUserMovedFocus)))
1168   Объявляет — FColor Color = FColor::FromHex(Text.ToString());
1169   Объявляет — float Red = Color.R / 255.0f;
1170   Объявляет — float Green = Color.G / 255.0f;
1171   Объявляет — float Blue = Color.B / 255.0f;
1172   Объявляет — float Alpha = Color.A / 255.0f;
1174   Если (HexMode == EColorPickerHexMode::SRGB)
1176     Записывает в Red значение Red <= 0.04045f ? Red / 12.92f : FMath::Pow((Red + 0.055f) / 1.055f, 2.4f)
1177     Записывает в Green значение Green <= 0.04045f ? Green / 12.92f : FMath::Pow((Green + 0.055f) / 1.055f, 2.4f)
1178     Записывает в Blue значение Blue <= 0.04045f ? Blue / 12.92f : FMath::Pow((Blue + 0.055f) / 1.055f, 2.4f)
1181   Вызывает SetNewTargetColorRGB(FLinearColor(Red, Green, Blue, Alpha), false)
```

<a id="sym-1166729"></a>

## SColorPicker::MakeHexModeMenu

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1186 · function

```
TSharedRef<SWidget> SColorPicker::MakeHexModeMenu()
```

AST · строки 1186–1219

```
1188 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
1190 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("HexMenuText_SRGB", "Hex sRGB"), LOCTEXT("HexMenuToolTip_SRGB", "Represents the color being created using sRGB encoding.\n" "This format matches the hex color values typically used in web development and image editing software."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SColorPicker::OnHexModeSelected, EColorPickerHexMode::SRGB), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return HexMode == EColorPickerHexMode::SRGB; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
1204 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("HexMenuText_Linear", "Hex Linear"), LOCTEXT("HexMenuToolTip_Linear", "Represents the color being created using linear color values.\n" "Note that linear hex values have less precision for darker colors."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SColorPicker::OnHexModeSelected, EColorPickerHexMode::Linear), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return HexMode == EColorPickerHexMode::Linear; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
1218 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1166730"></a>

## SColorPicker::MakeHexModeMenu::__anondbbc2fa80102

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1198 · function

```
SColorPicker::MakeHexModeMenu::__anondbbc2fa80102()
```

Лямбда AST · строки 1198–1198

```
1198 Захват лямбды — [this]
1198 Возвращает HexMode == EColorPickerHexMode::SRGB
```

<a id="sym-1166731"></a>

## SColorPicker::MakeHexModeMenu::__anondbbc2fa80202

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1212 · function

```
SColorPicker::MakeHexModeMenu::__anondbbc2fa80202()
```

Лямбда AST · строки 1212–1212

```
1212 Захват лямбды — [this]
1212 Возвращает HexMode == EColorPickerHexMode::Linear
```

<a id="sym-1166732"></a>

## SColorPicker::HandleHexModeButtonText

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1221 · function

```
FText SColorPicker::HandleHexModeButtonText() const
```

AST · строки 1221–1233

```
1223 Если (HexMode == EColorPickerHexMode::SRGB)
1225   Возвращает LOCTEXT("HexMenuText_SRGB", "Hex sRGB")
1227 Иначе
1227   Если (HexMode == EColorPickerHexMode::Linear)
1229     Возвращает LOCTEXT("HexMenuText_Linear", "Hex Linear")
1232 Возвращает FText::GetEmpty()
```

<a id="sym-1166733"></a>

## SColorPicker::OnHexModeSelected

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1235 · function

```
void SColorPicker::OnHexModeSelected(EColorPickerHexMode InHexMode)
```

AST · строки 1235–1243

```
1237 Записывает в HexMode значение InHexMode
1239 Если (FPaths::FileExists(GEditorPerProjectIni))
1241   Вызывает GConfig->SetBool(TEXT("ColorPickerUI"), TEXT("bHexSRGB"), HexMode == EColorPickerHexMode::SRGB, GEditorPerProjectIni)
```

<a id="sym-1166734"></a>

## SColorPicker::HandleHSVColorChanged

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1246 · function

```
void SColorPicker::HandleHSVColorChanged(FLinearColor NewValue)
```

Передаёт управление SetNewTargetColorHSV с аргументами NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 1246–1249

```
1248 Вызывает SetNewTargetColorHSV(NewValue)
```

<a id="sym-1166735"></a>

## SColorPicker::HandleInteractiveChangeBegin

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1252 · function

```
void SColorPicker::HandleInteractiveChangeBegin()
```

AST · строки 1252–1261

```
1254 Если ( bIsInteractive && OnInteractivePickEnd.IsBound() )
1256   Вызывает OnInteractivePickEnd.Execute()
1259 Вызывает OnInteractivePickBegin.ExecuteIfBound()
1260 Записывает в bIsInteractive значение true
```

<a id="sym-1166736"></a>

## SColorPicker::HandleInteractiveChangeEnd

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1264 · function

```
void SColorPicker::HandleInteractiveChangeEnd()
```

Передаёт управление HandleInteractiveChangeEnd с аргументами 0.0f. Сам вызов записан как отдельная инструкция.

AST · строки 1264–1267

```
1266 Вызывает HandleInteractiveChangeEnd(0.0f)
```

<a id="sym-1166737"></a>

## SColorPicker::HandleInteractiveChangeEnd

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1270 · function

```
void SColorPicker::HandleInteractiveChangeEnd(float NewValue)
```

AST · строки 1270–1276

```
1272 Записывает в bIsInteractive значение false
1274 Вызывает UpdateColorPickMouseUp()
1275 Вызывает OnInteractivePickEnd.ExecuteIfBound()
```

<a id="sym-1166738"></a>

## SColorPicker::HandleColorAreaMouseDown

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1279 · function

```
FReply SColorPicker::HandleColorAreaMouseDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1279–1289

```
1281 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
1283   Вызывает CycleMode()
1285   Возвращает FReply::Handled()
1288 Возвращает FReply::Unhandled()
```

<a id="sym-1166739"></a>

## SColorPicker::HandleColorPickerModeButtonClicked

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1292 · function

```
FReply SColorPicker::HandleColorPickerModeButtonClicked()
```

AST · строки 1292–1302

```
1294 Вызывает CycleMode()
1296 Если (FPaths::FileExists(GEditorPerProjectIni))
1298   Вызывает GConfig->SetBool(TEXT("ColorPickerUI"), TEXT("bWheelMode"), CurrentMode == EColorPickerModes::Wheel, GEditorPerProjectIni)
1301 Возвращает FReply::Handled()
```

<a id="sym-1166740"></a>

## SColorPicker::HandleColorPreviewButtonVisibility

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1305 · function

```
EVisibility SColorPicker::HandleColorPreviewButtonVisibility() const
```

AST · строки 1305–1308

```
1307 Возвращает CurrentThemeBar->IsRecentsThemeActive() ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-1166741"></a>

## SColorPicker::SetNewColorPreviewImageVisibility

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1311 · function

```
void SColorPicker::SetNewColorPreviewImageVisibility(EVisibility InButtonVisibility)
```

Выполняет присваивание NewColorPreviewImageVisibility из InButtonVisibility. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1311–1314

```
1313 Записывает в NewColorPreviewImageVisibility значение InButtonVisibility
```

<a id="sym-1166742"></a>

## SColorPicker::SetOldColorPreviewImageVisibility

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1317 · function

```
void SColorPicker::SetOldColorPreviewImageVisibility(EVisibility InButtonVisibility)
```

Выполняет присваивание OldColorPreviewImageVisibility из InButtonVisibility. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1317–1320

```
1319 Записывает в OldColorPreviewImageVisibility значение InButtonVisibility
```

<a id="sym-1166743"></a>

## SColorPicker::GetNewColorPreviewImageVisibility

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1323 · function

```
EVisibility SColorPicker::GetNewColorPreviewImageVisibility() const
```

AST · строки 1323–1326

```
1325 Возвращает NewColorPreviewImageVisibility
```

<a id="sym-1166744"></a>

## SColorPicker::GetOldColorPreviewImageVisibility

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1329 · function

```
EVisibility SColorPicker::GetOldColorPreviewImageVisibility() const
```

AST · строки 1329–1332

```
1331 Возвращает OldColorPreviewImageVisibility
```

<a id="sym-1166745"></a>

## SColorPicker::HandleNewColorPreviewClicked

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1335 · function

```
FReply SColorPicker::HandleNewColorPreviewClicked()
```

AST · строки 1335–1339

```
1337 Вызывает CurrentThemeBar->AddNewColorBlock(CurrentColorHSV, 0)
1338 Возвращает FReply::Handled()
```

<a id="sym-1166746"></a>

## SColorPicker::HandleOldColorPreviewClicked

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1342 · function

```
FReply SColorPicker::HandleOldColorPreviewClicked()
```

AST · строки 1342–1346

```
1344 Вызывает CurrentThemeBar->AddNewColorBlock(OldColor, 0)
1345 Возвращает FReply::Handled()
```

<a id="sym-1166747"></a>

## SColorPicker::ToggleThemePanelVisibility

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1349 · function

```
FReply SColorPicker::ToggleThemePanelVisibility()
```

AST · строки 1349–1359

```
1351 Записывает в bIsThemePanelVisible значение !bIsThemePanelVisible
1353 Если (FPaths::FileExists(GEditorPerProjectIni))
1355   Вызывает GConfig->SetBool(TEXT("ColorPickerUI"), TEXT("bIsThemePanelVisible"), bIsThemePanelVisible, GEditorPerProjectIni)
1358 Возвращает FReply::Handled()
```

<a id="sym-1166748"></a>

## SColorPicker::HandleOkButtonClicked

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1362 · function

```
FReply SColorPicker::HandleOkButtonClicked()
```

AST · строки 1362–1382

```
1364 Записывает в bClosedViaOkOrCancel значение true
1366 Вызывает UpdateColorPick()
1368 Если (OldColor != CurrentColorHSV)
1370   Вызывает CurrentThemeBar->AddToRecents(CurrentColorHSV)
1373 Если (SColorPicker::OnColorPickerDestroyOverride.IsBound())
1375   Вызывает SColorPicker::OnColorPickerDestroyOverride.Execute()
1377 Иначе
1379   Вызывает ParentWindowPtr.Pin()->RequestDestroyWindow()
1381 Возвращает FReply::Handled()
```

<a id="sym-1166749"></a>

## SColorPicker::HandleColorPickerUseSRGB

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1385 · function

```
bool SColorPicker::HandleColorPickerUseSRGB() const
```

AST · строки 1385–1388

```
1387 Возвращает bUseSRGB
```

<a id="sym-1166750"></a>

## SColorPicker::HandleParentWindowClosed

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1391 · function

```
void SColorPicker::HandleParentWindowClosed(const TSharedRef<SWindow> & Window)
```

AST · строки 1391–1413

```
1393 Вызывает check(Window == ParentWindowPtr.Pin())
1396 Если ( bIsInteractive && OnInteractivePickEnd.IsBound() )
1398   Вызывает OnInteractivePickEnd.Execute()
1399   Записывает в bIsInteractive значение false
1403 Если (!bClosedViaOkOrCancel && bOnlyRefreshOnOk)
1405   Вызывает DiscardColor()
1409 Если (OnColorPickerWindowClosed.IsBound())
1411   Вызывает OnColorPickerWindowClosed.Execute(Window)
```

<a id="sym-1166751"></a>

## SColorPicker::HandleRGBColorChanged

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1416 · function

```
void SColorPicker::HandleRGBColorChanged(FLinearColor NewValue)
```

Передаёт управление SetNewTargetColorRGB с аргументами NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 1416–1419

```
1418 Вызывает SetNewTargetColorRGB(NewValue)
```

<a id="sym-1166752"></a>

## SColorPicker::HandleSRGBCheckBoxCheckStateChanged

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1422 · function

```
void SColorPicker::HandleSRGBCheckBoxCheckStateChanged(ECheckBoxState InIsChecked)
```

AST · строки 1422–1430

```
1424 Записывает в bUseSRGB значение (InIsChecked == ECheckBoxState::Checked)
1426 Если (FPaths::FileExists(GEditorPerProjectIni))
1428   Вызывает GConfig->SetBool(TEXT("ColorPickerUI"), TEXT("bSRGBEnabled"), bUseSRGB, GEditorPerProjectIni)
```

<a id="sym-1166753"></a>

## SColorPicker::HandleSRGBCheckBoxIsChecked

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1433 · function

```
ECheckBoxState SColorPicker::HandleSRGBCheckBoxIsChecked() const
```

Выбирает возвращаемое выражение по условию bUseSRGB. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 1433–1436

```
1435 Возвращает bUseSRGB ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1166754"></a>

## GetColorPicker

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1451 · function

```
TSharedPtr<SColorPicker> GetColorPicker()
```

AST · строки 1451–1461

```
1453 Если (GlobalColorPicker.IsValid())
1455   Возвращает GlobalColorPicker.Pin()
1457 Иначе
1459   Возвращает nullptr
```

<a id="sym-1166755"></a>

## OpenColorPicker

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1463 · function

```
bool OpenColorPicker(const FColorPickerArgs & Args)
```

AST · строки 1463–1585

```
1465 Вызывает DestroyColorPicker()
1466 Объявляет — bool Result = false;
1469 Ветка препроцессора — #if PLATFORM_DESKTOP
1470   Объявляет — FLinearColor OldColor = Args.InitialColor;
1471   Вызывает ensureMsgf(Args.OnColorCommitted.IsBound(), TEXT("OnColorCommitted should be bound to set the color."))
1474   Объявляет — const FVector2D CursorPos = FSlateApplication::Get().GetCursorPos();
1475   Объявляет — const FSlateRect Anchor(CursorPos.X, CursorPos.Y, CursorPos.X, CursorPos.Y);
1479   Объявляет — const FVector2D PaddingForColorTheme = FVector2D(0, 130);
1480   Объявляет — const FVector2D WindowSizeEstimate = SColorPicker::DEFAULT_WINDOW_SIZE + PaddingForColorTheme;
1481   Объявляет — const FVector2D AdjustedSummonLocation = FSlateApplication::Get().CalculatePopupWindowPosition( Anchor, WindowSizeEstimate, true, FVector2D::ZeroVector, Orient_Horizontal );
1484   Объявляет — const bool bOverrideNonModalCreation = (SColorPicker::OnColorPickerNonModalCreateOverride.IsBound() && !Args.bIsModal);
1486   Объявляет — TSharedPtr<SWindow> Window = nullptr;
1487   Объявляет — TSharedRef<SBorder> WindowContent = SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(FMargin(16.0f, 16.0f));
1491   Объявляет — bool bNeedToAddWindow = true;
1492   Если (!bOverrideNonModalCreation)
1494     Если (Args.bOpenAsMenu && !Args.bIsModal && Args.ParentWidget.IsValid())
1496       Записывает в Window значение FSlateApplication::Get().PushMenu( Args.ParentWidget.ToSharedRef(), FWidgetPath(), WindowContent, AdjustedSummonLocation, FPopupTransitionEffect(FPopupTransitionEffect::None), false, FVector2D(0.f,0.f), EPopupMethod::CreateNewWindow, false)->GetOwnedWindow()
1507       Записывает в bNeedToAddWindow значение false
1509     Иначе
1511       Записывает в Window значение SNew(SWindow) .AutoCenter(EAutoCenter::None) .ScreenPosition(AdjustedSummonLocation) .SupportsMaximize(false) .SupportsMinimize(false) .SizingRule(ESizingRule::Autosized) .Title(LOCTEXT("WindowHeader", "Color Picker")) [ WindowContent ]
1524   Объявляет — TSharedRef<SColorPicker> CreatedColorPicker = SNew(SColorPicker) .TargetColorAttribute(OldColor) .UseAlpha(Args.bUseAlpha) .OnlyRefreshOnMouseUp(Args.bOnlyRefreshOnMouseUp && !Args.bIsModal) .OnlyRefreshOnOk(Args.bOnlyRefreshOnOk || Args.bIsModal) .OnColorCommitted(Args.OnColorCommitted) .OnColorPickerCancelled(Args.OnColorPickerCancelled) .OnInteractivePickBegin(Args.OnInteractivePickBegin) .OnInteractivePickEnd(Args.OnInteractivePickEnd) .OnColorPickerWindowClosed(Args.OnColorPickerWindowClosed) .ParentWindow(Window) .DisplayGamma(Args.DisplayGamma) .sRGBOverride(Args.sRGBOverride) .OverrideColorPickerCreation(bOverrideNonModalCreation) .OptionalOwningDetailsView(Args.OptionalOwningDetailsView);
1541   Если (bOverrideNonModalCreation)
1543     Вызывает SColorPicker::OnColorPickerNonModalCreateOverride.Execute(CreatedColorPicker)
1545     Записывает в Result значение true
1548     Записывает в ColorPickerWindow значение Window
1550   Иначе
1552     Вызывает WindowContent->SetContent(CreatedColorPicker)
1554     Если (Args.bIsModal)
1556       Вызывает FSlateApplication::Get().AddModalWindow(Window.ToSharedRef(), Args.ParentWidget)
1557       Записывает в Result значение true
1559     Иначе
1559       Если (bNeedToAddWindow)
1561         Если (Args.ParentWidget.IsValid())
1564           Объявляет — FWidgetPath WidgetPath;
1565           Если (FSlateApplication::Get().GeneratePathToWidgetUnchecked(Args.ParentWidget.ToSharedRef(), WidgetPath))
1567             Записывает в Window значение FSlateApplication::Get().AddWindowAsNativeChild(Window.ToSharedRef(), WidgetPath.GetWindow())
1568             Записывает в Result значение true
1571         Иначе
1573           Записывает в Window значение FSlateApplication::Get().AddWindow(Window.ToSharedRef())
1574           Записывает в Result значение true
1579     Записывает в ColorPickerWindow значение Window
1581   Записывает в GlobalColorPicker значение CreatedColorPicker
1584 Возвращает Result
```

<a id="sym-1166756"></a>

## DestroyColorPicker

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorPicker.cpp, строка 1592 · function

```
void DestroyColorPicker()
```

AST · строки 1592–1607

```
1594 Если (ColorPickerWindow.IsValid())
1596   Если (SColorPicker::OnColorPickerDestroyOverride.IsBound())
1598     Вызывает SColorPicker::OnColorPickerDestroyOverride.Execute()
1600   Иначе
1602     Вызывает ColorPickerWindow.Pin()->RequestDestroyWindow()
1604   Вызывает ColorPickerWindow.Reset()
1605   Вызывает GlobalColorPicker.Reset()
```

<a id="sym-1166757"></a>

## SColorSlider::SColorSlider

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorSlider.cpp, строка 7 · function

```
SColorSlider::SColorSlider()
```

AST · строки 7–14

```
8 Инициализирует — : Orientation(*this, EOrientation::Orient_Horizontal) , GradientColors(*this) , bHasAlphaBackground(*this, false) , bUseSRGB(*this, false) , bSupportDynamicSliderMaxValue(*this, true)
13 Пустое тело функции.
```

<a id="sym-1166758"></a>

## SColorSlider::Construct

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorSlider.cpp, строка 16 · function

```
void SColorSlider::Construct(const FArguments & InArgs)
```

AST · строки 16–111

```
18 Вызывает GradientColors.Assign(*this, InArgs._GradientColors)
20 Вызывает bHasAlphaBackground.Assign(*this, InArgs._HasAlphaBackground.Get())
21 Вызывает bUseSRGB.Assign(*this, InArgs._UseSRGB)
22 Вызывает bSupportDynamicSliderMaxValue.Assign(*this, InArgs._SupportDynamicSliderMaxValue)
23 Вызывает Orientation.Assign(*this, InArgs._Orientation.Get())
25 Записывает в BorderBrush значение FAppStyle::Get().GetBrush("ColorPicker.RoundedInputBorder")
26 Записывает в BorderActiveBrush значение FAppStyle::Get().GetBrush("ColorPicker.RoundedInputBorderActive")
27 Записывает в BorderHoveredBrush значение FAppStyle::Get().GetBrush("ColorPicker.RoundedInputBorderHovered")
28 Записывает в AlphaBackgroundBrush значение FAppStyle::Get().GetBrush("ColorPicker.RoundedAlphaBackground")
30 Объявляет — const FSlateFontInfo SmallFont = FAppStyle::Get().GetFontStyle("ColorPicker.SmallFont");
32 Записывает в ColorSliderSize значение (Orientation.Get() == Orient_Horizontal) ? HorizontalSliderLength : VerticalSliderHeight
34 Вызывает SAssignNew(Slider, SSlider) .IndentHandle(false) .Orientation(Orientation.Get()) .SliderBarColor(FLinearColor::Transparent) .SliderHandleColor(FLinearColor::Transparent) .Style(&FAppStyle::Get().GetWidgetStyle<FSliderStyle>("ColorPicker.Slider")) .MinValue(InArgs._MinSliderValue.Get()) .MaxValue(InArgs._MaxSliderValue.Get()) .StepSize(InArgs._Delta.Get()) .Value(InArgs._Value) .OnMouseCaptureBegin(InArgs._OnBeginSliderMovement) .OnMouseCaptureEnd(InArgs._OnEndSliderMovement) .OnValueChanged(InArgs._OnValueChanged) .PreventThrottling(InArgs._PreventThrottling)
49 Объявляет — TSharedPtr<SHorizontalBox> ColorWidget = SNew(SHorizontalBox);
51 Если (Orientation.Get() == Orient_Horizontal)
53   Операция — ColorWidget->AddSlot() .MinWidth(LabelSize) .MaxWidth(LabelSize) .Padding(0.0f, 0.0f, Padding, 0.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(InArgs._Label) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("SmallText")) .Justification(ETextJustify::Left) ] ]
70   Операция — ColorWidget->AddSlot() .MinWidth(ColorSliderSize) .MaxWidth(ColorSliderSize) [ Slider.ToSharedRef() ]
77   Операция — ColorWidget->AddSlot() .MinWidth(SpinBoxSize) .MaxWidth(SpinBoxSize) .Padding(Padding, 0.0f, 0.0f, 0.0f) [ SNew(SSpinBox<float>) .Style(FAppStyle::Get(), "ColorSlider.SpinBox") .MinValue(InArgs._MinSpinBoxValue.Get()) .MaxValue(InArgs._MaxSpinBoxValue.Get()) .MinSliderValue(InArgs._MinSliderValue.Get()) .MaxSliderValue(InArgs._MaxSliderValue.Get()) .MaxFractionalDigits(3) .Delta(InArgs._Delta) .Value(InArgs._Value) .SupportDynamicSliderMaxValue(InArgs._SupportDynamicSliderMaxValue) .OnBeginSliderMovement(InArgs._OnBeginSpinBoxMovement) .OnEndSliderMovement(InArgs._OnEndSpinBoxMovement) .OnValueChanged(InArgs._OnValueChanged) .OnValueCommitted(this, &SColorSlider::OnSpinBoxValueCommitted) .Font(SmallFont) ]
99 Иначе
101   Операция — ColorWidget->AddSlot() [ Slider.ToSharedRef() ]
107 Операция — ChildSlot [ ColorWidget.ToSharedRef() ]
```

<a id="sym-1166759"></a>

## SColorSlider::ComputeDesiredSize

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorSlider.cpp, строка 113 · function

```
FVector2D SColorSlider::ComputeDesiredSize(float) const
```

AST · строки 113–124

```
115 Если (Orientation.Get() == EOrientation::Orient_Horizontal)
117   Объявляет — constexpr float TotalWidth = LabelSize + Padding + HorizontalSliderLength + Padding + SpinBoxSize;
118   Возвращает FVector2D(TotalWidth, HorizontalSliderHeight)
120 Иначе
122   Возвращает FVector2D(VerticalSliderWidth, VerticalSliderHeight)
```

<a id="sym-1166760"></a>

## SColorSlider::OnPaint

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorSlider.cpp, строка 126 · function

```
int32 SColorSlider::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 126–252

```
129 Объявляет — const int32 MaxChildLayer = SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled);
130 Записывает в LayerId значение MaxChildLayer + 1
132 Объявляет — const ESlateDrawEffect DrawEffects = ESlateDrawEffect::None;
134 Объявляет — FVector2f SliderSize;
135 Объявляет — FVector2f SliderOffset = FVector2f(0.0f, 0.0f);
137 Если (Orientation.Get() == Orient_Horizontal)
139   Записывает в SliderSize значение FVector2f(ColorSliderSize, AllottedGeometry.GetLocalSize().Y)
140   Записывает в SliderOffset.X значение LabelSize + Padding
142 Иначе
144   Записывает в SliderSize значение FVector2f(AllottedGeometry.GetLocalSize().X, ColorSliderSize)
148 Объявляет — const int32 NumColors = GradientColors.Get().Num();
150 Если (NumColors > 1)
152   Если (bHasAlphaBackground.Get())
154     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(SliderSize, FSlateLayoutTransform(SliderOffset)), AlphaBackgroundBrush, DrawEffects )
164   Объявляет — TArray<FLinearColor> Colors = GradientColors.Get();
165   Если (Orientation.Get() == Orient_Vertical)
167     Вызывает Algo::Reverse(Colors)
171   Объявляет — TArray<FSlateGradientStop> GradientStops;
172   Цикл — for (int32 ColorIndex = 0; ColorIndex < NumColors; ++ColorIndex)
174     Объявляет — FColor DrawColor = Colors[ColorIndex].ToFColor(bUseSRGB.Get());
175     Вызывает GradientStops.Add(FSlateGradientStop(ColorSliderSize * (float(ColorIndex) / (NumColors - 1)), DrawColor))
178   Объявляет — const FVector4f CornerRadius = FVector4f(4.0f, 4.0f, 4.0f, 4.0f);
180   Вызывает FSlateDrawElement::MakeGradient( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(SliderSize, FSlateLayoutTransform(SliderOffset)), GradientStops, (Orientation.Get() == Orient_Horizontal) ? EOrientation::Orient_Vertical : EOrientation::Orient_Horizontal, DrawEffects, CornerRadius )
192 Объявляет — const FSlateBrush* SelectorBrush;
193 Объявляет — const FVector2f AllottedGeometrySize = AllottedGeometry.GetLocalSize();
197 Объявляет — const float SliderValue = Slider->GetValue();
198 Если ((SliderValue > Slider->GetMaxValue()) && bSupportDynamicSliderMaxValue.Get())
200   Вызывает Slider->SetMinAndMaxValues(Slider->GetMinValue(), SliderValue)
203 Объявляет — float FractionFilled = SliderValue / Slider->GetMaxValue();
205 Объявляет — FVector2f SelectorSize;
206 Объявляет — FVector2f SelectorOffset;
208 Объявляет — constexpr float SelectorThickness = 3.0f;
210 Если (Orientation.Get() == Orient_Horizontal)
212   Записывает в SelectorBrush значение FAppStyle::Get().GetBrush("ColorPicker.SpinBoxSelectorVertical")
213   Записывает в SelectorSize значение FVector2f(SelectorThickness, HorizontalSliderHeight - 2.0f)
215   Объявляет — float SelectorRange = ColorSliderSize - SelectorSize.X;
216   Записывает в SelectorOffset значение FVector2f(SelectorRange * FractionFilled, 1.0f)
218 Иначе
220   Записывает в SelectorBrush значение FAppStyle::Get().GetBrush("ColorPicker.SpinBoxSelectorHorizontal")
221   Записывает в SelectorSize значение FVector2f(VerticalSliderWidth - 2.0f, SelectorThickness)
224   Записывает в FractionFilled значение 1.0f - FractionFilled
226   Объявляет — float SelectorRange = ColorSliderSize - SelectorSize.Y;
227   Записывает в SelectorOffset значение FVector2f(1.0f, SelectorRange * FractionFilled)
230 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(SelectorSize, FSlateLayoutTransform(SelectorOffset + SliderOffset)), SelectorBrush, DrawEffects, SelectorBrush->GetTint(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() )
240 Объявляет — const FSlateBrush* BorderImage = Slider->HasMouseCapture() ? BorderActiveBrush : (Slider->IsHovered()) ? BorderHoveredBrush : BorderBrush;
242 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(SliderSize, FSlateLayoutTransform(SliderOffset)), BorderImage, DrawEffects, BorderImage->GetTint(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() )
251 Возвращает LayerId
```

<a id="sym-1166761"></a>

## SColorSlider::OnSpinBoxValueCommitted

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorSlider.cpp, строка 254 · function

```
void SColorSlider::OnSpinBoxValueCommitted(float NewValue,ETextCommit::Type CommitType)
```

AST · строки 254–260

```
256 Если ((NewValue > Slider->GetMaxValue()) && bSupportDynamicSliderMaxValue.Get())
258   Вызывает Slider->SetMinAndMaxValues(Slider->GetMinValue(), NewValue)
```

<a id="sym-1166762"></a>

## SColorSlider::SColorSlider

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorSlider.h, строка 20 · prototype

```
SColorSlider::SColorSlider()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166757)

<a id="sym-1166763"></a>

## SColorSlider::DECLARE_DELEGATE_OneParam

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorSlider.h, строка 23 · prototype

```
SColorSlider::DECLARE_DELEGATE_OneParam(FOnValueChanged,float)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnValueChanged,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1166764"></a>

## SColorSlider::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorSlider.h, строка 25 · function

```
SColorSlider::SLATE_BEGIN_ARGS(SColorSlider)
```

AST · строки 25–44

```
26 Инициализирует — : _Value(0.0f) , _MinSpinBoxValue(0.0f) , _MaxSpinBoxValue(1.0f) , _MinSliderValue(0.0f) , _MaxSliderValue(1.0f) , _Delta(0.01f) , _SupportDynamicSliderMaxValue(true) , _Orientation(Orient_Horizontal) , _Label() , _GradientColors() , _HasAlphaBackground(false) , _UseSRGB(true) , _PreventThrottling(false) , _OnValueChanged() , _OnBeginSliderMovement() , _OnEndSliderMovement() , _OnBeginSpinBoxMovement() , _OnEndSpinBoxMovement()
44 Пустое тело функции.
```

<a id="sym-1166765"></a>

## SColorSlider::SLATE_ATTRIBUTE

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorSlider.h, строка 47 · prototype

```
SColorSlider::SLATE_ATTRIBUTE(float,Value)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The value that determines where the slider handle is drawn
```

<a id="sym-1166766"></a>

## SColorSlider::OnPaint

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorSlider.h, строка 111 · prototype

```
int32 SColorSlider::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166760)

Комментарий исходника

```
Begin SWidget overrides
```

<a id="sym-1166767"></a>

## SColorSlider::ComputeDesiredSize

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorSlider.h, строка 112 · prototype

```
FVector2D SColorSlider::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166759)

<a id="sym-1166768"></a>

## SColorSlider::OnSpinBoxValueCommitted

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorSlider.h, строка 117 · prototype

```
void SColorSlider::OnSpinBoxValueCommitted(float NewValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166761)

Комментарий исходника

```
Update the max value of the slider if the value committed is higher than the current maximum slider value
```

<a id="sym-1166769"></a>

## FColorDragDrop::OnDrop

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 26 · function

```
void FColorDragDrop::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

AST · строки 26–30

```
28 Вызывает HideTrash.ExecuteIfBound()
29 Вызывает FDragDropOperation::OnDrop( bDropWasHandled, MouseEvent )
```

<a id="sym-1166770"></a>

## FColorDragDrop::OnDragged

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 32 · function

```
void FColorDragDrop::OnDragged(const class FDragDropEvent & DragDropEvent)
```

AST · строки 32–38

```
34 Если (CursorDecoratorWindow.IsValid())
36   Вызывает CursorDecoratorWindow->MoveWindowTo(DragDropEvent.GetScreenSpacePosition() - (CursorDecoratorWindow->GetSizeInScreen() * 0.5f))
```

<a id="sym-1166771"></a>

## FColorDragDrop::New

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 40 · function

```
TSharedRef<FColorDragDrop> FColorDragDrop::New(FLinearColor InColor,bool bSRGB,bool bUseAlpha,FSimpleDelegate TrashShowCallback,FSimpleDelegate TrashHideCallback,TSharedPtr<SThemeColorBlocksBar> Origin,int32 OriginPosition)
```

AST · строки 40–46

```
44 Объявляет — TSharedRef<FColorDragDrop> Operation = MakeShareable(new FColorDragDrop(InColor, bSRGB, bUseAlpha, TrashShowCallback, TrashHideCallback));
45 Возвращает Operation
```

<a id="sym-1166772"></a>

## FColorDragDrop::GetDefaultDecorator

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 48 · function

```
TSharedPtr<SWidget> FColorDragDrop::GetDefaultDecorator() const
```

AST · строки 48–63

```
50 Возвращает SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ColorPicker.MultipleValuesBackground")) .Padding(FMargin(1.0f, 1.0f)) [ SNew(SColorBlock) .Color(Color) .ColorIsHSV(true) .AlphaDisplayMode(bUseAlpha ? EColorBlockAlphaDisplayMode::SeparateReverse : EColorBlockAlphaDisplayMode::Ignore) .ShowBackgroundForAlpha(bUseAlpha) .UseSRGB(bUseSRGB) .Size(FVector2D(22.0, 22.0)) .CornerRadius(FVector4(4.0, 4.0, 4.0, 4.0)) ]
```

<a id="sym-1166773"></a>

## FColorDragDrop::FColorDragDrop

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 65 · function

```
FColorDragDrop::FColorDragDrop(FLinearColor InColor,bool bInUseSRGB,bool bInUseAlpha,FSimpleDelegate InTrashShowCallback,FSimpleDelegate InTrashHideCallback)
```

AST · строки 65–84

```
67 Записывает в Color значение InColor
68 Записывает в bUseSRGB значение bInUseSRGB
69 Записывает в bUseAlpha значение bInUseAlpha
70 Записывает в ShowTrash значение InTrashShowCallback
71 Записывает в HideTrash значение InTrashHideCallback
73 Объявляет — TSharedPtr<SWidget> DecoratorToUse = GetDefaultDecorator();
75 Если (DecoratorToUse.IsValid())
77   Записывает в CursorDecoratorWindow значение SWindow::MakeStyledCursorDecorator(FAppStyle::Get().GetWidgetStyle<FWindowStyle>("ColorPicker.CursorDecorator"))
78   Вызывает CursorDecoratorWindow->SetContent(DecoratorToUse.ToSharedRef())
80   Вызывает FSlateApplicationBase::Get().AddWindow(CursorDecoratorWindow.ToSharedRef(), true)
83 Вызывает ShowTrash.ExecuteIfBound()
```

<a id="sym-1166774"></a>

## FColorDragDrop::MarkForDelete

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 86 · function

```
void FColorDragDrop::MarkForDelete()
```

Передаёт управление CursorDecoratorWindow->SetOpacity с аргументами 0.4f. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает CursorDecoratorWindow->SetOpacity(0.4f)
```

<a id="sym-1166775"></a>

## FColorDragDrop::MarkForAdd

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 91 · function

```
void FColorDragDrop::MarkForAdd()
```

Передаёт управление CursorDecoratorWindow->SetOpacity с аргументами 1.0f. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает CursorDecoratorWindow->SetOpacity(1.0f)
```

<a id="sym-1166776"></a>

## FColorTheme::FColorTheme

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 97 · function

```
FColorTheme::FColorTheme(const FString & InName,const TArray<TSharedPtr<FColorInfo>> & InColors)
```

AST · строки 97–101

```
98 Инициализирует — : Name(InName) , Colors(InColors) , RefreshEvent()
101 Пустое тело функции.
```

<a id="sym-1166777"></a>

## FColorTheme::InsertNewColor

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 103 · function

```
void FColorTheme::InsertNewColor(TSharedPtr<FColorInfo> InColor,int32 InsertPosition)
```

AST · строки 103–107

```
105 Вызывает Colors.Insert(InColor, InsertPosition)
106 Вызывает RefreshEvent.Broadcast()
```

<a id="sym-1166778"></a>

## FColorTheme::InsertNewColor

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 109 · function

```
void FColorTheme::InsertNewColor(TSharedPtr<FLinearColor> InColor,int32 InsertPosition)
```

AST · строки 109–114

```
111 Объявляет — TSharedPtr<FColorInfo> NewColor = MakeShareable(new FColorInfo(InColor));
112 Вызывает Colors.Insert(NewColor, InsertPosition)
113 Вызывает RefreshEvent.Broadcast()
```

<a id="sym-1166779"></a>

## FColorTheme::FindApproxColor

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 116 · function

```
int32 FColorTheme::FindApproxColor(const FLinearColor & InColor,float Tolerance) const
```

AST · строки 116–128

```
118 Цикл — for (int32 ColorIndex = 0; ColorIndex < Colors.Num(); ++ColorIndex)
120   Объявляет — TSharedPtr<FLinearColor> ApproxColor = Colors[ColorIndex]->Color;
121   Если (ApproxColor->Equals(InColor, Tolerance))
123     Возвращает ColorIndex
127 Возвращает INDEX_NONE
```

<a id="sym-1166780"></a>

## FColorTheme::RemoveAll

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 130 · function

```
void FColorTheme::RemoveAll()
```

AST · строки 130–134

```
132 Вызывает Colors.Empty()
133 Вызывает RefreshEvent.Broadcast()
```

<a id="sym-1166781"></a>

## FColorTheme::RemoveColor

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 136 · function

```
int32 FColorTheme::RemoveColor(const TSharedPtr<FLinearColor> InColor)
```

AST · строки 136–147

```
138 Объявляет — int32 Index = INDEX_NONE;
139 Объявляет — const TSharedPtr<FColorInfo>* MatchingColor = Colors.FindByPredicate([InColor](TSharedPtr<FColorInfo>& ColorInfo) { return (ColorInfo->Color == InColor); });
140 Если (MatchingColor != nullptr)
142   Записывает в Index значение Colors.Find(*MatchingColor)
143   Вызывает Colors.RemoveAt(Index)
144   Вызывает RefreshEvent.Broadcast()
146 Возвращает Index
```

<a id="sym-1166782"></a>

## FColorTheme::RemoveColor::__anone9f43ef00102

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 139 · function

```
FColorTheme::RemoveColor::__anone9f43ef00102(TSharedPtr<FColorInfo>& ColorInfo)
```

Лямбда AST · строки 139–139

```
139 Захват лямбды — [InColor]
139 Возвращает (ColorInfo->Color == InColor)
```

<a id="sym-1166783"></a>

## SColorTrash::Construct

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 150 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void SColorTrash::Construct(const FArguments & InArgs)
```

AST · строки 150–168

```
152 Записывает в bBorderActivated значение false
154 Операция — this->ChildSlot [ SNew(SBorder) .ToolTipText(LOCTEXT("MouseOverToolTip", "Delete Color")) .BorderImage(this, &SColorTrash::GetBorderStyle) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .FillWidth(1) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) ] ] ]
```

<a id="sym-1166784"></a>

## SColorTrash::OnDragEnter

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 178 · function

```
void SColorTrash::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 178–184

```
180 Если ( DragDropEvent.GetOperationAs<FColorDragDrop>().IsValid() )
182   Записывает в bBorderActivated значение true
```

<a id="sym-1166785"></a>

## SColorTrash::OnDragLeave

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 193 · function

```
void SColorTrash::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 193–199

```
195 Если ( DragDropEvent.GetOperationAs<FColorDragDrop>().IsValid() )
197   Записывает в bBorderActivated значение false
```

<a id="sym-1166786"></a>

## SColorTrash::OnDrop

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 209 · function

```
FReply SColorTrash::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 209–224

```
211 Объявляет — TSharedPtr<FColorDragDrop> DragDropContent = DragDropEvent.GetOperationAs<FColorDragDrop>();
212 Если ( DragDropContent.IsValid() )
214   Записывает в DragDropContent->bSetForDeletion значение true
216   Записывает в bBorderActivated значение false
218   Возвращает FReply::Handled()
220 Иначе
222   Возвращает FReply::Unhandled()
```

<a id="sym-1166787"></a>

## SColorTrash::GetBorderStyle

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 226 · function

```
const FSlateBrush * SColorTrash::GetBorderStyle() const
```

AST · строки 226–231

```
228 Возвращает (bBorderActivated) ? FAppStyle::Get().GetBrush("FocusRectangle") : FStyleDefaults::GetNoBrush()
```

<a id="sym-1166788"></a>

## SThemeColorBlock::Construct

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 239 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void SThemeColorBlock::Construct(const FArguments & InArgs)
```

AST · строки 239–341

```
241 Записывает в ColorPtr значение InArgs._Color.Get()
242 Записывает в ColorInfo значение InArgs._ColorInfo.Get()
243 Записывает в OnSelectColor значение InArgs._OnSelectColor
244 Записывает в ParentPtr значение InArgs._Parent.Get()
245 Записывает в ShowTrashCallback значение InArgs._ShowTrashCallback
246 Записывает в HideTrashCallback значение InArgs._HideTrashCallback
247 Записывает в bUseSRGB значение InArgs._UseSRGB
248 Записывает в bUseAlpha значение InArgs._UseAlpha
249 Записывает в bSupportsDrag значение InArgs._SupportsDrag
251 Объявляет — const FSlateFontInfo SmallLayoutFont = FAppStyle::Get().GetFontStyle("Regular");
252 Объявляет — const FSlateFontInfo SmallLabelFont = FAppStyle::Get().GetFontStyle("Bold");
254 Объявляет — TSharedPtr<SToolTip> ColorTooltip = SNew(SToolTip) [ SNew(SHorizontalBox) +SHorizontalBox::Slot().AutoWidth() [ SNew(SVerticalBox) +SVerticalBox::Slot().AutoHeight() .Padding(2) [ SNew(SBox) .WidthOverride(110) .HeightOverride(110) [ SNew(SColorBlock) .Color(this, &SThemeColorBlock::GetColor) .ColorIsHSV(true) .AlphaDisplayMode(this, &SThemeColorBlock::OnGetAlphaDisplayMode) .ShowBackgroundForAlpha(this, &SThemeColorBlock::OnReadShowBackgroundForAlpha) .UseSRGB(bUseSRGB) ] ] + SVerticalBox::Slot().AutoHeight().Padding(2) .HAlign(HAlign_Center) [ SNew(STextBlock).Font(SmallLabelFont).Text(this, &SThemeColorBlock::GetLabel) .Visibility(SharedThis(this), &SThemeColorBlock::OnGetLabelVisibility) ] +SVerticalBox::Slot().AutoHeight() .Padding(2) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SVerticalBox) +SVerticalBox::Slot().AutoHeight() .Padding(3) [ SNew(STextBlock) .Font(SmallLayoutFont) .Text(this, &SThemeColorBlock::GetRedText) ] +SVerticalBox::Slot().AutoHeight() .Padding(3) [ SNew(STextBlock) .Font(SmallLayoutFont) .Text(this, &SThemeColorBlock::GetGreenText) ] +SVerticalBox::Slot().AutoHeight() .Padding(3) [ SNew(STextBlock) .Font(SmallLayoutFont) .Text(this, &SThemeColorBlock::GetBlueText) ] ] +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SVerticalBox) +SVerticalBox::Slot().AutoHeight() .Padding(3) [ SNew(STextBlock) .Font(SmallLayoutFont) .Text(this, &SThemeColorBlock::GetHueText) ] +SVerticalBox::Slot().AutoHeight() .Padding(3) [ SNew(STextBlock) .Font(SmallLayoutFont) .Text(this, &SThemeColorBlock::GetSaturationText) ] +SVerticalBox::Slot().AutoHeight() .Padding(3) [ SNew(STextBlock) .Font(SmallLayoutFont) .Text(this, &SThemeColorBlock::GetValueText) ] ] ] +SVerticalBox::Slot().AutoHeight() .Padding(2) .HAlign(HAlign_Center) [ SNew(STextBlock) .Font(SmallLayoutFont) .Text(this, &SThemeColorBlock::GetAlphaText) .Visibility(SharedThis(this), &SThemeColorBlock::OnGetAlphaVisibility) ] ] ];
324 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ColorPicker.MultipleValuesBackground")) .Padding(FMargin(1.0f)) .ToolTip(ColorTooltip) [ SNew(SColorBlock) .Color(this, &SThemeColorBlock::GetColor) .AlphaDisplayMode(bUseAlpha.Get() ? EColorBlockAlphaDisplayMode::SeparateReverse : EColorBlockAlphaDisplayMode::Ignore) .ColorIsHSV(true) .ShowBackgroundForAlpha(bUseAlpha.Get()) .UseSRGB(bUseSRGB) .Size(FVector2D(22.0, 22.0)) .CornerRadius(FVector4(4.0, 4.0, 4.0, 4.0)) ] ]
```

<a id="sym-1166789"></a>

## SThemeColorBlock::OnColorBlockRename

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 343 · function

```
void SThemeColorBlock::OnColorBlockRename()
```

AST · строки 343–359

```
346 Объявляет — TSharedRef<STextEntryPopup> TextEntry = SNew(STextEntryPopup) .Label(LOCTEXT("NewColorLabel", "Color Label")) .OnTextCommitted(this, &SThemeColorBlock::SetLabel);
352 Вызывает FSlateApplication::Get().PushMenu( AsShared(), FWidgetPath(), TextEntry, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::TypeInPopup) )
```

<a id="sym-1166790"></a>

## SThemeColorBlock::GetLabel

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 362 · function

```
FText SThemeColorBlock::GetLabel() const
```

AST · строки 362–365

```
364 Возвращает ColorInfo->Label
```

<a id="sym-1166791"></a>

## SThemeColorBlock::SetLabel

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 368 · function

```
void SThemeColorBlock::SetLabel(const FText & NewColorLabel,ETextCommit::Type CommitInfo)
```

AST · строки 368–376

```
370 Если (CommitInfo == ETextCommit::OnEnter)
372   Записывает в ColorInfo->Label значение NewColorLabel
374 Вызывает FSlateApplication::Get().DismissAllMenus()
375 Вызывает SColorThemesViewer::SaveColorThemesToIni()
```

<a id="sym-1166792"></a>

## SThemeColorBlock::OnMouseButtonDown

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 378 · function

```
FReply SThemeColorBlock::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 378–393

```
380 Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && bSupportsDrag.Get())
382   Возвращает FReply::Handled().DetectDrag( SharedThis(this), EKeys::LeftMouseButton ).CaptureMouse(SharedThis(this))
384 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
386   Вызывает OnColorBlockRename()
387   Возвращает FReply::Handled()
389 Иначе
391   Возвращает FReply::Unhandled()
```

<a id="sym-1166793"></a>

## SThemeColorBlock::OnMouseButtonUp

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 395 · function

```
FReply SThemeColorBlock::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 395–409

```
397 Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && MyGeometry.IsUnderLocation(MouseEvent.GetScreenSpacePosition()) )
399   Вызывает check(ColorPtr.IsValid())
400   Вызывает OnSelectColor.ExecuteIfBound(GetColor())
402   Возвращает FReply::Handled().ReleaseMouseCapture()
405 Иначе
407   Возвращает FReply::Unhandled()
```

<a id="sym-1166794"></a>

## SThemeColorBlock::OnDragDetected

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 411 · function

```
FReply SThemeColorBlock::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 411–425

```
413 Если ( MouseEvent.IsMouseButtonDown( EKeys::LeftMouseButton ) && bSupportsDrag.Get())
415   Если (ParentPtr.IsValid())
417     Вызывает ParentPtr.Pin()->RemoveColorBlock(ColorPtr.Pin())
420   Объявляет — TSharedRef<FColorDragDrop> Operation = FColorDragDrop::New(GetColor(), bUseSRGB.Get(), bUseAlpha.Get(), ShowTrashCallback, HideTrashCallback);
421   Возвращает FReply::Handled().BeginDragDrop(Operation)
424 Возвращает FReply::Unhandled()
```

<a id="sym-1166795"></a>

## SThemeColorBlock::GetColor

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 427 · function

```
FLinearColor SThemeColorBlock::GetColor() const
```

AST · строки 427–430

```
429 Возвращает ColorPtr.IsValid() ? *ColorPtr.Pin() : FLinearColor(ForceInit)
```

<a id="sym-1166796"></a>

## SThemeColorBlock::GetRedText

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 432 · function

```
FText SThemeColorBlock::GetRedText() const
```

AST · строки 432–432

```
432 Возвращает ColorPtr.IsValid() ? FormatToolTipText(LOCTEXT("Red", "R"), ColorPtr.Pin()->HSVToLinearRGB().R) : FText::GetEmpty()
```

<a id="sym-1166797"></a>

## SThemeColorBlock::GetGreenText

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 433 · function

```
FText SThemeColorBlock::GetGreenText() const
```

AST · строки 433–433

```
433 Возвращает ColorPtr.IsValid() ? FormatToolTipText(LOCTEXT("Green", "G"), ColorPtr.Pin()->HSVToLinearRGB().G) : FText::GetEmpty()
```

<a id="sym-1166798"></a>

## SThemeColorBlock::GetBlueText

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 434 · function

```
FText SThemeColorBlock::GetBlueText() const
```

AST · строки 434–434

```
434 Возвращает ColorPtr.IsValid() ? FormatToolTipText(LOCTEXT("Blue", "B"), ColorPtr.Pin()->HSVToLinearRGB().B) : FText::GetEmpty()
```

<a id="sym-1166799"></a>

## SThemeColorBlock::GetAlphaText

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 435 · function

```
FText SThemeColorBlock::GetAlphaText() const
```

AST · строки 435–435

```
435 Возвращает ColorPtr.IsValid() ? FormatToolTipText(LOCTEXT("Alpha", "A"), ColorPtr.Pin()->HSVToLinearRGB().A) : FText::GetEmpty()
```

<a id="sym-1166800"></a>

## SThemeColorBlock::GetHueText

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 436 · function

```
FText SThemeColorBlock::GetHueText() const
```

AST · строки 436–436

```
436 Возвращает ColorPtr.IsValid() ? FormatToolTipText(LOCTEXT("Hue", "H"), FMath::RoundToFloat(ColorPtr.Pin()->R)) : FText::GetEmpty()
```

<a id="sym-1166801"></a>

## SThemeColorBlock::GetSaturationText

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 437 · function

```
FText SThemeColorBlock::GetSaturationText() const
```

AST · строки 437–437

```
437 Возвращает ColorPtr.IsValid() ? FormatToolTipText(LOCTEXT("Saturation", "S"), ColorPtr.Pin()->G) : FText::GetEmpty()
```

<a id="sym-1166802"></a>

## SThemeColorBlock::GetValueText

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 438 · function

```
FText SThemeColorBlock::GetValueText() const
```

AST · строки 438–438

```
438 Возвращает ColorPtr.IsValid() ? FormatToolTipText(LOCTEXT("Value", "V"), ColorPtr.Pin()->B) : FText::GetEmpty()
```

<a id="sym-1166803"></a>

## SThemeColorBlock::FormatToolTipText

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 440 · function

```
FText SThemeColorBlock::FormatToolTipText(const FText & ColorIdentifier,float Value) const
```

AST · строки 440–463

```
442 Объявляет — FFormatNamedArguments Args;
443 Вызывает Args.Add(TEXT("Identifier"), ColorIdentifier)
445 Если (Value >= 0.f)
447   Объявляет — static const float LogToLog10 = 1.f / FMath::Loge(10.f);
448   Объявляет — int32 PreRadixDigits = FMath::Max(0, int32(FMath::Loge(Value + KINDA_SMALL_NUMBER) * LogToLog10));
450   Объявляет — int32 Precision = FMath::Max(0, 2 - PreRadixDigits);
452   Объявляет — FNumberFormattingOptions FormatRules;
453   Записывает в FormatRules.MinimumFractionalDigits значение Precision
455   Вызывает Args.Add(TEXT("Value"), FText::AsNumber(Value, &FormatRules))
457 Иначе
459   Вызывает Args.Add(TEXT("Value"), FText::GetEmpty())
462 Возвращает FText::Format(LOCTEXT("ToolTipFormat", "{Identifier}: {Value}"), Args)
```

<a id="sym-1166804"></a>

## SThemeColorBlock::OnGetAlphaDisplayMode

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 465 · function

```
EColorBlockAlphaDisplayMode SThemeColorBlock::OnGetAlphaDisplayMode() const
```

AST · строки 465–468

```
467 Возвращает !bUseAlpha.Get() ? EColorBlockAlphaDisplayMode::Ignore : EColorBlockAlphaDisplayMode::Combined
```

<a id="sym-1166805"></a>

## SThemeColorBlock::OnReadShowBackgroundForAlpha

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 470 · function

```
bool SThemeColorBlock::OnReadShowBackgroundForAlpha() const
```

Возвращает результат bUseAlpha.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 470–473

```
472 Возвращает bUseAlpha.Get()
```

<a id="sym-1166806"></a>

## SThemeColorBlock::OnGetAlphaVisibility

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 475 · function

```
EVisibility SThemeColorBlock::OnGetAlphaVisibility() const
```

AST · строки 475–478

```
477 Возвращает bUseAlpha.Get() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1166807"></a>

## SThemeColorBlock::OnGetLabelVisibility

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 480 · function

```
EVisibility SThemeColorBlock::OnGetLabelVisibility() const
```

AST · строки 480–483

```
482 Возвращает !ColorInfo->Label.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1166808"></a>

## SThemeColorBlocksBar::SThemeColorBlocksBar

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 485 · function

```
SThemeColorBlocksBar::SThemeColorBlocksBar()
```

AST · строки 485–488

```
486 Инициализирует — : Children(this)
487 Пустое тело функции.
```

<a id="sym-1166809"></a>

## SThemeColorBlocksBar::OnArrangeChildren

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 490 · function

```
void SThemeColorBlocksBar::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 490–531

```
492 Объявляет — bool bPlaceholderExists = PlaceholderIndex.IsSet();
494 Объявляет — const FVector2D BlockSize = FVector2D(24.0f, 24.0f);
495 Объявляет — constexpr float Padding = 2.0f;
498 Вызывает ArrangedChildren.AddWidget(AllottedGeometry.MakeChild(ThemesViewer.ToSharedRef(), FVector2D(0.0, 0.0), FVector2D(50.0, 24.0)))
499 Объявляет — int32 OccupiedGridSlots = 2;
502 Если (!ThemesViewer->IsRecentsThemeActive())
504   Вызывает ArrangedChildren.AddWidget(AllottedGeometry.MakeChild(AddDeleteOverlay.ToSharedRef(), FVector2D(52.0, 0.0), BlockSize))
505   Операция — OccupiedGridSlots++
508 Объявляет — const int32 NumColorBlocks = bPlaceholderExists ? ColorBlocks.Num() + 1 : ColorBlocks.Num();
509 Объявляет — const int32 NumGridBlocks = NumColorBlocks + OccupiedGridSlots;
511 Объявляет — int32 ColorIndex = 0;
512 Цикл — for (int32 GridIndex = OccupiedGridSlots; GridIndex < NumGridBlocks; ++GridIndex)
514   Объявляет — const float HPadding = (GridIndex % 16) ? Padding : 0.0f;
515   Объявляет — const float VPadding = (GridIndex / 16) ? Padding : 0.0f;
517   Объявляет — float YOffset = (GridIndex / 16) * (BlockSize.Y + Padding);
518   Объявляет — float XOffset = (GridIndex % 16) * (BlockSize.X + Padding);
519   Объявляет — FVector2D DragShadowLocation = FVector2D(XOffset, YOffset);
521   Если (PlaceholderIndex.IsSet() && (GridIndex == PlaceholderIndex))
523     Вызывает ArrangedChildren.AddWidget(AllottedGeometry.MakeChild(DragShadow.ToSharedRef(), DragShadowLocation, BlockSize))
525   Иначе
525     Если (ColorIndex < ColorBlocks.Num())
527       Вызывает ArrangedChildren.AddWidget(AllottedGeometry.MakeChild(ColorBlocks[ColorIndex].ToSharedRef(), FVector2D(XOffset, YOffset), BlockSize))
528       Операция — ColorIndex++
```

<a id="sym-1166810"></a>

## SThemeColorBlocksBar::ComputeDesiredSize

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 533 · function

```
FVector2D SThemeColorBlocksBar::ComputeDesiredSize(float) const
```

AST · строки 533–549

```
535 Объявляет — const bool bPlaceholderExists = PlaceholderIndex.IsSet();
536 Объявляет — const bool bAddDeleteButtonVisible = !ThemesViewer->IsRecentsThemeActive();
537 Объявляет — const int32 NumColorBlocks = bPlaceholderExists ? ColorBlocks.Num() + 1 : ColorBlocks.Num();
538 Объявляет — const int32 NumGridBlocks = bAddDeleteButtonVisible ? NumColorBlocks + 3 : NumColorBlocks + 2;
540 Объявляет — const FVector2D BlockSize = FVector2D(24.0f, 24.0f);
541 Объявляет — constexpr float Padding = 2.0f;
543 Объявляет — int32 NumColorRows = ((NumGridBlocks - 1) / 16) + 1;
544 Объявляет — float SizeY = (NumColorRows * (BlockSize.Y + Padding)) - Padding;
546 Объявляет — float SizeX = (16 * (BlockSize.X + Padding)) - Padding;
548 Возвращает FVector2D(SizeX, SizeY)
```

<a id="sym-1166811"></a>

## SThemeColorBlocksBar::GetChildren

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 551 · function

```
FChildren * SThemeColorBlocksBar::GetChildren()
```

Применяет унарный оператор & к Children и возвращает результат.

AST · строки 551–554

```
553 Возвращает &Children
```

<a id="sym-1166812"></a>

## SThemeColorBlocksBar::OnDragEnter

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 556 · function

```
void SThemeColorBlocksBar::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 556–563

```
558 Объявляет — TSharedPtr<FColorDragDrop> DragDropOperation = DragDropEvent.GetOperationAs<FColorDragDrop>();
559 Если ( DragDropOperation.IsValid() )
561   Вызывает DragDropOperation->MarkForAdd()
```

<a id="sym-1166813"></a>

## SThemeColorBlocksBar::OnDragLeave

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 565 · function

```
void SThemeColorBlocksBar::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 565–573

```
567 Объявляет — TSharedPtr<FColorDragDrop> DragDropOperation = DragDropEvent.GetOperationAs<FColorDragDrop>();
568 Если ( DragDropOperation.IsValid() )
570   Вызывает DragDropOperation->MarkForDelete()
571   Вызывает PlaceholderIndex.Reset()
```

<a id="sym-1166814"></a>

## SThemeColorBlocksBar::OnDragOver

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 575 · function

```
FReply SThemeColorBlocksBar::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 575–609

```
577 Объявляет — TSharedPtr<FColorDragDrop> DragDropOperation = DragDropEvent.GetOperationAs<FColorDragDrop>();
578 Если ( DragDropOperation.IsValid() )
580   Объявляет — const FVector2D DragLocation = MyGeometry.AbsoluteToLocal(DragDropEvent.GetScreenSpacePosition());
582   Объявляет — constexpr int32 BlockSizeWithPadding = 26;
583   Объявляет — const int32 GridX = DragLocation.X / BlockSizeWithPadding;
584   Объявляет — const int32 GridY = DragLocation.Y / BlockSizeWithPadding;
586   Если ((GridY == 0) && (GridX < 2))
589     Вызывает DragDropOperation->MarkForAdd()
590     Записывает в PlaceholderIndex значение 3
592   Иначе
592     Если ((GridY == 0) && (GridX == 2))
595       Вызывает DragDropOperation->MarkForDelete()
596       Вызывает PlaceholderIndex.Reset()
598     Иначе
600       Вызывает DragDropOperation->MarkForAdd()
601       Объявляет — const int32 NewPlaceholderIndex = (GridY * 16) + GridX;
602       Записывает в PlaceholderIndex значение FMath::Clamp(NewPlaceholderIndex, 3, ColorBlocks.Num() + 3)
605   Возвращает FReply::Handled()
608 Возвращает FReply::Unhandled()
```

<a id="sym-1166815"></a>

## SThemeColorBlocksBar::OnDrop

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 611 · function

```
FReply SThemeColorBlocksBar::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 611–632

```
613 Объявляет — TSharedPtr<FColorDragDrop> DragDropOperation = DragDropEvent.GetOperationAs<FColorDragDrop>();
614 Если ( DragDropOperation.IsValid() )
617   Если (PlaceholderIndex.IsSet() && PlaceholderIndex.GetValue() >= 3)
619     Объявляет — const int32 AddIndex = PlaceholderIndex.GetValue() - 3;
620     Вызывает AddNewColorBlock(DragDropOperation->Color, AddIndex, true)
623   Вызывает PlaceholderIndex.Reset()
624   Вызывает DragDropOperation->MarkForDelete()
626   Возвращает FReply::Handled()
628 Иначе
630   Возвращает FReply::Unhandled()
```

<a id="sym-1166816"></a>

## SThemeColorBlocksBar::AddNewColorBlock

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 634 · function

```
void SThemeColorBlocksBar::AddNewColorBlock(FLinearColor Color,int32 InsertPosition,bool bAllowRepeat)
```

AST · строки 634–659

```
637 Если (ColorTheme == ThemesViewer->GetRecents())
639   Завершает вызов без значения
643 Объявляет — bool bIsRepeatColor = false;
644 Объявляет — const TArray<TSharedPtr<FColorInfo>>& Colors = ColorTheme->GetColors();
645 Если (Colors.Num() > 0)
647   Объявляет — TSharedPtr<FColorInfo> NewestColor = Colors[0];
648   Если (NewestColor->Color->Equals(Color))
650     Записывает в bIsRepeatColor значение true
654 Если (!bIsRepeatColor || bAllowRepeat)
656   Вызывает ColorTheme->InsertNewColor(MakeShareable(new FLinearColor(Color)), InsertPosition)
657   Вызывает SColorThemesViewer::SaveColorThemesToIni()
```

<a id="sym-1166817"></a>

## SThemeColorBlocksBar::AddToRecents

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 661 · function

```
void SThemeColorBlocksBar::AddToRecents(FLinearColor Color)
```

AST · строки 661–680

```
663 Если (TSharedPtr<FColorTheme> Recents = ThemesViewer->GetRecents())
666   Объявляет — constexpr int32 MaxNumRecentRows = 3;
667   Объявляет — constexpr int32 MaxNumRecentColors = ((MaxNumRecentRows - 1) * 16) + 14;
670   Если (Recents->GetColors().Num() == MaxNumRecentColors)
672     Объявляет — TSharedPtr<FColorInfo> OldestColor = Recents->GetColors().Last();
673     Вызывает Recents->RemoveColor(OldestColor->Color)
676   Вызывает Recents->InsertNewColor(MakeShareable(new FLinearColor(Color)), 0)
678   Вызывает SColorThemesViewer::SaveColorThemesToIni()
```

<a id="sym-1166818"></a>

## SThemeColorBlocksBar::IsRecentsThemeActive

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 682 · function

```
bool SThemeColorBlocksBar::IsRecentsThemeActive() const
```

Возвращает результат ThemesViewer->IsRecentsThemeActive без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 682–685

```
684 Возвращает ThemesViewer->IsRecentsThemeActive()
```

<a id="sym-1166819"></a>

## SThemeColorBlocksBar::RemoveColorBlock

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 687 · function

```
int32 SThemeColorBlocksBar::RemoveColorBlock(TSharedPtr<FLinearColor> ColorToRemove)
```

AST · строки 687–694

```
689 Объявляет — int32 Position = ColorTheme->RemoveColor(ColorToRemove);
691 Вызывает SColorThemesViewer::SaveColorThemesToIni()
693 Возвращает Position
```

<a id="sym-1166820"></a>

## SThemeColorBlocksBar::RemoveRefreshCallback

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 696 · function

```
void SThemeColorBlocksBar::RemoveRefreshCallback()
```

AST · строки 696–699

```
697 Пустое тело функции.
```

<a id="sym-1166821"></a>

## SThemeColorBlocksBar::AddRefreshCallback

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 701 · function

```
void SThemeColorBlocksBar::AddRefreshCallback()
```

AST · строки 701–704

```
702 Пустое тело функции.
```

<a id="sym-1166822"></a>

## SThemeColorBlocksBar::OnThemeChanged

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 706 · function

```
void SThemeColorBlocksBar::OnThemeChanged()
```

AST · строки 706–716

```
709 Вызывает ColorTheme->OnRefresh().Remove(RefreshCallbackHandle)
712 Записывает в ColorTheme значение ThemesViewer->GetCurrentColorTheme()
713 Записывает в RefreshCallbackHandle значение ColorTheme->OnRefresh().Add(RefreshCallback)
715 Вызывает Refresh()
```

<a id="sym-1166823"></a>

## SThemeColorBlocksBar::OnAddButtonClicked

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 718 · function

```
FReply SThemeColorBlocksBar::OnAddButtonClicked()
```

AST · строки 718–726

```
720 Если (OnGetActiveColor.IsBound())
722   Объявляет — const FLinearColor ActiveColor = OnGetActiveColor.Execute();
723   Вызывает AddNewColorBlock(ActiveColor, 0)
725 Возвращает FReply::Handled()
```

<a id="sym-1166824"></a>

## SThemeColorBlocksBar::ShowDeleteButton

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 728 · function

```
void SThemeColorBlocksBar::ShowDeleteButton()
```

Выполняет присваивание bShowDeleteButton из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 728–731

```
730 Записывает в bShowDeleteButton значение true
```

<a id="sym-1166825"></a>

## SThemeColorBlocksBar::HideDeleteButton

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 733 · function

```
void SThemeColorBlocksBar::HideDeleteButton()
```

Выполняет присваивание bShowDeleteButton из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 733–736

```
735 Записывает в bShowDeleteButton значение false
```

<a id="sym-1166826"></a>

## SThemeColorBlocksBar::Refresh

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 738 · function

```
void SThemeColorBlocksBar::Refresh()
```

AST · строки 738–768

```
740 Вызывает Children.Empty()
742 Вызывает Children.Add(ThemesViewer.ToSharedRef())
743 Вызывает Children.Add(AddDeleteOverlay.ToSharedRef())
745 Вызывает ColorBlocks.Empty()
746 Вызывает check(ColorTheme.IsValid())
748 Объявляет — const TArray< TSharedPtr<FColorInfo> >& Theme = ColorTheme->GetColors();
749 Цикл — for (int32 ColorIndex = 0; ColorIndex < Theme.Num(); ++ColorIndex)
751   Объявляет — const bool bSupportsDrag = (ColorTheme != ThemesViewer->GetRecents());
753   Вызывает ColorBlocks.Add( SNew(SThemeColorBlock) .Color(Theme[ColorIndex]->Color) .ColorInfo(Theme[ColorIndex]) .OnSelectColor(OnSelectColor) .Parent(SharedThis(this)) .ShowTrashCallback(this, &SThemeColorBlocksBar::ShowDeleteButton) .HideTrashCallback(this, &SThemeColorBlocksBar::HideDeleteButton) .UseSRGB(bUseSRGB) .UseAlpha(bUseAlpha) .SupportsDrag(bSupportsDrag) )
766   Вызывает Children.Add(ColorBlocks.Last().ToSharedRef())
```

<a id="sym-1166827"></a>

## SThemeColorBlocksBar::SetPlaceholderGrabOffset

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 770 · function

```
void SThemeColorBlocksBar::SetPlaceholderGrabOffset(FVector2D GrabOffset)
```

AST · строки 770–773

```
771 Пустое тело функции.
```

<a id="sym-1166828"></a>

## SThemeColorBlocksBar::GetAddButtonVisibility

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 775 · function

```
EVisibility SThemeColorBlocksBar::GetAddButtonVisibility() const
```

Выбирает возвращаемое выражение по условию bShowDeleteButton. При истинном условии вычисляется EVisibility::Hidden, при ложном — EVisibility::Visible.

AST · строки 775–778

```
777 Возвращает bShowDeleteButton ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-1166829"></a>

## SThemeColorBlocksBar::GetDeleteButtonVisibility

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 780 · function

```
EVisibility SThemeColorBlocksBar::GetDeleteButtonVisibility() const
```

Выбирает возвращаемое выражение по условию bShowDeleteButton. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Hidden.

AST · строки 780–783

```
782 Возвращает bShowDeleteButton ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1166830"></a>

## SThemeColorBlocksBar::Construct

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 785 · function

```
void SThemeColorBlocksBar::Construct(const FArguments & InArgs)
```

AST · строки 785–841

```
787 Записывает в OnSelectColor значение InArgs._OnSelectColor
788 Записывает в OnGetActiveColor значение InArgs._OnGetActiveColor
789 Записывает в bUseSRGB значение InArgs._UseSRGB
790 Записывает в bUseAlpha значение InArgs._UseAlpha
792 Записывает в ThemesViewer значение SNew(SColorThemesViewer)
793 Вызывает ThemesViewer->OnCurrentThemeChanged().AddSP(this, &SThemeColorBlocksBar::OnThemeChanged)
795 Записывает в RefreshCallback значение FSimpleDelegate::CreateSP(this, &SThemeColorBlocksBar::Refresh)
797 Записывает в ColorTheme значение ThemesViewer->GetCurrentColorTheme()
798 Записывает в RefreshCallbackHandle значение ColorTheme->OnRefresh().Add(RefreshCallback)
800 Записывает в DragShadow значение SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ColorPicker.RoundedInputBorderHovered")) .Padding(FMargin(1.0f, 1.0f)) [ SNew(SBox) .WidthOverride(22.0f) .HeightOverride(22.0f) [ SNullWidget::NullWidget ] ]
812 Записывает в AddDeleteOverlay значение SNew(SOverlay) + SOverlay::Slot() [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("ColorPicker.AddButton")) .ContentPadding(FMargin(4.0)) .Visibility(this, &SThemeColorBlocksBar::GetAddButtonVisibility) .ToolTipText(LOCTEXT("AddToThemeTooltip", "Add the currently selected color to the current color theme")) .OnClicked(this, &SThemeColorBlocksBar::OnAddButtonClicked) .Content() [ SNew(SImage).Image(FAppStyle::Get().GetBrush("Icons.Plus")) ] ] + SOverlay::Slot() [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("ColorPicker.DeleteButton")) .ContentPadding(FMargin(4.0)) .Visibility(this, &SThemeColorBlocksBar::GetDeleteButtonVisibility) .ToolTipText(LOCTEXT("DeleteFromThemeTooltip", "Delete this color from the current color theme")) .Content() [ SNew(SImage).Image(FAppStyle::Get().GetBrush("Icons.Delete")) ] ]
840 Вызывает Refresh()
```

<a id="sym-1166831"></a>

## SColorThemeBar::Construct

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 844 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void SColorThemeBar::Construct(const FArguments & InArgs)
```

AST · строки 844–882

```
846 Записывает в ColorTheme значение InArgs._ColorTheme.Get()
847 Записывает в OnCurrentThemeChanged значение InArgs._OnCurrentThemeChanged
848 Записывает в ShowTrashCallback значение InArgs._ShowTrashCallback
849 Записывает в HideTrashCallback значение InArgs._HideTrashCallback
850 Записывает в bUseSRGB значение InArgs._UseSRGB
851 Записывает в bUseAlpha значение InArgs._UseAlpha
853 Операция — this->ChildSlot [ SNew(SBox) .Padding(5.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(ThemeNameText, STextBlock) .Text(this, &SColorThemeBar::GetThemeName) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 10)) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ SNew(SThemeColorBlocksBar) .ColorTheme(InArgs._ColorTheme) .ShowTrashCallback(ShowTrashCallback) .HideTrashCallback(HideTrashCallback) .EmptyText(LOCTEXT("NoColorsText", "No Colors Added Yet")) .UseSRGB(bUseSRGB) .UseAlpha(bUseAlpha) ] ] ]
```

<a id="sym-1166832"></a>

## SColorThemeBar::GetThemeName

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 884 · function

```
FText SColorThemeBar::GetThemeName() const
```

AST · строки 884–887

```
886 Возвращает FText::FromString(ColorTheme.Pin()->Name)
```

<a id="sym-1166833"></a>

## SColorThemeBar::OnMouseButtonDown

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 889 · function

```
FReply SColorThemeBar::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 889–899

```
891 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
893   Вызывает OnCurrentThemeChanged.ExecuteIfBound(ColorTheme.Pin())
895   Возвращает FReply::Handled()
898 Возвращает FReply::Unhandled()
```

<a id="sym-1166834"></a>

## SColorThemesViewer::Construct

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 909 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SColorThemesViewer::Construct(const FArguments & InArgs)
```

AST · строки 909–956

```
911 Если (!Recents.IsValid())
913   Записывает в Recents значение MakeShared<FColorTheme>()
916 Вызывает LoadColorThemesFromIni()
918 Если (!CurrentlySelectedThemePtr.IsValid())
920   Записывает в CurrentlySelectedThemePtr значение Recents
923 Вызывает SAssignNew(RenameTextBox, SEditableTextBox) .IsEnabled(false) .OnTextCommitted(this, &SColorThemesViewer::CommitThemeName) .ClearKeyboardFocusOnCommit(false) .SelectAllTextWhenFocused(true) .MaximumLength(128)
930 Записывает в MultiBoxWidget значение SNew(SMultiBoxWidget)
931 Вызывает RefreshMenuWidget()
933 Операция — ChildSlot [ SNew(SComboButton) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("ColorPicker.ThemesComboButton")) .OnMenuOpenChanged(this, &SColorThemesViewer::OnMenuOpenChanged) .ToolTipText(LOCTEXT("ColorThemeComboButtonToolTip", "Color Theme Options")) .VAlign(VAlign_Center) .MenuContent() [ MultiBoxWidget.ToSharedRef() ] .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .MinWidth(16) .MaxWidth(16) [ SNew(SImage).Image(this, &SColorThemesViewer::GetComboButtonImage) ] ] ]
```

<a id="sym-1166835"></a>

## SColorThemesViewer::MenuToStandardNoReturn

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 959 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SColorThemesViewer::MenuToStandardNoReturn()
```

AST · строки 959–962

```
960 Пустое тело функции.
```

<a id="sym-1166836"></a>

## SColorThemesViewer::GetCurrentColorTheme

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 964 · function

```
TSharedPtr<FColorTheme> SColorThemesViewer::GetCurrentColorTheme() const
```

AST · строки 964–967

```
966 Возвращает CurrentlySelectedThemePtr.IsValid() ? CurrentlySelectedThemePtr.Pin() : ColorThemes[0]
```

<a id="sym-1166837"></a>

## SColorThemesViewer::GetRecents

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 969 · function

```
TSharedPtr<FColorTheme> SColorThemesViewer::GetRecents() const
```

AST · строки 969–972

```
971 Возвращает Recents
```

<a id="sym-1166838"></a>

## SColorThemesViewer::GetComboButtonImage

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 974 · function

```
const FSlateBrush * SColorThemesViewer::GetComboButtonImage() const
```

AST · строки 974–977

```
976 Возвращает IsRecentsThemeActive() ? FAppStyle::Get().GetBrush("Icons.Recent") : FAppStyle::Get().GetBrush("ColorPicker.ColorThemesSmall")
```

<a id="sym-1166839"></a>

## SColorThemesViewer::IsRecentsThemeActive

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 979 · function

```
bool SColorThemesViewer::IsRecentsThemeActive() const
```

AST · строки 979–982

```
981 Возвращает (CurrentlySelectedThemePtr == Recents)
```

<a id="sym-1166840"></a>

## SColorThemesViewer::OnMenuOpenChanged

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 984 · function

```
void SColorThemesViewer::OnMenuOpenChanged(bool bIsOpen)
```

AST · строки 984–990

```
986 Если (!bIsOpen)
988   Вызывает StopRename()
```

<a id="sym-1166841"></a>

## SColorThemesViewer::BuildMenu

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 992 · function

```
void SColorThemesViewer::BuildMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 992–1096

```
994 Вызывает MenuBuilder.BeginSection("RecentsSection")
996 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RecentsTheme", "Recents"), LOCTEXT("RecentsThemeToolTip", "Recently used colors"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Recent"), FUIAction( FExecuteAction::CreateSP(this, &SColorThemesViewer::SetCurrentColorTheme, Recents), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SColorThemesViewer::IsRecentsThemeActive) ), NAME_None, EUserInterfaceActionType::RadioButton )
1009 Вызывает MenuBuilder.EndSection()
1011 Вызывает MenuBuilder.BeginSection("SavedThemes", LOCTEXT("SavedThemes", "Saved Color Themes"))
1013 Перебор — for (const TSharedPtr<FColorTheme>& ColorTheme : ColorThemes)
1016   Объявляет — FMenuEntryParams MenuEntryParams;
1017   Записывает в MenuEntryParams.LabelOverride значение FText::FromString(ColorTheme->Name)
1018   Записывает в MenuEntryParams.ToolTipOverride значение FText::FromString(ColorTheme->Name)
1019   Записывает в MenuEntryParams.IconOverride значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "ColorPicker.ColorThemesSmall")
1020   Записывает в MenuEntryParams.UserInterfaceActionType значение EUserInterfaceActionType::RadioButton
1021   Записывает в MenuEntryParams.DirectActions значение FUIAction( FExecuteAction::CreateSP(this, &SColorThemesViewer::SetCurrentColorTheme, ColorTheme), FCanExecuteAction(), FIsActionChecked::CreateLambda([ColorTheme] { return (CurrentlySelectedThemePtr == ColorTheme); }) )
1026   Записывает в MenuEntryParams.ExtensionHook значение NAME_None
1028   Если (CurrentlySelectedThemePtr == ColorTheme && RenameTextBox->IsEnabled())
1030     Вызывает RenameTextBox->SetText(FText::FromString(ColorTheme->Name))
1031     Записывает в MenuEntryParams.EntryWidget значение RenameTextBox.ToSharedRef()
1034   Вызывает MenuBuilder.AddMenuEntry(MenuEntryParams)
1037 Вызывает MenuBuilder.EndSection()
1039 Вызывает MenuBuilder.AddMenuSeparator()
1041 Вызывает MenuBuilder.BeginSection("AddThemeSection")
1043 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CreateNewTheme", "Create New Theme"), LOCTEXT("CreateNewThemeTooltip", "Create New Theme"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.PlusCircle"), FUIAction( FExecuteAction::CreateSP(this, &SColorThemesViewer::NewColorTheme), FCanExecuteAction() ), NAME_None, EUserInterfaceActionType::CollapsedButton )
1055 Вызывает MenuBuilder.EndSection()
1057 Вызывает MenuBuilder.BeginSection("EditCurrentThemeSection", LOCTEXT("EditThemeSection", "Edit Current Theme"))
1059 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RenameTheme", "Rename"), LOCTEXT("RenameThemeToolTip", "Rename the currently selected color theme"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Rename"), FUIAction( FExecuteAction::CreateSP(this, &SColorThemesViewer::StartRename), FCanExecuteAction::CreateLambda([this]() { return !IsRecentsThemeActive(); }) ), NAME_None, EUserInterfaceActionType::CollapsedButton )
1071 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DuplicateTheme", "Duplicate"), LOCTEXT("DuplicateThemeTooltip", "Duplicate the currently selected color theme"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Duplicate"), FUIAction( FExecuteAction::CreateSP(this, &SColorThemesViewer::DuplicateColorTheme), FCanExecuteAction::CreateLambda([this]() { return !IsRecentsThemeActive(); }) ), NAME_None, EUserInterfaceActionType::CollapsedButton )
1083 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DeleteTheme", "Delete"), LOCTEXT("DeleteThemeTooltip", "Delete the currently selected color theme"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Delete"), FUIAction( FExecuteAction::CreateSP(this, &SColorThemesViewer::DeleteColorTheme), FCanExecuteAction::CreateLambda([this]() { return !IsRecentsThemeActive(); }) ), NAME_None, EUserInterfaceActionType::CollapsedButton )
1095 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1166842"></a>

## SColorThemesViewer::BuildMenu::__anone9f43ef00202

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 1024 · function

```
SColorThemesViewer::BuildMenu::__anone9f43ef00202
```

Лямбда AST · строки 1024–1024

```
1024 Захват лямбды — [ColorTheme]
1024 Возвращает (CurrentlySelectedThemePtr == ColorTheme)
```

<a id="sym-1166843"></a>

## SColorThemesViewer::BuildMenu::__anone9f43ef00302

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 1065 · function

```
SColorThemesViewer::BuildMenu::__anone9f43ef00302()
```

Лямбда AST · строки 1065–1065

```
1065 Захват лямбды — [this]
1065 Возвращает !IsRecentsThemeActive()
```

<a id="sym-1166844"></a>

## SColorThemesViewer::BuildMenu::__anone9f43ef00402

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 1077 · function

```
SColorThemesViewer::BuildMenu::__anone9f43ef00402()
```

Лямбда AST · строки 1077–1077

```
1077 Захват лямбды — [this]
1077 Возвращает !IsRecentsThemeActive()
```

<a id="sym-1166845"></a>

## SColorThemesViewer::BuildMenu::__anone9f43ef00502

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 1089 · function

```
SColorThemesViewer::BuildMenu::__anone9f43ef00502()
```

Лямбда AST · строки 1089–1089

```
1089 Захват лямбды — [this]
1089 Возвращает !IsRecentsThemeActive()
```

<a id="sym-1166846"></a>

## SColorThemesViewer::RefreshMenuWidget

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 1098 · function

```
void SColorThemesViewer::RefreshMenuWidget()
```

AST · строки 1098–1103

```
1100 Объявляет — FMenuBuilder MenuBuilder(false, nullptr);
1101 Вызывает BuildMenu(MenuBuilder)
1102 Вызывает MultiBoxWidget->UpdateMultiBoxWidget(MenuBuilder.GetMultiBox())
```

<a id="sym-1166847"></a>

## SColorThemesViewer::StartRename

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 1105 · function

```
void SColorThemesViewer::StartRename()
```

AST · строки 1105–1110

```
1107 Вызывает RenameTextBox->SetEnabled(true)
1108 Вызывает RefreshMenuWidget()
1109 Вызывает FSlateApplication::Get().SetKeyboardFocus(RenameTextBox.ToSharedRef())
```

<a id="sym-1166848"></a>

## SColorThemesViewer::StopRename

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 1112 · function

```
void SColorThemesViewer::StopRename()
```

AST · строки 1112–1116

```
1114 Вызывает RenameTextBox->SetEnabled(false)
1115 Вызывает RefreshMenuWidget()
```

<a id="sym-1166849"></a>

## SColorThemesViewer::SetUseAlpha

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 1118 · function

```
void SColorThemesViewer::SetUseAlpha(const TAttribute<bool> & InUseAlpha)
```

AST · строки 1118–1120

```
1119 Пустое тело функции.
```

<a id="sym-1166850"></a>

## SColorThemesViewer::SetCurrentColorTheme

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 1122 · function

```
void SColorThemesViewer::SetCurrentColorTheme(TSharedPtr<FColorTheme> NewTheme)
```

AST · строки 1122–1134

```
1125 Записывает в CurrentlySelectedThemePtr значение NewTheme
1126 Вызывает CurrentThemeChangedEvent.Broadcast()
1128 Если (FPaths::FileExists(GEditorPerProjectIni) && CurrentlySelectedThemePtr.IsValid())
1130   Вызывает GConfig->SetString(TEXT("ColorPickerUI"), TEXT("CurrentTheme"), *CurrentlySelectedThemePtr.Pin()->Name, GEditorPerProjectIni)
1133 Вызывает StopRename()
```

<a id="sym-1166851"></a>

## SColorThemesViewer::IsColorTheme

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 1136 · function

```
TSharedPtr<FColorTheme> SColorThemesViewer::IsColorTheme(const FString & ThemeName)
```

AST · строки 1136–1148

```
1139 Цикл — for (int32 ThemeIndex = 0; ThemeIndex < ColorThemes.Num(); ++ThemeIndex)
1141   Объявляет — const TSharedPtr<FColorTheme>& ColorTheme = ColorThemes[ThemeIndex];
1142   Если ( ColorTheme->Name == ThemeName )
1144     Возвращает ColorTheme
1147 Возвращает TSharedPtr<FColorTheme>()
```

<a id="sym-1166852"></a>

## SColorThemesViewer::GetColorTheme

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 1150 · function

```
TSharedPtr<FColorTheme> SColorThemesViewer::GetColorTheme(const FString & ThemeName)
```

AST · строки 1150–1159

```
1153 Объявляет — TSharedPtr<FColorTheme> ColorTheme = IsColorTheme(ThemeName);
1154 Если ( !ColorTheme.IsValid() )
1156   Записывает в ColorTheme значение NewColorTheme(ThemeName)
1158 Возвращает ColorTheme
```

<a id="sym-1166853"></a>

## SColorThemesViewer::MakeUniqueThemeName

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 1161 · function

```
FString SColorThemesViewer::MakeUniqueThemeName(const FString & ThemeName)
```

AST · строки 1161–1172

```
1164 Объявляет — int32 ThemeID = 1;
1165 Объявляет — FString NewThemeName = ThemeName;
1166 Цикл с условием — while ( IsColorTheme(NewThemeName).IsValid() )
1168   Записывает в NewThemeName значение ThemeName + FString::Printf( TEXT( " %d" ), ThemeID )
1169   Операция — ThemeID++
1171 Возвращает NewThemeName
```

<a id="sym-1166854"></a>

## SColorThemesViewer::NewColorTheme

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 1174 · function

```
TSharedPtr<FColorTheme> SColorThemesViewer::NewColorTheme(const FString & ThemeName,const TArray<TSharedPtr<FColorInfo>> & ThemeColors)
```

AST · строки 1174–1181

```
1177 Вызывает check( ThemeName.Len() > 0 )
1178 Объявляет — const FString NewThemeName = MakeUniqueThemeName( ThemeName );
1179 Вызывает ColorThemes.Add(MakeShareable(new FColorTheme( NewThemeName, ThemeColors )))
1180 Возвращает ColorThemes.Last()
```

<a id="sym-1166855"></a>

## SColorThemesViewer::GetDefaultColorTheme

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 1183 · function

```
TSharedPtr<FColorTheme> SColorThemesViewer::GetDefaultColorTheme(bool bCreateNew)
```

AST · строки 1183–1192

```
1186 Объявляет — const FText Name = LOCTEXT("NewThemeName", "New Theme");
1187 Если ( bCreateNew )
1189   Возвращает NewColorTheme( Name.ToString() )
1191 Возвращает GetColorTheme( Name.ToString() )
```

<a id="sym-1166856"></a>

## SColorThemesViewer::CommitThemeName

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 1194 · function

```
void SColorThemesViewer::CommitThemeName(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 1194–1201

```
1196 Если (InCommitType == ETextCommit::OnEnter)
1198   Вызывает UpdateThemeNameFromTextBox()
1199   Вызывает StopRename()
```

<a id="sym-1166857"></a>

## SColorThemesViewer::UpdateThemeNameFromTextBox

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 1203 · function

```
void SColorThemesViewer::UpdateThemeNameFromTextBox()
```

AST · строки 1203–1217

```
1206 Объявляет — const FString Name = RenameTextBox->GetText().ToString();
1207 Если (GetCurrentColorTheme()->Name != Name)
1209   Записывает в GetCurrentColorTheme()->Name значение MakeUniqueThemeName(Name)
1210   Вызывает SaveColorThemesToIni()
1212   Если (FPaths::FileExists(GEditorPerProjectIni) && CurrentlySelectedThemePtr.IsValid())
1214     Вызывает GConfig->SetString(TEXT("ColorPickerUI"), TEXT("CurrentTheme"), *CurrentlySelectedThemePtr.Pin()->Name, GEditorPerProjectIni)
```

<a id="sym-1166858"></a>

## SColorThemesViewer::NewColorTheme

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 1219 · function

```
void SColorThemesViewer::NewColorTheme()
```

AST · строки 1219–1227

```
1222 Объявляет — TSharedPtr<FColorTheme> NewTheme = GetDefaultColorTheme(true);
1223 Вызывает SaveColorThemesToIni()
1225 Вызывает SetCurrentColorTheme(NewTheme)
1226 Вызывает StartRename()
```

<a id="sym-1166859"></a>

## SColorThemesViewer::DuplicateColorTheme

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 1229 · function

```
void SColorThemesViewer::DuplicateColorTheme()
```

AST · строки 1229–1244

```
1232 Объявляет — TArray< TSharedPtr<FColorInfo> > NewColors;
1233 Объявляет — const TArray< TSharedPtr<FColorInfo> >& CurrentColors = CurrentlySelectedThemePtr.Pin()->GetColors();
1234 Цикл — for (int32 ColorIndex = 0; ColorIndex < CurrentColors.Num(); ++ColorIndex)
1236   Вызывает NewColors.Add(MakeShareable(new FColorInfo(CurrentColors[ColorIndex]->Color, CurrentColors[ColorIndex]->Label)))
1238 Объявляет — const FText Name = FText::Format(LOCTEXT("CopyThemeNameAppend", "{0} Copy"), FText::FromString(CurrentlySelectedThemePtr.Pin()->Name));
1239 Объявляет — TSharedPtr<FColorTheme> NewTheme = NewColorTheme( Name.ToString(), NewColors );
1240 Вызывает SaveColorThemesToIni()
1242 Вызывает SetCurrentColorTheme(NewTheme)
1243 Вызывает StartRename()
```

<a id="sym-1166860"></a>

## SColorThemesViewer::DeleteColorTheme

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 1246 · function

```
void SColorThemesViewer::DeleteColorTheme()
```

AST · строки 1246–1261

```
1249 Вызывает ColorThemes.Remove(GetCurrentColorTheme())
1251 Если (!ColorThemes.Num())
1254   Вызывает GetDefaultColorTheme()
1257 Вызывает SetCurrentColorTheme(Recents)
1258 Вызывает SaveColorThemesToIni()
1260 Вызывает RefreshMenuWidget()
```

<a id="sym-1166861"></a>

## SColorThemesViewer::LoadColorThemesFromIni

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 1263 · function

```
void SColorThemesViewer::LoadColorThemesFromIni()
```

AST · строки 1263–1353

```
1265 Если (FPaths::FileExists(GEditorPerProjectIni))
1268   Объявляет — bool bThemesRemaining = true;
1269   Объявляет — int32 ThemeID = 0;
1270   Цикл с условием — while (bThemesRemaining)
1272     Объявляет — const FString ThemeName = GConfig->GetStr(TEXT("ColorThemes"), *FString::Printf(TEXT("Theme%i"), ThemeID), GEditorPerProjectIni);
1273     Если (!ThemeName.IsEmpty())
1275       Объявляет — TSharedPtr<FColorTheme> ColorTheme = GetColorTheme(ThemeName);
1276       Вызывает check( ColorTheme.IsValid() )
1277       Объявляет — bool bColorsRemaining = true;
1278       Объявляет — int32 ColorID = 0;
1279       Цикл с условием — while (bColorsRemaining)
1281         Объявляет — const FString ColorString = GConfig->GetStr(TEXT("ColorThemes"), *FString::Printf(TEXT("Theme%iColor%i"), ThemeID, ColorID), GEditorPerProjectIni);
1282         Если (!ColorString.IsEmpty())
1285           Объявляет — FLinearColor Color;
1286           Вызывает Color.InitFromString(ColorString)
1287           Если ( ColorTheme->FindApproxColor( Color ) == INDEX_NONE )
1289             Объявляет — TSharedPtr<FColorInfo> NewColor = MakeShareable(new FColorInfo(MakeShareable(new FLinearColor(Color))));
1290             Объявляет — const FString LabelString = GConfig->GetStr(TEXT("ColorThemes"), *FString::Printf(TEXT("Theme%iLabel%i"), ThemeID, ColorID), GEditorPerProjectIni);
1291             Если (!LabelString.IsEmpty())
1293               Записывает в NewColor->Label значение FText::FromString(LabelString)
1295             Вызывает ColorTheme->InsertNewColor(NewColor, 0)
1297           Операция — ++ColorID
1299         Иначе
1301           Записывает в bColorsRemaining значение false
1304       Операция — ++ThemeID
1306     Иначе
1308       Записывает в bThemesRemaining значение false
1313   Объявляет — bool bColorsRemaining = true;
1314   Объявляет — int32 ColorID = 0;
1315   Цикл с условием — while (bColorsRemaining)
1317     Объявляет — const FString ColorString = GConfig->GetStr(TEXT("RecentColors"), *FString::Printf(TEXT("Color%i"), ColorID), GEditorPerProjectIni);
1318     Если (!ColorString.IsEmpty())
1321       Объявляет — FLinearColor Color;
1322       Вызывает Color.InitFromString(ColorString)
1323       Если (Recents->FindApproxColor(Color) == INDEX_NONE)
1325         Объявляет — TSharedPtr<FColorInfo> NewColor = MakeShareable(new FColorInfo(MakeShareable(new FLinearColor(Color))));
1326         Вызывает Recents->InsertNewColor(NewColor, 0)
1328       Операция — ++ColorID
1330     Иначе
1332       Записывает в bColorsRemaining значение false
1337 Если (!ColorThemes.Num())
1340   Вызывает GetDefaultColorTheme()
1344 Если (FPaths::FileExists(GEditorPerProjectIni))
1346   Объявляет — const FString ThemeName = GConfig->GetStr(TEXT("ColorPickerUI"), TEXT("CurrentTheme"), GEditorPerProjectIni);
1348   Если (TSharedPtr<FColorTheme>* CurrentTheme = Algo::FindBy(ColorThemes, ThemeName, &FColorTheme::Name))
1350     Записывает в CurrentlySelectedThemePtr значение *CurrentTheme
```

<a id="sym-1166862"></a>

## SColorThemesViewer::SaveColorThemesToIni

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorThemes.cpp, строка 1355 · function

```
void SColorThemesViewer::SaveColorThemesToIni()
```

AST · строки 1355–1388

```
1357 Если (FPaths::FileExists(GEditorPerProjectIni))
1360   Вызывает GConfig->EmptySection(TEXT("ColorThemes"), GEditorPerProjectIni)
1362   Цикл — for (int32 ThemeIndex = 0; ThemeIndex < ColorThemes.Num(); ++ThemeIndex)
1364     Объявляет — const TSharedPtr<FColorTheme>& Theme = ColorThemes[ThemeIndex];
1365     Вызывает GConfig->SetString(TEXT("ColorThemes"), *FString::Printf(TEXT("Theme%i"), ThemeIndex), *Theme->Name, GEditorPerProjectIni)
1367     Объявляет — const TArray< TSharedPtr<FColorInfo> >& Colors = Theme->GetColors();
1368     Цикл — for (int32 ColorIndex = 0; ColorIndex < Colors.Num(); ++ColorIndex)
1370       Объявляет — const TSharedPtr<FLinearColor>& Color = Colors[ColorIndex]->Color;
1371       Объявляет — const FText& Label = Colors[ColorIndex]->Label;
1372       Вызывает GConfig->SetString(TEXT("ColorThemes"), *FString::Printf(TEXT("Theme%iColor%i"), ThemeIndex, ColorIndex), *Color->ToString(), GEditorPerProjectIni)
1373       Вызывает GConfig->SetString(TEXT("ColorThemes"), *FString::Printf(TEXT("Theme%iLabel%i"), ThemeIndex, ColorIndex), *Label.ToString(), GEditorPerProjectIni)
1378   Вызывает GConfig->EmptySection(TEXT("RecentColors"), GEditorPerProjectIni)
1380   Объявляет — const TArray< TSharedPtr<FColorInfo> >& Colors = Recents->GetColors();
1381   Цикл — for (int32 ColorIndex = 0; ColorIndex < Colors.Num(); ++ColorIndex)
1383     Объявляет — const TSharedPtr<FLinearColor>& Color = Colors[ColorIndex]->Color;
1384     Объявляет — const FText& Label = Colors[ColorIndex]->Label;
1385     Вызывает GConfig->SetString(TEXT("RecentColors"), *FString::Printf(TEXT("Color%i"), ColorIndex), *Color->ToString(), GEditorPerProjectIni)
```

<a id="sym-1166863"></a>

## SColorValueSlider::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorValueSlider.h, строка 32 · function

```
SColorValueSlider::SLATE_BEGIN_ARGS(SColorValueSlider)
```

AST · строки 32–37

```
33 Инициализирует — : _SelectedColor() , _OnValueChanged() , _OnMouseCaptureBegin() , _OnMouseCaptureEnd()
37 Пустое тело функции.
```

<a id="sym-1166864"></a>

## SColorValueSlider::SLATE_ATTRIBUTE

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorValueSlider.h, строка 40 · function

```
SColorValueSlider::SLATE_ATTRIBUTE(FLinearColor,SelectedColor)
```

Границы Ctags · строки 40–61

```
55 Записывает в SelectorImage значение FCoreStyle::Get().GetBrush("ColorPicker.Selector")
57 Записывает в OnValueChanged значение InArgs._OnValueChanged
58 Записывает в OnMouseCaptureBegin значение InArgs._OnMouseCaptureBegin
59 Записывает в OnMouseCaptureEnd значение InArgs._OnMouseCaptureEnd
60 Записывает в SelectedColor значение InArgs._SelectedColor
```

<a id="sym-1166865"></a>

## SColorValueSlider::OnPaint

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorValueSlider.h, строка 63 · function

```
int32 SColorValueSlider::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 63–99

```
65 Объявляет — const bool bIsEnabled = ShouldBeEnabled(bParentEnabled);
66 Объявляет — const ESlateDrawEffect DrawEffects = bIsEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
68 Объявляет — FLinearColor FullValueColor = SelectedColor.Get();
69 Записывает в FullValueColor.B значение FullValueColor.A = 1.f
70 Объявляет — FLinearColor StopColor = FullValueColor.HSVToLinearRGB();
72 Объявляет — TArray<FSlateGradientStop> GradientStops;
73 Вызывает GradientStops.Add(FSlateGradientStop(FVector2D::ZeroVector, FLinearColor(0.0f, 0.0f, 0.0f, 1.0f)))
74 Вызывает GradientStops.Add(FSlateGradientStop(AllottedGeometry.Size, StopColor))
76 Вызывает FSlateDrawElement::MakeGradient( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), GradientStops, Orient_Vertical, MyCullingRect, DrawEffects )
86 Объявляет — float Value = SelectedColor.Get().B;
87 Объявляет — FVector2D RelativeSelectedPosition = FVector2D(Value, 0.5f);
89 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry( RelativeSelectedPosition*AllottedGeometry.Size - SelectorImage->ImageSize*0.5, SelectorImage->ImageSize ), SelectorImage, MyCullingRect, DrawEffects, InWidgetStyle.GetColorAndOpacityTint() * SelectorImage->GetTint( InWidgetStyle ) )
98 Возвращает LayerId + 1
```

<a id="sym-1166866"></a>

## SColorValueSlider::OnMouseButtonDown

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorValueSlider.h, строка 101 · function

```
FReply SColorValueSlider::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 101–113

```
103 Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
105   Вызывает OnMouseCaptureBegin.ExecuteIfBound()
107   Возвращает FReply::Handled().CaptureMouse( SharedThis(this) )
109 Иначе
111   Возвращает FReply::Unhandled()
```

<a id="sym-1166867"></a>

## SColorValueSlider::OnMouseButtonUp

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorValueSlider.h, строка 115 · function

```
FReply SColorValueSlider::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 115–127

```
117 Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && HasMouseCapture() )
119   Вызывает OnMouseCaptureEnd.ExecuteIfBound()
121   Возвращает FReply::Handled().ReleaseMouseCapture()
123 Иначе
125   Возвращает FReply::Unhandled()
```

<a id="sym-1166868"></a>

## SColorValueSlider::OnMouseMove

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorValueSlider.h, строка 129 · function

```
FReply SColorValueSlider::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 129–146

```
131 Если (!HasMouseCapture())
133   Возвращает FReply::Unhandled()
136 Объявляет — FVector2D LocalMouseCoordinate = MyGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() );
137 Объявляет — FVector2D Location = LocalMouseCoordinate / (MyGeometry.Size);
138 Объявляет — float Value = FMath::Clamp(Location.X, 0.f, 1.f);
140 Объявляет — FLinearColor NewColor = SelectedColor.Get();
141 Записывает в NewColor.B значение Value
143 Вызывает OnValueChanged.ExecuteIfBound(NewColor)
145 Возвращает FReply::Handled()
```

<a id="sym-1166869"></a>

## SColorValueSlider::OnMouseButtonDoubleClick

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorValueSlider.h, строка 148 · function

```
FReply SColorValueSlider::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает FReply::Handled()
```

<a id="sym-1166870"></a>

## SColorValueSlider::ComputeDesiredSize

Source/Runtime/AppFramework/Private/Widgets/Colors/SColorValueSlider.h, строка 153 · function

```
FVector2D SColorValueSlider::ComputeDesiredSize(float) const
```

AST · строки 153–156

```
155 Возвращает SelectorImage->ImageSize * 2.f
```

<a id="sym-1166871"></a>

## SEyeDropperButton::Construct

Source/Runtime/AppFramework/Private/Widgets/Colors/SEyeDropperButton.cpp, строка 12 · function

```
void SEyeDropperButton::Construct(const FArguments & InArgs)
```

AST · строки 12–51

```
14 Записывает в OnValueChanged значение InArgs._OnValueChanged
15 Записывает в OnBegin значение InArgs._OnBegin
16 Записывает в OnComplete значение InArgs._OnComplete
17 Записывает в DisplayGamma значение InArgs._DisplayGamma
21 Вызывает SButton::Construct( SButton::FArguments() .ContentPadding(FMargin(2.0f, 2.5f)) .OnClicked(this, &SEyeDropperButton::OnClicked) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("ColorPicker.EyeDropperLarge")) .ToolTipText(LOCTEXT("EyeDropperButton_ToolTip", "Activates the eye-dropper for selecting a colored pixel from any window.")) .ColorAndOpacity(this, &SEyeDropperButton::GetDropperImageColor) ] + SOverlay::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("EscapeCue", "Esc")) .ToolTipText(LOCTEXT("EyeDropperEscapeCue_ToolTip", "Hit Escape key to stop the eye dropper")) .Visibility(this, &SEyeDropperButton::GetEscapeTextVisibility) ] ] ] )
```

<a id="sym-1166872"></a>

## SEyeDropperButton::ResetDropperModeStates

Source/Runtime/AppFramework/Private/Widgets/Colors/SEyeDropperButton.cpp, строка 53 · function

```
void SEyeDropperButton::ResetDropperModeStates()
```

AST · строки 53–58

```
55 Записывает в bWasClickActivated значение false
56 Записывает в bWasLeft значение false
57 Записывает в bWasReEntered значение false
```

<a id="sym-1166873"></a>

## SEyeDropperButton::OnPreTick

Source/Runtime/AppFramework/Private/Widgets/Colors/SEyeDropperButton.cpp, строка 60 · function

```
void SEyeDropperButton::OnPreTick(float InDeltaTime)
```

AST · строки 60–84

```
62 Если (bWasClickActivated)
64   Если (HasMouseCapture() && bWasLeft && !bWasReEntered)
66     Объявляет — FVector2D CurrentCursorPosition = FSlateApplication::Get().GetCursorPos();
67     Если (CurrentCursorPosition != LastCursorPosition)
71       Объявляет — float Gamma = DisplayGamma.Get(2.2f) / 2.2f;
72       Объявляет — FLinearColor ScreenColor = FPlatformApplicationMisc::GetScreenPixelColor(CurrentCursorPosition, Gamma);
73       Вызывает OnValueChanged.ExecuteIfBound(ScreenColor)
76     Записывает в LastCursorPosition значение CurrentCursorPosition
79   Завершает вызов без значения
82 Вызывает LastCursorPosition.Reset()
83 Вызывает FSlateApplication::Get().OnPreTick().RemoveAll(this)
```

<a id="sym-1166874"></a>

## SEyeDropperButton::OnMouseButtonDown

Source/Runtime/AppFramework/Private/Widgets/Colors/SEyeDropperButton.cpp, строка 86 · function

```
FReply SEyeDropperButton::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 86–95

```
89 Если ( !HasMouseCapture() )
91   Вызывает ResetDropperModeStates()
94 Возвращает SButton::OnMouseButtonDown(MyGeometry, MouseEvent)
```

<a id="sym-1166875"></a>

## SEyeDropperButton::OnMouseButtonUp

Source/Runtime/AppFramework/Private/Widgets/Colors/SEyeDropperButton.cpp, строка 97 · function

```
FReply SEyeDropperButton::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 97–139

```
100 Объявляет — bool bDeactivating = false;
101 Если ( bWasClickActivated )
103   Записывает в bDeactivating значение true
109 Записывает в bWasClicked значение false
110 Объявляет — FReply Reply = SButton::OnMouseButtonUp(MyGeometry, MouseEvent);
113 Если ( bDeactivating )
115   Вызывает ResetDropperModeStates()
117   Вызывает Reply.ReleaseMouseCapture()
119   Объявляет — const bool bCancelled = false;
120   Вызывает OnComplete.ExecuteIfBound(bCancelled)
122 Иначе
122   Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && bWasClicked )
126     Записывает в bWasClickActivated значение true
127     Записывает в bWasLeft значение false
128     Записывает в bWasReEntered значение false
130     Вызывает OnBegin.ExecuteIfBound()
132     Вызывает Reply.CaptureMouse(this->AsShared())
134     Вызывает FSlateApplication::Get().OnPreTick().AddSP(this, &SEyeDropperButton::OnPreTick)
136 Записывает в bWasClicked значение false
138 Возвращает Reply
```

<a id="sym-1166876"></a>

## SEyeDropperButton::OnMouseMove

Source/Runtime/AppFramework/Private/Widgets/Colors/SEyeDropperButton.cpp, строка 141 · function

```
FReply SEyeDropperButton::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 141–163

```
144 Если ( HasMouseCapture() && bWasClickActivated )
146   Если ( IsMouseOver(MyGeometry, MouseEvent) )
148     Если ( bWasLeft )
151       Записывает в bWasReEntered значение true
154   Иначе
157     Записывает в bWasLeft значение true
158     Записывает в bWasReEntered значение false
162 Возвращает SButton::OnMouseMove(MyGeometry, MouseEvent)
```

<a id="sym-1166877"></a>

## SEyeDropperButton::OnMouseCaptureLost

Source/Runtime/AppFramework/Private/Widgets/Colors/SEyeDropperButton.cpp, строка 165 · function

```
void SEyeDropperButton::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

AST · строки 165–176

```
167 Если (bWasClickActivated && bWasLeft && !bWasReEntered)
171   Вызывает ResetDropperModeStates()
173   Объявляет — const bool bCancelled = false;
174   Вызывает OnComplete.ExecuteIfBound(bCancelled)
```

<a id="sym-1166878"></a>

## SEyeDropperButton::OnKeyDown

Source/Runtime/AppFramework/Private/Widgets/Colors/SEyeDropperButton.cpp, строка 178 · function

```
FReply SEyeDropperButton::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 178–199

```
181 Если ( InKeyEvent.GetKey() == EKeys::Escape && HasMouseCapture() && bWasClickActivated )
185   Вызывает ResetDropperModeStates()
188   Вызывает FSlateApplication::Get().QueryCursor()
190   Объявляет — FReply ReleaseReply = FReply::Handled().ReleaseMouseCapture();
192   Объявляет — const bool bCancelled = true;
193   Вызывает OnComplete.ExecuteIfBound(bCancelled)
195   Возвращает ReleaseReply
198 Возвращает FReply::Unhandled()
```

<a id="sym-1166879"></a>

## SEyeDropperButton::OnCursorQuery

Source/Runtime/AppFramework/Private/Widgets/Colors/SEyeDropperButton.cpp, строка 201 · function

```
FCursorReply SEyeDropperButton::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 201–211

```
204 Если ( HasMouseCapture() && bWasClickActivated && bWasLeft && !bWasReEntered )
207   Возвращает FCursorReply::Cursor(EMouseCursor::EyeDropper)
210 Возвращает SButton::OnCursorQuery(MyGeometry, CursorEvent)
```

<a id="sym-1166880"></a>

## SEyeDropperButton::OnClicked

Source/Runtime/AppFramework/Private/Widgets/Colors/SEyeDropperButton.cpp, строка 213 · function

```
FReply SEyeDropperButton::OnClicked()
```

AST · строки 213–218

```
216 Записывает в bWasClicked значение true
217 Возвращает FReply::Handled()
```

<a id="sym-1166881"></a>

## SEyeDropperButton::GetEscapeTextVisibility

Source/Runtime/AppFramework/Private/Widgets/Colors/SEyeDropperButton.cpp, строка 220 · function

```
EVisibility SEyeDropperButton::GetEscapeTextVisibility() const
```

AST · строки 220–228

```
223 Если ( HasMouseCapture() && bWasClickActivated )
225   Возвращает EVisibility::Visible
227 Возвращает EVisibility::Hidden
```

<a id="sym-1166882"></a>

## SEyeDropperButton::GetDropperImageColor

Source/Runtime/AppFramework/Private/Widgets/Colors/SEyeDropperButton.cpp, строка 230 · function

```
FSlateColor SEyeDropperButton::GetDropperImageColor() const
```

AST · строки 230–238

```
233 Если ( HasMouseCapture() && bWasClickActivated )
235   Возвращает FLinearColor(0.3f, 0.3f, 0.3f, 1.0f)
237 Возвращает FSlateColor::UseForeground()
```

<a id="sym-1166883"></a>

## SEyeDropperButton::IsMouseOver

Source/Runtime/AppFramework/Private/Widgets/Colors/SEyeDropperButton.cpp, строка 240 · function

```
bool SEyeDropperButton::IsMouseOver(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent) const
```

AST · строки 240–243

```
242 Возвращает MyGeometry.IsUnderLocation(MouseEvent.GetScreenSpacePosition())
```

<a id="sym-1166884"></a>

## SEyeDropperButton::DECLARE_DELEGATE_OneParam

Source/Runtime/AppFramework/Private/Widgets/Colors/SEyeDropperButton.h, строка 24 · function

```
SEyeDropperButton::DECLARE_DELEGATE_OneParam(FOnDropperComplete,bool)
```

Границы Ctags · строки 24–31

```
31 Пустое тело функции.
```

<a id="sym-1166885"></a>

## SEyeDropperButton::SLATE_EVENT

Source/Runtime/AppFramework/Private/Widgets/Colors/SEyeDropperButton.h, строка 34 · prototype

```
SEyeDropperButton::SLATE_EVENT(FOnLinearColorValueChanged,OnValueChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Invoked when a new value is selected by the dropper
```

<a id="sym-1166886"></a>

## SEyeDropperButton::OnMouseButtonDown

Source/Runtime/AppFramework/Private/Widgets/Colors/SEyeDropperButton.h, строка 49 · prototype

```
FReply SEyeDropperButton::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166874)

<a id="sym-1166887"></a>

## SEyeDropperButton::OnMouseButtonUp

Source/Runtime/AppFramework/Private/Widgets/Colors/SEyeDropperButton.h, строка 50 · prototype

```
FReply SEyeDropperButton::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166875)

<a id="sym-1166888"></a>

## SEyeDropperButton::OnMouseMove

Source/Runtime/AppFramework/Private/Widgets/Colors/SEyeDropperButton.h, строка 51 · prototype

```
FReply SEyeDropperButton::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166876)

<a id="sym-1166889"></a>

## SEyeDropperButton::OnKeyDown

Source/Runtime/AppFramework/Private/Widgets/Colors/SEyeDropperButton.h, строка 52 · prototype

```
FReply SEyeDropperButton::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166878)

<a id="sym-1166890"></a>

## SEyeDropperButton::OnCursorQuery

Source/Runtime/AppFramework/Private/Widgets/Colors/SEyeDropperButton.h, строка 53 · prototype

```
FCursorReply SEyeDropperButton::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166879)

<a id="sym-1166891"></a>

## SEyeDropperButton::OnMouseCaptureLost

Source/Runtime/AppFramework/Private/Widgets/Colors/SEyeDropperButton.h, строка 54 · prototype

```
void SEyeDropperButton::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166877)

<a id="sym-1166892"></a>

## SEyeDropperButton::OnClicked

Source/Runtime/AppFramework/Private/Widgets/Colors/SEyeDropperButton.h, строка 58 · prototype

```
FReply SEyeDropperButton::OnClicked()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166880)

<a id="sym-1166893"></a>

## SEyeDropperButton::GetEscapeTextVisibility

Source/Runtime/AppFramework/Private/Widgets/Colors/SEyeDropperButton.h, строка 60 · prototype

```
EVisibility SEyeDropperButton::GetEscapeTextVisibility() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166881)

<a id="sym-1166894"></a>

## SEyeDropperButton::GetDropperImageColor

Source/Runtime/AppFramework/Private/Widgets/Colors/SEyeDropperButton.h, строка 62 · prototype

```
FSlateColor SEyeDropperButton::GetDropperImageColor() const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166882)

<a id="sym-1166895"></a>

## SEyeDropperButton::IsMouseOver

Source/Runtime/AppFramework/Private/Widgets/Colors/SEyeDropperButton.h, строка 64 · prototype

```
bool SEyeDropperButton::IsMouseOver(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent) const
```

[Разбор связанной реализации](symbols-1167.md#sym-1166883)

<a id="sym-1166896"></a>

## SEyeDropperButton::OnPreTick

Source/Runtime/AppFramework/Private/Widgets/Colors/SEyeDropperButton.h, строка 66 · prototype

```
void SEyeDropperButton::OnPreTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1167.md#sym-1166873)

<a id="sym-1166897"></a>

## SEyeDropperButton::ResetDropperModeStates

Source/Runtime/AppFramework/Private/Widgets/Colors/SEyeDropperButton.h, строка 67 · prototype

```
void SEyeDropperButton::ResetDropperModeStates()
```

[Разбор связанной реализации](symbols-1167.md#sym-1166872)

<a id="sym-1166898"></a>

## SummonPerfTestSuite

Source/Runtime/AppFramework/Private/Widgets/Testing/SPerfSuite.cpp, строка 15 · function

```
void SummonPerfTestSuite()
```

AST · строки 15–51

```
18 Вызывает FModuleManager::LoadModuleChecked<ISlateReflectorModule>("SlateReflector")
20 Объявляет — auto SpawnTableViewTesting = [](const FSpawnTabArgs&) -> TSharedRef<SDockTab> { return SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ MakeTableViewTesting() ]; };
29 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner("TableViewTesting", FOnSpawnTab::CreateLambda(SpawnTableViewTesting))
31 Объявляет — TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout( "PerfTestSuite_Layout" ) ->AddArea ( FTabManager::NewArea(1920,1200) ->Split ( FTabManager::NewStack() ->AddTab("TableViewTesting", ETabState::OpenedTab) ) ) ->AddArea ( FTabManager::NewArea(640,800) ->Split ( FTabManager::NewStack()->AddTab("WidgetReflector", ETabState::OpenedTab) ) );
50 Вызывает FGlobalTabmanager::Get()->RestoreFrom(Layout, TSharedPtr<SWindow>())
```

<a id="sym-1166899"></a>

## SummonPerfTestSuite::__anon295ccdce0102

Source/Runtime/AppFramework/Private/Widgets/Testing/SPerfSuite.cpp, строка 21 · function

```
TSharedRef<SDockTab> SummonPerfTestSuite::__anon295ccdce0102(const FSpawnTabArgs&)
```

Лямбда AST · строки 21–27

```
20 Захват лямбды — []
22 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ MakeTableViewTesting() ]
```

<a id="sym-1166900"></a>

## RegisterStarshipGalleryTabSpawner

Source/Runtime/AppFramework/Private/Widgets/Testing/SStarshipSuite.cpp, строка 24 · function

```
void RegisterStarshipGalleryTabSpawner()
```

AST · строки 24–35

```
26 Объявляет — auto SpawnGallery = [](const FSpawnTabArgs&) -> TSharedRef<SDockTab> { return SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ MakeStarshipGallery() ]; };
34 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(StarshipGalleryTabName, FOnSpawnTab::CreateLambda(SpawnGallery))
```

<a id="sym-1166901"></a>

## RegisterStarshipGalleryTabSpawner::__anoneddd81af0102

Source/Runtime/AppFramework/Private/Widgets/Testing/SStarshipSuite.cpp, строка 27 · function

```
TSharedRef<SDockTab> RegisterStarshipGalleryTabSpawner::__anoneddd81af0102(const FSpawnTabArgs&)
```

Лямбда AST · строки 27–33

```
26 Захват лямбды — []
28 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ MakeStarshipGallery() ]
```

<a id="sym-1166902"></a>

## UnregisterStarshipGalleryTabSpawner

Source/Runtime/AppFramework/Private/Widgets/Testing/SStarshipSuite.cpp, строка 37 · function

```
void UnregisterStarshipGalleryTabSpawner()
```

AST · строки 37–40

```
39 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(StarshipGalleryTabName)
```

<a id="sym-1166903"></a>

## RestoreStarshipSuite

Source/Runtime/AppFramework/Private/Widgets/Testing/SStarshipSuite.cpp, строка 42 · function

```
void RestoreStarshipSuite()
```

AST · строки 42–64

```
46 Вызывает FModuleManager::LoadModuleChecked<ISlateReflectorModule>("SlateReflector")
48 Вызывает RegisterStarshipGalleryTabSpawner()
50 Объявляет — TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout( "StarshipSuite_Layout" ) ->AddArea ( FTabManager::NewArea(1230, 900) ->Split ( FTabManager::NewStack() ->AddTab(StarshipGalleryTabName, ETabState::OpenedTab) ->AddTab("WidgetReflector", ETabState::OpenedTab) ->SetForegroundTab(FName(StarshipGalleryTabName)) ) );
63 Вызывает FGlobalTabmanager::Get()->RestoreFrom(Layout, TSharedPtr<SWindow>())
```

<a id="sym-1166904"></a>

## __anon24c998e10111::TestTransformCalculus

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 118 · function

```
bool __anon24c998e10111::TestTransformCalculus()
```

AST · строки 118–294

```
120 Объявляет — float uniScale = 5.8f;
121 Объявляет — FVector trans(5, 6, 7);
122 Объявляет — FQuat quat(FVector(1, 2, 3).GetSafeNormal(), 33.5f);
123 Объявляет — FRotator rot(7, 8, 9);
124 Объявляет — FMatrix mat = FRotationMatrix::Make(rot);
127 Объявляет — const float& uniScale2 = TransformCast<float>(uniScale);
128 Объявляет — const FVector& trans2 = TransformCast<FVector>(trans);
129 Объявляет — const FQuat& quat2 = TransformCast<FQuat>(quat);
130 Объявляет — const FRotator& rot2 = TransformCast<FRotator>(rot);
131 Объявляет — const FMatrix& mat2 = TransformCast<FMatrix>(mat);
134 Объявляет — auto quat3 = TransformCast<FQuat>(rot);
135 Объявляет — auto rot3 = TransformCast<FRotator>(quat);
138 Записывает в rot3 значение TransformCast<FRotator>(mat)
141 Объявляет — auto mat3 = TransformCast<FMatrix>(uniScale);
142 Записывает в mat3 значение TransformCast<FMatrix>(trans)
143 Записывает в mat3 значение TransformCast<FMatrix>(quat)
144 Записывает в mat3 значение TransformCast<FMatrix>(rot)
147 Объявляет — auto uniScale4 = Concatenate(uniScale, uniScale2);
148 Объявляет — auto trans4 = Concatenate(trans, trans2);
149 Объявляет — auto quat4 = Concatenate(quat, quat2);
150 Объявляет — auto rot4 = Concatenate(rot, rot2);
151 Объявляет — auto mat4 = Concatenate(mat, mat2);
154 Объявляет — FMatrix mat5;
155 Объявляет — FQuat quat5;
157 Записывает в mat5 значение Concatenate(uniScale4, trans4)
158 Записывает в mat5 значение Concatenate(trans4, uniScale4)
159 Записывает в mat5 значение Concatenate(uniScale4, quat4)
160 Записывает в mat5 значение Concatenate(quat4, uniScale4)
161 Записывает в mat5 значение Concatenate(uniScale4, rot4)
162 Записывает в mat5 значение Concatenate(rot4, uniScale4)
163 Записывает в mat5 значение Concatenate(uniScale4, mat4)
164 Записывает в mat5 значение Concatenate(mat4, uniScale4)
166 Записывает в mat5 значение Concatenate(trans4, quat4)
167 Записывает в mat5 значение Concatenate(quat4, trans4)
168 Записывает в mat5 значение Concatenate(trans4, rot4)
169 Записывает в mat5 значение Concatenate(rot4, trans4)
170 Записывает в mat5 значение Concatenate(trans4, mat4)
171 Записывает в mat5 значение Concatenate(mat4, trans4)
173 Записывает в quat5 значение Concatenate(quat4, rot4)
174 Записывает в quat5 значение Concatenate(rot4, quat4)
175 Записывает в mat5 значение Concatenate(quat4, mat4)
176 Записывает в mat5 значение Concatenate(mat4, quat4)
178 Записывает в mat5 значение Concatenate(rot4, mat4)
179 Записывает в mat5 значение Concatenate(mat4, rot4)
181 Записывает в mat5 значение Concatenate(Inverse(trans), rot, trans)
183 Записывает в mat5 значение Concatenate(Inverse(trans), rot, uniScale, trans)
185 Объявляет — FScale2D scale2D(1.4f, 3.2f);
186 Объявляет — FShear2D shear2D(-3.5f, -4.6f);
187 Объявляет — FVector2D trans2D(7, 8);
188 Объявляет — FQuat2D rot2D(1.4f);
189 Объявляет — FMatrix2x2 mat2D(5, 6, 7, 8);
190 Объявляет — FSlateLayoutTransform transformLayout(uniScale, trans2D);
191 Объявляет — FSlateRenderTransform transform2D = ::Concatenate(FScale2D(2, 4), FShear2D(0.5, 2), FQuat2D(FMath::DegreesToRadians(45.0f)), FVector2D(5, 7));
194 Объявляет — const FScale2D& scale2D2 = TransformCast<FScale2D>(scale2D);
195 Объявляет — const FShear2D& shear2D2 = TransformCast<FShear2D>(shear2D);
196 Объявляет — const FVector2D& trans2D2 = TransformCast<FVector2D>(trans2D);
197 Объявляет — const FQuat2D& rot2D2 = TransformCast<FQuat2D>(rot2D);
198 Объявляет — const FMatrix2x2& mat2D2 = TransformCast<FMatrix2x2>(mat2D);
199 Объявляет — const FSlateLayoutTransform& transformLayout2 = TransformCast<FSlateLayoutTransform>(transformLayout);
200 Объявляет — const FSlateRenderTransform& transform2D2 = TransformCast<FSlateRenderTransform>(transform2D);
202 Объявляет — auto scale2D3 = Concatenate(scale2D, scale2D);
203 Объявляет — auto shear2D3 = Concatenate(shear2D, shear2D);
204 Объявляет — auto trans2D3 = Concatenate(trans2D, trans2D);
205 Объявляет — auto rot2D3 = Concatenate(rot2D, rot2D);
206 Объявляет — auto mat2D3 = Concatenate(mat2D, mat2D);
207 Объявляет — auto transformLayout3 = Concatenate(transformLayout, transformLayout);
208 Объявляет — auto transform2D3 = Concatenate(transform2D, transform2D);
211 Записывает в transformLayout3 значение TransformCast<FSlateLayoutTransform>(uniScale)
212 Записывает в transformLayout3 значение TransformCast<FSlateLayoutTransform>(trans2D)
214 Записывает в transform2D3 значение TransformCast<FSlateRenderTransform>(uniScale)
215 Записывает в transform2D3 значение TransformCast<FSlateRenderTransform>(scale2D)
216 Записывает в transform2D3 значение TransformCast<FSlateRenderTransform>(shear2D)
217 Записывает в transform2D3 значение TransformCast<FSlateRenderTransform>(trans2D)
218 Записывает в transform2D3 значение TransformCast<FSlateRenderTransform>(rot2D)
219 Записывает в transform2D3 значение TransformCast<FSlateRenderTransform>(mat2D)
220 Записывает в transform2D3 значение TransformCast<FSlateRenderTransform>(transformLayout)
223 Записывает в scale2D3 значение Concatenate(uniScale, scale2D)
224 Записывает в scale2D3 значение Concatenate(scale2D, uniScale)
226 Объявляет — auto transformLayout4 = Concatenate(transformLayout, transformLayout);
227 Записывает в transformLayout4 значение Concatenate(uniScale, trans2D)
228 Записывает в transformLayout4 значение Concatenate(trans2D, uniScale)
230 Записывает в transformLayout4 значение Concatenate(uniScale, transformLayout)
231 Записывает в transformLayout4 значение Concatenate(trans2D, transformLayout)
232 Записывает в transformLayout4 значение Concatenate(transformLayout, uniScale)
233 Записывает в transformLayout4 значение Concatenate(transformLayout, trans2D)
235 Объявляет — auto transform2D4 = Concatenate(transform2D, transform2D);
237 Записывает в transform2D4 значение Concatenate(trans2D, scale2D)
238 Записывает в transform2D4 значение Concatenate(trans2D, shear2D)
239 Записывает в transform2D4 значение Concatenate(trans2D, rot2D)
240 Записывает в transform2D4 значение Concatenate(trans2D, mat2D)
241 Записывает в transform2D4 значение Concatenate(trans2D, transform2D)
242 Записывает в transform2D4 значение Concatenate(scale2D, transformLayout)
243 Записывает в transform2D4 значение Concatenate(scale2D, transform2D)
244 Записывает в transform2D4 значение Concatenate(shear2D, transformLayout)
245 Записывает в transform2D4 значение Concatenate(shear2D, transform2D)
246 Записывает в transform2D4 значение Concatenate(rot2D, transformLayout)
247 Записывает в transform2D4 значение Concatenate(rot2D, transform2D)
248 Записывает в transform2D4 значение Concatenate(mat2D, transformLayout)
249 Записывает в transform2D4 значение Concatenate(mat2D, transform2D)
250 Записывает в transform2D4 значение Concatenate(transformLayout, transform2D)
252 Записывает в transform2D4 значение Concatenate(scale2D, trans2D)
253 Записывает в transform2D4 значение Concatenate(shear2D, trans2D)
254 Записывает в transform2D4 значение Concatenate(rot2D, trans2D)
255 Записывает в transform2D4 значение Concatenate(mat2D, trans2D)
256 Записывает в transform2D4 значение Concatenate(transform2D, trans2D)
257 Записывает в transform2D4 значение Concatenate(transformLayout, scale2D)
258 Записывает в transform2D4 значение Concatenate(transform2D, scale2D)
259 Записывает в transform2D4 значение Concatenate(transformLayout, shear2D)
260 Записывает в transform2D4 значение Concatenate(transform2D, shear2D)
261 Записывает в transform2D4 значение Concatenate(transformLayout, rot2D)
262 Записывает в transform2D4 значение Concatenate(transform2D, rot2D)
263 Записывает в transform2D4 значение Concatenate(transformLayout, mat2D)
264 Записывает в transform2D4 значение Concatenate(transform2D, mat2D)
265 Записывает в transform2D4 значение Concatenate(transform2D, transformLayout)
267 Объявляет — auto mat2D4 = Concatenate(scale2D, shear2D);
268 Записывает в mat2D4 значение Concatenate(scale2D, rot2D)
269 Записывает в mat2D4 значение Concatenate(scale2D, mat2D)
271 Записывает в mat2D4 значение Concatenate(shear2D, scale2D)
272 Записывает в mat2D4 значение Concatenate(rot2D, scale2D)
273 Записывает в mat2D4 значение Concatenate(mat2D, scale2D)
275 Записывает в mat2D4 значение Concatenate(shear2D, rot2D)
276 Записывает в mat2D4 значение Concatenate(shear2D, mat2D)
278 Записывает в mat2D4 значение Concatenate(rot2D, shear2D)
279 Записывает в mat2D4 значение Concatenate(mat2D, shear2D)
281 Записывает в mat2D4 значение Concatenate(rot2D, mat2D)
283 Записывает в mat2D4 значение Concatenate(mat2D, rot2D)
285 Объявляет — auto matRot = Concatenate(FRotationMatrix::Make(FRotator(0.0f, 17.5f, 0.0f)), FRotationMatrix::Make(FRotator(12.4f, 5.7f, 29.0f)));
286 Объявляет — auto quatRot = Concatenate(FQuat(FRotator(0.0f, 17.5f, 0.0f)), FQuat(FRotator(12.4f, 5.7f, 29.0f)));
288 Объявляет — FVector vec(3.0f, 4.0f, 5.0f);
289 Объявляет — auto matRotRes = TransformPoint(matRot, vec);
290 Объявляет — auto quatRotRes = TransformPoint(quatRot, vec);
293 Возвращает true
```

<a id="sym-1166905"></a>

## FOnPaintHandlerParams::FOnPaintHandlerParams

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 306 · function

```
FOnPaintHandlerParams::FOnPaintHandlerParams(const FGeometry & InGeometry,const FSlateRect & InClippingRect,FSlateWindowElementList & InOutDrawElements,int32 InLayer,bool bInEnabled)
```

AST · строки 306–313

```
307 Инициализирует — : Geometry( InGeometry ) , ClippingRect( InClippingRect ) , OutDrawElements( InOutDrawElements ) , Layer( InLayer ) , bEnabled( bInEnabled )
312 Пустое тело функции.
```

<a id="sym-1166906"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 318 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(int32,FOnPaintHandler,const FOnPaintHandlerParams &)
```

Явное объявление · строки 318–318

```
Объявляет одноадресный делегат. Аргументы объявления — (int32,FOnPaintHandler,const FOnPaintHandlerParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1166907"></a>

## SCustomPaintWidget::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 327 · function

```
SCustomPaintWidget::SLATE_BEGIN_ARGS(SCustomPaintWidget)
```

AST · строки 327–329

```
328 Инициализирует — : _OnPaintHandler()
329 Пустое тело функции.
```

<a id="sym-1166908"></a>

## SCustomPaintWidget::SLATE_EVENT

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 331 · function

```
SCustomPaintWidget::SLATE_EVENT(FOnPaintHandler,OnPaintHandler)
```

Выполняет присваивание OnPaintHandler из InArgs._OnPaintHandler. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 331–342

```
341 Записывает в OnPaintHandler значение InArgs._OnPaintHandler
```

<a id="sym-1166909"></a>

## SCustomPaintWidget::ComputeDesiredSize

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 344 · function

```
FVector2D SCustomPaintWidget::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами 128, 128. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–347

```
346 Возвращает FVector2D(128, 128)
```

<a id="sym-1166910"></a>

## SCustomPaintWidget::OnPaint

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 349 · function

```
int32 SCustomPaintWidget::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 349–366

```
351 Если ( OnPaintHandler.IsBound() )
353   Объявляет — FOnPaintHandlerParams Params( AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, bParentEnabled && IsEnabled() );
354   Вызывает OnPaintHandler.Execute( Params )
356 Иначе
358   Вызывает FSlateDrawElement::MakeDebugQuad( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry() )
365 Возвращает SCompoundWidget::OnPaint( Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled && IsEnabled() )
```

<a id="sym-1166911"></a>

## SDynamicBrushTest::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 375 · function

```
SDynamicBrushTest::SLATE_BEGIN_ARGS(SDynamicBrushTest)
```

AST · строки 375–375

```
375 Пустое тело функции.
```

<a id="sym-1166912"></a>

## SDynamicBrushTest::SLATE_END_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 376 · function

```
SDynamicBrushTest::SLATE_END_ARGS()
```

Границы Ctags · строки 376–425

```
380 Операция — ChildSlot [ SNew( SVerticalBox ) + SVerticalBox::Slot() .FillHeight(1.0f) .HAlign( HAlign_Left ) .VAlign( VAlign_Top ) [ SNew( SBorder ) [ SNew( SBox ) .WidthOverride( 128 ) .HeightOverride( 128 ) [ SNew( SImage ) .Image( this, &SDynamicBrushTest::GetImage ) ] ] ] + SVerticalBox::Slot() .FillHeight(.2f) .HAlign( HAlign_Left ) [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .AutoWidth() [ SNew( SEditableTextBox ) .Text( this, &SDynamicBrushTest::GetFilenameText ) .HintText( LOCTEXT("DynamicBrushTestLabel", "Type in full path to an image (png)") ) .OnTextCommitted( this, &SDynamicBrushTest::LoadImage ) ] + SHorizontalBox::Slot() .AutoWidth() .Padding( 2.0f ) .VAlign( VAlign_Center ) [ SNew( SButton ) .ContentPadding( 1.0f ) .Text( LOCTEXT("ResetLabel", "Reset") ) .OnClicked( this, &SDynamicBrushTest::Reset ) ] ] ]
```

<a id="sym-1166913"></a>

## SDynamicBrushTest::~SDynamicBrushTest

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 427 · function

```
SDynamicBrushTest::~SDynamicBrushTest()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 427–430

```
429 Вызывает Reset()
```

<a id="sym-1166914"></a>

## SDynamicBrushTest::GetImage

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 432 · function

```
const FSlateBrush * SDynamicBrushTest::GetImage() const
```

AST · строки 432–435

```
434 Возвращает DynamicBrush.IsValid() ? DynamicBrush.Get() : FCoreStyle::Get().GetBrush("Checkerboard")
```

<a id="sym-1166915"></a>

## SDynamicBrushTest::LoadImage

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 438 · function

```
void SDynamicBrushTest::LoadImage(const FText & Text,ETextCommit::Type CommitType)
```

AST · строки 438–446

```
440 Записывает в FilenameText значение Text
441 Объявляет — FString Filename = Text.ToString();
443 Объявляет — FName BrushName( *FPaths::GetBaseFilename( Filename, false ) );
445 Записывает в DynamicBrush значение MakeShareable( new FSlateDynamicImageBrush( BrushName, FVector2D(128,128) ) )
```

<a id="sym-1166916"></a>

## SDynamicBrushTest::Reset

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 448 · function

```
FReply SDynamicBrushTest::Reset()
```

AST · строки 448–453

```
450 Записывает в FilenameText значение FText::GetEmpty()
451 Вызывает DynamicBrush.Reset()
452 Возвращает FReply::Handled()
```

<a id="sym-1166917"></a>

## SDynamicBrushTest::GetFilenameText

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 455 · function

```
FText SDynamicBrushTest::GetFilenameText() const
```

AST · строки 455–458

```
457 Возвращает FilenameText
```

<a id="sym-1166918"></a>

## SSplineWithHandles::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 469 · function

```
SSplineWithHandles::SLATE_BEGIN_ARGS(SSplineWithHandles)
```

AST · строки 469–475

```
470 Инициализирует — : _P0(FVector2f(0.f,32.f)) , _P1(FVector2f(100.f, 32.f)) , _P2(FVector2f(0.f,132.f)) , _P3(FVector2f(100.f,132.f)) , _SplineThickness(1.0f)
475 Пустое тело функции.
```

<a id="sym-1166919"></a>

## SSplineWithHandles::SLATE_ARGUMENT

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 476 · function

```
SSplineWithHandles::SLATE_ARGUMENT(FVector2f,P0)
```

Границы Ctags · строки 476–487

```
485 Вызывает SetPoints(InArgs._P0, InArgs._P1, InArgs._P2, InArgs._P3)
486 Записывает в SplineThickness значение InArgs._SplineThickness
```

<a id="sym-1166920"></a>

## SSplineWithHandles::SetPoints

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 489 · function

```
void SSplineWithHandles::SetPoints(FVector2f P0,FVector2f P1,FVector2f P2,FVector2f P3)
```

AST · строки 489–495

```
491 Записывает в BezierPoints[0] значение P0
492 Записывает в BezierPoints[1] значение P1
493 Записывает в BezierPoints[2] значение P2
494 Записывает в BezierPoints[3] значение P3
```

<a id="sym-1166921"></a>

## SSplineWithHandles::SetGradient

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 497 · function

```
void SSplineWithHandles::SetGradient(const TArray<FSlateGradientStop> & InGradient)
```

Выполняет присваивание GradientStops из InGradient. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 497–500

```
499 Записывает в GradientStops значение InGradient
```

<a id="sym-1166922"></a>

## SSplineWithHandles::OnPaint

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 508 · function

```
int32 SSplineWithHandles::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST с фрагментами · строки 508–582

```
510 Объявляет — const bool bEnabled = ShouldBeEnabled(bParentEnabled);
513 Цикл — for (int32 i = 0; i < 4; ++i)
515   Объявляет — const FVector2f RadiusToUse = (i == 0 || i == 3) ? BezierPointRadius : 0.5f*BezierPointRadius;
516   Объявляет — const FLinearColor ColorToUse = (i == 0 || i == 1) ? FLinearColor::Green : FLinearColor::Blue;
518   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(2.f* RadiusToUse), FSlateLayoutTransform(BezierPoints[i]- RadiusToUse)), &WhiteBox, bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, ColorToUse * FLinearColor(1.f, 1.f, 1.f, 0.25f) )
529 Операция — ++LayerId
533 Ветка препроцессора — #ifdef ENABLE_SPLINE_WITH_GRADIENT_TESTING
534   Если (GradientStops.Num() > 0)
538     Объявляет — const FSlateRenderTransform ThisRenderTransform = AllottedGeometry.GetAccumulatedRenderTransform();
539     Объявляет — const FVector2D Hermite_P0 = ThisRenderTransform.TransformPoint(BezierPoints[0]);
540     Объявляет — const FVector2D Hermite_M0 = 3.0f*(ThisRenderTransform.TransformPoint(BezierPoints[1]) - Hermite_P0);
541     Объявляет — const FVector2D Hermite_P1 = ThisRenderTransform.TransformPoint(BezierPoints[3]);
542     Объявляет — const FVector2D Hermite_M1 = 3.0f*(Hermite_P1 - ThisRenderTransform.TransformPoint(BezierPoints[2]));
544     Вызывает FSlateDrawElement::MakeDrawSpaceGradientSpline( OutDrawElements, LayerId, Hermite_P0, Hermite_M0, Hermite_P1, Hermite_M1, GradientStops, SplineThickness.Get() * AllottedGeometry.Scale, bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect )
554     Объявляет — TArray<FSlateGradientStop> GradientStopsForReference= GradientStops;
555     Перебор — for (FSlateGradientStop& SomeStop : GradientStopsForReference)
557       Обновляет SomeStop.Position.X операцией *= с AllottedGeometry.Size.X
559     Вызывает FSlateDrawElement::MakeGradient( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(AllottedGeometry.Size.X, 16), FSlateLayoutTransform()), GradientStopsForReference, Orient_Vertical )
567   Фрагмент с неоднозначным синтаксисом — else
570 Вызывает FSlateDrawElement::MakeCubicBezierSpline( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), BezierPoints[0], BezierPoints[1], BezierPoints[2], BezierPoints[3], SplineThickness.Get() * AllottedGeometry.Scale, bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, FColor::White )
581 Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-1166923"></a>

## SSplineWithHandles::OnMouseButtonDown

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 584 · function

```
FReply SSplineWithHandles::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 584–598

```
586 Если (MouseEvent.GetEffectingButton()==EKeys::LeftMouseButton)
588   Объявляет — const FVector2f LocalCursorPos = UE::Slate::CastToVector2f(MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()));
589   Записывает в PointBeingDragged значение PointIndexFromCursorPos(BezierPoints, LocalCursorPos, 2*BezierPointRadius.X*2*BezierPointRadius.X)
591   Если (PointBeingDragged != INDEX_NONE)
593     Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
597 Возвращает FReply::Unhandled()
```

<a id="sym-1166924"></a>

## SSplineWithHandles::OnMouseButtonUp

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 600 · function

```
FReply SSplineWithHandles::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 600–611

```
602 Если (PointBeingDragged != INDEX_NONE && MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
604   Записывает в PointBeingDragged значение INDEX_NONE
605   Возвращает FReply::Handled().ReleaseMouseCapture()
607 Иначе
609   Возвращает FReply::Unhandled()
```

<a id="sym-1166925"></a>

## SSplineWithHandles::OnMouseMove

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 613 · function

```
FReply SSplineWithHandles::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 613–623

```
615 Если (PointBeingDragged != INDEX_NONE)
617   Объявляет — const FVector2f LocalCursorPos = UE::Slate::CastToVector2f(MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()));
618   Записывает в BezierPoints[PointBeingDragged] значение LocalCursorPos
619   Возвращает FReply::Handled()
622 Возвращает FReply::Unhandled()
```

<a id="sym-1166926"></a>

## SSplineWithHandles::PointIndexFromCursorPos

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 627 · function

```
int32 SSplineWithHandles::PointIndexFromCursorPos(const FVector2f * Points,const FVector2f LocalCursorPos,const float RadiusSquared)
```

AST · строки 627–638

```
629 Цикл — for (int i = 0; i < 4; ++i)
631   Объявляет — const float SizeSquared = (Points[i] - LocalCursorPos).SizeSquared();
632   Если (SizeSquared < RadiusSquared)
634     Возвращает i
637 Возвращает INDEX_NONE
```

<a id="sym-1166927"></a>

## SSplineTest::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 650 · function

```
SSplineTest::SLATE_BEGIN_ARGS(SSplineTest)
```

AST · строки 650–655

```
651 Инициализирует — : _P0(FVector2f(0.f, 32.f)) , _P1(FVector2f(100.f, 32.f)) , _P2(FVector2f(0.f, 132.f)) , _P3(FVector2f(100.f, 132.f))
655 Пустое тело функции.
```

<a id="sym-1166928"></a>

## SSplineTest::SLATE_ARGUMENT

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 656 · function

```
SSplineTest::SLATE_ARGUMENT(FVector2f,P0)
```

Границы Ctags · строки 656–741

```
664 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SSpinBox<float>) .MinValue(0.1f) .MaxValue(20.0f) .Value(this, &SSplineTest::GetSplineThickness) .OnValueChanged(this, &SSplineTest::OnSplineThicknessChanged) ] + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SSpinBox<int32>) .MinValue(0) .MaxValue(16) .OnValueChanged(this, &SSplineTest::OnNumGradientStopsChanged) ] + SHorizontalBox::Slot() [ SNew(SButton) .Text(LOCTEXT("HorizontalHermite", "Horizontal")) .OnClicked_Lambda([this]() { SplineWidget->SetPoints(FVector2f(0.f, 64.f), FVector2f(66.f, 64.f), FVector2f(133.f, 64.f), FVector2f(200.f, 64.f)); return FReply::Handled(); }) ] + SHorizontalBox::Slot() [ SNew(SButton) .Text(LOCTEXT("VerticalHermite", "Vertical")) .OnClicked_Lambda([this]() { SplineWidget->SetPoints(FVector2f(64.f,0.f), FVector2f(64.f, 66.f), FVector2f(64.f, 133.f), FVector2f(64.f, 200.f)); return FReply::Handled(); }) ] + SHorizontalBox::Slot() [ SNew(SButton) .Text(LOCTEXT("HorizontalBendy", "Bendy")) .OnClicked_Lambda([this]() { SplineWidget->SetPoints(FVector2f(64.f, 64.f), FVector2f(128.f, 64.f), FVector2f(64.f, 128.f), FVector2f(128.f, 128.f)); return FReply::Handled(); }) ] + SHorizontalBox::Slot() [ SNew(SButton) .Text(LOCTEXT("HorizontalDoubleBendy", "DoubleBendy")) .OnClicked_Lambda([this]() { SplineWidget->SetPoints(FVector2f(128.f, 128.f), FVector2f(128.f -96.f, 128.f), FVector2f(192.f +96.f, 192.f), FVector2f(192.f, 192.f)); return FReply::Handled(); }) ] ] + SVerticalBox::Slot() .FillHeight(1) [ SAssignNew(SplineWidget, SSplineWithHandles) .P0(InArgs._P0) .P1(InArgs._P1) .P2(InArgs._P2) .P3(InArgs._P3) .SplineThickness(this, &SSplineTest::GetSplineThickness) ] ]
```

<a id="sym-1166929"></a>

## SSplineTest::SLATE_ARGUMENT::__anon24c998e10202

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 693 · function

```
SSplineTest::SLATE_ARGUMENT::__anon24c998e10202()
```

Лямбда AST · строки 693–696

```
692 Захват лямбды — [this]
694 Вызывает SplineWidget->SetPoints(FVector2f(0.f, 64.f), FVector2f(66.f, 64.f), FVector2f(133.f, 64.f), FVector2f(200.f, 64.f))
695 Возвращает FReply::Handled()
```

<a id="sym-1166930"></a>

## SSplineTest::SLATE_ARGUMENT::__anon24c998e10302

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 703 · function

```
SSplineTest::SLATE_ARGUMENT::__anon24c998e10302()
```

Лямбда AST · строки 703–706

```
702 Захват лямбды — [this]
704 Вызывает SplineWidget->SetPoints(FVector2f(64.f,0.f), FVector2f(64.f, 66.f), FVector2f(64.f, 133.f), FVector2f(64.f, 200.f))
705 Возвращает FReply::Handled()
```

<a id="sym-1166931"></a>

## SSplineTest::SLATE_ARGUMENT::__anon24c998e10402

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 713 · function

```
SSplineTest::SLATE_ARGUMENT::__anon24c998e10402()
```

Лямбда AST · строки 713–716

```
712 Захват лямбды — [this]
714 Вызывает SplineWidget->SetPoints(FVector2f(64.f, 64.f), FVector2f(128.f, 64.f), FVector2f(64.f, 128.f), FVector2f(128.f, 128.f))
715 Возвращает FReply::Handled()
```

<a id="sym-1166932"></a>

## SSplineTest::SLATE_ARGUMENT::__anon24c998e10502

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 723 · function

```
SSplineTest::SLATE_ARGUMENT::__anon24c998e10502()
```

Лямбда AST · строки 723–726

```
722 Захват лямбды — [this]
724 Вызывает SplineWidget->SetPoints(FVector2f(128.f, 128.f), FVector2f(128.f -96.f, 128.f), FVector2f(192.f +96.f, 192.f), FVector2f(192.f, 192.f))
725 Возвращает FReply::Handled()
```

<a id="sym-1166933"></a>

## SSplineTest::GetSplineThickness

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 744 · function

```
float SSplineTest::GetSplineThickness() const
```

AST · строки 744–744

```
744 Возвращает SplineThickness
```

<a id="sym-1166934"></a>

## SSplineTest::OnSplineThicknessChanged

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 745 · function

```
void SSplineTest::OnSplineThicknessChanged(float InNewThickness)
```

Выполняет присваивание SplineThickness из InNewThickness. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 745–745

```
745 Записывает в SplineThickness значение InNewThickness
```

<a id="sym-1166935"></a>

## SSplineTest::OnNumGradientStopsChanged

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 746 · function

```
void SSplineTest::OnNumGradientStopsChanged(int32 NewNumGradientStops)
```

AST · строки 746–759

```
748 Объявляет — const auto ColorOne = FLinearColor::MakeRandomColor();
749 Объявляет — const auto ColorTwo = FLinearColor::MakeRandomColor();
751 Объявляет — TArray<FSlateGradientStop> GradientStops;
752 Вызывает GradientStops.Reserve(NewNumGradientStops)
753 Цикл — for (int i = 0; i < NewNumGradientStops; ++i)
756   Вызывает GradientStops.Add( FSlateGradientStop(FVector2f(static_cast<float>(i)/FMath::Max(1,NewNumGradientStops-1), 0.0f), i%2==0 ? ColorOne : ColorTwo) )
758 Вызывает SplineWidget->SetGradient(GradientStops)
```

<a id="sym-1166936"></a>

## SElementTesting::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 770 · function

```
SElementTesting::SLATE_BEGIN_ARGS(SElementTesting)
```

AST · строки 770–770

```
770 Пустое тело функции.
```

<a id="sym-1166937"></a>

## SElementTesting::SLATE_END_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 771 · function

```
SElementTesting::SLATE_END_ARGS()
```

Границы Ctags · строки 771–864

```
780 Записывает в FontScale значение 1.0f
784 Операция — this->ChildSlot [ SNew( SVerticalBox ) + SVerticalBox::Slot() .AutoHeight() .HAlign( HAlign_Right ) [ SNew( SButton ) .Text( LOCTEXT("DisableButton", "Disable") ) .OnClicked( this, &SElementTesting::OnDisableClicked ) ] +SVerticalBox::Slot() .FillHeight(1) [ SAssignNew( VerticalBox, SVerticalBox ) + SVerticalBox::Slot() .FillHeight(1) [ SNew( SCustomPaintWidget ) .OnPaintHandler( this, &SElementTesting::TestBoxElement ) ] + SVerticalBox::Slot() .FillHeight(1) [ SNew( SVerticalBox ) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .Padding( 4.0f ) [ SNew( SSpinBox<float> ) .Delta( .1f ) .Value( this, &SElementTesting::GetFontScale ) .OnValueChanged( this, &SElementTesting::OnScaleValueChanged ) ] + SVerticalBox::Slot() .FillHeight( 1.0f ) [ SNew( SCustomPaintWidget ) .OnPaintHandler( this, &SElementTesting::TestTextElement ) ] ] + SVerticalBox::Slot() .FillHeight(1) [ SNew( SCustomPaintWidget ) .OnPaintHandler( this, &SElementTesting::TestGradientElement ) ] + SVerticalBox::Slot() .AutoHeight() [ SNew( SCustomPaintWidget ) .OnPaintHandler( this, &SElementTesting::TestSplineElement ) ] + SVerticalBox::Slot() .AutoHeight() [ SNew( SCustomPaintWidget ) .OnPaintHandler( this, &SElementTesting::TestDottedLineElement ) ] + SVerticalBox::Slot() .FillHeight(3) [ SNew( SCustomPaintWidget ) .OnPaintHandler( this, &SElementTesting::TestRotation ) ] + SVerticalBox::Slot() .FillHeight(3) [ SNew(SCustomPaintWidget) .OnPaintHandler(this, &SElementTesting::TestCustomVerts) ] + SVerticalBox::Slot() .FillHeight(3) [ SNew( SDynamicBrushTest ) ] ] ]
```

<a id="sym-1166938"></a>

## SElementTesting::Tick

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 866 · function

```
void SElementTesting::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 866–879

```
868 Обновляет CenterRotation операцией += с InDeltaTime*.3
869 Если ( CenterRotation > 2*PI)
871   Обновляет CenterRotation операцией -= с 2*PI
874 Обновляет OuterRotation операцией += с (InDeltaTime *1.5)
875 Если ( OuterRotation > 2*PI)
877   Обновляет OuterRotation операцией -= с 2*PI
```

<a id="sym-1166939"></a>

## SElementTesting::SElementTesting

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 881 · function

```
SElementTesting::SElementTesting()
```

AST · строки 881–885

```
883 Записывает в CenterRotation значение 0
884 Записывает в OuterRotation значение 0
```

<a id="sym-1166940"></a>

## SElementTesting::OnDisableClicked

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 893 · function

```
FReply SElementTesting::OnDisableClicked()
```

AST · строки 893–897

```
895 Вызывает VerticalBox->SetEnabled( !VerticalBox->IsEnabled() )
896 Возвращает FReply::Handled()
```

<a id="sym-1166941"></a>

## SElementTesting::OnScaleValueChanged

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 899 · function

```
void SElementTesting::OnScaleValueChanged(float NewScale)
```

Выполняет присваивание FontScale из NewScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 899–902

```
901 Записывает в FontScale значение NewScale
```

<a id="sym-1166942"></a>

## SElementTesting::GetFontScale

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 904 · function

```
float SElementTesting::GetFontScale() const
```

AST · строки 904–907

```
906 Возвращает FontScale
```

<a id="sym-1166943"></a>

## SElementTesting::TestBoxElement

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 909 · function

```
int32 SElementTesting::TestBoxElement(const FOnPaintHandlerParams & InParams)
```

AST · строки 909–922

```
911 Объявляет — const FSlateBrush* StyleInfo = FTestStyle::Get().GetDefaultBrush();
913 Вызывает FSlateDrawElement::MakeBox( InParams.OutDrawElements, InParams.Layer, InParams.Geometry.ToPaintGeometry(), StyleInfo, InParams.bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect )
921 Возвращает InParams.Layer
```

<a id="sym-1166944"></a>

## SElementTesting::TestTextElement

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 924 · function

```
int32 SElementTesting::TestTextElement(const FOnPaintHandlerParams & InParams)
```

AST · строки 924–943

```
926 Объявляет — const FText Text = LOCTEXT("TestText", "The quick brown fox jumps over the lazy dog 0123456789");
927 Объявляет — uint32 FontSize = 14;
928 Объявляет — FSlateFontInfo FontInfo = FCoreStyle::GetDefaultFontStyle("Regular", FontSize);
929 Записывает в FontInfo.OutlineSettings.OutlineColor значение FLinearColor::Blue
930 Записывает в FontInfo.OutlineSettings.OutlineSize значение 2
932 Вызывает FSlateDrawElement::MakeText( InParams.OutDrawElements, InParams.Layer, InParams.Geometry.ToPaintGeometry(InParams.Geometry.GetLocalSize(), FSlateLayoutTransform(FontScale)), Text.ToString(), FontInfo, InParams.bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, FColor( 255, 255, 255 ) )
942 Возвращает InParams.Layer
```

<a id="sym-1166945"></a>

## SElementTesting::TestGradientElement

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 946 · function

```
int32 SElementTesting::TestGradientElement(const FOnPaintHandlerParams & InParams)
```

AST · строки 946–965

```
948 Объявляет — TArray<FSlateGradientStop> GradientStops;
950 Вызывает GradientStops.Add( FSlateGradientStop(FVector2f(InParams.Geometry.GetLocalSize().X*.1f, 0), FColor::Yellow) )
951 Вызывает GradientStops.Add( FSlateGradientStop( FVector2f(InParams.Geometry.GetLocalSize().X*.25f,0), FColor::Magenta ) )
952 Вызывает GradientStops.Add( FSlateGradientStop( FVector2f(InParams.Geometry.GetLocalSize().X*.75f,0), FColor::Blue ) )
953 Вызывает GradientStops.Add( FSlateGradientStop( FVector2f(InParams.Geometry.GetLocalSize().X*0.9f,0), FColor::Green) )
955 Вызывает FSlateDrawElement::MakeGradient( InParams.OutDrawElements, InParams.Layer, InParams.Geometry.ToPaintGeometry(), GradientStops, Orient_Vertical, InParams.bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect )
964 Возвращает InParams.Layer
```

<a id="sym-1166946"></a>

## SElementTesting::TestSplineElement

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 967 · function

```
int32 SElementTesting::TestSplineElement(const FOnPaintHandlerParams & InParams)
```

AST · строки 967–1096

```
969 Объявляет — const FVector2f Start(10,10);
970 Объявляет — const FVector2f StartDir(InParams.Geometry.GetLocalSize().X * 1000 / 600,0);
971 Объявляет — const FVector2f End(InParams.Geometry.GetLocalSize().X/4, InParams.Geometry.GetLocalSize().Y-10);
972 Объявляет — const FVector2f EndDir(InParams.Geometry.GetLocalSize().X * 1000 / 600,0);
974 Вызывает FSlateDrawElement::MakeSpline( InParams.OutDrawElements, InParams.Layer, InParams.Geometry.ToPaintGeometry(), Start, StartDir, End, EndDir, InParams.Geometry.Scale, InParams.bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, FColor::White )
985 Объявляет — FVector2f LineStart = FVector2f( InParams.Geometry.GetLocalSize().X/4, 10.0f );
987 Объявляет — TArray<FVector2f> LinePoints;
988 Объявляет — TArray<FLinearColor> LineColors;
989 Вызывает LinePoints.Add(LineStart)
989 Вызывает LineColors.Add(FLinearColor::Red)
990 Вызывает LinePoints.Add( LineStart + FVector2f( 100.0f, 50.0f ) )
991 Вызывает LinePoints.Add( LineStart + FVector2f( 200.0f, 10.0f ) )
992 Вызывает LinePoints.Add( LineStart + FVector2f( 300.0f, 50.0f ) )
993 Вызывает LinePoints.Add( LineStart + FVector2f( 400.0f, 10.0f ) )
996 Вызывает FSlateDrawElement::MakeLines( InParams.OutDrawElements, InParams.Layer, InParams.Geometry.ToPaintGeometry(), LinePoints, InParams.bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, FColor::White, true, InParams.Geometry.Scale )
1007 Вызывает FSlateDrawElement::MakeLines( InParams.OutDrawElements, InParams.Layer, InParams.Geometry.ToOffsetPaintGeometry(FVector2D(0.f, 10.f)), LinePoints, InParams.bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, FColor::White, true, 2.f * InParams.Geometry.Scale )
1018 Вызывает FSlateDrawElement::MakeLines( InParams.OutDrawElements, InParams.Layer, InParams.Geometry.ToOffsetPaintGeometry(FVector2D(0.f, 20.f)), LinePoints, InParams.bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, FColor::White, true, 3.f * InParams.Geometry.Scale )
1029 Вызывает FSlateDrawElement::MakeLines( InParams.OutDrawElements, InParams.Layer, InParams.Geometry.ToOffsetPaintGeometry(FVector2D(0.f, 34.f)), LinePoints, InParams.bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, FColor::White, true, 4.f * InParams.Geometry.Scale )
1041 Записывает в LineStart значение LinePoints[ LinePoints.Num() - 1 ] + FVector2f(50.f,10.f)
1042 Вызывает LinePoints.Empty()
1044 Объявляет — static float CurTime = 0;
1045 Обновляет CurTime операцией += с FSlateApplication::Get().GetDeltaTime()
1046 Записывает в CurTime значение FMath::Fmod(CurTime, 2*PI)
1048 Цикл — for( float I = 0; I < 10*PI; I+=.1f)
1050   Вызывает LinePoints.Add( LineStart + FVector2f( I*15 , 15*FMath::Sin( I + CurTime) ) )
1053 Объявляет — static FColor Color = FColor::MakeRandomColor();
1054 Вызывает FSlateDrawElement::MakeLines( InParams.OutDrawElements, InParams.Layer+1, InParams.Geometry.ToPaintGeometry(), LinePoints, InParams.bEnabled ? ESlateDrawEffect::NoPixelSnapping : ESlateDrawEffect::NoPixelSnapping|ESlateDrawEffect::DisabledEffect, Color, true, InParams.Geometry.Scale)
1064 Вызывает FSlateDrawElement::MakeLines( InParams.OutDrawElements, InParams.Layer, InParams.Geometry.ToOffsetPaintGeometry(FVector2D(0.f, 10.f)), LinePoints, InParams.bEnabled ? ESlateDrawEffect::NoPixelSnapping : ESlateDrawEffect::NoPixelSnapping | ESlateDrawEffect::DisabledEffect, Color, true, 2.f * InParams.Geometry.Scale)
1074 Вызывает FSlateDrawElement::MakeLines( InParams.OutDrawElements, InParams.Layer, InParams.Geometry.ToOffsetPaintGeometry(FVector2D(0.f, 20.f)), LinePoints, InParams.bEnabled ? ESlateDrawEffect::NoPixelSnapping : ESlateDrawEffect::NoPixelSnapping | ESlateDrawEffect::DisabledEffect, Color, true, 3.f * InParams.Geometry.Scale)
1084 Вызывает FSlateDrawElement::MakeLines( InParams.OutDrawElements, InParams.Layer, InParams.Geometry.ToOffsetPaintGeometry(FVector2D(0.f, 34.f)), LinePoints, InParams.bEnabled ? ESlateDrawEffect::NoPixelSnapping : ESlateDrawEffect::NoPixelSnapping | ESlateDrawEffect::DisabledEffect, Color, true, 4.f * InParams.Geometry.Scale)
1094 Возвращает InParams.Layer
```

<a id="sym-1166947"></a>

## SElementTesting::TestDottedLineElement

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 1098 · function

```
int32 SElementTesting::TestDottedLineElement(const FOnPaintHandlerParams & InParams)
```

AST · строки 1098–1227

```
1100 Объявляет — const FVector2f Start(10,10);
1101 Объявляет — const FVector2f StartDir(InParams.Geometry.GetLocalSize().X * 1000 / 600,0);
1102 Объявляет — const FVector2f End(InParams.Geometry.GetLocalSize().X/4, InParams.Geometry.GetLocalSize().Y-10);
1103 Объявляет — const FVector2f EndDir(InParams.Geometry.GetLocalSize().X * 1000 / 600,0);
1105 Объявляет — static float CurTime = 0;
1106 Обновляет CurTime операцией += с FSlateApplication::Get().GetDeltaTime()
1108 Объявляет — float DashLengths[] = { 5.f, 20.f, 50.f };
1109 Объявляет — float DashLength = DashLengths[FMath::FloorToInt(CurTime) % 3];
1111 Объявляет — FVector2f LineStart = FVector2f( InParams.Geometry.GetLocalSize().X/4, 10.0f );
1113 Объявляет — TArray<FVector2f> LinePoints;
1114 Объявляет — TArray<FLinearColor> LineColors;
1115 Вызывает LinePoints.Add(LineStart)
1115 Вызывает LineColors.Add(FLinearColor::Red)
1116 Вызывает LinePoints.Add( LineStart + FVector2f( 100.0f, 50.0f ) )
1117 Вызывает LinePoints.Add( LineStart + FVector2f( 200.0f, 10.0f ) )
1118 Вызывает LinePoints.Add( LineStart + FVector2f( 300.0f, 50.0f ) )
1119 Вызывает LinePoints.Add( LineStart + FVector2f( 400.0f, 10.0f ) )
1122 Вызывает FSlateDrawElement::MakeDashedLines( InParams.OutDrawElements, InParams.Layer, InParams.Geometry.ToPaintGeometry(), CopyTemp(LinePoints), InParams.bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, FColor::White, InParams.Geometry.Scale, DashLength, -CurTime * 10.f )
1134 Вызывает FSlateDrawElement::MakeDashedLines( InParams.OutDrawElements, InParams.Layer, InParams.Geometry.ToOffsetPaintGeometry(FVector2D(0.f, 10.f)), CopyTemp(LinePoints), InParams.bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, FColor::White, 5.f * InParams.Geometry.Scale, DashLength, -CurTime * 20.f )
1146 Вызывает FSlateDrawElement::MakeDashedLines( InParams.OutDrawElements, InParams.Layer, InParams.Geometry.ToOffsetPaintGeometry(FVector2D(0.f, 20.f)), CopyTemp(LinePoints), InParams.bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, FColor::White, 10.f * InParams.Geometry.Scale, DashLength, -CurTime * 30.f )
1158 Вызывает FSlateDrawElement::MakeDashedLines( InParams.OutDrawElements, InParams.Layer, InParams.Geometry.ToOffsetPaintGeometry(FVector2D(0.f, 34.f)), CopyTemp(LinePoints), InParams.bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, FColor::White, 20.f * InParams.Geometry.Scale, DashLength, -CurTime * 40.f )
1171 Записывает в LineStart значение LinePoints[ LinePoints.Num() - 1 ] + FVector2f(50.f,10.f)
1172 Вызывает LinePoints.Empty()
1174 Объявляет — float CurTimeModTwoPi = FMath::Fmod(CurTime, 2*PI);
1175 Цикл — for( float I = 0; I < 10*PI; I+=.1f)
1177   Вызывает LinePoints.Add( LineStart + FVector2f( I*15 , 15*FMath::Sin( I + CurTimeModTwoPi) ) )
1180 Объявляет — static FColor Color = FColor::MakeRandomColor();
1181 Вызывает FSlateDrawElement::MakeDashedLines( InParams.OutDrawElements, InParams.Layer+1, InParams.Geometry.ToPaintGeometry(), CopyTemp(LinePoints), InParams.bEnabled ? ESlateDrawEffect::NoPixelSnapping : ESlateDrawEffect::NoPixelSnapping|ESlateDrawEffect::DisabledEffect, Color, InParams.Geometry.Scale, DashLength, CurTime*15.f)
1192 Вызывает FSlateDrawElement::MakeDashedLines( InParams.OutDrawElements, InParams.Layer, InParams.Geometry.ToOffsetPaintGeometry(FVector2D(0.f, 10.f)), CopyTemp(LinePoints), InParams.bEnabled ? ESlateDrawEffect::NoPixelSnapping : ESlateDrawEffect::NoPixelSnapping | ESlateDrawEffect::DisabledEffect, Color, 2.f * InParams.Geometry.Scale, DashLength, CurTime*15.f)
1203 Вызывает FSlateDrawElement::MakeDashedLines( InParams.OutDrawElements, InParams.Layer, InParams.Geometry.ToOffsetPaintGeometry(FVector2D(0.f, 20.f)), CopyTemp(LinePoints), InParams.bEnabled ? ESlateDrawEffect::NoPixelSnapping : ESlateDrawEffect::NoPixelSnapping | ESlateDrawEffect::DisabledEffect, Color, 3.f * InParams.Geometry.Scale, DashLength, CurTime*15.f)
1214 Вызывает FSlateDrawElement::MakeDashedLines( InParams.OutDrawElements, InParams.Layer, InParams.Geometry.ToOffsetPaintGeometry(FVector2D(0.f, 34.f)), CopyTemp(LinePoints), InParams.bEnabled ? ESlateDrawEffect::NoPixelSnapping : ESlateDrawEffect::NoPixelSnapping | ESlateDrawEffect::DisabledEffect, Color, 4.f * InParams.Geometry.Scale, DashLength, CurTime*15.f)
1225 Возвращает InParams.Layer
```

<a id="sym-1166948"></a>

## SElementTesting::MakeRotationExample

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 1229 · function

```
void SElementTesting::MakeRotationExample(const FOnPaintHandlerParams & InParams)
```

AST · строки 1229–1267

```
1231 Объявляет — const FSlateBrush* CenterBrush = FTestStyle::Get().GetBrush("TestRotation40px");
1232 Объявляет — const FSlateBrush* TestBrush = FTestStyle::Get().GetBrush("TestRotation20px");
1234 Объявляет — const FVector2D LocalPos = FVector2D(50,50);
1235 Объявляет — const FVector2D LocalSize = CenterBrush->ImageSize;
1237 Объявляет — FSlateLayoutTransform CenterLayoutTransform(LocalPos);
1243 Вызывает FSlateDrawElement::MakeRotatedBox( InParams.OutDrawElements, InParams.Layer, InParams.Geometry.ToPaintGeometry( LocalSize, CenterLayoutTransform ), CenterBrush, InParams.bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, CenterRotation)
1254 Объявляет — FSlateLayoutTransform OrbitLayoutTransform(LocalPos + LocalSize);
1255 Объявляет — const FVector2D LocalCenterOfRotation = (LocalPos + (LocalPos+LocalSize))*.5f;
1256 Объявляет — const FVector2D RelativeOrbitPos = TransformPoint(Inverse(OrbitLayoutTransform), LocalCenterOfRotation);
1258 Вызывает FSlateDrawElement::MakeRotatedBox( InParams.OutDrawElements, InParams.Layer, InParams.Geometry.ToPaintGeometry( TestBrush->ImageSize, OrbitLayoutTransform ), TestBrush, InParams.bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, OuterRotation, RelativeOrbitPos)
```

<a id="sym-1166949"></a>

## SElementTesting::TestRotation

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 1269 · function

```
int32 SElementTesting::TestRotation(const FOnPaintHandlerParams & InParams)
```

AST · строки 1269–1284

```
1271 Объявляет — const FSlateBrush* StyleInfo = FCoreStyle::Get().GetBrush("FocusRectangle");
1273 Вызывает FSlateDrawElement::MakeBox( InParams.OutDrawElements, InParams.Layer, InParams.Geometry.ToPaintGeometry(), StyleInfo, InParams.bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect )
1281 Вызывает MakeRotationExample( InParams )
1283 Возвращает InParams.Layer
```

<a id="sym-1166950"></a>

## SElementTesting::TestCustomVerts

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 1286 · function

```
int32 SElementTesting::TestCustomVerts(const FOnPaintHandlerParams & InParams)
```

AST · строки 1286–1349

```
1288 Объявляет — const float Radius = FMath::Min(InParams.Geometry.GetLocalSize().X, InParams.Geometry.GetLocalSize().Y) * 0.5f;
1289 Объявляет — const FVector2D Center = FVector2D(InParams.Geometry.AbsolutePosition) + InParams.Geometry.GetLocalSize() * 0.5f;
1291 Объявляет — const FSlateBrush* MyBrush = FCoreStyle::Get().GetBrush("ColorWheel.HueValueCircle");
1293 Объявляет — FSlateResourceHandle Handle = MyBrush->GetRenderingResource();
1294 Объявляет — const FSlateShaderResourceProxy* ResourceProxy = Handle.GetResourceProxy();
1296 Объявляет — FVector2f UVCenter = FVector2f::ZeroVector;
1297 Объявляет — FVector2f UVRadius = FVector2f(1,1);
1298 Если (ResourceProxy != nullptr)
1300   Записывает в UVRadius значение 0.5f * ResourceProxy->SizeUV
1301   Записывает в UVCenter значение ResourceProxy->StartUV + UVRadius
1305 Объявляет — const int NumTris = 12;
1306 Объявляет — TArray<FSlateVertex> Verts;
1307 Вызывает Verts.Reserve(NumTris*3)
1310 Вызывает Verts.AddZeroed()
1312 Объявляет — FSlateVertex& NewVert = Verts.Last();
1313 Записывает в NewVert.Position[0] значение Center.X
1314 Записывает в NewVert.Position[1] значение Center.Y
1315 Записывает в NewVert.TexCoords[0] значение UVCenter.X
1316 Записывает в NewVert.TexCoords[1] значение UVCenter.Y
1317 Записывает в NewVert.TexCoords[2] значение NewVert.TexCoords[3] = 1.0f
1318 Записывает в NewVert.Color значение FColor::White
1321 Цикл — for (int i = 0; i < NumTris; ++i)
1323   Вызывает Verts.AddZeroed()
1325   Объявляет — const float Angle = (2*PI*i) / NumTris;
1326   Объявляет — const FVector2D EdgeDirection(FMath::Cos(Angle), FMath::Sin(Angle));
1327   Объявляет — const FVector2D Edge(Radius*EdgeDirection);
1328   Объявляет — FSlateVertex& NewVert = Verts.Last();
1329   Записывает в NewVert.Position[0] значение Center.X + Edge.X
1330   Записывает в NewVert.Position[1] значение Center.Y + Edge.Y
1331   Записывает в NewVert.TexCoords[0] значение UVCenter.X + UVRadius.X*EdgeDirection.X
1332   Записывает в NewVert.TexCoords[1] значение UVCenter.Y + UVRadius.Y*EdgeDirection.Y
1333   Записывает в NewVert.TexCoords[2] значение NewVert.TexCoords[3] = 1.0f
1334   Записывает в NewVert.Color значение FColor::White
1338 Объявляет — TArray<SlateIndex> Indexes;
1339 Цикл — for (int i = 1; i <= NumTris; ++i)
1341   Вызывает Indexes.Add(0)
1342   Вызывает Indexes.Add(i)
1343   Вызывает Indexes.Add( (i+1 > 12) ? (1) : (i+1) )
1346 Вызывает FSlateDrawElement::MakeCustomVerts(InParams.OutDrawElements, InParams.Layer, Handle, Verts, Indexes, nullptr, 0, 0)
1348 Возвращает InParams.Layer
```

<a id="sym-1166951"></a>

## SDocumentsTest::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 1357 · function

```
SDocumentsTest::SLATE_BEGIN_ARGS(SDocumentsTest)
```

AST · строки 1357–1357

```
1357 Пустое тело функции.
```

<a id="sym-1166952"></a>

## SDocumentsTest::FDocumentInfo::FDocumentInfo

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 1362 · function

```
SDocumentsTest::FDocumentInfo::FDocumentInfo(const FText & InDisplayName)
```

AST · строки 1362–1366

```
1363 Инициализирует — : DisplayName( InDisplayName )
1364 Пустое тело функции.
```

<a id="sym-1166953"></a>

## SDocumentsTest::Construct

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 1371 · function

```
void SDocumentsTest::Construct(const FArguments & InArgs,FTabManager * InTabManager)
```

AST · строки 1371–1443

```
1373 Записывает в TabManager значение InTabManager
1376 Вызывает Documents.Add( MakeShareable( new FDocumentInfo( LOCTEXT("Document01", "Document 1") ) ) )
1377 Вызывает Documents.Add( MakeShareable( new FDocumentInfo( LOCTEXT("Document02", "Document 2") ) ) )
1378 Вызывает Documents.Add( MakeShareable( new FDocumentInfo( LOCTEXT("Document03", "Document 3") ) ) )
1379 Вызывает Documents.Add( MakeShareable( new FDocumentInfo( LOCTEXT("Document04", "Document 4") ) ) )
1380 Вызывает Documents.Add( MakeShareable( new FDocumentInfo( LOCTEXT("Document05", "Document 5") ) ) )
1383 Записывает в bButtonOneVisible значение true
1385 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SListView< TSharedRef<FDocumentInfo> >) .SelectionMode(ESelectionMode::None) .ListItemsSource( &Documents ) .OnGenerateRow( this, &SDocumentsTest::GenerateListRow ) ] + SVerticalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SButton) .ContentPadding(20).HAlign(HAlign_Center).VAlign(VAlign_Center) [ SNew(SButton) .RenderTransform( FSlateRenderTransform( Concatenate( FVector2D(20.0f, 20.0f), FQuat2D(-PI/12.0f) ) ) ) .ContentPadding(20).HAlign(HAlign_Center).VAlign(VAlign_Center) [ SNew(SButton) .RenderTransform( FSlateRenderTransform( Concatenate( FVector2D(20.0f, 20.0f), FQuat2D(-PI/12.0f) ) ) ) .ContentPadding(20).HAlign(HAlign_Center).VAlign(VAlign_Center) [ SNew(SButton) .IsEnabled(false) .RenderTransform( FSlateRenderTransform( Concatenate( FVector2D(20.0f, 20.0f), FQuat2D(-PI/12.0f) ) ) ) .ContentPadding(20).HAlign(HAlign_Center).VAlign(VAlign_Center) [ SNew(SButton) .RenderTransform( FSlateRenderTransform( Concatenate( FVector2D(20.0f, 20.0f), FQuat2D(-PI/12.0f) ) ) ) .ContentPadding(20).HAlign(HAlign_Center).VAlign(VAlign_Center) [ SNew(STextBlock) .Text(NSLOCTEXT("x","ClickMe","ClickMe!")) ] ] ] ] ] ] + SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SButton) .Visibility( this, &SDocumentsTest::GetButtonOneVisibility ) .Text(LOCTEXT("Button1", "Button One")) .OnClicked(this, &SDocumentsTest::ToggleButtonOneVisibility) ] + SHorizontalBox::Slot() [ SNew(SButton) .Text(LOCTEXT("Button2", "Button Two")) .OnClicked(this, &SDocumentsTest::ToggleButtonOneVisibility) ] ] ]
```

<a id="sym-1166954"></a>

## SDocumentsTest::GenerateListRow

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 1445 · function

```
TSharedRef<ITableRow> SDocumentsTest::GenerateListRow(TSharedRef<FDocumentInfo> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1445–1453

```
1447 Возвращает SNew( STableRow< TSharedRef<FDocumentInfo> >, OwnerTable ) [ SNew(SButton) .OnClicked( FOnClicked::CreateSP( this, &SDocumentsTest::SummonDocumentButtonClicked, InItem ) ) .Text( InItem->DisplayName ) ]
```

<a id="sym-1166955"></a>

## SDocumentsTest::SummonDocumentButtonClicked

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 1455 · function

```
FReply SDocumentsTest::SummonDocumentButtonClicked(TSharedRef<FDocumentInfo> DocumentName)
```

AST · строки 1455–1478

```
1457 Вызывает TabManager->InsertNewDocumentTab ( "DocTest", FTabManager::ESearchPreference::RequireClosedTab, SNew( SDockTab ) .Label( DocumentName->DisplayName ) .TabRole( ETabRole::DocumentTab ) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text( DocumentName->DisplayName ) ] ] .TabWellContentRight() [ SNew(STextBlock).Text( LOCTEXT("DocumentRightContentLabel", "Right Content") ) ] )
1477 Возвращает FReply::Handled()
```

<a id="sym-1166956"></a>

## SDocumentsTest::GetButtonOneVisibility

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 1480 · function

```
EVisibility SDocumentsTest::GetButtonOneVisibility() const
```

Выбирает возвращаемое выражение по условию bButtonOneVisible. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 1480–1483

```
1482 Возвращает bButtonOneVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1166957"></a>

## SDocumentsTest::ToggleButtonOneVisibility

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 1485 · function

```
FReply SDocumentsTest::ToggleButtonOneVisibility()
```

AST · строки 1485–1489

```
1487 Записывает в bButtonOneVisible значение !bButtonOneVisible
1488 Возвращает FReply::Handled()
```

<a id="sym-1166958"></a>

## SSplitterTest::FVisibilityCycler::FVisibilityCycler

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 1505 · function

```
SSplitterTest::FVisibilityCycler::FVisibilityCycler()
```

AST · строки 1505–1508

```
1506 Инициализирует — : TheVisibility(EVisibility::Visible)
1507 Пустое тело функции.
```

<a id="sym-1166959"></a>

## SSplitterTest::FVisibilityCycler::GetVisibility

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 1510 · function

```
EVisibility SSplitterTest::FVisibilityCycler::GetVisibility() const
```

AST · строки 1510–1513

```
1512 Возвращает TheVisibility
```

<a id="sym-1166960"></a>

## SSplitterTest::FVisibilityCycler::CycleVisibility

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 1515 · function

```
FReply SSplitterTest::FVisibilityCycler::CycleVisibility()
```

AST · строки 1515–1519

```
1517 Записывает в TheVisibility значение NextVisibilityState(TheVisibility)
1518 Возвращает FReply::Handled()
```

<a id="sym-1166961"></a>

## SSplitterTest::FVisibilityCycler::NextVisibilityState

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 1522 · function

```
EVisibility SSplitterTest::FVisibilityCycler::NextVisibilityState(const EVisibility InVisibility)
```

AST · строки 1522–1540

```
1524 Если (InVisibility == EVisibility::Visible)
1526   Возвращает EVisibility::Hidden
1528 Иначе
1528   Если (InVisibility == EVisibility::Hidden)
1530     Возвращает EVisibility::Collapsed
1532   Иначе
1532     Если ( InVisibility == EVisibility::Collapsed )
1534       Возвращает EVisibility::Visible
1536     Иначе
1538       Возвращает EVisibility::Visible
```

<a id="sym-1166962"></a>

## SSplitterTest::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 1546 · function

```
SSplitterTest::SLATE_BEGIN_ARGS(SSplitterTest)
```

AST · строки 1546–1546

```
1546 Пустое тело функции.
```

<a id="sym-1166963"></a>

## SSplitterTest::SLATE_END_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 1547 · function

```
SSplitterTest::SLATE_END_ARGS()
```

Границы Ctags · строки 1547–1694

```
1556 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(5) .HAlign(HAlign_Center) [ // BUTTONS for toggling layout visibility // (Arranged in a mini-layout version of the splitters below) SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SButton) .Text( LOCTEXT("Col0Row0Visibility", "Col0Row0 Visibility") ) .OnClicked( Col0Row0Vis, &FVisibilityCycler::CycleVisibility ) ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SButton) .Text( LOCTEXT("Col0Row1Visibility", "Col0Row1 Visibility") ) .OnClicked( Col0Row1Vis, &FVisibilityCycler::CycleVisibility ) ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SButton) .Text( LOCTEXT("Col0Row2Visibility", "Col0Row2 Visibility") ) .OnClicked( Col0Row2Vis, &FVisibilityCycler::CycleVisibility ) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text( LOCTEXT("CenterVisibility", "CenterVis Visibility") ) .OnClicked( CenterVis, &FVisibilityCycler::CycleVisibility ) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SButton) .Text( LOCTEXT("Col2Row0Visibility", "Col2Row0 Visibility") ) .OnClicked( Col2Row0Vis, &FVisibilityCycler::CycleVisibility ) ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SButton) .Text( LOCTEXT("Col2Row1Visibility", "Col2Row1 Visibility") ) .OnClicked( Col2Row1Vis, &FVisibilityCycler::CycleVisibility ) ] ] ] + SVerticalBox::Slot() . FillHeight(1) [ // SPLITTERS SAssignNew(TopLeveSplitter, SSplitter) .ResizeMode( ESplitterResizeMode::Fill ) + SSplitter::Slot() [ SAssignNew(Nested0, SSplitter) .Orientation(Orient_Vertical) .ResizeMode( ESplitterResizeMode::Fill ) +SSplitter::Slot() [ SNew(SBorder) .Visibility(Col0Row0Vis, &FVisibilityCycler::GetVisibility) [ SNew(STextBlock) .Text( LOCTEXT("Col0Row0", "Col 0 Row 0") ) ] ] +SSplitter::Slot() [ SNew(SBorder) .Visibility(Col0Row1Vis, &FVisibilityCycler::GetVisibility) [ SNew(STextBlock) .Text( LOCTEXT("Col0Row1", "Col 0 Row 1") ) ] ] +SSplitter::Slot() [ SNew(SBorder) .Visibility(Col0Row2Vis, &FVisibilityCycler::GetVisibility) [ SNew(STextBlock) .Text( LOCTEXT("Col0Row2", "Col 0 Row 2") ) ] ] ] + SSplitter::Slot() . SizeRule( SSplitter::SizeToContent ) [ SNew(SBorder) .Visibility(CenterVis, &FVisibilityCycler::GetVisibility) .Padding( 5.0f ) [ SNew(SButton) .OnClicked( this, &SSplitterTest::FlipTopLevelSplitter ) .Text( LOCTEXT("Re-orient", "Re-orient") ) ] ] + SSplitter::Slot() [ SAssignNew(Nested1, SSplitter) .Orientation(Orient_Vertical) .ResizeMode( ESplitterResizeMode::Fill ) +SSplitter::Slot() [ SNew(SBorder) .Visibility(Col2Row0Vis, &FVisibilityCycler::GetVisibility) [ SNew(STextBlock) .Text( LOCTEXT("Col2Row0", "Col 2 Row 0") ) ] ] +SSplitter::Slot() [ SNew(SBorder) .Visibility(Col2Row1Vis, &FVisibilityCycler::GetVisibility) [ SNew(STextBlock) .Text( LOCTEXT("Col2Row1", "Col 1 Row 1") ) ] ] ] ] ]
```

<a id="sym-1166964"></a>

## SSplitterTest::SSplitterTest

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 1696 · function

```
SSplitterTest::SSplitterTest()
```

AST · строки 1696–1704

```
1697 Инициализирует — : Col0Row0Vis( new FVisibilityCycler() ) , Col0Row1Vis( new FVisibilityCycler() ) , Col0Row2Vis( new FVisibilityCycler() ) , CenterVis( new FVisibilityCycler() ) , Col2Row0Vis( new FVisibilityCycler() ) , Col2Row1Vis( new FVisibilityCycler() )
1703 Пустое тело функции.
```

<a id="sym-1166965"></a>

## SSplitterTest::FlipTopLevelSplitter

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 1707 · function

```
FReply SSplitterTest::FlipTopLevelSplitter()
```

AST · строки 1707–1713

```
1709 Вызывает TopLeveSplitter->SetOrientation( TopLeveSplitter->GetOrientation() == Orient_Horizontal ? Orient_Vertical : Orient_Horizontal )
1710 Вызывает Nested0->SetOrientation( Nested0->GetOrientation() == Orient_Horizontal ? Orient_Vertical : Orient_Horizontal )
1711 Вызывает Nested1->SetOrientation( Nested1->GetOrientation() == Orient_Horizontal ? Orient_Vertical : Orient_Horizontal )
1712 Возвращает FReply::Handled()
```

<a id="sym-1166966"></a>

## SMultiLineEditingTest::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 1736 · function

```
SMultiLineEditingTest::SLATE_BEGIN_ARGS(SMultiLineEditingTest)
```

AST · строки 1736–1737

```
1737 Пустое тело функции.
```

<a id="sym-1166967"></a>

## SMultiLineEditingTest::SLATE_END_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 1738 · function

```
SMultiLineEditingTest::SLATE_END_ARGS()
```

Границы Ctags · строки 1738–1848

```
1742 Записывает в bIsReadOnly значение false
1743 Записывает в MultilineEditableText значение LOCTEXT( "MultiLineTextTest", "He has refused his Assent to Laws, the most wholesome and necessary for the public good.\nHe has forbidden his Governors to pass Laws of immediate and pressing importance, unless suspended in their operation till his Assent should be obtained; and when so suspended, he has utterly neglected to attend to them.\nHe has refused to pass other Laws for the accommodation of large districts of people, unless those people would relinquish the right of Representation in the Legislature, a right inestimable to them and formidable to tyrants only.\n\nHe has called together legislative bodies at places unusual, uncomfortable, and distant from the depository of their public Records, for the sole purpose of fatiguing them into compliance with his measures.\nHe has dissolved Representative Houses repeatedly, for opposing with manly firmness his invasions on the rights of the people.\nHe has refused for a long time, after such dissolutions, to cause others to be elected; whereby the Legislative powers, incapable of Annihilation, have returned to the People at large for their exercise; the State remaining in the mean time exposed to all the dangers of invasion from without, and convulsions within.\nHe has endeavoured to prevent the population of these States; for that purpose obstructing the Laws for Naturalization of Foreigners; refusing to pass others to encourage their migrations hither, and raising the conditions of new Appropriations of Lands.\n" )
1745 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight( 1 ) [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .AutoWidth() .VAlign( VAlign_Top ) .Padding( 2 ) [ SNew( SVerticalBox ) + SVerticalBox::Slot() .AutoHeight() [ SNew( STextBlock ) .Text( LOCTEXT( "MultiLineTextWrapAt600px", "Multi-line editable text wrapping at 600px" ) ) ] + SVerticalBox::Slot() [ SNew( SMultiLineEditableTextBox ) .Text( this, &SMultiLineEditingTest::GetMultilineEditableText ) .Font( FCoreStyle::GetDefaultFontStyle("Regular", 12) ) .Justification( ETextJustify::Center ) .LineHeightPercentage( 2.0f ) .OnTextCommitted( this, &SMultiLineEditingTest::HandleMultilineEditableTextCommitted ) .WrapTextAt( 600.0f ) ] ] + SHorizontalBox::Slot() .FillWidth( 1 ) .Padding( 2 ) [ SNew( SVerticalBox ) + SVerticalBox::Slot() .AutoHeight() [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() [ SNew( STextBlock ) .Text( LOCTEXT( "MultiLineTextAutoWrap", "Multi-line editable text auto-wrapping" ) ) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew( SCheckBox ) .IsChecked(this, &SMultiLineEditingTest::IsReadOnlyChecked) .OnCheckStateChanged(this, &SMultiLineEditingTest::OnReadOnlyCheckedStateChanged) [ SNew( STextBlock ) .Text( LOCTEXT( "MultiLineTextReadOnly", "Read-only?" ) ) ] ] ] + SVerticalBox::Slot() [ SNew( SMultiLineEditableTextBox ) .Margin( 10 ) .Text( MultilineEditableText ) .IsReadOnly( this, &SMultiLineEditingTest::IsReadOnly ) //.Justification(ETextJustify::Right) .Font( FCoreStyle::GetDefaultFontStyle("Regular", 12) ) .AutoWrapText( true ) .HintText( LOCTEXT( "TypehereTextHint", "Type Here" ) ) ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .VAlign( VAlign_Top ) .Padding( 2 ) [ SNew( SVerticalBox ) + SVerticalBox::Slot() .AutoHeight() [ SNew( STextBlock ) .Text( LOCTEXT( "MultiLineTextNoWrap", "Multi-line editable text without wrapping" ) ) ] + SVerticalBox::Slot() .AutoHeight() [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() [ SNew( SMultiLineEditableTextBox ) .Font( FCoreStyle::GetDefaultFontStyle("Regular", 12) ) .HintText( LOCTEXT("MultiLineHintText", "This is hint line 1\nThis is hint line 2") ) //.WrapTextAt(300.0f) //.Justification( ETextJustify::Right ) ] ] ] ] ]
```

<a id="sym-1166968"></a>

## SMultiLineEditingTest::GetMultilineEditableText

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 1851 · function

```
FText SMultiLineEditingTest::GetMultilineEditableText() const
```

AST · строки 1851–1854

```
1853 Возвращает MultilineEditableText
```

<a id="sym-1166969"></a>

## SMultiLineEditingTest::HandleMultilineEditableTextCommitted

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 1856 · function

```
void SMultiLineEditingTest::HandleMultilineEditableTextCommitted(const FText & Text,ETextCommit::Type Type)
```

Выполняет присваивание MultilineEditableText из Text. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1856–1859

```
1858 Записывает в MultilineEditableText значение Text
```

<a id="sym-1166970"></a>

## SMultiLineEditingTest::IsReadOnly

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 1861 · function

```
bool SMultiLineEditingTest::IsReadOnly() const
```

AST · строки 1861–1864

```
1863 Возвращает bIsReadOnly
```

<a id="sym-1166971"></a>

## SMultiLineEditingTest::IsReadOnlyChecked

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 1866 · function

```
ECheckBoxState SMultiLineEditingTest::IsReadOnlyChecked() const
```

AST · строки 1866–1869

```
1868 Возвращает (bIsReadOnly) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1166972"></a>

## SMultiLineEditingTest::OnReadOnlyCheckedStateChanged

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 1871 · function

```
void SMultiLineEditingTest::OnReadOnlyCheckedStateChanged(ECheckBoxState InState)
```

AST · строки 1871–1874

```
1873 Записывает в bIsReadOnly значение (InState == ECheckBoxState::Checked)
```

<a id="sym-1166973"></a>

## RichTextHelper::GetAliceInWonderland

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 1883 · function

```
FText RichTextHelper::GetAliceInWonderland()
```

AST с фрагментами · строки 1883–1906

```
1885 Возвращает FText::FromString( TEXT("The <a id=\"browser\" href=\"http://en.wikipedia.org/wiki/Dormouse_(Alice%27s_Adventures_in_Wonderland)\" style=\"RichText.Interactive.Text.Hyperlink\">Dormouse</> had closed its eyes by this time, and was going off into a doze; but, on being pinched by the Hatter, it woke up again with a little shriek, and went on: '<RichText.Interactive.Text.Dialogue>-that begins with an M, such as </><a id=\"browser\" href=\"http://en.wikipedia.org/wiki/Mousetrap\" style=\"RichText.Interactive.Text.DialogueHyperlink\">mouse-traps</><RichText.Interactive.Text.Dialogue>, and the moon, and memory, and muchness-you know you say things are \"much of a muchness\"-did you ever see such a thing as a drawing of a muchness?</>'") TEXT("\n\n")
1888 Вызывает TEXT("'<RichText.Interactive.Text.Dialogue>Really, now you ask me,</>' said <a id=\"browser\" href=\"http://en.wikipedia.org/wiki/Alice_(Alice%27s_Adventures_in_Wonderland)\" style=\"RichText.Interactive.Text.Hyperlink\">Alice</>, very much confused, '<RichText.Interactive.Text.Dialogue>I don't think-</>'")
1889 Вызывает TEXT("\n\n")
1890 Вызывает TEXT("'<RichText.Interactive.Text.Dialogue>Then you shouldn't talk,</>' said the <a id=\"browser\" href=\"http://en.wikipedia.org/wiki/The_Hatter\" style=\"RichText.Interactive.Text.Hyperlink\">Hatter</>.")
1891 Вызывает TEXT("\n\n")
1892 Вызывает TEXT("This piece of rudeness was more than <a id=\"browser\" href=\"http://en.wikipedia.org/wiki/Alice_(Alice%27s_Adventures_in_Wonderland)\" style=\"RichText.Interactive.Text.Hyperlink\">Alice</> could bear: she got up in great disgust, and walked off; the <a id=\"browser\" href=\"http://en.wikipedia.org/wiki/Dormouse_(Alice%27s_Adventures_in_Wonderland)\" style=\"RichText.Interactive.Text.Hyperlink\">Dormouse</> fell asleep instantly, and neither of the others took the least notice of her going, though she looked back once or twice, half hoping that they would call after her: the last time she saw them, they were trying to put the <a id=\"browser\" href=\"http://en.wikipedia.org/wiki/Dormouse_(Alice%27s_Adventures_in_Wonderland)\" style=\"RichText.Interactive.Text.Hyperlink\">Dormouse</> into the teapot.")
1893 Вызывает TEXT("\n\n")
1894 Вызывает TEXT("'<RichText.Interactive.Text.Dialogue>At any rate I'll never go </><RichText.Interactive.Text.StrongDialogue>THERE</><RichText.Interactive.Text.Dialogue> again!</>' said <a id=\"browser\" href=\"http://en.wikipedia.org/wiki/Alice_(Alice%27s_Adventures_in_Wonderland)\" style=\"RichText.Interactive.Text.Hyperlink\">Alice</> as she picked her way through the wood. '<RichText.Interactive.Text.Dialogue>It's the stupidest tea-party I ever was at in all my life!</>'")
1895 Вызывает TEXT("\n\n")
1896 Вызывает TEXT("Just as she said this, she noticed that one of the trees had a door leading right into it. '<RichText.Interactive.Text.Dialogue>That's very curious!</>' she thought. '<RichText.Interactive.Text.Dialogue>But everything's curious today. I think I may as well go in at once.</>' And in she went.")
1897 Вызывает TEXT("\n\n")
1898 Вызывает TEXT("Once more she found herself in the long hall, and close to the little glass table. '<RichText.Interactive.Text.Dialogue>Now, I'll manage better this time,</>' she said to herself, and began by taking the little golden key, and unlocking the door that led into the garden. Then she went to work nibbling at the mushroom (she had kept a piece of it in her pocket) till she was about a foot high: then she walked down the little passage: and THEN-she found herself at last in the beautiful garden, among the bright flower-beds and the cool fountains.")
1899 Вызывает TEXT("\n\n")
1900 Вызывает TEXT("A large rose-tree stood near the entrance of the garden: the roses growing on it were white, but there were three gardeners at it, busily painting them red. <a id=\"browser\" href=\"http://en.wikipedia.org/wiki/Alice_(Alice%27s_Adventures_in_Wonderland)\" style=\"RichText.Interactive.Text.Hyperlink\">Alice</> thought this a very curious thing, and she went nearer to watch them, and just as she came up to them she heard one of them say, '<RichText.Interactive.Text.Dialogue>Look out now, Five! Don't go splashing paint over me like that!</>'")
1901 Вызывает TEXT("\n\n")
1902 Вызывает TEXT("'<RichText.Interactive.Text.Dialogue>I couldn't help it,</>' said Five, in a sulky tone; '<RichText.Interactive.Text.Dialogue>Seven jogged my elbow.</>'")
1903 Вызывает TEXT("\n\n")
1904 Вызывает TEXT("On which Seven looked up and said, '<RichText.Interactive.Text.Dialogue>That's right, Five! Always lay the blame on others!</>'")
1905 Вызывает TEXT("\n\n")
```

<a id="sym-1166974"></a>

## RichTextHelper::GetTheWarOfTheWorlds_Part1

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 1908 · function

```
FText RichTextHelper::GetTheWarOfTheWorlds_Part1()
```

AST с фрагментами · строки 1908–1931

```
1910 Возвращает FText::FromString( TEXT("When we had finished eating we went softly upstairs to my study, and I looked again out of the open window.  In one night the valley had become a valley of ashes.  The fires had dwindled now.  Where flames had been there were now streamers of smoke; but the countless ruins of shattered and gutted houses and blasted and blackened trees that the night had hidden stood out now gaunt and terrible in the pitiless light of dawn.  Yet here and there some object had had the luck to escape--a white railway signal here, the end of a greenhouse there, white and fresh amid the wreckage.  Never before in the history of warfare had destruction been so indiscriminate and so universal. And shining with the growing light of the east, three of the metallic giants stood about the pit, their cowls rotating as though they were surveying the desolation they had made.") TEXT("\n\n")
1913 Вызывает TEXT("It seemed to me that the pit had been enlarged, and ever and again puffs of vivid green vapour streamed up and out of it towards the brightening dawn--streamed up, whirled, broke, and vanished.")
1914 Вызывает TEXT("\n\n")
1915 Вызывает TEXT("Beyond were the pillars of fire about Chobham.  They became pillars of bloodshot smoke at the first touch of day.")
1916 Вызывает TEXT("\n\n")
1917 Вызывает TEXT("As the dawn grew brighter we withdrew from the window from which we had watched the Martians, and went very quietly downstairs.")
1918 Вызывает TEXT("\n\n")
1919 Вызывает TEXT("The artilleryman agreed with me that the house was no place to stay in.  He proposed, he said, to make his way Londonward, and thence rejoin his battery--No. 12, of the Horse Artillery.  My plan was to return at once to Leatherhead; and so greatly had the strength of the Martians impressed me that I had determined to take my wife to Newhaven, and go with her out of the country forthwith.  For I already perceived clearly that the country about London must inevitably be the scene of a disastrous struggle before such creatures as these could be destroyed.")
1920 Вызывает TEXT("\n\n")
1921 Вызывает TEXT("Between us and Leatherhead, however, lay the third cylinder, with its guarding giants.  Had I been alone, I think I should have taken my chance and struck across country.  But the artilleryman dissuaded me: \"It's no kindness to the right sort of wife,\" he said, \"to make her a widow\"; and in the end I agreed to go with him, under cover of the woods, northward as far as Street Cobham before I parted with him. Thence I would make a big detour by Epsom to reach Leatherhead.")
1922 Вызывает TEXT("\n\n")
1923 Вызывает TEXT("I should have started at once, but my companion had been in active service and he knew better than that.  He made me ransack the house for a flask, which he filled with whiskey; and we lined every available pocket with packets of biscuits and slices of meat.  Then we crept out of the house, and ran as quickly as we could down the ill-made road by which I had come overnight.  The houses seemed deserted. In the road lay a group of three charred bodies close together, struck dead by the Heat-Ray; and here and there were things that people had dropped--a clock, a slipper, a silver spoon, and the like poor valuables.  At the corner turning up towards the post office a little cart, filled with boxes and furniture, and horseless, heeled over on a broken wheel.  A cash box had been hastily smashed open and thrown under the debris.")
1924 Вызывает TEXT("\n\n")
1925 Вызывает TEXT("Except the lodge at the Orphanage, which was still on fire, none of the houses had suffered very greatly here.  The Heat-Ray had shaved the chimney tops and passed.  Yet, save ourselves, there did not seem to be a living soul on Maybury Hill.  The majority of the inhabitants had escaped, I suppose, by way of the Old Woking road--the road I had taken when I drove to Leatherhead--or they had hidden.")
1926 Вызывает TEXT("\n\n")
1927 Вызывает TEXT("We went down the lane, by the body of the man in black, sodden now from the overnight hail, and broke into the woods at the foot of the hill.  We pushed through these towards the railway without meeting a soul.  The woods across the line were but the scarred and blackened ruins of woods; for the most part the trees had fallen, but a certain proportion still stood, dismal grey stems, with dark brown foliage instead of green.")
1928 Вызывает TEXT("\n\n")
1929 Вызывает TEXT("On our side the fire had done no more than scorch the nearer trees; it had failed to secure its footing.  In one place the woodmen had been at work on Saturday; trees, felled and freshly trimmed, lay in a clearing, with heaps of sawdust by the sawing-machine and its engine. Hard by was a temporary hut, deserted.  There was not a breath of wind this morning, and everything was strangely still.  Even the birds were hushed, and as we hurried along I and the artilleryman talked in whispers and looked now and again over our shoulders.  Once or twice we stopped to listen.")
1930 Вызывает TEXT("\n\n")
```

<a id="sym-1166975"></a>

## RichTextHelper::GetTheWarOfTheWorlds_Part2

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 1933 · function

```
FText RichTextHelper::GetTheWarOfTheWorlds_Part2()
```

AST с фрагментами · строки 1933–1952

```
1935 Возвращает FText::FromString( TEXT("And beyond, over the blue hills that rise southward of the river, the glittering Martians went to and fro, calmly and methodically spreading their poison cloud over this patch of country and then over that, laying it again with their steam jets when it had served its purpose, and taking possession of the conquered country.  They do not seem to have aimed at extermination so much as at complete demoralisation and the destruction of any opposition.  They exploded any stores of powder they came upon, cut every telegraph, and wrecked the railways here and there.  They were hamstringing mankind.  They seemed in no hurry to extend the field of their operations, and did not come beyond the central part of London all that day.  It is possible that a very considerable number of people in London stuck to their houses through Monday morning.  Certain it is that many died at home suffocated by the Black Smoke.") TEXT("\n\n")
1938 Вызывает TEXT("Until about midday the Pool of London was an astonishing scene. Steamboats and shipping of all sorts lay there, tempted by the enormous sums of money offered by fugitives, and it is said that many who swam out to these vessels were thrust off with boathooks and drowned.  About one o'clock in the afternoon the thinning remnant of a cloud of the black vapour appeared between the arches of Blackfriars Bridge.  At that the Pool became a scene of mad confusion, fighting, and collision, and for some time a multitude of boats and barges jammed in the northern arch of the Tower Bridge, and the sailors and lightermen had to fight savagely against the people who swarmed upon them from the riverfront.  People were actually clambering down the piers of the bridge from above.")
1939 Вызывает TEXT("\n\n")
1940 Вызывает TEXT("When, an hour later, a Martian appeared beyond the Clock Tower and waded down the river, nothing but wreckage floated above Limehouse.")
1941 Вызывает TEXT("\n\n")
1942 Вызывает TEXT("Of the falling of the fifth cylinder I have presently to tell.  The sixth star fell at Wimbledon.  My brother, keeping watch beside the women in the chaise in a meadow, saw the green flash of it far beyond the hills.  On Tuesday the little party, still set upon getting across the sea, made its way through the swarming country towards Colchester. The news that the Martians were now in possession of the whole of London was confirmed.  They had been seen at Highgate, and even, it was said, at Neasden.  But they did not come into my brother's view until the morrow.")
1943 Вызывает TEXT("\n\n")
1944 Вызывает TEXT("That day the scattered multitudes began to realise the urgent need of provisions.  As they grew hungry the rights of property ceased to be regarded.  Farmers were out to defend their cattle-sheds, granaries, and ripening root crops with arms in their hands.  A number of people now, like my brother, had their faces eastward, and there were some desperate souls even going back towards London to get food. These were chiefly people from the northern suburbs, whose knowledge of the Black Smoke came by hearsay.  He heard that about half the members of the government had gathered at Birmingham, and that enormous quantities of high explosives were being prepared to be used in automatic mines across the Midland counties.")
1945 Вызывает TEXT("\n\n")
1946 Вызывает TEXT("He was also told that the Midland Railway Company had replaced the desertions of the first day's panic, had resumed traffic, and was running northward trains from St. Albans to relieve the congestion of the home counties.  There was also a placard in Chipping Ongar announcing that large stores of flour were available in the northern towns and that within twenty-four hours bread would be distributed among the starving people in the neighbourhood.  But this intelligence did not deter him from the plan of escape he had formed, and the three pressed eastward all day, and heard no more of the bread distribution than this promise.  Nor, as a matter of fact, did anyone else hear more of it.  That night fell the seventh star, falling upon Primrose Hill.  It fell while Miss Elphinstone was watching, for she took that duty alternately with my brother.  She saw it.")
1947 Вызывает TEXT("\n\n")
1948 Вызывает TEXT("On Wednesday the three fugitives--they had passed the night in a field of unripe wheat--reached Chelmsford, and there a body of the inhabitants, calling itself the Committee of Public Supply, seized the pony as provisions, and would give nothing in exchange for it but the promise of a share in it the next day.  Here there were rumours of Martians at Epping, and news of the destruction of Waltham Abbey Powder Mills in a vain attempt to blow up one of the invaders.")
1949 Вызывает TEXT("\n\n")
1950 Вызывает TEXT("People were watching for Martians here from the church towers.  My brother, very luckily for him as it chanced, preferred to push on at once to the coast rather than wait for food, although all three of them were very hungry.  By midday they passed through Tillingham, which, strangely enough, seemed to be quite silent and deserted, save for a few furtive plunderers hunting for food.  Near Tillingham they suddenly came in sight of the sea, and the most amazing crowd of shipping of all sorts that it is possible to imagine.")
1951 Вызывает TEXT("\n\n")
```

<a id="sym-1166976"></a>

## RichTextHelper::GetTheWarOfTheWorlds_Part3

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 1954 · function

```
FText RichTextHelper::GetTheWarOfTheWorlds_Part3()
```

AST с фрагментами · строки 1954–1973

```
1956 Возвращает FText::FromString( TEXT("They saw the gaunt figures separating and rising out of the water as they retreated shoreward, and one of them raised the camera-like generator of the Heat-Ray.  He held it pointing obliquely downward, and a bank of steam sprang from the water at its touch.  It must have driven through the iron of the ship's side like a white-hot iron rod through paper.") TEXT("\n\n") TEXT("But no one heeded that very much.  At the sight of the Martian's collapse the captain on the bridge yelled inarticulately, and all the crowding passengers on the steamer's stern shouted together.  And then they yelled again.  For, surging out beyond the white tumult, drove something long and black, the flames streaming from its middle parts, its ventilators and funnels spouting fire.") TEXT("\n\n") TEXT("She was alive still; the steering gear, it seems, was intact and her engines working.  She headed straight for a second Martian, and was within a hundred yards of him when the Heat-Ray came to bear.  Then with a violent thud, a blinding flash, her decks, her funnels, leaped upward.  The Martian staggered with the violence of her explosion, and in another moment the flaming wreckage, still driving forward with the impetus of its pace, had struck him and crumpled him up like a thing of cardboard.  My brother shouted involuntarily.  A boiling tumult of steam hid everything again.") TEXT("\n\n") TEXT("\"Two!\" yelled the captain.") TEXT("\n\n") TEXT("Everyone was shouting.  The whole steamer from end to end rang with frantic cheering that was taken up first by one and then by all in the crowding multitude of ships and boats that was driving out to sea.") TEXT("\n\n") TEXT("The little vessel continued to beat its way seaward, and the ironclads receded slowly towards the coast, which was hidden still by a marbled bank of vapour, part steam, part black gas, eddying and combining in the strangest way.  The fleet of refugees was scattering to the northeast; several smacks were sailing between the ironclads and the steamboat.  After a time, and before they reached the sinking cloud bank, the warships turned northward, and then abruptly went about and passed into the thickening haze of evening southward.  The coast grew faint, and at last indistinguishable amid the low banks of clouds that were gathering about the sinking sun.") TEXT("\n\n") TEXT("Then suddenly out of the golden haze of the sunset came the vibration of guns, and a form of black shadows moving.  Everyone struggled to the rail of the steamer and peered into the blinding furnace of the west, but nothing was to be distinguished clearly.  A mass of smoke rose slanting and barred the face of the sun.  The steamboat throbbed on its way through an interminable suspense.") TEXT("\n\n") TEXT("The sun sank into grey clouds, the sky flushed and darkened, the evening star trembled into sight.  It was deep twilight when the captain cried out and pointed.  My brother strained his eyes. Something rushed up into the sky out of the greyness--rushed slantingly upward and very swiftly into the luminous clearness above the clouds in the western sky; something flat and broad, and very large, that swept round in a vast curve, grew smaller, sank slowly, and vanished again into the grey mystery of the night.  And as it flew it rained down darkness upon the land.") TEXT("\n\n"))
```

<a id="sym-1166977"></a>

## RichTextHelper::GetAroundTheWorldIn80Days_Rainbow

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 1975 · function

```
FText RichTextHelper::GetAroundTheWorldIn80Days_Rainbow()
```

AST с фрагментами · строки 1975–1997

```
1977 Возвращает FText::FromString( TEXT("<Rainbow.Text.Red>\"</><Rainbow.Text.Orange>I</> <Rainbow.Text.Yellow>know</> <Rainbow.Text.Green>it;</> <Rainbow.Text.Blue>I</> <Rainbow.Text.Red>don't</> <Rainbow.Text.Orange>blame</> <Rainbow.Text.Yellow>you.</>  <Rainbow.Text.Green>We</> <Rainbow.Text.Blue>start</> <Rainbow.Text.Red>for</> <Rainbow.Text.Orange>Dover</> <Rainbow.Text.Yellow>and</> <Rainbow.Text.Green>Calais</> <Rainbow.Text.Blue>in</> <Rainbow.Text.Red>ten</> <Rainbow.Text.Orange>minutes.</>\"") TEXT("\n\n") TEXT("<Rainbow.Text.Yellow>A</> <Rainbow.Text.Green>puzzled</> <Rainbow.Text.Blue>grin</> <Rainbow.Text.Red>overspread</> <Rainbow.Text.Orange>Passepartout's</> <Rainbow.Text.Yellow>round</> <Rainbow.Text.Green>face;</> <Rainbow.Text.Blue>clearly</> <Rainbow.Text.Red>he</> <Rainbow.Text.Orange>had</> <Rainbow.Text.Yellow>not</> <Rainbow.Text.Green>comprehended</> <Rainbow.Text.Blue>his</> <Rainbow.Text.Red>employer.</>") TEXT("\n\n") TEXT("<Rainbow.Text.Orange>\"</><Rainbow.Text.Yellow>Monsieur</> <Rainbow.Text.Green>is</> <Rainbow.Text.Blue>going</> <Rainbow.Text.Red>to</> <Rainbow.Text.Orange>leave</> <Rainbow.Text.Yellow>home?</><Rainbow.Text.Green>\"</>") TEXT("\n\n") TEXT("<Rainbow.Text.Blue>\"</><Rainbow.Text.Red>Yes,</><Rainbow.Text.Orange>\"</> <Rainbow.Text.Yellow>returned</> <Rainbow.Text.Green>Phileas</> <Rainbow.Text.Blue>Fogg.</>  <Rainbow.Text.Red>\"</><Rainbow.Text.Orange>We</> <Rainbow.Text.Yellow>are</> <Rainbow.Text.Green>going</> <Rainbow.Text.Blue>round</> <Rainbow.Text.Red>the</> <Rainbow.Text.Yellow>world.</><Rainbow.Text.Green>\"</>") TEXT("\n\n") TEXT("<Rainbow.Text.Blue>Passepartout</> <Rainbow.Text.Red>opened</> <Rainbow.Text.Orange>wide</> <Rainbow.Text.Yellow>his</> <Rainbow.Text.Green>eyes,</> <Rainbow.Text.Blue>raised</> <Rainbow.Text.Red>his</> <Rainbow.Text.Orange>eyebrows,</> <Rainbow.Text.Yellow>held</> <Rainbow.Text.Green>up</> <Rainbow.Text.Blue>his</> <Rainbow.Text.Red>hands,</> <Rainbow.Text.Orange>and</> <Rainbow.Text.Yellow>seemed</> <Rainbow.Text.Green>about</> <Rainbow.Text.Blue>to</> <Rainbow.Text.Red>collapse,</> <Rainbow.Text.Orange>so</> <Rainbow.Text.Yellow>overcome</> <Rainbow.Text.Green>was</> <Rainbow.Text.Blue>he</> <Rainbow.Text.Red>with</> <Rainbow.Text.Orange>stupefied</> <Rainbow.Text.Yellow>astonishment.</>") TEXT("\n\n") TEXT("<Rainbow.Text.Green>\"</><Rainbow.Text.Blue>Round</> <Rainbow.Text.Red>the</> <Rainbow.Text.Orange>world!</><Rainbow.Text.Yellow>\"</> <Rainbow.Text.Green>he</> <Rainbow.Text.Blue>murmured.</>") TEXT("\n\n") TEXT("<Rainbow.Text.Red>\"</><Rainbow.Text.Orange>In</> <Rainbow.Text.Yellow>eighty</> <Rainbow.Text.Green>days,</><Rainbow.Text.Blue>\"</> <Rainbow.Text.Red>responded</> <Rainbow.Text.Yellow>Mr. Fogg.</>  <Rainbow.Text.Green>\"</><Rainbow.Text.Blue>So</> <Rainbow.Text.Red>we</> <Rainbow.Text.Yellow>haven't</> <Rainbow.Text.Green>a</> <Rainbow.Text.Blue>moment</> <Rainbow.Text.Red>to</> <Rainbow.Text.Orange>lose.</><Rainbow.Text.Yellow>\"</>") TEXT("\n\n") TEXT("<Rainbow.Text.Green>\"</><Rainbow.Text.Blue>But</> <Rainbow.Text.Red>the</> <Rainbow.Text.Yellow>trunks?</><Rainbow.Text.Green>\"</> <Rainbow.Text.Blue>gasped</> <Rainbow.Text.Red>Passepartout,</> <Rainbow.Text.Yellow>unconsciously</> <Rainbow.Text.Green>swaying</> <Rainbow.Text.Blue>his</> <Rainbow.Text.Red>head</> <Rainbow.Text.Yellow>from</> <Rainbow.Text.Green>right</> <Rainbow.Text.Blue>to</> <Rainbow.Text.Red>left.</>") TEXT("<Rainbow.Text.Orange>\"</><Rainbow.Text.Yellow>We'll</> <Rainbow.Text.Green>have</> <Rainbow.Text.Blue>no</> <Rainbow.Text.Red>trunks;</> <Rainbow.Text.Orange>only</> <Rainbow.Text.Yellow>a</> <Rainbow.Text.Green>carpet-bag,</> <Rainbow.Text.Blue>with</> <Rainbow.Text.Red>two</> <Rainbow.Text.Yellow>shirts</> <Rainbow.Text.Green>and</> <Rainbow.Text.Blue>three</> <Rainbow.Text.Red>pairs</> <Rainbow.Text.Orange>of</> <Rainbow.Text.Yellow>stockings</> <Rainbow.Text.Green>for</> <Rainbow.Text.Blue>me,</> <Rainbow.Text.Red>and</> <Rainbow.Text.Orange>the</> <Rainbow.Text.Yellow>same</> <Rainbow.Text.Green>for</> <Rainbow.Text.Blue>you.</>  <Rainbow.Text.Red>We'll</> <Rainbow.Text.Orange>buy</> <Rainbow.Text.Yellow>our</> <Rainbow.Text.Green>clothes</> <Rainbow.Text.Blue>on</> <Rainbow.Text.Red>the</> <Rainbow.Text.Orange>way.</>  <Rainbow.Text.Yellow>Bring</> <Rainbow.Text.Green>down</> <Rainbow.Text.Blue>my</> <Rainbow.Text.Red>mackintosh</> <Rainbow.Text.Orange>and</> <Rainbow.Text.Yellow>traveling-cloak,</> <Rainbow.Text.Green>and</> <Rainbow.Text.Blue>some</> <Rainbow.Text.Red>stout</> <Rainbow.Text.Yellow>shoes,</> <Rainbow.Text.Green>though</> <Rainbow.Text.Blue>we</> <Rainbow.Text.Red>shall</> <Rainbow.Text.Orange>do</> <Rainbow.Text.Yellow>little</> <Rainbow.Text.Green>walking.</>  <Rainbow.Text.Blue>Make haste!</><Rainbow.Text.Red>\"</>") TEXT("\n\n")
1995 Вызывает TEXT("<Rainbow.Text.Orange>Passepartout</> <Rainbow.Text.Yellow>tried</> <Rainbow.Text.Green>to</> <Rainbow.Text.Blue>reply,</> <Rainbow.Text.Red>but</> <Rainbow.Text.Orange>could</> <Rainbow.Text.Yellow>not.</>  <Rainbow.Text.Green>He</> <Rainbow.Text.Blue>went</> <Rainbow.Text.Red>out,</> <Rainbow.Text.Orange>mounted</> <Rainbow.Text.Yellow>to</> <Rainbow.Text.Green>his</> <Rainbow.Text.Blue>own</> <Rainbow.Text.Red>room,</> <Rainbow.Text.Orange>fell</> <Rainbow.Text.Yellow>into</> <Rainbow.Text.Green>a</> <Rainbow.Text.Blue>chair,</> <Rainbow.Text.Red>and</> <Rainbow.Text.Orange>muttered:</> <Rainbow.Text.Yellow>\"</><Rainbow.Text.Green>That's</> <Rainbow.Text.Blue>good,</> <Rainbow.Text.Red>that</> <Rainbow.Text.Orange>is!</> <Rainbow.Text.Yellow>And</> <Rainbow.Text.Green>I,</> <Rainbow.Text.Blue>who</> <Rainbow.Text.Red>wanted</> <Rainbow.Text.Orange>to</> <Rainbow.Text.Yellow>remain</> <Rainbow.Text.Green>quiet!</><Rainbow.Text.Blue>\"</>")
1996 Вызывает TEXT("\n\n")
```

<a id="sym-1166978"></a>

## RichTextHelper::OnBrowserLinkClicked

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 1999 · function

```
void RichTextHelper::OnBrowserLinkClicked(const FSlateHyperlinkRun::FMetadata & Metadata,TSharedRef<SWidget> ParentWidget)
```

AST · строки 1999–2011

```
2001 Объявляет — const FString* url = Metadata.Find(TEXT("href"));
2003 Если (url)
2005   Вызывает FPlatformProcess::LaunchURL(**url, nullptr, nullptr)
2007 Иначе
2009   Вызывает SpawnProClickerPopUp(LOCTEXT("FailedToFindUrlPopUpMessage", "Sorry this hyperlink is not <RichText.Tagline.TextHighlight>configured incorrectly</>!"), ParentWidget)
```

<a id="sym-1166979"></a>

## RichTextHelper::SpawnProClickerPopUp

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2013 · function

```
void RichTextHelper::SpawnProClickerPopUp(const FText & Text,TSharedRef<SWidget> ParentWidget)
```

AST · строки 2013–2033

```
2015 Объявляет — TSharedRef<SWidget> Widget = SNew(SBorder).Padding(10).BorderImage(FTestStyle::Get().GetBrush("RichText.Tagline.Background")) [ SNew(SRichTextBlock) .Text(Text) .TextStyle(FTestStyle::Get(), "RichText.Tagline.Text") .DecoratorStyleSet(&FTestStyle::Get()) .Justification(ETextJustify::Center) ];
2026 Вызывает FSlateApplication::Get().PushMenu( ParentWidget, // Parent widget should be TestSuite, not the menu thats open or it will be closed when the menu is dismissed FWidgetPath(), Widget, FSlateApplication::Get().GetCursorPos(), // summon location FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
```

<a id="sym-1166980"></a>

## SRichTextTest::SLATE_BEGIN_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2039 · function

```
SRichTextTest::SLATE_BEGIN_ARGS(SRichTextTest)
```

AST · строки 2039–2039

```
2039 Пустое тело функции.
```

<a id="sym-1166981"></a>

## SRichTextTest::SLATE_END_ARGS

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2040 · function

```
SRichTextTest::SLATE_END_ARGS()
```

Границы Ctags · строки 2040–2410

```
2044 Записывает в WrapWidth значение 600
2045 Записывает в bShouldWrap значение true
2046 Записывает в LineHeight значение 1.0f
2048 Записывает в Margin значение FMargin( 20 )
2050 Вызывает JustificationTypeOptions.Empty()
2051 Вызывает JustificationTypeOptions.Add( MakeShareable( new FString( "Left" ) ) )
2052 Вызывает JustificationTypeOptions.Add( MakeShareable( new FString( "Center" ) ) )
2053 Вызывает JustificationTypeOptions.Add( MakeShareable( new FString( "Right" ) ) )
2054 Записывает в Justification значение ETextJustify::Left
2062 Операция — this->ChildSlot [ SNew( SScrollBox ) +SScrollBox::Slot() [ SNew( SBorder ) .BorderImage( FTestStyle::Get().GetBrush( "RichText.Background" ) ) [ SNew( SVerticalBox ) + SVerticalBox::Slot().AutoHeight() .Padding(0) [ SNew( SBorder ) .BorderImage( FTestStyle::Get().GetBrush( "RichText.Tagline.Background" ) ) .Padding(0) [ SNew( SRichTextBlock ) .Text( LOCTEXT("RichTextHeader05", "This is a text heavy page that has been created to show the performance and capabilities of Slate's <RichText.Tagline.TextHighlight>SRichTextBlock</>.") ) .TextStyle( FTestStyle::Get(), "RichText.Tagline.Text" ) .DecoratorStyleSet( &FTestStyle::Get() ) .WrapTextAt( 800 ) .Justification( ETextJustify::Center ) .Margin( FMargin(20) ) ] ] + SVerticalBox::Slot().AutoHeight() .HAlign(HAlign_Center) .Padding(20) [ SNew( SRichTextBlock ) .Text( LOCTEXT("RichText.HowItWorks", "<RichText.Header>What does it do?</>\n\nThe SRichTextBlock uses a concept called Decorators to introduce new font styles, images, animation and even whole interactive widgets inline with the text.\n\nSlate comes with a couple Decorators out of the box:\n\n        \u2022  <RichText.Text.Fancy>Text</> Decorator\n        \u2022  <img src=\"RichText.ImageDecorator\"/> Image Decorator\n        \u2022  <RichText.WidgetDecorator>Widget</> Decorator\n        \u2022  <a id=\"HyperlinkDecorator\" style=\"RichText.Hyperlink\">Hyperlink</> Decorator\n\n<RichText.Header>What about options?</>\n\nOf course you can always introduce your own Decorators by implementing ITextDecorator. This will give you full customization in how your text or widget is styled. \n\nBesides the power of Decorators the SRichTextBlock comes equipped with Margin support, Left-Center-Right Text Justification, a Line Height Scalar and Highlighting.\n\n<RichText.Header>How does the markup work?</>\n\nWell the markup parser is customizable so you can adjust the markup anyway you'd like by providing your own parser.  The parser that comes with Slate though uses a syntax very similar to xml.\n\n        \u2022  &lt;TextBlockStyleName>Your text content&lt;/>\n        \u2022  &lt;img src=\"SlateBrushStyleName\"/>\n        \u2022  &lt;a id=\"YourCustomId\"/>Your hyperlink text&lt;/>\n\nIf you ever want to use the markup syntax as actual text you can escape the markup using xml style escapes. For example:\n\n        \u2022  <    &amp;lt;\n        \u2022  >    &amp;gt;\n        \u2022  \"     &amp;quot;\n\nBut you only need to escape these characters when a set of them match actual syntax so this isn't generally an issue.\n\n<RichText.Header>Are there any catches?</>\n\nThere are still plenty of things the SRichTextBlock doesn't currently support. The most notable lacking feature is not having the ability to flow text around images or widgets. ") ) .TextStyle( FTestStyle::Get(), "RichText.Text" ) .DecoratorStyleSet( &FTestStyle::Get() ) .WrapTextAt( 600 ) + SRichTextBlock::ImageDecorator() + SRichTextBlock::HyperlinkDecorator( TEXT("HyperlinkDecorator"), this, &SRichTextTest::OnHyperlinkDecoratorClicked ) + SRichTextBlock::WidgetDecorator( TEXT("RichText.WidgetDecorator"), this, &SRichTextTest::OnCreateWidgetDecoratorWidget ) ] + SVerticalBox::Slot().AutoHeight() .Padding(0) [ SNew( SBorder ) .BorderImage( FTestStyle::Get().GetBrush( "RichText.Tagline.Background" ) ) .Padding(0) [ SNew( SRichTextBlock ) .Text( LOCTEXT("RichTextHeader01", "Here is an <RichText.Tagline.TextHighlight>interactive example</> of the different <RichText.Tagline.TextHighlight>SRichTextBlock</> features in action!") ) .TextStyle( FTestStyle::Get(), "RichText.Tagline.Text" ) .DecoratorStyleSet( &FTestStyle::Get() ) .WrapTextAt( 800 ) .Justification( ETextJustify::Center ) .Margin( FMargin(20) ) ] ] + SVerticalBox::Slot().AutoHeight() .HAlign(HAlign_Center) .Padding(20) [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .Padding( 5, 0 ) [ SNew( SBorder ) .BorderImage( FTestStyle::Get().GetBrush( "RichText.Interactive.Details.Background" ) ) .Padding( 10 ) [ SNew( SBox ) .WidthOverride( 400 ) [ SNew( SGridPanel ) .FillColumn( 1, 1.0f ) + SGridPanel::Slot( 0, 0 ) .ColumnSpan( 2 ) .VAlign(VAlign_Center) [ SNew( SRichTextBlock ) .Text( LOCTEXT("RichText.MarginHeader", "Margin") ) .TextStyle( FTestStyle::Get(), "RichText.Interactive.Details.Name.Text" ) ] + SGridPanel::Slot( 0, 1 ) .Padding( 20,0,5,0 ) .VAlign(VAlign_Center) [ SNew( SRichTextBlock ) .Text( LOCTEXT("RichText.LeftMargin", "Left") ) .TextStyle( FTestStyle::Get(), "RichText.Interactive.Details.Name.Text" ) ] + SGridPanel::Slot( 1, 1 ) .Padding(0, 5) [ SNew( SSpinBox<float> ) .MinValue(0.0f) .MaxValue(65536.0f) .MaxSliderValue(100.0f) .Delta(0.25f) .Value(this, &SRichTextTest::GetLeftMargin) .OnValueChanged(this, &SRichTextTest::SetLeftMargin) .Font( FTestStyle::Get().GetFontStyle("RichText.Interactive.Details.Value.Text") ) ] + SGridPanel::Slot( 0, 2 ) .Padding( 20,0,5,0 ) .VAlign(VAlign_Center) [ SNew( SRichTextBlock ) .Text( LOCTEXT("RichText.TopMargin", "Top") ) .TextStyle( FTestStyle::Get(), "RichText.Interactive.Details.Name.Text" ) ] + SGridPanel::Slot( 1, 2 ) .Padding(0, 5) [ SNew( SSpinBox<float> ) .MinValue(0.0f) .MaxValue(65536.0f) .MaxSliderValue(100.0f) .Delta(0.25f) .Value(this, &SRichTextTest::GetTopMargin) .OnValueChanged(this, &SRichTextTest::SetTopMargin) .Font( FTestStyle::Get().GetFontStyle("RichText.Interactive.Details.Value.Text") ) ] + SGridPanel::Slot( 0, 3 ) .Padding( 20,0,5,0 ) .VAlign(VAlign_Center) [ SNew( SRichTextBlock ) .Text( LOCTEXT("RichText.RightMargin", "Right") ) .TextStyle( FTestStyle::Get(), "RichText.Interactive.Details.Name.Text" ) ] + SGridPanel::Slot( 1, 3 ) .Padding(0, 5) [ SNew( SSpinBox<float> ) .MinValue(0.0f) .MaxValue(65536.0f) .MaxSliderValue(100.0f) .Delta(0.25f) .Value(this, &SRichTextTest::GetRightMargin) .OnValueChanged(this, &SRichTextTest::SetRightMargin) .Font( FTestStyle::Get().GetFontStyle("RichText.Interactive.Details.Value.Text") ) ] + SGridPanel::Slot( 0, 4 ) .Padding( 20,0,5,0 ) .VAlign(VAlign_Center) [ SNew( SRichTextBlock ) .Text( LOCTEXT("RichText.BottomMargin", "Bottom") ) .TextStyle( FTestStyle::Get(), "RichText.Interactive.Details.Name.Text" ) ] + SGridPanel::Slot( 1, 4 ) .Padding(0, 5) [ SNew( SSpinBox<float> ) .MinValue(0.0f) .MaxValue(65536.0f) .MaxSliderValue(100.0f) .Delta(0.25f) .Value(this, &SRichTextTest::GetBottomMargin) .OnValueChanged(this, &SRichTextTest::SetBottomMargin) .Font( FTestStyle::Get().GetFontStyle("RichText.Interactive.Details.Value.Text") ) ] + SGridPanel::Slot( 0, 5 ) .Padding( 0,0,5,0 ) .VAlign(VAlign_Center) [ SNew( SRichTextBlock ) .Text( LOCTEXT("RichText.ShouldWrap", "Should Wrap") ) .TextStyle( FTestStyle::Get(), "RichText.Interactive.Details.Name.Text" ) ] + SGridPanel::Slot( 1, 5 ) .Padding(0, 5) .ColumnSpan(2) [ SNew( SCheckBox ) .IsChecked( this, &SRichTextTest::ShouldWrapRichText ) .OnCheckStateChanged( this, &SRichTextTest::ShouldWrapRichTextChanged ) .Style( FTestStyle::Get(), "RichText.Interactive.Details.Checkbox" ) ] + SGridPanel::Slot( 0, 6 ) .Padding( 0,0,5,0 ) .VAlign(VAlign_Center) [ SNew( SRichTextBlock ) .Text( LOCTEXT("RichText.WrapWidth", "Wrap Width") ) .TextStyle( FTestStyle::Get(), "RichText.Interactive.Details.Name.Text" ) ] + SGridPanel::Slot( 1, 6 ) .Padding(0, 5) [ SNew( SSpinBox<float> ) .MinValue(1.0f) .MaxValue(800.0f) .MinSliderValue(1.0f) .MaxSliderValue(800.0f) .Delta(1.0f) .Value(this, &SRichTextTest::GetWrapWidth) .OnValueChanged(this, &SRichTextTest::SetWrapWidth) .Font( FTestStyle::Get().GetFontStyle("RichText.Interactive.Details.Value.Text") ) ] + SGridPanel::Slot( 0, 7 ) .Padding( 0,0,5,0 ) .VAlign(VAlign_Center) [ SNew( SRichTextBlock ) .Text( LOCTEXT("RichText.TextJustify", "Text Justify") ) .TextStyle( FTestStyle::Get(), "RichText.Interactive.Details.Name.Text" ) ] + SGridPanel::Slot( 1, 7 ) .Padding(0, 5) [ SNew( SComboBox< TSharedPtr< FString > > ) .OptionsSource( &JustificationTypeOptions ) .OnSelectionChanged( this, &SRichTextTest::JustificationComboBoxSelectionChanged ) .OnGenerateWidget( this, &SRichTextTest::MakeWidgetFromJustificationOption ) [ SNew( STextBlock ) .Text( this, &SRichTextTest::JustificationGetSelectedText ) .TextStyle( FTestStyle::Get(), "RichText.Interactive.Details.Value.Text" ) ] ] + SGridPanel::Slot( 0, 8 ) .Padding( 0,0,5,0 ) .VAlign(VAlign_Center) [ SNew( SRichTextBlock ) .Text( LOCTEXT("RichText.LineHeight", "Line Height") ) .TextStyle( FTestStyle::Get(), "RichText.Interactive.Details.Name.Text" ) ] + SGridPanel::Slot( 1, 8 ) .Padding(0, 5) [ SNew( SSpinBox<float> ) .MinValue(0.1f) .MaxValue(5.0f) .MinSliderValue(0.1f) .MaxSliderValue(5) .Value(this, &SRichTextTest::GetLineHeight) .OnValueChanged(this, &SRichTextTest::SetLineHeight) .Font( FTestStyle::Get().GetFontStyle("RichText.Interactive.Details.Value.Text") ) ] ] ] ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) [ SNew( SBox ).WidthOverride( 800 ) .HAlign(HAlign_Center) [ SNew( SVerticalBox ) + SVerticalBox::Slot().AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding( 5, 5 ) [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .MaxWidth( 300 ) [ SNew( SSearchBox ) .OnTextChanged( this, &SRichTextTest::OnTextChanged ) ] ] + SVerticalBox::Slot() [ SNew(SBorder) .Padding( 5.0f ) .BorderImage( FCoreStyle::Get().GetBrush("BoxShadow") ) [ SNew( SBorder ) .Padding( 2 ) .HAlign(HAlign_Center) .BorderImage( FTestStyle::Get().GetBrush( "RichText.Background" ) ) [ SAssignNew( InteractiveRichText, SRichTextBlock ) .Text( RichTextHelper::GetAliceInWonderland() ) .TextStyle( FTestStyle::Get(), "RichText.Interactive.Text" ) .DecoratorStyleSet( &FTestStyle::Get() ) .Margin( this, &SRichTextTest::GetRichTextMargin ) .WrapTextAt( this, &SRichTextTest::GetRichTextWrapWidthValue ) .Justification( this, &SRichTextTest::JustificationGetSelected ) .LineHeightPercentage( this, &SRichTextTest::GetLineHeight ) + SRichTextBlock::HyperlinkDecorator( TEXT("browser"), FSlateHyperlinkRun::FOnClick::CreateStatic( &RichTextHelper::OnBrowserLinkClicked, AsShared() ) ) ] ] ] ] ] +SHorizontalBox::Slot() .FillWidth( 1.0f ) ] + SVerticalBox::Slot().AutoHeight() .Padding(0) [ SNew( SBorder ) .BorderImage( FTestStyle::Get().GetBrush( "RichText.Tagline.Background" ) ) .Padding(0) [ SNew( SRichTextBlock) .Text( LOCTEXT("RichTextHeader02", "Here's a bunch of text just to <RichText.Tagline.TextHighlight>measure performance</>.") ) .TextStyle( FTestStyle::Get(), "RichText.Tagline.Text" ) .DecoratorStyleSet( &FTestStyle::Get() ) .WrapTextAt( 800 ) .Justification( ETextJustify::Center ) .Margin( FMargin(20) ) ] ] + SVerticalBox::Slot().AutoHeight() .HAlign(HAlign_Center) .Padding(20) [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() [ SNew( SRichTextBlock) .Text( RichTextHelper::GetTheWarOfTheWorlds_Part1() ) .TextStyle( FTestStyle::Get(), "TheWarOfTheWorlds.Text" ) .DecoratorStyleSet( &FTestStyle::Get() ) .WrapTextAt( 266 ) ] + SHorizontalBox::Slot() .Padding( 25, 0 ) [ SNew( SRichTextBlock) .Text( RichTextHelper::GetTheWarOfTheWorlds_Part2() ) .TextStyle( FTestStyle::Get(), "TheWarOfTheWorlds.Text" ) .DecoratorStyleSet( &FTestStyle::Get() ) .WrapTextAt( 266 ) ] + SHorizontalBox::Slot() [ SNew( SRichTextBlock) .Text( RichTextHelper::GetTheWarOfTheWorlds_Part3() ) .TextStyle( FTestStyle::Get(), "TheWarOfTheWorlds.Text" ) .DecoratorStyleSet( &FTestStyle::Get() ) .WrapTextAt( 266 ) ] ] + SVerticalBox::Slot().AutoHeight() .Padding(0) [ SNew( SBorder ) .BorderImage( FTestStyle::Get().GetBrush( "RichText.Tagline.Background" ) ) .Padding(0) [ SNew( SRichTextBlock) .Text( LOCTEXT("RichTextHeader03", "Here's a bunch of text in rainbow colors!\n<RichText.Tagline.SubtleText>Also to measure </><RichText.Tagline.SubtleTextHighlight>performance</><RichText.Tagline.SubtleText>, why else?</> ") ) .TextStyle( FTestStyle::Get(), "RichText.Tagline.Text" ) .DecoratorStyleSet( &FTestStyle::Get() ) .WrapTextAt( 800 ) .Justification( ETextJustify::Center ) .Margin( FMargin(20) ) ] ] + SVerticalBox::Slot().AutoHeight() .HAlign(HAlign_Center) .Padding(20) [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() [ SNew( SRichTextBlock) .Text( RichTextHelper::GetAroundTheWorldIn80Days_Rainbow() ) .TextStyle( FTestStyle::Get(), "Rainbow.Text" ) .DecoratorStyleSet( &FTestStyle::Get() ) .WrapTextAt( 600 ) ] ] + SVerticalBox::Slot().AutoHeight() .Padding(0) [ SNew( SBox ) .WidthOverride( 800 ) .HeightOverride( 200 ) [ SNew( SBorder ) .BorderImage( FTestStyle::Get().GetBrush( "RichText.Tagline.Background" ) ) .Padding(0) [ SNew( SRichTextBlock) .Text( LOCTEXT("RichTextHeader04", "That's all <RichText.Tagline.TextHighlight>folks</>. Hope you enjoyed this page about <RichText.Tagline.TextHighlight>SRichTextBlock</>!") ) .TextStyle( FTestStyle::Get(), "RichText.Tagline.Text" ) .DecoratorStyleSet( &FTestStyle::Get() ) .WrapTextAt( 800 ) .Justification( ETextJustify::Center ) .Margin( FMargin(20) ) ] ] ] ] ] ]
```

<a id="sym-1166982"></a>

## SRichTextTest::OnCreateWidgetDecoratorWidget

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2412 · function

```
FSlateWidgetRun::FWidgetRunInfo SRichTextTest::OnCreateWidgetDecoratorWidget(const FTextRunInfo & RunInfo,const ISlateStyle * Style) const
```

AST · строки 2412–2436

```
2414 Объявляет — TSharedRef< SWidget > Widget = SNew( SButton ) .OnClicked( const_cast<SRichTextTest*>(this), &SRichTextTest::OnWidgetDecoratorClicked ) .ToolTip( SNew( SToolTip ) .BorderImage( FTestStyle::Get().GetBrush( "RichText.Tagline.Background" ) ) [ SNew( SRichTextBlock ) .Text( LOCTEXT("WidgetDecoratorTooltip", " With the <RichText.TextHighlight>Widget Decorator</> you can <RichText.TextHighlight>inline any widget</> in your text!") ) .TextStyle( FTestStyle::Get(), "RichText.Text" ) .DecoratorStyleSet( &FTestStyle::Get() ) ] ) [ SNew( SRichTextBlock ) .Text( RunInfo.Content ) .TextStyle( FTestStyle::Get(), "RichText.Text" ) .DecoratorStyleSet( &FTestStyle::Get() ) ];
2432 Объявляет — TSharedRef< FSlateFontMeasure > FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
2433 Объявляет — int16 Baseline = FontMeasure->GetBaseline( FTestStyle::Get().GetWidgetStyle<FTextBlockStyle>( "RichText.Text" ).Font );
2435 Возвращает FSlateWidgetRun::FWidgetRunInfo( Widget, Baseline - 3 )
```

<a id="sym-1166983"></a>

## SRichTextTest::OnWidgetDecoratorClicked

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2438 · function

```
FReply SRichTextTest::OnWidgetDecoratorClicked()
```

AST · строки 2438–2442

```
2440 Вызывает RichTextHelper::SpawnProClickerPopUp( LOCTEXT("WidgetDecoratorExamplePopUpMessage", "I don't really do anything. <RichText.Tagline.TextHighlight>Sorry</>."), AsShared() )
2441 Возвращает FReply::Handled()
```

<a id="sym-1166984"></a>

## SRichTextTest::OnHyperlinkDecoratorClicked

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2444 · function

```
void SRichTextTest::OnHyperlinkDecoratorClicked(const FSlateHyperlinkRun::FMetadata & Metadata)
```

AST · строки 2444–2447

```
2446 Вызывает RichTextHelper::SpawnProClickerPopUp( LOCTEXT("HyperlinkDecoratorExamplePopUpMessage", "You're a <RichText.Tagline.TextHighlight>pro</> at clicking!"), AsShared() )
```

<a id="sym-1166985"></a>

## SRichTextTest::OnTextChanged

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2449 · function

```
void SRichTextTest::OnTextChanged(const FText & NewText)
```

Передаёт управление InteractiveRichText->SetHighlightText с аргументами  NewText . Сам вызов записан как отдельная инструкция.

AST · строки 2449–2452

```
2451 Вызывает InteractiveRichText->SetHighlightText( NewText )
```

<a id="sym-1166986"></a>

## SRichTextTest::GetLeftMargin

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2454 · function

```
float SRichTextTest::GetLeftMargin() const
```

AST · строки 2454–2457

```
2456 Возвращает Margin.Left
```

<a id="sym-1166987"></a>

## SRichTextTest::SetLeftMargin

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2459 · function

```
void SRichTextTest::SetLeftMargin(float Value)
```

Выполняет присваивание Margin.Left из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2459–2462

```
2461 Записывает в Margin.Left значение Value
```

<a id="sym-1166988"></a>

## SRichTextTest::GetTopMargin

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2464 · function

```
float SRichTextTest::GetTopMargin() const
```

AST · строки 2464–2467

```
2466 Возвращает Margin.Top
```

<a id="sym-1166989"></a>

## SRichTextTest::SetTopMargin

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2469 · function

```
void SRichTextTest::SetTopMargin(float Value)
```

Выполняет присваивание Margin.Top из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2469–2472

```
2471 Записывает в Margin.Top значение Value
```

<a id="sym-1166990"></a>

## SRichTextTest::GetRightMargin

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2474 · function

```
float SRichTextTest::GetRightMargin() const
```

AST · строки 2474–2477

```
2476 Возвращает Margin.Right
```

<a id="sym-1166991"></a>

## SRichTextTest::SetRightMargin

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2479 · function

```
void SRichTextTest::SetRightMargin(float Value)
```

Выполняет присваивание Margin.Right из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2479–2482

```
2481 Записывает в Margin.Right значение Value
```

<a id="sym-1166992"></a>

## SRichTextTest::GetBottomMargin

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2484 · function

```
float SRichTextTest::GetBottomMargin() const
```

AST · строки 2484–2487

```
2486 Возвращает Margin.Bottom
```

<a id="sym-1166993"></a>

## SRichTextTest::SetBottomMargin

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2489 · function

```
void SRichTextTest::SetBottomMargin(float Value)
```

Выполняет присваивание Margin.Bottom из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2489–2492

```
2491 Записывает в Margin.Bottom значение Value
```

<a id="sym-1166994"></a>

## SRichTextTest::GetRichTextMargin

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2494 · function

```
FMargin SRichTextTest::GetRichTextMargin() const
```

AST · строки 2494–2497

```
2496 Возвращает Margin
```

<a id="sym-1166995"></a>

## SRichTextTest::MakeWidgetFromJustificationOption

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2499 · function

```
TSharedRef<SWidget> SRichTextTest::MakeWidgetFromJustificationOption(TSharedPtr<FString> Value)
```

AST · строки 2499–2502

```
2501 Возвращает SNew(STextBlock) .Text( JustificationGetText( Value ) )
```

<a id="sym-1166996"></a>

## SRichTextTest::JustificationComboBoxSelectionChanged

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2504 · function

```
void SRichTextTest::JustificationComboBoxSelectionChanged(TSharedPtr<FString> Value,ESelectInfo::Type SelectInfo)
```

AST · строки 2504–2526

```
2506 Если ( *Value == TEXT("Left") )
2508   Записывает в Justification значение ETextJustify::Left
2510 Иначе
2510   Если ( *Value == TEXT("Center") )
2512     Записывает в Justification значение ETextJustify::Center
2514   Иначе
2514     Если ( *Value == TEXT("Right") )
2516       Записывает в Justification значение ETextJustify::Right
2518     Иначе
2518       Если ( *Value == TEXT("Invariant Left") )
2520         Записывает в Justification значение ETextJustify::InvariantLeft
2522       Иначе
2522         Если ( *Value == TEXT("Invariant Right") )
2524           Записывает в Justification значение ETextJustify::InvariantRight
```

<a id="sym-1166997"></a>

## SRichTextTest::JustificationGetSelectedText

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2528 · function

```
FText SRichTextTest::JustificationGetSelectedText() const
```

AST · строки 2528–2552

```
2530 Объявляет — FText Text;
2531 Если ( Justification == ETextJustify::Left )
2533   Записывает в Text значение LOCTEXT("TextJustify::Left", "Left")
2535 Иначе
2535   Если ( Justification == ETextJustify::Center )
2537     Записывает в Text значение LOCTEXT("TextJustify::Center", "Center")
2539   Иначе
2539     Если ( Justification == ETextJustify::Right )
2541       Записывает в Text значение LOCTEXT("TextJustify::Right", "Right")
2543     Иначе
2543       Если ( Justification == ETextJustify::InvariantLeft )
2545         Записывает в Text значение LOCTEXT("TextJustify::InvariantLeft", "Invariant Left")
2547       Иначе
2547         Если ( Justification == ETextJustify::InvariantRight )
2549           Записывает в Text значение LOCTEXT("TextJustify::InvariantRight", "Invariant Right")
2551 Возвращает Text
```

<a id="sym-1166998"></a>

## SRichTextTest::JustificationGetSelected

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2554 · function

```
ETextJustify::Type SRichTextTest::JustificationGetSelected() const
```

AST · строки 2554–2557

```
2556 Возвращает Justification
```

<a id="sym-1166999"></a>

## SRichTextTest::JustificationGetText

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2559 · function

```
FText SRichTextTest::JustificationGetText(TSharedPtr<FString> Value) const
```

AST · строки 2559–2576

```
2561 Объявляет — FText Text;
2562 Если ( *Value == TEXT("Left") )
2564   Записывает в Text значение LOCTEXT("TextJustify::Left", "Left")
2566 Иначе
2566   Если ( *Value == TEXT("Center") )
2568     Записывает в Text значение LOCTEXT("TextJustify::Center", "Center")
2570   Иначе
2570     Если ( *Value == TEXT("Right") )
2572       Записывает в Text значение LOCTEXT("TextJustify::Right", "Right")
2575 Возвращает Text
```

<a id="sym-1167000"></a>

## SRichTextTest::GetWrapWidth

Source/Runtime/AppFramework/Private/Widgets/Testing/STestSuite.cpp, строка 2578 · function

```
float SRichTextTest::GetWrapWidth() const
```

AST · строки 2578–2581

```
2580 Возвращает WrapWidth
```

