# Записи 213001–214000

[По модулям](README.md) · [Предыдущий том](symbols-0213.md) · [Следующий том](symbols-0215.md)

<a id="sym-213001"></a>

## FAnimNode_RemapCurves::Evaluate_AnyThread

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/AnimNode_RemapCurves.h, строка 18 · prototype

```
UE_API void FAnimNode_RemapCurves::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-0213.md#sym-212946)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-213002"></a>

## FAnimNode_RemapCurves::Serialize

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/AnimNode_RemapCurves.h, строка 20 · prototype

```
UE_API bool FAnimNode_RemapCurves::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0213.md#sym-212948)

<a id="sym-213003"></a>

## FAnimNode_RemapCurvesBase::Initialize_AnyThread

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/AnimNode_RemapCurvesBase.h, строка 50 · prototype

```
UE_API void FAnimNode_RemapCurvesBase::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-0213.md#sym-212950)

Комментарий исходника

```
FAnimNode_Base overrides
```

<a id="sym-213004"></a>

## FAnimNode_RemapCurvesBase::CacheBones_AnyThread

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/AnimNode_RemapCurvesBase.h, строка 51 · prototype

```
UE_API void FAnimNode_RemapCurvesBase::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-0213.md#sym-212951)

<a id="sym-213005"></a>

## FAnimNode_RemapCurvesBase::Update_AnyThread

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/AnimNode_RemapCurvesBase.h, строка 52 · prototype

```
UE_API void FAnimNode_RemapCurvesBase::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0213.md#sym-212952)

<a id="sym-213006"></a>

## FAnimNode_RemapCurvesBase::ParseAndCacheExpressions

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/AnimNode_RemapCurvesBase.h, строка 56 · prototype

```
UE_API void FAnimNode_RemapCurvesBase::ParseAndCacheExpressions()
```

[Разбор связанной реализации](symbols-0213.md#sym-212956)

Комментарий исходника

```
Parse and cache expressions defined in ExpressionList or CurveExpressions, depending on on use.
```

<a id="sym-213007"></a>

## FAnimNode_RemapCurvesBase::VerifyExpressions

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/AnimNode_RemapCurvesBase.h, строка 60 · prototype

```
UE_API void FAnimNode_RemapCurvesBase::VerifyExpressions(const USkeletalMeshComponent * InTargetComponent,const USkeletalMeshComponent * InSourceComponent,TFunction<void (FString)> InReportingFunc) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212957)

Комментарий исходника

```
Call to verify the expressions. Write out any warnings to the InReportingFunc function.
```

<a id="sym-213008"></a>

## FAnimNode_RemapCurvesBase::CanVerifyExpressions

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/AnimNode_RemapCurvesBase.h, строка 67 · prototype

```
UE_API bool FAnimNode_RemapCurvesBase::CanVerifyExpressions() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212960)

Комментарий исходника

```
Returns true if we're able to verify expressions at all. I.e. if the expression engine has not been initialized.
```

<a id="sym-213009"></a>

## FAnimNode_RemapCurvesBase::SerializeNode

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/AnimNode_RemapCurvesBase.h, строка 72 · prototype

```
UE_API void FAnimNode_RemapCurvesBase::SerializeNode(FArchive & Ar,void * InNodeThisPtr,UScriptStruct * InNodeStruct)
```

[Разбор связанной реализации](symbols-0213.md#sym-212953)

Комментарий исходника

```
Specialized serializer to serialize expression data.
```

<a id="sym-213010"></a>

## FAnimNode_RemapCurvesBase::GetCompiledAssignments

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/AnimNode_RemapCurvesBase.h, строка 74 · prototype

```
UE_API const TMap<FName,CurveExpression::Evaluator::FExpressionObject> & FAnimNode_RemapCurvesBase::GetCompiledAssignments() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212954)

<a id="sym-213011"></a>

## FAnimNode_RemapCurvesBase::GetCompiledExpressionConstants

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/AnimNode_RemapCurvesBase.h, строка 75 · prototype

```
UE_API const TArray<FName> & FAnimNode_RemapCurvesBase::GetCompiledExpressionConstants() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212955)

<a id="sym-213012"></a>

## FAnimNode_RemapCurvesBase::GetRawExpressions

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/AnimNode_RemapCurvesBase.h, строка 77 · prototype

```
UE_API TMap<FName,FStringView> FAnimNode_RemapCurvesBase::GetRawExpressions() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212961)

<a id="sym-213013"></a>

## FAnimNode_RemapCurvesFromMesh::HasPreUpdate

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/AnimNode_RemapCurvesFromMesh.h, строка 27 · function

```
bool FAnimNode_RemapCurvesFromMesh::HasPreUpdate() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-213014"></a>

## FAnimNode_RemapCurvesFromMesh::PreUpdate

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/AnimNode_RemapCurvesFromMesh.h, строка 28 · prototype

```
UE_API void FAnimNode_RemapCurvesFromMesh::PreUpdate(const UAnimInstance * InAnimInstance)
```

[Разбор связанной реализации](symbols-0213.md#sym-212962)

<a id="sym-213015"></a>

## FAnimNode_RemapCurvesFromMesh::Evaluate_AnyThread

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/AnimNode_RemapCurvesFromMesh.h, строка 29 · prototype

```
UE_API void FAnimNode_RemapCurvesFromMesh::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-0213.md#sym-212963)

<a id="sym-213016"></a>

## FAnimNode_RemapCurvesFromMesh::GatherDebugData

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/AnimNode_RemapCurvesFromMesh.h, строка 30 · prototype

```
UE_API void FAnimNode_RemapCurvesFromMesh::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-0213.md#sym-212965)

<a id="sym-213017"></a>

## FAnimNode_RemapCurvesFromMesh::Serialize

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/AnimNode_RemapCurvesFromMesh.h, строка 32 · prototype

```
UE_API bool FAnimNode_RemapCurvesFromMesh::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0213.md#sym-212966)

<a id="sym-213018"></a>

## FAnimNode_RemapCurvesFromMesh::ReinitializeMeshComponent

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/AnimNode_RemapCurvesFromMesh.h, строка 35 · prototype

```
UE_API void FAnimNode_RemapCurvesFromMesh::ReinitializeMeshComponent(USkeletalMeshComponent * InNewSkeletalMeshComponent,USkeletalMeshComponent * InTargetMeshComponent)
```

[Разбор связанной реализации](symbols-0213.md#sym-212967)

<a id="sym-213019"></a>

## FAnimNode_RemapCurvesFromMesh::RefreshMeshComponent

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/AnimNode_RemapCurvesFromMesh.h, строка 36 · prototype

```
UE_API void FAnimNode_RemapCurvesFromMesh::RefreshMeshComponent(USkeletalMeshComponent * InTargetMeshComponent)
```

[Разбор связанной реализации](symbols-0213.md#sym-212968)

<a id="sym-213020"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/CurveExpressionModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCurveExpression,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-213021"></a>

## FCurveExpressionList::GetAssignments

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/CurveExpressionsDataAsset.h, строка 40 · prototype

```
TArray<FCurveExpressionAssignment> FCurveExpressionList::GetAssignments() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212974)

<a id="sym-213022"></a>

## FCurveExpressionList::GetParsedAssignments

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/CurveExpressionsDataAsset.h, строка 43 · prototype

```
TArray<FCurveExpressionParsedAssignment> FCurveExpressionList::GetParsedAssignments() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212976)

Комментарий исходника

```
Return compiled expression results
```

<a id="sym-213023"></a>

## UCurveExpressionsDataAsset::GetCompiledExpressionData

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/CurveExpressionsDataAsset.h, строка 65 · function

```
TSharedPtr<const FExpressionData> UCurveExpressionsDataAsset::GetCompiledExpressionData() const
```

AST · строки 65–65

```
65 Возвращает ExpressionData
```

<a id="sym-213024"></a>

## UCurveExpressionsDataAsset::Serialize

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/CurveExpressionsDataAsset.h, строка 68 · prototype

```
UE_API void UCurveExpressionsDataAsset::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0213.md#sym-212977)

Комментарий исходника

```
UObject overrides
```

<a id="sym-213025"></a>

## UCurveExpressionsDataAsset::PostEditChangeProperty

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/CurveExpressionsDataAsset.h, строка 70 · prototype

```
UE_API void UCurveExpressionsDataAsset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0213.md#sym-212978)

<a id="sym-213026"></a>

## UCurveExpressionsDataAsset::CompileExpressions

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/CurveExpressionsDataAsset.h, строка 75 · prototype

```
UE_API void UCurveExpressionsDataAsset::CompileExpressions()
```

[Разбор связанной реализации](symbols-0213.md#sym-212979)

<a id="sym-213027"></a>

## CurveExpression::Evaluator::FParseLocation::FParseLocation

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/ExpressionEvaluator.h, строка 18 · prototype

```
CurveExpression::Evaluator::FParseLocation::FParseLocation()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-213028"></a>

## CurveExpression::Evaluator::FParseLocation::FParseLocation

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/ExpressionEvaluator.h, строка 19 · function

```
CurveExpression::Evaluator::FParseLocation::FParseLocation(int32 InStart,int32 InEndLocation)
```

AST · строки 19–22

```
19 Инициализирует — : Start(InStart), End(InEndLocation)
22 Пустое тело функции.
```

<a id="sym-213029"></a>

## CurveExpression::Evaluator::FParseLocation::FParseLocation

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/ExpressionEvaluator.h, строка 23 · function

```
CurveExpression::Evaluator::FParseLocation::FParseLocation(FStringView InParseRange,const TCHAR * InParseStart)
```

AST · строки 23–26

```
23 Инициализирует — : Start(static_cast<int32>(InParseRange.begin() - InParseStart)), End(static_cast<int32>(InParseRange.end() - InParseStart))
26 Пустое тело функции.
```

<a id="sym-213030"></a>

## CurveExpression::Evaluator::FParseLocation::Join

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/ExpressionEvaluator.h, строка 29 · function

```
FParseLocation CurveExpression::Evaluator::FParseLocation::Join(const FParseLocation & InLocation) const
```

AST · строки 29–32

```
31 Возвращает FParseLocation(FMath::Min(Start, InLocation.Start), FMath::Max(End, InLocation.End))
```

<a id="sym-213031"></a>

## CurveExpression::Evaluator::FParseError::FParseError

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/ExpressionEvaluator.h, строка 40 · prototype

```
CurveExpression::Evaluator::FParseError::FParseError()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-213032"></a>

## CurveExpression::Evaluator::FParseError::FParseError

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/ExpressionEvaluator.h, строка 41 · function

```
CurveExpression::Evaluator::FParseError::FParseError(FString && InMessage,FParseLocation InLocation)
```

AST · строки 41–44

```
41 Инициализирует — : Message(MoveTemp(InMessage)), Location(InLocation)
44 Пустое тело функции.
```

<a id="sym-213033"></a>

## CurveExpression::Evaluator::FExpressionObject::ToString

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/ExpressionEvaluator.h, строка 55 · prototype

```
FString CurveExpression::Evaluator::FExpressionObject::ToString() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212984)

<a id="sym-213034"></a>

## CurveExpression::Evaluator::FExpressionObject::GetUsedConstants

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/ExpressionEvaluator.h, строка 58 · prototype

```
TSet<FName> CurveExpression::Evaluator::FExpressionObject::GetUsedConstants() const
```

[Разбор связанной реализации](symbols-0213.md#sym-212985)

Комментарий исходника

```
Returns all named constants used by this expression
```

<a id="sym-213035"></a>

## CurveExpression::Evaluator::FExpressionObject::Load

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/ExpressionEvaluator.h, строка 60 · prototype

```
void CurveExpression::Evaluator::FExpressionObject::Load(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0213.md#sym-212986)

<a id="sym-213036"></a>

## CurveExpression::Evaluator::FExpressionObject::Save

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/ExpressionEvaluator.h, строка 61 · prototype

```
void CurveExpression::Evaluator::FExpressionObject::Save(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212987)

<a id="sym-213037"></a>

## CurveExpression::Evaluator::FExpressionObject::FFunctionRef::FFunctionRef

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/ExpressionEvaluator.h, строка 79 · function

```
CurveExpression::Evaluator::FExpressionObject::FFunctionRef::FFunctionRef(int32 InIndex)
```

AST · строки 79–79

```
79 Инициализирует — : Index(InIndex)
79 Пустое тело функции.
```

<a id="sym-213038"></a>

## CurveExpression::Evaluator::FEngine::Parse

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/ExpressionEvaluator.h, строка 118 · prototype

```
UE_API TVariant<FExpressionObject,FParseError> CurveExpression::Evaluator::FEngine::Parse(FStringView InExpression,TFunction<TOptional<float> (FName InConstantName)> InConstantEvaluator={} ) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212994)

Комментарий исходника

```
Parse an expression and either receive an error or a expression execution object that
 matches this evaluator.
```

<a id="sym-213039"></a>

## CurveExpression::Evaluator::FEngine::Execute

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/ExpressionEvaluator.h, строка 127 · prototype

```
UE_API float CurveExpression::Evaluator::FEngine::Execute(const FExpressionObject & InExpressionObject,TFunctionRef<TOptional<float> (FName InConstantName)> InConstantEvaluator) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212998)

Комментарий исходника

```
Executes the given expression object.
 \param InExpressionObject The parsed expression object to evaluate.
 \param InConstantEvaluator A function that returns the value of a given constant, if it's known, or none otherwise.
```

<a id="sym-213040"></a>

## CurveExpression::Evaluator::FEngine::Evaluate

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/ExpressionEvaluator.h, строка 135 · prototype

```
UE_API TOptional<float> CurveExpression::Evaluator::FEngine::Evaluate(FStringView InExpression,TFunctionRef<TOptional<float> (FName InConstantName)> InConstantEvaluator) const
```

[Разбор связанной реализации](symbols-0213.md#sym-212999)

Комментарий исходника

```
Evaluate an expression directly and returns the result. If the expression is incorrectly
 formed, then the optional return value holds nothing.
```

<a id="sym-213041"></a>

## CurveExpression::Evaluator::FEngine::Verify

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/ExpressionEvaluator.h, строка 142 · prototype

```
UE_API TOptional<FParseError> CurveExpression::Evaluator::FEngine::Verify(FStringView InExpression,TFunction<TOptional<float> (FName InConstantName)> InConstantEvaluator={} ) const
```

[Разбор связанной реализации](symbols-0213.md#sym-213000)

Комментарий исходника

```
Verify an expression. Does not check for variable validity, only that the expression
 can be evaluated
```

<a id="sym-213042"></a>

## CurveExpression::Evaluator::FEngine::FTokenParseResult::FTokenParseResult

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/ExpressionEvaluator.h, строка 168 · prototype

```
CurveExpression::Evaluator::FEngine::FTokenParseResult::FTokenParseResult()
```

Явное объявление · строки 168–168

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-213043"></a>

## CurveExpression::Evaluator::FEngine::FTokenParseResult::FTokenParseResult

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/ExpressionEvaluator.h, строка 170 · function

```
CurveExpression::Evaluator::FEngine::FTokenParseResult::FTokenParseResult(FToken && InToken,FStringView InTokenRange,const TCHAR * InExpression)
```

AST · строки 170–173

```
170 Инициализирует — : Result(TInPlaceType<FToken>(), MoveTemp(InToken)), Location(InTokenRange, InExpression)
173 Пустое тело функции.
```

<a id="sym-213044"></a>

## CurveExpression::Evaluator::FEngine::FTokenParseResult::FTokenParseResult

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/ExpressionEvaluator.h, строка 175 · function

```
CurveExpression::Evaluator::FEngine::FTokenParseResult::FTokenParseResult(FString && InError,FStringView InTokenRange,const TCHAR * InExpression)
```

AST · строки 175–178

```
175 Инициализирует — : Result(TInPlaceType<FString>(), MoveTemp(InError)), Location(InTokenRange, InExpression)
178 Пустое тело функции.
```

<a id="sym-213045"></a>

## CurveExpression::Evaluator::FEngine::FTokenParseResult::IsError

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/ExpressionEvaluator.h, строка 180 · function

```
bool CurveExpression::Evaluator::FEngine::FTokenParseResult::IsError() const
```

AST · строки 180–180

```
180 Возвращает Result.IsType<FString>()
```

<a id="sym-213046"></a>

## CurveExpression::Evaluator::FEngine::FTokenParseResult::IsToken

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/ExpressionEvaluator.h, строка 181 · function

```
bool CurveExpression::Evaluator::FEngine::FTokenParseResult::IsToken() const
```

AST · строки 181–181

```
181 Возвращает Result.IsType<FToken>()
```

<a id="sym-213047"></a>

## CurveExpression::Evaluator::FEngine::FTokenParseResult::GetToken

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/ExpressionEvaluator.h, строка 183 · function

```
const FToken & CurveExpression::Evaluator::FEngine::FTokenParseResult::GetToken() const
```

Границы Ctags · строки 183–186

```
185 Возвращает Result.Get<FToken>()
```

<a id="sym-213048"></a>

## CurveExpression::Evaluator::FEngine::FTokenParseResult::GetParseError

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/ExpressionEvaluator.h, строка 188 · function

```
FParseError CurveExpression::Evaluator::FEngine::FTokenParseResult::GetParseError()
```

AST · строки 188–191

```
190 Возвращает FParseError(MoveTemp(Result.Get<FString>()), Location)
```

<a id="sym-213049"></a>

## CurveExpression::Evaluator::FEngine::ParseFloat

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/ExpressionEvaluator.h, строка 200 · prototype

```
UE_API FTokenParseResult CurveExpression::Evaluator::FEngine::ParseFloat(FStringView & InOutParseRange,FStringView InExpression)
```

[Разбор связанной реализации](symbols-0213.md#sym-212990)

Комментарий исходника

```
Parse a floating point value and return the result (or error). Same semantics
 apply as with ParseToken.
```

<a id="sym-213050"></a>

## CurveExpression::Evaluator::FEngine::ParseIdentifier

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/ExpressionEvaluator.h, строка 208 · prototype

```
UE_API FTokenParseResult CurveExpression::Evaluator::FEngine::ParseIdentifier(FStringView & InOutParseRange,FStringView InExpression)
```

[Разбор связанной реализации](symbols-0213.md#sym-212991)

Комментарий исходника

```
Parse a constant reference and return the result (or error). Same semantics
 apply as with ParseToken.
```

<a id="sym-213051"></a>

## CurveExpression::Evaluator::FEngine::ParseToken

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/ExpressionEvaluator.h, строка 218 · prototype

```
UE_API FTokenParseResult CurveExpression::Evaluator::FEngine::ParseToken(FStringView & InOutParseRange,FStringView InExpression)
```

[Разбор связанной реализации](symbols-0213.md#sym-212992)

Комментарий исходника

```
Parse a single token from the beginning of the range, returning either the token
 or an error, if one was encountered.
 If the token was successfully parsed, then the given string view range gets updated
 with the new starting point at the end of the token just parsed
```

<a id="sym-213052"></a>

## CurveExpression::Evaluator::FEngine::TokenToString

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/ExpressionEvaluator.h, строка 224 · prototype

```
UE_API FString CurveExpression::Evaluator::FEngine::TokenToString(const FToken & InToken)
```

[Разбор связанной реализации](symbols-0213.md#sym-212989)

Комментарий исходника

```
Helper function to get a text version of a token.
```

<a id="sym-213053"></a>

## operator <<

Plugins/Experimental/Animation/CurveExpression/Source/Runtime/Public/ExpressionEvaluator.h, строка 241 · function

```
FArchive & operator <<(FArchive & Ar,CurveExpression::Evaluator::FExpressionObject & InObject)
```

Границы Ctags · строки 241–252

```
243 Если (Ar.IsLoading())
245   Вызывает InObject.Load(Ar)
247 Иначе
249   Вызывает InObject.Save(Ar)
251 Возвращает Ar
```

<a id="sym-213054"></a>

## UE::DMC::GetDDCHash

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DMCMeshGenerationSubsystem.cpp, строка 14 · function

```
uint32 UE::DMC::GetDDCHash(USkeletalMesh * InSkeletalMesh)
```

AST · строки 14–26

```
16 Объявляет — FSHAHash SHAHash;
17 Если (InSkeletalMesh)
19   Объявляет — const FString DDCKey = InSkeletalMesh->GetDerivedDataKey();
20   Объявляет — FSHA1 SHA1;
21   Вызывает SHA1.UpdateWithString(*DDCKey, DDCKey.Len())
22   Вызывает SHA1.Final()
23   Вызывает SHA1.GetHash(SHAHash.Hash)
25 Возвращает HashCombine(GetTypeHash(InSkeletalMesh), GetTypeHash(SHAHash))
```

<a id="sym-213055"></a>

## UDMCMeshGenerationManager::Shutdown

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DMCMeshGenerationSubsystem.cpp, строка 33 · function

```
void UDMCMeshGenerationManager::Shutdown()
```

Передаёт управление SubSkeletalMeshes.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает SubSkeletalMeshes.Reset()
```

<a id="sym-213056"></a>

## UDMCMeshGenerationManager::GetSubMeshes

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DMCMeshGenerationSubsystem.cpp, строка 38 · function

```
const FGroupSubMeshes & UDMCMeshGenerationManager::GetSubMeshes(USkeletalMesh * InSkeletalMesh,const FDynamicMesh3 * Mesh,const FName LayerName)
```

Границы Ctags · строки 38–60

```
40 Если (!InSkeletalMesh || !Mesh)
42   Объявляет — static FGroupSubMeshes Dummy;
43   Возвращает Dummy
46 Объявляет — FSubSkeletalMeshData& Data = SubSkeletalMeshes.FindOrAdd({InSkeletalMesh, LayerName});
48 Объявляет — const uint32 Hash = GetDDCHash(InSkeletalMesh);
49 Если (Data.Hash != Hash)
51   Записывает в Data.Hash значение Hash
52   Вызывает Data.GroupSubMeshes.Rebuild(InSkeletalMesh, Mesh, LayerName)
54 Иначе
59 Возвращает Data.GroupSubMeshes
```

<a id="sym-213057"></a>

## UDMCMeshGenerationSubsystem::Get

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DMCMeshGenerationSubsystem.cpp, строка 64 · function

```
UDMCMeshGenerationSubsystem * UDMCMeshGenerationSubsystem::Get()
```

AST · строки 64–71

```
66 Если (GEditor && !bIsShuttingDown)
68   Возвращает GEditor->GetEditorSubsystem<UDMCMeshGenerationSubsystem>()
70 Возвращает nullptr
```

<a id="sym-213058"></a>

## UDMCMeshGenerationSubsystem::Initialize

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DMCMeshGenerationSubsystem.cpp, строка 73 · function

```
void UDMCMeshGenerationSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 73–83

```
75 Записывает в bIsShuttingDown значение false
76 Записывает в GenerationManager значение NewObject<UDMCMeshGenerationManager>(this)
78 Если (GEditor)
80   Вызывает GEditor->OnEditorClose().AddUObject(this, &UDMCMeshGenerationSubsystem::OnShutdown)
82 Вызывает FCoreDelegates::OnEnginePreExit.AddUObject(this, &UDMCMeshGenerationSubsystem::OnShutdown)
```

<a id="sym-213059"></a>

## UDMCMeshGenerationSubsystem::Deinitialize

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DMCMeshGenerationSubsystem.cpp, строка 85 · function

```
void UDMCMeshGenerationSubsystem::Deinitialize()
```

AST · строки 85–99

```
87 Если (GEditor)
89   Вызывает GEditor->OnEditorClose().RemoveAll(this)
91 Вызывает FCoreDelegates::OnEnginePreExit.RemoveAll(this)
92 Записывает в bIsShuttingDown значение true
94 Если (GenerationManager)
96   Вызывает GenerationManager->Shutdown()
97   Записывает в GenerationManager значение nullptr
```

<a id="sym-213060"></a>

## UDMCMeshGenerationSubsystem::OnShutdown

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DMCMeshGenerationSubsystem.cpp, строка 101 · function

```
void UDMCMeshGenerationSubsystem::OnShutdown()
```

Выполняет присваивание bIsShuttingDown из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–104

```
103 Записывает в bIsShuttingDown значение true
```

<a id="sym-213061"></a>

## UDMCMeshGenerationManager::Shutdown

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DMCMeshGenerationSubsystem.h, строка 32 · prototype

```
UE_API void UDMCMeshGenerationManager::Shutdown()
```

[Разбор связанной реализации](symbols-0214.md#sym-213055)

Комментарий исходника

```
Clears all cached sub-mesh entries, releasing references to generated assets.
```

<a id="sym-213062"></a>

## UDMCMeshGenerationManager::GetSubMeshes

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DMCMeshGenerationSubsystem.h, строка 41 · prototype

```
UE_API const FGroupSubMeshes & UDMCMeshGenerationManager::GetSubMeshes(USkeletalMesh * InSkeletalMesh,const UE::Geometry::FDynamicMesh3 * Mesh,const FName LayerName)
```

Комментарий исходника

```
Returns the cached FGroupSubMeshes for InSkeletalMesh / LayerName, rebuilding the entry when the DDC hash indicates the source data has changed.
@param InSkeletalMesh  Source skeletal mesh.
@param Mesh            Current dynamic mesh representation used to detect changes and rebuild.
@param LayerName       Triangle label layer that encodes polygroup IDs.
@return Reference to the up-to-date cached FGroupSubMeshes.
```

<a id="sym-213063"></a>

## UDMCMeshGenerationSubsystem::Get

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DMCMeshGenerationSubsystem.h, строка 60 · prototype

```
UDMCMeshGenerationSubsystem * UDMCMeshGenerationSubsystem::Get()
```

[Разбор связанной реализации](symbols-0214.md#sym-213057)

Комментарий исходника

```
Returns the active UDMCMeshGenerationSubsystem instance, or nullptr if the engine is shutting down.
```

<a id="sym-213064"></a>

## UDMCMeshGenerationSubsystem::Initialize

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DMCMeshGenerationSubsystem.h, строка 66 · prototype

```
UE_API void UDMCMeshGenerationSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0214.md#sym-213058)

Комментарий исходника

```
Creates the UDMCMeshGenerationManager and binds the engine-exit and pre-exit shutdown callbacks.
@param Collection  Subsystem collection (passed to the parent implementation).
```

<a id="sym-213065"></a>

## UDMCMeshGenerationSubsystem::Deinitialize

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DMCMeshGenerationSubsystem.h, строка 69 · prototype

```
UE_API void UDMCMeshGenerationSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0214.md#sym-213059)

Комментарий исходника

```
Removes bound shutdown callbacks, calls Shutdown() on the manager, and nulls the @c GenerationManager pointer.
```

<a id="sym-213066"></a>

## UDMCMeshGenerationSubsystem::OnShutdown

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DMCMeshGenerationSubsystem.h, строка 77 · prototype

```
UE_API void UDMCMeshGenerationSubsystem::OnShutdown()
```

[Разбор связанной реализации](symbols-0214.md#sym-213060)

Комментарий исходника

```
Sets bIsShuttingDown to true so that subsequent Get() calls return nullptr.
```

<a id="sym-213067"></a>

## FDirectMeshControlCommands::FDirectMeshControlCommands

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DirectMeshControlCommands.cpp, строка 9 · function

```
FDirectMeshControlCommands::FDirectMeshControlCommands()
```

AST · строки 9–17

```
9 Инициализирует — : TCommands<FDirectMeshControlCommands>( "DirectMeshControlCommands", // Context name for fast lookup NSLOCTEXT("Contexts", "DirectMeshControlCommands", "Direct Mesh Control Extension"), // Localized context name for displaying NAME_None, // Parent FDirectMeshControlStyle::Get()->GetStyleSetName() // Icon Style Set )
16 Пустое тело функции.
```

<a id="sym-213068"></a>

## FDirectMeshControlCommands::RegisterCommands

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DirectMeshControlCommands.cpp, строка 19 · function

```
void FDirectMeshControlCommands::RegisterCommands()
```

AST · строки 19–24

```
21 Вызывает UI_COMMAND(BeginDirectMeshControlTools, "DMC", "Direct Mesh Control", EUserInterfaceActionType::ToggleButton, FInputChord())
23 Вызывает UI_COMMAND(BeginDirectMeshPolygroupTool, "Generate DMC", "Generate polygroups for surface selection", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-213069"></a>

## UDirectMeshControlComponent::SendRenderDynamicData_Concurrent

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DirectMeshControlComponent.cpp, строка 12 · function

```
void UDirectMeshControlComponent::SendRenderDynamicData_Concurrent()
```

AST · строки 12–82

```
14 Ветка препроцессора — #if WITH_STATE_STREAM_ACTOR
15   Завершает вызов без значения
18 Объявляет — USkeletalMesh* SkeletalMeshPtr = GetSkeletalMeshAsset();
20 Ветка препроцессора — #if WITH_EDITOR
21   Если (SkeletalMeshPtr && SkeletalMeshPtr->IsCompiling())
23     Завершает вызов без значения
30 Если (MeshObject && SkeletalMeshPtr && (bRecentlyRendered || VisibilityBasedAnimTickOption == EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones || GIsEditor || !MeshObject->bHasBeenUpdatedAtLeastOnce))
32   Объявляет — const int32 MinLodIndex = ComputeMinLOD();
33   Объявляет — const int32 MaxLODIndex = MeshObject->GetSkeletalMeshRenderData().LODRenderData.Num() - 1;
34   Объявляет — int32 UseLOD = FMath::Clamp(GetPredictedLODLevel(), MinLodIndex, MaxLODIndex);
37   Объявляет — FSkeletalMeshRenderData* SkelMeshRenderData = GetSkeletalMeshRenderData();
38   Если (SkelMeshRenderData && SkelMeshRenderData->LODRenderData.IsValidIndex(UseLOD))
40     Вызывает ActiveMorphTargets.Empty()
41     Вызывает MeshObject->Update( UseLOD, this, ActiveMorphTargets, MorphTargetWeights, EPreviousBoneTransformUpdateMode::None, GetExternalMorphWeights(UseLOD) )
50     Записывает в MeshObject->bHasBeenUpdatedAtLeastOnce значение true
53   Если (UMeshDeformerInstance* DeformerInstanceForLOD = GetMeshDeformerInstanceForLOD(UseLOD))
55     Ветка препроцессора — #if WITH_EDITORONLY_DATA
56       Перебор — for (TUniquePtr<FMeshDeformerGeometryReadbackRequest>& Request : GeometryReadbackRequests)
58         Вызывает DeformerInstanceForLOD->RequestReadbackDeformerGeometry(MoveTemp(Request))
62     Объявляет — UMeshDeformerInstance::FEnqueueWorkDesc Desc;
63     Записывает в Desc.Scene значение GetScene()
64     Записывает в Desc.OwnerName значение SkeletalMeshPtr ? SkeletalMeshPtr->GetFName() : GetFName()
65     Записывает в Desc.ExecutionGroup значение UMeshDeformerInstance::ExecutionGroup_BeginInitViews
68     Вызывает Desc.FallbackDelegate.BindLambda([MeshObjectPtr = MeshObject, UseLOD]() { FSkeletalMeshDeformerHelpers::ResetVertexFactoryBufferOverrides(MeshObjectPtr, UseLOD); })
72     Вызывает DeformerInstanceForLOD->EnqueueWork(Desc)
76 Вызывает UActorComponent::SendRenderDynamicData_Concurrent()
78 Ветка препроцессора — #if WITH_EDITORONLY_DATA
80   Вызывает GeometryReadbackRequests.Reset()
```

<a id="sym-213070"></a>

## UDirectMeshControlComponent::SendRenderDynamicData_Concurrent::__anon588a21090102

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DirectMeshControlComponent.cpp, строка 69 · function

```
UDirectMeshControlComponent::SendRenderDynamicData_Concurrent::__anon588a21090102()
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [MeshObjectPtr = MeshObject, UseLOD]
70 Вызывает FSkeletalMeshDeformerHelpers::ResetVertexFactoryBufferOverrides(MeshObjectPtr, UseLOD)
```

<a id="sym-213071"></a>

## FDirectMeshControlModule::StartupModule

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DirectMeshControlModule.cpp, строка 16 · function

```
void FDirectMeshControlModule::StartupModule()
```

AST · строки 16–22

```
18 Вызывает FDirectMeshControlStyle::Initialize()
19 Вызывает FDirectMeshControlCommands::Register()
21 Вызывает IModularFeatures::Get().RegisterModularFeature(GetModularFeatureName(), this)
```

<a id="sym-213072"></a>

## FDirectMeshControlModule::ShutdownModule

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DirectMeshControlModule.cpp, строка 24 · function

```
void FDirectMeshControlModule::ShutdownModule()
```

AST · строки 24–30

```
26 Вызывает IModularFeatures::Get().UnregisterModularFeature(GetModularFeatureName(), this)
28 Вызывает FDirectMeshControlCommands::Unregister()
29 Вызывает FDirectMeshControlStyle::Shutdown()
```

<a id="sym-213073"></a>

## FDirectMeshControlModule::GetExtensionName

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DirectMeshControlModule.cpp, строка 32 · function

```
FText FDirectMeshControlModule::GetExtensionName()
```

Возвращает результат LOCTEXT с аргументами "ExtensionName", "DMCTools". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает LOCTEXT("ExtensionName", "DMCTools")
```

<a id="sym-213074"></a>

## FDirectMeshControlModule::GetToolSectionName

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DirectMeshControlModule.cpp, строка 37 · function

```
FText FDirectMeshControlModule::GetToolSectionName()
```

Возвращает результат LOCTEXT с аргументами "SectionName", "DMC". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает LOCTEXT("SectionName", "DMC")
```

<a id="sym-213075"></a>

## FDirectMeshControlModule::GetExtensionExtendedInfo

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DirectMeshControlModule.cpp, строка 42 · function

```
bool FDirectMeshControlModule::GetExtensionExtendedInfo(FModelingModeExtensionExtendedInfo & InfoOut)
```

AST · строки 42–47

```
44 Записывает в InfoOut.ExtensionCommand значение FDirectMeshControlCommands::Get().BeginDirectMeshControlTools
46 Возвращает true
```

<a id="sym-213076"></a>

## FDirectMeshControlModule::GetExtensionTools

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DirectMeshControlModule.cpp, строка 49 · function

```
void FDirectMeshControlModule::GetExtensionTools(const FExtensionToolQueryInfo & InQueryInfo,TArray<FExtensionToolDescription> & OutTools)
```

AST · строки 49–58

```
52 Объявляет — FExtensionToolDescription DirectMeshPolygroupToolInfo;
53 Записывает в DirectMeshPolygroupToolInfo.ToolName значение LOCTEXT("DirectMeshPolygroupTool", "Direct Mesh Polygroup")
54 Записывает в DirectMeshPolygroupToolInfo.ToolCommand значение FDirectMeshControlCommands::Get().BeginDirectMeshPolygroupTool
55 Записывает в DirectMeshPolygroupToolInfo.ToolBuilder значение NewObject<UDirectMeshPolygroupToolBuilder>()
56 Вызывает OutTools.Add(DirectMeshPolygroupToolInfo)
```

<a id="sym-213077"></a>

## FDirectMeshControlStyle::Get

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DirectMeshControlStyle.cpp, строка 15 · function

```
TSharedPtr<class ISlateStyle> FDirectMeshControlStyle::Get()
```

AST · строки 15–18

```
17 Возвращает StyleSet
```

<a id="sym-213078"></a>

## FDirectMeshControlStyle::GetStyleSetName

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DirectMeshControlStyle.cpp, строка 20 · function

```
FName FDirectMeshControlStyle::GetStyleSetName()
```

AST · строки 20–24

```
22 Объявляет — static FName StyleName(TEXT("DirectMeshControlStyle"));
23 Возвращает StyleName
```

<a id="sym-213079"></a>

## FDirectMeshControlStyle::Initialize

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DirectMeshControlStyle.cpp, строка 28 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FDirectMeshControlStyle::Initialize()
```

AST · строки 28–53

```
31 Если (StyleSet.IsValid())
33   Завершает вызов без значения
36 Записывает в StyleSet значение MakeShareable(new FSlateStyleSet(GetStyleSetName()))
37 Вызывает StyleSet->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
38 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
40 Объявляет — static const FVector2D IconSize20x20(20.0f, 20.0f);
43 Вызывает StyleSet->SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Experimental/Animation/DirectMeshControl/Resources"))
44 Вызывает StyleSet->Set("DirectMeshControlCommands.BeginDirectMeshControlTools", new IMAGE_BRUSH_SVG("DirectMeshControl_20", IconSize20x20))
48 Вызывает StyleSet->SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Editor/ModelingToolsEditorMode/Content"))
49 Вызывает StyleSet->Set("DirectMeshControlCommands.BeginDirectMeshPolygroupTool", new IMAGE_BRUSH("Icons/PolyGroups_40x", IconSize20x20))
52 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-213080"></a>

## FDirectMeshControlStyle::Shutdown

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DirectMeshControlStyle.cpp, строка 57 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void FDirectMeshControlStyle::Shutdown()
```

AST · строки 57–65

```
59 Если (StyleSet.IsValid())
61   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
62   Вызывает ensure(StyleSet.IsUnique())
63   Вызывает StyleSet.Reset()
```

<a id="sym-213081"></a>

## UE::DMC::GetSubToSourceAttrName

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DirectMeshControlUtilities.cpp, строка 30 · function

```
const FName & UE::DMC::GetSubToSourceAttrName()
```

Границы Ctags · строки 30–34

```
32 Объявляет — static FName VtxMappingAttrName(TEXT("SubToSource"));
33 Возвращает VtxMappingAttrName
```

<a id="sym-213082"></a>

## UE::DMC::GetColorVarName

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DirectMeshControlUtilities.cpp, строка 36 · function

```
const FName & UE::DMC::GetColorVarName()
```

Границы Ctags · строки 36–40

```
38 Объявляет — static FName VtxColorAttrName(TEXT("OverlayColor"));
39 Возвращает VtxColorAttrName
```

<a id="sym-213083"></a>

## UE::DMC::GetMaterial

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DirectMeshControlUtilities.cpp, строка 42 · function

```
UMaterial * UE::DMC::GetMaterial()
```

AST · строки 42–52

```
44 Объявляет — static TWeakObjectPtr<UMaterial> Material = nullptr;
45 Если (!Material.IsValid())
47   Объявляет — static FString MaterialPath(TEXT("/DirectMeshControl/Materials/M_DirectMeshControl"));
48   Записывает в Material значение LoadObject<UMaterial>(nullptr, MaterialPath)
49   Вызывает ensure(Material.IsValid())
51 Возвращает Material.Get()
```

<a id="sym-213084"></a>

## UE::DMC::GetSkeleton

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DirectMeshControlUtilities.cpp, строка 54 · function

```
USkeleton * UE::DMC::GetSkeleton()
```

AST · строки 54–72

```
56 Объявляет — static TWeakObjectPtr<USkeleton> WeakSkeleton = nullptr;
57 Если (!WeakSkeleton.IsValid())
59   Объявляет — UDMCMeshGenerationSubsystem* Subsystem = UDMCMeshGenerationSubsystem::Get();
60   Если (ensure(Subsystem))
62     Записывает в WeakSkeleton значение NewObject<USkeleton>(Subsystem)
64     Объявляет — const TCHAR* RootBoneName = TEXT("Root");
65     Объявляет — FTransform RootTransform(FTransform::Identity);
66     Объявляет — FReferenceSkeletonModifier Modifier(WeakSkeleton.Get());
67     Вызывает Modifier.Add(FMeshBoneInfo(RootBoneName, RootBoneName, INDEX_NONE), RootTransform)
71 Возвращает WeakSkeleton.Get()
```

<a id="sym-213085"></a>

## UE::DMC::GetDeformer

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DirectMeshControlUtilities.cpp, строка 74 · function

```
UOptimusDeformer * UE::DMC::GetDeformer()
```

AST · строки 74–84

```
76 Объявляет — static TWeakObjectPtr<UOptimusDeformer> Deformer = nullptr;
77 Если (!Deformer.IsValid())
79   Объявляет — static FString DeformerPath(TEXT("/DirectMeshControl/Deformers/DG_DirectMeshControl"));
80   Записывает в Deformer значение LoadObject<UOptimusDeformer>(nullptr, DeformerPath)
81   Вызывает ensure(Deformer.IsValid())
83 Возвращает Deformer.Get()
```

<a id="sym-213086"></a>

## UE::DMC::GetSubMeshes

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DirectMeshControlUtilities.cpp, строка 86 · function

```
const FGroupSubMeshes & UE::DMC::GetSubMeshes(USkeletalMesh * InSkeletalMesh,const Geometry::FDynamicMesh3 * Mesh,const FName LayerName)
```

Границы Ctags · строки 86–101

```
88 Объявляет — static const FGroupSubMeshes Dummy;
89 Если (!InSkeletalMesh || !Mesh)
91   Возвращает Dummy
94 Объявляет — UDMCMeshGenerationSubsystem* Subsystem = UDMCMeshGenerationSubsystem::Get();
95 Если (!ensure(Subsystem))
97   Возвращает Dummy
100 Возвращает Subsystem->GenerationManager ? Subsystem->GenerationManager->GetSubMeshes(InSkeletalMesh, Mesh, LayerName) : Dummy
```

<a id="sym-213087"></a>

## FGroupSubMeshes::Rebuild

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DirectMeshControlUtilities.cpp, строка 108 · function

```
void FGroupSubMeshes::Rebuild(USkeletalMesh * InSkeletalMesh,const FDynamicMesh3 * Mesh,const FName LayerName)
```

AST · строки 108–269

```
110 Вызывает Reset()
112 Объявляет — UDMCMeshGenerationSubsystem* Subsystem = UDMCMeshGenerationSubsystem::Get();
113 Если (!ensure(Subsystem))
115   Завершает вызов без значения
118 Объявляет — const FDynamicMeshTriangleLabelAttribute* SelectionLayer = FindTriangleLabelLayerByName(*Mesh, LayerName);
119 Если (!ensure(SelectionLayer))
121   Завершает вызов без значения
124 Объявляет — const FTriangleReadOnlyLabelAdapter Adapter(Mesh, SelectionLayer);
126 Объявляет — TMap<int32, TArray<int32>> PolyGroupToTri;
127 Цикл — for (int32 TriIndex = 0; TriIndex < Mesh->TriangleCount(); TriIndex++)
129   Объявляет — const int32 GroupID = Adapter.GetGroup(TriIndex);
130   Вызывает PolyGroupToTri.FindOrAdd(GroupID).Add(TriIndex)
133 Если (PolyGroupToTri.IsEmpty())
135   Завершает вызов без значения
138 Объявляет — FSkeletalMeshModel* SkeletalMeshModel = InSkeletalMesh->GetImportedModel();
139 Если (!SkeletalMeshModel || SkeletalMeshModel->LODModels.IsEmpty())
141   Завершает вызов без значения
144 Объявляет — USkeleton* Skeleton = GetSkeleton();
145 Объявляет — UMaterial* Material = GetMaterial();
146 Если (!Skeleton || !Material)
148   Завершает вызов без значения
151 Объявляет — const TArray<uint32>& RenderToImportedMap = SkeletalMeshModel->LODModels[0].GetRawPointIndices();
152 Объявляет — const TArray<FSkeletalMaterial> Materials({Material});
153 Объявляет — const TArray<FName> AttributesToEnableForRender({GetSubToSourceAttrName()});
155 Объявляет — FStaticToSkeletalMeshConverter::FInitializationParams Parameters;
156 Записывает в Parameters.Materials значение Materials
157 Записывает в Parameters.bRecomputeNormals значение false
158 Записывает в Parameters.bRecomputeTangents значение false
159 Записывает в Parameters.bCacheOptimize значение true
160 Записывает в Parameters.VertexAttributesForRender значение AttributesToEnableForRender
163 Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogSkeletalMesh, ELogVerbosity::Warning)
165 Перебор — for (const auto& [GroudID, Triangles]: PolyGroupToTri)
167   Объявляет — FMeshDescription MeshDescription;
169   Объявляет — FDynamicSubmesh3 SubMesh(Mesh, Triangles);
170   Если (FDynamicMeshAttributeSet* SubAttributes = SubMesh.GetSubmesh().Attributes())
172     Вызывает SubAttributes->DisableMaterialID()
173     Вызывает SubAttributes->DisableBones()
177   Объявляет — FSkeletalMeshAttributes Attributes(MeshDescription);
178   Вызывает Attributes.Register()
179   Объявляет — FConversionToMeshDescriptionOptions ConverterOptions;
180   Записывает в ConverterOptions.bSetPolyGroups значение false
181   Записывает в ConverterOptions.MaxValidMaterialID значение 0
182   Объявляет — FDynamicMeshToMeshDescription Converter(ConverterOptions);
183   Вызывает Converter.Convert(&SubMesh.GetSubmesh(), MeshDescription)
186   Вызывает Attributes.Bones().Reset()
187   Объявляет — const FBoneID BoneID = Attributes.CreateBone();
188   Вызывает Attributes.GetBoneNames().Set(BoneID, TEXT("Root"))
189   Вызывает Attributes.GetBoneParentIndices().Set(BoneID, INDEX_NONE)
190   Вызывает Attributes.GetBonePoses().Set(BoneID, FTransform::Identity)
192   Объявляет — constexpr int32 RootBoneIndex = 0;
193   Объявляет — FSkinWeightsVertexAttributesRef SkinWeights = Attributes.GetVertexSkinWeights();
194   Объявляет — UE::AnimationCore::FBoneWeight RootInfluence(RootBoneIndex, 1.0f);
195   Объявляет — UE::AnimationCore::FBoneWeights RootBinding = UE::AnimationCore::FBoneWeights::Create({ RootInfluence });
196   Перебор — for (const FVertexID VertexID : MeshDescription.Vertices().GetElementIDs())
198     Вызывает SkinWeights.Set(VertexID, RootBinding)
202   Вызывает MeshDescription.VertexAttributes().RegisterAttribute<float>(GetSubToSourceAttrName(), 1, 0.5f, EMeshAttributeFlags::None)
203   Объявляет — TVertexAttributesRef<float> VtxMappingAttr = MeshDescription.VertexAttributes().GetAttributesRef<float>(GetSubToSourceAttrName());
205   Перебор — for (const FVertexID VertexID : MeshDescription.Vertices().GetElementIDs())
207     Объявляет — const int32 BaseIndex = SubMesh.MapVertexToBaseMesh(VertexID);
208     Объявляет — const int32 RenderIndex = RenderToImportedMap.Find(BaseIndex);
209     Если (ensure(RenderToImportedMap.IsValidIndex(RenderIndex)))
211       Вызывает VtxMappingAttr.Set(VertexID, static_cast<float>(RenderIndex) + 0.5f)
216   Объявляет — const FVector4f Color(LinearColors::SelectFColor(GroudID));
217   Объявляет — TVertexInstanceAttributesRef<FVector4f> VertexColor = Attributes.GetVertexInstanceColors();
218   Цикл — for (int32 ColorIndex = 0; ColorIndex < VertexColor.GetNumElements(); ColorIndex++)
220     Вызывает VertexColor.Set(ColorIndex, Color)
224   Объявляет — const FString Name = FString::Printf(TEXT("%s_%s_%d"), *InSkeletalMesh->GetName(), *LayerName.ToString(), GroudID);
225   Объявляет — const bool bFound = StaticFindObjectFastInternal(USkeletalMesh::StaticClass(), Subsystem->GenerationManager, *Name) != nullptr;
226   Объявляет — const FName UniqueName = bFound ? MakeUniqueObjectName(Subsystem->GenerationManager, USkeletalMesh::StaticClass(), *Name) : *Name;
228   Объявляет — USkeletalMesh* SubSkeletalMesh = NewObject<USkeletalMesh>(Subsystem->GenerationManager, UniqueName, RF_NoFlags);
231   Объявляет — constexpr bool bNoPostEditChange = false, bNoReregister = false;
232   Объявляет — FScopedSkeletalMeshPostEditChange Dummy(SubSkeletalMesh, bNoPostEditChange, bNoReregister);
234   Объявляет — TArray<const FMeshDescription*> MeshDescriptions({&MeshDescription});
235   Вызывает FStaticToSkeletalMeshConverter::InitializeSkeletalMeshFromMeshDescriptions( SubSkeletalMesh, MeshDescriptions, Skeleton->GetReferenceSkeleton(), Parameters)
241   Вызывает SubSkeletalMesh->SetSkeleton(Skeleton)
243   Объявляет — const int32 Index = SubSkeletalMeshes.Add(SubSkeletalMesh);
244   Вызывает GroupIdToSubMesh.Emplace(GroudID, Index)
248 Если (!SubSkeletalMeshes.IsEmpty())
250   Объявляет — TArray<USkinnedAsset*> MeshesToFinalize;
251   Вызывает MeshesToFinalize.Reserve(SubSkeletalMeshes.Num())
252   Перебор — for (const TObjectPtr<USkeletalMesh>& SkeletalMeshPtr: SubSkeletalMeshes)
254     Объявляет — USkeletalMesh* SkeletalMesh = SkeletalMeshPtr.Get();
255     Если (ensure(SkeletalMesh))
257       Вызывает SkeletalMesh->Build()
258       Вызывает MeshesToFinalize.Add(SkeletalMesh)
262   Если (!MeshesToFinalize.IsEmpty())
264     Объявляет — FScopedSlowTask SlowTask(0.f, NSLOCTEXT("DirectMeshControl", "DirectMeshControl_Rebuild", "Finalizing Direct Mesh Controls..."));
265     Вызывает SlowTask.MakeDialog()
266     Вызывает FSkinnedAssetCompilingManager::Get().FinishCompilation(MeshesToFinalize)
```

<a id="sym-213088"></a>

## FGroupSubMeshes::Reset

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DirectMeshControlUtilities.cpp, строка 271 · function

```
void FGroupSubMeshes::Reset()
```

AST · строки 271–284

```
273 Перебор — for (TObjectPtr<USkeletalMesh>& WeakSubMesh: SubSkeletalMeshes)
275   Если (WeakSubMesh.Get())
277     Вызывает WeakSubMesh->Rename(nullptr, GetTransientPackage(), REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
278     Вызывает WeakSubMesh->MarkAsGarbage()
279     Записывает в WeakSubMesh значение nullptr
282 Вызывает SubSkeletalMeshes.Reset()
283 Вызывает GroupIdToSubMesh.Reset()
```

<a id="sym-213089"></a>

## FGroupSubMeshes::GetSubSkeletalMeshes

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DirectMeshControlUtilities.cpp, строка 286 · function

```
const TArray<TObjectPtr<USkeletalMesh>> & FGroupSubMeshes::GetSubSkeletalMeshes() const
```

Границы Ctags · строки 286–289

```
288 Возвращает SubSkeletalMeshes
```

<a id="sym-213090"></a>

## FGroupSubMeshes::GetGroupIdToSubMesh

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/DirectMeshControlUtilities.cpp, строка 291 · function

```
const TMap<int32,int32> & FGroupSubMeshes::GetGroupIdToSubMesh() const
```

Границы Ctags · строки 291–294

```
293 Возвращает GroupIdToSubMesh
```

<a id="sym-213091"></a>

## UOptimusDirectMeshControlComponentSource::GetDisplayName

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/OptimusDirectMeshControlComponentSource.cpp, строка 21 · function

```
FText UOptimusDirectMeshControlComponentSource::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DirectMeshControlComponent", "Direct Mesh Control Component". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает LOCTEXT("DirectMeshControlComponent", "Direct Mesh Control Component")
```

<a id="sym-213092"></a>

## UOptimusDirectMeshControlComponentSource::GetBindingName

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/OptimusDirectMeshControlComponentSource.cpp, строка 26 · function

```
FName UOptimusDirectMeshControlComponentSource::GetBindingName() const
```

Возвращает результат FName с аргументами "DirectMeshControl". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает FName("DirectMeshControl")
```

<a id="sym-213093"></a>

## UOptimusDirectMeshControlComponentSource::GetComponentClass

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/OptimusDirectMeshControlComponentSource.cpp, строка 31 · function

```
TSubclassOf<UActorComponent> UOptimusDirectMeshControlComponentSource::GetComponentClass() const
```

Возвращает результат UDirectMeshControlComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает UDirectMeshControlComponent::StaticClass()
```

<a id="sym-213094"></a>

## UOptimusDirectMeshControlComponentSource::GetExecutionDomains

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/OptimusDirectMeshControlComponentSource.cpp, строка 37 · function

```
TArray<FName> UOptimusDirectMeshControlComponentSource::GetExecutionDomains() const
```

AST · строки 37–40

```
39 Возвращает {Domains::Vertex, Domains::Triangle}
```

<a id="sym-213095"></a>

## UOptimusDirectMeshControlComponentSource::GetLodIndex

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/OptimusDirectMeshControlComponentSource.cpp, строка 42 · function

```
int32 UOptimusDirectMeshControlComponentSource::GetLodIndex(const UActorComponent * InComponent) const
```

AST · строки 42–46

```
44 Объявляет — const UDirectMeshControlComponent* DMCComponent = Cast<UDirectMeshControlComponent>(InComponent);
45 Возвращает DMCComponent ? DMCComponent->GetPredictedLODLevel() : 0
```

<a id="sym-213096"></a>

## UOptimusDirectMeshControlComponentSource::GetDefaultNumInvocations

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/OptimusDirectMeshControlComponentSource.cpp, строка 48 · function

```
uint32 UOptimusDirectMeshControlComponentSource::GetDefaultNumInvocations(const UActorComponent * InComponent,int32 InLod) const
```

AST · строки 48–67

```
50 Объявляет — const UDirectMeshControlComponent* DMCComponent = Cast<UDirectMeshControlComponent>(InComponent);
51 Если (!DMCComponent)
53   Возвращает 0
56 Объявляет — const FSkeletalMeshObject* SkeletalMeshObject = DMCComponent->MeshObject;
57 Если (!SkeletalMeshObject)
59   Возвращает 0
62 Объявляет — FSkeletalMeshRenderData const& SkeletalMeshRenderData = SkeletalMeshObject->GetSkeletalMeshRenderData();
63 Объявляет — FSkeletalMeshLODRenderData const* LodRenderData = SkeletalMeshRenderData.LODRenderData.IsValidIndex(InLod) ? &SkeletalMeshRenderData.LODRenderData[InLod] : nullptr;
66 Возвращает LodRenderData ? LodRenderData->RenderSections.Num() : 0
```

<a id="sym-213097"></a>

## UOptimusDirectMeshControlComponentSource::GetComponentElementCountsForExecutionDomain

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/OptimusDirectMeshControlComponentSource.cpp, строка 69 · function

```
bool UOptimusDirectMeshControlComponentSource::GetComponentElementCountsForExecutionDomain(FName InDomainName,const UActorComponent * InComponent,int32 InLodIndex,TArray<int32> & OutInvocationElementCounts) const
```

AST · строки 69–117

```
76 Объявляет — const UDirectMeshControlComponent* DMCComponent = Cast<UDirectMeshControlComponent>(InComponent);
77 Если (!DMCComponent)
79   Возвращает false
82 Объявляет — const FSkeletalMeshObject* SkeletalMeshObject = DMCComponent->MeshObject;
83 Если (!SkeletalMeshObject)
85   Возвращает false
88 Объявляет — FSkeletalMeshRenderData const& SkeletalMeshRenderData = SkeletalMeshObject->GetSkeletalMeshRenderData();
89 Объявляет — FSkeletalMeshLODRenderData const* LodRenderData = SkeletalMeshRenderData.LODRenderData.IsValidIndex(InLodIndex) ? &SkeletalMeshRenderData.LODRenderData[InLodIndex] : nullptr;
92 Если (!LodRenderData)
94   Возвращает false
97 Вызывает OutInvocationElementCounts.Reset()
99 Если (InDomainName == Domains::Triangle || InDomainName == Domains::Vertex)
101   Объявляет — const int32 NumInvocations = LodRenderData->RenderSections.Num();
103   Вызывает OutInvocationElementCounts.Reset()
104   Вызывает OutInvocationElementCounts.Reserve(NumInvocations)
105   Цикл — for (int32 InvocationIndex = 0; InvocationIndex < NumInvocations; ++InvocationIndex)
107     Объявляет — FSkelMeshRenderSection const& RenderSection = LodRenderData->RenderSections[InvocationIndex];
108     Объявляет — const int32 NumThreads = InDomainName == Domains::Vertex ? RenderSection.NumVertices : RenderSection.NumTriangles;
109     Вызывает OutInvocationElementCounts.Add(NumThreads)
112   Возвращает true
116 Возвращает false
```

<a id="sym-213098"></a>

## UOptimusDirectMeshControlComponentSource::GetDisplayName

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/OptimusDirectMeshControlComponentSource.h, строка 23 · prototype

```
FText UOptimusDirectMeshControlComponentSource::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213091)

Комментарий исходника

```
UOptimusComponentSource implementations
```

<a id="sym-213099"></a>

## UOptimusDirectMeshControlComponentSource::GetBindingName

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/OptimusDirectMeshControlComponentSource.h, строка 24 · prototype

```
FName UOptimusDirectMeshControlComponentSource::GetBindingName() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213092)

<a id="sym-213100"></a>

## UOptimusDirectMeshControlComponentSource::GetComponentClass

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/OptimusDirectMeshControlComponentSource.h, строка 25 · prototype

```
TSubclassOf<UActorComponent> UOptimusDirectMeshControlComponentSource::GetComponentClass() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213093)

<a id="sym-213101"></a>

## UOptimusDirectMeshControlComponentSource::GetExecutionDomains

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/OptimusDirectMeshControlComponentSource.h, строка 26 · prototype

```
TArray<FName> UOptimusDirectMeshControlComponentSource::GetExecutionDomains() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213094)

<a id="sym-213102"></a>

## UOptimusDirectMeshControlComponentSource::GetLodIndex

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/OptimusDirectMeshControlComponentSource.h, строка 27 · prototype

```
int32 UOptimusDirectMeshControlComponentSource::GetLodIndex(const UActorComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213095)

<a id="sym-213103"></a>

## UOptimusDirectMeshControlComponentSource::GetDefaultNumInvocations

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/OptimusDirectMeshControlComponentSource.h, строка 28 · prototype

```
uint32 UOptimusDirectMeshControlComponentSource::GetDefaultNumInvocations(const UActorComponent * InComponent,int32 InLod) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213096)

<a id="sym-213104"></a>

## UOptimusDirectMeshControlComponentSource::GetComponentElementCountsForExecutionDomain

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/OptimusDirectMeshControlComponentSource.h, строка 29 · prototype

```
bool UOptimusDirectMeshControlComponentSource::GetComponentElementCountsForExecutionDomain(FName InDomainName,const UActorComponent * InComponent,int32 InLodIndex,TArray<int32> & OutInvocationElementCounts) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213097)

<a id="sym-213105"></a>

## UDirectMeshPolygroupToolBuilder::CreateNewTool

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 48 · function

```
USingleTargetWithSelectionTool * UDirectMeshPolygroupToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 48–51

```
50 Возвращает NewObject<UDirectMeshPolygroupTool>(SceneState.ToolManager)
```

<a id="sym-213106"></a>

## UDirectMeshPolygroupToolBuilder::CanBuildTool

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 53 · function

```
bool UDirectMeshPolygroupToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 53–58

```
55 Возвращает USingleTargetWithSelectionToolBuilder::CanBuildTool(SceneState) && SceneState.TargetManager->CountSelectedAndTargetableWithPredicate(SceneState, GetTargetRequirements(), [](UActorComponent& Component) { return !ToolBuilderUtil::IsVolume(Component); }) >= 1
```

<a id="sym-213107"></a>

## UDirectMeshPolygroupToolBuilder::CanBuildTool::__anonff5cd4e40102

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 57 · function

```
UDirectMeshPolygroupToolBuilder::CanBuildTool::__anonff5cd4e40102(UActorComponent& Component)
```

Лямбда AST · строки 57–57

```
57 Захват лямбды — []
57 Возвращает !ToolBuilderUtil::IsVolume(Component)
```

<a id="sym-213108"></a>

## FDirectMeshPolygroupsGenerator::FDirectMeshPolygroupsGenerator

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 77 · function

```
FDirectMeshPolygroupsGenerator::FDirectMeshPolygroupsGenerator()
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-213109"></a>

## FDirectMeshPolygroupsGenerator::FDirectMeshPolygroupsGenerator

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 78 · function

```
FDirectMeshPolygroupsGenerator::FDirectMeshPolygroupsGenerator(FDynamicMesh3 * MeshIn)
```

AST · строки 78–79

```
79 Инициализирует — : FPolygroupsGenerator(MeshIn)
79 Пустое тело функции.
```

<a id="sym-213110"></a>

## FDirectMeshPolygroupsGenerator::FindPolygroupsFromSkinWeights

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 84 · function

```
bool FDirectMeshPolygroupsGenerator::FindPolygroupsFromSkinWeights(const FPolygroupsFromSkinWeightsParams & InParams)
```

AST · строки 84–241

```
86 Объявляет — using namespace UE::AnimationCore;
88 Вызывает FoundPolygroups.Reset()
90 Если (!Mesh->HasAttributes())
92   Возвращает false
95 Объявляет — const FDynamicMeshVertexSkinWeightsAttribute* SkinWeights = Mesh->Attributes()->GetSkinWeightsAttribute("Default");
96 Если (!SkinWeights)
98   Возвращает false
102 Объявляет — TArray<TArray<int>> FoundQuads;
103 Если (InParams.bTryUsingQuads)
106   Объявляет — TGuardValue<bool> CopyGuard(bCopyToMesh, false);
107   Если (FindSourceMeshPolygonPolygroups( InParams.bRespectUVSeams, InParams.bRespectNormalSeams, InParams.QuadAdjacencyWeight, InParams.QuadMetricClamp, InParams.MaxSearchRounds))
114     Вызывает ::Swap(FoundPolygroups, FoundQuads)
118 Объявляет — static constexpr float Third = 1.f / 3.f;
119 Объявляет — static constexpr FBoneWeightsSettings BlendSettings;
121 Объявляет — TArray<FBoneWeights> TriangleWeights;
122 Вызывает TriangleWeights.Reserve(Mesh->TriangleCount())
125 Объявляет — const int32 NumTriangles = Mesh->TriangleCount();
126 Цикл — for (int32 Index = 0; Index < NumTriangles; Index++)
128   Объявляет — const FIndex3i& Tri = Mesh->GetTriangleRef(Index);
130   Объявляет — FBoneWeights Weights0, Weights1, Weights2;
131   Вызывает SkinWeights->GetValue(Tri[0], Weights0)
132   Вызывает SkinWeights->GetValue(Tri[1], Weights1)
133   Вызывает SkinWeights->GetValue(Tri[2], Weights2)
135   Вызывает TriangleWeights.Add( FBoneWeights::Blend(Weights0, Weights1, Weights2, Third, Third, Third, BlendSettings) )
138 Объявляет — TMap<FBoneIndexType, TArray<int32>> TrianglesPerBone;
140 Объявляет — TArray<FBoneIndexType> TriangleBone;
141 Вызывает TriangleBone.Init(0, NumTriangles)
143 Объявляет — auto MoveToParentIndexIfRemoved = [&TriangleBone, &InParams](int32 TriIndex) { FBoneIndexType& BoneIndex = TriangleBone[TriIndex]; if (BoneIndex != 0) { while (InParams.BonesToRemove.Contains(BoneIndex) && BoneIndex > 0) { if (ensure(InParams.Parents.IsValidIndex(BoneIndex))) { BoneIndex = FMath::Max(0, InParams.Parents[BoneIndex]); } else { BoneIndex = 0; } } } };
162 Если (FoundQuads.IsEmpty())
165   Цикл — for (int32 TriIndex = 0; TriIndex < NumTriangles; TriIndex++)
167     Объявляет — const FBoneWeights& Weights = TriangleWeights[TriIndex];
168     Если (Weights.Num() > 0)
170       Записывает в TriangleBone[TriIndex] значение Weights[0].GetBoneIndex()
171       Вызывает MoveToParentIndexIfRemoved(TriIndex)
175 Иначе
178   Перебор — for (const TArray<int>& QuadTris: FoundQuads)
180     Если (QuadTris.Num() == 2)
182       Объявляет — const int32 TriIndex0 = QuadTris[0], TriIndex1 = QuadTris[1];
183       Объявляет — const FBoneWeights& Weights0 = TriangleWeights[TriIndex0];
184       Объявляет — const FBoneWeights& Weights1 = TriangleWeights[TriIndex1];
186       Объявляет — const FBoneWeights& QuadWeights = FBoneWeights::Blend(Weights0, Weights1, 0.5f, BlendSettings);
188       Если (QuadWeights.Num() > 0)
190         Объявляет — const FBoneWeight BoneWeight = QuadWeights[0];
191         Записывает в TriangleBone[TriIndex0] значение BoneWeight.GetBoneIndex()
192         Вызывает MoveToParentIndexIfRemoved(TriIndex0)
193         Записывает в TriangleBone[TriIndex1] значение BoneWeight.GetBoneIndex()
194         Вызывает MoveToParentIndexIfRemoved(TriIndex1)
197     Иначе
199       Перебор — for (const int32 TriIndex: QuadTris)
201         Объявляет — const FBoneWeights& Weights = TriangleWeights[TriIndex];
202         Если (Weights.Num() > 0)
204           Записывает в TriangleBone[TriIndex] значение Weights[0].GetBoneIndex()
205           Вызывает MoveToParentIndexIfRemoved(TriIndex)
212 Цикл — for (int32 TriIndex = 0; TriIndex < NumTriangles; TriIndex++)
214   Объявляет — TArray<int32>& BoneTriangles = TrianglesPerBone.FindOrAdd(TriangleBone[TriIndex]);
215   Вызывает BoneTriangles.Add(TriIndex)
218 Перебор — for (const auto&[BoneIndex, Triangles]: TrianglesPerBone)
220   Вызывает FoundPolygroups.Add(Triangles)
223 Если (bApplyPostProcessing)
228 Если (bCopyToMesh)
230   Вызывает Mesh->EnableTriangleGroups(0)
231   Перебор — for (const auto&[BoneIndex, Triangles]: TrianglesPerBone)
233     Перебор — for (const int32 TriID: Triangles)
235       Вызывает Mesh->SetTriangleGroup(TriID, BoneIndex)
240 Возвращает !FoundPolygroups.IsEmpty()
```

<a id="sym-213111"></a>

## FDirectMeshPolygroupsGenerator::FindPolygroupsFromSkinWeights::__anonff5cd4e40202

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 144 · function

```
FDirectMeshPolygroupsGenerator::FindPolygroupsFromSkinWeights::__anonff5cd4e40202(int32 TriIndex)
```

Лямбда AST · строки 144–160

```
143 Захват лямбды — [&TriangleBone, &InParams]
145 Объявляет — FBoneIndexType& BoneIndex = TriangleBone[TriIndex];
146 Если (BoneIndex != 0)
148   Цикл с условием — while (InParams.BonesToRemove.Contains(BoneIndex) && BoneIndex > 0)
150     Если (ensure(InParams.Parents.IsValidIndex(BoneIndex)))
152       Записывает в BoneIndex значение FMath::Max(0, InParams.Parents[BoneIndex])
154     Иначе
156       Записывает в BoneIndex значение 0
```

<a id="sym-213112"></a>

## FDirectMeshPolygroupOp::CalculateResult

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 260 · function

```
void FDirectMeshPolygroupOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 260–284

```
262 Если ((Progress && Progress->Cancelled()) || OriginalMesh.IsValid() == false)
264   Завершает вызов без значения
267 Вызывает OriginalMesh->AccessSharedObject([&](const FDynamicMesh3& ReadMesh) { ResultMesh->Copy(ReadMesh, true, true, true, true); })
272 Если (Progress && Progress->Cancelled())
274   Завершает вызов без значения
277 Записывает в Generator значение FDirectMeshPolygroupsGenerator(ResultMesh.Get())
278 Записывает в Generator.MinGroupSize значение MinGroupSize
279 Записывает в Generator.InitialGroupID значение InitialGroupID
281 Вызывает Generator.FindPolygroupsFromSkinWeights(Params)
283 Вызывает Generator.FindPolygroupEdges()
```

<a id="sym-213113"></a>

## FDirectMeshPolygroupOp::CalculateResult::__anonff5cd4e40302

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 268 · function

```
FDirectMeshPolygroupOp::CalculateResult::__anonff5cd4e40302(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 268–270

```
267 Захват лямбды — [&]
269 Вызывает ResultMesh->Copy(ReadMesh, true, true, true, true)
```

<a id="sym-213114"></a>

## FDirectMeshPolygroupOp::SetTransform

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 286 · function

```
void FDirectMeshPolygroupOp::SetTransform(const FTransformSRT3d & Transform)
```

Выполняет присваивание ResultTransform из Transform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 286–289

```
288 Записывает в ResultTransform значение Transform
```

<a id="sym-213115"></a>

## UE::Geometry::GetTriangleLabelAttribute

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 297 · function

```
FDynamicMeshTriangleLabelAttribute * UE::Geometry::GetTriangleLabelAttribute(FDynamicMesh3 & InMesh,const FName LayerName)
```

AST · строки 297–310

```
299 Вызывает checkSlow(InMesh.HasAttributes())
301 Объявляет — FDynamicMeshAttributeSet* Attributes = InMesh.Attributes();
302 Объявляет — FDynamicMeshTriangleLabelAttribute* Attr = Attributes->FindTriangleLabelAttribute(LayerName);
303 Если (!Attr)
305   Записывает в Attr значение new FDynamicMeshTriangleLabelAttribute(&InMesh)
306   Вызывает Attributes->AttachTriangleLabelAttribute(LayerName, Attr)
309 Возвращает Attr
```

<a id="sym-213116"></a>

## UDirectMeshPolygroupOperatorFactory::MakeNewOperator

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 314 · function

```
TUniquePtr<FDynamicMeshOperator> UDirectMeshPolygroupOperatorFactory::MakeNewOperator()
```

AST · строки 314–327

```
317 Вызывает check(DirectMeshPolygroupTool)
320 Объявляет — TUniquePtr<FDirectMeshPolygroupOp> MeshOp = MakeUnique<FDirectMeshPolygroupOp>();
323 Вызывает DirectMeshPolygroupTool->UpdateOpParameters(*MeshOp)
326 Возвращает MeshOp
```

<a id="sym-213117"></a>

## UDirectMeshPolygroupTool::UDirectMeshPolygroupTool

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 332 · function

```
UDirectMeshPolygroupTool::UDirectMeshPolygroupTool()
```

AST · строки 332–333

```
333 Пустое тело функции.
```

<a id="sym-213118"></a>

## UDirectMeshPolygroupTool::CanAccept

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 335 · function

```
bool UDirectMeshPolygroupTool::CanAccept() const
```

AST · строки 335–338

```
337 Возвращает Super::CanAccept() && (PreviewCompute == nullptr || PreviewCompute->HaveValidResult())
```

<a id="sym-213119"></a>

## UDirectMeshPolygroupTool::Setup

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 340 · function

```
void UDirectMeshPolygroupTool::Setup()
```

AST · строки 340–475

```
342 Вызывает UInteractiveTool::Setup()
343 Вызывает SetToolDisplayName(LOCTEXT("DirectMeshPolygroupToolName", "Generate PolyGroups"))
345 Объявляет — FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Target);
347 Записывает в OriginalDynamicMesh значение MakeShared<FDynamicMesh3, ESPMode::ThreadSafe>(UE::ToolTarget::GetDynamicMeshCopy(Target))
350 Записывает в SelectionTriangleROI значение MakeShared<TSet<int32>, ESPMode::ThreadSafe>()
351 Объявляет — TArray<int> TriangleROI;
352 Если (HasGeometrySelection())
354   Объявляет — const FGeometrySelection& InputSelection = GetGeometrySelection();
356   Вызывает EnumerateSelectionTriangles(InputSelection, *OriginalDynamicMesh, [&](int32 TriangleID) { SelectionTriangleROI->Add(TriangleID); })
361   Записывает в TriangleROI значение SelectionTriangleROI->Array()
363   Записывает в OriginalSubmesh значение MakeShared<FDynamicSubmesh3, ESPMode::ThreadSafe>(OriginalDynamicMesh.Get(), TriangleROI)
364   Записывает в bUsingSelection значение true
367 Если (bUsingSelection)
369   Записывает в ComputeOperatorSharedMesh значение MakeShared<FSharedConstDynamicMesh3>(&OriginalSubmesh->GetSubmesh())
371 Иначе
373   Записывает в ComputeOperatorSharedMesh значение MakeShared<FSharedConstDynamicMesh3>(OriginalDynamicMesh.Get())
376 Записывает в Properties значение NewObject<UDirectMeshPolygroupToolProperties>(this)
377 Вызывает Properties->RestoreProperties(this)
378 Вызывает AddToolPropertySource(Properties)
379 Объявляет — FTransform MeshTransform = (FTransform)UE::ToolTarget::GetLocalToWorldTransform(Target);
380 Вызывает UE::ToolTarget::HideSourceObject(Target)
384 Объявляет — UDirectMeshPolygroupOperatorFactory* DirectMeshPolygroupOperatorFactory = NewObject<UDirectMeshPolygroupOperatorFactory>(this);
385 Записывает в DirectMeshPolygroupOperatorFactory->DirectMeshPolygroupTool значение this
387 Записывает в PreviewCompute значение NewObject<UMeshOpPreviewWithBackgroundCompute>(DirectMeshPolygroupOperatorFactory)
388 Вызывает PreviewCompute->Setup(GetTargetWorld(), DirectMeshPolygroupOperatorFactory)
389 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(PreviewCompute->PreviewMesh, Target)
390 Вызывает PreviewCompute->SetIsMeshTopologyConstant(true, EMeshRenderAttributeFlags::Positions | EMeshRenderAttributeFlags::VertexNormals)
393 Вызывает PreviewCompute->PreviewMesh->SetTransform(MeshTransform)
394 Вызывает PreviewCompute->PreviewMesh->SetTangentsMode(EDynamicMeshComponentTangentsMode::AutoCalculated)
395 Вызывает PreviewCompute->PreviewMesh->UpdatePreview(OriginalDynamicMesh.Get())
397 Вызывает PreviewCompute->ConfigureMaterials(MaterialSet.Materials, ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()) )
402 Вызывает PreviewCompute->SetVisibility(true)
405 Вызывает PreviewCompute->OnOpCompleted.AddLambda([this](const FDynamicMeshOperator* MeshOp) { const FDirectMeshPolygroupOp* DirectMeshPolygroupOp = static_cast<const FDirectMeshPolygroupOp*>(MeshOp); this->PolygonEdges = DirectMeshPolygroupOp->Generator.PolygroupEdges; UpdateVisualization(); })
414 Если (bUsingSelection)
417   Записывает в UnmodifiedAreaPreviewMesh значение NewObject<UPreviewMesh>()
418   Вызывает UnmodifiedAreaPreviewMesh->CreateInWorld(GetTargetWorld(), MeshTransform)
419   Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(UnmodifiedAreaPreviewMesh, Target)
420   Вызывает UnmodifiedAreaPreviewMesh->SetMaterials(MaterialSet.Materials)
421   Вызывает UnmodifiedAreaPreviewMesh->EnableSecondaryTriangleBuffers( [this](const FDynamicMesh3* Mesh, int32 TriangleID) { return SelectionTriangleROI->Contains(TriangleID); })
424   Вызывает UnmodifiedAreaPreviewMesh->SetSecondaryBuffersVisibility(false)
425   Вызывает UnmodifiedAreaPreviewMesh->SetTangentsMode(EDynamicMeshComponentTangentsMode::AutoCalculated)
426   Вызывает UnmodifiedAreaPreviewMesh->UpdatePreview(OriginalDynamicMesh.Get())
430 Записывает в PreviewGeometry значение NewObject<UPreviewGeometry>(this)
431 Вызывает PreviewGeometry->CreateInWorld(GetTargetWorld(), MeshTransform)
433 Вызывает Properties->WatchProperty(Properties->bShowGroupColors, [this](bool) { UpdateVisualization(); })
434 Вызывает Properties->WatchProperty(Properties->MinGroupSize, [this](int32) { OnSettingsModified(); })
435 Вызывает Properties->WatchProperty(Properties->QuadAdjacencyWeight, [this](float) { OnSettingsModified(); })
436 Вызывает Properties->WatchProperty(Properties->QuadMetricClamp, [this](float) { OnSettingsModified(); })
437 Вызывает Properties->WatchProperty(Properties->QuadSearchRounds, [this](int) { OnSettingsModified(); })
438 Вызывает Properties->WatchProperty(Properties->bRespectUVSeams, [this](int) { OnSettingsModified(); })
439 Вызывает Properties->WatchProperty(Properties->bRespectHardNormals, [this](int) { OnSettingsModified(); })
440 Вызывает Properties->WatchProperty(Properties->bTryUsingQuads, [this](bool) { OnSettingsModified(); })
441 Вызывает Properties->WatchProperty(Properties->BonesToRemove, [this](TArray<FName>){ OnSettingsModified(); })
443 Если (bUsingSelection)
445   Записывает в GeometrySelectionVizProperties значение NewObject<UGeometrySelectionVisualizationProperties>(this)
446   Вызывает GeometrySelectionVizProperties->RestoreProperties(this)
447   Вызывает AddToolPropertySource(GeometrySelectionVizProperties)
448   Вызывает GeometrySelectionVizProperties->Initialize(this)
449   Записывает в GeometrySelectionVizProperties->bEnableShowTriangleROIBorder значение true
450   Записывает в GeometrySelectionVizProperties->SelectionElementType значение static_cast<EGeometrySelectionElementType>(GeometrySelection.ElementType)
451   Записывает в GeometrySelectionVizProperties->SelectionTopologyType значение static_cast<EGeometrySelectionTopologyType>(GeometrySelection.TopologyType)
453   Записывает в GeometrySelectionViz значение NewObject<UPreviewGeometry>(this)
454   Вызывает GeometrySelectionViz->CreateInWorld(GetTargetWorld(), MeshTransform)
456   Вызывает InitializeGeometrySelectionVisualization( GeometrySelectionViz, GeometrySelectionVizProperties, *OriginalDynamicMesh, GeometrySelection, nullptr, nullptr, &TriangleROI)
467 Вызывает PreviewCompute->InvalidateResult()
470 Вызывает UpdateVisualization()
472 Вызывает GetToolManager()->DisplayMessage( LOCTEXT("OnStartTool", "Cluster triangles of the Mesh into PolyGroups using various strategies"), EToolMessageLevel::UserNotification)
```

<a id="sym-213120"></a>

## UDirectMeshPolygroupTool::Setup::__anonff5cd4e40402

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 357 · function

```
UDirectMeshPolygroupTool::Setup::__anonff5cd4e40402(int32 TriangleID)
```

Лямбда AST · строки 357–359

```
356 Захват лямбды — [&]
358 Вызывает SelectionTriangleROI->Add(TriangleID)
```

<a id="sym-213121"></a>

## UDirectMeshPolygroupTool::Setup::__anonff5cd4e40502

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 406 · function

```
UDirectMeshPolygroupTool::Setup::__anonff5cd4e40502(const FDynamicMeshOperator* MeshOp)
```

Лямбда AST · строки 406–410

```
405 Захват лямбды — [this]
407 Объявляет — const FDirectMeshPolygroupOp* DirectMeshPolygroupOp = static_cast<const FDirectMeshPolygroupOp*>(MeshOp);
408 Записывает в this->PolygonEdges значение DirectMeshPolygroupOp->Generator.PolygroupEdges
409 Вызывает UpdateVisualization()
```

<a id="sym-213122"></a>

## UDirectMeshPolygroupTool::Setup::__anonff5cd4e40602

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 421 · function

```
UDirectMeshPolygroupTool::Setup::__anonff5cd4e40602(const FDynamicMesh3* Mesh, int32 TriangleID)
```

Лямбда AST · строки 421–423

```
421 Захват лямбды — [this]
422 Возвращает SelectionTriangleROI->Contains(TriangleID)
```

<a id="sym-213123"></a>

## UDirectMeshPolygroupTool::Setup::__anonff5cd4e40702

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 433 · function

```
UDirectMeshPolygroupTool::Setup::__anonff5cd4e40702(bool)
```

Лямбда AST · строки 433–433

```
433 Захват лямбды — [this]
433 Вызывает UpdateVisualization()
```

<a id="sym-213124"></a>

## UDirectMeshPolygroupTool::Setup::__anonff5cd4e40802

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 434 · function

```
UDirectMeshPolygroupTool::Setup::__anonff5cd4e40802(int32)
```

Лямбда AST · строки 434–434

```
434 Захват лямбды — [this]
434 Вызывает OnSettingsModified()
```

<a id="sym-213125"></a>

## UDirectMeshPolygroupTool::Setup::__anonff5cd4e40902

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 435 · function

```
UDirectMeshPolygroupTool::Setup::__anonff5cd4e40902(float)
```

Лямбда AST · строки 435–435

```
435 Захват лямбды — [this]
435 Вызывает OnSettingsModified()
```

<a id="sym-213126"></a>

## UDirectMeshPolygroupTool::Setup::__anonff5cd4e40a02

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 436 · function

```
UDirectMeshPolygroupTool::Setup::__anonff5cd4e40a02(float)
```

Лямбда AST · строки 436–436

```
436 Захват лямбды — [this]
436 Вызывает OnSettingsModified()
```

<a id="sym-213127"></a>

## UDirectMeshPolygroupTool::Setup::__anonff5cd4e40b02

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 437 · function

```
UDirectMeshPolygroupTool::Setup::__anonff5cd4e40b02(int)
```

Лямбда AST · строки 437–437

```
437 Захват лямбды — [this]
437 Вызывает OnSettingsModified()
```

<a id="sym-213128"></a>

## UDirectMeshPolygroupTool::Setup::__anonff5cd4e40c02

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 438 · function

```
UDirectMeshPolygroupTool::Setup::__anonff5cd4e40c02(int)
```

Лямбда AST · строки 438–438

```
438 Захват лямбды — [this]
438 Вызывает OnSettingsModified()
```

<a id="sym-213129"></a>

## UDirectMeshPolygroupTool::Setup::__anonff5cd4e40d02

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 439 · function

```
UDirectMeshPolygroupTool::Setup::__anonff5cd4e40d02(int)
```

Лямбда AST · строки 439–439

```
439 Захват лямбды — [this]
439 Вызывает OnSettingsModified()
```

<a id="sym-213130"></a>

## UDirectMeshPolygroupTool::Setup::__anonff5cd4e40e02

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 440 · function

```
UDirectMeshPolygroupTool::Setup::__anonff5cd4e40e02(bool)
```

Лямбда AST · строки 440–440

```
440 Захват лямбды — [this]
440 Вызывает OnSettingsModified()
```

<a id="sym-213131"></a>

## UDirectMeshPolygroupTool::Setup::__anonff5cd4e40f02

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 441 · function

```
UDirectMeshPolygroupTool::Setup::__anonff5cd4e40f02(TArray<FName>)
```

Лямбда AST · строки 441–441

```
441 Захват лямбды — [this]
441 Вызывает OnSettingsModified()
```

<a id="sym-213132"></a>

## UDirectMeshPolygroupTool::UpdateOpParameters

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 477 · function

```
void UDirectMeshPolygroupTool::UpdateOpParameters(FDirectMeshPolygroupOp & DirectMeshPolygroupOp) const
```

AST · строки 477–526

```
479 Записывает в DirectMeshPolygroupOp.MinGroupSize значение Properties->MinGroupSize
480 Записывает в DirectMeshPolygroupOp.Params.QuadMetricClamp значение Properties->QuadMetricClamp
481 Записывает в DirectMeshPolygroupOp.Params.QuadAdjacencyWeight значение Properties->QuadAdjacencyWeight
482 Записывает в DirectMeshPolygroupOp.Params.MaxSearchRounds значение FMath::Clamp(Properties->QuadSearchRounds, 1, 100)
483 Записывает в DirectMeshPolygroupOp.Params.bRespectUVSeams значение Properties->bRespectUVSeams
484 Записывает в DirectMeshPolygroupOp.Params.bRespectNormalSeams значение Properties->bRespectHardNormals
485 Записывает в DirectMeshPolygroupOp.Params.bTryUsingQuads значение Properties->bTryUsingQuads
487 Записывает в DirectMeshPolygroupOp.OriginalMesh значение ComputeOperatorSharedMesh
489 Вызывает DirectMeshPolygroupOp.Params.BonesToRemove.Reset()
490 Вызывает DirectMeshPolygroupOp.Params.Parents.Reset()
492 Объявляет — TArray<FName> BoneNames;
493 Вызывает ComputeOperatorSharedMesh->AccessSharedObject([&BoneNames, &DirectMeshPolygroupOp](const FDynamicMesh3& ReadMesh) { if (const FDynamicMeshAttributeSet* Attributes = ReadMesh.Attributes()) { if (Attributes->HasBones()) { BoneNames = Attributes->GetBoneNames()->GetAttribValues(); DirectMeshPolygroupOp.Params.Parents = Attributes->GetBoneParentIndices()->GetAttribValues(); } } })
505 Вызывает ensure(!BoneNames.IsEmpty())
507 Цикл — for (int32 BoneIndex = 0; BoneIndex < BoneNames.Num(); BoneIndex++)
509   Объявляет — const FString BoneNameStr = BoneNames[BoneIndex].ToString();
510   Объявляет — const bool bRemove = Properties->BonesToRemove.ContainsByPredicate([BoneNameStr](const FName& BoneToRemove) { return BoneNameStr.Contains(BoneToRemove.ToString()); });
514   Если (bRemove)
516     Вызывает DirectMeshPolygroupOp.Params.BonesToRemove.Add(BoneIndex)
520 Если (bUsingSelection)
522   Записывает в DirectMeshPolygroupOp.InitialGroupID значение OriginalDynamicMesh->MaxGroupID()
525 Вызывает DirectMeshPolygroupOp.SetTransform(UE::ToolTarget::GetLocalToWorldTransform(Target))
```

<a id="sym-213133"></a>

## UDirectMeshPolygroupTool::UpdateOpParameters::__anonff5cd4e41002

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 494 · function

```
UDirectMeshPolygroupTool::UpdateOpParameters::__anonff5cd4e41002(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 494–503

```
493 Захват лямбды — [&BoneNames, &DirectMeshPolygroupOp]
495 Если (const FDynamicMeshAttributeSet* Attributes = ReadMesh.Attributes())
497   Если (Attributes->HasBones())
499     Записывает в BoneNames значение Attributes->GetBoneNames()->GetAttribValues()
500     Записывает в DirectMeshPolygroupOp.Params.Parents значение Attributes->GetBoneParentIndices()->GetAttribValues()
```

<a id="sym-213134"></a>

## UDirectMeshPolygroupTool::UpdateOpParameters::__anonff5cd4e41102

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 511 · function

```
UDirectMeshPolygroupTool::UpdateOpParameters::__anonff5cd4e41102(const FName& BoneToRemove)
```

Лямбда AST · строки 511–513

```
510 Захват лямбды — [BoneNameStr]
512 Возвращает BoneNameStr.Contains(BoneToRemove.ToString())
```

<a id="sym-213135"></a>

## UDirectMeshPolygroupTool::OnShutdown

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 528 · function

```
void UDirectMeshPolygroupTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 528–607

```
530 Вызывает Properties->SaveProperties(this)
531 Вызывает UE::ToolTarget::ShowSourceObject(Target)
533 Если (PreviewGeometry)
535   Вызывает PreviewGeometry->Disconnect()
536   Записывает в PreviewGeometry значение nullptr
539 Если (UnmodifiedAreaPreviewMesh != nullptr)
541   Вызывает UnmodifiedAreaPreviewMesh->Disconnect()
542   Записывает в UnmodifiedAreaPreviewMesh значение nullptr
545 Если (PreviewCompute)
547   Объявляет — FDynamicMeshOpResult Result = PreviewCompute->Shutdown();
548   Если (ShutdownType == EToolShutdownType::Accept)
550     Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("DirectMeshPolygroupToolTransactionName", "Save DMC Layer"))
552     Объявляет — FDynamicMesh3* DynamicMeshResult = Result.Mesh.Get();
553     Если (ensure(DynamicMeshResult != nullptr))
555       Объявляет — FDynamicMesh3 UseResultMesh = *OriginalDynamicMesh;
556       Если (UseResultMesh.HasAttributes() == false)
558         Вызывает UseResultMesh.EnableAttributes()
562       Объявляет — FDynamicMeshTriangleLabelAttribute* LabelAttribute = GetTriangleLabelAttribute(UseResultMesh, Properties->LayerName);
563       Если (ensure(LabelAttribute))
565         Объявляет — const FDynamicMeshAttributeSet* Attributes = UseResultMesh.Attributes();
566         Объявляет — const TArray<FName> BoneNames = Attributes && Attributes->HasBones() ? Attributes->GetBoneNames()->GetAttribValues() : TArray<FName>();
569         Перебор — for (const int32 TriangleID : UseResultMesh.TriangleIndicesItr())
571           Объявляет — const int32 BoneIndex = DynamicMeshResult->GetTriangleGroup(TriangleID);
572           Вызывает LabelAttribute->SetValue(TriangleID, BoneNames.IsValidIndex(BoneIndex) ? BoneNames[BoneIndex] : NAME_None)
575         Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(Target, UseResultMesh, true)
577       Иначе
581         Вызывает UE_LOGF(LogGeometry, Warning, "Output group layer missing?")
585     Если (bUsingSelection)
589       Объявляет — FGeometrySelection OutputSelection;
590       Перебор — for (int32 tid : *SelectionTriangleROI)
592         Вызывает OutputSelection.Selection.Add(FGeoSelectionID::MeshTriangle(tid).Encoded())
594       Вызывает SetToolOutputGeometrySelectionForTarget(this, Target, OutputSelection)
597     Вызывает GetToolManager()->EndUndoTransaction()
601 Если (ComputeOperatorSharedMesh.IsValid())
603   Вызывает ComputeOperatorSharedMesh->ReleaseSharedObject()
606 Вызывает Super::OnShutdown(ShutdownType)
```

<a id="sym-213136"></a>

## UDirectMeshPolygroupTool::OnSettingsModified

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 609 · function

```
void UDirectMeshPolygroupTool::OnSettingsModified()
```

Передаёт управление PreviewCompute->InvalidateResult без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 609–612

```
611 Вызывает PreviewCompute->InvalidateResult()
```

<a id="sym-213137"></a>

## UDirectMeshPolygroupTool::OnTick

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 615 · function

```
void UDirectMeshPolygroupTool::OnTick(float DeltaTime)
```

AST · строки 615–620

```
617 Вызывает Super::OnTick(DeltaTime)
619 Вызывает PreviewCompute->Tick(DeltaTime)
```

<a id="sym-213138"></a>

## UDirectMeshPolygroupTool::UpdateVisualization

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 622 · function

```
void UDirectMeshPolygroupTool::UpdateVisualization()
```

AST · строки 622–663

```
624 Если (!PreviewCompute)
626   Завершает вызов без значения
629 Объявляет — IMaterialProvider* MaterialTarget = Cast<IMaterialProvider>(Target);
630 Объявляет — FComponentMaterialSet MaterialSet;
632 Если (Properties->bShowGroupColors)
634   Объявляет — UMaterialInstanceDynamic* VtxColorMaterial = ToolSetupUtil::GetVertexColorMaterial(GetToolManager());
635   Вызывает MaterialSet.Materials.Init(VtxColorMaterial, MaterialTarget->GetNumMaterials())
637   Вызывает PreviewCompute->PreviewMesh->SetTriangleColorFunction([this](const FDynamicMesh3* Mesh, int TriangleID) { return LinearColors::SelectFColor(Mesh->GetTriangleGroup(TriangleID)); }, UPreviewMesh::ERenderUpdateMode::FastUpdate)
643 Иначе
645   Вызывает MaterialTarget->GetMaterialSet(MaterialSet)
646   Вызывает PreviewCompute->PreviewMesh->ClearTriangleColorFunction(UPreviewMesh::ERenderUpdateMode::FastUpdate)
649 Вызывает PreviewCompute->ConfigureMaterials(MaterialSet.Materials, ToolSetupUtil::GetDefaultWorkingMaterial(GetToolManager()))
651 Объявляет — FColor GroupLineColor = FColor::Red;
652 Объявляет — float GroupLineThickness = 2.0f;
654 Вызывает ComputeOperatorSharedMesh->AccessSharedObject([&](const FDynamicMesh3& ReadMesh) { PreviewGeometry->CreateOrUpdateLineSet(TEXT("GroupBorders"), PolygonEdges.Num(), [&](int32 k, TArray<FRenderableLine>& LinesOut) { FVector3d A, B; ReadMesh.GetEdgeV(PolygonEdges[k], A, B); LinesOut.Add(FRenderableLine(A, B, GroupLineColor, GroupLineThickness)); }, 1); })
```

<a id="sym-213139"></a>

## UDirectMeshPolygroupTool::UpdateVisualization::__anonff5cd4e41202

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 638 · function

```
UDirectMeshPolygroupTool::UpdateVisualization::__anonff5cd4e41202(const FDynamicMesh3* Mesh, int TriangleID)
```

Лямбда AST · строки 638–640

```
637 Захват лямбды — [this]
639 Возвращает LinearColors::SelectFColor(Mesh->GetTriangleGroup(TriangleID))
```

<a id="sym-213140"></a>

## UDirectMeshPolygroupTool::UpdateVisualization::__anonff5cd4e41302

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 655 · function

```
UDirectMeshPolygroupTool::UpdateVisualization::__anonff5cd4e41302(const FDynamicMesh3& ReadMesh)
```

Лямбда AST · строки 655–662

```
654 Захват лямбды — [&]
656 Вызывает PreviewGeometry->CreateOrUpdateLineSet(TEXT("GroupBorders"), PolygonEdges.Num(), [&](int32 k, TArray<FRenderableLine>& LinesOut) { FVector3d A, B; ReadMesh.GetEdgeV(PolygonEdges[k], A, B); LinesOut.Add(FRenderableLine(A, B, GroupLineColor, GroupLineThickness)); }, 1)
```

<a id="sym-213141"></a>

## UDirectMeshPolygroupTool::UpdateVisualization::__anonff5cd4e41302::__anonff5cd4e41402

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Private/Tools/DirectMeshPolygroupTool.cpp, строка 657 · function

```
UDirectMeshPolygroupTool::UpdateVisualization::__anonff5cd4e41302::__anonff5cd4e41402(int32 k, TArray<FRenderableLine>& LinesOut)
```

Лямбда AST · строки 657–661

```
657 Захват лямбды — [&]
658 Объявляет — FVector3d A, B;
659 Вызывает ReadMesh.GetEdgeV(PolygonEdges[k], A, B)
660 Вызывает LinesOut.Add(FRenderableLine(A, B, GroupLineColor, GroupLineThickness))
```

<a id="sym-213142"></a>

## FDirectMeshControlCommands::FDirectMeshControlCommands

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/DirectMeshControlCommands.h, строка 14 · prototype

```
FDirectMeshControlCommands::FDirectMeshControlCommands()
```

[Разбор связанной реализации](symbols-0214.md#sym-213067)

<a id="sym-213143"></a>

## FDirectMeshControlCommands::RegisterCommands

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/DirectMeshControlCommands.h, строка 23 · prototype

```
void FDirectMeshControlCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0214.md#sym-213068)

Комментарий исходника

```
Initialize commands.
```

<a id="sym-213144"></a>

## UDirectMeshControlComponent::SendRenderDynamicData_Concurrent

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/DirectMeshControlComponent.h, строка 22 · prototype

```
void UDirectMeshControlComponent::SendRenderDynamicData_Concurrent()
```

[Разбор связанной реализации](symbols-0214.md#sym-213069)

Комментарий исходника

```
UPrimitiveComponent override.
```

<a id="sym-213145"></a>

## FDirectMeshControlModule::StartupModule

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/DirectMeshControlModule.h, строка 23 · prototype

```
void FDirectMeshControlModule::StartupModule()
```

[Разбор связанной реализации](symbols-0214.md#sym-213071)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-213146"></a>

## FDirectMeshControlModule::ShutdownModule

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/DirectMeshControlModule.h, строка 24 · prototype

```
void FDirectMeshControlModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0214.md#sym-213072)

<a id="sym-213147"></a>

## FDirectMeshControlModule::GetExtensionName

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/DirectMeshControlModule.h, строка 27 · prototype

```
FText FDirectMeshControlModule::GetExtensionName()
```

[Разбор связанной реализации](symbols-0214.md#sym-213073)

Комментарий исходника

```
IModelingModeToolExtension implementation
```

<a id="sym-213148"></a>

## FDirectMeshControlModule::GetToolSectionName

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/DirectMeshControlModule.h, строка 28 · prototype

```
FText FDirectMeshControlModule::GetToolSectionName()
```

[Разбор связанной реализации](symbols-0214.md#sym-213074)

<a id="sym-213149"></a>

## FDirectMeshControlModule::GetExtensionExtendedInfo

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/DirectMeshControlModule.h, строка 29 · prototype

```
bool FDirectMeshControlModule::GetExtensionExtendedInfo(FModelingModeExtensionExtendedInfo & InfoOut)
```

[Разбор связанной реализации](symbols-0214.md#sym-213075)

<a id="sym-213150"></a>

## FDirectMeshControlModule::GetExtensionTools

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/DirectMeshControlModule.h, строка 30 · prototype

```
void FDirectMeshControlModule::GetExtensionTools(const FExtensionToolQueryInfo & InQueryInfo,TArray<FExtensionToolDescription> & OutTools)
```

[Разбор связанной реализации](symbols-0214.md#sym-213076)

<a id="sym-213151"></a>

## FDirectMeshControlStyle::Initialize

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/DirectMeshControlStyle.h, строка 18 · prototype

```
void FDirectMeshControlStyle::Initialize()
```

Комментарий исходника

```
Creates and registers the DMC Slate style set.
```

<a id="sym-213152"></a>

## FDirectMeshControlStyle::Shutdown

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/DirectMeshControlStyle.h, строка 21 · prototype

```
void FDirectMeshControlStyle::Shutdown()
```

Комментарий исходника

```
Unregisters and resets the DMC Slate style set.
```

<a id="sym-213153"></a>

## FDirectMeshControlStyle::Get

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/DirectMeshControlStyle.h, строка 24 · prototype

```
TSharedPtr<class ISlateStyle> FDirectMeshControlStyle::Get()
```

[Разбор связанной реализации](symbols-0214.md#sym-213077)

Комментарий исходника

```
Returns the shared DMC Slate style pointer.
```

<a id="sym-213154"></a>

## FDirectMeshControlStyle::GetStyleSetName

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/DirectMeshControlStyle.h, строка 27 · prototype

```
FName FDirectMeshControlStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0214.md#sym-213078)

Комментарий исходника

```
Returns the registered name of the DMC style set.
```

<a id="sym-213155"></a>

## FGroupSubMeshes::Rebuild

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/DirectMeshControlUtilities.h, строка 39 · prototype

```
void FGroupSubMeshes::Rebuild(USkeletalMesh * InSkeletalMesh,const UE::Geometry::FDynamicMesh3 * Mesh,const FName LayerName)
```

Комментарий исходника

```
Splits the input skeletal mesh into one skeletal mesh per polygroup
@param InSkeletalMesh  Source skeletal mesh supplying the skeleton.
@param Mesh            Dynamic mesh whose triangle label layer is read.
@param LayerName       Name of the triangle label layer that stores polygroup IDs.
```

<a id="sym-213156"></a>

## FGroupSubMeshes::Reset

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/DirectMeshControlUtilities.h, строка 42 · prototype

```
void FGroupSubMeshes::Reset()
```

[Разбор связанной реализации](symbols-0214.md#sym-213088)

Комментарий исходника

```
Marks all sub-meshes as garbage and clears the mesh and index-map arrays.
```

<a id="sym-213157"></a>

## FGroupSubMeshes::GetSubSkeletalMeshes

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/DirectMeshControlUtilities.h, строка 45 · prototype

```
const TArray<TObjectPtr<USkeletalMesh>> & FGroupSubMeshes::GetSubSkeletalMeshes() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213089)

Комментарий исходника

```
Returns the array of generated sub skeletal meshes.
```

<a id="sym-213158"></a>

## FGroupSubMeshes::GetGroupIdToSubMesh

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/DirectMeshControlUtilities.h, строка 48 · prototype

```
const TMap<int32,int32> & FGroupSubMeshes::GetGroupIdToSubMesh() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213090)

Комментарий исходника

```
Returns the map from polygroup ID to index into GetSubSkeletalMeshes().
```

<a id="sym-213159"></a>

## FSubSkeletalMeshData::FSubSkeletalMeshData

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/DirectMeshControlUtilities.h, строка 71 · prototype

```
FSubSkeletalMeshData::FSubSkeletalMeshData()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-213160"></a>

## FSubSkeletalMeshData::FSubSkeletalMeshData

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/DirectMeshControlUtilities.h, строка 78 · function

```
FSubSkeletalMeshData::FSubSkeletalMeshData(USkeletalMesh * InSkeletalMesh,const FName InLayerName)
```

AST · строки 78–81

```
79 Инициализирует — : SkeletalMesh(InSkeletalMesh) , LayerName(InLayerName)
81 Пустое тело функции.
```

<a id="sym-213161"></a>

## GetTypeHash

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/DirectMeshControlUtilities.h, строка 100 · function

```
uint32 GetTypeHash(const FSubSkeletalMeshData & Data)
```

AST · строки 100–103

```
102 Возвращает HashCombine(GetTypeHash(Data.SkeletalMesh), GetTypeHash(Data.LayerName))
```

<a id="sym-213162"></a>

## FSubSkeletalMeshData::operator ==

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/DirectMeshControlUtilities.h, строка 105 · function

```
bool FSubSkeletalMeshData::operator ==(const FSubSkeletalMeshData & Other) const
```

AST · строки 105–108

```
107 Возвращает SkeletalMesh == Other.SkeletalMesh && LayerName == Other.LayerName
```

<a id="sym-213163"></a>

## UE::DMC::GetSubMeshes

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/DirectMeshControlUtilities.h, строка 125 · prototype

```
UE_API const FGroupSubMeshes & UE::DMC::GetSubMeshes(USkeletalMesh * InSkeletalMesh,const Geometry::FDynamicMesh3 * Mesh,const FName LayerName)
```

[Разбор связанной реализации](symbols-0214.md#sym-213086)

Комментарий исходника

```
Fetches or builds the FGroupSubMeshes for the given (mesh, layer) pair.
@param InSkeletalMesh  Source skeletal mesh.
@param Mesh            Dynamic mesh representation used for splitting.
@param LayerName       Triangle label layer that encodes polygroup IDs.
@return Reference to the cached (or freshly built) group sub-meshes.
```

<a id="sym-213164"></a>

## UE::DMC::GetSubToSourceAttrName

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/DirectMeshControlUtilities.h, строка 128 · prototype

```
UE_API const FName & UE::DMC::GetSubToSourceAttrName()
```

[Разбор связанной реализации](symbols-0214.md#sym-213081)

Комментарий исходника

```
Returns the vertex attribute name used to map sub-mesh vertices back to the source mesh.
```

<a id="sym-213165"></a>

## UE::DMC::GetColorVarName

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/DirectMeshControlUtilities.h, строка 131 · prototype

```
UE_API const FName & UE::DMC::GetColorVarName()
```

[Разбор связанной реализации](symbols-0214.md#sym-213082)

Комментарий исходника

```
Returns the Optimus deformer variable name that controls the overlay color.
```

<a id="sym-213166"></a>

## UE::DMC::GetMaterial

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/DirectMeshControlUtilities.h, строка 134 · prototype

```
UE_API UMaterial * UE::DMC::GetMaterial()
```

[Разбор связанной реализации](symbols-0214.md#sym-213083)

Комментарий исходника

```
Lazy-loads and returns the DMC material or nullptr on failure.
```

<a id="sym-213167"></a>

## UE::DMC::GetDeformer

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/DirectMeshControlUtilities.h, строка 137 · prototype

```
UE_API UOptimusDeformer * UE::DMC::GetDeformer()
```

[Разбор связанной реализации](symbols-0214.md#sym-213085)

Комментарий исходника

```
Lazy-loads and returns the DMC deformer or nullptr on failure.
```

<a id="sym-213168"></a>

## UDirectMeshPolygroupToolBuilder::CreateNewTool

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/Tools/DirectMeshPolygroupTool.h, строка 37 · prototype

```
USingleTargetWithSelectionTool * UDirectMeshPolygroupToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213105)

Комментарий исходника

```
Creates and returns a new UDirectMeshPolygroupTool instance for the provided scene state.
@param SceneState  Current tool-manager scene state.
@return Newly created tool instance.
```

<a id="sym-213169"></a>

## UDirectMeshPolygroupToolBuilder::RequiresInputSelection

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/Tools/DirectMeshPolygroupTool.h, строка 40 · function

```
bool UDirectMeshPolygroupToolBuilder::RequiresInputSelection() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–40

```
40 Возвращает false
```

<a id="sym-213170"></a>

## UDirectMeshPolygroupToolBuilder::CanBuildTool

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/Tools/DirectMeshPolygroupTool.h, строка 47 · prototype

```
bool UDirectMeshPolygroupToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213106)

Комментарий исходника

```
Returns true when the scene state contains exactly one non-volume skeletal mesh component.
@param SceneState  Current tool-manager scene state.
@return Whether the tool can be built for the given selection.
```

<a id="sym-213171"></a>

## UDirectMeshPolygroupOperatorFactory::MakeNewOperator

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/Tools/DirectMeshPolygroupTool.h, строка 115 · prototype

```
TUniquePtr<UE::Geometry::FDynamicMeshOperator> UDirectMeshPolygroupOperatorFactory::MakeNewOperator()
```

Комментарий исходника

```
Creates a new FDirectMeshPolygroupOp operator populated with the current settings from DirectMeshPolygroupTool.
@return Unique pointer to the configured operator ready for background execution.
```

<a id="sym-213172"></a>

## UDirectMeshPolygroupTool::UDirectMeshPolygroupTool

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/Tools/DirectMeshPolygroupTool.h, строка 131 · prototype

```
UDirectMeshPolygroupTool::UDirectMeshPolygroupTool()
```

[Разбор связанной реализации](symbols-0214.md#sym-213117)

<a id="sym-213173"></a>

## UDirectMeshPolygroupTool::Setup

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/Tools/DirectMeshPolygroupTool.h, строка 134 · prototype

```
void UDirectMeshPolygroupTool::Setup()
```

[Разбор связанной реализации](symbols-0214.md#sym-213119)

Комментарий исходника

```
Builds the preview mesh, registers properties, and starts the background compute operator.
```

<a id="sym-213174"></a>

## UDirectMeshPolygroupTool::OnShutdown

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/Tools/DirectMeshPolygroupTool.h, строка 140 · prototype

```
void UDirectMeshPolygroupTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0214.md#sym-213135)

Комментарий исходника

```
Commits the computed polygroup layer to the skeletal mesh on Accept, or discards the result on Cancel.
@param ShutdownType  Whether the tool is being accepted or canceled.
```

<a id="sym-213175"></a>

## UDirectMeshPolygroupTool::OnTick

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/Tools/DirectMeshPolygroupTool.h, строка 146 · prototype

```
void UDirectMeshPolygroupTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0214.md#sym-213137)

Комментарий исходника

```
Ticks the background compute operator and refreshes the visualization when a new result is available.
@param DeltaTime  Time elapsed since the last tick.
```

<a id="sym-213176"></a>

## UDirectMeshPolygroupTool::HasCancel

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/Tools/DirectMeshPolygroupTool.h, строка 149 · function

```
bool UDirectMeshPolygroupTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 149–149

```
149 Возвращает true
```

<a id="sym-213177"></a>

## UDirectMeshPolygroupTool::HasAccept

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/Tools/DirectMeshPolygroupTool.h, строка 152 · function

```
bool UDirectMeshPolygroupTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 152–152

```
152 Возвращает true
```

<a id="sym-213178"></a>

## UDirectMeshPolygroupTool::CanAccept

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/Tools/DirectMeshPolygroupTool.h, строка 155 · prototype

```
bool UDirectMeshPolygroupTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213118)

Комментарий исходника

```
Returns true when the background operator has produced a valid result that can be committed.
```

<a id="sym-213179"></a>

## UDirectMeshPolygroupTool::UpdateOpParameters

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/Tools/DirectMeshPolygroupTool.h, строка 161 · prototype

```
void UDirectMeshPolygroupTool::UpdateOpParameters(FDirectMeshPolygroupOp & DirectMeshPolygroupOp) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213132)

Комментарий исходника

```
Copies the current properties values and bone data into DirectMeshPolygroupOp so that the operator uses up-to-date settings on the next compute pass.
@param DirectMeshPolygroupOp  Operator instance to populate.
```

<a id="sym-213180"></a>

## UDirectMeshPolygroupTool::OnSettingsModified

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/Tools/DirectMeshPolygroupTool.h, строка 166 · prototype

```
void UDirectMeshPolygroupTool::OnSettingsModified()
```

[Разбор связанной реализации](symbols-0214.md#sym-213136)

Комментарий исходника

```
Invalidates the preview compute, triggering a new background operator run.
```

<a id="sym-213181"></a>

## UDirectMeshPolygroupTool::UpdateVisualization

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControl/Public/Tools/DirectMeshPolygroupTool.h, строка 203 · prototype

```
void UDirectMeshPolygroupTool::UpdateVisualization()
```

[Разбор связанной реализации](symbols-0214.md#sym-213138)

Комментарий исходника

```
Refreshes the polygroup edge overlay and per-group color visualization after a new compute result arrives.
```

<a id="sym-213182"></a>

## FDirectMeshControlRigModule::StartupModule

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControlRig/Private/DirectMeshControlRigModule.cpp, строка 12 · function

```
void FDirectMeshControlRigModule::StartupModule()
```

AST · строки 12–15

```
14 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FDirectMeshControlRigModule::OnPostEngineInit)
```

<a id="sym-213183"></a>

## FDirectMeshControlRigModule::ShutdownModule

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControlRig/Private/DirectMeshControlRigModule.cpp, строка 17 · function

```
void FDirectMeshControlRigModule::ShutdownModule()
```

AST · строки 17–20

```
19 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
```

<a id="sym-213184"></a>

## FDirectMeshControlRigModule::OnPostEngineInit

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControlRig/Private/DirectMeshControlRigModule.cpp, строка 22 · function

```
void FDirectMeshControlRigModule::OnPostEngineInit() const
```

AST · строки 22–50

```
24 Объявляет — FShapeProxyComponentProviderRegistry& Registry = FShapeProxyComponentProviderRegistry::Get();
25 Вызывает Registry.RegisterProvider<UDirectMeshControlProxy, UDirectMeshControlComponent>( [](UObject* Proxy, UObject* Outer) -> UPrimitiveComponent* { UDirectMeshControlProxy* DMCProxy = Cast<UDirectMeshControlProxy>(Proxy); if (USkeletalMesh* SkeletalMesh = DMCProxy ? DMCProxy->GetTypedOuter<USkeletalMesh>() : nullptr) { const FName UniqueName = MakeUniqueObjectName(Outer, UDirectMeshControlComponent::StaticClass(), TEXT("DirectMeshControlComponent_CtrlProxy")); UDirectMeshControlComponent* DMCComponent = NewObject<UDirectMeshControlComponent>(Outer, UniqueName); DMCComponent->SetSkeletalMesh(SkeletalMesh); return DMCComponent; } return nullptr; }, [](UObject* Proxy, UObject* Component) { UDirectMeshControlProxy* DMCProxy = Cast<UDirectMeshControlProxy>(Proxy); USkeletalMesh* SkeletalMesh = DMCProxy ? DMCProxy->GetTypedOuter<USkeletalMesh>() : nullptr; UDirectMeshControlComponent* DMCComponent = Cast<UDirectMeshControlComponent>(Component); if (SkeletalMesh && DMCComponent && DMCComponent->GetSkeletalMeshAsset() != SkeletalMesh) { DMCComponent->SetSkeletalMesh(SkeletalMesh); return true; } return false; })
```

<a id="sym-213185"></a>

## FDirectMeshControlRigModule::OnPostEngineInit::__anon8b4a30600102

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControlRig/Private/DirectMeshControlRigModule.cpp, строка 27 · function

```
UPrimitiveComponent * FDirectMeshControlRigModule::OnPostEngineInit::__anon8b4a30600102(UObject* Proxy, UObject* Outer)
```

Лямбда AST · строки 27–37

```
26 Захват лямбды — []
28 Объявляет — UDirectMeshControlProxy* DMCProxy = Cast<UDirectMeshControlProxy>(Proxy);
29 Если (USkeletalMesh* SkeletalMesh = DMCProxy ? DMCProxy->GetTypedOuter<USkeletalMesh>() : nullptr)
31   Объявляет — const FName UniqueName = MakeUniqueObjectName(Outer, UDirectMeshControlComponent::StaticClass(), TEXT("DirectMeshControlComponent_CtrlProxy"));
32   Объявляет — UDirectMeshControlComponent* DMCComponent = NewObject<UDirectMeshControlComponent>(Outer, UniqueName);
33   Вызывает DMCComponent->SetSkeletalMesh(SkeletalMesh)
34   Возвращает DMCComponent
36 Возвращает nullptr
```

<a id="sym-213186"></a>

## FDirectMeshControlRigModule::OnPostEngineInit::__anon8b4a30600202

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControlRig/Private/DirectMeshControlRigModule.cpp, строка 39 · function

```
FDirectMeshControlRigModule::OnPostEngineInit::__anon8b4a30600202(UObject* Proxy, UObject* Component)
```

Лямбда AST · строки 39–49

```
38 Захват лямбды — []
40 Объявляет — UDirectMeshControlProxy* DMCProxy = Cast<UDirectMeshControlProxy>(Proxy);
41 Объявляет — USkeletalMesh* SkeletalMesh = DMCProxy ? DMCProxy->GetTypedOuter<USkeletalMesh>() : nullptr;
42 Объявляет — UDirectMeshControlComponent* DMCComponent = Cast<UDirectMeshControlComponent>(Component);
43 Если (SkeletalMesh && DMCComponent && DMCComponent->GetSkeletalMeshAsset() != SkeletalMesh)
45   Вызывает DMCComponent->SetSkeletalMesh(SkeletalMesh)
46   Возвращает true
48 Возвращает false
```

<a id="sym-213187"></a>

## UE::DirectMeshControl::Private::GetDynamicMesh

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControlRig/Private/Units/RigUnit_DirectMeshControl.cpp, строка 25 · function

```
bool UE::DirectMeshControl::Private::GetDynamicMesh(const USkeletalMesh * InSkeletalMesh,FDynamicMesh3 & OutDynaMesh)
```

AST · строки 25–46

```
27 Если (!InSkeletalMesh)
29   Возвращает false
32 Объявляет — constexpr int32 LOD = 0;
33 Объявляет — FMeshDescription* MeshDescription = InSkeletalMesh->HasMeshDescription(LOD) ? InSkeletalMesh->GetMeshDescription(LOD) : nullptr;
34 Если (!MeshDescription)
36   Возвращает false
39 Объявляет — FMeshDescriptionToDynamicMesh Converter;
40 Записывает в Converter.bTransformVertexColorsLinearToSRGB значение false
41 Записывает в Converter.bVIDsFromNonManifoldMeshDescriptionAttr значение true
42 Объявляет — constexpr bool bWantTangents = true;
43 Вызывает Converter.Convert(MeshDescription, OutDynaMesh, bWantTangents)
45 Возвращает true
```

<a id="sym-213188"></a>

## FRigUnit_SetupShapeLibraryFromLayer_Execute

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControlRig/Private/Units/RigUnit_DirectMeshControl.cpp, строка 50 · function

```
FRigUnit_SetupShapeLibraryFromLayer_Execute()
```

AST · строки 50–253

```
52 Объявляет — using namespace UE::DirectMeshControl::Private;
53 Объявляет — using namespace UE::Geometry;
55 Объявляет — FString ErrorMessage;
57 Вызывает GroupNames.Reset()
59 Объявляет — constexpr bool bAllowOnlyConstructionEvent = true;
60 Если (!FRigUnit_DynamicHierarchyBase::IsValidToRunInContext(ExecuteContext, bAllowOnlyConstructionEvent, &ErrorMessage))
62   Если (!ErrorMessage.IsEmpty())
64     Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("%s"), *ErrorMessage)
66   Завершает вызов без значения
69 Если (!ExecuteContext.OnAddShapeLibraryDelegate.IsBound())
71   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("OnAddShapeLibraryDelegate not bound"))
72   Завершает вызов без значения
75 Если (LayerName == NAME_None)
77   Завершает вызов без значения
80 Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = ExecuteContext.UnitContext.RequestDataSource<USkeletalMeshComponent>(UControlRig::OwnerComponent);
81 Объявляет — USkeletalMesh* SkeletalMesh = SkeletalMeshComponent ? SkeletalMeshComponent->GetSkeletalMeshAsset() : nullptr;
83 Объявляет — FDynamicMesh3 DynaMesh;
84 Если (!GetDynamicMesh(SkeletalMesh, DynaMesh))
86   Завершает вызов без значения
89 Объявляет — FDynamicMeshTriangleLabelAttribute* DMCLabelAttr = FindTriangleLabelLayerByName(DynaMesh, LayerName);
90 Если (!DMCLabelAttr)
92   Завершает вызов без значения
95 Объявляет — FTriangleAttributeAdapter LabelAdapter(&DynaMesh, DMCLabelAttr);
97 Объявляет — TSet<FName> UniqueNames;
98 Перебор — for (const int32 TriID : DynaMesh.TriangleIndicesItr())
100   Вызывает UniqueNames.Add(LabelAdapter.GetValue(TriID))
102 Записывает в GroupNames значение UniqueNames.Array()
105 Если (!GroupNames.IsEmpty())
107   Объявляет — const FSoftObjectPath SkeletalMeshPath(SkeletalMesh);
108   Объявляет — FString LibraryName(SkeletalMeshPath.GetSubPathUtf8String());
109   Обновляет LibraryName операцией += с LayerName.ToString()
111   Объявляет — const FGroupSubMeshes& GroupSubMeshes = UE::DMC::GetSubMeshes(SkeletalMesh, &DynaMesh, LayerName);
112   Объявляет — const TArray<TObjectPtr<USkeletalMesh>>& SubMeshes = GroupSubMeshes.GetSubSkeletalMeshes();
114   Объявляет — UControlRigShapeLibrary* ShapeLibrary = [SkeletalMesh, LayerName, &SubMeshes]() { if (UObjectBase* Found = FindObjectWithOuter(SkeletalMesh, UControlRigShapeLibrary::StaticClass(), LayerName)) { UControlRigShapeLibrary* ShapeLibrary = static_cast<UControlRigShapeLibrary*>(Found); auto ShouldReset = [ShapeLibrary, &SubMeshes]() { if (ShapeLibrary->Shapes.Num() != SubMeshes.Num()) { return true; } return ShapeLibrary->Shapes.ContainsByPredicate([&SubMeshes](const FControlRigShapeDefinition& ShapeDefinition) { UObject* Proxy = ShapeDefinition.ShapeProxy.Get(); USkeletalMesh* SkeletalMesh = Proxy ? Proxy->GetTypedOuter<USkeletalMesh>() : nullptr; if (!SkeletalMesh) { return true; } return !SubMeshes.Contains(SkeletalMesh); }); }; if (ShouldReset()) { ShapeLibrary->Shapes.Reset(); } return ShapeLibrary; } return NewObject<UControlRigShapeLibrary>(SkeletalMesh, LayerName, RF_Public | RF_Standalone); }();
148   Если (ShapeLibrary)
150     Если (ShapeLibrary->Shapes.IsEmpty())
152       Записывает в ShapeLibrary->DefaultShape.ShapeName значение NAME_None
153       Вызывает ShapeLibrary->Shapes.Reserve(GroupNames.Num())
154       Записывает в ShapeLibrary->DefaultMaterial значение UE::DMC::GetMaterial()
155       Записывает в ShapeLibrary->XRayMaterial значение UE::DMC::GetMaterial()
156       Записывает в ShapeLibrary->MaterialHoveredParameter значение TEXT("Hovered")
157       Записывает в ShapeLibrary->MaterialHoveredColorParameter значение TEXT("HoveredColor")
159       Перебор — for (const auto& [GroudID, SubMeshIndex]: GroupSubMeshes.GetGroupIdToSubMesh())
161         Вызывает ensure(SubMeshes.IsValidIndex(SubMeshIndex))
163         Объявляет — USkeletalMesh* SubSkeletalMesh = SubMeshes.IsValidIndex(SubMeshIndex) ? SubMeshes[SubMeshIndex].Get() : nullptr;
164         Если (ensure(SubSkeletalMesh))
166           Объявляет — FControlRigShapeDefinition& ShapeDefinition = ShapeLibrary->Shapes.Emplace_GetRef();
167           Записывает в ShapeDefinition.ShapeName значение LabelAdapter.GetValueFromGroup(GroudID)
168           Записывает в ShapeDefinition.ShapeProxy значение NewObject<UDirectMeshControlProxy>(SubSkeletalMesh, NAME_None, RF_Public | RF_Standalone)
169           Записывает в ShapeDefinition.PostSetupFunction значение [](AControlRigShapeActor* InShape) { if (USkeletalMeshComponent* DMCComponent = InShape ? Cast<USkeletalMeshComponent>(InShape->ProxyComponent.Get()) : nullptr) { { // FIXME culling DMCComponent->bAllowCullDistanceVolume = false; DMCComponent->bNeverDistanceCull = true; DMCComponent->BoundsScale = 1000.0f; } // prepare source skm UControlRig* ControlRig = InShape->ControlRig.Get(); const TSharedPtr<IControlRigObjectBinding>& ObjectBinding = ControlRig ? ControlRig->GetObjectBinding() : nullptr; USkeletalMeshComponent* BoundSkeletalMeshComponent = ObjectBinding ? Cast<USkeletalMeshComponent>(ObjectBinding->GetBoundObject()) : nullptr; if (BoundSkeletalMeshComponent) { BoundSkeletalMeshComponent->SetAlwaysUseMeshDeformer(true); BoundSkeletalMeshComponent->SetForcedLOD(1); } // add deformer DMCComponent->SetMeshDeformer(UE::DMC::GetDeformer()); // set binding explicitly if (BoundSkeletalMeshComponent) { if (UOptimusDeformerInstanceSettings* Settings = Cast<UOptimusDeformerInstanceSettings>(DMCComponent->GetMeshDeformerInstanceSettings())) { TWeakObjectPtr<USkeletalMeshComponent> WeakDMCComponent(DMCComponent); TWeakObjectPtr<USkeletalMeshComponent> WeakBindingComponent(BoundSkeletalMeshComponent); Settings->ComponentResolver.BindWeakLambda(BoundSkeletalMeshComponent, [WeakDMCComponent, WeakBindingComponent](FName) -> UActorComponent* { // return the bound skeletal mesh component if valid if (USkeletalMeshComponent* BindingComponent = WeakBindingComponent.Get()) { return BindingComponent; } // look for the current one otherwise if (USkeletalMeshComponent* DMCComponent = WeakDMCComponent.Get()) { AActor* ParentActor = DMCComponent->GetAttachParentActor(); while (ParentActor) { TArray<USkeletalMeshComponent*> Components; ParentActor->GetComponents(USkeletalMeshComponent::StaticClass(), Components); if (!Components.IsEmpty()) { return Components[0]; } ParentActor = ParentActor->GetAttachParentActor(); } } return nullptr; }); if (UOptimusDeformerInstance* Instance = Cast<UOptimusDeformerInstance>(DMCComponent->GetMeshDeformerInstance())) { Instance->SetupFromDeformer(UE::DMC::GetDeformer()); } } } DMCComponent->SetUpdateAnimationInEditor(true); } }
243       Вызывает Algo::SortBy(ShapeLibrary->Shapes, [](const FControlRigShapeDefinition& ShapeDefinition) { return ShapeDefinition.ShapeName; }, FNameLexicalLess())
249     Объявляет — constexpr bool bDoNotLogResults = false;
250     Вызывает ExecuteContext.OnAddShapeLibraryDelegate.Execute(&ExecuteContext, LibraryName, ShapeLibrary, bDoNotLogResults)
```

<a id="sym-213189"></a>

## FRigUnit_SetupShapeLibraryFromLayer_Execute::__anond90bbffb0102

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControlRig/Private/Units/RigUnit_DirectMeshControl.cpp, строка 115 · function

```
FRigUnit_SetupShapeLibraryFromLayer_Execute::__anond90bbffb0102()
```

Лямбда AST · строки 115–146

```
114 Захват лямбды — [SkeletalMesh, LayerName, &SubMeshes]
116 Если (UObjectBase* Found = FindObjectWithOuter(SkeletalMesh, UControlRigShapeLibrary::StaticClass(), LayerName))
118   Объявляет — UControlRigShapeLibrary* ShapeLibrary = static_cast<UControlRigShapeLibrary*>(Found);
119   Объявляет — auto ShouldReset = [ShapeLibrary, &SubMeshes]() { if (ShapeLibrary->Shapes.Num() != SubMeshes.Num()) { return true; } return ShapeLibrary->Shapes.ContainsByPredicate([&SubMeshes](const FControlRigShapeDefinition& ShapeDefinition) { UObject* Proxy = ShapeDefinition.ShapeProxy.Get(); USkeletalMesh* SkeletalMesh = Proxy ? Proxy->GetTypedOuter<USkeletalMesh>() : nullptr; if (!SkeletalMesh) { return true; } return !SubMeshes.Contains(SkeletalMesh); }); };
138   Если (ShouldReset())
140     Вызывает ShapeLibrary->Shapes.Reset()
142   Возвращает ShapeLibrary
145 Возвращает NewObject<UControlRigShapeLibrary>(SkeletalMesh, LayerName, RF_Public | RF_Standalone)
```

<a id="sym-213190"></a>

## FRigUnit_SetupShapeLibraryFromLayer_Execute::__anond90bbffb0102::__anond90bbffb0202

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControlRig/Private/Units/RigUnit_DirectMeshControl.cpp, строка 120 · function

```
FRigUnit_SetupShapeLibraryFromLayer_Execute::__anond90bbffb0102::__anond90bbffb0202()
```

Лямбда AST · строки 120–136

```
119 Захват лямбды — [ShapeLibrary, &SubMeshes]
121 Если (ShapeLibrary->Shapes.Num() != SubMeshes.Num())
123   Возвращает true
126 Возвращает ShapeLibrary->Shapes.ContainsByPredicate([&SubMeshes](const FControlRigShapeDefinition& ShapeDefinition) { UObject* Proxy = ShapeDefinition.ShapeProxy.Get(); USkeletalMesh* SkeletalMesh = Proxy ? Proxy->GetTypedOuter<USkeletalMesh>() : nullptr; if (!SkeletalMesh) { return true; } return !SubMeshes.Contains(SkeletalMesh); })
```

<a id="sym-213191"></a>

## FRigUnit_SetupShapeLibraryFromLayer_Execute::__anond90bbffb0102::__anond90bbffb0202::__anond90bbffb0302

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControlRig/Private/Units/RigUnit_DirectMeshControl.cpp, строка 127 · function

```
FRigUnit_SetupShapeLibraryFromLayer_Execute::__anond90bbffb0102::__anond90bbffb0202::__anond90bbffb0302(const FControlRigShapeDefinition& ShapeDefinition)
```

Лямбда AST · строки 127–135

```
126 Захват лямбды — [&SubMeshes]
128 Объявляет — UObject* Proxy = ShapeDefinition.ShapeProxy.Get();
129 Объявляет — USkeletalMesh* SkeletalMesh = Proxy ? Proxy->GetTypedOuter<USkeletalMesh>() : nullptr;
130 Если (!SkeletalMesh)
132   Возвращает true
134 Возвращает !SubMeshes.Contains(SkeletalMesh)
```

<a id="sym-213192"></a>

## FRigUnit_SetupShapeLibraryFromLayer_Execute::__anond90bbffb0402

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControlRig/Private/Units/RigUnit_DirectMeshControl.cpp, строка 170 · function

```
FRigUnit_SetupShapeLibraryFromLayer_Execute::__anond90bbffb0402(AControlRigShapeActor* InShape)
```

Лямбда AST · строки 170–239

```
169 Захват лямбды — []
171 Если (USkeletalMeshComponent* DMCComponent = InShape ? Cast<USkeletalMeshComponent>(InShape->ProxyComponent.Get()) : nullptr)
175   Записывает в DMCComponent->bAllowCullDistanceVolume значение false
176   Записывает в DMCComponent->bNeverDistanceCull значение true
177   Записывает в DMCComponent->BoundsScale значение 1000.0f
181   Объявляет — UControlRig* ControlRig = InShape->ControlRig.Get();
182   Объявляет — const TSharedPtr<IControlRigObjectBinding>& ObjectBinding = ControlRig ? ControlRig->GetObjectBinding() : nullptr;
183   Объявляет — USkeletalMeshComponent* BoundSkeletalMeshComponent = ObjectBinding ? Cast<USkeletalMeshComponent>(ObjectBinding->GetBoundObject()) : nullptr;
185   Если (BoundSkeletalMeshComponent)
187     Вызывает BoundSkeletalMeshComponent->SetAlwaysUseMeshDeformer(true)
188     Вызывает BoundSkeletalMeshComponent->SetForcedLOD(1)
192   Вызывает DMCComponent->SetMeshDeformer(UE::DMC::GetDeformer())
195   Если (BoundSkeletalMeshComponent)
197     Если (UOptimusDeformerInstanceSettings* Settings = Cast<UOptimusDeformerInstanceSettings>(DMCComponent->GetMeshDeformerInstanceSettings()))
200       Объявляет — TWeakObjectPtr<USkeletalMeshComponent> WeakDMCComponent(DMCComponent);
201       Объявляет — TWeakObjectPtr<USkeletalMeshComponent> WeakBindingComponent(BoundSkeletalMeshComponent);
203       Вызывает Settings->ComponentResolver.BindWeakLambda(BoundSkeletalMeshComponent, [WeakDMCComponent, WeakBindingComponent](FName) -> UActorComponent* { // return the bound skeletal mesh component if valid if (USkeletalMeshComponent* BindingComponent = WeakBindingComponent.Get()) { return BindingComponent; } // look for the current one otherwise if (USkeletalMeshComponent* DMCComponent = WeakDMCComponent.Get()) { AActor* ParentActor = DMCComponent->GetAttachParentActor(); while (ParentActor) { TArray<USkeletalMeshComponent*> Components; ParentActor->GetComponents(USkeletalMeshComponent::StaticClass(), Components); if (!Components.IsEmpty()) { return Components[0]; } ParentActor = ParentActor->GetAttachParentActor(); } } return nullptr; })
230       Если (UOptimusDeformerInstance* Instance = Cast<UOptimusDeformerInstance>(DMCComponent->GetMeshDeformerInstance()))
232         Вызывает Instance->SetupFromDeformer(UE::DMC::GetDeformer())
237   Вызывает DMCComponent->SetUpdateAnimationInEditor(true)
```

<a id="sym-213193"></a>

## FRigUnit_SetupShapeLibraryFromLayer_Execute::__anond90bbffb0402::__anond90bbffb0502

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControlRig/Private/Units/RigUnit_DirectMeshControl.cpp, строка 204 · function

```
UActorComponent * FRigUnit_SetupShapeLibraryFromLayer_Execute::__anond90bbffb0402::__anond90bbffb0502(FName)
```

Лямбда AST · строки 204–228

```
203 Захват лямбды — [WeakDMCComponent, WeakBindingComponent]
206 Если (USkeletalMeshComponent* BindingComponent = WeakBindingComponent.Get())
208   Возвращает BindingComponent
212 Если (USkeletalMeshComponent* DMCComponent = WeakDMCComponent.Get())
214   Объявляет — AActor* ParentActor = DMCComponent->GetAttachParentActor();
215   Цикл с условием — while (ParentActor)
217     Объявляет — TArray<USkeletalMeshComponent*> Components;
218     Вызывает ParentActor->GetComponents(USkeletalMeshComponent::StaticClass(), Components)
219     Если (!Components.IsEmpty())
221       Возвращает Components[0]
223     Записывает в ParentActor значение ParentActor->GetAttachParentActor()
227 Возвращает nullptr
```

<a id="sym-213194"></a>

## FRigUnit_SetupShapeLibraryFromLayer_Execute::__anond90bbffb0602

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControlRig/Private/Units/RigUnit_DirectMeshControl.cpp, строка 244 · function

```
FRigUnit_SetupShapeLibraryFromLayer_Execute::__anond90bbffb0602(const FControlRigShapeDefinition& ShapeDefinition)
```

Лямбда AST · строки 244–246

```
243 Захват лямбды — []
245 Возвращает ShapeDefinition.ShapeName
```

<a id="sym-213195"></a>

## FDirectMeshControlRigModule::StartupModule

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControlRig/Public/DirectMeshControlRigModule.h, строка 14 · prototype

```
void FDirectMeshControlRigModule::StartupModule()
```

[Разбор связанной реализации](symbols-0214.md#sym-213182)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-213196"></a>

## FDirectMeshControlRigModule::ShutdownModule

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControlRig/Public/DirectMeshControlRigModule.h, строка 15 · prototype

```
void FDirectMeshControlRigModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0214.md#sym-213183)

<a id="sym-213197"></a>

## FDirectMeshControlRigModule::OnPostEngineInit

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControlRig/Public/DirectMeshControlRigModule.h, строка 19 · prototype

```
void FDirectMeshControlRigModule::OnPostEngineInit() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213184)

Комментарий исходника

```
Called after the engine has finished initializing.
```

<a id="sym-213198"></a>

## FRigUnit_SetupShapeLibraryFromLayer::FRigUnit_SetupShapeLibraryFromLayer

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControlRig/Public/Units/RigUnit_DirectMeshControl.h, строка 20 · function

```
FRigUnit_SetupShapeLibraryFromLayer::FRigUnit_SetupShapeLibraryFromLayer()
```

AST · строки 20–23

```
22 Записывает в LayerName значение "dmc-polygroup"
```

<a id="sym-213199"></a>

## FRigUnit_SetupShapeLibraryFromLayer::RIGVM_METHOD

Plugins/Experimental/Animation/DirectMeshControl/Source/DirectMeshControlRig/Public/Units/RigUnit_DirectMeshControl.h, строка 25 · prototype

```
FRigUnit_SetupShapeLibraryFromLayer::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-213200"></a>

## UHierarchyTable_TableTypeHandler_Default::ConstructHierarchy

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/DefaultHierarchyTableTypeHandler.cpp, строка 13 · function

```
void UHierarchyTable_TableTypeHandler_Default::ConstructHierarchy()
```

AST · строки 13–16

```
14 Пустое тело функции.
```

<a id="sym-213201"></a>

## UHierarchyTable_TableTypeHandler_Default::FactoryConfigureProperties

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/DefaultHierarchyTableTypeHandler.cpp, строка 18 · function

```
bool UHierarchyTable_TableTypeHandler_Default::FactoryConfigureProperties(FInstancedStruct & TableType) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18–21

```
20 Возвращает true
```

<a id="sym-213202"></a>

## UHierarchyTable_TableTypeHandler_Default::ConstructHierarchy

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/DefaultHierarchyTableTypeHandler.h, строка 15 · prototype

```
void UHierarchyTable_TableTypeHandler_Default::ConstructHierarchy()
```

[Разбор связанной реализации](symbols-0214.md#sym-213200)

<a id="sym-213203"></a>

## UHierarchyTable_TableTypeHandler_Default::FactoryConfigureProperties

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/DefaultHierarchyTableTypeHandler.h, строка 17 · prototype

```
bool UHierarchyTable_TableTypeHandler_Default::FactoryConfigureProperties(FInstancedStruct & TableType) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213201)

<a id="sym-213204"></a>

## FHierarchyTableColumn_Float::CreateHeaderWidget

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/FloatColumn.cpp, строка 12 · function

```
TSharedRef<SWidget> FHierarchyTableColumn_Float::CreateHeaderWidget()
```

AST · строки 12–15

```
14 Возвращает SNullWidget::NullWidget
```

<a id="sym-213205"></a>

## FHierarchyTableColumn_Float::CreateEntryWidget

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/FloatColumn.cpp, строка 17 · function

```
TSharedRef<SWidget> FHierarchyTableColumn_Float::CreateEntryWidget(TObjectPtr<UHierarchyTable> HierarchyTable,int32 EntryIndex)
```

AST · строки 17–41

```
19 Возвращает SNew(SSpinBox<float>) .IsEnabled_Lambda([HierarchyTable, EntryIndex]() { return HierarchyTable->GetTableEntry(EntryIndex)->IsOverridden(); }) .MinDesiredWidth(100.0f) .Value_Lambda([HierarchyTable, EntryIndex]() { return HierarchyTable->GetTableEntry(EntryIndex)->GetValue<FHierarchyTable_ElementType_Float>()->Value; }) .OnValueChanged_Lambda([HierarchyTable, EntryIndex](float NewValue) { // TODO: Update API to avoid having to manually regenerate guid HierarchyTable->GetMutableTableEntry(EntryIndex)->GetMutableValue<FHierarchyTable_ElementType_Float>()->Value = NewValue; HierarchyTable->RegenerateEntriesGuid(); }) .OnBeginSliderMovement_Lambda([HierarchyTable]() { GEditor->BeginTransaction(LOCTEXT("SetFloatValue", "Set Float Value")); HierarchyTable->Modify(); }) .OnEndSliderMovement_Lambda([](float) { GEditor->EndTransaction(); })
```

<a id="sym-213206"></a>

## FHierarchyTableColumn_Float::CreateEntryWidget::__anon401bb00d0102

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/FloatColumn.cpp, строка 20 · function

```
FHierarchyTableColumn_Float::CreateEntryWidget::__anon401bb00d0102()
```

Лямбда AST · строки 20–20

```
20 Захват лямбды — [HierarchyTable, EntryIndex]
20 Возвращает HierarchyTable->GetTableEntry(EntryIndex)->IsOverridden()
```

<a id="sym-213207"></a>

## FHierarchyTableColumn_Float::CreateEntryWidget::__anon401bb00d0202

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/FloatColumn.cpp, строка 23 · function

```
FHierarchyTableColumn_Float::CreateEntryWidget::__anon401bb00d0202()
```

Лямбда AST · строки 23–25

```
22 Захват лямбды — [HierarchyTable, EntryIndex]
24 Возвращает HierarchyTable->GetTableEntry(EntryIndex)->GetValue<FHierarchyTable_ElementType_Float>()->Value
```

<a id="sym-213208"></a>

## FHierarchyTableColumn_Float::CreateEntryWidget::__anon401bb00d0302

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/FloatColumn.cpp, строка 27 · function

```
FHierarchyTableColumn_Float::CreateEntryWidget::__anon401bb00d0302(float NewValue)
```

Лямбда AST · строки 27–31

```
26 Захват лямбды — [HierarchyTable, EntryIndex]
29 Записывает в HierarchyTable->GetMutableTableEntry(EntryIndex)->GetMutableValue<FHierarchyTable_ElementType_Float>()->Value значение NewValue
30 Вызывает HierarchyTable->RegenerateEntriesGuid()
```

<a id="sym-213209"></a>

## FHierarchyTableColumn_Float::CreateEntryWidget::__anon401bb00d0402

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/FloatColumn.cpp, строка 33 · function

```
FHierarchyTableColumn_Float::CreateEntryWidget::__anon401bb00d0402()
```

Лямбда AST · строки 33–36

```
32 Захват лямбды — [HierarchyTable]
34 Вызывает GEditor->BeginTransaction(LOCTEXT("SetFloatValue", "Set Float Value"))
35 Вызывает HierarchyTable->Modify()
```

<a id="sym-213210"></a>

## FHierarchyTableColumn_Float::CreateEntryWidget::__anon401bb00d0502

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/FloatColumn.cpp, строка 38 · function

```
FHierarchyTableColumn_Float::CreateEntryWidget::__anon401bb00d0502(float)
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — []
39 Вызывает GEditor->EndTransaction()
```

<a id="sym-213211"></a>

## FHierarchyTableColumn_Float::GetColumnId

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/FloatColumn.h, строка 12 · function

```
FName FHierarchyTableColumn_Float::GetColumnId() const
```

Возвращает результат FName с аргументами "Float". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–12

```
12 Возвращает FName("Float")
```

<a id="sym-213212"></a>

## FHierarchyTableColumn_Float::GetColumnLabel

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/FloatColumn.h, строка 13 · function

```
FText FHierarchyTableColumn_Float::GetColumnLabel() const
```

Возвращает результат LOCTEXT с аргументами "FloatLabel", "Float". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–13

```
13 Возвращает LOCTEXT("FloatLabel", "Float")
```

<a id="sym-213213"></a>

## FHierarchyTableColumn_Float::GetColumnSize

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/FloatColumn.h, строка 14 · function

```
float FHierarchyTableColumn_Float::GetColumnSize() const
```

AST · строки 14–14

```
14 Возвращает 1.0f
```

<a id="sym-213214"></a>

## FHierarchyTableColumn_Float::CreateEntryWidget

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/FloatColumn.h, строка 16 · prototype

```
TSharedRef<SWidget> FHierarchyTableColumn_Float::CreateEntryWidget(TObjectPtr<UHierarchyTable> HierarchyTable,int32 EntryIndex)
```

[Разбор связанной реализации](symbols-0214.md#sym-213205)

<a id="sym-213215"></a>

## FHierarchyTableColumn_Float::CreateHeaderWidget

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/FloatColumn.h, строка 17 · prototype

```
TSharedRef<SWidget> FHierarchyTableColumn_Float::CreateHeaderWidget()
```

[Разбор связанной реализации](symbols-0214.md#sym-213204)

<a id="sym-213216"></a>

## FHierarchyTableEditorModule::StartupModule

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierachyTableEditorModule.cpp, строка 11 · function

```
void FHierarchyTableEditorModule::StartupModule()
```

AST · строки 11–21

```
13 Вызывает BuiltinTableTypes.Add(FHierarchyTable_TableType_Default::StaticStruct())
14 Вызывает RegisterTableType(FHierarchyTable_TableType_Default::StaticStruct(), UHierarchyTable_TableTypeHandler_Default::StaticClass())
16 Вызывает BuiltinElementTypes.Add(FHierarchyTable_ElementType_Float::StaticStruct())
17 Вызывает RegisterElementTypeEditorColumns(FHierarchyTable_ElementType_Float::StaticStruct(), { MakeShared<FHierarchyTableColumn_Float>(), })
```

<a id="sym-213217"></a>

## FHierarchyTableEditorModule::ShutdownModule

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierachyTableEditorModule.cpp, строка 23 · function

```
void FHierarchyTableEditorModule::ShutdownModule()
```

AST · строки 23–40

```
25 Перебор — for (TWeakObjectPtr<UScriptStruct> WeakPtr : BuiltinTableTypes)
27   Если (const UScriptStruct* StructPtr = WeakPtr.Get())
29     Вызывает UnregisterTableType(StructPtr)
33 Перебор — for (TWeakObjectPtr<UScriptStruct> WeakPtr : BuiltinElementTypes)
35   Если (const UScriptStruct* StructPtr = WeakPtr.Get())
37     Вызывает UnregisterElementTypeEditorColumns(StructPtr)
```

<a id="sym-213218"></a>

## FHierarchyTableEditorModule::RegisterTableType

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierachyTableEditorModule.cpp, строка 42 · function

```
void FHierarchyTableEditorModule::RegisterTableType(const UScriptStruct * TableType,const UClass * Handler)
```

Передаёт управление TableHandlers.Add с аргументами TableType, Handler. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает TableHandlers.Add(TableType, Handler)
```

<a id="sym-213219"></a>

## FHierarchyTableEditorModule::UnregisterTableType

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierachyTableEditorModule.cpp, строка 47 · function

```
void FHierarchyTableEditorModule::UnregisterTableType(const UScriptStruct * TableType)
```

Передаёт управление TableHandlers.Remove с аргументами TableType. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает TableHandlers.Remove(TableType)
```

<a id="sym-213220"></a>

## FHierarchyTableEditorModule::CreateTableHandler

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierachyTableEditorModule.cpp, строка 52 · function

```
const TObjectPtr<UHierarchyTable_TableTypeHandler> FHierarchyTableEditorModule::CreateTableHandler(const TObjectPtr<UHierarchyTable> HierarchyTable)
```

AST · строки 52–63

```
54 Объявляет — const UClass** Result = TableHandlers.Find(HierarchyTable->GetTableMetadataStruct());
55 Если (Result)
57   Объявляет — TObjectPtr<UHierarchyTable_TableTypeHandler> Handler = NewObject<UHierarchyTable_TableTypeHandler>((UObject*)GetTransientPackage(), *Result);
58   Вызывает Handler->SetHierarchyTable(HierarchyTable)
60   Возвращает Handler
62 Возвращает nullptr
```

<a id="sym-213221"></a>

## FHierarchyTableEditorModule::CreateTableHandler

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierachyTableEditorModule.cpp, строка 65 · function

```
const TObjectPtr<UHierarchyTable_TableTypeHandler> FHierarchyTableEditorModule::CreateTableHandler(const TObjectPtr<const UScriptStruct> TableType)
```

AST · строки 65–73

```
67 Объявляет — const UClass** Result = TableHandlers.Find(TableType);
68 Если (Result)
70   Возвращает NewObject<UHierarchyTable_TableTypeHandler>((UObject*)GetTransientPackage(), *Result)
72 Возвращает nullptr
```

<a id="sym-213222"></a>

## FHierarchyTableEditorModule::RegisterElementTypeEditorColumns

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierachyTableEditorModule.cpp, строка 75 · function

```
void FHierarchyTableEditorModule::RegisterElementTypeEditorColumns(const UScriptStruct * ElementType,const TArray<TSharedPtr<IHierarchyTableColumn>> Columns)
```

Передаёт управление EditorColumns.Add с аргументами ElementType, Columns. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает EditorColumns.Add(ElementType, Columns)
```

<a id="sym-213223"></a>

## FHierarchyTableEditorModule::UnregisterElementTypeEditorColumns

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierachyTableEditorModule.cpp, строка 80 · function

```
void FHierarchyTableEditorModule::UnregisterElementTypeEditorColumns(const UScriptStruct * ElementType)
```

Передаёт управление EditorColumns.Remove с аргументами ElementType. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает EditorColumns.Remove(ElementType)
```

<a id="sym-213224"></a>

## FHierarchyTableEditorModule::GetElementTypeEditorColumns

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierachyTableEditorModule.cpp, строка 85 · function

```
TArray<TSharedPtr<IHierarchyTableColumn>> FHierarchyTableEditorModule::GetElementTypeEditorColumns(const TObjectPtr<const UHierarchyTable> HierarchyTable)
```

AST · строки 85–95

```
87 Объявляет — const TArray<TSharedPtr<IHierarchyTableColumn>>* Result = EditorColumns.Find(HierarchyTable->GetElementType());
89 Если (Result)
91   Возвращает *Result
94 Возвращает TArray<TSharedPtr<IHierarchyTableColumn>>()
```

<a id="sym-213225"></a>

## FHierarchyTableEditorModule::CreateHierarchyTableWidget

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierachyTableEditorModule.cpp, строка 97 · function

```
TSharedRef<IHierarchyTable> FHierarchyTableEditorModule::CreateHierarchyTableWidget(const TObjectPtr<UHierarchyTable> HierarchyTable)
```

Возвращает результат SNew с аргументами SHierarchyTable, HierarchyTable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает SNew(SHierarchyTable, HierarchyTable)
```

<a id="sym-213226"></a>

## UAssetDefinition_HierarchyTable::GetAssetDisplayName

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierarchyTableAssetDefinition.cpp, строка 11 · function

```
FText UAssetDefinition_HierarchyTable::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "HierarchyTable", "Hierarchy Table". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает LOCTEXT("HierarchyTable", "Hierarchy Table")
```

<a id="sym-213227"></a>

## UAssetDefinition_HierarchyTable::GetAssetColor

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierarchyTableAssetDefinition.cpp, строка 16 · function

```
FLinearColor UAssetDefinition_HierarchyTable::GetAssetColor() const
```

Возвращает результат FLinearColor с аргументами FColor::Purple. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает FLinearColor(FColor::Purple)
```

<a id="sym-213228"></a>

## UAssetDefinition_HierarchyTable::GetAssetClass

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierarchyTableAssetDefinition.cpp, строка 21 · function

```
TSoftClassPtr<UObject> UAssetDefinition_HierarchyTable::GetAssetClass() const
```

Возвращает результат UHierarchyTable::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает UHierarchyTable::StaticClass()
```

<a id="sym-213229"></a>

## UAssetDefinition_HierarchyTable::OpenAssets

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierarchyTableAssetDefinition.cpp, строка 26 · function

```
EAssetCommandResult UAssetDefinition_HierarchyTable::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 26–35

```
28 Если (OpenArgs.OpenMethod == EAssetOpenMethod::Edit)
30   Объявляет — TArray<UObject*> Assets = OpenArgs.LoadObjects<UObject>();
31   Вызывает MakeShared<FHierarchyTableEditorToolkit>()->InitEditor(Assets)
34 Возвращает EAssetCommandResult::Handled
```

<a id="sym-213230"></a>

## UAssetDefinition_HierarchyTable::GetAssetCategories

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierarchyTableAssetDefinition.cpp, строка 37 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_HierarchyTable::GetAssetCategories() const
```

AST · строки 37–44

```
39 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Misc, LOCTEXT("AssetDefinition_HierarchyTableSubMenu", "Other"), ECategoryMenuType::Section) };
43 Возвращает Categories
```

<a id="sym-213231"></a>

## FHierarchyTableEditorToolkit::InitEditor

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierarchyTableEditorToolkit.cpp, строка 15 · function

```
void FHierarchyTableEditorToolkit::InitEditor(const TArray<UObject * > & InObjects)
```

AST · строки 15–40

```
17 Записывает в HierarchyTable значение CastChecked<UHierarchyTable>(InObjects[0])
19 Объявляет — const TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout("HierarchyTableEditorLayout") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.7f) ->AddTab("HierarchyTableEditorTableTab", ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->AddTab("HierarchyTableEditorDetailsTab", ETabState::OpenedTab) ) );
37 Вызывает FAssetEditorToolkit::InitAssetEditor(EToolkitMode::Standalone, {}, "HierarchyTableEditor", Layout, true, true, InObjects)
39 Вызывает ExtendToolbar()
```

<a id="sym-213232"></a>

## FHierarchyTableEditorToolkit::RegisterTabSpawners

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierarchyTableEditorToolkit.cpp, строка 42 · function

```
void FHierarchyTableEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 42–78

```
44 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
46 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("HierarchyTableEditor", "Hierarchy Table Editor"))
50 Вызывает InTabManager->RegisterTabSpawner("HierarchyTableEditorTableTab", FOnSpawnTab::CreateLambda([this](const FSpawnTabArgs&) { return SNew(SDockTab) [ SAssignNew(HierarchyTableWidget, SHierarchyTable, HierarchyTable) ]; })) .SetDisplayName(LOCTEXT("HierarchyTable", "Hierarchy Table")) .SetGroup(WorkspaceMenuCategory.ToSharedRef())
63 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
64 Объявляет — FDetailsViewArgs DetailsViewArgs;
65 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
66 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
67 Вызывает DetailsView->SetObjects(TArray<UObject*>{ HierarchyTable })
68 Вызывает InTabManager->RegisterTabSpawner("HierarchyTableEditorDetailsTab", FOnSpawnTab::CreateLambda([=](const FSpawnTabArgs&) { return SNew(SDockTab) [ DetailsView ]; })) .SetDisplayName(INVTEXT("Details")) .SetGroup(WorkspaceMenuCategory.ToSharedRef())
```

<a id="sym-213233"></a>

## FHierarchyTableEditorToolkit::RegisterTabSpawners::__anon9ce3de9d0102

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierarchyTableEditorToolkit.cpp, строка 51 · function

```
FHierarchyTableEditorToolkit::RegisterTabSpawners::__anon9ce3de9d0102(const FSpawnTabArgs&)
```

Лямбда AST · строки 51–56

```
50 Захват лямбды — [this]
52 Возвращает SNew(SDockTab) [ SAssignNew(HierarchyTableWidget, SHierarchyTable, HierarchyTable) ]
```

<a id="sym-213234"></a>

## FHierarchyTableEditorToolkit::RegisterTabSpawners::__anon9ce3de9d0202

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierarchyTableEditorToolkit.cpp, строка 69 · function

```
FHierarchyTableEditorToolkit::RegisterTabSpawners::__anon9ce3de9d0202(const FSpawnTabArgs&)
```

Лямбда AST · строки 69–74

```
68 Захват лямбды — [=]
70 Возвращает SNew(SDockTab) [ DetailsView ]
```

<a id="sym-213235"></a>

## FHierarchyTableEditorToolkit::UnregisterTabSpawners

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierarchyTableEditorToolkit.cpp, строка 80 · function

```
void FHierarchyTableEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 80–85

```
82 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
83 Вызывает InTabManager->UnregisterTabSpawner("HierarchyTableEditorTableTab")
84 Вызывает InTabManager->UnregisterTabSpawner("HierarchyTableEditorDetailsTab")
```

<a id="sym-213236"></a>

## FHierarchyTableEditorToolkit::ExtendToolbar

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierarchyTableEditorToolkit.cpp, строка 87 · function

```
void FHierarchyTableEditorToolkit::ExtendToolbar()
```

AST · строки 87–103

```
89 Объявляет — FHierarchyTableEditorModule& HierarchyTableModule = FModuleManager::GetModuleChecked<FHierarchyTableEditorModule>("HierarchyTableEditor");
90 Объявляет — const TObjectPtr<UHierarchyTable_TableTypeHandler> Handler = HierarchyTableModule.CreateTableHandler(HierarchyTable);
91 Если (!ensure(Handler))
93   Завершает вызов без значения
96 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
98 Объявляет — FName ParentName;
99 Объявляет — static const FName MenuName = GetToolMenuToolbarName(ParentName);
101 Объявляет — UToolMenu* ToolMenu = UToolMenus::Get()->ExtendMenu(MenuName);
102 Вызывает Handler->ExtendToolbar(ToolMenu, *HierarchyTableWidget)
```

<a id="sym-213237"></a>

## FHierarchyTableEditorToolkit::HandleOnEntryAdded

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierarchyTableEditorToolkit.cpp, строка 105 · function

```
void FHierarchyTableEditorToolkit::HandleOnEntryAdded(const int32 EntryIndex)
```

AST · строки 105–107

```
106 Пустое тело функции.
```

<a id="sym-213238"></a>

## UHierarchyTableFactory::UHierarchyTableFactory

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierarchyTableFactory.cpp, строка 17 · function

```
UHierarchyTableFactory::UHierarchyTableFactory()
```

AST · строки 17–22

```
19 Записывает в SupportedClass значение UHierarchyTable::StaticClass()
20 Записывает в bCreateNew значение true
21 Записывает в ElementType значение nullptr
```

<a id="sym-213239"></a>

## UHierarchyTableFactory::FactoryCreateNew

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierarchyTableFactory.cpp, строка 24 · function

```
UObject * UHierarchyTableFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 24–37

```
26 Объявляет — TObjectPtr<UHierarchyTable> HierarchyTable = NewObject<UHierarchyTable>(InParent, Class, Name, Flags, Context);
27 Вызывает HierarchyTable->Initialize(TableMetadata, ElementType)
29 Объявляет — FHierarchyTableEditorModule& HierarchyTableModule = FModuleManager::GetModuleChecked<FHierarchyTableEditorModule>("HierarchyTableEditor");
30 Объявляет — const TObjectPtr<UHierarchyTable_TableTypeHandler> TableHandler = HierarchyTableModule.CreateTableHandler(HierarchyTable);
31 Вызывает check(TableHandler)
33 Вызывает TableHandler->SetHierarchyTable(HierarchyTable)
34 Вызывает TableHandler->ConstructHierarchy()
36 Возвращает HierarchyTable
```

<a id="sym-213240"></a>

## UHierarchyTableFactory::ConfigureProperties

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierarchyTableFactory.cpp, строка 39 · function

```
bool UHierarchyTableFactory::ConfigureProperties()
```

AST · строки 39–69

```
42 Объявляет — bool bSuccess = ConfigureTableType();
43 Если (!bSuccess)
45   Возвращает false
50 Объявляет — FHierarchyTableEditorModule& HierarchyTableModule = FModuleManager::GetModuleChecked<FHierarchyTableEditorModule>("HierarchyTableEditor");
51 Объявляет — const UHierarchyTable_TableTypeHandler* TableHandler = HierarchyTableModule.CreateTableHandler(TableMetadata.GetScriptStruct());
52 Вызывает check(TableHandler)
54 Записывает в bSuccess значение TableHandler->FactoryConfigureProperties(TableMetadata)
55 Если (!bSuccess)
57   Возвращает false
62 Записывает в bSuccess значение ConfigureElementType()
63 Если (!bSuccess)
65   Возвращает false
68 Возвращает true
```

<a id="sym-213241"></a>

## UHierarchyTableFactory::ConfigureTableType

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierarchyTableFactory.cpp, строка 71 · function

```
bool UHierarchyTableFactory::ConfigureTableType()
```

AST · строки 71–130

```
73 Объявляет — FStructViewerModule& StructViewerModule = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer");
75 Операция — class FRuleFilter : public IStructViewerFilter { public: FRuleFilter() { } virtual bool IsStructAllowed(const FStructViewerInitializationOptions& InInitOptions, const UScriptStruct* InStruct, TSharedRef<FStructViewerFilterFuncs> InFilterFuncs) override { static const UScriptStruct* BaseStruct = FHierarchyTable_TableType::StaticStruct(); return InStruct != BaseStruct && InStruct->IsChildOf(BaseStruct); } virtual bool IsUnloadedStructAllowed(const FStructViewerInitializationOptions& InInitOptions, const FSoftObjectPath& InStructPath, TSharedRef<FStructViewerFilterFuncs> InFilterFuncs) override { return false; } }
94 Объявляет — static TSharedPtr<FRuleFilter> Filter = MakeShared<FRuleFilter>();
95 Объявляет — FStructViewerInitializationOptions Options;
97 Записывает в Options.StructFilter значение Filter
98 Записывает в Options.Mode значение EStructViewerMode::StructPicker
99 Записывает в Options.DisplayMode значение EStructViewerDisplayMode::ListView
100 Записывает в Options.NameTypeToDisplay значение EStructViewerNameTypeToDisplay::DisplayName
101 Записывает в Options.bShowNoneOption значение false
102 Записывает в Options.bShowUnloadedStructs значение false
103 Записывает в Options.bAllowViewOptions значение false
106 Объявляет — TSharedPtr<class SWindow> PickerWindow;
107 Записывает в PickerWindow значение SAssignNew(PickerWindow, SWindow) .Title(INVTEXT("Pick Type")) .ClientSize(FVector2D(500, 600)) .SupportsMinimize(false) .SupportsMaximize(false) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ StructViewerModule.CreateStructViewer(Options, FOnStructPicked::CreateLambda([&](const UScriptStruct* ChosenStruct) { FInstancedStruct InstancedStruct; InstancedStruct.InitializeAs(ChosenStruct); TableMetadata = InstancedStruct; PickerWindow->RequestDestroyWindow(); })) ] ]
127 Вызывает GEditor->EditorAddModalWindow(PickerWindow.ToSharedRef())
129 Возвращает TableMetadata.IsValid()
```

<a id="sym-213242"></a>

## UHierarchyTableFactory::ConfigureTableType::FRuleFilter::FRuleFilter

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierarchyTableFactory.cpp, строка 78 · function

```
UHierarchyTableFactory::ConfigureTableType::FRuleFilter::FRuleFilter()
```

AST · строки 78–80

```
79 Пустое тело функции.
```

<a id="sym-213243"></a>

## UHierarchyTableFactory::ConfigureTableType::FRuleFilter::IsStructAllowed

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierarchyTableFactory.cpp, строка 82 · function

```
bool UHierarchyTableFactory::ConfigureTableType::FRuleFilter::IsStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const UScriptStruct * InStruct,TSharedRef<FStructViewerFilterFuncs> InFilterFuncs)
```

AST · строки 82–86

```
84 Объявляет — static const UScriptStruct* BaseStruct = FHierarchyTable_TableType::StaticStruct();
85 Возвращает InStruct != BaseStruct && InStruct->IsChildOf(BaseStruct)
```

<a id="sym-213244"></a>

## UHierarchyTableFactory::ConfigureTableType::FRuleFilter::IsUnloadedStructAllowed

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierarchyTableFactory.cpp, строка 88 · function

```
bool UHierarchyTableFactory::ConfigureTableType::FRuleFilter::IsUnloadedStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const FSoftObjectPath & InStructPath,TSharedRef<FStructViewerFilterFuncs> InFilterFuncs)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 88–91

```
90 Возвращает false
```

<a id="sym-213245"></a>

## UHierarchyTableFactory::ConfigureTableType::__anonc7f824c80102

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierarchyTableFactory.cpp, строка 117 · function

```
UHierarchyTableFactory::ConfigureTableType::__anonc7f824c80102(const UScriptStruct* ChosenStruct)
```

Лямбда AST · строки 117–123

```
116 Захват лямбды — [&]
118 Объявляет — FInstancedStruct InstancedStruct;
119 Вызывает InstancedStruct.InitializeAs(ChosenStruct)
121 Записывает в TableMetadata значение InstancedStruct
122 Вызывает PickerWindow->RequestDestroyWindow()
```

<a id="sym-213246"></a>

## UHierarchyTableFactory::ConfigureElementType

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierarchyTableFactory.cpp, строка 132 · function

```
bool UHierarchyTableFactory::ConfigureElementType()
```

AST · строки 132–188

```
134 Объявляет — FStructViewerModule& StructViewerModule = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer");
136 Операция — class FRuleFilter : public IStructViewerFilter { public: FRuleFilter() { } virtual bool IsStructAllowed(const FStructViewerInitializationOptions& InInitOptions, const UScriptStruct* InStruct, TSharedRef<FStructViewerFilterFuncs> InFilterFuncs) override { static const UScriptStruct* BaseStruct = FHierarchyTable_ElementType::StaticStruct(); return InStruct != BaseStruct && InStruct->IsChildOf(BaseStruct); } virtual bool IsUnloadedStructAllowed(const FStructViewerInitializationOptions& InInitOptions, const FSoftObjectPath& InStructPath, TSharedRef<FStructViewerFilterFuncs> InFilterFuncs) override { return false; } }
155 Объявляет — static TSharedPtr<FRuleFilter> Filter = MakeShared<FRuleFilter>();
156 Объявляет — FStructViewerInitializationOptions Options;
158 Записывает в Options.StructFilter значение Filter
159 Записывает в Options.Mode значение EStructViewerMode::StructPicker
160 Записывает в Options.DisplayMode значение EStructViewerDisplayMode::ListView
161 Записывает в Options.NameTypeToDisplay значение EStructViewerNameTypeToDisplay::DisplayName
162 Записывает в Options.bShowNoneOption значение false
163 Записывает в Options.bShowUnloadedStructs значение false
164 Записывает в Options.bAllowViewOptions значение false
167 Объявляет — TSharedPtr<class SWindow> PickerWindow;
168 Записывает в PickerWindow значение SAssignNew(PickerWindow, SWindow) .Title(INVTEXT("Pick Type")) .ClientSize(FVector2D(500, 600)) .SupportsMinimize(false) .SupportsMaximize(false) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ StructViewerModule.CreateStructViewer(Options, FOnStructPicked::CreateLambda([&](const UScriptStruct* ChosenStruct) { ElementType = ChosenStruct; PickerWindow->RequestDestroyWindow(); })) ] ]
185 Вызывает GEditor->EditorAddModalWindow(PickerWindow.ToSharedRef())
187 Возвращает ElementType != nullptr
```

<a id="sym-213247"></a>

## UHierarchyTableFactory::ConfigureElementType::FRuleFilter::FRuleFilter

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierarchyTableFactory.cpp, строка 139 · function

```
UHierarchyTableFactory::ConfigureElementType::FRuleFilter::FRuleFilter()
```

AST · строки 139–141

```
140 Пустое тело функции.
```

<a id="sym-213248"></a>

## UHierarchyTableFactory::ConfigureElementType::FRuleFilter::IsStructAllowed

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierarchyTableFactory.cpp, строка 143 · function

```
bool UHierarchyTableFactory::ConfigureElementType::FRuleFilter::IsStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const UScriptStruct * InStruct,TSharedRef<FStructViewerFilterFuncs> InFilterFuncs)
```

AST · строки 143–147

```
145 Объявляет — static const UScriptStruct* BaseStruct = FHierarchyTable_ElementType::StaticStruct();
146 Возвращает InStruct != BaseStruct && InStruct->IsChildOf(BaseStruct)
```

<a id="sym-213249"></a>

## UHierarchyTableFactory::ConfigureElementType::FRuleFilter::IsUnloadedStructAllowed

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierarchyTableFactory.cpp, строка 149 · function

```
bool UHierarchyTableFactory::ConfigureElementType::FRuleFilter::IsUnloadedStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const FSoftObjectPath & InStructPath,TSharedRef<FStructViewerFilterFuncs> InFilterFuncs)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 149–152

```
151 Возвращает false
```

<a id="sym-213250"></a>

## UHierarchyTableFactory::ConfigureElementType::__anonc7f824c80202

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierarchyTableFactory.cpp, строка 178 · function

```
UHierarchyTableFactory::ConfigureElementType::__anonc7f824c80202(const UScriptStruct* ChosenStruct)
```

Лямбда AST · строки 178–181

```
177 Захват лямбды — [&]
179 Записывает в ElementType значение ChosenStruct
180 Вызывает PickerWindow->RequestDestroyWindow()
```

<a id="sym-213251"></a>

## UHierarchyTable_TableTypeHandler::GetEntryIcon

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierarchyTableTypeHandler.cpp, строка 14 · function

```
FSlateIcon UHierarchyTable_TableTypeHandler::GetEntryIcon(const int32 EntryIndex) const
```

Возвращает результат FSlateIcon без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает FSlateIcon()
```

<a id="sym-213252"></a>

## UHierarchyTable_TableTypeHandler::GetEntryIconColor

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierarchyTableTypeHandler.cpp, строка 19 · function

```
FSlateColor UHierarchyTable_TableTypeHandler::GetEntryIconColor(const int32 EntryIndex) const
```

Возвращает результат FSlateColor::UseForeground без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FSlateColor::UseForeground()
```

<a id="sym-213253"></a>

## UHierarchyTable_TableTypeHandler::RenameEntry

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierarchyTableTypeHandler.cpp, строка 24 · function

```
bool UHierarchyTable_TableTypeHandler::RenameEntry(const int32 EntryIndex,const FName NewName)
```

AST · строки 24–42

```
26 Если (!ensure(CanRenameEntry(EntryIndex)))
28   Возвращает false
31 Если (HierarchyTable->HasIdentifier(NewName))
33   Возвращает false
36 Если (FHierarchyTableEntryData* const Entry = HierarchyTable->GetMutableTableEntry(EntryIndex))
38   Записывает в Entry->Identifier значение NewName
41 Возвращает true
```

<a id="sym-213254"></a>

## UHierarchyTable_TableTypeHandler::RemoveEntry

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/HierarchyTableTypeHandler.cpp, строка 44 · function

```
bool UHierarchyTable_TableTypeHandler::RemoveEntry(const int32 EntryIndex)
```

AST · строки 44–54

```
46 Если (!ensure(CanRemoveEntry(EntryIndex)))
48   Возвращает false
51 Вызывает HierarchyTable->RemoveEntry(EntryIndex)
53 Возвращает true
```

<a id="sym-213255"></a>

## SHierarchyTable::Construct

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.cpp, строка 19 · function

```
void SHierarchyTable::Construct(const FArguments & InArgs,TObjectPtr<UHierarchyTable> InHierarchyTable)
```

AST · строки 19–79

```
21 Объявляет — FHierarchyTableEditorModule& HierarchyTableModule = FModuleManager::GetModuleChecked<FHierarchyTableEditorModule>("HierarchyTableEditor");
23 Записывает в TableHandler значение HierarchyTableModule.CreateTableHandler(InHierarchyTable)
25 Записывает в HierarchyTable значение InHierarchyTable
27 Объявляет — TSharedPtr<SHeaderRow> HeaderRow;
29 Операция — ChildSlot [ SAssignNew(TreeView, STreeView<TSharedPtr<FTreeItem>>) .TreeItemsSource(&RootItems) .OnGenerateRow(this, &SHierarchyTable::TreeView_GenerateItemRow) .OnGetChildren(this, &SHierarchyTable::TreeView_HandleGetChildren) .OnContextMenuOpening(this, &SHierarchyTable::TreeView_HandleContextMenuOpening) .OnItemScrolledIntoView(this, &SHierarchyTable::TreeView_OnItemScrolledIntoView) .HighlightParentNodesForSelection(true) .HeaderRow ( SAssignNew(HeaderRow, SHeaderRow) + SHeaderRow::Column(SHierarchyTable::FColumns::IdentifierId) .FillWidth(0.5f) .DefaultLabel(LOCTEXT("IdentifierLabel", "Identifier")) + SHeaderRow::Column(SHierarchyTable::FColumns::OverrideId) .FixedWidth(24.0f) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Fill) [ SNew(SBox) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("DetailsView.OverrideHere")) ] ] ) ]
63 Объявляет — TArray<TSharedPtr<IHierarchyTableColumn>> ElementTypeColumns = HierarchyTableModule.GetElementTypeEditorColumns(InHierarchyTable);
65 Перебор — for (TSharedPtr<IHierarchyTableColumn> Column : ElementTypeColumns)
67   Вызывает HeaderRow->AddColumn(SHeaderRow::Column(Column->GetColumnId()) .DefaultLabel(Column->GetColumnLabel()) .FillWidth(Column->GetColumnSize() * 0.5f))
72 Вызывает RegenerateTreeViewItems()
75 Перебор — for (TSharedPtr<FTreeItem> TreeItem : GetAllTreeItems())
77   Вызывает TreeView->SetItemExpansion(TreeItem, true)
```

<a id="sym-213256"></a>

## SHierarchyTable::~SHierarchyTable

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.cpp, строка 81 · function

```
SHierarchyTable::~SHierarchyTable()
```

AST · строки 81–83

```
82 Пустое тело функции.
```

<a id="sym-213257"></a>

## SHierarchyTable::GetSelectedEntryIndex

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.cpp, строка 85 · function

```
int32 SHierarchyTable::GetSelectedEntryIndex() const
```

AST · строки 85–96

```
87 Объявляет — TArray<TSharedPtr<FTreeItem>> SelectedItems;
88 Вызывает TreeView->GetSelectedItems(SelectedItems)
90 Если (SelectedItems.Num() > 0)
92   Возвращает SelectedItems[0]->Index
95 Возвращает INDEX_NONE
```

<a id="sym-213258"></a>

## SHierarchyTable::TreeView_HandleGetChildren

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.cpp, строка 98 · function

```
void SHierarchyTable::TreeView_HandleGetChildren(TSharedPtr<FTreeItem> InItem,TArray<TSharedPtr<FTreeItem>> & OutChildren) const
```

Передаёт управление OutChildren.Append с аргументами InItem->Children. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает OutChildren.Append(InItem->Children)
```

<a id="sym-213259"></a>

## SHierarchyTable::TreeView_OnItemScrolledIntoView

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.cpp, строка 103 · function

```
void SHierarchyTable::TreeView_OnItemScrolledIntoView(TSharedPtr<FTreeItem> InItem,const TSharedPtr<ITableRow> & InWidget)
```

AST · строки 103–110

```
105 Если (DeferredRenameRequest.IsValid())
107   Вызывает DeferredRenameRequest->OnRenameRequested.ExecuteIfBound()
108   Вызывает DeferredRenameRequest.Reset()
```

<a id="sym-213260"></a>

## SHierarchyTable::TreeView_GenerateItemRow

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.cpp, строка 112 · function

```
TSharedRef<ITableRow> SHierarchyTable::TreeView_GenerateItemRow(TSharedPtr<SHierarchyTable::FTreeItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 112–122

```
114 Возвращает SNew(SHierarchyTableRow, OwnerTable, SharedThis(this), Item) .OnRenamed_Lambda([this, Item](const FName NewName) { const FScopedTransaction Transaction(LOCTEXT("RenameEntry_Transaction", "Rename Entry")); HierarchyTable->Modify(); return TableHandler->RenameEntry(Item->Index, NewName); })
```

<a id="sym-213261"></a>

## SHierarchyTable::TreeView_GenerateItemRow::__anonb7e1e0c30102

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.cpp, строка 116 · function

```
SHierarchyTable::TreeView_GenerateItemRow::__anonb7e1e0c30102(const FName NewName)
```

Лямбда AST · строки 116–121

```
115 Захват лямбды — [this, Item]
117 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RenameEntry_Transaction", "Rename Entry"));
118 Вызывает HierarchyTable->Modify()
120 Возвращает TableHandler->RenameEntry(Item->Index, NewName)
```

<a id="sym-213262"></a>

## SHierarchyTable::TreeView_HandleContextMenuOpening

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.cpp, строка 124 · function

```
TSharedPtr<SWidget> SHierarchyTable::TreeView_HandleContextMenuOpening()
```

AST · строки 124–180

```
126 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
128 Объявляет — TArray<TSharedPtr<FTreeItem>> SelectedItems;
129 Вызывает TreeView->GetSelectedItems(SelectedItems)
131 Если (SelectedItems.Num() > 0)
133   Вызывает TableHandler->ExtendContextMenu(MenuBuilder, *this)
135   Вызывает MenuBuilder.AddMenuSeparator()
137   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RenameEntry_Label", "Rename"), LOCTEXT("RenameEntry_Tooltip", "Rename the selected entry"), FGenericCommands::Get().Rename->GetIcon(), FUIAction( FExecuteAction::CreateLambda([this, SelectedItems]() { SelectedItems[0]->OnRenameRequested.ExecuteIfBound(); } ), FCanExecuteAction::CreateLambda([this, SelectedItems]() { return TableHandler->CanRenameEntry(SelectedItems[0]->Index); } ) ))
154   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RemoveEntry_Label", "Remove"), LOCTEXT("RemoveEntry_Tooltip", "Remove the selected entry"), FGenericCommands::Get().Delete->GetIcon(), FUIAction( FExecuteAction::CreateLambda([this, SelectedItems]() { const FScopedTransaction Transaction(LOCTEXT("RemoveEntry_Transaction", "Remove Entry")); HierarchyTable->Modify(); const bool bSuccess = TableHandler->RemoveEntry(SelectedItems[0]->Index); if (ensure(bSuccess)) { RegenerateTreeViewItems(); } } ), FCanExecuteAction::CreateLambda([this, SelectedItems]() { return TableHandler->CanRemoveEntry(SelectedItems[0]->Index); } ) ))
179 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-213263"></a>

## SHierarchyTable::TreeView_HandleContextMenuOpening::__anonb7e1e0c30202

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.cpp, строка 143 · function

```
SHierarchyTable::TreeView_HandleContextMenuOpening::__anonb7e1e0c30202()
```

Лямбда AST · строки 143–145

```
142 Захват лямбды — [this, SelectedItems]
144 Вызывает SelectedItems[0]->OnRenameRequested.ExecuteIfBound()
```

<a id="sym-213264"></a>

## SHierarchyTable::TreeView_HandleContextMenuOpening::__anonb7e1e0c30302

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.cpp, строка 148 · function

```
SHierarchyTable::TreeView_HandleContextMenuOpening::__anonb7e1e0c30302()
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — [this, SelectedItems]
149 Возвращает TableHandler->CanRenameEntry(SelectedItems[0]->Index)
```

<a id="sym-213265"></a>

## SHierarchyTable::TreeView_HandleContextMenuOpening::__anonb7e1e0c30402

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.cpp, строка 160 · function

```
SHierarchyTable::TreeView_HandleContextMenuOpening::__anonb7e1e0c30402()
```

Лямбда AST · строки 160–169

```
159 Захват лямбды — [this, SelectedItems]
161 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveEntry_Transaction", "Remove Entry"));
162 Вызывает HierarchyTable->Modify()
164 Объявляет — const bool bSuccess = TableHandler->RemoveEntry(SelectedItems[0]->Index);
165 Если (ensure(bSuccess))
167   Вызывает RegenerateTreeViewItems()
```

<a id="sym-213266"></a>

## SHierarchyTable::TreeView_HandleContextMenuOpening::__anonb7e1e0c30502

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.cpp, строка 172 · function

```
SHierarchyTable::TreeView_HandleContextMenuOpening::__anonb7e1e0c30502()
```

Лямбда AST · строки 172–174

```
171 Захват лямбды — [this, SelectedItems]
173 Возвращает TableHandler->CanRemoveEntry(SelectedItems[0]->Index)
```

<a id="sym-213267"></a>

## SHierarchyTable::GetAllTreeItems

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.cpp, строка 182 · function

```
TArray<TSharedPtr<SHierarchyTable::FTreeItem>> SHierarchyTable::GetAllTreeItems()
```

AST · строки 182–193

```
184 Объявляет — TArray<TSharedPtr<SHierarchyTable::FTreeItem>> AllItems;
185 Вызывает AllItems.Append(RootItems)
187 Цикл — for (int32 Index = 0; Index < AllItems.Num(); ++Index)
189   Вызывает AllItems.Append(AllItems[Index]->Children)
192 Возвращает AllItems
```

<a id="sym-213268"></a>

## SHierarchyTable::RegenerateTreeViewItems

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.cpp, строка 195 · function

```
void SHierarchyTable::RegenerateTreeViewItems()
```

AST · строки 195–257

```
198 Объявляет — TSet<FName> ExpandedAttributeNames;
200 Перебор — for (TSharedPtr<FTreeItem> TreeItem : GetAllTreeItems())
202   Если (TreeView->IsItemExpanded(TreeItem))
204     Вызывает ExpandedAttributeNames.Add(TreeItem->Name)
211 Вызывает RootItems.Reset()
213 Объявляет — TMap<FName, TSharedPtr<FTreeItem>> ItemMap;
215 Объявляет — const TArray<FHierarchyTableEntryData>& TableData = HierarchyTable->GetTableData();
217 Цикл — for (int32 EntryIndex = 0; EntryIndex < TableData.Num(); ++EntryIndex)
219   Объявляет — const FHierarchyTableEntryData& Entry = TableData[EntryIndex];
221   Объявляет — TSharedPtr<FTreeItem> Item = MakeShared<FTreeItem>();
222   Записывает в Item->Name значение Entry.Identifier
223   Записывает в Item->Index значение EntryIndex
225   Если (Entry.Parent == INDEX_NONE)
227     Вызывает RootItems.Add(Item)
229   Иначе
231     Объявляет — const FHierarchyTableEntryData* ParentEntry = HierarchyTable->GetTableEntry(Entry.Parent);
232     Вызывает check(ParentEntry)
234     Объявляет — const TSharedPtr<FTreeItem>* ParentTreeItem = ItemMap.Find(ParentEntry->Identifier);
235     Вызывает check(ParentTreeItem)
237     Вызывает (*ParentTreeItem)->Children.Add(Item)
240   Вызывает ItemMap.Add(Item->Name, Item)
246 Вызывает check(TreeView)
247 Вызывает TreeView->RebuildList()
249 Перебор — for (TSharedPtr<FTreeItem> TreeItem : GetAllTreeItems())
251   Если (ExpandedAttributeNames.Contains(TreeItem->Name))
253     Вызывает TreeView->SetItemExpansion(TreeItem, true)
```

<a id="sym-213269"></a>

## SHierarchyTable::PostUndo

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.cpp, строка 259 · function

```
void SHierarchyTable::PostUndo(bool bSuccess)
```

Передаёт управление RegenerateTreeViewItems без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 259–262

```
261 Вызывает RegenerateTreeViewItems()
```

<a id="sym-213270"></a>

## SHierarchyTable::PostRedo

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.cpp, строка 264 · function

```
void SHierarchyTable::PostRedo(bool bSuccess)
```

Передаёт управление RegenerateTreeViewItems без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 264–267

```
266 Вызывает RegenerateTreeViewItems()
```

<a id="sym-213271"></a>

## SHierarchyTable::AddReferencedObjects

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.cpp, строка 269 · function

```
void SHierarchyTable::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 269–273

```
271 Вызывает Collector.AddReferencedObject(HierarchyTable)
272 Вызывает Collector.AddReferencedObject(TableHandler)
```

<a id="sym-213272"></a>

## SHierarchyTable::GetReferencerName

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.cpp, строка 276 · function

```
FString SHierarchyTable::GetReferencerName() const
```

AST · строки 276–279

```
278 Возвращает FString(TEXT("SHierarchyTable"))
```

<a id="sym-213273"></a>

## SHierarchyTable::Tick

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.cpp, строка 281 · function

```
void SHierarchyTable::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 281–288

```
283 Если (HierarchyTable->GetHierarchyGuid() != TableHierarchyGuid)
285   Записывает в TableHierarchyGuid значение HierarchyTable->GetHierarchyGuid()
286   Вызывает RegenerateTreeViewItems()
```

<a id="sym-213274"></a>

## SHierarchyTable::SLATE_BEGIN_ARGS

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.h, строка 22 · function

```
SHierarchyTable::SLATE_BEGIN_ARGS(SHierarchyTable)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-213275"></a>

## SHierarchyTable::FTreeItem::DECLARE_DELEGATE

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.h, строка 37 · prototype

```
SHierarchyTable::FTreeItem::DECLARE_DELEGATE(FOnRenameRequested)
```

Явное объявление · строки 37–37

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRenameRequested). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-213276"></a>

## SHierarchyTable::Construct

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.h, строка 41 · prototype

```
void SHierarchyTable::Construct(const FArguments & InArgs,TObjectPtr<UHierarchyTable> InHierarchyTable)
```

[Разбор связанной реализации](symbols-0214.md#sym-213255)

<a id="sym-213277"></a>

## SHierarchyTable::~SHierarchyTable

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.h, строка 42 · prototype

```
SHierarchyTable::~SHierarchyTable()
```

[Разбор связанной реализации](symbols-0214.md#sym-213256)

<a id="sym-213278"></a>

## SHierarchyTable::Tick

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.h, строка 45 · prototype

```
void SHierarchyTable::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0214.md#sym-213273)

Комментарий исходника

```
SCompoundWidget
```

<a id="sym-213279"></a>

## SHierarchyTable::GetSelectedEntryIndex

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.h, строка 48 · prototype

```
int32 SHierarchyTable::GetSelectedEntryIndex() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213257)

Комментарий исходника

```
IHierarchyTable
```

<a id="sym-213280"></a>

## SHierarchyTable::PostUndo

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.h, строка 51 · prototype

```
void SHierarchyTable::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0214.md#sym-213269)

Комментарий исходника

```
FSelfRegisteringEditorUndoClient
```

<a id="sym-213281"></a>

## SHierarchyTable::PostRedo

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.h, строка 52 · prototype

```
void SHierarchyTable::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0214.md#sym-213270)

<a id="sym-213282"></a>

## SHierarchyTable::AddReferencedObjects

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.h, строка 55 · prototype

```
void SHierarchyTable::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0214.md#sym-213271)

Комментарий исходника

```
FGCObject
```

<a id="sym-213283"></a>

## SHierarchyTable::GetReferencerName

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.h, строка 56 · prototype

```
FString SHierarchyTable::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213272)

<a id="sym-213284"></a>

## SHierarchyTable::TreeView_HandleGetChildren

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.h, строка 59 · prototype

```
void SHierarchyTable::TreeView_HandleGetChildren(TSharedPtr<FTreeItem> InItem,TArray<TSharedPtr<FTreeItem>> & OutChildren) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213258)

<a id="sym-213285"></a>

## SHierarchyTable::TreeView_OnItemScrolledIntoView

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.h, строка 61 · prototype

```
void SHierarchyTable::TreeView_OnItemScrolledIntoView(TSharedPtr<FTreeItem> InItem,const TSharedPtr<ITableRow> & InWidget)
```

[Разбор связанной реализации](symbols-0214.md#sym-213259)

<a id="sym-213286"></a>

## SHierarchyTable::TreeView_GenerateItemRow

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.h, строка 63 · prototype

```
TSharedRef<ITableRow> SHierarchyTable::TreeView_GenerateItemRow(TSharedPtr<FTreeItem> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-213287"></a>

## SHierarchyTable::TreeView_HandleContextMenuOpening

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.h, строка 65 · prototype

```
TSharedPtr<SWidget> SHierarchyTable::TreeView_HandleContextMenuOpening()
```

[Разбор связанной реализации](symbols-0214.md#sym-213262)

<a id="sym-213288"></a>

## SHierarchyTable::GetAllTreeItems

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.h, строка 68 · prototype

```
TArray<TSharedPtr<FTreeItem>> SHierarchyTable::GetAllTreeItems()
```

Реализация для этой записи пока не установлена.

<a id="sym-213289"></a>

## SHierarchyTable::RegenerateTreeViewItems

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTable.h, строка 70 · prototype

```
void SHierarchyTable::RegenerateTreeViewItems()
```

[Разбор связанной реализации](symbols-0214.md#sym-213268)

<a id="sym-213290"></a>

## SHierarchyTableRow::OnDragDetected

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTableRow.cpp, строка 15 · function

```
FReply SHierarchyTableRow::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает FReply::Unhandled()
```

<a id="sym-213291"></a>

## SHierarchyTableRow::OnCanAcceptDrop

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTableRow.cpp, строка 20 · function

```
TOptional<EItemDropZone> SHierarchyTableRow::OnCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<SHierarchyTable::FTreeItem> TargetItem)
```

AST · строки 20–25

```
22 Объявляет — TOptional<EItemDropZone> ReturnedDropZone;
24 Возвращает ReturnedDropZone
```

<a id="sym-213292"></a>

## SHierarchyTableRow::OnAcceptDrop

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTableRow.cpp, строка 27 · function

```
FReply SHierarchyTableRow::OnAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<SHierarchyTable::FTreeItem> TargetItem)
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает FReply::Handled()
```

<a id="sym-213293"></a>

## SHierarchyTableRow::Construct

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTableRow.cpp, строка 32 · function

```
void SHierarchyTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,TSharedPtr<SHierarchyTable> InHierarchyTableWidget,TSharedPtr<SHierarchyTable::FTreeItem> InTreeItem)
```

AST · строки 32–47

```
34 Записывает в HierarchyTableWidget значение InHierarchyTableWidget
35 Записывает в TreeItem значение InTreeItem
37 Записывает в OnRenamed значение InArgs._OnRenamed
38 Записывает в OnReparented значение InArgs._OnReparented
40 Вызывает FSuperRowType::Construct( FSuperRowType::FArguments() .Style( FAppStyle::Get(), "TableView.AlternatingRow" ) .OnDragDetected(this, &SHierarchyTableRow::OnDragDetected) .OnCanAcceptDrop(this, &SHierarchyTableRow::OnCanAcceptDrop) .OnAcceptDrop(this, &SHierarchyTableRow::OnAcceptDrop), InOwnerTableView)
```

<a id="sym-213294"></a>

## SHierarchyTableRow::OnCommitRename

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTableRow.cpp, строка 49 · function

```
void SHierarchyTableRow::OnCommitRename(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 49–62

```
51 Объявляет — const FName OldName = TreeItem->Name;
52 Объявляет — const FName NewName = FName(InText.ToString());
54 Если (OnRenamed.IsBound())
56   Объявляет — const bool bSuccess = OnRenamed.Execute(NewName);
57   Если (bSuccess)
59     Записывает в TreeItem->Name значение NewName
```

<a id="sym-213295"></a>

## SHierarchyTableRow::GenerateWidgetForColumn

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTableRow.cpp, строка 64 · function

```
TSharedRef<SWidget> SHierarchyTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 64–184

```
66 Если (ColumnName == SHierarchyTable::FColumns::IdentifierId)
68   Объявляет — TSharedPtr<SInlineEditableTextBlock> InlineWidget;
70   Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) .ShouldDrawWires(true) ] + SHorizontalBox::Slot() .Padding(2.0f, 2.0f, 4.0f, 2.0f) .AutoWidth() [ SNew(SImage) .Image(HierarchyTableWidget->TableHandler->GetEntryIcon(TreeItem->Index).GetSmallIcon()) .ColorAndOpacity(HierarchyTableWidget->TableHandler->GetEntryIconColor(TreeItem->Index)) ] + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(InlineWidget, SInlineEditableTextBlock) .Text_Lambda([this]() { return FText::FromName(TreeItem->Name); }) .OnVerifyTextChanged_Lambda([this](const FText& InNewText, FText& OutErrorMessage) -> bool { if (InNewText.IsEmpty()) { OutErrorMessage = LOCTEXT("AttributeNameEmpty", "Name can't be empty."); return false; } const FName CurrentName = HierarchyTableWidget->HierarchyTable->GetTableEntry(TreeItem->Index)->Identifier; if (HierarchyTableWidget->HierarchyTable->HasIdentifier(FName(InNewText.ToString())) && !InNewText.EqualTo(FText::FromName(CurrentName))) { OutErrorMessage = LOCTEXT("AttributeNameExists", "Name already exists in the hierarchy."); return false; } return true; }) .OnTextCommitted(this, &SHierarchyTableRow::OnCommitRename) ];
114   Вызывает TreeItem->OnRenameRequested.BindSP(InlineWidget.Get(), &SInlineEditableTextBlock::EnterEditingMode)
116   Возвращает HorizontalBox
119 Если (ColumnName == SHierarchyTable::FColumns::OverrideId)
121   Объявляет — const bool bHasParent = HierarchyTableWidget->HierarchyTable->GetTableEntry(TreeItem->Index)->HasParent();
123   Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .IsEnabled(bHasParent) .OnClicked_Lambda([this]() { const FScopedTransaction Transaction(LOCTEXT("ToggleOverride", "Toggle Override")); HierarchyTableWidget->HierarchyTable->Modify(); // TODO: Update API to avoid having to manually regenerate guid HierarchyTableWidget->HierarchyTable->GetMutableTableEntry(TreeItem->Index)->ToggleOverridden(); HierarchyTableWidget->HierarchyTable->RegenerateEntriesGuid(); return FReply::Handled(); }) .ContentPadding(2.0f) [ SNew(SImage) .Image_Lambda([this]() { const FHierarchyTableEntryData* const EntryData = HierarchyTableWidget->HierarchyTable->GetTableEntry(TreeItem->Index); const bool bHasOverriddenChildren = EntryData->HasOverriddenChildren(); if (EntryData->IsOverridden()) { if (bHasOverriddenChildren) { return FAppStyle::GetBrush(TEXT("DetailsView.OverrideHereInside")); } else { return FAppStyle::GetBrush(TEXT("DetailsView.OverrideHere")); } } else { if (bHasOverriddenChildren) { return FAppStyle::GetBrush(TEXT("DetailsView.OverrideInside")); } else { return FAppStyle::GetBrush(TEXT("DetailsView.OverrideNone")); } } }) .ColorAndOpacity(FSlateColor::UseForeground()) ]
172 Объявляет — FHierarchyTableEditorModule& HierarchyTableModule = FModuleManager::GetModuleChecked<FHierarchyTableEditorModule>("HierarchyTableEditor");
173 Объявляет — const TArray<TSharedPtr<IHierarchyTableColumn>> Columns = HierarchyTableModule.GetElementTypeEditorColumns(HierarchyTableWidget->HierarchyTable);
175 Перебор — for (TSharedPtr<IHierarchyTableColumn> Column : Columns)
177   Если (ColumnName == Column->GetColumnId())
179     Возвращает Column->CreateEntryWidget(HierarchyTableWidget->HierarchyTable, TreeItem->Index)
183 Возвращает SNullWidget::NullWidget
```

<a id="sym-213296"></a>

## SHierarchyTableRow::GenerateWidgetForColumn::__anon230b6f1b0102

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTableRow.cpp, строка 90 · function

```
SHierarchyTableRow::GenerateWidgetForColumn::__anon230b6f1b0102()
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — [this]
91 Возвращает FText::FromName(TreeItem->Name)
```

<a id="sym-213297"></a>

## SHierarchyTableRow::GenerateWidgetForColumn::__anon230b6f1b0202

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTableRow.cpp, строка 94 · function

```
bool SHierarchyTableRow::GenerateWidgetForColumn::__anon230b6f1b0202(const FText& InNewText, FText& OutErrorMessage)
```

Лямбда AST · строки 94–110

```
93 Захват лямбды — [this]
95 Если (InNewText.IsEmpty())
97   Записывает в OutErrorMessage значение LOCTEXT("AttributeNameEmpty", "Name can't be empty.")
98   Возвращает false
101 Объявляет — const FName CurrentName = HierarchyTableWidget->HierarchyTable->GetTableEntry(TreeItem->Index)->Identifier;
103 Если (HierarchyTableWidget->HierarchyTable->HasIdentifier(FName(InNewText.ToString())) && !InNewText.EqualTo(FText::FromName(CurrentName)))
105   Записывает в OutErrorMessage значение LOCTEXT("AttributeNameExists", "Name already exists in the hierarchy.")
106   Возвращает false
109 Возвращает true
```

<a id="sym-213298"></a>

## SHierarchyTableRow::GenerateWidgetForColumn::__anon230b6f1b0302

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTableRow.cpp, строка 127 · function

```
SHierarchyTableRow::GenerateWidgetForColumn::__anon230b6f1b0302()
```

Лямбда AST · строки 127–136

```
126 Захват лямбды — [this]
128 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ToggleOverride", "Toggle Override"));
129 Вызывает HierarchyTableWidget->HierarchyTable->Modify()
132 Вызывает HierarchyTableWidget->HierarchyTable->GetMutableTableEntry(TreeItem->Index)->ToggleOverridden()
133 Вызывает HierarchyTableWidget->HierarchyTable->RegenerateEntriesGuid()
135 Возвращает FReply::Handled()
```

<a id="sym-213299"></a>

## SHierarchyTableRow::GenerateWidgetForColumn::__anon230b6f1b0402

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTableRow.cpp, строка 141 · function

```
SHierarchyTableRow::GenerateWidgetForColumn::__anon230b6f1b0402()
```

Лямбда AST · строки 141–167

```
140 Захват лямбды — [this]
142 Объявляет — const FHierarchyTableEntryData* const EntryData = HierarchyTableWidget->HierarchyTable->GetTableEntry(TreeItem->Index);
143 Объявляет — const bool bHasOverriddenChildren = EntryData->HasOverriddenChildren();
145 Если (EntryData->IsOverridden())
147   Если (bHasOverriddenChildren)
149     Возвращает FAppStyle::GetBrush(TEXT("DetailsView.OverrideHereInside"))
151   Иначе
153     Возвращает FAppStyle::GetBrush(TEXT("DetailsView.OverrideHere"))
156 Иначе
158   Если (bHasOverriddenChildren)
160     Возвращает FAppStyle::GetBrush(TEXT("DetailsView.OverrideInside"))
162   Иначе
164     Возвращает FAppStyle::GetBrush(TEXT("DetailsView.OverrideNone"))
```

<a id="sym-213300"></a>

## SHierarchyTableRow::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTableRow.h, строка 14 · prototype

```
SHierarchyTableRow::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnRenamed,FName)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnRenamed,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-213301"></a>

## SHierarchyTableRow::DECLARE_DELEGATE_TwoParams

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTableRow.h, строка 15 · prototype

```
SHierarchyTableRow::DECLARE_DELEGATE_TwoParams(FOnReparented,FName,FName)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnReparented,FName,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-213302"></a>

## SHierarchyTableRow::SLATE_BEGIN_ARGS

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTableRow.h, строка 17 · function

```
SHierarchyTableRow::SLATE_BEGIN_ARGS(SHierarchyTableRow)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-213303"></a>

## SHierarchyTableRow::SLATE_EVENT

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTableRow.h, строка 18 · prototype

```
SHierarchyTableRow::SLATE_EVENT(FOnRenamed,OnRenamed)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-213304"></a>

## SHierarchyTableRow::SLATE_EVENT

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTableRow.h, строка 19 · prototype

```
SHierarchyTableRow::SLATE_EVENT(FOnReparented,OnReparented)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-213305"></a>

## SHierarchyTableRow::SLATE_END_ARGS

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTableRow.h, строка 20 · prototype

```
SHierarchyTableRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-213306"></a>

## SHierarchyTableRow::OnCanAcceptDrop

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTableRow.h, строка 24 · prototype

```
TOptional<EItemDropZone> SHierarchyTableRow::OnCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<SHierarchyTable::FTreeItem> TargetItem)
```

[Разбор связанной реализации](symbols-0214.md#sym-213291)

<a id="sym-213307"></a>

## SHierarchyTableRow::OnAcceptDrop

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTableRow.h, строка 26 · prototype

```
FReply SHierarchyTableRow::OnAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<SHierarchyTable::FTreeItem> TargetItem)
```

[Разбор связанной реализации](symbols-0214.md#sym-213292)

<a id="sym-213308"></a>

## SHierarchyTableRow::Construct

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTableRow.h, строка 28 · prototype

```
void SHierarchyTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,TSharedPtr<SHierarchyTable> InHierarchyTableWidget,TSharedPtr<SHierarchyTable::FTreeItem> InTreeItem)
```

[Разбор связанной реализации](symbols-0214.md#sym-213293)

<a id="sym-213309"></a>

## SHierarchyTableRow::OnCommitRename

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTableRow.h, строка 30 · prototype

```
void SHierarchyTableRow::OnCommitRename(const FText & InText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0214.md#sym-213294)

<a id="sym-213310"></a>

## SHierarchyTableRow::GenerateWidgetForColumn

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Private/SHierarchyTableRow.h, строка 32 · prototype

```
TSharedRef<SWidget> SHierarchyTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0214.md#sym-213295)

<a id="sym-213311"></a>

## UAssetDefinition_HierarchyTable::GetAssetDisplayName

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableAssetDefinition.h, строка 16 · prototype

```
FText UAssetDefinition_HierarchyTable::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213226)

Комментарий исходника

```
Begin UAssetDefinition
```

<a id="sym-213312"></a>

## UAssetDefinition_HierarchyTable::GetAssetColor

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableAssetDefinition.h, строка 17 · prototype

```
FLinearColor UAssetDefinition_HierarchyTable::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213227)

<a id="sym-213313"></a>

## UAssetDefinition_HierarchyTable::GetAssetClass

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableAssetDefinition.h, строка 18 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_HierarchyTable::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213228)

<a id="sym-213314"></a>

## UAssetDefinition_HierarchyTable::OpenAssets

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableAssetDefinition.h, строка 19 · prototype

```
EAssetCommandResult UAssetDefinition_HierarchyTable::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213229)

<a id="sym-213315"></a>

## UAssetDefinition_HierarchyTable::GetAssetCategories

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableAssetDefinition.h, строка 20 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_HierarchyTable::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213230)

<a id="sym-213316"></a>

## FHierarchyTableEditorModule::StartupModule

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableEditorModule.h, строка 17 · prototype

```
void FHierarchyTableEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0214.md#sym-213216)

<a id="sym-213317"></a>

## FHierarchyTableEditorModule::ShutdownModule

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableEditorModule.h, строка 19 · prototype

```
void FHierarchyTableEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0214.md#sym-213217)

<a id="sym-213318"></a>

## FHierarchyTableEditorModule::CreateHierarchyTableWidget

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableEditorModule.h, строка 21 · prototype

```
TSharedRef<IHierarchyTable> FHierarchyTableEditorModule::CreateHierarchyTableWidget(const TObjectPtr<UHierarchyTable> HierarchyTable)
```

[Разбор связанной реализации](symbols-0214.md#sym-213225)

<a id="sym-213319"></a>

## FHierarchyTableEditorModule::RegisterTableType

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableEditorModule.h, строка 23 · prototype

```
void FHierarchyTableEditorModule::RegisterTableType(const UScriptStruct * TableType,const UClass * Handler)
```

[Разбор связанной реализации](symbols-0214.md#sym-213218)

<a id="sym-213320"></a>

## FHierarchyTableEditorModule::UnregisterTableType

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableEditorModule.h, строка 25 · prototype

```
void FHierarchyTableEditorModule::UnregisterTableType(const UScriptStruct * TableType)
```

[Разбор связанной реализации](symbols-0214.md#sym-213219)

<a id="sym-213321"></a>

## FHierarchyTableEditorModule::CreateTableHandler

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableEditorModule.h, строка 27 · prototype

```
const TObjectPtr<UHierarchyTable_TableTypeHandler> FHierarchyTableEditorModule::CreateTableHandler(const TObjectPtr<UHierarchyTable> HierarchyTable)
```

[Разбор связанной реализации](symbols-0214.md#sym-213220)

<a id="sym-213322"></a>

## FHierarchyTableEditorModule::CreateTableHandler

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableEditorModule.h, строка 29 · prototype

```
const TObjectPtr<UHierarchyTable_TableTypeHandler> FHierarchyTableEditorModule::CreateTableHandler(const TObjectPtr<const UScriptStruct> TableType)
```

[Разбор связанной реализации](symbols-0214.md#sym-213221)

<a id="sym-213323"></a>

## FHierarchyTableEditorModule::RegisterElementTypeEditorColumns

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableEditorModule.h, строка 31 · prototype

```
void FHierarchyTableEditorModule::RegisterElementTypeEditorColumns(const UScriptStruct * ElementType,const TArray<TSharedPtr<IHierarchyTableColumn>> Columns)
```

[Разбор связанной реализации](symbols-0214.md#sym-213222)

<a id="sym-213324"></a>

## FHierarchyTableEditorModule::UnregisterElementTypeEditorColumns

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableEditorModule.h, строка 33 · prototype

```
void FHierarchyTableEditorModule::UnregisterElementTypeEditorColumns(const UScriptStruct * ElementType)
```

[Разбор связанной реализации](symbols-0214.md#sym-213223)

<a id="sym-213325"></a>

## FHierarchyTableEditorModule::GetElementTypeEditorColumns

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableEditorModule.h, строка 35 · prototype

```
TArray<TSharedPtr<IHierarchyTableColumn>> FHierarchyTableEditorModule::GetElementTypeEditorColumns(const TObjectPtr<const UHierarchyTable> HierarchyTable)
```

[Разбор связанной реализации](symbols-0214.md#sym-213224)

<a id="sym-213326"></a>

## FHierarchyTableEditorToolkit::InitEditor

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableEditorToolkit.h, строка 14 · prototype

```
void FHierarchyTableEditorToolkit::InitEditor(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-0214.md#sym-213231)

<a id="sym-213327"></a>

## FHierarchyTableEditorToolkit::RegisterTabSpawners

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableEditorToolkit.h, строка 17 · prototype

```
void FHierarchyTableEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0214.md#sym-213232)

Комментарий исходника

```
Begin FAssetEditorToolkit
```

<a id="sym-213328"></a>

## FHierarchyTableEditorToolkit::UnregisterTabSpawners

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableEditorToolkit.h, строка 18 · prototype

```
void FHierarchyTableEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0214.md#sym-213235)

<a id="sym-213329"></a>

## FHierarchyTableEditorToolkit::GetToolkitFName

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableEditorToolkit.h, строка 20 · function

```
FName FHierarchyTableEditorToolkit::GetToolkitFName() const
```

AST · строки 20–20

```
20 Возвращает "HierarchyTableEditor"
```

<a id="sym-213330"></a>

## FHierarchyTableEditorToolkit::GetBaseToolkitName

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableEditorToolkit.h, строка 21 · function

```
FText FHierarchyTableEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат INVTEXT с аргументами "Hierarchy Table Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает INVTEXT("Hierarchy Table Editor")
```

<a id="sym-213331"></a>

## FHierarchyTableEditorToolkit::GetWorldCentricTabPrefix

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableEditorToolkit.h, строка 22 · function

```
FString FHierarchyTableEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 22–22

```
22 Возвращает "Hierarchy Table "
```

<a id="sym-213332"></a>

## FHierarchyTableEditorToolkit::GetWorldCentricTabColorScale

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableEditorToolkit.h, строка 23 · function

```
FLinearColor FHierarchyTableEditorToolkit::GetWorldCentricTabColorScale() const
```

AST · строки 23–23

```
23 Возвращает {}
```

<a id="sym-213333"></a>

## FHierarchyTableEditorToolkit::ExtendToolbar

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableEditorToolkit.h, строка 26 · prototype

```
void FHierarchyTableEditorToolkit::ExtendToolbar()
```

[Разбор связанной реализации](symbols-0214.md#sym-213236)

<a id="sym-213334"></a>

## FHierarchyTableEditorToolkit::HandleOnEntryAdded

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableEditorToolkit.h, строка 28 · prototype

```
void FHierarchyTableEditorToolkit::HandleOnEntryAdded(const int32 EntryIndex)
```

[Разбор связанной реализации](symbols-0214.md#sym-213237)

<a id="sym-213335"></a>

## UHierarchyTableFactory::UHierarchyTableFactory

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableFactory.h, строка 20 · prototype

```
UHierarchyTableFactory::UHierarchyTableFactory()
```

[Разбор связанной реализации](symbols-0214.md#sym-213238)

<a id="sym-213336"></a>

## UHierarchyTableFactory::FactoryCreateNew

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableFactory.h, строка 23 · prototype

```
UObject * UHierarchyTableFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0214.md#sym-213239)

Комментарий исходника

```
UFactory interface
```

<a id="sym-213337"></a>

## UHierarchyTableFactory::ConfigureProperties

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableFactory.h, строка 24 · prototype

```
bool UHierarchyTableFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0214.md#sym-213240)

<a id="sym-213338"></a>

## UHierarchyTableFactory::ConfigureTableType

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableFactory.h, строка 27 · prototype

```
bool UHierarchyTableFactory::ConfigureTableType()
```

[Разбор связанной реализации](symbols-0214.md#sym-213241)

<a id="sym-213339"></a>

## UHierarchyTableFactory::ConfigureElementType

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableFactory.h, строка 29 · prototype

```
bool UHierarchyTableFactory::ConfigureElementType()
```

[Разбор связанной реализации](symbols-0214.md#sym-213246)

<a id="sym-213340"></a>

## UHierarchyTable_TableTypeHandler::SetHierarchyTable

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableTypeHandler.h, строка 27 · function

```
void UHierarchyTable_TableTypeHandler::SetHierarchyTable(TObjectPtr<UHierarchyTable> InHierarchyTable)
```

Выполняет присваивание HierarchyTable из InHierarchyTable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–27

```
27 Записывает в HierarchyTable значение InHierarchyTable
```

<a id="sym-213341"></a>

## UHierarchyTable_TableTypeHandler::FactoryConfigureProperties

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableTypeHandler.h, строка 30 · function

```
bool UHierarchyTable_TableTypeHandler::FactoryConfigureProperties(FInstancedStruct & TableType) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-213342"></a>

## UHierarchyTable_TableTypeHandler::ExtendToolbar

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableTypeHandler.h, строка 33 · function

```
void UHierarchyTable_TableTypeHandler::ExtendToolbar(UToolMenu * ToolMenu,IHierarchyTable & HierarchyTableView) const
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-213343"></a>

## UHierarchyTable_TableTypeHandler::ExtendContextMenu

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableTypeHandler.h, строка 36 · function

```
void UHierarchyTable_TableTypeHandler::ExtendContextMenu(FMenuBuilder & MenuBuilder,IHierarchyTable & HierarchyTableView) const
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-213344"></a>

## UHierarchyTable_TableTypeHandler::GetEntryIcon

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableTypeHandler.h, строка 39 · prototype

```
UE_API FSlateIcon UHierarchyTable_TableTypeHandler::GetEntryIcon(const int32 EntryIndex) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213251)

Комментарий исходника

```
Override to provide an icon for a particular entry in the table
```

<a id="sym-213345"></a>

## UHierarchyTable_TableTypeHandler::GetEntryIconColor

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableTypeHandler.h, строка 42 · prototype

```
UE_API FSlateColor UHierarchyTable_TableTypeHandler::GetEntryIconColor(const int32 EntryIndex) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213252)

Комментарий исходника

```
Override to provide an icon color for a particular entry in the table
```

<a id="sym-213346"></a>

## UHierarchyTable_TableTypeHandler::ConstructHierarchy

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableTypeHandler.h, строка 45 · function

```
void UHierarchyTable_TableTypeHandler::ConstructHierarchy()
```

Границы Ctags · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-213347"></a>

## UHierarchyTable_TableTypeHandler::CanRenameEntry

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableTypeHandler.h, строка 47 · function

```
bool UHierarchyTable_TableTypeHandler::CanRenameEntry(const int32 EntryIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

<a id="sym-213348"></a>

## UHierarchyTable_TableTypeHandler::RenameEntry

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableTypeHandler.h, строка 48 · prototype

```
UE_API bool UHierarchyTable_TableTypeHandler::RenameEntry(const int32 EntryIndex,const FName NewName)
```

[Разбор связанной реализации](symbols-0214.md#sym-213253)

<a id="sym-213349"></a>

## UHierarchyTable_TableTypeHandler::CanRemoveEntry

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableTypeHandler.h, строка 50 · function

```
bool UHierarchyTable_TableTypeHandler::CanRemoveEntry(const int32 EntryIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–50

```
50 Возвращает false
```

<a id="sym-213350"></a>

## UHierarchyTable_TableTypeHandler::RemoveEntry

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/HierarchyTableTypeHandler.h, строка 51 · prototype

```
UE_API bool UHierarchyTable_TableTypeHandler::RemoveEntry(const int32 EntryIndex)
```

[Разбор связанной реализации](symbols-0214.md#sym-213254)

<a id="sym-213351"></a>

## IHierarchyTable::GetSelectedEntryIndex

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/IHierarchyTable.h, строка 11 · prototype

```
int32 IHierarchyTable::GetSelectedEntryIndex() const
```

Явное объявление · строки 11–11

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-213352"></a>

## IHierarchyTableColumn::GetColumnId

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/IHierarchyTableColumn.h, строка 13 · prototype

```
FName IHierarchyTableColumn::GetColumnId() const
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-213353"></a>

## IHierarchyTableColumn::GetColumnLabel

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/IHierarchyTableColumn.h, строка 14 · prototype

```
FText IHierarchyTableColumn::GetColumnLabel() const
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-213354"></a>

## IHierarchyTableColumn::GetColumnSize

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/IHierarchyTableColumn.h, строка 15 · prototype

```
float IHierarchyTableColumn::GetColumnSize() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-213355"></a>

## IHierarchyTableColumn::CreateEntryWidget

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/IHierarchyTableColumn.h, строка 17 · prototype

```
TSharedRef<SWidget> IHierarchyTableColumn::CreateEntryWidget(TObjectPtr<UHierarchyTable> HierarchyTable,int32 EntryIndex)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-213356"></a>

## IHierarchyTableColumn::CreateHeaderWidget

Plugins/Experimental/Animation/HierarchyTable/Source/Editor/Public/IHierarchyTableColumn.h, строка 19 · prototype

```
TSharedRef<SWidget> IHierarchyTableColumn::CreateHeaderWidget()
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-213357"></a>

## FHierarchyTableRuntimeModule::StartupModule

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Private/HierachyTableRuntimeModule.cpp, строка 6 · function

```
void FHierarchyTableRuntimeModule::StartupModule()
```

AST · строки 6–8

```
7 Пустое тело функции.
```

<a id="sym-213358"></a>

## FHierarchyTableRuntimeModule::ShutdownModule

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Private/HierachyTableRuntimeModule.cpp, строка 10 · function

```
void FHierarchyTableRuntimeModule::ShutdownModule()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-213359"></a>

## UHierarchyTable::UHierarchyTable

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Private/HierarchyTable.cpp, строка 9 · function

```
UHierarchyTable::UHierarchyTable()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-213360"></a>

## FHierarchyTableEntryData::HasOverriddenChildren

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Private/HierarchyTable.cpp, строка 13 · function

```
bool FHierarchyTableEntryData::HasOverriddenChildren() const
```

Возвращает результат IsOverriddenOrHasOverriddenChildren с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает IsOverriddenOrHasOverriddenChildren(false)
```

<a id="sym-213361"></a>

## FHierarchyTableEntryData::IsOverriddenOrHasOverriddenChildren

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Private/HierarchyTable.cpp, строка 18 · function

```
bool FHierarchyTableEntryData::IsOverriddenOrHasOverriddenChildren(const bool bIncludeSelf) const
```

AST · строки 18–35

```
20 Если (bIncludeSelf && IsOverridden())
22   Возвращает true
25 Объявляет — TArray<const FHierarchyTableEntryData*> Children = OwnerTable->GetChildren(*this);
26 Перебор — for (const FHierarchyTableEntryData* Child : Children)
28   Если (Child->IsOverriddenOrHasOverriddenChildren(true))
30     Возвращает true
34 Возвращает false
```

<a id="sym-213362"></a>

## FHierarchyTableEntryData::ToggleOverridden

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Private/HierarchyTable.cpp, строка 37 · function

```
void FHierarchyTableEntryData::ToggleOverridden()
```

AST · строки 37–47

```
39 Если (Payload.IsSet())
41   Вызывает Payload.Reset()
43 Иначе
45   Записывает в Payload значение *GetFromClosestAncestor()
```

<a id="sym-213363"></a>

## FHierarchyTableEntryData::GetPayload

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Private/HierarchyTable.cpp, строка 49 · function

```
const TOptional<FInstancedStruct> & FHierarchyTableEntryData::GetPayload() const
```

Границы Ctags · строки 49–52

```
51 Возвращает Payload
```

<a id="sym-213364"></a>

## FHierarchyTableEntryData::GetActualValue

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Private/HierarchyTable.cpp, строка 54 · function

```
const FInstancedStruct * FHierarchyTableEntryData::GetActualValue() const
```

AST · строки 54–57

```
56 Возвращает IsOverridden() ? Payload.GetPtrOrNull() : GetFromClosestAncestor()
```

<a id="sym-213365"></a>

## FHierarchyTableEntryData::GetClosestAncestor

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Private/HierarchyTable.cpp, строка 59 · function

```
const FHierarchyTableEntryData * FHierarchyTableEntryData::GetClosestAncestor() const
```

AST · строки 59–62

```
61 Возвращает IsOverridden() ? this : OwnerTable->GetTableEntry(Parent)->GetClosestAncestor()
```

<a id="sym-213366"></a>

## FHierarchyTableEntryData::GetFromClosestAncestor

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Private/HierarchyTable.cpp, строка 64 · function

```
const FInstancedStruct * FHierarchyTableEntryData::GetFromClosestAncestor() const
```

AST · строки 64–70

```
66 Вызывает check(Parent != INDEX_NONE)
68 Объявляет — const FHierarchyTableEntryData* const ParentEntry = OwnerTable->GetTableEntry(Parent);
69 Возвращает ParentEntry->GetActualValue()
```

<a id="sym-213367"></a>

## UHierarchyTable::GetChildren

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Private/HierarchyTable.cpp, строка 72 · function

```
TArray<const FHierarchyTableEntryData * > UHierarchyTable::GetChildren(const FHierarchyTableEntryData & Parent) const
```

AST · строки 72–95

```
74 Объявляет — int32 ParentIndex = TableData.IndexOfByPredicate([Parent](const FHierarchyTableEntryData& Candidate) { return Candidate.Identifier == Parent.Identifier; });
79 Если (ParentIndex == INDEX_NONE)
81   Возвращает TArray<const FHierarchyTableEntryData*>()
84 Объявляет — TArray<const FHierarchyTableEntryData*> Children;
86 Перебор — for (const FHierarchyTableEntryData& Entry : TableData)
88   Если (Entry.Parent == ParentIndex)
90     Вызывает Children.Add(&Entry)
94 Возвращает Children
```

<a id="sym-213368"></a>

## UHierarchyTable::GetChildren::__anon175c09ad0102

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Private/HierarchyTable.cpp, строка 75 · function

```
UHierarchyTable::GetChildren::__anon175c09ad0102(const FHierarchyTableEntryData& Candidate)
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — [Parent]
76 Возвращает Candidate.Identifier == Parent.Identifier
```

<a id="sym-213369"></a>

## UHierarchyTable::HasIdentifier

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Private/HierarchyTable.cpp, строка 97 · function

```
bool UHierarchyTable::HasIdentifier(const FName Identifier) const
```

AST · строки 97–103

```
99 Возвращает TableData.ContainsByPredicate([Identifier](const FHierarchyTableEntryData& Entry) { return Entry.Identifier == Identifier; })
```

<a id="sym-213370"></a>

## UHierarchyTable::HasIdentifier::__anon175c09ad0202

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Private/HierarchyTable.cpp, строка 100 · function

```
UHierarchyTable::HasIdentifier::__anon175c09ad0202(const FHierarchyTableEntryData& Entry)
```

Лямбда AST · строки 100–102

```
99 Захват лямбды — [Identifier]
101 Возвращает Entry.Identifier == Identifier
```

<a id="sym-213371"></a>

## UHierarchyTable::AddEntry

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Private/HierarchyTable.cpp, строка 105 · function

```
int32 UHierarchyTable::AddEntry(const FHierarchyTableEntryData & Entry)
```

AST · строки 105–117

```
108 Если (HasIdentifier(Entry.Identifier))
110   Возвращает INDEX_NONE
113 Объявляет — const int32 EntryIndex = TableData.Add(Entry);
114 Вызывает RegenerateHierarchyGuid()
116 Возвращает EntryIndex
```

<a id="sym-213372"></a>

## UHierarchyTable::AddBulkEntries

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Private/HierarchyTable.cpp, строка 119 · function

```
void UHierarchyTable::AddBulkEntries(const TConstArrayView<FHierarchyTableEntryData> Entries)
```

AST · строки 119–130

```
121 Перебор — for (const FHierarchyTableEntryData& Entry : Entries)
123   Если (!HasIdentifier(Entry.Identifier))
125     Вызывает TableData.Add(Entry)
129 Вызывает RegenerateHierarchyGuid()
```

<a id="sym-213373"></a>

## UHierarchyTable::RemoveEntry

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Private/HierarchyTable.cpp, строка 132 · function

```
void UHierarchyTable::RemoveEntry(const int32 IndexToRemove)
```

AST · строки 132–156

```
134 Если (!TableData.IsValidIndex(IndexToRemove))
136   Завершает вызов без значения
138 Объявляет — FHierarchyTableEntryData& EntryToRemove = TableData[IndexToRemove];
140 Цикл — for (int32 EntryIndex = 0; EntryIndex < TableData.Num(); ++EntryIndex)
142   Объявляет — FHierarchyTableEntryData& Entry = TableData[EntryIndex];
144   Если (Entry.Parent == IndexToRemove)
146     Записывает в Entry.Parent значение EntryToRemove.Parent
148   Иначе
148     Если (Entry.Parent > IndexToRemove)
150       Операция — --Entry.Parent
154 Вызывает TableData.RemoveAt(IndexToRemove)
155 Вызывает RegenerateHierarchyGuid()
```

<a id="sym-213374"></a>

## UHierarchyTable::CreateDefaultValue

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Private/HierarchyTable.cpp, строка 158 · function

```
FInstancedStruct UHierarchyTable::CreateDefaultValue() const
```

AST · строки 158–164

```
160 Объявляет — FInstancedStruct OutStruct;
161 Вызывает OutStruct.InitializeAs(ElementType)
163 Возвращает OutStruct
```

<a id="sym-213375"></a>

## UHierarchyTable::GetTableEntry

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Private/HierarchyTable.cpp, строка 166 · function

```
const FHierarchyTableEntryData * const UHierarchyTable::GetTableEntry(const FName EntryIdentifier) const
```

AST · строки 166–177

```
168 Перебор — for (const FHierarchyTableEntryData& Entry : TableData)
170   Если (Entry.Identifier == EntryIdentifier)
172     Возвращает &Entry
176 Возвращает nullptr
```

<a id="sym-213376"></a>

## UHierarchyTable::GetTableEntry

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Private/HierarchyTable.cpp, строка 179 · function

```
const FHierarchyTableEntryData * const UHierarchyTable::GetTableEntry(const int32 EntryIndex) const
```

AST · строки 179–186

```
181 Если (TableData.IsValidIndex(EntryIndex))
183   Возвращает &TableData[EntryIndex]
185 Возвращает nullptr
```

<a id="sym-213377"></a>

## UHierarchyTable::GetMutableTableEntry

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Private/HierarchyTable.cpp, строка 188 · function

```
FHierarchyTableEntryData * const UHierarchyTable::GetMutableTableEntry(const int32 EntryIndex)
```

AST · строки 188–195

```
190 Если (TableData.IsValidIndex(EntryIndex))
192   Возвращает &TableData[EntryIndex]
194 Возвращает nullptr
```

<a id="sym-213378"></a>

## UHierarchyTable::EmptyTable

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Private/HierarchyTable.cpp, строка 197 · function

```
void UHierarchyTable::EmptyTable()
```

AST · строки 197–201

```
199 Вызывает TableData.Empty()
200 Вызывает RegenerateHierarchyGuid()
```

<a id="sym-213379"></a>

## UHierarchyTable::GetHierarchyGuid

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Private/HierarchyTable.cpp, строка 203 · function

```
FGuid UHierarchyTable::GetHierarchyGuid()
```

AST · строки 203–206

```
205 Возвращает HierarchyGuid
```

<a id="sym-213380"></a>

## UHierarchyTable::RegenerateHierarchyGuid

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Private/HierarchyTable.cpp, строка 208 · function

```
void UHierarchyTable::RegenerateHierarchyGuid()
```

AST · строки 208–211

```
210 Записывает в HierarchyGuid значение FGuid::NewGuid()
```

<a id="sym-213381"></a>

## UHierarchyTable::GetTableEntryIndex

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Private/HierarchyTable.cpp, строка 213 · function

```
int32 UHierarchyTable::GetTableEntryIndex(const FName EntryIdentifier) const
```

AST · строки 213–224

```
215 Цикл — for (int32 EntryIndex = 0; EntryIndex < TableData.Num(); ++EntryIndex)
217   Если (TableData[EntryIndex].Identifier == EntryIdentifier)
219     Возвращает EntryIndex
223 Возвращает INDEX_NONE
```

<a id="sym-213382"></a>

## UHierarchyTable::GetEntriesGuid

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Private/HierarchyTable.cpp, строка 227 · function

```
FGuid UHierarchyTable::GetEntriesGuid()
```

AST · строки 227–230

```
229 Возвращает EntriesGuid
```

<a id="sym-213383"></a>

## UHierarchyTable::RegenerateEntriesGuid

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Private/HierarchyTable.cpp, строка 232 · function

```
void UHierarchyTable::RegenerateEntriesGuid()
```

AST · строки 232–235

```
234 Записывает в EntriesGuid значение FGuid::NewGuid()
```

<a id="sym-213384"></a>

## FHierarchyTableEntryData::FHierarchyTableEntryData

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 25 · function

```
FHierarchyTableEntryData::FHierarchyTableEntryData()
```

AST · строки 25–28

```
26 Инициализирует — : Parent(INDEX_NONE)
27 Пустое тело функции.
```

<a id="sym-213385"></a>

## FHierarchyTableEntryData::HasParent

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 57 · function

```
bool FHierarchyTableEntryData::HasParent() const
```

Результат определяет оператор != для левого операнда Parent и правого операнда INDEX_NONE.

AST · строки 57–57

```
57 Возвращает Parent != INDEX_NONE
```

<a id="sym-213386"></a>

## FHierarchyTableEntryData::IsOverridden

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 58 · function

```
bool FHierarchyTableEntryData::IsOverridden() const
```

Возвращает результат Payload.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает Payload.IsSet()
```

<a id="sym-213387"></a>

## FHierarchyTableEntryData::HasOverriddenChildren

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 59 · prototype

```
UE_API bool FHierarchyTableEntryData::HasOverriddenChildren() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213360)

<a id="sym-213388"></a>

## FHierarchyTableEntryData::ToggleOverridden

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 61 · prototype

```
UE_API void FHierarchyTableEntryData::ToggleOverridden()
```

[Разбор связанной реализации](symbols-0214.md#sym-213362)

<a id="sym-213389"></a>

## FHierarchyTableEntryData::GetPayload

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 64 · prototype

```
UE_API const TOptional<FInstancedStruct> & FHierarchyTableEntryData::GetPayload() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213363)

Комментарий исходника

```
Assumes payload is set, i.e. is overridden
```

<a id="sym-213390"></a>

## FHierarchyTableEntryData::GetValue

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 67 · function

```
const T * FHierarchyTableEntryData::GetValue() const
```

AST · строки 67–72

```
69 Объявляет — const FInstancedStruct* StructPtr = GetActualValue();
70 Вызывает check(StructPtr->IsValid())
71 Возвращает StructPtr->GetPtr<T>()
```

<a id="sym-213391"></a>

## FHierarchyTableEntryData::GetMetadata

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 75 · function

```
const T & FHierarchyTableEntryData::GetMetadata() const
```

Границы Ctags · строки 75–78

```
77 Возвращает TablePayload.Get<T>()
```

<a id="sym-213392"></a>

## FHierarchyTableEntryData::GetMutableValue

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 81 · function

```
T * FHierarchyTableEntryData::GetMutableValue()
```

AST · строки 81–85

```
83 Вызывает check(IsOverridden())
84 Возвращает Payload.GetValue().GetMutablePtr<T>()
```

<a id="sym-213393"></a>

## FHierarchyTableEntryData::GetClosestAncestor

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 87 · prototype

```
UE_API const FHierarchyTableEntryData * FHierarchyTableEntryData::GetClosestAncestor() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213365)

<a id="sym-213394"></a>

## FHierarchyTableEntryData::GetActualValue

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 93 · prototype

```
UE_API const FInstancedStruct * FHierarchyTableEntryData::GetActualValue() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213364)

Комментарий исходника

```
TODO: This needs to be cached in some way as it potentially goes up the entire hierarchy until it finds an ancestor with an overridden value
This is called each time a widget is ticked so grows exponentially with the height of the hierarchy. This needs addressing at some point
but cached value must be updated when any of its direct ancestors' value is updated.
```

<a id="sym-213395"></a>

## FHierarchyTableEntryData::GetFromClosestAncestor

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 95 · prototype

```
UE_API const FInstancedStruct * FHierarchyTableEntryData::GetFromClosestAncestor() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213366)

<a id="sym-213396"></a>

## FHierarchyTableEntryData::IsOverriddenOrHasOverriddenChildren

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 97 · prototype

```
UE_API bool FHierarchyTableEntryData::IsOverriddenOrHasOverriddenChildren(const bool bIncludeSelf) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213361)

<a id="sym-213397"></a>

## UHierarchyTable::UHierarchyTable

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 109 · prototype

```
UE_API UHierarchyTable::UHierarchyTable()
```

[Разбор связанной реализации](symbols-0214.md#sym-213359)

<a id="sym-213398"></a>

## UHierarchyTable::IsTableType

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 126 · function

```
bool UHierarchyTable::IsTableType() const
```

AST · строки 126–129

```
128 Возвращает TableMetadata.GetScriptStruct() == InTableType::StaticStruct()
```

<a id="sym-213399"></a>

## UHierarchyTable::GetTableMetadata

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 132 · function

```
InTableType UHierarchyTable::GetTableMetadata() const
```

AST · строки 132–136

```
134 Вызывает check(IsTableType<InTableType>())
135 Возвращает TableMetadata.Get<InTableType>()
```

<a id="sym-213400"></a>

## UHierarchyTable::GetTableMetadataStruct

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 138 · function

```
const UScriptStruct * UHierarchyTable::GetTableMetadataStruct() const
```

Возвращает результат TableMetadata.GetScriptStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает TableMetadata.GetScriptStruct()
```

<a id="sym-213401"></a>

## UHierarchyTable::IsElementType

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 144 · function

```
bool UHierarchyTable::IsElementType() const
```

AST · строки 144–147

```
146 Возвращает ElementType == InElementType::StaticStruct()
```

<a id="sym-213402"></a>

## UHierarchyTable::CreateDefaultValue

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 149 · prototype

```
UE_API FInstancedStruct UHierarchyTable::CreateDefaultValue() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213374)

<a id="sym-213403"></a>

## UHierarchyTable::Initialize

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 151 · function

```
void UHierarchyTable::Initialize(const FInstancedStruct & InTableMetadata,const TObjectPtr<const UScriptStruct> InElementType)
```

AST · строки 151–156

```
153 Записывает в TableMetadata значение InTableMetadata
154 Записывает в ElementType значение InElementType
155 Вызывает TableData.Reset()
```

<a id="sym-213404"></a>

## UHierarchyTable::GetTableMetadata

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 158 · function

```
const FInstancedStruct & UHierarchyTable::GetTableMetadata() const
```

Границы Ctags · строки 158–158

```
158 Возвращает TableMetadata
```

<a id="sym-213405"></a>

## UHierarchyTable::GetElementType

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 160 · function

```
const TObjectPtr<const UScriptStruct> & UHierarchyTable::GetElementType() const
```

Границы Ctags · строки 160–160

```
160 Возвращает ElementType
```

<a id="sym-213406"></a>

## UHierarchyTable::GetTableData

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 162 · function

```
const TArray<FHierarchyTableEntryData> & UHierarchyTable::GetTableData() const
```

Границы Ctags · строки 162–162

```
162 Возвращает TableData
```

<a id="sym-213407"></a>

## UHierarchyTable::EmptyTable

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 164 · prototype

```
UE_API void UHierarchyTable::EmptyTable()
```

[Разбор связанной реализации](symbols-0214.md#sym-213378)

<a id="sym-213408"></a>

## UHierarchyTable::GetTableEntryIndex

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 167 · prototype

```
UE_API int32 UHierarchyTable::GetTableEntryIndex(const FName EntryIdentifier) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213381)

Комментарий исходника

```
TODO: Remove in the future to avoid API signatures using indices
```

<a id="sym-213409"></a>

## UHierarchyTable::GetTableEntry

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 169 · prototype

```
UE_API const FHierarchyTableEntryData * const UHierarchyTable::GetTableEntry(const FName EntryIdentifier) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213375)

<a id="sym-213410"></a>

## UHierarchyTable::GetTableEntry

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 172 · prototype

```
UE_API const FHierarchyTableEntryData * const UHierarchyTable::GetTableEntry(const int32 EntryIndex) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213376)

Комментарий исходника

```
TODO: Remove in the future to avoid API signatures using indices
```

<a id="sym-213411"></a>

## UHierarchyTable::GetMutableTableEntry

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 175 · prototype

```
UE_API FHierarchyTableEntryData * const UHierarchyTable::GetMutableTableEntry(const int32 EntryIndex)
```

[Разбор связанной реализации](symbols-0214.md#sym-213377)

Комментарий исходника

```
TODO: Remove in the future to avoid API signatures using indices
```

<a id="sym-213412"></a>

## UHierarchyTable::AddEntry

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 177 · prototype

```
UE_API int32 UHierarchyTable::AddEntry(const FHierarchyTableEntryData & Entry)
```

[Разбор связанной реализации](symbols-0214.md#sym-213371)

<a id="sym-213413"></a>

## UHierarchyTable::AddBulkEntries

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 179 · prototype

```
UE_API void UHierarchyTable::AddBulkEntries(const TConstArrayView<FHierarchyTableEntryData> Entries)
```

[Разбор связанной реализации](symbols-0214.md#sym-213372)

<a id="sym-213414"></a>

## UHierarchyTable::RemoveEntry

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 181 · prototype

```
UE_API void UHierarchyTable::RemoveEntry(const int32 Index)
```

[Разбор связанной реализации](symbols-0214.md#sym-213373)

<a id="sym-213415"></a>

## UHierarchyTable::GetChildren

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 183 · prototype

```
UE_API TArray<const FHierarchyTableEntryData * > UHierarchyTable::GetChildren(const FHierarchyTableEntryData & Parent) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213367)

<a id="sym-213416"></a>

## UHierarchyTable::HasIdentifier

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 185 · prototype

```
UE_API bool UHierarchyTable::HasIdentifier(const FName Identifier) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213369)

<a id="sym-213417"></a>

## UHierarchyTable::FindEntry

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 188 · function

```
FHierarchyTableEntryData * UHierarchyTable::FindEntry(const FName EntryIdentifier)
```

AST · строки 188–194

```
190 Возвращает TableData.FindByPredicate([EntryIdentifier](const FHierarchyTableEntryData& Entry) { return Entry.Identifier == EntryIdentifier; })
```

<a id="sym-213418"></a>

## UHierarchyTable::FindEntry::__anon1cbd70d60102

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 191 · function

```
UHierarchyTable::FindEntry::__anon1cbd70d60102(const FHierarchyTableEntryData& Entry)
```

Лямбда AST · строки 191–193

```
190 Захват лямбды — [EntryIdentifier]
192 Возвращает Entry.Identifier == EntryIdentifier
```

<a id="sym-213419"></a>

## UHierarchyTable::GetHierarchyGuid

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 196 · prototype

```
UE_API FGuid UHierarchyTable::GetHierarchyGuid()
```

[Разбор связанной реализации](symbols-0214.md#sym-213379)

<a id="sym-213420"></a>

## UHierarchyTable::GetEntriesGuid

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 201 · prototype

```
UE_API FGuid UHierarchyTable::GetEntriesGuid()
```

[Разбор связанной реализации](symbols-0214.md#sym-213382)

Комментарий исходника

```
Returns a GUID encoding the state of the values of all entries
i.e. this GUID is invalidated when values inside the table are modified
```

<a id="sym-213421"></a>

## UHierarchyTable::RegenerateEntriesGuid

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 204 · prototype

```
UE_API void UHierarchyTable::RegenerateEntriesGuid()
```

[Разбор связанной реализации](symbols-0214.md#sym-213383)

Комментарий исходника

```
TODO: Make private in subsequent API changes
```

<a id="sym-213422"></a>

## UHierarchyTable::RegenerateHierarchyGuid

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTable.h, строка 208 · prototype

```
UE_API void UHierarchyTable::RegenerateHierarchyGuid()
```

[Разбор связанной реализации](symbols-0214.md#sym-213380)

<a id="sym-213423"></a>

## FHierarchyTable_ElementType_Float::FHierarchyTable_ElementType_Float

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTableDefaultTypes.h, строка 14 · function

```
FHierarchyTable_ElementType_Float::FHierarchyTable_ElementType_Float()
```

AST · строки 14–17

```
15 Инициализирует — : Value(0.0)
16 Пустое тело функции.
```

<a id="sym-213424"></a>

## FHierarchyTableRuntimeModule::StartupModule

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTableRuntimeModule.h, строка 11 · prototype

```
void FHierarchyTableRuntimeModule::StartupModule()
```

[Разбор связанной реализации](symbols-0214.md#sym-213357)

<a id="sym-213425"></a>

## FHierarchyTableRuntimeModule::ShutdownModule

Plugins/Experimental/Animation/HierarchyTable/Source/Runtime/Public/HierarchyTableRuntimeModule.h, строка 12 · prototype

```
void FHierarchyTableRuntimeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0214.md#sym-213358)

<a id="sym-213426"></a>

## UAssetDefinition_BlendProfileStandalone::GetAssetDisplayName

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneAssetDefinition.cpp, строка 11 · function

```
FText UAssetDefinition_BlendProfileStandalone::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "BlendProfileStandalone", "Blend Profile". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает LOCTEXT("BlendProfileStandalone", "Blend Profile")
```

<a id="sym-213427"></a>

## UAssetDefinition_BlendProfileStandalone::GetAssetColor

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneAssetDefinition.cpp, строка 16 · function

```
FLinearColor UAssetDefinition_BlendProfileStandalone::GetAssetColor() const
```

Возвращает результат FLinearColor с аргументами FColor::Yellow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает FLinearColor(FColor::Yellow)
```

<a id="sym-213428"></a>

## UAssetDefinition_BlendProfileStandalone::GetAssetClass

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneAssetDefinition.cpp, строка 21 · function

```
TSoftClassPtr<UObject> UAssetDefinition_BlendProfileStandalone::GetAssetClass() const
```

Возвращает результат UBlendProfileStandalone::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает UBlendProfileStandalone::StaticClass()
```

<a id="sym-213429"></a>

## UAssetDefinition_BlendProfileStandalone::OpenAssets

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneAssetDefinition.cpp, строка 26 · function

```
EAssetCommandResult UAssetDefinition_BlendProfileStandalone::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 26–35

```
28 Если (OpenArgs.OpenMethod == EAssetOpenMethod::Edit)
30   Объявляет — TArray<UObject*> Assets = OpenArgs.LoadObjects<UObject>();
31   Вызывает MakeShared<FBlendProfileStandaloneEditorToolkit>()->InitEditor(Assets)
34 Возвращает EAssetCommandResult::Handled
```

<a id="sym-213430"></a>

## UAssetDefinition_BlendProfileStandalone::GetAssetCategories

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneAssetDefinition.cpp, строка 37 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_BlendProfileStandalone::GetAssetCategories() const
```

AST · строки 37–41

```
39 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Animation) };
40 Возвращает Categories
```

<a id="sym-213431"></a>

## UAssetDefinition_BlendProfileStandalone::GetAssetDisplayName

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneAssetDefinition.h, строка 16 · prototype

```
FText UAssetDefinition_BlendProfileStandalone::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213426)

Комментарий исходника

```
Begin UAssetDefinition
```

<a id="sym-213432"></a>

## UAssetDefinition_BlendProfileStandalone::GetAssetColor

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneAssetDefinition.h, строка 17 · prototype

```
FLinearColor UAssetDefinition_BlendProfileStandalone::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213427)

<a id="sym-213433"></a>

## UAssetDefinition_BlendProfileStandalone::GetAssetClass

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneAssetDefinition.h, строка 18 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_BlendProfileStandalone::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213428)

<a id="sym-213434"></a>

## UAssetDefinition_BlendProfileStandalone::OpenAssets

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneAssetDefinition.h, строка 19 · prototype

```
EAssetCommandResult UAssetDefinition_BlendProfileStandalone::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213429)

<a id="sym-213435"></a>

## UAssetDefinition_BlendProfileStandalone::GetAssetCategories

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneAssetDefinition.h, строка 20 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_BlendProfileStandalone::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213430)

<a id="sym-213436"></a>

## FBlendProfileStandaloneEditorToolkit::InitEditor

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneEditorToolkit.cpp, строка 12 · function

```
void FBlendProfileStandaloneEditorToolkit::InitEditor(const TArray<UObject * > & InObjects)
```

AST · строки 12–46

```
14 Записывает в BlendProfile значение CastChecked<UBlendProfileStandalone>(InObjects[0])
16 Вызывает BlendProfile->Table->SetFlags(RF_Transactional)
17 Вызывает BlendProfile->UpdateHierarchy()
19 Объявляет — const TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout("BlendProfileStandaloneEditorToolkit") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.7f) ->AddTab("BlendProfileStandaloneEditorTableTab", ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->AddTab("BlendProfileStandaloneEditorDetailsTab", ETabState::OpenedTab) ) );
37 Вызывает FAssetEditorToolkit::InitAssetEditor(EToolkitMode::Standalone, {}, "BlendProfileStandaloneEditor", Layout, true, true, InObjects)
39 Вызывает ExtendToolbar()
41 Объявляет — TObjectPtr<USkeleton> Skeleton = BlendProfile->GetSkeleton();
42 Если (Skeleton)
44   Вызывает Skeleton->RegisterOnSkeletonHierarchyChanged(USkeleton::FOnSkeletonHierarchyChanged::CreateRaw(this, &FBlendProfileStandaloneEditorToolkit::OnSkeletonHierarchyChanged))
```

<a id="sym-213437"></a>

## FBlendProfileStandaloneEditorToolkit::OnClose

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneEditorToolkit.cpp, строка 48 · function

```
void FBlendProfileStandaloneEditorToolkit::OnClose()
```

AST · строки 48–55

```
50 Объявляет — TObjectPtr<USkeleton> Skeleton = BlendProfile->GetSkeleton();
51 Если (Skeleton)
53   Вызывает Skeleton->UnregisterOnSkeletonHierarchyChanged(this)
```

<a id="sym-213438"></a>

## FBlendProfileStandaloneEditorToolkit::RegisterTabSpawners

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneEditorToolkit.cpp, строка 57 · function

```
void FBlendProfileStandaloneEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 57–100

```
59 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
61 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("BlendProfileStandaloneEditor", "Blend Profile Editor"))
65 Объявляет — FHierarchyTableEditorModule& HierarchyTableModule = FModuleManager::GetModuleChecked<FHierarchyTableEditorModule>("HierarchyTableEditor");
67 Объявляет — TSharedRef<IHierarchyTable> TableWidget = HierarchyTableModule.CreateHierarchyTableWidget(BlendProfile->Table);
68 Записывает в HierarchyTableWidgetInterface значение TableWidget
70 Вызывает InTabManager->RegisterTabSpawner("BlendProfileStandaloneEditorTableTab", FOnSpawnTab::CreateLambda([this, TableWidget](const FSpawnTabArgs&) { return SNew(SDockTab) [ TableWidget ]; })) .SetDisplayName(LOCTEXT("BlendProfile", "Blend Profile")) .SetGroup(WorkspaceMenuCategory.ToSharedRef())
83 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
85 Объявляет — FDetailsViewArgs DetailsViewArgs;
86 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
87 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
88 Вызывает DetailsView->SetObjects(TArray<UObject*>{ BlendProfile })
90 Вызывает InTabManager->RegisterTabSpawner("BlendProfileStandaloneEditorDetailsTab", FOnSpawnTab::CreateLambda([=](const FSpawnTabArgs&) { return SNew(SDockTab) [ DetailsView ]; })) .SetDisplayName(INVTEXT("Details")) .SetGroup(WorkspaceMenuCategory.ToSharedRef())
```

<a id="sym-213439"></a>

## FBlendProfileStandaloneEditorToolkit::RegisterTabSpawners::__anonafdeda150102

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneEditorToolkit.cpp, строка 71 · function

```
FBlendProfileStandaloneEditorToolkit::RegisterTabSpawners::__anonafdeda150102(const FSpawnTabArgs&)
```

Лямбда AST · строки 71–76

```
70 Захват лямбды — [this, TableWidget]
72 Возвращает SNew(SDockTab) [ TableWidget ]
```

<a id="sym-213440"></a>

## FBlendProfileStandaloneEditorToolkit::RegisterTabSpawners::__anonafdeda150202

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneEditorToolkit.cpp, строка 91 · function

```
FBlendProfileStandaloneEditorToolkit::RegisterTabSpawners::__anonafdeda150202(const FSpawnTabArgs&)
```

Лямбда AST · строки 91–96

```
90 Захват лямбды — [=]
92 Возвращает SNew(SDockTab) [ DetailsView ]
```

<a id="sym-213441"></a>

## FBlendProfileStandaloneEditorToolkit::UnregisterTabSpawners

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneEditorToolkit.cpp, строка 102 · function

```
void FBlendProfileStandaloneEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 102–107

```
104 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
105 Вызывает InTabManager->UnregisterTabSpawner("BlendProfileStandaloneEditorTableTab")
106 Вызывает InTabManager->UnregisterTabSpawner("BlendProfileStandaloneEditorDetailsTab")
```

<a id="sym-213442"></a>

## FBlendProfileStandaloneEditorToolkit::OnSkeletonHierarchyChanged

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneEditorToolkit.cpp, строка 109 · function

```
void FBlendProfileStandaloneEditorToolkit::OnSkeletonHierarchyChanged()
```

AST · строки 109–113

```
111 Вызывает BlendProfile->UpdateHierarchy()
112 Вызывает BlendProfile->UpdateCachedData()
```

<a id="sym-213443"></a>

## FBlendProfileStandaloneEditorToolkit::ExtendToolbar

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneEditorToolkit.cpp, строка 115 · function

```
void FBlendProfileStandaloneEditorToolkit::ExtendToolbar()
```

AST · строки 115–131

```
117 Объявляет — FHierarchyTableEditorModule& HierarchyTableModule = FModuleManager::GetModuleChecked<FHierarchyTableEditorModule>("HierarchyTableEditor");
118 Объявляет — const TObjectPtr<UHierarchyTable_TableTypeHandler> Handler = HierarchyTableModule.CreateTableHandler(BlendProfile->Table);
119 Если (!ensure(Handler))
121   Завершает вызов без значения
124 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
126 Объявляет — FName ParentName;
127 Объявляет — static const FName MenuName = GetToolMenuToolbarName(ParentName);
129 Объявляет — UToolMenu* ToolMenu = UToolMenus::Get()->ExtendMenu(MenuName);
130 Вызывает Handler->ExtendToolbar(ToolMenu, *HierarchyTableWidgetInterface)
```

<a id="sym-213444"></a>

## FBlendProfileStandaloneEditorToolkit::InitEditor

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneEditorToolkit.h, строка 15 · prototype

```
void FBlendProfileStandaloneEditorToolkit::InitEditor(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-0214.md#sym-213436)

<a id="sym-213445"></a>

## FBlendProfileStandaloneEditorToolkit::OnClose

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneEditorToolkit.h, строка 18 · prototype

```
void FBlendProfileStandaloneEditorToolkit::OnClose()
```

[Разбор связанной реализации](symbols-0214.md#sym-213437)

Комментарий исходника

```
Begin FAssetEditorToolkit
```

<a id="sym-213446"></a>

## FBlendProfileStandaloneEditorToolkit::RegisterTabSpawners

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneEditorToolkit.h, строка 20 · prototype

```
void FBlendProfileStandaloneEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0214.md#sym-213438)

<a id="sym-213447"></a>

## FBlendProfileStandaloneEditorToolkit::UnregisterTabSpawners

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneEditorToolkit.h, строка 21 · prototype

```
void FBlendProfileStandaloneEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0214.md#sym-213441)

<a id="sym-213448"></a>

## FBlendProfileStandaloneEditorToolkit::GetToolkitFName

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneEditorToolkit.h, строка 23 · function

```
FName FBlendProfileStandaloneEditorToolkit::GetToolkitFName() const
```

AST · строки 23–23

```
23 Возвращает "BlendProfileEditor"
```

<a id="sym-213449"></a>

## FBlendProfileStandaloneEditorToolkit::GetBaseToolkitName

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneEditorToolkit.h, строка 24 · function

```
FText FBlendProfileStandaloneEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат INVTEXT с аргументами "Blend Profile Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает INVTEXT("Blend Profile Editor")
```

<a id="sym-213450"></a>

## FBlendProfileStandaloneEditorToolkit::GetWorldCentricTabPrefix

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneEditorToolkit.h, строка 25 · function

```
FString FBlendProfileStandaloneEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 25–25

```
25 Возвращает "Blend Profile "
```

<a id="sym-213451"></a>

## FBlendProfileStandaloneEditorToolkit::GetWorldCentricTabColorScale

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneEditorToolkit.h, строка 26 · function

```
FLinearColor FBlendProfileStandaloneEditorToolkit::GetWorldCentricTabColorScale() const
```

AST · строки 26–26

```
26 Возвращает {}
```

<a id="sym-213452"></a>

## FBlendProfileStandaloneEditorToolkit::OnSkeletonHierarchyChanged

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneEditorToolkit.h, строка 30 · prototype

```
void FBlendProfileStandaloneEditorToolkit::OnSkeletonHierarchyChanged()
```

[Разбор связанной реализации](symbols-0214.md#sym-213442)

<a id="sym-213453"></a>

## FBlendProfileStandaloneEditorToolkit::ExtendToolbar

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneEditorToolkit.h, строка 32 · prototype

```
void FBlendProfileStandaloneEditorToolkit::ExtendToolbar()
```

[Разбор связанной реализации](symbols-0214.md#sym-213443)

<a id="sym-213454"></a>

## UBlendProfileStandaloneFactory::UBlendProfileStandaloneFactory

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneFactory.cpp, строка 18 · function

```
UBlendProfileStandaloneFactory::UBlendProfileStandaloneFactory()
```

AST · строки 18–23

```
19 Инициализирует — : BlendProfileType(EBlendProfileStandaloneType::WeightFactor)
21 Записывает в SupportedClass значение UBlendProfileStandalone::StaticClass()
22 Записывает в bCreateNew значение true
```

<a id="sym-213455"></a>

## UBlendProfileStandaloneFactory::FactoryCreateNew

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneFactory.cpp, строка 25 · function

```
UObject * UBlendProfileStandaloneFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 25–40

```
27 Объявляет — TObjectPtr<UBlendProfileStandalone> BlendProfile = NewObject<UBlendProfileStandalone>(InParent, Class, Name, Flags, Context);
28 Записывает в BlendProfile->Table значение NewObject<UHierarchyTable>(BlendProfile)
29 Записывает в BlendProfile->Type значение BlendProfileType
33 Вызывает BlendProfile->Table->Initialize(TableMetadata, FHierarchyTable_ElementType_Mask::StaticStruct())
35 Вызывает check(TableHandler)
36 Вызывает TableHandler->SetHierarchyTable(BlendProfile->Table)
37 Вызывает TableHandler->ConstructHierarchy()
39 Возвращает BlendProfile
```

<a id="sym-213456"></a>

## UBlendProfileStandaloneFactory::ConfigureProperties

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneFactory.cpp, строка 42 · function

```
bool UBlendProfileStandaloneFactory::ConfigureProperties()
```

AST · строки 42–50

```
44 Если (!ConfigureBlendProfileType())
46   Возвращает false
49 Возвращает ConfigureBlendProfileHierarchy()
```

<a id="sym-213457"></a>

## UBlendProfileStandaloneFactory::ConfigureBlendProfileType

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneFactory.cpp, строка 52 · function

```
bool UBlendProfileStandaloneFactory::ConfigureBlendProfileType()
```

AST · строки 52–97

```
54 Объявляет — bool bConfirmClicked = false;
56 Записывает в PickerWindow значение SNew(SWindow) .Title(LOCTEXT("Title", "Choose Blend Profile Type")) .ClientSize(FVector2D(400, 400)) .SupportsMinimize(false) .SupportsMaximize(false) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SEnumComboBox, StaticEnum<EBlendProfileStandaloneType>()) .CurrentValue_Lambda([this]() { return static_cast<int32>(BlendProfileType); }) .OnEnumSelectionChanged_Lambda([this](int32 InEnumValue, ESelectInfo::Type SelectInfo) { BlendProfileType = static_cast<EBlendProfileStandaloneType>(InEnumValue); }) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SButton) .OnClicked_Lambda([this, &bConfirmClicked]() { bConfirmClicked = true; PickerWindow->RequestDestroyWindow(); return FReply::Handled(); }) [ SNew(STextBlock) .Text(LOCTEXT("Confirm", "Confirm")) ] ] ]
94 Вызывает GEditor->EditorAddModalWindow(PickerWindow.ToSharedRef())
96 Возвращает bConfirmClicked
```

<a id="sym-213458"></a>

## UBlendProfileStandaloneFactory::ConfigureBlendProfileType::__anon8919e6400102

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneFactory.cpp, строка 68 · function

```
UBlendProfileStandaloneFactory::ConfigureBlendProfileType::__anon8919e6400102()
```

Лямбда AST · строки 68–70

```
67 Захват лямбды — [this]
69 Возвращает static_cast<int32>(BlendProfileType)
```

<a id="sym-213459"></a>

## UBlendProfileStandaloneFactory::ConfigureBlendProfileType::__anon8919e6400202

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneFactory.cpp, строка 72 · function

```
UBlendProfileStandaloneFactory::ConfigureBlendProfileType::__anon8919e6400202(int32 InEnumValue, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — [this]
73 Записывает в BlendProfileType значение static_cast<EBlendProfileStandaloneType>(InEnumValue)
```

<a id="sym-213460"></a>

## UBlendProfileStandaloneFactory::ConfigureBlendProfileType::__anon8919e6400302

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneFactory.cpp, строка 81 · function

```
UBlendProfileStandaloneFactory::ConfigureBlendProfileType::__anon8919e6400302()
```

Лямбда AST · строки 81–85

```
80 Захват лямбды — [this, &bConfirmClicked]
82 Записывает в bConfirmClicked значение true
83 Вызывает PickerWindow->RequestDestroyWindow()
84 Возвращает FReply::Handled()
```

<a id="sym-213461"></a>

## UBlendProfileStandaloneFactory::ConfigureBlendProfileHierarchy

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneFactory.cpp, строка 99 · function

```
bool UBlendProfileStandaloneFactory::ConfigureBlendProfileHierarchy()
```

AST · строки 99–110

```
101 Объявляет — FHierarchyTableEditorModule& HierarchyTableModule = FModuleManager::GetModuleChecked<FHierarchyTableEditorModule>("HierarchyTableEditor");
103 Записывает в TableHandler значение HierarchyTableModule.CreateTableHandler(FHierarchyTable_TableType_Skeleton::StaticStruct())
104 Вызывает check(TableHandler)
106 Записывает в TableMetadata значение FInstancedStruct(FHierarchyTable_TableType_Skeleton::StaticStruct())
109 Возвращает TableHandler->FactoryConfigureProperties(TableMetadata)
```

<a id="sym-213462"></a>

## UBlendProfileStandaloneFactory::UBlendProfileStandaloneFactory

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneFactory.h, строка 21 · prototype

```
UBlendProfileStandaloneFactory::UBlendProfileStandaloneFactory()
```

[Разбор связанной реализации](symbols-0214.md#sym-213454)

<a id="sym-213463"></a>

## UBlendProfileStandaloneFactory::FactoryCreateNew

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneFactory.h, строка 24 · prototype

```
UObject * UBlendProfileStandaloneFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0214.md#sym-213455)

Комментарий исходника

```
UFactory interface
```

<a id="sym-213464"></a>

## UBlendProfileStandaloneFactory::ConfigureProperties

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneFactory.h, строка 25 · prototype

```
bool UBlendProfileStandaloneFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0214.md#sym-213456)

<a id="sym-213465"></a>

## UBlendProfileStandaloneFactory::ConfigureBlendProfileType

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneFactory.h, строка 28 · prototype

```
bool UBlendProfileStandaloneFactory::ConfigureBlendProfileType()
```

[Разбор связанной реализации](symbols-0214.md#sym-213457)

<a id="sym-213466"></a>

## UBlendProfileStandaloneFactory::ConfigureBlendProfileHierarchy

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneFactory.h, строка 30 · prototype

```
bool UBlendProfileStandaloneFactory::ConfigureBlendProfileHierarchy()
```

[Разбор связанной реализации](symbols-0214.md#sym-213461)

<a id="sym-213467"></a>

## UBlendProfileStandaloneProvider::Initialize

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneProvider.cpp, строка 13 · function

```
void UBlendProfileStandaloneProvider::Initialize(TObjectPtr<UBlendProfileStandalone> InBlendProfile)
```

Выполняет присваивание BlendProfile из InBlendProfile. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 13–16

```
15 Записывает в BlendProfile значение InBlendProfile
```

<a id="sym-213468"></a>

## UBlendProfileStandaloneProvider::ConstructBlendProfile

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneProvider.cpp, строка 18 · function

```
void UBlendProfileStandaloneProvider::ConstructBlendProfile(const TObjectPtr<UBlendProfile> OutBlendProfile) const
```

AST · строки 18–39

```
20 Если (BlendProfile && BlendProfile->Table)
26   Объявляет — EBlendProfileMode Mode = EBlendProfileMode::WeightFactor;
27   Если (BlendProfile->Type == EBlendProfileStandaloneType::TimeFactor)
29     Записывает в Mode значение EBlendProfileMode::TimeFactor
31   Иначе
31     Если (BlendProfile->Type == EBlendProfileStandaloneType::BlendMask)
33       Записывает в Mode значение EBlendProfileMode::BlendMask
36   Объявляет — FHierarchyTableBlendProfile HierarchyTableBlendProfile(BlendProfile->Table, Mode);
37   Вызывает HierarchyTableBlendProfile.ConstructBlendProfile(OutBlendProfile)
```

<a id="sym-213469"></a>

## FBlendProfileStandalonePickerExtender::StaticGetId

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneProvider.cpp, строка 41 · function

```
FName FBlendProfileStandalonePickerExtender::StaticGetId()
```

AST · строки 41–44

```
43 Возвращает "Standalone"
```

<a id="sym-213470"></a>

## FBlendProfileStandalonePickerExtender::GetId

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneProvider.cpp, строка 46 · function

```
FName FBlendProfileStandalonePickerExtender::GetId() const
```

Возвращает результат StaticGetId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает StaticGetId()
```

<a id="sym-213471"></a>

## FBlendProfileStandalonePickerExtender::GetDisplayName

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneProvider.cpp, строка 51 · function

```
FText FBlendProfileStandalonePickerExtender::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "BlendProfileStandalone", "Asset", "Asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает NSLOCTEXT("BlendProfileStandalone", "Asset", "Asset")
```

<a id="sym-213472"></a>

## FBlendProfileStandalonePickerExtender::ConstructPickerWidget

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneProvider.cpp, строка 56 · function

```
TSharedRef<SWidget> FBlendProfileStandalonePickerExtender::ConstructPickerWidget(const FPickerWidgetArgs & InWidgetArgs) const
```

Возвращает результат SNew с аргументами FBlendProfileStandalonePickerExtender::SPicker, InWidgetArgs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает SNew(FBlendProfileStandalonePickerExtender::SPicker, InWidgetArgs)
```

<a id="sym-213473"></a>

## FBlendProfileStandalonePickerExtender::OwnsBlendProfileProvider

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneProvider.cpp, строка 61 · function

```
bool FBlendProfileStandalonePickerExtender::OwnsBlendProfileProvider(const TObjectPtr<const UObject> InObject) const
```

AST · строки 61–64

```
63 Возвращает InObject.IsA<UBlendProfileStandaloneProvider>()
```

<a id="sym-213474"></a>

## FBlendProfileStandalonePickerExtender::SPicker::Construct

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneProvider.cpp, строка 66 · function

```
void FBlendProfileStandalonePickerExtender::SPicker::Construct(const FArguments & InArgs,IBlendProfilePickerExtender::FPickerWidgetArgs InPickerArgs)
```

Границы Ctags · строки 66–130

```
68 Объявляет — TObjectPtr<UBlendProfileStandaloneProvider> InitialProvider = Cast<UBlendProfileStandaloneProvider>(InPickerArgs.InitialSelection);
69 Записывает в SelectedAsset значение InitialProvider ? FAssetData(InitialProvider->BlendProfile) : FAssetData()
71 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
73 Операция — ChildSlot [ SNew(SObjectPropertyEntryBox) .ObjectPath_Lambda([this]() { return SelectedAsset.GetObjectPathString(); }) .OnObjectChanged_Lambda([this, InPickerArgs](const FAssetData& InAssetData) { SelectedAsset = InAssetData; TObjectPtr<UObject> NewSelectedAsset = InAssetData.GetSoftObjectPath().TryLoad(); TObjectPtr<UBlendProfileStandalone> BlendProfile = Cast<UBlendProfileStandalone>(NewSelectedAsset); TObjectPtr<UBlendProfileStandaloneProvider> BlendProfileProvider = NewObject<UBlendProfileStandaloneProvider>(InPickerArgs.Outer); BlendProfileProvider->Initialize(BlendProfile); InPickerArgs.OnProviderChanged.ExecuteIfBound(BlendProfileProvider, BlendProfileProvider); }) .AllowedClass(UBlendProfileStandalone::StaticClass()) .OnShouldFilterAsset_Lambda([InPickerArgs](const FAssetData& InAssetData) { const FString BlendProfileTypeString = InAssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UBlendProfileStandalone, Type)); const EBlendProfileStandaloneType BlendProfileType = static_cast<EBlendProfileStandaloneType>(StaticEnum<EBlendProfileStandaloneType>()->GetValueByName(FName(*BlendProfileTypeString))); // Only show blend profile assets with the required type bool bKeep = false; switch (InPickerArgs.SupportedBlendProfileModes) { case EBlendProfilePickerMode::AllModes: bKeep = true; break; case EBlendProfilePickerMode::BlendProfile: bKeep = (BlendProfileType == EBlendProfileStandaloneType::WeightFactor) || (BlendProfileType == EBlendProfileStandaloneType::TimeFactor); break; case EBlendProfilePickerMode::BlendMask: bKeep = (BlendProfileType == EBlendProfileStandaloneType::BlendMask); break; } if (bKeep) { // Only display blend profile assets with matching skeletons FString SkeletonSoftObjectPath; if (InAssetData.GetTagValue("Skeleton", SkeletonSoftObjectPath)) { if (InPickerArgs.Skeleton && FAssetData(InPickerArgs.Skeleton).ToSoftObjectPath().ToString() != SkeletonSoftObjectPath) { bKeep = false; } } } return !bKeep; }) ]
```

<a id="sym-213475"></a>

## FBlendProfileStandalonePickerExtender::SPicker::Construct::__anona147cbd30102

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneProvider.cpp, строка 77 · function

```
FBlendProfileStandalonePickerExtender::SPicker::Construct::__anona147cbd30102()
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — [this]
78 Возвращает SelectedAsset.GetObjectPathString()
```

<a id="sym-213476"></a>

## FBlendProfileStandalonePickerExtender::SPicker::Construct::__anona147cbd30202

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneProvider.cpp, строка 81 · function

```
FBlendProfileStandalonePickerExtender::SPicker::Construct::__anona147cbd30202(const FAssetData& InAssetData)
```

Лямбда AST · строки 81–91

```
80 Захват лямбды — [this, InPickerArgs]
82 Записывает в SelectedAsset значение InAssetData
84 Объявляет — TObjectPtr<UObject> NewSelectedAsset = InAssetData.GetSoftObjectPath().TryLoad();
85 Объявляет — TObjectPtr<UBlendProfileStandalone> BlendProfile = Cast<UBlendProfileStandalone>(NewSelectedAsset);
87 Объявляет — TObjectPtr<UBlendProfileStandaloneProvider> BlendProfileProvider = NewObject<UBlendProfileStandaloneProvider>(InPickerArgs.Outer);
88 Вызывает BlendProfileProvider->Initialize(BlendProfile)
90 Вызывает InPickerArgs.OnProviderChanged.ExecuteIfBound(BlendProfileProvider, BlendProfileProvider)
```

<a id="sym-213477"></a>

## FBlendProfileStandalonePickerExtender::SPicker::Construct::__anona147cbd30302

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneProvider.cpp, строка 94 · function

```
FBlendProfileStandalonePickerExtender::SPicker::Construct::__anona147cbd30302(const FAssetData& InAssetData)
```

Лямбда AST · строки 94–128

```
93 Захват лямбды — [InPickerArgs]
95 Объявляет — const FString BlendProfileTypeString = InAssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UBlendProfileStandalone, Type));
97 Объявляет — const EBlendProfileStandaloneType BlendProfileType = static_cast<EBlendProfileStandaloneType>(StaticEnum<EBlendProfileStandaloneType>()->GetValueByName(FName(*BlendProfileTypeString)));
100 Объявляет — bool bKeep = false;
101 Выбор ветви — switch (InPickerArgs.SupportedBlendProfileModes)
103   Ветка EBlendProfilePickerMode::AllModes
104     Записывает в bKeep значение true
105     Выходит из ближайшего цикла или switch — break;
106   Ветка EBlendProfilePickerMode::BlendProfile
107     Записывает в bKeep значение (BlendProfileType == EBlendProfileStandaloneType::WeightFactor) || (BlendProfileType == EBlendProfileStandaloneType::TimeFactor)
108     Выходит из ближайшего цикла или switch — break;
109   Ветка EBlendProfilePickerMode::BlendMask
110     Записывает в bKeep значение (BlendProfileType == EBlendProfileStandaloneType::BlendMask)
111     Выходит из ближайшего цикла или switch — break;
114 Если (bKeep)
117   Объявляет — FString SkeletonSoftObjectPath;
118   Если (InAssetData.GetTagValue("Skeleton", SkeletonSoftObjectPath))
120     Если (InPickerArgs.Skeleton && FAssetData(InPickerArgs.Skeleton).ToSoftObjectPath().ToString() != SkeletonSoftObjectPath)
122       Записывает в bKeep значение false
127 Возвращает !bKeep
```

<a id="sym-213478"></a>

## UBlendProfileStandaloneProvider::Initialize

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneProvider.h, строка 25 · prototype

```
UE_API void UBlendProfileStandaloneProvider::Initialize(TObjectPtr<UBlendProfileStandalone> InBlendProfile)
```

[Разбор связанной реализации](symbols-0214.md#sym-213467)

Комментарий исходника

```
IBlendProfileProviderInterface
```

<a id="sym-213479"></a>

## UBlendProfileStandaloneProvider::ConstructBlendProfile

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneProvider.h, строка 26 · prototype

```
UE_API void UBlendProfileStandaloneProvider::ConstructBlendProfile(const TObjectPtr<UBlendProfile> OutBlendProfile) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213468)

<a id="sym-213480"></a>

## FBlendProfileStandalonePickerExtender::StaticGetId

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneProvider.h, строка 38 · prototype

```
FName FBlendProfileStandalonePickerExtender::StaticGetId()
```

[Разбор связанной реализации](symbols-0214.md#sym-213469)

<a id="sym-213481"></a>

## FBlendProfileStandalonePickerExtender::GetId

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneProvider.h, строка 41 · prototype

```
FName FBlendProfileStandalonePickerExtender::GetId() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213470)

Комментарий исходника

```
IBlendProfilePickerExtender
```

<a id="sym-213482"></a>

## FBlendProfileStandalonePickerExtender::GetDisplayName

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneProvider.h, строка 42 · prototype

```
FText FBlendProfileStandalonePickerExtender::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213471)

<a id="sym-213483"></a>

## FBlendProfileStandalonePickerExtender::ConstructPickerWidget

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneProvider.h, строка 43 · prototype

```
TSharedRef<SWidget> FBlendProfileStandalonePickerExtender::ConstructPickerWidget(const FPickerWidgetArgs & InWidgetArgs) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213472)

<a id="sym-213484"></a>

## FBlendProfileStandalonePickerExtender::OwnsBlendProfileProvider

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneProvider.h, строка 44 · prototype

```
bool FBlendProfileStandalonePickerExtender::OwnsBlendProfileProvider(const TObjectPtr<const UObject> InObject) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213473)

<a id="sym-213485"></a>

## FBlendProfileStandalonePickerExtender::SPicker::SLATE_BEGIN_ARGS

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneProvider.h, строка 50 · function

```
FBlendProfileStandalonePickerExtender::SPicker::SLATE_BEGIN_ARGS(SPicker)
```

AST · строки 50–52

```
51 Пустое тело функции.
```

<a id="sym-213486"></a>

## FBlendProfileStandalonePickerExtender::SPicker::SLATE_END_ARGS

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/BlendProfileStandaloneProvider.h, строка 53 · prototype

```
FBlendProfileStandalonePickerExtender::SPicker::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-213487"></a>

## FHierarchyTableAnimationEditorModule::StartupModule

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/HierachyTableAnimationEditorModule.cpp, строка 15 · function

```
void FHierarchyTableAnimationEditorModule::StartupModule()
```

AST · строки 15–33

```
17 Объявляет — FHierarchyTableEditorModule& HierarchyTableModule = FModuleManager::LoadModuleChecked<FHierarchyTableEditorModule>("HierarchyTableEditor");
19 Вызывает BuiltinTableTypes.Add(FHierarchyTable_TableType_Skeleton::StaticStruct())
20 Вызывает HierarchyTableModule.RegisterTableType(FHierarchyTable_TableType_Skeleton::StaticStruct(), UHierarchyTable_TableTypeHandler_Skeleton::StaticClass())
22 Вызывает BuiltinElementTypes.Add(FHierarchyTable_ElementType_Mask::StaticStruct())
23 Вызывает HierarchyTableModule.RegisterElementTypeEditorColumns(FHierarchyTable_ElementType_Mask::StaticStruct(), { MakeShared<FHierarchyTableColumn_Mask>(), })
28 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
29 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FHierarchyTable_TableType_Skeleton::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FHierarchyTableSkeletonTableTypeDetailsCustomization::MakeInstance))
31 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
32 Вызывает PersonaModule.RegisterBlendProfilePickerExtender(MakeShared<FBlendProfileStandalonePickerExtender>())
```

<a id="sym-213488"></a>

## FHierarchyTableAnimationEditorModule::ShutdownModule

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/HierachyTableAnimationEditorModule.cpp, строка 35 · function

```
void FHierarchyTableAnimationEditorModule::ShutdownModule()
```

AST · строки 35–63

```
37 Если (FModuleManager::Get().IsModuleLoaded("HierarchyTableEditor"))
39   Объявляет — FHierarchyTableEditorModule& HierarchyTableModule = FModuleManager::GetModuleChecked<FHierarchyTableEditorModule>("HierarchyTableEditor");
41   Перебор — for (TWeakObjectPtr<UScriptStruct> WeakPtr : BuiltinTableTypes)
43     Если (const UScriptStruct* StructPtr = WeakPtr.Get())
45       Вызывает HierarchyTableModule.UnregisterTableType(StructPtr)
49   Перебор — for (TWeakObjectPtr<UScriptStruct> WeakPtr : BuiltinElementTypes)
51     Если (const UScriptStruct* StructPtr = WeakPtr.Get())
53       Вызывает HierarchyTableModule.UnregisterElementTypeEditorColumns(StructPtr)
58 Если (FModuleManager::Get().IsModuleLoaded("Persona"))
60   Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
61   Вызывает PersonaModule.UnregisterBlendProfilePickerExtender(FBlendProfileStandalonePickerExtender::StaticGetId())
```

<a id="sym-213489"></a>

## FHierarchyTableColumn_Mask::CreateEntryWidget

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/MaskProfile/MaskProfileColumn.cpp, строка 12 · function

```
TSharedRef<SWidget> FHierarchyTableColumn_Mask::CreateEntryWidget(TObjectPtr<UHierarchyTable> HierarchyTable,int32 EntryIndex)
```

AST · строки 12–41

```
14 Возвращает SNew(SSpinBox<float>) .IsEnabled_Lambda([HierarchyTable, EntryIndex]() { return HierarchyTable->GetTableEntry(EntryIndex)->IsOverridden(); }) .MinDesiredWidth(100.0f) .MinValue(0.0f) .MaxValue(1.0f) .Value_Lambda([HierarchyTable, EntryIndex]() { return HierarchyTable->GetTableEntry(EntryIndex)->GetValue<FHierarchyTable_ElementType_Mask>()->Value; }) .OnValueChanged_Lambda([HierarchyTable, EntryIndex](const float NewValue) { const FScopedTransaction Transaction(LOCTEXT("ModifyValue", "Modify Value")); HierarchyTable->Modify(); // TODO: Update API to avoid having to manually regenerate guid HierarchyTable->GetMutableTableEntry(EntryIndex)->GetMutableValue<FHierarchyTable_ElementType_Mask>()->Value = NewValue; HierarchyTable->RegenerateEntriesGuid(); }) .OnBeginSliderMovement_Lambda([HierarchyTable]() { GEditor->BeginTransaction(LOCTEXT("SetMaskValue", "Set Mask Value")); HierarchyTable->Modify(); }) .OnEndSliderMovement_Lambda([](float) { GEditor->EndTransaction(); })
```

<a id="sym-213490"></a>

## FHierarchyTableColumn_Mask::CreateEntryWidget::__anone37561000102

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/MaskProfile/MaskProfileColumn.cpp, строка 15 · function

```
FHierarchyTableColumn_Mask::CreateEntryWidget::__anone37561000102()
```

Лямбда AST · строки 15–15

```
15 Захват лямбды — [HierarchyTable, EntryIndex]
15 Возвращает HierarchyTable->GetTableEntry(EntryIndex)->IsOverridden()
```

<a id="sym-213491"></a>

## FHierarchyTableColumn_Mask::CreateEntryWidget::__anone37561000202

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/MaskProfile/MaskProfileColumn.cpp, строка 20 · function

```
FHierarchyTableColumn_Mask::CreateEntryWidget::__anone37561000202()
```

Лямбда AST · строки 20–22

```
19 Захват лямбды — [HierarchyTable, EntryIndex]
21 Возвращает HierarchyTable->GetTableEntry(EntryIndex)->GetValue<FHierarchyTable_ElementType_Mask>()->Value
```

<a id="sym-213492"></a>

## FHierarchyTableColumn_Mask::CreateEntryWidget::__anone37561000302

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/MaskProfile/MaskProfileColumn.cpp, строка 24 · function

```
FHierarchyTableColumn_Mask::CreateEntryWidget::__anone37561000302(const float NewValue)
```

Лямбда AST · строки 24–31

```
23 Захват лямбды — [HierarchyTable, EntryIndex]
25 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ModifyValue", "Modify Value"));
26 Вызывает HierarchyTable->Modify()
29 Записывает в HierarchyTable->GetMutableTableEntry(EntryIndex)->GetMutableValue<FHierarchyTable_ElementType_Mask>()->Value значение NewValue
30 Вызывает HierarchyTable->RegenerateEntriesGuid()
```

<a id="sym-213493"></a>

## FHierarchyTableColumn_Mask::CreateEntryWidget::__anone37561000402

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/MaskProfile/MaskProfileColumn.cpp, строка 33 · function

```
FHierarchyTableColumn_Mask::CreateEntryWidget::__anone37561000402()
```

Лямбда AST · строки 33–36

```
32 Захват лямбды — [HierarchyTable]
34 Вызывает GEditor->BeginTransaction(LOCTEXT("SetMaskValue", "Set Mask Value"))
35 Вызывает HierarchyTable->Modify()
```

<a id="sym-213494"></a>

## FHierarchyTableColumn_Mask::CreateEntryWidget::__anone37561000502

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/MaskProfile/MaskProfileColumn.cpp, строка 38 · function

```
FHierarchyTableColumn_Mask::CreateEntryWidget::__anone37561000502(float)
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — []
39 Вызывает GEditor->EndTransaction()
```

<a id="sym-213495"></a>

## FHierarchyTableColumn_Mask::CreateHeaderWidget

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/MaskProfile/MaskProfileColumn.cpp, строка 43 · function

```
TSharedRef<SWidget> FHierarchyTableColumn_Mask::CreateHeaderWidget()
```

AST · строки 43–46

```
45 Возвращает SNullWidget::NullWidget
```

<a id="sym-213496"></a>

## FHierarchyTableColumn_Mask::GetColumnId

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/MaskProfile/MaskProfileColumn.h, строка 12 · function

```
FName FHierarchyTableColumn_Mask::GetColumnId() const
```

Возвращает результат FName с аргументами "Mask". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–12

```
12 Возвращает FName("Mask")
```

<a id="sym-213497"></a>

## FHierarchyTableColumn_Mask::GetColumnLabel

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/MaskProfile/MaskProfileColumn.h, строка 13 · function

```
FText FHierarchyTableColumn_Mask::GetColumnLabel() const
```

Возвращает результат LOCTEXT с аргументами "MaskLabel", "Mask". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–13

```
13 Возвращает LOCTEXT("MaskLabel", "Mask")
```

<a id="sym-213498"></a>

## FHierarchyTableColumn_Mask::GetColumnSize

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/MaskProfile/MaskProfileColumn.h, строка 14 · function

```
float FHierarchyTableColumn_Mask::GetColumnSize() const
```

AST · строки 14–14

```
14 Возвращает 1.0f
```

<a id="sym-213499"></a>

## FHierarchyTableColumn_Mask::CreateEntryWidget

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/MaskProfile/MaskProfileColumn.h, строка 16 · prototype

```
TSharedRef<SWidget> FHierarchyTableColumn_Mask::CreateEntryWidget(TObjectPtr<UHierarchyTable> HierarchyTable,int32 EntryIndex)
```

[Разбор связанной реализации](symbols-0214.md#sym-213489)

<a id="sym-213500"></a>

## FHierarchyTableColumn_Mask::CreateHeaderWidget

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/MaskProfile/MaskProfileColumn.h, строка 17 · prototype

```
TSharedRef<SWidget> FHierarchyTableColumn_Mask::CreateHeaderWidget()
```

[Разбор связанной реализации](symbols-0214.md#sym-213495)

<a id="sym-213501"></a>

## FHierarchyTableSkeletonTableTypeDetailsCustomization::MakeInstance

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeDetailsCustomization.cpp, строка 11 · function

```
TSharedRef<IPropertyTypeCustomization> FHierarchyTableSkeletonTableTypeDetailsCustomization::MakeInstance()
```

AST · строки 11–14

```
13 Возвращает MakeShareable(new FHierarchyTableSkeletonTableTypeDetailsCustomization())
```

<a id="sym-213502"></a>

## FHierarchyTableSkeletonTableTypeDetailsCustomization::CustomizeHeader

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeDetailsCustomization.cpp, строка 16 · function

```
void FHierarchyTableSkeletonTableTypeDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-213503"></a>

## FHierarchyTableSkeletonTableTypeDetailsCustomization::CustomizeChildren

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeDetailsCustomization.cpp, строка 20 · function

```
void FHierarchyTableSkeletonTableTypeDetailsCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 20–60

```
22 Объявляет — TArray<UObject*> EditingObjects;
23 Вызывает StructPropertyHandle->GetOuterObjects(EditingObjects)
25 Если (EditingObjects.Num() != 1)
27   Завершает вызов без значения
30 Объявляет — TObjectPtr<UHierarchyTable> HierarchyTable = CastChecked<UHierarchyTable>(EditingObjects[0]);
32 Если (StructPropertyHandle->IsValidHandle())
34   Объявляет — uint32 NumChildren = 0;
36   Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
38   Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ChildIndex++)
40     Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
42     Если (ChildHandle->IsValidHandle())
44       Если (ChildHandle->GetProperty()->GetFName() == GET_MEMBER_NAME_CHECKED(FHierarchyTable_TableType_Skeleton, Skeleton))
46         Вызывает ChildHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([HierarchyTable]() { FHierarchyTableEditorModule& HierarchyTableModule = FModuleManager::LoadModuleChecked<FHierarchyTableEditorModule>("HierarchyTableEditor"); const TObjectPtr<UHierarchyTable_TableTypeHandler> HierarchyTableHandler = HierarchyTableModule.CreateTableHandler(HierarchyTable); check(HierarchyTableHandler); HierarchyTableHandler->ConstructHierarchy(); }))
56       Вызывает StructBuilder.AddProperty(ChildHandle)
```

<a id="sym-213504"></a>

## FHierarchyTableSkeletonTableTypeDetailsCustomization::CustomizeChildren::__anon319b7c360102

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeDetailsCustomization.cpp, строка 47 · function

```
FHierarchyTableSkeletonTableTypeDetailsCustomization::CustomizeChildren::__anon319b7c360102()
```

Лямбда AST · строки 47–53

```
46 Захват лямбды — [HierarchyTable]
48 Объявляет — FHierarchyTableEditorModule& HierarchyTableModule = FModuleManager::LoadModuleChecked<FHierarchyTableEditorModule>("HierarchyTableEditor");
49 Объявляет — const TObjectPtr<UHierarchyTable_TableTypeHandler> HierarchyTableHandler = HierarchyTableModule.CreateTableHandler(HierarchyTable);
50 Вызывает check(HierarchyTableHandler)
52 Вызывает HierarchyTableHandler->ConstructHierarchy()
```

<a id="sym-213505"></a>

## FHierarchyTableSkeletonTableTypeDetailsCustomization::MakeInstance

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeDetailsCustomization.h, строка 12 · prototype

```
TSharedRef<IPropertyTypeCustomization> FHierarchyTableSkeletonTableTypeDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0214.md#sym-213501)

<a id="sym-213506"></a>

## FHierarchyTableSkeletonTableTypeDetailsCustomization::CustomizeHeader

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeDetailsCustomization.h, строка 15 · prototype

```
void FHierarchyTableSkeletonTableTypeDetailsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0214.md#sym-213502)

Комментарий исходника

```
IPropertyTypeCustomization
```

<a id="sym-213507"></a>

## FHierarchyTableSkeletonTableTypeDetailsCustomization::CustomizeChildren

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeDetailsCustomization.h, строка 16 · prototype

```
void FHierarchyTableSkeletonTableTypeDetailsCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0214.md#sym-213503)

<a id="sym-213508"></a>

## UHierarchyTable_TableTypeHandler_Skeleton::GetEntryIcon

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeHandler.cpp, строка 30 · function

```
FSlateIcon UHierarchyTable_TableTypeHandler_Skeleton::GetEntryIcon(const int32 EntryIndex) const
```

AST · строки 30–46

```
32 Объявляет — const FHierarchyTableEntryData* const Entry = HierarchyTable->GetTableEntry(EntryIndex);
33 Объявляет — const FHierarchyTable_TablePayloadType_Skeleton& EntryTablePayload = Entry->TablePayload.Get<FHierarchyTable_TablePayloadType_Skeleton>();
35 Выбор ветви — switch (EntryTablePayload.EntryType)
37   Ветка ESkeletonHierarchyTable_TablePayloadEntryType::Bone
38     Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "SkeletonTree.Bone")
39   Ветка ESkeletonHierarchyTable_TablePayloadEntryType::Curve
40     Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "AnimGraph.Attribute.Curves.Icon")
41   Ветка ESkeletonHierarchyTable_TablePayloadEntryType::Attribute
42     Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "AnimGraph.Attribute.Attributes.Icon")
45 Возвращает FSlateIcon()
```

<a id="sym-213509"></a>

## UHierarchyTable_TableTypeHandler_Skeleton::GetEntryIconColor

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeHandler.cpp, строка 48 · function

```
FSlateColor UHierarchyTable_TableTypeHandler_Skeleton::GetEntryIconColor(const int32 EntryIndex) const
```

AST · строки 48–64

```
50 Объявляет — const FHierarchyTableEntryData* const Entry = HierarchyTable->GetTableEntry(EntryIndex);
51 Объявляет — const FHierarchyTable_TablePayloadType_Skeleton& EntryTablePayload = Entry->TablePayload.Get<FHierarchyTable_TablePayloadType_Skeleton>();
53 Выбор ветви — switch (EntryTablePayload.EntryType)
55   Ветка ESkeletonHierarchyTable_TablePayloadEntryType::Bone
56     Возвращает FSlateColor::UseForeground()
57   Ветка ESkeletonHierarchyTable_TablePayloadEntryType::Curve
58     Возвращает FAppStyle::GetSlateColor("AnimGraph.Attribute.Curves.Color")
59   Ветка ESkeletonHierarchyTable_TablePayloadEntryType::Attribute
60     Возвращает FAppStyle::GetSlateColor("AnimGraph.Attribute.Attributes.Color")
63 Возвращает FSlateColor::UseForeground()
```

<a id="sym-213510"></a>

## UHierarchyTable_TableTypeHandler_Skeleton::ExtendContextMenu

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeHandler.cpp, строка 66 · function

```
void UHierarchyTable_TableTypeHandler_Skeleton::ExtendContextMenu(FMenuBuilder & MenuBuilder,IHierarchyTable & HierarchyTableView) const
```

AST · строки 66–188

```
68 Объявляет — const int32 SelectedIndex = HierarchyTableView.GetSelectedEntryIndex();
70 Объявляет — const FHierarchyTableEntryData* EntryData = HierarchyTable->GetTableEntry(SelectedIndex);
71 Вызывает check(EntryData)
73 Объявляет — const FHierarchyTable_TablePayloadType_Skeleton& EntryMetadata = EntryData->GetMetadata<FHierarchyTable_TablePayloadType_Skeleton>();
75 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
77 Объявляет — const FHierarchyTable_TableType_Skeleton TableMetadata = HierarchyTable->GetTableMetadata<FHierarchyTable_TableType_Skeleton>();
79 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddCurve_Label", "Add Curve"), LOCTEXT("AddCurve_Tooltip", "Add a new curve entry parented to this entry"), FNewMenuDelegate::CreateLambda([this, SelectedIndex, &HierarchyTableView, &PersonaModule, TableMetadata](FMenuBuilder& InSubMenuBuilder) { InSubMenuBuilder.BeginSection(NAME_None, LOCTEXT("NewCurveSection", "New Curve")); { InSubMenuBuilder.AddWidget( SNew(SBox) .Padding(FMargin(8.0f, 0.0f)) [ SNew(SEditableTextBox) .Text(LOCTEXT("NewCurveDefault", "NewCurve")) .OnTextCommitted_Lambda([this, SelectedIndex, &HierarchyTableView](const FText& InText, ETextCommit::Type InTextCommit) { if (InTextCommit == ETextCommit::OnEnter) { const int32 ParentIndex = SelectedIndex == INDEX_NONE ? 0 : SelectedIndex; AddCurve(ParentIndex, FName(InText.ToString())); } }) .OnVerifyTextChanged_Lambda([this](const FText& InNewText, FText& OutErrorMessage) -> bool { if (InNewText.IsEmpty()) { OutErrorMessage = LOCTEXT("CurveNameEmpty", "Name can't be empty."); return false; } if (HierarchyTable->HasIdentifier(FName(InNewText.ToString()))) { OutErrorMessage = LOCTEXT("CurveNameExists", "Name already exists in the hierarchy."); return false; } return true; }) ], FText::GetEmpty(), true); } InSubMenuBuilder.EndSection(); InSubMenuBuilder.BeginSection(NAME_None, LOCTEXT("ExistingCurveSection", "Existing Curve")); { InSubMenuBuilder.AddWidget( PersonaModule.CreateMultiCurvePicker(TableMetadata.Skeleton, FOnCurvesPicked::CreateLambda([this, SelectedIndex, &HierarchyTableView](const TConstArrayView<FName> InCurves) { FSlateApplication::Get().DismissAllMenus(); const int32 ParentIndex = SelectedIndex == INDEX_NONE ? 0 : SelectedIndex; for (FName Curve : InCurves) { AddCurve(ParentIndex, Curve); } }), FIsCurveNameMarkedForExclusion::CreateLambda([this](const FName& InName) { return HierarchyTable->HasIdentifier(InName); })), FText::GetEmpty(), true); } InSubMenuBuilder.EndSection(); }) )
145 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AddAttribute_Label", "Add Attribute"), LOCTEXT("AddAttribut_Tooltip", "Add a new attribute entry parented to this entry"), FNewMenuDelegate::CreateLambda([this, SelectedIndex, &HierarchyTableView, &PersonaModule, TableMetadata](FMenuBuilder& InSubMenuBuilder) { InSubMenuBuilder.BeginSection(NAME_None, LOCTEXT("NewAttributeSection", "New Attribute")); { InSubMenuBuilder.AddWidget( SNew(SBox) .Padding(FMargin(8.0f, 0.0f)) [ SNew(SEditableTextBox) .Text(LOCTEXT("NewAttributeDefault", "NewAttribute")) .OnTextCommitted_Lambda([this, SelectedIndex, &HierarchyTableView](const FText& InText, ETextCommit::Type InTextCommit) { if (InTextCommit == ETextCommit::OnEnter) { const int32 ParentIndex = SelectedIndex == INDEX_NONE ? 0 : SelectedIndex; AddAttribute(ParentIndex, FName(InText.ToString())); } }) .OnVerifyTextChanged_Lambda([this](const FText& InNewText, FText& OutErrorMessage) -> bool { if (InNewText.IsEmpty()) { OutErrorMessage = LOCTEXT("RenameEmpty", "Name can't be empty."); return false; } if (HierarchyTable->HasIdentifier(FName(InNewText.ToString()))) { OutErrorMessage = LOCTEXT("RenameExists", "Name already exists in the hierarchy."); return false; } return true; }) ], FText::GetEmpty(), true); } InSubMenuBuilder.EndSection(); }) )
```

<a id="sym-213511"></a>

## UHierarchyTable_TableTypeHandler_Skeleton::ExtendContextMenu::__anon9be464150102

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeHandler.cpp, строка 83 · function

```
UHierarchyTable_TableTypeHandler_Skeleton::ExtendContextMenu::__anon9be464150102(FMenuBuilder& InSubMenuBuilder)
```

Лямбда AST · строки 83–142

```
82 Захват лямбды — [this, SelectedIndex, &HierarchyTableView, &PersonaModule, TableMetadata]
84 Вызывает InSubMenuBuilder.BeginSection(NAME_None, LOCTEXT("NewCurveSection", "New Curve"))
86 Вызывает InSubMenuBuilder.AddWidget( SNew(SBox) .Padding(FMargin(8.0f, 0.0f)) [ SNew(SEditableTextBox) .Text(LOCTEXT("NewCurveDefault", "NewCurve")) .OnTextCommitted_Lambda([this, SelectedIndex, &HierarchyTableView](const FText& InText, ETextCommit::Type InTextCommit) { if (InTextCommit == ETextCommit::OnEnter) { const int32 ParentIndex = SelectedIndex == INDEX_NONE ? 0 : SelectedIndex; AddCurve(ParentIndex, FName(InText.ToString())); } }) .OnVerifyTextChanged_Lambda([this](const FText& InNewText, FText& OutErrorMessage) -> bool { if (InNewText.IsEmpty()) { OutErrorMessage = LOCTEXT("CurveNameEmpty", "Name can't be empty."); return false; } if (HierarchyTable->HasIdentifier(FName(InNewText.ToString()))) { OutErrorMessage = LOCTEXT("CurveNameExists", "Name already exists in the hierarchy."); return false; } return true; }) ], FText::GetEmpty(), true)
119 Вызывает InSubMenuBuilder.EndSection()
121 Вызывает InSubMenuBuilder.BeginSection(NAME_None, LOCTEXT("ExistingCurveSection", "Existing Curve"))
123 Вызывает InSubMenuBuilder.AddWidget( PersonaModule.CreateMultiCurvePicker(TableMetadata.Skeleton, FOnCurvesPicked::CreateLambda([this, SelectedIndex, &HierarchyTableView](const TConstArrayView<FName> InCurves) { FSlateApplication::Get().DismissAllMenus(); const int32 ParentIndex = SelectedIndex == INDEX_NONE ? 0 : SelectedIndex; for (FName Curve : InCurves) { AddCurve(ParentIndex, Curve); } }), FIsCurveNameMarkedForExclusion::CreateLambda([this](const FName& InName) { return HierarchyTable->HasIdentifier(InName); })), FText::GetEmpty(), true)
141 Вызывает InSubMenuBuilder.EndSection()
```

<a id="sym-213512"></a>

## UHierarchyTable_TableTypeHandler_Skeleton::ExtendContextMenu::__anon9be464150102::__anon9be464150202

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeHandler.cpp, строка 93 · function

```
UHierarchyTable_TableTypeHandler_Skeleton::ExtendContextMenu::__anon9be464150102::__anon9be464150202(const FText& InText, ETextCommit::Type InTextCommit)
```

Лямбда AST · строки 93–99

```
92 Захват лямбды — [this, SelectedIndex, &HierarchyTableView]
94 Если (InTextCommit == ETextCommit::OnEnter)
96   Объявляет — const int32 ParentIndex = SelectedIndex == INDEX_NONE ? 0 : SelectedIndex;
97   Вызывает AddCurve(ParentIndex, FName(InText.ToString()))
```

<a id="sym-213513"></a>

## UHierarchyTable_TableTypeHandler_Skeleton::ExtendContextMenu::__anon9be464150102::__anon9be464150302

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeHandler.cpp, строка 101 · function

```
bool UHierarchyTable_TableTypeHandler_Skeleton::ExtendContextMenu::__anon9be464150102::__anon9be464150302(const FText& InNewText, FText& OutErrorMessage)
```

Лямбда AST · строки 101–115

```
100 Захват лямбды — [this]
102 Если (InNewText.IsEmpty())
104   Записывает в OutErrorMessage значение LOCTEXT("CurveNameEmpty", "Name can't be empty.")
105   Возвращает false
108 Если (HierarchyTable->HasIdentifier(FName(InNewText.ToString())))
110   Записывает в OutErrorMessage значение LOCTEXT("CurveNameExists", "Name already exists in the hierarchy.")
111   Возвращает false
114 Возвращает true
```

<a id="sym-213514"></a>

## UHierarchyTable_TableTypeHandler_Skeleton::ExtendContextMenu::__anon9be464150102::__anon9be464150402

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeHandler.cpp, строка 126 · function

```
UHierarchyTable_TableTypeHandler_Skeleton::ExtendContextMenu::__anon9be464150102::__anon9be464150402(const TConstArrayView<FName> InCurves)
```

Лямбда AST · строки 126–134

```
125 Захват лямбды — [this, SelectedIndex, &HierarchyTableView]
127 Вызывает FSlateApplication::Get().DismissAllMenus()
129 Объявляет — const int32 ParentIndex = SelectedIndex == INDEX_NONE ? 0 : SelectedIndex;
130 Перебор — for (FName Curve : InCurves)
132   Вызывает AddCurve(ParentIndex, Curve)
```

<a id="sym-213515"></a>

## UHierarchyTable_TableTypeHandler_Skeleton::ExtendContextMenu::__anon9be464150102::__anon9be464150502

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeHandler.cpp, строка 136 · function

```
UHierarchyTable_TableTypeHandler_Skeleton::ExtendContextMenu::__anon9be464150102::__anon9be464150502(const FName& InName)
```

Лямбда AST · строки 136–138

```
135 Захват лямбды — [this]
137 Возвращает HierarchyTable->HasIdentifier(InName)
```

<a id="sym-213516"></a>

## UHierarchyTable_TableTypeHandler_Skeleton::ExtendContextMenu::__anon9be464150602

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeHandler.cpp, строка 149 · function

```
UHierarchyTable_TableTypeHandler_Skeleton::ExtendContextMenu::__anon9be464150602(FMenuBuilder& InSubMenuBuilder)
```

Лямбда AST · строки 149–186

```
148 Захват лямбды — [this, SelectedIndex, &HierarchyTableView, &PersonaModule, TableMetadata]
150 Вызывает InSubMenuBuilder.BeginSection(NAME_None, LOCTEXT("NewAttributeSection", "New Attribute"))
152 Вызывает InSubMenuBuilder.AddWidget( SNew(SBox) .Padding(FMargin(8.0f, 0.0f)) [ SNew(SEditableTextBox) .Text(LOCTEXT("NewAttributeDefault", "NewAttribute")) .OnTextCommitted_Lambda([this, SelectedIndex, &HierarchyTableView](const FText& InText, ETextCommit::Type InTextCommit) { if (InTextCommit == ETextCommit::OnEnter) { const int32 ParentIndex = SelectedIndex == INDEX_NONE ? 0 : SelectedIndex; AddAttribute(ParentIndex, FName(InText.ToString())); } }) .OnVerifyTextChanged_Lambda([this](const FText& InNewText, FText& OutErrorMessage) -> bool { if (InNewText.IsEmpty()) { OutErrorMessage = LOCTEXT("RenameEmpty", "Name can't be empty."); return false; } if (HierarchyTable->HasIdentifier(FName(InNewText.ToString()))) { OutErrorMessage = LOCTEXT("RenameExists", "Name already exists in the hierarchy."); return false; } return true; }) ], FText::GetEmpty(), true)
185 Вызывает InSubMenuBuilder.EndSection()
```

<a id="sym-213517"></a>

## UHierarchyTable_TableTypeHandler_Skeleton::ExtendContextMenu::__anon9be464150602::__anon9be464150702

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeHandler.cpp, строка 159 · function

```
UHierarchyTable_TableTypeHandler_Skeleton::ExtendContextMenu::__anon9be464150602::__anon9be464150702(const FText& InText, ETextCommit::Type InTextCommit)
```

Лямбда AST · строки 159–165

```
158 Захват лямбды — [this, SelectedIndex, &HierarchyTableView]
160 Если (InTextCommit == ETextCommit::OnEnter)
162   Объявляет — const int32 ParentIndex = SelectedIndex == INDEX_NONE ? 0 : SelectedIndex;
163   Вызывает AddAttribute(ParentIndex, FName(InText.ToString()))
```

<a id="sym-213518"></a>

## UHierarchyTable_TableTypeHandler_Skeleton::ExtendContextMenu::__anon9be464150602::__anon9be464150802

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeHandler.cpp, строка 167 · function

```
bool UHierarchyTable_TableTypeHandler_Skeleton::ExtendContextMenu::__anon9be464150602::__anon9be464150802(const FText& InNewText, FText& OutErrorMessage)
```

Лямбда AST · строки 167–181

```
166 Захват лямбды — [this]
168 Если (InNewText.IsEmpty())
170   Записывает в OutErrorMessage значение LOCTEXT("RenameEmpty", "Name can't be empty.")
171   Возвращает false
174 Если (HierarchyTable->HasIdentifier(FName(InNewText.ToString())))
176   Записывает в OutErrorMessage значение LOCTEXT("RenameExists", "Name already exists in the hierarchy.")
177   Возвращает false
180 Возвращает true
```

<a id="sym-213519"></a>

## UHierarchyTable_TableTypeHandler_Skeleton::ConstructHierarchy

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeHandler.cpp, строка 190 · function

```
void UHierarchyTable_TableTypeHandler_Skeleton::ConstructHierarchy()
```

AST · строки 190–220

```
192 Вызывает HierarchyTable->EmptyTable()
194 Объявляет — const FHierarchyTable_TableType_Skeleton& SkeletonTableType = HierarchyTable->GetTableMetadata<FHierarchyTable_TableType_Skeleton>();
195 Вызывает check(SkeletonTableType.Skeleton)
197 Объявляет — FInstancedStruct DefaultEntry = HierarchyTable->CreateDefaultValue();
199 Объявляет — FInstancedStruct DefaultTablePayload;
200 Вызывает DefaultTablePayload.InitializeAs<FHierarchyTable_TablePayloadType_Skeleton>()
201 Записывает в DefaultTablePayload.GetMutable<FHierarchyTable_TablePayloadType_Skeleton>().EntryType значение ESkeletonHierarchyTable_TablePayloadEntryType::Bone
203 Объявляет — FReferenceSkeleton RefSkeleton = SkeletonTableType.Skeleton->GetReferenceSkeleton();
205 Объявляет — TArray<FHierarchyTableEntryData> EntriesToAdd;
207 Цикл — for (int32 BoneIndex = 0; BoneIndex < RefSkeleton.GetNum(); ++BoneIndex)
209   Объявляет — FHierarchyTableEntryData EntryData;
210   Записывает в EntryData.Parent значение RefSkeleton.GetParentIndex(BoneIndex)
211   Записывает в EntryData.Identifier значение RefSkeleton.GetBoneName(BoneIndex)
212   Записывает в EntryData.TablePayload значение DefaultTablePayload
213   Записывает в EntryData.Payload значение BoneIndex == 0 ? DefaultEntry : TOptional<FInstancedStruct>()
214   Записывает в EntryData.OwnerTable значение HierarchyTable
216   Вызывает EntriesToAdd.Add(EntryData)
219 Вызывает HierarchyTable->AddBulkEntries(EntriesToAdd)
```

<a id="sym-213520"></a>

## UHierarchyTable_TableTypeHandler_Skeleton::FactoryConfigureProperties

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeHandler.cpp, строка 222 · function

```
bool UHierarchyTable_TableTypeHandler_Skeleton::FactoryConfigureProperties(FInstancedStruct & TableType) const
```

AST · строки 222–256

```
224 Объявляет — FHierarchyTable_TableType_Skeleton& SkeletonTableType = TableType.GetMutable<FHierarchyTable_TableType_Skeleton>();
226 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
228 Объявляет — TSharedPtr<class SWindow> PickerWindow;
230 Объявляет — FAssetPickerConfig AssetPickerConfig;
231 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(USkeleton::StaticClass()->GetClassPathName())
232 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
233 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateLambda([&](const FAssetData& SelectedAsset) { SkeletonTableType.Skeleton = Cast<USkeleton>(SelectedAsset.GetAsset()); PickerWindow->RequestDestroyWindow(); })
239 Записывает в PickerWindow значение SNew(SWindow) .Title(INVTEXT("Pick Skeleton")) .ClientSize(FVector2D(500, 600)) .SupportsMinimize(false) .SupportsMaximize(false) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] ]
252 Вызывает GEditor->EditorAddModalWindow(PickerWindow.ToSharedRef())
253 Вызывает PickerWindow.Reset()
255 Возвращает SkeletonTableType.Skeleton != nullptr
```

<a id="sym-213521"></a>

## UHierarchyTable_TableTypeHandler_Skeleton::FactoryConfigureProperties::__anon9be464150902

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeHandler.cpp, строка 234 · function

```
UHierarchyTable_TableTypeHandler_Skeleton::FactoryConfigureProperties::__anon9be464150902(const FAssetData& SelectedAsset)
```

Лямбда AST · строки 234–237

```
233 Захват лямбды — [&]
235 Записывает в SkeletonTableType.Skeleton значение Cast<USkeleton>(SelectedAsset.GetAsset())
236 Вызывает PickerWindow->RequestDestroyWindow()
```

<a id="sym-213522"></a>

## UHierarchyTable_TableTypeHandler_Skeleton::ExtendToolbar

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeHandler.cpp, строка 258 · function

```
void UHierarchyTable_TableTypeHandler_Skeleton::ExtendToolbar(UToolMenu * ToolMenu,IHierarchyTable & HierarchyTableView) const
```

AST · строки 258–260

```
259 Пустое тело функции.
```

<a id="sym-213523"></a>

## UHierarchyTable_TableTypeHandler_Skeleton::AddCurve

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeHandler.cpp, строка 262 · function

```
void UHierarchyTable_TableTypeHandler_Skeleton::AddCurve(const int32 ParentIndex,const FName Identifier) const
```

AST · строки 262–282

```
264 Объявляет — FScopedTransaction AddCurveTransaction(LOCTEXT("AddCurveTransaction", "Add Curve Entry"));
265 Вызывает HierarchyTable->Modify()
267 Объявляет — FHierarchyTableEntryData NewEntry;
268 Записывает в NewEntry.Parent значение ParentIndex
269 Записывает в NewEntry.Identifier значение Identifier
270 Записывает в NewEntry.Payload значение TOptional<FInstancedStruct>()
271 Записывает в NewEntry.OwnerTable значение HierarchyTable
273 Объявляет — FInstancedStruct TablePayload;
274 Вызывает TablePayload.InitializeAs<FHierarchyTable_TablePayloadType_Skeleton>()
275 Объявляет — FHierarchyTable_TablePayloadType_Skeleton& SkeletonTablePayload = TablePayload.GetMutable<FHierarchyTable_TablePayloadType_Skeleton>();
276 Записывает в SkeletonTablePayload.EntryType значение ESkeletonHierarchyTable_TablePayloadEntryType::Curve
278 Записывает в NewEntry.TablePayload значение TablePayload
281 Вызывает HierarchyTable->AddEntry(NewEntry)
```

<a id="sym-213524"></a>

## UHierarchyTable_TableTypeHandler_Skeleton::AddAttribute

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeHandler.cpp, строка 284 · function

```
void UHierarchyTable_TableTypeHandler_Skeleton::AddAttribute(const int32 ParentIndex,const FName Identifier) const
```

AST · строки 284–304

```
286 Объявляет — FScopedTransaction AddAttributeTransaction(LOCTEXT("AddAttributeTransaction", "Add Attribute Entry"));
287 Вызывает HierarchyTable->Modify()
289 Объявляет — FHierarchyTableEntryData NewEntry;
290 Записывает в NewEntry.Parent значение ParentIndex
291 Записывает в NewEntry.Identifier значение Identifier
292 Записывает в NewEntry.Payload значение TOptional<FInstancedStruct>()
293 Записывает в NewEntry.OwnerTable значение HierarchyTable
295 Объявляет — FInstancedStruct TablePayload;
296 Вызывает TablePayload.InitializeAs<FHierarchyTable_TablePayloadType_Skeleton>()
297 Объявляет — FHierarchyTable_TablePayloadType_Skeleton& SkeletonTablePayload = TablePayload.GetMutable<FHierarchyTable_TablePayloadType_Skeleton>();
298 Записывает в SkeletonTablePayload.EntryType значение ESkeletonHierarchyTable_TablePayloadEntryType::Attribute
300 Записывает в NewEntry.TablePayload значение TablePayload
303 Вызывает HierarchyTable->AddEntry(NewEntry)
```

<a id="sym-213525"></a>

## UHierarchyTable_TableTypeHandler_Skeleton::CanRenameEntry

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeHandler.cpp, строка 306 · function

```
bool UHierarchyTable_TableTypeHandler_Skeleton::CanRenameEntry(const int32 EntryIndex) const
```

AST · строки 306–317

```
308 Если (const FHierarchyTableEntryData* const Entry = HierarchyTable->GetTableEntry(EntryIndex))
310   Объявляет — const FHierarchyTable_TablePayloadType_Skeleton& EntryMetadata = Entry->GetMetadata<FHierarchyTable_TablePayloadType_Skeleton>();
311   Объявляет — const ESkeletonHierarchyTable_TablePayloadEntryType EntryType = EntryMetadata.EntryType;
313   Возвращает EntryType == ESkeletonHierarchyTable_TablePayloadEntryType::Curve || EntryType == ESkeletonHierarchyTable_TablePayloadEntryType::Attribute
316 Возвращает false
```

<a id="sym-213526"></a>

## UHierarchyTable_TableTypeHandler_Skeleton::CanRemoveEntry

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeHandler.cpp, строка 319 · function

```
bool UHierarchyTable_TableTypeHandler_Skeleton::CanRemoveEntry(const int32 EntryIndex) const
```

AST · строки 319–330

```
321 Если (const FHierarchyTableEntryData* const Entry = HierarchyTable->GetTableEntry(EntryIndex))
323   Объявляет — const FHierarchyTable_TablePayloadType_Skeleton& EntryMetadata = Entry->GetMetadata<FHierarchyTable_TablePayloadType_Skeleton>();
324   Объявляет — const ESkeletonHierarchyTable_TablePayloadEntryType EntryType = EntryMetadata.EntryType;
326   Возвращает EntryType == ESkeletonHierarchyTable_TablePayloadEntryType::Curve || EntryType == ESkeletonHierarchyTable_TablePayloadEntryType::Attribute
329 Возвращает false
```

<a id="sym-213527"></a>

## UHierarchyTable_TableTypeHandler_Skeleton::ConstructHierarchy

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeHandler.h, строка 15 · prototype

```
void UHierarchyTable_TableTypeHandler_Skeleton::ConstructHierarchy()
```

[Разбор связанной реализации](symbols-0214.md#sym-213519)

<a id="sym-213528"></a>

## UHierarchyTable_TableTypeHandler_Skeleton::FactoryConfigureProperties

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeHandler.h, строка 17 · prototype

```
bool UHierarchyTable_TableTypeHandler_Skeleton::FactoryConfigureProperties(FInstancedStruct & TableType) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213520)

<a id="sym-213529"></a>

## UHierarchyTable_TableTypeHandler_Skeleton::ExtendToolbar

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeHandler.h, строка 19 · prototype

```
void UHierarchyTable_TableTypeHandler_Skeleton::ExtendToolbar(UToolMenu * ToolMenu,IHierarchyTable & HierarchyTableView) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213522)

<a id="sym-213530"></a>

## UHierarchyTable_TableTypeHandler_Skeleton::ExtendContextMenu

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeHandler.h, строка 21 · prototype

```
void UHierarchyTable_TableTypeHandler_Skeleton::ExtendContextMenu(FMenuBuilder & MenuBuilder,IHierarchyTable & HierarchyTableView) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213510)

<a id="sym-213531"></a>

## UHierarchyTable_TableTypeHandler_Skeleton::GetEntryIcon

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeHandler.h, строка 23 · prototype

```
FSlateIcon UHierarchyTable_TableTypeHandler_Skeleton::GetEntryIcon(const int32 EntryIndex) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213508)

<a id="sym-213532"></a>

## UHierarchyTable_TableTypeHandler_Skeleton::GetEntryIconColor

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeHandler.h, строка 25 · prototype

```
FSlateColor UHierarchyTable_TableTypeHandler_Skeleton::GetEntryIconColor(const int32 EntryIndex) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213509)

<a id="sym-213533"></a>

## UHierarchyTable_TableTypeHandler_Skeleton::CanRenameEntry

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeHandler.h, строка 27 · prototype

```
bool UHierarchyTable_TableTypeHandler_Skeleton::CanRenameEntry(const int32 EntryIndex) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213525)

<a id="sym-213534"></a>

## UHierarchyTable_TableTypeHandler_Skeleton::CanRemoveEntry

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeHandler.h, строка 29 · prototype

```
bool UHierarchyTable_TableTypeHandler_Skeleton::CanRemoveEntry(const int32 EntryIndex) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213526)

<a id="sym-213535"></a>

## UHierarchyTable_TableTypeHandler_Skeleton::AddCurve

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeHandler.h, строка 32 · prototype

```
void UHierarchyTable_TableTypeHandler_Skeleton::AddCurve(const int32 ParentIndex,const FName Identifier) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213523)

<a id="sym-213536"></a>

## UHierarchyTable_TableTypeHandler_Skeleton::AddAttribute

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Private/SkeletonHierarchyTableTypeHandler.h, строка 34 · prototype

```
void UHierarchyTable_TableTypeHandler_Skeleton::AddAttribute(const int32 ParentIndex,const FName Identifier) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213524)

<a id="sym-213537"></a>

## FHierarchyTableAnimationEditorModule::StartupModule

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Public/HierarchyTableAnimationEditorModule.h, строка 11 · prototype

```
void FHierarchyTableAnimationEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0214.md#sym-213487)

<a id="sym-213538"></a>

## FHierarchyTableAnimationEditorModule::ShutdownModule

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Editor/Public/HierarchyTableAnimationEditorModule.h, строка 13 · prototype

```
void FHierarchyTableAnimationEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0214.md#sym-213488)

<a id="sym-213539"></a>

## FAnimNode_BlendProfileLayeredBlend::Initialize_AnyThread

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/AnimNode_BlendProfileLayeredBlend.cpp, строка 17 · function

```
void FAnimNode_BlendProfileLayeredBlend::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 17–24

```
19 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Initialize_AnyThread)
20 Вызывает FAnimNode_Base::Initialize_AnyThread(Context)
22 Вызывает BasePose.Initialize(Context)
23 Вызывает BlendPose.Initialize(Context)
```

<a id="sym-213540"></a>

## FAnimNode_BlendProfileLayeredBlend::ArePerBoneBlendWeightsValid

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/AnimNode_BlendProfileLayeredBlend.cpp, строка 26 · function

```
bool FAnimNode_BlendProfileLayeredBlend::ArePerBoneBlendWeightsValid(const USkeleton * InSkeleton) const
```

AST с фрагментами · строки 26–38

```
28 Возвращает InSkeleton != nullptr && InSkeleton->GetGuid() == SkeletonGuid && InSkeleton->GetVirtualBoneGuid() == VirtualBoneGuid && CachedBlendProfile == BlendProfileAsset #if WITH_EDITOR /* Support editor-only live updating blend weights when the blend profile values change */ && (BlendProfileAsset && !BlendProfileAsset->IsCachedDataStale())
35 Операция — #else
36 Операция — ;
37 Операция — #endif
```

<a id="sym-213541"></a>

## FAnimNode_BlendProfileLayeredBlend::UpdateCachedBoneData

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/AnimNode_BlendProfileLayeredBlend.cpp, строка 39 · function

```
void FAnimNode_BlendProfileLayeredBlend::UpdateCachedBoneData(const FBoneContainer & RequiredBones,USkeleton * Skeleton)
```

AST · строки 39–87

```
41 Если (ArePerBoneBlendWeightsValid(Skeleton) && RequiredBonesSerialNumber == RequiredBones.GetSerialNumber())
43   Завершает вызов без значения
46 Ветка препроцессора — #if WITH_EDITOR
47   Если (BlendProfileAsset && BlendProfileAsset->IsCachedDataStale())
49     Вызывает BlendProfileAsset->UpdateCachedData()
53 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_BlendProfileLayeredBlend_UpdateCachedBoneData)
55 Объявляет — const TArray<FBoneIndexType>& RequiredBoneIndices = RequiredBones.GetBoneIndicesArray();
56 Объявляет — const int32 NumRequiredBones = RequiredBoneIndices.Num();
59 Объявляет — const bool bBlendProfileValid = Skeleton && BlendProfileAsset && BlendProfileAsset->Type == EBlendProfileStandaloneType::BlendMask && BlendProfileAsset->GetSkeleton() == Skeleton;
60 Если (bBlendProfileValid)
62   Если (ensure(NumRequiredBones <= BlendProfileAsset->CachedBlendProfileData.GetBoneBlendWeights().Num()))
64     Вызывает DesiredBoneBlendWeights.SetNumUninitialized(NumRequiredBones)
65     Объявляет — const TArray<float>& BoneBlendWeights = BlendProfileAsset->CachedBlendProfileData.GetBoneBlendWeights();
66     Цикл — for (int32 RequiredBoneIndex = 0; RequiredBoneIndex < NumRequiredBones; ++RequiredBoneIndex)
68       Объявляет — const int32 SkeletonBoneIndex = RequiredBones.GetSkeletonIndex(FCompactPoseBoneIndex(RequiredBoneIndex));
69       Записывает в DesiredBoneBlendWeights[RequiredBoneIndex] значение BoneBlendWeights[SkeletonBoneIndex]
76 Вызывает CurrentBoneBlendWeights.Reset(DesiredBoneBlendWeights.Num())
77 Вызывает CurrentBoneBlendWeights.AddZeroed(DesiredBoneBlendWeights.Num())
80 Вызывает UpdateDesiredBoneWeight()
83 Записывает в SkeletonGuid значение Skeleton ? Skeleton->GetGuid() : FGuid()
84 Записывает в VirtualBoneGuid значение Skeleton ? Skeleton->GetVirtualBoneGuid() : FGuid()
85 Записывает в RequiredBonesSerialNumber значение RequiredBones.GetSerialNumber()
86 Записывает в CachedBlendProfile значение BlendProfileAsset
```

<a id="sym-213542"></a>

## FAnimNode_BlendProfileLayeredBlend::CacheBones_AnyThread

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/AnimNode_BlendProfileLayeredBlend.cpp, строка 89 · function

```
void FAnimNode_BlendProfileLayeredBlend::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 89–97

```
91 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(CacheBones_AnyThread) BasePose.CacheBones(Context)
94 Вызывает BlendPose.CacheBones(Context)
96 Вызывает UpdateCachedBoneData(Context.AnimInstanceProxy->GetRequiredBones(), Context.AnimInstanceProxy->GetSkeleton())
```

<a id="sym-213543"></a>

## FAnimNode_BlendProfileLayeredBlend::Update_AnyThread

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/AnimNode_BlendProfileLayeredBlend.cpp, строка 99 · function

```
void FAnimNode_BlendProfileLayeredBlend::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 99–142

```
101 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Update_AnyThread)
103 Объявляет — bool RootMotionBlendPose = false;
104 Объявляет — float RootMotionWeight = 0.f;
105 Объявляет — const float RootMotionClearWeight = bBlendRootMotionBasedOnRootBone ? 0.f : 1.f;
107 Если (IsLODEnabled(Context.AnimInstanceProxy))
109   Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
111   Если (FAnimWeight::IsRelevant(BlendWeight))
113     Вызывает UpdateCachedBoneData(Context.AnimInstanceProxy->GetRequiredBones(), Context.AnimInstanceProxy->GetSkeleton())
114     Вызывает UpdateDesiredBoneWeight()
116     Если (bBlendRootMotionBasedOnRootBone && !CurrentBoneBlendWeights.IsEmpty())
118       Объявляет — const float NewRootMotionWeight = CurrentBoneBlendWeights[0];
119       Если (NewRootMotionWeight > ZERO_ANIMWEIGHT_THRESH)
121         Записывает в RootMotionWeight значение NewRootMotionWeight
122         Записывает в RootMotionBlendPose значение true
126     Объявляет — const float ThisPoseRootMotionWeight = RootMotionBlendPose ? RootMotionWeight : RootMotionClearWeight;
127     Вызывает BlendPose.Update(Context.FractionalWeightAndRootMotion(BlendWeight, ThisPoseRootMotionWeight))
132 Объявляет — const float BaseRootMotionWeight = 1.f - RootMotionWeight;
134 Если (BaseRootMotionWeight < ZERO_ANIMWEIGHT_THRESH)
136   Вызывает BasePose.Update(Context.FractionalWeightAndRootMotion(1.f, BaseRootMotionWeight))
138 Иначе
140   Вызывает BasePose.Update(Context)
```

<a id="sym-213544"></a>

## FAnimNode_BlendProfileLayeredBlend::Evaluate_AnyThread

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/AnimNode_BlendProfileLayeredBlend.cpp, строка 144 · function

```
void FAnimNode_BlendProfileLayeredBlend::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 144–390

```
146 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(Evaluate_AnyThread)
147 Вызывает ANIM_MT_SCOPE_CYCLE_COUNTER(BlendPosesInGraph, !IsInGameThread())
149 Объявляет — TObjectPtr<USkeleton> Skeleton = Output.AnimInstanceProxy->GetSkeleton();
150 Объявляет — const bool bBlendProfileValid = Skeleton && BlendProfileAsset && BlendProfileAsset->Type == EBlendProfileStandaloneType::BlendMask && BlendProfileAsset->GetSkeleton() == Skeleton;
152 Если (!FAnimWeight::IsRelevant(BlendWeight) || !bBlendProfileValid)
154   Вызывает BasePose.Evaluate(Output)
155   Завершает вызов без значения
158 Объявляет — FPoseContext BasePoseContext(Output);
159 Объявляет — FPoseContext BlendPoseContext(Output);
161 Вызывает BasePose.Evaluate(BasePoseContext)
162 Вызывает BlendPose.Evaluate(BlendPoseContext)
164 Объявляет — FAnimationPoseData BasePoseData(BasePoseContext);
165 Объявляет — FAnimationPoseData BlendPoseData(BlendPoseContext);
172 Объявляет — FQuat BaseRootRot = FQuat::Identity;
173 Объявляет — FQuat TargetRootRot = FQuat::Identity;
174 Объявляет — const FCompactPoseBoneIndex RootBoneIndex(0);
175 Если (RotationBlendSpace == EBlendProfileRotationBlendSpace::RootSpace)
177   Записывает в BaseRootRot значение BasePoseData.GetPose()[RootBoneIndex].GetRotation()
178   Записывает в TargetRootRot значение BlendPoseData.GetPose()[RootBoneIndex].GetRotation()
179   Вызывает BasePoseData.GetPose()[RootBoneIndex].SetRotation(FQuat::Identity)
180   Вызывает BlendPoseData.GetPose()[RootBoneIndex].SetRotation(FQuat::Identity)
183 Если (RotationBlendSpace != EBlendProfileRotationBlendSpace::LocalSpace)
185   Вызывает FAnimationRuntime::ConvertPoseToMeshRotation(BasePoseData.GetPose())
186   Вызывает FAnimationRuntime::ConvertPoseToMeshRotation(BlendPoseData.GetPose())
189 Вызывает FAnimationRuntime::BlendTwoPosesTogetherPerBone(BasePoseData.GetPose(), BlendPoseData.GetPose(), CurrentBoneBlendWeights, Output.Pose)
191 Если (RotationBlendSpace != EBlendProfileRotationBlendSpace::LocalSpace)
193   Вызывает FAnimationRuntime::ConvertMeshRotationPoseToLocalSpace(Output.Pose)
196 Если (RotationBlendSpace == EBlendProfileRotationBlendSpace::RootSpace)
198   Объявляет — const float RootBlendWeight = FMath::Clamp(CurrentBoneBlendWeights[0], 0.f, 1.f);
199   Объявляет — FQuat BlendedRootRot;
200   Если (!FAnimWeight::IsRelevant(RootBlendWeight))
202     Записывает в BlendedRootRot значение BaseRootRot
204   Иначе
204     Если (FAnimWeight::IsFullWeight(RootBlendWeight))
206       Записывает в BlendedRootRot значение TargetRootRot
208     Иначе
210       Записывает в BlendedRootRot значение FQuat::FastLerp(BaseRootRot, TargetRootRot, RootBlendWeight)
211       Вызывает BlendedRootRot.Normalize()
213   Вызывает Output.Pose[RootBoneIndex].SetRotation(BlendedRootRot)
219 Если (!bCustomCurveBlending)
221   Объявляет — const UE::Anim::TNamedValueArray<FDefaultAllocator, UE::Anim::FCurveElement>& CachedCurveMaskWeights = BlendProfileAsset->CachedBlendProfileData.GetCurveBlendWeights();
223   Вызывает Output.Curve.CopyFrom(BasePoseData.GetCurve())
225   Если (FAnimWeight::IsRelevant(BlendWeight))
227     Объявляет — FBlendedCurve FilteredCurves;
230     Вызывает UE::Anim::FNamedValueArrayUtils::Intersection( BlendPoseData.GetCurve(), CachedCurveMaskWeights, [this, &FilteredCurves](const UE::Anim::FCurveElement& InBlendElement, const UE::Anim::FCurveElement& InMaskElement) mutable { FilteredCurves.Add(InBlendElement.Name, InBlendElement.Value * InMaskElement.Value); })
239     Вызывает BlendPoseData.GetCurve().Combine(FilteredCurves)
242     Вызывает UE::Anim::FNamedValueArrayUtils::RemoveByPredicate( BlendPoseData.GetCurve(), CachedCurveMaskWeights, [](const UE::Anim::FCurveElement& InBaseElement, const UE::Anim::FCurveElement& InMaskElement) { const bool bKeep = InMaskElement.Value == 0.0; return bKeep; } )
253     Вызывает UE::Anim::FNamedValueArrayUtils::Union( Output.Curve, BlendPoseData.GetCurve(), [this](UE::Anim::FCurveElement& InOutBaseElement, const UE::Anim::FCurveElement& InBlendElement, UE::Anim::ENamedValueUnionFlags InFlags) { if (InFlags == UE::Anim::ENamedValueUnionFlags::BothArgsValid || InFlags == UE::Anim::ENamedValueUnionFlags::ValidArg1) { InOutBaseElement.Value = FMath::Lerp(InOutBaseElement.Value, InBlendElement.Value, BlendWeight); InOutBaseElement.Flags |= InBlendElement.Flags; // Should this only apply when the weight is relevant? } })
266 Иначе
268   Объявляет — float TargetPoseMaxWeight = 0.0f;
270   Перебор — for (const FCompactPoseBoneIndex BoneIndex : BlendPoseData.GetPose().ForEachBoneIndex())
272     Объявляет — const float BoneBlendWeight = FMath::Clamp(CurrentBoneBlendWeights[BoneIndex.GetInt()], 0.f, 1.f);
273     Записывает в TargetPoseMaxWeight значение FMath::Max(TargetPoseMaxWeight, BoneBlendWeight)
276   Объявляет — const FBlendedCurve* SourceCurves[] = { &BasePoseData.GetCurve(), &BlendPoseData.GetCurve() };
277   Объявляет — const float SourceWeights[] = { BlendWeight, TargetPoseMaxWeight };
279   Вызывает BlendCurves(SourceCurves, SourceWeights, Output.Curve, CurveBlendingOption)
284 Объявляет — const TArray<FBlendProfileStandaloneCachedData::FMaskedAttributeWeight>& CachedAttributeMaskWeights = BlendProfileAsset->CachedBlendProfileData.GetAttributeBlendWeights();
286 Объявляет — using namespace UE::Anim;
288 Объявляет — FStackAttributeContainer OutputAttributes;
322 Вызывает UE::Anim::Attributes::BlendAttributesPerBone(BasePoseData.GetAttributes(), BlendPoseData.GetAttributes(), CurrentBoneBlendWeights, OutputAttributes)
325 Перебор — for (const FBlendProfileStandaloneCachedData::FMaskedAttributeWeight& MaskedAttribute : CachedAttributeMaskWeights)
327   Объявляет — const TConstArrayView<TWeakObjectPtr<UScriptStruct>> UniqueTypes = OutputAttributes.GetUniqueTypes();
329   Цикл — for (int32 UniqueTypeIndex = 0; UniqueTypeIndex < UniqueTypes.Num(); ++UniqueTypeIndex)
331     Объявляет — const TConstArrayView<FAttributeId> AttributeKeys = OutputAttributes.GetKeys(UniqueTypeIndex);
332     Объявляет — const TConstArrayView<TWrappedAttribute<FAnimStackAllocator>> AttributeValues = OutputAttributes.GetValues(UniqueTypeIndex);
334     Объявляет — const TWeakObjectPtr<UScriptStruct> AttributeType = UniqueTypes[UniqueTypeIndex];
335     Объявляет — const IAttributeBlendOperator* Operator = UE::Anim::AttributeTypes::GetTypeOperator(AttributeType);
337     Объявляет — TWrappedAttribute<FAnimStackAllocator> DefaultData(AttributeType.Get());
338     Вызывает AttributeType->InitializeStruct(DefaultData.GetPtr<void>())
340     Объявляет — uint8* OutputData = OutputAttributes.Find(AttributeType.Get(), MaskedAttribute.Attribute);
341     Если (OutputData)
343       Объявляет — uint8* BaseData = BasePoseData.GetAttributes().Find(AttributeType.Get(), MaskedAttribute.Attribute);
344       Объявляет — uint8* BlendData = BlendPoseData.GetAttributes().Find(AttributeType.Get(), MaskedAttribute.Attribute);
346       Если (BaseData && BlendData)
354         Вызывает Operator->Interpolate(BaseData, BlendData, MaskedAttribute.Weight, OutputData)
356       Иначе
356         Если (BaseData && !BlendData)
364           Записывает в *OutputData значение *BaseData
366         Иначе
366           Если (!BaseData && BlendData)
374             Если (MaskedAttribute.Weight != 0.0f)
376               Вызывает Operator->Interpolate(DefaultData.GetPtr<void>(), BlendData, MaskedAttribute.Weight, OutputData)
379             Иначе
381               Вызывает OutputAttributes.Remove(AttributeType.Get(), MaskedAttribute.Attribute)
388 Вызывает Output.CustomAttributes.MoveFrom(OutputAttributes)
```

<a id="sym-213545"></a>

## FAnimNode_BlendProfileLayeredBlend::Evaluate_AnyThread::__anonafcd57910102

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/AnimNode_BlendProfileLayeredBlend.cpp, строка 234 · function

```
FAnimNode_BlendProfileLayeredBlend::Evaluate_AnyThread::__anonafcd57910102(const UE::Anim::FCurveElement& InBlendElement, const UE::Anim::FCurveElement& InMaskElement)
```

Лямбда AST · строки 234–236

```
233 Захват лямбды — [this, &FilteredCurves]
235 Вызывает FilteredCurves.Add(InBlendElement.Name, InBlendElement.Value * InMaskElement.Value)
```

<a id="sym-213546"></a>

## FAnimNode_BlendProfileLayeredBlend::Evaluate_AnyThread::__anonafcd57910202

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/AnimNode_BlendProfileLayeredBlend.cpp, строка 246 · function

```
FAnimNode_BlendProfileLayeredBlend::Evaluate_AnyThread::__anonafcd57910202(const UE::Anim::FCurveElement& InBaseElement, const UE::Anim::FCurveElement& InMaskElement)
```

Лямбда AST · строки 246–249

```
245 Захват лямбды — []
247 Объявляет — const bool bKeep = InMaskElement.Value == 0.0;
248 Возвращает bKeep
```

<a id="sym-213547"></a>

## FAnimNode_BlendProfileLayeredBlend::Evaluate_AnyThread::__anonafcd57910302

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/AnimNode_BlendProfileLayeredBlend.cpp, строка 257 · function

```
FAnimNode_BlendProfileLayeredBlend::Evaluate_AnyThread::__anonafcd57910302(UE::Anim::FCurveElement& InOutBaseElement, const UE::Anim::FCurveElement& InBlendElement, UE::Anim::ENamedValueUnionFlags InFlags)
```

Лямбда AST · строки 257–263

```
256 Захват лямбды — [this]
258 Если (InFlags == UE::Anim::ENamedValueUnionFlags::BothArgsValid || InFlags == UE::Anim::ENamedValueUnionFlags::ValidArg1)
260   Записывает в InOutBaseElement.Value значение FMath::Lerp(InOutBaseElement.Value, InBlendElement.Value, BlendWeight)
261   Обновляет InOutBaseElement.Flags операцией |= с InBlendElement.Flags
```

<a id="sym-213548"></a>

## FAnimNode_BlendProfileLayeredBlend::GatherDebugData

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/AnimNode_BlendProfileLayeredBlend.cpp, строка 392 · function

```
void FAnimNode_BlendProfileLayeredBlend::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 392–401

```
394 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_ANIMNODE(GatherDebugData)
396 Объявляет — TObjectPtr<USkeleton> Skeleton = DebugData.AnimInstance->CurrentSkeleton;
397 Объявляет — const bool bBlendProfileValid = Skeleton && BlendProfileAsset && BlendProfileAsset->Type == EBlendProfileStandaloneType::BlendMask && BlendProfileAsset->GetSkeleton() == Skeleton;
399 Вызывает BasePose.GatherDebugData(DebugData.BranchFlow(1.f))
400 Вызывает BlendPose.GatherDebugData(DebugData.BranchFlow(bBlendProfileValid ? BlendWeight : 0.0f))
```

<a id="sym-213549"></a>

## FAnimNode_BlendProfileLayeredBlend::UpdateDesiredBoneWeight

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/AnimNode_BlendProfileLayeredBlend.cpp, строка 403 · function

```
void FAnimNode_BlendProfileLayeredBlend::UpdateDesiredBoneWeight()
```

AST · строки 403–418

```
405 Вызывает check(CurrentBoneBlendWeights.Num() == DesiredBoneBlendWeights.Num())
407 Вызывает CurrentBoneBlendWeights.Init(0, CurrentBoneBlendWeights.Num())
409 Цикл — for (int32 BoneIndex = 0; BoneIndex < DesiredBoneBlendWeights.Num(); ++BoneIndex)
411   Объявляет — float TargetBlendWeight = BlendWeight * DesiredBoneBlendWeights[BoneIndex];
413   Если (FAnimWeight::IsRelevant(TargetBlendWeight))
415     Записывает в CurrentBoneBlendWeights[BoneIndex] значение TargetBlendWeight
```

<a id="sym-213550"></a>

## UBlendProfileStandalone::BeginDestroy

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/BlendProfileStandalone.cpp, строка 19 · function

```
void UBlendProfileStandalone::BeginDestroy()
```

AST · строки 19–27

```
21 Если (Skeleton && !IsTemplate())
23   Вызывает Skeleton->UnregisterOnSkeletonHierarchyChanged(this)
26 Вызывает Super::BeginDestroy()
```

<a id="sym-213551"></a>

## UBlendProfileStandalone::HandleSkeletonHierarchyChanged

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/BlendProfileStandalone.cpp, строка 29 · function

```
void UBlendProfileStandalone::HandleSkeletonHierarchyChanged()
```

AST · строки 29–33

```
31 Вызывает UpdateHierarchy()
32 Вызывает UpdateCachedData()
```

<a id="sym-213552"></a>

## UBlendProfileStandalone::UpdateHierarchy

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/BlendProfileStandalone.cpp, строка 35 · function

```
void UBlendProfileStandalone::UpdateHierarchy()
```

AST · строки 35–172

```
47 Если (!Table)
49   Завершает вызов без значения
52 Объявляет — const FHierarchyTable_TableType_Skeleton& Metadata = Table->GetTableMetadata<FHierarchyTable_TableType_Skeleton>();
53 Вызывает SetSkeleton(Metadata.Skeleton)
55 Если (Skeleton->GetGuid() == SkeletonHierarchyGuid && Skeleton->GetVirtualBoneGuid() == SkeletonVirtualBonesHierarchyGuid)
57   Завершает вызов без значения
59 Записывает в SkeletonHierarchyGuid значение Skeleton->GetGuid()
60 Записывает в SkeletonVirtualBonesHierarchyGuid значение Skeleton->GetVirtualBoneGuid()
62 Объявляет — const FReferenceSkeleton& RefSkeleton = GetSkeleton()->GetReferenceSkeleton();
63 Объявляет — const int32 BoneCount = RefSkeleton.GetNum();
65 Операция — struct FCurveAttributeBlendData { bool bIsCurve; FName Identifier; FName ParentIdentifier; TOptional<FInstancedStruct> Payload; }
73 Объявляет — TMap<FName, FInstancedStruct> BoneData;
74 Объявляет — TArray<FCurveAttributeBlendData> CurveAndAttributeData;
76 Перебор — for (const FHierarchyTableEntryData& TableEntry : Table->GetTableData())
78   Объявляет — const auto& EntryMetadata = TableEntry.GetMetadata<FHierarchyTable_TablePayloadType_Skeleton>();
79   Если (EntryMetadata.EntryType == ESkeletonHierarchyTable_TablePayloadEntryType::Bone)
81     Если (TableEntry.IsOverridden())
83       Вызывает BoneData.Add(TableEntry.Identifier, TableEntry.GetPayload().GetValue())
86   Если (EntryMetadata.EntryType == ESkeletonHierarchyTable_TablePayloadEntryType::Curve)
88     Вызывает check(TableEntry.HasParent())
89     Объявляет — const int32 ParentIndex = TableEntry.Parent;
91     Объявляет — const FHierarchyTableEntryData* ParentEntry = Table->GetTableEntry(ParentIndex);
92     Вызывает check(ParentEntry)
94     Вызывает CurveAndAttributeData.Add({ true, TableEntry.Identifier, ParentEntry->Identifier, TableEntry.GetPayload() })
96   Иначе
96     Если (EntryMetadata.EntryType == ESkeletonHierarchyTable_TablePayloadEntryType::Attribute)
98       Вызывает check(TableEntry.HasParent())
99       Объявляет — const int32 ParentIndex = TableEntry.Parent;
101       Объявляет — const FHierarchyTableEntryData* ParentEntry = Table->GetTableEntry(ParentIndex);
102       Вызывает check(ParentEntry)
104       Вызывает CurveAndAttributeData.Add({ false, TableEntry.Identifier, ParentEntry->Identifier, TableEntry.GetPayload() })
109 Вызывает Table->EmptyTable()
113 Объявляет — FInstancedStruct DefaultTablePayload;
114 Вызывает DefaultTablePayload.InitializeAs<FHierarchyTable_TablePayloadType_Skeleton>()
115 Записывает в DefaultTablePayload.GetMutable<FHierarchyTable_TablePayloadType_Skeleton>().EntryType значение ESkeletonHierarchyTable_TablePayloadEntryType::Bone
117 Цикл — for (int32 BoneIndex = 0; BoneIndex < BoneCount; ++BoneIndex)
119   Объявляет — const FName BoneName = RefSkeleton.GetBoneName(BoneIndex);
121   Объявляет — FHierarchyTableEntryData EntryData;
122   Записывает в EntryData.Parent значение RefSkeleton.GetParentIndex(BoneIndex)
123   Записывает в EntryData.Identifier значение BoneName
124   Записывает в EntryData.TablePayload значение DefaultTablePayload
125   Записывает в EntryData.OwnerTable значение Table
127   Если (BoneData.Contains(BoneName))
129     Записывает в EntryData.Payload значение BoneData[BoneName]
131   Иначе
133     Записывает в EntryData.Payload значение (BoneIndex == 0) ? Table->CreateDefaultValue() : TOptional<FInstancedStruct>()
136   Вызывает Table->AddEntry(EntryData)
142 Объявляет — FInstancedStruct DefaultTablePayload_Curve;
143 Вызывает DefaultTablePayload_Curve.InitializeAs<FHierarchyTable_TablePayloadType_Skeleton>()
144 Записывает в DefaultTablePayload_Curve.GetMutable<FHierarchyTable_TablePayloadType_Skeleton>().EntryType значение ESkeletonHierarchyTable_TablePayloadEntryType::Curve
146 Объявляет — FInstancedStruct DefaultTablePayload_Attribute;
147 Вызывает DefaultTablePayload_Attribute.InitializeAs<FHierarchyTable_TablePayloadType_Skeleton>()
148 Записывает в DefaultTablePayload_Attribute.GetMutable<FHierarchyTable_TablePayloadType_Skeleton>().EntryType значение ESkeletonHierarchyTable_TablePayloadEntryType::Attribute
150 Перебор — for (const FCurveAttributeBlendData& Entry : CurveAndAttributeData)
152   Объявляет — const FHierarchyTableEntryData* const ParentEntry = Table->GetTableEntry(Entry.ParentIdentifier);
153   Если (ParentEntry)
155     Объявляет — FHierarchyTableEntryData EntryData;
156     Записывает в EntryData.Identifier значение Entry.Identifier
157     Записывает в EntryData.Parent значение Table->GetTableEntryIndex(ParentEntry->Identifier)
158     Записывает в EntryData.TablePayload значение Entry.bIsCurve ? DefaultTablePayload_Curve : DefaultTablePayload_Attribute
159     Записывает в EntryData.OwnerTable значение Table
160     Записывает в EntryData.Payload значение Entry.Payload
162     Вызывает Table->AddEntry(EntryData)
164   Иначе
171 Вызывает Table->RegenerateEntriesGuid()
```

<a id="sym-213553"></a>

## UBlendProfileStandalone::UpdateCachedData

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/BlendProfileStandalone.cpp, строка 174 · function

```
void UBlendProfileStandalone::UpdateCachedData()
```

AST · строки 174–206

```
176 Ветка препроцессора — #if WITH_EDITORONLY_DATA
177   Если (!IsCachedDataStale())
179     Завершает вызов без значения
183 Вызывает CachedBlendProfileData.Reset()
185 Если (Table)
187   Объявляет — EBlendProfileMode Mode = EBlendProfileMode::WeightFactor;
188   Если (Type == EBlendProfileStandaloneType::TimeFactor)
190     Записывает в Mode значение EBlendProfileMode::TimeFactor
192   Иначе
192     Если (Type == EBlendProfileStandaloneType::BlendMask)
194       Записывает в Mode значение EBlendProfileMode::BlendMask
197   Вызывает CachedBlendProfileData.Init(Table, Mode)
199   Объявляет — const FHierarchyTable_TableType_Skeleton& Metadata = Table->GetTableMetadata<FHierarchyTable_TableType_Skeleton>();
200   Вызывает SetSkeleton(Metadata.Skeleton)
203 Ветка препроцессора — #if WITH_EDITORONLY_DATA
204   Записывает в CachedEntriesGuid значение Table ? Table->GetEntriesGuid() : FGuid()
```

<a id="sym-213554"></a>

## UBlendProfileStandalone::IsCachedDataStale

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/BlendProfileStandalone.cpp, строка 208 · function

```
bool UBlendProfileStandalone::IsCachedDataStale() const
```

AST · строки 208–211

```
210 Возвращает Table ? Table->GetEntriesGuid() != CachedEntriesGuid : false
```

<a id="sym-213555"></a>

## UBlendProfileStandalone::GetSkeleton

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/BlendProfileStandalone.cpp, строка 215 · function

```
TObjectPtr<USkeleton> UBlendProfileStandalone::GetSkeleton() const
```

AST · строки 215–218

```
217 Возвращает Skeleton
```

<a id="sym-213556"></a>

## UBlendProfileStandalone::PostLoad

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/BlendProfileStandalone.cpp, строка 220 · function

```
void UBlendProfileStandalone::PostLoad()
```

AST · строки 220–232

```
222 Вызывает Super::PostLoad()
224 Ветка препроцессора — #if WITH_EDITOR
226   Вызывает UpdateHierarchy()
228   Вызывает UpdateCachedData()
231 Вызывает CachedBlendProfileData.UnpackCachedData()
```

<a id="sym-213557"></a>

## UBlendProfileStandalone::PreSave

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/BlendProfileStandalone.cpp, строка 236 · function

```
void UBlendProfileStandalone::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 236–241

```
238 Вызывает UpdateCachedData()
240 Вызывает Super::PreSave(ObjectSaveContext)
```

<a id="sym-213558"></a>

## UBlendProfileStandalone::GetAssetRegistryTags

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/BlendProfileStandalone.cpp, строка 243 · function

```
void UBlendProfileStandalone::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 243–253

```
245 Вызывает Super::GetAssetRegistryTags(Context)
247 Если (Table)
249   Объявляет — const FHierarchyTable_TableType_Skeleton& TableMetadata = Table->GetTableMetadata<FHierarchyTable_TableType_Skeleton>();
251   Вызывает Context.AddTag( FAssetRegistryTag("Skeleton", FAssetData(TableMetadata.Skeleton).ToSoftObjectPath().ToString(), FAssetRegistryTag::TT_Alphabetical) )
```

<a id="sym-213559"></a>

## UBlendProfileStandalone::SetSkeleton

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/BlendProfileStandalone.cpp, строка 255 · function

```
void UBlendProfileStandalone::SetSkeleton(TObjectPtr<USkeleton> InSkeleton)
```

AST · строки 255–269

```
257 Если (Skeleton)
259   Вызывает Skeleton->UnregisterOnSkeletonHierarchyChanged(this)
262 Если (ensure(InSkeleton))
264   Записывает в Skeleton значение InSkeleton
266   Вызывает Skeleton->RegisterOnSkeletonHierarchyChanged( USkeleton::FOnSkeletonHierarchyChanged::CreateUObject(this, &UBlendProfileStandalone::HandleSkeletonHierarchyChanged))
```

<a id="sym-213560"></a>

## FHierarchyTableAnimationRuntimeModule::StartupModule

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/HierachyTableAnimationRuntimeModule.cpp, строка 6 · function

```
void FHierarchyTableAnimationRuntimeModule::StartupModule()
```

AST · строки 6–8

```
7 Пустое тело функции.
```

<a id="sym-213561"></a>

## FHierarchyTableAnimationRuntimeModule::ShutdownModule

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/HierachyTableAnimationRuntimeModule.cpp, строка 10 · function

```
void FHierarchyTableAnimationRuntimeModule::ShutdownModule()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-213562"></a>

## FBlendProfileStandaloneCachedData::UnpackCachedData

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/HierarchyTableBlendProfile.cpp, строка 11 · function

```
void FBlendProfileStandaloneCachedData::UnpackCachedData()
```

AST · строки 11–25

```
13 Вызывает CurveBlendWeights.Reserve(SerializedCurveBlendWeights.Num())
14 Перебор — for (const FMaskedCurveWeightSerialised SerializedCurve : SerializedCurveBlendWeights)
16   Вызывает CurveBlendWeights.Add(SerializedCurve.CurveName, SerializedCurve.Weight)
19 Вызывает AttributeBlendWeights.Reserve(SerializedAttributeBlendWeights.Num())
20 Перебор — for (const FMaskedAttributeWeightSerialised& SerializedAttribute : SerializedAttributeBlendWeights)
22   Объявляет — UE::Anim::FAttributeId AttributeId(SerializedAttribute.AttributeName, SerializedAttribute.AttributeIndex, SerializedAttribute.AttributeNamespace);
23   Вызывает AttributeBlendWeights.Add(FMaskedAttributeWeight(AttributeId, SerializedAttribute.Weight))
```

<a id="sym-213563"></a>

## FBlendProfileStandaloneCachedData::Init

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/HierarchyTableBlendProfile.cpp, строка 27 · function

```
void FBlendProfileStandaloneCachedData::Init(TObjectPtr<UHierarchyTable> InHierarchyTable,const EBlendProfileMode InMode)
```

AST · строки 27–101

```
29 Записывает в Mode значение InMode
31 Объявляет — const FHierarchyTable_TableType_Skeleton& TableMetadata = InHierarchyTable->GetTableMetadata<FHierarchyTable_TableType_Skeleton>();
32 Записывает в Skeleton значение TableMetadata.Skeleton
34 Объявляет — const FReferenceSkeleton RefSkeleton = Skeleton->GetReferenceSkeleton();
36 Объявляет — const int32 BoneCount = RefSkeleton.GetNum();
37 Вызывает BoneBlendWeights.Reserve(BoneCount)
39 Если (InHierarchyTable->IsElementType<FHierarchyTable_ElementType_Float>())
41   Цикл — for (int32 BoneIndex = 0; BoneIndex < BoneCount; ++BoneIndex)
43     Если (const FHierarchyTableEntryData* EntryData = InHierarchyTable->GetTableEntry(BoneIndex))
45       Вызывает BoneBlendWeights.Add(EntryData->GetValue<FHierarchyTable_ElementType_Float>()->Value)
47     Иначе
49       Вызывает BoneBlendWeights.Add(0.0f)
53 Иначе
53   Если (InHierarchyTable->IsElementType<FHierarchyTable_ElementType_Mask>())
56     Цикл — for (int32 BoneIndex = 0; BoneIndex < BoneCount; ++BoneIndex)
58       Если (const FHierarchyTableEntryData* EntryData = InHierarchyTable->GetTableEntry(BoneIndex))
60         Вызывает BoneBlendWeights.Add(EntryData->GetValue<FHierarchyTable_ElementType_Mask>()->Value)
62       Иначе
64         Вызывает BoneBlendWeights.Add(0.0f)
70     Вызывает CurveBlendWeights.Empty()
71     Вызывает AttributeBlendWeights.Empty()
73     Перебор — for (const FHierarchyTableEntryData& Entry : InHierarchyTable->GetTableData())
75       Если (Entry.TablePayload.Get<FHierarchyTable_TablePayloadType_Skeleton>().EntryType == ESkeletonHierarchyTable_TablePayloadEntryType::Curve)
77         Объявляет — const float EntryWeight = Entry.GetValue<FHierarchyTable_ElementType_Mask>()->Value;
78         Вызывает CurveBlendWeights.Add<UE::Anim::FCurveElement>({ Entry.Identifier, EntryWeight })
80       Иначе
80         Если (Entry.TablePayload.Get<FHierarchyTable_TablePayloadType_Skeleton>().EntryType == ESkeletonHierarchyTable_TablePayloadEntryType::Attribute)
82           Объявляет — const FHierarchyTableEntryData* ParentEntry = InHierarchyTable->GetTableEntry(Entry.Parent);
83           Вызывает check(ParentEntry && ParentEntry->GetMetadata<FHierarchyTable_TablePayloadType_Skeleton>().EntryType == ESkeletonHierarchyTable_TablePayloadEntryType::Bone)
85           Объявляет — UE::Anim::FAttributeId Attribute(Entry.Identifier, Entry.Parent, TEXT("bone"));
87           Объявляет — const float EntryWeight = Entry.GetValue<FHierarchyTable_ElementType_Mask>()->Value;
88           Вызывает AttributeBlendWeights.Add(FMaskedAttributeWeight(Attribute, EntryWeight))
93   Иначе
95     Вызывает ensureMsgf(false, TEXT("Unsupported hierarchy table type, use Float or Mask element type instead"))
96     Цикл — for (int32 BoneIndex = 0; BoneIndex < BoneCount; ++BoneIndex)
98       Вызывает BoneBlendWeights.Add(1.0f)
```

<a id="sym-213564"></a>

## FBlendProfileStandaloneCachedData::GetSkeleton

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/HierarchyTableBlendProfile.cpp, строка 103 · function

```
TObjectPtr<USkeleton> FBlendProfileStandaloneCachedData::GetSkeleton() const
```

AST · строки 103–106

```
105 Возвращает Skeleton
```

<a id="sym-213565"></a>

## FBlendProfileStandaloneCachedData::GetBoneBlendWeights

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/HierarchyTableBlendProfile.cpp, строка 108 · function

```
const TArray<float> & FBlendProfileStandaloneCachedData::GetBoneBlendWeights() const
```

Границы Ctags · строки 108–111

```
110 Возвращает BoneBlendWeights
```

<a id="sym-213566"></a>

## FBlendProfileStandaloneCachedData::GetCurveBlendWeights

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/HierarchyTableBlendProfile.cpp, строка 113 · function

```
const UE::Anim::TNamedValueArray<FDefaultAllocator,UE::Anim::FCurveElement> & FBlendProfileStandaloneCachedData::GetCurveBlendWeights() const
```

Границы Ctags · строки 113–116

```
115 Возвращает CurveBlendWeights
```

<a id="sym-213567"></a>

## FBlendProfileStandaloneCachedData::GetAttributeBlendWeights

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/HierarchyTableBlendProfile.cpp, строка 118 · function

```
const TArray<FBlendProfileStandaloneCachedData::FMaskedAttributeWeight> & FBlendProfileStandaloneCachedData::GetAttributeBlendWeights() const
```

Границы Ctags · строки 118–121

```
120 Возвращает AttributeBlendWeights
```

<a id="sym-213568"></a>

## FBlendProfileStandaloneCachedData::ConstructBlendProfile

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/HierarchyTableBlendProfile.cpp, строка 123 · function

```
void FBlendProfileStandaloneCachedData::ConstructBlendProfile(const TObjectPtr<UBlendProfile> OutBlendProfile) const
```

AST · строки 123–134

```
125 Вызывает OutBlendProfile->SetSkeleton(Skeleton)
126 Записывает в OutBlendProfile->Mode значение Mode
128 Цикл — for (int32 BoneIndex = 0; BoneIndex < BoneBlendWeights.Num(); ++BoneIndex)
130   Объявляет — const float BlendWeight = BoneBlendWeights[BoneIndex];
132   Вызывает OutBlendProfile->SetBoneBlendScale(BoneIndex, BlendWeight, false /* bRecurse */, true /* bCreate */)
```

<a id="sym-213569"></a>

## FBlendProfileStandaloneCachedData::Reset

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/HierarchyTableBlendProfile.cpp, строка 136 · function

```
void FBlendProfileStandaloneCachedData::Reset()
```

AST · строки 136–142

```
138 Записывает в Skeleton значение nullptr
139 Вызывает BoneBlendWeights.Empty()
140 Вызывает CurveBlendWeights.Empty()
141 Вызывает AttributeBlendWeights.Empty()
```

<a id="sym-213570"></a>

## FBlendProfileStandaloneCachedData::IsValidBoneIndex

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/HierarchyTableBlendProfile.cpp, строка 144 · function

```
bool FBlendProfileStandaloneCachedData::IsValidBoneIndex(const int32 BoneIndex) const
```

Возвращает результат BoneBlendWeights.IsValidIndex с аргументами BoneIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает BoneBlendWeights.IsValidIndex(BoneIndex)
```

<a id="sym-213571"></a>

## FHierarchyTableBlendProfile::FHierarchyTableBlendProfile

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/HierarchyTableBlendProfile.cpp, строка 151 · function

```
FHierarchyTableBlendProfile::FHierarchyTableBlendProfile(TObjectPtr<UHierarchyTable> InHierarchyTable,const EBlendProfileMode InMode)
```

AST · строки 151–224

```
152 Инициализирует — : Mode(InMode)
154 Объявляет — const FHierarchyTable_TableType_Skeleton& TableMetadata = InHierarchyTable->GetTableMetadata<FHierarchyTable_TableType_Skeleton>();
155 Записывает в Skeleton значение TableMetadata.Skeleton
157 Объявляет — const FReferenceSkeleton RefSkeleton = Skeleton->GetReferenceSkeleton();
159 Объявляет — const int32 BoneCount = RefSkeleton.GetNum();
160 Вызывает BoneBlendWeights.Reserve(BoneCount)
162 Если (InHierarchyTable->IsElementType<FHierarchyTable_ElementType_Float>())
164   Цикл — for (int32 BoneIndex = 0; BoneIndex < BoneCount; ++BoneIndex)
166     Если (const FHierarchyTableEntryData* EntryData = InHierarchyTable->GetTableEntry(BoneIndex))
168       Вызывает BoneBlendWeights.Add(EntryData->GetValue<FHierarchyTable_ElementType_Float>()->Value)
170     Иначе
172       Вызывает BoneBlendWeights.Add(0.0f)
176 Иначе
176   Если (InHierarchyTable->IsElementType<FHierarchyTable_ElementType_Mask>())
179     Цикл — for (int32 BoneIndex = 0; BoneIndex < BoneCount; ++BoneIndex)
181       Если (const FHierarchyTableEntryData* EntryData = InHierarchyTable->GetTableEntry(BoneIndex))
183         Вызывает BoneBlendWeights.Add(EntryData->GetValue<FHierarchyTable_ElementType_Mask>()->Value)
185       Иначе
187         Вызывает BoneBlendWeights.Add(0.0f)
193     Вызывает CurveBlendWeights.Empty()
194     Вызывает AttributeBlendWeights.Empty()
196     Перебор — for (const FHierarchyTableEntryData& Entry : InHierarchyTable->GetTableData())
198       Если (Entry.TablePayload.Get<FHierarchyTable_TablePayloadType_Skeleton>().EntryType == ESkeletonHierarchyTable_TablePayloadEntryType::Curve)
200         Объявляет — const float EntryWeight = Entry.GetValue<FHierarchyTable_ElementType_Mask>()->Value;
201         Вызывает CurveBlendWeights.Add<UE::Anim::FCurveElement>({ Entry.Identifier, EntryWeight })
203       Иначе
203         Если (Entry.TablePayload.Get<FHierarchyTable_TablePayloadType_Skeleton>().EntryType == ESkeletonHierarchyTable_TablePayloadEntryType::Attribute)
205           Объявляет — const FHierarchyTableEntryData* ParentEntry = InHierarchyTable->GetTableEntry(Entry.Parent);
206           Вызывает check(ParentEntry && ParentEntry->GetMetadata<FHierarchyTable_TablePayloadType_Skeleton>().EntryType == ESkeletonHierarchyTable_TablePayloadEntryType::Bone)
208           Объявляет — UE::Anim::FAttributeId Attribute(Entry.Identifier, Entry.Parent, TEXT("bone"));
210           Объявляет — const float EntryWeight = Entry.GetValue<FHierarchyTable_ElementType_Mask>()->Value;
211           Вызывает AttributeBlendWeights.Add(FBlendProfileStandaloneCachedData::FMaskedAttributeWeight(Attribute, EntryWeight))
216   Иначе
218     Вызывает ensureMsgf(false, TEXT("Unsupported hierarchy table type, use Float or Mask element type instead"))
219     Цикл — for (int32 BoneIndex = 0; BoneIndex < BoneCount; ++BoneIndex)
221       Вызывает BoneBlendWeights.Add(1.0f)
```

<a id="sym-213572"></a>

## FHierarchyTableBlendProfile::FHierarchyTableBlendProfile

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/HierarchyTableBlendProfile.cpp, строка 226 · function

```
FHierarchyTableBlendProfile::FHierarchyTableBlendProfile(const TObjectPtr<USkeleton> InSkeleton,const EBlendProfileMode InMode)
```

AST · строки 226–240

```
227 Инициализирует — : Mode(InMode)
229 Если (InSkeleton)
231   Записывает в Skeleton значение InSkeleton
232   Объявляет — const int32 BoneCount = Skeleton->GetReferenceSkeleton().GetNum();
233   Вызывает BoneBlendWeights.SetNumZeroed(BoneCount)
235 Иначе
237   Записывает в Skeleton значение nullptr
238   Вызывает BoneBlendWeights.SetNumZeroed(0)
```

<a id="sym-213573"></a>

## FHierarchyTableBlendProfile::GetBoneBlendScale

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/HierarchyTableBlendProfile.cpp, строка 242 · function

```
float FHierarchyTableBlendProfile::GetBoneBlendScale(int32 InBoneIdx) const
```

Возвращает результат индексирования BoneBlendWeights значением InBoneIdx. Проверка допустимости индекса внутри оператора [] зависит от типа BoneBlendWeights.

AST · строки 242–245

```
244 Возвращает BoneBlendWeights[InBoneIdx]
```

<a id="sym-213574"></a>

## FHierarchyTableBlendProfile::GetNumBlendEntries

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/HierarchyTableBlendProfile.cpp, строка 247 · function

```
int32 FHierarchyTableBlendProfile::GetNumBlendEntries() const
```

Возвращает результат BoneBlendWeights.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает BoneBlendWeights.Num()
```

<a id="sym-213575"></a>

## FHierarchyTableBlendProfile::GetPerBoneInterpolationIndex

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/HierarchyTableBlendProfile.cpp, строка 252 · function

```
int32 FHierarchyTableBlendProfile::GetPerBoneInterpolationIndex(const FCompactPoseBoneIndex & InCompactPoseBoneIndex,const FBoneContainer & BoneContainer,const IInterpolationIndexProvider::FPerBoneInterpolationData * Data) const
```

Возвращает результат InCompactPoseBoneIndex.GetInt без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–255

```
254 Возвращает InCompactPoseBoneIndex.GetInt()
```

<a id="sym-213576"></a>

## FHierarchyTableBlendProfile::GetPerBoneInterpolationIndex

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/HierarchyTableBlendProfile.cpp, строка 257 · function

```
int32 FHierarchyTableBlendProfile::GetPerBoneInterpolationIndex(const FSkeletonPoseBoneIndex InSkeletonBoneIndex,const USkeleton * TargetSkeleton,const IInterpolationIndexProvider::FPerBoneInterpolationData * Data) const
```

Возвращает результат InSkeletonBoneIndex.GetInt без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–260

```
259 Возвращает InSkeletonBoneIndex.GetInt()
```

<a id="sym-213577"></a>

## FHierarchyTableBlendProfile::GetSkeleton

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/HierarchyTableBlendProfile.cpp, строка 262 · function

```
TObjectPtr<USkeleton> FHierarchyTableBlendProfile::GetSkeleton() const
```

AST · строки 262–265

```
264 Возвращает Skeleton
```

<a id="sym-213578"></a>

## FHierarchyTableBlendProfile::GetCurveBlendWeights

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/HierarchyTableBlendProfile.cpp, строка 267 · function

```
const UE::Anim::TNamedValueArray<FDefaultAllocator,UE::Anim::FCurveElement> & FHierarchyTableBlendProfile::GetCurveBlendWeights() const
```

Границы Ctags · строки 267–270

```
269 Возвращает CurveBlendWeights
```

<a id="sym-213579"></a>

## FHierarchyTableBlendProfile::GetAttributeBlendWeights

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/HierarchyTableBlendProfile.cpp, строка 272 · function

```
const TArray<FBlendProfileStandaloneCachedData::FMaskedAttributeWeight> & FHierarchyTableBlendProfile::GetAttributeBlendWeights() const
```

Границы Ctags · строки 272–275

```
274 Возвращает AttributeBlendWeights
```

<a id="sym-213580"></a>

## FHierarchyTableBlendProfile::GetMode

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/HierarchyTableBlendProfile.cpp, строка 277 · function

```
EBlendProfileMode FHierarchyTableBlendProfile::GetMode() const
```

AST · строки 277–280

```
279 Возвращает Mode
```

<a id="sym-213581"></a>

## FHierarchyTableBlendProfile::ConstructBlendProfile

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/HierarchyTableBlendProfile.cpp, строка 282 · function

```
void FHierarchyTableBlendProfile::ConstructBlendProfile(const TObjectPtr<UBlendProfile> OutBlendProfile) const
```

AST · строки 282–293

```
284 Вызывает OutBlendProfile->SetSkeleton(Skeleton)
285 Записывает в OutBlendProfile->Mode значение Mode
287 Цикл — for (int32 BoneIndex = 0; BoneIndex < BoneBlendWeights.Num(); ++BoneIndex)
289   Объявляет — const float BlendWeight = BoneBlendWeights[BoneIndex];
291   Вызывает OutBlendProfile->SetBoneBlendScale(BoneIndex, BlendWeight, false /* bRecurse */, true /* bCreate */)
```

<a id="sym-213582"></a>

## FHierarchyTableBlendProfile::IsValidBoneIndex

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Private/HierarchyTableBlendProfile.cpp, строка 295 · function

```
bool FHierarchyTableBlendProfile::IsValidBoneIndex(const int32 BoneIndex) const
```

Возвращает результат BoneBlendWeights.IsValidIndex с аргументами BoneIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
297 Возвращает BoneBlendWeights.IsValidIndex(BoneIndex)
```

<a id="sym-213583"></a>

## FAnimNode_BlendProfileLayeredBlend::FAnimNode_BlendProfileLayeredBlend

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/AnimNode_BlendProfileLayeredBlend.h, строка 91 · function

```
FAnimNode_BlendProfileLayeredBlend::FAnimNode_BlendProfileLayeredBlend()
```

AST · строки 91–97

```
92 Инициализирует — : bCustomCurveBlending(false) , CurveBlendingOption(ECurveBlendOption::Override) , BlendWeight(1.0f) , bBlendRootMotionBasedOnRootBone(true)
96 Пустое тело функции.
```

<a id="sym-213584"></a>

## FAnimNode_BlendProfileLayeredBlend::~FAnimNode_BlendProfileLayeredBlend

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/AnimNode_BlendProfileLayeredBlend.h, строка 102 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FAnimNode_BlendProfileLayeredBlend::~FAnimNode_BlendProfileLayeredBlend()
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-213585"></a>

## FAnimNode_BlendProfileLayeredBlend::FAnimNode_BlendProfileLayeredBlend

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/AnimNode_BlendProfileLayeredBlend.h, строка 103 · prototype

```
FAnimNode_BlendProfileLayeredBlend::FAnimNode_BlendProfileLayeredBlend(const FAnimNode_BlendProfileLayeredBlend &)
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-213586"></a>

## FAnimNode_BlendProfileLayeredBlend::FAnimNode_BlendProfileLayeredBlend

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/AnimNode_BlendProfileLayeredBlend.h, строка 104 · prototype

```
FAnimNode_BlendProfileLayeredBlend::FAnimNode_BlendProfileLayeredBlend(FAnimNode_BlendProfileLayeredBlend &&)
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-213587"></a>

## FAnimNode_BlendProfileLayeredBlend::operator =

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/AnimNode_BlendProfileLayeredBlend.h, строка 105 · prototype

```
FAnimNode_BlendProfileLayeredBlend & FAnimNode_BlendProfileLayeredBlend::operator =(const FAnimNode_BlendProfileLayeredBlend &)
```

Явное объявление · строки 105–105

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-213588"></a>

## FAnimNode_BlendProfileLayeredBlend::operator =

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/AnimNode_BlendProfileLayeredBlend.h, строка 106 · prototype

```
FAnimNode_BlendProfileLayeredBlend & FAnimNode_BlendProfileLayeredBlend::operator =(FAnimNode_BlendProfileLayeredBlend &&)
```

Явное объявление · строки 106–106

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-213589"></a>

## FAnimNode_BlendProfileLayeredBlend::Initialize_AnyThread

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/AnimNode_BlendProfileLayeredBlend.h, строка 110 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UE_API void FAnimNode_BlendProfileLayeredBlend::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

[Разбор связанной реализации](symbols-0214.md#sym-213539)

Комментарий исходника

```
FAnimNode_Base interface
```

<a id="sym-213590"></a>

## FAnimNode_BlendProfileLayeredBlend::CacheBones_AnyThread

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/AnimNode_BlendProfileLayeredBlend.h, строка 111 · prototype

```
UE_API void FAnimNode_BlendProfileLayeredBlend::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

[Разбор связанной реализации](symbols-0214.md#sym-213542)

<a id="sym-213591"></a>

## FAnimNode_BlendProfileLayeredBlend::Update_AnyThread

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/AnimNode_BlendProfileLayeredBlend.h, строка 112 · prototype

```
UE_API void FAnimNode_BlendProfileLayeredBlend::Update_AnyThread(const FAnimationUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0214.md#sym-213543)

<a id="sym-213592"></a>

## FAnimNode_BlendProfileLayeredBlend::Evaluate_AnyThread

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/AnimNode_BlendProfileLayeredBlend.h, строка 113 · prototype

```
UE_API void FAnimNode_BlendProfileLayeredBlend::Evaluate_AnyThread(FPoseContext & Output)
```

[Разбор связанной реализации](symbols-0214.md#sym-213544)

<a id="sym-213593"></a>

## FAnimNode_BlendProfileLayeredBlend::GatherDebugData

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/AnimNode_BlendProfileLayeredBlend.h, строка 114 · prototype

```
UE_API void FAnimNode_BlendProfileLayeredBlend::GatherDebugData(FNodeDebugData & DebugData)
```

[Разбор связанной реализации](symbols-0214.md#sym-213548)

<a id="sym-213594"></a>

## FAnimNode_BlendProfileLayeredBlend::ArePerBoneBlendWeightsValid

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/AnimNode_BlendProfileLayeredBlend.h, строка 119 · prototype

```
UE_API bool FAnimNode_BlendProfileLayeredBlend::ArePerBoneBlendWeightsValid(const USkeleton * InSkeleton) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213540)

Комментарий исходника

```
Check whether per-bone blend weights are valid according to the skeleton (GUID check)
```

<a id="sym-213595"></a>

## FAnimNode_BlendProfileLayeredBlend::UpdateCachedBoneData

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/AnimNode_BlendProfileLayeredBlend.h, строка 122 · prototype

```
UE_API void FAnimNode_BlendProfileLayeredBlend::UpdateCachedBoneData(const FBoneContainer & RequiredBones,USkeleton * Skeleton)
```

[Разбор связанной реализации](symbols-0214.md#sym-213541)

Комментарий исходника

```
Update cached data if required
```

<a id="sym-213596"></a>

## FAnimNode_BlendProfileLayeredBlend::UpdateDesiredBoneWeight

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/AnimNode_BlendProfileLayeredBlend.h, строка 126 · prototype

```
UE_API void FAnimNode_BlendProfileLayeredBlend::UpdateDesiredBoneWeight()
```

[Разбор связанной реализации](symbols-0214.md#sym-213549)

<a id="sym-213597"></a>

## UBlendProfileStandalone::PostLoad

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/BlendProfileStandalone.h, строка 28 · prototype

```
UE_API void UBlendProfileStandalone::PostLoad()
```

[Разбор связанной реализации](symbols-0214.md#sym-213556)

Комментарий исходника

```
Begin UObject
```

<a id="sym-213598"></a>

## UBlendProfileStandalone::BeginDestroy

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/BlendProfileStandalone.h, строка 30 · prototype

```
UE_API void UBlendProfileStandalone::BeginDestroy()
```

[Разбор связанной реализации](symbols-0214.md#sym-213550)

<a id="sym-213599"></a>

## UBlendProfileStandalone::PreSave

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/BlendProfileStandalone.h, строка 31 · prototype

```
UE_API void UBlendProfileStandalone::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0214.md#sym-213557)

<a id="sym-213600"></a>

## UBlendProfileStandalone::GetAssetRegistryTags

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/BlendProfileStandalone.h, строка 32 · prototype

```
UE_API void UBlendProfileStandalone::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213558)

<a id="sym-213601"></a>

## UBlendProfileStandalone::UpdateHierarchy

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/BlendProfileStandalone.h, строка 37 · prototype

```
UE_API void UBlendProfileStandalone::UpdateHierarchy()
```

[Разбор связанной реализации](symbols-0214.md#sym-213552)

<a id="sym-213602"></a>

## UBlendProfileStandalone::UpdateCachedData

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/BlendProfileStandalone.h, строка 39 · prototype

```
UE_API void UBlendProfileStandalone::UpdateCachedData()
```

[Разбор связанной реализации](symbols-0214.md#sym-213553)

<a id="sym-213603"></a>

## UBlendProfileStandalone::IsCachedDataStale

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/BlendProfileStandalone.h, строка 41 · prototype

```
UE_API bool UBlendProfileStandalone::IsCachedDataStale() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213554)

<a id="sym-213604"></a>

## UBlendProfileStandalone::GetSkeleton

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/BlendProfileStandalone.h, строка 44 · prototype

```
UE_API TObjectPtr<USkeleton> UBlendProfileStandalone::GetSkeleton() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213555)

<a id="sym-213605"></a>

## UBlendProfileStandalone::SetSkeleton

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/BlendProfileStandalone.h, строка 62 · prototype

```
void UBlendProfileStandalone::SetSkeleton(TObjectPtr<USkeleton> InSkeleton)
```

[Разбор связанной реализации](symbols-0214.md#sym-213559)

<a id="sym-213606"></a>

## UBlendProfileStandalone::HandleSkeletonHierarchyChanged

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/BlendProfileStandalone.h, строка 64 · prototype

```
void UBlendProfileStandalone::HandleSkeletonHierarchyChanged()
```

[Разбор связанной реализации](symbols-0214.md#sym-213551)

<a id="sym-213607"></a>

## FHierarchyTableAnimationRuntimeModule::StartupModule

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/HierarchyTableAnimationRuntimeModule.h, строка 10 · prototype

```
void FHierarchyTableAnimationRuntimeModule::StartupModule()
```

[Разбор связанной реализации](symbols-0214.md#sym-213560)

<a id="sym-213608"></a>

## FHierarchyTableAnimationRuntimeModule::ShutdownModule

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/HierarchyTableAnimationRuntimeModule.h, строка 12 · prototype

```
void FHierarchyTableAnimationRuntimeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0214.md#sym-213561)

<a id="sym-213609"></a>

## FBlendProfileStandaloneCachedData::UnpackCachedData

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/HierarchyTableBlendProfile.h, строка 49 · prototype

```
UE_API void FBlendProfileStandaloneCachedData::UnpackCachedData()
```

[Разбор связанной реализации](symbols-0214.md#sym-213562)

<a id="sym-213610"></a>

## FBlendProfileStandaloneCachedData::Init

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/HierarchyTableBlendProfile.h, строка 51 · prototype

```
UE_API void FBlendProfileStandaloneCachedData::Init(TObjectPtr<UHierarchyTable> InHierarchyTable,const EBlendProfileMode InMode)
```

[Разбор связанной реализации](symbols-0214.md#sym-213563)

<a id="sym-213611"></a>

## FBlendProfileStandaloneCachedData::Reset

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/HierarchyTableBlendProfile.h, строка 53 · prototype

```
UE_API void FBlendProfileStandaloneCachedData::Reset()
```

[Разбор связанной реализации](symbols-0214.md#sym-213569)

<a id="sym-213612"></a>

## FBlendProfileStandaloneCachedData::FNamedFloat::FNamedFloat

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/HierarchyTableBlendProfile.h, строка 60 · function

```
FBlendProfileStandaloneCachedData::FNamedFloat::FNamedFloat(const FName InName,const float InValue)
```

AST · строки 60–64

```
61 Инициализирует — : Name(InName) , Value(InValue)
63 Пустое тело функции.
```

<a id="sym-213613"></a>

## FBlendProfileStandaloneCachedData::FMaskedAttributeWeight::FMaskedAttributeWeight

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/HierarchyTableBlendProfile.h, строка 72 · function

```
FBlendProfileStandaloneCachedData::FMaskedAttributeWeight::FMaskedAttributeWeight(const UE::Anim::FAttributeId InAttribute,const float InWeight)
```

AST · строки 72–76

```
73 Инициализирует — : Attribute(InAttribute) , Weight(InWeight)
75 Пустое тело функции.
```

<a id="sym-213614"></a>

## FBlendProfileStandaloneCachedData::GetBoneBlendWeights

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/HierarchyTableBlendProfile.h, строка 79 · prototype

```
UE_API const TArray<float> & FBlendProfileStandaloneCachedData::GetBoneBlendWeights() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213565)

<a id="sym-213615"></a>

## FBlendProfileStandaloneCachedData::GetCurveBlendWeights

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/HierarchyTableBlendProfile.h, строка 81 · prototype

```
UE_API const UE::Anim::TNamedValueArray<FDefaultAllocator,UE::Anim::FCurveElement> & FBlendProfileStandaloneCachedData::GetCurveBlendWeights() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213566)

<a id="sym-213616"></a>

## FBlendProfileStandaloneCachedData::GetAttributeBlendWeights

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/HierarchyTableBlendProfile.h, строка 83 · prototype

```
UE_API const TArray<FMaskedAttributeWeight> & FBlendProfileStandaloneCachedData::GetAttributeBlendWeights() const
```

Реализация для этой записи пока не установлена.

<a id="sym-213617"></a>

## FBlendProfileStandaloneCachedData::ConstructBlendProfile

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/HierarchyTableBlendProfile.h, строка 85 · prototype

```
UE_API void FBlendProfileStandaloneCachedData::ConstructBlendProfile(const TObjectPtr<UBlendProfile> OutBlendProfile) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213568)

<a id="sym-213618"></a>

## FBlendProfileStandaloneCachedData::IsValidBoneIndex

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/HierarchyTableBlendProfile.h, строка 87 · prototype

```
UE_API bool FBlendProfileStandaloneCachedData::IsValidBoneIndex(const int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213570)

<a id="sym-213619"></a>

## FBlendProfileStandaloneCachedData::GetSkeleton

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/HierarchyTableBlendProfile.h, строка 89 · prototype

```
UE_API TObjectPtr<USkeleton> FBlendProfileStandaloneCachedData::GetSkeleton() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213564)

<a id="sym-213620"></a>

## FHierarchyTableBlendProfile::FHierarchyTableBlendProfile

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/HierarchyTableBlendProfile.h, строка 116 · prototype

```
FHierarchyTableBlendProfile::FHierarchyTableBlendProfile()
```

Явное объявление · строки 116–116

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-213621"></a>

## FHierarchyTableBlendProfile::~FHierarchyTableBlendProfile

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/HierarchyTableBlendProfile.h, строка 117 · prototype

```
FHierarchyTableBlendProfile::~FHierarchyTableBlendProfile()
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-213622"></a>

## FHierarchyTableBlendProfile::FHierarchyTableBlendProfile

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/HierarchyTableBlendProfile.h, строка 119 · prototype

```
UE_API FHierarchyTableBlendProfile::FHierarchyTableBlendProfile(TObjectPtr<UHierarchyTable> InHierarchyTable,const EBlendProfileMode InMode)
```

[Разбор связанной реализации](symbols-0214.md#sym-213571)

<a id="sym-213623"></a>

## FHierarchyTableBlendProfile::FHierarchyTableBlendProfile

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/HierarchyTableBlendProfile.h, строка 121 · prototype

```
UE_API FHierarchyTableBlendProfile::FHierarchyTableBlendProfile(const TObjectPtr<USkeleton> InSkeleton,const EBlendProfileMode InMode)
```

[Разбор связанной реализации](symbols-0214.md#sym-213572)

<a id="sym-213624"></a>

## FHierarchyTableBlendProfile::GetBoneBlendScale

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/HierarchyTableBlendProfile.h, строка 124 · prototype

```
UE_API float FHierarchyTableBlendProfile::GetBoneBlendScale(int32 InBoneIdx) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213573)

Комментарий исходника

```
IBlendProfileInterface
```

<a id="sym-213625"></a>

## FHierarchyTableBlendProfile::GetNumBlendEntries

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/HierarchyTableBlendProfile.h, строка 125 · prototype

```
UE_API int32 FHierarchyTableBlendProfile::GetNumBlendEntries() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213574)

<a id="sym-213626"></a>

## FHierarchyTableBlendProfile::GetPerBoneInterpolationIndex

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/HierarchyTableBlendProfile.h, строка 126 · prototype

```
UE_API int32 FHierarchyTableBlendProfile::GetPerBoneInterpolationIndex(const FCompactPoseBoneIndex & InCompactPoseBoneIndex,const FBoneContainer & BoneContainer,const IInterpolationIndexProvider::FPerBoneInterpolationData * Data) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213575)

<a id="sym-213627"></a>

## FHierarchyTableBlendProfile::GetPerBoneInterpolationIndex

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/HierarchyTableBlendProfile.h, строка 127 · prototype

```
UE_API int32 FHierarchyTableBlendProfile::GetPerBoneInterpolationIndex(const FSkeletonPoseBoneIndex InSkeletonBoneIndex,const USkeleton * TargetSkeleton,const IInterpolationIndexProvider::FPerBoneInterpolationData * Data) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213576)

<a id="sym-213628"></a>

## FHierarchyTableBlendProfile::GetMode

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/HierarchyTableBlendProfile.h, строка 128 · prototype

```
UE_API EBlendProfileMode FHierarchyTableBlendProfile::GetMode() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213580)

<a id="sym-213629"></a>

## FHierarchyTableBlendProfile::GetSkeleton

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/HierarchyTableBlendProfile.h, строка 129 · prototype

```
UE_API TObjectPtr<USkeleton> FHierarchyTableBlendProfile::GetSkeleton() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213577)

<a id="sym-213630"></a>

## FHierarchyTableBlendProfile::GetCurveBlendWeights

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/HierarchyTableBlendProfile.h, строка 131 · prototype

```
UE_API const UE::Anim::TNamedValueArray<FDefaultAllocator,UE::Anim::FCurveElement> & FHierarchyTableBlendProfile::GetCurveBlendWeights() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213578)

<a id="sym-213631"></a>

## FHierarchyTableBlendProfile::GetAttributeBlendWeights

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/HierarchyTableBlendProfile.h, строка 132 · prototype

```
UE_API const TArray<FBlendProfileStandaloneCachedData::FMaskedAttributeWeight> & FHierarchyTableBlendProfile::GetAttributeBlendWeights() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213579)

<a id="sym-213632"></a>

## FHierarchyTableBlendProfile::ConstructBlendProfile

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/HierarchyTableBlendProfile.h, строка 134 · prototype

```
UE_API void FHierarchyTableBlendProfile::ConstructBlendProfile(const TObjectPtr<UBlendProfile> OutBlendProfile) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213581)

<a id="sym-213633"></a>

## FHierarchyTableBlendProfile::IsValidBoneIndex

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/HierarchyTableBlendProfile.h, строка 136 · prototype

```
UE_API bool FHierarchyTableBlendProfile::IsValidBoneIndex(const int32 BoneIndex) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213582)

<a id="sym-213634"></a>

## FHierarchyTable_ElementType_Mask::FHierarchyTable_ElementType_Mask

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/Runtime/Public/MaskProfile/HierarchyTableTypeMask.h, строка 14 · function

```
FHierarchyTable_ElementType_Mask::FHierarchyTable_ElementType_Mask()
```

AST · строки 14–17

```
15 Инициализирует — : Value(1.0f)
16 Пустое тело функции.
```

<a id="sym-213635"></a>

## UAnimGraphNode_BlendProfileLayeredBlend::UAnimGraphNode_BlendProfileLayeredBlend

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/UncookedOnly/Private/AnimGraphNode_BlendProfileLayeredBlend.cpp, строка 22 · function

```
UAnimGraphNode_BlendProfileLayeredBlend::UAnimGraphNode_BlendProfileLayeredBlend(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–25

```
23 Инициализирует — : Super(ObjectInitializer)
24 Пустое тело функции.
```

<a id="sym-213636"></a>

## UAnimGraphNode_BlendProfileLayeredBlend::Serialize

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/UncookedOnly/Private/AnimGraphNode_BlendProfileLayeredBlend.cpp, строка 27 · function

```
void UAnimGraphNode_BlendProfileLayeredBlend::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 27–47

```
29 Вызывает Super::Serialize(Ar)
31 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
33 Если (Ar.IsLoading())
35   Если (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::BlendProfileLayeredBlendRotationSpace)
38     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Node.bMeshSpaceRotationBlend_DEPRECATED)
41     Записывает в Node.RotationBlendSpace значение EBlendProfileRotationBlendSpace::MeshSpace
42     Записывает в Node.bMeshSpaceRotationBlend_DEPRECATED значение false
44     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-213637"></a>

## UAnimGraphNode_BlendProfileLayeredBlend::GetNodeTitleColor

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/UncookedOnly/Private/AnimGraphNode_BlendProfileLayeredBlend.cpp, строка 49 · function

```
FLinearColor UAnimGraphNode_BlendProfileLayeredBlend::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.75f, 0.75f, 0.75f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает FLinearColor(0.75f, 0.75f, 0.75f)
```

<a id="sym-213638"></a>

## UAnimGraphNode_BlendProfileLayeredBlend::GetTooltipText

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/UncookedOnly/Private/AnimGraphNode_BlendProfileLayeredBlend.cpp, строка 54 · function

```
FText UAnimGraphNode_BlendProfileLayeredBlend::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_BlendProfileLayeredBlend_Tooltip", "Profile Blend". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает LOCTEXT("AnimGraphNode_BlendProfileLayeredBlend_Tooltip", "Profile Blend")
```

<a id="sym-213639"></a>

## UAnimGraphNode_BlendProfileLayeredBlend::GetNodeTitle

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/UncookedOnly/Private/AnimGraphNode_BlendProfileLayeredBlend.cpp, строка 59 · function

```
FText UAnimGraphNode_BlendProfileLayeredBlend::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_BlendProfileLayeredBlend_Title", "Profile Blend". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает LOCTEXT("AnimGraphNode_BlendProfileLayeredBlend_Title", "Profile Blend")
```

<a id="sym-213640"></a>

## UAnimGraphNode_BlendProfileLayeredBlend::GetNodeCategory

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/UncookedOnly/Private/AnimGraphNode_BlendProfileLayeredBlend.cpp, строка 64 · function

```
FString UAnimGraphNode_BlendProfileLayeredBlend::GetNodeCategory() const
```

Возвращает результат TEXT с аргументами "Animation|Blends". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает TEXT("Animation|Blends")
```

<a id="sym-213641"></a>

## UAnimGraphNode_BlendProfileLayeredBlend::PreloadRequiredAssets

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/UncookedOnly/Private/AnimGraphNode_BlendProfileLayeredBlend.cpp, строка 69 · function

```
void UAnimGraphNode_BlendProfileLayeredBlend::PreloadRequiredAssets()
```

AST · строки 69–77

```
71 Если (Node.BlendProfileAsset)
73   Вызывает PreloadObject(Node.BlendProfileAsset)
76 Вызывает Super::PreloadRequiredAssets()
```

<a id="sym-213642"></a>

## UAnimGraphNode_BlendProfileLayeredBlend::ValidateAnimNodeDuringCompilation

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/UncookedOnly/Private/AnimGraphNode_BlendProfileLayeredBlend.cpp, строка 79 · function

```
void UAnimGraphNode_BlendProfileLayeredBlend::ValidateAnimNodeDuringCompilation(class USkeleton * ForSkeleton,class FCompilerResultsLog & MessageLog)
```

AST · строки 79–101

```
81 Вызывает UAnimGraphNode_Base::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
83 Объявляет — bool bCompilationError = false;
85 Объявляет — const TObjectPtr<UBlendProfileStandalone> BlendProfileAsset = Node.BlendProfileAsset;
87 Если (BlendProfileAsset)
89   Если (BlendProfileAsset->Type != EBlendProfileStandaloneType::BlendMask)
91     Вызывает MessageLog.Error(*LOCTEXT("InvalidBlendProfileAssetType", "@@ uses a blend profile asset of the incorrect type, expected Blend Mask type.").ToString(), this)
92     Записывает в bCompilationError значение true
95   Если (BlendProfileAsset->GetSkeleton() != ForSkeleton)
97     Вызывает MessageLog.Error(*LOCTEXT("InvalidBlendProfileSkeleton", "@@ uses a blend profile asset with the wrong skeleton.").ToString(), this)
98     Записывает в bCompilationError значение true
```

<a id="sym-213643"></a>

## FHierarchyTableAnimationUncookedOnlyModule::StartupModule

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/UncookedOnly/Private/HierachyTableAnimationUncookedOnlyModule.cpp, строка 6 · function

```
void FHierarchyTableAnimationUncookedOnlyModule::StartupModule()
```

AST · строки 6–8

```
7 Пустое тело функции.
```

<a id="sym-213644"></a>

## FHierarchyTableAnimationUncookedOnlyModule::ShutdownModule

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/UncookedOnly/Private/HierachyTableAnimationUncookedOnlyModule.cpp, строка 10 · function

```
void FHierarchyTableAnimationUncookedOnlyModule::ShutdownModule()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-213645"></a>

## UAnimGraphNode_BlendProfileLayeredBlend::Serialize

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/UncookedOnly/Public/AnimGraphNode_BlendProfileLayeredBlend.h, строка 20 · prototype

```
void UAnimGraphNode_BlendProfileLayeredBlend::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0214.md#sym-213636)

Комментарий исходника

```
UObject interface
```

<a id="sym-213646"></a>

## UAnimGraphNode_BlendProfileLayeredBlend::GetNodeTitleColor

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/UncookedOnly/Public/AnimGraphNode_BlendProfileLayeredBlend.h, строка 24 · prototype

```
FLinearColor UAnimGraphNode_BlendProfileLayeredBlend::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213637)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-213647"></a>

## UAnimGraphNode_BlendProfileLayeredBlend::GetTooltipText

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/UncookedOnly/Public/AnimGraphNode_BlendProfileLayeredBlend.h, строка 25 · prototype

```
FText UAnimGraphNode_BlendProfileLayeredBlend::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213638)

<a id="sym-213648"></a>

## UAnimGraphNode_BlendProfileLayeredBlend::GetNodeTitle

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/UncookedOnly/Public/AnimGraphNode_BlendProfileLayeredBlend.h, строка 26 · prototype

```
FText UAnimGraphNode_BlendProfileLayeredBlend::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213639)

<a id="sym-213649"></a>

## UAnimGraphNode_BlendProfileLayeredBlend::GetNodeCategory

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/UncookedOnly/Public/AnimGraphNode_BlendProfileLayeredBlend.h, строка 30 · prototype

```
FString UAnimGraphNode_BlendProfileLayeredBlend::GetNodeCategory() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213640)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-213650"></a>

## UAnimGraphNode_BlendProfileLayeredBlend::PreloadRequiredAssets

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/UncookedOnly/Public/AnimGraphNode_BlendProfileLayeredBlend.h, строка 31 · prototype

```
void UAnimGraphNode_BlendProfileLayeredBlend::PreloadRequiredAssets()
```

[Разбор связанной реализации](symbols-0214.md#sym-213641)

<a id="sym-213651"></a>

## UAnimGraphNode_BlendProfileLayeredBlend::ValidateAnimNodeDuringCompilation

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/UncookedOnly/Public/AnimGraphNode_BlendProfileLayeredBlend.h, строка 32 · prototype

```
void UAnimGraphNode_BlendProfileLayeredBlend::ValidateAnimNodeDuringCompilation(class USkeleton * ForSkeleton,class FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0214.md#sym-213642)

<a id="sym-213652"></a>

## FHierarchyTableAnimationUncookedOnlyModule::StartupModule

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/UncookedOnly/Public/HierarchyTableAnimationUncookedOnlyModule.h, строка 10 · prototype

```
void FHierarchyTableAnimationUncookedOnlyModule::StartupModule()
```

[Разбор связанной реализации](symbols-0214.md#sym-213643)

<a id="sym-213653"></a>

## FHierarchyTableAnimationUncookedOnlyModule::ShutdownModule

Plugins/Experimental/Animation/HierarchyTableAnimation/Source/UncookedOnly/Public/HierarchyTableAnimationUncookedOnlyModule.h, строка 12 · prototype

```
void FHierarchyTableAnimationUncookedOnlyModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0214.md#sym-213644)

<a id="sym-213654"></a>

## FLocomotorModule::StartupModule

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Private/Locomotor.cpp, строка 7 · function

```
void FLocomotorModule::StartupModule()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-213655"></a>

## FLocomotorModule::ShutdownModule

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Private/Locomotor.cpp, строка 12 · function

```
void FLocomotorModule::ShutdownModule()
```

AST · строки 12–16

```
13 Пустое тело функции.
```

<a id="sym-213656"></a>

## FLocomotorFoot::FLocomotorFoot

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Private/LocomotorCore.cpp, строка 12 · function

```
FLocomotorFoot::FLocomotorFoot(const FTransform & InitialWorldRootGoal,const FTransform & InitialWorldFoot,const FLocomotorFootSettings & InSettings)
```

AST · строки 12–37

```
17 Записывает в Settings значение InSettings
18 Записывает в CurrentPhase значение 1.0f
19 Записывает в FootPhaseWhenSwingEnds значение 0.5f
20 Записывает в InitialRelativeToRootGoal значение InitialWorldFoot.GetRelativeTransform(InitialWorldRootGoal)
21 Вызывает InitialRelativeToRootGoal.NormalizeRotation()
22 Записывает в InitialRelativeToBody значение FTransform::Identity
23 Записывает в InitialWorld значение InitialWorldFoot
24 Записывает в CurrentWorld значение InitialWorld
25 Записывает в CurrentWorldFlatPosition значение InitialWorld.GetLocation()
26 Записывает в CurrentWorldFlatPositionNoEase значение InitialWorld.GetLocation()
27 Записывает в CurrentTargetWorld значение InitialWorld
28 Записывает в PrevWorld значение InitialWorld
29 Вызывает CurrentRotationSpring.Reset(InitialWorld.GetRotation())
30 Записывает в PlantedWorld значение InitialWorld
31 Записывает в FinalTargetWorld значение InitialWorld
32 Записывает в StrideOriginWorld значение InitialWorld
33 Записывает в CurrentHeightOffset значение 0.f
34 Записывает в bAtRest значение true
35 Записывает в bInSwingPhase значение false
36 Записывает в bWantsToStep значение false
```

<a id="sym-213657"></a>

## FLocomotorFootSet::AddFoot

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Private/LocomotorCore.cpp, строка 39 · function

```
int32 FLocomotorFootSet::AddFoot(const FTransform & InitialWorldRootGoal,const FTransform & InitialWorldFoot,const FLocomotorFootSettings & InSettings)
```

AST · строки 39–49

```
44 Объявляет — const int32 FootIndexInSet = Feet.Emplace(InitialWorldRootGoal, InitialWorldFoot, InSettings);
45 Объявляет — FLocomotorFoot& NewFoot = Feet[FootIndexInSet];
46 Записывает в NewFoot.Settings.StaticPhaseOffset значение FootIndexInSet % 2 == 0.f ? 0.f : 0.5f
47 Записывает в NewFoot.Settings.FootSetIndex значение SetIndex
48 Возвращает FootIndexInSet
```

<a id="sym-213658"></a>

## FLocomotorHead::Initialize

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Private/LocomotorCore.cpp, строка 51 · function

```
void FLocomotorHead::Initialize(const FTransform & InInitialWorld)
```

AST · строки 51–55

```
53 Записывает в InitialWorld значение InInitialWorld
54 Записывает в bInitialized значение true
```

<a id="sym-213659"></a>

## FLocomotorPelvis::Initialize

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Private/LocomotorCore.cpp, строка 57 · function

```
void FLocomotorPelvis::Initialize(const TArray<FLocomotorFoot * > & AllFeet,const FTransform & InitialRootGoalWorld)
```

AST · строки 57–68

```
59 Записывает в CurrentWorld значение InitialWorld
60 Вызывает CalculateBodyTransform(AllFeet, InitialRootGoalWorld, InitialBodyWorld)
61 Записывает в CurrentBodyWorld значение CurrentBodyTargetWorld = PreviousBodyTargetWorld = InitialBodyWorld
63 Вызывает BodyLeadDamper.Reset(FVector::ZeroVector)
64 Вызывает BodyRotationSpring.Reset(InitialBodyWorld.GetRotation())
66 Записывает в CurrentHeightOffset значение InitialWorld.GetLocation().Z
67 Вызывает BobOffsetSpring.Reset(0.f)
```

<a id="sym-213660"></a>

## FLocomotorPelvis::CalculateBodyTransform

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Private/LocomotorCore.cpp, строка 70 · function

```
void FLocomotorPelvis::CalculateBodyTransform(const TArray<FLocomotorFoot * > AllFeet,const FTransform & RootGoal,FTransform & OutBodyTransform)
```

AST · строки 70–85

```
75 Объявляет — FVector AvgFootPosition = FVector::ZeroVector;
76 Перебор — for (const FLocomotorFoot* FootPtr : AllFeet)
78   Обновляет AvgFootPosition операцией += с FootPtr->CurrentWorldFlatPositionNoEase
80 Объявляет — const float InvNumFeet = 1.0f / AllFeet.Num();
81 Обновляет AvgFootPosition операцией *= с InvNumFeet
83 Вызывает OutBodyTransform.SetRotation(RootGoal.GetRotation())
84 Вызывает OutBodyTransform.SetTranslation(AvgFootPosition)
```

<a id="sym-213661"></a>

## FLocomotor::Reset

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Private/LocomotorCore.cpp, строка 87 · function

```
void FLocomotor::Reset(const FTransform & InInitialRootGoalWorld,const FTransform & InInitialWorldPelvis)
```

AST · строки 87–104

```
89 Записывает в InitialRootGoalWorld значение InInitialRootGoalWorld
90 Записывает в Pelvis.InitialWorld значение InInitialWorldPelvis
91 Вызывает Pelvis.PelvisPositionDamper.Reset(InInitialWorldPelvis.GetLocation())
93 Вызывает AllFeet.Reset()
94 Вызывает FootSets.Reset()
95 Записывает в CurrentGlobalPhase значение 0.0f
96 Записывает в CurrentSpeed значение 0.0f
97 Записывает в CurrentPhaseSpeed значение 0.0f
98 Записывает в CurrentPercentOfMaxSpeed значение 0.0f
99 Записывает в bFullyAtRest значение true
100 Записывает в bAccelerating значение true
101 Записывает в AccumulatedTimeToSimulate значение 0.0f
103 Записывает в bPostInitialized значение false
```

<a id="sym-213662"></a>

## FLocomotor::AddFootSet

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Private/LocomotorCore.cpp, строка 106 · function

```
int32 FLocomotor::AddFootSet(const float PhaseOffset)
```

AST · строки 106–111

```
108 Записывает в bPostInitialized значение false
109 Объявляет — float WrappedPhaseOffset = FMath::Fmod(FMath::Fmod(PhaseOffset, 1.0f) + 1.0f, 1.0f);
110 Возвращает FootSets.Emplace(FLocomotorFootSet(WrappedPhaseOffset, FootSets.Num()))
```

<a id="sym-213663"></a>

## FLocomotor::AddFootToSet

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Private/LocomotorCore.cpp, строка 113 · function

```
int32 FLocomotor::AddFootToSet(const int32 FootSetIndex,const FTransform & InitialWorldFoot,const FLocomotorFootSettings & InSettings)
```

AST · строки 113–140

```
118 Записывает в bPostInitialized значение false
120 Если (!FootSets.IsValidIndex(FootSetIndex))
122   Возвращает INDEX_NONE
125 Объявляет — const int32 FootIndexInSet = FootSets[FootSetIndex].AddFoot(InitialRootGoalWorld, InitialWorldFoot, InSettings);
130 Вызывает AllFeet.Reset(0)
131 Перебор — for (FLocomotorFootSet& FootSet : FootSets)
133   Перебор — for (FLocomotorFoot& Foot : FootSet.GetFeet())
135     Вызывает AllFeet.Add(&Foot)
139 Возвращает FootIndexInSet
```

<a id="sym-213664"></a>

## FLocomotor::SetHead

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Private/LocomotorCore.cpp, строка 142 · function

```
void FLocomotor::SetHead(const FTransform & InitialWorldTransform)
```

Передаёт управление Head.Initialize с аргументами InitialWorldTransform. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает Head.Initialize(InitialWorldTransform)
```

<a id="sym-213665"></a>

## FLocomotor::RunSimulation

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Private/LocomotorCore.cpp, строка 147 · function

```
void FLocomotor::RunSimulation(const FLocomotorInputSettings & InSettings)
```

AST · строки 147–170

```
150 Если (!Initialize())
152   Завершает вызов без значения
156 Записывает в Settings значение InSettings
160 Объявляет — constexpr float MaxTimeStep = 1 / 120.0f;
161 Объявляет — constexpr float MinTimeStep = MaxTimeStep / 4.f;
163 Обновляет AccumulatedTimeToSimulate операцией += с InSettings.DeltaTime
164 Цикл с условием — while (AccumulatedTimeToSimulate > MinTimeStep)
166   Записывает в Settings.DeltaTime значение AccumulatedTimeToSimulate >= MaxTimeStep ? MaxTimeStep : AccumulatedTimeToSimulate
167   Обновляет AccumulatedTimeToSimulate операцией -= с Settings.DeltaTime
168   Вызывает Simulate()
```

<a id="sym-213666"></a>

## FLocomotor::GetFeetCurrent

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Private/LocomotorCore.cpp, строка 172 · function

```
void FLocomotor::GetFeetCurrent(TArray<FTransform> OutTransforms) const
```

AST · строки 172–184

```
175 Если (!ensure(OutTransforms.Num() == AllFeet.Num()))
177   Завершает вызов без значения
180 Цикл — for (int32 FootIndex = 0; FootIndex < AllFeet.Num(); ++FootIndex)
182   Записывает в OutTransforms[FootIndex] значение AllFeet[FootIndex]->CurrentWorld
```

<a id="sym-213667"></a>

## FLocomotor::Simulate

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Private/LocomotorCore.cpp, строка 186 · function

```
void FLocomotor::Simulate()
```

AST · строки 186–193

```
188 Вызывает UpdateWorldSpeedAndPhase()
189 Вызывает UpdateFeetTargets()
190 Вызывает AnimateFeet()
191 Вызывает UpdateBody()
192 Вызывает AnimatePelvis()
```

<a id="sym-213668"></a>

## FLocomotor::Initialize

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Private/LocomotorCore.cpp, строка 195 · function

```
bool FLocomotor::Initialize()
```

AST · строки 195–211

```
197 Если (!bPostInitialized)
199   Вызывает Pelvis.Initialize(AllFeet, InitialRootGoalWorld)
202   Перебор — for (FLocomotorFoot* Foot : AllFeet)
204     Записывает в Foot->InitialRelativeToBody значение Foot->InitialWorld.GetRelativeTransform(Pelvis.InitialBodyWorld)
207   Записывает в bPostInitialized значение true
210 Возвращает !GetFeet().IsEmpty()
```

<a id="sym-213669"></a>

## FLocomotor::UpdateWorldSpeedAndPhase

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Private/LocomotorCore.cpp, строка 213 · function

```
void FLocomotor::UpdateWorldSpeedAndPhase()
```

AST · строки 213–271

```
220 Объявляет — const FTransform InitialPelvisRelativeToRootGoal = Pelvis.InitialWorld.GetRelativeTransform(InitialRootGoalWorld);
221 Объявляет — const FTransform CurrentPelvisAttachedToRootGoal = InitialPelvisRelativeToRootGoal * Settings.CurrentWorldRootGoal;
222 Объявляет — const float DistanceToGoal = FVector::Distance(CurrentPelvisAttachedToRootGoal.GetLocation(), Pelvis.CurrentWorld.GetLocation());
223 Объявляет — const bool GoalFurtherThanSingleStride = DistanceToGoal > Settings.Movement.MinimumStepLength * 2.0f;
227 Объявляет — const float CurrentStoppingDistance = (FMath::Pow(Settings.Movement.SpeedMin, 2) - FMath::Pow(CurrentSpeed, 2)) / (-Settings.Movement.Deceleration * 2.f);
229 Объявляет — const bool bGoalBeyondStoppingDistance = DistanceToGoal > CurrentStoppingDistance;
237 Записывает в bAccelerating значение GoalFurtherThanSingleStride && bGoalBeyondStoppingDistance
238 Объявляет — const float Acceleration = bAccelerating ? Settings.Movement.Acceleration : -Settings.Movement.Deceleration;
240 Записывает в CurrentSpeed значение CurrentSpeed + Acceleration * Settings.DeltaTime
242 Записывает в CurrentSpeed значение FMath::Clamp(CurrentSpeed, Settings.Movement.SpeedMin, Settings.Movement.SpeedMax)
244 Записывает в CurrentPercentOfMaxSpeed значение FMath::GetRangePct(Settings.Movement.SpeedMin, Settings.Movement.SpeedMax, CurrentSpeed)
245 Записывает в CurrentPercentOfMaxSpeed значение FMath::Clamp(CurrentPercentOfMaxSpeed,0.f, 1.f)
246 Записывает в CurrentPhaseSpeed значение FMath::Lerp(Settings.Movement.PhaseSpeedMin, Settings.Movement.PhaseSpeedMax, CurrentPercentOfMaxSpeed)
247 Записывает в CurrentStrideLength значение CurrentSpeed / CurrentPhaseSpeed
250 Если (bFullyAtRest)
253   Записывает в CurrentGlobalPhase значение 0.0f
255 Иначе
258   Обновляет CurrentGlobalPhase операцией += с CurrentPhaseSpeed * Settings.DeltaTime
259   Записывает в CurrentGlobalPhase значение WrapPhaseInRange(CurrentGlobalPhase)
```

<a id="sym-213670"></a>

## FLocomotor::UpdateFeetTargets

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Private/LocomotorCore.cpp, строка 273 · function

```
void FLocomotor::UpdateFeetTargets()
```

AST · строки 273–544

```
277 Перебор — for (FLocomotorFoot* FootPtr : AllFeet)
279   Объявляет — FLocomotorFoot& Foot = *FootPtr;
282   Записывает в Foot.FinalTargetWorld значение Foot.InitialRelativeToRootGoal * Settings.CurrentWorldRootGoal
284   Если (Settings.Movement.bTeleport)
286     Записывает в Foot.CurrentWorld значение Foot.PlantedWorld = Foot.CurrentTargetWorld = Foot.FinalTargetWorld
287     Записывает в Foot.bAtRest значение true
288     Записывает в Foot.bInSwingPhase значение Foot.bUnplantingThisTick = Foot.bWantsToStep = false
289     Переходит к следующей итерации — continue;
292   Если (Settings.Stepping.bEnableGroundCollision)
294     Вызывает ProjectToGroundWithSphereCast(Foot, Foot.FinalTargetWorld)
298   Записывает в Foot.PrevToFinalTargetNorm значение Foot.FinalTargetWorld.GetLocation() - Foot.PlantedWorld.GetLocation()
299   Записывает в Foot.PrevToFinalTargetDistance значение Foot.PrevToFinalTargetNorm.Length()
300   Вызывает Foot.PrevToFinalTargetNorm.Normalize()
303 Если (Settings.Movement.bTeleport)
305   Завершает вызов без значения
310 Объявляет — bool bAnyFeetWantToStep = false;
311 Перебор — for (FLocomotorFoot* FootPtr : AllFeet)
313   Объявляет — FLocomotorFoot& Foot = *FootPtr;
315   Записывает в Foot.bWantsToStep значение Foot.PrevToFinalTargetDistance > Settings.Movement.MinimumStepLength
316   Если (Foot.bWantsToStep)
318     Записывает в bAnyFeetWantToStep значение true
324 Если (bFullyAtRest && bAnyFeetWantToStep)
327   Объявляет — float FurthestDistance = -1.0f;
328   Объявляет — int32 FurthestFootIndex = INDEX_NONE;
329   Цикл — for (int32 FootIndex=0; FootIndex<AllFeet.Num(); ++FootIndex)
331     Объявляет — const FLocomotorFoot* Foot = AllFeet[FootIndex];
332     Если (Foot->PrevToFinalTargetDistance > FurthestDistance)
334       Записывает в FurthestDistance значение Foot->PrevToFinalTargetDistance
335       Записывает в FurthestFootIndex значение FootIndex
340   Записывает в CurrentGlobalPhase значение WrapPhaseInRange(-AllFeet[FurthestFootIndex]->Settings.StaticPhaseOffset)
343   Перебор — for (FLocomotorFoot* FootPtr : AllFeet)
345     Объявляет — FLocomotorFoot& Foot = *FootPtr;
346     Записывает в Foot.CurrentPhase значение Foot.TargetPhase = WrapPhaseInRange(CurrentGlobalPhase + Foot.Settings.StaticPhaseOffset)
347     Записывает в Foot.FootPhaseWhenSwingEnds значение 0.5f
353 Перебор — for (FLocomotorFoot* FootPtr : AllFeet)
355   Объявляет — FLocomotorFoot& Foot = *FootPtr;
358   Объявляет — const bool bWasInSwing = Foot.bInSwingPhase;
360   Записывает в Foot.bInSwingPhase значение Foot.CurrentPhase < Foot.FootPhaseWhenSwingEnds
362   Записывает в Foot.bAtRest значение !Foot.bInSwingPhase && !Foot.bWantsToStep
364   Записывает в Foot.bUnplantingThisTick значение !bWasInSwing && Foot.bInSwingPhase
368 Объявляет — const float PhaseCatchUpPerSecond = CurrentPhaseSpeed * 2.0f;
369 Объявляет — const float PhaseBlendRate = PhaseCatchUpPerSecond * Settings.DeltaTime;
370 Перебор — for (FLocomotorFoot* FootPtr : AllFeet)
372   Объявляет — FLocomotorFoot& Foot = *FootPtr;
375   Если (Foot.bAtRest)
377     Записывает в Foot.CurrentPhase значение Foot.TargetPhase = 1.0f
379   Иначе
381     Объявляет — const int32 FootSetIndex = FMath::Clamp(Foot.Settings.FootSetIndex, 0, FootSets.Num() - 1);
382     Объявляет — const float PhaseOffsetOfSet = FootSets[FootSetIndex].GetPhaseOffset();
383     Объявляет — const float StaticOffsetOfFoot = Foot.Settings.StaticPhaseOffset;
384     Записывает в Foot.TargetPhase значение WrapPhaseInRange(CurrentGlobalPhase + StaticOffsetOfFoot + PhaseOffsetOfSet)
385     Записывает в Foot.CurrentPhase значение BlendTowardsTargetPhase(Foot.CurrentPhase, Foot.TargetPhase, PhaseBlendRate)
390   Если (Foot.bUnplantingThisTick)
392     Записывает в Settings.Stepping.PercentOfStrideInAir значение FMath::Clamp(Settings.Stepping.PercentOfStrideInAir, 0.1f, 0.95f)
393     Записывает в Settings.Stepping.AirExtensionAtMaxSpeed значение FMath::Clamp(Settings.Stepping.AirExtensionAtMaxSpeed,0.0f, 0.95f)
395     Объявляет — const float PercentStrideInAirAtMinSpeed = Settings.Stepping.PercentOfStrideInAir;
396     Объявляет — const float PercentStrideInAirAtMaxSpeed = FMath::Clamp( PercentStrideInAirAtMinSpeed + Settings.Stepping.AirExtensionAtMaxSpeed, Settings.Stepping.PercentOfStrideInAir, 0.95f);
401     Записывает в Foot.FootPhaseWhenSwingEnds значение FMath::Lerp( PercentStrideInAirAtMinSpeed, PercentStrideInAirAtMaxSpeed, CurrentPercentOfMaxSpeed)
409 Перебор — for (FLocomotorFoot* FootPtr : AllFeet)
411   Объявляет — FLocomotorFoot& Foot = *FootPtr;
413   Если (!Foot.bInSwingPhase)
415     Переходит к следующей итерации — continue;
419   Если (Foot.bUnplantingThisTick)
423     Записывает в Foot.StrideOriginWorld значение Foot.InitialRelativeToBody * Pelvis.CurrentBodyWorld
424     Вызывает ProjectToGroundWithSphereCast(Foot, Foot.StrideOriginWorld)
428     Объявляет — const float MinStrideHeight = Settings.Stepping.StepHeight * 0.2f;
429     Объявляет — const float MaxStrideHeight = Settings.Stepping.StepHeight;
430     Записывает в Foot.CurrentStrideHeight значение FMath::Lerp(MinStrideHeight, MaxStrideHeight, CurrentPercentOfMaxSpeed)
434   Объявляет — FTransform NewTarget = FTransform::Identity;
437   Объявляет — const FVector StrideOriginToFinalTarget = Foot.FinalTargetWorld.GetLocation() - Foot.StrideOriginWorld.GetLocation();
438   Объявляет — const float StepLengthToUse = FMath::Min(StrideOriginToFinalTarget.Length(), CurrentStrideLength);
439   Вызывает NewTarget.SetTranslation(Foot.StrideOriginWorld.GetLocation() + StrideOriginToFinalTarget.GetSafeNormal() * StepLengthToUse)
442   Если (Settings.Stepping.bEnableGroundCollision)
444     Объявляет — FVector GroundNormal = ProjectToGroundWithSphereCast(Foot, NewTarget);
449     Объявляет — const FVector Fwd = Settings.CurrentWorldRootGoal.GetRotation().RotateVector(FVector(0,1,0));
450     Объявляет — const FVector Up = FVector(0,0,1);
451     Объявляет — FVector Side;
452     Объявляет — FQuat PitchRotation;
453     Объявляет — FQuat RollRotation;
454     Вызывает CalcPitchRollFromNormal(Fwd, Up, GroundNormal, Side,PitchRotation, RollRotation)
457     Записывает в PitchRotation значение FQuat::FastLerp(FQuat::Identity, PitchRotation, Settings.Stepping.OrientFootToGroundPitch)
458     Записывает в RollRotation значение FQuat::FastLerp(FQuat::Identity, RollRotation, Settings.Stepping.OrientFootToGroundRoll)
461     Вызывает NewTarget.SetRotation(PitchRotation * RollRotation * Foot.FinalTargetWorld.GetRotation())
463   Иначе
468     Вызывает NewTarget.SetRotation(Foot.FinalTargetWorld.GetRotation())
475   Если (Foot.bUnplantingThisTick)
478     Вызывает Foot.CurrentTargetSpring.Reset(NewTarget.GetLocation())
480   Иначе
484     Объявляет — const float OldTargetToFinalDistSq = FVector::DistSquared(Foot.FinalTargetWorld.GetLocation(), Foot.CurrentTargetWorld.GetLocation());
485     Объявляет — const float NewTargetToFinalDistSq = FVector::DistSquared(Foot.FinalTargetWorld.GetLocation(), NewTarget.GetLocation());
486     Если (NewTargetToFinalDistSq < OldTargetToFinalDistSq)
490       Вызывает Foot.CurrentTargetSpring.Update(Settings.DeltaTime, NewTarget.GetLocation(), 10.0f, 2.0f)
491       Вызывает NewTarget.SetTranslation(Foot.CurrentTargetSpring.GetCurrent())
493     Иначе
496       Вызывает NewTarget.SetTranslation(Foot.CurrentTargetWorld.GetLocation())
501   Записывает в Foot.CurrentTargetWorld значение NewTarget
505 Если (Settings.Stepping.bEnableFootCollision)
508   Перебор — for (FLocomotorFoot* FootPtr : AllFeet)
510     Вызывает ResolveFootToFootCollision(*FootPtr)
517 Объявляет — const float FootStepLengthThreshold = FMath::Pow(Settings.Movement.MinimumStepLength * 0.5f, 2);
518 Перебор — for (FLocomotorFoot* FootPtr : AllFeet)
520   Объявляет — FLocomotorFoot& Foot = *FootPtr;
521   Если (Foot.bInSwingPhase)
523     Объявляет — const float StepLengthSq = FVector::DistSquared(Foot.PlantedWorld.GetLocation(), Foot.CurrentTargetWorld.GetLocation());
524     Если (StepLengthSq < FootStepLengthThreshold)
527       Записывает в Foot.bAtRest значение true
528       Записывает в Foot.bInSwingPhase значение false
529       Записывает в Foot.CurrentPhase значение Foot.TargetPhase = 1.0f
535 Записывает в bFullyAtRest значение true
536 Перебор — for (const FLocomotorFoot* FootPtr : AllFeet)
538   Если (!FootPtr->bAtRest)
540     Записывает в bFullyAtRest значение false
541     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-213671"></a>

## FLocomotor::ResolveFootToFootCollision

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Private/LocomotorCore.cpp, строка 546 · function

```
void FLocomotor::ResolveFootToFootCollision(FLocomotorFoot & Foot)
```

AST · строки 546–575

```
549 Если (!Foot.bInSwingPhase)
551   Завершает вызов без значения
555 Цикл — for (int32 OtherFootIndex=0; OtherFootIndex < AllFeet.Num(); ++OtherFootIndex)
557   Объявляет — FLocomotorFoot& OtherFoot = *AllFeet[OtherFootIndex];
558   Если (&Foot == &OtherFoot)
560     Переходит к следующей итерации — continue;
564   Объявляет — FVector CenterA = Foot.CurrentTargetWorld.GetLocation();
565   Объявляет — FVector CenterB = OtherFoot.CurrentTargetWorld.GetLocation();
566   Объявляет — const float RadiusA = Foot.Settings.CollisionRadius * Settings.Stepping.FootCollisionGlobalScale;
567   Объявляет — const float RadiusB = OtherFoot.Settings.CollisionRadius * Settings.Stepping.FootCollisionGlobalScale;
568   Объявляет — constexpr float InvMassA = 1.0f;
569   Объявляет — const float InvMassB = OtherFoot.bInSwingPhase ? 1.0f : 0.0f;
570   Вызывает PushCirclesApartInFloorPlane(CenterA, CenterB, RadiusA, RadiusB, InvMassA, InvMassB)
572   Вызывает Foot.CurrentTargetWorld.SetLocation(CenterA)
573   Вызывает OtherFoot.CurrentTargetWorld.SetLocation(CenterB)
```

<a id="sym-213672"></a>

## FLocomotor::PushCirclesApartInFloorPlane

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Private/LocomotorCore.cpp, строка 577 · function

```
void FLocomotor::PushCirclesApartInFloorPlane(FVector & CenterA,FVector & CenterB,float RadiusA,float RadiusB,float InvMassA,float InvMassB)
```

AST · строки 577–614

```
586 Объявляет — const float TotalInvMass = InvMassA + InvMassB;
587 Если (TotalInvMass <= KINDA_SMALL_NUMBER)
589   Завершает вызов без значения
593 Объявляет — FVector2d FloorPositionA(CenterA);
594 Объявляет — FVector2d FloorPositionB(CenterB);
597 Объявляет — const FVector2d Delta = FloorPositionB - FloorPositionA;
598 Объявляет — const float Distance = Delta.Size();
599 Объявляет — const float CombinedRadii = RadiusA + RadiusB;
602 Если (Distance < CombinedRadii)
604   Объявляет — const float Overlap = CombinedRadii - Distance;
605   Объявляет — const FVector2d Direction = Delta.GetSafeNormal();
608   Объявляет — const FVector2d CorrectionA = -Direction * (Overlap * (InvMassA / TotalInvMass));
609   Объявляет — const FVector2d CorrectionB = Direction * (Overlap * (InvMassB / TotalInvMass));
611   Записывает в CenterA значение CenterA + FVector(CorrectionA.X, CorrectionA.Y, 0.f)
612   Записывает в CenterB значение CenterB + FVector(CorrectionB.X, CorrectionB.Y, 0.f)
```

<a id="sym-213673"></a>

## FLocomotor::ProjectToGroundWithSphereCast

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Private/LocomotorCore.cpp, строка 616 · function

```
FVector FLocomotor::ProjectToGroundWithSphereCast(const FLocomotorFoot & Foot,FTransform & TransformToProject)
```

AST · строки 616–630

```
618 Объявляет — const FVector Offset = FVector(0, 0, FMath::Max(Settings.Stepping.MaxCollisionHeight, 0));
619 Объявляет — const FVector Start = TransformToProject.GetLocation() + Offset;
620 Объявляет — const FVector End = TransformToProject.GetLocation() - Offset;
621 Объявляет — FHitResult HitResult;
622 Объявляет — const bool bDidHit = CastSphere(Start, End, Foot.Settings.CollisionRadius, HitResult);
623 Если (bDidHit)
625   Вызывает TransformToProject.SetLocation(HitResult.ImpactPoint + FVector(0,0,Foot.InitialRelativeToRootGoal.GetLocation().Z))
626   Возвращает HitResult.ImpactNormal
629 Возвращает FVector::ZAxisVector
```

<a id="sym-213674"></a>

## FLocomotor::AnimateFeet

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Private/LocomotorCore.cpp, строка 632 · function

```
void FLocomotor::AnimateFeet()
```

AST · строки 632–727

```
634 Перебор — for (FLocomotorFoot* FootPtr : AllFeet)
636   Объявляет — FLocomotorFoot& Foot = *FootPtr;
638   Если (Foot.bAtRest || !Foot.bInSwingPhase)
641     Записывает в Foot.CurrentWorldFlatPosition значение Foot.CurrentWorld.GetLocation()
642     Записывает в Foot.CurrentWorldFlatPositionNoEase значение Foot.CurrentWorld.GetLocation()
643     Записывает в Foot.PrevWorld значение Foot.CurrentWorld
644     Записывает в Foot.PlantedWorld значение Foot.CurrentWorld
646     Записывает в Foot.CurrentHeightOffset значение 0.f
650   Если (Foot.bInSwingPhase)
653     Записывает в Foot.PrevWorld значение Foot.CurrentWorld
656     Объявляет — float PercentStep = FMath::GetRangePct(0.f, Foot.FootPhaseWhenSwingEnds, Foot.CurrentPhase);
658     Объявляет — float PercentStepEased = EaseInOutNorm(PercentStep, Settings.Stepping.StepEaseIn, Settings.Stepping.StepEaseOut);
661     Объявляет — FVector PlantedPosition = Foot.PlantedWorld.GetLocation();
662     Объявляет — FVector TargetPosition = Foot.CurrentTargetWorld.GetLocation();
663     Объявляет — FVector NewPositionEased = FMath::Lerp(PlantedPosition, TargetPosition, PercentStepEased);
664     Объявляет — FVector NewPositionLinear = FMath::Lerp(PlantedPosition, TargetPosition, PercentStep);
665     Записывает в Foot.CurrentWorldFlatPosition значение NewPositionEased
666     Записывает в Foot.CurrentWorldFlatPositionNoEase значение NewPositionLinear
669     Записывает в Foot.CurrentHeightOffset значение Foot.CurrentStrideHeight * FMath::Sin(PercentStep * PI)
670     Объявляет — const FVector FinalHeightOffset = FVector(0.f, 0.f, Foot.CurrentHeightOffset);
671     Вызывает Foot.CurrentWorld.SetLocation(Foot.CurrentWorldFlatPosition + FinalHeightOffset)
675   Объявляет — FQuat PeelHeelRotation = FQuat::Identity;
676   Если (Foot.bInSwingPhase)
679     Объявляет — constexpr float PeelDurationAsPercentOfSwing = 0.2f;
680     Объявляет — constexpr float PeelPhaseBufferBeforeFootFall = 0.1f;
681     Объявляет — constexpr float PhaseAtPeelStart = 0.0f;
682     Объявляет — const float PhaseAtMaxPeel = Foot.FootPhaseWhenSwingEnds * PeelDurationAsPercentOfSwing;
683     Объявляет — const float PhaseAtPeelEnd = Foot.FootPhaseWhenSwingEnds - PeelPhaseBufferBeforeFootFall;
685     Объявляет — FQuat MaxPeelRotation = FQuat::MakeFromEuler(Foot.Settings.MaxHeelPeel);
686     Объявляет — FQuat MinPeelRotation = FQuat::FastLerp(FQuat::Identity, MaxPeelRotation, 0.25f);
687     Записывает в PeelHeelRotation значение FQuat::FastLerp(MinPeelRotation, MaxPeelRotation, CurrentPercentOfMaxSpeed)
689     Если (Foot.CurrentPhase > PhaseAtMaxPeel)
692       Объявляет — const float PercentFromMaxPeelToEndOfStride = FMath::GetRangePct(PhaseAtMaxPeel, PhaseAtPeelEnd, Foot.CurrentPhase);
693       Записывает в PeelHeelRotation значение FQuat::FastLerp(PeelHeelRotation, FQuat::Identity, PercentFromMaxPeelToEndOfStride).GetNormalized()
695     Иначе
698       Объявляет — const float PercentToMaxPeel = FMath::GetRangePct(PhaseAtPeelStart, PhaseAtMaxPeel, Foot.CurrentPhase);
699       Записывает в PeelHeelRotation значение FQuat::FastLerp(FQuat::Identity, PeelHeelRotation, PercentToMaxPeel).GetNormalized()
706   Объявляет — constexpr float RotationStiffness = 40.f;
707   Объявляет — constexpr float RotationDamping = .9f;
709   Объявляет — const FQuat NewFootRotation = Foot.CurrentRotationSpring.Update( Settings.DeltaTime, Foot.CurrentTargetWorld.GetRotation(), RotationStiffness, RotationDamping);
714   Вызывает Foot.CurrentWorld.SetRotation(NewFootRotation * PeelHeelRotation)
```

<a id="sym-213675"></a>

## FLocomotor::UpdateBody

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Private/LocomotorCore.cpp, строка 729 · function

```
void FLocomotor::UpdateBody()
```

AST · строки 729–819

```
731 Если (AllFeet.IsEmpty())
734   Завершает вызов без значения
739 Вызывает Pelvis.CalculateBodyTransform(AllFeet, Settings.CurrentWorldRootGoal, Pelvis.CurrentBodyTargetWorld)
742 Если (Settings.Movement.bTeleport)
744   Записывает в Pelvis.CurrentBodyWorld значение Pelvis.PreviousBodyTargetWorld = Pelvis.CurrentBodyTargetWorld
745   Записывает в Pelvis.CurrentBodyLead значение FVector::ZeroVector
746   Вызывает Pelvis.BobOffsetSpring.Reset(0)
747   Вызывает Pelvis.BodyLeadDamper.Reset(FVector::ZeroVector)
748   Вызывает Pelvis.BodyRotationSpring.Reset(Pelvis.CurrentBodyWorld.GetRotation())
749   Записывает в Pelvis.CurrentHeightOffset значение Pelvis.CurrentBodyTargetWorld.GetLocation().Z
750   Завершает вызов без значения
754 Объявляет — const bool bPitchBodyWithGround = !FMath::IsNearlyZero(Settings.Pelvis.OrientToGroundPitch);
755 Объявляет — const bool bRollBodyWithGround = !FMath::IsNearlyZero(Settings.Pelvis.OrientToGroundRoll);
756 Если (bPitchBodyWithGround || bRollBodyWithGround)
759   Объявляет — FVector Normal = FVector::ZeroVector;
760   Перебор — for (FLocomotorFoot* Foot : AllFeet)
762     Объявляет — const FVector Offset = FVector(0, 0, FMath::Max(Settings.Stepping.MaxCollisionHeight, 0));
763     Объявляет — FVector Start = Foot->CurrentWorld.GetLocation() + Offset;
764     Объявляет — FVector End = Foot->CurrentWorld.GetLocation() - Offset;
765     Объявляет — FHitResult HitResult;
766     Объявляет — const bool bDidHit = CastSphere(Start, End, Foot->Settings.CollisionRadius, HitResult);
767     Если (bDidHit)
769       Обновляет Normal операцией += с HitResult.Normal
772   Вызывает Normal.Normalize()
775   Объявляет — const FVector Fwd = Settings.CurrentWorldRootGoal.GetRotation().RotateVector(FVector(0,1,0));
776   Объявляет — const FVector Up = FVector(0,0,1);
777   Объявляет — FVector Side;
778   Объявляет — FQuat PitchRotation;
779   Объявляет — FQuat RollRotation;
780   Вызывает CalcPitchRollFromNormal(Fwd, Up, Normal, Side,PitchRotation, RollRotation)
783   Записывает в PitchRotation значение FQuat::FastLerp(FQuat::Identity, PitchRotation, Settings.Pelvis.OrientToGroundPitch)
784   Записывает в RollRotation значение FQuat::FastLerp(FQuat::Identity, RollRotation, Settings.Pelvis.OrientToGroundRoll)
787   Объявляет — FQuat NewPelvisRotation = PitchRotation * RollRotation * Pelvis.CurrentBodyTargetWorld.GetRotation();
788   Вызывает Pelvis.CurrentBodyTargetWorld.SetRotation(NewPelvisRotation)
796 Объявляет — const FVector TargetVelocity = Pelvis.CurrentBodyTargetWorld.GetLocation() - Pelvis.PreviousBodyTargetWorld.GetLocation();
797 Объявляет — float LeadAmountToUse = bAccelerating ? Settings.Pelvis.LeadAmount : -Settings.Pelvis.LeadAmount;
798 Объявляет — const FVector LeadTarget = TargetVelocity * LeadAmountToUse;
799 Записывает в Pelvis.CurrentBodyLead значение Pelvis.BodyLeadDamper.Update( LeadTarget, Settings.DeltaTime, Settings.Pelvis.LeadDampingHalfLife)
803 Объявляет — const FVector ExtrapolatedBodyPosition = Pelvis.CurrentBodyTargetWorld.GetLocation() + Pelvis.CurrentBodyLead;
804 Вызывает Pelvis.CurrentBodyWorld.SetLocation(ExtrapolatedBodyPosition)
809 Объявляет — const FQuat NewBodyRotation = Pelvis.BodyRotationSpring.Update( Settings.DeltaTime, Pelvis.CurrentBodyTargetWorld.GetRotation(), Settings.Pelvis.RotationStiffness, Settings.Pelvis.RotationDamping);
814 Вызывает Pelvis.CurrentBodyWorld.SetRotation(NewBodyRotation)
818 Записывает в Pelvis.PreviousBodyTargetWorld значение Pelvis.CurrentBodyTargetWorld
```

<a id="sym-213676"></a>

## FLocomotor::AnimatePelvis

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Private/LocomotorCore.cpp, строка 821 · function

```
void FLocomotor::AnimatePelvis()
```

AST · строки 821–897

```
826 Объявляет — const FTransform InitialPelvisRelativeToBody = Pelvis.InitialWorld.GetRelativeTransform(Pelvis.InitialBodyWorld);
827 Объявляет — const FTransform CurrentWorldPelvisTarget = InitialPelvisRelativeToBody * Pelvis.CurrentBodyWorld;
860 Записывает в Pelvis.CurrentWorld значение CurrentWorldPelvisTarget
866 Объявляет — float TargetBobOffset = 0.f;
867 Перебор — for (FLocomotorFoot* FootPtr : AllFeet)
869   Обновляет TargetBobOffset операцией += с FootPtr->CurrentHeightOffset
871 Обновляет TargetBobOffset операцией /= с AllFeet.IsEmpty() ? 1.0f : AllFeet.Num()
875 Объявляет — float NumFeetAtRest = 0.f;
876 Перебор — for (const FLocomotorFoot* Foot : AllFeet)
878   Обновляет NumFeetAtRest операцией += с Foot->bAtRest ? 1.0f : 0.f
880 Объявляет — const float PercentFeetAtRest = 1.0f - NumFeetAtRest / AllFeet.Num();
881 Объявляет — const float ScaledStaticOffset = Settings.Pelvis.BobOffset * PercentFeetAtRest;
882 Обновляет TargetBobOffset операцией += с ScaledStaticOffset
885 Объявляет — const float SmoothBobOffset = Pelvis.BobOffsetSpring.Update( Settings.DeltaTime, TargetBobOffset, Settings.Pelvis.BobStiffness, Settings.Pelvis.BobDamping);
893 Объявляет — FVector CurrentLocation = Pelvis.CurrentWorld.GetLocation();
894 Обновляет CurrentLocation.Z операцией += с SmoothBobOffset
895 Вызывает Pelvis.CurrentWorld.SetTranslation(CurrentLocation)
```

<a id="sym-213677"></a>

## FLocomotor::AnimateHead

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Private/LocomotorCore.cpp, строка 899 · function

```
void FLocomotor::AnimateHead()
```

AST · строки 899–907

```
901 Если (!Head.bInitialized)
903   Завершает вызов без значения
```

<a id="sym-213678"></a>

## FLocomotor::EaseInOutNorm

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Private/LocomotorCore.cpp, строка 909 · function

```
float FLocomotor::EaseInOutNorm(const float Input,float EaseInAmount,float EaseOutAmount) const
```

AST · строки 909–915

```
911 Объявляет — const float InputSquared = Input * Input;
912 Объявляет — const float EasedInput = InputSquared / (2.0f * (InputSquared - Input) + 1.0f);
913 Объявляет — const float ClampedEaseAmount = FMath::Clamp(Input < 0.5 ? EaseInAmount : EaseOutAmount, 0.0f, 1.0f);
914 Возвращает FMath::Lerp(Input, EasedInput, ClampedEaseAmount)
```

<a id="sym-213679"></a>

## FLocomotor::WrapPhaseInRange

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Private/LocomotorCore.cpp, строка 917 · function

```
float FLocomotor::WrapPhaseInRange(float PhaseToWrap)
```

AST · строки 917–925

```
919 Вызывает ensure(PhaseToWrap >= -1.f)
920 Если (PhaseToWrap < 0.0f)
922   Обновляет PhaseToWrap операцией += с 1.0f
924 Возвращает PhaseToWrap - FMath::Floor(PhaseToWrap)
```

<a id="sym-213680"></a>

## FLocomotor::BlendTowardsTargetPhase

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Private/LocomotorCore.cpp, строка 927 · function

```
float FLocomotor::BlendTowardsTargetPhase(const float CurrentPhase,const float TargetPhase,const float PhaseBlendRate)
```

AST · строки 927–949

```
930 Объявляет — float DirectDistance = TargetPhase - CurrentPhase;
931 Если (DirectDistance < 0.0f)
934   Обновляет DirectDistance операцией += с 1.0f
938 Объявляет — constexpr float PHASE_OFFSET_THRESHOLD = 0.25f;
939 Если (DirectDistance > PHASE_OFFSET_THRESHOLD)
941   Возвращает CurrentPhase
945 Объявляет — const float DistanceToMove = FMath::Min(DirectDistance, PhaseBlendRate);
948 Возвращает WrapPhaseInRange(CurrentPhase + DistanceToMove)
```

<a id="sym-213681"></a>

## FLocomotor::GetPhaseOffsetForSetFromMovementStyle

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Private/LocomotorCore.cpp, строка 951 · function

```
float FLocomotor::GetPhaseOffsetForSetFromMovementStyle(int32 SetIndex)
```

AST · строки 951–970

```
953 Если (Settings.Movement.Styles.IsEmpty())
955   Возвращает 0.f
958 Если (!ensure(FootSets.IsValidIndex(SetIndex)))
960   Возвращает 0.f
963 Если (Settings.Movement.Styles.Num() == 1)
965   Возвращает 0.f
969 Возвращает 0.f
```

<a id="sym-213682"></a>

## FLocomotor::CastSphere

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Private/LocomotorCore.cpp, строка 972 · function

```
bool FLocomotor::CastSphere(const FVector & Start,const FVector & End,float SphereRadius,FHitResult & OutHitResult)
```

AST · строки 972–1007

```
974 Если (!Settings.Stepping.World)
976   Возвращает false
979 Объявляет — const ECollisionChannel CollisionChannel = UEngineTypes::ConvertToCollisionChannel(Settings.Stepping.TraceChannel);
980 Объявляет — const FCollisionShape CollisionShape = FCollisionShape::MakeSphere(SphereRadius);
982 Объявляет — FCollisionQueryParams QueryParams;
983 Записывает в QueryParams.bTraceComplex значение true
984 Если (Settings.Stepping.IgnoredActor)
986   Вызывает QueryParams.AddIgnoredActor(Settings.Stepping.IgnoredActor)
988 Иначе
988   Если (const UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(Settings.Stepping.IgnoredComponent))
990     Вызывает QueryParams.AddIgnoredComponent(PrimitiveComponent)
993 Объявляет — FCollisionResponseParams ResponseParams(ECR_Ignore);
994 Вызывает ResponseParams.CollisionResponse.SetResponse(ECC_WorldStatic, ECR_Block)
996 Объявляет — bool bHit = Settings.Stepping.World->SweepSingleByChannel( OutHitResult, Start, End, FQuat::Identity, CollisionChannel, CollisionShape, QueryParams, ResponseParams);
1006 Возвращает bHit
```

<a id="sym-213683"></a>

## FLocomotor::CalcPitchRollFromNormal

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Private/LocomotorCore.cpp, строка 1009 · function

```
void FLocomotor::CalcPitchRollFromNormal(const FVector & Fwd,const FVector & Up,const FVector & Normal,FVector & OutSide,FQuat & OutPitchRotation,FQuat & OutRollRotation)
```

AST · строки 1009–1027

```
1019 Записывает в OutSide значение Up.Cross(Fwd)
1022 Объявляет — const FVector NormalInFwdUpPlane = FVector::VectorPlaneProject(Normal, OutSide).GetSafeNormal();
1023 Записывает в OutPitchRotation значение FQuat::FindBetweenNormals(Up, NormalInFwdUpPlane)
1025 Объявляет — const FVector NormalInSideUpPlane = FVector::VectorPlaneProject(Normal, Fwd).GetSafeNormal();
1026 Записывает в OutRollRotation значение FQuat::FindBetweenNormals(Up, NormalInSideUpPlane)
```

<a id="sym-213684"></a>

## FLocomotor::GetPhaseCurrent

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Private/LocomotorCore.cpp, строка 1029 · function

```
float FLocomotor::GetPhaseCurrent() const
```

AST · строки 1029–1032

```
1031 Возвращает CurrentGlobalPhase
```

<a id="sym-213685"></a>

## FRigUnit_Locomotor_Execute

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Private/RigUnit_Locomotor.cpp, строка 10 · function

```
FRigUnit_Locomotor_Execute()
```

AST с фрагментами · строки 10–158

```
12 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_RIGUNIT()
15 Объявляет — URigHierarchy* Hierarchy = ExecuteContext.Hierarchy;
16 Если (Hierarchy == nullptr)
18   Завершает вызов без значения
22 Если (!RootControl.IsValid())
24   Завершает вызов без значения
28 Вызывает CachedRootElement.UpdateCache(FRigElementKey(RootControl, ERigElementType::Control), Hierarchy)
31 Объявляет — bool bNeedsReinitialized = !Locomotor.HasFeet();
32 Если (FeetTransforms.Num() != Locomotor.GetFeet().Num())
34   Записывает в bNeedsReinitialized значение true
37 Объявляет — FTransform ToWorld = ExecuteContext.GetToWorldSpaceTransform();
40 Если (bNeedsReinitialized)
43   Объявляет — const FTransform InitialRootGoalGlobal = Hierarchy->GetInitialGlobalTransform(CachedRootElement.GetIndex());
44   Объявляет — const FTransform InitialPelvisGlobal = Hierarchy->GetInitialGlobalTransform(Pelvis.PelvisBone);
45   Объявляет — const FTransform InitialPelvisWorld = InitialPelvisGlobal * ToWorld;
46   Объявляет — const FTransform InitialRootGoalWorld = InitialRootGoalGlobal * ToWorld;
47   Вызывает Locomotor.Reset(InitialRootGoalWorld, InitialPelvisWorld)
50   Перебор — for (const FFootSet& FootSet : FootSets)
53     Объявляет — int32 FootSetIndex = Locomotor.AddFootSet(FootSet.PhaseOffset);
55     Перебор — for (const FFootSettings& Foot : FootSet.Feet)
57       Если (Foot.AnkleBone.IsValid())
60         Объявляет — FTransform InitialFootTransform = Hierarchy->GetInitialGlobalTransform(Foot.AnkleBone);
61         Объявляет — FVector InitialFootTransformOffset = InitialFootTransform.GetRotation().RotateVector(Foot.StaticLocalOffset);
62         Вызывает InitialFootTransform.SetTranslation(InitialFootTransform.GetLocation() + InitialFootTransformOffset)
63         Объявляет — const FTransform InitialWorldFoot = InitialFootTransform * ToWorld;
66         Объявляет — FLocomotorFootSettings FootSettings;
67         Записывает в FootSettings.CollisionRadius значение Foot.CollisionRadius
68         Записывает в FootSettings.MaxHeelPeel значение Foot.MaxHeelPeel
69         Записывает в FootSettings.StaticLocalOffset значение Foot.StaticLocalOffset * ToWorld.GetScale3D()
71         Вызывает Locomotor.AddFootToSet(FootSetIndex, InitialWorldFoot, FootSettings)
77   Вызывает FeetTransforms.SetNumZeroed(Locomotor.GetFeet().Num())
80 Если (!Locomotor.HasFeet())
82   Завершает вызов без значения
85 Объявляет — FTransform RootTransformNoScale = Hierarchy->GetGlobalTransform(CachedRootElement.GetIndex());
86 Вызывает RootTransformNoScale.SetScale3D(FVector::One())
89 Объявляет — FLocomotorInputSettings Settings;
90 Записывает в Settings.CurrentWorldRootGoal значение RootTransformNoScale * ToWorld
91 Записывает в Settings.DeltaTime значение ExecuteContext.GetDeltaTime() * Movement.GlobalTimeScale
93 Записывает в Settings.Movement.MinimumStepLength значение Movement.MinimumStepLength
94 Записывает в Settings.Movement.SpeedMax значение Movement.SpeedMax
95 Записывает в Settings.Movement.SpeedMin значение Movement.SpeedMin
96 Записывает в Settings.Movement.PhaseSpeedMax значение Movement.PhaseSpeedMax
97 Записывает в Settings.Movement.PhaseSpeedMin значение Movement.PhaseSpeedMin
98 Записывает в Settings.Movement.Acceleration значение Movement.Acceleration
99 Записывает в Settings.Movement.Deceleration значение Movement.Deceleration
100 Перебор — for (ELocomotorMovementStyle Style : Movement.Styles)
102   Объявляет — EMovementStyle StyleToAdd = static_cast<EMovementStyle>(Style);
103   Вызывает Settings.Movement.Styles.Add(StyleToAdd)
105 Записывает в Settings.Movement.bTeleport значение Movement.bTeleport
106 Записывает в Settings.Stepping.PercentOfStrideInAir значение Stepping.PercentOfStrideInAir
107 Записывает в Settings.Stepping.AirExtensionAtMaxSpeed значение Stepping.AirExtensionAtMaxSpeed
108 Записывает в Settings.Stepping.StepHeight значение Stepping.StepHeight
109 Записывает в Settings.Stepping.StepEaseIn значение Stepping.StepEaseIn
110 Записывает в Settings.Stepping.StepEaseOut значение Stepping.StepEaseOut
111 Записывает в Settings.Stepping.bEnableFootCollision значение Stepping.bEnableFootCollision
112 Записывает в Settings.Stepping.FootCollisionGlobalScale значение Stepping.FootCollisionGlobalScale
113 Записывает в Settings.Stepping.bEnableGroundCollision значение Stepping.bEnableGroundCollision
114 Записывает в Settings.Stepping.MaxCollisionHeight значение Stepping.MaxCollisionHeight
115 Записывает в Settings.Stepping.TraceChannel значение Stepping.TraceChannel
116 Записывает в Settings.Stepping.OrientFootToGroundPitch значение Stepping.OrientFootToGroundPitch
117 Записывает в Settings.Stepping.OrientFootToGroundRoll значение Stepping.OrientFootToGroundRoll
118 Записывает в Settings.Stepping.IgnoredActor значение ExecuteContext.GetOwningActor()
119 Записывает в Settings.Stepping.IgnoredComponent значение ExecuteContext.GetOwningComponent()
120 Записывает в Settings.Stepping.World значение ExecuteContext.GetWorld()
122 Записывает в Settings.Pelvis.InputPelvisComponentSpace значение Hierarchy->GetGlobalTransform(Pelvis.PelvisBone)
123 Записывает в Settings.Pelvis.PositionDampingHalfLife значение Pelvis.PositionDampingHalfLife
124 Записывает в Settings.Pelvis.RotationStiffness значение Pelvis.RotationStiffness
125 Записывает в Settings.Pelvis.RotationDamping значение Pelvis.RotationDamping
126 Записывает в Settings.Pelvis.LeadAmount значение Pelvis.LeadAmount
127 Записывает в Settings.Pelvis.LeadDampingHalfLife значение Pelvis.LeadDampingHalfLife
128 Записывает в Settings.Pelvis.BobOffset значение Pelvis.BobOffset
129 Записывает в Settings.Pelvis.BobStiffness значение Pelvis.BobStiffness
130 Записывает в Settings.Pelvis.BobDamping значение Pelvis.BobDamping
131 Записывает в Settings.Pelvis.OrientToGroundPitch значение Pelvis.OrientToGroundPitch
132 Записывает в Settings.Pelvis.OrientToGroundRoll значение Pelvis.OrientToGroundRoll
134 Вызывает Locomotor.RunSimulation(Settings)
137 Объявляет — const TArray<FLocomotorFoot*>& AllFeet = Locomotor.GetFeet();
138 Цикл — for (int32 FootIndex=0 ; FootIndex<AllFeet.Num(); ++FootIndex)
140   Записывает в FeetTransforms[FootIndex] значение ExecuteContext.ToVMSpace(AllFeet[FootIndex]->CurrentWorld)
144 Объявляет — constexpr bool bInitial = false;
145 Объявляет — constexpr bool bAffectChildren = true;
146 Объявляет — constexpr bool bSetupUndo = false;
147 Объявляет — constexpr bool bPrintPythonCommands = false;
148 Вызывает Hierarchy->SetGlobalTransform( Pelvis.PelvisBone, ExecuteContext.ToVMSpace(Locomotor.GetPelvisCurrent()), bInitial, bAffectChildren, bSetupUndo, bPrintPythonCommands)
157 Вызывает Debug.DrawDebug(ExecuteContext.GetDrawInterface(), Locomotor, ExecuteContext.GetToWorldSpaceTransform().Inverse())
```

<a id="sym-213686"></a>

## FLocomotorDebugSettings::DrawDebug

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Private/RigUnit_Locomotor.cpp, строка 160 · function

```
void FLocomotorDebugSettings::DrawDebug(FRigVMDrawInterface * DrawInterface,const FLocomotor & Locomotor,const FTransform & WorldToGlobal) const
```

AST · строки 160–288

```
166 Если (DrawInterface == nullptr || !bDrawDebug)
168   Завершает вызов без значения
171 Объявляет — const TArray<FLocomotorFoot*>& Feet = Locomotor.GetFeet();
172 Объявляет — int32 FootIndex = 0;
173 Перебор — for (const FLocomotorFoot* Foot : Feet)
175   Объявляет — const float FootPointSize = Scale * 0.35f;
177   Если (bDrawCurrentFeet)
180     Вызывает DrawInterface->DrawAxes(WorldToGlobal, Foot->CurrentWorld, FootPointSize, Thickness)
183   Если (bDrawCurrentFeetFlat)
186     Вызывает DrawInterface->DrawPoint(WorldToGlobal, Foot->CurrentWorldFlatPosition, FootPointSize, FLinearColor::Blue)
189   Если (bDrawCurrentFeetTarget)
192     Вызывает DrawInterface->DrawPoint(WorldToGlobal, Foot->CurrentTargetWorld.GetLocation(), FootPointSize, FLinearColor::Green)
195   Если (bDrawPrevFeetTarget)
198     Вызывает DrawInterface->DrawPoint(WorldToGlobal, Foot->PlantedWorld.GetLocation(), FootPointSize, FLinearColor::Yellow)
199     Вызывает DrawInterface->DrawLine( WorldToGlobal, Foot->PlantedWorld.GetLocation(), Foot->CurrentTargetWorld.GetLocation(), FLinearColor::Yellow, Thickness)
204     Вызывает DrawInterface->DrawLine( WorldToGlobal, Foot->CurrentTargetWorld.GetLocation(), Foot->FinalTargetWorld.GetLocation(), FLinearColor::Gray, Thickness)
211   Если (bDrawFinalFeetTarget)
214     Вызывает DrawInterface->DrawPoint(WorldToGlobal, Foot->FinalTargetWorld.GetLocation(), FootPointSize, FLinearColor::Black)
217   Если (bDrawFeetCollision)
219     Объявляет — FTransform FootNoRotation = Foot->CurrentWorld;
220     Вызывает FootNoRotation.SetRotation(FQuat::Identity)
221     Вызывает DrawInterface->DrawCircle( WorldToGlobal, FootNoRotation, Foot->Settings.CollisionRadius * Locomotor.GetSettings().Stepping.FootCollisionGlobalScale, FLinearColor::White, Thickness, 12)
230   Операция — ++FootIndex
234 Если (bDrawPhaseCircle)
236   Объявляет — const float Radius = Scale * 2.0f;
239   Объявляет — const FLocomotorInputSettings& Settings = Locomotor.GetSettings();
240   Объявляет — FTransform RootGoalNoRotation = Settings.CurrentWorldRootGoal * WorldToGlobal;
241   Вызывает RootGoalNoRotation.SetRotation(FQuat::Identity)
242   Вызывает DrawInterface->DrawCircle( FTransform::Identity, RootGoalNoRotation, Radius, FLinearColor::Black, Thickness*2.f, 24 /*num sides*/)
251   Объявляет — const float AngleRadians = FMath::Lerp(0.0f, 2*PI, Locomotor.GetPhaseCurrent());
252   Объявляет — const FVector ArrowDirection = FVector(FMath::Cos(AngleRadians), FMath::Sin(AngleRadians), 0.0f) * Radius;
253   Вызывает DrawInterface->DrawLine( FTransform::Identity, RootGoalNoRotation.GetLocation(), RootGoalNoRotation.GetLocation() + ArrowDirection, FLinearColor::Green, Thickness)
260   Объявляет — const FVector ArrowSide = FVector(0.0f, 3.0f, 0.0f);
261   Вызывает DrawInterface->DrawArrow( Settings.CurrentWorldRootGoal * WorldToGlobal, FVector::RightVector * Radius, ArrowSide, FLinearColor::Black, Thickness*2.f)
269 Если (bDrawBody)
271   Объявляет — FTransform BodyCurrent = Locomotor.GetBodyCurrent();
272   Объявляет — FTransform BodyTarget = Locomotor.GetBodyTarget();
273   Объявляет — FTransform PelvisCurrent = Locomotor.GetPelvisCurrent();
274   Вызывает BodyCurrent.SetScale3D(BodyCurrent.GetScale3D() * Scale * 0.4f)
275   Вызывает BodyTarget.SetScale3D(BodyTarget.GetScale3D() * Scale * 0.2f)
276   Вызывает PelvisCurrent.SetScale3D(PelvisCurrent.GetScale3D() * Scale * 0.5f)
277   Вызывает DrawInterface->DrawBox(FTransform::Identity,BodyCurrent, FLinearColor::Green, Thickness)
278   Вызывает DrawInterface->DrawBox(FTransform::Identity,BodyTarget, FLinearColor::Black, Thickness)
279   Вызывает DrawInterface->DrawBox(FTransform::Identity, PelvisCurrent, FLinearColor::Green, Thickness)
281   Вызывает DrawInterface->DrawLine( FTransform::Identity, BodyCurrent.GetLocation(), PelvisCurrent.GetLocation(), FLinearColor::Gray, Thickness)
```

<a id="sym-213687"></a>

## FLocomotorModule::StartupModule

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/Locomotor.h, строка 12 · prototype

```
void FLocomotorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0214.md#sym-213654)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-213688"></a>

## FLocomotorModule::ShutdownModule

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/Locomotor.h, строка 13 · prototype

```
void FLocomotorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0214.md#sym-213655)

<a id="sym-213689"></a>

## FVectorDamper::Update

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 14 · function

```
const FVector & FVectorDamper::Update(const FVector & TargetValue,const float DeltaTime,const float HalfLife=0.1f)
```

Границы Ctags · строки 14–23

```
16 Объявляет — constexpr float NaturalLogTwo = 0.69314718056f;
17 Объявляет — constexpr float Epsilon = 1e-5f;
18 Объявляет — const float Param = 1.0f - FastNegExp((NaturalLogTwo * DeltaTime) / (HalfLife + Epsilon));
19 Записывает в CurrentValue.X значение FMath::Lerp(CurrentValue.X, TargetValue.X, Param)
20 Записывает в CurrentValue.Y значение FMath::Lerp(CurrentValue.Y, TargetValue.Y, Param)
21 Записывает в CurrentValue.Z значение FMath::Lerp(CurrentValue.Z, TargetValue.Z, Param)
22 Возвращает CurrentValue
```

<a id="sym-213690"></a>

## FVectorDamper::FastNegExp

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 25 · function

```
float FVectorDamper::FastNegExp(float x)
```

AST · строки 25–29

```
28 Возвращает 1.0f / (1.0f + x + 0.48f*x*x + 0.235f*x*x*x)
```

<a id="sym-213691"></a>

## FVectorDamper::Reset

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 31 · function

```
void FVectorDamper::Reset(const FVector & InValue)
```

Выполняет присваивание CurrentValue из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–34

```
33 Записывает в CurrentValue значение InValue
```

<a id="sym-213692"></a>

## FVectorDamper::GetCurrentValue

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 36 · function

```
FVector FVectorDamper::GetCurrentValue() const
```

AST · строки 36–39

```
38 Возвращает CurrentValue
```

<a id="sym-213693"></a>

## FFloatSpring::FFloatSpring

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 48 · prototype

```
FFloatSpring::FFloatSpring()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-213694"></a>

## FFloatSpring::Update

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 50 · function

```
float FFloatSpring::Update(float DeltaTime,const float & TargetValue,const float Stiffness,const float Damping)
```

AST · строки 50–58

```
52 Записывает в CurrentValue значение UKismetMathLibrary::FloatSpringInterp( CurrentValue, TargetValue, SpringState, Stiffness, Damping, DeltaTime, 1.0f, 0.0f)
57 Возвращает CurrentValue
```

<a id="sym-213695"></a>

## FFloatSpring::Reset

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 60 · function

```
void FFloatSpring::Reset(const float & InValue)
```

AST · строки 60–64

```
62 Записывает в CurrentValue значение InValue
63 Вызывает SpringState.Reset()
```

<a id="sym-213696"></a>

## FFloatSpring::GetCurrent

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 66 · function

```
float FFloatSpring::GetCurrent() const
```

AST · строки 66–69

```
68 Возвращает CurrentValue
```

<a id="sym-213697"></a>

## FVectorSpring::FVectorSpring

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 79 · prototype

```
FVectorSpring::FVectorSpring()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-213698"></a>

## FVectorSpring::Update

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 81 · function

```
FVector FVectorSpring::Update(float DeltaTime,const FVector & TargetValue,const float Stiffness,const float Damping)
```

AST · строки 81–89

```
83 Записывает в CurrentValue значение UKismetMathLibrary::VectorSpringInterp( CurrentValue, TargetValue, SpringState, Stiffness, Damping, DeltaTime, 1.0f, 0.0f)
88 Возвращает CurrentValue
```

<a id="sym-213699"></a>

## FVectorSpring::Reset

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 91 · function

```
void FVectorSpring::Reset(const FVector & InValue)
```

AST · строки 91–95

```
93 Записывает в CurrentValue значение InValue
94 Вызывает SpringState.Reset()
```

<a id="sym-213700"></a>

## FVectorSpring::GetCurrent

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 97 · function

```
FVector FVectorSpring::GetCurrent() const
```

AST · строки 97–100

```
99 Возвращает CurrentValue
```

<a id="sym-213701"></a>

## FQuatSpring::FQuatSpring

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 111 · prototype

```
FQuatSpring::FQuatSpring()
```

Явное объявление · строки 111–111

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-213702"></a>

## FQuatSpring::Update

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 113 · function

```
FQuat FQuatSpring::Update(float DeltaTime,const FQuat & Target,const float Stiffness,const float Damping)
```

AST · строки 113–120

```
115 Записывает в Current значение UKismetMathLibrary::QuaternionSpringInterp( Current, Target, SpringState, Stiffness, Damping, DeltaTime, 1.0f, 0.0f)
119 Возвращает Current
```

<a id="sym-213703"></a>

## FQuatSpring::Reset

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 122 · function

```
void FQuatSpring::Reset(const FQuat & InValue)
```

AST · строки 122–126

```
124 Записывает в Current значение InValue
125 Вызывает SpringState.Reset()
```

<a id="sym-213704"></a>

## FQuatSpring::GetCurrent

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 128 · function

```
FQuat FQuatSpring::GetCurrent() const
```

AST · строки 128–131

```
130 Возвращает Current
```

<a id="sym-213705"></a>

## FPlaneConstraint::FPlaneConstraint

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 288 · function

```
FPlaneConstraint::FPlaneConstraint()
```

AST · строки 288–288

```
288 Инициализирует — : Active(false), Normal(FVector::UpVector)
288 Пустое тело функции.
```

<a id="sym-213706"></a>

## FLocomotorFoot::FLocomotorFoot

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 296 · prototype

```
FLocomotorFoot::FLocomotorFoot(const FTransform & InitialWorldRootGoal,const FTransform & InitialWorldFoot,const FLocomotorFootSettings & InSettings)
```

[Разбор связанной реализации](symbols-0214.md#sym-213656)

<a id="sym-213707"></a>

## FLocomotorFootSet::FLocomotorFootSet

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 359 · function

```
FLocomotorFootSet::FLocomotorFootSet(const float InPhaseOffset,int32 InSetIndex)
```

AST · строки 359–359

```
359 Инициализирует — : PhaseOffset(InPhaseOffset), SetIndex(InSetIndex)
359 Пустое тело функции.
```

<a id="sym-213708"></a>

## FLocomotorFootSet::AddFoot

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 362 · prototype

```
int32 FLocomotorFootSet::AddFoot(const FTransform & InitialWorldRootGoal,const FTransform & InitialWorldFoot,const FLocomotorFootSettings & InSettings)
```

[Разбор связанной реализации](symbols-0214.md#sym-213657)

Комментарий исходника

```
add a foot, returns the index of the foot or -1 if no set found
```

<a id="sym-213709"></a>

## FLocomotorFootSet::GetFeet

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 368 · function

```
TArray<FLocomotorFoot> & FLocomotorFootSet::GetFeet()
```

Границы Ctags · строки 368–368

```
368 Возвращает Feet
```

<a id="sym-213710"></a>

## FLocomotorFootSet::GetFeet

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 369 · function

```
const TArray<FLocomotorFoot> & FLocomotorFootSet::GetFeet() const
```

Границы Ctags · строки 369–369

```
369 Возвращает Feet
```

<a id="sym-213711"></a>

## FLocomotorFootSet::GetNumFeet

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 372 · function

```
int32 FLocomotorFootSet::GetNumFeet() const
```

Возвращает результат Feet.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–372

```
372 Возвращает Feet.Num()
```

<a id="sym-213712"></a>

## FLocomotorFootSet::GetPhaseOffset

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 375 · function

```
float FLocomotorFootSet::GetPhaseOffset() const
```

AST · строки 375–375

```
375 Возвращает PhaseOffset
```

<a id="sym-213713"></a>

## FLocomotorHead::FLocomotorHead

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 389 · prototype

```
FLocomotorHead::FLocomotorHead()
```

Явное объявление · строки 389–389

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-213714"></a>

## FLocomotorHead::Initialize

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 391 · prototype

```
void FLocomotorHead::Initialize(const FTransform & InInitialWorld)
```

[Разбор связанной реализации](symbols-0214.md#sym-213658)

<a id="sym-213715"></a>

## FLocomotorPelvis::FLocomotorPelvis

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 403 · prototype

```
FLocomotorPelvis::FLocomotorPelvis()
```

Явное объявление · строки 403–403

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-213716"></a>

## FLocomotorPelvis::Initialize

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 405 · prototype

```
void FLocomotorPelvis::Initialize(const TArray<FLocomotorFoot * > & AllFeet,const FTransform & InitialRootGoalWorld)
```

[Разбор связанной реализации](symbols-0214.md#sym-213659)

<a id="sym-213717"></a>

## FLocomotorPelvis::CalculateBodyTransform

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 407 · prototype

```
void FLocomotorPelvis::CalculateBodyTransform(const TArray<FLocomotorFoot * > AllFeet,const FTransform & RootGoal,FTransform & OutBodyTransform)
```

[Разбор связанной реализации](symbols-0214.md#sym-213660)

<a id="sym-213718"></a>

## FLocomotor::FLocomotor

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 440 · prototype

```
FLocomotor::FLocomotor()
```

Явное объявление · строки 440–440

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-213719"></a>

## FLocomotor::Reset

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 443 · prototype

```
void FLocomotor::Reset(const FTransform & InInitialRootGoalWorld,const FTransform & InInitialWorldPelvis)
```

[Разбор связанной реализации](symbols-0214.md#sym-213661)

Комментарий исходника

```
initialize all internal data structures (can be called multiple times)
```

<a id="sym-213720"></a>

## FLocomotor::AddFootSet

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 448 · prototype

```
int32 FLocomotor::AddFootSet(const float PhaseOffset)
```

[Разбор связанной реализации](symbols-0214.md#sym-213662)

Комментарий исходника

```
add a set of feet, returns the foot set
```

<a id="sym-213721"></a>

## FLocomotor::AddFootToSet

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 451 · prototype

```
int32 FLocomotor::AddFootToSet(const int32 FootSetIndex,const FTransform & InitialWorldFoot,const FLocomotorFootSettings & InSettings)
```

[Разбор связанной реализации](symbols-0214.md#sym-213663)

Комментарий исходника

```
add a foot, returns the index of the foot or -1 if no set found
```

<a id="sym-213722"></a>

## FLocomotor::SetHead

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 457 · prototype

```
void FLocomotor::SetHead(const FTransform & InitialWorldTransform)
```

[Разбор связанной реализации](symbols-0214.md#sym-213664)

Комментарий исходника

```
set the head transform and settings
```

<a id="sym-213723"></a>

## FLocomotor::RunSimulation

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 460 · prototype

```
void FLocomotor::RunSimulation(const FLocomotorInputSettings & Settings)
```

[Разбор связанной реализации](symbols-0214.md#sym-213665)

Комментарий исходника

```
update the simulation state and generate new foot transforms
```

<a id="sym-213724"></a>

## FLocomotor::HasFeet

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 463 · function

```
bool FLocomotor::HasFeet() const
```

AST · строки 463–463

```
463 Возвращает !AllFeet.IsEmpty()
```

<a id="sym-213725"></a>

## FLocomotor::GetFootSets

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 466 · function

```
const TArray<FLocomotorFootSet> & FLocomotor::GetFootSets() const
```

Границы Ctags · строки 466–466

```
466 Возвращает FootSets
```

<a id="sym-213726"></a>

## FLocomotor::GetPelvisCurrent

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 469 · function

```
const FTransform & FLocomotor::GetPelvisCurrent() const
```

Границы Ctags · строки 469–469

```
469 Возвращает Pelvis.CurrentWorld
```

<a id="sym-213727"></a>

## FLocomotor::GetBodyCurrent

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 472 · function

```
const FTransform & FLocomotor::GetBodyCurrent() const
```

Границы Ctags · строки 472–472

```
472 Возвращает Pelvis.CurrentBodyWorld
```

<a id="sym-213728"></a>

## FLocomotor::GetBodyTarget

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 475 · function

```
const FTransform & FLocomotor::GetBodyTarget() const
```

Границы Ctags · строки 475–475

```
475 Возвращает Pelvis.CurrentBodyTargetWorld
```

<a id="sym-213729"></a>

## FLocomotor::GetPhaseCurrent

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 478 · prototype

```
float FLocomotor::GetPhaseCurrent() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213684)

Комментарий исходника

```
get the current phase
```

<a id="sym-213730"></a>

## FLocomotor::GetSettings

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 481 · function

```
const FLocomotorInputSettings & FLocomotor::GetSettings() const
```

Границы Ctags · строки 481–481

```
481 Возвращает Settings
```

<a id="sym-213731"></a>

## FLocomotor::GetFeetCurrent

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 484 · prototype

```
void FLocomotor::GetFeetCurrent(TArray<FTransform> OutTransforms) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213666)

Комментарий исходника

```
get final foot transforms
```

<a id="sym-213732"></a>

## FLocomotor::GetFeet

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 487 · function

```
TArray<FLocomotorFoot * > & FLocomotor::GetFeet()
```

Границы Ctags · строки 487–487

```
487 Возвращает AllFeet
```

<a id="sym-213733"></a>

## FLocomotor::GetFeet

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 488 · function

```
const TArray<FLocomotorFoot * > & FLocomotor::GetFeet() const
```

Границы Ctags · строки 488–488

```
488 Возвращает AllFeet
```

<a id="sym-213734"></a>

## FLocomotor::Simulate

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 492 · prototype

```
void FLocomotor::Simulate()
```

[Разбор связанной реализации](symbols-0214.md#sym-213667)

<a id="sym-213735"></a>

## FLocomotor::Initialize

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 493 · prototype

```
bool FLocomotor::Initialize()
```

[Разбор связанной реализации](symbols-0214.md#sym-213668)

<a id="sym-213736"></a>

## FLocomotor::UpdateWorldSpeedAndPhase

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 494 · prototype

```
void FLocomotor::UpdateWorldSpeedAndPhase()
```

[Разбор связанной реализации](symbols-0214.md#sym-213669)

<a id="sym-213737"></a>

## FLocomotor::UpdateFeetTargets

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 495 · prototype

```
void FLocomotor::UpdateFeetTargets()
```

[Разбор связанной реализации](symbols-0214.md#sym-213670)

<a id="sym-213738"></a>

## FLocomotor::AnimateFeet

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 496 · prototype

```
void FLocomotor::AnimateFeet()
```

[Разбор связанной реализации](symbols-0214.md#sym-213674)

<a id="sym-213739"></a>

## FLocomotor::UpdateBody

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 497 · prototype

```
void FLocomotor::UpdateBody()
```

[Разбор связанной реализации](symbols-0214.md#sym-213675)

<a id="sym-213740"></a>

## FLocomotor::AnimatePelvis

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 498 · prototype

```
void FLocomotor::AnimatePelvis()
```

[Разбор связанной реализации](symbols-0214.md#sym-213676)

<a id="sym-213741"></a>

## FLocomotor::AnimateHead

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 499 · prototype

```
void FLocomotor::AnimateHead()
```

[Разбор связанной реализации](symbols-0214.md#sym-213677)

<a id="sym-213742"></a>

## FLocomotor::ResolveFootToFootCollision

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 501 · prototype

```
void FLocomotor::ResolveFootToFootCollision(FLocomotorFoot & Foot)
```

[Разбор связанной реализации](symbols-0214.md#sym-213671)

<a id="sym-213743"></a>

## FLocomotor::PushCirclesApartInFloorPlane

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 502 · prototype

```
void FLocomotor::PushCirclesApartInFloorPlane(FVector & CenterA,FVector & CenterB,float RadiusA,float RadiusB,float InvMassA,float InvMassB)
```

[Разбор связанной реализации](symbols-0214.md#sym-213672)

<a id="sym-213744"></a>

## FLocomotor::ProjectToGroundWithSphereCast

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 509 · prototype

```
FVector FLocomotor::ProjectToGroundWithSphereCast(const FLocomotorFoot & Foot,FTransform & TransformToProject)
```

[Разбор связанной реализации](symbols-0214.md#sym-213673)

<a id="sym-213745"></a>

## FLocomotor::EaseInOutNorm

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 511 · prototype

```
float FLocomotor::EaseInOutNorm(const float Input,float EaseInAmount,float EaseOutAmount) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213678)

<a id="sym-213746"></a>

## FLocomotor::WrapPhaseInRange

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 512 · prototype

```
float FLocomotor::WrapPhaseInRange(const float PhaseToWrap)
```

[Разбор связанной реализации](symbols-0214.md#sym-213679)

<a id="sym-213747"></a>

## FLocomotor::BlendTowardsTargetPhase

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 513 · prototype

```
float FLocomotor::BlendTowardsTargetPhase(const float CurrentPhase,const float TargetPhase,const float PhaseBlendRate)
```

[Разбор связанной реализации](symbols-0214.md#sym-213680)

<a id="sym-213748"></a>

## FLocomotor::GetPhaseOffsetForSetFromMovementStyle

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 514 · prototype

```
float FLocomotor::GetPhaseOffsetForSetFromMovementStyle(int32 SetIndex)
```

[Разбор связанной реализации](symbols-0214.md#sym-213681)

<a id="sym-213749"></a>

## FLocomotor::CastSphere

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 516 · prototype

```
bool FLocomotor::CastSphere(const FVector & Start,const FVector & End,float SphereRadius,FHitResult & OutHitResult)
```

[Разбор связанной реализации](symbols-0214.md#sym-213682)

<a id="sym-213750"></a>

## FLocomotor::CalcPitchRollFromNormal

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/LocomotorCore.h, строка 518 · prototype

```
void FLocomotor::CalcPitchRollFromNormal(const FVector & Fwd,const FVector & Up,const FVector & Normal,FVector & OutSide,FQuat & OutPitchRotation,FQuat & OutRollRotation)
```

[Разбор связанной реализации](symbols-0214.md#sym-213683)

<a id="sym-213751"></a>

## FLocomotorDebugSettings::FLocomotorDebugSettings

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/RigUnit_Locomotor.h, строка 16 · function

```
FLocomotorDebugSettings::FLocomotorDebugSettings()
```

AST · строки 16–27

```
16 Инициализирует — : bDrawDebug(true), bDrawBody(true), bDrawPhaseCircle(true), bDrawCurrentFeet(true), bDrawCurrentFeetFlat(true), bDrawCurrentFeetTarget(true), bDrawPrevFeetTarget(true), bDrawFinalFeetTarget(true), bDrawFeetCollision(true), Scale(25.0f), Thickness(0.5f)
27 Пустое тело функции.
```

<a id="sym-213752"></a>

## FLocomotorDebugSettings::DrawDebug

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/RigUnit_Locomotor.h, строка 62 · prototype

```
void FLocomotorDebugSettings::DrawDebug(FRigVMDrawInterface * DrawInterface,const FLocomotor & Locomotor,const FTransform & WorldToGlobal) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213686)

<a id="sym-213753"></a>

## FMovementSettings::FMovementSettings

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/RigUnit_Locomotor.h, строка 78 · function

```
FMovementSettings::FMovementSettings()
```

AST · строки 78–85

```
78 Инициализирует — : MinimumStepLength(10.f), SpeedMax(80.f), SpeedMin(50.f), Acceleration(100.f), Deceleration(30.f), GlobalTimeScale(1.f), bTeleport(false)
85 Пустое тело функции.
```

<a id="sym-213754"></a>

## FStepSettings::FStepSettings

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/RigUnit_Locomotor.h, строка 133 · function

```
FStepSettings::FStepSettings()
```

AST · строки 133–145

```
133 Инициализирует — : PercentOfStrideInAir(0.35f), AirExtensionAtMaxSpeed(0.2f), StepHeight(6.f), StepEaseIn(0.5f), StepEaseOut(0.2f), bEnableFootCollision(true), FootCollisionGlobalScale(1.0f), bEnableGroundCollision(true), MaxCollisionHeight(30.0f), TraceChannel(ETraceTypeQuery::TraceTypeQuery1), OrientFootToGroundPitch(0.8f), OrientFootToGroundRoll(0.5f)
145 Пустое тело функции.
```

<a id="sym-213755"></a>

## FPelvisSettings::FPelvisSettings

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/RigUnit_Locomotor.h, строка 198 · function

```
FPelvisSettings::FPelvisSettings()
```

AST · строки 198–209

```
198 Инициализирует — : PelvisBone(FRigElementKey(NAME_None, ERigElementType::Bone)), PositionDampingHalfLife(0.1f), RotationStiffness(40.0f), RotationDamping(0.9f), LeadAmount(2.0f), LeadDampingHalfLife(0.1f), BobOffset(-8.f), BobStiffness(40.f), BobDamping(.9f), OrientToGroundPitch(-0.3f), OrientToGroundRoll(-0.3f)
209 Пустое тело функции.
```

<a id="sym-213756"></a>

## FSpineSettings::FSpineSettings

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/RigUnit_Locomotor.h, строка 256 · function

```
FSpineSettings::FSpineSettings()
```

AST · строки 256–260

```
256 Инициализирует — : SpineBone(FRigElementKey(NAME_None, ERigElementType::Bone)), PitchAngleMax(30.0f), PitchStiffness(150.f), PitchDamping(0.9f)
260 Пустое тело функции.
```

<a id="sym-213757"></a>

## FHeadSettings::FHeadSettings

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/RigUnit_Locomotor.h, строка 284 · function

```
FHeadSettings::FHeadSettings()
```

AST · строки 284–288

```
284 Инициализирует — : HeadBone(FRigElementKey(NAME_None, ERigElementType::Bone)), AngleMax(30.0f), Stiffness(150.f), Damping(0.9f)
288 Пустое тело функции.
```

<a id="sym-213758"></a>

## FFootSettings::FFootSettings

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/RigUnit_Locomotor.h, строка 313 · prototype

```
FFootSettings::FFootSettings()
```

Явное объявление · строки 313–313

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-213759"></a>

## FFootSet::FFootSet

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/RigUnit_Locomotor.h, строка 336 · prototype

```
FFootSet::FFootSet()
```

Явное объявление · строки 336–336

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-213760"></a>

## FRigUnit_Locomotor::RIGVM_METHOD

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/RigUnit_Locomotor.h, строка 355 · prototype

```
FRigUnit_Locomotor::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-213761"></a>

## FRigUnit_Locomotor::FRigUnit_Locomotor

Plugins/Experimental/Animation/Locomotor/Source/Locomotor/Public/RigUnit_Locomotor.h, строка 358 · function

```
FRigUnit_Locomotor::FRigUnit_Locomotor()
```

AST · строки 358–360

```
358 Инициализирует — : RootControl(NAME_None), CachedRootElement(FCachedRigElement())
360 Пустое тело функции.
```

<a id="sym-213762"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Private/DetailPoseModel.cpp, строка 23 · function

```
IMPLEMENT_MODULE(UE::DetailPoseModel::FDetailPoseModelModule,DetailPoseModel)
```

Границы Ctags · строки 23–42

```
34 Записывает в Mode значение ENeuralMorphMode::Global
39 Ветка препроцессора — #if WITH_EDITORONLY_DATA
40   Вызывает SetVizSettings(ObjectInitializer.CreateEditorOnlyDefaultSubobject<UDetailPoseModelVizSettings>(this, TEXT("DetailPoseModelVizSettings")))
```

<a id="sym-213763"></a>

## UDetailPoseModel::CreateModelInstance

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Private/DetailPoseModel.cpp, строка 44 · function

```
UMLDeformerModelInstance * UDetailPoseModel::CreateModelInstance(UMLDeformerComponent * Component)
```

AST · строки 44–47

```
46 Возвращает NewObject<UDetailPoseModelInstance>(Component)
```

<a id="sym-213764"></a>

## UDetailPoseModel::CreateInputInfo

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Private/DetailPoseModel.cpp, строка 49 · function

```
UMLDeformerInputInfo * UDetailPoseModel::CreateInputInfo()
```

AST · строки 49–52

```
51 Возвращает NewObject<UDetailPoseModelInputInfo>(this, NAME_None, RF_Transactional)
```

<a id="sym-213765"></a>

## UDetailPoseModel::GetDetailPosesAnimSequence

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Private/DetailPoseModel.cpp, строка 55 · function

```
UAnimSequence * UDetailPoseModel::GetDetailPosesAnimSequence() const
```

Возвращает результат DetailPosesAnimSequence.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает DetailPosesAnimSequence.LoadSynchronous()
```

<a id="sym-213766"></a>

## UDetailPoseModel::GetDetailPosesGeomCache

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Private/DetailPoseModel.cpp, строка 60 · function

```
UGeometryCache * UDetailPoseModel::GetDetailPosesGeomCache() const
```

Возвращает результат DetailPosesGeomCache.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает DetailPosesGeomCache.LoadSynchronous()
```

<a id="sym-213767"></a>

## UDetailPoseModel::Serialize

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Private/DetailPoseModel.cpp, строка 66 · function

```
void UDetailPoseModel::Serialize(FArchive & Archive)
```

AST · строки 66–93

```
70 Объявляет — TArray<FVector3f> DeltasBackup;
71 Если (Archive.IsSaving() && GetInputInfo() && !GetMorphTargetDeltas().IsEmpty())
73   Объявляет — const UDetailPoseModelInputInfo* DetailPoseModelInputInfo = Cast<UDetailPoseModelInputInfo>(GetInputInfo());
74   Вызывает check(DetailPoseModelInputInfo)
75   Объявляет — const int32 NumVertices = DetailPoseModelInputInfo->GetNumBaseMeshVertices();
76   Если (NumVertices > 0)
78     Объявляет — const int32 NumMorphTargets = DetailPoseModelInputInfo->GetNumGlobalMorphTargets() + 1;
79     Объявляет — const TConstArrayView<FVector3f> MorphDeltasWithoutDetailPoses(GetMorphTargetDeltas().GetData(), NumVertices * NumMorphTargets);
80     Объявляет — TArray<FVector3f> StrippedDeltas(MorphDeltasWithoutDetailPoses);
81     Записывает в DeltasBackup значение GetMorphTargetDeltas()
82     Вызывает SetMorphTargetDeltas(StrippedDeltas)
86 Вызывает Super::Serialize(Archive)
89 Если (!DeltasBackup.IsEmpty())
91   Вызывает SetMorphTargetDeltas(DeltasBackup)
```

<a id="sym-213768"></a>

## UDetailPoseModel::GetAssetRegistryTags

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Private/DetailPoseModel.cpp, строка 95 · function

```
void UDetailPoseModel::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 95–115

```
97 Вызывает Super::GetAssetRegistryTags(Context)
99 Ветка препроцессора — #if WITH_EDITORONLY_DATA
100   Объявляет — const FString DetailPosesAnimSequenceString = DetailPosesAnimSequence.ToSoftObjectPath().ToString();
101   Объявляет — const FString DetailPosesGeomCacheString = DetailPosesGeomCache.ToSoftObjectPath().ToString();
102   Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.DetailPoseModel.DetailPosesAnimSequence", DetailPosesAnimSequenceString, FAssetRegistryTag::TT_Alphabetical))
103   Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.DetailPoseModel.DetailPosesGeometryCache", DetailPosesGeomCacheString, FAssetRegistryTag::TT_Alphabetical))
106 Объявляет — const UDetailPoseModelInputInfo* DetailPoseModelInputInfo = Cast<UDetailPoseModelInputInfo>(GetInputInfo());
107 Если (DetailPoseModelInputInfo)
109   Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.DetailPoseModel.Trained.NumGlobalMorphTargets", FString::FromInt(DetailPoseModelInputInfo->GetNumGlobalMorphTargets()), FAssetRegistryTag::TT_Numerical))
112 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.DetailPoseModel.BlendSpeed", FString::Printf(TEXT("%f"), BlendSpeed), FAssetRegistryTag::TT_Numerical))
113 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.DetailPoseModel.RGBRange", FString::Printf(TEXT("%f"), RBFRange), FAssetRegistryTag::TT_Numerical))
114 Вызывает Context.AddTag(FAssetRegistryTag("MLDeformer.DetailPoseModel.UseRBFInterpolation", bUseRBF ? TEXT("True") : TEXT("False"), FAssetRegistryTag::TT_Alphabetical))
```

<a id="sym-213769"></a>

## UDetailPoseModelInputInfo::Reset

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Private/DetailPoseModelInputInfo.cpp, строка 5 · function

```
void UDetailPoseModelInputInfo::Reset()
```

AST · строки 5–10

```
7 Вызывает Super::Reset()
9 Записывает в NumGlobalMorphTargets значение 0
```

<a id="sym-213770"></a>

## __anon2010fcbd0111::CalculateDetailPoseDistance

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Private/DetailPoseModelInstance.cpp, строка 20 · function

```
float __anon2010fcbd0111::CalculateDetailPoseDistance(const TConstArrayView<float> ValuesA,const TConstArrayView<float> ValuesB)
```

AST · строки 20–37

```
22 Вызывает check(ValuesA.Num() == ValuesB.Num())
24 Ветка препроцессора — #if INTEL_ISPC
25   Возвращает ispc::CalcDistance(ValuesA.GetData(), ValuesB.GetData(), ValuesA.Num())
26   Ветка препроцессора — #else
27     Объявляет — float Distance = 0.0f;
28     Объявляет — const int32 NumValues = ValuesA.Num();
29     Цикл — for (int32 Index = 0; Index < NumValues; ++Index)
31       Объявляет — const float Diff = ValuesA[Index] - ValuesB[Index];
32       Обновляет Distance операцией += с Diff * Diff
35     Возвращает Distance
```

<a id="sym-213771"></a>

## __anon2010fcbd0111::CalculateDetailPoseDistances

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Private/DetailPoseModelInstance.cpp, строка 39 · function

```
void __anon2010fcbd0111::CalculateDetailPoseDistances(const UDetailPoseModel * DetailPoseModel,const TConstArrayView<float> CurrentPoseValues,TArray<float> & OutDetailPoseDistances)
```

AST · строки 39–47

```
41 Объявляет — const TArray<FDetailPoseModelDetailPose>& DetailPoses = DetailPoseModel->GetDetailPoses();
42 Цикл — for (int32 DetailPoseIndex = 0; DetailPoseIndex < DetailPoses.Num(); ++DetailPoseIndex)
44   Объявляет — const TConstArrayView<float> DetailPoseValues(DetailPoses[DetailPoseIndex].PoseValues);
45   Записывает в OutDetailPoseDistances[DetailPoseIndex] значение CalculateDetailPoseDistance(DetailPoseValues, CurrentPoseValues)
```

<a id="sym-213772"></a>

## __anon2010fcbd0111::UpdateWeight

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Private/DetailPoseModelInstance.cpp, строка 49 · function

```
void __anon2010fcbd0111::UpdateWeight(float & OutWeight,float & InOutPrevWeight,float TargetWeight,float BlendSpeed)
```

AST · строки 49–54

```
51 Объявляет — const float BlendedWeight = BlendSpeed * TargetWeight + (1.0f - BlendSpeed) * InOutPrevWeight;
52 Записывает в OutWeight значение BlendedWeight
53 Записывает в InOutPrevWeight значение BlendedWeight
```

<a id="sym-213773"></a>

## __anon2010fcbd0111::UpdateRBFWeights

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Private/DetailPoseModelInstance.cpp, строка 56 · function

```
void __anon2010fcbd0111::UpdateRBFWeights(TArrayView<float> OutMorphWeights,TArrayView<float> SquaredDistances,TArrayView<float> InOutPrevWeights,float Sigma,float DetailPoseWeight,float BlendSpeed)
```

AST · строки 56–90

```
60 Объявляет — const int32 NumDetailPoses = OutMorphWeights.Num();
61 Вызывает check(InOutPrevWeights.Num() == NumDetailPoses)
62 Вызывает check(SquaredDistances.Num() == NumDetailPoses)
63 Вызывает check(NumDetailPoses > 0)
65 Объявляет — const float MinD2 = *Algo::MinElement(SquaredDistances);
66 Объявляет — float SumWeights = 0.0f;
67 Объявляет — const float Sigma2 = FMath::Max(Sigma * Sigma, 1e-6f);
68 Цикл — for (int32 Index = 0; Index < NumDetailPoses; ++Index)
70   Объявляет — float Weight = (SquaredDistances[Index] - MinD2) / Sigma2;
71   Объявляет — constexpr float CutOff = 3.0f;
72   Если (Weight < CutOff)
74     Записывает в Weight значение FMath::Exp(-Weight)
75     Записывает в SquaredDistances[Index] значение Weight
76     Обновляет SumWeights операцией += с Weight
78   Иначе
80     Записывает в SquaredDistances[Index] значение 0.0f
84 Записывает в SumWeights значение FMath::Max(SumWeights, 1e-6f)
85 Цикл — for (int32 Index = 0; Index < NumDetailPoses; ++Index)
87   Объявляет — const float W = SquaredDistances[Index] / SumWeights * DetailPoseWeight;
88   Вызывает UpdateWeight(OutMorphWeights[Index], InOutPrevWeights[Index], W, BlendSpeed)
```

<a id="sym-213774"></a>

## __anon2010fcbd0111::UpdateWeights

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Private/DetailPoseModelInstance.cpp, строка 92 · function

```
void __anon2010fcbd0111::UpdateWeights(TArrayView<float> OutDetailPoseWeights,TConstArrayView<float> DistancePerDetailPose,TArrayView<float> InOutPrevDetailPoseWeights,float BlendSpeed,float ModelWeight)
```

AST · строки 92–103

```
95 Объявляет — const float* MinDistancePtr = Algo::MinElement(DistancePerDetailPose);
96 Объявляет — const int32 MinDistanceDetailPoseIndex = MinDistancePtr - DistancePerDetailPose.GetData();
98 Цикл — for (int32 DetailPoseIndex = 0; DetailPoseIndex < OutDetailPoseWeights.Num(); ++DetailPoseIndex)
100   Объявляет — const float TargetWeight = (MinDistanceDetailPoseIndex == DetailPoseIndex) ? ModelWeight : 0.0f;
101   Вызывает UpdateWeight(OutDetailPoseWeights[DetailPoseIndex], InOutPrevDetailPoseWeights[DetailPoseIndex], TargetWeight, BlendSpeed)
```

<a id="sym-213775"></a>

## __anon2010fcbd0111::UpdateDetailPoseWeights

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Private/DetailPoseModelInstance.cpp, строка 105 · function

```
void __anon2010fcbd0111::UpdateDetailPoseWeights(const UDetailPoseModel * DetailPoseModel,TArrayView<float> OutDetailPoseWeights,TArrayView<float> DistancePerDetailPose,TArrayView<float> InOutPrevDetailPoseWeights,float BlendSpeed,float ModelWeight)
```

AST · строки 105–123

```
107 Ветка препроцессора — #if WITH_EDITOR
108   Объявляет — const UDetailPoseModelVizSettings* CastVizSettings = Cast<UDetailPoseModelVizSettings>(DetailPoseModel->GetVizSettings());
109   Вызывает check(CastVizSettings)
110   Объявляет — const float DetailPoseWeight = CastVizSettings->GetDetailPoseWeight();
111   Ветка препроцессора — #else
112     Объявляет — const float DetailPoseWeight = 1.0f;
115 Если (DetailPoseModel->GetUseRBFBlending())
117   Вызывает UpdateRBFWeights(OutDetailPoseWeights, DistancePerDetailPose, InOutPrevDetailPoseWeights, DetailPoseModel->GetRBFRange(), ModelWeight * DetailPoseWeight, BlendSpeed)
119 Иначе
121   Вызывает UpdateWeights(OutDetailPoseWeights, DistancePerDetailPose, InOutPrevDetailPoseWeights, BlendSpeed, ModelWeight * DetailPoseWeight)
```

<a id="sym-213776"></a>

## UDetailPoseModelInstance::Init

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Private/DetailPoseModelInstance.cpp, строка 127 · function

```
void UDetailPoseModelInstance::Init(USkeletalMeshComponent * SkelMeshComponent)
```

AST · строки 127–139

```
129 Вызывает Super::Init(SkelMeshComponent)
131 Объявляет — UDetailPoseModel* DetailPoseModel = Cast<UDetailPoseModel>(Model);
132 Объявляет — const int32 NumDetailPoses = DetailPoseModel->GetDetailPoses().Num();
134 Вызывает DetailPoseDistances.Reset()
135 Вызывает DetailPoseDistances.SetNumZeroed(NumDetailPoses)
137 Вызывает DetailPosePrevWeights.Reset()
138 Вызывает DetailPosePrevWeights.SetNumZeroed(NumDetailPoses)
```

<a id="sym-213777"></a>

## UDetailPoseModelInstance::Execute

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Private/DetailPoseModelInstance.cpp, строка 141 · function

```
void UDetailPoseModelInstance::Execute(float ModelWeight)
```

AST с фрагментами · строки 141–203

```
143 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UDetailPoseModelInstance::Execute)
144 Вызывает CSV_SCOPED_TIMING_STAT(MLDeformer, DetailPoseModelInstanceExecute)
146 Если (!SkeletalMeshComponent)
148   Завершает вызов без значения
153 Объявляет — const int32 LOD = SkeletalMeshComponent->GetPredictedLODLevel();
154 Объявляет — FExternalMorphSetWeights* WeightData = FindWeightData(LOD);
155 Если (!WeightData)
157   Завершает вызов без значения
161 Объявляет — UDetailPoseModel* DetailPoseModel = Cast<UDetailPoseModel>(Model);
162 Объявляет — UDetailPoseModelInputInfo* InputInfo = Cast<UDetailPoseModelInputInfo>(DetailPoseModel->GetInputInfo());
163 Объявляет — const int32 NumGlobalMorphs = InputInfo->GetNumGlobalMorphTargets();
164 Объявляет — UNeuralMorphNetwork* Network = DetailPoseModel->GetNeuralMorphNetwork();
165 Объявляет — const int32 NumNetworkOutputs = Network ? Network->GetNumMainOutputs() : 0;
166 Если (!Network || Network->IsEmpty() || NumGlobalMorphs != NumNetworkOutputs || !NetworkInstance)
168   Вызывает WeightData->ZeroWeights()
169   Завершает вызов без значения
174 Вызывает Super::Execute(ModelWeight)
182 Объявляет — const int32 NumDetailPoses = WeightData->Weights.Num() - Network->GetNumMainOutputs() - 1;
183 Если (NumDetailPoses > 0)
187   Объявляет — const TConstArrayView<float> CurrentPoseValues = NetworkInstance->GetInputs();
188   Вызывает CalculateDetailPoseDistances(DetailPoseModel, CurrentPoseValues, DetailPoseDistances)
190   Ветка препроцессора — #if WITH_EDITOR
192     Объявляет — const float* MinDistancePtr = Algo::MinElement(DetailPoseDistances);
193     Записывает в BestDetailPoseIndex значение MinDistancePtr - DetailPoseDistances.GetData()
199   Объявляет — const float BlendSpeed = DetailPoseModel->GetBlendSpeed();
200   Объявляет — TArrayView<float> DetailPoseWeights(&WeightData->Weights[Network->GetNumMainOutputs() + 1], NumDetailPoses);
201   Вызывает UpdateDetailPoseWeights(DetailPoseModel, DetailPoseWeights, DetailPoseDistances, DetailPosePrevWeights, BlendSpeed, ModelWeight)
```

<a id="sym-213778"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModel.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDetailPoseModel,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Declare our log category.
```

<a id="sym-213779"></a>

## UDetailPoseModel::UDetailPoseModel

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModel.h, строка 36 · prototype

```
UDetailPoseModel::UDetailPoseModel(const FObjectInitializer & ObjectInitializer)
```

Вхождение вызова · строки 36–36

```
36 В теле другой функции вызывается UDetailPoseModel(const FObjectInitializer& ObjectInitializer). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-213780"></a>

## UDetailPoseModel::Serialize

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModel.h, строка 39 · prototype

```
void UDetailPoseModel::Serialize(FArchive & Archive)
```

[Разбор связанной реализации](symbols-0214.md#sym-213767)

Комментарий исходника

```
UObject overrides.
```

<a id="sym-213781"></a>

## UDetailPoseModel::GetAssetRegistryTags

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModel.h, строка 40 · prototype

```
void UDetailPoseModel::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213768)

<a id="sym-213782"></a>

## UDetailPoseModel::GetDisplayName

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModel.h, строка 44 · function

```
FString UDetailPoseModel::GetDisplayName() const
```

AST · строки 44–44

```
44 Возвращает "Detail Pose Model"
```

<a id="sym-213783"></a>

## UDetailPoseModel::CreateModelInstance

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModel.h, строка 45 · prototype

```
UMLDeformerModelInstance * UDetailPoseModel::CreateModelInstance(UMLDeformerComponent * Component)
```

[Разбор связанной реализации](symbols-0214.md#sym-213763)

<a id="sym-213784"></a>

## UDetailPoseModel::CreateInputInfo

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModel.h, строка 46 · prototype

```
UMLDeformerInputInfo * UDetailPoseModel::CreateInputInfo()
```

[Разбор связанной реализации](symbols-0214.md#sym-213764)

<a id="sym-213785"></a>

## UDetailPoseModel::SupportsGlobalModeOnly

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModel.h, строка 50 · function

```
bool UDetailPoseModel::SupportsGlobalModeOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–50

```
50 Возвращает true
```

<a id="sym-213786"></a>

## UDetailPoseModel::GetDetailPoses

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModel.h, строка 53 · function

```
const TArray<FDetailPoseModelDetailPose> & UDetailPoseModel::GetDetailPoses() const
```

Границы Ctags · строки 53–53

```
53 Возвращает DetailPoses
```

<a id="sym-213787"></a>

## UDetailPoseModel::GetDetailPoses

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModel.h, строка 54 · function

```
TArray<FDetailPoseModelDetailPose> & UDetailPoseModel::GetDetailPoses()
```

Границы Ctags · строки 54–54

```
54 Возвращает DetailPoses
```

<a id="sym-213788"></a>

## UDetailPoseModel::GetBlendSpeed

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModel.h, строка 55 · function

```
float UDetailPoseModel::GetBlendSpeed() const
```

AST · строки 55–55

```
55 Возвращает BlendSpeed
```

<a id="sym-213789"></a>

## UDetailPoseModel::GetUseRBFBlending

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModel.h, строка 56 · function

```
bool UDetailPoseModel::GetUseRBFBlending() const
```

AST · строки 56–56

```
56 Возвращает bUseRBF
```

<a id="sym-213790"></a>

## UDetailPoseModel::GetRBFRange

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModel.h, строка 57 · function

```
float UDetailPoseModel::GetRBFRange() const
```

AST · строки 57–57

```
57 Возвращает RBFRange
```

<a id="sym-213791"></a>

## UDetailPoseModel::SetUseRBFBlending

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModel.h, строка 59 · function

```
void UDetailPoseModel::SetUseRBFBlending(bool bUse)
```

Выполняет присваивание bUseRBF из bUse. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–59

```
59 Записывает в bUseRBF значение bUse
```

<a id="sym-213792"></a>

## UDetailPoseModel::SetBlendSpeed

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModel.h, строка 60 · function

```
void UDetailPoseModel::SetBlendSpeed(float Speed)
```

AST · строки 60–60

```
60 Вызывает check(Speed >= 0.0f && Speed <= 1.0f)
60 Записывает в BlendSpeed значение Speed
```

<a id="sym-213793"></a>

## UDetailPoseModel::SetRBFRange

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModel.h, строка 61 · function

```
void UDetailPoseModel::SetRBFRange(float Range)
```

AST · строки 61–61

```
61 Вызывает check(Range >= 0.0f)
61 Записывает в RBFRange значение Range
```

<a id="sym-213794"></a>

## UDetailPoseModel::GetDetailPosesAnimSequence

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModel.h, строка 64 · prototype

```
UAnimSequence * UDetailPoseModel::GetDetailPosesAnimSequence() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213765)

<a id="sym-213795"></a>

## UDetailPoseModel::GetDetailPosesGeomCache

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModel.h, строка 65 · prototype

```
UGeometryCache * UDetailPoseModel::GetDetailPosesGeomCache() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213766)

<a id="sym-213796"></a>

## UDetailPoseModel::GetDetailPosesAnimSequencePropertyName

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModel.h, строка 67 · function

```
FName UDetailPoseModel::GetDetailPosesAnimSequencePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDetailPoseModel, DetailPosesAnimSequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает GET_MEMBER_NAME_CHECKED(UDetailPoseModel, DetailPosesAnimSequence)
```

<a id="sym-213797"></a>

## UDetailPoseModel::GetDetailPosesGeomCachePropertyName

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModel.h, строка 68 · function

```
FName UDetailPoseModel::GetDetailPosesGeomCachePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDetailPoseModel, DetailPosesGeomCache. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает GET_MEMBER_NAME_CHECKED(UDetailPoseModel, DetailPosesGeomCache)
```

<a id="sym-213798"></a>

## UDetailPoseModel::GetBlendSpeedPropertyName

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModel.h, строка 69 · function

```
FName UDetailPoseModel::GetBlendSpeedPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDetailPoseModel, BlendSpeed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает GET_MEMBER_NAME_CHECKED(UDetailPoseModel, BlendSpeed)
```

<a id="sym-213799"></a>

## UDetailPoseModel::GetUseRBFBlendingPropertyName

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModel.h, строка 70 · function

```
FName UDetailPoseModel::GetUseRBFBlendingPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDetailPoseModel, bUseRBF. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает GET_MEMBER_NAME_CHECKED(UDetailPoseModel, bUseRBF)
```

<a id="sym-213800"></a>

## UDetailPoseModel::GetRBFRangePropertyName

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModel.h, строка 71 · function

```
FName UDetailPoseModel::GetRBFRangePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDetailPoseModel, RBFRange. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает GET_MEMBER_NAME_CHECKED(UDetailPoseModel, RBFRange)
```

<a id="sym-213801"></a>

## UDetailPoseModelInputInfo::Reset

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModelInputInfo.h, строка 27 · prototype

```
void UDetailPoseModelInputInfo::Reset()
```

[Разбор связанной реализации](symbols-0214.md#sym-213769)

Комментарий исходника

```
FMLDeformerInputInfo overrides.
```

<a id="sym-213802"></a>

## UDetailPoseModelInputInfo::GetNumGlobalMorphTargets

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModelInputInfo.h, строка 39 · function

```
int32 UDetailPoseModelInputInfo::GetNumGlobalMorphTargets() const
```

AST · строки 39–39

```
39 Возвращает NumGlobalMorphTargets
```

<a id="sym-213803"></a>

## UDetailPoseModelInputInfo::SetNumGlobalMorphTargets

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModelInputInfo.h, строка 42 · function

```
void UDetailPoseModelInputInfo::SetNumGlobalMorphTargets(int32 Num)
```

Выполняет присваивание NumGlobalMorphTargets из Num. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–42

```
42 Записывает в NumGlobalMorphTargets значение Num
```

<a id="sym-213804"></a>

## UDetailPoseModelInstance::Init

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModelInstance.h, строка 23 · prototype

```
void UDetailPoseModelInstance::Init(USkeletalMeshComponent * SkelMeshComponent)
```

[Разбор связанной реализации](symbols-0214.md#sym-213776)

Комментарий исходника

```
UMLDeformerModelInstance overrides.
```

<a id="sym-213805"></a>

## UDetailPoseModelInstance::Execute

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModelInstance.h, строка 24 · prototype

```
void UDetailPoseModelInstance::Execute(float ModelWeight)
```

[Разбор связанной реализации](symbols-0214.md#sym-213777)

<a id="sym-213806"></a>

## UDetailPoseModelInstance::GetBestDetailPoseIndex

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModelInstance.h, строка 32 · function

```
int32 UDetailPoseModelInstance::GetBestDetailPoseIndex() const
```

AST · строки 32–32

```
32 Возвращает BestDetailPoseIndex
```

<a id="sym-213807"></a>

## UDetailPoseModelVizSettings::GetDetailPoseWeight

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModelVizSettings.h, строка 20 · function

```
float UDetailPoseModelVizSettings::GetDetailPoseWeight() const
```

AST · строки 20–20

```
20 Возвращает DetailPoseWeight
```

<a id="sym-213808"></a>

## UDetailPoseModelVizSettings::SetDetailPoseWeight

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModelVizSettings.h, строка 21 · function

```
void UDetailPoseModelVizSettings::SetDetailPoseWeight(float Factor)
```

AST · строки 21–21

```
21 Записывает в DetailPoseWeight значение FMath::Clamp(Factor, 0.0f, 1.0f)
```

<a id="sym-213809"></a>

## UDetailPoseModelVizSettings::GetDrawDetailPose

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModelVizSettings.h, строка 23 · function

```
bool UDetailPoseModelVizSettings::GetDrawDetailPose() const
```

AST · строки 23–23

```
23 Возвращает bDrawDetailPose
```

<a id="sym-213810"></a>

## UDetailPoseModelVizSettings::SetDrawDetailPose

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModelVizSettings.h, строка 24 · function

```
void UDetailPoseModelVizSettings::SetDrawDetailPose(bool bDraw)
```

Выполняет присваивание bDrawDetailPose из bDraw. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–24

```
24 Записывает в bDrawDetailPose значение bDraw
```

<a id="sym-213811"></a>

## UDetailPoseModelVizSettings::GetDetailPoseWeightPropertyName

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModelVizSettings.h, строка 26 · function

```
FName UDetailPoseModelVizSettings::GetDetailPoseWeightPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDetailPoseModelVizSettings, DetailPoseWeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает GET_MEMBER_NAME_CHECKED(UDetailPoseModelVizSettings, DetailPoseWeight)
```

<a id="sym-213812"></a>

## UDetailPoseModelVizSettings::GetDrawDetailPosePropertyName

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModel/Public/DetailPoseModelVizSettings.h, строка 27 · function

```
FName UDetailPoseModelVizSettings::GetDrawDetailPosePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UDetailPoseModelVizSettings, bDrawDetailPose. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает GET_MEMBER_NAME_CHECKED(UDetailPoseModelVizSettings, bDrawDetailPose)
```

<a id="sym-213813"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::MakeInstance

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Private/DetailPoseEditorModel.cpp, строка 31 · function

```
FMLDeformerEditorModel * UE::DetailPoseModel::FDetailPoseEditorModel::MakeInstance()
```

AST · строки 31–34

```
33 Возвращает new FDetailPoseEditorModel()
```

<a id="sym-213814"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::GetTrainingInputAnim

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Private/DetailPoseEditorModel.cpp, строка 36 · function

```
FMLDeformerTrainingInputAnim * UE::DetailPoseModel::FDetailPoseEditorModel::GetTrainingInputAnim(int32 Index) const
```

AST · строки 36–54

```
38 Если (Index < GetNumTrainingInputAnims())
40   Возвращает FNeuralMorphEditorModel::GetTrainingInputAnim(Index)
42 Иначе
45   Вызывает check(Index == GetNumTrainingInputAnims())
46   Если (!DetailPosesAnim.IsValid())
48     Записывает в DetailPosesAnim значение MakeUnique<FMLDeformerGeomCacheTrainingInputAnim>()
50   Вызывает DetailPosesAnim->SetAnimSequence(GetDetailPoseModel()->GetDetailPosesAnimSequence())
51   Вызывает DetailPosesAnim->SetGeometryCache(GetDetailPoseModel()->GetDetailPosesGeomCache())
52   Возвращает DetailPosesAnim.Get()
```

<a id="sym-213815"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::UpdateTimelineTrainingAnimList

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Private/DetailPoseEditorModel.cpp, строка 56 · function

```
void UE::DetailPoseModel::FDetailPoseEditorModel::UpdateTimelineTrainingAnimList()
```

AST · строки 56–87

```
58 Объявляет — TArray<TSharedPtr<FMLDeformerTrainingInputAnimName>> NameList;
61 Объявляет — const int32 NumAnims = GetNumTrainingInputAnims();
62 Цикл — for (int32 AnimIndex = 0; AnimIndex < NumAnims; ++AnimIndex)
64   Объявляет — const FMLDeformerTrainingInputAnim* Anim = GetTrainingInputAnim(AnimIndex);
65   Если (Anim)
67     Если (Anim->IsValid())
69       Объявляет — TSharedPtr<FMLDeformerTrainingInputAnimName> AnimName = MakeShared<FMLDeformerTrainingInputAnimName>();
70       Записывает в AnimName->TrainingInputAnimIndex значение AnimIndex
71       Записывает в AnimName->Name значение FString::Printf(TEXT("[#%d] %s"), AnimIndex, *Anim->GetAnimSequence()->GetName())
72       Вызывает NameList.Emplace(AnimName)
77 Объявляет — const FMLDeformerTrainingInputAnim* Anim = GetTrainingInputAnim(NumAnims);
78 Если (Anim && Anim->IsValid())
80   Объявляет — TSharedPtr<FMLDeformerTrainingInputAnimName> AnimName = MakeShared<FMLDeformerTrainingInputAnimName>();
81   Записывает в AnimName->TrainingInputAnimIndex значение NumAnims
82   Записывает в AnimName->Name значение FString::Printf(TEXT("[Detail Poses] %s"), *Anim->GetAnimSequence()->GetName())
83   Вызывает NameList.Emplace(AnimName)
86 Вызывает SetTimelineAnimNames(NameList)
```

<a id="sym-213816"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::OnPropertyChanged

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Private/DetailPoseEditorModel.cpp, строка 89 · function

```
void UE::DetailPoseModel::FDetailPoseEditorModel::OnPropertyChanged(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 89–123

```
91 Вызывает FNeuralMorphEditorModel::OnPropertyChanged(PropertyChangedEvent)
93 Объявляет — const FProperty* Property = PropertyChangedEvent.Property;
94 Если (Property == nullptr)
96   Завершает вызов без значения
99 Если (Property->GetFName() == UMLDeformerGeomCacheModel::GetTrainingInputAnimsPropertyName() || PropertyChangedEvent.GetMemberPropertyName() == TEXT("TrainingInputAnims"))
101   Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayRemove || PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayClear)
103     Если (GetDetailPoseModel()->GetTrainingInputAnims().IsEmpty() && DetailPosesAnim.IsValid())
105       Вызывает SetActiveTrainingInputAnimIndex(0)
106       Вызывает TriggerInputAssetChanged()
110 Иначе
110   Если (Property->GetFName() == UDetailPoseModel::GetDetailPosesAnimSequencePropertyName() || Property->GetFName() == UDetailPoseModel::GetDetailPosesGeomCachePropertyName() || Property->GetFName() == UNeuralMorphModel::GetClampMorphTargetWeightsPropertyName())
112     Вызывает TriggerInputAssetChanged()
116     Вызывает DetailPosesDeltas.Empty()
117     Вызывает InitEngineMorphTargets(GetMorphModel()->GetMorphTargetDeltas())
119   Иначе
119     Если (Property->GetFName() == UDetailPoseModelVizSettings::GetDrawDetailPosePropertyName())
121       Вызывает UpdateActorVisibility()
```

<a id="sym-213817"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::OnPostTraining

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Private/DetailPoseEditorModel.cpp, строка 125 · function

```
void UE::DetailPoseModel::FDetailPoseEditorModel::OnPostTraining(ETrainingResult TrainingResult,bool bUsePartiallyTrainedWhenAborted)
```

AST · строки 125–136

```
130 Если (TrainingResult == ETrainingResult::Success || (TrainingResult == ETrainingResult::Aborted && bUsePartiallyTrainedWhenAborted))
132   Вызывает DetailPosesDeltas.Empty()
135 Вызывает FNeuralMorphEditorModel::OnPostTraining(TrainingResult, bUsePartiallyTrainedWhenAborted)
```

<a id="sym-213818"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::CalculateDetailPoseDeltas

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Private/DetailPoseEditorModel.cpp, строка 138 · function

```
void UE::DetailPoseModel::FDetailPoseEditorModel::CalculateDetailPoseDeltas(TArray<FVector3f> & OutDeltas,TArray<FDetailPoseModelDetailPose> & OutDetailPoses)
```

AST · строки 138–203

```
140 Вызывает OutDeltas.Empty()
141 Вызывает OutDetailPoses.Empty()
143 Объявляет — const UGeometryCache* DetailPosesGeomCache = GetDetailPoseModel()->GetDetailPosesGeomCache();
144 Объявляет — const UAnimSequence* DetailPosesAnimSequence= GetDetailPoseModel()->GetDetailPosesAnimSequence();
145 Если (!DetailPosesGeomCache || !DetailPosesAnimSequence)
147   Завершает вызов без значения
150 Объявляет — const int32 NumDetailPoses = DetailPosesGeomCache->GetEndFrame() - DetailPosesGeomCache->GetStartFrame() + 1;
151 Если (NumDetailPoses == 0)
153   Завершает вызов без значения
156 Объявляет — UDetailPoseModel* DetailPoseModel = GetDetailPoseModel();
157 Объявляет — UNeuralMorphNetwork* MorphNetwork = DetailPoseModel->GetNeuralMorphNetwork();
158 Если (!MorphNetwork)
160   Завершает вызов без значения
163 Объявляет — FScopedSlowTask Task(NumDetailPoses, LOCTEXT("CalculateDetailPoseDeltasProgress", "Calculating detail pose morph deltas"));
164 Вызывает Task.MakeDialog(false)
167 Объявляет — FMLDeformerGeomCacheSampler Sampler;
168 Вызывает Sampler.Init(this, GetNumTrainingInputAnims())
169 Вызывает Sampler.SetVertexDeltaSpace(EVertexDeltaSpace::PreSkinning)
170 Вызывает Sampler.SetSkinningMode(GetDetailPoseModel()->GetSkinningMode())
173 Объявляет — UDetailPoseModelInstance* ModelInstance = NewObject<UDetailPoseModelInstance>();
174 Вызывает ModelInstance->SetModel(Model)
175 Объявляет — USkeletalMeshComponent* SkelMeshComponent = NewObject<USkeletalMeshComponent>(ModelInstance);
176 Вызывает SkelMeshComponent->SetSkeletalMesh(Model->GetSkeletalMesh())
177 Вызывает ModelInstance->Init(SkelMeshComponent)
178 Вызывает ModelInstance->PostMLDeformerComponentInit()
181 Вызывает check(Sampler.GetNumFloatsPerCurve() == 1)
182 Вызывает check(Model->GetNumFloatsPerCurve() == 1)
183 Объявляет — const int64 NumDeformerAssetInputs = Model->GetInputInfo()->CalcNumNeuralNetInputs(Model->GetNumFloatsPerBone(), Model->GetNumFloatsPerCurve());
184 Объявляет — const int32 NumNeuralNetworkInputs = MorphNetwork->GetNumMainInputs();
185 Вызывает check(NumDeformerAssetInputs == NumNeuralNetworkInputs)
188 Объявляет — const int32 NumVerts = Model->GetNumBaseMeshVerts();
189 Вызывает OutDeltas.SetNumZeroed(NumVerts * NumDetailPoses)
190 Вызывает OutDetailPoses.Reset()
191 Вызывает OutDetailPoses.SetNum(NumDetailPoses)
192 Цикл — for (int32 DetailPoseIndex = 0; DetailPoseIndex < NumDetailPoses; ++DetailPoseIndex)
194   Вызывает Sampler.Sample(DetailPoseIndex)
196   Объявляет — TArrayView<FVector3f> DetailPoseDeltas(&OutDeltas[DetailPoseIndex * NumVerts], NumVerts);
197   Вызывает CalculateDetailPoseDeltas(DetailPoseIndex, Sampler, ModelInstance, DetailPoseDeltas, OutDetailPoses[DetailPoseIndex])
198   Вызывает Task.EnterProgressFrame()
201 Вызывает SkelMeshComponent->ConditionalBeginDestroy()
202 Вызывает ModelInstance->ConditionalBeginDestroy()
```

<a id="sym-213819"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::CalculateDetailPoseDeltas

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Private/DetailPoseEditorModel.cpp, строка 205 · function

```
void UE::DetailPoseModel::FDetailPoseEditorModel::CalculateDetailPoseDeltas(int32 DetailPoseIndex,FMLDeformerGeomCacheSampler & Sampler,UDetailPoseModelInstance * ModelInstance,TArrayView<FVector3f> OutDeltas,FDetailPoseModelDetailPose & OutDetailPose)
```

AST · строки 205–284

```
213 Объявляет — const TArray<float>& GroundTruthDeltas = Sampler.GetVertexDeltas();
216 Объявляет — UDetailPoseModel* DetailPoseModel = GetDetailPoseModel();
217 Объявляет — const TArray<float>& BoneInputFloats = Sampler.GetBoneRotations();
218 Объявляет — const TArray<float>& CurveInputFloats= Sampler.GetCurveValues();
219 Объявляет — const int32 NumBoneFloats = BoneInputFloats.Num();
221 Объявляет — UNeuralMorphNetworkInstance* NetworkInstance = ModelInstance->GetNetworkInstance();
222 Объявляет — TArrayView<float> NetworkInputBuffer = NetworkInstance->GetInputs();
223 Объявляет — UNeuralMorphNetwork* MorphNetwork = DetailPoseModel->GetNeuralMorphNetwork();
224 Вызывает check(NumBoneFloats + CurveInputFloats.Num() == MorphNetwork->GetNumMainInputs())
226 Объявляет — const TConstArrayView<float> Means = MorphNetwork->GetInputMeans();
227 Объявляет — const TConstArrayView<float> Stds = MorphNetwork->GetInputStds();
228 Цикл — for (int32 Index = 0; Index < NumBoneFloats; ++Index)
230   Записывает в NetworkInputBuffer[Index] значение (BoneInputFloats[Index] - Means[Index]) / Stds[Index]
234 Цикл — for (int32 Index = 0; Index < CurveInputFloats.Num(); ++Index)
236   Объявляет — const int32 CurveInputIndex = NumBoneFloats + Index;
237   Записывает в NetworkInputBuffer[CurveInputIndex] значение (CurveInputFloats[Index] - Means[CurveInputIndex]) / Stds[CurveInputIndex]
241 Записывает в OutDetailPose.PoseValues значение NetworkInputBuffer
244 Вызывает NetworkInstance->Run()
247 Объявляет — TArray<float> MorphWeights(NetworkInstance->GetOutputs());
248 Если (DetailPoseModel->IsMorphWeightClampingEnabled())
250   Вызывает DetailPoseModel->ClampMorphTargetWeights(MorphWeights)
254 Объявляет — const int32 NumVertices = Model->GetNumBaseMeshVerts();
255 Объявляет — const TConstArrayView<FVector3f> RawMorphDeltas(DetailPoseModel->GetMorphTargetDeltas().GetData(), NumVertices * (MorphWeights.Num() + 1));
256 Вызывает check(RawMorphDeltas.Num() % NumVertices == 0)
257 Вызывает check(Sampler.GetNumImportedVertices() == NumVertices)
258 Объявляет — TArray<FVector3f> PredictedDeltas;
259 Вызывает PredictedDeltas.SetNumZeroed(NumVertices)
260 Объявляет — const int32 NumMorphTargets = RawMorphDeltas.Num() / NumVertices;
261 Вызывает check(MorphWeights.Num() + 1 == NumMorphTargets)
263 Вызывает ParallelFor(TEXT("CalcPredictedDetailPoseDeltas"), NumVertices, 500, [&PredictedDeltas, NumMorphTargets, NumVertices, &RawMorphDeltas, &MorphWeights](int32 VertexIndex) { for (int32 MorphIndex = 0; MorphIndex < NumMorphTargets; ++MorphIndex) { const int32 MorphVertexOffset = MorphIndex * NumVertices; const float MorphWeight = MorphIndex > 0 ? MorphWeights[MorphIndex - 1] : 1.0f; // The first morph target contains the means that we should add, use a weight of 1 there. PredictedDeltas[VertexIndex] += RawMorphDeltas[MorphVertexOffset + VertexIndex] * MorphWeight; } })
274 Вызывает check(PredictedDeltas.Num() * 3 == Sampler.GetVertexDeltas().Num())
275 Вызывает check(PredictedDeltas.Num() == OutDeltas.Num())
276 Вызывает check(OutDeltas.Num() == NumVertices)
277 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
279   Объявляет — const int32 GroundTruthVertexOffset = VertexIndex * 3;
280   Объявляет — const FVector3f GroundTruthDelta(GroundTruthDeltas[GroundTruthVertexOffset], GroundTruthDeltas[GroundTruthVertexOffset+1], GroundTruthDeltas[GroundTruthVertexOffset+2]);
281   Объявляет — const FVector3f PredictedDelta = PredictedDeltas[VertexIndex];
282   Записывает в OutDeltas[VertexIndex] значение GroundTruthDelta - PredictedDelta
```

<a id="sym-213820"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::CalculateDetailPoseDeltas::__anon66b6a7760102

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Private/DetailPoseEditorModel.cpp, строка 264 · function

```
UE::DetailPoseModel::FDetailPoseEditorModel::CalculateDetailPoseDeltas::__anon66b6a7760102(int32 VertexIndex)
```

Лямбда AST · строки 264–271

```
263 Захват лямбды — [&PredictedDeltas, NumMorphTargets, NumVertices, &RawMorphDeltas, &MorphWeights]
265 Цикл — for (int32 MorphIndex = 0; MorphIndex < NumMorphTargets; ++MorphIndex)
267   Объявляет — const int32 MorphVertexOffset = MorphIndex * NumVertices;
268   Объявляет — const float MorphWeight = MorphIndex > 0 ? MorphWeights[MorphIndex - 1] : 1.0f;
269   Обновляет PredictedDeltas[VertexIndex] операцией += с RawMorphDeltas[MorphVertexOffset + VertexIndex] * MorphWeight
```

<a id="sym-213821"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::CreateDetailPoseActor

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Private/DetailPoseEditorModel.cpp, строка 286 · function

```
FDetailPoseModelEditorActor * UE::DetailPoseModel::FDetailPoseEditorModel::CreateDetailPoseActor(UWorld * World) const
```

AST · строки 286–319

```
288 Объявляет — const FLinearColor LabelColor = FDetailPoseModelEditorStyle::Get().GetColor("DetailPoseModel.EditorActor.LabelColor");
289 Объявляет — const FLinearColor WireframeColor = FDetailPoseModelEditorStyle::Get().GetColor("DetailPoseModel.EditorActor.WireframeColor");
290 Объявляет — const FName ActorName = FName("DetailPoseActor");
291 Объявляет — const FText LabelText = LOCTEXT("DetailPoseActorLabelText", "Detail Pose");
292 Объявляет — const int32 ActorID = ActorID_DetailPoseActor;
294 Объявляет — FActorSpawnParameters SpawnParams;
295 Записывает в SpawnParams.Name значение MakeUniqueObjectName(World, AActor::StaticClass(), ActorName)
296 Объявляет — AActor* Actor = World->SpawnActor<AActor>(SpawnParams);
297 Вызывает Actor->SetFlags(RF_Transient)
300 Объявляет — UGeometryCacheComponent* GeomCacheComponent = NewObject<UGeometryCacheComponent>(Actor);
301 Вызывает GeomCacheComponent->RegisterComponent()
302 Вызывает GeomCacheComponent->SetOverrideWireframeColor(true)
303 Вызывает GeomCacheComponent->SetWireframeOverrideColor(WireframeColor)
304 Вызывает GeomCacheComponent->MarkRenderStateDirty()
305 Вызывает GeomCacheComponent->SetVisibility(false)
306 Вызывает Actor->SetRootComponent(GeomCacheComponent)
309 Объявляет — UE::MLDeformer::FMLDeformerEditorActor::FConstructSettings Settings;
310 Записывает в Settings.Actor значение Actor
311 Записывает в Settings.TypeID значение ActorID
312 Записывает в Settings.LabelColor значение LabelColor
313 Записывает в Settings.LabelText значение LabelText
314 Записывает в Settings.bIsTrainingActor значение false
316 Объявляет — FDetailPoseModelEditorActor* NewActor = new FDetailPoseModelEditorActor(Settings);
317 Вызывает NewActor->SetGeometryCacheComponent(GeomCacheComponent)
318 Возвращает NewActor
```

<a id="sym-213822"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::GetTestMLDeformerComponent

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Private/DetailPoseEditorModel.cpp, строка 321 · function

```
UMLDeformerComponent * UE::DetailPoseModel::FDetailPoseEditorModel::GetTestMLDeformerComponent() const
```

Возвращает результат FindMLDeformerComponent с аргументами UE::MLDeformer::ActorID_Test_MLDeformed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–324

```
323 Возвращает FindMLDeformerComponent(UE::MLDeformer::ActorID_Test_MLDeformed)
```

<a id="sym-213823"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::UpdateDetailPoseActor

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Private/DetailPoseEditorModel.cpp, строка 326 · function

```
void UE::DetailPoseModel::FDetailPoseEditorModel::UpdateDetailPoseActor(FDetailPoseModelEditorActor & Actor) const
```

AST · строки 326–354

```
328 Объявляет — using namespace UE::MLDeformer;
330 Объявляет — const UDetailPoseModel* DetailPoseModel = GetDetailPoseModel();
331 Если (!DetailPoseModel)
333   Завершает вызов без значения
336 Объявляет — float MaxOffset = 0.0f;
337 Перебор — for (FMLDeformerEditorActor* EditorActor : EditorActors)
339   Если (EditorActor && EditorActor->GetTypeID() != ActorID_DetailPoseActor && EditorActor->IsVisible())
343     Записывает в MaxOffset значение FMath::Max(EditorActor->GetMeshOffsetFactor(), MaxOffset)
347 Вызывает Actor.SetMeshOffsetFactor(MaxOffset + 1.0f)
349 Объявляет — UGeometryCache* GeomCache = DetailPoseModel->GetDetailPosesGeomCache();
350 Вызывает Actor.SetGeometryCache(GeomCache)
352 Объявляет — const UMLDeformerComponent* MLDeformerComponent = GetTestMLDeformerComponent();
353 Вызывает Actor.SetTrackedComponent(MLDeformerComponent)
```

<a id="sym-213824"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::InitInputInfo

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Private/DetailPoseEditorModel.cpp, строка 356 · function

```
void UE::DetailPoseModel::FDetailPoseEditorModel::InitInputInfo(UMLDeformerInputInfo * InputInfo)
```

AST · строки 356–367

```
358 Вызывает FNeuralMorphEditorModel::InitInputInfo(InputInfo)
360 Объявляет — UDetailPoseModelInputInfo* CastInputInfo = Cast<UDetailPoseModelInputInfo>(InputInfo);
361 Если (!CastInputInfo)
363   Завершает вызов без значения
366 Вызывает CastInputInfo->SetNumGlobalMorphTargets(GetDetailPoseModel()->GetGlobalNumMorphs())
```

<a id="sym-213825"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::CreateActors

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Private/DetailPoseEditorModel.cpp, строка 369 · function

```
void UE::DetailPoseModel::FDetailPoseEditorModel::CreateActors(const TSharedRef<IPersonaPreviewScene> & InPersonaPreviewScene)
```

AST · строки 369–392

```
371 Вызывает FNeuralMorphEditorModel::CreateActors(InPersonaPreviewScene)
374 Объявляет — UWorld* const World = InPersonaPreviewScene->GetWorld();
375 Если (!World)
377   Завершает вызов без значения
380 Если (DetailPoseActor)
382   Вызывает EditorActors.Remove(DetailPoseActor)
383   Если (DetailPoseActor->GetActor())
385     Вызывает World->DestroyActor(DetailPoseActor->GetActor(), true)
388 Записывает в DetailPoseActor значение CreateDetailPoseActor(World)
389 Вызывает UpdateDetailPoseActor(*DetailPoseActor)
391 Вызывает EditorActors.Add(DetailPoseActor)
```

<a id="sym-213826"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::InitEngineMorphTargets

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Private/DetailPoseEditorModel.cpp, строка 394 · function

```
void UE::DetailPoseModel::FDetailPoseEditorModel::InitEngineMorphTargets(const TArray<FVector3f> & Deltas)
```

AST · строки 394–419

```
396 Объявляет — TArray<FVector3f> FinalDeltas = Deltas;
401 Если (IsTrained() && (DetailPosesDeltas.IsEmpty() || DetailPosesDeltas.Num() % Model->GetNumBaseMeshVerts() != 0))
403   Объявляет — TArray<FDetailPoseModelDetailPose>& DetailPoses = GetDetailPoseModel()->GetDetailPoses();
404   Вызывает CalculateDetailPoseDeltas(DetailPosesDeltas, DetailPoses)
408 Объявляет — const UNeuralMorphNetwork* MorphNetwork = GetDetailPoseModel()->GetNeuralMorphNetwork();
409 Если (MorphNetwork)
411   Объявляет — const int32 NumTrainedMorphTargets = MorphNetwork->GetNumOutputs() + 1;
412   Объявляет — const TConstArrayView<FVector3f> MainMorphs(Deltas.GetData(), NumTrainedMorphTargets * Model->GetInputInfo()->GetNumBaseMeshVertices());
413   Записывает в FinalDeltas значение MainMorphs
415 Обновляет FinalDeltas операцией += с DetailPosesDeltas
416 Вызывает GetMorphModel()->SetMorphTargetDeltas(FinalDeltas)
418 Вызывает FNeuralMorphEditorModel::InitEngineMorphTargets(FinalDeltas)
```

<a id="sym-213827"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::Tick

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Private/DetailPoseEditorModel.cpp, строка 421 · function

```
void UE::DetailPoseModel::FDetailPoseEditorModel::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 421–429

```
423 Вызывает FMLDeformerEditorModel::Tick(ViewportClient, DeltaTime)
424 Если (DetailPoseActor)
426   Вызывает UpdateDetailPoseActor(*DetailPoseActor)
427   Вызывает DetailPoseActor->Tick()
```

<a id="sym-213828"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::UpdateActorVisibility

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Private/DetailPoseEditorModel.cpp, строка 431 · function

```
void UE::DetailPoseModel::FDetailPoseEditorModel::UpdateActorVisibility()
```

AST · строки 431–446

```
433 Вызывает FNeuralMorphEditorModel::UpdateActorVisibility()
435 Если (!DetailPoseActor)
437   Завершает вызов без значения
440 Объявляет — const UDetailPoseModelVizSettings* VizSettings = Cast<UDetailPoseModelVizSettings>(Model->GetVizSettings());
441 Объявляет — const bool bShowTestData = (VizSettings->GetVisualizationMode() == EMLDeformerVizMode::TestData);
442 Объявляет — const bool bInDefaultMode = GetEditor()->IsDefaultModeActive();
443 Объявляет — const bool bIsVisible = bShowTestData && VizSettings->GetDrawDetailPose() && DetailPoseActor->HasVisualMesh() && bInDefaultMode;
445 Вызывает DetailPoseActor->SetVisibility(bIsVisible)
```

<a id="sym-213829"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::Train

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Private/DetailPoseEditorModel.cpp, строка 448 · function

```
ETrainingResult UE::DetailPoseModel::FDetailPoseEditorModel::Train()
```

AST · строки 448–451

```
450 Возвращает TrainModel<UDetailPoseTrainingModel>(this)
```

<a id="sym-213830"></a>

## UE::DetailPoseModel::FDetailPoseModelDetails::MakeInstance

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Private/DetailPoseModelDetails.cpp, строка 15 · function

```
TSharedRef<IDetailCustomization> UE::DetailPoseModel::FDetailPoseModelDetails::MakeInstance()
```

AST · строки 15–18

```
17 Возвращает MakeShareable(new FDetailPoseModelDetails())
```

<a id="sym-213831"></a>

## UE::DetailPoseModel::FDetailPoseModelDetails::CustomizeDetails

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Private/DetailPoseModelDetails.cpp, строка 20 · function

```
void UE::DetailPoseModel::FDetailPoseModelDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 20–83

```
22 Объявляет — using namespace UE::MLDeformer;
24 Записывает в DetailLayoutBuilder значение &DetailBuilder
27 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
28 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
29 Если (!UpdateMemberPointers(Objects))
31   Завершает вызов без значения
34 Вызывает CreateCategories()
36 Объявляет — UDetailPoseModel* DetailPoseModel = GetCastModel();
37 Вызывает check(DetailPoseModel)
40 Объявляет — const FText GeomCacheErrorText = GetGeomCacheErrorText(Model->GetSkeletalMesh(), DetailPoseModel->GetDetailPosesGeomCache());
41 Объявляет — FDetailWidgetRow& GeomCacheErrorRow = DetailPosesCategoryBuilder->AddCustomRow(FText::FromString("DetailPosesError")) .Visibility(!GeomCacheErrorText.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.0f, 4.0f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Error) .Message(GeomCacheErrorText) ] ];
55 Объявляет — const FText GeomCacheAnimErrorText = GetGeomCacheAnimSequenceErrorText(DetailPoseModel->GetDetailPosesGeomCache(), DetailPoseModel->GetDetailPosesAnimSequence());
56 Объявляет — FDetailWidgetRow& GeomCacheAnimErrorRow = DetailPosesCategoryBuilder->AddCustomRow(FText::FromString("DetailPosesAnimError")) .Visibility(!GeomCacheAnimErrorText.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.0f, 4.0f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Error) .Message(GeomCacheAnimErrorText) ] ];
70 Объявляет — const FText GeomCacheMappingErrorText = GetGeomCacheMeshMappingErrorText(DetailPoseModel->GetSkeletalMesh(), DetailPoseModel->GetDetailPosesGeomCache());
71 Объявляет — FDetailWidgetRow& GeomCacheMappingErrorRow = DetailPosesCategoryBuilder->AddCustomRow(FText::FromString("DetailPosesMappingError")) .Visibility(!GeomCacheMappingErrorText.IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed) .WholeRowContent() [ SNew(SBox) .Padding(FMargin(0.0f, 4.0f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Error) .Message(GeomCacheMappingErrorText) ] ];
```

<a id="sym-213832"></a>

## UE::DetailPoseModel::FDetailPoseModelDetails::CreateCategories

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Private/DetailPoseModelDetails.cpp, строка 85 · function

```
void UE::DetailPoseModel::FDetailPoseModelDetails::CreateCategories()
```

AST · строки 85–89

```
87 Вызывает FNeuralMorphModelDetails::CreateCategories()
88 Записывает в DetailPosesCategoryBuilder значение &DetailLayoutBuilder->EditCategory("Detail Poses", FText::GetEmpty(), ECategoryPriority::Default)
```

<a id="sym-213833"></a>

## UE::DetailPoseModel::FDetailPoseModelDetails::GetCastModel

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Private/DetailPoseModelDetails.cpp, строка 91 · function

```
UDetailPoseModel * UE::DetailPoseModel::FDetailPoseModelDetails::GetCastModel() const
```

AST · строки 91–94

```
93 Возвращает Cast<UDetailPoseModel>(Model)
```

<a id="sym-213834"></a>

## UE::DetailPoseModel::FDetailPoseModelEditorActor::FDetailPoseModelEditorActor

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Private/DetailPoseModelEditorActor.cpp, строка 11 · function

```
UE::DetailPoseModel::FDetailPoseModelEditorActor::FDetailPoseModelEditorActor(const FConstructSettings & Settings)
```

AST · строки 11–14

```
12 Инициализирует — : FMLDeformerGeomCacheActor(Settings)
13 Пустое тело функции.
```

<a id="sym-213835"></a>

## UE::DetailPoseModel::FDetailPoseModelEditorActor::~FDetailPoseModelEditorActor

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Private/DetailPoseModelEditorActor.cpp, строка 16 · prototype

```
UE::DetailPoseModel::FDetailPoseModelEditorActor::~FDetailPoseModelEditorActor()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-213836"></a>

## UE::DetailPoseModel::FDetailPoseModelEditorActor::SetGeometryCache

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Private/DetailPoseModelEditorActor.cpp, строка 18 · function

```
void UE::DetailPoseModel::FDetailPoseModelEditorActor::SetGeometryCache(UGeometryCache * InGeometryCache) const
```

AST · строки 18–24

```
20 Если (GeomCacheComponent && GeomCacheComponent->GetGeometryCache() != InGeometryCache)
22   Вызывает GeomCacheComponent->SetGeometryCache(InGeometryCache)
```

<a id="sym-213837"></a>

## UE::DetailPoseModel::FDetailPoseModelEditorActor::SetTrackedComponent

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Private/DetailPoseModelEditorActor.cpp, строка 26 · function

```
void UE::DetailPoseModel::FDetailPoseModelEditorActor::SetTrackedComponent(const UMLDeformerComponent * InComponent)
```

Выполняет присваивание TrackedComponent из InComponent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–29

```
28 Записывает в TrackedComponent значение InComponent
```

<a id="sym-213838"></a>

## UE::DetailPoseModel::FDetailPoseModelEditorActor::Tick

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Private/DetailPoseModelEditorActor.cpp, строка 31 · function

```
void UE::DetailPoseModel::FDetailPoseModelEditorActor::Tick() const
```

AST · строки 31–54

```
33 Если (!GeomCacheComponent || !GeomCacheComponent->GetGeometryCache() || !TrackedComponent.IsValid())
35   Завершает вызов без значения
38 Объявляет — const UDetailPoseModelInstance* ModelInstance = Cast<UDetailPoseModelInstance>(TrackedComponent->GetModelInstance());
39 Если (ModelInstance)
41   Объявляет — const UGeometryCache* GeomCache = GeomCacheComponent->GetGeometryCache();
42   Объявляет — const int32 FrameIndex = ModelInstance->GetBestDetailPoseIndex();
43   Если (FrameIndex >= 0 && FrameIndex <= (GeomCache->GetEndFrame() - GeomCache->GetStartFrame() + 1))
45     Вызывает GeomCacheComponent->SetManualTick(true)
46     Объявляет — const float NewTimeValue = GeomCacheComponent->GetTimeAtFrame(FrameIndex);
47     Объявляет — const float CurrentTime = GeomCacheComponent->GetAnimationTime();
48     Если (FMath::Abs(NewTimeValue - CurrentTime) > 0.00001f)
50       Вызывает GeomCacheComponent->TickAtThisTime(NewTimeValue, false, false, false)
```

<a id="sym-213839"></a>

## UE::DetailPoseModel::FDetailPoseModelEditorModule::StartupModule

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Private/DetailPoseModelEditorModule.cpp, строка 20 · prototype

```
void UE::DetailPoseModel::FDetailPoseModelEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0214.md#sym-213841)

Комментарий исходника

```
IModuleInterface overrides.
```

<a id="sym-213840"></a>

## UE::DetailPoseModel::FDetailPoseModelEditorModule::ShutdownModule

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Private/DetailPoseModelEditorModule.cpp, строка 21 · prototype

```
void UE::DetailPoseModel::FDetailPoseModelEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0214.md#sym-213842)

<a id="sym-213841"></a>

## UE::DetailPoseModel::FDetailPoseModelEditorModule::StartupModule

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Private/DetailPoseModelEditorModule.cpp, строка 31 · function

```
void UE::DetailPoseModel::FDetailPoseModelEditorModule::StartupModule()
```

AST · строки 31–42

```
34 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
35 Вызывает PropertyModule.RegisterCustomClassLayout("DetailPoseModel", FOnGetDetailCustomizationInstance::CreateStatic(&FDetailPoseModelDetails::MakeInstance))
36 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
39 Объявляет — FMLDeformerEditorModule& EditorModule = FModuleManager::LoadModuleChecked<FMLDeformerEditorModule>("MLDeformerFrameworkEditor");
40 Объявляет — FMLDeformerEditorModelRegistry& ModelRegistry = EditorModule.GetModelRegistry();
41 Вызывает ModelRegistry.RegisterEditorModel(UDetailPoseModel::StaticClass(), FOnGetEditorModelInstance::CreateStatic(&FDetailPoseEditorModel::MakeInstance), /*ModelPriority*/10)
```

<a id="sym-213842"></a>

## UE::DetailPoseModel::FDetailPoseModelEditorModule::ShutdownModule

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Private/DetailPoseModelEditorModule.cpp, строка 44 · function

```
void UE::DetailPoseModel::FDetailPoseModelEditorModule::ShutdownModule()
```

AST · строки 44–61

```
47 Если (FModuleManager::Get().IsModuleLoaded(TEXT("MLDeformerFrameworkEditor")))
49   Объявляет — FMLDeformerEditorModule& EditorModule = FModuleManager::GetModuleChecked<FMLDeformerEditorModule>("MLDeformerFrameworkEditor");
50   Объявляет — FMLDeformerEditorModelRegistry& ModelRegistry = EditorModule.GetModelRegistry();
51   Вызывает ModelRegistry.UnregisterEditorModel(UDetailPoseModel::StaticClass())
55 Если (FModuleManager::Get().IsModuleLoaded(TEXT("PropertyEditor")))
57   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
58   Вызывает PropertyModule.UnregisterCustomClassLayout(TEXT("DetailPoseModel"))
59   Вызывает PropertyModule.NotifyCustomizationModuleChanged()
```

<a id="sym-213843"></a>

## UE::DetailPoseModel::FDetailPoseModelEditorStyle::FDetailPoseModelEditorStyle

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Private/DetailPoseModelEditorStyle.cpp, строка 11 · function

```
UE::DetailPoseModel::FDetailPoseModelEditorStyle::FDetailPoseModelEditorStyle()
```

AST · строки 11–22

```
12 Инициализирует — : FSlateStyleSet("DetailPoseModelEditorStyle")
14 Объявляет — const FString ResourceDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("DetailPoseModel"))->GetBaseDir(), TEXT("Resources"));
15 Вызывает SetContentRoot(ResourceDir)
18 Вызывает Set("DetailPoseModel.EditorActor.WireframeColor", FLinearColor(0.0f, 1.0f, 1.0f))
19 Вызывает Set("DetailPoseModel.EditorActor.LabelColor", FLinearColor(0.0f, 1.0f, 1.0f))
21 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-213844"></a>

## UE::DetailPoseModel::FDetailPoseModelEditorStyle::~FDetailPoseModelEditorStyle

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Private/DetailPoseModelEditorStyle.cpp, строка 24 · function

```
UE::DetailPoseModel::FDetailPoseModelEditorStyle::~FDetailPoseModelEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-213845"></a>

## UE::DetailPoseModel::FDetailPoseModelEditorStyle::Get

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Private/DetailPoseModelEditorStyle.cpp, строка 29 · function

```
FDetailPoseModelEditorStyle & UE::DetailPoseModel::FDetailPoseModelEditorStyle::Get()
```

Границы Ctags · строки 29–33

```
31 Объявляет — static FDetailPoseModelEditorStyle Inst;
32 Возвращает Inst
```

<a id="sym-213846"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::MakeInstance

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Public/DetailPoseEditorModel.h, строка 27 · prototype

```
FMLDeformerEditorModel * UE::DetailPoseModel::FDetailPoseEditorModel::MakeInstance()
```

[Разбор связанной реализации](symbols-0214.md#sym-213813)

Комментарий исходника

```
We need to implement this static MakeInstance method.
```

<a id="sym-213847"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::GetReferencerName

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Public/DetailPoseEditorModel.h, строка 30 · function

```
FString UE::DetailPoseModel::FDetailPoseEditorModel::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FDetailPoseEditorModel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает TEXT("FDetailPoseEditorModel")
```

<a id="sym-213848"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::GetTrainingInputAnim

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Public/DetailPoseEditorModel.h, строка 34 · prototype

```
FMLDeformerTrainingInputAnim * UE::DetailPoseModel::FDetailPoseEditorModel::GetTrainingInputAnim(int32 Index) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213814)

Комментарий исходника

```
FMLDeformerEditorModel overrides.
```

<a id="sym-213849"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::UpdateTimelineTrainingAnimList

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Public/DetailPoseEditorModel.h, строка 35 · prototype

```
void UE::DetailPoseModel::FDetailPoseEditorModel::UpdateTimelineTrainingAnimList()
```

[Разбор связанной реализации](symbols-0214.md#sym-213815)

<a id="sym-213850"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::OnPropertyChanged

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Public/DetailPoseEditorModel.h, строка 36 · prototype

```
void UE::DetailPoseModel::FDetailPoseEditorModel::OnPropertyChanged(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0214.md#sym-213816)

<a id="sym-213851"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::OnPostTraining

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Public/DetailPoseEditorModel.h, строка 37 · prototype

```
void UE::DetailPoseModel::FDetailPoseEditorModel::OnPostTraining(ETrainingResult TrainingResult,bool bUsePartiallyTrainedWhenAborted)
```

[Разбор связанной реализации](symbols-0214.md#sym-213817)

<a id="sym-213852"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::InitInputInfo

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Public/DetailPoseEditorModel.h, строка 38 · prototype

```
void UE::DetailPoseModel::FDetailPoseEditorModel::InitInputInfo(UMLDeformerInputInfo * InputInfo)
```

[Разбор связанной реализации](symbols-0214.md#sym-213824)

<a id="sym-213853"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::CreateActors

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Public/DetailPoseEditorModel.h, строка 39 · prototype

```
void UE::DetailPoseModel::FDetailPoseEditorModel::CreateActors(const TSharedRef<IPersonaPreviewScene> & InPersonaPreviewScene)
```

[Разбор связанной реализации](symbols-0214.md#sym-213825)

<a id="sym-213854"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::Tick

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Public/DetailPoseEditorModel.h, строка 40 · prototype

```
void UE::DetailPoseModel::FDetailPoseEditorModel::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-0214.md#sym-213827)

<a id="sym-213855"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::UpdateActorVisibility

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Public/DetailPoseEditorModel.h, строка 41 · prototype

```
void UE::DetailPoseModel::FDetailPoseEditorModel::UpdateActorVisibility()
```

[Разбор связанной реализации](symbols-0214.md#sym-213828)

<a id="sym-213856"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::Train

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Public/DetailPoseEditorModel.h, строка 42 · prototype

```
ETrainingResult UE::DetailPoseModel::FDetailPoseEditorModel::Train()
```

[Разбор связанной реализации](symbols-0214.md#sym-213829)

<a id="sym-213857"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::InitEngineMorphTargets

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Public/DetailPoseEditorModel.h, строка 46 · prototype

```
void UE::DetailPoseModel::FDetailPoseEditorModel::InitEngineMorphTargets(const TArray<FVector3f> & Deltas)
```

[Разбор связанной реализации](symbols-0214.md#sym-213826)

Комментарий исходника

```
FMLDeformerMorphModelEditorModel overrides.
```

<a id="sym-213858"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::GetDetailPoseModel

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Public/DetailPoseEditorModel.h, строка 50 · function

```
UDetailPoseModel * UE::DetailPoseModel::FDetailPoseEditorModel::GetDetailPoseModel() const
```

AST · строки 50–50

```
50 Возвращает Cast<UDetailPoseModel>(Model)
```

<a id="sym-213859"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::CalculateDetailPoseDeltas

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Public/DetailPoseEditorModel.h, строка 53 · prototype

```
void UE::DetailPoseModel::FDetailPoseEditorModel::CalculateDetailPoseDeltas(TArray<FVector3f> & OutDeltas,TArray<FDetailPoseModelDetailPose> & OutDetailPoses)
```

[Разбор связанной реализации](symbols-0214.md#sym-213818)

<a id="sym-213860"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::CalculateDetailPoseDeltas

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Public/DetailPoseEditorModel.h, строка 54 · prototype

```
void UE::DetailPoseModel::FDetailPoseEditorModel::CalculateDetailPoseDeltas(int32 DetailPoseIndex,FMLDeformerGeomCacheSampler & Sampler,UDetailPoseModelInstance * ModelInstance,TArrayView<FVector3f> OutDeltas,FDetailPoseModelDetailPose & OutDetailPose)
```

[Разбор связанной реализации](symbols-0214.md#sym-213819)

<a id="sym-213861"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::CreateDetailPoseActor

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Public/DetailPoseEditorModel.h, строка 56 · prototype

```
FDetailPoseModelEditorActor * UE::DetailPoseModel::FDetailPoseEditorModel::CreateDetailPoseActor(UWorld * World) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213821)

<a id="sym-213862"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::UpdateDetailPoseActor

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Public/DetailPoseEditorModel.h, строка 57 · prototype

```
void UE::DetailPoseModel::FDetailPoseEditorModel::UpdateDetailPoseActor(FDetailPoseModelEditorActor & Actor) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213823)

<a id="sym-213863"></a>

## UE::DetailPoseModel::FDetailPoseEditorModel::GetTestMLDeformerComponent

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Public/DetailPoseEditorModel.h, строка 59 · prototype

```
UMLDeformerComponent * UE::DetailPoseModel::FDetailPoseEditorModel::GetTestMLDeformerComponent() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213822)

<a id="sym-213864"></a>

## UE::DetailPoseModel::FDetailPoseModelDetails::MakeInstance

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Public/DetailPoseModelDetails.h, строка 27 · prototype

```
TSharedRef<IDetailCustomization> UE::DetailPoseModel::FDetailPoseModelDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0214.md#sym-213830)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it.
```

<a id="sym-213865"></a>

## UE::DetailPoseModel::FDetailPoseModelDetails::CustomizeDetails

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Public/DetailPoseModelDetails.h, строка 30 · prototype

```
void UE::DetailPoseModel::FDetailPoseModelDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0214.md#sym-213831)

Комментарий исходника

```
ILayoutDetails overrides.
```

<a id="sym-213866"></a>

## UE::DetailPoseModel::FDetailPoseModelDetails::CreateCategories

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Public/DetailPoseModelDetails.h, строка 31 · prototype

```
void UE::DetailPoseModel::FDetailPoseModelDetails::CreateCategories()
```

[Разбор связанной реализации](symbols-0214.md#sym-213832)

<a id="sym-213867"></a>

## UE::DetailPoseModel::FDetailPoseModelDetails::GetCastModel

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Public/DetailPoseModelDetails.h, строка 40 · prototype

```
UDetailPoseModel * UE::DetailPoseModel::FDetailPoseModelDetails::GetCastModel() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213833)

Комментарий исходника

```
Get a cast version of the UMLDeformerModel that we are showing details for.
This casts the model to the UDetailPoseModel class.
@result A pointer to the UDetailPoseModel that we are currently customizing, or nullptr when something is wrong.
```

<a id="sym-213868"></a>

## UE::DetailPoseModel::FDetailPoseModelEditorActor::FDetailPoseModelEditorActor

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Public/DetailPoseModelEditorActor.h, строка 27 · prototype

```
UE::DetailPoseModel::FDetailPoseModelEditorActor::FDetailPoseModelEditorActor(const FConstructSettings & Settings)
```

[Разбор связанной реализации](symbols-0214.md#sym-213834)

<a id="sym-213869"></a>

## UE::DetailPoseModel::FDetailPoseModelEditorActor::~FDetailPoseModelEditorActor

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Public/DetailPoseModelEditorActor.h, строка 28 · prototype

```
UE::DetailPoseModel::FDetailPoseModelEditorActor::~FDetailPoseModelEditorActor()
```

[Разбор связанной реализации](symbols-0214.md#sym-213835)

<a id="sym-213870"></a>

## UE::DetailPoseModel::FDetailPoseModelEditorActor::SetGeometryCache

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Public/DetailPoseModelEditorActor.h, строка 35 · prototype

```
void UE::DetailPoseModel::FDetailPoseModelEditorActor::SetGeometryCache(UGeometryCache * InGeometryCache) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213836)

Комментарий исходника

```
Set the geometry cache asset to use to render in the editor viewport.
This should be the detail pose geometry cache.
@param InGeometryCache The geometry cache to use to render the detail poses.
```

<a id="sym-213871"></a>

## UE::DetailPoseModel::FDetailPoseModelEditorActor::SetTrackedComponent

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Public/DetailPoseModelEditorActor.h, строка 43 · prototype

```
void UE::DetailPoseModel::FDetailPoseModelEditorActor::SetTrackedComponent(const UMLDeformerComponent * InComponent)
```

[Разбор связанной реализации](symbols-0214.md#sym-213837)

Комментарий исходника

```
Specify which ML Deformer component to extract the current closest detail pose from.
The Tick method will use this and update the geometry cache components current time value based on this.
@param InComponent The ML Deformer Component to grab the current frame index from inside the detail pose geometry cache.
@see Tick.
```

<a id="sym-213872"></a>

## UE::DetailPoseModel::FDetailPoseModelEditorActor::Tick

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Public/DetailPoseModelEditorActor.h, строка 52 · prototype

```
void UE::DetailPoseModel::FDetailPoseModelEditorActor::Tick() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213838)

Комментарий исходника

```
Tick the editor actor, which will basically tick the geometry cache component and set it to the
frame that is the current closest detail pose as reported by the tracked ML Deformer component.
The ML Deformer component (or well the UDetailPoseModelInstance inside it) stores the current closest detail pose.
We grab the frame number of that pose (the frame number inside the Geometry Cache), and then set the internal
geometry cache component's time to this frame number to display this pose.
```

<a id="sym-213873"></a>

## UE::DetailPoseModel::FDetailPoseModelEditorStyle::FDetailPoseModelEditorStyle

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Public/DetailPoseModelEditorStyle.h, строка 17 · prototype

```
UE::DetailPoseModel::FDetailPoseModelEditorStyle::FDetailPoseModelEditorStyle()
```

[Разбор связанной реализации](symbols-0214.md#sym-213843)

<a id="sym-213874"></a>

## UE::DetailPoseModel::FDetailPoseModelEditorStyle::~FDetailPoseModelEditorStyle

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Public/DetailPoseModelEditorStyle.h, строка 18 · prototype

```
UE::DetailPoseModel::FDetailPoseModelEditorStyle::~FDetailPoseModelEditorStyle()
```

[Разбор связанной реализации](symbols-0214.md#sym-213844)

<a id="sym-213875"></a>

## UE::DetailPoseModel::FDetailPoseModelEditorStyle::Get

Plugins/Experimental/Animation/MLDeformer/DetailPoseModel/Source/DetailPoseModelEditor/Public/DetailPoseModelEditorStyle.h, строка 20 · prototype

```
FDetailPoseModelEditorStyle & UE::DetailPoseModel::FDetailPoseModelEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0214.md#sym-213845)

<a id="sym-213876"></a>

## UCharacterTrajectoryComponent::UCharacterTrajectoryComponent

Plugins/Experimental/Animation/MotionTrajectory/Source/MotionTrajectory/Private/CharacterTrajectoryComponent.cpp, строка 17 · function

```
UCharacterTrajectoryComponent::UCharacterTrajectoryComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–24

```
18 Инициализирует — : Super(ObjectInitializer)
20 Записывает в PrimaryComponentTick.bCanEverTick значение false
21 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение false
23 Записывает в bWantsInitializeComponent значение true
```

<a id="sym-213877"></a>

## UCharacterTrajectoryComponent::InitializeComponent

Plugins/Experimental/Animation/MotionTrajectory/Source/MotionTrajectory/Private/CharacterTrajectoryComponent.cpp, строка 26 · function

```
void UCharacterTrajectoryComponent::InitializeComponent()
```

AST · строки 26–38

```
28 Вызывает Super::InitializeComponent()
30 Если (ACharacter* Character = Cast<ACharacter>(GetOwner()))
32   Вызывает Character->OnCharacterMovementUpdated.AddDynamic(this, &UCharacterTrajectoryComponent::OnMovementUpdated)
34 Иначе
36   Вызывает UE_LOGF(LogMotionTrajectory, Error, "UCharacterTrajectoryComponent requires its owner to be ACharacter")
```

<a id="sym-213878"></a>

## UCharacterTrajectoryComponent::UninitializeComponent

Plugins/Experimental/Animation/MotionTrajectory/Source/MotionTrajectory/Private/CharacterTrajectoryComponent.cpp, строка 40 · function

```
void UCharacterTrajectoryComponent::UninitializeComponent()
```

AST · строки 40–52

```
42 Если (ACharacter* Character = Cast<ACharacter>(GetOwner()))
44   Вызывает Character->OnCharacterMovementUpdated.RemoveDynamic(this, &UCharacterTrajectoryComponent::OnMovementUpdated)
46 Иначе
48   Вызывает UE_LOGF(LogMotionTrajectory, Error, "UCharacterTrajectoryComponent requires its owner to be ACharacter")
51 Вызывает Super::UninitializeComponent()
```

<a id="sym-213879"></a>

## UCharacterTrajectoryComponent::BeginPlay

Plugins/Experimental/Animation/MotionTrajectory/Source/MotionTrajectory/Private/CharacterTrajectoryComponent.cpp, строка 54 · function

```
void UCharacterTrajectoryComponent::BeginPlay()
```

AST · строки 54–79

```
56 Вызывает Super::BeginPlay()
58 Вызывает SamplingData.Init()
59 Вызывает TranslationHistory.Init(FVector::ZeroVector, SamplingData.NumHistorySamples)
61 Если (const ACharacter* Character = Cast<ACharacter>(GetOwner()))
63   Если (const USkeletalMeshComponent* MeshComp = Character->GetMesh())
65     Объявляет — const FVector Position = MeshComp->GetComponentLocation();
66     Объявляет — const FQuat Facing = MeshComp->GetComponentRotation().Quaternion();
68     Вызывает FMotionTrajectoryLibrary::InitTrajectorySamples(Trajectory, SamplingData, Position, Facing)
70   Иначе
72     Вызывает ensure(false)
75 Иначе
77   Вызывает UE_LOGF(LogMotionTrajectory, Error, "UCharacterTrajectoryComponent requires its owner to be ACharacter")
```

<a id="sym-213880"></a>

## UCharacterTrajectoryComponent::OnMovementUpdated

Plugins/Experimental/Animation/MotionTrajectory/Source/MotionTrajectory/Private/CharacterTrajectoryComponent.cpp, строка 81 · function

```
void UCharacterTrajectoryComponent::OnMovementUpdated(float DeltaSeconds,FVector OldLocation,FVector OldVelocity)
```

AST · строки 81–111

```
83 Если (LastUpdateFrameNumber != 0 && LastUpdateFrameNumber == GFrameNumber)
85   Завершает вызов без значения
88 Если (DeltaSeconds <= 0.f)
90   Завершает вызов без значения
93 Объявляет — ACharacter* Character = Cast<ACharacter>(GetOwner());
94 Если (!ensure(Character))
96   Завершает вызов без значения
99 Вызывает CharacterTrajectoryData.UpdateDataFromCharacter(DeltaSeconds, Character)
100 Вызывает FMotionTrajectoryLibrary::UpdateHistory_TransformHistory(Trajectory, TranslationHistory, CharacterTrajectoryData, SamplingData, DeltaSeconds)
101 Вызывает FMotionTrajectoryLibrary::UpdatePrediction_SimulateCharacterMovement(Trajectory, CharacterTrajectoryData, SamplingData)
103 Записывает в LastUpdateFrameNumber значение GFrameNumber
105 Ветка препроцессора — #if ENABLE_ANIM_DEBUG
106   Если (CVarCharacterTrajectoryDebug.GetValueOnAnyThread())
108     Вызывает UTransformTrajectoryBlueprintLibrary::DebugDrawTrajectory(Trajectory, GetWorld())
```

<a id="sym-213881"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/Animation/MotionTrajectory/Source/MotionTrajectory/Private/MotionTrajectory.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogMotionTrajectory)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-213882"></a>

## FMotionTrajectoryModule::StartupModule

Plugins/Experimental/Animation/MotionTrajectory/Source/MotionTrajectory/Private/MotionTrajectory.cpp, строка 10 · function

```
void FMotionTrajectoryModule::StartupModule()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-213883"></a>

## FMotionTrajectoryModule::ShutdownModule

Plugins/Experimental/Animation/MotionTrajectory/Source/MotionTrajectory/Private/MotionTrajectory.cpp, строка 14 · function

```
void FMotionTrajectoryModule::ShutdownModule()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-213884"></a>

## FTrajectorySamplingData::Init

Plugins/Experimental/Animation/MotionTrajectory/Source/MotionTrajectory/Private/MotionTrajectoryLibrary.cpp, строка 10 · function

```
void FTrajectorySamplingData::Init()
```

AST · строки 10–21

```
13 Вызывает check(HistorySamplesPerSecond)
14 Вызывает check(PredictionSamplesPerSecond)
16 Записывает в NumHistorySamples значение FMath::CeilToInt32(HistoryLengthSeconds * HistorySamplesPerSecond)
17 Записывает в SecondsPerHistorySample значение 1.f / HistorySamplesPerSecond
19 Записывает в NumPredictionSamples значение FMath::CeilToInt32(PredictionLengthSeconds * PredictionSamplesPerSecond)
20 Записывает в SecondsPerPredictionSample значение 1.f / PredictionSamplesPerSecond
```

<a id="sym-213885"></a>

## FCharacterTrajectoryData::UpdateDataFromCharacter

Plugins/Experimental/Animation/MotionTrajectory/Source/MotionTrajectory/Private/MotionTrajectoryLibrary.cpp, строка 23 · function

```
void FCharacterTrajectoryData::UpdateDataFromCharacter(float DeltaSeconds,const ACharacter * Character)
```

AST · строки 23–124

```
25 Если (!ensure(Character))
27   Завершает вызов без значения
31 Если (DeltaSeconds <= 0.f)
33   Завершает вызов без значения
36 Если (const UCharacterMovementComponent* MoveComp = Character->GetCharacterMovement())
38   Записывает в MaxSpeed значение FMath::Max(MoveComp->GetMaxSpeed() * MoveComp->GetAnalogInputModifier(), MoveComp->GetMinAnalogSpeed())
39   Записывает в BrakingDeceleration значение FMath::Max(0.f, MoveComp->GetMaxBrakingDeceleration())
40   Записывает в bOrientRotationToMovement значение MoveComp->bOrientRotationToMovement
42   Записывает в Velocity значение MoveComp->Velocity
43   Записывает в Acceleration значение MoveComp->GetCurrentAcceleration()
45   Если (Acceleration.IsZero())
47     Записывает в Friction значение MoveComp->bUseSeparateBrakingFriction ? MoveComp->BrakingFriction : MoveComp->GroundFriction
48     Объявляет — const float FrictionFactor = FMath::Max(0.f, MoveComp->BrakingFrictionFactor);
49     Записывает в Friction значение FMath::Max(0.f, Friction * FrictionFactor)
51   Иначе
53     Записывает в Friction значение MoveComp->GroundFriction
56 Иначе
58   Вызывает ensure(false)
62 Объявляет — const AController* Controller = Character->GetController();
63 Если (Controller)
65   Объявляет — const FQuat CurrentControllerRotation = Controller->GetDesiredRotation().Quaternion();
67   Если (bEnableNonStandardGravity)
69     Объявляет — const FVector CharacterUp = Facing.GetUpVector();
73     Объявляет — FQuat DeltaQuat = CurrentControllerRotation * DesiredControllerRotationLastUpdate.Inverse();
74     Если (DeltaQuat.W < 0.f)
76       Записывает в DeltaQuat значение -DeltaQuat
79     Объявляет — const float TwistDot = FVector::DotProduct(FVector(DeltaQuat.X, DeltaQuat.Y, DeltaQuat.Z), CharacterUp);
80     Объявляет — FQuat Twist(CharacterUp.X * TwistDot, CharacterUp.Y * TwistDot, CharacterUp.Z * TwistDot, DeltaQuat.W);
83     Если (Twist.SizeSquared() < UE_SMALL_NUMBER)
85       Записывает в ControllerYawRate значение 0.f
87     Иначе
89       Вызывает Twist.Normalize()
91       Объявляет — FVector TwistAxis;
92       Объявляет — float TwistAngleRad;
93       Вызывает Twist.ToAxisAndAngle(TwistAxis, TwistAngleRad)
95       Записывает в ControllerYawRate значение FMath::RadiansToDegrees(TwistAngleRad) * FVector::DotProduct(TwistAxis, CharacterUp) * (1.f / DeltaSeconds)
98   Иначе
100     Объявляет — const float DesiredYawDelta = FRotator::NormalizeAxis(Controller->GetDesiredRotation().Yaw - DesiredControllerYawLastUpdate);
101     Записывает в ControllerYawRate значение DesiredYawDelta * (1.f / DeltaSeconds)
104   Записывает в DesiredControllerYawLastUpdate значение Controller->GetDesiredRotation().Yaw
105   Записывает в DesiredControllerRotationLastUpdate значение CurrentControllerRotation
107   Записывает в ControllerYawRateClamped значение ControllerYawRate
108   Если (MaxControllerYawRate >= 0.f)
110     Записывает в ControllerYawRateClamped значение FMath::Sign(ControllerYawRate) * FMath::Min(FMath::Abs(ControllerYawRate), MaxControllerYawRate)
114 Если (const USkeletalMeshComponent* MeshComp = Character->GetMesh())
116   Записывает в Position значение MeshComp->GetComponentLocation()
117   Записывает в Facing значение MeshComp->GetComponentRotation().Quaternion()
118   Записывает в MeshCompRelativeRotation значение MeshComp->GetRelativeRotation().Quaternion()
120 Иначе
122   Вызывает ensure(false)
```

<a id="sym-213886"></a>

## FCharacterTrajectoryData::StepCharacterMovementGroundPrediction

Plugins/Experimental/Animation/MotionTrajectory/Source/MotionTrajectory/Private/MotionTrajectoryLibrary.cpp, строка 126 · function

```
FVector FCharacterTrajectoryData::StepCharacterMovementGroundPrediction(float DeltaSeconds,const FVector & InVelocity,const FVector & InAcceleration) const
```

AST · строки 126–190

```
128 Объявляет — FVector OutVelocity = InVelocity;
131 Если (InAcceleration.IsZero())
133   Если (InVelocity.IsZero())
135     Возвращает FVector::ZeroVector
138   Объявляет — const bool bZeroFriction = (Friction == 0.f);
139   Объявляет — const bool bZeroBraking = (BrakingDeceleration == 0.f);
141   Если (bZeroFriction && bZeroBraking)
143     Возвращает InVelocity
146   Объявляет — static const float MaxTimeStep = 1.f / 60.f;
147   Объявляет — float RemainingTime = DeltaSeconds;
149   Объявляет — const FVector PrevLinearVelocity = OutVelocity;
150   Объявляет — const FVector RevAccel = (bZeroBraking ? FVector::ZeroVector : (-BrakingDeceleration * OutVelocity.GetSafeNormal()));
153   Цикл с условием — while (RemainingTime >= UCharacterMovementComponent::MIN_TICK_TIME)
156     Объявляет — const float dt = ((RemainingTime > MaxTimeStep && !bZeroFriction) ? FMath::Min(MaxTimeStep, RemainingTime * 0.5f) : RemainingTime);
157     Обновляет RemainingTime операцией -= с dt
160     Записывает в OutVelocity значение OutVelocity + ((-Friction) * OutVelocity + RevAccel) * dt
163     Если ((OutVelocity | PrevLinearVelocity) <= 0.f)
165       Записывает в OutVelocity значение FVector::ZeroVector
166       Возвращает OutVelocity
171   Объявляет — const float VSizeSq = OutVelocity.SizeSquared();
172   Если (VSizeSq <= KINDA_SMALL_NUMBER || (!bZeroBraking && VSizeSq <= FMath::Square(UCharacterMovementComponent::BRAKE_TO_STOP_VELOCITY)))
174     Записывает в OutVelocity значение FVector::ZeroVector
178 Иначе
180   Объявляет — const FVector AccelDir = InAcceleration.GetSafeNormal();
181   Объявляет — const float VelSize = OutVelocity.Size();
183   Записывает в OutVelocity значение OutVelocity - (OutVelocity - AccelDir * VelSize) * FMath::Min(DeltaSeconds * Friction, 1.f)
185   Обновляет OutVelocity операцией += с InAcceleration * DeltaSeconds
186   Записывает в OutVelocity значение OutVelocity.GetClampedToMaxSize(MaxSpeed)
189 Возвращает OutVelocity
```

<a id="sym-213887"></a>

## FMotionTrajectoryLibrary::InitTrajectorySamples

Plugins/Experimental/Animation/MotionTrajectory/Source/MotionTrajectory/Private/MotionTrajectoryLibrary.cpp, строка 192 · function

```
void FMotionTrajectoryLibrary::InitTrajectorySamples(FTransformTrajectory & Trajectory,const FTrajectorySamplingData & SamplingData,const FVector & Position,const FQuat & Facing)
```

AST · строки 192–213

```
196 Вызывает Trajectory.Samples.SetNumUninitialized(SamplingData.NumHistorySamples + 1 + SamplingData.NumPredictionSamples)
199 Цикл — for (int32 i = 0; i < SamplingData.NumHistorySamples; ++i)
201   Записывает в Trajectory.Samples[i].Position значение Position
202   Записывает в Trajectory.Samples[i].Facing значение Facing
203   Записывает в Trajectory.Samples[i].TimeInSeconds значение SamplingData.SecondsPerHistorySample * (i - SamplingData.NumHistorySamples)
207 Цикл — for (int32 i = SamplingData.NumHistorySamples; i < Trajectory.Samples.Num(); ++i)
209   Записывает в Trajectory.Samples[i].Position значение Position
210   Записывает в Trajectory.Samples[i].Facing значение Facing
211   Записывает в Trajectory.Samples[i].TimeInSeconds значение SamplingData.SecondsPerPredictionSample * (i - SamplingData.NumHistorySamples)
```

<a id="sym-213888"></a>

## FMotionTrajectoryLibrary::UpdateHistory_TransformHistory

Plugins/Experimental/Animation/MotionTrajectory/Source/MotionTrajectory/Private/MotionTrajectoryLibrary.cpp, строка 215 · function

```
void FMotionTrajectoryLibrary::UpdateHistory_TransformHistory(FTransformTrajectory & Trajectory,TArrayView<FVector> TranslationHistory,const FCharacterTrajectoryData & CharacterTrajectoryData,const FTrajectorySamplingData & SamplingData,float DeltaSeconds)
```

AST · строки 215–251

```
218 Вызывает check(SamplingData.NumHistorySamples <= Trajectory.Samples.Num())
219 Вызывает check(TranslationHistory.Num() == SamplingData.NumHistorySamples)
221 Объявляет — FVector CurrentTranslation = CharacterTrajectoryData.Velocity * DeltaSeconds;
224 Если (SamplingData.NumHistorySamples > 0 && FMath::Abs(Trajectory.Samples[SamplingData.NumHistorySamples - 1].TimeInSeconds) >= SamplingData.SecondsPerHistorySample)
226   Цикл — for (int32 Index = 0; Index < SamplingData.NumHistorySamples - 1; ++Index)
228     Записывает в Trajectory.Samples[Index].TimeInSeconds значение Trajectory.Samples[Index + 1].TimeInSeconds
229     Записывает в TranslationHistory[Index] значение TranslationHistory[Index + 1] + CurrentTranslation
230     Записывает в Trajectory.Samples[Index].Facing значение Trajectory.Samples[Index + 1].Facing
233   Записывает в Trajectory.Samples[SamplingData.NumHistorySamples - 1].TimeInSeconds значение 0.f
234   Записывает в TranslationHistory[SamplingData.NumHistorySamples - 1] значение CurrentTranslation
235   Записывает в Trajectory.Samples[SamplingData.NumHistorySamples - 1].Facing значение CharacterTrajectoryData.Facing
237 Иначе
239   Цикл — for (int32 Index = 0; Index < SamplingData.NumHistorySamples; ++Index)
241     Обновляет TranslationHistory[Index] операцией += с CurrentTranslation
246 Цикл — for (int32 Index = 0; Index < SamplingData.NumHistorySamples; ++Index)
248   Обновляет Trajectory.Samples[Index].TimeInSeconds операцией -= с DeltaSeconds
249   Записывает в Trajectory.Samples[Index].Position значение CharacterTrajectoryData.Position - TranslationHistory[Index]
```

<a id="sym-213889"></a>

## FMotionTrajectoryLibrary::RemapVectorMagnitudeWithCurve

Plugins/Experimental/Animation/MotionTrajectory/Source/MotionTrajectory/Private/MotionTrajectoryLibrary.cpp, строка 253 · function

```
FVector FMotionTrajectoryLibrary::RemapVectorMagnitudeWithCurve(const FVector & Vector,bool bUseCurve,const FRuntimeFloatCurve & Curve)
```

AST · строки 253–266

```
255 Если (bUseCurve)
257   Объявляет — const float Length = Vector.Length();
258   Если (Length > UE_KINDA_SMALL_NUMBER)
260     Объявляет — const float RemappedLength = Curve.GetRichCurveConst()->Eval(Length);
261     Возвращает Vector * (RemappedLength / Length)
265 Возвращает Vector
```

<a id="sym-213890"></a>

## FMotionTrajectoryLibrary::UpdatePrediction_SimulateCharacterMovement

Plugins/Experimental/Animation/MotionTrajectory/Source/MotionTrajectory/Private/MotionTrajectoryLibrary.cpp, строка 268 · function

```
void FMotionTrajectoryLibrary::UpdatePrediction_SimulateCharacterMovement(FTransformTrajectory & Trajectory,const FCharacterTrajectoryData & CharacterTrajectoryData,const FTrajectorySamplingData & SamplingData)
```

AST · строки 268–346

```
271 Объявляет — FVector CurrentPositionWS = CharacterTrajectoryData.Position;
272 Объявляет — FVector CurrentVelocityWS = FMotionTrajectoryLibrary::RemapVectorMagnitudeWithCurve(CharacterTrajectoryData.Velocity, CharacterTrajectoryData.bUseSpeedRemappingCurve, CharacterTrajectoryData.SpeedRemappingCurve);
274 Объявляет — FVector CurrentAccelerationWS = FMotionTrajectoryLibrary::RemapVectorMagnitudeWithCurve(CharacterTrajectoryData.Acceleration, CharacterTrajectoryData.bUseAccelerationRemappingCurve, CharacterTrajectoryData.AccelerationRemappingCurve);
278 Если (CharacterTrajectoryData.BendVelocityTowardsAcceleration > UE_KINDA_SMALL_NUMBER && !CurrentAccelerationWS.IsNearlyZero())
280   Объявляет — const float CurrentSpeed = CurrentVelocityWS.Length();
281   Объявляет — const FVector VelocityWSAlongAcceleration = CurrentAccelerationWS.GetUnsafeNormal() * CurrentSpeed;
282   Если (CharacterTrajectoryData.BendVelocityTowardsAcceleration < 1.f - UE_KINDA_SMALL_NUMBER)
284     Записывает в CurrentVelocityWS значение FMath::Lerp(CurrentVelocityWS, VelocityWSAlongAcceleration, CharacterTrajectoryData.BendVelocityTowardsAcceleration)
286     Объявляет — const float NewLength = CurrentVelocityWS.Length();
287     Если (NewLength > UE_KINDA_SMALL_NUMBER)
289       Обновляет CurrentVelocityWS операцией *= с CurrentSpeed / NewLength
291     Иначе
296   Иначе
298     Записывает в CurrentVelocityWS значение VelocityWSAlongAcceleration
302 Объявляет — FQuat CurrentFacingWS = CharacterTrajectoryData.Facing;
303 Объявляет — FQuat SkelMeshCompRelativeRotation = CharacterTrajectoryData.MeshCompRelativeRotation;
305 Объявляет — const FVector RotationAxis = CharacterTrajectoryData.bEnableNonStandardGravity ? CharacterTrajectoryData.Facing.GetUpVector() : FVector::UpVector;
306 Объявляет — const FQuat ControllerRotationPerStep = FQuat(RotationAxis, FMath::DegreesToRadians(CharacterTrajectoryData.ControllerYawRateClamped * SamplingData.SecondsPerPredictionSample));
308 Объявляет — float AccumulatedSeconds = 0.f;
310 Объявляет — const int32 LastIndex = Trajectory.Samples.Num() - 1;
311 Если (SamplingData.NumHistorySamples <= LastIndex)
313   Цикл — for (int32 Index = SamplingData.NumHistorySamples; ; ++Index)
315     Записывает в Trajectory.Samples[Index].Position значение CurrentPositionWS
316     Записывает в Trajectory.Samples[Index].Facing значение CurrentFacingWS
317     Записывает в Trajectory.Samples[Index].TimeInSeconds значение AccumulatedSeconds
319     Если (Index == LastIndex)
321       Выходит из ближайшего цикла или switch — break;
324     Обновляет CurrentPositionWS операцией += с CurrentVelocityWS * SamplingData.SecondsPerPredictionSample
325     Обновляет AccumulatedSeconds операцией += с SamplingData.SecondsPerPredictionSample
328     Записывает в CurrentFacingWS значение ControllerRotationPerStep * CurrentFacingWS
329     Записывает в CurrentAccelerationWS значение FMotionTrajectoryLibrary::RemapVectorMagnitudeWithCurve(ControllerRotationPerStep * CurrentAccelerationWS, CharacterTrajectoryData.bUseAccelerationRemappingCurve, CharacterTrajectoryData.AccelerationRemappingCurve)
332     Объявляет — FVector NewVelocityWS = CharacterTrajectoryData.StepCharacterMovementGroundPrediction(SamplingData.SecondsPerPredictionSample, CurrentVelocityWS, CurrentAccelerationWS);
334     Записывает в CurrentVelocityWS значение FMotionTrajectoryLibrary::RemapVectorMagnitudeWithCurve(NewVelocityWS, CharacterTrajectoryData.bUseSpeedRemappingCurve, CharacterTrajectoryData.SpeedRemappingCurve)
337     Если (CharacterTrajectoryData.bOrientRotationToMovement && !CurrentAccelerationWS.IsNearlyZero())
340       Объявляет — const FVector CurrentAccelerationCS = SkelMeshCompRelativeRotation.RotateVector(CurrentAccelerationWS);
341       Записывает в CurrentFacingWS значение FMath::QInterpConstantTo(CurrentFacingWS, CurrentAccelerationCS.ToOrientationQuat(), SamplingData.SecondsPerPredictionSample, CharacterTrajectoryData.RotateTowardsMovementSpeed)
```

<a id="sym-213891"></a>

## UCharacterTrajectoryComponent::UCharacterTrajectoryComponent

Plugins/Experimental/Animation/MotionTrajectory/Source/MotionTrajectory/Public/CharacterTrajectoryComponent.h, строка 22 · prototype

```
UE_API UCharacterTrajectoryComponent::UCharacterTrajectoryComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0214.md#sym-213876)

<a id="sym-213892"></a>

## UCharacterTrajectoryComponent::InitializeComponent

Plugins/Experimental/Animation/MotionTrajectory/Source/MotionTrajectory/Public/CharacterTrajectoryComponent.h, строка 25 · prototype

```
UE_API void UCharacterTrajectoryComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-0214.md#sym-213877)

Комментарий исходника

```
Begin UActorComponent Interface
```

<a id="sym-213893"></a>

## UCharacterTrajectoryComponent::UninitializeComponent

Plugins/Experimental/Animation/MotionTrajectory/Source/MotionTrajectory/Public/CharacterTrajectoryComponent.h, строка 26 · prototype

```
UE_API void UCharacterTrajectoryComponent::UninitializeComponent()
```

[Разбор связанной реализации](symbols-0214.md#sym-213878)

<a id="sym-213894"></a>

## UCharacterTrajectoryComponent::BeginPlay

Plugins/Experimental/Animation/MotionTrajectory/Source/MotionTrajectory/Public/CharacterTrajectoryComponent.h, строка 27 · prototype

```
UE_API void UCharacterTrajectoryComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0214.md#sym-213879)

<a id="sym-213895"></a>

## UCharacterTrajectoryComponent::OnMovementUpdated

Plugins/Experimental/Animation/MotionTrajectory/Source/MotionTrajectory/Public/CharacterTrajectoryComponent.h, строка 32 · prototype

```
UE_API void UCharacterTrajectoryComponent::OnMovementUpdated(float DeltaSeconds,FVector OldLocation,FVector OldVelocity)
```

[Разбор связанной реализации](symbols-0214.md#sym-213880)

<a id="sym-213896"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Animation/MotionTrajectory/Source/MotionTrajectory/Public/MotionTrajectory.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMotionTrajectory,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-213897"></a>

## FMotionTrajectoryModule::StartupModule

Plugins/Experimental/Animation/MotionTrajectory/Source/MotionTrajectory/Public/MotionTrajectory.h, строка 19 · prototype

```
void FMotionTrajectoryModule::StartupModule()
```

[Разбор связанной реализации](symbols-0214.md#sym-213882)

<a id="sym-213898"></a>

## FMotionTrajectoryModule::ShutdownModule

Plugins/Experimental/Animation/MotionTrajectory/Source/MotionTrajectory/Public/MotionTrajectory.h, строка 20 · prototype

```
void FMotionTrajectoryModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0214.md#sym-213883)

<a id="sym-213899"></a>

## FTrajectorySamplingData::Init

Plugins/Experimental/Animation/MotionTrajectory/Source/MotionTrajectory/Public/MotionTrajectoryLibrary.h, строка 19 · prototype

```
UE_API void FTrajectorySamplingData::Init()
```

[Разбор связанной реализации](symbols-0214.md#sym-213884)

<a id="sym-213900"></a>

## FCharacterTrajectoryData::UpdateDataFromCharacter

Plugins/Experimental/Animation/MotionTrajectory/Source/MotionTrajectory/Public/MotionTrajectoryLibrary.h, строка 52 · prototype

```
UE_API void FCharacterTrajectoryData::UpdateDataFromCharacter(float DeltaSeconds,const ACharacter * Character)
```

[Разбор связанной реализации](symbols-0214.md#sym-213885)

<a id="sym-213901"></a>

## FCharacterTrajectoryData::StepCharacterMovementGroundPrediction

Plugins/Experimental/Animation/MotionTrajectory/Source/MotionTrajectory/Public/MotionTrajectoryLibrary.h, строка 54 · prototype

```
UE_API FVector FCharacterTrajectoryData::StepCharacterMovementGroundPrediction(float DeltaSeconds,const FVector & InVelocity,const FVector & InAcceleration) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213886)

<a id="sym-213902"></a>

## FMotionTrajectoryLibrary::InitTrajectorySamples

Plugins/Experimental/Animation/MotionTrajectory/Source/MotionTrajectory/Public/MotionTrajectoryLibrary.h, строка 114 · prototype

```
UE_API void FMotionTrajectoryLibrary::InitTrajectorySamples(FTransformTrajectory & Trajectory,const FTrajectorySamplingData & SamplingData,const FVector & Position,const FQuat & Facing)
```

[Разбор связанной реализации](symbols-0214.md#sym-213887)

<a id="sym-213903"></a>

## FMotionTrajectoryLibrary::UpdateHistory_TransformHistory

Plugins/Experimental/Animation/MotionTrajectory/Source/MotionTrajectory/Public/MotionTrajectoryLibrary.h, строка 120 · prototype

```
UE_API void FMotionTrajectoryLibrary::UpdateHistory_TransformHistory(FTransformTrajectory & Trajectory,TArrayView<FVector> TranslationHistory,const FCharacterTrajectoryData & CharacterTrajectoryData,const FTrajectorySamplingData & SamplingData,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0214.md#sym-213888)

Комментарий исходника

```
Update history by tracking offsets that result from character intent (e.g. movement component velocity) and applying
that to the current world transform. This works well on moving platforms as it only stores a history of movement
that results from character intent, not movement from platforms.
```

<a id="sym-213904"></a>

## FMotionTrajectoryLibrary::UpdatePrediction_SimulateCharacterMovement

Plugins/Experimental/Animation/MotionTrajectory/Source/MotionTrajectory/Public/MotionTrajectoryLibrary.h, строка 124 · prototype

```
UE_API void FMotionTrajectoryLibrary::UpdatePrediction_SimulateCharacterMovement(FTransformTrajectory & Trajectory,const FCharacterTrajectoryData & CharacterTrajectoryData,const FTrajectorySamplingData & SamplingData)
```

[Разбор связанной реализации](symbols-0214.md#sym-213890)

Комментарий исходника

```
Update prediction by simulating the movement math for ground locomotion from UCharacterMovementComponent.
```

<a id="sym-213905"></a>

## FMotionTrajectoryLibrary::RemapVectorMagnitudeWithCurve

Plugins/Experimental/Animation/MotionTrajectory/Source/MotionTrajectory/Public/MotionTrajectoryLibrary.h, строка 128 · prototype

```
FVector FMotionTrajectoryLibrary::RemapVectorMagnitudeWithCurve(const FVector & Vector,bool bUseCurve,const FRuntimeFloatCurve & Curve)
```

[Разбор связанной реализации](symbols-0214.md#sym-213889)

<a id="sym-213906"></a>

## FIKRetargetBodyIntersectIKOpSettings::GetControllerType

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/BodyIntersectIKOp.cpp, строка 24 · function

```
const UClass * FIKRetargetBodyIntersectIKOpSettings::GetControllerType() const
```

Возвращает результат UIKRetargetBodyIntersectController::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает UIKRetargetBodyIntersectController::StaticClass()
```

<a id="sym-213907"></a>

## FIKRetargetBodyIntersectIKOpSettings::CopySettingsAtRuntime

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/BodyIntersectIKOp.cpp, строка 29 · function

```
void FIKRetargetBodyIntersectIKOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

AST · строки 29–37

```
31 Объявляет — static TArray<FName> PropertiesToIgnore = {};
32 Вызывает FIKRetargetOpBase::CopyStructProperties( FIKRetargetBodyIntersectIKOpSettings::StaticStruct(), InSettingsToCopyFrom, this, PropertiesToIgnore)
```

<a id="sym-213908"></a>

## FIKRetargetBodyIntersectIKOp::Initialize

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/BodyIntersectIKOp.cpp, строка 39 · function

```
bool FIKRetargetBodyIntersectIKOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog)
```

AST · строки 39–82

```
46 Записывает в bIsInitialized значение false
49 Если (!ensure(InParentOp))
51   Возвращает false
55 Объявляет — const FIKRetargetRunIKRigOp* ParentRigOp = reinterpret_cast<const FIKRetargetRunIKRigOp*>(InParentOp);
56 Если (!ParentRigOp || ParentRigOp->Settings.IKRigAsset == nullptr)
58   Вызывает InLog.LogWarning( FText::Format( LOCTEXT("MissingIKRig", "{0}, is missing an IK rig. No chains can be retargeted. "), FText::FromName(GetName())))
60   Возвращает false
63 Записывает в PhysicsAsset значение Settings.TargetPhysicsAssetOverride
64 Если (!PhysicsAsset)
66   Вызывает InLog.LogWarning( FText::Format( LOCTEXT("MissingPhysicsAsset", "{0}: Intersect Physics Asset must be specified. "), FText::FromName(GetName())))
68   Возвращает false
71 Объявляет — const FRetargeterBoneChains& BoneChains = InProcessor.GetBoneChains();
72 Объявляет — const TArray<FResolvedBoneChain>* TargetChains = BoneChains.GetResolvedBoneChains(ERetargetSourceOrTarget::Target, ParentRigOp->Settings.IKRigAsset);
73 Если (!TargetChains)
75   Возвращает false
78 Вызывает InitPoleVectorIntersectors(*TargetChains, InTargetSkeleton)
80 Записывает в bIsInitialized значение true
81 Возвращает bIsInitialized
```

<a id="sym-213909"></a>

## FIKRetargetBodyIntersectIKOp::Run

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/BodyIntersectIKOp.cpp, строка 84 · function

```
void FIKRetargetBodyIntersectIKOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 84–314

```
90 Ветка препроцессора — #if WITH_EDITOR
91   Вызывает ResetDebugInfo()
94 Если (InProcessor.IsIKForcedOff())
96   Завершает вызов без значения
99 Если (!bIsInitialized)
101   Завершает вызов без значения
104 Объявляет — FDebugBodyIntersectDrawInfo LocalDebugInfo;
105 Ветка препроцессора — #if WITH_EDITOR
106   Вызывает LocalDebugInfo.TargetIntersectDetected.SetNumZeroed(Settings.IntersectBodies.Num())
110 Вызывает MoveWithPropGroups.Init({},Settings.PropIntersectSettings.Num())
113 Вызывает FrameDeltaInfo.Init({}, Settings.IntersectGoalSettings.Num())
116 Вызывает UpdatePropDeltas.Reset(Settings.PropIntersectSettings.Num())
118 Объявляет — FIKRigGoalContainer& GoalContainer = InProcessor.GetIKRigGoalContainer();
119 Цикл — for (int i = 0; i < Settings.IntersectGoalSettings.Num(); i++)
121   Объявляет — FIKGoalIntersectShapeSettings& GoalSettings = Settings.IntersectGoalSettings[i];
122   Объявляет — FIKRigGoal* IKGoal = GoalContainer.FindGoalByName(GoalSettings.Goal);
123   Если (!IKGoal || !IKGoal->bEnabled)
125     Переходит к следующей итерации — continue;
128   Объявляет — const FName GoalBoneName = IKGoal->BoneName;
129   Объявляет — int32 TargetBoneIdx = InProcessor.GetTargetSkeleton().FindBoneIndexByName(GoalBoneName);
130   Если (TargetBoneIdx == INDEX_NONE)
132     Переходит к следующей итерации — continue;
135   Объявляет — const FTransform TargetBoneTfm = OutTargetGlobalPose[TargetBoneIdx];
136   Вызывает UpdatePropMoves(GoalSettings.PropIntersectBone, i)
138   Объявляет — int32 CheckCollisionIdx = PhysicsAsset->FindBodyIndex(IKGoal->BoneName);
139   Если (CheckCollisionIdx == INDEX_NONE)
141     Переходит к следующей итерации — continue;
144   Объявляет — const FKShapeElem* GoalShape = FPhysShapeUtils::FindBodyShape(PhysicsAsset, IKGoal->BoneName);
145   Объявляет — double GoalRadius = FPhysShapeUtils::CalcShapeSmallRadius(GoalShape);
146   Если (FMath::IsNearlyZero(GoalRadius))
148     Переходит к следующей итерации — continue;
151   Объявляет — FVector CompGoalUpdate = GoalLocBlendCompSpace(IKGoal, TargetBoneTfm);
152   Объявляет — FVector CompGoalShapeOffset = TargetBoneTfm.TransformVector(GoalSettings.GoalShapeOffset);
153   Объявляет — FVector CompGoalShapeLoc = CompGoalUpdate + CompGoalShapeOffset;
154   Объявляет — FTransform CompShapeTfm = FTransform(TargetBoneTfm.Rotator(), CompGoalShapeLoc, TargetBoneTfm.GetScale3D()*GoalSettings.GoalShapeScale);
156   Объявляет — FVector GoalDelta = GetTotalIntersectDelta(CheckCollisionIdx, GoalShape, CompShapeTfm, OutTargetGlobalPose, InProcessor.GetTargetSkeleton(), LocalDebugInfo);
157   Записывает в FrameDeltaInfo[i] значение {IKGoal,CompShapeTfm,CompGoalUpdate,GoalDelta}
160 Цикл — for (int PropIdx = 0; PropIdx < Settings.PropIntersectSettings.Num(); ++PropIdx)
162   Объявляет — const FIKPropIntersectSettings& PropSettings = Settings.PropIntersectSettings[PropIdx];
163   Если (PropSettings.BoneName == NAME_None)
165     Переходит к следующей итерации — continue;
168   Если (!PropSettings.bPinBone && MoveWithPropGroups[PropIdx].IsEmpty())
170     Переходит к следующей итерации — continue;
174   Объявляет — FVector PropDelta = FVector::ZeroVector;
175   Если (!FMath::IsNearlyZero(PropSettings.CapsuleRadius))
177     Объявляет — int32 PropBoneIdx = InProcessor.GetTargetSkeleton().FindBoneIndexByName(PropSettings.BoneName);
178     Если (PropBoneIdx == INDEX_NONE)
180       Переходит к следующей итерации — continue;
183     Объявляет — FKSphylElem PropShape = FKSphylElem(PropSettings.CapsuleRadius, PropSettings.CapsuleLength);
184     Объявляет — FTransform PropTfm = FTransform(PropSettings.CapsuleRotation, PropSettings.CapsuleTranslation) * OutTargetGlobalPose[PropBoneIdx];
186     Записывает в PropDelta значение GetTotalIntersectDelta(INDEX_NONE, &PropShape, PropTfm, OutTargetGlobalPose, InProcessor.GetTargetSkeleton(), LocalDebugInfo)
190   Если (MoveWithPropGroups[PropIdx].IsEmpty())
192     Переходит к следующей итерации — continue;
197   Перебор — for (int32 GoalIdx : MoveWithPropGroups[PropIdx])
206     Объявляет — FIKRigGoal* IKGoal = FrameDeltaInfo[GoalIdx].GoalPtr;
207     Если (!IKGoal)
209       Переходит к следующей итерации — continue;
212     Объявляет — int32 CheckCollisionIdx = PhysicsAsset->FindBodyIndex(IKGoal->BoneName);
213     Если (CheckCollisionIdx == INDEX_NONE)
215       Переходит к следующей итерации — continue;
218     Объявляет — const FKShapeElem* GoalShape = FPhysShapeUtils::FindBodyShape(PhysicsAsset, IKGoal->BoneName);
219     Объявляет — double GoalRadius = FPhysShapeUtils::CalcShapeSmallRadius(GoalShape);
220     Если (FMath::IsNearlyZero(GoalRadius))
222       Переходит к следующей итерации — continue;
225     Объявляет — const FVector StartLoc = FrameDeltaInfo[GoalIdx].StartGoalLoc;
226     Объявляет — FTransform GoalShapeTfm = FrameDeltaInfo[GoalIdx].StartBodyTfm;
227     Вызывает GoalShapeTfm.SetLocation(StartLoc + PropDelta)
229     Обновляет PropDelta операцией += с GetTotalIntersectDelta(CheckCollisionIdx, GoalShape, GoalShapeTfm, OutTargetGlobalPose, InProcessor.GetTargetSkeleton(), LocalDebugInfo)
233   Перебор — for (int32 GoalIdx : MoveWithPropGroups[PropIdx])
235     Объявляет — double MoveWithAlpha = Settings.IntersectGoalSettings[GoalIdx].BlendMultiMaxOffset;
236     Объявляет — FVector& GoalDelta = FrameDeltaInfo[GoalIdx].IntersectDelta;
237     Записывает в GoalDelta значение FMath::Lerp(GoalDelta, PropDelta, MoveWithAlpha)
241   Если (PropSettings.bPinBone)
243     Объявляет — int32 PropBoneIdx = InProcessor.GetTargetSkeleton().FindBoneIndexByName(PropSettings.BoneName);
244     Если (PropBoneIdx == INDEX_NONE)
246       Переходит к следующей итерации — continue;
249     Вызывает UpdatePropDeltas.Add({PropBoneIdx, PropDelta})
252   Ветка препроцессора — #if WITH_EDITOR
253     Если (Settings.bDebugDraw && !FMath::IsNearlyZero(PropSettings.CapsuleRadius))
255       Объявляет — int32 PropBoneIdx = InProcessor.GetTargetSkeleton().FindBoneIndexByName(PropSettings.BoneName);
256       Если (PropBoneIdx == INDEX_NONE)
258         Переходит к следующей итерации — continue;
261       Объявляет — FTransform PropTfm = FTransform(PropSettings.CapsuleRotation, PropSettings.CapsuleTranslation) * OutTargetGlobalPose[PropBoneIdx];
262       Вызывает PropTfm.SetTranslation(PropTfm.GetTranslation() + PropDelta)
263       Вызывает LocalDebugInfo.PropIntersectTfms.Emplace(PropSettings.CapsuleRadius,PropSettings.CapsuleLength, PropTfm)
268 Цикл — for (int i = 0; i < FrameDeltaInfo.Num(); i++)
270   Объявляет — FIKRigGoal* IKGoal = FrameDeltaInfo[i].GoalPtr;
271   Если (!IKGoal)
273     Переходит к следующей итерации — continue;
276   Объявляет — FTransform DebugShapeTfm = FrameDeltaInfo[i].StartBodyTfm;
277   Объявляет — const FVector& GoalBaseLoc = FrameDeltaInfo[i].StartGoalLoc;
278   Объявляет — const FVector& GoalDelta = FrameDeltaInfo[i].IntersectDelta;
279   Записывает в IKGoal->Position значение GoalBaseLoc + GoalDelta
280   Записывает в IKGoal->PositionAlpha значение 1.0f
282   Ветка препроцессора — #if WITH_EDITOR
283     Если (Settings.bDebugDraw)
285       Вызывает DebugShapeTfm.SetTranslation(GoalBaseLoc + GoalDelta)
286       Вызывает LocalDebugInfo.GoalIntersectTfms.Emplace(IKGoal->BoneName, DebugShapeTfm)
291 Ветка препроцессора — #if WITH_EDITOR
292   Если (Settings.bDebugDraw)
294     Объявляет — FScopeLock ScopeLock(&DebugDataMutex);
296     Записывает в DebugDrawInfo.GoalIntersectTfms значение LocalDebugInfo.GoalIntersectTfms
297     Записывает в DebugDrawInfo.PropIntersectTfms значение LocalDebugInfo.PropIntersectTfms
300     Вызывает DebugDrawInfo.TargetIntersectTfms.Reset(Settings.IntersectBodies.Num())
301     Записывает в DebugDrawInfo.TargetIntersectDetected значение LocalDebugInfo.TargetIntersectDetected
302     Перебор — for (FName TargetBoneName : Settings.IntersectBodies)
304       Объявляет — int32 TargetPoseIdx = InProcessor.GetTargetSkeleton().FindBoneIndexByName(TargetBoneName);
305       Если (TargetPoseIdx == INDEX_NONE)
307         Переходит к следующей итерации — continue;
310       Вызывает DebugDrawInfo.TargetIntersectTfms.Add({TargetBoneName,OutTargetGlobalPose[TargetPoseIdx]})
```

<a id="sym-213910"></a>

## FIKRetargetBodyIntersectIKOp::RunAfterParent

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/BodyIntersectIKOp.cpp, строка 316 · function

```
void FIKRetargetBodyIntersectIKOp::RunAfterParent(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 316–359

```
322 Если (InProcessor.IsIKForcedOff())
324   Завершает вызов без значения
327 Если (!bIsInitialized)
329   Завершает вызов без значения
333 Перебор — for (const TPair<int32,FVector>& PropPinDelta : UpdatePropDeltas)
335   Объявляет — FTransform& AttachTfm = OutTargetGlobalPose[PropPinDelta.Key];
336   Вызывает AttachTfm.SetTranslation(AttachTfm.GetTranslation() + PropPinDelta.Value)
339 Если (!Settings.bEnablePoleVectorIntersect)
341   Завершает вызов без значения
344 Объявляет — FDebugBodyIntersectDrawInfo LocalDebugInfo;
346 Объявляет — const FRetargetSkeleton& TargetSkeleton = InProcessor.GetTargetSkeleton();
347 Перебор — for (const FPoleVectorChainIntersector& PVI : PoleVectorChainIntersectors)
349   Вызывает PVI.ApplyIntersectRotation(TargetSkeleton, OutTargetGlobalPose, LocalDebugInfo)
352 Ветка препроцессора — #if WITH_EDITOR
353   Если (Settings.bDebugDraw)
355     Объявляет — FScopeLock ScopeLock(&DebugDataMutex);
356     Записывает в DebugDrawInfo.PoleIntersectTfms значение LocalDebugInfo.PoleIntersectTfms
```

<a id="sym-213911"></a>

## FPoleVectorChainIntersector::Initialize

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/BodyIntersectIKOp.cpp, строка 361 · function

```
void FPoleVectorChainIntersector::Initialize(const FIKRetargetBodyIntersectIKOpSettings * InSettings,const TArray<int32> & InBodySettingsIdx,const FResolvedBoneChain * InTargetChain,const FTargetSkeleton & InTargetSkeleton)
```

AST · строки 361–409

```
367 Записывает в Settings значение InSettings
368 Записывает в PhysicsAsset значение InSettings->TargetPhysicsAssetOverride
369 Записывает в TargetBoneChain значение InTargetChain
370 Вызывает IntersectBonesIdx.Reset()
371 Вызывает PoleBodiesSettingsIdx.Reset()
372 Вызывает PoleBonesIdx.Reset()
373 Вызывает AllChildrenWithinChain.Reset()
375 Перебор — for (int32 SettingsIdx : InBodySettingsIdx)
377   Объявляет — const FIKPoleVectorIntersectSettings& PvIsectSetting = Settings->PoleVectorIntersectSettings[SettingsIdx];
378   Объявляет — int32 BoneIdx = InTargetSkeleton.FindBoneIndexByName(PvIsectSetting.BodyName);
379   Если (BoneIdx == INDEX_NONE)
381     Переходит к следующей итерации — continue;
384   Вызывает PoleBodiesSettingsIdx.Add(SettingsIdx)
385   Вызывает PoleBonesIdx.Add(BoneIdx)
388 Перебор — for (const FName IntersectBone : Settings->IntersectBodies)
391   Объявляет — int32 BoneIdx = InTargetSkeleton.FindBoneIndexByName(IntersectBone);
392   Вызывает IntersectBonesIdx.Add(BoneIdx)
396 Объявляет — TArray<int32> AllChildrenIndices;
397 Вызывает InTargetSkeleton.GetChildrenIndicesRecursive(TargetBoneChain->BoneIndices[0],AllChildrenIndices)
398 Объявляет — TArray<int32> ChildrenOfEndIndices = {TargetBoneChain->BoneIndices.Last()};
399 Вызывает InTargetSkeleton.GetChildrenIndicesRecursive(TargetBoneChain->BoneIndices.Last(),ChildrenOfEndIndices)
401 Перебор — for (int32 ChildIndex : AllChildrenIndices)
403   Если (ChildrenOfEndIndices.Contains(ChildIndex))
405     Переходит к следующей итерации — continue;
407   Вызывает AllChildrenWithinChain.Add(ChildIndex)
```

<a id="sym-213912"></a>

## FPoleVectorChainIntersector::ApplyIntersectRotation

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/BodyIntersectIKOp.cpp, строка 411 · function

```
void FPoleVectorChainIntersector::ApplyIntersectRotation(const FRetargetSkeleton & TargetSkeleton,TArray<FTransform> & OutTargetGlobalPose,FDebugBodyIntersectDrawInfo & DebugInfo) const
```

AST · строки 411–518

```
416 Объявляет — const FVector TargetChainAxisNorm = GetChainAxisNormalized(TargetBoneChain->BoneIndices, OutTargetGlobalPose);
417 Объявляет — const FVector ChainOriginLoc = OutTargetGlobalPose[TargetBoneChain->BoneIndices[0]].GetLocation();
420 Объявляет — TArray<FTransform> AllChildrenInputLocalTransforms = TargetSkeleton.GetLocalTransformsOfMultipleBones(AllChildrenWithinChain, OutTargetGlobalPose);
422 Объявляет — double TotalWeight = 0.0;
423 Объявляет — double TotalAngle = 0.0;
424 Цикл — for (int32 Index = 0; Index < PoleBonesIdx.Num(); ++Index)
426   Объявляет — int32 BoneIdx = PoleBonesIdx[Index];
427   Объявляет — int32 SettingsIdx = PoleBodiesSettingsIdx[Index];
429   Если (!Settings->PoleVectorIntersectSettings.IsValidIndex(SettingsIdx))
431     Переходит к следующей итерации — continue;
434   Объявляет — const FTransform TargetBoneTfm = OutTargetGlobalPose[BoneIdx];
437   Объявляет — const FIKPoleVectorIntersectSettings& BodySettings = Settings->PoleVectorIntersectSettings[SettingsIdx];
439   Объявляет — const FKShapeElem* BodyShape = FPhysShapeUtils::FindBodyShape(PhysicsAsset, BodySettings.BodyName);
440   Объявляет — double BodyRadius = FPhysShapeUtils::CalcShapeSmallRadius(BodyShape) * BodySettings.SphereScale;
441   Если (FMath::IsNearlyZero(BodyRadius))
443     Переходит к следующей итерации — continue;
446   Объявляет — FTransform LocalTfm(BodySettings.SphereOffset);
447   Объявляет — FTransform PoleTfm = LocalTfm * TargetBoneTfm;
448   Объявляет — FVector SphereLoc = PoleTfm.GetLocation();
449   Объявляет — FVector SphereOriginVec = SphereLoc - ChainOriginLoc;
450   Объявляет — FVector SpherePoleVec = FVector::VectorPlaneProject(SphereOriginVec, TargetChainAxisNorm);
454   Объявляет — FKSphereElem PoleBodySphere;
455   Записывает в PoleBodySphere.Radius значение static_cast<float>(BodyRadius)
456   Записывает в PoleBodySphere.Center значение BodySettings.SphereOffset
458   Объявляет — FVector IsectDelta = GetIntersectDelta(PoleTfm, &PoleBodySphere, OutTargetGlobalPose, DebugInfo);
459   Объявляет — FVector PoleDelta = FVector::VectorPlaneProject(IsectDelta, TargetChainAxisNorm);
460   Если (PoleDelta.IsNearlyZero())
462     Переходит к следующей итерации — continue;
465   Объявляет — FVector DesiredLoc = SpherePoleVec + PoleDelta;
467   Объявляет — FVector PoleNorm = SpherePoleVec.GetSafeNormal();
468   Объявляет — FVector RotDir = FVector::CrossProduct(TargetChainAxisNorm, PoleNorm);
470   Объявляет — FVector DesiredNorm = DesiredLoc.GetSafeNormal();
471   Объявляет — double Angle = FMath::Atan2(FVector::DotProduct(DesiredNorm, RotDir), FVector::DotProduct(DesiredNorm,PoleNorm));
473   Обновляет TotalAngle операцией += с Angle
474   Обновляет TotalWeight операцией += с 1.0
477 Если (!FMath::IsNearlyZero(TotalWeight))
479   Объявляет — FQuat Rotation(TargetChainAxisNorm, TotalAngle / TotalWeight);
482   Объявляет — FTransform& BaseOfChain = OutTargetGlobalPose[TargetBoneChain->BoneIndices[0]];
483   Вызывает BaseOfChain.SetRotation(Rotation * BaseOfChain.GetRotation())
486   Вызывает TargetSkeleton.UpdateGlobalTransformsOfMultipleBones(AllChildrenWithinChain, AllChildrenInputLocalTransforms,OutTargetGlobalPose)
489 Ветка препроцессора — #if WITH_EDITOR
490   Если (Settings->bDebugDraw)
492     Цикл — for (int32 Index = 0; Index < PoleBonesIdx.Num(); ++Index)
494       Объявляет — int32 BoneIdx = PoleBonesIdx[Index];
495       Объявляет — int32 SettingsIdx = PoleBodiesSettingsIdx[Index];
497       Если (!Settings->PoleVectorIntersectSettings.IsValidIndex(SettingsIdx))
499         Переходит к следующей итерации — continue;
502       Объявляет — const FTransform TargetBoneTfm = OutTargetGlobalPose[BoneIdx];
504       Объявляет — const FIKPoleVectorIntersectSettings& BodySettings = Settings->PoleVectorIntersectSettings[SettingsIdx];
506       Объявляет — const FKShapeElem* BodyShape = FPhysShapeUtils::FindBodyShape(PhysicsAsset, BodySettings.BodyName);
507       Объявляет — double BodyRadius = FPhysShapeUtils::CalcShapeSmallRadius(BodyShape) * BodySettings.SphereScale;
508       Если (FMath::IsNearlyZero(BodyRadius))
510         Переходит к следующей итерации — continue;
513       Объявляет — FTransform LocalTfm(BodySettings.SphereOffset);
514       Вызывает DebugInfo.PoleIntersectTfms.Emplace(static_cast<float>(BodyRadius), LocalTfm * TargetBoneTfm)
```

<a id="sym-213913"></a>

## FPoleVectorChainIntersector::GetIntersectDelta

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/BodyIntersectIKOp.cpp, строка 520 · function

```
FVector FPoleVectorChainIntersector::GetIntersectDelta(const FTransform & PoleTfm,FKSphereElem * PoleSphere,const TArray<FTransform> & TargetGlobalPose,FDebugBodyIntersectDrawInfo & DebugInfo) const
```

AST · строки 520–565

```
526 Объявляет — FVector TotalDelta = FVector::ZeroVector;
527 Цикл — for (int Index = 0; Index < Settings->IntersectBodies.Num(); ++Index)
529   Если ( !IntersectBonesIdx.IsValidIndex(Index) )
531     Переходит к следующей итерации — continue;
534   Объявляет — int32 BoneIdx = IntersectBonesIdx[Index];
535   Если (BoneIdx == INDEX_NONE)
537     Переходит к следующей итерации — continue;
540   Объявляет — FName BodyName = Settings->IntersectBodies[Index];
541   Если (PhysicsAsset->FindBodyIndex(BodyName) == INDEX_NONE)
543     Переходит к следующей итерации — continue;
546   Объявляет — FTransform BodyTfm = TargetGlobalPose[BoneIdx];
547   Объявляет — const FKShapeElem* ShapeElem = FPhysShapeUtils::FindBodyShape(PhysicsAsset, BodyName);
548   Если (!ShapeElem)
550     Переходит к следующей итерации — continue;
553   Объявляет — FVector DeltaDir = FVector::ZeroVector;
554   Объявляет — double Dist = FBodyIntersectUtils::CalcIntersectionPairDelta(PoleTfm, PoleSphere, BodyTfm, ShapeElem, DeltaDir);
555   Если (Dist > 0.0)
557     Обновляет TotalDelta операцией += с DeltaDir * Dist
558     Ветка препроцессора — #if WITH_EDITOR
564 Возвращает TotalDelta
```

<a id="sym-213914"></a>

## FPoleVectorChainIntersector::CalculatePoleVector

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/BodyIntersectIKOp.cpp, строка 567 · function

```
FVector FPoleVectorChainIntersector::CalculatePoleVector(const EAxis::Type & PoleAxis,const TArray<int32> & BoneIndices,const TArray<FTransform> & GlobalPose) const
```

AST с фрагментами · строки 567–578

```
572 Вызывает check(!BoneIndices.IsEmpty())
574 Объявляет — const FVector ChainNormal = GetChainAxisNormalized(BoneIndices, GlobalPose);
575 Объявляет — const FVector UnitPoleAxis = GlobalPose[BoneIndices[0]].GetUnitAxis(PoleAxis);
576 Объявляет — const FVector PoleVector = FVector::VectorPlaneProject(UnitPoleAxis, ChainNormal);
577 Возвращает PoleVector.GetSafeNormal()
```

<a id="sym-213915"></a>

## FPoleVectorChainIntersector::GetChainAxisNormalized

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/BodyIntersectIKOp.cpp, строка 580 · function

```
FVector FPoleVectorChainIntersector::GetChainAxisNormalized(const TArray<int32> & BoneIndices,const TArray<FTransform> & GlobalPose) const
```

AST · строки 580–587

```
584 Объявляет — const FVector ChainOrigin = GlobalPose[BoneIndices[0]].GetLocation();
585 Объявляет — const FVector ChainAxis = GlobalPose[BoneIndices.Last()].GetLocation() - ChainOrigin;
586 Возвращает ChainAxis.GetSafeNormal()
```

<a id="sym-213916"></a>

## FIKRetargetBodyIntersectIKOp::GoalLocBlendCompSpace

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/BodyIntersectIKOp.cpp, строка 589 · function

```
FVector FIKRetargetBodyIntersectIKOp::GoalLocBlendCompSpace(const FIKRigGoal * Goal,const FTransform & BoneTfm) const
```

AST · строки 589–608

```
591 Выбор ветви — switch (Goal->PositionSpace)
593   Ветка EIKRigGoalSpace::Additive
595     Возвращает FMath::Lerp(FVector::ZeroVector, Goal->Position, Goal->PositionAlpha) + BoneTfm.GetLocation()
597   Ветка EIKRigGoalSpace::Component
599     Возвращает FMath::Lerp(BoneTfm.GetLocation(), Goal->Position, Goal->PositionAlpha)
601   Ветка EIKRigGoalSpace::World
607 Возвращает BoneTfm.GetLocation()
```

<a id="sym-213917"></a>

## FIKRetargetBodyIntersectIKOp::SetGoalPosFromCompSpace

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/BodyIntersectIKOp.cpp, строка 610 · function

```
void FIKRetargetBodyIntersectIKOp::SetGoalPosFromCompSpace(FIKRigGoal * Goal,const FTransform & BoneTfm,const FVector & CompSpaceLoc) const
```

AST · строки 610–637

```
614 Выбор ветви — switch (Goal->PositionSpace)
616   Ветка EIKRigGoalSpace::Additive
618     Записывает в Goal->Position значение CompSpaceLoc - BoneTfm.GetLocation()
619     Записывает в Goal->PositionAlpha значение 1.0f
620     Выходит из ближайшего цикла или switch — break;
622   Ветка EIKRigGoalSpace::Component
624     Записывает в Goal->Position значение CompSpaceLoc
625     Записывает в Goal->PositionAlpha значение 1.0f
626     Выходит из ближайшего цикла или switch — break;
628   Ветка EIKRigGoalSpace::World
629   Ветка default
632     Записывает в Goal->Position значение CompSpaceLoc
633     Записывает в Goal->PositionAlpha значение 1.0f
634     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-213918"></a>

## FIKRetargetBodyIntersectIKOp::InitPoleVectorIntersectors

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/BodyIntersectIKOp.cpp, строка 639 · function

```
void FIKRetargetBodyIntersectIKOp::InitPoleVectorIntersectors(const TArray<FResolvedBoneChain> & TargetChains,const FTargetSkeleton & InTargetSkeleton)
```

AST · строки 639–681

```
643 Вызывает PoleVectorChainIntersectors.Reset()
645 Если (!Settings.bEnablePoleVectorIntersect)
647   Завершает вызов без значения
651 Объявляет — TMap<const FResolvedBoneChain*, TArray<int32>> ChainSetupMap;
652 Цикл — for (int32 SettingsIdx = 0; SettingsIdx < Settings.PoleVectorIntersectSettings.Num(); ++SettingsIdx)
654   Объявляет — const FIKPoleVectorIntersectSettings& PoleVecInfo = Settings.PoleVectorIntersectSettings[SettingsIdx];
655   Объявляет — int32 BoneIdx = InTargetSkeleton.FindBoneIndexByName(PoleVecInfo.BodyName);
656   Если (BoneIdx == INDEX_NONE)
658     Переходит к следующей итерации — continue;
661   Перебор — for (const FResolvedBoneChain& Chain : TargetChains)
663     Если (!Chain.BoneIndices.Contains(BoneIdx))
665       Переходит к следующей итерации — continue;
668     Если (!ChainSetupMap.Contains(&Chain))
670       Вызывает ChainSetupMap.Emplace(&Chain, {})
672     Вызывает ChainSetupMap[&Chain].Add(SettingsIdx)
676 Перебор — for (const TPair<const FResolvedBoneChain*, TArray<int32>>& ChainSetupPair : ChainSetupMap)
678   Объявляет — FPoleVectorChainIntersector& NewPVI = PoleVectorChainIntersectors.AddDefaulted_GetRef();
679   Вызывает NewPVI.Initialize(&Settings, ChainSetupPair.Value, ChainSetupPair.Key, InTargetSkeleton)
```

<a id="sym-213919"></a>

## FIKRetargetBodyIntersectIKOp::GetTotalIntersectDelta

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/BodyIntersectIKOp.cpp, строка 683 · function

```
FVector FIKRetargetBodyIntersectIKOp::GetTotalIntersectDelta(int32 CollisionProxyIndex,const FKShapeElem * IntersectShape,const FTransform & IntersectTfm,const TArray<FTransform> & TargetGlobalPose,const FTargetSkeleton & TargetSkeleton,FDebugBodyIntersectDrawInfo & DebugInfo)
```

AST · строки 683–739

```
691 Объявляет — FVector IntersectDelta = FVector::ZeroVector;
692 Если (!Settings.bEnableGoalIntersect)
694   Возвращает IntersectDelta
697 Объявляет — FTransform UpdateTfm = IntersectTfm;
698 Цикл — for (int j = 0; j < Settings.IntersectBodies.Num(); ++j)
700   Объявляет — FName BodyName = Settings.IntersectBodies[j];
701   Объявляет — int32 BodyPoseIdx = TargetSkeleton.FindBoneIndexByName(BodyName);
702   Если (BodyPoseIdx == INDEX_NONE)
704     Переходит к следующей итерации — continue;
707   Объявляет — int32 BodyPhysIdx = PhysicsAsset->FindBodyIndex(BodyName);
708   Если (BodyPhysIdx == INDEX_NONE)
710     Переходит к следующей итерации — continue;
714   Если (CollisionProxyIndex != INDEX_NONE && !PhysicsAsset->IsCollisionEnabled(CollisionProxyIndex, PhysicsAsset->FindBodyIndex(BodyName)))
716     Переходит к следующей итерации — continue;
719   Объявляет — FTransform BodyTfm = TargetGlobalPose[BodyPoseIdx];
720   Объявляет — const FKShapeElem* BodyShape = FPhysShapeUtils::FindBodyShape(PhysicsAsset, BodyName);
721   Если (!BodyShape)
723     Переходит к следующей итерации — continue;
726   Объявляет — FVector DeltaDir = FVector::ZeroVector;
727   Объявляет — double Dist = FBodyIntersectUtils::CalcIntersectionPairDelta(UpdateTfm, IntersectShape, BodyTfm, BodyShape, DeltaDir);
728   Если (Dist > 0.0)
730     Обновляет IntersectDelta операцией += с Dist * DeltaDir
731     Вызывает UpdateTfm.SetTranslation(IntersectTfm.GetTranslation() + IntersectDelta)
732     Ветка препроцессора — #if WITH_EDITOR
733       Записывает в DebugInfo.TargetIntersectDetected[j] значение true
738 Возвращает IntersectDelta
```

<a id="sym-213920"></a>

## FIKRetargetBodyIntersectIKOp::UpdatePropMoves

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/BodyIntersectIKOp.cpp, строка 741 · function

```
void FIKRetargetBodyIntersectIKOp::UpdatePropMoves(FName PropLinkBone,int32 IntersectIndex)
```

AST · строки 741–760

```
743 Если (PropLinkBone == NAME_None)
745   Завершает вызов без значения
748 Объявляет — int32 PropSetIdx = Settings.PropIntersectSettings.IndexOfByPredicate( [PropLinkBone](const FIKPropIntersectSettings& Elem) { return PropLinkBone == Elem.BoneName; });
754 Если (PropSetIdx == INDEX_NONE)
756   Завершает вызов без значения
759 Вызывает MoveWithPropGroups[PropSetIdx].Add(IntersectIndex)
```

<a id="sym-213921"></a>

## FIKRetargetBodyIntersectIKOp::UpdatePropMoves::__anonc0d0f44e0102

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/BodyIntersectIKOp.cpp, строка 750 · function

```
FIKRetargetBodyIntersectIKOp::UpdatePropMoves::__anonc0d0f44e0102(const FIKPropIntersectSettings& Elem)
```

Лямбда AST · строки 750–752

```
749 Захват лямбды — [PropLinkBone]
751 Возвращает PropLinkBone == Elem.BoneName
```

<a id="sym-213922"></a>

## FIKRetargetBodyIntersectIKOp::OnAddedToStack

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/BodyIntersectIKOp.cpp, строка 762 · function

```
void FIKRetargetBodyIntersectIKOp::OnAddedToStack(const UIKRetargeter * InRetargetAsset,const FIKRetargetOpBase * InParentOp)
```

AST · строки 762–764

```
763 Пустое тело функции.
```

<a id="sym-213923"></a>

## FIKRetargetBodyIntersectIKOp::GetSettings

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/BodyIntersectIKOp.cpp, строка 766 · function

```
FIKRetargetOpSettingsBase * FIKRetargetBodyIntersectIKOp::GetSettings()
```

Применяет унарный оператор & к Settings и возвращает результат.

AST · строки 766–769

```
768 Возвращает &Settings
```

<a id="sym-213924"></a>

## FIKRetargetBodyIntersectIKOp::GetSettingsType

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/BodyIntersectIKOp.cpp, строка 771 · function

```
const UScriptStruct * FIKRetargetBodyIntersectIKOp::GetSettingsType() const
```

Возвращает результат FIKRetargetBodyIntersectIKOpSettings::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 771–774

```
773 Возвращает FIKRetargetBodyIntersectIKOpSettings::StaticStruct()
```

<a id="sym-213925"></a>

## FIKRetargetBodyIntersectIKOp::GetType

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/BodyIntersectIKOp.cpp, строка 776 · function

```
const UScriptStruct * FIKRetargetBodyIntersectIKOp::GetType() const
```

Возвращает результат FIKRetargetBodyIntersectIKOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 776–779

```
778 Возвращает FIKRetargetBodyIntersectIKOp::StaticStruct()
```

<a id="sym-213926"></a>

## FIKRetargetBodyIntersectIKOp::GetParentOpType

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/BodyIntersectIKOp.cpp, строка 781 · function

```
const UScriptStruct * FIKRetargetBodyIntersectIKOp::GetParentOpType() const
```

Возвращает результат FIKRetargetRunIKRigOp::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 781–784

```
783 Возвращает FIKRetargetRunIKRigOp::StaticStruct()
```

<a id="sym-213927"></a>

## FIKRetargetBodyIntersectIKOp::DebugDraw

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/BodyIntersectIKOp.cpp, строка 790 · function

```
void FIKRetargetBodyIntersectIKOp::DebugDraw(FPrimitiveDrawInterface * InPDI,const FTransform & InSourceTransform,const FTransform & InComponentTransform,const double InComponentScale,const FIKRetargetDebugDrawState & InEditorState) const
```

AST · строки 790–866

```
797 Объявляет — FScopeLock ScopeLock(&DebugDataMutex);
799 Если (!Settings.TargetPhysicsAssetOverride)
801   Завершает вызов без значения
804 Цикл — for (int i = 0; i<DebugDrawInfo.TargetIntersectTfms.Num(); ++i)
806   Объявляет — const TTuple<FName, FTransform>& IntersectBody = DebugDrawInfo.TargetIntersectTfms[i];
807   Объявляет — const FName BodyName = IntersectBody.Get<0>();
808   Объявляет — const FKShapeElem* ShapeElem = FPhysShapeUtils::FindBodyShape(Settings.TargetPhysicsAssetOverride, BodyName);
809   Если (!ShapeElem)
811     Переходит к следующей итерации — continue;
814   Объявляет — FTransform TargetShapeTfm = IntersectBody.Get<1>();
815   Объявляет — FVector ShapeScale = TargetShapeTfm.GetScale3D()*InComponentScale;
816   Вызывает TargetShapeTfm.RemoveScaling()
817   Объявляет — FTransform CompTfm = TargetShapeTfm * InComponentTransform;
818   Объявляет — FLinearColor TargetColor = FLinearColor::Green;
819   Если (DebugDrawInfo.TargetIntersectDetected[i])
821     Записывает в TargetColor значение FLinearColor::Yellow
823   Вызывает DebugDrawPhysBody(InPDI, CompTfm, ShapeScale, ShapeElem, TargetColor)
826 Перебор — for (const TTuple<FName, FTransform>& GoalIntersectShape : DebugDrawInfo.GoalIntersectTfms)
828   Объявляет — const FName BodyName = GoalIntersectShape.Get<0>();
829   Объявляет — const FKShapeElem* ShapeElem = FPhysShapeUtils::FindBodyShape(Settings.TargetPhysicsAssetOverride, BodyName);
830   Если (!ShapeElem)
832     Переходит к следующей итерации — continue;
835   Объявляет — FTransform GoalShapeTfm = GoalIntersectShape.Get<1>();
836   Объявляет — FVector ShapeScale = GoalShapeTfm.GetScale3D()*InComponentScale;
837   Вызывает GoalShapeTfm.RemoveScaling()
838   Объявляет — FTransform CompTfm = GoalShapeTfm * InComponentTransform;
839   Вызывает DebugDrawPhysBody(InPDI, CompTfm, ShapeScale, ShapeElem, FLinearColor::Red)
842 Перебор — for (const TTuple<float, FTransform>& PoleIntersect : DebugDrawInfo.PoleIntersectTfms)
844   Объявляет — FKSphereElem SphereElem;
845   Записывает в SphereElem.Radius значение PoleIntersect.Get<0>()
847   Объявляет — FTransform PoleShapeTfm = PoleIntersect.Get<1>();
848   Объявляет — FVector ShapeScale = PoleShapeTfm.GetScale3D()*InComponentScale;
849   Вызывает PoleShapeTfm.RemoveScaling()
850   Объявляет — FTransform CompTfm = PoleShapeTfm * InComponentTransform;
851   Вызывает DebugDrawPhysBody(InPDI, CompTfm, ShapeScale, &SphereElem, FLinearColor::Red)
854 Перебор — for (const TTuple<float, float, FTransform>& PropIntersect : DebugDrawInfo.PropIntersectTfms)
856   Объявляет — FKSphylElem CapsuleElem;
857   Записывает в CapsuleElem.Radius значение PropIntersect.Get<0>()
858   Записывает в CapsuleElem.Length значение PropIntersect.Get<1>()
860   Объявляет — FTransform PropShapeTfm = PropIntersect.Get<2>();
861   Объявляет — FVector ShapeScale = PropShapeTfm.GetScale3D()*InComponentScale;
862   Вызывает PropShapeTfm.RemoveScaling()
863   Объявляет — FTransform CompTfm = PropShapeTfm * InComponentTransform;
864   Вызывает DebugDrawPhysBody(InPDI, CompTfm, ShapeScale, &CapsuleElem, FLinearColor(1.0, 0.25, 0.0))
```

<a id="sym-213928"></a>

## FIKRetargetBodyIntersectIKOp::DebugDrawPhysBody

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/BodyIntersectIKOp.cpp, строка 868 · function

```
void FIKRetargetBodyIntersectIKOp::DebugDrawPhysBody(FPrimitiveDrawInterface * InPDI,const FTransform & ParentTransform,const FVector & Scale,const FKShapeElem * ShapeElem,const FLinearColor & Color) const
```

AST · строки 868–906

```
870 Объявляет — FTransform BodyFrame = ShapeElem->GetTransform() * ParentTransform;
872 Объявляет — const FVector Translation = BodyFrame.GetLocation();
873 Объявляет — const FVector UnitXAxis = BodyFrame.GetUnitAxis( EAxis::X );
874 Объявляет — const FVector UnitYAxis = BodyFrame.GetUnitAxis( EAxis::Y );
875 Объявляет — const FVector UnitZAxis = BodyFrame.GetUnitAxis( EAxis::Z );
877 Выбор ветви — switch (ShapeElem->GetShapeType())
879   Ветка EAggCollisionShape::Box
881     Объявляет — const FKBoxElem* BoxElem = static_cast<const FKBoxElem*>(ShapeElem);
882     Объявляет — const FVector Extent = 0.5 * FVector(BoxElem->X, BoxElem->Y, BoxElem->Z) * Scale;
883     Вызывает DrawOrientedWireBox(InPDI, Translation, UnitXAxis, UnitYAxis, UnitZAxis, Extent, Color, SDPG_Foreground)
884     Завершает вызов без значения
886   Ветка EAggCollisionShape::Sphyl
888     Объявляет — const FKSphylElem* CapsuleElem = static_cast<const FKSphylElem*>(ShapeElem);
889     Объявляет — const FVector Scale3DAbs = Scale.GetAbs();
890     Объявляет — const double Radius = CapsuleElem->GetScaledRadius(Scale3DAbs);
891     Объявляет — const double HalfHeight = CapsuleElem->GetScaledHalfLength(Scale3DAbs);
892     Вызывает DrawWireCapsule(InPDI, Translation, UnitXAxis, UnitYAxis, UnitZAxis, Color, Radius, HalfHeight,25, SDPG_Foreground, 0, 1.0)
894     Завершает вызов без значения
896   Ветка EAggCollisionShape::Sphere
898     Объявляет — const FKSphereElem* SphereElem = static_cast<const FKSphereElem*>(ShapeElem);
899     Объявляет — const double Radius = SphereElem->Radius * Scale.GetAbsMin();
900     Вызывает DrawWireSphere(InPDI, Translation, Color, Radius, 25, SDPG_Foreground)
901     Завершает вызов без значения
903   Ветка default
904     Завершает вызов без значения
```

<a id="sym-213929"></a>

## FIKRetargetBodyIntersectIKOp::ResetDebugInfo

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/BodyIntersectIKOp.cpp, строка 908 · function

```
void FIKRetargetBodyIntersectIKOp::ResetDebugInfo()
```

AST · строки 908–916

```
910 Объявляет — FScopeLock ScopeLock(&DebugDataMutex);
912 Вызывает DebugDrawInfo.TargetIntersectTfms.Reset()
913 Вызывает DebugDrawInfo.TargetIntersectDetected.Reset()
914 Вызывает DebugDrawInfo.GoalIntersectTfms.Reset()
915 Вызывает DebugDrawInfo.PropIntersectTfms.Reset()
```

<a id="sym-213930"></a>

## UIKRetargetBodyIntersectController::GetSettings

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/BodyIntersectIKOp.cpp, строка 920 · function

```
FIKRetargetBodyIntersectIKOpSettings UIKRetargetBodyIntersectController::GetSettings()
```

AST · строки 920–923

```
922 Возвращает *reinterpret_cast<FIKRetargetBodyIntersectIKOpSettings*>(OpSettingsToControl)
```

<a id="sym-213931"></a>

## UIKRetargetBodyIntersectController::SetSettings

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/BodyIntersectIKOp.cpp, строка 925 · function

```
void UIKRetargetBodyIntersectController::SetSettings(FIKRetargetBodyIntersectIKOpSettings InSettings)
```

Передаёт управление OpSettingsToControl->CopySettingsAtRuntime с аргументами &InSettings. Сам вызов записан как отдельная инструкция.

AST · строки 925–928

```
927 Вызывает OpSettingsToControl->CopySettingsAtRuntime(&InSettings)
```

<a id="sym-213932"></a>

## FBodyIntersectIKOpModule::StartupModule

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/BodyIntersectIKOpModule.cpp, строка 7 · function

```
void FBodyIntersectIKOpModule::StartupModule()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-213933"></a>

## FBodyIntersectIKOpModule::ShutdownModule

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/BodyIntersectIKOpModule.cpp, строка 11 · function

```
void FBodyIntersectIKOpModule::ShutdownModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-213934"></a>

## FBodyIntersectUtils::CalcIntersectionPairDelta

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/PhysicsBodyHelpers.cpp, строка 8 · function

```
double FBodyIntersectUtils::CalcIntersectionPairDelta(const FTransform & GoalShapeTfm,const FKShapeElem * GoalShapeElem,const FTransform & TargetShapeTfm,const FKShapeElem * TargetShapeElem,FVector & OutDeltaDir)
```

AST · строки 8–107

```
10 Если (!GoalShapeElem || !TargetShapeElem)
12   Возвращает -1.0
15 Объявляет — double Dist;
16 Объявляет — EAggCollisionShape::Type GoalShapeType = GoalShapeElem->GetShapeType();
17 Объявляет — EAggCollisionShape::Type TargetShapeType = TargetShapeElem->GetShapeType();
18 Объявляет — bool NeedInverse;
19 Выбор ветви — switch (CalcBodyIntersectPairType(GoalShapeElem, TargetShapeElem, NeedInverse))
21   Ветка EBodyIntersectPairType::SphereSphere
23     Объявляет — const FKSphereElem* SphereElem1 = static_cast<const FKSphereElem*>(GoalShapeElem);
24     Объявляет — const FKSphereElem* SphereElem2 = static_cast<const FKSphereElem*>(TargetShapeElem);
25     Записывает в Dist значение CalcSphereSphereShapeDelta(OutDeltaDir, GoalShapeTfm, SphereElem1, TargetShapeTfm, SphereElem2)
26     Выходит из ближайшего цикла или switch — break;
29   Ветка EBodyIntersectPairType::SphereBox
31     Если (NeedInverse)
33       Объявляет — const FKSphereElem* SphereElem1 = static_cast<const FKSphereElem*>(TargetShapeElem);
34       Объявляет — const FKBoxElem* BoxElem2 = static_cast<const FKBoxElem*>(GoalShapeElem);
35       Записывает в Dist значение CalcSphereBoxShapeDelta(OutDeltaDir, TargetShapeTfm, SphereElem1, GoalShapeTfm, BoxElem2)
36       Обновляет OutDeltaDir операцией *= с -1
38     Иначе
40       Объявляет — const FKSphereElem* SphereElem1 = static_cast<const FKSphereElem*>(GoalShapeElem);
41       Объявляет — const FKBoxElem* BoxElem2 = static_cast<const FKBoxElem*>(TargetShapeElem);
42       Записывает в Dist значение CalcSphereBoxShapeDelta(OutDeltaDir, GoalShapeTfm, SphereElem1, TargetShapeTfm, BoxElem2)
44     Выходит из ближайшего цикла или switch — break;
47   Ветка EBodyIntersectPairType::SphereCapsule
49     Если (NeedInverse)
51       Объявляет — const FKSphereElem* SphereElem1 = static_cast<const FKSphereElem*>(TargetShapeElem);
52       Объявляет — const FKSphylElem* CapsuleElem2 = static_cast<const FKSphylElem*>(GoalShapeElem);
53       Записывает в Dist значение CalcSphereCapsuleShapeDelta(OutDeltaDir, TargetShapeTfm, SphereElem1, GoalShapeTfm, CapsuleElem2)
54       Обновляет OutDeltaDir операцией *= с -1
56     Иначе
58       Объявляет — const FKSphereElem* SphereElem1 = static_cast<const FKSphereElem*>(GoalShapeElem);
59       Объявляет — const FKSphylElem* CapsuleElem2 = static_cast<const FKSphylElem*>(TargetShapeElem);
60       Записывает в Dist значение CalcSphereCapsuleShapeDelta(OutDeltaDir, GoalShapeTfm, SphereElem1, TargetShapeTfm, CapsuleElem2)
62     Выходит из ближайшего цикла или switch — break;
73   Ветка EBodyIntersectPairType::BoxCapsule
75     Если (NeedInverse)
77       Объявляет — const FKBoxElem* BoxElem1 = static_cast<const FKBoxElem*>(TargetShapeElem);
78       Объявляет — const FKSphylElem* CapsuleElem2 = static_cast<const FKSphylElem*>(GoalShapeElem);
79       Записывает в Dist значение CalcBoxCapsuleShapeDelta(OutDeltaDir, TargetShapeTfm, BoxElem1, GoalShapeTfm, CapsuleElem2)
80       Обновляет OutDeltaDir операцией *= с -1
82     Иначе
84       Объявляет — const FKBoxElem* BoxElem1 = static_cast<const FKBoxElem*>(GoalShapeElem);
85       Объявляет — const FKSphylElem* CapsuleElem2 = static_cast<const FKSphylElem*>(TargetShapeElem);
86       Записывает в Dist значение CalcBoxCapsuleShapeDelta(OutDeltaDir, GoalShapeTfm, BoxElem1, TargetShapeTfm, CapsuleElem2)
88     Выходит из ближайшего цикла или switch — break;
91   Ветка EBodyIntersectPairType::CapsuleCapsule
93     Объявляет — const FKSphylElem* CapsuleElem1 = static_cast<const FKSphylElem*>(GoalShapeElem);
94     Объявляет — const FKSphylElem* CapsuleElem2 = static_cast<const FKSphylElem*>(TargetShapeElem);
95     Записывает в Dist значение CalcCapsuleCapsuleShapeDelta(OutDeltaDir, GoalShapeTfm, CapsuleElem1, TargetShapeTfm, CapsuleElem2)
96     Выходит из ближайшего цикла или switch — break;
99   Ветка default
101     Вызывает ensureMsgf(false, TEXT("Unexpected Intersection Pair Type: %d - %d"), static_cast<int>(GoalShapeType), static_cast<int>(TargetShapeType))
102     Записывает в Dist значение -1.0
106 Возвращает Dist
```

<a id="sym-213935"></a>

## FBodyIntersectUtils::CalcIntersectionPairDelta

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/PhysicsBodyHelpers.cpp, строка 109 · function

```
double FBodyIntersectUtils::CalcIntersectionPairDelta(const FTransform & GoalShapeTfm,const FKAggregateGeom * GoalAggGeom,const FTransform & TargetShapeTfm,const FKAggregateGeom * TargetAggGeom,FVector & OutDeltaDir)
```

AST · строки 109–142

```
111 Если (!GoalAggGeom || !TargetAggGeom)
113   Возвращает -1.0
116 Объявляет — double Dist = -1.0;
117 Объявляет — FVector Delta = FVector::ZeroVector;
118 Объявляет — FTransform UpdateTfm = GoalShapeTfm;
119 Объявляет — int32 NumGoalShapes = GoalAggGeom->GetElementCount();
120 Объявляет — int32 NumTargetShapes = TargetAggGeom->GetElementCount();
121 Цикл — for (int32 GoalShapeIdx = 0; GoalShapeIdx < NumGoalShapes; GoalShapeIdx++)
123   Объявляет — const FKShapeElem* GoalShapeElem = GoalAggGeom->GetElement(GoalShapeIdx);
124   Цикл — for (int32 TargetShapeIdx = 0; TargetShapeIdx < NumTargetShapes; TargetShapeIdx++)
126     Объявляет — const FKShapeElem* TargetShapeElem = TargetAggGeom->GetElement(TargetShapeIdx);
128     Объявляет — FVector PairDeltaDir = FVector::ZeroVector;
129     Объявляет — double PairDist = CalcIntersectionPairDelta(UpdateTfm, GoalShapeElem, TargetShapeTfm, TargetShapeElem, PairDeltaDir);
131     Если (PairDist > 0)
133       Обновляет Delta операцией += с PairDist*PairDeltaDir
134       Вызывает UpdateTfm.SetTranslation(GoalShapeTfm.GetTranslation() + Delta)
139 Записывает в Dist значение Delta.Size()
140 Записывает в OutDeltaDir значение (Dist > UE_SMALL_NUMBER) ? Delta / Dist : FVector::ZeroVector
141 Возвращает Dist
```

<a id="sym-213936"></a>

## FBodyIntersectUtils::SegmentDistToAABB

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/PhysicsBodyHelpers.cpp, строка 144 · function

```
double FBodyIntersectUtils::SegmentDistToAABB(const FVector & A1,const FVector & A2,const FVector & BoxMin,const FVector & BoxMax,FVector & OutSeg,FVector & OutBox)
```

AST · строки 144–203

```
150 Объявляет — FVector BestS = A1;
151 Объявляет — FVector BestB(FMath::Clamp<FVector::FReal>(A1.X, BoxMin.X, BoxMax.X), FMath::Clamp<FVector::FReal>(A1.Y, BoxMin.Y, BoxMax.Y), FMath::Clamp<FVector::FReal>(A1.Z, BoxMin.Z, BoxMax.Z));
152 Объявляет — double bestD2 = FVector::DistSquared(BestS, BestB);
154 Объявляет — auto Consider = [&](const FVector& S, const FVector& C) { const double d2 = FVector::DistSquared(S, C); if (d2 < bestD2) { bestD2 = d2; BestS = S; BestB = C; } };
160 Вызывает Consider(A2, FVector(FMath::Clamp<FVector::FReal>(A2.X, BoxMin.X, BoxMax.X), FMath::Clamp<FVector::FReal>(A2.Y, BoxMin.Y, BoxMax.Y), FMath::Clamp<FVector::FReal>(A2.Z, BoxMin.Z, BoxMax.Z)))
163 Объявляет — const FVector Center = 0.5f * (BoxMin + BoxMax);
164 Объявляет — const FVector P = FMath::ClosestPointOnSegment(Center, A1, A2);
165 Вызывает Consider(P, FVector(FMath::Clamp<FVector::FReal>(P.X, BoxMin.X, BoxMax.X), FMath::Clamp<FVector::FReal>(P.Y, BoxMin.Y, BoxMax.Y), FMath::Clamp<FVector::FReal>(P.Z, BoxMin.Z, BoxMax.Z)))
168 Объявляет — const FVector A1A2 = A2 - A1;
169 Объявляет — auto ConsiderFace = [&](int axis, double value) { const double dir = (axis==0? A1A2.X : axis==1? A1A2.Y : A1A2.Z); if (FMath::IsNearlyZero(dir)) { return; } const double a0 = (axis==0? A1.X : axis==1? A1.Y : A1.Z); const double t = (value - a0) / dir; if (t < 0.0 || t > 1.0) { return; } FVector S = A1 + t * A1A2; // check other two axes in range int u=(axis+1)%3, v=(axis+2)%3; auto Get=[&](const FVector& V,int k)->double{ return k==0?V.X:k==1?V.Y:V.Z; }; if ( Get(S,u) >= Get(BoxMin,u) && Get(S,u) <= Get(BoxMax,u) && Get(S,v) >= Get(BoxMin,v) && Get(S,v) <= Get(BoxMax,v) ) { FVector C = S; if (axis==0) C.X = value; else if (axis==1) C.Y = value; else C.Z = value; Consider(S, C); } };
195 Вызывает ConsiderFace(0, BoxMin.X)
195 Вызывает ConsiderFace(0, BoxMax.X)
196 Вызывает ConsiderFace(1, BoxMin.Y)
196 Вызывает ConsiderFace(1, BoxMax.Y)
197 Вызывает ConsiderFace(2, BoxMin.Z)
197 Вызывает ConsiderFace(2, BoxMax.Z)
199 Записывает в OutSeg значение BestS
200 Записывает в OutBox значение BestB
202 Возвращает FMath::Sqrt(bestD2)
```

<a id="sym-213937"></a>

## FBodyIntersectUtils::SegmentDistToAABB::__anon7e490f400102

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/PhysicsBodyHelpers.cpp, строка 154 · function

```
FBodyIntersectUtils::SegmentDistToAABB::__anon7e490f400102(const FVector& S, const FVector& C)
```

Лямбда AST · строки 154–157

```
154 Захват лямбды — [&]
155 Объявляет — const double d2 = FVector::DistSquared(S, C);
156 Если (d2 < bestD2)
156   Записывает в bestD2 значение d2
156   Записывает в BestS значение S
156   Записывает в BestB значение C
```

<a id="sym-213938"></a>

## FBodyIntersectUtils::SegmentDistToAABB::__anon7e490f400202

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/PhysicsBodyHelpers.cpp, строка 169 · function

```
FBodyIntersectUtils::SegmentDistToAABB::__anon7e490f400202(int axis, double value)
```

Лямбда AST · строки 169–194

```
169 Захват лямбды — [&]
170 Объявляет — const double dir = (axis==0? A1A2.X : axis==1? A1A2.Y : A1A2.Z);
171 Если (FMath::IsNearlyZero(dir))
173   Завершает вызов без значения
175 Объявляет — const double a0 = (axis==0? A1.X : axis==1? A1.Y : A1.Z);
176 Объявляет — const double t = (value - a0) / dir;
177 Если (t < 0.0 || t > 1.0)
179   Завершает вызов без значения
181 Объявляет — FVector S = A1 + t * A1A2;
183 Объявляет — int u=(axis+1)%3, v=(axis+2)%3;
184 Объявляет — auto Get=[&](const FVector& V,int k)->double{ return k==0?V.X:k==1?V.Y:V.Z; };
185 Если ( Get(S,u) >= Get(BoxMin,u) && Get(S,u) <= Get(BoxMax,u) && Get(S,v) >= Get(BoxMin,v) && Get(S,v) <= Get(BoxMax,v) )
188   Объявляет — FVector C = S;
189   Если (axis==0)
189     Записывает в C.X значение value
190   Иначе
190     Если (axis==1)
190       Записывает в C.Y значение value
191     Иначе
191       Записывает в C.Z значение value
192   Вызывает Consider(S, C)
```

<a id="sym-213939"></a>

## FBodyIntersectUtils::SegmentDistToAABB::__anon7e490f400202::__anon7e490f400302

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/PhysicsBodyHelpers.cpp, строка 184 · function

```
double FBodyIntersectUtils::SegmentDistToAABB::__anon7e490f400202::__anon7e490f400302(const FVector& V,int k)
```

Лямбда AST · строки 184–184

```
184 Захват лямбды — [&]
184 Возвращает k==0?V.X:k==1?V.Y:V.Z
```

<a id="sym-213940"></a>

## FBodyIntersectUtils::CalcSphereSphereShapeDelta

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/PhysicsBodyHelpers.cpp, строка 205 · function

```
double FBodyIntersectUtils::CalcSphereSphereShapeDelta(FVector & OutDeltaDir,const FTransform & ShapeTfm1,const FKSphereElem * ShapeElem1,const FTransform & ShapeTfm2,const FKSphereElem * ShapeElem2)
```

AST · строки 205–218

```
207 Объявляет — const double SphereRadius1 = ShapeTfm1.GetScale3D().GetAbsMin() * ShapeElem1->Radius;
208 Объявляет — const FVector WorldCenter1 = ShapeTfm1.TransformPositionNoScale(ShapeElem1->Center);
209 Объявляет — const double SphereRadius2 = ShapeTfm2.GetScale3D().GetAbsMin() * ShapeElem2->Radius;
210 Объявляет — const FVector WorldCenter2 = ShapeTfm2.TransformPositionNoScale(ShapeElem2->Center);
212 Объявляет — const FVector Delta = WorldCenter2 - WorldCenter1;
213 Объявляет — const double DeltaLen = Delta.Size();
214 Объявляет — const double DistToEdge = SphereRadius2 + SphereRadius1 - DeltaLen;
216 Записывает в OutDeltaDir значение (DeltaLen > UE_SMALL_NUMBER) ? - Delta / DeltaLen : FVector::ZeroVector
217 Возвращает DistToEdge
```

<a id="sym-213941"></a>

## FBodyIntersectUtils::CalcSphereBoxShapeDelta

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/PhysicsBodyHelpers.cpp, строка 220 · function

```
double FBodyIntersectUtils::CalcSphereBoxShapeDelta(FVector & OutDeltaDir,const FTransform & ShapeTfm1,const FKSphereElem * ShapeElem1,const FTransform & ShapeTfm2,const FKBoxElem * ShapeElem2)
```

AST · строки 220–264

```
222 Объявляет — const double SphereRadius1 = ShapeTfm1.GetScale3D().GetAbsMin() * ShapeElem1->Radius;
223 Объявляет — const FVector WorldCenter1 = ShapeTfm1.TransformPositionNoScale(ShapeElem1->Center);
225 Объявляет — FTransform ShapeTfm2NoScale = ShapeTfm2;
226 Вызывает ShapeTfm2NoScale.RemoveScaling()
227 Объявляет — const FTransform LocalToWorldTM2 = ShapeElem2->GetTransform() * ShapeTfm2NoScale;
228 Объявляет — const FVector SphereBoxWorldCenter2 = LocalToWorldTM2.InverseTransformPositionNoScale(WorldCenter1);
229 Объявляет — const FVector HalfBoxXYZ = 0.5 * FVector(ShapeElem2->X, ShapeElem2->Y, ShapeElem2->Z) * ShapeTfm2.GetScale3D();
231 Объявляет — const FVector ClosestLocalPosition(FMath::Clamp<FVector::FReal>(SphereBoxWorldCenter2.X, -HalfBoxXYZ.X, HalfBoxXYZ.X), FMath::Clamp<FVector::FReal>(SphereBoxWorldCenter2.Y, -HalfBoxXYZ.Y, HalfBoxXYZ.Y), FMath::Clamp<double>(SphereBoxWorldCenter2.Z, -HalfBoxXYZ.Z, HalfBoxXYZ.Z));
232 Объявляет — double DistToEdge = UE_BIG_NUMBER;
233 Если (ClosestLocalPosition == SphereBoxWorldCenter2)
235   Объявляет — const FVector DistBoxMax = HalfBoxXYZ - SphereBoxWorldCenter2;
236   Объявляет — const FVector DistBoxMin = HalfBoxXYZ + SphereBoxWorldCenter2;
237   Цикл — for (int i = 0; i < 3; i++)
239     Если (DistToEdge > DistBoxMax[i])
241       Записывает в DistToEdge значение DistBoxMax[i]
242       Записывает в OutDeltaDir значение FVector::ZeroVector
243       Записывает в OutDeltaDir[i] значение 1
245     Если (DistToEdge > DistBoxMin[i])
247       Записывает в DistToEdge значение DistBoxMin[i]
248       Записывает в OutDeltaDir значение FVector::ZeroVector
249       Записывает в OutDeltaDir[i] значение -1
252   Обновляет DistToEdge операцией += с SphereRadius1
254 Иначе
256   Объявляет — const FVector Delta = SphereBoxWorldCenter2-ClosestLocalPosition;
257   Объявляет — const double DeltaLen = Delta.Size();
258   Записывает в DistToEdge значение SphereRadius1 - DeltaLen
259   Записывает в OutDeltaDir значение Delta / DeltaLen
262 Записывает в OutDeltaDir значение LocalToWorldTM2.TransformVectorNoScale(OutDeltaDir)
263 Возвращает DistToEdge
```

<a id="sym-213942"></a>

## FBodyIntersectUtils::CalcSphereCapsuleShapeDelta

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/PhysicsBodyHelpers.cpp, строка 266 · function

```
double FBodyIntersectUtils::CalcSphereCapsuleShapeDelta(FVector & OutDeltaDir,const FTransform & ShapeTfm1,const FKSphereElem * ShapeElem1,const FTransform & ShapeTfm2,const FKSphylElem * ShapeElem2)
```

AST · строки 266–288

```
268 Объявляет — const double SphereRadius1 = ShapeTfm1.GetScale3D().GetAbsMin() * ShapeElem1->Radius;
270 Объявляет — FTransform ShapeTfm2NoScale = ShapeTfm2;
271 Вызывает ShapeTfm2NoScale.RemoveScaling()
272 Объявляет — const FTransform LocalToWorldTM2 = ShapeElem2->GetTransform() * ShapeTfm2NoScale;
273 Объявляет — const FVector Scale3DAbs2 = ShapeTfm2.GetScale3D().GetAbs();
274 Объявляет — const double CapsuleRadius2 = ShapeElem2->GetScaledRadius(Scale3DAbs2);
275 Объявляет — const double CapsuleHalfLen2 = 0.5f * ShapeElem2->GetScaledCylinderLength(Scale3DAbs2);
277 Объявляет — const FVector A1 = ShapeTfm1.TransformPositionNoScale(FVector(ShapeElem1->Center));
278 Объявляет — const FVector B1 = LocalToWorldTM2.TransformPositionNoScale(FVector(0.f, 0.f, CapsuleHalfLen2));
279 Объявляет — const FVector B2 = LocalToWorldTM2.TransformPositionNoScale(FVector(0.f, 0.f, -CapsuleHalfLen2));
280 Объявляет — const FVector P2 = FMath::ClosestPointOnSegment(A1, B1, B2);
282 Объявляет — const FVector Delta = P2 - A1;
283 Объявляет — const double DeltaLen = Delta.Size();
284 Объявляет — const double DistToEdge = CapsuleRadius2 + SphereRadius1 - DeltaLen;
286 Записывает в OutDeltaDir значение (DeltaLen > UE_SMALL_NUMBER) ? - Delta / DeltaLen : FVector::ZeroVector
287 Возвращает DistToEdge
```

<a id="sym-213943"></a>

## FBodyIntersectUtils::CalcBoxBoxShapeDelta

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/PhysicsBodyHelpers.cpp, строка 290 · function

```
double FBodyIntersectUtils::CalcBoxBoxShapeDelta(FVector & OutDeltaDir,const FTransform & ShapeTfm1,const FKBoxElem * ShapeElem1,const FTransform & ShapeTfm2,const FKBoxElem * ShapeElem2)
```

AST · строки 290–295

```
293 Записывает в OutDeltaDir значение FVector::ZeroVector
294 Возвращает 0
```

<a id="sym-213944"></a>

## FBodyIntersectUtils::CalcBoxCapsuleShapeDelta

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/PhysicsBodyHelpers.cpp, строка 297 · function

```
double FBodyIntersectUtils::CalcBoxCapsuleShapeDelta(FVector & OutDeltaDir,const FTransform & ShapeTfm1,const FKBoxElem * ShapeElem1,const FTransform & ShapeTfm2,const FKSphylElem * ShapeElem2)
```

AST · строки 297–377

```
299 Объявляет — FTransform ShapeTfm1NoScale = ShapeTfm1;
300 Вызывает ShapeTfm1NoScale.RemoveScaling()
301 Объявляет — const FTransform LocalToWorldTM1 = ShapeElem1->GetTransform() * ShapeTfm1NoScale;
302 Объявляет — const FVector HalfBoxXYZ1 = 0.5 * FVector(ShapeElem1->X, ShapeElem1->Y, ShapeElem1->Z) * ShapeTfm1.GetScale3D();
304 Объявляет — FTransform ShapeTfm2NoScale = ShapeTfm2;
305 Вызывает ShapeTfm2NoScale.RemoveScaling()
306 Объявляет — const FTransform LocalToWorldTM2 = ShapeElem2->GetTransform() * ShapeTfm2NoScale;
307 Объявляет — const FVector Scale3DAbs2 = ShapeTfm2.GetScale3D().GetAbs();
308 Объявляет — const double CapsuleRadius2 = ShapeElem2->GetScaledRadius(Scale3DAbs2);
309 Объявляет — const double CapsuleHalfLen2 = 0.5 * ShapeElem2->GetScaledCylinderLength(Scale3DAbs2);
311 Объявляет — const FVector A1 = LocalToWorldTM1.InverseTransformPositionNoScale(LocalToWorldTM2.TransformPositionNoScale(FVector(0.f, 0.f, CapsuleHalfLen2)));
312 Объявляет — const FVector A2 = LocalToWorldTM1.InverseTransformPositionNoScale(LocalToWorldTM2.TransformPositionNoScale(FVector(0.f, 0.f, -CapsuleHalfLen2)));
314 Объявляет — FVector PSeg, PBox;
315 Объявляет — double Dist = SegmentDistToAABB(A1, A2, -HalfBoxXYZ1, HalfBoxXYZ1, PSeg, PBox);
316 Если (Dist >= CapsuleRadius2)
318   Возвращает 0.
321 Если (Dist > UE_SMALL_NUMBER)
323   Записывает в OutDeltaDir значение LocalToWorldTM1.TransformVectorNoScale((PBox-PSeg)/Dist)
324   Возвращает CapsuleRadius2-Dist
328 Объявляет — const FVector Mid = 0.5f * (A1 + A2);
329 Объявляет — const FVector absM(FMath::Abs(Mid.X), FMath::Abs(Mid.Y), FMath::Abs(Mid.Z));
330 Объявляет — const FVector clear(HalfBoxXYZ1.X - absM.X, HalfBoxXYZ1.Y - absM.Y, HalfBoxXYZ1.Z - absM.Z);
334 Объявляет — double PushX = CapsuleRadius2 - clear.X;
335 Объявляет — double PushY = CapsuleRadius2 - clear.Y;
336 Объявляет — double PushZ = CapsuleRadius2 - clear.Z;
339 Объявляет — int Axis = -1;
340 Объявляет — double DistToEdge = 0;
342 Если (PushX > DistToEdge)
344   Записывает в DistToEdge значение PushX
345   Записывает в Axis значение 0
347 Если (PushY > DistToEdge)
349   Записывает в DistToEdge значение PushY
350   Записывает в Axis значение 1
352 Если (PushZ > DistToEdge)
354   Записывает в DistToEdge значение PushZ
355   Записывает в Axis значение 2
358 Объявляет — FVector DeltaDir = FVector::ZeroVector;
359 Если (Axis >= 0 && DistToEdge > 0.f)
361   Если (Axis == 0)
363     Записывает в DeltaDir значение FVector( (Mid.X >= 0 ? 1 : -1), 0, 0 )
365   Иначе
365     Если (Axis == 1)
367       Записывает в DeltaDir значение FVector( 0, (Mid.Y >= 0 ? 1 : -1), 0 )
369     Иначе
371       Записывает в DeltaDir значение FVector( 0, 0, (Mid.Z >= 0 ? 1 : -1) )
375 Записывает в OutDeltaDir значение LocalToWorldTM1.TransformVectorNoScale(DeltaDir)
376 Возвращает DistToEdge
```

<a id="sym-213945"></a>

## FBodyIntersectUtils::CalcCapsuleCapsuleShapeDelta

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/PhysicsBodyHelpers.cpp, строка 379 · function

```
double FBodyIntersectUtils::CalcCapsuleCapsuleShapeDelta(FVector & OutDeltaDir,const FTransform & ShapeTfm1,const FKSphylElem * ShapeElem1,const FTransform & ShapeTfm2,const FKSphylElem * ShapeElem2)
```

AST · строки 379–408

```
381 Объявляет — FTransform ShapeTfm1NoScale = ShapeTfm1;
382 Вызывает ShapeTfm1NoScale.RemoveScaling()
383 Объявляет — const FTransform LocalToWorldTM1 = ShapeElem1->GetTransform() * ShapeTfm1NoScale;
384 Объявляет — const FVector Scale3DAbs1 = ShapeTfm1.GetScale3D().GetAbs();
385 Объявляет — const double CapsuleRadius1 = ShapeElem1->GetScaledRadius(Scale3DAbs1);
386 Объявляет — const double CapsuleHalfLen1 = 0.5 * ShapeElem1->GetScaledCylinderLength(Scale3DAbs1);
388 Объявляет — FTransform ShapeTfm2NoScale = ShapeTfm2;
389 Вызывает ShapeTfm2NoScale.RemoveScaling()
390 Объявляет — const FTransform LocalToWorldTM2 = ShapeElem2->GetTransform() * ShapeTfm2NoScale;
391 Объявляет — const FVector Scale3DAbs2 = ShapeTfm2.GetScale3D().GetAbs();
392 Объявляет — const double CapsuleRadius2 = ShapeElem2->GetScaledRadius(Scale3DAbs2);
393 Объявляет — const double CapsuleHalfLen2 = 0.5 * ShapeElem2->GetScaledCylinderLength(Scale3DAbs2);
395 Объявляет — const FVector A1 = LocalToWorldTM1.TransformPositionNoScale(FVector(0.f, 0.f, CapsuleHalfLen1));
396 Объявляет — const FVector A2 = LocalToWorldTM1.TransformPositionNoScale(FVector(0.f, 0.f, -CapsuleHalfLen1));
397 Объявляет — const FVector B1 = LocalToWorldTM2.TransformPositionNoScale(FVector(0.f, 0.f, CapsuleHalfLen2));
398 Объявляет — const FVector B2 = LocalToWorldTM2.TransformPositionNoScale(FVector(0.f, 0.f, -CapsuleHalfLen2));
399 Объявляет — FVector P1, P2;
400 Вызывает FMath::SegmentDistToSegmentSafe(A1, A2, B1, B2, P1, P2)
402 Объявляет — const FVector Delta = P2 - P1;
403 Объявляет — const double DeltaLen = Delta.Size();
404 Объявляет — const double DistToEdge = CapsuleRadius1 + CapsuleRadius2 - DeltaLen;
406 Записывает в OutDeltaDir значение (DeltaLen > UE_SMALL_NUMBER) ? - Delta / DeltaLen : FVector::ZeroVector
407 Возвращает DistToEdge
```

<a id="sym-213946"></a>

## FBodyIntersectUtils::CalcBodyIntersectPairType

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/PhysicsBodyHelpers.cpp, строка 410 · function

```
EBodyIntersectPairType FBodyIntersectUtils::CalcBodyIntersectPairType(const FKShapeElem * ShapeElem1,const FKShapeElem * ShapeElem2,bool & NeedInverse)
```

AST · строки 410–427

```
412 Объявляет — uint8 TypeIndex1 = static_cast<uint8>(ShapeElem1->GetShapeType());
413 Объявляет — uint8 TypeIndex2 = static_cast<uint8>(ShapeElem2->GetShapeType());
414 Записывает в NeedInverse значение TypeIndex1 > TypeIndex2
416 Если (NeedInverse)
418   Записывает в TypeIndex1 значение static_cast<uint8>(ShapeElem2->GetShapeType())
419   Записывает в TypeIndex2 значение static_cast<uint8>(ShapeElem1->GetShapeType())
421 Объявляет — uint8 PairTypeIndex = TypeIndex2 * (TypeIndex2 + 1) / 2 + TypeIndex1;
422 Если (PairTypeIndex < static_cast<uint8>(EBodyIntersectPairType::Unknown))
424   Возвращает static_cast<EBodyIntersectPairType>(PairTypeIndex)
426 Возвращает EBodyIntersectPairType::Unknown
```

<a id="sym-213947"></a>

## FPhysShapeUtils::CalcShapeSmallRadius

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/PhysicsBodyHelpers.cpp, строка 429 · function

```
double FPhysShapeUtils::CalcShapeSmallRadius(const FKShapeElem * ShapeElem)
```

AST · строки 429–467

```
432 Объявляет — const double DefaultRadius = 1.0;
433 Если (!ShapeElem)
435   Возвращает DefaultRadius
438 Выбор ветви — switch (ShapeElem->GetShapeType())
440   Ветка EAggCollisionShape::Sphere
442     Объявляет — const FKSphereElem* SphereElem = static_cast<const FKSphereElem*>(ShapeElem);
443     Возвращает SphereElem->Radius
446   Ветка EAggCollisionShape::Sphyl
448     Объявляет — const FKSphylElem* CapsuleElem = static_cast<const FKSphylElem*>(ShapeElem);
449     Возвращает CapsuleElem->Radius
451   Ветка EAggCollisionShape::Box
453     Объявляет — const FKBoxElem* BoxElem = static_cast<const FKBoxElem*>(ShapeElem);
454     Возвращает 0.5 * FMath::Min(FMath::Min(BoxElem->X, BoxElem->Y), BoxElem->Z)
462   Ветка default
464     Возвращает DefaultRadius
```

<a id="sym-213948"></a>

## FPhysShapeUtils::CalcShapeAvgRadius

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/PhysicsBodyHelpers.cpp, строка 469 · function

```
double FPhysShapeUtils::CalcShapeAvgRadius(const FKShapeElem * ShapeElem)
```

AST · строки 469–496

```
471 Объявляет — const double DefaultRadius = 0.0;
472 Если (!ShapeElem)
474   Возвращает DefaultRadius
477 Выбор ветви — switch (ShapeElem->GetShapeType())
479   Ветка EAggCollisionShape::Sphere
481     Объявляет — const FKSphereElem* SphereElem = static_cast<const FKSphereElem*>(ShapeElem);
482     Возвращает SphereElem->Radius
485   Ветка EAggCollisionShape::Sphyl
487     Объявляет — const FKSphylElem* CapsuleElem = static_cast<const FKSphylElem*>(ShapeElem);
488     Возвращает CapsuleElem->Radius + 0.25*CapsuleElem->Length
491   Ветка default
493     Возвращает 0.0
```

<a id="sym-213949"></a>

## FPhysShapeUtils::FindBodyShape

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/PhysicsBodyHelpers.cpp, строка 498 · function

```
const FKShapeElem * FPhysShapeUtils::FindBodyShape(const UPhysicsAsset * PhysAsset,FName BoneName)
```

AST · строки 498–507

```
500 Объявляет — int32 BodyIdx = PhysAsset->FindBodyIndex(BoneName);
501 Если (BodyIdx == INDEX_NONE)
503   Вызывает UE_LOGF(LogAnimation, Warning, "No body index found: %ls", *BoneName.ToString())
504   Возвращает nullptr
506 Возвращает PhysAsset->SkeletalBodySetups[BodyIdx]->AggGeom.GetElement(0)
```

<a id="sym-213950"></a>

## FPhysShapeUtils::FindBodyAggGeom

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Private/PhysicsBodyHelpers.cpp, строка 509 · function

```
const FKAggregateGeom * FPhysShapeUtils::FindBodyAggGeom(const UPhysicsAsset * PhysAsset,FName BoneName)
```

AST · строки 509–518

```
511 Объявляет — int32 BodyIdx = PhysAsset->FindBodyIndex(BoneName);
512 Если (BodyIdx == INDEX_NONE)
514   Вызывает UE_LOGF(LogAnimation, Warning, "No body index found: %ls", *BoneName.ToString())
515   Возвращает nullptr
517 Возвращает &PhysAsset->SkeletalBodySetups[BodyIdx]->AggGeom
```

<a id="sym-213951"></a>

## FIKRetargetBodyIntersectIKOpSettings::GetControllerType

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/BodyIntersectIKOp.h, строка 112 · prototype

```
UE_API const UClass * FIKRetargetBodyIntersectIKOpSettings::GetControllerType() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213906)

<a id="sym-213952"></a>

## FIKRetargetBodyIntersectIKOpSettings::CopySettingsAtRuntime

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/BodyIntersectIKOp.h, строка 114 · prototype

```
UE_API void FIKRetargetBodyIntersectIKOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

[Разбор связанной реализации](symbols-0214.md#sym-213907)

<a id="sym-213953"></a>

## FPoleVectorChainIntersector::Initialize

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/BodyIntersectIKOp.h, строка 149 · prototype

```
void FPoleVectorChainIntersector::Initialize(const FIKRetargetBodyIntersectIKOpSettings * InSettings,const TArray<int32> & InBodySettingsIdx,const FResolvedBoneChain * InTargetChain,const FTargetSkeleton & InTargetSkeleton)
```

[Разбор связанной реализации](symbols-0214.md#sym-213911)

<a id="sym-213954"></a>

## FPoleVectorChainIntersector::ApplyIntersectRotation

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/BodyIntersectIKOp.h, строка 155 · prototype

```
void FPoleVectorChainIntersector::ApplyIntersectRotation(const FRetargetSkeleton & TargetSkeleton,TArray<FTransform> & OutTargetGlobalPose,FDebugBodyIntersectDrawInfo & DebugInfo) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213912)

<a id="sym-213955"></a>

## FPoleVectorChainIntersector::GetIntersectDelta

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/BodyIntersectIKOp.h, строка 160 · prototype

```
FVector FPoleVectorChainIntersector::GetIntersectDelta(const FTransform & PoleTfm,FKSphereElem * PoleSphere,const TArray<FTransform> & TargetGlobalPose,FDebugBodyIntersectDrawInfo & DebugInfo) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213913)

<a id="sym-213956"></a>

## FPoleVectorChainIntersector::CalculatePoleVector

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/BodyIntersectIKOp.h, строка 166 · prototype

```
FVector FPoleVectorChainIntersector::CalculatePoleVector(const EAxis::Type & PoleAxis,const TArray<int32> & BoneIndices,const TArray<FTransform> & GlobalPose) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213914)

<a id="sym-213957"></a>

## FPoleVectorChainIntersector::GetChainAxisNormalized

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/BodyIntersectIKOp.h, строка 171 · prototype

```
FVector FPoleVectorChainIntersector::GetChainAxisNormalized(const TArray<int32> & BoneIndices,const TArray<FTransform> & GlobalPose) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213915)

<a id="sym-213958"></a>

## FIKRetargetBodyIntersectIKOp::Initialize

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/BodyIntersectIKOp.h, строка 192 · prototype

```
UE_API bool FIKRetargetBodyIntersectIKOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog)
```

[Разбор связанной реализации](symbols-0214.md#sym-213908)

<a id="sym-213959"></a>

## FIKRetargetBodyIntersectIKOp::Run

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/BodyIntersectIKOp.h, строка 199 · prototype

```
UE_API void FIKRetargetBodyIntersectIKOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0214.md#sym-213909)

<a id="sym-213960"></a>

## FIKRetargetBodyIntersectIKOp::RunAfterParent

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/BodyIntersectIKOp.h, строка 205 · prototype

```
UE_API void FIKRetargetBodyIntersectIKOp::RunAfterParent(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

[Разбор связанной реализации](symbols-0214.md#sym-213910)

<a id="sym-213961"></a>

## FIKRetargetBodyIntersectIKOp::OnAddedToStack

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/BodyIntersectIKOp.h, строка 211 · prototype

```
UE_API void FIKRetargetBodyIntersectIKOp::OnAddedToStack(const UIKRetargeter * InRetargetAsset,const FIKRetargetOpBase * InParentOp)
```

[Разбор связанной реализации](symbols-0214.md#sym-213922)

<a id="sym-213962"></a>

## FIKRetargetBodyIntersectIKOp::GetSettings

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/BodyIntersectIKOp.h, строка 213 · prototype

```
UE_API FIKRetargetOpSettingsBase * FIKRetargetBodyIntersectIKOp::GetSettings()
```

[Разбор связанной реализации](symbols-0214.md#sym-213923)

<a id="sym-213963"></a>

## FIKRetargetBodyIntersectIKOp::GetSettingsType

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/BodyIntersectIKOp.h, строка 215 · prototype

```
UE_API const UScriptStruct * FIKRetargetBodyIntersectIKOp::GetSettingsType() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213924)

<a id="sym-213964"></a>

## FIKRetargetBodyIntersectIKOp::GetType

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/BodyIntersectIKOp.h, строка 217 · prototype

```
UE_API const UScriptStruct * FIKRetargetBodyIntersectIKOp::GetType() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213925)

<a id="sym-213965"></a>

## FIKRetargetBodyIntersectIKOp::GetParentOpType

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/BodyIntersectIKOp.h, строка 219 · prototype

```
UE_API const UScriptStruct * FIKRetargetBodyIntersectIKOp::GetParentOpType() const
```

[Разбор связанной реализации](symbols-0214.md#sym-213926)

<a id="sym-213966"></a>

## FIKRetargetBodyIntersectIKOp::InitPoleVectorIntersectors

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/BodyIntersectIKOp.h, строка 233 · prototype

```
void FIKRetargetBodyIntersectIKOp::InitPoleVectorIntersectors(const TArray<FResolvedBoneChain> & TargetChains,const FTargetSkeleton & InTargetSkeleton)
```

[Разбор связанной реализации](symbols-0214.md#sym-213918)

<a id="sym-213967"></a>

## FIKRetargetBodyIntersectIKOp::GetTotalIntersectDelta

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/BodyIntersectIKOp.h, строка 235 · prototype

```
FVector FIKRetargetBodyIntersectIKOp::GetTotalIntersectDelta(int32 CollisionProxyIndex,const FKShapeElem * IntersectShape,const FTransform & IntersectTfm,const TArray<FTransform> & TargetGlobalPose,const FTargetSkeleton & TargetSkeleton,FDebugBodyIntersectDrawInfo & DebugInfo)
```

[Разбор связанной реализации](symbols-0214.md#sym-213919)

<a id="sym-213968"></a>

## FIKRetargetBodyIntersectIKOp::UpdatePropMoves

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/BodyIntersectIKOp.h, строка 243 · prototype

```
void FIKRetargetBodyIntersectIKOp::UpdatePropMoves(FName PropLinkBone,int32 IntersectIndex)
```

[Разбор связанной реализации](symbols-0214.md#sym-213920)

<a id="sym-213969"></a>

## FIKRetargetBodyIntersectIKOp::GoalLocBlendCompSpace

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/BodyIntersectIKOp.h, строка 245 · prototype

```
FVector FIKRetargetBodyIntersectIKOp::GoalLocBlendCompSpace(const FIKRigGoal * Goal,const FTransform & BoneTfm) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213916)

<a id="sym-213970"></a>

## FIKRetargetBodyIntersectIKOp::SetGoalPosFromCompSpace

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/BodyIntersectIKOp.h, строка 246 · prototype

```
void FIKRetargetBodyIntersectIKOp::SetGoalPosFromCompSpace(FIKRigGoal * Goal,const FTransform & BoneTfm,const FVector & CompSpaceLoc) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213917)

<a id="sym-213971"></a>

## FIKRetargetBodyIntersectIKOp::DebugDraw

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/BodyIntersectIKOp.h, строка 250 · prototype

```
UE_API void FIKRetargetBodyIntersectIKOp::DebugDraw(FPrimitiveDrawInterface * InPDI,const FTransform & InSourceTransform,const FTransform & InComponentTransform,const double InComponentScale,const FIKRetargetDebugDrawState & InEditorState) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213927)

<a id="sym-213972"></a>

## FIKRetargetBodyIntersectIKOp::HasDebugDrawing

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/BodyIntersectIKOp.h, строка 257 · function

```
bool FIKRetargetBodyIntersectIKOp::HasDebugDrawing()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 257–257

```
257 Возвращает true
```

<a id="sym-213973"></a>

## FIKRetargetBodyIntersectIKOp::DebugDrawPhysBody

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/BodyIntersectIKOp.h, строка 260 · prototype

```
void FIKRetargetBodyIntersectIKOp::DebugDrawPhysBody(FPrimitiveDrawInterface * InPDI,const FTransform & ParentTransform,const FVector & Scale,const FKShapeElem * ShapeElem,const FLinearColor & Color) const
```

[Разбор связанной реализации](symbols-0214.md#sym-213928)

<a id="sym-213974"></a>

## FIKRetargetBodyIntersectIKOp::ResetDebugInfo

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/BodyIntersectIKOp.h, строка 262 · prototype

```
void FIKRetargetBodyIntersectIKOp::ResetDebugInfo()
```

[Разбор связанной реализации](symbols-0214.md#sym-213929)

<a id="sym-213975"></a>

## FIKRetargetBodyIntersectIKOp::CopyShape

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/BodyIntersectIKOp.h, строка 264 · prototype

```
FKShapeElem * FIKRetargetBodyIntersectIKOp::CopyShape(FKShapeElem * InShape)
```

Реализация для этой записи пока не установлена.

<a id="sym-213976"></a>

## UIKRetargetBodyIntersectController::GetSettings

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/BodyIntersectIKOp.h, строка 302 · prototype

```
UE_API FIKRetargetBodyIntersectIKOpSettings UIKRetargetBodyIntersectController::GetSettings()
```

[Разбор связанной реализации](symbols-0214.md#sym-213930)

Комментарий исходника

```
Get the current op settings as a struct.
@return FIKRetargetBodyIntersectIKOp struct with the current settings used by the op.
```

<a id="sym-213977"></a>

## UIKRetargetBodyIntersectController::SetSettings

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/BodyIntersectIKOp.h, строка 307 · prototype

```
UE_API void UIKRetargetBodyIntersectController::SetSettings(FIKRetargetBodyIntersectIKOpSettings InSettings)
```

[Разбор связанной реализации](symbols-0214.md#sym-213931)

Комментарий исходника

```
Set the solver settings. Input is a custom struct type for this solver.
@param InSettings a FIKRetargetBodyIntersectIKOp struct containing all the settings to apply to this op
```

<a id="sym-213978"></a>

## FBodyIntersectIKOpModule::StartupModule

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/BodyIntersectIKOpModule.h, строка 12 · prototype

```
void FBodyIntersectIKOpModule::StartupModule()
```

[Разбор связанной реализации](symbols-0214.md#sym-213932)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-213979"></a>

## FBodyIntersectIKOpModule::ShutdownModule

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/BodyIntersectIKOpModule.h, строка 13 · prototype

```
void FBodyIntersectIKOpModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0214.md#sym-213933)

<a id="sym-213980"></a>

## FBodyIntersectUtils::CalcIntersectionPairDelta

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/PhysicsBodyHelpers.h, строка 37 · prototype

```
double FBodyIntersectUtils::CalcIntersectionPairDelta(const FTransform & GoalShapeTfm,const FKShapeElem * GoalShapeElem,const FTransform & TargetShapeTfm,const FKShapeElem * TargetShapeElem,FVector & OutDeltaDir)
```

[Разбор связанной реализации](symbols-0214.md#sym-213934)

<a id="sym-213981"></a>

## FBodyIntersectUtils::CalcIntersectionPairDelta

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/PhysicsBodyHelpers.h, строка 38 · prototype

```
double FBodyIntersectUtils::CalcIntersectionPairDelta(const FTransform & GoalShapeTfm,const FKAggregateGeom * GoalAggGeom,const FTransform & TargetShapeTfm,const FKAggregateGeom * TargetAggGeom,FVector & OutDeltaDir)
```

[Разбор связанной реализации](symbols-0214.md#sym-213935)

<a id="sym-213982"></a>

## FBodyIntersectUtils::CalcBodyIntersectPairType

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/PhysicsBodyHelpers.h, строка 40 · prototype

```
EBodyIntersectPairType FBodyIntersectUtils::CalcBodyIntersectPairType(const FKShapeElem * ShapeElem1,const FKShapeElem * ShapeElem2,bool & NeedInverse)
```

[Разбор связанной реализации](symbols-0214.md#sym-213946)

<a id="sym-213983"></a>

## FBodyIntersectUtils::CalcSphereSphereShapeDelta

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/PhysicsBodyHelpers.h, строка 42 · prototype

```
double FBodyIntersectUtils::CalcSphereSphereShapeDelta(FVector & OutDeltaDir,const FTransform & ShapeTfm1,const FKSphereElem * ShapeElem1,const FTransform & ShapeTfm2,const FKSphereElem * ShapeElem2)
```

[Разбор связанной реализации](symbols-0214.md#sym-213940)

<a id="sym-213984"></a>

## FBodyIntersectUtils::CalcSphereBoxShapeDelta

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/PhysicsBodyHelpers.h, строка 43 · prototype

```
double FBodyIntersectUtils::CalcSphereBoxShapeDelta(FVector & OutDeltaDir,const FTransform & ShapeTfm1,const FKSphereElem * ShapeElem1,const FTransform & ShapeTfm2,const FKBoxElem * ShapeElem2)
```

[Разбор связанной реализации](symbols-0214.md#sym-213941)

<a id="sym-213985"></a>

## FBodyIntersectUtils::CalcSphereCapsuleShapeDelta

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/PhysicsBodyHelpers.h, строка 44 · prototype

```
double FBodyIntersectUtils::CalcSphereCapsuleShapeDelta(FVector & OutDeltaDir,const FTransform & ShapeTfm1,const FKSphereElem * ShapeElem1,const FTransform & ShapeTfm2,const FKSphylElem * ShapeElem2)
```

[Разбор связанной реализации](symbols-0214.md#sym-213942)

<a id="sym-213986"></a>

## FBodyIntersectUtils::CalcBoxBoxShapeDelta

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/PhysicsBodyHelpers.h, строка 45 · prototype

```
double FBodyIntersectUtils::CalcBoxBoxShapeDelta(FVector & OutDeltaDir,const FTransform & ShapeTfm1,const FKBoxElem * ShapeElem1,const FTransform & ShapeTfm2,const FKBoxElem * ShapeElem2)
```

[Разбор связанной реализации](symbols-0214.md#sym-213943)

<a id="sym-213987"></a>

## FBodyIntersectUtils::CalcBoxCapsuleShapeDelta

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/PhysicsBodyHelpers.h, строка 46 · prototype

```
double FBodyIntersectUtils::CalcBoxCapsuleShapeDelta(FVector & OutDeltaDir,const FTransform & ShapeTfm1,const FKBoxElem * ShapeElem1,const FTransform & ShapeTfm2,const FKSphylElem * ShapeElem2)
```

[Разбор связанной реализации](symbols-0214.md#sym-213944)

<a id="sym-213988"></a>

## FBodyIntersectUtils::CalcCapsuleCapsuleShapeDelta

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/PhysicsBodyHelpers.h, строка 47 · prototype

```
double FBodyIntersectUtils::CalcCapsuleCapsuleShapeDelta(FVector & OutDeltaDir,const FTransform & ShapeTfm1,const FKSphylElem * ShapeElem1,const FTransform & ShapeTfm2,const FKSphylElem * ShapeElem2)
```

[Разбор связанной реализации](symbols-0214.md#sym-213945)

<a id="sym-213989"></a>

## FBodyIntersectUtils::SegmentDistToAABB

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/PhysicsBodyHelpers.h, строка 49 · prototype

```
double FBodyIntersectUtils::SegmentDistToAABB(const FVector & A,const FVector & B,const FVector & BoxMin,const FVector & BoxMax,FVector & OutSeg,FVector & OutBox)
```

[Разбор связанной реализации](symbols-0214.md#sym-213936)

<a id="sym-213990"></a>

## FPhysShapeUtils::CalcShapeSmallRadius

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/PhysicsBodyHelpers.h, строка 55 · prototype

```
double FPhysShapeUtils::CalcShapeSmallRadius(const FKShapeElem * ShapeElem)
```

[Разбор связанной реализации](symbols-0214.md#sym-213947)

<a id="sym-213991"></a>

## FPhysShapeUtils::CalcShapeAvgRadius

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/PhysicsBodyHelpers.h, строка 56 · prototype

```
double FPhysShapeUtils::CalcShapeAvgRadius(const FKShapeElem * ShapeElem)
```

[Разбор связанной реализации](symbols-0214.md#sym-213948)

<a id="sym-213992"></a>

## FPhysShapeUtils::FindBodyShape

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/PhysicsBodyHelpers.h, строка 58 · prototype

```
const FKShapeElem * FPhysShapeUtils::FindBodyShape(const UPhysicsAsset * PhysAsset,FName BoneName)
```

[Разбор связанной реализации](symbols-0214.md#sym-213949)

<a id="sym-213993"></a>

## FPhysShapeUtils::FindBodyAggGeom

Plugins/Experimental/Animation/RelativeIKOp/Source/BodyIntersectIKOp/Public/PhysicsBodyHelpers.h, строка 59 · prototype

```
const FKAggregateGeom * FPhysShapeUtils::FindBodyAggGeom(const UPhysicsAsset * PhysAsset,FName BoneName)
```

[Разбор связанной реализации](symbols-0214.md#sym-213950)

<a id="sym-213994"></a>

## FIKRetargetPreviewPropOpSettings::GetControllerType

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Private/PreviewPropOp.cpp, строка 29 · function

```
const UClass * FIKRetargetPreviewPropOpSettings::GetControllerType() const
```

Возвращает результат UIKRetargetPreviewPropController::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает UIKRetargetPreviewPropController::StaticClass()
```

<a id="sym-213995"></a>

## FIKRetargetPreviewPropOpSettings::CopySettingsAtRuntime

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Private/PreviewPropOp.cpp, строка 34 · function

```
void FIKRetargetPreviewPropOpSettings::CopySettingsAtRuntime(const FIKRetargetOpSettingsBase * InSettingsToCopyFrom)
```

AST · строки 34–42

```
36 Объявляет — static TArray<FName> PropertiesToIgnore = {"AttachMapping", "PreviewProps"};
37 Вызывает FIKRetargetOpBase::CopyStructProperties( FIKRetargetPreviewPropOpSettings::StaticStruct(), InSettingsToCopyFrom, this, PropertiesToIgnore)
```

<a id="sym-213996"></a>

## FIKRetargetPreviewPropOpSettings::GetSkeleton

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Private/PreviewPropOp.cpp, строка 45 · function

```
USkeleton * FIKRetargetPreviewPropOpSettings::GetSkeleton(const FName InPropertyName)
```

AST · строки 45–53

```
47 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FPreviewPropsData, SourceAttachBone))
49   Возвращает const_cast<USkeleton*>(SourceSkeletonAsset)
52 Возвращает nullptr
```

<a id="sym-213997"></a>

## FIKRetargetPreviewPropOp::Initialize

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Private/PreviewPropOp.cpp, строка 56 · function

```
bool FIKRetargetPreviewPropOp::Initialize(const FIKRetargetProcessor & InProcessor,const FRetargetSkeleton & InSourceSkeleton,const FTargetSkeleton & InTargetSkeleton,const FIKRetargetOpBase * InParentOp,FIKRigLogger & InLog)
```

AST · строки 56–127

```
63 Записывает в bIsInitialized значение false
64 Ветка препроцессора — #if WITH_EDITOR
65   Вызывает PropMeshData.Reset()
67   Если (Settings.PreviewProps.IsEmpty())
69     Возвращает false
72   Объявляет — TObjectPtr<UMaterialInterface> PropDefMaterialInterface = Settings.DebugMaterial;
73   Если (!PropDefMaterialInterface)
75     Записывает в PropDefMaterialInterface значение LoadObject<UMaterialInterface>(nullptr, TEXT("/Engine/EditorMaterials/Cloth/CameraLitDoubleSided.CameraLitDoubleSided"), nullptr, LOAD_None, nullptr)
78   Если (!PropDefMaterialInterface)
80     Возвращает false
83   Записывает в PropDefaultMaterial значение TStrongObjectPtr(UMaterialInstanceDynamic::Create(PropDefMaterialInterface, GetTransientPackage()))
84   Если (!PropDefaultMaterial)
86     Возвращает false
89   Цикл — for (int32 PropIdx = 0; PropIdx < Settings.PreviewProps.Num(); PropIdx++)
91     Объявляет — FPreviewPropsData& PreviewData = Settings.PreviewProps[PropIdx];
92     Если (!PreviewData.ShowProp)
94       Переходит к следующей итерации — continue;
97     Если ((!PreviewData.PropStaticMeshAsset && !PreviewData.PropSkeletalMeshAsset) || PreviewData.SourceAttachBone.BoneName == NAME_None)
99       Переходит к следующей итерации — continue;
102     Объявляет — int32 SourceAttachIdx = InSourceSkeleton.FindBoneIndexByName(PreviewData.SourceAttachBone.BoneName);
103     Если (SourceAttachIdx == INDEX_NONE)
105       Переходит к следующей итерации — continue;
108     Объявляет — FName TargetAttachBone = ApplyBoneMap(PreviewData.SourceAttachBone.BoneName);
109     Объявляет — int32 TargetAttachIdx = InTargetSkeleton.FindBoneIndexByName(TargetAttachBone);
111     Объявляет — FPropMeshData NewMesh;
112     Записывает в NewMesh.PropIdx значение PropIdx
113     Записывает в NewMesh.SourceAttachBoneIndex значение SourceAttachIdx
114     Записывает в NewMesh.TargetAttachBoneIndex значение TargetAttachIdx
115     Записывает в NewMesh.AttachTransform значение PreviewData.AttachTransform
117     Если (GetMeshVertTris(NewMesh, PreviewData))
119       Объявляет — FScopeLock ScopeLock(&DebugDataMutex);
120       Вызывает PropMeshData.Add(NewMesh)
124   Записывает в bIsInitialized значение !PropMeshData.IsEmpty()
126 Возвращает bIsInitialized
```

<a id="sym-213998"></a>

## FIKRetargetPreviewPropOp::Run

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Private/PreviewPropOp.cpp, строка 129 · function

```
void FIKRetargetPreviewPropOp::Run(FIKRetargetProcessor & InProcessor,const double InDeltaTime,const TArray<FTransform> & InSourceGlobalPose,TArray<FTransform> & OutTargetGlobalPose)
```

AST · строки 129–182

```
135 Ветка препроцессора — #if WITH_EDITOR
136   Если (!bIsInitialized)
138     Завершает вызов без значения
141   Объявляет — double SourceScale = InProcessor.GetSourceScaleFactor();
142   Объявляет — FTransform SourceScaleTfm{FQuat::Identity, FVector::ZeroVector, FVector(SourceScale)};
144   Объявляет — FScopeLock ScopeLock(&DebugDataMutex);
146   Вызывает DebugPropInfo.PropTfmInfo.Reset(PropMeshData.Num())
148   Перебор — for (FPropMeshData& PropMesh : PropMeshData)
150     Объявляет — FPropTfmInfo& PropInfo = DebugPropInfo.PropTfmInfo.AddDefaulted_GetRef();
152     Объявляет — FTransform SourceBoneTfm = InSourceGlobalPose[PropMesh.SourceAttachBoneIndex];
153     Записывает в PropInfo.SourceTfm значение PropMesh.AttachTransform * SourceScaleTfm * SourceBoneTfm
155     Записывает в PropInfo.bValidTargetTfm значение (PropMesh.TargetAttachBoneIndex != INDEX_NONE)
156     Если (PropInfo.bValidTargetTfm)
158       Объявляет — FTransform TargetBoneTfm = OutTargetGlobalPose[PropMesh.TargetAttachBoneIndex];
159       Записывает в PropInfo.TargetTfm значение PropMesh.AttachTransform * TargetBoneTfm
163     Объявляет — UAnimSequence* PropAnimation = Settings.PreviewProps[PropMesh.PropIdx].PropAnimSequence;
164     Объявляет — USkeletalMesh* PropSkeletalMeshAsset = Settings.PreviewProps[PropMesh.PropIdx].PropSkeletalMeshAsset;
165     Если (PropAnimation && PropSkeletalMeshAsset)
167       Объявляет — float TestPropAnimLength = PropAnimation->GetPlayLength();
168       Объявляет — float TestPropPlayhead = ComputePropAnimPlayhead(TestPropAnimLength, Settings.PreviewProps[PropMesh.PropIdx].PropAnimStartTime, Settings.PreviewProps[PropMesh.PropIdx].PropAnimIsLooping);
169       Если (TestPropPlayhead<0.f)
171         Переходит к следующей итерации — continue;
174       Объявляет — TArray<FMatrix44f> CacheToLocals;
175       Объявляет — TArray<FVector3f> PropVLocations;
176       Вызывает GetRefToAnimPoseMatrices(PropAnimation, TestPropPlayhead, PropSkeletalMeshAsset, CacheToLocals)
177       Вызывает UpdateSkinnedVertices(PropSkeletalMeshAsset, PropMesh, CacheToLocals)
```

<a id="sym-213999"></a>

## FIKRetargetPreviewPropOp::AnimGraphPreUpdateMainThread

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Private/PreviewPropOp.cpp, строка 184 · function

```
void FIKRetargetPreviewPropOp::AnimGraphPreUpdateMainThread(USkeletalMeshComponent & SourceMeshComponent,USkeletalMeshComponent & TargetMeshComponent)
```

AST · строки 184–210

```
186 Ветка препроцессора — #if WITH_EDITOR
187   Если (!bIsInitialized)
189     Завершает вызов без значения
192   Объявляет — UAnimInstance* SourceAnimInstance = SourceMeshComponent.GetAnimInstance();
193   Если (!SourceAnimInstance)
195     Завершает вызов без значения
199   Объявляет — const FAnimMontageInstance* MontageInstance = SourceAnimInstance->GetActiveMontageInstance();
200   Если (MontageInstance)
203     Записывает в CacheSourceCharacterAnim значение MontageInstance->Montage
204     Записывает в SourceAnimPlayhead значение MontageInstance->GetPosition()
205     Завершает вызов без значения
208   Вызывает UpdateAnimSeqPlayhead(SourceAnimInstance)
```

<a id="sym-214000"></a>

## FIKRetargetPreviewPropOp::GetSettings

Plugins/Experimental/Animation/RelativeIKOp/Source/PreviewPropOp/Private/PreviewPropOp.cpp, строка 212 · function

```
FIKRetargetOpSettingsBase * FIKRetargetPreviewPropOp::GetSettings()
```

Применяет унарный оператор & к Settings и возвращает результат.

AST · строки 212–215

```
214 Возвращает &Settings
```

