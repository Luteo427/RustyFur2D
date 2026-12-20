# Записи 317001–318000

[По модулям](README.md) · [Предыдущий том](symbols-0317.md) · [Следующий том](symbols-0319.md)

<a id="sym-317001"></a>

## UE::Python::ShouldEllipseParamDefaultValue

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 174 · function

```
bool UE::Python::ShouldEllipseParamDefaultValue(const FString & DefaultValue)
```

AST · строки 174–195

```
177 Объявляет — const bool bEnsureDefaultValueParses = (PyGenUtil::GetTypeHintingMode() == ETypeHintingMode::TypeChecker || IsGeneratingOnlineDoc());
179 Если (bEnsureDefaultValueParses)
185   Возвращает !(DefaultValue.IsNumeric() || // int or float DefaultValue == TEXT("True") || // bool DefaultValue == TEXT("False") || // bool DefaultValue == TEXT("[]") || // list DefaultValue == TEXT("{}") || // dict DefaultValue == TEXT("()") || // tuple. (DefaultValue.StartsWith("'") && DefaultValue.EndsWith("'")) || // string (DefaultValue.StartsWith("\"") && DefaultValue.EndsWith("\"")))
194 Возвращает false
```

<a id="sym-317002"></a>

## UE::Python::ParseMethodDeclarationFromDocString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 202 · function

```
bool UE::Python::ParseMethodDeclarationFromDocString(const FString & InDocString,const FString & InMethodName,FString & OutMethodDecl)
```

AST · строки 202–218

```
204 Объявляет — int32 BeginFuncDeclPos = InDocString.Find(InMethodName, ESearchCase::CaseSensitive, ESearchDir::FromStart, 0);
205 Если (BeginFuncDeclPos == INDEX_NONE)
207   Возвращает false
210 Объявляет — int32 EndFuncDeclPos = InDocString.Find(TEXT("--"), ESearchCase::CaseSensitive, ESearchDir::FromStart, BeginFuncDeclPos);
211 Если (EndFuncDeclPos == INDEX_NONE)
213   Возвращает false
216 Записывает в OutMethodDecl значение InDocString.Mid(BeginFuncDeclPos, EndFuncDeclPos - BeginFuncDeclPos)
217 Возвращает true
```

<a id="sym-317003"></a>

## UE::Python::GenerateMethodDecl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 231 · function

```
FString UE::Python::GenerateMethodDecl(const PyMethodDef * MethodDef,const FString & ModuleOrClass,bool bIsClassMethod=false,bool bIsMemberMethod=false)
```

AST · строки 231–440

```
234 Объявляет — auto TryParsingDocStringMethodDecl = [bIsClassMethod, bIsMemberMethod](const FStringView& InMethodDecl, const FStringView& InMethodName, FString& OutMethodDeclWithHints) { int32 OpenParenthesisPos = InMethodDecl.Find(TEXT("(")); if (OpenParenthesisPos == INDEX_NONE) { return false; } int32 CloseParenthesisPos = INDEX_NONE; if (!InMethodDecl.FindLastChar(TEXT(')'), CloseParenthesisPos)) { return false; } FStringView ReturnTypeDelimiter(TEXT("->")); int32 ReturnTypeDelimiterPos = InMethodDecl.Find(ReturnTypeDelimiter, CloseParenthesisPos); if (ReturnTypeDelimiterPos == INDEX_NONE) { return false; } // Check if the return type is hinted. int32 BeginReturnTypePos = ReturnTypeDelimiterPos + ReturnTypeDelimiter.Len(); // After the -> FStringView ReturnType = InMethodDecl.SubStr(BeginReturnTypePos, InMethodDecl.Len() - BeginReturnTypePos).TrimStartAndEnd(); if (ReturnType.Len() <= 0) { return false; } int32 ParamCount = 0; FString Params; bool bClsOrSelfParamFound = false; // Check if the parameters are correcly hinted. int32 ParamsLen = CloseParenthesisPos - OpenParenthesisPos; if (ParamsLen > 1) { FStringView AllParamsString = InMethodDecl.SubStr(OpenParenthesisPos + 1, ParamsLen - 1); // +1 and -1 to exclude the parenthesis. bool bLastParamReached = false; int32 StartParamPos = 0; do { // Find the end of a parameter declaration, caring for commas that aren't parameter separator, but part of the type hint, like in
				// Callable[[int, int], str] or Union[int, str, float]. We need to skip the content of [] to find the end of a parameter declaration.
				int BracketCount = 0;
				int CurrPos = StartParamPos;
				int EndParamPos = INDEX_NONE;
				for (TCHAR Ch : AllParamsString.SubStr(StartParamPos, AllParamsString.Len() - StartParamPos))
				{
					if (Ch == TEXT('['))
					{
						++BracketCount;
					}
					else if (Ch == TEXT(']'))
					{
						--BracketCount;
					}
					else if (Ch == TEXT(','))
					{
						if (BracketCount == 0) // Outside [], the comma separates parameters.
						{
							EndParamPos = CurrPos;
							break;
						}
					}
					++CurrPos;
				}

				// Check if the parameters declaration is correctly formed.
				FStringView ParamDecl;

				if (EndParamPos != INDEX_NONE)
				{
					ParamDecl = AllParamsString.SubStr(StartParamPos, EndParamPos - StartParamPos);
				}
				else
				{
					ParamDecl = AllParamsString.SubStr(StartParamPos, AllParamsString.Len() - StartParamPos);
					bLastParamReached = true;
				}

				// Search for parameter type hint separator.
				const int32 NameTypeSeparatorPos = ParamDecl.Find(TEXT(":"));

				// Those special doesn't require type hint, but they can if needed. bool bIsSelf = ParamDecl.StartsWith(TEXT("self")); bool bIsCls = ParamDecl.StartsWith(TEXT("cls")); bool bParamTypeHinted = NameTypeSeparatorPos != INDEX_NONE; bClsOrSelfParamFound |= bIsSelf || bIsCls; if (!bParamTypeHinted && !bIsSelf && !bIsCls) { return false; // Invalid declaration: the param is not type hinted. } FStringView ParamName; FStringView ParamTypeAndOptDefaultValue; if (bParamTypeHinted) { ParamName = ParamDecl.SubStr(0, NameTypeSeparatorPos).TrimStartAndEnd(); ParamTypeAndOptDefaultValue = ParamDecl.SubStr(NameTypeSeparatorPos + 1, ParamDecl.Len() - NameTypeSeparatorPos).TrimStartAndEnd(); if (ParamName.Len() == 0 || ParamTypeAndOptDefaultValue.Len() == 0) { return false; } } else // Only 'self' or 'cls' case should remain. { ParamName = ParamDecl.TrimStartAndEnd(); if (ParamName != TEXT("self") && ParamName != TEXT("cls")) { return false; } } // Check if the paramType declaration also embeds a default value. const int32 DefaultValueSeparatorPos = ParamTypeAndOptDefaultValue.Find(TEXT("=")); if (DefaultValueSeparatorPos == INDEX_NONE) { Params += PyGenUtil::PythonizeMethodParam(FString(ParamName), FString(ParamTypeAndOptDefaultValue)); // No default value found. } else { FString ParamType(ParamTypeAndOptDefaultValue.SubStr(0, DefaultValueSeparatorPos).TrimStartAndEnd()); FString ParamDefaultValue(ParamTypeAndOptDefaultValue.SubStr(DefaultValueSeparatorPos + 1, ParamTypeAndOptDefaultValue.Len() - DefaultValueSeparatorPos).TrimStartAndEnd()); if (ShouldEllipseParamDefaultValue(ParamDefaultValue)) { ParamDefaultValue = TEXT("..."); } Params += PyGenUtil::PythonizeMethodParam(FString(ParamName), FString(ParamType), FString(ParamDefaultValue)); } if (!bLastParamReached) { Params += TEXT(", "); } StartParamPos = EndParamPos + 1; // +1 to start after the comma. ++ParamCount; } while (!bLastParamReached); } OutMethodDeclWithHints = TEXT("def "); OutMethodDeclWithHints += InMethodName; OutMethodDeclWithHints += TEXT("("); if (bIsClassMethod && !bClsOrSelfParamFound) { OutMethodDeclWithHints += FString::Printf(TEXT("cls%s"), ParamCount > 0 ? TEXT(", ") : TEXT("")); } else if (bIsMemberMethod && !bClsOrSelfParamFound) { OutMethodDeclWithHints += FString::Printf(TEXT("self%s"), ParamCount > 0 ? TEXT(", ") : TEXT("")); } // All parameters type hint format was properly formed. Add them to the declaration. OutMethodDeclWithHints += Params; OutMethodDeclWithHints += TEXT(")"); OutMethodDeclWithHints += TEXT(" -> "); OutMethodDeclWithHints += ReturnType; OutMethodDeclWithHints += TEXT(":"); // The DocString contains a function declaration with properly formed with type hints. It is assumed to be a 'correct' declaration, but // that doc string is handwritten, so human errors are possible and types might be incorrect. return true; };
406 Объявляет — FString DocString = UTF8_TO_TCHAR(MethodDef->ml_doc);
407 Объявляет — FString MethodName = UTF8_TO_TCHAR(MethodDef->ml_name);
408 Объявляет — FString MethodDecl;
410 Если (PyGenUtil::IsTypeHintingEnabled())
414   Если (ParseMethodDeclarationFromDocString(DocString, MethodName, MethodDecl))
416     Объявляет — FString WellFormedMethodDeclWithHints;
417     Если (TryParsingDocStringMethodDecl(MethodDecl, MethodName, WellFormedMethodDeclWithHints))
419       Возвращает WellFormedMethodDeclWithHints
425 Объявляет — const bool bHasKeywords = !!(MethodDef->ml_flags & METH_KEYWORDS);
426 Если (bIsClassMethod)
428   Записывает в MethodDecl значение FString::Printf(TEXT("def %s(cls, *args%s):"), *MethodName, bHasKeywords ? TEXT(", **kwargs") : TEXT(""))
430 Иначе
430   Если (bIsMemberMethod)
432     Записывает в MethodDecl значение FString::Printf(TEXT("def %s(self, *args%s):"), *MethodName, bHasKeywords ? TEXT(", **kwargs") : TEXT(""))
434   Иначе
436     Записывает в MethodDecl значение FString::Printf(TEXT("def %s(*args%s):"), *MethodName, bHasKeywords ? TEXT(", **kwargs") : TEXT(""))
439 Возвращает MethodDecl
```

<a id="sym-317004"></a>

## UE::Python::GenerateMethodDecl::__anon4abbb9bd0102

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 235 · function

```
UE::Python::GenerateMethodDecl::__anon4abbb9bd0102(const FStringView& InMethodDecl, const FStringView& InMethodName, FString& OutMethodDeclWithHints)
```

Лямбда AST · строки 235–404

```
234 Захват лямбды — [bIsClassMethod, bIsMemberMethod]
236 Объявляет — int32 OpenParenthesisPos = InMethodDecl.Find(TEXT("("));
237 Если (OpenParenthesisPos == INDEX_NONE)
239   Возвращает false
242 Объявляет — int32 CloseParenthesisPos = INDEX_NONE;
243 Если (!InMethodDecl.FindLastChar(TEXT(')'), CloseParenthesisPos))
245   Возвращает false
248 Объявляет — FStringView ReturnTypeDelimiter(TEXT("->"));
249 Объявляет — int32 ReturnTypeDelimiterPos = InMethodDecl.Find(ReturnTypeDelimiter, CloseParenthesisPos);
250 Если (ReturnTypeDelimiterPos == INDEX_NONE)
252   Возвращает false
256 Объявляет — int32 BeginReturnTypePos = ReturnTypeDelimiterPos + ReturnTypeDelimiter.Len();
257 Объявляет — FStringView ReturnType = InMethodDecl.SubStr(BeginReturnTypePos, InMethodDecl.Len() - BeginReturnTypePos).TrimStartAndEnd();
258 Если (ReturnType.Len() <= 0)
260   Возвращает false
263 Объявляет — int32 ParamCount = 0;
264 Объявляет — FString Params;
266 Объявляет — bool bClsOrSelfParamFound = false;
269 Объявляет — int32 ParamsLen = CloseParenthesisPos - OpenParenthesisPos;
270 Если (ParamsLen > 1)
272   Объявляет — FStringView AllParamsString = InMethodDecl.SubStr(OpenParenthesisPos + 1, ParamsLen - 1);
274   Объявляет — bool bLastParamReached = false;
275   Объявляет — int32 StartParamPos = 0;
276   Тело цикла — do
280     Объявляет — int BracketCount = 0;
281     Объявляет — int CurrPos = StartParamPos;
282     Объявляет — int EndParamPos = INDEX_NONE;
283     Перебор — for (TCHAR Ch : AllParamsString.SubStr(StartParamPos, AllParamsString.Len() - StartParamPos))
285       Если (Ch == TEXT('['))
287         Операция — ++BracketCount
289       Иначе
289         Если (Ch == TEXT(']'))
291           Операция — --BracketCount
293         Иначе
293           Если (Ch == TEXT(','))
295             Если (BracketCount == 0)
297               Записывает в EndParamPos значение CurrPos
298               Выходит из ближайшего цикла или switch — break;
301       Операция — ++CurrPos
305     Объявляет — FStringView ParamDecl;
307     Если (EndParamPos != INDEX_NONE)
309       Записывает в ParamDecl значение AllParamsString.SubStr(StartParamPos, EndParamPos - StartParamPos)
311     Иначе
313       Записывает в ParamDecl значение AllParamsString.SubStr(StartParamPos, AllParamsString.Len() - StartParamPos)
314       Записывает в bLastParamReached значение true
318     Объявляет — const int32 NameTypeSeparatorPos = ParamDecl.Find(TEXT(":"));
321     Объявляет — bool bIsSelf = ParamDecl.StartsWith(TEXT("self"));
322     Объявляет — bool bIsCls = ParamDecl.StartsWith(TEXT("cls"));
323     Объявляет — bool bParamTypeHinted = NameTypeSeparatorPos != INDEX_NONE;
324     Обновляет bClsOrSelfParamFound операцией |= с bIsSelf || bIsCls
326     Если (!bParamTypeHinted && !bIsSelf && !bIsCls)
328       Возвращает false
331     Объявляет — FStringView ParamName;
332     Объявляет — FStringView ParamTypeAndOptDefaultValue;
333     Если (bParamTypeHinted)
335       Записывает в ParamName значение ParamDecl.SubStr(0, NameTypeSeparatorPos).TrimStartAndEnd()
336       Записывает в ParamTypeAndOptDefaultValue значение ParamDecl.SubStr(NameTypeSeparatorPos + 1, ParamDecl.Len() - NameTypeSeparatorPos).TrimStartAndEnd()
338       Если (ParamName.Len() == 0 || ParamTypeAndOptDefaultValue.Len() == 0)
340         Возвращает false
343     Иначе
345       Записывает в ParamName значение ParamDecl.TrimStartAndEnd()
346       Если (ParamName != TEXT("self") && ParamName != TEXT("cls"))
348         Возвращает false
353     Объявляет — const int32 DefaultValueSeparatorPos = ParamTypeAndOptDefaultValue.Find(TEXT("="));
354     Если (DefaultValueSeparatorPos == INDEX_NONE)
356       Обновляет Params операцией += с PyGenUtil::PythonizeMethodParam(FString(ParamName), FString(ParamTypeAndOptDefaultValue))
358     Иначе
360       Объявляет — FString ParamType(ParamTypeAndOptDefaultValue.SubStr(0, DefaultValueSeparatorPos).TrimStartAndEnd());
361       Объявляет — FString ParamDefaultValue(ParamTypeAndOptDefaultValue.SubStr(DefaultValueSeparatorPos + 1, ParamTypeAndOptDefaultValue.Len() - DefaultValueSeparatorPos).TrimStartAndEnd());
362       Если (ShouldEllipseParamDefaultValue(ParamDefaultValue))
364         Записывает в ParamDefaultValue значение TEXT("...")
366       Обновляет Params операцией += с PyGenUtil::PythonizeMethodParam(FString(ParamName), FString(ParamType), FString(ParamDefaultValue))
369     Если (!bLastParamReached)
371       Обновляет Params операцией += с TEXT(", ")
374     Записывает в StartParamPos значение EndParamPos + 1
375     Операция — ++ParamCount
276   Условие продолжения — (!bLastParamReached)
380 Записывает в OutMethodDeclWithHints значение TEXT("def ")
381 Обновляет OutMethodDeclWithHints операцией += с InMethodName
382 Обновляет OutMethodDeclWithHints операцией += с TEXT("(")
384 Если (bIsClassMethod && !bClsOrSelfParamFound)
386   Обновляет OutMethodDeclWithHints операцией += с FString::Printf(TEXT("cls%s"), ParamCount > 0 ? TEXT(", ") : TEXT(""))
388 Иначе
388   Если (bIsMemberMethod && !bClsOrSelfParamFound)
390     Обновляет OutMethodDeclWithHints операцией += с FString::Printf(TEXT("self%s"), ParamCount > 0 ? TEXT(", ") : TEXT(""))
394 Обновляет OutMethodDeclWithHints операцией += с Params
396 Обновляет OutMethodDeclWithHints операцией += с TEXT(")")
397 Обновляет OutMethodDeclWithHints операцией += с TEXT(" -> ")
398 Обновляет OutMethodDeclWithHints операцией += с ReturnType
399 Обновляет OutMethodDeclWithHints операцией += с TEXT(":")
403 Возвращает true
```

<a id="sym-317005"></a>

## FPyWrapperObjectFactory::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 462 · function

```
FPyWrapperObjectFactory & FPyWrapperObjectFactory::Get()
```

Границы Ctags · строки 462–466

```
464 Объявляет — static FPyWrapperObjectFactory Instance;
465 Возвращает Instance
```

<a id="sym-317006"></a>

## FPyWrapperObjectFactory::FindInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 468 · function

```
FPyWrapperObject * FPyWrapperObjectFactory::FindInstance(UObject * InUnrealInstance) const
```

AST · строки 468–477

```
470 Если (!InUnrealInstance)
472   Возвращает nullptr
475 Объявляет — PyTypeObject* PyType = FPyWrapperTypeRegistry::Get().GetWrappedClassType(InUnrealInstance->GetClass());
476 Возвращает FindInstanceInternal(InUnrealInstance, PyType)
```

<a id="sym-317007"></a>

## FPyWrapperObjectFactory::CreateInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 479 · function

```
FPyWrapperObject * FPyWrapperObjectFactory::CreateInstance(UObject * InUnrealInstance)
```

AST · строки 479–491

```
481 Если (!InUnrealInstance)
483   Возвращает nullptr
486 Объявляет — PyTypeObject* PyType = FPyWrapperTypeRegistry::Get().GetWrappedClassType(InUnrealInstance->GetClass());
487 Возвращает CreateInstanceInternal(InUnrealInstance, PyType, [InUnrealInstance](FPyWrapperObject* InSelf) { return FPyWrapperObject::Init(InSelf, InUnrealInstance); })
```

<a id="sym-317008"></a>

## FPyWrapperObjectFactory::CreateInstance::__anon4abbb9bd0202

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 488 · function

```
FPyWrapperObjectFactory::CreateInstance::__anon4abbb9bd0202(FPyWrapperObject* InSelf)
```

Лямбда AST · строки 488–490

```
487 Захват лямбды — [InUnrealInstance]
489 Возвращает FPyWrapperObject::Init(InSelf, InUnrealInstance)
```

<a id="sym-317009"></a>

## FPyWrapperObjectFactory::CreateInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 493 · function

```
FPyWrapperObject * FPyWrapperObjectFactory::CreateInstance(UClass * InInterfaceClass,UObject * InUnrealInstance)
```

AST · строки 493–505

```
495 Если (!InInterfaceClass || !InUnrealInstance)
497   Возвращает nullptr
500 Объявляет — PyTypeObject* PyType = FPyWrapperTypeRegistry::Get().GetWrappedClassType(InInterfaceClass);
501 Возвращает CreateInstanceInternal(InUnrealInstance, PyType, [InUnrealInstance](FPyWrapperObject* InSelf) { return FPyWrapperObject::Init(InSelf, InUnrealInstance); })
```

<a id="sym-317010"></a>

## FPyWrapperObjectFactory::CreateInstance::__anon4abbb9bd0302

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 502 · function

```
FPyWrapperObjectFactory::CreateInstance::__anon4abbb9bd0302(FPyWrapperObject* InSelf)
```

Лямбда AST · строки 502–504

```
501 Захват лямбды — [InUnrealInstance]
503 Возвращает FPyWrapperObject::Init(InSelf, InUnrealInstance)
```

<a id="sym-317011"></a>

## FPyWrapperStructFactory::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 508 · function

```
FPyWrapperStructFactory & FPyWrapperStructFactory::Get()
```

Границы Ctags · строки 508–512

```
510 Объявляет — static FPyWrapperStructFactory Instance;
511 Возвращает Instance
```

<a id="sym-317012"></a>

## FPyWrapperStructFactory::FindInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 514 · function

```
FPyWrapperStruct * FPyWrapperStructFactory::FindInstance(UScriptStruct * InStruct,void * InUnrealInstance) const
```

AST · строки 514–523

```
516 Если (!InStruct || !InUnrealInstance)
518   Возвращает nullptr
521 Объявляет — PyTypeObject* PyType = FPyWrapperTypeRegistry::Get().GetWrappedStructType(InStruct);
522 Возвращает FindInstanceInternal(InUnrealInstance, PyType)
```

<a id="sym-317013"></a>

## FPyWrapperStructFactory::CreateInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 525 · function

```
FPyWrapperStruct * FPyWrapperStructFactory::CreateInstance(UScriptStruct * InStruct,void * InUnrealInstance,const FPyWrapperOwnerContext & InOwnerContext,const EPyConversionMethod InConversionMethod)
```

AST · строки 525–537

```
527 Если (!InStruct || !InUnrealInstance)
529   Возвращает nullptr
532 Объявляет — PyTypeObject* PyType = FPyWrapperTypeRegistry::Get().GetWrappedStructType(InStruct);
533 Возвращает CreateInstanceInternal(InUnrealInstance, PyType, [InStruct, InUnrealInstance, &InOwnerContext, InConversionMethod](FPyWrapperStruct* InSelf) { return FPyWrapperStruct::Init(InSelf, InOwnerContext, InStruct, InUnrealInstance, InConversionMethod); }, InConversionMethod == EPyConversionMethod::Copy || InConversionMethod == EPyConversionMethod::Steal)
```

<a id="sym-317014"></a>

## FPyWrapperStructFactory::CreateInstance::__anon4abbb9bd0402

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 534 · function

```
FPyWrapperStructFactory::CreateInstance::__anon4abbb9bd0402(FPyWrapperStruct* InSelf)
```

Лямбда AST · строки 534–536

```
533 Захват лямбды — [InStruct, InUnrealInstance, &InOwnerContext, InConversionMethod]
535 Возвращает FPyWrapperStruct::Init(InSelf, InOwnerContext, InStruct, InUnrealInstance, InConversionMethod)
```

<a id="sym-317015"></a>

## FPyWrapperDelegateFactory::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 540 · function

```
FPyWrapperDelegateFactory & FPyWrapperDelegateFactory::Get()
```

Границы Ctags · строки 540–544

```
542 Объявляет — static FPyWrapperDelegateFactory Instance;
543 Возвращает Instance
```

<a id="sym-317016"></a>

## FPyWrapperDelegateFactory::FindInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 546 · function

```
FPyWrapperDelegate * FPyWrapperDelegateFactory::FindInstance(const UFunction * InDelegateSignature,FScriptDelegate * InUnrealInstance) const
```

AST · строки 546–555

```
548 Если (!InDelegateSignature || !InUnrealInstance)
550   Возвращает nullptr
553 Объявляет — PyTypeObject* PyType = FPyWrapperTypeRegistry::Get().GetWrappedDelegateType(InDelegateSignature);
554 Возвращает FindInstanceInternal(InUnrealInstance, PyType)
```

<a id="sym-317017"></a>

## FPyWrapperDelegateFactory::CreateInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 557 · function

```
FPyWrapperDelegate * FPyWrapperDelegateFactory::CreateInstance(const UFunction * InDelegateSignature,FScriptDelegate * InUnrealInstance,const FPyWrapperOwnerContext & InOwnerContext,const EPyConversionMethod InConversionMethod)
```

AST · строки 557–569

```
559 Если (!InDelegateSignature || !InUnrealInstance)
561   Возвращает nullptr
564 Объявляет — PyTypeObject* PyType = FPyWrapperTypeRegistry::Get().GetWrappedDelegateType(InDelegateSignature);
565 Возвращает CreateInstanceInternal(InUnrealInstance, PyType, [InUnrealInstance, &InOwnerContext, InConversionMethod](FPyWrapperDelegate* InSelf) { return FPyWrapperDelegate::Init(InSelf, InOwnerContext, InUnrealInstance, InConversionMethod); }, InConversionMethod == EPyConversionMethod::Copy || InConversionMethod == EPyConversionMethod::Steal)
```

<a id="sym-317018"></a>

## FPyWrapperDelegateFactory::CreateInstance::__anon4abbb9bd0502

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 566 · function

```
FPyWrapperDelegateFactory::CreateInstance::__anon4abbb9bd0502(FPyWrapperDelegate* InSelf)
```

Лямбда AST · строки 566–568

```
565 Захват лямбды — [InUnrealInstance, &InOwnerContext, InConversionMethod]
567 Возвращает FPyWrapperDelegate::Init(InSelf, InOwnerContext, InUnrealInstance, InConversionMethod)
```

<a id="sym-317019"></a>

## FPyWrapperMulticastDelegateFactory::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 572 · function

```
FPyWrapperMulticastDelegateFactory & FPyWrapperMulticastDelegateFactory::Get()
```

Границы Ctags · строки 572–576

```
574 Объявляет — static FPyWrapperMulticastDelegateFactory Instance;
575 Возвращает Instance
```

<a id="sym-317020"></a>

## FPyWrapperMulticastDelegateFactory::FindInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 578 · function

```
FPyWrapperMulticastDelegate * FPyWrapperMulticastDelegateFactory::FindInstance(const UFunction * InDelegateSignature,FMulticastScriptDelegate * InUnrealInstance) const
```

AST · строки 578–587

```
580 Если (!InDelegateSignature || !InUnrealInstance)
582   Возвращает nullptr
585 Объявляет — PyTypeObject* PyType = FPyWrapperTypeRegistry::Get().GetWrappedDelegateType(InDelegateSignature);
586 Возвращает FindInstanceInternal(InUnrealInstance, PyType)
```

<a id="sym-317021"></a>

## FPyWrapperMulticastDelegateFactory::CreateInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 589 · function

```
FPyWrapperMulticastDelegate * FPyWrapperMulticastDelegateFactory::CreateInstance(const UFunction * InDelegateSignature,FMulticastScriptDelegate * InUnrealInstance,const FPyWrapperOwnerContext & InOwnerContext,const EPyConversionMethod InConversionMethod)
```

AST · строки 589–601

```
591 Если (!InDelegateSignature || !InUnrealInstance)
593   Возвращает nullptr
596 Объявляет — PyTypeObject* PyType = FPyWrapperTypeRegistry::Get().GetWrappedDelegateType(InDelegateSignature);
597 Возвращает CreateInstanceInternal(InUnrealInstance, PyType, [InUnrealInstance, &InOwnerContext, InConversionMethod](FPyWrapperMulticastDelegate* InSelf) { return FPyWrapperMulticastDelegate::Init(InSelf, InOwnerContext, InUnrealInstance, InConversionMethod); }, InConversionMethod == EPyConversionMethod::Copy || InConversionMethod == EPyConversionMethod::Steal)
```

<a id="sym-317022"></a>

## FPyWrapperMulticastDelegateFactory::CreateInstance::__anon4abbb9bd0602

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 598 · function

```
FPyWrapperMulticastDelegateFactory::CreateInstance::__anon4abbb9bd0602(FPyWrapperMulticastDelegate* InSelf)
```

Лямбда AST · строки 598–600

```
597 Захват лямбды — [InUnrealInstance, &InOwnerContext, InConversionMethod]
599 Возвращает FPyWrapperMulticastDelegate::Init(InSelf, InOwnerContext, InUnrealInstance, InConversionMethod)
```

<a id="sym-317023"></a>

## FPyWrapperNameFactory::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 604 · function

```
FPyWrapperNameFactory & FPyWrapperNameFactory::Get()
```

Границы Ctags · строки 604–608

```
606 Объявляет — static FPyWrapperNameFactory Instance;
607 Возвращает Instance
```

<a id="sym-317024"></a>

## FPyWrapperNameFactory::FindInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 610 · function

```
FPyWrapperName * FPyWrapperNameFactory::FindInstance(const FName InUnrealInstance) const
```

Возвращает результат FindInstanceInternal с аргументами InUnrealInstance, &PyWrapperNameType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 610–613

```
612 Возвращает FindInstanceInternal(InUnrealInstance, &PyWrapperNameType)
```

<a id="sym-317025"></a>

## FPyWrapperNameFactory::CreateInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 615 · function

```
FPyWrapperName * FPyWrapperNameFactory::CreateInstance(const FName InUnrealInstance)
```

AST · строки 615–621

```
617 Возвращает CreateInstanceInternal(InUnrealInstance, &PyWrapperNameType, [InUnrealInstance](FPyWrapperName* InSelf) { return FPyWrapperName::Init(InSelf, InUnrealInstance); })
```

<a id="sym-317026"></a>

## FPyWrapperNameFactory::CreateInstance::__anon4abbb9bd0702

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 618 · function

```
FPyWrapperNameFactory::CreateInstance::__anon4abbb9bd0702(FPyWrapperName* InSelf)
```

Лямбда AST · строки 618–620

```
617 Захват лямбды — [InUnrealInstance]
619 Возвращает FPyWrapperName::Init(InSelf, InUnrealInstance)
```

<a id="sym-317027"></a>

## FPyWrapperTextFactory::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 624 · function

```
FPyWrapperTextFactory & FPyWrapperTextFactory::Get()
```

Границы Ctags · строки 624–628

```
626 Объявляет — static FPyWrapperTextFactory Instance;
627 Возвращает Instance
```

<a id="sym-317028"></a>

## FPyWrapperTextFactory::FindInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 630 · function

```
FPyWrapperText * FPyWrapperTextFactory::FindInstance(const FText InUnrealInstance) const
```

Возвращает результат FindInstanceInternal с аргументами InUnrealInstance, &PyWrapperTextType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 630–633

```
632 Возвращает FindInstanceInternal(InUnrealInstance, &PyWrapperTextType)
```

<a id="sym-317029"></a>

## FPyWrapperTextFactory::CreateInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 635 · function

```
FPyWrapperText * FPyWrapperTextFactory::CreateInstance(const FText InUnrealInstance)
```

AST · строки 635–641

```
637 Возвращает CreateInstanceInternal(InUnrealInstance, &PyWrapperTextType, [InUnrealInstance](FPyWrapperText* InSelf) { return FPyWrapperText::Init(InSelf, InUnrealInstance); })
```

<a id="sym-317030"></a>

## FPyWrapperTextFactory::CreateInstance::__anon4abbb9bd0802

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 638 · function

```
FPyWrapperTextFactory::CreateInstance::__anon4abbb9bd0802(FPyWrapperText* InSelf)
```

Лямбда AST · строки 638–640

```
637 Захват лямбды — [InUnrealInstance]
639 Возвращает FPyWrapperText::Init(InSelf, InUnrealInstance)
```

<a id="sym-317031"></a>

## FPyWrapperArrayFactory::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 644 · function

```
FPyWrapperArrayFactory & FPyWrapperArrayFactory::Get()
```

Границы Ctags · строки 644–648

```
646 Объявляет — static FPyWrapperArrayFactory Instance;
647 Возвращает Instance
```

<a id="sym-317032"></a>

## FPyWrapperArrayFactory::FindInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 650 · function

```
FPyWrapperArray * FPyWrapperArrayFactory::FindInstance(void * InUnrealInstance) const
```

AST · строки 650–658

```
652 Если (!InUnrealInstance)
654   Возвращает nullptr
657 Возвращает FindInstanceInternal(InUnrealInstance, &PyWrapperArrayType)
```

<a id="sym-317033"></a>

## FPyWrapperArrayFactory::CreateInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 660 · function

```
FPyWrapperArray * FPyWrapperArrayFactory::CreateInstance(void * InUnrealInstance,const FArrayProperty * InProp,const FPyWrapperOwnerContext & InOwnerContext,const EPyConversionMethod InConversionMethod)
```

AST · строки 660–671

```
662 Если (!InUnrealInstance)
664   Возвращает nullptr
667 Возвращает CreateInstanceInternal(InUnrealInstance, &PyWrapperArrayType, [InUnrealInstance, InProp, &InOwnerContext, InConversionMethod](FPyWrapperArray* InSelf) { return FPyWrapperArray::Init(InSelf, InOwnerContext, InProp, InUnrealInstance, InConversionMethod); }, InConversionMethod == EPyConversionMethod::Copy || InConversionMethod == EPyConversionMethod::Steal)
```

<a id="sym-317034"></a>

## FPyWrapperArrayFactory::CreateInstance::__anon4abbb9bd0902

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 668 · function

```
FPyWrapperArrayFactory::CreateInstance::__anon4abbb9bd0902(FPyWrapperArray* InSelf)
```

Лямбда AST · строки 668–670

```
667 Захват лямбды — [InUnrealInstance, InProp, &InOwnerContext, InConversionMethod]
669 Возвращает FPyWrapperArray::Init(InSelf, InOwnerContext, InProp, InUnrealInstance, InConversionMethod)
```

<a id="sym-317035"></a>

## FPyWrapperFixedArrayFactory::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 674 · function

```
FPyWrapperFixedArrayFactory & FPyWrapperFixedArrayFactory::Get()
```

Границы Ctags · строки 674–678

```
676 Объявляет — static FPyWrapperFixedArrayFactory Instance;
677 Возвращает Instance
```

<a id="sym-317036"></a>

## FPyWrapperFixedArrayFactory::FindInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 680 · function

```
FPyWrapperFixedArray * FPyWrapperFixedArrayFactory::FindInstance(void * InUnrealInstance) const
```

AST · строки 680–688

```
682 Если (!InUnrealInstance)
684   Возвращает nullptr
687 Возвращает FindInstanceInternal(InUnrealInstance, &PyWrapperFixedArrayType)
```

<a id="sym-317037"></a>

## FPyWrapperFixedArrayFactory::CreateInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 690 · function

```
FPyWrapperFixedArray * FPyWrapperFixedArrayFactory::CreateInstance(void * InUnrealInstance,const FProperty * InProp,const FPyWrapperOwnerContext & InOwnerContext,const EPyConversionMethod InConversionMethod)
```

AST · строки 690–701

```
692 Если (!InUnrealInstance)
694   Возвращает nullptr
697 Возвращает CreateInstanceInternal(InUnrealInstance, &PyWrapperFixedArrayType, [InUnrealInstance, InProp, &InOwnerContext, InConversionMethod](FPyWrapperFixedArray* InSelf) { return FPyWrapperFixedArray::Init(InSelf, InOwnerContext, InProp, InUnrealInstance, InConversionMethod); }, InConversionMethod == EPyConversionMethod::Copy || InConversionMethod == EPyConversionMethod::Steal)
```

<a id="sym-317038"></a>

## FPyWrapperFixedArrayFactory::CreateInstance::__anon4abbb9bd0a02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 698 · function

```
FPyWrapperFixedArrayFactory::CreateInstance::__anon4abbb9bd0a02(FPyWrapperFixedArray* InSelf)
```

Лямбда AST · строки 698–700

```
697 Захват лямбды — [InUnrealInstance, InProp, &InOwnerContext, InConversionMethod]
699 Возвращает FPyWrapperFixedArray::Init(InSelf, InOwnerContext, InProp, InUnrealInstance, InConversionMethod)
```

<a id="sym-317039"></a>

## FPyWrapperSetFactory::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 704 · function

```
FPyWrapperSetFactory & FPyWrapperSetFactory::Get()
```

Границы Ctags · строки 704–708

```
706 Объявляет — static FPyWrapperSetFactory Instance;
707 Возвращает Instance
```

<a id="sym-317040"></a>

## FPyWrapperSetFactory::FindInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 710 · function

```
FPyWrapperSet * FPyWrapperSetFactory::FindInstance(void * InUnrealInstance) const
```

AST · строки 710–718

```
712 Если (!InUnrealInstance)
714   Возвращает nullptr
717 Возвращает FindInstanceInternal(InUnrealInstance, &PyWrapperSetType)
```

<a id="sym-317041"></a>

## FPyWrapperSetFactory::CreateInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 720 · function

```
FPyWrapperSet * FPyWrapperSetFactory::CreateInstance(void * InUnrealInstance,const FSetProperty * InProp,const FPyWrapperOwnerContext & InOwnerContext,const EPyConversionMethod InConversionMethod)
```

AST · строки 720–731

```
722 Если (!InUnrealInstance)
724   Возвращает nullptr
727 Возвращает CreateInstanceInternal(InUnrealInstance, &PyWrapperSetType, [InUnrealInstance, InProp, &InOwnerContext, InConversionMethod](FPyWrapperSet* InSelf) { return FPyWrapperSet::Init(InSelf, InOwnerContext, InProp, InUnrealInstance, InConversionMethod); }, InConversionMethod == EPyConversionMethod::Copy || InConversionMethod == EPyConversionMethod::Steal)
```

<a id="sym-317042"></a>

## FPyWrapperSetFactory::CreateInstance::__anon4abbb9bd0b02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 728 · function

```
FPyWrapperSetFactory::CreateInstance::__anon4abbb9bd0b02(FPyWrapperSet* InSelf)
```

Лямбда AST · строки 728–730

```
727 Захват лямбды — [InUnrealInstance, InProp, &InOwnerContext, InConversionMethod]
729 Возвращает FPyWrapperSet::Init(InSelf, InOwnerContext, InProp, InUnrealInstance, InConversionMethod)
```

<a id="sym-317043"></a>

## FPyWrapperMapFactory::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 734 · function

```
FPyWrapperMapFactory & FPyWrapperMapFactory::Get()
```

Границы Ctags · строки 734–738

```
736 Объявляет — static FPyWrapperMapFactory Instance;
737 Возвращает Instance
```

<a id="sym-317044"></a>

## FPyWrapperMapFactory::FindInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 740 · function

```
FPyWrapperMap * FPyWrapperMapFactory::FindInstance(void * InUnrealInstance) const
```

AST · строки 740–748

```
742 Если (!InUnrealInstance)
744   Возвращает nullptr
747 Возвращает FindInstanceInternal(InUnrealInstance, &PyWrapperMapType)
```

<a id="sym-317045"></a>

## FPyWrapperMapFactory::CreateInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 750 · function

```
FPyWrapperMap * FPyWrapperMapFactory::CreateInstance(void * InUnrealInstance,const FMapProperty * InProp,const FPyWrapperOwnerContext & InOwnerContext,const EPyConversionMethod InConversionMethod)
```

AST · строки 750–761

```
752 Если (!InUnrealInstance)
754   Возвращает nullptr
757 Возвращает CreateInstanceInternal(InUnrealInstance, &PyWrapperMapType, [InUnrealInstance, InProp, &InOwnerContext, InConversionMethod](FPyWrapperMap* InSelf) { return FPyWrapperMap::Init(InSelf, InOwnerContext, InProp, InUnrealInstance, InConversionMethod); }, InConversionMethod == EPyConversionMethod::Copy || InConversionMethod == EPyConversionMethod::Steal)
```

<a id="sym-317046"></a>

## FPyWrapperMapFactory::CreateInstance::__anon4abbb9bd0c02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 758 · function

```
FPyWrapperMapFactory::CreateInstance::__anon4abbb9bd0c02(FPyWrapperMap* InSelf)
```

Лямбда AST · строки 758–760

```
757 Захват лямбды — [InUnrealInstance, InProp, &InOwnerContext, InConversionMethod]
759 Возвращает FPyWrapperMap::Init(InSelf, InOwnerContext, InProp, InUnrealInstance, InConversionMethod)
```

<a id="sym-317047"></a>

## FPyWrapperFieldPathFactory::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 763 · function

```
FPyWrapperFieldPathFactory & FPyWrapperFieldPathFactory::Get()
```

Границы Ctags · строки 763–767

```
765 Объявляет — static FPyWrapperFieldPathFactory Instance;
766 Возвращает Instance
```

<a id="sym-317048"></a>

## FPyWrapperFieldPathFactory::FindInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 769 · function

```
FPyWrapperFieldPath * FPyWrapperFieldPathFactory::FindInstance(FFieldPath InUnrealInstance) const
```

Возвращает результат FindInstanceInternal с аргументами InUnrealInstance, &PyWrapperFieldPathType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 769–772

```
771 Возвращает FindInstanceInternal(InUnrealInstance, &PyWrapperFieldPathType)
```

<a id="sym-317049"></a>

## FPyWrapperFieldPathFactory::CreateInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 774 · function

```
FPyWrapperFieldPath * FPyWrapperFieldPathFactory::CreateInstance(FFieldPath InUnrealInstance)
```

AST · строки 774–780

```
776 Возвращает CreateInstanceInternal(InUnrealInstance, &PyWrapperFieldPathType, [InUnrealInstance](FPyWrapperFieldPath* InSelf) { return FPyWrapperFieldPath::Init(InSelf, InUnrealInstance); })
```

<a id="sym-317050"></a>

## FPyWrapperFieldPathFactory::CreateInstance::__anon4abbb9bd0d02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 777 · function

```
FPyWrapperFieldPathFactory::CreateInstance::__anon4abbb9bd0d02(FPyWrapperFieldPath* InSelf)
```

Лямбда AST · строки 777–779

```
776 Захват лямбды — [InUnrealInstance]
778 Возвращает FPyWrapperFieldPath::Init(InSelf, InUnrealInstance)
```

<a id="sym-317051"></a>

## FPyWrapperTypeReinstancer::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 782 · function

```
FPyWrapperTypeReinstancer & FPyWrapperTypeReinstancer::Get()
```

Границы Ctags · строки 782–786

```
784 Объявляет — static FPyWrapperTypeReinstancer Instance;
785 Возвращает Instance
```

<a id="sym-317052"></a>

## FPyWrapperTypeReinstancer::AddPendingClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 788 · function

```
void FPyWrapperTypeReinstancer::AddPendingClass(UPythonGeneratedClass * OldClass,UPythonGeneratedClass * NewClass)
```

Передаёт управление ClassesToReinstance.Emplace с аргументами OldClass, NewClass. Сам вызов записан как отдельная инструкция.

AST · строки 788–791

```
790 Вызывает ClassesToReinstance.Emplace(OldClass, NewClass)
```

<a id="sym-317053"></a>

## FPyWrapperTypeReinstancer::AddPendingStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 793 · function

```
void FPyWrapperTypeReinstancer::AddPendingStruct(UPythonGeneratedStruct * OldStruct,UPythonGeneratedStruct * NewStruct)
```

Передаёт управление StructsToReinstance.Emplace с аргументами OldStruct, NewStruct. Сам вызов записан как отдельная инструкция.

AST · строки 793–796

```
795 Вызывает StructsToReinstance.Emplace(OldStruct, NewStruct)
```

<a id="sym-317054"></a>

## FPyWrapperTypeReinstancer::ProcessPending

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 798 · function

```
void FPyWrapperTypeReinstancer::ProcessPending()
```

AST · строки 798–855

```
800 Если (ClassesToReinstance.Num() > 0 || StructsToReinstance.Num() > 0)
802   Объявляет — TUniquePtr<FReload> Reload = MakeUnique<FReload>(EActiveReloadType::Reinstancing, TEXT(""), *GLog);
804   Перебор — for (const TTuple<TObjectPtr<UPythonGeneratedClass>, TObjectPtr<UPythonGeneratedClass>>& ClassToReinstancePair : ClassesToReinstance)
806     Если (ClassToReinstancePair.Key && ClassToReinstancePair.Value)
809       Объявляет — UPythonGeneratedClass* NewClass = ClassToReinstancePair.Value;
810       Цикл с условием — while (NewClass && NewClass->HasAnyClassFlags(CLASS_NewerVersionExists))
814         Записывает в NewClass значение ClassesToReinstance.FindRef(NewClass)
815         Вызывает ensureAlways(NewClass)
818       Если (NewClass)
821         Вызывает Reload->NotifyChange(NewClass, ClassToReinstancePair.Key)
823       Иначе
828         Вызывает ClassToReinstancePair.Key->DestroyChildPropertiesAndResetPropertyLinks()
834   Перебор — for (const TTuple<TObjectPtr<UPythonGeneratedStruct>, TObjectPtr<UPythonGeneratedStruct>>& StructToReinstancePair : StructsToReinstance)
836     Если (StructToReinstancePair.Key && StructToReinstancePair.Value)
839       Вызывает Reload->NotifyChange(StructToReinstancePair.Value, StructToReinstancePair.Key)
843   Вызывает Reload->Reinstance()
845   Вызывает ClassesToReinstance.Reset()
846   Вызывает StructsToReinstance.Reset()
850   Если (!IsAsyncLoading())
852     Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
```

<a id="sym-317055"></a>

## FPyWrapperTypeReinstancer::Shutdown

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 857 · function

```
void FPyWrapperTypeReinstancer::Shutdown()
```

AST · строки 857–861

```
859 Вызывает ClassesToReinstance.Empty()
860 Вызывает StructsToReinstance.Empty()
```

<a id="sym-317056"></a>

## FPyWrapperTypeReinstancer::AddReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 863 · function

```
void FPyWrapperTypeReinstancer::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 863–867

```
865 Вызывает InCollector.AddReferencedObjects(ClassesToReinstance)
866 Вызывает InCollector.AddReferencedObjects(StructsToReinstance)
```

<a id="sym-317057"></a>

## FPyWrapperTypeReinstancer::GetReferencerName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 869 · function

```
FString FPyWrapperTypeReinstancer::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FPyWrapperTypeReinstancer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 869–872

```
871 Возвращает TEXT("FPyWrapperTypeReinstancer")
```

<a id="sym-317058"></a>

## FPyWrapperTypeRegistry::FPyWrapperTypeRegistry

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 875 · function

```
FPyWrapperTypeRegistry::FPyWrapperTypeRegistry()
```

AST · строки 875–890

```
876 Инициализирует — : bCanRegisterInlineStructFactories(true)
879 Вызывает FCoreDelegates::GetOnPostEngineInit().AddLambda([this]() { UnresolvedMakeFuncs.ForEach([](const TPair<FString, TSharedPtr<FPyWrapperStructMetaData>>& UnresolvedMakePair) { REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Struct '%s' is marked as '%s' but the function '%s' could not be found."), *UnresolvedMakePair.Value->Struct->GetPathName(), *PyGenUtil::HasNativeMakeMetaDataKey.ToString(), *UnresolvedMakePair.Key); }); UnresolvedBreakFuncs.ForEach([](const TPair<FString, TSharedPtr<FPyWrapperStructMetaData>>& UnresolvedBreakPair) { REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Struct '%s' is marked as '%s' but the function '%s' could not be found."), *UnresolvedBreakPair.Value->Struct->GetPathName(), *PyGenUtil::HasNativeBreakMetaDataKey.ToString(), *UnresolvedBreakPair.Key); }); })
```

<a id="sym-317059"></a>

## FPyWrapperTypeRegistry::FPyWrapperTypeRegistry::__anon4abbb9bd0e02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 880 · function

```
FPyWrapperTypeRegistry::FPyWrapperTypeRegistry::__anon4abbb9bd0e02()
```

Лямбда AST · строки 880–889

```
879 Захват лямбды — [this]
881 Вызывает UnresolvedMakeFuncs.ForEach([](const TPair<FString, TSharedPtr<FPyWrapperStructMetaData>>& UnresolvedMakePair) { REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Struct '%s' is marked as '%s' but the function '%s' could not be found."), *UnresolvedMakePair.Value->Struct->GetPathName(), *PyGenUtil::HasNativeMakeMetaDataKey.ToString(), *UnresolvedMakePair.Key); })
885 Вызывает UnresolvedBreakFuncs.ForEach([](const TPair<FString, TSharedPtr<FPyWrapperStructMetaData>>& UnresolvedBreakPair) { REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Struct '%s' is marked as '%s' but the function '%s' could not be found."), *UnresolvedBreakPair.Value->Struct->GetPathName(), *PyGenUtil::HasNativeBreakMetaDataKey.ToString(), *UnresolvedBreakPair.Key); })
```

<a id="sym-317060"></a>

## FPyWrapperTypeRegistry::FPyWrapperTypeRegistry::__anon4abbb9bd0e02::__anon4abbb9bd0f02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 882 · function

```
FPyWrapperTypeRegistry::FPyWrapperTypeRegistry::__anon4abbb9bd0e02::__anon4abbb9bd0f02(const TPair<FString, TSharedPtr<FPyWrapperStructMetaData>>& UnresolvedMakePair)
```

Лямбда AST · строки 882–884

```
881 Захват лямбды — []
883 Вызывает REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Struct '%s' is marked as '%s' but the function '%s' could not be found."), *UnresolvedMakePair.Value->Struct->GetPathName(), *PyGenUtil::HasNativeMakeMetaDataKey.ToString(), *UnresolvedMakePair.Key)
```

<a id="sym-317061"></a>

## FPyWrapperTypeRegistry::FPyWrapperTypeRegistry::__anon4abbb9bd0e02::__anon4abbb9bd1002

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 886 · function

```
FPyWrapperTypeRegistry::FPyWrapperTypeRegistry::__anon4abbb9bd0e02::__anon4abbb9bd1002(const TPair<FString, TSharedPtr<FPyWrapperStructMetaData>>& UnresolvedBreakPair)
```

Лямбда AST · строки 886–888

```
885 Захват лямбды — []
887 Вызывает REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Struct '%s' is marked as '%s' but the function '%s' could not be found."), *UnresolvedBreakPair.Value->Struct->GetPathName(), *PyGenUtil::HasNativeBreakMetaDataKey.ToString(), *UnresolvedBreakPair.Key)
```

<a id="sym-317062"></a>

## FPyWrapperTypeRegistry::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 892 · function

```
FPyWrapperTypeRegistry & FPyWrapperTypeRegistry::Get()
```

Границы Ctags · строки 892–896

```
894 Объявляет — static FPyWrapperTypeRegistry Instance;
895 Возвращает Instance
```

<a id="sym-317063"></a>

## FPyWrapperTypeRegistry::AddReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 898 · function

```
void FPyWrapperTypeRegistry::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 898–915

```
900 Объявляет — auto AddTypeReferencedObjects = [&InCollector](const auto& PythonWrappedTypes) { PythonWrappedTypes.ForEach([&InCollector](const auto& PythonWrappedTypePair) { if (FPyWrapperBaseMetaData* PythonWrappedTypeMetaData = FPyWrapperBaseMetaData::GetMetaData(PythonWrappedTypePair.Value)) { PythonWrappedTypeMetaData->AddTypeReferencedObjects(InCollector); } }); };
911 Вызывает AddTypeReferencedObjects(PythonWrappedClasses)
912 Вызывает AddTypeReferencedObjects(PythonWrappedStructs)
913 Вызывает AddTypeReferencedObjects(PythonWrappedEnums)
914 Вызывает AddTypeReferencedObjects(PythonWrappedDelegates)
```

<a id="sym-317064"></a>

## FPyWrapperTypeRegistry::AddReferencedObjects::__anon4abbb9bd1102

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 901 · function

```
FPyWrapperTypeRegistry::AddReferencedObjects::__anon4abbb9bd1102(const auto& PythonWrappedTypes)
```

Лямбда AST · строки 901–909

```
900 Захват лямбды — [&InCollector]
902 Вызывает PythonWrappedTypes.ForEach([&InCollector](const auto& PythonWrappedTypePair) { if (FPyWrapperBaseMetaData* PythonWrappedTypeMetaData = FPyWrapperBaseMetaData::GetMetaData(PythonWrappedTypePair.Value)) { PythonWrappedTypeMetaData->AddTypeReferencedObjects(InCollector); } })
```

<a id="sym-317065"></a>

## FPyWrapperTypeRegistry::AddReferencedObjects::__anon4abbb9bd1102::__anon4abbb9bd1202

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 903 · function

```
FPyWrapperTypeRegistry::AddReferencedObjects::__anon4abbb9bd1102::__anon4abbb9bd1202(const auto& PythonWrappedTypePair)
```

Лямбда AST · строки 903–908

```
902 Захват лямбды — [&InCollector]
904 Если (FPyWrapperBaseMetaData* PythonWrappedTypeMetaData = FPyWrapperBaseMetaData::GetMetaData(PythonWrappedTypePair.Value))
906   Вызывает PythonWrappedTypeMetaData->AddTypeReferencedObjects(InCollector)
```

<a id="sym-317066"></a>

## FPyWrapperTypeRegistry::GetReferencerName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 917 · function

```
FString FPyWrapperTypeRegistry::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FPyWrapperTypeRegistry". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 917–920

```
919 Возвращает TEXT("FPyWrapperTypeRegistry")
```

<a id="sym-317067"></a>

## FPyWrapperTypeRegistry::RegisterNativePythonModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 922 · function

```
void FPyWrapperTypeRegistry::RegisterNativePythonModule(PyGenUtil::FNativePythonModule && NativePythonModule)
```

AST · строки 922–925

```
924 Вызывает NativePythonModules.Add(MoveTemp(NativePythonModule))
```

<a id="sym-317068"></a>

## FPyWrapperTypeRegistry::RegisterInlineStructFactory

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 927 · function

```
void FPyWrapperTypeRegistry::RegisterInlineStructFactory(const TSharedRef<const IPyWrapperInlineStructFactory> & InFactory)
```

AST · строки 927–931

```
929 Вызывает check(bCanRegisterInlineStructFactories.load(std::memory_order_relaxed))
930 Вызывает InlineStructFactories.Add(InFactory->GetStructName(), InFactory)
```

<a id="sym-317069"></a>

## FPyWrapperTypeRegistry::GetInlineStructFactory

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 933 · function

```
const IPyWrapperInlineStructFactory * FPyWrapperTypeRegistry::GetInlineStructFactory(const FTopLevelAssetPath & StructName) const
```

AST · строки 933–936

```
935 Возвращает InlineStructFactories.FindRef(StructName).Get()
```

<a id="sym-317070"></a>

## FPyWrapperTypeRegistry::GenerateWrappedTypes

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 938 · function

```
void FPyWrapperTypeRegistry::GenerateWrappedTypes(bool bAllowMultithreadedGeneration)
```

AST с фрагментами · строки 938–1071

```
940 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPyWrapperTypeRegistry::GenerateWrappedTypes)
942 Объявляет — FGeneratedWrappedTypeReferences GeneratedWrappedTypeReferences;
943 Объявляет — TSet<FName> DirtyModules;
945 Объявляет — double GenerateDuration = 0.0;
947 Объявляет — FScopedDurationTimer GenerateDurationTimer(GenerateDuration);
951 Объявляет — TArray<UObject*> ObjectsToProcess;
952 Вызывает GetObjectsOfClass(UField::StaticClass(), ObjectsToProcess)
954 Объявляет — FScopedSlowTask SlowTask(ObjectsToProcess.Num(), LOCTEXT("GeneratingPythonTypes", "Generating Python Types..."));
955 Записывает в SlowTask.Visibility значение ESlowTaskVisibility::Important
957 Ветка препроцессора — #if USING_INSTRUMENTATION
958   Объявляет — bool bRaceDetectionActivated = false;
959   Если (UE::Python::Private::GPythonWrapperGenerationRaceDetector)
961     Вызывает UE::Sanitizer::RaceDetector::ToggleRaceDetection(true)
962     Записывает в bRaceDetectionActivated значение true
964   Операция — ON_SCOPE_EXIT { if (bRaceDetectionActivated) { UE::Sanitizer::RaceDetector::ToggleRaceDetection(false); } }
974 Объявляет — PyThreadState* ThreadState = PyEval_SaveThread();
976 Объявляет — UE::FMutex Mutex;
977 Объявляет — std::atomic<int32> SharedIndex = 0;
978 Объявляет — std::atomic<int32> NumActiveWorkers = 0;
980 Объявляет — const uint32 NumWorkers = LowLevelTasks::FScheduler::Get().GetNumWorkers();
981 Объявляет — const bool bIsMultithreadedGenerationAllowed = !UE::Python::Private::GPythonForceWrapperGenerationOnSingleThread && bAllowMultithreadedGeneration;
982 Объявляет — const bool bIsMultithreaded = bIsMultithreadedGenerationAllowed && NumWorkers > 0;
983 Объявляет — TGuardValue GuardIsInMultithreadedGeneration(UE::Python::Private::GIsInMultithreadedGeneration, bIsMultithreadedGenerationAllowed);
985 Объявляет — PyGenUtil::FMultithreadedGenerationContext MultithreadedGenerationContext;
987 Объявляет — auto Worker = [this, &Mutex, &SharedIndex, &ObjectsToProcess, &DirtyModules, &bIsMultithreaded, &MultithreadedGenerationContext, &NumActiveWorkers]() { NumActiveWorkers++; TSet<FName> LocalDirtyModules; FGeneratedWrappedTypeReferences LocalGeneratedWrappedTypeReferences; while (true) { int32 Index = SharedIndex.fetch_add(1, std::memory_order_relaxed); if (Index >= ObjectsToProcess.Num()) { break; } UObject* Object = ObjectsToProcess[Index]; FNameBuilder ObjectPackageName; Object->GetPackage()->GetFName().ToString(ObjectPackageName); if (FPackageName::IsScriptPackage(ObjectPackageName.ToView())) { GenerateWrappedTypeForObject(Object, LocalGeneratedWrappedTypeReferences, LocalDirtyModules); } if (IsInGameThread()) { MultithreadedGenerationContext.ExecuteGameThreadTasks(); } } GenerateWrappedTypesForReferences(LocalGeneratedWrappedTypeReferences, LocalDirtyModules); NumActiveWorkers--; if (!IsInGameThread()) { // Wake up the game thread PyGenUtil::FMultithreadedGenerationContext::EnqueueGameThreadTask([]() {}); } UE::TUniqueLock ScopeLock(Mutex); DirtyModules.Append(LocalDirtyModules); };
1032 Если (bIsMultithreaded)
1034   Объявляет — UE::Tasks::FTask WorkerTask = UE::Tasks::Launch( TEXT("GeneratingPythonTypesWorker"), [&NumWorkers, &Worker]() { ParallelFor( FMath::Clamp(NumWorkers, 1u, 24u /* No more gains past a certain point because of highly contended PyGIL. */), [&Worker](int32) { Worker(); }, EParallelForFlags::Unbalanced ); } );
1051   Цикл с условием — while (SharedIndex.load(std::memory_order_relaxed) < ObjectsToProcess.Num() || NumActiveWorkers.load(std::memory_order_acquire) != 0)
1053     Вызывает MultithreadedGenerationContext.ExecuteGameThreadTasksAndWait()
1056   Вызывает WorkerTask.Wait()
1058 Иначе
1060   Вызывает Worker()
1063 Вызывает PyEval_RestoreThread(ThreadState)
1065 Вызывает MultithreadedGenerationContext.ExecuteGameThreadTasks()
1068 Вызывает NotifyModulesDirtied(DirtyModules)
1070 Вызывает UE_LOGF(LogPython, Verbose, "Took %f seconds to generate and initialize Python wrapped types for the initial load.", GenerateDuration)
```

<a id="sym-317071"></a>

## FPyWrapperTypeRegistry::GenerateWrappedTypes::__anon4abbb9bd1302

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 989 · function

```
FPyWrapperTypeRegistry::GenerateWrappedTypes::__anon4abbb9bd1302()
```

Лямбда AST · строки 989–1030

```
988 Захват лямбды — [this, &Mutex, &SharedIndex, &ObjectsToProcess, &DirtyModules, &bIsMultithreaded, &MultithreadedGenerationContext, &NumActiveWorkers]
990 Операция — NumActiveWorkers++
992 Объявляет — TSet<FName> LocalDirtyModules;
993 Объявляет — FGeneratedWrappedTypeReferences LocalGeneratedWrappedTypeReferences;
995 Цикл с условием — while (true)
997   Объявляет — int32 Index = SharedIndex.fetch_add(1, std::memory_order_relaxed);
998   Если (Index >= ObjectsToProcess.Num())
1000     Выходит из ближайшего цикла или switch — break;
1003   Объявляет — UObject* Object = ObjectsToProcess[Index];
1005   Объявляет — FNameBuilder ObjectPackageName;
1006   Вызывает Object->GetPackage()->GetFName().ToString(ObjectPackageName)
1007   Если (FPackageName::IsScriptPackage(ObjectPackageName.ToView()))
1009     Вызывает GenerateWrappedTypeForObject(Object, LocalGeneratedWrappedTypeReferences, LocalDirtyModules)
1012   Если (IsInGameThread())
1014     Вызывает MultithreadedGenerationContext.ExecuteGameThreadTasks()
1018 Вызывает GenerateWrappedTypesForReferences(LocalGeneratedWrappedTypeReferences, LocalDirtyModules)
1020 Операция — NumActiveWorkers--
1022 Если (!IsInGameThread())
1025   Вызывает PyGenUtil::FMultithreadedGenerationContext::EnqueueGameThreadTask([]() {})
1028 Объявляет — UE::TUniqueLock ScopeLock(Mutex);
1029 Вызывает DirtyModules.Append(LocalDirtyModules)
```

<a id="sym-317072"></a>

## FPyWrapperTypeRegistry::GenerateWrappedTypes::__anon4abbb9bd1302::__anon4abbb9bd1402

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 1025 · function

```
FPyWrapperTypeRegistry::GenerateWrappedTypes::__anon4abbb9bd1302::__anon4abbb9bd1402()
```

Лямбда AST · строки 1025–1025

```
1025 Захват лямбды — []
1025 Пустое тело функции.
```

<a id="sym-317073"></a>

## FPyWrapperTypeRegistry::GenerateWrappedTypes::__anon4abbb9bd1502

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 1038 · function

```
FPyWrapperTypeRegistry::GenerateWrappedTypes::__anon4abbb9bd1502()
```

Лямбда AST · строки 1038–1047

```
1037 Захват лямбды — [&NumWorkers, &Worker]
1039 Вызывает ParallelFor( FMath::Clamp(NumWorkers, 1u, 24u /* No more gains past a certain point because of highly contended PyGIL. */), [&Worker](int32) { Worker(); }, EParallelForFlags::Unbalanced )
```

<a id="sym-317074"></a>

## FPyWrapperTypeRegistry::GenerateWrappedTypes::__anon4abbb9bd1502::__anon4abbb9bd1602

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 1042 · function

```
FPyWrapperTypeRegistry::GenerateWrappedTypes::__anon4abbb9bd1502::__anon4abbb9bd1602(int32)
```

Лямбда AST · строки 1042–1044

```
1041 Захват лямбды — [&Worker]
1043 Вызывает Worker()
```

<a id="sym-317075"></a>

## FPyWrapperTypeRegistry::GenerateWrappedTypesForModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 1073 · function

```
void FPyWrapperTypeRegistry::GenerateWrappedTypesForModule(const FName ModuleName)
```

AST с фрагментами · строки 1073–1138

```
1075 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPyWrapperTypeRegistry::GenerateWrappedTypesForModule)
1077 Объявляет — UPackage* const ModulePackage = FindPackage(nullptr, *(FString("/Script/") + ModuleName.ToString()));
1078 Если (!ModulePackage)
1080   Завершает вызов без значения
1083 Объявляет — FGeneratedWrappedTypeReferences GeneratedWrappedTypeReferences;
1084 Объявляет — TSet<FName> DirtyModules;
1086 Объявляет — double GenerateDuration = 0.0;
1088 Объявляет — FScopedDurationTimer GenerateDurationTimer(GenerateDuration);
1092 Объявляет — TArray<UObject*> ObjectsToProcess;
1093 Вызывает GetObjectsWithPackage(ModulePackage, ObjectsToProcess)
1095 Объявляет — FScopedSlowTask SlowTask(ObjectsToProcess.Num(), FText::Format(LOCTEXT("GeneratingPythonTypesForModule", "Generating Python Types for {0}..."), FText::FromName(ModuleName)));
1096 Если (ObjectsToProcess.Num() > 1000)
1098   Записывает в SlowTask.Visibility значение ESlowTaskVisibility::Important
1101 Перебор — for (UObject* ObjectToProcess : ObjectsToProcess)
1103   Вызывает SlowTask.EnterProgressFrame()
1105   Вызывает GenerateWrappedTypeForObject(ObjectToProcess, GeneratedWrappedTypeReferences, DirtyModules)
1108 Вызывает GenerateWrappedTypesForReferences(GeneratedWrappedTypeReferences, DirtyModules)
1113 Вызывает UnresolvedMakeFuncs.RemoveIf([](TPair<FString, TSharedPtr<FPyWrapperStructMetaData>>& Pair) { if (UFunction* MakeFunc = FindObject<UFunction>(nullptr, *Pair.Key, EFindObjectFlags::ExactClass)) { UE::Python::SetMakeFunction(*Pair.Value, MakeFunc); return true; // Remove } return false; })
1124 Вызывает UnresolvedBreakFuncs.RemoveIf([](TPair<FString, TSharedPtr<FPyWrapperStructMetaData>>& Pair) { if (UFunction* BreakFunc = FindObject<UFunction>(nullptr, *Pair.Key, EFindObjectFlags::ExactClass)) { UE::Python::SetBreakFunction(*Pair.Value, BreakFunc); return true; // Remove } return false; })
1135 Вызывает NotifyModulesDirtied(DirtyModules)
1137 Вызывает UE_LOGF(LogPython, Verbose, "Took %f seconds to generate and initialize Python wrapped types for '%ls'.", GenerateDuration, *ModuleName.ToString())
```

<a id="sym-317076"></a>

## FPyWrapperTypeRegistry::GenerateWrappedTypesForModule::__anon4abbb9bd1702

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 1114 · function

```
FPyWrapperTypeRegistry::GenerateWrappedTypesForModule::__anon4abbb9bd1702(TPair<FString, TSharedPtr<FPyWrapperStructMetaData>>& Pair)
```

Лямбда AST · строки 1114–1122

```
1113 Захват лямбды — []
1115 Если (UFunction* MakeFunc = FindObject<UFunction>(nullptr, *Pair.Key, EFindObjectFlags::ExactClass))
1117   Вызывает UE::Python::SetMakeFunction(*Pair.Value, MakeFunc)
1118   Возвращает true
1121 Возвращает false
```

<a id="sym-317077"></a>

## FPyWrapperTypeRegistry::GenerateWrappedTypesForModule::__anon4abbb9bd1802

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 1125 · function

```
FPyWrapperTypeRegistry::GenerateWrappedTypesForModule::__anon4abbb9bd1802(TPair<FString, TSharedPtr<FPyWrapperStructMetaData>>& Pair)
```

Лямбда AST · строки 1125–1133

```
1124 Захват лямбды — []
1126 Если (UFunction* BreakFunc = FindObject<UFunction>(nullptr, *Pair.Key, EFindObjectFlags::ExactClass))
1128   Вызывает UE::Python::SetBreakFunction(*Pair.Value, BreakFunc)
1129   Возвращает true
1132 Возвращает false
```

<a id="sym-317078"></a>

## FPyWrapperTypeRegistry::OrphanWrappedTypesForModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 1140 · function

```
void FPyWrapperTypeRegistry::OrphanWrappedTypesForModule(const FName ModuleName)
```

AST с фрагментами · строки 1140–1163

```
1142 Операция — TRACE_CPUPROFILER_EVENT_SCOPE(FPyWrapperTypeRegistry::OrphanWrappedTypesForModule) TArray<FSoftObjectPath> ModuleTypeNames
1145 Вызывает GeneratedWrappedTypesForModule.MultiFind(ModuleName, ModuleTypeNames, true)
1146 Вызывает GeneratedWrappedTypesForModule.Remove(ModuleName)
1148 Перебор — for (const FSoftObjectPath& ModuleTypeName : ModuleTypeNames)
1150   Объявляет — TSharedPtr<PyGenUtil::FGeneratedWrappedType> GeneratedWrappedType;
1151   Если (GeneratedWrappedTypes.RemoveAndCopyValue(ModuleTypeName, GeneratedWrappedType))
1153     Вызывает OrphanedWrappedTypes.Add(GeneratedWrappedType)
1155     Вызывает UnregisterPythonTypeName(UTF8_TO_TCHAR(GeneratedWrappedType->PyType.tp_name), ModuleTypeName)
1157     Вызывает PythonWrappedClasses.Remove(ModuleTypeName)
1158     Вызывает PythonWrappedStructs.Remove(ModuleTypeName)
1159     Вызывает PythonWrappedEnums.Remove(ModuleTypeName)
1160     Вызывает PythonWrappedDelegates.Remove(ModuleTypeName)
```

<a id="sym-317079"></a>

## FPyWrapperTypeRegistry::GenerateWrappedTypesForReferences

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 1165 · function

```
void FPyWrapperTypeRegistry::GenerateWrappedTypesForReferences(const FGeneratedWrappedTypeReferences & InGeneratedWrappedTypeReferences,TSet<FName> & OutDirtyModules)
```

AST · строки 1165–1211

```
1167 Если (!InGeneratedWrappedTypeReferences.HasReferences())
1169   Завершает вызов без значения
1172 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPyWrapperTypeRegistry::GenerateWrappedTypesForReferences)
1174 Объявляет — static const EPyTypeGenerationFlags ReferenceGenerationFlags = EPyTypeGenerationFlags::ForceShouldExport | EPyTypeGenerationFlags::IncludeBlueprintGeneratedTypes;
1176 Объявляет — const int32 TotalNumReferences = InGeneratedWrappedTypeReferences.ClassReferences.Num() + InGeneratedWrappedTypeReferences.StructReferences.Num() + InGeneratedWrappedTypeReferences.EnumReferences.Num() + InGeneratedWrappedTypeReferences.DelegateReferences.Num();
1177 Объявляет — FScopedSlowTask SlowTask(TotalNumReferences, LOCTEXT("GeneratingPythonTypes", "Generating Python Types..."));
1178 Если (TotalNumReferences > 1000)
1180   Записывает в SlowTask.Visibility значение ESlowTaskVisibility::Important
1183 Объявляет — FGeneratedWrappedTypeReferences GeneratedWrappedTypeReferences;
1185 Перебор — for (const UClass* Class : InGeneratedWrappedTypeReferences.ClassReferences)
1187   Вызывает SlowTask.EnterProgressFrame()
1188   Вызывает GenerateWrappedClassType(Class, GeneratedWrappedTypeReferences, OutDirtyModules, ReferenceGenerationFlags)
1191 Перебор — for (const UScriptStruct* Struct : InGeneratedWrappedTypeReferences.StructReferences)
1193   Вызывает SlowTask.EnterProgressFrame()
1194   Вызывает GenerateWrappedStructType(Struct, GeneratedWrappedTypeReferences, OutDirtyModules, ReferenceGenerationFlags)
1197 Перебор — for (const UEnum* Enum : InGeneratedWrappedTypeReferences.EnumReferences)
1199   Вызывает SlowTask.EnterProgressFrame()
1200   Вызывает GenerateWrappedEnumType(Enum, GeneratedWrappedTypeReferences, OutDirtyModules, ReferenceGenerationFlags)
1203 Перебор — for (const UFunction* DelegateSignature : InGeneratedWrappedTypeReferences.DelegateReferences)
1205   Вызывает SlowTask.EnterProgressFrame()
1206   Вызывает checkf(DelegateSignature->HasAnyFunctionFlags(FUNC_Delegate), TEXT("UFunction '%s' was detected as a delegate but doesn't have the 'FUNC_Delegate' flag"), *DelegateSignature->GetPathName())
1207   Вызывает GenerateWrappedDelegateType(DelegateSignature, GeneratedWrappedTypeReferences, OutDirtyModules, ReferenceGenerationFlags)
1210 Вызывает GenerateWrappedTypesForReferences(GeneratedWrappedTypeReferences, OutDirtyModules)
```

<a id="sym-317080"></a>

## FPyWrapperTypeRegistry::NotifyModulesDirtied

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 1213 · function

```
void FPyWrapperTypeRegistry::NotifyModulesDirtied(const TSet<FName> & InDirtyModules) const
```

AST с фрагментами · строки 1213–1222

```
1215 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPyWrapperTypeRegistry::NotifyModulesDirtied)
1217 Перебор — for (const FName& DirtyModule : InDirtyModules)
1219   Объявляет — const FString PythonModuleName = PyGenUtil::GetModulePythonName(DirtyModule, false);
1220   Вызывает OnModuleDirtiedDelegate.Broadcast(*PythonModuleName)
```

<a id="sym-317081"></a>

## FPyWrapperTypeRegistry::UpdateGenerateWrappedTypeForRename

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 1224 · function

```
void FPyWrapperTypeRegistry::UpdateGenerateWrappedTypeForRename(const FSoftObjectPath & InOldTypeRegistryName,const UObject * InObj)
```

AST · строки 1224–1231

```
1226 Объявляет — const FSoftObjectPath TypeRegistryName(InObj);
1228 Объявляет — TSharedPtr<PyGenUtil::FGeneratedWrappedType> GeneratedWrappedType = GeneratedWrappedTypes.FindAndRemoveChecked(InOldTypeRegistryName);
1229 Вызывает check(TypeRegistryName.IsValid() && !GeneratedWrappedTypes.Contains(TypeRegistryName))
1230 Вызывает GeneratedWrappedTypes.Add(TypeRegistryName, GeneratedWrappedType)
```

<a id="sym-317082"></a>

## FPyWrapperTypeRegistry::RemoveGenerateWrappedTypeForDelete

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 1233 · function

```
void FPyWrapperTypeRegistry::RemoveGenerateWrappedTypeForDelete(const FSoftObjectPath & InTypeRegistryName)
```

AST · строки 1233–1243

```
1235 Объявляет — TSharedPtr<PyGenUtil::FGeneratedWrappedType> GeneratedWrappedType = GeneratedWrappedTypes.FindRef(InTypeRegistryName);
1236 Объявляет — const FString PythonTypeName = UTF8_TO_TCHAR(GeneratedWrappedType->TypeName.GetData());
1237 Вызывает GeneratedWrappedType->Reset()
1240 Записывает в GeneratedWrappedType->TypeName значение PyGenUtil::TCHARToUTF8Buffer(*FString::Printf(TEXT("%s_DELETED"), *PythonTypeName))
1241 Записывает в GeneratedWrappedType->TypeDoc значение PyGenUtil::TCHARToUTF8Buffer(*FString::Printf(TEXT("%s was deleted!"), *InTypeRegistryName.ToString()))
1242 Вызывает GeneratedWrappedType->Finalize()
```

<a id="sym-317083"></a>

## FPyWrapperTypeRegistry::GenerateWrappedTypeForObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 1245 · function

```
PyTypeObject * FPyWrapperTypeRegistry::GenerateWrappedTypeForObject(const UObject * InObj,FGeneratedWrappedTypeReferences & OutGeneratedWrappedTypeReferences,TSet<FName> & OutDirtyModules,const EPyTypeGenerationFlags InGenerationFlags)
```

AST · строки 1245–1271

```
1247 Если (const UClass* Class = Cast<const UClass>(InObj))
1249   Возвращает GenerateWrappedClassType(Class, OutGeneratedWrappedTypeReferences, OutDirtyModules, InGenerationFlags)
1252 Если (const UScriptStruct* Struct = Cast<const UScriptStruct>(InObj))
1254   Возвращает GenerateWrappedStructType(Struct, OutGeneratedWrappedTypeReferences, OutDirtyModules, InGenerationFlags)
1257 Если (const UEnum* Enum = Cast<const UEnum>(InObj))
1259   Возвращает GenerateWrappedEnumType(Enum, OutGeneratedWrappedTypeReferences, OutDirtyModules, InGenerationFlags)
1262 Если (const UFunction* Func = Cast<const UFunction>(InObj))
1264   Если (Func->HasAnyFunctionFlags(FUNC_Delegate))
1266     Возвращает GenerateWrappedDelegateType(Func, OutGeneratedWrappedTypeReferences, OutDirtyModules, InGenerationFlags)
1270 Возвращает nullptr
```

<a id="sym-317084"></a>

## FPyWrapperTypeRegistry::HasWrappedTypeForObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 1273 · function

```
bool FPyWrapperTypeRegistry::HasWrappedTypeForObject(const UObject * InObj) const
```

AST · строки 1273–1299

```
1275 Если (const UClass* Class = Cast<const UClass>(InObj))
1277   Возвращает HasWrappedClassType(Class)
1280 Если (const UScriptStruct* Struct = Cast<const UScriptStruct>(InObj))
1282   Возвращает HasWrappedStructType(Struct)
1285 Если (const UEnum* Enum = Cast<const UEnum>(InObj))
1287   Возвращает HasWrappedEnumType(Enum)
1290 Если (const UFunction* Func = Cast<const UFunction>(InObj))
1292   Если (Func->HasAnyFunctionFlags(FUNC_Delegate))
1294     Возвращает HasWrappedDelegateType(Func)
1298 Возвращает false
```

<a id="sym-317085"></a>

## FPyWrapperTypeRegistry::HasWrappedTypeForObjectName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 1301 · function

```
bool FPyWrapperTypeRegistry::HasWrappedTypeForObjectName(const FSoftObjectPath & InName) const
```

Возвращает результат GeneratedWrappedTypes.Contains с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1301–1304

```
1303 Возвращает GeneratedWrappedTypes.Contains(InName)
```

<a id="sym-317086"></a>

## FPyWrapperTypeRegistry::GetWrappedTypeForObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 1306 · function

```
PyTypeObject * FPyWrapperTypeRegistry::GetWrappedTypeForObject(const UObject * InObj) const
```

AST · строки 1306–1332

```
1308 Если (const UClass* Class = Cast<const UClass>(InObj))
1310   Возвращает GetWrappedClassType(Class)
1313 Если (const UScriptStruct* Struct = Cast<const UScriptStruct>(InObj))
1315   Возвращает GetWrappedStructType(Struct)
1318 Если (const UEnum* Enum = Cast<const UEnum>(InObj))
1320   Возвращает GetWrappedEnumType(Enum)
1323 Если (const UFunction* Func = Cast<const UFunction>(InObj))
1325   Если (Func->HasAnyFunctionFlags(FUNC_Delegate))
1327     Возвращает GetWrappedDelegateType(Func)
1331 Возвращает nullptr
```

<a id="sym-317087"></a>

## FPyWrapperTypeRegistry::GenerateWrappedClassType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 1334 · function

```
PyTypeObject * FPyWrapperTypeRegistry::GenerateWrappedClassType(const UClass * InClass,FGeneratedWrappedTypeReferences & OutGeneratedWrappedTypeReferences,TSet<FName> & OutDirtyModules,const EPyTypeGenerationFlags InGenerationFlags)
```

AST с фрагментами · строки 1334–2118

```
1336 Вызывает SCOPE_SECONDS_ACCUMULATOR(STAT_GenerateWrappedClassTotalTime)
1337 Вызывает INC_DWORD_STAT(STAT_GenerateWrappedClassCallCount)
1340 Объявляет — const FSoftObjectPath TypeRegistryName(InClass);
1341 Если (PyTypeObject* ExistingPyType = PythonWrappedClasses.FindRef(TypeRegistryName))
1343   Возвращает ExistingPyType
1347 Объявляет — const bool bIsBlueprintGeneratedType = PyGenUtil::IsBlueprintGeneratedClass(InClass);
1348 Если (bIsBlueprintGeneratedType)
1350   Возвращает nullptr
1354 Если (!EnumHasAnyFlags(InGenerationFlags, EPyTypeGenerationFlags::ForceShouldExport) && !PyGenUtil::ShouldExportClass(InClass))
1356   Возвращает nullptr
1360 Объявляет — PyTypeObject* SuperPyType = nullptr;
1361 Если (const UClass* SuperClass = InClass->GetSuperClass())
1363   Записывает в SuperPyType значение GenerateWrappedClassType(SuperClass, OutGeneratedWrappedTypeReferences, OutDirtyModules, InGenerationFlags | EPyTypeGenerationFlags::ForceShouldExport)
1366 Вызывает INC_DWORD_STAT(STAT_GenerateWrappedClassObjCount)
1368 Объявляет — TSharedPtr<PyGenUtil::FGeneratedWrappedClassType> GeneratedWrappedType = StaticCastSharedPtr<PyGenUtil::FGeneratedWrappedClassType, PyGenUtil::FGeneratedWrappedType>( GeneratedWrappedTypes.FindOrProduce( TypeRegistryName, []() { return MakeShared<PyGenUtil::FGeneratedWrappedClassType>(); } ) );
1379 Если (GeneratedWrappedType->bIsReadyForUse)
1381   Возвращает &GeneratedWrappedType->PyType
1384 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPyWrapperTypeRegistry::GenerateWrappedClassType)
1388 Объявляет — TArray<TFunction<void()>> CallOnceUnlocked;
1389 Операция — ON_SCOPE_EXIT { for (TFunction<void()>& Function : CallOnceUnlocked) { Function(); } }
1397 Объявляет — UE::TUniqueLock GeneratedWrappedTypeScopeLock(GeneratedWrappedType->Lock);
1398 Если (GeneratedWrappedType->bIsReadyForUse)
1400   Возвращает &GeneratedWrappedType->PyType
1403 Объявляет — TMap<FName, FName> PythonProperties;
1404 Объявляет — TMap<FName, FString> PythonDeprecatedProperties;
1405 Объявляет — TMap<FName, FName> PythonMethods;
1406 Объявляет — TMap<FName, FString> PythonDeprecatedMethods;
1408 Объявляет — auto GenerateWrappedProperty = [this, InClass, &PythonProperties, &PythonDeprecatedProperties, &GeneratedWrappedType, &OutGeneratedWrappedTypeReferences](const FProperty* InProp) { const bool bExportPropertyToScript = PyGenUtil::ShouldExportProperty(InProp); const bool bExportPropertyToEditor = PyGenUtil::ShouldExportEditorOnlyProperty(InProp); if (bExportPropertyToScript || bExportPropertyToEditor) { GatherWrappedTypesForPropertyReferences(InProp, OutGeneratedWrappedTypeReferences); const PyGenUtil::FGeneratedWrappedPropertyDoc& GeneratedPropertyDoc = GeneratedWrappedType->PropertyDocs[GeneratedWrappedType->PropertyDocs.Emplace(InProp)]; PythonProperties.Add(*GeneratedPropertyDoc.PythonPropName, InProp->GetFName()); int32 GeneratedWrappedGetSetIndex = INDEX_NONE; if (bExportPropertyToScript) { GeneratedWrappedGetSetIndex = GeneratedWrappedType->GetSets.TypeGetSets.AddDefaulted(); auto FindGetSetFunction = [InClass, InProp](const FName& InKey) -> const UFunction* { const FString GetSetName = InProp->GetMetaData(InKey); if (!GetSetName.IsEmpty()) { const UFunction* GetSetFunc = InClass->FindFunctionByName(*GetSetName); if (!GetSetFunc) { REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Property '%s.%s' is marked as '%s' but the function '%s' could not be found."), *InClass->GetPathName(), *InProp->GetName(), *InKey.ToString(), *GetSetName); } return GetSetFunc; } return nullptr; }; PyGenUtil::FGeneratedWrappedGetSet& GeneratedWrappedGetSet = GeneratedWrappedType->GetSets.TypeGetSets[GeneratedWrappedGetSetIndex]; GeneratedWrappedGetSet.GetSetName = PyGenUtil::TCHARToUTF8Buffer(*GeneratedPropertyDoc.PythonPropName); GeneratedWrappedGetSet.GetSetDoc = PyGenUtil::TCHARToUTF8Buffer(*GeneratedPropertyDoc.DocString); GeneratedWrappedGetSet.Prop.SetProperty(InProp); GeneratedWrappedGetSet.GetFunc.SetFunction(FindGetSetFunction(PyGenUtil::BlueprintGetterMetaDataKey)); GeneratedWrappedGetSet.SetFunc.SetFunction(FindGetSetFunction(PyGenUtil::BlueprintSetterMetaDataKey)); GeneratedWrappedGetSet.GetCallback = (getter)&FPyWrapperObject::Getter_Impl; GeneratedWrappedGetSet.SetCallback = (setter)&FPyWrapperObject::Setter_Impl; if (GeneratedWrappedGetSet.Prop.DeprecationMessage.IsSet()) { PythonDeprecatedProperties.Add(*GeneratedPropertyDoc.PythonPropName, GeneratedWrappedGetSet.Prop.DeprecationMessage.GetValue()); } GeneratedWrappedType->FieldTracker.RegisterPythonFieldName(GeneratedPropertyDoc.PythonPropName, InProp); } const TArray<TTuple<FSoftObjectPath, FString>> DeprecatedPythonPropNames = PyGenUtil::GetDeprecatedPropertyPythonNames(InProp); for (const TTuple<FSoftObjectPath, FString>& DeprecatedPythonPropNamePair : DeprecatedPythonPropNames) { const FString& DeprecatedPythonPropName = DeprecatedPythonPropNamePair.Value; FString DeprecationMessage = FString::Printf(TEXT("'%s' was renamed to '%s'."), *DeprecatedPythonPropName, *GeneratedPropertyDoc.PythonPropName); PythonProperties.Add(*DeprecatedPythonPropName, InProp->GetFName()); PythonDeprecatedProperties.Add(*DeprecatedPythonPropName, DeprecationMessage); if (GeneratedWrappedGetSetIndex != INDEX_NONE) { PyGenUtil::FGeneratedWrappedGetSet DeprecatedGeneratedWrappedGetSet = GeneratedWrappedType->GetSets.TypeGetSets[GeneratedWrappedGetSetIndex]; DeprecatedGeneratedWrappedGetSet.GetSetName = PyGenUtil::TCHARToUTF8Buffer(*DeprecatedPythonPropName); DeprecatedGeneratedWrappedGetSet.GetSetDoc = PyGenUtil::TCHARToUTF8Buffer(*FString::Printf(TEXT("deprecated: %s"), *DeprecationMessage)); DeprecatedGeneratedWrappedGetSet.Prop.DeprecationMessage = MoveTemp(DeprecationMessage); GeneratedWrappedType->GetSets.TypeGetSets.Add(MoveTemp(DeprecatedGeneratedWrappedGetSet)); GeneratedWrappedType->FieldTracker.RegisterPythonFieldName(DeprecatedPythonPropName, InProp); } } } };
1478 Объявляет — auto GenerateWrappedDynamicMethod = [this, &OutGeneratedWrappedTypeReferences, &OutDirtyModules, &CallOnceUnlocked](const UFunction* InFunc, const PyGenUtil::FGeneratedWrappedMethod& InTypeMethod) { // Only static functions can be hoisted onto other types if (!InFunc->HasAnyFunctionFlags(FUNC_Static)) { REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Non-static function '%s.%s' is marked as 'ScriptMethod' but only static functions can be hoisted."), *InFunc->GetOwnerClass()->GetPathName(), *InFunc->GetName()); return; } static auto IsStructOrObjectProperty = [](const FProperty* InProp) { return InProp && (InProp->IsA<FStructProperty>() || InProp->IsA<FObjectPropertyBase>()); }; // Get the type to hoist this method to (this should be the first parameter) PyGenUtil::FGeneratedWrappedMethodParameter SelfParam; if (InTypeMethod.MethodFunc.InputParams.Num() > 0 && IsStructOrObjectProperty(InTypeMethod.MethodFunc.InputParams[0].ParamProp)) { SelfParam = InTypeMethod.MethodFunc.InputParams[0]; } if (!SelfParam.ParamProp) { // Hint that UPRAM(ref) may be missing on first parameter const FProperty* PropertyPossiblyMissingMacro = nullptr; for (TFieldIterator<const FProperty> ParamIt(InFunc); ParamIt; ) { const FProperty* Param = *ParamIt; if (PyUtil::IsOutputParameter(Param) && !PyUtil::IsInputParameter(Param) && !Param->HasAnyPropertyFlags(CPF_ReturnParm) && IsStructOrObjectProperty(Param)) { PropertyPossiblyMissingMacro = Param; } break; // This is properly placed, we want to only check the first property. } REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Function '%s.%s' is marked as 'ScriptMethod' but doesn't contain a valid struct or object as its first argument.%s"), *InFunc->GetOwnerClass()->GetPathName(), *InFunc->GetName(), PropertyPossiblyMissingMacro ? TEXT(" UPARAM(ref) may be missing on the first argument.") : TEXT("")); return; } if (const FObjectPropertyBase* SelfPropObj = CastField<FObjectPropertyBase>(SelfParam.ParamProp)) { if (SelfPropObj->PropertyClass->IsChildOf(InFunc->GetOwnerClass())) { REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Function '%s.%s' is marked as 'ScriptMethod' but the object argument type (%s) is a child of the the class type of the static function. This is not allowed."), *InFunc->GetOwnerClass()->GetPathName(), *InFunc->GetName(), *SelfPropObj->PropertyClass->GetPathName()); return; } } const FString PythonStructMethodName = PyGenUtil::GetScriptMethodPythonName(InFunc); TArray<TUniqueObj<PyGenUtil::FGeneratedWrappedDynamicMethod>, TInlineAllocator<4>> DynamicMethodDefs; // Copy the basic wrapped method as we need to adjust some parts of it below PyGenUtil::FGeneratedWrappedDynamicMethod& GeneratedWrappedDynamicMethod = DynamicMethodDefs.AddDefaulted_GetRef().Get(); static_cast<PyGenUtil::FGeneratedWrappedMethod&>(GeneratedWrappedDynamicMethod) = InTypeMethod; GeneratedWrappedDynamicMethod.SelfParam = SelfParam; // Hoisted methods may use an optional name alias GeneratedWrappedDynamicMethod.MethodName = PyGenUtil::TCHARToUTF8Buffer(*PythonStructMethodName); // We remove the first function parameter, as that's the 'self' argument and we'll infer that when we call GeneratedWrappedDynamicMethod.MethodFunc.InputParams.RemoveAt(0, EAllowShrinking::No); // Reference parameters may lead to a 'self' parameter that is also an output parameter // In this case we need to remove the output too, and set it as our 'self' return (which will apply the result back onto 'self') if (PyUtil::IsOutputParameter(SelfParam.ParamProp)) { for (auto OutParamIt = GeneratedWrappedDynamicMethod.MethodFunc.OutputParams.CreateIterator(); OutParamIt; ++OutParamIt) { if (SelfParam.ParamProp == OutParamIt->ParamProp) { GeneratedWrappedDynamicMethod.SelfReturn = MoveTemp(*OutParamIt); OutParamIt.RemoveCurrent(); break; } } } // The function may also have been flagged as having a 'self' return if (InFunc->HasMetaData(PyGenUtil::ScriptMethodSelfReturnMetaDataKey)) { if (GeneratedWrappedDynamicMethod.SelfReturn.ParamProp) { REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Function '%s.%s' is marked as 'ScriptMethodSelfReturn' but the 'self' argument is also marked as UPARAM(ref). This is not allowed."), *InFunc->GetOwnerClass()->GetPathName(), *InFunc->GetName()); return; } else if (GeneratedWrappedDynamicMethod.MethodFunc.OutputParams.Num() == 0 || !GeneratedWrappedDynamicMethod.MethodFunc.OutputParams[0].ParamProp->HasAnyPropertyFlags(CPF_ReturnParm)) { REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Function '%s.%s' is marked as 'ScriptMethodSelfReturn' but has no return value."), *InFunc->GetOwnerClass()->GetPathName(), *InFunc->GetName()); return; } else if (!SelfParam.ParamProp->IsA<FStructProperty>()) { REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Function '%s.%s' is marked as 'ScriptMethodSelfReturn' but the 'self' argument is not a struct."), *InFunc->GetOwnerClass()->GetPathName(), *InFunc->GetName()); return; } else if (!GeneratedWrappedDynamicMethod.MethodFunc.OutputParams[0].ParamProp->IsA<FStructProperty>()) { REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Function '%s.%s' is marked as 'ScriptMethodSelfReturn' but the return value is not a struct."), *InFunc->GetOwnerClass()->GetPathName(), *InFunc->GetName()); return; } else if (CastFieldChecked<const FStructProperty>(GeneratedWrappedDynamicMethod.MethodFunc.OutputParams[0].ParamProp)->Struct != CastFieldChecked<const FStructProperty>(SelfParam.ParamProp)->Struct) { REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Function '%s.%s' is marked as 'ScriptMethodSelfReturn' but the return value is not the same type as the 'self' argument."), *InFunc->GetOwnerClass()->GetPathName(), *InFunc->GetName()); return; } else { GeneratedWrappedDynamicMethod.SelfReturn = MoveTemp(GeneratedWrappedDynamicMethod.MethodFunc.OutputParams[0]); GeneratedWrappedDynamicMethod.MethodFunc.OutputParams.RemoveAt(0, EAllowShrinking::No); } } // The function may have been flagged as mutable, in which case we always consider it to need a 'self' return if (!GeneratedWrappedDynamicMethod.SelfReturn.ParamProp && InFunc->HasMetaData(PyGenUtil::ScriptMethodMutableMetaDataKey)) { if (!SelfParam.ParamProp->IsA<FStructProperty>()) { REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Function '%s.%s' is marked as 'ScriptMethodMutable' but the 'self' argument is not a struct."), *InFunc->GetOwnerClass()->GetPathName(), *InFunc->GetName()); return; } GeneratedWrappedDynamicMethod.SelfReturn = SelfParam; } // Set-up some data needed to build the tooltip correctly for the hoisted method const bool bIsStaticOverride = false; TSet<FName> ParamsToIgnore; ParamsToIgnore.Add(SelfParam.ParamProp->GetFName()); // Update the doc string for the method FString PythonStructMethodDocString = PyGenUtil::BuildFunctionDocString(InFunc, PythonStructMethodName, GeneratedWrappedDynamicMethod.MethodFunc.InputParams, GeneratedWrappedDynamicMethod.MethodFunc.OutputParams, &bIsStaticOverride); PythonStructMethodDocString += LINE_TERMINATOR; PythonStructMethodDocString += PyGenUtil::PythonizeFunctionTooltip(PyGenUtil::ParseTooltip(PyGenUtil::GetFieldTooltip(InFunc)), InFunc, ParamsToIgnore); GeneratedWrappedDynamicMethod.MethodDoc = PyGenUtil::TCHARToUTF8Buffer(*PythonStructMethodDocString); // Update the flags as removing the 'self' argument may have changed the calling convention GeneratedWrappedDynamicMethod.MethodFlags = GeneratedWrappedDynamicMethod.MethodFunc.InputParams.Num() > 0 ? METH_VARARGS | METH_KEYWORDS : METH_NOARGS; // Set the correct function pointer for calling this function and inject the 'self' argument GeneratedWrappedDynamicMethod.MethodCallback = nullptr; if (SelfParam.ParamProp->IsA<FObjectPropertyBase>()) { GeneratedWrappedDynamicMethod.MethodCallback = GeneratedWrappedDynamicMethod.MethodFunc.InputParams.Num() > 0 ? PyCFunctionWithClosureCast(&FPyWrapperObject::CallDynamicMethodWithArgs_Impl) : PyCFunctionWithClosureCast(&FPyWrapperObject::CallDynamicMethodNoArgs_Impl); } else if (SelfParam.ParamProp->IsA<FStructProperty>()) { GeneratedWrappedDynamicMethod.MethodCallback = GeneratedWrappedDynamicMethod.MethodFunc.InputParams.Num() > 0 ? PyCFunctionWithClosureCast(&FPyWrapperStruct::CallDynamicMethodWithArgs_Impl) : PyCFunctionWithClosureCast(&FPyWrapperStruct::CallDynamicMethodNoArgs_Impl); } // Add any deprecated variants too const TArray<TTuple<FSoftObjectPath, FString>> DeprecatedPythonStructMethodNames = PyGenUtil::GetDeprecatedScriptMethodPythonNames(InFunc); for (const TTuple<FSoftObjectPath, FString>& DeprecatedPythonStructMethodNamePair : DeprecatedPythonStructMethodNames) { const FString& DeprecatedPythonStructMethodName = DeprecatedPythonStructMethodNamePair.Value; FString DeprecationMessage = FString::Printf(TEXT("'%s' was renamed to '%s'."), *DeprecatedPythonStructMethodName, *PythonStructMethodName); PyGenUtil::FGeneratedWrappedDynamicMethod& DeprecatedGeneratedWrappedMethod = DynamicMethodDefs.AddDefaulted_GetRef().Get(); DeprecatedGeneratedWrappedMethod = GeneratedWrappedDynamicMethod; DeprecatedGeneratedWrappedMethod.MethodName = PyGenUtil::TCHARToUTF8Buffer(*DeprecatedPythonStructMethodName); DeprecatedGeneratedWrappedMethod.MethodDoc = PyGenUtil::TCHARToUTF8Buffer(*FString::Printf(TEXT("deprecated: %s"), *DeprecationMessage)); DeprecatedGeneratedWrappedMethod.MethodFunc.DeprecationMessage = MoveTemp(DeprecationMessage); } // Add the dynamic method to either the owner type if (SelfParam.ParamProp->IsA<FObjectPropertyBase>()) { CallOnceUnlocked.Emplace( [this, SelfParam, &OutGeneratedWrappedTypeReferences, &OutDirtyModules, DynamicMethodDefs = MoveTemp(DynamicMethodDefs), InFunc]() mutable { // Ensure that we've generated a finalized Python type for this class since we'll be adding this function as a dynamic method on that type const UClass* HostedClass = CastFieldChecked<const FObjectPropertyBase>(SelfParam.ParamProp)->PropertyClass; if (!GenerateWrappedClassType(HostedClass, OutGeneratedWrappedTypeReferences, OutDirtyModules, EPyTypeGenerationFlags::ForceShouldExport)) { return; } { // Find the wrapped type for the class as that's what we'll actually add the dynamic method to TSharedPtr<PyGenUtil::FGeneratedWrappedClassType> HostedClassGeneratedWrappedType = StaticCastSharedPtr<PyGenUtil::FGeneratedWrappedClassType>(GeneratedWrappedTypes.FindRef(HostedClass)); check(HostedClassGeneratedWrappedType.IsValid()); UE::TUniqueLock ScopedLock(HostedClassGeneratedWrappedType->Lock); // Add the dynamic methods to the class for (TUniqueObj<PyGenUtil::FGeneratedWrappedDynamicMethod>& GeneratedWrappedDynamicMethodToAdd : DynamicMethodDefs) { HostedClassGeneratedWrappedType->FieldTracker.RegisterPythonFieldName(UTF8_TO_TCHAR(GeneratedWrappedDynamicMethodToAdd->MethodName.GetData()), InFunc); HostedClassGeneratedWrappedType->AddDynamicMethod(MoveTemp(GeneratedWrappedDynamicMethodToAdd.Get())); } } } ); } else if (SelfParam.ParamProp->IsA<FStructProperty>()) { CallOnceUnlocked.Emplace( [this, SelfParam, &OutGeneratedWrappedTypeReferences, &OutDirtyModules, DynamicMethodDefs = MoveTemp(DynamicMethodDefs), InFunc]() mutable { // Ensure that we've generated a finalized Python type for this struct since we'll be adding this function as a dynamic method on that type const UScriptStruct* HostedStruct = CastFieldChecked<const FStructProperty>(SelfParam.ParamProp)->Struct; if (!GenerateWrappedStructType(HostedStruct, OutGeneratedWrappedTypeReferences, OutDirtyModules, EPyTypeGenerationFlags::ForceShouldExport)) { return; } { // Find the wrapped type for the struct as that's what we'll actually add the dynamic method to TSharedPtr<PyGenUtil::FGeneratedWrappedStructType> HostedStructGeneratedWrappedType = StaticCastSharedPtr<PyGenUtil::FGeneratedWrappedStructType>(GeneratedWrappedTypes.FindRef(HostedStruct)); check(HostedStructGeneratedWrappedType.IsValid()); UE::TUniqueLock ScopedLock(HostedStructGeneratedWrappedType->Lock); // Add the dynamic methods to the struct for (TUniqueObj<PyGenUtil::FGeneratedWrappedDynamicMethod>& GeneratedWrappedDynamicMethodToAdd : DynamicMethodDefs) { HostedStructGeneratedWrappedType->FieldTracker.RegisterPythonFieldName(UTF8_TO_TCHAR(GeneratedWrappedDynamicMethodToAdd->MethodName.GetData()), InFunc); HostedStructGeneratedWrappedType->AddDynamicMethod(MoveTemp(GeneratedWrappedDynamicMethodToAdd.Get())); } } } ); } else { checkf(false, TEXT("Unexpected SelfParam type!")); } };
1698 Объявляет — auto GenerateWrappedOperator = [this, &OutGeneratedWrappedTypeReferences, &OutDirtyModules, &CallOnceUnlocked](const UFunction* InFunc, const PyGenUtil::FGeneratedWrappedMethod& InTypeMethod) { // Only static functions can be hoisted onto other types if (!InFunc->HasAnyFunctionFlags(FUNC_Static)) { REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Non-static function '%s.%s' is marked as 'ScriptOperator' but only static functions can be hoisted."), *InFunc->GetOwnerClass()->GetPathName(), *InFunc->GetName()); return; } // Get the list of operators to apply this function to TArray<FString> ScriptOperators; { const FString& ScriptOperatorsStr = InFunc->GetMetaData(PyGenUtil::ScriptOperatorMetaDataKey); ScriptOperatorsStr.ParseIntoArray(ScriptOperators, TEXT(";")); } // Go through and try and create a function for each operator, validating that the signature matches what the operator expects for (const FString& ScriptOperator : ScriptOperators) { PyGenUtil::FGeneratedWrappedOperatorSignature OpSignature; if (!PyGenUtil::FGeneratedWrappedOperatorSignature::StringToSignature(*ScriptOperator, OpSignature)) { REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Function '%s.%s' is marked as 'ScriptOperator' but uses an unknown operator type '%s'."), *InFunc->GetOwnerClass()->GetPathName(), *InFunc->GetName(), *ScriptOperator); continue; } PyGenUtil::FGeneratedWrappedOperatorFunction OpFunc; { FString SignatureError; if (!OpFunc.SetFunction(InTypeMethod.MethodFunc, OpSignature, &SignatureError)) { REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Function '%s.%s' is marked as 'ScriptOperator' but has an invalid signature for the '%s' operator: %s."), *InFunc->GetOwnerClass()->GetPathName(), *InFunc->GetName(), *ScriptOperator, *SignatureError); continue; } } CallOnceUnlocked.Emplace( [this, &OutGeneratedWrappedTypeReferences, &OutDirtyModules, OpFunc, OpSignature]() mutable { // Ensure that we've generated a finalized Python type for this struct since we'll be adding this function as a operator on that type const UScriptStruct* HostedStruct = CastFieldChecked<const FStructProperty>(OpFunc.SelfParam.ParamProp)->Struct; if (GenerateWrappedStructType(HostedStruct, OutGeneratedWrappedTypeReferences, OutDirtyModules, EPyTypeGenerationFlags::ForceShouldExport)) { // Find the wrapped type for the struct as that's what we'll actually add the operator to (via its meta-data) TSharedPtr<PyGenUtil::FGeneratedWrappedStructType> HostedStructGeneratedWrappedType = StaticCastSharedPtr<PyGenUtil::FGeneratedWrappedStructType>(GeneratedWrappedTypes.FindRef(HostedStruct)); check(HostedStructGeneratedWrappedType.IsValid()); UE::TUniqueLock ScopedLock(HostedStructGeneratedWrappedType->Lock); StaticCastSharedPtr<FPyWrapperStructMetaData>(HostedStructGeneratedWrappedType->MetaData)->OpStacks[(int32)OpSignature.OpType].Funcs.Add(MoveTemp(OpFunc)); } } ); } };
1753 Объявляет — auto GenerateWrappedConstant = [this, &GeneratedWrappedType, &OutGeneratedWrappedTypeReferences, &OutDirtyModules, &CallOnceUnlocked](const UFunction* InFunc) { // Only static functions can be constants if (!InFunc->HasAnyFunctionFlags(FUNC_Static)) { REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Non-static function '%s.%s' is marked as 'ScriptConstant' but only static functions can be hoisted."), *InFunc->GetOwnerClass()->GetPathName(), *InFunc->GetName()); return; } // We might want to hoist this function onto another type rather than its owner class const UObject* HostType = nullptr; if (InFunc->HasMetaData(PyGenUtil::ScriptConstantHostMetaDataKey)) { const FString ConstantOwnerName = InFunc->GetMetaData(PyGenUtil::ScriptConstantHostMetaDataKey); HostType = UClass::TryFindTypeSlow<UStruct>(ConstantOwnerName); if (HostType && !(HostType->IsA<UClass>() || HostType->IsA<UScriptStruct>())) { HostType = nullptr; } if (!HostType) { REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Function '%s.%s' is marked as 'ScriptConstantHost' but the host '%s' could not be found."), *InFunc->GetOwnerClass()->GetPathName(), *InFunc->GetName(), *ConstantOwnerName); return; } } if (const UClass* HostClass = Cast<UClass>(HostType)) { if (HostClass->IsChildOf(InFunc->GetOwnerClass())) { REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Function '%s.%s' is marked as 'ScriptConstantHost' but the host type (%s) is a child of the class type of the static function. This is not allowed."), *InFunc->GetOwnerClass()->GetPathName(), *InFunc->GetName(), *HostClass->GetPathName()); return; } } // Verify that the function signature is valid PyGenUtil::FGeneratedWrappedFunction ConstantFunc; ConstantFunc.SetFunction(InFunc); if (ConstantFunc.InputParams.Num() != 0 || ConstantFunc.OutputParams.Num() != 1) { REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Function '%s.%s' is marked as 'ScriptConstant' but has an invalid signature (it must return a value and take no arguments)."), *InFunc->GetOwnerClass()->GetPathName(), *InFunc->GetName()); return; } const FString PythonConstantName = PyGenUtil::GetScriptConstantPythonName(InFunc); TArray<TUniqueObj<PyGenUtil::FGeneratedWrappedConstant>, TInlineAllocator<4>> ConstantDefs; // Build the constant definition PyGenUtil::FGeneratedWrappedConstant& GeneratedWrappedConstant = ConstantDefs.AddDefaulted_GetRef().Get(); GeneratedWrappedConstant.ConstantName = PyGenUtil::TCHARToUTF8Buffer(*PythonConstantName); GeneratedWrappedConstant.ConstantDoc = PyGenUtil::TCHARToUTF8Buffer(*FString::Printf(TEXT("(%s): %s"), *PyGenUtil::GetPropertyPythonType(ConstantFunc.OutputParams[0].ParamProp), *PyGenUtil::GetFieldTooltip(InFunc))); GeneratedWrappedConstant.ConstantFunc = ConstantFunc; // Build any deprecated variants too const TArray<TTuple<FSoftObjectPath, FString>> DeprecatedPythonConstantNames = PyGenUtil::GetDeprecatedScriptConstantPythonNames(InFunc); for (const TTuple<FSoftObjectPath, FString>& DeprecatedPythonConstantNamePair : DeprecatedPythonConstantNames) { const FString& DeprecatedPythonConstantName = DeprecatedPythonConstantNamePair.Value; FString DeprecationMessage = FString::Printf(TEXT("'%s' was renamed to '%s'."), *DeprecatedPythonConstantName, *PythonConstantName); PyGenUtil::FGeneratedWrappedConstant& DeprecatedGeneratedWrappedConstant = ConstantDefs.AddDefaulted_GetRef().Get(); DeprecatedGeneratedWrappedConstant = GeneratedWrappedConstant; DeprecatedGeneratedWrappedConstant.ConstantName = PyGenUtil::TCHARToUTF8Buffer(*DeprecatedPythonConstantName); DeprecatedGeneratedWrappedConstant.ConstantDoc = PyGenUtil::TCHARToUTF8Buffer(*FString::Printf(TEXT("deprecated: %s"), *DeprecationMessage)); } // Add the constant to either the owner type (if specified) or this class if (HostType) { if (HostType->IsA<UClass>()) { CallOnceUnlocked.Emplace( [this, &OutGeneratedWrappedTypeReferences, &OutDirtyModules, HostType, ConstantDefs = MoveTemp(ConstantDefs), InFunc]() mutable { const UClass* HostClass = CastChecked<UClass>(HostType); // Ensure that we've generated a finalized Python type for this class since we'll be adding this constant to that type if (!GenerateWrappedClassType(HostClass, OutGeneratedWrappedTypeReferences, OutDirtyModules, EPyTypeGenerationFlags::ForceShouldExport)) { return; } // Find the wrapped type for the class as that's what we'll actually add the constant to TSharedPtr<PyGenUtil::FGeneratedWrappedClassType> HostedClassGeneratedWrappedType = StaticCastSharedPtr<PyGenUtil::FGeneratedWrappedClassType>(GeneratedWrappedTypes.FindRef(HostClass)); check(HostedClassGeneratedWrappedType.IsValid()); UE::TUniqueLock ScopedLock(HostedClassGeneratedWrappedType->Lock); // Add the dynamic constants to the struct for (TUniqueObj<PyGenUtil::FGeneratedWrappedConstant>& GeneratedWrappedConstantToAdd : ConstantDefs) { HostedClassGeneratedWrappedType->FieldTracker.RegisterPythonFieldName(UTF8_TO_TCHAR(GeneratedWrappedConstantToAdd->ConstantName.GetData()), InFunc); HostedClassGeneratedWrappedType->AddDynamicConstant(MoveTemp(GeneratedWrappedConstantToAdd.Get())); } } ); } else if (HostType->IsA<UScriptStruct>()) { CallOnceUnlocked.Emplace( [this, &OutGeneratedWrappedTypeReferences, &OutDirtyModules, HostType, ConstantDefs = MoveTemp(ConstantDefs), InFunc]() mutable { const UScriptStruct* HostStruct = CastChecked<UScriptStruct>(HostType); // Ensure that we've generated a finalized Python type for this struct since we'll be adding this constant to that type if (!GenerateWrappedStructType(HostStruct, OutGeneratedWrappedTypeReferences, OutDirtyModules, EPyTypeGenerationFlags::ForceShouldExport)) { return; } // Find the wrapped type for the struct as that's what we'll actually add the constant to TSharedPtr<PyGenUtil::FGeneratedWrappedStructType> HostedStructGeneratedWrappedType = StaticCastSharedPtr<PyGenUtil::FGeneratedWrappedStructType>(GeneratedWrappedTypes.FindRef(HostStruct)); check(HostedStructGeneratedWrappedType.IsValid()); UE::TUniqueLock ScopedLock(HostedStructGeneratedWrappedType->Lock); // Add the dynamic constants to the struct for (TUniqueObj<PyGenUtil::FGeneratedWrappedConstant>& GeneratedWrappedConstantToAdd : ConstantDefs) { HostedStructGeneratedWrappedType->FieldTracker.RegisterPythonFieldName(UTF8_TO_TCHAR(GeneratedWrappedConstantToAdd->ConstantName.GetData()), InFunc); HostedStructGeneratedWrappedType->AddDynamicConstant(MoveTemp(GeneratedWrappedConstantToAdd.Get())); } } ); } else { checkf(false, TEXT("Unexpected HostType type!")); } } else { // Add the static constants to this type for (TUniqueObj<PyGenUtil::FGeneratedWrappedConstant>& GeneratedWrappedConstantToAdd : ConstantDefs) { GeneratedWrappedType->FieldTracker.RegisterPythonFieldName(UTF8_TO_TCHAR(GeneratedWrappedConstantToAdd->ConstantName.GetData()), InFunc); GeneratedWrappedType->Constants.TypeConstants.Add(MoveTemp(GeneratedWrappedConstantToAdd.Get())); } } };
1893 Объявляет — auto GenerateWrappedMethod = [this, &PythonMethods, &PythonDeprecatedMethods, &GeneratedWrappedType, &OutGeneratedWrappedTypeReferences, &GenerateWrappedDynamicMethod, &GenerateWrappedOperator, &GenerateWrappedConstant](const UFunction* InFunc) { if (!PyGenUtil::ShouldExportFunction(InFunc)) { return; } for (TFieldIterator<const FProperty> ParamIt(InFunc); ParamIt; ++ParamIt) { const FProperty* Param = *ParamIt; GatherWrappedTypesForPropertyReferences(Param, OutGeneratedWrappedTypeReferences); } // Constant functions do not export as real functions, so bail once we've generated their wrapped constant data
		if (InFunc->HasMetaData(PyGenUtil::ScriptConstantMetaDataKey))
		{
			GenerateWrappedConstant(InFunc);
			return;
		}

		const FString PythonFunctionName = PyGenUtil::GetFunctionPythonName(InFunc);
		const bool bIsStatic = InFunc->HasAnyFunctionFlags(FUNC_Static);
		
		PythonMethods.Add(*PythonFunctionName, InFunc->GetFName());

		PyGenUtil::FGeneratedWrappedMethod& GeneratedWrappedMethod = GeneratedWrappedType->Methods.TypeMethods.AddDefaulted_GetRef();
		GeneratedWrappedMethod.MethodName = PyGenUtil::TCHARToUTF8Buffer(*PythonFunctionName);
		GeneratedWrappedMethod.MethodFunc.SetFunction(InFunc);
		if (GeneratedWrappedMethod.MethodFunc.DeprecationMessage.IsSet())
		{
			PythonDeprecatedMethods.Add(*PythonFunctionName, GeneratedWrappedMethod.MethodFunc.DeprecationMessage.GetValue());
		}

		GeneratedWrappedType->FieldTracker.RegisterPythonFieldName(PythonFunctionName, InFunc);

		FString FunctionDeclDocString = PyGenUtil::BuildFunctionDocString(InFunc, PythonFunctionName, GeneratedWrappedMethod.MethodFunc.InputParams, GeneratedWrappedMethod.MethodFunc.OutputParams);
		FunctionDeclDocString += LINE_TERMINATOR;
		FunctionDeclDocString += PyGenUtil::PythonizeFunctionTooltip(PyGenUtil::ParseTooltip(PyGenUtil::GetFieldTooltip(InFunc)), InFunc);

		GeneratedWrappedMethod.MethodDoc = PyGenUtil::TCHARToUTF8Buffer(*FunctionDeclDocString);
		GeneratedWrappedMethod.MethodFlags = GeneratedWrappedMethod.MethodFunc.InputParams.Num() > 0 ? METH_VARARGS | METH_KEYWORDS : METH_NOARGS;
		if (bIsStatic)
		{
			GeneratedWrappedMethod.MethodFlags |= METH_CLASS;
			GeneratedWrappedMethod.MethodCallback = GeneratedWrappedMethod.MethodFunc.InputParams.Num() > 0 ? PyCFunctionWithClosureCast(&FPyWrapperObject::CallClassMethodWithArgs_Impl) : PyCFunctionWithClosureCast(&FPyWrapperObject::CallClassMethodNoArgs_Impl);
		}
		else
		{
			GeneratedWrappedMethod.MethodCallback = GeneratedWrappedMethod.MethodFunc.InputParams.Num() > 0 ? PyCFunctionWithClosureCast(&FPyWrapperObject::CallMethodWithArgs_Impl) : PyCFunctionWithClosureCast(&FPyWrapperObject::CallMethodNoArgs_Impl);
		}

		// We must create a copy here because otherwise the reference will get invalidated by 
		// subsequent modifications

		const PyGenUtil::FGeneratedWrappedMethod GeneratedWrappedMethodCopy = GeneratedWrappedMethod;

		const TArray<TTuple<FSoftObjectPath, FString>> DeprecatedPythonFuncNames = PyGenUtil::GetDeprecatedFunctionPythonNames(InFunc);
		for (const TTuple<FSoftObjectPath, FString>& DeprecatedPythonFuncNamePair : DeprecatedPythonFuncNames)
		{
			const FString& DeprecatedPythonFuncName = DeprecatedPythonFuncNamePair.Value;
			FString DeprecationMessage = FString::Printf(TEXT("'%s' was renamed to '%s'."), *DeprecatedPythonFuncName, *PythonFunctionName);
			PythonMethods.Add(*DeprecatedPythonFuncName, InFunc->GetFName());
			PythonDeprecatedMethods.Add(*DeprecatedPythonFuncName, DeprecationMessage);

			PyGenUtil::FGeneratedWrappedMethod DeprecatedGeneratedWrappedMethod = GeneratedWrappedMethodCopy;
			DeprecatedGeneratedWrappedMethod.MethodName = PyGenUtil::TCHARToUTF8Buffer(*DeprecatedPythonFuncName);
			DeprecatedGeneratedWrappedMethod.MethodDoc = PyGenUtil::TCHARToUTF8Buffer(*FString::Printf(TEXT("deprecated: %s"), *DeprecationMessage)); DeprecatedGeneratedWrappedMethod.MethodFunc.DeprecationMessage = MoveTemp(DeprecationMessage); GeneratedWrappedType->Methods.TypeMethods.Add(MoveTemp(DeprecatedGeneratedWrappedMethod)); GeneratedWrappedType->FieldTracker.RegisterPythonFieldName(DeprecatedPythonFuncName, InFunc); } // Should this function also be hoisted as a struct method or operator? if (InFunc->HasMetaData(PyGenUtil::ScriptMethodMetaDataKey)) { GenerateWrappedDynamicMethod(InFunc, GeneratedWrappedMethodCopy); } if (InFunc->HasMetaData(PyGenUtil::ScriptOperatorMetaDataKey)) { GenerateWrappedOperator(InFunc, GeneratedWrappedMethodCopy); } };
1977 Объявляет — const FString PythonClassName = PyGenUtil::GetClassPythonName(InClass);
1978 Записывает в GeneratedWrappedType->TypeName значение PyGenUtil::TCHARToUTF8Buffer(*PythonClassName)
1980 Цикл — for (TFieldIterator<const FProperty> FieldIt(InClass, EFieldIteratorFlags::ExcludeSuper); FieldIt; ++FieldIt)
1982   Объявляет — const FProperty* Prop = *FieldIt;
1983   Вызывает GenerateWrappedProperty(Prop)
1986 Цикл — for (TFieldIterator<const UFunction> FieldIt(InClass, EFieldIteratorFlags::ExcludeSuper, EFieldIteratorFlags::IncludeDeprecated); FieldIt; ++FieldIt)
1988   Объявляет — const UFunction* Func = *FieldIt;
1989   Вызывает GenerateWrappedMethod(Func)
1993 Объявляет — TArray<const UClass*> Interfaces = PyGenUtil::GetExportedInterfacesForClass(InClass);
1994 Перебор — for (const UClass* Interface : Interfaces)
1996   Цикл — for (TFieldIterator<const UFunction> FieldIt(Interface, EFieldIteratorFlags::ExcludeSuper, EFieldIteratorFlags::IncludeDeprecated); FieldIt; ++FieldIt)
1998     Объявляет — const UFunction* Func = *FieldIt;
2001     Если (!InClass->FindFunctionByName(Func->GetFName(), EIncludeSuperFlag::ExcludeSuper))
2003       Вызывает GenerateWrappedMethod(Func)
2009 Объявляет — FString TypeDocString = PyGenUtil::PythonizeTooltip(PyGenUtil::ParseTooltip(PyGenUtil::GetFieldTooltip(InClass)));
2010 Если (const UClass* SuperClass = InClass->GetSuperClass())
2012   Объявляет — TSharedPtr<PyGenUtil::FGeneratedWrappedClassType> SuperGeneratedWrappedType = StaticCastSharedPtr<PyGenUtil::FGeneratedWrappedClassType>(GeneratedWrappedTypes.FindRef(SuperClass));
2013   Если (SuperGeneratedWrappedType.IsValid())
2015     Вызывает GeneratedWrappedType->PropertyDocs.Append(SuperGeneratedWrappedType->PropertyDocs)
2018 Вызывает GeneratedWrappedType->PropertyDocs.Sort(&PyGenUtil::FGeneratedWrappedPropertyDoc::SortPredicate)
2019 Вызывает PyGenUtil::AppendSourceInformationDocString(InClass, TypeDocString)
2020 Вызывает PyGenUtil::FGeneratedWrappedPropertyDoc::AppendDocString(GeneratedWrappedType->PropertyDocs, TypeDocString)
2021 Записывает в GeneratedWrappedType->TypeDoc значение PyGenUtil::TCHARToUTF8Buffer(*TypeDocString)
2023 Записывает в GeneratedWrappedType->PyType.tp_basicsize значение sizeof(FPyWrapperObject)
2024 Записывает в GeneratedWrappedType->PyType.tp_base значение SuperPyType ? SuperPyType : &PyWrapperObjectType
2025 Записывает в GeneratedWrappedType->PyType.tp_flags значение Py_TPFLAGS_DEFAULT | Py_TPFLAGS_BASETYPE
2027 Объявляет — TSharedRef<FPyWrapperObjectMetaData> ObjectMetaData = MakeShared<FPyWrapperObjectMetaData>();
2028 Записывает в ObjectMetaData->Class значение (UClass*)InClass
2029 Записывает в ObjectMetaData->PythonProperties значение MoveTemp(PythonProperties)
2030 Записывает в ObjectMetaData->PythonDeprecatedProperties значение MoveTemp(PythonDeprecatedProperties)
2031 Записывает в ObjectMetaData->PythonMethods значение MoveTemp(PythonMethods)
2032 Записывает в ObjectMetaData->PythonDeprecatedMethods значение MoveTemp(PythonDeprecatedMethods)
2034 Объявляет — FString DeprecationMessageStr;
2035 Если (PyGenUtil::IsDeprecatedClass(InClass, &DeprecationMessageStr))
2037   Записывает в ObjectMetaData->DeprecationMessage значение MoveTemp(DeprecationMessageStr)
2040 Записывает в GeneratedWrappedType->MetaData значение ObjectMetaData
2042 Если (GeneratedWrappedType->Finalize())
2044   Объявляет — PyObject* PyModule = nullptr;
2045   Объявляет — const FName UnrealModuleName = *PyGenUtil::GetFieldModule(InClass);
2046   Если (!UnrealModuleName.IsNone())
2048     Вызывает GeneratedWrappedTypesForModule.Add(UnrealModuleName, TypeRegistryName)
2049     Вызывает OutDirtyModules.Add(UnrealModuleName)
2051     Объявляет — const FString PyModuleName = PyGenUtil::GetModulePythonName(UnrealModuleName);
2054     Объявляет — FPyScopedGIL GIL;
2055     Записывает в PyModule значение PyImport_AddModule(TCHAR_TO_UTF8(*PyModuleName))
2057     Вызывает Py_INCREF(&GeneratedWrappedType->PyType)
2058     Вызывает PyModule_AddObject(PyModule, GeneratedWrappedType->PyType.tp_name, (PyObject*)&GeneratedWrappedType->PyType)
2061   Вызывает RegisterWrappedClassType(TypeRegistryName, &GeneratedWrappedType->PyType, !bIsBlueprintGeneratedType)
2064   Объявляет — const TArray<TTuple<FSoftObjectPath, FString>> DeprecatedPythonClassNames = PyGenUtil::GetDeprecatedClassPythonNames(InClass);
2065   Перебор — for (const TTuple<FSoftObjectPath, FString>& DeprecatedPythonClassNamePair : DeprecatedPythonClassNames)
2067     Объявляет — const FString& DeprecatedPythonClassName = DeprecatedPythonClassNamePair.Value;
2068     Объявляет — FString DeprecationMessage = FString::Printf(TEXT("'%s' was renamed to '%s'."), *DeprecatedPythonClassName, *PythonClassName);
2070     Объявляет — const FSoftObjectPath& DeprecatedTypeRegistryName = DeprecatedPythonClassNamePair.Key;
2071     Если (GeneratedWrappedTypes.Contains(DeprecatedTypeRegistryName))
2073       Вызывает REPORT_PYTHON_GENERATION_ISSUE(Warning, TEXT("Deprecated class name '%s' conflicted with an existing type!"), *DeprecatedTypeRegistryName.ToString())
2074       Переходит к следующей итерации — continue;
2077     Объявляет — TSharedRef<PyGenUtil::FGeneratedWrappedClassType> DeprecatedGeneratedWrappedType = MakeShared<PyGenUtil::FGeneratedWrappedClassType>();
2078     Вызывает GeneratedWrappedTypes.Add(DeprecatedTypeRegistryName, DeprecatedGeneratedWrappedType)
2080     Записывает в DeprecatedGeneratedWrappedType->TypeName значение PyGenUtil::TCHARToUTF8Buffer(*DeprecatedPythonClassName)
2081     Записывает в DeprecatedGeneratedWrappedType->TypeDoc значение PyGenUtil::TCHARToUTF8Buffer(*FString::Printf(TEXT("deprecated: %s"), *DeprecationMessage))
2082     Записывает в DeprecatedGeneratedWrappedType->PyType.tp_basicsize значение sizeof(FPyWrapperObject)
2083     Записывает в DeprecatedGeneratedWrappedType->PyType.tp_base значение &GeneratedWrappedType->PyType
2084     Записывает в DeprecatedGeneratedWrappedType->PyType.tp_flags значение Py_TPFLAGS_DEFAULT | Py_TPFLAGS_BASETYPE
2086     Объявляет — TSharedRef<FPyWrapperObjectMetaData> DeprecatedObjectMetaData = MakeShared<FPyWrapperObjectMetaData>(*ObjectMetaData);
2087     Записывает в DeprecatedObjectMetaData->DeprecationMessage значение MoveTemp(DeprecationMessage)
2088     Записывает в DeprecatedGeneratedWrappedType->MetaData значение DeprecatedObjectMetaData
2090     Если (DeprecatedGeneratedWrappedType->Finalize())
2092       Если (!UnrealModuleName.IsNone())
2094         Вызывает GeneratedWrappedTypesForModule.Add(UnrealModuleName, DeprecatedTypeRegistryName)
2097         Объявляет — FPyScopedGIL GIL;
2098         Вызывает check(PyModule)
2100         Вызывает Py_INCREF(&DeprecatedGeneratedWrappedType->PyType)
2101         Вызывает PyModule_AddObject(PyModule, DeprecatedGeneratedWrappedType->PyType.tp_name, (PyObject*)&DeprecatedGeneratedWrappedType->PyType)
2104       Вызывает RegisterWrappedClassType(DeprecatedTypeRegistryName, &DeprecatedGeneratedWrappedType->PyType, !bIsBlueprintGeneratedType)
2106     Иначе
2108       Вызывает REPORT_PYTHON_GENERATION_ISSUE(Fatal, TEXT("Failed to generate Python glue code for deprecated class '%s'!"), *DeprecatedTypeRegistryName.ToString())
2112   Записывает в GeneratedWrappedType->bIsReadyForUse значение true
2113   Возвращает &GeneratedWrappedType->PyType
2116 Вызывает REPORT_PYTHON_GENERATION_ISSUE(Fatal, TEXT("Failed to generate Python glue code for class '%s'!"), *InClass->GetPathName())
2117 Возвращает nullptr
```

<a id="sym-317088"></a>

## FPyWrapperTypeRegistry::GenerateWrappedClassType::__anon4abbb9bd1902

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 1373 · function

```
FPyWrapperTypeRegistry::GenerateWrappedClassType::__anon4abbb9bd1902()
```

Лямбда AST · строки 1373–1375

```
1372 Захват лямбды — []
1374 Возвращает MakeShared<PyGenUtil::FGeneratedWrappedClassType>()
```

<a id="sym-317089"></a>

## FPyWrapperTypeRegistry::GenerateWrappedClassType::__anon4abbb9bd1a02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 1409 · function

```
FPyWrapperTypeRegistry::GenerateWrappedClassType::__anon4abbb9bd1a02(const FProperty* InProp)
```

Лямбда AST · строки 1409–1476

```
1408 Захват лямбды — [this, InClass, &PythonProperties, &PythonDeprecatedProperties, &GeneratedWrappedType, &OutGeneratedWrappedTypeReferences]
1410 Объявляет — const bool bExportPropertyToScript = PyGenUtil::ShouldExportProperty(InProp);
1411 Объявляет — const bool bExportPropertyToEditor = PyGenUtil::ShouldExportEditorOnlyProperty(InProp);
1413 Если (bExportPropertyToScript || bExportPropertyToEditor)
1415   Вызывает GatherWrappedTypesForPropertyReferences(InProp, OutGeneratedWrappedTypeReferences)
1417   Объявляет — const PyGenUtil::FGeneratedWrappedPropertyDoc& GeneratedPropertyDoc = GeneratedWrappedType->PropertyDocs[GeneratedWrappedType->PropertyDocs.Emplace(InProp)];
1418   Вызывает PythonProperties.Add(*GeneratedPropertyDoc.PythonPropName, InProp->GetFName())
1420   Объявляет — int32 GeneratedWrappedGetSetIndex = INDEX_NONE;
1421   Если (bExportPropertyToScript)
1423     Записывает в GeneratedWrappedGetSetIndex значение GeneratedWrappedType->GetSets.TypeGetSets.AddDefaulted()
1425     Объявляет — auto FindGetSetFunction = [InClass, InProp](const FName& InKey) -> const UFunction* { const FString GetSetName = InProp->GetMetaData(InKey); if (!GetSetName.IsEmpty()) { const UFunction* GetSetFunc = InClass->FindFunctionByName(*GetSetName); if (!GetSetFunc) { REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Property '%s.%s' is marked as '%s' but the function '%s' could not be found."), *InClass->GetPathName(), *InProp->GetName(), *InKey.ToString(), *GetSetName); } return GetSetFunc; } return nullptr; };
1440     Объявляет — PyGenUtil::FGeneratedWrappedGetSet& GeneratedWrappedGetSet = GeneratedWrappedType->GetSets.TypeGetSets[GeneratedWrappedGetSetIndex];
1441     Записывает в GeneratedWrappedGetSet.GetSetName значение PyGenUtil::TCHARToUTF8Buffer(*GeneratedPropertyDoc.PythonPropName)
1442     Записывает в GeneratedWrappedGetSet.GetSetDoc значение PyGenUtil::TCHARToUTF8Buffer(*GeneratedPropertyDoc.DocString)
1443     Вызывает GeneratedWrappedGetSet.Prop.SetProperty(InProp)
1444     Вызывает GeneratedWrappedGetSet.GetFunc.SetFunction(FindGetSetFunction(PyGenUtil::BlueprintGetterMetaDataKey))
1445     Вызывает GeneratedWrappedGetSet.SetFunc.SetFunction(FindGetSetFunction(PyGenUtil::BlueprintSetterMetaDataKey))
1446     Записывает в GeneratedWrappedGetSet.GetCallback значение (getter)&FPyWrapperObject::Getter_Impl
1447     Записывает в GeneratedWrappedGetSet.SetCallback значение (setter)&FPyWrapperObject::Setter_Impl
1448     Если (GeneratedWrappedGetSet.Prop.DeprecationMessage.IsSet())
1450       Вызывает PythonDeprecatedProperties.Add(*GeneratedPropertyDoc.PythonPropName, GeneratedWrappedGetSet.Prop.DeprecationMessage.GetValue())
1453     Вызывает GeneratedWrappedType->FieldTracker.RegisterPythonFieldName(GeneratedPropertyDoc.PythonPropName, InProp)
1456   Объявляет — const TArray<TTuple<FSoftObjectPath, FString>> DeprecatedPythonPropNames = PyGenUtil::GetDeprecatedPropertyPythonNames(InProp);
1457   Перебор — for (const TTuple<FSoftObjectPath, FString>& DeprecatedPythonPropNamePair : DeprecatedPythonPropNames)
1459     Объявляет — const FString& DeprecatedPythonPropName = DeprecatedPythonPropNamePair.Value;
1460     Объявляет — FString DeprecationMessage = FString::Printf(TEXT("'%s' was renamed to '%s'."), *DeprecatedPythonPropName, *GeneratedPropertyDoc.PythonPropName);
1461     Вызывает PythonProperties.Add(*DeprecatedPythonPropName, InProp->GetFName())
1462     Вызывает PythonDeprecatedProperties.Add(*DeprecatedPythonPropName, DeprecationMessage)
1464     Если (GeneratedWrappedGetSetIndex != INDEX_NONE)
1466       Объявляет — PyGenUtil::FGeneratedWrappedGetSet DeprecatedGeneratedWrappedGetSet = GeneratedWrappedType->GetSets.TypeGetSets[GeneratedWrappedGetSetIndex];
1467       Записывает в DeprecatedGeneratedWrappedGetSet.GetSetName значение PyGenUtil::TCHARToUTF8Buffer(*DeprecatedPythonPropName)
1468       Записывает в DeprecatedGeneratedWrappedGetSet.GetSetDoc значение PyGenUtil::TCHARToUTF8Buffer(*FString::Printf(TEXT("deprecated: %s"), *DeprecationMessage))
1469       Записывает в DeprecatedGeneratedWrappedGetSet.Prop.DeprecationMessage значение MoveTemp(DeprecationMessage)
1470       Вызывает GeneratedWrappedType->GetSets.TypeGetSets.Add(MoveTemp(DeprecatedGeneratedWrappedGetSet))
1472       Вызывает GeneratedWrappedType->FieldTracker.RegisterPythonFieldName(DeprecatedPythonPropName, InProp)
```

<a id="sym-317090"></a>

## FPyWrapperTypeRegistry::GenerateWrappedClassType::__anon4abbb9bd1a02::__anon4abbb9bd1b02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 1426 · function

```
const UFunction * FPyWrapperTypeRegistry::GenerateWrappedClassType::__anon4abbb9bd1a02::__anon4abbb9bd1b02(const FName& InKey)
```

Лямбда AST · строки 1426–1438

```
1425 Захват лямбды — [InClass, InProp]
1427 Объявляет — const FString GetSetName = InProp->GetMetaData(InKey);
1428 Если (!GetSetName.IsEmpty())
1430   Объявляет — const UFunction* GetSetFunc = InClass->FindFunctionByName(*GetSetName);
1431   Если (!GetSetFunc)
1433     Вызывает REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Property '%s.%s' is marked as '%s' but the function '%s' could not be found."), *InClass->GetPathName(), *InProp->GetName(), *InKey.ToString(), *GetSetName)
1435   Возвращает GetSetFunc
1437 Возвращает nullptr
```

<a id="sym-317091"></a>

## FPyWrapperTypeRegistry::GenerateWrappedClassType::__anon4abbb9bd1c02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 1479 · function

```
FPyWrapperTypeRegistry::GenerateWrappedClassType::__anon4abbb9bd1c02(const UFunction* InFunc, const PyGenUtil::FGeneratedWrappedMethod& InTypeMethod)
```

Лямбда AST · строки 1479–1696

```
1478 Захват лямбды — [this, &OutGeneratedWrappedTypeReferences, &OutDirtyModules, &CallOnceUnlocked]
1481 Если (!InFunc->HasAnyFunctionFlags(FUNC_Static))
1483   Вызывает REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Non-static function '%s.%s' is marked as 'ScriptMethod' but only static functions can be hoisted."), *InFunc->GetOwnerClass()->GetPathName(), *InFunc->GetName())
1484   Завершает вызов без значения
1487 Объявляет — static auto IsStructOrObjectProperty = [](const FProperty* InProp) { return InProp && (InProp->IsA<FStructProperty>() || InProp->IsA<FObjectPropertyBase>()); };
1490 Объявляет — PyGenUtil::FGeneratedWrappedMethodParameter SelfParam;
1491 Если (InTypeMethod.MethodFunc.InputParams.Num() > 0 && IsStructOrObjectProperty(InTypeMethod.MethodFunc.InputParams[0].ParamProp))
1493   Записывает в SelfParam значение InTypeMethod.MethodFunc.InputParams[0]
1495 Если (!SelfParam.ParamProp)
1498   Объявляет — const FProperty* PropertyPossiblyMissingMacro = nullptr;
1499   Цикл — for (TFieldIterator<const FProperty> ParamIt(InFunc); ParamIt; )
1501     Объявляет — const FProperty* Param = *ParamIt;
1502     Если (PyUtil::IsOutputParameter(Param) && !PyUtil::IsInputParameter(Param) && !Param->HasAnyPropertyFlags(CPF_ReturnParm) && IsStructOrObjectProperty(Param))
1504       Записывает в PropertyPossiblyMissingMacro значение Param
1506     Выходит из ближайшего цикла или switch — break;
1509   Вызывает REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Function '%s.%s' is marked as 'ScriptMethod' but doesn't contain a valid struct or object as its first argument.%s"), *InFunc->GetOwnerClass()->GetPathName(), *InFunc->GetName(), PropertyPossiblyMissingMacro ? TEXT(" UPARAM(ref) may be missing on the first argument.") : TEXT(""))
1510   Завершает вызов без значения
1512 Если (const FObjectPropertyBase* SelfPropObj = CastField<FObjectPropertyBase>(SelfParam.ParamProp))
1514   Если (SelfPropObj->PropertyClass->IsChildOf(InFunc->GetOwnerClass()))
1516     Вызывает REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Function '%s.%s' is marked as 'ScriptMethod' but the object argument type (%s) is a child of the the class type of the static function. This is not allowed."), *InFunc->GetOwnerClass()->GetPathName(), *InFunc->GetName(), *SelfPropObj->PropertyClass->GetPathName())
1517     Завершает вызов без значения
1521 Объявляет — const FString PythonStructMethodName = PyGenUtil::GetScriptMethodPythonName(InFunc);
1522 Объявляет — TArray<TUniqueObj<PyGenUtil::FGeneratedWrappedDynamicMethod>, TInlineAllocator<4>> DynamicMethodDefs;
1525 Объявляет — PyGenUtil::FGeneratedWrappedDynamicMethod& GeneratedWrappedDynamicMethod = DynamicMethodDefs.AddDefaulted_GetRef().Get();
1526 Записывает в static_cast<PyGenUtil::FGeneratedWrappedMethod&>(GeneratedWrappedDynamicMethod) значение InTypeMethod
1527 Записывает в GeneratedWrappedDynamicMethod.SelfParam значение SelfParam
1530 Записывает в GeneratedWrappedDynamicMethod.MethodName значение PyGenUtil::TCHARToUTF8Buffer(*PythonStructMethodName)
1533 Вызывает GeneratedWrappedDynamicMethod.MethodFunc.InputParams.RemoveAt(0, EAllowShrinking::No)
1537 Если (PyUtil::IsOutputParameter(SelfParam.ParamProp))
1539   Цикл — for (auto OutParamIt = GeneratedWrappedDynamicMethod.MethodFunc.OutputParams.CreateIterator(); OutParamIt; ++OutParamIt)
1541     Если (SelfParam.ParamProp == OutParamIt->ParamProp)
1543       Записывает в GeneratedWrappedDynamicMethod.SelfReturn значение MoveTemp(*OutParamIt)
1544       Вызывает OutParamIt.RemoveCurrent()
1545       Выходит из ближайшего цикла или switch — break;
1551 Если (InFunc->HasMetaData(PyGenUtil::ScriptMethodSelfReturnMetaDataKey))
1553   Если (GeneratedWrappedDynamicMethod.SelfReturn.ParamProp)
1555     Вызывает REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Function '%s.%s' is marked as 'ScriptMethodSelfReturn' but the 'self' argument is also marked as UPARAM(ref). This is not allowed."), *InFunc->GetOwnerClass()->GetPathName(), *InFunc->GetName())
1556     Завершает вызов без значения
1558   Иначе
1558     Если (GeneratedWrappedDynamicMethod.MethodFunc.OutputParams.Num() == 0 || !GeneratedWrappedDynamicMethod.MethodFunc.OutputParams[0].ParamProp->HasAnyPropertyFlags(CPF_ReturnParm))
1560       Вызывает REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Function '%s.%s' is marked as 'ScriptMethodSelfReturn' but has no return value."), *InFunc->GetOwnerClass()->GetPathName(), *InFunc->GetName())
1561       Завершает вызов без значения
1563     Иначе
1563       Если (!SelfParam.ParamProp->IsA<FStructProperty>())
1565         Вызывает REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Function '%s.%s' is marked as 'ScriptMethodSelfReturn' but the 'self' argument is not a struct."), *InFunc->GetOwnerClass()->GetPathName(), *InFunc->GetName())
1566         Завершает вызов без значения
1568       Иначе
1568         Если (!GeneratedWrappedDynamicMethod.MethodFunc.OutputParams[0].ParamProp->IsA<FStructProperty>())
1570           Вызывает REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Function '%s.%s' is marked as 'ScriptMethodSelfReturn' but the return value is not a struct."), *InFunc->GetOwnerClass()->GetPathName(), *InFunc->GetName())
1571           Завершает вызов без значения
1573         Иначе
1573           Если (CastFieldChecked<const FStructProperty>(GeneratedWrappedDynamicMethod.MethodFunc.OutputParams[0].ParamProp)->Struct != CastFieldChecked<const FStructProperty>(SelfParam.ParamProp)->Struct)
1575             Вызывает REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Function '%s.%s' is marked as 'ScriptMethodSelfReturn' but the return value is not the same type as the 'self' argument."), *InFunc->GetOwnerClass()->GetPathName(), *InFunc->GetName())
1576             Завершает вызов без значения
1578           Иначе
1580             Записывает в GeneratedWrappedDynamicMethod.SelfReturn значение MoveTemp(GeneratedWrappedDynamicMethod.MethodFunc.OutputParams[0])
1581             Вызывает GeneratedWrappedDynamicMethod.MethodFunc.OutputParams.RemoveAt(0, EAllowShrinking::No)
1586 Если (!GeneratedWrappedDynamicMethod.SelfReturn.ParamProp && InFunc->HasMetaData(PyGenUtil::ScriptMethodMutableMetaDataKey))
1588   Если (!SelfParam.ParamProp->IsA<FStructProperty>())
1590     Вызывает REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Function '%s.%s' is marked as 'ScriptMethodMutable' but the 'self' argument is not a struct."), *InFunc->GetOwnerClass()->GetPathName(), *InFunc->GetName())
1591     Завершает вызов без значения
1593   Записывает в GeneratedWrappedDynamicMethod.SelfReturn значение SelfParam
1597 Объявляет — const bool bIsStaticOverride = false;
1598 Объявляет — TSet<FName> ParamsToIgnore;
1599 Вызывает ParamsToIgnore.Add(SelfParam.ParamProp->GetFName())
1602 Объявляет — FString PythonStructMethodDocString = PyGenUtil::BuildFunctionDocString(InFunc, PythonStructMethodName, GeneratedWrappedDynamicMethod.MethodFunc.InputParams, GeneratedWrappedDynamicMethod.MethodFunc.OutputParams, &bIsStaticOverride);
1603 Обновляет PythonStructMethodDocString операцией += с LINE_TERMINATOR
1604 Обновляет PythonStructMethodDocString операцией += с PyGenUtil::PythonizeFunctionTooltip(PyGenUtil::ParseTooltip(PyGenUtil::GetFieldTooltip(InFunc)), InFunc, ParamsToIgnore)
1605 Записывает в GeneratedWrappedDynamicMethod.MethodDoc значение PyGenUtil::TCHARToUTF8Buffer(*PythonStructMethodDocString)
1608 Записывает в GeneratedWrappedDynamicMethod.MethodFlags значение GeneratedWrappedDynamicMethod.MethodFunc.InputParams.Num() > 0 ? METH_VARARGS | METH_KEYWORDS : METH_NOARGS
1611 Записывает в GeneratedWrappedDynamicMethod.MethodCallback значение nullptr
1612 Если (SelfParam.ParamProp->IsA<FObjectPropertyBase>())
1614   Записывает в GeneratedWrappedDynamicMethod.MethodCallback значение GeneratedWrappedDynamicMethod.MethodFunc.InputParams.Num() > 0 ? PyCFunctionWithClosureCast(&FPyWrapperObject::CallDynamicMethodWithArgs_Impl) : PyCFunctionWithClosureCast(&FPyWrapperObject::CallDynamicMethodNoArgs_Impl)
1616 Иначе
1616   Если (SelfParam.ParamProp->IsA<FStructProperty>())
1618     Записывает в GeneratedWrappedDynamicMethod.MethodCallback значение GeneratedWrappedDynamicMethod.MethodFunc.InputParams.Num() > 0 ? PyCFunctionWithClosureCast(&FPyWrapperStruct::CallDynamicMethodWithArgs_Impl) : PyCFunctionWithClosureCast(&FPyWrapperStruct::CallDynamicMethodNoArgs_Impl)
1622 Объявляет — const TArray<TTuple<FSoftObjectPath, FString>> DeprecatedPythonStructMethodNames = PyGenUtil::GetDeprecatedScriptMethodPythonNames(InFunc);
1623 Перебор — for (const TTuple<FSoftObjectPath, FString>& DeprecatedPythonStructMethodNamePair : DeprecatedPythonStructMethodNames)
1625   Объявляет — const FString& DeprecatedPythonStructMethodName = DeprecatedPythonStructMethodNamePair.Value;
1626   Объявляет — FString DeprecationMessage = FString::Printf(TEXT("'%s' was renamed to '%s'."), *DeprecatedPythonStructMethodName, *PythonStructMethodName);
1628   Объявляет — PyGenUtil::FGeneratedWrappedDynamicMethod& DeprecatedGeneratedWrappedMethod = DynamicMethodDefs.AddDefaulted_GetRef().Get();
1629   Записывает в DeprecatedGeneratedWrappedMethod значение GeneratedWrappedDynamicMethod
1630   Записывает в DeprecatedGeneratedWrappedMethod.MethodName значение PyGenUtil::TCHARToUTF8Buffer(*DeprecatedPythonStructMethodName)
1631   Записывает в DeprecatedGeneratedWrappedMethod.MethodDoc значение PyGenUtil::TCHARToUTF8Buffer(*FString::Printf(TEXT("deprecated: %s"), *DeprecationMessage))
1632   Записывает в DeprecatedGeneratedWrappedMethod.MethodFunc.DeprecationMessage значение MoveTemp(DeprecationMessage)
1636 Если (SelfParam.ParamProp->IsA<FObjectPropertyBase>())
1638   Вызывает CallOnceUnlocked.Emplace( [this, SelfParam, &OutGeneratedWrappedTypeReferences, &OutDirtyModules, DynamicMethodDefs = MoveTemp(DynamicMethodDefs), InFunc]() mutable { // Ensure that we've generated a finalized Python type for this class since we'll be adding this function as a dynamic method on that type const UClass* HostedClass = CastFieldChecked<const FObjectPropertyBase>(SelfParam.ParamProp)->PropertyClass; if (!GenerateWrappedClassType(HostedClass, OutGeneratedWrappedTypeReferences, OutDirtyModules, EPyTypeGenerationFlags::ForceShouldExport)) { return; } { // Find the wrapped type for the class as that's what we'll actually add the dynamic method to TSharedPtr<PyGenUtil::FGeneratedWrappedClassType> HostedClassGeneratedWrappedType = StaticCastSharedPtr<PyGenUtil::FGeneratedWrappedClassType>(GeneratedWrappedTypes.FindRef(HostedClass)); check(HostedClassGeneratedWrappedType.IsValid()); UE::TUniqueLock ScopedLock(HostedClassGeneratedWrappedType->Lock); // Add the dynamic methods to the class for (TUniqueObj<PyGenUtil::FGeneratedWrappedDynamicMethod>& GeneratedWrappedDynamicMethodToAdd : DynamicMethodDefs) { HostedClassGeneratedWrappedType->FieldTracker.RegisterPythonFieldName(UTF8_TO_TCHAR(GeneratedWrappedDynamicMethodToAdd->MethodName.GetData()), InFunc); HostedClassGeneratedWrappedType->AddDynamicMethod(MoveTemp(GeneratedWrappedDynamicMethodToAdd.Get())); } } } )
1664 Иначе
1664   Если (SelfParam.ParamProp->IsA<FStructProperty>())
1666     Вызывает CallOnceUnlocked.Emplace( [this, SelfParam, &OutGeneratedWrappedTypeReferences, &OutDirtyModules, DynamicMethodDefs = MoveTemp(DynamicMethodDefs), InFunc]() mutable { // Ensure that we've generated a finalized Python type for this struct since we'll be adding this function as a dynamic method on that type const UScriptStruct* HostedStruct = CastFieldChecked<const FStructProperty>(SelfParam.ParamProp)->Struct; if (!GenerateWrappedStructType(HostedStruct, OutGeneratedWrappedTypeReferences, OutDirtyModules, EPyTypeGenerationFlags::ForceShouldExport)) { return; } { // Find the wrapped type for the struct as that's what we'll actually add the dynamic method to TSharedPtr<PyGenUtil::FGeneratedWrappedStructType> HostedStructGeneratedWrappedType = StaticCastSharedPtr<PyGenUtil::FGeneratedWrappedStructType>(GeneratedWrappedTypes.FindRef(HostedStruct)); check(HostedStructGeneratedWrappedType.IsValid()); UE::TUniqueLock ScopedLock(HostedStructGeneratedWrappedType->Lock); // Add the dynamic methods to the struct for (TUniqueObj<PyGenUtil::FGeneratedWrappedDynamicMethod>& GeneratedWrappedDynamicMethodToAdd : DynamicMethodDefs) { HostedStructGeneratedWrappedType->FieldTracker.RegisterPythonFieldName(UTF8_TO_TCHAR(GeneratedWrappedDynamicMethodToAdd->MethodName.GetData()), InFunc); HostedStructGeneratedWrappedType->AddDynamicMethod(MoveTemp(GeneratedWrappedDynamicMethodToAdd.Get())); } } } )
1692   Иначе
1694     Вызывает checkf(false, TEXT("Unexpected SelfParam type!"))
```

<a id="sym-317092"></a>

## FPyWrapperTypeRegistry::GenerateWrappedClassType::__anon4abbb9bd1c02::__anon4abbb9bd1d02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 1487 · function

```
FPyWrapperTypeRegistry::GenerateWrappedClassType::__anon4abbb9bd1c02::__anon4abbb9bd1d02(const FProperty* InProp)
```

Лямбда AST · строки 1487–1487

```
1487 Захват лямбды — []
1487 Возвращает InProp && (InProp->IsA<FStructProperty>() || InProp->IsA<FObjectPropertyBase>())
```

<a id="sym-317093"></a>

## FPyWrapperTypeRegistry::GenerateWrappedClassType::__anon4abbb9bd1c02::__anon4abbb9bd1e02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 1640 · function

```
FPyWrapperTypeRegistry::GenerateWrappedClassType::__anon4abbb9bd1c02::__anon4abbb9bd1e02()
```

Лямбда AST · строки 1640–1661

```
1639 Захват лямбды — [this, SelfParam, &OutGeneratedWrappedTypeReferences, &OutDirtyModules, DynamicMethodDefs = MoveTemp(DynamicMethodDefs), InFunc]
1642 Объявляет — const UClass* HostedClass = CastFieldChecked<const FObjectPropertyBase>(SelfParam.ParamProp)->PropertyClass;
1643 Если (!GenerateWrappedClassType(HostedClass, OutGeneratedWrappedTypeReferences, OutDirtyModules, EPyTypeGenerationFlags::ForceShouldExport))
1645   Завершает вызов без значения
1650 Объявляет — TSharedPtr<PyGenUtil::FGeneratedWrappedClassType> HostedClassGeneratedWrappedType = StaticCastSharedPtr<PyGenUtil::FGeneratedWrappedClassType>(GeneratedWrappedTypes.FindRef(HostedClass));
1651 Вызывает check(HostedClassGeneratedWrappedType.IsValid())
1653 Объявляет — UE::TUniqueLock ScopedLock(HostedClassGeneratedWrappedType->Lock);
1655 Перебор — for (TUniqueObj<PyGenUtil::FGeneratedWrappedDynamicMethod>& GeneratedWrappedDynamicMethodToAdd : DynamicMethodDefs)
1657   Вызывает HostedClassGeneratedWrappedType->FieldTracker.RegisterPythonFieldName(UTF8_TO_TCHAR(GeneratedWrappedDynamicMethodToAdd->MethodName.GetData()), InFunc)
1658   Вызывает HostedClassGeneratedWrappedType->AddDynamicMethod(MoveTemp(GeneratedWrappedDynamicMethodToAdd.Get()))
```

<a id="sym-317094"></a>

## FPyWrapperTypeRegistry::GenerateWrappedClassType::__anon4abbb9bd1c02::__anon4abbb9bd1f02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 1668 · function

```
FPyWrapperTypeRegistry::GenerateWrappedClassType::__anon4abbb9bd1c02::__anon4abbb9bd1f02()
```

Лямбда AST · строки 1668–1689

```
1667 Захват лямбды — [this, SelfParam, &OutGeneratedWrappedTypeReferences, &OutDirtyModules, DynamicMethodDefs = MoveTemp(DynamicMethodDefs), InFunc]
1670 Объявляет — const UScriptStruct* HostedStruct = CastFieldChecked<const FStructProperty>(SelfParam.ParamProp)->Struct;
1671 Если (!GenerateWrappedStructType(HostedStruct, OutGeneratedWrappedTypeReferences, OutDirtyModules, EPyTypeGenerationFlags::ForceShouldExport))
1673   Завершает вызов без значения
1678 Объявляет — TSharedPtr<PyGenUtil::FGeneratedWrappedStructType> HostedStructGeneratedWrappedType = StaticCastSharedPtr<PyGenUtil::FGeneratedWrappedStructType>(GeneratedWrappedTypes.FindRef(HostedStruct));
1679 Вызывает check(HostedStructGeneratedWrappedType.IsValid())
1681 Объявляет — UE::TUniqueLock ScopedLock(HostedStructGeneratedWrappedType->Lock);
1683 Перебор — for (TUniqueObj<PyGenUtil::FGeneratedWrappedDynamicMethod>& GeneratedWrappedDynamicMethodToAdd : DynamicMethodDefs)
1685   Вызывает HostedStructGeneratedWrappedType->FieldTracker.RegisterPythonFieldName(UTF8_TO_TCHAR(GeneratedWrappedDynamicMethodToAdd->MethodName.GetData()), InFunc)
1686   Вызывает HostedStructGeneratedWrappedType->AddDynamicMethod(MoveTemp(GeneratedWrappedDynamicMethodToAdd.Get()))
```

<a id="sym-317095"></a>

## FPyWrapperTypeRegistry::GenerateWrappedClassType::__anon4abbb9bd2002

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 1699 · function

```
FPyWrapperTypeRegistry::GenerateWrappedClassType::__anon4abbb9bd2002(const UFunction* InFunc, const PyGenUtil::FGeneratedWrappedMethod& InTypeMethod)
```

Лямбда AST · строки 1699–1751

```
1698 Захват лямбды — [this, &OutGeneratedWrappedTypeReferences, &OutDirtyModules, &CallOnceUnlocked]
1701 Если (!InFunc->HasAnyFunctionFlags(FUNC_Static))
1703   Вызывает REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Non-static function '%s.%s' is marked as 'ScriptOperator' but only static functions can be hoisted."), *InFunc->GetOwnerClass()->GetPathName(), *InFunc->GetName())
1704   Завершает вызов без значения
1708 Объявляет — TArray<FString> ScriptOperators;
1710 Объявляет — const FString& ScriptOperatorsStr = InFunc->GetMetaData(PyGenUtil::ScriptOperatorMetaDataKey);
1711 Вызывает ScriptOperatorsStr.ParseIntoArray(ScriptOperators, TEXT(";"))
1715 Перебор — for (const FString& ScriptOperator : ScriptOperators)
1717   Объявляет — PyGenUtil::FGeneratedWrappedOperatorSignature OpSignature;
1718   Если (!PyGenUtil::FGeneratedWrappedOperatorSignature::StringToSignature(*ScriptOperator, OpSignature))
1720     Вызывает REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Function '%s.%s' is marked as 'ScriptOperator' but uses an unknown operator type '%s'."), *InFunc->GetOwnerClass()->GetPathName(), *InFunc->GetName(), *ScriptOperator)
1721     Переходит к следующей итерации — continue;
1724   Объявляет — PyGenUtil::FGeneratedWrappedOperatorFunction OpFunc;
1726   Объявляет — FString SignatureError;
1727   Если (!OpFunc.SetFunction(InTypeMethod.MethodFunc, OpSignature, &SignatureError))
1729     Вызывает REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Function '%s.%s' is marked as 'ScriptOperator' but has an invalid signature for the '%s' operator: %s."), *InFunc->GetOwnerClass()->GetPathName(), *InFunc->GetName(), *ScriptOperator, *SignatureError)
1730     Переходит к следующей итерации — continue;
1734   Вызывает CallOnceUnlocked.Emplace( [this, &OutGeneratedWrappedTypeReferences, &OutDirtyModules, OpFunc, OpSignature]() mutable { // Ensure that we've generated a finalized Python type for this struct since we'll be adding this function as a operator on that type const UScriptStruct* HostedStruct = CastFieldChecked<const FStructProperty>(OpFunc.SelfParam.ParamProp)->Struct; if (GenerateWrappedStructType(HostedStruct, OutGeneratedWrappedTypeReferences, OutDirtyModules, EPyTypeGenerationFlags::ForceShouldExport)) { // Find the wrapped type for the struct as that's what we'll actually add the operator to (via its meta-data) TSharedPtr<PyGenUtil::FGeneratedWrappedStructType> HostedStructGeneratedWrappedType = StaticCastSharedPtr<PyGenUtil::FGeneratedWrappedStructType>(GeneratedWrappedTypes.FindRef(HostedStruct)); check(HostedStructGeneratedWrappedType.IsValid()); UE::TUniqueLock ScopedLock(HostedStructGeneratedWrappedType->Lock); StaticCastSharedPtr<FPyWrapperStructMetaData>(HostedStructGeneratedWrappedType->MetaData)->OpStacks[(int32)OpSignature.OpType].Funcs.Add(MoveTemp(OpFunc)); } } )
```

<a id="sym-317096"></a>

## FPyWrapperTypeRegistry::GenerateWrappedClassType::__anon4abbb9bd2002::__anon4abbb9bd2102

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 1736 · function

```
FPyWrapperTypeRegistry::GenerateWrappedClassType::__anon4abbb9bd2002::__anon4abbb9bd2102()
```

Лямбда AST · строки 1736–1748

```
1735 Захват лямбды — [this, &OutGeneratedWrappedTypeReferences, &OutDirtyModules, OpFunc, OpSignature]
1738 Объявляет — const UScriptStruct* HostedStruct = CastFieldChecked<const FStructProperty>(OpFunc.SelfParam.ParamProp)->Struct;
1739 Если (GenerateWrappedStructType(HostedStruct, OutGeneratedWrappedTypeReferences, OutDirtyModules, EPyTypeGenerationFlags::ForceShouldExport))
1742   Объявляет — TSharedPtr<PyGenUtil::FGeneratedWrappedStructType> HostedStructGeneratedWrappedType = StaticCastSharedPtr<PyGenUtil::FGeneratedWrappedStructType>(GeneratedWrappedTypes.FindRef(HostedStruct));
1743   Вызывает check(HostedStructGeneratedWrappedType.IsValid())
1745   Объявляет — UE::TUniqueLock ScopedLock(HostedStructGeneratedWrappedType->Lock);
1746   Вызывает StaticCastSharedPtr<FPyWrapperStructMetaData>(HostedStructGeneratedWrappedType->MetaData)->OpStacks[(int32)OpSignature.OpType].Funcs.Add(MoveTemp(OpFunc))
```

<a id="sym-317097"></a>

## FPyWrapperTypeRegistry::GenerateWrappedClassType::__anon4abbb9bd2202

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 1754 · function

```
FPyWrapperTypeRegistry::GenerateWrappedClassType::__anon4abbb9bd2202(const UFunction* InFunc)
```

Лямбда AST · строки 1754–1891

```
1753 Захват лямбды — [this, &GeneratedWrappedType, &OutGeneratedWrappedTypeReferences, &OutDirtyModules, &CallOnceUnlocked]
1756 Если (!InFunc->HasAnyFunctionFlags(FUNC_Static))
1758   Вызывает REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Non-static function '%s.%s' is marked as 'ScriptConstant' but only static functions can be hoisted."), *InFunc->GetOwnerClass()->GetPathName(), *InFunc->GetName())
1759   Завершает вызов без значения
1763 Объявляет — const UObject* HostType = nullptr;
1764 Если (InFunc->HasMetaData(PyGenUtil::ScriptConstantHostMetaDataKey))
1766   Объявляет — const FString ConstantOwnerName = InFunc->GetMetaData(PyGenUtil::ScriptConstantHostMetaDataKey);
1767   Записывает в HostType значение UClass::TryFindTypeSlow<UStruct>(ConstantOwnerName)
1768   Если (HostType && !(HostType->IsA<UClass>() || HostType->IsA<UScriptStruct>()))
1770     Записывает в HostType значение nullptr
1772   Если (!HostType)
1774     Вызывает REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Function '%s.%s' is marked as 'ScriptConstantHost' but the host '%s' could not be found."), *InFunc->GetOwnerClass()->GetPathName(), *InFunc->GetName(), *ConstantOwnerName)
1775     Завершает вызов без значения
1778 Если (const UClass* HostClass = Cast<UClass>(HostType))
1780   Если (HostClass->IsChildOf(InFunc->GetOwnerClass()))
1782     Вызывает REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Function '%s.%s' is marked as 'ScriptConstantHost' but the host type (%s) is a child of the class type of the static function. This is not allowed."), *InFunc->GetOwnerClass()->GetPathName(), *InFunc->GetName(), *HostClass->GetPathName())
1783     Завершает вызов без значения
1788 Объявляет — PyGenUtil::FGeneratedWrappedFunction ConstantFunc;
1789 Вызывает ConstantFunc.SetFunction(InFunc)
1790 Если (ConstantFunc.InputParams.Num() != 0 || ConstantFunc.OutputParams.Num() != 1)
1792   Вызывает REPORT_PYTHON_GENERATION_ISSUE(Error, TEXT("Function '%s.%s' is marked as 'ScriptConstant' but has an invalid signature (it must return a value and take no arguments)."), *InFunc->GetOwnerClass()->GetPathName(), *InFunc->GetName())
1793   Завершает вызов без значения
1796 Объявляет — const FString PythonConstantName = PyGenUtil::GetScriptConstantPythonName(InFunc);
1797 Объявляет — TArray<TUniqueObj<PyGenUtil::FGeneratedWrappedConstant>, TInlineAllocator<4>> ConstantDefs;
1800 Объявляет — PyGenUtil::FGeneratedWrappedConstant& GeneratedWrappedConstant = ConstantDefs.AddDefaulted_GetRef().Get();
1801 Записывает в GeneratedWrappedConstant.ConstantName значение PyGenUtil::TCHARToUTF8Buffer(*PythonConstantName)
1802 Записывает в GeneratedWrappedConstant.ConstantDoc значение PyGenUtil::TCHARToUTF8Buffer(*FString::Printf(TEXT("(%s): %s"), *PyGenUtil::GetPropertyPythonType(ConstantFunc.OutputParams[0].ParamProp), *PyGenUtil::GetFieldTooltip(InFunc)))
1803 Записывает в GeneratedWrappedConstant.ConstantFunc значение ConstantFunc
1806 Объявляет — const TArray<TTuple<FSoftObjectPath, FString>> DeprecatedPythonConstantNames = PyGenUtil::GetDeprecatedScriptConstantPythonNames(InFunc);
1807 Перебор — for (const TTuple<FSoftObjectPath, FString>& DeprecatedPythonConstantNamePair : DeprecatedPythonConstantNames)
1809   Объявляет — const FString& DeprecatedPythonConstantName = DeprecatedPythonConstantNamePair.Value;
1810   Объявляет — FString DeprecationMessage = FString::Printf(TEXT("'%s' was renamed to '%s'."), *DeprecatedPythonConstantName, *PythonConstantName);
1812   Объявляет — PyGenUtil::FGeneratedWrappedConstant& DeprecatedGeneratedWrappedConstant = ConstantDefs.AddDefaulted_GetRef().Get();
1813   Записывает в DeprecatedGeneratedWrappedConstant значение GeneratedWrappedConstant
1814   Записывает в DeprecatedGeneratedWrappedConstant.ConstantName значение PyGenUtil::TCHARToUTF8Buffer(*DeprecatedPythonConstantName)
1815   Записывает в DeprecatedGeneratedWrappedConstant.ConstantDoc значение PyGenUtil::TCHARToUTF8Buffer(*FString::Printf(TEXT("deprecated: %s"), *DeprecationMessage))
1819 Если (HostType)
1821   Если (HostType->IsA<UClass>())
1823     Вызывает CallOnceUnlocked.Emplace( [this, &OutGeneratedWrappedTypeReferences, &OutDirtyModules, HostType, ConstantDefs = MoveTemp(ConstantDefs), InFunc]() mutable { const UClass* HostClass = CastChecked<UClass>(HostType); // Ensure that we've generated a finalized Python type for this class since we'll be adding this constant to that type if (!GenerateWrappedClassType(HostClass, OutGeneratedWrappedTypeReferences, OutDirtyModules, EPyTypeGenerationFlags::ForceShouldExport)) { return; } // Find the wrapped type for the class as that's what we'll actually add the constant to TSharedPtr<PyGenUtil::FGeneratedWrappedClassType> HostedClassGeneratedWrappedType = StaticCastSharedPtr<PyGenUtil::FGeneratedWrappedClassType>(GeneratedWrappedTypes.FindRef(HostClass)); check(HostedClassGeneratedWrappedType.IsValid()); UE::TUniqueLock ScopedLock(HostedClassGeneratedWrappedType->Lock); // Add the dynamic constants to the struct for (TUniqueObj<PyGenUtil::FGeneratedWrappedConstant>& GeneratedWrappedConstantToAdd : ConstantDefs) { HostedClassGeneratedWrappedType->FieldTracker.RegisterPythonFieldName(UTF8_TO_TCHAR(GeneratedWrappedConstantToAdd->ConstantName.GetData()), InFunc); HostedClassGeneratedWrappedType->AddDynamicConstant(MoveTemp(GeneratedWrappedConstantToAdd.Get())); } } )
1849   Иначе
1849     Если (HostType->IsA<UScriptStruct>())
1851       Вызывает CallOnceUnlocked.Emplace( [this, &OutGeneratedWrappedTypeReferences, &OutDirtyModules, HostType, ConstantDefs = MoveTemp(ConstantDefs), InFunc]() mutable { const UScriptStruct* HostStruct = CastChecked<UScriptStruct>(HostType); // Ensure that we've generated a finalized Python type for this struct since we'll be adding this constant to that type if (!GenerateWrappedStructType(HostStruct, OutGeneratedWrappedTypeReferences, OutDirtyModules, EPyTypeGenerationFlags::ForceShouldExport)) { return; } // Find the wrapped type for the struct as that's what we'll actually add the constant to TSharedPtr<PyGenUtil::FGeneratedWrappedStructType> HostedStructGeneratedWrappedType = StaticCastSharedPtr<PyGenUtil::FGeneratedWrappedStructType>(GeneratedWrappedTypes.FindRef(HostStruct)); check(HostedStructGeneratedWrappedType.IsValid()); UE::TUniqueLock ScopedLock(HostedStructGeneratedWrappedType->Lock); // Add the dynamic constants to the struct for (TUniqueObj<PyGenUtil::FGeneratedWrappedConstant>& GeneratedWrappedConstantToAdd : ConstantDefs) { HostedStructGeneratedWrappedType->FieldTracker.RegisterPythonFieldName(UTF8_TO_TCHAR(GeneratedWrappedConstantToAdd->ConstantName.GetData()), InFunc); HostedStructGeneratedWrappedType->AddDynamicConstant(MoveTemp(GeneratedWrappedConstantToAdd.Get())); } } )
1877     Иначе
1879       Вызывает checkf(false, TEXT("Unexpected HostType type!"))
1882 Иначе
1885   Перебор — for (TUniqueObj<PyGenUtil::FGeneratedWrappedConstant>& GeneratedWrappedConstantToAdd : ConstantDefs)
1887     Вызывает GeneratedWrappedType->FieldTracker.RegisterPythonFieldName(UTF8_TO_TCHAR(GeneratedWrappedConstantToAdd->ConstantName.GetData()), InFunc)
1888     Вызывает GeneratedWrappedType->Constants.TypeConstants.Add(MoveTemp(GeneratedWrappedConstantToAdd.Get()))
```

<a id="sym-317098"></a>

## FPyWrapperTypeRegistry::GenerateWrappedClassType::__anon4abbb9bd2202::__anon4abbb9bd2302

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 1825 · function

```
FPyWrapperTypeRegistry::GenerateWrappedClassType::__anon4abbb9bd2202::__anon4abbb9bd2302()
```

Лямбда AST · строки 1825–1846

```
1824 Захват лямбды — [this, &OutGeneratedWrappedTypeReferences, &OutDirtyModules, HostType, ConstantDefs = MoveTemp(ConstantDefs), InFunc]
1826 Объявляет — const UClass* HostClass = CastChecked<UClass>(HostType);
1829 Если (!GenerateWrappedClassType(HostClass, OutGeneratedWrappedTypeReferences, OutDirtyModules, EPyTypeGenerationFlags::ForceShouldExport))
1831   Завершает вызов без значения
1835 Объявляет — TSharedPtr<PyGenUtil::FGeneratedWrappedClassType> HostedClassGeneratedWrappedType = StaticCastSharedPtr<PyGenUtil::FGeneratedWrappedClassType>(GeneratedWrappedTypes.FindRef(HostClass));
1836 Вызывает check(HostedClassGeneratedWrappedType.IsValid())
1838 Объявляет — UE::TUniqueLock ScopedLock(HostedClassGeneratedWrappedType->Lock);
1841 Перебор — for (TUniqueObj<PyGenUtil::FGeneratedWrappedConstant>& GeneratedWrappedConstantToAdd : ConstantDefs)
1843   Вызывает HostedClassGeneratedWrappedType->FieldTracker.RegisterPythonFieldName(UTF8_TO_TCHAR(GeneratedWrappedConstantToAdd->ConstantName.GetData()), InFunc)
1844   Вызывает HostedClassGeneratedWrappedType->AddDynamicConstant(MoveTemp(GeneratedWrappedConstantToAdd.Get()))
```

<a id="sym-317099"></a>

## FPyWrapperTypeRegistry::GenerateWrappedClassType::__anon4abbb9bd2202::__anon4abbb9bd2402

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 1853 · function

```
FPyWrapperTypeRegistry::GenerateWrappedClassType::__anon4abbb9bd2202::__anon4abbb9bd2402()
```

Лямбда AST · строки 1853–1874

```
1852 Захват лямбды — [this, &OutGeneratedWrappedTypeReferences, &OutDirtyModules, HostType, ConstantDefs = MoveTemp(ConstantDefs), InFunc]
1854 Объявляет — const UScriptStruct* HostStruct = CastChecked<UScriptStruct>(HostType);
1857 Если (!GenerateWrappedStructType(HostStruct, OutGeneratedWrappedTypeReferences, OutDirtyModules, EPyTypeGenerationFlags::ForceShouldExport))
1859   Завершает вызов без значения
1863 Объявляет — TSharedPtr<PyGenUtil::FGeneratedWrappedStructType> HostedStructGeneratedWrappedType = StaticCastSharedPtr<PyGenUtil::FGeneratedWrappedStructType>(GeneratedWrappedTypes.FindRef(HostStruct));
1864 Вызывает check(HostedStructGeneratedWrappedType.IsValid())
1866 Объявляет — UE::TUniqueLock ScopedLock(HostedStructGeneratedWrappedType->Lock);
1869 Перебор — for (TUniqueObj<PyGenUtil::FGeneratedWrappedConstant>& GeneratedWrappedConstantToAdd : ConstantDefs)
1871   Вызывает HostedStructGeneratedWrappedType->FieldTracker.RegisterPythonFieldName(UTF8_TO_TCHAR(GeneratedWrappedConstantToAdd->ConstantName.GetData()), InFunc)
1872   Вызывает HostedStructGeneratedWrappedType->AddDynamicConstant(MoveTemp(GeneratedWrappedConstantToAdd.Get()))
```

<a id="sym-317100"></a>

## FPyWrapperTypeRegistry::GenerateWrappedClassType::__anon4abbb9bd2502

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 1894 · function

```
FPyWrapperTypeRegistry::GenerateWrappedClassType::__anon4abbb9bd2502(const UFunction* InFunc)
```

Лямбда AST · строки 1894–1975

```
1893 Захват лямбды — [this, &PythonMethods, &PythonDeprecatedMethods, &GeneratedWrappedType, &OutGeneratedWrappedTypeReferences, &GenerateWrappedDynamicMethod, &GenerateWrappedOperator, &GenerateWrappedConstant]
1895 Если (!PyGenUtil::ShouldExportFunction(InFunc))
1897   Завершает вызов без значения
1900 Цикл — for (TFieldIterator<const FProperty> ParamIt(InFunc); ParamIt; ++ParamIt)
1902   Объявляет — const FProperty* Param = *ParamIt;
1903   Вызывает GatherWrappedTypesForPropertyReferences(Param, OutGeneratedWrappedTypeReferences)
1907 Если (InFunc->HasMetaData(PyGenUtil::ScriptConstantMetaDataKey))
1909   Вызывает GenerateWrappedConstant(InFunc)
1910   Завершает вызов без значения
1913 Объявляет — const FString PythonFunctionName = PyGenUtil::GetFunctionPythonName(InFunc);
1914 Объявляет — const bool bIsStatic = InFunc->HasAnyFunctionFlags(FUNC_Static);
1916 Вызывает PythonMethods.Add(*PythonFunctionName, InFunc->GetFName())
1918 Объявляет — PyGenUtil::FGeneratedWrappedMethod& GeneratedWrappedMethod = GeneratedWrappedType->Methods.TypeMethods.AddDefaulted_GetRef();
1919 Записывает в GeneratedWrappedMethod.MethodName значение PyGenUtil::TCHARToUTF8Buffer(*PythonFunctionName)
1920 Вызывает GeneratedWrappedMethod.MethodFunc.SetFunction(InFunc)
1921 Если (GeneratedWrappedMethod.MethodFunc.DeprecationMessage.IsSet())
1923   Вызывает PythonDeprecatedMethods.Add(*PythonFunctionName, GeneratedWrappedMethod.MethodFunc.DeprecationMessage.GetValue())
1926 Вызывает GeneratedWrappedType->FieldTracker.RegisterPythonFieldName(PythonFunctionName, InFunc)
1928 Объявляет — FString FunctionDeclDocString = PyGenUtil::BuildFunctionDocString(InFunc, PythonFunctionName, GeneratedWrappedMethod.MethodFunc.InputParams, GeneratedWrappedMethod.MethodFunc.OutputParams);
1929 Обновляет FunctionDeclDocString операцией += с LINE_TERMINATOR
1930 Обновляет FunctionDeclDocString операцией += с PyGenUtil::PythonizeFunctionTooltip(PyGenUtil::ParseTooltip(PyGenUtil::GetFieldTooltip(InFunc)), InFunc)
1932 Записывает в GeneratedWrappedMethod.MethodDoc значение PyGenUtil::TCHARToUTF8Buffer(*FunctionDeclDocString)
1933 Записывает в GeneratedWrappedMethod.MethodFlags значение GeneratedWrappedMethod.MethodFunc.InputParams.Num() > 0 ? METH_VARARGS | METH_KEYWORDS : METH_NOARGS
1934 Если (bIsStatic)
1936   Обновляет GeneratedWrappedMethod.MethodFlags операцией |= с METH_CLASS
1937   Записывает в GeneratedWrappedMethod.MethodCallback значение GeneratedWrappedMethod.MethodFunc.InputParams.Num() > 0 ? PyCFunctionWithClosureCast(&FPyWrapperObject::CallClassMethodWithArgs_Impl) : PyCFunctionWithClosureCast(&FPyWrapperObject::CallClassMethodNoArgs_Impl)
1939 Иначе
1941   Записывает в GeneratedWrappedMethod.MethodCallback значение GeneratedWrappedMethod.MethodFunc.InputParams.Num() > 0 ? PyCFunctionWithClosureCast(&FPyWrapperObject::CallMethodWithArgs_Impl) : PyCFunctionWithClosureCast(&FPyWrapperObject::CallMethodNoArgs_Impl)
1947 Объявляет — const PyGenUtil::FGeneratedWrappedMethod GeneratedWrappedMethodCopy = GeneratedWrappedMethod;
1949 Объявляет — const TArray<TTuple<FSoftObjectPath, FString>> DeprecatedPythonFuncNames = PyGenUtil::GetDeprecatedFunctionPythonNames(InFunc);
1950 Перебор — for (const TTuple<FSoftObjectPath, FString>& DeprecatedPythonFuncNamePair : DeprecatedPythonFuncNames)
1952   Объявляет — const FString& DeprecatedPythonFuncName = DeprecatedPythonFuncNamePair.Value;
1953   Объявляет — FString DeprecationMessage = FString::Printf(TEXT("'%s' was renamed to '%s'."), *DeprecatedPythonFuncName, *PythonFunctionName);
1954   Вызывает PythonMethods.Add(*DeprecatedPythonFuncName, InFunc->GetFName())
1955   Вызывает PythonDeprecatedMethods.Add(*DeprecatedPythonFuncName, DeprecationMessage)
1957   Объявляет — PyGenUtil::FGeneratedWrappedMethod DeprecatedGeneratedWrappedMethod = GeneratedWrappedMethodCopy;
1958   Записывает в DeprecatedGeneratedWrappedMethod.MethodName значение PyGenUtil::TCHARToUTF8Buffer(*DeprecatedPythonFuncName)
1959   Записывает в DeprecatedGeneratedWrappedMethod.MethodDoc значение PyGenUtil::TCHARToUTF8Buffer(*FString::Printf(TEXT("deprecated: %s"), *DeprecationMessage))
1960   Записывает в DeprecatedGeneratedWrappedMethod.MethodFunc.DeprecationMessage значение MoveTemp(DeprecationMessage)
1961   Вызывает GeneratedWrappedType->Methods.TypeMethods.Add(MoveTemp(DeprecatedGeneratedWrappedMethod))
1963   Вызывает GeneratedWrappedType->FieldTracker.RegisterPythonFieldName(DeprecatedPythonFuncName, InFunc)
1967 Если (InFunc->HasMetaData(PyGenUtil::ScriptMethodMetaDataKey))
1969   Вызывает GenerateWrappedDynamicMethod(InFunc, GeneratedWrappedMethodCopy)
1971 Если (InFunc->HasMetaData(PyGenUtil::ScriptOperatorMetaDataKey))
1973   Вызывает GenerateWrappedOperator(InFunc, GeneratedWrappedMethodCopy)
```

<a id="sym-317101"></a>

## FPyWrapperTypeRegistry::RegisterWrappedClassType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 2120 · function

```
void FPyWrapperTypeRegistry::RegisterWrappedClassType(const FSoftObjectPath & ClassName,PyTypeObject * PyType,const bool InDetectNameConflicts)
```

AST · строки 2120–2127

```
2122 Если (InDetectNameConflicts)
2124   Вызывает RegisterPythonTypeName(UTF8_TO_TCHAR(PyType->tp_name), ClassName)
2126 Вызывает PythonWrappedClasses.Add(ClassName, PyType)
```

<a id="sym-317102"></a>

## FPyWrapperTypeRegistry::UnregisterWrappedClassType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 2129 · function

```
void FPyWrapperTypeRegistry::UnregisterWrappedClassType(const FSoftObjectPath & ClassName,PyTypeObject * PyType,const bool InUnregisterName)
```

AST · строки 2129–2136

```
2131 Если (InUnregisterName)
2133   Вызывает UnregisterPythonTypeName(UTF8_TO_TCHAR(PyType->tp_name), ClassName)
2135 Вызывает PythonWrappedClasses.Remove(ClassName)
```

<a id="sym-317103"></a>

## FPyWrapperTypeRegistry::HasWrappedClassType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 2138 · function

```
bool FPyWrapperTypeRegistry::HasWrappedClassType(const UClass * InClass) const
```

Возвращает результат PythonWrappedClasses.Contains с аргументами InClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2138–2141

```
2140 Возвращает PythonWrappedClasses.Contains(InClass)
```

<a id="sym-317104"></a>

## FPyWrapperTypeRegistry::GetWrappedClassType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 2143 · function

```
PyTypeObject * FPyWrapperTypeRegistry::GetWrappedClassType(const UClass * InClass) const
```

AST · строки 2143–2157

```
2145 Объявляет — PyTypeObject* PyType = &PyWrapperObjectType;
2147 Цикл — for (const UClass* Class = InClass; Class; Class = Class->GetSuperClass())
2149   Если (PyTypeObject* ClassPyType = PythonWrappedClasses.FindRef(Class))
2151     Записывает в PyType значение ClassPyType
2152     Выходит из ближайшего цикла или switch — break;
2156 Возвращает PyType
```

<a id="sym-317105"></a>

## FPyWrapperTypeRegistry::GenerateWrappedStructType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 2159 · function

```
PyTypeObject * FPyWrapperTypeRegistry::GenerateWrappedStructType(const UScriptStruct * InStruct,FGeneratedWrappedTypeReferences & OutGeneratedWrappedTypeReferences,TSet<FName> & OutDirtyModules,const EPyTypeGenerationFlags InGenerationFlags)
```

AST · строки 2159–2440

```
2161 Вызывает SCOPE_SECONDS_ACCUMULATOR(STAT_GenerateWrappedStructTotalTime)
2162 Вызывает INC_DWORD_STAT(STAT_GenerateWrappedStructCallCount)
2165 Вызывает bCanRegisterInlineStructFactories.store(false, std::memory_order_relaxed)
2167 Операция — struct FFuncs { static int Init(FPyWrapperStruct* InSelf, PyObject* InArgs, PyObject* InKwds) { const int SuperResult = PyWrapperStructType.tp_init((PyObject*)InSelf, InArgs, InKwds); if (SuperResult != 0) { return SuperResult; } return FPyWrapperStruct::MakeStruct(InSelf, InArgs, InKwds); } }
2182 Объявляет — const FSoftObjectPath TypeRegistryName(InStruct);
2183 Если (PyTypeObject* ExistingPyType = PythonWrappedStructs.FindRef(TypeRegistryName))
2185   Возвращает ExistingPyType
2189 Объявляет — const bool bIsBlueprintGeneratedType = PyGenUtil::IsBlueprintGeneratedStruct(InStruct);
2190 Если (bIsBlueprintGeneratedType)
2192   Возвращает nullptr
2196 Если (!EnumHasAnyFlags(InGenerationFlags, EPyTypeGenerationFlags::ForceShouldExport) && !PyGenUtil::ShouldExportStruct(InStruct))
2198   Возвращает nullptr
2202 Объявляет — PyTypeObject* SuperPyType = nullptr;
2203 Если (const UScriptStruct* SuperStruct = Cast<UScriptStruct>(InStruct->GetSuperStruct()))
2205   Записывает в SuperPyType значение GenerateWrappedStructType(SuperStruct, OutGeneratedWrappedTypeReferences, OutDirtyModules, InGenerationFlags | EPyTypeGenerationFlags::ForceShouldExport)
2208 Объявляет — TSharedPtr<PyGenUtil::FGeneratedWrappedStructType> GeneratedWrappedType = StaticCastSharedPtr<PyGenUtil::FGeneratedWrappedStructType, PyGenUtil::FGeneratedWrappedType>( GeneratedWrappedTypes.FindOrProduce( TypeRegistryName, []() { return MakeShared<PyGenUtil::FGeneratedWrappedStructType>(); } ) );
2219 Если (GeneratedWrappedType->bIsReadyForUse)
2221   Возвращает &GeneratedWrappedType->PyType
2224 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPyWrapperTypeRegistry::GenerateWrappedStructType)
2226 Объявляет — UE::TUniqueLock GeneratedWrappedTypeScopeLock(GeneratedWrappedType->Lock);
2227 Если (GeneratedWrappedType->bIsReadyForUse)
2229   Возвращает &GeneratedWrappedType->PyType
2232 Вызывает INC_DWORD_STAT(STAT_GenerateWrappedStructObjCount)
2234 Объявляет — TMap<FName, FName> PythonProperties;
2235 Объявляет — TMap<FName, FString> PythonDeprecatedProperties;
2237 Объявляет — auto GenerateWrappedProperty = [this, &PythonProperties, &PythonDeprecatedProperties, &GeneratedWrappedType, &OutGeneratedWrappedTypeReferences](const FProperty* InProp) { const bool bExportPropertyToScript = PyGenUtil::ShouldExportProperty(InProp); const bool bExportPropertyToEditor = PyGenUtil::ShouldExportEditorOnlyProperty(InProp); if (bExportPropertyToScript || bExportPropertyToEditor) { GatherWrappedTypesForPropertyReferences(InProp, OutGeneratedWrappedTypeReferences); const PyGenUtil::FGeneratedWrappedPropertyDoc& GeneratedPropertyDoc = GeneratedWrappedType->PropertyDocs[GeneratedWrappedType->PropertyDocs.Emplace(InProp)]; PythonProperties.Add(*GeneratedPropertyDoc.PythonPropName, InProp->GetFName()); int32 GeneratedWrappedGetSetIndex = INDEX_NONE; if (bExportPropertyToScript) { GeneratedWrappedGetSetIndex = GeneratedWrappedType->GetSets.TypeGetSets.AddDefaulted(); PyGenUtil::FGeneratedWrappedGetSet& GeneratedWrappedGetSet = GeneratedWrappedType->GetSets.TypeGetSets[GeneratedWrappedGetSetIndex]; GeneratedWrappedGetSet.GetSetName = PyGenUtil::TCHARToUTF8Buffer(*GeneratedPropertyDoc.PythonPropName); GeneratedWrappedGetSet.GetSetDoc = PyGenUtil::TCHARToUTF8Buffer(*GeneratedPropertyDoc.DocString); GeneratedWrappedGetSet.Prop.SetProperty(InProp); GeneratedWrappedGetSet.GetCallback = (getter)&FPyWrapperStruct::Getter_Impl; GeneratedWrappedGetSet.SetCallback = (setter)&FPyWrapperStruct::Setter_Impl; if (GeneratedWrappedGetSet.Prop.DeprecationMessage.IsSet()) { PythonDeprecatedProperties.Add(*GeneratedPropertyDoc.PythonPropName, GeneratedWrappedGetSet.Prop.DeprecationMessage.GetValue()); } GeneratedWrappedType->FieldTracker.RegisterPythonFieldName(GeneratedPropertyDoc.PythonPropName, InProp); } const TArray<TTuple<FSoftObjectPath, FString>> DeprecatedPythonPropNames = PyGenUtil::GetDeprecatedPropertyPythonNames(InProp); for (const TTuple<FSoftObjectPath, FString>& DeprecatedPythonPropNamePair : DeprecatedPythonPropNames) { const FString& DeprecatedPythonPropName = DeprecatedPythonPropNamePair.Value; FString DeprecationMessage = FString::Printf(TEXT("'%s' was renamed to '%s'."), *DeprecatedPythonPropName, *GeneratedPropertyDoc.PythonPropName); PythonProperties.Add(*DeprecatedPythonPropName, InProp->GetFName()); PythonDeprecatedProperties.Add(*DeprecatedPythonPropName, DeprecationMessage); if (GeneratedWrappedGetSetIndex != INDEX_NONE) { PyGenUtil::FGeneratedWrappedGetSet DeprecatedGeneratedWrappedGetSet = GeneratedWrappedType->GetSets.TypeGetSets[GeneratedWrappedGetSetIndex]; DeprecatedGeneratedWrappedGetSet.GetSetName = PyGenUtil::TCHARToUTF8Buffer(*DeprecatedPythonPropName); DeprecatedGeneratedWrappedGetSet.GetSetDoc = PyGenUtil::TCHARToUTF8Buffer(*FString::Printf(TEXT("deprecated: %s"), *DeprecationMessage)); DeprecatedGeneratedWrappedGetSet.Prop.DeprecationMessage = MoveTemp(DeprecationMessage); GeneratedWrappedType->GetSets.TypeGetSets.Add(MoveTemp(DeprecatedGeneratedWrappedGetSet)); GeneratedWrappedType->FieldTracker.RegisterPythonFieldName(DeprecatedPythonPropName, InProp); } } } };
2290 Объявляет — const FString PythonStructName = PyGenUtil::GetStructPythonName(InStruct);
2291 Записывает в GeneratedWrappedType->TypeName значение PyGenUtil::TCHARToUTF8Buffer(*PythonStructName)
2293 Цикл — for (TFieldIterator<const FProperty> PropIt(InStruct, EFieldIteratorFlags::ExcludeSuper); PropIt; ++PropIt)
2295   Объявляет — const FProperty* Prop = *PropIt;
2296   Вызывает GenerateWrappedProperty(Prop)
2299 Объявляет — FString TypeDocString = PyGenUtil::PythonizeTooltip(PyGenUtil::ParseTooltip(PyGenUtil::GetFieldTooltip(InStruct)));
2300 Если (const UScriptStruct* SuperStruct = Cast<UScriptStruct>(InStruct->GetSuperStruct()))
2302   Объявляет — TSharedPtr<PyGenUtil::FGeneratedWrappedStructType> SuperGeneratedWrappedType = StaticCastSharedPtr<PyGenUtil::FGeneratedWrappedStructType>(GeneratedWrappedTypes.FindRef(SuperStruct));
2303   Если (SuperGeneratedWrappedType.IsValid())
2305     Вызывает GeneratedWrappedType->PropertyDocs.Append(SuperGeneratedWrappedType->PropertyDocs)
2308 Вызывает GeneratedWrappedType->PropertyDocs.Sort(&PyGenUtil::FGeneratedWrappedPropertyDoc::SortPredicate)
2309 Вызывает PyGenUtil::AppendSourceInformationDocString(InStruct, TypeDocString)
2310 Вызывает PyGenUtil::FGeneratedWrappedPropertyDoc::AppendDocString(GeneratedWrappedType->PropertyDocs, TypeDocString)
2311 Записывает в GeneratedWrappedType->TypeDoc значение PyGenUtil::TCHARToUTF8Buffer(*TypeDocString)
2313 Объявляет — int32 WrappedStructSizeBytes = sizeof(FPyWrapperStruct);
2314 Если (const IPyWrapperInlineStructFactory* InlineStructFactory = GetInlineStructFactory(InStruct->GetStructPathName()))
2316   Записывает в WrappedStructSizeBytes значение InlineStructFactory->GetPythonObjectSizeBytes()
2319 Записывает в GeneratedWrappedType->PyType.tp_basicsize значение WrappedStructSizeBytes
2320 Записывает в GeneratedWrappedType->PyType.tp_base значение SuperPyType ? SuperPyType : &PyWrapperStructType
2321 Записывает в GeneratedWrappedType->PyType.tp_init значение (initproc)&FFuncs::Init
2322 Записывает в GeneratedWrappedType->PyType.tp_flags значение Py_TPFLAGS_DEFAULT | Py_TPFLAGS_BASETYPE
2324 Объявляет — TSharedRef<FPyWrapperStructMetaData> StructMetaData = MakeShared<FPyWrapperStructMetaData>();
2325 Записывает в StructMetaData->Struct значение (UScriptStruct*)InStruct
2326 Записывает в StructMetaData->PythonProperties значение MoveTemp(PythonProperties)
2327 Записывает в StructMetaData->PythonDeprecatedProperties значение MoveTemp(PythonDeprecatedProperties)
2330 Если (UFunction* MakeFunc = UE::Python::FindMakeBreakFunction(InStruct, PyGenUtil::HasNativeMakeMetaDataKey, PyGenUtil::ScriptDefaultMakeMetaDataKey, [this, &StructMetaData](const FString& MakeFuncName){ UnresolvedMakeFuncs.Emplace(MakeFuncName, StructMetaData); }))
2333   Вызывает UE::Python::SetMakeFunction(*StructMetaData, MakeFunc)
2337 Если (UFunction* BreakFunc = UE::Python::FindMakeBreakFunction(InStruct, PyGenUtil::HasNativeBreakMetaDataKey, PyGenUtil::ScriptDefaultBreakMetaDataKey, [this, &StructMetaData](const FString& BreakFuncName) { UnresolvedBreakFuncs.Emplace(BreakFuncName, StructMetaData); }))
2340   Вызывает UE::Python::SetBreakFunction(*StructMetaData, BreakFunc)
2344 Если (SuperPyType)
2346   Объявляет — FPyWrapperStructMetaData* SuperMetaData = FPyWrapperStructMetaData::GetMetaData(SuperPyType);
2347   Если (SuperMetaData)
2349     Записывает в StructMetaData->InitParams значение SuperMetaData->InitParams
2352 Перебор — for (const PyGenUtil::FGeneratedWrappedGetSet& GeneratedWrappedGetSet : GeneratedWrappedType->GetSets.TypeGetSets)
2354   Если (!GeneratedWrappedGetSet.Prop.DeprecationMessage.IsSet())
2356     Объявляет — PyGenUtil::FGeneratedWrappedMethodParameter& GeneratedInitParam = StructMetaData->InitParams.AddDefaulted_GetRef();
2357     Записывает в GeneratedInitParam.ParamName значение GeneratedWrappedGetSet.GetSetName
2358     Записывает в GeneratedInitParam.ParamProp значение GeneratedWrappedGetSet.Prop.Prop
2359     Записывает в GeneratedInitParam.ParamDefaultValue значение FString()
2362 Записывает в GeneratedWrappedType->MetaData значение StructMetaData
2364 Если (GeneratedWrappedType->Finalize())
2366   Объявляет — PyObject* PyModule = nullptr;
2367   Объявляет — const FName UnrealModuleName = *PyGenUtil::GetFieldModule(InStruct);
2368   Если (!UnrealModuleName.IsNone())
2370     Вызывает GeneratedWrappedTypesForModule.Add(UnrealModuleName, TypeRegistryName)
2371     Вызывает OutDirtyModules.Add(UnrealModuleName)
2373     Объявляет — const FString PyModuleName = PyGenUtil::GetModulePythonName(UnrealModuleName);
2376     Объявляет — FPyScopedGIL GIL;
2377     Записывает в PyModule значение PyImport_AddModule(TCHAR_TO_UTF8(*PyModuleName))
2379     Вызывает Py_INCREF(&GeneratedWrappedType->PyType)
2380     Вызывает PyModule_AddObject(PyModule, GeneratedWrappedType->PyType.tp_name, (PyObject*)&GeneratedWrappedType->PyType)
2383   Вызывает RegisterWrappedStructType(TypeRegistryName, &GeneratedWrappedType->PyType, !bIsBlueprintGeneratedType)
2386   Объявляет — const TArray<TTuple<FSoftObjectPath, FString>> DeprecatedPythonStructNames = PyGenUtil::GetDeprecatedStructPythonNames(InStruct);
2387   Перебор — for (const TTuple<FSoftObjectPath, FString>& DeprecatedPythonStructNamePair : DeprecatedPythonStructNames)
2389     Объявляет — const FString& DeprecatedPythonStructName = DeprecatedPythonStructNamePair.Value;
2390     Объявляет — FString DeprecationMessage = FString::Printf(TEXT("'%s' was renamed to '%s'."), *DeprecatedPythonStructName, *PythonStructName);
2392     Объявляет — const FSoftObjectPath& DeprecatedTypeRegistryName = DeprecatedPythonStructNamePair.Key;
2393     Если (GeneratedWrappedTypes.Contains(DeprecatedTypeRegistryName))
2395       Вызывает REPORT_PYTHON_GENERATION_ISSUE(Warning, TEXT("Deprecated struct name '%s' conflicted with an existing type!"), *DeprecatedTypeRegistryName.ToString())
2396       Переходит к следующей итерации — continue;
2399     Объявляет — TSharedRef<PyGenUtil::FGeneratedWrappedStructType> DeprecatedGeneratedWrappedType = MakeShared<PyGenUtil::FGeneratedWrappedStructType>();
2400     Вызывает GeneratedWrappedTypes.Add(DeprecatedTypeRegistryName, DeprecatedGeneratedWrappedType)
2402     Записывает в DeprecatedGeneratedWrappedType->TypeName значение PyGenUtil::TCHARToUTF8Buffer(*DeprecatedPythonStructName)
2403     Записывает в DeprecatedGeneratedWrappedType->TypeDoc значение PyGenUtil::TCHARToUTF8Buffer(*FString::Printf(TEXT("deprecated: %s"), *DeprecationMessage))
2404     Записывает в DeprecatedGeneratedWrappedType->PyType.tp_basicsize значение WrappedStructSizeBytes
2405     Записывает в DeprecatedGeneratedWrappedType->PyType.tp_base значение &GeneratedWrappedType->PyType
2406     Записывает в DeprecatedGeneratedWrappedType->PyType.tp_flags значение Py_TPFLAGS_DEFAULT | Py_TPFLAGS_BASETYPE
2408     Объявляет — TSharedRef<FPyWrapperStructMetaData> DeprecatedStructMetaData = MakeShared<FPyWrapperStructMetaData>(*StructMetaData);
2409     Записывает в DeprecatedStructMetaData->DeprecationMessage значение MoveTemp(DeprecationMessage)
2410     Записывает в DeprecatedGeneratedWrappedType->MetaData значение DeprecatedStructMetaData
2412     Если (DeprecatedGeneratedWrappedType->Finalize())
2414       Если (!UnrealModuleName.IsNone())
2416         Вызывает GeneratedWrappedTypesForModule.Add(UnrealModuleName, DeprecatedTypeRegistryName)
2419         Объявляет — FPyScopedGIL GIL;
2420         Вызывает check(PyModule)
2422         Вызывает Py_INCREF(&DeprecatedGeneratedWrappedType->PyType)
2423         Вызывает PyModule_AddObject(PyModule, DeprecatedGeneratedWrappedType->PyType.tp_name, (PyObject*)&DeprecatedGeneratedWrappedType->PyType)
2426       Вызывает RegisterWrappedStructType(DeprecatedTypeRegistryName, &DeprecatedGeneratedWrappedType->PyType, !bIsBlueprintGeneratedType)
2428     Иначе
2430       Вызывает REPORT_PYTHON_GENERATION_ISSUE(Fatal, TEXT("Failed to generate Python glue code for deprecated struct '%s'!"), *DeprecatedTypeRegistryName.ToString())
2434   Записывает в GeneratedWrappedType->bIsReadyForUse значение true
2435   Возвращает &GeneratedWrappedType->PyType
2438 Вызывает REPORT_PYTHON_GENERATION_ISSUE(Fatal, TEXT("Failed to generate Python glue code for struct '%s'!"), *InStruct->GetPathName())
2439 Возвращает nullptr
```

<a id="sym-317106"></a>

## FPyWrapperTypeRegistry::GenerateWrappedStructType::FFuncs::Init

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 2169 · function

```
int FPyWrapperTypeRegistry::GenerateWrappedStructType::FFuncs::Init(FPyWrapperStruct * InSelf,PyObject * InArgs,PyObject * InKwds)
```

AST · строки 2169–2178

```
2171 Объявляет — const int SuperResult = PyWrapperStructType.tp_init((PyObject*)InSelf, InArgs, InKwds);
2172 Если (SuperResult != 0)
2174   Возвращает SuperResult
2177 Возвращает FPyWrapperStruct::MakeStruct(InSelf, InArgs, InKwds)
```

<a id="sym-317107"></a>

## FPyWrapperTypeRegistry::GenerateWrappedStructType::__anon4abbb9bd2602

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 2213 · function

```
FPyWrapperTypeRegistry::GenerateWrappedStructType::__anon4abbb9bd2602()
```

Лямбда AST · строки 2213–2215

```
2212 Захват лямбды — []
2214 Возвращает MakeShared<PyGenUtil::FGeneratedWrappedStructType>()
```

<a id="sym-317108"></a>

## FPyWrapperTypeRegistry::GenerateWrappedStructType::__anon4abbb9bd2702

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 2238 · function

```
FPyWrapperTypeRegistry::GenerateWrappedStructType::__anon4abbb9bd2702(const FProperty* InProp)
```

Лямбда AST · строки 2238–2288

```
2237 Захват лямбды — [this, &PythonProperties, &PythonDeprecatedProperties, &GeneratedWrappedType, &OutGeneratedWrappedTypeReferences]
2239 Объявляет — const bool bExportPropertyToScript = PyGenUtil::ShouldExportProperty(InProp);
2240 Объявляет — const bool bExportPropertyToEditor = PyGenUtil::ShouldExportEditorOnlyProperty(InProp);
2242 Если (bExportPropertyToScript || bExportPropertyToEditor)
2244   Вызывает GatherWrappedTypesForPropertyReferences(InProp, OutGeneratedWrappedTypeReferences)
2246   Объявляет — const PyGenUtil::FGeneratedWrappedPropertyDoc& GeneratedPropertyDoc = GeneratedWrappedType->PropertyDocs[GeneratedWrappedType->PropertyDocs.Emplace(InProp)];
2247   Вызывает PythonProperties.Add(*GeneratedPropertyDoc.PythonPropName, InProp->GetFName())
2249   Объявляет — int32 GeneratedWrappedGetSetIndex = INDEX_NONE;
2250   Если (bExportPropertyToScript)
2252     Записывает в GeneratedWrappedGetSetIndex значение GeneratedWrappedType->GetSets.TypeGetSets.AddDefaulted()
2254     Объявляет — PyGenUtil::FGeneratedWrappedGetSet& GeneratedWrappedGetSet = GeneratedWrappedType->GetSets.TypeGetSets[GeneratedWrappedGetSetIndex];
2255     Записывает в GeneratedWrappedGetSet.GetSetName значение PyGenUtil::TCHARToUTF8Buffer(*GeneratedPropertyDoc.PythonPropName)
2256     Записывает в GeneratedWrappedGetSet.GetSetDoc значение PyGenUtil::TCHARToUTF8Buffer(*GeneratedPropertyDoc.DocString)
2257     Вызывает GeneratedWrappedGetSet.Prop.SetProperty(InProp)
2258     Записывает в GeneratedWrappedGetSet.GetCallback значение (getter)&FPyWrapperStruct::Getter_Impl
2259     Записывает в GeneratedWrappedGetSet.SetCallback значение (setter)&FPyWrapperStruct::Setter_Impl
2260     Если (GeneratedWrappedGetSet.Prop.DeprecationMessage.IsSet())
2262       Вызывает PythonDeprecatedProperties.Add(*GeneratedPropertyDoc.PythonPropName, GeneratedWrappedGetSet.Prop.DeprecationMessage.GetValue())
2265     Вызывает GeneratedWrappedType->FieldTracker.RegisterPythonFieldName(GeneratedPropertyDoc.PythonPropName, InProp)
2268   Объявляет — const TArray<TTuple<FSoftObjectPath, FString>> DeprecatedPythonPropNames = PyGenUtil::GetDeprecatedPropertyPythonNames(InProp);
2269   Перебор — for (const TTuple<FSoftObjectPath, FString>& DeprecatedPythonPropNamePair : DeprecatedPythonPropNames)
2271     Объявляет — const FString& DeprecatedPythonPropName = DeprecatedPythonPropNamePair.Value;
2272     Объявляет — FString DeprecationMessage = FString::Printf(TEXT("'%s' was renamed to '%s'."), *DeprecatedPythonPropName, *GeneratedPropertyDoc.PythonPropName);
2273     Вызывает PythonProperties.Add(*DeprecatedPythonPropName, InProp->GetFName())
2274     Вызывает PythonDeprecatedProperties.Add(*DeprecatedPythonPropName, DeprecationMessage)
2276     Если (GeneratedWrappedGetSetIndex != INDEX_NONE)
2278       Объявляет — PyGenUtil::FGeneratedWrappedGetSet DeprecatedGeneratedWrappedGetSet = GeneratedWrappedType->GetSets.TypeGetSets[GeneratedWrappedGetSetIndex];
2279       Записывает в DeprecatedGeneratedWrappedGetSet.GetSetName значение PyGenUtil::TCHARToUTF8Buffer(*DeprecatedPythonPropName)
2280       Записывает в DeprecatedGeneratedWrappedGetSet.GetSetDoc значение PyGenUtil::TCHARToUTF8Buffer(*FString::Printf(TEXT("deprecated: %s"), *DeprecationMessage))
2281       Записывает в DeprecatedGeneratedWrappedGetSet.Prop.DeprecationMessage значение MoveTemp(DeprecationMessage)
2282       Вызывает GeneratedWrappedType->GetSets.TypeGetSets.Add(MoveTemp(DeprecatedGeneratedWrappedGetSet))
2284       Вызывает GeneratedWrappedType->FieldTracker.RegisterPythonFieldName(DeprecatedPythonPropName, InProp)
```

<a id="sym-317109"></a>

## FPyWrapperTypeRegistry::GenerateWrappedStructType::__anon4abbb9bd2802

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 2331 · function

```
FPyWrapperTypeRegistry::GenerateWrappedStructType::__anon4abbb9bd2802(const FString& MakeFuncName)
```

Лямбда AST · строки 2331–2331

```
2331 Захват лямбды — [this, &StructMetaData]
2331 Вызывает UnresolvedMakeFuncs.Emplace(MakeFuncName, StructMetaData)
```

<a id="sym-317110"></a>

## FPyWrapperTypeRegistry::GenerateWrappedStructType::__anon4abbb9bd2902

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 2338 · function

```
FPyWrapperTypeRegistry::GenerateWrappedStructType::__anon4abbb9bd2902(const FString& BreakFuncName)
```

Лямбда AST · строки 2338–2338

```
2338 Захват лямбды — [this, &StructMetaData]
2338 Вызывает UnresolvedBreakFuncs.Emplace(BreakFuncName, StructMetaData)
```

<a id="sym-317111"></a>

## FPyWrapperTypeRegistry::RegisterWrappedStructType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 2442 · function

```
void FPyWrapperTypeRegistry::RegisterWrappedStructType(const FSoftObjectPath & StructName,PyTypeObject * PyType,const bool InDetectNameConflicts)
```

AST · строки 2442–2449

```
2444 Если (InDetectNameConflicts)
2446   Вызывает RegisterPythonTypeName(UTF8_TO_TCHAR(PyType->tp_name), StructName)
2448 Вызывает PythonWrappedStructs.Add(StructName, PyType)
```

<a id="sym-317112"></a>

## FPyWrapperTypeRegistry::UnregisterWrappedStructType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 2451 · function

```
void FPyWrapperTypeRegistry::UnregisterWrappedStructType(const FSoftObjectPath & StructName,PyTypeObject * PyType,const bool InUnregisterName)
```

AST · строки 2451–2458

```
2453 Если (InUnregisterName)
2455   Вызывает UnregisterPythonTypeName(UTF8_TO_TCHAR(PyType->tp_name), StructName)
2457 Вызывает PythonWrappedStructs.Remove(StructName)
```

<a id="sym-317113"></a>

## FPyWrapperTypeRegistry::HasWrappedStructType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 2460 · function

```
bool FPyWrapperTypeRegistry::HasWrappedStructType(const UScriptStruct * InStruct) const
```

Возвращает результат PythonWrappedStructs.Contains с аргументами InStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2460–2463

```
2462 Возвращает PythonWrappedStructs.Contains(InStruct)
```

<a id="sym-317114"></a>

## FPyWrapperTypeRegistry::GetWrappedStructType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 2465 · function

```
PyTypeObject * FPyWrapperTypeRegistry::GetWrappedStructType(const UScriptStruct * InStruct) const
```

AST · строки 2465–2479

```
2467 Объявляет — PyTypeObject* PyType = &PyWrapperStructType;
2469 Цикл — for (const UScriptStruct* Struct = InStruct; Struct; Struct = Cast<UScriptStruct>(Struct->GetSuperStruct()))
2471   Если (PyTypeObject* StructPyType = PythonWrappedStructs.FindRef(InStruct))
2473     Записывает в PyType значение StructPyType
2474     Выходит из ближайшего цикла или switch — break;
2478 Возвращает PyType
```

<a id="sym-317115"></a>

## FPyWrapperTypeRegistry::GenerateWrappedEnumType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 2481 · function

```
PyTypeObject * FPyWrapperTypeRegistry::GenerateWrappedEnumType(const UEnum * InEnum,FGeneratedWrappedTypeReferences & OutGeneratedWrappedTypeReferences,TSet<FName> & OutDirtyModules,const EPyTypeGenerationFlags InGenerationFlags)
```

AST · строки 2481–2643

```
2483 Вызывает SCOPE_SECONDS_ACCUMULATOR(STAT_GenerateWrappedEnumTotalTime)
2484 Вызывает INC_DWORD_STAT(STAT_GenerateWrappedEnumCallCount)
2486 Объявляет — bool bIsNewType = true;
2489 Объявляет — const FSoftObjectPath TypeRegistryName(InEnum);
2490 Если (PyTypeObject* ExistingPyType = PythonWrappedEnums.FindRef(TypeRegistryName))
2492   Если (!EnumHasAnyFlags(InGenerationFlags, EPyTypeGenerationFlags::OverwriteExisting))
2494     Возвращает ExistingPyType
2496   Записывает в bIsNewType значение false
2500 Объявляет — const bool bIsBlueprintGeneratedType = PyGenUtil::IsBlueprintGeneratedEnum(InEnum);
2501 Если (!EnumHasAnyFlags(InGenerationFlags, EPyTypeGenerationFlags::IncludeBlueprintGeneratedTypes) && bIsBlueprintGeneratedType)
2503   Возвращает nullptr
2507 Если (!EnumHasAnyFlags(InGenerationFlags, EPyTypeGenerationFlags::ForceShouldExport) && !PyGenUtil::ShouldExportEnum(InEnum))
2509   Возвращает nullptr
2512 Вызывает INC_DWORD_STAT(STAT_GenerateWrappedEnumObjCount)
2514 Объявляет — TSharedPtr<PyGenUtil::FGeneratedWrappedEnumType> GeneratedWrappedType = StaticCastSharedPtr<PyGenUtil::FGeneratedWrappedEnumType, PyGenUtil::FGeneratedWrappedType>( GeneratedWrappedTypes.FindOrProduce( TypeRegistryName, []() { return MakeShared<PyGenUtil::FGeneratedWrappedEnumType>(); } ) );
2525 Если (!bIsNewType)
2529   Вызывает check(!UE::Python::Private::GIsInMultithreadedGeneration)
2530   Записывает в GeneratedWrappedType->bIsReadyForUse значение false
2531   Вызывает GeneratedWrappedType->Reset()
2534 Если (GeneratedWrappedType->bIsReadyForUse)
2536   Возвращает &GeneratedWrappedType->PyType
2539 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPyWrapperTypeRegistry::GenerateWrappedEnumType)
2541 Объявляет — UE::TUniqueLock GeneratedWrappedTypeScopeLock(GeneratedWrappedType->Lock);
2542 Если (GeneratedWrappedType->bIsReadyForUse)
2544   Возвращает &GeneratedWrappedType->PyType
2547 Объявляет — FString TypeDocString = PyGenUtil::PythonizeTooltip(PyGenUtil::ParseTooltip(PyGenUtil::GetFieldTooltip(InEnum)));
2548 Вызывает PyGenUtil::AppendSourceInformationDocString(InEnum, TypeDocString)
2550 Объявляет — const FString PythonEnumName = PyGenUtil::GetEnumPythonName(InEnum);
2551 Записывает в GeneratedWrappedType->TypeName значение PyGenUtil::TCHARToUTF8Buffer(*PythonEnumName)
2552 Записывает в GeneratedWrappedType->TypeDoc значение PyGenUtil::TCHARToUTF8Buffer(*TypeDocString)
2553 Вызывает GeneratedWrappedType->ExtractEnumEntries(InEnum)
2555 Записывает в GeneratedWrappedType->PyType.tp_basicsize значение sizeof(FPyWrapperEnum)
2556 Записывает в GeneratedWrappedType->PyType.tp_base значение &PyWrapperEnumType
2557 Записывает в GeneratedWrappedType->PyType.tp_flags значение Py_TPFLAGS_DEFAULT
2559 Объявляет — TSharedRef<FPyWrapperEnumMetaData> EnumMetaData = MakeShared<FPyWrapperEnumMetaData>();
2560 Записывает в EnumMetaData->Enum значение (UEnum*)InEnum
2561 Записывает в GeneratedWrappedType->MetaData значение EnumMetaData
2563 Если (GeneratedWrappedType->Finalize())
2565   Если (bIsNewType)
2567     Объявляет — PyObject* PyModule = nullptr;
2568     Объявляет — const FName UnrealModuleName = *PyGenUtil::GetFieldModule(InEnum);
2569     Если (!UnrealModuleName.IsNone())
2571       Вызывает GeneratedWrappedTypesForModule.Add(UnrealModuleName, TypeRegistryName)
2572       Вызывает OutDirtyModules.Add(UnrealModuleName)
2574       Объявляет — const FString PyModuleName = PyGenUtil::GetModulePythonName(UnrealModuleName);
2577       Объявляет — FPyScopedGIL GIL;
2578       Записывает в PyModule значение PyImport_AddModule(TCHAR_TO_UTF8(*PyModuleName))
2580       Вызывает Py_INCREF(&GeneratedWrappedType->PyType)
2581       Вызывает PyModule_AddObject(PyModule, GeneratedWrappedType->PyType.tp_name, (PyObject*)&GeneratedWrappedType->PyType)
2584     Вызывает RegisterWrappedEnumType(TypeRegistryName, &GeneratedWrappedType->PyType, !bIsBlueprintGeneratedType)
2587     Объявляет — const TArray<TTuple<FSoftObjectPath, FString>> DeprecatedPythonEnumNames = PyGenUtil::GetDeprecatedEnumPythonNames(InEnum);
2588     Перебор — for (const TTuple<FSoftObjectPath, FString>& DeprecatedPythonEnumNamePair : DeprecatedPythonEnumNames)
2590       Объявляет — const FString& DeprecatedPythonEnumName = DeprecatedPythonEnumNamePair.Value;
2591       Объявляет — FString DeprecationMessage = FString::Printf(TEXT("'%s' was renamed to '%s'."), *DeprecatedPythonEnumName, *PythonEnumName);
2593       Объявляет — const FSoftObjectPath& DeprecatedTypeRegistryName = DeprecatedPythonEnumNamePair.Key;
2594       Если (GeneratedWrappedTypes.Contains(DeprecatedTypeRegistryName))
2596         Вызывает REPORT_PYTHON_GENERATION_ISSUE(Warning, TEXT("Deprecated enum name '%s' conflicted with an existing type!"), *DeprecatedTypeRegistryName.ToString())
2597         Переходит к следующей итерации — continue;
2600       Объявляет — TSharedRef<PyGenUtil::FGeneratedWrappedEnumType> DeprecatedGeneratedWrappedType = MakeShared<PyGenUtil::FGeneratedWrappedEnumType>();
2601       Вызывает GeneratedWrappedTypes.Add(DeprecatedTypeRegistryName, DeprecatedGeneratedWrappedType)
2603       Записывает в DeprecatedGeneratedWrappedType->TypeName значение PyGenUtil::TCHARToUTF8Buffer(*DeprecatedPythonEnumName)
2604       Записывает в DeprecatedGeneratedWrappedType->TypeDoc значение PyGenUtil::TCHARToUTF8Buffer(*FString::Printf(TEXT("deprecated: %s"), *DeprecationMessage))
2605       Записывает в DeprecatedGeneratedWrappedType->EnumEntries значение GeneratedWrappedType->EnumEntries
2606       Записывает в DeprecatedGeneratedWrappedType->PyType.tp_basicsize значение sizeof(FPyWrapperEnum)
2607       Записывает в DeprecatedGeneratedWrappedType->PyType.tp_base значение &PyWrapperEnumType
2608       Записывает в DeprecatedGeneratedWrappedType->PyType.tp_flags значение Py_TPFLAGS_DEFAULT
2610       Объявляет — TSharedRef<FPyWrapperEnumMetaData> DeprecatedEnumMetaData = MakeShared<FPyWrapperEnumMetaData>(*EnumMetaData);
2611       Записывает в DeprecatedEnumMetaData->DeprecationMessage значение MoveTemp(DeprecationMessage)
2612       Записывает в DeprecatedGeneratedWrappedType->MetaData значение DeprecatedEnumMetaData
2614       Если (DeprecatedGeneratedWrappedType->Finalize())
2616         Если (!UnrealModuleName.IsNone())
2618           Вызывает GeneratedWrappedTypesForModule.Add(UnrealModuleName, DeprecatedTypeRegistryName)
2621           Объявляет — FPyScopedGIL GIL;
2622           Вызывает check(PyModule)
2624           Вызывает Py_INCREF(&DeprecatedGeneratedWrappedType->PyType)
2625           Вызывает PyModule_AddObject(PyModule, DeprecatedGeneratedWrappedType->PyType.tp_name, (PyObject*)&DeprecatedGeneratedWrappedType->PyType)
2628         Вызывает RegisterWrappedEnumType(DeprecatedTypeRegistryName, &DeprecatedGeneratedWrappedType->PyType, !bIsBlueprintGeneratedType)
2630       Иначе
2632         Вызывает REPORT_PYTHON_GENERATION_ISSUE(Fatal, TEXT("Failed to generate Python glue code for deprecated enum '%s'!"), *DeprecatedTypeRegistryName.ToString())
2637   Записывает в GeneratedWrappedType->bIsReadyForUse значение true
2638   Возвращает &GeneratedWrappedType->PyType
2641 Вызывает REPORT_PYTHON_GENERATION_ISSUE(Fatal, TEXT("Failed to generate Python glue code for enum '%s'!"), *InEnum->GetPathName())
2642 Возвращает nullptr
```

<a id="sym-317116"></a>

## FPyWrapperTypeRegistry::GenerateWrappedEnumType::__anon4abbb9bd2a02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 2519 · function

```
FPyWrapperTypeRegistry::GenerateWrappedEnumType::__anon4abbb9bd2a02()
```

Лямбда AST · строки 2519–2521

```
2518 Захват лямбды — []
2520 Возвращает MakeShared<PyGenUtil::FGeneratedWrappedEnumType>()
```

<a id="sym-317117"></a>

## FPyWrapperTypeRegistry::RegisterWrappedEnumType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 2645 · function

```
void FPyWrapperTypeRegistry::RegisterWrappedEnumType(const FSoftObjectPath & EnumName,PyTypeObject * PyType,const bool InDetectNameConflicts)
```

AST · строки 2645–2652

```
2647 Если (InDetectNameConflicts)
2649   Вызывает RegisterPythonTypeName(UTF8_TO_TCHAR(PyType->tp_name), EnumName)
2651 Вызывает PythonWrappedEnums.Add(EnumName, PyType)
```

<a id="sym-317118"></a>

## FPyWrapperTypeRegistry::UnregisterWrappedEnumType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 2654 · function

```
void FPyWrapperTypeRegistry::UnregisterWrappedEnumType(const FSoftObjectPath & EnumName,PyTypeObject * PyType,const bool InUnregisterName)
```

AST · строки 2654–2661

```
2656 Если (InUnregisterName)
2658   Вызывает UnregisterPythonTypeName(UTF8_TO_TCHAR(PyType->tp_name), EnumName)
2660 Вызывает PythonWrappedEnums.Remove(EnumName)
```

<a id="sym-317119"></a>

## FPyWrapperTypeRegistry::HasWrappedEnumType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 2663 · function

```
bool FPyWrapperTypeRegistry::HasWrappedEnumType(const UEnum * InEnum) const
```

Возвращает результат PythonWrappedEnums.Contains с аргументами InEnum. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2663–2666

```
2665 Возвращает PythonWrappedEnums.Contains(InEnum)
```

<a id="sym-317120"></a>

## FPyWrapperTypeRegistry::GetWrappedEnumType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 2668 · function

```
PyTypeObject * FPyWrapperTypeRegistry::GetWrappedEnumType(const UEnum * InEnum) const
```

AST · строки 2668–2678

```
2670 Объявляет — PyTypeObject* PyType = &PyWrapperEnumType;
2672 Если (PyTypeObject* EnumPyType = PythonWrappedEnums.FindRef(InEnum))
2674   Записывает в PyType значение EnumPyType
2677 Возвращает PyType
```

<a id="sym-317121"></a>

## FPyWrapperTypeRegistry::GenerateWrappedDelegateType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 2680 · function

```
PyTypeObject * FPyWrapperTypeRegistry::GenerateWrappedDelegateType(const UFunction * InDelegateSignature,FGeneratedWrappedTypeReferences & OutGeneratedWrappedTypeReferences,TSet<FName> & OutDirtyModules,const EPyTypeGenerationFlags InGenerationFlags)
```

AST · строки 2680–2853

```
2682 Вызывает SCOPE_SECONDS_ACCUMULATOR(STAT_GenerateWrappedDelegateTotalTime)
2683 Вызывает INC_DWORD_STAT(STAT_GenerateWrappedDelegateCallCount)
2686 Объявляет — const FSoftObjectPath TypeRegistryName(InDelegateSignature);
2687 Если (PyTypeObject* ExistingPyType = PythonWrappedDelegates.FindRef(TypeRegistryName))
2689   Возвращает ExistingPyType
2693 Если (!InDelegateSignature->HasAnyFunctionFlags(FUNC_Delegate))
2695   Возвращает nullptr
2698 Вызывает INC_DWORD_STAT(STAT_GenerateWrappedDelegateObjCount)
2700 Объявляет — TSharedPtr<PyGenUtil::FGeneratedWrappedType> GeneratedWrappedType = GeneratedWrappedTypes.FindOrProduce( TypeRegistryName, []() { return MakeShared<PyGenUtil::FGeneratedWrappedType>(); } );
2709 Если (GeneratedWrappedType->bIsReadyForUse)
2711   Возвращает &GeneratedWrappedType->PyType
2714 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPyWrapperTypeRegistry::GenerateWrappedDelegateType)
2716 Объявляет — UE::TUniqueLock GeneratedWrappedTypeScopeLock(GeneratedWrappedType->Lock);
2717 Если (GeneratedWrappedType->bIsReadyForUse)
2719   Возвращает &GeneratedWrappedType->PyType
2722 Цикл — for (TFieldIterator<const FProperty> ParamIt(InDelegateSignature); ParamIt; ++ParamIt)
2724   Объявляет — const FProperty* Param = *ParamIt;
2725   Вызывает GatherWrappedTypesForPropertyReferences(Param, OutGeneratedWrappedTypeReferences)
2728 Объявляет — FString TypeDocString = PyGenUtil::PythonizeFunctionTooltip(PyGenUtil::ParseTooltip(PyGenUtil::GetFieldTooltip(InDelegateSignature)), InDelegateSignature);
2729 Вызывает PyGenUtil::AppendSourceInformationDocString(InDelegateSignature, TypeDocString)
2731 Объявляет — const FString DelegateBaseTypename = PyGenUtil::GetDelegatePythonName(InDelegateSignature);
2732 Записывает в GeneratedWrappedType->TypeDoc значение PyGenUtil::TCHARToUTF8Buffer(*TypeDocString)
2733 Записывает в GeneratedWrappedType->PyType.tp_flags значение Py_TPFLAGS_DEFAULT
2740 Объявляет — FNameBuilder NameBuilder;
2741 Если (UClass* OuterClass = Cast<UClass>(InDelegateSignature->GetOuter()))
2743   Объявляет — FString DelegateOuterClassName = PyGenUtil::GetClassPythonName(OuterClass);
2746   Обновляет NameBuilder операцией += с DelegateOuterClassName
2747   Обновляет NameBuilder операцией += с TEXT("_")
2748   Обновляет NameBuilder операцией += с DelegateBaseTypename
2752   Объявляет — FNameBuilder TypenameBuilder;
2753   Обновляет TypenameBuilder операцией += с DelegateOuterClassName
2754   Обновляет TypenameBuilder операцией += с TEXT("_")
2755   Обновляет TypenameBuilder операцией += с DelegateBaseTypename
2756   Записывает в GeneratedWrappedType->TypeName значение PyGenUtil::TCHARToUTF8Buffer(*TypenameBuilder)
2758 Иначе
2760   Обновляет NameBuilder операцией += с DelegateBaseTypename
2761   Записывает в GeneratedWrappedType->TypeName значение PyGenUtil::TCHARToUTF8Buffer(*DelegateBaseTypename)
2763 Обновляет NameBuilder операцией += с TEXT("__PythonCallable")
2765 Объявляет — FName PythonCallableForDelegateObjectName = *NameBuilder;
2768 Объявляет — auto CreatePythonCallableForDelegate_GameThread = [InDelegateSignature, PythonCallableForDelegateObjectName]() { // Generate the proxy class needed to wrap Python callables in Unreal delegates UClass* PythonCallableForDelegateClass = NewObject<UClass>(GetPythonTypeContainer(), PythonCallableForDelegateObjectName, RF_Public | RF_Transient); UFunction* PythonCallableForDelegateFunc = nullptr; { FObjectDuplicationParameters FuncDuplicationParams(const_cast<UFunction*>(InDelegateSignature), PythonCallableForDelegateClass); FuncDuplicationParams.DestName = UPythonCallableForDelegate::GeneratedFuncName; FuncDuplicationParams.InternalFlagMask &= ~EInternalObjectFlags::Native; PythonCallableForDelegateFunc = CastChecked<UFunction>(StaticDuplicateObjectEx(FuncDuplicationParams)); } PythonCallableForDelegateFunc->FunctionFlags = (PythonCallableForDelegateFunc->FunctionFlags | FUNC_Native) & ~(FUNC_Delegate | FUNC_MulticastDelegate); PythonCallableForDelegateFunc->SetNativeFunc(&UPythonCallableForDelegate::CallPythonNative); PythonCallableForDelegateFunc->StaticLink(true); PythonCallableForDelegateClass->AddFunctionToFunctionMap(PythonCallableForDelegateFunc, PythonCallableForDelegateFunc->GetFName()); PythonCallableForDelegateClass->SetSuperStruct(UPythonCallableForDelegate::StaticClass()); PythonCallableForDelegateClass->ClassFlags |= CLASS_HideDropDown; PythonCallableForDelegateClass->Bind(); PythonCallableForDelegateClass->StaticLink(true); PythonCallableForDelegateClass->AssembleReferenceTokenStream(); PythonCallableForDelegateClass->GetDefaultObject(); return PythonCallableForDelegateClass; };
2794 Если (InDelegateSignature->HasAnyFunctionFlags(FUNC_MulticastDelegate))
2796   Записывает в GeneratedWrappedType->PyType.tp_basicsize значение sizeof(FPyWrapperMulticastDelegate)
2797   Записывает в GeneratedWrappedType->PyType.tp_base значение &PyWrapperMulticastDelegateType
2799   Объявляет — TSharedRef<FPyWrapperMulticastDelegateMetaData> DelegateMetaData = MakeShared<FPyWrapperMulticastDelegateMetaData>();
2800   Вызывает DelegateMetaData->DelegateSignature.SetFunction(InDelegateSignature)
2801   Записывает в GeneratedWrappedType->MetaData значение DelegateMetaData
2803   Вызывает PyGenUtil::FMultithreadedGenerationContext::EnqueueGameThreadTask( [DelegateMetaData, CreatePythonCallableForDelegate_GameThread]() { DelegateMetaData->PythonCallableForDelegateClass = CreatePythonCallableForDelegate_GameThread(); } )
2810 Иначе
2812   Записывает в GeneratedWrappedType->PyType.tp_basicsize значение sizeof(FPyWrapperDelegate)
2813   Записывает в GeneratedWrappedType->PyType.tp_base значение &PyWrapperDelegateType
2815   Объявляет — TSharedRef<FPyWrapperDelegateMetaData> DelegateMetaData = MakeShared<FPyWrapperDelegateMetaData>();
2816   Вызывает DelegateMetaData->DelegateSignature.SetFunction(InDelegateSignature)
2817   Записывает в GeneratedWrappedType->MetaData значение DelegateMetaData
2819   Вызывает PyGenUtil::FMultithreadedGenerationContext::EnqueueGameThreadTask( [DelegateMetaData, CreatePythonCallableForDelegate_GameThread]() { DelegateMetaData->PythonCallableForDelegateClass = CreatePythonCallableForDelegate_GameThread(); } )
2827 Если (GeneratedWrappedType->Finalize())
2829   Объявляет — const FName UnrealModuleName = *PyGenUtil::GetFieldModule(InDelegateSignature);
2830   Если (!UnrealModuleName.IsNone())
2832     Вызывает GeneratedWrappedTypesForModule.Add(UnrealModuleName, TypeRegistryName)
2833     Вызывает OutDirtyModules.Add(UnrealModuleName)
2835     Объявляет — const FString PyModuleName = PyGenUtil::GetModulePythonName(UnrealModuleName);
2838     Объявляет — FPyScopedGIL GIL;
2839     Объявляет — PyObject* PyModule = PyImport_AddModule(TCHAR_TO_UTF8(*PyModuleName));
2841     Вызывает Py_INCREF(&GeneratedWrappedType->PyType)
2842     Вызывает PyModule_AddObject(PyModule, GeneratedWrappedType->PyType.tp_name, (PyObject*)&GeneratedWrappedType->PyType)
2845   Вызывает RegisterWrappedDelegateType(TypeRegistryName, &GeneratedWrappedType->PyType)
2847   Записывает в GeneratedWrappedType->bIsReadyForUse значение true
2848   Возвращает &GeneratedWrappedType->PyType
2851 Вызывает REPORT_PYTHON_GENERATION_ISSUE(Fatal, TEXT("Failed to generate Python glue code for delegate '%s'!"), *InDelegateSignature->GetPathName())
2852 Возвращает nullptr
```

<a id="sym-317122"></a>

## FPyWrapperTypeRegistry::GenerateWrappedDelegateType::__anon4abbb9bd2b02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 2704 · function

```
FPyWrapperTypeRegistry::GenerateWrappedDelegateType::__anon4abbb9bd2b02()
```

Лямбда AST · строки 2704–2706

```
2703 Захват лямбды — []
2705 Возвращает MakeShared<PyGenUtil::FGeneratedWrappedType>()
```

<a id="sym-317123"></a>

## FPyWrapperTypeRegistry::GenerateWrappedDelegateType::__anon4abbb9bd2c02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 2770 · function

```
FPyWrapperTypeRegistry::GenerateWrappedDelegateType::__anon4abbb9bd2c02()
```

Лямбда AST · строки 2770–2792

```
2769 Захват лямбды — [InDelegateSignature, PythonCallableForDelegateObjectName]
2772 Объявляет — UClass* PythonCallableForDelegateClass = NewObject<UClass>(GetPythonTypeContainer(), PythonCallableForDelegateObjectName, RF_Public | RF_Transient);
2773 Объявляет — UFunction* PythonCallableForDelegateFunc = nullptr;
2775 Объявляет — FObjectDuplicationParameters FuncDuplicationParams(const_cast<UFunction*>(InDelegateSignature), PythonCallableForDelegateClass);
2776 Записывает в FuncDuplicationParams.DestName значение UPythonCallableForDelegate::GeneratedFuncName
2777 Обновляет FuncDuplicationParams.InternalFlagMask операцией &= с ~EInternalObjectFlags::Native
2778 Записывает в PythonCallableForDelegateFunc значение CastChecked<UFunction>(StaticDuplicateObjectEx(FuncDuplicationParams))
2780 Записывает в PythonCallableForDelegateFunc->FunctionFlags значение (PythonCallableForDelegateFunc->FunctionFlags | FUNC_Native) & ~(FUNC_Delegate | FUNC_MulticastDelegate)
2781 Вызывает PythonCallableForDelegateFunc->SetNativeFunc(&UPythonCallableForDelegate::CallPythonNative)
2782 Вызывает PythonCallableForDelegateFunc->StaticLink(true)
2783 Вызывает PythonCallableForDelegateClass->AddFunctionToFunctionMap(PythonCallableForDelegateFunc, PythonCallableForDelegateFunc->GetFName())
2784 Вызывает PythonCallableForDelegateClass->SetSuperStruct(UPythonCallableForDelegate::StaticClass())
2785 Обновляет PythonCallableForDelegateClass->ClassFlags операцией |= с CLASS_HideDropDown
2786 Вызывает PythonCallableForDelegateClass->Bind()
2787 Вызывает PythonCallableForDelegateClass->StaticLink(true)
2788 Вызывает PythonCallableForDelegateClass->AssembleReferenceTokenStream()
2789 Вызывает PythonCallableForDelegateClass->GetDefaultObject()
2791 Возвращает PythonCallableForDelegateClass
```

<a id="sym-317124"></a>

## FPyWrapperTypeRegistry::GenerateWrappedDelegateType::__anon4abbb9bd2d02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 2805 · function

```
FPyWrapperTypeRegistry::GenerateWrappedDelegateType::__anon4abbb9bd2d02()
```

Лямбда AST · строки 2805–2807

```
2804 Захват лямбды — [DelegateMetaData, CreatePythonCallableForDelegate_GameThread]
2806 Записывает в DelegateMetaData->PythonCallableForDelegateClass значение CreatePythonCallableForDelegate_GameThread()
```

<a id="sym-317125"></a>

## FPyWrapperTypeRegistry::GenerateWrappedDelegateType::__anon4abbb9bd2e02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 2821 · function

```
FPyWrapperTypeRegistry::GenerateWrappedDelegateType::__anon4abbb9bd2e02()
```

Лямбда AST · строки 2821–2823

```
2820 Захват лямбды — [DelegateMetaData, CreatePythonCallableForDelegate_GameThread]
2822 Записывает в DelegateMetaData->PythonCallableForDelegateClass значение CreatePythonCallableForDelegate_GameThread()
```

<a id="sym-317126"></a>

## FPyWrapperTypeRegistry::RegisterWrappedDelegateType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 2855 · function

```
void FPyWrapperTypeRegistry::RegisterWrappedDelegateType(const FSoftObjectPath & DelegateName,PyTypeObject * PyType,const bool InDetectNameConflicts)
```

AST · строки 2855–2862

```
2857 Если (InDetectNameConflicts)
2859   Вызывает RegisterPythonTypeName(UTF8_TO_TCHAR(PyType->tp_name), DelegateName)
2861 Вызывает PythonWrappedDelegates.Add(DelegateName, PyType)
```

<a id="sym-317127"></a>

## FPyWrapperTypeRegistry::UnregisterWrappedDelegateType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 2864 · function

```
void FPyWrapperTypeRegistry::UnregisterWrappedDelegateType(const FSoftObjectPath & DelegateName,PyTypeObject * PyType,const bool InUnregisterName)
```

AST · строки 2864–2871

```
2866 Если (InUnregisterName)
2868   Вызывает UnregisterPythonTypeName(UTF8_TO_TCHAR(PyType->tp_name), DelegateName)
2870 Вызывает PythonWrappedDelegates.Remove(DelegateName)
```

<a id="sym-317128"></a>

## FPyWrapperTypeRegistry::HasWrappedDelegateType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 2873 · function

```
bool FPyWrapperTypeRegistry::HasWrappedDelegateType(const UFunction * InDelegateSignature) const
```

Возвращает результат PythonWrappedDelegates.Contains с аргументами InDelegateSignature. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2873–2876

```
2875 Возвращает PythonWrappedDelegates.Contains(InDelegateSignature)
```

<a id="sym-317129"></a>

## FPyWrapperTypeRegistry::GetWrappedDelegateType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 2878 · function

```
PyTypeObject * FPyWrapperTypeRegistry::GetWrappedDelegateType(const UFunction * InDelegateSignature) const
```

AST · строки 2878–2888

```
2880 Объявляет — PyTypeObject* PyType = InDelegateSignature->HasAnyFunctionFlags(FUNC_MulticastDelegate) ? &PyWrapperMulticastDelegateType : &PyWrapperDelegateType;
2882 Если (PyTypeObject* DelegatePyType = PythonWrappedDelegates.FindRef(InDelegateSignature))
2884   Записывает в PyType значение DelegatePyType
2887 Возвращает PyType
```

<a id="sym-317130"></a>

## FPyWrapperTypeRegistry::GatherWrappedTypesForPropertyReferences

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 2890 · function

```
void FPyWrapperTypeRegistry::GatherWrappedTypesForPropertyReferences(const FProperty * InProp,FGeneratedWrappedTypeReferences & OutGeneratedWrappedTypeReferences) const
```

AST · строки 2890–2967

```
2892 Если (const FObjectProperty* ObjProp = CastField<const FObjectProperty>(InProp))
2894   Если (ObjProp->PropertyClass && !PythonWrappedClasses.Contains(ObjProp->PropertyClass))
2896     Вызывает OutGeneratedWrappedTypeReferences.ClassReferences.Add(ObjProp->PropertyClass)
2898   Завершает вызов без значения
2901 Если (const FStructProperty* StructProp = CastField<const FStructProperty>(InProp))
2903   Если (!PythonWrappedStructs.Contains(StructProp->Struct))
2905     Вызывает OutGeneratedWrappedTypeReferences.StructReferences.Add(StructProp->Struct)
2907   Завершает вызов без значения
2910 Если (const FEnumProperty* EnumProp = CastField<const FEnumProperty>(InProp))
2912   Если (!PythonWrappedStructs.Contains(EnumProp->GetEnum()))
2914     Вызывает OutGeneratedWrappedTypeReferences.EnumReferences.Add(EnumProp->GetEnum())
2916   Завершает вызов без значения
2919 Если (const FByteProperty* ByteProp = CastField<const FByteProperty>(InProp))
2921   Если (ByteProp->Enum)
2923     Если (!PythonWrappedStructs.Contains(ByteProp->Enum))
2925       Вызывает OutGeneratedWrappedTypeReferences.EnumReferences.Add(ByteProp->Enum)
2928   Завершает вызов без значения
2931 Если (const FDelegateProperty* DelegateProp = CastField<const FDelegateProperty>(InProp))
2933   Если (!PythonWrappedStructs.Contains(DelegateProp->SignatureFunction))
2935     Вызывает OutGeneratedWrappedTypeReferences.DelegateReferences.Add(DelegateProp->SignatureFunction)
2937   Завершает вызов без значения
2940 Если (const FMulticastDelegateProperty* DelegateProp = CastField<const FMulticastDelegateProperty>(InProp))
2942   Если (!PythonWrappedStructs.Contains(DelegateProp->SignatureFunction))
2944     Вызывает OutGeneratedWrappedTypeReferences.DelegateReferences.Add(DelegateProp->SignatureFunction)
2946   Завершает вызов без значения
2949 Если (const FArrayProperty* ArrayProp = CastField<const FArrayProperty>(InProp))
2951   Вызывает GatherWrappedTypesForPropertyReferences(ArrayProp->Inner, OutGeneratedWrappedTypeReferences)
2952   Завершает вызов без значения
2955 Если (const FSetProperty* SetProp = CastField<const FSetProperty>(InProp))
2957   Вызывает GatherWrappedTypesForPropertyReferences(SetProp->ElementProp, OutGeneratedWrappedTypeReferences)
2958   Завершает вызов без значения
2961 Если (const FMapProperty* MapProp = CastField<const FMapProperty>(InProp))
2963   Вызывает GatherWrappedTypesForPropertyReferences(MapProp->KeyProp, OutGeneratedWrappedTypeReferences)
2964   Вызывает GatherWrappedTypesForPropertyReferences(MapProp->ValueProp, OutGeneratedWrappedTypeReferences)
2965   Завершает вызов без значения
```

<a id="sym-317131"></a>

## FPyWrapperTypeRegistry::GenerateStubCodeForWrappedTypes

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 2969 · function

```
void FPyWrapperTypeRegistry::GenerateStubCodeForWrappedTypes(const EPyOnlineDocsFilterFlags InDocGenFlags) const
```

AST с фрагментами · строки 2969–3316

```
2971 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPyWrapperTypeRegistry::GenerateStubCodeForWrappedTypes)
2973 Вызывает UE_LOGF(LogPython, Display, "Generating Python API stub file...")
2976 Объявляет — FSlowHeartBeatScope SuspendHeartBeat;
2977 Объявляет — FDisableHitchDetectorScope SuspendGameThreadHitch;
2979 Объявляет — FScopedSlowTask SlowTask(1, LOCTEXT("GeneratingPythonStubFile", "Generating unreal.py..."));
2980 Записывает в SlowTask.Visibility значение ESlowTaskVisibility::Important
2981 Вызывает SlowTask.MakeDialog()
2983 Объявляет — FPyScopedGIL GIL;
2984 Объявляет — FPyFileWriter PythonScript;
2986 Если (PyGenUtil::IsTypeHintingEnabled())
2989   Вызывает PythonScript.WriteLine(TEXT("from __future__ import annotations"))
2992 Объявляет — TUniquePtr<FPyOnlineDocsWriter> OnlineDocsWriter;
2993 Объявляет — TSharedPtr<FPyOnlineDocsModule> OnlineDocsUnrealModule;
2994 Объявляет — TSharedPtr<FPyOnlineDocsSection> OnlineDocsNativeTypesSection;
2995 Объявляет — TSharedPtr<FPyOnlineDocsSection> OnlineDocsEnumTypesSection;
2996 Объявляет — TSharedPtr<FPyOnlineDocsSection> OnlineDocsDelegateTypesSection;
2997 Объявляет — TSharedPtr<FPyOnlineDocsSection> OnlineDocsStructTypesSection;
2998 Объявляет — TSharedPtr<FPyOnlineDocsSection> OnlineDocsClassTypesSection;
3000 Если (EnumHasAnyFlags(InDocGenFlags, EPyOnlineDocsFilterFlags::IncludeAll))
3002   Записывает в OnlineDocsWriter значение MakeUnique<FPyOnlineDocsWriter>()
3003   Записывает в OnlineDocsUnrealModule значение OnlineDocsWriter->CreateModule(TEXT("unreal"))
3004   Записывает в OnlineDocsNativeTypesSection значение OnlineDocsWriter->CreateSection(TEXT("Native Types"))
3005   Записывает в OnlineDocsStructTypesSection значение OnlineDocsWriter->CreateSection(TEXT("Struct Types"))
3006   Записывает в OnlineDocsClassTypesSection значение OnlineDocsWriter->CreateSection(TEXT("Class Types"))
3007   Записывает в OnlineDocsEnumTypesSection значение OnlineDocsWriter->CreateSection(TEXT("Enum Types"))
3008   Записывает в OnlineDocsDelegateTypesSection значение OnlineDocsWriter->CreateSection(TEXT("Delegate Types"))
3010   Вызывает UE::Python::SetGeneratingOnlineDoc(true)
3016 Объявляет — TArray<FString> AdditionalPythonCode;
3018 Объявляет — TArray<FName> ModuleNames;
3019 Вызывает GeneratedWrappedTypesForModule.GetKeys(ModuleNames)
3020 Вызывает ModuleNames.Sort(FNameLexicalLess())
3022 Объявляет — bool bExportedImports = false;
3023 Перебор — for (const FName& ModuleName : ModuleNames)
3025   Объявляет — const FString PythonBaseModuleName = PyGenUtil::GetModulePythonName(ModuleName, false);
3026   Объявляет — const FString PythonModuleName = FString::Printf(TEXT("unreal_%s"), *PythonBaseModuleName);
3028   Объявляет — FString ModuleFilename;
3029   Если (PyUtil::IsModuleAvailableForImport(*PythonModuleName, &PyUtil::GetOnDiskUnrealModulesCache(), &ModuleFilename))
3032     Записывает в ModuleFilename значение FPaths::ChangeExtension(ModuleFilename, TEXT(".py"))
3033     Если (FPaths::FileExists(ModuleFilename))
3035       Объявляет — TArray<FString> PythonFile;
3036       Если (FFileHelper::LoadFileToStringArray(PythonFile, *ModuleFilename))
3039         Перебор — for (FString& PythonFileLine : PythonFile)
3041           Вызывает PythonFileLine.ReplaceInline(TEXT("\t"), TEXT("    "))
3044           Если (PythonFileLine.Contains(TEXT("import "), ESearchCase::CaseSensitive))
3046             Если (!PythonFileLine.Contains(TEXT("unreal"), ESearchCase::CaseSensitive))
3048               Записывает в bExportedImports значение true
3049               Вызывает PythonScript.WriteLine(PythonFileLine.TrimStart())
3051             Переходит к следующей итерации — continue;
3054           Если (OnlineDocsUnrealModule.IsValid())
3057             Если (PythonFileLine.StartsWith(TEXT("def "), ESearchCase::CaseSensitive))
3060               Объявляет — FString FunctionName;
3061               Цикл — for (const TCHAR* CharPtr = *PythonFileLine + 4; *CharPtr && *CharPtr != TEXT('('); ++CharPtr)
3063                 Обновляет FunctionName операцией += с *CharPtr
3065               Вызывает FunctionName.TrimStartAndEndInline()
3067               Вызывает OnlineDocsUnrealModule->AccumulateFunction(*FunctionName)
3071           Если (OnlineDocsNativeTypesSection.IsValid())
3074             Если (PythonFileLine.StartsWith(TEXT("class "), ESearchCase::CaseSensitive))
3077               Объявляет — FString ClassName;
3078               Цикл — for (const TCHAR* CharPtr = *PythonFileLine + 6; *CharPtr && *CharPtr != TEXT('(') && *CharPtr != TEXT(':'); ++CharPtr)
3080                 Обновляет ClassName операцией += с *CharPtr
3082               Вызывает ClassName.TrimStartAndEndInline()
3084               Вызывает OnlineDocsNativeTypesSection->AccumulateClass(*ClassName)
3089           Вызывает AdditionalPythonCode.Add(MoveTemp(PythonFileLine))
3091         Вызывает AdditionalPythonCode.AddDefaulted()
3096 Если (bExportedImports)
3098   Вызывает PythonScript.WriteNewLine()
3101 Если (PyGenUtil::IsTypeHintingEnabled())
3103   Вызывает PythonScript.WriteLine(TEXT("from typing import Any, Callable, Dict, ItemsView, Iterable, Iterator, KeysView, List, Mapping, MutableMapping, MutableSequence, MutableSet, Optional, Set, Sequence, Tuple, Type, TypeVar, Union, ValuesView"))
3104   Вызывает PythonScript.WriteLine(TEXT("_T = TypeVar('_T')"))
3105   Вызывает PythonScript.WriteLine(TEXT("_ElemType = TypeVar('_ElemType')"))
3106   Вызывает PythonScript.WriteLine(TEXT("_KeyType = TypeVar('_KeyType')"))
3107   Вызывает PythonScript.WriteLine(TEXT("_ValueType = TypeVar('_ValueType')"))
3108   Вызывает PythonScript.WriteLine(TEXT("_ValueType = TypeVar('_ValueType')"))
3109   Вызывает PythonScript.WriteLine(TEXT("_EngineSubsystemTypeVar = TypeVar('_EngineSubsystemTypeVar', bound='EngineSubsystem')"))
3110   Вызывает PythonScript.WriteLine(TEXT("_EditorSubsystemTypeVar  = TypeVar('_EditorSubsystemTypeVar', bound='EditorSubsystem')"))
3111   Вызывает PythonScript.WriteNewLine()
3115 Объявляет — TSet<FSoftObjectPath> GeneratedTypesToSkip;
3118 Вызывает UE_LOGF(LogPython, Display, "  ...generating Python API: glue code (types)")
3119 Вызывает PythonScript.WriteLine(TEXT("##### Glue Code #####"))
3120 Вызывает PythonScript.WriteNewLine()
3122 Перебор — for (const PyGenUtil::FNativePythonModule& NativePythonModule : NativePythonModules)
3124   Перебор — for (PyTypeObject* PyType : NativePythonModule.PyModuleTypes)
3126     Вызывает GenerateStubCodeForWrappedType(PyType, nullptr, PythonScript, OnlineDocsNativeTypesSection.Get())
3128     Если (PyType == &PyWrapperEnumType)
3131       Если (const UEnum* PropertyAccessChangeNotifyModeEnum = StaticEnum<EPropertyAccessChangeNotifyMode>())
3133         Объявляет — FSoftObjectPath PropertyAccessChangeNotifyModeEnumPath = PropertyAccessChangeNotifyModeEnum;
3134         Если (TSharedPtr<PyGenUtil::FGeneratedWrappedType> GeneratedWrappedType = GeneratedWrappedTypes.FindRef(PropertyAccessChangeNotifyModeEnumPath))
3136           Вызывает GenerateStubCodeForWrappedType(&GeneratedWrappedType->PyType, GeneratedWrappedType.Get(), PythonScript, OnlineDocsEnumTypesSection.Get())
3137           Вызывает GeneratedTypesToSkip.Add(MoveTemp(PropertyAccessChangeNotifyModeEnumPath))
3147 Объявляет — auto ProcessWrappedDataArray = [this, &PythonScript, &GeneratedTypesToSkip, InDocGenFlags](const auto& WrappedData, const TSharedPtr<FPyOnlineDocsSection>& OnlineDocsSection) { if (OnlineDocsSection.IsValid()) { UE_LOGF(LogPython, Display, "  ...generating Python API: %ls", *OnlineDocsSection->GetName()); PythonScript.WriteLine(FString::Printf(TEXT("##### %s #####"), *OnlineDocsSection->GetName())); PythonScript.WriteNewLine(); } FString ProjectTopDir; if (FPaths::IsProjectFilePathSet()) { ProjectTopDir = FPaths::GetCleanFilename(FPaths::ProjectDir()); } struct FSortableGeneratedWrappedType { FString TypePathStr; TSharedPtr<PyGenUtil::FGeneratedWrappedType> GeneratedWrappedType; PyTypeObject* PyTypeObject = nullptr; int32 InheritanceDepth = 0; }; TArray<FSortableGeneratedWrappedType> SortableWrappedDataArray; SortableWrappedDataArray.Reserve(WrappedData.Num()); WrappedData.ForEach([this, InDocGenFlags, &ProjectTopDir, &OnlineDocsSection, &GeneratedTypesToSkip, &SortableWrappedDataArray](const auto& WrappedDataPair) { if (GeneratedTypesToSkip.Contains(WrappedDataPair.Key)) { return; } TSharedPtr<PyGenUtil::FGeneratedWrappedType> GeneratedWrappedType = GeneratedWrappedTypes.FindRef(WrappedDataPair.Key); if ((InDocGenFlags != EPyOnlineDocsFilterFlags::IncludeAll) && GeneratedWrappedType.IsValid() && OnlineDocsSection.IsValid()) { const UField* MetaType = GeneratedWrappedType->MetaData->GetMetaType(); FString ModulePath; if (MetaType) { FSourceCodeNavigation::FindModulePath(MetaType->GetPackage(), ModulePath); } if (!ModulePath.IsEmpty()) { // Is Project class? if (!ProjectTopDir.IsEmpty() && (ModulePath.Contains(ProjectTopDir))) { // Optionally exclude Project classes if (!EnumHasAnyFlags(InDocGenFlags, EPyOnlineDocsFilterFlags::IncludeProject)) { return; } } // Is Enterprise class else if (ModulePath.Contains(TEXT("/Enterprise/"))) { // Optionally exclude Enterprise classes if (!EnumHasAnyFlags(InDocGenFlags, EPyOnlineDocsFilterFlags::IncludeEngine)) { return; } } // is internal class else if (FPaths::IsRestrictedPath(ModulePath)) { // Optionally exclude internal classes if (!EnumHasAnyFlags(InDocGenFlags, EPyOnlineDocsFilterFlags::IncludeInternal)) { return; } } // Everything else is considered an "Engine" class else { // Optionally exclude engine classes if (!EnumHasAnyFlags(InDocGenFlags, EPyOnlineDocsFilterFlags::IncludeEngine)) { return; } } } // else if cannot determine origin then include } int32 InheritanceDepth = 0; for (PyTypeObject* PyType = WrappedDataPair.Value; PyType; PyType = PyType->tp_base) { ++InheritanceDepth; } SortableWrappedDataArray.Add({ WrappedDataPair.Key.ToString(), MoveTemp(GeneratedWrappedType), WrappedDataPair.Value, InheritanceDepth }); }); SortableWrappedDataArray.Sort([](const FSortableGeneratedWrappedType& One, const FSortableGeneratedWrappedType& Two) { // Primary sort by inheritance depth, so that parent classes appear before child classes if (One.InheritanceDepth < Two.InheritanceDepth) { return true; } if (One.InheritanceDepth > Two.InheritanceDepth) { return false; } // Secondary sort by path name, just for determinism return One.TypePathStr < Two.TypePathStr; }); for (const FSortableGeneratedWrappedType& SortableWrappedData : SortableWrappedDataArray) { GenerateStubCodeForWrappedType(SortableWrappedData.PyTypeObject, SortableWrappedData.GeneratedWrappedType.Get(), PythonScript, OnlineDocsSection.Get()); } };
3267 Вызывает ProcessWrappedDataArray(PythonWrappedEnums, OnlineDocsEnumTypesSection)
3268 Вызывает ProcessWrappedDataArray(PythonWrappedDelegates, OnlineDocsDelegateTypesSection)
3269 Вызывает ProcessWrappedDataArray(PythonWrappedStructs, OnlineDocsStructTypesSection)
3270 Вызывает ProcessWrappedDataArray(PythonWrappedClasses, OnlineDocsClassTypesSection)
3273 Вызывает UE_LOGF(LogPython, Display, "  ...generating Python API: glue code (methods)")
3274 Вызывает PythonScript.WriteLine(TEXT("##### Glue Code #####"))
3275 Вызывает PythonScript.WriteNewLine()
3277 Перебор — for (const PyGenUtil::FNativePythonModule& NativePythonModule : NativePythonModules)
3279   Цикл — for (PyMethodDef* MethodDef = NativePythonModule.PyModuleMethods; MethodDef && MethodDef->ml_name; ++MethodDef)
3282     Объявляет — FString MethodDecl = UE::Python::GenerateMethodDecl(MethodDef, TEXT("unreal"));
3283     Вызывает PythonScript.WriteLine(MethodDecl)
3284     Вызывает PythonScript.IncreaseIndent()
3285     Вызывает PythonScript.WriteDocString(UTF8_TO_TCHAR(MethodDef->ml_doc))
3286     Вызывает PythonScript.WriteLine(TEXT("..."))
3287     Вызывает PythonScript.DecreaseIndent()
3288     Вызывает PythonScript.WriteNewLine()
3290     Если (OnlineDocsUnrealModule.IsValid())
3292       Вызывает OnlineDocsUnrealModule->AccumulateFunction(UTF8_TO_TCHAR(MethodDef->ml_name))
3298 Вызывает UE_LOGF(LogPython, Display, "  ...generating Python API: additional code")
3299 Вызывает PythonScript.WriteLine(TEXT("##### Additional Code #####"))
3300 Вызывает PythonScript.WriteNewLine()
3302 Перебор — for (const FString& AdditionalPythonLine : AdditionalPythonCode)
3304   Вызывает PythonScript.WriteLine(AdditionalPythonLine)
3307 Объявляет — const FString PythonSourceFilename = FPaths::ConvertRelativePathToFull(FPaths::ProjectIntermediateDir()) / TEXT("PythonStub") / TEXT("unreal.py");
3308 Вызывает PythonScript.SaveFile(*PythonSourceFilename)
3309 Вызывает UE_LOGF(LogPython, Display, "  ...generated: %ls", *PythonSourceFilename)
3311 Если (OnlineDocsWriter.IsValid())
3314   Вызывает OnlineDocsWriter->GenerateFiles(PythonSourceFilename)
```

<a id="sym-317132"></a>

## FPyWrapperTypeRegistry::GenerateStubCodeForWrappedTypes::__anon4abbb9bd2f02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 3148 · function

```
FPyWrapperTypeRegistry::GenerateStubCodeForWrappedTypes::__anon4abbb9bd2f02(const auto& WrappedData, const TSharedPtr<FPyOnlineDocsSection>& OnlineDocsSection)
```

Лямбда AST · строки 3148–3265

```
3147 Захват лямбды — [this, &PythonScript, &GeneratedTypesToSkip, InDocGenFlags]
3149 Если (OnlineDocsSection.IsValid())
3151   Вызывает UE_LOGF(LogPython, Display, "  ...generating Python API: %ls", *OnlineDocsSection->GetName())
3152   Вызывает PythonScript.WriteLine(FString::Printf(TEXT("##### %s #####"), *OnlineDocsSection->GetName()))
3153   Вызывает PythonScript.WriteNewLine()
3156 Объявляет — FString ProjectTopDir;
3157 Если (FPaths::IsProjectFilePathSet())
3159   Записывает в ProjectTopDir значение FPaths::GetCleanFilename(FPaths::ProjectDir())
3162 Операция — struct FSortableGeneratedWrappedType { FString TypePathStr; TSharedPtr<PyGenUtil::FGeneratedWrappedType> GeneratedWrappedType; PyTypeObject* PyTypeObject = nullptr; int32 InheritanceDepth = 0; }
3170 Объявляет — TArray<FSortableGeneratedWrappedType> SortableWrappedDataArray;
3171 Вызывает SortableWrappedDataArray.Reserve(WrappedData.Num())
3173 Вызывает WrappedData.ForEach([this, InDocGenFlags, &ProjectTopDir, &OnlineDocsSection, &GeneratedTypesToSkip, &SortableWrappedDataArray](const auto& WrappedDataPair) { if (GeneratedTypesToSkip.Contains(WrappedDataPair.Key)) { return; } TSharedPtr<PyGenUtil::FGeneratedWrappedType> GeneratedWrappedType = GeneratedWrappedTypes.FindRef(WrappedDataPair.Key); if ((InDocGenFlags != EPyOnlineDocsFilterFlags::IncludeAll) && GeneratedWrappedType.IsValid() && OnlineDocsSection.IsValid()) { const UField* MetaType = GeneratedWrappedType->MetaData->GetMetaType(); FString ModulePath; if (MetaType) { FSourceCodeNavigation::FindModulePath(MetaType->GetPackage(), ModulePath); } if (!ModulePath.IsEmpty()) { // Is Project class? if (!ProjectTopDir.IsEmpty() && (ModulePath.Contains(ProjectTopDir))) { // Optionally exclude Project classes if (!EnumHasAnyFlags(InDocGenFlags, EPyOnlineDocsFilterFlags::IncludeProject)) { return; } } // Is Enterprise class else if (ModulePath.Contains(TEXT("/Enterprise/"))) { // Optionally exclude Enterprise classes if (!EnumHasAnyFlags(InDocGenFlags, EPyOnlineDocsFilterFlags::IncludeEngine)) { return; } } // is internal class else if (FPaths::IsRestrictedPath(ModulePath)) { // Optionally exclude internal classes if (!EnumHasAnyFlags(InDocGenFlags, EPyOnlineDocsFilterFlags::IncludeInternal)) { return; } } // Everything else is considered an "Engine" class else { // Optionally exclude engine classes if (!EnumHasAnyFlags(InDocGenFlags, EPyOnlineDocsFilterFlags::IncludeEngine)) { return; } } } // else if cannot determine origin then include } int32 InheritanceDepth = 0; for (PyTypeObject* PyType = WrappedDataPair.Value; PyType; PyType = PyType->tp_base) { ++InheritanceDepth; } SortableWrappedDataArray.Add({ WrappedDataPair.Key.ToString(), MoveTemp(GeneratedWrappedType), WrappedDataPair.Value, InheritanceDepth }); })
3245 Вызывает SortableWrappedDataArray.Sort([](const FSortableGeneratedWrappedType& One, const FSortableGeneratedWrappedType& Two) { // Primary sort by inheritance depth, so that parent classes appear before child classes if (One.InheritanceDepth < Two.InheritanceDepth) { return true; } if (One.InheritanceDepth > Two.InheritanceDepth) { return false; } // Secondary sort by path name, just for determinism return One.TypePathStr < Two.TypePathStr; })
3261 Перебор — for (const FSortableGeneratedWrappedType& SortableWrappedData : SortableWrappedDataArray)
3263   Вызывает GenerateStubCodeForWrappedType(SortableWrappedData.PyTypeObject, SortableWrappedData.GeneratedWrappedType.Get(), PythonScript, OnlineDocsSection.Get())
```

<a id="sym-317133"></a>

## FPyWrapperTypeRegistry::GenerateStubCodeForWrappedTypes::__anon4abbb9bd2f02::__anon4abbb9bd3002

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 3174 · function

```
FPyWrapperTypeRegistry::GenerateStubCodeForWrappedTypes::__anon4abbb9bd2f02::__anon4abbb9bd3002(const auto& WrappedDataPair)
```

Лямбда AST · строки 3174–3243

```
3173 Захват лямбды — [this, InDocGenFlags, &ProjectTopDir, &OnlineDocsSection, &GeneratedTypesToSkip, &SortableWrappedDataArray]
3175 Если (GeneratedTypesToSkip.Contains(WrappedDataPair.Key))
3177   Завершает вызов без значения
3180 Объявляет — TSharedPtr<PyGenUtil::FGeneratedWrappedType> GeneratedWrappedType = GeneratedWrappedTypes.FindRef(WrappedDataPair.Key);
3182 Если ((InDocGenFlags != EPyOnlineDocsFilterFlags::IncludeAll) && GeneratedWrappedType.IsValid() && OnlineDocsSection.IsValid())
3184   Объявляет — const UField* MetaType = GeneratedWrappedType->MetaData->GetMetaType();
3186   Объявляет — FString ModulePath;
3188   Если (MetaType)
3190     Вызывает FSourceCodeNavigation::FindModulePath(MetaType->GetPackage(), ModulePath)
3193   Если (!ModulePath.IsEmpty())
3196     Если (!ProjectTopDir.IsEmpty() && (ModulePath.Contains(ProjectTopDir)))
3200       Если (!EnumHasAnyFlags(InDocGenFlags, EPyOnlineDocsFilterFlags::IncludeProject))
3202         Завершает вызов без значения
3206     Иначе
3206       Если (ModulePath.Contains(TEXT("/Enterprise/")))
3209         Если (!EnumHasAnyFlags(InDocGenFlags, EPyOnlineDocsFilterFlags::IncludeEngine))
3211           Завершает вызов без значения
3215       Иначе
3215         Если (FPaths::IsRestrictedPath(ModulePath))
3218           Если (!EnumHasAnyFlags(InDocGenFlags, EPyOnlineDocsFilterFlags::IncludeInternal))
3220             Завершает вызов без значения
3224         Иначе
3227           Если (!EnumHasAnyFlags(InDocGenFlags, EPyOnlineDocsFilterFlags::IncludeEngine))
3229             Завершает вызов без значения
3236 Объявляет — int32 InheritanceDepth = 0;
3237 Цикл — for (PyTypeObject* PyType = WrappedDataPair.Value; PyType; PyType = PyType->tp_base)
3239   Операция — ++InheritanceDepth
3242 Вызывает SortableWrappedDataArray.Add({ WrappedDataPair.Key.ToString(), MoveTemp(GeneratedWrappedType), WrappedDataPair.Value, InheritanceDepth })
```

<a id="sym-317134"></a>

## FPyWrapperTypeRegistry::GenerateStubCodeForWrappedTypes::__anon4abbb9bd2f02::__anon4abbb9bd3102

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 3246 · function

```
FPyWrapperTypeRegistry::GenerateStubCodeForWrappedTypes::__anon4abbb9bd2f02::__anon4abbb9bd3102(const FSortableGeneratedWrappedType& One, const FSortableGeneratedWrappedType& Two)
```

Лямбда AST · строки 3246–3259

```
3245 Захват лямбды — []
3248 Если (One.InheritanceDepth < Two.InheritanceDepth)
3250   Возвращает true
3252 Если (One.InheritanceDepth > Two.InheritanceDepth)
3254   Возвращает false
3258 Возвращает One.TypePathStr < Two.TypePathStr
```

<a id="sym-317135"></a>

## FPyWrapperTypeRegistry::Shutdown

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 3318 · function

```
void FPyWrapperTypeRegistry::Shutdown()
```

AST · строки 3318–3335

```
3320 Вызывает PythonWrappedTypeNameToUnrealTypeName.Empty()
3321 Вызывает PythonWrappedClasses.Empty()
3322 Вызывает PythonWrappedStructs.Empty()
3323 Вызывает PythonWrappedEnums.Empty()
3324 Вызывает PythonWrappedDelegates.Empty()
3325 Вызывает GeneratedWrappedTypes.Empty()
3326 Вызывает GeneratedWrappedTypesForModule.Empty()
3327 Вызывает UnresolvedMakeFuncs.Empty()
3328 Вызывает UnresolvedBreakFuncs.Empty()
3329 Вызывает OrphanedWrappedTypes.Empty()
3330 Вызывает NativePythonModules.Empty()
3331 Вызывает OnModuleDirtiedDelegate.Clear()
3332 Вызывает InlineStructFactories.Empty()
3334 Вызывает bCanRegisterInlineStructFactories.store(true)
```

<a id="sym-317136"></a>

## FPyWrapperTypeRegistry::GenerateStubCodeForWrappedType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 3337 · function

```
void FPyWrapperTypeRegistry::GenerateStubCodeForWrappedType(PyTypeObject * PyType,const PyGenUtil::FGeneratedWrappedType * GeneratedTypeData,FPyFileWriter & OutPythonScript,FPyOnlineDocsSection * OutOnlineDocsSection)
```

AST с фрагментами · строки 3337–4149

```
3339 Объявляет — const FString PyTypeName = UTF8_TO_TCHAR(PyType->tp_name);
3361 Объявляет — const PyGenUtil::EPythonizeFlags PythonizeMethodParamFlags = PyGenUtil::IsTypeHintingEnabled() ? (PyGenUtil::GetTypeHintingMode() == ETypeHintingMode::AutoCompletion ? PyGenUtil::EPythonizeFlags::DefaultConstructDateTime | PyGenUtil::EPythonizeFlags::WithTypeHinting // For IDE auto-completion. : PyGenUtil::EPythonizeFlags::DefaultConstructDateTime | PyGenUtil::EPythonizeFlags::WithTypeHinting | PyGenUtil::EPythonizeFlags::WithTypeCoercion | PyGenUtil::EPythonizeFlags::WithOptionalType) // For type checker. : PyGenUtil::EPythonizeFlags::DefaultConstructDateTime;
3367 Объявляет — const PyGenUtil::EPythonizeFlags PythonizeMethodReturnTypeFlags = PyGenUtil::IsTypeHintingEnabled() ? (PyGenUtil::GetTypeHintingMode() == ETypeHintingMode::AutoCompletion ? PyGenUtil::EPythonizeFlags::WithTypeHinting // For IDE auto-completion. : PyGenUtil::EPythonizeFlags::WithTypeHinting | PyGenUtil::EPythonizeFlags::WithOptionalType) // For type checker. : PyGenUtil::EPythonizeFlags::DefaultConstructStructs | PyGenUtil::EPythonizeFlags::DefaultConstructDateTime | PyGenUtil::EPythonizeFlags::UseStrictTyping;
3373 Если (PyGenUtil::IsTypeHintingEnabled() && PyTypeName == TEXT("Array"))
3376   Вызывает OutPythonScript.WriteLine(FString::Printf(TEXT("class %s(%s, MutableSequence[_ElemType]):"), *PyTypeName, UTF8_TO_TCHAR(PyType->tp_base->tp_name)))
3378 Иначе
3378   Если (PyGenUtil::IsTypeHintingEnabled() && PyTypeName == TEXT("FixedArray"))
3381     Вызывает OutPythonScript.WriteLine(FString::Printf(TEXT("class %s(%s, Sequence[_ElemType]):"), *PyTypeName, UTF8_TO_TCHAR(PyType->tp_base->tp_name)))
3383   Иначе
3383     Если (PyGenUtil::IsTypeHintingEnabled() && PyTypeName == TEXT("Set"))
3386       Вызывает OutPythonScript.WriteLine(FString::Printf(TEXT("class %s(%s, MutableSet[_ElemType]):"), *PyTypeName, UTF8_TO_TCHAR(PyType->tp_base->tp_name)))
3388     Иначе
3388       Если (PyGenUtil::IsTypeHintingEnabled() && PyTypeName == TEXT("Map"))
3391         Вызывает OutPythonScript.WriteLine(FString::Printf(TEXT("class %s(%s, MutableMapping[_KeyType, _ValueType]):"), *PyTypeName, UTF8_TO_TCHAR(PyType->tp_base->tp_name)))
3393       Иначе
3395         Вызывает OutPythonScript.WriteLine(FString::Printf(TEXT("class %s(%s):"), *PyTypeName, UTF8_TO_TCHAR(PyType->tp_base->tp_name)))
3398 Вызывает OutPythonScript.IncreaseIndent()
3399 Вызывает OutPythonScript.WriteDocString(UTF8_TO_TCHAR(PyType->tp_doc))
3401 Если (OutOnlineDocsSection)
3403   Вызывает OutOnlineDocsSection->AccumulateClass(*PyTypeName)
3406 Объявляет — auto GetFunctionReturnValue = [](const void* InBaseParamsAddr, const TArray<PyGenUtil::FGeneratedWrappedMethodParameter>& InOutputParams) -> FString { if (InOutputParams.Num() == 0) { return TEXT("None"); } // We use strict typing for return values to aid auto-complete (we also only care about the type and not the value, so structs can be default constructed) static const PyGenUtil::EPythonizeFlags PythonizeValueFlags = PyGenUtil::EPythonizeFlags::UseStrictTyping | PyGenUtil::EPythonizeFlags::DefaultConstructStructs; // If we have multiple return values and the main return value is a bool, skip it (to mimic PyGenUtils::PackReturnValues) int32 ReturnPropIndex = 0; if (InOutputParams.Num() > 1 && InOutputParams[0].ParamProp->HasAnyPropertyFlags(CPF_ReturnParm) && InOutputParams[0].ParamProp->IsA<FBoolProperty>()) { ReturnPropIndex = 1; // Start packing at the 1st out value } // Do we need to return a packed tuple, or just a single value? const int32 NumPropertiesToPack = InOutputParams.Num() - ReturnPropIndex; if (NumPropertiesToPack == 1) { const PyGenUtil::FGeneratedWrappedMethodParameter& ReturnParam = InOutputParams[ReturnPropIndex]; return PyGenUtil::PythonizeValue(ReturnParam.ParamProp, ReturnParam.ParamProp->ContainerPtrToValuePtr<void>(InBaseParamsAddr), PythonizeValueFlags); } else // Returns a tuple { FString FunctionReturnStr = TEXT("("); for (int32 PackedPropIndex = 0; ReturnPropIndex < InOutputParams.Num(); ++ReturnPropIndex, ++PackedPropIndex) { if (PackedPropIndex > 0) { FunctionReturnStr += TEXT(", "); } const PyGenUtil::FGeneratedWrappedMethodParameter& ReturnParam = InOutputParams[ReturnPropIndex]; FunctionReturnStr += PyGenUtil::PythonizeValue(ReturnParam.ParamProp, ReturnParam.ParamProp->ContainerPtrToValuePtr<void>(InBaseParamsAddr), PythonizeValueFlags); } FunctionReturnStr += TEXT(")"); return FunctionReturnStr; } };
3447 Объявляет — auto ExportConstant = [&OutPythonScript, &PyTypeName](const TCHAR* InConstantName, const FString& InConstantType, const FString& InConstantValue, const TCHAR* InConstantDocString) { FString ConstantValue(InConstantValue); // Ensure that constant type is not same type as host type if (ConstantValue.StartsWith(PyTypeName, ESearchCase::CaseSensitive) && (ConstantValue[PyTypeName.Len()] == TEXT('('))) { ConstantValue = PyGenUtil::IsTypeHintingEnabled() ? TEXT("") : TEXT("None"); } if (*InConstantDocString == 0) { // No docstring ConstantValue.IsEmpty() ? OutPythonScript.WriteLine(FString::Printf(TEXT("%s%s"), InConstantName, InConstantType.IsEmpty() ? TEXT("") : *FString::Printf(TEXT(": %s"), *InConstantType))) : OutPythonScript.WriteLine(FString::Printf(TEXT("%s%s = %s"), InConstantName, InConstantType.IsEmpty() ? TEXT("") : *FString::Printf(TEXT(": %s"), *InConstantType), *ConstantValue)); } else { if (FCString::Strchr(InConstantDocString, TEXT('\n'))) { // Multi-line docstring ConstantValue.IsEmpty() ? OutPythonScript.WriteLine(FString::Printf(TEXT("%s%s"), InConstantName, InConstantType.IsEmpty() ? TEXT("") : *FString::Printf(TEXT(": %s"), *InConstantType))) : OutPythonScript.WriteLine(FString::Printf(TEXT("%s%s = %s"), InConstantName, InConstantType.IsEmpty() ? TEXT("") : *FString::Printf(TEXT(": %s"), *InConstantType), *ConstantValue)); OutPythonScript.WriteDocString(InConstantDocString); OutPythonScript.WriteNewLine(); } else { // Single-line docstring ConstantValue.IsEmpty() ? OutPythonScript.WriteLine(FString::Printf(TEXT("%s%s #: %s"), InConstantName, InConstantType.IsEmpty() ? TEXT("") : *FString::Printf(TEXT(": %s"), *InConstantType), InConstantDocString)) : OutPythonScript.WriteLine(FString::Printf(TEXT("%s%s = %s #: %s"), InConstantName, InConstantType.IsEmpty() ? TEXT("") : *FString::Printf(TEXT(": %s"), *InConstantType), *ConstantValue, InConstantDocString)); } } };
3487 Объявляет — auto ExportGetSet = [&OutPythonScript](const TCHAR* InGetSetMethodName, const TCHAR* InGetSetDocString, const TCHAR* InGetterReturnValue, const TCHAR* InGetterReturnType, const TCHAR* InSetterParam, const bool InReadOnly) { // Getter OutPythonScript.WriteLine(TEXT("@property")); OutPythonScript.WriteLine(FString::Printf(TEXT("def %s(self)%s%s:"), InGetSetMethodName, *InGetterReturnType != 0 ? TEXT(" -> ") : TEXT(""), InGetterReturnType)); OutPythonScript.IncreaseIndent(); OutPythonScript.WriteDocString(InGetSetDocString); PyGenUtil::IsTypeHintingEnabled() ? OutPythonScript.WriteLine(TEXT("...")) // No need to add a return value to help auto-complete/type checker when the type is hinted in the signature. : OutPythonScript.WriteLine(FString::Printf(TEXT("return %s"), InGetterReturnValue)); OutPythonScript.DecreaseIndent(); if (!InReadOnly) { // Setter OutPythonScript.WriteLine(FString::Printf(TEXT("@%s.setter"), InGetSetMethodName)); PyGenUtil::IsTypeHintingEnabled() ? OutPythonScript.WriteLine(FString::Printf(TEXT("def %s(self, %s) -> None:"), InGetSetMethodName, *InSetterParam != 0 ? InSetterParam : TEXT("value"))) : OutPythonScript.WriteLine(FString::Printf(TEXT("def %s(self, value):"), InGetSetMethodName)); OutPythonScript.IncreaseIndent(); OutPythonScript.WriteLine(TEXT("...")); // pass OutPythonScript.DecreaseIndent(); } };
3512 Объявляет — auto ExportGeneratedMethod = [PythonizeMethodParamFlags, PythonizeMethodReturnTypeFlags, &OutPythonScript, &GetFunctionReturnValue](const PyGenUtil::FGeneratedWrappedMethod& InTypeMethod) { FString MethodArgsStr; FString FirstDefaultedParamName; for (const PyGenUtil::FGeneratedWrappedMethodParameter& MethodParam : InTypeMethod.MethodFunc.InputParams) { MethodArgsStr += TEXT(", "); if (MethodParam.ParamDefaultValue.IsSet()) { MethodArgsStr += PyGenUtil::PythonizeMethodParam(MethodParam, PythonizeMethodParamFlags, UE::Python::ShouldEllipseParamDefaultValue); if (FirstDefaultedParamName.IsEmpty()) { FirstDefaultedParamName = MethodParam.ParamProp->GetName(); } } else if (!FirstDefaultedParamName.IsEmpty()) { // Some UFUNCTION has their default values declared as 'meta' invisible to C++ compiler, but Python generated glue will use that. Sometime, the next parameter(s) are // not defaulted. This creates invalid Python declarations. In stub, this is legal to use "..." to indicate a default param value without specifying the exact value. // That's a workaround for faulty method declarations and the C++ code should be fixed.
				MethodArgsStr += PyGenUtil::PythonizeMethodParam(MethodParam, PythonizeMethodParamFlags | PyGenUtil::EPythonizeFlags::AddMissingDefaultValueEllipseWorkaround);

				// Left as 'Verbose' until we fix known cases. Once fixed, we should turn this into a 'Warning'.
				REPORT_PYTHON_GENERATION_ISSUE(Verbose, TEXT("The function '%s' is missing default values for param '%s'. All params after the first defaulted param '%s' (likely from meta data) should be defaulted. The Python stub defaulted missing default values."), 
					InTypeMethod.MethodFunc.Func != nullptr ? *InTypeMethod.MethodFunc.Func->GetPathName() : TEXT("Unknown"),
					MethodParam.ParamProp != nullptr ? *MethodParam.ParamProp->GetName() : TEXT("Unknown"),
					*FirstDefaultedParamName);
			}
			else
			{
				MethodArgsStr += PyGenUtil::PythonizeMethodParam(MethodParam, PythonizeMethodParamFlags, UE::Python::ShouldEllipseParamDefaultValue);
			}
		}

		// Either the type or the value, depending if type hinting is on/off.
		FString MethodReturnValueStr;
		FString MethodReturnType;
		if (InTypeMethod.MethodFunc.Func)
		{
			if (PyGenUtil::IsTypeHintingEnabled())
			{
				MethodReturnType = PyGenUtil::PythonizeMethodReturnType(InTypeMethod.MethodFunc.OutputParams, PythonizeMethodReturnTypeFlags);
			}
			else
			{
				PY_UFUNCTION_STACK(FuncParams, InTypeMethod.MethodFunc.Func);
				MethodReturnValueStr = GetFunctionReturnValue(FuncParams.GetMemory(), InTypeMethod.MethodFunc.OutputParams);
			}
		}
		else
		{
			MethodReturnType = TEXT("None");
			MethodReturnValueStr = TEXT("None");
		}

		const bool bIsClassMethod = !!(InTypeMethod.MethodFlags & METH_CLASS);
		if (bIsClassMethod)
		{
			OutPythonScript.WriteLine(TEXT("@classmethod"));
			OutPythonScript.WriteLine(FString::Printf(TEXT("def %s(cls%s)%s%s:"), UTF8_TO_TCHAR(InTypeMethod.MethodName.GetData()), *MethodArgsStr, !MethodReturnType.IsEmpty() ? TEXT(" -> ") : TEXT(""), *MethodReturnType));
		}
		else
		{
			OutPythonScript.WriteLine(FString::Printf(TEXT("def %s(self%s)%s%s:"), UTF8_TO_TCHAR(InTypeMethod.MethodName.GetData()), *MethodArgsStr, !MethodReturnType.IsEmpty() ? TEXT(" -> ") : TEXT(""), *MethodReturnType));
		}
		OutPythonScript.IncreaseIndent();
		OutPythonScript.WriteDocString(UTF8_TO_TCHAR(InTypeMethod.MethodDoc.GetData()));
		PyGenUtil::IsTypeHintingEnabled()
			? OutPythonScript.WriteLine(TEXT("...")) // Omit the return value, the return type is hinted in the method signature.
			: OutPythonScript.WriteLine(FString::Printf(TEXT("return %s"), *MethodReturnValueStr)); OutPythonScript.DecreaseIndent(); };
3585 Объявляет — auto ExportGeneratedConstant = [PythonizeMethodReturnTypeFlags, &ExportConstant, &GetFunctionReturnValue](const PyGenUtil::FGeneratedWrappedConstant& InTypeConstant) { // Resolve the constant value FString ConstantValueStr; FString ConstantType; if (InTypeConstant.ConstantFunc.Func && InTypeConstant.ConstantFunc.InputParams.Num() == 0) { UClass* Class = InTypeConstant.ConstantFunc.Func->GetOwnerClass(); UObject* Obj = Class->GetDefaultObject(); PY_UFUNCTION_STACK(FuncParams, InTypeConstant.ConstantFunc.Func); PyUtil::InvokeFunctionCall(Obj, InTypeConstant.ConstantFunc.Func, FuncParams.GetMemory(), TEXT("export generated constant")); PyErr_Clear(); // Clear any errors in case InvokeFunctionCall failed if (PyGenUtil::IsTypeHintingEnabled()) { // If type hinting is enabled, just export the constant name and type. ConstantType = PyGenUtil::PythonizeMethodReturnType(InTypeConstant.ConstantFunc.OutputParams, PythonizeMethodReturnTypeFlags); } else { ConstantValueStr = GetFunctionReturnValue(FuncParams.GetMemory(), InTypeConstant.ConstantFunc.OutputParams); } } else // Cannot resove type/value. { ConstantType = TEXT("object"); ConstantValueStr = TEXT("None"); } ExportConstant(UTF8_TO_TCHAR(InTypeConstant.ConstantName.GetData()), ConstantType, ConstantValueStr, UTF8_TO_TCHAR(InTypeConstant.ConstantDoc.GetData())); };
3617 Объявляет — auto ExportGeneratedGetSet = [PythonizeMethodParamFlags, PythonizeMethodReturnTypeFlags, &ExportGetSet](const PyGenUtil::FGeneratedWrappedGetSet& InGetSet) { const bool bIsReadOnly = InGetSet.Prop.Prop->HasAnyPropertyFlags(PropertyAccessUtil::RuntimeReadOnlyFlags); const FString SetterParamDecl = PyGenUtil::PythonizeMethodParam(TEXT("value"), InGetSet.Prop.Prop, PythonizeMethodParamFlags); if (PyGenUtil::IsTypeHintingEnabled()) { // No need to add a return value to help auto-complete/type checker when the type is hinted in the signature. const FString GetterReturnType = PyGenUtil::PythonizeMethodReturnType(InGetSet.Prop.Prop, PythonizeMethodReturnTypeFlags); ExportGetSet(UTF8_TO_TCHAR(InGetSet.GetSetName.GetData()), UTF8_TO_TCHAR(InGetSet.GetSetDoc.GetData()), /*ReturnValue*/TEXT(""), *GetterReturnType, *SetterParamDecl, bIsReadOnly); } else { // We use strict typing for return values to aid auto-complete (we also only care about the type and not the value, so structs can be default constructed) static const PyGenUtil::EPythonizeFlags PythonizeValueFlags = PyGenUtil::EPythonizeFlags::UseStrictTyping | PyGenUtil::EPythonizeFlags::DefaultConstructStructs; const FString GetterReturnValue = PyGenUtil::PythonizeDefaultValue(InGetSet.Prop.Prop, FString(), PythonizeValueFlags); ExportGetSet(UTF8_TO_TCHAR(InGetSet.GetSetName.GetData()), UTF8_TO_TCHAR(InGetSet.GetSetDoc.GetData()), *GetterReturnValue, /*ReturnType*/TEXT(""), *SetterParamDecl, bIsReadOnly); } };
3636 Объявляет — auto ExportGeneratedOperator = [&OutPythonScript, &PyTypeName](const PyGenUtil::FGeneratedWrappedOperatorStack& InOpStack, const PyGenUtil::FGeneratedWrappedOperatorSignature& InOpSignature) { auto AppendFunctionTooltip = [](const UFunction* InFunc, const TCHAR* InIdentation, FString& OutStr) { const FString FuncTooltip = PyGenUtil::GetFieldTooltip(InFunc); TArray<FString> FuncTooltipLines; FuncTooltip.ParseIntoArrayLines(FuncTooltipLines, /*bCullEmpty*/false); bool bMultipleLines = false; for (const FString& FuncTooltipLine : FuncTooltipLines) { if (bMultipleLines) { OutStr += LINE_TERMINATOR; OutStr += InIdentation; } bMultipleLines = true; OutStr += FuncTooltipLine; } }; FString OpDocString; if (InOpSignature.OtherType != PyGenUtil::FGeneratedWrappedOperatorSignature::EType::None) { OpDocString += TEXT("**Overloads:**") LINE_TERMINATOR; for (const PyGenUtil::FGeneratedWrappedOperatorFunction& OpFunc : InOpStack.Funcs) { if (OpFunc.OtherParam.ParamProp) { OpDocString += LINE_TERMINATOR TEXT("- ``"); // add as a list and code style OpDocString += PyGenUtil::GetPropertyTypePythonName(OpFunc.OtherParam.ParamProp); OpDocString += TEXT("`` "); AppendFunctionTooltip(OpFunc.Func, TEXT("  "), OpDocString); } } } else if (InOpStack.Funcs.Num() > 0) { AppendFunctionTooltip(InOpStack.Funcs[0].Func, TEXT(""), OpDocString); } // Python complains if __eq__() and __ne__() overriding the 'object' methods don't have the other parameter as 'object' type. FString OtherParamType = (FCString::Strcmp(InOpSignature.PyFuncName, TEXT("__eq__")) == 0 || FCString::Strcmp(InOpSignature.PyFuncName, TEXT("__ne__")) == 0) ? TEXT("object") : PyTypeName; PyGenUtil::IsTypeHintingEnabled() ? OutPythonScript.WriteLine(FString::Printf(TEXT("def %s(self%s) -> %s:"), InOpSignature.PyFuncName, (InOpSignature.OtherType == PyGenUtil::FGeneratedWrappedOperatorSignature::EType::None ? TEXT("") : *FString::Printf(TEXT(", other: %s"),*OtherParamType)), (InOpSignature.ReturnType == PyGenUtil::FGeneratedWrappedOperatorSignature::EType::Bool ? TEXT("bool") : TEXT("None")))) : OutPythonScript.WriteLine(FString::Printf(TEXT("def %s(self%s):"), InOpSignature.PyFuncName, (InOpSignature.OtherType == PyGenUtil::FGeneratedWrappedOperatorSignature::EType::None ? TEXT("") : TEXT(", other")))); OutPythonScript.IncreaseIndent(); OutPythonScript.WriteDocString(OpDocString); PyGenUtil::IsTypeHintingEnabled() ? OutPythonScript.WriteLine(TEXT("...")) // No need to add a return value to help auto-complete/type checker when the type is hinted in the signature. : OutPythonScript.WriteLine(InOpSignature.ReturnType == PyGenUtil::FGeneratedWrappedOperatorSignature::EType::Bool ? TEXT("return False") : TEXT("return None")); OutPythonScript.DecreaseIndent(); };
3696 Объявляет — auto ExportNoBodyMethod = [&OutPythonScript](const TCHAR* MethodDecl) { OutPythonScript.WriteLine(MethodDecl); OutPythonScript.IncreaseIndent(); OutPythonScript.WriteLine(TEXT("...")); // pass OutPythonScript.DecreaseIndent(); };
3704 Объявляет — bool bHasExportedClassData = false;
3708 Объявляет — bool bWriteDefaultInit = true;
3710 Если (GeneratedTypeData)
3712   Объявляет — const FGuid MetaGuid = GeneratedTypeData->MetaData->GetTypeId();
3714   Если (MetaGuid == FPyWrapperObjectMetaData::StaticTypeId())
3717     Записывает в bWriteDefaultInit значение false
3719   Иначе
3719     Если (MetaGuid == FPyWrapperStructMetaData::StaticTypeId())
3721       Объявляет — TSharedPtr<const FPyWrapperStructMetaData> StructMetaData = StaticCastSharedPtr<FPyWrapperStructMetaData>(GeneratedTypeData->MetaData);
3722       Вызывает check(StructMetaData.IsValid())
3725       Объявляет — FString InitParamsStr;
3726       Если (StructMetaData->MakeFunc.Func)
3728         Записывает в bWriteDefaultInit значение false
3730         Перебор — for (const PyGenUtil::FGeneratedWrappedMethodParameter& InitParam : StructMetaData->MakeFunc.InputParams)
3732           Обновляет InitParamsStr операцией += с TEXT(", ")
3733           Обновляет InitParamsStr операцией += с PyGenUtil::PythonizeMethodParam(InitParam, PythonizeMethodParamFlags, UE::Python::ShouldEllipseParamDefaultValue)
3736       Иначе
3736         Если (StructMetaData->InitParams.Num() <= 255)
3738           Записывает в bWriteDefaultInit значение false
3740           Объявляет — FStructOnScope StructData(StructMetaData->Struct);
3741           Перебор — for (const PyGenUtil::FGeneratedWrappedMethodParameter& InitParam : StructMetaData->InitParams)
3743             Обновляет InitParamsStr операцией += с TEXT(", ")
3744             Обновляет InitParamsStr операцией += с PyGenUtil::PythonizeMethodParam(InitParam, PythonizeMethodParamFlags, UE::Python::ShouldEllipseParamDefaultValue)
3748       Если (!bWriteDefaultInit)
3750         Записывает в bHasExportedClassData значение true
3751         Операция — PyGenUtil::IsTypeHintingEnabled() ? ExportNoBodyMethod(*FString::Printf(TEXT("def __init__(self%s) -> None:"), *InitParamsStr)) : ExportNoBodyMethod(*FString::Printf(TEXT("def __init__(self%s):"), *InitParamsStr))
3756     Иначе
3756       Если (MetaGuid == FPyWrapperEnumMetaData::StaticTypeId())
3759         Записывает в bWriteDefaultInit значение false
3763 Иначе
3763   Если (PyType == &PyWrapperObjectType)
3765     Записывает в bHasExportedClassData значение true
3766     Записывает в bWriteDefaultInit значение false
3768     Операция — PyGenUtil::IsTypeHintingEnabled() ? ExportNoBodyMethod(TEXT("def __init__(self, outer: Optional[Object] = None, name: Union[Name, str]=\"None\") -> None:")) : ExportNoBodyMethod(TEXT("def __init__(self, outer=None, name=\"None\"):"))
3772   Иначе
3772     Если (PyType == &PyWrapperEnumType)
3775       Записывает в bHasExportedClassData значение true
3776       Записывает в bWriteDefaultInit значение false
3777       Операция — PyGenUtil::IsTypeHintingEnabled() ? ExportNoBodyMethod(TEXT("def __init__(self) -> None:")) : ExportNoBodyMethod(TEXT("def __init__(self):"))
3781     Иначе
3781       Если (PyType == &PyWrapperEnumValueDescrType)
3783         Записывает в bHasExportedClassData значение true
3784         Записывает в bWriteDefaultInit значение false
3787         Операция — PyGenUtil::IsTypeHintingEnabled() ? OutPythonScript.WriteLine(TEXT("def __init__(self, enum: Any, name: str, value: int) -> None:")) : OutPythonScript.WriteLine(TEXT("def __init__(self, enum, name, value):"))
3790         Вызывает OutPythonScript.IncreaseIndent()
3791         Вызывает OutPythonScript.WriteLine(TEXT("self.enum = enum"))
3792         Вызывает OutPythonScript.WriteLine(TEXT("self.name = name"))
3793         Вызывает OutPythonScript.WriteLine(TEXT("self.value = value"))
3794         Вызывает OutPythonScript.DecreaseIndent()
3796         Вызывает OutPythonScript.WriteLine(TEXT("def __get__(self, obj, type=None):"))
3797         Вызывает OutPythonScript.IncreaseIndent()
3798         Вызывает OutPythonScript.WriteLine(TEXT("return self"))
3799         Вызывает OutPythonScript.DecreaseIndent()
3802         Вызывает OutPythonScript.WriteLine(TEXT("def __repr__(self):"))
3803         Вызывает OutPythonScript.IncreaseIndent()
3804         Вызывает OutPythonScript.WriteLine(TEXT("return \"{0}.{1}\".format(self.enum, self.name)"))
3805         Вызывает OutPythonScript.DecreaseIndent()
3808 Если (PyGenUtil::IsTypeHintingEnabled())
3810   Если (PyType == &PyWrapperArrayType || PyType == &PyWrapperFixedArrayType)
3812     Записывает в bWriteDefaultInit значение false
3813     Записывает в bHasExportedClassData значение true
3816     Операция — PyType == &PyWrapperFixedArrayType ? ExportNoBodyMethod(TEXT("def __init__(self, type: type, len: int) -> None:")) : ExportNoBodyMethod(TEXT("def __init__(self, type: type) -> None:"))
3820     Вызывает ExportNoBodyMethod(TEXT("def __setitem__(self, index: int, value: _ElemType) -> None:"))
3821     Вызывает ExportNoBodyMethod(TEXT("def __getitem__(self, index: int) -> _ElemType:"))
3822     Вызывает ExportNoBodyMethod(TEXT("def __len__(self) -> int:"))
3823     Если (PyType == &PyWrapperArrayType)
3825       Вызывает ExportNoBodyMethod(TEXT("def __delitem__(self, key: Union[int, slice, Any]) -> None:"))
3828   Иначе
3828     Если (PyType == &PyWrapperSetType)
3831       Вызывает ExportNoBodyMethod(TEXT("def __init__(self, type: type) -> None:"))
3832       Записывает в bWriteDefaultInit значение false
3833       Записывает в bHasExportedClassData значение true
3835       Вызывает ExportNoBodyMethod(TEXT("def __len__(self) -> int:"))
3836       Вызывает ExportNoBodyMethod(TEXT("def __contains__(self, x: object) -> bool:"))
3837       Вызывает ExportNoBodyMethod(TEXT("def __iter__(self) -> Iterator[Any]:"))
3839     Иначе
3839       Если (PyType == &PyWrapperMapType)
3842         Вызывает ExportNoBodyMethod(TEXT("def __init__(self, key: type, value: type) -> None:"))
3843         Записывает в bWriteDefaultInit значение false
3845         Вызывает ExportNoBodyMethod(TEXT("def __setitem__(self, key: _KeyType, value: _ValueType) -> None:"))
3846         Вызывает ExportNoBodyMethod(TEXT("def __getitem__(self, key: _KeyType) -> _ValueType:"))
3847         Вызывает ExportNoBodyMethod(TEXT("def __len__(self) -> int:"))
3848         Вызывает ExportNoBodyMethod(TEXT("def __iter__(self) -> Iterator[Any]:"))
3849         Вызывает ExportNoBodyMethod(TEXT("def __delitem__(self, key: Union[int, slice, Any]) -> None:"))
3851       Иначе
3851         Если (PyType == &PyWrapperNameType)
3853           Вызывает ExportNoBodyMethod(TEXT("def __init__(self, value: Union[Name, str] = \"None\") -> None:"))
3854           Записывает в bWriteDefaultInit значение false
3855           Записывает в bHasExportedClassData значение true
3857         Иначе
3857           Если (PyType == &PyWrapperTextType)
3859             Вызывает ExportNoBodyMethod(TEXT("def __init__(self, value: Union[Text, str] = \"\") -> None:"))
3860             Записывает в bWriteDefaultInit значение false
3861             Записывает в bHasExportedClassData значение true
3863           Иначе
3863             Если (PyType == &PyWrapperFieldPathType)
3865               Вызывает ExportNoBodyMethod(TEXT("def __init__(self, value: Union[FieldPath, str] = \"\") -> None:"))
3866               Записывает в bWriteDefaultInit значение false
3867               Записывает в bHasExportedClassData значение true
3869             Иначе
3869               Если (PyType == &PyScopedSlowTaskType)
3872                 Вызывает ExportNoBodyMethod(TEXT("def __init__(self, work: float, desc: Union[Text, str] = \"\", enabled: bool = True) -> None:"))
3873                 Записывает в bWriteDefaultInit значение false
3874                 Записывает в bHasExportedClassData значение true
3876               Иначе
3876                 Если (PyType == &PyScopedEditorTransactionType)
3879                   Вызывает ExportNoBodyMethod(TEXT("def __init__(self, desc: Union[Text, str]) -> None:"))
3880                   Записывает в bWriteDefaultInit значение false
3881                   Записывает в bHasExportedClassData значение true
3883                 Иначе
3883                   Если (PyType == &PyActorIteratorType || PyType == &PySelectedActorIteratorType)
3886                     Вызывает ExportNoBodyMethod(TEXT("def __init__(self, world: World, type: Union[Class, type] = ...) -> None:"))
3887                     Вызывает ExportNoBodyMethod(TEXT("def __iter__(self) -> Iterator[Any]:"))
3888                     Записывает в bWriteDefaultInit значение false
3889                     Записывает в bHasExportedClassData значение true
3891                   Иначе
3891                     Если (PyType == &PyObjectIteratorType)
3894                       Вызывает ExportNoBodyMethod(TEXT("def __init__(self, type: Union[Class, type] = ...) -> None:"))
3895                       Вызывает ExportNoBodyMethod(TEXT("def __iter__(self) -> Iterator[Any]:"))
3896                       Записывает в bWriteDefaultInit значение false
3897                       Записывает в bHasExportedClassData значение true
3899                     Иначе
3899                       Если (PyType == &PyTypeIteratorType || PyType == &PyClassIteratorType || PyType == &PyStructIteratorType)
3902                         Вызывает ExportNoBodyMethod(TEXT("def __init__(self, type: type) -> None:"))
3903                         Если (PyType == &PyClassIteratorType)
3905                           Вызывает ExportNoBodyMethod(TEXT("def __iter__(self) -> Iterator[Class]:"))
3907                         Иначе
3907                           Если (PyType == &PyStructIteratorType)
3909                             Вызывает ExportNoBodyMethod(TEXT("def __iter__(self) -> Iterator[ScriptStruct]:"))
3911                           Иначе
3913                             Вызывает ExportNoBodyMethod(TEXT("def __iter__(self) -> Iterator[type]:"))
3915                         Записывает в bWriteDefaultInit значение false
3916                         Записывает в bHasExportedClassData значение true
3918                       Иначе
3918                         Если (PyType == &PyFPropertyDefType)
3921                           Вызывает ExportNoBodyMethod(TEXT("def __init__(self, type: type, meta: Optional[Dict[str, str]], getter: Optional[str], setter: Optional[str]) -> None:"))
3922                           Записывает в bWriteDefaultInit значение false
3923                           Записывает в bHasExportedClassData значение true
3925                         Иначе
3925                           Если (PyType == &PyUFunctionDefType)
3928                             Вызывает ExportNoBodyMethod(TEXT("def __init__(self, func: Any, meta: Optional[Dict[str, str]], ret: Optional[Any], params: Optional[Sequence[Any]], override: Optional[bool], static: Optional[bool], pure: Optional[bool], getter: Optional[bool], setter: Optional[bool]) -> None:"))
3929                             Записывает в bWriteDefaultInit значение false
3930                             Записывает в bHasExportedClassData значение true
3932                           Иначе
3932                             Если (PyType == &PyUValueDefType)
3935                               Вызывает ExportNoBodyMethod(TEXT("def __init__(self, val: object, meta: Optional[Dict[str, str]]) -> None:"))
3936                               Записывает в bWriteDefaultInit значение false
3937                               Записывает в bHasExportedClassData значение true
3941 Если (bWriteDefaultInit)
3943   Записывает в bHasExportedClassData значение true
3945   Операция — PyGenUtil::IsTypeHintingEnabled() ? OutPythonScript.WriteLine(TEXT("def __init__(self, *args: Any, **kwargs: Any) -> None:")) : OutPythonScript.WriteLine(TEXT("def __init__(self, *args, **kwargs):"))
3948   Вызывает OutPythonScript.IncreaseIndent()
3949   Вызывает OutPythonScript.WriteLine(TEXT("..."))
3950   Вызывает OutPythonScript.DecreaseIndent()
3954 Объявляет — TSet<const PyGetSetDef*> ExportedGetSets;
3956 Если (GeneratedTypeData)
3958   Объявляет — const FGuid MetaGuid = GeneratedTypeData->MetaData->GetTypeId();
3960   Если (MetaGuid == FPyWrapperObjectMetaData::StaticTypeId())
3963     Объявляет — const PyGenUtil::FGeneratedWrappedClassType* ClassType = static_cast<const PyGenUtil::FGeneratedWrappedClassType*>(GeneratedTypeData);
3965     Вызывает check(ClassType->GetSets.TypeGetSets.Num() == (ClassType->GetSets.PyGetSets.Num() - 1))
3966     Цикл — for (int32 GetSetIndex = 0; GetSetIndex < ClassType->GetSets.TypeGetSets.Num(); ++GetSetIndex)
3968       Записывает в bHasExportedClassData значение true
3969       Вызывает ExportGeneratedGetSet(ClassType->GetSets.TypeGetSets[GetSetIndex])
3970       Вызывает ExportedGetSets.Add(&ClassType->GetSets.PyGetSets[GetSetIndex])
3973   Иначе
3973     Если (MetaGuid == FPyWrapperStructMetaData::StaticTypeId())
3976       Объявляет — const PyGenUtil::FGeneratedWrappedStructType* StructType = static_cast<const PyGenUtil::FGeneratedWrappedStructType*>(GeneratedTypeData);
3978       Вызывает check(StructType->GetSets.TypeGetSets.Num() == (StructType->GetSets.PyGetSets.Num() - 1))
3979       Цикл — for (int32 GetSetIndex = 0; GetSetIndex < StructType->GetSets.TypeGetSets.Num(); ++GetSetIndex)
3981         Записывает в bHasExportedClassData значение true
3982         Вызывает ExportGeneratedGetSet(StructType->GetSets.TypeGetSets[GetSetIndex])
3983         Вызывает ExportedGetSets.Add(&StructType->GetSets.PyGetSets[GetSetIndex])
3988 Цикл — for (PyGetSetDef* GetSetDef = PyType->tp_getset; GetSetDef && GetSetDef->name; ++GetSetDef)
3990   Если (ExportedGetSets.Contains(GetSetDef))
3992     Переходит к следующей итерации — continue;
3994   Вызывает ExportedGetSets.Add(GetSetDef)
3996   Записывает в bHasExportedClassData значение true
3998   Вызывает ExportGetSet(UTF8_TO_TCHAR(GetSetDef->name), UTF8_TO_TCHAR(GetSetDef->doc), /*ReturnValue*/TEXT("None"), /*GetterReturnTypeDecl*/TEXT(""), /*ParamNameAndTypeDecl*/TEXT(""), /*IsReadOnly*/false)
4001 Цикл — for (PyMethodDef* MethodDef = PyType->tp_methods; MethodDef && MethodDef->ml_name; ++MethodDef)
4003   Записывает в bHasExportedClassData значение true
4005   Объявляет — const bool bIsClassMethod = !!(MethodDef->ml_flags & METH_CLASS);
4006   Объявляет — const bool bHasKeywords = !!(MethodDef->ml_flags & METH_KEYWORDS);
4007   Если (bIsClassMethod)
4009     Вызывает OutPythonScript.WriteLine(TEXT("@classmethod"))
4010     Вызывает OutPythonScript.WriteLine(UE::Python::GenerateMethodDecl(MethodDef, PyTypeName, /*bIsClassMethod*/true))
4012   Иначе
4014     Вызывает OutPythonScript.WriteLine(UE::Python::GenerateMethodDecl(MethodDef, PyTypeName, /*bIsClassMethod*/false, /*bIsMemberMethod*/true))
4016   Вызывает OutPythonScript.IncreaseIndent()
4017   Вызывает OutPythonScript.WriteDocString(UTF8_TO_TCHAR(MethodDef->ml_doc))
4018   Вызывает OutPythonScript.WriteLine(TEXT("..."))
4019   Вызывает OutPythonScript.DecreaseIndent()
4022 Если (GeneratedTypeData)
4024   Объявляет — const FGuid MetaGuid = GeneratedTypeData->MetaData->GetTypeId();
4026   Если (MetaGuid == FPyWrapperObjectMetaData::StaticTypeId())
4029     Объявляет — const PyGenUtil::FGeneratedWrappedClassType* ClassType = static_cast<const PyGenUtil::FGeneratedWrappedClassType*>(GeneratedTypeData);
4031     Перебор — for (const PyGenUtil::FGeneratedWrappedMethod& TypeMethod : ClassType->Methods.TypeMethods)
4033       Записывает в bHasExportedClassData значение true
4034       Вызывает ExportGeneratedMethod(TypeMethod)
4037     Перебор — for (const TSharedRef<PyGenUtil::FGeneratedWrappedDynamicMethodWithClosure>& DynamicMethod : ClassType->DynamicMethods)
4039       Записывает в bHasExportedClassData значение true
4040       Вызывает ExportGeneratedMethod(*DynamicMethod)
4043     Перебор — for (const PyGenUtil::FGeneratedWrappedConstant& TypeConstant : ClassType->Constants.TypeConstants)
4045       Записывает в bHasExportedClassData значение true
4046       Вызывает ExportGeneratedConstant(TypeConstant)
4049     Перебор — for (const TSharedRef<PyGenUtil::FGeneratedWrappedDynamicConstantWithClosure>& DynamicConstant : ClassType->DynamicConstants)
4051       Записывает в bHasExportedClassData значение true
4052       Вызывает ExportGeneratedConstant(*DynamicConstant)
4055   Иначе
4055     Если (MetaGuid == FPyWrapperStructMetaData::StaticTypeId())
4058       Объявляет — const PyGenUtil::FGeneratedWrappedStructType* StructType = static_cast<const PyGenUtil::FGeneratedWrappedStructType*>(GeneratedTypeData);
4060       Объявляет — TSharedPtr<const FPyWrapperStructMetaData> StructMetaData = StaticCastSharedPtr<FPyWrapperStructMetaData>(GeneratedTypeData->MetaData);
4061       Вызывает check(StructMetaData.IsValid())
4063       Перебор — for (const TSharedRef<PyGenUtil::FGeneratedWrappedDynamicMethodWithClosure>& DynamicMethod : StructType->DynamicMethods)
4065         Записывает в bHasExportedClassData значение true
4066         Вызывает ExportGeneratedMethod(*DynamicMethod)
4070       Объявляет — bool bTrueDivExported = false;
4071       Цикл — for (int32 OpTypeIndex = 0; OpTypeIndex < (int32)PyGenUtil::EGeneratedWrappedOperatorType::Num; ++OpTypeIndex)
4073         Объявляет — const PyGenUtil::FGeneratedWrappedOperatorStack& OpStack = StructMetaData->OpStacks[OpTypeIndex];
4074         Если (OpStack.Funcs.Num() > 0)
4076           Объявляет — const PyGenUtil::FGeneratedWrappedOperatorSignature& OpSignature = PyGenUtil::FGeneratedWrappedOperatorSignature::OpTypeToSignature((PyGenUtil::EGeneratedWrappedOperatorType)OpTypeIndex);
4078           Если (FCString::Strcmp(OpSignature.PyFuncName, TEXT("__truediv__")) != 0)
4080             Вызывает ExportGeneratedOperator(OpStack, OpSignature)
4082           Иначе
4082             Если (!bTrueDivExported)
4084               Вызывает ExportGeneratedOperator(OpStack, OpSignature)
4085               Записывает в bTrueDivExported значение true
4090       Перебор — for (const TSharedRef<PyGenUtil::FGeneratedWrappedDynamicConstantWithClosure>& DynamicConstant : StructType->DynamicConstants)
4092         Записывает в bHasExportedClassData значение true
4093         Вызывает ExportGeneratedConstant(*DynamicConstant)
4096     Иначе
4096       Если (MetaGuid == FPyWrapperEnumMetaData::StaticTypeId())
4099         Объявляет — const PyGenUtil::FGeneratedWrappedEnumType* EnumType = static_cast<const PyGenUtil::FGeneratedWrappedEnumType*>(GeneratedTypeData);
4101         Если (EnumType->EnumEntries.Num() > 0)
4104           Вызывает OutPythonScript.WriteNewLine()
4106           Перебор — for (const PyGenUtil::FGeneratedWrappedEnumEntry& EnumMember : EnumType->EnumEntries)
4108             Объявляет — const FString EntryName = UTF8_TO_TCHAR(EnumMember.EntryName.GetData());
4109             Объявляет — const FString EntryValue = LexToString(EnumMember.EntryValue);
4111             Объявляет — FString EntryDoc = UTF8_TO_TCHAR(EnumMember.EntryDoc.GetData());
4112             Если (EntryDoc.IsEmpty())
4114               Записывает в EntryDoc значение EntryValue
4116             Иначе
4118               Вызывает EntryDoc.InsertAt(0, *FString::Printf(TEXT("%s: "), *EntryValue))
4122             Операция — PyGenUtil::IsTypeHintingEnabled() ? ExportConstant(*EntryName, PyTypeName, TEXT("..."), *EntryDoc) : ExportConstant(*EntryName, /*TypeHint*/FString(), FString::Printf(TEXT("_EnumEntry(\"%s\", \"%s\", %s)"), *PyTypeName, *EntryName, *EntryValue), *EntryDoc)
4126             Перебор — for (const PyGenUtil::FUTF8Buffer& EntryDeprecatedAlias : EnumMember.EntryDeprecatedAliases)
4128               Объявляет — const FString DeprecatedEntryName = UTF8_TO_TCHAR(EntryDeprecatedAlias.GetData());
4129               Объявляет — const FString DeprecatedEntryDoc = FString::Printf(TEXT("%s (deprecated: Use %s)"), *EntryDoc, *EntryName);
4131               Операция — PyGenUtil::IsTypeHintingEnabled() ? ExportConstant(*DeprecatedEntryName, PyTypeName, EntryName, *DeprecatedEntryDoc) : ExportConstant(*DeprecatedEntryName, /*TypeHint*/FString(), EntryName, *DeprecatedEntryDoc)
4136             Записывает в bHasExportedClassData значение true
4142 Если (!bHasExportedClassData)
4144   Вызывает OutPythonScript.WriteLine(TEXT("..."))
4147 Вызывает OutPythonScript.DecreaseIndent()
4148 Вызывает OutPythonScript.WriteNewLine()
```

<a id="sym-317137"></a>

## FPyWrapperTypeRegistry::GenerateStubCodeForWrappedType::__anon4abbb9bd3202

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 3407 · function

```
FString FPyWrapperTypeRegistry::GenerateStubCodeForWrappedType::__anon4abbb9bd3202(const void* InBaseParamsAddr, const TArray<PyGenUtil::FGeneratedWrappedMethodParameter>& InOutputParams)
```

Лямбда AST · строки 3407–3445

```
3406 Захват лямбды — []
3408 Если (InOutputParams.Num() == 0)
3410   Возвращает TEXT("None")
3414 Объявляет — static const PyGenUtil::EPythonizeFlags PythonizeValueFlags = PyGenUtil::EPythonizeFlags::UseStrictTyping | PyGenUtil::EPythonizeFlags::DefaultConstructStructs;
3417 Объявляет — int32 ReturnPropIndex = 0;
3418 Если (InOutputParams.Num() > 1 && InOutputParams[0].ParamProp->HasAnyPropertyFlags(CPF_ReturnParm) && InOutputParams[0].ParamProp->IsA<FBoolProperty>())
3420   Записывает в ReturnPropIndex значение 1
3424 Объявляет — const int32 NumPropertiesToPack = InOutputParams.Num() - ReturnPropIndex;
3425 Если (NumPropertiesToPack == 1)
3427   Объявляет — const PyGenUtil::FGeneratedWrappedMethodParameter& ReturnParam = InOutputParams[ReturnPropIndex];
3428   Возвращает PyGenUtil::PythonizeValue(ReturnParam.ParamProp, ReturnParam.ParamProp->ContainerPtrToValuePtr<void>(InBaseParamsAddr), PythonizeValueFlags)
3430 Иначе
3432   Объявляет — FString FunctionReturnStr = TEXT("(");
3433   Цикл — for (int32 PackedPropIndex = 0; ReturnPropIndex < InOutputParams.Num(); ++ReturnPropIndex, ++PackedPropIndex)
3435     Если (PackedPropIndex > 0)
3437       Обновляет FunctionReturnStr операцией += с TEXT(", ")
3439     Объявляет — const PyGenUtil::FGeneratedWrappedMethodParameter& ReturnParam = InOutputParams[ReturnPropIndex];
3440     Обновляет FunctionReturnStr операцией += с PyGenUtil::PythonizeValue(ReturnParam.ParamProp, ReturnParam.ParamProp->ContainerPtrToValuePtr<void>(InBaseParamsAddr), PythonizeValueFlags)
3442   Обновляет FunctionReturnStr операцией += с TEXT(")")
3443   Возвращает FunctionReturnStr
```

<a id="sym-317138"></a>

## FPyWrapperTypeRegistry::GenerateStubCodeForWrappedType::__anon4abbb9bd3302

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 3448 · function

```
FPyWrapperTypeRegistry::GenerateStubCodeForWrappedType::__anon4abbb9bd3302(const TCHAR* InConstantName, const FString& InConstantType, const FString& InConstantValue, const TCHAR* InConstantDocString)
```

Лямбда AST · строки 3448–3485

```
3447 Захват лямбды — [&OutPythonScript, &PyTypeName]
3449 Объявляет — FString ConstantValue(InConstantValue);
3452 Если (ConstantValue.StartsWith(PyTypeName, ESearchCase::CaseSensitive) && (ConstantValue[PyTypeName.Len()] == TEXT('(')))
3454   Записывает в ConstantValue значение PyGenUtil::IsTypeHintingEnabled() ? TEXT("") : TEXT("None")
3457 Если (*InConstantDocString == 0)
3460   Операция — ConstantValue.IsEmpty() ? OutPythonScript.WriteLine(FString::Printf(TEXT("%s%s"), InConstantName, InConstantType.IsEmpty() ? TEXT("") : *FString::Printf(TEXT(": %s"), *InConstantType))) : OutPythonScript.WriteLine(FString::Printf(TEXT("%s%s = %s"), InConstantName, InConstantType.IsEmpty() ? TEXT("") : *FString::Printf(TEXT(": %s"), *InConstantType), *ConstantValue))
3465 Иначе
3467   Если (FCString::Strchr(InConstantDocString, TEXT('\n')))
3470     Операция — ConstantValue.IsEmpty() ? OutPythonScript.WriteLine(FString::Printf(TEXT("%s%s"), InConstantName, InConstantType.IsEmpty() ? TEXT("") : *FString::Printf(TEXT(": %s"), *InConstantType))) : OutPythonScript.WriteLine(FString::Printf(TEXT("%s%s = %s"), InConstantName, InConstantType.IsEmpty() ? TEXT("") : *FString::Printf(TEXT(": %s"), *InConstantType), *ConstantValue))
3474     Вызывает OutPythonScript.WriteDocString(InConstantDocString)
3475     Вызывает OutPythonScript.WriteNewLine()
3477   Иначе
3480     Операция — ConstantValue.IsEmpty() ? OutPythonScript.WriteLine(FString::Printf(TEXT("%s%s #: %s"), InConstantName, InConstantType.IsEmpty() ? TEXT("") : *FString::Printf(TEXT(": %s"), *InConstantType), InConstantDocString)) : OutPythonScript.WriteLine(FString::Printf(TEXT("%s%s = %s #: %s"), InConstantName, InConstantType.IsEmpty() ? TEXT("") : *FString::Printf(TEXT(": %s"), *InConstantType), *ConstantValue, InConstantDocString))
```

<a id="sym-317139"></a>

## FPyWrapperTypeRegistry::GenerateStubCodeForWrappedType::__anon4abbb9bd3402

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 3488 · function

```
FPyWrapperTypeRegistry::GenerateStubCodeForWrappedType::__anon4abbb9bd3402(const TCHAR* InGetSetMethodName, const TCHAR* InGetSetDocString, const TCHAR* InGetterReturnValue, const TCHAR* InGetterReturnType, const TCHAR* InSetterParam, const bool InReadOnly)
```

Лямбда AST · строки 3488–3510

```
3487 Захват лямбды — [&OutPythonScript]
3490 Вызывает OutPythonScript.WriteLine(TEXT("@property"))
3491 Вызывает OutPythonScript.WriteLine(FString::Printf(TEXT("def %s(self)%s%s:"), InGetSetMethodName, *InGetterReturnType != 0 ? TEXT(" -> ") : TEXT(""), InGetterReturnType))
3492 Вызывает OutPythonScript.IncreaseIndent()
3493 Вызывает OutPythonScript.WriteDocString(InGetSetDocString)
3494 Операция — PyGenUtil::IsTypeHintingEnabled() ? OutPythonScript.WriteLine(TEXT("...")) // No need to add a return value to help auto-complete/type checker when the type is hinted in the signature. : OutPythonScript.WriteLine(FString::Printf(TEXT("return %s"), InGetterReturnValue))
3497 Вызывает OutPythonScript.DecreaseIndent()
3499 Если (!InReadOnly)
3502   Вызывает OutPythonScript.WriteLine(FString::Printf(TEXT("@%s.setter"), InGetSetMethodName))
3503   Операция — PyGenUtil::IsTypeHintingEnabled() ? OutPythonScript.WriteLine(FString::Printf(TEXT("def %s(self, %s) -> None:"), InGetSetMethodName, *InSetterParam != 0 ? InSetterParam : TEXT("value"))) : OutPythonScript.WriteLine(FString::Printf(TEXT("def %s(self, value):"), InGetSetMethodName))
3506   Вызывает OutPythonScript.IncreaseIndent()
3507   Вызывает OutPythonScript.WriteLine(TEXT("..."))
3508   Вызывает OutPythonScript.DecreaseIndent()
```

<a id="sym-317140"></a>

## FPyWrapperTypeRegistry::GenerateStubCodeForWrappedType::__anon4abbb9bd3502

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 3513 · function

```
FPyWrapperTypeRegistry::GenerateStubCodeForWrappedType::__anon4abbb9bd3502(const PyGenUtil::FGeneratedWrappedMethod& InTypeMethod)
```

Лямбда AST · строки 3513–3583

```
3512 Захват лямбды — [PythonizeMethodParamFlags, PythonizeMethodReturnTypeFlags, &OutPythonScript, &GetFunctionReturnValue]
3514 Объявляет — FString MethodArgsStr;
3515 Объявляет — FString FirstDefaultedParamName;
3516 Перебор — for (const PyGenUtil::FGeneratedWrappedMethodParameter& MethodParam : InTypeMethod.MethodFunc.InputParams)
3518   Обновляет MethodArgsStr операцией += с TEXT(", ")
3519   Если (MethodParam.ParamDefaultValue.IsSet())
3521     Обновляет MethodArgsStr операцией += с PyGenUtil::PythonizeMethodParam(MethodParam, PythonizeMethodParamFlags, UE::Python::ShouldEllipseParamDefaultValue)
3522     Если (FirstDefaultedParamName.IsEmpty())
3524       Записывает в FirstDefaultedParamName значение MethodParam.ParamProp->GetName()
3527   Иначе
3527     Если (!FirstDefaultedParamName.IsEmpty())
3532       Обновляет MethodArgsStr операцией += с PyGenUtil::PythonizeMethodParam(MethodParam, PythonizeMethodParamFlags | PyGenUtil::EPythonizeFlags::AddMissingDefaultValueEllipseWorkaround)
3535       Вызывает REPORT_PYTHON_GENERATION_ISSUE(Verbose, TEXT("The function '%s' is missing default values for param '%s'. All params after the first defaulted param '%s' (likely from meta data) should be defaulted. The Python stub defaulted missing default values."), InTypeMethod.MethodFunc.Func != nullptr ? *InTypeMethod.MethodFunc.Func->GetPathName() : TEXT("Unknown"), MethodParam.ParamProp != nullptr ? *MethodParam.ParamProp->GetName() : TEXT("Unknown"), *FirstDefaultedParamName)
3540     Иначе
3542       Обновляет MethodArgsStr операцией += с PyGenUtil::PythonizeMethodParam(MethodParam, PythonizeMethodParamFlags, UE::Python::ShouldEllipseParamDefaultValue)
3547 Объявляет — FString MethodReturnValueStr;
3548 Объявляет — FString MethodReturnType;
3549 Если (InTypeMethod.MethodFunc.Func)
3551   Если (PyGenUtil::IsTypeHintingEnabled())
3553     Записывает в MethodReturnType значение PyGenUtil::PythonizeMethodReturnType(InTypeMethod.MethodFunc.OutputParams, PythonizeMethodReturnTypeFlags)
3555   Иначе
3557     Вызывает PY_UFUNCTION_STACK(FuncParams, InTypeMethod.MethodFunc.Func)
3558     Записывает в MethodReturnValueStr значение GetFunctionReturnValue(FuncParams.GetMemory(), InTypeMethod.MethodFunc.OutputParams)
3561 Иначе
3563   Записывает в MethodReturnType значение TEXT("None")
3564   Записывает в MethodReturnValueStr значение TEXT("None")
3567 Объявляет — const bool bIsClassMethod = !!(InTypeMethod.MethodFlags & METH_CLASS);
3568 Если (bIsClassMethod)
3570   Вызывает OutPythonScript.WriteLine(TEXT("@classmethod"))
3571   Вызывает OutPythonScript.WriteLine(FString::Printf(TEXT("def %s(cls%s)%s%s:"), UTF8_TO_TCHAR(InTypeMethod.MethodName.GetData()), *MethodArgsStr, !MethodReturnType.IsEmpty() ? TEXT(" -> ") : TEXT(""), *MethodReturnType))
3573 Иначе
3575   Вызывает OutPythonScript.WriteLine(FString::Printf(TEXT("def %s(self%s)%s%s:"), UTF8_TO_TCHAR(InTypeMethod.MethodName.GetData()), *MethodArgsStr, !MethodReturnType.IsEmpty() ? TEXT(" -> ") : TEXT(""), *MethodReturnType))
3577 Вызывает OutPythonScript.IncreaseIndent()
3578 Вызывает OutPythonScript.WriteDocString(UTF8_TO_TCHAR(InTypeMethod.MethodDoc.GetData()))
3579 Операция — PyGenUtil::IsTypeHintingEnabled() ? OutPythonScript.WriteLine(TEXT("...")) // Omit the return value, the return type is hinted in the method signature. : OutPythonScript.WriteLine(FString::Printf(TEXT("return %s"), *MethodReturnValueStr))
3582 Вызывает OutPythonScript.DecreaseIndent()
```

<a id="sym-317141"></a>

## FPyWrapperTypeRegistry::GenerateStubCodeForWrappedType::__anon4abbb9bd3602

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 3586 · function

```
FPyWrapperTypeRegistry::GenerateStubCodeForWrappedType::__anon4abbb9bd3602(const PyGenUtil::FGeneratedWrappedConstant& InTypeConstant)
```

Лямбда AST · строки 3586–3615

```
3585 Захват лямбды — [PythonizeMethodReturnTypeFlags, &ExportConstant, &GetFunctionReturnValue]
3588 Объявляет — FString ConstantValueStr;
3589 Объявляет — FString ConstantType;
3590 Если (InTypeConstant.ConstantFunc.Func && InTypeConstant.ConstantFunc.InputParams.Num() == 0)
3592   Объявляет — UClass* Class = InTypeConstant.ConstantFunc.Func->GetOwnerClass();
3593   Объявляет — UObject* Obj = Class->GetDefaultObject();
3595   Вызывает PY_UFUNCTION_STACK(FuncParams, InTypeConstant.ConstantFunc.Func)
3596   Вызывает PyUtil::InvokeFunctionCall(Obj, InTypeConstant.ConstantFunc.Func, FuncParams.GetMemory(), TEXT("export generated constant"))
3597   Вызывает PyErr_Clear()
3599   Если (PyGenUtil::IsTypeHintingEnabled())
3602     Записывает в ConstantType значение PyGenUtil::PythonizeMethodReturnType(InTypeConstant.ConstantFunc.OutputParams, PythonizeMethodReturnTypeFlags)
3604   Иначе
3606     Записывает в ConstantValueStr значение GetFunctionReturnValue(FuncParams.GetMemory(), InTypeConstant.ConstantFunc.OutputParams)
3609 Иначе
3611   Записывает в ConstantType значение TEXT("object")
3612   Записывает в ConstantValueStr значение TEXT("None")
3614 Вызывает ExportConstant(UTF8_TO_TCHAR(InTypeConstant.ConstantName.GetData()), ConstantType, ConstantValueStr, UTF8_TO_TCHAR(InTypeConstant.ConstantDoc.GetData()))
```

<a id="sym-317142"></a>

## FPyWrapperTypeRegistry::GenerateStubCodeForWrappedType::__anon4abbb9bd3702

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 3618 · function

```
FPyWrapperTypeRegistry::GenerateStubCodeForWrappedType::__anon4abbb9bd3702(const PyGenUtil::FGeneratedWrappedGetSet& InGetSet)
```

Лямбда AST · строки 3618–3634

```
3617 Захват лямбды — [PythonizeMethodParamFlags, PythonizeMethodReturnTypeFlags, &ExportGetSet]
3619 Объявляет — const bool bIsReadOnly = InGetSet.Prop.Prop->HasAnyPropertyFlags(PropertyAccessUtil::RuntimeReadOnlyFlags);
3620 Объявляет — const FString SetterParamDecl = PyGenUtil::PythonizeMethodParam(TEXT("value"), InGetSet.Prop.Prop, PythonizeMethodParamFlags);
3621 Если (PyGenUtil::IsTypeHintingEnabled())
3624   Объявляет — const FString GetterReturnType = PyGenUtil::PythonizeMethodReturnType(InGetSet.Prop.Prop, PythonizeMethodReturnTypeFlags);
3625   Вызывает ExportGetSet(UTF8_TO_TCHAR(InGetSet.GetSetName.GetData()), UTF8_TO_TCHAR(InGetSet.GetSetDoc.GetData()), /*ReturnValue*/TEXT(""), *GetterReturnType, *SetterParamDecl, bIsReadOnly)
3627 Иначе
3630   Объявляет — static const PyGenUtil::EPythonizeFlags PythonizeValueFlags = PyGenUtil::EPythonizeFlags::UseStrictTyping | PyGenUtil::EPythonizeFlags::DefaultConstructStructs;
3631   Объявляет — const FString GetterReturnValue = PyGenUtil::PythonizeDefaultValue(InGetSet.Prop.Prop, FString(), PythonizeValueFlags);
3632   Вызывает ExportGetSet(UTF8_TO_TCHAR(InGetSet.GetSetName.GetData()), UTF8_TO_TCHAR(InGetSet.GetSetDoc.GetData()), *GetterReturnValue, /*ReturnType*/TEXT(""), *SetterParamDecl, bIsReadOnly)
```

<a id="sym-317143"></a>

## FPyWrapperTypeRegistry::GenerateStubCodeForWrappedType::__anon4abbb9bd3802

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 3637 · function

```
FPyWrapperTypeRegistry::GenerateStubCodeForWrappedType::__anon4abbb9bd3802(const PyGenUtil::FGeneratedWrappedOperatorStack& InOpStack, const PyGenUtil::FGeneratedWrappedOperatorSignature& InOpSignature)
```

Лямбда AST с фрагментами · строки 3637–3694

```
3636 Захват лямбды — [&OutPythonScript, &PyTypeName]
3638 Объявляет — auto AppendFunctionTooltip = [](const UFunction* InFunc, const TCHAR* InIdentation, FString& OutStr) { const FString FuncTooltip = PyGenUtil::GetFieldTooltip(InFunc); TArray<FString> FuncTooltipLines; FuncTooltip.ParseIntoArrayLines(FuncTooltipLines, /*bCullEmpty*/false); bool bMultipleLines = false; for (const FString& FuncTooltipLine : FuncTooltipLines) { if (bMultipleLines) { OutStr += LINE_TERMINATOR; OutStr += InIdentation; } bMultipleLines = true; OutStr += FuncTooltipLine; } };
3658 Объявляет — FString OpDocString;
3659 Если (InOpSignature.OtherType != PyGenUtil::FGeneratedWrappedOperatorSignature::EType::None)
3661   Обновляет OpDocString операцией += с TEXT("**Overloads:**")
3661   Операция — LINE_TERMINATOR
3662   Перебор — for (const PyGenUtil::FGeneratedWrappedOperatorFunction& OpFunc : InOpStack.Funcs)
3664     Если (OpFunc.OtherParam.ParamProp)
3666       Обновляет OpDocString операцией += с LINE_TERMINATOR TEXT("- ``")
3667       Обновляет OpDocString операцией += с PyGenUtil::GetPropertyTypePythonName(OpFunc.OtherParam.ParamProp)
3668       Обновляет OpDocString операцией += с TEXT("`` ")
3669       Вызывает AppendFunctionTooltip(OpFunc.Func, TEXT("  "), OpDocString)
3673 Иначе
3673   Если (InOpStack.Funcs.Num() > 0)
3675     Вызывает AppendFunctionTooltip(InOpStack.Funcs[0].Func, TEXT(""), OpDocString)
3679 Объявляет — FString OtherParamType = (FCString::Strcmp(InOpSignature.PyFuncName, TEXT("__eq__")) == 0 || FCString::Strcmp(InOpSignature.PyFuncName, TEXT("__ne__")) == 0) ? TEXT("object") : PyTypeName;
3681 Операция — PyGenUtil::IsTypeHintingEnabled() ? OutPythonScript.WriteLine(FString::Printf(TEXT("def %s(self%s) -> %s:"), InOpSignature.PyFuncName, (InOpSignature.OtherType == PyGenUtil::FGeneratedWrappedOperatorSignature::EType::None ? TEXT("") : *FString::Printf(TEXT(", other: %s"),*OtherParamType)), (InOpSignature.ReturnType == PyGenUtil::FGeneratedWrappedOperatorSignature::EType::Bool ? TEXT("bool") : TEXT("None")))) : OutPythonScript.WriteLine(FString::Printf(TEXT("def %s(self%s):"), InOpSignature.PyFuncName, (InOpSignature.OtherType == PyGenUtil::FGeneratedWrappedOperatorSignature::EType::None ? TEXT("") : TEXT(", other"))))
3687 Вызывает OutPythonScript.IncreaseIndent()
3688 Вызывает OutPythonScript.WriteDocString(OpDocString)
3690 Операция — PyGenUtil::IsTypeHintingEnabled() ? OutPythonScript.WriteLine(TEXT("...")) // No need to add a return value to help auto-complete/type checker when the type is hinted in the signature. : OutPythonScript.WriteLine(InOpSignature.ReturnType == PyGenUtil::FGeneratedWrappedOperatorSignature::EType::Bool ? TEXT("return False") : TEXT("return None"))
3693 Вызывает OutPythonScript.DecreaseIndent()
```

<a id="sym-317144"></a>

## FPyWrapperTypeRegistry::GenerateStubCodeForWrappedType::__anon4abbb9bd3802::__anon4abbb9bd3902

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 3639 · function

```
FPyWrapperTypeRegistry::GenerateStubCodeForWrappedType::__anon4abbb9bd3802::__anon4abbb9bd3902(const UFunction* InFunc, const TCHAR* InIdentation, FString& OutStr)
```

Лямбда AST · строки 3639–3656

```
3638 Захват лямбды — []
3640 Объявляет — const FString FuncTooltip = PyGenUtil::GetFieldTooltip(InFunc);
3641 Объявляет — TArray<FString> FuncTooltipLines;
3642 Вызывает FuncTooltip.ParseIntoArrayLines(FuncTooltipLines, /*bCullEmpty*/false)
3644 Объявляет — bool bMultipleLines = false;
3645 Перебор — for (const FString& FuncTooltipLine : FuncTooltipLines)
3647   Если (bMultipleLines)
3649     Обновляет OutStr операцией += с LINE_TERMINATOR
3650     Обновляет OutStr операцией += с InIdentation
3652   Записывает в bMultipleLines значение true
3654   Обновляет OutStr операцией += с FuncTooltipLine
```

<a id="sym-317145"></a>

## FPyWrapperTypeRegistry::GenerateStubCodeForWrappedType::__anon4abbb9bd3a02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 3697 · function

```
FPyWrapperTypeRegistry::GenerateStubCodeForWrappedType::__anon4abbb9bd3a02(const TCHAR* MethodDecl)
```

Лямбда AST · строки 3697–3702

```
3696 Захват лямбды — [&OutPythonScript]
3698 Вызывает OutPythonScript.WriteLine(MethodDecl)
3699 Вызывает OutPythonScript.IncreaseIndent()
3700 Вызывает OutPythonScript.WriteLine(TEXT("..."))
3701 Вызывает OutPythonScript.DecreaseIndent()
```

<a id="sym-317146"></a>

## FPyWrapperTypeRegistry::RegisterPythonTypeName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 4151 · function

```
void FPyWrapperTypeRegistry::RegisterPythonTypeName(const FString & InPythonTypeName,const FSoftObjectPath & InUnrealTypeName)
```

AST · строки 4151–4170

```
4153 Объявляет — bool bAlreadyExists = true;
4154 Вызывает PythonWrappedTypeNameToUnrealTypeName.FindOrProduceAndApply( InPythonTypeName, [&InUnrealTypeName, &bAlreadyExists]() { // If the value is being added, then we don't have to perform the additional test in Apply
			bAlreadyExists = false;
			return InUnrealTypeName;
		},
		[&InPythonTypeName, &InUnrealTypeName, &bAlreadyExists](const FSoftObjectPath& Value)
		{
			if (bAlreadyExists && Value != InUnrealTypeName)
			{
				REPORT_PYTHON_GENERATION_ISSUE(Warning, TEXT("'%s' and '%s' have the same name (%s) when exposed to Python. Rename one of them using 'ScriptName' meta-data."), *Value.ToString(), *InUnrealTypeName.ToString(), *InPythonTypeName); } } )
```

<a id="sym-317147"></a>

## FPyWrapperTypeRegistry::RegisterPythonTypeName::__anon4abbb9bd3b02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 4157 · function

```
FPyWrapperTypeRegistry::RegisterPythonTypeName::__anon4abbb9bd3b02()
```

Лямбда AST · строки 4157–4161

```
4156 Захват лямбды — [&InUnrealTypeName, &bAlreadyExists]
4159 Записывает в bAlreadyExists значение false
4160 Возвращает InUnrealTypeName
```

<a id="sym-317148"></a>

## FPyWrapperTypeRegistry::RegisterPythonTypeName::__anon4abbb9bd3c02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 4163 · function

```
FPyWrapperTypeRegistry::RegisterPythonTypeName::__anon4abbb9bd3c02(const FSoftObjectPath& Value)
```

Лямбда AST · строки 4163–4168

```
4162 Захват лямбды — [&InPythonTypeName, &InUnrealTypeName, &bAlreadyExists]
4164 Если (bAlreadyExists && Value != InUnrealTypeName)
4166   Вызывает REPORT_PYTHON_GENERATION_ISSUE(Warning, TEXT("'%s' and '%s' have the same name (%s) when exposed to Python. Rename one of them using 'ScriptName' meta-data."), *Value.ToString(), *InUnrealTypeName.ToString(), *InPythonTypeName)
```

<a id="sym-317149"></a>

## FPyWrapperTypeRegistry::UnregisterPythonTypeName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 4172 · function

```
void FPyWrapperTypeRegistry::UnregisterPythonTypeName(const FString & InPythonTypeName,const FSoftObjectPath & InUnrealTypeName)
```

AST · строки 4172–4180

```
4174 Вызывает PythonWrappedTypeNameToUnrealTypeName.RemoveIf(InPythonTypeName, [&InUnrealTypeName](const FSoftObjectPath& ExistingUnrealTypeName) { return ExistingUnrealTypeName == InUnrealTypeName; } )
```

<a id="sym-317150"></a>

## FPyWrapperTypeRegistry::UnregisterPythonTypeName::__anon4abbb9bd3d02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 4176 · function

```
FPyWrapperTypeRegistry::UnregisterPythonTypeName::__anon4abbb9bd3d02(const FSoftObjectPath& ExistingUnrealTypeName)
```

Лямбда AST · строки 4176–4178

```
4175 Захват лямбды — [&InUnrealTypeName]
4177 Возвращает ExistingUnrealTypeName == InUnrealTypeName
```

<a id="sym-317151"></a>

## ShutdownPyWrappers

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.cpp, строка 4182 · function

```
void ShutdownPyWrappers()
```

AST · строки 4182–4197

```
4184 Вызывает FPyWrapperObjectFactory::Get().Shutdown()
4185 Вызывает FPyWrapperStructFactory::Get().Shutdown()
4186 Вызывает FPyWrapperDelegateFactory::Get().Shutdown()
4187 Вызывает FPyWrapperMulticastDelegateFactory::Get().Shutdown()
4188 Вызывает FPyWrapperNameFactory::Get().Shutdown()
4189 Вызывает FPyWrapperTextFactory::Get().Shutdown()
4190 Вызывает FPyWrapperArrayFactory::Get().Shutdown()
4191 Вызывает FPyWrapperFixedArrayFactory::Get().Shutdown()
4192 Вызывает FPyWrapperSetFactory::Get().Shutdown()
4193 Вызывает FPyWrapperMapFactory::Get().Shutdown()
4194 Вызывает FPyWrapperFieldPathFactory::Get().Shutdown()
4195 Вызывает FPyWrapperTypeReinstancer::Get().Shutdown()
4196 Вызывает FPyWrapperTypeRegistry::Get().Shutdown()
```

<a id="sym-317152"></a>

## ENUM_CLASS_FLAGS

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 54 · prototype

```
ENUM_CLASS_FLAGS(EPyTypeGenerationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-317153"></a>

## TPyWrapperTypeFactoryConversion::UnrealTypeToKeyType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 60 · function

```
KeyType TPyWrapperTypeFactoryConversion::UnrealTypeToKeyType(UnrealType InUnrealInstance)
```

AST · строки 60–63

```
62 Возвращает InUnrealInstance
```

<a id="sym-317154"></a>

## TPyWrapperTypeFactoryConversion::UnrealTypeToKeyType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 70 · function

```
const void * TPyWrapperTypeFactoryConversion::UnrealTypeToKeyType(FText InUnrealInstance)
```

Возвращает результат FTextInspector::GetSharedDataId с аргументами InUnrealInstance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает FTextInspector::GetSharedDataId(InUnrealInstance)
```

<a id="sym-317155"></a>

## TPyWrapperTypeFactory::FInternalKey::FInternalKey

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 84 · function

```
TPyWrapperTypeFactory::FInternalKey::FInternalKey(KeyType InWrapperKey,PyTypeObject * InPyType)
```

AST · строки 84–89

```
85 Инициализирует — : WrapperKey(InWrapperKey) , PyType(InPyType) , Hash(HashCombine(GetTypeHash(WrapperKey), GetTypeHash(InPyType)))
88 Пустое тело функции.
```

<a id="sym-317156"></a>

## TPyWrapperTypeFactory::FInternalKey::operator ==

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 91 · function

```
bool TPyWrapperTypeFactory::FInternalKey::operator ==(const FInternalKey & Other) const
```

AST · строки 91–95

```
93 Возвращает WrapperKey == Other.WrapperKey && PyType == Other.PyType
```

<a id="sym-317157"></a>

## TPyWrapperTypeFactory::FInternalKey::operator !=

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 97 · function

```
bool TPyWrapperTypeFactory::FInternalKey::operator !=(const FInternalKey & Other) const
```

AST · строки 97–100

```
99 Возвращает !(*this == Other)
```

<a id="sym-317158"></a>

## TPyWrapperTypeFactory::GetTypeHash

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 102 · function

```
uint32 TPyWrapperTypeFactory::GetTypeHash(const FInternalKey & Key)
```

AST · строки 102–105

```
104 Возвращает Key.Hash
```

<a id="sym-317159"></a>

## TPyWrapperTypeFactory::MapInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 115 · function

```
void TPyWrapperTypeFactory::MapInstance(UnrealType InUnrealInstance,PythonType * InPythonInstance)
```

AST · строки 115–118

```
117 Вызывает MappedInstances.Add(FInternalKey(TPyWrapperTypeFactoryConversion<UnrealType, KeyType>::UnrealTypeToKeyType(InUnrealInstance), Py_TYPE(InPythonInstance)), InPythonInstance)
```

<a id="sym-317160"></a>

## TPyWrapperTypeFactory::UnmapInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 121 · function

```
void TPyWrapperTypeFactory::UnmapInstance(UnrealType InUnrealInstance,PyTypeObject * InWrappedPyType)
```

AST · строки 121–124

```
123 Вызывает MappedInstances.Remove(FInternalKey(TPyWrapperTypeFactoryConversion<UnrealType, KeyType>::UnrealTypeToKeyType(InUnrealInstance), InWrappedPyType))
```

<a id="sym-317161"></a>

## TPyWrapperTypeFactory::Shutdown

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 126 · function

```
void TPyWrapperTypeFactory::Shutdown()
```

Передаёт управление MappedInstances.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает MappedInstances.Reset()
```

<a id="sym-317162"></a>

## TPyWrapperTypeFactory::FindInstanceInternal

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 136 · function

```
PythonType * TPyWrapperTypeFactory::FindInstanceInternal(UnrealType InUnrealInstance,PyTypeObject * InWrappedPyType) const
```

AST · строки 136–139

```
138 Возвращает MappedInstances.FindRef(FInternalKey(TPyWrapperTypeFactoryConversion<UnrealType, KeyType>::UnrealTypeToKeyType(InUnrealInstance), InWrappedPyType))
```

<a id="sym-317163"></a>

## TPyWrapperTypeFactory::CreateInstanceInternal

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 142 · function

```
PythonType * TPyWrapperTypeFactory::CreateInstanceInternal(UnrealType InUnrealInstance,PyTypeObject * InWrappedPyType,FCreateInstanceInitializerFunc CreateInstanceInitializerFunc,const bool bForceCreate=false)
```

AST · строки 142–163

```
144 Если (!bForceCreate)
146   Если (PythonType* ExistingInstance = MappedInstances.FindRef(FInternalKey(TPyWrapperTypeFactoryConversion<UnrealType, KeyType>::UnrealTypeToKeyType(InUnrealInstance), InWrappedPyType)))
148     Вызывает Py_INCREF(ExistingInstance)
149     Возвращает ExistingInstance
153 Объявляет — TPyPtr<PythonType> NewInstance = TPyPtr<PythonType>::StealReference(PythonType::New(InWrappedPyType));
154 Если (NewInstance)
156   Если (CreateInstanceInitializerFunc(NewInstance) != 0)
158     Вызывает PyUtil::LogPythonError()
159     Возвращает nullptr
162 Возвращает NewInstance.Release()
```

<a id="sym-317164"></a>

## FPyWrapperObjectFactory::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 174 · prototype

```
FPyWrapperObjectFactory & FPyWrapperObjectFactory::Get()
```

[Разбор связанной реализации](symbols-0318.md#sym-317005)

Комментарий исходника

```
Access the singleton instance
```

<a id="sym-317165"></a>

## FPyWrapperObjectFactory::FindInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 177 · prototype

```
FPyWrapperObject * FPyWrapperObjectFactory::FindInstance(UObject * InUnrealInstance) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317006)

Комментарий исходника

```
Find the wrapped Python instance associated with the given Unreal instance (if any, returns borrowed reference)
```

<a id="sym-317166"></a>

## FPyWrapperObjectFactory::CreateInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 180 · prototype

```
FPyWrapperObject * FPyWrapperObjectFactory::CreateInstance(UObject * InUnrealInstance)
```

[Разбор связанной реализации](symbols-0318.md#sym-317007)

Комментарий исходника

```
Find the wrapped Python instance associated with the given Unreal instance, or create one if needed (returns new reference)
```

<a id="sym-317167"></a>

## FPyWrapperObjectFactory::CreateInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 183 · prototype

```
FPyWrapperObject * FPyWrapperObjectFactory::CreateInstance(UClass * InInterfaceClass,UObject * InUnrealInstance)
```

[Разбор связанной реализации](symbols-0318.md#sym-317009)

Комментарий исходника

```
Find the wrapped Python instance associated with the given Unreal instance, or create one if needed (returns new reference)
```

<a id="sym-317168"></a>

## FPyWrapperStructFactory::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 191 · prototype

```
FPyWrapperStructFactory & FPyWrapperStructFactory::Get()
```

[Разбор связанной реализации](symbols-0318.md#sym-317011)

Комментарий исходника

```
Access the singleton instance
```

<a id="sym-317169"></a>

## FPyWrapperStructFactory::FindInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 194 · prototype

```
FPyWrapperStruct * FPyWrapperStructFactory::FindInstance(UScriptStruct * InStruct,void * InUnrealInstance) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317012)

Комментарий исходника

```
Find the wrapped Python instance associated with the given Unreal instance (if any, returns borrowed reference)
```

<a id="sym-317170"></a>

## FPyWrapperStructFactory::CreateInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 197 · prototype

```
FPyWrapperStruct * FPyWrapperStructFactory::CreateInstance(UScriptStruct * InStruct,void * InUnrealInstance,const FPyWrapperOwnerContext & InOwnerContext,const EPyConversionMethod InConversionMethod)
```

[Разбор связанной реализации](symbols-0318.md#sym-317013)

Комментарий исходника

```
Find the wrapped Python instance associated with the given Unreal instance, or create one if needed (returns new reference)
```

<a id="sym-317171"></a>

## FPyWrapperDelegateFactory::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 205 · prototype

```
FPyWrapperDelegateFactory & FPyWrapperDelegateFactory::Get()
```

[Разбор связанной реализации](symbols-0318.md#sym-317015)

Комментарий исходника

```
Access the singleton instance
```

<a id="sym-317172"></a>

## FPyWrapperDelegateFactory::FindInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 208 · prototype

```
FPyWrapperDelegate * FPyWrapperDelegateFactory::FindInstance(const UFunction * InDelegateSignature,FScriptDelegate * InUnrealInstance) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317016)

Комментарий исходника

```
Find the wrapped Python instance associated with the given Unreal instance (if any, returns borrowed reference)
```

<a id="sym-317173"></a>

## FPyWrapperDelegateFactory::CreateInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 211 · prototype

```
FPyWrapperDelegate * FPyWrapperDelegateFactory::CreateInstance(const UFunction * InDelegateSignature,FScriptDelegate * InUnrealInstance,const FPyWrapperOwnerContext & InOwnerContext,const EPyConversionMethod InConversionMethod)
```

[Разбор связанной реализации](symbols-0318.md#sym-317017)

Комментарий исходника

```
Find the wrapped Python instance associated with the given Unreal instance, or create one if needed (returns new reference)
```

<a id="sym-317174"></a>

## FPyWrapperMulticastDelegateFactory::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 219 · prototype

```
FPyWrapperMulticastDelegateFactory & FPyWrapperMulticastDelegateFactory::Get()
```

[Разбор связанной реализации](symbols-0318.md#sym-317019)

Комментарий исходника

```
Access the singleton instance
```

<a id="sym-317175"></a>

## FPyWrapperMulticastDelegateFactory::FindInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 222 · prototype

```
FPyWrapperMulticastDelegate * FPyWrapperMulticastDelegateFactory::FindInstance(const UFunction * InDelegateSignature,FMulticastScriptDelegate * InUnrealInstance) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317020)

Комментарий исходника

```
Find the wrapped Python instance associated with the given Unreal instance (if any, returns borrowed reference)
```

<a id="sym-317176"></a>

## FPyWrapperMulticastDelegateFactory::CreateInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 225 · prototype

```
FPyWrapperMulticastDelegate * FPyWrapperMulticastDelegateFactory::CreateInstance(const UFunction * InDelegateSignature,FMulticastScriptDelegate * InUnrealInstance,const FPyWrapperOwnerContext & InOwnerContext,const EPyConversionMethod InConversionMethod)
```

[Разбор связанной реализации](symbols-0318.md#sym-317021)

Комментарий исходника

```
Find the wrapped Python instance associated with the given Unreal instance, or create one if needed (returns new reference)
```

<a id="sym-317177"></a>

## FPyWrapperNameFactory::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 233 · prototype

```
FPyWrapperNameFactory & FPyWrapperNameFactory::Get()
```

[Разбор связанной реализации](symbols-0318.md#sym-317023)

Комментарий исходника

```
Access the singleton instance
```

<a id="sym-317178"></a>

## FPyWrapperNameFactory::FindInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 236 · prototype

```
FPyWrapperName * FPyWrapperNameFactory::FindInstance(const FName InUnrealInstance) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317024)

Комментарий исходника

```
Find the wrapped Python instance associated with the given Unreal instance (if any, returns borrowed reference)
```

<a id="sym-317179"></a>

## FPyWrapperNameFactory::CreateInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 239 · prototype

```
FPyWrapperName * FPyWrapperNameFactory::CreateInstance(const FName InUnrealInstance)
```

[Разбор связанной реализации](symbols-0318.md#sym-317025)

Комментарий исходника

```
Find the wrapped Python instance associated with the given Unreal instance, or create one if needed (returns new reference)
```

<a id="sym-317180"></a>

## FPyWrapperTextFactory::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 247 · prototype

```
FPyWrapperTextFactory & FPyWrapperTextFactory::Get()
```

[Разбор связанной реализации](symbols-0318.md#sym-317027)

Комментарий исходника

```
Access the singleton instance
```

<a id="sym-317181"></a>

## FPyWrapperTextFactory::FindInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 250 · prototype

```
FPyWrapperText * FPyWrapperTextFactory::FindInstance(const FText InUnrealInstance) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317028)

Комментарий исходника

```
Find the wrapped Python instance associated with the given Unreal instance (if any, returns borrowed reference)
```

<a id="sym-317182"></a>

## FPyWrapperTextFactory::CreateInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 253 · prototype

```
FPyWrapperText * FPyWrapperTextFactory::CreateInstance(const FText InUnrealInstance)
```

[Разбор связанной реализации](symbols-0318.md#sym-317029)

Комментарий исходника

```
Find the wrapped Python instance associated with the given Unreal instance, or create one if needed (returns new reference)
```

<a id="sym-317183"></a>

## FPyWrapperArrayFactory::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 261 · prototype

```
FPyWrapperArrayFactory & FPyWrapperArrayFactory::Get()
```

[Разбор связанной реализации](symbols-0318.md#sym-317031)

Комментарий исходника

```
Access the singleton instance
```

<a id="sym-317184"></a>

## FPyWrapperArrayFactory::FindInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 264 · prototype

```
FPyWrapperArray * FPyWrapperArrayFactory::FindInstance(void * InUnrealInstance) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317032)

Комментарий исходника

```
Find the wrapped Python instance associated with the given Unreal instance (if any, returns borrowed reference)
```

<a id="sym-317185"></a>

## FPyWrapperArrayFactory::CreateInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 267 · prototype

```
FPyWrapperArray * FPyWrapperArrayFactory::CreateInstance(void * InUnrealInstance,const FArrayProperty * InProp,const FPyWrapperOwnerContext & InOwnerContext,const EPyConversionMethod InConversionMethod)
```

[Разбор связанной реализации](symbols-0318.md#sym-317033)

Комментарий исходника

```
Find the wrapped Python instance associated with the given Unreal instance, or create one if needed (returns new reference)
```

<a id="sym-317186"></a>

## FPyWrapperFixedArrayFactory::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 275 · prototype

```
FPyWrapperFixedArrayFactory & FPyWrapperFixedArrayFactory::Get()
```

[Разбор связанной реализации](symbols-0318.md#sym-317035)

Комментарий исходника

```
Access the singleton instance
```

<a id="sym-317187"></a>

## FPyWrapperFixedArrayFactory::FindInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 278 · prototype

```
FPyWrapperFixedArray * FPyWrapperFixedArrayFactory::FindInstance(void * InUnrealInstance) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317036)

Комментарий исходника

```
Find the wrapped Python instance associated with the given Unreal instance (if any, returns borrowed reference)
```

<a id="sym-317188"></a>

## FPyWrapperFixedArrayFactory::CreateInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 281 · prototype

```
FPyWrapperFixedArray * FPyWrapperFixedArrayFactory::CreateInstance(void * InUnrealInstance,const FProperty * InProp,const FPyWrapperOwnerContext & InOwnerContext,const EPyConversionMethod InConversionMethod)
```

[Разбор связанной реализации](symbols-0318.md#sym-317037)

Комментарий исходника

```
Find the wrapped Python instance associated with the given Unreal instance, or create one if needed (returns new reference)
```

<a id="sym-317189"></a>

## FPyWrapperSetFactory::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 289 · prototype

```
FPyWrapperSetFactory & FPyWrapperSetFactory::Get()
```

[Разбор связанной реализации](symbols-0318.md#sym-317039)

Комментарий исходника

```
Access the singleton instance
```

<a id="sym-317190"></a>

## FPyWrapperSetFactory::FindInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 292 · prototype

```
FPyWrapperSet * FPyWrapperSetFactory::FindInstance(void * InUnrealInstance) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317040)

Комментарий исходника

```
Find the wrapped Python instance associated with the given Unreal instance (if any, returns borrowed reference)
```

<a id="sym-317191"></a>

## FPyWrapperSetFactory::CreateInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 295 · prototype

```
FPyWrapperSet * FPyWrapperSetFactory::CreateInstance(void * InUnrealInstance,const FSetProperty * InProp,const FPyWrapperOwnerContext & InOwnerContext,const EPyConversionMethod InConversionMethod)
```

[Разбор связанной реализации](symbols-0318.md#sym-317041)

Комментарий исходника

```
Find the wrapped Python instance associated with the given Unreal instance, or create one if needed (returns new reference)
```

<a id="sym-317192"></a>

## FPyWrapperMapFactory::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 303 · prototype

```
FPyWrapperMapFactory & FPyWrapperMapFactory::Get()
```

[Разбор связанной реализации](symbols-0318.md#sym-317043)

Комментарий исходника

```
Access the singleton instance
```

<a id="sym-317193"></a>

## FPyWrapperMapFactory::FindInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 306 · prototype

```
FPyWrapperMap * FPyWrapperMapFactory::FindInstance(void * InUnrealInstance) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317044)

Комментарий исходника

```
Find the wrapped Python instance associated with the given Unreal instance (if any, returns borrowed reference)
```

<a id="sym-317194"></a>

## FPyWrapperMapFactory::CreateInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 309 · prototype

```
FPyWrapperMap * FPyWrapperMapFactory::CreateInstance(void * InUnrealInstance,const FMapProperty * InProp,const FPyWrapperOwnerContext & InOwnerContext,const EPyConversionMethod InConversionMethod)
```

[Разбор связанной реализации](symbols-0318.md#sym-317045)

Комментарий исходника

```
Find the wrapped Python instance associated with the given Unreal instance, or create one if needed (returns new reference)
```

<a id="sym-317195"></a>

## FPyWrapperFieldPathFactory::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 317 · prototype

```
FPyWrapperFieldPathFactory & FPyWrapperFieldPathFactory::Get()
```

[Разбор связанной реализации](symbols-0318.md#sym-317047)

Комментарий исходника

```
Access the singleton instance
```

<a id="sym-317196"></a>

## FPyWrapperFieldPathFactory::FindInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 320 · prototype

```
FPyWrapperFieldPath * FPyWrapperFieldPathFactory::FindInstance(FFieldPath InUnrealInstance) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317048)

Комментарий исходника

```
Find the wrapped Python instance associated with the given Unreal instance (if any, returns borrowed reference)
```

<a id="sym-317197"></a>

## FPyWrapperFieldPathFactory::CreateInstance

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 323 · prototype

```
FPyWrapperFieldPath * FPyWrapperFieldPathFactory::CreateInstance(FFieldPath InUnrealInstance)
```

[Разбор связанной реализации](symbols-0318.md#sym-317049)

Комментарий исходника

```
Find the wrapped Python instance associated with the given Unreal instance, or create one if needed (returns new reference)
```

<a id="sym-317198"></a>

## FPyWrapperTypeReinstancer::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 332 · prototype

```
FPyWrapperTypeReinstancer & FPyWrapperTypeReinstancer::Get()
```

[Разбор связанной реализации](symbols-0318.md#sym-317051)

Комментарий исходника

```
Access the singleton instance
```

<a id="sym-317199"></a>

## FPyWrapperTypeReinstancer::AddReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 335 · prototype

```
void FPyWrapperTypeReinstancer::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0318.md#sym-317056)

Комментарий исходника

```
~ FGCObject interface
```

<a id="sym-317200"></a>

## FPyWrapperTypeReinstancer::GetReferencerName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 336 · prototype

```
FString FPyWrapperTypeReinstancer::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0318.md#sym-317057)

<a id="sym-317201"></a>

## FPyWrapperTypeReinstancer::AddPendingClass

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 339 · prototype

```
void FPyWrapperTypeReinstancer::AddPendingClass(UPythonGeneratedClass * OldClass,UPythonGeneratedClass * NewClass)
```

[Разбор связанной реализации](symbols-0318.md#sym-317052)

Комментарий исходника

```
Add a pending pair of classes to be re-instanced
```

<a id="sym-317202"></a>

## FPyWrapperTypeReinstancer::AddPendingStruct

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 342 · prototype

```
void FPyWrapperTypeReinstancer::AddPendingStruct(UPythonGeneratedStruct * OldStruct,UPythonGeneratedStruct * NewStruct)
```

[Разбор связанной реализации](symbols-0318.md#sym-317053)

Комментарий исходника

```
Add a pending pair of structs to be re-instanced
```

<a id="sym-317203"></a>

## FPyWrapperTypeReinstancer::ProcessPending

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 345 · prototype

```
void FPyWrapperTypeReinstancer::ProcessPending()
```

[Разбор связанной реализации](symbols-0318.md#sym-317054)

Комментарий исходника

```
Process any pending re-instance requests
```

<a id="sym-317204"></a>

## FPyWrapperTypeReinstancer::Shutdown

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 347 · prototype

```
void FPyWrapperTypeReinstancer::Shutdown()
```

[Разбор связанной реализации](symbols-0318.md#sym-317055)

<a id="sym-317205"></a>

## FPyWrapperTypeRegistry::FGeneratedWrappedTypeReferences::HasReferences

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 364 · function

```
bool FPyWrapperTypeRegistry::FGeneratedWrappedTypeReferences::HasReferences() const
```

AST · строки 364–367

```
366 Возвращает (ClassReferences.Num() + StructReferences.Num() + EnumReferences.Num() + DelegateReferences.Num()) > 0
```

<a id="sym-317206"></a>

## FPyWrapperTypeRegistry::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 375 · prototype

```
FPyWrapperTypeRegistry::DECLARE_MULTICAST_DELEGATE_OneParam(FOnModuleDirtied,FName)
```

Явное объявление · строки 375–375

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnModuleDirtied,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-317207"></a>

## FPyWrapperTypeRegistry::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 378 · prototype

```
FPyWrapperTypeRegistry & FPyWrapperTypeRegistry::Get()
```

[Разбор связанной реализации](symbols-0318.md#sym-317062)

Комментарий исходника

```
Access the singleton instance
```

<a id="sym-317208"></a>

## FPyWrapperTypeRegistry::AddReferencedObjects

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 381 · prototype

```
void FPyWrapperTypeRegistry::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0318.md#sym-317063)

Комментарий исходника

```
~ FGCObject interface
```

<a id="sym-317209"></a>

## FPyWrapperTypeRegistry::GetReferencerName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 382 · prototype

```
FString FPyWrapperTypeRegistry::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0318.md#sym-317066)

<a id="sym-317210"></a>

## FPyWrapperTypeRegistry::OnModuleDirtied

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 385 · function

```
FOnModuleDirtied & FPyWrapperTypeRegistry::OnModuleDirtied()
```

Границы Ctags · строки 385–388

```
387 Возвращает OnModuleDirtiedDelegate
```

<a id="sym-317211"></a>

## FPyWrapperTypeRegistry::RegisterNativePythonModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 391 · prototype

```
void FPyWrapperTypeRegistry::RegisterNativePythonModule(PyGenUtil::FNativePythonModule && NativePythonModule)
```

[Разбор связанной реализации](symbols-0318.md#sym-317067)

Комментарий исходника

```
Register the information about a native Python module
```

<a id="sym-317212"></a>

## FPyWrapperTypeRegistry::RegisterInlineStructFactory

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 397 · prototype

```
void FPyWrapperTypeRegistry::RegisterInlineStructFactory(const TSharedRef<const IPyWrapperInlineStructFactory> & InFactory)
```

[Разбор связанной реализации](symbols-0318.md#sym-317068)

Комментарий исходника

```
Register the factory for an inline struct (ie, a struct known at compile time that will allocate its instance data inlined within the Python object).
@note Inline struct registration must happen before the first call to GenerateWrappedStructType, and this function will assert if that is not the case!
```

<a id="sym-317213"></a>

## FPyWrapperTypeRegistry::GetInlineStructFactory

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 400 · prototype

```
const IPyWrapperInlineStructFactory * FPyWrapperTypeRegistry::GetInlineStructFactory(const FTopLevelAssetPath & StructName) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317069)

Комментарий исходника

```
Get the factory for an inline struct (if known) from its Unreal struct name
```

<a id="sym-317214"></a>

## FPyWrapperTypeRegistry::GenerateWrappedTypes

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 403 · prototype

```
void FPyWrapperTypeRegistry::GenerateWrappedTypes(bool bAllowMultithreadedGeneration=false)
```

[Разбор связанной реализации](symbols-0318.md#sym-317070)

Комментарий исходника

```
Generate a wrapped type for all currently available Unreal types
```

<a id="sym-317215"></a>

## FPyWrapperTypeRegistry::GenerateWrappedTypesForModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 406 · prototype

```
void FPyWrapperTypeRegistry::GenerateWrappedTypesForModule(const FName ModuleName)
```

[Разбор связанной реализации](symbols-0318.md#sym-317075)

Комментарий исходника

```
Generate a wrapped type for all available Unreal types in the given Unreal module
```

<a id="sym-317216"></a>

## FPyWrapperTypeRegistry::OrphanWrappedTypesForModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 409 · prototype

```
void FPyWrapperTypeRegistry::OrphanWrappedTypesForModule(const FName ModuleName)
```

[Разбор связанной реализации](symbols-0318.md#sym-317078)

Комментарий исходника

```
Orphan the wrapped types associated with the given Unreal module (when the module is unloaded/reloaded)
```

<a id="sym-317217"></a>

## FPyWrapperTypeRegistry::GenerateWrappedTypesForReferences

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 412 · prototype

```
void FPyWrapperTypeRegistry::GenerateWrappedTypesForReferences(const FGeneratedWrappedTypeReferences & InGeneratedWrappedTypeReferences,TSet<FName> & OutDirtyModules)
```

[Разбор связанной реализации](symbols-0318.md#sym-317079)

Комментарий исходника

```
Generate a wrapped type for all referenced types
```

<a id="sym-317218"></a>

## FPyWrapperTypeRegistry::NotifyModulesDirtied

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 415 · prototype

```
void FPyWrapperTypeRegistry::NotifyModulesDirtied(const TSet<FName> & InDirtyModules) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317080)

Комментарий исходника

```
Generate notifications to (re)load the dirtied modules in Python
```

<a id="sym-317219"></a>

## FPyWrapperTypeRegistry::UpdateGenerateWrappedTypeForRename

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 418 · prototype

```
void FPyWrapperTypeRegistry::UpdateGenerateWrappedTypeForRename(const FSoftObjectPath & InOldTypeRegistryName,const UObject * InObj)
```

[Разбор связанной реализации](symbols-0318.md#sym-317081)

Комментарий исходника

```
Called when an asset that is registered with the type registry has been renamed
```

<a id="sym-317220"></a>

## FPyWrapperTypeRegistry::RemoveGenerateWrappedTypeForDelete

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 421 · prototype

```
void FPyWrapperTypeRegistry::RemoveGenerateWrappedTypeForDelete(const FSoftObjectPath & InTypeRegistryName)
```

[Разбор связанной реализации](symbols-0318.md#sym-317082)

Комментарий исходника

```
Called when an asset that is registered with the type registry is deleted
```

<a id="sym-317221"></a>

## FPyWrapperTypeRegistry::GenerateWrappedTypeForObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 424 · prototype

```
PyTypeObject * FPyWrapperTypeRegistry::GenerateWrappedTypeForObject(const UObject * InObj,FGeneratedWrappedTypeReferences & OutGeneratedWrappedTypeReferences,TSet<FName> & OutDirtyModules,const EPyTypeGenerationFlags InGenerationFlags=EPyTypeGenerationFlags::None)
```

[Разбор связанной реализации](symbols-0318.md#sym-317083)

Комментарий исходника

```
Generate a wrapped type for the given object (if it's a valid type to be wrapped)
```

<a id="sym-317222"></a>

## FPyWrapperTypeRegistry::HasWrappedTypeForObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 427 · prototype

```
bool FPyWrapperTypeRegistry::HasWrappedTypeForObject(const UObject * InObj) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317084)

Комментарий исходника

```
True if we have wrapped type for the given object
```

<a id="sym-317223"></a>

## FPyWrapperTypeRegistry::HasWrappedTypeForObjectName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 430 · prototype

```
bool FPyWrapperTypeRegistry::HasWrappedTypeForObjectName(const FSoftObjectPath & InName) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317085)

Комментарий исходника

```
True if we have wrapped type for the given object name
```

<a id="sym-317224"></a>

## FPyWrapperTypeRegistry::GetWrappedTypeForObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 433 · prototype

```
PyTypeObject * FPyWrapperTypeRegistry::GetWrappedTypeForObject(const UObject * InObj) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317086)

Комментарий исходника

```
Get the best wrapped type for the given object
```

<a id="sym-317225"></a>

## FPyWrapperTypeRegistry::GenerateWrappedClassType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 436 · prototype

```
PyTypeObject * FPyWrapperTypeRegistry::GenerateWrappedClassType(const UClass * InClass,FGeneratedWrappedTypeReferences & OutGeneratedWrappedTypeReferences,TSet<FName> & OutDirtyModules,const EPyTypeGenerationFlags InGenerationFlags=EPyTypeGenerationFlags::None)
```

[Разбор связанной реализации](symbols-0318.md#sym-317087)

Комментарий исходника

```
Generate a wrapped type for the given class (only if this class has not yet been registered; will also register the type)
```

<a id="sym-317226"></a>

## FPyWrapperTypeRegistry::RegisterWrappedClassType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 439 · prototype

```
void FPyWrapperTypeRegistry::RegisterWrappedClassType(const FSoftObjectPath & ClassName,PyTypeObject * PyType,const bool InDetectNameConflicts=true)
```

[Разбор связанной реализации](symbols-0318.md#sym-317101)

Комментарий исходника

```
Register the wrapped type associated with the given class name
```

<a id="sym-317227"></a>

## FPyWrapperTypeRegistry::UnregisterWrappedClassType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 442 · prototype

```
void FPyWrapperTypeRegistry::UnregisterWrappedClassType(const FSoftObjectPath & ClassName,PyTypeObject * PyType,const bool InUnregisterName=true)
```

[Разбор связанной реализации](symbols-0318.md#sym-317102)

Комментарий исходника

```
Unregister the wrapped type associated with the given class name
```

<a id="sym-317228"></a>

## FPyWrapperTypeRegistry::HasWrappedClassType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 445 · prototype

```
bool FPyWrapperTypeRegistry::HasWrappedClassType(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317103)

Комментарий исходника

```
True if we have wrapped type for the exact given class
```

<a id="sym-317229"></a>

## FPyWrapperTypeRegistry::GetWrappedClassType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 448 · prototype

```
PyTypeObject * FPyWrapperTypeRegistry::GetWrappedClassType(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317104)

Комментарий исходника

```
Get the best wrapped type for the given class
```

<a id="sym-317230"></a>

## FPyWrapperTypeRegistry::GenerateWrappedStructType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 451 · prototype

```
PyTypeObject * FPyWrapperTypeRegistry::GenerateWrappedStructType(const UScriptStruct * InStruct,FGeneratedWrappedTypeReferences & OutGeneratedWrappedTypeReferences,TSet<FName> & OutDirtyModules,const EPyTypeGenerationFlags InGenerationFlags=EPyTypeGenerationFlags::None)
```

[Разбор связанной реализации](symbols-0318.md#sym-317105)

Комментарий исходника

```
Generate a wrapped type for the given struct (only if this struct has not yet been registered; will also register the type)
```

<a id="sym-317231"></a>

## FPyWrapperTypeRegistry::RegisterWrappedStructType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 454 · prototype

```
void FPyWrapperTypeRegistry::RegisterWrappedStructType(const FSoftObjectPath & StructName,PyTypeObject * PyType,const bool InDetectNameConflicts=true)
```

[Разбор связанной реализации](symbols-0318.md#sym-317111)

Комментарий исходника

```
Register the wrapped type associated with the given struct name
```

<a id="sym-317232"></a>

## FPyWrapperTypeRegistry::UnregisterWrappedStructType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 457 · prototype

```
void FPyWrapperTypeRegistry::UnregisterWrappedStructType(const FSoftObjectPath & StructName,PyTypeObject * PyType,const bool InUnregisterName=true)
```

[Разбор связанной реализации](symbols-0318.md#sym-317112)

Комментарий исходника

```
Unregister the wrapped type associated with the given struct name
```

<a id="sym-317233"></a>

## FPyWrapperTypeRegistry::HasWrappedStructType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 460 · prototype

```
bool FPyWrapperTypeRegistry::HasWrappedStructType(const UScriptStruct * InStruct) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317113)

Комментарий исходника

```
True if we have wrapped type for the exact given struct
```

<a id="sym-317234"></a>

## FPyWrapperTypeRegistry::GetWrappedStructType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 463 · prototype

```
PyTypeObject * FPyWrapperTypeRegistry::GetWrappedStructType(const UScriptStruct * InStruct) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317114)

Комментарий исходника

```
Get the best wrapped type for the given struct
```

<a id="sym-317235"></a>

## FPyWrapperTypeRegistry::GenerateWrappedEnumType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 466 · prototype

```
PyTypeObject * FPyWrapperTypeRegistry::GenerateWrappedEnumType(const UEnum * InEnum,FGeneratedWrappedTypeReferences & OutGeneratedWrappedTypeReferences,TSet<FName> & OutDirtyModules,const EPyTypeGenerationFlags InGenerationFlags=EPyTypeGenerationFlags::None)
```

[Разбор связанной реализации](symbols-0318.md#sym-317115)

Комментарий исходника

```
Generate a wrapped type for the given enum (only if this enum has not yet been registered; will also register the type)
```

<a id="sym-317236"></a>

## FPyWrapperTypeRegistry::RegisterWrappedEnumType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 469 · prototype

```
void FPyWrapperTypeRegistry::RegisterWrappedEnumType(const FSoftObjectPath & EnumName,PyTypeObject * PyType,const bool InDetectNameConflicts=true)
```

[Разбор связанной реализации](symbols-0318.md#sym-317117)

Комментарий исходника

```
Register the wrapped type associated with the given enum name
```

<a id="sym-317237"></a>

## FPyWrapperTypeRegistry::UnregisterWrappedEnumType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 472 · prototype

```
void FPyWrapperTypeRegistry::UnregisterWrappedEnumType(const FSoftObjectPath & EnumName,PyTypeObject * PyType,const bool InUnregisterName=true)
```

[Разбор связанной реализации](symbols-0318.md#sym-317118)

Комментарий исходника

```
Unregister the wrapped type associated with the given enum name
```

<a id="sym-317238"></a>

## FPyWrapperTypeRegistry::HasWrappedEnumType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 475 · prototype

```
bool FPyWrapperTypeRegistry::HasWrappedEnumType(const UEnum * InEnum) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317119)

Комментарий исходника

```
True if we have wrapped type for the exact given enum
```

<a id="sym-317239"></a>

## FPyWrapperTypeRegistry::GetWrappedEnumType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 478 · prototype

```
PyTypeObject * FPyWrapperTypeRegistry::GetWrappedEnumType(const UEnum * InEnum) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317120)

Комментарий исходника

```
Get the best wrapped type for the given enum
```

<a id="sym-317240"></a>

## FPyWrapperTypeRegistry::GenerateWrappedDelegateType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 481 · prototype

```
PyTypeObject * FPyWrapperTypeRegistry::GenerateWrappedDelegateType(const UFunction * InDelegateSignature,FGeneratedWrappedTypeReferences & OutGeneratedWrappedTypeReferences,TSet<FName> & OutDirtyModules,const EPyTypeGenerationFlags InGenerationFlags=EPyTypeGenerationFlags::None)
```

[Разбор связанной реализации](symbols-0318.md#sym-317121)

Комментарий исходника

```
Generate a wrapped type for the given delegate signature (only if this delegate has not yet been registered; will also register the type)
```

<a id="sym-317241"></a>

## FPyWrapperTypeRegistry::RegisterWrappedDelegateType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 484 · prototype

```
void FPyWrapperTypeRegistry::RegisterWrappedDelegateType(const FSoftObjectPath & DelegateName,PyTypeObject * PyType,const bool InDetectNameConflicts=true)
```

[Разбор связанной реализации](symbols-0318.md#sym-317126)

Комментарий исходника

```
Register the wrapped type associated with the given delegate name
```

<a id="sym-317242"></a>

## FPyWrapperTypeRegistry::UnregisterWrappedDelegateType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 487 · prototype

```
void FPyWrapperTypeRegistry::UnregisterWrappedDelegateType(const FSoftObjectPath & DelegateName,PyTypeObject * PyType,const bool InUnregisterName=true)
```

[Разбор связанной реализации](symbols-0318.md#sym-317127)

Комментарий исходника

```
Unregister the wrapped type associated with the given delegate name
```

<a id="sym-317243"></a>

## FPyWrapperTypeRegistry::HasWrappedDelegateType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 490 · prototype

```
bool FPyWrapperTypeRegistry::HasWrappedDelegateType(const UFunction * InDelegateSignature) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317128)

Комментарий исходника

```
True if we have wrapped type for the exact given delegate signature
```

<a id="sym-317244"></a>

## FPyWrapperTypeRegistry::GetWrappedDelegateType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 493 · prototype

```
PyTypeObject * FPyWrapperTypeRegistry::GetWrappedDelegateType(const UFunction * InDelegateSignature) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317129)

Комментарий исходника

```
Get the best wrapped type for the given delegate signature
```

<a id="sym-317245"></a>

## FPyWrapperTypeRegistry::GenerateStubCodeForWrappedTypes

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 496 · prototype

```
void FPyWrapperTypeRegistry::GenerateStubCodeForWrappedTypes(const EPyOnlineDocsFilterFlags InDocGenFlags=EPyOnlineDocsFilterFlags::IncludeNone) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317131)

Комментарий исходника

```
Generate stub Python code for our wrapped types
```

<a id="sym-317246"></a>

## FPyWrapperTypeRegistry::Shutdown

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 498 · prototype

```
void FPyWrapperTypeRegistry::Shutdown()
```

[Разбор связанной реализации](symbols-0318.md#sym-317135)

<a id="sym-317247"></a>

## FPyWrapperTypeRegistry::ExecutePostInitOnGameThread

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 502 · prototype

```
void FPyWrapperTypeRegistry::ExecutePostInitOnGameThread()
```

Комментарий исходника

```
Call the game-thread only logic
```

<a id="sym-317248"></a>

## FPyWrapperTypeRegistry::GatherWrappedTypesForPropertyReferences

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 505 · prototype

```
void FPyWrapperTypeRegistry::GatherWrappedTypesForPropertyReferences(const FProperty * InProp,FGeneratedWrappedTypeReferences & OutGeneratedWrappedTypeReferences) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317130)

Комментарий исходника

```
Gather any types referenced by the given property are still need to be wrapped for use in Python
```

<a id="sym-317249"></a>

## FPyWrapperTypeRegistry::GenerateStubCodeForWrappedType

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 508 · prototype

```
void FPyWrapperTypeRegistry::GenerateStubCodeForWrappedType(PyTypeObject * PyType,const PyGenUtil::FGeneratedWrappedType * GeneratedTypeData,FPyFileWriter & OutPythonScript,FPyOnlineDocsSection * OutOnlineDocsSection=nullptr)
```

[Разбор связанной реализации](symbols-0318.md#sym-317136)

Комментарий исходника

```
Generate stub Python code for the given type
```

<a id="sym-317250"></a>

## FPyWrapperTypeRegistry::RegisterPythonTypeName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 511 · prototype

```
void FPyWrapperTypeRegistry::RegisterPythonTypeName(const FString & InPythonTypeName,const FSoftObjectPath & InUnrealTypeName)
```

[Разбор связанной реализации](symbols-0318.md#sym-317146)

Комментарий исходника

```
Register a Python type name, and detect if a name conflict has occurred
```

<a id="sym-317251"></a>

## FPyWrapperTypeRegistry::UnregisterPythonTypeName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 514 · prototype

```
void FPyWrapperTypeRegistry::UnregisterPythonTypeName(const FString & InPythonTypeName,const FSoftObjectPath & InUnrealTypeName)
```

[Разбор связанной реализации](symbols-0318.md#sym-317149)

Комментарий исходника

```
Unregister a Python type name if it corresponds to the given Unreal type name
```

<a id="sym-317252"></a>

## FPyWrapperTypeRegistry::FPyWrapperTypeRegistry

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 516 · prototype

```
FPyWrapperTypeRegistry::FPyWrapperTypeRegistry()
```

[Разбор связанной реализации](symbols-0318.md#sym-317058)

<a id="sym-317253"></a>

## ShutdownPyWrappers

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PyWrapperTypeRegistry.h, строка 565 · prototype

```
void ShutdownPyWrappers()
```

[Разбор связанной реализации](symbols-0318.md#sym-317151)

<a id="sym-317254"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonOnlineDocsCommandlet.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPythonOnlineDocsCommandlet,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-317255"></a>

## UPythonOnlineDocsCommandlet::UPythonOnlineDocsCommandlet

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonOnlineDocsCommandlet.cpp, строка 11 · function

```
UPythonOnlineDocsCommandlet::UPythonOnlineDocsCommandlet()
```

AST · строки 11–18

```
13 Записывает в IsServer значение true
14 Записывает в IsClient значение true
15 Записывает в IsEditor значение true
16 Записывает в LogToConsole значение false
17 Записывает в ShowErrorCount значение false
```

<a id="sym-317256"></a>

## UPythonOnlineDocsCommandlet::Main

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonOnlineDocsCommandlet.cpp, строка 20 · function

```
int32 UPythonOnlineDocsCommandlet::Main(const FString & Params)
```

AST с фрагментами · строки 20–67

```
22 Объявляет — TArray<FString> Tokens;
23 Объявляет — TArray<FString> Switches;
24 Объявляет — TMap<FString, FString> ParamVals;
25 Вызывает UCommandlet::ParseCommandLine(*Params, Tokens, Switches, ParamVals)
27 Ветка препроцессора — #if WITH_PYTHON
28   Объявляет — EPyOnlineDocsFilterFlags DocGenFlags = EPyOnlineDocsFilterFlags::IncludeNone;
31   Операция — #define APPLY_FILTER_FLAG(NAME) \ if (Switches.Contains(TEXT(#NAME))) \ { \ DocGenFlags |= EPyOnlineDocsFilterFlags::NAME; \ }
36   Вызывает APPLY_FILTER_FLAG(IncludeEngine)
37   Вызывает APPLY_FILTER_FLAG(IncludeInternal)
38   Вызывает APPLY_FILTER_FLAG(IncludeProject)
39   Операция — #undef APPLY_FILTER_FLAG
41   Если (Switches.Contains(TEXT("IncludeEnterprise")))
43     Вызывает UE_LOGF(LogPythonOnlineDocsCommandlet, Warning, "\n\nIncludeEnterprise is deprecated, as Enterprise is now considered part of Engine. Please update callsites to use IncludeEngine.")
44     Обновляет DocGenFlags операцией |= с EPyOnlineDocsFilterFlags::IncludeEngine
48   Если (DocGenFlags == EPyOnlineDocsFilterFlags::IncludeNone)
50     Записывает в DocGenFlags значение EPyOnlineDocsFilterFlags::IncludeAll
54   Вызывает PyGenUtil::SetTypeHintingMode(ETypeHintingMode::AutoCompletion)
56   Вызывает UE_LOGF(LogPythonOnlineDocsCommandlet, Display, "\n\nGenerating Python documentation...")
57   Вызывает FPyWrapperTypeRegistry::Get().GenerateStubCodeForWrappedTypes(DocGenFlags)
59   Ветка препроцессора — #else // WITH_PYTHON
61     Вызывает UE_LOGF(LogPythonOnlineDocsCommandlet, Error, "Python docs cannot be generated as the plugin was built as a stub!")
62     Возвращает -1
66 Возвращает 0
```

<a id="sym-317257"></a>

## UPythonOnlineDocsCommandlet::UPythonOnlineDocsCommandlet

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonOnlineDocsCommandlet.h, строка 23 · prototype

```
UPythonOnlineDocsCommandlet::UPythonOnlineDocsCommandlet()
```

[Разбор связанной реализации](symbols-0318.md#sym-317255)

Комментарий исходника

```
Default constructor.
```

<a id="sym-317258"></a>

## UPythonOnlineDocsCommandlet::Main

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonOnlineDocsCommandlet.h, строка 26 · prototype

```
int32 UPythonOnlineDocsCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-0318.md#sym-317256)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-317259"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptCommandlet.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPythonScriptCommandlet,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-317260"></a>

## UPythonScriptCommandlet::Main

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptCommandlet.cpp, строка 15 · function

```
int32 UPythonScriptCommandlet::Main(const FString & Params)
```

AST · строки 15–78

```
18 Объявляет — FString PythonScript;
20 Объявляет — const FString ScriptTag = TEXT("-Script=");
21 Объявляет — const int32 ScriptTagPos = Params.Find(ScriptTag);
22 Если (ScriptTagPos != INDEX_NONE)
24   Объявляет — const TCHAR* ScriptTagValue = &Params[ScriptTagPos + ScriptTag.Len()];
25   Если (*ScriptTagValue == TEXT('"'))
27     Вызывает FParse::QuotedString(ScriptTagValue, PythonScript)
29   Иначе
31     Вызывает FParse::Token(ScriptTagValue, PythonScript, false)
35 Если (PythonScript.IsEmpty())
37   Вызывает UE_LOGF(LogPythonScriptCommandlet, Error, "-Script argument not specified")
38   Возвращает -1
41 Ветка препроцессора — #if WITH_PYTHON
43   Вызывает IPythonScriptPlugin::Get()->ForceEnablePythonAtRuntime()
45   Если (!IPythonScriptPlugin::Get()->IsPythonAvailable())
47     Вызывает UE_LOGF(LogPythonScriptCommandlet, Error, "Python script cannot run as Python support is disabled!")
48     Возвращает -1
52   Вызывает FPythonScriptPlugin::Get()->RunStartupScripts()
55   Ветка препроцессора — #if WITH_EDITOR
57     Объявляет — FScopedSourceControl SourceControl;
60   Вызывает UE_LOGF(LogPythonScriptCommandlet, Display, "Running Python script: %ls", *PythonScript)
62   Объявляет — FPythonCommandEx PythonCommand;
63   Обновляет PythonCommand.Flags операцией |= с EPythonCommandFlags::Unattended
64   Записывает в PythonCommand.Command значение PythonScript
65   Если (!IPythonScriptPlugin::Get()->ExecPythonCommandEx(PythonCommand))
67     Вызывает UE_LOGF(LogPythonScriptCommandlet, Error, "Python script executed with errors")
68     Возвращает -1
72   Вызывает UE_LOGF(LogPythonScriptCommandlet, Display, "Python script executed successfully")
73   Возвращает 0
74   Ветка препроцессора — #else
75     Вызывает UE_LOGF(LogPythonScriptCommandlet, Error, "Python script cannot run as Python support was disabled at compile-time!")
76     Возвращает -1
```

<a id="sym-317261"></a>

## UPythonScriptCommandlet::Main

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptCommandlet.h, строка 16 · prototype

```
int32 UPythonScriptCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-0318.md#sym-317260)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-317262"></a>

## UPythonScriptLibrary::IsPythonAvailable

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptLibrary.cpp, строка 16 · function

```
bool UPythonScriptLibrary::IsPythonAvailable()
```

AST · строки 16–19

```
18 Возвращает IPythonScriptPlugin::Get()->IsPythonAvailable()
```

<a id="sym-317263"></a>

## UPythonScriptLibrary::IsPythonConfigured

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptLibrary.cpp, строка 21 · function

```
bool UPythonScriptLibrary::IsPythonConfigured()
```

AST · строки 21–24

```
23 Возвращает IPythonScriptPlugin::Get()->IsPythonConfigured()
```

<a id="sym-317264"></a>

## UPythonScriptLibrary::IsPythonInitialized

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptLibrary.cpp, строка 26 · function

```
bool UPythonScriptLibrary::IsPythonInitialized()
```

AST · строки 26–29

```
28 Возвращает IPythonScriptPlugin::Get()->IsPythonInitialized()
```

<a id="sym-317265"></a>

## UPythonScriptLibrary::ForceEnablePythonAtRuntime

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptLibrary.cpp, строка 31 · function

```
bool UPythonScriptLibrary::ForceEnablePythonAtRuntime()
```

AST с фрагментами · строки 31–48

```
33 Объявляет — FString Location;
34 Ветка препроцессора — #if DO_BLUEPRINT_GUARD
35   Если (TConstArrayView<const FFrame*> ScriptStack = FBlueprintContextTracker::Get().GetCurrentScriptStack(); ScriptStack.Num() > 0)
38     Объявляет — TStringBuilder<256> StackDescription;
39     Вызывает ScriptStack.Last()->GetStackDescription(StackDescription)
40     Записывает в Location значение StackDescription
42   Фрагмент с неоднозначным синтаксисом — else
45 Записывает в Location значение TEXT("<Unknown Blueprint>")
47 Возвращает FPythonScriptPlugin::Get()->ForceEnablePythonAtRuntime(Location)
```

<a id="sym-317266"></a>

## UPythonScriptLibrary::ExecutePythonCommand

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptLibrary.cpp, строка 50 · function

```
bool UPythonScriptLibrary::ExecutePythonCommand(const FString & PythonCommand)
```

AST · строки 50–53

```
52 Возвращает IPythonScriptPlugin::Get()->ExecPythonCommand(*PythonCommand)
```

<a id="sym-317267"></a>

## UPythonScriptLibrary::ExecutePythonCommandEx

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptLibrary.cpp, строка 55 · function

```
bool UPythonScriptLibrary::ExecutePythonCommandEx(const FString & PythonCommand,FString & CommandResult,TArray<FPythonLogOutputEntry> & LogOutput,const EPythonCommandExecutionMode ExecutionMode,const EPythonFileExecutionScope FileExecutionScope)
```

AST · строки 55–68

```
57 Объявляет — FPythonCommandEx PythonCommandEx;
58 Записывает в PythonCommandEx.Command значение PythonCommand
59 Записывает в PythonCommandEx.ExecutionMode значение ExecutionMode
60 Записывает в PythonCommandEx.FileExecutionScope значение FileExecutionScope
62 Объявляет — const bool bResult = IPythonScriptPlugin::Get()->ExecPythonCommandEx(PythonCommandEx);
64 Записывает в CommandResult значение MoveTemp(PythonCommandEx.CommandResult)
65 Записывает в LogOutput значение MoveTemp(PythonCommandEx.LogOutput)
67 Возвращает bResult
```

<a id="sym-317268"></a>

## UPythonScriptLibrary::ExecutePythonScript

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptLibrary.cpp, строка 70 · function

```
bool UPythonScriptLibrary::ExecutePythonScript(const FString & PythonScript,const TArray<FString> & PythonInputs,const TArray<FString> & PythonOutputs)
```

AST · строки 70–75

```
73 Вызывает check(0)
74 Возвращает false
```

<a id="sym-317269"></a>

## DEFINE_FUNCTION

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptLibrary.cpp, строка 77 · function

```
DEFINE_FUNCTION(UPythonScriptLibrary::execExecutePythonScript)
```

AST с фрагментами · строки 77–215

```
79 Операция — struct FParamInfo { FProperty* Property = nullptr; uint8* PropAddr = nullptr; const TCHAR* ParamName = nullptr; }
85 Операция — using FParamInfoArray = TArray<FParamInfo, TInlineAllocator<16>>;
89 Вызывает P_GET_PROPERTY_REF(FStrProperty, PythonScript)
90 Вызывает P_GET_TARRAY_REF(FString, PythonInputs)
91 Вызывает P_GET_TARRAY_REF(FString, PythonOutputs)
93 Объявляет — FParamInfoArray InputParams;
94 Перебор — for (const FString& PythonInput : PythonInputs)
98   Вызывает Stack.StepCompiledIn<FProperty>(nullptr)
100   Объявляет — FParamInfo& InputParam = InputParams.AddDefaulted_GetRef();
101   Записывает в InputParam.Property значение Stack.MostRecentProperty
102   Записывает в InputParam.PropAddr значение Stack.MostRecentPropertyAddress
103   Записывает в InputParam.ParamName значение *PythonInput
106 Объявляет — FParamInfoArray OutputParams;
107 Перебор — for (const FString& PythonOutput : PythonOutputs)
111   Вызывает Stack.StepCompiledIn<FProperty>(nullptr)
112   Вызывает check(Stack.MostRecentProperty && Stack.MostRecentPropertyAddress)
114   Объявляет — FParamInfo& OutputParam = OutputParams.AddDefaulted_GetRef();
115   Записывает в OutputParam.Property значение Stack.MostRecentProperty
116   Записывает в OutputParam.PropAddr значение Stack.MostRecentPropertyAddress
117   Записывает в OutputParam.ParamName значение *PythonOutput
119 Операция — P_FINISH
123 Если (!FPythonScriptPlugin::Get()->IsPythonAvailable())
125   Записывает в *(bool*)RESULT_PARAM значение false
126   Завершает вызов без значения
129 Если (!FPythonScriptPlugin::Get()->IsPythonInitialized())
131   Вызывает UE_LOGF(LogPython, Warning, "Attempt to execute python command before PythonScriptPlugin is initialized. Ensure your call is after OnPythonInitialized.")
132   Записывает в *(bool*)RESULT_PARAM значение false
133   Завершает вызов без значения
136 Ветка препроцессора — #if WITH_PYTHON
137   Объявляет — auto ExecuteCustomPythonScriptImpl = [&]() -> bool { const FString FunctionErrorName = Stack.Node->GetName(); const FString FunctionErrorCtxt = Stack.Node->GetOutermost()->GetName(); // Local Python context used when executing this script // Has the inputs written into it prior to execution, and the outputs read from it after execution FPyObjectPtr PyTempGlobalDict = FPyObjectPtr::StealReference(PyDict_Copy(FPythonScriptPlugin::Get()->GetDefaultGlobalDict())); FPyObjectPtr PyTempLocalDict = PyTempGlobalDict; // Write the input values to the Python context for (const FParamInfo& InputParam : InputParams) { if (!InputParam.Property) { // an exception was generated when evaluating the input, provide the user script with None: PyDict_SetItemString(PyTempLocalDict, TCHAR_TO_UTF8(InputParam.ParamName), Py_None); continue; } check(InputParam.PropAddr); FPyObjectPtr PyInput; if (PyConversion::PythonizeProperty_Direct(InputParam.Property, InputParam.PropAddr, PyInput.Get())) { PyDict_SetItemString(PyTempLocalDict, TCHAR_TO_UTF8(InputParam.ParamName), PyInput); } else { PyUtil::SetPythonError(PyExc_TypeError, *FunctionErrorCtxt, *FString::Printf(TEXT("Failed to convert input property '%s' (%s) to attribute '%s' when calling function '%s' on '%s'"), *InputParam.Property->GetName(), *InputParam.Property->GetClass()->GetName(), InputParam.ParamName, *FunctionErrorName, *P_THIS_OBJECT->GetName())); return false; } } // Execute the Python command FPyObjectPtr PyResult = FPyObjectPtr::StealReference(FPythonScriptPlugin::Get()->EvalString(*PythonScript, TEXT("<string>"), Py_file_input, PyTempGlobalDict, PyTempLocalDict)); // Read the output values from the Python context if (PyResult) { for (const FParamInfo& OutputParam : OutputParams) { PyObject* PyOutput = PyDict_GetItemString(PyTempLocalDict, TCHAR_TO_UTF8(OutputParam.ParamName)); if (!PyOutput) { PyUtil::SetPythonError(PyExc_TypeError, *FunctionErrorCtxt, *FString::Printf(TEXT("Failed to find attribute '%s' for output property '%s' (%s) when calling function '%s' on '%s'"), OutputParam.ParamName, *OutputParam.Property->GetName(), *OutputParam.Property->GetClass()->GetName() , *FunctionErrorName, *P_THIS_OBJECT->GetName())); return false; } if (!PyConversion::NativizeProperty_Direct(PyOutput, OutputParam.Property, OutputParam.PropAddr)) { PyUtil::SetPythonError(PyExc_TypeError, *FunctionErrorCtxt, *FString::Printf(TEXT("Failed to convert output property '%s' (%s) from attribute '%s' when calling function '%s' on '%s'"), *OutputParam.Property->GetName(), *OutputParam.Property->GetClass()->GetName(), OutputParam.ParamName, *FunctionErrorName, *P_THIS_OBJECT->GetName())); return false; } } return true; } return false; };
200   Объявляет — FPyScopedGIL GIL;
201   Если (ExecuteCustomPythonScriptImpl())
203     Объявляет — Py_BEGIN_ALLOW_THREADS FPyWrapperTypeReinstancer::Get().ProcessPending();
205     Операция — Py_END_ALLOW_THREADS *(bool*)RESULT_PARAM = true
208   Иначе
210     Вызывает PyUtil::ReThrowPythonError()
211     Записывает в *(bool*)RESULT_PARAM значение false
```

<a id="sym-317270"></a>

## DEFINE_FUNCTION::__anonb0d31e640102

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptLibrary.cpp, строка 138 · function

```
bool DEFINE_FUNCTION::__anonb0d31e640102()
```

Лямбда AST · строки 138–196

```
137 Захват лямбды — [&]
139 Объявляет — const FString FunctionErrorName = Stack.Node->GetName();
140 Объявляет — const FString FunctionErrorCtxt = Stack.Node->GetOutermost()->GetName();
144 Объявляет — FPyObjectPtr PyTempGlobalDict = FPyObjectPtr::StealReference(PyDict_Copy(FPythonScriptPlugin::Get()->GetDefaultGlobalDict()));
145 Объявляет — FPyObjectPtr PyTempLocalDict = PyTempGlobalDict;
148 Перебор — for (const FParamInfo& InputParam : InputParams)
150   Если (!InputParam.Property)
153     Вызывает PyDict_SetItemString(PyTempLocalDict, TCHAR_TO_UTF8(InputParam.ParamName), Py_None)
154     Переходит к следующей итерации — continue;
156   Вызывает check(InputParam.PropAddr)
158   Объявляет — FPyObjectPtr PyInput;
159   Если (PyConversion::PythonizeProperty_Direct(InputParam.Property, InputParam.PropAddr, PyInput.Get()))
161     Вызывает PyDict_SetItemString(PyTempLocalDict, TCHAR_TO_UTF8(InputParam.ParamName), PyInput)
163   Иначе
165     Вызывает PyUtil::SetPythonError(PyExc_TypeError, *FunctionErrorCtxt, *FString::Printf(TEXT("Failed to convert input property '%s' (%s) to attribute '%s' when calling function '%s' on '%s'"), *InputParam.Property->GetName(), *InputParam.Property->GetClass()->GetName(), InputParam.ParamName, *FunctionErrorName, *P_THIS_OBJECT->GetName()))
166     Возвращает false
171 Объявляет — FPyObjectPtr PyResult = FPyObjectPtr::StealReference(FPythonScriptPlugin::Get()->EvalString(*PythonScript, TEXT("<string>"), Py_file_input, PyTempGlobalDict, PyTempLocalDict));
174 Если (PyResult)
176   Перебор — for (const FParamInfo& OutputParam : OutputParams)
178     Объявляет — PyObject* PyOutput = PyDict_GetItemString(PyTempLocalDict, TCHAR_TO_UTF8(OutputParam.ParamName));
179     Если (!PyOutput)
181       Вызывает PyUtil::SetPythonError(PyExc_TypeError, *FunctionErrorCtxt, *FString::Printf(TEXT("Failed to find attribute '%s' for output property '%s' (%s) when calling function '%s' on '%s'"), OutputParam.ParamName, *OutputParam.Property->GetName(), *OutputParam.Property->GetClass()->GetName() , *FunctionErrorName, *P_THIS_OBJECT->GetName()))
182       Возвращает false
185     Если (!PyConversion::NativizeProperty_Direct(PyOutput, OutputParam.Property, OutputParam.PropAddr))
187       Вызывает PyUtil::SetPythonError(PyExc_TypeError, *FunctionErrorCtxt, *FString::Printf(TEXT("Failed to convert output property '%s' (%s) from attribute '%s' when calling function '%s' on '%s'"), *OutputParam.Property->GetName(), *OutputParam.Property->GetClass()->GetName(), OutputParam.ParamName, *FunctionErrorName, *P_THIS_OBJECT->GetName()))
188       Возвращает false
192   Возвращает true
195 Возвращает false
```

<a id="sym-317271"></a>

## UPythonScriptLibrary::IsPythonAvailable

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptLibrary.h, строка 21 · prototype

```
bool UPythonScriptLibrary::IsPythonAvailable()
```

[Разбор связанной реализации](symbols-0318.md#sym-317262)

Комментарий исходника

```
Check to see whether Python support is available in the current environment.
@note This may return false until IsPythonConfigured is true.
```

<a id="sym-317272"></a>

## UPythonScriptLibrary::IsPythonConfigured

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptLibrary.h, строка 28 · prototype

```
bool UPythonScriptLibrary::IsPythonConfigured()
```

[Разбор связанной реализации](symbols-0318.md#sym-317263)

Комментарий исходника

```
Check to see whether Python has been configured.
@note Python may be configured but not yet be initialized (@see IsPythonInitialized).
```

<a id="sym-317273"></a>

## UPythonScriptLibrary::IsPythonInitialized

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptLibrary.h, строка 34 · prototype

```
bool UPythonScriptLibrary::IsPythonInitialized()
```

[Разбор связанной реализации](symbols-0318.md#sym-317264)

Комментарий исходника

```
Check to see whether Python has been initialized and is ready to use.
```

<a id="sym-317274"></a>

## UPythonScriptLibrary::ForceEnablePythonAtRuntime

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptLibrary.h, строка 41 · prototype

```
bool UPythonScriptLibrary::ForceEnablePythonAtRuntime()
```

[Разбор связанной реализации](symbols-0318.md#sym-317265)

Комментарий исходника

```
Force Python to be enabled and initialized, regardless of the settings that control its default enabled state.
@return True if Python was requested to be enabled. Use IsPythonInitialized to verify that it actually initialized.
```

<a id="sym-317275"></a>

## UPythonScriptLibrary::ExecutePythonCommand

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptLibrary.h, строка 49 · prototype

```
bool UPythonScriptLibrary::ExecutePythonCommand(const FString & PythonCommand)
```

[Разбор связанной реализации](symbols-0318.md#sym-317266)

Комментарий исходника

```
Execute the given Python command.
@param PythonCommand The command to run. This may be literal Python code, or a file (with optional arguments) that you want to run.
@return true if the command ran successfully, false if there were errors (the output log will show the errors).
```

<a id="sym-317276"></a>

## UPythonScriptLibrary::ExecutePythonCommandEx

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptLibrary.h, строка 61 · prototype

```
bool UPythonScriptLibrary::ExecutePythonCommandEx(const FString & PythonCommand,FString & CommandResult,TArray<FPythonLogOutputEntry> & LogOutput,const EPythonCommandExecutionMode ExecutionMode=EPythonCommandExecutionMode::ExecuteFile,const EPythonFileExecutionScope FileExecutionScope=EPythonFileExecutionScope::Private)
```

[Разбор связанной реализации](symbols-0318.md#sym-317267)

Комментарий исходника

```
Execute the given Python command.
@param PythonCommand The command to run. This may be literal Python code, or a file (with optional arguments) that you want to run.
@param ExecutionMode Controls the mode used to execute the command.
@param FileExecutionScope Controls the scope used when executing Python files.
@param CommandResult The result of running the command. On success, for EvaluateStatement mode this will be the actual result of running the command, and will be None in all other cases. On failure, this will be the error information (typically a Python exception trace).
@param LogOutput The log output captured while running the command.
@return true if the command ran successfully, false if there were errors (the output log will show the errors).
```

<a id="sym-317277"></a>

## UPythonScriptLibrary::ExecutePythonScript

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptLibrary.h, строка 71 · prototype

```
bool UPythonScriptLibrary::ExecutePythonScript(const FString & PythonScript,const TArray<FString> & PythonInputs,const TArray<FString> & PythonOutputs)
```

[Разбор связанной реализации](symbols-0318.md#sym-317268)

Комментарий исходника

```
Execute a Python script with argument marshaling.
@param PythonScript This literal Python code to run.
@param PythonInputs The variadic input argument names (internal; set by UK2Node_ExecutePythonScript).
@param PythonInputs The variadic output argument names (internal; set by UK2Node_ExecutePythonScript).
@return true if the command ran successfully, false if there were errors (the output log will show the errors).
```

<a id="sym-317278"></a>

## UPythonScriptLibrary::DECLARE_FUNCTION

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptLibrary.h, строка 72 · prototype

```
UPythonScriptLibrary::DECLARE_FUNCTION(execExecutePythonScript)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-317279"></a>

## UE::Python::Private::MakeEmptyArgvList

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 90 · function

```
FPyObjectPtr UE::Python::Private::MakeEmptyArgvList()
```

AST · строки 90–97

```
93 Объявляет — FPyObjectPtr PyArgvList = FPyObjectPtr::StealReference(PyList_New(1));
94 Вызывает PyList_SetItem(PyArgvList.Get(), 0, PyUnicode_FromString(""))
96 Возвращает PyArgvList
```

<a id="sym-317280"></a>

## UE::Python::Private::IsPythonEnabled

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 108 · function

```
bool UE::Python::Private::IsPythonEnabled()
```

AST · строки 108–180

```
110 Если (FParse::Param(FCommandLine::Get(), TEXT("ForceEnablePython")))
112   Вызывает UE_LOGF(LogPython, Log, "Python enabled via command-line flag '-ForceEnablePython'")
113   Возвращает true
116 Если (FParse::Param(FCommandLine::Get(), TEXT("DisablePython")))
118   Вызывает UE_LOGF(LogPython, Log, "Python disabled via command-line flag '-DisablePython'")
119   Возвращает false
122 Если (IsRunningCommandlet())
124   Объявляет — TArray<FString> DisablePythonForCommandlets;
125   Вызывает GConfig->GetArray(TEXT("PythonScriptPlugin"), TEXT("DisablePythonForCommandlet"), DisablePythonForCommandlets, GEditorIni)
127   Объявляет — FString RunningCommandletName;
128   Если (!DisablePythonForCommandlets.IsEmpty() && FParse::Value(FCommandLine::Get(), TEXT("-run="), RunningCommandletName))
130     Объявляет — auto CleanCommandletName = [](FString& InOutCommandletName) { const FStringView CommandletSuffix = TEXTVIEW("Commandlet"); if (InOutCommandletName.EndsWith(CommandletSuffix)) { InOutCommandletName.LeftChopInline(CommandletSuffix.Len(), EAllowShrinking::No); } };
139     Вызывает CleanCommandletName(RunningCommandletName)
140     Перебор — for (FString& DisablePythonForCommandlet : DisablePythonForCommandlets)
142       Вызывает CleanCommandletName(DisablePythonForCommandlet)
143       Если (DisablePythonForCommandlet == RunningCommandletName)
145         Вызывает UE_LOGF(LogPython, Log, "Python disabled via config setting 'DisablePythonForCommandlet'")
146         Возвращает false
152 Если (FParse::Param(FCommandLine::Get(), TEXT("EnablePython")))
154   Вызывает UE_LOGF(LogPython, Log, "Python enabled via command-line flag '-EnablePython'")
155   Возвращает true
158 Выбор ветви — switch (GetDefault<UPythonScriptPluginUserSettings>()->EnablePythonOverride)
160   Ветка EPythonEnabledOverrideState::Enable
161     Вызывает UE_LOGF(LogPython, Log, "Python enabled via PythonScriptPluginUserSettings")
162     Возвращает true
164   Ветка EPythonEnabledOverrideState::Disable
165     Вызывает UE_LOGF(LogPython, Log, "Python disabled via PythonScriptPluginUserSettings")
166     Возвращает false
168   Ветка default
169     Выходит из ближайшего цикла или switch — break;
172 Если (UE::Python::Private::bIsEnabledByDefault)
174   Вызывает UE_LOGF(LogPython, Log, "Python enabled via CVar 'Engine.Python.IsEnabledByDefault'")
175   Возвращает true
178 Вызывает UE_LOGF(LogPython, Log, "Python disabled via CVar 'Engine.Python.IsEnabledByDefault'")
179 Возвращает false
```

<a id="sym-317281"></a>

## UE::Python::Private::IsPythonEnabled::__anon05279d1e0102

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 131 · function

```
UE::Python::Private::IsPythonEnabled::__anon05279d1e0102(FString& InOutCommandletName)
```

Лямбда AST · строки 131–137

```
130 Захват лямбды — []
132 Объявляет — const FStringView CommandletSuffix = TEXTVIEW("Commandlet");
133 Если (InOutCommandletName.EndsWith(CommandletSuffix))
135   Вызывает InOutCommandletName.LeftChopInline(CommandletSuffix.Len(), EAllowShrinking::No)
```

<a id="sym-317282"></a>

## UE::Python::Private::ShowPythonDisabledNotification

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 182 · function

```
void UE::Python::Private::ShowPythonDisabledNotification()
```

AST · строки 182–192

```
184 Объявляет — FMessageLog MessageLog("EditorErrors");
185 Вызывает MessageLog.SetCurrentPage(LOCTEXT("MessageLogPage", "Python"))
187 Объявляет — const FText ErrorMessage = LOCTEXT("PythonCouldNotBeInitialized_Text", "Python could not be initialized and was disabled");
189 Вызывает MessageLog.Error(ErrorMessage)
190 Вызывает MessageLog.Info(LOCTEXT("PythonCouldNotBeInitialized_SubText", "See OutputLog for more information"))
191 Вызывает MessageLog.Notify(ErrorMessage, EMessageSeverity::Error, true /*bForce*/)
```

<a id="sym-317283"></a>

## FPythonScopedArgv::FPythonScopedArgv

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 199 · function

```
FPythonScopedArgv::FPythonScopedArgv(const TCHAR * InArgs)
```

AST · строки 199–232

```
201 Если (InArgs && *InArgs)
203   Ветка препроцессора — #if PY_MAJOR_VERSION >= 3 && PY_MINOR_VERSION >= 11
206     Объявляет — FPyObjectPtr PyArgvList = FPyObjectPtr::StealReference(PyList_New(0));
207     Объявляет — FString NextToken;
208     Цикл с условием — while (FParse::Token(InArgs, NextToken, false))
210       Объявляет — FPyObjectPtr PyArg;
211       Вызывает PyConversion::Pythonize(NextToken, PyArg.Get(), PyConversion::ESetErrorState::No)
212       Вызывает PyList_Append(PyArgvList.Get(), PyArg.Get())
215     Вызывает PySys_SetObject("argv", PyArgvList.Get())
216     Ветка препроцессора — #else
217       Объявляет — FString NextToken;
218       Цикл с условием — while (FParse::Token(InArgs, NextToken, false))
220         Вызывает PyCommandLineArgs.Add(PyUtil::TCHARToPyApiBuffer(*NextToken))
223       Вызывает PyCommandLineArgPtrs.Reserve(PyCommandLineArgs.Num())
224       Перебор — for (PyUtil::FPyApiBuffer& PyCommandLineArg : PyCommandLineArgs)
226         Вызывает PyCommandLineArgPtrs.Add(PyCommandLineArg.GetData())
229       Вызывает PySys_SetArgvEx(PyCommandLineArgPtrs.Num(), PyCommandLineArgPtrs.GetData(), 0)
```

<a id="sym-317284"></a>

## FPythonScopedArgv::~FPythonScopedArgv

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 234 · function

```
FPythonScopedArgv::~FPythonScopedArgv()
```

AST · строки 234–242

```
236 Ветка препроцессора — #if PY_MAJOR_VERSION >= 3 && PY_MINOR_VERSION >= 11
237   Объявляет — FPyObjectPtr PyArgvList = UE::Python::Private::MakeEmptyArgvList();
238   Вызывает PySys_SetObject("argv", PyArgvList.Get())
239   Ветка препроцессора — #else
240     Вызывает PySys_SetArgvEx(1, UE::Python::Private::NullPyArgPtrs, 0)
```

<a id="sym-317285"></a>

## FScopedEncodingGuard::FScopedEncodingGuard

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 250 · function

```
FScopedEncodingGuard::FScopedEncodingGuard()
```

AST с фрагментами · строки 250–275

```
254 Ветка препроцессора — #if PLATFORM_WINDOWS
256   Вызывает CA_SUPPRESS(6031)
257   Вызывает fflush(stdin)
258   Записывает в StdInMode значение _setmode(_fileno(stdin), _O_TEXT)
259   Вызывает CA_SUPPRESS(6031)
260   Вызывает fflush(stdout)
261   Записывает в StdOutMode значение _setmode(_fileno(stdout), _O_TEXT)
262   Вызывает CA_SUPPRESS(6031)
263   Вызывает fflush(stderr)
264   Записывает в StdErrMode значение _setmode(_fileno(stderr), _O_TEXT)
267 Ветка препроцессора — #if PY_MAJOR_VERSION >= 3 && PY_MINOR_VERSION >= 7
270   Если (const char* CurrentLocalePtr = setlocale(LC_ALL, nullptr))
272     Записывает в CurrentLocale значение ANSI_TO_TCHAR(CurrentLocalePtr)
```

<a id="sym-317286"></a>

## FScopedEncodingGuard::~FScopedEncodingGuard

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 277 · function

```
FScopedEncodingGuard::~FScopedEncodingGuard()
```

AST с фрагментами · строки 277–311

```
279 Ветка препроцессора — #if PLATFORM_WINDOWS
281   Если (StdInMode != -1)
283     Вызывает CA_SUPPRESS(6031)
284     Вызывает fflush(stdin)
285     Вызывает CA_SUPPRESS(6031)
286     Вызывает _setmode(_fileno(stdin), StdInMode)
288   Если (StdOutMode != -1)
290     Вызывает CA_SUPPRESS(6031)
291     Вызывает fflush(stdout)
292     Вызывает CA_SUPPRESS(6031)
293     Вызывает _setmode(_fileno(stdout), StdOutMode)
295   Если (StdErrMode != -1)
297     Вызывает CA_SUPPRESS(6031)
298     Вызывает fflush(stderr)
299     Вызывает CA_SUPPRESS(6031)
300     Вызывает _setmode(_fileno(stderr), StdErrMode)
304 Ветка препроцессора — #if PY_MAJOR_VERSION >= 3 && PY_MINOR_VERSION >= 7
306   Если (!CurrentLocale.IsEmpty())
308     Вызывает setlocale(LC_ALL, TCHAR_TO_ANSI(*CurrentLocale))
```

<a id="sym-317287"></a>

## FPythonCommandExecutor::FPythonCommandExecutor

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 322 · function

```
FPythonCommandExecutor::FPythonCommandExecutor(IPythonScriptPlugin * InPythonScriptPlugin)
```

AST · строки 322–325

```
323 Инициализирует — : PythonScriptPlugin(InPythonScriptPlugin)
324 Пустое тело функции.
```

<a id="sym-317288"></a>

## FPythonCommandExecutor::StaticName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 327 · function

```
FName FPythonCommandExecutor::StaticName()
```

AST · строки 327–331

```
329 Объявляет — static const FName CmdExecName = TEXT("Python");
330 Возвращает CmdExecName
```

<a id="sym-317289"></a>

## FPythonCommandExecutor::GetName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 333 · function

```
FName FPythonCommandExecutor::GetName() const
```

Возвращает результат StaticName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–336

```
335 Возвращает StaticName()
```

<a id="sym-317290"></a>

## FPythonCommandExecutor::GetDisplayName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 338 · function

```
FText FPythonCommandExecutor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "PythonCommandExecutorDisplayName", "Python". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает LOCTEXT("PythonCommandExecutorDisplayName", "Python")
```

<a id="sym-317291"></a>

## FPythonCommandExecutor::GetDescription

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 343 · function

```
FText FPythonCommandExecutor::GetDescription() const
```

AST · строки 343–346

```
345 Возвращает LOCTEXT("PythonCommandExecutorDescription", "Execute Python scripts (including files)")
```

<a id="sym-317292"></a>

## FPythonCommandExecutor::GetHintText

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 348 · function

```
FText FPythonCommandExecutor::GetHintText() const
```

Возвращает результат LOCTEXT с аргументами "PythonCommandExecutorHintText", "Enter Python script or a filename". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–351

```
350 Возвращает LOCTEXT("PythonCommandExecutorHintText", "Enter Python script or a filename")
```

<a id="sym-317293"></a>

## FPythonCommandExecutor::GetSuggestedCompletions

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 353 · function

```
void FPythonCommandExecutor::GetSuggestedCompletions(const TCHAR * Input,TArray<FConsoleSuggestion> & Out)
```

AST · строки 353–355

```
354 Пустое тело функции.
```

<a id="sym-317294"></a>

## FPythonCommandExecutor::GetExecHistory

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 357 · function

```
void FPythonCommandExecutor::GetExecHistory(TArray<FString> & Out)
```

AST · строки 357–360

```
359 Вызывает IConsoleManager::Get().GetConsoleHistory(TEXT("Python"), Out)
```

<a id="sym-317295"></a>

## FPythonCommandExecutor::Exec

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 362 · function

```
bool FPythonCommandExecutor::Exec(const TCHAR * Input)
```

AST · строки 362–371

```
364 Вызывает IConsoleManager::Get().AddConsoleHistoryEntry(TEXT("Python"), Input)
366 Вызывает UE_LOGF(LogPython, Log, "%ls", Input)
368 Вызывает PythonScriptPlugin->ExecPythonCommand(Input)
370 Возвращает true
```

<a id="sym-317296"></a>

## FPythonCommandExecutor::AllowHotKeyClose

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 373 · function

```
bool FPythonCommandExecutor::AllowHotKeyClose() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 373–376

```
375 Возвращает true
```

<a id="sym-317297"></a>

## FPythonCommandExecutor::AllowMultiLine

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 378 · function

```
bool FPythonCommandExecutor::AllowMultiLine() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 378–381

```
380 Возвращает true
```

<a id="sym-317298"></a>

## FPythonCommandExecutor::GetHotKey

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 383 · function

```
FInputChord FPythonCommandExecutor::GetHotKey() const
```

AST · строки 383–390

```
385 Ветка препроцессора — #if WITH_EDITOR
386   Возвращает FGlobalEditorCommonCommands::Get().OpenConsoleCommandBox->GetActiveChord(EMultipleKeyBindingIndex::Primary).Get()
387   Ветка препроцессора — #else
388     Возвращает FInputChord()
```

<a id="sym-317299"></a>

## FPythonCommandExecutor::GetIterateExecutorHotKey

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 392 · function

```
FInputChord FPythonCommandExecutor::GetIterateExecutorHotKey() const
```

AST · строки 392–399

```
394 Ветка препроцессора — #if WITH_EDITOR
395   Возвращает FGlobalEditorCommonCommands::Get().SelectNextConsoleExecutor->GetActiveChord(EMultipleKeyBindingIndex::Primary).Get()
396   Ветка препроцессора — #else
397     Возвращает FInputChord()
```

<a id="sym-317300"></a>

## FPythonREPLCommandExecutor::FPythonREPLCommandExecutor

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 401 · function

```
FPythonREPLCommandExecutor::FPythonREPLCommandExecutor(IPythonScriptPlugin * InPythonScriptPlugin)
```

AST · строки 401–404

```
402 Инициализирует — : PythonScriptPlugin(InPythonScriptPlugin)
403 Пустое тело функции.
```

<a id="sym-317301"></a>

## FPythonREPLCommandExecutor::StaticName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 406 · function

```
FName FPythonREPLCommandExecutor::StaticName()
```

AST · строки 406–410

```
408 Объявляет — static const FName CmdExecName = TEXT("PythonREPL");
409 Возвращает CmdExecName
```

<a id="sym-317302"></a>

## FPythonREPLCommandExecutor::GetName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 412 · function

```
FName FPythonREPLCommandExecutor::GetName() const
```

Возвращает результат StaticName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 412–415

```
414 Возвращает StaticName()
```

<a id="sym-317303"></a>

## FPythonREPLCommandExecutor::GetDisplayName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 417 · function

```
FText FPythonREPLCommandExecutor::GetDisplayName() const
```

AST · строки 417–420

```
419 Возвращает LOCTEXT("PythonREPLCommandExecutorDisplayName", "Python (REPL)")
```

<a id="sym-317304"></a>

## FPythonREPLCommandExecutor::GetDescription

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 422 · function

```
FText FPythonREPLCommandExecutor::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "PythonREPLCommandExecutorDescription", "Execute a single Python statement and show its result". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–425

```
424 Возвращает LOCTEXT("PythonREPLCommandExecutorDescription", "Execute a single Python statement and show its result")
```

<a id="sym-317305"></a>

## FPythonREPLCommandExecutor::GetHintText

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 427 · function

```
FText FPythonREPLCommandExecutor::GetHintText() const
```

Возвращает результат LOCTEXT с аргументами "PythonREPLCommandExecutorHintText", "Enter a Python statement". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–430

```
429 Возвращает LOCTEXT("PythonREPLCommandExecutorHintText", "Enter a Python statement")
```

<a id="sym-317306"></a>

## FPythonREPLCommandExecutor::GetSuggestedCompletions

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 432 · function

```
void FPythonREPLCommandExecutor::GetSuggestedCompletions(const TCHAR * Input,TArray<FConsoleSuggestion> & Out)
```

AST · строки 432–434

```
433 Пустое тело функции.
```

<a id="sym-317307"></a>

## FPythonREPLCommandExecutor::GetExecHistory

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 436 · function

```
void FPythonREPLCommandExecutor::GetExecHistory(TArray<FString> & Out)
```

AST · строки 436–439

```
438 Вызывает IConsoleManager::Get().GetConsoleHistory(TEXT("PythonREPL"), Out)
```

<a id="sym-317308"></a>

## FPythonREPLCommandExecutor::Exec

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 441 · function

```
bool FPythonREPLCommandExecutor::Exec(const TCHAR * Input)
```

AST · строки 441–453

```
443 Вызывает IConsoleManager::Get().AddConsoleHistoryEntry(TEXT("PythonREPL"), Input)
445 Вызывает UE_LOGF(LogPython, Log, "%ls", Input)
447 Объявляет — FPythonCommandEx PythonCommand;
448 Записывает в PythonCommand.ExecutionMode значение EPythonCommandExecutionMode::ExecuteStatement
449 Записывает в PythonCommand.Command значение Input
450 Вызывает PythonScriptPlugin->ExecPythonCommandEx(PythonCommand)
452 Возвращает true
```

<a id="sym-317309"></a>

## FPythonREPLCommandExecutor::AllowHotKeyClose

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 455 · function

```
bool FPythonREPLCommandExecutor::AllowHotKeyClose() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 455–458

```
457 Возвращает true
```

<a id="sym-317310"></a>

## FPythonREPLCommandExecutor::AllowMultiLine

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 460 · function

```
bool FPythonREPLCommandExecutor::AllowMultiLine() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 460–463

```
462 Возвращает true
```

<a id="sym-317311"></a>

## FPythonREPLCommandExecutor::GetHotKey

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 465 · function

```
FInputChord FPythonREPLCommandExecutor::GetHotKey() const
```

AST · строки 465–472

```
467 Ветка препроцессора — #if WITH_EDITOR
468   Возвращает FGlobalEditorCommonCommands::Get().OpenConsoleCommandBox->GetActiveChord(EMultipleKeyBindingIndex::Primary).Get()
469   Ветка препроцессора — #else
470     Возвращает FInputChord()
```

<a id="sym-317312"></a>

## FPythonREPLCommandExecutor::GetIterateExecutorHotKey

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 474 · function

```
FInputChord FPythonREPLCommandExecutor::GetIterateExecutorHotKey() const
```

AST · строки 474–481

```
476 Ветка препроцессора — #if WITH_EDITOR
477   Возвращает FGlobalEditorCommonCommands::Get().SelectNextConsoleExecutor->GetActiveChord(EMultipleKeyBindingIndex::Primary).Get()
478   Ветка препроцессора — #else
479     Возвращает FInputChord()
```

<a id="sym-317313"></a>

## FPythonCommandMenuImpl::FPythonCommandMenuImpl

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 487 · function

```
FPythonCommandMenuImpl::FPythonCommandMenuImpl()
```

AST · строки 487–490

```
488 Инициализирует — : bRecentsFilesDirty(false)
489 Пустое тело функции.
```

<a id="sym-317314"></a>

## FPythonCommandMenuImpl::OnStartupMenu

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 492 · function

```
void FPythonCommandMenuImpl::OnStartupMenu()
```

AST · строки 492–497

```
494 Вызывает LoadConfig()
496 Вызывает RegisterMenus()
```

<a id="sym-317315"></a>

## FPythonCommandMenuImpl::OnShutdownMenu

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 499 · function

```
void FPythonCommandMenuImpl::OnShutdownMenu()
```

AST · строки 499–509

```
501 Вызывает UToolMenus::UnregisterOwner(this)
504 Если (bRecentsFilesDirty)
506   Вызывает SaveConfig()
507   Записывает в bRecentsFilesDirty значение false
```

<a id="sym-317316"></a>

## FPythonCommandMenuImpl::OnRunFile

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 511 · function

```
void FPythonCommandMenuImpl::OnRunFile(const FString & InFile,bool bAdd)
```

AST · строки 511–543

```
513 Если (bAdd)
515   Объявляет — int32 Index = RecentsFiles.Find(InFile);
516   Если (Index != INDEX_NONE)
519     Если (Index != RecentsFiles.Num() - 1)
521       Вызывает RecentsFiles.RemoveAt(Index)
522       Вызывает RecentsFiles.Add(InFile)
523       Записывает в bRecentsFilesDirty значение true
526   Иначе
528     Если (RecentsFiles.Num() >= MaxNumberOfFiles)
530       Вызывает RecentsFiles.RemoveAt(0)
532     Вызывает RecentsFiles.Add(InFile)
533     Записывает в bRecentsFilesDirty значение true
536 Иначе
538   Если (RecentsFiles.RemoveSingle(InFile) > 0)
540     Записывает в bRecentsFilesDirty значение true
```

<a id="sym-317317"></a>

## FPythonCommandMenuImpl::LoadConfig

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 551 · function

```
void FPythonCommandMenuImpl::LoadConfig()
```

AST · строки 551–571

```
553 Вызывает RecentsFiles.Reset()
555 Вызывает GConfig->GetString(STR_ConfigSection, STR_ConfigDirectoryKey, LastDirectory, GEditorPerProjectIni)
557 Объявляет — const FConfigSection* Sec = GConfig->GetSection(STR_ConfigSection, false, GEditorPerProjectIni);
558 Если (Sec)
560   Объявляет — TArray<FConfigValue> List;
561   Вызывает Sec->MultiFind(NAME_ConfigRecentsFilesyKey, List)
563   Объявляет — int32 ListNum = FMath::Min(List.Num(), MaxNumberOfFiles);
565   Вызывает RecentsFiles.Reserve(ListNum)
566   Цикл — for (int32 Index = 0; Index < ListNum; ++Index)
568     Вызывает RecentsFiles.Add(List[Index].GetValue())
```

<a id="sym-317318"></a>

## FPythonCommandMenuImpl::SaveConfig

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 573 · function

```
void FPythonCommandMenuImpl::SaveConfig() const
```

AST · строки 573–584

```
575 Вызывает GConfig->SetString(STR_ConfigSection, STR_ConfigDirectoryKey, *LastDirectory, GEditorPerProjectIni)
577 Вызывает GConfig->RemoveKeyFromSection(STR_ConfigSection, NAME_ConfigRecentsFilesyKey, GEditorPerProjectIni)
578 Цикл — for (int32 Index = RecentsFiles.Num() - 1; Index >= 0; --Index)
580   Вызывает GConfig->AddToSection(STR_ConfigSection, NAME_ConfigRecentsFilesyKey, RecentsFiles[Index], GEditorPerProjectIni)
583 Вызывает GConfig->Flush(false)
```

<a id="sym-317319"></a>

## FPythonCommandMenuImpl::MakeRecentPythonScriptMenu

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 586 · function

```
void FPythonCommandMenuImpl::MakeRecentPythonScriptMenu(UToolMenu * InMenu)
```

AST · строки 586–609

```
588 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
589 Объявляет — FToolMenuSection& Section = InMenu->AddSection("Files");
590 Цикл — for (int32 Index = RecentsFiles.Num() - 1; Index >= 0; --Index)
592   Вызывает Section.AddMenuEntry( NAME_None, FText::FromString(RecentsFiles[Index]), FText::GetEmpty(), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &FPythonCommandMenuImpl::Menu_ExecutePythonRecent, Index)) )
601 Объявляет — FToolMenuSection& ClearSection = InMenu->AddSection("Clear");
602 Вызывает Section.AddMenuEntry( "ClearRecentPython", LOCTEXT("ClearRecentPython", "Clear Recent Python Scripts"), FText::GetEmpty(), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &FPythonCommandMenuImpl::Menu_ClearRecentPython)) )
```

<a id="sym-317320"></a>

## FPythonCommandMenuImpl::RegisterMenus

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 611 · function

```
void FPythonCommandMenuImpl::RegisterMenus()
```

AST · строки 611–630

```
613 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
614 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.MainMenu.Tools");
615 Объявляет — FToolMenuSection& Section = Menu->AddSection("Python", LOCTEXT("Python", "Python"));
616 Вызывает Section.AddMenuEntry( "OpenPython", LOCTEXT("OpenPython", "Execute Python Script..."), LOCTEXT("OpenPythonTooltip", "Open a Python Script file and Execute it."), FSlateIcon(FPythonScriptPluginEditorStyle::Get().GetStyleSetName(), "Icons.PythonExecute"), FUIAction(FExecuteAction::CreateRaw(this, &FPythonCommandMenuImpl::Menu_ExecutePython)) )
623 Вызывает Section.AddSubMenu( "RecentPythonsSubMenu", LOCTEXT("RecentPythonsSubMenu", "Recent Python Scripts"), LOCTEXT("RecentPythonsSubMenu_ToolTip", "Select a recent Python Script file and Execute it."), FNewToolMenuDelegate::CreateRaw(this, &FPythonCommandMenuImpl::MakeRecentPythonScriptMenu), false, FSlateIcon(FPythonScriptPluginEditorStyle::Get().GetStyleSetName(), "Icons.PythonRecent") )
```

<a id="sym-317321"></a>

## FPythonCommandMenuImpl::Menu_ExecutePythonRecent

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 632 · function

```
void FPythonCommandMenuImpl::Menu_ExecutePythonRecent(int32 Index)
```

AST · строки 632–639

```
634 Если (RecentsFiles.IsValidIndex(Index))
636   Объявляет — FString PyCopied = RecentsFiles[Index];
637   Вызывает GEngine->Exec(NULL, *FString::Printf(TEXT("py \"%s\""), *PyCopied))
```

<a id="sym-317322"></a>

## FPythonCommandMenuImpl::Menu_ClearRecentPython

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 641 · function

```
void FPythonCommandMenuImpl::Menu_ClearRecentPython()
```

AST · строки 641–648

```
643 Если (RecentsFiles.Num() > 0)
645   Вызывает RecentsFiles.Reset()
646   Записывает в bRecentsFilesDirty значение true
```

<a id="sym-317323"></a>

## FPythonCommandMenuImpl::Menu_ExecutePython

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 650 · function

```
void FPythonCommandMenuImpl::Menu_ExecutePython()
```

AST · строки 650–679

```
652 Объявляет — TArray<FString> OpenedFiles;
653 Объявляет — FString DefaultDirectory = LastDirectory;
655 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
656 Если (DesktopPlatform)
658   Объявляет — bool bOpened = DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("ExecutePython", "Execute Python Script").ToString(), DefaultDirectory, TEXT(""), TEXT("Python files|*.py|"), EFileDialogFlags::None, OpenedFiles );
668   Если (bOpened && OpenedFiles.Num() > 0)
670     Если (DefaultDirectory != LastDirectory)
672       Записывает в LastDirectory значение DefaultDirectory
673       Записывает в bRecentsFilesDirty значение true
676     Вызывает GEngine->Exec(NULL, *FString::Printf(TEXT("py \"%s\""), *OpenedFiles.Last()))
```

<a id="sym-317324"></a>

## FPythonScriptPlugin::FPythonScriptPlugin

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 692 · function

```
FPythonScriptPlugin::FPythonScriptPlugin()
```

Границы Ctags · строки 692–698

```
697 Пустое тело функции.
```

<a id="sym-317325"></a>

## FPythonScriptPlugin::IsPythonAvailable

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 700 · function

```
bool FPythonScriptPlugin::IsPythonAvailable() const
```

AST · строки 700–707

```
702 Ветка препроцессора — #if WITH_PYTHON
703   Возвращает bIsEnabled
704   Ветка препроцессора — #else
705     Возвращает false
```

<a id="sym-317326"></a>

## FPythonScriptPlugin::IsPythonConfigured

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 709 · function

```
bool FPythonScriptPlugin::IsPythonConfigured() const
```

AST · строки 709–716

```
711 Ветка препроцессора — #if WITH_PYTHON
712   Возвращает bIsConfigured
713   Ветка препроцессора — #else
714     Возвращает false
```

<a id="sym-317327"></a>

## FPythonScriptPlugin::IsPythonInitialized

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 718 · function

```
bool FPythonScriptPlugin::IsPythonInitialized() const
```

AST · строки 718–725

```
720 Ветка препроцессора — #if WITH_PYTHON
721   Возвращает bIsFullyInitialized
722   Ветка препроцессора — #else
723     Возвращает false
```

<a id="sym-317328"></a>

## FPythonScriptPlugin::ForceEnablePythonAtRuntime

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 727 · function

```
bool FPythonScriptPlugin::ForceEnablePythonAtRuntime(UE::FSourceLocation Location)
```

AST · строки 727–730

```
729 Возвращает ForceEnablePythonAtRuntime(UE::SourceLocation::Full(Location).ToString())
```

<a id="sym-317329"></a>

## FPythonScriptPlugin::ForceEnablePythonAtRuntime

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 732 · function

```
bool FPythonScriptPlugin::ForceEnablePythonAtRuntime(const FString & Location)
```

AST · строки 732–763

```
734 Ветка препроцессора — #if WITH_PYTHON
735   Если (!bIsForceEnabledAtRuntime)
738     Если (!UE::Python::Private::bIsEnabledByDefault || GetDefault<UPythonScriptPluginUserSettings>()->EnablePythonOverride == EPythonEnabledOverrideState::Disable)
740       Вызывает UE_LOGF(LogPython, Warning, "Python enabled via IPythonScriptPlugin::ForceEnablePythonAtRuntime: %ls", *Location)
742     Иначе
744       Вызывает UE_LOGF(LogPython, Log, "Python enabled via IPythonScriptPlugin::ForceEnablePythonAtRuntime: %ls", *Location)
746     Записывает в bIsForceEnabledAtRuntime значение true
748     Если (bIsConfigured && !bIsInterpreterInitialized)
751       Вызывает ConfigureAndInitializePython()
752       Если (bIsInterpreterInitialized && bHasTicked)
755         Вызывает RunStartupScripts()
759   Возвращает true
760   Ветка препроцессора — #else
761     Возвращает false
```

<a id="sym-317330"></a>

## FPythonScriptPlugin::ForceDisablePythonAtRuntime

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 765 · function

```
void FPythonScriptPlugin::ForceDisablePythonAtRuntime(UE::FSourceLocation Location)
```

AST · строки 765–784

```
767 Ветка препроцессора — #if WITH_PYTHON
768   Если (bIsInterpreterInitialized)
770     Объявляет — const FString CallerLocation = UE::SourceLocation::Full(Location).ToString();
771     Если (!UE::Python::Private::bIsEnabledByDefault || !UE::Python::Private::bIsPythonLifeCycleDynamic)
773       Вызывает UE_LOGF(LogPython, Warning, "Python disabled via IPythonScriptPlugin::DisablePythonAtRuntime: %ls", *CallerLocation)
775     Иначе
777       Вызывает UE_LOGF(LogPython, Log, "Python disabled via IPythonScriptPlugin::DisablePythonAtRuntime: %ls", *CallerLocation)
780     Вызывает ShutdownPython()
781     Записывает в bIsForceEnabledAtRuntime значение false
```

<a id="sym-317331"></a>

## FPythonScriptPlugin::ExecPythonCommand

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 786 · function

```
bool FPythonScriptPlugin::ExecPythonCommand(const TCHAR * InPythonCommand)
```

AST · строки 786–791

```
788 Объявляет — FPythonCommandEx PythonCommand;
789 Записывает в PythonCommand.Command значение InPythonCommand
790 Возвращает ExecPythonCommandEx(PythonCommand)
```

<a id="sym-317332"></a>

## FPythonScriptPlugin::ExecPythonCommandEx

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 793 · function

```
bool FPythonScriptPlugin::ExecPythonCommandEx(FPythonCommandEx & InOutPythonCommand)
```

AST с фрагментами · строки 793–907

```
795 Ветка препроцессора — #if WITH_PYTHON
796   Если (!IsPythonAvailable())
799     Записывает в InOutPythonCommand.CommandResult значение TEXT("Python is not available!")
800     Вызывает ensureAlwaysMsgf(false, TEXT("%s"), *InOutPythonCommand.CommandResult)
801     Возвращает false
804   Ветка препроцессора — #if WITH_PYTHON
805     Если (!bIsInterpreterInitialized)
807       Записывает в InOutPythonCommand.CommandResult значение TEXT("Attempt to execute python command before PythonScriptPlugin is initialized. Ensure your call is after OnPythonInitialized.")
810       Вызывает UE_LOGF(LogPython, Warning, "%ls", *InOutPythonCommand.CommandResult)
811       Возвращает false
814     Если (InOutPythonCommand.ExecutionMode == EPythonCommandExecutionMode::ExecuteFile)
826       Объявляет — auto TryExtractPathnameAndCommand = [&InOutPythonCommand](FString& OutExtractedFilename, FString& OutExtractedCommand) -> bool { const TCHAR* PyFileExtension = TEXT(".py"); int32 Pos = UE::String::FindFirst(InOutPythonCommand.Command, PyFileExtension); if (Pos == INDEX_NONE) { return false; // no .py file extension found. } int32 EndPathnamePos = Pos + FCString::Strlen(PyFileExtension); OutExtractedFilename = InOutPythonCommand.Command.Left(EndPathnamePos); bool bCommandQuoted = false; // The caller may quote the pathname if it contains space(s). Trim a leading quote, if any. (Any trailing quote is already removed by the Left() command). if (OutExtractedFilename.StartsWith(TEXT("\""))) { OutExtractedFilename.RemoveAt(0); bCommandQuoted = true; } // If the pathname started with a quote, expect a closing quote after the .py. if (bCommandQuoted) { if (EndPathnamePos == InOutPythonCommand.Command.Len()) { return false; // Missing the closing quote. } // Scan after the .py to find the closing quote. for (int32 CurrPos = EndPathnamePos; CurrPos < InOutPythonCommand.Command.Len(); ++CurrPos) { if (InOutPythonCommand.Command[CurrPos] == TEXT('\"')) { EndPathnamePos = CurrPos + 1; // +1 to put the end just after the quote like a std::end() iterator. break; } else if (FChar::IsWhitespace(InOutPythonCommand.Command[CurrPos])) { continue; // It is legal to have blank space after the .py. } else { return false; // Invalid character found after .py. } } } // Some characters appears after the .py else if (EndPathnamePos < InOutPythonCommand.Command.Len() && !FChar::IsWhitespace(InOutPythonCommand.Command[EndPathnamePos])) { return false; // Some non-blank characters are there and we don't expect a closing quote. This is not a valid command Ex: C:\MyScript.py-t } // Quote/re-quote the command. This allows Python to set sys.argv/sys.argc property if the pathname contains space. (So parts of the pathname are not interpreted as arguments) OutExtractedCommand = FString::Printf(TEXT("\"%s\""), *OutExtractedFilename); // Append the arguments (if any). if (EndPathnamePos < InOutPythonCommand.Command.Len()) { OutExtractedCommand += InOutPythonCommand.Command.Mid(EndPathnamePos); } return true; // Pathname, command and argument were successfully parsed. };
890       Объявляет — FString ExtractedFilename;
891       Объявляет — FString ExtractedCommand;
893       Если (TryExtractPathnameAndCommand(ExtractedFilename, ExtractedCommand))
895         Возвращает RunFile(*ExtractedFilename, *ExtractedCommand, InOutPythonCommand)
897       Иначе
899         Возвращает RunString(InOutPythonCommand)
902     Иначе
904       Возвращает RunString(InOutPythonCommand)
```

<a id="sym-317333"></a>

## FPythonScriptPlugin::ExecPythonCommandEx::__anon05279d1e0202

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 827 · function

```
bool FPythonScriptPlugin::ExecPythonCommandEx::__anon05279d1e0202(FString& OutExtractedFilename, FString& OutExtractedCommand)
```

Лямбда AST · строки 827–888

```
826 Захват лямбды — [&InOutPythonCommand]
828 Объявляет — const TCHAR* PyFileExtension = TEXT(".py");
829 Объявляет — int32 Pos = UE::String::FindFirst(InOutPythonCommand.Command, PyFileExtension);
830 Если (Pos == INDEX_NONE)
832   Возвращает false
835 Объявляет — int32 EndPathnamePos = Pos + FCString::Strlen(PyFileExtension);
836 Записывает в OutExtractedFilename значение InOutPythonCommand.Command.Left(EndPathnamePos)
837 Объявляет — bool bCommandQuoted = false;
840 Если (OutExtractedFilename.StartsWith(TEXT("\"")))
842   Вызывает OutExtractedFilename.RemoveAt(0)
843   Записывает в bCommandQuoted значение true
847 Если (bCommandQuoted)
849   Если (EndPathnamePos == InOutPythonCommand.Command.Len())
851     Возвращает false
855   Цикл — for (int32 CurrPos = EndPathnamePos; CurrPos < InOutPythonCommand.Command.Len(); ++CurrPos)
857     Если (InOutPythonCommand.Command[CurrPos] == TEXT('\"'))
859       Записывает в EndPathnamePos значение CurrPos + 1
860       Выходит из ближайшего цикла или switch — break;
862     Иначе
862       Если (FChar::IsWhitespace(InOutPythonCommand.Command[CurrPos]))
864         Переходит к следующей итерации — continue;
866       Иначе
868         Возвращает false
873 Иначе
873   Если (EndPathnamePos < InOutPythonCommand.Command.Len() && !FChar::IsWhitespace(InOutPythonCommand.Command[EndPathnamePos]))
875     Возвращает false
879 Записывает в OutExtractedCommand значение FString::Printf(TEXT("\"%s\""), *OutExtractedFilename)
882 Если (EndPathnamePos < InOutPythonCommand.Command.Len())
884   Обновляет OutExtractedCommand операцией += с InOutPythonCommand.Command.Mid(EndPathnamePos)
887 Возвращает true
```

<a id="sym-317334"></a>

## FPythonScriptPlugin::GetInterpreterExecutablePath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 909 · function

```
FString FPythonScriptPlugin::GetInterpreterExecutablePath() const
```

AST · строки 909–916

```
911 Ветка препроцессора — #if WITH_PYTHON
912   Возвращает PyUtil::GetInterpreterExecutablePath()
913   Ветка препроцессора — #else // WITH_PYTHON
914     Возвращает FString()
```

<a id="sym-317335"></a>

## FPythonScriptPlugin::OnPythonConfigured

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 918 · function

```
FSimpleMulticastDelegate & FPythonScriptPlugin::OnPythonConfigured()
```

Границы Ctags · строки 918–921

```
920 Возвращает OnPythonConfiguredDelegate
```

<a id="sym-317336"></a>

## FPythonScriptPlugin::OnPythonInitialized

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 923 · function

```
FSimpleMulticastDelegate & FPythonScriptPlugin::OnPythonInitialized()
```

Границы Ctags · строки 923–926

```
925 Возвращает OnPythonInitializedDelegate
```

<a id="sym-317337"></a>

## FPythonScriptPlugin::OnPythonShutdown

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 928 · function

```
FSimpleMulticastDelegate & FPythonScriptPlugin::OnPythonShutdown()
```

Границы Ctags · строки 928–931

```
930 Возвращает OnPythonShutdownDelegate
```

<a id="sym-317338"></a>

## FPythonScriptPlugin::StartupModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 933 · function

```
void FPythonScriptPlugin::StartupModule()
```

AST · строки 933–944

```
935 Ветка препроцессора — #if WITH_EDITOR
936   Вызывает FEditorPythonExecuter::OnStartupModule()
939 Ветка препроцессора — #if WITH_PYTHON
940   Вызывает LLM_SCOPE_BYNAME(TEXT("PythonScriptPlugin"))
942   Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FPythonScriptPlugin::OnPostEngineInit)
```

<a id="sym-317339"></a>

## FPythonScriptPlugin::OnPostEngineInit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 947 · function

```
void FPythonScriptPlugin::OnPostEngineInit()
```

AST · строки 947–987

```
949 Записывает в TickOnceHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this](float DeltaTime) { bHasTicked = true; return false; }))
955 Ветка препроцессора — #if WITH_EDITOR
957   Если (UToolMenus::IsToolMenuUIEnabled())
959     Объявляет — static const FName MenuName = "OutputLog.ConsoleInputBox.CmdExecMenu";
960     Если (UToolMenu* Menu = UToolMenus::Get()->ExtendMenu(MenuName))
962       Вызывает Menu->AddDynamicSection("DynamicPythonInit", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { FPythonScriptPlugin* This = FPythonScriptPlugin::Get(); if (This->IsPythonConfigured() && !This->IsPythonAvailable()) { FToolMenuSection& Section = InMenu->AddSection("PythonInit"); Section.AddMenuEntry( "EnablePython", LOCTEXT("Menu.EnablePython.Label", "Enable Python"), LOCTEXT("Menu.EnablePython.ToolTip", "Enable Python for the current editor session.\nTo enable Python permanently, see 'Editor Preferences -> Python -> Enable Python Override'."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([This] { This->ForceEnablePythonAtRuntime(); }), FCanExecuteAction::CreateLambda([] { return true; }) ), EUserInterfaceActionType::Button ); } }))
986 Вызывает ConfigureAndInitializePython()
```

<a id="sym-317340"></a>

## FPythonScriptPlugin::OnPostEngineInit::__anon05279d1e0302

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 950 · function

```
FPythonScriptPlugin::OnPostEngineInit::__anon05279d1e0302(float DeltaTime)
```

Лямбда AST · строки 950–953

```
949 Захват лямбды — [this]
951 Записывает в bHasTicked значение true
952 Возвращает false
```

<a id="sym-317341"></a>

## FPythonScriptPlugin::OnPostEngineInit::__anon05279d1e0402

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 963 · function

```
FPythonScriptPlugin::OnPostEngineInit::__anon05279d1e0402(UToolMenu* InMenu)
```

Лямбда AST · строки 963–981

```
962 Захват лямбды — []
964 Объявляет — FPythonScriptPlugin* This = FPythonScriptPlugin::Get();
966 Если (This->IsPythonConfigured() && !This->IsPythonAvailable())
968   Объявляет — FToolMenuSection& Section = InMenu->AddSection("PythonInit");
969   Вызывает Section.AddMenuEntry( "EnablePython", LOCTEXT("Menu.EnablePython.Label", "Enable Python"), LOCTEXT("Menu.EnablePython.ToolTip", "Enable Python for the current editor session.\nTo enable Python permanently, see 'Editor Preferences -> Python -> Enable Python Override'."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([This] { This->ForceEnablePythonAtRuntime(); }), FCanExecuteAction::CreateLambda([] { return true; }) ), EUserInterfaceActionType::Button )
```

<a id="sym-317342"></a>

## FPythonScriptPlugin::OnPostEngineInit::__anon05279d1e0402::__anon05279d1e0502

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 975 · function

```
FPythonScriptPlugin::OnPostEngineInit::__anon05279d1e0402::__anon05279d1e0502
```

Лямбда AST · строки 975–975

```
975 Захват лямбды — [This]
975 Вызывает This->ForceEnablePythonAtRuntime()
```

<a id="sym-317343"></a>

## FPythonScriptPlugin::OnPostEngineInit::__anon05279d1e0402::__anon05279d1e0602

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 976 · function

```
FPythonScriptPlugin::OnPostEngineInit::__anon05279d1e0402::__anon05279d1e0602
```

Лямбда AST · строки 976–976

```
976 Захват лямбды — []
976 Возвращает true
```

<a id="sym-317344"></a>

## FPythonScriptPlugin::ConfigureAndInitializePython

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 989 · function

```
void FPythonScriptPlugin::ConfigureAndInitializePython()
```

AST с фрагментами · строки 989–1042

```
991 Вызывает LLM_SCOPE_BYNAME(TEXT("PythonScriptPlugin"))
995 Записывает в bIsEnabled значение bIsForceEnabledAtRuntime || UE::Python::Private::IsPythonEnabled()
997 Записывает в bIsConfigured значение true
998 Вызывает OnPythonConfiguredDelegate.Broadcast()
999 Вызывает OnPythonConfiguredDelegate.Clear()
1001 Если (UE::Python::Private::bIsPythonLifeCycleDynamic && !bIsForceEnabledAtRuntime)
1003   Завершает вызов без значения
1006 Если (!IsPythonAvailable())
1008   Завершает вызов без значения
1011 Если (!InitializePython())
1013   Записывает в bIsEnabled значение false
1014   Вызывает UE_LOGF(LogPython, Error, "Python could not be initialized and was disabled.")
1015   Если (!FApp::IsUnattended() && !IsRunningCommandlet() && !GIsRunningUnattendedScript)
1017     Вызывает FDelayedAutoRegisterHelper(EDelayedRegisterRunPhase::EndOfEngineInit, &UE::Python::Private::ShowPythonDisabledNotification)
1019   Завершает вызов без значения
1022 Вызывает IModularFeatures::Get().RegisterModularFeature(IConsoleCommandExecutor::ModularFeatureName(), &CmdExec)
1023 Вызывает IModularFeatures::Get().RegisterModularFeature(IConsoleCommandExecutor::ModularFeatureName(), &CmdREPLExec)
1025 Вызывает check(!RemoteExecution)
1026 Записывает в RemoteExecution значение MakeUnique<FPythonScriptRemoteExecution>(this)
1028 Вызывает FCoreDelegates::OnPreExit.AddRaw(this, &FPythonScriptPlugin::ShutdownPython)
1030 Ветка препроцессора — #if WITH_EDITOR
1031   Вызывает FPythonScriptPluginEditorStyle::Get()
1032   Если (UToolMenus::IsToolMenuUIEnabled())
1034     Записывает в CmdMenu значение MakeUnique<FPythonCommandMenuImpl>()
1035     Вызывает CmdMenu->OnStartupMenu()
1037     Вызывает UToolMenus::Get()->RegisterStringCommandHandler("Python", FToolMenuExecuteString::CreateLambda([this](const FString& InString, const FToolMenuContext& InContext) { ExecPythonCommand(*InString); }))
```

<a id="sym-317345"></a>

## FPythonScriptPlugin::ConfigureAndInitializePython::__anon05279d1e0702

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 1037 · function

```
FPythonScriptPlugin::ConfigureAndInitializePython::__anon05279d1e0702(const FString& InString, const FToolMenuContext& InContext)
```

Лямбда AST · строки 1037–1039

```
1037 Захват лямбды — [this]
1038 Вызывает ExecPythonCommand(*InString)
```

<a id="sym-317346"></a>

## FPythonScriptPlugin::ShutdownModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 1046 · function

```
void FPythonScriptPlugin::ShutdownModule()
```

AST · строки 1046–1056

```
1048 Ветка препроцессора — #if WITH_EDITOR
1049   Вызывает FEditorPythonExecuter::OnShutdownModule()
1050   Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
1053 Ветка препроцессора — #if WITH_PYTHON
1054   Вызывает ShutdownPython()
```

<a id="sym-317347"></a>

## FPythonScriptPlugin::Exec_Runtime

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 1058 · function

```
bool FPythonScriptPlugin::Exec_Runtime(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1058–1075

```
1060 Ветка препроцессора — #if WITH_PYTHON
1061   Если (FParse::Command(&Cmd, TEXT("PY")))
1063     Если (IsPythonInitialized())
1065       Вызывает ExecPythonCommand(Cmd)
1067     Иначе
1069       Вызывает DeferredCommands.Add(Cmd)
1071     Возвращает true
1074 Возвращает false
```

<a id="sym-317348"></a>

## FPythonScriptPlugin::PreChange

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 1077 · function

```
void FPythonScriptPlugin::PreChange(const UUserDefinedEnum * Enum,FEnumEditorUtils::EEnumEditorChangeInfo Info)
```

AST · строки 1077–1079

```
1078 Пустое тело функции.
```

<a id="sym-317349"></a>

## FPythonScriptPlugin::PostChange

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 1081 · function

```
void FPythonScriptPlugin::PostChange(const UUserDefinedEnum * Enum,FEnumEditorUtils::EEnumEditorChangeInfo Info)
```

AST · строки 1081–1086

```
1083 Ветка препроцессора — #if WITH_PYTHON
1084   Вызывает OnAssetUpdated(Enum)
```

<a id="sym-317350"></a>

## FPythonScriptPlugin::AddStartupScriptAllowPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 1088 · function

```
void FPythonScriptPlugin::AddStartupScriptAllowPath(const FName Owner,const FString & Path)
```

Передаёт управление StartupScriptAllowedPaths.AddAllowListItem с аргументами Owner, Path. Сам вызов записан как отдельная инструкция.

AST · строки 1088–1091

```
1090 Вызывает StartupScriptAllowedPaths.AddAllowListItem(Owner, Path)
```

<a id="sym-317351"></a>

## FPythonScriptPlugin::RemoveStartupScriptAllowPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 1093 · function

```
void FPythonScriptPlugin::RemoveStartupScriptAllowPath(const FName Owner)
```

Передаёт управление StartupScriptAllowedPaths.UnregisterOwner с аргументами Owner. Сам вызов записан как отдельная инструкция.

AST · строки 1093–1096

```
1095 Вызывает StartupScriptAllowedPaths.UnregisterOwner(Owner)
```

<a id="sym-317352"></a>

## FPythonScriptPlugin::InitializePython

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 1100 · function

```
bool FPythonScriptPlugin::InitializePython()
```

AST с фрагментами · строки 1100–1453

```
1102 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPythonScriptPlugin::InitializePython)
1104 Записывает в bIsInterpreterInitialized значение true
1106 Объявляет — FScopedSlowTask SlowTask(1, LOCTEXT("InitializingPython", "Initializing Python..."));
1107 Записывает в SlowTask.Visibility значение ESlowTaskVisibility::Important
1108 Вызывает SlowTask.MakeDialog()
1110 Объявляет — const UPythonScriptPluginSettings* PythonPluginSettings = GetDefault<UPythonScriptPluginSettings>();
1113 Вызывает FPlatformMisc::SetEnvironmentVar(TEXT("PYTHONEXECUTABLE"),TEXT(""))
1117 Объявляет — FString ProgramName = FPlatformProcess::GetCurrentWorkingDirectory() / FPlatformProcess::ExecutableName(false);
1118 Вызывает FPaths::NormalizeFilename(ProgramName)
1119 Записывает в PyProgramName значение PyUtil::TCHARToPyApiBuffer(*ProgramName)
1125 Объявляет — FString PythonDir = UTF8_TO_TCHAR(UE_PYTHON_DIR);
1126 Вызывает PythonDir.ReplaceInline(TEXT("{ENGINE_DIR}"), *FPaths::EngineDir(), ESearchCase::CaseSensitive)
1127 Вызывает FPaths::NormalizeDirectoryName(PythonDir)
1128 Вызывает FPaths::RemoveDuplicateSlashes(PythonDir)
1129 Записывает в PyHomePath значение PyUtil::TCHARToPyApiBuffer(*PythonDir)
1134 Операция — static_assert(PY_MAJOR_VERSION >= 3, "Unreal Engine Python integration doesn't support versions prior to Python 3.x");
1135 Вызывает UE_LOGF(LogPython, Log, "Using Python %d.%d.%d", PY_MAJOR_VERSION, PY_MINOR_VERSION, PY_MICRO_VERSION)
1137 Объявляет — FScopedEncodingGuard EncodingGuard;
1140 Объявляет — int IsolatedInterpreterFlag = PythonPluginSettings->bIsolateInterpreterEnvironment ? 1 : 0;
1142 Ветка препроцессора — #if PY_MAJOR_VERSION >= 3 && PY_MINOR_VERSION >= 11
1144   Объявляет — PyPreConfig PreConfig;
1145   Вызывает PyPreConfig_InitIsolatedConfig(&PreConfig)
1147   Записывает в PreConfig.parse_argv значение 0
1148   Записывает в PreConfig.utf8_mode значение 1
1149   Записывает в PreConfig.isolated значение IsolatedInterpreterFlag
1150   Записывает в PreConfig.use_environment значение !IsolatedInterpreterFlag
1152   Если (PyStatus Status = Py_PreInitialize(&PreConfig); !ensure(!PyStatus_Exception(Status)))
1155     Вызывает PyUtil::LogPythonError()
1156     Вызывает UE_LOGF(LogPython, Error, "Py_PreInitialize failed! Error: '%s'. Python will be disabled.", Status.err_msg)
1157     Возвращает false
1161   Вызывает PyConfig_InitIsolatedConfig(&ModulePyConfig)
1162   Записывает в ModulePyConfig.use_environment значение !IsolatedInterpreterFlag
1163   Ветка препроцессора — #else
1164     Записывает в Py_IgnoreEnvironmentFlag значение IsolatedInterpreterFlag
1167 Ветка препроцессора — #if PY_MAJOR_VERSION >= 3 && PY_MINOR_VERSION >= 11
1168   Записывает в ModulePyConfig.isolated значение IsolatedInterpreterFlag
1169   Записывает в ModulePyConfig.stdio_encoding значение Utf8String.GetData()
1170   Ветка препроцессора — #elif PY_MAJOR_VERSION >= 3 && PY_MINOR_VERSION >= 4
1171     Записывает в Py_IsolatedFlag значение IsolatedInterpreterFlag
1172     Вызывает Py_SetStandardStreamEncoding("utf-8", nullptr)
1175 Ветка препроцессора — #if PY_MAJOR_VERSION >= 3 && PY_MINOR_VERSION >= 11
1176   Записывает в ModulePyConfig.program_name значение PyProgramName.GetData()
1177   Записывает в ModulePyConfig.home значение PyHomePath.GetData()
1178   Записывает в ModulePyConfig.install_signal_handlers значение 0
1179   Записывает в ModulePyConfig.safe_path значение 0
1181   Если (PyStatus Status = Py_InitializeFromConfig(&ModulePyConfig); !ensure(!PyStatus_Exception(Status)))
1184     Вызывает PyUtil::LogPythonError()
1185     Вызывает UE_LOGF(LogPython, Error, "Py_InitializeFromConfig failed! Error: '%s'. Python will be disabled.", Status.err_msg)
1186     Возвращает false
1188   Ветка препроцессора — #else
1189     Вызывает Py_SetProgramName(PyProgramName.GetData())
1190     Вызывает Py_SetPythonHome(PyHomePath.GetData())
1191     Вызывает Py_InitializeEx(0)
1194 Ветка препроцессора — #if PY_MAJOR_VERSION >= 3 && PY_MINOR_VERSION < 7
1199   Если (!PyEval_ThreadsInitialized())
1201     Вызывает PyEval_InitThreads()
1208 Ветка препроцессора — #if PY_MAJOR_VERSION >=3 && PY_MINOR_VERSION >= 11
1210   Объявляет — FPyObjectPtr PyArgvList = UE::Python::Private::MakeEmptyArgvList();
1211   Если (!ensure(PySys_SetObject("argv", PyArgvList.Get()) == 0))
1213     Вызывает PyUtil::LogPythonError()
1214     Вызывает UE_LOGF(LogPython, Error, "PySys_SetObject(\"argv\") failed! Python will be disabled.")
1215     Возвращает false
1217   Ветка препроцессора — #else
1218     Вызывает PySys_SetArgvEx(1, UE::Python::Private::NullPyArgPtrs, 0)
1222 Если (IsDeveloperModeEnabled())
1224   Вызывает PyUtil::EnableDeveloperWarnings()
1225   Вызывает ensure(!PyUtil::LogPythonError())
1229 Вызывает PyGenUtil::SetTypeHintingMode(GetTypeHintingMode())
1232 Если (!ensure(InitializePyMethodWithClosure()))
1234   Возвращает false
1238 Если (!ensure(InitializePyConstant()))
1240   Возвращает false
1244 Вызывает ensure(!PyUtil::LogPythonError())
1246 Объявляет — PyObject* PyMainModule = PyImport_AddModule("__main__");
1247 Если (!ensure(PyMainModule))
1249   Вызывает PyUtil::LogPythonError()
1250   Вызывает UE_LOGF(LogPython, Error, "Failed to initialize '__main__'! This typically means the Python SDK is missing or could not be loaded")
1251   Возвращает false
1253 Записывает в PyDefaultGlobalDict значение FPyObjectPtr::NewReference(PyModule_GetDict(PyMainModule))
1254 Записывает в PyDefaultLocalDict значение PyDefaultGlobalDict
1256 Записывает в PyConsoleGlobalDict значение FPyObjectPtr::StealReference(PyDict_Copy(PyDefaultGlobalDict))
1257 Записывает в PyConsoleLocalDict значение PyConsoleGlobalDict
1259 Ветка препроцессора — #if WITH_EDITOR
1260   Вызывает FEditorSupportDelegates::PrepareToCleanseEditorObject.AddRaw(this, &FPythonScriptPlugin::OnPrepareToCleanseEditorObject)
1261   Вызывает FEditorDelegates::PrePIEEnded.AddRaw(this, &FPythonScriptPlugin::OnPIEEnd)
1267 Вызывает PyUtil::AddSystemPath(FPaths::ConvertRelativePathToFull(FPlatformProcess::UserDir() / FApp::GetEpicProductIdentifier() / TEXT("Python")))
1269 Объявляет — TArray<FString> RootPaths;
1270 Вызывает FPackageName::QueryRootContentPaths(RootPaths)
1271 Перебор — for (const FString& RootPath : RootPaths)
1273   Объявляет — const FString RootFilesystemPath = FPackageName::LongPackageNameToFilename(RootPath);
1274   Вызывает RegisterModulePaths(RootFilesystemPath)
1277 Перебор — for (const FDirectoryPath& AdditionalPath : PythonPluginSettings->AdditionalPaths)
1279   Вызывает PyUtil::AddSystemPath(FPaths::ConvertRelativePathToFull(AdditionalPath.Path))
1282 Объявляет — TArray<FString> SystemEnvPaths;
1283 Вызывает FPlatformMisc::GetEnvironmentVariable(TEXT("UE_PYTHONPATH")).ParseIntoArray(SystemEnvPaths, FPlatformMisc::GetPathVarDelimiter())
1284 Перебор — for (const FString& SystemEnvPath : SystemEnvPaths)
1286   Вызывает PyUtil::AddSystemPath(SystemEnvPath)
1289 Вызывает FPackageName::OnContentPathMounted().AddRaw(this, &FPythonScriptPlugin::OnContentPathMounted)
1290 Вызывает FPackageName::OnContentPathDismounted().AddRaw(this, &FPythonScriptPlugin::OnContentPathDismounted)
1291 Вызывает FCoreUObjectDelegates::OnPackageReloaded.AddRaw(this, &FPythonScriptPlugin::OnAssetReload)
1293 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
1294 Вызывает AssetRegistryModule.Get().OnAssetRenamed().AddRaw(this, &FPythonScriptPlugin::OnAssetRenamed)
1295 Вызывает AssetRegistryModule.Get().OnAssetRemoved().AddRaw(this, &FPythonScriptPlugin::OnAssetRemoved)
1301 Записывает в PyUnrealModule значение FPyObjectPtr::NewReference(PyImport_AddModule("unreal"))
1304 Вызывает PyDict_SetItemString(PyConsoleGlobalDict, "unreal", PyUnrealModule)
1307 Вызывает PyCore::InitializeModule()
1308 Вызывает ImportUnrealModule(TEXT("core"))
1311 Вызывает PySlate::InitializeModule()
1312 Вызывает ImportUnrealModule(TEXT("slate"))
1315 Вызывает PyEngine::InitializeModule()
1316 Вызывает ImportUnrealModule(TEXT("engine"))
1318 Ветка препроцессора — #if WITH_EDITOR
1320   Вызывает PyEditor::InitializeModule()
1321   Вызывает ImportUnrealModule(TEXT("editor"))
1324 Вызывает FPyWrapperTypeRegistry::Get().OnModuleDirtied().AddRaw(this, &FPythonScriptPlugin::OnModuleDirtied)
1325 Вызывает FModuleManager::Get().OnModulesChanged().AddRaw(this, &FPythonScriptPlugin::OnModulesChanged)
1328 Объявляет — UE::Tasks::FTask PipTask;
1330 Если (!UE::Python::Private::bIsPythonInRestrictiveMode)
1332   Ветка препроцессора — #if WITH_EDITOR
1333     Объявляет — IPipInstall& PipInstaller = IPipInstall::Get();
1334     Записывает в PipTask значение UE::Tasks::Launch( TEXT("PipInstallAsync"), [&PipInstaller]() { // Init PipInstall task PipInstaller.InitPipInstall(); } )
1343     Фрагмент с неоднозначным синтаксисом — }
1347   Объявляет — const bool bAllowMultithreadedGeneration = true;
1350   Вызывает FPyWrapperTypeRegistry::Get().GenerateWrappedTypes(bAllowMultithreadedGeneration)
1352   Ветка препроцессора — #if WITH_EDITOR
1354     Если (!UE::Python::Private::bIsPythonInRestrictiveMode)
1356       Вызывает PipTask.Wait()
1358       Объявляет — IPipInstall& PipInstaller = IPipInstall::Get();
1360       Вызывает PipInstaller.RegisterPipSitePackagesPath()
1363       Объявляет — bool bPipInstallOnInit = GetDefault<UPythonScriptPluginSettings>()->bRunPipInstallOnStartup;
1364       Объявляет — bool bCmdLineForceInstall = FParse::Param(FCommandLine::Get(), TEXT("ForcePipInstallOnInit"));
1365       Объявляет — bool bForceInstall = bPipInstallOnInit || bCmdLineForceInstall;
1366       Объявляет — const int32 NumPkgs = PipInstaller.GetNumPackagesToInstall();
1367       Если (bForceInstall && NumPkgs > 0)
1370         Вызывает PipInstallLauncher::StartSync(PipInstaller)
1376   Записывает в TickHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this](float DeltaTime) { QUICK_SCOPE_CYCLE_COUNTER(STAT_FPythonScriptPlugin_Tick); Tick(DeltaTime); return true; }))
1383   Если (IsRunningCommandlet())
1388     Вызывает FCoreDelegates::OnCommandletPreMain.AddLambda([this](){ RunStartupScripts(); })
1396 Записывает в PyMainThreadState значение PyEval_SaveThread()
1399 Вызывает FCoreUObjectDelegates::GetPreGarbageCollectDelegate().AddRaw(this, &FPythonScriptPlugin::OnPreGarbageCollect)
1401 Ветка препроцессора — #if WITH_EDITOR
1403   Если (GIsEditor && !IsRunningCommandlet() && GetDefault<UPythonScriptPluginUserSettings>()->bEnableContentBrowserIntegration)
1405     Объявляет — ContentBrowserFileData::FFileConfigData PythonFileConfig;
1407     Объявляет — auto PyItemPreview = [this](const FName InFilePath, const FString& InFilename) { ExecPythonCommand(*InFilename); return true; };
1413     Объявляет — ContentBrowserFileData::FDirectoryActions PyDirectoryActions;
1414     Вызывает PyDirectoryActions.PassesFilter.BindStatic(&ContentBrowserFileData::FDefaultFileActions::ItemPassesFilter, false)
1415     Вызывает PyDirectoryActions.GetAttribute.BindStatic(&ContentBrowserFileData::FDefaultFileActions::GetItemAttribute)
1416     Вызывает PythonFileConfig.SetDirectoryActions(PyDirectoryActions)
1418     Объявляет — ContentBrowserFileData::FFileActions PyFileActions;
1419     Записывает в PyFileActions.TypeExtension значение TEXT("py")
1420     Записывает в PyFileActions.TypeName значение FTopLevelAssetPath(TEXT("/Script/Python.Python"))
1421     Записывает в PyFileActions.TypeDisplayName значение LOCTEXT("PythonTypeName", "Python")
1422     Записывает в PyFileActions.TypeShortDescription значение LOCTEXT("PythonTypeShortDescription", "Python Script")
1423     Записывает в PyFileActions.TypeFullDescription значение LOCTEXT("PythonTypeFullDescription", "A file used to script the editor using Python")
1424     Записывает в PyFileActions.DefaultNewFileName значение TEXT("new_python_script")
1425     Записывает в PyFileActions.TypeColor значение FColor(255, 156, 0)
1426     Вызывает PyFileActions.PassesFilter.BindStatic(&ContentBrowserFileData::FDefaultFileActions::ItemPassesFilter, true)
1427     Вызывает PyFileActions.GetAttribute.BindStatic(&ContentBrowserFileData::FDefaultFileActions::GetItemAttribute)
1428     Вызывает PyFileActions.Preview.BindLambda(PyItemPreview)
1429     Вызывает PythonFileConfig.RegisterFileActions(PyFileActions)
1432     Вызывает PythonFileDataSource.Reset(NewObject<UContentBrowserFileDataSource>(GetTransientPackage(), "PythonData"))
1433     Вызывает PythonFileDataSource->Initialize(PythonFileConfig)
1435     Объявляет — TArray<FString> RootPaths;
1436     Вызывает FPackageName::QueryRootContentPaths(RootPaths)
1437     Перебор — for (const FString& RootPath : RootPaths)
1439       Объявляет — const FString RootFilesystemPath = FPackageName::LongPackageNameToFilename(RootPath);
1440       Вызывает PythonFileDataSource->AddFileMount(*(RootPath / TEXT("Python")), RootFilesystemPath / TEXT("Python"))
1444     Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
1445     Если (UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("ContentBrowser.ItemContextMenu.PythonData"))
1447       Вызывает Menu->AddDynamicSection(TEXT("DynamicSection_PythonScriptPlugin"), FNewToolMenuDelegate::CreateRaw(this, &FPythonScriptPlugin::PopulatePythonFileContextMenu))
1452 Возвращает true
```

<a id="sym-317353"></a>

## FPythonScriptPlugin::InitializePython::__anon05279d1e0802

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 1338 · function

```
FPythonScriptPlugin::InitializePython::__anon05279d1e0802()
```

Лямбда AST · строки 1338–1341

```
1337 Захват лямбды — [&PipInstaller]
1340 Вызывает PipInstaller.InitPipInstall()
```

<a id="sym-317354"></a>

## FPythonScriptPlugin::InitializePython::__anon05279d1e0902

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 1377 · function

```
FPythonScriptPlugin::InitializePython::__anon05279d1e0902(float DeltaTime)
```

Лямбда AST · строки 1377–1381

```
1376 Захват лямбды — [this]
1378 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FPythonScriptPlugin_Tick)
1379 Вызывает Tick(DeltaTime)
1380 Возвращает true
```

<a id="sym-317355"></a>

## FPythonScriptPlugin::InitializePython::__anon05279d1e0a02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 1388 · function

```
FPythonScriptPlugin::InitializePython::__anon05279d1e0a02()
```

Лямбда AST · строки 1388–1390

```
1388 Захват лямбды — [this]
1389 Вызывает RunStartupScripts()
```

<a id="sym-317356"></a>

## FPythonScriptPlugin::InitializePython::__anon05279d1e0b02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 1408 · function

```
FPythonScriptPlugin::InitializePython::__anon05279d1e0b02(const FName InFilePath, const FString& InFilename)
```

Лямбда AST · строки 1408–1411

```
1407 Захват лямбды — [this]
1409 Вызывает ExecPythonCommand(*InFilename)
1410 Возвращает true
```

<a id="sym-317357"></a>

## FPythonScriptPlugin::ShutdownPython

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 1455 · function

```
void FPythonScriptPlugin::ShutdownPython()
```

AST · строки 1455–1565

```
1457 Если (!bIsInterpreterInitialized)
1459   Завершает вызов без значения
1462 Вызывает FCoreDelegates::OnPreExit.RemoveAll(this)
1464 Вызывает RemoteExecution.Reset()
1466 Ветка препроцессора — #if WITH_EDITOR
1467   Если (CmdMenu)
1469     Вызывает CmdMenu->OnShutdownMenu()
1470     Вызывает CmdMenu.Reset()
1473   Если (UToolMenus* ToolMenus = UToolMenus::TryGet())
1475     Вызывает ToolMenus->UnregisterStringCommandHandler("Python")
1479 Вызывает IModularFeatures::Get().UnregisterModularFeature(IConsoleCommandExecutor::ModularFeatureName(), &CmdExec)
1480 Вызывает IModularFeatures::Get().UnregisterModularFeature(IConsoleCommandExecutor::ModularFeatureName(), &CmdREPLExec)
1483 Если (PyMainThreadState)
1486   Вызывает PyEval_RestoreThread(PyMainThreadState)
1487   Записывает в PyMainThreadState значение nullptr
1490 Ветка препроцессора — #if WITH_EDITOR
1492   Вызывает UToolMenus::UnregisterOwner(this)
1493   Вызывает PythonFileDataSource.Reset()
1497 Вызывает OnPythonShutdownDelegate.Broadcast()
1498 Вызывает OnPythonShutdownDelegate.Clear()
1500 Вызывает FCoreUObjectDelegates::GetPreGarbageCollectDelegate().RemoveAll(this)
1502 Вызывает FTSTicker::RemoveTicker(TickHandle)
1503 Вызывает FTSTicker::RemoveTicker(TickOnceHandle)
1504 Если (ModuleDelayedHandle.IsValid())
1506   Вызывает FTSTicker::RemoveTicker(ModuleDelayedHandle)
1509 Вызывает FPyWrapperTypeRegistry::Get().OnModuleDirtied().RemoveAll(this)
1510 Вызывает FModuleManager::Get().OnModulesChanged().RemoveAll(this)
1512 Вызывает FPackageName::OnContentPathMounted().RemoveAll(this)
1513 Вызывает FPackageName::OnContentPathDismounted().RemoveAll(this)
1514 Вызывает FCoreUObjectDelegates::OnPackageReloaded.RemoveAll(this)
1516 Если (FAssetRegistryModule* AssetRegistryModule = FModuleManager::GetModulePtr<FAssetRegistryModule>("AssetRegistry"))
1518   Объявляет — IAssetRegistry* AssetRegistry = AssetRegistryModule->TryGet();
1519   Если (AssetRegistry)
1521     Вызывает AssetRegistry->OnAssetRenamed().RemoveAll(this)
1522     Вызывает AssetRegistry->OnAssetRemoved().RemoveAll(this)
1526 Ветка препроцессора — #if WITH_EDITOR
1527   Вызывает FEditorSupportDelegates::PrepareToCleanseEditorObject.RemoveAll(this)
1528   Вызывает FEditorDelegates::PrePIEEnded.RemoveAll(this)
1531 Ветка препроцессора — #if WITH_EDITOR
1532   Вызывает PyEditor::ShutdownModule()
1534 Вызывает PyEngine::ShutdownModule()
1535 Вызывает PySlate::ShutdownModule()
1536 Вызывает PyCore::ShutdownModule()
1538 Вызывает PyUnrealModule.Reset()
1539 Вызывает PyDefaultGlobalDict.Reset()
1540 Вызывает PyDefaultLocalDict.Reset()
1546 Вызывает PyConsoleGlobalDict.Release()
1547 Вызывает PyConsoleLocalDict.Release()
1549 Вызывает ShutdownPyMethodWithClosure()
1551 Если (Py_IsInitialized())
1553   Вызывает Py_Finalize()
1556 Вызывает ShutdownPyWrappers()
1557 Вызывает FPyReferenceCollector::Get().Shutdown()
1558 Вызывает FPyReferenceCollector::Get().PurgeUnrealGeneratedTypes()
1560 Записывает в bIsInterpreterInitialized значение false
1561 Записывает в bIsFullyInitialized значение false
1562 Записывает в bIsForceEnabledAtRuntime значение false
1563 Записывает в bHasTicked значение false
1564 Записывает в bIsEnabled значение false
```

<a id="sym-317358"></a>

## FPythonScriptPlugin::RequestStubCodeGeneration

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 1567 · function

```
void FPythonScriptPlugin::RequestStubCodeGeneration()
```

AST · строки 1567–1601

```
1570 Если (!bIsFullyInitialized)
1572   Завершает вызов без значения
1576 Объявляет — static const float Delay = 2.0f;
1579 Если (ModuleDelayedHandle.IsValid())
1581   Вызывает FTSTicker::RemoveTicker(ModuleDelayedHandle)
1582   Вызывает ModuleDelayedHandle.Reset()
1586 Записывает в ModuleDelayedHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda( [this](float DeltaTime) { QUICK_SCOPE_CYCLE_COUNTER(STAT_FPythonScriptPlugin_ModuleDelayed); // Once ticked, the delegate will be removed so reset the handle to indicate that it isn't set.
			ModuleDelayedHandle.Reset();

			// Call the event now that the delay has passed.
			GenerateStubCode();

			// Don't reschedule to run again. return false; }), Delay)
```

<a id="sym-317359"></a>

## FPythonScriptPlugin::RequestStubCodeGeneration::__anon05279d1e0c02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 1588 · function

```
FPythonScriptPlugin::RequestStubCodeGeneration::__anon05279d1e0c02(float DeltaTime)
```

Лямбда AST · строки 1588–1599

```
1587 Захват лямбды — [this]
1589 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FPythonScriptPlugin_ModuleDelayed)
1592 Вызывает ModuleDelayedHandle.Reset()
1595 Вызывает GenerateStubCode()
1598 Возвращает false
```

<a id="sym-317360"></a>

## FPythonScriptPlugin::GenerateStubCode

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 1603 · function

```
void FPythonScriptPlugin::GenerateStubCode()
```

AST с фрагментами · строки 1603–1612

```
1605 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPythonScriptPlugin::GenerateStubCode)
1607 Если (IsDeveloperModeEnabled() && GIsEditor && !IsRunningCommandlet())
1610   Вызывает FPyWrapperTypeRegistry::Get().GenerateStubCodeForWrappedTypes()
```

<a id="sym-317361"></a>

## FPythonScriptPlugin::RunStartupScripts

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 1614 · function

```
void FPythonScriptPlugin::RunStartupScripts()
```

AST с фрагментами · строки 1614–1732

```
1616 Если (bIsFullyInitialized || !bIsInterpreterInitialized)
1618   Завершает вызов без значения
1623 Объявляет — TArray<FString> PySysPaths;
1625 Объявляет — FPyScopedGIL GIL;
1626 Записывает в PySysPaths значение PyUtil::GetSystemPaths()
1629 Объявляет — double InitTotalTime = 0.0;
1631 Объявляет — auto RunTimedStartupScript = [this, &InitTotalTime](const FString& StartupScript, const FText& StartupScriptInfoText, const bool bRunAsFile) { FScopedDurationTimeCustomLogger TimeLogger(*StartupScriptInfoText.ToString(), InitTotalTime, [](const TCHAR* Msg) { UE_LOGF(LogPython, Display, "%ls", Msg) }); if (bRunAsFile) { // Execute these files in the "public" scope, as if their contents had been run directly in the console // This allows them to be used to set-up an editor environment for the console FPythonCommandEx InitUnrealPythonCommand; InitUnrealPythonCommand.FileExecutionScope = EPythonFileExecutionScope::Public; RunFile(*StartupScript, *InitUnrealPythonCommand.Command, InitUnrealPythonCommand); } else { ExecPythonCommand(*StartupScript); } };
1649 Объявляет — FPathPermissionList FolderPermissionList;
1650 Вызывает FolderPermissionList.Append(StartupScriptAllowedPaths)
1651 Вызывает FolderPermissionList.Append(IAssetTools::Get().GetFolderPermissionList().Get())
1653 Объявляет — auto FilePathPassPermissionList = [FolderPermissionList](const FString& FilenamePath) -> bool { #if WITH_EDITOR if (!UE::Python::Private::bIsPythonInRestrictiveMode) { return true; } bool bIsPathPermitted = false; FString OutPackagePath; if (FPackageName::TryConvertFilenameToLongPackageName(FilenamePath, OutPackagePath)) { // Writable content folders sort of act as a working user space. bIsPathPermitted = FolderPermissionList.PassesStartsWithFilter(OutPackagePath); } return bIsPathPermitted; #else // WITH_EDITOR return true; #endif };
1678 Объявляет — FScopedSlowTask Progress(PySysPaths.Num() + GetDefault<UPythonScriptPluginSettings>()->StartupScripts.Num(), LOCTEXT("PythonScriptPluginInitScripts", "Running Python start-up scripts..."), true);
1679 Вызывает Progress.MakeDialogDelayed(0.1f)
1680 Перебор — for (const FString& PySysPath : PySysPaths)
1682   Объявляет — const FString PotentialFilePath = PySysPath / TEXT("init_unreal.py");
1683   Если (FilePathPassPermissionList(PotentialFilePath) && FPaths::FileExists(PotentialFilePath))
1685     Объявляет — FText StartupScriptInfoText = FText::Format(LOCTEXT("PythonScriptPluginInitScripts_Running", "Running start-up script {0}..."), FText::FromString(PotentialFilePath));
1686     Вызывает Progress.EnterProgressFrame(1.0f, StartupScriptInfoText)
1687     Вызывает Progress.ForceRefresh()
1689     Вызывает RunTimedStartupScript(PotentialFilePath, StartupScriptInfoText, /*bRunAsFile*/true)
1691   Иначе
1693     Вызывает Progress.EnterProgressFrame()
1697 Перебор — for (const FString& StartupScript : GetDefault<UPythonScriptPluginSettings>()->StartupScripts)
1699   Если (FilePathPassPermissionList(StartupScript))
1701     Объявляет — FText StartupScriptInfoText = FText::Format(LOCTEXT("PythonScriptPluginInitScripts_Running", "Running start-up script {0}..."), FText::FromString(StartupScript));
1702     Вызывает Progress.EnterProgressFrame(1.0f, StartupScriptInfoText)
1704     Вызывает RunTimedStartupScript(StartupScript, StartupScriptInfoText, /*bRunAsFile*/false)
1709 Перебор — for (const FString& DeferredCommand : DeferredCommands)
1711   Вызывает ExecPythonCommand(*DeferredCommand)
1713 Вызывает DeferredCommands.Reset()
1715 Записывает в bIsFullyInitialized значение true
1718 Вызывает OnPythonInitializedDelegate.Broadcast()
1719 Вызывает OnPythonInitializedDelegate.Clear()
1721 Ветка препроцессора — #if WITH_EDITOR
1723   Если (PythonFileDataSource)
1725     Объявляет — UContentBrowserDataSubsystem* ContentBrowserData = IContentBrowserDataModule::Get().GetSubsystem();
1726     Вызывает ContentBrowserData->ActivateDataSource("PythonData")
1730   Вызывает RequestStubCodeGeneration()
```

<a id="sym-317362"></a>

## FPythonScriptPlugin::RunStartupScripts::__anon05279d1e0d02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 1632 · function

```
FPythonScriptPlugin::RunStartupScripts::__anon05279d1e0d02(const FString& StartupScript, const FText& StartupScriptInfoText, const bool bRunAsFile)
```

Лямбда AST с фрагментами · строки 1632–1647

```
1631 Захват лямбды — [this, &InitTotalTime]
1633 Объявляет — FScopedDurationTimeCustomLogger TimeLogger(*StartupScriptInfoText.ToString(), InitTotalTime, [](const TCHAR* Msg) { UE_LOGF(LogPython, Display, "%ls", Msg) });
1634 Если (bRunAsFile)
1638   Объявляет — FPythonCommandEx InitUnrealPythonCommand;
1639   Записывает в InitUnrealPythonCommand.FileExecutionScope значение EPythonFileExecutionScope::Public
1641   Вызывает RunFile(*StartupScript, *InitUnrealPythonCommand.Command, InitUnrealPythonCommand)
1643 Иначе
1645   Вызывает ExecPythonCommand(*StartupScript)
```

<a id="sym-317363"></a>

## FPythonScriptPlugin::RunStartupScripts::__anon05279d1e0d02::__anon05279d1e0e02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 1633 · function

```
FPythonScriptPlugin::RunStartupScripts::__anon05279d1e0d02::__anon05279d1e0e02(const TCHAR* Msg)
```

Лямбда AST с фрагментами · строки 1633–1633

```
1633 Захват лямбды — []
1633 Вызывает UE_LOGF(LogPython, Display, "%ls", Msg)
```

<a id="sym-317364"></a>

## FPythonScriptPlugin::RunStartupScripts::__anon05279d1e0f02

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 1654 · function

```
bool FPythonScriptPlugin::RunStartupScripts::__anon05279d1e0f02(const FString& FilenamePath)
```

Лямбда AST · строки 1654–1675

```
1653 Захват лямбды — [FolderPermissionList]
1655 Ветка препроцессора — #if WITH_EDITOR
1656   Если (!UE::Python::Private::bIsPythonInRestrictiveMode)
1658     Возвращает true
1661   Объявляет — bool bIsPathPermitted = false;
1663   Объявляет — FString OutPackagePath;
1664   Если (FPackageName::TryConvertFilenameToLongPackageName(FilenamePath, OutPackagePath))
1667     Записывает в bIsPathPermitted значение FolderPermissionList.PassesStartsWithFilter(OutPackagePath)
1670   Возвращает bIsPathPermitted
1672   Ветка препроцессора — #else // WITH_EDITOR
1673     Возвращает true
```

<a id="sym-317365"></a>

## FPythonScriptPlugin::Tick

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 1734 · function

```
void FPythonScriptPlugin::Tick(const float InDeltaTime)
```

AST · строки 1734–1743

```
1736 Записывает в bHasTicked значение true
1738 Вызывает RunStartupScripts()
1740 Вызывает RemoteExecution->Tick(InDeltaTime)
1742 Вызывает FPyWrapperTypeReinstancer::Get().ProcessPending()
```

<a id="sym-317366"></a>

## FPythonScriptPlugin::SyncRemoteExecutionToSettings

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 1745 · function

```
void FPythonScriptPlugin::SyncRemoteExecutionToSettings()
```

Передаёт управление RemoteExecution->SyncToSettings без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1745–1748

```
1747 Вызывает RemoteExecution->SyncToSettings()
```

<a id="sym-317367"></a>

## FPythonScriptPlugin::ImportUnrealModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 1750 · function

```
void FPythonScriptPlugin::ImportUnrealModule(const TCHAR * InModuleName)
```

AST · строки 1750–1813

```
1752 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("FPythonScriptPlugin::ImportUnrealModule %s"), InModuleName))
1754 Объявляет — const FString PythonModuleName = FString::Printf(TEXT("unreal_%s"), InModuleName);
1755 Объявляет — const FString NativeModuleName = FString::Printf(TEXT("_unreal_%s"), InModuleName);
1757 Объявляет — FPyScopedGIL GIL;
1759 Объявляет — const TCHAR* ModuleNameToImport = nullptr;
1760 Объявляет — PyObject* ModuleToReload = nullptr;
1761 Если (PyUtil::IsModuleAvailableForImport(*PythonModuleName, &PyUtil::GetOnDiskUnrealModulesCache()))
1764   Если (!PyUtil::IsModuleImported(*PythonModuleName, &ModuleToReload))
1766     Записывает в ModuleNameToImport значение *PythonModuleName
1769 Иначе
1769   Если (PyUtil::IsModuleAvailableForImport(*NativeModuleName, &PyUtil::GetOnDiskUnrealModulesCache()))
1771     Записывает в ModuleNameToImport значение *NativeModuleName
1774 Объявляет — FPyObjectPtr PyModule;
1775 Если (ModuleToReload)
1777   Записывает в PyModule значение FPyObjectPtr::StealReference(PyImport_ReloadModule(ModuleToReload))
1779 Иначе
1779   Если (ModuleNameToImport)
1781     Записывает в PyModule значение FPyObjectPtr::StealReference(PyImport_ImportModule(TCHAR_TO_UTF8(ModuleNameToImport)))
1784 Если (PyModule)
1786   Вызывает check(PyUnrealModule)
1787   Объявляет — PyObject* PyUnrealModuleDict = PyModule_GetDict(PyUnrealModule);
1791   Объявляет — PyObject* PyModuleDict = PyModule_GetDict(PyModule);
1793   Объявляет — PyObject* PyObjKey = nullptr;
1794   Объявляет — PyObject* PyObjValue = nullptr;
1795   Объявляет — Py_ssize_t ModuleDictIndex = 0;
1796   Цикл с условием — while (PyDict_Next(PyModuleDict, &ModuleDictIndex, &PyObjKey, &PyObjValue))
1798     Если (PyObjKey)
1800       Объявляет — const FString Key = PyUtil::PyObjectToUEString(PyObjKey);
1801       Если (Key.Len() > 0 && Key[0] != TEXT('_'))
1803         Вызывает PyDict_SetItem(PyUnrealModuleDict, PyObjKey, PyObjValue)
1809 Иначе
1811   Вызывает PyUtil::LogPythonError(nullptr, /*bInteractive*/true)
```

<a id="sym-317368"></a>

## FPythonScriptPlugin::EvalString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 1815 · function

```
PyObject * FPythonScriptPlugin::EvalString(const TCHAR * InStr,const TCHAR * InContext,const int InMode)
```

Возвращает результат EvalString с аргументами InStr, InContext, InMode, PyConsoleGlobalDict, PyConsoleLocalDict. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1815–1818

```
1817 Возвращает EvalString(InStr, InContext, InMode, PyConsoleGlobalDict, PyConsoleLocalDict)
```

<a id="sym-317369"></a>

## FPythonScriptPlugin::EvalString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 1820 · function

```
PyObject * FPythonScriptPlugin::EvalString(const TCHAR * InStr,const TCHAR * InContext,const int InMode,PyObject * InGlobalDict,PyObject * InLocalDict)
```

AST с фрагментами · строки 1820–1837

```
1822 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPythonScriptPlugin::EvalString)
1824 Объявляет — FPyObjectPtr PyCodeObj = FPyObjectPtr::StealReference(Py_CompileString(TCHAR_TO_UTF8(InStr), TCHAR_TO_UTF8(InContext), InMode));
1825 Если (!PyCodeObj)
1827   Возвращает nullptr
1830 Объявляет — FScopedEncodingGuard EncodingGuard;
1831 Объявляет — TGuardValue<bool> IsRunningUserScriptGuard(UE::Python::Private::GIsRunningUserScript, true);
1832 Вызывает PyUtil::FEvalStack::Get().PushContext(PyUtil::FEvalStack::FEvalContext{ InContext, InGlobalDict, InLocalDict})
1833 Объявляет — PyObject* PyEvalResult = PyEval_EvalCode((PyUtil::FPyCodeObjectType*)PyCodeObj.Get(), InGlobalDict, InLocalDict);
1834 Вызывает PyUtil::FEvalStack::Get().PopContext()
1836 Возвращает PyEvalResult
```

<a id="sym-317370"></a>

## FPythonScriptPlugin::RunString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 1839 · function

```
bool FPythonScriptPlugin::RunString(FPythonCommandEx & InOutPythonCommand)
```

AST · строки 1839–1881

```
1841 Вложенное определение — TRACE_CPUPROFILER_EVENT_SCOPE(FPythonScriptPlugin::RunString)
1879 Вызывает FPyWrapperTypeReinstancer::Get().ProcessPending()
1880 Возвращает true
```

<a id="sym-317371"></a>

## FPythonScriptPlugin::RunString::__anon05279d1e1002

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 1865 · function

```
FPythonScriptPlugin::RunString::__anon05279d1e1002(EPythonLogOutputType InLogType, const TCHAR* InLogString)
```

Лямбда AST · строки 1865–1865

```
1865 Захват лямбды — [&InOutPythonCommand]
1865 Вызывает InOutPythonCommand.LogOutput.Add(FPythonLogOutputEntry{ InLogType, InLogString })
```

<a id="sym-317372"></a>

## FPythonScriptPlugin::RunFile

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 1883 · function

```
bool FPythonScriptPlugin::RunFile(const TCHAR * InFile,const TCHAR * InArgs,FPythonCommandEx & InOutPythonCommand)
```

AST · строки 1883–1994

```
1885 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("FPythonScriptPlugin::RunFile(%s)"), InFile ? InFile : TEXT("null")))
1887 Объявляет — auto ResolveFilePath = [InFile]() -> FString { // Favor the CWD if (FPaths::FileExists(InFile)) { return FPaths::ConvertRelativePathToFull(InFile); } // Execute Python code within this block { FPyScopedGIL GIL; // Then test against each system path in order (as Python would) const TArray<FString> PySysPaths = PyUtil::GetSystemPaths(); for (const FString& PySysPath : PySysPaths) { const FString PotentialFilePath = PySysPath / InFile; if (FPaths::FileExists(PotentialFilePath)) { return PotentialFilePath; } } } // Didn't find a match... we know this file doesn't exist, but we'll use this path in the error reporting return FPaths::ConvertRelativePathToFull(InFile); };
1915 Объявляет — const FString ResolvedFilePath = ResolveFilePath();
1917 Объявляет — FString FileStr;
1918 Объявляет — bool bLoaded = FFileHelper::LoadFileToString(FileStr, *ResolvedFilePath);
1919 Ветка препроцессора — #if WITH_EDITOR
1921   Если (CmdMenu && bIsFullyInitialized)
1923     Вызывает CmdMenu->OnRunFile(ResolvedFilePath, bLoaded)
1927 Если (!bLoaded)
1929   Записывает в InOutPythonCommand.CommandResult значение FString::Printf(TEXT("Could not load Python file '%s' (resolved from '%s')"), *ResolvedFilePath, InFile)
1930   Вызывает UE_LOGF(LogPython, Error, "%ls", *InOutPythonCommand.CommandResult)
1931   Возвращает false
1935 Объявляет — double ElapsedSeconds = 0.0;
1937 Объявляет — FPyScopedGIL GIL;
1938 Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, GIsRunningUnattendedScript || EnumHasAnyFlags(InOutPythonCommand.Flags, EPythonCommandFlags::Unattended));
1940 Объявляет — FPyObjectPtr PyFileGlobalDict = PyConsoleGlobalDict;
1941 Объявляет — FPyObjectPtr PyFileLocalDict = PyConsoleLocalDict;
1942 Если (InOutPythonCommand.FileExecutionScope == EPythonFileExecutionScope::Private)
1944   Записывает в PyFileGlobalDict значение FPyObjectPtr::StealReference(PyDict_Copy(PyDefaultGlobalDict))
1945   Записывает в PyFileLocalDict значение PyFileGlobalDict
1948 Объявляет — FPyObjectPtr PyResolvedFilePath;
1949 Если (PyConversion::Pythonize(ResolvedFilePath, PyResolvedFilePath.Get(), PyConversion::ESetErrorState::No))
1951   Вызывает PyDict_SetItemString(PyFileGlobalDict, "__file__", PyResolvedFilePath)
1955 Объявляет — FPyObjectPtr PyResult;
1957 Объявляет — FScopedDurationTimer Timer(ElapsedSeconds);
1958 Объявляет — FPythonScopedArgv ScopedArgv(InArgs);
1960 Объявляет — FDelegateHandle LogCaptureHandle = PyCore::GetPythonLogCapture().AddLambda([&InOutPythonCommand](EPythonLogOutputType InLogType, const TCHAR* InLogString) { InOutPythonCommand.LogOutput.Add(FPythonLogOutputEntry{ InLogType, InLogString }); });
1961 Записывает в PyResult значение FPyObjectPtr::StealReference(EvalString(*FileStr, *ResolvedFilePath, Py_file_input, PyFileGlobalDict, PyFileLocalDict))
1962 Вызывает PyCore::GetPythonLogCapture().Remove(LogCaptureHandle)
1965 Вызывает PyDict_DelItemString(PyFileGlobalDict, "__file__")
1967 Если (PyResult)
1969   Записывает в InOutPythonCommand.CommandResult значение PyUtil::PyObjectToUEStringRepr(PyResult)
1971 Иначе
1971   Если (PyUtil::LogPythonError(&InOutPythonCommand.CommandResult))
1973     Объявляет — TArray<FString> ErrorLines;
1974     Вызывает InOutPythonCommand.CommandResult.ParseIntoArrayLines(ErrorLines)
1976     Перебор — for (const FString& ErrorLine : ErrorLines)
1978       Вызывает InOutPythonCommand.LogOutput.Add(FPythonLogOutputEntry{ EPythonLogOutputType::Error, ErrorLine })
1980     Возвращает false
1984 Вызывает FPyWrapperTypeReinstancer::Get().ProcessPending()
1986 Если (FEngineAnalytics::IsAvailable())
1988   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
1989   Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Duration"), ElapsedSeconds))
1990   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("PythonScriptPlugin"), EventAttributes)
1993 Возвращает true
```

<a id="sym-317373"></a>

## FPythonScriptPlugin::RunFile::__anon05279d1e1102

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 1888 · function

```
FString FPythonScriptPlugin::RunFile::__anon05279d1e1102()
```

Лямбда AST · строки 1888–1913

```
1887 Захват лямбды — [InFile]
1890 Если (FPaths::FileExists(InFile))
1892   Возвращает FPaths::ConvertRelativePathToFull(InFile)
1897 Объявляет — FPyScopedGIL GIL;
1900 Объявляет — const TArray<FString> PySysPaths = PyUtil::GetSystemPaths();
1901 Перебор — for (const FString& PySysPath : PySysPaths)
1903   Объявляет — const FString PotentialFilePath = PySysPath / InFile;
1904   Если (FPaths::FileExists(PotentialFilePath))
1906     Возвращает PotentialFilePath
1912 Возвращает FPaths::ConvertRelativePathToFull(InFile)
```

<a id="sym-317374"></a>

## FPythonScriptPlugin::RunFile::__anon05279d1e1202

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 1960 · function

```
FPythonScriptPlugin::RunFile::__anon05279d1e1202(EPythonLogOutputType InLogType, const TCHAR* InLogString)
```

Лямбда AST · строки 1960–1960

```
1960 Захват лямбды — [&InOutPythonCommand]
1960 Вызывает InOutPythonCommand.LogOutput.Add(FPythonLogOutputEntry{ InLogType, InLogString })
```

<a id="sym-317375"></a>

## FPythonScriptPlugin::OnModuleDirtied

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 1996 · function

```
void FPythonScriptPlugin::OnModuleDirtied(FName InModuleName)
```

AST · строки 1996–1999

```
1998 Вызывает ImportUnrealModule(*InModuleName.ToString())
```

<a id="sym-317376"></a>

## FPythonScriptPlugin::OnModulesChanged

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 2001 · function

```
void FPythonScriptPlugin::OnModulesChanged(FName InModuleName,EModuleChangeReason InModuleChangeReason)
```

AST с фрагментами · строки 2001–2027

```
2003 Вызывает LLM_SCOPE_BYNAME(TEXT("PythonScriptPlugin"))
2004 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPythonScriptPlugin::OnModulesChanged)
2006 Выбор ветви — switch (InModuleChangeReason)
2008   Ветка EModuleChangeReason::ModuleLoaded
2009     Вызывает FPyWrapperTypeRegistry::Get().GenerateWrappedTypesForModule(InModuleName)
2010   Ветка препроцессора — #if WITH_EDITOR
2012     Вызывает RequestStubCodeGeneration()
2014   Выходит из ближайшего цикла или switch — break;
2016   Ветка EModuleChangeReason::ModuleUnloaded
2017     Вызывает FPyWrapperTypeRegistry::Get().OrphanWrappedTypesForModule(InModuleName)
2018   Ветка препроцессора — #if WITH_EDITOR
2020     Вызывает RequestStubCodeGeneration()
2022   Выходит из ближайшего цикла или switch — break;
2024   Ветка default
2025     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-317377"></a>

## FPythonScriptPlugin::OnContentPathMounted

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 2029 · function

```
void FPythonScriptPlugin::OnContentPathMounted(const FString & InAssetPath,const FString & InFilesystemPath)
```

AST · строки 2029–2044

```
2031 Вложенное определение — TRACE_CPUPROFILER_EVENT_SCOPE(FPythonScriptPlugin::OnContentPathMounted)
2038 Ветка препроцессора — #if WITH_EDITOR
2039   Если (PythonFileDataSource)
2041     Вызывает PythonFileDataSource->AddFileMount(*(InAssetPath / TEXT("Python")), InFilesystemPath / TEXT("Python"))
```

<a id="sym-317378"></a>

## FPythonScriptPlugin::OnContentPathDismounted

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 2046 · function

```
void FPythonScriptPlugin::OnContentPathDismounted(const FString & InAssetPath,const FString & InFilesystemPath)
```

AST · строки 2046–2061

```
2048 Вложенное определение — TRACE_CPUPROFILER_EVENT_SCOPE(FPythonScriptPlugin::OnContentPathDismounted)
2055 Ветка препроцессора — #if WITH_EDITOR
2056   Если (PythonFileDataSource)
2058     Вызывает PythonFileDataSource->RemoveFileMount(*(InAssetPath / TEXT("Python")))
```

<a id="sym-317379"></a>

## FPythonScriptPlugin::RegisterModulePaths

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 2063 · function

```
void FPythonScriptPlugin::RegisterModulePaths(const FString & InFilesystemPath)
```

AST с фрагментами · строки 2063–2080

```
2065 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(FPythonScriptPlugin::RegisterModulePaths) const
2067 Объявляет — FString PythonContentPath = FPaths::ConvertRelativePathToFull(InFilesystemPath / TEXT("Python"));
2068 Если (IFileManager::Get().DirectoryExists(*PythonContentPath))
2070   Вызывает PyUtil::AddSystemPath(PythonContentPath)
2072   Перебор — for (const FString& SitePkgDir : PyUtil::GetSitePackageSubdirs())
2074     Объявляет — const FString CheckSubdir = PythonContentPath / SitePkgDir;
2075     Вызывает PyUtil::AddSitePackagesPath(CheckSubdir)
2078   Вызывает PyUtil::GetOnDiskUnrealModulesCache().AddModules(*PythonContentPath)
```

<a id="sym-317380"></a>

## FPythonScriptPlugin::UnregisterModulePaths

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 2082 · function

```
void FPythonScriptPlugin::UnregisterModulePaths(const FString & InFilesystemPath)
```

AST с фрагментами · строки 2082–2096

```
2084 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(FPythonScriptPlugin::UnregisterModulePaths) const
2086 Объявляет — FString PythonContentPath = FPaths::ConvertRelativePathToFull(InFilesystemPath / TEXT("Python"));
2087 Вызывает PyUtil::RemoveSystemPath(PythonContentPath)
2089 Перебор — for (const FString& SitePkgDir : PyUtil::GetSitePackageSubdirs())
2091   Объявляет — const FString CheckSubdir = PythonContentPath / SitePkgDir;
2092   Вызывает PyUtil::RemoveSystemPath(CheckSubdir)
2095 Вызывает PyUtil::GetOnDiskUnrealModulesCache().RemoveModules(*PythonContentPath)
```

<a id="sym-317381"></a>

## FPythonScriptPlugin::IsDeveloperModeEnabled

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 2098 · function

```
bool FPythonScriptPlugin::IsDeveloperModeEnabled()
```

AST · строки 2098–2101

```
2100 Возвращает GetDefault<UPythonScriptPluginSettings>()->bDeveloperMode || GetDefault<UPythonScriptPluginUserSettings>()->bDeveloperMode
```

<a id="sym-317382"></a>

## FPythonScriptPlugin::GetTypeHintingMode

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 2103 · function

```
ETypeHintingMode FPythonScriptPlugin::GetTypeHintingMode()
```

AST · строки 2103–2106

```
2105 Возвращает GetDefault<UPythonScriptPluginUserSettings>()->TypeHintingMode
```

<a id="sym-317383"></a>

## FPythonScriptPlugin::OnAssetRenamed

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 2108 · function

```
void FPythonScriptPlugin::OnAssetRenamed(const FAssetData & Data,const FString & OldName)
```

AST с фрагментами · строки 2108–2127

```
2110 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPythonScriptPlugin::OnAssetRenamed)
2112 Объявляет — FPyWrapperTypeRegistry& PyWrapperTypeRegistry = FPyWrapperTypeRegistry::Get();
2115 Если (PyWrapperTypeRegistry.HasWrappedTypeForObjectName(OldName))
2117   Если (const UObject* AssetPtr = PyGenUtil::GetAssetTypeRegistryType(Data.GetAsset()))
2119     Вызывает PyWrapperTypeRegistry.UpdateGenerateWrappedTypeForRename(OldName, AssetPtr)
2120     Вызывает OnAssetUpdated(AssetPtr)
2122   Иначе
2124     Вызывает PyWrapperTypeRegistry.RemoveGenerateWrappedTypeForDelete(OldName)
```

<a id="sym-317384"></a>

## FPythonScriptPlugin::OnAssetRemoved

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 2129 · function

```
void FPythonScriptPlugin::OnAssetRemoved(const FAssetData & Data)
```

AST с фрагментами · строки 2129–2141

```
2131 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPythonScriptPlugin::OnAssetRemoved)
2133 Объявляет — FPyWrapperTypeRegistry& PyWrapperTypeRegistry = FPyWrapperTypeRegistry::Get();
2136 Объявляет — const FSoftObjectPath AssetPath = Data.GetSoftObjectPath();
2137 Если (PyWrapperTypeRegistry.HasWrappedTypeForObjectName(AssetPath))
2139   Вызывает PyWrapperTypeRegistry.RemoveGenerateWrappedTypeForDelete(AssetPath)
```

<a id="sym-317385"></a>

## FPythonScriptPlugin::OnAssetReload

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 2143 · function

```
void FPythonScriptPlugin::OnAssetReload(const EPackageReloadPhase InPackageReloadPhase,FPackageReloadedEvent * InPackageReloadedEvent)
```

AST с фрагментами · строки 2143–2155

```
2145 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPythonScriptPlugin::OnAssetReload)
2147 Если (InPackageReloadPhase == EPackageReloadPhase::PostPackageFixup)
2151   Объявляет — const UPackage* NewPackage = InPackageReloadedEvent->GetNewPackage();
2152   Объявляет — const UObject* NewAsset = StaticFindObject(UObject::StaticClass(), (UPackage*)NewPackage, *FPackageName::GetLongPackageAssetName(NewPackage->GetName()));
2153   Вызывает OnAssetUpdated(NewAsset)
```

<a id="sym-317386"></a>

## FPythonScriptPlugin::OnAssetUpdated

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 2157 · function

```
void FPythonScriptPlugin::OnAssetUpdated(const UObject * InObj)
```

AST с фрагментами · строки 2157–2176

```
2159 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPythonScriptPlugin::OnAssetUpdated)
2161 Если (const UObject* AssetPtr = PyGenUtil::GetAssetTypeRegistryType(InObj))
2164   Объявляет — FPyWrapperTypeRegistry& PyWrapperTypeRegistry = FPyWrapperTypeRegistry::Get();
2165   Если (PyWrapperTypeRegistry.HasWrappedTypeForObject(AssetPtr))
2167     Объявляет — FPyWrapperTypeRegistry::FGeneratedWrappedTypeReferences GeneratedWrappedTypeReferences;
2168     Объявляет — TSet<FName> DirtyModules;
2170     Вызывает PyWrapperTypeRegistry.GenerateWrappedTypeForObject(AssetPtr, GeneratedWrappedTypeReferences, DirtyModules, EPyTypeGenerationFlags::IncludeBlueprintGeneratedTypes | EPyTypeGenerationFlags::OverwriteExisting)
2172     Вызывает PyWrapperTypeRegistry.GenerateWrappedTypesForReferences(GeneratedWrappedTypeReferences, DirtyModules)
2173     Вызывает PyWrapperTypeRegistry.NotifyModulesDirtied(DirtyModules)
```

<a id="sym-317387"></a>

## FPythonScriptPlugin::OnPreGarbageCollect

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 2178 · function

```
void FPythonScriptPlugin::OnPreGarbageCollect()
```

AST · строки 2178–2182

```
2180 Объявляет — FPyScopedGIL GIL;
2181 Вызывает PyUtil::CollectGarbage()
```

<a id="sym-317388"></a>

## FPythonScriptPlugin::OnPrepareToCleanseEditorObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 2186 · function

```
void FPythonScriptPlugin::OnPrepareToCleanseEditorObject(UObject * InObject)
```

AST · строки 2186–2189

```
2188 Вызывает FPyReferenceCollector::Get().PurgeUnrealObjectReferences(InObject, true)
```

<a id="sym-317389"></a>

## FPythonScriptPlugin::OnPIEEnd

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 2191 · function

```
void FPythonScriptPlugin::OnPIEEnd(const bool bIsSimulating)
```

AST · строки 2191–2222

```
2193 Если (!GEditor)
2195   Завершает вызов без значения
2202 Перебор — for (const FWorldContext& Context : GEditor->GetWorldContexts())
2204   Объявляет — UWorld* PlayWorld = Context.World();
2205   Если (Context.WorldType != EWorldType::PIE || !PlayWorld)
2207     Переходит к следующей итерации — continue;
2210   Объявляет — TArray<const UObject*, TInlineAllocator<16>> ObjectsToPurge;
2211   Вызывает ObjectsToPurge.Add(PlayWorld)
2212   Перебор — for (ULevel* Level : PlayWorld->GetLevels())
2214     Если (Level)
2216       Вызывает ObjectsToPurge.Add(Level)
2220   Вызывает FPyReferenceCollector::Get().PurgeUnrealObjectReferences(ObjectsToPurge, /*bIncludeInnerObjects*/true)
```

<a id="sym-317390"></a>

## FPythonScriptPlugin::PopulatePythonFileContextMenu

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 2224 · function

```
void FPythonScriptPlugin::PopulatePythonFileContextMenu(UToolMenu * InMenu)
```

AST · строки 2224–2272

```
2226 Объявляет — const UContentBrowserDataMenuContext_FileMenu* ContextObject = InMenu->FindContext<UContentBrowserDataMenuContext_FileMenu>();
2227 Вызывает checkf(ContextObject, TEXT("Required context UContentBrowserDataMenuContext_FileMenu was missing!"))
2229 Если (!PythonFileDataSource)
2231   Завершает вызов без значения
2235 Объявляет — TArray<TSharedRef<const FContentBrowserFileItemDataPayload>> SelectedPythonFiles;
2236 Перебор — for (const FContentBrowserItem& SelectedItem : ContextObject->SelectedItems)
2238   Если (const FContentBrowserItemData* ItemDataPtr = SelectedItem.GetPrimaryInternalItem())
2240     Если (TSharedPtr<const FContentBrowserFileItemDataPayload> FilePayload = ContentBrowserFileData::GetFileItemPayload(PythonFileDataSource.Get(), *ItemDataPtr))
2242       Вызывает SelectedPythonFiles.Add(FilePayload.ToSharedRef())
2248 Если (SelectedPythonFiles.Num() > 0)
2252   Объявляет — FToolMenuSection& Section = InMenu->AddSection("PythonScript", LOCTEXT("PythonScriptMenuHeading", "Python Script"));
2253   Записывает в Section.InsertPosition.Position значение EToolMenuInsertType::First
2255   Объявляет — const FExecuteAction ExecuteRunAction = FExecuteAction::CreateLambda([this, SelectedPythonFiles]() { for (const TSharedRef<const FContentBrowserFileItemDataPayload>& SelectedPythonFile : SelectedPythonFiles) { ExecPythonCommand(*SelectedPythonFile->GetFilename()); } });
2263   Вызывает Section.AddMenuEntry( "RunPythonScript", LOCTEXT("RunPythonScript", "Run..."), LOCTEXT("RunPythonScriptToolTip", "Run this script."), FSlateIcon(), FUIAction(ExecuteRunAction) )
```

<a id="sym-317391"></a>

## FPythonScriptPlugin::PopulatePythonFileContextMenu::__anon05279d1e1302

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.cpp, строка 2256 · function

```
FPythonScriptPlugin::PopulatePythonFileContextMenu::__anon05279d1e1302()
```

Лямбда AST · строки 2256–2261

```
2255 Захват лямбды — [this, SelectedPythonFiles]
2257 Перебор — for (const TSharedRef<const FContentBrowserFileItemDataPayload>& SelectedPythonFile : SelectedPythonFiles)
2259   Вызывает ExecPythonCommand(*SelectedPythonFile->GetFilename())
```

<a id="sym-317392"></a>

## FPythonCommandExecutor::FPythonCommandExecutor

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 36 · prototype

```
FPythonCommandExecutor::FPythonCommandExecutor(IPythonScriptPlugin * InPythonScriptPlugin)
```

[Разбор связанной реализации](symbols-0318.md#sym-317287)

<a id="sym-317393"></a>

## FPythonCommandExecutor::StaticName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 38 · prototype

```
FName FPythonCommandExecutor::StaticName()
```

[Разбор связанной реализации](symbols-0318.md#sym-317288)

<a id="sym-317394"></a>

## FPythonCommandExecutor::GetName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 39 · prototype

```
FName FPythonCommandExecutor::GetName() const
```

[Разбор связанной реализации](symbols-0318.md#sym-317289)

<a id="sym-317395"></a>

## FPythonCommandExecutor::GetDisplayName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 40 · prototype

```
FText FPythonCommandExecutor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0318.md#sym-317290)

<a id="sym-317396"></a>

## FPythonCommandExecutor::GetDescription

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 41 · prototype

```
FText FPythonCommandExecutor::GetDescription() const
```

[Разбор связанной реализации](symbols-0318.md#sym-317291)

<a id="sym-317397"></a>

## FPythonCommandExecutor::GetHintText

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 42 · prototype

```
FText FPythonCommandExecutor::GetHintText() const
```

[Разбор связанной реализации](symbols-0318.md#sym-317292)

<a id="sym-317398"></a>

## FPythonCommandExecutor::GetSuggestedCompletions

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 43 · prototype

```
void FPythonCommandExecutor::GetSuggestedCompletions(const TCHAR * Input,TArray<FConsoleSuggestion> & Out)
```

[Разбор связанной реализации](symbols-0318.md#sym-317293)

<a id="sym-317399"></a>

## FPythonCommandExecutor::GetExecHistory

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 44 · prototype

```
void FPythonCommandExecutor::GetExecHistory(TArray<FString> & Out)
```

[Разбор связанной реализации](symbols-0318.md#sym-317294)

<a id="sym-317400"></a>

## FPythonCommandExecutor::Exec

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 45 · prototype

```
bool FPythonCommandExecutor::Exec(const TCHAR * Input)
```

[Разбор связанной реализации](symbols-0318.md#sym-317295)

<a id="sym-317401"></a>

## FPythonCommandExecutor::AllowHotKeyClose

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 46 · prototype

```
bool FPythonCommandExecutor::AllowHotKeyClose() const
```

[Разбор связанной реализации](symbols-0318.md#sym-317296)

<a id="sym-317402"></a>

## FPythonCommandExecutor::AllowMultiLine

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 47 · prototype

```
bool FPythonCommandExecutor::AllowMultiLine() const
```

[Разбор связанной реализации](symbols-0318.md#sym-317297)

<a id="sym-317403"></a>

## FPythonCommandExecutor::GetHotKey

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 48 · prototype

```
FInputChord FPythonCommandExecutor::GetHotKey() const
```

[Разбор связанной реализации](symbols-0318.md#sym-317298)

<a id="sym-317404"></a>

## FPythonCommandExecutor::GetIterateExecutorHotKey

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 49 · prototype

```
FInputChord FPythonCommandExecutor::GetIterateExecutorHotKey() const
```

[Разбор связанной реализации](symbols-0318.md#sym-317299)

<a id="sym-317405"></a>

## FPythonREPLCommandExecutor::FPythonREPLCommandExecutor

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 61 · prototype

```
FPythonREPLCommandExecutor::FPythonREPLCommandExecutor(IPythonScriptPlugin * InPythonScriptPlugin)
```

[Разбор связанной реализации](symbols-0318.md#sym-317300)

<a id="sym-317406"></a>

## FPythonREPLCommandExecutor::StaticName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 63 · prototype

```
FName FPythonREPLCommandExecutor::StaticName()
```

[Разбор связанной реализации](symbols-0318.md#sym-317301)

<a id="sym-317407"></a>

## FPythonREPLCommandExecutor::GetName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 64 · prototype

```
FName FPythonREPLCommandExecutor::GetName() const
```

[Разбор связанной реализации](symbols-0318.md#sym-317302)

<a id="sym-317408"></a>

## FPythonREPLCommandExecutor::GetDisplayName

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 65 · prototype

```
FText FPythonREPLCommandExecutor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0318.md#sym-317303)

<a id="sym-317409"></a>

## FPythonREPLCommandExecutor::GetDescription

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 66 · prototype

```
FText FPythonREPLCommandExecutor::GetDescription() const
```

[Разбор связанной реализации](symbols-0318.md#sym-317304)

<a id="sym-317410"></a>

## FPythonREPLCommandExecutor::GetHintText

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 67 · prototype

```
FText FPythonREPLCommandExecutor::GetHintText() const
```

[Разбор связанной реализации](symbols-0318.md#sym-317305)

<a id="sym-317411"></a>

## FPythonREPLCommandExecutor::GetSuggestedCompletions

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 68 · prototype

```
void FPythonREPLCommandExecutor::GetSuggestedCompletions(const TCHAR * Input,TArray<FConsoleSuggestion> & Out)
```

[Разбор связанной реализации](symbols-0318.md#sym-317306)

<a id="sym-317412"></a>

## FPythonREPLCommandExecutor::GetExecHistory

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 69 · prototype

```
void FPythonREPLCommandExecutor::GetExecHistory(TArray<FString> & Out)
```

[Разбор связанной реализации](symbols-0318.md#sym-317307)

<a id="sym-317413"></a>

## FPythonREPLCommandExecutor::Exec

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 70 · prototype

```
bool FPythonREPLCommandExecutor::Exec(const TCHAR * Input)
```

[Разбор связанной реализации](symbols-0318.md#sym-317308)

<a id="sym-317414"></a>

## FPythonREPLCommandExecutor::AllowHotKeyClose

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 71 · prototype

```
bool FPythonREPLCommandExecutor::AllowHotKeyClose() const
```

[Разбор связанной реализации](symbols-0318.md#sym-317309)

<a id="sym-317415"></a>

## FPythonREPLCommandExecutor::AllowMultiLine

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 72 · prototype

```
bool FPythonREPLCommandExecutor::AllowMultiLine() const
```

[Разбор связанной реализации](symbols-0318.md#sym-317310)

<a id="sym-317416"></a>

## FPythonREPLCommandExecutor::GetHotKey

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 73 · prototype

```
FInputChord FPythonREPLCommandExecutor::GetHotKey() const
```

[Разбор связанной реализации](symbols-0318.md#sym-317311)

<a id="sym-317417"></a>

## FPythonREPLCommandExecutor::GetIterateExecutorHotKey

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 74 · prototype

```
FInputChord FPythonREPLCommandExecutor::GetIterateExecutorHotKey() const
```

[Разбор связанной реализации](symbols-0318.md#sym-317312)

<a id="sym-317418"></a>

## IPythonCommandMenu::~IPythonCommandMenu

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 85 · prototype

```
IPythonCommandMenu::~IPythonCommandMenu()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-317419"></a>

## IPythonCommandMenu::OnStartupMenu

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 87 · prototype

```
void IPythonCommandMenu::OnStartupMenu()
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317420"></a>

## IPythonCommandMenu::OnShutdownMenu

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 88 · prototype

```
void IPythonCommandMenu::OnShutdownMenu()
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317421"></a>

## IPythonCommandMenu::OnRunFile

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 90 · prototype

```
void IPythonCommandMenu::OnRunFile(const FString & InFile,bool bAdd)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317422"></a>

## FPythonScriptPlugin::FPythonScriptPlugin

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 100 · prototype

```
FPythonScriptPlugin::FPythonScriptPlugin()
```

[Разбор связанной реализации](symbols-0318.md#sym-317324)

<a id="sym-317423"></a>

## FPythonScriptPlugin::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 103 · function

```
FPythonScriptPlugin * FPythonScriptPlugin::Get()
```

AST · строки 103–106

```
105 Возвращает static_cast<FPythonScriptPlugin*>(IPythonScriptPlugin::Get())
```

<a id="sym-317424"></a>

## FPythonScriptPlugin::IsPythonAvailable

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 109 · prototype

```
bool FPythonScriptPlugin::IsPythonAvailable() const
```

[Разбор связанной реализации](symbols-0318.md#sym-317325)

Комментарий исходника

```
~ IPythonScriptPlugin interface
```

<a id="sym-317425"></a>

## FPythonScriptPlugin::IsPythonConfigured

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 110 · prototype

```
bool FPythonScriptPlugin::IsPythonConfigured() const
```

[Разбор связанной реализации](symbols-0318.md#sym-317326)

<a id="sym-317426"></a>

## FPythonScriptPlugin::IsPythonInitialized

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 111 · prototype

```
bool FPythonScriptPlugin::IsPythonInitialized() const
```

[Разбор связанной реализации](symbols-0318.md#sym-317327)

<a id="sym-317427"></a>

## FPythonScriptPlugin::ForceEnablePythonAtRuntime

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 112 · prototype

```
bool FPythonScriptPlugin::ForceEnablePythonAtRuntime(UE::FSourceLocation Location=UE::FSourceLocation::Current ())
```

[Разбор связанной реализации](symbols-0318.md#sym-317328)

<a id="sym-317428"></a>

## FPythonScriptPlugin::ForceDisablePythonAtRuntime

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 113 · prototype

```
void FPythonScriptPlugin::ForceDisablePythonAtRuntime(UE::FSourceLocation Location=UE::FSourceLocation::Current ())
```

[Разбор связанной реализации](symbols-0318.md#sym-317330)

<a id="sym-317429"></a>

## FPythonScriptPlugin::ExecPythonCommand

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 114 · prototype

```
bool FPythonScriptPlugin::ExecPythonCommand(const TCHAR * InPythonCommand)
```

[Разбор связанной реализации](symbols-0318.md#sym-317331)

<a id="sym-317430"></a>

## FPythonScriptPlugin::ExecPythonCommandEx

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 115 · prototype

```
bool FPythonScriptPlugin::ExecPythonCommandEx(FPythonCommandEx & InOutPythonCommand)
```

[Разбор связанной реализации](symbols-0318.md#sym-317332)

<a id="sym-317431"></a>

## FPythonScriptPlugin::GetInterpreterExecutablePath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 116 · prototype

```
FString FPythonScriptPlugin::GetInterpreterExecutablePath() const
```

[Разбор связанной реализации](symbols-0318.md#sym-317334)

<a id="sym-317432"></a>

## FPythonScriptPlugin::OnPythonConfigured

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 117 · prototype

```
FSimpleMulticastDelegate & FPythonScriptPlugin::OnPythonConfigured()
```

[Разбор связанной реализации](symbols-0318.md#sym-317335)

<a id="sym-317433"></a>

## FPythonScriptPlugin::OnPythonInitialized

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 118 · prototype

```
FSimpleMulticastDelegate & FPythonScriptPlugin::OnPythonInitialized()
```

[Разбор связанной реализации](symbols-0318.md#sym-317336)

<a id="sym-317434"></a>

## FPythonScriptPlugin::OnPythonShutdown

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 119 · prototype

```
FSimpleMulticastDelegate & FPythonScriptPlugin::OnPythonShutdown()
```

[Разбор связанной реализации](symbols-0318.md#sym-317337)

<a id="sym-317435"></a>

## FPythonScriptPlugin::ForceEnablePythonAtRuntime

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 121 · prototype

```
bool FPythonScriptPlugin::ForceEnablePythonAtRuntime(const FString & Location)
```

[Разбор связанной реализации](symbols-0318.md#sym-317329)

<a id="sym-317436"></a>

## FPythonScriptPlugin::StartupModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 124 · prototype

```
void FPythonScriptPlugin::StartupModule()
```

[Разбор связанной реализации](symbols-0318.md#sym-317338)

Комментарий исходника

```
~ IModuleInterface interface
```

<a id="sym-317437"></a>

## FPythonScriptPlugin::ShutdownModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 125 · prototype

```
void FPythonScriptPlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-0318.md#sym-317346)

<a id="sym-317438"></a>

## FPythonScriptPlugin::PreChange

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 128 · prototype

```
void FPythonScriptPlugin::PreChange(const UUserDefinedEnum * Enum,FEnumEditorUtils::EEnumEditorChangeInfo Info)
```

[Разбор связанной реализации](symbols-0318.md#sym-317348)

Комментарий исходника

```
~ FEnumEditorUtils::INotifyOnEnumChanged interface
```

<a id="sym-317439"></a>

## FPythonScriptPlugin::PostChange

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 129 · prototype

```
void FPythonScriptPlugin::PostChange(const UUserDefinedEnum * Enum,FEnumEditorUtils::EEnumEditorChangeInfo Info)
```

[Разбор связанной реализации](symbols-0318.md#sym-317349)

<a id="sym-317440"></a>

## FPythonScriptPlugin::AddStartupScriptAllowPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 131 · prototype

```
void FPythonScriptPlugin::AddStartupScriptAllowPath(FName Owner,const FString & Path)
```

[Разбор связанной реализации](symbols-0318.md#sym-317350)

<a id="sym-317441"></a>

## FPythonScriptPlugin::RemoveStartupScriptAllowPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 132 · prototype

```
void FPythonScriptPlugin::RemoveStartupScriptAllowPath(FName Owner)
```

[Разбор связанной реализации](symbols-0318.md#sym-317351)

<a id="sym-317442"></a>

## FPythonScriptPlugin::RunStartupScripts

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 135 · prototype

```
void FPythonScriptPlugin::RunStartupScripts()
```

[Разбор связанной реализации](symbols-0318.md#sym-317361)

<a id="sym-317443"></a>

## FPythonScriptPlugin::SyncRemoteExecutionToSettings

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 138 · prototype

```
void FPythonScriptPlugin::SyncRemoteExecutionToSettings()
```

[Разбор связанной реализации](symbols-0318.md#sym-317366)

Комментарий исходника

```
Sync the remote execution environment to the current settings, starting or stopping it as required
```

<a id="sym-317444"></a>

## FPythonScriptPlugin::ImportUnrealModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 144 · prototype

```
void FPythonScriptPlugin::ImportUnrealModule(const TCHAR * InModuleName)
```

[Разбор связанной реализации](symbols-0318.md#sym-317367)

Комментарий исходника

```
Import the given module into the "unreal" package.
This function will take the given name and attempt to import either "unreal_{name}" or "_unreal_{name}" into the "unreal" package as "unreal.{name}".
```

<a id="sym-317445"></a>

## FPythonScriptPlugin::EvalString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 147 · prototype

```
PyObject * FPythonScriptPlugin::EvalString(const TCHAR * InStr,const TCHAR * InContext,const int InMode)
```

[Разбор связанной реализации](symbols-0318.md#sym-317368)

Комментарий исходника

```
Evaluate/Execute a Python string, and return the result
```

<a id="sym-317446"></a>

## FPythonScriptPlugin::EvalString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 148 · prototype

```
PyObject * FPythonScriptPlugin::EvalString(const TCHAR * InStr,const TCHAR * InContext,const int InMode,PyObject * InGlobalDict,PyObject * InLocalDict)
```

[Разбор связанной реализации](symbols-0318.md#sym-317369)

<a id="sym-317447"></a>

## FPythonScriptPlugin::RunString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 151 · prototype

```
bool FPythonScriptPlugin::RunString(FPythonCommandEx & InOutPythonCommand)
```

[Разбор связанной реализации](symbols-0318.md#sym-317370)

Комментарий исходника

```
Run literal Python script
```

<a id="sym-317448"></a>

## FPythonScriptPlugin::RunFile

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 154 · prototype

```
bool FPythonScriptPlugin::RunFile(const TCHAR * InFile,const TCHAR * InArgs,FPythonCommandEx & InOutPythonCommand)
```

[Разбор связанной реализации](symbols-0318.md#sym-317372)

Комментарий исходника

```
Run a Python file
```

<a id="sym-317449"></a>

## FPythonScriptPlugin::GetDefaultGlobalDict

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 156 · function

```
PyObject * FPythonScriptPlugin::GetDefaultGlobalDict()
```

Возвращает результат PyDefaultGlobalDict.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает PyDefaultGlobalDict.Get()
```

<a id="sym-317450"></a>

## FPythonScriptPlugin::GetDefaultLocalDict

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 157 · function

```
PyObject * FPythonScriptPlugin::GetDefaultLocalDict()
```

Возвращает результат PyDefaultLocalDict.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–157

```
157 Возвращает PyDefaultLocalDict.Get()
```

<a id="sym-317451"></a>

## FPythonScriptPlugin::GetConsoleGlobalDict

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 158 · function

```
PyObject * FPythonScriptPlugin::GetConsoleGlobalDict()
```

Возвращает результат PyConsoleGlobalDict.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–158

```
158 Возвращает PyConsoleGlobalDict.Get()
```

<a id="sym-317452"></a>

## FPythonScriptPlugin::GetConsoleLocalDict

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 159 · function

```
PyObject * FPythonScriptPlugin::GetConsoleLocalDict()
```

Возвращает результат PyConsoleLocalDict.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–159

```
159 Возвращает PyConsoleLocalDict.Get()
```

<a id="sym-317453"></a>

## FPythonScriptPlugin::Exec_Runtime

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 164 · prototype

```
bool FPythonScriptPlugin::Exec_Runtime(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0318.md#sym-317347)

Комментарий исходника

```
~ FSelfRegisteringExec interface
```

<a id="sym-317454"></a>

## FPythonScriptPlugin::OnPostEngineInit

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 168 · prototype

```
void FPythonScriptPlugin::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0318.md#sym-317339)

<a id="sym-317455"></a>

## FPythonScriptPlugin::ConfigureAndInitializePython

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 170 · prototype

```
void FPythonScriptPlugin::ConfigureAndInitializePython()
```

[Разбор связанной реализации](symbols-0318.md#sym-317344)

<a id="sym-317456"></a>

## FPythonScriptPlugin::InitializePython

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 172 · prototype

```
bool FPythonScriptPlugin::InitializePython()
```

[Разбор связанной реализации](symbols-0318.md#sym-317352)

<a id="sym-317457"></a>

## FPythonScriptPlugin::ShutdownPython

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 174 · prototype

```
void FPythonScriptPlugin::ShutdownPython()
```

[Разбор связанной реализации](symbols-0318.md#sym-317357)

<a id="sym-317458"></a>

## FPythonScriptPlugin::RequestStubCodeGeneration

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 176 · prototype

```
void FPythonScriptPlugin::RequestStubCodeGeneration()
```

[Разбор связанной реализации](symbols-0318.md#sym-317358)

<a id="sym-317459"></a>

## FPythonScriptPlugin::GenerateStubCode

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 178 · prototype

```
void FPythonScriptPlugin::GenerateStubCode()
```

[Разбор связанной реализации](symbols-0318.md#sym-317360)

<a id="sym-317460"></a>

## FPythonScriptPlugin::Tick

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 180 · prototype

```
void FPythonScriptPlugin::Tick(const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0318.md#sym-317365)

<a id="sym-317461"></a>

## FPythonScriptPlugin::OnModuleDirtied

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 182 · prototype

```
void FPythonScriptPlugin::OnModuleDirtied(FName InModuleName)
```

[Разбор связанной реализации](symbols-0318.md#sym-317375)

<a id="sym-317462"></a>

## FPythonScriptPlugin::OnModulesChanged

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 184 · prototype

```
void FPythonScriptPlugin::OnModulesChanged(FName InModuleName,EModuleChangeReason InModuleChangeReason)
```

[Разбор связанной реализации](symbols-0318.md#sym-317376)

<a id="sym-317463"></a>

## FPythonScriptPlugin::OnContentPathMounted

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 186 · prototype

```
void FPythonScriptPlugin::OnContentPathMounted(const FString & InAssetPath,const FString & InFilesystemPath)
```

[Разбор связанной реализации](symbols-0318.md#sym-317377)

<a id="sym-317464"></a>

## FPythonScriptPlugin::OnContentPathDismounted

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 188 · prototype

```
void FPythonScriptPlugin::OnContentPathDismounted(const FString & InAssetPath,const FString & InFilesystemPath)
```

[Разбор связанной реализации](symbols-0318.md#sym-317378)

<a id="sym-317465"></a>

## FPythonScriptPlugin::RegisterModulePaths

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 190 · prototype

```
void FPythonScriptPlugin::RegisterModulePaths(const FString & InFilesystemPath)
```

[Разбор связанной реализации](symbols-0318.md#sym-317379)

<a id="sym-317466"></a>

## FPythonScriptPlugin::UnregisterModulePaths

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 192 · prototype

```
void FPythonScriptPlugin::UnregisterModulePaths(const FString & InFilesystemPath)
```

[Разбор связанной реализации](symbols-0318.md#sym-317380)

<a id="sym-317467"></a>

## FPythonScriptPlugin::IsDeveloperModeEnabled

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 194 · prototype

```
bool FPythonScriptPlugin::IsDeveloperModeEnabled()
```

[Разбор связанной реализации](symbols-0318.md#sym-317381)

<a id="sym-317468"></a>

## FPythonScriptPlugin::GetTypeHintingMode

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 196 · prototype

```
ETypeHintingMode FPythonScriptPlugin::GetTypeHintingMode()
```

[Разбор связанной реализации](symbols-0318.md#sym-317382)

<a id="sym-317469"></a>

## FPythonScriptPlugin::OnAssetRenamed

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 198 · prototype

```
void FPythonScriptPlugin::OnAssetRenamed(const FAssetData & Data,const FString & OldName)
```

[Разбор связанной реализации](symbols-0318.md#sym-317383)

<a id="sym-317470"></a>

## FPythonScriptPlugin::OnAssetRemoved

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 200 · prototype

```
void FPythonScriptPlugin::OnAssetRemoved(const FAssetData & Data)
```

[Разбор связанной реализации](symbols-0318.md#sym-317384)

<a id="sym-317471"></a>

## FPythonScriptPlugin::OnAssetReload

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 202 · prototype

```
void FPythonScriptPlugin::OnAssetReload(const EPackageReloadPhase InPackageReloadPhase,FPackageReloadedEvent * InPackageReloadedEvent)
```

[Разбор связанной реализации](symbols-0318.md#sym-317385)

<a id="sym-317472"></a>

## FPythonScriptPlugin::OnAssetUpdated

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 204 · prototype

```
void FPythonScriptPlugin::OnAssetUpdated(const UObject * InObj)
```

[Разбор связанной реализации](symbols-0318.md#sym-317386)

<a id="sym-317473"></a>

## FPythonScriptPlugin::OnPreGarbageCollect

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 206 · prototype

```
void FPythonScriptPlugin::OnPreGarbageCollect()
```

[Разбор связанной реализации](symbols-0318.md#sym-317387)

<a id="sym-317474"></a>

## FPythonScriptPlugin::OnPrepareToCleanseEditorObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 209 · prototype

```
void FPythonScriptPlugin::OnPrepareToCleanseEditorObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-0318.md#sym-317388)

<a id="sym-317475"></a>

## FPythonScriptPlugin::OnPIEEnd

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 211 · prototype

```
void FPythonScriptPlugin::OnPIEEnd(const bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0318.md#sym-317389)

<a id="sym-317476"></a>

## FPythonScriptPlugin::PopulatePythonFileContextMenu

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPlugin.h, строка 213 · prototype

```
void FPythonScriptPlugin::PopulatePythonFileContextMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0318.md#sym-317390)

<a id="sym-317477"></a>

## UPythonScriptPluginSettings::UPythonScriptPluginSettings

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPluginSettings.cpp, строка 10 · function

```
UPythonScriptPluginSettings::UPythonScriptPluginSettings()
```

AST · строки 10–20

```
12 Записывает в CategoryName значение TEXT("Plugins")
13 Записывает в SectionName значение TEXT("Python")
15 Записывает в RemoteExecutionMulticastGroupEndpoint значение TEXT("239.0.0.1:6766")
16 Записывает в RemoteExecutionMulticastBindAddress значение TEXT("127.0.0.1")
17 Записывает в RemoteExecutionSendBufferSizeBytes значение 2 * 1024 * 1024
18 Записывает в RemoteExecutionReceiveBufferSizeBytes значение 2 * 1024 * 1024
19 Записывает в RemoteExecutionMulticastTtl значение 0
```

<a id="sym-317478"></a>

## UPythonScriptPluginSettings::CanEditChange

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPluginSettings.cpp, строка 24 · function

```
bool UPythonScriptPluginSettings::CanEditChange(const FProperty * InProperty) const
```

AST · строки 24–42

```
26 Объявляет — bool bCanEditChange = Super::CanEditChange(InProperty);
28 Если (bCanEditChange && InProperty)
30   Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UPythonScriptPluginSettings, RemoteExecutionMulticastGroupEndpoint) || InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UPythonScriptPluginSettings, RemoteExecutionMulticastBindAddress) || InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UPythonScriptPluginSettings, RemoteExecutionSendBufferSizeBytes) || InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UPythonScriptPluginSettings, RemoteExecutionReceiveBufferSizeBytes) || InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UPythonScriptPluginSettings, RemoteExecutionMulticastTtl) )
37     Обновляет bCanEditChange операцией &= с bRemoteExecution
41 Возвращает bCanEditChange
```

<a id="sym-317479"></a>

## UPythonScriptPluginSettings::PostEditChangeProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPluginSettings.cpp, строка 44 · function

```
void UPythonScriptPluginSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 44–63

```
46 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
48 Ветка препроцессора — #if WITH_PYTHON
49   Если (PropertyChangedEvent.MemberProperty)
51     Если (PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UPythonScriptPluginSettings, bRemoteExecution) || PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UPythonScriptPluginSettings, RemoteExecutionMulticastGroupEndpoint) || PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UPythonScriptPluginSettings, RemoteExecutionMulticastBindAddress) || PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UPythonScriptPluginSettings, RemoteExecutionSendBufferSizeBytes) || PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UPythonScriptPluginSettings, RemoteExecutionReceiveBufferSizeBytes) || PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UPythonScriptPluginSettings, RemoteExecutionMulticastTtl) )
59       Вызывает FPythonScriptPlugin::Get()->SyncRemoteExecutionToSettings()
```

<a id="sym-317480"></a>

## UPythonScriptPluginSettings::GetSectionText

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPluginSettings.cpp, строка 65 · function

```
FText UPythonScriptPluginSettings::GetSectionText() const
```

Возвращает результат LOCTEXT с аргументами "SettingsDisplayName", "Python". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает LOCTEXT("SettingsDisplayName", "Python")
```

<a id="sym-317481"></a>

## UPythonScriptPluginUserSettings::UPythonScriptPluginUserSettings

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPluginSettings.cpp, строка 72 · function

```
UPythonScriptPluginUserSettings::UPythonScriptPluginUserSettings()
```

AST · строки 72–76

```
74 Записывает в CategoryName значение TEXT("Plugins")
75 Записывает в SectionName значение TEXT("Python")
```

<a id="sym-317482"></a>

## UPythonScriptPluginUserSettings::GetSectionText

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPluginSettings.cpp, строка 79 · function

```
FText UPythonScriptPluginUserSettings::GetSectionText() const
```

Возвращает результат LOCTEXT с аргументами "UserSettingsDisplayName", "Python". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает LOCTEXT("UserSettingsDisplayName", "Python")
```

<a id="sym-317483"></a>

## UPythonScriptPluginSettings::UPythonScriptPluginSettings

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPluginSettings.h, строка 54 · prototype

```
UPythonScriptPluginSettings::UPythonScriptPluginSettings()
```

[Разбор связанной реализации](symbols-0318.md#sym-317477)

<a id="sym-317484"></a>

## UPythonScriptPluginSettings::CanEditChange

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPluginSettings.h, строка 58 · prototype

```
bool UPythonScriptPluginSettings::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317478)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-317485"></a>

## UPythonScriptPluginSettings::PostEditChangeProperty

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPluginSettings.h, строка 59 · prototype

```
void UPythonScriptPluginSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0318.md#sym-317479)

<a id="sym-317486"></a>

## UPythonScriptPluginSettings::GetSectionText

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPluginSettings.h, строка 62 · prototype

```
FText UPythonScriptPluginSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0318.md#sym-317480)

Комментарий исходника

```
~ UDeveloperSettings interface
```

<a id="sym-317487"></a>

## UPythonScriptPluginUserSettings::UPythonScriptPluginUserSettings

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPluginSettings.h, строка 158 · prototype

```
UPythonScriptPluginUserSettings::UPythonScriptPluginUserSettings()
```

[Разбор связанной реализации](symbols-0318.md#sym-317481)

<a id="sym-317488"></a>

## UPythonScriptPluginUserSettings::GetSectionText

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPluginSettings.h, строка 162 · prototype

```
FText UPythonScriptPluginUserSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0318.md#sym-317482)

Комментарий исходника

```
~ UDeveloperSettings interface
```

<a id="sym-317489"></a>

## FPythonScriptPluginEditorStyle::FPythonScriptPluginEditorStyle

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPluginStyle.cpp, строка 12 · function

```
FPythonScriptPluginEditorStyle::FPythonScriptPluginEditorStyle()
```

AST · строки 12–24

```
13 Инициализирует — : FSlateStyleSet(StyleName)
15 Объявляет — const FVector2D IconSize(16.0f, 16.0f);
17 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Experimental/PythonScriptPlugin/Content"))
18 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
20 Вызывает Set("Icons.PythonExecute", new IMAGE_BRUSH_SVG("PythonExecute", IconSize))
21 Вызывает Set("Icons.PythonRecent", new IMAGE_BRUSH_SVG("PythonRecent", IconSize))
23 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-317490"></a>

## FPythonScriptPluginEditorStyle::~FPythonScriptPluginEditorStyle

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPluginStyle.cpp, строка 26 · function

```
FPythonScriptPluginEditorStyle::~FPythonScriptPluginEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-317491"></a>

## FPythonScriptPluginEditorStyle::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPluginStyle.cpp, строка 31 · function

```
FPythonScriptPluginEditorStyle & FPythonScriptPluginEditorStyle::Get()
```

Границы Ctags · строки 31–35

```
33 Объявляет — static FPythonScriptPluginEditorStyle Inst;
34 Возвращает Inst
```

<a id="sym-317492"></a>

## FPythonScriptPluginEditorStyle::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPluginStyle.h, строка 18 · prototype

```
FPythonScriptPluginEditorStyle & FPythonScriptPluginEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0318.md#sym-317491)

Комментарий исходника

```
Access the singleton instance for this style set
```

<a id="sym-317493"></a>

## FPythonScriptPluginEditorStyle::FPythonScriptPluginEditorStyle

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPluginStyle.h, строка 22 · prototype

```
FPythonScriptPluginEditorStyle::FPythonScriptPluginEditorStyle()
```

[Разбор связанной реализации](symbols-0318.md#sym-317489)

<a id="sym-317494"></a>

## FPythonScriptPluginEditorStyle::~FPythonScriptPluginEditorStyle

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptPluginStyle.h, строка 23 · prototype

```
FPythonScriptPluginEditorStyle::~FPythonScriptPluginEditorStyle()
```

[Разбор связанной реализации](symbols-0318.md#sym-317490)

<a id="sym-317495"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 87 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPythonRemoteExecution,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-317496"></a>

## PythonScriptRemoteExecutionUtil::SerializeJsonObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 102 · prototype

```
bool PythonScriptRemoteExecutionUtil::SerializeJsonObject(const TSharedRef<FJsonObject> & InJsonObject,FString & OutJsonString,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0318.md#sym-317539)

<a id="sym-317497"></a>

## PythonScriptRemoteExecutionUtil::DeserializeJsonObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 103 · prototype

```
bool PythonScriptRemoteExecutionUtil::DeserializeJsonObject(const FString & InJsonString,TSharedPtr<FJsonObject> & OutJsonObject,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0318.md#sym-317540)

<a id="sym-317498"></a>

## PythonScriptRemoteExecutionUtil::ParseMessageData

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 104 · prototype

```
bool PythonScriptRemoteExecutionUtil::ParseMessageData(const char * InMessageData,FPythonScriptRemoteExecutionMessage & OutMessage)
```

[Разбор связанной реализации](symbols-0318.md#sym-317541)

<a id="sym-317499"></a>

## PythonScriptRemoteExecutionUtil::ParseMessageData

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 105 · prototype

```
bool PythonScriptRemoteExecutionUtil::ParseMessageData(const TCHAR * InMessageData,FPythonScriptRemoteExecutionMessage & OutMessage)
```

[Разбор связанной реализации](symbols-0318.md#sym-317542)

<a id="sym-317500"></a>

## PythonScriptRemoteExecutionUtil::WriteMessageData

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 106 · prototype

```
bool PythonScriptRemoteExecutionUtil::WriteMessageData(const FPythonScriptRemoteExecutionMessage & InMessage,FString & OutMessageData)
```

[Разбор связанной реализации](symbols-0318.md#sym-317543)

<a id="sym-317501"></a>

## PythonScriptRemoteExecutionUtil::DestroySocket

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 107 · prototype

```
void PythonScriptRemoteExecutionUtil::DestroySocket(ISocketSubsystem * InSocketSubsystem,FSocket * & InOutSocket)
```

[Разбор связанной реализации](symbols-0318.md#sym-317544)

<a id="sym-317502"></a>

## FPythonScriptRemoteExecutionMessage::FPythonScriptRemoteExecutionMessage

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 112 · prototype

```
FPythonScriptRemoteExecutionMessage::FPythonScriptRemoteExecutionMessage()
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-317503"></a>

## FPythonScriptRemoteExecutionMessage::FPythonScriptRemoteExecutionMessage

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 114 · function

```
FPythonScriptRemoteExecutionMessage::FPythonScriptRemoteExecutionMessage(FString InType,FString InSource,FString InDest=FString (),TSharedPtr<FJsonValue> InData=nullptr)
```

AST · строки 114–120

```
115 Инициализирует — : Type(MoveTemp(InType)) , Source(MoveTemp(InSource)) , Dest(MoveTemp(InDest)) , Data(MoveTemp(InData))
119 Пустое тело функции.
```

<a id="sym-317504"></a>

## FPythonScriptRemoteExecutionMessage::PassesReceiveFilter

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 122 · function

```
bool FPythonScriptRemoteExecutionMessage::PassesReceiveFilter(const FString & InNodeId) const
```

AST · строки 122–125

```
124 Возвращает !Source.Equals(InNodeId) && (Dest.IsEmpty() || Dest.Equals(InNodeId))
```

<a id="sym-317505"></a>

## FPythonScriptRemoteExecutionMessage::ToJsonObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 127 · function

```
bool FPythonScriptRemoteExecutionMessage::ToJsonObject(TSharedPtr<FJsonObject> & OutJsonObject,FText * OutError=nullptr) const
```

AST · строки 127–168

```
130 Если (Type.IsEmpty())
132   Если (OutError)
134     Записывает в *OutError значение LOCTEXT("Message.ToJson.Error.TypeCannotBeEmpty", "'type' cannot be empty!")
136   Возвращает false
138 Если (Source.IsEmpty())
140   Если (OutError)
142     Записывает в *OutError значение LOCTEXT("Message.ToJson.Error.SourceCannotBeEmpty", "'source' cannot be empty!")
144   Возвращает false
147 Записывает в OutJsonObject значение MakeShared<FJsonObject>()
150 Вызывает OutJsonObject->SetNumberField(TEXT("version"), PythonScriptRemoteExecutionUtil::ProtocolVersion)
151 Вызывает OutJsonObject->SetStringField(TEXT("magic"), PythonScriptRemoteExecutionUtil::ProtocolMagic)
154 Вызывает OutJsonObject->SetStringField(TEXT("type"), Type)
155 Вызывает OutJsonObject->SetStringField(TEXT("source"), Source)
158 Если (!Dest.IsEmpty())
160   Вызывает OutJsonObject->SetStringField(TEXT("dest"), Dest)
162 Если (Data.IsValid())
164   Вызывает OutJsonObject->SetField(TEXT("data"), Data)
167 Возвращает true
```

<a id="sym-317506"></a>

## FPythonScriptRemoteExecutionMessage::ToJsonString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 170 · function

```
bool FPythonScriptRemoteExecutionMessage::ToJsonString(FString & OutJsonString,FText * OutError=nullptr) const
```

AST · строки 170–174

```
172 Объявляет — TSharedPtr<FJsonObject> JsonObject;
173 Возвращает ToJsonObject(JsonObject, OutError) && PythonScriptRemoteExecutionUtil::SerializeJsonObject(JsonObject.ToSharedRef(), OutJsonString, OutError)
```

<a id="sym-317507"></a>

## FPythonScriptRemoteExecutionMessage::FromJsonObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 176 · function

```
bool FPythonScriptRemoteExecutionMessage::FromJsonObject(const TSharedRef<FJsonObject> & InJsonObject,FText * OutError=nullptr)
```

AST · строки 176–232

```
180 Объявляет — int32 LocalVersion = 0;
181 Если (!InJsonObject->TryGetNumberField(TEXT("version"), LocalVersion) || LocalVersion != PythonScriptRemoteExecutionUtil::ProtocolVersion)
183   Если (OutError)
185     Записывает в *OutError значение FText::Format(LOCTEXT("Message.FromJson.Error.MissingOrInvalidVersion", "'version' is missing or incorrect (got {0}, expected {1})!"), LocalVersion, PythonScriptRemoteExecutionUtil::ProtocolVersion)
187   Возвращает false
190 Объявляет — FString LocalMagic;
191 Если (!InJsonObject->TryGetStringField(TEXT("magic"), LocalMagic) || !LocalMagic.Equals(PythonScriptRemoteExecutionUtil::ProtocolMagic))
193   Если (OutError)
195     Записывает в *OutError значение FText::Format(LOCTEXT("Message.FromJson.Error.MissingOrInvalidMagic", "'magic' is missing or incorrect (got '{0}', expected '{1}')!"), FText::AsCultureInvariant(LocalMagic), FText::AsCultureInvariant(PythonScriptRemoteExecutionUtil::ProtocolMagic))
197   Возвращает false
203 Объявляет — FString LocalType;
204 Если (!InJsonObject->TryGetStringField(TEXT("type"), LocalType))
206   Если (OutError)
208     Записывает в *OutError значение LOCTEXT("Message.FromJson.Error.MissingType", "'type' is missing!")
210   Возвращает false
213 Объявляет — FString LocalSource;
214 Если (!InJsonObject->TryGetStringField(TEXT("source"), LocalSource))
216   Если (OutError)
218     Записывает в *OutError значение LOCTEXT("Message.FromJson.Error.MissingSource", "'source' is missing!")
220   Возвращает false
223 Записывает в Type значение MoveTemp(LocalType)
224 Записывает в Source значение MoveTemp(LocalSource)
228 Вызывает InJsonObject->TryGetStringField(TEXT("dest"), Dest)
229 Записывает в Data значение InJsonObject->TryGetField(TEXT("data"))
231 Возвращает true
```

<a id="sym-317508"></a>

## FPythonScriptRemoteExecutionMessage::FromJsonString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 234 · function

```
bool FPythonScriptRemoteExecutionMessage::FromJsonString(const FString & InJsonString,FText * OutError=nullptr)
```

AST · строки 234–238

```
236 Объявляет — TSharedPtr<FJsonObject> JsonObject;
237 Возвращает PythonScriptRemoteExecutionUtil::DeserializeJsonObject(InJsonString, JsonObject, OutError) && FromJsonObject(JsonObject.ToSharedRef(), OutError)
```

<a id="sym-317509"></a>

## FPythonScriptRemoteExecutionBroadcastConnection::FPythonScriptRemoteExecutionBroadcastConnection

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 256 · function

```
FPythonScriptRemoteExecutionBroadcastConnection::FPythonScriptRemoteExecutionBroadcastConnection(FPythonScriptRemoteExecution * InRemoteExecution)
```

AST с фрагментами · строки 256–308

```
257 Инициализирует — : RemoteExecution(InRemoteExecution) , BroadcastSocket(nullptr)
260 Вызывает check(RemoteExecution)
262 Записывает в NodeInfo значение MakeShared<FJsonObject>()
263 Вызывает NodeInfo->SetStringField(TEXT("user"), FApp::GetSessionOwner())
264 Вызывает NodeInfo->SetStringField(TEXT("machine"), FPlatformProcess::ComputerName())
265 Вызывает NodeInfo->SetStringField(TEXT("engine_version"), FEngineVersion::Current().ToString())
266 Вызывает NodeInfo->SetStringField(TEXT("engine_root"), FPaths::ConvertRelativePathToFull(FPaths::EngineDir()))
267 Если (FApp::HasProjectName())
269   Вызывает NodeInfo->SetStringField(TEXT("project_root"), FPaths::ConvertRelativePathToFull(FPaths::ProjectDir()))
270   Вызывает NodeInfo->SetStringField(TEXT("project_name"), FApp::GetProjectName())
273 Объявляет — const UPythonScriptPluginSettings* PythonScriptPluginSettings = GetDefault<UPythonScriptPluginSettings>();
275 Объявляет — bool bValidEndpointAddresses = true;
277 Объявляет — FIPv4Endpoint MulticastGroupEndpoint(FIPv4Address::Any, 0);
278 Если (!FIPv4Endpoint::Parse(PythonScriptPluginSettings->RemoteExecutionMulticastGroupEndpoint, MulticastGroupEndpoint))
280   Записывает в bValidEndpointAddresses значение false
281   Вызывает UE_LOGF(LogPythonRemoteExecution, Error, "Failed to parse multicast group endpoint '%ls'. Remote execution will be disabled!", *PythonScriptPluginSettings->RemoteExecutionMulticastGroupEndpoint)
284 Объявляет — FIPv4Address MulticastBindAddress = FIPv4Address::Any;
285 Если (!FIPv4Address::Parse(PythonScriptPluginSettings->RemoteExecutionMulticastBindAddress, MulticastBindAddress))
287   Записывает в bValidEndpointAddresses значение false
288   Вызывает UE_LOGF(LogPythonRemoteExecution, Error, "Failed to parse multicast bind address '%ls'. Remote execution will be disabled!", *PythonScriptPluginSettings->RemoteExecutionMulticastBindAddress)
291 Если (bValidEndpointAddresses)
293   Записывает в BroadcastGroupAddr значение MulticastGroupEndpoint.ToInternetAddr()
295   Записывает в BroadcastSocket значение FUdpSocketBuilder(TEXT("PythonRemoteExecutionBroadcastSocket")) .AsReusable() .BoundToAddress(MulticastBindAddress) .BoundToPort(MulticastGroupEndpoint.Port)
299   Ветка препроцессора — #if PLATFORM_SUPPORTS_UDP_MULTICAST_GROUP
300     Фрагмент с неоднозначным синтаксисом — .
300     Вызывает JoinedToGroup(MulticastGroupEndpoint.Address, MulticastBindAddress) .WithMulticastLoopback() #endif .WithSendBufferSize(PythonScriptPluginSettings->RemoteExecutionSendBufferSizeBytes) .WithReceiveBufferSize(PythonScriptPluginSettings->RemoteExecutionReceiveBufferSizeBytes) .WithMulticastTtl(PythonScriptPluginSettings->RemoteExecutionMulticastTtl) .WithMulticastInterface(MulticastBindAddress)
```

<a id="sym-317510"></a>

## FPythonScriptRemoteExecutionBroadcastConnection::~FPythonScriptRemoteExecutionBroadcastConnection

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 310 · function

```
FPythonScriptRemoteExecutionBroadcastConnection::~FPythonScriptRemoteExecutionBroadcastConnection()
```

Передаёт управление PythonScriptRemoteExecutionUtil::DestroySocket с аргументами RemoteExecution->SocketSubsystem, BroadcastSocket. Сам вызов записан как отдельная инструкция.

AST · строки 310–313

```
312 Вызывает PythonScriptRemoteExecutionUtil::DestroySocket(RemoteExecution->SocketSubsystem, BroadcastSocket)
```

<a id="sym-317511"></a>

## FPythonScriptRemoteExecutionBroadcastConnection::HasConnection

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 315 · function

```
bool FPythonScriptRemoteExecutionBroadcastConnection::HasConnection() const
```

Результат определяет оператор != для левого операнда BroadcastSocket и правого операнда nullptr.

AST · строки 315–318

```
317 Возвращает BroadcastSocket != nullptr
```

<a id="sym-317512"></a>

## FPythonScriptRemoteExecutionBroadcastConnection::Tick

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 320 · function

```
void FPythonScriptRemoteExecutionBroadcastConnection::Tick(const float InDeltaTime)
```

AST · строки 320–343

```
322 Если (BroadcastSocket)
324   Объявляет — uint32 PendingDataSize = 0;
325   Цикл с условием — while (BroadcastSocket->HasPendingData(PendingDataSize) && PendingDataSize > 0)
327     Объявляет — TArray<uint8, TInlineAllocator<256>> ReceivedData;
328     Вызывает ReceivedData.SetNumZeroed(PendingDataSize + 1)
330     Объявляет — int32 BytesRead = 0;
331     Если (BroadcastSocket->Recv(ReceivedData.GetData(), ReceivedData.Num(), BytesRead) && BytesRead > 0)
333       Записывает в ReceivedData.Last() значение 0
335       Объявляет — FPythonScriptRemoteExecutionMessage Message;
336       Если (PythonScriptRemoteExecutionUtil::ParseMessageData((char*)ReceivedData.GetData(), Message))
338         Вызывает HandleMessage(Message)
```

<a id="sym-317513"></a>

## FPythonScriptRemoteExecutionBroadcastConnection::HandleMessage

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 346 · function

```
void FPythonScriptRemoteExecutionBroadcastConnection::HandleMessage(const FPythonScriptRemoteExecutionMessage & InMessage)
```

AST · строки 346–372

```
348 Если (!InMessage.PassesReceiveFilter(RemoteExecution->NodeId))
350   Завершает вызов без значения
353 Если (InMessage.Type.Equals(PythonScriptRemoteExecutionUtil::TypePing))
355   Вызывает BroadcastPongMessage(InMessage.Source)
356   Завершает вызов без значения
359 Если (InMessage.Type.Equals(PythonScriptRemoteExecutionUtil::TypeOpenConnection))
361   Вызывает HandleOpenConnectionMessage(InMessage)
362   Завершает вызов без значения
365 Если (InMessage.Type.Equals(PythonScriptRemoteExecutionUtil::TypeCloseConnection))
367   Вызывает HandleCloseConnectionMessage(InMessage)
368   Завершает вызов без значения
371 Вызывает UE_LOGF(LogPythonRemoteExecution, VeryVerbose, "Unhandled remote execution message type '%ls'", *InMessage.Type)
```

<a id="sym-317514"></a>

## FPythonScriptRemoteExecutionBroadcastConnection::HandleOpenConnectionMessage

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 374 · function

```
void FPythonScriptRemoteExecutionBroadcastConnection::HandleOpenConnectionMessage(const FPythonScriptRemoteExecutionMessage & InMessage)
```

AST · строки 374–403

```
376 Объявляет — const TSharedPtr<FJsonObject>* ConnectionData = nullptr;
377 Если (InMessage.Data && InMessage.Data->TryGetObject(ConnectionData) && *ConnectionData)
379   Объявляет — FIPv4Address CommandIp;
381   Объявляет — FString CommandIpString;
382   Если (!(*ConnectionData)->TryGetStringField(TEXT("command_ip"), CommandIpString))
384     Вызывает UE_LOGF(LogPythonRemoteExecution, Error, "Failed to find required data field 'command_ip' (string) for the 'open_connection' message!")
385     Завершает вызов без значения
387   Если (!FIPv4Address::Parse(CommandIpString, CommandIp))
389     Вызывает UE_LOGF(LogPythonRemoteExecution, Error, "Failed to parse command address '%ls'!", *CommandIpString)
390     Завершает вызов без значения
394   Объявляет — uint32 CommandPort = 0;
395   Если (!(*ConnectionData)->TryGetNumberField(TEXT("command_port"), CommandPort))
397     Вызывает UE_LOGF(LogPythonRemoteExecution, Error, "Failed to find required data field 'command_port' (integer) for the 'open_connection' message!")
398     Завершает вызов без значения
401   Вызывает RemoteExecution->OpenCommandConnection(InMessage.Source, FIPv4Endpoint(CommandIp, (uint16)CommandPort))
```

<a id="sym-317515"></a>

## FPythonScriptRemoteExecutionBroadcastConnection::HandleCloseConnectionMessage

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 405 · function

```
void FPythonScriptRemoteExecutionBroadcastConnection::HandleCloseConnectionMessage(const FPythonScriptRemoteExecutionMessage & InMessage)
```

Передаёт управление RemoteExecution->CloseCommandConnection с аргументами InMessage.Source. Сам вызов записан как отдельная инструкция.

AST · строки 405–408

```
407 Вызывает RemoteExecution->CloseCommandConnection(InMessage.Source)
```

<a id="sym-317516"></a>

## FPythonScriptRemoteExecutionBroadcastConnection::BroadcastMessage

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 410 · function

```
void FPythonScriptRemoteExecutionBroadcastConnection::BroadcastMessage(const FPythonScriptRemoteExecutionMessage & InMessage)
```

AST · строки 410–420

```
412 Объявляет — FString MessageStr;
413 Объявляет — FText WriteErrorMsg;
414 Если (!InMessage.ToJsonString(MessageStr, &WriteErrorMsg))
416   Вызывает UE_LOGF(LogPythonRemoteExecution, Error, "Failed to write remote execution message: %ls", *WriteErrorMsg.ToString())
417   Завершает вызов без значения
419 Вызывает BroadcastMessage(TCHAR_TO_UTF8(*MessageStr))
```

<a id="sym-317517"></a>

## FPythonScriptRemoteExecutionBroadcastConnection::BroadcastMessage

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 422 · function

```
void FPythonScriptRemoteExecutionBroadcastConnection::BroadcastMessage(const char * InMessage)
```

AST · строки 422–428

```
424 Вызывает check(BroadcastSocket)
426 Объявляет — int32 BytesSent = 0;
427 Вызывает BroadcastSocket->SendTo((uint8*)InMessage, FCStringAnsi::Strlen(InMessage), BytesSent, *BroadcastGroupAddr)
```

<a id="sym-317518"></a>

## FPythonScriptRemoteExecutionBroadcastConnection::BroadcastPongMessage

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 430 · function

```
void FPythonScriptRemoteExecutionBroadcastConnection::BroadcastPongMessage(const FString & InDestinationNodeId)
```

AST · строки 430–433

```
432 Вызывает BroadcastMessage(FPythonScriptRemoteExecutionMessage(PythonScriptRemoteExecutionUtil::TypePong, RemoteExecution->NodeId, InDestinationNodeId, MakeShared<FJsonValueObject>(NodeInfo)))
```

<a id="sym-317519"></a>

## FPythonScriptRemoteExecutionCommandConnection::FPythonScriptRemoteExecutionCommandConnection

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 451 · function

```
FPythonScriptRemoteExecutionCommandConnection::FPythonScriptRemoteExecutionCommandConnection(FPythonScriptRemoteExecution * InRemoteExecution,const FString & InRemoteNodeId,const FIPv4Endpoint & InCommandEndpoint)
```

AST · строки 451–469

```
452 Инициализирует — : RemoteExecution(InRemoteExecution) , RemoteNodeId(InRemoteNodeId) , CommandEndpoint(InCommandEndpoint) , CommandChannelSocket(nullptr)
457 Вызывает check(RemoteExecution)
459 Объявляет — const UPythonScriptPluginSettings* PythonScriptPluginSettings = GetDefault<UPythonScriptPluginSettings>();
461 Записывает в CommandChannelSocket значение FTcpSocketBuilder(TEXT("PythonRemoteExecutionCommandSocket")) .WithSendBufferSize(PythonScriptPluginSettings->RemoteExecutionSendBufferSizeBytes) .WithReceiveBufferSize(PythonScriptPluginSettings->RemoteExecutionReceiveBufferSizeBytes)
465 Если (!CommandChannelSocket->Connect(*CommandEndpoint.ToInternetAddr()))
467   Вызывает PythonScriptRemoteExecutionUtil::DestroySocket(RemoteExecution->SocketSubsystem, CommandChannelSocket)
```

<a id="sym-317520"></a>

## FPythonScriptRemoteExecutionCommandConnection::~FPythonScriptRemoteExecutionCommandConnection

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 471 · function

```
FPythonScriptRemoteExecutionCommandConnection::~FPythonScriptRemoteExecutionCommandConnection()
```

Передаёт управление PythonScriptRemoteExecutionUtil::DestroySocket с аргументами RemoteExecution->SocketSubsystem, CommandChannelSocket. Сам вызов записан как отдельная инструкция.

AST · строки 471–474

```
473 Вызывает PythonScriptRemoteExecutionUtil::DestroySocket(RemoteExecution->SocketSubsystem, CommandChannelSocket)
```

<a id="sym-317521"></a>

## FPythonScriptRemoteExecutionCommandConnection::HasConnection

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 476 · function

```
bool FPythonScriptRemoteExecutionCommandConnection::HasConnection() const
```

Результат определяет оператор != для левого операнда CommandChannelSocket и правого операнда nullptr.

AST · строки 476–479

```
478 Возвращает CommandChannelSocket != nullptr
```

<a id="sym-317522"></a>

## FPythonScriptRemoteExecutionCommandConnection::IsConnectedTo

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 481 · function

```
bool FPythonScriptRemoteExecutionCommandConnection::IsConnectedTo(const FString & InRemoteNodeId)
```

Возвращает результат RemoteNodeId.Equals с аргументами InRemoteNodeId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 481–484

```
483 Возвращает RemoteNodeId.Equals(InRemoteNodeId)
```

<a id="sym-317523"></a>

## FPythonScriptRemoteExecutionCommandConnection::IsConnectedTo

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 486 · function

```
bool FPythonScriptRemoteExecutionCommandConnection::IsConnectedTo(const FIPv4Endpoint & InCommandEndpoint)
```

Результат определяет оператор == для левого операнда CommandEndpoint и правого операнда InCommandEndpoint.

AST · строки 486–489

```
488 Возвращает CommandEndpoint == InCommandEndpoint
```

<a id="sym-317524"></a>

## FPythonScriptRemoteExecutionCommandConnection::IsConnectedTo

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 491 · function

```
bool FPythonScriptRemoteExecutionCommandConnection::IsConnectedTo(const FString & InRemoteNodeId,const FIPv4Endpoint & InCommandEndpoint)
```

AST · строки 491–495

```
493 Возвращает IsConnectedTo(InRemoteNodeId) && IsConnectedTo(InCommandEndpoint)
```

<a id="sym-317525"></a>

## FPythonScriptRemoteExecutionCommandConnection::Tick

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 497 · function

```
void FPythonScriptRemoteExecutionCommandConnection::Tick(const float InDeltaTime)
```

AST · строки 497–520

```
499 Если (CommandChannelSocket)
501   Объявляет — uint32 PendingDataSize = 0;
502   Цикл с условием — while (CommandChannelSocket->HasPendingData(PendingDataSize) && PendingDataSize > 0)
504     Объявляет — TArray<uint8, TInlineAllocator<256>> ReceivedData;
505     Вызывает ReceivedData.SetNumZeroed(PendingDataSize + 1)
507     Объявляет — int32 BytesRead = 0;
508     Если (CommandChannelSocket->Recv(ReceivedData.GetData(), ReceivedData.Num(), BytesRead) && BytesRead > 0)
510       Записывает в ReceivedData.Last() значение 0
512       Объявляет — FPythonScriptRemoteExecutionMessage Message;
513       Если (PythonScriptRemoteExecutionUtil::ParseMessageData((char*)ReceivedData.GetData(), Message))
515         Вызывает HandleMessage(Message)
```

<a id="sym-317526"></a>

## FPythonScriptRemoteExecutionCommandConnection::HandleMessage

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 523 · function

```
void FPythonScriptRemoteExecutionCommandConnection::HandleMessage(const FPythonScriptRemoteExecutionMessage & InMessage)
```

AST · строки 523–537

```
525 Если (!InMessage.PassesReceiveFilter(RemoteExecution->NodeId))
527   Завершает вызов без значения
530 Если (InMessage.Type.Equals(PythonScriptRemoteExecutionUtil::TypeCommand))
532   Вызывает HandleCommandMessage(InMessage)
533   Завершает вызов без значения
536 Вызывает UE_LOGF(LogPythonRemoteExecution, VeryVerbose, "Unhandled remote execution message type '%ls'", *InMessage.Type)
```

<a id="sym-317527"></a>

## FPythonScriptRemoteExecutionCommandConnection::HandleCommandMessage

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 539 · function

```
void FPythonScriptRemoteExecutionCommandConnection::HandleCommandMessage(const FPythonScriptRemoteExecutionMessage & InMessage)
```

AST · строки 539–581

```
541 Объявляет — const TSharedPtr<FJsonObject>* CommandData = nullptr;
542 Если (InMessage.Data && InMessage.Data->TryGetObject(CommandData) && *CommandData)
544   Объявляет — FPythonCommandEx PythonCommand;
546   Если (!(*CommandData)->TryGetStringField(TEXT("command"), PythonCommand.Command))
548     Вызывает UE_LOGF(LogPythonRemoteExecution, Error, "Failed to find required data field 'command' (string) for the 'command' message!")
549     Завершает вызов без значения
553   Объявляет — bool bUnattended = false;
554   Если (!(*CommandData)->TryGetBoolField(TEXT("unattended"), bUnattended))
556     Вызывает UE_LOGF(LogPythonRemoteExecution, Error, "Failed to find required data field 'unattended' (bool) for the 'command' message!")
557     Завершает вызов без значения
559   Обновляет PythonCommand.Flags операцией |= с bUnattended ? EPythonCommandFlags::Unattended : EPythonCommandFlags::None
563   Объявляет — FString ExecModeString;
564   Если (!(*CommandData)->TryGetStringField(TEXT("exec_mode"), ExecModeString))
566     Вызывает UE_LOGF(LogPythonRemoteExecution, Error, "Failed to find required data field 'exec_mode' (string) for the 'command' message!")
567     Завершает вызов без значения
569   Если (!LexTryParseString(PythonCommand.ExecutionMode, *ExecModeString))
571     Вызывает UE_LOGF(LogPythonRemoteExecution, Error, "Failed to find parse execution mode '%ls'!", *ExecModeString)
572     Завершает вызов без значения
577   Объявляет — const bool bCommandSuccess = RemoteExecution->PythonScriptPlugin->ExecPythonCommandEx(PythonCommand);
578   Вызывает SendCommandResultMessage(InMessage.Source, bCommandSuccess, PythonCommand.Command, PythonCommand.CommandResult, PythonCommand.LogOutput)
```

<a id="sym-317528"></a>

## FPythonScriptRemoteExecutionCommandConnection::SendMessage

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 583 · function

```
void FPythonScriptRemoteExecutionCommandConnection::SendMessage(const FPythonScriptRemoteExecutionMessage & InMessage)
```

AST · строки 583–593

```
585 Объявляет — FString MessageStr;
586 Объявляет — FText WriteErrorMsg;
587 Если (!InMessage.ToJsonString(MessageStr, &WriteErrorMsg))
589   Вызывает UE_LOGF(LogPythonRemoteExecution, Error, "Failed to write remote execution message: %ls", *WriteErrorMsg.ToString())
590   Завершает вызов без значения
592 Вызывает SendMessage(TCHAR_TO_UTF8(*MessageStr))
```

<a id="sym-317529"></a>

## FPythonScriptRemoteExecutionCommandConnection::SendMessage

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 595 · function

```
void FPythonScriptRemoteExecutionCommandConnection::SendMessage(const char * InMessage)
```

AST · строки 595–601

```
597 Вызывает check(CommandChannelSocket)
599 Объявляет — int32 BytesSent = 0;
600 Вызывает CommandChannelSocket->Send((uint8*)InMessage, FCStringAnsi::Strlen(InMessage), BytesSent)
```

<a id="sym-317530"></a>

## FPythonScriptRemoteExecutionCommandConnection::SendCommandResultMessage

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 603 · function

```
void FPythonScriptRemoteExecutionCommandConnection::SendCommandResultMessage(const FString & InDestinationNodeId,const bool bSuccess,const FString & InCommand,const FString & InResult,const TArray<FPythonLogOutputEntry> & InLogOutput)
```

AST · строки 603–621

```
605 Объявляет — TArray<TSharedPtr<FJsonValue>> JsonLogOutput;
606 Перебор — for (const FPythonLogOutputEntry& LogEntry : InLogOutput)
608   Объявляет — TSharedRef<FJsonObject> JsonLogEntry = MakeShared<FJsonObject>();
609   Вызывает JsonLogEntry->SetStringField(TEXT("type"), LexToString(LogEntry.Type))
610   Вызывает JsonLogEntry->SetStringField(TEXT("output"), LogEntry.Output)
611   Вызывает JsonLogOutput.Add(MakeShared<FJsonValueObject>(JsonLogEntry))
614 Объявляет — TSharedRef<FJsonObject> ResultInfo = MakeShared<FJsonObject>();
615 Вызывает ResultInfo->SetBoolField(TEXT("success"), bSuccess)
616 Вызывает ResultInfo->SetStringField(TEXT("command"), InCommand)
617 Вызывает ResultInfo->SetStringField(TEXT("result"), InResult)
618 Вызывает ResultInfo->SetArrayField(TEXT("output"), JsonLogOutput)
620 Вызывает SendMessage(FPythonScriptRemoteExecutionMessage(PythonScriptRemoteExecutionUtil::TypeCommandResult, RemoteExecution->NodeId, InDestinationNodeId, MakeShared<FJsonValueObject>(ResultInfo)))
```

<a id="sym-317531"></a>

## FPythonScriptRemoteExecution::FPythonScriptRemoteExecution

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 636 · function

```
FPythonScriptRemoteExecution::FPythonScriptRemoteExecution(IPythonScriptPlugin * InPythonScriptPlugin)
```

AST · строки 636–648

```
637 Инициализирует — : PythonScriptPlugin(InPythonScriptPlugin) , SocketSubsystem(ISocketSubsystem::Get()) , NodeId(FApp::GetInstanceId().ToString())
641 Вызывает check(PythonScriptPlugin)
642 Вызывает check(SocketSubsystem)
644 Если (GetDefault<UPythonScriptPluginSettings>()->bRemoteExecution)
646   Вызывает Start()
```

<a id="sym-317532"></a>

## FPythonScriptRemoteExecution::~FPythonScriptRemoteExecution

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 650 · function

```
FPythonScriptRemoteExecution::~FPythonScriptRemoteExecution()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 650–653

```
652 Вызывает Stop()
```

<a id="sym-317533"></a>

## FPythonScriptRemoteExecution::Start

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 655 · function

```
bool FPythonScriptRemoteExecution::Start()
```

AST · строки 655–667

```
657 Вызывает Stop()
659 Записывает в BroadcastConnection значение MakeUnique<FPythonScriptRemoteExecutionBroadcastConnection>(this)
660 Если (!BroadcastConnection->HasConnection())
662   Вызывает UE_LOGF(LogPythonRemoteExecution, Error, "Failed to open remote execution broadcast channel! Check your settings and the output log for more information.")
663   Вызывает BroadcastConnection.Reset()
666 Возвращает BroadcastConnection.IsValid()
```

<a id="sym-317534"></a>

## FPythonScriptRemoteExecution::Stop

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 669 · function

```
void FPythonScriptRemoteExecution::Stop()
```

AST · строки 669–673

```
671 Вызывает CommandConnection.Reset()
672 Вызывает BroadcastConnection.Reset()
```

<a id="sym-317535"></a>

## FPythonScriptRemoteExecution::SyncToSettings

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 675 · function

```
void FPythonScriptRemoteExecution::SyncToSettings()
```

AST · строки 675–683

```
677 Вызывает Stop()
679 Если (GetDefault<UPythonScriptPluginSettings>()->bRemoteExecution)
681   Вызывает Start()
```

<a id="sym-317536"></a>

## FPythonScriptRemoteExecution::Tick

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 685 · function

```
void FPythonScriptRemoteExecution::Tick(const float InDeltaTime)
```

AST · строки 685–696

```
687 Если (CommandConnection)
689   Вызывает CommandConnection->Tick(InDeltaTime)
692 Если (BroadcastConnection)
694   Вызывает BroadcastConnection->Tick(InDeltaTime)
```

<a id="sym-317537"></a>

## FPythonScriptRemoteExecution::OpenCommandConnection

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 698 · function

```
void FPythonScriptRemoteExecution::OpenCommandConnection(const FString & InRemoteNodeId,const FIPv4Endpoint & InCommandEndpoint)
```

AST · строки 698–709

```
700 Если (!CommandConnection || !CommandConnection->IsConnectedTo(InRemoteNodeId, InCommandEndpoint))
702   Записывает в CommandConnection значение MakeUnique<FPythonScriptRemoteExecutionCommandConnection>(this, InRemoteNodeId, InCommandEndpoint)
703   Если (!CommandConnection->HasConnection())
705     Вызывает UE_LOGF(LogPythonRemoteExecution, Error, "Failed to open remote execution command channel to '%ls' (%ls)!", *InRemoteNodeId, *InCommandEndpoint.ToString())
706     Вызывает CommandConnection.Reset()
```

<a id="sym-317538"></a>

## FPythonScriptRemoteExecution::CloseCommandConnection

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 711 · function

```
void FPythonScriptRemoteExecution::CloseCommandConnection(const FString & InRemoteNodeId)
```

AST · строки 711–717

```
713 Если (CommandConnection && CommandConnection->IsConnectedTo(InRemoteNodeId))
715   Вызывает CommandConnection.Reset()
```

<a id="sym-317539"></a>

## PythonScriptRemoteExecutionUtil::SerializeJsonObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 721 · function

```
bool PythonScriptRemoteExecutionUtil::SerializeJsonObject(const TSharedRef<FJsonObject> & InJsonObject,FString & OutJsonString,FText * OutError)
```

AST · строки 721–737

```
723 Объявляет — TSharedRef<TJsonWriter<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>> JsonWriter = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&OutJsonString);
724 Объявляет — const bool bDidSerialize = FJsonSerializer::Serialize(InJsonObject, JsonWriter);
725 Вызывает JsonWriter->Close()
727 Если (!bDidSerialize)
729   Если (OutError)
731     Записывает в *OutError значение LOCTEXT("SerializeJsonObject.Error.FailedToSerialize", "Failed to serialize JSON object!")
733   Возвращает false
736 Возвращает true
```

<a id="sym-317540"></a>

## PythonScriptRemoteExecutionUtil::DeserializeJsonObject

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 739 · function

```
bool PythonScriptRemoteExecutionUtil::DeserializeJsonObject(const FString & InJsonString,TSharedPtr<FJsonObject> & OutJsonObject,FText * OutError)
```

AST · строки 739–752

```
741 Объявляет — TSharedRef<TJsonReader<TCHAR>> JsonWriter = TJsonReaderFactory<TCHAR>::Create(InJsonString);
742 Если (!FJsonSerializer::Deserialize(JsonWriter, OutJsonObject))
744   Если (OutError)
746     Записывает в *OutError значение FText::Format(LOCTEXT("DeserializeJsonObject.Error.FailedToDeserialize", "Failed to deserialize JSON object! {0}"), FText::AsCultureInvariant(JsonWriter->GetErrorMessage()))
748   Возвращает false
751 Возвращает true
```

<a id="sym-317541"></a>

## PythonScriptRemoteExecutionUtil::ParseMessageData

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 754 · function

```
bool PythonScriptRemoteExecutionUtil::ParseMessageData(const char * InMessageData,FPythonScriptRemoteExecutionMessage & OutMessage)
```

AST · строки 754–757

```
756 Возвращает ParseMessageData(UTF8_TO_TCHAR(InMessageData), OutMessage)
```

<a id="sym-317542"></a>

## PythonScriptRemoteExecutionUtil::ParseMessageData

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 759 · function

```
bool PythonScriptRemoteExecutionUtil::ParseMessageData(const TCHAR * InMessageData,FPythonScriptRemoteExecutionMessage & OutMessage)
```

AST · строки 759–768

```
761 Объявляет — FText ReadErrorMsg;
762 Если (!OutMessage.FromJsonString(InMessageData, &ReadErrorMsg))
764   Вызывает UE_LOGF(LogPythonRemoteExecution, Error, "Failed to read remote execution message '%ls': %ls", InMessageData, *ReadErrorMsg.ToString())
765   Возвращает false
767 Возвращает true
```

<a id="sym-317543"></a>

## PythonScriptRemoteExecutionUtil::WriteMessageData

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 770 · function

```
bool PythonScriptRemoteExecutionUtil::WriteMessageData(const FPythonScriptRemoteExecutionMessage & InMessage,FString & OutMessageData)
```

AST · строки 770–779

```
772 Объявляет — FText WriteErrorMsg;
773 Если (!InMessage.ToJsonString(OutMessageData, &WriteErrorMsg))
775   Вызывает UE_LOGF(LogPythonRemoteExecution, Error, "Failed to write remote execution message: %ls", *WriteErrorMsg.ToString())
776   Возвращает false
778 Возвращает true
```

<a id="sym-317544"></a>

## PythonScriptRemoteExecutionUtil::DestroySocket

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.cpp, строка 781 · function

```
void PythonScriptRemoteExecutionUtil::DestroySocket(ISocketSubsystem * InSocketSubsystem,FSocket * & InOutSocket)
```

AST · строки 781–795

```
783 Вызывает check(InSocketSubsystem)
785 Если (InOutSocket)
787   Если (InOutSocket->GetConnectionState() == SCS_Connected)
789     Вызывает InOutSocket->Close()
792   Вызывает InSocketSubsystem->DestroySocket(InOutSocket)
793   Записывает в InOutSocket значение nullptr
```

<a id="sym-317545"></a>

## FPythonScriptRemoteExecution::FPythonScriptRemoteExecution

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.h, строка 23 · prototype

```
FPythonScriptRemoteExecution::FPythonScriptRemoteExecution(IPythonScriptPlugin * InPythonScriptPlugin)
```

[Разбор связанной реализации](symbols-0318.md#sym-317531)

<a id="sym-317546"></a>

## FPythonScriptRemoteExecution::~FPythonScriptRemoteExecution

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.h, строка 24 · prototype

```
FPythonScriptRemoteExecution::~FPythonScriptRemoteExecution()
```

[Разбор связанной реализации](symbols-0318.md#sym-317532)

<a id="sym-317547"></a>

## FPythonScriptRemoteExecution::Start

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.h, строка 27 · prototype

```
bool FPythonScriptRemoteExecution::Start()
```

[Разбор связанной реализации](symbols-0318.md#sym-317533)

Комментарий исходника

```
Start remote execution based on the current settings (also called during construction if remote execution should be active)
```

<a id="sym-317548"></a>

## FPythonScriptRemoteExecution::Stop

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.h, строка 30 · prototype

```
void FPythonScriptRemoteExecution::Stop()
```

[Разбор связанной реализации](symbols-0318.md#sym-317534)

Комментарий исходника

```
Stop remote execution (also called during destruction if remote execution is active)
```

<a id="sym-317549"></a>

## FPythonScriptRemoteExecution::SyncToSettings

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.h, строка 33 · prototype

```
void FPythonScriptRemoteExecution::SyncToSettings()
```

[Разбор связанной реализации](symbols-0318.md#sym-317535)

Комментарий исходника

```
Sync the remote execution environment to the current settings, starting or stopping it as required
```

<a id="sym-317550"></a>

## FPythonScriptRemoteExecution::Tick

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.h, строка 36 · prototype

```
void FPythonScriptRemoteExecution::Tick(const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0318.md#sym-317536)

Комментарий исходника

```
Tick, processing and sending messages as required
```

<a id="sym-317551"></a>

## FPythonScriptRemoteExecution::OpenCommandConnection

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.h, строка 40 · prototype

```
void FPythonScriptRemoteExecution::OpenCommandConnection(const FString & InRemoteNodeId,const FIPv4Endpoint & InCommandEndpoint)
```

[Разбор связанной реализации](symbols-0318.md#sym-317537)

Комментарий исходника

```
Open a command connection to the given remote node, at the given endpoint
```

<a id="sym-317552"></a>

## FPythonScriptRemoteExecution::CloseCommandConnection

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Private/PythonScriptRemoteExecution.h, строка 43 · prototype

```
void FPythonScriptRemoteExecution::CloseCommandConnection(const FString & InRemoteNodeId)
```

[Разбор связанной реализации](symbols-0318.md#sym-317538)

Комментарий исходника

```
Close any existing command connection to the given remote node
```

<a id="sym-317553"></a>

## ICmdProgressNotifier::UpdateProgress

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/IPipInstall.h, строка 14 · prototype

```
void ICmdProgressNotifier::UpdateProgress(float UpdateWorkDone,float UpdateTotalWork,const FText & Status)
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317554"></a>

## ICmdProgressNotifier::Completed

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/IPipInstall.h, строка 15 · prototype

```
void ICmdProgressNotifier::Completed(bool bSuccess)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317555"></a>

## ICmdProgressNotifier::~ICmdProgressNotifier

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/IPipInstall.h, строка 17 · prototype

```
ICmdProgressNotifier::~ICmdProgressNotifier()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-317556"></a>

## IPipInstall::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/IPipInstall.h, строка 26 · prototype

```
IPipInstall & IPipInstall::Get()
```

[Разбор связанной реализации](symbols-0315.md#sym-314400)

<a id="sym-317557"></a>

## IPipInstall::InitPipInstall

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/IPipInstall.h, строка 29 · prototype

```
bool IPipInstall::InitPipInstall()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317558"></a>

## IPipInstall::LaunchPipInstall

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/IPipInstall.h, строка 31 · prototype

```
bool IPipInstall::LaunchPipInstall(bool RunAsync,TSharedPtr<ICmdProgressNotifier> CmdProgressNotifier=nullptr,FSimpleDelegate OnCompleted=FSimpleDelegate ())
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317559"></a>

## IPipInstall::IsInstalling

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/IPipInstall.h, строка 33 · prototype

```
bool IPipInstall::IsInstalling()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317560"></a>

## IPipInstall::GetNumPackagesToInstall

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/IPipInstall.h, строка 36 · prototype

```
int32 IPipInstall::GetNumPackagesToInstall()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317561"></a>

## IPipInstall::GetPackageInstallList

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/IPipInstall.h, строка 38 · prototype

```
bool IPipInstall::GetPackageInstallList(TArray<FString> & PyPackages)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317562"></a>

## IPipInstall::RegisterPipSitePackagesPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/IPipInstall.h, строка 41 · prototype

```
bool IPipInstall::RegisterPipSitePackagesPath() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317563"></a>

## IPipInstall::~IPipInstall

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/IPipInstall.h, строка 43 · prototype

```
IPipInstall::~IPipInstall()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-317564"></a>

## IPythonScriptPlugin::Get

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/IPythonScriptPlugin.h, строка 15 · function

```
IPythonScriptPlugin * IPythonScriptPlugin::Get()
```

AST · строки 15–19

```
17 Объявляет — static const FName ModuleName = "PythonScriptPlugin";
18 Возвращает FModuleManager::GetModulePtr<IPythonScriptPlugin>(ModuleName)
```

<a id="sym-317565"></a>

## IPythonScriptPlugin::IsPythonAvailable

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/IPythonScriptPlugin.h, строка 25 · prototype

```
bool IPythonScriptPlugin::IsPythonAvailable() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317566"></a>

## IPythonScriptPlugin::IsPythonConfigured

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/IPythonScriptPlugin.h, строка 31 · prototype

```
bool IPythonScriptPlugin::IsPythonConfigured() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317567"></a>

## IPythonScriptPlugin::IsPythonInitialized

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/IPythonScriptPlugin.h, строка 36 · prototype

```
bool IPythonScriptPlugin::IsPythonInitialized() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317568"></a>

## IPythonScriptPlugin::ForceEnablePythonAtRuntime

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/IPythonScriptPlugin.h, строка 42 · prototype

```
bool IPythonScriptPlugin::ForceEnablePythonAtRuntime(UE::FSourceLocation Location=UE::FSourceLocation::Current ())
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317569"></a>

## IPythonScriptPlugin::ForceDisablePythonAtRuntime

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/IPythonScriptPlugin.h, строка 47 · prototype

```
void IPythonScriptPlugin::ForceDisablePythonAtRuntime(UE::FSourceLocation Location=UE::FSourceLocation::Current ())
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317570"></a>

## IPythonScriptPlugin::ExecPythonCommand

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/IPythonScriptPlugin.h, строка 54 · prototype

```
bool IPythonScriptPlugin::ExecPythonCommand(const TCHAR * InPythonCommand)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317571"></a>

## IPythonScriptPlugin::ExecPythonCommandEx

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/IPythonScriptPlugin.h, строка 60 · prototype

```
bool IPythonScriptPlugin::ExecPythonCommandEx(FPythonCommandEx & InOutPythonCommand)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317572"></a>

## IPythonScriptPlugin::GetInterpreterExecutablePath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/IPythonScriptPlugin.h, строка 65 · prototype

```
FString IPythonScriptPlugin::GetInterpreterExecutablePath() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317573"></a>

## IPythonScriptPlugin::OnPythonConfigured

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/IPythonScriptPlugin.h, строка 70 · prototype

```
FSimpleMulticastDelegate & IPythonScriptPlugin::OnPythonConfigured()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317574"></a>

## IPythonScriptPlugin::OnPythonInitialized

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/IPythonScriptPlugin.h, строка 75 · prototype

```
FSimpleMulticastDelegate & IPythonScriptPlugin::OnPythonInitialized()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317575"></a>

## IPythonScriptPlugin::OnPythonShutdown

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/IPythonScriptPlugin.h, строка 80 · prototype

```
FSimpleMulticastDelegate & IPythonScriptPlugin::OnPythonShutdown()
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317576"></a>

## IPythonScriptPlugin::RegisterOnPythonConfigured

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/IPythonScriptPlugin.h, строка 85 · function

```
void IPythonScriptPlugin::RegisterOnPythonConfigured(FSimpleDelegate && Callback)
```

AST · строки 85–95

```
87 Если (IsPythonConfigured())
89   Вызывает Callback.ExecuteIfBound()
91 Иначе
93   Вызывает OnPythonConfigured().Add(MoveTemp(Callback))
```

<a id="sym-317577"></a>

## IPythonScriptPlugin::RegisterOnPythonInitialized

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/IPythonScriptPlugin.h, строка 100 · function

```
void IPythonScriptPlugin::RegisterOnPythonInitialized(FSimpleDelegate && Callback)
```

AST · строки 100–110

```
102 Если (IsPythonInitialized())
104   Вызывает Callback.ExecuteIfBound()
106 Иначе
108   Вызывает OnPythonInitialized().Add(MoveTemp(Callback))
```

<a id="sym-317578"></a>

## IPythonScriptPlugin::AddStartupScriptAllowPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/IPythonScriptPlugin.h, строка 117 · prototype

```
void IPythonScriptPlugin::AddStartupScriptAllowPath(FName Owner,const FString & Path)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317579"></a>

## IPythonScriptPlugin::RemoveStartupScriptAllowPath

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/IPythonScriptPlugin.h, строка 123 · prototype

```
void IPythonScriptPlugin::RemoveStartupScriptAllowPath(FName Owner)
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317580"></a>

## FPipInstallHelper::GetNumPackagesToInstall

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/PipInstallHelpers.h, строка 25 · prototype

```
UE_API int32 FPipInstallHelper::GetNumPackagesToInstall()
```

Комментарий исходника

```
Check if pip install is required
```

<a id="sym-317581"></a>

## FPipInstallHelper::ShowPipInstallDialog

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/PipInstallHelpers.h, строка 28 · prototype

```
UE_API EPipInstallDialogResult FPipInstallHelper::ShowPipInstallDialog(bool bAllowBackgroundInstall=true,FSimpleDelegate OnCompleted=FSimpleDelegate ())
```

[Разбор связанной реализации](symbols-0315.md#sym-314507)

Комментарий исходника

```
Show notification that pip install is required
```

<a id="sym-317582"></a>

## FPipInstallHelper::LaunchHeadlessPipInstall

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/PipInstallHelpers.h, строка 31 · prototype

```
UE_API bool FPipInstallHelper::LaunchHeadlessPipInstall()
```

[Разбор связанной реализации](symbols-0315.md#sym-314508)

Комментарий исходника

```
Run a headless pip install (for commandlets/build machines)
```

<a id="sym-317583"></a>

## FPythonScriptInitHelper::InitPython

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/PipInstallHelpers.h, строка 40 · prototype

```
UE_API void FPythonScriptInitHelper::InitPython(FSimpleDelegate OnInitialized,FSimpleDelegate OnPythonUnavailable=FSimpleDelegate ())
```

[Разбор связанной реализации](symbols-0315.md#sym-314509)

<a id="sym-317584"></a>

## FPythonScriptInitHelper::InitPythonAndPipInstall

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/PipInstallHelpers.h, строка 41 · prototype

```
UE_API void FPythonScriptInitHelper::InitPythonAndPipInstall(FSimpleDelegate OnPipInstalled,FSimpleDelegate OnPythonUnavailable=FSimpleDelegate ())
```

[Разбор связанной реализации](symbols-0315.md#sym-314511)

<a id="sym-317585"></a>

## ENUM_CLASS_FLAGS

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/PythonScriptTypes.h, строка 32 · prototype

```
ENUM_CLASS_FLAGS(EPythonCommandFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-317586"></a>

## LexToString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/PythonScriptTypes.h, строка 93 · function

```
const TCHAR * LexToString(EPythonLogOutputType InType)
```

AST · строки 93–107

```
95 Выбор ветви — switch (InType)
97   Ветка EPythonLogOutputType::Info
98     Возвращает TEXT("Info")
99   Ветка EPythonLogOutputType::Warning
100     Возвращает TEXT("Warning")
101   Ветка EPythonLogOutputType::Error
102     Возвращает TEXT("Error")
103   Ветка default
104     Выходит из ближайшего цикла или switch — break;
106 Возвращает TEXT("<Unknown EPythonLogOutputType>")
```

<a id="sym-317587"></a>

## LexToString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/PythonScriptTypes.h, строка 109 · function

```
const TCHAR * LexToString(EPythonCommandExecutionMode InMode)
```

AST · строки 109–123

```
111 Выбор ветви — switch (InMode)
113   Ветка EPythonCommandExecutionMode::ExecuteFile
114     Возвращает TEXT("ExecuteFile")
115   Ветка EPythonCommandExecutionMode::ExecuteStatement
116     Возвращает TEXT("ExecuteStatement")
117   Ветка EPythonCommandExecutionMode::EvaluateStatement
118     Возвращает TEXT("EvaluateStatement")
119   Ветка default
120     Выходит из ближайшего цикла или switch — break;
122 Возвращает TEXT("<Unknown EPythonCommandExecutionMode>")
```

<a id="sym-317588"></a>

## LexTryParseString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/PythonScriptTypes.h, строка 125 · function

```
bool LexTryParseString(EPythonCommandExecutionMode & OutMode,const TCHAR * InBuffer)
```

AST · строки 125–143

```
127 Если (FCString::Stricmp(InBuffer, TEXT("ExecuteFile")) == 0)
129   Записывает в OutMode значение EPythonCommandExecutionMode::ExecuteFile
130   Возвращает true
132 Если (FCString::Stricmp(InBuffer, TEXT("ExecuteStatement")) == 0)
134   Записывает в OutMode значение EPythonCommandExecutionMode::ExecuteStatement
135   Возвращает true
137 Если (FCString::Stricmp(InBuffer, TEXT("EvaluateStatement")) == 0)
139   Записывает в OutMode значение EPythonCommandExecutionMode::EvaluateStatement
140   Возвращает true
142 Возвращает false
```

<a id="sym-317589"></a>

## LexFromString

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPlugin/Public/PythonScriptTypes.h, строка 145 · function

```
void LexFromString(EPythonCommandExecutionMode & OutMode,const TCHAR * InBuffer)
```

AST · строки 145–149

```
147 Записывает в OutMode значение EPythonCommandExecutionMode::ExecuteFile
148 Вызывает LexTryParseString(OutMode, InBuffer)
```

<a id="sym-317590"></a>

## FPythonScriptPluginPreload::StartupModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPluginPreload/Private/PythonScriptPluginPreload.cpp, строка 22 · function

```
void FPythonScriptPluginPreload::StartupModule()
```

AST · строки 22–27

```
24 Ветка препроцессора — #if WITH_PYTHON
25   Вызывает LoadPythonLibraries()
```

<a id="sym-317591"></a>

## FPythonScriptPluginPreload::ShutdownModule

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPluginPreload/Private/PythonScriptPluginPreload.cpp, строка 29 · function

```
void FPythonScriptPluginPreload::ShutdownModule()
```

AST · строки 29–34

```
31 Ветка препроцессора — #if WITH_PYTHON
32   Вызывает UnloadPythonLibraries()
```

<a id="sym-317592"></a>

## FPythonScriptPluginPreload::LoadSharedDSO

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPluginPreload/Private/PythonScriptPluginPreload.cpp, строка 38 · function

```
void FPythonScriptPluginPreload::LoadSharedDSO(const FString & PythonDSOWildcard,const FString & PythonDir)
```

AST · строки 38–71

```
40 Объявляет — auto FindPythonDSOs = [&PythonDSOWildcard](const FString& InPath) { TArray<FString> PythonDSONames; IFileManager::Get().FindFiles(PythonDSONames, *(InPath / PythonDSOWildcard), true, false); for (FString& PythonDSOName : PythonDSONames) { PythonDSOName = InPath / PythonDSOName; FPaths::NormalizeFilename(PythonDSOName); } return PythonDSONames; };
52 Объявляет — TArray<FString> PythonDSOPaths = FindPythonDSOs(PythonDir);
53 Ветка препроцессора — #if PLATFORM_WINDOWS
54   Если (PythonDSOPaths.Num() == 0)
57     Объявляет — FString WinDir = FPlatformMisc::GetEnvironmentVariable(TEXT("WINDIR"));
58     Если (!WinDir.IsEmpty())
60       Записывает в PythonDSOPaths значение FindPythonDSOs(WinDir / TEXT("System32"))
65 Перебор — for (const FString& PythonDSOPath : PythonDSOPaths)
67   Объявляет — void* DLLHandle = FPlatformProcess::GetDllHandle(*PythonDSOPath);
68   Вызывает check(DLLHandle != nullptr)
69   Вызывает DLLHandles.Add(DLLHandle)
```

<a id="sym-317593"></a>

## FPythonScriptPluginPreload::LoadSharedDSO::__anon5db7cb4c0102

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPluginPreload/Private/PythonScriptPluginPreload.cpp, строка 41 · function

```
FPythonScriptPluginPreload::LoadSharedDSO::__anon5db7cb4c0102(const FString& InPath)
```

Лямбда AST · строки 41–50

```
40 Захват лямбды — [&PythonDSOWildcard]
42 Объявляет — TArray<FString> PythonDSONames;
43 Вызывает IFileManager::Get().FindFiles(PythonDSONames, *(InPath / PythonDSOWildcard), true, false)
44 Перебор — for (FString& PythonDSOName : PythonDSONames)
46   Записывает в PythonDSOName значение InPath / PythonDSOName
47   Вызывает FPaths::NormalizeFilename(PythonDSOName)
49 Возвращает PythonDSONames
```

<a id="sym-317594"></a>

## FPythonScriptPluginPreload::LoadPythonLibraries

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPluginPreload/Private/PythonScriptPluginPreload.cpp, строка 73 · function

```
void FPythonScriptPluginPreload::LoadPythonLibraries()
```

AST · строки 73–93

```
75 Ветка препроцессора — #if PLATFORM_WINDOWS || PLATFORM_LINUX
79   Объявляет — FString PythonDir = UTF8_TO_TCHAR(UE_PYTHON_DIR);
80   Вызывает PythonDir.ReplaceInline(TEXT("{ENGINE_DIR}"), *FPaths::EngineDir(), ESearchCase::CaseSensitive)
81   Вызывает FPaths::NormalizeDirectoryName(PythonDir)
82   Вызывает FPaths::RemoveDuplicateSlashes(PythonDir)
84   Ветка препроцессора — #if PLATFORM_WINDOWS
85     Объявляет — const FString PythonDSOWildcard = FString::Printf(TEXT("python%d*.dll"), PY_MAJOR_VERSION);
86     Ветка препроцессора — #elif PLATFORM_LINUX
87       Объявляет — const FString PythonDSOWildcard = FString::Printf(TEXT("libpython%d*.so.1.0"), PY_MAJOR_VERSION);
88       Обновляет PythonDir операцией /= с TEXT("lib")
90   Вызывает LoadSharedDSO(PythonDSOWildcard, PythonDir)
```

<a id="sym-317595"></a>

## FPythonScriptPluginPreload::UnloadPythonLibraries

Plugins/Experimental/PythonScriptPlugin/Source/PythonScriptPluginPreload/Private/PythonScriptPluginPreload.cpp, строка 95 · function

```
void FPythonScriptPluginPreload::UnloadPythonLibraries()
```

AST · строки 95–102

```
97 Перебор — for (void* DLLHandle : DLLHandles)
99   Вызывает FPlatformProcess::FreeDllHandle(DLLHandle)
101 Вызывает DLLHandles.Reset()
```

<a id="sym-317596"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 33 · prototype

```
DEFINE_LOG_CATEGORY(LogQuicMessaging)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-317597"></a>

## FQuicMessagingModule::Exec

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 50 · function

```
bool FQuicMessagingModule::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 50–123

```
52 Если (!FParse::Command(&Cmd, TEXT("QUICMESSAGING")))
54   Возвращает false
57 Если (FParse::Command(&Cmd, TEXT("STATUS")))
59   Объявляет — UQuicMessagingSettings* Settings = GetMutableDefault<UQuicMessagingSettings>();
62   Если (MessageBridge.IsValid())
64     Если (MessageBridge->IsEnabled())
66       Вызывает Ar.Log(TEXT("Message Bridge: Initialized and enabled"))
68     Иначе
70       Вызывает Ar.Log(TEXT("Message Bridge: Initialized, but disabled"))
73   Иначе
75     Вызывает Ar.Log(TEXT("Message Bridge: Not initialized."))
79   Если (Settings->UnicastEndpoint.IsEmpty())
81     Вызывает Ar.Logf(TEXT("    Unicast Endpoint: %s (default)"), *FIPv4Endpoint::Any.ToString())
84   Иначе
86     Вызывает Ar.Logf(TEXT("    Unicast Endpoint: %s"), *Settings->UnicastEndpoint)
89   Если (Settings->StaticEndpoints.Num() > 0)
91     Вызывает Ar.Log(TEXT("    Static Endpoints:"))
93     Перебор — for (const auto& StaticEndpoint : Settings->StaticEndpoints)
95       Вызывает Ar.Logf(TEXT("        %s"), *StaticEndpoint)
98   Иначе
100     Вызывает Ar.Log(TEXT("    Static Endpoints: None"))
103 Иначе
103   Если (FParse::Command(&Cmd, TEXT("RESTART")))
105     Вызывает RestartServices()
107   Иначе
107     Если (FParse::Command(&Cmd, TEXT("SHUTDOWN")))
109       Вызывает ShutdownBridge()
111     Иначе
114       Вызывает Ar.Log(TEXT("Usage: QUICMESSAGING <Command>"))
115       Вызывает Ar.Log(TEXT(""))
116       Вызывает Ar.Log(TEXT("Command"))
117       Вызывает Ar.Log(TEXT("    RESTART = Restarts the message bridge, if enabled"))
118       Вызывает Ar.Log(TEXT("    SHUTDOWN = Shut down the message bridge, if running"))
119       Вызывает Ar.Log(TEXT("    STATUS = Displays the status of the QUIC message transport"))
122 Возвращает true
```

<a id="sym-317598"></a>

## FQuicMessagingModule::StartupModule

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 128 · function

```
void FQuicMessagingModule::StartupModule()
```

AST · строки 128–202

```
130 Если (!IsSupportEnabled())
132   Завершает вызов без значения
136 Если (!FModuleManager::Get().LoadModule(TEXT("Networking")))
138   Вызывает UE_LOGF(LogQuicMessaging, Error, "The required module 'Networking' failed to load." "Plug-in 'QUIC Messaging' cannot be used.")
142   Завершает вызов без значения
146 Если (!FMsQuicRuntimeModule::InitRuntime())
148   Вызывает UE_LOGF(LogQuicMessaging, Error, "[QuicMessagingModule] Could not initialize MsQuicRuntime.")
151   Завершает вызов без значения
155 Вызывает FCoreDelegates::OnPreExit.AddRaw( this, &FQuicMessagingModule::HandleAppPreExit)
158 Ветка препроцессора — #if WITH_EDITOR
161   Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
164     Объявляет — const ISettingsSectionPtr SettingsSection = SettingsModule->RegisterSettings("Project", "Plugins", "QuicMessaging", LOCTEXT("QuicMessagingSettingsName", "QUIC Messaging"), LOCTEXT("QuicMessagingSettingsDescription", "Configure the QUIC Messaging plugin."), GetMutableDefault<UQuicMessagingSettings>() );
171     Если (SettingsSection.IsValid())
173       Вызывает SettingsSection->OnModified().BindRaw( this, &FQuicMessagingModule::HandleSettingsSaved)
180 Вызывает ParseCommandLine(GetMutableDefault<UQuicMessagingSettings>(), FCommandLine::Get())
183 Объявляет — const UQuicMessagingSettings& Settings = *GetDefault<UQuicMessagingSettings>();
185 Если (Settings.bStopServiceWhenAppDeactivates)
187   Вызывает FCoreDelegates::ApplicationHasReactivatedDelegate.AddRaw( this, &FQuicMessagingModule::HandleApplicationHasReactivated)
190   Вызывает FCoreDelegates::ApplicationWillDeactivateDelegate.AddRaw( this, &FQuicMessagingModule::HandleApplicationWillDeactivate)
195 Вызывает CreateEndpointGuid()
198 Вызывает RestartServices()
200 Вызывает IModularFeatures::Get().RegisterModularFeature( INetworkMessagingExtension::ModularFeatureName, this)
```

<a id="sym-317599"></a>

## FQuicMessagingModule::ShutdownModule

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 204 · function

```
void FQuicMessagingModule::ShutdownModule()
```

AST · строки 204–230

```
207 Вызывает FCoreDelegates::ApplicationHasReactivatedDelegate.RemoveAll(this)
208 Вызывает FCoreDelegates::ApplicationWillDeactivateDelegate.RemoveAll(this)
211 Вызывает FCoreDelegates::OnPreExit.RemoveAll(this)
212 Вызывает HandleAppPreExit()
214 Ветка препроцессора — #if WITH_EDITOR
217   Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
220     Вызывает SettingsModule->UnregisterSettings( "Project", "Plugins", "QuicMessaging")
226 Вызывает ShutdownBridge()
228 Вызывает IModularFeatures::Get().UnregisterModularFeature( INetworkMessagingExtension::ModularFeatureName, this)
```

<a id="sym-317600"></a>

## FQuicMessagingModule::SupportsDynamicReloading

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 232 · function

```
bool FQuicMessagingModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 232–235

```
234 Возвращает true
```

<a id="sym-317601"></a>

## FQuicMessagingModule::GetName

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 238 · function

```
FName FQuicMessagingModule::GetName() const
```

AST · строки 238–241

```
240 Возвращает QuicMessagingName
```

<a id="sym-317602"></a>

## FQuicMessagingModule::IsSupportEnabled

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 243 · function

```
bool FQuicMessagingModule::IsSupportEnabled() const
```

AST · строки 243–271

```
245 Ветка препроцессора — #if !IS_PROGRAM && UE_BUILD_SHIPPING && !(defined(ALLOW_QUIC_MESSAGING_SHIPPING) && ALLOW_QUIC_MESSAGING_SHIPPING)
246   Возвращает false
247   Ветка препроцессора — #else
250     Если (!FPlatformMisc::SupportsMessaging())
252       Возвращает false
256     Если (!FApp::IsGame() && !IsRunningCommandlet())
258       Возвращает true
262     Если (FParse::Param(FCommandLine::Get(), TEXT("Messaging")))
264       Возвращает true
268     Объявляет — const UQuicMessagingSettings& Settings = *GetDefault<UQuicMessagingSettings>();
269     Возвращает Settings.EnabledByDefault
```

<a id="sym-317603"></a>

## FQuicMessagingModule::RestartServices

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 273 · function

```
void FQuicMessagingModule::RestartServices()
```

AST · строки 273–285

```
275 Объявляет — const UQuicMessagingSettings& Settings = *GetDefault<UQuicMessagingSettings>();
277 Если (Settings.EnableTransport)
279   Вызывает InitializeBridge()
281 Иначе
283   Вызывает ShutdownBridge()
```

<a id="sym-317604"></a>

## FQuicMessagingModule::ShutdownServices

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 287 · function

```
void FQuicMessagingModule::ShutdownServices()
```

AST · строки 287–292

```
289 Вызывает ShutdownBridge()
291 Вызывает AdditionalStaticEndpoints.Empty()
```

<a id="sym-317605"></a>

## FQuicMessagingModule::CanProvideNetworkStatistics

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 294 · function

```
bool FQuicMessagingModule::CanProvideNetworkStatistics() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 294–297

```
296 Возвращает true
```

<a id="sym-317606"></a>

## FQuicMessagingModule::GetLatestNetworkStatistics

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 299 · function

```
FMessageTransportStatistics FQuicMessagingModule::GetLatestNetworkStatistics(FGuid NodeId) const
```

AST · строки 299–307

```
301 Если (const TSharedPtr<FQuicMessageTransport> Transport = WeakBridgeTransport.Pin())
303   Возвращает Transport->GetLatestStatistics(NodeId)
306 Возвращает {}
```

<a id="sym-317607"></a>

## FQuicMessagingModule::GetNodeIdFromAddress

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 309 · function

```
FGuid FQuicMessagingModule::GetNodeIdFromAddress(const FMessageAddress & MessageAddress) const
```

Возвращает результат MessageBridge->LookupAddress с аргументами MessageAddress. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–312

```
311 Возвращает MessageBridge->LookupAddress(MessageAddress)
```

<a id="sym-317608"></a>

## FQuicMessagingModule::OnOutboundTransferUpdatedFromThread

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 314 · function

```
FOnOutboundTransferDataUpdated & FQuicMessagingModule::OnOutboundTransferUpdatedFromThread()
```

Возвращает результат UE::Private::MessageProcessor::OnOutboundUpdated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 314–317

```
316 Возвращает UE::Private::MessageProcessor::OnOutboundUpdated()
```

<a id="sym-317609"></a>

## FQuicMessagingModule::OnInboundTransferUpdatedFromThread

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 319 · function

```
FOnInboundTransferDataUpdated & FQuicMessagingModule::OnInboundTransferUpdatedFromThread()
```

Возвращает результат UE::Private::MessageProcessor::OnInboundUpdated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 319–322

```
321 Возвращает UE::Private::MessageProcessor::OnInboundUpdated()
```

<a id="sym-317610"></a>

## FQuicMessagingModule::GetListeningAddresses

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 324 · function

```
TArray<FString> FQuicMessagingModule::GetListeningAddresses() const
```

AST · строки 324–340

```
326 Если (const TSharedPtr<FQuicMessageTransport> Transport = WeakBridgeTransport.Pin())
328   Объявляет — TArray<FString> StringifiedEndpoints;
329   Объявляет — TArray<FIPv4Endpoint> Endpoints = Transport->GetListeningAddresses();
331   Перебор — for (const FIPv4Endpoint& Endpoint : Endpoints)
333     Вызывает StringifiedEndpoints.Add(Endpoint.ToString())
336   Возвращает StringifiedEndpoints
339 Возвращает {}
```

<a id="sym-317611"></a>

## FQuicMessagingModule::GetKnownEndpoints

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 342 · function

```
TArray<FString> FQuicMessagingModule::GetKnownEndpoints() const
```

AST · строки 342–358

```
344 Если (const TSharedPtr<FQuicMessageTransport> Transport = WeakBridgeTransport.Pin())
346   Объявляет — TArray<FString> StringifiedEndpoints;
347   Объявляет — TArray<FIPv4Endpoint> Endpoints = Transport->GetKnownEndpoints();
349   Перебор — for (const FIPv4Endpoint& Endpoint : Endpoints)
351     Вызывает StringifiedEndpoints.Add(Endpoint.ToString())
354   Возвращает StringifiedEndpoints
357 Возвращает {}
```

<a id="sym-317612"></a>

## FQuicMessagingModule::AddEndpoint

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 360 · function

```
void FQuicMessagingModule::AddEndpoint(const FString & InEndpoint)
```

AST · строки 360–379

```
362 Если (const TSharedPtr<FQuicMessageTransport> Transport = WeakBridgeTransport.Pin())
364   Если (InEndpoint == "")
366     Завершает вызов без значения
369   Объявляет — FScopeLock StaticEndpointsLock(&StaticEndpointsCS);
370   Объявляет — FIPv4Endpoint OutEndpoint;
372   Если (ParseEndpoint(InEndpoint, OutEndpoint) && !AdditionalStaticEndpoints.Contains(OutEndpoint))
375     Вызывает AdditionalStaticEndpoints.Add(OutEndpoint)
376     Вызывает Transport->AddStaticEndpoint(OutEndpoint)
```

<a id="sym-317613"></a>

## FQuicMessagingModule::RemoveEndpoint

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 381 · function

```
void FQuicMessagingModule::RemoveEndpoint(const FString & InEndpoint)
```

AST · строки 381–395

```
383 Если (const TSharedPtr<FQuicMessageTransport> Transport = WeakBridgeTransport.Pin())
385   Объявляет — FScopeLock StaticEndpointsLock(&StaticEndpointsCS);
386   Объявляет — FIPv4Endpoint OutEndpoint;
388   Если (ParseEndpoint(InEndpoint, OutEndpoint) && AdditionalStaticEndpoints.Contains(OutEndpoint))
391     Вызывает AdditionalStaticEndpoints.Remove(OutEndpoint)
392     Вызывает Transport->RemoveStaticEndpoint(OutEndpoint)
```

<a id="sym-317614"></a>

## FQuicMessagingModule::GetEndpointGuid

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 401 · function

```
FGuid FQuicMessagingModule::GetEndpointGuid()
```

AST · строки 401–406

```
403 Объявляет — const UQuicMessagingSettings& Settings = *GetDefault<UQuicMessagingSettings>();
405 Возвращает Settings.EndpointGuid
```

<a id="sym-317615"></a>

## FQuicMessagingModule::GetNodeId

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 408 · function

```
TOptional<FGuid> FQuicMessagingModule::GetNodeId(const FString & RemoteEndpoint)
```

AST · строки 408–431

```
410 Объявляет — const TSharedPtr<FQuicMessageTransport> Transport = WeakBridgeTransport.Pin();
412 Если (!Transport.IsValid())
414   Вызывает UE_LOGF(LogQuicMessaging, Error, "[QuicMessagingAPI::GetNodeId] Transport pointer not valid.")
417   Возвращает TOptional<FGuid>()
420 Объявляет — FIPv4Endpoint ParsedRemoteEndpoint;
422 Если (!FIPv4Endpoint::Parse(RemoteEndpoint, ParsedRemoteEndpoint))
424   Вызывает UE_LOGF(LogQuicMessaging, Error, "[QuicMessagingAPI::GetNodeId] Endpoint string could not be parsed.")
427   Возвращает TOptional<FGuid>()
430 Возвращает Transport->GetNodeId(ParsedRemoteEndpoint)
```

<a id="sym-317616"></a>

## FQuicMessagingModule::SetMaxAuthenticationMessageSize

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 433 · function

```
void FQuicMessagingModule::SetMaxAuthenticationMessageSize(const uint32 MaxBytes)
```

AST · строки 433–447

```
435 Объявляет — const TSharedPtr<FQuicMessageTransport> Transport = WeakBridgeTransport.Pin();
437 Если (!Transport.IsValid())
439   Вызывает UE_LOGF(LogQuicMessaging, Error, "[QuicMessagingAPI::SetMaxAuthenticationMessageSize] " "Transport pointer not valid.")
443   Завершает вызов без значения
446 Вызывает Transport->SetMaxAuthenticationMessageSize(MaxBytes)
```

<a id="sym-317617"></a>

## FQuicMessagingModule::IsNodeAuthenticated

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 449 · function

```
bool FQuicMessagingModule::IsNodeAuthenticated(const FGuid & NodeId) const
```

AST · строки 449–462

```
451 Объявляет — const TSharedPtr<FQuicMessageTransport> Transport = WeakBridgeTransport.Pin();
453 Если (!Transport.IsValid())
455   Вызывает UE_LOGF(LogQuicMessaging, Error, "[QuicMessagingAPI::IsNodeAuthenticated] Transport pointer not valid.")
458   Возвращает false
461 Возвращает Transport->IsNodeAuthenticated(NodeId)
```

<a id="sym-317618"></a>

## FQuicMessagingModule::SetNodeAuthenticated

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 464 · function

```
void FQuicMessagingModule::SetNodeAuthenticated(const FGuid & NodeId)
```

AST · строки 464–477

```
466 Объявляет — const TSharedPtr<FQuicMessageTransport> Transport = WeakBridgeTransport.Pin();
468 Если (!Transport.IsValid())
470   Вызывает UE_LOGF(LogQuicMessaging, Error, "[QuicMessagingAPI::SetNodeAuthenticated] Transport pointer not valid.")
473   Завершает вызов без значения
476 Вызывает Transport->SetNodeAuthenticated(NodeId)
```

<a id="sym-317619"></a>

## FQuicMessagingModule::DisconnectNode

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 479 · function

```
void FQuicMessagingModule::DisconnectNode(const FGuid & NodeId)
```

AST · строки 479–492

```
481 Объявляет — const TSharedPtr<FQuicMessageTransport> Transport = WeakBridgeTransport.Pin();
483 Если (!Transport.IsValid())
485   Вызывает UE_LOGF(LogQuicMessaging, Error, "[QuicMessagingAPI::DisconnectNode] Transport pointer not valid.")
488   Завершает вызов без значения
491 Вызывает Transport->DisconnectNode(NodeId)
```

<a id="sym-317620"></a>

## FQuicMessagingModule::SetConnectionCooldown

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 494 · function

```
void FQuicMessagingModule::SetConnectionCooldown(const bool bEnabled,const uint32 MaxAttempts,const uint32 PeriodSeconds,const uint32 CooldownSeconds,const uint32 CooldownMaxSeconds)
```

AST · строки 494–510

```
498 Объявляет — const TSharedPtr<FQuicMessageTransport> Transport = WeakBridgeTransport.Pin();
500 Если (!Transport.IsValid())
502   Вызывает UE_LOGF(LogQuicMessaging, Error, "[QuicMessagingAPI::SetConnectionCooldown] Transport pointer not valid.")
505   Завершает вызов без значения
508 Вызывает Transport->SetConnectionCooldown( bEnabled, MaxAttempts, PeriodSeconds, CooldownSeconds, CooldownMaxSeconds)
```

<a id="sym-317621"></a>

## FQuicMessagingModule::TransportAuthMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 512 · function

```
bool FQuicMessagingModule::TransportAuthMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const FGuid & Recipient)
```

AST · строки 512–527

```
516 Объявляет — const TSharedPtr<FQuicMessageTransport> Transport = WeakBridgeTransport.Pin();
518 Если (!Transport.IsValid())
520   Вызывает UE_LOGF(LogQuicMessaging, Error, "[QuicMessagingAPI::TransportAuthMessage] Transport pointer not valid.")
523   Возвращает false
526 Возвращает Transport->TransportAuthMessage(Context, Recipient)
```

<a id="sym-317622"></a>

## FQuicMessagingModule::TransportAuthResponseMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 529 · function

```
bool FQuicMessagingModule::TransportAuthResponseMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const FGuid & Recipient)
```

AST · строки 529–545

```
533 Объявляет — const TSharedPtr<FQuicMessageTransport> Transport = WeakBridgeTransport.Pin();
535 Если (!Transport.IsValid())
537   Вызывает UE_LOGF(LogQuicMessaging, Error, "[QuicMessagingAPI::TransportAuthResponseMessage]" "Transport pointer not valid.")
541   Возвращает false
544 Возвращает Transport->TransportAuthResponseMessage(Context, Recipient)
```

<a id="sym-317623"></a>

## FQuicMessagingModule::OnQuicMetaMessageReceived

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 547 · function

```
FOnQuicMetaMessageReceived & FQuicMessagingModule::OnQuicMetaMessageReceived()
```

Границы Ctags · строки 547–558

```
549 Объявляет — const TSharedPtr<FQuicMessageTransport> Transport = WeakBridgeTransport.Pin();
551 Если (!Transport.IsValid())
553   Вызывает UE_LOGF(LogQuicMessaging, Fatal, "[QuicMessagingAPI::OnQuicMetaMessageReceived] Transport pointer not valid.")
557 Возвращает Transport->OnMetaMessageReceived()
```

<a id="sym-317624"></a>

## FQuicMessagingModule::OnQuicClientConnectionChanged

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 560 · function

```
FOnQuicClientConnectionChanged & FQuicMessagingModule::OnQuicClientConnectionChanged()
```

Границы Ctags · строки 560–571

```
562 Объявляет — const TSharedPtr<FQuicMessageTransport> Transport = WeakBridgeTransport.Pin();
564 Если (!Transport.IsValid())
566   Вызывает UE_LOGF(LogQuicMessaging, Fatal, "[QuicMessagingAPI::OnQuicClientConnectionChanged] Transport pointer not valid.")
570 Возвращает Transport->OnClientConnectionChanged()
```

<a id="sym-317625"></a>

## FQuicMessagingModule::ParseEndpoint

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 575 · function

```
bool FQuicMessagingModule::ParseEndpoint(const FString & InEndpointString,FIPv4Endpoint & OutEndpoint,bool bSupportHostname=true)
```

AST · строки 575–586

```
578 Объявляет — bool bParsedEndpoint = FIPv4Endpoint::Parse(InEndpointString, OutEndpoint);
580 Если (bSupportHostname)
582   Записывает в bParsedEndpoint значение FIPv4Endpoint::FromHostAndPort(InEndpointString, OutEndpoint)
585 Возвращает bParsedEndpoint
```

<a id="sym-317626"></a>

## FQuicMessagingModule::InitializeBridge

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 589 · function

```
void FQuicMessagingModule::InitializeBridge()
```

AST · строки 589–658

```
591 Вызывает ShutdownBridge()
593 Объявляет — UQuicMessagingSettings* Settings = GetMutableDefault<UQuicMessagingSettings>();
594 Объявляет — bool bResaveSettings = false;
596 Объявляет — FIPv4Endpoint UnicastEndpoint;
598 Если (!ParseEndpoint(Settings->UnicastEndpoint, UnicastEndpoint))
600   Если (!Settings->UnicastEndpoint.IsEmpty())
602     Вызывает UE_LOGF(LogQuicMessaging, Warning, "Invalid setting for UnicastEndpoint '%ls' - " "binding to all local network adapters instead", *Settings->UnicastEndpoint)
608   Записывает в UnicastEndpoint значение FIPv4Endpoint::Any
609   Записывает в Settings->UnicastEndpoint значение UnicastEndpoint.ToText().ToString()
610   Записывает в bResaveSettings значение true
614 Объявляет — TArray<FIPv4Endpoint> StaticEndpoints = AdditionalStaticEndpoints.Array();
616 Перебор — for (FString& StaticEndpoint : Settings->StaticEndpoints)
618   Объявляет — FIPv4Endpoint Endpoint;
620   Если (ParseEndpoint(StaticEndpoint, Endpoint))
622     Вызывает StaticEndpoints.Add(Endpoint)
624   Иначе
626     Вызывает UE_LOGF(LogQuicMessaging, Warning, "Invalid QUIC Messaging Static Endpoint '%ls'", *StaticEndpoint)
631 Если (bResaveSettings)
633   Вызывает Settings->SaveConfig()
636 Вызывает UE_LOGF(LogQuicMessaging, Log, "Initialized bridge on interface %ls", *UnicastEndpoint.ToString())
639 Объявляет — const TSharedRef<FQuicEndpointConfig> EndpointConfig = (Settings->bIsClient) ? GetClientConfig(Settings) : GetServerConfig(Settings);
642 Записывает в EndpointConfig->Endpoint значение UnicastEndpoint
643 Записывает в EndpointConfig->LocalNodeId значение Settings->EndpointGuid
644 Записывает в EndpointConfig->DiscoveryTimeoutSec значение Settings->DiscoveryTimeoutSeconds
646 Записывает в EndpointConfig->EncryptionMode значение (Settings->bEncryption) ? EEncryptionMode::Enabled : EEncryptionMode::Disabled
649 Объявляет — const TSharedRef<FQuicMessageTransport, ESPMode::ThreadSafe> Transport = MakeShared<FQuicMessageTransport, ESPMode::ThreadSafe>( Settings->bIsClient, EndpointConfig, MoveTemp(StaticEndpoints));
653 Вызывает Transport->OnTransportError().BindRaw( this, &FQuicMessagingModule::HandleTransportError)
656 Записывает в WeakBridgeTransport значение Transport
657 Записывает в MessageBridge значение FMessageBridgeBuilder().UsingTransport(Transport)
```

<a id="sym-317627"></a>

## FQuicMessagingModule::ParseCommandLine

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 663 · function

```
void FQuicMessagingModule::ParseCommandLine(UQuicMessagingSettings * Settings,const TCHAR * CommandLine) const
```

AST · строки 663–740

```
665 Если (Settings && CommandLine)
668   Вызывает FParse::Bool(CommandLine, TEXT("-QUICMESSAGING_TRANSPORT_ENABLE="), Settings->EnableTransport)
672   Вызывает FParse::Value(CommandLine, TEXT("-QUICMESSAGING_TRANSPORT_UNICAST="), Settings->UnicastEndpoint)
676   Вызывает FParse::Bool(CommandLine, TEXT("-QUICMESSAGING_TRANSPORT_ISCLIENT="), Settings->bIsClient)
680   Вызывает FParse::Bool(CommandLine, TEXT("-QUICMESSAGING_TRANSPORT_ENCRYPTION="), Settings->bEncryption)
684   Вызывает FParse::Value(CommandLine, TEXT("-QUICMESSAGING_DISCOVERY_TIMEOUT_SEC="), Settings->DiscoveryTimeoutSeconds)
688   Вызывает FParse::Bool(CommandLine, TEXT("-QUICMESSAGING_AUTH_SERVER_ENABLED="), Settings->bAuthEnabled)
692   Вызывает FParse::Value(CommandLine, TEXT("-QUICMESSAGING_MAX_AUTH_MESSAGE_SIZE_BYTES="), Settings->MaxAuthenticationMessageSize)
696   Вызывает FParse::Bool(CommandLine, TEXT("-QUICMESSAGING_VERIFY_CERTIFICATE="), Settings->bClientVerificationEnabled)
700   Вызывает FParse::Value(CommandLine, TEXT("-QUICMESSAGING_SERVER_CERTIFICATE="), Settings->QuicServerCertificate)
704   Вызывает FParse::Value(CommandLine, TEXT("-QUICMESSAGING_SERVER_PRIVATEKEY="), Settings->QuicServerPrivateKey)
708   Вызывает FParse::Bool(CommandLine, TEXT("-QUICMESSAGING_CONN_COOLDOWN_ENABLED="), Settings->bConnectionCooldownEnabled)
712   Вызывает FParse::Value(CommandLine, TEXT("-QUICMESSAGING_CONN_COOLDOWN_MAX_ATTEMPTS="), Settings->ConnectionCooldownMaxAttempts)
716   Вызывает FParse::Value(CommandLine, TEXT("-QUICMESSAGING_CONN_COOLDOWN_PERIOD_SEC="), Settings->ConnectionCooldownPeriodSeconds)
720   Вызывает FParse::Value(CommandLine, TEXT("-QUICMESSAGING_CONN_COOLDOWN_SEC="), Settings->ConnectionCooldownSeconds)
724   Вызывает FParse::Value(CommandLine, TEXT("-QUICMESSAGING_CONN_COOLDOWN_MAX_SEC="), Settings->ConnectionCooldownMaxSeconds)
728   Объявляет — FString StaticEndpoints;
729   Вызывает FParse::Value(CommandLine, TEXT("-QUICMESSAGING_TRANSPORT_STATIC="), StaticEndpoints, false)
732   Объявляет — TArray<FString> CommandLineStaticEndpoints;
733   Вызывает StaticEndpoints.ParseIntoArray(CommandLineStaticEndpoints, TEXT(","))
735   Перебор — for (const FString& CmdStaticEndpoint : CommandLineStaticEndpoints)
737     Вызывает Settings->StaticEndpoints.AddUnique(CmdStaticEndpoint)
```

<a id="sym-317628"></a>

## FQuicMessagingModule::GetClientConfig

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 743 · function

```
TSharedRef<FQuicEndpointConfig> FQuicMessagingModule::GetClientConfig(const UQuicMessagingSettings * InSettings)
```

AST · строки 743–758

```
745 Объявляет — FQuicClientConfig ClientEndpointConfig;
747 Если (!InSettings)
749   Вызывает UE_LOGF(LogQuicMessaging, Fatal, "[QuicMessagingModule::GetClientConfig] Pointer to settings not valid.")
753 Записывает в ClientEndpointConfig.ClientVerificationMode значение (InSettings->bClientVerificationEnabled) ? EQuicClientVerificationMode::Verify : EQuicClientVerificationMode::Pass
757 Возвращает MakeShared<FQuicClientConfig>(ClientEndpointConfig)
```

<a id="sym-317629"></a>

## FQuicMessagingModule::GetServerConfig

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 761 · function

```
TSharedRef<FQuicEndpointConfig> FQuicMessagingModule::GetServerConfig(const UQuicMessagingSettings * InSettings)
```

AST · строки 761–796

```
763 Объявляет — FQuicServerConfig ServerEndpointConfig;
765 Если (!InSettings)
767   Вызывает UE_LOGF(LogQuicMessaging, Fatal, "[QuicMessagingModule::GetServerConfig] Pointer to settings not valid.")
771 Записывает в ServerEndpointConfig.Certificate значение InSettings->QuicServerCertificate
772 Записывает в ServerEndpointConfig.PrivateKey значение InSettings->QuicServerPrivateKey
774 Записывает в ServerEndpointConfig.MaxAuthenticationMessageSize значение InSettings->MaxAuthenticationMessageSize
777 Записывает в ServerEndpointConfig.AuthenticationMode значение (InSettings->bAuthEnabled) ? EAuthenticationMode::Enabled : EAuthenticationMode::Disabled
780 Записывает в ServerEndpointConfig.ConnCooldownMode значение (InSettings->bConnectionCooldownEnabled) ? EConnectionCooldownMode::Enabled : EConnectionCooldownMode::Disabled
783 Записывает в ServerEndpointConfig.ConnCooldownMaxAttempts значение InSettings->ConnectionCooldownMaxAttempts
786 Записывает в ServerEndpointConfig.ConnCooldownPeriodSec значение InSettings->ConnectionCooldownPeriodSeconds
789 Записывает в ServerEndpointConfig.ConnCooldownSec значение InSettings->ConnectionCooldownSeconds
792 Записывает в ServerEndpointConfig.ConnCooldownMaxSec значение InSettings->ConnectionCooldownMaxSeconds
795 Возвращает MakeShared<FQuicServerConfig>(ServerEndpointConfig)
```

<a id="sym-317630"></a>

## FQuicMessagingModule::ShutdownBridge

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 799 · function

```
void FQuicMessagingModule::ShutdownBridge()
```

AST · строки 799–819

```
801 Вызывает StopAutoRepairRoutine()
803 Если (WeakBridgeTransport.IsValid())
805   Вызывает WeakBridgeTransport.Reset()
808 Если (MessageBridge.IsValid())
810   Вызывает MessageBridge->Disable()
812   Вызывает FPlatformProcess::Sleep(0.2f)
814   Если (MessageBridge.IsValid())
816     Вызывает MessageBridge.Reset()
```

<a id="sym-317631"></a>

## FQuicMessagingModule::CreateEndpointGuid

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 823 · function

```
void FQuicMessagingModule::CreateEndpointGuid() const
```

AST · строки 823–828

```
825 Объявляет — UQuicMessagingSettings* Settings = GetMutableDefault<UQuicMessagingSettings>();
826 Записывает в Settings->EndpointGuid значение FGuid::NewGuid()
827 Вызывает Settings->SaveConfig()
```

<a id="sym-317632"></a>

## FQuicMessagingModule::HandleApplicationHasReactivated

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 831 · function

```
void FQuicMessagingModule::HandleApplicationHasReactivated()
```

Передаёт управление RestartServices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 831–834

```
833 Вызывает RestartServices()
```

<a id="sym-317633"></a>

## FQuicMessagingModule::HandleApplicationWillDeactivate

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 837 · function

```
void FQuicMessagingModule::HandleApplicationWillDeactivate()
```

Передаёт управление ShutdownServices без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 837–840

```
839 Вызывает ShutdownServices()
```

<a id="sym-317634"></a>

## FQuicMessagingModule::HandleSettingsSaved

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 843 · function

```
bool FQuicMessagingModule::HandleSettingsSaved()
```

AST · строки 843–851

```
845 Вызывает UE_LOGF(LogQuicMessaging, Display, "QUIC settings saved, restarting services...")
848 Вызывает RestartServices()
850 Возвращает true
```

<a id="sym-317635"></a>

## FQuicMessagingModule::HandleAppPreExit

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 853 · function

```
void FQuicMessagingModule::HandleAppPreExit() const
```

AST · строки 853–859

```
855 Если (TSharedPtr<FQuicMessageTransport> QuicTransport = WeakBridgeTransport.Pin())
857   Вызывает QuicTransport->OnAppPreExit()
```

<a id="sym-317636"></a>

## FQuicMessagingModule::HandleTransportError

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 861 · function

```
void FQuicMessagingModule::HandleTransportError()
```

AST · строки 861–874

```
863 Объявляет — const UQuicMessagingSettings* Settings = GetDefault<UQuicMessagingSettings>();
864 Если (Settings->bAutoRepair)
866   Вызывает StartAutoRepairRoutine(Settings->AutoRepairAttemptLimit)
868 Иначе
870   Вызывает UE_LOGF(LogQuicMessaging, Error, "QUIC messaging encountered an error. " "Please restart the service for proper functionality")
```

<a id="sym-317637"></a>

## FQuicMessagingModule::StartAutoRepairRoutine

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 876 · function

```
void FQuicMessagingModule::StartAutoRepairRoutine(uint32 MaxRetryAttempt)
```

AST · строки 876–916

```
878 Вызывает StopAutoRepairRoutine()
880 Объявляет — FTimespan CheckDelay(0, 0, 1);
881 Объявляет — uint32 CheckNumber = 1;
883 Записывает в AutoRepairHandle значение FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateLambda( [WeakTransport = WeakBridgeTransport, LastTime = FDateTime::UtcNow(), CheckDelay, CheckNumber, MaxRetryAttempt](float DeltaTime) mutable { QUICK_SCOPE_CYCLE_COUNTER(STAT_FQuicMessagingModule_AutoRepair); bool bContinue = true; const FDateTime UtcNow = FDateTime::UtcNow(); if (LastTime + (CheckDelay * CheckNumber) <= UtcNow) { if (const TSharedPtr<FQuicMessageTransport> Transport = WeakTransport.Pin()) { // if the restart fail, continue the routine if we are still under the retry attempt limit bContinue = !Transport->RestartTransport(); bContinue = bContinue && CheckNumber <= MaxRetryAttempt; } // if we do not have a valid transport also stop the routine else { bContinue = false; } ++CheckNumber; LastTime = UtcNow; } return bContinue; }), 1.0f)
913 Вызывает UE_LOGF(LogQuicMessaging, Warning, "QUIC messaging encountered an error. " "Auto repair routine started for reinitialization")
```

<a id="sym-317638"></a>

## FQuicMessagingModule::StartAutoRepairRoutine::__anon3912c2a20102

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 887 · function

```
FQuicMessagingModule::StartAutoRepairRoutine::__anon3912c2a20102(float DeltaTime)
```

Лямбда AST · строки 887–911

```
885 Захват лямбды — [WeakTransport = WeakBridgeTransport, LastTime = FDateTime::UtcNow(), CheckDelay, CheckNumber, MaxRetryAttempt]
888 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FQuicMessagingModule_AutoRepair)
890 Объявляет — bool bContinue = true;
891 Объявляет — const FDateTime UtcNow = FDateTime::UtcNow();
893 Если (LastTime + (CheckDelay * CheckNumber) <= UtcNow)
895   Если (const TSharedPtr<FQuicMessageTransport> Transport = WeakTransport.Pin())
898     Записывает в bContinue значение !Transport->RestartTransport()
899     Записывает в bContinue значение bContinue && CheckNumber <= MaxRetryAttempt
902   Иначе
904     Записывает в bContinue значение false
906   Операция — ++CheckNumber
907   Записывает в LastTime значение UtcNow
909 Возвращает bContinue
```

<a id="sym-317639"></a>

## FQuicMessagingModule::StopAutoRepairRoutine

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 918 · function

```
void FQuicMessagingModule::StopAutoRepairRoutine() const
```

AST · строки 918–924

```
920 Если (AutoRepairHandle.IsValid())
922   Вызывает FTSTicker::RemoveTicker(AutoRepairHandle)
```

<a id="sym-317640"></a>

## EmptyLinkFunctionForStaticInitializationQuicMessagingTests

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 950 · function

```
void EmptyLinkFunctionForStaticInitializationQuicMessagingTests()
```

AST · строки 950–957

```
955 Объявляет — extern void EmptyLinkFunctionForStaticInitializationQuicMessageTransportTest();
956 Вызывает EmptyLinkFunctionForStaticInitializationQuicMessageTransportTest()
```

<a id="sym-317641"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingModule.cpp, строка 960 · prototype

```
IMPLEMENT_MODULE(FQuicMessagingModule,QuicMessaging)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-317642"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingPrivate.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogQuicMessaging,VeryVerbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Declares a log category for this module.
```

<a id="sym-317643"></a>

## UQuicMessagingSettings::UQuicMessagingSettings

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/QuicMessagingSettings.cpp, строка 6 · function

```
UQuicMessagingSettings::UQuicMessagingSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 6–9

```
7 Инициализирует — : Super(ObjectInitializer) , EnableTransport(true)
9 Пустое тело функции.
```

<a id="sym-317644"></a>

## FQuicDeserializedMessage::FQuicDeserializedMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicDeserializedMessage.h, строка 47 · prototype

```
FQuicDeserializedMessage::FQuicDeserializedMessage()
```

Явное объявление · строки 47–47

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-317645"></a>

## FQuicDeserializedMessage::FQuicDeserializedMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicDeserializedMessage.h, строка 52 · function

```
FQuicDeserializedMessage::FQuicDeserializedMessage(FInboundMessage InInboundMessage)
```

AST · строки 52–65

```
53 Инициализирует — : State(EQuicDeserializedMessageState::Incomplete) , InboundMessage(InInboundMessage) , Annotations(TMap<FName, FString>()) , Attachment(nullptr) , Expiration(FDateTime::UtcNow()) , MessageData(nullptr) , Recipients(TArray<FMessageAddress>()) , Scope(EMessageScope::All) , Flags(EMessageFlags::None) , Sender(FMessageAddress()) , TimeSent(FDateTime::UtcNow()) , TypeInfo(nullptr)
65 Пустое тело функции.
```

<a id="sym-317646"></a>

## FQuicDeserializedMessage::~FQuicDeserializedMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicDeserializedMessage.h, строка 68 · function

```
FQuicDeserializedMessage::~FQuicDeserializedMessage()
```

AST · строки 68–80

```
70 Если (MessageData != nullptr)
72   Если (TypeInfo.IsValid())
74     Вызывает TypeInfo->DestroyStruct(MessageData)
77   Вызывает FMemory::Free(MessageData)
78   Записывает в MessageData значение nullptr
```

<a id="sym-317647"></a>

## FQuicDeserializedMessage::GetState

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicDeserializedMessage.h, строка 87 · function

```
EQuicDeserializedMessageState FQuicDeserializedMessage::GetState() const
```

AST · строки 87–90

```
89 Возвращает State
```

<a id="sym-317648"></a>

## FQuicDeserializedMessage::UpdateState

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicDeserializedMessage.h, строка 95 · function

```
void FQuicDeserializedMessage::UpdateState(EQuicDeserializedMessageState InState)
```

Выполняет присваивание State из InState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–98

```
97 Записывает в State значение InState
```

<a id="sym-317649"></a>

## FQuicDeserializedMessage::GetInboundMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicDeserializedMessage.h, строка 103 · function

```
FInboundMessage & FQuicDeserializedMessage::GetInboundMessage()
```

Границы Ctags · строки 103–106

```
105 Возвращает InboundMessage
```

<a id="sym-317650"></a>

## FQuicDeserializedMessage::GetAnnotations

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicDeserializedMessage.h, строка 112 · function

```
const TMap<FName,FString> & FQuicDeserializedMessage::GetAnnotations() const
```

Границы Ctags · строки 112–115

```
114 Возвращает Annotations
```

<a id="sym-317651"></a>

## FQuicDeserializedMessage::GetAttachment

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicDeserializedMessage.h, строка 117 · function

```
TSharedPtr<IMessageAttachment,ESPMode::ThreadSafe> FQuicDeserializedMessage::GetAttachment() const
```

AST · строки 117–120

```
119 Возвращает Attachment
```

<a id="sym-317652"></a>

## FQuicDeserializedMessage::GetExpiration

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicDeserializedMessage.h, строка 122 · function

```
const FDateTime & FQuicDeserializedMessage::GetExpiration() const
```

Границы Ctags · строки 122–125

```
124 Возвращает Expiration
```

<a id="sym-317653"></a>

## FQuicDeserializedMessage::GetMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicDeserializedMessage.h, строка 127 · function

```
const void * FQuicDeserializedMessage::GetMessage() const
```

AST · строки 127–130

```
129 Возвращает MessageData
```

<a id="sym-317654"></a>

## FQuicDeserializedMessage::GetMessageTypeInfo

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicDeserializedMessage.h, строка 132 · function

```
const TWeakObjectPtr<UScriptStruct> & FQuicDeserializedMessage::GetMessageTypeInfo() const
```

Границы Ctags · строки 132–135

```
134 Возвращает TypeInfo
```

<a id="sym-317655"></a>

## FQuicDeserializedMessage::GetOriginalContext

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicDeserializedMessage.h, строка 137 · function

```
TSharedPtr<IMessageContext,ESPMode::ThreadSafe> FQuicDeserializedMessage::GetOriginalContext() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 137–140

```
139 Возвращает nullptr
```

<a id="sym-317656"></a>

## FQuicDeserializedMessage::GetRecipients

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicDeserializedMessage.h, строка 142 · function

```
const TArray<FMessageAddress> & FQuicDeserializedMessage::GetRecipients() const
```

Границы Ctags · строки 142–145

```
144 Возвращает Recipients
```

<a id="sym-317657"></a>

## FQuicDeserializedMessage::GetScope

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicDeserializedMessage.h, строка 147 · function

```
EMessageScope FQuicDeserializedMessage::GetScope() const
```

AST · строки 147–150

```
149 Возвращает Scope
```

<a id="sym-317658"></a>

## FQuicDeserializedMessage::GetFlags

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicDeserializedMessage.h, строка 152 · function

```
EMessageFlags FQuicDeserializedMessage::GetFlags() const
```

AST · строки 152–155

```
154 Возвращает Flags
```

<a id="sym-317659"></a>

## FQuicDeserializedMessage::GetSender

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicDeserializedMessage.h, строка 157 · function

```
const FMessageAddress & FQuicDeserializedMessage::GetSender() const
```

Границы Ctags · строки 157–160

```
159 Возвращает Sender
```

<a id="sym-317660"></a>

## FQuicDeserializedMessage::GetForwarder

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicDeserializedMessage.h, строка 162 · function

```
const FMessageAddress & FQuicDeserializedMessage::GetForwarder() const
```

Границы Ctags · строки 162–165

```
164 Возвращает Sender
```

<a id="sym-317661"></a>

## FQuicDeserializedMessage::GetSenderThread

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicDeserializedMessage.h, строка 167 · function

```
ENamedThreads::Type FQuicDeserializedMessage::GetSenderThread() const
```

AST · строки 167–170

```
169 Возвращает ENamedThreads::AnyThread
```

<a id="sym-317662"></a>

## FQuicDeserializedMessage::GetTimeForwarded

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicDeserializedMessage.h, строка 172 · function

```
const FDateTime & FQuicDeserializedMessage::GetTimeForwarded() const
```

Границы Ctags · строки 172–175

```
174 Возвращает TimeSent
```

<a id="sym-317663"></a>

## FQuicDeserializedMessage::GetTimeSent

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicDeserializedMessage.h, строка 177 · function

```
const FDateTime & FQuicDeserializedMessage::GetTimeSent() const
```

Границы Ctags · строки 177–180

```
179 Возвращает TimeSent
```

<a id="sym-317664"></a>

## FQuicSerializeMessageTask::SerializeMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicSerializationTasks.cpp, строка 24 · function

```
void FQuicSerializeMessageTask::SerializeMessage(FArchive & Archive,EQuicMessageFormat MessageFormat,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InMessageContext,const EStructSerializerBackendFlags StructSerializerBackendFlags)
```

AST · строки 24–72

```
28 Объявляет — const FName& MessageType = InMessageContext->GetMessageTypePathName().GetAssetName();
29 Операция — Archive << const_cast<FName&>(MessageType)
31 Объявляет — const FMessageAddress& Sender = InMessageContext->GetSender();
32 Операция — Archive << const_cast<FMessageAddress&>(Sender)
34 Объявляет — const TArray<FMessageAddress>& Recipients = InMessageContext->GetRecipients();
35 Операция — Archive << const_cast<TArray<FMessageAddress>&>(Recipients)
37 Объявляет — EMessageScope Scope = InMessageContext->GetScope();
38 Операция — Archive << Scope
40 Объявляет — EMessageFlags Flags = InMessageContext->GetFlags();
41 Операция — Archive << Flags
43 Объявляет — const FDateTime& TimeSent = InMessageContext->GetTimeSent();
44 Операция — Archive << const_cast<FDateTime&>(TimeSent)
46 Объявляет — const FDateTime& Expiration = InMessageContext->GetExpiration();
47 Операция — Archive << const_cast<FDateTime&>(Expiration)
49 Объявляет — int32 NumAnnotations = InMessageContext->GetAnnotations().Num();
50 Операция — Archive << NumAnnotations
52 Перебор — for (const auto& AnnotationPair : InMessageContext->GetAnnotations())
54   Операция — Archive << const_cast<FName&>(AnnotationPair.Key)
55   Операция — Archive << const_cast<FString&>(AnnotationPair.Value)
59 Вызывает check(MessageFormat == EQuicMessageFormat::CborPlatformEndianness || MessageFormat == EQuicMessageFormat::CborStandardEndianness)
62 Объявляет — uint8 Format = (uint8)(MessageFormat);
63 Операция — Archive << Format
66 Объявляет — FCborStructSerializerBackend Backend(Archive, StructSerializerBackendFlags | (MessageFormat == EQuicMessageFormat::CborStandardEndianness ? EStructSerializerBackendFlags::WriteCborStandardEndianness : EStructSerializerBackendFlags::None));
70 Вызывает FStructSerializer::Serialize(InMessageContext->GetMessage(), *InMessageContext->GetMessageTypeInfo(), Backend)
```

<a id="sym-317665"></a>

## FQuicSerializeMessageTask::DoTask

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicSerializationTasks.cpp, строка 75 · function

```
void FQuicSerializeMessageTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 75–101

```
78 Если (MessageContext->IsValid())
80   Объявляет — FMemoryWriter MemoryWriter(*SerializedMessage->GetDataPtr(), true);
82   Объявляет — FArchive& Archive = MemoryWriter;
84   Вызывает SerializeMessage(Archive, SerializedMessage->GetFormat(), MessageContext, EStructSerializerBackendFlags::Default)
87   Вызывает SerializedMessage->UpdateState(EQuicSerializedMessageState::Complete)
89 Иначе
91   Вызывает SerializedMessage->UpdateState(EQuicSerializedMessageState::Invalid)
95 Объявляет — TSharedPtr<FEvent, ESPMode::ThreadSafe> CompletionEvent = CompletionEventPtr.Pin();
97 Если (CompletionEvent.IsValid())
99   Вызывает CompletionEvent->Trigger()
```

<a id="sym-317666"></a>

## FQuicSerializeMessageTask::GetDesiredThread

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicSerializationTasks.cpp, строка 104 · function

```
ENamedThreads::Type FQuicSerializeMessageTask::GetDesiredThread()
```

AST · строки 104–107

```
106 Возвращает ENamedThreads::AnyThread
```

<a id="sym-317667"></a>

## FQuicSerializeMessageTask::GetStatId

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicSerializationTasks.cpp, строка 110 · function

```
TStatId FQuicSerializeMessageTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FQuicSerializeMessageTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FQuicSerializeMessageTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-317668"></a>

## FQuicSerializeMessageTask::GetSubsequentsMode

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicSerializationTasks.cpp, строка 116 · function

```
ESubsequentsMode::Type FQuicSerializeMessageTask::GetSubsequentsMode()
```

AST · строки 116–119

```
118 Возвращает ESubsequentsMode::FireAndForget
```

<a id="sym-317669"></a>

## FQuicDeserializeMessageTask::DeserializeMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicSerializationTasks.cpp, строка 126 · function

```
bool FQuicDeserializeMessageTask::DeserializeMessage(FMemoryReader & MessageReader)
```

AST · строки 126–284

```
131 Объявляет — FName MessageType;
132 Операция — MessageReader << MessageType
135 Записывает в DeserializedMessage->TypeInfo значение FindFirstObjectSafe<UScriptStruct>(*MessageType.ToString(), EFindFirstObjectOptions::EnsureIfAmbiguous)
137 Если (!DeserializedMessage->TypeInfo.IsValid(false, true))
139   Возвращает false
145 Операция — MessageReader << DeserializedMessage->Sender
150 Объявляет — int32 NumRecipients = 0;
151 Операция — MessageReader << NumRecipients
153 Если ((NumRecipients < 0) || (NumRecipients > QUIC_MESSAGING_MAX_RECIPIENTS))
155   Возвращает false
158 Вызывает DeserializedMessage->Recipients.Empty(NumRecipients)
160 Цикл с условием — while (0 < NumRecipients--)
162   Операция — MessageReader << DeserializedMessage->Recipients.AddDefaulted_GetRef()
168 Операция — MessageReader << DeserializedMessage->Scope
170 Если (DeserializedMessage->Scope > EMessageScope::All)
172   Возвращает false
178 Операция — MessageReader << DeserializedMessage->Flags
183 Операция — MessageReader << DeserializedMessage->TimeSent
184 Операция — MessageReader << DeserializedMessage->Expiration
189 Объявляет — int32 NumAnnotations = 0;
190 Операция — MessageReader << NumAnnotations
192 Если (NumAnnotations > QUIC_MESSAGING_MAX_ANNOTATIONS)
194   Возвращает false
197 Цикл с условием — while (0 < NumAnnotations--)
199   Объявляет — FName Key;
200   Объявляет — FString Value;
202   Операция — MessageReader << Key
203   Операция — MessageReader << Value
205   Вызывает DeserializedMessage->Annotations.Add(Key, Value)
210 Объявляет — uint8 FormatId;
211 Операция — MessageReader << FormatId
212 Объявляет — EQuicMessageFormat MessageFormat = (EQuicMessageFormat)FormatId;
215 Записывает в DeserializedMessage->MessageData значение FMemory::Malloc(DeserializedMessage->TypeInfo->GetStructureSize())
216 Вызывает DeserializedMessage->TypeInfo->InitializeStruct(DeserializedMessage->MessageData)
218 Выбор ветви — switch (MessageFormat)
221   Ветка EQuicMessageFormat::Json
224     Объявляет — FJsonStructDeserializerBackend Backend(MessageReader);
225     Объявляет — bool DeserializeResult = FStructDeserializer::Deserialize(DeserializedMessage->MessageData, *DeserializedMessage->TypeInfo, Backend);
227     Если (!DeserializeResult)
229       Вызывает UE_LOGF(LogQuicMessaging, Error, "[DeserializeMessage] Json deserialize result failed")
232     Возвращает DeserializeResult
235   Ветка EQuicMessageFormat::CborPlatformEndianness
238     Объявляет — FCborStructDeserializerBackend Backend(MessageReader, ECborEndianness::Platform);
239     Объявляет — bool DeserializeResult = FStructDeserializer::Deserialize(DeserializedMessage->MessageData, *DeserializedMessage->TypeInfo, Backend);
241     Если (!DeserializeResult)
243       Вызывает UE_LOGF(LogQuicMessaging, Error, "[DeserializeMessage] CborPlatform deserialize result failed")
246     Возвращает DeserializeResult
249   Ветка EQuicMessageFormat::CborStandardEndianness
252     Объявляет — FCborStructDeserializerBackend Backend(MessageReader, ECborEndianness::StandardCompliant);
253     Объявляет — bool DeserializeResult = FStructDeserializer::Deserialize(DeserializedMessage->MessageData, *DeserializedMessage->TypeInfo, Backend);
255     Если (!DeserializeResult)
257       Вызывает UE_LOGF(LogQuicMessaging, Error, "[DeserializeMessage] CborStandard deserialize result failed")
260     Возвращает DeserializeResult
263   Ветка EQuicMessageFormat::TaggedProperty
267     Вызывает DeserializedMessage->TypeInfo->SerializeItem(MessageReader, DeserializedMessage->MessageData, nullptr)
268     Объявляет — bool DeserializeResult = !MessageReader.GetError();
270     Если (!DeserializeResult)
272       Вызывает UE_LOGF(LogQuicMessaging, Error, "[DeserializeMessage] TaggedProperty deserialize result failed")
275     Возвращает DeserializeResult
278   Ветка default
281     Возвращает false
```

<a id="sym-317670"></a>

## FQuicDeserializeMessageTask::DoTask

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicSerializationTasks.cpp, строка 287 · function

```
void FQuicDeserializeMessageTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 287–320

```
290 Если (Data.IsValid())
292   Объявляет — FMemoryReader MessageReader(*Data.Get(), true);
293   Записывает в MessageReader.ArMaxSerializeSize значение NAME_SIZE
295   Объявляет — bool DeserializeMessageResult = DeserializeMessage(MessageReader);
297   Если (DeserializeMessageResult)
299     Вызывает DeserializedMessage->UpdateState(EQuicDeserializedMessageState::Complete)
301   Иначе
303     Вызывает DeserializedMessage->UpdateState(EQuicDeserializedMessageState::Invalid)
306   Вызывает Data.Reset()
308 Иначе
310   Вызывает DeserializedMessage->UpdateState(EQuicDeserializedMessageState::Invalid)
314 Объявляет — TSharedPtr<FEvent, ESPMode::ThreadSafe> CompletionEvent = CompletionEventPtr.Pin();
316 Если (CompletionEvent.IsValid())
318   Вызывает CompletionEvent->Trigger()
```

<a id="sym-317671"></a>

## FQuicDeserializeMessageTask::GetDesiredThread

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicSerializationTasks.cpp, строка 323 · function

```
ENamedThreads::Type FQuicDeserializeMessageTask::GetDesiredThread()
```

AST · строки 323–326

```
325 Возвращает ENamedThreads::AnyThread
```

<a id="sym-317672"></a>

## FQuicDeserializeMessageTask::GetStatId

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicSerializationTasks.cpp, строка 329 · function

```
TStatId FQuicDeserializeMessageTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FQuicDeserializeMessageTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 329–332

```
331 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FQuicDeserializeMessageTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-317673"></a>

## FQuicDeserializeMessageTask::GetSubsequentsMode

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicSerializationTasks.cpp, строка 335 · function

```
ESubsequentsMode::Type FQuicDeserializeMessageTask::GetSubsequentsMode()
```

AST · строки 335–338

```
337 Возвращает ESubsequentsMode::FireAndForget
```

<a id="sym-317674"></a>

## FQuicSerializeMessageTask::FQuicSerializeMessageTask

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicSerializationTasks.h, строка 24 · prototype

```
FQuicSerializeMessageTask::FQuicSerializeMessageTask()
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-317675"></a>

## FQuicSerializeMessageTask::FQuicSerializeMessageTask

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicSerializationTasks.h, строка 33 · function

```
FQuicSerializeMessageTask::FQuicSerializeMessageTask(TSharedRef<IMessageContext,ESPMode::ThreadSafe> InMessageContext,TSharedPtr<FQuicSerializedMessage,ESPMode::ThreadSafe> InSerializedMessage,TSharedPtr<FEvent,ESPMode::ThreadSafe> InCompletionEvent)
```

AST · строки 33–40

```
37 Инициализирует — : MessageContext(InMessageContext) , SerializedMessage(InSerializedMessage) , CompletionEventPtr(InCompletionEvent)
40 Пустое тело функции.
```

<a id="sym-317676"></a>

## FQuicSerializeMessageTask::SerializeMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicSerializationTasks.h, строка 52 · prototype

```
void FQuicSerializeMessageTask::SerializeMessage(FArchive & Archive,EQuicMessageFormat MessageFormat,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InMessageContext,const EStructSerializerBackendFlags StructSerializerBackendFlags)
```

[Разбор связанной реализации](symbols-0318.md#sym-317664)

Комментарий исходника

```
Serializes the message.

@param Archive The archive where data will be stored
@param MessageFormat The message format
@param InMessageContext Shared ref of the message context
@param StructSerializerBackendFlags Flags for the struct serializer backend
```

<a id="sym-317677"></a>

## FQuicSerializeMessageTask::DoTask

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicSerializationTasks.h, строка 64 · prototype

```
void FQuicSerializeMessageTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-0318.md#sym-317665)

Комментарий исходника

```
Performs the actual task.

@param CurrentThread The thread that this task is executing on
@param MyCompletionGraphEvent The completion event
```

<a id="sym-317678"></a>

## FQuicSerializeMessageTask::GetDesiredThread

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicSerializationTasks.h, строка 72 · prototype

```
ENamedThreads::Type FQuicSerializeMessageTask::GetDesiredThread()
```

[Разбор связанной реализации](symbols-0318.md#sym-317666)

Комментарий исходника

```
Returns the name of the thread that this task should run on.

@return The thread name
```

<a id="sym-317679"></a>

## FQuicSerializeMessageTask::GetStatId

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicSerializationTasks.h, строка 79 · prototype

```
TStatId FQuicSerializeMessageTask::GetStatId() const
```

[Разбор связанной реализации](symbols-0318.md#sym-317667)

Комментарий исходника

```
Gets the task's stats tracking identifier.

@return Stats identifier
```

<a id="sym-317680"></a>

## FQuicSerializeMessageTask::GetSubsequentsMode

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicSerializationTasks.h, строка 86 · prototype

```
ESubsequentsMode::Type FQuicSerializeMessageTask::GetSubsequentsMode()
```

[Разбор связанной реализации](symbols-0318.md#sym-317668)

Комментарий исходника

```
Gets the mode for tracking subsequent tasks.

@return Always track subsequent tasks
```

<a id="sym-317681"></a>

## FQuicDeserializeMessageTask::FQuicDeserializeMessageTask

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicSerializationTasks.h, строка 107 · prototype

```
FQuicDeserializeMessageTask::FQuicDeserializeMessageTask()
```

Явное объявление · строки 107–107

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-317682"></a>

## FQuicDeserializeMessageTask::FQuicDeserializeMessageTask

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicSerializationTasks.h, строка 116 · function

```
FQuicDeserializeMessageTask::FQuicDeserializeMessageTask(TSharedPtr<TArray<uint8>,ESPMode::ThreadSafe> InData,TSharedPtr<FQuicDeserializedMessage,ESPMode::ThreadSafe> InDeserializedMessage,TSharedPtr<FEvent,ESPMode::ThreadSafe> InCompletionEvent)
```

AST · строки 116–123

```
120 Инициализирует — : Data(InData) , DeserializedMessage(InDeserializedMessage) , CompletionEventPtr(InCompletionEvent)
123 Пустое тело функции.
```

<a id="sym-317683"></a>

## FQuicDeserializeMessageTask::DeserializeMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicSerializationTasks.h, строка 132 · prototype

```
bool FQuicDeserializeMessageTask::DeserializeMessage(FMemoryReader & MessageReader)
```

[Разбор связанной реализации](symbols-0318.md#sym-317669)

Комментарий исходника

```
Deserializes the message.

@param MessageReader The already initialized message reader
```

<a id="sym-317684"></a>

## FQuicDeserializeMessageTask::DoTask

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicSerializationTasks.h, строка 142 · prototype

```
void FQuicDeserializeMessageTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-0318.md#sym-317670)

Комментарий исходника

```
Performs the actual task.

@param CurrentThread The thread that this task is executing on
@param MyCompletionGraphEvent The completion event
```

<a id="sym-317685"></a>

## FQuicDeserializeMessageTask::GetDesiredThread

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicSerializationTasks.h, строка 150 · prototype

```
ENamedThreads::Type FQuicDeserializeMessageTask::GetDesiredThread()
```

[Разбор связанной реализации](symbols-0318.md#sym-317671)

Комментарий исходника

```
Returns the name of the thread that this task should run on.

@return The thread name
```

<a id="sym-317686"></a>

## FQuicDeserializeMessageTask::GetStatId

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicSerializationTasks.h, строка 157 · prototype

```
TStatId FQuicDeserializeMessageTask::GetStatId() const
```

[Разбор связанной реализации](symbols-0318.md#sym-317672)

Комментарий исходника

```
Gets the task's stats tracking identifier.

@return Stats identifier
```

<a id="sym-317687"></a>

## FQuicDeserializeMessageTask::GetSubsequentsMode

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicSerializationTasks.h, строка 164 · prototype

```
ESubsequentsMode::Type FQuicDeserializeMessageTask::GetSubsequentsMode()
```

[Разбор связанной реализации](symbols-0318.md#sym-317673)

Комментарий исходника

```
Gets the mode for tracking subsequent tasks.

@return Always track subsequent tasks
```

<a id="sym-317688"></a>

## FQuicSerializedMessage::FQuicSerializedMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicSerializedMessage.h, строка 42 · prototype

```
FQuicSerializedMessage::FQuicSerializedMessage()
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-317689"></a>

## FQuicSerializedMessage::FQuicSerializedMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicSerializedMessage.h, строка 45 · function

```
FQuicSerializedMessage::FQuicSerializedMessage(EQuicMessageFormat InMessageFormat,EMessageFlags InFlags,TArray<FGuid> InRecipients,EQuicMessageType InMessageType,TSharedPtr<TArray<uint8>,ESPMode::ThreadSafe> InDataPtr,TSharedRef<IMessageContext,ESPMode::ThreadSafe> InMessageContext)
```

AST · строки 45–56

```
49 Инициализирует — : DataPtr(InDataPtr) , MessageContext(InMessageContext) , State(EQuicSerializedMessageState::Incomplete) , Flags(InFlags) , Format(InMessageFormat) , Recipients(InRecipients) , MessageType(InMessageType)
56 Пустое тело функции.
```

<a id="sym-317690"></a>

## FQuicSerializedMessage::GetDataPtr

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicSerializedMessage.h, строка 63 · function

```
TSharedPtr<TArray<uint8>,ESPMode::ThreadSafe> FQuicSerializedMessage::GetDataPtr()
```

AST · строки 63–66

```
65 Возвращает DataPtr
```

<a id="sym-317691"></a>

## FQuicSerializedMessage::GetMessageContext

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicSerializedMessage.h, строка 71 · function

```
TSharedRef<IMessageContext,ESPMode::ThreadSafe> FQuicSerializedMessage::GetMessageContext()
```

AST · строки 71–74

```
73 Возвращает MessageContext
```

<a id="sym-317692"></a>

## FQuicSerializedMessage::GetState

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicSerializedMessage.h, строка 79 · function

```
EQuicSerializedMessageState FQuicSerializedMessage::GetState() const
```

AST · строки 79–82

```
81 Возвращает State
```

<a id="sym-317693"></a>

## FQuicSerializedMessage::UpdateState

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicSerializedMessage.h, строка 87 · function

```
void FQuicSerializedMessage::UpdateState(EQuicSerializedMessageState InState)
```

Выполняет присваивание State из InState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 87–90

```
89 Записывает в State значение InState
```

<a id="sym-317694"></a>

## FQuicSerializedMessage::GetFlags

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicSerializedMessage.h, строка 95 · function

```
EMessageFlags FQuicSerializedMessage::GetFlags() const
```

AST · строки 95–98

```
97 Возвращает Flags
```

<a id="sym-317695"></a>

## FQuicSerializedMessage::GetFormat

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicSerializedMessage.h, строка 103 · function

```
EQuicMessageFormat FQuicSerializedMessage::GetFormat() const
```

AST · строки 103–106

```
105 Возвращает Format
```

<a id="sym-317696"></a>

## FQuicSerializedMessage::GetRecipients

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicSerializedMessage.h, строка 111 · function

```
TArray<FGuid> FQuicSerializedMessage::GetRecipients() const
```

AST · строки 111–114

```
113 Возвращает Recipients
```

<a id="sym-317697"></a>

## FQuicSerializedMessage::GetMessageType

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Serialization/QuicSerializedMessage.h, строка 119 · function

```
EQuicMessageType FQuicSerializedMessage::GetMessageType() const
```

AST · строки 119–122

```
121 Возвращает MessageType
```

<a id="sym-317698"></a>

## FQuicTestUtils::GetQuicFeature

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Tests/QuicMessageTransportTest.cpp, строка 33 · function

```
IQuicNetworkMessagingExtension * FQuicTestUtils::GetQuicFeature()
```

AST · строки 33–51

```
35 Объявляет — TArray<INetworkMessagingExtension*> Features = IModularFeatures::Get() .GetModularFeatureImplementations<INetworkMessagingExtension>( INetworkMessagingExtension::ModularFeatureName);
39 Перебор — for (const auto Feature : Features)
41   Если (Feature->GetName() == "QuicMessaging")
43     Объявляет — IQuicNetworkMessagingExtension* QuicFeature = static_cast<IQuicNetworkMessagingExtension*>(Feature);
46     Возвращает QuicFeature
50 Возвращает nullptr
```

<a id="sym-317699"></a>

## FQuicTestUtils::WrapMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Tests/QuicMessageTransportTest.cpp, строка 54 · function

```
TSharedRef<FQuicMetaMessageContext> FQuicTestUtils::WrapMessage(T * Message)
```

AST · строки 54–60

```
56 Объявляет — TSharedRef<FQuicMetaMessageContext> Context = MakeShared<FQuicMetaMessageContext>(Message);
59 Возвращает Context
```

<a id="sym-317700"></a>

## FQuicTestUtils::GetAuthPayload

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Tests/QuicMessageTransportTest.cpp, строка 62 · function

```
FString FQuicTestUtils::GetAuthPayload()
```

Возвращает результат TEXT с аргументами "1234567890". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает TEXT("1234567890")
```

<a id="sym-317701"></a>

## FQuicMessageTransportTestState::FQuicMessageTransportTestState

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Tests/QuicMessageTransportTest.cpp, строка 79 · function

```
FQuicMessageTransportTestState::FQuicMessageTransportTestState(FAutomationTestBase & Test,const bool bInIsClient,const TSharedRef<FQuicEndpointConfig> InEndpointConfig,const bool bInEchoEndpoint,TArray<FIPv4Endpoint> InStaticEndpoints)
```

AST · строки 79–87

```
83 Инициализирует — : bEchoEndpoint(bInEchoEndpoint) , Transport(MakeShared<FQuicMessageTransport, ESPMode::ThreadSafe>( bInIsClient, InEndpointConfig, MoveTemp(InStaticEndpoints)))
86 Пустое тело функции.
```

<a id="sym-317702"></a>

## FQuicMessageTransportTestState::~FQuicMessageTransportTestState

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Tests/QuicMessageTransportTest.cpp, строка 89 · function

```
FQuicMessageTransportTestState::~FQuicMessageTransportTestState()
```

AST · строки 89–91

```
90 Пустое тело функции.
```

<a id="sym-317703"></a>

## FQuicMessageTransportTestState::Start

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Tests/QuicMessageTransportTest.cpp, строка 95 · function

```
bool FQuicMessageTransportTestState::Start()
```

AST · строки 95–101

```
97 Вызывает Transport->OnMetaMessageReceived().AddRaw( this, &FQuicMessageTransportTestState::OnQuicMetaMessageReceived)
100 Возвращает Transport->StartTransport(*this)
```

<a id="sym-317704"></a>

## FQuicMessageTransportTestState::Stop

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Tests/QuicMessageTransportTest.cpp, строка 103 · function

```
void FQuicMessageTransportTestState::Stop() const
```

AST · строки 103–108

```
105 Вызывает Transport->OnMetaMessageReceived().RemoveAll(this)
107 Вызывает Transport->StopTransport()
```

<a id="sym-317705"></a>

## FQuicMessageTransportTestState::AddClient

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Tests/QuicMessageTransportTest.cpp, строка 112 · function

```
void FQuicMessageTransportTestState::AddClient(const FIPv4Endpoint & RemoteEndpoint) const
```

Передаёт управление Transport->AddStaticEndpoint с аргументами RemoteEndpoint. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает Transport->AddStaticEndpoint(RemoteEndpoint)
```

<a id="sym-317706"></a>

## FQuicMessageTransportTestState::RemoveClient

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Tests/QuicMessageTransportTest.cpp, строка 117 · function

```
void FQuicMessageTransportTestState::RemoveClient(const FIPv4Endpoint & RemoteEndpoint) const
```

Передаёт управление Transport->RemoveStaticEndpoint с аргументами RemoteEndpoint. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает Transport->RemoveStaticEndpoint(RemoteEndpoint)
```

<a id="sym-317707"></a>

## FQuicMessageTransportTestState::SetNodeAuthenticated

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Tests/QuicMessageTransportTest.cpp, строка 122 · function

```
void FQuicMessageTransportTestState::SetNodeAuthenticated(const FGuid & NodeId) const
```

Передаёт управление Transport->SetNodeAuthenticated с аргументами NodeId. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает Transport->SetNodeAuthenticated(NodeId)
```

<a id="sym-317708"></a>

## FQuicMessageTransportTestState::BroadcastMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Tests/QuicMessageTransportTest.cpp, строка 127 · function

```
void FQuicMessageTransportTestState::BroadcastMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context) const
```

AST · строки 127–133

```
130 Объявляет — const TArray<FGuid> Recipients;
132 Вызывает Transport->TransportMessage(Context, Recipients)
```

<a id="sym-317709"></a>

## FQuicMessageTransportTestState::SendMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Tests/QuicMessageTransportTest.cpp, строка 135 · function

```
void FQuicMessageTransportTestState::SendMessage(const FGuid & NodeId,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context) const
```

AST · строки 135–142

```
138 Объявляет — TArray<FGuid> Recipients;
139 Вызывает Recipients.Add(NodeId)
141 Вызывает Transport->TransportMessage(Context, Recipients)
```

<a id="sym-317710"></a>

## FQuicMessageTransportTestState::SendAuthMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Tests/QuicMessageTransportTest.cpp, строка 144 · function

```
void FQuicMessageTransportTestState::SendAuthMessage(const FGuid & NodeId,const FString & Payload) const
```

AST · строки 144–155

```
146 Объявляет — FQuicAuthMessage* AuthMessage = FMessageEndpoint::MakeMessage<FQuicAuthMessage>();
149 Записывает в AuthMessage->Payload значение Payload
151 Объявляет — const TSharedRef<FQuicMetaMessageContext> Context = FQuicTestUtils::WrapMessage(AuthMessage);
154 Вызывает Transport->TransportAuthMessage(Context, NodeId)
```

<a id="sym-317711"></a>

## FQuicMessageTransportTestState::TransportAuthMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Tests/QuicMessageTransportTest.cpp, строка 157 · function

```
void FQuicMessageTransportTestState::TransportAuthMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const FGuid & Recipient) const
```

Передаёт управление Transport->TransportAuthMessage с аргументами Context, Recipient. Сам вызов записан как отдельная инструкция.

AST · строки 157–162

```
161 Вызывает Transport->TransportAuthMessage(Context, Recipient)
```

<a id="sym-317712"></a>

## FQuicMessageTransportTestState::OnQuicAuthMessageReceived

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Tests/QuicMessageTransportTest.cpp, строка 166 · function

```
void FQuicMessageTransportTestState::OnQuicAuthMessageReceived(const FGuid LocalNodeId,const TSharedRef<IMessageContext> & Context)
```

AST · строки 166–199

```
169 Объявляет — const FQuicAuthMessage* AuthMessage = static_cast<const FQuicAuthMessage*>(Context->GetMessage());
172 Если (!AuthMessage)
174   Вызывает UE_LOGF(LogTemp, Error, "[QuicMessageTest::OnQuicMetaMessageReceived] " "AuthMessage ptr not valid.")
178   Завершает вызов без значения
181 Объявляет — const bool bAuthSuccessful = AuthMessage->Payload == FQuicTestUtils::GetAuthPayload();
185 Если (bAuthSuccessful)
187   Вызывает SetNodeAuthenticated(LocalNodeId)
190 Объявляет — FQuicAuthResponseMessage* AuthResponseMessage = FMessageEndpoint::MakeMessage<FQuicAuthResponseMessage>();
193 Записывает в AuthResponseMessage->bAuthSuccessful значение bAuthSuccessful
195 Объявляет — const TSharedRef<FQuicMetaMessageContext> ResponseContext = FQuicTestUtils::WrapMessage(AuthResponseMessage);
198 Вызывает Transport->TransportAuthResponseMessage(ResponseContext, LocalNodeId)
```

<a id="sym-317713"></a>

## FQuicMessageTransportTestState::OnQuicAuthResponseMessageReceived

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Tests/QuicMessageTransportTest.cpp, строка 201 · function

```
void FQuicMessageTransportTestState::OnQuicAuthResponseMessageReceived(const FGuid LocalNodeId,const TSharedRef<IMessageContext> & Context)
```

AST · строки 201–224

```
204 Объявляет — const FQuicAuthResponseMessage* AuthResponseMessage = static_cast<const FQuicAuthResponseMessage*>(Context->GetMessage());
207 Если (!AuthResponseMessage)
209   Вызывает UE_LOGF(LogTemp, Error, "[QuicMessageTest::OnQuicMetaMessageReceived] " "AuthResponseMessage ptr not valid.")
213   Завершает вызов без значения
216 Записывает в bIsAuthenticated значение AuthResponseMessage->bAuthSuccessful
218 Если (!bIsAuthenticated)
220   Вызывает UE_LOGF(LogTemp, Error, "[QuicMessageTest::OnQuicAuthResponseMessageReceived] " "Authentication failed. Reason: %ls", *AuthResponseMessage->Reason)
```

<a id="sym-317714"></a>

## FQuicMessageTransportTestState::OnQuicMetaMessageReceived

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Tests/QuicMessageTransportTest.cpp, строка 226 · function

```
void FQuicMessageTransportTestState::OnQuicMetaMessageReceived(const FGuid LocalNodeId,const TSharedRef<IMessageContext> & Context)
```

AST · строки 226–243

```
229 Если (!Context->IsValid())
231   Завершает вызов без значения
234 Если (Context->GetMessageTypeInfo() ->IsChildOf(FQuicAuthMessage::StaticStruct()))
237   Вызывает OnQuicAuthMessageReceived(LocalNodeId, Context)
239 Иначе
241   Вызывает OnQuicAuthResponseMessageReceived(LocalNodeId, Context)
```

<a id="sym-317715"></a>

## FQuicMessageTransportTestState::GetEndpoints

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Tests/QuicMessageTransportTest.cpp, строка 247 · function

```
TArray<FIPv4Endpoint> FQuicMessageTransportTestState::GetEndpoints() const
```

Возвращает результат Transport->GetKnownEndpoints без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает Transport->GetKnownEndpoints()
```

<a id="sym-317716"></a>

## FQuicMessageTransportTestState::GetNodeId

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Tests/QuicMessageTransportTest.cpp, строка 252 · function

```
TOptional<FGuid> FQuicMessageTransportTestState::GetNodeId(const FString & RemoteEndpoint) const
```

AST · строки 252–265

```
254 Объявляет — FIPv4Endpoint ParsedRemoteEndpoint;
256 Если (!FIPv4Endpoint::Parse(RemoteEndpoint, ParsedRemoteEndpoint))
258   Вызывает UE_LOGF(LogTemp, Error, "[QuicMessageTest::GetNodeId] Endpoint string could not be parsed.")
261   Возвращает TOptional<FGuid>()
264 Возвращает Transport->GetNodeId(ParsedRemoteEndpoint)
```

<a id="sym-317717"></a>

## FQuicMessageTransportTestState::GetDiscoveredNodes

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Tests/QuicMessageTransportTest.cpp, строка 267 · function

```
const TArray<FGuid> & FQuicMessageTransportTestState::GetDiscoveredNodes() const
```

Границы Ctags · строки 267–270

```
269 Возвращает DiscoveredNodes
```

<a id="sym-317718"></a>

## FQuicMessageTransportTestState::GetLostNodes

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Tests/QuicMessageTransportTest.cpp, строка 272 · function

```
const TArray<FGuid> FQuicMessageTransportTestState::GetLostNodes() const
```

AST · строки 272–275

```
274 Возвращает LostNodes
```

<a id="sym-317719"></a>

## FQuicMessageTransportTestState::GetNumReceivedMessages

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Tests/QuicMessageTransportTest.cpp, строка 277 · function

```
int32 FQuicMessageTransportTestState::GetNumReceivedMessages() const
```

AST · строки 277–280

```
279 Возвращает NumReceivedMessages
```

<a id="sym-317720"></a>

## FQuicMessageTransportTestState::IsAuthenticated

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Tests/QuicMessageTransportTest.cpp, строка 282 · function

```
bool FQuicMessageTransportTestState::IsAuthenticated() const
```

AST · строки 282–285

```
284 Возвращает bIsAuthenticated
```

<a id="sym-317721"></a>

## FQuicMessageTransportTestState::DiscoverTransportNode

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Tests/QuicMessageTransportTest.cpp, строка 291 · function

```
void FQuicMessageTransportTestState::DiscoverTransportNode(const FGuid & NodeId)
```

Передаёт управление DiscoveredNodes.Add с аргументами NodeId. Сам вызов записан как отдельная инструкция.

AST · строки 291–294

```
293 Вызывает DiscoveredNodes.Add(NodeId)
```

<a id="sym-317722"></a>

## FQuicMessageTransportTestState::ForgetTransportNode

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Tests/QuicMessageTransportTest.cpp, строка 296 · function

```
void FQuicMessageTransportTestState::ForgetTransportNode(const FGuid & NodeId)
```

Передаёт управление LostNodes.Add с аргументами NodeId. Сам вызов записан как отдельная инструкция.

AST · строки 296–299

```
298 Вызывает LostNodes.Add(NodeId)
```

<a id="sym-317723"></a>

## FQuicMessageTransportTestState::ReceiveTransportMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Tests/QuicMessageTransportTest.cpp, строка 301 · function

```
void FQuicMessageTransportTestState::ReceiveTransportMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const FGuid & NodeId)
```

AST · строки 301–311

```
305 Вызывает FPlatformAtomics::InterlockedIncrement(&NumReceivedMessages)
307 Если (bEchoEndpoint)
309   Вызывает SendMessage(NodeId, Context)
```

<a id="sym-317724"></a>

## FQuicMessageTransportTest::RunTest

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Tests/QuicMessageTransportTest.cpp, строка 330 · function

```
bool FQuicMessageTransportTest::RunTest(const FString & Parameters)
```

AST · строки 330–669

```
332 Объявляет — const FIPv4Endpoint ServerEndpoint(FIPv4Address::Any, 9977);
333 Объявляет — const FIPv4Endpoint ClientEndpoint(FIPv4Address(127, 0, 0, 1), 9977);
335 Объявляет — const FGuid ServerGuid = FGuid::NewGuid();
336 Объявляет — const FGuid ClientGuid = FGuid::NewGuid();
338 Объявляет — const int32 NumTestMessages = 1000;
340 Объявляет — const TArray<FIPv4Endpoint> StaticEndpoints;
343 Объявляет — TSharedRef<FQuicServerConfig> ServerConfig = MakeShared<FQuicServerConfig>();
346 Записывает в ServerConfig->Endpoint значение ServerEndpoint
347 Записывает в ServerConfig->LocalNodeId значение ServerGuid
348 Записывает в ServerConfig->EncryptionMode значение EEncryptionMode::Enabled
349 Записывает в ServerConfig->DiscoveryTimeoutSec значение 0
350 Записывает в ServerConfig->Certificate значение ""
351 Записывает в ServerConfig->PrivateKey значение ""
352 Записывает в ServerConfig->MaxAuthenticationMessageSize значение 8 * 1024
353 Записывает в ServerConfig->AuthenticationMode значение EAuthenticationMode::Enabled
354 Записывает в ServerConfig->ConnCooldownMode значение EConnectionCooldownMode::Enabled
355 Записывает в ServerConfig->ConnCooldownMaxAttempts значение 5
356 Записывает в ServerConfig->ConnCooldownPeriodSec значение 30
357 Записывает в ServerConfig->ConnCooldownSec значение 30
358 Записывает в ServerConfig->ConnCooldownMaxSec значение 3600
362 Объявляет — const TSharedPtr<FQuicMessageTransportTestState> ServerTransport = MakeShared<FQuicMessageTransportTestState>( *this, // Test false, // bInIsClient ServerConfig, // EndpointConfig true, // bInEchoEndpoint StaticEndpoints // StaticEndpoints );
372 Объявляет — TSharedRef<FQuicClientConfig> ClientConfig = MakeShared<FQuicClientConfig>();
375 Записывает в ClientConfig->Endpoint значение ClientEndpoint
376 Записывает в ClientConfig->LocalNodeId значение ClientGuid
377 Записывает в ClientConfig->EncryptionMode значение EEncryptionMode::Enabled
378 Записывает в ClientConfig->DiscoveryTimeoutSec значение 0
379 Записывает в ClientConfig->ClientVerificationMode значение EQuicClientVerificationMode::Pass
383 Объявляет — const TSharedPtr<FQuicMessageTransportTestState> ClientTransport = MakeShared<FQuicMessageTransportTestState>( *this, // Test true, // bInIsClient ClientConfig, // EndpointConfig false, // bInEchoEndpoint StaticEndpoints // StaticEndpoints );
394 Вызывает AddInfo(TEXT("Starting server ..."))
396 Вызывает ServerTransport->Start()
398 Вызывает AddInfo(TEXT("Starting client ..."))
400 Вызывает ClientTransport->Start()
401 Вызывает ClientTransport->AddClient(ClientEndpoint)
403 Вызывает AddInfo(TEXT("Server and client should be up and running."))
413 Вызывает AddInfo(TEXT("Checking server and client discovery ..."))
415 Объявляет — const FTimespan MaxCheckDuration = FTimespan::FromSeconds(10);
416 Объявляет — const FDateTime CheckStart = FDateTime::UtcNow();
418 Цикл с условием — while (((ServerTransport->GetDiscoveredNodes().Num() < 1) || (ClientTransport->GetDiscoveredNodes().Num() < 1)) && (FDateTime::UtcNow() < (CheckStart + MaxCheckDuration)))
422   Вызывает FPlatformProcess::Sleep(0.0f)
425 Вызывает TestTrue( TEXT("Server must discover exactly one node."), ServerTransport->GetDiscoveredNodes().Num() == 1)
429 Вызывает TestTrue( TEXT("Client must discover exactly one node."), ClientTransport->GetDiscoveredNodes().Num() == 1)
433 Если (!ServerTransport->GetDiscoveredNodes().Contains(ClientGuid))
435   Вызывает AddError(TEXT("Server did not discover client."))
438 Если (!ClientTransport->GetDiscoveredNodes().Contains(ServerGuid))
440   Вызывает AddError(TEXT("Client did not discover server."))
443 Если (HasAnyErrors())
445   Возвращает false
448 Вызывает AddInfo(TEXT("Client and server discovered each other."))
460 Вызывает AddInfo(TEXT("Sending authentication message ..."))
462 Вызывает ClientTransport->SendAuthMessage(ServerGuid, FQuicTestUtils::GetAuthPayload())
464 Вызывает AddInfo(TEXT("Sent authentication message. Waiting for response ..."))
466 Объявляет — const FTimespan MaxCheckDuration = FTimespan::FromSeconds(10);
467 Объявляет — const FDateTime CheckStart = FDateTime::UtcNow();
469 Цикл с условием — while ((!ClientTransport->IsAuthenticated()) && (FDateTime::UtcNow() < (CheckStart + MaxCheckDuration)))
472   Вызывает FPlatformProcess::Sleep(0.0f)
475 Если (!ClientTransport->IsAuthenticated())
477   Вызывает AddError(TEXT("Client was not authenticated."))
480 Если (HasAnyErrors())
482   Возвращает false
485 Вызывает AddInfo(TEXT("Client is authenticated and can send normal messages now."))
496 Объявляет — const int32 MessageSize = 1024;
498 Вызывает AddInfo(TEXT("Sending small test messages to server ..."))
500 Цикл — for (int32 Count = 0; Count < NumTestMessages; ++Count)
502   Объявляет — FQuicMockMessage* MockMessage = FMessageEndpoint::MakeMessage<FQuicMockMessage>(MessageSize);
505   Объявляет — const TSharedRef<FQuicMetaMessageContext> Context = FQuicTestUtils::WrapMessage(MockMessage);
508   Вызывает ClientTransport->SendMessage(ServerGuid, Context)
511 Вызывает AddInfo(TEXT("Test messages sent to server. Waiting to receive them ..."))
513 Объявляет — const FTimespan MaxCheckDuration = FTimespan::FromSeconds(30);
514 Объявляет — const FDateTime CheckStart = FDateTime::UtcNow();
516 Цикл с условием — while (((ServerTransport->GetNumReceivedMessages() < NumTestMessages) || (ClientTransport->GetNumReceivedMessages() < NumTestMessages)) && (FDateTime::UtcNow() < (CheckStart + MaxCheckDuration)))
520   Вызывает FPlatformProcess::Sleep(0.0f)
523 Если (ServerTransport->GetNumReceivedMessages() != NumTestMessages)
525   Вызывает AddError(TEXT("Server did not receive all test messages."))
529 Если (ClientTransport->GetNumReceivedMessages() != NumTestMessages)
531   Вызывает AddError(TEXT("Client did not receive all test messages."))
534 Если (HasAnyErrors())
536   Возвращает false
539 Вызывает AddInfo(TEXT("All endpoints received all small test messages."))
550 Объявляет — const int32 MessageSize = 100 * 1024 * 1024;
551 Объявляет — const int32 ExpectedReceivedMessages = NumTestMessages + 1;
553 Вызывает AddInfo(TEXT("Sending large test message to the server ..."))
555 Объявляет — FQuicMockMessage* MockMessage = FMessageEndpoint::MakeMessage<FQuicMockMessage>(MessageSize);
558 Объявляет — const TSharedRef<FQuicMetaMessageContext> Context = FQuicTestUtils::WrapMessage(MockMessage);
561 Вызывает ClientTransport->SendMessage(ServerGuid, Context)
563 Вызывает AddInfo(TEXT("Large test message sent to the server. " "Waiting to receive it on all endpoints ..."))
566 Объявляет — const FTimespan MaxCheckDuration = FTimespan::FromSeconds(60);
567 Объявляет — const FDateTime CheckStart = FDateTime::UtcNow();
569 Цикл с условием — while (((ServerTransport->GetNumReceivedMessages() < ExpectedReceivedMessages) || (ClientTransport->GetNumReceivedMessages() < ExpectedReceivedMessages)) && (FDateTime::UtcNow() < (CheckStart + MaxCheckDuration)))
573   Вызывает FPlatformProcess::Sleep(0.0f)
576 Если (ServerTransport->GetNumReceivedMessages() != ExpectedReceivedMessages)
578   Вызывает AddError(TEXT("Server did not receive large test message."))
582 Если (ClientTransport->GetNumReceivedMessages() != ExpectedReceivedMessages)
584   Вызывает AddError(TEXT("Client did not receive large test message."))
587 Если (HasAnyErrors())
589   Возвращает false
592 Вызывает AddInfo(TEXT("All endpoints received the large test message."))
597 Вызывает ClientTransport->RemoveClient(ClientEndpoint)
598 Вызывает ClientTransport->Stop()
600 Вызывает FPlatformProcess::Sleep(3.0f)
604 Объявляет — const FGuid AnotherClientGuid = FGuid::NewGuid();
605 Записывает в ClientConfig->LocalNodeId значение AnotherClientGuid
608 Объявляет — const TSharedPtr<FQuicMessageTransportTestState> ClientTransportNoAuth = MakeShared<FQuicMessageTransportTestState>( *this, // Test true, // bInIsClient ClientConfig, // EndpointConfig false, // bInEchoEndpoint StaticEndpoints // StaticEndpoints );
625 Вызывает AddInfo(TEXT("Connecting with another client ..."))
627 Вызывает ClientTransportNoAuth->Start()
628 Вызывает ClientTransportNoAuth->AddClient(ClientEndpoint)
630 Вызывает FPlatformProcess::Sleep(3.0f)
632 Если (!ServerTransport->GetDiscoveredNodes().Contains(AnotherClientGuid))
634   Вызывает AddError(TEXT("Server did not discover new client."))
637 Объявляет — const int32 MessageSize = 2048;
638 Объявляет — const int32 ExpectedReceivedMessages = NumTestMessages + 2;
640 Вызывает AddExpectedError(TEXT("Unauthenticated handler sending data"))
642 Вызывает AddInfo(TEXT("Sending unauthenticated test message to the server ..."))
644 Объявляет — FQuicMockMessage* MockMessage = FMessageEndpoint::MakeMessage<FQuicMockMessage>(MessageSize);
647 Объявляет — const TSharedRef<FQuicMetaMessageContext> Context = FQuicTestUtils::WrapMessage(MockMessage);
650 Вызывает ClientTransportNoAuth->SendMessage(ServerGuid, Context)
652 Вызывает AddInfo(TEXT("Unauthenticated test message sent to the server."))
654 Вызывает FPlatformProcess::Sleep(3.0f)
656 Вызывает TestFalse( TEXT("Server shouldn't receive unauthenticated message."), ServerTransport->GetNumReceivedMessages() == ExpectedReceivedMessages)
660 Если (HasAnyErrors())
662   Возвращает false
665 Вызывает AddInfo(TEXT("Server did not receive unauthenticated message."))
668 Возвращает true
```

<a id="sym-317725"></a>

## EmptyLinkFunctionForStaticInitializationQuicMessageTransportTest

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Tests/QuicMessageTransportTest.cpp, строка 672 · function

```
void EmptyLinkFunctionForStaticInitializationQuicMessageTransportTest()
```

AST · строки 672–676

```
673 Пустое тело функции.
```

<a id="sym-317726"></a>

## FQuicMockMessage::FQuicMockMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Tests/QuicMessagingTestTypes.h, строка 19 · function

```
FQuicMockMessage::FQuicMockMessage()
```

Передаёт управление Data.AddUninitialized с аргументами 64. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает Data.AddUninitialized(64)
```

<a id="sym-317727"></a>

## FQuicMockMessage::FQuicMockMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Tests/QuicMessagingTestTypes.h, строка 24 · function

```
FQuicMockMessage::FQuicMockMessage(int32 DataSize)
```

Передаёт управление Data.AddUninitialized с аргументами DataSize. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает Data.AddUninitialized(DataSize)
```

<a id="sym-317728"></a>

## UE::Private::MessageProcessor::OnOutboundUpdated

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.cpp, строка 32 · function

```
FOnOutboundTransferDataUpdated & UE::Private::MessageProcessor::OnOutboundUpdated()
```

Границы Ctags · строки 32–36

```
34 Объявляет — static FOnOutboundTransferDataUpdated OnTransferUpdated;
35 Возвращает OnTransferUpdated
```

<a id="sym-317729"></a>

## UE::Private::MessageProcessor::OnInboundUpdated

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.cpp, строка 38 · function

```
FOnInboundTransferDataUpdated & UE::Private::MessageProcessor::OnInboundUpdated()
```

Границы Ctags · строки 38–42

```
40 Объявляет — static FOnInboundTransferDataUpdated OnTransferUpdated;
41 Возвращает OnTransferUpdated
```

<a id="sym-317730"></a>

## FQuicMessageProcessor::FQuicMessageProcessor

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.cpp, строка 47 · function

```
FQuicMessageProcessor::FQuicMessageProcessor()
```

AST · строки 47–74

```
48 Инициализирует — : bStopping(false) , bIsInitialized(false) , MessageFormat(GetDefault<UQuicMessagingSettings>()->MessageFormat) , Thread(nullptr) , SerializeWorkEvent(nullptr) , DeserializeWorkEvent(nullptr) , bUpdatingSerialization(false) , PendingSerializeMessages(TMap<uint32, FQuicSerializedMessagePtr>()) , PendingDeserializeMessages(TMap<uint32, FQuicDeserializedMessagePtr>()) , SerializeMessagesQueue(TQueue<FQuicSerializedMessagePtr>()) , DeserializeMessagesQueue(TQueue<FQuicDeserializedMessagePtr>())
60 Записывает в SerializeWorkEvent значение MakeShareable(FPlatformProcess::GetSynchEventFromPool(), [](FEvent* EventToDelete) { FPlatformProcess::ReturnSynchEventToPool(EventToDelete); })
65 Записывает в DeserializeWorkEvent значение MakeShareable(FPlatformProcess::GetSynchEventFromPool(), [](FEvent* EventToDelete) { FPlatformProcess::ReturnSynchEventToPool(EventToDelete); })
70 Записывает в Thread значение FRunnableThread::Create(this, *FString::Printf(TEXT("FQuicMessageProcessor-%d"), FMath::RandRange(0, 10)), 128 * 4096, TPri_AboveNormal, FPlatformAffinity::GetPoolThreadMask())
73 Вызывает UE_LOGF(LogQuicMessaging, Verbose, "[MessageProcessor] Started message processor.")
```

<a id="sym-317731"></a>

## FQuicMessageProcessor::FQuicMessageProcessor::__anon3ed387bf0102

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.cpp, строка 61 · function

```
FQuicMessageProcessor::FQuicMessageProcessor::__anon3ed387bf0102(FEvent* EventToDelete)
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — []
62 Вызывает FPlatformProcess::ReturnSynchEventToPool(EventToDelete)
```

<a id="sym-317732"></a>

## FQuicMessageProcessor::FQuicMessageProcessor::__anon3ed387bf0202

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.cpp, строка 66 · function

```
FQuicMessageProcessor::FQuicMessageProcessor::__anon3ed387bf0202(FEvent* EventToDelete)
```

Лямбда AST · строки 66–68

```
65 Захват лямбды — []
67 Вызывает FPlatformProcess::ReturnSynchEventToPool(EventToDelete)
```

<a id="sym-317733"></a>

## FQuicMessageProcessor::~FQuicMessageProcessor

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.cpp, строка 77 · function

```
FQuicMessageProcessor::~FQuicMessageProcessor()
```

AST · строки 77–82

```
79 Вызывает Thread->Kill(true)
80 Операция — delete Thread
81 Записывает в Thread значение nullptr
```

<a id="sym-317734"></a>

## FQuicMessageProcessor::ProcessInboundMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.cpp, строка 85 · function

```
void FQuicMessageProcessor::ProcessInboundMessage(const FInboundMessage InboundMessage)
```

AST · строки 85–96

```
87 Если (bStopping)
89   Завершает вызов без значения
92 Объявляет — TSharedPtr<FQuicDeserializedMessage, ESPMode::ThreadSafe> DeserializedMessage = MakeShared<FQuicDeserializedMessage, ESPMode::ThreadSafe>(InboundMessage);
95 Вызывает DeserializeMessagesQueue.Enqueue(DeserializedMessage)
```

<a id="sym-317735"></a>

## FQuicMessageProcessor::ProcessOutboundMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.cpp, строка 99 · function

```
bool FQuicMessageProcessor::ProcessOutboundMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> MessageContext,const TArray<FGuid> & Recipients,const EQuicMessageType MessageType)
```

AST · строки 99–117

```
103 Если (bStopping)
105   Возвращает false
108 Объявляет — FQuicPayloadPtr DataPtr = MakeShared<TArray<uint8>, ESPMode::ThreadSafe>();
110 Объявляет — TSharedPtr<FQuicSerializedMessage, ESPMode::ThreadSafe> SerializedMessage = MakeShared<FQuicSerializedMessage, ESPMode::ThreadSafe>( MessageFormat, MessageContext->GetFlags(), Recipients, MessageType, DataPtr, MessageContext);
114 Вызывает SerializeMessagesQueue.Enqueue(SerializedMessage)
116 Возвращает true
```

<a id="sym-317736"></a>

## FQuicMessageProcessor::ConsumeMessages

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.cpp, строка 120 · function

```
void FQuicMessageProcessor::ConsumeMessages()
```

AST · строки 120–176

```
122 Если (bStopping || bConsumingMessages)
124   Завершает вызов без значения
127 Записывает в bConsumingMessages значение true
129 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
131 Если (CurrentTime < (LastConsumed + ConsumeInterval.GetTotalSeconds()))
133   Записывает в bConsumingMessages значение false
134   Завершает вызов без значения
137 Если (SerializeMessagesQueue.IsEmpty() && DeserializeMessagesQueue.IsEmpty())
139   Записывает в bConsumingMessages значение false
140   Завершает вызов без значения
143 Объявляет — TSharedPtr<FQuicSerializedMessage, ESPMode::ThreadSafe> SerializedMessage;
145 Цикл с условием — while (!bStopping && SerializeMessagesQueue.Dequeue(SerializedMessage))
147   Объявляет — uint32 SerializeKey = SerializeTaskId;
148   Операция — SerializeTaskId++
150   Вызывает PendingSerializeMessages.Add(SerializeKey, SerializedMessage)
152   Вызывает TGraphTask<FQuicSerializeMessageTask>::CreateTask() .ConstructAndDispatchWhenReady( SerializedMessage->GetMessageContext(), SerializedMessage, SerializeWorkEvent)
158 Объявляет — TSharedPtr<FQuicDeserializedMessage, ESPMode::ThreadSafe> DeserializedMessage;
160 Цикл с условием — while (!bStopping && DeserializeMessagesQueue.Dequeue(DeserializedMessage))
162   Объявляет — uint32 DeserializeKey = DeserializeTaskId;
163   Операция — DeserializeTaskId++
165   Вызывает PendingDeserializeMessages.Add(DeserializeKey, DeserializedMessage)
167   Вызывает TGraphTask<FQuicDeserializeMessageTask>::CreateTask() .ConstructAndDispatchWhenReady( DeserializedMessage->GetInboundMessage().UnserializedMessage, DeserializedMessage, DeserializeWorkEvent)
173 Записывает в LastConsumed значение FPlatformTime::Seconds()
175 Записывает в bConsumingMessages значение false
```

<a id="sym-317737"></a>

## FQuicMessageProcessor::UpdateSerialization

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.cpp, строка 179 · function

```
void FQuicMessageProcessor::UpdateSerialization()
```

AST · строки 179–259

```
181 Если (bStopping || bUpdatingSerialization)
183   Завершает вызов без значения
186 Записывает в bUpdatingSerialization значение true
188 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
190 Если (CurrentTime < (LastSerialization + SerializationInterval.GetTotalSeconds()))
192   Записывает в bUpdatingSerialization значение false
193   Завершает вызов без значения
196 Цикл — for (auto SerializeIt = PendingSerializeMessages.CreateIterator(); SerializeIt; ++SerializeIt)
198   Объявляет — TSharedPtr<FQuicSerializedMessage, ESPMode::ThreadSafe> SerializedMessage = SerializeIt->Value;
200   Если (!SerializedMessage.IsValid())
202     Вызывает UE_LOGF(LogQuicMessaging, Error, "[MessageProcessor] Serialized message ptr invalid.")
204     Вызывает SerializeIt.RemoveCurrent()
206     Переходит к следующей итерации — continue;
209   Если (SerializedMessage->GetState() == EQuicSerializedMessageState::Complete)
211     Вызывает MessageSerializedDelegate.ExecuteIfBound(SerializedMessage)
213     Объявляет — FOnOutboundTransferDataUpdated& OutboundUpdated = UE::Private::MessageProcessor::OnOutboundUpdated();
215     Вызывает SerializeIt.RemoveCurrent()
218   Если (SerializedMessage->GetState() == EQuicSerializedMessageState::Invalid)
220     Вызывает UE_LOGF(LogQuicMessaging, Error, "[MessageProcessor] Message serialize failed.")
222     Вызывает SerializeIt.RemoveCurrent()
226 Цикл — for (auto DeserializeIt = PendingDeserializeMessages.CreateIterator(); DeserializeIt; ++DeserializeIt)
228   Объявляет — TSharedPtr<FQuicDeserializedMessage, ESPMode::ThreadSafe> DeserializedMessage = DeserializeIt->Value;
230   Если (!DeserializedMessage.IsValid())
232     Вызывает UE_LOGF(LogQuicMessaging, Error, "[MessageProcessor] Deserialized message pointer invalid.")
234     Вызывает DeserializeIt.RemoveCurrent()
236     Переходит к следующей итерации — continue;
239   Если (DeserializedMessage->GetState() == EQuicDeserializedMessageState::Complete)
241     Вызывает MessageDeserializedDelegate.ExecuteIfBound(DeserializedMessage, DeserializedMessage->GetInboundMessage().MessageHeader.SenderId)
244     Объявляет — FOnInboundTransferDataUpdated& InboundUpdated = UE::Private::MessageProcessor::OnInboundUpdated();
246     Вызывает DeserializeIt.RemoveCurrent()
249   Если (DeserializedMessage->GetState() == EQuicDeserializedMessageState::Invalid)
251     Вызывает DeserializeIt.RemoveCurrent()
255 Записывает в LastSerialization значение FPlatformTime::Seconds()
257 Записывает в bUpdatingSerialization значение false
```

<a id="sym-317738"></a>

## FQuicMessageProcessor::SerializeMessageHeader

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.cpp, строка 262 · function

```
FQuicPayloadPtr FQuicMessageProcessor::SerializeMessageHeader(FMessageHeader & InMessageHeader) const
```

AST · строки 262–282

```
264 Объявляет — FQuicPayloadPtr SerializedData = MakeShared<TArray<uint8>, ESPMode::ThreadSafe>();
266 Вызывает SerializedData->Reserve(QUIC_MESSAGE_HEADER_SIZE)
268 Объявляет — FMemoryWriter Archive(*SerializedData.Get(), true);
270 Объявляет — uint8 MessageType = static_cast<uint8>(InMessageHeader.MessageType);
271 Операция — Archive << MessageType
273 Операция — Archive << InMessageHeader.RecipientId
275 Операция — Archive << InMessageHeader.SenderId
277 Операция — Archive << InMessageHeader.SerializedMessageSize
279 Вызывает SerializedData->AddDefaulted(QUIC_MESSAGE_HEADER_SIZE - Archive.TotalSize())
281 Возвращает SerializedData
```

<a id="sym-317739"></a>

## FQuicMessageProcessor::DeserializeMessageHeader

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.cpp, строка 285 · function

```
FMessageHeader FQuicMessageProcessor::DeserializeMessageHeader(FQuicPayloadPtr InHeaderData) const
```

AST · строки 285–308

```
287 Объявляет — FMessageHeader MessageHeader;
289 Объявляет — FMemoryReader Archive(*InHeaderData);
291 Объявляет — uint8 MessageType;
292 Операция — Archive << MessageType
293 Записывает в MessageHeader.MessageType значение static_cast<EQuicMessageType>(MessageType)
295 Объявляет — FGuid RecipientId;
296 Операция — Archive << RecipientId
297 Записывает в MessageHeader.RecipientId значение RecipientId
299 Объявляет — FGuid SenderId;
300 Операция — Archive << SenderId
301 Записывает в MessageHeader.SenderId значение SenderId
303 Объявляет — uint32 SerializedMessageSize;
304 Операция — Archive << SerializedMessageSize
305 Записывает в MessageHeader.SerializedMessageSize значение SerializedMessageSize
307 Возвращает MessageHeader
```

<a id="sym-317740"></a>

## FQuicMessageProcessor::WaitAsyncTaskCompletion

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.cpp, строка 311 · function

```
void FQuicMessageProcessor::WaitAsyncTaskCompletion()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 311–315

```
314 Вызывает Stop()
```

<a id="sym-317741"></a>

## FQuicMessageProcessor::GetSingleThreadInterface

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.cpp, строка 318 · function

```
FSingleThreadRunnable * FQuicMessageProcessor::GetSingleThreadInterface()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 318–321

```
320 Возвращает this
```

<a id="sym-317742"></a>

## FQuicMessageProcessor::Run

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.cpp, строка 324 · function

```
uint32 FQuicMessageProcessor::Run()
```

AST · строки 324–333

```
326 Цикл с условием — while (!bStopping)
328   Вызывает ConsumeMessages()
329   Вызывает UpdateSerialization()
332 Возвращает 0
```

<a id="sym-317743"></a>

## FQuicMessageProcessor::Stop

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.cpp, строка 336 · function

```
void FQuicMessageProcessor::Stop()
```

AST · строки 336–341

```
338 Записывает в bStopping значение true
339 Вызывает SerializeWorkEvent->Trigger()
340 Вызывает DeserializeWorkEvent->Trigger()
```

<a id="sym-317744"></a>

## UE::Private::MessageProcessor::OnOutboundUpdated

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.h, строка 52 · prototype

```
FOnOutboundTransferDataUpdated & UE::Private::MessageProcessor::OnOutboundUpdated()
```

[Разбор связанной реализации](symbols-0318.md#sym-317728)

Комментарий исходника

```
Global delegate for handling outbound processor updates.
```

<a id="sym-317745"></a>

## UE::Private::MessageProcessor::OnInboundUpdated

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.h, строка 57 · prototype

```
FOnInboundTransferDataUpdated & UE::Private::MessageProcessor::OnInboundUpdated()
```

[Разбор связанной реализации](symbols-0318.md#sym-317729)

Комментарий исходника

```
Global delegate for handling inbound processor updates.
```

<a id="sym-317746"></a>

## FQuicMessageProcessor::FQuicMessageProcessor

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.h, строка 74 · prototype

```
FQuicMessageProcessor::FQuicMessageProcessor()
```

[Разбор связанной реализации](symbols-0318.md#sym-317730)

Комментарий исходника

```
Creates and initializes a new message processor.
```

<a id="sym-317747"></a>

## FQuicMessageProcessor::~FQuicMessageProcessor

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.h, строка 77 · prototype

```
FQuicMessageProcessor::~FQuicMessageProcessor()
```

[Разбор связанной реализации](symbols-0318.md#sym-317733)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-317748"></a>

## FQuicMessageProcessor::ProcessInboundMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.h, строка 86 · prototype

```
void FQuicMessageProcessor::ProcessInboundMessage(const FInboundMessage InboundMessage)
```

[Разбор связанной реализации](symbols-0318.md#sym-317734)

Комментарий исходника

```
Prepares and enqueues an inbound message for deserialization.

@param InboundMessage The inbound message
```

<a id="sym-317749"></a>

## FQuicMessageProcessor::ProcessOutboundMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.h, строка 97 · prototype

```
bool FQuicMessageProcessor::ProcessOutboundMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> MessageContext,const TArray<FGuid> & Recipients,const EQuicMessageType MessageType)
```

[Разбор связанной реализации](symbols-0318.md#sym-317735)

Комментарий исходника

```
Prepares and enqueues an outbound message for serialization.

@param MessageContext The message to serialize
@param Recipients The recipient nodes ids
@param MessageType The message type

@return Whether the message could be enqueued
```

<a id="sym-317750"></a>

## FQuicMessageProcessor::ConsumeMessages

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.h, строка 106 · prototype

```
void FQuicMessageProcessor::ConsumeMessages()
```

[Разбор связанной реализации](symbols-0318.md#sym-317736)

Комментарий исходника

```
Consume messages and create task to serialize and deserialize messages.
```

<a id="sym-317751"></a>

## FQuicMessageProcessor::UpdateSerialization

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.h, строка 113 · prototype

```
void FQuicMessageProcessor::UpdateSerialization()
```

[Разбор связанной реализации](symbols-0318.md#sym-317737)

Комментарий исходника

```
Updates message serialization tasks.
```

<a id="sym-317752"></a>

## FQuicMessageProcessor::SerializeMessageHeader

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.h, строка 121 · prototype

```
FQuicPayloadPtr FQuicMessageProcessor::SerializeMessageHeader(FMessageHeader & InMessageHeader) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317738)

Комментарий исходника

```
Serializes a message header.

@param InMessageHeader The message header to serialize
@return The serialized message header
```

<a id="sym-317753"></a>

## FQuicMessageProcessor::DeserializeMessageHeader

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.h, строка 129 · prototype

```
FMessageHeader FQuicMessageProcessor::DeserializeMessageHeader(FQuicPayloadPtr InHeaderData) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317739)

Комментарий исходника

```
Deserializes a message header.

@param InHeaderData The message header data to deserialize
@return The deserialized message header
```

<a id="sym-317754"></a>

## FQuicMessageProcessor::WaitAsyncTaskCompletion

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.h, строка 138 · prototype

```
void FQuicMessageProcessor::WaitAsyncTaskCompletion()
```

[Разбор связанной реализации](symbols-0318.md#sym-317740)

Комментарий исходника

```
Waits for all serialization tasks fired by this processor to complete.
Expected to be called when the application exit to prevent
serialized (UStruct) object to being use after the UObject system is shutdown.
```

<a id="sym-317755"></a>

## FQuicMessageProcessor::DECLARE_DELEGATE_TwoParams

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.h, строка 147 · function

```
FQuicMessageProcessor::DECLARE_DELEGATE_TwoParams(FOnMessageDeserialized,FQuicDeserializedMessagePtr,FGuid)
```

Границы Ctags · строки 147–151

```
150 Возвращает MessageDeserializedDelegate
```

<a id="sym-317756"></a>

## FQuicMessageProcessor::DECLARE_DELEGATE_OneParam

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.h, строка 158 · function

```
FQuicMessageProcessor::DECLARE_DELEGATE_OneParam(FOnMessageSerialized,FQuicSerializedMessagePtr)
```

Границы Ctags · строки 158–162

```
161 Возвращает MessageSerializedDelegate
```

<a id="sym-317757"></a>

## FQuicMessageProcessor::GetSingleThreadInterface

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.h, строка 168 · prototype

```
FSingleThreadRunnable * FQuicMessageProcessor::GetSingleThreadInterface()
```

[Разбор связанной реализации](symbols-0318.md#sym-317741)

<a id="sym-317758"></a>

## FQuicMessageProcessor::Init

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.h, строка 169 · function

```
bool FQuicMessageProcessor::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 169–169

```
169 Возвращает true
```

<a id="sym-317759"></a>

## FQuicMessageProcessor::Run

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.h, строка 170 · prototype

```
uint32 FQuicMessageProcessor::Run()
```

[Разбор связанной реализации](symbols-0318.md#sym-317742)

<a id="sym-317760"></a>

## FQuicMessageProcessor::Stop

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.h, строка 171 · prototype

```
void FQuicMessageProcessor::Stop()
```

[Разбор связанной реализации](symbols-0318.md#sym-317743)

<a id="sym-317761"></a>

## FQuicMessageProcessor::Exit

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.h, строка 172 · function

```
void FQuicMessageProcessor::Exit()
```

AST · строки 172–172

```
172 Пустое тело функции.
```

<a id="sym-317762"></a>

## FQuicMessageProcessor::Tick

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageProcessor.h, строка 178 · function

```
void FQuicMessageProcessor::Tick()
```

Границы Ctags · строки 178–178

```
178 Пустое тело функции.
```

<a id="sym-317763"></a>

## FQuicMessageTransport::FQuicMessageTransport

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.cpp, строка 20 · function

```
FQuicMessageTransport::FQuicMessageTransport(const bool bInIsClient,const TSharedRef<FQuicEndpointConfig> InEndpointConfig,TArray<FIPv4Endpoint> InStaticEndpoints)
```

AST · строки 20–27

```
23 Инициализирует — : EndpointConfig(InEndpointConfig) , StaticEndpoints(MoveTemp(InStaticEndpoints))
26 Записывает в EndpointMode значение (bInIsClient) ? EEndpointMode::Client : EEndpointMode::Server
```

<a id="sym-317764"></a>

## FQuicMessageTransport::~FQuicMessageTransport

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.cpp, строка 30 · function

```
FQuicMessageTransport::~FQuicMessageTransport()
```

Передаёт управление StopTransport без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает StopTransport()
```

<a id="sym-317765"></a>

## FQuicMessageTransport::OnAppPreExit

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.cpp, строка 36 · function

```
void FQuicMessageTransport::OnAppPreExit()
```

AST · строки 36–46

```
40 Вызывает TransportErrorDelegate.Unbind()
42 Если (MessageProcessor.IsValid())
44   Вызывает MessageProcessor->WaitAsyncTaskCompletion()
```

<a id="sym-317766"></a>

## FQuicMessageTransport::AddStaticEndpoint

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.cpp, строка 49 · function

```
void FQuicMessageTransport::AddStaticEndpoint(const FIPv4Endpoint & InEndpoint)
```

AST · строки 49–62

```
51 Если (EndpointManager == nullptr)
53   Завершает вызов без значения
56 Если (EndpointMode == EEndpointMode::Server)
58   Завершает вызов без значения
61 Вызывает EndpointManager->AddClient(InEndpoint)
```

<a id="sym-317767"></a>

## FQuicMessageTransport::RemoveStaticEndpoint

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.cpp, строка 65 · function

```
void FQuicMessageTransport::RemoveStaticEndpoint(const FIPv4Endpoint & InEndpoint)
```

AST · строки 65–71

```
67 Если (EndpointManager != nullptr)
69   Вызывает EndpointManager->RemoveClient(InEndpoint)
```

<a id="sym-317768"></a>

## FQuicMessageTransport::GetListeningAddresses

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.cpp, строка 74 · function

```
TArray<FIPv4Endpoint> FQuicMessageTransport::GetListeningAddresses() const
```

AST · строки 74–81

```
76 Объявляет — TArray<FIPv4Endpoint> Listeners;
78 Вызывает Listeners.Add(EndpointConfig->Endpoint)
80 Возвращает Listeners
```

<a id="sym-317769"></a>

## FQuicMessageTransport::GetKnownEndpoints

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.cpp, строка 84 · function

```
TArray<FIPv4Endpoint> FQuicMessageTransport::GetKnownEndpoints() const
```

AST · строки 84–92

```
86 Если (EndpointManager)
88   Возвращает EndpointManager->GetKnownEndpoints()
91 Возвращает {}
```

<a id="sym-317770"></a>

## FQuicMessageTransport::GetLatestStatistics

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.cpp, строка 95 · function

```
FMessageTransportStatistics FQuicMessageTransport::GetLatestStatistics(FGuid NodeId) const
```

AST · строки 95–103

```
97 Если (EndpointManager)
99   Возвращает EndpointManager->GetStats(NodeId)
102 Возвращает {}
```

<a id="sym-317771"></a>

## FQuicMessageTransport::SetMaxAuthenticationMessageSize

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.cpp, строка 106 · function

```
void FQuicMessageTransport::SetMaxAuthenticationMessageSize(const uint32 MaxBytes) const
```

AST · строки 106–122

```
108 Если (!EndpointManager)
110   Завершает вызов без значения
113 Если (EndpointMode != EEndpointMode::Server)
115   Завершает вызов без значения
118 Объявляет — const TSharedRef<FQuicServerConfig> ServerEndpointConfig = StaticCastSharedRef<FQuicServerConfig, FQuicEndpointConfig>(EndpointConfig);
121 Записывает в ServerEndpointConfig->MaxAuthenticationMessageSize значение MaxBytes
```

<a id="sym-317772"></a>

## FQuicMessageTransport::GetNodeId

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.cpp, строка 125 · function

```
TOptional<FGuid> FQuicMessageTransport::GetNodeId(const FIPv4Endpoint & RemoteEndpoint) const
```

AST · строки 125–133

```
127 Если (!EndpointManager)
129   Возвращает TOptional<FGuid>()
132 Возвращает EndpointManager->GetKnownNodeId(RemoteEndpoint)
```

<a id="sym-317773"></a>

## FQuicMessageTransport::IsNodeAuthenticated

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.cpp, строка 136 · function

```
bool FQuicMessageTransport::IsNodeAuthenticated(const FGuid & NodeId) const
```

AST · строки 136–144

```
138 Если (EndpointManager == nullptr)
140   Возвращает false
143 Возвращает EndpointManager->IsEndpointAuthenticated(NodeId)
```

<a id="sym-317774"></a>

## FQuicMessageTransport::SetNodeAuthenticated

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.cpp, строка 147 · function

```
void FQuicMessageTransport::SetNodeAuthenticated(const FGuid & NodeId)
```

AST · строки 147–155

```
149 Если (EndpointManager == nullptr)
151   Завершает вызов без значения
154 Вызывает EndpointManager->SetEndpointAuthenticated(NodeId)
```

<a id="sym-317775"></a>

## FQuicMessageTransport::DisconnectNode

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.cpp, строка 158 · function

```
void FQuicMessageTransport::DisconnectNode(const FGuid & NodeId) const
```

AST · строки 158–166

```
160 Если (!EndpointManager)
162   Завершает вызов без значения
165 Вызывает EndpointManager->DisconnectNode(NodeId)
```

<a id="sym-317776"></a>

## FQuicMessageTransport::SetConnectionCooldown

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.cpp, строка 169 · function

```
void FQuicMessageTransport::SetConnectionCooldown(const bool bEnabled,const uint32 MaxAttempts,const uint32 PeriodSeconds,const uint32 CooldownSeconds,const uint32 CooldownMaxSeconds) const
```

AST · строки 169–193

```
173 Если (!EndpointManager)
175   Завершает вызов без значения
178 Если (EndpointMode != EEndpointMode::Server)
180   Завершает вызов без значения
183 Объявляет — const TSharedRef<FQuicServerConfig> ServerEndpointConfig = StaticCastSharedRef<FQuicServerConfig, FQuicEndpointConfig>(EndpointConfig);
186 Записывает в ServerEndpointConfig->ConnCooldownMode значение (bEnabled) ? EConnectionCooldownMode::Enabled : EConnectionCooldownMode::Disabled
189 Записывает в ServerEndpointConfig->ConnCooldownMaxAttempts значение MaxAttempts
190 Записывает в ServerEndpointConfig->ConnCooldownPeriodSec значение PeriodSeconds
191 Записывает в ServerEndpointConfig->ConnCooldownSec значение CooldownSeconds
192 Записывает в ServerEndpointConfig->ConnCooldownMaxSec значение CooldownMaxSeconds
```

<a id="sym-317777"></a>

## FQuicMessageTransport::RestartTransport

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.cpp, строка 196 · function

```
bool FQuicMessageTransport::RestartTransport()
```

AST · строки 196–203

```
198 Вызывает UE_LOGF(LogQuicMessaging, Verbose, "[MessageTransport] Restarting transport ...")
200 Объявляет — IMessageTransportHandler* Handler = TransportHandler;
201 Вызывает StopTransport()
202 Возвращает StartTransport(*Handler)
```

<a id="sym-317778"></a>

## FQuicMessageTransport::GetDebugName

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.cpp, строка 210 · function

```
FName FQuicMessageTransport::GetDebugName() const
```

AST · строки 210–213

```
212 Возвращает "QuicMessageTransport"
```

<a id="sym-317779"></a>

## FQuicMessageTransport::StartTransport

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.cpp, строка 216 · function

```
bool FQuicMessageTransport::StartTransport(IMessageTransportHandler & Handler)
```

AST · строки 216–255

```
218 Записывает в TransportHandler значение &Handler
220 Записывает в EndpointManager значение MakeUnique<FQuicEndpointManager>(EndpointConfig)
222 Вызывает EndpointManager->OnMessageDelivered().BindRaw(this, &FQuicMessageTransport::HandleManagerMessageDelivered)
223 Вызывает EndpointManager->OnMessageValidated().BindRaw(this, &FQuicMessageTransport::HandleManagerMessageReceived)
224 Вызывает EndpointManager->OnSerializeHeader().BindRaw(this, &FQuicMessageTransport::HandleManagerSerializeHeader)
225 Вызывает EndpointManager->OnDeserializeHeader().BindRaw(this, &FQuicMessageTransport::HandleManagerDeserializeHeader)
226 Вызывает EndpointManager->OnEndpointNodeDiscovered().BindRaw(this, &FQuicMessageTransport::HandleManagerNodeDiscovered)
227 Вызывает EndpointManager->OnEndpointNodeLost().BindRaw(this, &FQuicMessageTransport::HandleManagerNodeLost)
228 Вызывает EndpointManager->OnClientConnectionChanged().BindRaw(this, &FQuicMessageTransport::HandleClientConnectionChange)
230 Если (EndpointMode == EEndpointMode::Server)
232   Вызывает EndpointManager->InitializeServer()
235 Записывает в MessageProcessor значение MakeUnique<FQuicMessageProcessor>()
237 Вызывает MessageProcessor->OnMessageDeserialized().BindRaw(this, &FQuicMessageTransport::HandleProcessorMessageDeserialized)
238 Вызывает MessageProcessor->OnMessageSerialized().BindRaw(this, &FQuicMessageTransport::HandleProcessorMessageSerialized)
240 Объявляет — TSet<FIPv4Endpoint> ProcessStaticEndpints(StaticEndpoints);
242 Перебор — for (const FIPv4Endpoint& StaticEndpoint : ProcessStaticEndpints)
244   Если (StaticEndpoint == FIPv4Endpoint())
246     Переходит к следующей итерации — continue;
249   Вызывает AddStaticEndpoint(StaticEndpoint)
252 Вызывает UE_LOGF(LogQuicMessaging, Verbose, "[MessageTransport] Started transport.")
254 Возвращает true
```

<a id="sym-317780"></a>

## FQuicMessageTransport::StopTransport

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.cpp, строка 258 · function

```
void FQuicMessageTransport::StopTransport()
```

AST · строки 258–282

```
260 Вызывает UE_LOGF(LogQuicMessaging, Verbose, "[MessageTransport] Stopping transport ...")
262 Если (EndpointManager.IsValid())
264   Вызывает EndpointManager.Reset()
265   Записывает в EndpointManager значение nullptr
268 Если (MessageProcessor.IsValid())
270   Вызывает MessageProcessor.Reset()
271   Записывает в MessageProcessor значение nullptr
274 Записывает в TransportHandler значение nullptr
276 Если (ErrorFuture.IsValid())
278   Вызывает ErrorFuture.Reset()
281 Вызывает UE_LOGF(LogQuicMessaging, Verbose, "[MessageTransport] Stopped transport.")
```

<a id="sym-317781"></a>

## FQuicMessageTransport::TransportMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.cpp, строка 285 · function

```
bool FQuicMessageTransport::TransportMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const TArray<FGuid> & Recipients)
```

AST · строки 285–300

```
289 Если (MessageProcessor == nullptr)
291   Возвращает false
294 Если (Context->GetRecipients().Num() > QUIC_MESSAGING_MAX_RECIPIENTS)
296   Возвращает false
299 Возвращает MessageProcessor->ProcessOutboundMessage(Context, Recipients, EQuicMessageType::Data)
```

<a id="sym-317782"></a>

## FQuicMessageTransport::TransportAuthMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.cpp, строка 303 · function

```
bool FQuicMessageTransport::TransportAuthMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const FGuid & Recipient)
```

AST · строки 303–315

```
307 Если (MessageProcessor == nullptr)
309   Возвращает false
312 Объявляет — const TArray<FGuid> Recipients = { Recipient };
314 Возвращает MessageProcessor->ProcessOutboundMessage(Context, Recipients, EQuicMessageType::Authentication)
```

<a id="sym-317783"></a>

## FQuicMessageTransport::TransportAuthResponseMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.cpp, строка 318 · function

```
bool FQuicMessageTransport::TransportAuthResponseMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const FGuid & Recipient)
```

AST · строки 318–330

```
322 Если (MessageProcessor == nullptr)
324   Возвращает false
327 Объявляет — const TArray<FGuid> Recipients = { Recipient };
329 Возвращает MessageProcessor->ProcessOutboundMessage(Context, Recipients, EQuicMessageType::AuthenticationResponse)
```

<a id="sym-317784"></a>

## FQuicMessageTransport::OnMetaMessageReceived

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.cpp, строка 333 · function

```
FOnQuicMetaMessageReceived & FQuicMessageTransport::OnMetaMessageReceived()
```

Границы Ctags · строки 333–336

```
335 Возвращает OnQuicMetaMessageDelegate
```

<a id="sym-317785"></a>

## FQuicMessageTransport::OnClientConnectionChanged

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.cpp, строка 339 · function

```
FOnQuicClientConnectionChanged & FQuicMessageTransport::OnClientConnectionChanged()
```

Границы Ctags · строки 339–342

```
341 Возвращает OnQuicClientConnectionChangedDelegate
```

<a id="sym-317786"></a>

## FQuicMessageTransport::HandleProcessorMessageDeserialized

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.cpp, строка 345 · function

```
void FQuicMessageTransport::HandleProcessorMessageDeserialized(const TSharedPtr<FQuicDeserializedMessage,ESPMode::ThreadSafe> DeserializedMessage,const FGuid NodeId) const
```

AST · строки 345–367

```
349 Если (!DeserializedMessage.IsValid())
351   Вызывает UE_LOGF(LogQuicMessaging, Error, "[MessageTransport] Deserialized message pointer invalid.")
354   Завершает вызов без значения
358 Если (DeserializedMessage->GetMessageTypeInfo() ->IsChildOf(FQuicMetaMessage::StaticStruct()))
361   Вызывает OnQuicMetaMessageDelegate.Broadcast(NodeId, DeserializedMessage.ToSharedRef())
363   Завершает вызов без значения
366 Вызывает TransportHandler->ReceiveTransportMessage(DeserializedMessage.ToSharedRef(), NodeId)
```

<a id="sym-317787"></a>

## FQuicMessageTransport::HandleProcessorMessageSerialized

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.cpp, строка 370 · function

```
void FQuicMessageTransport::HandleProcessorMessageSerialized(TSharedPtr<FQuicSerializedMessage,ESPMode::ThreadSafe> SerializedMessage)
```

AST · строки 370–398

```
373 Если (EndpointManager == nullptr)
375   Завершает вызов без значения
378 Объявляет — const bool bIsBroadcast = SerializedMessage->GetRecipients().IsEmpty();
380 Объявляет — TArray<FGuid> Recipients = bIsBroadcast ? EndpointManager->GetKnownNodeIds() : SerializedMessage->GetRecipients();
383 Объявляет — TArray<TTuple<FGuid, uint32>> MessageMetas;
385 Перебор — for (const FGuid& Recipient : Recipients)
387   Объявляет — const uint32 MessageId = SerializedMessageId;
389   Вызывает SerializedMessages.Add(MessageId, SerializedMessage)
390   Вызывает MessageMetas.Add(TTuple<FGuid, uint32>(Recipient, MessageId))
392   Операция — SerializedMessageId++
395 Вызывает EndpointManager->EnqueueOutboundMessages( SerializedMessage->GetDataPtr(), MessageMetas, SerializedMessage->GetMessageType())
```

<a id="sym-317788"></a>

## FQuicMessageTransport::HandleManagerMessageDelivered

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.cpp, строка 401 · function

```
void FQuicMessageTransport::HandleManagerMessageDelivered(const uint32 MessageId)
```

AST · строки 401–409

```
403 Если (!SerializedMessages.Contains(MessageId))
405   Завершает вызов без значения
408 Вызывает SerializedMessages.Remove(MessageId)
```

<a id="sym-317789"></a>

## FQuicMessageTransport::HandleManagerMessageReceived

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.cpp, строка 412 · function

```
void FQuicMessageTransport::HandleManagerMessageReceived(const FInboundMessage InboundMessage)
```

AST · строки 412–420

```
414 Если (MessageProcessor == nullptr)
416   Завершает вызов без значения
419 Вызывает MessageProcessor->ProcessInboundMessage(InboundMessage)
```

<a id="sym-317790"></a>

## FQuicMessageTransport::HandleManagerSerializeHeader

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.cpp, строка 423 · function

```
FQuicPayloadPtr FQuicMessageTransport::HandleManagerSerializeHeader(FMessageHeader & MessageHeader)
```

AST · строки 423–431

```
425 Если (MessageProcessor == nullptr)
427   Возвращает MakeShared<TArray<uint8>, ESPMode::ThreadSafe>()
430 Возвращает MessageProcessor->SerializeMessageHeader(MessageHeader)
```

<a id="sym-317791"></a>

## FQuicMessageTransport::HandleManagerDeserializeHeader

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.cpp, строка 434 · function

```
FMessageHeader FQuicMessageTransport::HandleManagerDeserializeHeader(FQuicPayloadPtr HeaderData)
```

AST · строки 434–442

```
436 Если (MessageProcessor == nullptr)
438   Возвращает FMessageHeader()
441 Возвращает MessageProcessor->DeserializeMessageHeader(HeaderData)
```

<a id="sym-317792"></a>

## FQuicMessageTransport::HandleManagerNodeDiscovered

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.cpp, строка 445 · function

```
void FQuicMessageTransport::HandleManagerNodeDiscovered(const FGuid & DiscoveredNodeId)
```

AST · строки 445–451

```
447 Вызывает UE_LOGF(LogQuicMessaging, Display, "[MessageProcessor] Discovered node %ls.", *DiscoveredNodeId.ToString())
450 Вызывает TransportHandler->DiscoverTransportNode(DiscoveredNodeId)
```

<a id="sym-317793"></a>

## FQuicMessageTransport::HandleManagerNodeLost

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.cpp, строка 454 · function

```
void FQuicMessageTransport::HandleManagerNodeLost(const FGuid & LostNodeId)
```

AST · строки 454–460

```
456 Вызывает UE_LOGF(LogQuicMessaging, Display, "[MessageProcessor] Lost node %ls.", *LostNodeId.ToString())
459 Вызывает TransportHandler->ForgetTransportNode(LostNodeId)
```

<a id="sym-317794"></a>

## FQuicMessageTransport::HandleClientConnectionChange

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.cpp, строка 463 · function

```
void FQuicMessageTransport::HandleClientConnectionChange(const FGuid & NodeId,const FIPv4Endpoint & RemoteEndpoint,const EQuicClientConnectionChange ConnectionState)
```

AST · строки 463–472

```
467 Объявляет — EQuicClientConnectionState ClientState = (ConnectionState == EQuicClientConnectionChange::Connected) ? EQuicClientConnectionState::Connected : EQuicClientConnectionState::Disconnected;
471 Вызывает OnQuicClientConnectionChangedDelegate.Broadcast(NodeId, RemoteEndpoint, ClientState)
```

<a id="sym-317795"></a>

## FQuicMessageTransport::FQuicMessageTransport

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.h, строка 49 · prototype

```
FQuicMessageTransport::FQuicMessageTransport()
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-317796"></a>

## FQuicMessageTransport::FQuicMessageTransport

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.h, строка 58 · prototype

```
FQuicMessageTransport::FQuicMessageTransport(const bool bInIsClient,const TSharedRef<FQuicEndpointConfig> InEndpointConfig,TArray<FIPv4Endpoint> InStaticEndpoints)
```

[Разбор связанной реализации](symbols-0318.md#sym-317763)

Комментарий исходника

```
Creates and initializes a new transport instance.

@param bInIsClient Whether the transport is in client mode
@param InEndpointConfig The endpoint config
@param InStaticEndpoints The static endpoints
```

<a id="sym-317797"></a>

## FQuicMessageTransport::~FQuicMessageTransport

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.h, строка 63 · prototype

```
FQuicMessageTransport::~FQuicMessageTransport()
```

[Разбор связанной реализации](symbols-0318.md#sym-317764)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-317798"></a>

## FQuicMessageTransport::OnAppPreExit

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.h, строка 66 · prototype

```
void FQuicMessageTransport::OnAppPreExit()
```

[Разбор связанной реализации](symbols-0318.md#sym-317765)

Комментарий исходника

```
Notifies the transport that the application is about to exit.
```

<a id="sym-317799"></a>

## FQuicMessageTransport::AddStaticEndpoint

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.h, строка 75 · prototype

```
void FQuicMessageTransport::AddStaticEndpoint(const FIPv4Endpoint & InEndpoint)
```

[Разбор связанной реализации](symbols-0318.md#sym-317766)

Комментарий исходника

```
Add a static server endpoint to the transport.

@param InEndpoint The static endpoint to add
```

<a id="sym-317800"></a>

## FQuicMessageTransport::RemoveStaticEndpoint

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.h, строка 82 · prototype

```
void FQuicMessageTransport::RemoveStaticEndpoint(const FIPv4Endpoint & InEndpoint)
```

[Разбор связанной реализации](symbols-0318.md#sym-317767)

Комментарий исходника

```
Remove a static server endpoint from the transport.

@param InEndpoint The static endpoint to remove
```

<a id="sym-317801"></a>

## FQuicMessageTransport::GetListeningAddresses

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.h, строка 87 · prototype

```
TArray<FIPv4Endpoint> FQuicMessageTransport::GetListeningAddresses() const
```

[Разбор связанной реализации](symbols-0318.md#sym-317768)

Комментарий исходника

```
Get the IPv4Endpoint listening addresses.
```

<a id="sym-317802"></a>

## FQuicMessageTransport::GetKnownEndpoints

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.h, строка 93 · prototype

```
TArray<FIPv4Endpoint> FQuicMessageTransport::GetKnownEndpoints() const
```

[Разбор связанной реализации](symbols-0318.md#sym-317769)

Комментарий исходника

```
Get the known endpoints that are in active communication with the QUIC transport.
This is information known by the EndpointManager.
```

<a id="sym-317803"></a>

## FQuicMessageTransport::GetLatestStatistics

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.h, строка 100 · prototype

```
FMessageTransportStatistics FQuicMessageTransport::GetLatestStatistics(FGuid NodeId) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317770)

Комментарий исходника

```
Get the latest network/transport statistics for a node.

@param NodeId The node ID
```

<a id="sym-317804"></a>

## FQuicMessageTransport::SetMaxAuthenticationMessageSize

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.h, строка 109 · prototype

```
void FQuicMessageTransport::SetMaxAuthenticationMessageSize(const uint32 MaxBytes) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317771)

Комментарий исходника

```
Set the maximum authentication message size.

@param MaxBytes The maximum message size in bytes
```

<a id="sym-317805"></a>

## FQuicMessageTransport::GetNodeId

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.h, строка 118 · prototype

```
TOptional<FGuid> FQuicMessageTransport::GetNodeId(const FIPv4Endpoint & RemoteEndpoint) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317772)

Комментарий исходника

```
Get the NodeId of the remote endpoint.

@param RemoteEndpoint The remote endpoint address

@return Optional FGuid if the node was found
```

<a id="sym-317806"></a>

## FQuicMessageTransport::IsNodeAuthenticated

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.h, строка 125 · prototype

```
bool FQuicMessageTransport::IsNodeAuthenticated(const FGuid & NodeId) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317773)

Комментарий исходника

```
Check if a node is authenticated.

@param NodeId The node identifier
```

<a id="sym-317807"></a>

## FQuicMessageTransport::SetNodeAuthenticated

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.h, строка 132 · prototype

```
void FQuicMessageTransport::SetNodeAuthenticated(const FGuid & NodeId)
```

[Разбор связанной реализации](symbols-0318.md#sym-317774)

Комментарий исходника

```
Mark a node as authenticated.

@param NodeId The node identifier
```

<a id="sym-317808"></a>

## FQuicMessageTransport::DisconnectNode

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.h, строка 139 · prototype

```
void FQuicMessageTransport::DisconnectNode(const FGuid & NodeId) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317775)

Комментарий исходника

```
Disconnect a node.

@param NodeId The node identifier
```

<a id="sym-317809"></a>

## FQuicMessageTransport::SetConnectionCooldown

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.h, строка 150 · prototype

```
void FQuicMessageTransport::SetConnectionCooldown(const bool bEnabled,const uint32 MaxAttempts,const uint32 PeriodSeconds,const uint32 CooldownSeconds,const uint32 CooldownMaxSeconds) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317776)

Комментарий исходника

```
Set the connection cooldown.

@param bEnabled Whether the cooldown should be enabled
@param MaxAttempts Maximum number of attempts
@param PeriodSeconds Time period for maximum number of attempts in seconds
@param CooldownSeconds Duration of the cooldown in seconds
@param CooldownMaxSeconds Max duration of the cooldown in seconds
```

<a id="sym-317810"></a>

## FQuicMessageTransport::DECLARE_DELEGATE

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.h, строка 162 · function

```
FQuicMessageTransport::DECLARE_DELEGATE(FOnError)
```

Границы Ctags · строки 162–166

```
165 Возвращает TransportErrorDelegate
```

<a id="sym-317811"></a>

## FQuicMessageTransport::RestartTransport

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.h, строка 172 · prototype

```
bool FQuicMessageTransport::RestartTransport()
```

[Разбор связанной реализации](symbols-0318.md#sym-317777)

Комментарий исходника

```
Restart the transport using the same Transport handler
@return true if the restart was successful
```

<a id="sym-317812"></a>

## FQuicMessageTransport::GetDebugName

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.h, строка 176 · prototype

```
FName FQuicMessageTransport::GetDebugName() const
```

[Разбор связанной реализации](symbols-0318.md#sym-317778)

<a id="sym-317813"></a>

## FQuicMessageTransport::StartTransport

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.h, строка 178 · prototype

```
bool FQuicMessageTransport::StartTransport(IMessageTransportHandler & Handler)
```

[Разбор связанной реализации](symbols-0318.md#sym-317779)

<a id="sym-317814"></a>

## FQuicMessageTransport::StopTransport

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.h, строка 180 · prototype

```
void FQuicMessageTransport::StopTransport()
```

[Разбор связанной реализации](symbols-0318.md#sym-317780)

<a id="sym-317815"></a>

## FQuicMessageTransport::TransportMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.h, строка 182 · prototype

```
bool FQuicMessageTransport::TransportMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const TArray<FGuid> & Recipients)
```

[Разбор связанной реализации](symbols-0318.md#sym-317781)

<a id="sym-317816"></a>

## FQuicMessageTransport::TransportAuthMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.h, строка 194 · prototype

```
bool FQuicMessageTransport::TransportAuthMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const FGuid & Recipient)
```

[Разбор связанной реализации](symbols-0318.md#sym-317782)

Комментарий исходника

```
Transport an authentication message.

@param Context The message context
@param Recipient The message recipient
```

<a id="sym-317817"></a>

## FQuicMessageTransport::TransportAuthResponseMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.h, строка 204 · prototype

```
bool FQuicMessageTransport::TransportAuthResponseMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const FGuid & Recipient)
```

[Разбор связанной реализации](symbols-0318.md#sym-317783)

Комментарий исходника

```
Transport an authentication response message.

@param Context The message context
@param Recipient The message recipient
```

<a id="sym-317818"></a>

## FQuicMessageTransport::OnMetaMessageReceived

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.h, строка 214 · prototype

```
FOnQuicMetaMessageReceived & FQuicMessageTransport::OnMetaMessageReceived()
```

[Разбор связанной реализации](symbols-0318.md#sym-317784)

Комментарий исходника

```
Delegate that notifies bound functions when
a meta / authentication message has been received.

@return The delegate
```

<a id="sym-317819"></a>

## FQuicMessageTransport::OnClientConnectionChanged

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.h, строка 220 · prototype

```
FOnQuicClientConnectionChanged & FQuicMessageTransport::OnClientConnectionChanged()
```

[Разбор связанной реализации](symbols-0318.md#sym-317785)

Комментарий исходника

```
Delegate that notifies bound functions when a client
has connected to or disconnected from a remote endpoint (QuicServer).
```

<a id="sym-317820"></a>

## FQuicMessageTransport::HandleProcessorMessageDeserialized

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.h, строка 227 · prototype

```
void FQuicMessageTransport::HandleProcessorMessageDeserialized(const TSharedPtr<FQuicDeserializedMessage,ESPMode::ThreadSafe> DeserializedMessage,const FGuid NodeId) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317786)

Комментарий исходника

```
Handles deserialized transport messages.
```

<a id="sym-317821"></a>

## FQuicMessageTransport::HandleProcessorMessageSerialized

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.h, строка 234 · prototype

```
void FQuicMessageTransport::HandleProcessorMessageSerialized(TSharedPtr<FQuicSerializedMessage,ESPMode::ThreadSafe> SerializedMessage)
```

[Разбор связанной реализации](symbols-0318.md#sym-317787)

Комментарий исходника

```
Handles serialized transport messages.
```

<a id="sym-317822"></a>

## FQuicMessageTransport::HandleManagerMessageDelivered

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.h, строка 242 · prototype

```
void FQuicMessageTransport::HandleManagerMessageDelivered(const uint32 MessageId)
```

[Разбор связанной реализации](symbols-0318.md#sym-317788)

Комментарий исходника

```
Handles delivered messages.
```

<a id="sym-317823"></a>

## FQuicMessageTransport::HandleManagerMessageReceived

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.h, строка 247 · prototype

```
void FQuicMessageTransport::HandleManagerMessageReceived(const FInboundMessage InboundMessage)
```

[Разбор связанной реализации](symbols-0318.md#sym-317789)

Комментарий исходника

```
Handles received transport messages.
```

<a id="sym-317824"></a>

## FQuicMessageTransport::HandleManagerSerializeHeader

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.h, строка 252 · prototype

```
FQuicPayloadPtr FQuicMessageTransport::HandleManagerSerializeHeader(FMessageHeader & MessageHeader)
```

[Разбор связанной реализации](symbols-0318.md#sym-317790)

Комментарий исходника

```
Handles message headers that need to be serialized.
```

<a id="sym-317825"></a>

## FQuicMessageTransport::HandleManagerDeserializeHeader

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.h, строка 257 · prototype

```
FMessageHeader FQuicMessageTransport::HandleManagerDeserializeHeader(FQuicPayloadPtr HeaderData)
```

[Разбор связанной реализации](symbols-0318.md#sym-317791)

Комментарий исходника

```
Handles message headers that need to be deserialized.
```

<a id="sym-317826"></a>

## FQuicMessageTransport::HandleManagerNodeDiscovered

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.h, строка 262 · prototype

```
void FQuicMessageTransport::HandleManagerNodeDiscovered(const FGuid & DiscoveredNodeId)
```

[Разбор связанной реализации](symbols-0318.md#sym-317792)

Комментарий исходника

```
Handles discovered transport endpoints.
```

<a id="sym-317827"></a>

## FQuicMessageTransport::HandleManagerNodeLost

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.h, строка 267 · prototype

```
void FQuicMessageTransport::HandleManagerNodeLost(const FGuid & LostNodeId)
```

[Разбор связанной реализации](symbols-0318.md#sym-317793)

Комментарий исходника

```
Handles lost transport endpoints.
```

<a id="sym-317828"></a>

## FQuicMessageTransport::HandleClientConnectionChange

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Private/Transport/QuicMessageTransport.h, строка 272 · prototype

```
void FQuicMessageTransport::HandleClientConnectionChange(const FGuid & NodeId,const FIPv4Endpoint & RemoteEndpoint,const EQuicClientConnectionChange ConnectionState)
```

[Разбор связанной реализации](symbols-0318.md#sym-317794)

Комментарий исходника

```
Handles client connection changes.
```

<a id="sym-317829"></a>

## IQuicNetworkMessagingExtension::GetEndpointGuid

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Public/IQuicNetworkMessagingExtension.h, строка 27 · prototype

```
FGuid IQuicNetworkMessagingExtension::GetEndpointGuid()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317830"></a>

## IQuicNetworkMessagingExtension::SetMaxAuthenticationMessageSize

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Public/IQuicNetworkMessagingExtension.h, строка 34 · prototype

```
void IQuicNetworkMessagingExtension::SetMaxAuthenticationMessageSize(const uint32 MaxBytes)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317831"></a>

## IQuicNetworkMessagingExtension::GetNodeId

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Public/IQuicNetworkMessagingExtension.h, строка 43 · prototype

```
TOptional<FGuid> IQuicNetworkMessagingExtension::GetNodeId(const FString & RemoteEndpoint)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317832"></a>

## IQuicNetworkMessagingExtension::IsNodeAuthenticated

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Public/IQuicNetworkMessagingExtension.h, строка 51 · prototype

```
bool IQuicNetworkMessagingExtension::IsNodeAuthenticated(const FGuid & NodeId) const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317833"></a>

## IQuicNetworkMessagingExtension::SetNodeAuthenticated

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Public/IQuicNetworkMessagingExtension.h, строка 58 · prototype

```
void IQuicNetworkMessagingExtension::SetNodeAuthenticated(const FGuid & NodeId)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317834"></a>

## IQuicNetworkMessagingExtension::DisconnectNode

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Public/IQuicNetworkMessagingExtension.h, строка 65 · prototype

```
void IQuicNetworkMessagingExtension::DisconnectNode(const FGuid & NodeId)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317835"></a>

## IQuicNetworkMessagingExtension::SetConnectionCooldown

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Public/IQuicNetworkMessagingExtension.h, строка 76 · prototype

```
void IQuicNetworkMessagingExtension::SetConnectionCooldown(const bool bEnabled,const uint32 MaxAttempts,const uint32 PeriodSeconds,const uint32 CooldownSeconds,const uint32 CooldownMaxSeconds)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317836"></a>

## IQuicNetworkMessagingExtension::TransportAuthMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Public/IQuicNetworkMessagingExtension.h, строка 88 · prototype

```
bool IQuicNetworkMessagingExtension::TransportAuthMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const FGuid & Recipient)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317837"></a>

## IQuicNetworkMessagingExtension::TransportAuthResponseMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Public/IQuicNetworkMessagingExtension.h, строка 100 · prototype

```
bool IQuicNetworkMessagingExtension::TransportAuthResponseMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const FGuid & Recipient)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317838"></a>

## IQuicNetworkMessagingExtension::OnQuicMetaMessageReceived

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Public/IQuicNetworkMessagingExtension.h, строка 110 · prototype

```
FOnQuicMetaMessageReceived & IQuicNetworkMessagingExtension::OnQuicMetaMessageReceived()
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317839"></a>

## IQuicNetworkMessagingExtension::OnQuicClientConnectionChanged

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Public/IQuicNetworkMessagingExtension.h, строка 118 · prototype

```
FOnQuicClientConnectionChanged & IQuicNetworkMessagingExtension::OnQuicClientConnectionChanged()
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317840"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Public/QuicTransportMessages.h, строка 11 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnQuicMetaMessageReceived,const FGuid,const TSharedRef<IMessageContext> &)
```

Явное объявление · строки 11–11

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnQuicMetaMessageReceived,const FGuid,const TSharedRef<IMessageContext> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-317841"></a>

## FQuicMetaMessageContext::FQuicMetaMessageContext

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Public/QuicTransportMessages.h, строка 61 · function

```
FQuicMetaMessageContext::FQuicMetaMessageContext(MessageType * InMessage)
```

AST · строки 61–64

```
62 Инициализирует — : Message(InMessage) , TypeInfo(InMessage->StaticStruct())
64 Пустое тело функции.
```

<a id="sym-317842"></a>

## FQuicMetaMessageContext::~FQuicMetaMessageContext

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Public/QuicTransportMessages.h, строка 66 · function

```
FQuicMetaMessageContext::~FQuicMetaMessageContext()
```

AST · строки 66–79

```
68 Если (Message)
70   Если (TypeInfo.IsValid())
72     Вызывает TypeInfo->DestroyStruct(Message)
77   Вызывает FMemory::Free(Message)
```

<a id="sym-317843"></a>

## FQuicMetaMessageContext::GetAnnotations

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Public/QuicTransportMessages.h, строка 85 · function

```
const TMap<FName,FString> & FQuicMetaMessageContext::GetAnnotations() const
```

Границы Ctags · строки 85–85

```
85 Возвращает Annotations
```

<a id="sym-317844"></a>

## FQuicMetaMessageContext::GetAttachment

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Public/QuicTransportMessages.h, строка 86 · function

```
TSharedPtr<IMessageAttachment,ESPMode::ThreadSafe> FQuicMetaMessageContext::GetAttachment() const
```

AST · строки 86–86

```
86 Возвращает Attachment
```

<a id="sym-317845"></a>

## FQuicMetaMessageContext::GetExpiration

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Public/QuicTransportMessages.h, строка 87 · function

```
const FDateTime & FQuicMetaMessageContext::GetExpiration() const
```

Границы Ctags · строки 87–87

```
87 Возвращает Expiration
```

<a id="sym-317846"></a>

## FQuicMetaMessageContext::GetMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Public/QuicTransportMessages.h, строка 88 · function

```
const void * FQuicMetaMessageContext::GetMessage() const
```

AST · строки 88–88

```
88 Возвращает Message
```

<a id="sym-317847"></a>

## FQuicMetaMessageContext::GetMessageTypeInfo

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Public/QuicTransportMessages.h, строка 89 · function

```
const TWeakObjectPtr<UScriptStruct> & FQuicMetaMessageContext::GetMessageTypeInfo() const
```

Границы Ctags · строки 89–89

```
89 Возвращает TypeInfo
```

<a id="sym-317848"></a>

## FQuicMetaMessageContext::GetOriginalContext

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Public/QuicTransportMessages.h, строка 90 · function

```
TSharedPtr<IMessageContext,ESPMode::ThreadSafe> FQuicMetaMessageContext::GetOriginalContext() const
```

AST · строки 90–90

```
90 Возвращает OriginalContext
```

<a id="sym-317849"></a>

## FQuicMetaMessageContext::GetRecipients

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Public/QuicTransportMessages.h, строка 91 · function

```
const TArray<FMessageAddress> & FQuicMetaMessageContext::GetRecipients() const
```

Границы Ctags · строки 91–91

```
91 Возвращает Recipients
```

<a id="sym-317850"></a>

## FQuicMetaMessageContext::GetScope

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Public/QuicTransportMessages.h, строка 92 · function

```
EMessageScope FQuicMetaMessageContext::GetScope() const
```

AST · строки 92–92

```
92 Возвращает Scope
```

<a id="sym-317851"></a>

## FQuicMetaMessageContext::GetFlags

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Public/QuicTransportMessages.h, строка 93 · function

```
EMessageFlags FQuicMetaMessageContext::GetFlags() const
```

AST · строки 93–93

```
93 Возвращает Flags
```

<a id="sym-317852"></a>

## FQuicMetaMessageContext::GetSender

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Public/QuicTransportMessages.h, строка 94 · function

```
const FMessageAddress & FQuicMetaMessageContext::GetSender() const
```

Границы Ctags · строки 94–94

```
94 Возвращает Sender
```

<a id="sym-317853"></a>

## FQuicMetaMessageContext::GetForwarder

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Public/QuicTransportMessages.h, строка 95 · function

```
const FMessageAddress & FQuicMetaMessageContext::GetForwarder() const
```

Границы Ctags · строки 95–95

```
95 Возвращает Sender
```

<a id="sym-317854"></a>

## FQuicMetaMessageContext::GetSenderThread

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Public/QuicTransportMessages.h, строка 96 · function

```
ENamedThreads::Type FQuicMetaMessageContext::GetSenderThread() const
```

AST · строки 96–96

```
96 Возвращает SenderThread
```

<a id="sym-317855"></a>

## FQuicMetaMessageContext::GetTimeForwarded

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Public/QuicTransportMessages.h, строка 97 · function

```
const FDateTime & FQuicMetaMessageContext::GetTimeForwarded() const
```

Границы Ctags · строки 97–97

```
97 Возвращает TimeSent
```

<a id="sym-317856"></a>

## FQuicMetaMessageContext::GetTimeSent

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Public/QuicTransportMessages.h, строка 98 · function

```
const FDateTime & FQuicMetaMessageContext::GetTimeSent() const
```

Границы Ctags · строки 98–98

```
98 Возвращает TimeSent
```

<a id="sym-317857"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Experimental/QuicMessaging/Source/QuicMessaging/Public/QuicTransportNotifications.h, строка 29 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnQuicClientConnectionChanged,const FGuid &,const FIPv4Endpoint &,const EQuicClientConnectionState)
```

Явное объявление · строки 29–29

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnQuicClientConnectionChanged,const FGuid &,const FIPv4Endpoint &,const EQuicClientConnectionState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-317858"></a>

## FInboundBuffer::FInboundBuffer

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicBuffers.h, строка 34 · function

```
FInboundBuffer::FInboundBuffer()
```

AST · строки 34–40

```
35 Инициализирует — : bHeaderDeserialized(false) , HandlerAddress(QUIC_ADDR()) , HandlerEndpoint(FIPv4Endpoint::Any) , MessageHeader(FMessageHeader()) , InboundData(nullptr)
40 Пустое тело функции.
```

<a id="sym-317859"></a>

## FInboundBuffer::FInboundBuffer

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicBuffers.h, строка 43 · function

```
FInboundBuffer::FInboundBuffer(const QUIC_ADDR InHandlerAddress,const FIPv4Endpoint InHandlerEndpoint,const FQuicPayloadPtr InInboundData)
```

AST · строки 43–50

```
45 Инициализирует — : bHeaderDeserialized(false) , HandlerAddress(InHandlerAddress) , HandlerEndpoint(InHandlerEndpoint) , MessageHeader(FMessageHeader()) , InboundData(InInboundData)
50 Пустое тело функции.
```

<a id="sym-317860"></a>

## FInboundQuicBuffer::FInboundQuicBuffer

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicBuffers.h, строка 74 · function

```
FInboundQuicBuffer::FInboundQuicBuffer()
```

AST · строки 74–81

```
75 Инициализирует — : StreamId(0) , Stream(nullptr) , bEndOfStream(false) , PeerAddress(FIPv4Endpoint::Any) , BufferLength(0) , Data(TMap<uint8*, uint32>())
81 Пустое тело функции.
```

<a id="sym-317861"></a>

## FInboundQuicBuffer::FInboundQuicBuffer

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicBuffers.h, строка 84 · function

```
FInboundQuicBuffer::FInboundQuicBuffer(const uint64 InStreamId,HQUIC InStream,const bool bInEndOfStream,const FIPv4Endpoint InPeerAddress,const uint64 InBufferLength)
```

AST · строки 84–93

```
87 Инициализирует — : StreamId(InStreamId) , Stream(InStream) , bEndOfStream(bInEndOfStream) , PeerAddress(InPeerAddress) , BufferLength(InBufferLength) , Data(TMap<uint8*, uint32>())
93 Пустое тело функции.
```

<a id="sym-317862"></a>

## QuicCertificateUtils::GeneratePrivateKey

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicCertificate.h, строка 33 · function

```
bool QuicCertificateUtils::GeneratePrivateKey(EVP_PKEY * PrivateKey)
```

AST · строки 33–57

```
35 Если (!PrivateKey)
37   Возвращает false
41 Объявляет — RSA* Rsa = RSA_new();
44 Объявляет — BIGNUM* BigNum = BN_new();
45 Вызывает BN_set_word(BigNum, RSA_F4)
46 Вызывает RSA_generate_key_ex(Rsa, 2048, BigNum, nullptr)
47 Вызывает BN_free(BigNum)
50 Если (!EVP_PKEY_assign_RSA(PrivateKey, Rsa))
52   Вызывает EVP_PKEY_free(PrivateKey)
53   Возвращает false
56 Возвращает true
```

<a id="sym-317863"></a>

## QuicCertificateUtils::PrivateKeyToString

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicCertificate.h, строка 65 · function

```
char * QuicCertificateUtils::PrivateKeyToString(EVP_PKEY * PrivateKey)
```

AST · строки 65–87

```
67 Объявляет — BIO* Bio = BIO_new(BIO_s_mem());
69 Объявляет — int Ret = PEM_write_bio_PrivateKey(Bio, PrivateKey, NULL, NULL, 0, NULL, NULL);
71 Если (Ret != 1)
73   Вызывает BIO_free(Bio)
76 Вызывает BIO_flush(Bio)
78 Объявляет — char* Text;
79 Объявляет — long Length = BIO_get_mem_data(Bio, &Text);
80 Объявляет — char* Result = new char[Length + 1];
81 Вызывает FMemory::Memcpy(Result, Text, Length)
82 Записывает в Result[Length] значение 0
84 Вызывает BIO_free(Bio)
86 Возвращает Result
```

<a id="sym-317864"></a>

## QuicCertificateUtils::GenerateCertificate

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicCertificate.h, строка 96 · function

```
bool QuicCertificateUtils::GenerateCertificate(EVP_PKEY * PrivateKey,X509 * x509)
```

AST · строки 96–133

```
98 Если (!x509)
100   Возвращает false
104 Вызывает ASN1_INTEGER_set(X509_get_serialNumber(x509), 1)
107 Вызывает X509_gmtime_adj(X509_get_notBefore(x509), 0)
108 Вызывает X509_gmtime_adj(X509_get_notAfter(x509), 31536000L)
111 Вызывает X509_set_pubkey(x509, PrivateKey)
114 Объявляет — X509_NAME* SubjectName = X509_get_subject_name(x509);
117 Вызывает X509_NAME_add_entry_by_txt(SubjectName, "C", MBSTRING_ASC, (unsigned char*)"CA", -1, -1, 0)
118 Вызывает X509_NAME_add_entry_by_txt(SubjectName, "O", MBSTRING_ASC, (unsigned char*)"MyCompany", -1, -1, 0)
119 Вызывает X509_NAME_add_entry_by_txt(SubjectName, "CN", MBSTRING_ASC, (unsigned char*)"localhost", -1, -1, 0)
122 Вызывает X509_set_issuer_name(x509, SubjectName)
125 Если (!X509_sign(x509, PrivateKey, EVP_sha1()))
128   Вызывает X509_free(x509)
129   Возвращает false
132 Возвращает true
```

<a id="sym-317865"></a>

## QuicCertificateUtils::X509ToString

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicCertificate.h, строка 141 · function

```
char * QuicCertificateUtils::X509ToString(X509 * x509)
```

AST · строки 141–154

```
143 Объявляет — BIO* Bio = BIO_new(BIO_s_mem());
144 Объявляет — int Ret = PEM_write_bio_X509(Bio, x509);
146 Объявляет — char* Text;
147 Объявляет — long Length = BIO_get_mem_data(Bio, &Text);
148 Объявляет — char* Result = new char[Length + 1];
149 Вызывает FMemory::Memcpy(Result, Text, Length)
150 Записывает в Result[Length] значение 0
152 Вызывает BIO_free(Bio)
153 Возвращает Result
```

<a id="sym-317866"></a>

## QuicCertificateUtils::GetSelfSignedPaths

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicCertificate.h, строка 160 · function

```
TTuple<FString,FString> QuicCertificateUtils::GetSelfSignedPaths()
```

AST · строки 160–173

```
162 Объявляет — IPlatformFile& FileManager = FPlatformFileManager::Get().GetPlatformFile();
164 Объявляет — FString EngineCertificates = FileManager.ConvertToAbsolutePathForExternalAppForWrite( *FPaths::EngineContentDir()) + TEXT("Certificates");
167 Объявляет — FString CertificatesDir = EngineCertificates + TEXT("/QuicMessaging");
169 Объявляет — FString CertificateFile = CertificatesDir + TEXT("/transportcert.pem");
170 Объявляет — FString PrivateKeyFile = CertificatesDir + TEXT("/transportkey.key");
172 Возвращает TTuple<FString, FString>(CertificateFile, PrivateKeyFile)
```

<a id="sym-317867"></a>

## QuicCertificateUtils::CreateSelfSigned

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicCertificate.h, строка 179 · function

```
bool QuicCertificateUtils::CreateSelfSigned()
```

AST · строки 179–212

```
182 Объявляет — EVP_PKEY* PrivateKey = EVP_PKEY_new();
184 Если (!GeneratePrivateKey(PrivateKey))
186   Возвращает false
190 Объявляет — X509* x509 = X509_new();
192 Если (!GenerateCertificate(PrivateKey, x509))
194   Возвращает false
197 Объявляет — TTuple<FString, FString> Paths = GetSelfSignedPaths();
199 Объявляет — FString CertificateFile = Paths.Key;
200 Объявляет — FString PrivateKeyFile = Paths.Value;
202 Объявляет — FString CertificateString = ANSI_TO_TCHAR(X509ToString(x509));
203 Объявляет — FString PrivateKeyString = CertificateString + ANSI_TO_TCHAR(PrivateKeyToString(PrivateKey));
205 Вызывает FFileHelper::SaveStringToFile(CertificateString, *CertificateFile)
206 Вызывает FFileHelper::SaveStringToFile(PrivateKeyString, *PrivateKeyFile)
208 Вызывает X509_free(x509)
209 Вызывает EVP_PKEY_free(PrivateKey)
211 Возвращает true
```

<a id="sym-317868"></a>

## FQuicClient::StartEndpoint

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.cpp, строка 6 · function

```
void FQuicClient::StartEndpoint()
```

AST · строки 6–53

```
8 Объявляет — QUIC_STATUS Status;
13 Если (QUIC_FAILED(Status = MsQuic->ConnectionOpen(Registration, ClientConnectionCallback, this, &ClientConnection)))
16   Записывает в ConnectionState значение EQuicClientState::Failed
17   Записывает в EndpointError значение QuicUtils::ConvertQuicStatus(Status)
19   Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[QuicClient] Could not open connection: %ls.", *QuicUtils::GetEndpointErrorString(EndpointError))
23   Завершает вызов без значения
26 Если (ClientConfig->EncryptionMode == EEncryptionMode::Disabled)
28   Объявляет — constexpr BOOLEAN Value = true;
30   Вызывает MsQuic->SetParam(ClientConnection, QUIC_PARAM_CONN_DISABLE_1RTT_ENCRYPTION, sizeof(Value), &Value)
38 Если (QUIC_FAILED(Status = MsQuic->ConnectionStart(ClientConnection, QuicConfig, QUIC_ADDRESS_FAMILY_INET, StringCast<ANSICHAR>(*Endpoint.Address.ToString()).Get(), Endpoint.Port)))
42   Записывает в ConnectionState значение EQuicClientState::Failed
43   Записывает в EndpointError значение QuicUtils::ConvertQuicStatus(Status)
45   Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[QuicClient] Could not start connection: %ls.", *QuicUtils::GetEndpointErrorString(EndpointError))
49   Завершает вызов без значения
52 Вызывает UE_LOGF(LogQuicMessagingTransport, Verbose, "[QuicClient] Started client.")
```

<a id="sym-317869"></a>

## FQuicClient::StopEndpoint

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.cpp, строка 56 · function

```
void FQuicClient::StopEndpoint()
```

AST · строки 56–93

```
58 Если (IsStopping())
60   Завершает вызов без значения
63 Вызывает UE_LOGF(LogQuicMessagingTransport, Verbose, "[QuicClient] Stopping client ...")
65 Вызывает Stop()
67 Если (ConnectionState == EQuicClientState::Connecting)
69   Записывает в ConnectionState значение EQuicClientState::Disconnected
72 Если (MsQuic)
74   Если (ClientConnection)
77     Если (ConnectionState != EQuicClientState::Stopped)
79       Если ((EndpointError == EQuicEndpointError::Normal || EndpointError == EQuicEndpointError::ConnectionAbort) && ConnectionState != EQuicClientState::Closed)
83         Вызывает MsQuic->ConnectionShutdown(ClientConnection, QUIC_CONNECTION_SHUTDOWN_FLAG_NONE, 0)
84         Вызывает MsQuic->ConnectionClose(ClientConnection)
87       Записывает в ConnectionState значение EQuicClientState::Stopped
92 Вызывает UE_LOGF(LogQuicMessagingTransport, Verbose, "[QuicClient] Stopped client.")
```

<a id="sym-317870"></a>

## FQuicClient::IsEndpointReady

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.cpp, строка 96 · function

```
bool FQuicClient::IsEndpointReady()
```

Результат определяет оператор == для левого операнда ConnectionState и правого операнда EQuicClientState::Connected.

AST · строки 96–99

```
98 Возвращает ConnectionState == EQuicClientState::Connected
```

<a id="sym-317871"></a>

## FQuicClient::UpdateEndpoint

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.cpp, строка 102 · function

```
void FQuicClient::UpdateEndpoint()
```

AST · строки 102–110

```
104 Если (IsStopping() || ConnectionState != EQuicClientState::Connected)
106   Завершает вызов без значения
109 Вызывает ConsumeMessages()
```

<a id="sym-317872"></a>

## FQuicClient::ConsumeInboundMessages

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.cpp, строка 113 · function

```
void FQuicClient::ConsumeInboundMessages()
```

AST · строки 113–131

```
115 Если (InboundMessages.IsEmpty())
117   Завершает вызов без значения
120 Объявляет — double CurrentTime = FPlatformTime::Seconds();
121 Объявляет — const double ConsumeLimit = CurrentTime + MaxConsumeTime.GetTotalSeconds();
123 Объявляет — FInboundMessage InboundMessage;
125 Цикл с условием — while (CurrentTime < ConsumeLimit && InboundMessages.Dequeue(InboundMessage))
127   Вызывает MessageInboundDelegate.ExecuteIfBound(InboundMessage)
129   Записывает в CurrentTime значение FPlatformTime::Seconds()
```

<a id="sym-317873"></a>

## FQuicClient::ProcessInboundBuffers

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.cpp, строка 134 · function

```
void FQuicClient::ProcessInboundBuffers()
```

AST · строки 134–158

```
136 Если (InboundQuicBuffers.IsEmpty())
138   Завершает вызов без значения
141 Объявляет — double CurrentTime = FPlatformTime::Seconds();
142 Объявляет — const double ConsumeLimit = CurrentTime + MaxConsumeTime.GetTotalSeconds();
144 Объявляет — FInboundQuicBuffer InboundBuffer;
146 Цикл с условием — while (CurrentTime < ConsumeLimit && InboundQuicBuffers.Dequeue(InboundBuffer))
148   Если (ReceiveFromStream(InboundBuffer))
150     Если (InboundBuffer.bEndOfStream)
152       Вызывает ReachedEndOfStream(InboundBuffer)
156   Записывает в CurrentTime значение FPlatformTime::Seconds()
```

<a id="sym-317874"></a>

## FQuicClient::ConsumeOutboundMessages

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.cpp, строка 161 · function

```
void FQuicClient::ConsumeOutboundMessages()
```

AST · строки 161–179

```
163 Если (OutboundMessages.IsEmpty())
165   Завершает вызов без значения
168 Объявляет — double CurrentTime = FPlatformTime::Seconds();
169 Объявляет — const double ConsumeLimit = CurrentTime + MaxConsumeTime.GetTotalSeconds();
171 Объявляет — FOutboundMessage OutboundMessage;
173 Цикл с условием — while (CurrentTime < ConsumeLimit && OutboundMessages.Dequeue(OutboundMessage))
175   Вызывает SendToStream(OutboundMessage)
177   Записывает в CurrentTime значение FPlatformTime::Seconds()
```

<a id="sym-317875"></a>

## FQuicClient::CollectStatistics

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.cpp, строка 182 · function

```
void FQuicClient::CollectStatistics()
```

AST · строки 182–210

```
184 Если (IsStopping() || ConnectionState != EQuicClientState::Connected)
186   Завершает вызов без значения
189 Если (MsQuic == nullptr)
191   Завершает вызов без значения
194 Объявляет — QUIC_STATISTICS Stats{};
196 Объявляет — QUIC_STATUS Status;
198 Если (QUIC_FAILED(Status = GetConnectionStats(ClientConnection, Stats)))
200   Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[QuicClient] Could not collect statistics: %ls.", *QuicUtils::ConvertResult(Status))
204   Завершает вызов без значения
207 Объявляет — FMessageTransportStatistics TransportStats = ConvertStatistics(Endpoint, Stats);
209 Вызывает StatisticsUpdatedDelegate.ExecuteIfBound(TransportStats)
```

<a id="sym-317876"></a>

## FQuicClient::EnqueueOutboundMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.cpp, строка 213 · function

```
void FQuicClient::EnqueueOutboundMessage(const FOutboundMessage & OutboundMessage)
```

Передаёт управление OutboundMessages.Enqueue с аргументами OutboundMessage. Сам вызов записан как отдельная инструкция.

AST · строки 213–216

```
215 Вызывает OutboundMessages.Enqueue(OutboundMessage)
```

<a id="sym-317877"></a>

## FQuicClient::SendHello

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.cpp, строка 219 · function

```
void FQuicClient::SendHello(FIPv4Endpoint RemoteEndpoint)
```

AST · строки 219–234

```
221 Если (IsStopping() || ConnectionState != EQuicClientState::Connected)
223   Завершает вызов без значения
226 Объявляет — FMessageHeader MessageHeader(EQuicMessageType::Hello, FGuid(), LocalNodeId, 0);
227 Объявляет — const FQuicPayloadPtr MetaBuffer = SerializeHeaderDelegate.Execute(MessageHeader);
229 Объявляет — const FOutboundMessage OutboundMessage(RemoteEndpoint, MetaBuffer);
231 Вызывает EnqueueOutboundMessage(OutboundMessage)
233 Вызывает UE_LOGF(LogQuicMessagingTransport, Verbose, "[QuicClient] Sent hello.")
```

<a id="sym-317878"></a>

## FQuicClient::SendBye

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.cpp, строка 237 · function

```
void FQuicClient::SendBye()
```

AST · строки 237–252

```
239 Если (IsStopping() || ConnectionState != EQuicClientState::Connected)
241   Завершает вызов без значения
244 Объявляет — FMessageHeader MessageHeader(EQuicMessageType::Bye, FGuid(), LocalNodeId, 0);
245 Объявляет — const FQuicPayloadPtr MetaBuffer = SerializeHeaderDelegate.Execute(MessageHeader);
247 Объявляет — const FOutboundMessage OutboundMessage(Endpoint, MetaBuffer);
249 Вызывает SendToStream(OutboundMessage)
251 Вызывает UE_LOGF(LogQuicMessagingTransport, Verbose, "[QuicClient] Sent bye.")
```

<a id="sym-317879"></a>

## _Function_class_

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.cpp, строка 255 · function

```
_Function_class_(QUIC_CONNECTION_CALLBACK)
```

Границы Ctags · строки 255–357

```
259 Объявляет — FQuicClient* ClientContext = static_cast<FQuicClient*>(Context);
261 Выбор ветви — switch (Event->Type)
264   Ветка QUIC_CONNECTION_EVENT_CONNECTED
270     Вызывает ClientContext->OnConnectionConnected()
272     Выходит из ближайшего цикла или switch — break;
274   Ветка QUIC_CONNECTION_EVENT_SHUTDOWN_INITIATED_BY_TRANSPORT
280     Вызывает ClientContext->OnConnectionShutdownByTransport(Event->SHUTDOWN_INITIATED_BY_TRANSPORT.Status)
282     Выходит из ближайшего цикла или switch — break;
284   Ветка QUIC_CONNECTION_EVENT_SHUTDOWN_INITIATED_BY_PEER
290     Вызывает ClientContext->OnConnectionShutdownByPeer(Event->SHUTDOWN_INITIATED_BY_PEER.ErrorCode)
292     Выходит из ближайшего цикла или switch — break;
294   Ветка QUIC_CONNECTION_EVENT_SHUTDOWN_COMPLETE
300     Вызывает ClientContext->OnConnectionShutdownComplete(Connection, Event->SHUTDOWN_COMPLETE.AppCloseInProgress)
302     Выходит из ближайшего цикла или switch — break;
304   Ветка QUIC_CONNECTION_EVENT_RESUMPTION_TICKET_RECEIVED
310     Вызывает ClientContext->OnConnectionResumptionTicketReceived()
312     Выходит из ближайшего цикла или switch — break;
314   Ветка QUIC_CONNECTION_EVENT_PEER_STREAM_STARTED
320     Объявляет — FIPv4Endpoint* PeerAddress = new FIPv4Endpoint(ClientContext->Endpoint);
322     Объявляет — FStreamCallbackInfo* StreamCallbackInfo = new FStreamCallbackInfo();
323     Записывает в StreamCallbackInfo->Endpoint значение ClientContext
324     Записывает в StreamCallbackInfo->PeerAddress значение PeerAddress
326     Вызывает ClientContext->MsQuic->SetCallbackHandler(Event->PEER_STREAM_STARTED.Stream, reinterpret_cast<void*>(ClientStreamCallback), StreamCallbackInfo)
329     Вызывает ClientContext->OnConnectionPeerStreamStarted(Event->PEER_STREAM_STARTED.Stream)
331     Выходит из ближайшего цикла или switch — break;
334   Ветка QUIC_CONNECTION_EVENT_DATAGRAM_RECEIVED
335   Ветка QUIC_CONNECTION_EVENT_DATAGRAM_SEND_STATE_CHANGED
336   Ветка QUIC_CONNECTION_EVENT_DATAGRAM_STATE_CHANGED
337   Ветка QUIC_CONNECTION_EVENT_IDEAL_PROCESSOR_CHANGED
338   Ветка QUIC_CONNECTION_EVENT_LOCAL_ADDRESS_CHANGED
339   Ветка QUIC_CONNECTION_EVENT_PEER_ADDRESS_CHANGED
340   Ветка QUIC_CONNECTION_EVENT_PEER_CERTIFICATE_RECEIVED
341   Ветка QUIC_CONNECTION_EVENT_PEER_NEEDS_STREAMS
342   Ветка QUIC_CONNECTION_EVENT_RESUMED
343   Ветка QUIC_CONNECTION_EVENT_STREAMS_AVAILABLE
345     Выходит из ближайшего цикла или switch — break;
347   Ветка default
349     Вызывает UE_LOGF(LogQuicMessagingTransport, Warning, "[QuicClient] Received unhandled connection event: %d", Event->Type)
352     Выходит из ближайшего цикла или switch — break;
356 Возвращает QUIC_STATUS_SUCCESS
```

<a id="sym-317880"></a>

## _Function_class_

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.cpp, строка 360 · function

```
_Function_class_(QUIC_STREAM_CALLBACK)
```

Границы Ctags · строки 360–438

```
364 Объявляет — const FStreamCallbackInfo* CallbackInfo = static_cast<FStreamCallbackInfo*>(Context);
365 Объявляет — FQuicClient* ClientContext = static_cast<FQuicClient*>(CallbackInfo->Endpoint);
367 Выбор ветви — switch (Event->Type)
370   Ветка QUIC_STREAM_EVENT_SEND_COMPLETE
376     Вызывает ClientContext->OnStreamSendComplete(Stream, Event)
378     Выходит из ближайшего цикла или switch — break;
380   Ветка QUIC_STREAM_EVENT_RECEIVE
386     Вызывает ClientContext->OnStreamReceive(Stream, *CallbackInfo->PeerAddress, Event)
388     Возвращает QUIC_STATUS_PENDING
391   Ветка QUIC_STREAM_EVENT_PEER_SEND_ABORTED
397     Вызывает ClientContext->OnStreamPeerSendAborted(Stream)
399     Выходит из ближайшего цикла или switch — break;
401   Ветка QUIC_STREAM_EVENT_PEER_SEND_SHUTDOWN
407     Выходит из ближайшего цикла или switch — break;
409   Ветка QUIC_STREAM_EVENT_SHUTDOWN_COMPLETE
415     Вызывает ClientContext->OnStreamShutdownComplete(Stream)
416     Операция — delete CallbackInfo
418     Выходит из ближайшего цикла или switch — break;
420   Ветка QUIC_STREAM_EVENT_START_COMPLETE
421   Ветка QUIC_STREAM_EVENT_PEER_ACCEPTED
422   Ветка QUIC_STREAM_EVENT_PEER_RECEIVE_ABORTED
423   Ветка QUIC_STREAM_EVENT_IDEAL_SEND_BUFFER_SIZE
424   Ветка QUIC_STREAM_EVENT_SEND_SHUTDOWN_COMPLETE
426     Выходит из ближайшего цикла или switch — break;
428   Ветка default
430     Вызывает UE_LOGF(LogQuicMessagingTransport, Warning, "[QuicClient] Received unhandled stream event: %d", Event->Type)
433     Выходит из ближайшего цикла или switch — break;
437 Возвращает QUIC_STATUS_SUCCESS
```

<a id="sym-317881"></a>

## FQuicClient::OnConnectionConnected

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.cpp, строка 441 · function

```
void FQuicClient::OnConnectionConnected()
```

AST · строки 441–450

```
443 Записывает в ConnectionState значение EQuicClientState::Connected
445 Вызывает EndpointConnectedDelegate.ExecuteIfBound(Endpoint)
447 Вызывает UE_LOGF(LogQuicMessagingTransport, Verbose, "[QuicClient] Handshake completed. Server: %ls / LocalNodeId: %ls / ThreadId: %d.", *Endpoint.ToString(), *LocalNodeId.ToString(), Thread->GetThreadID())
```

<a id="sym-317882"></a>

## FQuicClient::OnConnectionShutdownByTransport

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.cpp, строка 453 · function

```
void FQuicClient::OnConnectionShutdownByTransport(QuicUtils::HRESULT Status)
```

AST · строки 453–470

```
455 Записывает в ConnectionState значение EQuicClientState::Disconnected
456 Записывает в bTransportClosed значение true
458 Записывает в EndpointError значение QuicUtils::ConvertQuicStatus(Status)
460 Вызывает UE_LOGF(LogQuicMessagingTransport, Verbose, "[QuicClient] Connection end (by transport). Server: %ls.", *Endpoint.ToString())
464 Если (EndpointError != EQuicEndpointError::Normal)
466   Вызывает UE_LOGF(LogQuicMessagingTransport, Warning, "[QuicClient] Shutdown reason: %ls", *QuicUtils::GetEndpointErrorString(EndpointError))
```

<a id="sym-317883"></a>

## FQuicClient::OnConnectionShutdownByPeer

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.cpp, строка 473 · function

```
void FQuicClient::OnConnectionShutdownByPeer(QUIC_UINT62 ErrorCode)
```

AST · строки 473–481

```
475 Записывает в ConnectionState значение EQuicClientState::Disconnected
476 Записывает в bTransportClosed значение true
478 Вызывает UE_LOGF(LogQuicMessagingTransport, Verbose, "[QuicClient] Connection end (by peer). Server: %ls / Error code: %lld.", *Endpoint.ToString(), ErrorCode)
```

<a id="sym-317884"></a>

## FQuicClient::OnConnectionShutdownComplete

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.cpp, строка 484 · function

```
void FQuicClient::OnConnectionShutdownComplete(HQUIC Connection,BOOLEAN AppCloseInProgress)
```

AST · строки 484–503

```
486 Если (!AppCloseInProgress)
488   Вызывает UE_LOGF(LogQuicMessagingTransport, Verbose, "[QuicClient] Connection shutdown complete. Server: %ls.", *Endpoint.ToString())
492   Если (MsQuic && ConnectionState != EQuicClientState::Stopped)
494     Если (ConnectionState != EQuicClientState::Closed)
496       Вызывает MsQuic->ConnectionClose(Connection)
497       Записывает в ConnectionState значение EQuicClientState::Closed
500     Вызывает EndpointDisconnectedDelegate.ExecuteIfBound(Endpoint, EndpointError)
```

<a id="sym-317885"></a>

## FQuicClient::OnConnectionResumptionTicketReceived

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.cpp, строка 506 · function

```
void FQuicClient::OnConnectionResumptionTicketReceived()
```

Передаёт управление UE_LOGF с аргументами LogQuicMessagingTransport, Verbose, "[QuicClient] Resumption ticket received.". Сам вызов записан как отдельная инструкция.

AST · строки 506–510

```
508 Вызывает UE_LOGF(LogQuicMessagingTransport, Verbose, "[QuicClient] Resumption ticket received.")
```

<a id="sym-317886"></a>

## FQuicClient::OnConnectionPeerStreamStarted

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.cpp, строка 513 · function

```
void FQuicClient::OnConnectionPeerStreamStarted(HQUIC Stream)
```

AST · строки 513–532

```
515 Объявляет — const uint64 StreamId = GetStreamId(Stream);
518 Объявляет — const FQuicPayloadPtr InboundData = MakeShared<TArray<uint8>, ESPMode::ThreadSafe>();
520 Объявляет — FScopeLock InboundLock(&InboundBuffersCS);
522 Объявляет — const QUIC_ADDR LocalAddress = GetAddressFromEndpoint(Endpoint);
523 Объявляет — const FInboundBuffer InboundBuffer(LocalAddress, FIPv4Endpoint::Any, InboundData);
524 Объявляет — const FAddrStream AddressStreamKey(Endpoint, StreamId);
526 Вызывает InboundBuffers.Add(AddressStreamKey, InboundBuffer)
529 Вызывает UE_LOGF(LogQuicMessagingTransport, VeryVerbose, "[QuicClient] Peer stream started. Server: %ls / StreamId: %lld.", *Endpoint.ToString(), StreamId)
```

<a id="sym-317887"></a>

## FQuicClient::OnStreamShutdownComplete

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.cpp, строка 535 · function

```
void FQuicClient::OnStreamShutdownComplete(HQUIC Stream) const
```

AST · строки 535–541

```
537 Если (MsQuic)
539   Вызывает MsQuic->StreamClose(Stream)
```

<a id="sym-317888"></a>

## FQuicClient::SendToStream

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.cpp, строка 544 · function

```
void FQuicClient::SendToStream(const FOutboundMessage & OutboundMessage)
```

AST · строки 544–619

```
546 Объявляет — HQUIC Stream = nullptr;
547 Объявляет — QUIC_STATUS Status;
549 Объявляет — FIPv4Endpoint* PeerAddress = new FIPv4Endpoint(Endpoint);
551 Объявляет — FStreamCallbackInfo* StreamCallbackInfo = new FStreamCallbackInfo();
552 Записывает в StreamCallbackInfo->Endpoint значение this
553 Записывает в StreamCallbackInfo->PeerAddress значение PeerAddress
558 Если (QUIC_FAILED(Status = MsQuic->StreamOpen(ClientConnection, QUIC_STREAM_OPEN_FLAG_UNIDIRECTIONAL, ClientStreamCallback, StreamCallbackInfo, &Stream)))
561   Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[QuicClient] Could not open stream: %ls.", *QuicUtils::ConvertResult(Status))
563   Завершает вызов без значения
569 Если (QUIC_FAILED(Status = MsQuic->StreamStart(Stream, QUIC_STREAM_START_FLAG_NONE)))
571   Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[QuicClient] Could not start stream: %ls.", *QuicUtils::ConvertResult(Status))
574   Вызывает MsQuic->StreamClose(Stream)
575   Завершает вызов без значения
578 Объявляет — const uint64 StreamId = GetStreamId(Stream);
583 Объявляет — const FQuicBufferRef MetaBuffer = MakeShared<QUIC_BUFFER, ESPMode::ThreadSafe>();
584 Объявляет — const FQuicBufferRef MessageBuffer = MakeShared<QUIC_BUFFER, ESPMode::ThreadSafe>();
586 Записывает в MetaBuffer->Buffer значение OutboundMessage.SerializedHeader->GetData()
587 Записывает в MetaBuffer->Length значение OutboundMessage.SerializedHeader->Num()
589 Вызывает RegisterStreamMessage(StreamId, *PeerAddress, !OutboundMessage.bHasPayload, OutboundMessage, MetaBuffer, MessageBuffer)
592 Если (QUIC_FAILED(Status = MsQuic->StreamSend(Stream, &*MetaBuffer, 1, OutboundMessage.bHasPayload ? QUIC_SEND_FLAG_NONE : QUIC_SEND_FLAG_FIN, StreamCallbackInfo)))
595   Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[QuicClient] Could not send meta on stream: %ls.", *QuicUtils::ConvertResult(Status))
598   Вызывает MsQuic->StreamShutdown(Stream, QUIC_STREAM_SHUTDOWN_FLAG_ABORT, 0)
599   Завершает вызов без значения
603 Если (!OutboundMessage.bHasPayload)
605   Завершает вызов без значения
608 Записывает в MessageBuffer->Buffer значение OutboundMessage.SerializedPayload->GetData()
609 Записывает в MessageBuffer->Length значение OutboundMessage.SerializedPayload->Num()
611 Если (QUIC_FAILED(Status = MsQuic->StreamSend(Stream, &*MessageBuffer, 1, QUIC_SEND_FLAG_FIN, StreamCallbackInfo)))
614   Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[QuicClient] Could not send message on stream: %ls.", *QuicUtils::ConvertResult(Status))
617   Вызывает MsQuic->StreamShutdown(Stream, QUIC_STREAM_SHUTDOWN_FLAG_ABORT, 0)
```

<a id="sym-317889"></a>

## FQuicClient::ReceiveFromStream

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.cpp, строка 622 · function

```
bool FQuicClient::ReceiveFromStream(const FInboundQuicBuffer & QuicBuffer)
```

AST · строки 622–671

```
624 Объявляет — FScopeLock InboundLock(&InboundBuffersCS);
626 Объявляет — const FAddrStream AddressStreamKey(QuicBuffer.PeerAddress, QuicBuffer.StreamId);
628 Объявляет — FInboundBuffer* Buffer = InboundBuffers.Find(AddressStreamKey);
630 Если (!Buffer)
632   Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[QuicClient] Invalid inbound buffer in ReceiveFromStream %lld.", QuicBuffer.StreamId)
636   Возвращает false
639 Объявляет — const FQuicPayloadPtr& InboundData = Buffer->InboundData;
641 Перебор — for (const TPair<uint8*, uint32> InboundBuffer : QuicBuffer.Data)
643   Вызывает Buffer->InboundData->Append(InboundBuffer.Key, InboundBuffer.Value)
647 Если (!Buffer->bHeaderDeserialized && InboundData->Num() >= QUIC_MESSAGE_HEADER_SIZE)
650   Объявляет — const FQuicPayloadPtr HeaderData = MakeShared<TArray<uint8>, ESPMode::ThreadSafe>();
651   Вызывает HeaderData->Append(InboundData->GetData(), QUIC_MESSAGE_HEADER_SIZE)
652   Объявляет — const FMessageHeader MessageHeader = DeserializeHeaderDelegate.Execute(HeaderData);
654   Записывает в Buffer->MessageHeader значение MessageHeader
655   Записывает в Buffer->bHeaderDeserialized значение true
657   Вызывает InboundData->RemoveAt(0, QUIC_MESSAGE_HEADER_SIZE)
659   Объявляет — const uint32& SerializedMessageSize = MessageHeader.SerializedMessageSize;
660   Вызывает InboundData->Reserve(SerializedMessageSize)
663 Вызывает InboundLock.Unlock()
665 Если (MsQuic)
667   Вызывает MsQuic->StreamReceiveComplete(QuicBuffer.Stream, QuicBuffer.BufferLength)
670 Возвращает true
```

<a id="sym-317890"></a>

## FQuicClient::ReachedEndOfStream

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.cpp, строка 674 · function

```
void FQuicClient::ReachedEndOfStream(const FInboundQuicBuffer & QuicBuffer)
```

AST · строки 674–709

```
676 Объявляет — FInboundBuffer InboundBuffer;
679 Объявляет — const FAddrStream AddressStreamKey(QuicBuffer.PeerAddress, QuicBuffer.StreamId);
681 Объявляет — FScopeLock InboundLock(&InboundBuffersCS);
683 Если (!InboundBuffers.RemoveAndCopyValue(AddressStreamKey, InboundBuffer))
685   Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[QuicClient] Invalid inbound buffer in ReachedEndOfStream.")
688   Завершает вызов без значения
692 Объявляет — const FQuicPayloadPtr& InboundData = InboundBuffer.InboundData;
693 Объявляет — const FMessageHeader& MessageHeader = InboundBuffer.MessageHeader;
696 Если (InboundData->Num() < static_cast<int32>(MessageHeader.SerializedMessageSize))
698   Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[QuicClient] Transmitted message size smaller than expected %lld / %d / %d.", QuicBuffer.StreamId, InboundData->Num(), MessageHeader.SerializedMessageSize)
702   Завершает вызов без значения
705 Объявляет — FInboundMessage InboundMessage(InboundData, MessageHeader, Endpoint, Endpoint);
708 Вызывает InboundMessages.Enqueue(InboundMessage)
```

<a id="sym-317891"></a>

## FQuicClient::FQuicClient

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.h, строка 22 · prototype

```
FQuicClient::FQuicClient()
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-317892"></a>

## FQuicClient::FQuicClient

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.h, строка 27 · function

```
FQuicClient::FQuicClient(TSharedRef<FQuicClientConfig> InClientConfig,HQUIC InQuicConfig,const QUIC_API_TABLE * InMsQuic,HQUIC InRegistration,const TCHAR * InThreadName)
```

AST · строки 27–34

```
30 Инициализирует — : FQuicEndpoint(InClientConfig, InQuicConfig, InMsQuic, InRegistration, InThreadName) , ClientConnection(nullptr) , ClientConfig(InClientConfig)
34 Пустое тело функции.
```

<a id="sym-317893"></a>

## FQuicClient::StartEndpoint

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.h, строка 41 · prototype

```
void FQuicClient::StartEndpoint()
```

[Разбор связанной реализации](symbols-0318.md#sym-317868)

Комментарий исходника

```
Starts the configured QUIC client.
```

<a id="sym-317894"></a>

## FQuicClient::StopEndpoint

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.h, строка 48 · prototype

```
void FQuicClient::StopEndpoint()
```

[Разбор связанной реализации](symbols-0318.md#sym-317869)

Комментарий исходника

```
Stops the QUIC client.
```

<a id="sym-317895"></a>

## FQuicClient::IsEndpointReady

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.h, строка 53 · prototype

```
bool FQuicClient::IsEndpointReady()
```

[Разбор связанной реализации](symbols-0318.md#sym-317870)

Комментарий исходника

```
Indicates if the client is connected and ready to send/receive messages.
```

<a id="sym-317896"></a>

## FQuicClient::UpdateEndpoint

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.h, строка 60 · prototype

```
void FQuicClient::UpdateEndpoint()
```

[Разбор связанной реализации](symbols-0318.md#sym-317871)

Комментарий исходника

```
Periodically called to update the endpoint (consume messages).
```

<a id="sym-317897"></a>

## FQuicClient::ConsumeInboundMessages

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.h, строка 68 · prototype

```
void FQuicClient::ConsumeInboundMessages()
```

[Разбор связанной реализации](symbols-0318.md#sym-317872)

Комментарий исходника

```
Dequeue inbound messages until MaxConsumeTime is reached.
Inbound messages are passed to QuicEndpointManager for validation.
```

<a id="sym-317898"></a>

## FQuicClient::ProcessInboundBuffers

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.h, строка 74 · prototype

```
void FQuicClient::ProcessInboundBuffers()
```

[Разбор связанной реализации](symbols-0318.md#sym-317873)

Комментарий исходника

```
Dequeue inbound buffers until MaxConsumeTime is reached.
Inbound buffers via QUIC are copied into our buffers until the stream end is indicated.
```

<a id="sym-317899"></a>

## FQuicClient::ConsumeOutboundMessages

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.h, строка 80 · prototype

```
void FQuicClient::ConsumeOutboundMessages()
```

[Разбор связанной реализации](symbols-0318.md#sym-317874)

Комментарий исходника

```
Dequeue outbound messages until MaxConsumeTime is reached.
Outbound messages will then be sent via QUIC.
```

<a id="sym-317900"></a>

## FQuicClient::CollectStatistics

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.h, строка 87 · prototype

```
void FQuicClient::CollectStatistics()
```

[Разбор связанной реализации](symbols-0318.md#sym-317875)

Комментарий исходника

```
Collects, converts and passes QUIC connection stats to the EndpointManager.
```

<a id="sym-317901"></a>

## FQuicClient::EnqueueOutboundMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.h, строка 96 · prototype

```
void FQuicClient::EnqueueOutboundMessage(const FOutboundMessage & OutboundMessage)
```

[Разбор связанной реализации](symbols-0318.md#sym-317876)

Комментарий исходника

```
Enqueues an outbound message on the client.

@param OutboundMessage The outbound message
```

<a id="sym-317902"></a>

## FQuicClient::SendHello

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.h, строка 103 · prototype

```
void FQuicClient::SendHello(FIPv4Endpoint RemoteEndpoint)
```

[Разбор связанной реализации](symbols-0318.md#sym-317877)

Комментарий исходника

```
Sends a hello message to the remote endpoint.

@param RemoteEndpoint The remote endpoint
```

<a id="sym-317903"></a>

## FQuicClient::SendBye

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.h, строка 108 · prototype

```
void FQuicClient::SendBye()
```

[Разбор связанной реализации](symbols-0318.md#sym-317878)

Комментарий исходника

```
Sends a bye message to the remote endpoint.
```

<a id="sym-317904"></a>

## FQuicClient::_Function_class_

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.h, строка 119 · prototype

```
FQuicClient::_Function_class_(QUIC_CONNECTION_CALLBACK)
```

Комментарий исходника

```
Callback for client connections.

@param Connection The QUIC connection handle
@param Context The app context (FQuicServer)
@param Event The connection event
```

<a id="sym-317905"></a>

## FQuicClient::_Function_class_

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.h, строка 130 · prototype

```
FQuicClient::_Function_class_(QUIC_STREAM_CALLBACK)
```

Комментарий исходника

```
Callback for client streams.

@param Stream The QUIC stream handle
@param Context The app context (FQuicServer)
@param Event The stream event
```

<a id="sym-317906"></a>

## FQuicClient::OnConnectionConnected

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.h, строка 139 · prototype

```
void FQuicClient::OnConnectionConnected()
```

[Разбор связанной реализации](symbols-0318.md#sym-317881)

Комментарий исходника

```
Handles a connection after the handshake was completed.
```

<a id="sym-317907"></a>

## FQuicClient::OnConnectionShutdownByTransport

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.h, строка 146 · prototype

```
void FQuicClient::OnConnectionShutdownByTransport(QuicUtils::HRESULT Status)
```

[Разбор связанной реализации](symbols-0318.md#sym-317882)

Комментарий исходника

```
Handles a connection after it was killed due to idle timeout.

@param Status The shutdown event status
```

<a id="sym-317908"></a>

## FQuicClient::OnConnectionShutdownByPeer

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.h, строка 153 · prototype

```
void FQuicClient::OnConnectionShutdownByPeer(QUIC_UINT62 ErrorCode)
```

[Разбор связанной реализации](symbols-0318.md#sym-317883)

Комментарий исходника

```
Handles a connection after it was killed by the peer.

@param ErrorCode The QUIC error code
```

<a id="sym-317909"></a>

## FQuicClient::OnConnectionShutdownComplete

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.h, строка 161 · prototype

```
void FQuicClient::OnConnectionShutdownComplete(HQUIC Connection,BOOLEAN AppCloseInProgress)
```

[Разбор связанной реализации](symbols-0318.md#sym-317884)

Комментарий исходника

```
Handles a connection after its shutdown was completed, ready for cleanup.

@param Connection The connection handle
@param AppCloseInProgress Boolean indicating whether app close is already in progress
```

<a id="sym-317910"></a>

## FQuicClient::OnConnectionResumptionTicketReceived

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.h, строка 168 · prototype

```
void FQuicClient::OnConnectionResumptionTicketReceived()
```

[Разбор связанной реализации](symbols-0318.md#sym-317885)

Комментарий исходника

```
Handles a received connection resumption ticket.

@note Does not do anything at this time
```

<a id="sym-317911"></a>

## FQuicClient::OnConnectionPeerStreamStarted

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.h, строка 175 · prototype

```
void FQuicClient::OnConnectionPeerStreamStarted(HQUIC Stream)
```

[Разбор связанной реализации](symbols-0318.md#sym-317886)

Комментарий исходника

```
Handles when a peer started a stream.

@param Stream The stream handle
```

<a id="sym-317912"></a>

## FQuicClient::OnStreamShutdownComplete

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.h, строка 182 · prototype

```
void FQuicClient::OnStreamShutdownComplete(HQUIC Stream) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317887)

Комментарий исходника

```
Handles a stream when both directions have been shut down, safe for cleanup.

@param Stream The stream handle
```

<a id="sym-317913"></a>

## FQuicClient::SendToStream

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.h, строка 191 · prototype

```
void FQuicClient::SendToStream(const FOutboundMessage & OutboundMessage)
```

[Разбор связанной реализации](symbols-0318.md#sym-317888)

Комментарий исходника

```
Sends the outbound buffers to the remote endpoint.

@param OutboundMessage The outbound message
```

<a id="sym-317914"></a>

## FQuicClient::ReceiveFromStream

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.h, строка 202 · prototype

```
bool FQuicClient::ReceiveFromStream(const FInboundQuicBuffer & QuicBuffer)
```

[Разбор связанной реализации](symbols-0318.md#sym-317889)

Комментарий исходника

```
Copy data from a stream buffer.

@param QuicBuffer The inbound QUIC buffer

@return Whether the operation succeeded
```

<a id="sym-317915"></a>

## FQuicClient::ReachedEndOfStream

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicClient.h, строка 209 · prototype

```
void FQuicClient::ReachedEndOfStream(const FInboundQuicBuffer & QuicBuffer)
```

[Разбор связанной реализации](symbols-0318.md#sym-317890)

Комментарий исходника

```
Prepares inbound data for processing.

@param QuicBuffer The inbound QUIC buffer
```

<a id="sym-317916"></a>

## FQuicEndpoint::Start

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.cpp, строка 6 · function

```
void FQuicEndpoint::Start()
```

AST · строки 6–11

```
8 Записывает в Thread значение FRunnableThread::Create(this, *ThreadName, 128 * 4096, TPri_AboveNormal, FPlatformAffinity::GetPoolThreadMask())
10 Вызывает StartEndpoint()
```

<a id="sym-317917"></a>

## FQuicEndpoint::Run

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.cpp, строка 14 · function

```
uint32 FQuicEndpoint::Run()
```

AST · строки 14–22

```
16 Цикл с условием — while (!bStopping)
18   Вызывает UpdateEndpoint()
21 Возвращает 0
```

<a id="sym-317918"></a>

## FQuicEndpoint::Stop

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.cpp, строка 25 · function

```
void FQuicEndpoint::Stop()
```

Выполняет присваивание bStopping из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–28

```
27 Записывает в bStopping значение true
```

<a id="sym-317919"></a>

## FQuicEndpoint::UpdateStatistics

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.cpp, строка 31 · function

```
void FQuicEndpoint::UpdateStatistics()
```

AST · строки 31–50

```
33 Если (!bUpdatingStatistics)
35   Записывает в bUpdatingStatistics значение true
37   Объявляет — const double CurrentTime = FPlatformTime::Seconds();
39   Если (CurrentTime < (LastStatsPoll + StatsPollInterval.GetTotalSeconds()))
41     Записывает в bUpdatingStatistics значение false
42     Завершает вызов без значения
45   Вызывает CollectStatistics()
47   Записывает в LastStatsPoll значение FPlatformTime::Seconds()
48   Записывает в bUpdatingStatistics значение false
```

<a id="sym-317920"></a>

## FQuicEndpoint::GetStreamId

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.cpp, строка 53 · function

```
uint64 FQuicEndpoint::GetStreamId(HQUIC Stream) const
```

AST · строки 53–72

```
55 Если (MsQuic == nullptr)
57   Возвращает 0
60 Объявляет — uint64_t StreamId;
61 Объявляет — uint32_t StreamIdSize = sizeof(StreamId);
63 Объявляет — QUIC_STATUS Status;
65 Если (QUIC_FAILED(Status = MsQuic->GetParam(Stream, QUIC_PARAM_STREAM_ID, &StreamIdSize, &StreamId)))
68   Возвращает 0
71 Возвращает StreamId
```

<a id="sym-317921"></a>

## FQuicEndpoint::GetConnectionStats

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.cpp, строка 79 · function

```
QUIC_STATUS FQuicEndpoint::GetConnectionStats(HQUIC Connection,QUIC_STATISTICS & ConnectionStats)
```

AST · строки 79–90

```
82 Объявляет — uint32_t StatsSize = sizeof(ConnectionStats);
84 Объявляет — QUIC_STATUS Status = QUIC_STATUS_SUCCESS;
89 Возвращает Status
```

<a id="sym-317922"></a>

## FQuicEndpoint::ConvertStatistics

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.cpp, строка 97 · function

```
FMessageTransportStatistics FQuicEndpoint::ConvertStatistics(FIPv4Endpoint StatsEndpoint,QUIC_STATISTICS & QuicStats)
```

AST · строки 97–113

```
100 Объявляет — FMessageTransportStatistics TransportStats;
102 Записывает в TransportStats.TotalBytesSent значение QuicStats.Send.TotalBytes
103 Записывает в TransportStats.PacketsSent значение QuicStats.Send.TotalPackets
104 Записывает в TransportStats.PacketsLost значение QuicStats.Send.SuspectedLostPackets - QuicStats.Send.SpuriousLostPackets
105 Записывает в TransportStats.PacketsAcked значение QuicStats.Send.TotalPackets
106 Записывает в TransportStats.PacketsReceived значение QuicStats.Recv.TotalPackets
107 Записывает в TransportStats.PacketsInFlight значение 0
108 Записывает в TransportStats.WindowSize значение 0
109 Записывает в TransportStats.AverageRTT значение { 0 }
110 Записывает в TransportStats.IPv4AsString значение StatsEndpoint.ToString()
112 Возвращает TransportStats
```

<a id="sym-317923"></a>

## FQuicEndpoint::OnStreamSendComplete

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.cpp, строка 116 · function

```
void FQuicEndpoint::OnStreamSendComplete(const HQUIC Stream,void * Context)
```

AST · строки 116–138

```
118 Объявляет — const uint64 StreamId = GetStreamId(Stream);
119 Объявляет — const FIPv4Endpoint* PeerAddress = static_cast<FIPv4Endpoint*>(Context);
120 Объявляет — const FAddrStream AddressStreamKey(*PeerAddress, StreamId);
122 Объявляет — FScopeLock StreamMessagesLock(&StreamMessagesCS);
124 Объявляет — FMessageMeta* MessageMeta = StreamMessages.Find(AddressStreamKey);
126 Если (!MessageMeta)
128   Завершает вызов без значения
131 Если (!MessageMeta->bIsMetaOnly && !MessageMeta->bMetaSent)
133   Записывает в MessageMeta->bMetaSent значение true
134   Завершает вызов без значения
137 Вызывает StreamMessages.Remove(AddressStreamKey)
```

<a id="sym-317924"></a>

## FQuicEndpoint::OnStreamReceive

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.cpp, строка 141 · function

```
void FQuicEndpoint::OnStreamReceive(const HQUIC Stream,const FIPv4Endpoint PeerAddress,const QUIC_STREAM_EVENT * Event)
```

AST · строки 141–167

```
144 Объявляет — const bool bEndOfStream = (Event->RECEIVE.Flags & QUIC_RECEIVE_FLAG_FIN) != 0;
146 Объявляет — const uint64 StreamId = GetStreamId(Stream);
148 Объявляет — FInboundQuicBuffer InboundBuffer( StreamId, Stream, bEndOfStream, PeerAddress, Event->RECEIVE.TotalBufferLength);
151 Цикл — for (uint32 i = 0; i < Event->RECEIVE.BufferCount; ++i)
153   Объявляет — const uint32 BufferLength = Event->RECEIVE.Buffers[i].Length;
155   Если (BufferLength < 1)
157     Вызывает UE_LOGF(LogTemp, Warning, "[QuicEndpoint] BufferLength less than 1 on streamId %lld.", StreamId)
160     Переходит к следующей итерации — continue;
163   Вызывает InboundBuffer.Data.Add(Event->RECEIVE.Buffers[i].Buffer, BufferLength)
166 Вызывает InboundQuicBuffers.Enqueue(InboundBuffer)
```

<a id="sym-317925"></a>

## FQuicEndpoint::OnStreamPeerSendAborted

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.cpp, строка 170 · function

```
void FQuicEndpoint::OnStreamPeerSendAborted(const HQUIC Stream) const
```

AST · строки 170–176

```
172 Если (MsQuic)
174   Вызывает MsQuic->StreamShutdown(Stream, QUIC_STREAM_SHUTDOWN_FLAG_ABORT, 0)
```

<a id="sym-317926"></a>

## FQuicEndpoint::RegisterStreamMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.cpp, строка 179 · function

```
void FQuicEndpoint::RegisterStreamMessage(const uint64 StreamId,const FIPv4Endpoint PeerAddress,const bool bIsMetaOnly,const FOutboundMessage & OutboundMessage,const FQuicBufferRef & MetaBuffer,const FQuicBufferRef & MessageBuffer)
```

AST · строки 179–192

```
184 Объявляет — const FMessageMeta MessageMeta( bIsMetaOnly, OutboundMessage, MetaBuffer, MessageBuffer);
187 Объявляет — const FAddrStream AddressStreamKey(PeerAddress, StreamId);
189 Объявляет — FScopeLock StreamMessagesLock(&StreamMessagesCS);
191 Вызывает StreamMessages.Add(AddressStreamKey, MessageMeta)
```

<a id="sym-317927"></a>

## FQuicEndpoint::GetAddressFromEndpoint

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.cpp, строка 195 · function

```
QUIC_ADDR FQuicEndpoint::GetAddressFromEndpoint(FIPv4Endpoint RemoteEndpoint) const
```

AST · строки 195–215

```
197 Объявляет — QUIC_ADDR RemoteAddress = {{0}};
199 Ветка препроцессора — #ifdef _WIN32
201   Вызывает inet_pton(AF_INET, TCHAR_TO_ANSI(*RemoteEndpoint.Address.ToString()), &RemoteAddress.Ipv4.sin_addr.S_un.S_addr)
204   Ветка препроцессора — #elif defined(__linux__) || defined(__APPLE__)
206     Вызывает inet_pton(AF_INET, TCHAR_TO_ANSI(*RemoteEndpoint.Address.ToString()), &RemoteAddress.Ipv4.sin_addr.s_addr)
211 Вызывает QuicAddrSetFamily(&RemoteAddress, QUIC_ADDRESS_FAMILY_INET)
212 Вызывает QuicAddrSetPort(&RemoteAddress, RemoteEndpoint.Port)
214 Возвращает RemoteAddress
```

<a id="sym-317928"></a>

## FQuicEndpoint::GetEndpointFromAddress

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.cpp, строка 218 · function

```
FIPv4Endpoint FQuicEndpoint::GetEndpointFromAddress(QUIC_ADDR RemoteAddress) const
```

AST · строки 218–243

```
220 Объявляет — FIPv4Endpoint RemoteEndpoint;
222 Ветка препроцессора — #ifdef _WIN32
224   Объявляет — char Ipv4Buf[INET_ADDRSTRLEN];
226   Вызывает inet_ntop(AF_INET, &RemoteAddress.Ipv4.sin_addr.S_un.S_addr, Ipv4Buf, sizeof(Ipv4Buf))
228   Вызывает RemoteEndpoint.Address.Parse(ANSI_TO_TCHAR(Ipv4Buf), RemoteEndpoint.Address)
230   Ветка препроцессора — #elif defined(__linux__) || defined(__APPLE__)
232     Объявляет — char Ipv4Buf[INET_ADDRSTRLEN];
234     Вызывает inet_ntop(AF_INET, &RemoteAddress.Ipv4.sin_addr.s_addr, Ipv4Buf, sizeof(Ipv4Buf))
236     Вызывает RemoteEndpoint.Address.Parse(ANSI_TO_TCHAR(Ipv4Buf), RemoteEndpoint.Address)
240 Записывает в RemoteEndpoint.Port значение QuicAddrGetPort(&RemoteAddress)
242 Возвращает RemoteEndpoint
```

<a id="sym-317929"></a>

## FQuicEndpoint::FQuicEndpoint

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 52 · prototype

```
FQuicEndpoint::FQuicEndpoint()
```

Явное объявление · строки 52–52

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-317930"></a>

## FQuicEndpoint::FQuicEndpoint

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 63 · function

```
FQuicEndpoint::FQuicEndpoint(TSharedRef<FQuicEndpointConfig> InEndpointConfig,HQUIC InQuicConfig,const QUIC_API_TABLE * InMsQuic,HQUIC InRegistration,const TCHAR * InThreadName)
```

AST · строки 63–75

```
66 Инициализирует — : Endpoint(InEndpointConfig->Endpoint) , LocalNodeId(InEndpointConfig->LocalNodeId) , QuicConfig(InQuicConfig) , MsQuic(InMsQuic) , Registration(InRegistration) , bStopping(false) , Thread(nullptr) , ThreadName(InThreadName) , InboundBuffers(TMap<FAddrStream, FInboundBuffer>())
75 Пустое тело функции.
```

<a id="sym-317931"></a>

## FQuicEndpoint::~FQuicEndpoint

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 80 · function

```
FQuicEndpoint::~FQuicEndpoint()
```

AST · строки 80–87

```
82 Если (Thread != nullptr)
84   Вызывает Thread->Kill(true)
85   Операция — delete Thread
```

<a id="sym-317932"></a>

## FQuicEndpoint::Start

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 94 · prototype

```
void FQuicEndpoint::Start()
```

[Разбор связанной реализации](symbols-0318.md#sym-317916)

Комментарий исходника

```
Start the thread and QUIC endpoint.
```

<a id="sym-317933"></a>

## FQuicEndpoint::Run

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 101 · prototype

```
uint32 FQuicEndpoint::Run()
```

[Разбор связанной реализации](symbols-0318.md#sym-317917)

Комментарий исходника

```
Continuously updates the endpoint.
```

<a id="sym-317934"></a>

## FQuicEndpoint::Stop

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 103 · prototype

```
void FQuicEndpoint::Stop()
```

[Разбор связанной реализации](symbols-0318.md#sym-317918)

<a id="sym-317935"></a>

## FQuicEndpoint::StartEndpoint

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 110 · prototype

```
void FQuicEndpoint::StartEndpoint()
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317936"></a>

## FQuicEndpoint::StopEndpoint

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 117 · prototype

```
void FQuicEndpoint::StopEndpoint()
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317937"></a>

## FQuicEndpoint::IsEndpointReady

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 122 · prototype

```
bool FQuicEndpoint::IsEndpointReady()
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317938"></a>

## FQuicEndpoint::IsStopping

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 127 · function

```
bool FQuicEndpoint::IsStopping() const
```

AST · строки 127–130

```
129 Возвращает bStopping
```

<a id="sym-317939"></a>

## FQuicEndpoint::HasHandler

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 138 · function

```
bool FQuicEndpoint::HasHandler(const FIPv4Endpoint HandlerEndpoint)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 138–138

```
138 Возвращает false
```

<a id="sym-317940"></a>

## FQuicEndpoint::UpdateEndpoint

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 145 · prototype

```
void FQuicEndpoint::UpdateEndpoint()
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317941"></a>

## FQuicEndpoint::UpdateStatistics

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 152 · prototype

```
void FQuicEndpoint::UpdateStatistics()
```

[Разбор связанной реализации](symbols-0318.md#sym-317919)

Комментарий исходника

```
Periodically called within UpdateEndpoint to updated QUIC connection stats.
```

<a id="sym-317942"></a>

## FQuicEndpoint::CollectStatistics

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 157 · prototype

```
void FQuicEndpoint::CollectStatistics()
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317943"></a>

## FQuicEndpoint::SetHandlerAuthenticated

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 167 · function

```
void FQuicEndpoint::SetHandlerAuthenticated(const FIPv4Endpoint & Handler)
```

AST · строки 167–167

```
167 Пустое тело функции.
```

<a id="sym-317944"></a>

## FQuicEndpoint::DisconnectHandler

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 175 · function

```
void FQuicEndpoint::DisconnectHandler(const FIPv4Endpoint & HandlerEndpoint)
```

AST · строки 175–175

```
175 Пустое тело функции.
```

<a id="sym-317945"></a>

## FQuicEndpoint::EnqueueOutboundMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 184 · prototype

```
void FQuicEndpoint::EnqueueOutboundMessage(const FOutboundMessage & OutboundMessage)
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317946"></a>

## FQuicEndpoint::SendHello

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 191 · prototype

```
void FQuicEndpoint::SendHello(FIPv4Endpoint RemoteEndpoint)
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317947"></a>

## FQuicEndpoint::SendBye

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 196 · prototype

```
void FQuicEndpoint::SendBye()
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-317948"></a>

## FQuicEndpoint::GetStreamId

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 205 · prototype

```
uint64 FQuicEndpoint::GetStreamId(HQUIC Stream) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317920)

Комментарий исходника

```
Helper to get the streamId from a QUIC stream.

@param Stream The QUIC stream handle
```

<a id="sym-317949"></a>

## FQuicEndpoint::GetConnectionStats

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 213 · prototype

```
QUIC_STATUS FQuicEndpoint::GetConnectionStats(HQUIC Connection,QUIC_STATISTICS & ConnectionStats)
```

[Разбор связанной реализации](symbols-0318.md#sym-317921)

Комментарий исходника

```
Helper to get the connection level stats.

@param Connection The connection handle
@param ConnectionStats The QUIC statistics container
```

<a id="sym-317950"></a>

## FQuicEndpoint::ConvertStatistics

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 222 · prototype

```
FMessageTransportStatistics FQuicEndpoint::ConvertStatistics(FIPv4Endpoint StatsEndpoint,QUIC_STATISTICS & QuicStats)
```

[Разбор связанной реализации](symbols-0318.md#sym-317922)

Комментарий исходника

```
Helper to convert QUIC endpoint statistics to MessageTransportStatistics.

@param StatsEndpoint The endpoint which the statistics originate from
@param QuicStats The QUIC endpoint statistics
```

<a id="sym-317951"></a>

## FQuicEndpoint::OnStreamSendComplete

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 247 · prototype

```
void FQuicEndpoint::OnStreamSendComplete(const HQUIC Stream,void * Context)
```

[Разбор связанной реализации](symbols-0318.md#sym-317923)

Комментарий исходника

```
Handles a stream when all data has been sent and the buffers can be released.

@param Stream The stream handle
@param Context The app context (QUIC_ADDR)
```

<a id="sym-317952"></a>

## FQuicEndpoint::OnStreamReceive

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 256 · prototype

```
void FQuicEndpoint::OnStreamReceive(const HQUIC Stream,const FIPv4Endpoint PeerAddress,const QUIC_STREAM_EVENT * Event)
```

[Разбор связанной реализации](symbols-0318.md#sym-317924)

Комментарий исходника

```
Handles received data from the peer.

@param Stream The stream handle
@param PeerAddress The peer address
@param Event The stream event
```

<a id="sym-317953"></a>

## FQuicEndpoint::OnStreamPeerSendAborted

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 264 · prototype

```
void FQuicEndpoint::OnStreamPeerSendAborted(const HQUIC Stream) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317925)

Комментарий исходника

```
Handles a stream when the peer has aborted sending.

@param Stream The stream handle
```

<a id="sym-317954"></a>

## FQuicEndpoint::RegisterStreamMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 278 · prototype

```
void FQuicEndpoint::RegisterStreamMessage(const uint64 StreamId,const FIPv4Endpoint PeerAddress,const bool bIsMetaOnly,const FOutboundMessage & OutboundMessage,const FQuicBufferRef & MetaBuffer,const FQuicBufferRef & MessageBuffer)
```

[Разбор связанной реализации](symbols-0318.md#sym-317926)

Комментарий исходника

```
Register a stream with a MessageId and buffers for cleanup reference.

@param StreamId The stream ID
@param PeerAddress The peer address
@param bIsMetaOnly Flag indicating whether the message is meta-only
@param OutboundMessage The outbound message
@param MetaBuffer SharedRef to the meta buffer
@param MessageBuffer SharedRef to the message buffer
```

<a id="sym-317955"></a>

## FQuicEndpoint::GetAddressFromEndpoint

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 290 · prototype

```
QUIC_ADDR FQuicEndpoint::GetAddressFromEndpoint(FIPv4Endpoint RemoteEndpoint) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317927)

Комментарий исходника

```
Convert an endpoint to a QUIC address.

@param RemoteEndpoint The endpoint to convert
```

<a id="sym-317956"></a>

## FQuicEndpoint::GetEndpointFromAddress

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 297 · prototype

```
FIPv4Endpoint FQuicEndpoint::GetEndpointFromAddress(QUIC_ADDR RemoteAddress) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317928)

Комментарий исходника

```
Convert a QUIC address to an endpoint.

@param RemoteAddress The address to convert
```

<a id="sym-317957"></a>

## FQuicEndpoint::OnMessageInbound

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 309 · function

```
FOnMessageInbound & FQuicEndpoint::OnMessageInbound()
```

Границы Ctags · строки 309–312

```
311 Возвращает MessageInboundDelegate
```

<a id="sym-317958"></a>

## FQuicEndpoint::OnSerializeHeader

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 324 · function

```
FOnSerializeHeader & FQuicEndpoint::OnSerializeHeader()
```

Границы Ctags · строки 324–327

```
326 Возвращает SerializeHeaderDelegate
```

<a id="sym-317959"></a>

## FQuicEndpoint::OnDeserializeHeader

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 337 · function

```
FOnDeserializeHeader & FQuicEndpoint::OnDeserializeHeader()
```

Границы Ctags · строки 337–340

```
339 Возвращает DeserializeHeaderDelegate
```

<a id="sym-317960"></a>

## FQuicEndpoint::OnEndpointDisconnected

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 352 · function

```
FOnEndpointDisconnected & FQuicEndpoint::OnEndpointDisconnected()
```

Границы Ctags · строки 352–355

```
354 Возвращает EndpointDisconnectedDelegate
```

<a id="sym-317961"></a>

## FQuicEndpoint::OnEndpointConnected

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 367 · function

```
FOnEndpointConnected & FQuicEndpoint::OnEndpointConnected()
```

Границы Ctags · строки 367–370

```
369 Возвращает EndpointConnectedDelegate
```

<a id="sym-317962"></a>

## FQuicEndpoint::OnStatisticsUpdated

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 382 · function

```
FOnStatisticsUpdated & FQuicEndpoint::OnStatisticsUpdated()
```

Границы Ctags · строки 382–385

```
384 Возвращает StatisticsUpdatedDelegate
```

<a id="sym-317963"></a>

## FQuicEndpoint::Tick

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 391 · function

```
void FQuicEndpoint::Tick()
```

AST · строки 391–394

```
393 Завершает вызов без значения
```

<a id="sym-317964"></a>

## FQuicEndpoint::FMessageMeta::FMessageMeta

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpoint.h, строка 445 · function

```
FQuicEndpoint::FMessageMeta::FMessageMeta(const bool bInIsMetaOnly,const FOutboundMessage InOutboundMessage,const FQuicBufferRef InMetaBuffer,const FQuicBufferRef InMessageBuffer)
```

AST · строки 445–453

```
448 Инициализирует — : bIsMetaOnly(bInIsMetaOnly) , bMetaSent(false) , OutboundMessage(InOutboundMessage) , MetaBuffer(InMetaBuffer) , MessageBuffer(InMessageBuffer)
453 Пустое тело функции.
```

<a id="sym-317965"></a>

## FQuicEndpointManager::FQuicEndpointManager

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpointManager.cpp, строка 23 · function

```
FQuicEndpointManager::FQuicEndpointManager(TSharedRef<FQuicEndpointConfig> InEndpointConfig)
```

AST · строки 23–75

```
25 Инициализирует — : MsQuic(nullptr) , Registration(nullptr) , CurrentConfiguration(nullptr) , LocalNodeId(InEndpointConfig->LocalNodeId) , ServerEndpoint(FIPv4Endpoint::Any) , EndpointMode(EEndpointMode::Client) , EndpointConfig(InEndpointConfig) , ReconnectAttempts(TMap<FIPv4Endpoint, uint32>()) , Endpoints(TMap<FIPv4Endpoint, FQuicEndpointPtr>()) , KnownNodes(TMap<FGuid, FQuicNodeInfo>())
36 Объявляет — QUIC_STATUS Status;
37 Записывает в EndpointMode значение EEndpointMode::Client
39 Если (QUIC_FAILED(Status = MsQuicOpen2(&MsQuic)))
41   Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[EndpointManager] Could not open MsQuic: %ls.", *QuicUtils::ConvertResult(Status))
45   Завершает вызов без значения
48 Объявляет — constexpr QUIC_REGISTRATION_CONFIG RegistrationConfig = { "QuicMessaging", QUIC_EXECUTION_PROFILE_LOW_LATENCY };
51 Если (QUIC_FAILED(Status = MsQuic->RegistrationOpen(&RegistrationConfig, &Registration)))
54   Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[EndpointManager] Could not open registration: %ls.", *QuicUtils::ConvertResult(Status))
58   Завершает вызов без значения
62 Если (EndpointConfig->DiscoveryTimeoutSec > 0)
64   Записывает в DiscoveryTimeoutTickHandle значение FTSTicker::GetCoreTicker().AddTicker( TEXT("QuicDiscoveryTimeoutTick"), 1, [this](float DeltaSeconds) { CheckDiscoveryTimeout(); return true; })
73 Вызывает UE_LOGF(LogQuicMessagingTransport, Verbose, "[EndpointManager] Started endpoint manager.")
```

<a id="sym-317966"></a>

## FQuicEndpointManager::FQuicEndpointManager::__anonc39ab6670102

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpointManager.cpp, строка 65 · function

```
FQuicEndpointManager::FQuicEndpointManager::__anonc39ab6670102(float DeltaSeconds)
```

Лямбда AST · строки 65–70

```
65 Захват лямбды — [this]
67 Вызывает CheckDiscoveryTimeout()
68 Возвращает true
```

<a id="sym-317967"></a>

## FQuicEndpointManager::~FQuicEndpointManager

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpointManager.cpp, строка 78 · function

```
FQuicEndpointManager::~FQuicEndpointManager()
```

AST · строки 78–105

```
80 Вызывает Shutdown()
82 Если (DiscoveryTimeoutTickHandle.IsValid())
84   Вызывает FTSTicker::RemoveTicker(DiscoveryTimeoutTickHandle)
87 Если (MsQuic)
89   Если (CurrentConfiguration)
91     Вызывает MsQuic->ConfigurationClose(CurrentConfiguration)
94   Если (Registration)
96     Вызывает MsQuic->RegistrationShutdown(Registration, QUIC_CONNECTION_SHUTDOWN_FLAG_SILENT, 0)
97     Вызывает MsQuic->RegistrationClose(Registration)
100   Вызывает MsQuicClose(MsQuic)
103 Вызывает UE_LOGF(LogQuicMessagingTransport, Verbose, "[EndpointManager] Stopped endpoint manager.")
```

<a id="sym-317968"></a>

## FQuicEndpointManager::Shutdown

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpointManager.cpp, строка 108 · function

```
void FQuicEndpointManager::Shutdown()
```

AST · строки 108–140

```
110 Объявляет — FScopeLock EndpointsLock(&EndpointsCS);
112 Если (Endpoints.IsEmpty())
114   Завершает вызов без значения
117 Цикл — for (auto It = Endpoints.CreateIterator(); It; ++It)
119   Объявляет — const TSharedPtr<FQuicEndpoint, ESPMode::ThreadSafe>& Endpoint = It->Value;
121   Если (Endpoint.IsValid())
123     Если (!Endpoint->IsStopping())
125       Вызывает Endpoint->SendBye()
126       Вызывает Endpoint->StopEndpoint()
128       Вызывает CheckLoseNode(It->Key)
132   Если (EndpointMode != EEndpointMode::Server)
134     Вызывает It.RemoveCurrent()
138 Вызывает UE_LOGF(LogQuicMessagingTransport, Verbose, "[EndpointManager] Shutdown completed.")
```

<a id="sym-317969"></a>

## FQuicEndpointManager::LoadClientConfiguration

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpointManager.cpp, строка 143 · function

```
HQUIC FQuicEndpointManager::LoadClientConfiguration() const
```

AST · строки 143–210

```
145 Объявляет — QUIC_SETTINGS QuicSettings = { {0} };
148 Записывает в QuicSettings.IdleTimeoutMs значение 0
149 Записывает в QuicSettings.IsSet.IdleTimeoutMs значение 1
152 Записывает в QuicSettings.DisconnectTimeoutMs значение 5000
153 Записывает в QuicSettings.IsSet.DisconnectTimeoutMs значение 1
156 Записывает в QuicSettings.PeerUnidiStreamCount значение std::numeric_limits<uint16_t>::max()
157 Записывает в QuicSettings.IsSet.PeerUnidiStreamCount значение 1
160 Записывает в QuicSettings.SendBufferingEnabled значение 0
161 Записывает в QuicSettings.IsSet.SendBufferingEnabled значение 1
166 Объявляет — QUIC_CREDENTIAL_CONFIG CredConfig;
167 Вызывает FMemory::Memset(&CredConfig, 0, sizeof(CredConfig))
169 Записывает в CredConfig.Type значение QUIC_CREDENTIAL_TYPE_NONE
170 Записывает в CredConfig.Flags значение QUIC_CREDENTIAL_FLAG_CLIENT
172 Объявляет — const TSharedRef<FQuicClientConfig> ClientEndpointConfig = StaticCastSharedRef<FQuicClientConfig, FQuicEndpointConfig>(EndpointConfig);
175 Если (ClientEndpointConfig->ClientVerificationMode == EQuicClientVerificationMode::Pass)
177   Обновляет CredConfig.Flags операцией |= с QUIC_CREDENTIAL_FLAG_NO_CERTIFICATE_VALIDATION
183 Объявляет — HQUIC ClientConfiguration;
185 Объявляет — QUIC_STATUS Status = QUIC_STATUS_SUCCESS;
187 Если (QUIC_FAILED(Status = MsQuic->ConfigurationOpen(Registration, &Alpn, 1, &QuicSettings, sizeof(QuicSettings), NULL, &ClientConfiguration)))
190   Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[EndpointManager] Could not open client configuration: %ls.", *QuicUtils::ConvertResult(Status))
194   Возвращает nullptr
200 Если (QUIC_FAILED(Status = MsQuic->ConfigurationLoadCredential(ClientConfiguration, &CredConfig)))
202   Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[EndpointManager] Could not load client config credentials: %ls.", *QuicUtils::ConvertResult(Status))
206   Возвращает nullptr
209 Возвращает ClientConfiguration
```

<a id="sym-317970"></a>

## FQuicEndpointManager::LoadServerConfiguration

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpointManager.cpp, строка 213 · function

```
HQUIC FQuicEndpointManager::LoadServerConfiguration(FString CertificatePath,FString PrivateKeyPath) const
```

AST · строки 213–285

```
216 Объявляет — QUIC_SETTINGS QuicSettings = { {0} };
219 Записывает в QuicSettings.IdleTimeoutMs значение 0
220 Записывает в QuicSettings.IsSet.IdleTimeoutMs значение 1
223 Записывает в QuicSettings.DisconnectTimeoutMs значение 5000
224 Записывает в QuicSettings.IsSet.DisconnectTimeoutMs значение 1
227 Записывает в QuicSettings.ServerResumptionLevel значение QUIC_SERVER_RESUME_AND_ZERORTT
228 Записывает в QuicSettings.IsSet.ServerResumptionLevel значение 1
231 Записывает в QuicSettings.PeerUnidiStreamCount значение std::numeric_limits<uint16_t>::max()
232 Записывает в QuicSettings.IsSet.PeerUnidiStreamCount значение 1
235 Записывает в QuicSettings.KeepAliveIntervalMs значение 300
236 Записывает в QuicSettings.IsSet.KeepAliveIntervalMs значение 1
239 Записывает в QuicSettings.SendBufferingEnabled значение 0
240 Записывает в QuicSettings.IsSet.SendBufferingEnabled значение 1
245 Объявляет — QuicCertificateUtils::QUIC_CREDENTIAL_CONFIG_HELPER Config;
246 Вызывает FMemory::Memset(&Config, 0, sizeof(Config))
248 Записывает в Config.CredConfig.Flags значение QUIC_CREDENTIAL_FLAG_NONE
250 Объявляет — auto CertFile = StringCast<ANSICHAR>(*CertificatePath);
251 Объявляет — auto KeyFile = StringCast<ANSICHAR>(*PrivateKeyPath);
253 Записывает в Config.CertificateFile.CertificateFile значение CertFile.Get()
254 Записывает в Config.CertificateFile.PrivateKeyFile значение KeyFile.Get()
255 Записывает в Config.CredConfig.Type значение QUIC_CREDENTIAL_TYPE_CERTIFICATE_FILE
256 Записывает в Config.CredConfig.CertificateFile значение &Config.CertificateFile
261 Объявляет — HQUIC ServerConfiguration;
263 Объявляет — QUIC_STATUS Status = QUIC_STATUS_SUCCESS;
265 Если (QUIC_FAILED(Status = MsQuic->ConfigurationOpen(Registration, &Alpn, 1, &QuicSettings, sizeof(QuicSettings), NULL, &ServerConfiguration)))
268   Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[EndpointManager] Could not open server configuration: %ls.", *QuicUtils::ConvertResult(Status))
272   Возвращает nullptr
275 Если (QUIC_FAILED(Status = MsQuic->ConfigurationLoadCredential(ServerConfiguration, &Config.CredConfig)))
277   Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[EndpointManager] Could not load server config credentials: %ls.", *QuicUtils::ConvertResult(Status))
281   Возвращает nullptr
284 Возвращает ServerConfiguration
```

<a id="sym-317971"></a>

## FQuicEndpointManager::InitializeServer

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpointManager.cpp, строка 288 · function

```
void FQuicEndpointManager::InitializeServer()
```

AST · строки 288–394

```
290 Объявляет — const TSharedRef<FQuicServerConfig> ServerEndpointConfig = StaticCastSharedRef<FQuicServerConfig, FQuicEndpointConfig>(EndpointConfig);
293 Записывает в ServerEndpoint значение ServerEndpointConfig->Endpoint
295 Если (ServerEndpointConfig->AuthenticationMode == EAuthenticationMode::Disabled)
297   Вызывает UE_LOGF(LogQuicMessagingTransport, Warning, "[EndpointManager] Authentication disabled.")
300 Иначе
302   Вызывает UE_LOGF(LogQuicMessagingTransport, Verbose, "[EndpointManager] Authentication enabled.")
306 Если (ServerEndpointConfig->ConnCooldownMode == EConnectionCooldownMode::Enabled)
308   Вызывает UE_LOGF(LogQuicMessagingTransport, Verbose, "[EndpointManager] Connection cooldown active: " "MaxAttempts: %d, TimePeriod: %ds, Cooldown: %ds, MaxCooldown: %ds.", ServerEndpointConfig->ConnCooldownMaxAttempts, ServerEndpointConfig->ConnCooldownPeriodSec, ServerEndpointConfig->ConnCooldownSec, ServerEndpointConfig->ConnCooldownMaxSec)
318 Объявляет — FScopeLock EndpointsLock(&EndpointsCS);
320 Если (!Endpoints.IsEmpty())
322   Цикл — for (auto It = Endpoints.CreateIterator(); It; ++It)
324     Объявляет — const TSharedPtr<FQuicEndpoint, ESPMode::ThreadSafe>& Endpoint = It->Value;
326     Если (Endpoint.IsValid())
328       Если (!Endpoint->IsStopping())
330         Вызывает Endpoint->StopEndpoint()
334     Вызывает It.RemoveCurrent()
339 Записывает в EndpointMode значение EEndpointMode::Server
341 Объявляет — FString PrivateKey = ServerEndpointConfig->PrivateKey;
342 Объявляет — FString Certificate = ServerEndpointConfig->Certificate;
345 Если (PrivateKey == "" || Certificate == "")
347   Если (!QuicCertificateUtils::CreateSelfSigned())
349     Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[EndpointManager] Could not generate self-signed certificate.")
352     Завершает вызов без значения
355   Объявляет — TTuple<FString, FString> SelfSigned = QuicCertificateUtils::GetSelfSignedPaths();
356   Записывает в Certificate значение SelfSigned.Key
357   Записывает в PrivateKey значение SelfSigned.Value
359   Вызывает UE_LOGF(LogQuicMessagingTransport, Verbose, "[EndpointManager] Generated self-signed certificate.")
363 Записывает в CurrentConfiguration значение LoadServerConfiguration(Certificate, PrivateKey)
365 Если (!CurrentConfiguration)
367   Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[EndpointManager] Server could not be started.")
370   Завершает вызов без значения
373 Объявляет — const TSharedPtr<FQuicEndpoint, ESPMode::ThreadSafe> LocalEndpoint = MakeShared<FQuicServer, ESPMode::ThreadSafe>( ServerEndpointConfig, CurrentConfiguration, MsQuic, Registration, TEXT("QuicServerEndpoint"),Alpn);
378 Вызывает LocalEndpoint->OnMessageInbound().BindRaw(this, &FQuicEndpointManager::ValidateInboundMessage)
379 Вызывает LocalEndpoint->OnSerializeHeader().BindRaw(this, &FQuicEndpointManager::SerializeHeader)
380 Вызывает LocalEndpoint->OnDeserializeHeader().BindRaw(this, &FQuicEndpointManager::DeserializeHeader)
381 Вызывает LocalEndpoint->OnEndpointDisconnected().BindRaw(this, &FQuicEndpointManager::EndpointDisconnected)
382 Вызывает LocalEndpoint->OnEndpointConnected().BindRaw(this, &FQuicEndpointManager::EndpointConnected)
383 Вызывает LocalEndpoint->OnStatisticsUpdated().BindRaw(this, &FQuicEndpointManager::EndpointStatisticsUpdated)
385 Вызывает LocalEndpoint->Start()
388 Объявляет — FScopeLock EndpointsLock(&EndpointsCS);
389 Вызывает Endpoints.Add(ServerEndpointConfig->Endpoint, LocalEndpoint)
392 Вызывает UE_LOGF(LogQuicMessagingTransport, Verbose, "[EndpointManager] Configured endpoint manager to run in server mode.")
```

<a id="sym-317972"></a>

## FQuicEndpointManager::AddClient

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpointManager.cpp, строка 397 · function

```
void FQuicEndpointManager::AddClient(const FIPv4Endpoint & ClientEndpoint)
```

AST · строки 397–461

```
399 Если (EndpointMode == EEndpointMode::Server)
401   Завершает вызов без значения
405 Объявляет — FScopeLock EndpointsLock(&EndpointsCS);
407 Если (const FQuicEndpointPtr* Endpoint = Endpoints.Find(ClientEndpoint))
409   Вызывает UE_LOGF(LogQuicMessagingTransport, Verbose, "[EndpointManager] AddClient: endpoint %ls still connected, removing it.", *ClientEndpoint.ToString())
413   Если (!(*Endpoint)->IsStopping())
415     Вызывает (*Endpoint)->StopEndpoint()
418   Вызывает Endpoints.Remove(ClientEndpoint)
422 Объявляет — const TSharedRef<FQuicClientConfig> ClientEndpointConfig = StaticCastSharedRef<FQuicClientConfig, FQuicEndpointConfig>(EndpointConfig);
425 Записывает в ClientEndpointConfig->Endpoint значение ClientEndpoint
427 Если (!CurrentConfiguration)
429   Записывает в CurrentConfiguration значение LoadClientConfiguration()
431   Если (!CurrentConfiguration)
433     Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[EndpointManager] Client could not be started.")
436     Завершает вызов без значения
440 Объявляет — const TSharedPtr<FQuicEndpoint, ESPMode::ThreadSafe> RemoteEndpoint = MakeShared<FQuicClient, ESPMode::ThreadSafe>( ClientEndpointConfig, CurrentConfiguration, MsQuic, Registration, TEXT("QuicClientEndpoint"));
445 Вызывает RemoteEndpoint->OnMessageInbound().BindRaw(this, &FQuicEndpointManager::ValidateInboundMessage)
446 Вызывает RemoteEndpoint->OnSerializeHeader().BindRaw(this, &FQuicEndpointManager::SerializeHeader)
447 Вызывает RemoteEndpoint->OnDeserializeHeader().BindRaw(this, &FQuicEndpointManager::DeserializeHeader)
448 Вызывает RemoteEndpoint->OnEndpointDisconnected().BindRaw(this, &FQuicEndpointManager::EndpointDisconnected)
449 Вызывает RemoteEndpoint->OnStatisticsUpdated().BindRaw(this, &FQuicEndpointManager::EndpointStatisticsUpdated)
451 Вызывает RemoteEndpoint->Start()
454 Объявляет — FScopeLock EndpointsLock(&EndpointsCS);
455 Вызывает Endpoints.Add(ClientEndpoint, RemoteEndpoint)
458 Вызывает UE_LOGF(LogQuicMessagingTransport, Verbose, "[EndpointManager] Added client endpoint %ls.", *ClientEndpoint.ToString())
```

<a id="sym-317973"></a>

## FQuicEndpointManager::RemoveClient

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpointManager.cpp, строка 464 · function

```
void FQuicEndpointManager::RemoveClient(const FIPv4Endpoint & ClientEndpoint)
```

AST · строки 464–485

```
467 Объявляет — FScopeLock EndpointsLock(&EndpointsCS);
469 Если (const FQuicEndpointPtr* Endpoint = Endpoints.Find(ClientEndpoint))
471   Если (!(*Endpoint)->IsStopping())
473     Вызывает (*Endpoint)->StopEndpoint()
476   Вызывает Endpoints.Remove(ClientEndpoint)
478   Вызывает UE_LOGF(LogQuicMessagingTransport, Verbose, "[EndpointManager] Removed client endpoint %ls.", *ClientEndpoint.ToString())
484 Вызывает CheckLoseNode(ClientEndpoint)
```

<a id="sym-317974"></a>

## FQuicEndpointManager::ReconnectClient

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpointManager.cpp, строка 492 · function

```
void FQuicEndpointManager::ReconnectClient(const FIPv4Endpoint ClientEndpoint)
```

AST · строки 492–511

```
494 Вызывает UE_LOGF(LogQuicMessagingTransport, Verbose, "[EndpointManager] Reconnecting client %ls.", *ClientEndpoint.ToString())
498 Если (!ReconnectAttempts.Contains(ClientEndpoint))
500   Вызывает ReconnectAttempts.Add(ClientEndpoint, 0)
503 Если (ReconnectAttempts[ClientEndpoint] == 3)
505   Завершает вызов без значения
508 Операция — ReconnectAttempts[ClientEndpoint]++
510 Вызывает AddClient(ClientEndpoint)
```

<a id="sym-317975"></a>

## FQuicEndpointManager::IsEndpointAuthenticated

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpointManager.cpp, строка 514 · function

```
bool FQuicEndpointManager::IsEndpointAuthenticated(const FGuid & NodeId) const
```

AST · строки 514–526

```
516 Объявляет — FScopeLock NodesLock(&NodesCS);
518 Объявляет — const FQuicNodeInfo* SearchNode = KnownNodes.Find(NodeId);
520 Если (!SearchNode)
522   Возвращает false
525 Возвращает SearchNode->bIsAuthenticated
```

<a id="sym-317976"></a>

## FQuicEndpointManager::SetEndpointAuthenticated

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpointManager.cpp, строка 529 · function

```
void FQuicEndpointManager::SetEndpointAuthenticated(const FGuid & NodeId)
```

AST · строки 529–563

```
531 Объявляет — FScopeLock NodesLock(&NodesCS);
533 Объявляет — FQuicNodeInfo* SearchNode = KnownNodes.Find(NodeId);
535 Если (!SearchNode)
537   Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[EndpointManager] Could not find node to set as authenticated: %ls", *NodeId.ToString())
541   Завершает вызов без значения
544 Записывает в SearchNode->bIsAuthenticated значение true
547 Если (EndpointMode == EEndpointMode::Server)
549   Объявляет — FScopeLock EndpointsLock(&EndpointsCS);
551   Объявляет — const FQuicEndpointPtr* LocalEndpoint = Endpoints.Find(SearchNode->LocalEndpoint);
553   Если (!LocalEndpoint)
555     Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[EndpointManager] Could not find server endpoint to set handler as authenticated.")
558     Завершает вызов без значения
561   Вызывает (*LocalEndpoint)->SetHandlerAuthenticated(SearchNode->Endpoint)
```

<a id="sym-317977"></a>

## FQuicEndpointManager::DisconnectNode

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpointManager.cpp, строка 566 · function

```
void FQuicEndpointManager::DisconnectNode(const FGuid & NodeId)
```

AST · строки 566–582

```
568 Объявляет — FScopeLock NodesLock(&NodesCS);
570 Объявляет — const FQuicNodeInfo* SearchNode = KnownNodes.Find(NodeId);
572 Если (!SearchNode)
574   Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[EndpointManager] Could not find node to disconnect: %ls", *NodeId.ToString())
578   Завершает вызов без значения
581 Вызывает DisconnectEndpoint(SearchNode->LocalEndpoint)
```

<a id="sym-317978"></a>

## FQuicEndpointManager::DisconnectEndpoint

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpointManager.cpp, строка 585 · function

```
void FQuicEndpointManager::DisconnectEndpoint(const FIPv4Endpoint & Endpoint)
```

AST · строки 585–607

```
588 Если (EndpointMode == EEndpointMode::Client)
590   Вызывает RemoveClient(Endpoint)
591   Завершает вызов без значения
594 Объявляет — FScopeLock EndpointsLock(&EndpointsCS);
596 Объявляет — const FQuicEndpointPtr* LocalEndpoint = Endpoints.Find(Endpoint);
598 Если (!LocalEndpoint)
600   Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[EndpointManager] Could not find server endpoint to disconnect handler.")
603   Завершает вызов без значения
606 Вызывает (*LocalEndpoint)->DisconnectHandler(Endpoint)
```

<a id="sym-317979"></a>

## FQuicEndpointManager::EnqueueOutboundMessages

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpointManager.cpp, строка 610 · function

```
void FQuicEndpointManager::EnqueueOutboundMessages(FQuicPayloadPtr Data,const TArray<TTuple<FGuid,uint32>> & MessageMetas,const EQuicMessageType MessageType)
```

AST · строки 610–672

```
613 Если (!Data.IsValid())
615   Завершает вызов без значения
618 Если (Data->IsEmpty())
620   Завершает вызов без значения
623 Перебор — for (const TTuple<FGuid, uint32>& MessageMeta : MessageMetas)
625   Объявляет — const FGuid& Recipient = MessageMeta.Key;
627   Объявляет — FIPv4Endpoint LocalAddress;
628   Объявляет — FIPv4Endpoint RecipientAddress;
631   Объявляет — FScopeLock NodesLock(&NodesCS);
633   Объявляет — const FQuicNodeInfo* RecipientNode = KnownNodes.Find(Recipient);
635   Если (!RecipientNode)
637     Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[EndpointManager] Could not find message recipient node %ls", *Recipient.ToString())
641     Переходит к следующей итерации — continue;
644   Записывает в LocalAddress значение RecipientNode->LocalEndpoint
645   Записывает в RecipientAddress значение RecipientNode->Endpoint
648   Объявляет — FMessageHeader MessageHeader(MessageType, Recipient, LocalNodeId, Data->Num());
649   Объявляет — const FQuicPayloadPtr MetaBuffer = SerializeHeaderDelegate.Execute(MessageHeader);
651   Объявляет — const FOutboundMessage OutboundMessage( RecipientAddress, Data, MetaBuffer);
654   Объявляет — const FIPv4Endpoint& SendingEndpointAddress = (EndpointMode == EEndpointMode::Client) ? RecipientAddress : LocalAddress;
657   Объявляет — FScopeLock EndpointsLock(&EndpointsCS);
659   Объявляет — const FQuicEndpointPtr* SendingEndpoint = Endpoints.Find(SendingEndpointAddress);
661   Если (!SendingEndpoint)
663     Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[EndpointManager] Could not find sending endpoint to enqueue message on: %ls", *SendingEndpointAddress.ToString())
667     Переходит к следующей итерации — continue;
670   Вызывает (*SendingEndpoint)->EnqueueOutboundMessage(OutboundMessage)
```

<a id="sym-317980"></a>

## FQuicEndpointManager::ValidateInboundMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpointManager.cpp, строка 675 · function

```
void FQuicEndpointManager::ValidateInboundMessage(const FInboundMessage InboundMessage)
```

AST · строки 675–733

```
678 Если (InboundMessage.MessageHeader.RecipientId == InboundMessage.MessageHeader.SenderId)
680   Завершает вызов без значения
684 Если (InboundMessage.MessageHeader.SenderId == FGuid())
686   Завершает вызов без значения
690 Если (EndpointMode == EEndpointMode::Server && InboundMessage.MessageHeader.MessageType == EQuicMessageType::AuthenticationResponse)
693   Завершает вызов без значения
697 Если (EndpointMode == EEndpointMode::Client && InboundMessage.MessageHeader.MessageType == EQuicMessageType::Authentication)
700   Завершает вызов без значения
704 Если (!KnownNodes.Contains(InboundMessage.MessageHeader.SenderId))
707   Если (!IsMessageValid(InboundMessage))
709     Вызывает SendEndpointHello(InboundMessage)
710     Завершает вызов без значения
713   Вызывает EndpointNodeDiscovered(InboundMessage.MessageHeader.SenderId, InboundMessage.Sender, InboundMessage.Receiver)
716   Вызывает SendEndpointHello(InboundMessage)
719 Если (InboundMessage.MessageHeader.MessageType == EQuicMessageType::Bye)
721   Вызывает EndpointNodeLost(InboundMessage.MessageHeader.SenderId, InboundMessage.Sender)
722   Вызывает EndpointDisconnected(InboundMessage.Sender, EQuicEndpointError::Normal)
726 Если (InboundMessage.MessageHeader.MessageType == EQuicMessageType::Hello || InboundMessage.MessageHeader.MessageType == EQuicMessageType::Bye)
729   Завершает вызов без значения
732 Вызывает MessageValidatedDelegate.ExecuteIfBound(InboundMessage)
```

<a id="sym-317981"></a>

## FQuicEndpointManager::SendEndpointHello

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpointManager.cpp, строка 736 · function

```
void FQuicEndpointManager::SendEndpointHello(const FInboundMessage & InboundMessage)
```

AST · строки 736–747

```
738 Объявляет — FScopeLock EndpointsLock(&EndpointsCS);
740 Если (EndpointMode == EEndpointMode::Client)
742   Если (const FQuicEndpointPtr* Client = Endpoints.Find(InboundMessage.Sender))
744     Вызывает (*Client)->SendHello(InboundMessage.Sender)
```

<a id="sym-317982"></a>

## FQuicEndpointManager::IsMessageValid

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpointManager.cpp, строка 750 · function

```
bool FQuicEndpointManager::IsMessageValid(const FInboundMessage InboundMessage)
```

AST · строки 750–759

```
752 Если (InboundMessage.MessageHeader.MessageType < EQuicMessageType::Hello || InboundMessage.MessageHeader.MessageType > EQuicMessageType::Bye)
755   Возвращает false
758 Возвращает true
```

<a id="sym-317983"></a>

## FQuicEndpointManager::SerializeHeader

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpointManager.cpp, строка 762 · function

```
FQuicPayloadPtr FQuicEndpointManager::SerializeHeader(FMessageHeader & MessageHeader) const
```

Возвращает результат SerializeHeaderDelegate.Execute с аргументами MessageHeader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 762–766

```
765 Возвращает SerializeHeaderDelegate.Execute(MessageHeader)
```

<a id="sym-317984"></a>

## FQuicEndpointManager::DeserializeHeader

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpointManager.cpp, строка 769 · function

```
FMessageHeader FQuicEndpointManager::DeserializeHeader(const FQuicPayloadPtr HeaderData) const
```

Возвращает результат DeserializeHeaderDelegate.Execute с аргументами HeaderData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 769–773

```
772 Возвращает DeserializeHeaderDelegate.Execute(HeaderData)
```

<a id="sym-317985"></a>

## FQuicEndpointManager::EndpointNodeDiscovered

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpointManager.cpp, строка 776 · function

```
void FQuicEndpointManager::EndpointNodeDiscovered(const FGuid NodeId,const FIPv4Endpoint & NodeEndpoint,const FIPv4Endpoint & LocalEndpoint)
```

AST · строки 776–807

```
780 Объявляет — FScopeLock NodesLock(&NodesCS);
782 Если (FQuicNodeInfo* ExistingNode = KnownNodes.Find(NodeId))
784   Вызывает UE_LOGF(LogQuicMessagingTransport, Display, "[EndpointManager] Discovered node already known.")
787   Если (ExistingNode->Endpoint != NodeEndpoint)
789     Записывает в ExistingNode->Endpoint значение NodeEndpoint
792   Завершает вызов без значения
795 Объявляет — const FQuicNodeInfo NodeInfo(NodeEndpoint, NodeId, LocalEndpoint);
797 Вызывает KnownNodes.Add(NodeId, NodeInfo)
800 Вызывает EndpointNodeDiscoveredDelegate.ExecuteIfBound(NodeId)
802 Если (EndpointMode == EEndpointMode::Client)
804   Вызывает ClientConnectionChangedDelegate.ExecuteIfBound( NodeId, NodeEndpoint, EQuicClientConnectionChange::Connected)
```

<a id="sym-317986"></a>

## FQuicEndpointManager::EndpointNodeLost

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpointManager.cpp, строка 810 · function

```
void FQuicEndpointManager::EndpointNodeLost(const FGuid NodeId,const FIPv4Endpoint LostEndpoint)
```

AST · строки 810–840

```
813 Объявляет — FScopeLock NodesLock(&NodesCS);
815 Объявляет — const FQuicNodeInfo* ExistingNode = KnownNodes.Find(NodeId);
817 Если (!ExistingNode)
819   Вызывает UE_LOGF(LogQuicMessagingTransport, Warning, "[EndpointManager] Node to forget not found.")
822   Завершает вызов без значения
825 Если (ExistingNode->Endpoint != LostEndpoint)
827   Завершает вызов без значения
830 Вызывает KnownNodes.Remove(NodeId)
833 Вызывает EndpointNodeLostDelegate.ExecuteIfBound(NodeId)
835 Если (EndpointMode == EEndpointMode::Client)
837   Вызывает ClientConnectionChangedDelegate.ExecuteIfBound( NodeId, LostEndpoint, EQuicClientConnectionChange::Disconnected)
```

<a id="sym-317987"></a>

## FQuicEndpointManager::GetKnownNodeId

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpointManager.cpp, строка 843 · function

```
TOptional<FGuid> FQuicEndpointManager::GetKnownNodeId(const FIPv4Endpoint & Endpoint) const
```

AST · строки 843–856

```
845 Объявляет — FScopeLock NodesLock(&NodesCS);
847 Перебор — for (const auto& NodePair : KnownNodes)
849   Если (NodePair.Value.Endpoint == Endpoint)
851     Возвращает TOptional<FGuid>(NodePair.Key)
855 Возвращает TOptional<FGuid>()
```

<a id="sym-317988"></a>

## FQuicEndpointManager::IsEndpointKnown

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpointManager.cpp, строка 859 · function

```
bool FQuicEndpointManager::IsEndpointKnown(const FIPv4Endpoint Endpoint) const
```

AST · строки 859–875

```
861 Объявляет — FScopeLock NodesLock(&NodesCS);
863 Объявляет — bool EndpointKnown = false;
865 Перебор — for (const auto& NodePair : KnownNodes)
867   Если (NodePair.Value.Endpoint == Endpoint)
869     Записывает в EndpointKnown значение true
870     Выходит из ближайшего цикла или switch — break;
874 Возвращает EndpointKnown
```

<a id="sym-317989"></a>

## FQuicEndpointManager::GetKnownNodeIds

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpointManager.cpp, строка 878 · function

```
TArray<FGuid> FQuicEndpointManager::GetKnownNodeIds() const
```

AST · строки 878–886

```
880 Объявляет — FScopeLock NodesLock(&NodesCS);
882 Объявляет — TArray<FGuid> KnownNodeIds;
883 Вызывает KnownNodes.GetKeys(KnownNodeIds)
885 Возвращает KnownNodeIds
```

<a id="sym-317990"></a>

## FQuicEndpointManager::GetKnownEndpoints

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpointManager.cpp, строка 889 · function

```
TArray<FIPv4Endpoint> FQuicEndpointManager::GetKnownEndpoints() const
```

AST · строки 889–901

```
891 Объявляет — FScopeLock NodesLock(&NodesCS);
893 Объявляет — TArray<FIPv4Endpoint> KnownEndpoints;
895 Перебор — for (const auto& NodePair : KnownNodes)
897   Вызывает KnownEndpoints.Add(NodePair.Value.Endpoint)
900 Возвращает KnownEndpoints
```

<a id="sym-317991"></a>

## FQuicEndpointManager::GetStats

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpointManager.cpp, строка 904 · function

```
FMessageTransportStatistics FQuicEndpointManager::GetStats(FGuid NodeId) const
```

AST · строки 904–914

```
906 Объявляет — FScopeLock NodesLock(&NodesCS);
908 Если (FQuicNodeInfo const* NodeInfo = KnownNodes.Find(NodeId))
910   Возвращает NodeInfo->Statistics
913 Возвращает {}
```

<a id="sym-317992"></a>

## FQuicEndpointManager::EndpointDisconnected

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpointManager.cpp, строка 917 · function

```
void FQuicEndpointManager::EndpointDisconnected(const FIPv4Endpoint DisconnectedEndpoint,EQuicEndpointError Reason)
```

AST · строки 917–945

```
920 Вызывает UE_LOGF(LogQuicMessagingTransport, Verbose, "[EndpointManager] Endpoint disconnected: %ls / Reason: %d.", *DisconnectedEndpoint.ToString(), EnumToUnderlyingType(Reason))
925 Объявляет — FScopeLock EndpointsLock(&EndpointsCS);
928 Если (const FQuicEndpointPtr* Endpoint = Endpoints.Find(DisconnectedEndpoint))
930   Если (!(*Endpoint)->IsStopping())
932     Вызывает (*Endpoint)->StopEndpoint()
933     Вызывает Endpoints.Remove(DisconnectedEndpoint)
938 Вызывает CheckLoseNode(DisconnectedEndpoint)
941 Если (EndpointMode == EEndpointMode::Client && Reason == EQuicEndpointError::ConnectionAbort)
943   Вызывает ReconnectClient(DisconnectedEndpoint)
```

<a id="sym-317993"></a>

## FQuicEndpointManager::CheckLoseNode

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpointManager.cpp, строка 948 · function

```
void FQuicEndpointManager::CheckLoseNode(const FIPv4Endpoint LostEndpoint)
```

AST · строки 948–963

```
950 Объявляет — FScopeLock NodesLock(&NodesCS);
953 Перебор — for (const auto& NodePair : KnownNodes)
955   Если (NodePair.Value.Endpoint == LostEndpoint)
957     Вызывает NodesLock.Unlock()
959     Вызывает EndpointNodeLost(NodePair.Value.NodeId, LostEndpoint)
960     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-317994"></a>

## FQuicEndpointManager::EndpointConnected

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpointManager.cpp, строка 966 · function

```
void FQuicEndpointManager::EndpointConnected(const FIPv4Endpoint & ConnectedEndpoint)
```

AST · строки 966–981

```
968 Если (EndpointConfig->DiscoveryTimeoutSec == 0)
970   Завершает вызов без значения
973 Объявляет — FScopeLock DiscoveryTimeoutsLock(&DiscoveryTimeoutCS);
975 Объявляет — FDiscoveryTimeoutEntry TimeoutEntry;
977 Записывает в TimeoutEntry.Endpoint значение ConnectedEndpoint
978 Записывает в TimeoutEntry.Timestamp значение FPlatformTime::Seconds() + EndpointConfig->DiscoveryTimeoutSec
980 Вызывает DiscoveryTimeouts.Add(TimeoutEntry)
```

<a id="sym-317995"></a>

## FQuicEndpointManager::CheckDiscoveryTimeout

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpointManager.cpp, строка 984 · function

```
void FQuicEndpointManager::CheckDiscoveryTimeout()
```

AST · строки 984–1009

```
986 Объявляет — FScopeLock DiscoveryTimeoutsLock(&DiscoveryTimeoutCS);
988 Если (DiscoveryTimeouts.IsEmpty())
990   Завершает вызов без значения
993 Объявляет — const double Now = FPlatformTime::Seconds();
995 Цикл — for (auto Entry = DiscoveryTimeouts.CreateIterator(); Entry; ++Entry)
997   Если (Entry->Timestamp < Now)
999     Завершает вызов без значения
1002   Если (!IsEndpointKnown(Entry->Endpoint))
1004     Вызывает DisconnectEndpoint(Entry->Endpoint)
1007   Вызывает Entry.RemoveCurrent()
```

<a id="sym-317996"></a>

## FQuicEndpointManager::EndpointStatisticsUpdated

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicEndpointManager.cpp, строка 1012 · function

```
void FQuicEndpointManager::EndpointStatisticsUpdated(const FMessageTransportStatistics TransportStats)
```

AST · строки 1012–1024

```
1015 Объявляет — FScopeLock NodesLock(&NodesCS);
1017 Перебор — for (auto& NodePair : KnownNodes)
1019   Если (NodePair.Value.Endpoint.ToString() == TransportStats.IPv4AsString)
1021     Записывает в NodePair.Value.Statistics значение TransportStats
```

<a id="sym-317997"></a>

## FQuicMessagingTransportModule::FQuicMessagingTransportModule

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicMessagingTransportModule.cpp, строка 8 · prototype

```
FQuicMessagingTransportModule::FQuicMessagingTransportModule()
```

Явное объявление · строки 8–8

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-317998"></a>

## FQuicMessagingTransportModule::~FQuicMessagingTransportModule

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicMessagingTransportModule.cpp, строка 9 · function

```
FQuicMessagingTransportModule::~FQuicMessagingTransportModule()
```

AST · строки 9–9

```
9 Пустое тело функции.
```

<a id="sym-317999"></a>

## FQuicMessagingTransportModule::StartupModule

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicMessagingTransportModule.cpp, строка 11 · function

```
void FQuicMessagingTransportModule::StartupModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-318000"></a>

## FQuicMessagingTransportModule::ShutdownModule

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicMessagingTransportModule.cpp, строка 15 · function

```
void FQuicMessagingTransportModule::ShutdownModule()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

