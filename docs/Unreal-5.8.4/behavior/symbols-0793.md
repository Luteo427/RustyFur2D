# Записи 792001–793000

[По модулям](README.md) · [Предыдущий том](symbols-0792.md) · [Следующий том](symbols-0794.md)

<a id="sym-792001"></a>

## UE::FUsdPrim::HasMetadata

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 171 · function

```
bool UE::FUsdPrim::HasMetadata(const TCHAR * Key) const
```

AST · строки 171–178

```
173 Ветка препроцессора — #if USE_USD_SDK
174   Возвращает Impl->PxrUsdPrim.Get().HasMetadata(pxr::TfToken{TCHAR_TO_UTF8(Key)})
175   Ветка препроцессора — #else
176     Возвращает false
```

<a id="sym-792002"></a>

## UE::FUsdPrim::SetMetadata

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 180 · function

```
bool UE::FUsdPrim::SetMetadata(const TCHAR * Key,const UE::FVtValue & Value) const
```

AST · строки 180–187

```
182 Ветка препроцессора — #if USE_USD_SDK
183   Возвращает Impl->PxrUsdPrim.Get().SetMetadata(pxr::TfToken{TCHAR_TO_UTF8(Key)}, Value.GetUsdValue())
184   Ветка препроцессора — #else
185     Возвращает false
```

<a id="sym-792003"></a>

## UE::FUsdPrim::ClearMetadata

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 189 · function

```
bool UE::FUsdPrim::ClearMetadata(const TCHAR * Key) const
```

AST · строки 189–196

```
191 Ветка препроцессора — #if USE_USD_SDK
192   Возвращает Impl->PxrUsdPrim.Get().ClearMetadata(pxr::TfToken{TCHAR_TO_UTF8(Key)})
193   Ветка препроцессора — #else
194     Возвращает false
```

<a id="sym-792004"></a>

## UE::FUsdPrim::GetAllMetadata

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 198 · function

```
TMap<FString,UE::FVtValue> UE::FUsdPrim::GetAllMetadata() const
```

AST · строки 198–219

```
205 Объявляет — TMap<FString, UE::FVtValue> Result;
206 Ветка препроцессора — #if USE_USD_SDK
207   Объявляет — FScopedUsdAllocs Allocs;
209   Объявляет — std::map<pxr::TfToken, pxr::VtValue, pxr::TfDictionaryLessThan> UsdMetadata = Impl->PxrUsdPrim.Get().GetAllMetadata();
210   Вызывает Result.Reserve(UsdMetadata.size())
212   Объявляет — std::map<pxr::TfToken, pxr::VtValue, pxr::TfDictionaryLessThan>::iterator Iter = UsdMetadata.begin();
213   Цикл — for (; Iter != UsdMetadata.end(); ++Iter)
215     Вызывает Result.Add(UTF8_TO_TCHAR(Iter->first.GetString().c_str()), UE::FVtValue{std::move(Iter->second)})
218 Возвращает Result
```

<a id="sym-792005"></a>

## UE::FUsdPrim::GetAllAuthoredMetadata

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 221 · function

```
TMap<FString,UE::FVtValue> UE::FUsdPrim::GetAllAuthoredMetadata() const
```

AST · строки 221–237

```
223 Объявляет — TMap<FString, UE::FVtValue> Result;
224 Ветка препроцессора — #if USE_USD_SDK
225   Объявляет — FScopedUsdAllocs Allocs;
227   Объявляет — std::map<pxr::TfToken, pxr::VtValue, pxr::TfDictionaryLessThan> UsdMetadata = Impl->PxrUsdPrim.Get().GetAllAuthoredMetadata();
228   Вызывает Result.Reserve(UsdMetadata.size())
230   Объявляет — std::map<pxr::TfToken, pxr::VtValue, pxr::TfDictionaryLessThan>::iterator Iter = UsdMetadata.begin();
231   Цикл — for (; Iter != UsdMetadata.end(); ++Iter)
233     Вызывает Result.Add(UTF8_TO_TCHAR(Iter->first.GetString().c_str()), UE::FVtValue{std::move(Iter->second)})
236 Возвращает Result
```

<a id="sym-792006"></a>

## UE::FUsdPrim::GetDisplayName

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 239 · function

```
FString UE::FUsdPrim::GetDisplayName() const
```

AST · строки 239–248

```
241 Объявляет — FString Result;
243 Ветка препроцессора — #if USE_USD_SDK
244   Записывает в Result значение UTF8_TO_TCHAR(Impl->PxrUsdPrim.Get().GetDisplayName().c_str())
247 Возвращает Result
```

<a id="sym-792007"></a>

## UE::FUsdPrim::SetDisplayName

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 250 · function

```
bool UE::FUsdPrim::SetDisplayName(const FString & Name) const
```

AST · строки 250–257

```
252 Ветка препроцессора — #if USE_USD_SDK
253   Возвращает Impl->PxrUsdPrim.Get().SetDisplayName(TCHAR_TO_UTF8(*Name))
254   Ветка препроцессора — #else
255     Возвращает false
```

<a id="sym-792008"></a>

## UE::FUsdPrim::ClearDisplayName

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 259 · function

```
bool UE::FUsdPrim::ClearDisplayName() const
```

AST · строки 259–266

```
261 Ветка препроцессора — #if USE_USD_SDK
262   Возвращает Impl->PxrUsdPrim.Get().ClearDisplayName()
263   Ветка препроцессора — #else
264     Возвращает false
```

<a id="sym-792009"></a>

## UE::FUsdPrim::HasAuthoredDisplayName

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 268 · function

```
bool UE::FUsdPrim::HasAuthoredDisplayName() const
```

AST · строки 268–275

```
270 Ветка препроцессора — #if USE_USD_SDK
271   Возвращает Impl->PxrUsdPrim.Get().HasAuthoredDisplayName()
272   Ветка препроцессора — #else
273     Возвращает false
```

<a id="sym-792010"></a>

## UE::FUsdPrim::SetSpecifier

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 277 · function

```
bool UE::FUsdPrim::SetSpecifier(ESdfSpecifier Specifier)
```

AST · строки 277–289

```
279 Ветка препроцессора — #if USE_USD_SDK
280   Операция — static_assert((int32)ESdfSpecifier::Def == (int32)pxr::SdfSpecifierDef, "ESdfSpecifier enum doesn't match USD!");
281   Операция — static_assert((int32)ESdfSpecifier::Over == (int32)pxr::SdfSpecifierOver, "ESdfSpecifier enum doesn't match USD!");
282   Операция — static_assert((int32)ESdfSpecifier::Class == (int32)pxr::SdfSpecifierClass, "ESdfSpecifier enum doesn't match USD!");
283   Операция — static_assert((int32)ESdfSpecifier::Num == (int32)pxr::SdfNumSpecifiers, "ESdfSpecifier enum doesn't match USD!");
285   Возвращает Impl->PxrUsdPrim.Get().SetSpecifier(static_cast<pxr::SdfSpecifier>(Specifier))
286   Ветка препроцессора — #else
287     Возвращает false
```

<a id="sym-792011"></a>

## UE::FUsdPrim::IsActive

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 291 · function

```
bool UE::FUsdPrim::IsActive() const
```

AST · строки 291–298

```
293 Ветка препроцессора — #if USE_USD_SDK
294   Возвращает Impl->PxrUsdPrim.Get().IsActive()
295   Ветка препроцессора — #else
296     Возвращает false
```

<a id="sym-792012"></a>

## UE::FUsdPrim::SetActive

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 300 · function

```
bool UE::FUsdPrim::SetActive(bool bActive)
```

AST · строки 300–307

```
302 Ветка препроцессора — #if USE_USD_SDK
303   Возвращает Impl->PxrUsdPrim.Get().SetActive(bActive)
304   Ветка препроцессора — #else
305     Возвращает false
```

<a id="sym-792013"></a>

## UE::FUsdPrim::IsValid

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 309 · function

```
bool UE::FUsdPrim::IsValid() const
```

AST · строки 309–316

```
311 Ветка препроцессора — #if USE_USD_SDK
312   Возвращает Impl->PxrUsdPrim.Get().IsValid()
313   Ветка препроцессора — #else
314     Возвращает false
```

<a id="sym-792014"></a>

## UE::FUsdPrim::IsPseudoRoot

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 318 · function

```
bool UE::FUsdPrim::IsPseudoRoot() const
```

AST · строки 318–325

```
320 Ветка препроцессора — #if USE_USD_SDK
321   Возвращает Impl->PxrUsdPrim.Get().IsPseudoRoot()
322   Ветка препроцессора — #else
323     Возвращает false
```

<a id="sym-792015"></a>

## UE::FUsdPrim::IsModel

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 327 · function

```
bool UE::FUsdPrim::IsModel() const
```

AST · строки 327–334

```
329 Ветка препроцессора — #if USE_USD_SDK
330   Возвращает Impl->PxrUsdPrim.Get().IsModel()
331   Ветка препроцессора — #else
332     Возвращает false
```

<a id="sym-792016"></a>

## UE::FUsdPrim::IsDefined

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 336 · function

```
bool UE::FUsdPrim::IsDefined() const
```

AST · строки 336–343

```
338 Ветка препроцессора — #if USE_USD_SDK
339   Возвращает Impl->PxrUsdPrim.Get().IsDefined()
340   Ветка препроцессора — #else
341     Возвращает false
```

<a id="sym-792017"></a>

## UE::FUsdPrim::IsGroup

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 345 · function

```
bool UE::FUsdPrim::IsGroup() const
```

AST · строки 345–352

```
347 Ветка препроцессора — #if USE_USD_SDK
348   Возвращает Impl->PxrUsdPrim.Get().IsGroup()
349   Ветка препроцессора — #else
350     Возвращает false
```

<a id="sym-792018"></a>

## UE::FUsdPrim::GetAppliedSchemas

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 354 · function

```
TArray<FName> UE::FUsdPrim::GetAppliedSchemas() const
```

AST · строки 354–371

```
356 Объявляет — TArray<FName> AppliedSchemas;
358 Ветка препроцессора — #if USE_USD_SDK
359   Объявляет — FScopedUsdAllocs Allocs;
361   Объявляет — std::vector<pxr::TfToken> UsdAppliedSchemas = Impl->PxrUsdPrim.Get().GetAppliedSchemas();
362   Вызывает AppliedSchemas.Reserve(UsdAppliedSchemas.size())
364   Перебор — for (const pxr::TfToken& UsdSchema : UsdAppliedSchemas)
366     Вызывает AppliedSchemas.Add(UTF8_TO_TCHAR(UsdSchema.GetString().c_str()))
370 Возвращает AppliedSchemas
```

<a id="sym-792019"></a>

## UE::FUsdPrim::IsA

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 373 · function

```
bool UE::FUsdPrim::IsA(FName SchemaIdentifier) const
```

AST · строки 373–384

```
375 Ветка препроцессора — #if USE_USD_SDK
376   Объявляет — FScopedUsdAllocs Allocs;
378   Объявляет — const pxr::TfToken UsdSchemaIdentifier(TCHAR_TO_UTF8(*SchemaIdentifier.ToString()));
380   Возвращает Impl->PxrUsdPrim.Get().IsA(UsdSchemaIdentifier)
381   Ветка препроцессора — #else
382     Возвращает false
```

<a id="sym-792020"></a>

## UE::FUsdPrim::HasAPI

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 386 · function

```
bool UE::FUsdPrim::HasAPI(FName SchemaIdentifier) const
```

AST · строки 386–397

```
388 Ветка препроцессора — #if USE_USD_SDK
389   Объявляет — FScopedUsdAllocs Allocs;
391   Объявляет — const pxr::TfToken UsdSchemaIdentifier(TCHAR_TO_UTF8(*SchemaIdentifier.ToString()));
393   Возвращает Impl->PxrUsdPrim.Get().HasAPI(UsdSchemaIdentifier)
394   Ветка препроцессора — #else
395     Возвращает false
```

<a id="sym-792021"></a>

## UE::FUsdPrim::HasAPI

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 399 · function

```
bool UE::FUsdPrim::HasAPI(FName SchemaIdentifier,FName InstanceName) const
```

AST · строки 399–411

```
401 Ветка препроцессора — #if USE_USD_SDK
402   Объявляет — FScopedUsdAllocs Allocs;
404   Объявляет — const pxr::TfToken UsdSchemaIdentifier(TCHAR_TO_UTF8(*SchemaIdentifier.ToString()));
405   Объявляет — const pxr::TfToken UsdInstanceName(TCHAR_TO_UTF8(*InstanceName.ToString()));
407   Возвращает Impl->PxrUsdPrim.Get().HasAPI(UsdSchemaIdentifier, UsdInstanceName)
408   Ветка препроцессора — #else
409     Возвращает false
```

<a id="sym-792022"></a>

## UE::FUsdPrim::CanApplyAPI

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 413 · function

```
bool UE::FUsdPrim::CanApplyAPI(FName SchemaIdentifier,FString * OutWhyNot) const
```

AST · строки 413–432

```
415 Объявляет — bool bResult = false;
417 Ветка препроцессора — #if USE_USD_SDK
418   Объявляет — FScopedUsdAllocs Allocs;
420   Объявляет — const pxr::TfToken UsdSchemaIdentifier(TCHAR_TO_UTF8(*SchemaIdentifier.ToString()));
422   Объявляет — std::string WhyNot;
423   Записывает в bResult значение Impl->PxrUsdPrim.Get().CanApplyAPI(UsdSchemaIdentifier, OutWhyNot != nullptr ? &WhyNot : nullptr)
425   Если (!bResult && OutWhyNot != nullptr)
427     Записывает в *OutWhyNot значение UTF8_TO_TCHAR(WhyNot.c_str())
431 Возвращает bResult
```

<a id="sym-792023"></a>

## UE::FUsdPrim::CanApplyAPI

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 434 · function

```
bool UE::FUsdPrim::CanApplyAPI(FName SchemaIdentifier,FName InstanceName,FString * OutWhyNot) const
```

AST · строки 434–454

```
436 Объявляет — bool bResult = false;
438 Ветка препроцессора — #if USE_USD_SDK
439   Объявляет — FScopedUsdAllocs Allocs;
441   Объявляет — const pxr::TfToken UsdSchemaIdentifier(TCHAR_TO_UTF8(*SchemaIdentifier.ToString()));
442   Объявляет — const pxr::TfToken UsdInstanceName(TCHAR_TO_UTF8(*InstanceName.ToString()));
444   Объявляет — std::string WhyNot;
445   Записывает в bResult значение Impl->PxrUsdPrim.Get().CanApplyAPI(UsdSchemaIdentifier, UsdInstanceName, OutWhyNot != nullptr ? &WhyNot : nullptr)
447   Если (!bResult && OutWhyNot != nullptr)
449     Записывает в *OutWhyNot значение UTF8_TO_TCHAR(WhyNot.c_str())
453 Возвращает bResult
```

<a id="sym-792024"></a>

## UE::FUsdPrim::ApplyAPI

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 456 · function

```
bool UE::FUsdPrim::ApplyAPI(FName SchemaIdentifier) const
```

AST · строки 456–467

```
458 Ветка препроцессора — #if USE_USD_SDK
459   Объявляет — FScopedUsdAllocs Allocs;
461   Объявляет — const pxr::TfToken UsdSchemaIdentifier(TCHAR_TO_UTF8(*SchemaIdentifier.ToString()));
463   Возвращает Impl->PxrUsdPrim.Get().ApplyAPI(UsdSchemaIdentifier)
464   Ветка препроцессора — #else
465     Возвращает false
```

<a id="sym-792025"></a>

## UE::FUsdPrim::ApplyAPI

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 469 · function

```
bool UE::FUsdPrim::ApplyAPI(FName SchemaIdentifier,FName InstanceName) const
```

AST · строки 469–481

```
471 Ветка препроцессора — #if USE_USD_SDK
472   Объявляет — FScopedUsdAllocs Allocs;
474   Объявляет — const pxr::TfToken UsdSchemaIdentifier(TCHAR_TO_UTF8(*SchemaIdentifier.ToString()));
475   Объявляет — const pxr::TfToken UsdInstanceName(TCHAR_TO_UTF8(*InstanceName.ToString()));
477   Возвращает Impl->PxrUsdPrim.Get().ApplyAPI(UsdSchemaIdentifier, UsdInstanceName)
478   Ветка препроцессора — #else
479     Возвращает false
```

<a id="sym-792026"></a>

## UE::FUsdPrim::RemoveAPI

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 483 · function

```
bool UE::FUsdPrim::RemoveAPI(FName SchemaIdentifier) const
```

AST · строки 483–494

```
485 Ветка препроцессора — #if USE_USD_SDK
486   Объявляет — FScopedUsdAllocs Allocs;
488   Объявляет — const pxr::TfToken UsdSchemaIdentifier(TCHAR_TO_UTF8(*SchemaIdentifier.ToString()));
490   Возвращает Impl->PxrUsdPrim.Get().RemoveAPI(UsdSchemaIdentifier)
491   Ветка препроцессора — #else
492     Возвращает false
```

<a id="sym-792027"></a>

## UE::FUsdPrim::RemoveAPI

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 496 · function

```
bool UE::FUsdPrim::RemoveAPI(FName SchemaIdentifier,FName InstanceName) const
```

AST · строки 496–508

```
498 Ветка препроцессора — #if USE_USD_SDK
499   Объявляет — FScopedUsdAllocs Allocs;
501   Объявляет — const pxr::TfToken UsdSchemaIdentifier(TCHAR_TO_UTF8(*SchemaIdentifier.ToString()));
502   Объявляет — const pxr::TfToken UsdInstanceName(TCHAR_TO_UTF8(*InstanceName.ToString()));
504   Возвращает Impl->PxrUsdPrim.Get().RemoveAPI(UsdSchemaIdentifier, UsdInstanceName)
505   Ветка препроцессора — #else
506     Возвращает false
```

<a id="sym-792028"></a>

## UE::FUsdPrim::GetPrimPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 510 · function

```
const FSdfPath UE::FUsdPrim::GetPrimPath() const
```

AST · строки 510–517

```
512 Ветка препроцессора — #if USE_USD_SDK
513   Возвращает FSdfPath(Impl->PxrUsdPrim.Get().GetPrimPath())
514   Ветка препроцессора — #else
515     Возвращает FSdfPath()
```

<a id="sym-792029"></a>

## UE::FUsdPrim::GetStage

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 519 · function

```
FUsdStage UE::FUsdPrim::GetStage() const
```

AST · строки 519–526

```
521 Ветка препроцессора — #if USE_USD_SDK
522   Возвращает FUsdStage(Impl->PxrUsdPrim.Get().GetStage())
523   Ветка препроцессора — #else
524     Возвращает FUsdStage()
```

<a id="sym-792030"></a>

## UE::FUsdPrim::GetName

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 528 · function

```
FName UE::FUsdPrim::GetName() const
```

AST · строки 528–535

```
530 Ветка препроцессора — #if USE_USD_SDK
531   Возвращает FName(UTF8_TO_TCHAR(Impl->PxrUsdPrim.Get().GetName().GetString().c_str()))
532   Ветка препроцессора — #else
533     Возвращает FName()
```

<a id="sym-792031"></a>

## UE::FUsdPrim::GetTypeName

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 537 · function

```
FName UE::FUsdPrim::GetTypeName() const
```

AST · строки 537–544

```
539 Ветка препроцессора — #if USE_USD_SDK
540   Возвращает FName(UTF8_TO_TCHAR(Impl->PxrUsdPrim.Get().GetTypeName().GetString().c_str()))
541   Ветка препроцессора — #else
542     Возвращает FName()
```

<a id="sym-792032"></a>

## UE::FUsdPrim::SetTypeName

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 546 · function

```
bool UE::FUsdPrim::SetTypeName(FName TypeName) const
```

AST · строки 546–554

```
548 Ветка препроцессора — #if USE_USD_SDK
549   Объявляет — FScopedUsdAllocs UsdAllocs;
550   Возвращает Impl->PxrUsdPrim.Get().SetTypeName(pxr::TfToken(TCHAR_TO_UTF8(*TypeName.ToString())))
551   Ветка препроцессора — #else
552     Возвращает false
```

<a id="sym-792033"></a>

## UE::FUsdPrim::ClearTypeName

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 556 · function

```
bool UE::FUsdPrim::ClearTypeName() const
```

AST · строки 556–563

```
558 Ветка препроцессора — #if USE_USD_SDK
559   Возвращает Impl->PxrUsdPrim.Get().ClearTypeName()
560   Ветка препроцессора — #else
561     Возвращает false
```

<a id="sym-792034"></a>

## UE::FUsdPrim::HasAuthoredTypeName

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 565 · function

```
bool UE::FUsdPrim::HasAuthoredTypeName() const
```

AST · строки 565–572

```
567 Ветка препроцессора — #if USE_USD_SDK
568   Возвращает Impl->PxrUsdPrim.Get().HasAuthoredTypeName()
569   Ветка препроцессора — #else
570     Возвращает false
```

<a id="sym-792035"></a>

## UE::FUsdPrim::GetParent

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 574 · function

```
FUsdPrim UE::FUsdPrim::GetParent() const
```

AST · строки 574–581

```
576 Ветка препроцессора — #if USE_USD_SDK
577   Возвращает FUsdPrim(Impl->PxrUsdPrim.Get().GetParent())
578   Ветка препроцессора — #else
579     Возвращает FUsdPrim()
```

<a id="sym-792036"></a>

## UE::FUsdPrim::GetChildren

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 583 · function

```
TArray<FUsdPrim> UE::FUsdPrim::GetChildren() const
```

AST · строки 583–599

```
585 Объявляет — TArray<FUsdPrim> Children;
587 Ветка препроцессора — #if USE_USD_SDK
588   Объявляет — FScopedUsdAllocs UsdAllocs;
590   Объявляет — pxr::UsdPrimSiblingRange PrimChildren = Impl->PxrUsdPrim.Get().GetChildren();
592   Перебор — for (const pxr::UsdPrim& Child : PrimChildren)
594     Вызывает Children.Emplace(Child)
598 Возвращает Children
```

<a id="sym-792037"></a>

## UE::FUsdPrim::GetFilteredChildren

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 601 · function

```
TArray<FUsdPrim> UE::FUsdPrim::GetFilteredChildren(bool bTraverseInstanceProxies) const
```

AST · строки 601–624

```
603 Объявляет — TArray<FUsdPrim> Children;
605 Ветка препроцессора — #if USE_USD_SDK
606   Объявляет — FScopedUsdAllocs UsdAllocs;
608   Объявляет — pxr::Usd_PrimFlagsPredicate Predicate = pxr::UsdPrimDefaultPredicate;
610   Если (bTraverseInstanceProxies)
612     Записывает в Predicate значение pxr::UsdTraverseInstanceProxies(Predicate)
615   Объявляет — pxr::UsdPrimSiblingRange PrimChildren = Impl->PxrUsdPrim.Get().GetFilteredChildren(Predicate);
617   Перебор — for (const pxr::UsdPrim& Child : PrimChildren)
619     Вызывает Children.Emplace(Child)
623 Возвращает Children
```

<a id="sym-792038"></a>

## UE::FUsdPrim::GetVariantSets

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 626 · function

```
FUsdVariantSets UE::FUsdPrim::GetVariantSets() const
```

AST · строки 626–633

```
628 Ветка препроцессора — #if USE_USD_SDK
629   Возвращает FUsdVariantSets(Impl->PxrUsdPrim.Get())
630   Ветка препроцессора — #else
631     Возвращает FUsdVariantSets{}
```

<a id="sym-792039"></a>

## UE::FUsdPrim::GetVariantSet

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 635 · function

```
FUsdVariantSet UE::FUsdPrim::GetVariantSet(const FString & VariantSetName) const
```

AST · строки 635–646

```
637 Ветка препроцессора — #if USE_USD_SDK
638   Объявляет — FScopedUsdAllocs UsdAllocs;
640   Объявляет — const std::string UsdVariantSetName(TCHAR_TO_UTF8(*VariantSetName));
642   Возвращает FUsdVariantSet(Impl->PxrUsdPrim.Get(), UsdVariantSetName)
643   Ветка препроцессора — #else
644     Возвращает FUsdVariantSet{}
```

<a id="sym-792040"></a>

## UE::FUsdPrim::HasVariantSets

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 648 · function

```
bool UE::FUsdPrim::HasVariantSets() const
```

AST · строки 648–655

```
650 Ветка препроцессора — #if USE_USD_SDK
651   Возвращает Impl->PxrUsdPrim.Get().HasVariantSets()
652   Ветка препроцессора — #else
653     Возвращает false
```

<a id="sym-792041"></a>

## UE::FUsdPrim::GetPayloads

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 657 · function

```
FUsdPayloads UE::FUsdPrim::GetPayloads() const
```

AST · строки 657–664

```
659 Ветка препроцессора — #if USE_USD_SDK
660   Возвращает FUsdPayloads(Impl->PxrUsdPrim.Get())
661   Ветка препроцессора — #else
662     Возвращает FUsdPayloads{}
```

<a id="sym-792042"></a>

## UE::FUsdPrim::HasAuthoredPayloads

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 666 · function

```
bool UE::FUsdPrim::HasAuthoredPayloads() const
```

AST · строки 666–673

```
668 Ветка препроцессора — #if USE_USD_SDK
669   Возвращает Impl->PxrUsdPrim.Get().HasAuthoredPayloads()
670   Ветка препроцессора — #else
671     Возвращает false
```

<a id="sym-792043"></a>

## UE::FUsdPrim::IsLoaded

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 675 · function

```
bool UE::FUsdPrim::IsLoaded() const
```

AST · строки 675–682

```
677 Ветка препроцессора — #if USE_USD_SDK
678   Возвращает Impl->PxrUsdPrim.Get().IsLoaded()
679   Ветка препроцессора — #else
680     Возвращает false
```

<a id="sym-792044"></a>

## UE::FUsdPrim::Load

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 684 · function

```
void UE::FUsdPrim::Load(EUsdLoadPolicy Policy)
```

AST · строки 684–695

```
686 Ветка препроцессора — #if USE_USD_SDK
687   Операция — static_assert((int32)EUsdLoadPolicy::UsdLoadWithDescendants == (int32)pxr::UsdLoadWithDescendants, "EUsdLoadPolicy enum doesn't match USD!");
688   Операция — static_assert( (int32)EUsdLoadPolicy::UsdLoadWithoutDescendants == (int32)pxr::UsdLoadWithoutDescendants, "EUsdLoadPolicy enum doesn't match USD!" );
693   Вызывает Impl->PxrUsdPrim.Get().Load(static_cast<pxr::UsdLoadPolicy>(Policy))
```

<a id="sym-792045"></a>

## UE::FUsdPrim::Unload

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 697 · function

```
void UE::FUsdPrim::Unload()
```

AST · строки 697–702

```
699 Ветка препроцессора — #if USE_USD_SDK
700   Вызывает Impl->PxrUsdPrim.Get().Unload()
```

<a id="sym-792046"></a>

## UE::FUsdPrim::GetAttributes

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 704 · function

```
TArray<FUsdAttribute> UE::FUsdPrim::GetAttributes() const
```

AST · строки 704–718

```
706 Объявляет — TArray<FUsdAttribute> Attributes;
708 Ветка препроцессора — #if USE_USD_SDK
709   Объявляет — FScopedUsdAllocs UsdAllocs;
711   Перебор — for (const pxr::UsdAttribute& Attribute : Impl->PxrUsdPrim.Get().GetAttributes())
713     Вызывает Attributes.Emplace(Attribute)
717 Возвращает Attributes
```

<a id="sym-792047"></a>

## UE::FUsdPrim::GetReferences

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 720 · function

```
FUsdReferences UE::FUsdPrim::GetReferences() const
```

AST · строки 720–727

```
722 Ветка препроцессора — #if USE_USD_SDK
723   Возвращает FUsdReferences(Impl->PxrUsdPrim.Get())
724   Ветка препроцессора — #else
725     Возвращает FUsdReferences{}
```

<a id="sym-792048"></a>

## UE::FUsdPrim::HasAuthoredReferences

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 729 · function

```
bool UE::FUsdPrim::HasAuthoredReferences() const
```

AST · строки 729–736

```
731 Ветка препроцессора — #if USE_USD_SDK
732   Возвращает Impl->PxrUsdPrim.Get().HasAuthoredReferences()
733   Ветка препроцессора — #else
734     Возвращает false
```

<a id="sym-792049"></a>

## UE::FUsdPrim::GetPrimStack

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 738 · function

```
TArray<FSdfPrimSpec> UE::FUsdPrim::GetPrimStack() const
```

AST · строки 738–753

```
740 Объявляет — TArray<FSdfPrimSpec> Result;
742 Ветка препроцессора — #if USE_USD_SDK
743   Объявляет — TUsdStore<std::vector<pxr::SdfPrimSpecHandle>> UsdSpecStack = Impl->PxrUsdPrim.Get().GetPrimStack();
745   Вызывает Result.Reserve(UsdSpecStack->size())
746   Перебор — for (const pxr::SdfPrimSpecHandle& Handle : *UsdSpecStack)
748     Вызывает Result.Add(FSdfPrimSpec{Handle})
752 Возвращает Result
```

<a id="sym-792050"></a>

## UE::FUsdPrim::GetPrimIndex

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 755 · function

```
FPcpPrimIndex UE::FUsdPrim::GetPrimIndex() const
```

AST · строки 755–762

```
757 Ветка препроцессора — #if USE_USD_SDK
758   Возвращает FPcpPrimIndex{Impl->PxrUsdPrim.Get().GetPrimIndex()}
759   Ветка препроцессора — #else
760     Возвращает {}
```

<a id="sym-792051"></a>

## UE::FUsdPrim::ComputeExpandedPrimIndex

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 764 · function

```
FPcpPrimIndex UE::FUsdPrim::ComputeExpandedPrimIndex() const
```

AST · строки 764–771

```
766 Ветка препроцессора — #if USE_USD_SDK
767   Возвращает FPcpPrimIndex{Impl->PxrUsdPrim.Get().ComputeExpandedPrimIndex()}
768   Ветка препроцессора — #else
769     Возвращает {}
```

<a id="sym-792052"></a>

## UE::FUsdPrim::GetAttribute

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 773 · function

```
FUsdAttribute UE::FUsdPrim::GetAttribute(const TCHAR * AttrName) const
```

AST · строки 773–782

```
775 Ветка препроцессора — #if USE_USD_SDK
776   Объявляет — FScopedUsdAllocs UsdAllocs;
778   Возвращает FUsdAttribute(Impl->PxrUsdPrim.Get().GetAttribute(pxr::TfToken(TCHAR_TO_UTF8(AttrName))))
779   Ветка препроцессора — #else
780     Возвращает FUsdAttribute{}
```

<a id="sym-792053"></a>

## UE::FUsdPrim::HasAttribute

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 784 · function

```
bool UE::FUsdPrim::HasAttribute(const TCHAR * AttrName) const
```

AST · строки 784–791

```
786 Ветка препроцессора — #if USE_USD_SDK
787   Возвращает Impl->PxrUsdPrim.Get().HasAttribute(pxr::TfToken(TCHAR_TO_UTF8(AttrName)))
788   Ветка препроцессора — #else
789     Возвращает false
```

<a id="sym-792054"></a>

## UE::FUsdPrim::CreateAttribute

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 793 · function

```
FUsdAttribute UE::FUsdPrim::CreateAttribute(const TCHAR * AttrName,FName TypeName) const
```

AST · строки 793–805

```
795 Ветка препроцессора — #if USE_USD_SDK
796   Объявляет — FScopedUsdAllocs UsdAllocs;
798   Возвращает FUsdAttribute(Impl->PxrUsdPrim.Get().CreateAttribute( pxr::TfToken(TCHAR_TO_UTF8(AttrName)), pxr::SdfSchema::GetInstance().FindType(TCHAR_TO_UTF8(*TypeName.ToString())) ))
802   Ветка препроцессора — #else
803     Возвращает FUsdAttribute{}
```

<a id="sym-792055"></a>

## UE::FUsdPrim::CreateRelationship

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 807 · function

```
FUsdRelationship UE::FUsdPrim::CreateRelationship(const TCHAR * RelName,bool bCustom) const
```

AST · строки 807–816

```
809 Ветка препроцессора — #if USE_USD_SDK
810   Объявляет — FScopedUsdAllocs UsdAllocs;
812   Возвращает FUsdRelationship(Impl->PxrUsdPrim.Get().CreateRelationship(pxr::TfToken(TCHAR_TO_UTF8(RelName)), bCustom))
813   Ветка препроцессора — #else
814     Возвращает FUsdRelationship{}
```

<a id="sym-792056"></a>

## UE::FUsdPrim::GetRelationship

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 818 · function

```
FUsdRelationship UE::FUsdPrim::GetRelationship(const TCHAR * RelationshipName) const
```

AST · строки 818–825

```
820 Ветка препроцессора — #if USE_USD_SDK
821   Возвращает FUsdRelationship(Impl->PxrUsdPrim.Get().GetRelationship(pxr::TfToken(TCHAR_TO_UTF8(RelationshipName))))
822   Ветка препроцессора — #else
823     Возвращает FUsdRelationship()
```

<a id="sym-792057"></a>

## UE::FUsdPrim::GetRelationships

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 827 · function

```
TArray<FUsdRelationship> UE::FUsdPrim::GetRelationships() const
```

AST · строки 827–841

```
829 Объявляет — TArray<FUsdRelationship> Relationships;
831 Ветка препроцессора — #if USE_USD_SDK
832   Объявляет — FScopedUsdAllocs UsdAllocs;
834   Перебор — for (const pxr::UsdRelationship& Relationship : Impl->PxrUsdPrim.Get().GetRelationships())
836     Вызывает Relationships.Emplace(UE::FUsdRelationship{Relationship})
840 Возвращает Relationships
```

<a id="sym-792058"></a>

## UE::FUsdPrim::HasRelationship

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 843 · function

```
bool UE::FUsdPrim::HasRelationship(const TCHAR * RelName) const
```

AST · строки 843–850

```
845 Ветка препроцессора — #if USE_USD_SDK
846   Возвращает Impl->PxrUsdPrim.Get().HasRelationship(pxr::TfToken(TCHAR_TO_UTF8(RelName)))
847   Ветка препроцессора — #else
848     Возвращает false
```

<a id="sym-792059"></a>

## UE::FUsdPrim::RemoveProperty

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 852 · function

```
bool UE::FUsdPrim::RemoveProperty(FName PropName) const
```

AST · строки 852–860

```
854 Ветка препроцессора — #if USE_USD_SDK
855   Объявляет — FScopedUsdAllocs UsdAllocs;
856   Возвращает Impl->PxrUsdPrim.Get().RemoveProperty(pxr::TfToken(TCHAR_TO_UTF8(*PropName.ToString())))
857   Ветка препроцессора — #else
858     Возвращает false
```

<a id="sym-792060"></a>

## UE::FUsdPrim::IsInstanceable

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 862 · function

```
bool UE::FUsdPrim::IsInstanceable() const
```

AST · строки 862–870

```
864 Ветка препроцессора — #if USE_USD_SDK
865   Объявляет — FScopedUsdAllocs Allocs;
866   Возвращает Impl->PxrUsdPrim.Get().IsInstanceable()
867   Ветка препроцессора — #else
868     Возвращает false
```

<a id="sym-792061"></a>

## UE::FUsdPrim::SetInstanceable

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 872 · function

```
bool UE::FUsdPrim::SetInstanceable(bool bInstanceable) const
```

AST · строки 872–880

```
874 Ветка препроцессора — #if USE_USD_SDK
875   Объявляет — FScopedUsdAllocs Allocs;
876   Возвращает Impl->PxrUsdPrim.Get().SetInstanceable(bInstanceable)
877   Ветка препроцессора — #else
878     Возвращает false
```

<a id="sym-792062"></a>

## UE::FUsdPrim::ClearInstanceable

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 882 · function

```
bool UE::FUsdPrim::ClearInstanceable() const
```

AST · строки 882–890

```
884 Ветка препроцессора — #if USE_USD_SDK
885   Объявляет — FScopedUsdAllocs Allocs;
886   Возвращает Impl->PxrUsdPrim.Get().ClearInstanceable()
887   Ветка препроцессора — #else
888     Возвращает false
```

<a id="sym-792063"></a>

## UE::FUsdPrim::HasAuthoredInstanceable

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 892 · function

```
bool UE::FUsdPrim::HasAuthoredInstanceable() const
```

AST · строки 892–900

```
894 Ветка препроцессора — #if USE_USD_SDK
895   Объявляет — FScopedUsdAllocs Allocs;
896   Возвращает Impl->PxrUsdPrim.Get().HasAuthoredInstanceable()
897   Ветка препроцессора — #else
898     Возвращает false
```

<a id="sym-792064"></a>

## UE::FUsdPrim::IsInstance

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 902 · function

```
bool UE::FUsdPrim::IsInstance() const
```

AST · строки 902–910

```
904 Ветка препроцессора — #if USE_USD_SDK
905   Объявляет — FScopedUsdAllocs Allocs;
906   Возвращает Impl->PxrUsdPrim.Get().IsInstance()
907   Ветка препроцессора — #else
908     Возвращает false
```

<a id="sym-792065"></a>

## UE::FUsdPrim::IsInstanceProxy

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 912 · function

```
bool UE::FUsdPrim::IsInstanceProxy() const
```

AST · строки 912–920

```
914 Ветка препроцессора — #if USE_USD_SDK
915   Объявляет — FScopedUsdAllocs Allocs;
916   Возвращает Impl->PxrUsdPrim.Get().IsInstanceProxy()
917   Ветка препроцессора — #else
918     Возвращает false
```

<a id="sym-792066"></a>

## UE::FUsdPrim::IsPrototype

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 922 · function

```
bool UE::FUsdPrim::IsPrototype() const
```

AST · строки 922–930

```
924 Ветка препроцессора — #if USE_USD_SDK
925   Объявляет — FScopedUsdAllocs Allocs;
926   Возвращает Impl->PxrUsdPrim.Get().IsPrototype()
927   Ветка препроцессора — #else
928     Возвращает false
```

<a id="sym-792067"></a>

## UE::FUsdPrim::IsInPrototype

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 932 · function

```
bool UE::FUsdPrim::IsInPrototype() const
```

AST · строки 932–940

```
934 Ветка препроцессора — #if USE_USD_SDK
935   Объявляет — FScopedUsdAllocs Allocs;
936   Возвращает Impl->PxrUsdPrim.Get().IsInPrototype()
937   Ветка препроцессора — #else
938     Возвращает false
```

<a id="sym-792068"></a>

## UE::FUsdPrim::GetPrototype

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 942 · function

```
FUsdPrim UE::FUsdPrim::GetPrototype() const
```

AST · строки 942–950

```
944 Ветка препроцессора — #if USE_USD_SDK
945   Объявляет — FScopedUsdAllocs Allocs;
946   Возвращает UE::FUsdPrim{Impl->PxrUsdPrim.Get().GetPrototype()}
947   Ветка препроцессора — #else
948     Возвращает {}
```

<a id="sym-792069"></a>

## UE::FUsdPrim::GetPrimInPrototype

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 952 · function

```
FUsdPrim UE::FUsdPrim::GetPrimInPrototype() const
```

AST · строки 952–960

```
954 Ветка препроцессора — #if USE_USD_SDK
955   Объявляет — FScopedUsdAllocs Allocs;
956   Возвращает UE::FUsdPrim{Impl->PxrUsdPrim.Get().GetPrimInPrototype()}
957   Ветка препроцессора — #else
958     Возвращает {}
```

<a id="sym-792070"></a>

## UE::FUsdPrim::GetInstances

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 962 · function

```
TArray<FUsdPrim> UE::FUsdPrim::GetInstances() const
```

AST · строки 962–979

```
964 Объявляет — TArray<FUsdPrim> Result;
966 Ветка препроцессора — #if USE_USD_SDK
967   Объявляет — FScopedUsdAllocs Allocs;
969   Объявляет — std::vector<pxr::UsdPrim> Instances = Impl->PxrUsdPrim.Get().GetInstances();
970   Вызывает Result.Reserve(Instances.size())
972   Перебор — for (const pxr::UsdPrim& Instance : Instances)
974     Вызывает Result.Emplace(Instance)
978 Возвращает Result
```

<a id="sym-792071"></a>

## UE::FUsdPrim::IsPrototypePath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 981 · function

```
bool UE::FUsdPrim::IsPrototypePath(const FSdfPath & Path)
```

AST · строки 981–989

```
983 Ветка препроцессора — #if USE_USD_SDK
984   Объявляет — FScopedUsdAllocs Allocs;
985   Возвращает pxr::UsdPrim::IsPrototypePath(Path)
986   Ветка препроцессора — #else
987     Возвращает false
```

<a id="sym-792072"></a>

## UE::FUsdPrim::IsPathInPrototype

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdPrim.cpp, строка 991 · function

```
bool UE::FUsdPrim::IsPathInPrototype(const FSdfPath & Path)
```

AST · строки 991–999

```
993 Ветка препроцессора — #if USE_USD_SDK
994   Объявляет — FScopedUsdAllocs Allocs;
995   Возвращает pxr::UsdPrim::IsPathInPrototype(Path)
996   Ветка препроцессора — #else
997     Возвращает false
```

<a id="sym-792073"></a>

## UE::Internal::FUsdReferencesImpl::FUsdReferencesImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdReferences.cpp, строка 23 · prototype

```
UE::Internal::FUsdReferencesImpl::FUsdReferencesImpl()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-792074"></a>

## UE::Internal::FUsdReferencesImpl::FUsdReferencesImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdReferences.cpp, строка 26 · function

```
UE::Internal::FUsdReferencesImpl::FUsdReferencesImpl(const pxr::UsdReferences & InUsdReferences)
```

AST · строки 26–29

```
27 Инициализирует — : PxrUsdPrim(InUsdReferences.GetPrim())
28 Пустое тело функции.
```

<a id="sym-792075"></a>

## UE::Internal::FUsdReferencesImpl::FUsdReferencesImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdReferences.cpp, строка 31 · function

```
UE::Internal::FUsdReferencesImpl::FUsdReferencesImpl(pxr::UsdReferences && InUsdReferences)
```

AST · строки 31–34

```
32 Инициализирует — : PxrUsdPrim(InUsdReferences.GetPrim())
33 Пустое тело функции.
```

<a id="sym-792076"></a>

## UE::Internal::FUsdReferencesImpl::FUsdReferencesImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdReferences.cpp, строка 36 · function

```
UE::Internal::FUsdReferencesImpl::FUsdReferencesImpl(const pxr::UsdPrim & InUsdPrim)
```

AST · строки 36–39

```
37 Инициализирует — : PxrUsdPrim(InUsdPrim)
38 Пустое тело функции.
```

<a id="sym-792077"></a>

## UE::Internal::FUsdReferencesImpl::GetInner

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdReferences.cpp, строка 41 · function

```
pxr::UsdReferences UE::Internal::FUsdReferencesImpl::GetInner()
```

AST · строки 41–45

```
43 Объявляет — FScopedUsdAllocs UsdAllocs;
44 Возвращает PxrUsdPrim.Get().GetReferences()
```

<a id="sym-792078"></a>

## UE::FUsdReferences::FUsdReferences

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdReferences.cpp, строка 53 · function

```
UE::FUsdReferences::FUsdReferences()
```

AST · строки 53–56

```
55 Записывает в Impl значение MakeUnique<Internal::FUsdReferencesImpl>()
```

<a id="sym-792079"></a>

## UE::FUsdReferences::FUsdReferences

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdReferences.cpp, строка 58 · function

```
UE::FUsdReferences::FUsdReferences(const FUsdReferences & Other)
```

AST · строки 58–63

```
60 Ветка препроцессора — #if USE_USD_SDK
61   Записывает в Impl значение MakeUnique<Internal::FUsdReferencesImpl>(Other.Impl->PxrUsdPrim.Get())
```

<a id="sym-792080"></a>

## UE::FUsdReferences::FUsdReferences

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdReferences.cpp, строка 65 · prototype

```
UE::FUsdReferences::FUsdReferences(FUsdReferences && Other)
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-792081"></a>

## UE::FUsdReferences::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdReferences.cpp, строка 67 · function

```
FUsdReferences & UE::FUsdReferences::operator =(const FUsdReferences & Other)
```

Границы Ctags · строки 67–74

```
69 Ветка препроцессора — #if USE_USD_SDK
70   Записывает в Impl значение MakeUnique<Internal::FUsdReferencesImpl>(Other.Impl->PxrUsdPrim.Get())
73 Возвращает *this
```

<a id="sym-792082"></a>

## UE::FUsdReferences::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdReferences.cpp, строка 76 · function

```
FUsdReferences & UE::FUsdReferences::operator =(FUsdReferences && Other)
```

Границы Ctags · строки 76–81

```
78 Записывает в Impl значение MoveTemp(Other.Impl)
80 Возвращает *this
```

<a id="sym-792083"></a>

## UE::FUsdReferences::~FUsdReferences

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdReferences.cpp, строка 83 · function

```
UE::FUsdReferences::~FUsdReferences()
```

Передаёт управление Impl.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает Impl.Reset()
```

<a id="sym-792084"></a>

## UE::FUsdReferences::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdReferences.cpp, строка 88 · function

```
UE::FUsdReferences::operator bool() const
```

Границы Ctags · строки 88–95

```
90 Ветка препроцессора — #if USE_USD_SDK
91   Возвращает (bool)Impl->PxrUsdPrim.Get()
92   Ветка препроцессора — #else
93     Возвращает false
```

<a id="sym-792085"></a>

## UE::FUsdReferences::FUsdReferences

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdReferences.cpp, строка 98 · function

```
UE::FUsdReferences::FUsdReferences(const pxr::UsdReferences & InUsdReferences)
```

AST · строки 98–101

```
100 Записывает в Impl значение MakeUnique<Internal::FUsdReferencesImpl>(InUsdReferences)
```

<a id="sym-792086"></a>

## UE::FUsdReferences::FUsdReferences

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdReferences.cpp, строка 103 · function

```
UE::FUsdReferences::FUsdReferences(pxr::UsdReferences && InUsdReferences)
```

AST · строки 103–106

```
105 Записывает в Impl значение MakeUnique<Internal::FUsdReferencesImpl>(MoveTemp(InUsdReferences))
```

<a id="sym-792087"></a>

## UE::FUsdReferences::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdReferences.cpp, строка 108 · function

```
FUsdReferences & UE::FUsdReferences::operator =(const pxr::UsdReferences & InUsdReferences)
```

Границы Ctags · строки 108–112

```
110 Записывает в Impl значение MakeUnique<Internal::FUsdReferencesImpl>(InUsdReferences)
111 Возвращает *this
```

<a id="sym-792088"></a>

## UE::FUsdReferences::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdReferences.cpp, строка 114 · function

```
FUsdReferences & UE::FUsdReferences::operator =(pxr::UsdReferences && InUsdReferences)
```

Границы Ctags · строки 114–118

```
116 Записывает в Impl значение MakeUnique<Internal::FUsdReferencesImpl>(MoveTemp(InUsdReferences))
117 Возвращает *this
```

<a id="sym-792089"></a>

## UE::FUsdReferences::operator pxr::UsdReferences

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdReferences.cpp, строка 120 · function

```
UE::FUsdReferences::operator pxr::UsdReferences()
```

Возвращает результат Impl->GetInner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 120–123

```
122 Возвращает Impl->GetInner()
```

<a id="sym-792090"></a>

## UE::FUsdReferences::operator const pxr::UsdReferences

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdReferences.cpp, строка 125 · function

```
UE::FUsdReferences::operator const pxr::UsdReferences() const
```

Возвращает результат Impl->GetInner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 125–128

```
127 Возвращает Impl->GetInner()
```

<a id="sym-792091"></a>

## UE::FUsdReferences::FUsdReferences

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdReferences.cpp, строка 131 · function

```
UE::FUsdReferences::FUsdReferences(const pxr::UsdPrim & InPrim)
```

AST · строки 131–134

```
133 Записывает в Impl значение MakeUnique<Internal::FUsdReferencesImpl>(InPrim)
```

<a id="sym-792092"></a>

## UE::FUsdReferences::AddReference

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdReferences.cpp, строка 137 · function

```
bool UE::FUsdReferences::AddReference(const FSdfReference & Reference,EUsdListPosition Position)
```

AST · строки 137–172

```
139 Ветка препроцессора — #if USE_USD_SDK
140   Операция — static_assert( (int32)EUsdListPosition::FrontOfPrependList == (int32)pxr::UsdListPositionFrontOfPrependList, "EUsdListPosition enum doesn't match USD!" );
144   Операция — static_assert( (int32)EUsdListPosition::BackOfPrependList == (int32)pxr::UsdListPositionBackOfPrependList, "EUsdListPosition enum doesn't match USD!" );
148   Операция — static_assert( (int32)EUsdListPosition::FrontOfAppendList == (int32)pxr::UsdListPositionFrontOfAppendList, "EUsdListPosition enum doesn't match USD!" );
152   Операция — static_assert( (int32)EUsdListPosition::BackOfAppendList == (int32)pxr::UsdListPositionBackOfAppendList, "EUsdListPosition enum doesn't match USD!" );
157   Если (Impl->PxrUsdPrim.Get())
159     Объявляет — FScopedUsdAllocs UsdAllocs;
161     Объявляет — const std::string AssetPath(TCHAR_TO_UTF8(*Reference.AssetPath));
162     Объявляет — const pxr::SdfPath UsdPrimPath(Reference.PrimPath);
163     Объявляет — const pxr::SdfLayerOffset UsdLayerOffset(Reference.LayerOffset.Offset, Reference.LayerOffset.Scale);
165     Объявляет — const pxr::SdfReference UsdReference(AssetPath, UsdPrimPath, UsdLayerOffset);
167     Возвращает Impl->PxrUsdPrim.Get().GetReferences().AddReference(UsdReference, static_cast<pxr::UsdListPosition>(Position))
171 Возвращает false
```

<a id="sym-792093"></a>

## UE::FUsdReferences::AddReference

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdReferences.cpp, строка 174 · function

```
bool UE::FUsdReferences::AddReference(const FString & Identifier,const FSdfPath & PrimPath,const FSdfLayerOffset & LayerOffset,EUsdListPosition Position)
```

AST · строки 174–200

```
181 Ветка препроцессора — #if USE_USD_SDK
182   Если (Impl->PxrUsdPrim.Get())
184     Объявляет — FScopedUsdAllocs UsdAllocs;
186     Объявляет — const std::string UsdIdentifier(TCHAR_TO_UTF8(*Identifier));
187     Объявляет — const pxr::SdfPath UsdPrimPath(PrimPath);
188     Объявляет — const pxr::SdfLayerOffset UsdLayerOffset(LayerOffset.Offset, LayerOffset.Scale);
190     Возвращает Impl->PxrUsdPrim.Get().GetReferences().AddReference( UsdIdentifier, UsdPrimPath, UsdLayerOffset, static_cast<pxr::UsdListPosition>(Position) )
199 Возвращает false
```

<a id="sym-792094"></a>

## UE::FUsdReferences::AddReference

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdReferences.cpp, строка 202 · function

```
bool UE::FUsdReferences::AddReference(const FString & Identifier,const FSdfLayerOffset & LayerOffset,EUsdListPosition Position)
```

AST · строки 202–217

```
204 Ветка препроцессора — #if USE_USD_SDK
205   Если (Impl->PxrUsdPrim.Get())
207     Объявляет — FScopedUsdAllocs UsdAllocs;
209     Объявляет — const std::string UsdIdentifier(TCHAR_TO_UTF8(*Identifier));
210     Объявляет — const pxr::SdfLayerOffset UsdLayerOffset(LayerOffset.Offset, LayerOffset.Scale);
212     Возвращает Impl->PxrUsdPrim.Get().GetReferences().AddReference(UsdIdentifier, UsdLayerOffset, static_cast<pxr::UsdListPosition>(Position))
216 Возвращает false
```

<a id="sym-792095"></a>

## UE::FUsdReferences::AddInternalReference

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdReferences.cpp, строка 219 · function

```
bool UE::FUsdReferences::AddInternalReference(const FSdfPath & PrimPath,const FSdfLayerOffset & LayerOffset,EUsdListPosition Position)
```

AST · строки 219–238

```
221 Ветка препроцессора — #if USE_USD_SDK
222   Если (Impl->PxrUsdPrim.Get())
224     Объявляет — FScopedUsdAllocs UsdAllocs;
226     Объявляет — const pxr::SdfPath UsdPrimPath(PrimPath);
227     Объявляет — const pxr::SdfLayerOffset UsdLayerOffset(LayerOffset.Offset, LayerOffset.Scale);
229     Возвращает Impl->PxrUsdPrim.Get().GetReferences().AddInternalReference( UsdPrimPath, UsdLayerOffset, static_cast<pxr::UsdListPosition>(Position) )
237 Возвращает false
```

<a id="sym-792096"></a>

## UE::FUsdReferences::RemoveReference

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdReferences.cpp, строка 240 · function

```
bool UE::FUsdReferences::RemoveReference(const FSdfReference & Reference)
```

AST · строки 240–258

```
242 Ветка препроцессора — #if USE_USD_SDK
243   Если (Impl->PxrUsdPrim.Get())
245     Объявляет — FScopedUsdAllocs UsdAllocs;
247     Объявляет — const std::string AssetPath(TCHAR_TO_UTF8(*Reference.AssetPath));
248     Объявляет — const pxr::SdfPath UsdPrimPath(Reference.PrimPath);
249     Объявляет — const pxr::SdfLayerOffset UsdLayerOffset(Reference.LayerOffset.Offset, Reference.LayerOffset.Scale);
251     Объявляет — const pxr::SdfReference UsdReference(AssetPath, UsdPrimPath, UsdLayerOffset);
253     Возвращает Impl->PxrUsdPrim.Get().GetReferences().RemoveReference(UsdReference)
257 Возвращает false
```

<a id="sym-792097"></a>

## UE::FUsdReferences::ClearReferences

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdReferences.cpp, строка 260 · function

```
bool UE::FUsdReferences::ClearReferences()
```

AST · строки 260–272

```
262 Ветка препроцессора — #if USE_USD_SDK
263   Если (Impl->PxrUsdPrim.Get())
265     Объявляет — FScopedUsdAllocs UsdAllocs;
267     Возвращает Impl->PxrUsdPrim.Get().GetReferences().ClearReferences()
271 Возвращает false
```

<a id="sym-792098"></a>

## UE::FUsdReferences::SetReferences

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdReferences.cpp, строка 274 · function

```
bool UE::FUsdReferences::SetReferences(const TArray<FSdfReference> & Items)
```

AST · строки 274–298

```
276 Ветка препроцессора — #if USE_USD_SDK
277   Если (Impl->PxrUsdPrim.Get())
279     Объявляет — FScopedUsdAllocs UsdAllocs;
281     Объявляет — std::vector<pxr::SdfReference> UsdReferences;
282     Вызывает UsdReferences.reserve(Items.Num())
284     Перебор — for (const FSdfReference& Item : Items)
286       Объявляет — const std::string AssetPath(TCHAR_TO_UTF8(*Item.AssetPath));
287       Объявляет — const pxr::SdfPath UsdPrimPath(Item.PrimPath);
288       Объявляет — const pxr::SdfLayerOffset UsdLayerOffset(Item.LayerOffset.Offset, Item.LayerOffset.Scale);
290       Вызывает UsdReferences.emplace_back(AssetPath, UsdPrimPath, UsdLayerOffset)
293     Возвращает Impl->PxrUsdPrim.Get().GetReferences().SetReferences(UsdReferences)
297 Возвращает false
```

<a id="sym-792099"></a>

## UE::FUsdReferences::GetPrim

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdReferences.cpp, строка 300 · function

```
FUsdPrim UE::FUsdReferences::GetPrim() const
```

AST · строки 300–310

```
302 Ветка препроцессора — #if USE_USD_SDK
303   Если (Impl->PxrUsdPrim.Get())
305     Возвращает FUsdPrim(Impl->PxrUsdPrim.Get())
309 Возвращает FUsdPrim{}
```

<a id="sym-792100"></a>

## UE::Internal::FUsdRelationshipImpl::FUsdRelationshipImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdRelationship.cpp, строка 21 · prototype

```
UE::Internal::FUsdRelationshipImpl::FUsdRelationshipImpl()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-792101"></a>

## UE::Internal::FUsdRelationshipImpl::FUsdRelationshipImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdRelationship.cpp, строка 24 · function

```
UE::Internal::FUsdRelationshipImpl::FUsdRelationshipImpl(const pxr::UsdRelationship & InUsdRelationship)
```

AST · строки 24–27

```
25 Инициализирует — : PxrUsdRelationship(InUsdRelationship)
26 Пустое тело функции.
```

<a id="sym-792102"></a>

## UE::Internal::FUsdRelationshipImpl::FUsdRelationshipImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdRelationship.cpp, строка 29 · function

```
UE::Internal::FUsdRelationshipImpl::FUsdRelationshipImpl(pxr::UsdRelationship && InUsdRelationship)
```

AST · строки 29–32

```
30 Инициализирует — : PxrUsdRelationship(MoveTemp(InUsdRelationship))
31 Пустое тело функции.
```

<a id="sym-792103"></a>

## UE::FUsdRelationship::FUsdRelationship

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdRelationship.cpp, строка 42 · function

```
UE::FUsdRelationship::FUsdRelationship()
```

AST · строки 42–46

```
44 Объявляет — FScopedUnrealAllocs UnrealAllocs;
45 Записывает в Impl значение MakeUnique<Internal::FUsdRelationshipImpl>()
```

<a id="sym-792104"></a>

## UE::FUsdRelationship::FUsdRelationship

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdRelationship.cpp, строка 48 · function

```
UE::FUsdRelationship::FUsdRelationship(const FUsdRelationship & Other)
```

AST · строки 48–54

```
50 Ветка препроцессора — #if USE_USD_SDK
51   Объявляет — FScopedUnrealAllocs UnrealAllocs;
52   Записывает в Impl значение MakeUnique<Internal::FUsdRelationshipImpl>(Other.Impl->PxrUsdRelationship.Get())
```

<a id="sym-792105"></a>

## UE::FUsdRelationship::FUsdRelationship

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdRelationship.cpp, строка 56 · prototype

```
UE::FUsdRelationship::FUsdRelationship(FUsdRelationship && Other)
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-792106"></a>

## UE::FUsdRelationship::~FUsdRelationship

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdRelationship.cpp, строка 58 · function

```
UE::FUsdRelationship::~FUsdRelationship()
```

AST · строки 58–62

```
60 Объявляет — FScopedUnrealAllocs UnrealAllocs;
61 Вызывает Impl.Reset()
```

<a id="sym-792107"></a>

## UE::FUsdRelationship::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdRelationship.cpp, строка 64 · function

```
FUsdRelationship & UE::FUsdRelationship::operator =(const FUsdRelationship & Other)
```

Границы Ctags · строки 64–71

```
66 Ветка препроцессора — #if USE_USD_SDK
67   Объявляет — FScopedUnrealAllocs UnrealAllocs;
68   Записывает в Impl значение MakeUnique<Internal::FUsdRelationshipImpl>(Other.Impl->PxrUsdRelationship.Get())
70 Возвращает *this
```

<a id="sym-792108"></a>

## UE::FUsdRelationship::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdRelationship.cpp, строка 73 · function

```
FUsdRelationship & UE::FUsdRelationship::operator =(FUsdRelationship && Other)
```

Границы Ctags · строки 73–79

```
75 Объявляет — FScopedUnrealAllocs UnrealAllocs;
76 Записывает в Impl значение MoveTemp(Other.Impl)
78 Возвращает *this
```

<a id="sym-792109"></a>

## UE::FUsdRelationship::operator ==

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdRelationship.cpp, строка 81 · function

```
bool UE::FUsdRelationship::operator ==(const FUsdRelationship & Other) const
```

AST · строки 81–88

```
83 Ветка препроцессора — #if USE_USD_SDK
84   Возвращает Impl->PxrUsdRelationship.Get() == Other.Impl->PxrUsdRelationship.Get()
85   Ветка препроцессора — #else
86     Возвращает false
```

<a id="sym-792110"></a>

## UE::FUsdRelationship::operator !=

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdRelationship.cpp, строка 90 · function

```
bool UE::FUsdRelationship::operator !=(const FUsdRelationship & Other) const
```

AST · строки 90–93

```
92 Возвращает !(*this == Other)
```

<a id="sym-792111"></a>

## UE::FUsdRelationship::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdRelationship.cpp, строка 95 · function

```
UE::FUsdRelationship::operator bool() const
```

Границы Ctags · строки 95–102

```
97 Ветка препроцессора — #if USE_USD_SDK
98   Возвращает (bool)Impl->PxrUsdRelationship.Get()
99   Ветка препроцессора — #else
100     Возвращает false
```

<a id="sym-792112"></a>

## UE::FUsdRelationship::FUsdRelationship

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdRelationship.cpp, строка 105 · function

```
UE::FUsdRelationship::FUsdRelationship(const pxr::UsdRelationship & InUsdRelationship)
```

AST · строки 105–109

```
107 Объявляет — FScopedUnrealAllocs UnrealAllocs;
108 Записывает в Impl значение MakeUnique<Internal::FUsdRelationshipImpl>(InUsdRelationship)
```

<a id="sym-792113"></a>

## UE::FUsdRelationship::FUsdRelationship

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdRelationship.cpp, строка 111 · function

```
UE::FUsdRelationship::FUsdRelationship(pxr::UsdRelationship && InUsdRelationship)
```

AST · строки 111–115

```
113 Объявляет — FScopedUnrealAllocs UnrealAllocs;
114 Записывает в Impl значение MakeUnique<Internal::FUsdRelationshipImpl>(MoveTemp(InUsdRelationship))
```

<a id="sym-792114"></a>

## UE::FUsdRelationship::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdRelationship.cpp, строка 117 · function

```
FUsdRelationship & UE::FUsdRelationship::operator =(const pxr::UsdRelationship & InUsdRelationship)
```

Границы Ctags · строки 117–122

```
119 Объявляет — FScopedUnrealAllocs UnrealAllocs;
120 Записывает в Impl значение MakeUnique<Internal::FUsdRelationshipImpl>(InUsdRelationship)
121 Возвращает *this
```

<a id="sym-792115"></a>

## UE::FUsdRelationship::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdRelationship.cpp, строка 124 · function

```
FUsdRelationship & UE::FUsdRelationship::operator =(pxr::UsdRelationship && InUsdRelationship)
```

Границы Ctags · строки 124–129

```
126 Объявляет — FScopedUnrealAllocs UnrealAllocs;
127 Записывает в Impl значение MakeUnique<Internal::FUsdRelationshipImpl>(MoveTemp(InUsdRelationship))
128 Возвращает *this
```

<a id="sym-792116"></a>

## UE::FUsdRelationship::operator pxr::UsdRelationship&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdRelationship.cpp, строка 131 · function

```
UE::FUsdRelationship::operator pxr::UsdRelationship&()
```

Возвращает результат Impl->PxrUsdRelationship.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 131–134

```
133 Возвращает Impl->PxrUsdRelationship.Get()
```

<a id="sym-792117"></a>

## UE::FUsdRelationship::operator const pxr::UsdRelationship&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdRelationship.cpp, строка 136 · function

```
UE::FUsdRelationship::operator const pxr::UsdRelationship&() const
```

Возвращает результат Impl->PxrUsdRelationship.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 136–139

```
138 Возвращает Impl->PxrUsdRelationship.Get()
```

<a id="sym-792118"></a>

## UE::FUsdRelationship::operator pxr::UsdProperty&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdRelationship.cpp, строка 141 · function

```
UE::FUsdRelationship::operator pxr::UsdProperty&()
```

Возвращает результат Impl->PxrUsdRelationship.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 141–144

```
143 Возвращает Impl->PxrUsdRelationship.Get()
```

<a id="sym-792119"></a>

## UE::FUsdRelationship::operator const pxr::UsdProperty&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdRelationship.cpp, строка 146 · function

```
UE::FUsdRelationship::operator const pxr::UsdProperty&() const
```

Возвращает результат Impl->PxrUsdRelationship.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 146–149

```
148 Возвращает Impl->PxrUsdRelationship.Get()
```

<a id="sym-792120"></a>

## UE::FUsdRelationship::GetMetadata

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdRelationship.cpp, строка 152 · function

```
bool UE::FUsdRelationship::GetMetadata(const TCHAR * Key,UE::FVtValue & Value) const
```

AST · строки 152–159

```
154 Ветка препроцессора — #if USE_USD_SDK
155   Возвращает Impl->PxrUsdRelationship.Get().GetMetadata(pxr::TfToken{TCHAR_TO_UTF8(Key)}, &Value.GetUsdValue())
156   Ветка препроцессора — #else
157     Возвращает false
```

<a id="sym-792121"></a>

## UE::FUsdRelationship::HasMetadata

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdRelationship.cpp, строка 161 · function

```
bool UE::FUsdRelationship::HasMetadata(const TCHAR * Key) const
```

AST · строки 161–168

```
163 Ветка препроцессора — #if USE_USD_SDK
164   Возвращает Impl->PxrUsdRelationship.Get().HasMetadata(pxr::TfToken{TCHAR_TO_UTF8(Key)})
165   Ветка препроцессора — #else
166     Возвращает false
```

<a id="sym-792122"></a>

## UE::FUsdRelationship::SetMetadata

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdRelationship.cpp, строка 170 · function

```
bool UE::FUsdRelationship::SetMetadata(const TCHAR * Key,const UE::FVtValue & Value) const
```

AST · строки 170–177

```
172 Ветка препроцессора — #if USE_USD_SDK
173   Возвращает Impl->PxrUsdRelationship.Get().SetMetadata(pxr::TfToken{TCHAR_TO_UTF8(Key)}, Value.GetUsdValue())
174   Ветка препроцессора — #else
175     Возвращает false
```

<a id="sym-792123"></a>

## UE::FUsdRelationship::ClearMetadata

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdRelationship.cpp, строка 179 · function

```
bool UE::FUsdRelationship::ClearMetadata(const TCHAR * Key) const
```

AST · строки 179–186

```
181 Ветка препроцессора — #if USE_USD_SDK
182   Возвращает Impl->PxrUsdRelationship.Get().ClearMetadata(pxr::TfToken{TCHAR_TO_UTF8(Key)})
183   Ветка препроцессора — #else
184     Возвращает false
```

<a id="sym-792124"></a>

## UE::FUsdRelationship::SetTargets

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdRelationship.cpp, строка 188 · function

```
bool UE::FUsdRelationship::SetTargets(const TArray<UE::FSdfPath> & Targets) const
```

AST · строки 188–202

```
190 Ветка препроцессора — #if USE_USD_SDK
191   Объявляет — std::vector<pxr::SdfPath> UsdTargets;
192   Вызывает UsdTargets.reserve(Targets.Num())
193   Перебор — for (const UE::FSdfPath& UETarget : Targets)
195     Вызывает UsdTargets.push_back(pxr::SdfPath{UETarget})
198   Возвращает Impl->PxrUsdRelationship.Get().SetTargets(UsdTargets)
199   Ветка препроцессора — #else
200     Возвращает false
```

<a id="sym-792125"></a>

## UE::FUsdRelationship::ClearTargets

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdRelationship.cpp, строка 204 · function

```
bool UE::FUsdRelationship::ClearTargets(bool bRemoveSpec) const
```

AST · строки 204–211

```
206 Ветка препроцессора — #if USE_USD_SDK
207   Возвращает Impl->PxrUsdRelationship.Get().ClearTargets(bRemoveSpec)
208   Ветка препроцессора — #else
209     Возвращает false
```

<a id="sym-792126"></a>

## UE::FUsdRelationship::GetTargets

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdRelationship.cpp, строка 213 · function

```
bool UE::FUsdRelationship::GetTargets(TArray<UE::FSdfPath> & Targets) const
```

AST · строки 213–232

```
215 Вызывает Targets.Reset()
216 Ветка препроцессора — #if USE_USD_SDK
217   Объявляет — FScopedUsdAllocs Allocs;
219   Объявляет — pxr::SdfPathVector UsdTargets;
220   Если (Impl->PxrUsdRelationship.Get().GetTargets(&UsdTargets))
222     Объявляет — const uint32 NumTargets = UsdTargets.size();
223     Цикл — for (uint32 TargetIndex = 0; TargetIndex < NumTargets; ++TargetIndex)
225       Вызывает Targets.Add(UE::FSdfPath(UsdTargets[TargetIndex]))
227     Возвращает true
231 Возвращает false
```

<a id="sym-792127"></a>

## UE::Internal::FUsdResolveInfoImpl::FUsdResolveInfoImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdResolveInfo.cpp, строка 21 · prototype

```
UE::Internal::FUsdResolveInfoImpl::FUsdResolveInfoImpl()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-792128"></a>

## UE::Internal::FUsdResolveInfoImpl::FUsdResolveInfoImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdResolveInfo.cpp, строка 24 · function

```
UE::Internal::FUsdResolveInfoImpl::FUsdResolveInfoImpl(const pxr::UsdResolveInfo & InUsdResolveInfo)
```

AST · строки 24–27

```
25 Инициализирует — : PxrUsdResolveInfo(InUsdResolveInfo)
26 Пустое тело функции.
```

<a id="sym-792129"></a>

## UE::Internal::FUsdResolveInfoImpl::FUsdResolveInfoImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdResolveInfo.cpp, строка 29 · function

```
UE::Internal::FUsdResolveInfoImpl::FUsdResolveInfoImpl(pxr::UsdResolveInfo && InUsdResolveInfo)
```

AST · строки 29–32

```
30 Инициализирует — : PxrUsdResolveInfo(MoveTemp(InUsdResolveInfo))
31 Пустое тело функции.
```

<a id="sym-792130"></a>

## UE::FUsdResolveInfo::FUsdResolveInfo

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdResolveInfo.cpp, строка 42 · function

```
UE::FUsdResolveInfo::FUsdResolveInfo()
```

AST · строки 42–46

```
44 Объявляет — FScopedUnrealAllocs UnrealAllocs;
45 Записывает в Impl значение MakeUnique<Internal::FUsdResolveInfoImpl>()
```

<a id="sym-792131"></a>

## UE::FUsdResolveInfo::FUsdResolveInfo

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdResolveInfo.cpp, строка 48 · function

```
UE::FUsdResolveInfo::FUsdResolveInfo(const FUsdResolveInfo & Other)
```

AST · строки 48–54

```
50 Ветка препроцессора — #if USE_USD_SDK
51   Объявляет — FScopedUnrealAllocs UnrealAllocs;
52   Записывает в Impl значение MakeUnique<Internal::FUsdResolveInfoImpl>(Other.Impl->PxrUsdResolveInfo.Get())
```

<a id="sym-792132"></a>

## UE::FUsdResolveInfo::FUsdResolveInfo

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdResolveInfo.cpp, строка 56 · prototype

```
UE::FUsdResolveInfo::FUsdResolveInfo(FUsdResolveInfo && Other)
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-792133"></a>

## UE::FUsdResolveInfo::~FUsdResolveInfo

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdResolveInfo.cpp, строка 58 · function

```
UE::FUsdResolveInfo::~FUsdResolveInfo()
```

AST · строки 58–62

```
60 Объявляет — FScopedUnrealAllocs UnrealAllocs;
61 Вызывает Impl.Reset()
```

<a id="sym-792134"></a>

## UE::FUsdResolveInfo::FUsdResolveInfo

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdResolveInfo.cpp, строка 65 · function

```
UE::FUsdResolveInfo::FUsdResolveInfo(const pxr::UsdResolveInfo & InUsdResolveInfo)
```

AST · строки 65–69

```
67 Объявляет — FScopedUnrealAllocs UnrealAllocs;
68 Записывает в Impl значение MakeUnique<Internal::FUsdResolveInfoImpl>(InUsdResolveInfo)
```

<a id="sym-792135"></a>

## UE::FUsdResolveInfo::FUsdResolveInfo

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdResolveInfo.cpp, строка 71 · function

```
UE::FUsdResolveInfo::FUsdResolveInfo(pxr::UsdResolveInfo && InUsdResolveInfo)
```

AST · строки 71–75

```
73 Объявляет — FScopedUnrealAllocs UnrealAllocs;
74 Записывает в Impl значение MakeUnique<Internal::FUsdResolveInfoImpl>(MoveTemp(InUsdResolveInfo))
```

<a id="sym-792136"></a>

## UE::FUsdResolveInfo::operator pxr::UsdResolveInfo&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdResolveInfo.cpp, строка 77 · function

```
UE::FUsdResolveInfo::operator pxr::UsdResolveInfo&()
```

Возвращает результат Impl->PxrUsdResolveInfo.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 77–80

```
79 Возвращает Impl->PxrUsdResolveInfo.Get()
```

<a id="sym-792137"></a>

## UE::FUsdResolveInfo::operator const pxr::UsdResolveInfo&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdResolveInfo.cpp, строка 82 · function

```
UE::FUsdResolveInfo::operator const pxr::UsdResolveInfo&() const
```

Возвращает результат Impl->PxrUsdResolveInfo.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 82–85

```
84 Возвращает Impl->PxrUsdResolveInfo.Get()
```

<a id="sym-792138"></a>

## UE::FUsdResolveInfo::GetNode

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdResolveInfo.cpp, строка 88 · function

```
UE::FPcpNodeRef UE::FUsdResolveInfo::GetNode() const
```

AST · строки 88–96

```
90 Ветка препроцессора — #if USE_USD_SDK
91   Объявляет — FScopedUsdAllocs UsdAllocs;
92   Возвращает UE::FPcpNodeRef{Impl->PxrUsdResolveInfo.Get().GetNode()}
93   Ветка препроцессора — #else
94     Возвращает {}
```

<a id="sym-792139"></a>

## UE::Internal::FUsdSkelAnimQueryImpl::FUsdSkelAnimQueryImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelAnimQuery.cpp, строка 21 · function

```
UE::Internal::FUsdSkelAnimQueryImpl::FUsdSkelAnimQueryImpl()
```

Границы Ctags · строки 21–26

```
25 Пустое тело функции.
```

<a id="sym-792140"></a>

## UE::Internal::FUsdSkelAnimQueryImpl::FUsdSkelAnimQueryImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelAnimQuery.cpp, строка 29 · function

```
UE::Internal::FUsdSkelAnimQueryImpl::FUsdSkelAnimQueryImpl(const pxr::UsdSkelAnimQuery & InUsdSkelAnimQuery)
```

AST · строки 29–32

```
30 Инициализирует — : PxrUsdSkelAnimQuery(InUsdSkelAnimQuery)
31 Пустое тело функции.
```

<a id="sym-792141"></a>

## UE::Internal::FUsdSkelAnimQueryImpl::FUsdSkelAnimQueryImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelAnimQuery.cpp, строка 34 · function

```
UE::Internal::FUsdSkelAnimQueryImpl::FUsdSkelAnimQueryImpl(pxr::UsdSkelAnimQuery && InUsdSkelAnimQuery)
```

AST · строки 34–37

```
35 Инициализирует — : PxrUsdSkelAnimQuery(MoveTemp(InUsdSkelAnimQuery))
36 Пустое тело функции.
```

<a id="sym-792142"></a>

## UE::FUsdSkelAnimQuery::FUsdSkelAnimQuery

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelAnimQuery.cpp, строка 44 · function

```
UE::FUsdSkelAnimQuery::FUsdSkelAnimQuery()
```

AST · строки 44–48

```
46 Объявляет — FScopedUnrealAllocs UnrealAllocs;
47 Записывает в Impl значение MakeUnique<Internal::FUsdSkelAnimQueryImpl>()
```

<a id="sym-792143"></a>

## UE::FUsdSkelAnimQuery::FUsdSkelAnimQuery

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelAnimQuery.cpp, строка 50 · function

```
UE::FUsdSkelAnimQuery::FUsdSkelAnimQuery(const FUsdSkelAnimQuery & Other)
```

AST · строки 50–56

```
52 Ветка препроцессора — #if USE_USD_SDK
53   Объявляет — FScopedUnrealAllocs UnrealAllocs;
54   Записывает в Impl значение MakeUnique<Internal::FUsdSkelAnimQueryImpl>(Other.Impl->PxrUsdSkelAnimQuery.Get())
```

<a id="sym-792144"></a>

## UE::FUsdSkelAnimQuery::FUsdSkelAnimQuery

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelAnimQuery.cpp, строка 58 · function

```
UE::FUsdSkelAnimQuery::FUsdSkelAnimQuery(FUsdSkelAnimQuery && Other)
```

AST · строки 58–65

```
59 Инициализирует — : Impl(MakeUnique<Internal::FUsdSkelAnimQueryImpl>())
61 Если (this != &Other)
63   Записывает в Impl значение MoveTemp(Other.Impl)
```

<a id="sym-792145"></a>

## UE::FUsdSkelAnimQuery::~FUsdSkelAnimQuery

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelAnimQuery.cpp, строка 67 · function

```
UE::FUsdSkelAnimQuery::~FUsdSkelAnimQuery()
```

AST · строки 67–71

```
69 Объявляет — FScopedUnrealAllocs UnrealAllocs;
70 Вызывает Impl.Reset()
```

<a id="sym-792146"></a>

## UE::FUsdSkelAnimQuery::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelAnimQuery.cpp, строка 73 · function

```
FUsdSkelAnimQuery & UE::FUsdSkelAnimQuery::operator =(const FUsdSkelAnimQuery & Other)
```

Границы Ctags · строки 73–81

```
75 Ветка препроцессора — #if USE_USD_SDK
76   Объявляет — FScopedUnrealAllocs UnrealAllocs;
77   Записывает в Impl значение MakeUnique<Internal::FUsdSkelAnimQueryImpl>(Other.Impl->PxrUsdSkelAnimQuery.Get())
80 Возвращает *this
```

<a id="sym-792147"></a>

## UE::FUsdSkelAnimQuery::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelAnimQuery.cpp, строка 83 · function

```
FUsdSkelAnimQuery & UE::FUsdSkelAnimQuery::operator =(FUsdSkelAnimQuery && Other)
```

Границы Ctags · строки 83–92

```
85 Если (this != &Other)
87   Объявляет — FScopedUnrealAllocs UnrealAllocs;
88   Записывает в Impl значение MoveTemp(Other.Impl)
91 Возвращает *this
```

<a id="sym-792148"></a>

## UE::FUsdSkelAnimQuery::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelAnimQuery.cpp, строка 94 · function

```
UE::FUsdSkelAnimQuery::operator bool() const
```

Границы Ctags · строки 94–101

```
96 Ветка препроцессора — #if USE_USD_SDK
97   Возвращает static_cast<bool>(Impl->PxrUsdSkelAnimQuery.Get())
98   Ветка препроцессора — #else
99     Возвращает false
```

<a id="sym-792149"></a>

## UE::FUsdSkelAnimQuery::FUsdSkelAnimQuery

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelAnimQuery.cpp, строка 104 · function

```
UE::FUsdSkelAnimQuery::FUsdSkelAnimQuery(const pxr::UsdSkelAnimQuery & InUsdSkelAnimQuery)
```

AST · строки 104–108

```
106 Объявляет — FScopedUnrealAllocs UnrealAllocs;
107 Записывает в Impl значение MakeUnique<Internal::FUsdSkelAnimQueryImpl>(InUsdSkelAnimQuery)
```

<a id="sym-792150"></a>

## UE::FUsdSkelAnimQuery::FUsdSkelAnimQuery

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelAnimQuery.cpp, строка 110 · function

```
UE::FUsdSkelAnimQuery::FUsdSkelAnimQuery(pxr::UsdSkelAnimQuery && InUsdSkelAnimQuery)
```

AST · строки 110–114

```
112 Объявляет — FScopedUnrealAllocs UnrealAllocs;
113 Записывает в Impl значение MakeUnique<Internal::FUsdSkelAnimQueryImpl>(MoveTemp(InUsdSkelAnimQuery))
```

<a id="sym-792151"></a>

## UE::FUsdSkelAnimQuery::operator pxr::UsdSkelAnimQuery&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelAnimQuery.cpp, строка 116 · function

```
UE::FUsdSkelAnimQuery::operator pxr::UsdSkelAnimQuery&()
```

Возвращает результат Impl->PxrUsdSkelAnimQuery.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 116–119

```
118 Возвращает Impl->PxrUsdSkelAnimQuery.Get()
```

<a id="sym-792152"></a>

## UE::FUsdSkelAnimQuery::operator const pxr::UsdSkelAnimQuery&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelAnimQuery.cpp, строка 121 · function

```
UE::FUsdSkelAnimQuery::operator const pxr::UsdSkelAnimQuery&() const
```

Возвращает результат Impl->PxrUsdSkelAnimQuery.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 121–124

```
123 Возвращает Impl->PxrUsdSkelAnimQuery.Get()
```

<a id="sym-792153"></a>

## UE::FUsdSkelAnimQuery::IsValid

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelAnimQuery.cpp, строка 127 · function

```
bool UE::FUsdSkelAnimQuery::IsValid() const
```

AST · строки 127–134

```
129 Ветка препроцессора — #if USE_USD_SDK
130   Возвращает Impl->PxrUsdSkelAnimQuery.Get().IsValid()
131   Ветка препроцессора — #else
132     Возвращает false
```

<a id="sym-792154"></a>

## UE::FUsdSkelAnimQuery::GetPrim

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelAnimQuery.cpp, строка 136 · function

```
FUsdPrim UE::FUsdSkelAnimQuery::GetPrim() const
```

AST · строки 136–144

```
138 Ветка препроцессора — #if USE_USD_SDK
139   Объявляет — FScopedUsdAllocs Allocs;
140   Возвращает FUsdPrim{Impl->PxrUsdSkelAnimQuery.Get().GetPrim()}
141   Ветка препроцессора — #else
142     Возвращает {}
```

<a id="sym-792155"></a>

## UE::FUsdSkelAnimQuery::ComputeBlendShapeWeights

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelAnimQuery.cpp, строка 146 · function

```
bool UE::FUsdSkelAnimQuery::ComputeBlendShapeWeights(TArray<float> & Weights,TOptional<double> TimeCode) const
```

AST · строки 146–165

```
148 Объявляет — bool bResult = false;
150 Ветка препроцессора — #if USE_USD_SDK
151   Объявляет — pxr::UsdTimeCode UsdTimeCode = TimeCode.IsSet() ? TimeCode.GetValue() : pxr::UsdTimeCode::Default();
153   Объявляет — TUsdStore<pxr::VtArray<float>> UsdWeights;
154   Записывает в bResult значение Impl->PxrUsdSkelAnimQuery.Get().ComputeBlendShapeWeights(&UsdWeights.Get(), UsdTimeCode)
155   Если (!bResult)
157     Возвращает bResult
160   Вызывает Weights.SetNumUninitialized(UsdWeights.Get().size())
161   Вызывает FMemory::Memcpy(Weights.GetData(), UsdWeights.Get().cdata(), UsdWeights.Get().size() * sizeof(float))
164 Возвращает bResult
```

<a id="sym-792156"></a>

## UE::FUsdSkelAnimQuery::GetJointTransformTimeSamples

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelAnimQuery.cpp, строка 167 · function

```
bool UE::FUsdSkelAnimQuery::GetJointTransformTimeSamples(TArray<double> & TimeCodes) const
```

AST · строки 167–184

```
169 Объявляет — bool bResult = false;
171 Ветка препроцессора — #if USE_USD_SDK
172   Объявляет — TUsdStore<std::vector<double>> UsdTimes;
173   Записывает в bResult значение Impl->PxrUsdSkelAnimQuery.Get().GetJointTransformTimeSamples(&UsdTimes.Get())
174   Если (!bResult)
176     Возвращает bResult
179   Вызывает TimeCodes.SetNumUninitialized(UsdTimes.Get().size())
180   Вызывает FMemory::Memcpy(TimeCodes.GetData(), UsdTimes.Get().data(), UsdTimes.Get().size() * sizeof(double))
183 Возвращает bResult
```

<a id="sym-792157"></a>

## UE::FUsdSkelAnimQuery::GetBlendShapeWeightTimeSamples

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelAnimQuery.cpp, строка 186 · function

```
bool UE::FUsdSkelAnimQuery::GetBlendShapeWeightTimeSamples(TArray<double> & TimeCodes) const
```

AST · строки 186–203

```
188 Объявляет — bool bResult = false;
190 Ветка препроцессора — #if USE_USD_SDK
191   Объявляет — TUsdStore<std::vector<double>> UsdTimes;
192   Записывает в bResult значение Impl->PxrUsdSkelAnimQuery.Get().GetBlendShapeWeightTimeSamples(&UsdTimes.Get())
193   Если (!bResult)
195     Возвращает bResult
198   Вызывает TimeCodes.SetNumUninitialized(UsdTimes.Get().size())
199   Вызывает FMemory::Memcpy(TimeCodes.GetData(), UsdTimes.Get().data(), UsdTimes.Get().size() * sizeof(double))
202 Возвращает bResult
```

<a id="sym-792158"></a>

## UE::FUsdSkelAnimQuery::GetJointOrder

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelAnimQuery.cpp, строка 205 · function

```
TArray<FString> UE::FUsdSkelAnimQuery::GetJointOrder() const
```

AST · строки 205–220

```
207 Объявляет — TArray<FString> Result;
209 Ветка препроцессора — #if USE_USD_SDK
210   Объявляет — TUsdStore<pxr::VtArray<pxr::TfToken>> UsdJointOrder = Impl->PxrUsdSkelAnimQuery.Get().GetJointOrder();
211   Вызывает Result.Reserve(UsdJointOrder.Get().size())
213   Перебор — for (const pxr::TfToken& UsdToken : UsdJointOrder.Get())
215     Вызывает Result.Add(UTF8_TO_TCHAR(UsdToken.GetString().c_str()))
219 Возвращает Result
```

<a id="sym-792159"></a>

## UE::FUsdSkelAnimQuery::GetBlendShapeOrder

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelAnimQuery.cpp, строка 222 · function

```
TArray<FString> UE::FUsdSkelAnimQuery::GetBlendShapeOrder() const
```

AST · строки 222–237

```
224 Объявляет — TArray<FString> Result;
226 Ветка препроцессора — #if USE_USD_SDK
227   Объявляет — TUsdStore<pxr::VtArray<pxr::TfToken>> UsdJointOrder = Impl->PxrUsdSkelAnimQuery.Get().GetBlendShapeOrder();
228   Вызывает Result.Reserve(UsdJointOrder.Get().size())
230   Перебор — for (const pxr::TfToken& UsdToken : UsdJointOrder.Get())
232     Вызывает Result.Add(UTF8_TO_TCHAR(UsdToken.GetString().c_str()))
236 Возвращает Result
```

<a id="sym-792160"></a>

## UE::Internal::FUsdSkelBindingImpl::FUsdSkelBindingImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBinding.cpp, строка 23 · function

```
UE::Internal::FUsdSkelBindingImpl::FUsdSkelBindingImpl()
```

Границы Ctags · строки 23–28

```
27 Пустое тело функции.
```

<a id="sym-792161"></a>

## UE::Internal::FUsdSkelBindingImpl::FUsdSkelBindingImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBinding.cpp, строка 31 · function

```
UE::Internal::FUsdSkelBindingImpl::FUsdSkelBindingImpl(const pxr::UsdSkelBinding & InUsdSkelBinding)
```

AST · строки 31–34

```
32 Инициализирует — : PxrUsdSkelBinding(InUsdSkelBinding)
33 Пустое тело функции.
```

<a id="sym-792162"></a>

## UE::Internal::FUsdSkelBindingImpl::FUsdSkelBindingImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBinding.cpp, строка 36 · function

```
UE::Internal::FUsdSkelBindingImpl::FUsdSkelBindingImpl(pxr::UsdSkelBinding && InUsdSkelBinding)
```

AST · строки 36–39

```
37 Инициализирует — : PxrUsdSkelBinding(MoveTemp(InUsdSkelBinding))
38 Пустое тело функции.
```

<a id="sym-792163"></a>

## UE::FUsdSkelBinding::FUsdSkelBinding

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBinding.cpp, строка 46 · function

```
UE::FUsdSkelBinding::FUsdSkelBinding()
```

AST · строки 46–50

```
48 Объявляет — FScopedUnrealAllocs UnrealAllocs;
49 Записывает в Impl значение MakeUnique<Internal::FUsdSkelBindingImpl>()
```

<a id="sym-792164"></a>

## UE::FUsdSkelBinding::FUsdSkelBinding

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBinding.cpp, строка 52 · function

```
UE::FUsdSkelBinding::FUsdSkelBinding(const FUsdSkelBinding & Other)
```

AST · строки 52–58

```
54 Ветка препроцессора — #if USE_USD_SDK
55   Объявляет — FScopedUnrealAllocs UnrealAllocs;
56   Записывает в Impl значение MakeUnique<Internal::FUsdSkelBindingImpl>(Other.Impl->PxrUsdSkelBinding.Get())
```

<a id="sym-792165"></a>

## UE::FUsdSkelBinding::FUsdSkelBinding

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBinding.cpp, строка 60 · function

```
UE::FUsdSkelBinding::FUsdSkelBinding(FUsdSkelBinding && Other)
```

AST · строки 60–67

```
61 Инициализирует — : Impl(MakeUnique<Internal::FUsdSkelBindingImpl>())
63 Если (this != &Other)
65   Записывает в Impl значение MoveTemp(Other.Impl)
```

<a id="sym-792166"></a>

## UE::FUsdSkelBinding::~FUsdSkelBinding

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBinding.cpp, строка 69 · function

```
UE::FUsdSkelBinding::~FUsdSkelBinding()
```

AST · строки 69–73

```
71 Объявляет — FScopedUnrealAllocs UnrealAllocs;
72 Вызывает Impl.Reset()
```

<a id="sym-792167"></a>

## UE::FUsdSkelBinding::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBinding.cpp, строка 75 · function

```
FUsdSkelBinding & UE::FUsdSkelBinding::operator =(const FUsdSkelBinding & Other)
```

Границы Ctags · строки 75–83

```
77 Ветка препроцессора — #if USE_USD_SDK
78   Объявляет — FScopedUnrealAllocs UnrealAllocs;
79   Записывает в Impl значение MakeUnique<Internal::FUsdSkelBindingImpl>(Other.Impl->PxrUsdSkelBinding.Get())
82 Возвращает *this
```

<a id="sym-792168"></a>

## UE::FUsdSkelBinding::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBinding.cpp, строка 85 · function

```
FUsdSkelBinding & UE::FUsdSkelBinding::operator =(FUsdSkelBinding && Other)
```

Границы Ctags · строки 85–94

```
87 Если (this != &Other)
89   Объявляет — FScopedUnrealAllocs UnrealAllocs;
90   Записывает в Impl значение MoveTemp(Other.Impl)
93 Возвращает *this
```

<a id="sym-792169"></a>

## UE::FUsdSkelBinding::FUsdSkelBinding

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBinding.cpp, строка 97 · function

```
UE::FUsdSkelBinding::FUsdSkelBinding(const pxr::UsdSkelBinding & InUsdSkelBinding)
```

AST · строки 97–101

```
99 Объявляет — FScopedUnrealAllocs UnrealAllocs;
100 Записывает в Impl значение MakeUnique<Internal::FUsdSkelBindingImpl>(InUsdSkelBinding)
```

<a id="sym-792170"></a>

## UE::FUsdSkelBinding::FUsdSkelBinding

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBinding.cpp, строка 103 · function

```
UE::FUsdSkelBinding::FUsdSkelBinding(pxr::UsdSkelBinding && InUsdSkelBinding)
```

AST · строки 103–107

```
105 Объявляет — FScopedUnrealAllocs UnrealAllocs;
106 Записывает в Impl значение MakeUnique<Internal::FUsdSkelBindingImpl>(MoveTemp(InUsdSkelBinding))
```

<a id="sym-792171"></a>

## UE::FUsdSkelBinding::operator pxr::UsdSkelBinding&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBinding.cpp, строка 109 · function

```
UE::FUsdSkelBinding::operator pxr::UsdSkelBinding&()
```

Возвращает результат Impl->PxrUsdSkelBinding.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 109–112

```
111 Возвращает Impl->PxrUsdSkelBinding.Get()
```

<a id="sym-792172"></a>

## UE::FUsdSkelBinding::operator const pxr::UsdSkelBinding&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBinding.cpp, строка 114 · function

```
UE::FUsdSkelBinding::operator const pxr::UsdSkelBinding&() const
```

Возвращает результат Impl->PxrUsdSkelBinding.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 114–117

```
116 Возвращает Impl->PxrUsdSkelBinding.Get()
```

<a id="sym-792173"></a>

## UE::FUsdSkelBinding::GetSkeleton

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBinding.cpp, строка 120 · function

```
FUsdPrim UE::FUsdSkelBinding::GetSkeleton() const
```

AST · строки 120–128

```
122 Ветка препроцессора — #if USE_USD_SDK
123   Объявляет — FScopedUsdAllocs Allocs;
124   Возвращает FUsdPrim{Impl->PxrUsdSkelBinding.Get().GetSkeleton().GetPrim()}
125   Ветка препроцессора — #else
126     Возвращает {}
```

<a id="sym-792174"></a>

## UE::FUsdSkelBinding::GetSkinningTargets

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBinding.cpp, строка 130 · function

```
TArray<FUsdSkelSkinningQuery> UE::FUsdSkelBinding::GetSkinningTargets() const
```

AST · строки 130–148

```
132 Ветка препроцессора — #if USE_USD_SDK
133   Объявляет — TArray<FUsdSkelSkinningQuery> Result;
135   Объявляет — FScopedUsdAllocs Allocs;
136   Объявляет — pxr::VtArray<pxr::UsdSkelSkinningQuery> UsdQueries = Impl->PxrUsdSkelBinding.Get().GetSkinningTargets();
138   Вызывает Result.Reserve(UsdQueries.size())
139   Перебор — for (const pxr::UsdSkelSkinningQuery& UsdQuery : UsdQueries)
141     Вызывает Result.Add(FUsdSkelSkinningQuery{UsdQuery})
144   Возвращает Result
145   Ветка препроцессора — #else
146     Возвращает {}
```

<a id="sym-792175"></a>

## UE::Internal::FUsdSkelBlendShapeImpl::FUsdSkelBlendShapeImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShape.cpp, строка 23 · function

```
UE::Internal::FUsdSkelBlendShapeImpl::FUsdSkelBlendShapeImpl()
```

Границы Ctags · строки 23–28

```
27 Пустое тело функции.
```

<a id="sym-792176"></a>

## UE::Internal::FUsdSkelBlendShapeImpl::FUsdSkelBlendShapeImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShape.cpp, строка 30 · function

```
UE::Internal::FUsdSkelBlendShapeImpl::FUsdSkelBlendShapeImpl(const UE::FUsdPrim & Prim)
```

Границы Ctags · строки 30–35

```
34 Пустое тело функции.
```

<a id="sym-792177"></a>

## UE::Internal::FUsdSkelBlendShapeImpl::FUsdSkelBlendShapeImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShape.cpp, строка 38 · function

```
UE::Internal::FUsdSkelBlendShapeImpl::FUsdSkelBlendShapeImpl(const pxr::UsdSkelBlendShape & InUsdSkelBlendShape)
```

AST · строки 38–41

```
39 Инициализирует — : PxrUsdSkelBlendShape(InUsdSkelBlendShape)
40 Пустое тело функции.
```

<a id="sym-792178"></a>

## UE::Internal::FUsdSkelBlendShapeImpl::FUsdSkelBlendShapeImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShape.cpp, строка 43 · function

```
UE::Internal::FUsdSkelBlendShapeImpl::FUsdSkelBlendShapeImpl(pxr::UsdSkelBlendShape && InUsdSkelBlendShape)
```

AST · строки 43–46

```
44 Инициализирует — : PxrUsdSkelBlendShape(MoveTemp(InUsdSkelBlendShape))
45 Пустое тело функции.
```

<a id="sym-792179"></a>

## UE::FUsdSkelBlendShape::FUsdSkelBlendShape

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShape.cpp, строка 53 · function

```
UE::FUsdSkelBlendShape::FUsdSkelBlendShape()
```

AST · строки 53–58

```
54 Инициализирует — : FUsdTyped()
56 Объявляет — FScopedUnrealAllocs UnrealAllocs;
57 Записывает в Impl значение MakeUnique<Internal::FUsdSkelBlendShapeImpl>()
```

<a id="sym-792180"></a>

## UE::FUsdSkelBlendShape::FUsdSkelBlendShape

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShape.cpp, строка 60 · function

```
UE::FUsdSkelBlendShape::FUsdSkelBlendShape(const UE::FUsdPrim & Prim)
```

AST · строки 60–65

```
61 Инициализирует — : FUsdTyped(Prim)
63 Объявляет — FScopedUnrealAllocs UnrealAllocs;
64 Записывает в Impl значение MakeUnique<Internal::FUsdSkelBlendShapeImpl>(Prim)
```

<a id="sym-792181"></a>

## UE::FUsdSkelBlendShape::FUsdSkelBlendShape

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShape.cpp, строка 67 · function

```
UE::FUsdSkelBlendShape::FUsdSkelBlendShape(const FUsdSkelBlendShape & Other)
```

AST · строки 67–74

```
68 Инициализирует — : FUsdTyped(Other)
70 Ветка препроцессора — #if USE_USD_SDK
71   Объявляет — FScopedUnrealAllocs UnrealAllocs;
72   Записывает в Impl значение MakeUnique<Internal::FUsdSkelBlendShapeImpl>(Other.Impl->PxrUsdSkelBlendShape.Get())
```

<a id="sym-792182"></a>

## UE::FUsdSkelBlendShape::FUsdSkelBlendShape

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShape.cpp, строка 76 · function

```
UE::FUsdSkelBlendShape::FUsdSkelBlendShape(FUsdSkelBlendShape && Other)
```

AST · строки 76–84

```
77 Инициализирует — : FUsdTyped(Other) , Impl(MakeUnique<Internal::FUsdSkelBlendShapeImpl>())
80 Если (this != &Other)
82   Записывает в Impl значение MoveTemp(Other.Impl)
```

<a id="sym-792183"></a>

## UE::FUsdSkelBlendShape::~FUsdSkelBlendShape

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShape.cpp, строка 86 · function

```
UE::FUsdSkelBlendShape::~FUsdSkelBlendShape()
```

AST · строки 86–90

```
88 Объявляет — FScopedUnrealAllocs UnrealAllocs;
89 Вызывает Impl.Reset()
```

<a id="sym-792184"></a>

## UE::FUsdSkelBlendShape::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShape.cpp, строка 92 · function

```
FUsdSkelBlendShape & UE::FUsdSkelBlendShape::operator =(const FUsdSkelBlendShape & Other)
```

Границы Ctags · строки 92–102

```
94 Вызывает FUsdTyped::operator=(Other)
96 Ветка препроцессора — #if USE_USD_SDK
97   Объявляет — FScopedUnrealAllocs UnrealAllocs;
98   Записывает в Impl значение MakeUnique<Internal::FUsdSkelBlendShapeImpl>(Other.Impl->PxrUsdSkelBlendShape.Get())
101 Возвращает *this
```

<a id="sym-792185"></a>

## UE::FUsdSkelBlendShape::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShape.cpp, строка 104 · function

```
FUsdSkelBlendShape & UE::FUsdSkelBlendShape::operator =(FUsdSkelBlendShape && Other)
```

Границы Ctags · строки 104–118

```
106 Если (this != &Other)
111   Вызывает FUsdTyped::operator=(MoveTemp(Other))
113   Объявляет — FScopedUnrealAllocs UnrealAllocs;
114   Записывает в Impl значение MoveTemp(Other.Impl)
117 Возвращает *this
```

<a id="sym-792186"></a>

## UE::FUsdSkelBlendShape::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShape.cpp, строка 120 · function

```
UE::FUsdSkelBlendShape::operator bool() const
```

Границы Ctags · строки 120–127

```
122 Ветка препроцессора — #if USE_USD_SDK
123   Возвращает static_cast<bool>(Impl->PxrUsdSkelBlendShape.Get())
124   Ветка препроцессора — #else
125     Возвращает false
```

<a id="sym-792187"></a>

## UE::FUsdSkelBlendShape::FUsdSkelBlendShape

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShape.cpp, строка 130 · function

```
UE::FUsdSkelBlendShape::FUsdSkelBlendShape(const pxr::UsdSkelBlendShape & InUsdSkelBlendShape)
```

AST · строки 130–135

```
131 Инициализирует — : FUsdTyped(InUsdSkelBlendShape)
133 Объявляет — FScopedUnrealAllocs UnrealAllocs;
134 Записывает в Impl значение MakeUnique<Internal::FUsdSkelBlendShapeImpl>(InUsdSkelBlendShape)
```

<a id="sym-792188"></a>

## UE::FUsdSkelBlendShape::FUsdSkelBlendShape

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShape.cpp, строка 137 · function

```
UE::FUsdSkelBlendShape::FUsdSkelBlendShape(pxr::UsdSkelBlendShape && InUsdSkelBlendShape)
```

AST · строки 137–142

```
138 Инициализирует — : FUsdTyped(MoveTemp(InUsdSkelBlendShape))
140 Объявляет — FScopedUnrealAllocs UnrealAllocs;
141 Записывает в Impl значение MakeUnique<Internal::FUsdSkelBlendShapeImpl>(MoveTemp(InUsdSkelBlendShape))
```

<a id="sym-792189"></a>

## UE::FUsdSkelBlendShape::operator pxr::UsdSkelBlendShape&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShape.cpp, строка 144 · function

```
UE::FUsdSkelBlendShape::operator pxr::UsdSkelBlendShape&()
```

Возвращает результат Impl->PxrUsdSkelBlendShape.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 144–147

```
146 Возвращает Impl->PxrUsdSkelBlendShape.Get()
```

<a id="sym-792190"></a>

## UE::FUsdSkelBlendShape::operator const pxr::UsdSkelBlendShape&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShape.cpp, строка 149 · function

```
UE::FUsdSkelBlendShape::operator const pxr::UsdSkelBlendShape&() const
```

Возвращает результат Impl->PxrUsdSkelBlendShape.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 149–152

```
151 Возвращает Impl->PxrUsdSkelBlendShape.Get()
```

<a id="sym-792191"></a>

## UE::FUsdSkelBlendShape::GetInbetween

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShape.cpp, строка 155 · function

```
FUsdSkelInbetweenShape UE::FUsdSkelBlendShape::GetInbetween(const FString & Name) const
```

AST · строки 155–165

```
157 Ветка препроцессора — #if USE_USD_SDK
158   Объявляет — FScopedUsdAllocs Allocs;
160   Объявляет — pxr::TfToken TokenName{TCHAR_TO_UTF8(*Name)};
161   Возвращает UE::FUsdSkelInbetweenShape{Impl->PxrUsdSkelBlendShape.Get().GetInbetween(TokenName)}
162   Ветка препроцессора — #else
163     Возвращает {}
```

<a id="sym-792192"></a>

## UE::FUsdSkelBlendShape::GetInbetweens

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShape.cpp, строка 167 · function

```
TArray<FUsdSkelInbetweenShape> UE::FUsdSkelBlendShape::GetInbetweens() const
```

AST · строки 167–183

```
169 Объявляет — TArray<FUsdSkelInbetweenShape> Result;
171 Ветка препроцессора — #if USE_USD_SDK
172   Объявляет — FScopedUsdAllocs Allocs;
174   Объявляет — std::vector<pxr::UsdSkelInbetweenShape> UsdInbetweens = Impl->PxrUsdSkelBlendShape.Get().GetInbetweens();
175   Вызывает Result.Reserve(UsdInbetweens.size())
176   Перебор — for (const pxr::UsdSkelInbetweenShape& UsdInbetween : UsdInbetweens)
178     Вызывает Result.Add(UE::FUsdSkelInbetweenShape{UsdInbetween})
182 Возвращает Result
```

<a id="sym-792193"></a>

## UE::Internal::FUsdSkelBlendShapeQueryImpl::FUsdSkelBlendShapeQueryImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShapeQuery.cpp, строка 24 · function

```
UE::Internal::FUsdSkelBlendShapeQueryImpl::FUsdSkelBlendShapeQueryImpl()
```

Границы Ctags · строки 24–29

```
28 Пустое тело функции.
```

<a id="sym-792194"></a>

## UE::Internal::FUsdSkelBlendShapeQueryImpl::FUsdSkelBlendShapeQueryImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShapeQuery.cpp, строка 31 · function

```
UE::Internal::FUsdSkelBlendShapeQueryImpl::FUsdSkelBlendShapeQueryImpl(const UE::FUsdPrim & SkelBindingAPIPrim)
```

Границы Ctags · строки 31–36

```
35 Пустое тело функции.
```

<a id="sym-792195"></a>

## UE::Internal::FUsdSkelBlendShapeQueryImpl::FUsdSkelBlendShapeQueryImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShapeQuery.cpp, строка 39 · function

```
UE::Internal::FUsdSkelBlendShapeQueryImpl::FUsdSkelBlendShapeQueryImpl(const pxr::UsdSkelBlendShapeQuery & InUsdSkelBlendShapeQuery)
```

AST · строки 39–42

```
40 Инициализирует — : PxrUsdSkelBlendShapeQuery(InUsdSkelBlendShapeQuery)
41 Пустое тело функции.
```

<a id="sym-792196"></a>

## UE::Internal::FUsdSkelBlendShapeQueryImpl::FUsdSkelBlendShapeQueryImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShapeQuery.cpp, строка 44 · function

```
UE::Internal::FUsdSkelBlendShapeQueryImpl::FUsdSkelBlendShapeQueryImpl(pxr::UsdSkelBlendShapeQuery && InUsdSkelBlendShapeQuery)
```

AST · строки 44–47

```
45 Инициализирует — : PxrUsdSkelBlendShapeQuery(MoveTemp(InUsdSkelBlendShapeQuery))
46 Пустое тело функции.
```

<a id="sym-792197"></a>

## UE::FUsdSkelBlendShapeQuery::FUsdSkelBlendShapeQuery

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShapeQuery.cpp, строка 54 · function

```
UE::FUsdSkelBlendShapeQuery::FUsdSkelBlendShapeQuery()
```

AST · строки 54–58

```
56 Объявляет — FScopedUnrealAllocs UnrealAllocs;
57 Записывает в Impl значение MakeUnique<Internal::FUsdSkelBlendShapeQueryImpl>()
```

<a id="sym-792198"></a>

## UE::FUsdSkelBlendShapeQuery::FUsdSkelBlendShapeQuery

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShapeQuery.cpp, строка 60 · function

```
UE::FUsdSkelBlendShapeQuery::FUsdSkelBlendShapeQuery(const UE::FUsdPrim & SkelBindingAPIPrim)
```

AST · строки 60–64

```
62 Объявляет — FScopedUnrealAllocs UnrealAllocs;
63 Записывает в Impl значение MakeUnique<Internal::FUsdSkelBlendShapeQueryImpl>(SkelBindingAPIPrim)
```

<a id="sym-792199"></a>

## UE::FUsdSkelBlendShapeQuery::FUsdSkelBlendShapeQuery

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShapeQuery.cpp, строка 66 · function

```
UE::FUsdSkelBlendShapeQuery::FUsdSkelBlendShapeQuery(const FUsdSkelBlendShapeQuery & Other)
```

AST · строки 66–72

```
68 Ветка препроцессора — #if USE_USD_SDK
69   Объявляет — FScopedUnrealAllocs UnrealAllocs;
70   Записывает в Impl значение MakeUnique<Internal::FUsdSkelBlendShapeQueryImpl>(Other.Impl->PxrUsdSkelBlendShapeQuery.Get())
```

<a id="sym-792200"></a>

## UE::FUsdSkelBlendShapeQuery::FUsdSkelBlendShapeQuery

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShapeQuery.cpp, строка 74 · function

```
UE::FUsdSkelBlendShapeQuery::FUsdSkelBlendShapeQuery(FUsdSkelBlendShapeQuery && Other)
```

AST · строки 74–81

```
75 Инициализирует — : Impl(MakeUnique<Internal::FUsdSkelBlendShapeQueryImpl>())
77 Если (this != &Other)
79   Записывает в Impl значение MoveTemp(Other.Impl)
```

<a id="sym-792201"></a>

## UE::FUsdSkelBlendShapeQuery::~FUsdSkelBlendShapeQuery

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShapeQuery.cpp, строка 83 · function

```
UE::FUsdSkelBlendShapeQuery::~FUsdSkelBlendShapeQuery()
```

AST · строки 83–87

```
85 Объявляет — FScopedUnrealAllocs UnrealAllocs;
86 Вызывает Impl.Reset()
```

<a id="sym-792202"></a>

## UE::FUsdSkelBlendShapeQuery::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShapeQuery.cpp, строка 89 · function

```
FUsdSkelBlendShapeQuery & UE::FUsdSkelBlendShapeQuery::operator =(const FUsdSkelBlendShapeQuery & Other)
```

Границы Ctags · строки 89–97

```
91 Ветка препроцессора — #if USE_USD_SDK
92   Объявляет — FScopedUnrealAllocs UnrealAllocs;
93   Записывает в Impl значение MakeUnique<Internal::FUsdSkelBlendShapeQueryImpl>(Other.Impl->PxrUsdSkelBlendShapeQuery.Get())
96 Возвращает *this
```

<a id="sym-792203"></a>

## UE::FUsdSkelBlendShapeQuery::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShapeQuery.cpp, строка 99 · function

```
FUsdSkelBlendShapeQuery & UE::FUsdSkelBlendShapeQuery::operator =(FUsdSkelBlendShapeQuery && Other)
```

Границы Ctags · строки 99–108

```
101 Если (this != &Other)
103   Объявляет — FScopedUnrealAllocs UnrealAllocs;
104   Записывает в Impl значение MoveTemp(Other.Impl)
107 Возвращает *this
```

<a id="sym-792204"></a>

## UE::FUsdSkelBlendShapeQuery::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShapeQuery.cpp, строка 110 · function

```
UE::FUsdSkelBlendShapeQuery::operator bool() const
```

Границы Ctags · строки 110–117

```
112 Ветка препроцессора — #if USE_USD_SDK
113   Возвращает static_cast<bool>(Impl->PxrUsdSkelBlendShapeQuery.Get())
114   Ветка препроцессора — #else
115     Возвращает false
```

<a id="sym-792205"></a>

## UE::FUsdSkelBlendShapeQuery::FUsdSkelBlendShapeQuery

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShapeQuery.cpp, строка 120 · function

```
UE::FUsdSkelBlendShapeQuery::FUsdSkelBlendShapeQuery(const pxr::UsdSkelBlendShapeQuery & InUsdSkelBlendShapeQuery)
```

AST · строки 120–124

```
122 Объявляет — FScopedUnrealAllocs UnrealAllocs;
123 Записывает в Impl значение MakeUnique<Internal::FUsdSkelBlendShapeQueryImpl>(InUsdSkelBlendShapeQuery)
```

<a id="sym-792206"></a>

## UE::FUsdSkelBlendShapeQuery::FUsdSkelBlendShapeQuery

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShapeQuery.cpp, строка 126 · function

```
UE::FUsdSkelBlendShapeQuery::FUsdSkelBlendShapeQuery(pxr::UsdSkelBlendShapeQuery && InUsdSkelBlendShapeQuery)
```

AST · строки 126–130

```
128 Объявляет — FScopedUnrealAllocs UnrealAllocs;
129 Записывает в Impl значение MakeUnique<Internal::FUsdSkelBlendShapeQueryImpl>(MoveTemp(InUsdSkelBlendShapeQuery))
```

<a id="sym-792207"></a>

## UE::FUsdSkelBlendShapeQuery::operator pxr::UsdSkelBlendShapeQuery&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShapeQuery.cpp, строка 132 · function

```
UE::FUsdSkelBlendShapeQuery::operator pxr::UsdSkelBlendShapeQuery&()
```

Возвращает результат Impl->PxrUsdSkelBlendShapeQuery.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 132–135

```
134 Возвращает Impl->PxrUsdSkelBlendShapeQuery.Get()
```

<a id="sym-792208"></a>

## UE::FUsdSkelBlendShapeQuery::operator const pxr::UsdSkelBlendShapeQuery&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShapeQuery.cpp, строка 137 · function

```
UE::FUsdSkelBlendShapeQuery::operator const pxr::UsdSkelBlendShapeQuery&() const
```

Возвращает результат Impl->PxrUsdSkelBlendShapeQuery.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 137–140

```
139 Возвращает Impl->PxrUsdSkelBlendShapeQuery.Get()
```

<a id="sym-792209"></a>

## UE::FUsdSkelBlendShapeQuery::IsValid

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShapeQuery.cpp, строка 143 · function

```
bool UE::FUsdSkelBlendShapeQuery::IsValid() const
```

AST · строки 143–150

```
145 Ветка препроцессора — #if USE_USD_SDK
146   Возвращает Impl->PxrUsdSkelBlendShapeQuery.Get().IsValid()
147   Ветка препроцессора — #else
148     Возвращает false
```

<a id="sym-792210"></a>

## UE::FUsdSkelBlendShapeQuery::GetPrim

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShapeQuery.cpp, строка 152 · function

```
FUsdPrim UE::FUsdSkelBlendShapeQuery::GetPrim() const
```

AST · строки 152–160

```
154 Ветка препроцессора — #if USE_USD_SDK
155   Объявляет — FScopedUsdAllocs Allocs;
156   Возвращает FUsdPrim{Impl->PxrUsdSkelBlendShapeQuery.Get().GetPrim()}
157   Ветка препроцессора — #else
158     Возвращает {}
```

<a id="sym-792211"></a>

## UE::FUsdSkelBlendShapeQuery::GetNumBlendShapes

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShapeQuery.cpp, строка 162 · function

```
size_t UE::FUsdSkelBlendShapeQuery::GetNumBlendShapes() const
```

AST · строки 162–170

```
164 Ветка препроцессора — #if USE_USD_SDK
165   Объявляет — FScopedUsdAllocs Allocs;
166   Возвращает Impl->PxrUsdSkelBlendShapeQuery.Get().GetNumBlendShapes()
167   Ветка препроцессора — #else
168     Возвращает 0
```

<a id="sym-792212"></a>

## UE::FUsdSkelBlendShapeQuery::GetBlendShape

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelBlendShapeQuery.cpp, строка 172 · function

```
FUsdSkelBlendShape UE::FUsdSkelBlendShapeQuery::GetBlendShape(size_t BlendShapeIndex) const
```

AST · строки 172–185

```
174 Ветка препроцессора — #if USE_USD_SDK
175   Объявляет — FScopedUsdAllocs Allocs;
177   Объявляет — pxr::UsdSkelBlendShape BlendShape = Impl->PxrUsdSkelBlendShapeQuery.Get().GetBlendShape(BlendShapeIndex);
178   Если (BlendShape)
180     Возвращает UE::FUsdSkelBlendShape{BlendShape}
184 Возвращает {}
```

<a id="sym-792213"></a>

## UE::Internal::FUsdSkelCacheImpl::FUsdSkelCacheImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelCache.cpp, строка 28 · function

```
UE::Internal::FUsdSkelCacheImpl::FUsdSkelCacheImpl()
```

Границы Ctags · строки 28–33

```
32 Пустое тело функции.
```

<a id="sym-792214"></a>

## UE::Internal::FUsdSkelCacheImpl::FUsdSkelCacheImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelCache.cpp, строка 36 · function

```
UE::Internal::FUsdSkelCacheImpl::FUsdSkelCacheImpl(const pxr::UsdSkelCache & InUsdSkelCache)
```

AST · строки 36–39

```
37 Инициализирует — : PxrUsdSkelCache(InUsdSkelCache)
38 Пустое тело функции.
```

<a id="sym-792215"></a>

## UE::Internal::FUsdSkelCacheImpl::FUsdSkelCacheImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelCache.cpp, строка 41 · function

```
UE::Internal::FUsdSkelCacheImpl::FUsdSkelCacheImpl(pxr::UsdSkelCache && InUsdSkelCache)
```

AST · строки 41–44

```
42 Инициализирует — : PxrUsdSkelCache(MoveTemp(InUsdSkelCache))
43 Пустое тело функции.
```

<a id="sym-792216"></a>

## UE::FUsdSkelCache::FUsdSkelCache

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelCache.cpp, строка 51 · function

```
UE::FUsdSkelCache::FUsdSkelCache()
```

AST · строки 51–55

```
53 Объявляет — FScopedUnrealAllocs UnrealAllocs;
54 Записывает в Impl значение MakeUnique<Internal::FUsdSkelCacheImpl>()
```

<a id="sym-792217"></a>

## UE::FUsdSkelCache::FUsdSkelCache

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelCache.cpp, строка 57 · function

```
UE::FUsdSkelCache::FUsdSkelCache(const FUsdSkelCache & Other)
```

AST · строки 57–63

```
59 Ветка препроцессора — #if USE_USD_SDK
60   Объявляет — FScopedUnrealAllocs UnrealAllocs;
61   Записывает в Impl значение MakeUnique<Internal::FUsdSkelCacheImpl>(Other.Impl->PxrUsdSkelCache.Get())
```

<a id="sym-792218"></a>

## UE::FUsdSkelCache::FUsdSkelCache

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelCache.cpp, строка 65 · function

```
UE::FUsdSkelCache::FUsdSkelCache(FUsdSkelCache && Other)
```

AST · строки 65–72

```
66 Инициализирует — : Impl(MakeUnique<Internal::FUsdSkelCacheImpl>())
68 Если (this != &Other)
70   Записывает в Impl значение MoveTemp(Other.Impl)
```

<a id="sym-792219"></a>

## UE::FUsdSkelCache::~FUsdSkelCache

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelCache.cpp, строка 74 · function

```
UE::FUsdSkelCache::~FUsdSkelCache()
```

AST · строки 74–78

```
76 Объявляет — FScopedUnrealAllocs UnrealAllocs;
77 Вызывает Impl.Reset()
```

<a id="sym-792220"></a>

## UE::FUsdSkelCache::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelCache.cpp, строка 80 · function

```
FUsdSkelCache & UE::FUsdSkelCache::operator =(const FUsdSkelCache & Other)
```

Границы Ctags · строки 80–88

```
82 Ветка препроцессора — #if USE_USD_SDK
83   Объявляет — FScopedUnrealAllocs UnrealAllocs;
84   Записывает в Impl значение MakeUnique<Internal::FUsdSkelCacheImpl>(Other.Impl->PxrUsdSkelCache.Get())
87 Возвращает *this
```

<a id="sym-792221"></a>

## UE::FUsdSkelCache::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelCache.cpp, строка 90 · function

```
FUsdSkelCache & UE::FUsdSkelCache::operator =(FUsdSkelCache && Other)
```

Границы Ctags · строки 90–99

```
92 Если (this != &Other)
94   Объявляет — FScopedUnrealAllocs UnrealAllocs;
95   Записывает в Impl значение MoveTemp(Other.Impl)
98 Возвращает *this
```

<a id="sym-792222"></a>

## UE::FUsdSkelCache::FUsdSkelCache

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelCache.cpp, строка 102 · function

```
UE::FUsdSkelCache::FUsdSkelCache(const pxr::UsdSkelCache & InUsdSkelCache)
```

AST · строки 102–106

```
104 Объявляет — FScopedUnrealAllocs UnrealAllocs;
105 Записывает в Impl значение MakeUnique<Internal::FUsdSkelCacheImpl>(InUsdSkelCache)
```

<a id="sym-792223"></a>

## UE::FUsdSkelCache::FUsdSkelCache

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelCache.cpp, строка 108 · function

```
UE::FUsdSkelCache::FUsdSkelCache(pxr::UsdSkelCache && InUsdSkelCache)
```

AST · строки 108–112

```
110 Объявляет — FScopedUnrealAllocs UnrealAllocs;
111 Записывает в Impl значение MakeUnique<Internal::FUsdSkelCacheImpl>(MoveTemp(InUsdSkelCache))
```

<a id="sym-792224"></a>

## UE::FUsdSkelCache::operator pxr::UsdSkelCache&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelCache.cpp, строка 114 · function

```
UE::FUsdSkelCache::operator pxr::UsdSkelCache&()
```

Возвращает результат Impl->PxrUsdSkelCache.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 114–117

```
116 Возвращает Impl->PxrUsdSkelCache.Get()
```

<a id="sym-792225"></a>

## UE::FUsdSkelCache::operator const pxr::UsdSkelCache&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelCache.cpp, строка 119 · function

```
UE::FUsdSkelCache::operator const pxr::UsdSkelCache&() const
```

Возвращает результат Impl->PxrUsdSkelCache.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 119–122

```
121 Возвращает Impl->PxrUsdSkelCache.Get()
```

<a id="sym-792226"></a>

## UE::FUsdSkelCache::Clear

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelCache.cpp, строка 125 · function

```
void UE::FUsdSkelCache::Clear()
```

AST · строки 125–131

```
127 Ветка препроцессора — #if USE_USD_SDK
128   Объявляет — FScopedUsdAllocs Allocs;
129   Вызывает Impl->PxrUsdSkelCache.Get().Clear()
```

<a id="sym-792227"></a>

## UE::FUsdSkelCache::Populate

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelCache.cpp, строка 133 · function

```
bool UE::FUsdSkelCache::Populate(const UE::FUsdPrim & SkelRootPrim,bool bTraverseInstanceProxies)
```

AST · строки 133–148

```
135 Ветка препроцессора — #if USE_USD_SDK
136   Объявляет — FScopedUsdAllocs Allocs;
138   Объявляет — pxr::Usd_PrimFlagsPredicate Predicate = pxr::UsdPrimDefaultPredicate;
139   Если (bTraverseInstanceProxies)
141     Записывает в Predicate значение pxr::UsdTraverseInstanceProxies()
144   Возвращает Impl->PxrUsdSkelCache.Get().Populate(pxr::UsdSkelRoot{SkelRootPrim}, Predicate)
145   Ветка препроцессора — #else
146     Возвращает false
```

<a id="sym-792228"></a>

## UE::FUsdSkelCache::GetSkelQuery

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelCache.cpp, строка 150 · function

```
UE::FUsdSkelSkeletonQuery UE::FUsdSkelCache::GetSkelQuery(const UE::FUsdPrim & SkeletonPrim) const
```

AST · строки 150–158

```
152 Ветка препроцессора — #if USE_USD_SDK
153   Объявляет — FScopedUsdAllocs Allocs;
154   Возвращает UE::FUsdSkelSkeletonQuery{Impl->PxrUsdSkelCache.Get().GetSkelQuery(pxr::UsdSkelSkeleton{SkeletonPrim})}
155   Ветка препроцессора — #else
156     Возвращает UE::FUsdSkelSkeletonQuery{}
```

<a id="sym-792229"></a>

## UE::FUsdSkelCache::GetAnimQuery

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelCache.cpp, строка 160 · function

```
UE::FUsdSkelAnimQuery UE::FUsdSkelCache::GetAnimQuery(const UE::FUsdPrim & SkelAnimationPrim) const
```

AST · строки 160–168

```
162 Ветка препроцессора — #if USE_USD_SDK
163   Объявляет — FScopedUsdAllocs Allocs;
164   Возвращает UE::FUsdSkelAnimQuery{Impl->PxrUsdSkelCache.Get().GetAnimQuery(pxr::UsdSkelAnimation{SkelAnimationPrim})}
165   Ветка препроцессора — #else
166     Возвращает UE::FUsdSkelAnimQuery{}
```

<a id="sym-792230"></a>

## UE::FUsdSkelCache::GetSkinningQuery

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelCache.cpp, строка 170 · function

```
UE::FUsdSkelSkinningQuery UE::FUsdSkelCache::GetSkinningQuery(const UE::FUsdPrim & SkinnedPrim) const
```

AST · строки 170–178

```
172 Ветка препроцессора — #if USE_USD_SDK
173   Объявляет — FScopedUsdAllocs Allocs;
174   Возвращает UE::FUsdSkelSkinningQuery{Impl->PxrUsdSkelCache.Get().GetSkinningQuery(SkinnedPrim)}
175   Ветка препроцессора — #else
176     Возвращает UE::FUsdSkelSkinningQuery{}
```

<a id="sym-792231"></a>

## UE::FUsdSkelCache::ComputeSkelBindings

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelCache.cpp, строка 180 · function

```
bool UE::FUsdSkelCache::ComputeSkelBindings(const UE::FUsdPrim & InSkelRootPrim,TArray<UE::FUsdSkelBinding> & OutBindings,bool bTraverseInstanceProxies) const
```

AST · строки 180–213

```
186 Ветка препроцессора — #if USE_USD_SDK
187   Объявляет — FScopedUsdAllocs Allocs;
189   Объявляет — std::vector<pxr::UsdSkelBinding> UsdBindings;
191   Объявляет — pxr::Usd_PrimFlagsPredicate Predicate = pxr::UsdPrimDefaultPredicate;
192   Если (bTraverseInstanceProxies)
194     Записывает в Predicate значение pxr::UsdTraverseInstanceProxies()
197   Объявляет — bool bSuccess = Impl->PxrUsdSkelCache.Get().ComputeSkelBindings(pxr::UsdSkelRoot{InSkelRootPrim}, &UsdBindings, Predicate);
198   Если (!bSuccess)
200     Возвращает false
203   Вызывает OutBindings.SetNum(UsdBindings.size())
204   Цикл — for (int32 Index = 0; Index < OutBindings.Num(); ++Index)
206     Записывает в OutBindings[Index] значение UE::FUsdSkelBinding{UsdBindings[Index]}
209   Возвращает true
210   Ветка препроцессора — #else
211     Возвращает false
```

<a id="sym-792232"></a>

## UE::FUsdSkelCache::ComputeSkelBinding

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelCache.cpp, строка 215 · function

```
bool UE::FUsdSkelCache::ComputeSkelBinding(const UE::FUsdPrim & InSkelRootPrim,const UE::FUsdPrim & InSkeletonPrim,UE::FUsdSkelBinding & OutBinding,bool bTraverseInstanceProxies) const
```

AST · строки 215–240

```
222 Ветка препроцессора — #if USE_USD_SDK
223   Объявляет — FScopedUsdAllocs Allocs;
225   Объявляет — pxr::Usd_PrimFlagsPredicate Predicate = pxr::UsdPrimDefaultPredicate;
226   Если (bTraverseInstanceProxies)
228     Записывает в Predicate значение pxr::UsdTraverseInstanceProxies()
231   Возвращает Impl->PxrUsdSkelCache.Get().ComputeSkelBinding( pxr::UsdSkelRoot{InSkelRootPrim}, pxr::UsdSkelSkeleton{InSkeletonPrim}, &static_cast<pxr::UsdSkelBinding&>(OutBinding), Predicate )
237   Ветка препроцессора — #else
238     Возвращает false
```

<a id="sym-792233"></a>

## UE::Internal::FUsdSkelInbetweenShapeImpl::FUsdSkelInbetweenShapeImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelInbetweenShape.cpp, строка 23 · function

```
UE::Internal::FUsdSkelInbetweenShapeImpl::FUsdSkelInbetweenShapeImpl()
```

Границы Ctags · строки 23–28

```
27 Пустое тело функции.
```

<a id="sym-792234"></a>

## UE::Internal::FUsdSkelInbetweenShapeImpl::FUsdSkelInbetweenShapeImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelInbetweenShape.cpp, строка 31 · function

```
UE::Internal::FUsdSkelInbetweenShapeImpl::FUsdSkelInbetweenShapeImpl(const pxr::UsdSkelInbetweenShape & InUsdSkelInbetweenShape)
```

AST · строки 31–34

```
32 Инициализирует — : PxrUsdSkelInbetweenShape(InUsdSkelInbetweenShape)
33 Пустое тело функции.
```

<a id="sym-792235"></a>

## UE::Internal::FUsdSkelInbetweenShapeImpl::FUsdSkelInbetweenShapeImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelInbetweenShape.cpp, строка 36 · function

```
UE::Internal::FUsdSkelInbetweenShapeImpl::FUsdSkelInbetweenShapeImpl(pxr::UsdSkelInbetweenShape && InUsdSkelInbetweenShape)
```

AST · строки 36–39

```
37 Инициализирует — : PxrUsdSkelInbetweenShape(MoveTemp(InUsdSkelInbetweenShape))
38 Пустое тело функции.
```

<a id="sym-792236"></a>

## UE::FUsdSkelInbetweenShape::FUsdSkelInbetweenShape

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelInbetweenShape.cpp, строка 46 · function

```
UE::FUsdSkelInbetweenShape::FUsdSkelInbetweenShape()
```

AST · строки 46–50

```
48 Объявляет — FScopedUnrealAllocs UnrealAllocs;
49 Записывает в Impl значение MakeUnique<Internal::FUsdSkelInbetweenShapeImpl>()
```

<a id="sym-792237"></a>

## UE::FUsdSkelInbetweenShape::FUsdSkelInbetweenShape

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelInbetweenShape.cpp, строка 52 · function

```
UE::FUsdSkelInbetweenShape::FUsdSkelInbetweenShape(const FUsdSkelInbetweenShape & Other)
```

AST · строки 52–58

```
54 Ветка препроцессора — #if USE_USD_SDK
55   Объявляет — FScopedUnrealAllocs UnrealAllocs;
56   Записывает в Impl значение MakeUnique<Internal::FUsdSkelInbetweenShapeImpl>(Other.Impl->PxrUsdSkelInbetweenShape.Get())
```

<a id="sym-792238"></a>

## UE::FUsdSkelInbetweenShape::FUsdSkelInbetweenShape

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelInbetweenShape.cpp, строка 60 · function

```
UE::FUsdSkelInbetweenShape::FUsdSkelInbetweenShape(FUsdSkelInbetweenShape && Other)
```

AST · строки 60–67

```
61 Инициализирует — : Impl(MakeUnique<Internal::FUsdSkelInbetweenShapeImpl>())
63 Если (this != &Other)
65   Записывает в Impl значение MoveTemp(Other.Impl)
```

<a id="sym-792239"></a>

## UE::FUsdSkelInbetweenShape::~FUsdSkelInbetweenShape

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelInbetweenShape.cpp, строка 69 · function

```
UE::FUsdSkelInbetweenShape::~FUsdSkelInbetweenShape()
```

AST · строки 69–73

```
71 Объявляет — FScopedUnrealAllocs UnrealAllocs;
72 Вызывает Impl.Reset()
```

<a id="sym-792240"></a>

## UE::FUsdSkelInbetweenShape::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelInbetweenShape.cpp, строка 75 · function

```
FUsdSkelInbetweenShape & UE::FUsdSkelInbetweenShape::operator =(const FUsdSkelInbetweenShape & Other)
```

Границы Ctags · строки 75–83

```
77 Ветка препроцессора — #if USE_USD_SDK
78   Объявляет — FScopedUnrealAllocs UnrealAllocs;
79   Записывает в Impl значение MakeUnique<Internal::FUsdSkelInbetweenShapeImpl>(Other.Impl->PxrUsdSkelInbetweenShape.Get())
82 Возвращает *this
```

<a id="sym-792241"></a>

## UE::FUsdSkelInbetweenShape::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelInbetweenShape.cpp, строка 85 · function

```
FUsdSkelInbetweenShape & UE::FUsdSkelInbetweenShape::operator =(FUsdSkelInbetweenShape && Other)
```

Границы Ctags · строки 85–94

```
87 Если (this != &Other)
89   Объявляет — FScopedUnrealAllocs UnrealAllocs;
90   Записывает в Impl значение MoveTemp(Other.Impl)
93 Возвращает *this
```

<a id="sym-792242"></a>

## UE::FUsdSkelInbetweenShape::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelInbetweenShape.cpp, строка 96 · function

```
UE::FUsdSkelInbetweenShape::operator bool() const
```

Границы Ctags · строки 96–103

```
98 Ветка препроцессора — #if USE_USD_SDK
99   Возвращает static_cast<bool>(Impl->PxrUsdSkelInbetweenShape.Get())
100   Ветка препроцессора — #else
101     Возвращает false
```

<a id="sym-792243"></a>

## UE::FUsdSkelInbetweenShape::FUsdSkelInbetweenShape

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelInbetweenShape.cpp, строка 106 · function

```
UE::FUsdSkelInbetweenShape::FUsdSkelInbetweenShape(const pxr::UsdSkelInbetweenShape & InUsdSkelInbetweenShape)
```

AST · строки 106–110

```
108 Объявляет — FScopedUnrealAllocs UnrealAllocs;
109 Записывает в Impl значение MakeUnique<Internal::FUsdSkelInbetweenShapeImpl>(InUsdSkelInbetweenShape)
```

<a id="sym-792244"></a>

## UE::FUsdSkelInbetweenShape::FUsdSkelInbetweenShape

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelInbetweenShape.cpp, строка 112 · function

```
UE::FUsdSkelInbetweenShape::FUsdSkelInbetweenShape(pxr::UsdSkelInbetweenShape && InUsdSkelInbetweenShape)
```

AST · строки 112–116

```
114 Объявляет — FScopedUnrealAllocs UnrealAllocs;
115 Записывает в Impl значение MakeUnique<Internal::FUsdSkelInbetweenShapeImpl>(MoveTemp(InUsdSkelInbetweenShape))
```

<a id="sym-792245"></a>

## UE::FUsdSkelInbetweenShape::operator pxr::UsdSkelInbetweenShape&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelInbetweenShape.cpp, строка 118 · function

```
UE::FUsdSkelInbetweenShape::operator pxr::UsdSkelInbetweenShape&()
```

Возвращает результат Impl->PxrUsdSkelInbetweenShape.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 118–121

```
120 Возвращает Impl->PxrUsdSkelInbetweenShape.Get()
```

<a id="sym-792246"></a>

## UE::FUsdSkelInbetweenShape::operator const pxr::UsdSkelInbetweenShape&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelInbetweenShape.cpp, строка 123 · function

```
UE::FUsdSkelInbetweenShape::operator const pxr::UsdSkelInbetweenShape&() const
```

Возвращает результат Impl->PxrUsdSkelInbetweenShape.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 123–126

```
125 Возвращает Impl->PxrUsdSkelInbetweenShape.Get()
```

<a id="sym-792247"></a>

## UE::FUsdSkelInbetweenShape::GetWeight

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelInbetweenShape.cpp, строка 129 · function

```
bool UE::FUsdSkelInbetweenShape::GetWeight(float * OutWeight) const
```

AST · строки 129–136

```
131 Ветка препроцессора — #if USE_USD_SDK
132   Возвращает Impl->PxrUsdSkelInbetweenShape.Get().GetWeight(OutWeight)
133   Ветка препроцессора — #else
134     Возвращает false
```

<a id="sym-792248"></a>

## UE::FUsdSkelInbetweenShape::GetAttr

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelInbetweenShape.cpp, строка 138 · function

```
UE::FUsdAttribute UE::FUsdSkelInbetweenShape::GetAttr() const
```

AST · строки 138–145

```
140 Ветка препроцессора — #if USE_USD_SDK
141   Возвращает UE::FUsdAttribute{Impl->PxrUsdSkelInbetweenShape.Get().GetAttr()}
142   Ветка препроцессора — #else
143     Возвращает {}
```

<a id="sym-792249"></a>

## UE::FUsdSkelInbetweenShape::IsDefined

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelInbetweenShape.cpp, строка 147 · function

```
bool UE::FUsdSkelInbetweenShape::IsDefined() const
```

AST · строки 147–154

```
149 Ветка препроцессора — #if USE_USD_SDK
150   Возвращает Impl->PxrUsdSkelInbetweenShape.Get().IsDefined()
151   Ветка препроцессора — #else
152     Возвращает false
```

<a id="sym-792250"></a>

## UE::Internal::FUsdSkelRootImpl::FUsdSkelRootImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelRoot.cpp, строка 23 · prototype

```
UE::Internal::FUsdSkelRootImpl::FUsdSkelRootImpl()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-792251"></a>

## UE::Internal::FUsdSkelRootImpl::FUsdSkelRootImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelRoot.cpp, строка 26 · function

```
UE::Internal::FUsdSkelRootImpl::FUsdSkelRootImpl(const pxr::UsdSkelRoot & InUsdSkelRoot)
```

AST · строки 26–29

```
27 Инициализирует — : PxrUsdSkelRoot(InUsdSkelRoot)
28 Пустое тело функции.
```

<a id="sym-792252"></a>

## UE::Internal::FUsdSkelRootImpl::FUsdSkelRootImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelRoot.cpp, строка 31 · function

```
UE::Internal::FUsdSkelRootImpl::FUsdSkelRootImpl(pxr::UsdSkelRoot && InUsdSkelRoot)
```

AST · строки 31–34

```
32 Инициализирует — : PxrUsdSkelRoot(MoveTemp(InUsdSkelRoot))
33 Пустое тело функции.
```

<a id="sym-792253"></a>

## UE::Internal::FUsdSkelRootImpl::FUsdSkelRootImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelRoot.cpp, строка 36 · function

```
UE::Internal::FUsdSkelRootImpl::FUsdSkelRootImpl(const pxr::UsdPrim & InUsdPrim)
```

AST · строки 36–39

```
37 Инициализирует — : PxrUsdSkelRoot(pxr::UsdSkelRoot(InUsdPrim))
38 Пустое тело функции.
```

<a id="sym-792254"></a>

## UE::FUsdSkelRoot::FUsdSkelRoot

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelRoot.cpp, строка 46 · function

```
UE::FUsdSkelRoot::FUsdSkelRoot()
```

AST · строки 46–50

```
48 Объявляет — FScopedUnrealAllocs UnrealAllocs;
49 Записывает в Impl значение MakeUnique<Internal::FUsdSkelRootImpl>()
```

<a id="sym-792255"></a>

## UE::FUsdSkelRoot::FUsdSkelRoot

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelRoot.cpp, строка 52 · function

```
UE::FUsdSkelRoot::FUsdSkelRoot(const FUsdSkelRoot & Other)
```

AST · строки 52–59

```
53 Инициализирует — : FUsdTyped(Other)
55 Ветка препроцессора — #if USE_USD_SDK
56   Объявляет — FScopedUnrealAllocs UnrealAllocs;
57   Записывает в Impl значение MakeUnique<Internal::FUsdSkelRootImpl>(Other.Impl->PxrUsdSkelRoot.Get())
```

<a id="sym-792256"></a>

## UE::FUsdSkelRoot::FUsdSkelRoot

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelRoot.cpp, строка 61 · function

```
UE::FUsdSkelRoot::FUsdSkelRoot(FUsdSkelRoot && Other)
```

AST · строки 61–65

```
62 Инициализирует — : FUsdTyped(MoveTemp(Other)) , Impl(MoveTemp(Other.Impl))
64 Пустое тело функции.
```

<a id="sym-792257"></a>

## UE::FUsdSkelRoot::FUsdSkelRoot

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelRoot.cpp, строка 67 · function

```
UE::FUsdSkelRoot::FUsdSkelRoot(const FUsdPrim & Prim)
```

AST · строки 67–74

```
68 Инициализирует — : FUsdTyped(Prim)
70 Ветка препроцессора — #if USE_USD_SDK
71   Объявляет — FScopedUnrealAllocs UnrealAllocs;
72   Записывает в Impl значение MakeUnique<Internal::FUsdSkelRootImpl>(Prim)
```

<a id="sym-792258"></a>

## UE::FUsdSkelRoot::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelRoot.cpp, строка 76 · function

```
FUsdSkelRoot & UE::FUsdSkelRoot::operator =(const FUsdSkelRoot & Other)
```

Границы Ctags · строки 76–86

```
78 Вызывает FUsdTyped::operator=(Other)
80 Ветка препроцессора — #if USE_USD_SDK
81   Объявляет — FScopedUnrealAllocs UnrealAllocs;
82   Записывает в Impl значение MakeUnique<Internal::FUsdSkelRootImpl>(Other.Impl->PxrUsdSkelRoot.Get())
85 Возвращает *this
```

<a id="sym-792259"></a>

## UE::FUsdSkelRoot::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelRoot.cpp, строка 88 · function

```
FUsdSkelRoot & UE::FUsdSkelRoot::operator =(FUsdSkelRoot && Other)
```

Границы Ctags · строки 88–96

```
90 Вызывает FUsdTyped::operator=(MoveTemp(Other))
92 Объявляет — FScopedUnrealAllocs UnrealAllocs;
93 Записывает в Impl значение MoveTemp(Other.Impl)
95 Возвращает *this
```

<a id="sym-792260"></a>

## UE::FUsdSkelRoot::~FUsdSkelRoot

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelRoot.cpp, строка 98 · function

```
UE::FUsdSkelRoot::~FUsdSkelRoot()
```

AST · строки 98–102

```
100 Объявляет — FScopedUnrealAllocs UnrealAllocs;
101 Вызывает Impl.Reset()
```

<a id="sym-792261"></a>

## UE::FUsdSkelRoot::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelRoot.cpp, строка 104 · function

```
UE::FUsdSkelRoot::operator bool() const
```

Границы Ctags · строки 104–111

```
106 Ветка препроцессора — #if USE_USD_SDK
107   Возвращает (bool)Impl->PxrUsdSkelRoot.Get()
108   Ветка препроцессора — #else
109     Возвращает false
```

<a id="sym-792262"></a>

## UE::FUsdSkelRoot::FUsdSkelRoot

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelRoot.cpp, строка 114 · function

```
UE::FUsdSkelRoot::FUsdSkelRoot(const pxr::UsdSkelRoot & InUsdSkelRoot)
```

AST · строки 114–119

```
115 Инициализирует — : FUsdTyped(InUsdSkelRoot)
117 Объявляет — FScopedUnrealAllocs UnrealAllocs;
118 Записывает в Impl значение MakeUnique<Internal::FUsdSkelRootImpl>(InUsdSkelRoot)
```

<a id="sym-792263"></a>

## UE::FUsdSkelRoot::FUsdSkelRoot

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelRoot.cpp, строка 121 · function

```
UE::FUsdSkelRoot::FUsdSkelRoot(pxr::UsdSkelRoot && InUsdSkelRoot)
```

AST · строки 121–126

```
122 Инициализирует — : FUsdTyped(MoveTemp(InUsdSkelRoot))
124 Объявляет — FScopedUnrealAllocs UnrealAllocs;
125 Записывает в Impl значение MakeUnique<Internal::FUsdSkelRootImpl>(MoveTemp(InUsdSkelRoot))
```

<a id="sym-792264"></a>

## UE::FUsdSkelRoot::FUsdSkelRoot

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelRoot.cpp, строка 128 · function

```
UE::FUsdSkelRoot::FUsdSkelRoot(const pxr::UsdPrim & Prim)
```

AST · строки 128–133

```
129 Инициализирует — : FUsdTyped(Prim)
131 Объявляет — FScopedUnrealAllocs UnrealAllocs;
132 Записывает в Impl значение MakeUnique<Internal::FUsdSkelRootImpl>(Prim)
```

<a id="sym-792265"></a>

## UE::FUsdSkelRoot::operator pxr::UsdSkelRoot&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelRoot.cpp, строка 135 · function

```
UE::FUsdSkelRoot::operator pxr::UsdSkelRoot&()
```

Возвращает результат Impl->PxrUsdSkelRoot.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 135–138

```
137 Возвращает Impl->PxrUsdSkelRoot.Get()
```

<a id="sym-792266"></a>

## UE::FUsdSkelRoot::operator const pxr::UsdSkelRoot&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelRoot.cpp, строка 140 · function

```
UE::FUsdSkelRoot::operator const pxr::UsdSkelRoot&() const
```

Возвращает результат Impl->PxrUsdSkelRoot.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 140–143

```
142 Возвращает Impl->PxrUsdSkelRoot.Get()
```

<a id="sym-792267"></a>

## UE::FUsdSkelRoot::Find

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelRoot.cpp, строка 146 · function

```
FUsdSkelRoot UE::FUsdSkelRoot::Find(const UE::FUsdPrim & Prim)
```

AST · строки 146–153

```
148 Ветка препроцессора — #if USE_USD_SDK
149   Возвращает FUsdSkelRoot{pxr::UsdSkelRoot::Find(Prim)}
150   Ветка препроцессора — #else
151     Возвращает {}
```

<a id="sym-792268"></a>

## UE::Internal::FUsdSkelSkeletonQueryImpl::FUsdSkelSkeletonQueryImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkeletonQuery.cpp, строка 26 · function

```
UE::Internal::FUsdSkelSkeletonQueryImpl::FUsdSkelSkeletonQueryImpl()
```

Границы Ctags · строки 26–31

```
30 Пустое тело функции.
```

<a id="sym-792269"></a>

## UE::Internal::FUsdSkelSkeletonQueryImpl::FUsdSkelSkeletonQueryImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkeletonQuery.cpp, строка 34 · function

```
UE::Internal::FUsdSkelSkeletonQueryImpl::FUsdSkelSkeletonQueryImpl(const pxr::UsdSkelSkeletonQuery & InUsdSkelSkeletonQuery)
```

AST · строки 34–37

```
35 Инициализирует — : PxrUsdSkelSkeletonQuery(InUsdSkelSkeletonQuery)
36 Пустое тело функции.
```

<a id="sym-792270"></a>

## UE::Internal::FUsdSkelSkeletonQueryImpl::FUsdSkelSkeletonQueryImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkeletonQuery.cpp, строка 39 · function

```
UE::Internal::FUsdSkelSkeletonQueryImpl::FUsdSkelSkeletonQueryImpl(pxr::UsdSkelSkeletonQuery && InUsdSkelSkeletonQuery)
```

AST · строки 39–42

```
40 Инициализирует — : PxrUsdSkelSkeletonQuery(MoveTemp(InUsdSkelSkeletonQuery))
41 Пустое тело функции.
```

<a id="sym-792271"></a>

## UE::FUsdSkelSkeletonQuery::FUsdSkelSkeletonQuery

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkeletonQuery.cpp, строка 49 · function

```
UE::FUsdSkelSkeletonQuery::FUsdSkelSkeletonQuery()
```

AST · строки 49–53

```
51 Объявляет — FScopedUnrealAllocs UnrealAllocs;
52 Записывает в Impl значение MakeUnique<Internal::FUsdSkelSkeletonQueryImpl>()
```

<a id="sym-792272"></a>

## UE::FUsdSkelSkeletonQuery::FUsdSkelSkeletonQuery

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkeletonQuery.cpp, строка 55 · function

```
UE::FUsdSkelSkeletonQuery::FUsdSkelSkeletonQuery(const FUsdSkelSkeletonQuery & Other)
```

AST · строки 55–61

```
57 Ветка препроцессора — #if USE_USD_SDK
58   Объявляет — FScopedUnrealAllocs UnrealAllocs;
59   Записывает в Impl значение MakeUnique<Internal::FUsdSkelSkeletonQueryImpl>(Other.Impl->PxrUsdSkelSkeletonQuery.Get())
```

<a id="sym-792273"></a>

## UE::FUsdSkelSkeletonQuery::FUsdSkelSkeletonQuery

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkeletonQuery.cpp, строка 63 · function

```
UE::FUsdSkelSkeletonQuery::FUsdSkelSkeletonQuery(FUsdSkelSkeletonQuery && Other)
```

AST · строки 63–70

```
64 Инициализирует — : Impl(MakeUnique<Internal::FUsdSkelSkeletonQueryImpl>())
66 Если (this != &Other)
68   Записывает в Impl значение MoveTemp(Other.Impl)
```

<a id="sym-792274"></a>

## UE::FUsdSkelSkeletonQuery::~FUsdSkelSkeletonQuery

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkeletonQuery.cpp, строка 72 · function

```
UE::FUsdSkelSkeletonQuery::~FUsdSkelSkeletonQuery()
```

AST · строки 72–76

```
74 Объявляет — FScopedUnrealAllocs UnrealAllocs;
75 Вызывает Impl.Reset()
```

<a id="sym-792275"></a>

## UE::FUsdSkelSkeletonQuery::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkeletonQuery.cpp, строка 78 · function

```
FUsdSkelSkeletonQuery & UE::FUsdSkelSkeletonQuery::operator =(const FUsdSkelSkeletonQuery & Other)
```

Границы Ctags · строки 78–86

```
80 Ветка препроцессора — #if USE_USD_SDK
81   Объявляет — FScopedUnrealAllocs UnrealAllocs;
82   Записывает в Impl значение MakeUnique<Internal::FUsdSkelSkeletonQueryImpl>(Other.Impl->PxrUsdSkelSkeletonQuery.Get())
85 Возвращает *this
```

<a id="sym-792276"></a>

## UE::FUsdSkelSkeletonQuery::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkeletonQuery.cpp, строка 88 · function

```
FUsdSkelSkeletonQuery & UE::FUsdSkelSkeletonQuery::operator =(FUsdSkelSkeletonQuery && Other)
```

Границы Ctags · строки 88–97

```
90 Если (this != &Other)
92   Объявляет — FScopedUnrealAllocs UnrealAllocs;
93   Записывает в Impl значение MoveTemp(Other.Impl)
96 Возвращает *this
```

<a id="sym-792277"></a>

## UE::FUsdSkelSkeletonQuery::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkeletonQuery.cpp, строка 99 · function

```
UE::FUsdSkelSkeletonQuery::operator bool() const
```

Границы Ctags · строки 99–106

```
101 Ветка препроцессора — #if USE_USD_SDK
102   Возвращает static_cast<bool>(Impl->PxrUsdSkelSkeletonQuery.Get())
103   Ветка препроцессора — #else
104     Возвращает false
```

<a id="sym-792278"></a>

## UE::FUsdSkelSkeletonQuery::FUsdSkelSkeletonQuery

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkeletonQuery.cpp, строка 109 · function

```
UE::FUsdSkelSkeletonQuery::FUsdSkelSkeletonQuery(const pxr::UsdSkelSkeletonQuery & InUsdSkelSkeletonQuery)
```

AST · строки 109–113

```
111 Объявляет — FScopedUnrealAllocs UnrealAllocs;
112 Записывает в Impl значение MakeUnique<Internal::FUsdSkelSkeletonQueryImpl>(InUsdSkelSkeletonQuery)
```

<a id="sym-792279"></a>

## UE::FUsdSkelSkeletonQuery::FUsdSkelSkeletonQuery

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkeletonQuery.cpp, строка 115 · function

```
UE::FUsdSkelSkeletonQuery::FUsdSkelSkeletonQuery(pxr::UsdSkelSkeletonQuery && InUsdSkelSkeletonQuery)
```

AST · строки 115–119

```
117 Объявляет — FScopedUnrealAllocs UnrealAllocs;
118 Записывает в Impl значение MakeUnique<Internal::FUsdSkelSkeletonQueryImpl>(MoveTemp(InUsdSkelSkeletonQuery))
```

<a id="sym-792280"></a>

## UE::FUsdSkelSkeletonQuery::operator pxr::UsdSkelSkeletonQuery&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkeletonQuery.cpp, строка 121 · function

```
UE::FUsdSkelSkeletonQuery::operator pxr::UsdSkelSkeletonQuery&()
```

Возвращает результат Impl->PxrUsdSkelSkeletonQuery.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 121–124

```
123 Возвращает Impl->PxrUsdSkelSkeletonQuery.Get()
```

<a id="sym-792281"></a>

## UE::FUsdSkelSkeletonQuery::operator const pxr::UsdSkelSkeletonQuery&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkeletonQuery.cpp, строка 126 · function

```
UE::FUsdSkelSkeletonQuery::operator const pxr::UsdSkelSkeletonQuery&() const
```

Возвращает результат Impl->PxrUsdSkelSkeletonQuery.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 126–129

```
128 Возвращает Impl->PxrUsdSkelSkeletonQuery.Get()
```

<a id="sym-792282"></a>

## UE::FUsdSkelSkeletonQuery::IsValid

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkeletonQuery.cpp, строка 132 · function

```
bool UE::FUsdSkelSkeletonQuery::IsValid() const
```

AST · строки 132–139

```
134 Ветка препроцессора — #if USE_USD_SDK
135   Возвращает Impl->PxrUsdSkelSkeletonQuery.Get().IsValid()
136   Ветка препроцессора — #else
137     Возвращает false
```

<a id="sym-792283"></a>

## UE::FUsdSkelSkeletonQuery::GetPrim

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkeletonQuery.cpp, строка 141 · function

```
FUsdPrim UE::FUsdSkelSkeletonQuery::GetPrim() const
```

AST · строки 141–149

```
143 Ветка препроцессора — #if USE_USD_SDK
144   Объявляет — FScopedUsdAllocs Allocs;
145   Возвращает FUsdPrim{Impl->PxrUsdSkelSkeletonQuery.Get().GetPrim()}
146   Ветка препроцессора — #else
147     Возвращает {}
```

<a id="sym-792284"></a>

## UE::FUsdSkelSkeletonQuery::GetSkeleton

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkeletonQuery.cpp, строка 151 · function

```
FUsdPrim UE::FUsdSkelSkeletonQuery::GetSkeleton() const
```

AST · строки 151–159

```
153 Ветка препроцессора — #if USE_USD_SDK
154   Объявляет — FScopedUsdAllocs Allocs;
155   Возвращает FUsdPrim{Impl->PxrUsdSkelSkeletonQuery.Get().GetSkeleton().GetPrim()}
156   Ветка препроцессора — #else
157     Возвращает {}
```

<a id="sym-792285"></a>

## UE::FUsdSkelSkeletonQuery::GetAnimQuery

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkeletonQuery.cpp, строка 161 · function

```
FUsdSkelAnimQuery UE::FUsdSkelSkeletonQuery::GetAnimQuery() const
```

AST · строки 161–169

```
163 Ветка препроцессора — #if USE_USD_SDK
164   Объявляет — FScopedUsdAllocs Allocs;
165   Возвращает FUsdSkelAnimQuery{Impl->PxrUsdSkelSkeletonQuery.Get().GetAnimQuery()}
166   Ветка препроцессора — #else
167     Возвращает {}
```

<a id="sym-792286"></a>

## UE::FUsdSkelSkeletonQuery::ComputeJointLocalTransforms

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkeletonQuery.cpp, строка 171 · function

```
bool UE::FUsdSkelSkeletonQuery::ComputeJointLocalTransforms(TArray<FTransform> & UESpaceTransforms,double TimeCode,bool bAtRest) const
```

AST · строки 171–198

```
173 Объявляет — bool bResult = false;
175 Ветка препроцессора — #if USE_USD_SDK
176   Объявляет — TUsdStore<pxr::VtArray<pxr::GfMatrix4d>> UsdTransforms;
177   Записывает в bResult значение Impl->PxrUsdSkelSkeletonQuery.Get().ComputeJointLocalTransforms(&UsdTransforms.Get(), TimeCode, bAtRest)
178   Если (!bResult)
180     Возвращает false
183   Вызывает UESpaceTransforms.Reset(UsdTransforms.Get().size())
184   Перебор — for (const pxr::GfMatrix4d& Matrix : UsdTransforms.Get())
187     Объявляет — FMatrix UnrealMatrix( FPlane(Matrix[0][0], Matrix[0][1], Matrix[0][2], Matrix[0][3]), FPlane(Matrix[1][0], Matrix[1][1], Matrix[1][2], Matrix[1][3]), FPlane(Matrix[2][0], Matrix[2][1], Matrix[2][2], Matrix[2][3]), FPlane(Matrix[3][0], Matrix[3][1], Matrix[3][2], Matrix[3][3]) );
193     Вызывает UESpaceTransforms.Emplace(UnrealMatrix)
197 Возвращает bResult
```

<a id="sym-792287"></a>

## UE::Internal::FUsdSkelSkinningQueryImpl::FUsdSkelSkinningQueryImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkinningQuery.cpp, строка 23 · function

```
UE::Internal::FUsdSkelSkinningQueryImpl::FUsdSkelSkinningQueryImpl()
```

Границы Ctags · строки 23–28

```
27 Пустое тело функции.
```

<a id="sym-792288"></a>

## UE::Internal::FUsdSkelSkinningQueryImpl::FUsdSkelSkinningQueryImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkinningQuery.cpp, строка 31 · function

```
UE::Internal::FUsdSkelSkinningQueryImpl::FUsdSkelSkinningQueryImpl(const pxr::UsdSkelSkinningQuery & InUsdSkelSkinningQuery)
```

AST · строки 31–34

```
32 Инициализирует — : PxrUsdSkelSkinningQuery(InUsdSkelSkinningQuery)
33 Пустое тело функции.
```

<a id="sym-792289"></a>

## UE::Internal::FUsdSkelSkinningQueryImpl::FUsdSkelSkinningQueryImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkinningQuery.cpp, строка 36 · function

```
UE::Internal::FUsdSkelSkinningQueryImpl::FUsdSkelSkinningQueryImpl(pxr::UsdSkelSkinningQuery && InUsdSkelSkinningQuery)
```

AST · строки 36–39

```
37 Инициализирует — : PxrUsdSkelSkinningQuery(MoveTemp(InUsdSkelSkinningQuery))
38 Пустое тело функции.
```

<a id="sym-792290"></a>

## UE::FUsdSkelSkinningQuery::FUsdSkelSkinningQuery

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkinningQuery.cpp, строка 46 · function

```
UE::FUsdSkelSkinningQuery::FUsdSkelSkinningQuery()
```

AST · строки 46–50

```
48 Объявляет — FScopedUnrealAllocs UnrealAllocs;
49 Записывает в Impl значение MakeUnique<Internal::FUsdSkelSkinningQueryImpl>()
```

<a id="sym-792291"></a>

## UE::FUsdSkelSkinningQuery::FUsdSkelSkinningQuery

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkinningQuery.cpp, строка 52 · function

```
UE::FUsdSkelSkinningQuery::FUsdSkelSkinningQuery(const FUsdSkelSkinningQuery & Other)
```

AST · строки 52–58

```
54 Ветка препроцессора — #if USE_USD_SDK
55   Объявляет — FScopedUnrealAllocs UnrealAllocs;
56   Записывает в Impl значение MakeUnique<Internal::FUsdSkelSkinningQueryImpl>(Other.Impl->PxrUsdSkelSkinningQuery.Get())
```

<a id="sym-792292"></a>

## UE::FUsdSkelSkinningQuery::FUsdSkelSkinningQuery

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkinningQuery.cpp, строка 60 · function

```
UE::FUsdSkelSkinningQuery::FUsdSkelSkinningQuery(FUsdSkelSkinningQuery && Other)
```

AST · строки 60–67

```
61 Инициализирует — : Impl(MakeUnique<Internal::FUsdSkelSkinningQueryImpl>())
63 Если (this != &Other)
65   Записывает в Impl значение MoveTemp(Other.Impl)
```

<a id="sym-792293"></a>

## UE::FUsdSkelSkinningQuery::~FUsdSkelSkinningQuery

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkinningQuery.cpp, строка 69 · function

```
UE::FUsdSkelSkinningQuery::~FUsdSkelSkinningQuery()
```

AST · строки 69–73

```
71 Объявляет — FScopedUnrealAllocs UnrealAllocs;
72 Вызывает Impl.Reset()
```

<a id="sym-792294"></a>

## UE::FUsdSkelSkinningQuery::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkinningQuery.cpp, строка 75 · function

```
FUsdSkelSkinningQuery & UE::FUsdSkelSkinningQuery::operator =(const FUsdSkelSkinningQuery & Other)
```

Границы Ctags · строки 75–83

```
77 Ветка препроцессора — #if USE_USD_SDK
78   Объявляет — FScopedUnrealAllocs UnrealAllocs;
79   Записывает в Impl значение MakeUnique<Internal::FUsdSkelSkinningQueryImpl>(Other.Impl->PxrUsdSkelSkinningQuery.Get())
82 Возвращает *this
```

<a id="sym-792295"></a>

## UE::FUsdSkelSkinningQuery::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkinningQuery.cpp, строка 85 · function

```
FUsdSkelSkinningQuery & UE::FUsdSkelSkinningQuery::operator =(FUsdSkelSkinningQuery && Other)
```

Границы Ctags · строки 85–94

```
87 Если (this != &Other)
89   Объявляет — FScopedUnrealAllocs UnrealAllocs;
90   Записывает в Impl значение MoveTemp(Other.Impl)
93 Возвращает *this
```

<a id="sym-792296"></a>

## UE::FUsdSkelSkinningQuery::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkinningQuery.cpp, строка 96 · function

```
UE::FUsdSkelSkinningQuery::operator bool() const
```

Границы Ctags · строки 96–103

```
98 Ветка препроцессора — #if USE_USD_SDK
99   Возвращает static_cast<bool>(Impl->PxrUsdSkelSkinningQuery.Get())
100   Ветка препроцессора — #else
101     Возвращает false
```

<a id="sym-792297"></a>

## UE::FUsdSkelSkinningQuery::FUsdSkelSkinningQuery

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkinningQuery.cpp, строка 106 · function

```
UE::FUsdSkelSkinningQuery::FUsdSkelSkinningQuery(const pxr::UsdSkelSkinningQuery & InUsdSkelSkinningQuery)
```

AST · строки 106–110

```
108 Объявляет — FScopedUnrealAllocs UnrealAllocs;
109 Записывает в Impl значение MakeUnique<Internal::FUsdSkelSkinningQueryImpl>(InUsdSkelSkinningQuery)
```

<a id="sym-792298"></a>

## UE::FUsdSkelSkinningQuery::FUsdSkelSkinningQuery

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkinningQuery.cpp, строка 112 · function

```
UE::FUsdSkelSkinningQuery::FUsdSkelSkinningQuery(pxr::UsdSkelSkinningQuery && InUsdSkelSkinningQuery)
```

AST · строки 112–116

```
114 Объявляет — FScopedUnrealAllocs UnrealAllocs;
115 Записывает в Impl значение MakeUnique<Internal::FUsdSkelSkinningQueryImpl>(MoveTemp(InUsdSkelSkinningQuery))
```

<a id="sym-792299"></a>

## UE::FUsdSkelSkinningQuery::operator pxr::UsdSkelSkinningQuery&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkinningQuery.cpp, строка 118 · function

```
UE::FUsdSkelSkinningQuery::operator pxr::UsdSkelSkinningQuery&()
```

Возвращает результат Impl->PxrUsdSkelSkinningQuery.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 118–121

```
120 Возвращает Impl->PxrUsdSkelSkinningQuery.Get()
```

<a id="sym-792300"></a>

## UE::FUsdSkelSkinningQuery::operator const pxr::UsdSkelSkinningQuery&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkinningQuery.cpp, строка 123 · function

```
UE::FUsdSkelSkinningQuery::operator const pxr::UsdSkelSkinningQuery&() const
```

Возвращает результат Impl->PxrUsdSkelSkinningQuery.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 123–126

```
125 Возвращает Impl->PxrUsdSkelSkinningQuery.Get()
```

<a id="sym-792301"></a>

## UE::FUsdSkelSkinningQuery::IsValid

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkinningQuery.cpp, строка 129 · function

```
bool UE::FUsdSkelSkinningQuery::IsValid() const
```

AST · строки 129–136

```
131 Ветка препроцессора — #if USE_USD_SDK
132   Возвращает Impl->PxrUsdSkelSkinningQuery.Get().IsValid()
133   Ветка препроцессора — #else
134     Возвращает false
```

<a id="sym-792302"></a>

## UE::FUsdSkelSkinningQuery::GetPrim

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkinningQuery.cpp, строка 138 · function

```
FUsdPrim UE::FUsdSkelSkinningQuery::GetPrim() const
```

AST · строки 138–145

```
140 Ветка препроцессора — #if USE_USD_SDK
141   Возвращает FUsdPrim{Impl->PxrUsdSkelSkinningQuery.Get().GetPrim()}
142   Ветка препроцессора — #else
143     Возвращает {}
```

<a id="sym-792303"></a>

## UE::FUsdSkelSkinningQuery::GetBlendShapeTargetsRel

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkinningQuery.cpp, строка 147 · function

```
UE::FUsdRelationship UE::FUsdSkelSkinningQuery::GetBlendShapeTargetsRel() const
```

AST · строки 147–154

```
149 Ветка препроцессора — #if USE_USD_SDK
150   Возвращает UE::FUsdRelationship{Impl->PxrUsdSkelSkinningQuery.Get().GetBlendShapeTargetsRel()}
151   Ветка препроцессора — #else
152     Возвращает {}
```

<a id="sym-792304"></a>

## UE::FUsdSkelSkinningQuery::GetBlendShapeOrder

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkinningQuery.cpp, строка 156 · function

```
bool UE::FUsdSkelSkinningQuery::GetBlendShapeOrder(TArray<FString> & BlendShapes) const
```

AST · строки 156–179

```
158 Объявляет — bool bResult = false;
160 Ветка препроцессора — #if USE_USD_SDK
161   Объявляет — pxr::VtArray<pxr::TfToken> UsdOrder;
163   Объявляет — FScopedUsdAllocs Allocs;
164   Записывает в bResult значение Impl->PxrUsdSkelSkinningQuery.Get().GetBlendShapeOrder(&UsdOrder)
165   Если (!bResult)
167     Возвращает bResult
171   Вызывает BlendShapes.Reset(UsdOrder.size())
172   Перебор — for (const pxr::TfToken& BlendShape : UsdOrder)
174     Вызывает BlendShapes.Add(UTF8_TO_TCHAR(BlendShape.GetString().c_str()))
178 Возвращает bResult
```

<a id="sym-792305"></a>

## UE::FUsdSkelSkinningQuery::GetGeomBindTransform

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdSkelSkinningQuery.cpp, строка 181 · function

```
FMatrix UE::FUsdSkelSkinningQuery::GetGeomBindTransform(double UsdTimeCode) const
```

AST · строки 181–197

```
183 Объявляет — FMatrix Result = FMatrix::Identity;
185 Ветка препроцессора — #if USE_USD_SDK
186   Объявляет — pxr::GfMatrix4d USDMatrix = Impl->PxrUsdSkelSkinningQuery.Get().GetGeomBindTransform(UsdTimeCode);
188   Записывает в Result значение FMatrix( FPlane(USDMatrix[0][0], USDMatrix[0][1], USDMatrix[0][2], USDMatrix[0][3]), FPlane(USDMatrix[1][0], USDMatrix[1][1], USDMatrix[1][2], USDMatrix[1][3]), FPlane(USDMatrix[2][0], USDMatrix[2][1], USDMatrix[2][2], USDMatrix[2][3]), FPlane(USDMatrix[3][0], USDMatrix[3][1], USDMatrix[3][2], USDMatrix[3][3]) )
196 Возвращает Result
```

<a id="sym-792306"></a>

## UE::Internal::FUsdStageImpl::FUsdStageImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 42 · prototype

```
UE::Internal::FUsdStageImpl::FUsdStageImpl()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-792307"></a>

## UE::Internal::FUsdStageImpl::FUsdStageImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 49 · function

```
UE::Internal::FUsdStageImpl::FUsdStageImpl(const PtrType & InUsdPtr)
```

AST · строки 49–59

```
50 Инициализирует — : UsdPtr(InUsdPtr)
52 Ветка препроцессора — #if defined(ENABLE_USD_DEBUG_PATH) && ENABLE_USD_DEBUG_PATH
53   Если (const PtrType& Ptr = GetInner())
55     Записывает в DebugRootLayerIdentifier значение FString{UTF8_TO_TCHAR(Ptr->GetRootLayer()->GetIdentifier().c_str())}
56     Записывает в DebugSessionLayerIdentifier значение FString{UTF8_TO_TCHAR(Ptr->GetSessionLayer()->GetIdentifier().c_str())}
```

<a id="sym-792308"></a>

## UE::Internal::FUsdStageImpl::FUsdStageImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 61 · function

```
UE::Internal::FUsdStageImpl::FUsdStageImpl(PtrType && InUsdPtr)
```

AST · строки 61–71

```
62 Инициализирует — : UsdPtr(MoveTemp(InUsdPtr))
64 Ветка препроцессора — #if defined(ENABLE_USD_DEBUG_PATH) && ENABLE_USD_DEBUG_PATH
65   Если (const PtrType& Ptr = GetInner())
67     Записывает в DebugRootLayerIdentifier значение FString{UTF8_TO_TCHAR(Ptr->GetRootLayer()->GetIdentifier().c_str())}
68     Записывает в DebugSessionLayerIdentifier значение FString{UTF8_TO_TCHAR(Ptr->GetSessionLayer()->GetIdentifier().c_str())}
```

<a id="sym-792309"></a>

## UE::Internal::FUsdStageImpl::GetInner

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 73 · function

```
PtrType & UE::Internal::FUsdStageImpl::GetInner()
```

Возвращает результат UsdPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 73–76

```
75 Возвращает UsdPtr.Get()
```

<a id="sym-792310"></a>

## UE::Internal::FUsdStageImpl::GetInner

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 78 · function

```
const PtrType & UE::Internal::FUsdStageImpl::GetInner() const
```

Возвращает результат UsdPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 78–81

```
80 Возвращает UsdPtr.Get()
```

<a id="sym-792311"></a>

## UE::FUsdStageBase::FUsdStageBase

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 88 · function

```
UE::FUsdStageBase::FUsdStageBase()
```

AST · строки 88–92

```
90 Объявляет — FScopedUnrealAllocs UnrealAllocs;
91 Записывает в Impl значение MakeUnique<Internal::FUsdStageImpl<PtrType>>()
```

<a id="sym-792312"></a>

## UE::FUsdStageBase::FUsdStageBase

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 95 · function

```
UE::FUsdStageBase::FUsdStageBase(const FUsdStage & Other)
```

AST · строки 95–98

```
96 Инициализирует — : Impl(MakeUnique<Internal::FUsdStageImpl<PtrType>>(Other.Impl->GetInner()))
97 Пустое тело функции.
```

<a id="sym-792313"></a>

## UE::FUsdStageBase::FUsdStageBase

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 101 · function

```
UE::FUsdStageBase::FUsdStageBase(FUsdStage && Other)
```

AST · строки 101–104

```
102 Инициализирует — : Impl(MakeUnique<Internal::FUsdStageImpl<PtrType>>(MoveTemp(Other.Impl->GetInner())))
103 Пустое тело функции.
```

<a id="sym-792314"></a>

## UE::FUsdStageBase::FUsdStageBase

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 107 · function

```
UE::FUsdStageBase::FUsdStageBase(const FUsdStageWeak & Other)
```

AST · строки 107–110

```
108 Инициализирует — : Impl(MakeUnique<Internal::FUsdStageImpl<PtrType>>(Other.Impl->GetInner()))
109 Пустое тело функции.
```

<a id="sym-792315"></a>

## UE::FUsdStageBase::FUsdStageBase

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 113 · function

```
UE::FUsdStageBase::FUsdStageBase(FUsdStageWeak && Other)
```

AST · строки 113–116

```
114 Инициализирует — : Impl(MakeUnique<Internal::FUsdStageImpl<PtrType>>(MoveTemp(Other.Impl->GetInner())))
115 Пустое тело функции.
```

<a id="sym-792316"></a>

## UE::FUsdStageBase::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 119 · function

```
FUsdStageBase<PtrType> & UE::FUsdStageBase::operator =(const FUsdStage & Other)
```

Границы Ctags · строки 119–124

```
121 Объявляет — FScopedUnrealAllocs UnrealAllocs;
122 Записывает в Impl значение MakeUnique<Internal::FUsdStageImpl<PtrType>>(Other.Impl->GetInner())
123 Возвращает *this
```

<a id="sym-792317"></a>

## UE::FUsdStageBase::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 127 · function

```
FUsdStageBase<PtrType> & UE::FUsdStageBase::operator =(FUsdStage && Other)
```

Границы Ctags · строки 127–132

```
129 Объявляет — FScopedUnrealAllocs UnrealAllocs;
130 Записывает в Impl значение MakeUnique<Internal::FUsdStageImpl<PtrType>>(MoveTemp(Other.Impl->GetInner()))
131 Возвращает *this
```

<a id="sym-792318"></a>

## UE::FUsdStageBase::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 135 · function

```
FUsdStageBase<PtrType> & UE::FUsdStageBase::operator =(const FUsdStageWeak & Other)
```

Границы Ctags · строки 135–140

```
137 Объявляет — FScopedUnrealAllocs UnrealAllocs;
138 Записывает в Impl значение MakeUnique<Internal::FUsdStageImpl<PtrType>>(Other.Impl->GetInner())
139 Возвращает *this
```

<a id="sym-792319"></a>

## UE::FUsdStageBase::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 143 · function

```
FUsdStageBase<PtrType> & UE::FUsdStageBase::operator =(FUsdStageWeak && Other)
```

Границы Ctags · строки 143–148

```
145 Объявляет — FScopedUnrealAllocs UnrealAllocs;
146 Записывает в Impl значение MakeUnique<Internal::FUsdStageImpl<PtrType>>(MoveTemp(Other.Impl->GetInner()))
147 Возвращает *this
```

<a id="sym-792320"></a>

## UE::FUsdStageBase::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 151 · function

```
UE::FUsdStageBase::operator bool() const
```

Границы Ctags · строки 151–154

```
153 Возвращает (bool)Impl->GetInner()
```

<a id="sym-792321"></a>

## UE::FUsdStageBase::operator ==

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 158 · function

```
bool UE::FUsdStageBase::operator ==(const FUsdStageBase<OtherPtrType> & Other) const
```

AST · строки 158–161

```
160 Возвращает Impl->GetInner() == Other.Impl->GetInner()
```

<a id="sym-792322"></a>

## UE::FUsdStageBase::~FUsdStageBase

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 169 · function

```
UE::FUsdStageBase::~FUsdStageBase()
```

AST · строки 169–173

```
171 Объявляет — FScopedUnrealAllocs UnrealAllocs;
172 Вызывает Impl.Reset()
```

<a id="sym-792323"></a>

## UE::FUsdStageBase::FUsdStageBase

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 178 · function

```
UE::FUsdStageBase::FUsdStageBase(const pxr::UsdStageRefPtr & InUsdPtr)
```

AST · строки 178–183

```
180 Объявляет — FScopedUnrealAllocs UnrealAllocs;
182 Записывает в Impl значение MakeUnique<Internal::FUsdStageImpl<PtrType>>(InUsdPtr)
```

<a id="sym-792324"></a>

## UE::FUsdStageBase::FUsdStageBase

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 186 · function

```
UE::FUsdStageBase::FUsdStageBase(pxr::UsdStageRefPtr && InUsdPtr)
```

AST · строки 186–191

```
188 Объявляет — FScopedUnrealAllocs UnrealAllocs;
190 Записывает в Impl значение MakeUnique<Internal::FUsdStageImpl<PtrType>>(InUsdPtr)
```

<a id="sym-792325"></a>

## UE::FUsdStageBase::FUsdStageBase

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 194 · function

```
UE::FUsdStageBase::FUsdStageBase(const pxr::UsdStageWeakPtr & InUsdPtr)
```

AST · строки 194–199

```
196 Объявляет — FScopedUnrealAllocs UnrealAllocs;
198 Записывает в Impl значение MakeUnique<Internal::FUsdStageImpl<PtrType>>(InUsdPtr)
```

<a id="sym-792326"></a>

## UE::FUsdStageBase::FUsdStageBase

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 202 · function

```
UE::FUsdStageBase::FUsdStageBase(pxr::UsdStageWeakPtr && InUsdPtr)
```

AST · строки 202–207

```
204 Объявляет — FScopedUnrealAllocs UnrealAllocs;
206 Записывает в Impl значение MakeUnique<Internal::FUsdStageImpl<PtrType>>(InUsdPtr)
```

<a id="sym-792327"></a>

## UE::FUsdStageBase::operator PtrType&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 210 · function

```
UE::FUsdStageBase::operator PtrType&()
```

Возвращает результат Impl->GetInner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 210–213

```
212 Возвращает Impl->GetInner()
```

<a id="sym-792328"></a>

## UE::FUsdStageBase::operator const PtrType&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 216 · function

```
UE::FUsdStageBase::operator const PtrType&() const
```

Возвращает результат Impl->GetInner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 216–219

```
218 Возвращает Impl->GetInner()
```

<a id="sym-792329"></a>

## UE::FUsdStageBase::operator pxr::UsdStageRefPtr

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 222 · function

```
UE::FUsdStageBase::operator pxr::UsdStageRefPtr() const
```

Возвращает результат Impl->GetInner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 222–225

```
224 Возвращает Impl->GetInner()
```

<a id="sym-792330"></a>

## UE::FUsdStageBase::operator pxr::UsdStageWeakPtr

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 228 · function

```
UE::FUsdStageBase::operator pxr::UsdStageWeakPtr() const
```

Возвращает результат Impl->GetInner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 228–231

```
230 Возвращает Impl->GetInner()
```

<a id="sym-792331"></a>

## UE::FUsdStageBase::LoadAndUnload

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 235 · function

```
void UE::FUsdStageBase::LoadAndUnload(const TSet<FSdfPath> & LoadSet,const TSet<FSdfPath> & UnloadSet,EUsdLoadPolicy Policy)
```

AST · строки 235–262

```
237 Ветка препроцессора — #if USE_USD_SDK
238   Если (PtrType& Ptr = Impl->GetInner())
240     Объявляет — FScopedUsdAllocs Allocs;
242     Объявляет — pxr::SdfPathSet UsdLoadSet;
243     Перебор — for (const FSdfPath& Path : LoadSet)
245       Вызывает UsdLoadSet.insert(static_cast<pxr::SdfPath>(Path))
248     Объявляет — pxr::SdfPathSet UsdUnloadSet;
249     Перебор — for (const FSdfPath& Path : UnloadSet)
251       Вызывает UsdUnloadSet.insert(static_cast<pxr::SdfPath>(Path))
254     Вызывает Ptr->LoadAndUnload( UsdLoadSet, UsdUnloadSet, Policy == EUsdLoadPolicy::UsdLoadWithDescendants ? pxr::UsdLoadPolicy::UsdLoadWithDescendants : pxr::UsdLoadPolicy::UsdLoadWithoutDescendants )
```

<a id="sym-792332"></a>

## UE::FUsdStageBase::GetRootLayer

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 265 · function

```
FSdfLayer UE::FUsdStageBase::GetRootLayer() const
```

AST · строки 265–274

```
267 Ветка препроцессора — #if USE_USD_SDK
268   Если (PtrType& Ptr = Impl->GetInner())
270     Возвращает FSdfLayer(Ptr->GetRootLayer())
273 Возвращает FSdfLayer()
```

<a id="sym-792333"></a>

## UE::FUsdStageBase::Export

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 277 · function

```
bool UE::FUsdStageBase::Export(const TCHAR * FileName,bool bAddSourceFileComment,const TMap<FString,FString> & FileFormatArguments) const
```

AST · строки 277–295

```
279 Ветка препроцессора — #if USE_USD_SDK
280   Если (PtrType& Ptr = Impl->GetInner())
282     Объявляет — FScopedUsdAllocs Allocs;
284     Объявляет — std::map<std::string, std::string> UsdFileFormatArguments;
285     Перебор — for (const TPair<FString, FString>& Pair : FileFormatArguments)
287       Вызывает UsdFileFormatArguments.insert({TCHAR_TO_UTF8(*Pair.Key), TCHAR_TO_UTF8(*Pair.Value)})
290     Возвращает Ptr->Export(TCHAR_TO_UTF8(FileName), bAddSourceFileComment, UsdFileFormatArguments)
294 Возвращает false
```

<a id="sym-792334"></a>

## UE::FUsdStageBase::GetSessionLayer

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 298 · function

```
FSdfLayer UE::FUsdStageBase::GetSessionLayer() const
```

AST · строки 298–308

```
300 Ветка препроцессора — #if USE_USD_SDK
301   Если (PtrType& Ptr = Impl->GetInner())
303     Возвращает FSdfLayer(Ptr->GetSessionLayer())
307 Возвращает FSdfLayer()
```

<a id="sym-792335"></a>

## UE::FUsdStageBase::HasLocalLayer

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 311 · function

```
bool UE::FUsdStageBase::HasLocalLayer(const FSdfLayer & Layer) const
```

AST · строки 311–321

```
313 Ветка препроцессора — #if USE_USD_SDK
314   Если (PtrType& Ptr = Impl->GetInner())
316     Возвращает Ptr->HasLocalLayer(pxr::SdfLayerRefPtr(Layer))
320 Возвращает false
```

<a id="sym-792336"></a>

## UE::FUsdStageBase::GetPseudoRoot

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 324 · function

```
FUsdPrim UE::FUsdStageBase::GetPseudoRoot() const
```

AST · строки 324–334

```
326 Ветка препроцессора — #if USE_USD_SDK
327   Если (PtrType& Ptr = Impl->GetInner())
329     Возвращает FUsdPrim(Ptr->GetPseudoRoot())
333 Возвращает FUsdPrim()
```

<a id="sym-792337"></a>

## UE::FUsdStageBase::GetDefaultPrim

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 337 · function

```
FUsdPrim UE::FUsdStageBase::GetDefaultPrim() const
```

AST · строки 337–347

```
339 Ветка препроцессора — #if USE_USD_SDK
340   Если (PtrType& Ptr = Impl->GetInner())
342     Возвращает FUsdPrim(Ptr->GetDefaultPrim())
346 Возвращает FUsdPrim()
```

<a id="sym-792338"></a>

## UE::FUsdStageBase::GetPrimAtPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 350 · function

```
FUsdPrim UE::FUsdStageBase::GetPrimAtPath(const FSdfPath & Path) const
```

AST · строки 350–360

```
352 Ветка препроцессора — #if USE_USD_SDK
353   Если (PtrType& Ptr = Impl->GetInner())
355     Возвращает FUsdPrim(Ptr->GetPrimAtPath(Path))
359 Возвращает FUsdPrim()
```

<a id="sym-792339"></a>

## UE::FUsdStageBase::IsEditTargetValid

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 363 · function

```
bool UE::FUsdStageBase::IsEditTargetValid() const
```

AST · строки 363–373

```
365 Ветка препроцессора — #if USE_USD_SDK
366   Если (PtrType& Ptr = Impl->GetInner())
368     Возвращает Ptr->GetEditTarget().IsValid()
372 Возвращает false
```

<a id="sym-792340"></a>

## UE::FUsdStageBase::SetEditTarget

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 376 · function

```
void UE::FUsdStageBase::SetEditTarget(const FSdfLayer & Layer)
```

AST · строки 376–389

```
378 Ветка препроцессора — #if USE_USD_SDK
379   Если (PtrType& Ptr = Impl->GetInner())
381     Объявляет — FScopedUsdAllocs UsdAllocs;
383     Объявляет — pxr::SdfLayerRefPtr LayerRef(Layer);
384     Объявляет — const pxr::UsdEditTarget EditTarget = Ptr->GetEditTargetForLocalLayer(LayerRef);
386     Вызывает Ptr->SetEditTarget(EditTarget)
```

<a id="sym-792341"></a>

## UE::FUsdStageBase::GetLayerStack

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 392 · function

```
TArray<UE::FSdfLayer> UE::FUsdStageBase::GetLayerStack(bool bIncludeSessionLayers) const
```

AST · строки 392–411

```
394 Объявляет — TArray<UE::FSdfLayer> Result;
395 Ветка препроцессора — #if USE_USD_SDK
396   Если (PtrType& Ptr = Impl->GetInner())
398     Объявляет — FScopedUsdAllocs UsdAllocs;
400     Объявляет — pxr::SdfLayerHandleVector LayerHandleVector = Ptr->GetLayerStack(bIncludeSessionLayers);
402     Вызывает Result.Reserve(LayerHandleVector.size())
404     Перебор — for (pxr::SdfLayerHandle Layer : LayerHandleVector)
406       Вызывает Result.Add(UE::FSdfLayer{Layer})
410 Возвращает Result
```

<a id="sym-792342"></a>

## UE::FUsdStageBase::GetUsedLayers

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 414 · function

```
TArray<UE::FSdfLayer> UE::FUsdStageBase::GetUsedLayers(bool bIncludeClipLayers) const
```

AST · строки 414–433

```
416 Объявляет — TArray<UE::FSdfLayer> Result;
417 Ветка препроцессора — #if USE_USD_SDK
418   Если (PtrType& Ptr = Impl->GetInner())
420     Объявляет — FScopedUsdAllocs UsdAllocs;
422     Объявляет — pxr::SdfLayerHandleVector LayerHandleVector = Ptr->GetUsedLayers(bIncludeClipLayers);
424     Вызывает Result.Reserve(LayerHandleVector.size())
426     Перебор — for (pxr::SdfLayerHandle Layer : LayerHandleVector)
428       Вызывает Result.Add(UE::FSdfLayer{Layer})
432 Возвращает Result
```

<a id="sym-792343"></a>

## UE::FUsdStageBase::MuteAndUnmuteLayers

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 436 · function

```
void UE::FUsdStageBase::MuteAndUnmuteLayers(const TArray<FString> & MuteLayers,const TArray<FString> & UnmuteLayers)
```

AST · строки 436–460

```
438 Ветка препроцессора — #if USE_USD_SDK
439   Если (PtrType& Ptr = Impl->GetInner())
441     Объявляет — FScopedUsdAllocs UsdAllocs;
443     Объявляет — std::vector<std::string> UsdMuteLayers;
444     Вызывает UsdMuteLayers.reserve(MuteLayers.Num())
445     Перебор — for (const FString& MuteLayer : MuteLayers)
447       Вызывает UsdMuteLayers.push_back(TCHAR_TO_UTF8(*MuteLayer))
450     Объявляет — std::vector<std::string> UsdUnmuteLayers;
451     Вызывает UsdUnmuteLayers.reserve(UnmuteLayers.Num())
452     Перебор — for (const FString& UnmuteLayer : UnmuteLayers)
454       Вызывает UsdUnmuteLayers.push_back(TCHAR_TO_UTF8(*UnmuteLayer))
457     Вызывает Ptr->MuteAndUnmuteLayers(UsdMuteLayers, UsdUnmuteLayers)
```

<a id="sym-792344"></a>

## UE::FUsdStageBase::IsLayerMuted

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 463 · function

```
bool UE::FUsdStageBase::IsLayerMuted(const FString & LayerIdentifier) const
```

AST · строки 463–475

```
465 Ветка препроцессора — #if USE_USD_SDK
466   Если (PtrType& Ptr = Impl->GetInner())
468     Объявляет — FScopedUsdAllocs UsdAllocs;
470     Возвращает Ptr->IsLayerMuted(TCHAR_TO_UTF8(*LayerIdentifier))
474 Возвращает false
```

<a id="sym-792345"></a>

## UE::FUsdStageBase::GetEditTarget

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 478 · function

```
FSdfLayer UE::FUsdStageBase::GetEditTarget() const
```

AST · строки 478–491

```
480 Ветка препроцессора — #if USE_USD_SDK
481   Если (PtrType& Ptr = Impl->GetInner())
483     Если (IsEditTargetValid())
485       Возвращает FSdfLayer(Ptr->GetEditTarget().GetLayer())
490 Возвращает FSdfLayer()
```

<a id="sym-792346"></a>

## UE::FUsdStageBase::GetMetadata

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 494 · function

```
bool UE::FUsdStageBase::GetMetadata(const TCHAR * Key,UE::FVtValue & Value) const
```

AST · строки 494–504

```
496 Ветка препроцессора — #if USE_USD_SDK
497   Если (PtrType& Ptr = Impl->GetInner())
499     Возвращает Ptr->GetMetadata(pxr::TfToken{TCHAR_TO_UTF8(Key)}, &Value.GetUsdValue())
503 Возвращает false
```

<a id="sym-792347"></a>

## UE::FUsdStageBase::HasMetadata

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 507 · function

```
bool UE::FUsdStageBase::HasMetadata(const TCHAR * Key) const
```

AST · строки 507–517

```
509 Ветка препроцессора — #if USE_USD_SDK
510   Если (PtrType& Ptr = Impl->GetInner())
512     Возвращает Ptr->HasMetadata(pxr::TfToken{TCHAR_TO_UTF8(Key)})
516 Возвращает false
```

<a id="sym-792348"></a>

## UE::FUsdStageBase::SetMetadata

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 520 · function

```
bool UE::FUsdStageBase::SetMetadata(const TCHAR * Key,const UE::FVtValue & Value) const
```

AST · строки 520–530

```
522 Ветка препроцессора — #if USE_USD_SDK
523   Если (PtrType& Ptr = Impl->GetInner())
525     Возвращает Ptr->SetMetadata(pxr::TfToken{TCHAR_TO_UTF8(Key)}, Value.GetUsdValue())
529 Возвращает false
```

<a id="sym-792349"></a>

## UE::FUsdStageBase::ClearMetadata

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 533 · function

```
bool UE::FUsdStageBase::ClearMetadata(const TCHAR * Key) const
```

AST · строки 533–543

```
535 Ветка препроцессора — #if USE_USD_SDK
536   Если (PtrType& Ptr = Impl->GetInner())
538     Возвращает Ptr->ClearMetadata(pxr::TfToken{TCHAR_TO_UTF8(Key)})
542 Возвращает false
```

<a id="sym-792350"></a>

## UE::FUsdStageBase::GetStartTimeCode

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 546 · function

```
double UE::FUsdStageBase::GetStartTimeCode() const
```

AST · строки 546–556

```
548 Ветка препроцессора — #if USE_USD_SDK
549   Если (PtrType& Ptr = Impl->GetInner())
551     Возвращает Ptr->GetStartTimeCode()
555 Возвращает 0.0
```

<a id="sym-792351"></a>

## UE::FUsdStageBase::GetEndTimeCode

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 559 · function

```
double UE::FUsdStageBase::GetEndTimeCode() const
```

AST · строки 559–569

```
561 Ветка препроцессора — #if USE_USD_SDK
562   Если (PtrType& Ptr = Impl->GetInner())
564     Возвращает Ptr->GetEndTimeCode()
568 Возвращает 0.0
```

<a id="sym-792352"></a>

## UE::FUsdStageBase::SetStartTimeCode

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 572 · function

```
void UE::FUsdStageBase::SetStartTimeCode(double TimeCode)
```

AST · строки 572–583

```
574 Ветка препроцессора — #if USE_USD_SDK
575   Если (PtrType& Ptr = Impl->GetInner())
577     Если (!FMath::IsNearlyEqual(TimeCode, Ptr->GetStartTimeCode()) || !Ptr->HasAuthoredTimeCodeRange())
579       Вызывает Ptr->SetStartTimeCode(TimeCode)
```

<a id="sym-792353"></a>

## UE::FUsdStageBase::SetEndTimeCode

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 586 · function

```
void UE::FUsdStageBase::SetEndTimeCode(double TimeCode)
```

AST · строки 586–597

```
588 Ветка препроцессора — #if USE_USD_SDK
589   Если (PtrType& Ptr = Impl->GetInner())
591     Если (!FMath::IsNearlyEqual(TimeCode, Ptr->GetEndTimeCode()) || !Ptr->HasAuthoredTimeCodeRange())
593       Вызывает Ptr->SetEndTimeCode(TimeCode)
```

<a id="sym-792354"></a>

## UE::FUsdStageBase::GetTimeCodesPerSecond

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 600 · function

```
double UE::FUsdStageBase::GetTimeCodesPerSecond() const
```

AST · строки 600–610

```
602 Ветка препроцессора — #if USE_USD_SDK
603   Если (PtrType& Ptr = Impl->GetInner())
605     Возвращает Ptr->GetTimeCodesPerSecond()
609 Возвращает 24.0
```

<a id="sym-792355"></a>

## UE::FUsdStageBase::SetTimeCodesPerSecond

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 613 · function

```
void UE::FUsdStageBase::SetTimeCodesPerSecond(double TimeCodesPerSecond)
```

AST · строки 613–624

```
615 Ветка препроцессора — #if USE_USD_SDK
616   Если (PtrType& Ptr = Impl->GetInner())
618     Объявляет — FScopedUsdAllocs Allocs;
620     Объявляет — pxr::UsdEditContext EditContext(Ptr, Ptr->GetRootLayer());
621     Вызывает Ptr->SetTimeCodesPerSecond(TimeCodesPerSecond)
```

<a id="sym-792356"></a>

## UE::FUsdStageBase::GetFramesPerSecond

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 627 · function

```
double UE::FUsdStageBase::GetFramesPerSecond() const
```

AST · строки 627–637

```
629 Ветка препроцессора — #if USE_USD_SDK
630   Если (PtrType& Ptr = Impl->GetInner())
632     Возвращает Ptr->GetFramesPerSecond()
636 Возвращает 24.0
```

<a id="sym-792357"></a>

## UE::FUsdStageBase::SetFramesPerSecond

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 640 · function

```
void UE::FUsdStageBase::SetFramesPerSecond(double FramesPerSecond)
```

AST · строки 640–651

```
642 Ветка препроцессора — #if USE_USD_SDK
643   Если (PtrType& Ptr = Impl->GetInner())
645     Объявляет — FScopedUsdAllocs Allocs;
647     Объявляет — pxr::UsdEditContext EditContext(Ptr, Ptr->GetRootLayer());
648     Вызывает Ptr->SetFramesPerSecond(FramesPerSecond)
```

<a id="sym-792358"></a>

## UE::FUsdStageBase::SetInterpolationType

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 654 · function

```
void UE::FUsdStageBase::SetInterpolationType(EUsdInterpolationType InterpolationType)
```

AST · строки 654–666

```
656 Ветка препроцессора — #if USE_USD_SDK
657   Если (PtrType& Ptr = Impl->GetInner())
659     Объявляет — FScopedUsdAllocs Allocs;
661     Вызывает Ptr->SetInterpolationType( InterpolationType == EUsdInterpolationType::Held ? pxr::UsdInterpolationTypeHeld : pxr::UsdInterpolationTypeLinear )
```

<a id="sym-792359"></a>

## UE::FUsdStageBase::GetInterpolationType

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 669 · function

```
EUsdInterpolationType UE::FUsdStageBase::GetInterpolationType() const
```

AST · строки 669–682

```
671 Ветка препроцессора — #if USE_USD_SDK
672   Если (PtrType& Ptr = Impl->GetInner())
674     Если (Ptr->GetInterpolationType() == pxr::UsdInterpolationTypeHeld)
676       Возвращает EUsdInterpolationType::Held
681 Возвращает EUsdInterpolationType::Linear
```

<a id="sym-792360"></a>

## UE::FUsdStageBase::SetDefaultPrim

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 685 · function

```
void UE::FUsdStageBase::SetDefaultPrim(const FUsdPrim & Prim)
```

AST · строки 685–693

```
687 Ветка препроцессора — #if USE_USD_SDK
688   Если (PtrType& Ptr = Impl->GetInner())
690     Вызывает Ptr->SetDefaultPrim(Prim)
```

<a id="sym-792361"></a>

## UE::FUsdStageBase::OverridePrim

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 696 · function

```
FUsdPrim UE::FUsdStageBase::OverridePrim(const FSdfPath & Path)
```

AST · строки 696–706

```
698 Ветка препроцессора — #if USE_USD_SDK
699   Если (PtrType& Ptr = Impl->GetInner())
701     Возвращает FUsdPrim(Ptr->OverridePrim(Path))
705 Возвращает FUsdPrim()
```

<a id="sym-792362"></a>

## UE::FUsdStageBase::DefinePrim

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 709 · function

```
FUsdPrim UE::FUsdStageBase::DefinePrim(const FSdfPath & Path,const TCHAR * TypeName)
```

AST · строки 709–719

```
711 Ветка препроцессора — #if USE_USD_SDK
712   Если (PtrType& Ptr = Impl->GetInner())
714     Возвращает FUsdPrim(Ptr->DefinePrim(Path, pxr::TfToken(TCHAR_TO_UTF8(TypeName))))
718 Возвращает FUsdPrim()
```

<a id="sym-792363"></a>

## UE::FUsdStageBase::CreateClassPrim

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 722 · function

```
FUsdPrim UE::FUsdStageBase::CreateClassPrim(const FSdfPath & RootPrimPath)
```

AST · строки 722–732

```
724 Ветка препроцессора — #if USE_USD_SDK
725   Если (PtrType& Ptr = Impl->GetInner())
727     Возвращает FUsdPrim(Ptr->CreateClassPrim(RootPrimPath))
731 Возвращает FUsdPrim()
```

<a id="sym-792364"></a>

## UE::FUsdStageBase::RemovePrim

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdStage.cpp, строка 735 · function

```
bool UE::FUsdStageBase::RemovePrim(const FSdfPath & Path)
```

AST · строки 735–745

```
737 Ветка препроцессора — #if USE_USD_SDK
738   Если (PtrType& Ptr = Impl->GetInner())
740     Возвращает Ptr->RemovePrim(Path)
744 Возвращает false
```

<a id="sym-792365"></a>

## UE::Internal::FUsdTypedImpl::FUsdTypedImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdTyped.cpp, строка 23 · prototype

```
UE::Internal::FUsdTypedImpl::FUsdTypedImpl()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-792366"></a>

## UE::Internal::FUsdTypedImpl::FUsdTypedImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdTyped.cpp, строка 26 · function

```
UE::Internal::FUsdTypedImpl::FUsdTypedImpl(const pxr::UsdTyped & InUsdTyped)
```

AST · строки 26–29

```
27 Инициализирует — : PxrUsdTyped(InUsdTyped)
28 Пустое тело функции.
```

<a id="sym-792367"></a>

## UE::Internal::FUsdTypedImpl::FUsdTypedImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdTyped.cpp, строка 31 · function

```
UE::Internal::FUsdTypedImpl::FUsdTypedImpl(pxr::UsdTyped && InUsdTyped)
```

AST · строки 31–34

```
32 Инициализирует — : PxrUsdTyped(MoveTemp(InUsdTyped))
33 Пустое тело функции.
```

<a id="sym-792368"></a>

## UE::Internal::FUsdTypedImpl::FUsdTypedImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdTyped.cpp, строка 36 · function

```
UE::Internal::FUsdTypedImpl::FUsdTypedImpl(const pxr::UsdPrim & InUsdPrim)
```

AST · строки 36–39

```
37 Инициализирует — : PxrUsdTyped(pxr::UsdTyped(InUsdPrim))
38 Пустое тело функции.
```

<a id="sym-792369"></a>

## UE::FUsdTyped::FUsdTyped

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdTyped.cpp, строка 46 · function

```
UE::FUsdTyped::FUsdTyped()
```

AST · строки 46–50

```
48 Объявляет — FScopedUnrealAllocs UnrealAllocs;
49 Записывает в Impl значение MakeUnique<Internal::FUsdTypedImpl>()
```

<a id="sym-792370"></a>

## UE::FUsdTyped::FUsdTyped

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdTyped.cpp, строка 52 · function

```
UE::FUsdTyped::FUsdTyped(const FUsdTyped & Other)
```

AST · строки 52–58

```
54 Ветка препроцессора — #if USE_USD_SDK
55   Объявляет — FScopedUnrealAllocs UnrealAllocs;
56   Записывает в Impl значение MakeUnique<Internal::FUsdTypedImpl>(Other.Impl->PxrUsdTyped.Get())
```

<a id="sym-792371"></a>

## UE::FUsdTyped::FUsdTyped

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdTyped.cpp, строка 60 · prototype

```
UE::FUsdTyped::FUsdTyped(FUsdTyped && Other)
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-792372"></a>

## UE::FUsdTyped::FUsdTyped

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdTyped.cpp, строка 62 · function

```
UE::FUsdTyped::FUsdTyped(const FUsdPrim & Prim)
```

AST · строки 62–68

```
64 Ветка препроцессора — #if USE_USD_SDK
65   Объявляет — FScopedUnrealAllocs UnrealAllocs;
66   Записывает в Impl значение MakeUnique<Internal::FUsdTypedImpl>(Prim)
```

<a id="sym-792373"></a>

## UE::FUsdTyped::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdTyped.cpp, строка 70 · function

```
FUsdTyped & UE::FUsdTyped::operator =(const FUsdTyped & Other)
```

Границы Ctags · строки 70–77

```
72 Ветка препроцессора — #if USE_USD_SDK
73   Объявляет — FScopedUnrealAllocs UnrealAllocs;
74   Записывает в Impl значение MakeUnique<Internal::FUsdTypedImpl>(Other.Impl->PxrUsdTyped.Get())
76 Возвращает *this
```

<a id="sym-792374"></a>

## UE::FUsdTyped::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdTyped.cpp, строка 79 · function

```
FUsdTyped & UE::FUsdTyped::operator =(FUsdTyped && Other)
```

Границы Ctags · строки 79–85

```
81 Объявляет — FScopedUnrealAllocs UnrealAllocs;
82 Записывает в Impl значение MoveTemp(Other.Impl)
84 Возвращает *this
```

<a id="sym-792375"></a>

## UE::FUsdTyped::~FUsdTyped

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdTyped.cpp, строка 87 · function

```
UE::FUsdTyped::~FUsdTyped()
```

AST · строки 87–91

```
89 Объявляет — FScopedUnrealAllocs UnrealAllocs;
90 Вызывает Impl.Reset()
```

<a id="sym-792376"></a>

## UE::FUsdTyped::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdTyped.cpp, строка 93 · function

```
UE::FUsdTyped::operator bool() const
```

Границы Ctags · строки 93–100

```
95 Ветка препроцессора — #if USE_USD_SDK
96   Возвращает (bool)Impl->PxrUsdTyped.Get()
97   Ветка препроцессора — #else
98     Возвращает false
```

<a id="sym-792377"></a>

## UE::FUsdTyped::FUsdTyped

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdTyped.cpp, строка 103 · function

```
UE::FUsdTyped::FUsdTyped(const pxr::UsdTyped & InUsdTyped)
```

AST · строки 103–107

```
105 Объявляет — FScopedUnrealAllocs UnrealAllocs;
106 Записывает в Impl значение MakeUnique<Internal::FUsdTypedImpl>(InUsdTyped)
```

<a id="sym-792378"></a>

## UE::FUsdTyped::FUsdTyped

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdTyped.cpp, строка 109 · function

```
UE::FUsdTyped::FUsdTyped(pxr::UsdTyped && InUsdTyped)
```

AST · строки 109–113

```
111 Объявляет — FScopedUnrealAllocs UnrealAllocs;
112 Записывает в Impl значение MakeUnique<Internal::FUsdTypedImpl>(MoveTemp(InUsdTyped))
```

<a id="sym-792379"></a>

## UE::FUsdTyped::FUsdTyped

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdTyped.cpp, строка 115 · function

```
UE::FUsdTyped::FUsdTyped(const pxr::UsdPrim & Prim)
```

AST · строки 115–119

```
117 Объявляет — FScopedUnrealAllocs UnrealAllocs;
118 Записывает в Impl значение MakeUnique<Internal::FUsdTypedImpl>(Prim)
```

<a id="sym-792380"></a>

## UE::FUsdTyped::operator pxr::UsdTyped&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdTyped.cpp, строка 121 · function

```
UE::FUsdTyped::operator pxr::UsdTyped&()
```

Возвращает результат Impl->PxrUsdTyped.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 121–124

```
123 Возвращает Impl->PxrUsdTyped.Get()
```

<a id="sym-792381"></a>

## UE::FUsdTyped::operator const pxr::UsdTyped&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdTyped.cpp, строка 126 · function

```
UE::FUsdTyped::operator const pxr::UsdTyped&() const
```

Возвращает результат Impl->PxrUsdTyped.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 126–129

```
128 Возвращает Impl->PxrUsdTyped.Get()
```

<a id="sym-792382"></a>

## UE::FUsdTyped::GetPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdTyped.cpp, строка 132 · function

```
FSdfPath UE::FUsdTyped::GetPath() const
```

AST · строки 132–139

```
134 Ветка препроцессора — #if USE_USD_SDK
135   Возвращает FSdfPath(Impl->PxrUsdTyped.Get().GetPath())
136   Ветка препроцессора — #else
137     Возвращает FSdfPath()
```

<a id="sym-792383"></a>

## UE::FUsdTyped::GetPrim

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdTyped.cpp, строка 141 · function

```
FUsdPrim UE::FUsdTyped::GetPrim() const
```

AST · строки 141–148

```
143 Ветка препроцессора — #if USE_USD_SDK
144   Возвращает FUsdPrim(Impl->PxrUsdTyped.Get().GetPrim())
145   Ветка препроцессора — #else
146     Возвращает FUsdPrim()
```

<a id="sym-792384"></a>

## UE::Internal::FUsdVariantSetImpl::FUsdVariantSetImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 27 · prototype

```
UE::Internal::FUsdVariantSetImpl::FUsdVariantSetImpl()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-792385"></a>

## UE::Internal::FUsdVariantSetImpl::FUsdVariantSetImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 30 · function

```
UE::Internal::FUsdVariantSetImpl::FUsdVariantSetImpl(const pxr::UsdVariantSet & InUsdVariantSet)
```

AST · строки 30–34

```
31 Инициализирует — : PxrUsdPrim(InUsdVariantSet.GetPrim()) , VariantSetName(InUsdVariantSet.GetName())
33 Пустое тело функции.
```

<a id="sym-792386"></a>

## UE::Internal::FUsdVariantSetImpl::FUsdVariantSetImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 36 · function

```
UE::Internal::FUsdVariantSetImpl::FUsdVariantSetImpl(pxr::UsdVariantSet && InUsdVariantSet)
```

AST · строки 36–40

```
37 Инициализирует — : PxrUsdPrim(InUsdVariantSet.GetPrim()) , VariantSetName(InUsdVariantSet.GetName())
39 Пустое тело функции.
```

<a id="sym-792387"></a>

## UE::Internal::FUsdVariantSetImpl::FUsdVariantSetImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 42 · function

```
UE::Internal::FUsdVariantSetImpl::FUsdVariantSetImpl(const pxr::UsdPrim & InUsdPrim,const std::string & InVariantSetName)
```

AST · строки 42–46

```
43 Инициализирует — : PxrUsdPrim(InUsdPrim) , VariantSetName(InVariantSetName)
45 Пустое тело функции.
```

<a id="sym-792388"></a>

## UE::Internal::FUsdVariantSetImpl::GetInner

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 48 · function

```
pxr::UsdVariantSet UE::Internal::FUsdVariantSetImpl::GetInner()
```

AST · строки 48–52

```
50 Объявляет — FScopedUsdAllocs UsdAllocs;
51 Возвращает PxrUsdPrim.Get().GetVariantSet(VariantSetName)
```

<a id="sym-792389"></a>

## UE::Internal::FUsdVariantSetsImpl::FUsdVariantSetsImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 64 · prototype

```
UE::Internal::FUsdVariantSetsImpl::FUsdVariantSetsImpl()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-792390"></a>

## UE::Internal::FUsdVariantSetsImpl::FUsdVariantSetsImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 67 · function

```
UE::Internal::FUsdVariantSetsImpl::FUsdVariantSetsImpl(const pxr::UsdPrim & InUsdPrim)
```

AST · строки 67–70

```
68 Инициализирует — : PxrUsdPrim(InUsdPrim)
69 Пустое тело функции.
```

<a id="sym-792391"></a>

## UE::Internal::FUsdVariantSetsImpl::GetInner

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 72 · function

```
pxr::UsdVariantSets UE::Internal::FUsdVariantSetsImpl::GetInner()
```

AST · строки 72–76

```
74 Объявляет — FScopedUsdAllocs UsdAllocs;
75 Возвращает PxrUsdPrim.Get().GetVariantSets()
```

<a id="sym-792392"></a>

## UE::FUsdVariantSet::FUsdVariantSet

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 89 · function

```
UE::FUsdVariantSet::FUsdVariantSet()
```

AST · строки 89–92

```
91 Записывает в Impl значение MakeUnique<Internal::FUsdVariantSetImpl>()
```

<a id="sym-792393"></a>

## UE::FUsdVariantSet::FUsdVariantSet

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 94 · function

```
UE::FUsdVariantSet::FUsdVariantSet(const FUsdVariantSet & Other)
```

AST · строки 94–99

```
96 Ветка препроцессора — #if USE_USD_SDK
97   Записывает в Impl значение MakeUnique<Internal::FUsdVariantSetImpl>(Other.Impl->PxrUsdPrim.Get(), Other.Impl->VariantSetName)
```

<a id="sym-792394"></a>

## UE::FUsdVariantSet::FUsdVariantSet

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 101 · prototype

```
UE::FUsdVariantSet::FUsdVariantSet(FUsdVariantSet && Other)
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-792395"></a>

## UE::FUsdVariantSet::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 103 · function

```
FUsdVariantSet & UE::FUsdVariantSet::operator =(const FUsdVariantSet & Other)
```

Границы Ctags · строки 103–110

```
105 Ветка препроцессора — #if USE_USD_SDK
106   Записывает в Impl значение MakeUnique<Internal::FUsdVariantSetImpl>(Other.Impl->PxrUsdPrim.Get(), Other.Impl->VariantSetName)
109 Возвращает *this
```

<a id="sym-792396"></a>

## UE::FUsdVariantSet::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 112 · function

```
FUsdVariantSet & UE::FUsdVariantSet::operator =(FUsdVariantSet && Other)
```

Границы Ctags · строки 112–117

```
114 Записывает в Impl значение MoveTemp(Other.Impl)
116 Возвращает *this
```

<a id="sym-792397"></a>

## UE::FUsdVariantSet::~FUsdVariantSet

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 119 · function

```
UE::FUsdVariantSet::~FUsdVariantSet()
```

Передаёт управление Impl.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает Impl.Reset()
```

<a id="sym-792398"></a>

## UE::FUsdVariantSet::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 124 · function

```
UE::FUsdVariantSet::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 124–127

```
126 Возвращает IsValid()
```

<a id="sym-792399"></a>

## UE::FUsdVariantSet::FUsdVariantSet

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 130 · function

```
UE::FUsdVariantSet::FUsdVariantSet(const pxr::UsdVariantSet & InUsdVariantSet)
```

AST · строки 130–133

```
132 Записывает в Impl значение MakeUnique<Internal::FUsdVariantSetImpl>(InUsdVariantSet)
```

<a id="sym-792400"></a>

## UE::FUsdVariantSet::FUsdVariantSet

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 135 · function

```
UE::FUsdVariantSet::FUsdVariantSet(pxr::UsdVariantSet && InUsdVariantSet)
```

AST · строки 135–138

```
137 Записывает в Impl значение MakeUnique<Internal::FUsdVariantSetImpl>(MoveTemp(InUsdVariantSet))
```

<a id="sym-792401"></a>

## UE::FUsdVariantSet::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 140 · function

```
FUsdVariantSet & UE::FUsdVariantSet::operator =(const pxr::UsdVariantSet & InUsdVariantSet)
```

Границы Ctags · строки 140–144

```
142 Записывает в Impl значение MakeUnique<Internal::FUsdVariantSetImpl>(InUsdVariantSet)
143 Возвращает *this
```

<a id="sym-792402"></a>

## UE::FUsdVariantSet::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 146 · function

```
FUsdVariantSet & UE::FUsdVariantSet::operator =(pxr::UsdVariantSet && InUsdVariantSet)
```

Границы Ctags · строки 146–150

```
148 Записывает в Impl значение MakeUnique<Internal::FUsdVariantSetImpl>(MoveTemp(InUsdVariantSet))
149 Возвращает *this
```

<a id="sym-792403"></a>

## UE::FUsdVariantSet::operator pxr::UsdVariantSet

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 152 · function

```
UE::FUsdVariantSet::operator pxr::UsdVariantSet()
```

Возвращает результат Impl->GetInner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 152–155

```
154 Возвращает Impl->GetInner()
```

<a id="sym-792404"></a>

## UE::FUsdVariantSet::operator const pxr::UsdVariantSet

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 157 · function

```
UE::FUsdVariantSet::operator const pxr::UsdVariantSet() const
```

Возвращает результат Impl->GetInner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 157–160

```
159 Возвращает Impl->GetInner()
```

<a id="sym-792405"></a>

## UE::FUsdVariantSet::FUsdVariantSet

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 163 · function

```
UE::FUsdVariantSet::FUsdVariantSet(const pxr::UsdPrim & InPrim,const std::string & InVariantSetName)
```

AST · строки 163–166

```
165 Записывает в Impl значение MakeUnique<Internal::FUsdVariantSetImpl>(InPrim, InVariantSetName)
```

<a id="sym-792406"></a>

## UE::FUsdVariantSet::AddVariant

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 169 · function

```
bool UE::FUsdVariantSet::AddVariant(const FString & VariantName,EUsdListPosition Position)
```

AST · строки 169–184

```
171 Ветка препроцессора — #if USE_USD_SDK
172   Объявляет — FScopedUsdAllocs UsdAllocs;
174   Объявляет — pxr::UsdVariantSet UsdVariantSet = Impl->GetInner();
175   Если (UsdVariantSet.IsValid())
177     Объявляет — const std::string UsdVariantName(TCHAR_TO_UTF8(*VariantName));
179     Возвращает UsdVariantSet.AddVariant(UsdVariantName, static_cast<pxr::UsdListPosition>(Position))
183 Возвращает false
```

<a id="sym-792407"></a>

## UE::FUsdVariantSet::GetVariantNames

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 186 · function

```
TArray<FString> UE::FUsdVariantSet::GetVariantNames() const
```

AST · строки 186–212

```
188 Объявляет — TArray<FString> VariantNames;
190 Ветка препроцессора — #if USE_USD_SDK
191   Объявляет — FScopedUsdAllocs UsdAllocs;
193   Объявляет — pxr::UsdVariantSet UsdVariantSet = Impl->GetInner();
194   Если (UsdVariantSet.IsValid())
196     Объявляет — const std::vector<std::string> UsdVariantNames = UsdVariantSet.GetVariantNames();
197     Если (UsdVariantNames.empty())
199       Возвращает VariantNames
202     Вызывает VariantNames.Reserve(UsdVariantNames.size())
204     Перебор — for (const std::string& UsdVariantName : UsdVariantNames)
206       Вызывает VariantNames.Emplace(UTF8_TO_TCHAR(UsdVariantName.c_str()))
211 Возвращает VariantNames
```

<a id="sym-792408"></a>

## UE::FUsdVariantSet::HasAuthoredVariant

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 214 · function

```
bool UE::FUsdVariantSet::HasAuthoredVariant(const FString & VariantName) const
```

AST · строки 214–229

```
216 Ветка препроцессора — #if USE_USD_SDK
217   Объявляет — FScopedUsdAllocs UsdAllocs;
219   Объявляет — pxr::UsdVariantSet UsdVariantSet = Impl->GetInner();
220   Если (UsdVariantSet.IsValid())
222     Объявляет — const std::string UsdVariantName(TCHAR_TO_UTF8(*VariantName));
224     Возвращает UsdVariantSet.HasAuthoredVariant(UsdVariantName)
228 Возвращает false
```

<a id="sym-792409"></a>

## UE::FUsdVariantSet::GetVariantSelection

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 231 · function

```
FString UE::FUsdVariantSet::GetVariantSelection() const
```

AST · строки 231–246

```
233 Ветка препроцессора — #if USE_USD_SDK
234   Объявляет — FScopedUsdAllocs UsdAllocs;
236   Объявляет — pxr::UsdVariantSet UsdVariantSet = Impl->GetInner();
237   Если (UsdVariantSet.IsValid())
239     Объявляет — const std::string UsdVariantSelection = UsdVariantSet.GetVariantSelection();
241     Возвращает FString(UTF8_TO_TCHAR(UsdVariantSelection.c_str()))
245 Возвращает FString{}
```

<a id="sym-792410"></a>

## UE::FUsdVariantSet::HasAuthoredVariantSelection

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 248 · function

```
bool UE::FUsdVariantSet::HasAuthoredVariantSelection(FString * Value) const
```

AST · строки 248–269

```
250 Ветка препроцессора — #if USE_USD_SDK
251   Объявляет — FScopedUsdAllocs UsdAllocs;
253   Объявляет — pxr::UsdVariantSet UsdVariantSet = Impl->GetInner();
254   Если (UsdVariantSet.IsValid())
256     Объявляет — std::string UsdValue;
257     Объявляет — bool bResult = UsdVariantSet.HasAuthoredVariantSelection(&UsdValue);
259     Если (Value != nullptr)
261       Записывает в *Value значение UTF8_TO_TCHAR(UsdValue.c_str())
264     Возвращает bResult
268 Возвращает false
```

<a id="sym-792411"></a>

## UE::FUsdVariantSet::SetVariantSelection

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 271 · function

```
bool UE::FUsdVariantSet::SetVariantSelection(const FString & VariantName)
```

AST · строки 271–286

```
273 Ветка препроцессора — #if USE_USD_SDK
274   Объявляет — FScopedUsdAllocs UsdAllocs;
276   Объявляет — pxr::UsdVariantSet UsdVariantSet = Impl->GetInner();
277   Если (UsdVariantSet.IsValid())
279     Объявляет — const std::string UsdVariantName(TCHAR_TO_UTF8(*VariantName));
281     Возвращает UsdVariantSet.SetVariantSelection(UsdVariantName)
285 Возвращает false
```

<a id="sym-792412"></a>

## UE::FUsdVariantSet::ClearVariantSelection

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 288 · function

```
bool UE::FUsdVariantSet::ClearVariantSelection()
```

AST · строки 288–301

```
290 Ветка препроцессора — #if USE_USD_SDK
291   Объявляет — FScopedUsdAllocs UsdAllocs;
293   Объявляет — pxr::UsdVariantSet UsdVariantSet = Impl->GetInner();
294   Если (UsdVariantSet.IsValid())
296     Возвращает UsdVariantSet.ClearVariantSelection()
300 Возвращает false
```

<a id="sym-792413"></a>

## UE::FUsdVariantSet::BlockVariantSelection

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 303 · function

```
bool UE::FUsdVariantSet::BlockVariantSelection()
```

AST · строки 303–316

```
305 Ветка препроцессора — #if USE_USD_SDK
306   Объявляет — FScopedUsdAllocs UsdAllocs;
308   Объявляет — pxr::UsdVariantSet UsdVariantSet = Impl->GetInner();
309   Если (UsdVariantSet.IsValid())
311     Возвращает UsdVariantSet.BlockVariantSelection()
315 Возвращает false
```

<a id="sym-792414"></a>

## UE::FUsdVariantSet::GetPrim

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 318 · function

```
FUsdPrim UE::FUsdVariantSet::GetPrim() const
```

AST · строки 318–331

```
320 Ветка препроцессора — #if USE_USD_SDK
321   Объявляет — FScopedUsdAllocs UsdAllocs;
323   Объявляет — pxr::UsdVariantSet UsdVariantSet = Impl->GetInner();
324   Если (UsdVariantSet.IsValid())
326     Возвращает FUsdPrim(UsdVariantSet.GetPrim())
330 Возвращает FUsdPrim{}
```

<a id="sym-792415"></a>

## UE::FUsdVariantSet::GetName

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 333 · function

```
FString UE::FUsdVariantSet::GetName() const
```

AST · строки 333–348

```
335 Ветка препроцессора — #if USE_USD_SDK
336   Объявляет — FScopedUsdAllocs UsdAllocs;
338   Объявляет — pxr::UsdVariantSet UsdVariantSet = Impl->GetInner();
339   Если (UsdVariantSet.IsValid())
341     Объявляет — const std::string UsdVariantName = UsdVariantSet.GetName();
343     Возвращает FString(UTF8_TO_TCHAR(UsdVariantName.c_str()))
347 Возвращает FString{}
```

<a id="sym-792416"></a>

## UE::FUsdVariantSet::IsValid

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 350 · function

```
bool UE::FUsdVariantSet::IsValid() const
```

AST · строки 350–357

```
352 Ветка препроцессора — #if USE_USD_SDK
353   Возвращает Impl->GetInner().IsValid()
354   Ветка препроцессора — #else
355     Возвращает false
```

<a id="sym-792417"></a>

## UE::FUsdVariantSets::FUsdVariantSets

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 361 · function

```
UE::FUsdVariantSets::FUsdVariantSets()
```

AST · строки 361–364

```
363 Записывает в Impl значение MakeUnique<Internal::FUsdVariantSetsImpl>()
```

<a id="sym-792418"></a>

## UE::FUsdVariantSets::FUsdVariantSets

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 366 · function

```
UE::FUsdVariantSets::FUsdVariantSets(const FUsdVariantSets & Other)
```

AST · строки 366–371

```
368 Ветка препроцессора — #if USE_USD_SDK
369   Записывает в Impl значение MakeUnique<Internal::FUsdVariantSetsImpl>(Other.Impl->PxrUsdPrim.Get())
```

<a id="sym-792419"></a>

## UE::FUsdVariantSets::FUsdVariantSets

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 373 · prototype

```
UE::FUsdVariantSets::FUsdVariantSets(FUsdVariantSets && Other)
```

Явное объявление · строки 373–373

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-792420"></a>

## UE::FUsdVariantSets::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 375 · function

```
FUsdVariantSets & UE::FUsdVariantSets::operator =(const FUsdVariantSets & Other)
```

Границы Ctags · строки 375–382

```
377 Ветка препроцессора — #if USE_USD_SDK
378   Записывает в Impl значение MakeUnique<Internal::FUsdVariantSetsImpl>(Other.Impl->PxrUsdPrim.Get())
381 Возвращает *this
```

<a id="sym-792421"></a>

## UE::FUsdVariantSets::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 384 · function

```
FUsdVariantSets & UE::FUsdVariantSets::operator =(FUsdVariantSets && Other)
```

Границы Ctags · строки 384–389

```
386 Записывает в Impl значение MoveTemp(Other.Impl)
388 Возвращает *this
```

<a id="sym-792422"></a>

## UE::FUsdVariantSets::~FUsdVariantSets

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 391 · function

```
UE::FUsdVariantSets::~FUsdVariantSets()
```

Передаёт управление Impl.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 391–394

```
393 Вызывает Impl.Reset()
```

<a id="sym-792423"></a>

## UE::FUsdVariantSets::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 396 · function

```
UE::FUsdVariantSets::operator bool() const
```

Границы Ctags · строки 396–403

```
398 Ветка препроцессора — #if USE_USD_SDK
399   Возвращает (bool)Impl->PxrUsdPrim.Get()
400   Ветка препроцессора — #else
401     Возвращает false
```

<a id="sym-792424"></a>

## UE::FUsdVariantSets::operator pxr::UsdVariantSets

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 406 · function

```
UE::FUsdVariantSets::operator pxr::UsdVariantSets()
```

Возвращает результат Impl->GetInner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 406–409

```
408 Возвращает Impl->GetInner()
```

<a id="sym-792425"></a>

## UE::FUsdVariantSets::operator const pxr::UsdVariantSets

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 411 · function

```
UE::FUsdVariantSets::operator const pxr::UsdVariantSets() const
```

Возвращает результат Impl->GetInner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 411–414

```
413 Возвращает Impl->GetInner()
```

<a id="sym-792426"></a>

## UE::FUsdVariantSets::FUsdVariantSets

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 417 · function

```
UE::FUsdVariantSets::FUsdVariantSets(const pxr::UsdPrim & InPrim)
```

AST · строки 417–420

```
419 Записывает в Impl значение MakeUnique<Internal::FUsdVariantSetsImpl>(InPrim)
```

<a id="sym-792427"></a>

## UE::FUsdVariantSets::AddVariantSet

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 423 · function

```
FUsdVariantSet UE::FUsdVariantSets::AddVariantSet(const FString & VariantName,EUsdListPosition Position)
```

AST · строки 423–436

```
425 Ветка препроцессора — #if USE_USD_SDK
426   Объявляет — FScopedUsdAllocs UsdAllocs;
428   Объявляет — pxr::UsdVariantSets UsdVariantSets = Impl->GetInner();
430   Объявляет — const std::string UsdVariantName(TCHAR_TO_UTF8(*VariantName));
432   Возвращает FUsdVariantSet(UsdVariantSets.AddVariantSet(UsdVariantName, static_cast<pxr::UsdListPosition>(Position)))
433   Ветка препроцессора — #else
434     Возвращает FUsdVariantSet{}
```

<a id="sym-792428"></a>

## UE::FUsdVariantSets::GetNames

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 438 · function

```
TArray<FString> UE::FUsdVariantSets::GetNames() const
```

AST · строки 438–462

```
440 Объявляет — TArray<FString> VariantSetNames;
442 Ветка препроцессора — #if USE_USD_SDK
443   Объявляет — FScopedUsdAllocs UsdAllocs;
445   Объявляет — pxr::UsdVariantSets UsdVariantSets = Impl->GetInner();
447   Объявляет — const std::vector<std::string> UsdVariantSetNames = UsdVariantSets.GetNames();
448   Если (UsdVariantSetNames.empty())
450     Возвращает VariantSetNames
453   Вызывает VariantSetNames.Reserve(UsdVariantSetNames.size())
455   Перебор — for (const std::string& UsdVariantSetName : UsdVariantSetNames)
457     Вызывает VariantSetNames.Emplace(UTF8_TO_TCHAR(UsdVariantSetName.c_str()))
461 Возвращает VariantSetNames
```

<a id="sym-792429"></a>

## UE::FUsdVariantSets::GetVariantSet

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 464 · function

```
FUsdVariantSet UE::FUsdVariantSets::GetVariantSet(const FString & VariantSetName) const
```

AST · строки 464–477

```
466 Ветка препроцессора — #if USE_USD_SDK
467   Объявляет — FScopedUsdAllocs UsdAllocs;
469   Объявляет — pxr::UsdVariantSets UsdVariantSets = Impl->GetInner();
471   Объявляет — const std::string UsdVariantSetName(TCHAR_TO_UTF8(*VariantSetName));
473   Возвращает FUsdVariantSet(UsdVariantSets.GetVariantSet(UsdVariantSetName))
474   Ветка препроцессора — #else
475     Возвращает FUsdVariantSet{}
```

<a id="sym-792430"></a>

## UE::FUsdVariantSets::HasVariantSet

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 479 · function

```
bool UE::FUsdVariantSets::HasVariantSet(const FString & VariantSetName) const
```

AST · строки 479–492

```
481 Ветка препроцессора — #if USE_USD_SDK
482   Объявляет — FScopedUsdAllocs UsdAllocs;
484   Объявляет — pxr::UsdVariantSets UsdVariantSets = Impl->GetInner();
486   Объявляет — const std::string UsdVariantSetName(TCHAR_TO_UTF8(*VariantSetName));
488   Возвращает UsdVariantSets.HasVariantSet(UsdVariantSetName)
489   Ветка препроцессора — #else
490     Возвращает false
```

<a id="sym-792431"></a>

## UE::FUsdVariantSets::GetVariantSelection

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 494 · function

```
FString UE::FUsdVariantSets::GetVariantSelection(const FString & VariantSetName) const
```

AST · строки 494–509

```
496 Ветка препроцессора — #if USE_USD_SDK
497   Объявляет — FScopedUsdAllocs UsdAllocs;
499   Объявляет — pxr::UsdVariantSets UsdVariantSets = Impl->GetInner();
501   Объявляет — const std::string UsdVariantSetName(TCHAR_TO_UTF8(*VariantSetName));
503   Объявляет — const std::string UsdVariantSelection = UsdVariantSets.GetVariantSelection(UsdVariantSetName);
505   Возвращает FString(UTF8_TO_TCHAR(UsdVariantSelection.c_str()))
506   Ветка препроцессора — #else
507     Возвращает FString{}
```

<a id="sym-792432"></a>

## UE::FUsdVariantSets::SetSelection

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 511 · function

```
bool UE::FUsdVariantSets::SetSelection(const FString & VariantSetName,const FString & VariantName)
```

AST · строки 511–525

```
513 Ветка препроцессора — #if USE_USD_SDK
514   Объявляет — FScopedUsdAllocs UsdAllocs;
516   Объявляет — pxr::UsdVariantSets UsdVariantSets = Impl->GetInner();
518   Объявляет — const std::string UsdVariantSetName(TCHAR_TO_UTF8(*VariantSetName));
519   Объявляет — const std::string UsdVariantName(TCHAR_TO_UTF8(*VariantName));
521   Возвращает UsdVariantSets.SetSelection(UsdVariantSetName, UsdVariantName)
522   Ветка препроцессора — #else
523     Возвращает false
```

<a id="sym-792433"></a>

## UE::FUsdVariantSets::GetAllVariantSelections

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/UsdVariantSets.cpp, строка 527 · function

```
TMap<FString,FString> UE::FUsdVariantSets::GetAllVariantSelections() const
```

AST · строки 527–551

```
529 Объявляет — TMap<FString, FString> VariantSelections;
531 Ветка препроцессора — #if USE_USD_SDK
532   Объявляет — FScopedUsdAllocs UsdAllocs;
534   Объявляет — pxr::UsdVariantSets UsdVariantSets = Impl->GetInner();
536   Объявляет — const std::map<std::string, std::string> UsdVariantSelections = UsdVariantSets.GetAllVariantSelections();
537   Если (UsdVariantSelections.empty())
539     Возвращает VariantSelections
542   Вызывает VariantSelections.Reserve(UsdVariantSelections.size())
544   Перебор — for (const std::pair<const std::string, std::string>& UsdVariantSelection : UsdVariantSelections)
546     Вызывает VariantSelections.Emplace(UTF8_TO_TCHAR(UsdVariantSelection.first.c_str()), UTF8_TO_TCHAR(UsdVariantSelection.second.c_str()))
550 Возвращает VariantSelections
```

<a id="sym-792434"></a>

## UE::Internal::FVtValueImpl::FVtValueImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 31 · prototype

```
UE::Internal::FVtValueImpl::FVtValueImpl()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-792435"></a>

## UE::Internal::FVtValueImpl::FVtValueImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 39 · function

```
UE::Internal::FVtValueImpl::FVtValueImpl(const pxr::VtValue & InVtValue)
```

AST · строки 39–45

```
40 Инициализирует — : PxrVtValue(InVtValue)
42 Ветка препроцессора — #if ENABLE_USD_DEBUG_PATH
43   Вызывает RefreshDebugTypes()
```

<a id="sym-792436"></a>

## UE::Internal::FVtValueImpl::FVtValueImpl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 47 · function

```
UE::Internal::FVtValueImpl::FVtValueImpl(pxr::VtValue && InVtValue)
```

AST · строки 47–53

```
48 Инициализирует — : PxrVtValue(MoveTemp(InVtValue))
50 Ветка препроцессора — #if ENABLE_USD_DEBUG_PATH
51   Вызывает RefreshDebugTypes()
```

<a id="sym-792437"></a>

## UE::Internal::FVtValueImpl::RefreshDebugTypes

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 56 · function

```
void UE::Internal::FVtValueImpl::RefreshDebugTypes()
```

AST · строки 56–60

```
58 Записывает в TypeName значение PxrVtValue ? UTF8_TO_TCHAR(PxrVtValue->GetTypeName().c_str()) : TEXT("")
59 Записывает в StringifiedValue значение PxrVtValue ? UTF8_TO_TCHAR(pxr::TfStringify(*PxrVtValue).c_str()) : TEXT("")
```

<a id="sym-792438"></a>

## UE::FVtValue::FVtValue

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 68 · function

```
UE::FVtValue::FVtValue()
```

AST · строки 68–72

```
70 Объявляет — FScopedUnrealAllocs UnrealAllocs;
71 Записывает в Impl значение MakeUnique<Internal::FVtValueImpl>()
```

<a id="sym-792439"></a>

## UE::FVtValue::FVtValue

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 74 · function

```
UE::FVtValue::FVtValue(const FVtValue & Other)
```

AST · строки 74–80

```
76 Ветка препроцессора — #if USE_USD_SDK
77   Объявляет — FScopedUnrealAllocs UnrealAllocs;
78   Записывает в Impl значение MakeUnique<Internal::FVtValueImpl>(Other.Impl->PxrVtValue.Get())
```

<a id="sym-792440"></a>

## UE::FVtValue::FVtValue

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 82 · prototype

```
UE::FVtValue::FVtValue(FVtValue && Other)
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-792441"></a>

## UE::FVtValue::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 84 · function

```
FVtValue & UE::FVtValue::operator =(const FVtValue & Other)
```

Границы Ctags · строки 84–91

```
86 Ветка препроцессора — #if USE_USD_SDK
87   Объявляет — FScopedUnrealAllocs UnrealAllocs;
88   Записывает в Impl значение MakeUnique<Internal::FVtValueImpl>(Other.Impl->PxrVtValue.Get())
90 Возвращает *this
```

<a id="sym-792442"></a>

## UE::FVtValue::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 93 · function

```
FVtValue & UE::FVtValue::operator =(FVtValue && Other)
```

Границы Ctags · строки 93–99

```
95 Объявляет — FScopedUnrealAllocs UnrealAllocs;
96 Записывает в Impl значение MoveTemp(Other.Impl)
98 Возвращает *this
```

<a id="sym-792443"></a>

## UE::FVtValue::~FVtValue

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 101 · function

```
UE::FVtValue::~FVtValue()
```

AST · строки 101–105

```
103 Объявляет — FScopedUnrealAllocs UnrealAllocs;
104 Вызывает Impl.Reset()
```

<a id="sym-792444"></a>

## UE::FVtValue::operator ==

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 107 · function

```
bool UE::FVtValue::operator ==(const FVtValue & Other) const
```

AST · строки 107–114

```
109 Ветка препроцессора — #if USE_USD_SDK
110   Возвращает Impl->PxrVtValue.Get() == Other.Impl->PxrVtValue.Get()
111   Ветка препроцессора — #else
112     Возвращает false
```

<a id="sym-792445"></a>

## UE::FVtValue::operator !=

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 116 · function

```
bool UE::FVtValue::operator !=(const FVtValue & Other) const
```

AST · строки 116–119

```
118 Возвращает !(*this == Other)
```

<a id="sym-792446"></a>

## UE::FVtValue::FVtValue

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 122 · function

```
UE::FVtValue::FVtValue(const pxr::VtValue & InVtValue)
```

AST · строки 122–125

```
123 Инициализирует — : Impl(MakeUnique<Internal::FVtValueImpl>(InVtValue))
124 Пустое тело функции.
```

<a id="sym-792447"></a>

## UE::FVtValue::FVtValue

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 127 · function

```
UE::FVtValue::FVtValue(pxr::VtValue && InVtValue)
```

AST · строки 127–130

```
128 Инициализирует — : Impl(MakeUnique<Internal::FVtValueImpl>(MoveTemp(InVtValue)))
129 Пустое тело функции.
```

<a id="sym-792448"></a>

## UE::FVtValue::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 132 · function

```
FVtValue & UE::FVtValue::operator =(const pxr::VtValue & InVtValue)
```

Границы Ctags · строки 132–136

```
134 Записывает в Impl значение MakeUnique<Internal::FVtValueImpl>(InVtValue)
135 Возвращает *this
```

<a id="sym-792449"></a>

## UE::FVtValue::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 138 · function

```
FVtValue & UE::FVtValue::operator =(pxr::VtValue && InVtValue)
```

Границы Ctags · строки 138–142

```
140 Записывает в Impl значение MakeUnique<Internal::FVtValueImpl>(MoveTemp(InVtValue))
141 Возвращает *this
```

<a id="sym-792450"></a>

## UE::FVtValue::GetUsdValue

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 144 · function

```
pxr::VtValue & UE::FVtValue::GetUsdValue()
```

Возвращает результат Impl->PxrVtValue.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 144–147

```
146 Возвращает Impl->PxrVtValue.Get()
```

<a id="sym-792451"></a>

## UE::FVtValue::GetUsdValue

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 149 · function

```
const pxr::VtValue & UE::FVtValue::GetUsdValue() const
```

Возвращает результат Impl->PxrVtValue.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 149–152

```
151 Возвращает Impl->PxrVtValue.Get()
```

<a id="sym-792452"></a>

## UE::FVtValue::GetTypeName

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 155 · function

```
FString UE::FVtValue::GetTypeName() const
```

AST · строки 155–164

```
157 Ветка препроцессора — #if USE_USD_SDK
158   Объявляет — FScopedUsdAllocs UsdAllocs;
160   Возвращает FString(UTF8_TO_TCHAR(Impl->PxrVtValue.Get().GetTypeName().c_str()))
161   Ветка препроцессора — #else
162     Возвращает FString()
```

<a id="sym-792453"></a>

## UE::FVtValue::IsArrayValued

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 166 · function

```
bool UE::FVtValue::IsArrayValued() const
```

AST · строки 166–173

```
168 Ветка препроцессора — #if USE_USD_SDK
169   Возвращает Impl->PxrVtValue.Get().IsArrayValued()
170   Ветка препроцессора — #else
171     Возвращает true
```

<a id="sym-792454"></a>

## UE::FVtValue::Get

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 325 · function

```
T UE::FVtValue::Get() const
```

AST с фрагментами · строки 325–816

```
327 Объявляет — T Result{};
329 Ветка препроцессора — #if USE_USD_SDK
330   Объявляет — FScopedUsdAllocs Allocs;
332   Объявляет — const pxr::VtValue& VtValue = GetUsdValue();
334   Если (std::is_same_v<T, int64>)
341     Записывает в Result значение static_cast<T>(VtValue.Get<int64_t>())
343   Иначе
343     Если (std::is_same_v<T, uint64>)
346       Записывает в Result значение static_cast<T>(VtValue.Get<uint64_t>())
348     Иначе
348       Если (std::is_same_v<T, FFloat16>)
350         Если (VtValue.IsHolding<pxr::GfHalf>())
352           Записывает в Result значение FFloat16(VtValue.UncheckedGet<pxr::GfHalf>())
355       Иначе
355         Если (std::is_same_v<T, FSdfTimeCode>)
357           Если (VtValue.IsHolding<pxr::SdfTimeCode>())
359             Объявляет — const pxr::SdfTimeCode& TimeCodeValue = VtValue.Get<pxr::SdfTimeCode>();
360             Записывает в Result значение static_cast<T>(TimeCodeValue.GetValue())
363         Иначе
363           Если (std::is_same_v<T, FString>)
365             Если (VtValue.IsHolding<std::string>())
367               Объявляет — const std::string& String = VtValue.UncheckedGet<std::string>();
368               Записывает в Result значение UTF8_TO_TCHAR(String.c_str())
370             Иначе
373               Объявляет — std::string UsdStr = pxr::TfStringify(VtValue);
374               Записывает в Result значение UTF8_TO_TCHAR(UsdStr.c_str())
377           Иначе
377             Если (std::is_same_v<T, FName>)
379               Если (VtValue.IsHolding<pxr::TfToken>())
381                 Объявляет — const pxr::TfToken& Token = VtValue.UncheckedGet<pxr::TfToken>();
382                 Записывает в Result значение UTF8_TO_TCHAR(Token.GetString().c_str())
385             Иначе
385               Если (std::is_same_v<T, FSdfAssetPath>)
387                 Если (VtValue.IsHolding<pxr::SdfAssetPath>())
389                   Объявляет — const pxr::SdfAssetPath& AssetPath = VtValue.UncheckedGet<pxr::SdfAssetPath>();
390                   Записывает в Result значение FSdfAssetPath{ UTF8_TO_TCHAR(AssetPath.GetAssetPath().c_str()), UTF8_TO_TCHAR(AssetPath.GetResolvedPath().c_str()) }
396               Иначе
396                 Если (std::is_same_v<T, FMatrix2D>)
398                   Если (VtValue.IsHolding<pxr::GfMatrix2d>())
400                     Объявляет — const pxr::GfMatrix2d& Matrix = VtValue.UncheckedGet<pxr::GfMatrix2d>();
402                     Записывает в Result.Row0.X значение Matrix[0][0]
403                     Записывает в Result.Row0.Y значение Matrix[0][1]
405                     Записывает в Result.Row1.X значение Matrix[1][0]
406                     Записывает в Result.Row1.Y значение Matrix[1][1]
409                 Иначе
409                   Если (std::is_same_v<T, FMatrix3D>)
411                     Если (VtValue.IsHolding<pxr::GfMatrix3d>())
413                       Объявляет — const pxr::GfMatrix3d& Matrix = VtValue.UncheckedGet<pxr::GfMatrix3d>();
415                       Записывает в Result.Row0.X значение Matrix[0][0]
416                       Записывает в Result.Row0.Y значение Matrix[0][1]
417                       Записывает в Result.Row0.Z значение Matrix[0][2]
419                       Записывает в Result.Row1.X значение Matrix[1][0]
420                       Записывает в Result.Row1.Y значение Matrix[1][1]
421                       Записывает в Result.Row1.Z значение Matrix[1][2]
423                       Записывает в Result.Row2.X значение Matrix[2][0]
424                       Записывает в Result.Row2.Y значение Matrix[2][1]
425                       Записывает в Result.Row2.Z значение Matrix[2][2]
428                   Иначе
428                     Если (std::is_same_v<T, FMatrix44d> || std::is_same_v<T, FMatrix44f>)
430                       Операция — using USDType = typename USDTypeHelper<T>::USDType;
432                       Если (VtValue.IsHolding<USDType>())
434                         Объявляет — const USDType& Matrix = VtValue.UncheckedGet<USDType>();
435                         Записывает в Result значение T( Math::TPlane<typename T::FReal>(Matrix[0][0], Matrix[0][1], Matrix[0][2], Matrix[0][3]), Math::TPlane<typename T::FReal>(Matrix[1][0], Matrix[1][1], Matrix[1][2], Matrix[1][3]), Math::TPlane<typename T::FReal>(Matrix[2][0], Matrix[2][1], Matrix[2][2], Matrix[2][3]), Math::TPlane<typename T::FReal>(Matrix[3][0], Matrix[3][1], Matrix[3][2], Matrix[3][3]) )
443                     Иначе
443                       Если (std::is_same_v<T, FQuat4d> || std::is_same_v<T, FQuat4f> || std::is_same_v<T, FQuat4h>)
445                         Операция — using USDType = typename USDTypeHelper<T>::USDType;
447                         Если (VtValue.IsHolding<USDType>())
449                           Объявляет — const USDType& UsdValue = VtValue.UncheckedGet<USDType>();
451                           Объявляет — const auto& Imaginary = UsdValue.GetImaginary();
452                           Записывает в Result значение T{Imaginary[0], Imaginary[1], Imaginary[2], UsdValue.GetReal()}
455                       Иначе
455                         Если (std::is_same_v<T, FVector2d> || // std::is_same_v<T, FVector2f> || // std::is_same_v<T, FVector2DHalf> || // std::is_same_v<T, FIntPoint>)
460                           Операция — using USDType = typename USDTypeHelper<T>::USDType;
462                           Если (VtValue.IsHolding<USDType>())
464                             Объявляет — const USDType& UsdValue = VtValue.UncheckedGet<USDType>();
465                             Записывает в Result значение T{UsdValue[0], UsdValue[1]}
468                         Иначе
468                           Если (std::is_same_v<T, FVector3d> || // std::is_same_v<T, FVector3f> || // std::is_same_v<T, FVector3h> || // std::is_same_v<T, FIntVector>)
473                             Операция — using USDType = typename USDTypeHelper<T>::USDType;
475                             Если (VtValue.IsHolding<USDType>())
477                               Объявляет — const USDType& UsdValue = VtValue.UncheckedGet<USDType>();
478                               Записывает в Result значение T{UsdValue[0], UsdValue[1], UsdValue[2]}
481                           Иначе
481                             Если (std::is_same_v<T, FVector4d> || // std::is_same_v<T, FVector4f> || // std::is_same_v<T, FVector4h> || // std::is_same_v<T, FIntRect> || // std::is_same_v<T, FLinearColor>)
487                               Операция — using USDType = typename USDTypeHelper<T>::USDType;
489                               Если (VtValue.IsHolding<USDType>())
491                                 Объявляет — const USDType& UsdValue = VtValue.UncheckedGet<USDType>();
492                                 Записывает в Result значение T{UsdValue[0], UsdValue[1], UsdValue[2], UsdValue[3]}
495                             Иначе
495                               Если (std::is_same_v<T, FColor>)
497                                 Операция — using USDType = typename USDTypeHelper<T>::USDType;
499                                 Если (VtValue.IsHolding<USDType>())
501                                   Объявляет — const USDType& UsdValue = VtValue.UncheckedGet<USDType>();
503                                   Объявляет — const bool bSRGB = true;
504                                   Записывает в Result значение FLinearColor{UsdValue[0], UsdValue[1], UsdValue[2], UsdValue[3]}.ToFColor(bSRGB)
508                               Иначе
508                                 Если (std::is_same_v<T, TMap<FString, UE::FVtValue>>)
511                                   Если (VtValue.IsHolding<pxr::VtDictionary>())
513                                     Объявляет — const pxr::VtDictionary& UsdValue = VtValue.UncheckedGet<pxr::VtDictionary>();
515                                     Вызывает Result.Empty(UsdValue.size())
516                                     Объявляет — pxr::VtDictionary::const_iterator Iter = UsdValue.begin();
517                                     Цикл — for (; Iter != UsdValue.end(); ++Iter)
519                                       Вызывает Result.Add(UTF8_TO_TCHAR(Iter->first.c_str()), UE::FVtValue{std::move(Iter->second)})
524                                 Иначе
524                                   Если (std::is_same_v<T, TArray<int64>>)
526                                     Если (VtValue.IsHolding<pxr::VtArray<int64_t>>())
528                                       Объявляет — const pxr::VtArray<int64_t>& UsdArray = VtValue.UncheckedGet<pxr::VtArray<int64_t>>();
530                                       Вызывает Result.SetNumUninitialized(UsdArray.size())
532                                       Операция — static_assert(sizeof(int64) == sizeof(int64_t));
533                                       Вызывает FMemory::Memcpy(Result.GetData(), UsdArray.cdata(), Result.NumBytes())
537                                   Иначе
537                                     Если (std::is_same_v<T, TArray<uint64>>)
539                                       Если (VtValue.IsHolding<pxr::VtArray<uint64_t>>())
541                                         Объявляет — const pxr::VtArray<uint64_t>& UsdArray = VtValue.UncheckedGet<pxr::VtArray<uint64_t>>();
543                                         Вызывает Result.SetNumUninitialized(UsdArray.size())
545                                         Операция — static_assert(sizeof(uint64) == sizeof(uint64_t));
546                                         Вызывает FMemory::Memcpy(Result.GetData(), UsdArray.cdata(), Result.NumBytes())
549                                     Иначе
549                                       Если (std::is_same_v<T, TArray<FFloat16>>)
551                                         Если (VtValue.IsHolding<pxr::VtArray<pxr::GfHalf>>())
553                                           Объявляет — const pxr::VtArray<pxr::GfHalf>& UsdArray = VtValue.UncheckedGet<pxr::VtArray<pxr::GfHalf>>();
555                                           Вызывает Result.SetNumUninitialized(UsdArray.size())
556                                           Цикл — for (int32 Index = 0; Index < UsdArray.size(); ++Index)
558                                             Записывает в Result[Index] значение FFloat16{UsdArray[Index]}
562                                       Иначе
562                                         Если (std::is_same_v<T, TArray<FSdfTimeCode>>)
564                                           Если (VtValue.IsHolding<pxr::VtArray<pxr::SdfTimeCode>>())
566                                             Объявляет — const pxr::VtArray<pxr::SdfTimeCode>& UsdArray = VtValue.UncheckedGet<pxr::VtArray<pxr::SdfTimeCode>>();
568                                             Вызывает Result.SetNumUninitialized(UsdArray.size())
569                                             Цикл — for (int32 Index = 0; Index < UsdArray.size(); ++Index)
571                                               Записывает в Result[Index] значение UsdArray[Index].GetValue()
575                                         Иначе
575                                           Если (std::is_same_v<T, TArray<FString>>)
577                                             Если (VtValue.IsHolding<pxr::VtArray<std::string>>())
579                                               Объявляет — const pxr::VtArray<std::string>& UsdArray = VtValue.UncheckedGet<pxr::VtArray<std::string>>();
581                                               Вызывает Result.SetNum(UsdArray.size())
582                                               Цикл — for (int32 Index = 0; Index < UsdArray.size(); ++Index)
584                                                 Записывает в Result[Index] значение UTF8_TO_TCHAR(UsdArray[Index].c_str())
588                                           Иначе
588                                             Если (std::is_same_v<T, TArray<FName>>)
590                                               Если (VtValue.IsHolding<pxr::VtArray<pxr::TfToken>>())
592                                                 Объявляет — const pxr::VtArray<pxr::TfToken>& UsdArray = VtValue.UncheckedGet<pxr::VtArray<pxr::TfToken>>();
594                                                 Вызывает Result.SetNum(UsdArray.size())
595                                                 Цикл — for (int32 Index = 0; Index < UsdArray.size(); ++Index)
597                                                   Записывает в Result[Index] значение UTF8_TO_TCHAR(UsdArray[Index].GetString().c_str())
601                                             Иначе
601                                               Если (std::is_same_v<T, TArray<FSdfAssetPath>>)
603                                                 Если (VtValue.IsHolding<pxr::VtArray<pxr::SdfAssetPath>>())
605                                                   Объявляет — const pxr::VtArray<pxr::SdfAssetPath>& UsdArray = VtValue.UncheckedGet<pxr::VtArray<pxr::SdfAssetPath>>();
607                                                   Вызывает Result.SetNum(UsdArray.size())
608                                                   Цикл — for (int32 Index = 0; Index < UsdArray.size(); ++Index)
610                                                     Записывает в Result[Index] значение FSdfAssetPath{ UTF8_TO_TCHAR(UsdArray[Index].GetAssetPath().c_str()), UTF8_TO_TCHAR(UsdArray[Index].GetResolvedPath().c_str()) }
617                                               Иначе
617                                                 Если (std::is_same_v<T, TArray<FMatrix2D>>)
619                                                   Если (VtValue.IsHolding<pxr::VtArray<pxr::GfMatrix2d>>())
621                                                     Объявляет — const pxr::VtArray<pxr::GfMatrix2d>& UsdArray = VtValue.UncheckedGet<pxr::VtArray<pxr::GfMatrix2d>>();
623                                                     Вызывает Result.SetNum(UsdArray.size())
624                                                     Цикл — for (int32 Index = 0; Index < UsdArray.size(); ++Index)
626                                                       Объявляет — const pxr::GfMatrix2d& UsdElement = UsdArray[Index];
627                                                       Объявляет — FMatrix2D& UEElement = Result[Index];
629                                                       Записывает в UEElement.Row0.X значение UsdElement[0][0]
630                                                       Записывает в UEElement.Row0.Y значение UsdElement[0][1]
632                                                       Записывает в UEElement.Row1.X значение UsdElement[1][0]
633                                                       Записывает в UEElement.Row1.Y значение UsdElement[1][1]
637                                                 Иначе
637                                                   Если (std::is_same_v<T, TArray<FMatrix3D>>)
639                                                     Если (VtValue.IsHolding<pxr::VtArray<pxr::GfMatrix3d>>())
641                                                       Объявляет — const pxr::VtArray<pxr::GfMatrix3d>& UsdArray = VtValue.UncheckedGet<pxr::VtArray<pxr::GfMatrix3d>>();
643                                                       Вызывает Result.SetNum(UsdArray.size())
644                                                       Цикл — for (int32 Index = 0; Index < UsdArray.size(); ++Index)
646                                                         Объявляет — const pxr::GfMatrix3d& UsdElement = UsdArray[Index];
647                                                         Объявляет — FMatrix3D& UEElement = Result[Index];
649                                                         Записывает в UEElement.Row0.X значение UsdElement[0][0]
650                                                         Записывает в UEElement.Row0.Y значение UsdElement[0][1]
651                                                         Записывает в UEElement.Row0.Z значение UsdElement[0][2]
653                                                         Записывает в UEElement.Row1.X значение UsdElement[1][0]
654                                                         Записывает в UEElement.Row1.Y значение UsdElement[1][1]
655                                                         Записывает в UEElement.Row1.Z значение UsdElement[1][2]
657                                                         Записывает в UEElement.Row2.X значение UsdElement[2][0]
658                                                         Записывает в UEElement.Row2.Y значение UsdElement[2][1]
659                                                         Записывает в UEElement.Row2.Z значение UsdElement[2][2]
663                                                   Иначе
663                                                     Если (std::is_same_v<T, TArray<FMatrix44d>> || std::is_same_v<T, TArray<FMatrix44f>>)
665                                                       Операция — using UEElementType = typename T::ElementType;
666                                                       Операция — using UERealType = typename UEElementType::FReal;
667                                                       Операция — using USDElementType = typename USDTypeHelper<UEElementType>::USDType;
668                                                       Операция — using USDArrayType = pxr::VtArray<USDElementType>;
670                                                       Если (VtValue.IsHolding<USDArrayType>())
672                                                         Объявляет — const USDArrayType& UsdArray = VtValue.UncheckedGet<USDArrayType>();
674                                                         Вызывает Result.SetNum(UsdArray.size())
675                                                         Цикл — for (int32 Index = 0; Index < UsdArray.size(); ++Index)
677                                                           Объявляет — const USDElementType& UsdElement = UsdArray[Index];
679                                                           Записывает в Result[Index] значение UEElementType( Math::TPlane<UERealType>(UsdElement[0][0], UsdElement[0][1], UsdElement[0][2], UsdElement[0][3]), Math::TPlane<UERealType>(UsdElement[1][0], UsdElement[1][1], UsdElement[1][2], UsdElement[1][3]), Math::TPlane<UERealType>(UsdElement[2][0], UsdElement[2][1], UsdElement[2][2], UsdElement[2][3]), Math::TPlane<UERealType>(UsdElement[3][0], UsdElement[3][1], UsdElement[3][2], UsdElement[3][3]) )
688                                                     Иначе
688                                                       Если (std::is_same_v<T, TArray<FQuat4d>> || // std::is_same_v<T, TArray<FQuat4f>> || // std::is_same_v<T, TArray<FQuat4h>>)
692                                                         Операция — using UEElementType = typename T::ElementType;
693                                                         Операция — using USDElementType = typename USDTypeHelper<UEElementType>::USDType;
694                                                         Операция — using USDArrayType = pxr::VtArray<USDElementType>;
696                                                         Если (VtValue.IsHolding<USDArrayType>())
698                                                           Объявляет — const USDArrayType& UsdArray = VtValue.UncheckedGet<USDArrayType>();
700                                                           Вызывает Result.SetNumUninitialized(UsdArray.size())
701                                                           Цикл — for (int32 Index = 0; Index < UsdArray.size(); ++Index)
703                                                             Объявляет — const USDElementType& USDElement = UsdArray[Index];
705                                                             Объявляет — const auto& Imaginary = USDElement.GetImaginary();
706                                                             Записывает в Result[Index] значение typename T::ElementType{Imaginary[0], Imaginary[1], Imaginary[2], USDElement.GetReal()}
710                                                       Иначе
710                                                         Если (std::is_same_v<T, TArray<FVector2d>> || // std::is_same_v<T, TArray<FVector2f>> || // std::is_same_v<T, TArray<FVector2DHalf>> || // std::is_same_v<T, TArray<FIntPoint>>)
715                                                           Операция — using UEElementType = typename T::ElementType;
716                                                           Операция — using USDElementType = typename USDTypeHelper<UEElementType>::USDType;
717                                                           Операция — using USDArrayType = pxr::VtArray<USDElementType>;
719                                                           Если (VtValue.IsHolding<USDArrayType>())
721                                                             Объявляет — const USDArrayType& UsdArray = VtValue.UncheckedGet<USDArrayType>();
723                                                             Вызывает Result.SetNumUninitialized(UsdArray.size())
724                                                             Цикл — for (int32 Index = 0; Index < UsdArray.size(); ++Index)
726                                                               Объявляет — const USDElementType& USDElement = UsdArray[Index];
727                                                               Записывает в Result[Index] значение typename T::ElementType{USDElement[0], USDElement[1]}
731                                                         Иначе
731                                                           Если (std::is_same_v<T, TArray<FVector3d>> || // std::is_same_v<T, TArray<FVector3f>> || // std::is_same_v<T, TArray<FVector3h>> || // std::is_same_v<T, TArray<FIntVector>>)
736                                                             Операция — using UEElementType = typename T::ElementType;
737                                                             Операция — using USDElementType = typename USDTypeHelper<UEElementType>::USDType;
738                                                             Операция — using USDArrayType = pxr::VtArray<USDElementType>;
740                                                             Если (VtValue.IsHolding<USDArrayType>())
742                                                               Объявляет — const USDArrayType& UsdArray = VtValue.UncheckedGet<USDArrayType>();
744                                                               Вызывает Result.SetNumUninitialized(UsdArray.size())
745                                                               Цикл — for (int32 Index = 0; Index < UsdArray.size(); ++Index)
747                                                                 Объявляет — const USDElementType& USDElement = UsdArray[Index];
748                                                                 Записывает в Result[Index] значение typename T::ElementType{USDElement[0], USDElement[1], USDElement[2]}
752                                                           Иначе
752                                                             Если (std::is_same_v<T, TArray<FVector4d>> || // std::is_same_v<T, TArray<FVector4f>> || // std::is_same_v<T, TArray<FVector4h>> || // std::is_same_v<T, TArray<FIntRect>> || // std::is_same_v<T, TArray<FLinearColor>>)
758                                                               Операция — using UEElementType = typename T::ElementType;
759                                                               Операция — using USDElementType = typename USDTypeHelper<UEElementType>::USDType;
760                                                               Операция — using USDArrayType = pxr::VtArray<USDElementType>;
762                                                               Если (VtValue.IsHolding<USDArrayType>())
764                                                                 Объявляет — const USDArrayType& UsdArray = VtValue.UncheckedGet<USDArrayType>();
766                                                                 Вызывает Result.SetNumUninitialized(UsdArray.size())
767                                                                 Цикл — for (int32 Index = 0; Index < UsdArray.size(); ++Index)
769                                                                   Объявляет — const USDElementType& USDElement = UsdArray[Index];
770                                                                   Записывает в Result[Index] значение typename T::ElementType{USDElement[0], USDElement[1], USDElement[2], USDElement[3]}
774                                                             Иначе
774                                                               Если (std::is_same_v<T, TArray<FColor>>)
776                                                                 Операция — using UEElementType = typename T::ElementType;
777                                                                 Операция — using USDElementType = typename USDTypeHelper<UEElementType>::USDType;
778                                                                 Операция — using USDArrayType = pxr::VtArray<USDElementType>;
780                                                                 Если (VtValue.IsHolding<USDArrayType>())
782                                                                   Объявляет — const USDArrayType& UsdArray = VtValue.UncheckedGet<USDArrayType>();
784                                                                   Вызывает Result.SetNumUninitialized(UsdArray.size())
785                                                                   Цикл — for (int32 Index = 0; Index < UsdArray.size(); ++Index)
787                                                                     Объявляет — const USDElementType& USDElement = UsdArray[Index];
789                                                                     Объявляет — const bool bSRGB = true;
790                                                                     Записывает в Result[Index] значение FLinearColor{USDElement[0], USDElement[1], USDElement[2], USDElement[3]}.ToFColor(bSRGB)
795                                                               Иначе
795                                                                 Если (TIsTArray<T>::Value)
797                                                                   Операция — using UEElementType = typename T::ElementType;
798                                                                   Операция — using USDArrayType = pxr::VtArray<UEElementType>;
800                                                                   Если (VtValue.IsHolding<USDArrayType>())
802                                                                     Объявляет — const USDArrayType& UsdArray = VtValue.Get<USDArrayType>();
804                                                                     Вызывает Result.SetNumUninitialized(UsdArray.size())
805                                                                     Вызывает FMemory::Memcpy(Result.GetData(), UsdArray.cdata(), Result.NumBytes())
809                                                                 Иначе
811                                                                   Записывает в Result значение VtValue.Get<T>()
815 Возвращает Result
```

<a id="sym-792455"></a>

## UE::FVtValue::Set

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 819 · function

```
void UE::FVtValue::Set(const T & Value)
```

AST · строки 819–1255

```
821 Ветка препроцессора — #if USE_USD_SDK
822   Объявляет — FScopedUsdAllocs UsdAllocs;
824   Объявляет — pxr::VtValue& VtValue = GetUsdValue();
826   Если (std::is_same_v<T, int64>)
828     Записывает в VtValue значение static_cast<int64_t>(Value)
830   Иначе
830     Если (std::is_same_v<T, uint64>)
832       Записывает в VtValue значение static_cast<uint64_t>(Value)
834     Иначе
834       Если (std::is_same_v<T, FFloat16>)
836         Записывает в VtValue значение pxr::GfHalf{Value.GetFloat()}
838       Иначе
838         Если (std::is_same_v<T, FSdfTimeCode>)
840           Записывает в VtValue значение pxr::SdfTimeCode{Value.Time}
842         Иначе
842           Если (std::is_same_v<T, FString>)
844             Записывает в VtValue значение TCHAR_TO_UTF8(*Value)
846           Иначе
846             Если (std::is_same_v<T, FName>)
848               Записывает в VtValue значение pxr::TfToken{TCHAR_TO_UTF8(*Value.ToString())}
850             Иначе
850               Если (std::is_same_v<T, FSdfAssetPath>)
852                 Записывает в VtValue значение pxr::SdfAssetPath{TCHAR_TO_UTF8(*Value.AssetPath), TCHAR_TO_UTF8(*Value.ResolvedPath)}
854               Иначе
854                 Если (std::is_same_v<T, FMatrix2D>)
856                   Записывает в VtValue значение pxr::GfMatrix2d{ Value.Row0[0], Value.Row0[1], Value.Row1[0], Value.Row1[1] }
861                 Иначе
861                   Если (std::is_same_v<T, FMatrix3D>)
863                     Записывает в VtValue значение pxr::GfMatrix3d{ Value.Row0[0], Value.Row0[1], Value.Row0[2], Value.Row1[0], Value.Row1[1], Value.Row1[2], Value.Row2[0], Value.Row2[1], Value.Row2[2] }
869                   Иначе
869                     Если (std::is_same_v<T, FMatrix44d> || std::is_same_v<T, FMatrix44f>)
871                       Операция — using USDType = typename USDTypeHelper<T>::USDType;
873                       Записывает в VtValue значение USDType{ Value.M[0][0], Value.M[0][1], Value.M[0][2], Value.M[0][3], Value.M[1][0], Value.M[1][1], Value.M[1][2], Value.M[1][3], Value.M[2][0], Value.M[2][1], Value.M[2][2], Value.M[2][3], Value.M[3][0], Value.M[3][1], Value.M[3][2], Value.M[3][3] }
880                     Иначе
880                       Если (std::is_same_v<T, FQuat4d> || std::is_same_v<T, FQuat4f> || std::is_same_v<T, FQuat4h>)
882                         Операция — using USDType = typename USDTypeHelper<T>::USDType;
883                         Операция — using USDScalarType = typename USDType::ScalarType;
885                         Записывает в VtValue значение USDType{ static_cast<USDScalarType>(Value.W), static_cast<USDScalarType>(Value.X), static_cast<USDScalarType>(Value.Y), static_cast<USDScalarType>(Value.Z) }
892                       Иначе
892                         Если (std::is_same_v<T, FVector2d> || // std::is_same_v<T, FVector2f> || // std::is_same_v<T, FVector2DHalf> || // std::is_same_v<T, FIntPoint>)
897                           Операция — using USDType = typename USDTypeHelper<T>::USDType;
898                           Операция — using USDScalarType = typename USDType::ScalarType;
900                           Записывает в VtValue значение USDType{ static_cast<USDScalarType>(Value.X), static_cast<USDScalarType>(Value.Y) }
905                         Иначе
905                           Если (std::is_same_v<T, FVector3d> || // std::is_same_v<T, FVector3f> || // std::is_same_v<T, FVector3h> || // std::is_same_v<T, FIntVector>)
910                             Операция — using USDType = typename USDTypeHelper<T>::USDType;
911                             Операция — using USDScalarType = typename USDType::ScalarType;
913                             Записывает в VtValue значение USDType{ static_cast<USDScalarType>(Value.X), static_cast<USDScalarType>(Value.Y), static_cast<USDScalarType>(Value.Z) }
919                           Иначе
919                             Если (std::is_same_v<T, FVector4d> || // std::is_same_v<T, FVector4f> || // std::is_same_v<T, FVector4h>)
923                               Операция — using USDType = typename USDTypeHelper<T>::USDType;
924                               Операция — using USDScalarType = typename USDType::ScalarType;
926                               Записывает в VtValue значение USDType{ static_cast<USDScalarType>(Value.X), static_cast<USDScalarType>(Value.Y), static_cast<USDScalarType>(Value.Z), static_cast<USDScalarType>(Value.W) }
933                             Иначе
933                               Если (std::is_same_v<T, FIntRect>)
935                                 Записывает в VtValue значение pxr::GfVec4i{Value.Min.X, Value.Min.Y, Value.Max.X, Value.Max.Y}
937                               Иначе
937                                 Если (std::is_same_v<T, FLinearColor>)
939                                   Записывает в VtValue значение pxr::GfVec4f{Value.R, Value.G, Value.B, Value.A}
941                                 Иначе
941                                   Если (std::is_same_v<T, FColor>)
943                                     Объявляет — FLinearColor Linear{Value};
944                                     Записывает в VtValue значение pxr::GfVec4f{Linear.R, Linear.G, Linear.B, Linear.A}
947                                   Иначе
947                                     Если (std::is_same_v<T, TMap<FString, UE::FVtValue>>)
949                                       Объявляет — pxr::VtDictionary UsdValue;
950                                       Перебор — for (const TPair<FString, UE::FVtValue>& Pair : Value)
952                                         Вызывает UsdValue.insert({ TCHAR_TO_UTF8(*Pair.Key), Pair.Value.GetUsdValue() })
958                                       Записывает в VtValue значение UsdValue
960                                     Иначе
960                                       Если (std::is_same_v<T, TArray<int64>>)
962                                         Объявляет — pxr::VtArray<int64_t> UsdArray;
963                                         Вызывает UsdArray.resize(Value.Num())
965                                         Операция — static_assert(sizeof(int64) == sizeof(int64_t));
966                                         Вызывает FMemory::Memcpy(UsdArray.data(), Value.GetData(), Value.NumBytes())
968                                         Записывает в VtValue значение UsdArray
970                                       Иначе
970                                         Если (std::is_same_v<T, TArray<uint64>>)
972                                           Объявляет — pxr::VtArray<uint64_t> UsdArray;
973                                           Вызывает UsdArray.resize(Value.Num())
975                                           Операция — static_assert(sizeof(uint64) == sizeof(uint64_t));
976                                           Вызывает FMemory::Memcpy(UsdArray.data(), Value.GetData(), Value.NumBytes())
978                                           Записывает в VtValue значение UsdArray
980                                         Иначе
980                                           Если (std::is_same_v<T, TArray<FFloat16>>)
982                                             Объявляет — pxr::VtArray<pxr::GfHalf> UsdArray;
983                                             Вызывает UsdArray.resize(Value.Num())
985                                             Цикл — for (int32 Index = 0; Index < Value.Num(); ++Index)
987                                               Записывает в UsdArray[Index] значение Value[Index].GetFloat()
990                                             Записывает в VtValue значение UsdArray
992                                           Иначе
992                                             Если (std::is_same_v<T, TArray<FSdfTimeCode>>)
994                                               Объявляет — pxr::VtArray<pxr::SdfTimeCode> UsdArray;
995                                               Вызывает UsdArray.resize(Value.Num())
997                                               Цикл — for (int32 Index = 0; Index < Value.Num(); ++Index)
999                                                 Записывает в UsdArray[Index] значение Value[Index].Time
1002                                               Записывает в VtValue значение UsdArray
1004                                             Иначе
1004                                               Если (std::is_same_v<T, TArray<FString>>)
1006                                                 Объявляет — pxr::VtArray<std::string> UsdArray;
1007                                                 Вызывает UsdArray.resize(Value.Num())
1009                                                 Цикл — for (int32 Index = 0; Index < Value.Num(); ++Index)
1011                                                   Записывает в UsdArray[Index] значение TCHAR_TO_UTF8(*Value[Index])
1014                                                 Записывает в VtValue значение UsdArray
1016                                               Иначе
1016                                                 Если (std::is_same_v<T, TArray<FName>>)
1018                                                   Объявляет — pxr::VtArray<pxr::TfToken> UsdArray;
1019                                                   Вызывает UsdArray.resize(Value.Num())
1021                                                   Цикл — for (int32 Index = 0; Index < Value.Num(); ++Index)
1023                                                     Записывает в UsdArray[Index] значение pxr::TfToken{TCHAR_TO_UTF8(*Value[Index].ToString())}
1026                                                   Записывает в VtValue значение UsdArray
1028                                                 Иначе
1028                                                   Если (std::is_same_v<T, TArray<FSdfAssetPath>>)
1030                                                     Объявляет — pxr::VtArray<pxr::SdfAssetPath> UsdArray;
1031                                                     Вызывает UsdArray.resize(Value.Num())
1033                                                     Цикл — for (int32 Index = 0; Index < Value.Num(); ++Index)
1035                                                       Объявляет — const FSdfAssetPath& Element = Value[Index];
1036                                                       Записывает в UsdArray[Index] значение pxr::SdfAssetPath{ TCHAR_TO_UTF8(*Element.AssetPath), TCHAR_TO_UTF8(*Element.ResolvedPath) }
1042                                                     Записывает в VtValue значение UsdArray
1044                                                   Иначе
1044                                                     Если (std::is_same_v<T, TArray<FMatrix2D>>)
1046                                                       Объявляет — pxr::VtArray<pxr::GfMatrix2d> UsdArray;
1047                                                       Вызывает UsdArray.resize(Value.Num())
1049                                                       Цикл — for (int32 Index = 0; Index < Value.Num(); ++Index)
1051                                                         Объявляет — const FMatrix2D& Element = Value[Index];
1052                                                         Записывает в UsdArray[Index] значение pxr::GfMatrix2d{ Element.Row0[0], Element.Row0[1], Element.Row1[0], Element.Row1[1] }
1058                                                       Записывает в VtValue значение UsdArray
1060                                                     Иначе
1060                                                       Если (std::is_same_v<T, TArray<FMatrix3D>>)
1062                                                         Объявляет — pxr::VtArray<pxr::GfMatrix3d> UsdArray;
1063                                                         Вызывает UsdArray.resize(Value.Num())
1065                                                         Цикл — for (int32 Index = 0; Index < Value.Num(); ++Index)
1067                                                           Объявляет — const FMatrix3D& Element = Value[Index];
1068                                                           Записывает в UsdArray[Index] значение pxr::GfMatrix3d{ Element.Row0[0], Element.Row0[1], Element.Row0[2], Element.Row1[0], Element.Row1[1], Element.Row1[2], Element.Row2[0], Element.Row2[1], Element.Row2[2] }
1075                                                         Записывает в VtValue значение UsdArray
1077                                                       Иначе
1077                                                         Если (std::is_same_v<T, TArray<FMatrix44d>> || std::is_same_v<T, TArray<FMatrix44f>>)
1079                                                           Операция — using UEElementType = typename T::ElementType;
1080                                                           Операция — using UERealType = typename UEElementType::FReal;
1081                                                           Операция — using USDElementType = typename USDTypeHelper<UEElementType>::USDType;
1082                                                           Операция — using USDArrayType = pxr::VtArray<USDElementType>;
1084                                                           Объявляет — USDArrayType UsdArray;
1085                                                           Вызывает UsdArray.resize(Value.Num())
1087                                                           Цикл — for (int32 Index = 0; Index < Value.Num(); ++Index)
1089                                                             Объявляет — const UEElementType& Element = Value[Index];
1090                                                             Записывает в UsdArray[Index] значение USDElementType{ Element.M[0][0], Element.M[0][1], Element.M[0][2], Element.M[0][3], Element.M[1][0], Element.M[1][1], Element.M[1][2], Element.M[1][3], Element.M[2][0], Element.M[2][1], Element.M[2][2], Element.M[2][3], Element.M[3][0], Element.M[3][1], Element.M[3][2], Element.M[3][3] }
1098                                                           Записывает в VtValue значение UsdArray
1100                                                         Иначе
1100                                                           Если (std::is_same_v<T, TArray<FQuat4d>> || std::is_same_v<T, TArray<FQuat4f>> || std::is_same_v<T, TArray<FQuat4h>>)
1102                                                             Операция — using UEElementType = typename T::ElementType;
1103                                                             Операция — using USDElementType = typename USDTypeHelper<UEElementType>::USDType;
1104                                                             Операция — using USDScalarType = typename USDElementType::ScalarType;
1105                                                             Операция — using USDArrayType = pxr::VtArray<USDElementType>;
1107                                                             Объявляет — USDArrayType UsdArray;
1108                                                             Вызывает UsdArray.resize(Value.Num())
1110                                                             Цикл — for (int32 Index = 0; Index < Value.Num(); ++Index)
1112                                                               Объявляет — const UEElementType& Element = Value[Index];
1113                                                               Записывает в UsdArray[Index] значение USDElementType{ static_cast<USDScalarType>(Element.W), static_cast<USDScalarType>(Element.X), static_cast<USDScalarType>(Element.Y), static_cast<USDScalarType>(Element.Z) }
1121                                                             Записывает в VtValue значение UsdArray
1123                                                           Иначе
1123                                                             Если (std::is_same_v<T, TArray<FVector2d>> || // std::is_same_v<T, TArray<FVector2f>> || // std::is_same_v<T, TArray<FVector2DHalf>> || // std::is_same_v<T, TArray<FIntPoint>>)
1128                                                               Операция — using UEElementType = typename T::ElementType;
1129                                                               Операция — using USDElementType = typename USDTypeHelper<UEElementType>::USDType;
1130                                                               Операция — using USDScalarType = typename USDElementType::ScalarType;
1131                                                               Операция — using USDArrayType = pxr::VtArray<USDElementType>;
1133                                                               Объявляет — USDArrayType UsdArray;
1134                                                               Вызывает UsdArray.resize(Value.Num())
1136                                                               Цикл — for (int32 Index = 0; Index < Value.Num(); ++Index)
1138                                                                 Объявляет — const UEElementType& Element = Value[Index];
1139                                                                 Записывает в UsdArray[Index] значение USDElementType{ static_cast<USDScalarType>(Element.X), static_cast<USDScalarType>(Element.Y) }
1145                                                               Записывает в VtValue значение UsdArray
1147                                                             Иначе
1147                                                               Если (std::is_same_v<T, TArray<FVector3d>> || // std::is_same_v<T, TArray<FVector3f>> || // std::is_same_v<T, TArray<FVector3h>> || // std::is_same_v<T, TArray<FIntVector>>)
1152                                                                 Операция — using UEElementType = typename T::ElementType;
1153                                                                 Операция — using USDElementType = typename USDTypeHelper<UEElementType>::USDType;
1154                                                                 Операция — using USDScalarType = typename USDElementType::ScalarType;
1155                                                                 Операция — using USDArrayType = pxr::VtArray<USDElementType>;
1157                                                                 Объявляет — USDArrayType UsdArray;
1158                                                                 Вызывает UsdArray.resize(Value.Num())
1160                                                                 Цикл — for (int32 Index = 0; Index < Value.Num(); ++Index)
1162                                                                   Объявляет — const UEElementType& Element = Value[Index];
1163                                                                   Записывает в UsdArray[Index] значение USDElementType{ static_cast<USDScalarType>(Element.X), static_cast<USDScalarType>(Element.Y), static_cast<USDScalarType>(Element.Z) }
1170                                                                 Записывает в VtValue значение UsdArray
1172                                                               Иначе
1172                                                                 Если (std::is_same_v<T, TArray<FVector4d>> || // std::is_same_v<T, TArray<FVector4f>> || // std::is_same_v<T, TArray<FVector4h>>)
1176                                                                   Операция — using UEElementType = typename T::ElementType;
1177                                                                   Операция — using USDElementType = typename USDTypeHelper<UEElementType>::USDType;
1178                                                                   Операция — using USDScalarType = typename USDElementType::ScalarType;
1179                                                                   Операция — using USDArrayType = pxr::VtArray<USDElementType>;
1181                                                                   Объявляет — USDArrayType UsdArray;
1182                                                                   Вызывает UsdArray.resize(Value.Num())
1184                                                                   Цикл — for (int32 Index = 0; Index < Value.Num(); ++Index)
1186                                                                     Объявляет — const UEElementType& Element = Value[Index];
1187                                                                     Записывает в UsdArray[Index] значение USDElementType{ static_cast<USDScalarType>(Element.X), static_cast<USDScalarType>(Element.Y), static_cast<USDScalarType>(Element.Z), static_cast<USDScalarType>(Element.W) }
1195                                                                   Записывает в VtValue значение UsdArray
1197                                                                 Иначе
1197                                                                   Если (std::is_same_v<T, TArray<FIntRect>>)
1199                                                                     Объявляет — pxr::VtArray<pxr::GfVec4i> UsdArray;
1200                                                                     Вызывает UsdArray.resize(Value.Num())
1202                                                                     Цикл — for (int32 Index = 0; Index < Value.Num(); ++Index)
1204                                                                       Объявляет — const FIntRect& Element = Value[Index];
1205                                                                       Записывает в UsdArray[Index] значение pxr::GfVec4i{Element.Min.X, Element.Min.Y, Element.Max.X, Element.Max.Y}
1208                                                                     Записывает в VtValue значение UsdArray
1210                                                                   Иначе
1210                                                                     Если (std::is_same_v<T, TArray<FLinearColor>>)
1212                                                                       Объявляет — pxr::VtArray<pxr::GfVec4f> UsdArray;
1213                                                                       Вызывает UsdArray.resize(Value.Num())
1215                                                                       Цикл — for (int32 Index = 0; Index < Value.Num(); ++Index)
1217                                                                         Объявляет — const FLinearColor& Element = Value[Index];
1218                                                                         Записывает в UsdArray[Index] значение pxr::GfVec4f{Element.R, Element.G, Element.B, Element.A}
1221                                                                       Записывает в VtValue значение UsdArray
1223                                                                     Иначе
1223                                                                       Если (std::is_same_v<T, TArray<FColor>>)
1225                                                                         Объявляет — pxr::VtArray<pxr::GfVec4f> UsdArray;
1226                                                                         Вызывает UsdArray.resize(Value.Num())
1228                                                                         Цикл — for (int32 Index = 0; Index < Value.Num(); ++Index)
1230                                                                           Объявляет — const FLinearColor Element{Value[Index]};
1231                                                                           Записывает в UsdArray[Index] значение pxr::GfVec4f{Element.R, Element.G, Element.B, Element.A}
1234                                                                         Записывает в VtValue значение UsdArray
1237                                                                       Иначе
1237                                                                         Если (TIsTArray<T>::Value)
1239                                                                           Объявляет — pxr::VtArray<typename T::ElementType> UsdArray;
1240                                                                           Вызывает UsdArray.resize(Value.Num())
1241                                                                           Вызывает FMemory::Memcpy(UsdArray.data(), Value.GetData(), Value.NumBytes())
1242                                                                           Записывает в VtValue значение UsdArray
1245                                                                         Иначе
1247                                                                           Записывает в VtValue значение Value
1250   Ветка препроцессора — #if ENABLE_USD_DEBUG_PATH
1251     Вызывает Impl->RefreshDebugTypes()
```

<a id="sym-792456"></a>

## UE::FVtValue::IsEmpty

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1257 · function

```
bool UE::FVtValue::IsEmpty() const
```

AST · строки 1257–1264

```
1259 Ветка препроцессора — #if USE_USD_SDK
1260   Возвращает Impl->PxrVtValue.Get().IsEmpty()
1261   Ветка препроцессора — #else
1262     Возвращает true
```

<a id="sym-792457"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1270 · prototype

```
SPECIALIZE(bool)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792458"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1271 · prototype

```
SPECIALIZE(uint8)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792459"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1272 · prototype

```
SPECIALIZE(int32)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792460"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1273 · prototype

```
SPECIALIZE(uint32)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792461"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1274 · prototype

```
SPECIALIZE(int64)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792462"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1275 · prototype

```
SPECIALIZE(uint64)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792463"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1277 · prototype

```
SPECIALIZE(FFloat16)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792464"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1278 · prototype

```
SPECIALIZE(float)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792465"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1279 · prototype

```
SPECIALIZE(double)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792466"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1280 · prototype

```
SPECIALIZE(FSdfTimeCode)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792467"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1282 · prototype

```
SPECIALIZE(FString)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792468"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1283 · prototype

```
SPECIALIZE(FName)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792469"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1284 · prototype

```
SPECIALIZE(FSdfAssetPath)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792470"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1286 · prototype

```
SPECIALIZE(FMatrix2D)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792471"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1287 · prototype

```
SPECIALIZE(FMatrix3D)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792472"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1288 · prototype

```
SPECIALIZE(FMatrix44d)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792473"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1289 · prototype

```
SPECIALIZE(FMatrix44f)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792474"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1291 · prototype

```
SPECIALIZE(FQuat4d)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792475"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1292 · prototype

```
SPECIALIZE(FQuat4f)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792476"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1293 · prototype

```
SPECIALIZE(FQuat4h)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792477"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1295 · prototype

```
SPECIALIZE(FVector2d)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792478"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1296 · prototype

```
SPECIALIZE(FVector2f)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792479"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1297 · prototype

```
SPECIALIZE(FVector2DHalf)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792480"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1298 · prototype

```
SPECIALIZE(FIntPoint)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792481"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1300 · prototype

```
SPECIALIZE(FVector3d)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792482"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1301 · prototype

```
SPECIALIZE(FVector3f)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792483"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1302 · prototype

```
SPECIALIZE(FVector3h)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792484"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1303 · prototype

```
SPECIALIZE(FIntVector)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792485"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1305 · prototype

```
SPECIALIZE(FVector4d)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792486"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1306 · prototype

```
SPECIALIZE(FVector4f)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792487"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1307 · prototype

```
SPECIALIZE(FVector4h)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792488"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1308 · prototype

```
SPECIALIZE(FIntRect)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792489"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1309 · prototype

```
SPECIALIZE(FLinearColor)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792490"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1310 · prototype

```
SPECIALIZE(FColor)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792491"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1313 · prototype

```
SPECIALIZE(FUsdMetadataMap)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792492"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1315 · prototype

```
SPECIALIZE(TArray<bool>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792493"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1316 · prototype

```
SPECIALIZE(TArray<uint8>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792494"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1317 · prototype

```
SPECIALIZE(TArray<int32>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792495"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1318 · prototype

```
SPECIALIZE(TArray<uint32>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792496"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1319 · prototype

```
SPECIALIZE(TArray<int64>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792497"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1320 · prototype

```
SPECIALIZE(TArray<uint64>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792498"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1322 · prototype

```
SPECIALIZE(TArray<FFloat16>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792499"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1323 · prototype

```
SPECIALIZE(TArray<float>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792500"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1324 · prototype

```
SPECIALIZE(TArray<double>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792501"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1325 · prototype

```
SPECIALIZE(TArray<FSdfTimeCode>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792502"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1327 · prototype

```
SPECIALIZE(TArray<FString>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792503"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1328 · prototype

```
SPECIALIZE(TArray<FName>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792504"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1329 · prototype

```
SPECIALIZE(TArray<FSdfAssetPath>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792505"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1331 · prototype

```
SPECIALIZE(TArray<FMatrix2D>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792506"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1332 · prototype

```
SPECIALIZE(TArray<FMatrix3D>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792507"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1333 · prototype

```
SPECIALIZE(TArray<FMatrix44d>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792508"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1334 · prototype

```
SPECIALIZE(TArray<FMatrix44f>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792509"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1336 · prototype

```
SPECIALIZE(TArray<FQuat4d>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792510"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1337 · prototype

```
SPECIALIZE(TArray<FQuat4f>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792511"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1338 · prototype

```
SPECIALIZE(TArray<FQuat4h>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792512"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1340 · prototype

```
SPECIALIZE(TArray<FVector2d>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792513"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1341 · prototype

```
SPECIALIZE(TArray<FVector2f>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792514"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1342 · prototype

```
SPECIALIZE(TArray<FVector2DHalf>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792515"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1343 · prototype

```
SPECIALIZE(TArray<FIntPoint>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792516"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1345 · prototype

```
SPECIALIZE(TArray<FVector3d>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792517"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1346 · prototype

```
SPECIALIZE(TArray<FVector3f>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792518"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1347 · prototype

```
SPECIALIZE(TArray<FVector3h>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792519"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1348 · prototype

```
SPECIALIZE(TArray<FIntVector>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792520"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1350 · prototype

```
SPECIALIZE(TArray<FVector4d>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792521"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1351 · prototype

```
SPECIALIZE(TArray<FVector4f>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792522"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1352 · prototype

```
SPECIALIZE(TArray<FVector4h>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792523"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1353 · prototype

```
SPECIALIZE(TArray<FIntRect>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792524"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1354 · prototype

```
SPECIALIZE(TArray<FLinearColor>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792525"></a>

## SPECIALIZE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Private/UsdWrappers/VtValue.cpp, строка 1355 · prototype

```
SPECIALIZE(TArray<FColor>)
```

[Одноимённые определения макроса](macros.md#macro-1828)

<a id="sym-792526"></a>

## boost::python::error_already_set::~error_already_set

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDIncludesStart.h, строка 65 · prototype

```
boost::python::error_already_set::~error_already_set()
```

Реализация для этой записи пока не установлена.

<a id="sym-792527"></a>

## boost::python::handle_exception_impl

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDIncludesStart.h, строка 67 · prototype

```
BOOST_PYTHON_DECL bool boost::python::handle_exception_impl(function0<void>)
```

Реализация для этой записи пока не установлена.

<a id="sym-792528"></a>

## boost::python::throw_error_already_set

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDIncludesStart.h, строка 68 · prototype

```
BOOST_PYTHON_DECL void boost::python::throw_error_already_set()
```

Реализация для этой записи пока не установлена.

<a id="sym-792529"></a>

## boost::python::expect_non_null

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDIncludesStart.h, строка 69 · function

```
T * boost::python::expect_non_null(T * x)
```

AST · строки 69–69

```
69 Возвращает x
```

<a id="sym-792530"></a>

## boost::python::pytype_check

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDIncludesStart.h, строка 70 · prototype

```
BOOST_PYTHON_DECL PyObject * boost::python::pytype_check(PyTypeObject * pytype,PyObject * source)
```

Реализация для этой записи пока не установлена.

<a id="sym-792531"></a>

## UsdUtils::FPrimChangeFlags::FPrimChangeFlags

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDListener.h, строка 52 · function

```
UsdUtils::FPrimChangeFlags::FPrimChangeFlags()
```

AST · строки 52–55

```
54 Вызывает FMemory::Memset(this, 0, sizeof(*this))
```

<a id="sym-792532"></a>

## FUsdListener::FUsdListener

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDListener.h, строка 105 · prototype

```
UE_API FUsdListener::FUsdListener()
```

[Разбор связанной реализации](symbols-0792.md#sym-791349)

<a id="sym-792533"></a>

## FUsdListener::FUsdListener

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDListener.h, строка 106 · prototype

```
UE_API FUsdListener::FUsdListener(const UE::FUsdStage & Stage)
```

[Разбор связанной реализации](symbols-0792.md#sym-791350)

<a id="sym-792534"></a>

## FUsdListener::FUsdListener

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDListener.h, строка 108 · prototype

```
FUsdListener::FUsdListener(const FUsdListener & Other)
```

Явное объявление · строки 108–108

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-792535"></a>

## FUsdListener::FUsdListener

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDListener.h, строка 109 · prototype

```
FUsdListener::FUsdListener(FUsdListener && Other)
```

Явное объявление · строки 109–109

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-792536"></a>

## FUsdListener::~FUsdListener

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDListener.h, строка 111 · prototype

```
UE_API FUsdListener::~FUsdListener()
```

[Разбор связанной реализации](symbols-0792.md#sym-791351)

<a id="sym-792537"></a>

## FUsdListener::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDListener.h, строка 113 · prototype

```
FUsdListener & FUsdListener::operator =(const FUsdListener & Other)
```

Явное объявление · строки 113–113

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-792538"></a>

## FUsdListener::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDListener.h, строка 114 · prototype

```
FUsdListener & FUsdListener::operator =(FUsdListener && Other)
```

Явное объявление · строки 114–114

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-792539"></a>

## FUsdListener::Register

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDListener.h, строка 116 · prototype

```
UE_API void FUsdListener::Register(const UE::FUsdStage & Stage)
```

[Разбор связанной реализации](symbols-0792.md#sym-791352)

<a id="sym-792540"></a>

## FUsdListener::Block

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDListener.h, строка 119 · prototype

```
UE_API void FUsdListener::Block()
```

[Разбор связанной реализации](symbols-0792.md#sym-791353)

Комментарий исходника

```
Increment/decrement the block counter
```

<a id="sym-792541"></a>

## FUsdListener::Unblock

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDListener.h, строка 120 · prototype

```
UE_API void FUsdListener::Unblock()
```

[Разбор связанной реализации](symbols-0792.md#sym-791354)

<a id="sym-792542"></a>

## FUsdListener::IsBlocked

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDListener.h, строка 121 · prototype

```
UE_API bool FUsdListener::IsBlocked() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791355)

<a id="sym-792543"></a>

## FUsdListener::DECLARE_TS_MULTICAST_DELEGATE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDListener.h, строка 124 · prototype

```
FUsdListener::DECLARE_TS_MULTICAST_DELEGATE(FOnStageEditTargetChanged)
```

[Одноимённые определения макроса](macros.md#macro-374)

Комментарий исходника

```
Stage-specific events
```

<a id="sym-792544"></a>

## FUsdListener::GetOnStageEditTargetChanged

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDListener.h, строка 125 · prototype

```
UE_API FOnStageEditTargetChanged & FUsdListener::GetOnStageEditTargetChanged()
```

[Разбор связанной реализации](symbols-0792.md#sym-791356)

<a id="sym-792545"></a>

## FUsdListener::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDListener.h, строка 127 · prototype

```
FUsdListener::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnSdfLayersChanged,const UsdUtils::FLayerToSdfChangeList &)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-792546"></a>

## FUsdListener::GetOnSdfLayersChanged

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDListener.h, строка 128 · prototype

```
UE_API FOnSdfLayersChanged & FUsdListener::GetOnSdfLayersChanged()
```

[Разбор связанной реализации](symbols-0792.md#sym-791357)

<a id="sym-792547"></a>

## FUsdListener::DECLARE_TS_MULTICAST_DELEGATE

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDListener.h, строка 130 · prototype

```
FUsdListener::DECLARE_TS_MULTICAST_DELEGATE(FOnSdfLayerDirtinessChanged)
```

[Одноимённые определения макроса](macros.md#macro-374)

<a id="sym-792548"></a>

## FUsdListener::GetOnSdfLayerDirtinessChanged

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDListener.h, строка 131 · prototype

```
UE_API FOnSdfLayerDirtinessChanged & FUsdListener::GetOnSdfLayerDirtinessChanged()
```

[Разбор связанной реализации](symbols-0792.md#sym-791358)

<a id="sym-792549"></a>

## FUsdListener::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDListener.h, строка 133 · prototype

```
FUsdListener::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FOnObjectsChanged,const UsdUtils::FObjectChangesByPath &,const UsdUtils::FObjectChangesByPath &)
```

[Одноимённые определения макроса](macros.md#macro-379)

<a id="sym-792550"></a>

## FUsdListener::GetOnObjectsChanged

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDListener.h, строка 138 · prototype

```
UE_API FOnObjectsChanged & FUsdListener::GetOnObjectsChanged()
```

[Разбор связанной реализации](symbols-0792.md#sym-791359)

<a id="sym-792551"></a>

## FScopedBlockNotices::FScopedBlockNotices

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDListener.h, строка 147 · prototype

```
UE_API FScopedBlockNotices::FScopedBlockNotices(FUsdListener & InListener)
```

[Разбор связанной реализации](symbols-0792.md#sym-791366)

<a id="sym-792552"></a>

## FScopedBlockNotices::~FScopedBlockNotices

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDListener.h, строка 148 · prototype

```
UE_API FScopedBlockNotices::~FScopedBlockNotices()
```

[Разбор связанной реализации](symbols-0792.md#sym-791367)

<a id="sym-792553"></a>

## FScopedBlockNotices::FScopedBlockNotices

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDListener.h, строка 150 · prototype

```
FScopedBlockNotices::FScopedBlockNotices()
```

Явное объявление · строки 150–150

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-792554"></a>

## FScopedBlockNotices::FScopedBlockNotices

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDListener.h, строка 151 · prototype

```
FScopedBlockNotices::FScopedBlockNotices(const FScopedBlockNotices &)
```

Явное объявление · строки 151–151

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-792555"></a>

## FScopedBlockNotices::FScopedBlockNotices

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDListener.h, строка 152 · prototype

```
FScopedBlockNotices::FScopedBlockNotices(FScopedBlockNotices &&)
```

Явное объявление · строки 152–152

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-792556"></a>

## FScopedBlockNotices::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDListener.h, строка 153 · prototype

```
FScopedBlockNotices & FScopedBlockNotices::operator =(const FScopedBlockNotices &)
```

Явное объявление · строки 153–153

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-792557"></a>

## FScopedBlockNotices::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDListener.h, строка 154 · prototype

```
FScopedBlockNotices & FScopedBlockNotices::operator =(FScopedBlockNotices &&)
```

Явное объявление · строки 154–154

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-792558"></a>

## FUsdMemoryManager::Initialize

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 106 · prototype

```
UE_API void FUsdMemoryManager::Initialize()
```

[Разбор связанной реализации](symbols-0792.md#sym-791389)

<a id="sym-792559"></a>

## FUsdMemoryManager::Shutdown

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 107 · prototype

```
UE_API void FUsdMemoryManager::Shutdown()
```

[Разбор связанной реализации](symbols-0792.md#sym-791390)

<a id="sym-792560"></a>

## FUsdMemoryManager::ActivateAllocator

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 110 · prototype

```
UE_API void FUsdMemoryManager::ActivateAllocator(EUsdActiveAllocator Allocator)
```

[Разбор связанной реализации](symbols-0792.md#sym-791391)

Комментарий исходника

```
Pushes Allocator on the stack of active allocators
```

<a id="sym-792561"></a>

## FUsdMemoryManager::DeactivateAllocator

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 113 · prototype

```
UE_API bool FUsdMemoryManager::DeactivateAllocator(EUsdActiveAllocator Allocator)
```

[Разбор связанной реализации](symbols-0792.md#sym-791392)

Комментарий исходника

```
Pops Allocator from the stack of active allocators
```

<a id="sym-792562"></a>

## FUsdMemoryManager::Malloc

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 116 · prototype

```
UE_API void * FUsdMemoryManager::Malloc(SIZE_T Count)
```

[Разбор связанной реализации](symbols-0792.md#sym-791393)

Комментарий исходника

```
Redirects the call to malloc to the currently active allocator.
```

<a id="sym-792563"></a>

## FUsdMemoryManager::Free

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 119 · prototype

```
UE_API void FUsdMemoryManager::Free(void * Original)
```

[Разбор связанной реализации](symbols-0792.md#sym-791394)

Комментарий исходника

```
Redirects the call to free to the currently active allocator.
```

<a id="sym-792564"></a>

## FUsdMemoryManager::GetActiveAllocatorsStackForThread

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 122 · prototype

```
UE_API FActiveAllocatorsStack & FUsdMemoryManager::GetActiveAllocatorsStackForThread()
```

[Разбор связанной реализации](symbols-0792.md#sym-791396)

<a id="sym-792565"></a>

## FUsdMemoryManager::IsUsingSystemMalloc

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 125 · prototype

```
UE_API bool FUsdMemoryManager::IsUsingSystemMalloc()
```

[Разбор связанной реализации](symbols-0792.md#sym-791395)

Комментарий исходника

```
Returns if the current active allocator is EActiveAllocator::System
```

<a id="sym-792566"></a>

## FUsdMemoryManager::FThreadSafeSet::Add

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 132 · function

```
void FUsdMemoryManager::FThreadSafeSet::Add(void * Ptr)
```

AST · строки 132–137

```
134 Объявляет — FSubSet& SubSet = SubSets[GetTypeHash(Ptr) % BucketCount];
135 Объявляет — FWriteScopeLock ScopeLock(SubSet.Lock);
136 Вызывает SubSet.Set.Add(Ptr)
```

<a id="sym-792567"></a>

## FUsdMemoryManager::FThreadSafeSet::Remove

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 139 · function

```
bool FUsdMemoryManager::FThreadSafeSet::Remove(void * Ptr)
```

AST · строки 139–144

```
141 Объявляет — FSubSet& SubSet = SubSets[GetTypeHash(Ptr) % BucketCount];
142 Объявляет — FWriteScopeLock ScopeLock(SubSet.Lock);
143 Возвращает SubSet.Set.Remove(Ptr) > 0
```

<a id="sym-792568"></a>

## TScopedAllocs::TScopedAllocs

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 171 · function

```
TScopedAllocs::TScopedAllocs()
```

AST с фрагментами · строки 171–189

```
173 Ветка препроцессора — #if USE_USD_MEMORY_MANAGER
176   Ветка препроцессора — #if !FORCE_ANSI_ALLOCATOR && !IS_MONOLITHIC && !USD_MERGED_MODULES // If we're in a situation where we need the overriden allocators...
177     Ветка препроцессора — #ifndef SUPPRESS_PER_MODULE_INLINE_FILE // ...but we don't have this define (we can't check for whether IMPLEMENT_MODULE_USD is actually used, but
179       Ветка препроцессора — #ifndef DISABLE_USDMEMORY_WARNING // This is not normally defined anywhere, but can be defined by the user to disable this check and allow
181         Вызывает COMPILE_WARNING("You should only include USDMemory.h when necessary. In order to use the allocators from USDMemory.h, make sure that your module uses 'IMPLEMENT_MODULE_USD' on your main module .cpp file, and that 'PrivateDefinitions.Add(\"SUPPRESS_PER_MODULE_INLINE_FILE\");' is added to your module's .Build.cs file. For more info, refer to the official USDImporter documentation, or the documentation comments at the start of USDMemory.h, as well as on the end of UnrealUSDWrapper.Build.cs. You can also disable this compile-time check by defining DISABLE_USDMEMORY_WARNING before including USDMemory.h.")
187   Вызывает FUsdMemoryManager::ActivateAllocator(AllocatorType)
```

<a id="sym-792569"></a>

## TScopedAllocs::~TScopedAllocs

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 191 · function

```
TScopedAllocs::~TScopedAllocs()
```

AST · строки 191–196

```
193 Ветка препроцессора — #if USE_USD_MEMORY_MANAGER
194   Вызывает FUsdMemoryManager::DeactivateAllocator(AllocatorType)
```

<a id="sym-792570"></a>

## TScopedAllocs::TScopedAllocs

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 198 · prototype

```
TScopedAllocs::TScopedAllocs(const TScopedAllocs<AllocatorType> & Other)
```

Явное объявление · строки 198–198

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-792571"></a>

## TScopedAllocs::TScopedAllocs

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 199 · prototype

```
TScopedAllocs::TScopedAllocs(TScopedAllocs<AllocatorType> && Other)
```

Явное объявление · строки 199–199

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-792572"></a>

## TScopedAllocs::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 201 · prototype

```
TScopedAllocs & TScopedAllocs::operator =(const TScopedAllocs<AllocatorType> & Other)
```

Явное объявление · строки 201–201

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-792573"></a>

## TScopedAllocs::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 202 · prototype

```
TScopedAllocs & TScopedAllocs::operator =(TScopedAllocs<AllocatorType> && Other)
```

Явное объявление · строки 202–202

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-792574"></a>

## TUsdStore::TUsdStore

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 216 · function

```
TUsdStore::TUsdStore()
```

AST · строки 216–224

```
218 Записывает в StoredUsdObject значение TOptional<UsdObjectType>{}
221 Объявляет — FScopedUsdAllocs UsdAllocs;
222 Вызывает StoredUsdObject.Emplace()
```

<a id="sym-792575"></a>

## TUsdStore::TUsdStore

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 226 · function

```
TUsdStore::TUsdStore(const TUsdStore<UsdObjectType> & Other)
```

AST · строки 226–230

```
228 Объявляет — FScopedUsdAllocs UsdAllocs;
229 Вызывает StoredUsdObject.Emplace(Other.StoredUsdObject.GetValue())
```

<a id="sym-792576"></a>

## TUsdStore::TUsdStore

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 232 · function

```
TUsdStore::TUsdStore(TUsdStore<UsdObjectType> && Other)
```

AST · строки 232–236

```
234 Объявляет — FScopedUsdAllocs UsdAllocs;
235 Записывает в StoredUsdObject значение MoveTemp(Other.StoredUsdObject)
```

<a id="sym-792577"></a>

## TUsdStore::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 238 · function

```
TUsdStore<UsdObjectType> & TUsdStore::operator =(const TUsdStore<UsdObjectType> & Other)
```

Границы Ctags · строки 238–243

```
240 Объявляет — FScopedUsdAllocs UsdAllocs;
241 Вызывает StoredUsdObject.Emplace(Other.StoredUsdObject.GetValue())
242 Возвращает *this
```

<a id="sym-792578"></a>

## TUsdStore::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 245 · function

```
TUsdStore<UsdObjectType> & TUsdStore::operator =(TUsdStore<UsdObjectType> && Other)
```

Границы Ctags · строки 245–250

```
247 Объявляет — FScopedUsdAllocs UsdAllocs;
248 Записывает в StoredUsdObject значение MoveTemp(Other.StoredUsdObject)
249 Возвращает *this
```

<a id="sym-792579"></a>

## TUsdStore::TUsdStore

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 252 · function

```
TUsdStore::TUsdStore(const UsdObjectType & UsdObject)
```

AST · строки 252–256

```
254 Объявляет — FScopedUsdAllocs UsdAllocs;
255 Записывает в StoredUsdObject значение UsdObject
```

<a id="sym-792580"></a>

## TUsdStore::TUsdStore

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 258 · function

```
TUsdStore::TUsdStore(UsdObjectType && UsdObject)
```

AST · строки 258–262

```
260 Объявляет — FScopedUsdAllocs UsdAllocs;
261 Записывает в StoredUsdObject значение MoveTemp(UsdObject)
```

<a id="sym-792581"></a>

## TUsdStore::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 264 · function

```
TUsdStore<UsdObjectType> & TUsdStore::operator =(const UsdObjectType & UsdObject)
```

Границы Ctags · строки 264–269

```
266 Объявляет — FScopedUsdAllocs UsdAllocs;
267 Записывает в StoredUsdObject значение UsdObject
268 Возвращает *this
```

<a id="sym-792582"></a>

## TUsdStore::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 271 · function

```
TUsdStore<UsdObjectType> & TUsdStore::operator =(UsdObjectType && UsdObject)
```

Границы Ctags · строки 271–276

```
273 Объявляет — FScopedUsdAllocs UsdAllocs;
274 Записывает в StoredUsdObject значение MoveTemp(UsdObject)
275 Возвращает *this
```

<a id="sym-792583"></a>

## TUsdStore::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 278 · function

```
TUsdStore::operator bool() const
```

Возвращает результат StoredUsdObject.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 278–281

```
280 Возвращает StoredUsdObject.IsSet()
```

<a id="sym-792584"></a>

## TUsdStore::~TUsdStore

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 283 · function

```
TUsdStore::~TUsdStore()
```

AST · строки 283–287

```
285 Объявляет — FScopedUsdAllocs UsdAllocs;
286 Вызывает StoredUsdObject.Reset()
```

<a id="sym-792585"></a>

## TUsdStore::Get

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 289 · function

```
UsdObjectType & TUsdStore::Get()
```

Возвращает результат StoredUsdObject.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 289–292

```
291 Возвращает StoredUsdObject.GetValue()
```

<a id="sym-792586"></a>

## TUsdStore::Get

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 294 · function

```
const UsdObjectType & TUsdStore::Get() const
```

Возвращает результат StoredUsdObject.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 294–297

```
296 Возвращает StoredUsdObject.GetValue()
```

<a id="sym-792587"></a>

## TUsdStore::operator *

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 299 · function

```
UsdObjectType & TUsdStore::operator *()
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 299–302

```
301 Возвращает Get()
```

<a id="sym-792588"></a>

## TUsdStore::operator *

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 304 · function

```
const UsdObjectType & TUsdStore::operator *() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 304–307

```
306 Возвращает Get()
```

<a id="sym-792589"></a>

## TUsdStore::operator ->

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 309 · function

```
UsdObjectType * TUsdStore::operator ->()
```

AST · строки 309–312

```
311 Возвращает &Get()
```

<a id="sym-792590"></a>

## TUsdStore::operator ->

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 314 · function

```
const UsdObjectType * TUsdStore::operator ->() const
```

AST · строки 314–317

```
316 Возвращает &Get()
```

<a id="sym-792591"></a>

## MakeUsdStore

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 324 · function

```
TUsdStore<UsdObjectType> MakeUsdStore(ArgTypes &&...Args)
```

AST · строки 324–328

```
326 Объявляет — FScopedUsdAllocs UsdAllocs;
327 Возвращает TUsdStore<UsdObjectType>(UsdObjectType(Forward<ArgTypes>(Args)...))
```

<a id="sym-792592"></a>

## MakeSharedUnreal

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/USDMemory.h, строка 332 · function

```
TSharedRef<ObjectType> MakeSharedUnreal(ArgTypes &&...Args)
```

AST · строки 332–336

```
334 Объявляет — FScopedUnrealAllocs UnrealAllocs;
335 Возвращает MakeShared<ObjectType>(Forward<ArgTypes>(Args)...)
```

<a id="sym-792593"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 98 · prototype

```
ENUM_CLASS_FLAGS(EUsdPurpose)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-792594"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 110 · prototype

```
ENUM_CLASS_FLAGS(EUsdDefaultKind)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-792595"></a>

## FMatrix2D::operator ==

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 237 · prototype

```
bool FMatrix2D::operator ==(const FMatrix2D & Other) const
```

Явное объявление · строки 237–237

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-792596"></a>

## FMatrix3D::operator ==

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 258 · prototype

```
bool FMatrix3D::operator ==(const FMatrix3D & Other) const
```

Явное объявление · строки 258–258

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-792597"></a>

## FSdfTimeCode::FSdfTimeCode

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 265 · prototype

```
FSdfTimeCode::FSdfTimeCode(double Time=0.0)
```

[Разбор связанной реализации](symbols-0792.md#sym-791415)

<a id="sym-792598"></a>

## FSdfTimeCode::operator ==

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 266 · prototype

```
bool FSdfTimeCode::operator ==(const FSdfTimeCode & Other) const
```

Явное объявление · строки 266–266

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-792599"></a>

## FSdfTimeCode::operator double

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 267 · prototype

```
FSdfTimeCode::operator double() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791416)

<a id="sym-792600"></a>

## FSdfAssetPath::FSdfAssetPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 275 · prototype

```
FSdfAssetPath::FSdfAssetPath(const FString & AssetPath={},const FString & ResolvedPath={})
```

[Разбор связанной реализации](symbols-0792.md#sym-791417)

<a id="sym-792601"></a>

## FSdfAssetPath::operator ==

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 276 · prototype

```
bool FSdfAssetPath::operator ==(const FSdfAssetPath & Other) const
```

Явное объявление · строки 276–276

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-792602"></a>

## FSdfAssetPath::operator FString

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 277 · prototype

```
FSdfAssetPath::operator FString() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791418)

<a id="sym-792603"></a>

## FQuat4h::FQuat4h

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 287 · prototype

```
FQuat4h::FQuat4h(float X=0.0f,float Y=0.0f,float Z=0.0f,float W=0.0f)
```

[Разбор связанной реализации](symbols-0792.md#sym-791419)

<a id="sym-792604"></a>

## FQuat4h::FQuat4h

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 288 · prototype

```
FQuat4h::FQuat4h(const FQuat4f & Quat)
```

[Разбор связанной реализации](symbols-0792.md#sym-791420)

<a id="sym-792605"></a>

## FQuat4h::operator ==

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 289 · prototype

```
bool FQuat4h::operator ==(const FQuat4h & Other) const
```

Явное объявление · строки 289–289

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-792606"></a>

## FQuat4h::operator FQuat4f

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 290 · prototype

```
FQuat4h::operator FQuat4f() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791421)

<a id="sym-792607"></a>

## FVector3h::FVector3h

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 299 · prototype

```
FVector3h::FVector3h(float X=0.0f,float Y=0.0f,float Z=0.0f)
```

[Разбор связанной реализации](symbols-0792.md#sym-791422)

<a id="sym-792608"></a>

## FVector3h::FVector3h

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 300 · prototype

```
FVector3h::FVector3h(const FVector3f & Vec)
```

[Разбор связанной реализации](symbols-0792.md#sym-791423)

<a id="sym-792609"></a>

## FVector3h::operator ==

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 301 · prototype

```
bool FVector3h::operator ==(const FVector3h & Other) const
```

Явное объявление · строки 301–301

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-792610"></a>

## FVector3h::operator FVector3f

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 302 · prototype

```
FVector3h::operator FVector3f() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791424)

<a id="sym-792611"></a>

## FVector4h::FVector4h

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 312 · prototype

```
FVector4h::FVector4h(float X=0.0f,float Y=0.0f,float Z=0.0f,float W=0.0f)
```

[Разбор связанной реализации](symbols-0792.md#sym-791425)

<a id="sym-792612"></a>

## FVector4h::FVector4h

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 313 · prototype

```
FVector4h::FVector4h(const FVector4f & Vec)
```

[Разбор связанной реализации](symbols-0792.md#sym-791426)

<a id="sym-792613"></a>

## FVector4h::operator ==

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 314 · prototype

```
bool FVector4h::operator ==(const FVector4h & Other) const
```

Явное объявление · строки 314–314

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-792614"></a>

## FVector4h::operator FVector4f

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 315 · prototype

```
FVector4h::operator FVector4f() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791427)

<a id="sym-792615"></a>

## UnrealUSDWrapper::GetDefaultTimeCode

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 326 · prototype

```
double UnrealUSDWrapper::GetDefaultTimeCode()
```

[Разбор связанной реализации](symbols-0792.md#sym-791428)

<a id="sym-792616"></a>

## UnrealUSDWrapper::RegisterPlugins

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 333 · prototype

```
TArray<FString> UnrealUSDWrapper::RegisterPlugins(const FString & PathToPlugInfo)
```

[Разбор связанной реализации](symbols-0792.md#sym-791430)

Комментарий исходника

```
Registers all USD plug-ins discovered at PathToPlugInfo.
@return An array containing the names of any newly registered plugins.
```

<a id="sym-792617"></a>

## UnrealUSDWrapper::RegisterPlugins

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 339 · prototype

```
TArray<FString> UnrealUSDWrapper::RegisterPlugins(const TArray<FString> & PathsToPlugInfo)
```

[Разбор связанной реализации](symbols-0792.md#sym-791431)

Комментарий исходника

```
Registers all USD plug-ins discovered in any of PathsToPlugInfo.
@return An array containing the names of any newly registered plugins.
```

<a id="sym-792618"></a>

## UnrealUSDWrapper::GetAllSupportedFileFormats

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 349 · prototype

```
TArray<FString> UnrealUSDWrapper::GetAllSupportedFileFormats()
```

[Разбор связанной реализации](symbols-0792.md#sym-791432)

Комментарий исходника

```
Returns the file extensions of all file formats supported by USD.

These include the extensions for the file formats built into USD as
well as those for any other file formats introduced through the USD
plugin system (e.g. "abc" for the Alembic file format of the usdAbc
plugin).
```

<a id="sym-792619"></a>

## UnrealUSDWrapper::GetNativeFileFormats

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 356 · prototype

```
TArray<FString> UnrealUSDWrapper::GetNativeFileFormats()
```

[Разбор связанной реализации](symbols-0792.md#sym-791433)

Комментарий исходника

```
Returns the file extensions that are native to USD.

These are the extensions for the file formats built into USD (i.e. "usd", "usda", "usdc", and "usdz").
```

<a id="sym-792620"></a>

## UnrealUSDWrapper::GetNativeFileFormats

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 357 · prototype

```
void UnrealUSDWrapper::GetNativeFileFormats(TArray<FString> & OutTextFormats,TArray<FString> & OutPossiblyBinaryFormats)
```

[Разбор связанной реализации](symbols-0792.md#sym-791434)

<a id="sym-792621"></a>

## UnrealUSDWrapper::AddUsdExportFileFormatDescriptions

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 364 · prototype

```
void UnrealUSDWrapper::AddUsdExportFileFormatDescriptions(TArray<FString> & OutFormatExtensions,TArray<FString> & OutFormatDescriptions)
```

[Разбор связанной реализации](symbols-0792.md#sym-791435)

Комментарий исходника

```
Internally used by all the export factories, this will query the supported export USD file formats and fill out
OutFormatExtensions with entries like "usd", "usda", "usdc", etc., and OutFormatDescriptions with entries like
"Universal Scene Description binary file" or "Universal Scene Description text file"
```

<a id="sym-792622"></a>

## UnrealUSDWrapper::AddUsdImportFileFormatDescriptions

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 369 · prototype

```
void UnrealUSDWrapper::AddUsdImportFileFormatDescriptions(TArray<FString> & OutFormats)
```

[Разбор связанной реализации](symbols-0792.md#sym-791436)

Комментарий исходника

```
Internally used by all the import factories, this will query the supported export USD file formats and fill out
OutFormats with entries like "usda; Universal Scene Description text files", "usdc; Universal Scene Description binary files", etc.
```

<a id="sym-792623"></a>

## UnrealUSDWrapper::OpenStage

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 388 · prototype

```
UE::FUsdStage UnrealUSDWrapper::OpenStage(const TCHAR * Identifier,EUsdInitialLoadSet InitialLoadSet,bool bUseStageCache=true,bool bForceReloadLayersFromDisk=false)
```

[Разбор связанной реализации](symbols-0792.md#sym-791438)

Комментарий исходника

```
Opens a USD stage from a file on disk or existing layers, with a population mask or not.
@param Identifier - Path to a file that the USD SDK can open (or the identifier of a root layer), which will become the root layer of the new
stage
@param RootLayer - Existing root layer to use for the new stage, instead of reading it from disk
@param SessionLayer - Existing session layer to use for the new stage, instead of creating a new one
@param InitialLoadSet - How to handle USD payloads when opening this stage
@param PopulationMask - List of prim paths to import, following the USD population mask rules
@param bUseStageCache - If true, and the stage is already opened in the stage cache (or the layers are already loaded in the registry) then
					   the file reading may be skipped, and the existing stage returned. When false, the stage and all its referenced layers
					   will be re-read anew, and the stage will not be added to the stage cache.
@param bForceReloadLayersFromDisk - USD layers are always cached in the layer registry, so trying to reopen an
                                    already opened layer will just fetch it from memory (potentially with
                                    edits). If this is true, all local layers used by the stage will be force-
                                    reloaded from disk
@return The opened stage, which may be invalid.
```

<a id="sym-792624"></a>

## UnrealUSDWrapper::OpenStage

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 394 · prototype

```
UE::FUsdStage UnrealUSDWrapper::OpenStage(UE::FSdfLayer RootLayer,UE::FSdfLayer SessionLayer,EUsdInitialLoadSet InitialLoadSet,bool bUseStageCache=true,bool bForceReloadLayersFromDisk=false)
```

[Разбор связанной реализации](symbols-0792.md#sym-791439)

<a id="sym-792625"></a>

## UnrealUSDWrapper::OpenMaskedStage

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 401 · prototype

```
UE::FUsdStage UnrealUSDWrapper::OpenMaskedStage(const TCHAR * Identifier,EUsdInitialLoadSet InitialLoadSet,const TArray<FString> & PopulationMask,bool bForceReloadLayersFromDisk=false)
```

[Разбор связанной реализации](symbols-0792.md#sym-791440)

<a id="sym-792626"></a>

## UnrealUSDWrapper::OpenMaskedStage

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 407 · prototype

```
UE::FUsdStage UnrealUSDWrapper::OpenMaskedStage(UE::FSdfLayer RootLayer,UE::FSdfLayer SessionLayer,EUsdInitialLoadSet InitialLoadSet,const TArray<FString> & PopulationMask,bool bForceReloadLayersFromDisk=false)
```

[Разбор связанной реализации](symbols-0792.md#sym-791441)

<a id="sym-792627"></a>

## UnrealUSDWrapper::NewStage

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 416 · prototype

```
UE::FUsdStage UnrealUSDWrapper::NewStage(const TCHAR * FilePath)
```

[Разбор связанной реализации](symbols-0792.md#sym-791442)

Комментарий исходника

```
Creates a new USD root layer file, opens it as a new stage and returns that stage
```

<a id="sym-792628"></a>

## UnrealUSDWrapper::NewStage

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 419 · prototype

```
UE::FUsdStage UnrealUSDWrapper::NewStage()
```

[Разбор связанной реализации](symbols-0792.md#sym-791443)

Комментарий исходника

```
Creates a new memory USD root layer, opens it as a new stage and returns that stage
```

<a id="sym-792629"></a>

## UnrealUSDWrapper::GetClipboardStage

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 428 · prototype

```
UE::FUsdStage UnrealUSDWrapper::GetClipboardStage(bool bCreateIfNeeded=true)
```

[Разбор связанной реализации](symbols-0792.md#sym-791444)

Комментарий исходника

```
Get the singleton, persistent stage used as a clipboard for prim cut/copy/paste operations.
WARNING: This stage may remain open indefinitely! If you use this directly, be aware that there may be unintended
consequences (e.g. a sublayer added to this stage may never fully close). When invoking a paste or clear of the
clipboard stage when it is unknown whether a previous cut or copy was done, setting the bCreateIfNeeded parameter
to false will avoid needlessly creating the stage.
```

<a id="sym-792630"></a>

## UnrealUSDWrapper::GetAllStagesFromCache

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 431 · prototype

```
TArray<UE::FUsdStage> UnrealUSDWrapper::GetAllStagesFromCache()
```

[Разбор связанной реализации](symbols-0792.md#sym-791445)

Комментарий исходника

```
Returns all the stages that are currently opened in the USD utils stage cache, shared between C++ and Python
```

<a id="sym-792631"></a>

## UnrealUSDWrapper::EraseStageFromCache

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 434 · prototype

```
void UnrealUSDWrapper::EraseStageFromCache(const UE::FUsdStage & Stage)
```

[Разбор связанной реализации](symbols-0792.md#sym-791446)

Комментарий исходника

```
Removes the stage from the stage cache. See UsdStageCache::Erase.
```

<a id="sym-792632"></a>

## UnrealUSDWrapper::SetDefaultResolverDefaultSearchPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 444 · prototype

```
void UnrealUSDWrapper::SetDefaultResolverDefaultSearchPath(const TArray<FDirectoryPath> & SearchPath)
```

[Разбор связанной реализации](symbols-0792.md#sym-791447)

Комментарий исходника

```
Set the directories that will be used as the default search path by USD's default resolver during asset resolution.

Each directory in the search path should be an absolute path. If it is not, it will be anchored to the current working directory.

Note that the default search path must be set before the first invocation of USD's resolver system, so this function
must be called before that to have any effect.
```

<a id="sym-792633"></a>

## UnrealUSDWrapper::SetupDiagnosticDelegate

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 448 · prototype

```
void UnrealUSDWrapper::SetupDiagnosticDelegate()
```

[Разбор связанной реализации](symbols-0792.md#sym-791448)

Комментарий исходника

```
Starts listening to error/warning/log messages emitted by USD
```

<a id="sym-792634"></a>

## UnrealUSDWrapper::ClearDiagnosticDelegate

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 452 · prototype

```
void UnrealUSDWrapper::ClearDiagnosticDelegate()
```

[Разбор связанной реализации](symbols-0792.md#sym-791449)

Комментарий исходника

```
Stops listening to error/warning/log messages emitted by USD
```

<a id="sym-792635"></a>

## IUsdPrim::IsValidPrimName

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 459 · prototype

```
bool IUsdPrim::IsValidPrimName(const FString & Name,FText & OutReason)
```

[Разбор связанной реализации](symbols-0792.md#sym-791397)

<a id="sym-792636"></a>

## IUsdPrim::GetPurpose

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 461 · prototype

```
EUsdPurpose IUsdPrim::GetPurpose(const pxr::UsdPrim & Prim,bool bComputed=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-792637"></a>

## IUsdPrim::HasGeometryData

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 463 · prototype

```
bool IUsdPrim::HasGeometryData(const pxr::UsdPrim & Prim)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 283](symbols-0792.md#sym-791400)

<a id="sym-792638"></a>

## IUsdPrim::HasGeometryDataOrLODVariants

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 464 · prototype

```
bool IUsdPrim::HasGeometryDataOrLODVariants(const pxr::UsdPrim & Prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-792639"></a>

## IUsdPrim::GetNumLODs

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 465 · prototype

```
int IUsdPrim::GetNumLODs(const pxr::UsdPrim & Prim)
```

Реализация для этой записи пока не установлена.

<a id="sym-792640"></a>

## IUsdPrim::IsKindChildOf

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 467 · prototype

```
bool IUsdPrim::IsKindChildOf(const pxr::UsdPrim & Prim,const std::string & InBaseKind)
```

Реализация для этой записи пока не установлена.

<a id="sym-792641"></a>

## IUsdPrim::GetKind

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 468 · prototype

```
pxr::TfToken IUsdPrim::GetKind(const pxr::UsdPrim & Prim)
```

[Разбор связанной реализации](symbols-0792.md#sym-791403)

<a id="sym-792642"></a>

## IUsdPrim::SetKind

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 469 · prototype

```
bool IUsdPrim::SetKind(const pxr::UsdPrim & Prim,const pxr::TfToken & Kind)
```

[Разбор связанной реализации](symbols-0792.md#sym-791404)

<a id="sym-792643"></a>

## IUsdPrim::ClearKind

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 470 · prototype

```
bool IUsdPrim::ClearKind(const pxr::UsdPrim & Prim)
```

[Разбор связанной реализации](symbols-0792.md#sym-791405)

<a id="sym-792644"></a>

## IUsdPrim::GetLocalTransform

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 472 · prototype

```
pxr::GfMatrix4d IUsdPrim::GetLocalTransform(const pxr::UsdPrim & Prim)
```

[Разбор связанной реализации](symbols-0792.md#sym-791406)

<a id="sym-792645"></a>

## IUsdPrim::GetLocalToWorldTransform

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 473 · prototype

```
pxr::GfMatrix4d IUsdPrim::GetLocalToWorldTransform(const pxr::UsdPrim & Prim)
```

[Разбор связанной реализации](symbols-0792.md#sym-791407)

<a id="sym-792646"></a>

## IUsdPrim::GetLocalToWorldTransform

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 474 · prototype

```
pxr::GfMatrix4d IUsdPrim::GetLocalToWorldTransform(const pxr::UsdPrim & Prim,double Time)
```

[Разбор связанной реализации](symbols-0792.md#sym-791408)

<a id="sym-792647"></a>

## IUsdPrim::GetLocalToWorldTransform

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 475 · prototype

```
pxr::GfMatrix4d IUsdPrim::GetLocalToWorldTransform(const pxr::UsdPrim & Prim,double Time,const pxr::SdfPath & AbsoluteRootPath)
```

[Разбор связанной реализации](symbols-0792.md#sym-791409)

<a id="sym-792648"></a>

## IUsdPrim::HasTransform

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 476 · prototype

```
bool IUsdPrim::HasTransform(const pxr::UsdPrim & Prim)
```

[Разбор связанной реализации](symbols-0792.md#sym-791410)

<a id="sym-792649"></a>

## IUsdPrim::SetActiveLODIndex

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 478 · prototype

```
bool IUsdPrim::SetActiveLODIndex(const pxr::UsdPrim & Prim,int LODIndex)
```

[Разбор связанной реализации](symbols-0792.md#sym-791411)

<a id="sym-792650"></a>

## IUsdPrim::GetGeometryOrientation

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 480 · prototype

```
EUsdGeomOrientation IUsdPrim::GetGeometryOrientation(const pxr::UsdGeomMesh & Mesh)
```

[Разбор связанной реализации](symbols-0792.md#sym-791412)

<a id="sym-792651"></a>

## IUsdPrim::GetGeometryOrientation

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 481 · prototype

```
EUsdGeomOrientation IUsdPrim::GetGeometryOrientation(const pxr::UsdGeomMesh & Mesh,double Time)
```

[Разбор связанной реализации](symbols-0792.md#sym-791413)

<a id="sym-792652"></a>

## FUsdDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UnrealUSDWrapper.h, строка 701 · prototype

```
FUsdDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FUsdImportDelegate,FString)
```

Явное объявление · строки 701–701

```
Объявляет многоадресный делегат. Аргументы объявления — (FUsdImportDelegate,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-792653"></a>

## UE::FDummyPtrBase::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/ForwardDeclarations.h, строка 49 · function

```
UE::FDummyPtrBase::operator bool() const
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 49–52

```
51 Возвращает false
```

<a id="sym-792654"></a>

## UE::FDummyPtrBase::operator ==

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/ForwardDeclarations.h, строка 54 · function

```
bool UE::FDummyPtrBase::operator ==(const FDummyPtrBase &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–57

```
56 Возвращает false
```

<a id="sym-792655"></a>

## UE::FDummyRefPtrType::FDummyRefPtrType

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/ForwardDeclarations.h, строка 67 · function

```
UE::FDummyRefPtrType::FDummyRefPtrType()
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-792656"></a>

## UE::FDummyRefPtrType::FDummyRefPtrType

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/ForwardDeclarations.h, строка 68 · function

```
UE::FDummyRefPtrType::FDummyRefPtrType(const FDummyWeakPtrType &)
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-792657"></a>

## UE::FDummyWeakPtrType::FDummyWeakPtrType

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/ForwardDeclarations.h, строка 74 · function

```
UE::FDummyWeakPtrType::FDummyWeakPtrType()
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-792658"></a>

## UE::FDummyWeakPtrType::FDummyWeakPtrType

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/ForwardDeclarations.h, строка 75 · function

```
UE::FDummyWeakPtrType::FDummyWeakPtrType(const FDummyRefPtrType &)
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-792659"></a>

## UE::FPcpLayerStack::FPcpLayerStack

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStack.h, строка 40 · prototype

```
UE::FPcpLayerStack::FPcpLayerStack()
```

[Разбор связанной реализации](symbols-0792.md#sym-791458)

<a id="sym-792660"></a>

## UE::FPcpLayerStack::FPcpLayerStack

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStack.h, строка 42 · prototype

```
UE::FPcpLayerStack::FPcpLayerStack(const FPcpLayerStack & Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791459)

<a id="sym-792661"></a>

## UE::FPcpLayerStack::FPcpLayerStack

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStack.h, строка 43 · prototype

```
UE::FPcpLayerStack::FPcpLayerStack(FPcpLayerStack && Other)
```

Вхождение вызова · строки 43–43

```
43 В теле другой функции вызывается FPcpLayerStack(FPcpLayerStack&& Other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-792662"></a>

## UE::FPcpLayerStack::~FPcpLayerStack

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStack.h, строка 44 · prototype

```
UE::FPcpLayerStack::~FPcpLayerStack()
```

[Разбор связанной реализации](symbols-0792.md#sym-791461)

<a id="sym-792663"></a>

## UE::FPcpLayerStack::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStack.h, строка 46 · prototype

```
FPcpLayerStack & UE::FPcpLayerStack::operator =(const FPcpLayerStack & Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791462)

<a id="sym-792664"></a>

## UE::FPcpLayerStack::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStack.h, строка 47 · prototype

```
FPcpLayerStack & UE::FPcpLayerStack::operator =(FPcpLayerStack && Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791463)

<a id="sym-792665"></a>

## UE::FPcpLayerStack::operator ==

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStack.h, строка 49 · prototype

```
bool UE::FPcpLayerStack::operator ==(const FPcpLayerStack & Other) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791464)

<a id="sym-792666"></a>

## UE::FPcpLayerStack::operator !=

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStack.h, строка 50 · prototype

```
bool UE::FPcpLayerStack::operator !=(const FPcpLayerStack & Other) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791465)

<a id="sym-792667"></a>

## UE::FPcpLayerStack::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStack.h, строка 52 · prototype

```
UE::FPcpLayerStack::operator bool() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791466)

<a id="sym-792668"></a>

## UE::FPcpLayerStack::FPcpLayerStack

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStack.h, строка 57 · prototype

```
UE::FPcpLayerStack::FPcpLayerStack(const pxr::PcpLayerStackRefPtr & InPcpLayerStack)
```

[Разбор связанной реализации](symbols-0792.md#sym-791467)

<a id="sym-792669"></a>

## UE::FPcpLayerStack::FPcpLayerStack

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStack.h, строка 58 · prototype

```
UE::FPcpLayerStack::FPcpLayerStack(pxr::PcpLayerStackRefPtr && InPcpLayerStack)
```

[Разбор связанной реализации](symbols-0792.md#sym-791468)

<a id="sym-792670"></a>

## UE::FPcpLayerStack::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStack.h, строка 59 · prototype

```
FPcpLayerStack & UE::FPcpLayerStack::operator =(const pxr::PcpLayerStackRefPtr & InPcpLayerStack)
```

[Разбор связанной реализации](symbols-0792.md#sym-791469)

<a id="sym-792671"></a>

## UE::FPcpLayerStack::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStack.h, строка 60 · prototype

```
FPcpLayerStack & UE::FPcpLayerStack::operator =(pxr::PcpLayerStackRefPtr && InPcpLayerStack)
```

[Разбор связанной реализации](symbols-0792.md#sym-791470)

<a id="sym-792672"></a>

## UE::FPcpLayerStack::operator pxr::PcpLayerStackRefPtr&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStack.h, строка 62 · prototype

```
UE::FPcpLayerStack::operator pxr::PcpLayerStackRefPtr&()
```

[Разбор связанной реализации](symbols-0792.md#sym-791471)

<a id="sym-792673"></a>

## UE::FPcpLayerStack::operator const pxr::PcpLayerStackRefPtr&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStack.h, строка 63 · prototype

```
UE::FPcpLayerStack::operator const pxr::PcpLayerStackRefPtr&() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791472)

<a id="sym-792674"></a>

## UE::FPcpLayerStack::GetIdentifier

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStack.h, строка 68 · prototype

```
FPcpLayerStackIdentifier UE::FPcpLayerStack::GetIdentifier() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791473)

<a id="sym-792675"></a>

## UE::FPcpLayerStack::GetLayers

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStack.h, строка 69 · prototype

```
TArray<FSdfLayer> UE::FPcpLayerStack::GetLayers() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791474)

<a id="sym-792676"></a>

## UE::FPcpLayerStack::GetLayerOffsetForLayer

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStack.h, строка 70 · prototype

```
FSdfLayerOffset UE::FPcpLayerStack::GetLayerOffsetForLayer(const FSdfLayer & Layer) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791475)

<a id="sym-792677"></a>

## UE::FPcpLayerStack::GetLayerOffsetForLayer

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStack.h, строка 71 · prototype

```
FSdfLayerOffset UE::FPcpLayerStack::GetLayerOffsetForLayer(const FSdfLayerWeak & Layer) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791476)

<a id="sym-792678"></a>

## UE::FPcpLayerStack::HasLayer

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStack.h, строка 72 · prototype

```
bool UE::FPcpLayerStack::HasLayer(const FSdfLayer & Layer) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791477)

<a id="sym-792679"></a>

## UE::FPcpLayerStack::HasLayer

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStack.h, строка 73 · prototype

```
bool UE::FPcpLayerStack::HasLayer(const FSdfLayerWeak & Layer) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791478)

<a id="sym-792680"></a>

## UE::FPcpLayerStackIdentifier::FPcpLayerStackIdentifier

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStackIdentifier.h, строка 33 · prototype

```
UE::FPcpLayerStackIdentifier::FPcpLayerStackIdentifier()
```

[Разбор связанной реализации](symbols-0792.md#sym-791482)

<a id="sym-792681"></a>

## UE::FPcpLayerStackIdentifier::FPcpLayerStackIdentifier

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStackIdentifier.h, строка 35 · prototype

```
UE::FPcpLayerStackIdentifier::FPcpLayerStackIdentifier(const FPcpLayerStackIdentifier & Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791483)

<a id="sym-792682"></a>

## UE::FPcpLayerStackIdentifier::FPcpLayerStackIdentifier

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStackIdentifier.h, строка 36 · prototype

```
UE::FPcpLayerStackIdentifier::FPcpLayerStackIdentifier(FPcpLayerStackIdentifier && Other)
```

Вхождение вызова · строки 36–36

```
36 В теле другой функции вызывается FPcpLayerStackIdentifier(FPcpLayerStackIdentifier&& Other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-792683"></a>

## UE::FPcpLayerStackIdentifier::~FPcpLayerStackIdentifier

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStackIdentifier.h, строка 37 · prototype

```
UE::FPcpLayerStackIdentifier::~FPcpLayerStackIdentifier()
```

[Разбор связанной реализации](symbols-0792.md#sym-791485)

<a id="sym-792684"></a>

## UE::FPcpLayerStackIdentifier::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStackIdentifier.h, строка 39 · prototype

```
FPcpLayerStackIdentifier & UE::FPcpLayerStackIdentifier::operator =(const FPcpLayerStackIdentifier & Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791486)

<a id="sym-792685"></a>

## UE::FPcpLayerStackIdentifier::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStackIdentifier.h, строка 40 · prototype

```
FPcpLayerStackIdentifier & UE::FPcpLayerStackIdentifier::operator =(FPcpLayerStackIdentifier && Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791487)

<a id="sym-792686"></a>

## UE::FPcpLayerStackIdentifier::operator ==

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStackIdentifier.h, строка 42 · prototype

```
bool UE::FPcpLayerStackIdentifier::operator ==(const FPcpLayerStackIdentifier & Other) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791488)

<a id="sym-792687"></a>

## UE::FPcpLayerStackIdentifier::operator !=

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStackIdentifier.h, строка 43 · prototype

```
bool UE::FPcpLayerStackIdentifier::operator !=(const FPcpLayerStackIdentifier & Other) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791489)

<a id="sym-792688"></a>

## UE::FPcpLayerStackIdentifier::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStackIdentifier.h, строка 45 · prototype

```
UE::FPcpLayerStackIdentifier::operator bool() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791490)

<a id="sym-792689"></a>

## UE::FPcpLayerStackIdentifier::FPcpLayerStackIdentifier

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStackIdentifier.h, строка 50 · prototype

```
UE::FPcpLayerStackIdentifier::FPcpLayerStackIdentifier(const pxr::PcpLayerStackIdentifier & InPcpLayerStackIdentifier)
```

[Разбор связанной реализации](symbols-0792.md#sym-791491)

<a id="sym-792690"></a>

## UE::FPcpLayerStackIdentifier::FPcpLayerStackIdentifier

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStackIdentifier.h, строка 51 · prototype

```
UE::FPcpLayerStackIdentifier::FPcpLayerStackIdentifier(pxr::PcpLayerStackIdentifier && InPcpLayerStackIdentifier)
```

[Разбор связанной реализации](symbols-0792.md#sym-791492)

<a id="sym-792691"></a>

## UE::FPcpLayerStackIdentifier::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStackIdentifier.h, строка 52 · prototype

```
FPcpLayerStackIdentifier & UE::FPcpLayerStackIdentifier::operator =(const pxr::PcpLayerStackIdentifier & InPcpLayerStackIdentifier)
```

[Разбор связанной реализации](symbols-0792.md#sym-791493)

<a id="sym-792692"></a>

## UE::FPcpLayerStackIdentifier::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStackIdentifier.h, строка 53 · prototype

```
FPcpLayerStackIdentifier & UE::FPcpLayerStackIdentifier::operator =(pxr::PcpLayerStackIdentifier && InPcpLayerStackIdentifier)
```

[Разбор связанной реализации](symbols-0792.md#sym-791494)

<a id="sym-792693"></a>

## UE::FPcpLayerStackIdentifier::operator pxr::PcpLayerStackIdentifier&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStackIdentifier.h, строка 55 · prototype

```
UE::FPcpLayerStackIdentifier::operator pxr::PcpLayerStackIdentifier&()
```

[Разбор связанной реализации](symbols-0792.md#sym-791495)

<a id="sym-792694"></a>

## UE::FPcpLayerStackIdentifier::operator const pxr::PcpLayerStackIdentifier&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStackIdentifier.h, строка 56 · prototype

```
UE::FPcpLayerStackIdentifier::operator const pxr::PcpLayerStackIdentifier&() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791496)

<a id="sym-792695"></a>

## UE::FPcpLayerStackIdentifier::RootLayer

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStackIdentifier.h, строка 61 · prototype

```
FSdfLayerWeak UE::FPcpLayerStackIdentifier::RootLayer() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791497)

<a id="sym-792696"></a>

## UE::FPcpLayerStackIdentifier::SessionLayer

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpLayerStackIdentifier.h, строка 62 · prototype

```
FSdfLayerWeak UE::FPcpLayerStackIdentifier::SessionLayer() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791498)

<a id="sym-792697"></a>

## UE::FPcpMapExpression::FPcpMapExpression

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpMapExpression.h, строка 33 · prototype

```
UE::FPcpMapExpression::FPcpMapExpression()
```

[Разбор связанной реализации](symbols-0792.md#sym-791502)

<a id="sym-792698"></a>

## UE::FPcpMapExpression::FPcpMapExpression

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpMapExpression.h, строка 35 · prototype

```
UE::FPcpMapExpression::FPcpMapExpression(const FPcpMapExpression & Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791503)

<a id="sym-792699"></a>

## UE::FPcpMapExpression::FPcpMapExpression

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpMapExpression.h, строка 36 · prototype

```
UE::FPcpMapExpression::FPcpMapExpression(FPcpMapExpression && Other)
```

Вхождение вызова · строки 36–36

```
36 В теле другой функции вызывается FPcpMapExpression(FPcpMapExpression&& Other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-792700"></a>

## UE::FPcpMapExpression::~FPcpMapExpression

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpMapExpression.h, строка 37 · prototype

```
UE::FPcpMapExpression::~FPcpMapExpression()
```

[Разбор связанной реализации](symbols-0792.md#sym-791505)

<a id="sym-792701"></a>

## UE::FPcpMapExpression::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpMapExpression.h, строка 39 · prototype

```
FPcpMapExpression & UE::FPcpMapExpression::operator =(const FPcpMapExpression & Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791506)

<a id="sym-792702"></a>

## UE::FPcpMapExpression::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpMapExpression.h, строка 40 · prototype

```
FPcpMapExpression & UE::FPcpMapExpression::operator =(FPcpMapExpression && Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791507)

<a id="sym-792703"></a>

## UE::FPcpMapExpression::FPcpMapExpression

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpMapExpression.h, строка 45 · prototype

```
UE::FPcpMapExpression::FPcpMapExpression(const pxr::PcpMapExpression & InPcpMapExpression)
```

[Разбор связанной реализации](symbols-0792.md#sym-791508)

<a id="sym-792704"></a>

## UE::FPcpMapExpression::FPcpMapExpression

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpMapExpression.h, строка 46 · prototype

```
UE::FPcpMapExpression::FPcpMapExpression(pxr::PcpMapExpression && InPcpMapExpression)
```

[Разбор связанной реализации](symbols-0792.md#sym-791509)

<a id="sym-792705"></a>

## UE::FPcpMapExpression::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpMapExpression.h, строка 47 · prototype

```
FPcpMapExpression & UE::FPcpMapExpression::operator =(const pxr::PcpMapExpression & InPcpMapExpression)
```

[Разбор связанной реализации](symbols-0792.md#sym-791510)

<a id="sym-792706"></a>

## UE::FPcpMapExpression::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpMapExpression.h, строка 48 · prototype

```
FPcpMapExpression & UE::FPcpMapExpression::operator =(pxr::PcpMapExpression && InPcpMapExpression)
```

[Разбор связанной реализации](symbols-0792.md#sym-791511)

<a id="sym-792707"></a>

## UE::FPcpMapExpression::operator pxr::PcpMapExpression&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpMapExpression.h, строка 50 · prototype

```
UE::FPcpMapExpression::operator pxr::PcpMapExpression&()
```

[Разбор связанной реализации](symbols-0792.md#sym-791512)

<a id="sym-792708"></a>

## UE::FPcpMapExpression::operator const pxr::PcpMapExpression&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpMapExpression.h, строка 51 · prototype

```
UE::FPcpMapExpression::operator const pxr::PcpMapExpression&() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791513)

<a id="sym-792709"></a>

## UE::FPcpMapExpression::GetTimeOffset

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpMapExpression.h, строка 56 · prototype

```
FSdfLayerOffset UE::FPcpMapExpression::GetTimeOffset() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791514)

<a id="sym-792710"></a>

## UE::FPcpNodeRef::FPcpNodeRef

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpNodeRef.h, строка 49 · prototype

```
UE::FPcpNodeRef::FPcpNodeRef()
```

[Разбор связанной реализации](symbols-0792.md#sym-791519)

<a id="sym-792711"></a>

## UE::FPcpNodeRef::FPcpNodeRef

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpNodeRef.h, строка 51 · prototype

```
UE::FPcpNodeRef::FPcpNodeRef(const FPcpNodeRef & Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791520)

<a id="sym-792712"></a>

## UE::FPcpNodeRef::FPcpNodeRef

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpNodeRef.h, строка 52 · prototype

```
UE::FPcpNodeRef::FPcpNodeRef(FPcpNodeRef && Other)
```

Вхождение вызова · строки 52–52

```
52 В теле другой функции вызывается FPcpNodeRef(FPcpNodeRef&& Other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-792713"></a>

## UE::FPcpNodeRef::~FPcpNodeRef

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpNodeRef.h, строка 53 · prototype

```
UE::FPcpNodeRef::~FPcpNodeRef()
```

[Разбор связанной реализации](symbols-0792.md#sym-791522)

<a id="sym-792714"></a>

## UE::FPcpNodeRef::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpNodeRef.h, строка 55 · prototype

```
FPcpNodeRef & UE::FPcpNodeRef::operator =(const FPcpNodeRef & Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791523)

<a id="sym-792715"></a>

## UE::FPcpNodeRef::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpNodeRef.h, строка 56 · prototype

```
FPcpNodeRef & UE::FPcpNodeRef::operator =(FPcpNodeRef && Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791524)

<a id="sym-792716"></a>

## UE::FPcpNodeRef::operator ==

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpNodeRef.h, строка 58 · prototype

```
bool UE::FPcpNodeRef::operator ==(const FPcpNodeRef & Other) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791525)

<a id="sym-792717"></a>

## UE::FPcpNodeRef::operator !=

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpNodeRef.h, строка 59 · prototype

```
bool UE::FPcpNodeRef::operator !=(const FPcpNodeRef & Other) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791526)

<a id="sym-792718"></a>

## UE::FPcpNodeRef::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpNodeRef.h, строка 61 · prototype

```
UE::FPcpNodeRef::operator bool() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791527)

<a id="sym-792719"></a>

## UE::FPcpNodeRef::FPcpNodeRef

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpNodeRef.h, строка 66 · prototype

```
UE::FPcpNodeRef::FPcpNodeRef(const pxr::PcpNodeRef & InPcpNodeRef)
```

[Разбор связанной реализации](symbols-0792.md#sym-791528)

<a id="sym-792720"></a>

## UE::FPcpNodeRef::FPcpNodeRef

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpNodeRef.h, строка 67 · prototype

```
UE::FPcpNodeRef::FPcpNodeRef(pxr::PcpNodeRef && InPcpNodeRef)
```

[Разбор связанной реализации](symbols-0792.md#sym-791529)

<a id="sym-792721"></a>

## UE::FPcpNodeRef::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpNodeRef.h, строка 68 · prototype

```
FPcpNodeRef & UE::FPcpNodeRef::operator =(const pxr::PcpNodeRef & InPcpNodeRef)
```

[Разбор связанной реализации](symbols-0792.md#sym-791530)

<a id="sym-792722"></a>

## UE::FPcpNodeRef::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpNodeRef.h, строка 69 · prototype

```
FPcpNodeRef & UE::FPcpNodeRef::operator =(pxr::PcpNodeRef && InPcpNodeRef)
```

[Разбор связанной реализации](symbols-0792.md#sym-791531)

<a id="sym-792723"></a>

## UE::FPcpNodeRef::operator pxr::PcpNodeRef&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpNodeRef.h, строка 71 · prototype

```
UE::FPcpNodeRef::operator pxr::PcpNodeRef&()
```

[Разбор связанной реализации](symbols-0792.md#sym-791532)

<a id="sym-792724"></a>

## UE::FPcpNodeRef::operator const pxr::PcpNodeRef&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpNodeRef.h, строка 72 · prototype

```
UE::FPcpNodeRef::operator const pxr::PcpNodeRef&() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791533)

<a id="sym-792725"></a>

## UE::FPcpNodeRef::GetArcType

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpNodeRef.h, строка 77 · prototype

```
EPcpArcType UE::FPcpNodeRef::GetArcType() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791534)

<a id="sym-792726"></a>

## UE::FPcpNodeRef::GetParentNode

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpNodeRef.h, строка 78 · prototype

```
FPcpNodeRef UE::FPcpNodeRef::GetParentNode() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791535)

<a id="sym-792727"></a>

## UE::FPcpNodeRef::GetMapToParent

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpNodeRef.h, строка 79 · prototype

```
FPcpMapExpression UE::FPcpNodeRef::GetMapToParent() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791536)

<a id="sym-792728"></a>

## UE::FPcpNodeRef::GetMapToRoot

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpNodeRef.h, строка 80 · prototype

```
FPcpMapExpression UE::FPcpNodeRef::GetMapToRoot() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791537)

<a id="sym-792729"></a>

## UE::FPcpNodeRef::GetPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpNodeRef.h, строка 81 · prototype

```
FSdfPath UE::FPcpNodeRef::GetPath() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791538)

<a id="sym-792730"></a>

## UE::FPcpNodeRef::GetLayerStack

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpNodeRef.h, строка 82 · prototype

```
FPcpLayerStack UE::FPcpNodeRef::GetLayerStack() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791539)

<a id="sym-792731"></a>

## UE::FPcpPrimIndex::FPcpPrimIndex

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpPrimIndex.h, строка 33 · prototype

```
UE::FPcpPrimIndex::FPcpPrimIndex()
```

[Разбор связанной реализации](symbols-0792.md#sym-791544)

<a id="sym-792732"></a>

## UE::FPcpPrimIndex::FPcpPrimIndex

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpPrimIndex.h, строка 35 · prototype

```
UE::FPcpPrimIndex::FPcpPrimIndex(const FPcpPrimIndex & Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791545)

<a id="sym-792733"></a>

## UE::FPcpPrimIndex::FPcpPrimIndex

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpPrimIndex.h, строка 36 · prototype

```
UE::FPcpPrimIndex::FPcpPrimIndex(FPcpPrimIndex && Other)
```

Вхождение вызова · строки 36–36

```
36 В теле другой функции вызывается FPcpPrimIndex(FPcpPrimIndex&& Other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-792734"></a>

## UE::FPcpPrimIndex::~FPcpPrimIndex

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpPrimIndex.h, строка 37 · prototype

```
UE::FPcpPrimIndex::~FPcpPrimIndex()
```

[Разбор связанной реализации](symbols-0792.md#sym-791547)

<a id="sym-792735"></a>

## UE::FPcpPrimIndex::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpPrimIndex.h, строка 39 · prototype

```
FPcpPrimIndex & UE::FPcpPrimIndex::operator =(const FPcpPrimIndex & Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791548)

<a id="sym-792736"></a>

## UE::FPcpPrimIndex::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpPrimIndex.h, строка 40 · prototype

```
FPcpPrimIndex & UE::FPcpPrimIndex::operator =(FPcpPrimIndex && Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791549)

<a id="sym-792737"></a>

## UE::FPcpPrimIndex::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpPrimIndex.h, строка 42 · prototype

```
UE::FPcpPrimIndex::operator bool() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791550)

<a id="sym-792738"></a>

## UE::FPcpPrimIndex::FPcpPrimIndex

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpPrimIndex.h, строка 47 · prototype

```
UE::FPcpPrimIndex::FPcpPrimIndex(const pxr::PcpPrimIndex & InPcpPrimIndex)
```

[Разбор связанной реализации](symbols-0792.md#sym-791551)

<a id="sym-792739"></a>

## UE::FPcpPrimIndex::FPcpPrimIndex

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpPrimIndex.h, строка 48 · prototype

```
UE::FPcpPrimIndex::FPcpPrimIndex(pxr::PcpPrimIndex && InPcpPrimIndex)
```

[Разбор связанной реализации](symbols-0792.md#sym-791552)

<a id="sym-792740"></a>

## UE::FPcpPrimIndex::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpPrimIndex.h, строка 49 · prototype

```
FPcpPrimIndex & UE::FPcpPrimIndex::operator =(const pxr::PcpPrimIndex & InPcpPrimIndex)
```

[Разбор связанной реализации](symbols-0792.md#sym-791553)

<a id="sym-792741"></a>

## UE::FPcpPrimIndex::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpPrimIndex.h, строка 50 · prototype

```
FPcpPrimIndex & UE::FPcpPrimIndex::operator =(pxr::PcpPrimIndex && InPcpPrimIndex)
```

[Разбор связанной реализации](symbols-0792.md#sym-791554)

<a id="sym-792742"></a>

## UE::FPcpPrimIndex::operator pxr::PcpPrimIndex&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpPrimIndex.h, строка 52 · prototype

```
UE::FPcpPrimIndex::operator pxr::PcpPrimIndex&()
```

[Разбор связанной реализации](symbols-0792.md#sym-791555)

<a id="sym-792743"></a>

## UE::FPcpPrimIndex::operator const pxr::PcpPrimIndex&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpPrimIndex.h, строка 53 · prototype

```
UE::FPcpPrimIndex::operator const pxr::PcpPrimIndex&() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791556)

<a id="sym-792744"></a>

## UE::FPcpPrimIndex::IsValid

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpPrimIndex.h, строка 58 · prototype

```
bool UE::FPcpPrimIndex::IsValid() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791557)

<a id="sym-792745"></a>

## UE::FPcpPrimIndex::GetRootNode

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpPrimIndex.h, строка 59 · prototype

```
FPcpNodeRef UE::FPcpPrimIndex::GetRootNode() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791558)

<a id="sym-792746"></a>

## UE::FPcpPrimIndex::DumpToString

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/PcpPrimIndex.h, строка 60 · prototype

```
FString UE::FPcpPrimIndex::DumpToString(bool bIncludeInheritOriginInfo=true,bool bIncludeMaps=true) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791559)

<a id="sym-792747"></a>

## UE::FSdfAttributeSpec::FSdfAttributeSpec

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfAttributeSpec.h, строка 37 · prototype

```
UE::FSdfAttributeSpec::FSdfAttributeSpec()
```

[Разбор связанной реализации](symbols-0792.md#sym-791563)

<a id="sym-792748"></a>

## UE::FSdfAttributeSpec::FSdfAttributeSpec

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfAttributeSpec.h, строка 39 · prototype

```
UE::FSdfAttributeSpec::FSdfAttributeSpec(const FSdfAttributeSpec & Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791564)

<a id="sym-792749"></a>

## UE::FSdfAttributeSpec::FSdfAttributeSpec

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfAttributeSpec.h, строка 40 · prototype

```
UE::FSdfAttributeSpec::FSdfAttributeSpec(FSdfAttributeSpec && Other)
```

Вхождение вызова · строки 40–40

```
40 В теле другой функции вызывается FSdfAttributeSpec(FSdfAttributeSpec&& Other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-792750"></a>

## UE::FSdfAttributeSpec::~FSdfAttributeSpec

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfAttributeSpec.h, строка 41 · prototype

```
UE::FSdfAttributeSpec::~FSdfAttributeSpec()
```

[Разбор связанной реализации](symbols-0792.md#sym-791566)

<a id="sym-792751"></a>

## UE::FSdfAttributeSpec::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfAttributeSpec.h, строка 43 · prototype

```
FSdfAttributeSpec & UE::FSdfAttributeSpec::operator =(const FSdfAttributeSpec & Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791567)

<a id="sym-792752"></a>

## UE::FSdfAttributeSpec::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfAttributeSpec.h, строка 44 · prototype

```
FSdfAttributeSpec & UE::FSdfAttributeSpec::operator =(FSdfAttributeSpec && Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791568)

<a id="sym-792753"></a>

## UE::FSdfAttributeSpec::operator ==

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfAttributeSpec.h, строка 46 · prototype

```
bool UE::FSdfAttributeSpec::operator ==(const FSdfAttributeSpec & Other) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791569)

<a id="sym-792754"></a>

## UE::FSdfAttributeSpec::operator !=

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfAttributeSpec.h, строка 47 · prototype

```
bool UE::FSdfAttributeSpec::operator !=(const FSdfAttributeSpec & Other) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791570)

<a id="sym-792755"></a>

## UE::FSdfAttributeSpec::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfAttributeSpec.h, строка 49 · prototype

```
UE::FSdfAttributeSpec::operator bool() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791571)

<a id="sym-792756"></a>

## UE::FSdfAttributeSpec::FSdfAttributeSpec

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfAttributeSpec.h, строка 54 · prototype

```
UE::FSdfAttributeSpec::FSdfAttributeSpec(const pxr::SdfAttributeSpecHandle & InSdfAttributeSpecHandle)
```

[Разбор связанной реализации](symbols-0792.md#sym-791572)

<a id="sym-792757"></a>

## UE::FSdfAttributeSpec::FSdfAttributeSpec

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfAttributeSpec.h, строка 55 · prototype

```
UE::FSdfAttributeSpec::FSdfAttributeSpec(pxr::SdfAttributeSpecHandle && InSdfAttributeSpecHandle)
```

[Разбор связанной реализации](symbols-0792.md#sym-791573)

<a id="sym-792758"></a>

## UE::FSdfAttributeSpec::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfAttributeSpec.h, строка 56 · prototype

```
FSdfAttributeSpec & UE::FSdfAttributeSpec::operator =(const pxr::SdfAttributeSpecHandle & InSdfAttributeSpecHandle)
```

[Разбор связанной реализации](symbols-0792.md#sym-791574)

<a id="sym-792759"></a>

## UE::FSdfAttributeSpec::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfAttributeSpec.h, строка 57 · prototype

```
FSdfAttributeSpec & UE::FSdfAttributeSpec::operator =(pxr::SdfAttributeSpecHandle && InSdfAttributeSpecHandle)
```

[Разбор связанной реализации](symbols-0792.md#sym-791575)

<a id="sym-792760"></a>

## UE::FSdfAttributeSpec::operator pxr::SdfAttributeSpecHandle&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfAttributeSpec.h, строка 59 · prototype

```
UE::FSdfAttributeSpec::operator pxr::SdfAttributeSpecHandle&()
```

[Разбор связанной реализации](symbols-0792.md#sym-791576)

<a id="sym-792761"></a>

## UE::FSdfAttributeSpec::operator const pxr::SdfAttributeSpecHandle&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfAttributeSpec.h, строка 60 · prototype

```
UE::FSdfAttributeSpec::operator const pxr::SdfAttributeSpecHandle&() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791577)

<a id="sym-792762"></a>

## UE::FSdfAttributeSpec::GetDefaultValue

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfAttributeSpec.h, строка 65 · prototype

```
UE::FVtValue UE::FSdfAttributeSpec::GetDefaultValue() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791578)

<a id="sym-792763"></a>

## UE::FSdfAttributeSpec::SetDefaultValue

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfAttributeSpec.h, строка 66 · prototype

```
bool UE::FSdfAttributeSpec::SetDefaultValue(const UE::FVtValue & Value)
```

[Разбор связанной реализации](symbols-0792.md#sym-791579)

<a id="sym-792764"></a>

## UE::FSdfAttributeSpec::GetName

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfAttributeSpec.h, строка 68 · prototype

```
FString UE::FSdfAttributeSpec::GetName() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791580)

<a id="sym-792765"></a>

## UE::FSdfChangeBlock::FSdfChangeBlock

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfChangeBlock.h, строка 22 · prototype

```
UE_API UE::FSdfChangeBlock::FSdfChangeBlock()
```

[Разбор связанной реализации](symbols-0792.md#sym-791581)

<a id="sym-792766"></a>

## UE::FSdfChangeBlock::~FSdfChangeBlock

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfChangeBlock.h, строка 23 · prototype

```
UE_API UE::FSdfChangeBlock::~FSdfChangeBlock()
```

[Разбор связанной реализации](symbols-0792.md#sym-791582)

<a id="sym-792767"></a>

## UE::FSdfLayerOffset::FSdfLayerOffset

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 26 · prototype

```
UE::FSdfLayerOffset::FSdfLayerOffset()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-792768"></a>

## UE::FSdfLayerOffset::FSdfLayerOffset

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 28 · function

```
UE::FSdfLayerOffset::FSdfLayerOffset(double InOffset,double InScale)
```

AST · строки 28–32

```
29 Инициализирует — : Offset(InOffset) , Scale(InScale)
31 Пустое тело функции.
```

<a id="sym-792769"></a>

## UE::FSdfPayload::FSdfPayload

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 40 · function

```
UE::FSdfPayload::FSdfPayload(const FString & InAssetPath={},const FSdfPath & InPrimPath={},const FSdfLayerOffset & InLayerOffset={})
```

AST · строки 40–45

```
41 Инициализирует — : AssetPath(InAssetPath) , PrimPath(InPrimPath) , LayerOffset(InLayerOffset)
44 Пустое тело функции.
```

<a id="sym-792770"></a>

## UE::FSdfReference::FSdfReference

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 61 · function

```
UE::FSdfReference::FSdfReference(const FString & InAssetPath={},const FSdfPath & InPrimPath={},const FSdfLayerOffset & InLayerOffset={})
```

AST · строки 61–66

```
62 Инициализирует — : AssetPath(InAssetPath) , PrimPath(InPrimPath) , LayerOffset(InLayerOffset)
65 Пустое тело функции.
```

<a id="sym-792771"></a>

## UE::FSdfLayerBase::FSdfLayerBase

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 81 · prototype

```
UE::FSdfLayerBase::FSdfLayerBase()
```

[Разбор связанной реализации](symbols-0792.md#sym-791588)

<a id="sym-792772"></a>

## UE::FSdfLayerBase::FSdfLayerBase

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 83 · prototype

```
UE::FSdfLayerBase::FSdfLayerBase(const FSdfLayer & Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791589)

<a id="sym-792773"></a>

## UE::FSdfLayerBase::FSdfLayerBase

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 84 · prototype

```
UE::FSdfLayerBase::FSdfLayerBase(FSdfLayer && Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791590)

<a id="sym-792774"></a>

## UE::FSdfLayerBase::FSdfLayerBase

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 85 · prototype

```
UE::FSdfLayerBase::FSdfLayerBase(const FSdfLayerWeak & Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791591)

<a id="sym-792775"></a>

## UE::FSdfLayerBase::FSdfLayerBase

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 86 · prototype

```
UE::FSdfLayerBase::FSdfLayerBase(FSdfLayerWeak && Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791592)

<a id="sym-792776"></a>

## UE::FSdfLayerBase::~FSdfLayerBase

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 88 · prototype

```
UE::FSdfLayerBase::~FSdfLayerBase()
```

[Разбор связанной реализации](symbols-0792.md#sym-791597)

<a id="sym-792777"></a>

## UE::FSdfLayerBase::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 90 · prototype

```
FSdfLayerBase & UE::FSdfLayerBase::operator =(const FSdfLayer & Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-792778"></a>

## UE::FSdfLayerBase::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 91 · prototype

```
FSdfLayerBase & UE::FSdfLayerBase::operator =(FSdfLayer && Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-792779"></a>

## UE::FSdfLayerBase::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 92 · prototype

```
FSdfLayerBase & UE::FSdfLayerBase::operator =(const FSdfLayerWeak & Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-792780"></a>

## UE::FSdfLayerBase::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 93 · prototype

```
FSdfLayerBase & UE::FSdfLayerBase::operator =(FSdfLayerWeak && Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-792781"></a>

## UE::FSdfLayerBase::operator ==

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 98 · prototype

```
bool UE::FSdfLayerBase::operator ==(const FSdfLayerBase<OtherPtrType> & Other) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791598)

Комментарий исходника

```
We have to implement a templated comparison operator, or else we get ambigous
conversions on the Mac targets when comparing FSdfLayer and FSdfLayerWeak
```

<a id="sym-792782"></a>

## UE::FSdfLayerBase::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 100 · prototype

```
UE::FSdfLayerBase::operator bool() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791599)

<a id="sym-792783"></a>

## UE::FSdfLayerBase::FSdfLayerBase

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 108 · prototype

```
UE::FSdfLayerBase::FSdfLayerBase(const pxr::SdfLayerRefPtr & InSdfLayer)
```

[Разбор связанной реализации](symbols-0792.md#sym-791601)

<a id="sym-792784"></a>

## UE::FSdfLayerBase::FSdfLayerBase

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 109 · prototype

```
UE::FSdfLayerBase::FSdfLayerBase(pxr::SdfLayerRefPtr && InSdfLayer)
```

[Разбор связанной реализации](symbols-0792.md#sym-791602)

<a id="sym-792785"></a>

## UE::FSdfLayerBase::FSdfLayerBase

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 110 · prototype

```
UE::FSdfLayerBase::FSdfLayerBase(const pxr::SdfLayerWeakPtr & InSdfLayer)
```

[Разбор связанной реализации](symbols-0792.md#sym-791603)

<a id="sym-792786"></a>

## UE::FSdfLayerBase::FSdfLayerBase

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 111 · prototype

```
UE::FSdfLayerBase::FSdfLayerBase(pxr::SdfLayerWeakPtr && InSdfLayer)
```

[Разбор связанной реализации](symbols-0792.md#sym-791604)

<a id="sym-792787"></a>

## UE::FSdfLayerBase::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 113 · prototype

```
FSdfLayerBase & UE::FSdfLayerBase::operator =(const pxr::SdfLayerRefPtr & InSdfLayer)
```

Реализация для этой записи пока не установлена.

<a id="sym-792788"></a>

## UE::FSdfLayerBase::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 114 · prototype

```
FSdfLayerBase & UE::FSdfLayerBase::operator =(pxr::SdfLayerRefPtr && InSdfLayer)
```

Реализация для этой записи пока не установлена.

<a id="sym-792789"></a>

## UE::FSdfLayerBase::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 115 · prototype

```
FSdfLayerBase & UE::FSdfLayerBase::operator =(const pxr::SdfLayerWeakPtr & InSdfLayer)
```

Реализация для этой записи пока не установлена.

<a id="sym-792790"></a>

## UE::FSdfLayerBase::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 116 · prototype

```
FSdfLayerBase & UE::FSdfLayerBase::operator =(pxr::SdfLayerWeakPtr && InSdfLayer)
```

Реализация для этой записи пока не установлена.

<a id="sym-792791"></a>

## UE::FSdfLayerBase::operator PtrType&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 120 · prototype

```
UE::FSdfLayerBase::operator PtrType&()
```

[Разбор связанной реализации](symbols-0792.md#sym-791609)

Комментарий исходника

```
We can provide reference cast operators for the type we do have, but
need to settle on providing copy cast operators for the other types
```

<a id="sym-792792"></a>

## UE::FSdfLayerBase::operator const PtrType&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 121 · prototype

```
UE::FSdfLayerBase::operator const PtrType&() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791610)

<a id="sym-792793"></a>

## UE::FSdfLayerBase::operator pxr::SdfLayerRefPtr

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 123 · prototype

```
UE::FSdfLayerBase::operator pxr::SdfLayerRefPtr() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791611)

<a id="sym-792794"></a>

## UE::FSdfLayerBase::operator pxr::SdfLayerWeakPtr

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 124 · prototype

```
UE::FSdfLayerBase::operator pxr::SdfLayerWeakPtr() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791612)

<a id="sym-792795"></a>

## UE::FSdfLayerBase::GetComment

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 129 · prototype

```
FString UE::FSdfLayerBase::GetComment() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791613)

<a id="sym-792796"></a>

## UE::FSdfLayerBase::SetComment

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 130 · prototype

```
void UE::FSdfLayerBase::SetComment(const TCHAR * Comment) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791614)

<a id="sym-792797"></a>

## UE::FSdfLayerBase::TransferContent

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 132 · prototype

```
void UE::FSdfLayerBase::TransferContent(const FSdfLayer & SourceLayer)
```

[Разбор связанной реализации](symbols-0792.md#sym-791615)

<a id="sym-792798"></a>

## UE::FSdfLayerBase::GetLoadedLayers

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 134 · prototype

```
TSet<FSdfLayerWeak> UE::FSdfLayerBase::GetLoadedLayers()
```

Реализация для этой записи пока не установлена.

<a id="sym-792799"></a>

## UE::FSdfLayerBase::FindOrOpen

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 135 · prototype

```
FSdfLayer UE::FSdfLayerBase::FindOrOpen(const TCHAR * Identifier,const TMap<FString,FString> & FileFormatArguments={})
```

[Разбор связанной реализации](symbols-0792.md#sym-791617)

<a id="sym-792800"></a>

## UE::FSdfLayerBase::CreateNew

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 136 · prototype

```
FSdfLayer UE::FSdfLayerBase::CreateNew(const TCHAR * Identifier,const TMap<FString,FString> & FileFormatArguments={})
```

[Разбор связанной реализации](symbols-0792.md#sym-791618)

<a id="sym-792801"></a>

## UE::FSdfLayerBase::GetFileFormatArguments

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 138 · prototype

```
TMap<FString,FString> UE::FSdfLayerBase::GetFileFormatArguments() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791619)

<a id="sym-792802"></a>

## UE::FSdfLayerBase::Save

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 140 · prototype

```
bool UE::FSdfLayerBase::Save(bool bForce=false) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791620)

<a id="sym-792803"></a>

## UE::FSdfLayerBase::GetCompositionAssetDependencies

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 142 · prototype

```
TSet<FString> UE::FSdfLayerBase::GetCompositionAssetDependencies() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791621)

<a id="sym-792804"></a>

## UE::FSdfLayerBase::UpdateCompositionAssetDependency

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 144 · prototype

```
bool UE::FSdfLayerBase::UpdateCompositionAssetDependency(const TCHAR * OldAssetPath,const TCHAR * NewAssetPath=nullptr)
```

[Разбор связанной реализации](symbols-0792.md#sym-791622)

<a id="sym-792805"></a>

## UE::FSdfLayerBase::GetRealPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 146 · prototype

```
FString UE::FSdfLayerBase::GetRealPath() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791623)

<a id="sym-792806"></a>

## UE::FSdfLayerBase::GetIdentifier

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 147 · prototype

```
FString UE::FSdfLayerBase::GetIdentifier() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791624)

<a id="sym-792807"></a>

## UE::FSdfLayerBase::GetDisplayName

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 148 · prototype

```
FString UE::FSdfLayerBase::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791625)

<a id="sym-792808"></a>

## UE::FSdfLayerBase::ComputeAbsolutePath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 150 · prototype

```
FString UE::FSdfLayerBase::ComputeAbsolutePath(const FString & AssetPath) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791626)

<a id="sym-792809"></a>

## UE::FSdfLayerBase::IsDirty

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 152 · prototype

```
bool UE::FSdfLayerBase::IsDirty() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791652)

<a id="sym-792810"></a>

## UE::FSdfLayerBase::IsEmpty

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 153 · prototype

```
bool UE::FSdfLayerBase::IsEmpty() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791653)

<a id="sym-792811"></a>

## UE::FSdfLayerBase::IsAnonymous

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 154 · prototype

```
bool UE::FSdfLayerBase::IsAnonymous() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791654)

<a id="sym-792812"></a>

## UE::FSdfLayerBase::Export

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 156 · prototype

```
bool UE::FSdfLayerBase::Export(const TCHAR * Filename,const FString & Comment={},const TMap<FString,FString> & FileFormatArguments={}) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791655)

<a id="sym-792813"></a>

## UE::FSdfLayerBase::Clear

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 158 · prototype

```
void UE::FSdfLayerBase::Clear()
```

[Разбор связанной реализации](symbols-0792.md#sym-791656)

<a id="sym-792814"></a>

## UE::FSdfLayerBase::Reload

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 160 · prototype

```
void UE::FSdfLayerBase::Reload(bool bForce=false)
```

[Разбор связанной реализации](symbols-0792.md#sym-791657)

<a id="sym-792815"></a>

## UE::FSdfLayerBase::HasStartTimeCode

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 162 · prototype

```
bool UE::FSdfLayerBase::HasStartTimeCode() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791627)

<a id="sym-792816"></a>

## UE::FSdfLayerBase::GetStartTimeCode

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 163 · prototype

```
double UE::FSdfLayerBase::GetStartTimeCode() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791629)

<a id="sym-792817"></a>

## UE::FSdfLayerBase::SetStartTimeCode

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 164 · prototype

```
void UE::FSdfLayerBase::SetStartTimeCode(double TimeCode)
```

[Разбор связанной реализации](symbols-0792.md#sym-791631)

<a id="sym-792818"></a>

## UE::FSdfLayerBase::HasEndTimeCode

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 166 · prototype

```
bool UE::FSdfLayerBase::HasEndTimeCode() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791628)

<a id="sym-792819"></a>

## UE::FSdfLayerBase::GetEndTimeCode

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 167 · prototype

```
double UE::FSdfLayerBase::GetEndTimeCode() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791630)

<a id="sym-792820"></a>

## UE::FSdfLayerBase::SetEndTimeCode

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 168 · prototype

```
void UE::FSdfLayerBase::SetEndTimeCode(double TimeCode)
```

[Разбор связанной реализации](symbols-0792.md#sym-791632)

<a id="sym-792821"></a>

## UE::FSdfLayerBase::HasTimeCodesPerSecond

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 170 · prototype

```
bool UE::FSdfLayerBase::HasTimeCodesPerSecond() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791633)

<a id="sym-792822"></a>

## UE::FSdfLayerBase::GetTimeCodesPerSecond

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 171 · prototype

```
double UE::FSdfLayerBase::GetTimeCodesPerSecond() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791634)

<a id="sym-792823"></a>

## UE::FSdfLayerBase::SetTimeCodesPerSecond

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 172 · prototype

```
void UE::FSdfLayerBase::SetTimeCodesPerSecond(double TimeCodesPerSecond)
```

[Разбор связанной реализации](symbols-0792.md#sym-791635)

<a id="sym-792824"></a>

## UE::FSdfLayerBase::HasFramesPerSecond

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 174 · prototype

```
bool UE::FSdfLayerBase::HasFramesPerSecond() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791636)

<a id="sym-792825"></a>

## UE::FSdfLayerBase::GetFramesPerSecond

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 175 · prototype

```
double UE::FSdfLayerBase::GetFramesPerSecond() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791637)

<a id="sym-792826"></a>

## UE::FSdfLayerBase::SetFramesPerSecond

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 176 · prototype

```
void UE::FSdfLayerBase::SetFramesPerSecond(double FramesPerSecond)
```

[Разбор связанной реализации](symbols-0792.md#sym-791638)

<a id="sym-792827"></a>

## UE::FSdfLayerBase::GetSubLayerPaths

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 178 · prototype

```
TArray<FString> UE::FSdfLayerBase::GetSubLayerPaths() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791639)

<a id="sym-792828"></a>

## UE::FSdfLayerBase::SetSubLayerPaths

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 179 · prototype

```
void UE::FSdfLayerBase::SetSubLayerPaths(const TArray<FString> & NewPaths)
```

[Разбор связанной реализации](symbols-0792.md#sym-791640)

<a id="sym-792829"></a>

## UE::FSdfLayerBase::GetNumSubLayerPaths

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 180 · prototype

```
int64 UE::FSdfLayerBase::GetNumSubLayerPaths() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791641)

<a id="sym-792830"></a>

## UE::FSdfLayerBase::InsertSubLayerPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 181 · prototype

```
void UE::FSdfLayerBase::InsertSubLayerPath(const FString & Path,int32 Index=-1)
```

[Разбор связанной реализации](symbols-0792.md#sym-791642)

<a id="sym-792831"></a>

## UE::FSdfLayerBase::RemoveSubLayerPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 182 · prototype

```
void UE::FSdfLayerBase::RemoveSubLayerPath(int32 Index)
```

[Разбор связанной реализации](symbols-0792.md#sym-791643)

<a id="sym-792832"></a>

## UE::FSdfLayerBase::GetSubLayerOffsets

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 183 · prototype

```
TArray<FSdfLayerOffset> UE::FSdfLayerBase::GetSubLayerOffsets() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791644)

<a id="sym-792833"></a>

## UE::FSdfLayerBase::GetSubLayerOffset

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 184 · prototype

```
FSdfLayerOffset UE::FSdfLayerBase::GetSubLayerOffset(int32 Index) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791645)

<a id="sym-792834"></a>

## UE::FSdfLayerBase::SetSubLayerOffset

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 185 · prototype

```
void UE::FSdfLayerBase::SetSubLayerOffset(const FSdfLayerOffset & Offset,int32 Index)
```

[Разбор связанной реализации](symbols-0792.md#sym-791646)

<a id="sym-792835"></a>

## UE::FSdfLayerBase::HasSpec

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 187 · prototype

```
bool UE::FSdfLayerBase::HasSpec(const FSdfPath & Path) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791647)

<a id="sym-792836"></a>

## UE::FSdfLayerBase::GetPseudoRoot

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 189 · prototype

```
FSdfPrimSpec UE::FSdfLayerBase::GetPseudoRoot() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791648)

<a id="sym-792837"></a>

## UE::FSdfLayerBase::GetPrimAtPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 190 · prototype

```
FSdfPrimSpec UE::FSdfLayerBase::GetPrimAtPath(const FSdfPath & Path) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791649)

<a id="sym-792838"></a>

## UE::FSdfLayerBase::ListTimeSamplesForPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 192 · prototype

```
TSet<double> UE::FSdfLayerBase::ListTimeSamplesForPath(const FSdfPath & Path) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791650)

<a id="sym-792839"></a>

## UE::FSdfLayerBase::EraseTimeSample

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 193 · prototype

```
void UE::FSdfLayerBase::EraseTimeSample(const FSdfPath & Path,double Time)
```

[Разбор связанной реализации](symbols-0792.md#sym-791651)

<a id="sym-792840"></a>

## UE::FSdfLayerBase::IsMuted

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 195 · prototype

```
bool UE::FSdfLayerBase::IsMuted() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791659)

<a id="sym-792841"></a>

## UE::FSdfLayerBase::SetMuted

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 196 · prototype

```
void UE::FSdfLayerBase::SetMuted(bool bMuted)
```

[Разбор связанной реализации](symbols-0792.md#sym-791660)

<a id="sym-792842"></a>

## UE::FSdfLayerUtils::SdfComputeAssetPathRelativeToLayer

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfLayer.h, строка 211 · prototype

```
UE_API FString UE::FSdfLayerUtils::SdfComputeAssetPathRelativeToLayer(const FSdfLayer & Anchor,const TCHAR * AssetPath)
```

[Разбор связанной реализации](symbols-0792.md#sym-791658)

<a id="sym-792843"></a>

## UE::FSdfPath::FSdfPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 32 · prototype

```
UE_API UE::FSdfPath::FSdfPath()
```

[Разбор связанной реализации](symbols-0792.md#sym-791664)

<a id="sym-792844"></a>

## UE::FSdfPath::FSdfPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 33 · prototype

```
UE_API UE::FSdfPath::FSdfPath(const TCHAR * InPath)
```

[Разбор связанной реализации](symbols-0792.md#sym-791667)

<a id="sym-792845"></a>

## UE::FSdfPath::FSdfPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 35 · prototype

```
UE_API UE::FSdfPath::FSdfPath(const FSdfPath & Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791665)

<a id="sym-792846"></a>

## UE::FSdfPath::FSdfPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 36 · prototype

```
UE_API UE::FSdfPath::FSdfPath(FSdfPath && Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791666)

<a id="sym-792847"></a>

## UE::FSdfPath::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 38 · prototype

```
UE_API FSdfPath & UE::FSdfPath::operator =(const FSdfPath & Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791668)

<a id="sym-792848"></a>

## UE::FSdfPath::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 39 · prototype

```
UE_API FSdfPath & UE::FSdfPath::operator =(FSdfPath && Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791669)

<a id="sym-792849"></a>

## UE::FSdfPath::~FSdfPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 41 · prototype

```
UE_API UE::FSdfPath::~FSdfPath()
```

[Разбор связанной реализации](symbols-0792.md#sym-791670)

<a id="sym-792850"></a>

## UE::FSdfPath::operator ==

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 43 · prototype

```
UE_API bool UE::FSdfPath::operator ==(const FSdfPath & Other) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791671)

<a id="sym-792851"></a>

## UE::FSdfPath::operator !=

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 44 · prototype

```
UE_API bool UE::FSdfPath::operator !=(const FSdfPath & Other) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791672)

<a id="sym-792852"></a>

## UE::FSdfPath::operator <

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 45 · prototype

```
UE_API bool UE::FSdfPath::operator <(const FSdfPath & Other) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791673)

<a id="sym-792853"></a>

## UE::FSdfPath::operator <=

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 46 · prototype

```
UE_API bool UE::FSdfPath::operator <=(const FSdfPath & Other) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791674)

<a id="sym-792854"></a>

## UE::FSdfPath::FSdfPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 54 · prototype

```
UE_API UE::FSdfPath::FSdfPath(const pxr::SdfPath & InSdfPath)
```

[Разбор связанной реализации](symbols-0792.md#sym-791677)

<a id="sym-792855"></a>

## UE::FSdfPath::FSdfPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 55 · prototype

```
UE_API UE::FSdfPath::FSdfPath(pxr::SdfPath && InSdfPath)
```

[Разбор связанной реализации](symbols-0792.md#sym-791678)

<a id="sym-792856"></a>

## UE::FSdfPath::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 56 · prototype

```
UE_API FSdfPath & UE::FSdfPath::operator =(const pxr::SdfPath & InSdfPath)
```

[Разбор связанной реализации](symbols-0792.md#sym-791679)

<a id="sym-792857"></a>

## UE::FSdfPath::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 57 · prototype

```
UE_API FSdfPath & UE::FSdfPath::operator =(pxr::SdfPath && InSdfPath)
```

[Разбор связанной реализации](symbols-0792.md#sym-791680)

<a id="sym-792858"></a>

## UE::FSdfPath::operator pxr::SdfPath&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 59 · prototype

```
UE_API UE::FSdfPath::operator pxr::SdfPath&()
```

[Разбор связанной реализации](symbols-0792.md#sym-791681)

<a id="sym-792859"></a>

## UE::FSdfPath::operator const pxr::SdfPath&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 60 · prototype

```
UE_API UE::FSdfPath::operator const pxr::SdfPath&() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791682)

<a id="sym-792860"></a>

## UE::FSdfPath::AbsoluteRootPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 65 · prototype

```
UE_API const FSdfPath & UE::FSdfPath::AbsoluteRootPath()
```

[Разбор связанной реализации](symbols-0792.md#sym-791683)

<a id="sym-792861"></a>

## UE::FSdfPath::IsValidPathString

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 70 · prototype

```
UE_API bool UE::FSdfPath::IsValidPathString(const TCHAR * PathString,FString * OutErrorMessage=nullptr)
```

[Разбор связанной реализации](symbols-0792.md#sym-791684)

Комментарий исходника

```
Returns true if PathString is a valid path string, meaning that passing the string
to the FSdfPath constructor will result in a valid, non-empty FSdfPath.
Otherwise, returns false and, if OutErrorMessage is not null, sets it to the parse error.
```

<a id="sym-792862"></a>

## UE::FSdfPath::IsEmpty

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 72 · prototype

```
UE_API bool UE::FSdfPath::IsEmpty() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791685)

<a id="sym-792863"></a>

## UE::FSdfPath::IsAbsoluteRootPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 74 · prototype

```
UE_API bool UE::FSdfPath::IsAbsoluteRootPath() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791686)

<a id="sym-792864"></a>

## UE::FSdfPath::IsPrimPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 75 · prototype

```
UE_API bool UE::FSdfPath::IsPrimPath() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791687)

<a id="sym-792865"></a>

## UE::FSdfPath::IsAbsoluteRootOrPrimPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 76 · prototype

```
UE_API bool UE::FSdfPath::IsAbsoluteRootOrPrimPath() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791688)

<a id="sym-792866"></a>

## UE::FSdfPath::IsPrimPropertyPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 77 · prototype

```
UE_API bool UE::FSdfPath::IsPrimPropertyPath() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791689)

<a id="sym-792867"></a>

## UE::FSdfPath::IsPropertyPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 78 · prototype

```
UE_API bool UE::FSdfPath::IsPropertyPath() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791690)

<a id="sym-792868"></a>

## UE::FSdfPath::IsRelationalAttributePath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 79 · prototype

```
UE_API bool UE::FSdfPath::IsRelationalAttributePath() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791691)

<a id="sym-792869"></a>

## UE::FSdfPath::IsTargetPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 80 · prototype

```
UE_API bool UE::FSdfPath::IsTargetPath() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791692)

<a id="sym-792870"></a>

## UE::FSdfPath::GetName

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 81 · prototype

```
UE_API FString UE::FSdfPath::GetName() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791693)

<a id="sym-792871"></a>

## UE::FSdfPath::GetElementString

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 82 · prototype

```
UE_API FString UE::FSdfPath::GetElementString() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791694)

<a id="sym-792872"></a>

## UE::FSdfPath::GetAbsoluteRootOrPrimPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 83 · prototype

```
UE_API FSdfPath UE::FSdfPath::GetAbsoluteRootOrPrimPath() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791695)

<a id="sym-792873"></a>

## UE::FSdfPath::ReplaceName

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 85 · prototype

```
UE_API FSdfPath UE::FSdfPath::ReplaceName(const TCHAR * NewLeafName) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791696)

<a id="sym-792874"></a>

## UE::FSdfPath::ReplacePrefix

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 86 · prototype

```
UE_API FSdfPath UE::FSdfPath::ReplacePrefix(const UE::FSdfPath & OldPrefix,const UE::FSdfPath & NewPrefix,bool FixTargetPaths=true) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791697)

<a id="sym-792875"></a>

## UE::FSdfPath::GetParentPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 90 · prototype

```
UE_API FSdfPath UE::FSdfPath::GetParentPath() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791698)

<a id="sym-792876"></a>

## UE::FSdfPath::GetPrimPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 91 · prototype

```
UE_API FSdfPath UE::FSdfPath::GetPrimPath() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791699)

<a id="sym-792877"></a>

## UE::FSdfPath::AppendPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 92 · prototype

```
UE_API FSdfPath UE::FSdfPath::AppendPath(const UE::FSdfPath & NewRelativeSuffix) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791700)

<a id="sym-792878"></a>

## UE::FSdfPath::AppendChild

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 93 · prototype

```
UE_API FSdfPath UE::FSdfPath::AppendChild(const TCHAR * ChildName) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791701)

<a id="sym-792879"></a>

## UE::FSdfPath::AppendProperty

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 94 · prototype

```
UE_API FSdfPath UE::FSdfPath::AppendProperty(FName PropertyName) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791702)

<a id="sym-792880"></a>

## UE::FSdfPath::StripAllVariantSelections

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 96 · prototype

```
UE_API FSdfPath UE::FSdfPath::StripAllVariantSelections() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791703)

<a id="sym-792881"></a>

## UE::FSdfPath::GetString

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 98 · prototype

```
UE_API FString UE::FSdfPath::GetString() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791704)

<a id="sym-792882"></a>

## UE::FSdfPath::GetPrefixes

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 100 · prototype

```
UE_API TArray<FSdfPath> UE::FSdfPath::GetPrefixes() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791705)

<a id="sym-792883"></a>

## UE::FSdfPath::GetPathElementCount

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 101 · prototype

```
UE_API int32 UE::FSdfPath::GetPathElementCount() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791706)

<a id="sym-792884"></a>

## UE::FSdfPath::HasPrefix

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 103 · prototype

```
UE_API bool UE::FSdfPath::HasPrefix(const UE::FSdfPath & Prefix) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791707)

<a id="sym-792885"></a>

## UE::FSdfPath::MakeAbsolutePath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 105 · prototype

```
UE_API FSdfPath UE::FSdfPath::MakeAbsolutePath(const FSdfPath & Anchor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-792886"></a>

## UE::FSdfPath::MakeRelativePath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPath.h, строка 106 · prototype

```
UE_API FSdfPath UE::FSdfPath::MakeRelativePath(const FSdfPath & Anchor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-792887"></a>

## UE::FSdfPayloadsProxy::FSdfPayloadsProxy

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPayloadsProxy.h, строка 36 · prototype

```
UE::FSdfPayloadsProxy::FSdfPayloadsProxy()
```

[Разбор связанной реализации](symbols-0792.md#sym-791713)

<a id="sym-792888"></a>

## UE::FSdfPayloadsProxy::FSdfPayloadsProxy

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPayloadsProxy.h, строка 38 · prototype

```
UE::FSdfPayloadsProxy::FSdfPayloadsProxy(const FSdfPayloadsProxy & Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791714)

<a id="sym-792889"></a>

## UE::FSdfPayloadsProxy::FSdfPayloadsProxy

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPayloadsProxy.h, строка 39 · prototype

```
UE::FSdfPayloadsProxy::FSdfPayloadsProxy(FSdfPayloadsProxy && Other)
```

Вхождение вызова · строки 39–39

```
39 В теле другой функции вызывается FSdfPayloadsProxy(FSdfPayloadsProxy&& Other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-792890"></a>

## UE::FSdfPayloadsProxy::~FSdfPayloadsProxy

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPayloadsProxy.h, строка 40 · prototype

```
UE::FSdfPayloadsProxy::~FSdfPayloadsProxy()
```

[Разбор связанной реализации](symbols-0792.md#sym-791716)

<a id="sym-792891"></a>

## UE::FSdfPayloadsProxy::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPayloadsProxy.h, строка 42 · prototype

```
FSdfPayloadsProxy & UE::FSdfPayloadsProxy::operator =(const FSdfPayloadsProxy & Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791717)

<a id="sym-792892"></a>

## UE::FSdfPayloadsProxy::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPayloadsProxy.h, строка 43 · prototype

```
FSdfPayloadsProxy & UE::FSdfPayloadsProxy::operator =(FSdfPayloadsProxy && Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791718)

<a id="sym-792893"></a>

## UE::FSdfPayloadsProxy::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPayloadsProxy.h, строка 45 · prototype

```
UE::FSdfPayloadsProxy::operator bool() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791719)

<a id="sym-792894"></a>

## UE::FSdfPayloadsProxy::FSdfPayloadsProxy

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPayloadsProxy.h, строка 50 · prototype

```
UE::FSdfPayloadsProxy::FSdfPayloadsProxy(const pxr::SdfPayloadsProxy & InSdfPayloadsProxy)
```

[Разбор связанной реализации](symbols-0792.md#sym-791720)

<a id="sym-792895"></a>

## UE::FSdfPayloadsProxy::FSdfPayloadsProxy

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPayloadsProxy.h, строка 51 · prototype

```
UE::FSdfPayloadsProxy::FSdfPayloadsProxy(pxr::SdfPayloadsProxy && InSdfPayloadsProxy)
```

[Разбор связанной реализации](symbols-0792.md#sym-791721)

<a id="sym-792896"></a>

## UE::FSdfPayloadsProxy::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPayloadsProxy.h, строка 52 · prototype

```
FSdfPayloadsProxy & UE::FSdfPayloadsProxy::operator =(const pxr::SdfPayloadsProxy & InSdfPayloadsProxy)
```

[Разбор связанной реализации](symbols-0792.md#sym-791722)

<a id="sym-792897"></a>

## UE::FSdfPayloadsProxy::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPayloadsProxy.h, строка 53 · prototype

```
FSdfPayloadsProxy & UE::FSdfPayloadsProxy::operator =(pxr::SdfPayloadsProxy && InSdfPayloadsProxy)
```

[Разбор связанной реализации](symbols-0792.md#sym-791723)

<a id="sym-792898"></a>

## UE::FSdfPayloadsProxy::operator pxr::SdfPayloadsProxy&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPayloadsProxy.h, строка 55 · prototype

```
UE::FSdfPayloadsProxy::operator pxr::SdfPayloadsProxy&()
```

[Разбор связанной реализации](symbols-0792.md#sym-791724)

<a id="sym-792899"></a>

## UE::FSdfPayloadsProxy::operator const pxr::SdfPayloadsProxy&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPayloadsProxy.h, строка 56 · prototype

```
UE::FSdfPayloadsProxy::operator const pxr::SdfPayloadsProxy&() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791725)

<a id="sym-792900"></a>

## UE::FSdfPayloadsProxy::GetAppliedItems

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPayloadsProxy.h, строка 61 · prototype

```
TArray<FSdfPayload> UE::FSdfPayloadsProxy::GetAppliedItems() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791726)

<a id="sym-792901"></a>

## UE::FSdfPrimSpec::FSdfPrimSpec

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPrimSpec.h, строка 60 · prototype

```
UE::FSdfPrimSpec::FSdfPrimSpec()
```

[Разбор связанной реализации](symbols-0792.md#sym-791731)

<a id="sym-792902"></a>

## UE::FSdfPrimSpec::FSdfPrimSpec

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPrimSpec.h, строка 62 · prototype

```
UE::FSdfPrimSpec::FSdfPrimSpec(const FSdfPrimSpec & Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791732)

<a id="sym-792903"></a>

## UE::FSdfPrimSpec::FSdfPrimSpec

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPrimSpec.h, строка 63 · prototype

```
UE::FSdfPrimSpec::FSdfPrimSpec(FSdfPrimSpec && Other)
```

Вхождение вызова · строки 63–63

```
63 В теле другой функции вызывается FSdfPrimSpec(FSdfPrimSpec&& Other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-792904"></a>

## UE::FSdfPrimSpec::~FSdfPrimSpec

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPrimSpec.h, строка 64 · prototype

```
UE::FSdfPrimSpec::~FSdfPrimSpec()
```

[Разбор связанной реализации](symbols-0792.md#sym-791734)

<a id="sym-792905"></a>

## UE::FSdfPrimSpec::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPrimSpec.h, строка 66 · prototype

```
FSdfPrimSpec & UE::FSdfPrimSpec::operator =(const FSdfPrimSpec & Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791735)

<a id="sym-792906"></a>

## UE::FSdfPrimSpec::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPrimSpec.h, строка 67 · prototype

```
FSdfPrimSpec & UE::FSdfPrimSpec::operator =(FSdfPrimSpec && Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791736)

<a id="sym-792907"></a>

## UE::FSdfPrimSpec::operator ==

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPrimSpec.h, строка 69 · prototype

```
bool UE::FSdfPrimSpec::operator ==(const FSdfPrimSpec & Other) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791738)

<a id="sym-792908"></a>

## UE::FSdfPrimSpec::operator !=

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPrimSpec.h, строка 70 · prototype

```
bool UE::FSdfPrimSpec::operator !=(const FSdfPrimSpec & Other) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791739)

<a id="sym-792909"></a>

## UE::FSdfPrimSpec::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPrimSpec.h, строка 72 · prototype

```
UE::FSdfPrimSpec::operator bool() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791737)

<a id="sym-792910"></a>

## UE::FSdfPrimSpec::FSdfPrimSpec

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPrimSpec.h, строка 77 · prototype

```
UE::FSdfPrimSpec::FSdfPrimSpec(const pxr::SdfPrimSpecHandle & InSdfPrimSpec)
```

[Разбор связанной реализации](symbols-0792.md#sym-791740)

<a id="sym-792911"></a>

## UE::FSdfPrimSpec::FSdfPrimSpec

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPrimSpec.h, строка 78 · prototype

```
UE::FSdfPrimSpec::FSdfPrimSpec(pxr::SdfPrimSpecHandle && InSdfPrimSpec)
```

[Разбор связанной реализации](symbols-0792.md#sym-791741)

<a id="sym-792912"></a>

## UE::FSdfPrimSpec::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPrimSpec.h, строка 79 · prototype

```
FSdfPrimSpec & UE::FSdfPrimSpec::operator =(const pxr::SdfPrimSpecHandle & InSdfPrimSpec)
```

[Разбор связанной реализации](symbols-0792.md#sym-791742)

<a id="sym-792913"></a>

## UE::FSdfPrimSpec::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPrimSpec.h, строка 80 · prototype

```
FSdfPrimSpec & UE::FSdfPrimSpec::operator =(pxr::SdfPrimSpecHandle && InSdfPrimSpec)
```

[Разбор связанной реализации](symbols-0792.md#sym-791743)

<a id="sym-792914"></a>

## UE::FSdfPrimSpec::operator pxr::SdfPrimSpecHandle&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPrimSpec.h, строка 82 · prototype

```
UE::FSdfPrimSpec::operator pxr::SdfPrimSpecHandle&()
```

[Разбор связанной реализации](symbols-0792.md#sym-791744)

<a id="sym-792915"></a>

## UE::FSdfPrimSpec::operator const pxr::SdfPrimSpecHandle&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPrimSpec.h, строка 83 · prototype

```
UE::FSdfPrimSpec::operator const pxr::SdfPrimSpecHandle&() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791745)

<a id="sym-792916"></a>

## UE::FSdfPrimSpec::GetSpecType

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPrimSpec.h, строка 88 · prototype

```
ESdfSpecType UE::FSdfPrimSpec::GetSpecType() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791746)

<a id="sym-792917"></a>

## UE::FSdfPrimSpec::GetLayer

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPrimSpec.h, строка 89 · prototype

```
FSdfLayerWeak UE::FSdfPrimSpec::GetLayer() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791747)

<a id="sym-792918"></a>

## UE::FSdfPrimSpec::GetPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPrimSpec.h, строка 90 · prototype

```
FSdfPath UE::FSdfPrimSpec::GetPath() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791748)

<a id="sym-792919"></a>

## UE::FSdfPrimSpec::GetRealNameParent

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPrimSpec.h, строка 92 · prototype

```
FSdfPrimSpec UE::FSdfPrimSpec::GetRealNameParent() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791749)

<a id="sym-792920"></a>

## UE::FSdfPrimSpec::RemoveNameChild

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPrimSpec.h, строка 93 · prototype

```
bool UE::FSdfPrimSpec::RemoveNameChild(const FSdfPrimSpec & Child)
```

[Разбор связанной реализации](symbols-0792.md#sym-791750)

<a id="sym-792921"></a>

## UE::FSdfPrimSpec::GetAttributeAtPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPrimSpec.h, строка 95 · prototype

```
UE::FSdfAttributeSpec UE::FSdfPrimSpec::GetAttributeAtPath(const UE::FSdfPath & Path) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791751)

<a id="sym-792922"></a>

## UE::FSdfPrimSpec::GetPayloadList

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPrimSpec.h, строка 97 · prototype

```
FSdfPayloadsProxy UE::FSdfPrimSpec::GetPayloadList() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791752)

<a id="sym-792923"></a>

## UE::FSdfPrimSpec::GetReferenceList

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPrimSpec.h, строка 98 · prototype

```
FSdfReferencesProxy UE::FSdfPrimSpec::GetReferenceList() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791753)

<a id="sym-792924"></a>

## UE::FSdfPrimSpec::GetTypeName

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPrimSpec.h, строка 100 · prototype

```
FName UE::FSdfPrimSpec::GetTypeName() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791754)

<a id="sym-792925"></a>

## UE::FSdfPrimSpec::GetName

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfPrimSpec.h, строка 101 · prototype

```
FName UE::FSdfPrimSpec::GetName() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791755)

<a id="sym-792926"></a>

## UE::FSdfReferencesProxy::FSdfReferencesProxy

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfReferencesProxy.h, строка 36 · prototype

```
UE::FSdfReferencesProxy::FSdfReferencesProxy()
```

[Разбор связанной реализации](symbols-0792.md#sym-791759)

<a id="sym-792927"></a>

## UE::FSdfReferencesProxy::FSdfReferencesProxy

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfReferencesProxy.h, строка 38 · prototype

```
UE::FSdfReferencesProxy::FSdfReferencesProxy(const FSdfReferencesProxy & Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791760)

<a id="sym-792928"></a>

## UE::FSdfReferencesProxy::FSdfReferencesProxy

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfReferencesProxy.h, строка 39 · prototype

```
UE::FSdfReferencesProxy::FSdfReferencesProxy(FSdfReferencesProxy && Other)
```

Вхождение вызова · строки 39–39

```
39 В теле другой функции вызывается FSdfReferencesProxy(FSdfReferencesProxy&& Other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-792929"></a>

## UE::FSdfReferencesProxy::~FSdfReferencesProxy

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfReferencesProxy.h, строка 40 · prototype

```
UE::FSdfReferencesProxy::~FSdfReferencesProxy()
```

[Разбор связанной реализации](symbols-0792.md#sym-791762)

<a id="sym-792930"></a>

## UE::FSdfReferencesProxy::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfReferencesProxy.h, строка 42 · prototype

```
FSdfReferencesProxy & UE::FSdfReferencesProxy::operator =(const FSdfReferencesProxy & Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791763)

<a id="sym-792931"></a>

## UE::FSdfReferencesProxy::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfReferencesProxy.h, строка 43 · prototype

```
FSdfReferencesProxy & UE::FSdfReferencesProxy::operator =(FSdfReferencesProxy && Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791764)

<a id="sym-792932"></a>

## UE::FSdfReferencesProxy::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfReferencesProxy.h, строка 45 · prototype

```
UE::FSdfReferencesProxy::operator bool() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791765)

<a id="sym-792933"></a>

## UE::FSdfReferencesProxy::FSdfReferencesProxy

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfReferencesProxy.h, строка 50 · prototype

```
UE::FSdfReferencesProxy::FSdfReferencesProxy(const pxr::SdfReferencesProxy & InSdfReferencesProxy)
```

[Разбор связанной реализации](symbols-0792.md#sym-791766)

<a id="sym-792934"></a>

## UE::FSdfReferencesProxy::FSdfReferencesProxy

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfReferencesProxy.h, строка 51 · prototype

```
UE::FSdfReferencesProxy::FSdfReferencesProxy(pxr::SdfReferencesProxy && InSdfReferencesProxy)
```

[Разбор связанной реализации](symbols-0792.md#sym-791767)

<a id="sym-792935"></a>

## UE::FSdfReferencesProxy::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfReferencesProxy.h, строка 52 · prototype

```
FSdfReferencesProxy & UE::FSdfReferencesProxy::operator =(const pxr::SdfReferencesProxy & InSdfReferencesProxy)
```

[Разбор связанной реализации](symbols-0792.md#sym-791768)

<a id="sym-792936"></a>

## UE::FSdfReferencesProxy::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfReferencesProxy.h, строка 53 · prototype

```
FSdfReferencesProxy & UE::FSdfReferencesProxy::operator =(pxr::SdfReferencesProxy && InSdfReferencesProxy)
```

[Разбор связанной реализации](symbols-0792.md#sym-791769)

<a id="sym-792937"></a>

## UE::FSdfReferencesProxy::operator pxr::SdfReferencesProxy&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfReferencesProxy.h, строка 55 · prototype

```
UE::FSdfReferencesProxy::operator pxr::SdfReferencesProxy&()
```

[Разбор связанной реализации](symbols-0792.md#sym-791770)

<a id="sym-792938"></a>

## UE::FSdfReferencesProxy::operator const pxr::SdfReferencesProxy&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfReferencesProxy.h, строка 56 · prototype

```
UE::FSdfReferencesProxy::operator const pxr::SdfReferencesProxy&() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791771)

<a id="sym-792939"></a>

## UE::FSdfReferencesProxy::GetAppliedItems

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/SdfReferencesProxy.h, строка 61 · prototype

```
TArray<FSdfReference> UE::FSdfReferencesProxy::GetAppliedItems() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791772)

<a id="sym-792940"></a>

## UE::FUsdAttribute::FUsdAttribute

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 38 · prototype

```
UE::FUsdAttribute::FUsdAttribute()
```

[Разбор связанной реализации](symbols-0792.md#sym-791776)

<a id="sym-792941"></a>

## UE::FUsdAttribute::FUsdAttribute

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 40 · prototype

```
UE::FUsdAttribute::FUsdAttribute(const FUsdAttribute & Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791777)

<a id="sym-792942"></a>

## UE::FUsdAttribute::FUsdAttribute

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 41 · prototype

```
UE::FUsdAttribute::FUsdAttribute(FUsdAttribute && Other)
```

Вхождение вызова · строки 41–41

```
41 В теле другой функции вызывается FUsdAttribute(FUsdAttribute&& Other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-792943"></a>

## UE::FUsdAttribute::~FUsdAttribute

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 42 · prototype

```
UE::FUsdAttribute::~FUsdAttribute()
```

[Разбор связанной реализации](symbols-0792.md#sym-791779)

<a id="sym-792944"></a>

## UE::FUsdAttribute::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 44 · prototype

```
FUsdAttribute & UE::FUsdAttribute::operator =(const FUsdAttribute & Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791780)

<a id="sym-792945"></a>

## UE::FUsdAttribute::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 45 · prototype

```
FUsdAttribute & UE::FUsdAttribute::operator =(FUsdAttribute && Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791781)

<a id="sym-792946"></a>

## UE::FUsdAttribute::operator ==

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 47 · prototype

```
bool UE::FUsdAttribute::operator ==(const FUsdAttribute & Other) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791782)

<a id="sym-792947"></a>

## UE::FUsdAttribute::operator !=

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 48 · prototype

```
bool UE::FUsdAttribute::operator !=(const FUsdAttribute & Other) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791783)

<a id="sym-792948"></a>

## UE::FUsdAttribute::operator bool

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 50 · prototype

```
UE::FUsdAttribute::operator bool() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791784)

<a id="sym-792949"></a>

## UE::FUsdAttribute::FUsdAttribute

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 55 · prototype

```
UE::FUsdAttribute::FUsdAttribute(const pxr::UsdAttribute & InUsdAttribute)
```

[Разбор связанной реализации](symbols-0792.md#sym-791785)

<a id="sym-792950"></a>

## UE::FUsdAttribute::FUsdAttribute

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 56 · prototype

```
UE::FUsdAttribute::FUsdAttribute(pxr::UsdAttribute && InUsdAttribute)
```

[Разбор связанной реализации](symbols-0792.md#sym-791786)

<a id="sym-792951"></a>

## UE::FUsdAttribute::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 57 · prototype

```
FUsdAttribute & UE::FUsdAttribute::operator =(const pxr::UsdAttribute & InUsdAttribute)
```

[Разбор связанной реализации](symbols-0792.md#sym-791787)

<a id="sym-792952"></a>

## UE::FUsdAttribute::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 58 · prototype

```
FUsdAttribute & UE::FUsdAttribute::operator =(pxr::UsdAttribute && InUsdAttribute)
```

[Разбор связанной реализации](symbols-0792.md#sym-791788)

<a id="sym-792953"></a>

## UE::FUsdAttribute::operator pxr::UsdAttribute&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 60 · prototype

```
UE::FUsdAttribute::operator pxr::UsdAttribute&()
```

[Разбор связанной реализации](symbols-0792.md#sym-791789)

<a id="sym-792954"></a>

## UE::FUsdAttribute::operator const pxr::UsdAttribute&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 61 · prototype

```
UE::FUsdAttribute::operator const pxr::UsdAttribute&() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791790)

<a id="sym-792955"></a>

## UE::FUsdAttribute::operator pxr::UsdProperty&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 66 · prototype

```
UE::FUsdAttribute::operator pxr::UsdProperty&()
```

[Разбор связанной реализации](symbols-0792.md#sym-791791)

Комментарий исходника

```
Also define the conversion operators directly to the base class as we can't "forward declare the class
inheritance", but it is nice to be able to pass an UE::FUsdAttribute to a function that takes an
pxr::UsdProperty directly
```

<a id="sym-792956"></a>

## UE::FUsdAttribute::operator const pxr::UsdProperty&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 67 · prototype

```
UE::FUsdAttribute::operator const pxr::UsdProperty&() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791792)

<a id="sym-792957"></a>

## UE::FUsdAttribute::GetMetadata

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 72 · prototype

```
bool UE::FUsdAttribute::GetMetadata(const TCHAR * Key,UE::FVtValue & Value) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791793)

<a id="sym-792958"></a>

## UE::FUsdAttribute::HasMetadata

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 73 · prototype

```
bool UE::FUsdAttribute::HasMetadata(const TCHAR * Key) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791794)

<a id="sym-792959"></a>

## UE::FUsdAttribute::SetMetadata

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 74 · prototype

```
bool UE::FUsdAttribute::SetMetadata(const TCHAR * Key,const UE::FVtValue & Value) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791795)

<a id="sym-792960"></a>

## UE::FUsdAttribute::ClearMetadata

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 75 · prototype

```
bool UE::FUsdAttribute::ClearMetadata(const TCHAR * Key) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791796)

<a id="sym-792961"></a>

## UE::FUsdAttribute::GetName

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 79 · prototype

```
FName UE::FUsdAttribute::GetName() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791797)

<a id="sym-792962"></a>

## UE::FUsdAttribute::GetBaseName

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 80 · prototype

```
FName UE::FUsdAttribute::GetBaseName() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791798)

<a id="sym-792963"></a>

## UE::FUsdAttribute::GetTypeName

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 81 · prototype

```
FName UE::FUsdAttribute::GetTypeName() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791799)

<a id="sym-792964"></a>

## UE::FUsdAttribute::GetCPPTypeName

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 82 · prototype

```
FString UE::FUsdAttribute::GetCPPTypeName() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791800)

<a id="sym-792965"></a>

## UE::FUsdAttribute::GetTimeSamples

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 84 · prototype

```
bool UE::FUsdAttribute::GetTimeSamples(TArray<double> & Times) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791801)

<a id="sym-792966"></a>

## UE::FUsdAttribute::GetNumTimeSamples

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 85 · prototype

```
size_t UE::FUsdAttribute::GetNumTimeSamples() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791802)

<a id="sym-792967"></a>

## UE::FUsdAttribute::HasValue

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 87 · prototype

```
bool UE::FUsdAttribute::HasValue() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791803)

<a id="sym-792968"></a>

## UE::FUsdAttribute::HasAuthoredValue

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 88 · prototype

```
bool UE::FUsdAttribute::HasAuthoredValue() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791804)

<a id="sym-792969"></a>

## UE::FUsdAttribute::HasFallbackValue

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 89 · prototype

```
bool UE::FUsdAttribute::HasFallbackValue() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791805)

<a id="sym-792970"></a>

## UE::FUsdAttribute::ValueMightBeTimeVarying

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 91 · prototype

```
bool UE::FUsdAttribute::ValueMightBeTimeVarying() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791806)

<a id="sym-792971"></a>

## UE::FUsdAttribute::Get

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 93 · prototype

```
bool UE::FUsdAttribute::Get(UE::FVtValue & Value,TOptional<double> Time={}) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791807)

<a id="sym-792972"></a>

## UE::FUsdAttribute::GetResolveInfo

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 95 · prototype

```
FUsdResolveInfo UE::FUsdAttribute::GetResolveInfo(double Time) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791808)

<a id="sym-792973"></a>

## UE::FUsdAttribute::Set

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 97 · prototype

```
bool UE::FUsdAttribute::Set(const UE::FVtValue & Value,TOptional<double> Time={}) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791809)

<a id="sym-792974"></a>

## UE::FUsdAttribute::Get

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 100 · prototype

```
bool UE::FUsdAttribute::Get(T & Value,TOptional<double> Time={}) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791816)

<a id="sym-792975"></a>

## UE::FUsdAttribute::Clear

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 102 · prototype

```
bool UE::FUsdAttribute::Clear() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791810)

<a id="sym-792976"></a>

## UE::FUsdAttribute::ClearAtTime

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 103 · prototype

```
bool UE::FUsdAttribute::ClearAtTime(double Time) const
```

[Разбор связанной реализации](symbols-0792.md#sym-791811)

<a id="sym-792977"></a>

## UE::FUsdAttribute::ClearConnections

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 105 · prototype

```
bool UE::FUsdAttribute::ClearConnections() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791812)

<a id="sym-792978"></a>

## UE::FUsdAttribute::GetUnionedTimeSamples

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 107 · prototype

```
bool UE::FUsdAttribute::GetUnionedTimeSamples(const TArray<UE::FUsdAttribute> & Attrs,TArray<double> & OutTimes)
```

[Разбор связанной реализации](symbols-0792.md#sym-791813)

<a id="sym-792979"></a>

## UE::FUsdAttribute::GetPath

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 109 · prototype

```
FSdfPath UE::FUsdAttribute::GetPath() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791814)

<a id="sym-792980"></a>

## UE::FUsdAttribute::GetPrim

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 110 · prototype

```
FUsdPrim UE::FUsdAttribute::GetPrim() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791815)

<a id="sym-792981"></a>

## UsdUtils::GetAttributeValue

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 121 · prototype

```
ValueType UsdUtils::GetAttributeValue(const UE::FUsdPrim & Prim,FStringView AttributeName,TOptional<double> Time={})
```

[Разбор связанной реализации](symbols-0792.md#sym-791817)

Комментарий исходника

```
Returns the attribute value for the given prim and attribute name. If the attribute doesn't exist, it returns the default value for the type.
```

<a id="sym-792982"></a>

## UsdUtils::GetAuthoredAttributeValue

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdAttribute.h, строка 127 · prototype

```
bool UsdUtils::GetAuthoredAttributeValue(const UE::FUsdPrim & InPrim,FStringView InAttributeName,ValueType & OutValue,TOptional<double> InTime={})
```

[Разбор связанной реализации](symbols-0792.md#sym-791818)

Комментарий исходника

```
Outputs the authored attribute value for the given prim and attribute name, and returns true.
If the attribute doesn't exist, returns false and leaves OutValue unassigned.
If the attribute does exist but has no authored opinion, returns false but assigns OutValue with the attribute's fallback value, if possible.
```

<a id="sym-792983"></a>

## UE::FUsdEditContext::FUsdEditContext

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdEditContext.h, строка 23 · prototype

```
UE::FUsdEditContext::FUsdEditContext(const FUsdEditContext & Other)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-792984"></a>

## UE::FUsdEditContext::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdEditContext.h, строка 24 · prototype

```
FUsdEditContext & UE::FUsdEditContext::operator =(const FUsdEditContext & Other)
```

Явное объявление · строки 24–24

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-792985"></a>

## UE::FUsdEditContext::FUsdEditContext

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdEditContext.h, строка 27 · prototype

```
UE_API UE::FUsdEditContext::FUsdEditContext(const FUsdStageWeak & Stage)
```

[Разбор связанной реализации](symbols-0792.md#sym-791888)

<a id="sym-792986"></a>

## UE::FUsdEditContext::FUsdEditContext

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdEditContext.h, строка 28 · prototype

```
UE_API UE::FUsdEditContext::FUsdEditContext(const FUsdStageWeak & Stage,const FSdfLayer & EditTarget)
```

[Разбор связанной реализации](symbols-0792.md#sym-791889)

<a id="sym-792987"></a>

## UE::FUsdEditContext::~FUsdEditContext

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdEditContext.h, строка 29 · prototype

```
UE_API UE::FUsdEditContext::~FUsdEditContext()
```

[Разбор связанной реализации](symbols-0792.md#sym-791890)

<a id="sym-792988"></a>

## UE::FUsdGeomBBoxCache::FUsdGeomBBoxCache

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdGeomBBoxCache.h, строка 41 · prototype

```
UE::FUsdGeomBBoxCache::FUsdGeomBBoxCache(double Time,EUsdPurpose IncludedPurposeFlags,bool bUseExtentsHint=false,bool bIgnoreVisibility=false)
```

[Разбор связанной реализации](symbols-0792.md#sym-791894)

<a id="sym-792989"></a>

## UE::FUsdGeomBBoxCache::FUsdGeomBBoxCache

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdGeomBBoxCache.h, строка 42 · prototype

```
UE::FUsdGeomBBoxCache::FUsdGeomBBoxCache(const FUsdGeomBBoxCache & Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791895)

<a id="sym-792990"></a>

## UE::FUsdGeomBBoxCache::FUsdGeomBBoxCache

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdGeomBBoxCache.h, строка 43 · prototype

```
UE::FUsdGeomBBoxCache::FUsdGeomBBoxCache(FUsdGeomBBoxCache && Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791896)

<a id="sym-792991"></a>

## UE::FUsdGeomBBoxCache::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdGeomBBoxCache.h, строка 45 · prototype

```
FUsdGeomBBoxCache & UE::FUsdGeomBBoxCache::operator =(const FUsdGeomBBoxCache & Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791897)

<a id="sym-792992"></a>

## UE::FUsdGeomBBoxCache::operator =

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdGeomBBoxCache.h, строка 46 · prototype

```
FUsdGeomBBoxCache & UE::FUsdGeomBBoxCache::operator =(FUsdGeomBBoxCache && Other)
```

[Разбор связанной реализации](symbols-0792.md#sym-791898)

<a id="sym-792993"></a>

## UE::FUsdGeomBBoxCache::~FUsdGeomBBoxCache

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdGeomBBoxCache.h, строка 48 · prototype

```
UE::FUsdGeomBBoxCache::~FUsdGeomBBoxCache()
```

[Разбор связанной реализации](symbols-0792.md#sym-791899)

<a id="sym-792994"></a>

## UE::FUsdGeomBBoxCache::FUsdGeomBBoxCache

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdGeomBBoxCache.h, строка 53 · prototype

```
UE::FUsdGeomBBoxCache::FUsdGeomBBoxCache(const pxr::UsdGeomBBoxCache & InUsdGeomBBoxCache)
```

[Разбор связанной реализации](symbols-0792.md#sym-791900)

<a id="sym-792995"></a>

## UE::FUsdGeomBBoxCache::FUsdGeomBBoxCache

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdGeomBBoxCache.h, строка 54 · prototype

```
UE::FUsdGeomBBoxCache::FUsdGeomBBoxCache(pxr::UsdGeomBBoxCache && InUsdGeomBBoxCache)
```

[Разбор связанной реализации](symbols-0792.md#sym-791901)

<a id="sym-792996"></a>

## UE::FUsdGeomBBoxCache::operator pxr::UsdGeomBBoxCache&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdGeomBBoxCache.h, строка 56 · prototype

```
UE::FUsdGeomBBoxCache::operator pxr::UsdGeomBBoxCache&()
```

[Разбор связанной реализации](symbols-0792.md#sym-791902)

<a id="sym-792997"></a>

## UE::FUsdGeomBBoxCache::operator const pxr::UsdGeomBBoxCache&

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdGeomBBoxCache.h, строка 57 · prototype

```
UE::FUsdGeomBBoxCache::operator const pxr::UsdGeomBBoxCache&() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791903)

<a id="sym-792998"></a>

## UE::FUsdGeomBBoxCache::Clear

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdGeomBBoxCache.h, строка 62 · prototype

```
void UE::FUsdGeomBBoxCache::Clear()
```

[Разбор связанной реализации](symbols-0792.md#sym-791904)

<a id="sym-792999"></a>

## UE::FUsdGeomBBoxCache::SetIncludedPurposes

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdGeomBBoxCache.h, строка 64 · prototype

```
void UE::FUsdGeomBBoxCache::SetIncludedPurposes(EUsdPurpose IncludedPurposeFlags)
```

[Разбор связанной реализации](symbols-0792.md#sym-791905)

<a id="sym-793000"></a>

## UE::FUsdGeomBBoxCache::GetIncludedPurposes

Plugins/Runtime/USDCore/Source/UnrealUSDWrapper/Public/UsdWrappers/UsdGeomBBoxCache.h, строка 65 · prototype

```
EUsdPurpose UE::FUsdGeomBBoxCache::GetIncludedPurposes() const
```

[Разбор связанной реализации](symbols-0792.md#sym-791906)

