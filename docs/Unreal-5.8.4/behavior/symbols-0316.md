# Записи 315001–316000

[По модулям](README.md) · [Предыдущий том](symbols-0315.md) · [Следующий том](symbols-0317.md)

<a id="sym-315001"></a>

## PyGenUtil::FGeneratedWrappedFunction::SetFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 196 · function

```
void PyGenUtil::FGeneratedWrappedFunction::SetFunction(const UFunction * InFunc,const uint32 InSetFuncFlags)
```

AST · строки 196–216

```
198 Записывает в Func значение InFunc
199 Вызывает InputParams.Reset()
200 Вызывает OutputParams.Reset()
201 Вызывает DeprecationMessage.Reset()
203 Если (Func && (InSetFuncFlags & SFF_CalculateDeprecationState))
205   Объявляет — FString DeprecationMessageStr;
206   Если (IsDeprecatedFunction(Func, &DeprecationMessageStr))
208     Записывает в DeprecationMessage значение MoveTemp(DeprecationMessageStr)
212 Если (Func && (InSetFuncFlags & SFF_ExtractParameters))
214   Вызывает ExtractFunctionParams(Func, InputParams, OutputParams)
```

<a id="sym-315002"></a>

## PyGenUtil::FGeneratedWrappedMethod::ToPython

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 219 · function

```
void PyGenUtil::FGeneratedWrappedMethod::ToPython(FPyMethodWithClosureDef & OutPyMethod) const
```

AST · строки 219–226

```
221 Записывает в OutPyMethod.MethodName значение MethodName.GetData()
222 Записывает в OutPyMethod.MethodDoc значение MethodDoc.GetData()
223 Записывает в OutPyMethod.MethodCallback значение MethodCallback
224 Записывает в OutPyMethod.MethodFlags значение MethodFlags
225 Записывает в OutPyMethod.MethodClosure значение (void*)this
```

<a id="sym-315003"></a>

## PyGenUtil::FGeneratedWrappedMethods::Finalize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 229 · function

```
void PyGenUtil::FGeneratedWrappedMethods::Finalize()
```

AST · строки 229–240

```
231 Вызывает check(PyMethods.Num() == 0)
233 Вызывает PyMethods.Reserve(TypeMethods.Num() + 1)
234 Перебор — for (const FGeneratedWrappedMethod& TypeMethod : TypeMethods)
236   Объявляет — FPyMethodWithClosureDef& PyMethod = PyMethods.AddZeroed_GetRef();
237   Вызывает TypeMethod.ToPython(PyMethod)
239 Вызывает PyMethods.AddZeroed()
```

<a id="sym-315004"></a>

## PyGenUtil::FGeneratedWrappedDynamicMethodWithClosure::Finalize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 243 · function

```
void PyGenUtil::FGeneratedWrappedDynamicMethodWithClosure::Finalize()
```

Передаёт управление ToPython с аргументами PyMethod. Сам вызов записан как отдельная инструкция.

AST · строки 243–246

```
245 Вызывает ToPython(PyMethod)
```

<a id="sym-315005"></a>

## PyGenUtil::FGeneratedWrappedDynamicMethodsMixinBase::AddDynamicMethodImpl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 249 · function

```
void PyGenUtil::FGeneratedWrappedDynamicMethodsMixinBase::AddDynamicMethodImpl(FGeneratedWrappedDynamicMethod && InDynamicMethod,PyTypeObject * InPyType)
```

AST · строки 249–259

```
251 Объявляет — TSharedRef<FGeneratedWrappedDynamicMethodWithClosure> DynamicMethod = DynamicMethods.Add_GetRef(MakeShared<FGeneratedWrappedDynamicMethodWithClosure>());
252 Записывает в static_cast<FGeneratedWrappedDynamicMethod&>(*DynamicMethod) значение MoveTemp(InDynamicMethod)
253 Вызывает DynamicMethod->Finalize()
256 Объявляет — FPyScopedGIL GIL;
257 Вызывает FPyMethodWithClosureDef::AddMethod(&DynamicMethod->PyMethod, InPyType)
```

<a id="sym-315006"></a>

## PyGenUtil::FGeneratedWrappedOperatorSignature::OpTypeToSignature

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 262 · function

```
const FGeneratedWrappedOperatorSignature & PyGenUtil::FGeneratedWrappedOperatorSignature::OpTypeToSignature(const EGeneratedWrappedOperatorType InOpType)
```

Границы Ctags · строки 262–297

```
264 Объявляет — static const FGeneratedWrappedOperatorSignature OperatorSignatures[(int32)EGeneratedWrappedOperatorType::Num] = { FGeneratedWrappedOperatorSignature(EGeneratedWrappedOperatorType::Bool, TEXT("bool"), TEXT("__bool__"), EType::Bool, EType::None), FGeneratedWrappedOperatorSignature(EGeneratedWrappedOperatorType::Equal, TEXT("=="), TEXT("__eq__"), EType::Bool, EType::Any), FGeneratedWrappedOperatorSignature(EGeneratedWrappedOperatorType::NotEqual, TEXT("!="), TEXT("__ne__"), EType::Bool, EType::Any), FGeneratedWrappedOperatorSignature(EGeneratedWrappedOperatorType::Less, TEXT("<"), TEXT("__lt__"), EType::Bool, EType::Any), FGeneratedWrappedOperatorSignature(EGeneratedWrappedOperatorType::LessEqual, TEXT("<="), TEXT("__le__"), EType::Bool, EType::Any), FGeneratedWrappedOperatorSignature(EGeneratedWrappedOperatorType::Greater, TEXT(">"), TEXT("__gt__"), EType::Bool, EType::Any), FGeneratedWrappedOperatorSignature(EGeneratedWrappedOperatorType::GreaterEqual, TEXT(">="), TEXT("__ge__"), EType::Bool, EType::Any), FGeneratedWrappedOperatorSignature(EGeneratedWrappedOperatorType::Add, TEXT("+"), TEXT("__add__"), EType::Any, EType::Any), FGeneratedWrappedOperatorSignature(EGeneratedWrappedOperatorType::InlineAdd, TEXT("+="), TEXT("__iadd__"), EType::Struct, EType::Any), FGeneratedWrappedOperatorSignature(EGeneratedWrappedOperatorType::Subtract, TEXT("-"), TEXT("__sub__"), EType::Any, EType::Any), FGeneratedWrappedOperatorSignature(EGeneratedWrappedOperatorType::InlineSubtract, TEXT("-="), TEXT("__isub__"), EType::Struct, EType::Any), FGeneratedWrappedOperatorSignature(EGeneratedWrappedOperatorType::Multiply, TEXT("*"), TEXT("__mul__"), EType::Any, EType::Any), FGeneratedWrappedOperatorSignature(EGeneratedWrappedOperatorType::InlineMultiply, TEXT("*="), TEXT("__imul__"), EType::Struct, EType::Any), FGeneratedWrappedOperatorSignature(EGeneratedWrappedOperatorType::Divide, TEXT("/"), TEXT("__truediv__"), EType::Any, EType::Any), FGeneratedWrappedOperatorSignature(EGeneratedWrappedOperatorType::InlineDivide, TEXT("/="), TEXT("__truediv__"), EType::Struct, EType::Any), FGeneratedWrappedOperatorSignature(EGeneratedWrappedOperatorType::Modulus, TEXT("%"), TEXT("__mod__"), EType::Any, EType::Any), FGeneratedWrappedOperatorSignature(EGeneratedWrappedOperatorType::InlineModulus, TEXT("%="), TEXT("__imod__"), EType::Struct, EType::Any), FGeneratedWrappedOperatorSignature(EGeneratedWrappedOperatorType::And, TEXT("&"), TEXT("__and__"), EType::Any, EType::Any), FGeneratedWrappedOperatorSignature(EGeneratedWrappedOperatorType::InlineAnd, TEXT("&="), TEXT("__iand__"), EType::Struct, EType::Any), FGeneratedWrappedOperatorSignature(EGeneratedWrappedOperatorType::Or, TEXT("|"), TEXT("__or__"), EType::Any, EType::Any), FGeneratedWrappedOperatorSignature(EGeneratedWrappedOperatorType::InlineOr, TEXT("|="), TEXT("__ior__"), EType::Struct, EType::Any), FGeneratedWrappedOperatorSignature(EGeneratedWrappedOperatorType::Xor, TEXT("^"), TEXT("__xor__"), EType::Any, EType::Any), FGeneratedWrappedOperatorSignature(EGeneratedWrappedOperatorType::InlineXor, TEXT("^="), TEXT("__ixor__"), EType::Struct, EType::Any), FGeneratedWrappedOperatorSignature(EGeneratedWrappedOperatorType::RightShift, TEXT(">>"), TEXT("__rshift__"), EType::Any, EType::Any), FGeneratedWrappedOperatorSignature(EGeneratedWrappedOperatorType::InlineRightShift, TEXT(">>="), TEXT("__irshift__"), EType::Struct, EType::Any), FGeneratedWrappedOperatorSignature(EGeneratedWrappedOperatorType::LeftShift, TEXT("<<"), TEXT("__lshift__"), EType::Any, EType::Any), FGeneratedWrappedOperatorSignature(EGeneratedWrappedOperatorType::InlineLeftShift, TEXT("<<="), TEXT("__ilshift__"), EType::Struct, EType::Any), FGeneratedWrappedOperatorSignature(EGeneratedWrappedOperatorType::Negated, TEXT("neg"), TEXT("__neg__"), EType::Struct, EType::None), };
295 Вызывает check(InOpType != EGeneratedWrappedOperatorType::Num)
296 Возвращает OperatorSignatures[(int32)InOpType]
```

<a id="sym-315007"></a>

## PyGenUtil::FGeneratedWrappedOperatorSignature::StringToSignature

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 299 · function

```
bool PyGenUtil::FGeneratedWrappedOperatorSignature::StringToSignature(const TCHAR * InStr,FGeneratedWrappedOperatorSignature & OutSignature)
```

AST · строки 299–313

```
301 Цикл — for (int32 OpTypeIndex = 0; OpTypeIndex < (int32)EGeneratedWrappedOperatorType::Num; ++OpTypeIndex)
303   Объявляет — const FGeneratedWrappedOperatorSignature& PotentialSignature = OpTypeToSignature((EGeneratedWrappedOperatorType)OpTypeIndex);
304   Если (FCString::Strcmp(InStr, PotentialSignature.OpTypeStr) == 0)
306     Вызывает check(OpTypeIndex == (int32)PotentialSignature.OpType)
307     Записывает в OutSignature значение PotentialSignature
308     Возвращает true
312 Возвращает false
```

<a id="sym-315008"></a>

## PyGenUtil::FGeneratedWrappedOperatorSignature::ValidateParam

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 315 · function

```
bool PyGenUtil::FGeneratedWrappedOperatorSignature::ValidateParam(const FGeneratedWrappedMethodParameter & InParam,const EType InType,const UScriptStruct * InStructType,FString * OutError)
```

AST · строки 315–369

```
317 Выбор ветви — switch (InType)
319   Ветка EType::None
320     Если (InParam.ParamProp)
322       Если (OutError)
324         Записывает в *OutError значение TEXT("Expected None")
326       Возвращает false
328     Возвращает true
330   Ветка EType::Any
331     Если (!InParam.ParamProp)
333       Если (OutError)
335         Записывает в *OutError значение TEXT("Expected Any")
337       Возвращает false
339     Возвращает true
341   Ветка EType::Struct
342     Если (!InParam.ParamProp || !InParam.ParamProp->IsA<FStructProperty>() || (InStructType && CastFieldChecked<const FStructProperty>(InParam.ParamProp)->Struct != InStructType))
344       Если (OutError)
346         Записывает в *OutError значение FString::Printf(TEXT("Expected Struct (%s)"), *InStructType->GetName())
348       Возвращает false
350     Возвращает true
352   Ветка EType::Bool
353     Если (!InParam.ParamProp || !InParam.ParamProp->IsA<FBoolProperty>())
355       Если (OutError)
357         Записывает в *OutError значение TEXT("Expected Bool")
359       Возвращает false
361     Возвращает true
363   Ветка default
364     Вызывает checkf(false, TEXT("Unexpected parameter type!"))
365     Выходит из ближайшего цикла или switch — break;
368 Возвращает false
```

<a id="sym-315009"></a>

## PyGenUtil::FGeneratedWrappedOperatorSignature::GetInputParamCount

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 371 · function

```
int32 PyGenUtil::FGeneratedWrappedOperatorSignature::GetInputParamCount() const
```

AST · строки 371–374

```
373 Возвращает OtherType == EType::None ? 1 : 2
```

<a id="sym-315010"></a>

## PyGenUtil::FGeneratedWrappedOperatorSignature::GetOutputParamCount

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 376 · function

```
int32 PyGenUtil::FGeneratedWrappedOperatorSignature::GetOutputParamCount() const
```

AST · строки 376–379

```
378 Возвращает ReturnType == EType::None ? 0 : 1
```

<a id="sym-315011"></a>

## PyGenUtil::FGeneratedWrappedOperatorFunction::SetFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 382 · function

```
bool PyGenUtil::FGeneratedWrappedOperatorFunction::SetFunction(const UFunction * InFunc,const FGeneratedWrappedOperatorSignature & InSignature,FString * OutError)
```

AST · строки 382–387

```
384 Объявляет — FGeneratedWrappedFunction FuncDef;
385 Вызывает FuncDef.SetFunction(InFunc)
386 Возвращает SetFunction(FuncDef, InSignature, OutError)
```

<a id="sym-315012"></a>

## PyGenUtil::FGeneratedWrappedOperatorFunction::SetFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 389 · function

```
bool PyGenUtil::FGeneratedWrappedOperatorFunction::SetFunction(const FGeneratedWrappedFunction & InFuncDef,const FGeneratedWrappedOperatorSignature & InSignature,FString * OutError)
```

AST · строки 389–484

```
391 Объявляет — const int32 ExpectedInputParamCount = InSignature.GetInputParamCount();
392 Объявляет — const int32 ExpectedOutputParamCount = InSignature.GetOutputParamCount();
396 Объявляет — int32 SignificantInputParamCount = 0;
397 Перебор — for (const FGeneratedWrappedMethodParameter& InputParam : InFuncDef.InputParams)
399   Если (!InputParam.ParamDefaultValue.IsSet())
401     Операция — ++SignificantInputParamCount
407 Объявляет — const bool bValidInputParamCount = SignificantInputParamCount <= ExpectedInputParamCount && InFuncDef.InputParams.Num() >= ExpectedInputParamCount;
408 Объявляет — const bool bValidOutputParamCount = InFuncDef.OutputParams.Num() == ExpectedOutputParamCount;
409 Если (!bValidInputParamCount || !bValidOutputParamCount)
411   Если (OutError)
413     Записывает в *OutError значение FString::Printf(TEXT("Incorrect number of arguments; expected %d input and %d output, but got %d input (%d default) and %d output"), ExpectedInputParamCount, ExpectedOutputParamCount, InFuncDef.InputParams.Num(), InFuncDef.InputParams.Num() - SignificantInputParamCount, InFuncDef.OutputParams.Num())
415   Возвращает false
419 Вызывает check(InFuncDef.InputParams.IsValidIndex(0))
420 Если (InFuncDef.InputParams[0].ParamProp->IsA<FStructProperty>())
422   Записывает в SelfParam значение InFuncDef.InputParams[0]
424 Иначе
426   Если (OutError)
428     Записывает в *OutError значение TEXT("A valid struct was not found as the first argument")
430   Возвращает false
434 Если (ExpectedInputParamCount > 1 && InFuncDef.InputParams.IsValidIndex(1))
436   Объявляет — FString OtherParamError;
437   Если (FGeneratedWrappedOperatorSignature::ValidateParam(InFuncDef.InputParams[1], InSignature.OtherType, CastFieldChecked<const FStructProperty>(SelfParam.ParamProp)->Struct, &OtherParamError))
439     Записывает в OtherParam значение InFuncDef.InputParams[1]
441   Иначе
443     Если (OutError)
445       Записывает в *OutError значение FString::Printf(TEXT("Other parameter was invalid (%s)"), *OtherParamError)
447     Возвращает false
452 Цикл — for (int32 AdditionalParamIndex = ExpectedInputParamCount; AdditionalParamIndex < InFuncDef.InputParams.Num(); ++AdditionalParamIndex)
454   Объявляет — const FGeneratedWrappedMethodParameter& InputParam = InFuncDef.InputParams[AdditionalParamIndex];
455   Вызывает check(InputParam.ParamDefaultValue.IsSet())
456   Вызывает AdditionalParams.Add(InputParam)
460 Если (InFuncDef.OutputParams.IsValidIndex(0))
462   Объявляет — FString ReturnValueError;
463   Если (FGeneratedWrappedOperatorSignature::ValidateParam(InFuncDef.OutputParams[0], InSignature.ReturnType, CastFieldChecked<const FStructProperty>(SelfParam.ParamProp)->Struct, &ReturnValueError))
465     Записывает в ReturnParam значение InFuncDef.OutputParams[0]
466     Если (InSignature.ReturnType == FGeneratedWrappedOperatorSignature::EType::Struct)
468       Записывает в SelfReturn значение InFuncDef.OutputParams[0]
471   Иначе
473     Если (OutError)
475       Записывает в *OutError значение FString::Printf(TEXT("Return value was invalid (%s)"), *ReturnValueError)
477     Возвращает false
481 Записывает в Func значение InFuncDef.Func
483 Возвращает true
```

<a id="sym-315013"></a>

## PyGenUtil::FGeneratedWrappedProperty::SetProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 487 · function

```
void PyGenUtil::FGeneratedWrappedProperty::SetProperty(const FProperty * InProp,const uint32 InSetPropFlags)
```

AST · строки 487–500

```
489 Записывает в Prop значение InProp
490 Вызывает DeprecationMessage.Reset()
492 Если (Prop && (InSetPropFlags & SPF_CalculateDeprecationState))
494   Объявляет — FString DeprecationMessageStr;
495   Если (IsDeprecatedProperty(Prop, &DeprecationMessageStr))
497     Записывает в DeprecationMessage значение MoveTemp(DeprecationMessageStr)
```

<a id="sym-315014"></a>

## PyGenUtil::FGeneratedWrappedGetSet::ToPython

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 503 · function

```
void PyGenUtil::FGeneratedWrappedGetSet::ToPython(PyGetSetDef & OutPyGetSet) const
```

AST · строки 503–510

```
505 Записывает в OutPyGetSet.name значение (char*)GetSetName.GetData()
506 Записывает в OutPyGetSet.doc значение (char*)GetSetDoc.GetData()
507 Записывает в OutPyGetSet.get значение GetCallback
508 Записывает в OutPyGetSet.set значение SetCallback
509 Записывает в OutPyGetSet.closure значение (void*)this
```

<a id="sym-315015"></a>

## PyGenUtil::FGeneratedWrappedGetSets::Finalize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 513 · function

```
void PyGenUtil::FGeneratedWrappedGetSets::Finalize()
```

AST · строки 513–524

```
515 Вызывает check(PyGetSets.Num() == 0)
517 Вызывает PyGetSets.Reserve(TypeGetSets.Num() + 1)
518 Перебор — for (const FGeneratedWrappedGetSet& TypeGetSet : TypeGetSets)
520   Объявляет — PyGetSetDef& PyGetSet = PyGetSets.AddZeroed_GetRef();
521   Вызывает TypeGetSet.ToPython(PyGetSet)
523 Вызывает PyGetSets.AddZeroed()
```

<a id="sym-315016"></a>

## PyGenUtil::FGeneratedWrappedConstant::ToPython

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 527 · function

```
void PyGenUtil::FGeneratedWrappedConstant::ToPython(FPyConstantDef & OutPyConstant) const
```

AST · строки 527–566

```
529 Объявляет — auto ConstantGetterImpl = [](PyTypeObject* InType, const void* InClosure) -> PyObject* { const FGeneratedWrappedConstant* This = (FGeneratedWrappedConstant*)InClosure; if (ensureAlways(This->ConstantFunc.Func)) { const FString ErrorCtxt = PyUtil::GetErrorContext(InType); UClass* Class = This->ConstantFunc.Func->GetOwnerClass(); UObject* Obj = Class->GetDefaultObject(); // Deprecated functions emit a warning if (This->ConstantFunc.DeprecationMessage.IsSet()) { if (PyUtil::SetPythonWarning(PyExc_DeprecationWarning, *ErrorCtxt, *FString::Printf(TEXT("Constant '%s' on '%s' is deprecated: %s"), UTF8_TO_TCHAR(This->ConstantName.GetData()), *PyUtil::GetCleanTypename(InType), *This->ConstantFunc.DeprecationMessage.GetValue())) == -1) { // -1 from SetPythonWarning means the warning should be an exception return nullptr; } } // Return value requires that we create a params struct to hold the result PY_UFUNCTION_STACK(FuncParams, This->ConstantFunc.Func); if (!PyUtil::InvokeFunctionCall(Obj, This->ConstantFunc.Func, FuncParams.GetMemory(), *ErrorCtxt)) { return nullptr; } return PyGenUtil::PackReturnValues(FuncParams.GetMemory(), This->ConstantFunc.OutputParams, *ErrorCtxt, *FString::Printf(TEXT("constant '%s' on '%s'"), UTF8_TO_TCHAR(This->ConstantName.GetData()), *PyUtil::GetCleanTypename(InType))); } Py_RETURN_NONE; };
562 Записывает в OutPyConstant.ConstantContext значение this
563 Записывает в OutPyConstant.ConstantGetter значение ConstantGetterImpl
564 Записывает в OutPyConstant.ConstantName значение ConstantName.GetData()
565 Записывает в OutPyConstant.ConstantDoc значение ConstantDoc.GetData()
```

<a id="sym-315017"></a>

## PyGenUtil::FGeneratedWrappedConstant::ToPython::__anon4a51ce590302

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 530 · function

```
PyObject * PyGenUtil::FGeneratedWrappedConstant::ToPython::__anon4a51ce590302(PyTypeObject* InType, const void* InClosure)
```

Лямбда AST · строки 530–560

```
529 Захват лямбды — []
531 Объявляет — const FGeneratedWrappedConstant* This = (FGeneratedWrappedConstant*)InClosure;
533 Если (ensureAlways(This->ConstantFunc.Func))
535   Объявляет — const FString ErrorCtxt = PyUtil::GetErrorContext(InType);
537   Объявляет — UClass* Class = This->ConstantFunc.Func->GetOwnerClass();
538   Объявляет — UObject* Obj = Class->GetDefaultObject();
541   Если (This->ConstantFunc.DeprecationMessage.IsSet())
543     Если (PyUtil::SetPythonWarning(PyExc_DeprecationWarning, *ErrorCtxt, *FString::Printf(TEXT("Constant '%s' on '%s' is deprecated: %s"), UTF8_TO_TCHAR(This->ConstantName.GetData()), *PyUtil::GetCleanTypename(InType), *This->ConstantFunc.DeprecationMessage.GetValue())) == -1)
546       Возвращает nullptr
551   Вызывает PY_UFUNCTION_STACK(FuncParams, This->ConstantFunc.Func)
552   Если (!PyUtil::InvokeFunctionCall(Obj, This->ConstantFunc.Func, FuncParams.GetMemory(), *ErrorCtxt))
554     Возвращает nullptr
556   Возвращает PyGenUtil::PackReturnValues(FuncParams.GetMemory(), This->ConstantFunc.OutputParams, *ErrorCtxt, *FString::Printf(TEXT("constant '%s' on '%s'"), UTF8_TO_TCHAR(This->ConstantName.GetData()), *PyUtil::GetCleanTypename(InType)))
559 Операция — Py_RETURN_NONE
```

<a id="sym-315018"></a>

## PyGenUtil::FGeneratedWrappedConstants::Finalize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 569 · function

```
void PyGenUtil::FGeneratedWrappedConstants::Finalize()
```

AST · строки 569–580

```
571 Вызывает check(PyConstants.Num() == 0)
573 Вызывает PyConstants.Reserve(TypeConstants.Num() + 1)
574 Перебор — for (const FGeneratedWrappedConstant& TypeConstant : TypeConstants)
576   Объявляет — FPyConstantDef& PyConstant = PyConstants.AddZeroed_GetRef();
577   Вызывает TypeConstant.ToPython(PyConstant)
579 Вызывает PyConstants.AddZeroed()
```

<a id="sym-315019"></a>

## PyGenUtil::FGeneratedWrappedDynamicConstantWithClosure::Finalize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 583 · function

```
void PyGenUtil::FGeneratedWrappedDynamicConstantWithClosure::Finalize()
```

Передаёт управление ToPython с аргументами PyConstant. Сам вызов записан как отдельная инструкция.

AST · строки 583–586

```
585 Вызывает ToPython(PyConstant)
```

<a id="sym-315020"></a>

## PyGenUtil::FGeneratedWrappedDynamicConstantsMixinBase::AddDynamicConstantImpl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 589 · function

```
void PyGenUtil::FGeneratedWrappedDynamicConstantsMixinBase::AddDynamicConstantImpl(FGeneratedWrappedConstant && InDynamicConstant,PyTypeObject * InPyType)
```

AST · строки 589–599

```
591 Объявляет — TSharedRef<FGeneratedWrappedDynamicConstantWithClosure> DynamicConstant = DynamicConstants.Add_GetRef(MakeShared<FGeneratedWrappedDynamicConstantWithClosure>());
592 Записывает в static_cast<FGeneratedWrappedConstant&>(*DynamicConstant) значение MoveTemp(InDynamicConstant)
593 Вызывает DynamicConstant->Finalize()
596 Объявляет — FPyScopedGIL GIL;
597 Вызывает FPyConstantDef::AddConstantToType(&DynamicConstant->PyConstant, InPyType)
```

<a id="sym-315021"></a>

## PyGenUtil::FGeneratedWrappedPropertyDoc::FGeneratedWrappedPropertyDoc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 602 · function

```
PyGenUtil::FGeneratedWrappedPropertyDoc::FGeneratedWrappedPropertyDoc(const FProperty * InProp)
```

AST · строки 602–610

```
604 Записывает в PythonPropName значение GetPropertyPythonName(InProp)
606 Объявляет — const FString PropTooltip = GetFieldTooltip(InProp);
607 Объявляет — const FParsedTooltip ParsedPropTooltip = ParseTooltip(PropTooltip);
608 Записывает в DocString значение PythonizePropertyTooltip(ParsedPropTooltip, InProp, PropertyAccessUtil::RuntimeReadOnlyFlags)
609 Записывает в EditorDocString значение PythonizePropertyTooltip(ParsedPropTooltip, InProp, PropertyAccessUtil::EditorReadOnlyFlags)
```

<a id="sym-315022"></a>

## PyGenUtil::FGeneratedWrappedPropertyDoc::SortPredicate

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 612 · function

```
bool PyGenUtil::FGeneratedWrappedPropertyDoc::SortPredicate(const FGeneratedWrappedPropertyDoc & InOne,const FGeneratedWrappedPropertyDoc & InTwo)
```

Результат определяет оператор < для левого операнда InOne.PythonPropName и правого операнда InTwo.PythonPropName.

AST · строки 612–615

```
614 Возвращает InOne.PythonPropName < InTwo.PythonPropName
```

<a id="sym-315023"></a>

## PyGenUtil::FGeneratedWrappedPropertyDoc::BuildDocString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 617 · function

```
FString PyGenUtil::FGeneratedWrappedPropertyDoc::BuildDocString(const TArray<FGeneratedWrappedPropertyDoc> & InDocs)
```

AST · строки 617–622

```
619 Объявляет — FString Str;
620 Вызывает AppendDocString(InDocs, Str)
621 Возвращает Str
```

<a id="sym-315024"></a>

## PyGenUtil::FGeneratedWrappedPropertyDoc::AppendDocString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 624 · function

```
void PyGenUtil::FGeneratedWrappedPropertyDoc::AppendDocString(const TArray<FGeneratedWrappedPropertyDoc> & InDocs,FString & OutStr)
```

AST с фрагментами · строки 624–680

```
626 Если (!InDocs.Num())
628   Завершает вызов без значения
631 Объявляет — TStringBuilder<4096> Buffer;
632 Если (!OutStr.IsEmpty())
634   Если (OutStr[OutStr.Len() - 1] != TEXT('\n'))
636     Обновляет Buffer операцией += с LINE_TERMINATOR
640 Обновляет Buffer операцией += с LINE_TERMINATOR TEXT("**Editor Properties:** (see get_editor_property/set_editor_property)")
640 Операция — LINE_TERMINATOR
641 Перебор — for (const FGeneratedWrappedPropertyDoc& Doc : InDocs)
643   Обновляет Buffer операцией += с LINE_TERMINATOR TEXT("- ``")
644   Обновляет Buffer операцией += с Doc.PythonPropName
645   Обновляет Buffer операцией += с TEXT("`` ")
647   Объявляет — bool bMultipleLines = false;
649   Объявляет — const FStringView EditorDocString = Doc.EditorDocString;
650   Объявляет — int32 EditorDocStringParseIndex = 0;
652   Цикл с условием — while (EditorDocStringParseIndex < EditorDocString.Len())
654     Если (bMultipleLines)
656       Обновляет Buffer операцией += с LINE_TERMINATOR TEXT("  ")
658     Записывает в bMultipleLines значение true
660     Объявляет — const int32 LineStartIndex = EditorDocStringParseIndex;
661     Цикл с условием — while (EditorDocStringParseIndex < EditorDocString.Len() && !FChar::IsLinebreak(EditorDocString[EditorDocStringParseIndex]))
663       Операция — ++EditorDocStringParseIndex
666     Обновляет Buffer операцией += с EditorDocString.Mid(LineStartIndex, EditorDocStringParseIndex - LineStartIndex)
668     Если (EditorDocStringParseIndex + 1 < EditorDocString.Len() && EditorDocString[EditorDocStringParseIndex] == TEXT('\r') && EditorDocString[EditorDocStringParseIndex + 1] == TEXT('\n'))
670       Обновляет EditorDocStringParseIndex операцией += с 2
672     Иначе
672       Если (EditorDocStringParseIndex < EditorDocString.Len() && FChar::IsLinebreak(EditorDocString[EditorDocStringParseIndex]))
674         Операция — ++EditorDocStringParseIndex
679 Обновляет OutStr операцией += с Buffer.ToString()
```

<a id="sym-315025"></a>

## PyGenUtil::FGeneratedWrappedFieldTracker::RegisterPythonFieldName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 683 · function

```
void PyGenUtil::FGeneratedWrappedFieldTracker::RegisterPythonFieldName(const FString & InPythonFieldName,const FFieldVariant & InUnrealField)
```

AST · строки 683–729

```
685 Объявляет — FFieldVariant ExistingUnrealField;
686 Объявляет — const UField* ExistingUField = nullptr;
687 Объявляет — const FField* ExistingFField = nullptr;
689 Если (InUnrealField.IsUObject())
691   Записывает в ExistingUField значение PythonWrappedFieldNameToUnrealField.FindRef(InPythonFieldName).Get()
692   Если (!ExistingUField)
694     Вызывает PythonWrappedFieldNameToUnrealField.Add(InPythonFieldName, InUnrealField.Get<UField>())
696   Иначе
698     Записывает в ExistingUnrealField значение ExistingUField
701 Иначе
703   Записывает в ExistingFField значение PythonWrappedFieldNameToFField.FindRef(InPythonFieldName).Get()
704   Если (!ExistingFField)
706     Вызывает PythonWrappedFieldNameToFField.Add(InPythonFieldName, InUnrealField.ToField())
708   Иначе
710     Записывает в ExistingUnrealField значение ExistingFField
713 Если (ExistingUnrealField.IsValid())
715   Объявляет — auto GetScopedFieldName = [](const FFieldVariant& InField) -> FString { // Note: We don't use GetOwnerStruct here, as UFunctions are UStructs so it
			// doesn't work correctly for them as it includes 'this' in the look-up chain FFieldVariant OwnerStruct = InField.GetOwnerVariant(); while (OwnerStruct.IsValid() && !OwnerStruct.IsA<UStruct>()) { OwnerStruct = OwnerStruct.GetOwnerVariant(); } return OwnerStruct.IsValid() ? FString::Printf(TEXT("%s.%s"), *OwnerStruct.GetName(), *InField.GetName()) : InField.GetName(); };
727   Вызывает REPORT_PYTHON_GENERATION_ISSUE(Warning, TEXT("'%s' and '%s' have the same name (%s) when exposed to Python. Rename one of them using 'ScriptName' meta-data (or 'ScriptMethod' or 'ScriptConstant' for extension functions)."), *GetScopedFieldName(ExistingUnrealField), *GetScopedFieldName(InUnrealField), *InPythonFieldName)
```

<a id="sym-315026"></a>

## PyGenUtil::FGeneratedWrappedFieldTracker::RegisterPythonFieldName::__anon4a51ce590402

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 716 · function

```
FString PyGenUtil::FGeneratedWrappedFieldTracker::RegisterPythonFieldName::__anon4a51ce590402(const FFieldVariant& InField)
```

Лямбда AST · строки 716–725

```
715 Захват лямбды — []
719 Объявляет — FFieldVariant OwnerStruct = InField.GetOwnerVariant();
720 Цикл с условием — while (OwnerStruct.IsValid() && !OwnerStruct.IsA<UStruct>())
722   Записывает в OwnerStruct значение OwnerStruct.GetOwnerVariant()
724 Возвращает OwnerStruct.IsValid() ? FString::Printf(TEXT("%s.%s"), *OwnerStruct.GetName(), *InField.GetName()) : InField.GetName()
```

<a id="sym-315027"></a>

## PyGenUtil::FGeneratedWrappedType::Finalize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 732 · function

```
bool PyGenUtil::FGeneratedWrappedType::Finalize()
```

AST · строки 732–768

```
734 Вызывает Finalize_PreReady()
736 Объявляет — bool bSuccess = false;
738 Если (FinalizedState != EFinalizedState::Finalized)
740   Объявляет — FPyScopedGIL GIL;
741   Если (FinalizedState == EFinalizedState::Initial)
743     Записывает в bSuccess значение PyType_Ready(&PyType) == 0
745   Иначе
745     Если (FinalizedState == EFinalizedState::Reset)
747       Вызывает PyType_Modified(&PyType)
750       Объявляет — FPyObjectPtr PyDocString = FPyObjectPtr::StealReference(PyUnicode_FromString(PyType.tp_doc ? PyType.tp_doc : ""));
751       Вызывает PyDict_SetItemString(PyType.tp_dict, "__doc__", PyDocString)
753       Записывает в bSuccess значение true
755   Записывает в FinalizedState значение EFinalizedState::Finalized
759   Если (bSuccess)
761     Вызывает Finalize_PostReady()
762     Вызывает FPyWrapperBaseMetaData::SetMetaData(&PyType, MetaData.Get())
763     Возвращает true
767 Возвращает false
```

<a id="sym-315028"></a>

## PyGenUtil::FGeneratedWrappedType::Reset

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 770 · function

```
void PyGenUtil::FGeneratedWrappedType::Reset()
```

AST · строки 770–774

```
772 Вызывает Reset_CleansePyType()
773 Вызывает Reset_CleanseSelf()
```

<a id="sym-315029"></a>

## PyGenUtil::FGeneratedWrappedType::Finalize_PreReady

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 776 · function

```
void PyGenUtil::FGeneratedWrappedType::Finalize_PreReady()
```

AST · строки 776–780

```
778 Записывает в PyType.tp_name значение TypeName.GetData()
779 Записывает в PyType.tp_doc значение TypeDoc.GetData()
```

<a id="sym-315030"></a>

## PyGenUtil::FGeneratedWrappedType::Finalize_PostReady

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 782 · function

```
void PyGenUtil::FGeneratedWrappedType::Finalize_PostReady()
```

AST · строки 782–784

```
783 Пустое тело функции.
```

<a id="sym-315031"></a>

## PyGenUtil::FGeneratedWrappedType::Reset_CleansePyType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 786 · function

```
void PyGenUtil::FGeneratedWrappedType::Reset_CleansePyType()
```

AST · строки 786–792

```
788 Записывает в PyType.tp_name значение nullptr
789 Записывает в PyType.tp_doc значение nullptr
791 Вызывает FPyWrapperBaseMetaData::SetMetaData(&PyType, nullptr)
```

<a id="sym-315032"></a>

## PyGenUtil::FGeneratedWrappedType::Reset_CleanseSelf

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 794 · function

```
void PyGenUtil::FGeneratedWrappedType::Reset_CleanseSelf()
```

AST · строки 794–800

```
796 Вызывает TypeName.Reset()
797 Вызывает TypeDoc.Reset()
798 Вызывает MetaData.Reset()
799 Записывает в FinalizedState значение EFinalizedState::Reset
```

<a id="sym-315033"></a>

## PyGenUtil::FGeneratedWrappedStructType::Finalize_PreReady

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 803 · function

```
void PyGenUtil::FGeneratedWrappedStructType::Finalize_PreReady()
```

AST · строки 803–809

```
805 Вызывает FGeneratedWrappedType::Finalize_PreReady()
807 Вызывает GetSets.Finalize()
808 Записывает в PyType.tp_getset значение GetSets.PyGetSets.GetData()
```

<a id="sym-315034"></a>

## PyGenUtil::FGeneratedWrappedClassType::Finalize_PreReady

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 812 · function

```
void PyGenUtil::FGeneratedWrappedClassType::Finalize_PreReady()
```

AST · строки 812–822

```
814 Вызывает FGeneratedWrappedType::Finalize_PreReady()
816 Вызывает Methods.Finalize()
818 Вызывает GetSets.Finalize()
819 Записывает в PyType.tp_getset значение GetSets.PyGetSets.GetData()
821 Вызывает Constants.Finalize()
```

<a id="sym-315035"></a>

## PyGenUtil::FGeneratedWrappedClassType::Finalize_PostReady

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 824 · function

```
void PyGenUtil::FGeneratedWrappedClassType::Finalize_PostReady()
```

AST · строки 824–834

```
826 Вызывает FGeneratedWrappedType::Finalize_PostReady()
830 Объявляет — FPyScopedGIL GIL;
831 Вызывает FPyMethodWithClosureDef::AddMethods(Methods.PyMethods.GetData(), &PyType)
832 Вызывает FPyConstantDef::AddConstantsToType(Constants.PyConstants.GetData(), &PyType)
```

<a id="sym-315036"></a>

## PyGenUtil::FGeneratedWrappedEnumType::Finalize_PostReady

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 837 · function

```
void PyGenUtil::FGeneratedWrappedEnumType::Finalize_PostReady()
```

AST · строки 837–866

```
839 Вызывает FGeneratedWrappedType::Finalize_PostReady()
841 Вызывает check(!MetaData || MetaData->GetTypeId() == FPyWrapperEnumMetaData::StaticTypeId())
842 Объявляет — TSharedPtr<FPyWrapperEnumMetaData> EnumMetaData = StaticCastSharedPtr<FPyWrapperEnumMetaData>(MetaData);
844 Если (EnumMetaData)
848   Объявляет — FPyScopedGIL GIL;
849   Перебор — for (const FGeneratedWrappedEnumEntry& EnumEntry : EnumEntries)
851     Объявляет — FPyWrapperEnum* PyEnumEntry = FPyWrapperEnum::AddEnumEntry(&PyType, EnumEntry.EntryValue, EnumEntry.EntryName.GetData(), EnumEntry.EntryDoc.GetData());
852     Если (PyEnumEntry)
854       Вызывает EnumMetaData->EnumEntries.Add(PyEnumEntry)
856       Перебор — for (const FUTF8Buffer& EntryDeprecatedAlias : EnumEntry.EntryDeprecatedAliases)
858         Вызывает FPyWrapperEnum::AddDeprecatedEnumEntry(&PyType, PyEnumEntry, EntryDeprecatedAlias.GetData(), EnumEntry.EntryDoc.GetData())
864   Записывает в EnumMetaData->bFinalized значение true
```

<a id="sym-315037"></a>

## PyGenUtil::FGeneratedWrappedEnumType::Reset_CleansePyType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 868 · function

```
void PyGenUtil::FGeneratedWrappedEnumType::Reset_CleansePyType()
```

AST · строки 868–881

```
873 Объявляет — FPyScopedGIL GIL;
874 Перебор — for (const FGeneratedWrappedEnumEntry& EnumEntry : EnumEntries)
876   Вызывает PyDict_DelItemString(PyType.tp_dict, EnumEntry.EntryName.GetData())
880 Вызывает FGeneratedWrappedType::Reset_CleansePyType()
```

<a id="sym-315038"></a>

## PyGenUtil::FGeneratedWrappedEnumType::Reset_CleanseSelf

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 883 · function

```
void PyGenUtil::FGeneratedWrappedEnumType::Reset_CleanseSelf()
```

AST · строки 883–888

```
885 Вызывает EnumEntries.Reset()
887 Вызывает FGeneratedWrappedType::Reset_CleanseSelf()
```

<a id="sym-315039"></a>

## PyGenUtil::FGeneratedWrappedEnumType::ExtractEnumEntries

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 890 · function

```
void PyGenUtil::FGeneratedWrappedEnumType::ExtractEnumEntries(const UEnum * InEnum)
```

AST · строки 890–909

```
892 Цикл — for (int32 EnumEntryIndex = 0; EnumEntryIndex < InEnum->NumEnums() - 1; ++EnumEntryIndex)
894   Если (ShouldExportEnumEntry(InEnum, EnumEntryIndex))
896     Объявляет — FGeneratedWrappedEnumEntry& EnumEntry = EnumEntries.AddDefaulted_GetRef();
897     Записывает в EnumEntry.EntryName значение TCHARToUTF8Buffer(*GetEnumEntryPythonName(InEnum, EnumEntryIndex))
898     Записывает в EnumEntry.EntryDoc значение TCHARToUTF8Buffer(*PythonizeTooltip(ParseTooltip(GetEnumEntryTooltip(InEnum, EnumEntryIndex))))
899     Записывает в EnumEntry.EntryValue значение InEnum->GetValueByIndex(EnumEntryIndex)
901     Объявляет — const TArray<FString> DeprecatedEnumEntryNames = GetDeprecatedEnumEntryPythonNames(InEnum, EnumEntryIndex);
902     Вызывает EnumEntry.EntryDeprecatedAliases.Reserve(DeprecatedEnumEntryNames.Num())
903     Перебор — for (const FString& DeprecatedEnumEntryName : DeprecatedEnumEntryNames)
905       Вызывает EnumEntry.EntryDeprecatedAliases.Add(TCHARToUTF8Buffer(*DeprecatedEnumEntryName))
```

<a id="sym-315040"></a>

## PyGenUtil::FPythonizeTooltipContext::FPythonizeTooltipContext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 912 · function

```
PyGenUtil::FPythonizeTooltipContext::FPythonizeTooltipContext(const FProperty * InProp,const uint64 InReadOnlyFlags)
```

AST · строки 912–921

```
913 Инициализирует — : Prop(InProp) , Func(nullptr) , ReadOnlyFlags(InReadOnlyFlags)
917 Если (Prop)
919   Вызывает IsDeprecatedProperty(Prop, &DeprecationMessage)
```

<a id="sym-315041"></a>

## PyGenUtil::FPythonizeTooltipContext::FPythonizeTooltipContext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 923 · function

```
PyGenUtil::FPythonizeTooltipContext::FPythonizeTooltipContext(const UFunction * InFunc,const TSet<FName> & InParamsToIgnore)
```

AST · строки 923–933

```
924 Инициализирует — : Prop(nullptr) , Func(InFunc) , ReadOnlyFlags(PropertyAccessUtil::RuntimeReadOnlyFlags) , ParamsToIgnore(InParamsToIgnore)
929 Если (Func)
931   Вызывает IsDeprecatedFunction(Func, &DeprecationMessage)
```

<a id="sym-315042"></a>

## PyGenUtil::TCHARToUTF8Buffer

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 936 · function

```
FUTF8Buffer PyGenUtil::TCHARToUTF8Buffer(const TCHAR * InStr)
```

AST · строки 936–949

```
938 Объявляет — auto ToUTF8Buffer = [](const char* InUTF8Str) { int32 UTF8StrLen = 0; while (InUTF8Str[UTF8StrLen++] != 0) {} // Count includes the null terminator FUTF8Buffer UTF8Buffer; UTF8Buffer.Append(InUTF8Str, UTF8StrLen); return UTF8Buffer; };
948 Возвращает ToUTF8Buffer(TCHAR_TO_UTF8(InStr))
```

<a id="sym-315043"></a>

## PyGenUtil::TCHARToUTF8Buffer::__anon4a51ce590502

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 939 · function

```
PyGenUtil::TCHARToUTF8Buffer::__anon4a51ce590502(const char* InUTF8Str)
```

Лямбда AST · строки 939–946

```
938 Захват лямбды — []
940 Объявляет — int32 UTF8StrLen = 0;
941 Цикл с условием — while (InUTF8Str[UTF8StrLen++] != 0)
943 Объявляет — FUTF8Buffer UTF8Buffer;
944 Вызывает UTF8Buffer.Append(InUTF8Str, UTF8StrLen)
945 Возвращает UTF8Buffer
```

<a id="sym-315044"></a>

## PyGenUtil::GetPostInitFunc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 951 · function

```
PyObject * PyGenUtil::GetPostInitFunc(PyTypeObject * InPyType)
```

AST · строки 951–983

```
953 Объявляет — FPyObjectPtr PostInitFunc = FPyObjectPtr::StealReference(PyObject_GetAttrString((PyObject*)InPyType, PostInitFuncName));
954 Если (!PostInitFunc)
956   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InPyType, *FString::Printf(TEXT("Python type has no '%s' function"), UTF8_TO_TCHAR(PostInitFuncName)))
957   Возвращает nullptr
960 Если (!PyCallable_Check(PostInitFunc))
962   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InPyType, *FString::Printf(TEXT("Python type attribute '%s' is not callable"), UTF8_TO_TCHAR(PostInitFuncName)))
963   Возвращает nullptr
967 Если (PyFunction_Check(PostInitFunc) || PyMethod_Check(PostInitFunc))
969   Объявляет — TArray<FString> FuncArgNames;
970   Если (!PyUtil::InspectFunctionArgs(PostInitFunc, FuncArgNames))
972     Вызывает PyUtil::SetPythonError(PyExc_Exception, InPyType, *FString::Printf(TEXT("Failed to inspect the arguments for '%s'"), UTF8_TO_TCHAR(PostInitFuncName)))
973     Возвращает nullptr
975   Если (FuncArgNames.Num() != 1)
977     Вызывает PyUtil::SetPythonError(PyExc_TypeError, InPyType, *FString::Printf(TEXT("'%s' must take a single parameter ('self')"), UTF8_TO_TCHAR(PostInitFuncName)))
978     Возвращает nullptr
982 Возвращает PostInitFunc.Release()
```

<a id="sym-315045"></a>

## PyGenUtil::AddStructInitParam

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 985 · function

```
void PyGenUtil::AddStructInitParam(const FProperty * InUnrealProp,const TCHAR * InPythonAttrName,TArray<FGeneratedWrappedMethodParameter> & OutInitParams)
```

AST · строки 985–991

```
987 Объявляет — FGeneratedWrappedMethodParameter& InitParam = OutInitParams.AddDefaulted_GetRef();
988 Записывает в InitParam.ParamName значение TCHARToUTF8Buffer(InPythonAttrName)
989 Записывает в InitParam.ParamProp значение InUnrealProp
990 Записывает в InitParam.ParamDefaultValue значение FString()
```

<a id="sym-315046"></a>

## PyGenUtil::ExtractFunctionParams

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 993 · function

```
void PyGenUtil::ExtractFunctionParams(const UFunction * InFunc,TArray<FGeneratedWrappedMethodParameter> & OutInputParams,TArray<FGeneratedWrappedMethodParameter> & OutOutputParams)
```

AST · строки 993–1058

```
995 Объявляет — auto AddGeneratedWrappedMethodParameter = [InFunc](const FProperty* InParam, TArray<FGeneratedWrappedMethodParameter>& OutParams) { const FString ParamName = InParam->GetName(); FString PythonParamName = PythonizePropertyName(ParamName, EPythonizeNameCase::Lower); const FName DefaultValueMetaDataKey = *FString::Printf(TEXT("CPP_Default_%s"), *ParamName); FGeneratedWrappedMethodParameter& GeneratedWrappedMethodParam = OutParams.AddDefaulted_GetRef(); GeneratedWrappedMethodParam.ParamName = TCHARToUTF8Buffer(*PythonParamName); GeneratedWrappedMethodParam.ParamProp = InParam; if (InFunc->HasMetaData(DefaultValueMetaDataKey)) { // This is a default specified in C++ that UHT was able to parse and set as meta-data GeneratedWrappedMethodParam.ParamDefaultValue = InFunc->GetMetaData(DefaultValueMetaDataKey); } else if (InFunc->HasMetaData(InParam->GetFName())) { // This is either a default specified in Blueprint, or specified in C++ directly as meta-data // (ie, because UHT can't parse the C++ default argument, eg, a default TMap argument) FString ParamDefaultValue = InFunc->GetMetaData(InParam->GetFName()); // If the parameter is a class then try and get the full name as the metadata might just be the short name if (InParam->IsA<FClassProperty>() && !FPackageName::IsValidObjectPath(ParamDefaultValue)) { if (const UClass* DefaultClass = UClass::TryFindTypeSlow<UClass>(ParamDefaultValue, EFindFirstObjectOptions::ExactClass)) { ParamDefaultValue = DefaultClass->GetPathName(); } } // Validate that the default is actually valid (ie, can be imported), as we may hit // false positives for this meta-data (eg, from LatentInfo, WorldContext, etc) void* TempParam = FMemory_Alloca_Aligned(InParam->GetSize(), InParam->GetMinAlignment()); InParam->InitializeValue(TempParam); { FOutputDeviceNull NullOutputDevice; if (PropertyAccessUtil::ImportDefaultPropertyValue(InParam, TempParam, *ParamDefaultValue, &NullOutputDevice)) { GeneratedWrappedMethodParam.ParamDefaultValue = MoveTemp(ParamDefaultValue); } } InParam->DestroyValue(TempParam); } };
1039 Если (const FProperty* ReturnProp = InFunc->GetReturnProperty())
1041   Вызывает AddGeneratedWrappedMethodParameter(ReturnProp, OutOutputParams)
1044 Цикл — for (TFieldIterator<const FProperty> ParamIt(InFunc); ParamIt; ++ParamIt)
1046   Объявляет — const FProperty* Param = *ParamIt;
1048   Если (PyUtil::IsInputParameter(Param))
1050     Вызывает AddGeneratedWrappedMethodParameter(Param, OutInputParams)
1053   Если (PyUtil::IsOutputParameter(Param))
1055     Вызывает AddGeneratedWrappedMethodParameter(Param, OutOutputParams)
```

<a id="sym-315047"></a>

## PyGenUtil::ExtractFunctionParams::__anon4a51ce590602

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 996 · function

```
PyGenUtil::ExtractFunctionParams::__anon4a51ce590602(const FProperty* InParam, TArray<FGeneratedWrappedMethodParameter>& OutParams)
```

Лямбда AST · строки 996–1037

```
995 Захват лямбды — [InFunc]
997 Объявляет — const FString ParamName = InParam->GetName();
998 Объявляет — FString PythonParamName = PythonizePropertyName(ParamName, EPythonizeNameCase::Lower);
999 Объявляет — const FName DefaultValueMetaDataKey = *FString::Printf(TEXT("CPP_Default_%s"), *ParamName);
1001 Объявляет — FGeneratedWrappedMethodParameter& GeneratedWrappedMethodParam = OutParams.AddDefaulted_GetRef();
1002 Записывает в GeneratedWrappedMethodParam.ParamName значение TCHARToUTF8Buffer(*PythonParamName)
1003 Записывает в GeneratedWrappedMethodParam.ParamProp значение InParam
1004 Если (InFunc->HasMetaData(DefaultValueMetaDataKey))
1007   Записывает в GeneratedWrappedMethodParam.ParamDefaultValue значение InFunc->GetMetaData(DefaultValueMetaDataKey)
1009 Иначе
1009   Если (InFunc->HasMetaData(InParam->GetFName()))
1013     Объявляет — FString ParamDefaultValue = InFunc->GetMetaData(InParam->GetFName());
1016     Если (InParam->IsA<FClassProperty>() && !FPackageName::IsValidObjectPath(ParamDefaultValue))
1018       Если (const UClass* DefaultClass = UClass::TryFindTypeSlow<UClass>(ParamDefaultValue, EFindFirstObjectOptions::ExactClass))
1020         Записывает в ParamDefaultValue значение DefaultClass->GetPathName()
1026     Объявляет — void* TempParam = FMemory_Alloca_Aligned(InParam->GetSize(), InParam->GetMinAlignment());
1027     Вызывает InParam->InitializeValue(TempParam)
1029     Объявляет — FOutputDeviceNull NullOutputDevice;
1030     Если (PropertyAccessUtil::ImportDefaultPropertyValue(InParam, TempParam, *ParamDefaultValue, &NullOutputDevice))
1032       Записывает в GeneratedWrappedMethodParam.ParamDefaultValue значение MoveTemp(ParamDefaultValue)
1035     Вызывает InParam->DestroyValue(TempParam)
```

<a id="sym-315048"></a>

## PyGenUtil::ApplyParamDefaults

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1060 · function

```
void PyGenUtil::ApplyParamDefaults(void * InBaseParamsAddr,const TArray<FGeneratedWrappedMethodParameter> & InParamDef)
```

AST · строки 1060–1069

```
1062 Перебор — for (const FGeneratedWrappedMethodParameter& ParamDef : InParamDef)
1064   Если (ParamDef.ParamDefaultValue.IsSet())
1066     Вызывает PyUtil::ImportDefaultValue(ParamDef.ParamProp, ParamDef.ParamProp->ContainerPtrToValuePtr<void>(InBaseParamsAddr), ParamDef.ParamDefaultValue.GetValue())
```

<a id="sym-315049"></a>

## PyGenUtil::ParseMethodParameters

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1071 · function

```
bool PyGenUtil::ParseMethodParameters(PyObject * InArgs,PyObject * InKwds,const TArray<FGeneratedWrappedMethodParameter> & InParamDef,const char * InPyMethodName,TArray<PyObject * > & OutPyParams)
```

AST · строки 1071–1150

```
1073 Если (!InArgs || !PyTuple_Check(InArgs) || (InKwds && !PyDict_Check(InKwds)) || !InPyMethodName)
1075   Вызывает PyErr_BadInternalCall()
1076   Возвращает false
1079 Объявляет — const Py_ssize_t NumArgs = PyTuple_GET_SIZE(InArgs);
1080 Объявляет — const Py_ssize_t NumKeywords = InKwds ? PyDict_Size(InKwds) : 0;
1081 Если (NumArgs + NumKeywords > InParamDef.Num())
1083   Вызывает PyErr_Format(PyExc_TypeError, "%s() takes at most %d argument%s (%d given)", InPyMethodName, InParamDef.Num(), (InParamDef.Num() == 1 ? "" : "s"), (int32)(NumArgs + NumKeywords))
1084   Возвращает false
1088 Объявляет — Py_ssize_t RemainingKeywords = NumKeywords;
1089 Цикл — for (int32 Index = 0; Index < InParamDef.Num(); ++Index)
1091   Объявляет — const FGeneratedWrappedMethodParameter& ParamDef = InParamDef[Index];
1093   Объявляет — PyObject* ParsedArg = nullptr;
1094   Если (RemainingKeywords > 0)
1096     Записывает в ParsedArg значение PyDict_GetItemString(InKwds, ParamDef.ParamName.GetData())
1099   Если (ParsedArg)
1101     Операция — --RemainingKeywords
1102     Если (Index < NumArgs)
1104       Вызывает PyErr_Format(PyExc_TypeError, "%s() argument given by name ('%s') and position (%d)", InPyMethodName, ParamDef.ParamName.GetData(), Index + 1)
1105       Возвращает false
1108   Иначе
1108     Если (RemainingKeywords > 0 && PyErr_Occurred())
1110       Возвращает false
1112     Иначе
1112       Если (Index < NumArgs)
1114         Записывает в ParsedArg значение PyTuple_GET_ITEM(InArgs, Index)
1117   Если (ParsedArg || ParamDef.ParamDefaultValue.IsSet())
1119     Вызывает OutPyParams.Add(ParsedArg)
1120     Переходит к следующей итерации — continue;
1123   Вызывает PyErr_Format(PyExc_TypeError, "%s() required argument '%s' (pos %d) not found", InPyMethodName, ParamDef.ParamName.GetData(), Index + 1)
1124   Возвращает false
1128 Если (RemainingKeywords > 0)
1130   Объявляет — PyObject* Key = nullptr;
1131   Объявляет — PyObject* Value = nullptr;
1132   Объявляет — Py_ssize_t Index = 0;
1133   Цикл с условием — while (PyDict_Next(InKwds, &Index, &Key, &Value))
1135     Объявляет — const FUTF8Buffer Keyword = TCHARToUTF8Buffer(*PyUtil::PyObjectToUEString(Key));
1136     Объявляет — const bool bIsExpected = InParamDef.ContainsByPredicate([&Keyword](const FGeneratedWrappedMethodParameter& ParamDef) { return FCStringAnsi::Strcmp(Keyword.GetData(), ParamDef.ParamName.GetData()) == 0; });
1141     Если (!bIsExpected)
1143       Вызывает PyErr_Format(PyExc_TypeError, "%s() '%s' is an invalid keyword argument for this function", InPyMethodName, Keyword.GetData())
1144       Возвращает false
1149 Возвращает true
```

<a id="sym-315050"></a>

## PyGenUtil::ParseMethodParameters::__anon4a51ce590702

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1137 · function

```
PyGenUtil::ParseMethodParameters::__anon4a51ce590702(const FGeneratedWrappedMethodParameter& ParamDef)
```

Лямбда AST · строки 1137–1139

```
1136 Захват лямбды — [&Keyword]
1138 Возвращает FCStringAnsi::Strcmp(Keyword.GetData(), ParamDef.ParamName.GetData()) == 0
```

<a id="sym-315051"></a>

## PyGenUtil::PackReturnValues

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1152 · function

```
PyObject * PyGenUtil::PackReturnValues(const void * InBaseParamsAddr,const TArray<FGeneratedWrappedMethodParameter> & InOutputParams,const TCHAR * InErrorCtxt,const TCHAR * InCallingCtxt)
```

AST · строки 1152–1202

```
1154 Если (!InOutputParams.Num())
1156   Операция — Py_RETURN_NONE
1159 Объявляет — int32 ReturnPropIndex = 0;
1162 Если (InOutputParams.Num() > 1 && InOutputParams[0].ParamProp->HasAnyPropertyFlags(CPF_ReturnParm) && InOutputParams[0].ParamProp->IsA<FBoolProperty>())
1164   Объявляет — const FBoolProperty* BoolReturn = CastFieldChecked<const FBoolProperty>(InOutputParams[0].ParamProp);
1165   Объявляет — const bool bReturnValue = BoolReturn->GetPropertyValue(BoolReturn->ContainerPtrToValuePtr<void>(InBaseParamsAddr));
1166   Если (!bReturnValue)
1168     Операция — Py_RETURN_NONE
1171   Записывает в ReturnPropIndex значение 1
1175 Объявляет — const int32 NumPropertiesToPack = InOutputParams.Num() - ReturnPropIndex;
1176 Если (NumPropertiesToPack == 1)
1178   Объявляет — PyObject* OutParamPyObj = nullptr;
1179   Если (!PyConversion::PythonizeProperty_InContainer(InOutputParams[ReturnPropIndex].ParamProp, InBaseParamsAddr, 0, OutParamPyObj, EPyConversionMethod::Steal))
1181     Вызывает PyUtil::SetPythonError(PyExc_TypeError, InErrorCtxt, *FString::Printf(TEXT("Failed to convert return property '%s' (%s) when calling %s"), *InOutputParams[ReturnPropIndex].ParamProp->GetName(), *InOutputParams[ReturnPropIndex].ParamProp->GetClass()->GetName(), InCallingCtxt))
1182     Возвращает nullptr
1184   Возвращает OutParamPyObj
1186 Иначе
1188   Объявляет — int32 OutParamTupleIndex = 0;
1189   Объявляет — FPyObjectPtr OutParamTuple = FPyObjectPtr::StealReference(PyTuple_New(NumPropertiesToPack));
1190   Цикл — for (; ReturnPropIndex < InOutputParams.Num(); ++ReturnPropIndex)
1192     Объявляет — PyObject* OutParamPyObj = nullptr;
1193     Если (!PyConversion::PythonizeProperty_InContainer(InOutputParams[ReturnPropIndex].ParamProp, InBaseParamsAddr, 0, OutParamPyObj, EPyConversionMethod::Steal))
1195       Вызывает PyUtil::SetPythonError(PyExc_TypeError, InErrorCtxt, *FString::Printf(TEXT("Failed to convert return property '%s' (%s) when calling function %s"), *InOutputParams[ReturnPropIndex].ParamProp->GetName(), *InOutputParams[ReturnPropIndex].ParamProp->GetClass()->GetName(), InCallingCtxt))
1196       Возвращает nullptr
1198     Вызывает PyTuple_SetItem(OutParamTuple, OutParamTupleIndex++, OutParamPyObj)
1200   Возвращает OutParamTuple.Release()
```

<a id="sym-315052"></a>

## PyGenUtil::UnpackReturnValues

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1204 · function

```
bool PyGenUtil::UnpackReturnValues(PyObject * InRetVals,const FOutParmRec * InOutputParms,const TCHAR * InErrorCtxt,const TCHAR * InCallingCtxt)
```

AST · строки 1204–1276

```
1206 Если (!InOutputParms)
1208   Возвращает true
1211 Объявляет — const FOutParmRec* OutParamRec = InOutputParms;
1214 Если (OutParamRec->NextOutParm && OutParamRec->Property->HasAnyPropertyFlags(CPF_ReturnParm) && OutParamRec->Property->IsA<FBoolProperty>())
1216   Объявляет — const FBoolProperty* BoolReturn = CastFieldChecked<const FBoolProperty>(OutParamRec->Property);
1217   Объявляет — const bool bReturnValue = InRetVals != Py_None;
1218   Вызывает BoolReturn->SetPropertyValue(OutParamRec->PropAddr, bReturnValue)
1220   Если (!bReturnValue)
1223     Возвращает true
1226   Записывает в OutParamRec значение OutParamRec->NextOutParm
1227   Вызывает check(OutParamRec)
1231 Если (OutParamRec->NextOutParm == nullptr)
1233   Если (!PyConversion::NativizeProperty_Direct(InRetVals, OutParamRec->Property, OutParamRec->PropAddr))
1235     Вызывает PyUtil::SetPythonError(PyExc_TypeError, InErrorCtxt, *FString::Printf(TEXT("Failed to convert return property '%s' (%s) when calling %s"), *OutParamRec->Property->GetName(), *OutParamRec->Property->GetClass()->GetName(), InCallingCtxt))
1236     Возвращает false
1239 Иначе
1241   Если (!PyTuple_Check(InRetVals))
1243     Вызывает PyUtil::SetPythonError(PyExc_TypeError, InErrorCtxt, *FString::Printf(TEXT("Expected a 'tuple' return type, but got '%s' when calling %s"), *PyUtil::GetFriendlyTypename(InRetVals), InCallingCtxt))
1244     Возвращает false
1247   Вызывает check(OutParamRec->NextOutParm)
1248   Объявляет — int32 NumPropertiesToUnpack = 2;
1249   Цикл — for (const FOutParmRec* Tmp = OutParamRec->NextOutParm->NextOutParm; Tmp; Tmp = Tmp->NextOutParm)
1251     Операция — ++NumPropertiesToUnpack
1254   Объявляет — const int32 RetTupleSize = PyTuple_Size(InRetVals);
1255   Если (RetTupleSize != NumPropertiesToUnpack)
1257     Вызывает PyUtil::SetPythonError(PyExc_TypeError, InErrorCtxt, *FString::Printf(TEXT("Expected a 'tuple' return type containing '%d' items but got one containing '%d' items when calling %s"), NumPropertiesToUnpack, RetTupleSize, InCallingCtxt))
1258     Возвращает false
1261   Объявляет — int32 RetTupleIndex = 0;
1262   Тело цикла — do
1264     Объявляет — PyObject* RetVal = PyTuple_GetItem(InRetVals, RetTupleIndex++);
1265     Если (!PyConversion::NativizeProperty_Direct(RetVal, OutParamRec->Property, OutParamRec->PropAddr))
1267       Вызывает PyUtil::SetPythonError(PyExc_TypeError, InErrorCtxt, *FString::Printf(TEXT("Failed to convert return property '%s' (%s) when calling %s"), *OutParamRec->Property->GetName(), *OutParamRec->Property->GetClass()->GetName(), InCallingCtxt))
1268       Возвращает false
1270     Записывает в OutParamRec значение OutParamRec->NextOutParm
1262   Условие продолжения — (OutParamRec)
1275 Возвращает true
```

<a id="sym-315053"></a>

## PyGenUtil::InvokePythonCallableFromUnrealFunctionThunk

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1278 · function

```
bool PyGenUtil::InvokePythonCallableFromUnrealFunctionThunk(FPyObjectPtr InSelf,PyObject * InCallable,const UFunction * InFunc,UObject * Context,FFrame & Stack,RESULT_DECL)
```

AST с фрагментами · строки 1278–1416

```
1281 Объявляет — void* LocalStruct = FMemory_Alloca(FMath::Max<int32>(1, InFunc->GetStructureSize()));
1282 Вызывает InFunc->InitializeStruct(LocalStruct)
1283 Операция — ON_SCOPE_EXIT { InFunc->DestroyStruct(LocalStruct); }
1289 Объявляет — FOutParmRec* OutParms = nullptr;
1290 Объявляет — TArray<FPyObjectPtr, TInlineAllocator<4>> PyParams;
1293 Если (FProperty* ReturnProp = InFunc->GetReturnProperty())
1295   Объявляет — FOutParmRec* Out = (FOutParmRec*)FMemory_Alloca(sizeof(FOutParmRec));
1296   Записывает в Out->Property значение ReturnProp
1297   Записывает в Out->PropAddr значение (uint8*)RESULT_PARAM
1300   Записывает в Out->NextOutParm значение OutParms
1301   Записывает в OutParms значение Out
1305 Объявляет — bool bProcessedInputs = true;
1307 Объявляет — int32 ArgIndex = 0;
1308 Объявляет — FOutParmRec** LastOut = &OutParms;
1312 Цикл — for (TFieldIterator<FProperty> ParamIt(InFunc); ParamIt; ++ParamIt)
1314   Объявляет — FProperty* Param = *ParamIt;
1317   Если (Param->HasAnyPropertyFlags(CPF_ReturnParm))
1319     Переходит к следующей итерации — continue;
1323   Записывает в Stack.MostRecentPropertyAddress значение nullptr
1324   Записывает в Stack.MostRecentPropertyContainer значение nullptr
1325   Объявляет — void* LocalValue = Param->ContainerPtrToValuePtr<void>(LocalStruct);
1326   Вызывает Stack.StepCompiledIn(LocalValue, Param->GetClass())
1329   Объявляет — void* ValueAddress = LocalValue;
1330   Если (Param->HasAnyPropertyFlags(CPF_OutParm) && Stack.MostRecentPropertyAddress)
1332     Записывает в ValueAddress значение Stack.MostRecentPropertyAddress
1336   Если (PyUtil::IsOutputParameter(Param))
1338     Вызывает CA_SUPPRESS(6263)
1339     Объявляет — FOutParmRec* Out = (FOutParmRec*)FMemory_Alloca(sizeof(FOutParmRec));
1340     Записывает в Out->Property значение Param
1341     Записывает в Out->PropAddr значение (uint8*)ValueAddress
1342     Записывает в Out->NextOutParm значение nullptr
1345     Если (*LastOut)
1347       Записывает в (*LastOut)->NextOutParm значение Out
1348       Записывает в LastOut значение &(*LastOut)->NextOutParm
1350     Иначе
1352       Записывает в *LastOut значение Out
1357   Если (PyUtil::IsInputParameter(Param))
1359     Объявляет — FPyObjectPtr& PyParam = PyParams.AddDefaulted_GetRef();
1360     Если (!PyConversion::PythonizeProperty_Direct(Param, ValueAddress, PyParam.Get()))
1362       Вызывает PyUtil::SetPythonError(PyExc_TypeError, InCallable ? *PyUtil::GetErrorContext(InCallable) : TEXT("<null>"), *FString::Printf(TEXT("Failed to convert argument at pos '%d' when calling function '%s' on '%s'"), ArgIndex + 1, *InFunc->GetName(), *P_THIS_OBJECT->GetName()))
1363       Записывает в bProcessedInputs значение false
1365     Операция — ++ArgIndex
1371 Если (Stack.Code)
1373   Вызывает checkSlow(*Stack.Code == EX_EndFunctionParms)
1374   Операция — ++Stack.Code
1379 Если (!bProcessedInputs || !InCallable)
1381   Возвращает false
1384 Объявляет — TGuardValue<bool> IsRunningUserScriptGuard(UE::Python::Private::GIsRunningUserScript, true);
1387 Объявляет — FPyObjectPtr PyArgs;
1388 Если (InSelf || PyParams.Num() > 0)
1390   Объявляет — const int32 PyParamOffset = (InSelf ? 1 : 0);
1391   Записывает в PyArgs значение FPyObjectPtr::StealReference(PyTuple_New(PyParams.Num() + PyParamOffset))
1392   Если (InSelf)
1394     Вызывает PyTuple_SetItem(PyArgs, 0, InSelf.Release())
1396   Цикл — for (int32 PyParamIndex = 0; PyParamIndex < PyParams.Num(); ++PyParamIndex)
1398     Вызывает PyTuple_SetItem(PyArgs, PyParamIndex + PyParamOffset, PyParams[PyParamIndex].Release())
1403 Объявляет — FPyObjectPtr RetVals = FPyObjectPtr::StealReference(PyObject_CallObject(InCallable, PyArgs));
1404 Если (!RetVals)
1406   Возвращает false
1410 Если (!UnpackReturnValues(RetVals, OutParms, *PyUtil::GetErrorContext(InCallable), *FString::Printf(TEXT("function '%s' on '%s'"), *InFunc->GetName(), *P_THIS_OBJECT->GetName())))
1412   Возвращает false
1415 Возвращает true
```

<a id="sym-315054"></a>

## PyGenUtil::GetPropertyValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1418 · function

```
PyObject * PyGenUtil::GetPropertyValue(const UStruct * InStruct,const void * InStructData,const FGeneratedWrappedProperty & InPropDef,const char * InAttributeName,PyObject * InOwnerPyObject,const TCHAR * InErrorCtxt)
```

AST · строки 1418–1441

```
1421 Если (InStruct && InPropDef.Prop && InPropDef.DeprecationMessage.IsSet())
1424   Объявляет — const FString FormattedDeprecationMessage = FString::Printf(TEXT("Property '%s' on '%s' is deprecated: %s"), UTF8_TO_TCHAR(InAttributeName), *InStruct->GetName(), *InPropDef.DeprecationMessage.GetValue());
1425   Если (InPropDef.Prop->HasAnyPropertyFlags(CPF_Deprecated))
1427     Вызывает PyUtil::SetPythonError(PyExc_DeprecationWarning, InErrorCtxt, *FormattedDeprecationMessage)
1428     Возвращает nullptr
1430   Иначе
1432     Если (PyUtil::SetPythonWarning(PyExc_DeprecationWarning, InErrorCtxt, *FormattedDeprecationMessage) == -1)
1435       Возвращает nullptr
1440 Возвращает PyUtil::GetPropertyValue(InStruct, InStructData, InPropDef.Prop, InAttributeName, InOwnerPyObject, InErrorCtxt)
```

<a id="sym-315055"></a>

## PyGenUtil::SetPropertyValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1443 · function

```
int PyGenUtil::SetPropertyValue(const UStruct * InStruct,void * InStructData,PyObject * InValue,const FGeneratedWrappedProperty & InPropDef,const char * InAttributeName,const FPropertyAccessChangeNotify * InChangeNotify,const uint64 InReadOnlyFlags,const bool InOwnerIsTemplate,const TCHAR * InErrorCtxt,const TConstArrayView<void * > & InArchetypeInstContainers)
```

AST · строки 1443–1466

```
1446 Если (InStruct && InPropDef.Prop && InPropDef.DeprecationMessage.IsSet())
1449   Объявляет — const FString FormattedDeprecationMessage = FString::Printf(TEXT("Property '%s' on '%s' is deprecated: %s"), UTF8_TO_TCHAR(InAttributeName), *InStruct->GetName(), *InPropDef.DeprecationMessage.GetValue());
1450   Если (InPropDef.Prop->HasAnyPropertyFlags(CPF_Deprecated))
1452     Вызывает PyUtil::SetPythonError(PyExc_DeprecationWarning, InErrorCtxt, *FormattedDeprecationMessage)
1453     Возвращает -1
1455   Иначе
1457     Если (PyUtil::SetPythonWarning(PyExc_DeprecationWarning, InErrorCtxt, *FormattedDeprecationMessage) == -1)
1460       Возвращает -1
1465 Возвращает PyUtil::SetPropertyValue(InStruct, InStructData, InValue, InPropDef.Prop, InAttributeName, InChangeNotify, InReadOnlyFlags, InOwnerIsTemplate, InErrorCtxt, InArchetypeInstContainers)
```

<a id="sym-315056"></a>

## PyGenUtil::BuildFunctionDocString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1468 · function

```
FString PyGenUtil::BuildFunctionDocString(const UFunction * InFunc,const FString & InFuncPythonName,const TArray<FGeneratedWrappedMethodParameter> & InInputParams,const TArray<FGeneratedWrappedMethodParameter> & InOutputParams,const bool * InStaticOverride)
```

AST · строки 1468–1535

```
1470 Объявляет — const bool bIsStatic = (InStaticOverride) ? *InStaticOverride : InFunc->HasAnyFunctionFlags(FUNC_Static);
1472 Объявляет — FString FunctionDeclDocString = FString::Printf(TEXT("%s.%s("), (bIsStatic ? TEXT("X") : TEXT("x")), *InFuncPythonName);
1473 Перебор — for (const FGeneratedWrappedMethodParameter& InputParam : InInputParams)
1475   Если (FunctionDeclDocString[FunctionDeclDocString.Len() - 1] != TEXT('('))
1477     Обновляет FunctionDeclDocString операцией += с TEXT(", ")
1479   Обновляет FunctionDeclDocString операцией += с UTF8_TO_TCHAR(InputParam.ParamName.GetData())
1480   Если (InputParam.ParamDefaultValue.IsSet())
1482     Обновляет FunctionDeclDocString операцией += с TEXT('=')
1483     Обновляет FunctionDeclDocString операцией += с PythonizeDefaultValue(InputParam.ParamProp, InputParam.ParamDefaultValue.GetValue())
1486 Обновляет FunctionDeclDocString операцией += с TEXT(") -> ")
1488 Если (InOutputParams.Num() > 0)
1491   Объявляет — int32 IndexOffset = 0;
1492   Если (InOutputParams.Num() > 1)
1494     Если (InOutputParams[0].ParamProp->HasAnyPropertyFlags(CPF_ReturnParm) && InOutputParams[0].ParamProp->IsA<FBoolProperty>())
1496       Операция — ++IndexOffset
1500   Если (InOutputParams.Num() - IndexOffset == 1)
1502     Обновляет FunctionDeclDocString операцией += с GetPropertyTypePythonName(InOutputParams[IndexOffset].ParamProp)
1504   Иначе
1506     Объявляет — const bool bHasReturnValue = InOutputParams[0].ParamProp->HasAnyPropertyFlags(CPF_ReturnParm);
1507     Обновляет FunctionDeclDocString операцией += с TEXT('(')
1508     Цикл — for (int32 OutParamIndex = IndexOffset; OutParamIndex < InOutputParams.Num(); ++OutParamIndex)
1510       Если (OutParamIndex > IndexOffset)
1512         Обновляет FunctionDeclDocString операцией += с TEXT(", ")
1514       Если (OutParamIndex > 0 || !bHasReturnValue)
1516         Обновляет FunctionDeclDocString операцией += с UTF8_TO_TCHAR(InOutputParams[OutParamIndex].ParamName.GetData())
1517         Обновляет FunctionDeclDocString операцией += с TEXT('=')
1519       Обновляет FunctionDeclDocString операцией += с GetPropertyTypePythonName(InOutputParams[OutParamIndex].ParamProp)
1521     Обновляет FunctionDeclDocString операцией += с TEXT(')')
1524   Если (IndexOffset > 0)
1526     Обновляет FunctionDeclDocString операцией += с TEXT(" or None")
1529 Иначе
1531   Обновляет FunctionDeclDocString операцией += с TEXT("None")
1534 Возвращает FunctionDeclDocString
```

<a id="sym-315057"></a>

## PyGenUtil::IsScriptExposedClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1537 · function

```
bool PyGenUtil::IsScriptExposedClass(const UClass * InClass)
```

AST · строки 1537–1558

```
1539 Цикл — for (const UClass* ParentClass = InClass; ParentClass; ParentClass = ParentClass->GetSuperClass())
1541   Если (IsBlueprintGeneratedClass(ParentClass))
1543     Возвращает true
1546   Если (ParentClass->GetBoolMetaData(BlueprintTypeMetaDataKey) || ParentClass->HasMetaData(BlueprintSpawnableComponentMetaDataKey))
1548     Возвращает true
1551   Если (ParentClass->GetBoolMetaData(NotBlueprintTypeMetaDataKey))
1553     Возвращает false
1557 Возвращает false
```

<a id="sym-315058"></a>

## PyGenUtil::IsScriptExposedStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1560 · function

```
bool PyGenUtil::IsScriptExposedStruct(const UScriptStruct * InStruct)
```

AST · строки 1560–1581

```
1562 Цикл — for (const UScriptStruct* ParentStruct = InStruct; ParentStruct; ParentStruct = Cast<UScriptStruct>(ParentStruct->GetSuperStruct()))
1564   Если (IsBlueprintGeneratedStruct(ParentStruct))
1566     Возвращает true
1569   Если (ParentStruct->GetBoolMetaData(BlueprintTypeMetaDataKey))
1571     Возвращает true
1574   Если (ParentStruct->GetBoolMetaData(NotBlueprintTypeMetaDataKey))
1576     Возвращает false
1580 Возвращает false
```

<a id="sym-315059"></a>

## PyGenUtil::IsScriptExposedEnum

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1583 · function

```
bool PyGenUtil::IsScriptExposedEnum(const UEnum * InEnum)
```

AST · строки 1583–1601

```
1585 Если (IsBlueprintGeneratedEnum(InEnum))
1587   Возвращает true
1590 Если (InEnum->GetBoolMetaData(BlueprintTypeMetaDataKey))
1592   Возвращает true
1595 Если (InEnum->GetBoolMetaData(NotBlueprintTypeMetaDataKey))
1597   Возвращает false
1600 Возвращает false
```

<a id="sym-315060"></a>

## PyGenUtil::IsScriptExposedEnumEntry

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1603 · function

```
bool PyGenUtil::IsScriptExposedEnumEntry(const UEnum * InEnum,int32 InEnumEntryIndex)
```

AST · строки 1603–1607

```
1605 Возвращает InEnumEntryIndex != INDEX_NONE && !InEnum->HasMetaData(HiddenMetaDataKey, InEnumEntryIndex)
```

<a id="sym-315061"></a>

## PyGenUtil::IsScriptExposedProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1609 · function

```
bool PyGenUtil::IsScriptExposedProperty(const FProperty * InProp)
```

AST · строки 1609–1613

```
1611 Возвращает !InProp->HasMetaData(ScriptNoExportMetaDataKey) && InProp->HasAnyPropertyFlags(CPF_BlueprintVisible | CPF_BlueprintAssignable)
```

<a id="sym-315062"></a>

## PyGenUtil::IsScriptExposedFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1615 · function

```
bool PyGenUtil::IsScriptExposedFunction(const UFunction * InFunc)
```

AST · строки 1615–1625

```
1617 Возвращает !InFunc->HasMetaData(ScriptNoExportMetaDataKey) && InFunc->HasAnyFunctionFlags(FUNC_BlueprintCallable | FUNC_BlueprintEvent) && !InFunc->HasMetaData(BlueprintGetterMetaDataKey) && !InFunc->HasMetaData(BlueprintSetterMetaDataKey) && !InFunc->HasMetaData(BlueprintInternalUseOnlyMetaDataKey) && !InFunc->HasMetaData(CustomThunkMetaDataKey) && !InFunc->HasMetaData(NativeBreakFuncMetaDataKey) && !InFunc->HasMetaData(NativeMakeFuncMetaDataKey)
```

<a id="sym-315063"></a>

## PyGenUtil::HasScriptExposedFields

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1627 · function

```
bool PyGenUtil::HasScriptExposedFields(const UStruct * InStruct)
```

AST · строки 1627–1648

```
1629 Цикл — for (TFieldIterator<const UFunction> FieldIt(InStruct); FieldIt; ++FieldIt)
1631   Объявляет — const UFunction* Func = *FieldIt;
1632   Если (IsScriptExposedFunction(Func))
1634     Возвращает true
1638 Цикл — for (TFieldIterator<const FProperty> FieldIt(InStruct); FieldIt; ++FieldIt)
1640   Объявляет — const FProperty* Prop = *FieldIt;
1641   Если (IsScriptExposedProperty(Prop))
1643     Возвращает true
1647 Возвращает false
```

<a id="sym-315064"></a>

## PyGenUtil::IsBlueprintGeneratedClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1650 · function

```
bool PyGenUtil::IsBlueprintGeneratedClass(const UClass * InClass)
```

AST · строки 1650–1655

```
1653 Объявляет — const UObject* ClassObject = InClass;
1654 Возвращает ClassObject->IsA<UBlueprintGeneratedClass>()
```

<a id="sym-315065"></a>

## PyGenUtil::IsBlueprintGeneratedStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1657 · function

```
bool PyGenUtil::IsBlueprintGeneratedStruct(const UScriptStruct * InStruct)
```

AST · строки 1657–1660

```
1659 Возвращает InStruct->IsA<UUserDefinedStruct>()
```

<a id="sym-315066"></a>

## PyGenUtil::IsBlueprintGeneratedEnum

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1662 · function

```
bool PyGenUtil::IsBlueprintGeneratedEnum(const UEnum * InEnum)
```

AST · строки 1662–1665

```
1664 Возвращает InEnum->IsA<UUserDefinedEnum>()
```

<a id="sym-315067"></a>

## PyGenUtil::IsDeprecatedClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1667 · function

```
bool PyGenUtil::IsDeprecatedClass(const UClass * InClass,FString * OutDeprecationMessage)
```

AST · строки 1667–1684

```
1669 Если (InClass->HasAnyClassFlags(CLASS_Deprecated))
1671   Если (OutDeprecationMessage)
1673     Записывает в *OutDeprecationMessage значение InClass->GetMetaData(DeprecationMessageMetaDataKey)
1674     Если (OutDeprecationMessage->IsEmpty())
1676       Записывает в *OutDeprecationMessage значение FString::Printf(TEXT("Class '%s' is deprecated."), *InClass->GetName())
1680   Возвращает true
1683 Возвращает false
```

<a id="sym-315068"></a>

## PyGenUtil::IsDeprecatedProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1686 · function

```
bool PyGenUtil::IsDeprecatedProperty(const FProperty * InProp,FString * OutDeprecationMessage)
```

AST · строки 1686–1703

```
1688 Если (InProp->HasMetaData(DeprecatedPropertyMetaDataKey))
1690   Если (OutDeprecationMessage)
1692     Записывает в *OutDeprecationMessage значение InProp->GetMetaData(DeprecationMessageMetaDataKey)
1693     Если (OutDeprecationMessage->IsEmpty())
1695       Записывает в *OutDeprecationMessage значение FString::Printf(TEXT("Property '%s' is deprecated."), *InProp->GetName())
1699   Возвращает true
1702 Возвращает false
```

<a id="sym-315069"></a>

## PyGenUtil::IsDeprecatedFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1705 · function

```
bool PyGenUtil::IsDeprecatedFunction(const UFunction * InFunc,FString * OutDeprecationMessage)
```

AST · строки 1705–1722

```
1707 Если (InFunc->HasMetaData(DeprecatedFunctionMetaDataKey))
1709   Если (OutDeprecationMessage)
1711     Записывает в *OutDeprecationMessage значение InFunc->GetMetaData(DeprecationMessageMetaDataKey)
1712     Если (OutDeprecationMessage->IsEmpty())
1714       Записывает в *OutDeprecationMessage значение FString::Printf(TEXT("Function '%s' is deprecated."), *InFunc->GetName())
1718   Возвращает true
1721 Возвращает false
```

<a id="sym-315070"></a>

## PyGenUtil::GetExportedInterfacesForClass_Recursive

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1724 · function

```
void PyGenUtil::GetExportedInterfacesForClass_Recursive(const UClass * InInterface,TSet<const UClass * > & InOutProcessedInterfaces,TArray<const UClass * > & InOutExportedInterfaces)
```

AST · строки 1724–1756

```
1726 Вызывает check(InInterface->HasAnyClassFlags(CLASS_Interface))
1729 Объявляет — bool bAlreadyProcessed = false;
1730 Вызывает InOutProcessedInterfaces.Add(InInterface, &bAlreadyProcessed)
1731 Если (bAlreadyProcessed)
1733   Завершает вызов без значения
1737 Если (!ShouldExportClass(InInterface))
1739   Завершает вызов без значения
1742 Вызывает InOutExportedInterfaces.Add(InInterface)
1744 Цикл — for (UClass* SuperClass = InInterface->GetSuperClass(); SuperClass && SuperClass->HasAnyClassFlags(CLASS_Interface); SuperClass = SuperClass->GetSuperClass() )
1749   Вызывает GetExportedInterfacesForClass_Recursive(SuperClass, InOutProcessedInterfaces, InOutExportedInterfaces)
1752 Перебор — for (const FImplementedInterface& Interface : InInterface->Interfaces)
1754   Вызывает GetExportedInterfacesForClass_Recursive(Interface.Class, InOutProcessedInterfaces, InOutExportedInterfaces)
```

<a id="sym-315071"></a>

## PyGenUtil::GetExportedInterfacesForClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1758 · function

```
TArray<const UClass * > PyGenUtil::GetExportedInterfacesForClass(const UClass * InClass)
```

AST · строки 1758–1767

```
1760 Объявляет — TSet<const UClass*> ProcessedInterfaces;
1761 Объявляет — TArray<const UClass*> ExportedInterfaces;
1762 Перебор — for (const FImplementedInterface& Interface : InClass->Interfaces)
1764   Вызывает GetExportedInterfacesForClass_Recursive(Interface.Class, ProcessedInterfaces, ExportedInterfaces)
1766 Возвращает ExportedInterfaces
```

<a id="sym-315072"></a>

## PyGenUtil::ShouldExportClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1769 · function

```
bool PyGenUtil::ShouldExportClass(const UClass * InClass)
```

AST · строки 1769–1772

```
1771 Возвращает InClass->GetOuter()->IsA<UPackage>() && (IsScriptExposedClass(InClass) || HasScriptExposedFields(InClass))
```

<a id="sym-315073"></a>

## PyGenUtil::ShouldExportStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1774 · function

```
bool PyGenUtil::ShouldExportStruct(const UScriptStruct * InStruct)
```

AST · строки 1774–1793

```
1792 Возвращает InStruct->GetOuter()->IsA<UPackage>() && (IsScriptExposedStruct(InStruct) || HasScriptExposedFields(InStruct))
```

<a id="sym-315074"></a>

## PyGenUtil::ShouldExportEnum

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1795 · function

```
bool PyGenUtil::ShouldExportEnum(const UEnum * InEnum)
```

AST · строки 1795–1798

```
1797 Возвращает InEnum->GetOuter()->IsA<UPackage>() && IsScriptExposedEnum(InEnum)
```

<a id="sym-315075"></a>

## PyGenUtil::ShouldExportEnumEntry

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1800 · function

```
bool PyGenUtil::ShouldExportEnumEntry(const UEnum * InEnum,int32 InEnumEntryIndex)
```

Возвращает результат IsScriptExposedEnumEntry с аргументами InEnum, InEnumEntryIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1800–1803

```
1802 Возвращает IsScriptExposedEnumEntry(InEnum, InEnumEntryIndex)
```

<a id="sym-315076"></a>

## PyGenUtil::ShouldExportProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1805 · function

```
bool PyGenUtil::ShouldExportProperty(const FProperty * InProp)
```

AST · строки 1805–1809

```
1807 Объявляет — const bool bCanScriptExport = !InProp->HasMetaData(ScriptNoExportMetaDataKey);
1808 Возвращает bCanScriptExport && (IsScriptExposedProperty(InProp) || IsDeprecatedProperty(InProp))
```

<a id="sym-315077"></a>

## PyGenUtil::ShouldExportEditorOnlyProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1811 · function

```
bool PyGenUtil::ShouldExportEditorOnlyProperty(const FProperty * InProp)
```

AST · строки 1811–1815

```
1813 Объявляет — const bool bCanScriptExport = !InProp->HasMetaData(ScriptNoExportMetaDataKey);
1814 Возвращает bCanScriptExport && GIsEditor && (InProp->HasAnyPropertyFlags(CPF_Edit) || IsDeprecatedProperty(InProp))
```

<a id="sym-315078"></a>

## PyGenUtil::ShouldExportFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1817 · function

```
bool PyGenUtil::ShouldExportFunction(const UFunction * InFunc)
```

Возвращает результат IsScriptExposedFunction с аргументами InFunc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1817–1820

```
1819 Возвращает IsScriptExposedFunction(InFunc)
```

<a id="sym-315079"></a>

## PyGenUtil::IsValidName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1822 · function

```
bool PyGenUtil::IsValidName(FStringView InName,FText * OutError)
```

AST · строки 1822–1857

```
1824 Если (InName.Len() == 0)
1826   Если (OutError)
1828     Записывает в *OutError значение NSLOCTEXT("PyGenUtil", "InvalidName_EmptyName", "Name is empty")
1830   Возвращает false
1835 Если (FChar::IsDigit(InName[0]))
1837   Если (OutError)
1839     Записывает в *OutError значение NSLOCTEXT("PyGenUtil", "InvalidName_LeadingDigit", "Name starts with a digit which is invalid for Python")
1841   Возвращает false
1844 Перебор — for (const TCHAR Char : InName)
1846   Если (!FChar::IsAlnum(Char) && Char != TEXT('_'))
1848     Если (OutError)
1850       Записывает в *OutError значение FText::Format(NSLOCTEXT("PyGenUtil", "InvalidName_RestrictedCharacter", "Name contains '{0}' which is invalid for Python"), FText::AsCultureInvariant(FString::ConstructFromPtrSize(&Char, 1)))
1852     Возвращает false
1856 Возвращает true
```

<a id="sym-315080"></a>

## PyGenUtil::PythonizeName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1859 · function

```
FString PyGenUtil::PythonizeName(FStringView InName,const EPythonizeNameCase InNameCase)
```

AST · строки 1859–1949

```
1861 Объявляет — static const TSet<FString, FCaseSensitiveStringSetFuncs> ReservedKeywords = { TEXT("and"), TEXT("as"), TEXT("assert"), TEXT("async"), TEXT("break"), TEXT("class"), TEXT("continue"), TEXT("def"), TEXT("del"), TEXT("elif"), TEXT("else"), TEXT("except"), TEXT("finally"), TEXT("for"), TEXT("from"), TEXT("global"), TEXT("if"), TEXT("import"), TEXT("in"), TEXT("is"), TEXT("lambda"), TEXT("nonlocal"), TEXT("not"), TEXT("or"), TEXT("pass"), TEXT("raise"), TEXT("return"), TEXT("try"), TEXT("while"), TEXT("with"), TEXT("yield"), TEXT("property"), };
1896 Объявляет — FString PythonizedName;
1897 Вызывает PythonizedName.Reserve(InName.Len() + 10)
1899 Если (!NameBreakIterator.IsValid())
1901   Записывает в NameBreakIterator значение FBreakIterator::CreateCamelCaseBreakIterator()
1904 Вызывает NameBreakIterator->SetStringRef(InName)
1905 Цикл — for (int32 PrevBreak = 0, NameBreak = NameBreakIterator->MoveToNext(); NameBreak != INDEX_NONE; NameBreak = NameBreakIterator->MoveToNext())
1907   Объявляет — const int32 OrigPythonizedNameLen = PythonizedName.Len();
1910   Если (OrigPythonizedNameLen > 0 && PythonizedName[OrigPythonizedNameLen - 1] != TEXT('_'))
1912     Обновляет PythonizedName операцией += с TEXT('_')
1916   Вызывает PythonizedName.AppendChars(&InName[PrevBreak], NameBreak - PrevBreak)
1919   Цикл с условием — while (PythonizedName.Len() > OrigPythonizedNameLen)
1921     Объявляет — const int32 CharIndex = PythonizedName.Len() - 1;
1922     Если (PythonizedName[CharIndex] != TEXT('_'))
1924       Выходит из ближайшего цикла или switch — break;
1926     Вызывает PythonizedName.RemoveAt(CharIndex, EAllowShrinking::No)
1929   Записывает в PrevBreak значение NameBreak
1931 Вызывает NameBreakIterator->ClearString()
1933 Если (InNameCase == EPythonizeNameCase::Lower)
1935   Вызывает PythonizedName.ToLowerInline()
1937 Иначе
1937   Если (InNameCase == EPythonizeNameCase::Upper)
1939     Вызывает PythonizedName.ToUpperInline()
1943 Если (ReservedKeywords.Contains(PythonizedName))
1945   Обновляет PythonizedName операцией += с TEXT('_')
1948 Возвращает PythonizedName
```

<a id="sym-315081"></a>

## PyGenUtil::PythonizePropertyName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1951 · function

```
FString PyGenUtil::PythonizePropertyName(FStringView InName,const EPythonizeNameCase InNameCase)
```

AST · строки 1951–1982

```
1953 Объявляет — int32 NameOffset = 0;
1955 Цикл — for (;;)
1958   Если (InName.Len() - NameOffset >= 2 && InName[NameOffset] == TEXT('b') && FChar::IsUpper(InName[NameOffset + 1]))
1960     Обновляет NameOffset операцией += с 1
1961     Переходит к следующей итерации — continue;
1965   Если (InName.Len() - NameOffset >= 3 && InName[NameOffset] == TEXT('I') && InName[NameOffset + 1] == TEXT('n') && FChar::IsUpper(InName[NameOffset + 2]))
1967     Обновляет NameOffset операцией += с 2
1968     Переходит к следующей итерации — continue;
1972   Выходит из ближайшего цикла или switch — break;
1975 Объявляет — FString PythonPropertyName = PythonizeName(NameOffset ? InName.RightChop(NameOffset) : InName, InNameCase);
1976 Если (PythonPropertyName == TEXTVIEW("self"))
1978   Вызывает PythonPropertyName.InsertAt(0, TEXT('_'))
1981 Возвращает PythonPropertyName
```

<a id="sym-315082"></a>

## PyGenUtil::PythonizePropertyTooltip

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1984 · function

```
FString PyGenUtil::PythonizePropertyTooltip(const FParsedTooltip & InTooltip,const FProperty * InProp,const uint64 InReadOnlyFlags)
```

AST · строки 1984–1987

```
1986 Возвращает PythonizeTooltip(InTooltip, FPythonizeTooltipContext(InProp, InReadOnlyFlags))
```

<a id="sym-315083"></a>

## PyGenUtil::PythonizeFunctionTooltip

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1989 · function

```
FString PyGenUtil::PythonizeFunctionTooltip(const FParsedTooltip & InTooltip,const UFunction * InFunc,const TSet<FName> & ParamsToIgnore)
```

AST · строки 1989–1992

```
1991 Возвращает PythonizeTooltip(InTooltip, FPythonizeTooltipContext(InFunc, ParamsToIgnore))
```

<a id="sym-315084"></a>

## PyGenUtil::PythonizeTooltip

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 1994 · function

```
FString PyGenUtil::PythonizeTooltip(const FParsedTooltip & InTooltip,const FPythonizeTooltipContext & InContext)
```

AST с фрагментами · строки 1994–2176

```
1998 Объявляет — FString PythonizedTooltip;
1999 Вызывает PythonizedTooltip.Reserve(InTooltip.SourceTooltipLen)
2002 Если (InContext.Prop)
2004   Обновляет PythonizedTooltip операцией += с TEXT('(')
2005   Вызывает AppendPropertyPythonType(InContext.Prop, PythonizedTooltip)
2006   Обновляет PythonizedTooltip операцией += с TEXT("): ")
2007   Вызывает AppendPropertyPythonReadWriteState(InContext.Prop, PythonizedTooltip, InContext.ReadOnlyFlags)
2008   Обновляет PythonizedTooltip операцией += с TEXT(' ')
2012 Обновляет PythonizedTooltip операцией += с InTooltip.BasicTooltipText
2013 Вызывает PythonizedTooltip.TrimEndInline()
2016 Если (!InContext.DeprecationMessage.IsEmpty())
2018   Обновляет PythonizedTooltip операцией += с LINE_TERMINATOR TEXT("deprecated: ")
2019   Обновляет PythonizedTooltip операцией += с InContext.DeprecationMessage
2023 Перебор — for (const FParsedTooltip::FMiscToken& MiscToken : InTooltip.MiscTokens)
2025   Обновляет PythonizedTooltip операцией += с LINE_TERMINATOR
2026   Обновляет PythonizedTooltip операцией += с MiscToken.TokenName.GetValue()
2027   Обновляет PythonizedTooltip операцией += с TEXT(": ")
2028   Обновляет PythonizedTooltip операцией += с MiscToken.TokenValue.GetValue()
2032 Если (InContext.Func)
2034   Объявляет — bool bIsBoolReturn = false;
2035   Объявляет — FParsedTooltip::FParamToken ReturnToken;
2036   Если (const FProperty* ReturnProp = InContext.Func->GetReturnProperty())
2038     Записывает в bIsBoolReturn значение ReturnProp->IsA<FBoolProperty>()
2039     Вызывает ReturnToken.ParamName.SetValue(ReturnProp->GetName())
2040     Вызывает ReturnToken.ParamType.SetValue(GetPropertyPythonType(ReturnProp))
2041     Вызывает ReturnToken.ParamComment.SetValue(InTooltip.ReturnToken.ParamComment.GetValue())
2044   Объявляет — FParsedTooltip::FParamTokensArray InputParamTokens;
2045   Объявляет — FParsedTooltip::FParamTokensArray OutputParamTokens;
2046   Цикл — for (TFieldIterator<const FProperty> ParamIt(InContext.Func); ParamIt; ++ParamIt)
2048     Объявляет — const FProperty* Param = *ParamIt;
2050     Если (InContext.ParamsToIgnore.Contains(Param->GetFName()))
2053       Переходит к следующей итерации — continue;
2056     Объявляет — TStringBuilder<FName::StringBufferSize> ParamNameStrBuffer;
2057     Вызывает Param->GetFName().ToString(ParamNameStrBuffer)
2058     Объявляет — FStringView ParamNameStr = ParamNameStrBuffer;
2060     Объявляет — const FParsedTooltip::FParamToken* ParsedParamToken = InTooltip.ParamTokens.FindByPredicate([ParamNameStr](const FParsedTooltip::FParamToken& InParamToken) { return InParamToken.ParamName.GetValue() == ParamNameStr; });
2065     Объявляет — auto PopulateFinalFuncParamToken = [ParamNameStr, ParsedParamToken](FParsedTooltip::FParamToken& InOutParamToken, const FProperty* InParam) { if (ParsedParamToken && ParsedParamToken->ParamName.GetValue().Equals(ParamNameStr, ESearchCase::CaseSensitive)) { // Name is cased correctly, so reference the parsed view to avoid a string copy InOutParamToken.ParamName.SetValue(ParsedParamToken->ParamName.GetValue()); } else { // Name is incorrect or missing, so copy the name with the correct case InOutParamToken.ParamName.SetValue(FString(ParamNameStr)); } InOutParamToken.ParamType.SetValue(GetPropertyPythonType(InParam)); if (ParsedParamToken) { InOutParamToken.ParamComment.SetValue(ParsedParamToken->ParamComment.GetValue()); } };
2086     Если (PyUtil::IsInputParameter(Param))
2088       Объявляет — FParsedTooltip::FParamToken& InputParamToken = InputParamTokens.AddDefaulted_GetRef();
2089       Вызывает PopulateFinalFuncParamToken(InputParamToken, Param)
2092     Если (PyUtil::IsOutputParameter(Param))
2094       Объявляет — FParsedTooltip::FParamToken& OutputParamToken = OutputParamTokens.AddDefaulted_GetRef();
2095       Вызывает PopulateFinalFuncParamToken(OutputParamToken, Param)
2100   Если (InputParamTokens.Num() > 0)
2102     Обновляет PythonizedTooltip операцией += LINE_TERMINATOR LINE_TERMINATOR с TEXT("Args:")
2104     Перебор — for (const FParsedTooltip::FParamToken& ParamToken : InputParamTokens)
2107       Обновляет PythonizedTooltip операцией += с LINE_TERMINATOR TEXT("    ")
2108       Обновляет PythonizedTooltip операцией += с PythonizePropertyName(ParamToken.ParamName.GetValue(), EPythonizeNameCase::Lower)
2110       Если (!ParamToken.ParamType.GetValue().IsEmpty())
2112         Обновляет PythonizedTooltip операцией += с TEXT(" (")
2113         Обновляет PythonizedTooltip операцией += с ParamToken.ParamType.GetValue()
2114         Обновляет PythonizedTooltip операцией += с TEXT(')')
2118       Обновляет PythonizedTooltip операцией += с TEXT(": ")
2119       Обновляет PythonizedTooltip операцией += с ParamToken.ParamComment.GetValue()
2124   Если (!ReturnToken.ParamName.GetValue().IsEmpty() || OutputParamTokens.Num() > 0)
2127     Обновляет PythonizedTooltip операцией += LINE_TERMINATOR LINE_TERMINATOR TEXT("Returns:") LINE_TERMINATOR с TEXT("    ")
2130     Объявляет — const int32 PreReturnLen = PythonizedTooltip.Len();
2132     Если (OutputParamTokens.Num() > 0)
2134       Обновляет PythonizedTooltip операцией += с (OutputParamTokens.Num() == 1 ? OutputParamTokens[0].ParamType.GetValue() : TEXT("tuple"))
2135       Если (bIsBoolReturn)
2137         Обновляет PythonizedTooltip операцией += с TEXT(" or None")
2140     Иначе
2142       Обновляет PythonizedTooltip операцией += с ReturnToken.ParamType.GetValue()
2145     Если (PythonizedTooltip.Len() > PreReturnLen)
2148       Обновляет PythonizedTooltip операцией += с TEXT(": ")
2151     Обновляет PythonizedTooltip операцией += с ReturnToken.ParamComment.GetValue()
2153     Перебор — for (const FParsedTooltip::FParamToken& ParamToken : OutputParamTokens)
2156       Обновляет PythonizedTooltip операцией += LINE_TERMINATOR LINE_TERMINATOR с TEXT("    ")
2157       Обновляет PythonizedTooltip операцией += с PythonizePropertyName(ParamToken.ParamName.GetValue(), EPythonizeNameCase::Lower)
2159       Если (!ParamToken.ParamType.GetValue().IsEmpty())
2161         Обновляет PythonizedTooltip операцией += с TEXT(" (")
2162         Обновляет PythonizedTooltip операцией += с ParamToken.ParamType.GetValue()
2163         Обновляет PythonizedTooltip операцией += с TEXT(')')
2167       Обновляет PythonizedTooltip операцией += с TEXT(": ")
2168       Обновляет PythonizedTooltip операцией += с ParamToken.ParamComment.GetValue()
2173 Вызывает PythonizedTooltip.TrimEndInline()
2175 Возвращает PythonizedTooltip
```

<a id="sym-315085"></a>

## PyGenUtil::PythonizeTooltip::__anon4a51ce590802

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 2061 · function

```
PyGenUtil::PythonizeTooltip::__anon4a51ce590802(const FParsedTooltip::FParamToken& InParamToken)
```

Лямбда AST · строки 2061–2063

```
2060 Захват лямбды — [ParamNameStr]
2062 Возвращает InParamToken.ParamName.GetValue() == ParamNameStr
```

<a id="sym-315086"></a>

## PyGenUtil::PythonizeTooltip::__anon4a51ce590902

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 2066 · function

```
PyGenUtil::PythonizeTooltip::__anon4a51ce590902(FParsedTooltip::FParamToken& InOutParamToken, const FProperty* InParam)
```

Лямбда AST · строки 2066–2084

```
2065 Захват лямбды — [ParamNameStr, ParsedParamToken]
2067 Если (ParsedParamToken && ParsedParamToken->ParamName.GetValue().Equals(ParamNameStr, ESearchCase::CaseSensitive))
2070   Вызывает InOutParamToken.ParamName.SetValue(ParsedParamToken->ParamName.GetValue())
2072 Иначе
2075   Вызывает InOutParamToken.ParamName.SetValue(FString(ParamNameStr))
2078 Вызывает InOutParamToken.ParamType.SetValue(GetPropertyPythonType(InParam))
2080 Если (ParsedParamToken)
2082   Вызывает InOutParamToken.ParamComment.SetValue(ParsedParamToken->ParamComment.GetValue())
```

<a id="sym-315087"></a>

## PyGenUtil::ParseTooltip

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 2178 · function

```
FParsedTooltip PyGenUtil::ParseTooltip(FStringView InTooltip)
```

AST · строки 2178–2309

```
2180 Объявляет — const FStringView SourceTooltip = InTooltip;
2181 Объявляет — int32 SourceTooltipParseIndex = 0;
2183 Объявляет — FParsedTooltip ParsedTooltip;
2184 Записывает в ParsedTooltip.SourceTooltipLen значение InTooltip.Len()
2185 Вызывает ParsedTooltip.BasicTooltipText.Reserve(SourceTooltip.Len())
2187 Объявляет — auto SkipToNextToken = [&SourceTooltip, &SourceTooltipParseIndex]() { while (SourceTooltipParseIndex < SourceTooltip.Len() && (FChar::IsWhitespace(SourceTooltip[SourceTooltipParseIndex]) || SourceTooltip[SourceTooltipParseIndex] == TEXT('-'))) { ++SourceTooltipParseIndex; } };
2195 Объявляет — auto ParseSimpleToken = [&SourceTooltip, &SourceTooltipParseIndex](FParsedTooltip::FTokenString& OutToken) { const int32 TokenStartIndex = SourceTooltipParseIndex; while (SourceTooltipParseIndex < SourceTooltip.Len() && !FChar::IsWhitespace(SourceTooltip[SourceTooltipParseIndex])) { ++SourceTooltipParseIndex; } OutToken.SimpleValue = SourceTooltip.Mid(TokenStartIndex, SourceTooltipParseIndex - TokenStartIndex); };
2205 Объявляет — auto ParseComplexToken = [&SourceTooltip, &SourceTooltipParseIndex](FParsedTooltip::FTokenString& OutToken) { int32 TokenStartIndex = SourceTooltipParseIndex; while (SourceTooltipParseIndex < SourceTooltip.Len() && SourceTooltip[SourceTooltipParseIndex] != TEXT('@')) { // Convert a new-line within a token to a space if (FChar::IsLinebreak(SourceTooltip[SourceTooltipParseIndex])) { // Can no longer process this as a simple token - copy what we've parsed so far and reset...
				if (TokenStartIndex != INDEX_NONE)
				{
					OutToken.ComplexValue = SourceTooltip.Mid(TokenStartIndex, SourceTooltipParseIndex - TokenStartIndex);
					TokenStartIndex = INDEX_NONE;
				}

				while (SourceTooltipParseIndex < SourceTooltip.Len() && FChar::IsLinebreak(SourceTooltip[SourceTooltipParseIndex]))
				{
					++SourceTooltipParseIndex;
				}

				while (SourceTooltipParseIndex < SourceTooltip.Len() && FChar::IsWhitespace(SourceTooltip[SourceTooltipParseIndex]))
				{
					++SourceTooltipParseIndex;
				}

				OutToken.ComplexValue += TEXT(' ');
			}

			// Sanity check in case the first character after the new-line is @
			if (SourceTooltipParseIndex < SourceTooltip.Len() && SourceTooltip[SourceTooltipParseIndex] != TEXT('@')) { if (TokenStartIndex == INDEX_NONE) { OutToken.ComplexValue += SourceTooltip[SourceTooltipParseIndex]; } ++SourceTooltipParseIndex; } } if (TokenStartIndex == INDEX_NONE) { OutToken.ComplexValue.TrimEndInline(); } else { OutToken.SimpleValue = SourceTooltip.Mid(TokenStartIndex, SourceTooltipParseIndex - TokenStartIndex); OutToken.SimpleValue.TrimEndInline(); } };
2256 Цикл с условием — while (SourceTooltipParseIndex < SourceTooltip.Len())
2258   Если (SourceTooltip[SourceTooltipParseIndex] == TEXT('@'))
2260     Операция — ++SourceTooltipParseIndex
2261     Если (SourceTooltip[SourceTooltipParseIndex] == TEXT('@'))
2264       Обновляет ParsedTooltip.BasicTooltipText операцией += с TEXT('@')
2265       Переходит к следующей итерации — continue;
2269     Объявляет — FParsedTooltip::FTokenString TokenName;
2270     Вызывает SkipToNextToken()
2271     Вызывает ParseSimpleToken(TokenName)
2273     Если (TokenName.GetValue() == TEXT("param"))
2275       Объявляет — FParsedTooltip::FParamToken& ParamToken = ParsedTooltip.ParamTokens.AddDefaulted_GetRef();
2278       Вызывает SkipToNextToken()
2279       Вызывает ParseSimpleToken(ParamToken.ParamName)
2282       Вызывает SkipToNextToken()
2283       Вызывает ParseComplexToken(ParamToken.ParamComment)
2285     Иначе
2285       Если (TokenName.GetValue() == TEXT("return") || TokenName.GetValue() == TEXT("returns"))
2288         Вызывает SkipToNextToken()
2289         Вызывает ParseComplexToken(ParsedTooltip.ReturnToken.ParamComment)
2291       Иначе
2293         Объявляет — FParsedTooltip::FMiscToken& MiscToken = ParsedTooltip.MiscTokens.AddDefaulted_GetRef();
2294         Записывает в MiscToken.TokenName значение MoveTemp(TokenName)
2297         Вызывает SkipToNextToken()
2298         Вызывает ParseComplexToken(MiscToken.TokenValue)
2301   Иначе
2304     Обновляет ParsedTooltip.BasicTooltipText операцией += с SourceTooltip[SourceTooltipParseIndex++]
2308 Возвращает ParsedTooltip
```

<a id="sym-315088"></a>

## PyGenUtil::ParseTooltip::__anon4a51ce590a02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 2188 · function

```
PyGenUtil::ParseTooltip::__anon4a51ce590a02()
```

Лямбда AST · строки 2188–2193

```
2187 Захват лямбды — [&SourceTooltip, &SourceTooltipParseIndex]
2189 Цикл с условием — while (SourceTooltipParseIndex < SourceTooltip.Len() && (FChar::IsWhitespace(SourceTooltip[SourceTooltipParseIndex]) || SourceTooltip[SourceTooltipParseIndex] == TEXT('-')))
2191   Операция — ++SourceTooltipParseIndex
```

<a id="sym-315089"></a>

## PyGenUtil::ParseTooltip::__anon4a51ce590b02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 2196 · function

```
PyGenUtil::ParseTooltip::__anon4a51ce590b02(FParsedTooltip::FTokenString& OutToken)
```

Лямбда AST · строки 2196–2203

```
2195 Захват лямбды — [&SourceTooltip, &SourceTooltipParseIndex]
2197 Объявляет — const int32 TokenStartIndex = SourceTooltipParseIndex;
2198 Цикл с условием — while (SourceTooltipParseIndex < SourceTooltip.Len() && !FChar::IsWhitespace(SourceTooltip[SourceTooltipParseIndex]))
2200   Операция — ++SourceTooltipParseIndex
2202 Записывает в OutToken.SimpleValue значение SourceTooltip.Mid(TokenStartIndex, SourceTooltipParseIndex - TokenStartIndex)
```

<a id="sym-315090"></a>

## PyGenUtil::ParseTooltip::__anon4a51ce590c02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 2206 · function

```
PyGenUtil::ParseTooltip::__anon4a51ce590c02(FParsedTooltip::FTokenString& OutToken)
```

Лямбда AST · строки 2206–2252

```
2205 Захват лямбды — [&SourceTooltip, &SourceTooltipParseIndex]
2207 Объявляет — int32 TokenStartIndex = SourceTooltipParseIndex;
2208 Цикл с условием — while (SourceTooltipParseIndex < SourceTooltip.Len() && SourceTooltip[SourceTooltipParseIndex] != TEXT('@'))
2211   Если (FChar::IsLinebreak(SourceTooltip[SourceTooltipParseIndex]))
2214     Если (TokenStartIndex != INDEX_NONE)
2216       Записывает в OutToken.ComplexValue значение SourceTooltip.Mid(TokenStartIndex, SourceTooltipParseIndex - TokenStartIndex)
2217       Записывает в TokenStartIndex значение INDEX_NONE
2220     Цикл с условием — while (SourceTooltipParseIndex < SourceTooltip.Len() && FChar::IsLinebreak(SourceTooltip[SourceTooltipParseIndex]))
2222       Операция — ++SourceTooltipParseIndex
2225     Цикл с условием — while (SourceTooltipParseIndex < SourceTooltip.Len() && FChar::IsWhitespace(SourceTooltip[SourceTooltipParseIndex]))
2227       Операция — ++SourceTooltipParseIndex
2230     Обновляет OutToken.ComplexValue операцией += с TEXT(' ')
2234   Если (SourceTooltipParseIndex < SourceTooltip.Len() && SourceTooltip[SourceTooltipParseIndex] != TEXT('@'))
2236     Если (TokenStartIndex == INDEX_NONE)
2238       Обновляет OutToken.ComplexValue операцией += с SourceTooltip[SourceTooltipParseIndex]
2240     Операция — ++SourceTooltipParseIndex
2243 Если (TokenStartIndex == INDEX_NONE)
2245   Вызывает OutToken.ComplexValue.TrimEndInline()
2247 Иначе
2249   Записывает в OutToken.SimpleValue значение SourceTooltip.Mid(TokenStartIndex, SourceTooltipParseIndex - TokenStartIndex)
2250   Вызывает OutToken.SimpleValue.TrimEndInline()
```

<a id="sym-315091"></a>

## PyGenUtil::PythonizeStructValueImpl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 2311 · prototype

```
void PyGenUtil::PythonizeStructValueImpl(const UScriptStruct * InStruct,const void * InStructValue,const EPythonizeFlags InFlags,FString & OutPythonDefaultValue)
```

[Разбор связанной реализации](symbols-0316.md#sym-315093)

<a id="sym-315092"></a>

## PyGenUtil::PythonizeValueImpl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 2313 · function

```
void PyGenUtil::PythonizeValueImpl(const FProperty * InProp,const void * InPropValue,const EPythonizeFlags InFlags,FString & OutPythonDefaultValue)
```

AST · строки 2313–2493

```
2315 Объявляет — static const bool bIsForDocString = false;
2317 Объявляет — const bool bIncludeUnrealNamespace = EnumHasAnyFlags(InFlags, EPythonizeFlags::IncludeUnrealNamespace);
2318 Объявляет — const bool bUseStrictTyping = EnumHasAnyFlags(InFlags, EPythonizeFlags::UseStrictTyping);
2320 Объявляет — const TCHAR* UnrealNamespace = bIncludeUnrealNamespace ? TEXT("unreal.") : TEXT("");
2322 Если (InProp->ArrayDim > 1)
2324   Обновляет OutPythonDefaultValue операцией += с bUseStrictTyping ? FString::Printf(TEXT("%sFixedArray.cast(%s, ["), UnrealNamespace, *GetPropertyTypePythonName(InProp, bIncludeUnrealNamespace, bIsForDocString)) : TEXT("[")
2328 Цикл — for (int32 ArrIndex = 0; ArrIndex < InProp->ArrayDim; ++ArrIndex)
2330   Объявляет — const void* PropArrValue = ((uint8*)InPropValue) + (InProp->GetElementSize() * ArrIndex);
2331   Если (ArrIndex > 0)
2333     Обновляет OutPythonDefaultValue операцией += с TEXT(", ")
2336   Если (const FByteProperty* ByteProp = CastField<const FByteProperty>(InProp))
2338     Если (ByteProp->Enum)
2340       Объявляет — const uint8 EnumVal = ByteProp->GetPropertyValue(PropArrValue);
2341       Объявляет — const int32 EnumIndex = ByteProp->Enum->GetIndexByValue(EnumVal);
2342       Объявляет — const FString EnumValStr = IsScriptExposedEnumEntry(ByteProp->Enum, EnumIndex) ? GetEnumEntryPythonName(ByteProp->Enum, EnumIndex) : FString();
2343       Обновляет OutPythonDefaultValue операцией += с EnumValStr.IsEmpty() ? TEXT("0") : *FString::Printf(TEXT("%s%s.%s"), UnrealNamespace, *GetEnumPythonName(ByteProp->Enum), *EnumValStr)
2345     Иначе
2347       Вызывает ByteProp->ExportText_Direct(OutPythonDefaultValue, PropArrValue, PropArrValue, nullptr, PPF_None)
2350   Иначе
2350     Если (const FEnumProperty* EnumProp = CastField<const FEnumProperty>(InProp))
2352       Объявляет — FNumericProperty* EnumInternalProp = EnumProp->GetUnderlyingProperty();
2353       Объявляет — const int64 EnumVal = EnumInternalProp->GetSignedIntPropertyValue(PropArrValue);
2354       Объявляет — const int32 EnumIndex = EnumProp->GetEnum()->GetIndexByValue(EnumVal);
2355       Объявляет — const FString EnumValStr = IsScriptExposedEnumEntry(EnumProp->GetEnum(), EnumIndex) ? GetEnumEntryPythonName(EnumProp->GetEnum(), EnumIndex) : FString();
2356       Обновляет OutPythonDefaultValue операцией += с EnumValStr.IsEmpty() ? TEXT("0") : *FString::Printf(TEXT("%s%s.%s"), UnrealNamespace, *GetEnumPythonName(EnumProp->GetEnum()), *EnumValStr)
2358     Иначе
2358       Если (const FBoolProperty* BoolProp = CastField<const FBoolProperty>(InProp))
2360         Обновляет OutPythonDefaultValue операцией += с BoolProp->GetPropertyValue(PropArrValue) ? TEXT("True") : TEXT("False")
2362       Иначе
2362         Если (const FNameProperty* NameProp = CastField<const FNameProperty>(InProp))
2364           Объявляет — FString NameStrValue = NameProp->GetPropertyValue(PropArrValue).ToString();
2365           Вызывает NameStrValue.ReplaceCharWithEscapedCharInline()
2366           Обновляет OutPythonDefaultValue операцией += с bUseStrictTyping ? FString::Printf(TEXT("%sName(\"%s\")"), UnrealNamespace, *NameStrValue) : FString::Printf(TEXT("\"%s\""), *NameStrValue)
2370         Иначе
2370           Если (const FTextProperty* TextProp = CastField<const FTextProperty>(InProp))
2372             Объявляет — FString TextStrValue = TextProp->GetPropertyValue(PropArrValue).BuildSourceString();
2373             Вызывает TextStrValue.ReplaceCharWithEscapedCharInline()
2374             Обновляет OutPythonDefaultValue операцией += с bUseStrictTyping ? FString::Printf(TEXT("%sText(\"%s\")"), UnrealNamespace, *TextStrValue) : FString::Printf(TEXT("\"%s\""), *TextStrValue)
2378           Иначе
2378             Если (const FFieldPathProperty* FieldPathProp = CastField<const FFieldPathProperty>(InProp))
2380               Объявляет — const FString FieldPathStrValue = FieldPathProp->GetPropertyValue(PropArrValue).ToString();
2381               Если (FieldPathStrValue.IsEmpty())
2383                 Обновляет OutPythonDefaultValue операцией += с bUseStrictTyping ? FString::Printf(TEXT("%sFieldPath()"), UnrealNamespace) : FString::Printf(TEXT("FieldPath()"))
2387               Иначе
2389                 Обновляет OutPythonDefaultValue операцией += с bUseStrictTyping ? FString::Printf(TEXT("%sFieldPath(\"%s\")"), UnrealNamespace, *FieldPathStrValue) : FString::Printf(TEXT("FieldPath(\"%s\")"), *FieldPathStrValue)
2394             Иначе
2394               Если (const FObjectPropertyBase* ObjProp = CastField<const FObjectPropertyBase>(InProp))
2396                 Обновляет OutPythonDefaultValue операцией += с TEXT("None")
2398               Иначе
2398                 Если (const FInterfaceProperty* InterfaceProp = CastField<const FInterfaceProperty>(InProp))
2400                   Обновляет OutPythonDefaultValue операцией += с TEXT("None")
2402                 Иначе
2402                   Если (const FOptionalProperty* OptionalProp = CastField<const FOptionalProperty>(InProp))
2404                     Обновляет OutPythonDefaultValue операцией += с TEXT("None")
2406                   Иначе
2406                     Если (const FStructProperty* StructProp = CastField<const FStructProperty>(InProp))
2408                       Вызывает PythonizeStructValueImpl(StructProp->Struct, PropArrValue, InFlags, OutPythonDefaultValue)
2410                     Иначе
2410                       Если (const FDelegateProperty* DelegateProp = CastField<const FDelegateProperty>(InProp))
2412                         Обновляет OutPythonDefaultValue операцией += с FString::Printf(TEXT("%s%s()"), UnrealNamespace, *GetDelegatePythonName(DelegateProp->SignatureFunction))
2414                       Иначе
2414                         Если (const FMulticastDelegateProperty* MulticastDelegateProp = CastField<const FMulticastDelegateProperty>(InProp))
2416                           Обновляет OutPythonDefaultValue операцией += с FString::Printf(TEXT("%s%s()"), UnrealNamespace, *GetDelegatePythonName(MulticastDelegateProp->SignatureFunction))
2418                         Иначе
2418                           Если (const FArrayProperty* ArrayProperty = CastField<const FArrayProperty>(InProp))
2420                             Обновляет OutPythonDefaultValue операцией += с bUseStrictTyping ? FString::Printf(TEXT("%sArray.cast(%s, ["), UnrealNamespace, *GetPropertyTypePythonName(ArrayProperty->Inner, bIncludeUnrealNamespace, bIsForDocString)) : TEXT("[")
2424                             Объявляет — FScriptArrayHelper ScriptArrayHelper(ArrayProperty, PropArrValue);
2425                             Объявляет — const int32 ElementCount = ScriptArrayHelper.Num();
2426                             Цикл — for (int32 ElementIndex = 0; ElementIndex < ElementCount; ++ElementIndex)
2428                               Если (ElementIndex > 0)
2430                                 Обновляет OutPythonDefaultValue операцией += с TEXT(", ")
2432                               Вызывает PythonizeValueImpl(ArrayProperty->Inner, ScriptArrayHelper.GetRawPtr(ElementIndex), InFlags, OutPythonDefaultValue)
2435                             Обновляет OutPythonDefaultValue операцией += с bUseStrictTyping ? TEXT("])") : TEXT("]")
2439                           Иначе
2439                             Если (const FSetProperty* SetProperty = CastField<const FSetProperty>(InProp))
2441                               Обновляет OutPythonDefaultValue операцией += с bUseStrictTyping ? FString::Printf(TEXT("%sSet.cast(%s, ["), UnrealNamespace, *GetPropertyTypePythonName(SetProperty->ElementProp, bIncludeUnrealNamespace, bIsForDocString)) : TEXT("[")
2445                               Объявляет — FScriptSetHelper ScriptSetHelper(SetProperty, PropArrValue);
2446                               Цикл — for (FScriptSetHelper::FIterator It(ScriptSetHelper); It; ++It)
2448                                 Если (It.GetLogicalIndex() > 0)
2450                                   Обновляет OutPythonDefaultValue операцией += с TEXT(", ")
2452                                 Вызывает PythonizeValueImpl(ScriptSetHelper.GetElementProperty(), ScriptSetHelper.GetElementPtr(It), InFlags, OutPythonDefaultValue)
2455                               Обновляет OutPythonDefaultValue операцией += с bUseStrictTyping ? TEXT("])") : TEXT("]")
2459                             Иначе
2459                               Если (const FMapProperty* MapProperty = CastField<const FMapProperty>(InProp))
2461                                 Обновляет OutPythonDefaultValue операцией += с bUseStrictTyping ? FString::Printf(TEXT("%sMap.cast(%s, %s, {"), UnrealNamespace, *GetPropertyTypePythonName(MapProperty->KeyProp, bIncludeUnrealNamespace, bIsForDocString), *GetPropertyTypePythonName(MapProperty->ValueProp, bIncludeUnrealNamespace, bIsForDocString)) : TEXT("{")
2465                                 Объявляет — FScriptMapHelper ScriptMapHelper(MapProperty, PropArrValue);
2466                                 Цикл — for (FScriptMapHelper::FIterator It(ScriptMapHelper); It; ++It)
2468                                   Если (It.GetLogicalIndex() > 0)
2470                                     Обновляет OutPythonDefaultValue операцией += с TEXT(", ")
2472                                   Вызывает PythonizeValueImpl(ScriptMapHelper.GetKeyProperty(), ScriptMapHelper.GetKeyPtr(It), InFlags, OutPythonDefaultValue)
2473                                   Обновляет OutPythonDefaultValue операцией += с TEXT(": ")
2474                                   Вызывает PythonizeValueImpl(ScriptMapHelper.GetValueProperty(), ScriptMapHelper.GetValuePtr(It), InFlags, OutPythonDefaultValue)
2477                                 Обновляет OutPythonDefaultValue операцией += с bUseStrictTyping ? TEXT("})") : TEXT("}")
2481                               Иначе
2484                                 Вызывает InProp->ExportText_Direct(OutPythonDefaultValue, PropArrValue, PropArrValue, nullptr, PPF_Delimited)
2487 Если (InProp->ArrayDim > 1)
2489   Обновляет OutPythonDefaultValue операцией += с bUseStrictTyping ? TEXT("])") : TEXT("]")
```

<a id="sym-315093"></a>

## PyGenUtil::PythonizeStructValueImpl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 2495 · function

```
void PyGenUtil::PythonizeStructValueImpl(const UScriptStruct * InStruct,const void * InStructValue,const EPythonizeFlags InFlags,FString & OutPythonDefaultValue)
```

AST · строки 2495–2594

```
2497 Объявляет — const bool bIncludeUnrealNamespace = EnumHasAnyFlags(InFlags, EPythonizeFlags::IncludeUnrealNamespace);
2498 Объявляет — const bool bUseStrictTyping = EnumHasAnyFlags(InFlags, EPythonizeFlags::UseStrictTyping);
2499 Объявляет — const bool bDefaultConstructStructs = EnumHasAnyFlags(InFlags, EPythonizeFlags::DefaultConstructStructs);
2500 Объявляет — const bool bDefaultConstructDateTime = EnumHasAnyFlags(InFlags, EPythonizeFlags::DefaultConstructDateTime);
2502 Объявляет — const TCHAR* UnrealNamespace = bIncludeUnrealNamespace ? TEXT("unreal.") : TEXT("");
2506 Объявляет — auto FindMakeBreakFunction = [InStruct](const FName& InKey) -> const UFunction* { const FString MakeBreakName = InStruct->GetMetaData(InKey); if (!MakeBreakName.IsEmpty()) { return FindObject<UFunction>(nullptr, *MakeBreakName, EFindObjectFlags::ExactClass); } return nullptr; };
2517 Обновляет OutPythonDefaultValue операцией += с bUseStrictTyping ? FString::Printf(TEXT("%s%s("), UnrealNamespace, *GetStructPythonName(InStruct)) : TEXT("[")
2520 Если (!bDefaultConstructStructs && (!bDefaultConstructDateTime || !InStruct->IsChildOf(TBaseStructure<FDateTime>::Get())))
2522   Объявляет — const UFunction* MakeFunc = FindMakeBreakFunction(HasNativeMakeMetaDataKey);
2523   Объявляет — const UFunction* BreakFunc = FindMakeBreakFunction(HasNativeBreakMetaDataKey);
2525   Если (MakeFunc && BreakFunc)
2527     Объявляет — UClass* Class = BreakFunc->GetOwnerClass();
2528     Объявляет — UObject* Obj = Class->GetDefaultObject();
2530     Объявляет — FGeneratedWrappedFunction BreakFuncDef;
2531     Вызывает BreakFuncDef.SetFunction(BreakFunc, FGeneratedWrappedFunction::SFF_ExtractParameters)
2534     Если (BreakFuncDef.OutputParams.Num() <= 255)
2537       Вызывает PY_UFUNCTION_STACK(FuncParams, BreakFuncDef.Func)
2538       Если (BreakFuncDef.InputParams.Num() == 1 && CastField<FStructProperty>(BreakFuncDef.InputParams[0].ParamProp) && InStruct->IsChildOf(CastFieldChecked<const FStructProperty>(BreakFuncDef.InputParams[0].ParamProp)->Struct))
2541         Объявляет — const FGeneratedWrappedMethodParameter& SelfParam = BreakFuncDef.InputParams[0];
2542         Объявляет — void* SelfArgInstance = SelfParam.ParamProp->ContainerPtrToValuePtr<void>(FuncParams.GetMemory());
2543         Вызывает CastFieldChecked<const FStructProperty>(SelfParam.ParamProp)->Struct->CopyScriptStruct(SelfArgInstance, InStructValue)
2546       Вызывает PyGenUtil::FMultithreadedGenerationContext::ExecuteGameThreadTask( [&Obj, &BreakFuncDef, &FuncParams]() { FPyScopedGIL GIL; PyUtil::InvokeFunctionCall(Obj, BreakFuncDef.Func, FuncParams.GetMemory(), TEXT("pythonize default struct value")); PyErr_Clear(); // Clear any errors in case InvokeFunctionCall failed } )
2556       Цикл — for (int32 OuputParamIndex = 0; OuputParamIndex < BreakFuncDef.OutputParams.Num(); ++OuputParamIndex)
2558         Объявляет — const FGeneratedWrappedMethodParameter& OutputParam = BreakFuncDef.OutputParams[OuputParamIndex];
2559         Если (OuputParamIndex > 0)
2561           Обновляет OutPythonDefaultValue операцией += с TEXT(", ")
2563         Вызывает PythonizeValueImpl(OutputParam.ParamProp, OutputParam.ParamProp->ContainerPtrToValuePtr<void>(FuncParams.GetMemory()), InFlags, OutPythonDefaultValue)
2567   Иначе
2569     Объявляет — int32 ExportedPropertyCount = 0;
2570     Объявляет — FString StructInitParamsStr;
2571     Цикл — for (TFieldIterator<const FProperty> PropIt(InStruct, EFieldIteratorFlags::IncludeSuper); PropIt; ++PropIt)
2573       Объявляет — const FProperty* Prop = *PropIt;
2574       Если (ShouldExportProperty(Prop) && !IsDeprecatedProperty(Prop))
2576         Если (ExportedPropertyCount++ > 0)
2578           Обновляет StructInitParamsStr операцией += с TEXT(", ")
2580         Вызывает PythonizeValueImpl(Prop, Prop->ContainerPtrToValuePtr<void>(InStructValue), InFlags, StructInitParamsStr)
2585     Если (ExportedPropertyCount <= 255)
2587       Обновляет OutPythonDefaultValue операцией += с StructInitParamsStr
2591 Обновляет OutPythonDefaultValue операцией += с bUseStrictTyping ? TEXT(")") : TEXT("]")
```

<a id="sym-315094"></a>

## PyGenUtil::PythonizeStructValueImpl::__anon4a51ce590d02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 2507 · function

```
const UFunction * PyGenUtil::PythonizeStructValueImpl::__anon4a51ce590d02(const FName& InKey)
```

Лямбда AST · строки 2507–2514

```
2506 Захват лямбды — [InStruct]
2508 Объявляет — const FString MakeBreakName = InStruct->GetMetaData(InKey);
2509 Если (!MakeBreakName.IsEmpty())
2511   Возвращает FindObject<UFunction>(nullptr, *MakeBreakName, EFindObjectFlags::ExactClass)
2513 Возвращает nullptr
```

<a id="sym-315095"></a>

## PyGenUtil::PythonizeStructValueImpl::__anon4a51ce590e02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 2548 · function

```
PyGenUtil::PythonizeStructValueImpl::__anon4a51ce590e02()
```

Лямбда AST · строки 2548–2552

```
2547 Захват лямбды — [&Obj, &BreakFuncDef, &FuncParams]
2549 Объявляет — FPyScopedGIL GIL;
2550 Вызывает PyUtil::InvokeFunctionCall(Obj, BreakFuncDef.Func, FuncParams.GetMemory(), TEXT("pythonize default struct value"))
2551 Вызывает PyErr_Clear()
```

<a id="sym-315096"></a>

## PyGenUtil::PythonizeValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 2596 · function

```
FString PyGenUtil::PythonizeValue(const FProperty * InProp,const void * InPropValue,const EPythonizeFlags InFlags)
```

AST · строки 2596–2601

```
2598 Объявляет — FString PythonValue;
2599 Вызывает PythonizeValueImpl(InProp, InPropValue, InFlags, PythonValue)
2600 Возвращает PythonValue
```

<a id="sym-315097"></a>

## PyGenUtil::PythonizeDefaultValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 2603 · function

```
FString PyGenUtil::PythonizeDefaultValue(const FProperty * InProp,const FString & InDefaultValue,const EPythonizeFlags InFlags)
```

AST · строки 2603–2608

```
2605 Объявляет — PyUtil::FPropValueOnScope PropValue(PyUtil::FConstPropOnScope::ExternalReference(InProp));
2606 Вызывает PyUtil::ImportDefaultValue(InProp, PropValue.GetValue(), InDefaultValue)
2607 Возвращает PythonizeValue(InProp, PropValue.GetValue(), InFlags)
```

<a id="sym-315098"></a>

## PyGenUtil::PythonizeMethodParam

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 2610 · function

```
FString PyGenUtil::PythonizeMethodParam(const FGeneratedWrappedMethodParameter & MethodParam,EPythonizeFlags InPythonizeFlags,const TFunction<bool (const FString &)> & ShouldEllipseDefaultValue)
```

AST · строки 2610–2634

```
2612 Объявляет — bool bWithTypeHinting = EnumHasAnyFlags(InPythonizeFlags, EPythonizeFlags::WithTypeHinting);
2613 Объявляет — bool bIncludeUnrealNamespace = EnumHasAnyFlags(InPythonizeFlags, EPythonizeFlags::IncludeUnrealNamespace);
2614 Объявляет — bool bEllipseMissingDefaultValue = EnumHasAnyFlags(InPythonizeFlags, EPythonizeFlags::AddMissingDefaultValueEllipseWorkaround);
2616 Объявляет — FString ParamName(UTF8_TO_TCHAR(MethodParam.ParamName.GetData()));
2617 Объявляет — FString ParamType(bWithTypeHinting ? GetPropertyTypePythonName(MethodParam.ParamProp, bIncludeUnrealNamespace, /*bIsForDocString*/false, InPythonizeFlags) : FString());
2618 Объявляет — FString DefaultValue;
2620 Если (bEllipseMissingDefaultValue && !MethodParam.ParamDefaultValue.IsSet())
2622   Записывает в DefaultValue значение TEXT("...")
2624 Иначе
2624   Если (MethodParam.ParamDefaultValue.IsSet())
2626     Записывает в DefaultValue значение PyGenUtil::PythonizeDefaultValue(MethodParam.ParamProp, MethodParam.ParamDefaultValue.GetValue(), InPythonizeFlags)
2627     Если (ShouldEllipseDefaultValue && ShouldEllipseDefaultValue(DefaultValue))
2629       Записывает в DefaultValue значение TEXT("...")
2633 Возвращает PythonizeMethodParam(ParamName, ParamType, DefaultValue)
```

<a id="sym-315099"></a>

## PyGenUtil::PythonizeMethodParam

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 2636 · function

```
FString PyGenUtil::PythonizeMethodParam(const FString & InParamName,const FProperty * ParamProp,EPythonizeFlags InPythonizeFlags)
```

AST · строки 2636–2644

```
2638 Объявляет — bool bWithTypeHinting = EnumHasAnyFlags(InPythonizeFlags, EPythonizeFlags::WithTypeHinting);
2639 Объявляет — bool bIncludeUnrealNamespace = EnumHasAnyFlags(InPythonizeFlags, EPythonizeFlags::IncludeUnrealNamespace);
2641 Объявляет — FString ParamType(bWithTypeHinting ? GetPropertyTypePythonName(ParamProp, bIncludeUnrealNamespace, /*bIsForDocString*/false, InPythonizeFlags) : FString());
2643 Возвращает PythonizeMethodParam(InParamName, ParamType)
```

<a id="sym-315100"></a>

## PyGenUtil::PythonizeMethodParam

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 2646 · function

```
FString PyGenUtil::PythonizeMethodParam(const FString & InParamName,const FString & InParamType,const FString & InDefaultValue)
```

AST · строки 2646–2651

```
2648 Возвращает InDefaultValue.IsEmpty() ? InParamType.IsEmpty() ? FString::Printf(TEXT("%s"), *InParamName) : FString::Printf(TEXT("%s: %s"), *InParamName, *InParamType) : InParamType.IsEmpty() ? FString::Printf(TEXT("%s = %s"), *InParamName, *InDefaultValue) : FString::Printf(TEXT("%s: %s = %s"), *InParamName, *InParamType, *InDefaultValue)
```

<a id="sym-315101"></a>

## PyGenUtil::PythonizeMethodReturnType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 2653 · function

```
FString PyGenUtil::PythonizeMethodReturnType(const TArray<PyGenUtil::FGeneratedWrappedMethodParameter> & InOutputParams,EPythonizeFlags InPythonizeFlags)
```

AST · строки 2653–2703

```
2656 Если (!EnumHasAnyFlags(InPythonizeFlags, EPythonizeFlags::WithTypeHinting))
2658   Возвращает FString()
2660 Если (InOutputParams.Num() == 0)
2662   Возвращает TEXT("None")
2665 Объявляет — bool bIncludeUnrealNamespace = EnumHasAnyFlags(InPythonizeFlags, EPythonizeFlags::IncludeUnrealNamespace);
2666 Объявляет — bool bCanReturnNone = false;
2669 Объявляет — int32 ReturnPropIndex = 0;
2670 Если (InOutputParams.Num() > 1 && InOutputParams[0].ParamProp->HasAnyPropertyFlags(CPF_ReturnParm) && InOutputParams[0].ParamProp->IsA<FBoolProperty>())
2672   Записывает в ReturnPropIndex значение 1
2673   Записывает в bCanReturnNone значение true
2677 Объявляет — const int32 NumPropertiesToPack = InOutputParams.Num() - ReturnPropIndex;
2678 Если (NumPropertiesToPack == 1)
2680   Объявляет — const PyGenUtil::FGeneratedWrappedMethodParameter& ReturnParam = InOutputParams[ReturnPropIndex];
2681   Если (bCanReturnNone)
2683     Возвращает FString::Printf(TEXT("Optional[%s]"), *PyGenUtil::GetPropertyTypePythonName(ReturnParam.ParamProp, bIncludeUnrealNamespace, /*bIsForDocString*/false, InPythonizeFlags))
2685   Возвращает PyGenUtil::GetPropertyTypePythonName(ReturnParam.ParamProp, bIncludeUnrealNamespace, /*bIsForDocString*/false, InPythonizeFlags)
2687 Иначе
2689   Объявляет — FString ReturnType;
2690   Записывает в ReturnType значение bCanReturnNone ? TEXT("Optional[Tuple[") : TEXT("Tuple[")
2691   Цикл — for (int32 PackedPropIndex = 0; ReturnPropIndex < InOutputParams.Num(); ++ReturnPropIndex, ++PackedPropIndex)
2693     Если (PackedPropIndex > 0)
2695       Обновляет ReturnType операцией += с TEXT(", ")
2697     Объявляет — const PyGenUtil::FGeneratedWrappedMethodParameter& ReturnParam = InOutputParams[ReturnPropIndex];
2698     Обновляет ReturnType операцией += с PyGenUtil::GetPropertyTypePythonName(ReturnParam.ParamProp, bIncludeUnrealNamespace, /*bIsForDocString*/false, InPythonizeFlags)
2700   Обновляет ReturnType операцией += с (bCanReturnNone ? TEXT("]]") : TEXT("]"))
2701   Возвращает ReturnType
```

<a id="sym-315102"></a>

## PyGenUtil::PythonizeMethodReturnType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 2705 · function

```
FString PyGenUtil::PythonizeMethodReturnType(const FProperty * InProp,EPythonizeFlags InPythonizeFlags)
```

AST · строки 2705–2715

```
2708 Если (!EnumHasAnyFlags(InPythonizeFlags, EPythonizeFlags::WithTypeHinting))
2710   Возвращает FString()
2713 Объявляет — bool bIncludeUnrealNamespace = EnumHasAnyFlags(InPythonizeFlags, EPythonizeFlags::IncludeUnrealNamespace);
2714 Возвращает PyGenUtil::GetPropertyTypePythonName(InProp, bIncludeUnrealNamespace, /*bIsForDocString*/false, InPythonizeFlags)
```

<a id="sym-315103"></a>

## PyGenUtil::GetAssetTypeRegistryType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 2717 · function

```
const UObject * PyGenUtil::GetAssetTypeRegistryType(const UObject * InObj)
```

AST · строки 2717–2725

```
2719 Если (const UBlueprintCore* BlueprintAsset = Cast<const UBlueprintCore>(InObj))
2721   Возвращает BlueprintAsset->GeneratedClass
2724 Возвращает InObj
```

<a id="sym-315104"></a>

## PyGenUtil::GetFieldModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 2727 · function

```
FString PyGenUtil::GetFieldModule(const UField * InField)
```

AST · строки 2727–2739

```
2729 Объявляет — UPackage* ScriptPackage = InField->GetOutermost();
2731 Объявляет — const FString PackageName = ScriptPackage->GetName();
2732 Если (PackageName.StartsWith(TEXT("/Script/")))
2734   Возвращает PackageName.RightChop(8)
2738 Возвращает FString()
```

<a id="sym-315105"></a>

## PyGenUtil::GetFieldPlugin

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 2741 · function

```
FString PyGenUtil::GetFieldPlugin(const UField * InField)
```

AST · строки 2741–2764

```
2743 Объявляет — static const TMap<FName, FString> ModuleNameToPluginMap = []() { IPluginManager& PluginManager = IPluginManager::Get(); // Build up a map of plugin modules -> plugin names TMap<FName, FString> PluginModules; { TArray<TSharedRef<IPlugin>> Plugins = PluginManager.GetDiscoveredPlugins(); for (const TSharedRef<IPlugin>& Plugin : Plugins) { for (const FModuleDescriptor& PluginModule : Plugin->GetDescriptor().Modules) { PluginModules.Add(PluginModule.Name, Plugin->GetName()); } } } return PluginModules; }();
2762 Объявляет — const FString* FieldPluginNamePtr = ModuleNameToPluginMap.Find(*GetFieldModule(InField));
2763 Возвращает FieldPluginNamePtr ? *FieldPluginNamePtr : FString()
```

<a id="sym-315106"></a>

## PyGenUtil::GetFieldPlugin::__anon4a51ce590f02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 2744 · function

```
PyGenUtil::GetFieldPlugin::__anon4a51ce590f02()
```

Лямбда AST · строки 2744–2760

```
2743 Захват лямбды — []
2745 Объявляет — IPluginManager& PluginManager = IPluginManager::Get();
2748 Объявляет — TMap<FName, FString> PluginModules;
2750 Объявляет — TArray<TSharedRef<IPlugin>> Plugins = PluginManager.GetDiscoveredPlugins();
2751 Перебор — for (const TSharedRef<IPlugin>& Plugin : Plugins)
2753   Перебор — for (const FModuleDescriptor& PluginModule : Plugin->GetDescriptor().Modules)
2755     Вызывает PluginModules.Add(PluginModule.Name, Plugin->GetName())
2759 Возвращает PluginModules
```

<a id="sym-315107"></a>

## PyGenUtil::GetModulePythonName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 2766 · function

```
FString PyGenUtil::GetModulePythonName(const FName InModuleName,const bool bIncludePrefix)
```

AST · строки 2766–2788

```
2769 Объявляет — static const FName PythonModuleMappings[][2] = { { TEXT("CoreUObject"), TEXT("Core") }, { TEXT("SlateCore"), TEXT("Slate") }, { TEXT("UnrealEd"), TEXT("Editor") }, { TEXT("PythonScriptPlugin"), TEXT("Python") }, };
2776 Объявляет — FName MappedModuleName = InModuleName;
2777 Перебор — for (const auto& PythonModuleMapping : PythonModuleMappings)
2779   Если (InModuleName == PythonModuleMapping[0])
2781     Записывает в MappedModuleName значение PythonModuleMapping[1]
2782     Выходит из ближайшего цикла или switch — break;
2786 Объявляет — const FString ModulePythonName = MappedModuleName.ToString().ToLower();
2787 Возвращает bIncludePrefix ? FString::Printf(TEXT("_unreal_%s"), *ModulePythonName) : ModulePythonName
```

<a id="sym-315108"></a>

## PyGenUtil::GetFieldPythonNameFromMetaDataImpl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 2790 · function

```
bool PyGenUtil::GetFieldPythonNameFromMetaDataImpl(const FFieldVariant & InField,const FName InMetaDataKey,FString & OutFieldName)
```

AST · строки 2790–2823

```
2793 Если (!InMetaDataKey.IsNone())
2795   Записывает в OutFieldName значение InField.IsUObject() ? InField.Get<UField>()->GetMetaData(InMetaDataKey) : InField.Get<FField>()->GetMetaData(InMetaDataKey)
2798   Если (!OutFieldName.IsEmpty())
2800     Объявляет — int32 SemiColonIndex = INDEX_NONE;
2801     Если (OutFieldName.FindChar(TEXT(';'), SemiColonIndex))
2803       Вызывает OutFieldName.RemoveAt(SemiColonIndex, OutFieldName.Len() - SemiColonIndex, EAllowShrinking::No)
2806     Объявляет — FText ValidationError;
2807     Если (!IsValidName(OutFieldName, &ValidationError))
2809       Если ( InField.IsUObject() )
2811         Объявляет — const FString FieldPathName = InField.IsUObject() ? InField.Get<UField>()->GetPathName() : InField.Get<FField>()->GetPathName();
2813         Вызывает REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("'%s' has an invalid '%s' meta-data value '%s': %s."), *FieldPathName, *InMetaDataKey.ToString(), *OutFieldName, *ValidationError.ToString())
2818     Возвращает true
2822 Возвращает false
```

<a id="sym-315109"></a>

## PyGenUtil::GetDeprecatedFieldPythonNamesFromMetaDataImpl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 2825 · function

```
bool PyGenUtil::GetDeprecatedFieldPythonNamesFromMetaDataImpl(const FFieldVariant & InField,const FName InMetaDataKey,TArray<TTuple<FSoftObjectPath,FString>> & OutFieldNames)
```

AST · строки 2825–2875

```
2828 Если (!InMetaDataKey.IsNone())
2830   Объявляет — const FString FieldName = InField.IsUObject() ? InField.Get<UField>()->GetMetaData(InMetaDataKey) : InField.Get<FField>()->GetMetaData(InMetaDataKey);
2833   Если (!FieldName.IsEmpty())
2835     Объявляет — TArray<FString> LocalFieldNames;
2836     Вызывает FieldName.ParseIntoArray(LocalFieldNames, TEXT(";"), false)
2839     Если (LocalFieldNames.Num() > 0)
2841       Вызывает LocalFieldNames.RemoveAt(0, EAllowShrinking::No)
2845     Вызывает LocalFieldNames.RemoveAll([](FString& InStr) { InStr.TrimStartAndEndInline(); return InStr.IsEmpty(); })
2851     Вызывает OutFieldNames.Reset(LocalFieldNames.Num())
2853     Объявляет — const FString FieldLeafName = InField.GetName();
2854     Объявляет — const FString FieldPathName = InField.GetPathName();
2855     Перебор — for (const FString& FieldNamePart : LocalFieldNames)
2857       Объявляет — FText ValidationError;
2858       Если (!IsValidName(FieldNamePart, &ValidationError))
2860         Вызывает REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("'%s' has an invalid '%s' meta-data value '%s' (from '%s'): %s."), *FieldPathName, *InMetaDataKey.ToString(), *FieldNamePart, *FieldName, *ValidationError.ToString())
2863       Объявляет — FString DeprecatedFieldPathName = FieldPathName;
2864       Вызывает DeprecatedFieldPathName.RemoveFromEnd(FieldLeafName)
2865       Вызывает DeprecatedFieldPathName.Append(FieldNamePart)
2866       Вызывает OutFieldNames.Add(MakeTuple(FSoftObjectPath(DeprecatedFieldPathName), FieldNamePart))
2870     Возвращает true
2874 Возвращает false
```

<a id="sym-315110"></a>

## PyGenUtil::GetDeprecatedFieldPythonNamesFromMetaDataImpl::__anon4a51ce591002

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 2846 · function

```
PyGenUtil::GetDeprecatedFieldPythonNamesFromMetaDataImpl::__anon4a51ce591002(FString& InStr)
```

Лямбда AST · строки 2846–2849

```
2845 Захват лямбды — []
2847 Вызывает InStr.TrimStartAndEndInline()
2848 Возвращает InStr.IsEmpty()
```

<a id="sym-315111"></a>

## PyGenUtil::GetFieldPythonNameImpl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 2877 · function

```
FString PyGenUtil::GetFieldPythonNameImpl(const FFieldVariant & InField,const FName InMetaDataKey)
```

AST · строки 2877–2922

```
2879 Объявляет — FString FieldName;
2882 Если (GetFieldPythonNameFromMetaDataImpl(InField, InMetaDataKey, FieldName))
2884   Возвращает FieldName
2888 Если (FieldName.IsEmpty())
2890   Записывает в FieldName значение InField.GetName()
2893   Если (InField.IsA<UEnum>() && FieldName.Len() >= 2 && FieldName[0] == TEXT('E') && FChar::IsUpper(FieldName[1]))
2895     Вызывает FieldName.RemoveAt(0, EAllowShrinking::No)
2901   Если ( UObject* FieldObject = InField.ToUObject() )
2903     Если (FieldName.Len() >= 0 && FChar::IsDigit(FieldName[0]))
2905       Если (const UClass* Class = Cast<UClass>(FieldObject))
2907         Вызывает FieldName.InsertAt(0, Class->IsChildOf<AActor>() ? TEXT('A') : TEXT('U'))
2909       Иначе
2909         Если (FieldObject->IsA<UScriptStruct>())
2911           Вызывает FieldName.InsertAt(0, TEXT('F'))
2913         Иначе
2913           Если (FieldObject->IsA<UEnum>())
2915             Вызывает FieldName.InsertAt(0, TEXT('E'))
2921 Возвращает FieldName
```

<a id="sym-315112"></a>

## PyGenUtil::GetDeprecatedFieldPythonNamesImpl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 2924 · function

```
TArray<TTuple<FSoftObjectPath,FString>> PyGenUtil::GetDeprecatedFieldPythonNamesImpl(const FFieldVariant & InField,const FName InMetaDataKey)
```

AST · строки 2924–3076

```
2926 Объявляет — TArray<TTuple<FSoftObjectPath, FString>> FieldNames;
2929 Если (GetDeprecatedFieldPythonNamesFromMetaDataImpl(InField, InMetaDataKey, FieldNames))
2931   Возвращает FieldNames
2935 Объявляет — ECoreRedirectFlags RedirectFlags = ECoreRedirectFlags::None;
2936 Если (InField.IsA<UFunction>())
2938   Записывает в RedirectFlags значение ECoreRedirectFlags::Type_Function
2940 Иначе
2940   Если (InField.IsA<FProperty>())
2942     Записывает в RedirectFlags значение ECoreRedirectFlags::Type_Property
2944   Иначе
2944     Если (InField.IsA<UClass>())
2946       Записывает в RedirectFlags значение ECoreRedirectFlags::Type_Class
2948     Иначе
2948       Если (InField.IsA<UScriptStruct>())
2950         Записывает в RedirectFlags значение ECoreRedirectFlags::Type_Struct
2952       Иначе
2952         Если (InField.IsA<UEnum>())
2954           Записывает в RedirectFlags значение ECoreRedirectFlags::Type_Enum
2957 Объявляет — const FCoreRedirectObjectName CurrentName = FCoreRedirectObjectName(InField.GetPathName());
2958 Объявляет — TArray<FCoreRedirectObjectName> PreviousNames;
2959 Вызывает FCoreRedirects::FindPreviousNames(RedirectFlags, CurrentName, PreviousNames)
2961 Вызывает FieldNames.Reserve(PreviousNames.Num())
2962 Перебор — for (const FCoreRedirectObjectName& PreviousName : PreviousNames)
2966   Если (!PreviousName.OuterName.IsNone() && PreviousName.OuterName != CurrentName.OuterName)
2968     Переходит к следующей итерации — continue;
2973   Если (PreviousName.ObjectName == CurrentName.ObjectName)
2975     Переходит к следующей итерации — continue;
2980   Если (!IsValidName(FNameBuilder(PreviousName.ObjectName).ToView()))
2982     Переходит к следующей итерации — continue;
2987   Если (InField.IsA<UClass>() || InField.IsA<UScriptStruct>())
2989     Объявляет — auto DoesRedirectFromParentType = [&InField, &PreviousName]() { UStruct* TargetStruct = InField.Get<UStruct>(); for (UStruct* SuperStruct = TargetStruct->GetSuperStruct(); SuperStruct; SuperStruct = SuperStruct->GetSuperStruct()) { if (SuperStruct->GetFName() == PreviousName.ObjectName) { return true; } } return false; };
3002     Если (DoesRedirectFromParentType())
3004       Переходит к следующей итерации — continue;
3010   Если (InField.IsA<UClass>() || InField.IsA<UScriptStruct>() || InField.IsA<UEnum>())
3012     Объявляет — UObject* PreviousType = nullptr;
3013     Если (!PreviousName.PackageName.IsNone())
3016       Записывает в PreviousType значение StaticFindObject(InField.Get<UObject>()->GetClass(), nullptr, *PreviousName.ToString())
3018     Если (!PreviousType)
3021       Записывает в PreviousType значение StaticFindFirstObject(InField.Get<UObject>()->GetClass(), *PreviousName.ObjectName.ToString(), EFindFirstObjectOptions::ExactClass | EFindFirstObjectOptions::NativeFirst)
3023     Если (PreviousType)
3025       Переходит к следующей итерации — continue;
3028   Иначе
3028     Если (InField.IsA<UFunction>())
3030       Если (const UClass* OwnerClass = InField.Get<UFunction>()->GetOwnerClass())
3032         Если (const UFunction* ExistingFunction = OwnerClass->FindFunctionByName(PreviousName.ObjectName); ExistingFunction && ShouldExportFunction(ExistingFunction))
3035           Переходит к следующей итерации — continue;
3039     Иначе
3039       Если (InField.IsA<FProperty>())
3041         Если (const UStruct* OwnerStruct = InField.Get<FProperty>()->GetOwnerStruct())
3043           Если (const FProperty* ExistingProperty = OwnerStruct->FindPropertyByName(PreviousName.ObjectName); ExistingProperty && ShouldExportProperty(ExistingProperty))
3046             Переходит к следующей итерации — continue;
3051   Объявляет — FString FieldName = PreviousName.ObjectName.ToString();
3054   Если (InField.IsA<UEnum>() && FieldName.Len() >= 2 && FieldName[0] == TEXT('E') && FChar::IsUpper(FieldName[1]))
3056     Вызывает FieldName.RemoveAt(0, EAllowShrinking::No)
3060   Если (FieldNames.ContainsByPredicate([&FieldName](TTuple<FSoftObjectPath, FString>& FieldNamePair) { return FieldNamePair.Value == FieldName; }))
3062     Переходит к следующей итерации — continue;
3066   Объявляет — FCoreRedirectObjectName PreviousNameWithPackage = PreviousName;
3067   Если (PreviousNameWithPackage.PackageName.IsNone())
3069     Записывает в PreviousNameWithPackage.PackageName значение InField.GetOutermost()->GetFName()
3072   Вызывает FieldNames.Add(MakeTuple(FSoftObjectPath(PreviousNameWithPackage.ToString()), MoveTemp(FieldName)))
3075 Возвращает FieldNames
```

<a id="sym-315113"></a>

## PyGenUtil::GetDeprecatedFieldPythonNamesImpl::__anon4a51ce591102

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 2990 · function

```
PyGenUtil::GetDeprecatedFieldPythonNamesImpl::__anon4a51ce591102()
```

Лямбда AST · строки 2990–3000

```
2989 Захват лямбды — [&InField, &PreviousName]
2991 Объявляет — UStruct* TargetStruct = InField.Get<UStruct>();
2992 Цикл — for (UStruct* SuperStruct = TargetStruct->GetSuperStruct(); SuperStruct; SuperStruct = SuperStruct->GetSuperStruct())
2994   Если (SuperStruct->GetFName() == PreviousName.ObjectName)
2996     Возвращает true
2999 Возвращает false
```

<a id="sym-315114"></a>

## PyGenUtil::GetDeprecatedFieldPythonNamesImpl::__anon4a51ce591202

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 3060 · function

```
PyGenUtil::GetDeprecatedFieldPythonNamesImpl::__anon4a51ce591202(TTuple<FSoftObjectPath, FString>& FieldNamePair)
```

Лямбда AST · строки 3060–3060

```
3060 Захват лямбды — [&FieldName]
3060 Возвращает FieldNamePair.Value == FieldName
```

<a id="sym-315115"></a>

## PyGenUtil::GetClassPythonName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 3078 · function

```
FString PyGenUtil::GetClassPythonName(const UClass * InClass)
```

Возвращает результат GetFieldPythonNameImpl с аргументами InClass, ScriptNameMetaDataKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3078–3081

```
3080 Возвращает GetFieldPythonNameImpl(InClass, ScriptNameMetaDataKey)
```

<a id="sym-315116"></a>

## PyGenUtil::GetDeprecatedClassPythonNames

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 3083 · function

```
TArray<TTuple<FSoftObjectPath,FString>> PyGenUtil::GetDeprecatedClassPythonNames(const UClass * InClass)
```

Возвращает результат GetDeprecatedFieldPythonNamesImpl с аргументами InClass, ScriptNameMetaDataKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3083–3086

```
3085 Возвращает GetDeprecatedFieldPythonNamesImpl(InClass, ScriptNameMetaDataKey)
```

<a id="sym-315117"></a>

## PyGenUtil::GetStructPythonName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 3088 · function

```
FString PyGenUtil::GetStructPythonName(const UScriptStruct * InStruct)
```

Возвращает результат GetFieldPythonNameImpl с аргументами InStruct, ScriptNameMetaDataKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3088–3091

```
3090 Возвращает GetFieldPythonNameImpl(InStruct, ScriptNameMetaDataKey)
```

<a id="sym-315118"></a>

## PyGenUtil::GetDeprecatedStructPythonNames

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 3093 · function

```
TArray<TTuple<FSoftObjectPath,FString>> PyGenUtil::GetDeprecatedStructPythonNames(const UScriptStruct * InStruct)
```

Возвращает результат GetDeprecatedFieldPythonNamesImpl с аргументами InStruct, ScriptNameMetaDataKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3093–3096

```
3095 Возвращает GetDeprecatedFieldPythonNamesImpl(InStruct, ScriptNameMetaDataKey)
```

<a id="sym-315119"></a>

## PyGenUtil::GetEnumPythonName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 3098 · function

```
FString PyGenUtil::GetEnumPythonName(const UEnum * InEnum)
```

Возвращает результат GetFieldPythonNameImpl с аргументами InEnum, ScriptNameMetaDataKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3098–3101

```
3100 Возвращает GetFieldPythonNameImpl(InEnum, ScriptNameMetaDataKey)
```

<a id="sym-315120"></a>

## PyGenUtil::GetDeprecatedEnumPythonNames

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 3103 · function

```
TArray<TTuple<FSoftObjectPath,FString>> PyGenUtil::GetDeprecatedEnumPythonNames(const UEnum * InEnum)
```

Возвращает результат GetDeprecatedFieldPythonNamesImpl с аргументами InEnum, ScriptNameMetaDataKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3103–3106

```
3105 Возвращает GetDeprecatedFieldPythonNamesImpl(InEnum, ScriptNameMetaDataKey)
```

<a id="sym-315121"></a>

## PyGenUtil::GetEnumEntryPythonName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 3108 · function

```
FString PyGenUtil::GetEnumEntryPythonName(const UEnum * InEnum,const int32 InEntryIndex)
```

AST · строки 3108–3162

```
3110 Объявляет — FString EnumEntryName;
3114 Записывает в EnumEntryName значение InEnum->GetMetaData(TEXT("ScriptName"), InEntryIndex)
3117 Если (!EnumEntryName.IsEmpty())
3119   Объявляет — int32 SemiColonIndex = INDEX_NONE;
3120   Если (EnumEntryName.FindChar(TEXT(';'), SemiColonIndex))
3122     Вызывает EnumEntryName.RemoveAt(SemiColonIndex, EnumEntryName.Len() - SemiColonIndex, EAllowShrinking::No)
3125   Объявляет — FText ValidationError;
3126   Если (!IsValidName(EnumEntryName, &ValidationError))
3128     Вызывает REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("'%s' has an invalid 'ScriptName' meta-data value '%s': %s."), *InEnum->GetPathName(), *EnumEntryName, *ValidationError.ToString())
3134 Если (IsBlueprintGeneratedEnum(InEnum))
3136   Записывает в EnumEntryName значение InEnum->GetAuthoredNameStringByIndex(InEntryIndex)
3137   Если (FCString::IsPureAnsi(*EnumEntryName))
3140     Перебор — for (TCHAR& Char : EnumEntryName)
3142       Если (!FChar::IsAlnum(Char))
3144         Записывает в Char значение TEXT('_')
3148   Иначе
3151     Вызывает EnumEntryName.Reset()
3156 Если (EnumEntryName.IsEmpty())
3158   Записывает в EnumEntryName значение InEnum->GetNameStringByIndex(InEntryIndex)
3161 Возвращает PythonizeName(EnumEntryName, EPythonizeNameCase::Upper)
```

<a id="sym-315122"></a>

## PyGenUtil::GetDeprecatedEnumEntryPythonNames

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 3164 · function

```
TArray<FString> PyGenUtil::GetDeprecatedEnumEntryPythonNames(const UEnum * InEnum,const int32 InEntryIndex)
```

AST · строки 3164–3206

```
3166 Объявляет — TArray<FString> EnumEntryNames;
3170 Объявляет — const FString EnumEntryName = InEnum->GetMetaData(TEXT("ScriptName"), InEntryIndex);
3173 Если (!EnumEntryName.IsEmpty())
3175   Вызывает EnumEntryName.ParseIntoArray(EnumEntryNames, TEXT(";"), false)
3178   Если (EnumEntryNames.Num() > 0)
3180     Вызывает EnumEntryNames.RemoveAt(0, EAllowShrinking::No)
3184   Вызывает EnumEntryNames.RemoveAll([](FString& InStr) { InStr.TrimStartAndEndInline(); return InStr.IsEmpty(); })
3190   Перебор — for (FString& EnumEntryNamePart : EnumEntryNames)
3192     Объявляет — FText ValidationError;
3193     Если (!IsValidName(EnumEntryNamePart, &ValidationError))
3195       Вызывает REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("'%s' has an invalid 'ScriptName' meta-data value '%s' (from '%s'): %s."), *InEnum->GetPathName(), *EnumEntryNamePart, *EnumEntryName, *ValidationError.ToString())
3198     Записывает в EnumEntryNamePart значение PythonizeName(EnumEntryNamePart, EPythonizeNameCase::Upper)
3205 Возвращает EnumEntryNames
```

<a id="sym-315123"></a>

## PyGenUtil::GetDeprecatedEnumEntryPythonNames::__anon4a51ce591302

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 3185 · function

```
PyGenUtil::GetDeprecatedEnumEntryPythonNames::__anon4a51ce591302(FString& InStr)
```

Лямбда AST · строки 3185–3188

```
3184 Захват лямбды — []
3186 Вызывает InStr.TrimStartAndEndInline()
3187 Возвращает InStr.IsEmpty()
```

<a id="sym-315124"></a>

## PyGenUtil::GetDelegatePythonName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 3208 · function

```
FString PyGenUtil::GetDelegatePythonName(const UFunction * InDelegateSignature)
```

AST · строки 3208–3211

```
3210 Возвращает InDelegateSignature->GetName().LeftChop(19)
```

<a id="sym-315125"></a>

## PyGenUtil::GetFunctionPythonName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 3213 · function

```
FString PyGenUtil::GetFunctionPythonName(const UFunction * InFunc)
```

AST · строки 3213–3217

```
3215 Объявляет — FString FuncName = GetFieldPythonNameImpl(InFunc, ScriptNameMetaDataKey);
3216 Возвращает PythonizeName(FuncName, EPythonizeNameCase::Lower)
```

<a id="sym-315126"></a>

## PyGenUtil::GetDeprecatedFunctionPythonNames

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 3219 · function

```
TArray<TTuple<FSoftObjectPath,FString>> PyGenUtil::GetDeprecatedFunctionPythonNames(const UFunction * InFunc)
```

AST · строки 3219–3246

```
3221 Объявляет — const UClass* FuncOwner = InFunc->GetOwnerClass();
3222 Вызывает check(FuncOwner)
3224 Объявляет — TArray<TTuple<FSoftObjectPath, FString>> FuncNames = GetDeprecatedFieldPythonNamesImpl(InFunc, ScriptNameMetaDataKey);
3225 Если (FuncNames.Num() > 0)
3227   Объявляет — const FString FuncPythonName = GetFunctionPythonName(InFunc);
3228   Цикл — for (auto FuncNamesIt = FuncNames.CreateIterator(); FuncNamesIt; ++FuncNamesIt)
3230     Объявляет — FString& FuncName = FuncNamesIt->Value;
3235     Объявляет — const UFunction* DeprecatedFunc = FuncOwner->FindFunctionByName(*FuncName);
3236     Записывает в FuncName значение PythonizeName(FuncName, EPythonizeNameCase::Lower)
3237     Если (DeprecatedFunc && ShouldExportFunction(DeprecatedFunc) && (DeprecatedFunc != InFunc || FuncName.Equals(FuncPythonName)))
3239       Вызывает FuncNamesIt.RemoveCurrent()
3240       Переходит к следующей итерации — continue;
3245 Возвращает FuncNames
```

<a id="sym-315127"></a>

## PyGenUtil::GetScriptMethodPythonName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 3248 · function

```
FString PyGenUtil::GetScriptMethodPythonName(const UFunction * InFunc)
```

AST · строки 3248–3256

```
3250 Объявляет — FString ScriptMethodName;
3251 Если (GetFieldPythonNameFromMetaDataImpl(InFunc, ScriptMethodMetaDataKey, ScriptMethodName))
3253   Возвращает PythonizeName(ScriptMethodName, EPythonizeNameCase::Lower)
3255 Возвращает GetFunctionPythonName(InFunc)
```

<a id="sym-315128"></a>

## PyGenUtil::GetDeprecatedScriptMethodPythonNames

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 3258 · function

```
TArray<TTuple<FSoftObjectPath,FString>> PyGenUtil::GetDeprecatedScriptMethodPythonNames(const UFunction * InFunc)
```

AST · строки 3258–3271

```
3260 Объявляет — TArray<TTuple<FSoftObjectPath, FString>> ScriptMethodNames;
3261 Если (GetDeprecatedFieldPythonNamesFromMetaDataImpl(InFunc, ScriptMethodMetaDataKey, ScriptMethodNames))
3263   Перебор — for (TTuple<FSoftObjectPath, FString>& ScriptMethodNamePair : ScriptMethodNames)
3265     Объявляет — FString& ScriptMethodName = ScriptMethodNamePair.Value;
3266     Записывает в ScriptMethodName значение PythonizeName(ScriptMethodName, EPythonizeNameCase::Lower)
3268   Возвращает ScriptMethodNames
3270 Возвращает GetDeprecatedFunctionPythonNames(InFunc)
```

<a id="sym-315129"></a>

## PyGenUtil::GetScriptConstantPythonName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 3273 · function

```
FString PyGenUtil::GetScriptConstantPythonName(const UFunction * InFunc)
```

AST · строки 3273–3281

```
3275 Объявляет — FString ScriptConstantName;
3276 Если (!GetFieldPythonNameFromMetaDataImpl(InFunc, ScriptConstantMetaDataKey, ScriptConstantName))
3278   Записывает в ScriptConstantName значение GetFieldPythonNameImpl(InFunc, ScriptNameMetaDataKey)
3280 Возвращает PythonizeName(ScriptConstantName, EPythonizeNameCase::Upper)
```

<a id="sym-315130"></a>

## PyGenUtil::GetDeprecatedScriptConstantPythonNames

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 3283 · function

```
TArray<TTuple<FSoftObjectPath,FString>> PyGenUtil::GetDeprecatedScriptConstantPythonNames(const UFunction * InFunc)
```

AST · строки 3283–3296

```
3285 Объявляет — TArray<TTuple<FSoftObjectPath, FString>> ScriptConstantNames;
3286 Если (!GetDeprecatedFieldPythonNamesFromMetaDataImpl(InFunc, ScriptConstantMetaDataKey, ScriptConstantNames))
3288   Записывает в ScriptConstantNames значение GetDeprecatedFieldPythonNamesImpl(InFunc, ScriptNameMetaDataKey)
3290 Перебор — for (TTuple<FSoftObjectPath, FString>& ScriptConstantNamePair : ScriptConstantNames)
3292   Объявляет — FString& ScriptConstantName = ScriptConstantNamePair.Value;
3293   Записывает в ScriptConstantName значение PythonizeName(ScriptConstantName, EPythonizeNameCase::Upper)
3295 Возвращает ScriptConstantNames
```

<a id="sym-315131"></a>

## PyGenUtil::GetPropertyPythonName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 3298 · function

```
FString PyGenUtil::GetPropertyPythonName(const FProperty * InProp)
```

AST · строки 3298–3302

```
3300 Объявляет — FString PropName = GetFieldPythonNameImpl(InProp, ScriptNameMetaDataKey);
3301 Возвращает PythonizePropertyName(PropName, EPythonizeNameCase::Lower)
```

<a id="sym-315132"></a>

## PyGenUtil::GetDeprecatedPropertyPythonNames

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 3304 · function

```
TArray<TTuple<FSoftObjectPath,FString>> PyGenUtil::GetDeprecatedPropertyPythonNames(const FProperty * InProp)
```

AST · строки 3304–3331

```
3306 Объявляет — const UStruct* PropOwner = InProp->GetOwnerStruct();
3307 Вызывает check(PropOwner)
3309 Объявляет — TArray<TTuple<FSoftObjectPath, FString>> PropNames = GetDeprecatedFieldPythonNamesImpl(InProp, ScriptNameMetaDataKey);
3310 Если (PropNames.Num() > 0)
3312   Объявляет — const FString PropPythonName = GetPropertyPythonName(InProp);
3313   Цикл — for (auto PropNamesIt = PropNames.CreateIterator(); PropNamesIt; ++PropNamesIt)
3315     Объявляет — FString& PropName = PropNamesIt->Value;
3320     Объявляет — const FProperty* DeprecatedProp = PropOwner->FindPropertyByName(*PropName);
3321     Записывает в PropName значение PythonizeName(PropName, EPythonizeNameCase::Lower)
3322     Если (DeprecatedProp && ShouldExportProperty(DeprecatedProp) && (DeprecatedProp != InProp || PropName.Equals(PropPythonName)))
3324       Вызывает PropNamesIt.RemoveCurrent()
3325       Переходит к следующей итерации — continue;
3330 Возвращает PropNames
```

<a id="sym-315133"></a>

## PyGenUtil::GetPropertyTypePythonName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 3333 · function

```
FString PyGenUtil::GetPropertyTypePythonName(const FProperty * InProp,const bool InIncludeUnrealNamespace,const bool InIsForDocString,EPythonizeFlags InPythonizeFlags)
```

AST с фрагментами · строки 3333–3462

```
3335 Объявляет — const TCHAR* UnrealNamespace = InIncludeUnrealNamespace ? TEXT("unreal.") : TEXT("");
3337 Объявляет — auto GetTypeWithCoercionHint = [InPythonizeFlags, UnrealNamespace](const TCHAR* TypeName) -> FString { if (EnumHasAnyFlags(InPythonizeFlags, EPythonizeFlags::WithTypeCoercion)) { // Supports using a python string in place of a unreal.Name() or unreal.Text(). return FString::Printf(TEXT("Union[%s%s, str]"), UnrealNamespace, TypeName); } return FString::Printf(TEXT("%s%s"), UnrealNamespace, TypeName); };
3347 Операция — #define GET_PROPERTY_TYPE(TYPE, VALUE) \ if (CastField<const TYPE>(InProp) != nullptr) \ { \ return (VALUE); \ }
3353 Вызывает GET_PROPERTY_TYPE(FBoolProperty, TEXT("bool"))
3354 Вызывает GET_PROPERTY_TYPE(FInt8Property, InIsForDocString ? TEXT("int8") : TEXT("int"))
3355 Вызывает GET_PROPERTY_TYPE(FInt16Property, InIsForDocString ? TEXT("int16") : TEXT("int"))
3356 Вызывает GET_PROPERTY_TYPE(FUInt16Property, InIsForDocString ? TEXT("uint16") : TEXT("int"))
3357 Вызывает GET_PROPERTY_TYPE(FIntProperty, InIsForDocString ? TEXT("int32") : TEXT("int"))
3358 Вызывает GET_PROPERTY_TYPE(FUInt32Property, InIsForDocString ? TEXT("uint32") : TEXT("int"))
3359 Вызывает GET_PROPERTY_TYPE(FInt64Property, InIsForDocString ? TEXT("int64") : TEXT("int"))
3360 Вызывает GET_PROPERTY_TYPE(FUInt64Property, InIsForDocString ? TEXT("uint64") : TEXT("int"))
3361 Вызывает GET_PROPERTY_TYPE(FFloatProperty, TEXT("float"))
3362 Вызывает GET_PROPERTY_TYPE(FDoubleProperty, InIsForDocString ? TEXT("double") : TEXT("float"))
3363 Вызывает GET_PROPERTY_TYPE(FStrProperty, TEXT("str"))
3364 Вызывает GET_PROPERTY_TYPE(FNameProperty, GetTypeWithCoercionHint(TEXT("Name")))
3365 Вызывает GET_PROPERTY_TYPE(FTextProperty, GetTypeWithCoercionHint(TEXT("Text")))
3366 Вызывает GET_PROPERTY_TYPE(FFieldPathProperty, InIncludeUnrealNamespace ? TEXT("unreal.FieldPath") : TEXT("FieldPath"))
3368 Если (const FByteProperty* ByteProp = CastField<const FByteProperty>(InProp))
3370   Если (ByteProp->Enum)
3372     Возвращает FString::Printf(TEXT("%s%s"), UnrealNamespace, *GetEnumPythonName(ByteProp->Enum))
3374   Иначе
3376     Возвращает InIsForDocString ? TEXT("uint8") : TEXT("int")
3379 Если (const FEnumProperty* EnumProp = CastField<const FEnumProperty>(InProp))
3381   Возвращает FString::Printf(TEXT("%s%s"), UnrealNamespace, *GetEnumPythonName(EnumProp->GetEnum()))
3383 Если (const FClassProperty* ClassProp = CastField<const FClassProperty>(InProp))
3385   Если (InIsForDocString)
3387     Возвращает FString::Printf(TEXT("type(%s%s)"), UnrealNamespace, *GetClassPythonName(ClassProp->PropertyClass))
3389   Иначе
3389     Если (EnumHasAnyFlags(InPythonizeFlags, EPythonizeFlags::WithTypeCoercion))
3392       Возвращает FString::Printf(TEXT("Union[%sClass, type]"), UnrealNamespace)
3395 Если (const FObjectPropertyBase* ObjProp = CastField<const FObjectPropertyBase>(InProp))
3397   Возвращает (EnumHasAnyFlags(InPythonizeFlags, EPythonizeFlags::WithOptionalType)) ? FString::Printf(TEXT("Optional[%s%s]"), UnrealNamespace, *GetClassPythonName(ObjProp->PropertyClass)) // None can be assigned to object. : FString::Printf(TEXT("%s%s"), UnrealNamespace, *GetClassPythonName(ObjProp->PropertyClass))
3401 Если (const FInterfaceProperty* InterfaceProp = CastField<const FInterfaceProperty>(InProp))
3403   Возвращает (EnumHasAnyFlags(InPythonizeFlags, EPythonizeFlags::WithOptionalType)) ? FString::Printf(TEXT("Optional[%s%s]"), UnrealNamespace, *GetClassPythonName(InterfaceProp->InterfaceClass)) // None can be assigned to Interface. : FString::Printf(TEXT("%s%s"), UnrealNamespace, *GetClassPythonName(InterfaceProp->InterfaceClass))
3407 Если (const FOptionalProperty* OptionalProperty = CastField<const FOptionalProperty>(InProp))
3409   Возвращает FString::Printf(TEXT("Optional[%s]"), *GetPropertyTypePythonName(OptionalProperty->GetValueProperty(), InIncludeUnrealNamespace, InIsForDocString, InPythonizeFlags))
3411 Если (const FStructProperty* StructProp = CastField<const FStructProperty>(InProp))
3414   Возвращает (EnumHasAnyFlags(InPythonizeFlags, EPythonizeFlags::WithTypeCoercion)) ? FString::Printf(TEXT("Union[%s%s, Iterable[Any], Mapping[str, Any]]"), UnrealNamespace, *GetStructPythonName(StructProp->Struct)) : FString::Printf(TEXT("%s%s"), UnrealNamespace, *GetStructPythonName(StructProp->Struct))
3418 Если (const FDelegateProperty* DelegateProp = CastField<const FDelegateProperty>(InProp))
3420   Возвращает FString::Printf(TEXT("%s%s"), UnrealNamespace, *GetDelegatePythonName(DelegateProp->SignatureFunction))
3422 Если (const FMulticastDelegateProperty* MulticastDelegateProp = CastField<const FMulticastDelegateProperty>(InProp))
3424   Возвращает FString::Printf(TEXT("%s%s"), UnrealNamespace, *GetDelegatePythonName(MulticastDelegateProp->SignatureFunction))
3426 Если (const FArrayProperty* ArrayProperty = CastField<const FArrayProperty>(InProp))
3429   Возвращает EnumHasAnyFlags(InPythonizeFlags, EPythonizeFlags::WithTypeCoercion) ? FString::Printf(TEXT("Iterable[%s]"), *GetPropertyTypePythonName(ArrayProperty->Inner, InIncludeUnrealNamespace, InIsForDocString, InPythonizeFlags)) : FString::Printf(TEXT("Array[%s]"), *GetPropertyTypePythonName(ArrayProperty->Inner, InIncludeUnrealNamespace, InIsForDocString, InPythonizeFlags))
3434 Если (const FSetProperty* SetProperty = CastField<const FSetProperty>(InProp))
3437   Возвращает EnumHasAnyFlags(InPythonizeFlags, EPythonizeFlags::WithTypeCoercion) ? FString::Printf(TEXT("Iterable[%s]"), *GetPropertyTypePythonName(SetProperty->ElementProp, InIncludeUnrealNamespace, InIsForDocString, InPythonizeFlags)) : FString::Printf(TEXT("%sSet[%s]"), UnrealNamespace, *GetPropertyTypePythonName(SetProperty->ElementProp, InIncludeUnrealNamespace, InIsForDocString, InPythonizeFlags))
3441 Если (const FMapProperty* MapProperty = CastField<const FMapProperty>(InProp))
3444   Если (EnumHasAnyFlags(InPythonizeFlags, EPythonizeFlags::WithTypeCoercion))
3447     Объявляет — FString KeyTypeDecl = GetPropertyTypePythonName(MapProperty->KeyProp, InIncludeUnrealNamespace, InIsForDocString, InPythonizeFlags);
3448     Объявляет — FString ValueTypeDecl = GetPropertyTypePythonName(MapProperty->ValueProp, InIncludeUnrealNamespace, InIsForDocString, InPythonizeFlags);
3449     Возвращает FString::Printf(TEXT("Union[Mapping[%s, %s], Iterable[Tuple[%s, %s]], List[List[Union[%s, %s]]]]"), *KeyTypeDecl, *ValueTypeDecl, *KeyTypeDecl, *ValueTypeDecl, *KeyTypeDecl, *ValueTypeDecl)
3451   Иначе
3453     Возвращает FString::Printf(TEXT("%sMap[%s, %s]"), UnrealNamespace, *GetPropertyTypePythonName(MapProperty->KeyProp, InIncludeUnrealNamespace, InIsForDocString, InPythonizeFlags), *GetPropertyTypePythonName(MapProperty->ValueProp, InIncludeUnrealNamespace, InIsForDocString, InPythonizeFlags))
3459 Возвращает InIsForDocString ? TEXT("'undefined'") : TEXT("type")
3461 Операция — #undef GET_PROPERTY_TYPE
```

<a id="sym-315134"></a>

## PyGenUtil::GetPropertyTypePythonName::__anon4a51ce591402

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 3338 · function

```
FString PyGenUtil::GetPropertyTypePythonName::__anon4a51ce591402(const TCHAR* TypeName)
```

Лямбда AST · строки 3338–3345

```
3337 Захват лямбды — [InPythonizeFlags, UnrealNamespace]
3339 Если (EnumHasAnyFlags(InPythonizeFlags, EPythonizeFlags::WithTypeCoercion))
3342   Возвращает FString::Printf(TEXT("Union[%s%s, str]"), UnrealNamespace, TypeName)
3344 Возвращает FString::Printf(TEXT("%s%s"), UnrealNamespace, TypeName)
```

<a id="sym-315135"></a>

## PyGenUtil::GetPropertyPythonType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 3464 · function

```
FString PyGenUtil::GetPropertyPythonType(const FProperty * InProp)
```

AST · строки 3464–3469

```
3466 Объявляет — FString RetStr;
3467 Вызывает AppendPropertyPythonType(InProp, RetStr)
3468 Возвращает RetStr
```

<a id="sym-315136"></a>

## PyGenUtil::AppendPropertyPythonType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 3471 · function

```
void PyGenUtil::AppendPropertyPythonType(const FProperty * InProp,FString & OutStr)
```

AST · строки 3471–3474

```
3473 Обновляет OutStr операцией += с GetPropertyTypePythonName(InProp)
```

<a id="sym-315137"></a>

## PyGenUtil::AppendPropertyPythonReadWriteState

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 3476 · function

```
void PyGenUtil::AppendPropertyPythonReadWriteState(const FProperty * InProp,FString & OutStr,const uint64 InReadOnlyFlags)
```

AST · строки 3476–3479

```
3478 Обновляет OutStr операцией += с (InProp->HasAnyPropertyFlags(InReadOnlyFlags) ? TEXT(" [Read-Only]") : TEXT(" [Read-Write]"))
```

<a id="sym-315138"></a>

## PyGenUtil::GetFieldTooltipImpl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 3482 · function

```
FString PyGenUtil::GetFieldTooltipImpl(const FieldType * InField)
```

AST · строки 3482–3487

```
3486 Возвращает *FTextInspector::GetSourceString(InField->GetToolTipText())
```

<a id="sym-315139"></a>

## PyGenUtil::GetFieldTooltip

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 3489 · function

```
FString PyGenUtil::GetFieldTooltip(const UField * InField)
```

Возвращает результат GetFieldTooltipImpl с аргументами InField. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3489–3492

```
3491 Возвращает GetFieldTooltipImpl(InField)
```

<a id="sym-315140"></a>

## PyGenUtil::GetFieldTooltip

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 3494 · function

```
FString PyGenUtil::GetFieldTooltip(const FField * InField)
```

Возвращает результат GetFieldTooltipImpl с аргументами InField. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3494–3497

```
3496 Возвращает GetFieldTooltipImpl(InField)
```

<a id="sym-315141"></a>

## PyGenUtil::GetEnumEntryTooltip

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 3499 · function

```
FString PyGenUtil::GetEnumEntryTooltip(const UEnum * InEnum,const int64 InEntryIndex)
```

AST · строки 3499–3504

```
3503 Возвращает *FTextInspector::GetSourceString(InEnum->GetToolTipTextByIndex(InEntryIndex))
```

<a id="sym-315142"></a>

## PyGenUtil::BuildSourceInformationDocString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 3506 · function

```
FString PyGenUtil::BuildSourceInformationDocString(const UField * InOwnerType)
```

AST · строки 3506–3511

```
3508 Объявляет — FString Str;
3509 Вызывает AppendSourceInformationDocString(InOwnerType, Str)
3510 Возвращает Str
```

<a id="sym-315143"></a>

## PyGenUtil::AppendSourceInformationDocString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 3513 · function

```
void PyGenUtil::AppendSourceInformationDocString(const UField * InOwnerType,FString & OutStr)
```

AST с фрагментами · строки 3513–3557

```
3515 Если (!InOwnerType)
3517   Завершает вызов без значения
3520 Если (!OutStr.IsEmpty())
3522   Если (OutStr[OutStr.Len() - 1] != TEXT('\n'))
3524     Обновляет OutStr операцией += с LINE_TERMINATOR
3528 Объявляет — const UPackage* OwnerPackage = InOwnerType->GetOutermost();
3529 Объявляет — const FString OwnerPackageName = OwnerPackage->GetName();
3531 Если (FPackageName::IsScriptPackage(OwnerPackageName))
3533   Объявляет — static const FName ModuleRelativePathMetaDataKey = "ModuleRelativePath";
3535   Объявляет — const FString TypePlugin = GetFieldPlugin(InOwnerType);
3536   Объявляет — const FString TypeModule = GetFieldModule(InOwnerType);
3537   Объявляет — const FString TypeFile = FPaths::GetCleanFilename(InOwnerType->GetMetaData(ModuleRelativePathMetaDataKey));
3539   Обновляет OutStr операцией += с LINE_TERMINATOR TEXT("**C++ Source:**")
3539   Операция — LINE_TERMINATOR
3540   Если (!TypePlugin.IsEmpty())
3542     Обновляет OutStr операцией += с LINE_TERMINATOR TEXT("- **Plugin**: ")
3543     Обновляет OutStr операцией += с TypePlugin
3545   Обновляет OutStr операцией += с LINE_TERMINATOR TEXT("- **Module**: ")
3546   Обновляет OutStr операцией += с TypeModule
3547   Обновляет OutStr операцией += с LINE_TERMINATOR TEXT("- **File**: ")
3548   Обновляет OutStr операцией += с TypeFile
3549   Обновляет OutStr операцией += с LINE_TERMINATOR
3551 Иначе
3553   Обновляет OutStr операцией += с LINE_TERMINATOR TEXT("**Asset Source:**")
3553   Операция — LINE_TERMINATOR
3554   Обновляет OutStr операцией += с LINE_TERMINATOR TEXT("- **Package**: ")
3555   Обновляет OutStr операцией += с OwnerPackageName
```

<a id="sym-315144"></a>

## PyGenUtil::SaveGeneratedTextFile

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 3559 · function

```
bool PyGenUtil::SaveGeneratedTextFile(const TCHAR * InFilename,FStringView InFileContents,const bool InForceWrite)
```

AST · строки 3559–3585

```
3561 Объявляет — bool bWriteFile = InForceWrite;
3563 Если (!bWriteFile)
3565   Объявляет — FString CurrentFileContents;
3566   Если (FFileHelper::LoadFileToString(CurrentFileContents, InFilename))
3569     Записывает в bWriteFile значение !InFileContents.Equals(CurrentFileContents, ESearchCase::CaseSensitive)
3571   Иначе
3574     Записывает в bWriteFile значение true
3578 Если (bWriteFile)
3580   Возвращает FFileHelper::SaveStringToFile(InFileContents, InFilename, FFileHelper::EEncodingOptions::ForceUTF8)
3584 Возвращает true
```

<a id="sym-315145"></a>

## PyGenUtil::SetTypeHintingMode

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 3587 · function

```
void PyGenUtil::SetTypeHintingMode(ETypeHintingMode InMode)
```

Выполняет присваивание GTypeHintingMode из InMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3587–3590

```
3589 Записывает в GTypeHintingMode значение InMode
```

<a id="sym-315146"></a>

## PyGenUtil::GetTypeHintingMode

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 3592 · function

```
ETypeHintingMode PyGenUtil::GetTypeHintingMode()
```

AST · строки 3592–3599

```
3594 Если (!IsTypeHintingEnabled())
3596   Возвращает ETypeHintingMode::Off
3598 Возвращает GTypeHintingMode
```

<a id="sym-315147"></a>

## PyGenUtil::IsTypeHintingEnabled

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.cpp, строка 3601 · function

```
bool PyGenUtil::IsTypeHintingEnabled()
```

AST · строки 3601–3610

```
3605 Ветка препроцессора — #if PY_MAJOR_VERSION >= 3 && PY_MINOR_VERSION >= 7
3606   Возвращает GTypeHintingMode != ETypeHintingMode::Off
3607   Ветка препроцессора — #else
3608     Возвращает false
```

<a id="sym-315148"></a>

## FReportPythonGenerationIssue_Private::ConditionalBreak

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 25 · function

```
void FReportPythonGenerationIssue_Private::ConditionalBreak(const ELogVerbosity::Type InVerbosity)
```

AST · строки 25–31

```
27 Если (InVerbosity <= ELogVerbosity::Error && FPlatformMisc::IsDebuggerPresent())
29   Вызывает UE_DEBUG_BREAK()
```

<a id="sym-315149"></a>

## PyGenUtil::FCaseSensitiveStringMapFuncs::GetSetKey

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 76 · function

```
const FString & PyGenUtil::FCaseSensitiveStringMapFuncs::GetSetKey(const TPair<FString,ValueType> & Element)
```

Границы Ctags · строки 76–79

```
78 Возвращает Element.Key
```

<a id="sym-315150"></a>

## PyGenUtil::FCaseSensitiveStringMapFuncs::Matches

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 80 · function

```
bool PyGenUtil::FCaseSensitiveStringMapFuncs::Matches(const FString & A,const FString & B)
```

Возвращает результат A.Equals с аргументами B, ESearchCase::CaseSensitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает A.Equals(B, ESearchCase::CaseSensitive)
```

<a id="sym-315151"></a>

## PyGenUtil::FCaseSensitiveStringMapFuncs::GetKeyHash

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 84 · function

```
uint32 PyGenUtil::FCaseSensitiveStringMapFuncs::GetKeyHash(const FString & Key)
```

AST · строки 84–87

```
86 Возвращает FCrc::StrCrc32<TCHAR>(*Key)
```

<a id="sym-315152"></a>

## PyGenUtil::FMultithreadedGenerationContext::FMultithreadedGenerationContext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 93 · prototype

```
PyGenUtil::FMultithreadedGenerationContext::FMultithreadedGenerationContext()
```

[Разбор связанной реализации](symbols-0315.md#sym-314990)

<a id="sym-315153"></a>

## PyGenUtil::FMultithreadedGenerationContext::~FMultithreadedGenerationContext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 94 · prototype

```
PyGenUtil::FMultithreadedGenerationContext::~FMultithreadedGenerationContext()
```

[Разбор связанной реализации](symbols-0315.md#sym-314991)

<a id="sym-315154"></a>

## PyGenUtil::FMultithreadedGenerationContext::IsMultithreadedGenerationActive

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 96 · prototype

```
bool PyGenUtil::FMultithreadedGenerationContext::IsMultithreadedGenerationActive()
```

[Разбор связанной реализации](symbols-0315.md#sym-314992)

<a id="sym-315155"></a>

## PyGenUtil::FMultithreadedGenerationContext::EnqueueGameThreadTask

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 97 · prototype

```
void PyGenUtil::FMultithreadedGenerationContext::EnqueueGameThreadTask(TFunction<void ()> && Task)
```

[Разбор связанной реализации](symbols-0315.md#sym-314993)

<a id="sym-315156"></a>

## PyGenUtil::FMultithreadedGenerationContext::ExecuteGameThreadTask

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 98 · prototype

```
void PyGenUtil::FMultithreadedGenerationContext::ExecuteGameThreadTask(TFunctionRef<void ()> Task)
```

[Разбор связанной реализации](symbols-0315.md#sym-314994)

<a id="sym-315157"></a>

## PyGenUtil::FMultithreadedGenerationContext::ExecuteGameThreadTasks

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 100 · prototype

```
bool PyGenUtil::FMultithreadedGenerationContext::ExecuteGameThreadTasks()
```

[Разбор связанной реализации](symbols-0315.md#sym-314997)

<a id="sym-315158"></a>

## PyGenUtil::FMultithreadedGenerationContext::ExecuteGameThreadTasksAndWait

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 101 · prototype

```
void PyGenUtil::FMultithreadedGenerationContext::ExecuteGameThreadTasksAndWait()
```

[Разбор связанной реализации](symbols-0315.md#sym-314996)

<a id="sym-315159"></a>

## PyGenUtil::FMultithreadedGenerationContext::GetMultithreadedGenerationRef

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 104 · prototype

```
bool & PyGenUtil::FMultithreadedGenerationContext::GetMultithreadedGenerationRef()
```

[Разбор связанной реализации](symbols-0315.md#sym-314999)

<a id="sym-315160"></a>

## PyGenUtil::FNativePythonModule::FNativePythonModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 110 · function

```
PyGenUtil::FNativePythonModule::FNativePythonModule()
```

AST · строки 110–115

```
111 Инициализирует — : PyModule(nullptr) , PyModuleMethods(nullptr) , PyModuleTypes()
114 Пустое тело функции.
```

<a id="sym-315161"></a>

## PyGenUtil::FNativePythonModule::FNativePythonModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 117 · prototype

```
PyGenUtil::FNativePythonModule::FNativePythonModule(FNativePythonModule &&)
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315162"></a>

## PyGenUtil::FNativePythonModule::FNativePythonModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 118 · prototype

```
PyGenUtil::FNativePythonModule::FNativePythonModule(const FNativePythonModule &)
```

Явное объявление · строки 118–118

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315163"></a>

## PyGenUtil::FNativePythonModule::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 119 · prototype

```
FNativePythonModule & PyGenUtil::FNativePythonModule::operator =(FNativePythonModule &&)
```

Явное объявление · строки 119–119

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315164"></a>

## PyGenUtil::FNativePythonModule::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 120 · prototype

```
FNativePythonModule & PyGenUtil::FNativePythonModule::operator =(const FNativePythonModule &)
```

Явное объявление · строки 120–120

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315165"></a>

## PyGenUtil::FNativePythonModule::AddType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 123 · prototype

```
void PyGenUtil::FNativePythonModule::AddType(PyTypeObject * InType)
```

[Разбор связанной реализации](symbols-0315.md#sym-315000)

Комментарий исходника

```
Add the given type to this module (the type must have had PyType_Ready called on it)
```

<a id="sym-315166"></a>

## PyGenUtil::FGeneratedWrappedMethodParameter::FGeneratedWrappedMethodParameter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 138 · function

```
PyGenUtil::FGeneratedWrappedMethodParameter::FGeneratedWrappedMethodParameter()
```

AST · строки 138–141

```
139 Инициализирует — : ParamProp(nullptr)
140 Пустое тело функции.
```

<a id="sym-315167"></a>

## PyGenUtil::FGeneratedWrappedMethodParameter::FGeneratedWrappedMethodParameter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 143 · prototype

```
PyGenUtil::FGeneratedWrappedMethodParameter::FGeneratedWrappedMethodParameter(FGeneratedWrappedMethodParameter &&)
```

Явное объявление · строки 143–143

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315168"></a>

## PyGenUtil::FGeneratedWrappedMethodParameter::FGeneratedWrappedMethodParameter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 144 · prototype

```
PyGenUtil::FGeneratedWrappedMethodParameter::FGeneratedWrappedMethodParameter(const FGeneratedWrappedMethodParameter &)
```

Явное объявление · строки 144–144

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315169"></a>

## PyGenUtil::FGeneratedWrappedMethodParameter::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 145 · prototype

```
FGeneratedWrappedMethodParameter & PyGenUtil::FGeneratedWrappedMethodParameter::operator =(FGeneratedWrappedMethodParameter &&)
```

Явное объявление · строки 145–145

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315170"></a>

## PyGenUtil::FGeneratedWrappedMethodParameter::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 146 · prototype

```
FGeneratedWrappedMethodParameter & PyGenUtil::FGeneratedWrappedMethodParameter::operator =(const FGeneratedWrappedMethodParameter &)
```

Явное объявление · строки 146–146

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315171"></a>

## PyGenUtil::FGeneratedWrappedFunction::FGeneratedWrappedFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 169 · function

```
PyGenUtil::FGeneratedWrappedFunction::FGeneratedWrappedFunction()
```

AST · строки 169–172

```
170 Инициализирует — : Func(nullptr)
171 Пустое тело функции.
```

<a id="sym-315172"></a>

## PyGenUtil::FGeneratedWrappedFunction::FGeneratedWrappedFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 174 · prototype

```
PyGenUtil::FGeneratedWrappedFunction::FGeneratedWrappedFunction(FGeneratedWrappedFunction &&)
```

Явное объявление · строки 174–174

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315173"></a>

## PyGenUtil::FGeneratedWrappedFunction::FGeneratedWrappedFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 175 · prototype

```
PyGenUtil::FGeneratedWrappedFunction::FGeneratedWrappedFunction(const FGeneratedWrappedFunction &)
```

Явное объявление · строки 175–175

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315174"></a>

## PyGenUtil::FGeneratedWrappedFunction::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 176 · prototype

```
FGeneratedWrappedFunction & PyGenUtil::FGeneratedWrappedFunction::operator =(FGeneratedWrappedFunction &&)
```

Явное объявление · строки 176–176

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315175"></a>

## PyGenUtil::FGeneratedWrappedFunction::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 177 · prototype

```
FGeneratedWrappedFunction & PyGenUtil::FGeneratedWrappedFunction::operator =(const FGeneratedWrappedFunction &)
```

Явное объявление · строки 177–177

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315176"></a>

## PyGenUtil::FGeneratedWrappedFunction::SetFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 180 · prototype

```
void PyGenUtil::FGeneratedWrappedFunction::SetFunction(const UFunction * InFunc,const uint32 InSetFuncFlags=SFF_All)
```

[Разбор связанной реализации](symbols-0316.md#sym-315001)

Комментарий исходника

```
Set the function, optionally also calculating some data about it
```

<a id="sym-315177"></a>

## PyGenUtil::FGeneratedWrappedMethod::FGeneratedWrappedMethod

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 198 · function

```
PyGenUtil::FGeneratedWrappedMethod::FGeneratedWrappedMethod()
```

AST · строки 198–202

```
199 Инициализирует — : MethodCallback(nullptr) , MethodFlags(0)
201 Пустое тело функции.
```

<a id="sym-315178"></a>

## PyGenUtil::FGeneratedWrappedMethod::FGeneratedWrappedMethod

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 204 · prototype

```
PyGenUtil::FGeneratedWrappedMethod::FGeneratedWrappedMethod(FGeneratedWrappedMethod &&)
```

Явное объявление · строки 204–204

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315179"></a>

## PyGenUtil::FGeneratedWrappedMethod::FGeneratedWrappedMethod

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 205 · prototype

```
PyGenUtil::FGeneratedWrappedMethod::FGeneratedWrappedMethod(const FGeneratedWrappedMethod &)
```

Явное объявление · строки 205–205

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315180"></a>

## PyGenUtil::FGeneratedWrappedMethod::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 206 · prototype

```
FGeneratedWrappedMethod & PyGenUtil::FGeneratedWrappedMethod::operator =(FGeneratedWrappedMethod &&)
```

Явное объявление · строки 206–206

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315181"></a>

## PyGenUtil::FGeneratedWrappedMethod::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 207 · prototype

```
FGeneratedWrappedMethod & PyGenUtil::FGeneratedWrappedMethod::operator =(const FGeneratedWrappedMethod &)
```

Явное объявление · строки 207–207

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315182"></a>

## PyGenUtil::FGeneratedWrappedMethod::ToPython

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 210 · prototype

```
void PyGenUtil::FGeneratedWrappedMethod::ToPython(FPyMethodWithClosureDef & OutPyMethod) const
```

[Разбор связанной реализации](symbols-0316.md#sym-315002)

Комментарий исходника

```
Convert this wrapper type to its Python type
```

<a id="sym-315183"></a>

## PyGenUtil::FGeneratedWrappedMethods::FGeneratedWrappedMethods

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 231 · prototype

```
PyGenUtil::FGeneratedWrappedMethods::FGeneratedWrappedMethods()
```

Явное объявление · строки 231–231

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315184"></a>

## PyGenUtil::FGeneratedWrappedMethods::FGeneratedWrappedMethods

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 232 · prototype

```
PyGenUtil::FGeneratedWrappedMethods::FGeneratedWrappedMethods(FGeneratedWrappedMethods &&)
```

Явное объявление · строки 232–232

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315185"></a>

## PyGenUtil::FGeneratedWrappedMethods::FGeneratedWrappedMethods

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 233 · prototype

```
PyGenUtil::FGeneratedWrappedMethods::FGeneratedWrappedMethods(const FGeneratedWrappedMethods &)
```

Явное объявление · строки 233–233

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-315186"></a>

## PyGenUtil::FGeneratedWrappedMethods::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 234 · prototype

```
FGeneratedWrappedMethods & PyGenUtil::FGeneratedWrappedMethods::operator =(FGeneratedWrappedMethods &&)
```

Явное объявление · строки 234–234

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315187"></a>

## PyGenUtil::FGeneratedWrappedMethods::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 235 · prototype

```
FGeneratedWrappedMethods & PyGenUtil::FGeneratedWrappedMethods::operator =(const FGeneratedWrappedMethods &)
```

Явное объявление · строки 235–235

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-315188"></a>

## PyGenUtil::FGeneratedWrappedMethods::Finalize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 238 · prototype

```
void PyGenUtil::FGeneratedWrappedMethods::Finalize()
```

[Разбор связанной реализации](symbols-0316.md#sym-315003)

Комментарий исходника

```
Called to ready the generated methods with Python
```

<a id="sym-315189"></a>

## PyGenUtil::FGeneratedWrappedDynamicMethod::FGeneratedWrappedDynamicMethod

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 250 · prototype

```
PyGenUtil::FGeneratedWrappedDynamicMethod::FGeneratedWrappedDynamicMethod()
```

Явное объявление · строки 250–250

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315190"></a>

## PyGenUtil::FGeneratedWrappedDynamicMethod::FGeneratedWrappedDynamicMethod

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 251 · prototype

```
PyGenUtil::FGeneratedWrappedDynamicMethod::FGeneratedWrappedDynamicMethod(FGeneratedWrappedDynamicMethod &&)
```

Явное объявление · строки 251–251

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315191"></a>

## PyGenUtil::FGeneratedWrappedDynamicMethod::FGeneratedWrappedDynamicMethod

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 252 · prototype

```
PyGenUtil::FGeneratedWrappedDynamicMethod::FGeneratedWrappedDynamicMethod(const FGeneratedWrappedDynamicMethod &)
```

Явное объявление · строки 252–252

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315192"></a>

## PyGenUtil::FGeneratedWrappedDynamicMethod::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 253 · prototype

```
FGeneratedWrappedDynamicMethod & PyGenUtil::FGeneratedWrappedDynamicMethod::operator =(FGeneratedWrappedDynamicMethod &&)
```

Явное объявление · строки 253–253

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315193"></a>

## PyGenUtil::FGeneratedWrappedDynamicMethod::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 254 · prototype

```
FGeneratedWrappedDynamicMethod & PyGenUtil::FGeneratedWrappedDynamicMethod::operator =(const FGeneratedWrappedDynamicMethod &)
```

Явное объявление · строки 254–254

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315194"></a>

## PyGenUtil::FGeneratedWrappedDynamicMethodWithClosure::FGeneratedWrappedDynamicMethodWithClosure

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 266 · prototype

```
PyGenUtil::FGeneratedWrappedDynamicMethodWithClosure::FGeneratedWrappedDynamicMethodWithClosure()
```

Явное объявление · строки 266–266

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315195"></a>

## PyGenUtil::FGeneratedWrappedDynamicMethodWithClosure::FGeneratedWrappedDynamicMethodWithClosure

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 267 · prototype

```
PyGenUtil::FGeneratedWrappedDynamicMethodWithClosure::FGeneratedWrappedDynamicMethodWithClosure(FGeneratedWrappedDynamicMethodWithClosure &&)
```

Явное объявление · строки 267–267

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315196"></a>

## PyGenUtil::FGeneratedWrappedDynamicMethodWithClosure::FGeneratedWrappedDynamicMethodWithClosure

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 268 · prototype

```
PyGenUtil::FGeneratedWrappedDynamicMethodWithClosure::FGeneratedWrappedDynamicMethodWithClosure(const FGeneratedWrappedDynamicMethodWithClosure &)
```

Явное объявление · строки 268–268

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-315197"></a>

## PyGenUtil::FGeneratedWrappedDynamicMethodWithClosure::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 269 · prototype

```
FGeneratedWrappedDynamicMethodWithClosure & PyGenUtil::FGeneratedWrappedDynamicMethodWithClosure::operator =(FGeneratedWrappedDynamicMethodWithClosure &&)
```

Явное объявление · строки 269–269

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315198"></a>

## PyGenUtil::FGeneratedWrappedDynamicMethodWithClosure::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 270 · prototype

```
FGeneratedWrappedDynamicMethodWithClosure & PyGenUtil::FGeneratedWrappedDynamicMethodWithClosure::operator =(const FGeneratedWrappedDynamicMethodWithClosure &)
```

Явное объявление · строки 270–270

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-315199"></a>

## PyGenUtil::FGeneratedWrappedDynamicMethodWithClosure::Finalize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 273 · prototype

```
void PyGenUtil::FGeneratedWrappedDynamicMethodWithClosure::Finalize()
```

[Разбор связанной реализации](symbols-0316.md#sym-315004)

Комментарий исходника

```
Called to ready the generated method for Python
```

<a id="sym-315200"></a>

## PyGenUtil::FGeneratedWrappedDynamicMethodsMixinBase::FGeneratedWrappedDynamicMethodsMixinBase

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 282 · prototype

```
PyGenUtil::FGeneratedWrappedDynamicMethodsMixinBase::FGeneratedWrappedDynamicMethodsMixinBase()
```

Явное объявление · строки 282–282

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315201"></a>

## PyGenUtil::FGeneratedWrappedDynamicMethodsMixinBase::FGeneratedWrappedDynamicMethodsMixinBase

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 283 · prototype

```
PyGenUtil::FGeneratedWrappedDynamicMethodsMixinBase::FGeneratedWrappedDynamicMethodsMixinBase(FGeneratedWrappedDynamicMethodsMixinBase &&)
```

Явное объявление · строки 283–283

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315202"></a>

## PyGenUtil::FGeneratedWrappedDynamicMethodsMixinBase::FGeneratedWrappedDynamicMethodsMixinBase

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 284 · prototype

```
PyGenUtil::FGeneratedWrappedDynamicMethodsMixinBase::FGeneratedWrappedDynamicMethodsMixinBase(const FGeneratedWrappedDynamicMethodsMixinBase &)
```

Явное объявление · строки 284–284

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-315203"></a>

## PyGenUtil::FGeneratedWrappedDynamicMethodsMixinBase::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 285 · prototype

```
FGeneratedWrappedDynamicMethodsMixinBase & PyGenUtil::FGeneratedWrappedDynamicMethodsMixinBase::operator =(FGeneratedWrappedDynamicMethodsMixinBase &&)
```

Явное объявление · строки 285–285

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315204"></a>

## PyGenUtil::FGeneratedWrappedDynamicMethodsMixinBase::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 286 · prototype

```
FGeneratedWrappedDynamicMethodsMixinBase & PyGenUtil::FGeneratedWrappedDynamicMethodsMixinBase::operator =(const FGeneratedWrappedDynamicMethodsMixinBase &)
```

Явное объявление · строки 286–286

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-315205"></a>

## PyGenUtil::FGeneratedWrappedDynamicMethodsMixinBase::AddDynamicMethodImpl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 289 · prototype

```
void PyGenUtil::FGeneratedWrappedDynamicMethodsMixinBase::AddDynamicMethodImpl(FGeneratedWrappedDynamicMethod && InDynamicMethod,PyTypeObject * InPyType)
```

[Разбор связанной реализации](symbols-0316.md#sym-315005)

Комментарий исходника

```
Called to add a dynamic method to the Python type (this should only be called post-finalize)
```

<a id="sym-315206"></a>

## PyGenUtil::TGeneratedWrappedDynamicMethodsMixin::TGeneratedWrappedDynamicMethodsMixin

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 299 · prototype

```
PyGenUtil::TGeneratedWrappedDynamicMethodsMixin::TGeneratedWrappedDynamicMethodsMixin()
```

Явное объявление · строки 299–299

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315207"></a>

## PyGenUtil::TGeneratedWrappedDynamicMethodsMixin::TGeneratedWrappedDynamicMethodsMixin

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 300 · prototype

```
PyGenUtil::TGeneratedWrappedDynamicMethodsMixin::TGeneratedWrappedDynamicMethodsMixin(TGeneratedWrappedDynamicMethodsMixin &&)
```

Явное объявление · строки 300–300

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315208"></a>

## PyGenUtil::TGeneratedWrappedDynamicMethodsMixin::TGeneratedWrappedDynamicMethodsMixin

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 301 · prototype

```
PyGenUtil::TGeneratedWrappedDynamicMethodsMixin::TGeneratedWrappedDynamicMethodsMixin(const TGeneratedWrappedDynamicMethodsMixin &)
```

Явное объявление · строки 301–301

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-315209"></a>

## PyGenUtil::TGeneratedWrappedDynamicMethodsMixin::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 302 · prototype

```
TGeneratedWrappedDynamicMethodsMixin & PyGenUtil::TGeneratedWrappedDynamicMethodsMixin::operator =(TGeneratedWrappedDynamicMethodsMixin &&)
```

Явное объявление · строки 302–302

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315210"></a>

## PyGenUtil::TGeneratedWrappedDynamicMethodsMixin::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 303 · prototype

```
TGeneratedWrappedDynamicMethodsMixin & PyGenUtil::TGeneratedWrappedDynamicMethodsMixin::operator =(const TGeneratedWrappedDynamicMethodsMixin &)
```

Явное объявление · строки 303–303

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-315211"></a>

## PyGenUtil::TGeneratedWrappedDynamicMethodsMixin::AddDynamicMethod

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 306 · function

```
void PyGenUtil::TGeneratedWrappedDynamicMethodsMixin::AddDynamicMethod(FGeneratedWrappedDynamicMethod && InDynamicMethod)
```

AST · строки 306–309

```
308 Вызывает AddDynamicMethodImpl(MoveTemp(InDynamicMethod), &static_cast<MixedIntoType*>(this)->PyType)
```

<a id="sym-315212"></a>

## PyGenUtil::FGeneratedWrappedOperatorSignature::FGeneratedWrappedOperatorSignature

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 361 · function

```
PyGenUtil::FGeneratedWrappedOperatorSignature::FGeneratedWrappedOperatorSignature()
```

AST · строки 361–368

```
362 Инициализирует — : OpType(EGeneratedWrappedOperatorType::Num) , OpTypeStr(TEXT("")) , PyFuncName(TEXT("")) , ReturnType(EType::None) , OtherType(EType::None)
367 Пустое тело функции.
```

<a id="sym-315213"></a>

## PyGenUtil::FGeneratedWrappedOperatorSignature::FGeneratedWrappedOperatorSignature

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 370 · function

```
PyGenUtil::FGeneratedWrappedOperatorSignature::FGeneratedWrappedOperatorSignature(const EGeneratedWrappedOperatorType InOpType,const TCHAR * InOpTypeStr,const TCHAR * InPyFuncName,const EType InReturnType,const EType InOtherType)
```

AST · строки 370–377

```
371 Инициализирует — : OpType(InOpType) , OpTypeStr(InOpTypeStr) , PyFuncName(InPyFuncName) , ReturnType(InReturnType) , OtherType(InOtherType)
376 Пустое тело функции.
```

<a id="sym-315214"></a>

## PyGenUtil::FGeneratedWrappedOperatorSignature::OpTypeToSignature

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 382 · prototype

```
const FGeneratedWrappedOperatorSignature & PyGenUtil::FGeneratedWrappedOperatorSignature::OpTypeToSignature(const EGeneratedWrappedOperatorType InOpType)
```

[Разбор связанной реализации](symbols-0316.md#sym-315006)

Комментарий исходника

```
Given an operator type, return its signature
```

<a id="sym-315215"></a>

## PyGenUtil::FGeneratedWrappedOperatorSignature::StringToSignature

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 388 · prototype

```
bool PyGenUtil::FGeneratedWrappedOperatorSignature::StringToSignature(const TCHAR * InStr,FGeneratedWrappedOperatorSignature & OutSignature)
```

[Разбор связанной реализации](symbols-0316.md#sym-315007)

Комментарий исходника

```
Given a potential operator string, try and convert it to a known operator signature
@return true if the conversion was a success, false otherwise
```

<a id="sym-315216"></a>

## PyGenUtil::FGeneratedWrappedOperatorSignature::ValidateParam

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 393 · prototype

```
bool PyGenUtil::FGeneratedWrappedOperatorSignature::ValidateParam(const FGeneratedWrappedMethodParameter & InParam,const EType InType,const UScriptStruct * InStructType,FString * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0316.md#sym-315008)

Комментарий исходника

```
Validate that the given parameter is compatible with the expected type.
```

<a id="sym-315217"></a>

## PyGenUtil::FGeneratedWrappedOperatorSignature::GetInputParamCount

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 398 · prototype

```
int32 PyGenUtil::FGeneratedWrappedOperatorSignature::GetInputParamCount() const
```

[Разбор связанной реализации](symbols-0316.md#sym-315009)

Комментарий исходника

```
Get the number of input parameter that are expected by this operator.
```

<a id="sym-315218"></a>

## PyGenUtil::FGeneratedWrappedOperatorSignature::GetOutputParamCount

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 403 · prototype

```
int32 PyGenUtil::FGeneratedWrappedOperatorSignature::GetOutputParamCount() const
```

[Разбор связанной реализации](symbols-0316.md#sym-315010)

Комментарий исходника

```
Get the number of output parameter that are expected by this operator.
```

<a id="sym-315219"></a>

## PyGenUtil::FGeneratedWrappedOperatorFunction::FGeneratedWrappedOperatorFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 424 · prototype

```
PyGenUtil::FGeneratedWrappedOperatorFunction::FGeneratedWrappedOperatorFunction()
```

Явное объявление · строки 424–424

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315220"></a>

## PyGenUtil::FGeneratedWrappedOperatorFunction::FGeneratedWrappedOperatorFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 425 · prototype

```
PyGenUtil::FGeneratedWrappedOperatorFunction::FGeneratedWrappedOperatorFunction(FGeneratedWrappedOperatorFunction &&)
```

Явное объявление · строки 425–425

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315221"></a>

## PyGenUtil::FGeneratedWrappedOperatorFunction::FGeneratedWrappedOperatorFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 426 · prototype

```
PyGenUtil::FGeneratedWrappedOperatorFunction::FGeneratedWrappedOperatorFunction(const FGeneratedWrappedOperatorFunction &)
```

Явное объявление · строки 426–426

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315222"></a>

## PyGenUtil::FGeneratedWrappedOperatorFunction::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 427 · prototype

```
FGeneratedWrappedOperatorFunction & PyGenUtil::FGeneratedWrappedOperatorFunction::operator =(FGeneratedWrappedOperatorFunction &&)
```

Явное объявление · строки 427–427

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315223"></a>

## PyGenUtil::FGeneratedWrappedOperatorFunction::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 428 · prototype

```
FGeneratedWrappedOperatorFunction & PyGenUtil::FGeneratedWrappedOperatorFunction::operator =(const FGeneratedWrappedOperatorFunction &)
```

Явное объявление · строки 428–428

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315224"></a>

## PyGenUtil::FGeneratedWrappedOperatorFunction::SetFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 431 · prototype

```
bool PyGenUtil::FGeneratedWrappedOperatorFunction::SetFunction(const UFunction * InFunc,const FGeneratedWrappedOperatorSignature & InSignature,FString * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0316.md#sym-315011)

Комментарий исходника

```
Set the function, validating that it's compatible with the given signature
```

<a id="sym-315225"></a>

## PyGenUtil::FGeneratedWrappedOperatorFunction::SetFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 432 · prototype

```
bool PyGenUtil::FGeneratedWrappedOperatorFunction::SetFunction(const FGeneratedWrappedFunction & InFuncDef,const FGeneratedWrappedOperatorSignature & InSignature,FString * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0316.md#sym-315012)

<a id="sym-315226"></a>

## PyGenUtil::FGeneratedWrappedOperatorStack::FGeneratedWrappedOperatorStack

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 456 · prototype

```
PyGenUtil::FGeneratedWrappedOperatorStack::FGeneratedWrappedOperatorStack()
```

Явное объявление · строки 456–456

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315227"></a>

## PyGenUtil::FGeneratedWrappedOperatorStack::FGeneratedWrappedOperatorStack

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 457 · prototype

```
PyGenUtil::FGeneratedWrappedOperatorStack::FGeneratedWrappedOperatorStack(FGeneratedWrappedOperatorStack &&)
```

Явное объявление · строки 457–457

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315228"></a>

## PyGenUtil::FGeneratedWrappedOperatorStack::FGeneratedWrappedOperatorStack

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 458 · prototype

```
PyGenUtil::FGeneratedWrappedOperatorStack::FGeneratedWrappedOperatorStack(const FGeneratedWrappedOperatorStack &)
```

Явное объявление · строки 458–458

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315229"></a>

## PyGenUtil::FGeneratedWrappedOperatorStack::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 459 · prototype

```
FGeneratedWrappedOperatorStack & PyGenUtil::FGeneratedWrappedOperatorStack::operator =(FGeneratedWrappedOperatorStack &&)
```

Явное объявление · строки 459–459

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315230"></a>

## PyGenUtil::FGeneratedWrappedOperatorStack::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 460 · prototype

```
FGeneratedWrappedOperatorStack & PyGenUtil::FGeneratedWrappedOperatorStack::operator =(const FGeneratedWrappedOperatorStack &)
```

Явное объявление · строки 460–460

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315231"></a>

## PyGenUtil::FGeneratedWrappedProperty::FGeneratedWrappedProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 476 · function

```
PyGenUtil::FGeneratedWrappedProperty::FGeneratedWrappedProperty()
```

AST · строки 476–479

```
477 Инициализирует — : Prop(nullptr)
478 Пустое тело функции.
```

<a id="sym-315232"></a>

## PyGenUtil::FGeneratedWrappedProperty::FGeneratedWrappedProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 481 · prototype

```
PyGenUtil::FGeneratedWrappedProperty::FGeneratedWrappedProperty(FGeneratedWrappedProperty &&)
```

Явное объявление · строки 481–481

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315233"></a>

## PyGenUtil::FGeneratedWrappedProperty::FGeneratedWrappedProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 482 · prototype

```
PyGenUtil::FGeneratedWrappedProperty::FGeneratedWrappedProperty(const FGeneratedWrappedProperty &)
```

Явное объявление · строки 482–482

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315234"></a>

## PyGenUtil::FGeneratedWrappedProperty::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 483 · prototype

```
FGeneratedWrappedProperty & PyGenUtil::FGeneratedWrappedProperty::operator =(FGeneratedWrappedProperty &&)
```

Явное объявление · строки 483–483

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315235"></a>

## PyGenUtil::FGeneratedWrappedProperty::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 484 · prototype

```
FGeneratedWrappedProperty & PyGenUtil::FGeneratedWrappedProperty::operator =(const FGeneratedWrappedProperty &)
```

Явное объявление · строки 484–484

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315236"></a>

## PyGenUtil::FGeneratedWrappedProperty::SetProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 487 · prototype

```
void PyGenUtil::FGeneratedWrappedProperty::SetProperty(const FProperty * InProp,const uint32 InSetPropFlags=SPF_All)
```

[Разбор связанной реализации](symbols-0316.md#sym-315013)

Комментарий исходника

```
Set the property, optionally also calculating some data about it
```

<a id="sym-315237"></a>

## PyGenUtil::FGeneratedWrappedGetSet::FGeneratedWrappedGetSet

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 499 · function

```
PyGenUtil::FGeneratedWrappedGetSet::FGeneratedWrappedGetSet()
```

AST · строки 499–503

```
500 Инициализирует — : GetCallback(nullptr) , SetCallback(nullptr)
502 Пустое тело функции.
```

<a id="sym-315238"></a>

## PyGenUtil::FGeneratedWrappedGetSet::FGeneratedWrappedGetSet

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 505 · prototype

```
PyGenUtil::FGeneratedWrappedGetSet::FGeneratedWrappedGetSet(FGeneratedWrappedGetSet &&)
```

Явное объявление · строки 505–505

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315239"></a>

## PyGenUtil::FGeneratedWrappedGetSet::FGeneratedWrappedGetSet

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 506 · prototype

```
PyGenUtil::FGeneratedWrappedGetSet::FGeneratedWrappedGetSet(const FGeneratedWrappedGetSet &)
```

Явное объявление · строки 506–506

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315240"></a>

## PyGenUtil::FGeneratedWrappedGetSet::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 507 · prototype

```
FGeneratedWrappedGetSet & PyGenUtil::FGeneratedWrappedGetSet::operator =(FGeneratedWrappedGetSet &&)
```

Явное объявление · строки 507–507

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315241"></a>

## PyGenUtil::FGeneratedWrappedGetSet::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 508 · prototype

```
FGeneratedWrappedGetSet & PyGenUtil::FGeneratedWrappedGetSet::operator =(const FGeneratedWrappedGetSet &)
```

Явное объявление · строки 508–508

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315242"></a>

## PyGenUtil::FGeneratedWrappedGetSet::ToPython

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 511 · prototype

```
void PyGenUtil::FGeneratedWrappedGetSet::ToPython(PyGetSetDef & OutPyGetSet) const
```

[Разбор связанной реализации](symbols-0316.md#sym-315014)

Комментарий исходника

```
Convert this wrapper type to its Python type
```

<a id="sym-315243"></a>

## PyGenUtil::FGeneratedWrappedGetSets::FGeneratedWrappedGetSets

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 538 · prototype

```
PyGenUtil::FGeneratedWrappedGetSets::FGeneratedWrappedGetSets()
```

Явное объявление · строки 538–538

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315244"></a>

## PyGenUtil::FGeneratedWrappedGetSets::FGeneratedWrappedGetSets

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 539 · prototype

```
PyGenUtil::FGeneratedWrappedGetSets::FGeneratedWrappedGetSets(FGeneratedWrappedGetSets &&)
```

Явное объявление · строки 539–539

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315245"></a>

## PyGenUtil::FGeneratedWrappedGetSets::FGeneratedWrappedGetSets

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 540 · prototype

```
PyGenUtil::FGeneratedWrappedGetSets::FGeneratedWrappedGetSets(const FGeneratedWrappedGetSets &)
```

Явное объявление · строки 540–540

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-315246"></a>

## PyGenUtil::FGeneratedWrappedGetSets::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 541 · prototype

```
FGeneratedWrappedGetSets & PyGenUtil::FGeneratedWrappedGetSets::operator =(FGeneratedWrappedGetSets &&)
```

Явное объявление · строки 541–541

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315247"></a>

## PyGenUtil::FGeneratedWrappedGetSets::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 542 · prototype

```
FGeneratedWrappedGetSets & PyGenUtil::FGeneratedWrappedGetSets::operator =(const FGeneratedWrappedGetSets &)
```

Явное объявление · строки 542–542

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-315248"></a>

## PyGenUtil::FGeneratedWrappedGetSets::Finalize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 545 · prototype

```
void PyGenUtil::FGeneratedWrappedGetSets::Finalize()
```

[Разбор связанной реализации](symbols-0316.md#sym-315015)

Комментарий исходника

```
Called to ready the generated get/sets with Python
```

<a id="sym-315249"></a>

## PyGenUtil::FGeneratedWrappedConstant::FGeneratedWrappedConstant

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 557 · prototype

```
PyGenUtil::FGeneratedWrappedConstant::FGeneratedWrappedConstant()
```

Явное объявление · строки 557–557

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315250"></a>

## PyGenUtil::FGeneratedWrappedConstant::FGeneratedWrappedConstant

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 558 · prototype

```
PyGenUtil::FGeneratedWrappedConstant::FGeneratedWrappedConstant(FGeneratedWrappedConstant &&)
```

Явное объявление · строки 558–558

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315251"></a>

## PyGenUtil::FGeneratedWrappedConstant::FGeneratedWrappedConstant

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 559 · prototype

```
PyGenUtil::FGeneratedWrappedConstant::FGeneratedWrappedConstant(const FGeneratedWrappedConstant &)
```

Явное объявление · строки 559–559

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315252"></a>

## PyGenUtil::FGeneratedWrappedConstant::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 560 · prototype

```
FGeneratedWrappedConstant & PyGenUtil::FGeneratedWrappedConstant::operator =(FGeneratedWrappedConstant &&)
```

Явное объявление · строки 560–560

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315253"></a>

## PyGenUtil::FGeneratedWrappedConstant::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 561 · prototype

```
FGeneratedWrappedConstant & PyGenUtil::FGeneratedWrappedConstant::operator =(const FGeneratedWrappedConstant &)
```

Явное объявление · строки 561–561

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315254"></a>

## PyGenUtil::FGeneratedWrappedConstant::ToPython

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 564 · prototype

```
void PyGenUtil::FGeneratedWrappedConstant::ToPython(FPyConstantDef & OutPyConstant) const
```

[Разбор связанной реализации](symbols-0316.md#sym-315016)

Комментарий исходника

```
Convert this wrapper type to its Python type
```

<a id="sym-315255"></a>

## PyGenUtil::FGeneratedWrappedConstants::FGeneratedWrappedConstants

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 579 · prototype

```
PyGenUtil::FGeneratedWrappedConstants::FGeneratedWrappedConstants()
```

Явное объявление · строки 579–579

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315256"></a>

## PyGenUtil::FGeneratedWrappedConstants::FGeneratedWrappedConstants

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 580 · prototype

```
PyGenUtil::FGeneratedWrappedConstants::FGeneratedWrappedConstants(FGeneratedWrappedConstants &&)
```

Явное объявление · строки 580–580

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315257"></a>

## PyGenUtil::FGeneratedWrappedConstants::FGeneratedWrappedConstants

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 581 · prototype

```
PyGenUtil::FGeneratedWrappedConstants::FGeneratedWrappedConstants(const FGeneratedWrappedConstants &)
```

Явное объявление · строки 581–581

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-315258"></a>

## PyGenUtil::FGeneratedWrappedConstants::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 582 · prototype

```
FGeneratedWrappedConstants & PyGenUtil::FGeneratedWrappedConstants::operator =(FGeneratedWrappedConstants &&)
```

Явное объявление · строки 582–582

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315259"></a>

## PyGenUtil::FGeneratedWrappedConstants::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 583 · prototype

```
FGeneratedWrappedConstants & PyGenUtil::FGeneratedWrappedConstants::operator =(const FGeneratedWrappedConstants &)
```

Явное объявление · строки 583–583

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-315260"></a>

## PyGenUtil::FGeneratedWrappedConstants::Finalize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 586 · prototype

```
void PyGenUtil::FGeneratedWrappedConstants::Finalize()
```

[Разбор связанной реализации](symbols-0316.md#sym-315018)

Комментарий исходника

```
Called to ready the generated constants with Python
```

<a id="sym-315261"></a>

## PyGenUtil::FGeneratedWrappedDynamicConstantWithClosure::FGeneratedWrappedDynamicConstantWithClosure

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 598 · prototype

```
PyGenUtil::FGeneratedWrappedDynamicConstantWithClosure::FGeneratedWrappedDynamicConstantWithClosure()
```

Явное объявление · строки 598–598

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315262"></a>

## PyGenUtil::FGeneratedWrappedDynamicConstantWithClosure::FGeneratedWrappedDynamicConstantWithClosure

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 599 · prototype

```
PyGenUtil::FGeneratedWrappedDynamicConstantWithClosure::FGeneratedWrappedDynamicConstantWithClosure(FGeneratedWrappedDynamicConstantWithClosure &&)
```

Явное объявление · строки 599–599

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315263"></a>

## PyGenUtil::FGeneratedWrappedDynamicConstantWithClosure::FGeneratedWrappedDynamicConstantWithClosure

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 600 · prototype

```
PyGenUtil::FGeneratedWrappedDynamicConstantWithClosure::FGeneratedWrappedDynamicConstantWithClosure(const FGeneratedWrappedDynamicConstantWithClosure &)
```

Явное объявление · строки 600–600

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-315264"></a>

## PyGenUtil::FGeneratedWrappedDynamicConstantWithClosure::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 601 · prototype

```
FGeneratedWrappedDynamicConstantWithClosure & PyGenUtil::FGeneratedWrappedDynamicConstantWithClosure::operator =(FGeneratedWrappedDynamicConstantWithClosure &&)
```

Явное объявление · строки 601–601

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315265"></a>

## PyGenUtil::FGeneratedWrappedDynamicConstantWithClosure::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 602 · prototype

```
FGeneratedWrappedDynamicConstantWithClosure & PyGenUtil::FGeneratedWrappedDynamicConstantWithClosure::operator =(const FGeneratedWrappedDynamicConstantWithClosure &)
```

Явное объявление · строки 602–602

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-315266"></a>

## PyGenUtil::FGeneratedWrappedDynamicConstantWithClosure::Finalize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 605 · prototype

```
void PyGenUtil::FGeneratedWrappedDynamicConstantWithClosure::Finalize()
```

[Разбор связанной реализации](symbols-0316.md#sym-315019)

Комментарий исходника

```
Called to ready the generated constant for Python
```

<a id="sym-315267"></a>

## PyGenUtil::FGeneratedWrappedDynamicConstantsMixinBase::FGeneratedWrappedDynamicConstantsMixinBase

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 614 · prototype

```
PyGenUtil::FGeneratedWrappedDynamicConstantsMixinBase::FGeneratedWrappedDynamicConstantsMixinBase()
```

Явное объявление · строки 614–614

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315268"></a>

## PyGenUtil::FGeneratedWrappedDynamicConstantsMixinBase::FGeneratedWrappedDynamicConstantsMixinBase

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 615 · prototype

```
PyGenUtil::FGeneratedWrappedDynamicConstantsMixinBase::FGeneratedWrappedDynamicConstantsMixinBase(FGeneratedWrappedDynamicConstantsMixinBase &&)
```

Явное объявление · строки 615–615

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315269"></a>

## PyGenUtil::FGeneratedWrappedDynamicConstantsMixinBase::FGeneratedWrappedDynamicConstantsMixinBase

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 616 · prototype

```
PyGenUtil::FGeneratedWrappedDynamicConstantsMixinBase::FGeneratedWrappedDynamicConstantsMixinBase(const FGeneratedWrappedDynamicConstantsMixinBase &)
```

Явное объявление · строки 616–616

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-315270"></a>

## PyGenUtil::FGeneratedWrappedDynamicConstantsMixinBase::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 617 · prototype

```
FGeneratedWrappedDynamicConstantsMixinBase & PyGenUtil::FGeneratedWrappedDynamicConstantsMixinBase::operator =(FGeneratedWrappedDynamicConstantsMixinBase &&)
```

Явное объявление · строки 617–617

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315271"></a>

## PyGenUtil::FGeneratedWrappedDynamicConstantsMixinBase::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 618 · prototype

```
FGeneratedWrappedDynamicConstantsMixinBase & PyGenUtil::FGeneratedWrappedDynamicConstantsMixinBase::operator =(const FGeneratedWrappedDynamicConstantsMixinBase &)
```

Явное объявление · строки 618–618

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-315272"></a>

## PyGenUtil::FGeneratedWrappedDynamicConstantsMixinBase::AddDynamicConstantImpl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 621 · prototype

```
void PyGenUtil::FGeneratedWrappedDynamicConstantsMixinBase::AddDynamicConstantImpl(FGeneratedWrappedConstant && InDynamicConstant,PyTypeObject * InPyType)
```

[Разбор связанной реализации](symbols-0316.md#sym-315020)

Комментарий исходника

```
Called to add a dynamic constant to the Python type (this should only be called post-finalize)
```

<a id="sym-315273"></a>

## PyGenUtil::TGeneratedWrappedDynamicConstantsMixin::TGeneratedWrappedDynamicConstantsMixin

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 631 · prototype

```
PyGenUtil::TGeneratedWrappedDynamicConstantsMixin::TGeneratedWrappedDynamicConstantsMixin()
```

Явное объявление · строки 631–631

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315274"></a>

## PyGenUtil::TGeneratedWrappedDynamicConstantsMixin::TGeneratedWrappedDynamicConstantsMixin

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 632 · prototype

```
PyGenUtil::TGeneratedWrappedDynamicConstantsMixin::TGeneratedWrappedDynamicConstantsMixin(TGeneratedWrappedDynamicConstantsMixin &&)
```

Явное объявление · строки 632–632

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315275"></a>

## PyGenUtil::TGeneratedWrappedDynamicConstantsMixin::TGeneratedWrappedDynamicConstantsMixin

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 633 · prototype

```
PyGenUtil::TGeneratedWrappedDynamicConstantsMixin::TGeneratedWrappedDynamicConstantsMixin(const TGeneratedWrappedDynamicConstantsMixin &)
```

Явное объявление · строки 633–633

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-315276"></a>

## PyGenUtil::TGeneratedWrappedDynamicConstantsMixin::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 634 · prototype

```
TGeneratedWrappedDynamicConstantsMixin & PyGenUtil::TGeneratedWrappedDynamicConstantsMixin::operator =(TGeneratedWrappedDynamicConstantsMixin &&)
```

Явное объявление · строки 634–634

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315277"></a>

## PyGenUtil::TGeneratedWrappedDynamicConstantsMixin::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 635 · prototype

```
TGeneratedWrappedDynamicConstantsMixin & PyGenUtil::TGeneratedWrappedDynamicConstantsMixin::operator =(const TGeneratedWrappedDynamicConstantsMixin &)
```

Явное объявление · строки 635–635

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-315278"></a>

## PyGenUtil::TGeneratedWrappedDynamicConstantsMixin::AddDynamicConstant

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 638 · function

```
void PyGenUtil::TGeneratedWrappedDynamicConstantsMixin::AddDynamicConstant(FGeneratedWrappedConstant && InDynamicConstant)
```

AST · строки 638–641

```
640 Вызывает AddDynamicConstantImpl(MoveTemp(InDynamicConstant), &static_cast<MixedIntoType*>(this)->PyType)
```

<a id="sym-315279"></a>

## PyGenUtil::FGeneratedWrappedPropertyDoc::FGeneratedWrappedPropertyDoc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 647 · prototype

```
PyGenUtil::FGeneratedWrappedPropertyDoc::FGeneratedWrappedPropertyDoc(const FProperty * InProp)
```

[Разбор связанной реализации](symbols-0316.md#sym-315021)

<a id="sym-315280"></a>

## PyGenUtil::FGeneratedWrappedPropertyDoc::FGeneratedWrappedPropertyDoc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 649 · prototype

```
PyGenUtil::FGeneratedWrappedPropertyDoc::FGeneratedWrappedPropertyDoc(FGeneratedWrappedPropertyDoc &&)
```

Явное объявление · строки 649–649

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315281"></a>

## PyGenUtil::FGeneratedWrappedPropertyDoc::FGeneratedWrappedPropertyDoc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 650 · prototype

```
PyGenUtil::FGeneratedWrappedPropertyDoc::FGeneratedWrappedPropertyDoc(const FGeneratedWrappedPropertyDoc &)
```

Явное объявление · строки 650–650

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315282"></a>

## PyGenUtil::FGeneratedWrappedPropertyDoc::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 651 · prototype

```
FGeneratedWrappedPropertyDoc & PyGenUtil::FGeneratedWrappedPropertyDoc::operator =(FGeneratedWrappedPropertyDoc &&)
```

Явное объявление · строки 651–651

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315283"></a>

## PyGenUtil::FGeneratedWrappedPropertyDoc::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 652 · prototype

```
FGeneratedWrappedPropertyDoc & PyGenUtil::FGeneratedWrappedPropertyDoc::operator =(const FGeneratedWrappedPropertyDoc &)
```

Явное объявление · строки 652–652

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315284"></a>

## PyGenUtil::FGeneratedWrappedPropertyDoc::SortPredicate

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 655 · prototype

```
bool PyGenUtil::FGeneratedWrappedPropertyDoc::SortPredicate(const FGeneratedWrappedPropertyDoc & InOne,const FGeneratedWrappedPropertyDoc & InTwo)
```

[Разбор связанной реализации](symbols-0316.md#sym-315022)

Комментарий исходника

```
Util function to sort an array of doc structs based on the Pythonized property name
```

<a id="sym-315285"></a>

## PyGenUtil::FGeneratedWrappedPropertyDoc::BuildDocString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 658 · prototype

```
FString PyGenUtil::FGeneratedWrappedPropertyDoc::BuildDocString(const TArray<FGeneratedWrappedPropertyDoc> & InDocs)
```

[Разбор связанной реализации](symbols-0316.md#sym-315023)

Комментарий исходника

```
Util function to convert an array of doc structs into a combined doc string (the array should have been sorted before calling this)
```

<a id="sym-315286"></a>

## PyGenUtil::FGeneratedWrappedPropertyDoc::AppendDocString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 661 · prototype

```
void PyGenUtil::FGeneratedWrappedPropertyDoc::AppendDocString(const TArray<FGeneratedWrappedPropertyDoc> & InDocs,FString & OutStr)
```

[Разбор связанной реализации](symbols-0316.md#sym-315024)

Комментарий исходника

```
Util function to convert an array of doc structs into a combined doc string (the array should have been sorted before calling this)
```

<a id="sym-315287"></a>

## PyGenUtil::FGeneratedWrappedFieldTracker::FGeneratedWrappedFieldTracker

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 676 · prototype

```
PyGenUtil::FGeneratedWrappedFieldTracker::FGeneratedWrappedFieldTracker()
```

Явное объявление · строки 676–676

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315288"></a>

## PyGenUtil::FGeneratedWrappedFieldTracker::FGeneratedWrappedFieldTracker

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 677 · prototype

```
PyGenUtil::FGeneratedWrappedFieldTracker::FGeneratedWrappedFieldTracker(FGeneratedWrappedFieldTracker &&)
```

Явное объявление · строки 677–677

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315289"></a>

## PyGenUtil::FGeneratedWrappedFieldTracker::FGeneratedWrappedFieldTracker

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 678 · prototype

```
PyGenUtil::FGeneratedWrappedFieldTracker::FGeneratedWrappedFieldTracker(const FGeneratedWrappedFieldTracker &)
```

Явное объявление · строки 678–678

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315290"></a>

## PyGenUtil::FGeneratedWrappedFieldTracker::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 679 · prototype

```
FGeneratedWrappedFieldTracker & PyGenUtil::FGeneratedWrappedFieldTracker::operator =(FGeneratedWrappedFieldTracker &&)
```

Явное объявление · строки 679–679

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315291"></a>

## PyGenUtil::FGeneratedWrappedFieldTracker::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 680 · prototype

```
FGeneratedWrappedFieldTracker & PyGenUtil::FGeneratedWrappedFieldTracker::operator =(const FGeneratedWrappedFieldTracker &)
```

Явное объявление · строки 680–680

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315292"></a>

## PyGenUtil::FGeneratedWrappedFieldTracker::RegisterPythonFieldName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 683 · prototype

```
void PyGenUtil::FGeneratedWrappedFieldTracker::RegisterPythonFieldName(const FString & InPythonFieldName,const FFieldVariant & InUnrealField)
```

[Разбор связанной реализации](symbols-0316.md#sym-315025)

Комментарий исходника

```
Register a Python field name, and detect if a name conflict has occurred
```

<a id="sym-315293"></a>

## PyGenUtil::FGeneratedWrappedType::FGeneratedWrappedType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 702 · function

```
PyGenUtil::FGeneratedWrappedType::FGeneratedWrappedType()
```

AST · строки 702–705

```
704 Записывает в PyType значение { PyVarObject_HEAD_INIT(nullptr, 0) }
```

<a id="sym-315294"></a>

## PyGenUtil::FGeneratedWrappedType::~FGeneratedWrappedType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 707 · prototype

```
PyGenUtil::FGeneratedWrappedType::~FGeneratedWrappedType()
```

Явное объявление · строки 707–707

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315295"></a>

## PyGenUtil::FGeneratedWrappedType::FGeneratedWrappedType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 709 · prototype

```
PyGenUtil::FGeneratedWrappedType::FGeneratedWrappedType(FGeneratedWrappedType &&)
```

Явное объявление · строки 709–709

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-315296"></a>

## PyGenUtil::FGeneratedWrappedType::FGeneratedWrappedType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 710 · prototype

```
PyGenUtil::FGeneratedWrappedType::FGeneratedWrappedType(const FGeneratedWrappedType &)
```

Явное объявление · строки 710–710

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-315297"></a>

## PyGenUtil::FGeneratedWrappedType::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 711 · prototype

```
FGeneratedWrappedType & PyGenUtil::FGeneratedWrappedType::operator =(FGeneratedWrappedType &&)
```

Явное объявление · строки 711–711

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-315298"></a>

## PyGenUtil::FGeneratedWrappedType::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 712 · prototype

```
FGeneratedWrappedType & PyGenUtil::FGeneratedWrappedType::operator =(const FGeneratedWrappedType &)
```

Явное объявление · строки 712–712

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-315299"></a>

## PyGenUtil::FGeneratedWrappedType::Finalize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 715 · prototype

```
bool PyGenUtil::FGeneratedWrappedType::Finalize()
```

[Разбор связанной реализации](symbols-0316.md#sym-315027)

Комментарий исходника

```
Called to ready the generated type with Python
```

<a id="sym-315300"></a>

## PyGenUtil::FGeneratedWrappedType::Reset

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 718 · prototype

```
void PyGenUtil::FGeneratedWrappedType::Reset()
```

[Разбор связанной реализации](symbols-0316.md#sym-315028)

Комментарий исходника

```
Called to reset this type back to its clean state
```

<a id="sym-315301"></a>

## PyGenUtil::FGeneratedWrappedType::Finalize_PreReady

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 721 · prototype

```
void PyGenUtil::FGeneratedWrappedType::Finalize_PreReady()
```

[Разбор связанной реализации](symbols-0316.md#sym-315029)

Комментарий исходника

```
Internal version of Finalize, called before readying the type with Python
```

<a id="sym-315302"></a>

## PyGenUtil::FGeneratedWrappedType::Finalize_PostReady

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 724 · prototype

```
void PyGenUtil::FGeneratedWrappedType::Finalize_PostReady()
```

[Разбор связанной реализации](symbols-0316.md#sym-315030)

Комментарий исходника

```
Internal version of Finalize, called after readying the type with Python
```

<a id="sym-315303"></a>

## PyGenUtil::FGeneratedWrappedType::Reset_CleansePyType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 727 · prototype

```
void PyGenUtil::FGeneratedWrappedType::Reset_CleansePyType()
```

[Разбор связанной реализации](symbols-0316.md#sym-315031)

Комментарий исходника

```
Internal version of Reset, called to remove data added to the Python type
```

<a id="sym-315304"></a>

## PyGenUtil::FGeneratedWrappedType::Reset_CleanseSelf

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 730 · prototype

```
void PyGenUtil::FGeneratedWrappedType::Reset_CleanseSelf()
```

[Разбор связанной реализации](symbols-0316.md#sym-315032)

Комментарий исходника

```
Internal version of Reset, called to reset the data on this type
```

<a id="sym-315305"></a>

## PyGenUtil::FGeneratedWrappedType::FDebuggableMutex::GetThreadLocal

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 755 · function

```
int32 & PyGenUtil::FGeneratedWrappedType::FDebuggableMutex::GetThreadLocal()
```

Границы Ctags · строки 755–759

```
757 Объявляет — static thread_local int32 StackLockCount = 0;
758 Возвращает StackLockCount
```

<a id="sym-315306"></a>

## PyGenUtil::FGeneratedWrappedType::FDebuggableMutex::Lock

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 764 · function

```
void PyGenUtil::FGeneratedWrappedType::FDebuggableMutex::Lock()
```

AST · строки 764–771

```
766 Вызывает check(GetThreadLocal() == 0)
767 Вызывает Mutex.Lock()
768 Операция — GetThreadLocal()++
769 Вызывает check(OwnerThreadId == 0)
770 Записывает в OwnerThreadId значение FPlatformTLS::GetCurrentThreadId()
```

<a id="sym-315307"></a>

## PyGenUtil::FGeneratedWrappedType::FDebuggableMutex::Unlock

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 773 · function

```
void PyGenUtil::FGeneratedWrappedType::FDebuggableMutex::Unlock()
```

AST · строки 773–779

```
775 Записывает в OwnerThreadId значение 0
776 Вызывает check(GetThreadLocal() == 1)
777 Операция — GetThreadLocal()--
778 Вызывает Mutex.Unlock()
```

<a id="sym-315308"></a>

## PyGenUtil::FGeneratedWrappedStructType::FGeneratedWrappedStructType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 789 · prototype

```
PyGenUtil::FGeneratedWrappedStructType::FGeneratedWrappedStructType()
```

Явное объявление · строки 789–789

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315309"></a>

## PyGenUtil::FGeneratedWrappedStructType::FGeneratedWrappedStructType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 790 · prototype

```
PyGenUtil::FGeneratedWrappedStructType::FGeneratedWrappedStructType(FGeneratedWrappedStructType &&)
```

Явное объявление · строки 790–790

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-315310"></a>

## PyGenUtil::FGeneratedWrappedStructType::FGeneratedWrappedStructType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 791 · prototype

```
PyGenUtil::FGeneratedWrappedStructType::FGeneratedWrappedStructType(const FGeneratedWrappedStructType &)
```

Явное объявление · строки 791–791

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-315311"></a>

## PyGenUtil::FGeneratedWrappedStructType::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 792 · prototype

```
FGeneratedWrappedStructType & PyGenUtil::FGeneratedWrappedStructType::operator =(FGeneratedWrappedStructType &&)
```

Явное объявление · строки 792–792

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-315312"></a>

## PyGenUtil::FGeneratedWrappedStructType::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 793 · prototype

```
FGeneratedWrappedStructType & PyGenUtil::FGeneratedWrappedStructType::operator =(const FGeneratedWrappedStructType &)
```

Явное объявление · строки 793–793

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-315313"></a>

## PyGenUtil::FGeneratedWrappedStructType::Finalize_PreReady

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 796 · prototype

```
void PyGenUtil::FGeneratedWrappedStructType::Finalize_PreReady()
```

[Разбор связанной реализации](symbols-0316.md#sym-315033)

Комментарий исходника

```
Internal version of Finalize, called before readying the type with Python
```

<a id="sym-315314"></a>

## PyGenUtil::FGeneratedWrappedClassType::FGeneratedWrappedClassType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 811 · prototype

```
PyGenUtil::FGeneratedWrappedClassType::FGeneratedWrappedClassType()
```

Явное объявление · строки 811–811

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315315"></a>

## PyGenUtil::FGeneratedWrappedClassType::FGeneratedWrappedClassType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 812 · prototype

```
PyGenUtil::FGeneratedWrappedClassType::FGeneratedWrappedClassType(FGeneratedWrappedClassType &&)
```

Явное объявление · строки 812–812

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-315316"></a>

## PyGenUtil::FGeneratedWrappedClassType::FGeneratedWrappedClassType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 813 · prototype

```
PyGenUtil::FGeneratedWrappedClassType::FGeneratedWrappedClassType(const FGeneratedWrappedClassType &)
```

Явное объявление · строки 813–813

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-315317"></a>

## PyGenUtil::FGeneratedWrappedClassType::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 814 · prototype

```
FGeneratedWrappedClassType & PyGenUtil::FGeneratedWrappedClassType::operator =(FGeneratedWrappedClassType &&)
```

Явное объявление · строки 814–814

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-315318"></a>

## PyGenUtil::FGeneratedWrappedClassType::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 815 · prototype

```
FGeneratedWrappedClassType & PyGenUtil::FGeneratedWrappedClassType::operator =(const FGeneratedWrappedClassType &)
```

Явное объявление · строки 815–815

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-315319"></a>

## PyGenUtil::FGeneratedWrappedClassType::Finalize_PreReady

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 818 · prototype

```
void PyGenUtil::FGeneratedWrappedClassType::Finalize_PreReady()
```

[Разбор связанной реализации](symbols-0316.md#sym-315034)

Комментарий исходника

```
Internal version of Finalize, called before readying the type with Python
```

<a id="sym-315320"></a>

## PyGenUtil::FGeneratedWrappedClassType::Finalize_PostReady

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 821 · prototype

```
void PyGenUtil::FGeneratedWrappedClassType::Finalize_PostReady()
```

[Разбор связанной реализации](symbols-0316.md#sym-315035)

Комментарий исходника

```
Internal version of Finalize, called after readying the type with Python
```

<a id="sym-315321"></a>

## PyGenUtil::FGeneratedWrappedEnumEntry::FGeneratedWrappedEnumEntry

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 842 · prototype

```
PyGenUtil::FGeneratedWrappedEnumEntry::FGeneratedWrappedEnumEntry()
```

Явное объявление · строки 842–842

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315322"></a>

## PyGenUtil::FGeneratedWrappedEnumEntry::FGeneratedWrappedEnumEntry

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 843 · prototype

```
PyGenUtil::FGeneratedWrappedEnumEntry::FGeneratedWrappedEnumEntry(FGeneratedWrappedEnumEntry &&)
```

Явное объявление · строки 843–843

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-315323"></a>

## PyGenUtil::FGeneratedWrappedEnumEntry::FGeneratedWrappedEnumEntry

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 844 · prototype

```
PyGenUtil::FGeneratedWrappedEnumEntry::FGeneratedWrappedEnumEntry(const FGeneratedWrappedEnumEntry &)
```

Явное объявление · строки 844–844

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315324"></a>

## PyGenUtil::FGeneratedWrappedEnumEntry::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 845 · prototype

```
FGeneratedWrappedEnumEntry & PyGenUtil::FGeneratedWrappedEnumEntry::operator =(FGeneratedWrappedEnumEntry &&)
```

Явное объявление · строки 845–845

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-315325"></a>

## PyGenUtil::FGeneratedWrappedEnumEntry::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 846 · prototype

```
FGeneratedWrappedEnumEntry & PyGenUtil::FGeneratedWrappedEnumEntry::operator =(const FGeneratedWrappedEnumEntry &)
```

Явное объявление · строки 846–846

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315326"></a>

## PyGenUtil::FGeneratedWrappedEnumType::FGeneratedWrappedEnumType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 864 · prototype

```
PyGenUtil::FGeneratedWrappedEnumType::FGeneratedWrappedEnumType()
```

Явное объявление · строки 864–864

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315327"></a>

## PyGenUtil::FGeneratedWrappedEnumType::FGeneratedWrappedEnumType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 865 · prototype

```
PyGenUtil::FGeneratedWrappedEnumType::FGeneratedWrappedEnumType(FGeneratedWrappedEnumType &&)
```

Явное объявление · строки 865–865

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-315328"></a>

## PyGenUtil::FGeneratedWrappedEnumType::FGeneratedWrappedEnumType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 866 · prototype

```
PyGenUtil::FGeneratedWrappedEnumType::FGeneratedWrappedEnumType(const FGeneratedWrappedEnumType &)
```

Явное объявление · строки 866–866

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-315329"></a>

## PyGenUtil::FGeneratedWrappedEnumType::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 867 · prototype

```
FGeneratedWrappedEnumType & PyGenUtil::FGeneratedWrappedEnumType::operator =(FGeneratedWrappedEnumType &&)
```

Явное объявление · строки 867–867

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-315330"></a>

## PyGenUtil::FGeneratedWrappedEnumType::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 868 · prototype

```
FGeneratedWrappedEnumType & PyGenUtil::FGeneratedWrappedEnumType::operator =(const FGeneratedWrappedEnumType &)
```

Явное объявление · строки 868–868

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-315331"></a>

## PyGenUtil::FGeneratedWrappedEnumType::Finalize_PostReady

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 871 · prototype

```
void PyGenUtil::FGeneratedWrappedEnumType::Finalize_PostReady()
```

[Разбор связанной реализации](symbols-0316.md#sym-315036)

Комментарий исходника

```
Internal version of Finalize, called after readying the type with Python
```

<a id="sym-315332"></a>

## PyGenUtil::FGeneratedWrappedEnumType::Reset_CleansePyType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 874 · prototype

```
void PyGenUtil::FGeneratedWrappedEnumType::Reset_CleansePyType()
```

[Разбор связанной реализации](symbols-0316.md#sym-315037)

Комментарий исходника

```
Internal version of Reset, called to remove data added to the Python type
```

<a id="sym-315333"></a>

## PyGenUtil::FGeneratedWrappedEnumType::Reset_CleanseSelf

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 877 · prototype

```
void PyGenUtil::FGeneratedWrappedEnumType::Reset_CleanseSelf()
```

[Разбор связанной реализации](symbols-0316.md#sym-315038)

Комментарий исходника

```
Internal version of Reset, called to reset the data on this type
```

<a id="sym-315334"></a>

## PyGenUtil::FGeneratedWrappedEnumType::ExtractEnumEntries

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 880 · prototype

```
void PyGenUtil::FGeneratedWrappedEnumType::ExtractEnumEntries(const UEnum * InEnum)
```

[Разбор связанной реализации](symbols-0316.md#sym-315039)

Комментарий исходника

```
Called to extract the enum entries array from the given enum
```

<a id="sym-315335"></a>

## PyGenUtil::FPropertyDef::FPropertyDef

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 889 · prototype

```
PyGenUtil::FPropertyDef::FPropertyDef()
```

Явное объявление · строки 889–889

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315336"></a>

## PyGenUtil::FPropertyDef::FPropertyDef

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 890 · prototype

```
PyGenUtil::FPropertyDef::FPropertyDef(FPropertyDef &&)
```

Явное объявление · строки 890–890

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315337"></a>

## PyGenUtil::FPropertyDef::FPropertyDef

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 891 · prototype

```
PyGenUtil::FPropertyDef::FPropertyDef(const FPropertyDef &)
```

Явное объявление · строки 891–891

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-315338"></a>

## PyGenUtil::FPropertyDef::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 892 · prototype

```
FPropertyDef & PyGenUtil::FPropertyDef::operator =(FPropertyDef &&)
```

Явное объявление · строки 892–892

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315339"></a>

## PyGenUtil::FPropertyDef::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 893 · prototype

```
FPropertyDef & PyGenUtil::FPropertyDef::operator =(const FPropertyDef &)
```

Явное объявление · строки 893–893

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-315340"></a>

## PyGenUtil::FFunctionDef::FFunctionDef

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 905 · prototype

```
PyGenUtil::FFunctionDef::FFunctionDef()
```

Явное объявление · строки 905–905

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315341"></a>

## PyGenUtil::FFunctionDef::FFunctionDef

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 906 · prototype

```
PyGenUtil::FFunctionDef::FFunctionDef(FFunctionDef &&)
```

Явное объявление · строки 906–906

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315342"></a>

## PyGenUtil::FFunctionDef::FFunctionDef

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 907 · prototype

```
PyGenUtil::FFunctionDef::FFunctionDef(const FFunctionDef &)
```

Явное объявление · строки 907–907

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-315343"></a>

## PyGenUtil::FFunctionDef::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 908 · prototype

```
FFunctionDef & PyGenUtil::FFunctionDef::operator =(FFunctionDef &&)
```

Явное объявление · строки 908–908

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315344"></a>

## PyGenUtil::FFunctionDef::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 909 · prototype

```
FFunctionDef & PyGenUtil::FFunctionDef::operator =(const FFunctionDef &)
```

Явное объявление · строки 909–909

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-315345"></a>

## PyGenUtil::FPythonizeTooltipContext::FPythonizeTooltipContext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 959 · function

```
PyGenUtil::FPythonizeTooltipContext::FPythonizeTooltipContext()
```

AST · строки 959–964

```
960 Инициализирует — : Prop(nullptr) , Func(nullptr) , ReadOnlyFlags(PropertyAccessUtil::RuntimeReadOnlyFlags)
963 Пустое тело функции.
```

<a id="sym-315346"></a>

## PyGenUtil::FPythonizeTooltipContext::FPythonizeTooltipContext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 966 · prototype

```
PyGenUtil::FPythonizeTooltipContext::FPythonizeTooltipContext(const FProperty * InProp,const uint64 InReadOnlyFlags=PropertyAccessUtil::RuntimeReadOnlyFlags)
```

[Разбор связанной реализации](symbols-0316.md#sym-315040)

<a id="sym-315347"></a>

## PyGenUtil::FPythonizeTooltipContext::FPythonizeTooltipContext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 968 · prototype

```
PyGenUtil::FPythonizeTooltipContext::FPythonizeTooltipContext(const UFunction * InFunc,const TSet<FName> & InParamsToIgnore=TSet<FName> ())
```

[Разбор связанной реализации](symbols-0316.md#sym-315041)

<a id="sym-315348"></a>

## PyGenUtil::FParsedTooltip::FTokenString::FTokenString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 991 · prototype

```
PyGenUtil::FParsedTooltip::FTokenString::FTokenString()
```

Явное объявление · строки 991–991

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315349"></a>

## PyGenUtil::FParsedTooltip::FTokenString::FTokenString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 992 · prototype

```
PyGenUtil::FParsedTooltip::FTokenString::FTokenString(FTokenString &&)
```

Явное объявление · строки 992–992

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315350"></a>

## PyGenUtil::FParsedTooltip::FTokenString::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 993 · prototype

```
FTokenString & PyGenUtil::FParsedTooltip::FTokenString::operator =(FTokenString &&)
```

Явное объявление · строки 993–993

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315351"></a>

## PyGenUtil::FParsedTooltip::FTokenString::operator ==

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 995 · function

```
bool PyGenUtil::FParsedTooltip::FTokenString::operator ==(const FTokenString & InOther) const
```

AST · строки 995–998

```
997 Возвращает GetValue() == InOther.GetValue()
```

<a id="sym-315352"></a>

## PyGenUtil::FParsedTooltip::FTokenString::operator !=

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1000 · function

```
bool PyGenUtil::FParsedTooltip::FTokenString::operator !=(const FTokenString & InOther) const
```

AST · строки 1000–1003

```
1002 Возвращает GetValue() != InOther.GetValue()
```

<a id="sym-315353"></a>

## PyGenUtil::FParsedTooltip::FTokenString::GetValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1005 · function

```
FStringView PyGenUtil::FParsedTooltip::FTokenString::GetValue() const
```

AST · строки 1005–1010

```
1007 Возвращает SimpleValue.Len() > 0 ? SimpleValue : FStringView(ComplexValue)
```

<a id="sym-315354"></a>

## PyGenUtil::FParsedTooltip::FTokenString::SetValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1012 · function

```
void PyGenUtil::FParsedTooltip::FTokenString::SetValue(FStringView InValue)
```

AST · строки 1012–1016

```
1014 Записывает в SimpleValue значение InValue
1015 Вызывает ComplexValue.Reset()
```

<a id="sym-315355"></a>

## PyGenUtil::FParsedTooltip::FTokenString::SetValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1018 · function

```
void PyGenUtil::FParsedTooltip::FTokenString::SetValue(FString && InValue)
```

AST · строки 1018–1022

```
1020 Вызывает SimpleValue.Reset()
1021 Записывает в ComplexValue значение MoveTemp(InValue)
```

<a id="sym-315356"></a>

## PyGenUtil::FParsedTooltip::FMiscToken::FMiscToken

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1030 · prototype

```
PyGenUtil::FParsedTooltip::FMiscToken::FMiscToken()
```

Явное объявление · строки 1030–1030

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315357"></a>

## PyGenUtil::FParsedTooltip::FMiscToken::FMiscToken

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1031 · prototype

```
PyGenUtil::FParsedTooltip::FMiscToken::FMiscToken(FMiscToken &&)
```

Явное объявление · строки 1031–1031

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315358"></a>

## PyGenUtil::FParsedTooltip::FMiscToken::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1032 · prototype

```
FMiscToken & PyGenUtil::FParsedTooltip::FMiscToken::operator =(FMiscToken &&)
```

Явное объявление · строки 1032–1032

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315359"></a>

## PyGenUtil::FParsedTooltip::FParamToken::FParamToken

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1040 · prototype

```
PyGenUtil::FParsedTooltip::FParamToken::FParamToken()
```

Явное объявление · строки 1040–1040

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315360"></a>

## PyGenUtil::FParsedTooltip::FParamToken::FParamToken

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1041 · prototype

```
PyGenUtil::FParsedTooltip::FParamToken::FParamToken(FParamToken &&)
```

Явное объявление · строки 1041–1041

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315361"></a>

## PyGenUtil::FParsedTooltip::FParamToken::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1042 · prototype

```
FParamToken & PyGenUtil::FParsedTooltip::FParamToken::operator =(FParamToken &&)
```

Явное объявление · строки 1042–1042

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-315362"></a>

## PyGenUtil::TCHARToUTF8Buffer

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1061 · prototype

```
FUTF8Buffer PyGenUtil::TCHARToUTF8Buffer(const TCHAR * InStr)
```

[Разбор связанной реализации](symbols-0316.md#sym-315042)

Комментарий исходника

```
Convert a TCHAR to a UTF-8 buffer
```

<a id="sym-315363"></a>

## PyGenUtil::GetPostInitFunc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1064 · prototype

```
PyObject * PyGenUtil::GetPostInitFunc(PyTypeObject * InPyType)
```

[Разбор связанной реализации](symbols-0316.md#sym-315044)

Комментарий исходника

```
Get the PostInit function from this Python type
```

<a id="sym-315364"></a>

## PyGenUtil::AddStructInitParam

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1067 · prototype

```
void PyGenUtil::AddStructInitParam(const FProperty * InUnrealProp,const TCHAR * InPythonAttrName,TArray<FGeneratedWrappedMethodParameter> & OutInitParams)
```

[Разбор связанной реализации](symbols-0316.md#sym-315045)

Комментарий исходника

```
Add a struct init parameter to the given array of method parameters
```

<a id="sym-315365"></a>

## PyGenUtil::ExtractFunctionParams

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1070 · prototype

```
void PyGenUtil::ExtractFunctionParams(const UFunction * InFunc,TArray<FGeneratedWrappedMethodParameter> & OutInputParams,TArray<FGeneratedWrappedMethodParameter> & OutOutputParams)
```

[Разбор связанной реализации](symbols-0316.md#sym-315046)

Комментарий исходника

```
Given a function, extract all of its parameter information (input and output)
```

<a id="sym-315366"></a>

## PyGenUtil::ApplyParamDefaults

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1073 · prototype

```
void PyGenUtil::ApplyParamDefaults(void * InBaseParamsAddr,const TArray<FGeneratedWrappedMethodParameter> & InParamDef)
```

[Разбор связанной реализации](symbols-0316.md#sym-315048)

Комментарий исходника

```
Apply default values to function arguments
```

<a id="sym-315367"></a>

## PyGenUtil::ParseMethodParameters

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1076 · prototype

```
bool PyGenUtil::ParseMethodParameters(PyObject * InArgs,PyObject * InKwds,const TArray<FGeneratedWrappedMethodParameter> & InParamDef,const char * InPyMethodName,TArray<PyObject * > & OutPyParams)
```

[Разбор связанной реализации](symbols-0316.md#sym-315049)

Комментарий исходника

```
Parse an array Python objects from the args and keywords based on the generated method parameter data
```

<a id="sym-315368"></a>

## PyGenUtil::PackReturnValues

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1079 · prototype

```
PyObject * PyGenUtil::PackReturnValues(const void * InBaseParamsAddr,const TArray<FGeneratedWrappedMethodParameter> & InOutputParams,const TCHAR * InErrorCtxt,const TCHAR * InCallingCtxt)
```

[Разбор связанной реализации](symbols-0316.md#sym-315051)

Комментарий исходника

```
Given a set of return values and the struct data associated with them, pack them appropriately for returning to Python
```

<a id="sym-315369"></a>

## PyGenUtil::UnpackReturnValues

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1082 · prototype

```
bool PyGenUtil::UnpackReturnValues(PyObject * InRetVals,const FOutParmRec * InOutputParms,const TCHAR * InErrorCtxt,const TCHAR * InCallingCtxt)
```

[Разбор связанной реализации](symbols-0316.md#sym-315052)

Комментарий исходника

```
Given a Python return value, unpack the values into the struct data associated with them
```

<a id="sym-315370"></a>

## PyGenUtil::InvokePythonCallableFromUnrealFunctionThunk

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1085 · prototype

```
bool PyGenUtil::InvokePythonCallableFromUnrealFunctionThunk(FPyObjectPtr InSelf,PyObject * InCallable,const UFunction * InFunc,UObject * Context,FFrame & Stack,RESULT_DECL)
```

[Разбор связанной реализации](symbols-0316.md#sym-315053)

Комментарий исходника

```
Invoke a Python callable from an Unreal function thunk (ie, DEFINE_FUNCTION), ensuring that the calling convention is correct for both native and script function callers
```

<a id="sym-315371"></a>

## PyGenUtil::GetPropertyValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1088 · prototype

```
PyObject * PyGenUtil::GetPropertyValue(const UStruct * InStruct,const void * InStructData,const FGeneratedWrappedProperty & InPropDef,const char * InAttributeName,PyObject * InOwnerPyObject,const TCHAR * InErrorCtxt)
```

[Разбор связанной реализации](symbols-0316.md#sym-315054)

Комментарий исходника

```
Get the current value of the given property from the given struct
```

<a id="sym-315372"></a>

## PyGenUtil::SetPropertyValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1091 · prototype

```
int PyGenUtil::SetPropertyValue(const UStruct * InStruct,void * InStructData,PyObject * InValue,const FGeneratedWrappedProperty & InPropDef,const char * InAttributeName,const FPropertyAccessChangeNotify * InChangeNotify,const uint64 InReadOnlyFlags,const bool InOwnerIsTemplate,const TCHAR * InErrorCtxt,const TConstArrayView<void * > & InArchetypeInstContainers)
```

[Разбор связанной реализации](symbols-0316.md#sym-315055)

Комментарий исходника

```
Set the current value of the given property from the given struct
```

<a id="sym-315373"></a>

## PyGenUtil::BuildFunctionDocString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1094 · prototype

```
FString PyGenUtil::BuildFunctionDocString(const UFunction * InFunc,const FString & InFuncPythonName,const TArray<FGeneratedWrappedMethodParameter> & InInputParams,const TArray<FGeneratedWrappedMethodParameter> & InOutputParams,const bool * InStaticOverride=nullptr)
```

[Разбор связанной реализации](symbols-0316.md#sym-315056)

Комментарий исходника

```
Build a Python doc string for the given function and arguments list
```

<a id="sym-315374"></a>

## PyGenUtil::IsBlueprintGeneratedClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1097 · prototype

```
bool PyGenUtil::IsBlueprintGeneratedClass(const UClass * InClass)
```

[Разбор связанной реализации](symbols-0316.md#sym-315064)

Комментарий исходника

```
Is the given class generated by Blueprints?
```

<a id="sym-315375"></a>

## PyGenUtil::IsBlueprintGeneratedStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1100 · prototype

```
bool PyGenUtil::IsBlueprintGeneratedStruct(const UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-0316.md#sym-315065)

Комментарий исходника

```
Is the given struct generated by Blueprints?
```

<a id="sym-315376"></a>

## PyGenUtil::IsBlueprintGeneratedEnum

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1103 · prototype

```
bool PyGenUtil::IsBlueprintGeneratedEnum(const UEnum * InEnum)
```

[Разбор связанной реализации](symbols-0316.md#sym-315066)

Комментарий исходника

```
Is the given enum generated by Blueprints?
```

<a id="sym-315377"></a>

## PyGenUtil::IsDeprecatedClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1106 · prototype

```
bool PyGenUtil::IsDeprecatedClass(const UClass * InClass,FString * OutDeprecationMessage=nullptr)
```

[Разбор связанной реализации](symbols-0316.md#sym-315067)

Комментарий исходника

```
Is the given class marked as deprecated?
```

<a id="sym-315378"></a>

## PyGenUtil::IsDeprecatedProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1109 · prototype

```
bool PyGenUtil::IsDeprecatedProperty(const FProperty * InProp,FString * OutDeprecationMessage=nullptr)
```

[Разбор связанной реализации](symbols-0316.md#sym-315068)

Комментарий исходника

```
Is the given property marked as deprecated?
```

<a id="sym-315379"></a>

## PyGenUtil::IsDeprecatedFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1112 · prototype

```
bool PyGenUtil::IsDeprecatedFunction(const UFunction * InFunc,FString * OutDeprecationMessage=nullptr)
```

[Разбор связанной реализации](symbols-0316.md#sym-315069)

Комментарий исходника

```
Is the given function marked as deprecated?
```

<a id="sym-315380"></a>

## PyGenUtil::GetExportedInterfacesForClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1115 · prototype

```
TArray<const UClass * > PyGenUtil::GetExportedInterfacesForClass(const UClass * InClass)
```

[Разбор связанной реализации](symbols-0316.md#sym-315071)

Комментарий исходника

```
Given a class, get all the interface classes related to it that should be included when exporting it to Python
```

<a id="sym-315381"></a>

## PyGenUtil::ShouldExportClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1118 · prototype

```
bool PyGenUtil::ShouldExportClass(const UClass * InClass)
```

[Разбор связанной реализации](symbols-0316.md#sym-315072)

Комментарий исходника

```
Should the given class be exported to Python?
```

<a id="sym-315382"></a>

## PyGenUtil::ShouldExportStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1121 · prototype

```
bool PyGenUtil::ShouldExportStruct(const UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-0316.md#sym-315073)

Комментарий исходника

```
Should the given struct be exported to Python?
```

<a id="sym-315383"></a>

## PyGenUtil::ShouldExportEnum

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1124 · prototype

```
bool PyGenUtil::ShouldExportEnum(const UEnum * InEnum)
```

[Разбор связанной реализации](symbols-0316.md#sym-315074)

Комментарий исходника

```
Should the given enum be exported to Python?
```

<a id="sym-315384"></a>

## PyGenUtil::ShouldExportEnumEntry

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1127 · prototype

```
bool PyGenUtil::ShouldExportEnumEntry(const UEnum * InEnum,int32 InEnumEntryIndex)
```

[Разбор связанной реализации](symbols-0316.md#sym-315075)

Комментарий исходника

```
Should the given enum entry be exported to Python?
```

<a id="sym-315385"></a>

## PyGenUtil::ShouldExportProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1130 · prototype

```
bool PyGenUtil::ShouldExportProperty(const FProperty * InProp)
```

[Разбор связанной реализации](symbols-0316.md#sym-315076)

Комментарий исходника

```
Should the given property be exported to Python?
```

<a id="sym-315386"></a>

## PyGenUtil::ShouldExportEditorOnlyProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1133 · prototype

```
bool PyGenUtil::ShouldExportEditorOnlyProperty(const FProperty * InProp)
```

[Разбор связанной реализации](symbols-0316.md#sym-315077)

Комментарий исходника

```
Should the given property be exported to Python as editor-only data?
```

<a id="sym-315387"></a>

## PyGenUtil::ShouldExportFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1136 · prototype

```
bool PyGenUtil::ShouldExportFunction(const UFunction * InFunc)
```

[Разбор связанной реализации](symbols-0316.md#sym-315078)

Комментарий исходника

```
Should the given function be exported to Python?
```

<a id="sym-315388"></a>

## PyGenUtil::IsValidName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1139 · prototype

```
bool PyGenUtil::IsValidName(FStringView InName,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0316.md#sym-315079)

Комментарий исходника

```
Check that the given name will be valid for Python
```

<a id="sym-315389"></a>

## PyGenUtil::PythonizeName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1142 · prototype

```
FString PyGenUtil::PythonizeName(FStringView InName,const EPythonizeNameCase InNameCase)
```

[Разбор связанной реализации](symbols-0316.md#sym-315080)

Комментарий исходника

```
Given a CamelCase name, convert it to snake_case
```

<a id="sym-315390"></a>

## PyGenUtil::PythonizePropertyName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1145 · prototype

```
FString PyGenUtil::PythonizePropertyName(FStringView InName,const EPythonizeNameCase InNameCase)
```

[Разбор связанной реализации](symbols-0316.md#sym-315081)

Комментарий исходника

```
Given a CamelCase property name, convert it to snake_case (may remove some superfluous parts of the property name)
```

<a id="sym-315391"></a>

## PyGenUtil::PythonizePropertyTooltip

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1148 · prototype

```
FString PyGenUtil::PythonizePropertyTooltip(const FParsedTooltip & InTooltip,const FProperty * InProp,const uint64 InReadOnlyFlags=PropertyAccessUtil::RuntimeReadOnlyFlags)
```

[Разбор связанной реализации](symbols-0316.md#sym-315082)

Комментарий исходника

```
Given a property tooltip, convert it to a doc string
```

<a id="sym-315392"></a>

## PyGenUtil::PythonizeFunctionTooltip

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1151 · prototype

```
FString PyGenUtil::PythonizeFunctionTooltip(const FParsedTooltip & InTooltip,const UFunction * InFunc,const TSet<FName> & ParamsToIgnore=TSet<FName> ())
```

[Разбор связанной реализации](symbols-0316.md#sym-315083)

Комментарий исходника

```
Given a function tooltip, convert it to a doc string
```

<a id="sym-315393"></a>

## PyGenUtil::PythonizeTooltip

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1154 · prototype

```
FString PyGenUtil::PythonizeTooltip(const FParsedTooltip & InTooltip,const FPythonizeTooltipContext & InContext=FPythonizeTooltipContext ())
```

[Разбор связанной реализации](symbols-0316.md#sym-315084)

Комментарий исходника

```
Given a parsed tooltip, convert it to a doc string
```

<a id="sym-315394"></a>

## PyGenUtil::ParseTooltip

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1160 · prototype

```
FParsedTooltip PyGenUtil::ParseTooltip(FStringView InTooltip)
```

[Разбор связанной реализации](symbols-0316.md#sym-315087)

Комментарий исходника

```
Given a tooltip, parse it into something that can be converted into a doc string
@note The parsed result may referenced sub-strings of the given view, so InTooltip must exist as long as the result does.
```

<a id="sym-315395"></a>

## PyGenUtil::PythonizeValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1163 · prototype

```
FString PyGenUtil::PythonizeValue(const FProperty * InProp,const void * InPropValue,const EPythonizeFlags InPythonizeFlags=EPythonizeFlags::None)
```

[Разбор связанной реализации](symbols-0316.md#sym-315096)

Комментарий исходника

```
Given a property and its value, convert it into something that could be used in a Python script
```

<a id="sym-315396"></a>

## PyGenUtil::PythonizeDefaultValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1166 · prototype

```
FString PyGenUtil::PythonizeDefaultValue(const FProperty * InProp,const FString & InDefaultValue,const EPythonizeFlags InPythonizeFlags=EPythonizeFlags::None)
```

[Разбор связанной реализации](symbols-0316.md#sym-315097)

Комментарий исходника

```
Given a property and its default value, convert it into something that could be used in a Python script
```

<a id="sym-315397"></a>

## PyGenUtil::PythonizeMethodParam

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1169 · prototype

```
FString PyGenUtil::PythonizeMethodParam(const FGeneratedWrappedMethodParameter & InMethodParam,EPythonizeFlags InPythonizeFlags=EPythonizeFlags::None,const TFunction<bool (const FString &)> & ShouldEllipseDefaultValue=TFunction<bool (const FString &)> ())
```

[Разбор связанной реализации](symbols-0316.md#sym-315098)

Комментарий исходника

```
Given a generated method parameter, extract the name, type and default value and format a parameter declaration usable in a Python method signature according to the specified flags.
```

<a id="sym-315398"></a>

## PyGenUtil::PythonizeMethodParam

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1172 · prototype

```
FString PyGenUtil::PythonizeMethodParam(const FString & InParamName,const FProperty * ParamProp,EPythonizeFlags InPythonizeFlags=EPythonizeFlags::None)
```

[Разбор связанной реализации](symbols-0316.md#sym-315099)

Комментарий исходника

```
Given a property and a name, format a parameter declaration usable in a Python method signature according to the specified flags.
```

<a id="sym-315399"></a>

## PyGenUtil::PythonizeMethodParam

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1175 · prototype

```
FString PyGenUtil::PythonizeMethodParam(const FString & InParamName,const FString & InParamType=FString (),const FString & InDefaultValue=FString ())
```

[Разбор связанной реализации](symbols-0316.md#sym-315100)

Комментарий исходника

```
Given a param name and optional param type and default value, format a parameter declaration usable in a Python method signature.
```

<a id="sym-315400"></a>

## PyGenUtil::PythonizeMethodReturnType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1178 · prototype

```
FString PyGenUtil::PythonizeMethodReturnType(const TArray<PyGenUtil::FGeneratedWrappedMethodParameter> & InOutputParams,EPythonizeFlags InPythonizeFlags=EPythonizeFlags::None)
```

[Разбор связанной реализации](symbols-0316.md#sym-315101)

Комментарий исходника

```
Given list of return parameter, format the return type declaration usable in the Python method signature according to the flags.
```

<a id="sym-315401"></a>

## PyGenUtil::PythonizeMethodReturnType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1181 · prototype

```
FString PyGenUtil::PythonizeMethodReturnType(const FProperty * InProp,EPythonizeFlags InPythonizeFlags=EPythonizeFlags::None)
```

[Разбор связанной реализации](symbols-0316.md#sym-315102)

Комментарий исходника

```
Given a property, format a return type declaration usable in the Python method signature according to the flags.
```

<a id="sym-315402"></a>

## PyGenUtil::GetAssetTypeRegistryType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1184 · prototype

```
const UObject * PyGenUtil::GetAssetTypeRegistryType(const UObject * InObj)
```

[Разбор связанной реализации](symbols-0316.md#sym-315103)

Комментарий исходника

```
Get the type that should be used with the Python type registry for an asset (eg, a Blueprint asset should use its generated class)
```

<a id="sym-315403"></a>

## PyGenUtil::GetFieldModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1187 · prototype

```
FString PyGenUtil::GetFieldModule(const UField * InField)
```

[Разбор связанной реализации](symbols-0316.md#sym-315104)

Комментарий исходника

```
Get the native module the given field belongs to
```

<a id="sym-315404"></a>

## PyGenUtil::GetFieldPlugin

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1190 · prototype

```
FString PyGenUtil::GetFieldPlugin(const UField * InField)
```

[Разбор связанной реализации](symbols-0316.md#sym-315105)

Комментарий исходника

```
Get the plugin module the given field belongs to (if any)
```

<a id="sym-315405"></a>

## PyGenUtil::GetModulePythonName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1193 · prototype

```
FString PyGenUtil::GetModulePythonName(const FName InModuleName,const bool bIncludePrefix=true)
```

[Разбор связанной реализации](symbols-0316.md#sym-315107)

Комментарий исходника

```
Given a native module name, get the Python module we should use
```

<a id="sym-315406"></a>

## PyGenUtil::GetClassPythonName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1196 · prototype

```
FString PyGenUtil::GetClassPythonName(const UClass * InClass)
```

[Разбор связанной реализации](symbols-0316.md#sym-315115)

Комментарий исходника

```
Get the Python name of the given class
```

<a id="sym-315407"></a>

## PyGenUtil::GetDeprecatedClassPythonNames

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1199 · prototype

```
TArray<TTuple<FSoftObjectPath,FString>> PyGenUtil::GetDeprecatedClassPythonNames(const UClass * InClass)
```

[Разбор связанной реализации](symbols-0316.md#sym-315116)

Комментарий исходника

```
Get the deprecated Python names of the given class
```

<a id="sym-315408"></a>

## PyGenUtil::GetStructPythonName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1202 · prototype

```
FString PyGenUtil::GetStructPythonName(const UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-0316.md#sym-315117)

Комментарий исходника

```
Get the Python name of the given struct
```

<a id="sym-315409"></a>

## PyGenUtil::GetDeprecatedStructPythonNames

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1205 · prototype

```
TArray<TTuple<FSoftObjectPath,FString>> PyGenUtil::GetDeprecatedStructPythonNames(const UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-0316.md#sym-315118)

Комментарий исходника

```
Get the deprecated Python names of the given struct
```

<a id="sym-315410"></a>

## PyGenUtil::GetEnumPythonName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1208 · prototype

```
FString PyGenUtil::GetEnumPythonName(const UEnum * InEnum)
```

[Разбор связанной реализации](symbols-0316.md#sym-315119)

Комментарий исходника

```
Get the Python name of the given enum
```

<a id="sym-315411"></a>

## PyGenUtil::GetDeprecatedEnumPythonNames

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1211 · prototype

```
TArray<TTuple<FSoftObjectPath,FString>> PyGenUtil::GetDeprecatedEnumPythonNames(const UEnum * InEnum)
```

[Разбор связанной реализации](symbols-0316.md#sym-315120)

Комментарий исходника

```
Get the deprecated Python names of the given enum
```

<a id="sym-315412"></a>

## PyGenUtil::GetEnumEntryPythonName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1214 · prototype

```
FString PyGenUtil::GetEnumEntryPythonName(const UEnum * InEnum,const int32 InEntryIndex)
```

[Разбор связанной реализации](symbols-0316.md#sym-315121)

Комментарий исходника

```
Get the Python name of the given enum entry
```

<a id="sym-315413"></a>

## PyGenUtil::GetDeprecatedEnumEntryPythonNames

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1217 · prototype

```
TArray<FString> PyGenUtil::GetDeprecatedEnumEntryPythonNames(const UEnum * InEnum,const int32 InEntryIndex)
```

[Разбор связанной реализации](symbols-0316.md#sym-315122)

Комментарий исходника

```
Get the deprecated Python names of the given enum entry
```

<a id="sym-315414"></a>

## PyGenUtil::GetDelegatePythonName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1220 · prototype

```
FString PyGenUtil::GetDelegatePythonName(const UFunction * InDelegateSignature)
```

[Разбор связанной реализации](symbols-0316.md#sym-315124)

Комментарий исходника

```
Get the Python name of the given delegate signature
```

<a id="sym-315415"></a>

## PyGenUtil::GetFunctionPythonName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1223 · prototype

```
FString PyGenUtil::GetFunctionPythonName(const UFunction * InFunc)
```

[Разбор связанной реализации](symbols-0316.md#sym-315125)

Комментарий исходника

```
Get the Python name of the given function
```

<a id="sym-315416"></a>

## PyGenUtil::GetDeprecatedFunctionPythonNames

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1226 · prototype

```
TArray<TTuple<FSoftObjectPath,FString>> PyGenUtil::GetDeprecatedFunctionPythonNames(const UFunction * InFunc)
```

[Разбор связанной реализации](symbols-0316.md#sym-315126)

Комментарий исходника

```
Get the deprecated Python names of the given function
```

<a id="sym-315417"></a>

## PyGenUtil::GetScriptMethodPythonName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1229 · prototype

```
FString PyGenUtil::GetScriptMethodPythonName(const UFunction * InFunc)
```

[Разбор связанной реализации](symbols-0316.md#sym-315127)

Комментарий исходника

```
Get the Python name of the given function when it's hoisted as a script method
```

<a id="sym-315418"></a>

## PyGenUtil::GetDeprecatedScriptMethodPythonNames

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1232 · prototype

```
TArray<TTuple<FSoftObjectPath,FString>> PyGenUtil::GetDeprecatedScriptMethodPythonNames(const UFunction * InFunc)
```

[Разбор связанной реализации](symbols-0316.md#sym-315128)

Комментарий исходника

```
Get the deprecated Python names of the given function it's hoisted as a script method
```

<a id="sym-315419"></a>

## PyGenUtil::GetScriptConstantPythonName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1235 · prototype

```
FString PyGenUtil::GetScriptConstantPythonName(const UFunction * InFunc)
```

[Разбор связанной реализации](symbols-0316.md#sym-315129)

Комментарий исходника

```
Get the Python name of the given function when it's hoisted as a script constant
```

<a id="sym-315420"></a>

## PyGenUtil::GetDeprecatedScriptConstantPythonNames

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1238 · prototype

```
TArray<TTuple<FSoftObjectPath,FString>> PyGenUtil::GetDeprecatedScriptConstantPythonNames(const UFunction * InFunc)
```

[Разбор связанной реализации](symbols-0316.md#sym-315130)

Комментарий исходника

```
Get the deprecated Python names of the given function it's hoisted as a script constant
```

<a id="sym-315421"></a>

## PyGenUtil::GetPropertyPythonName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1241 · prototype

```
FString PyGenUtil::GetPropertyPythonName(const FProperty * InProp)
```

[Разбор связанной реализации](symbols-0316.md#sym-315131)

Комментарий исходника

```
Get the Python name of the given property
```

<a id="sym-315422"></a>

## PyGenUtil::GetDeprecatedPropertyPythonNames

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1244 · prototype

```
TArray<TTuple<FSoftObjectPath,FString>> PyGenUtil::GetDeprecatedPropertyPythonNames(const FProperty * InProp)
```

[Разбор связанной реализации](symbols-0316.md#sym-315132)

Комментарий исходника

```
Get the deprecated Python names of the given property
```

<a id="sym-315423"></a>

## PyGenUtil::GetPropertyTypePythonName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1247 · prototype

```
FString PyGenUtil::GetPropertyTypePythonName(const FProperty * InProp,const bool InIncludeUnrealNamespace=false,const bool InIsForDocString=true,const EPythonizeFlags PythonizeFlags=EPythonizeFlags::None)
```

[Разбор связанной реализации](symbols-0316.md#sym-315133)

Комментарий исходника

```
Get the Python name of the given property
```

<a id="sym-315424"></a>

## PyGenUtil::GetPropertyPythonType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1250 · prototype

```
FString PyGenUtil::GetPropertyPythonType(const FProperty * InProp)
```

[Разбор связанной реализации](symbols-0316.md#sym-315135)

Комментарий исходника

```
Get the Python type of the given property
```

<a id="sym-315425"></a>

## PyGenUtil::AppendPropertyPythonType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1253 · prototype

```
void PyGenUtil::AppendPropertyPythonType(const FProperty * InProp,FString & OutStr)
```

[Разбор связанной реализации](symbols-0316.md#sym-315136)

Комментарий исходника

```
Append the Python type of the given property to the given string
```

<a id="sym-315426"></a>

## PyGenUtil::AppendPropertyPythonReadWriteState

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1256 · prototype

```
void PyGenUtil::AppendPropertyPythonReadWriteState(const FProperty * InProp,FString & OutStr,const uint64 InReadOnlyFlags=PropertyAccessUtil::RuntimeReadOnlyFlags)
```

[Разбор связанной реализации](symbols-0316.md#sym-315137)

Комментарий исходника

```
Append the given Python property read /write state to the given string
```

<a id="sym-315427"></a>

## PyGenUtil::GetFieldTooltip

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1259 · prototype

```
FString PyGenUtil::GetFieldTooltip(const UField * InField)
```

[Разбор связанной реализации](symbols-0316.md#sym-315139)

Комментарий исходника

```
Get the tooltip for the given field
```

<a id="sym-315428"></a>

## PyGenUtil::GetFieldTooltip

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1260 · prototype

```
FString PyGenUtil::GetFieldTooltip(const FField * InField)
```

[Разбор связанной реализации](symbols-0316.md#sym-315140)

<a id="sym-315429"></a>

## PyGenUtil::GetEnumEntryTooltip

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1263 · prototype

```
FString PyGenUtil::GetEnumEntryTooltip(const UEnum * InEnum,const int64 InEntryIndex)
```

[Разбор связанной реализации](symbols-0316.md#sym-315141)

Комментарий исходника

```
Get the tooltip for the given enum entry
```

<a id="sym-315430"></a>

## PyGenUtil::BuildSourceInformationDocString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1266 · prototype

```
FString PyGenUtil::BuildSourceInformationDocString(const UField * InOwnerType)
```

[Разбор связанной реализации](symbols-0316.md#sym-315142)

Комментарий исходника

```
Get the doc string for the C++ or asset source information of the given type
```

<a id="sym-315431"></a>

## PyGenUtil::AppendSourceInformationDocString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1269 · prototype

```
void PyGenUtil::AppendSourceInformationDocString(const UField * InOwnerType,FString & OutStr)
```

[Разбор связанной реализации](symbols-0316.md#sym-315143)

Комментарий исходника

```
Append the doc string for the C++ or asset source information of the given type to the given string
```

<a id="sym-315432"></a>

## PyGenUtil::SaveGeneratedTextFile

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1272 · prototype

```
bool PyGenUtil::SaveGeneratedTextFile(const TCHAR * InFilename,FStringView InFileContents,const bool InForceWrite=false)
```

[Разбор связанной реализации](symbols-0316.md#sym-315144)

Комментарий исходника

```
Save a generated text file to disk as UTF-8 (only writes the file if the contents differs, unless forced)
```

<a id="sym-315433"></a>

## PyGenUtil::SetTypeHintingMode

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1279 · prototype

```
void PyGenUtil::SetTypeHintingMode(ETypeHintingMode InMode)
```

[Разбор связанной реализации](symbols-0316.md#sym-315145)

Комментарий исходника

```
Whether Python type hints should be generated. This is only effective if Python interpreter version has the support. This
affects the Python stub and docstrings. The function must be called before Python glue and the stub are generated. It
can be set from the user settings or forced to a value for a specific purpose, like generating the online doc.
```

<a id="sym-315434"></a>

## PyGenUtil::GetTypeHintingMode

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1285 · prototype

```
ETypeHintingMode PyGenUtil::GetTypeHintingMode()
```

[Разбор связанной реализации](symbols-0316.md#sym-315146)

Комментарий исходника

```
Return the effecting type hinting mode.
@see SetTypeHintingMode.
```

<a id="sym-315435"></a>

## PyGenUtil::IsTypeHintingEnabled

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtil.h, строка 1292 · prototype

```
bool PyGenUtil::IsTypeHintingEnabled()
```

[Разбор связанной реализации](symbols-0316.md#sym-315147)

Комментарий исходника

```
Whether the stub and docstrings are type hinted during glue/stub generation. Default to false. This doesn't read
the user settings, but rather the value set with SetTypeHintingMode(). The function always returns false if
the linked Python interpreter version is older than 3.7.
```

<a id="sym-315436"></a>

## PyGenUtilAccessor::ExtractFunctionParamsAsProperties

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtilAccessor.cpp, строка 13 · function

```
void PyGenUtilAccessor::ExtractFunctionParamsAsProperties(const UFunction * InFunc,TArray<const FProperty * > & OutInputParams,TArray<const FProperty * > & OutOutputParams)
```

AST · строки 13–30

```
15 Вызывает OutInputParams.Empty()
16 Вызывает OutOutputParams.Empty()
18 Объявляет — TArray<PyGenUtil::FGeneratedWrappedMethodParameter> InputParams;
19 Объявляет — TArray<PyGenUtil::FGeneratedWrappedMethodParameter> OutputParams;
20 Вызывает PyGenUtil::ExtractFunctionParams(InFunc, InputParams, OutputParams)
22 Перебор — for (const PyGenUtil::FGeneratedWrappedMethodParameter& InputParam : InputParams)
24   Вызывает OutInputParams.Add(InputParam.ParamProp)
26 Перебор — for (const PyGenUtil::FGeneratedWrappedMethodParameter& OutputParam : OutputParams)
28   Вызывает OutOutputParams.Add(OutputParam.ParamProp)
```

<a id="sym-315437"></a>

## PyGenUtilAccessor::GetClassPythonName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtilAccessor.cpp, строка 33 · function

```
FString PyGenUtilAccessor::GetClassPythonName(const UClass * InClass)
```

Возвращает результат PyGenUtil::GetClassPythonName с аргументами InClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает PyGenUtil::GetClassPythonName(InClass)
```

<a id="sym-315438"></a>

## PyGenUtilAccessor::GetFunctionPythonName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtilAccessor.cpp, строка 39 · function

```
FString PyGenUtilAccessor::GetFunctionPythonName(const UFunction * InFunc)
```

Возвращает результат PyGenUtil::GetFunctionPythonName с аргументами InFunc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает PyGenUtil::GetFunctionPythonName(InFunc)
```

<a id="sym-315439"></a>

## PyGenUtilAccessor::GetPropertyPythonName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtilAccessor.cpp, строка 45 · function

```
FString PyGenUtilAccessor::GetPropertyPythonName(const FProperty * InProp)
```

Возвращает результат PyGenUtil::GetPropertyPythonName с аргументами InProp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает PyGenUtil::GetPropertyPythonName(InProp)
```

<a id="sym-315440"></a>

## PyGenUtilAccessor::GetPropertyPythonType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtilAccessor.cpp, строка 51 · function

```
FString PyGenUtilAccessor::GetPropertyPythonType(const FProperty * InProp)
```

Возвращает результат PyGenUtil::GetPropertyPythonType с аргументами InProp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает PyGenUtil::GetPropertyPythonType(InProp)
```

<a id="sym-315441"></a>

## PyGenUtilAccessor::ShouldExportClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtilAccessor.cpp, строка 57 · function

```
bool PyGenUtilAccessor::ShouldExportClass(const UClass * InClass)
```

Возвращает результат PyGenUtil::ShouldExportClass с аргументами InClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает PyGenUtil::ShouldExportClass(InClass)
```

<a id="sym-315442"></a>

## PyGenUtilAccessor::ShouldExportFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtilAccessor.cpp, строка 63 · function

```
bool PyGenUtilAccessor::ShouldExportFunction(const UFunction * InFunc)
```

Возвращает результат PyGenUtil::ShouldExportFunction с аргументами InFunc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает PyGenUtil::ShouldExportFunction(InFunc)
```

<a id="sym-315443"></a>

## PyGenUtilAccessor::ShouldExportProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtilAccessor.cpp, строка 69 · function

```
bool PyGenUtilAccessor::ShouldExportProperty(const FProperty * InProp)
```

Возвращает результат PyGenUtil::ShouldExportProperty с аргументами InProp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает PyGenUtil::ShouldExportProperty(InProp)
```

<a id="sym-315444"></a>

## PyGenUtilAccessor::ShouldExportEditorOnlyProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyGenUtilAccessor.cpp, строка 75 · function

```
bool PyGenUtilAccessor::ShouldExportEditorOnlyProperty(const FProperty * InProp)
```

Возвращает результат PyGenUtil::ShouldExportEditorOnlyProperty с аргументами InProp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает PyGenUtil::ShouldExportEditorOnlyProperty(InProp)
```

<a id="sym-315445"></a>

## FPyCFunctionWithClosureObjectFreeList::FPyCFunctionWithClosureObjectFreeList

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 13 · function

```
FPyCFunctionWithClosureObjectFreeList::FPyCFunctionWithClosureObjectFreeList()
```

AST · строки 13–17

```
14 Инициализирует — : Head(nullptr) , Count(0)
16 Пустое тело функции.
```

<a id="sym-315446"></a>

## FPyCFunctionWithClosureObjectFreeList::~FPyCFunctionWithClosureObjectFreeList

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 19 · function

```
FPyCFunctionWithClosureObjectFreeList::~FPyCFunctionWithClosureObjectFreeList()
```

AST · строки 19–27

```
21 Цикл с условием — while (Head)
23   Объявляет — FPyCFunctionWithClosureObject* Obj = Head;
24   Записывает в Head значение (FPyCFunctionWithClosureObject*)Obj->SelfArg
25   Вызывает PyObject_GC_Del(Obj)
```

<a id="sym-315447"></a>

## FPyCFunctionWithClosureObjectFreeList::Push

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 30 · function

```
bool FPyCFunctionWithClosureObjectFreeList::Push(FPyCFunctionWithClosureObject * InObj)
```

AST · строки 30–42

```
32 Объявляет — static const int32 MaxCount = 256;
33 Если (Count >= MaxCount)
35   Возвращает false
38 Записывает в InObj->SelfArg значение (PyObject*)Head
39 Записывает в Head значение InObj
40 Операция — ++Count
41 Возвращает true
```

<a id="sym-315448"></a>

## FPyCFunctionWithClosureObjectFreeList::Pop

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 45 · function

```
FPyCFunctionWithClosureObject * FPyCFunctionWithClosureObjectFreeList::Pop()
```

AST · строки 45–55

```
47 Объявляет — FPyCFunctionWithClosureObject* Obj = Head;
48 Если (Obj)
50   Записывает в Head значение (FPyCFunctionWithClosureObject*)Obj->SelfArg
51   Вызывает PyObject_INIT(Obj, &PyCFunctionWithClosureType)
52   Операция — --Count
54 Возвращает Obj
```

<a id="sym-315449"></a>

## InitializePyMethodWithClosure

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 64 · function

```
bool InitializePyMethodWithClosure()
```

AST с фрагментами · строки 64–89

```
66 Если (!ensure(PyType_Ready(&PyCFunctionWithClosureType) == 0))
68   Вызывает PyUtil::LogPythonError()
69   Вызывает UE_LOGF(LogPython, Error, "PyType_Ready(&PyCFunctionWithClosureType) failed! Python will be disabled.")
70   Возвращает false
73 Если (!ensure(PyType_Ready(&PyMethodWithClosureDescrType) == 0))
75   Вызывает PyUtil::LogPythonError()
76   Вызывает UE_LOGF(LogPython, Error, "PyType_Ready(&PyMethodWithClosureDescrType) failed! Python will be disabled.")
77   Возвращает false
80 Если (!ensure(PyType_Ready(&PyClassMethodWithClosureDescrType) == 0))
82   Вызывает PyUtil::LogPythonError()
83   Вызывает UE_LOGF(LogPython, Error, "PyType_Ready(&PyClassMethodWithClosureDescrType) failed! Python will be disabled.")
84   Возвращает false
87 Записывает в PyCFunctionWithClosureObjectFreeList значение new FPyCFunctionWithClosureObjectFreeList()
88 Возвращает true
```

<a id="sym-315450"></a>

## ShutdownPyMethodWithClosure

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 91 · function

```
void ShutdownPyMethodWithClosure()
```

AST · строки 91–95

```
93 Операция — delete PyCFunctionWithClosureObjectFreeList
94 Записывает в PyCFunctionWithClosureObjectFreeList значение nullptr
```

<a id="sym-315451"></a>

## FPyMethodWithClosureDef::AddMethod

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 98 · function

```
bool FPyMethodWithClosureDef::AddMethod(FPyMethodWithClosureDef * InMethod,PyTypeObject * InType)
```

AST · строки 98–118

```
100 Если (!(InMethod->MethodFlags & METH_COEXIST) && PyDict_GetItemString(InType->tp_dict, InMethod->MethodName))
103   Возвращает true
106 Объявляет — FPyObjectPtr Descr = FPyObjectPtr::StealReference(NewMethodDescriptor(InType, InMethod));
107 Если (!Descr)
109   Возвращает false
112 Если (PyDict_SetItemString(InType->tp_dict, InMethod->MethodName, Descr) != 0)
114   Возвращает false
117 Возвращает true
```

<a id="sym-315452"></a>

## FPyMethodWithClosureDef::AddMethods

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 120 · function

```
bool FPyMethodWithClosureDef::AddMethods(FPyMethodWithClosureDef * InMethods,PyTypeObject * InType)
```

AST · строки 120–131

```
122 Цикл — for (FPyMethodWithClosureDef* MethodDef = InMethods; MethodDef->MethodName; ++MethodDef)
124   Если (!AddMethod(MethodDef, InType))
126     Возвращает false
130 Возвращает true
```

<a id="sym-315453"></a>

## FPyMethodWithClosureDef::NewMethodDescriptor

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 133 · function

```
PyObject * FPyMethodWithClosureDef::NewMethodDescriptor(PyTypeObject * InType,FPyMethodWithClosureDef * InDef)
```

AST · строки 133–161

```
135 Объявляет — FPyObjectPtr Descr;
137 Если (InDef->MethodFlags & METH_CLASS)
139   Если (InDef->MethodFlags & METH_STATIC)
141     Вызывает PyErr_Format(PyExc_ValueError, "method '%s' cannot be both class and static", InDef->MethodName)
142     Возвращает nullptr
145   Записывает в Descr значение FPyObjectPtr::StealReference((PyObject*)FPyMethodWithClosureDescrObject::NewClassMethod(InType, InDef))
147 Иначе
147   Если (InDef->MethodFlags & METH_STATIC)
149     Объявляет — FPyObjectPtr FuncObj = FPyObjectPtr::StealReference((PyObject*)FPyCFunctionWithClosureObject::New(InDef, nullptr, nullptr));
150     Если (FuncObj)
152       Записывает в Descr значение FPyObjectPtr::StealReference(PyStaticMethod_New(FuncObj))
155   Иначе
157     Записывает в Descr значение FPyObjectPtr::StealReference((PyObject*)FPyMethodWithClosureDescrObject::NewMethod(InType, InDef))
160 Возвращает Descr.Release()
```

<a id="sym-315454"></a>

## FPyMethodWithClosureDef::Call

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 163 · function

```
PyObject * FPyMethodWithClosureDef::Call(FPyMethodWithClosureDef * InDef,PyObject * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 163–211

```
165 Объявляет — const int FuncFlags = InDef->MethodFlags & ~(METH_CLASS | METH_STATIC | METH_COEXIST);
168 Если (FuncFlags & METH_KEYWORDS)
170   Возвращает (*(PyCFunctionWithClosureAndKeywords)(void*)InDef->MethodCallback)(InSelf, InArgs, InKwds, InDef->MethodClosure)
174 Если (InKwds && PyDict_Size(InKwds) != 0)
176   Вызывает PyErr_Format(PyExc_TypeError, "%s() takes no keyword arguments", InDef->MethodName)
177   Возвращает nullptr
181 Объявляет — const Py_ssize_t ArgsCount = PyTuple_GET_SIZE(InArgs);
182 Выбор ветви — switch (FuncFlags)
184   Ветка METH_VARARGS
185     Возвращает (*InDef->MethodCallback)(InSelf, InArgs, InDef->MethodClosure)
187   Ветка METH_NOARGS
188     Если (ArgsCount == 0)
190       Возвращает (*(PyCFunctionWithClosureAndNoArgs)(void*)InDef->MethodCallback)(InSelf, InDef->MethodClosure)
193     Вызывает PyErr_Format(PyExc_TypeError, "%s() takes no arguments (%d given)", InDef->MethodName, (int32)ArgsCount)
194     Возвращает nullptr
196   Ветка METH_O
197     Если (ArgsCount == 1)
199       Возвращает (*InDef->MethodCallback)(InSelf, PyTuple_GET_ITEM(InArgs, 0), InDef->MethodClosure)
202     Вызывает PyErr_Format(PyExc_TypeError, "%s() takes exactly one argument (%d given)", InDef->MethodName, (int32)ArgsCount)
203     Возвращает nullptr
205   Ветка default
206     Выходит из ближайшего цикла или switch — break;
209 Вызывает PyErr_BadInternalCall()
210 Возвращает nullptr
```

<a id="sym-315455"></a>

## FPyCFunctionWithClosureObject::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 214 · function

```
FPyCFunctionWithClosureObject * FPyCFunctionWithClosureObject::New(FPyMethodWithClosureDef * InMethod,PyObject * InSelf,PyObject * InModule)
```

AST · строки 214–236

```
216 Объявляет — FPyCFunctionWithClosureObject* Self = PyCFunctionWithClosureObjectFreeList ? PyCFunctionWithClosureObjectFreeList->Pop() : nullptr;
217 Если (!Self)
219   Записывает в Self значение PyObject_GC_New(FPyCFunctionWithClosureObject, &PyCFunctionWithClosureType)
222 Если (Self)
224   Записывает в Self->MethodDef значение InMethod
226   Вызывает Py_XINCREF(InSelf)
227   Записывает в Self->SelfArg значение InSelf
229   Вызывает Py_XINCREF(InModule)
230   Записывает в Self->ModuleAttr значение InModule
232   Вызывает PyObject_GC_Track(Self)
235 Возвращает Self
```

<a id="sym-315456"></a>

## FPyCFunctionWithClosureObject::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 238 · function

```
void FPyCFunctionWithClosureObject::Free(FPyCFunctionWithClosureObject * InSelf)
```

AST · строки 238–254

```
240 Вызывает PyObject_GC_UnTrack(InSelf)
242 Записывает в InSelf->MethodDef значение nullptr
244 Вызывает Py_XDECREF(InSelf->SelfArg)
245 Записывает в InSelf->SelfArg значение nullptr
247 Вызывает Py_XDECREF(InSelf->ModuleAttr)
248 Записывает в InSelf->ModuleAttr значение nullptr
250 Если (!PyCFunctionWithClosureObjectFreeList || !PyCFunctionWithClosureObjectFreeList->Push(InSelf))
252   Вызывает PyObject_GC_Del(InSelf)
```

<a id="sym-315457"></a>

## FPyCFunctionWithClosureObject::GCTraverse

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 256 · function

```
int FPyCFunctionWithClosureObject::GCTraverse(FPyCFunctionWithClosureObject * InSelf,visitproc InVisit,void * InArg)
```

AST · строки 256–265

```
259 Объявляет — visitproc visit = InVisit;
260 Объявляет — void* arg = InArg;
262 Вызывает Py_VISIT(InSelf->SelfArg)
263 Вызывает Py_VISIT(InSelf->ModuleAttr)
264 Возвращает 0
```

<a id="sym-315458"></a>

## FPyCFunctionWithClosureObject::GCClear

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 267 · function

```
int FPyCFunctionWithClosureObject::GCClear(FPyCFunctionWithClosureObject * InSelf)
```

AST · строки 267–272

```
269 Вызывает Py_CLEAR(InSelf->SelfArg)
270 Вызывает Py_CLEAR(InSelf->ModuleAttr)
271 Возвращает 0
```

<a id="sym-315459"></a>

## FPyCFunctionWithClosureObject::Str

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 274 · function

```
PyObject * FPyCFunctionWithClosureObject::Str(FPyCFunctionWithClosureObject * InSelf)
```

AST · строки 274–281

```
276 Если (InSelf->SelfArg)
278   Возвращает PyUnicode_FromFormat("<built-in method %s of %s object at %p>", InSelf->MethodDef->MethodName, InSelf->SelfArg->ob_type->tp_name, InSelf->SelfArg)
280 Возвращает PyUnicode_FromFormat("<built-in function %s>", InSelf->MethodDef->MethodName)
```

<a id="sym-315460"></a>

## FPyMethodWithClosureDescrObject::NewMethod

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 284 · function

```
FPyMethodWithClosureDescrObject * FPyMethodWithClosureDescrObject::NewMethod(PyTypeObject * InType,FPyMethodWithClosureDef * InMethod)
```

Возвращает результат NewImpl с аргументами &PyMethodWithClosureDescrType, InType, InMethod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–287

```
286 Возвращает NewImpl(&PyMethodWithClosureDescrType, InType, InMethod)
```

<a id="sym-315461"></a>

## FPyMethodWithClosureDescrObject::NewClassMethod

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 289 · function

```
FPyMethodWithClosureDescrObject * FPyMethodWithClosureDescrObject::NewClassMethod(PyTypeObject * InType,FPyMethodWithClosureDef * InMethod)
```

Возвращает результат NewImpl с аргументами &PyClassMethodWithClosureDescrType, InType, InMethod. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–292

```
291 Возвращает NewImpl(&PyClassMethodWithClosureDescrType, InType, InMethod)
```

<a id="sym-315462"></a>

## FPyMethodWithClosureDescrObject::NewImpl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 294 · function

```
FPyMethodWithClosureDescrObject * FPyMethodWithClosureDescrObject::NewImpl(PyTypeObject * InDescrType,PyTypeObject * InType,FPyMethodWithClosureDef * InMethod)
```

AST · строки 294–309

```
296 Объявляет — FPyMethodWithClosureDescrObject* Self = PyObject_GC_New(FPyMethodWithClosureDescrObject, InDescrType);
297 Если (Self)
299   Вызывает Py_XINCREF(InType)
300   Записывает в Self->OwnerType значение InType
302   Записывает в Self->MethodName значение PyUnicode_FromString(InMethod->MethodName)
304   Записывает в Self->MethodDef значение InMethod
306   Вызывает PyObject_GC_Track(Self)
308 Возвращает Self
```

<a id="sym-315463"></a>

## FPyMethodWithClosureDescrObject::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 311 · function

```
void FPyMethodWithClosureDescrObject::Free(FPyMethodWithClosureDescrObject * InSelf)
```

AST · строки 311–324

```
313 Вызывает PyObject_GC_UnTrack(InSelf)
315 Вызывает Py_XDECREF(InSelf->OwnerType)
316 Записывает в InSelf->OwnerType значение nullptr
318 Вызывает Py_XDECREF(InSelf->MethodName)
319 Записывает в InSelf->MethodName значение nullptr
321 Записывает в InSelf->MethodDef значение nullptr
323 Вызывает PyObject_GC_Del(InSelf)
```

<a id="sym-315464"></a>

## FPyMethodWithClosureDescrObject::GCTraverse

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 326 · function

```
int FPyMethodWithClosureDescrObject::GCTraverse(FPyMethodWithClosureDescrObject * InSelf,visitproc InVisit,void * InArg)
```

AST · строки 326–335

```
329 Объявляет — visitproc visit = InVisit;
330 Объявляет — void* arg = InArg;
332 Вызывает Py_VISIT(InSelf->OwnerType)
333 Вызывает Py_VISIT(InSelf->MethodName)
334 Возвращает 0
```

<a id="sym-315465"></a>

## FPyMethodWithClosureDescrObject::GCClear

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 337 · function

```
int FPyMethodWithClosureDescrObject::GCClear(FPyMethodWithClosureDescrObject * InSelf)
```

AST · строки 337–342

```
339 Вызывает Py_CLEAR(InSelf->OwnerType)
340 Вызывает Py_CLEAR(InSelf->MethodName)
341 Возвращает 0
```

<a id="sym-315466"></a>

## FPyMethodWithClosureDescrObject::Str

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 344 · function

```
PyObject * FPyMethodWithClosureDescrObject::Str(FPyMethodWithClosureDescrObject * InSelf)
```

AST · строки 344–347

```
346 Возвращает PyUnicode_FromFormat("<method '%s' of '%s' objects>", TCHAR_TO_UTF8(*GetMethodName(InSelf)), InSelf->OwnerType->tp_name)
```

<a id="sym-315467"></a>

## FPyMethodWithClosureDescrObject::GetMethodName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 349 · function

```
FString FPyMethodWithClosureDescrObject::GetMethodName(FPyMethodWithClosureDescrObject * InSelf)
```

AST · строки 349–361

```
351 Объявляет — FString Name;
352 Если (InSelf->MethodName)
354   Записывает в Name значение PyUtil::PyObjectToUEString(InSelf->MethodName)
356 Если (Name.IsEmpty())
358   Записывает в Name значение TEXT("?")
360 Возвращает Name
```

<a id="sym-315468"></a>

## InitializePyCFunctionWithClosureType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 364 · function

```
PyTypeObject InitializePyCFunctionWithClosureType()
```

AST с фрагментами · строки 364–501

```
366 Операция — struct FFuncs { static void Dealloc(FPyCFunctionWithClosureObject* InSelf) { FPyCFunctionWithClosureObject::Free(InSelf); } static int Traverse(FPyCFunctionWithClosureObject* InSelf, visitproc InVisit, void* InArg) { return FPyCFunctionWithClosureObject::GCTraverse(InSelf, InVisit, InArg); } static int Clear(FPyCFunctionWithClosureObject* InSelf) { return FPyCFunctionWithClosureObject::GCClear(InSelf); } static PyObject* Str(FPyCFunctionWithClosureObject* InSelf) { return FPyCFunctionWithClosureObject::Str(InSelf); } static PyObject* RichCmp(FPyCFunctionWithClosureObject* InSelf, PyObject* InOther, int InOp) { if (InOp != Py_EQ && InOp != Py_NE) { Py_INCREF(Py_NotImplemented); return Py_NotImplemented; } if (PyObject_IsInstance(InOther, (PyObject*)&PyCFunctionWithClosureType) != 1) { Py_INCREF(Py_NotImplemented); return Py_NotImplemented; } FPyCFunctionWithClosureObject* Other = (FPyCFunctionWithClosureObject*)InOther; bool bResult = InSelf->SelfArg == Other->SelfArg && InSelf->MethodDef->MethodCallback == Other->MethodDef->MethodCallback && InSelf->MethodDef->MethodClosure == Other->MethodDef->MethodClosure; if (InOp == Py_NE) { bResult = !bResult; } if (bResult) { Py_RETURN_TRUE; } Py_RETURN_FALSE; } static PyUtil::FPyHashType Hash(FPyCFunctionWithClosureObject* InSelf) { PyUtil::FPyHashType PyHash = InSelf->SelfArg ? (PyUtil::FPyHashType)PyObject_Hash(InSelf->SelfArg) : 0; if (PyHash == -1) { return -1; } PyHash = (PyUtil::FPyHashType)HashCombine((uint32)PyHash, GetTypeHash((void*)InSelf->MethodDef->MethodCallback)); if (InSelf->MethodDef->MethodClosure) { PyHash = (PyUtil::FPyHashType)HashCombine((uint32)PyHash, GetTypeHash(InSelf->MethodDef->MethodClosure)); } return PyHash != -1 ? PyHash : 0; } static PyObject* Call(FPyCFunctionWithClosureObject* InSelf, PyObject* InArgs, PyObject* InKwds) { return FPyMethodWithClosureDef::Call(InSelf->MethodDef, InSelf->SelfArg, InArgs, InKwds); } }
440 Операция — struct FGetSets { static PyObject* GetDoc(FPyCFunctionWithClosureObject* InSelf, void* InClosure) { if (InSelf->MethodDef->MethodDoc) { return PyUnicode_FromString(InSelf->MethodDef->MethodDoc); } Py_RETURN_NONE; } static PyObject* GetName(FPyCFunctionWithClosureObject* InSelf, void* InClosure) { return PyUnicode_FromString(InSelf->MethodDef->MethodName); } static PyObject* GetSelf(FPyCFunctionWithClosureObject* InSelf, void* InClosure) { PyObject* Self = InSelf->SelfArg ? InSelf->SelfArg : Py_None; Py_INCREF(Self); return Self; } }
465 Объявляет — static PyMemberDef PyMembers[] = { { PyCStrCast("__module__"), T_OBJECT, STRUCT_OFFSET(FPyCFunctionWithClosureObject, ModuleAttr), PY_WRITE_RESTRICTED, nullptr }, { nullptr, 0, 0, 0, nullptr } };
470 Объявляет — static PyGetSetDef PyGetSets[] = { { PyCStrCast("__doc__"), (getter)&FGetSets::GetDoc, nullptr, nullptr, nullptr }, { PyCStrCast("__name__"), (getter)&FGetSets::GetName, nullptr, nullptr, nullptr }, { PyCStrCast("__self__"), (getter)&FGetSets::GetSelf, nullptr, nullptr, nullptr }, { nullptr, nullptr, nullptr, nullptr, nullptr } };
477 Объявляет — PyTypeObject PyType = { PyVarObject_HEAD_INIT(nullptr, 0) "builtin_function_or_method_with_closure", /* tp_name */ sizeof(FPyCFunctionWithClosureObject), /* tp_basicsize */ };
483 Записывает в PyType.tp_base значение &PyCFunction_Type
485 Записывает в PyType.tp_dealloc значение (destructor)&FFuncs::Dealloc
486 Записывает в PyType.tp_traverse значение (traverseproc)&FFuncs::Traverse
487 Записывает в PyType.tp_clear значение (inquiry)&FFuncs::Clear
488 Записывает в PyType.tp_str значение (reprfunc)&FFuncs::Str
489 Записывает в PyType.tp_repr значение (reprfunc)&FFuncs::Str
490 Записывает в PyType.tp_richcompare значение (richcmpfunc)&FFuncs::RichCmp
491 Записывает в PyType.tp_hash значение (hashfunc)&FFuncs::Hash
492 Записывает в PyType.tp_call значение (ternaryfunc)&FFuncs::Call
493 Записывает в PyType.tp_getattro значение (getattrofunc)&PyObject_GenericGetAttr
495 Записывает в PyType.tp_flags значение Py_TPFLAGS_DEFAULT | Py_TPFLAGS_HAVE_GC
497 Записывает в PyType.tp_members значение PyMembers
498 Записывает в PyType.tp_getset значение PyGetSets
500 Возвращает PyType
```

<a id="sym-315469"></a>

## InitializePyCFunctionWithClosureType::FFuncs::Dealloc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 368 · function

```
void InitializePyCFunctionWithClosureType::FFuncs::Dealloc(FPyCFunctionWithClosureObject * InSelf)
```

Передаёт управление FPyCFunctionWithClosureObject::Free с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 368–371

```
370 Вызывает FPyCFunctionWithClosureObject::Free(InSelf)
```

<a id="sym-315470"></a>

## InitializePyCFunctionWithClosureType::FFuncs::Traverse

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 373 · function

```
int InitializePyCFunctionWithClosureType::FFuncs::Traverse(FPyCFunctionWithClosureObject * InSelf,visitproc InVisit,void * InArg)
```

Возвращает результат FPyCFunctionWithClosureObject::GCTraverse с аргументами InSelf, InVisit, InArg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–376

```
375 Возвращает FPyCFunctionWithClosureObject::GCTraverse(InSelf, InVisit, InArg)
```

<a id="sym-315471"></a>

## InitializePyCFunctionWithClosureType::FFuncs::Clear

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 378 · function

```
int InitializePyCFunctionWithClosureType::FFuncs::Clear(FPyCFunctionWithClosureObject * InSelf)
```

Возвращает результат FPyCFunctionWithClosureObject::GCClear с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–381

```
380 Возвращает FPyCFunctionWithClosureObject::GCClear(InSelf)
```

<a id="sym-315472"></a>

## InitializePyCFunctionWithClosureType::FFuncs::Str

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 383 · function

```
PyObject * InitializePyCFunctionWithClosureType::FFuncs::Str(FPyCFunctionWithClosureObject * InSelf)
```

Возвращает результат FPyCFunctionWithClosureObject::Str с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–386

```
385 Возвращает FPyCFunctionWithClosureObject::Str(InSelf)
```

<a id="sym-315473"></a>

## InitializePyCFunctionWithClosureType::FFuncs::RichCmp

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 388 · function

```
PyObject * InitializePyCFunctionWithClosureType::FFuncs::RichCmp(FPyCFunctionWithClosureObject * InSelf,PyObject * InOther,int InOp)
```

AST · строки 388–416

```
390 Если (InOp != Py_EQ && InOp != Py_NE)
392   Вызывает Py_INCREF(Py_NotImplemented)
393   Возвращает Py_NotImplemented
396 Если (PyObject_IsInstance(InOther, (PyObject*)&PyCFunctionWithClosureType) != 1)
398   Вызывает Py_INCREF(Py_NotImplemented)
399   Возвращает Py_NotImplemented
402 Объявляет — FPyCFunctionWithClosureObject* Other = (FPyCFunctionWithClosureObject*)InOther;
404 Объявляет — bool bResult = InSelf->SelfArg == Other->SelfArg && InSelf->MethodDef->MethodCallback == Other->MethodDef->MethodCallback && InSelf->MethodDef->MethodClosure == Other->MethodDef->MethodClosure;
405 Если (InOp == Py_NE)
407   Записывает в bResult значение !bResult
410 Если (bResult)
412   Операция — Py_RETURN_TRUE
415 Операция — Py_RETURN_FALSE
```

<a id="sym-315474"></a>

## InitializePyCFunctionWithClosureType::FFuncs::Hash

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 418 · function

```
PyUtil::FPyHashType InitializePyCFunctionWithClosureType::FFuncs::Hash(FPyCFunctionWithClosureObject * InSelf)
```

AST · строки 418–432

```
420 Объявляет — PyUtil::FPyHashType PyHash = InSelf->SelfArg ? (PyUtil::FPyHashType)PyObject_Hash(InSelf->SelfArg) : 0;
421 Если (PyHash == -1)
423   Возвращает -1
426 Записывает в PyHash значение (PyUtil::FPyHashType)HashCombine((uint32)PyHash, GetTypeHash((void*)InSelf->MethodDef->MethodCallback))
427 Если (InSelf->MethodDef->MethodClosure)
429   Записывает в PyHash значение (PyUtil::FPyHashType)HashCombine((uint32)PyHash, GetTypeHash(InSelf->MethodDef->MethodClosure))
431 Возвращает PyHash != -1 ? PyHash : 0
```

<a id="sym-315475"></a>

## InitializePyCFunctionWithClosureType::FFuncs::Call

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 434 · function

```
PyObject * InitializePyCFunctionWithClosureType::FFuncs::Call(FPyCFunctionWithClosureObject * InSelf,PyObject * InArgs,PyObject * InKwds)
```

Возвращает результат FPyMethodWithClosureDef::Call с аргументами InSelf->MethodDef, InSelf->SelfArg, InArgs, InKwds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 434–437

```
436 Возвращает FPyMethodWithClosureDef::Call(InSelf->MethodDef, InSelf->SelfArg, InArgs, InKwds)
```

<a id="sym-315476"></a>

## InitializePyCFunctionWithClosureType::FGetSets::GetDoc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 442 · function

```
PyObject * InitializePyCFunctionWithClosureType::FGetSets::GetDoc(FPyCFunctionWithClosureObject * InSelf,void * InClosure)
```

AST · строки 442–450

```
444 Если (InSelf->MethodDef->MethodDoc)
446   Возвращает PyUnicode_FromString(InSelf->MethodDef->MethodDoc)
449 Операция — Py_RETURN_NONE
```

<a id="sym-315477"></a>

## InitializePyCFunctionWithClosureType::FGetSets::GetName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 452 · function

```
PyObject * InitializePyCFunctionWithClosureType::FGetSets::GetName(FPyCFunctionWithClosureObject * InSelf,void * InClosure)
```

Возвращает результат PyUnicode_FromString с аргументами InSelf->MethodDef->MethodName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 452–455

```
454 Возвращает PyUnicode_FromString(InSelf->MethodDef->MethodName)
```

<a id="sym-315478"></a>

## InitializePyCFunctionWithClosureType::FGetSets::GetSelf

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 457 · function

```
PyObject * InitializePyCFunctionWithClosureType::FGetSets::GetSelf(FPyCFunctionWithClosureObject * InSelf,void * InClosure)
```

AST · строки 457–462

```
459 Объявляет — PyObject* Self = InSelf->SelfArg ? InSelf->SelfArg : Py_None;
460 Вызывает Py_INCREF(Self)
461 Возвращает Self
```

<a id="sym-315479"></a>

## InitializePyMethodWithClosureDescrTypeMembers

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 504 · function

```
void InitializePyMethodWithClosureDescrTypeMembers(PyTypeObject & PyType)
```

AST · строки 504–513

```
506 Объявляет — static PyMemberDef PyMembers[] = { { PyCStrCast("__objclass__"), T_OBJECT, STRUCT_OFFSET(FPyMethodWithClosureDescrObject, OwnerType), READONLY, nullptr }, { PyCStrCast("__name__"), T_OBJECT, STRUCT_OFFSET(FPyMethodWithClosureDescrObject, MethodName), READONLY, nullptr }, { nullptr, 0, 0, 0, nullptr } };
512 Записывает в PyType.tp_members значение PyMembers
```

<a id="sym-315480"></a>

## InitializePyMethodWithClosureDescrTypeGetSet

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 515 · function

```
void InitializePyMethodWithClosureDescrTypeGetSet(PyTypeObject & PyType)
```

AST · строки 515–536

```
517 Операция — struct FGetSets { static PyObject* GetDoc(FPyMethodWithClosureDescrObject* InSelf, void* InClosure) { if (InSelf->MethodDef->MethodDoc) { return PyUnicode_FromString(InSelf->MethodDef->MethodDoc); } Py_RETURN_NONE; } }
530 Объявляет — static PyGetSetDef PyGetSets[] = { { PyCStrCast("__doc__"), (getter)&FGetSets::GetDoc, nullptr, nullptr, nullptr }, { nullptr, nullptr, nullptr, nullptr, nullptr } };
535 Записывает в PyType.tp_getset значение PyGetSets
```

<a id="sym-315481"></a>

## InitializePyMethodWithClosureDescrTypeGetSet::FGetSets::GetDoc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 519 · function

```
PyObject * InitializePyMethodWithClosureDescrTypeGetSet::FGetSets::GetDoc(FPyMethodWithClosureDescrObject * InSelf,void * InClosure)
```

AST · строки 519–527

```
521 Если (InSelf->MethodDef->MethodDoc)
523   Возвращает PyUnicode_FromString(InSelf->MethodDef->MethodDoc)
526 Операция — Py_RETURN_NONE
```

<a id="sym-315482"></a>

## InitializePyMethodWithClosureDescrType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 538 · function

```
PyTypeObject InitializePyMethodWithClosureDescrType()
```

AST с фрагментами · строки 538–623

```
540 Операция — struct FFuncs { static void Dealloc(FPyMethodWithClosureDescrObject* InSelf) { FPyMethodWithClosureDescrObject::Free(InSelf); } static int Traverse(FPyMethodWithClosureDescrObject* InSelf, visitproc InVisit, void* InArg) { return FPyMethodWithClosureDescrObject::GCTraverse(InSelf, InVisit, InArg); } static int Clear(FPyMethodWithClosureDescrObject* InSelf) { return FPyMethodWithClosureDescrObject::GCClear(InSelf); } static PyObject* Str(FPyMethodWithClosureDescrObject* InSelf) { return FPyMethodWithClosureDescrObject::Str(InSelf); } static PyObject* Call(FPyMethodWithClosureDescrObject* InSelf, PyObject* InArgs, PyObject* InKwds) { check(PyTuple_Check(InArgs)); Py_ssize_t ArgCount = PyTuple_GET_SIZE(InArgs); if (ArgCount < 1) { PyErr_Format(PyExc_TypeError, "descriptor '%s' of '%s' object needs an argument", TCHAR_TO_UTF8(*FPyMethodWithClosureDescrObject::GetMethodName(InSelf)), InSelf->OwnerType->tp_name); return nullptr; } PyObject* Self = PyTuple_GET_ITEM(InArgs, 0); if (PyObject_IsSubclass((PyObject*)Py_TYPE(Self), (PyObject*)InSelf->OwnerType) != 1) { PyErr_Format(PyExc_TypeError, "descriptor '%s' requires a '%s' object but received a '%s'", TCHAR_TO_UTF8(*FPyMethodWithClosureDescrObject::GetMethodName(InSelf)), InSelf->OwnerType->tp_name, Self->ob_type->tp_name); return nullptr; } FPyObjectPtr Args = FPyObjectPtr::StealReference(PyTuple_GetSlice(InArgs, 1, ArgCount)); return FPyMethodWithClosureDef::Call(InSelf->MethodDef, Self, Args, InKwds); } static PyObject* DescrGet(FPyMethodWithClosureDescrObject* InSelf, PyObject* InObj, PyObject* InType) { if (!InObj) { Py_INCREF(InSelf); return (PyObject*)InSelf; } if (!PyObject_TypeCheck(InObj, InSelf->OwnerType)) { PyErr_Format(PyExc_TypeError, "descriptor '%s' for '%s' objects doesn't apply to '%s' object", TCHAR_TO_UTF8(*FPyMethodWithClosureDescrObject::GetMethodName(InSelf)), InSelf->OwnerType->tp_name, InObj->ob_type->tp_name); return nullptr; } return (PyObject*)FPyCFunctionWithClosureObject::New(InSelf->MethodDef, InObj, nullptr); } }
602 Объявляет — PyTypeObject PyType = { PyVarObject_HEAD_INIT(nullptr, 0) "methodwithclosure_descriptor", /* tp_name */ sizeof(FPyMethodWithClosureDescrObject), /* tp_basicsize */ };
608 Записывает в PyType.tp_dealloc значение (destructor)&FFuncs::Dealloc
609 Записывает в PyType.tp_traverse значение (traverseproc)&FFuncs::Traverse
610 Записывает в PyType.tp_clear значение (inquiry)&FFuncs::Clear
611 Записывает в PyType.tp_str значение (reprfunc)&FFuncs::Str
612 Записывает в PyType.tp_repr значение (reprfunc)&FFuncs::Str
613 Записывает в PyType.tp_call значение (ternaryfunc)&FFuncs::Call
614 Записывает в PyType.tp_descr_get значение (descrgetfunc)&FFuncs::DescrGet
615 Записывает в PyType.tp_getattro значение (getattrofunc)&PyObject_GenericGetAttr
617 Записывает в PyType.tp_flags значение Py_TPFLAGS_DEFAULT | Py_TPFLAGS_HAVE_GC
619 Вызывает InitializePyMethodWithClosureDescrTypeMembers(PyType)
620 Вызывает InitializePyMethodWithClosureDescrTypeGetSet(PyType)
622 Возвращает PyType
```

<a id="sym-315483"></a>

## InitializePyMethodWithClosureDescrType::FFuncs::Dealloc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 542 · function

```
void InitializePyMethodWithClosureDescrType::FFuncs::Dealloc(FPyMethodWithClosureDescrObject * InSelf)
```

Передаёт управление FPyMethodWithClosureDescrObject::Free с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 542–545

```
544 Вызывает FPyMethodWithClosureDescrObject::Free(InSelf)
```

<a id="sym-315484"></a>

## InitializePyMethodWithClosureDescrType::FFuncs::Traverse

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 547 · function

```
int InitializePyMethodWithClosureDescrType::FFuncs::Traverse(FPyMethodWithClosureDescrObject * InSelf,visitproc InVisit,void * InArg)
```

Возвращает результат FPyMethodWithClosureDescrObject::GCTraverse с аргументами InSelf, InVisit, InArg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 547–550

```
549 Возвращает FPyMethodWithClosureDescrObject::GCTraverse(InSelf, InVisit, InArg)
```

<a id="sym-315485"></a>

## InitializePyMethodWithClosureDescrType::FFuncs::Clear

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 552 · function

```
int InitializePyMethodWithClosureDescrType::FFuncs::Clear(FPyMethodWithClosureDescrObject * InSelf)
```

Возвращает результат FPyMethodWithClosureDescrObject::GCClear с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 552–555

```
554 Возвращает FPyMethodWithClosureDescrObject::GCClear(InSelf)
```

<a id="sym-315486"></a>

## InitializePyMethodWithClosureDescrType::FFuncs::Str

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 557 · function

```
PyObject * InitializePyMethodWithClosureDescrType::FFuncs::Str(FPyMethodWithClosureDescrObject * InSelf)
```

Возвращает результат FPyMethodWithClosureDescrObject::Str с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 557–560

```
559 Возвращает FPyMethodWithClosureDescrObject::Str(InSelf)
```

<a id="sym-315487"></a>

## InitializePyMethodWithClosureDescrType::FFuncs::Call

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 562 · function

```
PyObject * InitializePyMethodWithClosureDescrType::FFuncs::Call(FPyMethodWithClosureDescrObject * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 562–582

```
564 Вызывает check(PyTuple_Check(InArgs))
566 Объявляет — Py_ssize_t ArgCount = PyTuple_GET_SIZE(InArgs);
567 Если (ArgCount < 1)
569   Вызывает PyErr_Format(PyExc_TypeError, "descriptor '%s' of '%s' object needs an argument", TCHAR_TO_UTF8(*FPyMethodWithClosureDescrObject::GetMethodName(InSelf)), InSelf->OwnerType->tp_name)
570   Возвращает nullptr
573 Объявляет — PyObject* Self = PyTuple_GET_ITEM(InArgs, 0);
574 Если (PyObject_IsSubclass((PyObject*)Py_TYPE(Self), (PyObject*)InSelf->OwnerType) != 1)
576   Вызывает PyErr_Format(PyExc_TypeError, "descriptor '%s' requires a '%s' object but received a '%s'", TCHAR_TO_UTF8(*FPyMethodWithClosureDescrObject::GetMethodName(InSelf)), InSelf->OwnerType->tp_name, Self->ob_type->tp_name)
577   Возвращает nullptr
580 Объявляет — FPyObjectPtr Args = FPyObjectPtr::StealReference(PyTuple_GetSlice(InArgs, 1, ArgCount));
581 Возвращает FPyMethodWithClosureDef::Call(InSelf->MethodDef, Self, Args, InKwds)
```

<a id="sym-315488"></a>

## InitializePyMethodWithClosureDescrType::FFuncs::DescrGet

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 584 · function

```
PyObject * InitializePyMethodWithClosureDescrType::FFuncs::DescrGet(FPyMethodWithClosureDescrObject * InSelf,PyObject * InObj,PyObject * InType)
```

AST · строки 584–599

```
586 Если (!InObj)
588   Вызывает Py_INCREF(InSelf)
589   Возвращает (PyObject*)InSelf
592 Если (!PyObject_TypeCheck(InObj, InSelf->OwnerType))
594   Вызывает PyErr_Format(PyExc_TypeError, "descriptor '%s' for '%s' objects doesn't apply to '%s' object", TCHAR_TO_UTF8(*FPyMethodWithClosureDescrObject::GetMethodName(InSelf)), InSelf->OwnerType->tp_name, InObj->ob_type->tp_name)
595   Возвращает nullptr
598 Возвращает (PyObject*)FPyCFunctionWithClosureObject::New(InSelf->MethodDef, InObj, nullptr)
```

<a id="sym-315489"></a>

## InitializePyClassMethodWithClosureDescrType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 625 · function

```
PyTypeObject InitializePyClassMethodWithClosureDescrType()
```

AST с фрагментами · строки 625–728

```
627 Операция — struct FFuncs { static void Dealloc(FPyMethodWithClosureDescrObject* InSelf) { FPyMethodWithClosureDescrObject::Free(InSelf); } static int Traverse(FPyMethodWithClosureDescrObject* InSelf, visitproc InVisit, void* InArg) { return FPyMethodWithClosureDescrObject::GCTraverse(InSelf, InVisit, InArg); } static int Clear(FPyMethodWithClosureDescrObject* InSelf) { return FPyMethodWithClosureDescrObject::GCClear(InSelf); } static PyObject* Str(FPyMethodWithClosureDescrObject* InSelf) { return FPyMethodWithClosureDescrObject::Str(InSelf); } static PyObject* Call(FPyMethodWithClosureDescrObject* InSelf, PyObject* InArgs, PyObject* InKwds) { check(PyTuple_Check(InArgs)); Py_ssize_t ArgCount = PyTuple_GET_SIZE(InArgs); if (ArgCount < 1) { PyErr_Format(PyExc_TypeError, "descriptor '%s' of '%s' object needs an argument", TCHAR_TO_UTF8(*FPyMethodWithClosureDescrObject::GetMethodName(InSelf)), InSelf->OwnerType->tp_name); return nullptr; } PyObject* Self = PyTuple_GET_ITEM(InArgs, 0); if (!PyType_Check(Self)) { PyErr_Format(PyExc_TypeError, "descriptor '%s' requires a type but received a '%s'", TCHAR_TO_UTF8(*FPyMethodWithClosureDescrObject::GetMethodName(InSelf)), Self->ob_type->tp_name); return nullptr; } if (!PyType_IsSubtype((PyTypeObject*)Self, InSelf->OwnerType)) { PyErr_Format(PyExc_TypeError, "descriptor '%s' requires a subtype of '%s' but received '%s", TCHAR_TO_UTF8(*FPyMethodWithClosureDescrObject::GetMethodName(InSelf)), InSelf->OwnerType->tp_name, Self->ob_type->tp_name); return nullptr; } FPyObjectPtr Args = FPyObjectPtr::StealReference(PyTuple_GetSlice(InArgs, 1, ArgCount)); return FPyMethodWithClosureDef::Call(InSelf->MethodDef, Self, Args, InKwds); } static PyObject* DescrGet(FPyMethodWithClosureDescrObject* InSelf, PyObject* InObj, PyObject* InType) { PyObject* Type = InType; if (!Type && InObj) { Type = (PyObject*)InObj->ob_type; } if (!Type) { PyErr_Format(PyExc_TypeError, "descriptor '%s' for type '%s' needs either an object or a type", TCHAR_TO_UTF8(*FPyMethodWithClosureDescrObject::GetMethodName(InSelf)), InSelf->OwnerType->tp_name); return nullptr; } if (!PyType_Check(Type)) { PyErr_Format(PyExc_TypeError, "descriptor '%s' for type '%s' needs a type, not a '%s' as arg 2", TCHAR_TO_UTF8(*FPyMethodWithClosureDescrObject::GetMethodName(InSelf)), InSelf->OwnerType->tp_name, Type->ob_type->tp_name); return nullptr; } if (!PyType_IsSubtype((PyTypeObject*)Type, InSelf->OwnerType)) { PyErr_Format(PyExc_TypeError, "descriptor '%s' for type '%s' doesn't apply to type '%s'", TCHAR_TO_UTF8(*FPyMethodWithClosureDescrObject::GetMethodName(InSelf)), InSelf->OwnerType->tp_name, ((PyTypeObject*)Type)->tp_name); return nullptr; } return (PyObject*)FPyCFunctionWithClosureObject::New(InSelf->MethodDef, Type, nullptr); } }
707 Объявляет — PyTypeObject PyType = { PyVarObject_HEAD_INIT(nullptr, 0) "classmethodwithclosure_descriptor", /* tp_name */ sizeof(FPyMethodWithClosureDescrObject), /* tp_basicsize */ };
713 Записывает в PyType.tp_dealloc значение (destructor)&FFuncs::Dealloc
714 Записывает в PyType.tp_traverse значение (traverseproc)&FFuncs::Traverse
715 Записывает в PyType.tp_clear значение (inquiry)&FFuncs::Clear
716 Записывает в PyType.tp_str значение (reprfunc)&FFuncs::Str
717 Записывает в PyType.tp_repr значение (reprfunc)&FFuncs::Str
718 Записывает в PyType.tp_call значение (ternaryfunc)&FFuncs::Call
719 Записывает в PyType.tp_descr_get значение (descrgetfunc)&FFuncs::DescrGet
720 Записывает в PyType.tp_getattro значение (getattrofunc)&PyObject_GenericGetAttr
722 Записывает в PyType.tp_flags значение Py_TPFLAGS_DEFAULT | Py_TPFLAGS_HAVE_GC
724 Вызывает InitializePyMethodWithClosureDescrTypeMembers(PyType)
725 Вызывает InitializePyMethodWithClosureDescrTypeGetSet(PyType)
727 Возвращает PyType
```

<a id="sym-315490"></a>

## InitializePyClassMethodWithClosureDescrType::FFuncs::Dealloc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 629 · function

```
void InitializePyClassMethodWithClosureDescrType::FFuncs::Dealloc(FPyMethodWithClosureDescrObject * InSelf)
```

Передаёт управление FPyMethodWithClosureDescrObject::Free с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 629–632

```
631 Вызывает FPyMethodWithClosureDescrObject::Free(InSelf)
```

<a id="sym-315491"></a>

## InitializePyClassMethodWithClosureDescrType::FFuncs::Traverse

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 634 · function

```
int InitializePyClassMethodWithClosureDescrType::FFuncs::Traverse(FPyMethodWithClosureDescrObject * InSelf,visitproc InVisit,void * InArg)
```

Возвращает результат FPyMethodWithClosureDescrObject::GCTraverse с аргументами InSelf, InVisit, InArg. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 634–637

```
636 Возвращает FPyMethodWithClosureDescrObject::GCTraverse(InSelf, InVisit, InArg)
```

<a id="sym-315492"></a>

## InitializePyClassMethodWithClosureDescrType::FFuncs::Clear

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 639 · function

```
int InitializePyClassMethodWithClosureDescrType::FFuncs::Clear(FPyMethodWithClosureDescrObject * InSelf)
```

Возвращает результат FPyMethodWithClosureDescrObject::GCClear с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 639–642

```
641 Возвращает FPyMethodWithClosureDescrObject::GCClear(InSelf)
```

<a id="sym-315493"></a>

## InitializePyClassMethodWithClosureDescrType::FFuncs::Str

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 644 · function

```
PyObject * InitializePyClassMethodWithClosureDescrType::FFuncs::Str(FPyMethodWithClosureDescrObject * InSelf)
```

Возвращает результат FPyMethodWithClosureDescrObject::Str с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 644–647

```
646 Возвращает FPyMethodWithClosureDescrObject::Str(InSelf)
```

<a id="sym-315494"></a>

## InitializePyClassMethodWithClosureDescrType::FFuncs::Call

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 649 · function

```
PyObject * InitializePyClassMethodWithClosureDescrType::FFuncs::Call(FPyMethodWithClosureDescrObject * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 649–675

```
651 Вызывает check(PyTuple_Check(InArgs))
653 Объявляет — Py_ssize_t ArgCount = PyTuple_GET_SIZE(InArgs);
654 Если (ArgCount < 1)
656   Вызывает PyErr_Format(PyExc_TypeError, "descriptor '%s' of '%s' object needs an argument", TCHAR_TO_UTF8(*FPyMethodWithClosureDescrObject::GetMethodName(InSelf)), InSelf->OwnerType->tp_name)
657   Возвращает nullptr
660 Объявляет — PyObject* Self = PyTuple_GET_ITEM(InArgs, 0);
661 Если (!PyType_Check(Self))
663   Вызывает PyErr_Format(PyExc_TypeError, "descriptor '%s' requires a type but received a '%s'", TCHAR_TO_UTF8(*FPyMethodWithClosureDescrObject::GetMethodName(InSelf)), Self->ob_type->tp_name)
664   Возвращает nullptr
667 Если (!PyType_IsSubtype((PyTypeObject*)Self, InSelf->OwnerType))
669   Вызывает PyErr_Format(PyExc_TypeError, "descriptor '%s' requires a subtype of '%s' but received '%s", TCHAR_TO_UTF8(*FPyMethodWithClosureDescrObject::GetMethodName(InSelf)), InSelf->OwnerType->tp_name, Self->ob_type->tp_name)
670   Возвращает nullptr
673 Объявляет — FPyObjectPtr Args = FPyObjectPtr::StealReference(PyTuple_GetSlice(InArgs, 1, ArgCount));
674 Возвращает FPyMethodWithClosureDef::Call(InSelf->MethodDef, Self, Args, InKwds)
```

<a id="sym-315495"></a>

## InitializePyClassMethodWithClosureDescrType::FFuncs::DescrGet

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.cpp, строка 677 · function

```
PyObject * InitializePyClassMethodWithClosureDescrType::FFuncs::DescrGet(FPyMethodWithClosureDescrObject * InSelf,PyObject * InObj,PyObject * InType)
```

AST · строки 677–704

```
679 Объявляет — PyObject* Type = InType;
680 Если (!Type && InObj)
682   Записывает в Type значение (PyObject*)InObj->ob_type
685 Если (!Type)
687   Вызывает PyErr_Format(PyExc_TypeError, "descriptor '%s' for type '%s' needs either an object or a type", TCHAR_TO_UTF8(*FPyMethodWithClosureDescrObject::GetMethodName(InSelf)), InSelf->OwnerType->tp_name)
688   Возвращает nullptr
691 Если (!PyType_Check(Type))
693   Вызывает PyErr_Format(PyExc_TypeError, "descriptor '%s' for type '%s' needs a type, not a '%s' as arg 2", TCHAR_TO_UTF8(*FPyMethodWithClosureDescrObject::GetMethodName(InSelf)), InSelf->OwnerType->tp_name, Type->ob_type->tp_name)
694   Возвращает nullptr
697 Если (!PyType_IsSubtype((PyTypeObject*)Type, InSelf->OwnerType))
699   Вызывает PyErr_Format(PyExc_TypeError, "descriptor '%s' for type '%s' doesn't apply to type '%s'", TCHAR_TO_UTF8(*FPyMethodWithClosureDescrObject::GetMethodName(InSelf)), InSelf->OwnerType->tp_name, ((PyTypeObject*)Type)->tp_name)
700   Возвращает nullptr
703 Возвращает (PyObject*)FPyCFunctionWithClosureObject::New(InSelf->MethodDef, Type, nullptr)
```

<a id="sym-315496"></a>

## InitializePyMethodWithClosure

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.h, строка 20 · prototype

```
bool InitializePyMethodWithClosure()
```

[Разбор связанной реализации](symbols-0316.md#sym-315449)

Комментарий исходника

```
Initialize the PyMethodWithClosure types
```

<a id="sym-315497"></a>

## ShutdownPyMethodWithClosure

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.h, строка 23 · prototype

```
void ShutdownPyMethodWithClosure()
```

[Разбор связанной реализации](symbols-0316.md#sym-315450)

Комментарий исходника

```
Shutdown the PyMethodWithClosure types
```

<a id="sym-315498"></a>

## FPyMethodWithClosureDef::AddMethod

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.h, строка 52 · prototype

```
bool FPyMethodWithClosureDef::AddMethod(FPyMethodWithClosureDef * InMethod,PyTypeObject * InType)
```

[Разбор связанной реализации](symbols-0316.md#sym-315451)

Комментарий исходника

```
Add a singular method to the given type
```

<a id="sym-315499"></a>

## FPyMethodWithClosureDef::AddMethods

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.h, строка 55 · prototype

```
bool FPyMethodWithClosureDef::AddMethods(FPyMethodWithClosureDef * InMethods,PyTypeObject * InType)
```

[Разбор связанной реализации](symbols-0316.md#sym-315452)

Комментарий исходника

```
Add the given null-terminated table of methods to the given type
```

<a id="sym-315500"></a>

## FPyMethodWithClosureDef::NewMethodDescriptor

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.h, строка 58 · prototype

```
PyObject * FPyMethodWithClosureDef::NewMethodDescriptor(PyTypeObject * InType,FPyMethodWithClosureDef * InDef)
```

[Разбор связанной реализации](symbols-0316.md#sym-315453)

Комментарий исходника

```
Create a method descriptor for the given definition
```

<a id="sym-315501"></a>

## FPyMethodWithClosureDef::Call

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.h, строка 61 · prototype

```
PyObject * FPyMethodWithClosureDef::Call(FPyMethodWithClosureDef * InDef,PyObject * InSelf,PyObject * InArgs,PyObject * InKwds)
```

[Разбор связанной реализации](symbols-0316.md#sym-315454)

Комментарий исходника

```
Call the method with the given self and arguments
```

<a id="sym-315502"></a>

## FPyCFunctionWithClosureObject::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.h, строка 80 · prototype

```
FPyCFunctionWithClosureObject * FPyCFunctionWithClosureObject::New(FPyMethodWithClosureDef * InMethod,PyObject * InSelf,PyObject * InModule)
```

[Разбор связанной реализации](symbols-0316.md#sym-315455)

Комментарий исходника

```
New this instance
```

<a id="sym-315503"></a>

## FPyCFunctionWithClosureObject::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.h, строка 83 · prototype

```
void FPyCFunctionWithClosureObject::Free(FPyCFunctionWithClosureObject * InSelf)
```

[Разбор связанной реализации](symbols-0316.md#sym-315456)

Комментарий исходника

```
Free this instance
```

<a id="sym-315504"></a>

## FPyCFunctionWithClosureObject::GCTraverse

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.h, строка 86 · prototype

```
int FPyCFunctionWithClosureObject::GCTraverse(FPyCFunctionWithClosureObject * InSelf,visitproc InVisit,void * InArg)
```

[Разбор связанной реализации](symbols-0316.md#sym-315457)

Комментарий исходника

```
Handle a Python GC traverse
```

<a id="sym-315505"></a>

## FPyCFunctionWithClosureObject::GCClear

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.h, строка 89 · prototype

```
int FPyCFunctionWithClosureObject::GCClear(FPyCFunctionWithClosureObject * InSelf)
```

[Разбор связанной реализации](symbols-0316.md#sym-315458)

Комментарий исходника

```
Handle a Python GC clear
```

<a id="sym-315506"></a>

## FPyCFunctionWithClosureObject::Str

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.h, строка 92 · prototype

```
PyObject * FPyCFunctionWithClosureObject::Str(FPyCFunctionWithClosureObject * InSelf)
```

[Разбор связанной реализации](symbols-0316.md#sym-315459)

Комментарий исходника

```
Get a string representing this instance
```

<a id="sym-315507"></a>

## FPyMethodWithClosureDescrObject::NewMethod

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.h, строка 111 · prototype

```
FPyMethodWithClosureDescrObject * FPyMethodWithClosureDescrObject::NewMethod(PyTypeObject * InType,FPyMethodWithClosureDef * InMethod)
```

[Разбор связанной реализации](symbols-0316.md#sym-315460)

Комментарий исходника

```
New a method
```

<a id="sym-315508"></a>

## FPyMethodWithClosureDescrObject::NewClassMethod

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.h, строка 114 · prototype

```
FPyMethodWithClosureDescrObject * FPyMethodWithClosureDescrObject::NewClassMethod(PyTypeObject * InType,FPyMethodWithClosureDef * InMethod)
```

[Разбор связанной реализации](symbols-0316.md#sym-315461)

Комментарий исходника

```
New a class method
```

<a id="sym-315509"></a>

## FPyMethodWithClosureDescrObject::NewImpl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.h, строка 117 · prototype

```
FPyMethodWithClosureDescrObject * FPyMethodWithClosureDescrObject::NewImpl(PyTypeObject * InDescrType,PyTypeObject * InType,FPyMethodWithClosureDef * InMethod)
```

[Разбор связанной реализации](symbols-0316.md#sym-315462)

Комментарий исходника

```
New this instance
```

<a id="sym-315510"></a>

## FPyMethodWithClosureDescrObject::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.h, строка 120 · prototype

```
void FPyMethodWithClosureDescrObject::Free(FPyMethodWithClosureDescrObject * InSelf)
```

[Разбор связанной реализации](symbols-0316.md#sym-315463)

Комментарий исходника

```
Free this instance
```

<a id="sym-315511"></a>

## FPyMethodWithClosureDescrObject::GCTraverse

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.h, строка 123 · prototype

```
int FPyMethodWithClosureDescrObject::GCTraverse(FPyMethodWithClosureDescrObject * InSelf,visitproc InVisit,void * InArg)
```

[Разбор связанной реализации](symbols-0316.md#sym-315464)

Комментарий исходника

```
Handle a Python GC traverse
```

<a id="sym-315512"></a>

## FPyMethodWithClosureDescrObject::GCClear

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.h, строка 126 · prototype

```
int FPyMethodWithClosureDescrObject::GCClear(FPyMethodWithClosureDescrObject * InSelf)
```

[Разбор связанной реализации](symbols-0316.md#sym-315465)

Комментарий исходника

```
Handle a Python GC clear
```

<a id="sym-315513"></a>

## FPyMethodWithClosureDescrObject::Str

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.h, строка 129 · prototype

```
PyObject * FPyMethodWithClosureDescrObject::Str(FPyMethodWithClosureDescrObject * InSelf)
```

[Разбор связанной реализации](symbols-0316.md#sym-315466)

Комментарий исходника

```
Get a string representing this instance
```

<a id="sym-315514"></a>

## FPyMethodWithClosureDescrObject::GetMethodName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyMethodWithClosure.h, строка 132 · prototype

```
FString FPyMethodWithClosureDescrObject::GetMethodName(FPyMethodWithClosureDescrObject * InSelf)
```

[Разбор связанной реализации](symbols-0316.md#sym-315467)

Комментарий исходника

```
Safely get the name of the method (if known)
```

<a id="sym-315515"></a>

## FPyDeleteUnreferencedFilesVisitor::ReferenceFile

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyOnlineDocsWriter.cpp, строка 19 · function

```
void FPyDeleteUnreferencedFilesVisitor::ReferenceFile(const FString & InFilename)
```

AST · строки 19–22

```
21 Вызывает ReferencedFiles.Add(FPaths::ConvertRelativePathToFull(InFilename))
```

<a id="sym-315516"></a>

## FPyDeleteUnreferencedFilesVisitor::IsReferencedFile

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyOnlineDocsWriter.cpp, строка 24 · function

```
bool FPyDeleteUnreferencedFilesVisitor::IsReferencedFile(const FString & InFilename) const
```

AST · строки 24–27

```
26 Возвращает ReferencedFiles.Contains(FPaths::ConvertRelativePathToFull(InFilename))
```

<a id="sym-315517"></a>

## FPyDeleteUnreferencedFilesVisitor::Visit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyOnlineDocsWriter.cpp, строка 29 · function

```
bool FPyDeleteUnreferencedFilesVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 29–37

```
31 Если (!bIsDirectory && !IsReferencedFile(FilenameOrDirectory))
33   Вызывает IFileManager::Get().Delete(FilenameOrDirectory, false, true, true)
36 Возвращает true
```

<a id="sym-315518"></a>

## FPyOnlineDocsModule::AccumulateFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyOnlineDocsWriter.cpp, строка 45 · function

```
void FPyOnlineDocsModule::AccumulateFunction(const TCHAR * InFunctionName)
```

Передаёт управление FunctionNames.Add с аргументами InFunctionName. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает FunctionNames.Add(InFunctionName)
```

<a id="sym-315519"></a>

## FPyOnlineDocsSection::AccumulateClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyOnlineDocsWriter.cpp, строка 51 · function

```
void FPyOnlineDocsSection::AccumulateClass(const TCHAR * InTypeName)
```

Передаёт управление TypeNames.Add с аргументами InTypeName. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает TypeNames.Add(InTypeName)
```

<a id="sym-315520"></a>

## FPyOnlineDocsWriter::CreateModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyOnlineDocsWriter.cpp, строка 57 · function

```
TSharedRef<FPyOnlineDocsModule> FPyOnlineDocsWriter::CreateModule(const FString & InModuleName)
```

AST · строки 57–60

```
59 Возвращает Modules.Add_GetRef(MakeShared<FPyOnlineDocsModule>(InModuleName))
```

<a id="sym-315521"></a>

## FPyOnlineDocsWriter::CreateSection

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyOnlineDocsWriter.cpp, строка 62 · function

```
TSharedRef<FPyOnlineDocsSection> FPyOnlineDocsWriter::CreateSection(const FString & InSectionName)
```

AST · строки 62–65

```
64 Возвращает Sections.Add_GetRef(MakeShared<FPyOnlineDocsSection>(InSectionName))
```

<a id="sym-315522"></a>

## FPyOnlineDocsWriter::GetSphinxDocsPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyOnlineDocsWriter.cpp, строка 67 · function

```
FString FPyOnlineDocsWriter::GetSphinxDocsPath() const
```

AST · строки 67–70

```
69 Возвращает FPaths::ConvertRelativePathToFull(FPaths::EnginePluginsDir()) / TEXT("Experimental/PythonScriptPlugin/SphinxDocs")
```

<a id="sym-315523"></a>

## FPyOnlineDocsWriter::GetSourcePath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyOnlineDocsWriter.cpp, строка 72 · function

```
FString FPyOnlineDocsWriter::GetSourcePath() const
```

AST · строки 72–75

```
74 Возвращает GetSphinxDocsPath() / TEXT("source")
```

<a id="sym-315524"></a>

## FPyOnlineDocsWriter::GetBuildPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyOnlineDocsWriter.cpp, строка 77 · function

```
FString FPyOnlineDocsWriter::GetBuildPath() const
```

AST · строки 77–80

```
79 Возвращает GetSphinxDocsPath() / TEXT("build")
```

<a id="sym-315525"></a>

## FPyOnlineDocsWriter::GetTemplatePath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyOnlineDocsWriter.cpp, строка 82 · function

```
FString FPyOnlineDocsWriter::GetTemplatePath() const
```

AST · строки 82–85

```
84 Возвращает GetSourcePath() / TEXT("_templates")
```

<a id="sym-315526"></a>

## FPyOnlineDocsWriter::GenerateConfigFile

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyOnlineDocsWriter.cpp, строка 87 · function

```
void FPyOnlineDocsWriter::GenerateConfigFile()
```

AST с фрагментами · строки 87–108

```
90 Объявляет — const FString ConfigTemplatePath = GetTemplatePath() / TEXT("conf.py");
91 Объявляет — FString ConfigTemplate;
92 Если (!FFileHelper::LoadFileToString(ConfigTemplate, *ConfigTemplatePath))
94   Вызывает UE_LOGF(LogPython, Warning, "Documentation generation template file '%ls' failed to load!", *ConfigTemplatePath)
95   Завершает вызов без значения
99 Объявляет — FString ConfigText = ConfigTemplate;
100 Вызывает ConfigText.ReplaceInline(TEXT("{{Version}}"), VERSION_STRINGIFY(ENGINE_MAJOR_VERSION) TEXT(".") VERSION_STRINGIFY(ENGINE_MINOR_VERSION), ESearchCase::CaseSensitive)
103 Объявляет — const FString ConfigPath = GetSourcePath() / TEXT("conf.py");
104 Если (!PyGenUtil::SaveGeneratedTextFile(*ConfigPath, ConfigText))
106   Вызывает UE_LOGF(LogPython, Warning, "Documentation generation file '%ls' failed to write!", *ConfigPath)
```

<a id="sym-315527"></a>

## FPyOnlineDocsWriter::GenerateIndexFile

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyOnlineDocsWriter.cpp, строка 110 · function

```
void FPyOnlineDocsWriter::GenerateIndexFile()
```

AST с фрагментами · строки 110–194

```
113 Объявляет — const FString IndexTemplatePath = GetTemplatePath() / TEXT("index.rst");
114 Объявляет — FString IndexTemplate;
115 Если (!FFileHelper::LoadFileToString(IndexTemplate, *IndexTemplatePath))
117   Вызывает UE_LOGF(LogPython, Warning, "Documentation generation template file '%ls' failed to load!", *IndexTemplatePath)
118   Завершает вызов без значения
122 Перебор — for (const TSharedRef<FPyOnlineDocsModule>& Module : Modules)
124   Вызывает Module->FunctionNames.StableSort()
128 Перебор — for (const TSharedRef<FPyOnlineDocsSection>& Section : Sections)
130   Вызывает Section->TypeNames.StableSort()
133 Объявляет — FString SectionList;
134 Объявляет — FString TableOfContents;
137 Если (Modules.Num() > 0)
139   Обновляет SectionList операцией += с TEXT("* :ref:`Modules`")
139   Операция — LINE_TERMINATOR
141   Обновляет TableOfContents операцией += с TEXT(".. _Modules:")
142   Объявляет — LINE_TERMINATOR TEXT(".. toctree::")
143   Объявляет — LINE_TERMINATOR TEXT("    :maxdepth: 1")
144   Объявляет — LINE_TERMINATOR TEXT("    :caption: Modules")
145   Объявляет — LINE_TERMINATOR LINE_TERMINATOR;
147   Перебор — for (const TSharedRef<FPyOnlineDocsModule>& Module : Modules)
149     Обновляет TableOfContents операцией += с FString::Printf(TEXT("    module/%s") LINE_TERMINATOR, *Module->Name)
154 Перебор — for (const TSharedRef<FPyOnlineDocsSection>& Section : Sections)
156   Объявляет — FString SectionRef(Section->Name);
157   Вызывает SectionRef.ReplaceInline(TEXT(" "), TEXT("-"))
159   Обновляет SectionList операцией += с TEXT("* :ref:`")
160   Обновляет SectionList операцией += с SectionRef
161   Обновляет SectionList операцией += TEXT("`") с LINE_TERMINATOR
163   Обновляет TableOfContents операцией += с LINE_TERMINATOR TEXT(".. _")
166   Обновляет TableOfContents операцией += с SectionRef
167   Обновляет TableOfContents операцией += с TEXT(":")
168   Объявляет — LINE_TERMINATOR TEXT(".. toctree::")
169   Объявляет — LINE_TERMINATOR TEXT("    :maxdepth: 1")
170   Объявляет — LINE_TERMINATOR TEXT("    :caption: ");
172   Обновляет TableOfContents операцией += с Section->Name
173   Обновляет TableOfContents операцией += с LINE_TERMINATOR LINE_TERMINATOR
175   Перебор — for (const FString& TypeName : Section->TypeNames)
177     Обновляет TableOfContents операцией += с FString::Printf(TEXT("    class/%s") LINE_TERMINATOR, *TypeName)
182 Объявляет — FString IndexText = IndexTemplate;
183 Вызывает IndexText.ReplaceInline(TEXT("{{SectionList}}"), *SectionList, ESearchCase::CaseSensitive)
186 Вызывает IndexText.ReplaceInline(TEXT("{{TableOfContents}}"), *TableOfContents, ESearchCase::CaseSensitive)
189 Объявляет — const FString IndexPath = GetSourcePath() / TEXT("index.rst");
190 Если (!PyGenUtil::SaveGeneratedTextFile(*IndexPath, IndexText))
192   Вызывает UE_LOGF(LogPython, Warning, "Documentation generation file '%ls' failed to write!", *IndexPath)
```

<a id="sym-315528"></a>

## FPyOnlineDocsWriter::GenerateModuleFiles

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyOnlineDocsWriter.cpp, строка 196 · function

```
void FPyOnlineDocsWriter::GenerateModuleFiles()
```

AST с фрагментами · строки 196–240

```
199 Объявляет — const FString ModuleTemplatePath = GetTemplatePath() / TEXT("Module.rst");
200 Объявляет — FString ModuleTemplate;
201 Если (!FFileHelper::LoadFileToString(ModuleTemplate, *ModuleTemplatePath))
203   Вызывает UE_LOGF(LogPython, Warning, "Documentation generation template file '%ls' failed to load!", *ModuleTemplatePath)
204   Завершает вызов без значения
208 Объявляет — FPyDeleteUnreferencedFilesVisitor DeleteUnreferencedFilesVisitor;
211 Объявляет — const FString ModuleSourcePath = GetSourcePath() / TEXT("module");
212 Перебор — for (const TSharedRef<FPyOnlineDocsModule>& Module : Modules)
214   Объявляет — FString ModuleFunctions;
215   Перебор — for (const FString& FunctionName : Module->FunctionNames)
217     Обновляет ModuleFunctions операцией += с FString::Printf(TEXT(".. autofunction:: unreal.%s") LINE_TERMINATOR, *FunctionName)
222   Объявляет — FString ModuleText = ModuleTemplate;
223   Вызывает ModuleText.ReplaceInline(TEXT("{{Module}}"), *Module->Name, ESearchCase::CaseSensitive)
224   Вызывает ModuleText.ReplaceInline(TEXT("{{ModuleFunctions}}"), *ModuleFunctions, ESearchCase::CaseSensitive)
227   Объявляет — const FString ModulePath = ModuleSourcePath / Module->Name + TEXT(".rst");
228   Если (PyGenUtil::SaveGeneratedTextFile(*ModulePath, ModuleText))
230     Вызывает DeleteUnreferencedFilesVisitor.ReferenceFile(ModulePath)
232   Иначе
234     Вызывает UE_LOGF(LogPython, Warning, "Documentation generation file '%ls' failed to write!", *ModulePath)
239 Вызывает IFileManager::Get().IterateDirectory(*ModuleSourcePath, DeleteUnreferencedFilesVisitor)
```

<a id="sym-315529"></a>

## FPyOnlineDocsWriter::GenerateClassFiles

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyOnlineDocsWriter.cpp, строка 242 · function

```
void FPyOnlineDocsWriter::GenerateClassFiles()
```

AST · строки 242–281

```
245 Объявляет — const FString ClassTemplatePath = GetTemplatePath() / TEXT("Class.rst");
246 Объявляет — FString ClassTemplate;
247 Если (!FFileHelper::LoadFileToString(ClassTemplate, *ClassTemplatePath))
249   Вызывает UE_LOGF(LogPython, Warning, "Documentation generation template file '%ls' failed to load!", *ClassTemplatePath)
250   Завершает вызов без значения
254 Объявляет — FPyDeleteUnreferencedFilesVisitor DeleteUnreferencedFilesVisitor;
257 Объявляет — const FString ClassSourcePath = GetSourcePath() / TEXT("class");
258 Перебор — for (const TSharedRef<FPyOnlineDocsSection>& Section : Sections)
260   Перебор — for (const FString& TypeName : Section->TypeNames)
263     Объявляет — FString ClassText = ClassTemplate;
264     Вызывает ClassText.ReplaceInline(TEXT("{{Class}}"), *TypeName, ESearchCase::CaseSensitive)
267     Объявляет — const FString ClassPath = ClassSourcePath / TypeName + TEXT(".rst");
268     Если (PyGenUtil::SaveGeneratedTextFile(*ClassPath, ClassText))
270       Вызывает DeleteUnreferencedFilesVisitor.ReferenceFile(*ClassPath)
272     Иначе
274       Вызывает UE_LOGF(LogPython, Warning, "Documentation generation file '%ls' failed to write!", *ClassPath)
280 Вызывает IFileManager::Get().IterateDirectory(*ClassSourcePath, DeleteUnreferencedFilesVisitor)
```

<a id="sym-315530"></a>

## FPyOnlineDocsWriter::GenerateFiles

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyOnlineDocsWriter.cpp, строка 283 · function

```
void FPyOnlineDocsWriter::GenerateFiles(const FString & InPythonStubPath)
```

AST · строки 283–427

```
285 Вызывает UE_LOGF(LogPython, Display, "Generating Python API online docs used by Sphinx to generate static HTML...")
287 Объявляет — const FString PythonStubDestPath = GetSphinxDocsPath() / TEXT("modules") / FPaths::GetCleanFilename(InPythonStubPath);
291 Объявляет — FString SourceFileContents;
292 Если (FFileHelper::LoadFileToString(SourceFileContents, *InPythonStubPath))
294   Если (!PyGenUtil::SaveGeneratedTextFile(*PythonStubDestPath, SourceFileContents))
296     Вызывает UE_LOGF(LogPython, Warning, "Documentation generation file '%ls' failed to write!", *PythonStubDestPath)
299 Иначе
301   Вызывает UE_LOGF(LogPython, Warning, "Documentation generation file '%ls' failed to load!", *InPythonStubPath)
305 Вызывает GenerateConfigFile()
306 Вызывает GenerateIndexFile()
307 Вызывает GenerateModuleFiles()
308 Вызывает GenerateClassFiles()
310 Вызывает UE_LOGF(LogPython, Display, "  ... finished generating Sphinx files.")
312 Объявляет — bool bIsEnginePython = false;
313 Объявляет — const FString PythonPath = PyUtil::GetInterpreterExecutablePath(&bIsEnginePython);
317 Объявляет — FString Commandline = FCommandLine::Get();
318 Объявляет — bool bUseSphinx = bIsEnginePython && Commandline.Contains(TEXT("-NoHTML")) == false;
322 Объявляет — FString PyCommandStr;
325 Вызывает PyCommandStr.Append(TEXT("import subprocess\n"))
326 Вызывает PyCommandStr.Appendf(TEXT("subprocess.check_call(['%s', '%s'])\n"), *PythonPath, *PythonStubDestPath)
328 Вызывает UE_LOGF(LogPython, Display, "Validating the unreal generated stub file...")
329 Если (!IPythonScriptPlugin::Get()->ExecPythonCommand(*PyCommandStr))
331   Вызывает UE_LOGF(LogPython, Error, "The unreal generated stub file failed to import. Aborting!")
332   Завершает вызов без значения
334 Вызывает UE_LOGF(LogPython, Display, "  ... finished validating file.")
337 Если (bUseSphinx)
351   Объявляет — FString PyCommandStr;
353   Вызывает PyCommandStr.Append(TEXT("import subprocess\n"))
354   Вызывает PyCommandStr.Appendf(TEXT("subprocess.call(['%s', '-m', 'pip', 'install', '-q', '-U', 'pip'])\n"), *PythonPath)
355   Вызывает PyCommandStr.Appendf(TEXT("subprocess.check_call(['%s', '-m', 'ensurepip'])\n"), *PythonPath)
356   Вызывает PyCommandStr.Appendf(TEXT("subprocess.check_call(['%s', '-m', 'pip', 'install', '-q', '--no-warn-script-location', 'sphinx'])\n"), *PythonPath)
362   Вызывает UE_LOGF(LogPython, Display, "Installing Sphinx...")
363   Вызывает IPythonScriptPlugin::Get()->ExecPythonCommand(*PyCommandStr)
364   Вызывает UE_LOGF(LogPython, Display, "  ... finished installing Sphinx.")
369   Объявляет — FString PyCommandStr;
372   Вызывает PyCommandStr.Append(TEXT("import sys\n"))
373   Вызывает PyCommandStr.Append(TEXT("del unreal\n"))
374   Вызывает PyCommandStr.Append(TEXT("del sys.modules['unreal']\n"))
376   Вызывает PyCommandStr.Append(TEXT("import sphinx.cmd.build\n"))
377   Вызывает PyCommandStr.Appendf(TEXT("sphinx.cmd.build.build_main(['-b', 'html', '%s', '%s'])\n"), *GetSourcePath(), *GetBuildPath())
379   Ветка препроцессора — #if !NO_LOGGING
380     Объявляет — bool bLogSphinx = Commandline.Contains(TEXT("-HTMLLog"));
381     Объявляет — ELogVerbosity::Type OldVerbosity = LogPython.GetVerbosity();
383     Если (!bLogSphinx)
386       Вызывает LogPython.SetVerbosity(ELogVerbosity::NoLogging)
391   Вызывает UE_LOGF(LogPython, Display, "Calling Sphinx in PythonPlugin/SphinxDocs to generate the HTML. This can take a long time - 25+ minutes for full build on test system...")
392   Объявляет — bool PyRunSuccess = IPythonScriptPlugin::Get()->ExecPythonCommand(*PyCommandStr);
394   Ветка препроцессора — #if !NO_LOGGING
395     Если (!bLogSphinx)
398       Вызывает LogPython.SetVerbosity(OldVerbosity)
411   Вызывает UE_LOGF(LogPython, Display, "  ... finished generating Python API online docs!\n\n" "Find them in the following directory:\n" "  %ls\n\n" "See additional instructions and information in:\n" "  PythonScriptPlugin/SphinxDocs/PythonAPI_docs_readme.txt\n", *GetBuildPath())
419 Иначе
422   Вызывает UE_LOGF(LogPython, Display, "To build the Python API online docs manually follow the instructions in:\n" "  PythonScriptPlugin/SphinxDocs/PythonAPI_docs_readme.txt\n\n" "And then call:" "  PythonScriptPlugin/SphinxDocs/sphinx-build -b html source/ build/")
```

<a id="sym-315531"></a>

## ENUM_CLASS_FLAGS

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyOnlineDocsWriter.h, строка 22 · prototype

```
ENUM_CLASS_FLAGS(EPyOnlineDocsFilterFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-315532"></a>

## FPyOnlineDocsModule::FPyOnlineDocsModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyOnlineDocsWriter.h, строка 33 · function

```
FPyOnlineDocsModule::FPyOnlineDocsModule(const FString & InModuleName)
```

AST · строки 33–36

```
34 Инициализирует — : Name(InModuleName)
35 Пустое тело функции.
```

<a id="sym-315533"></a>

## FPyOnlineDocsModule::AccumulateFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyOnlineDocsWriter.h, строка 39 · prototype

```
void FPyOnlineDocsModule::AccumulateFunction(const TCHAR * InFunctionName)
```

[Разбор связанной реализации](symbols-0316.md#sym-315518)

Комментарий исходника

```
Store function name in this module to generate files later.
```

<a id="sym-315534"></a>

## FPyOnlineDocsSection::FPyOnlineDocsSection

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyOnlineDocsWriter.h, строка 58 · function

```
FPyOnlineDocsSection::FPyOnlineDocsSection(const FString & InSectionName)
```

AST · строки 58–61

```
59 Инициализирует — : Name(InSectionName)
60 Пустое тело функции.
```

<a id="sym-315535"></a>

## FPyOnlineDocsSection::AccumulateClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyOnlineDocsWriter.h, строка 64 · prototype

```
void FPyOnlineDocsSection::AccumulateClass(const TCHAR * InTypeName)
```

[Разбор связанной реализации](symbols-0316.md#sym-315519)

Комментарий исходника

```
Store class name in this section to generate files later.
```

<a id="sym-315536"></a>

## FPyOnlineDocsSection::GetName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyOnlineDocsWriter.h, строка 67 · function

```
const FString & FPyOnlineDocsSection::GetName() const
```

Границы Ctags · строки 67–67

```
67 Возвращает Name
```

<a id="sym-315537"></a>

## FPyOnlineDocsWriter::CreateModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyOnlineDocsWriter.h, строка 86 · prototype

```
TSharedRef<FPyOnlineDocsModule> FPyOnlineDocsWriter::CreateModule(const FString & InModuleName)
```

[Разбор связанной реализации](symbols-0316.md#sym-315520)

Комментарий исходника

```
Add a new module.
```

<a id="sym-315538"></a>

## FPyOnlineDocsWriter::CreateSection

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyOnlineDocsWriter.h, строка 89 · prototype

```
TSharedRef<FPyOnlineDocsSection> FPyOnlineDocsWriter::CreateSection(const FString & InSectionName)
```

[Разбор связанной реализации](symbols-0316.md#sym-315521)

Комментарий исходника

```
Add a new section.
```

<a id="sym-315539"></a>

## FPyOnlineDocsWriter::GetSphinxDocsPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyOnlineDocsWriter.h, строка 92 · prototype

```
FString FPyOnlineDocsWriter::GetSphinxDocsPath() const
```

[Разбор связанной реализации](symbols-0316.md#sym-315522)

Комментарий исходника

```
Get the directory for the Sphinx files.
```

<a id="sym-315540"></a>

## FPyOnlineDocsWriter::GetSourcePath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyOnlineDocsWriter.h, строка 95 · prototype

```
FString FPyOnlineDocsWriter::GetSourcePath() const
```

[Разбор связанной реализации](symbols-0316.md#sym-315523)

Комментарий исходника

```
Get the directory for the Sphinx source files.
```

<a id="sym-315541"></a>

## FPyOnlineDocsWriter::GetBuildPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyOnlineDocsWriter.h, строка 98 · prototype

```
FString FPyOnlineDocsWriter::GetBuildPath() const
```

[Разбор связанной реализации](symbols-0316.md#sym-315524)

Комментарий исходника

```
Get the directory for the Sphinx build files.
```

<a id="sym-315542"></a>

## FPyOnlineDocsWriter::GetTemplatePath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyOnlineDocsWriter.h, строка 101 · prototype

```
FString FPyOnlineDocsWriter::GetTemplatePath() const
```

[Разбор связанной реализации](symbols-0316.md#sym-315525)

Комментарий исходника

```
Get the directory for the Sphinx template files.
```

<a id="sym-315543"></a>

## FPyOnlineDocsWriter::GenerateConfigFile

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyOnlineDocsWriter.h, строка 104 · prototype

```
void FPyOnlineDocsWriter::GenerateConfigFile()
```

[Разбор связанной реализации](symbols-0316.md#sym-315526)

Комментарий исходника

```
Create Python config for Sphinx based on template.
```

<a id="sym-315544"></a>

## FPyOnlineDocsWriter::GenerateIndexFile

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyOnlineDocsWriter.h, строка 107 · prototype

```
void FPyOnlineDocsWriter::GenerateIndexFile()
```

[Разбор связанной реализации](symbols-0316.md#sym-315527)

Комментарий исходника

```
Create index reStructuredText file for Sphinx based on template.
```

<a id="sym-315545"></a>

## FPyOnlineDocsWriter::GenerateModuleFiles

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyOnlineDocsWriter.h, строка 110 · prototype

```
void FPyOnlineDocsWriter::GenerateModuleFiles()
```

[Разбор связанной реализации](symbols-0316.md#sym-315528)

Комментарий исходника

```
Create reStructuredText module files for Sphinx based on template.
```

<a id="sym-315546"></a>

## FPyOnlineDocsWriter::GenerateClassFiles

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyOnlineDocsWriter.h, строка 113 · prototype

```
void FPyOnlineDocsWriter::GenerateClassFiles()
```

[Разбор связанной реализации](symbols-0316.md#sym-315529)

Комментарий исходника

```
Create reStructuredText class files for Sphinx based on template.
```

<a id="sym-315547"></a>

## FPyOnlineDocsWriter::GenerateFiles

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyOnlineDocsWriter.h, строка 116 · prototype

```
void FPyOnlineDocsWriter::GenerateFiles(const FString & InPythonStubPath)
```

[Разбор связанной реализации](symbols-0316.md#sym-315530)

Комментарий исходника

```
Create reStructuredText files for Sphinx.
```

<a id="sym-315548"></a>

## TPyPtr::TPyPtr

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyPtr.h, строка 16 · function

```
TPyPtr::TPyPtr()
```

AST · строки 16–19

```
17 Инициализирует — : Ptr(nullptr)
18 Пустое тело функции.
```

<a id="sym-315549"></a>

## TPyPtr::TPyPtr

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyPtr.h, строка 22 · function

```
TPyPtr::TPyPtr(const TPyPtr & InOther)
```

AST · строки 22–26

```
23 Инициализирует — : Ptr(InOther.Ptr)
25 Вызывает Py_XINCREF(Ptr)
```

<a id="sym-315550"></a>

## TPyPtr::TPyPtr

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyPtr.h, строка 30 · function

```
TPyPtr::TPyPtr(const TPyPtr<TOtherPythonType> & InOther)
```

AST · строки 30–34

```
31 Инициализирует — : Ptr(InOther.Ptr)
33 Вызывает Py_XINCREF(Ptr)
```

<a id="sym-315551"></a>

## TPyPtr::TPyPtr

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyPtr.h, строка 37 · function

```
TPyPtr::TPyPtr(TPyPtr && InOther)
```

AST · строки 37–41

```
38 Инициализирует — : Ptr(InOther.Ptr)
40 Записывает в InOther.Ptr значение nullptr
```

<a id="sym-315552"></a>

## TPyPtr::TPyPtr

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyPtr.h, строка 45 · function

```
TPyPtr::TPyPtr(TPyPtr<TOtherPythonType> && InOther)
```

AST · строки 45–49

```
46 Инициализирует — : Ptr(InOther.Ptr)
48 Записывает в InOther.Ptr значение nullptr
```

<a id="sym-315553"></a>

## TPyPtr::~TPyPtr

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyPtr.h, строка 52 · function

```
TPyPtr::~TPyPtr()
```

Передаёт управление Py_XDECREF с аргументами Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает Py_XDECREF(Ptr)
```

<a id="sym-315554"></a>

## TPyPtr::NewReference

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyPtr.h, строка 58 · function

```
TPyPtr TPyPtr::NewReference(TPythonType * InPtr)
```

Возвращает результат TPyPtr с аргументами InPtr, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает TPyPtr(InPtr, true)
```

<a id="sym-315555"></a>

## TPyPtr::StealReference

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyPtr.h, строка 64 · function

```
TPyPtr TPyPtr::StealReference(TPythonType * InPtr)
```

Возвращает результат TPyPtr с аргументами InPtr, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает TPyPtr(InPtr, false)
```

<a id="sym-315556"></a>

## TPyPtr::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyPtr.h, строка 70 · function

```
TPyPtr & TPyPtr::operator =(const TPyPtr & InOther)
```

Границы Ctags · строки 70–79

```
72 Если (this != &InOther)
74   Вызывает Py_XDECREF(Ptr)
75   Записывает в Ptr значение InOther.Ptr
76   Вызывает Py_XINCREF(Ptr)
78 Возвращает *this
```

<a id="sym-315557"></a>

## TPyPtr::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyPtr.h, строка 83 · function

```
TPyPtr & TPyPtr::operator =(const TPyPtr<TOtherPythonType> & InOther)
```

Границы Ctags · строки 83–92

```
85 Если (this != &InOther)
87   Вызывает Py_XDECREF(Ptr)
88   Записывает в Ptr значение InOther.Ptr
89   Вызывает Py_XINCREF(Ptr)
91 Возвращает *this
```

<a id="sym-315558"></a>

## TPyPtr::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyPtr.h, строка 95 · function

```
TPyPtr & TPyPtr::operator =(TPyPtr && InOther)
```

Границы Ctags · строки 95–104

```
97 Если (this != &InOther)
99   Вызывает Py_XDECREF(Ptr)
100   Записывает в Ptr значение InOther.Ptr
101   Записывает в InOther.Ptr значение nullptr
103 Возвращает *this
```

<a id="sym-315559"></a>

## TPyPtr::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyPtr.h, строка 108 · function

```
TPyPtr & TPyPtr::operator =(TPyPtr<TOtherPythonType> && InOther)
```

Границы Ctags · строки 108–117

```
110 Если (this != &InOther)
112   Вызывает Py_XDECREF(Ptr)
113   Записывает в Ptr значение InOther.Ptr
114   Записывает в InOther.Ptr значение nullptr
116 Возвращает *this
```

<a id="sym-315560"></a>

## TPyPtr::operator bool

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyPtr.h, строка 119 · function

```
TPyPtr::operator bool() const
```

Результат определяет оператор != для левого операнда Ptr и правого операнда nullptr.

Границы Ctags · строки 119–122

```
121 Возвращает Ptr != nullptr
```

<a id="sym-315561"></a>

## TPyPtr::IsValid

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyPtr.h, строка 124 · function

```
bool TPyPtr::IsValid() const
```

Результат определяет оператор != для левого операнда Ptr и правого операнда nullptr.

AST · строки 124–127

```
126 Возвращает Ptr != nullptr
```

<a id="sym-315562"></a>

## TPyPtr::operator TPythonType*

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyPtr.h, строка 129 · function

```
TPyPtr::operator TPythonType*() const
```

Границы Ctags · строки 129–132

```
131 Возвращает Ptr
```

<a id="sym-315563"></a>

## TPyPtr::operator *

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyPtr.h, строка 134 · function

```
TPythonType & TPyPtr::operator *()
```

Границы Ctags · строки 134–138

```
136 Вызывает check(Ptr)
137 Возвращает *Ptr
```

<a id="sym-315564"></a>

## TPyPtr::operator *

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyPtr.h, строка 140 · function

```
const TPythonType & TPyPtr::operator *() const
```

Границы Ctags · строки 140–144

```
142 Вызывает check(Ptr)
143 Возвращает *Ptr
```

<a id="sym-315565"></a>

## TPyPtr::operator ->

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyPtr.h, строка 146 · function

```
TPythonType * TPyPtr::operator ->()
```

AST · строки 146–150

```
148 Вызывает check(Ptr)
149 Возвращает Ptr
```

<a id="sym-315566"></a>

## TPyPtr::operator ->

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyPtr.h, строка 152 · function

```
const TPythonType * TPyPtr::operator ->() const
```

AST · строки 152–156

```
154 Вызывает check(Ptr)
155 Возвращает Ptr
```

<a id="sym-315567"></a>

## TPyPtr::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyPtr.h, строка 158 · function

```
TPythonType * & TPyPtr::Get()
```

Границы Ctags · строки 158–161

```
160 Возвращает Ptr
```

<a id="sym-315568"></a>

## TPyPtr::GetPtr

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyPtr.h, строка 163 · function

```
TPythonType * TPyPtr::GetPtr() const
```

AST · строки 163–166

```
165 Возвращает Ptr
```

<a id="sym-315569"></a>

## TPyPtr::Release

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyPtr.h, строка 168 · function

```
TPythonType * TPyPtr::Release()
```

AST · строки 168–173

```
170 Объявляет — TPythonType* RetPtr = Ptr;
171 Записывает в Ptr значение nullptr
172 Возвращает RetPtr
```

<a id="sym-315570"></a>

## TPyPtr::Reset

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyPtr.h, строка 175 · function

```
void TPyPtr::Reset()
```

AST · строки 175–179

```
177 Вызывает Py_XDECREF(Ptr)
178 Записывает в Ptr значение nullptr
```

<a id="sym-315571"></a>

## TPyPtr::TPyPtr

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyPtr.h, строка 182 · function

```
TPyPtr::TPyPtr(TPythonType * InPtr,const bool bIncRef)
```

AST · строки 182–189

```
183 Инициализирует — : Ptr(InPtr)
185 Если (bIncRef)
187   Вызывает Py_XINCREF(Ptr)
```

<a id="sym-315572"></a>

## FPyReferenceCollector::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.cpp, строка 24 · function

```
FPyReferenceCollector & FPyReferenceCollector::Get()
```

Границы Ctags · строки 24–28

```
26 Объявляет — static FPyReferenceCollector Instance;
27 Возвращает Instance
```

<a id="sym-315573"></a>

## FPyReferenceCollector::AddWrappedInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.cpp, строка 30 · function

```
void FPyReferenceCollector::AddWrappedInstance(FPyWrapperBase * InInstance)
```

Передаёт управление PythonWrappedInstances.Add с аргументами InInstance. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает PythonWrappedInstances.Add(InInstance)
```

<a id="sym-315574"></a>

## FPyReferenceCollector::RemoveWrappedInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.cpp, строка 35 · function

```
void FPyReferenceCollector::RemoveWrappedInstance(FPyWrapperBase * InInstance)
```

Передаёт управление PythonWrappedInstances.Remove с аргументами InInstance. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает PythonWrappedInstances.Remove(InInstance)
```

<a id="sym-315575"></a>

## FPyReferenceCollector::AddReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.cpp, строка 40 · function

```
void FPyReferenceCollector::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 40–54

```
42 Если (!PythonWrappedInstances.IsEmpty())
44   Объявляет — FPyScopedGIL GIL;
45   Перебор — for (FPyWrapperBase* PythonWrappedInstance : PythonWrappedInstances)
47     Объявляет — FPyWrapperBaseMetaData* PythonWrappedInstanceMetaData = FPyWrapperBaseMetaData::GetMetaData(PythonWrappedInstance);
48     Если (PythonWrappedInstanceMetaData)
50       Вызывает PythonWrappedInstanceMetaData->AddInstanceReferencedObjects(PythonWrappedInstance, InCollector)
```

<a id="sym-315576"></a>

## FPyReferenceCollector::GetReferencerName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.cpp, строка 56 · function

```
FString FPyReferenceCollector::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FPyReferenceCollector". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает TEXT("FPyReferenceCollector")
```

<a id="sym-315577"></a>

## FPyReferenceCollector::PurgeUnrealObjectReferences

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.cpp, строка 61 · function

```
void FPyReferenceCollector::PurgeUnrealObjectReferences(const UObject * InObject,const bool bIncludeInnerObjects)
```

AST · строки 61–64

```
63 Вызывает PurgeUnrealObjectReferences(TArrayView<const UObject*>(&InObject, 1), bIncludeInnerObjects)
```

<a id="sym-315578"></a>

## FPyReferenceCollector::PurgeUnrealObjectReferences

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.cpp, строка 66 · function

```
void FPyReferenceCollector::PurgeUnrealObjectReferences(const TArrayView<const UObject * > & InObjects,const bool bIncludeInnerObjects)
```

AST · строки 66–87

```
68 Объявляет — FPurgingReferenceCollector PurgingReferenceCollector;
70 Перебор — for (const UObject* Object : InObjects)
72   Вызывает PurgingReferenceCollector.AddObjectToPurge(Object)
74   Если (bIncludeInnerObjects)
76     Вызывает ForEachObjectWithOuter(Object, [&PurgingReferenceCollector](UObject* InnerObject) { PurgingReferenceCollector.AddObjectToPurge(InnerObject); }, EGetObjectsFlags::IncludeNestedObjects)
83 Если (PurgingReferenceCollector.HasObjectToPurge())
85   Вызывает AddReferencedObjects(PurgingReferenceCollector)
```

<a id="sym-315579"></a>

## FPyReferenceCollector::PurgeUnrealObjectReferences::__anon5056e3370102

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.cpp, строка 77 · function

```
FPyReferenceCollector::PurgeUnrealObjectReferences::__anon5056e3370102(UObject* InnerObject)
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — [&PurgingReferenceCollector]
78 Вызывает PurgingReferenceCollector.AddObjectToPurge(InnerObject)
```

<a id="sym-315580"></a>

## FPyReferenceCollector::PurgeUnrealGeneratedTypes

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.cpp, строка 89 · function

```
void FPyReferenceCollector::PurgeUnrealGeneratedTypes()
```

AST · строки 89–250

```
91 Ветка препроцессора — #if WITH_EDITOR
93   Если (!IsEngineExitRequested())
96     Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
98     Объявляет — TArray<UObject*> PythonObjectInstances;
99     Вызывает ForEachObjectOfClass(UPythonGeneratedClass::StaticClass(), [&PythonObjectInstances](UObject* InObject) { UPythonGeneratedClass* PythonGeneratedClass = CastChecked<UPythonGeneratedClass>(InObject); ForEachObjectOfClass(PythonGeneratedClass, [&PythonObjectInstances](UObject* InInnerObject) { PythonObjectInstances.Add(InInnerObject); }, false, RF_NoFlags, EInternalObjectFlags::Native); }, false, RF_ClassDefaultObject, EInternalObjectFlags::Native)
108     Вызывает ObjectTools::ForceReplaceReferences(nullptr, PythonObjectInstances)
109     Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
113 Объявляет — FPurgingReferenceCollector PurgingReferenceCollector;
114 Объявляет — TArray<FWeakObjectPtr> WeakReferencesToPurgedObjects;
116 Объявляет — TMap<UObject*, UObjectRedirector*> ReverseRedirectorMapping;
117 Вызывает ForEachObjectOfClass(UObjectRedirector::StaticClass(), [&ReverseRedirectorMapping](UObject* InObject) { UObjectRedirector* Redirector = CastChecked<UObjectRedirector>(InObject); if (Redirector->DestinationObject) { ReverseRedirectorMapping.Add(Redirector->DestinationObject, Redirector); } })
126 Объявляет — auto FlagObjectForPurge = [&PurgingReferenceCollector, &WeakReferencesToPurgedObjects, &ReverseRedirectorMapping](UObject* InObject, const bool bMarkPendingKill) { check(!InObject->HasAnyInternalFlags(EInternalObjectFlags::Native)); if (InObject->IsRooted()) { InObject->RemoveFromRoot(); } InObject->ClearFlags(RF_Public | RF_Standalone); if (!InObject->HasAnyFlags(RF_ClassDefaultObject)) { if (bMarkPendingKill) { InObject->MarkAsGarbage(); } WeakReferencesToPurgedObjects.Add(InObject); } if (UObjectRedirector* Redirector = ReverseRedirectorMapping.FindRef(InObject)) { check(Redirector->DestinationObject == InObject); Redirector->DestinationObject = nullptr; Redirector->ClearFlags(RF_Public | RF_Standalone); } PurgingReferenceCollector.AddObjectToPurge(InObject); };
158 Вызывает ForEachObjectOfClass(UPythonGeneratedClass::StaticClass(), [&FlagObjectForPurge](UObject* InObject) { UPythonGeneratedClass* PythonGeneratedClass = CastChecked<UPythonGeneratedClass>(InObject); // Generated classes are kept alive by the FPyWrapperTypeRegistry ARO, so unregister the type from FPyWrapperTypeRegistry PythonGeneratedClass->UnregisterGeneratedType(); FlagObjectForPurge(InObject, /*bMarkPendingKill*/false); ForEachObjectOfClass(PythonGeneratedClass, [&FlagObjectForPurge](UObject* InInnerObject) { FlagObjectForPurge(InInnerObject, /*bMarkPendingKill*/true); }, false, RF_NoFlags, EInternalObjectFlags::Native); }, false, RF_ClassDefaultObject, EInternalObjectFlags::Native)
176 Вызывает ForEachObjectOfClass(UPythonGeneratedStruct::StaticClass(), [&FlagObjectForPurge](UObject* InObject) { UPythonGeneratedStruct* PythonGeneratedStruct = CastChecked<UPythonGeneratedStruct>(InObject); // Generated structs are kept alive by the FPyWrapperTypeRegistry ARO, so unregister the type from FPyWrapperTypeRegistry PythonGeneratedStruct->UnregisterGeneratedType(); FlagObjectForPurge(InObject, /*bMarkPendingKill*/false); }, false, RF_ClassDefaultObject, EInternalObjectFlags::Native)
190 Вызывает ForEachObjectOfClass(UPythonGeneratedEnum::StaticClass(), [&FlagObjectForPurge](UObject* InObject) { UPythonGeneratedEnum* PythonGeneratedEnum = CastChecked<UPythonGeneratedEnum>(InObject); // Generated enums are kept alive by the FPyWrapperTypeRegistry ARO, so unregister the type from FPyWrapperTypeRegistry PythonGeneratedEnum->UnregisterGeneratedType(); FlagObjectForPurge(InObject, /*bMarkPendingKill*/false); }, false, RF_ClassDefaultObject, EInternalObjectFlags::Native)
204 Объявляет — TArray<UClass*> PythonCallableClasses;
205 Вызывает GetDerivedClasses(UPythonCallableForDelegate::StaticClass(), PythonCallableClasses, true)
207 Перебор — for (UClass* PythonCallableClass : PythonCallableClasses)
211   Вызывает PythonCallableClass->ClearFlags(RF_Public | RF_Standalone)
213   Вызывает ForEachObjectOfClass(PythonCallableClass, [&FlagObjectForPurge](UObject* InObject) { FlagObjectForPurge(InObject, /*bMarkPendingKill*/true); }, false, RF_NoFlags, EInternalObjectFlags::Native)
223 Вызывает ForEachObjectOfClass(UPythonObjectHandle::StaticClass(), [&FlagObjectForPurge](UObject* InObject) { FlagObjectForPurge(InObject, /*bMarkPendingKill*/false); }, false, RF_ClassDefaultObject, EInternalObjectFlags::Native)
229 Если (PurgingReferenceCollector.HasObjectToPurge())
231   Вызывает AddReferencedObjects(PurgingReferenceCollector)
232   Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
234   Перебор — for (const FWeakObjectPtr& WeakReferencesToPurgedObject : WeakReferencesToPurgedObjects)
236     Если (UObject* FailedToPurgeObject = WeakReferencesToPurgedObject.Get())
238       Если (IPythonResourceOwner* PythonResourceOwner = Cast<IPythonResourceOwner>(FailedToPurgeObject))
240         Вызывает UE_LOGF(LogPython, Display, "Object '%ls' was externally referenced when shutting down Python. Forcibly releasing its Python resources!", *FailedToPurgeObject->GetPathName())
241         Вызывает PythonResourceOwner->ReleasePythonResources()
243       Иначе
245         Вызывает UE_LOGF(LogPython, Warning, "Object '%ls' was externally referenced when shutting down Python and could not gracefully cleaned-up. This may lead to crashes!", *FailedToPurgeObject->GetPathName())
```

<a id="sym-315581"></a>

## FPyReferenceCollector::PurgeUnrealGeneratedTypes::__anon5056e3370202

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.cpp, строка 100 · function

```
FPyReferenceCollector::PurgeUnrealGeneratedTypes::__anon5056e3370202(UObject* InObject)
```

Лямбда AST · строки 100–106

```
99 Захват лямбды — [&PythonObjectInstances]
101 Объявляет — UPythonGeneratedClass* PythonGeneratedClass = CastChecked<UPythonGeneratedClass>(InObject);
102 Вызывает ForEachObjectOfClass(PythonGeneratedClass, [&PythonObjectInstances](UObject* InInnerObject) { PythonObjectInstances.Add(InInnerObject); }, false, RF_NoFlags, EInternalObjectFlags::Native)
```

<a id="sym-315582"></a>

## FPyReferenceCollector::PurgeUnrealGeneratedTypes::__anon5056e3370202::__anon5056e3370302

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.cpp, строка 103 · function

```
FPyReferenceCollector::PurgeUnrealGeneratedTypes::__anon5056e3370202::__anon5056e3370302(UObject* InInnerObject)
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — [&PythonObjectInstances]
104 Вызывает PythonObjectInstances.Add(InInnerObject)
```

<a id="sym-315583"></a>

## FPyReferenceCollector::PurgeUnrealGeneratedTypes::__anon5056e3370402

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.cpp, строка 118 · function

```
FPyReferenceCollector::PurgeUnrealGeneratedTypes::__anon5056e3370402(UObject* InObject)
```

Лямбда AST · строки 118–124

```
117 Захват лямбды — [&ReverseRedirectorMapping]
119 Объявляет — UObjectRedirector* Redirector = CastChecked<UObjectRedirector>(InObject);
120 Если (Redirector->DestinationObject)
122   Вызывает ReverseRedirectorMapping.Add(Redirector->DestinationObject, Redirector)
```

<a id="sym-315584"></a>

## FPyReferenceCollector::PurgeUnrealGeneratedTypes::__anon5056e3370502

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.cpp, строка 127 · function

```
FPyReferenceCollector::PurgeUnrealGeneratedTypes::__anon5056e3370502(UObject* InObject, const bool bMarkPendingKill)
```

Лямбда AST · строки 127–153

```
126 Захват лямбды — [&PurgingReferenceCollector, &WeakReferencesToPurgedObjects, &ReverseRedirectorMapping]
128 Вызывает check(!InObject->HasAnyInternalFlags(EInternalObjectFlags::Native))
130 Если (InObject->IsRooted())
132   Вызывает InObject->RemoveFromRoot()
134 Вызывает InObject->ClearFlags(RF_Public | RF_Standalone)
136 Если (!InObject->HasAnyFlags(RF_ClassDefaultObject))
138   Если (bMarkPendingKill)
140     Вызывает InObject->MarkAsGarbage()
142   Вызывает WeakReferencesToPurgedObjects.Add(InObject)
145 Если (UObjectRedirector* Redirector = ReverseRedirectorMapping.FindRef(InObject))
147   Вызывает check(Redirector->DestinationObject == InObject)
148   Записывает в Redirector->DestinationObject значение nullptr
149   Вызывает Redirector->ClearFlags(RF_Public | RF_Standalone)
152 Вызывает PurgingReferenceCollector.AddObjectToPurge(InObject)
```

<a id="sym-315585"></a>

## FPyReferenceCollector::PurgeUnrealGeneratedTypes::__anon5056e3370602

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.cpp, строка 159 · function

```
FPyReferenceCollector::PurgeUnrealGeneratedTypes::__anon5056e3370602(UObject* InObject)
```

Лямбда AST · строки 159–170

```
158 Захват лямбды — [&FlagObjectForPurge]
160 Объявляет — UPythonGeneratedClass* PythonGeneratedClass = CastChecked<UPythonGeneratedClass>(InObject);
163 Вызывает PythonGeneratedClass->UnregisterGeneratedType()
165 Вызывает FlagObjectForPurge(InObject, /*bMarkPendingKill*/false)
166 Вызывает ForEachObjectOfClass(PythonGeneratedClass, [&FlagObjectForPurge](UObject* InInnerObject) { FlagObjectForPurge(InInnerObject, /*bMarkPendingKill*/true); }, false, RF_NoFlags, EInternalObjectFlags::Native)
```

<a id="sym-315586"></a>

## FPyReferenceCollector::PurgeUnrealGeneratedTypes::__anon5056e3370602::__anon5056e3370702

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.cpp, строка 167 · function

```
FPyReferenceCollector::PurgeUnrealGeneratedTypes::__anon5056e3370602::__anon5056e3370702(UObject* InInnerObject)
```

Лямбда AST · строки 167–169

```
166 Захват лямбды — [&FlagObjectForPurge]
168 Вызывает FlagObjectForPurge(InInnerObject, /*bMarkPendingKill*/true)
```

<a id="sym-315587"></a>

## FPyReferenceCollector::PurgeUnrealGeneratedTypes::__anon5056e3370802

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.cpp, строка 177 · function

```
FPyReferenceCollector::PurgeUnrealGeneratedTypes::__anon5056e3370802(UObject* InObject)
```

Лямбда AST · строки 177–184

```
176 Захват лямбды — [&FlagObjectForPurge]
178 Объявляет — UPythonGeneratedStruct* PythonGeneratedStruct = CastChecked<UPythonGeneratedStruct>(InObject);
181 Вызывает PythonGeneratedStruct->UnregisterGeneratedType()
183 Вызывает FlagObjectForPurge(InObject, /*bMarkPendingKill*/false)
```

<a id="sym-315588"></a>

## FPyReferenceCollector::PurgeUnrealGeneratedTypes::__anon5056e3370902

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.cpp, строка 191 · function

```
FPyReferenceCollector::PurgeUnrealGeneratedTypes::__anon5056e3370902(UObject* InObject)
```

Лямбда AST · строки 191–198

```
190 Захват лямбды — [&FlagObjectForPurge]
192 Объявляет — UPythonGeneratedEnum* PythonGeneratedEnum = CastChecked<UPythonGeneratedEnum>(InObject);
195 Вызывает PythonGeneratedEnum->UnregisterGeneratedType()
197 Вызывает FlagObjectForPurge(InObject, /*bMarkPendingKill*/false)
```

<a id="sym-315589"></a>

## FPyReferenceCollector::PurgeUnrealGeneratedTypes::__anon5056e3370a02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.cpp, строка 214 · function

```
FPyReferenceCollector::PurgeUnrealGeneratedTypes::__anon5056e3370a02(UObject* InObject)
```

Лямбда AST · строки 214–216

```
213 Захват лямбды — [&FlagObjectForPurge]
215 Вызывает FlagObjectForPurge(InObject, /*bMarkPendingKill*/true)
```

<a id="sym-315590"></a>

## FPyReferenceCollector::PurgeUnrealGeneratedTypes::__anon5056e3370b02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.cpp, строка 224 · function

```
FPyReferenceCollector::PurgeUnrealGeneratedTypes::__anon5056e3370b02(UObject* InObject)
```

Лямбда AST · строки 224–226

```
223 Захват лямбды — [&FlagObjectForPurge]
225 Вызывает FlagObjectForPurge(InObject, /*bMarkPendingKill*/false)
```

<a id="sym-315591"></a>

## FPyReferenceCollector::Shutdown

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.cpp, строка 252 · function

```
void FPyReferenceCollector::Shutdown()
```

Передаёт управление PythonWrappedInstances.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 252–255

```
254 Вызывает PythonWrappedInstances.Reset()
```

<a id="sym-315592"></a>

## FPyReferenceCollector::AddReferencedObjectsFromDelegate

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.cpp, строка 257 · function

```
void FPyReferenceCollector::AddReferencedObjectsFromDelegate(FReferenceCollector & InCollector,FScriptDelegate & InDelegate)
```

AST · строки 257–265

```
260 Если (UPythonCallableForDelegate* PythonCallableForDelegate = Cast<UPythonCallableForDelegate>(InDelegate.GetUObject()))
262   Объявляет — TWeakObjectPtr<UPythonCallableForDelegate> Ptr{PythonCallableForDelegate};
263   Вызывает InCollector.AddReferencedObject(Ptr)
```

<a id="sym-315593"></a>

## FPyReferenceCollector::AddReferencedObjectsFromMulticastDelegate

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.cpp, строка 267 · function

```
void FPyReferenceCollector::AddReferencedObjectsFromMulticastDelegate(FReferenceCollector & InCollector,const FMulticastScriptDelegate & InDelegate)
```

AST · строки 267–279

```
271 Перебор — for (UObject* DelegateObj : InDelegate.GetAllObjectsEvenIfUnreachable())
273   Если (UPythonCallableForDelegate* PythonCallableForDelegate = Cast<UPythonCallableForDelegate>(DelegateObj))
275     Объявляет — TWeakObjectPtr<UPythonCallableForDelegate> Ptr{PythonCallableForDelegate};
276     Вызывает InCollector.AddReferencedObject(Ptr)
```

<a id="sym-315594"></a>

## FPyReferenceCollector::AddReferencedObjectsFromStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.cpp, строка 281 · function

```
void FPyReferenceCollector::AddReferencedObjectsFromStruct(FReferenceCollector & InCollector,const UStruct * InStruct,void * InStructAddr,const EPyReferenceCollectorFlags InFlags)
```

AST · строки 281–285

```
283 Объявляет — bool bUnused = false;
284 Вызывает AddReferencedObjectsFromStructInternal(InCollector, InStruct, InStructAddr, InFlags, bUnused)
```

<a id="sym-315595"></a>

## FPyReferenceCollector::AddReferencedObjectsFromProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.cpp, строка 287 · function

```
void FPyReferenceCollector::AddReferencedObjectsFromProperty(FReferenceCollector & InCollector,const FProperty * InProp,void * InBaseAddr,const EPyReferenceCollectorFlags InFlags)
```

AST · строки 287–291

```
289 Объявляет — bool bUnused = false;
290 Вызывает AddReferencedObjectsFromPropertyInternal(InCollector, InProp, InBaseAddr, InFlags, bUnused)
```

<a id="sym-315596"></a>

## FPyReferenceCollector::AddReferencedObjectsFromStructInternal

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.cpp, строка 293 · function

```
void FPyReferenceCollector::AddReferencedObjectsFromStructInternal(FReferenceCollector & InCollector,const UStruct * InStruct,void * InStructAddr,const EPyReferenceCollectorFlags InFlags,bool & OutValueChanged)
```

AST · строки 293–299

```
295 Цикл — for (TFieldIterator<const FProperty> PropIt(InStruct); PropIt; ++PropIt)
297   Вызывает AddReferencedObjectsFromPropertyInternal(InCollector, *PropIt, InStructAddr, InFlags, OutValueChanged)
```

<a id="sym-315597"></a>

## FPyReferenceCollector::AddReferencedObjectsFromPropertyInternal

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.cpp, строка 301 · function

```
void FPyReferenceCollector::AddReferencedObjectsFromPropertyInternal(FReferenceCollector & InCollector,const FProperty * InProp,void * InBaseAddr,const EPyReferenceCollectorFlags InFlags,bool & OutValueChanged)
```

AST · строки 301–474

```
303 Если (const FObjectProperty* CastProp = CastField<FObjectProperty>(InProp))
305   Если (EnumHasAnyFlags(InFlags, EPyReferenceCollectorFlags::IncludeObjects))
307     Цикл — for (int32 ArrIndex = 0; ArrIndex < InProp->ArrayDim; ++ArrIndex)
309       Объявляет — void* ObjValuePtr = CastProp->ContainerPtrToValuePtr<void>(InBaseAddr, ArrIndex);
310       Объявляет — UObject* CurObjVal = CastProp->GetObjectPropertyValue(ObjValuePtr);
311       Если (CurObjVal)
313         Объявляет — TObjectPtr<UObject> NewObjVal = CurObjVal;
314         Вызывает InCollector.AddReferencedObject(NewObjVal)
316         Если (NewObjVal != CurObjVal)
318           Записывает в OutValueChanged значение true
319           Вызывает CastProp->SetObjectPropertyValue(ObjValuePtr, NewObjVal)
324   Завершает вызов без значения
327 Если (const FInterfaceProperty* CastProp = CastField<FInterfaceProperty>(InProp))
329   Если (EnumHasAnyFlags(InFlags, EPyReferenceCollectorFlags::IncludeInterfaces))
331     Цикл — for (int32 ArrIndex = 0; ArrIndex < InProp->ArrayDim; ++ArrIndex)
333       Объявляет — void* ValuePtr = CastProp->ContainerPtrToValuePtr<void>(InBaseAddr, ArrIndex);
334       Объявляет — UObject* CurObjVal = CastProp->GetPropertyValue(ValuePtr).GetObject();
335       Если (CurObjVal)
337         Объявляет — TObjectPtr<UObject> NewObjVal = CurObjVal;
338         Вызывает InCollector.AddReferencedObject(NewObjVal)
340         Если (NewObjVal != CurObjVal)
342           Записывает в OutValueChanged значение true
343           Вызывает CastProp->SetPropertyValue(ValuePtr, FScriptInterface(NewObjVal, NewObjVal ? NewObjVal->GetInterfaceAddress(CastProp->InterfaceClass) : nullptr))
348   Завершает вызов без значения
351 Если (const FStructProperty* CastProp = CastField<FStructProperty>(InProp))
353   Если (EnumHasAnyFlags(InFlags, EPyReferenceCollectorFlags::IncludeStructs))
355     Цикл — for (int32 ArrIndex = 0; ArrIndex < InProp->ArrayDim; ++ArrIndex)
357       Вызывает AddReferencedObjectsFromStructInternal(InCollector, CastProp->Struct, CastProp->ContainerPtrToValuePtr<void>(InBaseAddr, ArrIndex), InFlags, OutValueChanged)
360   Завершает вызов без значения
363 Если (const FDelegateProperty* CastProp = CastField<FDelegateProperty>(InProp))
365   Если (EnumHasAnyFlags(InFlags, EPyReferenceCollectorFlags::IncludeDelegates))
367     Цикл — for (int32 ArrIndex = 0; ArrIndex < InProp->ArrayDim; ++ArrIndex)
369       Объявляет — FScriptDelegate* Value = CastProp->GetPropertyValuePtr(CastProp->ContainerPtrToValuePtr<void>(InBaseAddr, ArrIndex));
370       Вызывает AddReferencedObjectsFromDelegate(InCollector, *Value)
373   Завершает вызов без значения
376 Если (const FMulticastDelegateProperty* CastProp = CastField<FMulticastDelegateProperty>(InProp))
378   Если (EnumHasAnyFlags(InFlags, EPyReferenceCollectorFlags::IncludeDelegates))
380     Цикл — for (int32 ArrIndex = 0; ArrIndex < InProp->ArrayDim; ++ArrIndex)
382       Если (const FMulticastScriptDelegate* Value = CastProp->GetMulticastDelegate(CastProp->ContainerPtrToValuePtr<void>(InBaseAddr, ArrIndex)))
384         Вызывает AddReferencedObjectsFromMulticastDelegate(InCollector, *Value)
388   Завершает вызов без значения
391 Если (const FArrayProperty* CastProp = CastField<FArrayProperty>(InProp))
393   Если (EnumHasAnyFlags(InFlags, EPyReferenceCollectorFlags::IncludeArrays))
395     Цикл — for (int32 ArrIndex = 0; ArrIndex < InProp->ArrayDim; ++ArrIndex)
397       Объявляет — FScriptArrayHelper_InContainer ScriptArrayHelper(CastProp, InBaseAddr, ArrIndex);
399       Объявляет — const int32 ElementCount = ScriptArrayHelper.Num();
400       Цикл — for (int32 ElementIndex = 0; ElementIndex < ElementCount; ++ElementIndex)
402         Вызывает AddReferencedObjectsFromPropertyInternal(InCollector, CastProp->Inner, ScriptArrayHelper.GetRawPtr(ElementIndex), InFlags, OutValueChanged)
406   Завершает вызов без значения
409 Если (const FSetProperty* CastProp = CastField<FSetProperty>(InProp))
411   Если (EnumHasAnyFlags(InFlags, EPyReferenceCollectorFlags::IncludeSets))
413     Цикл — for (int32 ArrIndex = 0; ArrIndex < InProp->ArrayDim; ++ArrIndex)
415       Объявляет — bool bSetValuesChanged = false;
416       Объявляет — FScriptSetHelper_InContainer ScriptSetHelper(CastProp, InBaseAddr, ArrIndex);
417       Цикл — for (FScriptSetHelper::FIterator It(ScriptSetHelper); It; ++It)
419         Вызывает AddReferencedObjectsFromPropertyInternal(InCollector, ScriptSetHelper.GetElementProperty(), ScriptSetHelper.GetElementPtr(It), InFlags, bSetValuesChanged)
422       Если (bSetValuesChanged)
424         Записывает в OutValueChanged значение true
425         Вызывает ScriptSetHelper.Rehash()
429   Завершает вызов без значения
432 Если (const FMapProperty* CastProp = CastField<FMapProperty>(InProp))
434   Если (EnumHasAnyFlags(InFlags, EPyReferenceCollectorFlags::IncludeMaps))
436     Цикл — for (int32 ArrIndex = 0; ArrIndex < InProp->ArrayDim; ++ArrIndex)
438       Объявляет — bool bMapKeysChanged = false;
439       Объявляет — bool bMapValuesChanged = false;
440       Объявляет — FScriptMapHelper_InContainer ScriptMapHelper(CastProp, InBaseAddr, ArrIndex);
442       Цикл — for (FScriptMapHelper::FIterator It(ScriptMapHelper); It; ++It)
445         Вызывает AddReferencedObjectsFromPropertyInternal(InCollector, ScriptMapHelper.GetKeyProperty(), ScriptMapHelper.GetPairPtr(It), InFlags, bMapKeysChanged)
446         Вызывает AddReferencedObjectsFromPropertyInternal(InCollector, ScriptMapHelper.GetValueProperty(), ScriptMapHelper.GetPairPtr(It), InFlags, bMapValuesChanged)
449       Если (bMapKeysChanged || bMapValuesChanged)
451         Записывает в OutValueChanged значение true
452         Если (bMapKeysChanged)
454           Вызывает ScriptMapHelper.Rehash()
459   Завершает вызов без значения
462 Если (const FOptionalProperty* CastProp = CastField<FOptionalProperty>(InProp))
464   Цикл — for (int32 ArrIndex = 0; ArrIndex < InProp->ArrayDim; ++ArrIndex)
466     Объявляет — void* ValuePtr = CastProp->ContainerPtrToValuePtr<void>(InBaseAddr, ArrIndex);
467     Если (CastProp->IsSet(ValuePtr))
469       Вызывает AddReferencedObjectsFromPropertyInternal(InCollector, CastProp->GetValueProperty(), CastProp->GetValuePointerForReadOrReplace(ValuePtr), InFlags, OutValueChanged)
472   Завершает вызов без значения
```

<a id="sym-315598"></a>

## FPyReferenceCollector::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.h, строка 34 · prototype

```
FPyReferenceCollector & FPyReferenceCollector::Get()
```

[Разбор связанной реализации](symbols-0316.md#sym-315572)

Комментарий исходника

```
Access the singleton instance
```

<a id="sym-315599"></a>

## FPyReferenceCollector::AddWrappedInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.h, строка 37 · prototype

```
void FPyReferenceCollector::AddWrappedInstance(FPyWrapperBase * InInstance)
```

[Разбор связанной реализации](symbols-0316.md#sym-315573)

Комментарий исходника

```
Add a wrapped instance so it can be reference collected
```

<a id="sym-315600"></a>

## FPyReferenceCollector::RemoveWrappedInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.h, строка 40 · prototype

```
void FPyReferenceCollector::RemoveWrappedInstance(FPyWrapperBase * InInstance)
```

[Разбор связанной реализации](symbols-0316.md#sym-315574)

Комментарий исходника

```
Remove a wrapped instance
```

<a id="sym-315601"></a>

## FPyReferenceCollector::PurgeUnrealObjectReferences

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.h, строка 43 · prototype

```
void FPyReferenceCollector::PurgeUnrealObjectReferences(const UObject * InObject,const bool bIncludeInnerObjects)
```

[Разбор связанной реализации](symbols-0316.md#sym-315577)

Комментарий исходника

```
Purge any Python references to the given UObject instance
```

<a id="sym-315602"></a>

## FPyReferenceCollector::PurgeUnrealObjectReferences

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.h, строка 46 · prototype

```
void FPyReferenceCollector::PurgeUnrealObjectReferences(const TArrayView<const UObject * > & InObjects,const bool bIncludeInnerObjects)
```

[Разбор связанной реализации](symbols-0316.md#sym-315578)

Комментарий исходника

```
Purge any Python references to the given UObject instances
```

<a id="sym-315603"></a>

## FPyReferenceCollector::PurgeUnrealGeneratedTypes

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.h, строка 49 · prototype

```
void FPyReferenceCollector::PurgeUnrealGeneratedTypes()
```

[Разбор связанной реализации](symbols-0316.md#sym-315580)

Комментарий исходника

```
Purge any Python references to any Unreal types generated from or for Python
```

<a id="sym-315604"></a>

## FPyReferenceCollector::Shutdown

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.h, строка 51 · prototype

```
void FPyReferenceCollector::Shutdown()
```

[Разбор связанной реализации](symbols-0316.md#sym-315591)

<a id="sym-315605"></a>

## FPyReferenceCollector::AddReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.h, строка 54 · prototype

```
void FPyReferenceCollector::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0316.md#sym-315575)

Комментарий исходника

```
~ FGCObject interface
```

<a id="sym-315606"></a>

## FPyReferenceCollector::GetReferencerName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.h, строка 55 · prototype

```
FString FPyReferenceCollector::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0316.md#sym-315576)

<a id="sym-315607"></a>

## FPyReferenceCollector::AddReferencedObjectsFromDelegate

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.h, строка 58 · prototype

```
void FPyReferenceCollector::AddReferencedObjectsFromDelegate(FReferenceCollector & InCollector,FScriptDelegate & InDelegate)
```

[Разбор связанной реализации](symbols-0316.md#sym-315592)

Комментарий исходника

```
Utility function to ARO a delegate instance
```

<a id="sym-315608"></a>

## FPyReferenceCollector::AddReferencedObjectsFromMulticastDelegate

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.h, строка 61 · prototype

```
void FPyReferenceCollector::AddReferencedObjectsFromMulticastDelegate(FReferenceCollector & InCollector,const FMulticastScriptDelegate & InDelegate)
```

[Разбор связанной реализации](symbols-0316.md#sym-315593)

Комментарий исходника

```
Utility function to ARO a multicast delegate instance
```

<a id="sym-315609"></a>

## FPyReferenceCollector::AddReferencedObjectsFromStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.h, строка 64 · prototype

```
void FPyReferenceCollector::AddReferencedObjectsFromStruct(FReferenceCollector & InCollector,const UStruct * InStruct,void * InStructAddr,const EPyReferenceCollectorFlags InFlags=EPyReferenceCollectorFlags::IncludeAll)
```

[Разбор связанной реализации](symbols-0316.md#sym-315594)

Комментарий исходника

```
Utility function to ARO all properties on a struct instance
```

<a id="sym-315610"></a>

## FPyReferenceCollector::AddReferencedObjectsFromProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.h, строка 67 · prototype

```
void FPyReferenceCollector::AddReferencedObjectsFromProperty(FReferenceCollector & InCollector,const FProperty * InProp,void * InBaseAddr,const EPyReferenceCollectorFlags InFlags=EPyReferenceCollectorFlags::IncludeAll)
```

[Разбор связанной реализации](symbols-0316.md#sym-315595)

Комментарий исходника

```
Utility function to ARO the given property instance
```

<a id="sym-315611"></a>

## FPyReferenceCollector::AddReferencedObjectsFromStructInternal

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.h, строка 71 · prototype

```
void FPyReferenceCollector::AddReferencedObjectsFromStructInternal(FReferenceCollector & InCollector,const UStruct * InStruct,void * InStructAddr,const EPyReferenceCollectorFlags InFlags,bool & OutValueChanged)
```

[Разбор связанной реализации](symbols-0316.md#sym-315596)

Комментарий исходника

```
Utility function to ARO all properties on a struct instance
```

<a id="sym-315612"></a>

## FPyReferenceCollector::AddReferencedObjectsFromPropertyInternal

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyReferenceCollector.h, строка 74 · prototype

```
void FPyReferenceCollector::AddReferencedObjectsFromPropertyInternal(FReferenceCollector & InCollector,const FProperty * InProp,void * InBaseAddr,const EPyReferenceCollectorFlags InFlags,bool & OutValueChanged)
```

[Разбор связанной реализации](symbols-0316.md#sym-315597)

Комментарий исходника

```
Utility function to ARO the given property instance
```

<a id="sym-315613"></a>

## PySlateUtil::RegisterSlateTickCallback

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PySlate.cpp, строка 26 · function

```
FPyDelegateHandle * PySlateUtil::RegisterSlateTickCallback(FSlateApplication::FSlateTickEvent & InSlateTickEvent,TArray<FDelegateHandle> & InOutPythonCallbackHandles,PyObject * InPyCallable)
```

AST · строки 26–54

```
29 Объявляет — FDelegateHandle TickEventDelegateHandle = InSlateTickEvent.AddLambda([PyCallable = FPyAutoGILPtr(FPyObjectPtr::NewReference(InPyCallable))](const float InDeltaTime) mutable { if (!PyUtil::CanTickPython()) { return; } FPyScopedGIL GIL; FPyObjectPtr PyArgs = FPyObjectPtr::StealReference(PyTuple_New(1)); PyTuple_SetItem(PyArgs, 0, PyConversion::Pythonize(InDeltaTime)); // SetItem steals the reference FPyObjectPtr Result = FPyObjectPtr::StealReference(PyObject_CallObject(PyCallable.Get().GetPtr(), PyArgs)); if (!Result) { PyUtil::LogPythonError(); } });
48 Если (TickEventDelegateHandle.IsValid())
50   Вызывает InOutPythonCallbackHandles.Add(TickEventDelegateHandle)
53 Возвращает FPyDelegateHandle::CreateInstance(TickEventDelegateHandle)
```

<a id="sym-315614"></a>

## PySlateUtil::RegisterSlateTickCallback::__anon3fc6997a0102

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PySlate.cpp, строка 30 · function

```
PySlateUtil::RegisterSlateTickCallback::__anon3fc6997a0102(const float InDeltaTime)
```

Лямбда AST · строки 30–46

```
29 Захват лямбды — [PyCallable = FPyAutoGILPtr(FPyObjectPtr::NewReference(InPyCallable))]
31 Если (!PyUtil::CanTickPython())
33   Завершает вызов без значения
36 Объявляет — FPyScopedGIL GIL;
38 Объявляет — FPyObjectPtr PyArgs = FPyObjectPtr::StealReference(PyTuple_New(1));
39 Вызывает PyTuple_SetItem(PyArgs, 0, PyConversion::Pythonize(InDeltaTime))
41 Объявляет — FPyObjectPtr Result = FPyObjectPtr::StealReference(PyObject_CallObject(PyCallable.Get().GetPtr(), PyArgs));
42 Если (!Result)
44   Вызывает PyUtil::LogPythonError()
```

<a id="sym-315615"></a>

## PySlateUtil::UnregisterSlateTickCallback

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PySlate.cpp, строка 56 · function

```
bool PySlateUtil::UnregisterSlateTickCallback(FSlateApplication::FSlateTickEvent & InSlateTickEvent,TArray<FDelegateHandle> & InOutPythonCallbackHandles,PyObject * InCallbackHandle)
```

AST · строки 56–72

```
58 Объявляет — FPyDelegateHandlePtr PyTickEventDelegateHandle = FPyDelegateHandlePtr::StealReference(FPyDelegateHandle::CastPyObject(InCallbackHandle));
59 Если (!PyTickEventDelegateHandle)
61   Возвращает false
64 Объявляет — FDelegateHandle& TickEventDelegateHandle = PyTickEventDelegateHandle->Value;
65 Если (TickEventDelegateHandle.IsValid())
67   Вызывает InOutPythonCallbackHandles.Remove(TickEventDelegateHandle)
68   Вызывает InSlateTickEvent.Remove(TickEventDelegateHandle)
71 Возвращает true
```

<a id="sym-315616"></a>

## PySlateUtil::ClearSlateTickCallbacks

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PySlate.cpp, строка 74 · function

```
void PySlateUtil::ClearSlateTickCallbacks(FSlateApplication::FSlateTickEvent & InSlateTickEvent,TArray<FDelegateHandle> & InOutPythonCallbackHandles)
```

AST · строки 74–81

```
76 Перебор — for (const FDelegateHandle& Handle : InOutPythonCallbackHandles)
78   Вызывает InSlateTickEvent.Remove(Handle)
80 Вызывает InOutPythonCallbackHandles.Empty()
```

<a id="sym-315617"></a>

## PySlate::RegisterSlatePreTickCallback

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PySlate.cpp, строка 88 · function

```
PyObject * PySlate::RegisterSlatePreTickCallback(PyObject * InSelf,PyObject * InArgs)
```

AST · строки 88–103

```
90 Объявляет — PyObject* PyObj = nullptr;
91 Если (!PyArg_ParseTuple(InArgs, "O:register_slate_pre_tick_callback", &PyObj))
93   Возвращает nullptr
95 Вызывает check(PyObj)
97 Если (FSlateApplication::IsInitialized())
99   Возвращает (PyObject*)PySlateUtil::RegisterSlateTickCallback(FSlateApplication::Get().OnPreTick(), PySlateUtil::PythonPreTickCallbackHandles, PyObj)
102 Возвращает (PyObject*)FPyDelegateHandle::CreateInstance(FDelegateHandle())
```

<a id="sym-315618"></a>

## PySlate::UnregisterSlatePreTickCallback

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PySlate.cpp, строка 105 · function

```
PyObject * PySlate::UnregisterSlatePreTickCallback(PyObject * InSelf,PyObject * InArgs)
```

AST · строки 105–121

```
107 Объявляет — PyObject* PyObj = nullptr;
108 Если (!PyArg_ParseTuple(InArgs, "O:unregister_slate_pre_tick_callback", &PyObj))
110   Возвращает nullptr
112 Вызывает check(PyObj)
114 Если (FSlateApplication::IsInitialized() && !PySlateUtil::UnregisterSlateTickCallback(FSlateApplication::Get().OnPreTick(), PySlateUtil::PythonPreTickCallbackHandles, PyObj))
116   Вызывает PyUtil::SetPythonError(PyExc_TypeError, TEXT("unregister_slate_pre_tick_callback"), *FString::Printf(TEXT("Failed to convert argument '%s' to '_DelegateHandle'"), *PyUtil::GetFriendlyTypename(PyObj)))
117   Возвращает nullptr
120 Операция — Py_RETURN_NONE
```

<a id="sym-315619"></a>

## PySlate::RegisterSlatePostTickCallback

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PySlate.cpp, строка 123 · function

```
PyObject * PySlate::RegisterSlatePostTickCallback(PyObject * InSelf,PyObject * InArgs)
```

AST · строки 123–138

```
125 Объявляет — PyObject* PyObj = nullptr;
126 Если (!PyArg_ParseTuple(InArgs, "O:register_slate_post_tick_callback", &PyObj))
128   Возвращает nullptr
130 Вызывает check(PyObj)
132 Если (FSlateApplication::IsInitialized())
134   Возвращает (PyObject*)PySlateUtil::RegisterSlateTickCallback(FSlateApplication::Get().OnPostTick(), PySlateUtil::PythonPostTickCallbackHandles, PyObj)
137 Возвращает (PyObject*)FPyDelegateHandle::CreateInstance(FDelegateHandle())
```

<a id="sym-315620"></a>

## PySlate::UnregisterSlatePostTickCallback

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PySlate.cpp, строка 140 · function

```
PyObject * PySlate::UnregisterSlatePostTickCallback(PyObject * InSelf,PyObject * InArgs)
```

AST · строки 140–156

```
142 Объявляет — PyObject* PyObj = nullptr;
143 Если (!PyArg_ParseTuple(InArgs, "O:unregister_slate_post_tick_callback", &PyObj))
145   Возвращает nullptr
147 Вызывает check(PyObj)
149 Если (FSlateApplication::IsInitialized() && !PySlateUtil::UnregisterSlateTickCallback(FSlateApplication::Get().OnPostTick(), PySlateUtil::PythonPostTickCallbackHandles, PyObj))
151   Вызывает PyUtil::SetPythonError(PyExc_TypeError, TEXT("unregister_slate_post_tick_callback"), *FString::Printf(TEXT("Failed to convert argument '%s' to '_DelegateHandle'"), *PyUtil::GetFriendlyTypename(PyObj)))
152   Возвращает nullptr
155 Операция — Py_RETURN_NONE
```

<a id="sym-315621"></a>

## PySlate::ParentExternalWindowToSlate

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PySlate.cpp, строка 158 · function

```
PyObject * PySlate::ParentExternalWindowToSlate(PyObject * InSelf,PyObject * InArgs)
```

AST · строки 158–195

```
160 Объявляет — PyObject* PyExternalWindowHandle = nullptr;
161 Объявляет — PyObject* PyParentWindowSearchMethod = nullptr;
162 Если (!PyArg_ParseTuple(InArgs, "O|O:parent_external_window_to_slate", &PyExternalWindowHandle, &PyParentWindowSearchMethod))
164   Возвращает nullptr
166 Вызывает check(PyExternalWindowHandle)
168 Объявляет — void* ExternalWindowHandle = nullptr;
169 Если (!PyConversion::Nativize(PyExternalWindowHandle, ExternalWindowHandle))
171   Вызывает PyUtil::SetPythonError(PyExc_TypeError, TEXT("parent_external_window_to_slate"), *FString::Printf(TEXT("Failed to convert argument '%s' to 'void*'"), *PyUtil::GetFriendlyTypename(PyExternalWindowHandle)))
172   Возвращает nullptr
175 Объявляет — static const UEnum* ParentWindowSearchMethodEnum = StaticEnum<ESlateParentWindowSearchMethod>();
176 Объявляет — ESlateParentWindowSearchMethod ParentWindowSearchMethod = ESlateParentWindowSearchMethod::ActiveWindow;
177 Если (PyParentWindowSearchMethod && !PyConversion::NativizeEnumEntry(PyParentWindowSearchMethod, ParentWindowSearchMethodEnum, ParentWindowSearchMethod))
179   Вызывает PyUtil::SetPythonError(PyExc_TypeError, TEXT("parent_external_window_to_slate"), *FString::Printf(TEXT("Failed to convert argument '%s' to 'SlateParentWindowSearchMethod'"), *PyUtil::GetFriendlyTypename(PyParentWindowSearchMethod)))
180   Возвращает nullptr
183 Если (FSlateApplication::IsInitialized())
185   Объявляет — const void* SlateParentWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr, ParentWindowSearchMethod);
186   Если (SlateParentWindowHandle && ExternalWindowHandle)
188     Ветка препроцессора — #if PLATFORM_WINDOWS
189       Вызывает ::SetWindowLongPtr((HWND)ExternalWindowHandle, -8/*GWL_HWNDPARENT*/, (LONG_PTR)SlateParentWindowHandle)
194 Операция — Py_RETURN_NONE
```

<a id="sym-315622"></a>

## PySlate::InitializeModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PySlate.cpp, строка 206 · function

```
void PySlate::InitializeModule()
```

AST · строки 206–215

```
208 Объявляет — PyGenUtil::FNativePythonModule NativePythonModule;
209 Записывает в NativePythonModule.PyModuleMethods значение PySlateMethods
211 Записывает в NativePythonModule.PyModule значение PyImport_AddModule("_unreal_slate")
212 Вызывает PyModule_AddFunctions(NativePythonModule.PyModule, PySlateMethods)
214 Вызывает FPyWrapperTypeRegistry::Get().RegisterNativePythonModule(MoveTemp(NativePythonModule))
```

<a id="sym-315623"></a>

## PySlate::ShutdownModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PySlate.cpp, строка 217 · function

```
void PySlate::ShutdownModule()
```

AST · строки 217–226

```
220 Если (FSlateApplication::IsInitialized())
222   Объявляет — FSlateApplication& SlateApplication = FSlateApplication::Get();
223   Вызывает PySlateUtil::ClearSlateTickCallbacks(SlateApplication.OnPreTick(), PySlateUtil::PythonPreTickCallbackHandles)
224   Вызывает PySlateUtil::ClearSlateTickCallbacks(SlateApplication.OnPostTick(), PySlateUtil::PythonPostTickCallbackHandles)
```

<a id="sym-315624"></a>

## PySlate::InitializeModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PySlate.h, строка 13 · prototype

```
void PySlate::InitializeModule()
```

[Разбор связанной реализации](symbols-0316.md#sym-315622)

<a id="sym-315625"></a>

## PySlate::ShutdownModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PySlate.h, строка 14 · prototype

```
void PySlate::ShutdownModule()
```

[Разбор связанной реализации](symbols-0316.md#sym-315623)

<a id="sym-315626"></a>

## FPyTestStruct::FPyTestStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 8 · function

```
FPyTestStruct::FPyTestStruct()
```

AST · строки 8–17

```
10 Записывает в Bool значение false
11 Записывает в Int значение 0
12 Записывает в Float значение 0.0f
13 Записывает в Enum значение EPyTestEnum::One
14 Записывает в LegacyInt_DEPRECATED значение 0
15 Записывает в BoolInstanceOnly значение false
16 Записывает в BoolDefaultsOnly значение false
```

<a id="sym-315627"></a>

## UPyTestStructLibrary::IsBoolSet

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 19 · function

```
bool UPyTestStructLibrary::IsBoolSet(const FPyTestStruct & InStruct)
```

AST · строки 19–22

```
21 Возвращает InStruct.Bool
```

<a id="sym-315628"></a>

## UPyTestStructLibrary::LegacyIsBoolSet

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 24 · function

```
bool UPyTestStructLibrary::LegacyIsBoolSet(const FPyTestStruct & InStruct)
```

Возвращает результат IsBoolSet с аргументами InStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает IsBoolSet(InStruct)
```

<a id="sym-315629"></a>

## UPyTestStructLibrary::GetConstantValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 29 · function

```
int32 UPyTestStructLibrary::GetConstantValue()
```

AST · строки 29–32

```
31 Возвращает 10
```

<a id="sym-315630"></a>

## UPyTestStructLibrary::AddInt

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 34 · function

```
FPyTestStruct UPyTestStructLibrary::AddInt(const FPyTestStruct & InStruct,const int32 InValue)
```

AST · строки 34–39

```
36 Объявляет — FPyTestStruct Result = InStruct;
37 Обновляет Result.Int операцией += с InValue
38 Возвращает Result
```

<a id="sym-315631"></a>

## UPyTestStructLibrary::AddFloat

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 41 · function

```
FPyTestStruct UPyTestStructLibrary::AddFloat(const FPyTestStruct & InStruct,const float InValue)
```

AST · строки 41–46

```
43 Объявляет — FPyTestStruct Result = InStruct;
44 Обновляет Result.Float операцией += с InValue
45 Возвращает Result
```

<a id="sym-315632"></a>

## UPyTestStructLibrary::AddStr

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 48 · function

```
FPyTestStruct UPyTestStructLibrary::AddStr(const FPyTestStruct & InStruct,const FString & InValue)
```

AST · строки 48–53

```
50 Объявляет — FPyTestStruct Result = InStruct;
51 Обновляет Result.String операцией += с InValue
52 Возвращает Result
```

<a id="sym-315633"></a>

## UPyTestStructLibrary::SetBoolMutable

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 55 · function

```
void UPyTestStructLibrary::SetBoolMutable(const FPyTestStruct & InStruct)
```

Выполняет присваивание InStruct.BoolMutable из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–58

```
57 Записывает в InStruct.BoolMutable значение true
```

<a id="sym-315634"></a>

## UPyTestStructLibrary::ClearBoolMutable

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 60 · function

```
void UPyTestStructLibrary::ClearBoolMutable(const FPyTestStruct & InStruct)
```

Выполняет присваивание InStruct.BoolMutable из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–63

```
62 Записывает в InStruct.BoolMutable значение false
```

<a id="sym-315635"></a>

## UPyTestStructLibrary::SetBoolMutableViaRef

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 65 · function

```
void UPyTestStructLibrary::SetBoolMutableViaRef(FPyTestStruct & InStruct)
```

Выполняет присваивание InStruct.BoolMutable из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–68

```
67 Записывает в InStruct.BoolMutable значение true
```

<a id="sym-315636"></a>

## UPyTestStructLibrary::ClearBoolMutableViaRef

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 70 · function

```
void UPyTestStructLibrary::ClearBoolMutableViaRef(FPyTestStruct & InStruct)
```

Выполняет присваивание InStruct.BoolMutable из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–73

```
72 Записывает в InStruct.BoolMutable значение false
```

<a id="sym-315637"></a>

## UPyTestInterface::UPyTestInterface

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 75 · function

```
UPyTestInterface::UPyTestInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 75–78

```
76 Инициализирует — : Super(ObjectInitializer)
77 Пустое тело функции.
```

<a id="sym-315638"></a>

## UPyTestChildInterface::UPyTestChildInterface

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 80 · function

```
UPyTestChildInterface::UPyTestChildInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 80–83

```
81 Инициализирует — : Super(ObjectInitializer)
82 Пустое тело функции.
```

<a id="sym-315639"></a>

## UPyTestOtherInterface::UPyTestOtherInterface

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 85 · function

```
UPyTestOtherInterface::UPyTestOtherInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 85–88

```
86 Инициализирует — : Super(ObjectInitializer)
87 Пустое тело функции.
```

<a id="sym-315640"></a>

## UPyTestObject::UPyTestObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 90 · function

```
UPyTestObject::UPyTestObject()
```

AST · строки 90–94

```
92 Вызывает StructArray.AddDefaulted()
93 Вызывает StructArray.AddDefaulted()
```

<a id="sym-315641"></a>

## UPyTestObject::FuncBlueprintNative_Implementation

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 96 · function

```
int32 UPyTestObject::FuncBlueprintNative_Implementation(const int32 InValue) const
```

AST · строки 96–99

```
98 Возвращает InValue
```

<a id="sym-315642"></a>

## UPyTestObject::FuncBlueprintNativeRef_Implementation

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 101 · function

```
void UPyTestObject::FuncBlueprintNativeRef_Implementation(FPyTestStruct & InOutStruct) const
```

AST · строки 101–103

```
102 Пустое тело функции.
```

<a id="sym-315643"></a>

## UPyTestObject::CallFuncBlueprintImplementable

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 105 · function

```
int32 UPyTestObject::CallFuncBlueprintImplementable(const int32 InValue) const
```

Возвращает результат FuncBlueprintImplementable с аргументами InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает FuncBlueprintImplementable(InValue)
```

<a id="sym-315644"></a>

## UPyTestObject::CallFuncBlueprintImplementablePackedGetter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 110 · function

```
bool UPyTestObject::CallFuncBlueprintImplementablePackedGetter(int32 & OutValue) const
```

Возвращает результат FuncBlueprintImplementablePackedGetter с аргументами OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает FuncBlueprintImplementablePackedGetter(OutValue)
```

<a id="sym-315645"></a>

## UPyTestObject::CallFuncBlueprintNative

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 115 · function

```
int32 UPyTestObject::CallFuncBlueprintNative(const int32 InValue) const
```

Возвращает результат FuncBlueprintNative с аргументами InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает FuncBlueprintNative(InValue)
```

<a id="sym-315646"></a>

## UPyTestObject::CallFuncBlueprintNativeRef

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 120 · function

```
void UPyTestObject::CallFuncBlueprintNativeRef(FPyTestStruct & InOutStruct) const
```

Возвращает результат FuncBlueprintNativeRef с аргументами InOutStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает FuncBlueprintNativeRef(InOutStruct)
```

<a id="sym-315647"></a>

## UPyTestObject::FuncTakingPyTestStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 125 · function

```
void UPyTestObject::FuncTakingPyTestStruct(const FPyTestStruct & InStruct) const
```

AST · строки 125–127

```
126 Пустое тело функции.
```

<a id="sym-315648"></a>

## UPyTestObject::FuncTakingPyTestChildStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 129 · function

```
void UPyTestObject::FuncTakingPyTestChildStruct(const FPyTestChildStruct & InStruct) const
```

AST · строки 129–131

```
130 Пустое тело функции.
```

<a id="sym-315649"></a>

## UPyTestObject::LegacyFuncTakingPyTestStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 133 · function

```
void UPyTestObject::LegacyFuncTakingPyTestStruct(const FPyTestStruct & InStruct) const
```

Передаёт управление FuncTakingPyTestStruct с аргументами InStruct. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает FuncTakingPyTestStruct(InStruct)
```

<a id="sym-315650"></a>

## UPyTestObject::FuncTakingPyTestStructDefault

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 138 · function

```
void UPyTestObject::FuncTakingPyTestStructDefault(const FPyTestStruct & InStruct)
```

AST · строки 138–140

```
139 Пустое тело функции.
```

<a id="sym-315651"></a>

## UPyTestObject::FuncTakingPyTestDelegate

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 142 · function

```
int32 UPyTestObject::FuncTakingPyTestDelegate(const FPyTestDelegate & InDelegate,const int32 InValue) const
```

AST · строки 142–145

```
144 Возвращает InDelegate.IsBound() ? InDelegate.Execute(InValue) : INDEX_NONE
```

<a id="sym-315652"></a>

## UPyTestObject::FuncTakingFieldPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 147 · function

```
void UPyTestObject::FuncTakingFieldPath(const TFieldPath<FProperty> & InFieldPath)
```

Выполняет присваивание FieldPath из InFieldPath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 147–150

```
149 Записывает в FieldPath значение InFieldPath
```

<a id="sym-315653"></a>

## UPyTestObject::DelegatePropertyCallback

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 152 · function

```
int32 UPyTestObject::DelegatePropertyCallback(const int32 InValue) const
```

AST · строки 152–160

```
154 Если (InValue != Int)
156   Вызывает UE_LOGF(LogPython, Error, "Given value (%d) did not match the Int property value (%d)", InValue, Int)
159 Возвращает InValue
```

<a id="sym-315654"></a>

## UPyTestObject::MulticastDelegatePropertyCallback

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 162 · function

```
void UPyTestObject::MulticastDelegatePropertyCallback(FString InStr) const
```

AST · строки 162–168

```
164 Если (InStr != String)
166   Вызывает UE_LOGF(LogPython, Error, "Given value (%ls) did not match the String property value (%ls)", *InStr, *String)
```

<a id="sym-315655"></a>

## UPyTestObject::ReturnArray

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 170 · function

```
TArray<int32> UPyTestObject::ReturnArray()
```

AST · строки 170–175

```
172 Объявляет — TArray<int32> TmpArray;
173 Вызывает TmpArray.Add(10)
174 Возвращает TmpArray
```

<a id="sym-315656"></a>

## UPyTestObject::ReturnSet

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 177 · function

```
TSet<int32> UPyTestObject::ReturnSet()
```

AST · строки 177–182

```
179 Объявляет — TSet<int32> TmpSet;
180 Вызывает TmpSet.Add(10)
181 Возвращает TmpSet
```

<a id="sym-315657"></a>

## UPyTestObject::ReturnMap

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 184 · function

```
TMap<int32,bool> UPyTestObject::ReturnMap()
```

AST · строки 184–189

```
186 Объявляет — TMap<int32, bool> TmpMap;
187 Вызывает TmpMap.Add(10, true)
188 Возвращает TmpMap
```

<a id="sym-315658"></a>

## UPyTestObject::ReturnFieldPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 191 · function

```
TFieldPath<FProperty> UPyTestObject::ReturnFieldPath()
```

AST · строки 191–194

```
193 Возвращает TFieldPath<FProperty>(UPyTestObject::StaticClass()->FindPropertyByName(TEXT("FieldPath")))
```

<a id="sym-315659"></a>

## UPyTestObject::EmitScriptError

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 196 · function

```
void UPyTestObject::EmitScriptError()
```

AST · строки 196–199

```
198 Вызывает FFrame::KismetExecutionMessage(TEXT("EmitScriptError was called"), ELogVerbosity::Error)
```

<a id="sym-315660"></a>

## UPyTestObject::EmitScriptWarning

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 201 · function

```
void UPyTestObject::EmitScriptWarning()
```

AST · строки 201–204

```
203 Вызывает FFrame::KismetExecutionMessage(TEXT("EmitScriptWarning was called"), ELogVerbosity::Warning)
```

<a id="sym-315661"></a>

## UPyTestObject::GetConstantValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 206 · function

```
int32 UPyTestObject::GetConstantValue()
```

AST · строки 206–209

```
208 Возвращает 10
```

<a id="sym-315662"></a>

## UPyTestObject::FuncInterface

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 211 · function

```
int32 UPyTestObject::FuncInterface(const int32 InValue) const
```

AST · строки 211–214

```
213 Возвращает InValue
```

<a id="sym-315663"></a>

## UPyTestObject::FuncInterfaceChild

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 216 · function

```
int32 UPyTestObject::FuncInterfaceChild(const int32 InValue) const
```

AST · строки 216–219

```
218 Возвращает InValue
```

<a id="sym-315664"></a>

## UPyTestObject::FuncInterfaceOther

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 221 · function

```
int32 UPyTestObject::FuncInterfaceOther(const int32 InValue) const
```

AST · строки 221–224

```
223 Возвращает InValue
```

<a id="sym-315665"></a>

## UPyTestObjectLibrary::IsBoolSet

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 226 · function

```
bool UPyTestObjectLibrary::IsBoolSet(const UPyTestObject * InObj)
```

AST · строки 226–229

```
228 Возвращает InObj->Bool
```

<a id="sym-315666"></a>

## UPyTestObjectLibrary::GetOtherConstantValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 231 · function

```
int32 UPyTestObjectLibrary::GetOtherConstantValue()
```

AST · строки 231–234

```
233 Возвращает 20
```

<a id="sym-315667"></a>

## UPyTestTypeHint::GetStringConst

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 237 · function

```
FString UPyTestTypeHint::GetStringConst()
```

Возвращает результат FString с аргументами "Foo". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает FString("Foo")
```

<a id="sym-315668"></a>

## UPyTestTypeHint::GetIntConst

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 242 · function

```
int32 UPyTestTypeHint::GetIntConst()
```

AST · строки 242–245

```
244 Возвращает 777
```

<a id="sym-315669"></a>

## UPyTestTypeHint::UPyTestTypeHint

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 248 · function

```
UPyTestTypeHint::UPyTestTypeHint()
```

AST · строки 248–251

```
250 Записывает в ObjectProp значение NewObject<UPyTestObject>()
```

<a id="sym-315670"></a>

## UPyTestTypeHint::UPyTestTypeHint

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 253 · function

```
UPyTestTypeHint::UPyTestTypeHint(bool bParam1,int32 Param2,float Param3,const FString & Param4,const FText & Param5)
```

AST · строки 253–260

```
254 Инициализирует — : BoolProp(bParam1) , IntProp(Param2) , FloatProp(Param3) , StringProp(Param4) , TextProp(Param5)
259 Пустое тело функции.
```

<a id="sym-315671"></a>

## UPyTestTypeHint::CheckBoolTypeHints

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 262 · function

```
bool UPyTestTypeHint::CheckBoolTypeHints(bool bParam1,bool bParam2,bool bParam3)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 262–265

```
264 Возвращает true
```

<a id="sym-315672"></a>

## UPyTestTypeHint::CheckIntegerTypeHints

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 267 · function

```
int32 UPyTestTypeHint::CheckIntegerTypeHints(uint8 Param1,int32 Param2,int64 Param3)
```

AST · строки 267–270

```
269 Возвращает 0
```

<a id="sym-315673"></a>

## UPyTestTypeHint::CheckFloatTypeHints

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 272 · function

```
double UPyTestTypeHint::CheckFloatTypeHints(float Param1,double Param2,float Param3,double Param4)
```

AST · строки 272–275

```
274 Возвращает 0.0
```

<a id="sym-315674"></a>

## UPyTestTypeHint::CheckEnumTypeHints

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 277 · function

```
EPyTestEnum UPyTestTypeHint::CheckEnumTypeHints(EPyTestEnum Param1,EPyTestEnum Param2)
```

AST · строки 277–280

```
279 Возвращает EPyTestEnum::One
```

<a id="sym-315675"></a>

## UPyTestTypeHint::CheckStringTypeHints

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 282 · function

```
FString UPyTestTypeHint::CheckStringTypeHints(const FString & Param1,const FString & Param2)
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–285

```
284 Возвращает FString()
```

<a id="sym-315676"></a>

## UPyTestTypeHint::CheckNameTypeHints

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 287 · function

```
FName UPyTestTypeHint::CheckNameTypeHints(const FName & Param1,const FName & Param2)
```

Возвращает результат FName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–290

```
289 Возвращает FName()
```

<a id="sym-315677"></a>

## UPyTestTypeHint::CheckTextTypeHints

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 292 · function

```
FText UPyTestTypeHint::CheckTextTypeHints(const FText & Param1,const FText & Param2)
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–295

```
294 Возвращает FText::GetEmpty()
```

<a id="sym-315678"></a>

## UPyTestTypeHint::CheckFieldPathTypeHints

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 297 · function

```
TFieldPath<FProperty> UPyTestTypeHint::CheckFieldPathTypeHints(const TFieldPath<FProperty> Param1)
```

AST · строки 297–300

```
299 Возвращает TFieldPath<FProperty>()
```

<a id="sym-315679"></a>

## UPyTestTypeHint::CheckStructTypeHints

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 302 · function

```
FPyTestStruct UPyTestTypeHint::CheckStructTypeHints(const FPyTestStruct & Param1,const FPyTestStruct & Param2)
```

Возвращает результат FPyTestStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает FPyTestStruct()
```

<a id="sym-315680"></a>

## UPyTestTypeHint::CheckObjectTypeHints

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 307 · function

```
UPyTestObject * UPyTestTypeHint::CheckObjectTypeHints(const UPyTestObject * Param1,const UPyTestObject * Param3)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 307–310

```
309 Возвращает nullptr
```

<a id="sym-315681"></a>

## UPyTestTypeHint::CheckArrayTypeHints

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 312 · function

```
TArray<FText> UPyTestTypeHint::CheckArrayTypeHints(const TArray<FString> & Param1,const TArray<FName> & Param2,const TArray<FText> & Param3,const TArray<UObject * > & Param4)
```

AST · строки 312–315

```
314 Возвращает TArray<FText>()
```

<a id="sym-315682"></a>

## UPyTestTypeHint::CheckSetTypeHints

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 317 · function

```
TSet<FName> UPyTestTypeHint::CheckSetTypeHints(const TSet<FString> & Param1,const TSet<FName> & Param2,const TSet<UObject * > & Param4)
```

AST · строки 317–320

```
319 Возвращает TSet<FName>()
```

<a id="sym-315683"></a>

## UPyTestTypeHint::CheckMapTypeHints

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 322 · function

```
TMap<FString,UObject * > UPyTestTypeHint::CheckMapTypeHints(const TMap<int,FString> & Param1,const TMap<int,FName> & Param2,const TMap<int,FText> & Param3,const TMap<int,UObject * > & Param4)
```

AST · строки 322–325

```
324 Возвращает TMap<FString, UObject*>()
```

<a id="sym-315684"></a>

## UPyTestTypeHint::CheckDelegateTypeHints

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 327 · function

```
FPyTestDelegate & UPyTestTypeHint::CheckDelegateTypeHints(const FPyTestDelegate & Param1)
```

Границы Ctags · строки 327–330

```
329 Возвращает DelegateProp
```

<a id="sym-315685"></a>

## UPyTestTypeHint::CheckStaticFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 332 · function

```
bool UPyTestTypeHint::CheckStaticFunction(bool Param1,int32 Param2,double Param3,const FString & Param4)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 332–335

```
334 Возвращает true
```

<a id="sym-315686"></a>

## UPyTestTypeHint::CheckTupleReturnType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.cpp, строка 337 · function

```
int UPyTestTypeHint::CheckTupleReturnType(FString & InOutString)
```

AST · строки 337–341

```
339 Записывает в InOutString значение TEXT("Foo")
340 Возвращает 0
```

<a id="sym-315687"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 14 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam(int32,FPyTestDelegate,int32,InValue)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (int32,FPyTestDelegate,int32,InValue). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:55  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name))
```

<a id="sym-315688"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 19 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FPyTestMulticastDelegate,FString,InStr)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FPyTestMulticastDelegate,FString,InStr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-315689"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 24 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FPyTestSlateTickDelegate,float,InDeltaTime)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FPyTestSlateTickDelegate,float,InDeltaTime). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-315690"></a>

## FPyTestStruct::FPyTestStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 45 · prototype

```
FPyTestStruct::FPyTestStruct()
```

[Разбор связанной реализации](symbols-0316.md#sym-315626)

<a id="sym-315691"></a>

## UPyTestStructLibrary::IsBoolSet

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 120 · prototype

```
bool UPyTestStructLibrary::IsBoolSet(const FPyTestStruct & InStruct)
```

[Разбор связанной реализации](symbols-0316.md#sym-315627)

<a id="sym-315692"></a>

## UPyTestStructLibrary::LegacyIsBoolSet

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 123 · prototype

```
bool UPyTestStructLibrary::LegacyIsBoolSet(const FPyTestStruct & InStruct)
```

[Разбор связанной реализации](symbols-0316.md#sym-315628)

<a id="sym-315693"></a>

## UPyTestStructLibrary::GetConstantValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 126 · prototype

```
int32 UPyTestStructLibrary::GetConstantValue()
```

[Разбор связанной реализации](symbols-0316.md#sym-315629)

<a id="sym-315694"></a>

## UPyTestStructLibrary::AddInt

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 129 · prototype

```
FPyTestStruct UPyTestStructLibrary::AddInt(const FPyTestStruct & InStruct,const int32 InValue)
```

[Разбор связанной реализации](symbols-0316.md#sym-315630)

<a id="sym-315695"></a>

## UPyTestStructLibrary::AddFloat

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 132 · prototype

```
FPyTestStruct UPyTestStructLibrary::AddFloat(const FPyTestStruct & InStruct,const float InValue)
```

[Разбор связанной реализации](symbols-0316.md#sym-315631)

<a id="sym-315696"></a>

## UPyTestStructLibrary::AddStr

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 135 · prototype

```
FPyTestStruct UPyTestStructLibrary::AddStr(const FPyTestStruct & InStruct,const FString & InValue)
```

[Разбор связанной реализации](symbols-0316.md#sym-315632)

<a id="sym-315697"></a>

## UPyTestStructLibrary::SetBoolMutable

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 138 · prototype

```
void UPyTestStructLibrary::SetBoolMutable(const FPyTestStruct & InStruct)
```

[Разбор связанной реализации](symbols-0316.md#sym-315633)

<a id="sym-315698"></a>

## UPyTestStructLibrary::ClearBoolMutable

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 141 · prototype

```
void UPyTestStructLibrary::ClearBoolMutable(const FPyTestStruct & InStruct)
```

[Разбор связанной реализации](symbols-0316.md#sym-315634)

<a id="sym-315699"></a>

## UPyTestStructLibrary::SetBoolMutableViaRef

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 144 · prototype

```
void UPyTestStructLibrary::SetBoolMutableViaRef(FPyTestStruct & InStruct)
```

[Разбор связанной реализации](symbols-0316.md#sym-315635)

<a id="sym-315700"></a>

## UPyTestStructLibrary::ClearBoolMutableViaRef

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 147 · prototype

```
void UPyTestStructLibrary::ClearBoolMutableViaRef(FPyTestStruct & InStruct)
```

[Разбор связанной реализации](symbols-0316.md#sym-315636)

<a id="sym-315701"></a>

## UPyTestObject::UPyTestObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 172 · prototype

```
UPyTestObject::UPyTestObject()
```

[Разбор связанной реализации](symbols-0316.md#sym-315640)

<a id="sym-315702"></a>

## UPyTestObject::FuncBlueprintImplementable

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 238 · prototype

```
int32 UPyTestObject::FuncBlueprintImplementable(const int32 InValue) const
```

Явное объявление · строки 238–238

```
238 Объявляет событие UPyTestObject::FuncBlueprintImplementable для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-315703"></a>

## UPyTestObject::FuncBlueprintImplementablePackedGetter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 241 · prototype

```
bool UPyTestObject::FuncBlueprintImplementablePackedGetter(int32 & OutValue) const
```

Явное объявление · строки 241–241

```
241 Объявляет событие UPyTestObject::FuncBlueprintImplementablePackedGetter для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-315704"></a>

## UPyTestObject::FuncBlueprintNative

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 244 · prototype

```
int32 UPyTestObject::FuncBlueprintNative(const int32 InValue) const
```

Явное объявление · строки 244–244

```
244 Событие UPyTestObject::FuncBlueprintNative допускает переопределение в Blueprint. Нативная точка реализации — FuncBlueprintNative_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0316.md#sym-315641)

<a id="sym-315705"></a>

## UPyTestObject::FuncBlueprintNativeRef

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 247 · prototype

```
void UPyTestObject::FuncBlueprintNativeRef(FPyTestStruct & InOutStruct) const
```

Явное объявление · строки 247–247

```
247 Событие UPyTestObject::FuncBlueprintNativeRef допускает переопределение в Blueprint. Нативная точка реализации — FuncBlueprintNativeRef_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0316.md#sym-315642)

<a id="sym-315706"></a>

## UPyTestObject::CallFuncBlueprintImplementable

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 250 · prototype

```
int32 UPyTestObject::CallFuncBlueprintImplementable(const int32 InValue) const
```

[Разбор связанной реализации](symbols-0316.md#sym-315643)

<a id="sym-315707"></a>

## UPyTestObject::CallFuncBlueprintImplementablePackedGetter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 253 · prototype

```
bool UPyTestObject::CallFuncBlueprintImplementablePackedGetter(int32 & OutValue) const
```

[Разбор связанной реализации](symbols-0316.md#sym-315644)

<a id="sym-315708"></a>

## UPyTestObject::CallFuncBlueprintNative

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 256 · prototype

```
int32 UPyTestObject::CallFuncBlueprintNative(const int32 InValue) const
```

[Разбор связанной реализации](symbols-0316.md#sym-315645)

<a id="sym-315709"></a>

## UPyTestObject::CallFuncBlueprintNativeRef

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 259 · prototype

```
void UPyTestObject::CallFuncBlueprintNativeRef(FPyTestStruct & InOutStruct) const
```

[Разбор связанной реализации](symbols-0316.md#sym-315646)

<a id="sym-315710"></a>

## UPyTestObject::FuncTakingPyTestStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 262 · prototype

```
void UPyTestObject::FuncTakingPyTestStruct(const FPyTestStruct & InStruct) const
```

[Разбор связанной реализации](symbols-0316.md#sym-315647)

<a id="sym-315711"></a>

## UPyTestObject::FuncTakingPyTestChildStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 265 · prototype

```
void UPyTestObject::FuncTakingPyTestChildStruct(const FPyTestChildStruct & InStruct) const
```

[Разбор связанной реализации](symbols-0316.md#sym-315648)

<a id="sym-315712"></a>

## UPyTestObject::LegacyFuncTakingPyTestStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 268 · prototype

```
void UPyTestObject::LegacyFuncTakingPyTestStruct(const FPyTestStruct & InStruct) const
```

[Разбор связанной реализации](symbols-0316.md#sym-315649)

<a id="sym-315713"></a>

## UPyTestObject::FuncTakingPyTestStructDefault

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 271 · prototype

```
void UPyTestObject::FuncTakingPyTestStructDefault(const FPyTestStruct & InStruct=FPyTestStruct ())
```

[Разбор связанной реализации](symbols-0316.md#sym-315650)

<a id="sym-315714"></a>

## UPyTestObject::FuncTakingPyTestDelegate

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 274 · prototype

```
int32 UPyTestObject::FuncTakingPyTestDelegate(const FPyTestDelegate & InDelegate,const int32 InValue) const
```

[Разбор связанной реализации](symbols-0316.md#sym-315651)

<a id="sym-315715"></a>

## UPyTestObject::FuncTakingFieldPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 277 · prototype

```
void UPyTestObject::FuncTakingFieldPath(const TFieldPath<FProperty> & InFieldPath)
```

[Разбор связанной реализации](symbols-0316.md#sym-315652)

<a id="sym-315716"></a>

## UPyTestObject::DelegatePropertyCallback

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 280 · prototype

```
int32 UPyTestObject::DelegatePropertyCallback(const int32 InValue) const
```

[Разбор связанной реализации](symbols-0316.md#sym-315653)

<a id="sym-315717"></a>

## UPyTestObject::MulticastDelegatePropertyCallback

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 283 · prototype

```
void UPyTestObject::MulticastDelegatePropertyCallback(FString InStr) const
```

[Разбор связанной реализации](symbols-0316.md#sym-315654)

<a id="sym-315718"></a>

## UPyTestObject::ReturnArray

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 286 · prototype

```
TArray<int32> UPyTestObject::ReturnArray()
```

[Разбор связанной реализации](symbols-0316.md#sym-315655)

<a id="sym-315719"></a>

## UPyTestObject::ReturnSet

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 289 · prototype

```
TSet<int32> UPyTestObject::ReturnSet()
```

[Разбор связанной реализации](symbols-0316.md#sym-315656)

<a id="sym-315720"></a>

## UPyTestObject::ReturnMap

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 292 · prototype

```
TMap<int32,bool> UPyTestObject::ReturnMap()
```

[Разбор связанной реализации](symbols-0316.md#sym-315657)

<a id="sym-315721"></a>

## UPyTestObject::ReturnFieldPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 295 · prototype

```
TFieldPath<FProperty> UPyTestObject::ReturnFieldPath()
```

[Разбор связанной реализации](symbols-0316.md#sym-315658)

<a id="sym-315722"></a>

## UPyTestObject::EmitScriptError

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 298 · prototype

```
void UPyTestObject::EmitScriptError()
```

[Разбор связанной реализации](symbols-0316.md#sym-315659)

<a id="sym-315723"></a>

## UPyTestObject::EmitScriptWarning

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 301 · prototype

```
void UPyTestObject::EmitScriptWarning()
```

[Разбор связанной реализации](symbols-0316.md#sym-315660)

<a id="sym-315724"></a>

## UPyTestObject::GetConstantValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 304 · prototype

```
int32 UPyTestObject::GetConstantValue()
```

[Разбор связанной реализации](symbols-0316.md#sym-315661)

<a id="sym-315725"></a>

## UPyTestObject::FuncInterface

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 306 · prototype

```
int32 UPyTestObject::FuncInterface(const int32 InValue) const
```

[Разбор связанной реализации](symbols-0316.md#sym-315662)

<a id="sym-315726"></a>

## UPyTestObject::FuncInterfaceChild

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 307 · prototype

```
int32 UPyTestObject::FuncInterfaceChild(const int32 InValue) const
```

[Разбор связанной реализации](symbols-0316.md#sym-315663)

<a id="sym-315727"></a>

## UPyTestObject::FuncInterfaceOther

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 308 · prototype

```
int32 UPyTestObject::FuncInterfaceOther(const int32 InValue) const
```

[Разбор связанной реализации](symbols-0316.md#sym-315664)

<a id="sym-315728"></a>

## UPyTestObjectLibrary::IsBoolSet

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 338 · prototype

```
bool UPyTestObjectLibrary::IsBoolSet(const UPyTestObject * InObj)
```

[Разбор связанной реализации](symbols-0316.md#sym-315665)

<a id="sym-315729"></a>

## UPyTestObjectLibrary::GetOtherConstantValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 341 · prototype

```
int32 UPyTestObjectLibrary::GetOtherConstantValue()
```

[Разбор связанной реализации](symbols-0316.md#sym-315666)

<a id="sym-315730"></a>

## UPyTestStructDelegate::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 353 · prototype

```
UPyTestStructDelegate::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnNameCollisionDelegate,const FPyTestStruct &,PyStruct)
```

Явное объявление · строки 353–353

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNameCollisionDelegate,const FPyTestStruct &,PyStruct). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-315731"></a>

## UPyTestVectorDelegate::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 369 · prototype

```
UPyTestVectorDelegate::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnNameCollisionDelegate,const FVector2D &,Vec)
```

Явное объявление · строки 369–369

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNameCollisionDelegate,const FVector2D &,Vec). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-315732"></a>

## UPyTestTypeHint::UPyTestTypeHint

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 392 · prototype

```
UPyTestTypeHint::UPyTestTypeHint()
```

[Разбор связанной реализации](symbols-0316.md#sym-315669)

<a id="sym-315733"></a>

## UPyTestTypeHint::UPyTestTypeHint

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 393 · prototype

```
UPyTestTypeHint::UPyTestTypeHint(bool bParam1,int32 Param2,float Param3,const FString & Param4="Hi",const FText & Param5=FText ())
```

[Разбор связанной реализации](symbols-0316.md#sym-315670)

<a id="sym-315734"></a>

## UPyTestTypeHint::GetStringConst

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 400 · prototype

```
FString UPyTestTypeHint::GetStringConst()
```

[Разбор связанной реализации](symbols-0316.md#sym-315667)

<a id="sym-315735"></a>

## UPyTestTypeHint::GetIntConst

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 403 · prototype

```
int32 UPyTestTypeHint::GetIntConst()
```

[Разбор связанной реализации](symbols-0316.md#sym-315668)

<a id="sym-315736"></a>

## UPyTestTypeHint::CheckBoolTypeHints

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 468 · prototype

```
bool UPyTestTypeHint::CheckBoolTypeHints(bool bParam1,bool bParam2=true,bool bParam3=false)
```

[Разбор связанной реализации](symbols-0316.md#sym-315671)

<a id="sym-315737"></a>

## UPyTestTypeHint::CheckIntegerTypeHints

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 471 · prototype

```
int32 UPyTestTypeHint::CheckIntegerTypeHints(uint8 Param1,int32 Param2=4,int64 Param3=5)
```

[Разбор связанной реализации](symbols-0316.md#sym-315672)

<a id="sym-315738"></a>

## UPyTestTypeHint::CheckFloatTypeHints

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 474 · prototype

```
double UPyTestTypeHint::CheckFloatTypeHints(float Param1,double Param2,float Param3=-3.3f,double Param4=4.4)
```

[Разбор связанной реализации](symbols-0316.md#sym-315673)

<a id="sym-315739"></a>

## UPyTestTypeHint::CheckEnumTypeHints

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 477 · prototype

```
EPyTestEnum UPyTestTypeHint::CheckEnumTypeHints(EPyTestEnum Param1,EPyTestEnum Param2=EPyTestEnum::One)
```

[Разбор связанной реализации](symbols-0316.md#sym-315674)

<a id="sym-315740"></a>

## UPyTestTypeHint::CheckStringTypeHints

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 480 · prototype

```
FString UPyTestTypeHint::CheckStringTypeHints(const FString & Param1,const FString & Param2=TEXT ("Hi"))
```

[Разбор связанной реализации](symbols-0316.md#sym-315675)

<a id="sym-315741"></a>

## UPyTestTypeHint::CheckNameTypeHints

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 483 · prototype

```
FName UPyTestTypeHint::CheckNameTypeHints(const FName & Param1,const FName & Param2=FName (TEXT ("Hi")))
```

[Разбор связанной реализации](symbols-0316.md#sym-315676)

<a id="sym-315742"></a>

## UPyTestTypeHint::CheckTextTypeHints

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 486 · prototype

```
FText UPyTestTypeHint::CheckTextTypeHints(const FText & Param1,const FText & Param2=INVTEXT ("Hi"))
```

[Разбор связанной реализации](symbols-0316.md#sym-315677)

<a id="sym-315743"></a>

## UPyTestTypeHint::CheckFieldPathTypeHints

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 489 · prototype

```
TFieldPath<FProperty> UPyTestTypeHint::CheckFieldPathTypeHints(const TFieldPath<FProperty> Param1)
```

[Разбор связанной реализации](symbols-0316.md#sym-315678)

<a id="sym-315744"></a>

## UPyTestTypeHint::CheckStructTypeHints

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 492 · prototype

```
FPyTestStruct UPyTestTypeHint::CheckStructTypeHints(const FPyTestStruct & Param1,const FPyTestStruct & Param2=FPyTestStruct ())
```

[Разбор связанной реализации](symbols-0316.md#sym-315679)

<a id="sym-315745"></a>

## UPyTestTypeHint::CheckObjectTypeHints

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 495 · prototype

```
UPyTestObject * UPyTestTypeHint::CheckObjectTypeHints(const UPyTestObject * Param1,const UPyTestObject * Param4=nullptr)
```

[Разбор связанной реализации](symbols-0316.md#sym-315680)

<a id="sym-315746"></a>

## UPyTestTypeHint::CheckArrayTypeHints

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 498 · prototype

```
TArray<FText> UPyTestTypeHint::CheckArrayTypeHints(const TArray<FString> & Param1,const TArray<FName> & Param2,const TArray<FText> & Param3,const TArray<UObject * > & Param4)
```

[Разбор связанной реализации](symbols-0316.md#sym-315681)

<a id="sym-315747"></a>

## UPyTestTypeHint::CheckSetTypeHints

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 501 · prototype

```
TSet<FName> UPyTestTypeHint::CheckSetTypeHints(const TSet<FString> & Param1,const TSet<FName> & Param2,const TSet<UObject * > & Param3)
```

[Разбор связанной реализации](symbols-0316.md#sym-315682)

<a id="sym-315748"></a>

## UPyTestTypeHint::CheckMapTypeHints

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 504 · prototype

```
TMap<FString,UObject * > UPyTestTypeHint::CheckMapTypeHints(const TMap<int,FString> & Param1,const TMap<int,FName> & Param2,const TMap<int,FText> & Param3,const TMap<int,UObject * > & Param4)
```

[Разбор связанной реализации](symbols-0316.md#sym-315683)

<a id="sym-315749"></a>

## UPyTestTypeHint::CheckDelegateTypeHints

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 507 · prototype

```
FPyTestDelegate & UPyTestTypeHint::CheckDelegateTypeHints(const FPyTestDelegate & Param1)
```

[Разбор связанной реализации](symbols-0316.md#sym-315684)

<a id="sym-315750"></a>

## UPyTestTypeHint::CheckStaticFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 510 · prototype

```
bool UPyTestTypeHint::CheckStaticFunction(bool Param1,int32 Param2,double Param3,const FString & Param4)
```

[Разбор связанной реализации](symbols-0316.md#sym-315685)

<a id="sym-315751"></a>

## UPyTestTypeHint::CheckTupleReturnType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTest.h, строка 513 · prototype

```
int UPyTestTypeHint::CheckTupleReturnType(FString & InOutString)
```

[Разбор связанной реализации](symbols-0316.md#sym-315686)

<a id="sym-315752"></a>

## IPyTestInterface::FuncInterface

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTestInterface.h, строка 23 · prototype

```
int32 IPyTestInterface::FuncInterface(const int32 InValue) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-315753"></a>

## IPyTestChildInterface::FuncInterfaceChild

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTestInterface.h, строка 40 · prototype

```
int32 IPyTestChildInterface::FuncInterfaceChild(const int32 InValue) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-315754"></a>

## IPyTestOtherInterface::FuncInterfaceOther

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyTestInterface.h, строка 57 · prototype

```
int32 IPyTestOtherInterface::FuncInterfaceOther(const int32 InValue) const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-315755"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 47 · prototype

```
DEFINE_LOG_CATEGORY(LogPython)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-315756"></a>

## PyUtil::TCHARToPyApiBuffer

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 65 · function

```
FPyApiBuffer PyUtil::TCHARToPyApiBuffer(const TCHAR * InStr)
```

AST · строки 65–78

```
67 Объявляет — auto PyCharToPyBuffer = [](const FPyApiChar* InPyChar) { int32 PyCharLen = 0; while (InPyChar[PyCharLen++] != 0) {} // Count includes the null terminator FPyApiBuffer PyBuffer; PyBuffer.Append(InPyChar, PyCharLen); return PyBuffer; };
77 Возвращает PyCharToPyBuffer(TCHARToPyApiChar(InStr))
```

<a id="sym-315757"></a>

## PyUtil::TCHARToPyApiBuffer::__anon63c36adf0102

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 68 · function

```
PyUtil::TCHARToPyApiBuffer::__anon63c36adf0102(const FPyApiChar* InPyChar)
```

Лямбда AST · строки 68–75

```
67 Захват лямбды — []
69 Объявляет — int32 PyCharLen = 0;
70 Цикл с условием — while (InPyChar[PyCharLen++] != 0)
72 Объявляет — FPyApiBuffer PyBuffer;
73 Вызывает PyBuffer.Append(InPyChar, PyCharLen)
74 Возвращает PyBuffer
```

<a id="sym-315758"></a>

## PyUtil::PyObjectToUEString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 80 · function

```
FString PyUtil::PyObjectToUEString(PyObject * InPyObj)
```

AST · строки 80–93

```
82 Если (PyUnicode_Check(InPyObj))
84   Возвращает PyStringToUEString(InPyObj)
87 Если (FPyObjectPtr PyStrObj = FPyObjectPtr::StealReference(PyObject_Str(InPyObj)))
89   Возвращает PyStringToUEString(PyStrObj)
92 Возвращает FString()
```

<a id="sym-315759"></a>

## PyUtil::PyStringToUEString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 95 · function

```
FString PyUtil::PyStringToUEString(PyObject * InPyStr)
```

AST · строки 95–100

```
97 Объявляет — FString Str;
98 Вызывает PyConversion::Nativize(InPyStr, Str, PyConversion::ESetErrorState::No)
99 Возвращает Str
```

<a id="sym-315760"></a>

## PyUtil::PyObjectToUEStringRepr

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 102 · function

```
FString PyUtil::PyObjectToUEStringRepr(PyObject * InPyObj)
```

AST · строки 102–110

```
104 Объявляет — FPyObjectPtr PyReprObj = FPyObjectPtr::StealReference(PyObject_Repr(InPyObj));
105 Если (PyReprObj)
107   Возвращает PyStringToUEString(PyReprObj)
109 Возвращает PyObjectToUEString(InPyObj)
```

<a id="sym-315761"></a>

## PyUtil::FEvalStack::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 112 · function

```
FEvalStack & PyUtil::FEvalStack::Get()
```

Границы Ctags · строки 112–116

```
114 Объявляет — static FEvalStack Instance;
115 Возвращает Instance
```

<a id="sym-315762"></a>

## PyUtil::FEvalStack::PushContext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 118 · function

```
void PyUtil::FEvalStack::PushContext(FEvalContext && Context)
```

AST · строки 118–121

```
120 Вызывает Stack.Push(MoveTemp(Context))
```

<a id="sym-315763"></a>

## PyUtil::FEvalStack::PopContext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 123 · function

```
void PyUtil::FEvalStack::PopContext()
```

Передаёт управление Stack.Pop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает Stack.Pop()
```

<a id="sym-315764"></a>

## PyUtil::FEvalStack::GetCurrentContext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 128 · function

```
const FEvalStack::FEvalContext * PyUtil::FEvalStack::GetCurrentContext() const
```

AST · строки 128–133

```
130 Возвращает Stack.Num() > 0 ? &Stack.Top() : nullptr
```

<a id="sym-315765"></a>

## PyUtil::FPropValueOnScope::FPropValueOnScope

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 135 · function

```
PyUtil::FPropValueOnScope::FPropValueOnScope(FConstPropOnScope && InProp)
```

AST · строки 135–142

```
136 Инициализирует — : Prop(MoveTemp(InProp))
138 Вызывает check(Prop)
140 Записывает в Value значение FMemory::Malloc(Prop->GetSize(), Prop->GetMinAlignment())
141 Вызывает Prop->InitializeValue(Value)
```

<a id="sym-315766"></a>

## PyUtil::FPropValueOnScope::~FPropValueOnScope

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 144 · function

```
PyUtil::FPropValueOnScope::~FPropValueOnScope()
```

AST · строки 144–151

```
146 Если (Value)
148   Вызывает Prop->DestroyValue(Value)
149   Вызывает FMemory::Free(Value)
```

<a id="sym-315767"></a>

## PyUtil::FPropValueOnScope::SetValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 153 · function

```
bool PyUtil::FPropValueOnScope::SetValue(PyObject * InPyObj,const TCHAR * InErrorCtxt)
```

AST · строки 153–164

```
155 Вызывает check(IsValid())
157 Если (PyConversion::NativizeProperty(InPyObj, Prop, Value))
159   Возвращает true
162 Вызывает PyUtil::SetPythonError(PyExc_TypeError, InErrorCtxt, *FString::Printf(TEXT("Failed to convert '%s' to '%s' (%s)"), *PyUtil::GetFriendlyTypename(InPyObj), *Prop->GetName(), *Prop->GetClass()->GetName()))
163 Возвращает false
```

<a id="sym-315768"></a>

## PyUtil::FPropValueOnScope::IsValid

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 166 · function

```
bool PyUtil::FPropValueOnScope::IsValid() const
```

AST · строки 166–169

```
168 Возвращает Prop && Value
```

<a id="sym-315769"></a>

## PyUtil::FPropValueOnScope::GetProp

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 171 · function

```
const FProperty * PyUtil::FPropValueOnScope::GetProp() const
```

AST · строки 171–174

```
173 Возвращает Prop
```

<a id="sym-315770"></a>

## PyUtil::FPropValueOnScope::GetValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 176 · function

```
void * PyUtil::FPropValueOnScope::GetValue(const int32 InArrayIndex) const
```

AST · строки 176–180

```
178 Вызывает check(InArrayIndex >= 0 && InArrayIndex < Prop->ArrayDim)
179 Возвращает ((uint8*)Value) + (Prop->GetElementSize() * InArrayIndex)
```

<a id="sym-315771"></a>

## PyUtil::FFixedArrayElementOnScope::FFixedArrayElementOnScope

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 182 · function

```
PyUtil::FFixedArrayElementOnScope::FFixedArrayElementOnScope(const FProperty * InProp)
```

AST · строки 182–185

```
183 Инициализирует — : FPropValueOnScope(FConstPropOnScope::OwnedReference(PyUtil::CreateProperty(InProp)))
184 Пустое тело функции.
```

<a id="sym-315772"></a>

## PyUtil::FArrayElementOnScope::FArrayElementOnScope

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 187 · function

```
PyUtil::FArrayElementOnScope::FArrayElementOnScope(const FArrayProperty * InProp)
```

AST · строки 187–190

```
188 Инициализирует — : FPropValueOnScope(FConstPropOnScope::ExternalReference(InProp->Inner))
189 Пустое тело функции.
```

<a id="sym-315773"></a>

## PyUtil::FSetElementOnScope::FSetElementOnScope

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 192 · function

```
PyUtil::FSetElementOnScope::FSetElementOnScope(const FSetProperty * InProp)
```

AST · строки 192–195

```
193 Инициализирует — : FPropValueOnScope(FConstPropOnScope::ExternalReference(InProp->ElementProp))
194 Пустое тело функции.
```

<a id="sym-315774"></a>

## PyUtil::FMapKeyOnScope::FMapKeyOnScope

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 197 · function

```
PyUtil::FMapKeyOnScope::FMapKeyOnScope(const FMapProperty * InProp)
```

AST · строки 197–200

```
198 Инициализирует — : FPropValueOnScope(FConstPropOnScope::ExternalReference(InProp->KeyProp))
199 Пустое тело функции.
```

<a id="sym-315775"></a>

## PyUtil::FMapValueOnScope::FMapValueOnScope

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 202 · function

```
PyUtil::FMapValueOnScope::FMapValueOnScope(const FMapProperty * InProp)
```

AST · строки 202–205

```
203 Инициализирует — : FPropValueOnScope(FConstPropOnScope::ExternalReference(InProp->ValueProp))
204 Пустое тело функции.
```

<a id="sym-315776"></a>

## PyUtil::FPropertyDef::FPropertyDef

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 207 · function

```
PyUtil::FPropertyDef::FPropertyDef(const FProperty * InProperty)
```

AST · строки 207–273

```
208 Инициализирует — : PropertyClass(InProperty->GetClass()) , PropertySubType(nullptr) , KeyDef() , ValueDef()
213 Если (const FObjectPropertyBase* ObjectProp = CastField<FObjectPropertyBase>(InProperty))
215   Записывает в PropertySubType значение ObjectProp->PropertyClass
218 Если (const FClassProperty* ClassProp = CastField<FClassProperty>(InProperty))
220   Записывает в PropertySubType значение ClassProp->MetaClass
223 Если (const FSoftClassProperty* ClassProp = CastField<FSoftClassProperty>(InProperty))
225   Записывает в PropertySubType значение ClassProp->MetaClass
228 Если (const FStructProperty* StructProp = CastField<FStructProperty>(InProperty))
230   Записывает в PropertySubType значение StructProp->Struct
233 Если (const FEnumProperty* EnumProp = CastField<FEnumProperty>(InProperty))
235   Записывает в PropertySubType значение EnumProp->GetEnum()
238 Если (const FDelegateProperty* DelegateProp = CastField<FDelegateProperty>(InProperty))
240   Записывает в PropertySubType значение DelegateProp->SignatureFunction
243 Если (const FMulticastDelegateProperty* DelegateProp = CastField<FMulticastDelegateProperty>(InProperty))
245   Записывает в PropertySubType значение DelegateProp->SignatureFunction
248 Если (const FByteProperty* ByteProp = CastField<FByteProperty>(InProperty))
250   Записывает в PropertySubType значение ByteProp->Enum
253 Если (const FArrayProperty* ArrayProp = CastField<FArrayProperty>(InProperty))
255   Записывает в ValueDef значение MakeShared<FPropertyDef>(ArrayProp->Inner)
258 Если (const FSetProperty* SetProp = CastField<FSetProperty>(InProperty))
260   Записывает в ValueDef значение MakeShared<FPropertyDef>(SetProp->ElementProp)
263 Если (const FMapProperty* MapProp = CastField<FMapProperty>(InProperty))
265   Записывает в KeyDef значение MakeShared<FPropertyDef>(MapProp->KeyProp)
266   Записывает в ValueDef значение MakeShared<FPropertyDef>(MapProp->ValueProp)
269 Если (const FOptionalProperty* OptionalProp = CastField<FOptionalProperty>(InProperty))
271   Записывает в ValueDef значение MakeShared<FPropertyDef>(OptionalProp->GetValueProperty())
```

<a id="sym-315777"></a>

## PyUtil::CalculatePropertyDef

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 275 · function

```
bool PyUtil::CalculatePropertyDef(PyTypeObject * InPyType,FPropertyDef & OutPropertyDef)
```

AST · строки 275–387

```
282 Если (PyObject_IsSubclass((PyObject*)InPyType, (PyObject*)&PyWrapperArrayType) == 1)
284   Вызывает SetPythonError(PyExc_TypeError, InPyType, TEXT("Cannot create a property definition from 'Array' directly! It must be an instance specifying the element type, eg) 'Array(int)'."))
285   Возвращает false
288 Если (PyObject_IsSubclass((PyObject*)InPyType, (PyObject*)&PyWrapperSetType) == 1)
290   Вызывает SetPythonError(PyExc_TypeError, InPyType, TEXT("Cannot create a property definition from 'Set' directly! It must be an instance specifying the element type, eg) 'Set(int)'."))
291   Возвращает false
294 Если (PyObject_IsSubclass((PyObject*)InPyType, (PyObject*)&PyWrapperMapType) == 1)
296   Вызывает SetPythonError(PyExc_TypeError, InPyType, TEXT("Cannot create a property definition from 'Map' directly! It must be an instance specifying the key and value types, eg) 'Map(int, str)'."))
297   Возвращает false
301 Если (PyObject_IsSubclass((PyObject*)InPyType, (PyObject*)&PyWrapperObjectType) == 1)
303   Записывает в OutPropertyDef.PropertyClass значение FObjectProperty::StaticClass()
304   Записывает в OutPropertyDef.PropertySubType значение (UObject*)FPyWrapperObjectMetaData::GetClass(InPyType)
305   Возвращает true
308 Если (PyObject_IsSubclass((PyObject*)InPyType, (PyObject*)&PyWrapperStructType) == 1)
310   Записывает в OutPropertyDef.PropertyClass значение FStructProperty::StaticClass()
311   Записывает в OutPropertyDef.PropertySubType значение (UObject*)FPyWrapperStructMetaData::GetStruct(InPyType)
312   Возвращает true
315 Если (PyObject_IsSubclass((PyObject*)InPyType, (PyObject*)&PyWrapperEnumType) == 1)
317   Объявляет — UEnum* EnumType = FPyWrapperEnumMetaData::GetEnum(InPyType);
318   Если (EnumType && EnumType->GetCppForm() == UEnum::ECppForm::EnumClass)
320     Записывает в OutPropertyDef.PropertyClass значение FEnumProperty::StaticClass()
322   Иначе
324     Записывает в OutPropertyDef.PropertyClass значение FByteProperty::StaticClass()
326   Записывает в OutPropertyDef.PropertySubType значение (UObject*)EnumType
327   Возвращает true
330 Если (PyObject_IsSubclass((PyObject*)InPyType, (PyObject*)&PyWrapperDelegateType) == 1)
332   Записывает в OutPropertyDef.PropertyClass значение FDelegateProperty::StaticClass()
333   Записывает в OutPropertyDef.PropertySubType значение ConstCast(FPyWrapperDelegateMetaData::GetDelegateSignature(InPyType).Func)
334   Возвращает true
337 Если (PyObject_IsSubclass((PyObject*)InPyType, (PyObject*)&PyWrapperMulticastDelegateType) == 1)
339   Записывает в OutPropertyDef.PropertyClass значение FMulticastDelegateProperty::StaticClass()
340   Записывает в OutPropertyDef.PropertySubType значение ConstCast(FPyWrapperMulticastDelegateMetaData::GetDelegateSignature(InPyType).Func)
341   Возвращает true
344 Если (PyObject_IsSubclass((PyObject*)InPyType, (PyObject*)&PyWrapperNameType) == 1)
346   Записывает в OutPropertyDef.PropertyClass значение FNameProperty::StaticClass()
347   Возвращает true
350 Если (PyObject_IsSubclass((PyObject*)InPyType, (PyObject*)&PyWrapperTextType) == 1)
352   Записывает в OutPropertyDef.PropertyClass значение FTextProperty::StaticClass()
353   Возвращает true
356 Если (PyObject_IsSubclass((PyObject*)InPyType, (PyObject*)&PyWrapperFieldPathType) == 1)
358   Записывает в OutPropertyDef.PropertyClass значение FFieldPathProperty::StaticClass()
359   Возвращает true
362 Если (PyObject_IsSubclass((PyObject*)InPyType, (PyObject*)&PyUnicode_Type) == 1)
364   Записывает в OutPropertyDef.PropertyClass значение FStrProperty::StaticClass()
365   Возвращает true
368 Если (PyObject_IsSubclass((PyObject*)InPyType, (PyObject*)&PyBool_Type) == 1)
370   Записывает в OutPropertyDef.PropertyClass значение FBoolProperty::StaticClass()
371   Возвращает true
374 Если (PyObject_IsSubclass((PyObject*)InPyType, (PyObject*)&PyLong_Type) == 1)
376   Записывает в OutPropertyDef.PropertyClass значение FIntProperty::StaticClass()
377   Возвращает true
380 Если (PyObject_IsSubclass((PyObject*)InPyType, (PyObject*)&PyFloat_Type) == 1)
382   Записывает в OutPropertyDef.PropertyClass значение FFloatProperty::StaticClass()
383   Возвращает true
386 Возвращает false
```

<a id="sym-315778"></a>

## PyUtil::CalculatePropertyDef

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 389 · function

```
bool PyUtil::CalculatePropertyDef(PyObject * InPyObj,FPropertyDef & OutPropertyDef)
```

AST · строки 389–429

```
391 Если (PyObject_IsInstance(InPyObj, (PyObject*)&PyWrapperArrayType) == 1)
393   Объявляет — FPyWrapperArray* PyArray = (FPyWrapperArray*)InPyObj;
394   Записывает в OutPropertyDef.PropertyClass значение PyArray->ArrayProp->GetClass()
395   Записывает в OutPropertyDef.ValueDef значение MakeShared<FPropertyDef>(PyArray->ArrayProp->Inner)
396   Возвращает true
399 Если (PyObject_IsInstance(InPyObj, (PyObject*)&PyWrapperSetType) == 1)
401   Объявляет — FPyWrapperSet* PySet = (FPyWrapperSet*)InPyObj;
402   Записывает в OutPropertyDef.PropertyClass значение PySet->SetProp->GetClass()
403   Записывает в OutPropertyDef.ValueDef значение MakeShared<FPropertyDef>(PySet->SetProp->ElementProp)
404   Возвращает true
407 Если (PyObject_IsInstance(InPyObj, (PyObject*)&PyWrapperMapType) == 1)
409   Объявляет — FPyWrapperMap* PyMap = (FPyWrapperMap*)InPyObj;
410   Записывает в OutPropertyDef.PropertyClass значение PyMap->MapProp->GetClass()
411   Записывает в OutPropertyDef.KeyDef значение MakeShared<FPropertyDef>(PyMap->MapProp->KeyProp)
412   Записывает в OutPropertyDef.ValueDef значение MakeShared<FPropertyDef>(PyMap->MapProp->ValueProp)
413   Возвращает true
416 Если (PyObject* PyValueObj = nullptr; IsOptionalPropertyDef(InPyObj, &PyValueObj))
419   Объявляет — FPropertyDef ValuePropertyDef;
420   Если (CalculatePropertyDef(PyValueObj, ValuePropertyDef))
422     Записывает в OutPropertyDef.PropertyClass значение FOptionalProperty::StaticClass()
423     Записывает в OutPropertyDef.ValueDef значение MakeShared<FPropertyDef>(MoveTemp(ValuePropertyDef))
424     Возвращает true
428 Возвращает CalculatePropertyDef(PyType_Check(InPyObj) ? (PyTypeObject*)InPyObj : Py_TYPE(InPyObj), OutPropertyDef)
```

<a id="sym-315779"></a>

## PyUtil::IsOptionalPropertyDef

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 431 · function

```
bool PyUtil::IsOptionalPropertyDef(PyObject * InPyObj,PyObject ** OutPyValueObj)
```

AST · строки 431–475

```
433 Если (OutPyValueObj)
435   Записывает в *OutPyValueObj значение nullptr
439 Если (PyTuple_Check(InPyObj) && PyTuple_GET_SIZE(InPyObj) == 2)
441   Объявляет — PyObject* PyValueObj = nullptr;
442   Объявляет — int32 NoneCount = 0;
444   Если (PyObject* PotentialPyValueObj = PyTuple_GET_ITEM(InPyObj, 0); PotentialPyValueObj != Py_None)
447     Записывает в PyValueObj значение PotentialPyValueObj
449   Иначе
451     Операция — ++NoneCount
454   Если (PyObject* PotentialPyValueObj = PyTuple_GET_ITEM(InPyObj, 1); PotentialPyValueObj != Py_None)
457     Записывает в PyValueObj значение PotentialPyValueObj
459   Иначе
461     Операция — ++NoneCount
464   Если (PyValueObj && NoneCount == 1)
466     Если (OutPyValueObj)
468       Записывает в *OutPyValueObj значение PyValueObj
470     Возвращает true
474 Возвращает false
```

<a id="sym-315780"></a>

## PyUtil::CreateProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 477 · function

```
FProperty * PyUtil::CreateProperty(const FPropertyDef & InPropertyDef,const int32 InArrayDim,FFieldVariant InOuter,const FName InName)
```

AST · строки 477–570

```
479 Вызывает check(InArrayDim > 0)
480 Объявляет — FProperty* Prop = CastFieldChecked<FProperty>(InPropertyDef.PropertyClass->Construct(InOuter, InName));
481 Если (Prop)
483   Записывает в Prop->ArrayDim значение InArrayDim
485   Если (FObjectPropertyBase* ObjectProp = CastField<FObjectPropertyBase>(Prop))
487     Объявляет — UClass* ClassType = CastChecked<UClass>(InPropertyDef.PropertySubType);
488     Вызывает ObjectProp->SetPropertyClass(ClassType)
491   Если (FClassProperty* ClassProp = CastField<FClassProperty>(Prop))
493     Объявляет — UClass* ClassType = CastChecked<UClass>(InPropertyDef.PropertySubType);
494     Вызывает ClassProp->SetPropertyClass(UClass::StaticClass())
495     Вызывает ClassProp->SetMetaClass(ClassType)
498   Если (FSoftClassProperty* ClassProp = CastField<FSoftClassProperty>(Prop))
500     Объявляет — UClass* ClassType = CastChecked<UClass>(InPropertyDef.PropertySubType);
501     Вызывает ClassProp->SetPropertyClass(UClass::StaticClass())
502     Вызывает ClassProp->SetMetaClass(ClassType)
505   Если (FStructProperty* StructProp = CastField<FStructProperty>(Prop))
507     Объявляет — UScriptStruct* StructType = CastChecked<UScriptStruct>(InPropertyDef.PropertySubType);
508     Записывает в StructProp->Struct значение StructType
511   Если (FEnumProperty* EnumProp = CastField<FEnumProperty>(Prop))
513     Объявляет — UEnum* EnumType = CastChecked<UEnum>(InPropertyDef.PropertySubType);
514     Вызывает EnumProp->SetEnum(EnumType)
515     Вызывает EnumProp->AddCppProperty(new FByteProperty(EnumProp, TEXT("UnderlyingType")))
518   Если (FDelegateProperty* DelegateProp = CastField<FDelegateProperty>(Prop))
520     Объявляет — UFunction* DelegateSignature = CastChecked<UFunction>(InPropertyDef.PropertySubType);
521     Записывает в DelegateProp->SignatureFunction значение DelegateSignature
524   Если (FMulticastDelegateProperty* DelegateProp = CastField<FMulticastDelegateProperty>(Prop))
526     Объявляет — UFunction* DelegateSignature = CastChecked<UFunction>(InPropertyDef.PropertySubType);
527     Записывает в DelegateProp->SignatureFunction значение DelegateSignature
530   Если (FByteProperty * ByteProp = CastField<FByteProperty>(Prop))
532     Объявляет — UEnum* EnumType = Cast<UEnum>(InPropertyDef.PropertySubType);
533     Записывает в ByteProp->Enum значение EnumType
536   Если (FBoolProperty* BoolProp = CastField<FBoolProperty>(Prop))
538     Вызывает BoolProp->SetBoolSize(sizeof(bool), true)
541   Если (FArrayProperty* ArrayProp = CastField<FArrayProperty>(Prop))
543     Записывает в ArrayProp->Inner значение CreateProperty(*InPropertyDef.ValueDef, 1, ArrayProp)
546   Если (FSetProperty* SetProp = CastField<FSetProperty>(Prop))
548     Записывает в SetProp->ElementProp значение CreateProperty(*InPropertyDef.ValueDef, 1, SetProp)
551   Если (FMapProperty* MapProp = CastField<FMapProperty>(Prop))
553     Записывает в MapProp->KeyProp значение CreateProperty(*InPropertyDef.KeyDef, 1, MapProp)
554     Записывает в MapProp->ValueProp значение CreateProperty(*InPropertyDef.ValueDef, 1, MapProp)
557   Если (FOptionalProperty* OptionalProp = CastField<FOptionalProperty>(Prop))
559     Вызывает OptionalProp->SetValueProperty(CreateProperty(*InPropertyDef.ValueDef, 1, OptionalProp))
564   Объявляет — FArchive Ar;
565   Вызывает Prop->LinkWithoutChangingOffset(Ar)
569 Возвращает Prop
```

<a id="sym-315781"></a>

## PyUtil::CreateProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 572 · function

```
FProperty * PyUtil::CreateProperty(PyTypeObject * InPyType,const int32 InArrayDim,FFieldVariant InOuter,const FName InName)
```

AST · строки 572–576

```
574 Объявляет — FPropertyDef PropertyDef;
575 Возвращает CalculatePropertyDef(InPyType, PropertyDef) ? CreateProperty(PropertyDef, InArrayDim, InOuter, InName) : nullptr
```

<a id="sym-315782"></a>

## PyUtil::CreateProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 578 · function

```
FProperty * PyUtil::CreateProperty(PyObject * InPyObj,const int32 InArrayDim,FFieldVariant InOuter,const FName InName)
```

AST · строки 578–582

```
580 Объявляет — FPropertyDef PropertyDef;
581 Возвращает CalculatePropertyDef(InPyObj, PropertyDef) ? CreateProperty(PropertyDef, InArrayDim, InOuter, InName) : nullptr
```

<a id="sym-315783"></a>

## PyUtil::IsInputParameter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 584 · function

```
bool PyUtil::IsInputParameter(const FProperty * InParam)
```

AST · строки 584–591

```
586 Объявляет — const bool bIsParam = InParam->HasAnyPropertyFlags(CPF_Parm);
587 Объявляет — const bool bIsReturnParam = InParam->HasAnyPropertyFlags(CPF_ReturnParm);
588 Объявляет — const bool bIsReferenceParam = InParam->HasAnyPropertyFlags(CPF_ReferenceParm);
589 Объявляет — const bool bIsOutParam = InParam->HasAnyPropertyFlags(CPF_OutParm) && !InParam->HasAnyPropertyFlags(CPF_ConstParm);
590 Возвращает bIsParam && !bIsReturnParam && (!bIsOutParam || bIsReferenceParam)
```

<a id="sym-315784"></a>

## PyUtil::IsOutputParameter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 593 · function

```
bool PyUtil::IsOutputParameter(const FProperty * InParam)
```

AST · строки 593–599

```
595 Объявляет — const bool bIsParam = InParam->HasAnyPropertyFlags(CPF_Parm);
596 Объявляет — const bool bIsReturnParam = InParam->HasAnyPropertyFlags(CPF_ReturnParm);
597 Объявляет — const bool bIsOutParam = InParam->HasAnyPropertyFlags(CPF_OutParm) && !InParam->HasAnyPropertyFlags(CPF_ConstParm);
598 Возвращает bIsParam && !bIsReturnParam && bIsOutParam
```

<a id="sym-315785"></a>

## PyUtil::ImportDefaultValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 601 · function

```
void PyUtil::ImportDefaultValue(const FProperty * InProp,void * InPropValue,const FString & InDefaultValue)
```

Передаёт управление PropertyAccessUtil::ImportDefaultPropertyValue с аргументами InProp, InPropValue, InDefaultValue. Сам вызов записан как отдельная инструкция.

AST · строки 601–604

```
603 Вызывает PropertyAccessUtil::ImportDefaultPropertyValue(InProp, InPropValue, InDefaultValue)
```

<a id="sym-315786"></a>

## PyUtil::InvokeFunctionCall

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 606 · function

```
bool PyUtil::InvokeFunctionCall(UObject * InObj,const UFunction * InFunc,void * InBaseParamsAddr,const TCHAR * InErrorCtxt)
```

AST с фрагментами · строки 606–650

```
611 Если (!IsInGameThread())
613   Объявляет — FPyScopedGIL GIL;
614   Вызывает SetPythonError(PyExc_RuntimeError, InErrorCtxt, TEXT("Attempted to access Unreal API from outside the main game thread."))
615   Возвращает false
618 Объявляет — bool bThrewException = false;
619 Объявляет — FScopedScriptExceptionHandler ExceptionHandler([InErrorCtxt, &bThrewException](ELogVerbosity::Type Verbosity, const TCHAR* ExceptionMessage, const TCHAR* StackMessage) { if (Verbosity == ELogVerbosity::Error) { FPyScopedGIL GIL; SetPythonError(PyExc_RuntimeError, InErrorCtxt, ExceptionMessage); bThrewException = true; } else if (Verbosity == ELogVerbosity::Warning) { FPyScopedGIL GIL; if (SetPythonWarning(PyExc_RuntimeWarning, InErrorCtxt, ExceptionMessage) == -1) { // -1 from SetPythonWarning means the warning should be an exception bThrewException = true; } } else { #if !NO_LOGGING FMsg::Logf_Internal(__FILE__, __LINE__, LogPython.GetCategoryName(), Verbosity, TEXT("%s"), ExceptionMessage); #endif } });
644 Объявляет — FEditorScriptExecutionGuard ScriptGuard;
645 Объявляет — Py_BEGIN_ALLOW_THREADS InObj->ProcessEvent((UFunction*)InFunc, InBaseParamsAddr);
647 Объявляет — Py_END_ALLOW_THREADS return
649 Операция — !bThrewException
```

<a id="sym-315787"></a>

## PyUtil::InvokeFunctionCall::__anon63c36adf0202

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 620 · function

```
PyUtil::InvokeFunctionCall::__anon63c36adf0202(ELogVerbosity::Type Verbosity, const TCHAR* ExceptionMessage, const TCHAR* StackMessage)
```

Лямбда AST · строки 620–642

```
619 Захват лямбды — [InErrorCtxt, &bThrewException]
621 Если (Verbosity == ELogVerbosity::Error)
623   Объявляет — FPyScopedGIL GIL;
624   Вызывает SetPythonError(PyExc_RuntimeError, InErrorCtxt, ExceptionMessage)
625   Записывает в bThrewException значение true
627 Иначе
627   Если (Verbosity == ELogVerbosity::Warning)
629     Объявляет — FPyScopedGIL GIL;
630     Если (SetPythonWarning(PyExc_RuntimeWarning, InErrorCtxt, ExceptionMessage) == -1)
633       Записывает в bThrewException значение true
636   Иначе
638     Ветка препроцессора — #if !NO_LOGGING
639       Вызывает FMsg::Logf_Internal(__FILE__, __LINE__, LogPython.GetCategoryName(), Verbosity, TEXT("%s"), ExceptionMessage)
```

<a id="sym-315788"></a>

## PyUtil::InspectFunctionArgs

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 652 · function

```
bool PyUtil::InspectFunctionArgs(PyObject * InFunc,TArray<FString> & OutArgNames,TArray<FPyObjectPtr> * OutArgDefaults)
```

AST · строки 652–706

```
654 Если (!PyFunction_Check(InFunc) && !PyMethod_Check(InFunc))
656   Возвращает false
659 Объявляет — FPyObjectPtr PyInspectModule = FPyObjectPtr::StealReference(PyImport_ImportModule("inspect"));
660 Если (PyInspectModule)
662   Объявляет — PyObject* PyInspectDict = PyModule_GetDict(PyInspectModule);
663   Объявляет — PyObject* PyGetArgSpecFunc = PyDict_GetItemString(PyInspectDict, "getfullargspec");
664   Если (PyGetArgSpecFunc)
666     Объявляет — FPyObjectPtr PyGetArgSpecResult = FPyObjectPtr::StealReference(PyObject_CallFunctionObjArgs(PyGetArgSpecFunc, InFunc, nullptr));
667     Если (PyGetArgSpecResult)
669       Объявляет — PyObject* PyFuncArgNames = PyTuple_GetItem(PyGetArgSpecResult, 0);
670       Объявляет — const int32 NumArgNames = (PyFuncArgNames && PyFuncArgNames != Py_None) ? PySequence_Size(PyFuncArgNames) : 0;
672       Объявляет — PyObject* PyFuncArgDefaults = PyTuple_GetItem(PyGetArgSpecResult, 3);
673       Объявляет — const int32 NumArgDefaults = (PyFuncArgDefaults && PyFuncArgDefaults != Py_None) ? PySequence_Size(PyFuncArgDefaults) : 0;
675       Вызывает OutArgNames.Reset(NumArgNames)
676       Если (OutArgDefaults)
678         Вызывает OutArgDefaults->Reset(NumArgNames)
682       Цикл — for (int32 ArgNameIndex = 0; ArgNameIndex < NumArgNames; ++ArgNameIndex)
684         Объявляет — PyObject* PyArgName = PySequence_GetItem(PyFuncArgNames, ArgNameIndex);
685         Вызывает OutArgNames.Emplace(PyObjectToUEString(PyArgName))
689       Если (OutArgDefaults)
691         Вызывает OutArgDefaults->AddDefaulted(NumArgNames - NumArgDefaults)
692         Цикл — for (int32 ArgDefaultIndex = 0; ArgDefaultIndex < NumArgDefaults; ++ArgDefaultIndex)
694           Объявляет — PyObject* PyArgDefault = PySequence_GetItem(PyFuncArgDefaults, ArgDefaultIndex);
695           Вызывает OutArgDefaults->Emplace(FPyObjectPtr::NewReference(PyArgDefault))
699       Вызывает check(!OutArgDefaults || OutArgNames.Num() == OutArgDefaults->Num())
700       Возвращает true
705 Возвращает false
```

<a id="sym-315789"></a>

## PyUtil::ValidateContainerTypeParam

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 708 · function

```
int PyUtil::ValidateContainerTypeParam(PyObject * InPyObj,FPropertyDef & OutPropDef,const char * InPythonArgName,const TCHAR * InErrorCtxt)
```

AST · строки 708–744

```
710 Если (PyObject_IsInstance(InPyObj, (PyObject*)&PyWrapperArrayType) == 1 || PyObject_IsInstance(InPyObj, (PyObject*)&PyWrapperSetType) == 1 || PyObject_IsInstance(InPyObj, (PyObject*)&PyWrapperMapType) == 1 )
715   Вызывает SetPythonError(PyExc_TypeError, InErrorCtxt, *FString::Printf(TEXT("'%s' (%s) cannot be a container element type (directly nested containers are not supported - consider using an intermediary struct instead)"), UTF8_TO_TCHAR(InPythonArgName), *GetFriendlyTypename(InPyObj)))
716   Возвращает -1
719 Если (PyType_Check(InPyObj) != 1)
721   Вызывает SetPythonError(PyExc_TypeError, InErrorCtxt, *FString::Printf(TEXT("'%s' (%s) must be a type"), UTF8_TO_TCHAR(InPythonArgName), *GetFriendlyTypename(InPyObj)))
722   Возвращает -1
725 Если (!CalculatePropertyDef((PyTypeObject*)InPyObj, OutPropDef))
727   Вызывает SetPythonError(PyExc_TypeError, InErrorCtxt, *FString::Printf(TEXT("Failed to convert '%s' (%s) to a 'Property' class"), UTF8_TO_TCHAR(InPythonArgName), *GetFriendlyTypename(InPyObj)))
728   Возвращает -1
731 Если (OutPropDef.KeyDef.IsValid() || OutPropDef.ValueDef.IsValid())
733   Вызывает SetPythonError(PyExc_TypeError, InErrorCtxt, *FString::Printf(TEXT("'%s' (%s) cannot be a container element type"), UTF8_TO_TCHAR(InPythonArgName), *GetFriendlyTypename(InPyObj)))
734   Возвращает -1
737 Если (OutPropDef.PropertyClass->HasAnyClassFlags(CLASS_Abstract))
739   Вызывает SetPythonError(PyExc_TypeError, InErrorCtxt, *FString::Printf(TEXT("'%s' (%s) converted to '%s' which is an abstract 'Property' class"), UTF8_TO_TCHAR(InPythonArgName), *GetFriendlyTypename(InPyObj), *OutPropDef.PropertyClass->GetName()))
740   Возвращает -1
743 Возвращает 0
```

<a id="sym-315790"></a>

## PyUtil::ValidateContainerLenParam

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 746 · function

```
int PyUtil::ValidateContainerLenParam(PyObject * InPyObj,int32 & OutLen,const char * InPythonArgName,const TCHAR * InErrorCtxt)
```

AST · строки 746–761

```
748 Если (!PyConversion::Nativize(InPyObj, OutLen))
750   Вызывает SetPythonError(PyExc_TypeError, InErrorCtxt, *FString::Printf(TEXT("Failed to convert '%s' (%s) to 'int32'"), UTF8_TO_TCHAR(InPythonArgName), *GetFriendlyTypename(InPyObj)))
751   Возвращает -1
754 Если (OutLen < 0)
756   Вызывает SetPythonError(PyExc_Exception, InErrorCtxt, *FString::Printf(TEXT("'%s' must be positive"), UTF8_TO_TCHAR(InPythonArgName)))
757   Возвращает -1
760 Возвращает 0
```

<a id="sym-315791"></a>

## PyUtil::ValidateContainerIndexParam

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 763 · function

```
int PyUtil::ValidateContainerIndexParam(const Py_ssize_t InIndex,const Py_ssize_t InLen,const FProperty * InProp,const TCHAR * InErrorCtxt)
```

AST · строки 763–772

```
765 Если (InIndex < 0 || InIndex >= InLen)
767   Вызывает SetPythonError(PyExc_IndexError, InErrorCtxt, *FString::Printf(TEXT("Index %zd is out-of-bounds (len: %zd) for property '%s' (%s)"), InIndex, InLen, *InProp->GetName(), *InProp->GetClass()->GetName()))
768   Возвращает -1
771 Возвращает 0
```

<a id="sym-315792"></a>

## PyUtil::ResolveContainerIndexParam

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 774 · function

```
Py_ssize_t PyUtil::ResolveContainerIndexParam(const Py_ssize_t InIndex,const Py_ssize_t InLen)
```

AST · строки 774–777

```
776 Возвращает InIndex < 0 ? InIndex + InLen : InIndex
```

<a id="sym-315793"></a>

## PyUtil::NewObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 779 · function

```
UObject * PyUtil::NewObject(UClass * InObjClass,UObject * InObjectOuter,const FName InObjectName,UClass * InBaseClass,const TCHAR * InErrorCtxt)
```

AST с фрагментами · строки 779–859

```
781 Если (InObjClass)
783   Если (InObjClass->IsChildOf<UBlueprintFunctionLibrary>())
786     Вызывает SetPythonWarning(PyExc_DeprecationWarning, InErrorCtxt, *FString::Printf(TEXT("Creating an instance of a BlueprintFunctionLibrary has been deprecated since UE 5.5 and will be removed in the future. Call its classmethods directly on the class, eg, 'unreal.%s.foo()'."), *PyGenUtil::GetClassPythonName(InObjClass)))
792   Иначе
792     Если (InObjClass->IsChildOf<UEngineSubsystem>())
795       Вызывает SetPythonWarning(PyExc_DeprecationWarning, InErrorCtxt, *FString::Printf(TEXT("Creating an instance of an Engine subsystem has been deprecated since UE 5.2 and will be removed in the future. Use 'unreal.get_engine_subsystem(unreal.%s)' to get the subsystem instance."), *PyGenUtil::GetClassPythonName(InObjClass)))
801   Ветка препроцессора — #if WITH_EDITOR
802     Объявляет — else if (InObjClass->IsChildOf<UEditorSubsystem>())
805     Вызывает SetPythonWarning(PyExc_DeprecationWarning, InErrorCtxt, *FString::Printf(TEXT("Creating an instance of an Editor subsystem has been deprecated since UE 5.2 and will be removed in the future. Use 'unreal.get_editor_subsystem(unreal.%s)' to get the subsystem instance."), *PyGenUtil::GetClassPythonName(InObjClass)))
813   Если (InObjClass == UPackage::StaticClass())
815     Если (InObjectName.IsNone())
817       Вызывает SetPythonError(PyExc_Exception, InErrorCtxt, TEXT("Name cannot be 'None' when creating a 'Package'"))
818       Возвращает nullptr
821   Иначе
821     Если (!InObjectOuter)
823       Вызывает SetPythonError(PyExc_Exception, InErrorCtxt, *FString::Printf(TEXT("Outer cannot be null when creating a '%s'"), *InObjClass->GetName()))
824       Возвращает nullptr
827   Если (InObjectOuter && !InObjectOuter->IsA(InObjClass->ClassWithin))
829     Вызывает SetPythonError(PyExc_TypeError, InErrorCtxt, *FString::Printf(TEXT("Outer '%s' was of type '%s' but must be of type '%s'"), *InObjectOuter->GetPathName(), *InObjectOuter->GetClass()->GetName(), *InObjClass->ClassWithin->GetName()))
830     Возвращает nullptr
833   Если (InBaseClass && !InObjClass->IsChildOf(InBaseClass))
835     Вызывает SetPythonError(PyExc_TypeError, InErrorCtxt, *FString::Printf(TEXT("Class was of type '%s' but must be of type '%s'"), *InObjClass->GetName(), *InBaseClass->GetName()))
836     Возвращает nullptr
839   Если (InObjClass->HasAnyClassFlags(CLASS_Abstract))
841     Вызывает SetPythonError(PyExc_Exception, InErrorCtxt, *FString::Printf(TEXT("Class '%s' is abstract"), *InObjClass->GetName()))
842     Возвращает nullptr
845   Объявляет — UObject* ObjectInstance = ::NewObject<UObject>(InObjectOuter, InObjClass, InObjectName, RF_Transactional);
846   Если (!ObjectInstance)
848     Вызывает SetPythonError(PyExc_Exception, InErrorCtxt, TEXT("NewObject returned a null instance"))
849     Возвращает nullptr
852   Возвращает ObjectInstance
854 Иначе
856   Вызывает SetPythonError(PyExc_Exception, InErrorCtxt, TEXT("Class is null"))
857   Возвращает nullptr
```

<a id="sym-315794"></a>

## PyUtil::GetOwnerObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 861 · function

```
UObject * PyUtil::GetOwnerObject(PyObject * InPyObj)
```

AST · строки 861–886

```
863 Объявляет — FPyWrapperOwnerContext OwnerContext = FPyWrapperOwnerContext(InPyObj);
864 Цикл с условием — while (OwnerContext.HasOwner())
866   Объявляет — PyObject* PyObj = OwnerContext.GetOwnerObject();
868   Если (PyObject_IsInstance(PyObj, (PyObject*)&PyWrapperObjectType) == 1)
871     Возвращает ((FPyWrapperObject*)PyObj)->ObjectInstance
874   Если (PyObject_IsInstance(PyObj, (PyObject*)&PyWrapperStructType) == 1)
877     Записывает в OwnerContext значение ((FPyWrapperStruct*)PyObj)->OwnerContext
878     Переходит к следующей итерации — continue;
882   Выходит из ближайшего цикла или switch — break;
885 Возвращает nullptr
```

<a id="sym-315795"></a>

## PyUtil::GetPropertyValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 888 · function

```
PyObject * PyUtil::GetPropertyValue(const UStruct * InStruct,const void * InStructData,const FProperty * InProp,const char * InAttributeName,PyObject * InOwnerPyObject,const TCHAR * InErrorCtxt)
```

AST · строки 888–915

```
890 Если (InStruct && InProp && ensureAlways(InStructData))
892   Объявляет — const EPropertyAccessResultFlags AccessResult = PropertyAccessUtil::CanGetPropertyValue(InProp);
893   Если (EnumHasAnyFlags(AccessResult, EPropertyAccessResultFlags::PermissionDenied))
895     Если (EnumHasAnyFlags(AccessResult, EPropertyAccessResultFlags::AccessProtected))
897       Вызывает SetPythonError(PyExc_Exception, InErrorCtxt, *FString::Printf(TEXT("Property '%s' for attribute '%s' on '%s' is protected and cannot be read"), *InProp->GetName(), UTF8_TO_TCHAR(InAttributeName), *InStruct->GetName()))
898       Возвращает nullptr
901     Вызывает SetPythonError(PyExc_Exception, InErrorCtxt, *FString::Printf(TEXT("Property '%s' for attribute '%s' on '%s' cannot be read"), *InProp->GetName(), UTF8_TO_TCHAR(InAttributeName), *InStruct->GetName()))
902     Возвращает nullptr
905   Объявляет — PyObject* PyPropObj = nullptr;
906   Если (!PyConversion::PythonizeProperty_InContainer(InProp, InStructData, 0, PyPropObj, EPyConversionMethod::Reference, InOwnerPyObject))
908     Вызывает SetPythonError(PyExc_TypeError, InErrorCtxt, *FString::Printf(TEXT("Failed to convert property '%s' (%s) for attribute '%s' on '%s'"), *InProp->GetName(), *InProp->GetClass()->GetName(), UTF8_TO_TCHAR(InAttributeName), *InStruct->GetName()))
909     Возвращает nullptr
911   Возвращает PyPropObj
914 Операция — Py_RETURN_NONE
```

<a id="sym-315796"></a>

## PyUtil::SetPropertyValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 917 · function

```
int PyUtil::SetPropertyValue(const UStruct * InStruct,void * InStructData,PyObject * InValue,const FProperty * InProp,const char * InAttributeName,const FPropertyAccessChangeNotify * InChangeNotify,const uint64 InReadOnlyFlags,const bool InOwnerIsTemplate,const TCHAR * InErrorCtxt,const TConstArrayView<void * > & InArchetypeInstStructData)
```

AST · строки 917–966

```
919 Если (!InValue)
921   Вызывает SetPythonError(PyExc_TypeError, InErrorCtxt, *FString::Printf(TEXT("Cannot delete attribute '%s' from '%s'"), UTF8_TO_TCHAR(InAttributeName), (InStruct ? *InStruct->GetName() : TEXT(""))))
922   Возвращает -1
925 Если (InStruct && InProp && ensureAlways(InStructData))
927   Объявляет — const EPropertyAccessResultFlags AccessResult = PropertyAccessUtil::CanSetPropertyValue(InProp, InReadOnlyFlags, InOwnerIsTemplate);
928   Если (EnumHasAnyFlags(AccessResult, EPropertyAccessResultFlags::PermissionDenied))
930     Если (EnumHasAnyFlags(AccessResult, EPropertyAccessResultFlags::AccessProtected))
932       Вызывает SetPythonError(PyExc_Exception, InErrorCtxt, *FString::Printf(TEXT("Property '%s' for attribute '%s' on '%s' is protected and cannot be set"), *InProp->GetName(), UTF8_TO_TCHAR(InAttributeName), *InStruct->GetName()))
933       Возвращает -1
936     Если (EnumHasAnyFlags(AccessResult, EPropertyAccessResultFlags::CannotEditTemplate))
938       Вызывает SetPythonError(PyExc_Exception, InErrorCtxt, *FString::Printf(TEXT("Property '%s' for attribute '%s' on '%s' cannot be edited on templates"), *InProp->GetName(), UTF8_TO_TCHAR(InAttributeName), *InStruct->GetName()))
939       Возвращает -1
942     Если (EnumHasAnyFlags(AccessResult, EPropertyAccessResultFlags::CannotEditInstance))
944       Вызывает SetPythonError(PyExc_Exception, InErrorCtxt, *FString::Printf(TEXT("Property '%s' for attribute '%s' on '%s' cannot be edited on instances"), *InProp->GetName(), UTF8_TO_TCHAR(InAttributeName), *InStruct->GetName()))
945       Возвращает -1
948     Если (EnumHasAnyFlags(AccessResult, EPropertyAccessResultFlags::ReadOnly))
950       Вызывает SetPythonError(PyExc_Exception, InErrorCtxt, *FString::Printf(TEXT("Property '%s' for attribute '%s' on '%s' is read-only and cannot be set"), *InProp->GetName(), UTF8_TO_TCHAR(InAttributeName), *InStruct->GetName()))
951       Возвращает -1
954     Вызывает SetPythonError(PyExc_Exception, InErrorCtxt, *FString::Printf(TEXT("Property '%s' for attribute '%s' on '%s' cannot be set"), *InProp->GetName(), UTF8_TO_TCHAR(InAttributeName), *InStruct->GetName()))
955     Возвращает -1
958   Если (!PyConversion::NativizeProperty_InContainer(InValue, InProp, InStructData, 0, InArchetypeInstStructData, InChangeNotify))
960     Вызывает SetPythonError(PyExc_TypeError, InErrorCtxt, *FString::Printf(TEXT("Failed to convert type '%s' to property '%s' (%s) for attribute '%s' on '%s'"), *GetFriendlyTypename(InValue), *InProp->GetName(), *InProp->GetClass()->GetName(), UTF8_TO_TCHAR(InAttributeName), *InStruct->GetName()))
961     Возвращает -1
965 Возвращает 0
```

<a id="sym-315797"></a>

## PyUtil::HasLength

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 968 · function

```
bool PyUtil::HasLength(PyObject * InObj)
```

AST · строки 968–971

```
970 Возвращает HasLength(Py_TYPE(InObj)) && PyObject_Length(InObj) != -1
```

<a id="sym-315798"></a>

## PyUtil::HasLength

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 973 · function

```
bool PyUtil::HasLength(PyTypeObject * InType)
```

AST · строки 973–976

```
975 Возвращает InType->tp_dict && PyDict_GetItemString(InType->tp_dict, "__len__")
```

<a id="sym-315799"></a>

## PyUtil::IsMappingType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 978 · function

```
bool PyUtil::IsMappingType(PyObject * InObj)
```

AST · строки 978–981

```
980 Возвращает HasLength(InObj) && IsMappingType(Py_TYPE(InObj))
```

<a id="sym-315800"></a>

## PyUtil::IsMappingType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 983 · function

```
bool PyUtil::IsMappingType(PyTypeObject * InType)
```

AST · строки 983–990

```
989 Возвращает InType->tp_dict && PyDict_GetItemString(InType->tp_dict, "keys")
```

<a id="sym-315801"></a>

## PyUtil::FOnDiskModules::AddModules

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 992 · function

```
void PyUtil::FOnDiskModules::AddModules(const TCHAR * InPath)
```

AST · строки 992–1025

```
994 Объявляет — IFileManager& FileManager = IFileManager::Get();
995 Вызывает FileManager.IterateDirectory(InPath, [this, &FileManager](const TCHAR* FilenameOrDirectory, bool bIsDirectory) { FString FullPath = FPaths::ConvertRelativePathToFull(FilenameOrDirectory); bool bPassedWildcard = true; if (!ModuleNameWildcard.IsEmpty()) { // TODO: Would be nice to use FPathsView and FStringView here, but FStringView doesn't implement MatchesWildcard (though the implementation could easily be ported) const FString CleanName = FPaths::GetCleanFilename(FullPath); bPassedWildcard = CleanName.MatchesWildcard(ModuleNameWildcard, ESearchCase::CaseSensitive); } if (bPassedWildcard) { if (bIsDirectory) { FullPath /= TEXT("__init__.py"); if (FileManager.FileExists(*FullPath)) { CachedModules.Add(MoveTemp(FullPath)); } } else if (FPathViews::GetExtension(FullPath) == TEXT("py")) { CachedModules.Add(MoveTemp(FullPath)); } } return true; })
```

<a id="sym-315802"></a>

## PyUtil::FOnDiskModules::AddModules::__anon63c36adf0302

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 996 · function

```
PyUtil::FOnDiskModules::AddModules::__anon63c36adf0302(const TCHAR* FilenameOrDirectory, bool bIsDirectory)
```

Лямбда AST · строки 996–1024

```
995 Захват лямбды — [this, &FileManager]
997 Объявляет — FString FullPath = FPaths::ConvertRelativePathToFull(FilenameOrDirectory);
999 Объявляет — bool bPassedWildcard = true;
1000 Если (!ModuleNameWildcard.IsEmpty())
1003   Объявляет — const FString CleanName = FPaths::GetCleanFilename(FullPath);
1004   Записывает в bPassedWildcard значение CleanName.MatchesWildcard(ModuleNameWildcard, ESearchCase::CaseSensitive)
1007 Если (bPassedWildcard)
1009   Если (bIsDirectory)
1011     Обновляет FullPath операцией /= с TEXT("__init__.py")
1012     Если (FileManager.FileExists(*FullPath))
1014       Вызывает CachedModules.Add(MoveTemp(FullPath))
1017   Иначе
1017     Если (FPathViews::GetExtension(FullPath) == TEXT("py"))
1019       Вызывает CachedModules.Add(MoveTemp(FullPath))
1023 Возвращает true
```

<a id="sym-315803"></a>

## PyUtil::FOnDiskModules::RemoveModules

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1027 · function

```
void PyUtil::FOnDiskModules::RemoveModules(const TCHAR * InPath)
```

AST · строки 1027–1036

```
1029 Цикл — for (auto It = CachedModules.CreateIterator(); It; ++It)
1031   Если (It->StartsWith(InPath))
1033     Вызывает It.RemoveCurrent()
```

<a id="sym-315804"></a>

## PyUtil::FOnDiskModules::HasModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1038 · function

```
bool PyUtil::FOnDiskModules::HasModule(const TCHAR * InModuleName,FString * OutResolvedFile) const
```

AST · строки 1038–1057

```
1040 Объявляет — const FString ModuleSingleFile = FString::Printf(TEXT("/%s.py"), InModuleName);
1041 Объявляет — const FString ModuleFolderName = FString::Printf(TEXT("/%s/__init__.py"), InModuleName);
1043 Перебор — for (const FString& CachedModule : CachedModules)
1045   Если (CachedModule.EndsWith(ModuleSingleFile, ESearchCase::CaseSensitive) || CachedModule.EndsWith(ModuleFolderName, ESearchCase::CaseSensitive))
1047     Если (OutResolvedFile)
1049       Записывает в *OutResolvedFile значение CachedModule
1052     Возвращает true
1056 Возвращает false
```

<a id="sym-315805"></a>

## PyUtil::GetOnDiskUnrealModulesCache

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1059 · function

```
FOnDiskModules & PyUtil::GetOnDiskUnrealModulesCache()
```

Границы Ctags · строки 1059–1063

```
1061 Объявляет — static FOnDiskModules OnDiskUnrealModules(TEXT("unreal_*"));
1062 Возвращает OnDiskUnrealModules
```

<a id="sym-315806"></a>

## PyUtil::IsModuleAvailableForImport

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1065 · function

```
bool PyUtil::IsModuleAvailableForImport(const TCHAR * InModuleName,const FOnDiskModules * InOnDiskModules,FString * OutResolvedFile)
```

AST с фрагментами · строки 1065–1131

```
1067 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PyUtil::IsModuleAvailableForImport)
1070 Если (PyObject* PyModulesDict = PySys_GetObject(PyCStrCast("modules")))
1072   Если (PyObject* PyModuleValue = PyDict_GetItemString(PyModulesDict, TCHAR_TO_UTF8(InModuleName)))
1074     Если (OutResolvedFile)
1076       Объявляет — PyObject* PyModuleDict = PyModule_GetDict(PyModuleValue);
1077       Если (PyObject* PyModuleFile = PyDict_GetItemString(PyModuleDict, "__file__"))
1079         Записывает в *OutResolvedFile значение PyObjectToUEString(PyModuleFile)
1083     Возвращает true
1088 Если (InOnDiskModules)
1090   Возвращает InOnDiskModules->HasModule(InModuleName, OutResolvedFile)
1094 Если (PyObject* PyPathList = PySys_GetObject(PyCStrCast("path")))
1096   Объявляет — const FString ModuleSingleFile = FString::Printf(TEXT("%s.py"), InModuleName);
1097   Объявляет — const FString ModuleFolderName = FString::Printf(TEXT("%s/__init__.py"), InModuleName);
1099   Объявляет — const Py_ssize_t PathListSize = PyList_Size(PyPathList);
1100   Цикл — for (Py_ssize_t PathListIndex = 0; PathListIndex < PathListSize; ++PathListIndex)
1102     Объявляет — PyObject* PyPathItem = PyList_GetItem(PyPathList, PathListIndex);
1103     Если (PyPathItem)
1105       Объявляет — const FString CurPath = PyObjectToUEString(PyPathItem);
1107       Если (FPaths::FileExists(CurPath / ModuleSingleFile))
1109         Если (OutResolvedFile)
1111           Записывает в *OutResolvedFile значение CurPath / ModuleSingleFile
1114         Возвращает true
1117       Если (FPaths::FileExists(CurPath / ModuleFolderName))
1119         Если (OutResolvedFile)
1121           Записывает в *OutResolvedFile значение CurPath / ModuleFolderName
1124         Возвращает true
1130 Возвращает false
```

<a id="sym-315807"></a>

## PyUtil::IsModuleImported

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1133 · function

```
bool PyUtil::IsModuleImported(const TCHAR * InModuleName,PyObject ** OutPyModule)
```

AST · строки 1133–1149

```
1135 Если (PyObject* PyModulesDict = PySys_GetObject(PyCStrCast("modules")))
1137   Если (PyObject* PyModuleValue = PyDict_GetItemString(PyModulesDict, TCHAR_TO_UTF8(InModuleName)))
1139     Если (OutPyModule)
1141       Записывает в *OutPyModule значение PyModuleValue
1144     Возвращает true
1148 Возвращает false
```

<a id="sym-315808"></a>

## PyUtil::GetInterpreterExecutablePath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1151 · function

```
FString PyUtil::GetInterpreterExecutablePath(bool * OutIsEnginePython)
```

AST · строки 1151–1176

```
1154 Объявляет — FString PythonPath = UTF8_TO_TCHAR(UE_PYTHON_DIR);
1156 Если (OutIsEnginePython)
1158   Записывает в *OutIsEnginePython значение PythonPath.Contains(TEXT("{ENGINE_DIR}"), ESearchCase::CaseSensitive)
1160 Вызывает PythonPath.ReplaceInline(TEXT("{ENGINE_DIR}"), *FPaths::EngineDir(), ESearchCase::CaseSensitive)
1162 Вызывает FPaths::NormalizeDirectoryName(PythonPath)
1163 Вызывает FPaths::RemoveDuplicateSlashes(PythonPath)
1165 Ветка препроцессора — #if PLATFORM_WINDOWS
1166   Обновляет PythonPath операцией /= с TEXT("python.exe")
1167   Ветка препроцессора — #elif PLATFORM_MAC || PLATFORM_LINUX
1168     Обновляет PythonPath операцией /= с TEXT("bin/python3")
1169     Ветка препроцессора — #else
1170       Операция — static_assert(false, "Python not supported on this platform!");
1173 Записывает в PythonPath значение FPaths::ConvertRelativePathToFull(PythonPath)
1175 Возвращает PythonPath
```

<a id="sym-315809"></a>

## PyUtil::GetArchString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1178 · function

```
FString PyUtil::GetArchString()
```

AST · строки 1178–1185

```
1180 Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY
1181   Возвращает TEXT("Arm64")
1182   Ветка препроцессора — #else
1183     Возвращает TEXT("X64")
```

<a id="sym-315810"></a>

## PyUtil::GetSitePackageSubdirs

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1187 · function

```
const TArray<FString> & PyUtil::GetSitePackageSubdirs()
```

Границы Ctags · строки 1187–1195

```
1189 Объявляет — const static TArray<FString> CheckSitePackageDirs = { FPaths::Combine(TEXT("Lib"), FPlatformMisc::GetUBTPlatform(), PyUtil::GetArchString(), TEXT("site-packages")), FPaths::Combine(TEXT("Lib"), FPlatformMisc::GetUBTPlatform(), TEXT("site-packages")), FPaths::Combine(TEXT("Lib"), TEXT("site-packages")), };
1194 Возвращает CheckSitePackageDirs
```

<a id="sym-315811"></a>

## PyUtil::AddSitePackagesPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1198 · function

```
void PyUtil::AddSitePackagesPath(const FString & InPath)
```

AST · строки 1198–1246

```
1200 Если (!IFileManager::Get().DirectoryExists(*InPath))
1202   Завершает вызов без значения
1205 Ветка препроцессора — #if PY_MAJOR_VERSION >= 3 && PY_MINOR_VERSION >= 13
1207   Если (FPyObjectPtr PySiteModule = FPyObjectPtr::StealReference(PyImport_ImportModule("site")))
1209     Объявляет — PyObject* PySiteDict = PyModule_GetDict(PySiteModule);
1210     Если (PyObject* PyAddSiteDirFunc = PyDict_GetItemString(PySiteDict, "addsitedir"))
1212       Объявляет — FPyObjectPtr PyPath;
1213       Если (PyConversion::Pythonize(InPath, PyPath.Get(), PyConversion::ESetErrorState::No))
1215         Объявляет — FPyObjectPtr PyAddSiteDirResult = FPyObjectPtr::StealReference(PyObject_CallFunctionObjArgs(PyAddSiteDirFunc, PyPath.Get(), nullptr));
1217         Если (!PyAddSiteDirResult)
1219           Вызывает PyUtil::LogPythonError()
1224   Ветка препроцессора — #else
1228     Объявляет — FString PyCommandStr = FString::Printf(TEXT( "import io\n" "import site\n" "old_TextIOWrapper = io.TextIOWrapper\n" // Save the existing io.TextIOWrapper implementation "def TextIOWrapper_utf8(buffer, encoding = None):\n" "    return old_TextIOWrapper(buffer, encoding='utf-8')\n" // Create a new io.TextIOWrapper forcing the encoding to be utf-8 "io.TextIOWrapper = TextIOWrapper_utf8\n" // Redefine io.TextIOWrapper "try:\n" "    site.addsitedir(r\"%s\")\n" // sets the sitedir "finally:\n" "    io.TextIOWrapper = old_TextIOWrapper\n" // Reset io.TextIOWrapper to the original implementation ), *InPath);
1244     Вызывает ensure(IPythonScriptPlugin::Get()->ExecPythonCommand(*PyCommandStr))
```

<a id="sym-315812"></a>

## PyUtil::AddSystemPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1248 · function

```
void PyUtil::AddSystemPath(const FString & InPath)
```

AST · строки 1248–1267

```
1250 Если (!IFileManager::Get().DirectoryExists(*InPath))
1252   Завершает вызов без значения
1255 Если (PyObject* PyPathList = PySys_GetObject(PyCStrCast("path")))
1257   Объявляет — FPyObjectPtr PyPath;
1258   Если (PyConversion::Pythonize(InPath, PyPath.Get(), PyConversion::ESetErrorState::No))
1260     Если (PySequence_Contains(PyPathList, PyPath) != 1)
1262       Вызывает PyList_Append(PyPathList, PyPath)
```

<a id="sym-315813"></a>

## PyUtil::RemoveSystemPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1269 · function

```
void PyUtil::RemoveSystemPath(const FString & InPath)
```

AST · строки 1269–1282

```
1271 Если (PyObject* PyPathList = PySys_GetObject(PyCStrCast("path")))
1273   Объявляет — FPyObjectPtr PyPath;
1274   Если (PyConversion::Pythonize(InPath, PyPath.Get(), PyConversion::ESetErrorState::No))
1276     Если (PySequence_Contains(PyPathList, PyPath) == 1)
1278       Вызывает PySequence_DelItem(PyPathList, PySequence_Index(PyPathList, PyPath))
```

<a id="sym-315814"></a>

## PyUtil::GetSystemPaths

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1284 · function

```
TArray<FString> PyUtil::GetSystemPaths()
```

AST · строки 1284–1299

```
1286 Объявляет — TArray<FString> Paths;
1288 Если (PyObject* PyPathList = PySys_GetObject(PyCStrCast("path")))
1290   Объявляет — const Py_ssize_t PyPathLen = PyList_Size(PyPathList);
1291   Цикл — for (Py_ssize_t PyPathIndex = 0; PyPathIndex < PyPathLen; ++PyPathIndex)
1293     Объявляет — PyObject* PyPathItem = PyList_GetItem(PyPathList, PyPathIndex);
1294     Вызывает Paths.Add(PyObjectToUEString(PyPathItem))
1298 Возвращает Paths
```

<a id="sym-315815"></a>

## PyUtil::GetDocString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1301 · function

```
FString PyUtil::GetDocString(PyObject * InPyObj)
```

AST · строки 1301–1309

```
1303 Объявляет — FString DocString;
1304 Если (FPyObjectPtr DocStringObj = FPyObjectPtr::StealReference(PyObject_GetAttrString(InPyObj, "__doc__")))
1306   Записывает в DocString значение PyStringToUEString(DocStringObj)
1308 Возвращает DocString
```

<a id="sym-315816"></a>

## PyUtil::GetFriendlyStructValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1311 · function

```
FString PyUtil::GetFriendlyStructValue(const UScriptStruct * InStruct,const void * InStructValue,const uint32 InPortFlags)
```

AST · строки 1311–1345

```
1313 Объявляет — FString FriendlyStructValue;
1315 Если (PyTypeObject* PyStructType = FPyWrapperTypeRegistry::Get().GetWrappedStructType(InStruct))
1317   Обновляет FriendlyStructValue операцией += с TEXT('{')
1319   Объявляет — FPyWrapperStructMetaData* StructMetaData = FPyWrapperStructMetaData::GetMetaData(PyStructType);
1321   Объявляет — bool bFirst = true;
1322   Перебор — for (const PyGenUtil::FGeneratedWrappedMethodParameter& InitParam : StructMetaData->InitParams)
1324     Если (!bFirst)
1326       Обновляет FriendlyStructValue операцией += с TEXT(", ")
1328     Записывает в bFirst значение false
1330     Обновляет FriendlyStructValue операцией += с UTF8_TO_TCHAR(InitParam.ParamName.GetData())
1331     Обновляет FriendlyStructValue операцией += с TEXT(": ")
1333     Обновляет FriendlyStructValue операцией += с GetFriendlyPropertyValue(InitParam.ParamProp, InitParam.ParamProp->ContainerPtrToValuePtr<void>(InStructValue), InPortFlags | PPF_Delimited)
1336   Обновляет FriendlyStructValue операцией += с TEXT('}')
1338 Иначе
1340   Вызывает check(InStruct)
1341   Вызывает InStruct->ExportText(FriendlyStructValue, InStructValue, InStructValue, nullptr, InPortFlags, nullptr)
1344 Возвращает FriendlyStructValue
```

<a id="sym-315817"></a>

## PyUtil::GetFriendlyPropertyValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1347 · function

```
FString PyUtil::GetFriendlyPropertyValue(const FProperty * InProp,const void * InPropValue,const uint32 InPortFlags)
```

AST · строки 1347–1357

```
1349 Если (auto* CastProp = CastField<FStructProperty>(InProp))
1351   Возвращает GetFriendlyStructValue(CastProp->Struct, InPropValue, InPortFlags)
1354 Объявляет — FString FriendlyPropertyValue;
1355 Вызывает InProp->ExportTextItem_Direct(FriendlyPropertyValue, InPropValue, InPropValue, nullptr, InPortFlags, nullptr)
1356 Возвращает FriendlyPropertyValue
```

<a id="sym-315818"></a>

## PyUtil::GetFriendlyTypename

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1359 · function

```
FString PyUtil::GetFriendlyTypename(PyTypeObject * InPyType)
```

Возвращает результат UTF8_TO_TCHAR с аргументами InPyType->tp_name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1359–1362

```
1361 Возвращает UTF8_TO_TCHAR(InPyType->tp_name)
```

<a id="sym-315819"></a>

## PyUtil::GetFriendlyTypename

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1364 · function

```
FString PyUtil::GetFriendlyTypename(PyObject * InPyObj)
```

AST · строки 1364–1396

```
1366 Если (PyObject_IsInstance(InPyObj, (PyObject*)&PyWrapperArrayType) == 1)
1368   Объявляет — FPyWrapperArray* PyArray = (FPyWrapperArray*)InPyObj;
1369   Объявляет — const FString PropTypeName = PyArray->ArrayProp->Inner ? PyArray->ArrayProp->Inner->GetClass()->GetName() : FString();
1370   Возвращает FString::Printf(TEXT("%s (%s)"), UTF8_TO_TCHAR(Py_TYPE(InPyObj)->tp_name), *PropTypeName)
1373 Если (PyObject_IsInstance(InPyObj, (PyObject*)&PyWrapperFixedArrayType) == 1)
1375   Объявляет — FPyWrapperFixedArray* PyFixedArray = (FPyWrapperFixedArray*)InPyObj;
1376   Объявляет — const FString PropTypeName = PyFixedArray->ArrayProp ? PyFixedArray->ArrayProp->GetClass()->GetName() : FString();
1377   Возвращает FString::Printf(TEXT("%s (%s)"), UTF8_TO_TCHAR(Py_TYPE(InPyObj)->tp_name), *PropTypeName)
1380 Если (PyObject_IsInstance(InPyObj, (PyObject*)&PyWrapperSetType) == 1)
1382   Объявляет — FPyWrapperSet* PySet = (FPyWrapperSet*)InPyObj;
1383   Объявляет — const FString PropTypeName = PySet->SetProp ? PySet->SetProp->ElementProp->GetClass()->GetName() : FString();
1384   Возвращает FString::Printf(TEXT("%s (%s)"), UTF8_TO_TCHAR(Py_TYPE(InPyObj)->tp_name), *PropTypeName)
1387 Если (PyObject_IsInstance(InPyObj, (PyObject*)&PyWrapperMapType) == 1)
1389   Объявляет — FPyWrapperMap* PyMap = (FPyWrapperMap*)InPyObj;
1390   Объявляет — const FString PropKeyName = PyMap->MapProp ? PyMap->MapProp->KeyProp->GetClass()->GetName() : FString();
1391   Объявляет — const FString PropTypeName = PyMap->MapProp ? PyMap->MapProp->ValueProp->GetClass()->GetName() : FString();
1392   Возвращает FString::Printf(TEXT("%s (%s, %s)"), UTF8_TO_TCHAR(Py_TYPE(InPyObj)->tp_name), *PropKeyName, *PropTypeName)
1395 Возвращает GetFriendlyTypename(PyType_Check(InPyObj) ? (PyTypeObject*)InPyObj : Py_TYPE(InPyObj))
```

<a id="sym-315820"></a>

## PyUtil::GetCleanTypename

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1398 · function

```
FString PyUtil::GetCleanTypename(PyTypeObject * InPyType)
```

AST · строки 1398–1409

```
1400 Объявляет — FString Typename = UTF8_TO_TCHAR(InPyType->tp_name);
1402 Объявляет — int32 LastDotIndex = INDEX_NONE;
1403 Если (Typename.FindLastChar(TEXT('.'), LastDotIndex))
1405   Вызывает Typename.RemoveAt(0, LastDotIndex + 1, EAllowShrinking::No)
1408 Возвращает Typename
```

<a id="sym-315821"></a>

## PyUtil::GetCleanTypename

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1411 · function

```
FString PyUtil::GetCleanTypename(PyObject * InPyObj)
```

AST · строки 1411–1414

```
1413 Возвращает GetCleanTypename(PyType_Check(InPyObj) ? (PyTypeObject*)InPyObj : Py_TYPE(InPyObj))
```

<a id="sym-315822"></a>

## PyUtil::GetGeneratedTypeOuterAndName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1416 · function

```
void PyUtil::GetGeneratedTypeOuterAndName(PyTypeObject * InPyType,UObject * & OutOuter,FString & OutName)
```

AST · строки 1416–1497

```
1418 Записывает в OutOuter значение GetPythonTypeContainer()
1419 Записывает в OutName значение GetCleanTypename(InPyType)
1421 Объявляет — FString TypeFilename;
1424 Если (FPyObjectPtr PyInspectModule = FPyObjectPtr::StealReference(PyImport_ImportModule("inspect")))
1426   Объявляет — PyObject* PyInspectDict = PyModule_GetDict(PyInspectModule);
1427   Если (PyObject* PyGetFileFunc = PyDict_GetItemString(PyInspectDict, "getfile"))
1429     Если (FPyObjectPtr PyGetFileResult = FPyObjectPtr::StealReference(PyObject_CallFunctionObjArgs(PyGetFileFunc, InPyType, nullptr)))
1431       Записывает в TypeFilename значение PyObjectToUEString(PyGetFileResult)
1433     Иначе
1436       Вызывает PyErr_Clear()
1442 Если (TypeFilename.IsEmpty())
1445   Если (const FEvalStack::FEvalContext* CurrentContext = FEvalStack::Get().GetCurrentContext())
1447     Если (PyObject* PyGlobalsFile = PyDict_GetItemString(CurrentContext->GlobalDict, "__file__"))
1449       Записывает в TypeFilename значение PyObjectToUEString(PyGlobalsFile)
1455 Если (!TypeFilename.IsEmpty())
1457   Объявляет — FString TypePackageName;
1459   Вызывает FPaths::NormalizeFilename(TypeFilename)
1460   Если (!FPackageName::TryConvertFilenameToLongPackageName(TypeFilename, TypePackageName))
1462     Если (FPaths::IsUnderDirectory(TypeFilename, FPaths::EngineDir()))
1464       Вызывает FPaths::MakePathRelativeTo(TypeFilename, *FPaths::EngineDir())
1465       Записывает в TypePackageName значение FPaths::Combine(TEXTVIEW("/Engine"), TypeFilename)
1467     Иначе
1467       Если (FPaths::IsUnderDirectory(TypeFilename, FPaths::ProjectDir()))
1469         Вызывает FPaths::MakePathRelativeTo(TypeFilename, *FPaths::ProjectDir())
1470         Записывает в TypePackageName значение FPaths::Combine(TEXTVIEW("/Game"), TypeFilename)
1474   Если (TypePackageName.IsEmpty())
1478     Вызывает TypeFilename.ToLowerInline()
1479     Обновляет OutName операцией += с TStringBuilder<12>().Appendf(TEXT("_0x%08X"), FCrc::StrCrc32(*TypeFilename))
1481   Иначе
1484     Записывает в TypePackageName значение FPaths::ChangeExtension(TypePackageName, TEXT(""))
1485     Обновляет TypePackageName операцией += с TEXTVIEW("_PY")
1488     Объявляет — UPackage* TypePackage = FindObject<UPackage>(nullptr, *TypePackageName);
1489     Если (!TypePackage)
1491       Записывает в TypePackage значение NewObject<UPackage>(nullptr, *TypePackageName, RF_Public | RF_Transient)
1492       Вызывает TypePackage->SetPackageFlags(PKG_ContainsScript)
1494     Записывает в OutOuter значение TypePackage
```

<a id="sym-315823"></a>

## PyUtil::GetGeneratedTypeDisplayName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1499 · function

```
FString PyUtil::GetGeneratedTypeDisplayName(PyTypeObject * InPyType)
```

AST · строки 1499–1503

```
1501 Объявляет — FString CleanName = GetCleanTypename(InPyType);
1502 Возвращает FName::NameToDisplayString(CleanName, /*bIsBool*/false)
```

<a id="sym-315824"></a>

## PyUtil::GetErrorContext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1505 · function

```
FString PyUtil::GetErrorContext(PyTypeObject * InPyType)
```

Возвращает результат UTF8_TO_TCHAR с аргументами InPyType->tp_name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1505–1508

```
1507 Возвращает UTF8_TO_TCHAR(InPyType->tp_name)
```

<a id="sym-315825"></a>

## PyUtil::GetErrorContext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1510 · function

```
FString PyUtil::GetErrorContext(PyObject * InPyObj)
```

AST · строки 1510–1513

```
1512 Возвращает GetErrorContext(PyType_Check(InPyObj) ? (PyTypeObject*)InPyObj : Py_TYPE(InPyObj))
```

<a id="sym-315826"></a>

## PyUtil::SetPythonError

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1515 · function

```
void PyUtil::SetPythonError(PyObject * InException,PyTypeObject * InErrorContext,const TCHAR * InErrorMsg)
```

AST · строки 1515–1518

```
1517 Возвращает SetPythonError(InException, *GetErrorContext(InErrorContext), InErrorMsg)
```

<a id="sym-315827"></a>

## PyUtil::SetPythonError

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1520 · function

```
void PyUtil::SetPythonError(PyObject * InException,PyObject * InErrorContext,const TCHAR * InErrorMsg)
```

AST · строки 1520–1523

```
1522 Возвращает SetPythonError(InException, *GetErrorContext(InErrorContext), InErrorMsg)
```

<a id="sym-315828"></a>

## PyUtil::SetPythonError

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1525 · function

```
void PyUtil::SetPythonError(PyObject * InException,const TCHAR * InErrorContext,const TCHAR * InErrorMsg)
```

AST · строки 1525–1564

```
1528 Объявляет — FString InnerException;
1530 Объявляет — FPyObjectPtr PyExceptionType;
1531 Объявляет — FPyObjectPtr PyExceptionValue;
1532 Объявляет — FPyObjectPtr PyExceptionTraceback;
1533 Вызывает PyErr_Fetch(&PyExceptionType.Get(), &PyExceptionValue.Get(), &PyExceptionTraceback.Get())
1534 Вызывает PyErr_NormalizeException(&PyExceptionType.Get(), &PyExceptionValue.Get(), &PyExceptionTraceback.Get())
1536 Если (PyExceptionValue)
1538   Если (PyExceptionType)
1540     Объявляет — FPyObjectPtr PyExceptionTypeName = FPyObjectPtr::StealReference(PyObject_GetAttrString(PyExceptionType, "__name__"));
1541     Записывает в InnerException значение FString::Printf(TEXT("%s: %s"), PyExceptionTypeName ? *PyObjectToUEString(PyExceptionTypeName) : *PyObjectToUEString(PyExceptionType), *PyObjectToUEString(PyExceptionValue))
1543   Иначе
1545     Записывает в InnerException значение PyObjectToUEString(PyExceptionValue)
1550 Объявляет — FString FinalException = FString::Printf(TEXT("%s: %s"), InErrorContext, InErrorMsg);
1551 Если (!InnerException.IsEmpty())
1553   Объявляет — TArray<FString> InnerExceptionLines;
1554   Вызывает InnerException.ParseIntoArrayLines(InnerExceptionLines)
1556   Перебор — for (const FString& InnerExceptionLine : InnerExceptionLines)
1558     Обновляет FinalException операцией += с TEXT("\n  ")
1559     Обновляет FinalException операцией += с InnerExceptionLine
1563 Вызывает PyErr_SetString(InException, TCHAR_TO_UTF8(*FinalException))
```

<a id="sym-315829"></a>

## PyUtil::SetPythonWarning

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1566 · function

```
int PyUtil::SetPythonWarning(PyObject * InException,PyTypeObject * InErrorContext,const TCHAR * InErrorMsg)
```

AST · строки 1566–1569

```
1568 Возвращает SetPythonWarning(InException, *GetErrorContext(InErrorContext), InErrorMsg)
```

<a id="sym-315830"></a>

## PyUtil::SetPythonWarning

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1571 · function

```
int PyUtil::SetPythonWarning(PyObject * InException,PyObject * InErrorContext,const TCHAR * InErrorMsg)
```

AST · строки 1571–1574

```
1573 Возвращает SetPythonWarning(InException, *GetErrorContext(InErrorContext), InErrorMsg)
```

<a id="sym-315831"></a>

## PyUtil::SetPythonWarning

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1576 · function

```
int PyUtil::SetPythonWarning(PyObject * InException,const TCHAR * InErrorContext,const TCHAR * InErrorMsg)
```

AST · строки 1576–1580

```
1578 Объявляет — const FString FinalException = FString::Printf(TEXT("%s: %s"), InErrorContext, InErrorMsg);
1579 Возвращает PyErr_WarnEx(InException, TCHAR_TO_UTF8(*FinalException), 1)
```

<a id="sym-315832"></a>

## PyUtil::EnableDeveloperWarnings

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1582 · function

```
bool PyUtil::EnableDeveloperWarnings()
```

AST · строки 1582–1601

```
1584 Объявляет — FPyObjectPtr PyWarningsModule = FPyObjectPtr::StealReference(PyImport_ImportModule("warnings"));
1585 Если (PyWarningsModule)
1587   Объявляет — PyObject* PyWarningsDict = PyModule_GetDict(PyWarningsModule);
1589   Объявляет — PyObject* PySimpleFilterFunc = PyDict_GetItemString(PyWarningsDict, "simplefilter");
1590   Если (PySimpleFilterFunc)
1592     Объявляет — FPyObjectPtr PySimpleFilterResult = FPyObjectPtr::StealReference(PyObject_CallFunction(PySimpleFilterFunc, PyCStrCast("s"), "default"));
1593     Если (PySimpleFilterResult)
1595       Возвращает true
1600 Возвращает false
```

<a id="sym-315833"></a>

## PyUtil::FetchPythonError

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1603 · function

```
bool PyUtil::FetchPythonError(FString & OutError)
```

AST · строки 1603–1753

```
1605 Вызывает OutError.Reset()
1608 Объявляет — FPyObjectPtr PyExceptionType;
1609 Объявляет — FPyObjectPtr PyExceptionValue;
1610 Объявляет — FPyObjectPtr PyExceptionTraceback;
1611 Вызывает PyErr_Fetch(&PyExceptionType.Get(), &PyExceptionValue.Get(), &PyExceptionTraceback.Get())
1612 Вызывает PyErr_NormalizeException(&PyExceptionType.Get(), &PyExceptionValue.Get(), &PyExceptionTraceback.Get())
1614 Если (!PyExceptionType)
1617   Возвращает false
1620 Если (PyExceptionType == PyExc_SystemExit && PyExceptionValue)
1622   Объявляет — auto IsZeroExitCode = [](PyObject* PyCodeObj) { if (!PyCodeObj || PyCodeObj == Py_None) { // None implies a zero error code return true; } int32 ExitCode = 0; if (PyConversion::Nativize(PyCodeObj, ExitCode, PyConversion::ESetErrorState::No)) { return ExitCode == 0; } return false; };
1639   Объявляет — PySystemExitObject* PySysExit = (PySystemExitObject*)PyExceptionValue.Get();
1640   Если (IsZeroExitCode(PySysExit->code))
1644     Вызывает PyErr_Clear()
1645     Возвращает false
1649 Если (PyExceptionTraceback)
1651   Объявляет — FPyObjectPtr PyTracebackModule = FPyObjectPtr::StealReference(PyImport_ImportModule("traceback"));
1652   Если (PyTracebackModule)
1654     Объявляет — PyObject* PyTracebackDict = PyModule_GetDict(PyTracebackModule);
1655     Объявляет — PyObject* PyFormatExceptionFunc = PyDict_GetItemString(PyTracebackDict, "format_exception");
1656     Если (PyFormatExceptionFunc)
1658       Объявляет — FPyObjectPtr PyFormatExceptionResult = FPyObjectPtr::StealReference(PyObject_CallFunctionObjArgs(PyFormatExceptionFunc, PyExceptionType.Get(), PyExceptionValue.Get(), PyExceptionTraceback.Get(), nullptr));
1659       Если (PyFormatExceptionResult)
1661         Если (PyList_Check(PyFormatExceptionResult))
1663           Объявляет — const Py_ssize_t FormatExceptionResultSize = PyList_Size(PyFormatExceptionResult);
1664           Цикл — for (Py_ssize_t FormatExceptionResultIndex = 0; FormatExceptionResultIndex < FormatExceptionResultSize; ++FormatExceptionResultIndex)
1666             Объявляет — PyObject* PyFormatExceptionResultItem = PyList_GetItem(PyFormatExceptionResult, FormatExceptionResultIndex);
1667             Если (PyFormatExceptionResultItem)
1669               Если (FormatExceptionResultIndex > 0)
1671                 Обновляет OutError операцией += с '\n'
1673               Обновляет OutError операцией += с PyObjectToUEString(PyFormatExceptionResultItem)
1677         Иначе
1679           Обновляет OutError операцией += с PyObjectToUEString(PyFormatExceptionResult)
1686 Если (OutError.IsEmpty() && PyExceptionValue)
1688   Если (PyExceptionType && PyType_Check(PyExceptionType))
1690     Объявляет — FPyObjectPtr PyExceptionTypeName = FPyObjectPtr::StealReference(PyObject_GetAttrString(PyExceptionType, "__name__"));
1691     Записывает в OutError значение FString::Printf(TEXT("%s: %s"), PyExceptionTypeName ? *PyObjectToUEString(PyExceptionTypeName) : *PyObjectToUEString(PyExceptionType), *PyObjectToUEString(PyExceptionValue))
1694     Если (PyObject_IsInstance(PyExceptionValue, PyExc_SyntaxError))
1696       Объявляет — FPyObjectPtr PySyntaxErrorText = FPyObjectPtr::StealReference(PyObject_GetAttrString(PyExceptionValue, "text"));
1697       Объявляет — FPyObjectPtr PySyntaxErrorOffset = FPyObjectPtr::StealReference(PyObject_GetAttrString(PyExceptionValue, "offset"));
1698       Если (PySyntaxErrorText && PySyntaxErrorOffset)
1700         Обновляет OutError операцией += с TEXT("\n  ")
1701         Обновляет OutError операцией += с PyObjectToUEString(PySyntaxErrorText)
1703         Объявляет — int32 OffsetInt = 0;
1704         Вызывает PyConversion::Nativize(PySyntaxErrorOffset, OffsetInt, PyConversion::ESetErrorState::No)
1705         Если (OffsetInt > 0)
1707           Обновляет OutError операцией += с TEXT("\n  ")
1708           Цикл — for (int32 OffsetIndex = 1; OffsetIndex < OffsetInt; ++OffsetIndex)
1710             Обновляет OutError операцией += с TEXT(" ")
1712           Обновляет OutError операцией += с TEXT("^")
1717   Иначе
1719     Записывает в OutError значение PyObjectToUEString(PyExceptionValue)
1723 Если (OutError.IsEmpty())
1725   Записывает в OutError значение PyObjectToUEString(PyExceptionType)
1728 Если (OutError.IsEmpty())
1730   Записывает в OutError значение TEXT("<unknown exception>")
1733 Вызывает PyErr_Clear()
1737 Объявляет — PyObject* PyDefaultExceptHook = PySys_GetObject(PyCStrCast("__excepthook__"));
1738 Объявляет — PyObject* PyCurrentExceptHook = PySys_GetObject(PyCStrCast("excepthook"));
1739 Если (PyCurrentExceptHook && PyDefaultExceptHook && PyCurrentExceptHook != PyDefaultExceptHook)
1741   Объявляет — FPyObjectPtr PyExceptHookResult = FPyObjectPtr::StealReference( PyObject_CallFunctionObjArgs( PyCurrentExceptHook, PyExceptionType.Get(), PyExceptionValue ? PyExceptionValue.Get() : Py_None, PyExceptionTraceback ? PyExceptionTraceback.Get() : Py_None, nullptr));
1751 Вызывает check(!OutError.IsEmpty())
1752 Возвращает true
```

<a id="sym-315834"></a>

## PyUtil::FetchPythonError::__anon63c36adf0402

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1623 · function

```
PyUtil::FetchPythonError::__anon63c36adf0402(PyObject* PyCodeObj)
```

Лямбда AST · строки 1623–1637

```
1622 Захват лямбды — []
1624 Если (!PyCodeObj || PyCodeObj == Py_None)
1627   Возвращает true
1630 Объявляет — int32 ExitCode = 0;
1631 Если (PyConversion::Nativize(PyCodeObj, ExitCode, PyConversion::ESetErrorState::No))
1633   Возвращает ExitCode == 0
1636 Возвращает false
```

<a id="sym-315835"></a>

## PyUtil::LogPythonError

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1755 · function

```
bool PyUtil::LogPythonError(FString * OutError,const bool bInteractive)
```

AST · строки 1755–1782

```
1757 Объявляет — FString LocalErrorStr;
1758 Объявляет — FString& ErrorStr = OutError ? *OutError : LocalErrorStr;
1759 Объявляет — const bool bFetchedError = FetchPythonError(ErrorStr);
1761 Если (bFetchedError)
1765   Объявляет — TArray<FString> ErrorLines;
1766   Вызывает ErrorStr.ParseIntoArrayLines(ErrorLines)
1768   Перебор — for (const FString& ErrorLine : ErrorLines)
1770     Вызывает UE_LOGF(LogPython, Error, "%ls", *ErrorLine)
1775   Если (bInteractive)
1777     Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::AsCultureInvariant(ErrorStr), LOCTEXT("PythonErrorTitle", "Python Error"))
1781 Возвращает bFetchedError
```

<a id="sym-315836"></a>

## PyUtil::ReThrowPythonError

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1784 · function

```
bool PyUtil::ReThrowPythonError(FString * OutError)
```

AST · строки 1784–1796

```
1786 Объявляет — FString LocalErrorStr;
1787 Объявляет — FString& ErrorStr = OutError ? *OutError : LocalErrorStr;
1788 Объявляет — const bool bFetchedError = FetchPythonError(ErrorStr);
1790 Если (bFetchedError)
1792   Вызывает FFrame::KismetExecutionMessage(*ErrorStr, ELogVerbosity::Error)
1795 Возвращает bFetchedError
```

<a id="sym-315837"></a>

## PyUtil::CollectGarbage

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1798 · function

```
void PyUtil::CollectGarbage(int32 Generations)
```

AST · строки 1798–1820

```
1800 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PyUtil::CollectGarbage)
1801 Если (Generations == 2)
1804   Вызывает PyGC_Collect()
1806 Иначе
1809   Если (FPyObjectPtr PyGCModule = FPyObjectPtr::StealReference(PyImport_ImportModule("gc")))
1811     Объявляет — PyObject* PyGCDict = PyModule_GetDict(PyGCModule);
1813     Если (PyObject* PyCollectFunc = PyDict_GetItemString(PyGCDict, "collect"))
1815       Объявляет — FPyObjectPtr PyCollectResult = FPyObjectPtr::StealReference(PyObject_CallFunction(PyCollectFunc, PyCStrCast("i"), Generations));
```

<a id="sym-315838"></a>

## PyUtil::CanTickPython

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.cpp, строка 1822 · function

```
bool PyUtil::CanTickPython()
```

AST · строки 1822–1838

```
1826 Если (UE::Python::Private::GIsRunningUserScript)
1828   Возвращает false
1832 Если (UE::IsSavingPackage() || IsGarbageCollecting() || FUObjectThreadContext::Get().IsRoutingPostLoad)
1834   Возвращает false
1837 Возвращает true
```

<a id="sym-315839"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPython,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-315840"></a>

## PyUtil::TCHARToPyApiBuffer

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 64 · prototype

```
FPyApiBuffer PyUtil::TCHARToPyApiBuffer(const TCHAR * InStr)
```

[Разбор связанной реализации](symbols-0316.md#sym-315756)

Комментарий исходника

```
Convert a TCHAR to a persistent buffer that can be passed to a Python API that does hold the result (you have to keep the buffer around as long as Python needs it)
```

<a id="sym-315841"></a>

## PyUtil::PyObjectToUEString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 67 · prototype

```
FString PyUtil::PyObjectToUEString(PyObject * InPyObj)
```

[Разбор связанной реализации](symbols-0316.md#sym-315758)

Комментарий исходника

```
Given a Python object, convert it to a string and extract the string value into an FString
```

<a id="sym-315842"></a>

## PyUtil::PyStringToUEString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 70 · prototype

```
FString PyUtil::PyStringToUEString(PyObject * InPyStr)
```

[Разбор связанной реализации](symbols-0316.md#sym-315759)

Комментарий исходника

```
Given a Python string/unicode object, extract the string value into an FString
```

<a id="sym-315843"></a>

## PyUtil::PyObjectToUEStringRepr

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 73 · prototype

```
FString PyUtil::PyObjectToUEStringRepr(PyObject * InPyObj)
```

[Разбор связанной реализации](symbols-0316.md#sym-315760)

Комментарий исходника

```
Given a Python object, convert it to its string representation (repr) and extract the string value into an FString
```

<a id="sym-315844"></a>

## PyUtil::PyRichCmp

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 77 · function

```
PyObject * PyUtil::PyRichCmp(const T & InLHS,const U & InRHS,const int InOp)
```

AST · строки 77–87

```
79 Объявляет — const bool bResult = (InOp == Py_EQ && InLHS == InRHS) || (InOp == Py_NE && InLHS != InRHS) || (InOp == Py_LT && InLHS < InRHS) || (InOp == Py_GT && InLHS > InRHS) || (InOp == Py_LE && InLHS <= InRHS) || (InOp == Py_GE && InLHS > InRHS);
86 Возвращает PyBool_FromLong(bResult)
```

<a id="sym-315845"></a>

## PyUtil::FEvalStack::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 100 · prototype

```
FEvalStack & PyUtil::FEvalStack::Get()
```

[Разбор связанной реализации](symbols-0316.md#sym-315761)

<a id="sym-315846"></a>

## PyUtil::FEvalStack::PushContext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 102 · prototype

```
void PyUtil::FEvalStack::PushContext(FEvalContext && Context)
```

[Разбор связанной реализации](symbols-0316.md#sym-315762)

<a id="sym-315847"></a>

## PyUtil::FEvalStack::PopContext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 103 · prototype

```
void PyUtil::FEvalStack::PopContext()
```

[Разбор связанной реализации](symbols-0316.md#sym-315763)

<a id="sym-315848"></a>

## PyUtil::FEvalStack::GetCurrentContext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 104 · prototype

```
const FEvalContext * PyUtil::FEvalStack::GetCurrentContext() const
```

Реализация для этой записи пока не установлена.

<a id="sym-315849"></a>

## PyUtil::TPropOnScope::OwnedReference

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 117 · function

```
TPropOnScope PyUtil::TPropOnScope::OwnedReference(TPropType * InProp)
```

Возвращает результат TPropOnScope с аргументами InProp, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает TPropOnScope(InProp, true)
```

<a id="sym-315850"></a>

## PyUtil::TPropOnScope::ExternalReference

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 122 · function

```
TPropOnScope PyUtil::TPropOnScope::ExternalReference(TPropType * InProp)
```

Возвращает результат TPropOnScope с аргументами InProp, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает TPropOnScope(InProp, false)
```

<a id="sym-315851"></a>

## PyUtil::TPropOnScope::TPropOnScope

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 127 · prototype

```
PyUtil::TPropOnScope::TPropOnScope()
```

Явное объявление · строки 127–127

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315852"></a>

## PyUtil::TPropOnScope::~TPropOnScope

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 129 · function

```
PyUtil::TPropOnScope::~TPropOnScope()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает Reset()
```

<a id="sym-315853"></a>

## PyUtil::TPropOnScope::TPropOnScope

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 134 · prototype

```
PyUtil::TPropOnScope::TPropOnScope(const TPropOnScope &)
```

Явное объявление · строки 134–134

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-315854"></a>

## PyUtil::TPropOnScope::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 135 · prototype

```
TPropOnScope & PyUtil::TPropOnScope::operator =(const TPropOnScope &)
```

Явное объявление · строки 135–135

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-315855"></a>

## PyUtil::TPropOnScope::TPropOnScope

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 141 · function

```
PyUtil::TPropOnScope::TPropOnScope(TPropOnScope<TOtherPropType> && Other)
```

AST · строки 141–147

```
143 Записывает в bOwnsProp значение Other.OwnsProp()
144 Записывает в Prop значение Other.Release()
146 Вызывает Other.Reset()
```

<a id="sym-315856"></a>

## PyUtil::TPropOnScope::operator =

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 153 · function

```
TPropOnScope & PyUtil::TPropOnScope::operator =(TPropOnScope<TOtherPropType> && Other)
```

Границы Ctags · строки 153–165

```
155 Если (this != (void*)&Other)
157   Вызывает Reset()
159   Записывает в bOwnsProp значение Other.OwnsProp()
160   Записывает в Prop значение Other.Release()
162   Вызывает Other.Reset()
164 Возвращает *this
```

<a id="sym-315857"></a>

## PyUtil::TPropOnScope::operator bool

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 167 · function

```
PyUtil::TPropOnScope::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 167–170

```
169 Возвращает IsValid()
```

<a id="sym-315858"></a>

## PyUtil::TPropOnScope::IsValid

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 172 · function

```
bool PyUtil::TPropOnScope::IsValid() const
```

Результат определяет оператор != для левого операнда Prop и правого операнда nullptr.

AST · строки 172–175

```
174 Возвращает Prop != nullptr
```

<a id="sym-315859"></a>

## PyUtil::TPropOnScope::operator TPropType*

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 177 · function

```
PyUtil::TPropOnScope::operator TPropType*() const
```

Границы Ctags · строки 177–180

```
179 Возвращает Prop
```

<a id="sym-315860"></a>

## PyUtil::TPropOnScope::operator *

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 182 · function

```
TPropType & PyUtil::TPropOnScope::operator *() const
```

Границы Ctags · строки 182–186

```
184 Вызывает check(Prop)
185 Возвращает *Prop
```

<a id="sym-315861"></a>

## PyUtil::TPropOnScope::operator ->

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 188 · function

```
TPropType * PyUtil::TPropOnScope::operator ->() const
```

AST · строки 188–192

```
190 Вызывает check(Prop)
191 Возвращает Prop
```

<a id="sym-315862"></a>

## PyUtil::TPropOnScope::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 194 · function

```
TPropType * PyUtil::TPropOnScope::Get() const
```

AST · строки 194–197

```
196 Возвращает Prop
```

<a id="sym-315863"></a>

## PyUtil::TPropOnScope::OwnsProp

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 199 · function

```
bool PyUtil::TPropOnScope::OwnsProp() const
```

AST · строки 199–202

```
201 Возвращает bOwnsProp
```

<a id="sym-315864"></a>

## PyUtil::TPropOnScope::Release

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 204 · function

```
TPropType * PyUtil::TPropOnScope::Release()
```

AST · строки 204–210

```
206 Объявляет — TPropType* LocalProp = Prop;
207 Записывает в Prop значение nullptr
208 Записывает в bOwnsProp значение false
209 Возвращает LocalProp
```

<a id="sym-315865"></a>

## PyUtil::TPropOnScope::Reset

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 212 · function

```
void PyUtil::TPropOnScope::Reset()
```

AST · строки 212–220

```
214 Если (bOwnsProp)
216   Операция — delete Prop
218 Записывает в Prop значение nullptr
219 Записывает в bOwnsProp значение false
```

<a id="sym-315866"></a>

## PyUtil::TPropOnScope::AddReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 222 · function

```
void PyUtil::TPropOnScope::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 222–228

```
224 Если (Prop)
226   Вызывает ((std::remove_const_t<TPropType>*)Prop)->AddReferencedObjects(Collector)
```

<a id="sym-315867"></a>

## PyUtil::TPropOnScope::TPropOnScope

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 231 · function

```
PyUtil::TPropOnScope::TPropOnScope(TPropType * InProp,const bool InOwnsProp)
```

AST · строки 231–235

```
232 Инициализирует — : Prop(InProp) , bOwnsProp(InOwnsProp)
234 Пустое тело функции.
```

<a id="sym-315868"></a>

## PyUtil::FPropValueOnScope::FPropValueOnScope

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 254 · prototype

```
PyUtil::FPropValueOnScope::FPropValueOnScope(FConstPropOnScope && InProp)
```

[Разбор связанной реализации](symbols-0316.md#sym-315765)

<a id="sym-315869"></a>

## PyUtil::FPropValueOnScope::~FPropValueOnScope

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 255 · prototype

```
PyUtil::FPropValueOnScope::~FPropValueOnScope()
```

[Разбор связанной реализации](symbols-0316.md#sym-315766)

<a id="sym-315870"></a>

## PyUtil::FPropValueOnScope::SetValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 257 · prototype

```
bool PyUtil::FPropValueOnScope::SetValue(PyObject * InPyObj,const TCHAR * InErrorCtxt)
```

[Разбор связанной реализации](symbols-0316.md#sym-315767)

<a id="sym-315871"></a>

## PyUtil::FPropValueOnScope::IsValid

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 259 · prototype

```
bool PyUtil::FPropValueOnScope::IsValid() const
```

[Разбор связанной реализации](symbols-0316.md#sym-315768)

<a id="sym-315872"></a>

## PyUtil::FPropValueOnScope::GetProp

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 261 · prototype

```
const FProperty * PyUtil::FPropValueOnScope::GetProp() const
```

[Разбор связанной реализации](symbols-0316.md#sym-315769)

<a id="sym-315873"></a>

## PyUtil::FPropValueOnScope::GetValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 263 · prototype

```
void * PyUtil::FPropValueOnScope::GetValue(const int32 InArrayIndex=0) const
```

[Разбор связанной реализации](symbols-0316.md#sym-315770)

<a id="sym-315874"></a>

## PyUtil::FFixedArrayElementOnScope::FFixedArrayElementOnScope

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 274 · prototype

```
PyUtil::FFixedArrayElementOnScope::FFixedArrayElementOnScope(const FProperty * InProp)
```

[Разбор связанной реализации](symbols-0316.md#sym-315771)

<a id="sym-315875"></a>

## PyUtil::FArrayElementOnScope::FArrayElementOnScope

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 281 · prototype

```
PyUtil::FArrayElementOnScope::FArrayElementOnScope(const FArrayProperty * InProp)
```

[Разбор связанной реализации](symbols-0316.md#sym-315772)

<a id="sym-315876"></a>

## PyUtil::FSetElementOnScope::FSetElementOnScope

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 288 · prototype

```
PyUtil::FSetElementOnScope::FSetElementOnScope(const FSetProperty * InProp)
```

[Разбор связанной реализации](symbols-0316.md#sym-315773)

<a id="sym-315877"></a>

## PyUtil::FMapKeyOnScope::FMapKeyOnScope

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 295 · prototype

```
PyUtil::FMapKeyOnScope::FMapKeyOnScope(const FMapProperty * InProp)
```

[Разбор связанной реализации](symbols-0316.md#sym-315774)

<a id="sym-315878"></a>

## PyUtil::FMapValueOnScope::FMapValueOnScope

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 302 · prototype

```
PyUtil::FMapValueOnScope::FMapValueOnScope(const FMapProperty * InProp)
```

[Разбор связанной реализации](symbols-0316.md#sym-315775)

<a id="sym-315879"></a>

## PyUtil::FFunctionStackOnScope::FFunctionStackOnScope

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 309 · function

```
PyUtil::FFunctionStackOnScope::FFunctionStackOnScope(const UFunction * InFunc,void * InStackMemory)
```

AST · строки 309–317

```
310 Инициализирует — : Func(InFunc) , StackMemory(InStackMemory)
313 Цикл — for (TFieldIterator<FProperty> PropIt(Func); PropIt; ++PropIt)
315   Вызывает PropIt->InitializeValue_InContainer(StackMemory)
```

<a id="sym-315880"></a>

## PyUtil::FFunctionStackOnScope::~FFunctionStackOnScope

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 319 · function

```
PyUtil::FFunctionStackOnScope::~FFunctionStackOnScope()
```

AST · строки 319–325

```
321 Цикл — for (TFieldIterator<FProperty> PropIt(Func); PropIt; ++PropIt)
323   Вызывает PropIt->DestroyValue_InContainer(StackMemory)
```

<a id="sym-315881"></a>

## PyUtil::FFunctionStackOnScope::GetFunction

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 327 · function

```
const UFunction * PyUtil::FFunctionStackOnScope::GetFunction() const
```

AST · строки 327–330

```
329 Возвращает Func
```

<a id="sym-315882"></a>

## PyUtil::FFunctionStackOnScope::GetMemory

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 332 · function

```
void * PyUtil::FFunctionStackOnScope::GetMemory() const
```

AST · строки 332–335

```
334 Возвращает StackMemory
```

<a id="sym-315883"></a>

## PyUtil::FPropertyDef::FPropertyDef

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 347 · function

```
PyUtil::FPropertyDef::FPropertyDef()
```

AST · строки 347–353

```
348 Инициализирует — : PropertyClass(nullptr) , PropertySubType(nullptr) , KeyDef() , ValueDef()
352 Пустое тело функции.
```

<a id="sym-315884"></a>

## PyUtil::FPropertyDef::FPropertyDef

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 355 · function

```
PyUtil::FPropertyDef::FPropertyDef(FFieldClass * InPropertyClass,UObject * InPropertySubType=nullptr,TSharedPtr<FPropertyDef> InKeyDef=nullptr,TSharedPtr<FPropertyDef> InValueDef=nullptr)
```

AST · строки 355–361

```
356 Инициализирует — : PropertyClass(InPropertyClass) , PropertySubType(InPropertySubType) , KeyDef(InKeyDef) , ValueDef(InValueDef)
360 Пустое тело функции.
```

<a id="sym-315885"></a>

## PyUtil::FPropertyDef::FPropertyDef

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 363 · prototype

```
PyUtil::FPropertyDef::FPropertyDef(const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0316.md#sym-315776)

<a id="sym-315886"></a>

## PyUtil::FPropertyDef::operator ==

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 365 · function

```
bool PyUtil::FPropertyDef::operator ==(const FPropertyDef & Other) const
```

AST · строки 365–371

```
367 Возвращает PropertyClass == Other.PropertyClass && PropertySubType == Other.PropertySubType && (KeyDef.IsValid() == Other.KeyDef.IsValid() || *KeyDef == *Other.KeyDef) && (ValueDef.IsValid() == Other.ValueDef.IsValid() || *ValueDef == *Other.ValueDef)
```

<a id="sym-315887"></a>

## PyUtil::FPropertyDef::operator !=

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 373 · function

```
bool PyUtil::FPropertyDef::operator !=(const FPropertyDef & Other) const
```

AST · строки 373–376

```
375 Возвращает !(*this == Other)
```

<a id="sym-315888"></a>

## PyUtil::CalculatePropertyDef

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 392 · prototype

```
bool PyUtil::CalculatePropertyDef(PyTypeObject * InPyType,FPropertyDef & OutPropertyDef)
```

[Разбор связанной реализации](symbols-0316.md#sym-315777)

Комментарий исходника

```
Given a Python type, work out what kind of property we would need to create to hold this data
```

<a id="sym-315889"></a>

## PyUtil::CalculatePropertyDef

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 395 · prototype

```
bool PyUtil::CalculatePropertyDef(PyObject * InPyObj,FPropertyDef & OutPropertyDef)
```

[Разбор связанной реализации](symbols-0316.md#sym-315778)

Комментарий исходника

```
Given a Python instance, work out what kind of property we would need to create to hold this data
```

<a id="sym-315890"></a>

## PyUtil::IsOptionalPropertyDef

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 398 · prototype

```
bool PyUtil::IsOptionalPropertyDef(PyObject * InPyObj,PyObject ** OutPyValueObj=nullptr)
```

[Разбор связанной реализации](symbols-0316.md#sym-315779)

Комментарий исходника

```
Given a Python instance, work out whether this will produce an Optional property def, and if so (and requested), get the value that the Optional type will hold
```

<a id="sym-315891"></a>

## PyUtil::CreateProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 401 · prototype

```
FProperty * PyUtil::CreateProperty(const FPropertyDef & InPropertyDef,const int32 InArrayDim=1,FFieldVariant InOuter=nullptr,const FName InName=DefaultPythonPropertyName)
```

[Разбор связанной реализации](symbols-0316.md#sym-315780)

Комментарий исходника

```
Given a property definition, create a property instance
```

<a id="sym-315892"></a>

## PyUtil::CreateProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 404 · prototype

```
FProperty * PyUtil::CreateProperty(PyTypeObject * InPyType,const int32 InArrayDim=1,FFieldVariant InOuter=nullptr,const FName InName=DefaultPythonPropertyName)
```

[Разбор связанной реализации](symbols-0316.md#sym-315781)

Комментарий исходника

```
Given a Python type, create a compatible property instance
```

<a id="sym-315893"></a>

## PyUtil::CreateProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 407 · prototype

```
FProperty * PyUtil::CreateProperty(PyObject * InPyObj,const int32 InArrayDim=1,FFieldVariant InOuter=nullptr,const FName InName=DefaultPythonPropertyName)
```

[Разбор связанной реализации](symbols-0316.md#sym-315782)

Комментарий исходника

```
Given a Python instance, create a compatible property instance
```

<a id="sym-315894"></a>

## PyUtil::IsInputParameter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 410 · prototype

```
bool PyUtil::IsInputParameter(const FProperty * InParam)
```

[Разбор связанной реализации](symbols-0316.md#sym-315783)

Комментарий исходника

```
Check to see if the given property is an input parameter for a function
```

<a id="sym-315895"></a>

## PyUtil::IsOutputParameter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 413 · prototype

```
bool PyUtil::IsOutputParameter(const FProperty * InParam)
```

[Разбор связанной реализации](symbols-0316.md#sym-315784)

Комментарий исходника

```
Check to see if the given property is an output parameter for a function
```

<a id="sym-315896"></a>

## PyUtil::ImportDefaultValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 416 · prototype

```
void PyUtil::ImportDefaultValue(const FProperty * InProp,void * InPropValue,const FString & InDefaultValue)
```

[Разбор связанной реализации](symbols-0316.md#sym-315785)

Комментарий исходника

```
Import a UHT default value on the given property
```

<a id="sym-315897"></a>

## PyUtil::InvokeFunctionCall

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 419 · prototype

```
bool PyUtil::InvokeFunctionCall(UObject * InObj,const UFunction * InFunc,void * InBaseParamsAddr,const TCHAR * InErrorCtxt)
```

[Разбор связанной реализации](symbols-0316.md#sym-315786)

Комментарий исходника

```
Invoke a function call. Returns false if a Python exception was raised
```

<a id="sym-315898"></a>

## PyUtil::InspectFunctionArgs

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 422 · prototype

```
bool PyUtil::InspectFunctionArgs(PyObject * InFunc,TArray<FString> & OutArgNames,TArray<FPyObjectPtr> * OutArgDefaults=nullptr)
```

[Разбор связанной реализации](symbols-0316.md#sym-315788)

Комментарий исходника

```
Given a Python function, get the names of the arguments along with their default values
```

<a id="sym-315899"></a>

## PyUtil::ValidateContainerTypeParam

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 425 · prototype

```
int PyUtil::ValidateContainerTypeParam(PyObject * InPyObj,FPropertyDef & OutPropDef,const char * InPythonArgName,const TCHAR * InErrorCtxt)
```

[Разбор связанной реализации](symbols-0316.md#sym-315789)

Комментарий исходника

```
Validate that the given Python object is valid for a 'type' parameter used by containers
```

<a id="sym-315900"></a>

## PyUtil::ValidateContainerLenParam

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 428 · prototype

```
int PyUtil::ValidateContainerLenParam(PyObject * InPyObj,int32 & OutLen,const char * InPythonArgName,const TCHAR * InErrorCtxt)
```

[Разбор связанной реализации](symbols-0316.md#sym-315790)

Комментарий исходника

```
Validate that the given Python object is valid for the 'len' parameter used by containers
```

<a id="sym-315901"></a>

## PyUtil::ValidateContainerIndexParam

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 431 · prototype

```
int PyUtil::ValidateContainerIndexParam(const Py_ssize_t InIndex,const Py_ssize_t InLen,const FProperty * InProp,const TCHAR * InErrorCtxt)
```

[Разбор связанной реализации](symbols-0316.md#sym-315791)

Комментарий исходника

```
Validate that the given index is valid for the container length
```

<a id="sym-315902"></a>

## PyUtil::ResolveContainerIndexParam

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 434 · prototype

```
Py_ssize_t PyUtil::ResolveContainerIndexParam(const Py_ssize_t InIndex,const Py_ssize_t InLen)
```

[Разбор связанной реализации](symbols-0316.md#sym-315792)

Комментарий исходника

```
Resolve a container index (taking into account negative indices)
```

<a id="sym-315903"></a>

## PyUtil::NewObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 444 · prototype

```
UObject * PyUtil::NewObject(UClass * InObjClass,UObject * InOuter,const FName InName,UClass * InBaseClass,const TCHAR * InErrorCtxt)
```

[Разбор связанной реализации](symbols-0316.md#sym-315793)

Комментарий исходника

```
A NewObject wrapper for Python which catches some internal check conditions and raises them as Python exceptions instead.

@param InObjClass The class type to create an instance of.
@param InOuter The outer object that should host the new instance.
@param InName The name that should be given to the new instance (will generate a unique name if None).
@param InBaseClass The base class type required for InObjClass (ignored if null).
```

<a id="sym-315904"></a>

## PyUtil::GetOwnerObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 451 · prototype

```
UObject * PyUtil::GetOwnerObject(PyObject * InPyObj)
```

[Разбор связанной реализации](symbols-0316.md#sym-315794)

Комментарий исходника

```
Given a Python object, try and get the owner Unreal object for the instance.
For wrapped objects this is the wrapped instance, for wrapped structs it will attempt to walk through the owner chain to find a wrapped object.
@return The owner Unreal object, or null.
```

<a id="sym-315905"></a>

## PyUtil::GetPropertyValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 454 · prototype

```
PyObject * PyUtil::GetPropertyValue(const UStruct * InStruct,const void * InStructData,const FProperty * InProp,const char * InAttributeName,PyObject * InOwnerPyObject,const TCHAR * InErrorCtxt)
```

[Разбор связанной реализации](symbols-0316.md#sym-315795)

Комментарий исходника

```
Get the current value of the given property from the given struct
```

<a id="sym-315906"></a>

## PyUtil::SetPropertyValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 457 · prototype

```
int PyUtil::SetPropertyValue(const UStruct * InStruct,void * InStructData,PyObject * InValue,const FProperty * InProp,const char * InAttributeName,const FPropertyAccessChangeNotify * InChangeNotify,const uint64 InReadOnlyFlags,const bool InOwnerIsTemplate,const TCHAR * InErrorCtxt,const TConstArrayView<void * > & InArchetypeInstStructData)
```

[Разбор связанной реализации](symbols-0316.md#sym-315796)

Комментарий исходника

```
Set the current value of the given property from the given struct
```

<a id="sym-315907"></a>

## PyUtil::HasLength

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 463 · prototype

```
bool PyUtil::HasLength(PyObject * InObj)
```

[Разбор связанной реализации](symbols-0316.md#sym-315797)

Комментарий исходника

```
Check to see if the given object implements a length function.
@return true if it does, false otherwise.
```

<a id="sym-315908"></a>

## PyUtil::HasLength

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 469 · prototype

```
bool PyUtil::HasLength(PyTypeObject * InType)
```

[Разбор связанной реализации](symbols-0316.md#sym-315798)

Комментарий исходника

```
Check to see if the given type implements a length function.
@return true if it does, false otherwise.
```

<a id="sym-315909"></a>

## PyUtil::IsMappingType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 475 · prototype

```
bool PyUtil::IsMappingType(PyObject * InObj)
```

[Разбор связанной реализации](symbols-0316.md#sym-315799)

Комментарий исходника

```
Check to see if the given object looks like a mapping type (implements a "keys" function).
@return true if it does, false otherwise.
```

<a id="sym-315910"></a>

## PyUtil::IsMappingType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 481 · prototype

```
bool PyUtil::IsMappingType(PyTypeObject * InType)
```

[Разбор связанной реализации](symbols-0316.md#sym-315800)

Комментарий исходника

```
Check to see if the given type looks like a mapping type (implements a "keys" function).
@return true if it does, false otherwise.
```

<a id="sym-315911"></a>

## PyUtil::FOnDiskModules::FOnDiskModules

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 490 · prototype

```
PyUtil::FOnDiskModules::FOnDiskModules()
```

Явное объявление · строки 490–490

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-315912"></a>

## PyUtil::FOnDiskModules::FOnDiskModules

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 492 · function

```
PyUtil::FOnDiskModules::FOnDiskModules(FString InModuleNameWildcard)
```

AST · строки 492–495

```
493 Инициализирует — : ModuleNameWildcard(MoveTemp(InModuleNameWildcard))
494 Пустое тело функции.
```

<a id="sym-315913"></a>

## PyUtil::FOnDiskModules::AddModules

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 501 · prototype

```
void PyUtil::FOnDiskModules::AddModules(const TCHAR * InPath)
```

[Разбор связанной реализации](symbols-0316.md#sym-315801)

Комментарий исходника

```
Add any module files found under the given path.
@note Function is non-recursive, and will find both "{Module}.py" and "{Module}/__init__.py" module layouts.
```

<a id="sym-315914"></a>

## PyUtil::FOnDiskModules::RemoveModules

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 506 · prototype

```
void PyUtil::FOnDiskModules::RemoveModules(const TCHAR * InPath)
```

[Разбор связанной реализации](symbols-0316.md#sym-315803)

Комментарий исходника

```
Remove any module files found under the given path.
```

<a id="sym-315915"></a>

## PyUtil::FOnDiskModules::HasModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 512 · prototype

```
bool PyUtil::FOnDiskModules::HasModule(const TCHAR * InModuleName,FString * OutResolvedFile=nullptr) const
```

[Разбор связанной реализации](symbols-0316.md#sym-315804)

Комментарий исходника

```
Check to see whether the given module is known to the cache, optionally returning the actual module file location if it is.
@note Will look for both "{Module}.py" and "{Module}/__init__.py" module layouts.
```

<a id="sym-315916"></a>

## PyUtil::GetOnDiskUnrealModulesCache

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 523 · prototype

```
FOnDiskModules & PyUtil::GetOnDiskUnrealModulesCache()
```

[Разбор связанной реализации](symbols-0316.md#sym-315805)

Комментарий исходника

```
Get the cache of on-disk Unreal Python modules ("unreal_*" wildcard).
```

<a id="sym-315917"></a>

## PyUtil::IsModuleAvailableForImport

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 529 · prototype

```
bool PyUtil::IsModuleAvailableForImport(const TCHAR * InModuleName,const FOnDiskModules * InOnDiskModules=nullptr,FString * OutResolvedFile=nullptr)
```

[Разбор связанной реализации](symbols-0316.md#sym-315806)

Комментарий исходника

```
Test to see whether the given module is available for import (is in the sys.modules table (which includes built-in modules), or is in any known sys.path path).
@note This function can't handle dot separated names.
```

<a id="sym-315918"></a>

## PyUtil::IsModuleImported

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 535 · prototype

```
bool PyUtil::IsModuleImported(const TCHAR * InModuleName,PyObject ** OutPyModule=nullptr)
```

[Разбор связанной реализации](symbols-0316.md#sym-315807)

Комментарий исходника

```
Test to see whether the given module is available for import (is in the sys.modules table).
@note This function can't handle dot separated names.
```

<a id="sym-315919"></a>

## PyUtil::GetInterpreterExecutablePath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 540 · prototype

```
FString PyUtil::GetInterpreterExecutablePath(bool * OutIsEnginePython=nullptr)
```

[Разбор связанной реализации](symbols-0316.md#sym-315808)

Комментарий исходника

```
Get the path to the Python interpreter executable of the Python SDK this plugin was compiled against.
```

<a id="sym-315920"></a>

## PyUtil::GetArchString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 545 · prototype

```
FString PyUtil::GetArchString()
```

[Разбор связанной реализации](symbols-0316.md#sym-315809)

Комментарий исходника

```
Get the arch-specific path component for potential lib site-packages differences (currently X64/Arm)
```

<a id="sym-315921"></a>

## PyUtil::GetSitePackageSubdirs

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 550 · prototype

```
const TArray<FString> & PyUtil::GetSitePackageSubdirs()
```

[Разбор связанной реализации](symbols-0316.md#sym-315810)

Комментарий исходника

```
Get static list of site-package subdirs to check
```

<a id="sym-315922"></a>

## PyUtil::AddSitePackagesPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 555 · prototype

```
void PyUtil::AddSitePackagesPath(const FString & InPath)
```

[Разбор связанной реализации](symbols-0316.md#sym-315811)

Комментарий исходника

```
Register the given path as a known site-packages path (@see site.addsitedir in Python).
```

<a id="sym-315923"></a>

## PyUtil::AddSystemPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 560 · prototype

```
void PyUtil::AddSystemPath(const FString & InPath)
```

[Разбор связанной реализации](symbols-0316.md#sym-315812)

Комментарий исходника

```
Ensure that the given path is on the sys.path list.
```

<a id="sym-315924"></a>

## PyUtil::RemoveSystemPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 565 · prototype

```
void PyUtil::RemoveSystemPath(const FString & InPath)
```

[Разбор связанной реализации](symbols-0316.md#sym-315813)

Комментарий исходника

```
Remove the given path from the sys.path list.
```

<a id="sym-315925"></a>

## PyUtil::GetSystemPaths

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 570 · prototype

```
TArray<FString> PyUtil::GetSystemPaths()
```

[Разбор связанной реализации](symbols-0316.md#sym-315814)

Комментарий исходника

```
Get the current sys.path list.
```

<a id="sym-315926"></a>

## PyUtil::GetDocString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 575 · prototype

```
FString PyUtil::GetDocString(PyObject * InPyObj)
```

[Разбор связанной реализации](symbols-0316.md#sym-315815)

Комментарий исходника

```
Get the doc string of the given object (if any).
```

<a id="sym-315927"></a>

## PyUtil::GetFriendlyStructValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 580 · prototype

```
FString PyUtil::GetFriendlyStructValue(const UScriptStruct * InStruct,const void * InStructValue,const uint32 InPortFlags)
```

[Разбор связанной реализации](symbols-0316.md#sym-315816)

Комментарий исходника

```
Get the friendly value of the given struct that can be used when stringifying struct values for Python.
```

<a id="sym-315928"></a>

## PyUtil::GetFriendlyPropertyValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 585 · prototype

```
FString PyUtil::GetFriendlyPropertyValue(const FProperty * InProp,const void * InPropValue,const uint32 InPropPortFlags)
```

[Разбор связанной реализации](symbols-0316.md#sym-315817)

Комментарий исходника

```
Get the friendly value of the given property that can be used when stringifying property values for Python.
```

<a id="sym-315929"></a>

## PyUtil::GetFriendlyTypename

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 590 · prototype

```
FString PyUtil::GetFriendlyTypename(PyTypeObject * InPyType)
```

[Разбор связанной реализации](symbols-0316.md#sym-315818)

Комментарий исходника

```
Get the friendly typename of the given object that can be used in error reporting.
```

<a id="sym-315930"></a>

## PyUtil::GetFriendlyTypename

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 596 · prototype

```
FString PyUtil::GetFriendlyTypename(PyObject * InPyObj)
```

[Разбор связанной реализации](symbols-0316.md#sym-315819)

Комментарий исходника

```
Get the friendly typename of the given object that can be used in error reporting.
@note Passing a PyTypeObject returns the name of that object, rather than 'type'.
```

<a id="sym-315931"></a>

## PyUtil::GetFriendlyTypename

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 599 · function

```
FString PyUtil::GetFriendlyTypename(T * InPyObj)
```

AST · строки 599–602

```
601 Возвращает GetFriendlyTypename((PyObject*)InPyObj)
```

<a id="sym-315932"></a>

## PyUtil::GetCleanTypename

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 607 · prototype

```
FString PyUtil::GetCleanTypename(PyTypeObject * InPyType)
```

[Разбор связанной реализации](symbols-0316.md#sym-315820)

Комментарий исходника

```
Get the clean type name for the given Python type (strip any module information).
```

<a id="sym-315933"></a>

## PyUtil::GetCleanTypename

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 613 · prototype

```
FString PyUtil::GetCleanTypename(PyObject * InPyObj)
```

[Разбор связанной реализации](symbols-0316.md#sym-315821)

Комментарий исходника

```
Get the clean type name for the given Python object (strip any module information).
@note Passing a PyTypeObject returns the name of that object, rather than 'type'.
```

<a id="sym-315934"></a>

## PyUtil::GetCleanTypename

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 616 · function

```
FString PyUtil::GetCleanTypename(T * InPyObj)
```

AST · строки 616–619

```
618 Возвращает GetCleanTypename((PyObject*)InPyObj)
```

<a id="sym-315935"></a>

## PyUtil::GetGeneratedTypeOuterAndName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 626 · prototype

```
void PyUtil::GetGeneratedTypeOuterAndName(PyTypeObject * InPyType,UObject * & OutOuter,FString & OutName)
```

[Разбор связанной реализации](symbols-0316.md#sym-315822)

Комментарий исходника

```
Get the generated type outer and name to use for the given Python type.
@note This should only be called when immediately processing the generation request 
      from Python, as it relies on getting information from the Python exec stack.
```

<a id="sym-315936"></a>

## PyUtil::GetGeneratedTypeDisplayName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 631 · prototype

```
FString PyUtil::GetGeneratedTypeDisplayName(PyTypeObject * InPyType)
```

[Разбор связанной реализации](symbols-0316.md#sym-315823)

Комментарий исходника

```
Get the generated display name to use for the given Python type.
```

<a id="sym-315937"></a>

## PyUtil::GetErrorContext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 636 · prototype

```
FString PyUtil::GetErrorContext(PyTypeObject * InPyType)
```

[Разбор связанной реализации](symbols-0316.md#sym-315824)

Комментарий исходника

```
Get the error context string of the given object.
```

<a id="sym-315938"></a>

## PyUtil::GetErrorContext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 637 · prototype

```
FString PyUtil::GetErrorContext(PyObject * InPyObj)
```

[Разбор связанной реализации](symbols-0316.md#sym-315825)

<a id="sym-315939"></a>

## PyUtil::GetErrorContext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 640 · function

```
FString PyUtil::GetErrorContext(T * InPyObj)
```

AST · строки 640–643

```
642 Возвращает GetErrorContext((PyObject*)InPyObj)
```

<a id="sym-315940"></a>

## PyUtil::SetPythonError

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 646 · prototype

```
void PyUtil::SetPythonError(PyObject * InException,PyTypeObject * InErrorContext,const TCHAR * InErrorMsg)
```

[Разбор связанной реализации](symbols-0316.md#sym-315826)

Комментарий исходника

```
Set the pending Python error, nesting any other pending error within this one
```

<a id="sym-315941"></a>

## PyUtil::SetPythonError

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 647 · prototype

```
void PyUtil::SetPythonError(PyObject * InException,PyObject * InErrorContext,const TCHAR * InErrorMsg)
```

[Разбор связанной реализации](symbols-0316.md#sym-315827)

<a id="sym-315942"></a>

## PyUtil::SetPythonError

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 648 · prototype

```
void PyUtil::SetPythonError(PyObject * InException,const TCHAR * InErrorContext,const TCHAR * InErrorMsg)
```

[Разбор связанной реализации](symbols-0316.md#sym-315828)

<a id="sym-315943"></a>

## PyUtil::SetPythonError

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 651 · function

```
void PyUtil::SetPythonError(PyObject * InException,T * InErrorContext,const TCHAR * InErrorMsg)
```

AST · строки 651–654

```
653 Возвращает SetPythonError(InException, (PyObject*)InErrorContext, InErrorMsg)
```

<a id="sym-315944"></a>

## PyUtil::SetPythonWarning

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 657 · prototype

```
int PyUtil::SetPythonWarning(PyObject * InException,PyTypeObject * InErrorContext,const TCHAR * InErrorMsg)
```

[Разбор связанной реализации](symbols-0316.md#sym-315829)

Комментарий исходника

```
Set a Python warning (see PyErr_WarnEx for the return value meaning)
```

<a id="sym-315945"></a>

## PyUtil::SetPythonWarning

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 658 · prototype

```
int PyUtil::SetPythonWarning(PyObject * InException,PyObject * InErrorContext,const TCHAR * InErrorMsg)
```

[Разбор связанной реализации](symbols-0316.md#sym-315830)

<a id="sym-315946"></a>

## PyUtil::SetPythonWarning

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 659 · prototype

```
int PyUtil::SetPythonWarning(PyObject * InException,const TCHAR * InErrorContext,const TCHAR * InErrorMsg)
```

[Разбор связанной реализации](symbols-0316.md#sym-315831)

<a id="sym-315947"></a>

## PyUtil::SetPythonWarning

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 662 · function

```
int PyUtil::SetPythonWarning(PyObject * InException,T * InErrorContext,const TCHAR * InErrorMsg)
```

AST · строки 662–665

```
664 Возвращает SetPythonWarning(InException, (PyObject*)InErrorContext, InErrorMsg)
```

<a id="sym-315948"></a>

## PyUtil::EnableDeveloperWarnings

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 668 · prototype

```
bool PyUtil::EnableDeveloperWarnings()
```

[Разбор связанной реализации](symbols-0316.md#sym-315832)

Комментарий исходника

```
Enable developer warnings (eg, deprecation warnings)
```

<a id="sym-315949"></a>

## PyUtil::LogPythonError

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 674 · prototype

```
bool PyUtil::LogPythonError(FString * OutError=nullptr,const bool bInteractive=false)
```

[Разбор связанной реализации](symbols-0316.md#sym-315835)

Комментарий исходника

```
Log and clear any pending Python error, optionally retrieving the error text that was logged.
@return True if Python was in an error state, false otherwise.
```

<a id="sym-315950"></a>

## PyUtil::ReThrowPythonError

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 680 · prototype

```
bool PyUtil::ReThrowPythonError(FString * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0316.md#sym-315836)

Комментарий исходника

```
Re-throw and clear any pending Python error via FFrame::KismetExecutionMessage, optionally retrieving the error text that was thrown.
@return True if Python was in an error state, false otherwise.
```

<a id="sym-315951"></a>

## PyUtil::CollectGarbage

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 686 · prototype

```
void PyUtil::CollectGarbage(int32 Generations=2)
```

[Разбор связанной реализации](symbols-0316.md#sym-315837)

Комментарий исходника

```
Run the Python garbage collector to clean-up objects that have internal reference cycles that can be broken.
@see https://github.com/python/cpython/blob/main/InternalDocs/garbage_collector.md#optimization-generations
```

<a id="sym-315952"></a>

## PyUtil::CanTickPython

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyUtil.h, строка 689 · prototype

```
bool PyUtil::CanTickPython()
```

[Разбор связанной реализации](symbols-0316.md#sym-315838)

Комментарий исходника

```
Return true if it's currently considered safe to invoke Python from tick handlers
```

<a id="sym-315953"></a>

## FPyWrapperArrayIterator::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 29 · function

```
FPyWrapperArrayIterator * FPyWrapperArrayIterator::New(PyTypeObject * InType)
```

AST · строки 29–38

```
31 Объявляет — FPyWrapperArrayIterator* Self = (FPyWrapperArrayIterator*)InType->tp_alloc(InType, 0);
32 Если (Self)
34   Записывает в Self->IterInstance значение nullptr
35   Записывает в Self->IterIndex значение 0
37 Возвращает Self
```

<a id="sym-315954"></a>

## FPyWrapperArrayIterator::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 41 · function

```
void FPyWrapperArrayIterator::Free(FPyWrapperArrayIterator * InSelf)
```

AST · строки 41–45

```
43 Вызывает Deinit(InSelf)
44 Вызывает Py_TYPE(InSelf)->tp_free((PyObject*)InSelf)
```

<a id="sym-315955"></a>

## FPyWrapperArrayIterator::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 48 · function

```
int FPyWrapperArrayIterator::Init(FPyWrapperArrayIterator * InSelf,FPyWrapperArray * InInstance)
```

AST · строки 48–57

```
50 Вызывает Deinit(InSelf)
52 Вызывает Py_INCREF(InInstance)
53 Записывает в InSelf->IterInstance значение InInstance
54 Записывает в InSelf->IterIndex значение 0
56 Возвращает 0
```

<a id="sym-315956"></a>

## FPyWrapperArrayIterator::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 60 · function

```
void FPyWrapperArrayIterator::Deinit(FPyWrapperArrayIterator * InSelf)
```

AST · строки 60–65

```
62 Вызывает Py_XDECREF(InSelf->IterInstance)
63 Записывает в InSelf->IterInstance значение nullptr
64 Записывает в InSelf->IterIndex значение 0
```

<a id="sym-315957"></a>

## FPyWrapperArrayIterator::ValidateInternalState

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 68 · function

```
bool FPyWrapperArrayIterator::ValidateInternalState(FPyWrapperArrayIterator * InSelf)
```

AST · строки 68–77

```
70 Если (!InSelf->IterInstance)
72   Вызывает PyUtil::SetPythonError(PyExc_Exception, Py_TYPE(InSelf), TEXT("Internal Error - IterInstance is null!"))
73   Возвращает false
76 Возвращает true
```

<a id="sym-315958"></a>

## FPyWrapperArrayIterator::GetIter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 80 · function

```
FPyWrapperArrayIterator * FPyWrapperArrayIterator::GetIter(FPyWrapperArrayIterator * InSelf)
```

AST · строки 80–84

```
82 Вызывает Py_INCREF(InSelf)
83 Возвращает InSelf
```

<a id="sym-315959"></a>

## FPyWrapperArrayIterator::IterNext

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 87 · function

```
PyObject * FPyWrapperArrayIterator::IterNext(FPyWrapperArrayIterator * InSelf)
```

AST · строки 87–101

```
89 Если (!ValidateInternalState(InSelf))
91   Возвращает nullptr
94 Если (InSelf->IterIndex < FPyWrapperArray::Len(InSelf->IterInstance))
96   Возвращает FPyWrapperArray::GetItem(InSelf->IterInstance, InSelf->IterIndex++)
99 Вызывает PyErr_SetObject(PyExc_StopIteration, Py_None)
100 Возвращает nullptr
```

<a id="sym-315960"></a>

## InitializePyWrapperArray

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 104 · function

```
void InitializePyWrapperArray(PyGenUtil::FNativePythonModule & ModuleInfo)
```

AST · строки 104–114

```
106 Если (PyType_Ready(&PyWrapperArrayType) == 0)
108   Объявляет — static FPyWrapperArrayMetaData MetaData;
109   Вызывает FPyWrapperArrayMetaData::SetMetaData(&PyWrapperArrayType, &MetaData)
110   Вызывает ModuleInfo.AddType(&PyWrapperArrayType)
113 Вызывает PyType_Ready(&PyWrapperArrayIteratorType)
```

<a id="sym-315961"></a>

## FPyWrapperArray::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 116 · function

```
FPyWrapperArray * FPyWrapperArray::New(PyTypeObject * InType)
```

AST · строки 116–126

```
118 Объявляет — FPyWrapperArray* Self = (FPyWrapperArray*)FPyWrapperBase::New(InType);
119 Если (Self)
121   Операция — new(&Self->OwnerContext) FPyWrapperOwnerContext()
122   Операция — new(&Self->ArrayProp) PyUtil::FConstArrayPropOnScope()
123   Записывает в Self->ArrayInstance значение nullptr
125 Возвращает Self
```

<a id="sym-315962"></a>

## FPyWrapperArray::Free

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 128 · function

```
void FPyWrapperArray::Free(FPyWrapperArray * InSelf)
```

AST · строки 128–135

```
130 Вызывает Deinit(InSelf)
132 Вызывает InSelf->OwnerContext.~FPyWrapperOwnerContext()
133 Вызывает InSelf->ArrayProp.~TPropOnScope()
134 Вызывает FPyWrapperBase::Free(InSelf)
```

<a id="sym-315963"></a>

## FPyWrapperArray::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 137 · function

```
int FPyWrapperArray::Init(FPyWrapperArray * InSelf,const PyUtil::FPropertyDef & InElementDef)
```

AST · строки 137–171

```
139 Вызывает Deinit(InSelf)
141 Объявляет — const int BaseInit = FPyWrapperBase::Init(InSelf);
142 Если (BaseInit != 0)
144   Возвращает BaseInit
147 Объявляет — PyUtil::FPropOnScope ArrayElementProp = PyUtil::FPropOnScope::OwnedReference(PyUtil::CreateProperty(InElementDef, 1));
148 Если (!ArrayElementProp)
150   Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("Array element property was null during init"))
151   Возвращает -1
154 Объявляет — PyUtil::FArrayPropOnScope ArrayProp = PyUtil::FArrayPropOnScope::OwnedReference(new FArrayProperty(FFieldVariant(), PyUtil::DefaultPythonPropertyName));
155 Записывает в ArrayProp->Inner значение ArrayElementProp.Release()
159 Объявляет — FArchive Ar;
160 Вызывает ArrayProp->LinkWithoutChangingOffset(Ar)
163 Объявляет — void* ArrayValue = FMemory::Malloc(ArrayProp->GetSize(), ArrayProp->GetMinAlignment());
164 Вызывает ArrayProp->InitializeValue(ArrayValue)
166 Записывает в InSelf->ArrayProp значение MoveTemp(ArrayProp)
167 Записывает в InSelf->ArrayInstance значение ArrayValue
169 Вызывает FPyWrapperArrayFactory::Get().MapInstance(InSelf->ArrayInstance, InSelf)
170 Возвращает 0
```

<a id="sym-315964"></a>

## FPyWrapperArray::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 173 · function

```
int FPyWrapperArray::Init(FPyWrapperArray * InSelf,const FPyWrapperOwnerContext & InOwnerContext,const FArrayProperty * InProp,void * InValue,const EPyConversionMethod InConversionMethod)
```

AST · строки 173–246

```
175 Вызывает InOwnerContext.AssertValidConversionMethod(InConversionMethod)
177 Вызывает Deinit(InSelf)
179 Объявляет — const int BaseInit = FPyWrapperBase::Init(InSelf);
180 Если (BaseInit != 0)
182   Возвращает BaseInit
185 Вызывает check(InProp && InValue)
187 Объявляет — PyUtil::FConstArrayPropOnScope PropToUse;
188 Объявляет — void* ArrayInstanceToUse = nullptr;
189 Выбор ветви — switch (InConversionMethod)
191   Ветка EPyConversionMethod::Copy
192   Ветка EPyConversionMethod::Steal
194     Объявляет — PyUtil::FPropOnScope ArrayElementProp = PyUtil::FPropOnScope::OwnedReference(PyUtil::CreateProperty(InProp->Inner));
195     Если (!ArrayElementProp)
197       Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to create element property from '%s' (%s)"), *InProp->Inner->GetName(), *InProp->Inner->GetClass()->GetName()))
198       Возвращает -1
201     Объявляет — PyUtil::FArrayPropOnScope ArrayProp = PyUtil::FArrayPropOnScope::OwnedReference(new FArrayProperty(FFieldVariant(), PyUtil::DefaultPythonPropertyName));
202     Записывает в ArrayProp->Inner значение ArrayElementProp.Release()
206     Объявляет — FArchive Ar;
207     Вызывает ArrayProp->LinkWithoutChangingOffset(Ar)
210     Записывает в PropToUse значение MoveTemp(ArrayProp)
212     Записывает в ArrayInstanceToUse значение FMemory::Malloc(PropToUse->GetSize(), PropToUse->GetMinAlignment())
213     Вызывает PropToUse->InitializeValue(ArrayInstanceToUse)
214     Если (InConversionMethod == EPyConversionMethod::Steal)
216       Объявляет — FScriptArrayHelper SelfScriptArrayHelper(PropToUse, ArrayInstanceToUse);
217       Вызывает SelfScriptArrayHelper.MoveAssign(InValue)
219     Иначе
221       Вызывает PropToUse->CopyCompleteValue(ArrayInstanceToUse, InValue)
224     Выходит из ближайшего цикла или switch — break;
226   Ветка EPyConversionMethod::Reference
228     Записывает в PropToUse значение PyUtil::FConstArrayPropOnScope::ExternalReference(InProp)
229     Записывает в ArrayInstanceToUse значение InValue
231     Выходит из ближайшего цикла или switch — break;
233   Ветка default
234     Вызывает checkf(false, TEXT("Unknown EPyConversionMethod"))
235     Выходит из ближайшего цикла или switch — break;
238 Вызывает check(PropToUse && ArrayInstanceToUse)
240 Записывает в InSelf->OwnerContext значение InOwnerContext
241 Записывает в InSelf->ArrayProp значение MoveTemp(PropToUse)
242 Записывает в InSelf->ArrayInstance значение ArrayInstanceToUse
244 Вызывает FPyWrapperArrayFactory::Get().MapInstance(InSelf->ArrayInstance, InSelf)
245 Возвращает 0
```

<a id="sym-315965"></a>

## FPyWrapperArray::Deinit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 248 · function

```
void FPyWrapperArray::Deinit(FPyWrapperArray * InSelf)
```

AST · строки 248–269

```
250 Если (InSelf->ArrayInstance)
252   Вызывает FPyWrapperArrayFactory::Get().UnmapInstance(InSelf->ArrayInstance, Py_TYPE(InSelf))
255 Если (InSelf->OwnerContext.HasOwner())
257   Вызывает InSelf->OwnerContext.Reset()
259 Иначе
259   Если (InSelf->ArrayInstance)
261     Если (InSelf->ArrayProp)
263       Вызывает InSelf->ArrayProp->DestroyValue(InSelf->ArrayInstance)
265     Вызывает FMemory::Free(InSelf->ArrayInstance)
267 Вызывает InSelf->ArrayProp.Reset()
268 Записывает в InSelf->ArrayInstance значение nullptr
```

<a id="sym-315966"></a>

## FPyWrapperArray::ValidateInternalState

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 271 · function

```
bool FPyWrapperArray::ValidateInternalState(FPyWrapperArray * InSelf)
```

AST · строки 271–286

```
273 Если (!InSelf->ArrayProp)
275   Вызывает PyUtil::SetPythonError(PyExc_Exception, Py_TYPE(InSelf), TEXT("Internal Error - ArrayProp is null!"))
276   Возвращает false
279 Если (!InSelf->ArrayInstance)
281   Вызывает PyUtil::SetPythonError(PyExc_Exception, Py_TYPE(InSelf), TEXT("Internal Error - ArrayInstance is null!"))
282   Возвращает false
285 Возвращает true
```

<a id="sym-315967"></a>

## FPyWrapperArray::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 288 · function

```
FPyWrapperArray * FPyWrapperArray::CastPyObject(PyObject * InPyObject,FPyConversionResult * OutCastResult)
```

AST · строки 288–297

```
290 Если (PyObject_IsInstance(InPyObject, (PyObject*)&PyWrapperArrayType) == 1)
292   Вызывает Py_INCREF(InPyObject)
293   Возвращает (FPyWrapperArray*)InPyObject
296 Возвращает nullptr
```

<a id="sym-315968"></a>

## FPyWrapperArray::CastPyObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 299 · function

```
FPyWrapperArray * FPyWrapperArray::CastPyObject(PyObject * InPyObject,PyTypeObject * InType,const PyUtil::FPropertyDef & InElementDef,FPyConversionResult * OutCastResult)
```

AST · строки 299–396

```
301 Вызывает SetOptionalPyConversionResult(FPyConversionResult::Failure(), OutCastResult)
303 Если (PyObject_IsInstance(InPyObject, (PyObject*)InType) == 1 && (InType == &PyWrapperArrayType || PyObject_IsInstance(InPyObject, (PyObject*)&PyWrapperArrayType) == 1))
305   Объявляет — FPyWrapperArray* Self = (FPyWrapperArray*)InPyObject;
307   Если (!ValidateInternalState(Self))
309     Возвращает nullptr
312   Объявляет — const PyUtil::FPropertyDef SelfElementPropDef = Self->ArrayProp->Inner;
313   Если (SelfElementPropDef == InElementDef)
315     Вызывает SetOptionalPyConversionResult(FPyConversionResult::Success(), OutCastResult)
317     Вызывает Py_INCREF(Self)
318     Возвращает Self
321   Объявляет — FPyWrapperArrayPtr NewArray = FPyWrapperArrayPtr::StealReference(FPyWrapperArray::New(InType));
322   Если (FPyWrapperArray::Init(NewArray, InElementDef) != 0)
324     Возвращает nullptr
329   Объявляет — FScriptArrayHelper SelfScriptArrayHelper(Self->ArrayProp, Self->ArrayInstance);
330   Объявляет — FScriptArrayHelper NewScriptArrayHelper(NewArray->ArrayProp, NewArray->ArrayInstance);
332   Объявляет — const int32 ElementCount = SelfScriptArrayHelper.Num();
333   Вызывает NewScriptArrayHelper.Resize(ElementCount)
335   Объявляет — FString ExportedEntry;
336   Цикл — for (int32 ElementIndex = 0; ElementIndex < ElementCount; ++ElementIndex)
338     Вызывает ExportedEntry.Reset()
339     Если (!Self->ArrayProp->Inner->ExportText_Direct(ExportedEntry, SelfScriptArrayHelper.GetRawPtr(ElementIndex), SelfScriptArrayHelper.GetRawPtr(ElementIndex), nullptr, PPF_None))
341       Вызывает PyUtil::SetPythonError(PyExc_Exception, Self, *FString::Printf(TEXT("Failed to export text for element property '%s' (%s) at index %d"), *Self->ArrayProp->Inner->GetName(), *Self->ArrayProp->Inner->GetClass()->GetName(), ElementIndex))
342       Возвращает nullptr
345     Если (!NewArray->ArrayProp->Inner->ImportText_Direct(*ExportedEntry, NewScriptArrayHelper.GetRawPtr(ElementIndex), nullptr, PPF_None))
347       Вызывает PyUtil::SetPythonError(PyExc_Exception, Self, *FString::Printf(TEXT("Failed to import text '%s' element for property '%s' (%s) at index %d"), *ExportedEntry, *NewArray->ArrayProp->Inner->GetName(), *NewArray->ArrayProp->Inner->GetClass()->GetName(), ElementIndex))
348       Возвращает nullptr
353   Вызывает SetOptionalPyConversionResult(FPyConversionResult::SuccessWithCoercion(), OutCastResult)
354   Возвращает NewArray.Release()
358 Если (!PyUtil::IsMappingType(InPyObject))
360   Объявляет — const Py_ssize_t SequenceLen = PyObject_Length(InPyObject);
361   Если (SequenceLen != -1)
363     Объявляет — FPyObjectPtr PyObjIter = FPyObjectPtr::StealReference(PyObject_GetIter(InPyObject));
364     Если (PyObjIter)
366       Объявляет — FPyWrapperArrayPtr NewArray = FPyWrapperArrayPtr::StealReference(FPyWrapperArray::New(InType));
367       Если (FPyWrapperArray::Init(NewArray, InElementDef) != 0)
369         Возвращает nullptr
372       Объявляет — FScriptArrayHelper NewScriptArrayHelper(NewArray->ArrayProp, NewArray->ArrayInstance);
373       Вызывает NewScriptArrayHelper.Resize(SequenceLen)
375       Цикл — for (Py_ssize_t SequenceIndex = 0; SequenceIndex < SequenceLen; ++SequenceIndex)
377         Объявляет — FPyObjectPtr SequenceItem = FPyObjectPtr::StealReference(PyIter_Next(PyObjIter));
378         Если (!SequenceItem)
380           Возвращает nullptr
383         Если (!PyConversion::NativizeProperty(SequenceItem, NewArray->ArrayProp->Inner, NewScriptArrayHelper.GetRawPtr((int32)SequenceIndex)))
385           Возвращает nullptr
389       Вызывает SetOptionalPyConversionResult(FPyConversionResult::SuccessWithCoercion(), OutCastResult)
390       Возвращает NewArray.Release()
395 Возвращает nullptr
```

<a id="sym-315969"></a>

## FPyWrapperArray::Len

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 398 · function

```
Py_ssize_t FPyWrapperArray::Len(FPyWrapperArray * InSelf)
```

AST · строки 398–407

```
400 Если (!ValidateInternalState(InSelf))
402   Возвращает -1
405 Объявляет — FScriptArrayHelper SelfScriptArrayHelper(InSelf->ArrayProp, InSelf->ArrayInstance);
406 Возвращает SelfScriptArrayHelper.Num()
```

<a id="sym-315970"></a>

## FPyWrapperArray::GetItem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 409 · function

```
PyObject * FPyWrapperArray::GetItem(FPyWrapperArray * InSelf,Py_ssize_t InIndex)
```

AST · строки 409–432

```
411 Если (!ValidateInternalState(InSelf))
413   Возвращает nullptr
416 Объявляет — FScriptArrayHelper SelfScriptArrayHelper(InSelf->ArrayProp, InSelf->ArrayInstance);
417 Объявляет — const int32 ElementCount = SelfScriptArrayHelper.Num();
418 Объявляет — const Py_ssize_t ResolvedIndex = PyUtil::ResolveContainerIndexParam(InIndex, ElementCount);
420 Если (PyUtil::ValidateContainerIndexParam(ResolvedIndex, ElementCount, InSelf->ArrayProp, *PyUtil::GetErrorContext(InSelf)) != 0)
422   Возвращает nullptr
425 Объявляет — PyObject* PyItemObj = nullptr;
426 Если (!PyConversion::PythonizeProperty(InSelf->ArrayProp->Inner, SelfScriptArrayHelper.GetRawPtr(ResolvedIndex), PyItemObj))
428   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert element property '%s' (%s) at index %zd"), *InSelf->ArrayProp->Inner->GetName(), *InSelf->ArrayProp->Inner->GetClass()->GetName(), ResolvedIndex))
429   Возвращает nullptr
431 Возвращает PyItemObj
```

<a id="sym-315971"></a>

## FPyWrapperArray::SetItem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 434 · function

```
int FPyWrapperArray::SetItem(FPyWrapperArray * InSelf,Py_ssize_t InIndex,PyObject * InValue)
```

AST · строки 434–463

```
436 Если (!ValidateInternalState(InSelf))
438   Возвращает -1
441 Если (InValue == nullptr)
443   Возвращает RemoveAt(InSelf, InIndex)
446 Объявляет — FScriptArrayHelper SelfScriptArrayHelper(InSelf->ArrayProp, InSelf->ArrayInstance);
447 Объявляет — const int32 ElementCount = SelfScriptArrayHelper.Num();
448 Объявляет — const Py_ssize_t ResolvedIndex = PyUtil::ResolveContainerIndexParam(InIndex, ElementCount);
450 Объявляет — const int ValidateIndexResult = PyUtil::ValidateContainerIndexParam(ResolvedIndex, ElementCount, InSelf->ArrayProp, *PyUtil::GetErrorContext(InSelf));
451 Если (ValidateIndexResult != 0)
453   Возвращает ValidateIndexResult
456 Если (!PyConversion::NativizeProperty(InValue, InSelf->ArrayProp->Inner, SelfScriptArrayHelper.GetRawPtr(ResolvedIndex)))
458   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert element property '%s' (%s) at index %zd"), *InSelf->ArrayProp->Inner->GetName(), *InSelf->ArrayProp->Inner->GetClass()->GetName(), ResolvedIndex))
459   Возвращает -1
462 Возвращает 0
```

<a id="sym-315972"></a>

## FPyWrapperArray::RemoveAt

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 465 · function

```
int FPyWrapperArray::RemoveAt(FPyWrapperArray * InSelf,Py_ssize_t InIndex)
```

AST · строки 465–485

```
467 Если (!ValidateInternalState(InSelf))
469   Возвращает -1
472 Объявляет — FScriptArrayHelper SelfScriptArrayHelper(InSelf->ArrayProp, InSelf->ArrayInstance);
473 Объявляет — const int32 ElementCount = SelfScriptArrayHelper.Num();
474 Объявляет — const Py_ssize_t ResolvedIndex = PyUtil::ResolveContainerIndexParam(InIndex, ElementCount);
476 Объявляет — const int ValidateIndexResult = PyUtil::ValidateContainerIndexParam(ResolvedIndex, ElementCount, InSelf->ArrayProp, *PyUtil::GetErrorContext(InSelf));
477 Если (ValidateIndexResult != 0)
479   Возвращает ValidateIndexResult
482 Вызывает SelfScriptArrayHelper.RemoveValues(ResolvedIndex)
484 Возвращает 0
```

<a id="sym-315973"></a>

## FPyWrapperArray::Contains

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 487 · function

```
int FPyWrapperArray::Contains(FPyWrapperArray * InSelf,PyObject * InValue)
```

AST · строки 487–517

```
489 Если (!ValidateInternalState(InSelf))
491   Возвращает -1
494 Объявляет — PyUtil::FArrayElementOnScope ContainerEntryValue(InSelf->ArrayProp);
495 Если (!ContainerEntryValue.IsValid())
497   Возвращает -1
500 Если (!ContainerEntryValue.SetValue(InValue, *PyUtil::GetErrorContext(InSelf)))
502   Возвращает -1
505 Объявляет — FScriptArrayHelper SelfScriptArrayHelper(InSelf->ArrayProp, InSelf->ArrayInstance);
506 Объявляет — const int32 ElementCount = SelfScriptArrayHelper.Num();
508 Цикл — for (int32 ElementIndex = 0; ElementIndex < ElementCount; ++ElementIndex)
510   Если (ContainerEntryValue.GetProp()->Identical(SelfScriptArrayHelper.GetRawPtr(ElementIndex), ContainerEntryValue.GetValue()))
512     Возвращает 1
516 Возвращает 0
```

<a id="sym-315974"></a>

## FPyWrapperArray::Concat

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 519 · function

```
FPyWrapperArray * FPyWrapperArray::Concat(FPyWrapperArray * InSelf,PyObject * InOther)
```

AST · строки 519–533

```
521 Если (!ValidateInternalState(InSelf))
523   Возвращает nullptr
526 Объявляет — FPyWrapperArrayPtr NewArray = FPyWrapperArrayPtr::StealReference(FPyWrapperArrayFactory::Get().CreateInstance(InSelf->ArrayInstance, InSelf->ArrayProp, FPyWrapperOwnerContext(), EPyConversionMethod::Copy));
527 Если (ConcatInplace(NewArray, InOther) != 0)
529   Возвращает nullptr
532 Возвращает NewArray.Release()
```

<a id="sym-315975"></a>

## FPyWrapperArray::ConcatInplace

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 535 · function

```
int FPyWrapperArray::ConcatInplace(FPyWrapperArray * InSelf,PyObject * InOther)
```

AST · строки 535–563

```
537 Если (!ValidateInternalState(InSelf))
539   Возвращает -1
542 Объявляет — const PyUtil::FPropertyDef SelfElementDef = InSelf->ArrayProp->Inner;
543 Объявляет — FPyWrapperArrayPtr Other = FPyWrapperArrayPtr::StealReference(FPyWrapperArray::CastPyObject(InOther, &PyWrapperArrayType, SelfElementDef));
544 Если (!Other)
546   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Cannot concatenate types '%s' and '%s' together"), *PyUtil::GetFriendlyTypename(InSelf), *PyUtil::GetFriendlyTypename(InOther)))
547   Возвращает -1
550 Объявляет — FScriptArrayHelper SelfScriptArrayHelper(InSelf->ArrayProp, InSelf->ArrayInstance);
551 Объявляет — FScriptArrayHelper OtherScriptArrayHelper(Other->ArrayProp, Other->ArrayInstance);
553 Объявляет — const int32 SelfElementCount = SelfScriptArrayHelper.Num();
554 Объявляет — const int32 OtherElementCount = OtherScriptArrayHelper.Num();
556 Вызывает SelfScriptArrayHelper.AddValues(OtherElementCount)
557 Цикл — for (int32 ElementIndex = 0; ElementIndex < OtherElementCount; ++ElementIndex)
559   Вызывает InSelf->ArrayProp->Inner->CopyCompleteValue(SelfScriptArrayHelper.GetRawPtr(SelfElementCount + ElementIndex), OtherScriptArrayHelper.GetRawPtr(ElementIndex))
562 Возвращает 0
```

<a id="sym-315976"></a>

## FPyWrapperArray::Repeat

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 565 · function

```
FPyWrapperArray * FPyWrapperArray::Repeat(FPyWrapperArray * InSelf,Py_ssize_t InMultiplier)
```

AST · строки 565–579

```
567 Если (!ValidateInternalState(InSelf))
569   Возвращает nullptr
572 Объявляет — FPyWrapperArrayPtr NewArray = FPyWrapperArrayPtr::StealReference(FPyWrapperArrayFactory::Get().CreateInstance(InSelf->ArrayInstance, InSelf->ArrayProp, FPyWrapperOwnerContext(), EPyConversionMethod::Copy));
573 Если (RepeatInplace(NewArray, InMultiplier) != 0)
575   Возвращает nullptr
578 Возвращает NewArray.Release()
```

<a id="sym-315977"></a>

## FPyWrapperArray::RepeatInplace

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 581 · function

```
int FPyWrapperArray::RepeatInplace(FPyWrapperArray * InSelf,Py_ssize_t InMultiplier)
```

AST · строки 581–605

```
583 Если (!ValidateInternalState(InSelf))
585   Возвращает -1
588 Записывает в InMultiplier значение FMath::Max(InMultiplier, (Py_ssize_t)0)
590 Объявляет — FScriptArrayHelper SelfScriptArrayHelper(InSelf->ArrayProp, InSelf->ArrayInstance);
591 Объявляет — const int32 SelfElementCount = SelfScriptArrayHelper.Num();
593 Вызывает SelfScriptArrayHelper.Resize(SelfElementCount * InMultiplier)
595 Объявляет — int32 NewElementIndex = SelfElementCount;
596 Цикл — for (int32 MultipleIndex = 1; MultipleIndex < (int32)InMultiplier; ++MultipleIndex)
598   Цикл — for (int32 ElementIndex = 0; ElementIndex < SelfElementCount; ++ElementIndex, ++NewElementIndex)
600     Вызывает InSelf->ArrayProp->Inner->CopyCompleteValue(SelfScriptArrayHelper.GetRawPtr(NewElementIndex), SelfScriptArrayHelper.GetRawPtr(ElementIndex))
604 Возвращает 0
```

<a id="sym-315978"></a>

## FPyWrapperArray::Append

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 607 · function

```
int FPyWrapperArray::Append(FPyWrapperArray * InSelf,PyObject * InValue)
```

AST · строки 607–625

```
609 Если (!ValidateInternalState(InSelf))
611   Возвращает -1
614 Объявляет — FScriptArrayHelper SelfScriptArrayHelper(InSelf->ArrayProp, InSelf->ArrayInstance);
615 Объявляет — const int32 NewValueIndex = SelfScriptArrayHelper.AddValue();
617 Если (!PyConversion::NativizeProperty(InValue, InSelf->ArrayProp->Inner, SelfScriptArrayHelper.GetRawPtr(NewValueIndex)))
619   Вызывает SelfScriptArrayHelper.RemoveValues(NewValueIndex)
620   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert '%s' to an element of '%s' for insertion"), *PyUtil::GetFriendlyTypename(InValue), *PyUtil::GetFriendlyTypename(InSelf)))
621   Возвращает -1
624 Возвращает 0
```

<a id="sym-315979"></a>

## FPyWrapperArray::Count

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 627 · function

```
Py_ssize_t FPyWrapperArray::Count(FPyWrapperArray * InSelf,PyObject * InValue)
```

AST · строки 627–658

```
629 Если (!ValidateInternalState(InSelf))
631   Возвращает -1
634 Объявляет — PyUtil::FArrayElementOnScope ContainerEntryValue(InSelf->ArrayProp);
635 Если (!ContainerEntryValue.IsValid())
637   Возвращает -1
640 Если (!ContainerEntryValue.SetValue(InValue, *PyUtil::GetErrorContext(InSelf)))
642   Возвращает -1
645 Объявляет — FScriptArrayHelper SelfScriptArrayHelper(InSelf->ArrayProp, InSelf->ArrayInstance);
646 Объявляет — const int32 ElementCount = SelfScriptArrayHelper.Num();
648 Объявляет — int32 ValueCount = 0;
649 Цикл — for (int32 ElementIndex = 0; ElementIndex < ElementCount; ++ElementIndex)
651   Если (ContainerEntryValue.GetProp()->Identical(SelfScriptArrayHelper.GetRawPtr(ElementIndex), ContainerEntryValue.GetValue()))
653     Операция — ++ValueCount
657 Возвращает (Py_ssize_t)ValueCount
```

<a id="sym-315980"></a>

## FPyWrapperArray::Index

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 660 · function

```
Py_ssize_t FPyWrapperArray::Index(FPyWrapperArray * InSelf,PyObject * InValue,Py_ssize_t InStartIndex,Py_ssize_t InStopIndex)
```

AST · строки 660–703

```
662 Если (!ValidateInternalState(InSelf))
664   Возвращает -1
667 Объявляет — PyUtil::FArrayElementOnScope ContainerEntryValue(InSelf->ArrayProp);
668 Если (!ContainerEntryValue.IsValid())
670   Возвращает -1
673 Если (!ContainerEntryValue.SetValue(InValue, *PyUtil::GetErrorContext(InSelf)))
675   Возвращает -1
678 Объявляет — FScriptArrayHelper SelfScriptArrayHelper(InSelf->ArrayProp, InSelf->ArrayInstance);
679 Объявляет — const int32 ElementCount = SelfScriptArrayHelper.Num();
680 Объявляет — const Py_ssize_t ResolvedStartIndex = PyUtil::ResolveContainerIndexParam(InStartIndex, ElementCount);
681 Объявляет — const Py_ssize_t ResolvedStopIndex = PyUtil::ResolveContainerIndexParam(InStopIndex, ElementCount);
683 Объявляет — const int32 StartIndex = FMath::Min((int32)ResolvedStartIndex, ElementCount);
684 Объявляет — const int32 StopIndex = FMath::Max((int32)ResolvedStopIndex, ElementCount);
686 Объявляет — int32 ReturnIndex = INDEX_NONE;
687 Цикл — for (int32 ElementIndex = StartIndex; ElementIndex < StopIndex; ++ElementIndex)
689   Если (ContainerEntryValue.GetProp()->Identical(SelfScriptArrayHelper.GetRawPtr(ElementIndex), ContainerEntryValue.GetValue()))
691     Записывает в ReturnIndex значение ElementIndex
692     Выходит из ближайшего цикла или switch — break;
696 Если (ReturnIndex == INDEX_NONE)
698   Вызывает PyUtil::SetPythonError(PyExc_ValueError, InSelf, TEXT("The given value was not found in the array"))
699   Возвращает -1
702 Возвращает ReturnIndex
```

<a id="sym-315981"></a>

## FPyWrapperArray::Insert

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 705 · function

```
int FPyWrapperArray::Insert(FPyWrapperArray * InSelf,Py_ssize_t InIndex,PyObject * InValue)
```

AST · строки 705–727

```
707 Если (!ValidateInternalState(InSelf))
709   Возвращает -1
712 Объявляет — FScriptArrayHelper SelfScriptArrayHelper(InSelf->ArrayProp, InSelf->ArrayInstance);
713 Объявляет — const int32 ElementCount = SelfScriptArrayHelper.Num();
714 Объявляет — const Py_ssize_t ResolvedIndex = PyUtil::ResolveContainerIndexParam(InIndex, ElementCount);
716 Объявляет — const int32 InsertIndex = FMath::Min((int32)ResolvedIndex, ElementCount);
717 Вызывает SelfScriptArrayHelper.InsertValues(InsertIndex)
719 Если (!PyConversion::NativizeProperty(InValue, InSelf->ArrayProp->Inner, SelfScriptArrayHelper.GetRawPtr(InsertIndex)))
721   Вызывает SelfScriptArrayHelper.RemoveValues(InsertIndex)
722   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert '%s' to an element of '%s' for insertion"), *PyUtil::GetFriendlyTypename(InValue), *PyUtil::GetFriendlyTypename(InSelf)))
723   Возвращает -1
726 Возвращает 0
```

<a id="sym-315982"></a>

## FPyWrapperArray::Pop

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 729 · function

```
PyObject * FPyWrapperArray::Pop(FPyWrapperArray * InSelf,Py_ssize_t InIndex)
```

AST · строки 729–755

```
731 Если (!ValidateInternalState(InSelf))
733   Возвращает nullptr
736 Объявляет — FScriptArrayHelper SelfScriptArrayHelper(InSelf->ArrayProp, InSelf->ArrayInstance);
737 Объявляет — const int32 ElementCount = SelfScriptArrayHelper.Num();
738 Объявляет — const Py_ssize_t ResolvedIndex = PyUtil::ResolveContainerIndexParam(InIndex, ElementCount);
740 Если (PyUtil::ValidateContainerIndexParam(ResolvedIndex, ElementCount, InSelf->ArrayProp, *PyUtil::GetErrorContext(InSelf)) != 0)
742   Возвращает nullptr
745 Объявляет — PyObject* PyReturnValue = nullptr;
746 Если (!PyConversion::PythonizeProperty(InSelf->ArrayProp->Inner, SelfScriptArrayHelper.GetRawPtr(ResolvedIndex), PyReturnValue))
748   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert element property '%s' (%s) at index %zd"), *InSelf->ArrayProp->Inner->GetName(), *InSelf->ArrayProp->Inner->GetClass()->GetName(), ResolvedIndex))
749   Возвращает nullptr
752 Вызывает SelfScriptArrayHelper.RemoveValues(ResolvedIndex)
754 Возвращает PyReturnValue
```

<a id="sym-315983"></a>

## FPyWrapperArray::Remove

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 757 · function

```
int FPyWrapperArray::Remove(FPyWrapperArray * InSelf,PyObject * InValue)
```

AST · строки 757–769

```
759 Объявляет — const int32 ValueIndex = Index(InSelf, InValue);
760 Если (ValueIndex == INDEX_NONE)
762   Возвращает -1
765 Объявляет — FScriptArrayHelper SelfScriptArrayHelper(InSelf->ArrayProp, InSelf->ArrayInstance);
766 Вызывает SelfScriptArrayHelper.RemoveValues(ValueIndex)
768 Возвращает 0
```

<a id="sym-315984"></a>

## FPyWrapperArray::Clear

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 771 · function

```
int FPyWrapperArray::Clear(FPyWrapperArray * InSelf)
```

AST · строки 771–782

```
773 Если (!ValidateInternalState(InSelf))
775   Возвращает -1
778 Объявляет — FScriptArrayHelper SelfScriptArrayHelper(InSelf->ArrayProp, InSelf->ArrayInstance);
779 Вызывает SelfScriptArrayHelper.EmptyValues()
781 Возвращает 0
```

<a id="sym-315985"></a>

## FPyWrapperArray::Reverse

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 784 · function

```
int FPyWrapperArray::Reverse(FPyWrapperArray * InSelf)
```

AST · строки 784–801

```
786 Если (!ValidateInternalState(InSelf))
788   Возвращает -1
791 Объявляет — FScriptArrayHelper SelfScriptArrayHelper(InSelf->ArrayProp, InSelf->ArrayInstance);
792 Объявляет — const int32 ElementCount = SelfScriptArrayHelper.Num();
795 Цикл — for (int32 i = 0, i2 = ElementCount - 1; i < ElementCount / 2 /*rounding down*/; ++i, --i2)
797   Вызывает SelfScriptArrayHelper.SwapValues(i, i2)
800 Возвращает 0
```

<a id="sym-315986"></a>

## FPyWrapperArray::Sort

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 803 · function

```
int FPyWrapperArray::Sort(FPyWrapperArray * InSelf,PyObject * InKey,bool InReverse)
```

AST · строки 803–852

```
805 Если (!ValidateInternalState(InSelf))
807   Возвращает -1
810 Объявляет — FScriptArrayHelper SelfScriptArrayHelper(InSelf->ArrayProp, InSelf->ArrayInstance);
811 Объявляет — const int32 ElementCount = SelfScriptArrayHelper.Num();
814 Объявляет — FPyObjectPtr PyList = FPyObjectPtr::StealReference(PyList_New(ElementCount));
815 Если (!PyList)
817   Возвращает -1
820 Цикл — for (int32 ElementIndex = 0; ElementIndex < ElementCount; ++ElementIndex)
822   Объявляет — PyObject* PyItemObj = nullptr;
823   Если (!PyConversion::PythonizeProperty(InSelf->ArrayProp->Inner, SelfScriptArrayHelper.GetRawPtr(ElementIndex), PyItemObj))
825     Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert element property '%s' (%s) at index %d"), *InSelf->ArrayProp->Inner->GetName(), *InSelf->ArrayProp->Inner->GetClass()->GetName(), ElementIndex))
826     Возвращает -1
828   Вызывает PyList_SetItem(PyList, ElementIndex, PyItemObj)
832 Объявляет — FPyObjectPtr PyListSortFunc = FPyObjectPtr::StealReference(PyObject_GetAttrString(PyList, "sort"));
833 Объявляет — FPyObjectPtr PyListSortArgs = FPyObjectPtr::StealReference(PyTuple_New(0));
834 Объявляет — FPyObjectPtr PyListSortKwds = FPyObjectPtr::StealReference(PyDict_New());
836 Вызывает PyDict_SetItemString(PyListSortKwds, "key", InKey ? InKey : Py_None)
837 Вызывает PyDict_SetItemString(PyListSortKwds, "reverse", InReverse ? Py_True : Py_False)
839 Объявляет — FPyObjectPtr PyListSortResult = FPyObjectPtr::StealReference(PyObject_Call(PyListSortFunc, PyListSortArgs, PyListSortKwds));
840 Если (!PyListSortResult)
842   Возвращает -1
845 Цикл — for (int32 ElementIndex = 0; ElementIndex < ElementCount; ++ElementIndex)
847   Объявляет — PyObject* PyItemObj = PyList_GetItem(PyList, ElementIndex);
848   Вызывает PyConversion::NativizeProperty(PyItemObj, InSelf->ArrayProp->Inner, SelfScriptArrayHelper.GetRawPtr(ElementIndex))
851 Возвращает 0
```

<a id="sym-315987"></a>

## FPyWrapperArray::Resize

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 854 · function

```
int FPyWrapperArray::Resize(FPyWrapperArray * InSelf,Py_ssize_t InLen)
```

AST · строки 854–864

```
856 Если (!ValidateInternalState(InSelf))
858   Возвращает -1
861 Объявляет — FScriptArrayHelper SelfScriptArrayHelper(InSelf->ArrayProp, InSelf->ArrayInstance);
862 Вызывает SelfScriptArrayHelper.Resize(FMath::Max(0, (int32)InLen))
863 Возвращает 0
```

<a id="sym-315988"></a>

## InitializePyWrapperArrayType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 866 · function

```
PyTypeObject InitializePyWrapperArrayType()
```

AST с фрагментами · строки 866–1506

```
868 Операция — struct FFuncs { static PyObject* New(PyTypeObject* InType, PyObject* InArgs, PyObject* InKwds) { return (PyObject*)FPyWrapperArray::New(InType); } static void Dealloc(FPyWrapperArray* InSelf) { FPyWrapperArray::Free(InSelf); } static int Init(FPyWrapperArray* InSelf, PyObject* InArgs, PyObject* InKwds) { PyObject* PyTypeObj = nullptr; static const char *ArgsKwdList[] = { "type", nullptr }; if (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O:call", (char**)ArgsKwdList, &PyTypeObj)) { return -1; } PyUtil::FPropertyDef ArrayElementDef; const int ValidateTypeResult = PyUtil::ValidateContainerTypeParam(PyTypeObj, ArrayElementDef, "type", *PyUtil::GetErrorContext(Py_TYPE(InSelf))); if (ValidateTypeResult != 0) { return ValidateTypeResult; } return FPyWrapperArray::Init(InSelf, ArrayElementDef); } static PyObject* Str(FPyWrapperArray* InSelf) { if (!FPyWrapperArray::ValidateInternalState(InSelf)) { return nullptr; } FScriptArrayHelper SelfScriptArrayHelper(InSelf->ArrayProp, InSelf->ArrayInstance); const int32 ElementCount = SelfScriptArrayHelper.Num(); FString ExportedArray; for (int32 ElementIndex = 0; ElementIndex < ElementCount; ++ElementIndex) { if (ElementIndex > 0) { ExportedArray += TEXT(", "); } ExportedArray += PyUtil::GetFriendlyPropertyValue(InSelf->ArrayProp->Inner, SelfScriptArrayHelper.GetRawPtr(ElementIndex), PPF_Delimited | PPF_IncludeTransient); } return PyUnicode_FromFormat("[%s]", TCHAR_TO_UTF8(*ExportedArray)); } static PyObject* RichCmp(FPyWrapperArray* InSelf, PyObject* InOther, int InOp) { if (!FPyWrapperArray::ValidateInternalState(InSelf)) { return nullptr; } const PyUtil::FPropertyDef SelfElementDef = InSelf->ArrayProp->Inner; FPyWrapperArrayPtr Other = FPyWrapperArrayPtr::StealReference(FPyWrapperArray::CastPyObject(InOther, &PyWrapperArrayType, SelfElementDef)); if (!Other) { Py_INCREF(Py_NotImplemented); return Py_NotImplemented; } if (InOp != Py_EQ && InOp != Py_NE) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, TEXT("Only == and != comparison is supported")); return nullptr; } const bool bIsIdentical = InSelf->ArrayProp->Identical(InSelf->ArrayInstance, Other->ArrayInstance, PPF_None); return PyBool_FromLong(InOp == Py_EQ ? bIsIdentical : !bIsIdentical); } static PyUtil::FPyHashType Hash(FPyWrapperArray* InSelf) { if (!FPyWrapperArray::ValidateInternalState(InSelf)) { return -1; } if (InSelf->ArrayProp->HasAnyPropertyFlags(CPF_HasGetValueTypeHash)) { const uint32 ArrayHash = InSelf->ArrayProp->GetValueTypeHash(InSelf->ArrayInstance); return (PyUtil::FPyHashType)(ArrayHash != -1 ? ArrayHash : 0); } PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("Type cannot be hashed")); return -1; } static PyObject* GetIter(FPyWrapperArray* InSelf) { typedef TPyPtr<FPyWrapperArrayIterator> FPyWrapperArrayIteratorPtr; if (!FPyWrapperArray::ValidateInternalState(InSelf)) { return nullptr; } FPyWrapperArrayIteratorPtr NewIter = FPyWrapperArrayIteratorPtr::StealReference(FPyWrapperArrayIterator::New(&PyWrapperArrayIteratorType)); if (FPyWrapperArrayIterator::Init(NewIter, InSelf) != 0) { return nullptr; } return (PyObject*)NewIter.Release(); } }
983 Операция — struct FSequenceFuncs { static Py_ssize_t Len(FPyWrapperArray* InSelf) { return FPyWrapperArray::Len(InSelf); } static PyObject* GetItem(FPyWrapperArray* InSelf, Py_ssize_t InIndex) { return FPyWrapperArray::GetItem(InSelf, InIndex); } static int SetItem(FPyWrapperArray* InSelf, Py_ssize_t InIndex, PyObject* InValue) { return FPyWrapperArray::SetItem(InSelf, InIndex, InValue); } static int Contains(FPyWrapperArray* InSelf, PyObject* InValue) { return FPyWrapperArray::Contains(InSelf, InValue); } static PyObject* Concat(FPyWrapperArray* InSelf, PyObject* InOther) { return (PyObject*)FPyWrapperArray::Concat(InSelf, InOther); } static PyObject* ConcatInplace(FPyWrapperArray* InSelf, PyObject* InOther) { if (FPyWrapperArray::ConcatInplace(InSelf, InOther) != 0) { return nullptr; } Py_RETURN_NONE; } static PyObject* Repeat(FPyWrapperArray* InSelf, Py_ssize_t InMultiplier) { return (PyObject*)FPyWrapperArray::Repeat(InSelf, InMultiplier); } static PyObject* RepeatInplace(FPyWrapperArray* InSelf, Py_ssize_t InMultiplier) { if (FPyWrapperArray::RepeatInplace(InSelf, InMultiplier) != 0) { return nullptr; } Py_RETURN_NONE; } static PyObject* GetSlice(FPyWrapperArray* InSelf, Py_ssize_t InSliceStart, Py_ssize_t InSliceStop) { if (!FPyWrapperArray::ValidateInternalState(InSelf)) { return nullptr; } FScriptArrayHelper SelfScriptArrayHelper(InSelf->ArrayProp, InSelf->ArrayInstance); const int32 SelfElementCount = SelfScriptArrayHelper.Num(); const Py_ssize_t ResolvedSliceStart = PyUtil::ResolveContainerIndexParam(InSliceStart, SelfElementCount); const Py_ssize_t ResolvedSliceStop = PyUtil::ResolveContainerIndexParam(InSliceStop, SelfElementCount); const Py_ssize_t SliceLen = FMath::Max(ResolvedSliceStop - ResolvedSliceStart, (Py_ssize_t)0); const PyUtil::FPropertyDef SelfElementDef = InSelf->ArrayProp->Inner; FPyWrapperArrayPtr NewArray = FPyWrapperArrayPtr::StealReference(FPyWrapperArray::New(Py_TYPE(InSelf))); if (FPyWrapperArray::Init(NewArray, SelfElementDef) != 0) { return nullptr; } FScriptArrayHelper NewScriptArrayHelper(NewArray->ArrayProp, NewArray->ArrayInstance); NewScriptArrayHelper.Resize(SliceLen); for (Py_ssize_t ElementIndex = ResolvedSliceStart; ElementIndex < ResolvedSliceStop; ++ElementIndex) { InSelf->ArrayProp->Inner->CopyCompleteValue(NewScriptArrayHelper.GetRawPtr((int32)(ElementIndex - ResolvedSliceStart)), SelfScriptArrayHelper.GetRawPtr((int32)ElementIndex)); } return (PyObject*)NewArray.Release(); } static int SetSlice(FPyWrapperArray* InSelf, Py_ssize_t InSliceStart, Py_ssize_t InSliceStop, PyObject* InValue) { if (!FPyWrapperArray::ValidateInternalState(InSelf)) { return -1; } FScriptArrayHelper SelfScriptArrayHelper(InSelf->ArrayProp, InSelf->ArrayInstance); const int32 SelfElementCount = SelfScriptArrayHelper.Num(); const Py_ssize_t ResolvedSliceStart = PyUtil::ResolveContainerIndexParam(InSliceStart, SelfElementCount); const Py_ssize_t ResolvedSliceStop = PyUtil::ResolveContainerIndexParam(InSliceStop, SelfElementCount); const Py_ssize_t SliceLen = FMath::Max(ResolvedSliceStop - ResolvedSliceStart, (Py_ssize_t)0); // Value will be null when performing a slice delete FPyWrapperArrayPtr Value; if (InValue) { const PyUtil::FPropertyDef SelfElementDef = InSelf->ArrayProp->Inner; Value = FPyWrapperArrayPtr::StealReference(FPyWrapperArray::CastPyObject(InValue, &PyWrapperArrayType, SelfElementDef)); if (!Value) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Cannot assign type '%s' to type '%s' during a slice"), *PyUtil::GetFriendlyTypename(InSelf), *PyUtil::GetFriendlyTypename(InValue))); return -1; } } SelfScriptArrayHelper.RemoveValues((int32)ResolvedSliceStart, (int32)SliceLen); if (Value) { FScriptArrayHelper ValueScriptArrayHelper(Value->ArrayProp, Value->ArrayInstance); const int32 ValueElementCount = ValueScriptArrayHelper.Num(); SelfScriptArrayHelper.InsertValues((int32)ResolvedSliceStart, ValueElementCount); for (int32 ElementIndex = 0; ElementIndex < ValueElementCount; ++ElementIndex) { InSelf->ArrayProp->Inner->CopyCompleteValue(SelfScriptArrayHelper.GetRawPtr(ResolvedSliceStart + ElementIndex), ValueScriptArrayHelper.GetRawPtr(ElementIndex)); } } return 0; } }
1110 Операция — struct FMappingFuncs { static PyObject* GetItem(FPyWrapperArray* InSelf, PyObject* InIndexer) { if (!FPyWrapperArray::ValidateInternalState(InSelf)) { return nullptr; } // Array types support numeric and slice based indexing int32 Index = 0; if (PyConversion::Nativize(InIndexer, Index, PyConversion::ESetErrorState::No)) { return FPyWrapperArray::GetItem(InSelf, (Py_ssize_t)Index); } if (PySlice_Check(InIndexer)) { Py_ssize_t SliceStart = 0; Py_ssize_t SliceStop = 0; Py_ssize_t SliceStep = 0; Py_ssize_t SliceLen = 0; if (PySlice_GetIndicesEx((PyUtil::FPySliceType*)InIndexer, FPyWrapperArray::Len(InSelf), &SliceStart, &SliceStop, &SliceStep, &SliceLen) != 0) { return nullptr; } if (SliceStep == 1) { return FSequenceFuncs::GetSlice(InSelf, SliceStart, SliceStop); } else { PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("Slice step must be 1")); return nullptr; } } PyUtil::SetPythonError(PyExc_Exception, InSelf, *FString::Printf(TEXT("Indexer '%s' was invalid for '%s' (%s)"), *PyUtil::GetFriendlyTypename(InIndexer), *InSelf->ArrayProp->GetName(), *InSelf->ArrayProp->GetClass()->GetName())); return nullptr; } static int SetItem(FPyWrapperArray* InSelf, PyObject* InIndexer, PyObject* InValue) { if (!FPyWrapperArray::ValidateInternalState(InSelf)) { return -1; } // Array types support numeric and slice based indexing int32 Index = 0; if (PyConversion::Nativize(InIndexer, Index, PyConversion::ESetErrorState::No)) { return FPyWrapperArray::SetItem(InSelf, (Py_ssize_t)Index, InValue); } if (PySlice_Check(InIndexer)) { Py_ssize_t SliceStart = 0; Py_ssize_t SliceStop = 0; Py_ssize_t SliceStep = 0; Py_ssize_t SliceLen = 0; if (PySlice_GetIndicesEx((PyUtil::FPySliceType*)InIndexer, FPyWrapperArray::Len(InSelf), &SliceStart, &SliceStop, &SliceStep, &SliceLen) != 0) { return -1; } if (SliceStep == 1) { return FSequenceFuncs::SetSlice(InSelf, SliceStart, SliceStop, InValue); } else { PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("Slice step must be 1")); return -1; } } PyUtil::SetPythonError(PyExc_Exception, InSelf, *FString::Printf(TEXT("Indexer '%s' was invalid for '%s' (%s)"), *PyUtil::GetFriendlyTypename(InIndexer), *InSelf->ArrayProp->GetName(), *InSelf->ArrayProp->GetClass()->GetName())); return -1; } }
1191 Операция — struct FMethods { // This is for type hinting, to make the class appears as a generic (https://peps.python.org/pep-0560/) and support hinting like 'a: unreal.Array[int] = unreal.Array(int)' static PyObject* GetClassItem(PyObject* Type, PyObject* Item) { Py_INCREF(Type); return Type; } static PyObject* Cast(PyTypeObject* InType, PyObject* InArgs, PyObject* InKwds) { PyObject* PyTypeObj = nullptr; PyObject* PyObj = nullptr; static const char *ArgsKwdList[] = { "type", "obj", nullptr }; if (PyArg_ParseTupleAndKeywords(InArgs, InKwds, "OO:call", (char**)ArgsKwdList, &PyTypeObj, &PyObj)) { PyUtil::FPropertyDef ArrayElementDef; if (PyUtil::ValidateContainerTypeParam(PyTypeObj, ArrayElementDef, "type", *PyUtil::GetErrorContext(InType)) != 0) { return nullptr; } PyObject* PyCastResult = (PyObject*)FPyWrapperArray::CastPyObject(PyObj, InType, ArrayElementDef); if (!PyCastResult) { PyUtil::SetPythonError(PyExc_TypeError, InType, *FString::Printf(TEXT("Cannot cast type '%s' to '%s'"), *PyUtil::GetFriendlyTypename(PyObj), *PyUtil::GetFriendlyTypename(InType))); } return PyCastResult; } return nullptr; } static PyObject* Copy(FPyWrapperArray* InSelf) { if (!FPyWrapperArray::ValidateInternalState(InSelf)) { return nullptr; } return (PyObject*)FPyWrapperArrayFactory::Get().CreateInstance(InSelf->ArrayInstance, InSelf->ArrayProp, FPyWrapperOwnerContext(), EPyConversionMethod::Copy); } static PyObject* Append(FPyWrapperArray* InSelf, PyObject* InArgs) { PyObject* PyObj = nullptr; if (!PyArg_ParseTuple(InArgs, "O:append", &PyObj)) { return nullptr; } if (FPyWrapperArray::Append(InSelf, PyObj) != 0) { return nullptr; } Py_RETURN_NONE; } static PyObject* Count(FPyWrapperArray* InSelf, PyObject* InArgs) { PyObject* PyObj = nullptr; if (!PyArg_ParseTuple(InArgs, "O:count", &PyObj)) { return nullptr; } const int32 ValueCount = FPyWrapperArray::Count(InSelf, PyObj); if (ValueCount == -1) { return nullptr; } return PyConversion::Pythonize(ValueCount); } static PyObject* Extend(FPyWrapperArray* InSelf, PyObject* InArgs) { PyObject* PyObj = nullptr; if (!PyArg_ParseTuple(InArgs, "O:extend", &PyObj)) { return nullptr; } if (FPyWrapperArray::ConcatInplace(InSelf, PyObj) != 0) { return nullptr; } Py_RETURN_NONE; } static PyObject* Index(FPyWrapperArray* InSelf, PyObject* InArgs, PyObject* InKwds) { PyObject* PyValueObj = nullptr; PyObject* PyStartObj = nullptr; PyObject* PyStopObj = nullptr; static const char *ArgsKwdList[] = { "value", "start", "stop", nullptr }; if (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O|OO:index", (char**)ArgsKwdList, &PyValueObj, &PyStartObj, &PyStopObj)) { return nullptr; } int32 StartIndex = 0; if (PyStartObj && !PyConversion::Nativize(PyStartObj, StartIndex)) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'start' (%s) to 'int32'"), *PyUtil::GetFriendlyTypename(PyStartObj))); return nullptr; } int32 StopIndex = -1; if (PyStopObj && !PyConversion::Nativize(PyStopObj, StopIndex)) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'stop' (%s) to 'int32'"), *PyUtil::GetFriendlyTypename(PyStopObj))); return nullptr; } const int32 ValueIndex = FPyWrapperArray::Index(InSelf, PyValueObj, StartIndex, StopIndex); if (ValueIndex == -1) { return nullptr; } return PyConversion::Pythonize(ValueIndex); } static PyObject* Insert(FPyWrapperArray* InSelf, PyObject* InArgs, PyObject* InKwds) { PyObject* PyIndexObj = nullptr; PyObject* PyValueObj = nullptr; static const char *ArgsKwdList[] = { "index", "value", nullptr }; if (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "OO:insert", (char**)ArgsKwdList, &PyIndexObj, &PyValueObj)) { return nullptr; } int32 InsertIndex = 0; if (!PyConversion::Nativize(PyIndexObj, InsertIndex)) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'index' (%s) to 'int32'"), *PyUtil::GetFriendlyTypename(PyIndexObj))); return nullptr; } if (FPyWrapperArray::Insert(InSelf, InsertIndex, PyValueObj) != 0) { return nullptr; } Py_RETURN_NONE; } static PyObject* Pop(FPyWrapperArray* InSelf, PyObject* InArgs) { PyObject* PyObj = nullptr; if (!PyArg_ParseTuple(InArgs, "|O:pop", &PyObj)) { return nullptr; } int32 ValueIndex = INDEX_NONE; if (PyObj && !PyConversion::Nativize(PyObj, ValueIndex)) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'index' (%s) to 'int32'"), *PyUtil::GetFriendlyTypename(PyObj))); return nullptr; } return FPyWrapperArray::Pop(InSelf, ValueIndex); } static PyObject* Clear(FPyWrapperArray* InSelf) { if (FPyWrapperArray::Clear(InSelf) != 0) { return nullptr; } Py_RETURN_NONE; } static PyObject* Remove(FPyWrapperArray* InSelf, PyObject* InArgs) { PyObject* PyObj = nullptr; if (!PyArg_ParseTuple(InArgs, "O:remove", &PyObj)) { return nullptr; } if (FPyWrapperArray::Remove(InSelf, PyObj) != 0) { return nullptr; } Py_RETURN_NONE; } static PyObject* Reverse(FPyWrapperArray* InSelf) { if (FPyWrapperArray::Reverse(InSelf) != 0) { return nullptr; } Py_RETURN_NONE; } static PyObject* Sort(FPyWrapperArray* InSelf, PyObject* InArgs, PyObject* InKwds) { PyObject* PyKeyObj = nullptr; PyObject* PyReverseObj = nullptr; static const char *ArgsKwdList[] = { "key", "reverse", nullptr }; if (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "|OO:sort", (char**)ArgsKwdList, &PyKeyObj, &PyReverseObj)) { return nullptr; } bool bReverse = false; if (PyReverseObj && !PyConversion::Nativize(PyReverseObj, bReverse)) { PyUtil::SetPythonError(PyExc_TypeError, InSelf, *FString::Printf(TEXT("Failed to convert 'reverse' (%s) to 'bool'"), *PyUtil::GetFriendlyTypename(PyReverseObj))); return nullptr; } if (FPyWrapperArray::Sort(InSelf, PyKeyObj, bReverse) != 0) { return nullptr; } Py_RETURN_NONE; } static PyObject* Resize(FPyWrapperArray* InSelf, PyObject* InArgs) { PyObject* PyObj = nullptr; if (!PyArg_ParseTuple(InArgs, "O:resize", &PyObj)) { return nullptr; } int32 Len = 0; if (PyUtil::ValidateContainerLenParam(PyObj, Len, "len", *PyUtil::GetErrorContext(InSelf)) != 0) { return nullptr; } if (FPyWrapperArray::Resize(InSelf, Len) != 0) { return nullptr; } Py_RETURN_NONE; } }
1449 Объявляет — static PyMethodDef PyMethods[] = { { "__class_getitem__", PyCFunctionCast(FMethods::GetClassItem), METH_O|METH_CLASS, "__class_getitem__(cls, item: _ElemType) -- implemented for type hinting purpose only" }, { "cast", PyCFunctionCast(&FMethods::Cast), METH_VARARGS | METH_KEYWORDS | METH_CLASS, "cast(cls, type: Type[_ElemType], obj: object) -> Array[_ElemType] -- cast the given object to this Unreal array type" }, { "__copy__", PyCFunctionCast(&FMethods::Copy), METH_NOARGS, "__copy__(self) -> Array[_ElemType] -- copy this Unreal array" }, { "copy", PyCFunctionCast(&FMethods::Copy), METH_NOARGS, "copy(self) -> Array[_ElemType] -- copy this Unreal array" }, { "append", PyCFunctionCast(&FMethods::Append), METH_VARARGS, "append(self, value: _ElemType) -> None -- append the given value to the end of this Unreal array (equivalent to TArray::Add in C++)" }, { "count", PyCFunctionCast(&FMethods::Count), METH_VARARGS, "count(self, value: _ElemType) -> int -- return the number of times that value appears in this this Unreal array" }, { "extend", PyCFunctionCast(&FMethods::Extend), METH_VARARGS, "extend(self, values: Iterable[_ElemType]) -> None -- extend this Unreal array by appending elements from the given iterable (equivalent to TArray::Append in C++)" }, { "index", PyCFunctionCast(&FMethods::Index), METH_VARARGS | METH_KEYWORDS, "index(self, value: _ElemType, start: int = 0, stop: int = -1) -> int -- get the index of the first matching value in this Unreal array, or raise ValueError if missing (equivalent to TArray::IndexOfByKey in C++)" }, { "insert", PyCFunctionCast(&FMethods::Insert), METH_VARARGS | METH_KEYWORDS, "insert(self, index: int, value: _ElemType) -> None -- insert the given value at the given index in this Unreal array" }, { "pop", PyCFunctionCast(&FMethods::Pop), METH_VARARGS, "pop(self, index: int = -1) -> _ElemType -- remove and return the value at the given index in this Unreal array, or raise IndexError if the index is out-of-bounds" }, { "clear", PyCFunctionCast(&FMethods::Clear), METH_NOARGS, "clear(self) -> None -- remove all values from this Unreal array" }, { "remove", PyCFunctionCast(&FMethods::Remove), METH_VARARGS, "remove(self, value: _ElemType) -> None -- remove the first matching value in this Unreal array, or raise ValueError if missing" }, { "reverse", PyCFunctionCast(&FMethods::Reverse), METH_NOARGS, "reverse(self) -> None -- reverse this Unreal array in-place" }, { "sort", PyCFunctionCast(&FMethods::Sort), METH_VARARGS | METH_KEYWORDS, "sort(self, key: Optional[Callable[[_ElemType], object]]=None, reverse: bool=False) -> None -- stable sort this Unreal array in-place" }, { "resize", PyCFunctionCast(&FMethods::Resize), METH_VARARGS, "resize(self, len: int) -> None -- resize this Unreal array to hold the given number of elements" }, { nullptr, nullptr, 0, nullptr } };
1468 Объявляет — PyTypeObject PyType = { PyVarObject_HEAD_INIT(nullptr, 0) "Array", /* tp_name */ sizeof(FPyWrapperArray), /* tp_basicsize */ };
1474 Записывает в PyType.tp_base значение &PyWrapperBaseType
1475 Записывает в PyType.tp_new значение (newfunc)&FFuncs::New
1476 Записывает в PyType.tp_dealloc значение (destructor)&FFuncs::Dealloc
1477 Записывает в PyType.tp_init значение (initproc)&FFuncs::Init
1478 Записывает в PyType.tp_str значение (reprfunc)&FFuncs::Str
1479 Записывает в PyType.tp_richcompare значение (richcmpfunc)&FFuncs::RichCmp
1480 Записывает в PyType.tp_hash значение (hashfunc)&FFuncs::Hash
1481 Записывает в PyType.tp_iter значение (getiterfunc)&FFuncs::GetIter
1483 Записывает в PyType.tp_methods значение PyMethods
1485 Записывает в PyType.tp_flags значение Py_TPFLAGS_DEFAULT
1486 Записывает в PyType.tp_doc значение "Type for all Unreal exposed array instances"
1488 Объявляет — static PySequenceMethods PySequence;
1489 Записывает в PySequence.sq_length значение (lenfunc)&FSequenceFuncs::Len
1490 Записывает в PySequence.sq_item значение (ssizeargfunc)&FSequenceFuncs::GetItem
1491 Записывает в PySequence.sq_ass_item значение (ssizeobjargproc)&FSequenceFuncs::SetItem
1492 Записывает в PySequence.sq_contains значение (objobjproc)&FSequenceFuncs::Contains
1493 Записывает в PySequence.sq_concat значение (binaryfunc)&FSequenceFuncs::Concat
1494 Записывает в PySequence.sq_inplace_concat значение (binaryfunc)&FSequenceFuncs::ConcatInplace
1495 Записывает в PySequence.sq_repeat значение (ssizeargfunc)&FSequenceFuncs::Repeat
1496 Записывает в PySequence.sq_inplace_repeat значение (ssizeargfunc)&FSequenceFuncs::RepeatInplace
1498 Объявляет — static PyMappingMethods PyMapping;
1499 Записывает в PyMapping.mp_subscript значение (binaryfunc)&FMappingFuncs::GetItem
1500 Записывает в PyMapping.mp_ass_subscript значение (objobjargproc)&FMappingFuncs::SetItem
1502 Записывает в PyType.tp_as_sequence значение &PySequence
1503 Записывает в PyType.tp_as_mapping значение &PyMapping
1505 Возвращает PyType
```

<a id="sym-315989"></a>

## InitializePyWrapperArrayType::FFuncs::New

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 870 · function

```
PyObject * InitializePyWrapperArrayType::FFuncs::New(PyTypeObject * InType,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 870–873

```
872 Возвращает (PyObject*)FPyWrapperArray::New(InType)
```

<a id="sym-315990"></a>

## InitializePyWrapperArrayType::FFuncs::Dealloc

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 875 · function

```
void InitializePyWrapperArrayType::FFuncs::Dealloc(FPyWrapperArray * InSelf)
```

Передаёт управление FPyWrapperArray::Free с аргументами InSelf. Сам вызов записан как отдельная инструкция.

AST · строки 875–878

```
877 Вызывает FPyWrapperArray::Free(InSelf)
```

<a id="sym-315991"></a>

## InitializePyWrapperArrayType::FFuncs::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 880 · function

```
int InitializePyWrapperArrayType::FFuncs::Init(FPyWrapperArray * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 880–898

```
882 Объявляет — PyObject* PyTypeObj = nullptr;
884 Объявляет — static const char *ArgsKwdList[] = { "type", nullptr };
885 Если (!PyArg_ParseTupleAndKeywords(InArgs, InKwds, "O:call", (char**)ArgsKwdList, &PyTypeObj))
887   Возвращает -1
890 Объявляет — PyUtil::FPropertyDef ArrayElementDef;
891 Объявляет — const int ValidateTypeResult = PyUtil::ValidateContainerTypeParam(PyTypeObj, ArrayElementDef, "type", *PyUtil::GetErrorContext(Py_TYPE(InSelf)));
892 Если (ValidateTypeResult != 0)
894   Возвращает ValidateTypeResult
897 Возвращает FPyWrapperArray::Init(InSelf, ArrayElementDef)
```

<a id="sym-315992"></a>

## InitializePyWrapperArrayType::FFuncs::Str

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 900 · function

```
PyObject * InitializePyWrapperArrayType::FFuncs::Str(FPyWrapperArray * InSelf)
```

AST · строки 900–920

```
902 Если (!FPyWrapperArray::ValidateInternalState(InSelf))
904   Возвращает nullptr
907 Объявляет — FScriptArrayHelper SelfScriptArrayHelper(InSelf->ArrayProp, InSelf->ArrayInstance);
908 Объявляет — const int32 ElementCount = SelfScriptArrayHelper.Num();
910 Объявляет — FString ExportedArray;
911 Цикл — for (int32 ElementIndex = 0; ElementIndex < ElementCount; ++ElementIndex)
913   Если (ElementIndex > 0)
915     Обновляет ExportedArray операцией += с TEXT(", ")
917   Обновляет ExportedArray операцией += с PyUtil::GetFriendlyPropertyValue(InSelf->ArrayProp->Inner, SelfScriptArrayHelper.GetRawPtr(ElementIndex), PPF_Delimited | PPF_IncludeTransient)
919 Возвращает PyUnicode_FromFormat("[%s]", TCHAR_TO_UTF8(*ExportedArray))
```

<a id="sym-315993"></a>

## InitializePyWrapperArrayType::FFuncs::RichCmp

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 922 · function

```
PyObject * InitializePyWrapperArrayType::FFuncs::RichCmp(FPyWrapperArray * InSelf,PyObject * InOther,int InOp)
```

AST · строки 922–945

```
924 Если (!FPyWrapperArray::ValidateInternalState(InSelf))
926   Возвращает nullptr
929 Объявляет — const PyUtil::FPropertyDef SelfElementDef = InSelf->ArrayProp->Inner;
930 Объявляет — FPyWrapperArrayPtr Other = FPyWrapperArrayPtr::StealReference(FPyWrapperArray::CastPyObject(InOther, &PyWrapperArrayType, SelfElementDef));
931 Если (!Other)
933   Вызывает Py_INCREF(Py_NotImplemented)
934   Возвращает Py_NotImplemented
937 Если (InOp != Py_EQ && InOp != Py_NE)
939   Вызывает PyUtil::SetPythonError(PyExc_TypeError, InSelf, TEXT("Only == and != comparison is supported"))
940   Возвращает nullptr
943 Объявляет — const bool bIsIdentical = InSelf->ArrayProp->Identical(InSelf->ArrayInstance, Other->ArrayInstance, PPF_None);
944 Возвращает PyBool_FromLong(InOp == Py_EQ ? bIsIdentical : !bIsIdentical)
```

<a id="sym-315994"></a>

## InitializePyWrapperArrayType::FFuncs::Hash

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 947 · function

```
PyUtil::FPyHashType InitializePyWrapperArrayType::FFuncs::Hash(FPyWrapperArray * InSelf)
```

AST · строки 947–962

```
949 Если (!FPyWrapperArray::ValidateInternalState(InSelf))
951   Возвращает -1
954 Если (InSelf->ArrayProp->HasAnyPropertyFlags(CPF_HasGetValueTypeHash))
956   Объявляет — const uint32 ArrayHash = InSelf->ArrayProp->GetValueTypeHash(InSelf->ArrayInstance);
957   Возвращает (PyUtil::FPyHashType)(ArrayHash != -1 ? ArrayHash : 0)
960 Вызывает PyUtil::SetPythonError(PyExc_Exception, InSelf, TEXT("Type cannot be hashed"))
961 Возвращает -1
```

<a id="sym-315995"></a>

## InitializePyWrapperArrayType::FFuncs::GetIter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 964 · function

```
PyObject * InitializePyWrapperArrayType::FFuncs::GetIter(FPyWrapperArray * InSelf)
```

AST · строки 964–980

```
966 Операция — typedef TPyPtr<FPyWrapperArrayIterator> FPyWrapperArrayIteratorPtr;
968 Если (!FPyWrapperArray::ValidateInternalState(InSelf))
970   Возвращает nullptr
973 Объявляет — FPyWrapperArrayIteratorPtr NewIter = FPyWrapperArrayIteratorPtr::StealReference(FPyWrapperArrayIterator::New(&PyWrapperArrayIteratorType));
974 Если (FPyWrapperArrayIterator::Init(NewIter, InSelf) != 0)
976   Возвращает nullptr
979 Возвращает (PyObject*)NewIter.Release()
```

<a id="sym-315996"></a>

## InitializePyWrapperArrayType::FSequenceFuncs::Len

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 985 · function

```
Py_ssize_t InitializePyWrapperArrayType::FSequenceFuncs::Len(FPyWrapperArray * InSelf)
```

Возвращает результат FPyWrapperArray::Len с аргументами InSelf. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 985–988

```
987 Возвращает FPyWrapperArray::Len(InSelf)
```

<a id="sym-315997"></a>

## InitializePyWrapperArrayType::FSequenceFuncs::GetItem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 990 · function

```
PyObject * InitializePyWrapperArrayType::FSequenceFuncs::GetItem(FPyWrapperArray * InSelf,Py_ssize_t InIndex)
```

Возвращает результат FPyWrapperArray::GetItem с аргументами InSelf, InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 990–993

```
992 Возвращает FPyWrapperArray::GetItem(InSelf, InIndex)
```

<a id="sym-315998"></a>

## InitializePyWrapperArrayType::FSequenceFuncs::SetItem

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 995 · function

```
int InitializePyWrapperArrayType::FSequenceFuncs::SetItem(FPyWrapperArray * InSelf,Py_ssize_t InIndex,PyObject * InValue)
```

Возвращает результат FPyWrapperArray::SetItem с аргументами InSelf, InIndex, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 995–998

```
997 Возвращает FPyWrapperArray::SetItem(InSelf, InIndex, InValue)
```

<a id="sym-315999"></a>

## InitializePyWrapperArrayType::FSequenceFuncs::Contains

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 1000 · function

```
int InitializePyWrapperArrayType::FSequenceFuncs::Contains(FPyWrapperArray * InSelf,PyObject * InValue)
```

Возвращает результат FPyWrapperArray::Contains с аргументами InSelf, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1000–1003

```
1002 Возвращает FPyWrapperArray::Contains(InSelf, InValue)
```

<a id="sym-316000"></a>

## InitializePyWrapperArrayType::FSequenceFuncs::Concat

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperArray.cpp, строка 1005 · function

```
PyObject * InitializePyWrapperArrayType::FSequenceFuncs::Concat(FPyWrapperArray * InSelf,PyObject * InOther)
```

AST · строки 1005–1008

```
1007 Возвращает (PyObject*)FPyWrapperArray::Concat(InSelf, InOther)
```

