# Записи 1581001–1582000

[По модулям](README.md) · [Предыдущий том](symbols-1581.md) · [Следующий том](symbols-1583.md)

<a id="sym-1581001"></a>

## UE::Editor::DataStorage::FToString::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 256 · function

```
FString UE::Editor::DataStorage::FToString::operator ()(double Value)
```

AST · строки 256–256

```
256 Возвращает FString::SanitizeFloat(Value)
256 Операция — ;
```

<a id="sym-1581002"></a>

## UE::Editor::DataStorage::FToString::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 257 · function

```
FString UE::Editor::DataStorage::FToString::operator ()(const FString & Value)
```

AST · строки 257–257

```
257 Возвращает Value
```

<a id="sym-1581003"></a>

## UE::Editor::DataStorage::FToString::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 258 · function

```
FString UE::Editor::DataStorage::FToString::operator ()(const FStringView & Value)
```

Возвращает результат FString с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–258

```
258 Возвращает FString(Value)
```

<a id="sym-1581004"></a>

## UE::Editor::DataStorage::FToString::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 259 · function

```
FString UE::Editor::DataStorage::FToString::operator ()(const FName & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–259

```
259 Возвращает Value.ToString()
```

<a id="sym-1581005"></a>

## UE::Editor::DataStorage::FToString::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 260 · function

```
FString UE::Editor::DataStorage::FToString::operator ()(const FName * Value)
```

Возвращает результат Value->ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–260

```
260 Возвращает Value->ToString()
```

<a id="sym-1581006"></a>

## UE::Editor::DataStorage::FToString::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 261 · function

```
FString UE::Editor::DataStorage::FToString::operator ()(const FSoftObjectPath * Value)
```

Возвращает результат Value->ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–261

```
261 Возвращает Value->ToString()
```

<a id="sym-1581007"></a>

## UE::Editor::DataStorage::FToString::operator ()

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 262 · function

```
FString UE::Editor::DataStorage::FToString::operator ()(const TUniquePtr<FSoftObjectPath> & Value)
```

AST · строки 262–262

```
262 Возвращает Value ? Value->ToString() : TEXT("Empty path")
```

<a id="sym-1581008"></a>

## UE::Editor::DataStorage::FKeyIssue::FKeyIssue

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 269 · function

```
UE::Editor::DataStorage::FKeyIssue::FKeyIssue(const FString::ElementType * Description)
```

AST · строки 269–272

```
270 Инициализирует — : Description(Description)
271 Пустое тело функции.
```

<a id="sym-1581009"></a>

## UE::Editor::DataStorage::FKeyIssue::FKeyIssue

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 274 · function

```
UE::Editor::DataStorage::FKeyIssue::FKeyIssue(FString Description)
```

AST · строки 274–277

```
275 Инициализирует — : Description(MoveTemp(Description))
276 Пустое тело функции.
```

<a id="sym-1581010"></a>

## UE::Editor::DataStorage::FKeyIssue::FKeyIssue

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 279 · function

```
UE::Editor::DataStorage::FKeyIssue::FKeyIssue(FStringView Description)
```

AST · строки 279–282

```
280 Инициализирует — : Description(Description)
281 Пустое тело функции.
```

<a id="sym-1581011"></a>

## UE::Editor::DataStorage::FKeyIssue::FKeyIssue

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 284 · function

```
UE::Editor::DataStorage::FKeyIssue::FKeyIssue(const FKeyIssueView & Description)
```

AST · строки 284–287

```
285 Инициализирует — : Description(Description.Description)
286 Пустое тело функции.
```

<a id="sym-1581012"></a>

## UE::Editor::DataStorage::FKeyIssue::operator ==

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 289 · function

```
bool UE::Editor::DataStorage::FKeyIssue::operator ==(const FKeyIssueView & Rhs) const
```

Результат определяет оператор == для левого операнда Description и правого операнда Rhs.Description.

AST · строки 289–292

```
291 Возвращает Description == Rhs.Description
```

<a id="sym-1581013"></a>

## UE::Editor::DataStorage::FKeyIssue::operator !=

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 294 · function

```
bool UE::Editor::DataStorage::FKeyIssue::operator !=(const FKeyIssueView & Rhs) const
```

Результат определяет оператор != для левого операнда Description и правого операнда Rhs.Description.

AST · строки 294–297

```
296 Возвращает Description != Rhs.Description
```

<a id="sym-1581014"></a>

## UE::Editor::DataStorage::FKeyIssueView::FKeyIssueView

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 304 · function

```
UE::Editor::DataStorage::FKeyIssueView::FKeyIssueView(FStringView Description)
```

AST · строки 304–307

```
305 Инициализирует — : Description(Description)
306 Пустое тело функции.
```

<a id="sym-1581015"></a>

## UE::Editor::DataStorage::FKeyIssueView::FKeyIssueView

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 309 · function

```
UE::Editor::DataStorage::FKeyIssueView::FKeyIssueView(const FKeyIssue & Description)
```

AST · строки 309–312

```
310 Инициализирует — : Description(Description.Description)
311 Пустое тело функции.
```

<a id="sym-1581016"></a>

## UE::Editor::DataStorage::FKeyIssueView::operator ==

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 314 · function

```
bool UE::Editor::DataStorage::FKeyIssueView::operator ==(const FKeyIssue & Rhs) const
```

Результат определяет оператор == для левого операнда Description и правого операнда Rhs.Description.

AST · строки 314–317

```
316 Возвращает Description == Rhs.Description
```

<a id="sym-1581017"></a>

## UE::Editor::DataStorage::FKeyIssueView::operator !=

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 319 · function

```
bool UE::Editor::DataStorage::FKeyIssueView::operator !=(const FKeyIssue & Rhs) const
```

Результат определяет оператор != для левого операнда Description и правого операнда Rhs.Description.

AST · строки 319–322

```
321 Возвращает Description != Rhs.Description
```

<a id="sym-1581018"></a>

## UE::Editor::DataStorage::FMapKey::FMapKey

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 330 · function

```
UE::Editor::DataStorage::FMapKey::FMapKey(FMapKey && Rhs)
```

AST · строки 330–334

```
331 Инициализирует — : Key(Visit(FKeyMove(), MoveTemp(Rhs.Key)))
333 Вызывает Rhs.Clear()
```

<a id="sym-1581019"></a>

## UE::Editor::DataStorage::FMapKey::operator =

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 336 · function

```
FMapKey & UE::Editor::DataStorage::FMapKey::operator =(FMapKey && Rhs)
```

Границы Ctags · строки 336–341

```
338 Записывает в Key значение Visit(FKeyMove(), MoveTemp(Rhs.Key))
339 Вызывает Rhs.Clear()
340 Возвращает *this
```

<a id="sym-1581020"></a>

## UE::Editor::DataStorage::FMapKey::FMapKey

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 343 · function

```
UE::Editor::DataStorage::FMapKey::FMapKey(const FMapKey & Key)
```

AST · строки 343–346

```
344 Инициализирует — : Key(Visit(FKeyCopy(), Key.Key))
345 Пустое тело функции.
```

<a id="sym-1581021"></a>

## UE::Editor::DataStorage::FMapKey::FMapKey

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 348 · function

```
UE::Editor::DataStorage::FMapKey::FMapKey(FKeyIssue Key)
```

AST · строки 348–351

```
349 Инициализирует — : Key(TInPlaceType<FKeyIssue>(), MoveTemp(Key))
350 Пустое тело функции.
```

<a id="sym-1581022"></a>

## UE::Editor::DataStorage::FMapKey::FMapKey

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 353 · function

```
UE::Editor::DataStorage::FMapKey::FMapKey(const void * Key)
```

AST · строки 353–356

```
354 Инициализирует — : Key(TInPlaceType<const void*>(), Key)
355 Пустое тело функции.
```

<a id="sym-1581023"></a>

## UE::Editor::DataStorage::FMapKey::FMapKey

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 358 · function

```
UE::Editor::DataStorage::FMapKey::FMapKey(const UObject * Key)
```

AST · строки 358–361

```
359 Инициализирует — : Key(TInPlaceType<const UObject*>(), Key)
360 Пустое тело функции.
```

<a id="sym-1581024"></a>

## UE::Editor::DataStorage::FMapKey::FMapKey

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 363 · function

```
UE::Editor::DataStorage::FMapKey::FMapKey(int64 Key)
```

AST · строки 363–366

```
364 Инициализирует — : Key(TInPlaceType<int64>(), Key)
365 Пустое тело функции.
```

<a id="sym-1581025"></a>

## UE::Editor::DataStorage::FMapKey::FMapKey

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 368 · function

```
UE::Editor::DataStorage::FMapKey::FMapKey(uint64 Key)
```

AST · строки 368–371

```
369 Инициализирует — : Key(TInPlaceType<uint64>(), Key)
370 Пустое тело функции.
```

<a id="sym-1581026"></a>

## UE::Editor::DataStorage::FMapKey::FMapKey

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 373 · function

```
UE::Editor::DataStorage::FMapKey::FMapKey(float Key)
```

AST · строки 373–376

```
374 Инициализирует — : Key(TInPlaceType<float>(), Key)
375 Пустое тело функции.
```

<a id="sym-1581027"></a>

## UE::Editor::DataStorage::FMapKey::FMapKey

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 378 · function

```
UE::Editor::DataStorage::FMapKey::FMapKey(double Key)
```

AST · строки 378–381

```
379 Инициализирует — : Key(TInPlaceType<double>(), Key)
380 Пустое тело функции.
```

<a id="sym-1581028"></a>

## UE::Editor::DataStorage::FMapKey::FMapKey

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 383 · function

```
UE::Editor::DataStorage::FMapKey::FMapKey(FString Key)
```

AST · строки 383–386

```
384 Инициализирует — : Key(TInPlaceType<FString>(), MoveTemp(Key))
385 Пустое тело функции.
```

<a id="sym-1581029"></a>

## UE::Editor::DataStorage::FMapKey::FMapKey

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 388 · function

```
UE::Editor::DataStorage::FMapKey::FMapKey(FName Key)
```

AST · строки 388–391

```
389 Инициализирует — : Key(TInPlaceType<FName>(), MoveTemp(Key))
390 Пустое тело функции.
```

<a id="sym-1581030"></a>

## UE::Editor::DataStorage::FMapKey::FMapKey

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 393 · function

```
UE::Editor::DataStorage::FMapKey::FMapKey(FSoftObjectPath Key)
```

AST · строки 393–396

```
394 Инициализирует — : Key(TInPlaceType<TUniquePtr<FSoftObjectPath>>(), MakeUnique<FSoftObjectPath>(MoveTemp(Key)))
395 Пустое тело функции.
```

<a id="sym-1581031"></a>

## UE::Editor::DataStorage::FMapKey::CalculateHash

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 398 · function

```
uint64 UE::Editor::DataStorage::FMapKey::CalculateHash() const
```

AST · строки 398–401

```
400 Возвращает Visit(FHasher(), Key)
```

<a id="sym-1581032"></a>

## UE::Editor::DataStorage::FMapKey::IsSet

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 403 · function

```
bool UE::Editor::DataStorage::FMapKey::IsSet() const
```

AST · строки 403–406

```
405 Возвращает !Key.IsType<FEmptyVariantState>()
```

<a id="sym-1581033"></a>

## UE::Editor::DataStorage::FMapKey::Clear

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 408 · function

```
void UE::Editor::DataStorage::FMapKey::Clear()
```

AST · строки 408–411

```
410 Вызывает Key.Emplace<FEmptyVariantState>()
```

<a id="sym-1581034"></a>

## UE::Editor::DataStorage::FMapKey::ToString

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 413 · function

```
FString UE::Editor::DataStorage::FMapKey::ToString() const
```

AST · строки 413–416

```
415 Возвращает Visit(FToString(), Key)
```

<a id="sym-1581035"></a>

## UE::Editor::DataStorage::FMapKey::operator =

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 418 · function

```
FMapKey & UE::Editor::DataStorage::FMapKey::operator =(const FMapKey & Rhs)
```

Границы Ctags · строки 418–422

```
420 Записывает в Key значение Visit(FKeyCopy(), Rhs.Key)
421 Возвращает *this
```

<a id="sym-1581036"></a>

## UE::Editor::DataStorage::FMapKey::operator ==

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 424 · function

```
bool UE::Editor::DataStorage::FMapKey::operator ==(const FMapKey & Rhs) const
```

AST · строки 424–427

```
426 Возвращает Visit(FKeyComparer(Key), Rhs.Key)
```

<a id="sym-1581037"></a>

## UE::Editor::DataStorage::FMapKey::operator ==

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 429 · function

```
bool UE::Editor::DataStorage::FMapKey::operator ==(const FMapKeyView & Rhs) const
```

AST · строки 429–432

```
431 Возвращает Rhs == *this
```

<a id="sym-1581038"></a>

## UE::Editor::DataStorage::FMapKey::operator !=

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 434 · function

```
bool UE::Editor::DataStorage::FMapKey::operator !=(const FMapKey & Rhs) const
```

AST · строки 434–437

```
436 Возвращает !(*this == Rhs)
```

<a id="sym-1581039"></a>

## UE::Editor::DataStorage::FMapKey::operator !=

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 439 · function

```
bool UE::Editor::DataStorage::FMapKey::operator !=(const FMapKeyView & Rhs) const
```

AST · строки 439–442

```
441 Возвращает !(*this == Rhs)
```

<a id="sym-1581040"></a>

## UE::Editor::DataStorage::FMapKeyView::FMapKeyView

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 450 · function

```
UE::Editor::DataStorage::FMapKeyView::FMapKeyView(const FMapKey & InKey)
```

AST · строки 450–453

```
451 Инициализирует — : Key(Visit(FKeyToKeyViewConverter(), InKey.Key))
452 Пустое тело функции.
```

<a id="sym-1581041"></a>

## UE::Editor::DataStorage::FMapKeyView::FMapKeyView

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 455 · function

```
UE::Editor::DataStorage::FMapKeyView::FMapKeyView(const FKeyIssue & Key)
```

AST · строки 455–458

```
456 Инициализирует — : Key(TInPlaceType<FKeyIssueView>(), Key)
457 Пустое тело функции.
```

<a id="sym-1581042"></a>

## UE::Editor::DataStorage::FMapKeyView::FMapKeyView

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 460 · function

```
UE::Editor::DataStorage::FMapKeyView::FMapKeyView(FKeyIssueView Key)
```

AST · строки 460–463

```
461 Инициализирует — : Key(TInPlaceType<FKeyIssueView>(), Key)
462 Пустое тело функции.
```

<a id="sym-1581043"></a>

## UE::Editor::DataStorage::FMapKeyView::FMapKeyView

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 465 · function

```
UE::Editor::DataStorage::FMapKeyView::FMapKeyView(const void * Key)
```

AST · строки 465–468

```
466 Инициализирует — : Key(TInPlaceType<const void*>(), Key)
467 Пустое тело функции.
```

<a id="sym-1581044"></a>

## UE::Editor::DataStorage::FMapKeyView::FMapKeyView

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 470 · function

```
UE::Editor::DataStorage::FMapKeyView::FMapKeyView(const UObject * Key)
```

AST · строки 470–473

```
471 Инициализирует — : Key(TInPlaceType<const UObject*>(), Key)
472 Пустое тело функции.
```

<a id="sym-1581045"></a>

## UE::Editor::DataStorage::FMapKeyView::FMapKeyView

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 475 · function

```
UE::Editor::DataStorage::FMapKeyView::FMapKeyView(int64 Key)
```

AST · строки 475–478

```
476 Инициализирует — : Key(TInPlaceType<int64>(), Key)
477 Пустое тело функции.
```

<a id="sym-1581046"></a>

## UE::Editor::DataStorage::FMapKeyView::FMapKeyView

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 480 · function

```
UE::Editor::DataStorage::FMapKeyView::FMapKeyView(uint64 Key)
```

AST · строки 480–483

```
481 Инициализирует — : Key(TInPlaceType<uint64>(), Key)
482 Пустое тело функции.
```

<a id="sym-1581047"></a>

## UE::Editor::DataStorage::FMapKeyView::FMapKeyView

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 485 · function

```
UE::Editor::DataStorage::FMapKeyView::FMapKeyView(float Key)
```

AST · строки 485–488

```
486 Инициализирует — : Key(TInPlaceType<float>(), Key)
487 Пустое тело функции.
```

<a id="sym-1581048"></a>

## UE::Editor::DataStorage::FMapKeyView::FMapKeyView

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 490 · function

```
UE::Editor::DataStorage::FMapKeyView::FMapKeyView(double Key)
```

AST · строки 490–493

```
491 Инициализирует — : Key(TInPlaceType<double>(), Key)
492 Пустое тело функции.
```

<a id="sym-1581049"></a>

## UE::Editor::DataStorage::FMapKeyView::FMapKeyView

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 495 · function

```
UE::Editor::DataStorage::FMapKeyView::FMapKeyView(const FString & Key)
```

AST · строки 495–498

```
496 Инициализирует — : Key(TInPlaceType<FStringView>(), Key)
497 Пустое тело функции.
```

<a id="sym-1581050"></a>

## UE::Editor::DataStorage::FMapKeyView::FMapKeyView

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 500 · function

```
UE::Editor::DataStorage::FMapKeyView::FMapKeyView(FStringView Key)
```

AST · строки 500–503

```
501 Инициализирует — : Key(TInPlaceType<FStringView>(), Key)
502 Пустое тело функции.
```

<a id="sym-1581051"></a>

## UE::Editor::DataStorage::FMapKeyView::FMapKeyView

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 505 · function

```
UE::Editor::DataStorage::FMapKeyView::FMapKeyView(const FName & Key)
```

AST · строки 505–508

```
506 Инициализирует — : Key(TInPlaceType<const FName*>(), &Key)
507 Пустое тело функции.
```

<a id="sym-1581052"></a>

## UE::Editor::DataStorage::FMapKeyView::FMapKeyView

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 510 · function

```
UE::Editor::DataStorage::FMapKeyView::FMapKeyView(const FSoftObjectPath & Key)
```

AST · строки 510–513

```
511 Инициализирует — : Key(TInPlaceType<const FSoftObjectPath*>(), &Key)
512 Пустое тело функции.
```

<a id="sym-1581053"></a>

## UE::Editor::DataStorage::FMapKeyView::CalculateHash

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 515 · function

```
uint64 UE::Editor::DataStorage::FMapKeyView::CalculateHash() const
```

AST · строки 515–518

```
517 Возвращает Visit(FHasher(), Key)
```

<a id="sym-1581054"></a>

## UE::Editor::DataStorage::FMapKeyView::ToString

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 520 · function

```
FString UE::Editor::DataStorage::FMapKeyView::ToString() const
```

AST · строки 520–523

```
522 Возвращает Visit(FToString(), Key)
```

<a id="sym-1581055"></a>

## UE::Editor::DataStorage::FMapKeyView::operator =

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 525 · function

```
FMapKeyView & UE::Editor::DataStorage::FMapKeyView::operator =(const FMapKey & InKey)
```

Границы Ctags · строки 525–529

```
527 Записывает в Key значение Visit(FKeyToKeyViewConverter(), InKey.Key)
528 Возвращает *this
```

<a id="sym-1581056"></a>

## UE::Editor::DataStorage::FMapKeyView::CreateKey

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 531 · function

```
FMapKey UE::Editor::DataStorage::FMapKeyView::CreateKey() const
```

AST · строки 531–534

```
533 Возвращает Visit(FKeyViewToKeyConverter(), Key)
```

<a id="sym-1581057"></a>

## UE::Editor::DataStorage::FMapKeyView::operator ==

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 536 · function

```
bool UE::Editor::DataStorage::FMapKeyView::operator ==(const FMapKey & Rhs) const
```

AST · строки 536–539

```
538 Возвращает Visit(FKeyViewComparer(Key), Rhs.Key)
```

<a id="sym-1581058"></a>

## UE::Editor::DataStorage::FMapKeyView::operator ==

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 541 · function

```
bool UE::Editor::DataStorage::FMapKeyView::operator ==(const FMapKeyView & Rhs) const
```

AST · строки 541–544

```
543 Возвращает Visit(FKeyViewComparer(Key), Rhs.Key)
```

<a id="sym-1581059"></a>

## UE::Editor::DataStorage::FMapKeyView::operator !=

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 546 · function

```
bool UE::Editor::DataStorage::FMapKeyView::operator !=(const FMapKey & Rhs) const
```

AST · строки 546–549

```
548 Возвращает !(*this == Rhs)
```

<a id="sym-1581060"></a>

## UE::Editor::DataStorage::FMapKeyView::operator !=

Source/Runtime/TypedElementFramework/Private/DataStorage/MapKey.cpp, строка 551 · function

```
bool UE::Editor::DataStorage::FMapKeyView::operator !=(const FMapKeyView & Rhs) const
```

AST · строки 551–554

```
553 Возвращает !(*this == Rhs)
```

<a id="sym-1581061"></a>

## UE::Editor::DataStorage::Queries::FEditorStorageQueryConditionCompileContext::FEditorStorageQueryConditionCompileContext

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 12 · function

```
UE::Editor::DataStorage::Queries::FEditorStorageQueryConditionCompileContext::FEditorStorageQueryConditionCompileContext(ICoreProvider * InDataStorage)
```

AST · строки 12–15

```
13 Инициализирует — : DataStorage(InDataStorage)
14 Пустое тело функции.
```

<a id="sym-1581062"></a>

## UE::Editor::DataStorage::Queries::FEditorStorageQueryConditionCompileContext::GenerateDynamicColumn

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 17 · function

```
const UScriptStruct * UE::Editor::DataStorage::Queries::FEditorStorageQueryConditionCompileContext::GenerateDynamicColumn(const FDynamicColumnDescription & Description) const
```

Возвращает результат DataStorage->GenerateDynamicColumn с аргументами Description. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–21

```
20 Возвращает DataStorage->GenerateDynamicColumn(Description)
```

<a id="sym-1581063"></a>

## UE::Editor::DataStorage::Queries::FConditions::FConditions

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 23 · function

```
UE::Editor::DataStorage::Queries::FConditions::FConditions()
```

AST · строки 23–28

```
25 Вызывает Identifiers.Init(NAME_None, MaxColumnCount)
26 Вызывает Columns.Init(nullptr, MaxColumnCount)
27 Вызывает Tokens.Init(Token::None, MaxTokenCount)
```

<a id="sym-1581064"></a>

## UE::Editor::DataStorage::Queries::FConditions::FConditions

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 30 · function

```
UE::Editor::DataStorage::Queries::FConditions::FConditions(FColumnBase Column)
```

AST · строки 30–39

```
31 Инициализирует — : ColumnCount(1)
33 Вызывает Identifiers.Init(NAME_None, MaxColumnCount)
34 Вызывает Columns.Init(nullptr, MaxColumnCount)
35 Вызывает Tokens.Init(Token::None, MaxTokenCount)
37 Записывает в Columns[0] значение Column.TypeInfo
38 Записывает в Identifiers[0] значение Column.Identifier
```

<a id="sym-1581065"></a>

## UE::Editor::DataStorage::Queries::FConditions::AppendToString

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 41 · function

```
void UE::Editor::DataStorage::Queries::FConditions::AppendToString(FString & Output) const
```

AST · строки 41–89

```
43 Вызывает checkf(bIsCompiled, TEXT("Query Conditions must call Compile() before you can use them"))
45 Если (TokenCount > 0)
47   Обновляет Output операцией += с "{ "
48   Объявляет — uint8_t ColumnIndex = 0;
49   Если (Tokens[0] != Token::ScopeOpen)
51     Записывает в ColumnIndex значение 1
52     Вызывает AppendName(Output, Columns[0])
54   Цикл — for (uint8_t TokenIndex = 0; TokenIndex < TokenCount; ++TokenIndex)
56     Выбор ветви — switch (Tokens[TokenIndex])
58       Ветка Token::And
59         Обновляет Output операцией += с " && "
60         Если (!EntersScopeNext(TokenIndex))
62           Вызывает AppendName(Output, Columns[ColumnIndex++])
64         Выходит из ближайшего цикла или switch — break;
65       Ветка Token::Or
66         Обновляет Output операцией += с " || "
67         Если (!EntersScopeNext(TokenIndex))
69           Вызывает AppendName(Output, Columns[ColumnIndex++])
71         Выходит из ближайшего цикла или switch — break;
72       Ветка Token::ScopeOpen
73         Обновляет Output операцией += с "( "
74         Если (!EntersScopeNext(TokenIndex))
76           Вызывает AppendName(Output, Columns[ColumnIndex++])
78         Выходит из ближайшего цикла или switch — break;
79       Ветка Token::ScopeClose
80         Обновляет Output операцией += с " )"
81         Выходит из ближайшего цикла или switch — break;
82       Ветка default
83         Вызывает checkf(false, TEXT("Invalid query token"))
84         Выходит из ближайшего цикла или switch — break;
87   Обновляет Output операцией += с " }"
```

<a id="sym-1581066"></a>

## UE::Editor::DataStorage::Queries::FConditions::VerifyWithDynamicColumn

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 92 · function

```
bool UE::Editor::DataStorage::Queries::FConditions::VerifyWithDynamicColumn(TConstArrayView<AvailableColumnType> AvailableColumns,uint64 & Matches,ProjectionFunctionType Projection) const
```

AST · строки 92–158

```
95 Объявляет — TBitArray<TInlineAllocator<512>> DerivedFromDynamicTemplate;
96 Ветка препроцессора — #if WITH_EDITORONLY_DATA
97   Вызывает DerivedFromDynamicTemplate.SetNum(AvailableColumns.Num(), false)
98   Цикл — for (int32 AvailableColumnIndex = 0; AvailableColumnIndex < AvailableColumns.Num(); ++AvailableColumnIndex)
100     Объявляет — const TWeakObjectPtr<const UScriptStruct>& AvailableColumn = Projection(AvailableColumns[AvailableColumnIndex]);
101     Если (const UScriptStruct* AvailableColumnStruct = AvailableColumn.Get())
103       Записывает в DerivedFromDynamicTemplate[AvailableColumnIndex] значение ColumnUtils::IsDerivedFromDynamicTemplate(AvailableColumnStruct)
108 Объявляет — bool Result = VerifyBootstrap( [this, &Matches, &AvailableColumns, &DerivedFromDynamicTemplate, &Projection](uint8_t ColumnIndex, TWeakObjectPtr<const UScriptStruct> Column) { bool bContains = false; // Looping through each column in the condition, if the column is a template then determine if any of the available // columns that are being matched against are derived from that template if ((ColumnFlags[ColumnIndex] & EColumnFlags::DynamicColumnTemplate) == EColumnFlags::DynamicColumnTemplate) { for (int32 AvailableColumnIndex = 0; AvailableColumnIndex < AvailableColumns.Num(); ++AvailableColumnIndex) { // Only check if this available column is derived from our dynamic template if we know it derives from any DynamicTemplate if (DerivedFromDynamicTemplate[AvailableColumnIndex]) { if (Projection(AvailableColumns[AvailableColumnIndex])->IsChildOf(Column.Get())) { Matches |= (uint64)1 << ColumnIndex; bContains = true; } } else { if (Projection(AvailableColumns[AvailableColumnIndex]) == Column.Get()) { Matches |= (uint64)1 << ColumnIndex; bContains = true; } } } } else { for (int32 AvailableColumnIndex = 0; AvailableColumnIndex < AvailableColumns.Num(); ++AvailableColumnIndex) { if (Projection(AvailableColumns[AvailableColumnIndex]) == Column.Get()) { Matches |= (uint64)1 << ColumnIndex; bContains = true; } } //auto FindPredicate = ; if ( AvailableColumns.FindByPredicate([&Column, &Projection](const AvailableColumnType& Entry) { return Projection(Entry) == Column.Get(); }) != nullptr) { Matches |= (uint64)1 << ColumnIndex; bContains = true; } } return bContains; });
157 Возвращает Result
```

<a id="sym-1581067"></a>

## UE::Editor::DataStorage::Queries::FConditions::VerifyWithDynamicColumn::__anonb8dcbb050102

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 110 · function

```
UE::Editor::DataStorage::Queries::FConditions::VerifyWithDynamicColumn::__anonb8dcbb050102(uint8_t ColumnIndex, TWeakObjectPtr<const UScriptStruct> Column)
```

Лямбда AST · строки 110–155

```
109 Захват лямбды — [this, &Matches, &AvailableColumns, &DerivedFromDynamicTemplate, &Projection]
111 Объявляет — bool bContains = false;
114 Если ((ColumnFlags[ColumnIndex] & EColumnFlags::DynamicColumnTemplate) == EColumnFlags::DynamicColumnTemplate)
116   Цикл — for (int32 AvailableColumnIndex = 0; AvailableColumnIndex < AvailableColumns.Num(); ++AvailableColumnIndex)
119     Если (DerivedFromDynamicTemplate[AvailableColumnIndex])
121       Если (Projection(AvailableColumns[AvailableColumnIndex])->IsChildOf(Column.Get()))
123         Обновляет Matches операцией |= с (uint64)1 << ColumnIndex
124         Записывает в bContains значение true
127     Иначе
129       Если (Projection(AvailableColumns[AvailableColumnIndex]) == Column.Get())
131         Обновляет Matches операцией |= с (uint64)1 << ColumnIndex
132         Записывает в bContains значение true
137 Иначе
139   Цикл — for (int32 AvailableColumnIndex = 0; AvailableColumnIndex < AvailableColumns.Num(); ++AvailableColumnIndex)
141     Если (Projection(AvailableColumns[AvailableColumnIndex]) == Column.Get())
143       Обновляет Matches операцией |= с (uint64)1 << ColumnIndex
144       Записывает в bContains значение true
148   Если ( AvailableColumns.FindByPredicate([&Column, &Projection](const AvailableColumnType& Entry) { return Projection(Entry) == Column.Get(); }) != nullptr)
150     Обновляет Matches операцией |= с (uint64)1 << ColumnIndex
151     Записывает в bContains значение true
154 Возвращает bContains
```

<a id="sym-1581068"></a>

## UE::Editor::DataStorage::Queries::FConditions::VerifyWithDynamicColumn::__anonb8dcbb050102::__anonb8dcbb050202

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 148 · function

```
UE::Editor::DataStorage::Queries::FConditions::VerifyWithDynamicColumn::__anonb8dcbb050102::__anonb8dcbb050202(const AvailableColumnType& Entry)
```

Лямбда AST · строки 148–148

```
148 Захват лямбды — [&Column, &Projection]
148 Возвращает Projection(Entry) == Column.Get()
```

<a id="sym-1581069"></a>

## UE::Editor::DataStorage::Queries::FConditions::Verify

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 160 · function

```
bool UE::Editor::DataStorage::Queries::FConditions::Verify(TConstArrayView<FColumnBase> AvailableColumns) const
```

AST · строки 160–187

```
162 Вызывает checkf(bIsCompiled, TEXT("Query Conditions must call Compile() before you can use them"))
164 Объявляет — bool Result;
165 Если (!UsesDynamicTemplates())
167   Записывает в Result значение VerifyBootstrap( [&AvailableColumns](uint8_t ColumnIndex, TWeakObjectPtr<const UScriptStruct> Column) { for (const FColumnBase& Target : AvailableColumns) { if (Target.TypeInfo == Column) { return true; } } return false; })
180 Иначе
182   Объявляет — uint64 Matches = 0;
183   Записывает в Result значение VerifyWithDynamicColumn(AvailableColumns, Matches, [](const FColumnBase& Column) { return Column.TypeInfo; })
186 Возвращает Result
```

<a id="sym-1581070"></a>

## UE::Editor::DataStorage::Queries::FConditions::Verify::__anonb8dcbb050302

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 169 · function

```
UE::Editor::DataStorage::Queries::FConditions::Verify::__anonb8dcbb050302(uint8_t ColumnIndex, TWeakObjectPtr<const UScriptStruct> Column)
```

Лямбда AST · строки 169–178

```
168 Захват лямбды — [&AvailableColumns]
170 Перебор — for (const FColumnBase& Target : AvailableColumns)
172   Если (Target.TypeInfo == Column)
174     Возвращает true
177 Возвращает false
```

<a id="sym-1581071"></a>

## UE::Editor::DataStorage::Queries::FConditions::Verify::__anonb8dcbb050402

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 183 · function

```
UE::Editor::DataStorage::Queries::FConditions::Verify::__anonb8dcbb050402(const FColumnBase& Column)
```

Лямбда AST · строки 183–183

```
183 Захват лямбды — []
183 Возвращает Column.TypeInfo
```

<a id="sym-1581072"></a>

## UE::Editor::DataStorage::Queries::FConditions::Verify

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 189 · function

```
bool UE::Editor::DataStorage::Queries::FConditions::Verify(TArray<TWeakObjectPtr<const UScriptStruct>> & MatchedColumns,TConstArrayView<FColumnBase> AvailableColumns,bool AvailableColumnsAreSorted) const
```

AST · строки 189–238

```
192 Операция — static_assert(MaxColumnCount < 64, "Query conditions use a bit mask to locate matches. As a result MaxColumnCount can be larger than 64.");
194 Вызывает checkf(bIsCompiled, TEXT("Query Conditions must call Compile() before you can use them"))
196 Объявляет — uint64 Matches = 0;
197 Объявляет — bool Result;
198 Если (!UsesDynamicTemplates())
200   Записывает в Result значение AvailableColumnsAreSorted ? VerifyBootstrap( [&Matches, &AvailableColumns](uint8_t ColumnIndex, TWeakObjectPtr<const UScriptStruct> Column) { auto Projection = [](const FColumnBase& ColumnBase) { return ColumnBase.TypeInfo.Get(); }; if (Algo::BinarySearchBy(AvailableColumns, Column.Get(), Projection) != INDEX_NONE) { Matches |= (uint64)1 << ColumnIndex; return true; } return false; }) : VerifyBootstrap( [&Matches, &AvailableColumns](uint8_t ColumnIndex, TWeakObjectPtr<const UScriptStruct> Column) { for (const FColumnBase& Target : AvailableColumns) { if (Target.TypeInfo == Column) { Matches |= (uint64)1 << ColumnIndex; return true; } } return false; })
229 Иначе
231   Записывает в Result значение VerifyWithDynamicColumn(AvailableColumns, Matches, [](const FColumnBase& ColumnBase) { return ColumnBase.TypeInfo; })
233 Если (Result)
235   Вызывает ConvertColumnBitToArray(MatchedColumns, Matches)
237 Возвращает Result
```

<a id="sym-1581073"></a>

## UE::Editor::DataStorage::Queries::FConditions::Verify::__anonb8dcbb050502

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 203 · function

```
UE::Editor::DataStorage::Queries::FConditions::Verify::__anonb8dcbb050502(uint8_t ColumnIndex, TWeakObjectPtr<const UScriptStruct> Column)
```

Лямбда AST · строки 203–214

```
202 Захват лямбды — [&Matches, &AvailableColumns]
204 Объявляет — auto Projection = [](const FColumnBase& ColumnBase) { return ColumnBase.TypeInfo.Get(); };
208 Если (Algo::BinarySearchBy(AvailableColumns, Column.Get(), Projection) != INDEX_NONE)
210   Обновляет Matches операцией |= с (uint64)1 << ColumnIndex
211   Возвращает true
213 Возвращает false
```

<a id="sym-1581074"></a>

## UE::Editor::DataStorage::Queries::FConditions::Verify::__anonb8dcbb050502::__anonb8dcbb050602

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 205 · function

```
UE::Editor::DataStorage::Queries::FConditions::Verify::__anonb8dcbb050502::__anonb8dcbb050602(const FColumnBase& ColumnBase)
```

Лямбда AST · строки 205–207

```
204 Захват лямбды — []
206 Возвращает ColumnBase.TypeInfo.Get()
```

<a id="sym-1581075"></a>

## UE::Editor::DataStorage::Queries::FConditions::Verify::__anonb8dcbb050702

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 217 · function

```
UE::Editor::DataStorage::Queries::FConditions::Verify::__anonb8dcbb050702(uint8_t ColumnIndex, TWeakObjectPtr<const UScriptStruct> Column)
```

Лямбда AST · строки 217–227

```
216 Захват лямбды — [&Matches, &AvailableColumns]
218 Перебор — for (const FColumnBase& Target : AvailableColumns)
220   Если (Target.TypeInfo == Column)
222     Обновляет Matches операцией |= с (uint64)1 << ColumnIndex
223     Возвращает true
226 Возвращает false
```

<a id="sym-1581076"></a>

## UE::Editor::DataStorage::Queries::FConditions::Verify::__anonb8dcbb050802

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 231 · function

```
UE::Editor::DataStorage::Queries::FConditions::Verify::__anonb8dcbb050802(const FColumnBase& ColumnBase)
```

Лямбда AST · строки 231–231

```
231 Захват лямбды — []
231 Возвращает ColumnBase.TypeInfo
```

<a id="sym-1581077"></a>

## UE::Editor::DataStorage::Queries::FConditions::Verify

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 240 · function

```
bool UE::Editor::DataStorage::Queries::FConditions::Verify(TConstArrayView<TWeakObjectPtr<const UScriptStruct>> AvailableColumns,bool AvailableColumnsAreSorted) const
```

AST · строки 240–270

```
243 Вызывает checkf(bIsCompiled, TEXT("Query Conditions must call Compile() before you can use them"))
245 Объявляет — bool Result;
246 Если (!UsesDynamicTemplates())
248   Записывает в Result значение AvailableColumnsAreSorted ? VerifyBootstrap( [&AvailableColumns](uint8_t ColumnIndex, TWeakObjectPtr<const UScriptStruct> Column) { auto Projection = [](TWeakObjectPtr<const UScriptStruct> ColumnBase) { return ColumnBase.Get(); }; return Algo::BinarySearchBy(AvailableColumns, Column.Get(), Projection) != INDEX_NONE; }) : VerifyBootstrap( [&AvailableColumns](uint8_t ColumnIndex, TWeakObjectPtr<const UScriptStruct> Column) { return AvailableColumns.Find(Column) != INDEX_NONE; })
264 Иначе
266   Объявляет — uint64 Matches = 0;
267   Записывает в Result значение VerifyWithDynamicColumn(AvailableColumns, Matches, [](TWeakObjectPtr<const UScriptStruct> ColumnType) { return ColumnType; })
269 Возвращает Result
```

<a id="sym-1581078"></a>

## UE::Editor::DataStorage::Queries::FConditions::Verify::__anonb8dcbb050902

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 251 · function

```
UE::Editor::DataStorage::Queries::FConditions::Verify::__anonb8dcbb050902(uint8_t ColumnIndex, TWeakObjectPtr<const UScriptStruct> Column)
```

Лямбда AST · строки 251–257

```
250 Захват лямбды — [&AvailableColumns]
252 Объявляет — auto Projection = [](TWeakObjectPtr<const UScriptStruct> ColumnBase) { return ColumnBase.Get(); };
256 Возвращает Algo::BinarySearchBy(AvailableColumns, Column.Get(), Projection) != INDEX_NONE
```

<a id="sym-1581079"></a>

## UE::Editor::DataStorage::Queries::FConditions::Verify::__anonb8dcbb050902::__anonb8dcbb050a02

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 253 · function

```
UE::Editor::DataStorage::Queries::FConditions::Verify::__anonb8dcbb050902::__anonb8dcbb050a02(TWeakObjectPtr<const UScriptStruct> ColumnBase)
```

Лямбда AST · строки 253–255

```
252 Захват лямбды — []
254 Возвращает ColumnBase.Get()
```

<a id="sym-1581080"></a>

## UE::Editor::DataStorage::Queries::FConditions::Verify::__anonb8dcbb050b02

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 260 · function

```
UE::Editor::DataStorage::Queries::FConditions::Verify::__anonb8dcbb050b02(uint8_t ColumnIndex, TWeakObjectPtr<const UScriptStruct> Column)
```

Лямбда AST · строки 260–262

```
259 Захват лямбды — [&AvailableColumns]
261 Возвращает AvailableColumns.Find(Column) != INDEX_NONE
```

<a id="sym-1581081"></a>

## UE::Editor::DataStorage::Queries::FConditions::Verify::__anonb8dcbb050c02

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 267 · function

```
UE::Editor::DataStorage::Queries::FConditions::Verify::__anonb8dcbb050c02(TWeakObjectPtr<const UScriptStruct> ColumnType)
```

Лямбда AST · строки 267–267

```
267 Захват лямбды — []
267 Возвращает ColumnType
```

<a id="sym-1581082"></a>

## UE::Editor::DataStorage::Queries::FConditions::Verify

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 272 · function

```
bool UE::Editor::DataStorage::Queries::FConditions::Verify(TArray<TWeakObjectPtr<const UScriptStruct>> & MatchedColumns,TConstArrayView<TWeakObjectPtr<const UScriptStruct>> AvailableColumns,bool AvailableColumnsAreSorted) const
```

AST · строки 272–319

```
276 Операция — static_assert(MaxColumnCount < 64, "Query conditions use a bit mask to locate matches. As a result MaxColumnCount cannot be larger than 64.");
278 Вызывает checkf(bIsCompiled, TEXT("Query Conditions must call Compile() before you can use them"))
280 Объявляет — uint64 Matches = 0;
281 Объявляет — bool Result;
282 Если (!UsesDynamicTemplates())
284   Записывает в Result значение AvailableColumnsAreSorted ? VerifyBootstrap( [&Matches, &AvailableColumns](uint8_t ColumnIndex, TWeakObjectPtr<const UScriptStruct> Column) { auto Projection = [](TWeakObjectPtr<const UScriptStruct> ColumnBase) { return ColumnBase.Get(); }; if (Algo::BinarySearchBy(AvailableColumns, Column.Get(), Projection) != INDEX_NONE) { Matches |= (uint64)1 << ColumnIndex; return true; } return false; }) : VerifyBootstrap( [&Matches, &AvailableColumns](uint8_t ColumnIndex, TWeakObjectPtr<const UScriptStruct> Column) { if ( AvailableColumns.Find(Column) != INDEX_NONE) { Matches |= (uint64)1 << ColumnIndex; return true; } return false; })
310 Иначе
312   Записывает в Result значение VerifyWithDynamicColumn(AvailableColumns, Matches, [](TWeakObjectPtr<const UScriptStruct> ColumnType) { return ColumnType; })
314 Если (Result)
316   Вызывает ConvertColumnBitToArray(MatchedColumns, Matches)
318 Возвращает Result
```

<a id="sym-1581083"></a>

## UE::Editor::DataStorage::Queries::FConditions::Verify::__anonb8dcbb050d02

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 287 · function

```
UE::Editor::DataStorage::Queries::FConditions::Verify::__anonb8dcbb050d02(uint8_t ColumnIndex, TWeakObjectPtr<const UScriptStruct> Column)
```

Лямбда AST · строки 287–298

```
286 Захват лямбды — [&Matches, &AvailableColumns]
288 Объявляет — auto Projection = [](TWeakObjectPtr<const UScriptStruct> ColumnBase) { return ColumnBase.Get(); };
292 Если (Algo::BinarySearchBy(AvailableColumns, Column.Get(), Projection) != INDEX_NONE)
294   Обновляет Matches операцией |= с (uint64)1 << ColumnIndex
295   Возвращает true
297 Возвращает false
```

<a id="sym-1581084"></a>

## UE::Editor::DataStorage::Queries::FConditions::Verify::__anonb8dcbb050d02::__anonb8dcbb050e02

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 289 · function

```
UE::Editor::DataStorage::Queries::FConditions::Verify::__anonb8dcbb050d02::__anonb8dcbb050e02(TWeakObjectPtr<const UScriptStruct> ColumnBase)
```

Лямбда AST · строки 289–291

```
288 Захват лямбды — []
290 Возвращает ColumnBase.Get()
```

<a id="sym-1581085"></a>

## UE::Editor::DataStorage::Queries::FConditions::Verify::__anonb8dcbb050f02

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 301 · function

```
UE::Editor::DataStorage::Queries::FConditions::Verify::__anonb8dcbb050f02(uint8_t ColumnIndex, TWeakObjectPtr<const UScriptStruct> Column)
```

Лямбда AST · строки 301–308

```
300 Захват лямбды — [&Matches, &AvailableColumns]
302 Если ( AvailableColumns.Find(Column) != INDEX_NONE)
304   Обновляет Matches операцией |= с (uint64)1 << ColumnIndex
305   Возвращает true
307 Возвращает false
```

<a id="sym-1581086"></a>

## UE::Editor::DataStorage::Queries::FConditions::Verify::__anonb8dcbb051002

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 312 · function

```
UE::Editor::DataStorage::Queries::FConditions::Verify::__anonb8dcbb051002(TWeakObjectPtr<const UScriptStruct> ColumnType)
```

Лямбда AST · строки 312–312

```
312 Захват лямбды — []
312 Возвращает ColumnType
```

<a id="sym-1581087"></a>

## UE::Editor::DataStorage::Queries::FConditions::Verify

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 321 · function

```
bool UE::Editor::DataStorage::Queries::FConditions::Verify(TSet<TWeakObjectPtr<const UScriptStruct>> AvailableColumns) const
```

AST · строки 321–330

```
323 Вызывает checkf(bIsCompiled, TEXT("Query Conditions must call Compile() before you can use them"))
325 Возвращает VerifyBootstrap( [&AvailableColumns](uint8_t ColumnIndex, TWeakObjectPtr<const UScriptStruct> Column) { return AvailableColumns.Find(Column) != nullptr; })
```

<a id="sym-1581088"></a>

## UE::Editor::DataStorage::Queries::FConditions::Verify::__anonb8dcbb051102

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 327 · function

```
UE::Editor::DataStorage::Queries::FConditions::Verify::__anonb8dcbb051102(uint8_t ColumnIndex, TWeakObjectPtr<const UScriptStruct> Column)
```

Лямбда AST · строки 327–329

```
326 Захват лямбды — [&AvailableColumns]
328 Возвращает AvailableColumns.Find(Column) != nullptr
```

<a id="sym-1581089"></a>

## UE::Editor::DataStorage::Queries::FConditions::Verify

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 332 · function

```
bool UE::Editor::DataStorage::Queries::FConditions::Verify(ContainsCallback Callback) const
```

AST · строки 332–337

```
334 Вызывает checkf(bIsCompiled, TEXT("Query Conditions must call Compile() before you can use them"))
336 Возвращает VerifyBootstrap(Callback)
```

<a id="sym-1581090"></a>

## UE::Editor::DataStorage::Queries::FConditions::MinimumColumnMatchRequired

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 339 · function

```
uint8_t UE::Editor::DataStorage::Queries::FConditions::MinimumColumnMatchRequired() const
```

AST · строки 339–354

```
341 Если (TokenCount > 0)
343   Объявляет — uint8_t Front = 0;
344   Возвращает MinimumColumnMatchRequiredRange(Front)
346 Иначе
346   Если (ColumnCount == 1)
348     Возвращает 1
350   Иначе
352     Возвращает 0
```

<a id="sym-1581091"></a>

## UE::Editor::DataStorage::Queries::FConditions::GetColumns

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 356 · function

```
TConstArrayView<TWeakObjectPtr<const UScriptStruct>> UE::Editor::DataStorage::Queries::FConditions::GetColumns() const
```

AST · строки 356–361

```
358 Вызывает checkf(bIsCompiled, TEXT("Query Conditions must call Compile() before you can use them"))
360 Возвращает TConstArrayView<TWeakObjectPtr<const UScriptStruct>>(Columns.GetData(), ColumnCount)
```

<a id="sym-1581092"></a>

## UE::Editor::DataStorage::Queries::FConditions::IsEmpty

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 363 · function

```
bool UE::Editor::DataStorage::Queries::FConditions::IsEmpty() const
```

Результат определяет оператор == для левого операнда ColumnCount и правого операнда 0.

AST · строки 363–366

```
365 Возвращает ColumnCount == 0
```

<a id="sym-1581093"></a>

## UE::Editor::DataStorage::Queries::FConditions::Compile

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 368 · function

```
FConditions & UE::Editor::DataStorage::Queries::FConditions::Compile(const IQueryConditionCompileContext & CompileContext)
```

Границы Ctags · строки 368–406

```
370 Если (bIsCompiled)
372   Возвращает *this
375 Вызывает ColumnFlags.SetNumZeroed(ColumnCount)
378 Цикл — for (uint8_t ColumnIndex = 0; ColumnIndex < ColumnCount; ++ColumnIndex)
380   Если (Identifiers[ColumnIndex] != NAME_None)
382     Объявляет — const UScriptStruct* ResolvedDynamicColumn = CompileContext.GenerateDynamicColumn( FDynamicColumnDescription { .TemplateType = Columns[ColumnIndex].Get(), .Identifier = Identifiers[ColumnIndex] });
389     Записывает в Columns[ColumnIndex] значение ResolvedDynamicColumn
391   Иначе
393     Ветка препроцессора — #if WITH_EDITORONLY_DATA
394       Объявляет — bool bIsDynamicTemplate = ColumnUtils::IsDynamicTemplate(Columns[ColumnIndex].Get());
395       Если (bIsDynamicTemplate)
397         Обновляет ColumnFlags[ColumnIndex] операцией |= с EColumnFlags::DynamicColumnTemplate
403 Записывает в bIsCompiled значение true
405 Возвращает *this
```

<a id="sym-1581094"></a>

## UE::Editor::DataStorage::Queries::FConditions::IsCompiled

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 408 · function

```
bool UE::Editor::DataStorage::Queries::FConditions::IsCompiled() const
```

AST · строки 408–411

```
410 Возвращает bIsCompiled
```

<a id="sym-1581095"></a>

## UE::Editor::DataStorage::Queries::FConditions::AppendName

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 413 · function

```
void UE::Editor::DataStorage::Queries::FConditions::AppendName(FString & Output,TWeakObjectPtr<const UScriptStruct> TypeInfo) const
```

AST · строки 413–424

```
415 Ветка препроцессора — #if WITH_EDITORONLY_DATA
416   Объявляет — static FName DisplayNameName("DisplayName");
417   Если (const FString* Name = TypeInfo->FindMetaData(DisplayNameName))
419     Обновляет Output операцией += с *Name
421   Ветка препроцессора — #else
422     Обновляет Output операцией += с TEXT("<Unavailable>")
```

<a id="sym-1581096"></a>

## UE::Editor::DataStorage::Queries::FConditions::EntersScopeNext

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 426 · function

```
bool UE::Editor::DataStorage::Queries::FConditions::EntersScopeNext(uint8_t Index) const
```

AST · строки 426–429

```
428 Возвращает Index < (TokenCount - 1) && Tokens[Index + 1] == Token::ScopeOpen
```

<a id="sym-1581097"></a>

## UE::Editor::DataStorage::Queries::FConditions::EntersScope

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 431 · function

```
bool UE::Editor::DataStorage::Queries::FConditions::EntersScope(uint8_t Index) const
```

AST · строки 431–434

```
433 Возвращает Tokens[Index] == Token::ScopeOpen
```

<a id="sym-1581098"></a>

## UE::Editor::DataStorage::Queries::FConditions::Contains

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 436 · function

```
bool UE::Editor::DataStorage::Queries::FConditions::Contains(TWeakObjectPtr<const UScriptStruct> ColumnType,const TArray<FColumnBase> & AvailableColumns) const
```

AST · строки 436–446

```
438 Перебор — for (const FColumnBase& Column : AvailableColumns)
440   Если (ColumnType == Column.TypeInfo)
442     Возвращает true
445 Возвращает false
```

<a id="sym-1581099"></a>

## UE::Editor::DataStorage::Queries::FConditions::VerifyBootstrap

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 448 · function

```
bool UE::Editor::DataStorage::Queries::FConditions::VerifyBootstrap(ContainsCallback Contains) const
```

AST · строки 448–465

```
450 Если (TokenCount > 0)
452   Объявляет — uint8_t TokenIndex = 0;
453   Объявляет — uint8_t ColumnIndex = 0;
454   Возвращает VerifyRange(TokenIndex, ColumnIndex, Forward<ContainsCallback>(Contains))
456 Иначе
456   Если (ColumnCount == 1)
458     Возвращает Contains(0, Columns[0])
461   Иначе
463     Возвращает true
```

<a id="sym-1581100"></a>

## UE::Editor::DataStorage::Queries::FConditions::VerifyRange

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 467 · function

```
bool UE::Editor::DataStorage::Queries::FConditions::VerifyRange(uint8_t & TokenIndex,uint8_t & ColumnIndex,ContainsCallback Contains) const
```

AST · строки 467–523

```
469 Объявляет — auto Init = [&]() { if (EntersScope(TokenIndex)) { return VerifyRange(++TokenIndex, ColumnIndex, Contains); } else { bool Result = Contains(ColumnIndex, Columns[ColumnIndex]); ColumnIndex++; return Result; } };
482 Объявляет — bool Result = Init();
484 Цикл с условием — while (TokenIndex < TokenCount)
486   Объявляет — Token T = Tokens[TokenIndex];
487   Операция — ++TokenIndex
488   Выбор ветви — switch (T)
490     Ветка Token::And
491       Если (EntersScope(TokenIndex))
493         Записывает в Result значение VerifyRange(++TokenIndex, ColumnIndex, Contains) && Result
495       Иначе
497         Записывает в Result значение Contains(ColumnIndex, Columns[ColumnIndex]) && Result
498         Операция — ColumnIndex++
500       Выходит из ближайшего цикла или switch — break;
501     Ветка Token::Or
502       Если (EntersScope(TokenIndex))
504         Записывает в Result значение VerifyRange(++TokenIndex, ColumnIndex, Contains) || Result
506       Иначе
508         Записывает в Result значение Contains(ColumnIndex, Columns[ColumnIndex]) || Result
509         Операция — ColumnIndex++
511       Выходит из ближайшего цикла или switch — break;
512     Ветка Token::ScopeOpen
513       Вызывает checkf(false, TEXT("The scope open in a query should be called during processing as it should be captured by an earlier statement."))
514       Выходит из ближайшего цикла или switch — break;
515     Ветка Token::ScopeClose
516       Возвращает Result
517     Ветка default
518       Вызывает checkf(false, TEXT("Encountered an unknown query token."))
519       Выходит из ближайшего цикла или switch — break;
522 Возвращает Result
```

<a id="sym-1581101"></a>

## UE::Editor::DataStorage::Queries::FConditions::VerifyRange::__anonb8dcbb051202

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 470 · function

```
UE::Editor::DataStorage::Queries::FConditions::VerifyRange::__anonb8dcbb051202()
```

Лямбда AST · строки 470–481

```
469 Захват лямбды — [&]
471 Если (EntersScope(TokenIndex))
473   Возвращает VerifyRange(++TokenIndex, ColumnIndex, Contains)
475 Иначе
477   Объявляет — bool Result = Contains(ColumnIndex, Columns[ColumnIndex]);
478   Операция — ColumnIndex++
479   Возвращает Result
```

<a id="sym-1581102"></a>

## UE::Editor::DataStorage::Queries::FConditions::ConvertColumnBitToArray

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 525 · function

```
void UE::Editor::DataStorage::Queries::FConditions::ConvertColumnBitToArray(TArray<TWeakObjectPtr<const UScriptStruct>> & MatchedColumns,uint64 ColumnBits) const
```

AST · строки 525–537

```
527 Объявляет — int Index = 0;
528 Цикл с условием — while (ColumnBits)
530   Если (ColumnBits & 1)
532     Вызывает MatchedColumns.Add(Columns[Index])
534   Операция — ++Index
535   Обновляет ColumnBits операцией >>= с 1
```

<a id="sym-1581103"></a>

## UE::Editor::DataStorage::Queries::FConditions::MinimumColumnMatchRequiredRange

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 539 · function

```
uint8_t UE::Editor::DataStorage::Queries::FConditions::MinimumColumnMatchRequiredRange(uint8_t & Front) const
```

AST · строки 539–578

```
541 Объявляет — uint8_t Result = EntersScope(Front) ? MinimumColumnMatchRequiredRange(++Front) : 1;
542 Цикл — for (; Front < TokenCount; ++Front)
544   Объявляет — Token T = Tokens[Front];
545   Выбор ветви — switch (T)
547     Ветка Token::And
548       Если (EntersScopeNext(Front))
550         Обновляет Front операцией += с 2
551         Обновляет Result операцией += с MinimumColumnMatchRequiredRange(Front)
553       Иначе
555         Операция — ++Result
557       Выходит из ближайшего цикла или switch — break;
558     Ветка Token::Or
559       Если (EntersScopeNext(Front))
561         Обновляет Front операцией += с 2
562         Объявляет — uint8_t Lhs = MinimumColumnMatchRequiredRange(Front);
563         Записывает в Result значение FMath::Min(Result, Lhs)
565       Выходит из ближайшего цикла или switch — break;
566     Ветка Token::ScopeOpen
567       Вызывает checkf(false, TEXT("The scope open in a query should be called during processing as it should be captured by an earlier statement."))
568       Выходит из ближайшего цикла или switch — break;
569     Ветка Token::ScopeClose
570       Операция — ++Front
571       Возвращает Result
572     Ветка default
573       Вызывает checkf(false, TEXT("Encountered an unknown query token."))
574       Выходит из ближайшего цикла или switch — break;
577 Возвращает Result
```

<a id="sym-1581104"></a>

## UE::Editor::DataStorage::Queries::FConditions::UsesDynamicTemplates

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 580 · function

```
bool UE::Editor::DataStorage::Queries::FConditions::UsesDynamicTemplates() const
```

AST · строки 580–590

```
582 Перебор — for (EColumnFlags Flags : ColumnFlags)
584   Если ((Flags & EColumnFlags::DynamicColumnTemplate) == EColumnFlags::DynamicColumnTemplate)
586     Возвращает true
589 Возвращает false
```

<a id="sym-1581105"></a>

## UE::Editor::DataStorage::Queries::FConditions::AppendQuery

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 592 · function

```
void UE::Editor::DataStorage::Queries::FConditions::AppendQuery(FConditions & Target,const FConditions & Source)
```

AST · строки 592–609

```
594 Вызывает checkf(Target.ColumnCount + Source.ColumnCount < MaxColumnCount, TEXT("Too many columns in the query."))
595 Цикл — for (uint8_t Index = 0; Index < Source.ColumnCount; ++Index)
597   Записывает в Target.Columns[Target.ColumnCount + Index] значение Source.Columns[Index]
598   Записывает в Target.Identifiers[Target.ColumnCount + Index] значение Source.Identifiers[Index]
601 Вызывает checkf(Target.TokenCount + Source.TokenCount < MaxTokenCount, TEXT("Too many operations in the query. Try simplifying your query."))
602 Цикл — for (uint8_t Index = 0; Index < Source.TokenCount; ++Index)
604   Записывает в Target.Tokens[Target.TokenCount + Index] значение Source.Tokens[Index]
607 Обновляет Target.ColumnCount операцией += с Source.ColumnCount
608 Обновляет Target.TokenCount операцией += с Source.TokenCount
```

<a id="sym-1581106"></a>

## UE::Editor::DataStorage::Queries::operator &&

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 611 · function

```
FConditions UE::Editor::DataStorage::Queries::operator &&(const FConditions & Lhs,FColumnBase Rhs)
```

AST · строки 611–618

```
613 Объявляет — FConditions Result = Lhs;
614 Записывает в Result.Columns[Result.ColumnCount] значение Rhs.TypeInfo
615 Записывает в Result.Identifiers[Result.ColumnCount++] значение Rhs.Identifier
616 Записывает в Result.Tokens[Result.TokenCount++] значение FConditions::Token::And
617 Возвращает Result
```

<a id="sym-1581107"></a>

## UE::Editor::DataStorage::Queries::operator &&

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 620 · function

```
FConditions UE::Editor::DataStorage::Queries::operator &&(const FConditions & Lhs,const FConditions & Rhs)
```

AST · строки 620–643

```
622 Если (Lhs.IsEmpty())
624   Возвращает Rhs
626 Иначе
626   Если (Rhs.IsEmpty())
628     Возвращает Lhs
631 Объявляет — FConditions Result;
632 Записывает в Result.Tokens[Result.TokenCount++] значение FConditions::Token::ScopeOpen
633 Вызывает FConditions::AppendQuery(Result, Lhs)
634 Записывает в Result.Tokens[Result.TokenCount++] значение FConditions::Token::ScopeClose
636 Записывает в Result.Tokens[Result.TokenCount++] значение FConditions::Token::And
638 Записывает в Result.Tokens[Result.TokenCount++] значение FConditions::Token::ScopeOpen
639 Вызывает FConditions::AppendQuery(Result, Rhs)
640 Записывает в Result.Tokens[Result.TokenCount++] значение FConditions::Token::ScopeClose
642 Возвращает Result
```

<a id="sym-1581108"></a>

## UE::Editor::DataStorage::Queries::operator &&

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 645 · function

```
FConditions UE::Editor::DataStorage::Queries::operator &&(FColumnBase Lhs,FColumnBase Rhs)
```

AST · строки 645–652

```
647 Объявляет — FConditions Result(Lhs);
648 Записывает в Result.Columns[Result.ColumnCount] значение Rhs.TypeInfo
649 Записывает в Result.Identifiers[Result.ColumnCount++] значение Rhs.Identifier
650 Записывает в Result.Tokens[Result.TokenCount++] значение FConditions::Token::And
651 Возвращает Result
```

<a id="sym-1581109"></a>

## UE::Editor::DataStorage::Queries::operator &&

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 654 · function

```
FConditions UE::Editor::DataStorage::Queries::operator &&(FColumnBase Lhs,const FConditions & Rhs)
```

AST · строки 654–667

```
656 Объявляет — FConditions Result(Lhs);
658 Если (!Rhs.IsEmpty())
660   Записывает в Result.Tokens[Result.TokenCount++] значение FConditions::Token::And
661   Записывает в Result.Tokens[Result.TokenCount++] значение FConditions::Token::ScopeOpen
662   Вызывает FConditions::AppendQuery(Result, Rhs)
663   Записывает в Result.Tokens[Result.TokenCount++] значение FConditions::Token::ScopeClose
666 Возвращает Result
```

<a id="sym-1581110"></a>

## UE::Editor::DataStorage::Queries::operator ||

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 669 · function

```
FConditions UE::Editor::DataStorage::Queries::operator ||(const FConditions & Lhs,FColumnBase Rhs)
```

AST · строки 669–676

```
671 Объявляет — FConditions Result = Lhs;
672 Записывает в Result.Columns[Result.ColumnCount] значение Rhs.TypeInfo
673 Записывает в Result.Identifiers[Result.ColumnCount++] значение Rhs.Identifier
674 Записывает в Result.Tokens[Result.TokenCount++] значение FConditions::Token::Or
675 Возвращает Result
```

<a id="sym-1581111"></a>

## UE::Editor::DataStorage::Queries::operator ||

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 678 · function

```
FConditions UE::Editor::DataStorage::Queries::operator ||(const FConditions & Lhs,const FConditions & Rhs)
```

AST · строки 678–701

```
680 Если (Lhs.IsEmpty())
682   Возвращает Rhs
684 Иначе
684   Если (Rhs.IsEmpty())
686     Возвращает Lhs
689 Объявляет — FConditions Result;
690 Записывает в Result.Tokens[Result.TokenCount++] значение FConditions::Token::ScopeOpen
691 Вызывает FConditions::AppendQuery(Result, Lhs)
692 Записывает в Result.Tokens[Result.TokenCount++] значение FConditions::Token::ScopeClose
694 Записывает в Result.Tokens[Result.TokenCount++] значение FConditions::Token::Or
696 Записывает в Result.Tokens[Result.TokenCount++] значение FConditions::Token::ScopeOpen
697 Вызывает FConditions::AppendQuery(Result, Rhs)
698 Записывает в Result.Tokens[Result.TokenCount++] значение FConditions::Token::ScopeClose
700 Возвращает Result
```

<a id="sym-1581112"></a>

## UE::Editor::DataStorage::Queries::operator ||

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 703 · function

```
FConditions UE::Editor::DataStorage::Queries::operator ||(FColumnBase Lhs,FColumnBase Rhs)
```

AST · строки 703–710

```
705 Объявляет — FConditions Result(Lhs);
706 Записывает в Result.Columns[Result.ColumnCount] значение Rhs.TypeInfo
707 Записывает в Result.Identifiers[Result.ColumnCount++] значение Rhs.Identifier
708 Записывает в Result.Tokens[Result.TokenCount++] значение FConditions::Token::Or
709 Возвращает Result
```

<a id="sym-1581113"></a>

## UE::Editor::DataStorage::Queries::operator ||

Source/Runtime/TypedElementFramework/Private/DataStorage/Queries/Conditions.cpp, строка 712 · function

```
FConditions UE::Editor::DataStorage::Queries::operator ||(FColumnBase Lhs,const FConditions & Rhs)
```

AST · строки 712–725

```
714 Объявляет — FConditions Result(Lhs);
716 Если (!Rhs.IsEmpty())
718   Записывает в Result.Tokens[Result.TokenCount++] значение FConditions::Token::Or
719   Записывает в Result.Tokens[Result.TokenCount++] значение FConditions::Token::ScopeOpen
720   Вызывает FConditions::AppendQuery(Result, Rhs)
721   Записывает в Result.Tokens[Result.TokenCount++] значение FConditions::Token::ScopeClose
724 Возвращает Result
```

<a id="sym-1581114"></a>

## UE::Editor::DataStorage::Scope::GetCurrentScope

Source/Runtime/TypedElementFramework/Private/DataStorage/Scope/EditorDataScope.cpp, строка 14 · function

```
RowHandle UE::Editor::DataStorage::Scope::GetCurrentScope()
```

AST · строки 14–17

```
16 Возвращает GCurrentScope
```

<a id="sym-1581115"></a>

## UE::Editor::DataStorage::Scope::SetCurrentScope

Source/Runtime/TypedElementFramework/Private/DataStorage/Scope/EditorDataScope.cpp, строка 19 · function

```
RowHandle UE::Editor::DataStorage::Scope::SetCurrentScope(RowHandle NewContext)
```

AST · строки 19–24

```
21 Объявляет — RowHandle Previous = GCurrentScope;
22 Записывает в GCurrentScope значение NewContext
23 Возвращает Previous
```

<a id="sym-1581116"></a>

## UE::Editor::DataStorage::Scope::FScopeDataVersion::FScopeDataVersion

Source/Runtime/TypedElementFramework/Private/DataStorage/Scope/EditorDataScopeTypes.cpp, строка 8 · prototype

```
UE::Editor::DataStorage::Scope::FScopeDataVersion::FScopeDataVersion()
```

Явное объявление · строки 8–8

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1581117"></a>

## UE::Editor::DataStorage::Scope::FScopeDataVersion::operator ==

Source/Runtime/TypedElementFramework/Private/DataStorage/Scope/EditorDataScopeTypes.cpp, строка 10 · function

```
bool UE::Editor::DataStorage::Scope::FScopeDataVersion::operator ==(const FScopeDataVersion & Other) const
```

AST · строки 10–13

```
12 Возвращает SourceRow == Other.SourceRow && Version == Other.Version
```

<a id="sym-1581118"></a>

## UE::Editor::DataStorage::Scope::FScopeDataVersion::operator !=

Source/Runtime/TypedElementFramework/Private/DataStorage/Scope/EditorDataScopeTypes.cpp, строка 15 · function

```
bool UE::Editor::DataStorage::Scope::FScopeDataVersion::operator !=(const FScopeDataVersion & Other) const
```

AST · строки 15–18

```
17 Возвращает !(*this == Other)
```

<a id="sym-1581119"></a>

## UE::Editor::DataStorage::Scope::FScopeDataVersion::IsValid

Source/Runtime/TypedElementFramework/Private/DataStorage/Scope/EditorDataScopeTypes.cpp, строка 20 · function

```
bool UE::Editor::DataStorage::Scope::FScopeDataVersion::IsValid() const
```

Результат определяет оператор != для левого операнда SourceRow и правого операнда InvalidRowHandle.

AST · строки 20–23

```
22 Возвращает SourceRow != InvalidRowHandle
```

<a id="sym-1581120"></a>

## UE::Editor::DataStorage::Scope::FScopeDataVersion::Make

Source/Runtime/TypedElementFramework/Private/DataStorage/Scope/EditorDataScopeTypes.cpp, строка 25 · function

```
FScopeDataVersion UE::Editor::DataStorage::Scope::FScopeDataVersion::Make(RowHandle InSourceRow,uint64 InVersion)
```

AST · строки 25–31

```
27 Объявляет — FScopeDataVersion Result;
28 Записывает в Result.SourceRow значение InSourceRow
29 Записывает в Result.Version значение InVersion
30 Возвращает Result
```

<a id="sym-1581121"></a>

## UE::Editor::DataStorage::FVisibilityColumnChange::Apply

Source/Runtime/TypedElementFramework/Private/Elements/Columns/TypedElementVisibilityColumns.cpp, строка 13 · function

```
void UE::Editor::DataStorage::FVisibilityColumnChange::Apply(UObject * Object)
```

AST · строки 13–32

```
15 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
16 Если (!ensure(DataStorage))
18   Завершает вызов без значения
21 Перебор — for (RowHandle Row : Rows.GetRows())
23   Если (FVisibleInEditorColumn* VisibilityColumn = DataStorage->GetColumn<FVisibleInEditorColumn>(Row))
25     Если (VisibilityColumn->bIsVisibleInEditor != bVisibleOnApply)
27       Записывает в VisibilityColumn->bIsVisibleInEditor значение bVisibleOnApply
28       Вызывает DataStorage->AddColumn<FVisibilityChangedTag>(Row)
```

<a id="sym-1581122"></a>

## UE::Editor::DataStorage::FVisibilityColumnChange::Revert

Source/Runtime/TypedElementFramework/Private/Elements/Columns/TypedElementVisibilityColumns.cpp, строка 34 · function

```
void UE::Editor::DataStorage::FVisibilityColumnChange::Revert(UObject * Object)
```

AST · строки 34–54

```
36 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
37 Если (!ensure(DataStorage))
39   Завершает вызов без значения
42 Объявляет — const bool bVisibleOnRevert = !bVisibleOnApply;
43 Перебор — for (RowHandle Row : Rows.GetRows())
45   Если (FVisibleInEditorColumn* VisibilityColumn = DataStorage->GetColumn<FVisibleInEditorColumn>(Row))
47     Если (VisibilityColumn->bIsVisibleInEditor != bVisibleOnRevert)
49       Записывает в VisibilityColumn->bIsVisibleInEditor значение bVisibleOnRevert
50       Вызывает DataStorage->AddColumn<FVisibilityChangedTag>(Row)
```

<a id="sym-1581123"></a>

## UE::Editor::DataStorage::FAttributeBinder::FAttributeBinder

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementAttributeBinding.cpp, строка 9 · function

```
UE::Editor::DataStorage::FAttributeBinder::FAttributeBinder(RowHandle InTargetRow)
```

AST · строки 9–12

```
10 Инициализирует — : FAttributeBinder(InTargetRow, GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
11 Пустое тело функции.
```

<a id="sym-1581124"></a>

## UE::Editor::DataStorage::FAttributeBinder::FAttributeBinder

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementAttributeBinding.cpp, строка 14 · function

```
UE::Editor::DataStorage::FAttributeBinder::FAttributeBinder(RowHandle InTargetRow,ICoreProvider * InDataStorage)
```

AST · строки 14–20

```
16 Инициализирует — : TargetRow(InTargetRow) , DataStorage(InDataStorage)
19 Вызывает ensureMsgf(DataStorage, TEXT("The Editor Data Storage plugin needs to be enabled to use attribute bindings."))
```

<a id="sym-1581125"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindTextFormat

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementAttributeBinding.cpp, строка 22 · function

```
FTextAttributeFormatted UE::Editor::DataStorage::FAttributeBinder::BindTextFormat(FTextFormat Format) const
```

AST · строки 22–25

```
24 Возвращает FTextAttributeFormatted(MoveTemp(Format), TargetRow, DataStorage)
```

<a id="sym-1581126"></a>

## UE::Editor::DataStorage::ColumnUtils::SetColumnValue

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementColumnUtils.cpp, строка 16 · function

```
void UE::Editor::DataStorage::ColumnUtils::SetColumnValue(void * ColumnData,const UScriptStruct * ColumnType,FName ArgumentName,const FString & ArgumentValue)
```

AST · строки 16–27

```
18 Объявляет — FProperty* Property = ColumnType->FindPropertyByName(ArgumentName);
19 Если (!Property)
21   Записывает в Property значение ColumnType->CustomFindProperty(ArgumentName)
23 Если (Property)
25   Вызывает Property->ImportText_Direct(*ArgumentValue, Property->ContainerPtrToValuePtr<uint8>(ColumnData, 0), nullptr, 0)
```

<a id="sym-1581127"></a>

## UE::Editor::DataStorage::ColumnUtils::SetColumnValues

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementColumnUtils.cpp, строка 29 · function

```
void UE::Editor::DataStorage::ColumnUtils::SetColumnValues(void * ColumnData,const UScriptStruct * ColumnType,TConstArrayView<Argument> Arguments)
```

AST · строки 29–35

```
31 Перебор — for (const Argument& Arg : Arguments)
33   Вызывает SetColumnValue(ColumnData, ColumnType, Arg.Name, Arg.Value)
```

<a id="sym-1581128"></a>

## UE::Editor::DataStorage::ColumnUtils::IsDynamicTemplate

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementColumnUtils.cpp, строка 37 · function

```
bool UE::Editor::DataStorage::ColumnUtils::IsDynamicTemplate(const UScriptStruct * InColumn)
```

AST · строки 37–44

```
39 Ветка препроцессора — #if WITH_EDITORONLY_DATA
40   Возвращает InColumn->HasMetaData(Private::NAME_DynamicTemplateMetadata)
41   Ветка препроцессора — #else
42     Возвращает false
```

<a id="sym-1581129"></a>

## UE::Editor::DataStorage::ColumnUtils::IsDerivedFromDynamicTemplate

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementColumnUtils.cpp, строка 46 · function

```
bool UE::Editor::DataStorage::ColumnUtils::IsDerivedFromDynamicTemplate(const UScriptStruct * InColumn)
```

AST · строки 46–53

```
48 Ветка препроцессора — #if WITH_EDITORONLY_DATA
49   Возвращает InColumn->HasMetaData(Private::NAME_DerivedFromDynamicTemplateMetadata)
50   Ветка препроцессора — #else
51     Возвращает false
```

<a id="sym-1581130"></a>

## UE::Editor::DataStorage::ColumnUtils::GetDynamicColumnIdentifier

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementColumnUtils.cpp, строка 55 · function

```
FName UE::Editor::DataStorage::ColumnUtils::GetDynamicColumnIdentifier(const UScriptStruct * InColumn)
```

AST · строки 55–64

```
57 Ветка препроцессора — #if WITH_EDITORONLY_DATA
58   Если (const FString* FoundMetaData = InColumn->FindMetaData(Private::NAME_DerivedFromDynamicTemplateMetadata))
60     Возвращает FName(*FoundMetaData)
63 Возвращает NAME_None
```

<a id="sym-1581131"></a>

## UE::Editor::DataStorage::FConcurrentRowHandleCollector::~FConcurrentRowHandleCollector

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementConcurrentRowHandleCollector.cpp, строка 8 · function

```
UE::Editor::DataStorage::FConcurrentRowHandleCollector::~FConcurrentRowHandleCollector()
```

AST · строки 8–12

```
10 Вызывает checkf(WorkingSet.load() == nullptr, TEXT("Attempting to destroy a FConcurrentRowHandleCollector while there are still values. " "This can indicate that there are still threads actively collecting results."))
```

<a id="sym-1581132"></a>

## UE::Editor::DataStorage::FConcurrentRowHandleCollector::Append

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementConcurrentRowHandleCollector.cpp, строка 15 · function

```
void UE::Editor::DataStorage::FConcurrentRowHandleCollector::Append(FRowHandleArray && LocalArray)
```

AST · строки 15–72

```
17 Если (!LocalArray.IsEmpty())
19   Если (Type == EConcurrentRowHandleCollectorType::Set)
21     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR(TEXT("[TEDS] FConcurrentRowHandleCollector - Sort"))
22     Вызывает LocalArray.Sort()
26   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR(TEXT("[TEDS] FConcurrentRowHandleCollector - Merge"))
29   Объявляет — FRowHandleArray* WorkingSetPtr = WorkingSet.load();
30   Цикл с условием — while (!WorkingSet.compare_exchange_strong(WorkingSetPtr, nullptr))
30     Операция — ;
31   Если (WorkingSetPtr == nullptr)
33     Записывает в WorkingSetPtr значение new FRowHandleArray(MoveTemp(LocalArray))
35   Иначе
37     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR(TEXT("[TEDS] FConcurrentRowHandleCollector - Union"))
38     Если (Type == EConcurrentRowHandleCollectorType::Array)
40       Вызывает WorkingSetPtr->Append(LocalArray.GetRows())
42     Иначе
44       Вызывает WorkingSetPtr->SortedMerge(MoveTemp(LocalArray))
50   Объявляет — FRowHandleArray* NewSetPtr = nullptr;
51   Цикл с условием — while (!WorkingSet.compare_exchange_strong(NewSetPtr, WorkingSetPtr))
54     Если (WorkingSet.compare_exchange_strong(NewSetPtr, nullptr))
56       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR(TEXT("[TEDS] FConcurrentRowHandleCollector - Union (retry)"))
57       Если (Type == EConcurrentRowHandleCollectorType::Array)
59         Вызывает NewSetPtr->Append(WorkingSetPtr->GetRows())
61       Иначе
63         Вызывает NewSetPtr->SortedMerge(MoveTemp(*WorkingSetPtr))
65       Операция — delete WorkingSetPtr
66       Записывает в WorkingSetPtr значение NewSetPtr
68     Записывает в NewSetPtr значение nullptr
```

<a id="sym-1581133"></a>

## UE::Editor::DataStorage::FConcurrentRowHandleCollector::Collect

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementConcurrentRowHandleCollector.cpp, строка 75 · function

```
bool UE::Editor::DataStorage::FConcurrentRowHandleCollector::Collect(FRowHandleArray & AccumulatedCollection)
```

AST · строки 75–104

```
77 Объявляет — bool Result = false;
80 Объявляет — FRowHandleArray* FinalList = WorkingSet.load();
81 Цикл с условием — while (!WorkingSet.compare_exchange_strong(FinalList, nullptr))
81   Операция — ;
84 Если (FinalList)
86   Если (!FinalList->IsEmpty())
88     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR(TEXT("[TEDS] FConcurrentRowHandleCollector Collect"))
90     Если (Type == EConcurrentRowHandleCollectorType::Array)
92       Вызывает AccumulatedCollection.Append(FinalList->GetRows())
94     Иначе
96       Вызывает AccumulatedCollection.SortedMerge(MoveTemp(*FinalList))
97       Вызывает AccumulatedCollection.MakeUnique()
99     Записывает в Result значение true
101   Операция — delete FinalList
103 Возвращает Result
```

<a id="sym-1581134"></a>

## UE::Editor::DataStorage::FConcurrentRowHandleCollector::~FConcurrentRowHandleCollector

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementConcurrentRowHandleCollector.cpp, строка 106 · prototype

```
UE::Editor::DataStorage::FConcurrentRowHandleCollector::~FConcurrentRowHandleCollector()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581131)

<a id="sym-1581135"></a>

## UE::Editor::DataStorage::FConcurrentRowHandleCollector::Append

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementConcurrentRowHandleCollector.cpp, строка 107 · prototype

```
void UE::Editor::DataStorage::FConcurrentRowHandleCollector::Append(FRowHandleArray &&)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581132)

<a id="sym-1581136"></a>

## UE::Editor::DataStorage::FConcurrentRowHandleCollector::Collect

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementConcurrentRowHandleCollector.cpp, строка 108 · prototype

```
bool UE::Editor::DataStorage::FConcurrentRowHandleCollector::Collect(FRowHandleArray &)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581133)

<a id="sym-1581137"></a>

## UE::Editor::DataStorage::FConcurrentRowHandleCollector::~FConcurrentRowHandleCollector

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementConcurrentRowHandleCollector.cpp, строка 110 · prototype

```
UE::Editor::DataStorage::FConcurrentRowHandleCollector::~FConcurrentRowHandleCollector()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581131)

<a id="sym-1581138"></a>

## UE::Editor::DataStorage::FConcurrentRowHandleCollector::Append

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementConcurrentRowHandleCollector.cpp, строка 111 · prototype

```
void UE::Editor::DataStorage::FConcurrentRowHandleCollector::Append(FRowHandleArray &&)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581132)

<a id="sym-1581139"></a>

## UE::Editor::DataStorage::FConcurrentRowHandleCollector::Collect

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementConcurrentRowHandleCollector.cpp, строка 112 · prototype

```
bool UE::Editor::DataStorage::FConcurrentRowHandleCollector::Collect(FRowHandleArray &)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581133)

<a id="sym-1581140"></a>

## FTypedElementCounter::FTypedElementCounter

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementCounter.cpp, строка 8 · function

```
FTypedElementCounter::FTypedElementCounter(UTypedElementRegistry * InRegistry)
```

Передаёт управление Initialize с аргументами InRegistry. Сам вызов записан как отдельная инструкция.

AST · строки 8–11

```
10 Вызывает Initialize(InRegistry)
```

<a id="sym-1581141"></a>

## FTypedElementCounter::Initialize

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementCounter.cpp, строка 13 · function

```
void FTypedElementCounter::Initialize(UTypedElementRegistry * InRegistry)
```

AST · строки 13–18

```
15 Вызывает checkf(!Registry.Get(), TEXT("Initialize has already been called!"))
16 Записывает в Registry значение InRegistry
17 Вызывает checkf(InRegistry, TEXT("Registry is null!"))
```

<a id="sym-1581142"></a>

## FTypedElementCounter::AddElement

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementCounter.cpp, строка 20 · function

```
void FTypedElementCounter::AddElement(const FTypedElementHandle & InElementHandle)
```

AST · строки 20–34

```
22 Объявляет — UTypedElementRegistry* RegistryPtr = Registry.Get();
23 Если (!RegistryPtr || !InElementHandle)
25   Завершает вызов без значения
28 Вызывает IncrementCounter(GetElementTypeCategoryName(), InElementHandle.GetId().GetTypeId())
30 Если (const TTypedElement<ITypedElementCounterInterface> ElementCounterHandle = RegistryPtr->GetElement<ITypedElementCounterInterface>(InElementHandle))
32   Вызывает ElementCounterHandle.IncrementCountersForElement(*this)
```

<a id="sym-1581143"></a>

## FTypedElementCounter::RemoveElement

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementCounter.cpp, строка 36 · function

```
void FTypedElementCounter::RemoveElement(const FTypedElementHandle & InElementHandle)
```

AST · строки 36–50

```
38 Объявляет — UTypedElementRegistry* RegistryPtr = Registry.Get();
39 Если (!RegistryPtr || !InElementHandle)
41   Завершает вызов без значения
44 Вызывает DecrementCounter(GetElementTypeCategoryName(), InElementHandle.GetId().GetTypeId())
46 Если (const TTypedElement<ITypedElementCounterInterface> ElementCounterHandle = RegistryPtr->GetElement<ITypedElementCounterInterface>(InElementHandle))
48   Вызывает ElementCounterHandle.DecrementCountersForElement(*this)
```

<a id="sym-1581144"></a>

## FTypedElementCounter::ClearCounters

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementCounter.cpp, строка 52 · function

```
void FTypedElementCounter::ClearCounters(const FName InCategory)
```

Передаёт управление CounterCategories.Remove с аргументами InCategory. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает CounterCategories.Remove(InCategory)
```

<a id="sym-1581145"></a>

## FTypedElementCounter::ClearCounters

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementCounter.cpp, строка 57 · function

```
void FTypedElementCounter::ClearCounters()
```

Передаёт управление CounterCategories.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает CounterCategories.Reset()
```

<a id="sym-1581146"></a>

## FTypedElementCounter::GetElementTypeCategoryName

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementCounter.cpp, строка 62 · function

```
FName FTypedElementCounter::GetElementTypeCategoryName()
```

AST · строки 62–66

```
64 Объявляет — static const FName NAME_ElementType = "ElementType";
65 Возвращает NAME_ElementType
```

<a id="sym-1581147"></a>

## TypedElementList_Private::GetElementImpl

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 9 · function

```
void TypedElementList_Private::GetElementImpl(const UTypedElementRegistry * InRegistry,const FTypedElementHandle & InElementHandle,const TSubclassOf<UInterface> & InBaseInterfaceType,FTypedElement & OutElement)
```

AST · строки 9–19

```
11 Если (InRegistry)
13   Вызывает InRegistry->Private_GetElementImpl(InElementHandle, InBaseInterfaceType, OutElement)
15 Иначе
17   Вызывает OutElement.Release()
```

<a id="sym-1581148"></a>

## TypedElementList_Private::GetElementImpl

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 21 · function

```
void TypedElementList_Private::GetElementImpl(const UTypedElementRegistry * InRegistry,const FScriptTypedElementHandle & InElementHandle,const TSubclassOf<UInterface> & InBaseInterfaceType,FTypedElement & OutElement)
```

AST · строки 21–31

```
23 Если (InRegistry && InElementHandle)
25   Вызывает InRegistry->Private_GetElementImpl(InElementHandle.GetTypedElementHandle(), InBaseInterfaceType, OutElement)
27 Иначе
29   Вызывает OutElement.Release()
```

<a id="sym-1581149"></a>

## TTypedElementList::FLegacySync::FLegacySync

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 37 · function

```
TTypedElementList::FLegacySync::FLegacySync(const TTypedElementList & InElementList)
```

Границы Ctags · строки 37–40

```
39 Пустое тело функции.
```

<a id="sym-1581150"></a>

## TTypedElementList::FLegacySync::OnSyncEvent

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 43 · function

```
TTypedElementList<HandleType>::FLegacySync::FOnSyncEvent & TTypedElementList::FLegacySync::OnSyncEvent()
```

Границы Ctags · строки 43–46

```
45 Возвращает OnSyncEventDelegate
```

<a id="sym-1581151"></a>

## TTypedElementList::FLegacySync::Private_EmitSyncEvent

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 49 · function

```
void TTypedElementList::FLegacySync::Private_EmitSyncEvent(const ESyncType InSyncType,const HandleType & InElementHandle)
```

Границы Ctags · строки 49–54

```
51 Объявляет — const bool bIsWithinBatchOperation = IsRunningBatchOperation();
52 Обновляет bBatchOperationIsDirty операцией |= с bIsWithinBatchOperation
53 Вызывает OnSyncEventDelegate.Broadcast(ElementList, InSyncType, InElementHandle, bIsWithinBatchOperation)
```

<a id="sym-1581152"></a>

## TTypedElementList::FLegacySync::IsRunningBatchOperation

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 57 · function

```
bool TTypedElementList::FLegacySync::IsRunningBatchOperation() const
```

Результат определяет оператор > для левого операнда NumOpenBatchOperations и правого операнда 0.

Границы Ctags · строки 57–60

```
59 Возвращает NumOpenBatchOperations > 0
```

<a id="sym-1581153"></a>

## TTypedElementList::FLegacySync::BeginBatchOperation

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 63 · function

```
void TTypedElementList::FLegacySync::BeginBatchOperation()
```

Границы Ctags · строки 63–66

```
65 Операция — ++NumOpenBatchOperations
```

<a id="sym-1581154"></a>

## TTypedElementList::FLegacySync::EndBatchOperation

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 69 · function

```
void TTypedElementList::FLegacySync::EndBatchOperation(const bool InNotify)
```

Границы Ctags · строки 69–84

```
71 Вызывает checkf(NumOpenBatchOperations > 0, TEXT("Batch operation underflow!"))
73 Если (--NumOpenBatchOperations == 0)
75   Объявляет — const bool bNotifyChange = bBatchOperationIsDirty && InNotify;
76   Записывает в bBatchOperationIsDirty значение false
78   Если (bNotifyChange)
80     Вызывает Private_EmitSyncEvent(ESyncType::BatchComplete)
81     Вызывает check(!bBatchOperationIsDirty)
```

<a id="sym-1581155"></a>

## TTypedElementList::FLegacySync::IsBatchOperationDirty

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 87 · function

```
bool TTypedElementList::FLegacySync::IsBatchOperationDirty() const
```

Границы Ctags · строки 87–90

```
89 Возвращает bBatchOperationIsDirty
```

<a id="sym-1581156"></a>

## TTypedElementList::FLegacySync::ForceBatchOperationDirty

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 93 · function

```
void TTypedElementList::FLegacySync::ForceBatchOperationDirty()
```

Границы Ctags · строки 93–99

```
95 Если (NumOpenBatchOperations > 0)
97   Записывает в bBatchOperationIsDirty значение true
```

<a id="sym-1581157"></a>

## TTypedElementList::FLegacySyncScopedBatch::FLegacySyncScopedBatch

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 103 · function

```
TTypedElementList::FLegacySyncScopedBatch::FLegacySyncScopedBatch(const TTypedElementList & InElementList,const bool InNotify)
```

Границы Ctags · строки 103–111

```
107 Если (ElementListLegacySync)
109   Вызывает ElementListLegacySync->BeginBatchOperation()
```

<a id="sym-1581158"></a>

## TTypedElementList::FLegacySyncScopedBatch::~FLegacySyncScopedBatch

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 114 · function

```
TTypedElementList::FLegacySyncScopedBatch::~FLegacySyncScopedBatch()
```

Границы Ctags · строки 114–120

```
116 Если (ElementListLegacySync)
118   Вызывает ElementListLegacySync->EndBatchOperation(bNotify)
```

<a id="sym-1581159"></a>

## TTypedElementList::FLegacySyncScopedBatch::IsDirty

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 123 · function

```
bool TTypedElementList::FLegacySyncScopedBatch::IsDirty() const
```

Границы Ctags · строки 123–127

```
125 Возвращает ElementListLegacySync && ElementListLegacySync->IsBatchOperationDirty()
```

<a id="sym-1581160"></a>

## TTypedElementList::FLegacySyncScopedBatch::ForceDirty

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 130 · function

```
void TTypedElementList::FLegacySyncScopedBatch::ForceDirty()
```

Границы Ctags · строки 130–136

```
132 Если (ElementListLegacySync)
134   Вызывает ElementListLegacySync->ForceBatchOperationDirty()
```

<a id="sym-1581161"></a>

## TTypedElementList::Private_CreateElementList

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 139 · function

```
TTypedElementList<HandleType>::TTypedElementListRef TTypedElementList::Private_CreateElementList(UTypedElementRegistry * InRegistry)
```

AST · строки 139–142

```
141 Возвращает MakeShareable(new TTypedElementList(InRegistry))
```

<a id="sym-1581162"></a>

## TTypedElementList::TTypedElementList

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 145 · function

```
TTypedElementList::TTypedElementList(UTypedElementRegistry * InRegistry)
```

AST · строки 145–153

```
146 Инициализирует — : Registry(InRegistry)
148 Вызывает checkf(InRegistry, TEXT("Registry is null!"))
150 Вызывает ElementCounts.Initialize(InRegistry)
152 Вызывает InRegistry->Private_OnElementListCreated(this)
```

<a id="sym-1581163"></a>

## TTypedElementList::~TTypedElementList

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 156 · function

```
TTypedElementList::~TTypedElementList()
```

AST · строки 156–165

```
158 Вызывает Empty()
159 Вызывает LegacySync.Reset()
160 Если (UTypedElementRegistry* RegistryPtr = Registry.Get())
162   Вызывает RegistryPtr->Private_OnElementListDestroyed(this)
163   Записывает в Registry значение nullptr
```

<a id="sym-1581164"></a>

## TTypedElementList::Clone

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 168 · function

```
TTypedElementList<HandleType>::TTypedElementListRef TTypedElementList::Clone() const
```

AST · строки 168–176

```
170 Объявляет — TTypedElementListRef ClonedElementList = Private_CreateElementList(Registry.Get());
171 Перебор — for (const HandleType& ElementHandle : ElementHandles)
173   Вызывает ClonedElementList->Add(ElementHandle)
175 Возвращает ClonedElementList
```

<a id="sym-1581165"></a>

## TTypedElementList::GetElementInterface

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 179 · function

```
UObject * TTypedElementList::GetElementInterface(const HandleType & InElementHandle,const TSubclassOf<UInterface> & InBaseInterfaceType) const
```

AST · строки 179–185

```
181 Объявляет — UTypedElementRegistry* RegistryPtr = Registry.Get();
182 Возвращает RegistryPtr ? Registry->GetElementInterface(InElementHandle, InBaseInterfaceType) : nullptr
```

<a id="sym-1581166"></a>

## TTypedElementList::HasElements

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 188 · function

```
bool TTypedElementList::HasElements(const TSubclassOf<UInterface> & InBaseInterfaceType) const
```

AST · строки 188–206

```
190 Объявляет — bool bHasFilteredElements = false;
192 Если (InBaseInterfaceType)
194   Вызывает ForEachElementHandle([&bHasFilteredElements](const HandleType&) { bHasFilteredElements = true; return false; }, InBaseInterfaceType)
200 Иначе
202   Записывает в bHasFilteredElements значение Num() > 0
205 Возвращает bHasFilteredElements
```

<a id="sym-1581167"></a>

## TTypedElementList::HasElements::__anoneaf7ccd50102

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 195 · function

```
TTypedElementList::HasElements::__anoneaf7ccd50102(const HandleType&)
```

Лямбда AST · строки 195–198

```
194 Захват лямбды — [&bHasFilteredElements]
196 Записывает в bHasFilteredElements значение true
197 Возвращает false
```

<a id="sym-1581168"></a>

## TTypedElementList::CountElements

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 209 · function

```
int32 TTypedElementList::CountElements(const TSubclassOf<UInterface> & InBaseInterfaceType) const
```

AST · строки 209–227

```
211 Объявляет — int32 NumFilteredElements = 0;
213 Если (InBaseInterfaceType)
215   Вызывает ForEachElementHandle([&NumFilteredElements](const HandleType&) { ++NumFilteredElements; return true; }, InBaseInterfaceType)
221 Иначе
223   Записывает в NumFilteredElements значение Num()
226 Возвращает NumFilteredElements
```

<a id="sym-1581169"></a>

## TTypedElementList::CountElements::__anoneaf7ccd50202

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 216 · function

```
TTypedElementList::CountElements::__anoneaf7ccd50202(const HandleType&)
```

Лямбда AST · строки 216–219

```
215 Захват лямбды — [&NumFilteredElements]
217 Операция — ++NumFilteredElements
218 Возвращает true
```

<a id="sym-1581170"></a>

## TTypedElementList::HasElementsOfType

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 230 · function

```
bool TTypedElementList::HasElementsOfType(const FName InElementTypeName) const
```

AST · строки 230–233

```
232 Возвращает CountElementsOfType(InElementTypeName) > 0
```

<a id="sym-1581171"></a>

## TTypedElementList::HasElementsOfType

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 236 · function

```
bool TTypedElementList::HasElementsOfType(const FTypedHandleTypeId InElementTypeId) const
```

AST · строки 236–239

```
238 Возвращает CountElementsOfType(InElementTypeId) > 0
```

<a id="sym-1581172"></a>

## TTypedElementList::CountElementsOfType

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 242 · function

```
int32 TTypedElementList::CountElementsOfType(const FName InElementTypeName) const
```

AST · строки 242–253

```
244 Если (UTypedElementRegistry* RegistryPtr = Registry.Get())
246   Объявляет — const FTypedHandleTypeId ElementTypeId = RegistryPtr->GetRegisteredElementTypeId(InElementTypeName);
247   Если (ElementTypeId > 0)
249     Возвращает CountElementsOfType(ElementTypeId)
252 Возвращает 0
```

<a id="sym-1581173"></a>

## TTypedElementList::CountElementsOfType

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 256 · function

```
int32 TTypedElementList::CountElementsOfType(const FTypedHandleTypeId InElementTypeId) const
```

AST · строки 256–259

```
258 Возвращает ElementCounts.GetCounterValue(FTypedElementCounter::GetElementTypeCategoryName(), InElementTypeId)
```

<a id="sym-1581174"></a>

## TTypedElementList::GetElementHandles

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 262 · function

```
TArray<HandleType> TTypedElementList::GetElementHandles(const TSubclassOf<UInterface> & InBaseInterfaceType) const
```

AST · строки 262–274

```
264 Объявляет — TArray<HandleType> FilteredElementHandles;
265 Вызывает FilteredElementHandles.Reserve(ElementHandles.Num())
267 Вызывает ForEachElementHandle([&FilteredElementHandles](const HandleType& InElementHandle) { FilteredElementHandles.Add(InElementHandle); return true; }, InBaseInterfaceType)
273 Возвращает FilteredElementHandles
```

<a id="sym-1581175"></a>

## TTypedElementList::GetElementHandles::__anoneaf7ccd50302

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 268 · function

```
TTypedElementList::GetElementHandles::__anoneaf7ccd50302(const HandleType& InElementHandle)
```

Лямбда AST · строки 268–271

```
267 Захват лямбды — [&FilteredElementHandles]
269 Вызывает FilteredElementHandles.Add(InElementHandle)
270 Возвращает true
```

<a id="sym-1581176"></a>

## TTypedElementList::ForEachElementHandle

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 277 · function

```
void TTypedElementList::ForEachElementHandle(TFunctionRef<bool (const HandleType &)> InCallback,const TSubclassOf<UInterface> & InBaseInterfaceType) const
```

AST · строки 277–289

```
279 Перебор — for (const HandleType& ElementHandle : ElementHandles)
281   Если (ElementHandle && (!InBaseInterfaceType || GetElementInterface(ElementHandle, InBaseInterfaceType)))
283     Если (!InCallback(ElementHandle))
285       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1581177"></a>

## TTypedElementList::AddElementImpl

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 292 · function

```
bool TTypedElementList::AddElementImpl(HandleType && InElementHandle)
```

AST · строки 292–320

```
294 Если (!InElementHandle)
296   Возвращает false
299 Вызывает NoteListMayChange()
301 Объявляет — bool bAlreadyAdded = false;
302 Вызывает ElementCombinedIds.Add(InElementHandle.GetId().GetCombinedId(), &bAlreadyAdded)
304 Если (!bAlreadyAdded)
306   Объявляет — const HandleType& AddedElementHandle = ElementHandles.Add_GetRef(MoveTemp(InElementHandle));
308   Если (std::is_same<HandleType, FTypedElementHandle>::value)
310     Вызывает ElementCounts.AddElement(AddedElementHandle)
312   Иначе
314     Вызывает ElementCounts.AddElement(AddedElementHandle.GetTypedElementHandle())
316   Вызывает NoteListChanged(EChangeType::Added, AddedElementHandle)
319 Возвращает !bAlreadyAdded
```

<a id="sym-1581178"></a>

## TTypedElementList::RemoveElementImpl

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 323 · function

```
bool TTypedElementList::RemoveElementImpl(const FTypedElementId & InElementId)
```

AST · строки 323–358

```
325 Если (!InElementId)
327   Возвращает false
330 Вызывает NoteListMayChange()
332 Объявляет — const bool bRemoved = ElementCombinedIds.Remove(InElementId.GetCombinedId()) > 0;
334 Если (bRemoved)
336   Объявляет — const int32 ElementHandleIndexToRemove = ElementHandles.IndexOfByPredicate([&InElementId](const HandleType& InElementHandle) { return InElementHandle.GetId() == InElementId; });
340   Вызывает checkSlow(ElementHandleIndexToRemove != INDEX_NONE)
342   Объявляет — HandleType RemovedElementHandle = MoveTemp(ElementHandles[ElementHandleIndexToRemove]);
343   Вызывает ElementHandles.RemoveAt(ElementHandleIndexToRemove, EAllowShrinking::No)
345   Если (std::is_same<HandleType, FTypedElementHandle>::value)
347     Вызывает ElementCounts.RemoveElement(RemovedElementHandle)
349   Иначе
351     Вызывает ElementCounts.RemoveElement(RemovedElementHandle.GetTypedElementHandle())
354   Вызывает NoteListChanged(EChangeType::Removed, RemovedElementHandle)
357 Возвращает bRemoved
```

<a id="sym-1581179"></a>

## TTypedElementList::RemoveElementImpl::__anoneaf7ccd50402

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 337 · function

```
TTypedElementList::RemoveElementImpl::__anoneaf7ccd50402(const HandleType& InElementHandle)
```

Лямбда AST · строки 337–339

```
336 Захват лямбды — [&InElementId]
338 Возвращает InElementHandle.GetId() == InElementId
```

<a id="sym-1581180"></a>

## TTypedElementList::RemoveAllElementsImpl

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 361 · function

```
int32 TTypedElementList::RemoveAllElementsImpl(TFunctionRef<bool (const HandleType &)> InPredicate)
```

AST · строки 361–395

```
363 Если (ElementHandles.Num() > 0)
365   Объявляет — FLegacySyncScopedBatch LegacySyncBatch(*this);
367   Вызывает NoteListMayChange()
369   Возвращает ElementHandles.RemoveAll([this, InPredicate](HandleType& InHandle) { if (InPredicate(InHandle)) { HandleType RemovedElementHandle = MoveTemp(InHandle); ElementCombinedIds.Remove(RemovedElementHandle.GetId().GetCombinedId()); if constexpr (std::is_same<HandleType, FTypedElementHandle>::value) { ElementCounts.RemoveElement(RemovedElementHandle); } else { ElementCounts.RemoveElement(RemovedElementHandle.GetTypedElementHandle()); } NoteListChanged(EChangeType::Removed, RemovedElementHandle); return true; } return false; })
394 Возвращает 0
```

<a id="sym-1581181"></a>

## TTypedElementList::RemoveAllElementsImpl::__anoneaf7ccd50502

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 370 · function

```
TTypedElementList::RemoveAllElementsImpl::__anoneaf7ccd50502(HandleType& InHandle)
```

Лямбда AST · строки 370–391

```
369 Захват лямбды — [this, InPredicate]
371 Если (InPredicate(InHandle))
373   Объявляет — HandleType RemovedElementHandle = MoveTemp(InHandle);
374   Вызывает ElementCombinedIds.Remove(RemovedElementHandle.GetId().GetCombinedId())
376   Если (std::is_same<HandleType, FTypedElementHandle>::value)
378     Вызывает ElementCounts.RemoveElement(RemovedElementHandle)
380   Иначе
382     Вызывает ElementCounts.RemoveElement(RemovedElementHandle.GetTypedElementHandle())
385   Вызывает NoteListChanged(EChangeType::Removed, RemovedElementHandle)
387   Возвращает true
390 Возвращает false
```

<a id="sym-1581182"></a>

## TTypedElementList::ContainsElementImpl

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 398 · function

```
bool TTypedElementList::ContainsElementImpl(const FTypedElementId & InElementId) const
```

AST · строки 398–402

```
400 Возвращает InElementId && ElementCombinedIds.Contains(InElementId.GetCombinedId())
```

<a id="sym-1581183"></a>

## TTypedElementList::Legacy_GetSync

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 405 · function

```
TTypedElementList<HandleType>::FLegacySync & TTypedElementList::Legacy_GetSync()
```

Границы Ctags · строки 405–412

```
407 Если (!LegacySync)
409   Записывает в LegacySync значение MakeUnique<FLegacySync>(*this)
411 Возвращает *LegacySync
```

<a id="sym-1581184"></a>

## TTypedElementList::Legacy_GetSyncPtr

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 415 · function

```
TTypedElementList<HandleType>::FLegacySync * TTypedElementList::Legacy_GetSyncPtr() const
```

Возвращает результат LegacySync.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 415–418

```
417 Возвращает LegacySync.Get()
```

<a id="sym-1581185"></a>

## TTypedElementList::NotifyPendingChanges

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 421 · function

```
bool TTypedElementList::NotifyPendingChanges()
```

AST · строки 421–431

```
423 Если (bHasPendingNotify)
425   Записывает в bHasPendingNotify значение false
426   Вызывает OnChangedDelegate.Broadcast(*this)
427   Возвращает true
430 Возвращает false
```

<a id="sym-1581186"></a>

## TTypedElementList::FScopedClearNewPendingChange::FScopedClearNewPendingChange

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 434 · function

```
TTypedElementList::FScopedClearNewPendingChange::FScopedClearNewPendingChange(TTypedElementList & InTypeElementList)
```

Границы Ctags · строки 434–447

```
436 Объявляет — bool bCanClearNewPendingChange = !InTypeElementList.bHasPendingNotify;
438 Если (InTypeElementList.LegacySync)
440   Обновляет bCanClearNewPendingChange операцией &= с !InTypeElementList.LegacySync->IsRunningBatchOperation()
443 Если (bCanClearNewPendingChange)
445   Записывает в TypedElementList значение &InTypeElementList
```

<a id="sym-1581187"></a>

## TTypedElementList::FScopedClearNewPendingChange::FScopedClearNewPendingChange

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 450 · function

```
TTypedElementList::FScopedClearNewPendingChange::FScopedClearNewPendingChange(FScopedClearNewPendingChange && Other)
```

Выполняет присваивание Other.TypedElementList из nullptr. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 450–454

```
453 Записывает в Other.TypedElementList значение nullptr
```

<a id="sym-1581188"></a>

## TTypedElementList::FScopedClearNewPendingChange::operator =

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 457 · function

```
TTypedElementList<HandleType>::FScopedClearNewPendingChange & TTypedElementList::FScopedClearNewPendingChange::operator =(FScopedClearNewPendingChange && Other)
```

Границы Ctags · строки 457–463

```
459 Записывает в TypedElementList значение Other.TypedElementList
460 Записывает в Other.TypedElementList значение nullptr
462 Возвращает *this
```

<a id="sym-1581189"></a>

## TTypedElementList::FScopedClearNewPendingChange::~FScopedClearNewPendingChange

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 466 · function

```
TTypedElementList::FScopedClearNewPendingChange::~FScopedClearNewPendingChange()
```

Границы Ctags · строки 466–472

```
468 Если (TypedElementList)
470   Записывает в TypedElementList->bHasPendingNotify значение false
```

<a id="sym-1581190"></a>

## TTypedElementList::GetScopedClearNewPendingChange

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 475 · function

```
TTypedElementList<HandleType>::FScopedClearNewPendingChange TTypedElementList::GetScopedClearNewPendingChange()
```

Возвращает результат FScopedClearNewPendingChange с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 475–478

```
477 Возвращает FScopedClearNewPendingChange(*this)
```

<a id="sym-1581191"></a>

## TTypedElementList::NoteListMayChange

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 481 · function

```
void TTypedElementList::NoteListMayChange()
```

Передаёт управление OnPreChangeDelegate.Broadcast с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 481–484

```
483 Вызывает OnPreChangeDelegate.Broadcast(*this)
```

<a id="sym-1581192"></a>

## TTypedElementList::NoteListChanged

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 487 · function

```
void TTypedElementList::NoteListChanged(const EChangeType InChangeType,const HandleType & InElementHandle)
```

AST · строки 487–514

```
489 Записывает в bHasPendingNotify значение true
491 Если (LegacySync)
493   Объявляет — typename FLegacySync::ESyncType SyncType = FLegacySync::ESyncType::Modified;
494   Выбор ветви — switch (InChangeType)
496     Ветка EChangeType::Added
497       Записывает в SyncType значение FLegacySync::ESyncType::Added
498       Выходит из ближайшего цикла или switch — break;
500     Ветка EChangeType::Removed
501       Записывает в SyncType значение FLegacySync::ESyncType::Removed
502       Выходит из ближайшего цикла или switch — break;
504     Ветка EChangeType::Cleared
505       Записывает в SyncType значение FLegacySync::ESyncType::Cleared
506       Выходит из ближайшего цикла или switch — break;
508     Ветка default
509       Выходит из ближайшего цикла или switch — break;
512   Вызывает LegacySync->Private_EmitSyncEvent(SyncType, InElementHandle)
```

<a id="sym-1581193"></a>

## UE::TypedElementFramework::ConvertToNativeTypedElementList

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 526 · function

```
FTypedElementListPtr UE::TypedElementFramework::ConvertToNativeTypedElementList(const FScriptTypedElementListConstPtr & ScriptList)
```

AST · строки 526–548

```
528 Если (ScriptList)
530   Если (UTypedElementRegistry* RawRegistry = ScriptList->GetRegistry())
532     Объявляет — FTypedElementListPtr NativeList = FTypedElementList::Private_CreateElementList(RawRegistry);
533     Вызывает NativeList->Reserve(ScriptList->CountElements())
534     Вызывает ScriptList->ForEachElementHandle([&NativeList](const FScriptTypedElementHandle& ScriptHandle) { if (FTypedElementHandle NativeHandle = ScriptHandle.GetTypedElementHandle()) { NativeList->Add(NativeHandle); } return true; })
543     Возвращает NativeList
547 Возвращает {}
```

<a id="sym-1581194"></a>

## UE::TypedElementFramework::ConvertToNativeTypedElementList::__anoneaf7ccd50602

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 535 · function

```
UE::TypedElementFramework::ConvertToNativeTypedElementList::__anoneaf7ccd50602(const FScriptTypedElementHandle& ScriptHandle)
```

Лямбда AST · строки 535–541

```
534 Захват лямбды — [&NativeList]
536 Если (FTypedElementHandle NativeHandle = ScriptHandle.GetTypedElementHandle())
538   Вызывает NativeList->Add(NativeHandle)
540 Возвращает true
```

<a id="sym-1581195"></a>

## UE::TypedElementFramework::ConvertToScriptTypedElementList

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 554 · function

```
FScriptTypedElementListPtr UE::TypedElementFramework::ConvertToScriptTypedElementList(const FTypedElementListConstPtr & NativeList)
```

AST · строки 554–573

```
556 Если (NativeList)
558   Если (UTypedElementRegistry* RawRegistry = NativeList->GetRegistry())
560     Объявляет — FScriptTypedElementListPtr ScriptList = FScriptTypedElementList::Private_CreateElementList(RawRegistry);
561     Вызывает ScriptList->Reserve(NativeList->CountElements())
562     Вызывает NativeList->ForEachElementHandle([&ScriptList, &RawRegistry](const FTypedElementHandle& NativeHandle) { ScriptList->Add(RawRegistry->CreateScriptHandle(NativeHandle.GetId())); return true; })
568     Возвращает ScriptList
572 Возвращает {}
```

<a id="sym-1581196"></a>

## UE::TypedElementFramework::ConvertToScriptTypedElementList::__anoneaf7ccd50702

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementList.cpp, строка 563 · function

```
UE::TypedElementFramework::ConvertToScriptTypedElementList::__anoneaf7ccd50702(const FTypedElementHandle& NativeHandle)
```

Лямбда AST · строки 563–566

```
562 Захват лямбды — [&ScriptList, &RawRegistry]
564 Вызывает ScriptList->Add(RawRegistry->CreateScriptHandle(NativeHandle.GetId()))
565 Возвращает true
```

<a id="sym-1581197"></a>

## UTypedElementListLibrary::CreateScriptElementList

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementListLibrary.h, строка 21 · function

```
FScriptTypedElementListProxy UTypedElementListLibrary::CreateScriptElementList(UTypedElementRegistry * Registry)
```

Возвращает результат Registry->CreateScriptElementList без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает Registry->CreateScriptElementList()
```

<a id="sym-1581198"></a>

## UTypedElementListLibrary::Clone

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementListLibrary.h, строка 31 · function

```
FScriptTypedElementListProxy UTypedElementListLibrary::Clone(const FScriptTypedElementListProxy ElementList)
```

AST · строки 31–35

```
33 Объявляет — FScriptTypedElementListConstPtr ElementListPtr = ElementList.GetElementList();
34 Возвращает ElementListPtr ? ElementListPtr->Clone() : FScriptTypedElementListProxy()
```

<a id="sym-1581199"></a>

## UTypedElementListLibrary::GetElementHandleAt

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementListLibrary.h, строка 42 · function

```
FScriptTypedElementHandle UTypedElementListLibrary::GetElementHandleAt(const FScriptTypedElementListProxy ElementList,const int32 Index)
```

AST · строки 42–46

```
44 Объявляет — FScriptTypedElementListConstPtr ElementListPtr = ElementList.GetElementList();
45 Возвращает ElementListPtr ? ElementListPtr->GetElementHandleAt(Index) : FScriptTypedElementHandle()
```

<a id="sym-1581200"></a>

## UTypedElementListLibrary::GetElementInterface

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementListLibrary.h, строка 52 · function

```
UObject * UTypedElementListLibrary::GetElementInterface(const FScriptTypedElementListProxy ElementList,const FScriptTypedElementHandle & ElementHandle,const TSubclassOf<UInterface> BaseInterfaceType)
```

AST · строки 52–56

```
54 Объявляет — FScriptTypedElementListConstPtr ElementListPtr = ElementList.GetElementList();
55 Возвращает ElementListPtr ? ElementListPtr->GetElementInterface(ElementHandle, BaseInterfaceType) : nullptr
```

<a id="sym-1581201"></a>

## UTypedElementListLibrary::HasElements

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementListLibrary.h, строка 62 · function

```
bool UTypedElementListLibrary::HasElements(const FScriptTypedElementListProxy ElementList,const TSubclassOf<UInterface> BaseInterfaceType={})
```

AST · строки 62–66

```
64 Объявляет — FScriptTypedElementListConstPtr ElementListPtr = ElementList.GetElementList();
65 Возвращает ElementListPtr && ElementListPtr->HasElements(BaseInterfaceType)
```

<a id="sym-1581202"></a>

## UTypedElementListLibrary::CountElements

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementListLibrary.h, строка 72 · function

```
int32 UTypedElementListLibrary::CountElements(const FScriptTypedElementListProxy ElementList,const TSubclassOf<UInterface> BaseInterfaceType={})
```

AST · строки 72–76

```
74 Объявляет — FScriptTypedElementListConstPtr ElementListPtr = ElementList.GetElementList();
75 Возвращает ElementListPtr ? ElementListPtr->CountElements(BaseInterfaceType) : 0
```

<a id="sym-1581203"></a>

## UTypedElementListLibrary::HasElementsOfType

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementListLibrary.h, строка 82 · function

```
bool UTypedElementListLibrary::HasElementsOfType(const FScriptTypedElementListProxy ElementList,const FName ElementTypeName)
```

AST · строки 82–86

```
84 Объявляет — FScriptTypedElementListConstPtr ElementListPtr = ElementList.GetElementList();
85 Возвращает ElementListPtr && ElementListPtr->HasElementsOfType(ElementTypeName)
```

<a id="sym-1581204"></a>

## UTypedElementListLibrary::CountElementsOfType

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementListLibrary.h, строка 92 · function

```
int32 UTypedElementListLibrary::CountElementsOfType(const FScriptTypedElementListProxy ElementList,const FName ElementTypeName)
```

AST · строки 92–96

```
94 Объявляет — FScriptTypedElementListConstPtr ElementListPtr = ElementList.GetElementList();
95 Возвращает ElementListPtr ? ElementListPtr->CountElementsOfType(ElementTypeName) : 0
```

<a id="sym-1581205"></a>

## UTypedElementListLibrary::GetElementHandles

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementListLibrary.h, строка 102 · function

```
TArray<FScriptTypedElementHandle> UTypedElementListLibrary::GetElementHandles(const FScriptTypedElementListProxy ElementList,const TSubclassOf<UInterface> BaseInterfaceType)
```

AST · строки 102–106

```
104 Объявляет — FScriptTypedElementListConstPtr ElementListPtr = ElementList.GetElementList();
105 Возвращает ElementListPtr ? ElementListPtr->GetElementHandles(BaseInterfaceType) : TArray<FScriptTypedElementHandle>()
```

<a id="sym-1581206"></a>

## UTypedElementListLibrary::IsValidIndex

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementListLibrary.h, строка 112 · function

```
bool UTypedElementListLibrary::IsValidIndex(const FScriptTypedElementListProxy ElementList,const int32 Index)
```

AST · строки 112–116

```
114 Объявляет — FScriptTypedElementListConstPtr ElementListPtr = ElementList.GetElementList();
115 Возвращает ElementListPtr && ElementListPtr->IsValidIndex(Index)
```

<a id="sym-1581207"></a>

## UTypedElementListLibrary::Num

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementListLibrary.h, строка 122 · function

```
int32 UTypedElementListLibrary::Num(const FScriptTypedElementListProxy ElementList)
```

AST · строки 122–126

```
124 Объявляет — FScriptTypedElementListConstPtr ElementListPtr = ElementList.GetElementList();
125 Возвращает ElementListPtr ? ElementListPtr->Num() : 0
```

<a id="sym-1581208"></a>

## UTypedElementListLibrary::Shrink

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementListLibrary.h, строка 132 · function

```
void UTypedElementListLibrary::Shrink(FScriptTypedElementListProxy ElementList)
```

AST · строки 132–138

```
134 Если (FScriptTypedElementListPtr ElementListPtr = ElementList.GetElementList())
136   Вызывает ElementListPtr->Shrink()
```

<a id="sym-1581209"></a>

## UTypedElementListLibrary::Reserve

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementListLibrary.h, строка 144 · function

```
void UTypedElementListLibrary::Reserve(FScriptTypedElementListProxy ElementList,const int32 Size)
```

AST · строки 144–150

```
146 Если (FScriptTypedElementListPtr ElementListPtr = ElementList.GetElementList())
148   Вызывает ElementListPtr->Reserve(Size)
```

<a id="sym-1581210"></a>

## UTypedElementListLibrary::Empty

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementListLibrary.h, строка 156 · function

```
void UTypedElementListLibrary::Empty(FScriptTypedElementListProxy ElementList,const int32 Slack=0)
```

AST · строки 156–162

```
158 Если (FScriptTypedElementListPtr ElementListPtr = ElementList.GetElementList())
160   Вызывает ElementListPtr->Empty(Slack)
```

<a id="sym-1581211"></a>

## UTypedElementListLibrary::Reset

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementListLibrary.h, строка 168 · function

```
void UTypedElementListLibrary::Reset(FScriptTypedElementListProxy ElementList)
```

AST · строки 168–174

```
170 Если (FScriptTypedElementListPtr ElementListPtr = ElementList.GetElementList())
172   Вызывает ElementListPtr->Reset()
```

<a id="sym-1581212"></a>

## UTypedElementListLibrary::Contains

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementListLibrary.h, строка 180 · function

```
bool UTypedElementListLibrary::Contains(const FScriptTypedElementListProxy ElementList,const FScriptTypedElementHandle & ElementHandle)
```

AST · строки 180–184

```
182 Объявляет — FScriptTypedElementListConstPtr ElementListPtr = ElementList.GetElementList();
183 Возвращает ElementListPtr && ElementListPtr->Contains(ElementHandle)
```

<a id="sym-1581213"></a>

## UTypedElementListLibrary::Add

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementListLibrary.h, строка 191 · function

```
bool UTypedElementListLibrary::Add(FScriptTypedElementListProxy ElementList,const FScriptTypedElementHandle & ElementHandle)
```

AST · строки 191–195

```
193 Объявляет — FScriptTypedElementListPtr ElementListPtr = ElementList.GetElementList();
194 Возвращает ElementListPtr && ElementListPtr->Add(ElementHandle)
```

<a id="sym-1581214"></a>

## UTypedElementListLibrary::Append

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementListLibrary.h, строка 201 · function

```
void UTypedElementListLibrary::Append(FScriptTypedElementListProxy ElementList,const TArray<FScriptTypedElementHandle> & ElementHandles)
```

AST · строки 201–207

```
203 Если (FScriptTypedElementListPtr ElementListPtr = ElementList.GetElementList())
205   Вызывает ElementListPtr->Append(ElementHandles)
```

<a id="sym-1581215"></a>

## UTypedElementListLibrary::AppendList

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementListLibrary.h, строка 213 · function

```
void UTypedElementListLibrary::AppendList(FScriptTypedElementListProxy ElementList,const FScriptTypedElementListProxy OtherElementList)
```

AST · строки 213–221

```
215 Объявляет — FScriptTypedElementListPtr ElementListPtr = ElementList.GetElementList();
216 Объявляет — FScriptTypedElementListConstPtr OtherElementListPtr = OtherElementList.GetElementList();
217 Если (ElementListPtr && OtherElementListPtr)
219   Вызывает ElementListPtr->Append(OtherElementListPtr.ToSharedRef())
```

<a id="sym-1581216"></a>

## UTypedElementListLibrary::Remove

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementListLibrary.h, строка 228 · function

```
bool UTypedElementListLibrary::Remove(FScriptTypedElementListProxy ElementList,const FScriptTypedElementHandle & ElementHandle)
```

AST · строки 228–232

```
230 Объявляет — FScriptTypedElementListPtr ElementListPtr = ElementList.GetElementList();
231 Возвращает ElementListPtr && ElementListPtr->Remove(ElementHandle)
```

<a id="sym-1581217"></a>

## UE::Editor::DataStorage::TOverloaded

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementMetaData.cpp, строка 18 · prototype

```
UE::Editor::DataStorage::TOverloaded(Ts...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1581218"></a>

## UE::Editor::DataStorage::FMetaDataBase::Find

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementMetaData.cpp, строка 24 · function

```
FMetaDataEntryView UE::Editor::DataStorage::FMetaDataBase::Find(FName Name) const
```

AST · строки 24–37

```
26 Если (const MetaDataType* Result = ImmutableData.Find(Name))
28   Возвращает FMetaDataEntryView(*Result)
31 Если (const MetaDataType* Result = MutableData.Find(Name))
33   Возвращает FMetaDataEntryView(*Result)
36 Возвращает FMetaDataEntryView()
```

<a id="sym-1581219"></a>

## UE::Editor::DataStorage::FMetaDataBase::Shrink

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementMetaData.cpp, строка 39 · function

```
void UE::Editor::DataStorage::FMetaDataBase::Shrink()
```

AST · строки 39–43

```
41 Вызывает ImmutableData.Shrink()
42 Вызывает MutableData.Shrink()
```

<a id="sym-1581220"></a>

## UE::Editor::DataStorage::FMetaDataBase::IsEmpty

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementMetaData.cpp, строка 45 · function

```
bool UE::Editor::DataStorage::FMetaDataBase::IsEmpty() const
```

AST · строки 45–48

```
47 Возвращает ImmutableData.IsEmpty() && MutableData.IsEmpty()
```

<a id="sym-1581221"></a>

## UE::Editor::DataStorage::FColumnMetaData::FColumnMetaData

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementMetaData.cpp, строка 55 · function

```
UE::Editor::DataStorage::FColumnMetaData::FColumnMetaData(const UScriptStruct * InColumnType,EFlags InFlags)
```

AST · строки 55–58

```
56 Инициализирует — : ColumnType(InColumnType) , Flags(InFlags)
58 Пустое тело функции.
```

<a id="sym-1581222"></a>

## UE::Editor::DataStorage::FColumnMetaData::Find

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementMetaData.cpp, строка 60 · function

```
FMetaDataEntryView UE::Editor::DataStorage::FColumnMetaData::Find(FName Name) const
```

AST · строки 60–84

```
62 Если (Name == IsEditableName)
64   Возвращает FMetaDataEntryView((Flags & EFlags::IsMutable) != EFlags::None)
66 Иначе
66   Если (Name == IsConstName)
68     Возвращает FMetaDataEntryView(!(Flags & EFlags::IsMutable))
71 Объявляет — FMetaDataEntryView Result = FMetaDataBase::Find(Name);
73 Ветка препроцессора — #if WITH_EDITORONLY_DATA
74   Если (ColumnType && !Result.IsSet())
76     Если (const FString* FoundMetaData = ColumnType->FindMetaData(Name))
78       Возвращает FMetaDataEntryView(*FoundMetaData)
83 Возвращает Result
```

<a id="sym-1581223"></a>

## UE::Editor::DataStorage::FColumnMetaData::GetColumnType

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementMetaData.cpp, строка 86 · function

```
const UScriptStruct * UE::Editor::DataStorage::FColumnMetaData::GetColumnType() const
```

AST · строки 86–89

```
88 Возвращает ColumnType
```

<a id="sym-1581224"></a>

## UE::Editor::DataStorage::FColumnMetaData::IsEmpty

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementMetaData.cpp, строка 91 · function

```
bool UE::Editor::DataStorage::FColumnMetaData::IsEmpty() const
```

AST · строки 91–94

```
93 Возвращает FMetaDataBase::IsEmpty() && ColumnType == nullptr
```

<a id="sym-1581225"></a>

## UE::Editor::DataStorage::FMetaDataEntryView::FMetaDataEntryView

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementMetaData.cpp, строка 101 · function

```
UE::Editor::DataStorage::FMetaDataEntryView::FMetaDataEntryView()
```

AST · строки 101–103

```
102 Инициализирует — : DataView(TInPlaceType<FEmptyVariantState>())
103 Пустое тело функции.
```

<a id="sym-1581226"></a>

## UE::Editor::DataStorage::FMetaDataEntryView::FMetaDataEntryView

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementMetaData.cpp, строка 105 · function

```
UE::Editor::DataStorage::FMetaDataEntryView::FMetaDataEntryView(const MetaDataType & MetaData)
```

AST · строки 105–119

```
107 Вызывает Visit(TOverloaded { [this](const auto& Value) { using TargetType = typename TDecay<decltype(Value)>::Type; DataView.Emplace<TargetType>(Value); }, [this](const FString& String) { DataView.Emplace<const FString*>(&String); } }, MetaData)
```

<a id="sym-1581227"></a>

## UE::Editor::DataStorage::FMetaDataEntryView::FMetaDataEntryView::__anon3f6ed7fa0102

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementMetaData.cpp, строка 110 · function

```
UE::Editor::DataStorage::FMetaDataEntryView::FMetaDataEntryView::__anon3f6ed7fa0102(const auto& Value)
```

Лямбда AST · строки 110–113

```
109 Захват лямбды — [this]
111 Операция — using TargetType = typename TDecay<decltype(Value)>::Type;
112 Вызывает DataView.Emplace<TargetType>(Value)
```

<a id="sym-1581228"></a>

## UE::Editor::DataStorage::FMetaDataEntryView::FMetaDataEntryView::__anon3f6ed7fa0202

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementMetaData.cpp, строка 115 · function

```
UE::Editor::DataStorage::FMetaDataEntryView::FMetaDataEntryView::__anon3f6ed7fa0202(const FString& String)
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — [this]
116 Вызывает DataView.Emplace<const FString*>(&String)
```

<a id="sym-1581229"></a>

## UE::Editor::DataStorage::FMetaDataEntryView::FMetaDataEntryView

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementMetaData.cpp, строка 121 · function

```
UE::Editor::DataStorage::FMetaDataEntryView::FMetaDataEntryView(const FString & MetaDataString)
```

AST · строки 121–123

```
122 Инициализирует — : DataView(TInPlaceType<const FString*>(), &MetaDataString)
123 Пустое тело функции.
```

<a id="sym-1581230"></a>

## UE::Editor::DataStorage::FMetaDataEntryView::IsSet

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementMetaData.cpp, строка 125 · function

```
bool UE::Editor::DataStorage::FMetaDataEntryView::IsSet() const
```

AST · строки 125–128

```
127 Возвращает !DataView.IsType<FEmptyVariantState>()
```

<a id="sym-1581231"></a>

## UE::Editor::DataStorage::FMetaDataView::FindGeneric

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementMetaData.cpp, строка 136 · function

```
FMetaDataEntryView UE::Editor::DataStorage::FMetaDataView::FindGeneric(FName AttributeName) const
```

Возвращает результат FMetaDataEntryView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает FMetaDataEntryView()
```

<a id="sym-1581232"></a>

## UE::Editor::DataStorage::FMetaDataView::FindForColumn

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementMetaData.cpp, строка 141 · function

```
FMetaDataEntryView UE::Editor::DataStorage::FMetaDataView::FindForColumn(TWeakObjectPtr<const UScriptStruct> Column,FName AttributeName) const
```

Возвращает результат FMetaDataEntryView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает FMetaDataEntryView()
```

<a id="sym-1581233"></a>

## UE::Editor::DataStorage::FMetaDataView::FindForColumnOrGeneric

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementMetaData.cpp, строка 146 · function

```
FMetaDataEntryView UE::Editor::DataStorage::FMetaDataView::FindForColumnOrGeneric(TWeakObjectPtr<const UScriptStruct> Column,FName AttributeName) const
```

AST · строки 146–150

```
148 Объявляет — FMetaDataEntryView ColumnMetaData = FindForColumn(Column, AttributeName);
149 Возвращает ColumnMetaData.IsSet() ? ColumnMetaData : FindGeneric(AttributeName)
```

<a id="sym-1581234"></a>

## UE::Editor::DataStorage::FMetaDataView::FindForColumnsOrGeneric

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementMetaData.cpp, строка 152 · function

```
FMetaDataEntryView UE::Editor::DataStorage::FMetaDataView::FindForColumnsOrGeneric(const TConstArrayView<TWeakObjectPtr<const UScriptStruct>> Columns,FName AttributeName) const
```

AST · строки 152–163

```
154 Перебор — for (const TWeakObjectPtr<const UScriptStruct>& Column : Columns)
156   Объявляет — FMetaDataEntryView ColumnMetaData = FindForColumn(Column, AttributeName);
157   Если (ColumnMetaData.IsSet())
159     Возвращает ColumnMetaData
162 Возвращает FindGeneric(AttributeName)
```

<a id="sym-1581235"></a>

## UE::Editor::DataStorage::FQueryMetaDataView::FQueryMetaDataView

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementMetaData.cpp, строка 170 · function

```
UE::Editor::DataStorage::FQueryMetaDataView::FQueryMetaDataView(const FQueryDescription & InQuery)
```

AST · строки 170–173

```
171 Инициализирует — :Query(InQuery)
172 Пустое тело функции.
```

<a id="sym-1581236"></a>

## UE::Editor::DataStorage::FQueryMetaDataView::FindGeneric

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementMetaData.cpp, строка 175 · function

```
FMetaDataEntryView UE::Editor::DataStorage::FQueryMetaDataView::FindGeneric(FName AttributeName) const
```

Возвращает результат Query.MetaData.Find с аргументами AttributeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает Query.MetaData.Find(AttributeName)
```

<a id="sym-1581237"></a>

## UE::Editor::DataStorage::FQueryMetaDataView::FindForColumn

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementMetaData.cpp, строка 180 · function

```
FMetaDataEntryView UE::Editor::DataStorage::FQueryMetaDataView::FindForColumn(TWeakObjectPtr<const UScriptStruct> Column,FName AttributeName) const
```

AST · строки 180–194

```
183 Объявляет — int32 Index = 0;
184 Если (Query.SelectionTypes.Find(Column, Index))
186   Объявляет — FMetaDataEntryView Result = Query.SelectionMetaData[Index].Find(AttributeName);
187   Если (Result.IsSet())
189     Возвращает Result
193 Возвращает FMetaDataEntryView()
```

<a id="sym-1581238"></a>

## UE::Editor::DataStorage::FColumnsMetaDataView::FColumnsMetaDataView

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementMetaData.cpp, строка 202 · function

```
UE::Editor::DataStorage::FColumnsMetaDataView::FColumnsMetaDataView(TConstArrayView<TWeakObjectPtr<const UScriptStruct>> InColumns)
```

AST · строки 202–205

```
203 Инициализирует — : Columns(InColumns)
204 Пустое тело функции.
```

<a id="sym-1581239"></a>

## UE::Editor::DataStorage::FColumnsMetaDataView::FColumnsMetaDataView

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementMetaData.cpp, строка 207 · function

```
UE::Editor::DataStorage::FColumnsMetaDataView::FColumnsMetaDataView(TConstArrayView<TSharedPtr<FColumnMetaData>> InColumnsMetaData)
```

AST · строки 207–210

```
208 Инициализирует — : ColumnsMetaData(InColumnsMetaData)
209 Пустое тело функции.
```

<a id="sym-1581240"></a>

## UE::Editor::DataStorage::FColumnsMetaDataView::FindForColumn

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementMetaData.cpp, строка 212 · function

```
FMetaDataEntryView UE::Editor::DataStorage::FColumnsMetaDataView::FindForColumn(TWeakObjectPtr<const UScriptStruct> Column,FName AttributeName) const
```

AST · строки 212–239

```
215 Ветка препроцессора — #if WITH_EDITORONLY_DATA
216   Если (Columns.Find(Column) != INDEX_NONE)
218     Если (const UScriptStruct* ColumnType = Column.Get())
220       Если (const FString* FoundMetaData = ColumnType->FindMetaData(AttributeName))
222         Возвращает FMetaDataEntryView(*FoundMetaData)
228 Объявляет — const TSharedPtr<FColumnMetaData>* MetaData = ColumnsMetaData.FindByPredicate([Column](const TSharedPtr<FColumnMetaData>& MetaData) { return MetaData && MetaData->GetColumnType() == Column; });
233 Если (MetaData && *MetaData)
235   Возвращает (*MetaData)->Find(AttributeName)
238 Возвращает FMetaDataEntryView()
```

<a id="sym-1581241"></a>

## UE::Editor::DataStorage::FColumnsMetaDataView::FindForColumn::__anon3f6ed7fa0302

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementMetaData.cpp, строка 229 · function

```
UE::Editor::DataStorage::FColumnsMetaDataView::FindForColumn::__anon3f6ed7fa0302(const TSharedPtr<FColumnMetaData>& MetaData)
```

Лямбда AST · строки 229–231

```
228 Захват лямбды — [Column]
230 Возвращает MetaData && MetaData->GetColumnType() == Column
```

<a id="sym-1581242"></a>

## UE::Editor::DataStorage::FForwardingMetaDataView::FForwardingMetaDataView

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementMetaData.cpp, строка 247 · function

```
UE::Editor::DataStorage::FForwardingMetaDataView::FForwardingMetaDataView(const FMetaDataView & InView)
```

AST · строки 247–250

```
248 Инициализирует — : View(InView)
249 Пустое тело функции.
```

<a id="sym-1581243"></a>

## UE::Editor::DataStorage::FForwardingMetaDataView::FindGeneric

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementMetaData.cpp, строка 252 · function

```
FMetaDataEntryView UE::Editor::DataStorage::FForwardingMetaDataView::FindGeneric(FName AttributeName) const
```

Возвращает результат View.FindGeneric с аргументами AttributeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–255

```
254 Возвращает View.FindGeneric(AttributeName)
```

<a id="sym-1581244"></a>

## UE::Editor::DataStorage::FForwardingMetaDataView::FindForColumn

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementMetaData.cpp, строка 257 · function

```
FMetaDataEntryView UE::Editor::DataStorage::FForwardingMetaDataView::FindForColumn(TWeakObjectPtr<const UScriptStruct> Column,FName AttributeName) const
```

Возвращает результат View.FindForColumn с аргументами Column, AttributeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–261

```
260 Возвращает View.FindForColumn(Column, AttributeName)
```

<a id="sym-1581245"></a>

## UE::Editor::DataStorage::FGenericMetaDataView::FGenericMetaDataView

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementMetaData.cpp, строка 268 · function

```
UE::Editor::DataStorage::FGenericMetaDataView::FGenericMetaDataView(const FMetaData & InMetaData)
```

AST · строки 268–271

```
269 Инициализирует — : MetaData(InMetaData)
270 Пустое тело функции.
```

<a id="sym-1581246"></a>

## UE::Editor::DataStorage::FGenericMetaDataView::FindGeneric

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementMetaData.cpp, строка 273 · function

```
FMetaDataEntryView UE::Editor::DataStorage::FGenericMetaDataView::FindGeneric(FName AttributeName) const
```

Возвращает результат MetaData.Find с аргументами AttributeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает MetaData.Find(AttributeName)
```

<a id="sym-1581247"></a>

## UE::Editor::DataStorage::Queries::Type

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 15 · function

```
const UScriptStruct * UE::Editor::DataStorage::Queries::Type(FTopLevelAssetPath Name)
```

AST · строки 15–20

```
17 Объявляет — const UScriptStruct* StructInfo = TypeOptional(Name);
18 Вызывает checkf(StructInfo, TEXT("Type name '%s' used as part of building a typed element query was not found."), *Name.ToString())
19 Возвращает StructInfo
```

<a id="sym-1581248"></a>

## UE::Editor::DataStorage::Queries::TypeOptional

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 22 · function

```
const UScriptStruct * UE::Editor::DataStorage::Queries::TypeOptional(FTopLevelAssetPath Name)
```

AST · строки 22–25

```
24 Возвращает static_cast<const UScriptStruct*>(StaticFindObject(UScriptStruct::StaticClass(), Name, EFindObjectFlags::ExactClass))
```

<a id="sym-1581249"></a>

## UE::Editor::DataStorage::Queries::operator ""_Type

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 27 · function

```
const UScriptStruct * UE::Editor::DataStorage::Queries::operator ""_Type(const char * Name,std::size_t NameSize)
```

AST · строки 27–30

```
29 Возвращает Type(FTopLevelAssetPath{ FAnsiStringView{ Name, IntCastChecked<int32>(NameSize) } })
```

<a id="sym-1581250"></a>

## UE::Editor::DataStorage::Queries::operator ""_TypeOptional

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 32 · function

```
const UScriptStruct * UE::Editor::DataStorage::Queries::operator ""_TypeOptional(const char * Name,std::size_t NameSize)
```

AST · строки 32–35

```
34 Возвращает TypeOptional(FTopLevelAssetPath{ FAnsiStringView{ Name, IntCastChecked<int32>(NameSize) } })
```

<a id="sym-1581251"></a>

## UE::Editor::DataStorage::Queries::FDependency::FDependency

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 43 · function

```
UE::Editor::DataStorage::Queries::FDependency::FDependency(FQueryDescription * Query)
```

AST · строки 43–46

```
44 Инициализирует — : Query(Query)
45 Пустое тело функции.
```

<a id="sym-1581252"></a>

## UE::Editor::DataStorage::Queries::FDependency::ReadOnly

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 48 · function

```
FDependency & UE::Editor::DataStorage::Queries::FDependency::ReadOnly(const UClass * Target)
```

Границы Ctags · строки 48–55

```
50 Вызывает checkf(Target, TEXT("The Dependency section in the Typed Elements query builder doesn't support nullptrs as Read-Only input."))
51 Вызывает Query->DependencyTypes.Emplace(Target)
52 Вызывает Query->DependencyFlags.Emplace(EQueryDependencyFlags::ReadOnly)
53 Вызывает Query->CachedDependencies.AddDefaulted()
54 Возвращает *this
```

<a id="sym-1581253"></a>

## UE::Editor::DataStorage::Queries::FDependency::ReadOnly

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 57 · function

```
FDependency & UE::Editor::DataStorage::Queries::FDependency::ReadOnly(TConstArrayView<const UClass * > Targets)
```

Границы Ctags · строки 57–69

```
59 Объявляет — int32 NewSize = Query->CachedDependencies.Num() + Targets.Num();
60 Вызывает Query->DependencyTypes.Reserve(NewSize)
61 Вызывает Query->CachedDependencies.Reserve(NewSize)
62 Вызывает Query->DependencyFlags.Reserve(NewSize)
64 Перебор — for (const UClass* Target : Targets)
66   Вызывает ReadOnly(Target)
68 Возвращает *this
```

<a id="sym-1581254"></a>

## UE::Editor::DataStorage::Queries::FDependency::ReadWrite

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 71 · function

```
FDependency & UE::Editor::DataStorage::Queries::FDependency::ReadWrite(const UClass * Target)
```

Границы Ctags · строки 71–78

```
73 Вызывает checkf(Target, TEXT("The Dependency section in the Typed Elements query builder doesn't support nullptrs as Read/Write input."))
74 Вызывает Query->DependencyTypes.Emplace(Target)
75 Вызывает Query->DependencyFlags.Emplace(EQueryDependencyFlags::None)
76 Вызывает Query->CachedDependencies.AddDefaulted()
77 Возвращает *this
```

<a id="sym-1581255"></a>

## UE::Editor::DataStorage::Queries::FDependency::ReadWrite

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 80 · function

```
FDependency & UE::Editor::DataStorage::Queries::FDependency::ReadWrite(TConstArrayView<const UClass * > Targets)
```

Границы Ctags · строки 80–92

```
82 Объявляет — int32 NewSize = Query->CachedDependencies.Num() + Targets.Num();
83 Вызывает Query->DependencyTypes.Reserve(NewSize)
84 Вызывает Query->CachedDependencies.Reserve(NewSize)
85 Вызывает Query->DependencyFlags.Reserve(NewSize)
87 Перебор — for (const UClass* Target : Targets)
89   Вызывает ReadWrite(Target)
91 Возвращает *this
```

<a id="sym-1581256"></a>

## UE::Editor::DataStorage::Queries::FDependency::SubQuery

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 94 · function

```
FDependency & UE::Editor::DataStorage::Queries::FDependency::SubQuery(QueryHandle Handle)
```

Границы Ctags · строки 94–100

```
96 Вызывает checkf(Query->Callback.ExecutionMode != EExecutionMode::ThreadedChunks, TEXT("TEDS sub-queries can not be added to queries with a callback that process chunks in parallel."))
98 Вызывает Query->Subqueries.Add(Handle)
99 Возвращает *this
```

<a id="sym-1581257"></a>

## UE::Editor::DataStorage::Queries::FDependency::SubQuery

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 102 · function

```
FDependency & UE::Editor::DataStorage::Queries::FDependency::SubQuery(TConstArrayView<QueryHandle> Handles)
```

Границы Ctags · строки 102–108

```
104 Вызывает checkf(Query->Callback.ExecutionMode != EExecutionMode::ThreadedChunks, TEXT("TEDS sub-queries can not be added to queries with a callback that process chunks in parallel."))
106 Вызывает Query->Subqueries.Insert(Handles.GetData(), Handles.Num(), Query->Subqueries.Num())
107 Возвращает *this
```

<a id="sym-1581258"></a>

## UE::Editor::DataStorage::Queries::FDependency::Compile

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 110 · function

```
FQueryDescription && UE::Editor::DataStorage::Queries::FDependency::Compile()
```

Возвращает результат MoveTemp с аргументами *Query. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 110–113

```
112 Возвращает MoveTemp(*Query)
```

<a id="sym-1581259"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::FSimpleQuery

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 120 · function

```
UE::Editor::DataStorage::Queries::FSimpleQuery::FSimpleQuery(FQueryDescription * Query)
```

AST · строки 120–123

```
121 Инициализирует — : Query(Query)
122 Пустое тело функции.
```

<a id="sym-1581260"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::All

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 125 · function

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::All(const UScriptStruct * Target)
```

Границы Ctags · строки 125–133

```
127 Если (Target)
129   Вызывает Query->ConditionTypes.Add(FQueryDescription::EOperatorType::SimpleAll)
130   Записывает в Query->ConditionOperators.AddZeroed_GetRef().Type значение Target
132 Возвращает *this
```

<a id="sym-1581261"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::All

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 135 · function

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::All(TConstArrayView<const UScriptStruct * > Targets)
```

Границы Ctags · строки 135–146

```
137 Объявляет — int32 NewSize = Query->ConditionTypes.Num() + Targets.Num();
138 Вызывает Query->ConditionTypes.Reserve(NewSize)
139 Вызывает Query->ConditionOperators.Reserve(NewSize)
141 Перебор — for (const UScriptStruct* Target : Targets)
143   Вызывает All(Target)
145 Возвращает *this
```

<a id="sym-1581262"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::All

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 148 · function

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::All(const FValueTag & Tag,const FName & Value)
```

Границы Ctags · строки 148–157

```
150 Вызывает Query->ValueTags.Emplace( FQueryDescription::FValueTagData { .Tag = Tag, .MatchValue = Value })
156 Возвращает *this
```

<a id="sym-1581263"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::All

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 159 · function

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::All(const UEnum & Enum)
```

Границы Ctags · строки 159–162

```
161 Возвращает All(FValueTag(Enum.GetFName()))
```

<a id="sym-1581264"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::All

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 164 · function

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::All(const UEnum & Enum,int64 Value)
```

Границы Ctags · строки 164–173

```
166 Объявляет — const FName ValueName = Enum.GetNameByValue(Value);
167 Если (ValueName == NAME_None)
169   Вызывает UE_LOGF(LogEditorDataStorage, Warning, "Invalid value '%lld' for enum '%ls'", Value, *Enum.GetName())
170   Возвращает *this
172 Возвращает All(FValueTag(Enum.GetFName()), ValueName)
```

<a id="sym-1581265"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::All

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 175 · function

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::All(const FDynamicColumnDescription & Description)
```

Границы Ctags · строки 175–180

```
177 Вызывает Query->DynamicConditionDescriptions.Add(Description)
178 Вызывает Query->DynamicConditionOperations.Add(FQueryDescription::EOperatorType::SimpleAll)
179 Возвращает *this
```

<a id="sym-1581266"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::All

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 182 · function

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::All(const FValueTag & Tag)
```

Возвращает результат All с аргументами Tag, NAME_None. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 182–185

```
184 Возвращает All(Tag, NAME_None)
```

<a id="sym-1581267"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::Any

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 187 · function

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::Any(const UScriptStruct * Target)
```

Границы Ctags · строки 187–195

```
189 Если (Target)
191   Вызывает Query->ConditionTypes.Add(FQueryDescription::EOperatorType::SimpleAny)
192   Записывает в Query->ConditionOperators.AddZeroed_GetRef().Type значение Target
194 Возвращает *this
```

<a id="sym-1581268"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::Any

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 197 · function

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::Any(TConstArrayView<const UScriptStruct * > Targets)
```

Границы Ctags · строки 197–208

```
199 Объявляет — int32 NewSize = Query->ConditionTypes.Num() + Targets.Num();
200 Вызывает Query->ConditionTypes.Reserve(NewSize)
201 Вызывает Query->ConditionOperators.Reserve(NewSize)
203 Перебор — for (const UScriptStruct* Target : Targets)
205   Вызывает Any(Target)
207 Возвращает *this
```

<a id="sym-1581269"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::Any

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 210 · function

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::Any(const FDynamicColumnDescription & Description)
```

Границы Ctags · строки 210–215

```
212 Вызывает Query->DynamicConditionDescriptions.Add(Description)
213 Вызывает Query->DynamicConditionOperations.Add(FQueryDescription::EOperatorType::SimpleAny)
214 Возвращает *this
```

<a id="sym-1581270"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::None

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 217 · function

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::None(const UScriptStruct * Target)
```

Границы Ctags · строки 217–225

```
219 Если (Target)
221   Вызывает Query->ConditionTypes.Add(FQueryDescription::EOperatorType::SimpleNone)
222   Записывает в Query->ConditionOperators.AddZeroed_GetRef().Type значение Target
224 Возвращает *this
```

<a id="sym-1581271"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::None

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 227 · function

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::None(TConstArrayView<const UScriptStruct * > Targets)
```

Границы Ctags · строки 227–238

```
229 Объявляет — int32 NewSize = Query->ConditionTypes.Num() + Targets.Num();
230 Вызывает Query->ConditionTypes.Reserve(NewSize)
231 Вызывает Query->ConditionOperators.Reserve(NewSize)
233 Перебор — for (const UScriptStruct* Target : Targets)
235   Вызывает None(Target)
237 Возвращает *this
```

<a id="sym-1581272"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::None

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 240 · function

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::None(const FDynamicColumnDescription & Description)
```

Границы Ctags · строки 240–245

```
242 Вызывает Query->DynamicConditionDescriptions.Add(Description)
243 Вызывает Query->DynamicConditionOperations.Add(FQueryDescription::EOperatorType::SimpleNone)
244 Возвращает *this
```

<a id="sym-1581273"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::IsSubjectOf

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 251 · function

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::IsSubjectOf(RelationTypeHandle RelationType)
```

Границы Ctags · строки 251–259

```
253 Объявляет — FQueryDescription::FRelationCondition Condition;
254 Записывает в Condition.RelationType значение RelationType
255 Записывает в Condition.Role значение FQueryDescription::ERelationRole::Subject
256 Записывает в Condition.TargetRow значение InvalidRowHandle
257 Вызывает Query->RelationConditions.Add(Condition)
258 Возвращает *this
```

<a id="sym-1581274"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::IsSubjectOf

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 261 · function

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::IsSubjectOf(RelationTypeHandle RelationType,RowHandle Object)
```

Границы Ctags · строки 261–269

```
263 Объявляет — FQueryDescription::FRelationCondition Condition;
264 Записывает в Condition.RelationType значение RelationType
265 Записывает в Condition.Role значение FQueryDescription::ERelationRole::Subject
266 Записывает в Condition.TargetRow значение Object
267 Вызывает Query->RelationConditions.Add(Condition)
268 Возвращает *this
```

<a id="sym-1581275"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::IsObjectOf

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 271 · function

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::IsObjectOf(RelationTypeHandle RelationType)
```

Границы Ctags · строки 271–279

```
273 Объявляет — FQueryDescription::FRelationCondition Condition;
274 Записывает в Condition.RelationType значение RelationType
275 Записывает в Condition.Role значение FQueryDescription::ERelationRole::Object
276 Записывает в Condition.TargetRow значение InvalidRowHandle
277 Вызывает Query->RelationConditions.Add(Condition)
278 Возвращает *this
```

<a id="sym-1581276"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::IsObjectOf

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 281 · function

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::IsObjectOf(RelationTypeHandle RelationType,RowHandle Subject)
```

Границы Ctags · строки 281–289

```
283 Объявляет — FQueryDescription::FRelationCondition Condition;
284 Записывает в Condition.RelationType значение RelationType
285 Записывает в Condition.Role значение FQueryDescription::ERelationRole::Object
286 Записывает в Condition.TargetRow значение Subject
287 Вызывает Query->RelationConditions.Add(Condition)
288 Возвращает *this
```

<a id="sym-1581277"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::IsDescendantOf

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 295 · function

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::IsDescendantOf(RelationTypeHandle RelationType,RowHandle Ancestor,bool bIncludeSelf)
```

Границы Ctags · строки 295–303

```
297 Объявляет — FQueryDescription::FHierarchyCondition Condition;
298 Записывает в Condition.RelationType значение RelationType
299 Записывает в Condition.ReferenceRow значение Ancestor
300 Записывает в Condition.bIncludeSelf значение bIncludeSelf
301 Вызывает Query->DescendantOfConditions.Add(Condition)
302 Возвращает *this
```

<a id="sym-1581278"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::IsAncestorOf

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 305 · function

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::IsAncestorOf(RelationTypeHandle RelationType,RowHandle Descendant,bool bIncludeSelf)
```

Границы Ctags · строки 305–313

```
307 Объявляет — FQueryDescription::FHierarchyCondition Condition;
308 Записывает в Condition.RelationType значение RelationType
309 Записывает в Condition.ReferenceRow значение Descendant
310 Записывает в Condition.bIncludeSelf значение bIncludeSelf
311 Вызывает Query->AncestorOfConditions.Add(Condition)
312 Возвращает *this
```

<a id="sym-1581279"></a>

## UE::Editor::DataStorage::Queries::IsSubjectOf

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 319 · function

```
FQueryDescription::FRelationPredicate UE::Editor::DataStorage::Queries::IsSubjectOf(RelationTypeHandle RelationType)
```

AST · строки 319–325

```
321 Объявляет — FQueryDescription::FRelationPredicate Pred;
322 Записывает в Pred.Type значение FQueryDescription::FRelationPredicate::EType::SubjectOf
323 Записывает в Pred.RelationType значение RelationType
324 Возвращает Pred
```

<a id="sym-1581280"></a>

## UE::Editor::DataStorage::Queries::IsSubjectOf

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 327 · function

```
FQueryDescription::FRelationPredicate UE::Editor::DataStorage::Queries::IsSubjectOf(RelationTypeHandle RelationType,RowHandle Object)
```

AST · строки 327–334

```
329 Объявляет — FQueryDescription::FRelationPredicate Pred;
330 Записывает в Pred.Type значение FQueryDescription::FRelationPredicate::EType::SubjectOf
331 Записывает в Pred.RelationType значение RelationType
332 Записывает в Pred.ReferenceRow значение Object
333 Возвращает Pred
```

<a id="sym-1581281"></a>

## UE::Editor::DataStorage::Queries::IsObjectOf

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 336 · function

```
FQueryDescription::FRelationPredicate UE::Editor::DataStorage::Queries::IsObjectOf(RelationTypeHandle RelationType)
```

AST · строки 336–342

```
338 Объявляет — FQueryDescription::FRelationPredicate Pred;
339 Записывает в Pred.Type значение FQueryDescription::FRelationPredicate::EType::ObjectOf
340 Записывает в Pred.RelationType значение RelationType
341 Возвращает Pred
```

<a id="sym-1581282"></a>

## UE::Editor::DataStorage::Queries::IsObjectOf

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 344 · function

```
FQueryDescription::FRelationPredicate UE::Editor::DataStorage::Queries::IsObjectOf(RelationTypeHandle RelationType,RowHandle Subject)
```

AST · строки 344–351

```
346 Объявляет — FQueryDescription::FRelationPredicate Pred;
347 Записывает в Pred.Type значение FQueryDescription::FRelationPredicate::EType::ObjectOf
348 Записывает в Pred.RelationType значение RelationType
349 Записывает в Pred.ReferenceRow значение Subject
350 Возвращает Pred
```

<a id="sym-1581283"></a>

## UE::Editor::DataStorage::Queries::IsDescendantOf

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 353 · function

```
FQueryDescription::FRelationPredicate UE::Editor::DataStorage::Queries::IsDescendantOf(RelationTypeHandle RelationType,RowHandle Ancestor,bool bIncludeSelf)
```

AST · строки 353–361

```
355 Объявляет — FQueryDescription::FRelationPredicate Pred;
356 Записывает в Pred.Type значение FQueryDescription::FRelationPredicate::EType::DescendantOf
357 Записывает в Pred.RelationType значение RelationType
358 Записывает в Pred.ReferenceRow значение Ancestor
359 Записывает в Pred.bIncludeSelf значение bIncludeSelf
360 Возвращает Pred
```

<a id="sym-1581284"></a>

## UE::Editor::DataStorage::Queries::IsAncestorOf

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 363 · function

```
FQueryDescription::FRelationPredicate UE::Editor::DataStorage::Queries::IsAncestorOf(RelationTypeHandle RelationType,RowHandle Descendant,bool bIncludeSelf)
```

AST · строки 363–371

```
365 Объявляет — FQueryDescription::FRelationPredicate Pred;
366 Записывает в Pred.Type значение FQueryDescription::FRelationPredicate::EType::AncestorOf
367 Записывает в Pred.RelationType значение RelationType
368 Записывает в Pred.ReferenceRow значение Descendant
369 Записывает в Pred.bIncludeSelf значение bIncludeSelf
370 Возвращает Pred
```

<a id="sym-1581285"></a>

## UE::Editor::DataStorage::Queries::__anoncc1e9fd60111::AddPredicateToDescription

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 380 · function

```
void UE::Editor::DataStorage::Queries::__anoncc1e9fd60111::AddPredicateToDescription(FQueryDescription & Desc,const FQueryDescription::FRelationPredicate & Pred)
```

AST · строки 380–422

```
382 Операция — using EType = FQueryDescription::FRelationPredicate::EType;
383 Выбор ветви — switch (Pred.Type)
385   Ветка EType::SubjectOf
387     Объявляет — FQueryDescription::FRelationCondition Cond;
388     Записывает в Cond.RelationType значение Pred.RelationType
389     Записывает в Cond.Role значение FQueryDescription::ERelationRole::Subject
390     Записывает в Cond.TargetRow значение Pred.ReferenceRow
391     Вызывает Desc.RelationConditions.Add(Cond)
392     Выходит из ближайшего цикла или switch — break;
394   Ветка EType::ObjectOf
396     Объявляет — FQueryDescription::FRelationCondition Cond;
397     Записывает в Cond.RelationType значение Pred.RelationType
398     Записывает в Cond.Role значение FQueryDescription::ERelationRole::Object
399     Записывает в Cond.TargetRow значение Pred.ReferenceRow
400     Вызывает Desc.RelationConditions.Add(Cond)
401     Выходит из ближайшего цикла или switch — break;
403   Ветка EType::DescendantOf
405     Объявляет — FQueryDescription::FHierarchyCondition Cond;
406     Записывает в Cond.RelationType значение Pred.RelationType
407     Записывает в Cond.ReferenceRow значение Pred.ReferenceRow
408     Записывает в Cond.bIncludeSelf значение Pred.bIncludeSelf
409     Вызывает Desc.DescendantOfConditions.Add(Cond)
410     Выходит из ближайшего цикла или switch — break;
412   Ветка EType::AncestorOf
414     Объявляет — FQueryDescription::FHierarchyCondition Cond;
415     Записывает в Cond.RelationType значение Pred.RelationType
416     Записывает в Cond.ReferenceRow значение Pred.ReferenceRow
417     Записывает в Cond.bIncludeSelf значение Pred.bIncludeSelf
418     Вызывает Desc.AncestorOfConditions.Add(Cond)
419     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1581286"></a>

## UE::Editor::DataStorage::Queries::operator &&

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 425 · function

```
FQueryExpression UE::Editor::DataStorage::Queries::operator &&(FColumnBase Lhs,const FQueryDescription::FRelationPredicate & Rhs)
```

AST · строки 425–431

```
427 Объявляет — FQueryExpression Result;
428 Записывает в Result.ColumnConditions значение FConditions(Lhs)
429 Вызывает Result.RelationAtoms.Add(Rhs)
430 Возвращает Result
```

<a id="sym-1581287"></a>

## UE::Editor::DataStorage::Queries::operator &&

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 433 · function

```
FQueryExpression UE::Editor::DataStorage::Queries::operator &&(const FQueryDescription::FRelationPredicate & Lhs,FColumnBase Rhs)
```

AST · строки 433–439

```
435 Объявляет — FQueryExpression Result;
436 Вызывает Result.RelationAtoms.Add(Lhs)
437 Записывает в Result.ColumnConditions значение FConditions(Rhs)
438 Возвращает Result
```

<a id="sym-1581288"></a>

## UE::Editor::DataStorage::Queries::operator &&

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 441 · function

```
FQueryExpression UE::Editor::DataStorage::Queries::operator &&(const FConditions & Lhs,const FQueryDescription::FRelationPredicate & Rhs)
```

AST · строки 441–447

```
443 Объявляет — FQueryExpression Result;
444 Записывает в Result.ColumnConditions значение Lhs
445 Вызывает Result.RelationAtoms.Add(Rhs)
446 Возвращает Result
```

<a id="sym-1581289"></a>

## UE::Editor::DataStorage::Queries::operator &&

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 449 · function

```
FQueryExpression UE::Editor::DataStorage::Queries::operator &&(const FQueryDescription::FRelationPredicate & Lhs,const FConditions & Rhs)
```

AST · строки 449–455

```
451 Объявляет — FQueryExpression Result;
452 Вызывает Result.RelationAtoms.Add(Lhs)
453 Записывает в Result.ColumnConditions значение Rhs
454 Возвращает Result
```

<a id="sym-1581290"></a>

## UE::Editor::DataStorage::Queries::operator &&

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 457 · function

```
FQueryExpression UE::Editor::DataStorage::Queries::operator &&(const FQueryDescription::FRelationPredicate & Lhs,const FQueryDescription::FRelationPredicate & Rhs)
```

AST · строки 457–463

```
459 Объявляет — FQueryExpression Result;
460 Вызывает Result.RelationAtoms.Add(Lhs)
461 Вызывает Result.RelationAtoms.Add(Rhs)
462 Возвращает Result
```

<a id="sym-1581291"></a>

## UE::Editor::DataStorage::Queries::operator &&

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 465 · function

```
FQueryExpression UE::Editor::DataStorage::Queries::operator &&(FQueryExpression Lhs,const FQueryDescription::FRelationPredicate & Rhs)
```

AST · строки 465–469

```
467 Вызывает Lhs.RelationAtoms.Add(Rhs)
468 Возвращает Lhs
```

<a id="sym-1581292"></a>

## UE::Editor::DataStorage::Queries::operator &&

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 471 · function

```
FQueryExpression UE::Editor::DataStorage::Queries::operator &&(FQueryExpression Lhs,FColumnBase Rhs)
```

AST · строки 471–482

```
473 Если (Lhs.ColumnConditions.IsSet())
475   Записывает в Lhs.ColumnConditions значение Lhs.ColumnConditions.GetValue() && Rhs
477 Иначе
479   Записывает в Lhs.ColumnConditions значение FConditions(Rhs)
481 Возвращает Lhs
```

<a id="sym-1581293"></a>

## UE::Editor::DataStorage::Queries::operator &&

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 484 · function

```
FQueryExpression UE::Editor::DataStorage::Queries::operator &&(FQueryExpression Lhs,const FConditions & Rhs)
```

AST · строки 484–495

```
486 Если (Lhs.ColumnConditions.IsSet())
488   Записывает в Lhs.ColumnConditions значение Lhs.ColumnConditions.GetValue() && Rhs
490 Иначе
492   Записывает в Lhs.ColumnConditions значение Rhs
494 Возвращает Lhs
```

<a id="sym-1581294"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::DependsOn

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 497 · function

```
FDependency UE::Editor::DataStorage::Queries::FSimpleQuery::DependsOn()
```

AST · строки 497–500

```
499 Возвращает FDependency{ Query }
```

<a id="sym-1581295"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::Compile

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 502 · function

```
FQueryDescription && UE::Editor::DataStorage::Queries::FSimpleQuery::Compile()
```

Границы Ctags · строки 502–529

```
504 Вызывает Query->Callback.BeforeGroups.Shrink()
505 Вызывает Query->Callback.AfterGroups.Shrink()
506 Вызывает Query->SelectionTypes.Shrink()
507 Вызывает Query->SelectionAccessTypes.Shrink()
508 Перебор — for (FColumnMetaData& Metadata : Query->SelectionMetaData)
510   Вызывает Metadata.Shrink()
512 Вызывает Query->SelectionMetaData.Shrink()
513 Вызывает Query->ConditionTypes.Shrink()
514 Вызывает Query->ConditionOperators.Shrink()
515 Вызывает Query->DynamicConditionDescriptions.Shrink()
516 Вызывает Query->DynamicConditionOperations.Shrink()
517 Вызывает Query->DynamicSelectionAccessTypes.Shrink()
518 Вызывает Query->DynamicSelectionMetaData.Shrink()
519 Вызывает Query->DynamicSelectionTypes.Shrink()
520 Вызывает Query->DependencyTypes.Shrink()
521 Вызывает Query->DependencyFlags.Shrink()
522 Вызывает Query->CachedDependencies.Shrink()
523 Вызывает Query->Subqueries.Shrink()
524 Вызывает Query->MetaData.Shrink()
525 Вызывает Query->RelationConditions.Shrink()
526 Вызывает Query->DescendantOfConditions.Shrink()
527 Вызывает Query->AncestorOfConditions.Shrink()
528 Возвращает MoveTemp(*Query)
```

<a id="sym-1581296"></a>

## UE::Editor::DataStorage::Queries::FProcessor::FProcessor

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 535 · function

```
UE::Editor::DataStorage::Queries::FProcessor::FProcessor(EQueryTickPhase Phase,FName Group)
```

AST · строки 535–538

```
536 Инициализирует — : Phase(Phase) , Group(Group)
538 Пустое тело функции.
```

<a id="sym-1581297"></a>

## UE::Editor::DataStorage::Queries::FProcessor::SetPhase

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 540 · function

```
FProcessor & UE::Editor::DataStorage::Queries::FProcessor::SetPhase(EQueryTickPhase NewPhase)
```

Границы Ctags · строки 540–544

```
542 Записывает в Phase значение NewPhase
543 Возвращает *this
```

<a id="sym-1581298"></a>

## UE::Editor::DataStorage::Queries::FProcessor::SetGroup

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 546 · function

```
FProcessor & UE::Editor::DataStorage::Queries::FProcessor::SetGroup(FName GroupName)
```

Границы Ctags · строки 546–550

```
548 Записывает в Group значение GroupName
549 Возвращает *this
```

<a id="sym-1581299"></a>

## UE::Editor::DataStorage::Queries::FProcessor::SetBeforeGroup

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 552 · function

```
FProcessor & UE::Editor::DataStorage::Queries::FProcessor::SetBeforeGroup(FName GroupName)
```

Границы Ctags · строки 552–556

```
554 Записывает в BeforeGroup значение GroupName
555 Возвращает *this
```

<a id="sym-1581300"></a>

## UE::Editor::DataStorage::Queries::FProcessor::SetAfterGroup

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 558 · function

```
FProcessor & UE::Editor::DataStorage::Queries::FProcessor::SetAfterGroup(FName GroupName)
```

Границы Ctags · строки 558–562

```
560 Записывает в AfterGroup значение GroupName
561 Возвращает *this
```

<a id="sym-1581301"></a>

## UE::Editor::DataStorage::Queries::FProcessor::SetExecutionMode

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 564 · function

```
FProcessor & UE::Editor::DataStorage::Queries::FProcessor::SetExecutionMode(EExecutionMode Mode)
```

Границы Ctags · строки 564–568

```
566 Записывает в ExecutionMode значение Mode
567 Возвращает *this
```

<a id="sym-1581302"></a>

## UE::Editor::DataStorage::Queries::FProcessor::MakeActivatable

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 570 · function

```
FProcessor & UE::Editor::DataStorage::Queries::FProcessor::MakeActivatable(FName Name)
```

Границы Ctags · строки 570–574

```
572 Записывает в ActivationName значение Name
573 Возвращает *this
```

<a id="sym-1581303"></a>

## UE::Editor::DataStorage::Queries::FProcessor::BatchModifications

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 576 · function

```
FProcessor & UE::Editor::DataStorage::Queries::FProcessor::BatchModifications(bool bBatch)
```

Границы Ctags · строки 576–580

```
578 Записывает в bBatchModifications значение bBatch
579 Возвращает *this
```

<a id="sym-1581304"></a>

## UE::Editor::DataStorage::Queries::FObserver::FObserver

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 586 · function

```
UE::Editor::DataStorage::Queries::FObserver::FObserver(EEvent MonitorForEvent,const UScriptStruct * MonitoredColumn)
```

AST · строки 586–589

```
587 Инициализирует — : Monitor(MonitoredColumn) , Event(MonitorForEvent)
589 Пустое тело функции.
```

<a id="sym-1581305"></a>

## UE::Editor::DataStorage::Queries::FObserver::SetEvent

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 591 · function

```
FObserver & UE::Editor::DataStorage::Queries::FObserver::SetEvent(EEvent MonitorForEvent)
```

Границы Ctags · строки 591–595

```
593 Записывает в Event значение MonitorForEvent
594 Возвращает *this
```

<a id="sym-1581306"></a>

## UE::Editor::DataStorage::Queries::FObserver::SetMonitoredColumn

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 597 · function

```
FObserver & UE::Editor::DataStorage::Queries::FObserver::SetMonitoredColumn(const UScriptStruct * MonitoredColumn)
```

Границы Ctags · строки 597–601

```
599 Записывает в Monitor значение MonitoredColumn
600 Возвращает *this
```

<a id="sym-1581307"></a>

## UE::Editor::DataStorage::Queries::FObserver::SetExecutionMode

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 603 · function

```
FObserver & UE::Editor::DataStorage::Queries::FObserver::SetExecutionMode(EExecutionMode Mode)
```

Границы Ctags · строки 603–607

```
605 Записывает в ExecutionMode значение Mode
606 Возвращает *this
```

<a id="sym-1581308"></a>

## UE::Editor::DataStorage::Queries::FObserver::MakeActivatable

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 609 · function

```
FObserver & UE::Editor::DataStorage::Queries::FObserver::MakeActivatable(FName Name)
```

Границы Ctags · строки 609–613

```
611 Записывает в ActivationName значение Name
612 Возвращает *this
```

<a id="sym-1581309"></a>

## UE::Editor::DataStorage::Queries::FPhaseAmble::FPhaseAmble

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 620 · function

```
UE::Editor::DataStorage::Queries::FPhaseAmble::FPhaseAmble(ELocation InLocation,EQueryTickPhase InPhase)
```

AST · строки 620–623

```
621 Инициализирует — : Phase(InPhase) , Location(InLocation)
623 Пустое тело функции.
```

<a id="sym-1581310"></a>

## UE::Editor::DataStorage::Queries::FPhaseAmble::SetLocation

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 625 · function

```
FPhaseAmble & UE::Editor::DataStorage::Queries::FPhaseAmble::SetLocation(ELocation NewLocation)
```

Границы Ctags · строки 625–629

```
627 Записывает в Location значение NewLocation
628 Возвращает *this
```

<a id="sym-1581311"></a>

## UE::Editor::DataStorage::Queries::FPhaseAmble::SetPhase

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 631 · function

```
FPhaseAmble & UE::Editor::DataStorage::Queries::FPhaseAmble::SetPhase(EQueryTickPhase NewPhase)
```

Границы Ctags · строки 631–635

```
633 Записывает в Phase значение NewPhase
634 Возвращает *this
```

<a id="sym-1581312"></a>

## UE::Editor::DataStorage::Queries::FPhaseAmble::SetExecutionMode

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 637 · function

```
FPhaseAmble & UE::Editor::DataStorage::Queries::FPhaseAmble::SetExecutionMode(EExecutionMode Mode)
```

Границы Ctags · строки 637–641

```
639 Записывает в ExecutionMode значение Mode
640 Возвращает *this
```

<a id="sym-1581313"></a>

## UE::Editor::DataStorage::Queries::FPhaseAmble::MakeActivatable

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 643 · function

```
FPhaseAmble & UE::Editor::DataStorage::Queries::FPhaseAmble::MakeActivatable(FName Name)
```

Границы Ctags · строки 643–647

```
645 Записывает в ActivationName значение Name
646 Возвращает *this
```

<a id="sym-1581314"></a>

## UE::Editor::DataStorage::Queries::FQueryConditionQuery::DependsOn

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 654 · function

```
FDependency UE::Editor::DataStorage::Queries::FQueryConditionQuery::DependsOn()
```

AST · строки 654–657

```
656 Возвращает FDependency{ Query }
```

<a id="sym-1581315"></a>

## UE::Editor::DataStorage::Queries::FQueryConditionQuery::Compile

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 659 · function

```
FQueryDescription && UE::Editor::DataStorage::Queries::FQueryConditionQuery::Compile()
```

Возвращает результат MoveTemp с аргументами *Query. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 659–662

```
661 Возвращает MoveTemp(*Query)
```

<a id="sym-1581316"></a>

## UE::Editor::DataStorage::Queries::FQueryConditionQuery::FQueryConditionQuery

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 664 · function

```
UE::Editor::DataStorage::Queries::FQueryConditionQuery::FQueryConditionQuery(FQueryDescription * InQuery)
```

AST · строки 664–668

```
665 Инициализирует — : Query(InQuery)
666 Пустое тело функции.
```

<a id="sym-1581317"></a>

## UE::Editor::DataStorage::Queries::Select::Select

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 670 · function

```
UE::Editor::DataStorage::Queries::Select::Select()
```

Выполняет присваивание Query.Action из FQueryDescription::EActionType::Select. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 670–673

```
672 Записывает в Query.Action значение FQueryDescription::EActionType::Select
```

<a id="sym-1581318"></a>

## UE::Editor::DataStorage::Queries::Select::ReadOnly

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 675 · function

```
Select & UE::Editor::DataStorage::Queries::Select::ReadOnly(const UScriptStruct * Target)
```

Границы Ctags · строки 675–683

```
677 Вызывает checkf(Target, TEXT("The Select section in the Typed Elements query builder doesn't support nullptrs as Read-Only input."))
678 Вызывает Query.SelectionTypes.Emplace(Target)
679 Вызывает Query.SelectionAccessTypes.Emplace(EQueryAccessType::ReadOnly)
680 Вызывает Query.SelectionMetaData.Emplace(Target, FColumnMetaData::EFlags::None)
682 Возвращает *this
```

<a id="sym-1581319"></a>

## UE::Editor::DataStorage::Queries::Select::ReadOnly

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 685 · function

```
Select & UE::Editor::DataStorage::Queries::Select::ReadOnly(TConstArrayView<const UScriptStruct * > Targets)
```

Границы Ctags · строки 685–697

```
687 Объявляет — int32 NewCount = Query.SelectionTypes.Num() + Targets.Num();
688 Вызывает Query.SelectionTypes.Reserve(NewCount)
689 Вызывает Query.SelectionAccessTypes.Reserve(NewCount)
690 Вызывает Query.SelectionMetaData.Reserve(NewCount)
692 Перебор — for (const UScriptStruct* Target : Targets)
694   Вызывает ReadOnly(Target)
696 Возвращает *this
```

<a id="sym-1581320"></a>

## UE::Editor::DataStorage::Queries::Select::ReadOnly

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 699 · function

```
Select & UE::Editor::DataStorage::Queries::Select::ReadOnly(const FDynamicColumnDescription & Description)
```

Границы Ctags · строки 699–705

```
701 Вызывает Query.DynamicSelectionTypes.Emplace(Description)
702 Вызывает Query.DynamicSelectionAccessTypes.Emplace(EQueryAccessType::ReadOnly)
703 Вызывает Query.DynamicSelectionMetaData.Emplace(FColumnMetaData::EFlags::None)
704 Возвращает *this
```

<a id="sym-1581321"></a>

## UE::Editor::DataStorage::Queries::Select::ReadOnly

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 707 · function

```
Select & UE::Editor::DataStorage::Queries::Select::ReadOnly(const UScriptStruct * Target,EOptional Optional)
```

Границы Ctags · строки 707–717

```
709 Вызывает checkf(Target, TEXT("The Select section in the Typed Elements query builder doesn't support nullptrs as Read-Only input."))
710 Вызывает Query.SelectionTypes.Emplace(Target)
711 Вызывает Query.SelectionAccessTypes.Emplace(Optional == EOptional::Yes ? EQueryAccessType::OptionalReadOnly : EQueryAccessType::ReadOnly)
714 Вызывает Query.SelectionMetaData.Emplace(Target, FColumnMetaData::EFlags::None)
716 Возвращает *this
```

<a id="sym-1581322"></a>

## UE::Editor::DataStorage::Queries::Select::ReadOnly

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 719 · function

```
Select & UE::Editor::DataStorage::Queries::Select::ReadOnly(TConstArrayView<const UScriptStruct * > Targets,EOptional Optional)
```

Границы Ctags · строки 719–731

```
721 Объявляет — int32 NewCount = Query.SelectionTypes.Num() + Targets.Num();
722 Вызывает Query.SelectionTypes.Reserve(NewCount)
723 Вызывает Query.SelectionAccessTypes.Reserve(NewCount)
724 Вызывает Query.SelectionMetaData.Reserve(NewCount)
726 Перебор — for (const UScriptStruct* Target : Targets)
728   Вызывает ReadOnly(Target, Optional)
730 Возвращает *this
```

<a id="sym-1581323"></a>

## UE::Editor::DataStorage::Queries::Select::ReadWrite

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 733 · function

```
Select & UE::Editor::DataStorage::Queries::Select::ReadWrite(const UScriptStruct * Target)
```

Границы Ctags · строки 733–740

```
735 Вызывает checkf(Target, TEXT("The Select section in the Typed Elements query builder doesn't support nullptrs as Read/Write input."))
736 Вызывает Query.SelectionTypes.Emplace(Target)
737 Вызывает Query.SelectionAccessTypes.Emplace(EQueryAccessType::ReadWrite)
738 Вызывает Query.SelectionMetaData.Emplace(Target, FColumnMetaData::EFlags::IsMutable)
739 Возвращает *this
```

<a id="sym-1581324"></a>

## UE::Editor::DataStorage::Queries::Select::ReadWrite

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 742 · function

```
Select & UE::Editor::DataStorage::Queries::Select::ReadWrite(TConstArrayView<const UScriptStruct * > Targets)
```

Границы Ctags · строки 742–754

```
744 Объявляет — int32 NewCount = Query.SelectionTypes.Num() + Targets.Num();
745 Вызывает Query.SelectionTypes.Reserve(NewCount)
746 Вызывает Query.SelectionAccessTypes.Reserve(NewCount)
747 Вызывает Query.SelectionMetaData.Reserve(NewCount)
749 Перебор — for (const UScriptStruct* Target : Targets)
751   Вызывает ReadWrite(Target)
753 Возвращает *this
```

<a id="sym-1581325"></a>

## UE::Editor::DataStorage::Queries::Select::ReadWrite

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 756 · function

```
Select & UE::Editor::DataStorage::Queries::Select::ReadWrite(const FDynamicColumnDescription & Description)
```

Границы Ctags · строки 756–765

```
758 Если (ensureMsgf(!Description.Identifier.IsNone(), TEXT("Cannot pass special identifier None to select a specific dynamic column")))
760   Вызывает Query.DynamicSelectionTypes.Emplace(Description)
761   Вызывает Query.DynamicSelectionAccessTypes.Emplace(EQueryAccessType::ReadWrite)
762   Вызывает Query.DynamicSelectionMetaData.Emplace(FColumnMetaData::EFlags::IsMutable)
764 Возвращает *this
```

<a id="sym-1581326"></a>

## UE::Editor::DataStorage::Queries::Select::Where

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 767 · function

```
FSimpleQuery UE::Editor::DataStorage::Queries::Select::Where()
```

AST · строки 767–770

```
769 Возвращает FSimpleQuery{ &Query }
```

<a id="sym-1581327"></a>

## UE::Editor::DataStorage::Queries::Select::DependsOn

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 772 · function

```
FDependency UE::Editor::DataStorage::Queries::Select::DependsOn()
```

AST · строки 772–775

```
774 Возвращает FDependency{ &Query }
```

<a id="sym-1581328"></a>

## UE::Editor::DataStorage::Queries::Select::AccessesHierarchy

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 777 · function

```
Select & UE::Editor::DataStorage::Queries::Select::AccessesHierarchy(const FName & HierarchyName)
```

Границы Ctags · строки 777–781

```
779 Записывает в Query.Hierarchy значение HierarchyName
780 Возвращает *this
```

<a id="sym-1581329"></a>

## UE::Editor::DataStorage::Queries::Select::Where

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 783 · function

```
FQueryConditionQuery UE::Editor::DataStorage::Queries::Select::Where(Queries::FConditions Condition)
```

AST · строки 783–787

```
785 Вызывает Query.Conditions.Emplace(MoveTemp(Condition))
786 Возвращает FQueryConditionQuery(&Query)
```

<a id="sym-1581330"></a>

## UE::Editor::DataStorage::Queries::Select::Where

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 789 · function

```
FQueryConditionQuery UE::Editor::DataStorage::Queries::Select::Where(Queries::FQueryExpression Expression)
```

AST · строки 789–800

```
791 Если (Expression.ColumnConditions.IsSet())
793   Вызывает Query.Conditions.Emplace(MoveTemp(Expression.ColumnConditions.GetValue()))
795 Перебор — for (FQueryDescription::FRelationPredicate& Pred : Expression.RelationAtoms)
797   Вызывает AddPredicateToDescription(Query, Pred)
799 Возвращает FQueryConditionQuery(&Query)
```

<a id="sym-1581331"></a>

## UE::Editor::DataStorage::Queries::Select::Compile

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 802 · function

```
FQueryDescription && UE::Editor::DataStorage::Queries::Select::Compile()
```

Возвращает результат MoveTemp с аргументами Query. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 802–805

```
804 Возвращает MoveTemp(Query)
```

<a id="sym-1581332"></a>

## UE::Editor::DataStorage::Queries::Count::Count

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 812 · function

```
UE::Editor::DataStorage::Queries::Count::Count()
```

Выполняет присваивание Query.Action из FQueryDescription::EActionType::Count. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 812–815

```
814 Записывает в Query.Action значение FQueryDescription::EActionType::Count
```

<a id="sym-1581333"></a>

## UE::Editor::DataStorage::Queries::Count::Where

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 817 · function

```
FSimpleQuery UE::Editor::DataStorage::Queries::Count::Where()
```

AST · строки 817–820

```
819 Возвращает FSimpleQuery{ &Query }
```

<a id="sym-1581334"></a>

## UE::Editor::DataStorage::Queries::Count::DependsOn

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 822 · function

```
FDependency UE::Editor::DataStorage::Queries::Count::DependsOn()
```

AST · строки 822–825

```
824 Возвращает FDependency{ &Query }
```

<a id="sym-1581335"></a>

## UE::Editor::DataStorage::Queries::Private::Resolve

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 842 · function

```
EConflictResolution UE::Editor::DataStorage::Queries::Private::Resolve(EQueryAccessType First,EQueryAccessType Second)
```

AST с фрагментами · строки 842–865

```
844 Выбор ветви — switch (First)
846   Ветка EQueryAccessType::ReadWrite
849     Возвращает EConflictResolution::First
851   Ветка EQueryAccessType::ReadOnly
854     Возвращает Second == EQueryAccessType::ReadWrite ? EConflictResolution::Second : EConflictResolution::First
856   Ветка EQueryAccessType::OptionalReadOnly
859     Возвращает EConflictResolution::Second
861   Ветка default
862     Вызывает checkf(false, TEXT("Unknown EQueryAccessType value found when trying to resolve conditions."))
863     Возвращает EConflictResolution::Unknown
```

<a id="sym-1581336"></a>

## UE::Editor::DataStorage::Queries::Private::Resolve

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 867 · function

```
EConflictResolution UE::Editor::DataStorage::Queries::Private::Resolve(FQueryDescription::EOperatorType First,FQueryDescription::EOperatorType Second)
```

AST с фрагментами · строки 867–905

```
869 Выбор ветви — switch (First)
871   Ветка FQueryDescription::EOperatorType::SimpleAll
874     Возвращает Second == FQueryDescription::EOperatorType::SimpleNone ? EConflictResolution::Conflict : EConflictResolution::First
876   Ветка FQueryDescription::EOperatorType::SimpleAny
879     Если (Second == FQueryDescription::EOperatorType::SimpleNone)
881       Возвращает EConflictResolution::Conflict
883     Иначе
883       Если (Second == FQueryDescription::EOperatorType::SimpleAll)
885         Возвращает EConflictResolution::Second
888     Возвращает EConflictResolution::First
890   Ветка FQueryDescription::EOperatorType::SimpleNone
893     Возвращает Second != FQueryDescription::EOperatorType::SimpleNone ? EConflictResolution::Conflict : EConflictResolution::First
896   Ветка FQueryDescription::EOperatorType::SimpleOptional
899     Возвращает EConflictResolution::Second
901   Ветка default
902     Вызывает checkf(false, TEXT("Unknown EOperatorType value found when trying to resolve conditions."))
903     Возвращает EConflictResolution::Unknown
```

<a id="sym-1581337"></a>

## UE::Editor::DataStorage::Queries::Private::Resolve

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 907 · function

```
EConflictResolution UE::Editor::DataStorage::Queries::Private::Resolve(EQueryAccessType First,FQueryDescription::EOperatorType Second)
```

AST с фрагментами · строки 907–937

```
909 Выбор ветви — switch (First)
911   Ветка EQueryAccessType::ReadWrite
914     Возвращает Second == FQueryDescription::EOperatorType::SimpleNone ? EConflictResolution::Conflict : EConflictResolution::First
916   Ветка EQueryAccessType::ReadOnly
919     Возвращает Second == FQueryDescription::EOperatorType::SimpleNone ? EConflictResolution::Conflict : EConflictResolution::First
921   Ветка EQueryAccessType::OptionalReadOnly
924     Если (Second == FQueryDescription::EOperatorType::SimpleNone)
926       Возвращает EConflictResolution::Conflict
931     Возвращает Second == FQueryDescription::EOperatorType::SimpleOptional ? EConflictResolution::First : EConflictResolution::Second
933   Ветка default
934     Вызывает checkf(false, TEXT("Unknown EQueryAccessType value found when trying to resolve conditions."))
935     Возвращает EConflictResolution::Unknown
```

<a id="sym-1581338"></a>

## UE::Editor::DataStorage::Queries::Private::RemoveSelection

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 939 · function

```
void UE::Editor::DataStorage::Queries::Private::RemoveSelection(FQueryDescription & Query,int32 SelectionIndex,bool bDynamic)
```

AST · строки 939–953

```
941 Если (bDynamic)
943   Вызывает Query.DynamicSelectionAccessTypes.RemoveAt(SelectionIndex)
944   Вызывает Query.DynamicSelectionTypes.RemoveAt(SelectionIndex)
945   Вызывает Query.DynamicSelectionMetaData.RemoveAt(SelectionIndex)
947 Иначе
949   Вызывает Query.SelectionAccessTypes.RemoveAt(SelectionIndex)
950   Вызывает Query.SelectionTypes.RemoveAt(SelectionIndex)
951   Вызывает Query.SelectionMetaData.RemoveAt(SelectionIndex)
```

<a id="sym-1581339"></a>

## UE::Editor::DataStorage::Queries::Private::RemoveCondition

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 955 · function

```
void UE::Editor::DataStorage::Queries::Private::RemoveCondition(FQueryDescription & Query,int32 ConditionIndex,bool bDynamic)
```

AST · строки 955–967

```
957 Если (bDynamic)
959   Вызывает Query.DynamicConditionOperations.RemoveAt(ConditionIndex)
960   Вызывает Query.DynamicConditionDescriptions.RemoveAt(ConditionIndex)
962 Иначе
964   Вызывает Query.ConditionOperators.RemoveAt(ConditionIndex)
965   Вызывает Query.ConditionTypes.RemoveAt(ConditionIndex)
```

<a id="sym-1581340"></a>

## UE::Editor::DataStorage::Queries::Private::ResolveSelectDuplicate

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 970 · function

```
void UE::Editor::DataStorage::Queries::Private::ResolveSelectDuplicate(FQueryDescription & Query,int32 OriginalIndex,int32 DuplicateIndex,bool bDynamic)
```

AST с фрагментами · строки 970–998

```
972 Объявляет — EQueryAccessType OriginalAccessType = bDynamic ? Query.DynamicSelectionAccessTypes[OriginalIndex] : Query.SelectionAccessTypes[OriginalIndex];
975 Объявляет — EQueryAccessType DuplicateAccessType = bDynamic ? Query.DynamicSelectionAccessTypes[DuplicateIndex] : Query.SelectionAccessTypes[DuplicateIndex];
978 Выбор ветви — switch (Resolve(OriginalAccessType, DuplicateAccessType))
980   Ветка EConflictResolution::First
981     Вызывает RemoveSelection(Query, DuplicateIndex, bDynamic)
982     Выходит из ближайшего цикла или switch — break;
984   Ветка EConflictResolution::Second
985     Вызывает RemoveSelection(Query, OriginalIndex, bDynamic)
986     Выходит из ближайшего цикла или switch — break;
989   Ветка EConflictResolution::Conflict
990     Вызывает checkf(false, TEXT("Two Selects() cannot have a conflict as it only supports simple requirements, one of the queries is probably invalid."))
992   Ветка EConflictResolution::Unknown
993   Ветка default
995     Вызывает checkf(false, TEXT("Unknown EQueryAccessType value found when trying to merge queries."))
```

<a id="sym-1581341"></a>

## UE::Editor::DataStorage::Queries::Private::ResolveConditionDuplicate

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 1001 · function

```
bool UE::Editor::DataStorage::Queries::Private::ResolveConditionDuplicate(FQueryDescription & Query,int32 OriginalIndex,int32 DuplicateIndex,bool bDynamic,FText * OutErrorMessage)
```

AST с фрагментами · строки 1001–1035

```
1003 Объявляет — FQueryDescription::EOperatorType OriginalOperatorType = bDynamic ? Query.DynamicConditionOperations[OriginalIndex] : Query.ConditionTypes[OriginalIndex];
1006 Объявляет — FQueryDescription::EOperatorType DuplicateOperatorType = bDynamic ? Query.DynamicConditionOperations[DuplicateIndex] : Query.ConditionTypes[DuplicateIndex];
1010 Выбор ветви — switch (Resolve(OriginalOperatorType, DuplicateOperatorType))
1012   Ветка EConflictResolution::First
1013     Вызывает RemoveCondition(Query, DuplicateIndex, bDynamic)
1014     Возвращает true
1016   Ветка EConflictResolution::Second
1017     Вызывает RemoveCondition(Query, OriginalIndex, bDynamic)
1018     Возвращает true
1020   Ветка EConflictResolution::Conflict
1022     Если (OutErrorMessage)
1024       Записывает в *OutErrorMessage значение LOCTEXT("CannotMerge_ConditionConflict", "Cannot merge two queries if they contain the same requirement under conflicting conditions (None and All/Any)")
1028     Возвращает false
1029   Ветка EConflictResolution::Unknown
1030   Ветка default
1032     Вызывает checkf(false, TEXT("Unknown EOperatorType value found when trying to merge queries."))
1033     Возвращает false
```

<a id="sym-1581342"></a>

## UE::Editor::DataStorage::Queries::Private::ResolveConditionSelectionDuplicate

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 1038 · function

```
bool UE::Editor::DataStorage::Queries::Private::ResolveConditionSelectionDuplicate(FQueryDescription & Query,int32 SelectionIndex,int32 ConditionIndex,bool bDynamic,FText * OutErrorMessage)
```

AST с фрагментами · строки 1038–1071

```
1040 Объявляет — EQueryAccessType SelectionAccessType = bDynamic ? Query.DynamicSelectionAccessTypes[SelectionIndex] : Query.SelectionAccessTypes[SelectionIndex];
1042 Объявляет — FQueryDescription::EOperatorType ConditionOperatorType = bDynamic ? Query.DynamicConditionOperations[ConditionIndex] : Query.ConditionTypes[ConditionIndex];
1046 Выбор ветви — switch (Resolve(SelectionAccessType, ConditionOperatorType))
1048   Ветка EConflictResolution::First
1049     Вызывает RemoveCondition(Query, ConditionIndex, bDynamic)
1050     Возвращает true
1052   Ветка EConflictResolution::Second
1053     Вызывает RemoveSelection(Query, SelectionIndex, bDynamic)
1054     Возвращает true
1056   Ветка EConflictResolution::Conflict
1058     Если (OutErrorMessage)
1060       Записывает в *OutErrorMessage значение LOCTEXT("CannotMerge_SelectAndConditionConflict", "Cannot merge two queries if they contain conflicting requirements in the Select() and Where() clauses")
1063     Возвращает false
1065   Ветка EConflictResolution::Unknown
1066   Ветка default
1068     Вызывает checkf(false, TEXT("Unknown EOperatorType value found when trying to merge queries."))
1069     Возвращает false
```

<a id="sym-1581343"></a>

## UE::Editor::DataStorage::Queries::Private::ResolveDuplicatesInQuery

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 1074 · function

```
bool UE::Editor::DataStorage::Queries::Private::ResolveDuplicatesInQuery(FQueryDescription & Query,FText * OutErrorMessage)
```

AST · строки 1074–1179

```
1080 Цикл — for (int32 SelectionIndex = 0; SelectionIndex < Query.SelectionTypes.Num(); SelectionIndex++)
1084   Объявляет — int32 DuplicateIndex = Query.SelectionTypes.FindLastByPredicate([&Query, SelectionIndex](const TWeakObjectPtr<const UScriptStruct>& SelectionType) { return SelectionType == Query.SelectionTypes[SelectionIndex]; });
1089   Если (DuplicateIndex != INDEX_NONE && DuplicateIndex != SelectionIndex)
1091     Вызывает ResolveSelectDuplicate(Query, SelectionIndex, DuplicateIndex, false)
1095   Объявляет — int32 ConditionDuplicateIndex = Query.ConditionOperators.IndexOfByPredicate([&Query, SelectionIndex](const FQueryDescription::FOperator& Operator) { return Operator.Type == Query.SelectionTypes[SelectionIndex]; });
1100   Если (ConditionDuplicateIndex != INDEX_NONE)
1102     Если (!ResolveConditionSelectionDuplicate(Query, SelectionIndex, ConditionDuplicateIndex, false, OutErrorMessage))
1104       Возвращает false
1110 Цикл — for (int32 SelectionIndex = 0; SelectionIndex < Query.DynamicSelectionTypes.Num(); SelectionIndex++)
1114   Объявляет — int32 DuplicateIndex = Query.DynamicSelectionTypes.FindLastByPredicate([&Query, SelectionIndex](const FDynamicColumnDescription& Description) { return Description == Query.DynamicSelectionTypes[SelectionIndex]; });
1119   Если (DuplicateIndex != INDEX_NONE && DuplicateIndex != SelectionIndex)
1121     Вызывает ResolveSelectDuplicate(Query, SelectionIndex, DuplicateIndex, true)
1125   Объявляет — int32 ConditionDuplicateIndex = Query.DynamicConditionDescriptions.IndexOfByPredicate([&Query, SelectionIndex](const FDynamicColumnDescription& Description) { return Description == Query.DynamicSelectionTypes[SelectionIndex]; });
1130   Если (ConditionDuplicateIndex != INDEX_NONE)
1132     Если (!ResolveConditionSelectionDuplicate(Query, SelectionIndex, ConditionDuplicateIndex, true, OutErrorMessage))
1134       Возвращает false
1140 Цикл — for (int32 ConditionIndex = 0; ConditionIndex < Query.ConditionOperators.Num(); ConditionIndex++)
1145   Объявляет — int32 ConditionDuplicateIndex = Query.ConditionOperators.FindLastByPredicate([&Query, ConditionIndex](const FQueryDescription::FOperator& Operator) { return Operator.Type == Query.ConditionOperators[ConditionIndex].Type; });
1150   Если (ConditionDuplicateIndex != INDEX_NONE && ConditionDuplicateIndex != ConditionIndex)
1152     Если (!ResolveConditionDuplicate(Query, ConditionIndex, ConditionDuplicateIndex, false, OutErrorMessage))
1154       Возвращает false
1160 Цикл — for (int32 ConditionIndex = 0; ConditionIndex < Query.DynamicConditionDescriptions.Num(); ConditionIndex++)
1165   Объявляет — int32 ConditionDuplicateIndex = Query.DynamicConditionDescriptions.FindLastByPredicate([&Query, ConditionIndex](const FDynamicColumnDescription& Description) { return Description == Query.DynamicConditionDescriptions[ConditionIndex]; });
1170   Если (ConditionDuplicateIndex != INDEX_NONE && ConditionDuplicateIndex != ConditionIndex)
1172     Если (!ResolveConditionDuplicate(Query, ConditionIndex, ConditionDuplicateIndex, true, OutErrorMessage))
1174       Возвращает false
1178 Возвращает true
```

<a id="sym-1581344"></a>

## UE::Editor::DataStorage::Queries::Private::ResolveDuplicatesInQuery::__anoncc1e9fd60202

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 1085 · function

```
UE::Editor::DataStorage::Queries::Private::ResolveDuplicatesInQuery::__anoncc1e9fd60202(const TWeakObjectPtr<const UScriptStruct>& SelectionType)
```

Лямбда AST · строки 1085–1087

```
1084 Захват лямбды — [&Query, SelectionIndex]
1086 Возвращает SelectionType == Query.SelectionTypes[SelectionIndex]
```

<a id="sym-1581345"></a>

## UE::Editor::DataStorage::Queries::Private::ResolveDuplicatesInQuery::__anoncc1e9fd60302

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 1096 · function

```
UE::Editor::DataStorage::Queries::Private::ResolveDuplicatesInQuery::__anoncc1e9fd60302(const FQueryDescription::FOperator& Operator)
```

Лямбда AST · строки 1096–1098

```
1095 Захват лямбды — [&Query, SelectionIndex]
1097 Возвращает Operator.Type == Query.SelectionTypes[SelectionIndex]
```

<a id="sym-1581346"></a>

## UE::Editor::DataStorage::Queries::Private::ResolveDuplicatesInQuery::__anoncc1e9fd60402

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 1115 · function

```
UE::Editor::DataStorage::Queries::Private::ResolveDuplicatesInQuery::__anoncc1e9fd60402(const FDynamicColumnDescription& Description)
```

Лямбда AST · строки 1115–1117

```
1114 Захват лямбды — [&Query, SelectionIndex]
1116 Возвращает Description == Query.DynamicSelectionTypes[SelectionIndex]
```

<a id="sym-1581347"></a>

## UE::Editor::DataStorage::Queries::Private::ResolveDuplicatesInQuery::__anoncc1e9fd60502

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 1126 · function

```
UE::Editor::DataStorage::Queries::Private::ResolveDuplicatesInQuery::__anoncc1e9fd60502(const FDynamicColumnDescription& Description)
```

Лямбда AST · строки 1126–1128

```
1125 Захват лямбды — [&Query, SelectionIndex]
1127 Возвращает Description == Query.DynamicSelectionTypes[SelectionIndex]
```

<a id="sym-1581348"></a>

## UE::Editor::DataStorage::Queries::Private::ResolveDuplicatesInQuery::__anoncc1e9fd60602

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 1146 · function

```
UE::Editor::DataStorage::Queries::Private::ResolveDuplicatesInQuery::__anoncc1e9fd60602(const FQueryDescription::FOperator& Operator)
```

Лямбда AST · строки 1146–1148

```
1145 Захват лямбды — [&Query, ConditionIndex]
1147 Возвращает Operator.Type == Query.ConditionOperators[ConditionIndex].Type
```

<a id="sym-1581349"></a>

## UE::Editor::DataStorage::Queries::Private::ResolveDuplicatesInQuery::__anoncc1e9fd60702

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 1166 · function

```
UE::Editor::DataStorage::Queries::Private::ResolveDuplicatesInQuery::__anoncc1e9fd60702(const FDynamicColumnDescription& Description)
```

Лямбда AST · строки 1166–1168

```
1165 Захват лямбды — [&Query, ConditionIndex]
1167 Возвращает Description == Query.DynamicConditionDescriptions[ConditionIndex]
```

<a id="sym-1581350"></a>

## UE::Editor::DataStorage::Queries::Private::AreMergeablePrecheck

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 1182 · function

```
bool UE::Editor::DataStorage::Queries::Private::AreMergeablePrecheck(const FQueryDescription & Destination,const FQueryDescription & Source,FText * OutErrorMessage)
```

AST · строки 1182–1234

```
1184 Если (Destination.Callback.Function.IsSet() && Source.Callback.Function.IsSet())
1186   Если (OutErrorMessage)
1188     Записывает в *OutErrorMessage значение LOCTEXT("CannotMerge_Callbacks", "Cannot merge two queries if both contain a callback")
1190   Возвращает false
1194 Если ((Destination.Conditions && Source.ConditionTypes.Num()) || (Source.Conditions && Destination.ConditionTypes.Num()))
1196   Если (OutErrorMessage)
1198     Записывает в *OutErrorMessage значение LOCTEXT("CannotMerge_FConditions", "Cannot merge two queries if one of them uses the FConditionsSyntax and the other uses the legacy .All/.Any/.None syntax")
1201   Возвращает false
1204 Если (!Destination.MetaData.IsEmpty() && !Source.MetaData.IsEmpty())
1206   Если (OutErrorMessage)
1208     Записывает в *OutErrorMessage значение LOCTEXT("CannotMerge_Metadata", "Cannot merge two queries if they both contain metadata, since FMetaData currently does not support merging")
1211   Возвращает false
1217 Объявляет — auto HasAnyCondition = [](const FQueryDescription& QueryDescription) { return QueryDescription.ConditionTypes.FindByKey(FQueryDescription::EOperatorType::SimpleAny) || QueryDescription.DynamicConditionOperations.FindByKey(FQueryDescription::EOperatorType::SimpleAny); };
1223 Если (HasAnyCondition(Source) && HasAnyCondition(Destination))
1225   Если (OutErrorMessage)
1227     Записывает в *OutErrorMessage значение LOCTEXT("CannotMerge_Any", "Cannot merge two queries if they both .Any<> conditions, use the FConditions syntax instead to merge them properly")
1230   Возвращает false
1233 Возвращает true
```

<a id="sym-1581351"></a>

## UE::Editor::DataStorage::Queries::Private::AreMergeablePrecheck::__anoncc1e9fd60802

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 1218 · function

```
UE::Editor::DataStorage::Queries::Private::AreMergeablePrecheck::__anoncc1e9fd60802(const FQueryDescription& QueryDescription)
```

Лямбда AST · строки 1218–1221

```
1217 Захват лямбды — []
1219 Возвращает QueryDescription.ConditionTypes.FindByKey(FQueryDescription::EOperatorType::SimpleAny) || QueryDescription.DynamicConditionOperations.FindByKey(FQueryDescription::EOperatorType::SimpleAny)
```

<a id="sym-1581352"></a>

## UE::Editor::DataStorage::Queries::Private::MergeSelect

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 1237 · function

```
void UE::Editor::DataStorage::Queries::Private::MergeSelect(FQueryDescription & Destination,const FQueryDescription & Source)
```

AST · строки 1237–1246

```
1239 Вызывает Destination.SelectionTypes.Append(Source.SelectionTypes)
1240 Вызывает Destination.SelectionAccessTypes.Append(Source.SelectionAccessTypes)
1241 Вызывает Destination.SelectionMetaData.Append(Source.SelectionMetaData)
1243 Вызывает Destination.DynamicSelectionTypes.Append(Source.DynamicSelectionTypes)
1244 Вызывает Destination.DynamicSelectionAccessTypes.Append(Source.DynamicSelectionAccessTypes)
1245 Вызывает Destination.DynamicSelectionMetaData.Append(Source.DynamicSelectionMetaData)
```

<a id="sym-1581353"></a>

## UE::Editor::DataStorage::Queries::Private::MergeConditions

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 1249 · function

```
void UE::Editor::DataStorage::Queries::Private::MergeConditions(FQueryDescription & Destination,const FQueryDescription & Source)
```

AST · строки 1249–1256

```
1251 Вызывает Destination.ConditionOperators.Append(Source.ConditionOperators)
1252 Вызывает Destination.ConditionTypes.Append(Source.ConditionTypes)
1254 Вызывает Destination.DynamicConditionDescriptions.Append(Source.DynamicConditionDescriptions)
1255 Вызывает Destination.DynamicConditionOperations.Append(Source.DynamicConditionOperations)
```

<a id="sym-1581354"></a>

## UE::Editor::DataStorage::Queries::MergeQueries

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementQueryBuilder.cpp, строка 1259 · function

```
bool UE::Editor::DataStorage::Queries::MergeQueries(FQueryDescription & Destination,const FQueryDescription & Source,FText * OutErrorMessage)
```

AST · строки 1259–1308

```
1261 Если (!Private::AreMergeablePrecheck(Destination, Source, OutErrorMessage))
1263   Возвращает false
1267 Объявляет — FQueryDescription OriginalDestination = Destination;
1270 Записывает в Destination.Action значение Source.Action == FQueryDescription::EActionType::Select ? Source.Action : Destination.Action
1273 Если (Source.Callback.Function.IsSet())
1275   Записывает в Destination.Callback.Function значение Source.Callback.Function
1276   Записывает в Destination.bShouldBatchModifications значение Source.bShouldBatchModifications
1280 Вызывает Destination.ValueTags.Append(Source.ValueTags)
1281 Вызывает Destination.DependencyTypes.Append(Source.DependencyTypes)
1282 Вызывает Destination.DependencyFlags.Append(Source.DependencyFlags)
1283 Вызывает Destination.CachedDependencies.Append(Source.CachedDependencies)
1284 Вызывает Destination.Subqueries.Append(Source.Subqueries)
1287 Вызывает Private::MergeSelect(Destination, Source)
1290 Если (Destination.Conditions || Source.Conditions)
1292   Записывает в Destination.Conditions значение Destination.Conditions.Get(FConditions()) && Source.Conditions.Get(FConditions())
1294 Иначе
1296   Вызывает Private::MergeConditions(Destination, Source)
1300 Если (!Private::ResolveDuplicatesInQuery(Destination, OutErrorMessage))
1303   Записывает в Destination значение OriginalDestination
1304   Возвращает false
1307 Возвращает true
```

<a id="sym-1581355"></a>

## FTypedElementReferences::ReferenceTrackingEnabled

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRegistry.cpp, строка 26 · function

```
bool FTypedElementReferences::ReferenceTrackingEnabled()
```

Результат определяет оператор != для левого операнда TypedElementReferences::GEnableReferenceTracking и правого операнда 0.

AST · строки 26–29

```
28 Возвращает TypedElementReferences::GEnableReferenceTracking != 0
```

<a id="sym-1581356"></a>

## GetTypedElementRegistryInstance

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRegistry.cpp, строка 32 · function

```
TStrongObjectPtr<UTypedElementRegistry> & GetTypedElementRegistryInstance()
```

Границы Ctags · строки 32–36

```
34 Объявляет — static TStrongObjectPtr<UTypedElementRegistry> TypedElementRegistryInstance;
35 Возвращает TypedElementRegistryInstance
```

<a id="sym-1581357"></a>

## UTypedElementRegistry::UTypedElementRegistry

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRegistry.cpp, строка 38 · function

```
UTypedElementRegistry::UTypedElementRegistry()
```

AST · строки 38–47

```
40 Вызывает LLM_SCOPE(ELLMTag::EngineMisc)
41 Если (!HasAnyFlags(RF_ClassDefaultObject))
43   Вызывает FCoreDelegates::OnBeginFrame.AddUObject(this, &UTypedElementRegistry::OnBeginFrame)
44   Вызывает FCoreDelegates::OnEndFrame.AddUObject(this, &UTypedElementRegistry::OnEndFrame)
45   Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().AddUObject(this, &UTypedElementRegistry::OnPostGarbageCollect)
```

<a id="sym-1581358"></a>

## UTypedElementRegistry::Private_InitializeInstance

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRegistry.cpp, строка 49 · function

```
void UTypedElementRegistry::Private_InitializeInstance()
```

AST · строки 49–54

```
51 Объявляет — TStrongObjectPtr<UTypedElementRegistry>& Instance = GetTypedElementRegistryInstance();
52 Вызывает checkf(!Instance, TEXT("Instance was already initialized!"))
53 Вызывает Instance.Reset(NewObject<UTypedElementRegistry>())
```

<a id="sym-1581359"></a>

## UTypedElementRegistry::Private_ShutdownInstance

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRegistry.cpp, строка 56 · function

```
void UTypedElementRegistry::Private_ShutdownInstance()
```

AST · строки 56–60

```
58 Объявляет — TStrongObjectPtr<UTypedElementRegistry>& Instance = GetTypedElementRegistryInstance();
59 Вызывает Instance.Reset()
```

<a id="sym-1581360"></a>

## UTypedElementRegistry::GetInstance

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRegistry.cpp, строка 62 · function

```
UTypedElementRegistry * UTypedElementRegistry::GetInstance()
```

AST · строки 62–66

```
64 Объявляет — TStrongObjectPtr<UTypedElementRegistry>& Instance = GetTypedElementRegistryInstance();
65 Возвращает Instance.Get()
```

<a id="sym-1581361"></a>

## UTypedElementRegistry::FinishDestroy

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRegistry.cpp, строка 68 · function

```
void UTypedElementRegistry::FinishDestroy()
```

AST · строки 68–79

```
70 Объявляет — TStrongObjectPtr<UTypedElementRegistry>& Instance = GetTypedElementRegistryInstance();
71 Если (Instance.Get() == this)
73   Вызывает Instance.Reset()
76 Вызывает ProcessDeferredElementsToDestroy()
78 Вызывает Super::FinishDestroy()
```

<a id="sym-1581362"></a>

## UTypedElementRegistry::AddReferencedObjects

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRegistry.cpp, строка 81 · function

```
void UTypedElementRegistry::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 81–99

```
83 Вызывает Super::AddReferencedObjects(InThis, Collector)
85 Объявляет — UTypedElementRegistry* This = CastChecked<UTypedElementRegistry>(InThis);
87 Объявляет — UE::TReadScopeLock RegisteredElementTypesLock(This->RegisteredElementTypesRW);
89 Перебор — for (TUniquePtr<FRegisteredElementType>& RegisteredElementType : This->RegisteredElementTypes)
91   Если (RegisteredElementType)
93     Перебор — for (auto& InterfacesPair : RegisteredElementType->Interfaces)
95       Вызывает Collector.AddReferencedObject(InterfacesPair.Value)
```

<a id="sym-1581363"></a>

## UTypedElementRegistry::RegisterElementTypeImpl

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRegistry.cpp, строка 101 · function

```
void UTypedElementRegistry::RegisterElementTypeImpl(const FName InElementTypeName,TUniquePtr<FRegisteredElementType> && InRegisteredElementType)
```

AST · строки 101–122

```
105 Объявляет — FTypedHandleTypeId TypeId = InRegisteredElementType->GetDataTypeId();
106 Если (TypeId == 0)
108   Объявляет — static FCriticalSection NextTypeIdCS;
109   Объявляет — static FTypedHandleTypeId NextTypeId = 1;
111   Объявляет — FScopeLock NextTypeIdLock(&NextTypeIdCS);
113   Вызывает checkf(NextTypeId <= TypedHandleMaxTypeId, TEXT("Ran out of typed element type IDs!"))
115   Записывает в TypeId значение NextTypeId++
116   Вызывает InRegisteredElementType->SetDataTypeId(TypeId)
119 Записывает в InRegisteredElementType->TypeId значение TypeId
120 Записывает в InRegisteredElementType->TypeName значение InElementTypeName
121 Вызывает AddRegisteredElementType(MoveTemp(InRegisteredElementType))
```

<a id="sym-1581364"></a>

## UTypedElementRegistry::RegisterElementInterfaceImpl

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRegistry.cpp, строка 124 · function

```
void UTypedElementRegistry::RegisterElementInterfaceImpl(const FName InElementTypeName,UObject * InElementInterface,const TSubclassOf<UInterface> & InBaseInterfaceType,const bool InAllowOverride)
```

AST · строки 124–135

```
126 Вызывает LLM_SCOPE(ELLMTag::EngineMisc)
128 Вызывает checkf(InElementInterface->GetClass()->ImplementsInterface(InBaseInterfaceType), TEXT("Interface '%s' of type '%s' does not derive from '%s'!"), *InElementInterface->GetPathName(), *InElementInterface->GetClass()->GetName(), *InBaseInterfaceType->GetName())
130 Объявляет — FRegisteredElementType* RegisteredElementType = GetRegisteredElementTypeFromName(InElementTypeName);
131 Вызывает checkf(RegisteredElementType, TEXT("Element type '%s' has not been registered!"), *InElementTypeName.ToString())
133 Вызывает checkf(InAllowOverride || !RegisteredElementType->Interfaces.Contains(InBaseInterfaceType->GetFName()), TEXT("Element type '%s' has already registered an interface for '%s'!"), *InElementTypeName.ToString(), *InBaseInterfaceType->GetName())
134 Вызывает RegisteredElementType->Interfaces.Add(InBaseInterfaceType->GetFName(), ObjectPtrWrap(InElementInterface))
```

<a id="sym-1581365"></a>

## UTypedElementRegistry::GetElementInterfaceImpl

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRegistry.cpp, строка 137 · function

```
UObject * UTypedElementRegistry::GetElementInterfaceImpl(const FTypedHandleTypeId InElementTypeId,const TSubclassOf<UInterface> & InBaseInterfaceType) const
```

AST · строки 137–148

```
139 Если (!InElementTypeId)
141   Возвращает nullptr
144 Объявляет — FRegisteredElementType* RegisteredElementType = GetRegisteredElementTypeFromId(InElementTypeId);
145 Вызывает checkf(RegisteredElementType, TEXT("Element type ID '%d' has not been registered!"), InElementTypeId)
147 Возвращает RegisteredElementType->Interfaces.FindRef(InBaseInterfaceType->GetFName())
```

<a id="sym-1581366"></a>

## UTypedElementRegistry::ProcessDeferredElementsToDestroy

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRegistry.cpp, строка 150 · function

```
void UTypedElementRegistry::ProcessDeferredElementsToDestroy()
```

AST · строки 150–164

```
152 Вызывает OnProcessingDeferredElementsToDestroyDelegate.Broadcast()
154 Объявляет — UE::TReadScopeLock RegisteredElementTypesLock(RegisteredElementTypesRW);
156 Вызывает LLM_SCOPE(ELLMTag::EngineMisc)
157 Перебор — for (TUniquePtr<FRegisteredElementType>& RegisteredElementType : RegisteredElementTypes)
159   Если (RegisteredElementType)
161     Вызывает RegisteredElementType->ProcessDeferredElementsToRemove()
```

<a id="sym-1581367"></a>

## UTypedElementRegistry::ReleaseElementId

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRegistry.cpp, строка 166 · function

```
void UTypedElementRegistry::ReleaseElementId(FTypedElementId & InOutElementId)
```

AST · строки 166–180

```
168 Если (!InOutElementId)
170   Завершает вызов без значения
173 Объявляет — FRegisteredElementType* RegisteredElementType = GetRegisteredElementTypeFromId(InOutElementId.GetTypeId());
174 Вызывает checkf(RegisteredElementType, TEXT("Element type ID '%d' has not been registered!"), InOutElementId.GetTypeId())
176 Объявляет — const FTypedElementInternalData& ElementData = RegisteredElementType->GetDataForElement(InOutElementId.GetElementId());
177 Вызывает ElementData.ReleaseRef(INDEX_NONE)
179 Вызывает InOutElementId.Private_DestroyNoRef()
```

<a id="sym-1581368"></a>

## UTypedElementRegistry::GetElementHandle

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRegistry.cpp, строка 182 · function

```
FTypedElementHandle UTypedElementRegistry::GetElementHandle(const FTypedElementId & InElementId) const
```

AST · строки 182–196

```
184 Если (!InElementId)
186   Возвращает FTypedElementHandle()
189 Объявляет — FRegisteredElementType* RegisteredElementType = GetRegisteredElementTypeFromId(InElementId.GetTypeId());
190 Вызывает checkf(RegisteredElementType, TEXT("Element type ID '%d' has not been registered!"), InElementId.GetTypeId())
192 Объявляет — FTypedElementHandle ElementHandle;
193 Вызывает ElementHandle.Private_InitializeAddRef(RegisteredElementType->GetDataForElement(InElementId.GetElementId()))
195 Возвращает ElementHandle
```

<a id="sym-1581369"></a>

## UTypedElementRegistry::CreateElementList

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRegistry.cpp, строка 198 · function

```
FTypedElementListRef UTypedElementRegistry::CreateElementList(TArrayView<const FTypedElementId> InElementIds)
```

AST · строки 198–211

```
200 Объявляет — FTypedElementListRef ElementList = CreateElementList();
202 Перебор — for (const FTypedElementId& ElementId : InElementIds)
204   Если (FTypedElementHandle ElementHandle = GetElementHandle(ElementId))
206     Вызывает ElementList->Add(MoveTemp(ElementHandle))
210 Возвращает ElementList
```

<a id="sym-1581370"></a>

## UTypedElementRegistry::CreateElementList

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRegistry.cpp, строка 213 · function

```
FTypedElementListRef UTypedElementRegistry::CreateElementList(TArrayView<const FTypedElementHandle> InElementHandles)
```

AST · строки 213–218

```
215 Объявляет — FTypedElementListRef ElementList = CreateElementList();
216 Вызывает ElementList->Append(InElementHandles)
217 Возвращает ElementList
```

<a id="sym-1581371"></a>

## UTypedElementRegistry::RegistredElementTypesAndInterfacesToString

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRegistry.cpp, строка 220 · function

```
FString UTypedElementRegistry::RegistredElementTypesAndInterfacesToString() const
```

AST · строки 220–274

```
222 Объявляет — TArray<FString> Lines;
225 Объявляет — UE::TReadScopeLock RegisteredElementTypesLock(RegisteredElementTypesRW);
226 Вызывает Lines.Reserve(RegisteredElementTypesNameToId.Num())
229 Объявляет — FStringFormatOrderedArguments FormatArguments;
230 Вызывает FormatArguments.Add(GetPathName())
231 Вызывает Lines.Add(FString::Format(TEXT("Registred Type Elements and their Interfaces for the registry: {0}"), FormatArguments))
234 Перебор — for (const TPair<FName, FTypedHandleTypeId>& TypePair : RegisteredElementTypesNameToId)
236   Если (FRegisteredElementType* RegistredElementType = GetRegisteredElementTypeFromId(TypePair.Value))
238     Вызывает Lines.Reserve(RegistredElementType->Interfaces.Num() + 1 + Lines.Num())
240     Объявляет — FStringFormatOrderedArguments FormatArguments;
241     Вызывает FormatArguments.Add(TypePair.Key.ToString())
242     Вызывает Lines.Add(FString::Format(TEXT("	Type: {0}"), FormatArguments))
244     Перебор — for (auto& InterfacePair : RegistredElementType->Interfaces)
246       Объявляет — FStringFormatOrderedArguments FormatArguments;
247       Вызывает FormatArguments.Reserve(2)
248       Вызывает FormatArguments.Add(InterfacePair.Key.ToString())
249       Вызывает FormatArguments.Add(InterfacePair.Value->GetClass()->GetPathName())
250       Вызывает Lines.Add(FString::Format(TEXT("		Interface {0} is implemented by {1}"), FormatArguments))
255 Объявляет — FString Output;
256 Объявляет — int32 OutputSize = 0;
257 Перебор — for (const FString& Line : Lines)
259   Обновляет OutputSize операцией += с Line.Len()
261   Операция — ++OutputSize
264 Вызывает Output.Reserve(OutputSize)
265 Перебор — for (const FString& Line : Lines)
267   Обновляет Output операцией += с Line
268   Вызывает Output.AppendChar(TEXT('\n'))
271 Возвращает Output
```

<a id="sym-1581372"></a>

## UTypedElementRegistry::NotifyElementListPendingChanges

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRegistry.cpp, строка 276 · function

```
void UTypedElementRegistry::NotifyElementListPendingChanges()
```

AST · строки 276–328

```
283 Объявляет — FScopeLock ActiveElementListsLock(&ActiveElementListsCS);
284 Объявляет — TArray<FTypedElementList*> ElementListToNotify = ActiveElementLists.Array();
286 Объявляет — bool bHasListPotentialyChanged = false;
287 Перебор — for (FTypedElementList* ActiveElementList : ElementListToNotify)
289   Если (bHasListPotentialyChanged)
295     Если (ActiveElementLists.Contains(ActiveElementList))
297       Вызывает ActiveElementList->NotifyPendingChanges()
300   Иначе
302     Записывает в bHasListPotentialyChanged значение ActiveElementList->NotifyPendingChanges()
308 Объявляет — bool bHasListPotentialyChanged = false;
309 Объявляет — TArray<FScriptTypedElementList*> ElementListToNotify = ActiveScriptElementLists.Array();
310 Перебор — for (FScriptTypedElementList* ActiveElementList : ElementListToNotify)
312   Если (bHasListPotentialyChanged)
318     Если (ActiveScriptElementLists.Contains(ActiveElementList))
320       Вызывает ActiveElementList->NotifyPendingChanges()
323   Иначе
325     Записывает в bHasListPotentialyChanged значение ActiveElementList->NotifyPendingChanges()
```

<a id="sym-1581373"></a>

## UTypedElementRegistry::OnBeginFrame

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRegistry.cpp, строка 330 · function

```
void UTypedElementRegistry::OnBeginFrame()
```

AST · строки 330–335

```
333 Вызывает IncrementDisableElementDestructionOnGCCount()
334 Записывает в bIsWithinFrame значение true
```

<a id="sym-1581374"></a>

## UTypedElementRegistry::OnEndFrame

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRegistry.cpp, строка 337 · function

```
void UTypedElementRegistry::OnEndFrame()
```

AST · строки 337–348

```
339 Вызывает NotifyElementListPendingChanges()
340 Вызывает ProcessDeferredElementsToDestroy()
342 Если (bIsWithinFrame)
345   Вызывает DecrementDisableElementDestructionOnGCCount()
346   Записывает в bIsWithinFrame значение false
```

<a id="sym-1581375"></a>

## UTypedElementRegistry::OnPostGarbageCollect

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRegistry.cpp, строка 350 · function

```
void UTypedElementRegistry::OnPostGarbageCollect()
```

AST · строки 350–356

```
352 Если (DisableElementDestructionOnGCCount == 0)
354   Вызывает ProcessDeferredElementsToDestroy()
```

<a id="sym-1581376"></a>

## UE::Editor::DataStorage::FRowHandleArray::FRowHandleArray

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArray.cpp, строка 16 · function

```
UE::Editor::DataStorage::FRowHandleArray::FRowHandleArray(FRowHandleArrayView InRows)
```

AST · строки 16–22

```
17 Инициализирует — : bIsSorted(InRows.IsSorted()) , bIsUnique(InRows.IsUnique())
20 Вызывает Rows.AddUninitialized(InRows.Num())
21 Вызывает FMemory::Memcpy(Rows.GetData(), InRows.GetData(), InRows.NumBytes())
```

<a id="sym-1581377"></a>

## UE::Editor::DataStorage::FRowHandleArray::Num

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArray.cpp, строка 24 · function

```
int32 UE::Editor::DataStorage::FRowHandleArray::Num() const
```

Возвращает результат Rows.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает Rows.Num()
```

<a id="sym-1581378"></a>

## UE::Editor::DataStorage::FRowHandleArray::Reserve

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArray.cpp, строка 29 · function

```
void UE::Editor::DataStorage::FRowHandleArray::Reserve(int32 Count)
```

Передаёт управление Rows.Reserve с аргументами Count. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает Rows.Reserve(Count)
```

<a id="sym-1581379"></a>

## UE::Editor::DataStorage::FRowHandleArray::Shrink

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArray.cpp, строка 34 · function

```
void UE::Editor::DataStorage::FRowHandleArray::Shrink()
```

Передаёт управление Rows.Shrink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает Rows.Shrink()
```

<a id="sym-1581380"></a>

## UE::Editor::DataStorage::FRowHandleArray::Add

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArray.cpp, строка 39 · function

```
void UE::Editor::DataStorage::FRowHandleArray::Add(RowHandle Row,EFlags Guarantee)
```

AST · строки 39–44

```
41 Записывает в bIsSorted значение bIsSorted && (Rows.IsEmpty() || Rows.Last() <= Row)
42 Записывает в bIsUnique значение bIsUnique && (bIsSorted ? (Rows.IsEmpty() || Rows.Last() < Row) : (EnumHasAllFlags(Guarantee, EFlags::IsUnique)))
43 Вызывает Rows.Add(Row)
```

<a id="sym-1581381"></a>

## UE::Editor::DataStorage::FRowHandleArray::Append

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArray.cpp, строка 46 · function

```
void UE::Editor::DataStorage::FRowHandleArray::Append(TConstArrayView<RowHandle> AdditionalRows,EFlags Guarantee)
```

AST · строки 46–66

```
48 Если (!AdditionalRows.IsEmpty())
50   Если (!Rows.IsEmpty())
52     Объявляет — RowHandle CurrentLast = Rows.Last();
53     Объявляет — RowHandle FirstNew = *AdditionalRows.begin();
54     Записывает в bIsSorted значение bIsSorted && EnumHasAllFlags(Guarantee, EFlags::IsSorted) && (CurrentLast <= FirstNew)
55     Записывает в bIsUnique значение bIsSorted && bIsUnique && EnumHasAllFlags(Guarantee, EFlags::IsUnique) && (CurrentLast < FirstNew)
57   Иначе
59     Записывает в bIsSorted значение EnumHasAllFlags(Guarantee, EFlags::IsSorted)
60     Записывает в bIsUnique значение EnumHasAllFlags(Guarantee, EFlags::IsUnique)
63   Объявляет — int32 StartIndex = Rows.AddUninitialized(AdditionalRows.Num());
64   Вызывает FMemory::Memcpy(Rows.GetData() + StartIndex, AdditionalRows.GetData(), AdditionalRows.NumBytes())
```

<a id="sym-1581382"></a>

## UE::Editor::DataStorage::FRowHandleArray::Append

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArray.cpp, строка 68 · function

```
void UE::Editor::DataStorage::FRowHandleArray::Append(FRowHandleArrayView AdditionalRows)
```

AST · строки 68–88

```
70 Если (!AdditionalRows.IsEmpty())
72   Если (!Rows.IsEmpty())
74     Объявляет — RowHandle CurrentLast = Rows.Last();
75     Объявляет — RowHandle FirstNew = AdditionalRows.First();
76     Записывает в bIsSorted значение bIsSorted && AdditionalRows.IsSorted() && (CurrentLast <= FirstNew)
77     Записывает в bIsUnique значение bIsSorted && bIsUnique && AdditionalRows.IsUnique() && (CurrentLast < FirstNew)
79   Иначе
81     Записывает в bIsSorted значение AdditionalRows.IsSorted()
82     Записывает в bIsUnique значение AdditionalRows.IsUnique()
85   Объявляет — int32 StartIndex = Rows.AddUninitialized(AdditionalRows.Num());
86   Вызывает FMemory::Memcpy(Rows.GetData() + StartIndex, AdditionalRows.GetData(), AdditionalRows.NumBytes())
```

<a id="sym-1581383"></a>

## UE::Editor::DataStorage::FRowHandleArray::Remove

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArray.cpp, строка 90 · function

```
void UE::Editor::DataStorage::FRowHandleArray::Remove(RowHandle Row)
```

AST · строки 90–103

```
92 Если (bIsSorted)
94   Если (int32 Index = Algo::BinarySearch(Rows, Row); Index >= 0)
96     Вызывает Rows.RemoveAt(Index, EAllowShrinking::No)
99 Иначе
101   Вызывает Rows.RemoveSingleSwap(Row, EAllowShrinking::No)
```

<a id="sym-1581384"></a>

## UE::Editor::DataStorage::FRowHandleArray::Remove

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArray.cpp, строка 105 · function

```
void UE::Editor::DataStorage::FRowHandleArray::Remove(TConstArrayView<RowHandle> RowsToRemove)
```

AST · строки 105–124

```
107 Если (bIsSorted)
109   Перебор — for (RowHandle Row : RowsToRemove)
111     Если (int32 Index = Algo::BinarySearch(Rows, Row); Index >= 0)
113       Вызывает Rows.RemoveAt(Index, EAllowShrinking::No)
117 Иначе
119   Перебор — for (RowHandle Row : RowsToRemove)
121     Вызывает Rows.RemoveSingleSwap(Row, EAllowShrinking::No)
```

<a id="sym-1581385"></a>

## UE::Editor::DataStorage::FRowHandleArray::Remove

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArray.cpp, строка 126 · function

```
void UE::Editor::DataStorage::FRowHandleArray::Remove(FRowHandleArrayView RowsToRemove)
```

AST · строки 126–199

```
128 Если (bIsSorted && RowsToRemove.IsSorted() && !RowsToRemove.IsEmpty())
130   Объявляет — const RowHandle* RowsToRemoveIt = RowsToRemove.begin();
131   Объявляет — const RowHandle* RowsToRemoveEnd = RowsToRemove.end();
134   Объявляет — int32 StartIndex = -1;
135   Тело цикла — do
137     Записывает в StartIndex значение Algo::BinarySearch(Rows, *RowsToRemoveIt)
138     Операция — RowsToRemoveIt++
135   Условие продолжения — (StartIndex < 0 && RowsToRemoveIt < RowsToRemoveEnd)
141   Если (StartIndex >= 0)
143     Объявляет — int32 DeletedCount = 1;
144     Объявляет — RowHandle* RowsInsert = Rows.GetData() + StartIndex;
145     Объявляет — RowHandle* RowsIt = RowsInsert + 1;
146     Объявляет — RowHandle* RowsEnd = Rows.GetData() + Rows.Num();
150     Цикл — for (; RowsIt < RowsEnd; ++RowsIt)
154       Если (*RowsToRemoveIt < *RowsIt)
156         Цикл с условием — while (*RowsToRemoveIt < *RowsIt)
158           Операция — ++RowsToRemoveIt
160         Если (RowsToRemoveIt == RowsToRemoveEnd)
162           Выходит из ближайшего цикла или switch — break;
167       Если (*RowsToRemoveIt == *RowsIt)
169         Операция — RowsToRemoveIt++
170         Операция — DeletedCount++
172         Если (RowsToRemoveIt == RowsToRemoveEnd)
174           Операция — ++RowsIt
175           Выходит из ближайшего цикла или switch — break;
178       Иначе
180         Записывает в *RowsInsert++ значение *RowsIt
185     Цикл — for (; RowsIt < RowsEnd; ++RowsIt)
187       Записывает в *RowsInsert++ значение *RowsIt
191     Объявляет — int32 RemoveStartIndex = static_cast<int32>(RowsInsert - Rows.GetData());
192     Вызывает Rows.RemoveAt(RemoveStartIndex, DeletedCount, EAllowShrinking::No)
195 Иначе
197   Вызывает Remove(TConstArrayView<RowHandle>(RowsToRemove.GetData(), RowsToRemove.Num()))
```

<a id="sym-1581386"></a>

## UE::Editor::DataStorage::FRowHandleArray::Contains

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArray.cpp, строка 201 · function

```
bool UE::Editor::DataStorage::FRowHandleArray::Contains(RowHandle Row) const
```

AST · строки 201–204

```
203 Возвращает Find(Row) >= 0
```

<a id="sym-1581387"></a>

## UE::Editor::DataStorage::FRowHandleArray::Reset

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArray.cpp, строка 206 · function

```
void UE::Editor::DataStorage::FRowHandleArray::Reset(int32 NewSize)
```

Передаёт управление Rows.Reset с аргументами NewSize. Сам вызов записан как отдельная инструкция.

AST · строки 206–209

```
208 Вызывает Rows.Reset(NewSize)
```

<a id="sym-1581388"></a>

## UE::Editor::DataStorage::FRowHandleArray::Empty

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArray.cpp, строка 211 · function

```
void UE::Editor::DataStorage::FRowHandleArray::Empty(int32 Slack)
```

Передаёт управление Rows.Empty с аргументами Slack. Сам вызов записан как отдельная инструкция.

AST · строки 211–214

```
213 Вызывает Rows.Empty(Slack)
```

<a id="sym-1581389"></a>

## UE::Editor::DataStorage::FRowHandleArray::Sort

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArray.cpp, строка 216 · function

```
void UE::Editor::DataStorage::FRowHandleArray::Sort()
```

AST · строки 216–223

```
218 Если (!bIsSorted)
220   Вызывает RadixSort64(Rows.GetData(), Rows.Num())
221   Записывает в bIsSorted значение true
```

<a id="sym-1581390"></a>

## UE::Editor::DataStorage::FRowHandleArray::Sort

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArray.cpp, строка 225 · function

```
void UE::Editor::DataStorage::FRowHandleArray::Sort(TArrayView<RowHandle> ScratchBuffer)
```

AST · строки 225–237

```
228 Если (!bIsSorted)
230   Вызывает checkf(Rows.Num() <= ScratchBuffer.Num(), TEXT("The scratch buffer used for sorting a row handle array needs to contain at least %i entries."), Rows.Num())
234   Вызывает RadixSort64<ERadixSortBufferState::IsInitialized>(Rows.GetData(), ScratchBuffer.GetData(), Rows.Num())
235   Записывает в bIsSorted значение true
```

<a id="sym-1581391"></a>

## UE::Editor::DataStorage::FRowHandleArray::MakeUnique

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArray.cpp, строка 239 · function

```
void UE::Editor::DataStorage::FRowHandleArray::MakeUnique()
```

AST · строки 239–252

```
241 Если (!bIsUnique)
243   Вызывает Sort()
245   Объявляет — RowHandle* Begin = Rows.GetData();
246   Объявляет — RowHandle* End = Rows.GetData() + Rows.Num();
247   Объявляет — RowHandle* RemoveBegin = std::unique(Begin, End);
248   Вызывает Rows.RemoveAt(static_cast<int32>(std::distance(Rows.GetData(), RemoveBegin)), static_cast<int32>(std::distance(RemoveBegin, End)), EAllowShrinking::No)
250   Записывает в bIsUnique значение true
```

<a id="sym-1581392"></a>

## UE::Editor::DataStorage::FRowHandleArray::ReduceToDuplicates

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArray.cpp, строка 254 · function

```
void UE::Editor::DataStorage::FRowHandleArray::ReduceToDuplicates()
```

AST · строки 254–294

```
256 Операция — static_assert(InvalidRowHandle != std::numeric_limits<RowHandle>::max(), "FRowHandleArray::MakeIntersection() needs an unused value for the row handle and currently uses the max value of a RowHandle." "If InvalidRowHandle is ever changed to be this value, the unused value needs to be set to another value.");
260 Если (!bIsUnique && Rows.Num() > 1)
262   Вызывает Sort()
264   Объявляет — RowHandle* Insert = Rows.GetData();
265   Объявляет — RowHandle* Front = Rows.GetData();
266   Объявляет — RowHandle* Next = Rows.GetData() + 1;
267   Объявляет — RowHandle* End = Insert + Rows.Num();
270   Объявляет — RowHandle LastInsert = std::numeric_limits<RowHandle>::max();
272   Цикл — for (; Next != End; ++Next, ++Front)
274     Если (*Front == *Next && LastInsert != *Next)
276       Записывает в LastInsert значение *Next
277       Записывает в *Insert++ значение *Next
281   Если (Front != Insert)
283     Вызывает Rows.RemoveAt(static_cast<int32>(std::distance(Rows.GetData(), Insert)), static_cast<int32>(std::distance(Insert, End)), EAllowShrinking::No)
286   Записывает в bIsUnique значение true
288 Иначе
290   Вызывает Rows.Reset()
291   Записывает в bIsUnique значение true
292   Записывает в bIsSorted значение true
```

<a id="sym-1581393"></a>

## UE::Editor::DataStorage::FRowHandleArray::SortedMerge

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArray.cpp, строка 296 · function

```
void UE::Editor::DataStorage::FRowHandleArray::SortedMerge(FRowHandleArrayView AddedRows)
```

AST · строки 296–329

```
298 Если (Rows.IsEmpty())
300   Вызывает Rows.AddUninitialized(AddedRows.Num())
301   Вызывает FMemory::Memcpy(Rows.GetData(), AddedRows.GetData(), AddedRows.NumBytes())
302   Завершает вызов без значения
305 Вызывает Sort()
307 Если (!AddedRows.IsEmpty())
310   Если (bIsSorted && AddedRows.IsSorted())
312     Если (Rows.Last() <= *AddedRows.begin())
314       Записывает в bIsUnique значение bIsUnique && AddedRows.IsUnique() && Rows.Last() < *AddedRows.begin()
315       Объявляет — int32 StartIndex = Rows.AddUninitialized(AddedRows.Num());
316       Вызывает FMemory::Memcpy(Rows.GetData() + StartIndex, AddedRows.GetData(), AddedRows.NumBytes())
317       Завершает вызов без значения
319     Иначе
319       Если (AddedRows.Last() <= *Rows.begin())
321         Записывает в bIsUnique значение bIsUnique && AddedRows.IsUnique() && AddedRows.Last() < *Rows.begin()
322         Вызывает Rows.Insert(AddedRows.GetData(), AddedRows.Num(), 0)
323         Завершает вызов без значения
327   Вызывает SortedMergeInternal(AddedRows)
```

<a id="sym-1581394"></a>

## UE::Editor::DataStorage::FRowHandleArray::SortedMerge

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArray.cpp, строка 331 · function

```
void UE::Editor::DataStorage::FRowHandleArray::SortedMerge(const FRowHandleArray & AddedRows)
```

AST · строки 331–336

```
333 Вызывает checkf(AddedRows.IsSorted(), TEXT("Row handle array provided for sorted merge was not sorted."))
335 Вызывает SortedMerge(AddedRows.GetRows())
```

<a id="sym-1581395"></a>

## UE::Editor::DataStorage::FRowHandleArray::SortedMerge

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArray.cpp, строка 338 · function

```
void UE::Editor::DataStorage::FRowHandleArray::SortedMerge(FRowHandleArray && AddedRows)
```

AST · строки 338–378

```
340 Если (Rows.IsEmpty())
342   Записывает в *this значение MoveTemp(AddedRows)
343   Завершает вызов без значения
346 Вызывает Sort()
348 Если (!AddedRows.IsEmpty())
350   Вызывает AddedRows.Sort()
352   Если (Rows.Last() <= *AddedRows.Rows.begin())
354     Записывает в bIsUnique значение bIsUnique && AddedRows.IsUnique() && Rows.Last() < *AddedRows.Rows.begin()
356     Объявляет — int32 StartIndex = Rows.AddUninitialized(AddedRows.Num());
357     Вызывает FMemory::Memcpy(Rows.GetData() + StartIndex, AddedRows.Rows.GetData(), AddedRows.Rows.NumBytes())
359   Иначе
359     Если (AddedRows.Rows.Last() <= *Rows.begin())
361       Записывает в AddedRows.bIsUnique значение bIsUnique && AddedRows.IsUnique() && AddedRows.Rows.Last() < *Rows.begin()
363       Объявляет — int32 StartIndex = AddedRows.Rows.AddUninitialized(Rows.Num());
364       Вызывает FMemory::Memcpy(AddedRows.Rows.GetData() + StartIndex, Rows.GetData(), Rows.NumBytes())
366       Записывает в *this значение MoveTemp(AddedRows)
368     Иначе
368       Если (AddedRows.Rows.Num() < Rows.Num())
370         Вызывает SortedMergeInternal(AddedRows.GetRows())
372       Иначе
374         Вызывает AddedRows.SortedMergeInternal(GetRows())
375         Записывает в *this значение MoveTemp(AddedRows)
```

<a id="sym-1581396"></a>

## UE::Editor::DataStorage::FRowHandleArray::InvertOrder

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArray.cpp, строка 380 · function

```
void UE::Editor::DataStorage::FRowHandleArray::InvertOrder()
```

AST · строки 380–392

```
382 Если (!Rows.IsEmpty())
384   Объявляет — RowHandle* Front = Rows.GetData();
385   Объявляет — RowHandle* End = Front + Rows.Num() - 1;
386   Цикл с условием — while (Front < End)
388     Вызывает Swap(*Front++, *End--)
390   Записывает в bIsSorted значение false
```

<a id="sym-1581397"></a>

## UE::Editor::DataStorage::FRowHandleArray::GetRows

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArray.cpp, строка 394 · function

```
FRowHandleArrayView UE::Editor::DataStorage::FRowHandleArray::GetRows() const
```

AST · строки 394–400

```
396 Объявляет — FRowHandleArrayView::EFlags Flags = FRowHandleArrayView::EFlags::None;
397 Обновляет Flags операцией |= с bIsSorted ? FRowHandleArrayView::EFlags::IsSorted : FRowHandleArrayView::EFlags::None
398 Обновляет Flags операцией |= с bIsUnique ? FRowHandleArrayView::EFlags::IsUnique : FRowHandleArrayView::EFlags::None
399 Возвращает FRowHandleArrayView(Rows, Flags)
```

<a id="sym-1581398"></a>

## UE::Editor::DataStorage::FRowHandleArray::GetMutableRows

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArray.cpp, строка 402 · function

```
TArrayView<RowHandle> UE::Editor::DataStorage::FRowHandleArray::GetMutableRows(EFlags Guarantee)
```

AST · строки 402–407

```
404 Записывает в bIsSorted значение bIsSorted && EnumHasAllFlags(Guarantee, EFlags::IsSorted)
405 Записывает в bIsUnique значение bIsUnique && EnumHasAllFlags(Guarantee, EFlags::IsUnique)
406 Возвращает TArrayView<RowHandle>(Rows)
```

<a id="sym-1581399"></a>

## UE::Editor::DataStorage::FRowHandleArray::IsSorted

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArray.cpp, строка 409 · function

```
bool UE::Editor::DataStorage::FRowHandleArray::IsSorted() const
```

AST · строки 409–412

```
411 Возвращает bIsSorted
```

<a id="sym-1581400"></a>

## UE::Editor::DataStorage::FRowHandleArray::IsUnique

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArray.cpp, строка 414 · function

```
bool UE::Editor::DataStorage::FRowHandleArray::IsUnique() const
```

AST · строки 414–417

```
416 Возвращает bIsUnique
```

<a id="sym-1581401"></a>

## UE::Editor::DataStorage::FRowHandleArray::IsEmpty

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArray.cpp, строка 419 · function

```
bool UE::Editor::DataStorage::FRowHandleArray::IsEmpty() const
```

Возвращает результат Rows.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–422

```
421 Возвращает Rows.IsEmpty()
```

<a id="sym-1581402"></a>

## UE::Editor::DataStorage::FRowHandleArray::IsSame

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArray.cpp, строка 424 · function

```
bool UE::Editor::DataStorage::FRowHandleArray::IsSame(const FRowHandleArray & Rhs) const
```

AST · строки 424–480

```
426 Если (this == &Rhs)
428   Возвращает true
431 Если (Rows.Num() == Rhs.Num())
433   Объявляет — const bool bRhsIsSorted = Rhs.IsSorted();
434   Если (bIsSorted && bRhsIsSorted)
437     Объявляет — const SIZE_T CompareByteCount = static_cast<SIZE_T>(Rows.NumBytes());
438     Объявляет — int32 Result = FMemory::Memcmp(Rows.GetData(), Rhs.GetRows().GetData(), CompareByteCount);
439     Возвращает Result == 0
441   Иначе
441     Если (bRhsIsSorted)
445       Перебор — for (RowHandle Row : Rows)
447         Если (Algo::BinarySearch(Rhs.Rows, Row) < 0)
449           Возвращает false
452       Возвращает true
454     Иначе
454       Если (bIsSorted)
457         Перебор — for (RowHandle RhsRow : Rhs.GetRows())
459           Если (Algo::BinarySearch(Rows, RhsRow) < 0)
461             Возвращает false
464         Возвращает true
466       Иначе
469         Перебор — for (RowHandle RhsRow : Rhs.GetRows())
471           Если (Algo::IndexOf(Rows, RhsRow) < 0)
473             Возвращает false
476         Возвращает true
479 Возвращает false
```

<a id="sym-1581403"></a>

## UE::Editor::DataStorage::FRowHandleArray::SortedMergeInternal

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArray.cpp, строка 482 · function

```
void UE::Editor::DataStorage::FRowHandleArray::SortedMergeInternal(FRowHandleArrayView AddedRows)
```

AST · строки 482–566

```
488 Объявляет — int32 NewSize = Rows.Num() + AddedRows.Num();
489 Если (Rows.Max() < NewSize)
491   Объявляет — TArray<RowHandle> NewArray;
492   Вызывает NewArray.AddUninitialized(NewSize)
493   Объявляет — RowHandle* RowsInsert = NewArray.GetData();
495   Объявляет — const RowHandle* AddedRowsIt = AddedRows.GetData();
496   Объявляет — const RowHandle* AddedRowsEnd = AddedRows.GetData() + AddedRows.Num();
497   Объявляет — const RowHandle* RowsIt = Rows.GetData();
498   Объявляет — const RowHandle* RowsEnd = Rows.GetData() + Rows.Num();
502   Цикл с условием — while (RowsEnd - RowsIt >= 8 && AddedRowsEnd - AddedRowsIt >= 8)
504     Записывает в *RowsInsert++ значение *RowsIt < *AddedRowsIt ? *RowsIt++ : *AddedRowsIt++
505     Записывает в *RowsInsert++ значение *RowsIt < *AddedRowsIt ? *RowsIt++ : *AddedRowsIt++
506     Записывает в *RowsInsert++ значение *RowsIt < *AddedRowsIt ? *RowsIt++ : *AddedRowsIt++
507     Записывает в *RowsInsert++ значение *RowsIt < *AddedRowsIt ? *RowsIt++ : *AddedRowsIt++
509     Записывает в *RowsInsert++ значение *RowsIt < *AddedRowsIt ? *RowsIt++ : *AddedRowsIt++
510     Записывает в *RowsInsert++ значение *RowsIt < *AddedRowsIt ? *RowsIt++ : *AddedRowsIt++
511     Записывает в *RowsInsert++ значение *RowsIt < *AddedRowsIt ? *RowsIt++ : *AddedRowsIt++
512     Записывает в *RowsInsert++ значение *RowsIt < *AddedRowsIt ? *RowsIt++ : *AddedRowsIt++
514   Цикл с условием — while (RowsIt != RowsEnd && AddedRowsIt != AddedRowsEnd)
516     Записывает в *RowsInsert++ значение *RowsIt < *AddedRowsIt ? *RowsIt++ : *AddedRowsIt++
519   Если (RowsIt != RowsEnd)
521     Вызывает FMemory::Memcpy(RowsInsert, RowsIt, (RowsEnd - RowsIt) * sizeof(RowHandle))
523   Иначе
523     Если (AddedRowsIt != AddedRowsEnd)
525       Вызывает FMemory::Memcpy(RowsInsert, AddedRowsIt, (AddedRowsEnd - AddedRowsIt) * sizeof(RowHandle))
528   Записывает в Rows значение MoveTemp(NewArray)
530 Иначе
532   Объявляет — const RowHandle* AddedRowsIt = AddedRows.GetData() + AddedRows.Num() - 1;
533   Объявляет — const RowHandle* AddedRowsEnd = AddedRows.GetData() - 1;
534   Объявляет — const RowHandle* RowsIt = Rows.GetData() + Rows.Num() - 1;
535   Объявляет — const RowHandle* RowsEnd = Rows.GetData() - 1;
537   Вызывает Rows.AddUninitialized(AddedRows.Num())
538   Объявляет — RowHandle* RowsInsert = Rows.GetData() + Rows.Num() - 1;
542   Цикл с условием — while (RowsIt - RowsEnd >= 8 && AddedRowsIt - AddedRowsEnd >= 8)
544     Записывает в *RowsInsert-- значение *RowsIt > *AddedRowsIt ? *RowsIt-- : *AddedRowsIt--
545     Записывает в *RowsInsert-- значение *RowsIt > *AddedRowsIt ? *RowsIt-- : *AddedRowsIt--
546     Записывает в *RowsInsert-- значение *RowsIt > *AddedRowsIt ? *RowsIt-- : *AddedRowsIt--
547     Записывает в *RowsInsert-- значение *RowsIt > *AddedRowsIt ? *RowsIt-- : *AddedRowsIt--
549     Записывает в *RowsInsert-- значение *RowsIt > *AddedRowsIt ? *RowsIt-- : *AddedRowsIt--
550     Записывает в *RowsInsert-- значение *RowsIt > *AddedRowsIt ? *RowsIt-- : *AddedRowsIt--
551     Записывает в *RowsInsert-- значение *RowsIt > *AddedRowsIt ? *RowsIt-- : *AddedRowsIt--
552     Записывает в *RowsInsert-- значение *RowsIt > *AddedRowsIt ? *RowsIt-- : *AddedRowsIt--
554   Цикл с условием — while (RowsIt != RowsEnd && AddedRowsIt != AddedRowsEnd)
556     Записывает в *RowsInsert-- значение *RowsIt > *AddedRowsIt ? *RowsIt-- : *AddedRowsIt--
559   Если (AddedRowsIt != AddedRowsEnd)
562     Вызывает FMemory::Memcpy(Rows.GetData(), AddedRows.GetData(), (AddedRowsIt - AddedRowsEnd) * sizeof(RowHandle))
565 Записывает в bIsUnique значение false
```

<a id="sym-1581404"></a>

## UE::Editor::DataStorage::FRowHandleArray::Find

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArray.cpp, строка 568 · function

```
int32 UE::Editor::DataStorage::FRowHandleArray::Find(RowHandle Row) const
```

AST · строки 568–573

```
570 Возвращает bIsSorted ? Algo::BinarySearch(Rows, Row) : Algo::IndexOf(Rows, Row)
```

<a id="sym-1581405"></a>

## UE::Editor::DataStorage::FRowHandleArrayView::FRowHandleArrayView

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArrayView.cpp, строка 9 · function

```
UE::Editor::DataStorage::FRowHandleArrayView::FRowHandleArrayView(const RowHandle * Rows,int32 RowCount,EFlags Flags)
```

AST · строки 9–14

```
10 Инициализирует — : Rows(Rows) , RowCount(RowCount) , bIsSorted(EnumHasAllFlags(Flags, EFlags::IsSorted)) , bIsUnique(EnumHasAllFlags(Flags, EFlags::IsUnique))
14 Пустое тело функции.
```

<a id="sym-1581406"></a>

## UE::Editor::DataStorage::FRowHandleArrayView::FRowHandleArrayView

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArrayView.cpp, строка 16 · function

```
UE::Editor::DataStorage::FRowHandleArrayView::FRowHandleArrayView(TConstArrayView<RowHandle> Rows,EFlags Flags)
```

AST · строки 16–21

```
17 Инициализирует — : Rows(Rows.GetData()) , RowCount(Rows.Num()) , bIsSorted(EnumHasAllFlags(Flags, EFlags::IsSorted)) , bIsUnique(EnumHasAllFlags(Flags, EFlags::IsUnique))
21 Пустое тело функции.
```

<a id="sym-1581407"></a>

## UE::Editor::DataStorage::FRowHandleArrayView::FRowHandleArrayView

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArrayView.cpp, строка 23 · function

```
UE::Editor::DataStorage::FRowHandleArrayView::FRowHandleArrayView(std::initializer_list<RowHandle> Rows,EFlags Flags)
```

AST · строки 23–28

```
24 Инициализирует — : Rows(std::data(Rows)) , RowCount(static_cast<int32>(Rows.size())) , bIsSorted(EnumHasAllFlags(Flags, EFlags::IsSorted)) , bIsUnique(EnumHasAllFlags(Flags, EFlags::IsUnique))
28 Пустое тело функции.
```

<a id="sym-1581408"></a>

## UE::Editor::DataStorage::FRowHandleArrayView::begin

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArrayView.cpp, строка 30 · function

```
const RowHandle * UE::Editor::DataStorage::FRowHandleArrayView::begin() const
```

AST · строки 30–33

```
32 Возвращает Rows
```

<a id="sym-1581409"></a>

## UE::Editor::DataStorage::FRowHandleArrayView::end

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArrayView.cpp, строка 35 · function

```
const RowHandle * UE::Editor::DataStorage::FRowHandleArrayView::end() const
```

AST · строки 35–38

```
37 Возвращает Rows + RowCount
```

<a id="sym-1581410"></a>

## UE::Editor::DataStorage::FRowHandleArrayView::operator []

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArrayView.cpp, строка 40 · function

```
RowHandle UE::Editor::DataStorage::FRowHandleArrayView::operator [](uint32 Index) const
```

AST · строки 40–44

```
42 Вызывает checkf(static_cast<int32>(Index) < RowCount && RowCount > 0, TEXT("Index (%u) out of bounds (%i)."), Index, RowCount)
43 Возвращает Rows[Index]
```

<a id="sym-1581411"></a>

## UE::Editor::DataStorage::FRowHandleArrayView::GetData

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArrayView.cpp, строка 46 · function

```
const RowHandle * UE::Editor::DataStorage::FRowHandleArrayView::GetData() const
```

AST · строки 46–49

```
48 Возвращает Rows
```

<a id="sym-1581412"></a>

## UE::Editor::DataStorage::FRowHandleArrayView::First

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArrayView.cpp, строка 51 · function

```
const RowHandle & UE::Editor::DataStorage::FRowHandleArrayView::First() const
```

Границы Ctags · строки 51–55

```
53 Вызывает checkf(RowCount > 0, TEXT("Attempting to get the first element from an empty row handle array view."))
54 Возвращает Rows[0]
```

<a id="sym-1581413"></a>

## UE::Editor::DataStorage::FRowHandleArrayView::Last

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArrayView.cpp, строка 57 · function

```
const RowHandle & UE::Editor::DataStorage::FRowHandleArrayView::Last() const
```

Границы Ctags · строки 57–61

```
59 Вызывает checkf(RowCount > 0, TEXT("Attempting to get the last element from an empty row handle array view."))
60 Возвращает Rows[RowCount - 1]
```

<a id="sym-1581414"></a>

## UE::Editor::DataStorage::FRowHandleArrayView::Num

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArrayView.cpp, строка 63 · function

```
int32 UE::Editor::DataStorage::FRowHandleArrayView::Num() const
```

AST · строки 63–66

```
65 Возвращает RowCount
```

<a id="sym-1581415"></a>

## UE::Editor::DataStorage::FRowHandleArrayView::NumBytes

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArrayView.cpp, строка 68 · function

```
int32 UE::Editor::DataStorage::FRowHandleArrayView::NumBytes() const
```

AST · строки 68–71

```
70 Возвращает RowCount * sizeof(RowHandle)
```

<a id="sym-1581416"></a>

## UE::Editor::DataStorage::FRowHandleArrayView::operator TConstArrayView<RowHandle>

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArrayView.cpp, строка 73 · function

```
UE::Editor::DataStorage::FRowHandleArrayView::operator TConstArrayView<RowHandle>() const
```

Границы Ctags · строки 73–76

```
75 Возвращает TConstArrayView<RowHandle>(Rows, RowCount)
```

<a id="sym-1581417"></a>

## UE::Editor::DataStorage::FRowHandleArrayView::IsSorted

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArrayView.cpp, строка 78 · function

```
bool UE::Editor::DataStorage::FRowHandleArrayView::IsSorted() const
```

AST · строки 78–81

```
80 Возвращает bIsSorted
```

<a id="sym-1581418"></a>

## UE::Editor::DataStorage::FRowHandleArrayView::IsUnique

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArrayView.cpp, строка 83 · function

```
bool UE::Editor::DataStorage::FRowHandleArrayView::IsUnique() const
```

AST · строки 83–86

```
85 Возвращает bIsUnique
```

<a id="sym-1581419"></a>

## UE::Editor::DataStorage::FRowHandleArrayView::IsEmpty

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArrayView.cpp, строка 88 · function

```
bool UE::Editor::DataStorage::FRowHandleArrayView::IsEmpty() const
```

AST · строки 88–91

```
90 Возвращает Rows == nullptr || RowCount <= 0
```

<a id="sym-1581420"></a>

## UE::Editor::DataStorage::FRowHandleArrayView::Contains

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementRowHandleArrayView.cpp, строка 93 · function

```
bool UE::Editor::DataStorage::FRowHandleArrayView::Contains(RowHandle Row) const
```

AST · строки 93–111

```
95 Если (bIsSorted)
97   Объявляет — TConstArrayView<RowHandle> Range(Rows, RowCount);
98   Возвращает Algo::BinarySearch(Range, Row) != INDEX_NONE
100 Иначе
102   Перебор — for (RowHandle Current : *this)
104     Если (Current == Row)
106       Возвращает true
109   Возвращает false
```

<a id="sym-1581421"></a>

## TypedElementUtil::BatchElementsByType

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementUtil.cpp, строка 11 · function

```
void TypedElementUtil::BatchElementsByType(FTypedElementListConstRef InElementsToBatch,TMap<FTypedHandleTypeId,TArray<FTypedElementHandle>> & OutElementsByType)
```

AST · строки 11–20

```
13 Вызывает OutElementsByType.Reset()
14 Вызывает InElementsToBatch->ForEachElementHandle([&OutElementsByType](const FTypedElementHandle& InElementHandle) { TArray<FTypedElementHandle>& ElementsForType = OutElementsByType.FindOrAdd(InElementHandle.GetId().GetTypeId()); ElementsForType.Add(InElementHandle); return true; })
```

<a id="sym-1581422"></a>

## TypedElementUtil::BatchElementsByType::__anon70248ab70102

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementUtil.cpp, строка 15 · function

```
TypedElementUtil::BatchElementsByType::__anon70248ab70102(const FTypedElementHandle& InElementHandle)
```

Лямбда AST · строки 15–19

```
14 Захват лямбды — [&OutElementsByType]
16 Объявляет — TArray<FTypedElementHandle>& ElementsForType = OutElementsByType.FindOrAdd(InElementHandle.GetId().GetTypeId());
17 Вызывает ElementsForType.Add(InElementHandle)
18 Возвращает true
```

<a id="sym-1581423"></a>

## TypedElementUtil::BatchElementsByType

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementUtil.cpp, строка 22 · function

```
void TypedElementUtil::BatchElementsByType(TArrayView<const FTypedElementHandle> InElementsToBatch,TMap<FTypedHandleTypeId,TArray<FTypedElementHandle>> & OutElementsByType)
```

AST · строки 22–30

```
24 Вызывает OutElementsByType.Reset()
25 Перебор — for (const FTypedElementHandle& ElementHandle : InElementsToBatch)
27   Объявляет — TArray<FTypedElementHandle>& ElementsForType = OutElementsByType.FindOrAdd(ElementHandle.GetId().GetTypeId());
28   Вызывает ElementsForType.Add(ElementHandle)
```

<a id="sym-1581424"></a>

## TypedElementUtil::ConvertToScriptElementArray

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementUtil.cpp, строка 32 · function

```
TArray<FScriptTypedElementHandle> TypedElementUtil::ConvertToScriptElementArray(const TArray<FTypedElementHandle> & InNativeHandles,UTypedElementRegistry * Registry)
```

AST · строки 32–42

```
34 Объявляет — TArray<FScriptTypedElementHandle> ScriptHandles;
35 Вызывает ScriptHandles.Reserve(InNativeHandles.Num())
36 Перебор — for (const FTypedElementHandle& NativeHandle : InNativeHandles)
38   Вызывает ScriptHandles.Add(Registry->CreateScriptHandle(NativeHandle.GetId()))
41 Возвращает ScriptHandles
```

<a id="sym-1581425"></a>

## TypedElementUtil::ConvertToNativeElementArray

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementUtil.cpp, строка 44 · function

```
TArray<FTypedElementHandle> TypedElementUtil::ConvertToNativeElementArray(const TArray<FScriptTypedElementHandle> & InScriptHandles)
```

AST · строки 44–58

```
46 Объявляет — TArray<FTypedElementHandle> NativeHandles;
47 Вызывает NativeHandles.Reserve(InScriptHandles.Num())
49 Перебор — for (const FScriptTypedElementHandle& ScriptHandle : InScriptHandles)
51   Если (FTypedElementHandle NativeHandle = ScriptHandle.GetTypedElementHandle())
53     Вызывает NativeHandles.Add(MoveTemp(NativeHandle))
57 Возвращает NativeHandles
```

<a id="sym-1581426"></a>

## UE::Editor::DataStorage::FTextAttributeFormatted::FTextAttributeFormatted

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementtAttributeBindingText.cpp, строка 7 · function

```
UE::Editor::DataStorage::FTextAttributeFormatted::FTextAttributeFormatted(FTextFormat InFormat,RowHandle InTargetRow,ICoreProvider * InDataStorage)
```

AST · строки 7–13

```
9 Инициализирует — : Format(MoveTemp(InFormat)) , TargetRow(InTargetRow) , DataStorage(InDataStorage)
12 Пустое тело функции.
```

<a id="sym-1581427"></a>

## UE::Editor::DataStorage::FTextAttributeFormatted::Arg

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementtAttributeBindingText.cpp, строка 15 · function

```
FTextAttributeFormatted & UE::Editor::DataStorage::FTextAttributeFormatted::Arg(FString Name,FFormatArgumentValue Value)
```

Границы Ctags · строки 15–19

```
17 Вызывает NamedProperties.Add(MoveTemp(Name), FPropertyInfo{ .Default = MoveTemp(Value) })
18 Возвращает *this
```

<a id="sym-1581428"></a>

## UE::Editor::DataStorage::FTextAttributeFormatted::operator TAttribute<FText>

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementtAttributeBindingText.cpp, строка 21 · function

```
UE::Editor::DataStorage::FTextAttributeFormatted::operator TAttribute<FText>()
```

Границы Ctags · строки 21–64

```
23 Объявляет — using namespace Private;
25 Возвращает TAttribute<FText>::CreateLambda( [ Format = MoveTemp(Format), NamedProperties = MoveTemp(NamedProperties), Storage = DataStorage, Row = TargetRow ]() { FFormatNamedArguments NamedArguments; NamedArguments.Reserve(NamedProperties.Num()); for (const TPair<FString, FPropertyInfo>& Property : NamedProperties) { if (Property.Value.Property.IsBound()) { TWeakObjectPtr<const UScriptStruct> ColumnType = Property.Value.Property.GetObjectTypeInfo(); if(Property.Value.DynamicColumnIdentifier != NAME_None) { ColumnType = Storage->GenerateDynamicColumn(FDynamicColumnDescription{ .TemplateType = ColumnType.Get(), .Identifier = Property.Value.DynamicColumnIdentifier }); } if(ColumnType.IsValid()) { if (void* Column = Storage->GetColumnData(Row, ColumnType.Get())) { // We use the original column type (Property.GetObjectTypeInfo()) instead of the dynamic ColumnType // so that the type info in the property matches NamedArguments.Add(Property.Key, Property.Value.Property.Get(Column, Property.Value.Property.GetObjectTypeInfo())); continue; } } } NamedArguments.Add(Property.Key, Property.Value.Default); } return FText::Format(Format, NamedArguments); })
```

<a id="sym-1581429"></a>

## UE::Editor::DataStorage::FTextAttributeFormatted::operator TAttribute<FText>::__anonc36051c10102

Source/Runtime/TypedElementFramework/Private/Elements/Framework/TypedElementtAttributeBindingText.cpp, строка 32 · function

```
UE::Editor::DataStorage::FTextAttributeFormatted::operator TAttribute<FText>::__anonc36051c10102()
```

Лямбда AST · строки 32–63

```
26 Захват лямбды — [ Format = MoveTemp(Format), NamedProperties = MoveTemp(NamedProperties), Storage = DataStorage, Row = TargetRow ]
33 Объявляет — FFormatNamedArguments NamedArguments;
34 Вызывает NamedArguments.Reserve(NamedProperties.Num())
35 Перебор — for (const TPair<FString, FPropertyInfo>& Property : NamedProperties)
37   Если (Property.Value.Property.IsBound())
39     Объявляет — TWeakObjectPtr<const UScriptStruct> ColumnType = Property.Value.Property.GetObjectTypeInfo();
41     Если (Property.Value.DynamicColumnIdentifier != NAME_None)
43       Записывает в ColumnType значение Storage->GenerateDynamicColumn(FDynamicColumnDescription{ .TemplateType = ColumnType.Get(), .Identifier = Property.Value.DynamicColumnIdentifier })
49     Если (ColumnType.IsValid())
51       Если (void* Column = Storage->GetColumnData(Row, ColumnType.Get()))
55         Вызывает NamedArguments.Add(Property.Key, Property.Value.Property.Get(Column, Property.Value.Property.GetObjectTypeInfo()))
56         Переходит к следующей итерации — continue;
60   Вызывает NamedArguments.Add(Property.Key, Property.Value.Default)
62 Возвращает FText::Format(Format, NamedArguments)
```

<a id="sym-1581430"></a>

## FTedsDecoratorWidgetConstructor::FTedsDecoratorWidgetConstructor

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/DecoratorWidgetConstructor.cpp, строка 7 · function

```
FTedsDecoratorWidgetConstructor::FTedsDecoratorWidgetConstructor(const UScriptStruct * InTypeInfo)
```

AST · строки 7–10

```
8 Инициализирует — : FTedsWidgetConstructorBase(InTypeInfo)
9 Пустое тело функции.
```

<a id="sym-1581431"></a>

## FTedsDecoratorWidgetConstructor::CreateDecoratorWidget

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/DecoratorWidgetConstructor.cpp, строка 12 · function

```
TSharedPtr<SWidget> FTedsDecoratorWidgetConstructor::CreateDecoratorWidget(TSharedPtr<SWidget> InChildWidget,UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle DataRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 12–18

```
17 Возвращает nullptr
```

<a id="sym-1581432"></a>

## FTedsWidgetConstructorBase::FTedsWidgetConstructorBase

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 23 · function

```
FTedsWidgetConstructorBase::FTedsWidgetConstructorBase(const UScriptStruct * InTypeInfo)
```

AST · строки 23–26

```
24 Инициализирует — : TypeInfo(InTypeInfo)
25 Пустое тело функции.
```

<a id="sym-1581433"></a>

## FTedsWidgetConstructorBase::Initialize

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 28 · function

```
bool FTedsWidgetConstructorBase::Initialize(const UE::Editor::DataStorage::FMetaDataView & InArguments,TArray<TWeakObjectPtr<const UScriptStruct>> InMatchedColumnTypes,UE::Editor::DataStorage::RowHandle InFactoryRowHandle)
```

AST · строки 28–33

```
31 Записывает в WidgetFactoryRow значение InFactoryRowHandle
32 Возвращает Initialize_Internal(InArguments, MoveTemp(InMatchedColumnTypes))
```

<a id="sym-1581434"></a>

## FTedsWidgetConstructorBase::Initialize_Internal

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 35 · function

```
bool FTedsWidgetConstructorBase::Initialize_Internal(const UE::Editor::DataStorage::FMetaDataView & InArguments,TArray<TWeakObjectPtr<const UScriptStruct>> InMatchedColumnTypes)
```

AST · строки 35–51

```
38 Записывает в MatchedColumnTypes значение MoveTemp(InMatchedColumnTypes)
41 Перебор — for (const TWeakObjectPtr<const UScriptStruct>& Column : MatchedColumnTypes)
43   Объявляет — FName Identifier = UE::Editor::DataStorage::ColumnUtils::GetDynamicColumnIdentifier(Column.Get());
44   Если (!Identifier.IsNone())
46     Вызывает MatchedDynamicTemplates.Emplace(Cast<const UScriptStruct>(Column->GetSuperStruct()), Identifier)
50 Возвращает true
```

<a id="sym-1581435"></a>

## FTedsWidgetConstructorBase::GetTypeInfo

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 53 · function

```
const UScriptStruct * FTedsWidgetConstructorBase::GetTypeInfo() const
```

AST · строки 53–56

```
55 Возвращает TypeInfo
```

<a id="sym-1581436"></a>

## FTedsWidgetConstructorBase::GetMatchedColumns

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 58 · function

```
const TArray<TWeakObjectPtr<const UScriptStruct>> & FTedsWidgetConstructorBase::GetMatchedColumns() const
```

Границы Ctags · строки 58–61

```
60 Возвращает MatchedColumnTypes
```

<a id="sym-1581437"></a>

## FTedsWidgetConstructorBase::GetQueryConditions

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 63 · function

```
const UE::Editor::DataStorage::Queries::FConditions * FTedsWidgetConstructorBase::GetQueryConditions(const UE::Editor::DataStorage::ICoreProvider * Storage) const
```

AST · строки 63–73

```
65 Если (const FWidgetFactoryConditionsColumn* ConditionsColumn = Storage->GetColumn<FWidgetFactoryConditionsColumn>(WidgetFactoryRow))
67   Возвращает &ConditionsColumn->Conditions
69 Иначе
71   Возвращает QueryConditions
```

<a id="sym-1581438"></a>

## FTypedElementWidgetConstructor::FTypedElementWidgetConstructor

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 79 · function

```
FTypedElementWidgetConstructor::FTypedElementWidgetConstructor(const UScriptStruct * InTypeInfo)
```

AST · строки 79–82

```
80 Инициализирует — : FTedsWidgetConstructorBase(InTypeInfo)
81 Пустое тело функции.
```

<a id="sym-1581439"></a>

## FTypedElementWidgetConstructor::GetAdditionalColumnsList

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 84 · function

```
TConstArrayView<const UScriptStruct * > FTypedElementWidgetConstructor::GetAdditionalColumnsList() const
```

AST · строки 84–87

```
86 Возвращает {}
```

<a id="sym-1581440"></a>

## FTypedElementWidgetConstructor::CreateWidgetDisplayName

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 89 · function

```
FString FTypedElementWidgetConstructor::CreateWidgetDisplayName(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row) const
```

AST · строки 89–93

```
92 Возвращает CreateWidgetDisplayNameText(DataStorage, Row).ToString()
```

<a id="sym-1581441"></a>

## FTypedElementWidgetConstructor::CreateWidgetDisplayNameText

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 95 · function

```
FText FTypedElementWidgetConstructor::CreateWidgetDisplayNameText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row) const
```

AST · строки 95–145

```
98 Выбор ветви — switch (MatchedColumnTypes.Num())
100   Ветка 0
101     Возвращает LOCTEXT("TEDSColumn", "TEDS Column")
102   Ветка 1
103     Возвращает DescribeColumnType(MatchedColumnTypes[0].Get())
104   Ветка default
106     Объявляет — FString LongestMatchString = DescribeColumnType(MatchedColumnTypes[0].Get()).ToString();
107     Объявляет — FStringView LongestMatch = LongestMatchString;
108     Объявляет — const TWeakObjectPtr<const UScriptStruct>* It = MatchedColumnTypes.GetData();
109     Объявляет — const TWeakObjectPtr<const UScriptStruct>* ItEnd = It + MatchedColumnTypes.Num();
110     Операция — ++It
111     Цикл — for (; It != ItEnd; ++It)
113       Объявляет — FString NextMatchText = DescribeColumnType(It->Get()).ToString();
114       Объявляет — FStringView NextMatch = NextMatchText;
116       Объявляет — int32 MatchSize = 0;
117       Объявляет — auto ItLeft = LongestMatch.begin();
118       Объявляет — auto ItLeftEnd = LongestMatch.end();
119       Объявляет — auto ItRight = NextMatch.begin();
120       Объявляет — auto ItRightEnd = NextMatch.end();
121       Цикл с условием — while ( ItLeft != ItLeftEnd && ItRight != ItRightEnd && *ItLeft == *ItRight)
126         Операция — ++MatchSize
127         Операция — ++ItLeft
128         Операция — ++ItRight
132       Если (MatchSize > 2)
134         Вызывает LongestMatch.LeftInline(MatchSize)
136       Иначе
139         Возвращает FText::FromString(LongestMatchString)
142     Возвращает FText::FromString(FString(LongestMatch))
144 Операция — ;
```

<a id="sym-1581442"></a>

## FTypedElementWidgetConstructor::ConstructFinalWidget

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 147 · function

```
TSharedPtr<SWidget> FTypedElementWidgetConstructor::ConstructFinalWidget(UE::Editor::DataStorage::RowHandle Row,UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 147–181

```
154 Объявляет — TSharedPtr<SWidget> Widget = SNullWidget::NullWidget;
156 Если (const FTypedElementRowReferenceColumn* RowReference = DataStorage->GetColumn<FTypedElementRowReferenceColumn>(Row))
158   Объявляет — bool bConstructWidget = DataStorage->IsRowAssigned(RowReference->Row);
161   Если (const UE::Editor::DataStorage::Queries::FConditions* MatchedQueryConditions = GetQueryConditions(DataStorage); MatchedQueryConditions != nullptr && bConstructWidget)
164     Обновляет bConstructWidget операцией &= с DataStorage->MatchesColumns(RowReference->Row, *MatchedQueryConditions)
167   Если (bConstructWidget)
169     Вызывает DataStorage->AddColumns(Row, GetAdditionalColumnsList())
170     Записывает в Widget значение Construct(Row, DataStorage, DataStorageUi, Arguments)
174 Иначе
176   Вызывает DataStorage->AddColumns(Row, GetAdditionalColumnsList())
177   Записывает в Widget значение Construct(Row, DataStorage, DataStorageUi, Arguments)
180 Возвращает Widget
```

<a id="sym-1581443"></a>

## FTypedElementWidgetConstructor::Construct

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 183 · function

```
TSharedPtr<SWidget> FTypedElementWidgetConstructor::Construct(UE::Editor::DataStorage::RowHandle Row,UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 183–205

```
189 Объявляет — UE::Editor::DataStorage::RowHandle TargetRow = GetTargetRow(DataStorage, Row);
191 Объявляет — TSharedPtr<SWidget> Widget = CreateWidget(DataStorage, DataStorageUi, TargetRow, Row, Arguments);
192 Если (Widget)
194   Записывает в DataStorage->GetColumn<FTypedElementSlateWidgetReferenceColumn>(Row)->Widget значение Widget
195   Если (SetColumns(DataStorage, Row))
197     Если (FinalizeWidget(DataStorage, DataStorageUi, Row, Widget))
199       Вызывает AddDefaultWidgetColumns(Row, DataStorage)
200       Возвращает Widget
204 Возвращает nullptr
```

<a id="sym-1581444"></a>

## FTypedElementWidgetConstructor::ConstructColumnSorters

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 207 · function

```
TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSorterInterface>> FTypedElementWidgetConstructor::ConstructColumnSorters(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 207–228

```
212 Объявляет — using namespace UE::Editor::DataStorage;
214 Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> ColumnTypes;
215 Вызывает ColumnTypes.Reserve(MatchedColumnTypes.Num())
216 Объявляет — auto GetAllColumns = [&ColumnTypes](TNotNull<const UScriptStruct*> Column) { ColumnTypes.Add(Column); };
221 Вызывает ForAllColumnTypes(GetAllColumns)
223 Объявляет — TArray<TSharedPtr<const FColumnSorterInterface>> Results;
224 Вызывает Results.Reserve(ColumnTypes.Num())
225 Вызывает DataStorageUi->GeneratePropertySorters(Results, ColumnTypes)
227 Возвращает Results
```

<a id="sym-1581445"></a>

## FTypedElementWidgetConstructor::ConstructColumnSorters::__anon307543ad0102

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 217 · function

```
FTypedElementWidgetConstructor::ConstructColumnSorters::__anon307543ad0102(TNotNull<const UScriptStruct*> Column)
```

Лямбда AST · строки 217–219

```
216 Захват лямбды — [&ColumnTypes]
218 Вызывает ColumnTypes.Add(Column)
```

<a id="sym-1581446"></a>

## FTypedElementWidgetConstructor::ConstructColumnSearchers

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 230 · function

```
TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSearcherInterface>> FTypedElementWidgetConstructor::ConstructColumnSearchers(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 230–251

```
235 Объявляет — using namespace UE::Editor::DataStorage;
237 Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> ColumnTypes;
238 Вызывает ColumnTypes.Reserve(MatchedColumnTypes.Num())
239 Объявляет — auto GetAllColumns = [&ColumnTypes](TNotNull<const UScriptStruct*> Column) { ColumnTypes.Add(Column); };
244 Вызывает ForAllColumnTypes(GetAllColumns)
246 Объявляет — TArray<TSharedPtr<const FColumnSearcherInterface>> Results;
247 Вызывает Results.Reserve(ColumnTypes.Num())
248 Вызывает DataStorageUi->GeneratePropertySearchers(Results, ColumnTypes)
250 Возвращает Results
```

<a id="sym-1581447"></a>

## FTypedElementWidgetConstructor::ConstructColumnSearchers::__anon307543ad0202

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 240 · function

```
FTypedElementWidgetConstructor::ConstructColumnSearchers::__anon307543ad0202(TNotNull<const UScriptStruct*> Column)
```

Лямбда AST · строки 240–242

```
239 Захват лямбды — [&ColumnTypes]
241 Вызывает ColumnTypes.Add(Column)
```

<a id="sym-1581448"></a>

## FTypedElementWidgetConstructor::CreateWidget

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 253 · function

```
TSharedPtr<SWidget> FTypedElementWidgetConstructor::CreateWidget(const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 253–256

```
255 Возвращает nullptr
```

<a id="sym-1581449"></a>

## FTypedElementWidgetConstructor::CreateWidget

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 258 · function

```
TSharedPtr<SWidget> FTypedElementWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle UiRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

Возвращает результат CreateWidget с аргументами Arguments. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–266

```
265 Возвращает CreateWidget(Arguments)
```

<a id="sym-1581450"></a>

## FTypedElementWidgetConstructor::SetColumns

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 268 · function

```
bool FTypedElementWidgetConstructor::SetColumns(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 268–271

```
270 Возвращает true
```

<a id="sym-1581451"></a>

## FTypedElementWidgetConstructor::DescribeColumnType

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 273 · function

```
FText FTypedElementWidgetConstructor::DescribeColumnType(const UScriptStruct * ColumnType) const
```

AST с фрагментами · строки 273–285

```
275 Ветка препроцессора — #if WITH_EDITOR
276   Если (ColumnType)
278     Возвращает ColumnType->GetDisplayNameText()
280   Фрагмент с неоднозначным синтаксисом — else
283 Возвращает LOCTEXT("Invalid", "<Invalid>")
```

<a id="sym-1581452"></a>

## FTypedElementWidgetConstructor::FinalizeWidget

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 287 · function

```
bool FTypedElementWidgetConstructor::FinalizeWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle Row,const TSharedPtr<SWidget> & Widget)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 287–294

```
293 Возвращает true
```

<a id="sym-1581453"></a>

## FTypedElementWidgetConstructor::AddDefaultWidgetColumns

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 296 · function

```
void FTypedElementWidgetConstructor::AddDefaultWidgetColumns(UE::Editor::DataStorage::RowHandle Row,UE::Editor::DataStorage::ICoreProvider * DataStorage) const
```

AST · строки 296–322

```
298 Объявляет — const FString WidgetLabel(CreateWidgetDisplayNameText(DataStorage, Row).ToString());
299 Вызывает DataStorage->AddColumn(Row, FTypedElementLabelColumn{.Label = WidgetLabel} )
301 Объявляет — UE::Editor::DataStorage::RowHandle FactoryRow = GetWidgetFactoryRow();
304 Если (FWidgetFactoryColumn* FactoryColumn = DataStorage->GetColumn<FWidgetFactoryColumn>(FactoryRow))
306   Объявляет — UE::Editor::DataStorage::RowHandle PurposeRow = FactoryColumn->PurposeRowHandle;
307   Вызывает DataStorage->AddColumn(Row, FWidgetPurposeReferenceColumn{.PurposeRowHandle = PurposeRow})
312 Если (DataStorage->HasColumns<FTypedElementSlateWidgetReferenceColumn>(Row))
314   Если (const FTypedElementRowReferenceColumn* RowReferenceColumn = DataStorage->GetColumn<FTypedElementRowReferenceColumn>(Row))
316     Если (DataStorage->HasColumns<FTypedElementSlateWidgetReferenceColumn>(RowReferenceColumn->Row))
318       Вызывает DataStorage->AddColumn(Row, FHideRowFromUITag::StaticStruct())
```

<a id="sym-1581454"></a>

## FTypedElementWidgetConstructor::GetTargetRow

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 324 · function

```
UE::Editor::DataStorage::RowHandle FTypedElementWidgetConstructor::GetTargetRow(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle WidgetRow) const
```

AST · строки 324–336

```
327 Объявляет — using namespace UE::Editor::DataStorage;
328 Объявляет — RowHandle TargetRow = InvalidRowHandle;
330 Если (const FTypedElementRowReferenceColumn* RowReferenceColumn = DataStorage->GetColumn<FTypedElementRowReferenceColumn>(WidgetRow))
332   Записывает в TargetRow значение RowReferenceColumn->Row
335 Возвращает TargetRow
```

<a id="sym-1581455"></a>

## FTypedElementWidgetConstructor::ForAllColumnTypes

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 338 · function

```
void FTypedElementWidgetConstructor::ForAllColumnTypes(TFunctionRef<void (TNotNull<const UScriptStruct * >)> Function) const
```

AST · строки 338–359

```
340 Объявляет — using namespace UE::Editor::DataStorage;
341 Перебор — for (const TWeakObjectPtr<const UScriptStruct>& MatchedColumn : MatchedColumnTypes)
343   Если (const UScriptStruct* MatchedColumnStruct = MatchedColumn.Get())
345     Вызывает Function(TNotNull<const UScriptStruct*>(MatchedColumnStruct))
349 Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>, TInlineAllocator<32>> DynamicKeys;
350 Вызывает MatchedDynamicTemplates.GetKeys(DynamicKeys)
352 Перебор — for (const TWeakObjectPtr<const UScriptStruct>& DynamicKey : DynamicKeys)
354   Если (const UScriptStruct* DynamicKeyStruct = DynamicKey.Get())
356     Вызывает Function(TNotNull<const UScriptStruct*>(DynamicKeyStruct))
```

<a id="sym-1581456"></a>

## FTypedElementWidgetConstructor::GetWidgetFactoryRow

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 361 · function

```
UE::Editor::DataStorage::RowHandle FTypedElementWidgetConstructor::GetWidgetFactoryRow() const
```

AST · строки 361–364

```
363 Возвращает WidgetFactoryRow
```

<a id="sym-1581457"></a>

## FTypedElementWidgetConstructor::Initialize

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 366 · function

```
bool FTypedElementWidgetConstructor::Initialize(const UE::Editor::DataStorage::FMetaDataView & InArguments,TArray<TWeakObjectPtr<const UScriptStruct>> InMatchedColumnTypes,const UE::Editor::DataStorage::Queries::FConditions & InQueryConditions)
```

AST · строки 366–371

```
369 Записывает в QueryConditions значение &InQueryConditions
370 Возвращает Initialize_Internal(InArguments, MoveTemp(InMatchedColumnTypes))
```

<a id="sym-1581458"></a>

## FTypedElementWidgetConstructor::GetQueryConditions

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 373 · function

```
const UE::Editor::DataStorage::Queries::FConditions * FTypedElementWidgetConstructor::GetQueryConditions() const
```

AST · строки 373–377

```
375 Объявляет — const UE::Editor::DataStorage::ICoreProvider* Storage = UE::Editor::DataStorage::GetDataStorageFeature<UE::Editor::DataStorage::ICoreProvider>(UE::Editor::DataStorage::StorageFeatureName);
376 Возвращает FTedsWidgetConstructorBase::GetQueryConditions(Storage)
```

<a id="sym-1581459"></a>

## FSimpleWidgetConstructor::FSimpleWidgetConstructor

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 382 · function

```
FSimpleWidgetConstructor::FSimpleWidgetConstructor(const UScriptStruct * InTypeInfo)
```

AST · строки 382–385

```
383 Инициализирует — : FTypedElementWidgetConstructor(InTypeInfo)
384 Пустое тело функции.
```

<a id="sym-1581460"></a>

## FSimpleWidgetConstructor::CreateWidget

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 387 · function

```
TSharedPtr<SWidget> FSimpleWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 387–394

```
393 Возвращает nullptr
```

<a id="sym-1581461"></a>

## FSimpleWidgetConstructor::SetColumns

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 396 · function

```
bool FSimpleWidgetConstructor::SetColumns(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row)
```

Возвращает результат FTypedElementWidgetConstructor::SetColumns с аргументами DataStorage, Row. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–399

```
398 Возвращает FTypedElementWidgetConstructor::SetColumns(DataStorage, Row)
```

<a id="sym-1581462"></a>

## FSimpleWidgetConstructor::CreateWidget

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 401 · function

```
TSharedPtr<SWidget> FSimpleWidgetConstructor::CreateWidget(const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 401–405

```
404 Возвращает nullptr
```

<a id="sym-1581463"></a>

## FSimpleWidgetConstructor::FinalizeWidget

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 407 · function

```
bool FSimpleWidgetConstructor::FinalizeWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle Row,const TSharedPtr<SWidget> & Widget)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 407–413

```
412 Возвращает true
```

<a id="sym-1581464"></a>

## FSimpleWidgetConstructor::Construct

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 415 · function

```
TSharedPtr<SWidget> FSimpleWidgetConstructor::Construct(UE::Editor::DataStorage::RowHandle WidgetRow,UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 415–433

```
418 Объявляет — const UE::Editor::DataStorage::RowHandle TargetRow = GetTargetRow(DataStorage, WidgetRow);
421 Вызывает SetColumns(DataStorage, WidgetRow)
424 Объявляет — TSharedPtr<SWidget> Widget = CreateWidget(DataStorage, DataStorageUi, TargetRow, WidgetRow, Arguments);
427 Если (Widget)
429   Вызывает AddDefaultWidgetColumns(WidgetRow, DataStorage)
432 Возвращает Widget
```

<a id="sym-1581465"></a>

## UE::Editor::DataStorage::IUiProvider::FPurposeInfo::FPurposeInfo

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 435 · function

```
UE::Editor::DataStorage::IUiProvider::FPurposeInfo::FPurposeInfo(const FName & InNamespace,const FName & InName,const FName & InFrame,EPurposeType InPurposeType,const FText & InDescription,const FPurposeID & InParent)
```

Границы Ctags · строки 435–444

```
443 Пустое тело функции.
```

<a id="sym-1581466"></a>

## UE::Editor::DataStorage::IUiProvider::FPurposeInfo::FPurposeInfo

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 446 · function

```
UE::Editor::DataStorage::IUiProvider::FPurposeInfo::FPurposeInfo(const FName & InLegacyPurposeName,EPurposeType InPurposeType,const FText & InDescription,const FPurposeID & InParent)
```

Границы Ctags · строки 446–462

```
449 Объявляет — FString NamespaceSplit, NameSplit, FrameSplit;
452 Вызывает InLegacyPurposeName.ToString().Split(".", &NamespaceSplit, &NameSplit)
453 Вызывает NameSplit.Split(".", &NameSplit, &FrameSplit)
455 Записывает в Namespace значение FName(NamespaceSplit)
456 Записывает в Name значение FName(NameSplit)
457 Записывает в Frame значение FName(FrameSplit)
459 Записывает в Type значение InPurposeType
460 Записывает в Description значение InDescription
461 Записывает в ParentPurposeID значение InParent
```

<a id="sym-1581467"></a>

## UE::Editor::DataStorage::IUiProvider::FPurposeInfo::FPurposeInfo

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 464 · function

```
UE::Editor::DataStorage::IUiProvider::FPurposeInfo::FPurposeInfo(const FWidgetPurposeNameColumn & WidgetPurposeNameColumn)
```

Границы Ctags · строки 464–468

```
466 Пустое тело функции.
```

<a id="sym-1581468"></a>

## UE::Editor::DataStorage::IUiProvider::FPurposeInfo::GeneratePurposeID

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 470 · function

```
UE::Editor::DataStorage::IUiProvider::FPurposeID UE::Editor::DataStorage::IUiProvider::FPurposeInfo::GeneratePurposeID() const
```

Границы Ctags · строки 470–473

```
472 Возвращает FMapKey(ToString())
```

<a id="sym-1581469"></a>

## UE::Editor::DataStorage::IUiProvider::FPurposeInfo::ToString

Source/Runtime/TypedElementFramework/Private/Elements/Interfaces/TypedElementDataStorageUiInterface.cpp, строка 475 · function

```
FName UE::Editor::DataStorage::IUiProvider::FPurposeInfo::ToString() const
```

Границы Ctags · строки 475–497

```
478 Объявляет — TStringBuilder<256> PurposeIDBuilder;
480 Если (!Namespace.IsNone())
482   Вызывает Namespace.AppendString(PurposeIDBuilder)
487 Вызывает PurposeIDBuilder.Append(TEXT("."))
488 Вызывает Name.AppendString(PurposeIDBuilder)
489 Вызывает PurposeIDBuilder.Append(TEXT("."))
491 Если (!Frame.IsNone())
493   Вызывает Frame.AppendString(PurposeIDBuilder)
496 Возвращает FName(PurposeIDBuilder)
```

<a id="sym-1581470"></a>

## UE::Editor::RevisionControl::FindOrAddPackageRow

Source/Runtime/TypedElementFramework/Private/TedsRevisionControlStateHelper.cpp, строка 13 · function

```
RowHandle UE::Editor::RevisionControl::FindOrAddPackageRow(ICoreProvider & DataStorage,const FString & InFilename)
```

AST · строки 13–34

```
15 Объявляет — const TableHandle PackageTable = DataStorage.FindTable(PackageTableName);
16 Если (PackageTable == InvalidTableHandle)
18   Возвращает InvalidRowHandle
21 Объявляет — FString Filename = InFilename;
22 Вызывает FPaths::NormalizeFilename(Filename)
23 Записывает в Filename значение FPaths::ConvertRelativePathToFull(Filename)
25 Объявляет — FMapKey Key = FMapKey(MoveTemp(Filename));
26 Объявляет — RowHandle Row = DataStorage.LookupMappedRow(MappingDomain, Key);
28 Если (!DataStorage.IsRowAvailable(Row))
30   Записывает в Row значение DataStorage.AddRow(PackageTable)
31   Вызывает DataStorage.MapRow(MappingDomain, MoveTemp(Key), Row)
33 Возвращает Row
```

<a id="sym-1581471"></a>

## UE::Editor::RevisionControl::ApplySccStateUpdate

Source/Runtime/TypedElementFramework/Private/TedsRevisionControlStateHelper.cpp, строка 36 · function

```
void UE::Editor::RevisionControl::ApplySccStateUpdate(ICoreProvider & DataStorage,RowHandle Row,const FSccStateColumn & NewState)
```

AST · строки 36–52

```
38 Объявляет — FSccStateColumn StateColumn = NewState;
39 Вызывает DataStorage.AddColumn(Row, MoveTemp(StateColumn))
40 Вызывает DataStorage.AddColumn(Row, FSccStateDirtyTag::StaticStruct())
44 Вызывает DataStorage.AddColumns<FSCCStatusUpdateEndedTag>(Row)
48 Если (DataStorage.HasColumns<FTypedElementPackageReference>(Row))
50   Вызывает DataStorage.ActivateQueries(TEXT("UpdateSCCForActors"))
```

<a id="sym-1581472"></a>

## FTypedElementFrameworkModule::StartupModule

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkModule.cpp, строка 9 · function

```
void FTypedElementFrameworkModule::StartupModule()
```

Передаёт управление UTypedElementRegistry::Private_InitializeInstance без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 9–12

```
11 Вызывает UTypedElementRegistry::Private_InitializeInstance()
```

<a id="sym-1581473"></a>

## FTypedElementFrameworkModule::ShutdownModule

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkModule.cpp, строка 14 · function

```
void FTypedElementFrameworkModule::ShutdownModule()
```

Передаёт управление UTypedElementRegistry::Private_ShutdownInstance без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает UTypedElementRegistry::Private_ShutdownInstance()
```

<a id="sym-1581474"></a>

## UE_DEFINE_TYPED_ELEMENT_DATA_RTTI

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.cpp, строка 9 · prototype

```
UE_DEFINE_TYPED_ELEMENT_DATA_RTTI(FTestTypedElementData)
```

[Одноимённые определения макроса](macros.md#macro-1936)

<a id="sym-1581475"></a>

## UTestTypedElementInterfaceA_ImplTyped::GetDisplayName

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.cpp, строка 11 · function

```
FText UTestTypedElementInterfaceA_ImplTyped::GetDisplayName(const FTypedElementHandle & InElementHandle)
```

AST · строки 11–20

```
13 Объявляет — const FTestTypedElementData* ElementData = InElementHandle.GetData<FTestTypedElementData>();
14 Если (!ElementData)
16   Возвращает FText()
19 Возвращает FText()
```

<a id="sym-1581476"></a>

## UTestTypedElementInterfaceA_ImplTyped::SetDisplayName

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.cpp, строка 22 · function

```
bool UTestTypedElementInterfaceA_ImplTyped::SetDisplayName(const FTypedElementHandle & InElementHandle,FText InNewName,bool bNotify)
```

AST · строки 22–31

```
24 Объявляет — const FTestTypedElementData* ElementData = InElementHandle.GetData<FTestTypedElementData>();
25 Если (!ElementData)
27   Возвращает false
30 Возвращает false
```

<a id="sym-1581477"></a>

## UTestTypedElementInterfaceA_ImplUntyped::GetDisplayName

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.cpp, строка 33 · function

```
FText UTestTypedElementInterfaceA_ImplUntyped::GetDisplayName(const FTypedElementHandle & InElementHandle)
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает FText()
```

<a id="sym-1581478"></a>

## UTestTypedElementInterfaceA_ImplUntyped::SetDisplayName

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.cpp, строка 38 · function

```
bool UTestTypedElementInterfaceA_ImplUntyped::SetDisplayName(const FTypedElementHandle & InElementHandle,FText InNewName,bool bNotify)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–41

```
40 Возвращает false
```

<a id="sym-1581479"></a>

## UTestTypedElementInterfaceBAndC_Typed::MarkAsTested

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.cpp, строка 43 · function

```
bool UTestTypedElementInterfaceBAndC_Typed::MarkAsTested(const FTypedElementHandle & InElementHandle)
```

AST · строки 43–54

```
45 Объявляет — const FTestTypedElementData* ElementData = InElementHandle.GetData<FTestTypedElementData>();
46 Если (ElementData)
48   Возвращает false
52 Вызывает check(false)
53 Возвращает false
```

<a id="sym-1581480"></a>

## UTestTypedElementInterfaceBAndC_Typed::GetIsTested

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.cpp, строка 56 · function

```
bool UTestTypedElementInterfaceBAndC_Typed::GetIsTested(const FTypedElementHandle & InElementHandle) const
```

AST · строки 56–67

```
58 Объявляет — const FTestTypedElementData* ElementData = InElementHandle.GetData<FTestTypedElementData>();
59 Если (ElementData)
61   Возвращает false
65 Вызывает check(false)
66 Возвращает false
```

<a id="sym-1581481"></a>

## FTypedElementRegistrySmokeTest::RunTest

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.cpp, строка 72 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTypedElementRegistrySmokeTest,"System.Runtime.TypedElementRegistry.SmokeTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::SmokeFilter)bool FTypedElementRegistrySmokeTest::RunTest(const FString & Parameters)
```

AST · строки 72–226

```
74 Объявляет — UTypedElementRegistry* Registry = NewObject<UTypedElementRegistry>();
76 Объявляет — auto TestInterfaceAHandle = [](const TTypedElement<ITestTypedElementInterfaceA>& InElementDataInterfaceHandle) { // Proxy API added via specialization InElementDataInterfaceHandle.SetDisplayName(FText()); InElementDataInterfaceHandle.GetDisplayName(); // Verbose API InElementDataInterfaceHandle.GetInterfaceChecked().SetDisplayName(InElementDataInterfaceHandle, FText()); InElementDataInterfaceHandle.GetInterfaceChecked().GetDisplayName(InElementDataInterfaceHandle); };
87 Объявляет — auto TestInterfaceBHandle = [](TTypedElement<ITestTypedElementInterfaceB>& InElementDataInterfaceHandle) { // Proxy API added via specialization InElementDataInterfaceHandle.MarkAsTested(); // Verbose API InElementDataInterfaceHandle.GetInterfaceChecked().MarkAsTested(InElementDataInterfaceHandle); };
97 Объявляет — auto TestInterfaceCHandle = [](const TTypedElement<ITestTypedElementInterfaceC>& InElementDataInterfaceHandle) { // Proxy API added via specialization InElementDataInterfaceHandle.GetIsTested(); // Verbose API InElementDataInterfaceHandle.GetInterfaceChecked().GetIsTested(InElementDataInterfaceHandle); };
106 Объявляет — auto TestInterfaceAccess = [&Registry, &TestInterfaceAHandle, &TestInterfaceBHandle, &TestInterfaceCHandle](const FTypedElementHandle& InElementHandle) { // Get the interface and the element handle in two calls - this is how scripting might work if (ITestTypedElementInterfaceA* Interface = Registry->GetElementInterface<ITestTypedElementInterfaceA>(InElementHandle)) { Interface->SetDisplayName(InElementHandle, FText()); Interface->GetDisplayName(InElementHandle); } // Get the interface and the element handle in a single call - this is how C++ might work if (TTypedElement<ITestTypedElementInterfaceA> Element = Registry->GetElement<ITestTypedElementInterfaceA>(InElementHandle)) { TestInterfaceAHandle(Element); } // Get the interface and the element handle in two calls - this is how scripting might work if (ITestTypedElementInterfaceB* Interface = Registry->GetElementInterface<ITestTypedElementInterfaceB>(InElementHandle)) { Interface->MarkAsTested(InElementHandle); } // Get the interface and the element handle in a single call - this is how C++ might work if (TTypedElement<ITestTypedElementInterfaceB> Element = Registry->GetElement<ITestTypedElementInterfaceB>(InElementHandle)) { TestInterfaceBHandle(Element); } // Get the interface and the element handle in two calls - this is how scripting might work if (ITestTypedElementInterfaceC* Interface = Registry->GetElementInterface<ITestTypedElementInterfaceC>(InElementHandle)) { Interface->GetIsTested(InElementHandle); } // Get the interface and the element handle in a single call - this is how C++ might work if (TTypedElement<ITestTypedElementInterfaceC> Element = Registry->GetElement<ITestTypedElementInterfaceC>(InElementHandle)) { TestInterfaceCHandle(Element); } };
146 Объявляет — const FName DummyElementType_Typed = "DummyElementType_Typed";
147 Вызывает Registry->RegisterElementType<FTestTypedElementData, true>(DummyElementType_Typed)
148 Вызывает Registry->RegisterElementInterface<ITestTypedElementInterfaceA>(DummyElementType_Typed, NewObject<UTestTypedElementInterfaceA_ImplTyped>())
150 Объявляет — UObject* TypedElementInterfaceBAndC = NewObject<UTestTypedElementInterfaceBAndC_Typed>();
151 Вызывает Registry->RegisterElementInterface<ITestTypedElementInterfaceB>(DummyElementType_Typed, TypedElementInterfaceBAndC)
152 Вызывает Registry->RegisterElementInterface<ITestTypedElementInterfaceC>(DummyElementType_Typed, TypedElementInterfaceBAndC)
155 Объявляет — const FName DummyElementType_Untyped = "DummyElementType_Untyped";
156 Вызывает Registry->RegisterElementType(DummyElementType_Untyped, true)
157 Вызывает Registry->RegisterElementInterface<ITestTypedElementInterfaceA>(DummyElementType_Untyped, NewObject<UTestTypedElementInterfaceA_ImplUntyped>())
159 Объявляет — TTypedElementOwner<FTestTypedElementData> TypedElement1 = Registry->CreateElement<FTestTypedElementData>(DummyElementType_Typed);
160 Записывает в TypedElement1.GetDataChecked().InternalElementId значение "TypedElement1"
161 Объявляет — TTypedElementOwner<FTestTypedElementData> TypedElement2 = Registry->CreateElement<FTestTypedElementData>(DummyElementType_Typed);
162 Записывает в TypedElement2.GetDataChecked().InternalElementId значение "TypedElement2"
163 Объявляет — TTypedElementOwner<FTestTypedElementData> TypedElement3 = Registry->CreateElement<FTestTypedElementData>(DummyElementType_Typed);
164 Записывает в TypedElement3.GetDataChecked().InternalElementId значение "TypedElement3"
166 Объявляет — FTypedElementOwner UntypedElement1 = Registry->CreateElement(DummyElementType_Untyped, 0);
167 Объявляет — FTypedElementOwner UntypedElement2 = Registry->CreateElement(DummyElementType_Untyped, 1);
168 Объявляет — FTypedElementOwner UntypedElement3 = Registry->CreateElement(DummyElementType_Untyped, 2);
170 Вызывает TestInterfaceAccess(TypedElement1.AcquireHandle())
171 Вызывает TestInterfaceAccess(UntypedElement1.AcquireHandle())
173 Объявляет — FTypedElementListPtr ElementList = Registry->CreateElementList();
174 Вызывает ElementList->Reserve(6)
175 Вызывает ElementList->Add(TypedElement1)
176 Вызывает ElementList->Add(TypedElement2)
177 Вызывает ElementList->Add(TypedElement3)
178 Вызывает ElementList->Add(UntypedElement1)
179 Вызывает ElementList->Add(UntypedElement2)
180 Вызывает ElementList->Add(UntypedElement3)
182 Вызывает ElementList->ForEachElementHandle([&TestInterfaceAccess](const FTypedElementHandle& InElementHandle) { TestInterfaceAccess(InElementHandle); return true; })
188 Вызывает ElementList->ForEachElement<ITestTypedElementInterfaceA>([&TestInterfaceAHandle](const TTypedElement<ITestTypedElementInterfaceA>& InElementHandle) { TestInterfaceAHandle(InElementHandle); return true; })
195 Вызывает ElementList->ForEachElement<ITestTypedElementInterfaceC>([&TestInterfaceCHandle](const TTypedElement<ITestTypedElementInterfaceC>& InElementHandle) { TestInterfaceCHandle(InElementHandle); return true; })
201 Вызывает ElementList.Reset()
205 Объявляет — FScriptTypedElementHandle ScriptHandleTyped = Registry->CreateScriptHandle(TypedElement1.GetId());
206 Вызывает check(ScriptHandleTyped.IsSet())
208 Объявляет — FScriptTypedElementHandle ScriptHandleUntyped = Registry->CreateScriptHandle(UntypedElement1.GetId());
209 Вызывает check(ScriptHandleUntyped.IsSet())
211 Вызывает Registry->DestroyElement(TypedElement1)
212 Вызывает Registry->DestroyElement(TypedElement2)
213 Вызывает Registry->DestroyElement(TypedElement3)
215 Вызывает Registry->DestroyElement(UntypedElement1)
216 Вызывает Registry->DestroyElement(UntypedElement2)
217 Вызывает Registry->DestroyElement(UntypedElement3)
219 Вызывает check(!ScriptHandleTyped.IsSet())
220 Вызывает check(!ScriptHandleUntyped.IsSet())
223 Вызывает Registry->ProcessDeferredElementsToDestroy()
225 Возвращает true
```

<a id="sym-1581482"></a>

## FTypedElementRegistrySmokeTest::RunTest::__anon1ff214510102

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.cpp, строка 77 · function

```
FTypedElementRegistrySmokeTest::RunTest::__anon1ff214510102(const TTypedElement<ITestTypedElementInterfaceA>& InElementDataInterfaceHandle)
```

Лямбда AST · строки 77–85

```
76 Захват лямбды — []
79 Вызывает InElementDataInterfaceHandle.SetDisplayName(FText())
80 Вызывает InElementDataInterfaceHandle.GetDisplayName()
83 Вызывает InElementDataInterfaceHandle.GetInterfaceChecked().SetDisplayName(InElementDataInterfaceHandle, FText())
84 Вызывает InElementDataInterfaceHandle.GetInterfaceChecked().GetDisplayName(InElementDataInterfaceHandle)
```

<a id="sym-1581483"></a>

## FTypedElementRegistrySmokeTest::RunTest::__anon1ff214510202

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.cpp, строка 88 · function

```
FTypedElementRegistrySmokeTest::RunTest::__anon1ff214510202(TTypedElement<ITestTypedElementInterfaceB>& InElementDataInterfaceHandle)
```

Лямбда AST · строки 88–95

```
87 Захват лямбды — []
90 Вызывает InElementDataInterfaceHandle.MarkAsTested()
94 Вызывает InElementDataInterfaceHandle.GetInterfaceChecked().MarkAsTested(InElementDataInterfaceHandle)
```

<a id="sym-1581484"></a>

## FTypedElementRegistrySmokeTest::RunTest::__anon1ff214510302

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.cpp, строка 98 · function

```
FTypedElementRegistrySmokeTest::RunTest::__anon1ff214510302(const TTypedElement<ITestTypedElementInterfaceC>& InElementDataInterfaceHandle)
```

Лямбда AST · строки 98–104

```
97 Захват лямбды — []
100 Вызывает InElementDataInterfaceHandle.GetIsTested()
103 Вызывает InElementDataInterfaceHandle.GetInterfaceChecked().GetIsTested(InElementDataInterfaceHandle)
```

<a id="sym-1581485"></a>

## FTypedElementRegistrySmokeTest::RunTest::__anon1ff214510402

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.cpp, строка 107 · function

```
FTypedElementRegistrySmokeTest::RunTest::__anon1ff214510402(const FTypedElementHandle& InElementHandle)
```

Лямбда AST · строки 107–144

```
106 Захват лямбды — [&Registry, &TestInterfaceAHandle, &TestInterfaceBHandle, &TestInterfaceCHandle]
109 Если (ITestTypedElementInterfaceA* Interface = Registry->GetElementInterface<ITestTypedElementInterfaceA>(InElementHandle))
111   Вызывает Interface->SetDisplayName(InElementHandle, FText())
112   Вызывает Interface->GetDisplayName(InElementHandle)
116 Если (TTypedElement<ITestTypedElementInterfaceA> Element = Registry->GetElement<ITestTypedElementInterfaceA>(InElementHandle))
118   Вызывает TestInterfaceAHandle(Element)
122 Если (ITestTypedElementInterfaceB* Interface = Registry->GetElementInterface<ITestTypedElementInterfaceB>(InElementHandle))
124   Вызывает Interface->MarkAsTested(InElementHandle)
128 Если (TTypedElement<ITestTypedElementInterfaceB> Element = Registry->GetElement<ITestTypedElementInterfaceB>(InElementHandle))
130   Вызывает TestInterfaceBHandle(Element)
134 Если (ITestTypedElementInterfaceC* Interface = Registry->GetElementInterface<ITestTypedElementInterfaceC>(InElementHandle))
136   Вызывает Interface->GetIsTested(InElementHandle)
140 Если (TTypedElement<ITestTypedElementInterfaceC> Element = Registry->GetElement<ITestTypedElementInterfaceC>(InElementHandle))
142   Вызывает TestInterfaceCHandle(Element)
```

<a id="sym-1581486"></a>

## FTypedElementRegistrySmokeTest::RunTest::__anon1ff214510502

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.cpp, строка 183 · function

```
FTypedElementRegistrySmokeTest::RunTest::__anon1ff214510502(const FTypedElementHandle& InElementHandle)
```

Лямбда AST · строки 183–186

```
182 Захват лямбды — [&TestInterfaceAccess]
184 Вызывает TestInterfaceAccess(InElementHandle)
185 Возвращает true
```

<a id="sym-1581487"></a>

## FTypedElementRegistrySmokeTest::RunTest::__anon1ff214510602

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.cpp, строка 189 · function

```
FTypedElementRegistrySmokeTest::RunTest::__anon1ff214510602(const TTypedElement<ITestTypedElementInterfaceA>& InElementHandle)
```

Лямбда AST · строки 189–192

```
188 Захват лямбды — [&TestInterfaceAHandle]
190 Вызывает TestInterfaceAHandle(InElementHandle)
191 Возвращает true
```

<a id="sym-1581488"></a>

## FTypedElementRegistrySmokeTest::RunTest::__anon1ff214510702

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.cpp, строка 196 · function

```
FTypedElementRegistrySmokeTest::RunTest::__anon1ff214510702(const TTypedElement<ITestTypedElementInterfaceC>& InElementHandle)
```

Лямбда AST · строки 196–199

```
195 Захват лямбды — [&TestInterfaceCHandle]
197 Вызывает TestInterfaceCHandle(InElementHandle)
198 Возвращает true
```

<a id="sym-1581489"></a>

## FTypedElementRegistryPerfTest::RunTest

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.cpp, строка 229 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTypedElementRegistryPerfTest,"System.Runtime.TypedElementRegistry.PerfTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::PerfFilter)bool FTypedElementRegistryPerfTest::RunTest(const FString & Parameters)
```

AST · строки 229–342

```
231 Объявляет — constexpr int32 NumHandlesToTest = 1000000;
233 Объявляет — UTypedElementRegistry* Registry = NewObject<UTypedElementRegistry>();
235 Объявляет — const FName DummyElementType_Typed = "DummyElementType_Typed";
236 Вызывает Registry->RegisterElementType<FTestTypedElementData, true>(DummyElementType_Typed)
237 Вызывает Registry->RegisterElementInterface<ITestTypedElementInterfaceA>(DummyElementType_Typed, NewObject<UTestTypedElementInterfaceA_ImplTyped>())
239 Объявляет — const FName DummyElementType_Untyped = "DummyElementType_Untyped";
240 Вызывает Registry->RegisterElementType(DummyElementType_Untyped, true)
241 Вызывает Registry->RegisterElementInterface<ITestTypedElementInterfaceA>(DummyElementType_Untyped, NewObject<UTestTypedElementInterfaceA_ImplUntyped>())
243 Объявляет — TArray<TTypedElementOwner<FTestTypedElementData>> TypedOwnerHandles;
244 Объявляет — TArray<FTypedElementOwner> UntypedOwnerHandles;
245 Объявляет — FTypedElementListPtr ElementList = Registry->CreateElementList();
249 Вызывает TypedOwnerHandles.Reserve(NumHandlesToTest)
251 Объявляет — FScopedDurationTimeLogger Timer(FString::Printf(TEXT("Creating %d typed handles"), NumHandlesToTest));
252 Цикл — for (int32 Index = 0; Index < NumHandlesToTest; ++Index)
254   Вызывает TypedOwnerHandles.Emplace(Registry->CreateElement<FTestTypedElementData>(DummyElementType_Typed))
261 Вызывает UntypedOwnerHandles.Reserve(NumHandlesToTest)
263 Объявляет — FScopedDurationTimeLogger Timer(FString::Printf(TEXT("Creating %d untyped handles"), NumHandlesToTest));
264 Цикл — for (int32 Index = 0; Index < NumHandlesToTest; ++Index)
266   Вызывает UntypedOwnerHandles.Emplace(Registry->CreateElement(DummyElementType_Untyped, Index))
273 Объявляет — FScopedDurationTimeLogger Timer(FString::Printf(TEXT("Appending %d typed handles to list"), TypedOwnerHandles.Num() + UntypedOwnerHandles.Num()));
274 Вызывает ElementList->Reserve(TypedOwnerHandles.Num() + UntypedOwnerHandles.Num())
275 Вызывает ElementList->Append(TypedOwnerHandles)
276 Вызывает ElementList->Append(UntypedOwnerHandles)
281 Объявляет — FScopedDurationTimeLogger Timer(FString::Printf(TEXT("Finding %d interfaces from list"), ElementList->Num()));
282 Вызывает ElementList->ForEachElementHandle([Registry](const FTypedElementHandle& InElementHandle) { Registry->GetElementInterface<ITestTypedElementInterfaceA>(InElementHandle); return true; })
291 Объявляет — FScopedDurationTimeLogger Timer(FString::Printf(TEXT("Finding %d elements from list"), ElementList->Num()));
292 Вызывает ElementList->ForEachElementHandle([Registry](const FTypedElementHandle& InElementHandle) { Registry->GetElement<ITestTypedElementInterfaceA>(InElementHandle); return true; })
301 Объявляет — FScopedDurationTimeLogger Timer(FString::Printf(TEXT("Enumerating %d elements in list"), ElementList->Num()));
302 Вызывает ElementList->ForEachElement<ITestTypedElementInterfaceA>([Registry](const TTypedElement<ITestTypedElementInterfaceA>& InElementHandle) { return true; })
310 Объявляет — FScopedDurationTimeLogger Timer(FString::Printf(TEXT("Reset %d elements in list"), ElementList->Num()));
311 Вызывает ElementList.Reset()
317 Объявляет — FScopedDurationTimeLogger Timer(FString::Printf(TEXT("Destroying %d typed handles"), TypedOwnerHandles.Num()));
318 Перебор — for (TTypedElementOwner<FTestTypedElementData>& TypedOwnerHandle : TypedOwnerHandles)
320   Вызывает Registry->DestroyElement(TypedOwnerHandle)
323 Вызывает TypedOwnerHandles.Reset()
329 Объявляет — FScopedDurationTimeLogger Timer(FString::Printf(TEXT("Destroying %d untyped handles"), UntypedOwnerHandles.Num()));
330 Перебор — for (FTypedElementOwner& UntypedOwnerHandle : UntypedOwnerHandles)
332   Вызывает Registry->DestroyElement(UntypedOwnerHandle)
335 Вызывает UntypedOwnerHandles.Reset()
339 Вызывает Registry->ProcessDeferredElementsToDestroy()
341 Возвращает true
```

<a id="sym-1581490"></a>

## FTypedElementRegistryPerfTest::RunTest::__anon1ff214510802

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.cpp, строка 283 · function

```
FTypedElementRegistryPerfTest::RunTest::__anon1ff214510802(const FTypedElementHandle& InElementHandle)
```

Лямбда AST · строки 283–286

```
282 Захват лямбды — [Registry]
284 Вызывает Registry->GetElementInterface<ITestTypedElementInterfaceA>(InElementHandle)
285 Возвращает true
```

<a id="sym-1581491"></a>

## FTypedElementRegistryPerfTest::RunTest::__anon1ff214510902

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.cpp, строка 293 · function

```
FTypedElementRegistryPerfTest::RunTest::__anon1ff214510902(const FTypedElementHandle& InElementHandle)
```

Лямбда AST · строки 293–296

```
292 Захват лямбды — [Registry]
294 Вызывает Registry->GetElement<ITestTypedElementInterfaceA>(InElementHandle)
295 Возвращает true
```

<a id="sym-1581492"></a>

## FTypedElementRegistryPerfTest::RunTest::__anon1ff214510a02

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.cpp, строка 303 · function

```
FTypedElementRegistryPerfTest::RunTest::__anon1ff214510a02(const TTypedElement<ITestTypedElementInterfaceA>& InElementHandle)
```

Лямбда AST · строки 303–305

```
302 Захват лямбды — [Registry]
304 Возвращает true
```

<a id="sym-1581493"></a>

## ITestTypedElementInterfaceA::GetDisplayName

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.h, строка 24 · function

```
FText ITestTypedElementInterfaceA::GetDisplayName(const FTypedElementHandle & InElementHandle)
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает FText()
```

<a id="sym-1581494"></a>

## ITestTypedElementInterfaceA::SetDisplayName

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.h, строка 26 · function

```
bool ITestTypedElementInterfaceA::SetDisplayName(const FTypedElementHandle & InElementHandle,FText InNewName,bool bNotify=true)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-1581495"></a>

## ITestTypedElementInterfaceA::GetDisplayName

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.h, строка 29 · function

```
FText ITestTypedElementInterfaceA::GetDisplayName(const FScriptTypedElementHandle & InElementHandle)
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает FText()
```

<a id="sym-1581496"></a>

## ITestTypedElementInterfaceA::SetDisplayName

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.h, строка 32 · function

```
bool ITestTypedElementInterfaceA::SetDisplayName(const FScriptTypedElementHandle & InElementHandle,FText InNewName,bool bNotify=true)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-1581497"></a>

## ITestTypedElementInterfaceB::MarkAsTested

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.h, строка 46 · function

```
bool ITestTypedElementInterfaceB::MarkAsTested(const FTypedElementHandle & InElementHandle)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–46

```
46 Возвращает false
```

<a id="sym-1581498"></a>

## ITestTypedElementInterfaceB::MarkAsTested

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.h, строка 49 · function

```
bool ITestTypedElementInterfaceB::MarkAsTested(const FScriptTypedElementHandle & InElementHandle)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–49

```
49 Возвращает false
```

<a id="sym-1581499"></a>

## ITestTypedElementInterfaceC::GetIsTested

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.h, строка 63 · function

```
bool ITestTypedElementInterfaceC::GetIsTested(const FTypedElementHandle & InElementHandle) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 63–63

```
63 Возвращает false
```

<a id="sym-1581500"></a>

## ITestTypedElementInterfaceC::GetIsTested

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.h, строка 66 · function

```
bool ITestTypedElementInterfaceC::GetIsTested(const FScriptTypedElementHandle & InElementHandle) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 66–66

```
66 Возвращает false
```

<a id="sym-1581501"></a>

## TTypedElement::GetDisplayName

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.h, строка 72 · function

```
FText TTypedElement::GetDisplayName() const
```

Возвращает результат InterfacePtr->GetDisplayName с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает InterfacePtr->GetDisplayName(*this)
```

<a id="sym-1581502"></a>

## TTypedElement::SetDisplayName

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.h, строка 73 · function

```
bool TTypedElement::SetDisplayName(FText InNewName,bool bNotify=true) const
```

Возвращает результат InterfacePtr->SetDisplayName с аргументами *this, InNewName, bNotify. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает InterfacePtr->SetDisplayName(*this, InNewName, bNotify)
```

<a id="sym-1581503"></a>

## TTypedElement::MarkAsTested

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.h, строка 79 · function

```
bool TTypedElement::MarkAsTested()
```

Возвращает результат InterfacePtr->MarkAsTested с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает InterfacePtr->MarkAsTested(*this)
```

<a id="sym-1581504"></a>

## TTypedElement::GetIsTested

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.h, строка 85 · function

```
bool TTypedElement::GetIsTested() const
```

Возвращает результат InterfacePtr->GetIsTested с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает InterfacePtr->GetIsTested(*this)
```

<a id="sym-1581505"></a>

## FTestTypedElementData::UE_DECLARE_TYPED_ELEMENT_DATA_RTTI

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.h, строка 93 · prototype

```
FTestTypedElementData::UE_DECLARE_TYPED_ELEMENT_DATA_RTTI(FTestTypedElementData)
```

[Одноимённые определения макроса](macros.md#macro-1926)

<a id="sym-1581506"></a>

## UTestTypedElementInterfaceA_ImplTyped::GetDisplayName

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.h, строка 104 · prototype

```
FText UTestTypedElementInterfaceA_ImplTyped::GetDisplayName(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581475)

<a id="sym-1581507"></a>

## UTestTypedElementInterfaceA_ImplTyped::SetDisplayName

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.h, строка 105 · prototype

```
bool UTestTypedElementInterfaceA_ImplTyped::SetDisplayName(const FTypedElementHandle & InElementHandle,FText InNewName,bool bNotify)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581476)

<a id="sym-1581508"></a>

## UTestTypedElementInterfaceA_ImplUntyped::GetDisplayName

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.h, строка 117 · prototype

```
FText UTestTypedElementInterfaceA_ImplUntyped::GetDisplayName(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581477)

<a id="sym-1581509"></a>

## UTestTypedElementInterfaceA_ImplUntyped::SetDisplayName

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.h, строка 118 · prototype

```
bool UTestTypedElementInterfaceA_ImplUntyped::SetDisplayName(const FTypedElementHandle & InElementHandle,FText InNewName,bool bNotify)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581478)

<a id="sym-1581510"></a>

## UTestTypedElementInterfaceBAndC_Typed::MarkAsTested

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.h, строка 130 · prototype

```
bool UTestTypedElementInterfaceBAndC_Typed::MarkAsTested(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581479)

<a id="sym-1581511"></a>

## UTestTypedElementInterfaceBAndC_Typed::GetIsTested

Source/Runtime/TypedElementFramework/Private/TypedElementFrameworkTests.h, строка 131 · prototype

```
bool UTestTypedElementInterfaceBAndC_Typed::GetIsTested(const FTypedElementHandle & InElementHandle) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581480)

<a id="sym-1581512"></a>

## UE::MakeDefault

Source/Runtime/TypedElementFramework/Public/DataStorage/CommonTypes.h, строка 53 · function

```
T UE::MakeDefault()
```

AST · строки 53–63

```
55 Если (std::is_void_v<T>)
57   Завершает вызов без значения
59 Иначе
61   Возвращает T{}
```

<a id="sym-1581513"></a>

## UE::Editor::DataStorage::FValueTag::FValueTag

Source/Runtime/TypedElementFramework/Public/DataStorage/CommonTypes.h, строка 86 · prototype

```
UE::Editor::DataStorage::FValueTag::FValueTag(const FName & InName)
```

[Разбор связанной реализации](symbols-1581.md#sym-1580942)

<a id="sym-1581514"></a>

## UE::Editor::DataStorage::FValueTag::GetName

Source/Runtime/TypedElementFramework/Public/DataStorage/CommonTypes.h, строка 88 · prototype

```
const FName & UE::Editor::DataStorage::FValueTag::GetName() const
```

[Разбор связанной реализации](symbols-1581.md#sym-1580941)

<a id="sym-1581515"></a>

## UE::Editor::DataStorage::FValueTag::operator ==

Source/Runtime/TypedElementFramework/Public/DataStorage/CommonTypes.h, строка 89 · prototype

```
bool UE::Editor::DataStorage::FValueTag::operator ==(const FValueTag & Other) const
```

Явное объявление · строки 89–89

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1581516"></a>

## UE::Editor::DataStorage::FDynamicColumnDescription::operator ==

Source/Runtime/TypedElementFramework/Public/DataStorage/CommonTypes.h, строка 104 · prototype

```
bool UE::Editor::DataStorage::FDynamicColumnDescription::operator ==(const FDynamicColumnDescription &) const
```

Явное объявление · строки 104–104

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1581517"></a>

## UE::Editor::DataStorage::TVariantName::TVariantName

Source/Runtime/TypedElementFramework/Public/DataStorage/CommonTypes.h, строка 195 · prototype

```
UE::Editor::DataStorage::TVariantName::TVariantName()
```

Реализация для этой записи пока не установлена.

<a id="sym-1581518"></a>

## UE::Editor::DataStorage::TVariantName::TVariantName

Source/Runtime/TypedElementFramework/Public/DataStorage/CommonTypes.h, строка 196 · function

```
UE::Editor::DataStorage::TVariantName::TVariantName(const char (& InName)[N])
```

Передаёт управление std::copy_n с аргументами InName, N - 1, Name. Сам вызов записан как отдельная инструкция.

AST · строки 196–199

```
198 Вызывает std::copy_n(InName, N - 1, Name)
```

<a id="sym-1581519"></a>

## UE::Editor::DataStorage::TVariantName::GetName

Source/Runtime/TypedElementFramework/Public/DataStorage/CommonTypes.h, строка 201 · function

```
FName UE::Editor::DataStorage::TVariantName::GetName() const
```

AST · строки 201–204

```
203 Возвращает N > 1 ? FName(N - 1, Name) : NAME_None
```

<a id="sym-1581520"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/TypedElementFramework/Public/DataStorage/Debug/Log.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogEditorDataStorage,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1581521"></a>

## UE::Editor::DataStorage::OnEditorDataStorageFeaturesEnabled

Source/Runtime/TypedElementFramework/Public/DataStorage/Features.h, строка 16 · prototype

```
FSimpleMulticastDelegate & UE::Editor::DataStorage::OnEditorDataStorageFeaturesEnabled()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580945)

<a id="sym-1581522"></a>

## UE::Editor::DataStorage::AreEditorDataStorageFeaturesEnabled

Source/Runtime/TypedElementFramework/Public/DataStorage/Features.h, строка 17 · prototype

```
bool UE::Editor::DataStorage::AreEditorDataStorageFeaturesEnabled()
```

[Разбор связанной реализации](symbols-1581.md#sym-1580946)

<a id="sym-1581523"></a>

## UE::Editor::DataStorage::GetDataStorageFeature

Source/Runtime/TypedElementFramework/Public/DataStorage/Features.h, строка 20 · function

```
const T * UE::Editor::DataStorage::GetDataStorageFeature(const FName InName)
```

AST · строки 20–27

```
22 Если (IModularFeatures::Get().IsModularFeatureAvailable(InName))
24   Возвращает &IModularFeatures::Get().GetModularFeature<T>(InName)
26 Возвращает nullptr
```

<a id="sym-1581524"></a>

## UE::Editor::DataStorage::GetMutableDataStorageFeature

Source/Runtime/TypedElementFramework/Public/DataStorage/Features.h, строка 30 · function

```
T * UE::Editor::DataStorage::GetMutableDataStorageFeature(const FName InName)
```

AST · строки 30–37

```
32 Если (IModularFeatures::Get().IsModularFeatureAvailable(InName))
34   Возвращает &IModularFeatures::Get().GetModularFeature<T>(InName)
36 Возвращает nullptr
```

<a id="sym-1581525"></a>

## UE::Editor::DataStorage::FHierarchyHandle::operator ==

Source/Runtime/TypedElementFramework/Public/DataStorage/Handles.h, строка 31 · function

```
bool UE::Editor::DataStorage::FHierarchyHandle::operator ==(FHierarchyHandle Other) const
```

Результат определяет оператор == для левого операнда Reserved и правого операнда Other.Reserved.

AST · строки 31–34

```
33 Возвращает Reserved == Other.Reserved
```

<a id="sym-1581526"></a>

## FTedsRowHandle::operator UE::Editor::DataStorage::RowHandle

Source/Runtime/TypedElementFramework/Public/DataStorage/Handles.h, строка 51 · function

```
FTedsRowHandle::operator UE::Editor::DataStorage::RowHandle() const
```

Границы Ctags · строки 51–54

```
53 Возвращает RowHandle
```

<a id="sym-1581527"></a>

## FTedsRowHandle::operator =

Source/Runtime/TypedElementFramework/Public/DataStorage/Handles.h, строка 56 · function

```
FTedsRowHandle & FTedsRowHandle::operator =(UE::Editor::DataStorage::RowHandle InRowHandle)
```

Границы Ctags · строки 56–60

```
58 Записывает в RowHandle значение InRowHandle
59 Возвращает *this
```

<a id="sym-1581528"></a>

## FTedsRowHandle::IsValid

Source/Runtime/TypedElementFramework/Public/DataStorage/Handles.h, строка 62 · function

```
bool FTedsRowHandle::IsValid() const
```

Результат определяет оператор != для левого операнда RowHandle и правого операнда UE::Editor::DataStorage::InvalidRowHandle.

AST · строки 62–65

```
64 Возвращает RowHandle != UE::Editor::DataStorage::InvalidRowHandle
```

<a id="sym-1581529"></a>

## GetTypeHash

Source/Runtime/TypedElementFramework/Public/DataStorage/Handles.h, строка 67 · function

```
uint32 GetTypeHash(const FTedsRowHandle & Key)
```

Возвращает результат GetTypeHash с аргументами Key.RowHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает GetTypeHash(Key.RowHandle)
```

<a id="sym-1581530"></a>

## FTedsTableHandle::operator UE::Editor::DataStorage::TableHandle

Source/Runtime/TypedElementFramework/Public/DataStorage/Handles.h, строка 88 · function

```
FTedsTableHandle::operator UE::Editor::DataStorage::TableHandle() const
```

Границы Ctags · строки 88–91

```
90 Возвращает TableHandle
```

<a id="sym-1581531"></a>

## FTedsTableHandle::operator =

Source/Runtime/TypedElementFramework/Public/DataStorage/Handles.h, строка 93 · function

```
FTedsTableHandle & FTedsTableHandle::operator =(UE::Editor::DataStorage::TableHandle InTableHandle)
```

Границы Ctags · строки 93–97

```
95 Записывает в TableHandle значение InTableHandle
96 Возвращает *this
```

<a id="sym-1581532"></a>

## FTedsTableHandle::IsValid

Source/Runtime/TypedElementFramework/Public/DataStorage/Handles.h, строка 99 · function

```
bool FTedsTableHandle::IsValid() const
```

Результат определяет оператор != для левого операнда TableHandle и правого операнда UE::Editor::DataStorage::InvalidTableHandle.

AST · строки 99–102

```
101 Возвращает TableHandle != UE::Editor::DataStorage::InvalidTableHandle
```

<a id="sym-1581533"></a>

## GetTypeHash

Source/Runtime/TypedElementFramework/Public/DataStorage/Handles.h, строка 104 · function

```
uint32 GetTypeHash(const FTedsTableHandle & Key)
```

Возвращает результат GetTypeHash с аргументами Key.TableHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает GetTypeHash(Key.TableHandle)
```

<a id="sym-1581534"></a>

## UE::Editor::DataStorage::FKeyIssue::FKeyIssue

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 24 · prototype

```
UE::Editor::DataStorage::FKeyIssue::FKeyIssue()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1581535"></a>

## UE::Editor::DataStorage::FKeyIssue::FKeyIssue

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 25 · prototype

```
UE::Editor::DataStorage::FKeyIssue::FKeyIssue(const FString::ElementType * Description)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581008)

<a id="sym-1581536"></a>

## UE::Editor::DataStorage::FKeyIssue::FKeyIssue

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 26 · prototype

```
UE::Editor::DataStorage::FKeyIssue::FKeyIssue(FString Description)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581009)

<a id="sym-1581537"></a>

## UE::Editor::DataStorage::FKeyIssue::FKeyIssue

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 27 · prototype

```
UE::Editor::DataStorage::FKeyIssue::FKeyIssue(FStringView Description)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581010)

<a id="sym-1581538"></a>

## UE::Editor::DataStorage::FKeyIssue::FKeyIssue

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 28 · prototype

```
UE::Editor::DataStorage::FKeyIssue::FKeyIssue(const FKeyIssueView & Description)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581011)

<a id="sym-1581539"></a>

## UE::Editor::DataStorage::FKeyIssue::operator ==

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 30 · prototype

```
bool UE::Editor::DataStorage::FKeyIssue::operator ==(const FKeyIssue & Rhs) const
```

Явное объявление · строки 30–30

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1581540"></a>

## UE::Editor::DataStorage::FKeyIssue::operator !=

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 31 · prototype

```
bool UE::Editor::DataStorage::FKeyIssue::operator !=(const FKeyIssue & Rhs) const
```

Явное объявление · строки 31–31

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1581541"></a>

## UE::Editor::DataStorage::FKeyIssue::operator ==

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 32 · prototype

```
bool UE::Editor::DataStorage::FKeyIssue::operator ==(const FKeyIssueView & Rhs) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581012)

<a id="sym-1581542"></a>

## UE::Editor::DataStorage::FKeyIssue::operator !=

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 33 · prototype

```
bool UE::Editor::DataStorage::FKeyIssue::operator !=(const FKeyIssueView & Rhs) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581013)

<a id="sym-1581543"></a>

## UE::Editor::DataStorage::FKeyIssueView::FKeyIssueView

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 40 · prototype

```
UE::Editor::DataStorage::FKeyIssueView::FKeyIssueView()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1581544"></a>

## UE::Editor::DataStorage::FKeyIssueView::FKeyIssueView

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 41 · prototype

```
UE::Editor::DataStorage::FKeyIssueView::FKeyIssueView(FStringView Description)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581014)

<a id="sym-1581545"></a>

## UE::Editor::DataStorage::FKeyIssueView::FKeyIssueView

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 42 · prototype

```
UE::Editor::DataStorage::FKeyIssueView::FKeyIssueView(const FKeyIssue & Description)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581015)

<a id="sym-1581546"></a>

## UE::Editor::DataStorage::FKeyIssueView::operator ==

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 44 · prototype

```
bool UE::Editor::DataStorage::FKeyIssueView::operator ==(const FKeyIssueView & Rhs) const
```

Явное объявление · строки 44–44

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1581547"></a>

## UE::Editor::DataStorage::FKeyIssueView::operator !=

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 45 · prototype

```
bool UE::Editor::DataStorage::FKeyIssueView::operator !=(const FKeyIssueView & Rhs) const
```

Явное объявление · строки 45–45

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1581548"></a>

## UE::Editor::DataStorage::FKeyIssueView::operator ==

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 46 · prototype

```
bool UE::Editor::DataStorage::FKeyIssueView::operator ==(const FKeyIssue & Rhs) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581016)

<a id="sym-1581549"></a>

## UE::Editor::DataStorage::FKeyIssueView::operator !=

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 47 · prototype

```
bool UE::Editor::DataStorage::FKeyIssueView::operator !=(const FKeyIssue & Rhs) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581017)

<a id="sym-1581550"></a>

## UE::Editor::DataStorage::FMapKey::FMapKey

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 60 · prototype

```
UE::Editor::DataStorage::FMapKey::FMapKey()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1581551"></a>

## UE::Editor::DataStorage::FMapKey::FMapKey

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 62 · prototype

```
UE::Editor::DataStorage::FMapKey::FMapKey(const FMapKey & Key)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581020)

<a id="sym-1581552"></a>

## UE::Editor::DataStorage::FMapKey::FMapKey

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 63 · prototype

```
UE::Editor::DataStorage::FMapKey::FMapKey(FMapKey && Rhs)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581018)

<a id="sym-1581553"></a>

## UE::Editor::DataStorage::FMapKey::FMapKey

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 64 · prototype

```
UE::Editor::DataStorage::FMapKey::FMapKey(FKeyIssue Key)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581021)

<a id="sym-1581554"></a>

## UE::Editor::DataStorage::FMapKey::FMapKey

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 65 · prototype

```
UE::Editor::DataStorage::FMapKey::FMapKey(const void * Key)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581022)

<a id="sym-1581555"></a>

## UE::Editor::DataStorage::FMapKey::FMapKey

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 66 · prototype

```
UE::Editor::DataStorage::FMapKey::FMapKey(const UObject * Key)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581023)

<a id="sym-1581556"></a>

## UE::Editor::DataStorage::FMapKey::FMapKey

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 67 · prototype

```
UE::Editor::DataStorage::FMapKey::FMapKey(int64 Key)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581024)

<a id="sym-1581557"></a>

## UE::Editor::DataStorage::FMapKey::FMapKey

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 68 · prototype

```
UE::Editor::DataStorage::FMapKey::FMapKey(uint64 Key)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581025)

<a id="sym-1581558"></a>

## UE::Editor::DataStorage::FMapKey::FMapKey

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 69 · prototype

```
UE::Editor::DataStorage::FMapKey::FMapKey(float Key)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581026)

<a id="sym-1581559"></a>

## UE::Editor::DataStorage::FMapKey::FMapKey

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 70 · prototype

```
UE::Editor::DataStorage::FMapKey::FMapKey(double Key)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581027)

<a id="sym-1581560"></a>

## UE::Editor::DataStorage::FMapKey::FMapKey

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 71 · prototype

```
UE::Editor::DataStorage::FMapKey::FMapKey(FString Key)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581028)

<a id="sym-1581561"></a>

## UE::Editor::DataStorage::FMapKey::FMapKey

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 72 · prototype

```
UE::Editor::DataStorage::FMapKey::FMapKey(FName Key)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581029)

<a id="sym-1581562"></a>

## UE::Editor::DataStorage::FMapKey::FMapKey

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 73 · prototype

```
UE::Editor::DataStorage::FMapKey::FMapKey(FSoftObjectPath Key)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581030)

<a id="sym-1581563"></a>

## UE::Editor::DataStorage::FMapKey::operator =

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 75 · prototype

```
FMapKey & UE::Editor::DataStorage::FMapKey::operator =(const FMapKey & Rhs)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581035)

<a id="sym-1581564"></a>

## UE::Editor::DataStorage::FMapKey::operator =

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 76 · prototype

```
FMapKey & UE::Editor::DataStorage::FMapKey::operator =(FMapKey && Rhs)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581019)

<a id="sym-1581565"></a>

## UE::Editor::DataStorage::FMapKey::operator ==

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 78 · prototype

```
bool UE::Editor::DataStorage::FMapKey::operator ==(const FMapKey & Rhs) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581036)

<a id="sym-1581566"></a>

## UE::Editor::DataStorage::FMapKey::operator ==

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 79 · prototype

```
bool UE::Editor::DataStorage::FMapKey::operator ==(const FMapKeyView & Rhs) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581037)

<a id="sym-1581567"></a>

## UE::Editor::DataStorage::FMapKey::operator !=

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 80 · prototype

```
bool UE::Editor::DataStorage::FMapKey::operator !=(const FMapKey & Rhs) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581038)

<a id="sym-1581568"></a>

## UE::Editor::DataStorage::FMapKey::operator !=

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 81 · prototype

```
bool UE::Editor::DataStorage::FMapKey::operator !=(const FMapKeyView & Rhs) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581039)

<a id="sym-1581569"></a>

## UE::Editor::DataStorage::FMapKey::CalculateHash

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 83 · prototype

```
uint64 UE::Editor::DataStorage::FMapKey::CalculateHash() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581031)

<a id="sym-1581570"></a>

## UE::Editor::DataStorage::FMapKey::IsSet

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 84 · prototype

```
bool UE::Editor::DataStorage::FMapKey::IsSet() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581032)

<a id="sym-1581571"></a>

## UE::Editor::DataStorage::FMapKey::Clear

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 85 · prototype

```
void UE::Editor::DataStorage::FMapKey::Clear()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581033)

<a id="sym-1581572"></a>

## UE::Editor::DataStorage::FMapKey::ToString

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 86 · prototype

```
FString UE::Editor::DataStorage::FMapKey::ToString() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581034)

<a id="sym-1581573"></a>

## UE::Editor::DataStorage::FMapKey::IsType

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 89 · function

```
bool UE::Editor::DataStorage::FMapKey::IsType() const
```

AST · строки 89–89

```
89 Возвращает Key.IsType<T>()
```

<a id="sym-1581574"></a>

## UE::Editor::DataStorage::FMapKey::GetAs

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 91 · function

```
const T & UE::Editor::DataStorage::FMapKey::GetAs() const
```

Границы Ctags · строки 91–91

```
91 Возвращает Key.Get<T>()
```

<a id="sym-1581575"></a>

## UE::Editor::DataStorage::FMapKeyView::FMapKeyView

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 105 · prototype

```
UE::Editor::DataStorage::FMapKeyView::FMapKeyView()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1581576"></a>

## UE::Editor::DataStorage::FMapKeyView::FMapKeyView

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 106 · prototype

```
UE::Editor::DataStorage::FMapKeyView::FMapKeyView(const FMapKey & InKey)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581040)

<a id="sym-1581577"></a>

## UE::Editor::DataStorage::FMapKeyView::FMapKeyView

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 107 · prototype

```
UE::Editor::DataStorage::FMapKeyView::FMapKeyView(const FKeyIssue & Key)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581041)

<a id="sym-1581578"></a>

## UE::Editor::DataStorage::FMapKeyView::FMapKeyView

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 108 · prototype

```
UE::Editor::DataStorage::FMapKeyView::FMapKeyView(FKeyIssueView Key)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581042)

<a id="sym-1581579"></a>

## UE::Editor::DataStorage::FMapKeyView::FMapKeyView

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 109 · prototype

```
UE::Editor::DataStorage::FMapKeyView::FMapKeyView(const void * Key)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581043)

<a id="sym-1581580"></a>

## UE::Editor::DataStorage::FMapKeyView::FMapKeyView

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 110 · prototype

```
UE::Editor::DataStorage::FMapKeyView::FMapKeyView(const UObject * Key)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581044)

<a id="sym-1581581"></a>

## UE::Editor::DataStorage::FMapKeyView::FMapKeyView

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 111 · prototype

```
UE::Editor::DataStorage::FMapKeyView::FMapKeyView(int64 Key)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581045)

<a id="sym-1581582"></a>

## UE::Editor::DataStorage::FMapKeyView::FMapKeyView

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 112 · prototype

```
UE::Editor::DataStorage::FMapKeyView::FMapKeyView(uint64 Key)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581046)

<a id="sym-1581583"></a>

## UE::Editor::DataStorage::FMapKeyView::FMapKeyView

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 113 · prototype

```
UE::Editor::DataStorage::FMapKeyView::FMapKeyView(float Key)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581047)

<a id="sym-1581584"></a>

## UE::Editor::DataStorage::FMapKeyView::FMapKeyView

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 114 · prototype

```
UE::Editor::DataStorage::FMapKeyView::FMapKeyView(double Key)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581048)

<a id="sym-1581585"></a>

## UE::Editor::DataStorage::FMapKeyView::FMapKeyView

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 115 · prototype

```
UE::Editor::DataStorage::FMapKeyView::FMapKeyView(const FString & Key)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581049)

<a id="sym-1581586"></a>

## UE::Editor::DataStorage::FMapKeyView::FMapKeyView

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 116 · prototype

```
UE::Editor::DataStorage::FMapKeyView::FMapKeyView(FStringView Key)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581050)

<a id="sym-1581587"></a>

## UE::Editor::DataStorage::FMapKeyView::FMapKeyView

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 117 · prototype

```
UE::Editor::DataStorage::FMapKeyView::FMapKeyView(const FName & Key)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581051)

<a id="sym-1581588"></a>

## UE::Editor::DataStorage::FMapKeyView::FMapKeyView

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 118 · prototype

```
UE::Editor::DataStorage::FMapKeyView::FMapKeyView(const FSoftObjectPath & Key)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581052)

<a id="sym-1581589"></a>

## UE::Editor::DataStorage::FMapKeyView::operator =

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 120 · prototype

```
FMapKeyView & UE::Editor::DataStorage::FMapKeyView::operator =(const FMapKey & InKey)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581055)

<a id="sym-1581590"></a>

## UE::Editor::DataStorage::FMapKeyView::CreateKey

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 122 · prototype

```
FMapKey UE::Editor::DataStorage::FMapKeyView::CreateKey() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581056)

<a id="sym-1581591"></a>

## UE::Editor::DataStorage::FMapKeyView::operator ==

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 124 · prototype

```
bool UE::Editor::DataStorage::FMapKeyView::operator ==(const FMapKey & Rhs) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581057)

<a id="sym-1581592"></a>

## UE::Editor::DataStorage::FMapKeyView::operator ==

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 125 · prototype

```
bool UE::Editor::DataStorage::FMapKeyView::operator ==(const FMapKeyView & Rhs) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581058)

<a id="sym-1581593"></a>

## UE::Editor::DataStorage::FMapKeyView::operator !=

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 126 · prototype

```
bool UE::Editor::DataStorage::FMapKeyView::operator !=(const FMapKey & Rhs) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581059)

<a id="sym-1581594"></a>

## UE::Editor::DataStorage::FMapKeyView::operator !=

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 127 · prototype

```
bool UE::Editor::DataStorage::FMapKeyView::operator !=(const FMapKeyView & Rhs) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581060)

<a id="sym-1581595"></a>

## UE::Editor::DataStorage::FMapKeyView::CalculateHash

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 129 · prototype

```
uint64 UE::Editor::DataStorage::FMapKeyView::CalculateHash() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581053)

<a id="sym-1581596"></a>

## UE::Editor::DataStorage::FMapKeyView::ToString

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 130 · prototype

```
FString UE::Editor::DataStorage::FMapKeyView::ToString() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581054)

<a id="sym-1581597"></a>

## UE::Editor::DataStorage::FMapKeyView::IsType

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 133 · function

```
bool UE::Editor::DataStorage::FMapKeyView::IsType() const
```

AST · строки 133–133

```
133 Возвращает Key.IsType<T>()
```

<a id="sym-1581598"></a>

## UE::Editor::DataStorage::FMapKeyView::GetAs

Source/Runtime/TypedElementFramework/Public/DataStorage/MapKey.h, строка 135 · function

```
const T & UE::Editor::DataStorage::FMapKeyView::GetAs() const
```

Границы Ctags · строки 135–135

```
135 Возвращает Key.Get<T>()
```

<a id="sym-1581599"></a>

## UE::Editor::DataStorage::Queries::FColumnBase::FColumnBase

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 24 · prototype

```
UE::Editor::DataStorage::Queries::FColumnBase::FColumnBase()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1581600"></a>

## UE::Editor::DataStorage::Queries::FColumnBase::FColumnBase

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 25 · function

```
UE::Editor::DataStorage::Queries::FColumnBase::FColumnBase(TWeakObjectPtr<const UScriptStruct> ColumnTypeInfo,const FName & InIdentifier)
```

AST · строки 25–28

```
26 Инициализирует — : TypeInfo(ColumnTypeInfo) , Identifier(InIdentifier)
28 Пустое тело функции.
```

<a id="sym-1581601"></a>

## UE::Editor::DataStorage::Queries::TColumn::TColumn

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 34 · function

```
UE::Editor::DataStorage::Queries::TColumn::TColumn()
```

AST · строки 34–34

```
34 Инициализирует — : FColumnBase(T::StaticStruct(), NAME_None)
34 Пустое тело функции.
```

<a id="sym-1581602"></a>

## UE::Editor::DataStorage::Queries::TColumn::TColumn

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 35 · function

```
UE::Editor::DataStorage::Queries::TColumn::TColumn(const FName & Identifier)
```

AST · строки 35–35

```
35 Инициализирует — : FColumnBase(T::StaticStruct(), Identifier)
35 Пустое тело функции.
```

<a id="sym-1581603"></a>

## UE::Editor::DataStorage::Queries::TColumn::__anonaf8c44ee0102

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 42 · function

```
UE::Editor::DataStorage::Queries::TColumn::__anonaf8c44ee0102()
```

Лямбда AST · строки 42–45

```
41 Захват лямбды — []
43 Объявляет — static FName Name = Id.GetName();
44 Возвращает Name
```

<a id="sym-1581604"></a>

## UE::Editor::DataStorage::Queries::TColumn::TColumn

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 41 · function

```
UE::Editor::DataStorage::Queries::TColumn::TColumn()
```

AST · строки 41–45

```
41 Инициализирует — : FColumnBase(T::StaticStruct(), []() { static FName Name = Id.GetName(); return Name; }())
45 Пустое тело функции.
```

<a id="sym-1581605"></a>

## UE::Editor::DataStorage::Queries::TColumn::TColumn

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 51 · function

```
UE::Editor::DataStorage::Queries::TColumn::TColumn(TWeakObjectPtr<const UScriptStruct> ColumnTypeInfo)
```

AST · строки 51–51

```
51 Инициализирует — : FColumnBase(ColumnTypeInfo, NAME_None)
51 Пустое тело функции.
```

<a id="sym-1581606"></a>

## UE::Editor::DataStorage::Queries::TColumn::TColumn

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 52 · function

```
UE::Editor::DataStorage::Queries::TColumn::TColumn(TWeakObjectPtr<const UScriptStruct> ColumnTypeInfo,const FName & Identifier)
```

AST · строки 52–55

```
53 Инициализирует — : FColumnBase(ColumnTypeInfo, Identifier)
54 Пустое тело функции.
```

<a id="sym-1581607"></a>

## UE::Editor::DataStorage::Queries::TColumn

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 57 · prototype

```
UE::Editor::DataStorage::Queries::TColumn(TWeakObjectPtr<const UScriptStruct>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1581608"></a>

## UE::Editor::DataStorage::Queries::TColumn

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 58 · prototype

```
UE::Editor::DataStorage::Queries::TColumn(TWeakObjectPtr<const UScriptStruct>,const FName &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1581609"></a>

## UE::Editor::DataStorage::Queries::IQueryConditionCompileContext::~IQueryConditionCompileContext

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 69 · prototype

```
UE::Editor::DataStorage::Queries::IQueryConditionCompileContext::~IQueryConditionCompileContext()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1581610"></a>

## UE::Editor::DataStorage::Queries::IQueryConditionCompileContext::GenerateDynamicColumn

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 70 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::Queries::IQueryConditionCompileContext::GenerateDynamicColumn(const FDynamicColumnDescription &) const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1581611"></a>

## UE::Editor::DataStorage::Queries::FEditorStorageQueryConditionCompileContext::FEditorStorageQueryConditionCompileContext

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 79 · prototype

```
UE::Editor::DataStorage::Queries::FEditorStorageQueryConditionCompileContext::FEditorStorageQueryConditionCompileContext(ICoreProvider * InDataStorage)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581061)

<a id="sym-1581612"></a>

## UE::Editor::DataStorage::Queries::FEditorStorageQueryConditionCompileContext::GenerateDynamicColumn

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 80 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::Queries::FEditorStorageQueryConditionCompileContext::GenerateDynamicColumn(const FDynamicColumnDescription & Description) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581062)

<a id="sym-1581613"></a>

## UE::Editor::DataStorage::Queries::FConditions::FConditions

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 107 · prototype

```
UE::Editor::DataStorage::Queries::FConditions::FConditions()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581063)

<a id="sym-1581614"></a>

## UE::Editor::DataStorage::Queries::FConditions::FConditions

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 110 · prototype

```
UE::Editor::DataStorage::Queries::FConditions::FConditions(FColumnBase Column)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581064)

Комментарий исходника

```
Not marked as "explicit" to allow conversion from a column. This means that conditions with a single
argument can be written in the same way as ones that use combinations.
```

<a id="sym-1581615"></a>

## UE::Editor::DataStorage::Queries::FConditions::Compile

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 113 · prototype

```
FConditions & UE::Editor::DataStorage::Queries::FConditions::Compile(const IQueryConditionCompileContext & CompileContext)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581093)

Комментарий исходника

```
Compile must be called before using any functions that access the columns
```

<a id="sym-1581616"></a>

## UE::Editor::DataStorage::Queries::FConditions::IsCompiled

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 116 · prototype

```
bool UE::Editor::DataStorage::Queries::FConditions::IsCompiled() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581094)

Комментарий исходника

```
Check whether these query conditions have been compiled
```

<a id="sym-1581617"></a>

## UE::Editor::DataStorage::Queries::FConditions::AppendToString

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 119 · prototype

```
void UE::Editor::DataStorage::Queries::FConditions::AppendToString(FString & Output) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581065)

Комментарий исходника

```
Convert the conditions into a string and append them to the provided string.
```

<a id="sym-1581618"></a>

## UE::Editor::DataStorage::Queries::FConditions::Verify

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 122 · prototype

```
bool UE::Editor::DataStorage::Queries::FConditions::Verify(TConstArrayView<FColumnBase> AvailableColumns) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581069)

Комментарий исходника

```
Runs the provided list of columns through the conditions and returns true if a valid combination of columns is found.
```

<a id="sym-1581619"></a>

## UE::Editor::DataStorage::Queries::FConditions::Verify

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 127 · prototype

```
bool UE::Editor::DataStorage::Queries::FConditions::Verify(TArray<TWeakObjectPtr<const UScriptStruct>> & MatchedColumns,TConstArrayView<FColumnBase> AvailableColumns,bool AvailableColumnsAreSorted=false) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581072)

Комментарий исходника

```
Runs the provided list of columns through the conditions and returns true if a valid combination of columns is found.
This version returns a list of the columns that were used to match the condition.
```

<a id="sym-1581620"></a>

## UE::Editor::DataStorage::Queries::FConditions::Verify

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 132 · prototype

```
bool UE::Editor::DataStorage::Queries::FConditions::Verify(TConstArrayView<TWeakObjectPtr<const UScriptStruct>> AvailableColumns,bool AvailableColumnsAreSorted=false) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581077)

Комментарий исходника

```
Runs the provided list of columns through the conditions and returns true if a valid combination of columns is found.
```

<a id="sym-1581621"></a>

## UE::Editor::DataStorage::Queries::FConditions::Verify

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 138 · prototype

```
bool UE::Editor::DataStorage::Queries::FConditions::Verify(TArray<TWeakObjectPtr<const UScriptStruct>> & MatchedColumns,TConstArrayView<TWeakObjectPtr<const UScriptStruct>> AvailableColumns,bool AvailableColumnsAreSorted=false) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581082)

Комментарий исходника

```
Runs the provided list of columns through the conditions and returns true if a valid combination of columns is found.
This version returns a list of the columns that were used to match the condition.
```

<a id="sym-1581622"></a>

## UE::Editor::DataStorage::Queries::FConditions::Verify

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 143 · prototype

```
bool UE::Editor::DataStorage::Queries::FConditions::Verify(TSet<TWeakObjectPtr<const UScriptStruct>> AvailableColumns) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581087)

Комментарий исходника

```
Runs the provided list of columns through the conditions and returns true if a valid combination of columns is found.
```

<a id="sym-1581623"></a>

## UE::Editor::DataStorage::Queries::FConditions::Verify

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 145 · prototype

```
bool UE::Editor::DataStorage::Queries::FConditions::Verify(ContainsCallback Callback) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581089)

Комментарий исходника

```
Runs through the list of query conditions and uses the callback to verify if a column is available.
```

<a id="sym-1581624"></a>

## UE::Editor::DataStorage::Queries::FConditions::MinimumColumnMatchRequired

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 148 · prototype

```
uint8_t UE::Editor::DataStorage::Queries::FConditions::MinimumColumnMatchRequired() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581090)

Комментарий исходника

```
Returns the minimum number of columns needed for a successful match.
```

<a id="sym-1581625"></a>

## UE::Editor::DataStorage::Queries::FConditions::GetColumns

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 150 · prototype

```
TConstArrayView<TWeakObjectPtr<const UScriptStruct>> UE::Editor::DataStorage::Queries::FConditions::GetColumns() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581091)

Комментарий исходника

```
Returns a list of all columns used. This can include duplicate columns.
```

<a id="sym-1581626"></a>

## UE::Editor::DataStorage::Queries::FConditions::IsEmpty

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 152 · prototype

```
bool UE::Editor::DataStorage::Queries::FConditions::IsEmpty() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581092)

Комментарий исходника

```
Whether or not there are any columns registered for operation.
```

<a id="sym-1581627"></a>

## UE::Editor::DataStorage::Queries::FConditions::UsesDynamicTemplates

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 154 · prototype

```
bool UE::Editor::DataStorage::Queries::FConditions::UsesDynamicTemplates() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581104)

Комментарий исходника

```
Whether the conditions contain any columns that are dynamic templates.
```

<a id="sym-1581628"></a>

## UE::Editor::DataStorage::Queries::FConditions::VerifyWithDynamicColumn

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 158 · prototype

```
bool UE::Editor::DataStorage::Queries::FConditions::VerifyWithDynamicColumn(TConstArrayView<AvailableColumnType> AvailableColumns,uint64 & OutMatches,ProjectionFunction Projection) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1581629"></a>

## UE::Editor::DataStorage::Queries::FConditions::AppendName

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 160 · prototype

```
void UE::Editor::DataStorage::Queries::FConditions::AppendName(FString & Output,TWeakObjectPtr<const UScriptStruct> TypeInfo) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581095)

<a id="sym-1581630"></a>

## UE::Editor::DataStorage::Queries::FConditions::EntersScopeNext

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 162 · prototype

```
bool UE::Editor::DataStorage::Queries::FConditions::EntersScopeNext(uint8_t Index) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581096)

<a id="sym-1581631"></a>

## UE::Editor::DataStorage::Queries::FConditions::EntersScope

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 163 · prototype

```
bool UE::Editor::DataStorage::Queries::FConditions::EntersScope(uint8_t Index) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581097)

<a id="sym-1581632"></a>

## UE::Editor::DataStorage::Queries::FConditions::Contains

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 164 · prototype

```
bool UE::Editor::DataStorage::Queries::FConditions::Contains(TWeakObjectPtr<const UScriptStruct> ColumnType,const TArray<FColumnBase> & AvailableColumns) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581098)

<a id="sym-1581633"></a>

## UE::Editor::DataStorage::Queries::FConditions::VerifyBootstrap

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 166 · prototype

```
bool UE::Editor::DataStorage::Queries::FConditions::VerifyBootstrap(ContainsCallback Contains) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581099)

<a id="sym-1581634"></a>

## UE::Editor::DataStorage::Queries::FConditions::VerifyRange

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 167 · prototype

```
bool UE::Editor::DataStorage::Queries::FConditions::VerifyRange(uint8_t & TokenIndex,uint8_t & ColumnIndex,ContainsCallback Contains) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581100)

<a id="sym-1581635"></a>

## UE::Editor::DataStorage::Queries::FConditions::ConvertColumnBitToArray

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 169 · prototype

```
void UE::Editor::DataStorage::Queries::FConditions::ConvertColumnBitToArray(TArray<TWeakObjectPtr<const UScriptStruct>> & MatchedColumns,uint64 ColumnBits) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581102)

<a id="sym-1581636"></a>

## UE::Editor::DataStorage::Queries::FConditions::MinimumColumnMatchRequiredRange

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 171 · prototype

```
uint8_t UE::Editor::DataStorage::Queries::FConditions::MinimumColumnMatchRequiredRange(uint8_t & Front) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581103)

<a id="sym-1581637"></a>

## UE::Editor::DataStorage::Queries::FConditions::AppendQuery

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 173 · prototype

```
void UE::Editor::DataStorage::Queries::FConditions::AppendQuery(FConditions & Target,const FConditions & Source)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581105)

<a id="sym-1581638"></a>

## UE::Editor::DataStorage::Queries::FConditions::FRIEND_ENUM_CLASS_FLAGS

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 191 · prototype

```
UE::Editor::DataStorage::Queries::FConditions::FRIEND_ENUM_CLASS_FLAGS(EColumnFlags)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-1581639"></a>

## UE::Editor::DataStorage::Queries::operator &&

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 207 · prototype

```
FConditions UE::Editor::DataStorage::Queries::operator &&(const FConditions & Lhs,FColumnBase Rhs)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581106)

<a id="sym-1581640"></a>

## UE::Editor::DataStorage::Queries::operator &&

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 208 · prototype

```
FConditions UE::Editor::DataStorage::Queries::operator &&(const FConditions & Lhs,const FConditions & Rhs)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581107)

<a id="sym-1581641"></a>

## UE::Editor::DataStorage::Queries::operator &&

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 209 · prototype

```
FConditions UE::Editor::DataStorage::Queries::operator &&(FColumnBase Lhs,FColumnBase Rhs)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581108)

<a id="sym-1581642"></a>

## UE::Editor::DataStorage::Queries::operator &&

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 210 · prototype

```
FConditions UE::Editor::DataStorage::Queries::operator &&(FColumnBase Lhs,const FConditions & Rhs)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581109)

<a id="sym-1581643"></a>

## UE::Editor::DataStorage::Queries::operator ||

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 212 · prototype

```
FConditions UE::Editor::DataStorage::Queries::operator ||(const FConditions & Lhs,FColumnBase Rhs)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581110)

<a id="sym-1581644"></a>

## UE::Editor::DataStorage::Queries::operator ||

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 213 · prototype

```
FConditions UE::Editor::DataStorage::Queries::operator ||(const FConditions & Lhs,const FConditions & Rhs)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581111)

<a id="sym-1581645"></a>

## UE::Editor::DataStorage::Queries::operator ||

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 214 · prototype

```
FConditions UE::Editor::DataStorage::Queries::operator ||(FColumnBase Lhs,FColumnBase Rhs)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581112)

<a id="sym-1581646"></a>

## UE::Editor::DataStorage::Queries::operator ||

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Conditions.h, строка 215 · prototype

```
FConditions UE::Editor::DataStorage::Queries::operator ||(FColumnBase Lhs,const FConditions & Rhs)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581113)

<a id="sym-1581647"></a>

## UE::Editor::DataStorage::FQueryDescription::FCallbackData::FCallbackData

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Description.h, строка 148 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::Editor::DataStorage::FQueryDescription::FCallbackData::FCallbackData()
```

Явное объявление · строки 148–148

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1581648"></a>

## UE::Editor::DataStorage::FQueryDescription::FCallbackData::FCallbackData

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Description.h, строка 149 · prototype

```
UE::Editor::DataStorage::FQueryDescription::FCallbackData::FCallbackData(const FCallbackData &)
```

Явное объявление · строки 149–149

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1581649"></a>

## UE::Editor::DataStorage::FQueryDescription::FCallbackData::operator =

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Description.h, строка 150 · prototype

```
FCallbackData & UE::Editor::DataStorage::FQueryDescription::FCallbackData::operator =(const FCallbackData &)
```

Явное объявление · строки 150–150

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1581650"></a>

## UE::Editor::DataStorage::FQueryDescription::FCallbackData::FCallbackData

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Description.h, строка 151 · prototype

```
UE::Editor::DataStorage::FQueryDescription::FCallbackData::FCallbackData(FCallbackData &&)
```

Явное объявление · строки 151–151

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1581651"></a>

## UE::Editor::DataStorage::FQueryDescription::FCallbackData::operator =

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Description.h, строка 152 · prototype

```
FCallbackData & UE::Editor::DataStorage::FQueryDescription::FCallbackData::operator =(FCallbackData &&)
```

Явное объявление · строки 152–152

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1581652"></a>

## UE::Editor::DataStorage::ENUM_CLASS_FLAGS

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Types.h, строка 113 · prototype

```
UE::Editor::DataStorage::ENUM_CLASS_FLAGS(EQueryDependencyFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1581653"></a>

## UE::Editor::DataStorage::FQueryResult::FQueryResult

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Types.h, строка 139 · prototype

```
UE::Editor::DataStorage::FQueryResult::FQueryResult()
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1581654"></a>

## UE::Editor::DataStorage::FQueryResult::FQueryResult

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Types.h, строка 140 · function

```
UE::Editor::DataStorage::FQueryResult::FQueryResult(const FQueryResult & Other)
```

AST · строки 140–143

```
141 Инициализирует — : Count(Other.Count.load()) , Completed(Other.Completed)
143 Пустое тело функции.
```

<a id="sym-1581655"></a>

## UE::Editor::DataStorage::FQueryResult::FQueryResult

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Types.h, строка 145 · function

```
UE::Editor::DataStorage::FQueryResult::FQueryResult(FQueryResult && Other)
```

AST · строки 145–148

```
146 Инициализирует — : Count(Other.Count.load()) , Completed(Other.Completed)
148 Пустое тело функции.
```

<a id="sym-1581656"></a>

## UE::Editor::DataStorage::FQueryResult::operator =

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Types.h, строка 150 · function

```
FQueryResult & UE::Editor::DataStorage::FQueryResult::operator =(const FQueryResult & Other)
```

Границы Ctags · строки 150–155

```
152 Вызывает Count.store(Other.Count.load())
153 Записывает в Completed значение Other.Completed
154 Возвращает *this
```

<a id="sym-1581657"></a>

## UE::Editor::DataStorage::FQueryResult::operator =

Source/Runtime/TypedElementFramework/Public/DataStorage/Queries/Types.h, строка 157 · function

```
FQueryResult & UE::Editor::DataStorage::FQueryResult::operator =(FQueryResult && Other)
```

Границы Ctags · строки 157–162

```
159 Вызывает Count.store(Other.Count.load())
160 Записывает в Completed значение Other.Completed
161 Возвращает *this
```

<a id="sym-1581658"></a>

## UE::Editor::DataStorage::Scope::GetCurrentScope

Source/Runtime/TypedElementFramework/Public/DataStorage/Scope/EditorDataScope.h, строка 58 · prototype

```
RowHandle UE::Editor::DataStorage::Scope::GetCurrentScope()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581114)

Комментарий исходника

```
Returns the thread-local current scope row handle. InvalidRowHandle if none set.
```

<a id="sym-1581659"></a>

## UE::Editor::DataStorage::Scope::SetCurrentScope

Source/Runtime/TypedElementFramework/Public/DataStorage/Scope/EditorDataScope.h, строка 62 · prototype

```
RowHandle UE::Editor::DataStorage::Scope::SetCurrentScope(RowHandle NewContext)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581115)

Комментарий исходника

```
Sets the thread-local current scope row handle. Returns the previous value.
 Prefer FPushScopeGuard for RAII usage.
```

<a id="sym-1581660"></a>

## UE::Editor::DataStorage::Scope::FPushScopeGuard::FPushScopeGuard

Source/Runtime/TypedElementFramework/Public/DataStorage/Scope/EditorDataScope.h, строка 71 · function

```
UE::Editor::DataStorage::Scope::FPushScopeGuard::FPushScopeGuard(RowHandle NewContext)
```

AST · строки 71–74

```
72 Инициализирует — : PreviousScope(SetCurrentScope(NewContext))
73 Пустое тело функции.
```

<a id="sym-1581661"></a>

## UE::Editor::DataStorage::Scope::FPushScopeGuard::~FPushScopeGuard

Source/Runtime/TypedElementFramework/Public/DataStorage/Scope/EditorDataScope.h, строка 76 · function

```
UE::Editor::DataStorage::Scope::FPushScopeGuard::~FPushScopeGuard()
```

Передаёт управление SetCurrentScope с аргументами PreviousScope. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает SetCurrentScope(PreviousScope)
```

<a id="sym-1581662"></a>

## UE::Editor::DataStorage::Scope::FPushScopeGuard::FPushScopeGuard

Source/Runtime/TypedElementFramework/Public/DataStorage/Scope/EditorDataScope.h, строка 82 · prototype

```
UE::Editor::DataStorage::Scope::FPushScopeGuard::FPushScopeGuard(const FPushScopeGuard &)
```

Явное объявление · строки 82–82

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1581663"></a>

## UE::Editor::DataStorage::Scope::FPushScopeGuard::operator =

Source/Runtime/TypedElementFramework/Public/DataStorage/Scope/EditorDataScope.h, строка 83 · prototype

```
FPushScopeGuard & UE::Editor::DataStorage::Scope::FPushScopeGuard::operator =(const FPushScopeGuard &)
```

Явное объявление · строки 83–83

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1581664"></a>

## UE::Editor::DataStorage::Scope::FPushScopeGuard::FPushScopeGuard

Source/Runtime/TypedElementFramework/Public/DataStorage/Scope/EditorDataScope.h, строка 84 · prototype

```
UE::Editor::DataStorage::Scope::FPushScopeGuard::FPushScopeGuard(FPushScopeGuard &&)
```

Явное объявление · строки 84–84

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1581665"></a>

## UE::Editor::DataStorage::Scope::FPushScopeGuard::operator =

Source/Runtime/TypedElementFramework/Public/DataStorage/Scope/EditorDataScope.h, строка 85 · prototype

```
FPushScopeGuard & UE::Editor::DataStorage::Scope::FPushScopeGuard::operator =(FPushScopeGuard &&)
```

Явное объявление · строки 85–85

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1581666"></a>

## UE::Editor::DataStorage::Scope::GetScopeData

Source/Runtime/TypedElementFramework/Public/DataStorage/Scope/EditorDataScope.h, строка 101 · function

```
const T * UE::Editor::DataStorage::Scope::GetScopeData(ICoreProvider & Storage)
```

AST · строки 101–104

```
103 Возвращает Storage.GetScopeData<T>(GetCurrentScope())
```

<a id="sym-1581667"></a>

## UE::Editor::DataStorage::Scope::GetScopeDataVersion

Source/Runtime/TypedElementFramework/Public/DataStorage/Scope/EditorDataScope.h, строка 108 · function

```
FScopeDataVersion UE::Editor::DataStorage::Scope::GetScopeDataVersion(ICoreProvider & Storage)
```

AST · строки 108–111

```
110 Возвращает Storage.GetScopeDataVersion<T>(GetCurrentScope())
```

<a id="sym-1581668"></a>

## UE::Editor::DataStorage::Scope::SetScopeData

Source/Runtime/TypedElementFramework/Public/DataStorage/Scope/EditorDataScope.h, строка 115 · function

```
FScopeDataVersion UE::Editor::DataStorage::Scope::SetScopeData(ICoreProvider & Storage,T && Data)
```

AST · строки 115–118

```
117 Возвращает Storage.SetScopeData<T>(GetCurrentScope(), Forward<T>(Data))
```

<a id="sym-1581669"></a>

## UE::Editor::DataStorage::Scope::RemoveScopeData

Source/Runtime/TypedElementFramework/Public/DataStorage/Scope/EditorDataScope.h, строка 122 · function

```
bool UE::Editor::DataStorage::Scope::RemoveScopeData(ICoreProvider & Storage)
```

AST · строки 122–125

```
124 Возвращает Storage.RemoveScopeData<T>(GetCurrentScope())
```

<a id="sym-1581670"></a>

## UE::Editor::DataStorage::Scope::FScopeDataVersion::FScopeDataVersion

Source/Runtime/TypedElementFramework/Public/DataStorage/Scope/EditorDataScopeTypes.h, строка 21 · prototype

```
UE::Editor::DataStorage::Scope::FScopeDataVersion::FScopeDataVersion()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581116)

<a id="sym-1581671"></a>

## UE::Editor::DataStorage::Scope::FScopeDataVersion::operator ==

Source/Runtime/TypedElementFramework/Public/DataStorage/Scope/EditorDataScopeTypes.h, строка 23 · prototype

```
bool UE::Editor::DataStorage::Scope::FScopeDataVersion::operator ==(const FScopeDataVersion & Other) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581117)

<a id="sym-1581672"></a>

## UE::Editor::DataStorage::Scope::FScopeDataVersion::operator !=

Source/Runtime/TypedElementFramework/Public/DataStorage/Scope/EditorDataScopeTypes.h, строка 24 · prototype

```
bool UE::Editor::DataStorage::Scope::FScopeDataVersion::operator !=(const FScopeDataVersion & Other) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581118)

<a id="sym-1581673"></a>

## UE::Editor::DataStorage::Scope::FScopeDataVersion::IsValid

Source/Runtime/TypedElementFramework/Public/DataStorage/Scope/EditorDataScopeTypes.h, строка 27 · prototype

```
bool UE::Editor::DataStorage::Scope::FScopeDataVersion::IsValid() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581119)

Комментарий исходника

```
Returns true if this version refers to a valid row (i.e., was obtained from a real operation).
```

<a id="sym-1581674"></a>

## UE::Editor::DataStorage::Scope::FScopeDataVersion::Make

Source/Runtime/TypedElementFramework/Public/DataStorage/Scope/EditorDataScopeTypes.h, строка 30 · prototype

```
FScopeDataVersion UE::Editor::DataStorage::Scope::FScopeDataVersion::Make(RowHandle InSourceRow,uint64 InVersion)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581120)

Комментарий исходника

```
Factory for internal use by ICoreProvider implementations.
```

<a id="sym-1581675"></a>

## UE::Editor::DataStorage::FScopedRow::FScopedRow

Source/Runtime/TypedElementFramework/Public/DataStorage/ScopedRowHandle.h, строка 17 · function

```
UE::Editor::DataStorage::FScopedRow::FScopedRow(ICoreProvider * InStorage,RowHandle InRow)
```

AST · строки 17–21

```
18 Инициализирует — : Storage(InStorage) , Row(InRow)
20 Пустое тело функции.
```

<a id="sym-1581676"></a>

## UE::Editor::DataStorage::FScopedRow::FScopedRow

Source/Runtime/TypedElementFramework/Public/DataStorage/ScopedRowHandle.h, строка 23 · function

```
UE::Editor::DataStorage::FScopedRow::FScopedRow(FScopedRow && Other)
```

AST · строки 23–27

```
24 Инициализирует — : Storage(std::exchange(Other.Storage, nullptr)) , Row(std::exchange(Other.Row, InvalidRowHandle))
26 Пустое тело функции.
```

<a id="sym-1581677"></a>

## UE::Editor::DataStorage::FScopedRow::operator =

Source/Runtime/TypedElementFramework/Public/DataStorage/ScopedRowHandle.h, строка 29 · function

```
FScopedRow & UE::Editor::DataStorage::FScopedRow::operator =(FScopedRow && Other)
```

Границы Ctags · строки 29–34

```
31 Вызывает std::swap(Storage, Other.Storage)
32 Вызывает std::swap(Row, Other.Row)
33 Возвращает *this
```

<a id="sym-1581678"></a>

## UE::Editor::DataStorage::FScopedRow::FScopedRow

Source/Runtime/TypedElementFramework/Public/DataStorage/ScopedRowHandle.h, строка 36 · prototype

```
UE::Editor::DataStorage::FScopedRow::FScopedRow(const FScopedRow &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1581679"></a>

## UE::Editor::DataStorage::FScopedRow::operator =

Source/Runtime/TypedElementFramework/Public/DataStorage/ScopedRowHandle.h, строка 37 · prototype

```
FScopedRow & UE::Editor::DataStorage::FScopedRow::operator =(const FScopedRow &)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1581680"></a>

## UE::Editor::DataStorage::FScopedRow::~FScopedRow

Source/Runtime/TypedElementFramework/Public/DataStorage/ScopedRowHandle.h, строка 39 · function

```
UE::Editor::DataStorage::FScopedRow::~FScopedRow()
```

AST · строки 39–45

```
41 Если (Storage && Row != InvalidRowHandle)
43   Вызывает Storage->RemoveRow(Row)
```

<a id="sym-1581681"></a>

## UE::Editor::DataStorage::FScopedRow::GetStorage

Source/Runtime/TypedElementFramework/Public/DataStorage/ScopedRowHandle.h, строка 47 · function

```
ICoreProvider * UE::Editor::DataStorage::FScopedRow::GetStorage() const
```

AST · строки 47–47

```
47 Возвращает Storage
```

<a id="sym-1581682"></a>

## UE::Editor::DataStorage::FScopedRow::GetRow

Source/Runtime/TypedElementFramework/Public/DataStorage/ScopedRowHandle.h, строка 48 · function

```
RowHandle UE::Editor::DataStorage::FScopedRow::GetRow() const
```

AST · строки 48–48

```
48 Возвращает Row
```

<a id="sym-1581683"></a>

## UE::Editor::DataStorage::FScopedRow::operator RowHandle

Source/Runtime/TypedElementFramework/Public/DataStorage/ScopedRowHandle.h, строка 50 · function

```
UE::Editor::DataStorage::FScopedRow::operator RowHandle() const
```

Возвращает результат GetRow без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 50–50

```
50 Возвращает GetRow()
```

<a id="sym-1581684"></a>

## FNameColumn::FNameColumn

Source/Runtime/TypedElementFramework/Public/Elements/Columns/TypedElementMiscColumns.h, строка 71 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FNameColumn::FNameColumn()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1581685"></a>

## FNameColumn::~FNameColumn

Source/Runtime/TypedElementFramework/Public/Elements/Columns/TypedElementMiscColumns.h, строка 72 · prototype

```
FNameColumn::~FNameColumn()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1581686"></a>

## FNameColumn::FNameColumn

Source/Runtime/TypedElementFramework/Public/Elements/Columns/TypedElementMiscColumns.h, строка 73 · prototype

```
FNameColumn::FNameColumn(const FNameColumn &)
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1581687"></a>

## FNameColumn::FNameColumn

Source/Runtime/TypedElementFramework/Public/Elements/Columns/TypedElementMiscColumns.h, строка 74 · prototype

```
FNameColumn::FNameColumn(FNameColumn &&)
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1581688"></a>

## FNameColumn::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Columns/TypedElementMiscColumns.h, строка 75 · prototype

```
FNameColumn & FNameColumn::operator =(const FNameColumn &)
```

Явное объявление · строки 75–75

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1581689"></a>

## FNameColumn::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Columns/TypedElementMiscColumns.h, строка 76 · prototype

```
FNameColumn & FNameColumn::operator =(FNameColumn &&)
```

Явное объявление · строки 76–76

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1581690"></a>

## GetTypeHash

Source/Runtime/TypedElementFramework/Public/Elements/Columns/TypedElementPackageColumns.h, строка 78 · function

```
uint32 GetTypeHash(const FTypedElementPackagePathColumn & InStruct)
```

Возвращает результат GetTypeHash с аргументами InStruct.Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает GetTypeHash(InStruct.Path)
```

<a id="sym-1581691"></a>

## UE::Editor::DataStorage::FVisibilityColumnChange::FVisibilityColumnChange

Source/Runtime/TypedElementFramework/Public/Elements/Columns/TypedElementVisibilityColumns.h, строка 52 · function

```
UE::Editor::DataStorage::FVisibilityColumnChange::FVisibilityColumnChange(FRowHandleArray && ChangedRowsIn,bool bVisibleOnApplyIn)
```

AST · строки 52–55

```
53 Инициализирует — : Rows(MoveTemp(ChangedRowsIn)) , bVisibleOnApply(bVisibleOnApplyIn)
55 Пустое тело функции.
```

<a id="sym-1581692"></a>

## UE::Editor::DataStorage::FVisibilityColumnChange::Apply

Source/Runtime/TypedElementFramework/Public/Elements/Columns/TypedElementVisibilityColumns.h, строка 57 · prototype

```
void UE::Editor::DataStorage::FVisibilityColumnChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581121)

<a id="sym-1581693"></a>

## UE::Editor::DataStorage::FVisibilityColumnChange::Revert

Source/Runtime/TypedElementFramework/Public/Elements/Columns/TypedElementVisibilityColumns.h, строка 58 · prototype

```
void UE::Editor::DataStorage::FVisibilityColumnChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581122)

<a id="sym-1581694"></a>

## UE::Editor::DataStorage::FVisibilityColumnChange::ToString

Source/Runtime/TypedElementFramework/Public/Elements/Columns/TypedElementVisibilityColumns.h, строка 59 · function

```
FString UE::Editor::DataStorage::FVisibilityColumnChange::ToString() const
```

Возвращает результат TEXT с аргументами "Change In-Editor Visibility". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает TEXT("Change In-Editor Visibility")
```

<a id="sym-1581695"></a>

## FWidgetFactoryConstructorColumn::FWidgetFactoryConstructorColumn

Source/Runtime/TypedElementFramework/Public/Elements/Columns/WidgetPurposeColumns.h, строка 89 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FWidgetFactoryConstructorColumn::FWidgetFactoryConstructorColumn()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1581696"></a>

## FWidgetFactoryConstructorColumn::~FWidgetFactoryConstructorColumn

Source/Runtime/TypedElementFramework/Public/Elements/Columns/WidgetPurposeColumns.h, строка 90 · prototype

```
FWidgetFactoryConstructorColumn::~FWidgetFactoryConstructorColumn()
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1581697"></a>

## FWidgetFactoryConstructorColumn::FWidgetFactoryConstructorColumn

Source/Runtime/TypedElementFramework/Public/Elements/Columns/WidgetPurposeColumns.h, строка 91 · prototype

```
FWidgetFactoryConstructorColumn::FWidgetFactoryConstructorColumn(const FWidgetFactoryConstructorColumn &)
```

Явное объявление · строки 91–91

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1581698"></a>

## FWidgetFactoryConstructorColumn::FWidgetFactoryConstructorColumn

Source/Runtime/TypedElementFramework/Public/Elements/Columns/WidgetPurposeColumns.h, строка 92 · prototype

```
FWidgetFactoryConstructorColumn::FWidgetFactoryConstructorColumn(FWidgetFactoryConstructorColumn &&)
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1581699"></a>

## FWidgetFactoryConstructorColumn::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Columns/WidgetPurposeColumns.h, строка 93 · prototype

```
FWidgetFactoryConstructorColumn & FWidgetFactoryConstructorColumn::operator =(const FWidgetFactoryConstructorColumn &)
```

Явное объявление · строки 93–93

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1581700"></a>

## FWidgetFactoryConstructorColumn::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Columns/WidgetPurposeColumns.h, строка 94 · prototype

```
FWidgetFactoryConstructorColumn & FWidgetFactoryConstructorColumn::operator =(FWidgetFactoryConstructorColumn &&)
```

Явное объявление · строки 94–94

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1581701"></a>

## UE::Editor::DataStorage::FAttributeBinder::FAttributeBinder

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.h, строка 29 · prototype

```
UE::Editor::DataStorage::FAttributeBinder::FAttributeBinder(RowHandle InTargetRow)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581123)

Комментарий исходника

```
Create an attribute binder for a given row.
```

<a id="sym-1581702"></a>

## UE::Editor::DataStorage::FAttributeBinder::FAttributeBinder

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.h, строка 32 · prototype

```
UE::Editor::DataStorage::FAttributeBinder::FAttributeBinder(RowHandle InTargetRow,ICoreProvider * InDataStorage)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581124)

Комментарий исходника

```
Create an attribute binder for a given row.
```

<a id="sym-1581703"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.h, строка 45 · prototype

```
TAttribute<AttributeType> UE::Editor::DataStorage::FAttributeBinder::BindData(AttributeType ColumnType::* InVariable,const AttributeType & InDefaultValue=AttributeType ())
```

[Разбор связанной реализации](symbols-1582.md#sym-1581728)

Комментарий исходника

```
Bind a specific data member inside a TEDS column to an attribute of the same type as the data

@param InVariable The data member inside a column to be bound
@param InDefaultValue The default value to be used when the column isn't present on a row

Example:
FAttributeBinder Binder(RowHandle);
TAttribute<FString> TestAttribute(Binder.BindData(&FTypedElementLabelColumn::Label))
```

<a id="sym-1581704"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.h, строка 60 · prototype

```
TAttribute<AttributeType> UE::Editor::DataStorage::FAttributeBinder::BindData(const FName & InIdentifier,AttributeType ColumnType::* InVariable,const AttributeType & InDefaultValue=AttributeType ())
```

[Разбор связанной реализации](symbols-1582.md#sym-1581730)

Комментарий исходника

```
Bind a specific data member inside a TEDS column to an attribute of the same type as the data

@param InVariable The data member inside a column to be bound
@param InDefaultValue The default value to be used when the column isn't present on a row
@param InIdentifier The identifier for this dynamic column
@return A TAttribute bound to the row, column pair specified

Example:
FAttributeBinder Binder(RowHandle);
TAttribute<FString> TestAttribute(Binder.BindData(&FTypedElementLabelColumn::Label, FName("Id")))
```

<a id="sym-1581705"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.h, строка 81 · prototype

```
TAttribute<AttributeType> UE::Editor::DataStorage::FAttributeBinder::BindData(DataType ColumnType::* InVariable,TFunction<AttributeType (const DataType &)> InConverter,const DataType & InDefaultValue=DataType ())
```

[Разбор связанной реализации](symbols-1582.md#sym-1581732)

Комментарий исходника

```
Bind a specific data member inside a TEDS column to an attribute of a different type than the data by providing a conversion function
NOTE: the default value is not the actual attribute type but rather the data type in the column and it gets passed to the conversion function

@param InVariable The data member inside a column to be bound
@param InConverter Conversion function to convert from DataType -> AttributeType
@param InDefaultValue The default value to be used when the column isn't present on a row
@return A TAttribute bound to the row, column pair specified

Example:
UE::Editor::DataStorage::FAttributeBinder Binder(RowHandle);
TAttribute<FText> TestAttribute(Binder.BindData(&FTypedElementLabelColumn::Label),
                                [](const FString& Data)
                                  {
                                     return FText::FromString(Data);
                                  }
                                ));
```

<a id="sym-1581706"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.h, строка 103 · prototype

```
TAttribute<AttributeType> UE::Editor::DataStorage::FAttributeBinder::BindData(const FName & InIdentifier,DataType ColumnType::* InVariable,TFunction<AttributeType (const DataType &)> InConverter,const DataType & InDefaultValue=DataType ())
```

[Разбор связанной реализации](symbols-1582.md#sym-1581734)

Комментарий исходника

```
Bind a specific data member inside a TEDS column to an attribute of a different type than the data by providing a conversion function
NOTE: the default value is not the actual attribute type but rather the data type in the column and it gets passed to the conversion function

@param InVariable The data member inside a column to be bound
@param InConverter Conversion function to convert from DataType -> AttributeType
 @param InIdentifier The identifier for this column if it is a dynamic column
@param InDefaultValue The default value to be used when the column isn't present on a row
@return A TAttribute bound to the row, column pair specified

Example:
UE::Editor::DataStorage::FAttributeBinder Binder(RowHandle);
TAttribute<FText> TestAttribute(Binder.BindData(&FTypedElementLabelColumn::Label),
                                [](const FString& Data)
                                  {
                                     return FText::FromString(Data);
                                  }
                                ));
```

<a id="sym-1581707"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.h, строка 114 · prototype

```
requires DataStorage::Private::AttributeBinderInvocable<FunctionType,DataType> auto UE::Editor::DataStorage::FAttributeBinder::BindData(DataType ColumnType::* InVariable,FunctionType && InConverter,const DataType & InDefaultValue=DataType ())
```

[Разбор связанной реализации](symbols-1582.md#sym-1581736)

<a id="sym-1581708"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.h, строка 127 · prototype

```
requires DataStorage::Private::AttributeBinderInvocable<FunctionType,DataType> auto UE::Editor::DataStorage::FAttributeBinder::BindData(const FName & InIdentifier,DataType ColumnType::* InVariable,FunctionType && InConverter,const DataType & InDefaultValue=DataType ())
```

[Разбор связанной реализации](symbols-1582.md#sym-1581737)

<a id="sym-1581709"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindColumn

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.h, строка 143 · prototype

```
TAttribute<AttributeType> UE::Editor::DataStorage::FAttributeBinder::BindColumn(TFunction<AttributeType (const ColumnType &)> InConverter)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581738)

Комментарий исходника

```
Bind a whole TEDS column to a slate attribute (instead of a single member variable). This allows you to derive an attribute from multiple
members of a TEDS column

@param InConverter Conversion function to convert from ColumnType -> AttributeType
@return A TAttribute bound to the row, column pair specified

Example:
		const TAttribute TestIntAttribute(Binder.BindColumn<FTestColumnInt>([](const FTestColumnInt& Column)
		{
			return Column.TestInt1 + Column.TestInt2;
		}
```

<a id="sym-1581710"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindColumn

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.h, строка 152 · prototype

```
requires DataStorage::Private::AttributeBinderColumnInvocable<FunctionType,ColumnType> auto UE::Editor::DataStorage::FAttributeBinder::BindColumn(FunctionType && InConverter)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581740)

<a id="sym-1581711"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindColumnsPresence

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.h, строка 168 · prototype

```
TAttribute<AttributeType> UE::Editor::DataStorage::FAttributeBinder::BindColumnsPresence(TFunction<AttributeType (const bool)> InConverter)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581741)

Комментарий исходника

```
Bind the presence of a TEDS tag or column to a slate attribute (instead of a single member variable). This allows you to derive an
attribute from the presence of a tag on a row

@param InConverter Conversion function to convert from a bool (aka bHasColumn) -> AttributeType
@return A TAttribute bound to the row, column pair specified

Example:
		const TAttribute TestHasIntAttribute(Binder.BindColumnsPresence<FTestHasIntTag>([](bool bHasColumn)
		{
			return bHasColumn ? Image1 : Image2;
		}));
```

<a id="sym-1581712"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindColumnsPresence

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.h, строка 177 · prototype

```
requires DataStorage::Private::AttributeBinderColumnPresenceInvocable<FunctionType> auto UE::Editor::DataStorage::FAttributeBinder::BindColumnsPresence(FunctionType && InConverter)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581743)

<a id="sym-1581713"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindColumnsPresence

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.h, строка 186 · prototype

```
TAttribute<AttributeType> UE::Editor::DataStorage::FAttributeBinder::BindColumnsPresence(Queries::FConditions InConditions,TFunction<AttributeType (const bool)> InConverter)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581744)

Комментарий исходника

```
Overload for the BindColumnPresence to accept FConditions instead of TColumnTypes
@param InConditions Conditions to check the row if it matches (can include dynamic columns)
@param InConverter Conversion function to convert from a bool (aka bHasColumn) -> AttributeType
@return A TAttribute bound to the row, column pair specified
```

<a id="sym-1581714"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindColumnsPresence

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.h, строка 196 · prototype

```
requires DataStorage::Private::AttributeBinderColumnPresenceInvocable<FunctionType> auto UE::Editor::DataStorage::FAttributeBinder::BindColumnsPresence(Queries::FConditions InConditions,FunctionType && InConverter)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581746)

<a id="sym-1581715"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindColumnData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.h, строка 213 · prototype

```
TAttribute<AttributeType> UE::Editor::DataStorage::FAttributeBinder::BindColumnData(const TWeakObjectPtr<const UScriptStruct> & InColumnType,const TFunction<AttributeType (const TWeakObjectPtr<const UScriptStruct> &,const void *)> & InConverter)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581747)

Комментарий исходника

```
Bind a whole TEDS column to a slate attribute (instead of a single member variable) using the column's typeinfo.

@param InColumnType The typeinfo of the column (e.g FTestIntColumn::StaticStruct)
@param InConverter Conversion function to convert from const void* ColumnData -> AttributeType
@return A TAttribute bound to the row, column pair specified

Example:
		const TAttribute TestIntAttribute(Binder.BindColumnData(FTestColumnInt::StaticStruct(),
			[](const TWeakObjectPtr<const UScriptStruct>& ColumnType, const void* ColumnData)
		{
			return static_cast<const FTestColumnInt*>(ColumnData)->TestInt;
		}
```

<a id="sym-1581716"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindColumnData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.h, строка 223 · prototype

```
requires DataStorage::Private::AttributeBinderColumnDataInvocable<FunctionType> auto UE::Editor::DataStorage::FAttributeBinder::BindColumnData(const TWeakObjectPtr<const UScriptStruct> & InColumnType,FunctionType && InConverter)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581749)

<a id="sym-1581717"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindEvent

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.h, строка 232 · prototype

```
TDelegate<InRetValType (ParamTypes...)> UE::Editor::DataStorage::FAttributeBinder::BindEvent(TDelegate<InRetValType (ParamTypes...)> ColumnType::* InVariable)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581750)

Комментарий исходника

```
Bind a delegate inside a TEDS column to a SLATE_EVENT macro on a widget
@param InVariable The delegate inside the TEDS column
@param InIdentifier The identifier for this column if it is a dynamic column, NAME_None if it is not a dynamic column
@return A delegate that can be provided to an event on a slate widget
```

<a id="sym-1581718"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindEvent

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.h, строка 235 · prototype

```
TDelegate<InRetValType (ParamTypes...)> UE::Editor::DataStorage::FAttributeBinder::BindEvent(const FName & InIdentifier,TDelegate<InRetValType (ParamTypes...)> ColumnType::* InVariable)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581752)

<a id="sym-1581719"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindEvent

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.h, строка 239 · prototype

```
TDelegate<InRetValType (ParamTypes...)> UE::Editor::DataStorage::FAttributeBinder::BindEvent(TSharedPtr<TDelegate<InRetValType (ParamTypes...)>> ColumnType::* InVariable)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581754)

Комментарий исходника

```
BindEvent overrides for TSharedPtr<TDelegate> since raw delegates inside of columns are unsafe because they are not trivially relocatable
```

<a id="sym-1581720"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindEvent

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.h, строка 242 · prototype

```
TDelegate<InRetValType (ParamTypes...)> UE::Editor::DataStorage::FAttributeBinder::BindEvent(const FName & InIdentifier,TSharedPtr<TDelegate<InRetValType (ParamTypes...)>> ColumnType::* InVariable)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581756)

<a id="sym-1581721"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindEventAttribute

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.h, строка 246 · prototype

```
TAttribute<InRetValType> UE::Editor::DataStorage::FAttributeBinder::BindEventAttribute(TSharedPtr<TDelegate<InRetValType ()>> ColumnType::* InVariable,InRetValType DefaultValue=InRetValType{})
```

[Разбор связанной реализации](symbols-1582.md#sym-1581758)

Комментарий исходника

```
Bind an event column to a Slate attribute directly instead of a TDelegate
```

<a id="sym-1581722"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindEventAttribute

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.h, строка 251 · prototype

```
TAttribute<InRetValType> UE::Editor::DataStorage::FAttributeBinder::BindEventAttribute(const FName & InIdentifier,TSharedPtr<TDelegate<InRetValType ()>> ColumnType::* InVariable,InRetValType DefaultValue=InRetValType{})
```

[Разбор связанной реализации](symbols-1582.md#sym-1581760)

<a id="sym-1581723"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindText

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.h, строка 263 · prototype

```
TAttribute<FText> UE::Editor::DataStorage::FAttributeBinder::BindText(FString ColumnType::* InFStringVariable)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581762)

Комментарий исходника

```
Directly bind an FString member in a TEDS column to an FText attribute as a shortcut
@param InFStringVariable The FString variable
@param InIdentifier The identifier for this column if it is a dynamic column, NAME_None if it is not a dynamic column
@return A delegate that can be provided to a text widget in Slate (e.g STextBlock)
```

<a id="sym-1581724"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindText

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.h, строка 266 · prototype

```
TAttribute<FText> UE::Editor::DataStorage::FAttributeBinder::BindText(const FName & InIdentifier,FString ColumnType::* InFStringVariable)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581764)

<a id="sym-1581725"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindText

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.h, строка 275 · prototype

```
TAttribute<FText> UE::Editor::DataStorage::FAttributeBinder::BindText(FName ColumnType::* InFNameVariable)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581766)

Комментарий исходника

```
Directly bind an FName member in a TEDS column to an FText attribute as a shortcut
@param InFNameVariable The FName variable
@param InIdentifier The identifier for this column if it is a dynamic column, NAME_None if it is not a dynamic column
@return A delegate that can be provided to a text widget in Slate (e.g STextBlock)
```

<a id="sym-1581726"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindText

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.h, строка 278 · prototype

```
TAttribute<FText> UE::Editor::DataStorage::FAttributeBinder::BindText(const FName & InIdentifier,FName ColumnType::* InFNameVariable)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581768)

<a id="sym-1581727"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindTextFormat

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.h, строка 299 · prototype

```
FTextAttributeFormatted UE::Editor::DataStorage::FAttributeBinder::BindTextFormat(FTextFormat Format) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581125)

Комментарий исходника

```
Composite a FText attribute using a format string and named arguments bound to TEDS columns.
Arguments are passed in using the .Arg(...) function. Each argument starts with the name of the
argument in the format string followed by one of the following options:
	- A column variable that's a string (FText, FString or FName).
	- A column variable with a converter to a string.
	- A direct value that's supported by FFormatArgumentValue (FText and numbers).
The final parameter for an argument is an optional default that optionally takes a FFormatArgumentValue value.
@param Format The format to use composite a string together.
@return A delegate that can be provided to a text widget in Slate (e.g STextBlock)

Example:
TAttribute<FText> Attribute(Binder.BindTextFormat(
	LOCTEXT("Format", "{Label}: {Value1}, {Value2}, {Value3}, {Value4}")
	.Arg(TEXT("Label"), &FTypedElementLabelColumn::Label)
	.Arg(TEXT("Value1"), &FValueColumn::Integer, [](const int32& Value) { return FText::AsNumber(Value); }, 42)
	.Arg(TEXT("Value2"), &FTextColumn::Text, LOCTEXT("Default", "<no value>"))
	.Arg(TEXT("Value3"), 42)
```

<a id="sym-1581728"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 15 · function

```
TAttribute<AttributeType> UE::Editor::DataStorage::FAttributeBinder::BindData(AttributeType ColumnType::* InVariable,const AttributeType & InDefaultValue)
```

AST · строки 15–38

```
17 Объявляет — using namespace DataStorage::Private;
19 Если (DataStorage)
22   Объявляет — TProperty<AttributeType> Prop;
23   Вызывает Prop.Bind(InVariable)
26   Возвращает TAttribute<AttributeType>::CreateLambda([Property = MoveTemp(Prop), Storage = DataStorage, Row = TargetRow, DefaultValue = InDefaultValue]() { // Get the column from the given row and use that to return the stored property if(ColumnType* Column = GetColumn<ColumnType>(Storage, Row)) { return Property.Get(Column, ColumnType::StaticStruct()); } return DefaultValue; })
37 Возвращает TAttribute<AttributeType>()
```

<a id="sym-1581729"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindData::__anone57efdac0102

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 28 · function

```
UE::Editor::DataStorage::FAttributeBinder::BindData::__anone57efdac0102()
```

Лямбда AST · строки 28–35

```
26 Захват лямбды — [Property = MoveTemp(Prop), Storage = DataStorage, Row = TargetRow, DefaultValue = InDefaultValue]
30 Если (ColumnType* Column = GetColumn<ColumnType>(Storage, Row))
32   Возвращает Property.Get(Column, ColumnType::StaticStruct())
34 Возвращает DefaultValue
```

<a id="sym-1581730"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 41 · function

```
TAttribute<AttributeType> UE::Editor::DataStorage::FAttributeBinder::BindData(const FName & InIdentifier,AttributeType ColumnType::* InVariable,const AttributeType & InDefaultValue)
```

AST · строки 41–64

```
43 Объявляет — using namespace DataStorage::Private;
45 Если (DataStorage)
48   Объявляет — TProperty<AttributeType> Prop;
49   Вызывает Prop.Bind(InVariable)
52   Возвращает TAttribute<AttributeType>::CreateLambda([Property = MoveTemp(Prop), Storage = DataStorage, Row = TargetRow, DefaultValue = InDefaultValue, Identifier = InIdentifier]() { // Get the column from the given row and use that to return the stored property if(ColumnType* Column = GetColumn<ColumnType>(Storage, Row, Identifier)) { return Property.Get(Column, ColumnType::StaticStruct()); } return DefaultValue; })
63 Возвращает TAttribute<AttributeType>()
```

<a id="sym-1581731"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindData::__anone57efdac0202

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 54 · function

```
UE::Editor::DataStorage::FAttributeBinder::BindData::__anone57efdac0202()
```

Лямбда AST · строки 54–61

```
52 Захват лямбды — [Property = MoveTemp(Prop), Storage = DataStorage, Row = TargetRow, DefaultValue = InDefaultValue, Identifier = InIdentifier]
56 Если (ColumnType* Column = GetColumn<ColumnType>(Storage, Row, Identifier))
58   Возвращает Property.Get(Column, ColumnType::StaticStruct())
60 Возвращает DefaultValue
```

<a id="sym-1581732"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 67 · function

```
TAttribute<AttributeType> UE::Editor::DataStorage::FAttributeBinder::BindData(DataType ColumnType::* InVariable,TFunction<AttributeType (const DataType &)> InConverter,const DataType & InDefaultValue)
```

AST · строки 67–97

```
69 Объявляет — using namespace DataStorage::Private;
71 Если (DataStorage)
73   Объявляет — AttributeType ConvertedDefault = InConverter(InDefaultValue);
76   Объявляет — TProperty<AttributeType> Prop;
77   Вызывает Prop.Bind(InVariable, MoveTemp(InConverter))
79   Возвращает TAttribute<AttributeType>::CreateLambda( [ Property = MoveTemp(Prop), Storage = DataStorage, Row = TargetRow, DefaultValue = InDefaultValue, ConvertedDefault = MoveTemp(ConvertedDefault) ]() { if(ColumnType* Column = GetColumn<ColumnType>(Storage, Row)) { return Property.Get(Column, ColumnType::StaticStruct()); } return ConvertedDefault; })
96 Возвращает TAttribute<AttributeType>()
```

<a id="sym-1581733"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindData::__anone57efdac0302

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 87 · function

```
UE::Editor::DataStorage::FAttributeBinder::BindData::__anone57efdac0302()
```

Лямбда AST · строки 87–94

```
80 Захват лямбды — [ Property = MoveTemp(Prop), Storage = DataStorage, Row = TargetRow, DefaultValue = InDefaultValue, ConvertedDefault = MoveTemp(ConvertedDefault) ]
88 Если (ColumnType* Column = GetColumn<ColumnType>(Storage, Row))
90   Возвращает Property.Get(Column, ColumnType::StaticStruct())
93 Возвращает ConvertedDefault
```

<a id="sym-1581734"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 100 · function

```
TAttribute<AttributeType> UE::Editor::DataStorage::FAttributeBinder::BindData(const FName & InIdentifier,DataType ColumnType::* InVariable,TFunction<AttributeType (const DataType &)> InConverter,const DataType & InDefaultValue)
```

AST · строки 100–132

```
103 Объявляет — using namespace DataStorage::Private;
105 Если (DataStorage)
107   Объявляет — AttributeType ConvertedDefault = InConverter(InDefaultValue);
110   Объявляет — TProperty<AttributeType> Prop;
111   Вызывает Prop.Bind(InVariable, MoveTemp(InConverter))
113   Возвращает TAttribute<AttributeType>::CreateLambda( [ Property = MoveTemp(Prop), Storage = DataStorage, Row = TargetRow, DefaultValue = InDefaultValue, ConvertedDefault = MoveTemp(ConvertedDefault), Identifier = InIdentifier ]() { if(ColumnType* Column = GetColumn<ColumnType>(Storage, Row, Identifier)) { return Property.Get(Column, ColumnType::StaticStruct()); } return ConvertedDefault; })
131 Возвращает TAttribute<AttributeType>()
```

<a id="sym-1581735"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindData::__anone57efdac0402

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 122 · function

```
UE::Editor::DataStorage::FAttributeBinder::BindData::__anone57efdac0402()
```

Лямбда AST · строки 122–129

```
114 Захват лямбды — [ Property = MoveTemp(Prop), Storage = DataStorage, Row = TargetRow, DefaultValue = InDefaultValue, ConvertedDefault = MoveTemp(ConvertedDefault), Identifier = InIdentifier ]
123 Если (ColumnType* Column = GetColumn<ColumnType>(Storage, Row, Identifier))
125   Возвращает Property.Get(Column, ColumnType::StaticStruct())
128 Возвращает ConvertedDefault
```

<a id="sym-1581736"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 136 · function

```
requires DataStorage::Private::AttributeBinderInvocable<FunctionType,DataType> auto UE::Editor::DataStorage::FAttributeBinder::BindData(DataType ColumnType::* InVariable,FunctionType && InConverter,const DataType & InDefaultValue)
```

AST · строки 136–142

```
139 Операция — using AttributeType = decltype(InConverter(std::declval<DataType>()));
141 Возвращает BindData<AttributeType, DataType>(InVariable, TFunction<AttributeType(const DataType&)>(MoveTemp(InConverter)), InDefaultValue)
```

<a id="sym-1581737"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 146 · function

```
requires DataStorage::Private::AttributeBinderInvocable<FunctionType,DataType> auto UE::Editor::DataStorage::FAttributeBinder::BindData(const FName & InIdentifier,DataType ColumnType::* InVariable,FunctionType && InConverter,const DataType & InDefaultValue)
```

AST · строки 146–152

```
149 Операция — using AttributeType = decltype(InConverter(std::declval<DataType>()));
151 Возвращает BindData<AttributeType, DataType>(InIdentifier, InVariable, TFunction<AttributeType(const DataType&)>(MoveTemp(InConverter)), InDefaultValue)
```

<a id="sym-1581738"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindColumn

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 155 · function

```
TAttribute<AttributeType> UE::Editor::DataStorage::FAttributeBinder::BindColumn(TFunction<AttributeType (const ColumnType &)> InConverter)
```

AST · строки 155–175

```
157 Если (DataStorage)
159   Возвращает TAttribute<AttributeType>::CreateLambda( [ Convertor = InConverter, Storage = DataStorage, Row = TargetRow ]() { if(ColumnType* Column = Storage->GetColumn<ColumnType>(Row)) { return Convertor(*Column); } return AttributeType(); })
174 Возвращает TAttribute<AttributeType>()
```

<a id="sym-1581739"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindColumn::__anone57efdac0502

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 165 · function

```
UE::Editor::DataStorage::FAttributeBinder::BindColumn::__anone57efdac0502()
```

Лямбда AST · строки 165–172

```
160 Захват лямбды — [ Convertor = InConverter, Storage = DataStorage, Row = TargetRow ]
166 Если (ColumnType* Column = Storage->GetColumn<ColumnType>(Row))
168   Возвращает Convertor(*Column)
171 Возвращает AttributeType()
```

<a id="sym-1581740"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindColumn

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 179 · function

```
requires DataStorage::Private::AttributeBinderColumnInvocable<FunctionType,ColumnType> auto UE::Editor::DataStorage::FAttributeBinder::BindColumn(FunctionType && InConverter)
```

AST · строки 179–185

```
182 Операция — using AttributeType = decltype(InConverter(std::declval<const ColumnType&>()));
184 Возвращает BindColumn<AttributeType, ColumnType>(TFunction<AttributeType(const ColumnType&)>(InConverter))
```

<a id="sym-1581741"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindColumnsPresence

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 188 · function

```
TAttribute<AttributeType> UE::Editor::DataStorage::FAttributeBinder::BindColumnsPresence(TFunction<AttributeType (const bool)> InConverter)
```

AST · строки 188–203

```
190 Если (DataStorage)
192   Возвращает TAttribute<AttributeType>::CreateLambda( [ Convertor = InConverter, Storage = DataStorage, Row = TargetRow ]() { return Convertor(Storage->HasColumns<ColumnTypes...>(Row)); })
202 Возвращает TAttribute<AttributeType>()
```

<a id="sym-1581742"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindColumnsPresence::__anone57efdac0602

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 198 · function

```
UE::Editor::DataStorage::FAttributeBinder::BindColumnsPresence::__anone57efdac0602()
```

Лямбда AST · строки 198–200

```
193 Захват лямбды — [ Convertor = InConverter, Storage = DataStorage, Row = TargetRow ]
199 Возвращает Convertor(Storage->HasColumns<ColumnTypes...>(Row))
```

<a id="sym-1581743"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindColumnsPresence

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 207 · function

```
requires DataStorage::Private::AttributeBinderColumnPresenceInvocable<FunctionType> auto UE::Editor::DataStorage::FAttributeBinder::BindColumnsPresence(FunctionType && InConverter)
```

AST · строки 207–213

```
210 Операция — using AttributeType = decltype(InConverter(std::declval<const bool>()));
212 Возвращает BindColumnsPresence<AttributeType, ColumnTypes...>(TFunction<AttributeType(const bool)>(MoveTemp(InConverter)))
```

<a id="sym-1581744"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindColumnsPresence

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 216 · function

```
TAttribute<AttributeType> UE::Editor::DataStorage::FAttributeBinder::BindColumnsPresence(Queries::FConditions InConditions,TFunction<AttributeType (const bool)> InConverter)
```

AST · строки 216–236

```
218 Если (DataStorage)
220   Если (!InConditions.IsCompiled())
222     Вызывает InConditions.Compile(Queries::FEditorStorageQueryConditionCompileContext(DataStorage))
224   Возвращает TAttribute<AttributeType>::CreateLambda( [ Conditions = InConditions, Convertor = InConverter, Storage = DataStorage, Row = TargetRow ]() { return Convertor(Storage->MatchesColumns(Row, Conditions)); })
235 Возвращает TAttribute<AttributeType>()
```

<a id="sym-1581745"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindColumnsPresence::__anone57efdac0702

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 231 · function

```
UE::Editor::DataStorage::FAttributeBinder::BindColumnsPresence::__anone57efdac0702()
```

Лямбда AST · строки 231–233

```
225 Захват лямбды — [ Conditions = InConditions, Convertor = InConverter, Storage = DataStorage, Row = TargetRow ]
232 Возвращает Convertor(Storage->MatchesColumns(Row, Conditions))
```

<a id="sym-1581746"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindColumnsPresence

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 240 · function

```
requires DataStorage::Private::AttributeBinderColumnPresenceInvocable<FunctionType> auto UE::Editor::DataStorage::FAttributeBinder::BindColumnsPresence(Queries::FConditions InConditions,FunctionType && InConverter)
```

AST · строки 240–246

```
243 Операция — using AttributeType = decltype(InConverter(std::declval<const bool>()));
245 Возвращает BindColumnsPresence<AttributeType>(InConditions, TFunction<AttributeType(const bool)>(MoveTemp(InConverter)))
```

<a id="sym-1581747"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindColumnData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 249 · function

```
TAttribute<AttributeType> UE::Editor::DataStorage::FAttributeBinder::BindColumnData(const TWeakObjectPtr<const UScriptStruct> & InColumnType,const TFunction<AttributeType (const TWeakObjectPtr<const UScriptStruct> &,const void *)> & InConverter)
```

AST · строки 249–271

```
252 Если (DataStorage)
254   Возвращает TAttribute<AttributeType>::CreateLambda( [ ColumnType = InColumnType, Convertor = InConverter, Storage = DataStorage, Row = TargetRow ]() { if(const void* ColumnData = Storage->GetColumnData(Row, ColumnType.Get())) { return Convertor(ColumnType, ColumnData); } return AttributeType(); })
270 Возвращает TAttribute<AttributeType>()
```

<a id="sym-1581748"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindColumnData::__anone57efdac0802

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 261 · function

```
UE::Editor::DataStorage::FAttributeBinder::BindColumnData::__anone57efdac0802()
```

Лямбда AST · строки 261–268

```
255 Захват лямбды — [ ColumnType = InColumnType, Convertor = InConverter, Storage = DataStorage, Row = TargetRow ]
262 Если (const void* ColumnData = Storage->GetColumnData(Row, ColumnType.Get()))
264   Возвращает Convertor(ColumnType, ColumnData)
267 Возвращает AttributeType()
```

<a id="sym-1581749"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindColumnData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 275 · function

```
requires DataStorage::Private::AttributeBinderColumnDataInvocable<FunctionType> auto UE::Editor::DataStorage::FAttributeBinder::BindColumnData(const TWeakObjectPtr<const UScriptStruct> & InColumnType,FunctionType && InConverter)
```

AST · строки 275–282

```
278 Операция — using AttributeType = decltype(InConverter(std::declval<const TWeakObjectPtr<const UScriptStruct>&>(), std::declval<const void*>()));
280 Возвращает BindColumnData<AttributeType>(InColumnType, TFunction<AttributeType(const TWeakObjectPtr<const UScriptStruct>&, const void*)>(InConverter))
```

<a id="sym-1581750"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindEvent

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 285 · function

```
TDelegate<InRetValType (ParamTypes...)> UE::Editor::DataStorage::FAttributeBinder::BindEvent(TDelegate<InRetValType (ParamTypes...)> ColumnType::* InVariable)
```

AST · строки 285–309

```
287 Объявляет — using namespace DataStorage::Private;
290 Объявляет — TProperty<TDelegate<InRetValType(ParamTypes...)>> Prop;
291 Вызывает Prop.Bind(InVariable)
293 Возвращает TDelegate<InRetValType(ParamTypes...)>::CreateLambda([Property = MoveTemp(Prop), Storage = DataStorage, Row = TargetRow](ParamTypes&&... Params) { if(ColumnType* Column = GetColumn<ColumnType>(Storage, Row)) { // Get the delegate in the bound column for the specified row TDelegate<InRetValType(ParamTypes...)> Delegate = Property.Get(Column, ColumnType::StaticStruct()); // Execute the delegate if it is bound if(Delegate.IsBound()) { return Delegate.Execute(Forward<ParamTypes>(Params)...); } } return InRetValType(); })
```

<a id="sym-1581751"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindEvent::__anone57efdac0902

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 295 · function

```
UE::Editor::DataStorage::FAttributeBinder::BindEvent::__anone57efdac0902(ParamTypes&&... Params)
```

Лямбда AST · строки 295–308

```
293 Захват лямбды — [Property = MoveTemp(Prop), Storage = DataStorage, Row = TargetRow]
296 Если (ColumnType* Column = GetColumn<ColumnType>(Storage, Row))
299   Объявляет — TDelegate<InRetValType(ParamTypes...)> Delegate = Property.Get(Column, ColumnType::StaticStruct());
302   Если (Delegate.IsBound())
304     Возвращает Delegate.Execute(Forward<ParamTypes>(Params)...)
307 Возвращает InRetValType()
```

<a id="sym-1581752"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindEvent

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 312 · function

```
TDelegate<InRetValType (ParamTypes...)> UE::Editor::DataStorage::FAttributeBinder::BindEvent(const FName & InIdentifier,TDelegate<InRetValType (ParamTypes...)> ColumnType::* InVariable)
```

AST · строки 312–336

```
314 Объявляет — using namespace DataStorage::Private;
317 Объявляет — TProperty<TDelegate<InRetValType(ParamTypes...)>> Prop;
318 Вызывает Prop.Bind(InVariable)
320 Возвращает TDelegate<InRetValType(ParamTypes...)>::CreateLambda([Property = MoveTemp(Prop), Storage = DataStorage, Row = TargetRow, Identifier = InIdentifier](ParamTypes&&... Params) { if(ColumnType* Column = GetColumn<ColumnType>(Storage, Row, Identifier)) { // Get the delegate in the bound column for the specified row TDelegate<InRetValType(ParamTypes...)> Delegate = Property.Get(Column, ColumnType::StaticStruct()); // Execute the delegate if it is bound if(Delegate.IsBound()) { return Delegate.Execute(Forward<ParamTypes>(Params)...); } } return InRetValType(); })
```

<a id="sym-1581753"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindEvent::__anone57efdac0a02

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 322 · function

```
UE::Editor::DataStorage::FAttributeBinder::BindEvent::__anone57efdac0a02(ParamTypes&&... Params)
```

Лямбда AST · строки 322–335

```
320 Захват лямбды — [Property = MoveTemp(Prop), Storage = DataStorage, Row = TargetRow, Identifier = InIdentifier]
323 Если (ColumnType* Column = GetColumn<ColumnType>(Storage, Row, Identifier))
326   Объявляет — TDelegate<InRetValType(ParamTypes...)> Delegate = Property.Get(Column, ColumnType::StaticStruct());
329   Если (Delegate.IsBound())
331     Возвращает Delegate.Execute(Forward<ParamTypes>(Params)...)
334 Возвращает InRetValType()
```

<a id="sym-1581754"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindEvent

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 339 · function

```
TDelegate<InRetValType (ParamTypes...)> UE::Editor::DataStorage::FAttributeBinder::BindEvent(TSharedPtr<TDelegate<InRetValType (ParamTypes...)>> ColumnType::* InVariable)
```

AST · строки 339–359

```
341 Объявляет — using namespace DataStorage::Private;
343 Объявляет — TProperty<TSharedPtr<TDelegate<InRetValType(ParamTypes...)>>> Prop;
344 Вызывает Prop.Bind(InVariable)
346 Возвращает TDelegate<InRetValType(ParamTypes...)>::CreateLambda([Property = MoveTemp(Prop), Storage = DataStorage, Row = TargetRow](ParamTypes&&... Params) { if (ColumnType* Column = GetColumn<ColumnType>(Storage, Row)) { TSharedPtr<TDelegate<InRetValType(ParamTypes...)>>& SharedDelegate = Property.Get(*Column); if (SharedDelegate && SharedDelegate->IsBound()) { return SharedDelegate->Execute(Forward<ParamTypes>(Params)...); } } return InRetValType(); })
```

<a id="sym-1581755"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindEvent::__anone57efdac0b02

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 348 · function

```
UE::Editor::DataStorage::FAttributeBinder::BindEvent::__anone57efdac0b02(ParamTypes&&... Params)
```

Лямбда AST · строки 348–358

```
346 Захват лямбды — [Property = MoveTemp(Prop), Storage = DataStorage, Row = TargetRow]
349 Если (ColumnType* Column = GetColumn<ColumnType>(Storage, Row))
351   Объявляет — TSharedPtr<TDelegate<InRetValType(ParamTypes...)>>& SharedDelegate = Property.Get(*Column);
352   Если (SharedDelegate && SharedDelegate->IsBound())
354     Возвращает SharedDelegate->Execute(Forward<ParamTypes>(Params)...)
357 Возвращает InRetValType()
```

<a id="sym-1581756"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindEvent

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 362 · function

```
TDelegate<InRetValType (ParamTypes...)> UE::Editor::DataStorage::FAttributeBinder::BindEvent(const FName & InIdentifier,TSharedPtr<TDelegate<InRetValType (ParamTypes...)>> ColumnType::* InVariable)
```

AST · строки 362–382

```
364 Объявляет — using namespace DataStorage::Private;
366 Объявляет — TProperty<TSharedPtr<TDelegate<InRetValType(ParamTypes...)>>> Prop;
367 Вызывает Prop.Bind(InVariable)
369 Возвращает TDelegate<InRetValType(ParamTypes...)>::CreateLambda([Property = MoveTemp(Prop), Storage = DataStorage, Row = TargetRow, Identifier = InIdentifier](ParamTypes&&... Params) { if (ColumnType* Column = GetColumn<ColumnType>(Storage, Row, Identifier)) { TSharedPtr<TDelegate<InRetValType(ParamTypes...)>>& SharedDelegate = Property.Get(*Column); if (SharedDelegate && SharedDelegate->IsBound()) { return SharedDelegate->Execute(Forward<ParamTypes>(Params)...); } } return InRetValType(); })
```

<a id="sym-1581757"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindEvent::__anone57efdac0c02

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 371 · function

```
UE::Editor::DataStorage::FAttributeBinder::BindEvent::__anone57efdac0c02(ParamTypes&&... Params)
```

Лямбда AST · строки 371–381

```
369 Захват лямбды — [Property = MoveTemp(Prop), Storage = DataStorage, Row = TargetRow, Identifier = InIdentifier]
372 Если (ColumnType* Column = GetColumn<ColumnType>(Storage, Row, Identifier))
374   Объявляет — TSharedPtr<TDelegate<InRetValType(ParamTypes...)>>& SharedDelegate = Property.Get(*Column);
375   Если (SharedDelegate && SharedDelegate->IsBound())
377     Возвращает SharedDelegate->Execute(Forward<ParamTypes>(Params)...)
380 Возвращает InRetValType()
```

<a id="sym-1581758"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindEventAttribute

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 385 · function

```
TAttribute<InRetValType> UE::Editor::DataStorage::FAttributeBinder::BindEventAttribute(TSharedPtr<TDelegate<InRetValType ()>> ColumnType::* InVariable,InRetValType DefaultValue)
```

AST · строки 385–407

```
389 Объявляет — using namespace DataStorage::Private;
391 Объявляет — TProperty<TSharedPtr<TDelegate<InRetValType()>>> Prop;
392 Вызывает Prop.Bind(InVariable)
394 Возвращает TAttribute<InRetValType>::CreateLambda([Property = MoveTemp(Prop), Storage = DataStorage, Row = TargetRow, Default = MoveTemp(DefaultValue)]() { if (ColumnType* Column = GetColumn<ColumnType>(Storage, Row)) { TSharedPtr<TDelegate<InRetValType()>>& SharedDelegate = Property.Get(*Column); if (SharedDelegate && SharedDelegate->IsBound()) { return SharedDelegate->Execute(); } } return Default; })
```

<a id="sym-1581759"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindEventAttribute::__anone57efdac0d02

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 396 · function

```
UE::Editor::DataStorage::FAttributeBinder::BindEventAttribute::__anone57efdac0d02()
```

Лямбда AST · строки 396–406

```
394 Захват лямбды — [Property = MoveTemp(Prop), Storage = DataStorage, Row = TargetRow, Default = MoveTemp(DefaultValue)]
397 Если (ColumnType* Column = GetColumn<ColumnType>(Storage, Row))
399   Объявляет — TSharedPtr<TDelegate<InRetValType()>>& SharedDelegate = Property.Get(*Column);
400   Если (SharedDelegate && SharedDelegate->IsBound())
402     Возвращает SharedDelegate->Execute()
405 Возвращает Default
```

<a id="sym-1581760"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindEventAttribute

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 410 · function

```
TAttribute<InRetValType> UE::Editor::DataStorage::FAttributeBinder::BindEventAttribute(const FName & InIdentifier,TSharedPtr<TDelegate<InRetValType ()>> ColumnType::* InVariable,InRetValType DefaultValue)
```

AST · строки 410–433

```
415 Объявляет — using namespace DataStorage::Private;
417 Объявляет — TProperty<TSharedPtr<TDelegate<InRetValType()>>> Prop;
418 Вызывает Prop.Bind(InVariable)
420 Возвращает TAttribute<InRetValType>::CreateLambda([Property = MoveTemp(Prop), Storage = DataStorage, Row = TargetRow, Identifier = InIdentifier, Default = MoveTemp(DefaultValue)]() { if (ColumnType* Column = GetColumn<ColumnType>(Storage, Row, Identifier)) { TSharedPtr<TDelegate<InRetValType()>>& SharedDelegate = Property.Get(*Column); if (SharedDelegate && SharedDelegate->IsBound()) { return SharedDelegate->Execute(); } } return Default; })
```

<a id="sym-1581761"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindEventAttribute::__anone57efdac0e02

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 422 · function

```
UE::Editor::DataStorage::FAttributeBinder::BindEventAttribute::__anone57efdac0e02()
```

Лямбда AST · строки 422–432

```
420 Захват лямбды — [Property = MoveTemp(Prop), Storage = DataStorage, Row = TargetRow, Identifier = InIdentifier, Default = MoveTemp(DefaultValue)]
423 Если (ColumnType* Column = GetColumn<ColumnType>(Storage, Row, Identifier))
425   Объявляет — TSharedPtr<TDelegate<InRetValType()>>& SharedDelegate = Property.Get(*Column);
426   Если (SharedDelegate && SharedDelegate->IsBound())
428     Возвращает SharedDelegate->Execute()
431 Возвращает Default
```

<a id="sym-1581762"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindText

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 436 · function

```
TAttribute<FText> UE::Editor::DataStorage::FAttributeBinder::BindText(FString ColumnType::* InFStringVariable)
```

AST · строки 436–442

```
438 Возвращает BindData(InFStringVariable, [](const FString& InString) { return FText::FromString(InString); }, FString())
```

<a id="sym-1581763"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindText::__anone57efdac0f02

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 439 · function

```
UE::Editor::DataStorage::FAttributeBinder::BindText::__anone57efdac0f02(const FString& InString)
```

Лямбда AST · строки 439–441

```
438 Захват лямбды — []
440 Возвращает FText::FromString(InString)
```

<a id="sym-1581764"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindText

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 445 · function

```
TAttribute<FText> UE::Editor::DataStorage::FAttributeBinder::BindText(const FName & InIdentifier,FString ColumnType::* InFStringVariable)
```

AST · строки 445–451

```
447 Возвращает BindData(InIdentifier, InFStringVariable, [](const FString& InString) { return FText::FromString(InString); }, FString())
```

<a id="sym-1581765"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindText::__anone57efdac1002

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 448 · function

```
UE::Editor::DataStorage::FAttributeBinder::BindText::__anone57efdac1002(const FString& InString)
```

Лямбда AST · строки 448–450

```
447 Захват лямбды — []
449 Возвращает FText::FromString(InString)
```

<a id="sym-1581766"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindText

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 454 · function

```
TAttribute<FText> UE::Editor::DataStorage::FAttributeBinder::BindText(FName ColumnType::* InFNameVariable)
```

AST · строки 454–460

```
456 Возвращает BindData(InFNameVariable, [](const FName& InName) { return FText::FromName(InName); }, FName())
```

<a id="sym-1581767"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindText::__anone57efdac1102

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 457 · function

```
UE::Editor::DataStorage::FAttributeBinder::BindText::__anone57efdac1102(const FName& InName)
```

Лямбда AST · строки 457–459

```
456 Захват лямбды — []
458 Возвращает FText::FromName(InName)
```

<a id="sym-1581768"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindText

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 463 · function

```
TAttribute<FText> UE::Editor::DataStorage::FAttributeBinder::BindText(const FName & InIdentifier,FName ColumnType::* InFNameVariable)
```

AST · строки 463–469

```
465 Возвращает BindData(InIdentifier, InFNameVariable, [](const FName& InName) { return FText::FromName(InName); }, FName())
```

<a id="sym-1581769"></a>

## UE::Editor::DataStorage::FAttributeBinder::BindText::__anone57efdac1202

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBinding.inl, строка 466 · function

```
UE::Editor::DataStorage::FAttributeBinder::BindText::__anone57efdac1202(const FName& InName)
```

Лямбда AST · строки 466–468

```
465 Захват лямбды — []
467 Возвращает FText::FromName(InName)
```

<a id="sym-1581770"></a>

## UE::Editor::DataStorage::Private::GetColumn

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingProperty.h, строка 33 · function

```
ColumnType * UE::Editor::DataStorage::Private::GetColumn(ICoreProvider * DataStorage,RowHandle Row)
```

AST · строки 33–36

```
35 Возвращает DataStorage->GetColumn<ColumnType>(Row)
```

<a id="sym-1581771"></a>

## UE::Editor::DataStorage::Private::GetColumn

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingProperty.h, строка 39 · function

```
ColumnType * UE::Editor::DataStorage::Private::GetColumn(ICoreProvider * DataStorage,RowHandle Row,const FName & InIdentifier)
```

AST · строки 39–47

```
41 Если (ensureMsgf(InIdentifier != NAME_None, TEXT("None identifier passed to dynamic column version of GetColumn. Will always return nullptr")))
43   Возвращает DataStorage->GetColumn<ColumnType>(Row, InIdentifier)
46 Возвращает nullptr
```

<a id="sym-1581772"></a>

## UE::Editor::DataStorage::Private::TEmptyProperty::Get

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingProperty.h, строка 52 · prototype

```
PropertyType * UE::Editor::DataStorage::Private::TEmptyProperty::Get(void * Object) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581786)

<a id="sym-1581773"></a>

## UE::Editor::DataStorage::Private::TEmptyProperty::Get

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingProperty.h, строка 53 · prototype

```
const PropertyType * UE::Editor::DataStorage::Private::TEmptyProperty::Get(const void * Object) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581787)

<a id="sym-1581774"></a>

## UE::Editor::DataStorage::Private::TDirectProperty::Get

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingProperty.h, строка 62 · prototype

```
PropertyType * UE::Editor::DataStorage::Private::TDirectProperty::Get(void * Object) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581788)

<a id="sym-1581775"></a>

## UE::Editor::DataStorage::Private::TDirectProperty::Get

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingProperty.h, строка 63 · prototype

```
const PropertyType * UE::Editor::DataStorage::Private::TDirectProperty::Get(const void * Object) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581789)

<a id="sym-1581776"></a>

## UE::Editor::DataStorage::Private::TConvertibleProperty::Get

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingProperty.h, строка 76 · prototype

```
PropertyType * UE::Editor::DataStorage::Private::TConvertibleProperty::Get(void * Object) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581790)

<a id="sym-1581777"></a>

## UE::Editor::DataStorage::Private::TConvertibleProperty::Get

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingProperty.h, строка 77 · prototype

```
const PropertyType * UE::Editor::DataStorage::Private::TConvertibleProperty::Get(const void * Object) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581791)

<a id="sym-1581778"></a>

## UE::Editor::DataStorage::Private::TProperty::Bind

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingProperty.h, строка 92 · prototype

```
void UE::Editor::DataStorage::Private::TProperty::Bind(PropertyType ObjectType::* Variable)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581792)

Комментарий исходника

```
Bind this property directly
```

<a id="sym-1581779"></a>

## UE::Editor::DataStorage::Private::TProperty::Bind

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingProperty.h, строка 96 · prototype

```
void UE::Editor::DataStorage::Private::TProperty::Bind(InputType ObjectType::* Variable,TFunction<PropertyType (const InputType &)> Converter)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581793)

Комментарий исходника

```
Bind this property using a conversion function
```

<a id="sym-1581780"></a>

## UE::Editor::DataStorage::Private::TProperty::Get

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingProperty.h, строка 100 · prototype

```
PropertyType & UE::Editor::DataStorage::Private::TProperty::Get(ObjectType & Object) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581795)

Комментарий исходника

```
Get the bound property for the specified object
```

<a id="sym-1581781"></a>

## UE::Editor::DataStorage::Private::TProperty::Get

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingProperty.h, строка 104 · prototype

```
const PropertyType & UE::Editor::DataStorage::Private::TProperty::Get(const ObjectType & Object) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581796)

Комментарий исходника

```
Get the bound property for the specified object
```

<a id="sym-1581782"></a>

## UE::Editor::DataStorage::Private::TProperty::Get

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingProperty.h, строка 107 · prototype

```
PropertyType & UE::Editor::DataStorage::Private::TProperty::Get(void * Object,TWeakObjectPtr<const UScriptStruct> Type) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581797)

Комментарий исходника

```
Get the bound property for this specified object ptr by providing type information about the object
```

<a id="sym-1581783"></a>

## UE::Editor::DataStorage::Private::TProperty::Get

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingProperty.h, строка 110 · prototype

```
const PropertyType & UE::Editor::DataStorage::Private::TProperty::Get(const void * Object,TWeakObjectPtr<const UScriptStruct> Type) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581799)

Комментарий исходника

```
Get the bound property for this specified object ptr by providing type information about the object
```

<a id="sym-1581784"></a>

## UE::Editor::DataStorage::Private::TProperty::GetObjectTypeInfo

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingProperty.h, строка 113 · prototype

```
TWeakObjectPtr<const UScriptStruct> UE::Editor::DataStorage::Private::TProperty::GetObjectTypeInfo() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581801)

Комментарий исходника

```
Returns the stored type information or null if no type was set.
```

<a id="sym-1581785"></a>

## UE::Editor::DataStorage::Private::TProperty::IsBound

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingProperty.h, строка 116 · prototype

```
bool UE::Editor::DataStorage::Private::TProperty::IsBound() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581802)

Комментарий исходника

```
Whether or not this property has been bound.
```

<a id="sym-1581786"></a>

## UE::Editor::DataStorage::Private::TEmptyProperty::Get

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingProperty.h, строка 136 · function

```
PropertyType * UE::Editor::DataStorage::Private::TEmptyProperty::Get(void * Object) const
```

AST · строки 136–140

```
138 Вызывает checkf(false, TEXT("Empty properties shouldn't be accessed."))
139 Возвращает nullptr
```

<a id="sym-1581787"></a>

## UE::Editor::DataStorage::Private::TEmptyProperty::Get

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingProperty.h, строка 143 · function

```
const PropertyType * UE::Editor::DataStorage::Private::TEmptyProperty::Get(const void * Object) const
```

AST · строки 143–147

```
145 Вызывает checkf(false, TEXT("Empty properties shouldn't be accessed."))
146 Возвращает nullptr
```

<a id="sym-1581788"></a>

## UE::Editor::DataStorage::Private::TDirectProperty::Get

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingProperty.h, строка 155 · function

```
PropertyType * UE::Editor::DataStorage::Private::TDirectProperty::Get(void * Object) const
```

AST · строки 155–158

```
157 Возвращает reinterpret_cast<PropertyType*>((reinterpret_cast<char*>(Object) + Offset))
```

<a id="sym-1581789"></a>

## UE::Editor::DataStorage::Private::TDirectProperty::Get

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingProperty.h, строка 161 · function

```
const PropertyType * UE::Editor::DataStorage::Private::TDirectProperty::Get(const void * Object) const
```

AST · строки 161–164

```
163 Возвращает reinterpret_cast<const PropertyType*>((reinterpret_cast<const char*>(Object) + Offset))
```

<a id="sym-1581790"></a>

## UE::Editor::DataStorage::Private::TConvertibleProperty::Get

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingProperty.h, строка 172 · function

```
PropertyType * UE::Editor::DataStorage::Private::TConvertibleProperty::Get(void * Object) const
```

AST · строки 172–176

```
174 Записывает в Cache значение Converter(Object)
175 Возвращает &Cache
```

<a id="sym-1581791"></a>

## UE::Editor::DataStorage::Private::TConvertibleProperty::Get

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingProperty.h, строка 179 · function

```
const PropertyType * UE::Editor::DataStorage::Private::TConvertibleProperty::Get(const void * Object) const
```

AST · строки 179–183

```
181 Записывает в Cache значение Converter(Object)
182 Возвращает &Cache
```

<a id="sym-1581792"></a>

## UE::Editor::DataStorage::Private::TProperty::Bind

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingProperty.h, строка 192 · function

```
void UE::Editor::DataStorage::Private::TProperty::Bind(PropertyType ObjectType::* Variable)
```

AST с фрагментами · строки 192–199

```
194 Объявляет — TDirectProperty<PropertyType> Result;
195 Записывает в Result.Offset значение reinterpret_cast<size_t>(&(reinterpret_cast<const ObjectType*>(0)->*Variable))
197 Записывает в ObjectTypeInfo значение ObjectType::StaticStruct()
198 Записывает в InternalProperty значение InternalPropertyType(TInPlaceType<TDirectProperty<PropertyType>>(), MoveTemp(Result))
```

<a id="sym-1581793"></a>

## UE::Editor::DataStorage::Private::TProperty::Bind

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingProperty.h, строка 203 · function

```
void UE::Editor::DataStorage::Private::TProperty::Bind(InputType ObjectType::* Variable,TFunction<PropertyType (const InputType &)> Converter)
```

AST с фрагментами · строки 203–213

```
205 Объявляет — TConvertibleProperty<PropertyType> Result;
206 Записывает в Result.Converter значение [Converter = MoveTemp(Converter), Variable](const void* Object) { return Converter(reinterpret_cast<const ObjectType*>(Object)->*Variable); }
211 Записывает в ObjectTypeInfo значение ObjectType::StaticStruct()
212 Записывает в InternalProperty значение InternalPropertyType(TInPlaceType<TConvertibleProperty<PropertyType>>(), MoveTemp(Result))
```

<a id="sym-1581794"></a>

## UE::Editor::DataStorage::Private::TProperty::Bind::__anon48052bf60102

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingProperty.h, строка 207 · function

```
UE::Editor::DataStorage::Private::TProperty::Bind::__anon48052bf60102(const void* Object)
```

Лямбда AST с фрагментами · строки 207–209

```
206 Захват лямбды — [Converter = MoveTemp(Converter), Variable]
208 Возвращает Converter(reinterpret_cast<const ObjectType*>(Object)->*Variable)
```

<a id="sym-1581795"></a>

## UE::Editor::DataStorage::Private::TProperty::Get

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingProperty.h, строка 217 · function

```
PropertyType & UE::Editor::DataStorage::Private::TProperty::Get(ObjectType & Object) const
```

Границы Ctags · строки 217–220

```
219 Возвращает Get(&Object, ObjectType::StaticStruct())
```

<a id="sym-1581796"></a>

## UE::Editor::DataStorage::Private::TProperty::Get

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingProperty.h, строка 224 · function

```
const PropertyType & UE::Editor::DataStorage::Private::TProperty::Get(const ObjectType & Object) const
```

Границы Ctags · строки 224–227

```
226 Возвращает Get(&Object, ObjectType::StaticStruct())
```

<a id="sym-1581797"></a>

## UE::Editor::DataStorage::Private::TProperty::Get

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingProperty.h, строка 230 · function

```
PropertyType & UE::Editor::DataStorage::Private::TProperty::Get(void * Object,TWeakObjectPtr<const UScriptStruct> Type) const
```

Границы Ctags · строки 230–240

```
232 Вызывает checkf(Object, TEXT("Nullptr pointer provided to Object while trying to retrieve a property value."))
233 Вызывает checkf(Type.IsValid(), TEXT("Nullptr pointer provided to Type while trying to retrieve a property value."))
234 Вызывает checkf(IsBound(), TEXT("Attempting to retrieve the value of object type (%s) from a property that wasn't bound."), *Type->GetFName().ToString())
236 Вызывает ensureMsgf(Type == ObjectTypeInfo, TEXT("Provided object type (%s) did not match bound object type (%s)."), *Type->GetFName().ToString(), ObjectTypeInfo.IsValid() ? *ObjectTypeInfo->GetFName().ToString() : TEXT("<no type>"))
239 Возвращает *Visit([Object](auto&& Prop) { return Prop.Get(Object); }, InternalProperty)
```

<a id="sym-1581798"></a>

## UE::Editor::DataStorage::Private::TProperty::Get::__anon48052bf60202

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingProperty.h, строка 239 · function

```
UE::Editor::DataStorage::Private::TProperty::Get::__anon48052bf60202(auto&& Prop)
```

Лямбда AST · строки 239–239

```
239 Захват лямбды — [Object]
239 Возвращает Prop.Get(Object)
```

<a id="sym-1581799"></a>

## UE::Editor::DataStorage::Private::TProperty::Get

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingProperty.h, строка 243 · function

```
const PropertyType & UE::Editor::DataStorage::Private::TProperty::Get(const void * Object,TWeakObjectPtr<const UScriptStruct> Type) const
```

Границы Ctags · строки 243–253

```
245 Вызывает checkf(Object, TEXT("Nullptr pointer provided to Object while trying to retrieve a property value."))
246 Вызывает checkf(Type.IsValid(), TEXT("Nullptr pointer provided to Type while trying to retrieve a property value."))
247 Вызывает checkf(IsBound(), TEXT("Attempting to retrieve the value of object type (%s) from a property that wasn't bound."), *Type->GetFName().ToString())
249 Вызывает ensureMsgf(Type == ObjectTypeInfo, TEXT("Provided object type (%s) did not match bound object type (%s)."), *Type->GetFName().ToString(), ObjectTypeInfo.IsValid() ? *ObjectTypeInfo->GetFName().ToString() : TEXT("<no type>"))
252 Возвращает *Visit([Object](auto&& Prop) { return Prop.Get(Object); }, InternalProperty)
```

<a id="sym-1581800"></a>

## UE::Editor::DataStorage::Private::TProperty::Get::__anon48052bf60302

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingProperty.h, строка 252 · function

```
UE::Editor::DataStorage::Private::TProperty::Get::__anon48052bf60302(auto&& Prop)
```

Лямбда AST · строки 252–252

```
252 Захват лямбды — [Object]
252 Возвращает Prop.Get(Object)
```

<a id="sym-1581801"></a>

## UE::Editor::DataStorage::Private::TProperty::GetObjectTypeInfo

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingProperty.h, строка 256 · function

```
TWeakObjectPtr<const UScriptStruct> UE::Editor::DataStorage::Private::TProperty::GetObjectTypeInfo() const
```

AST · строки 256–259

```
258 Возвращает ObjectTypeInfo
```

<a id="sym-1581802"></a>

## UE::Editor::DataStorage::Private::TProperty::IsBound

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingProperty.h, строка 262 · function

```
bool UE::Editor::DataStorage::Private::TProperty::IsBound() const
```

AST · строки 262–265

```
264 Возвращает !InternalProperty.template IsType<TEmptyProperty<PropertyType>>()
```

<a id="sym-1581803"></a>

## UE::Editor::DataStorage::FTextAttributeFormatted::Arg

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingText.h, строка 24 · prototype

```
FTextAttributeFormatted & UE::Editor::DataStorage::FTextAttributeFormatted::Arg(FString Name,FFormatArgumentValue Value)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581427)

<a id="sym-1581804"></a>

## UE::Editor::DataStorage::FTextAttributeFormatted::Arg

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingText.h, строка 27 · prototype

```
FTextAttributeFormatted & UE::Editor::DataStorage::FTextAttributeFormatted::Arg(FString Name,FText ColumnType::* Variable,FFormatArgumentValue Default={},FName ColumnIdentifier=NAME_None)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581811)

<a id="sym-1581805"></a>

## UE::Editor::DataStorage::FTextAttributeFormatted::Arg

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingText.h, строка 31 · prototype

```
FTextAttributeFormatted & UE::Editor::DataStorage::FTextAttributeFormatted::Arg(FString Name,FString ColumnType::* Variable,FFormatArgumentValue Default={},FName ColumnIdentifier=NAME_None)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581812)

<a id="sym-1581806"></a>

## UE::Editor::DataStorage::FTextAttributeFormatted::Arg

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingText.h, строка 35 · prototype

```
FTextAttributeFormatted & UE::Editor::DataStorage::FTextAttributeFormatted::Arg(FString Name,FName ColumnType::* Variable,FFormatArgumentValue Default={},FName ColumnIdentifier=NAME_None)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581814)

<a id="sym-1581807"></a>

## UE::Editor::DataStorage::FTextAttributeFormatted::Arg

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingText.h, строка 39 · prototype

```
FTextAttributeFormatted & UE::Editor::DataStorage::FTextAttributeFormatted::Arg(FString Name,DataType ColumnType::* Variable,const TFunction<FText (const DataType &)> & Converter,FFormatArgumentValue Default={},FName ColumnIdentifier=NAME_None)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581816)

<a id="sym-1581808"></a>

## UE::Editor::DataStorage::FTextAttributeFormatted::Arg

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingText.h, строка 48 · prototype

```
requires DataStorage::Private::AttributeBinderInvocable<FunctionType,DataType> FTextAttributeFormatted & UE::Editor::DataStorage::FTextAttributeFormatted::Arg(FString Name,DataType ColumnType::* Variable,FunctionType Converter,FFormatArgumentValue Default={},FName ColumnIdentifier=NAME_None)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581817)

<a id="sym-1581809"></a>

## UE::Editor::DataStorage::FTextAttributeFormatted::operator TAttribute<FText>

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingText.h, строка 51 · prototype

```
UE::Editor::DataStorage::FTextAttributeFormatted::operator TAttribute<FText>()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581428)

<a id="sym-1581810"></a>

## UE::Editor::DataStorage::FTextAttributeFormatted::FTextAttributeFormatted

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingText.h, строка 54 · prototype

```
UE::Editor::DataStorage::FTextAttributeFormatted::FTextAttributeFormatted(FTextFormat InFormat,RowHandle InTargetRow,ICoreProvider * InDataStorage)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581426)

<a id="sym-1581811"></a>

## UE::Editor::DataStorage::FTextAttributeFormatted::Arg

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingText.h, строка 72 · function

```
FTextAttributeFormatted & UE::Editor::DataStorage::FTextAttributeFormatted::Arg(FString Name,FText ColumnType::* Variable,FFormatArgumentValue Default,FName ColumnIdentifier)
```

Границы Ctags · строки 72–81

```
75 Объявляет — DataStorage::Private::TProperty<FText> Prop;
76 Вызывает Prop.Bind(Variable)
77 Вызывает NamedProperties.Add(MoveTemp(Name), FPropertyInfo{ .Property = MoveTemp(Prop), .Default = MoveTemp(Default), .DynamicColumnIdentifier = ColumnIdentifier})
80 Возвращает *this
```

<a id="sym-1581812"></a>

## UE::Editor::DataStorage::FTextAttributeFormatted::Arg

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingText.h, строка 84 · function

```
FTextAttributeFormatted & UE::Editor::DataStorage::FTextAttributeFormatted::Arg(FString Name,FString ColumnType::* Variable,FFormatArgumentValue Default,FName ColumnIdentifier)
```

Границы Ctags · строки 84–88

```
87 Возвращает Arg(MoveTemp(Name), Variable, [](const FString& Value) { return FText::FromString(Value); }, MoveTemp(Default), ColumnIdentifier)
```

<a id="sym-1581813"></a>

## UE::Editor::DataStorage::FTextAttributeFormatted::Arg::__anon999662b60102

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingText.h, строка 87 · function

```
UE::Editor::DataStorage::FTextAttributeFormatted::Arg::__anon999662b60102(const FString& Value)
```

Лямбда AST · строки 87–87

```
87 Захват лямбды — []
87 Возвращает FText::FromString(Value)
```

<a id="sym-1581814"></a>

## UE::Editor::DataStorage::FTextAttributeFormatted::Arg

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingText.h, строка 91 · function

```
FTextAttributeFormatted & UE::Editor::DataStorage::FTextAttributeFormatted::Arg(FString Name,FName ColumnType::* Variable,FFormatArgumentValue Default,FName ColumnIdentifier)
```

Границы Ctags · строки 91–95

```
94 Возвращает Arg(MoveTemp(Name), Variable, [](const FName& Value) { return FText::FromName(Value); }, MoveTemp(Default), ColumnIdentifier)
```

<a id="sym-1581815"></a>

## UE::Editor::DataStorage::FTextAttributeFormatted::Arg::__anon999662b60202

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingText.h, строка 94 · function

```
UE::Editor::DataStorage::FTextAttributeFormatted::Arg::__anon999662b60202(const FName& Value)
```

Лямбда AST · строки 94–94

```
94 Захват лямбды — []
94 Возвращает FText::FromName(Value)
```

<a id="sym-1581816"></a>

## UE::Editor::DataStorage::FTextAttributeFormatted::Arg

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingText.h, строка 98 · function

```
FTextAttributeFormatted & UE::Editor::DataStorage::FTextAttributeFormatted::Arg(FString Name,DataType ColumnType::* Variable,const TFunction<FText (const DataType &)> & Converter,FFormatArgumentValue Default,FName ColumnIdentifier)
```

Границы Ctags · строки 98–111

```
105 Объявляет — DataStorage::Private::TProperty<FText> Prop;
106 Вызывает Prop.Bind(Variable, Converter)
107 Вызывает NamedProperties.Add(MoveTemp(Name), FPropertyInfo{ .Property = MoveTemp(Prop), .Default = MoveTemp(Default), .DynamicColumnIdentifier = ColumnIdentifier })
110 Возвращает *this
```

<a id="sym-1581817"></a>

## UE::Editor::DataStorage::FTextAttributeFormatted::Arg

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementAttributeBindingText.h, строка 115 · function

```
requires DataStorage::Private::AttributeBinderInvocable<FunctionType,DataType> FTextAttributeFormatted & UE::Editor::DataStorage::FTextAttributeFormatted::Arg(FString Name,DataType ColumnType::* Variable,FunctionType Converter,FFormatArgumentValue Default,FName ColumnIdentifier)
```

Границы Ctags · строки 115–123

```
122 Возвращает Arg(MoveTemp(Name), Variable, TFunction<FText(const DataType&)>(MoveTemp(Converter)), MoveTemp(Default), ColumnIdentifier)
```

<a id="sym-1581818"></a>

## UE::Editor::DataStorage::ColumnUtils::SetColumnValue

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementColumnUtils.h, строка 23 · prototype

```
void UE::Editor::DataStorage::ColumnUtils::SetColumnValue(void * ColumnData,const UScriptStruct * ColumnType,FName ArgumentName,const FString & ArgumentValue)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581126)

Комментарий исходника

```
If found in the column, the variable under the provided name will be updated to the target value. 
The target variable must be convertable from string. Any incompatible or missing variables will
be silently ignored.
```

<a id="sym-1581819"></a>

## UE::Editor::DataStorage::ColumnUtils::SetColumnValues

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementColumnUtils.h, строка 30 · prototype

```
void UE::Editor::DataStorage::ColumnUtils::SetColumnValues(void * ColumnData,const UScriptStruct * ColumnType,TConstArrayView<Argument> Arguments)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581127)

Комментарий исходника

```
If found in the column, the variables under the provided names will be updated to the target values.
The target variables must be convertable from string. Any incompatible or missing variables will
be silently ignored.
```

<a id="sym-1581820"></a>

## UE::Editor::DataStorage::ColumnUtils::SetColumnValue

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementColumnUtils.h, строка 34 · function

```
void UE::Editor::DataStorage::ColumnUtils::SetColumnValue(ColumnType & Column,FName ArgumentName,const FString & ArgumentValue)
```

AST · строки 34–37

```
36 Вызывает SetColumnValue(&Column, ColumnType::StaticStruct(), ArgumentName, ArgumentValue)
```

<a id="sym-1581821"></a>

## UE::Editor::DataStorage::ColumnUtils::SetColumnValues

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementColumnUtils.h, строка 41 · function

```
void UE::Editor::DataStorage::ColumnUtils::SetColumnValues(ColumnType & Column,TConstArrayView<Argument> Arguments)
```

AST · строки 41–44

```
43 Вызывает SetColumnValues(&Column, ColumnType::StaticStruct(), Arguments)
```

<a id="sym-1581822"></a>

## UE::Editor::DataStorage::ColumnUtils::IsDynamicTemplate

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementColumnUtils.h, строка 47 · prototype

```
bool UE::Editor::DataStorage::ColumnUtils::IsDynamicTemplate(const UScriptStruct * InColumn)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581128)

Комментарий исходника

```
Utility function to check if a column type is a dynamic template.
```

<a id="sym-1581823"></a>

## UE::Editor::DataStorage::ColumnUtils::IsDerivedFromDynamicTemplate

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementColumnUtils.h, строка 50 · prototype

```
bool UE::Editor::DataStorage::ColumnUtils::IsDerivedFromDynamicTemplate(const UScriptStruct * InColumn)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581129)

Комментарий исходника

```
Utility function to check if a column type is derived from a dynamic template.
```

<a id="sym-1581824"></a>

## UE::Editor::DataStorage::ColumnUtils::GetDynamicColumnIdentifier

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementColumnUtils.h, строка 53 · prototype

```
FName UE::Editor::DataStorage::ColumnUtils::GetDynamicColumnIdentifier(const UScriptStruct * InColumn)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581130)

Комментарий исходника

```
Utility function to get the identifier for a dynamic column, NAME_None if invalid
```

<a id="sym-1581825"></a>

## UE::Editor::DataStorage::FConcurrentRowHandleCollector::~FConcurrentRowHandleCollector

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementConcurrentRowHandleCollector.h, строка 34 · prototype

```
UE::Editor::DataStorage::FConcurrentRowHandleCollector::~FConcurrentRowHandleCollector()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581131)

<a id="sym-1581826"></a>

## UE::Editor::DataStorage::FConcurrentRowHandleCollector::Append

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementConcurrentRowHandleCollector.h, строка 55 · prototype

```
void UE::Editor::DataStorage::FConcurrentRowHandleCollector::Append(FRowHandleArray && LocalArray)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581132)

Комментарий исходника

```
Moves the provided array into the collected list by either appending (Array) or uniquely merging (Set).
This function can be repeatedly collect from multiple threads at the same time.

The approach for writing results back is a two step process. In the first step it tries to grab the 
temp local array that's shared by all threads. If that returns a nullptr it means there's no array yet or
another thread has already claimed it, in which case a new array is created. If it does manage to get a
hold of the array it merges its own local changes into it.
In the next phase it tries to place the locally update version of the array back so other threads can
add to it. If the shared array is a nullptr than it can move the local version into it, but if another
thread has already set it, it needs to try to grab that version and merge the local copy into it. This
local copy becomes the new target to place in the shared location.

In practice there will be multiple merges collections present for the majority of processing and separate
threads will merge them together into a single final collection over time. This does result in later threads
having to merge increasingly large list, with one thread have to merge the final largest list. As a result this
leads to threads starting fast but taking increasingly long to run. It's therefore recommended to run queries
with `AutoBalanceParallelChunkProcessing`.
```

<a id="sym-1581827"></a>

## UE::Editor::DataStorage::FConcurrentRowHandleCollector::Collect

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementConcurrentRowHandleCollector.h, строка 65 · prototype

```
bool UE::Editor::DataStorage::FConcurrentRowHandleCollector::Collect(FRowHandleArray & AccumulatedCollection)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581133)

Комментарий исходника

```
Collect the final results and merge with the provided list.
Returns true if additions were mode, otherwise false.

This function should be called once from a single thread to collect the final list. This can be called if threads 
are still adding new values to the collector, in which case this will remove the row handles merged into "Result" 
and will merge the rest when this is called again.
```

<a id="sym-1581828"></a>

## UE::Editor::DataStorage::FConcurrentRowHandleCollector::~FConcurrentRowHandleCollector

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementConcurrentRowHandleCollector.h, строка 74 · prototype

```
UE::Editor::DataStorage::FConcurrentRowHandleCollector::~FConcurrentRowHandleCollector()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581131)

<a id="sym-1581829"></a>

## UE::Editor::DataStorage::FConcurrentRowHandleCollector::Append

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementConcurrentRowHandleCollector.h, строка 75 · prototype

```
void UE::Editor::DataStorage::FConcurrentRowHandleCollector::Append(FRowHandleArray &&)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581132)

<a id="sym-1581830"></a>

## UE::Editor::DataStorage::FConcurrentRowHandleCollector::Collect

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementConcurrentRowHandleCollector.h, строка 76 · prototype

```
bool UE::Editor::DataStorage::FConcurrentRowHandleCollector::Collect(FRowHandleArray &)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581133)

<a id="sym-1581831"></a>

## UE::Editor::DataStorage::FConcurrentRowHandleCollector::~FConcurrentRowHandleCollector

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementConcurrentRowHandleCollector.h, строка 78 · prototype

```
UE::Editor::DataStorage::FConcurrentRowHandleCollector::~FConcurrentRowHandleCollector()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581131)

<a id="sym-1581832"></a>

## UE::Editor::DataStorage::FConcurrentRowHandleCollector::Append

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementConcurrentRowHandleCollector.h, строка 79 · prototype

```
void UE::Editor::DataStorage::FConcurrentRowHandleCollector::Append(FRowHandleArray &&)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581132)

<a id="sym-1581833"></a>

## UE::Editor::DataStorage::FConcurrentRowHandleCollector::Collect

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementConcurrentRowHandleCollector.h, строка 80 · prototype

```
bool UE::Editor::DataStorage::FConcurrentRowHandleCollector::Collect(FRowHandleArray &)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581133)

<a id="sym-1581834"></a>

## GetTypedElementCounterKeyName

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 32 · function

```
FName GetTypedElementCounterKeyName()
```

AST · строки 32–43

```
34 Если (std::is_convertible_v<KeyType, const UObject*>)
36   Возвращает std::remove_pointer_t<KeyType>::StaticClass()->GetFName()
38 Иначе
40   Объявляет — static const FName KeyTypeName = TNameOf<KeyType>::GetName();
41   Возвращает KeyTypeName
```

<a id="sym-1581835"></a>

## FTypedElementCounter::FTypedElementCounter

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 54 · prototype

```
FTypedElementCounter::FTypedElementCounter()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1581836"></a>

## FTypedElementCounter::FTypedElementCounter

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 55 · prototype

```
FTypedElementCounter::FTypedElementCounter(UTypedElementRegistry * InRegistry)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581140)

<a id="sym-1581837"></a>

## FTypedElementCounter::FTypedElementCounter

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 57 · prototype

```
FTypedElementCounter::FTypedElementCounter(const FTypedElementCounter &)
```

Явное объявление · строки 57–57

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1581838"></a>

## FTypedElementCounter::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 58 · prototype

```
FTypedElementCounter & FTypedElementCounter::operator =(const FTypedElementCounter &)
```

Явное объявление · строки 58–58

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1581839"></a>

## FTypedElementCounter::FTypedElementCounter

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 60 · prototype

```
FTypedElementCounter::FTypedElementCounter(FTypedElementCounter &&)
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1581840"></a>

## FTypedElementCounter::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 61 · prototype

```
FTypedElementCounter & FTypedElementCounter::operator =(FTypedElementCounter &&)
```

Явное объявление · строки 61–61

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1581841"></a>

## FTypedElementCounter::Initialize

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 66 · prototype

```
void FTypedElementCounter::Initialize(UTypedElementRegistry * InRegistry)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581141)

Комментарий исходника

```
Explicitly initialize this instance, if it was previously default constructed.
```

<a id="sym-1581842"></a>

## FTypedElementCounter::AddElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 71 · prototype

```
void FTypedElementCounter::AddElement(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581142)

Комментарий исходника

```
Update the counter categories to include the given element.
```

<a id="sym-1581843"></a>

## FTypedElementCounter::RemoveElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 76 · prototype

```
void FTypedElementCounter::RemoveElement(const FTypedElementHandle & InElementHandle)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581143)

Комментарий исходника

```
Update the counter categories to remove the given element.
```

<a id="sym-1581844"></a>

## FTypedElementCounter::IncrementCounter

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 83 · function

```
void FTypedElementCounter::IncrementCounter(const FName InCategory,const KeyType & InKey)
```

AST · строки 83–91

```
85 Объявляет — TUniquePtr<ICounterCategory>& CounterCategory = CounterCategories.FindOrAdd(InCategory);
86 Если (!CounterCategory)
88   Записывает в CounterCategory значение MakeUnique<TCounterCategory<KeyType>>()
90 Вызывает CounterCategory->IncrementCounter(InKey)
```

<a id="sym-1581845"></a>

## FTypedElementCounter::DecrementCounter

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 98 · function

```
void FTypedElementCounter::DecrementCounter(const FName InCategory,const KeyType & InKey)
```

AST · строки 98–104

```
100 Если (TUniquePtr<ICounterCategory>* CounterCategory = CounterCategories.Find(InCategory))
102   Вызывает (*CounterCategory)->DecrementCounter(InKey)
```

<a id="sym-1581846"></a>

## FTypedElementCounter::GetCounterValue

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 110 · function

```
FCounterValue FTypedElementCounter::GetCounterValue(const FName InCategory,const KeyType & InKey) const
```

AST · строки 110–117

```
112 Если (const TUniquePtr<ICounterCategory>* CounterCategory = CounterCategories.Find(InCategory))
114   Возвращает (*CounterCategory)->GetCounterValue(InKey)
116 Возвращает 0
```

<a id="sym-1581847"></a>

## FTypedElementCounter::ForEachCounterValue

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 123 · function

```
void FTypedElementCounter::ForEachCounterValue(const FName InCategory,TFunctionRef<bool (const KeyType &,FCounterValue)> InCallback) const
```

AST · строки 123–129

```
125 Если (const TUniquePtr<ICounterCategory>* CounterCategory = CounterCategories.Find(InCategory))
127   Вызывает (*CounterCategory)->ForEachCounterValue<KeyType>(InCallback)
```

<a id="sym-1581848"></a>

## FTypedElementCounter::ClearCounter

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 135 · function

```
void FTypedElementCounter::ClearCounter(const FName InCategory,const KeyType & InKey)
```

AST · строки 135–141

```
137 Если (TUniquePtr<ICounterCategory>* CounterCategory = CounterCategories.Find(InCategory))
139   Вызывает (*CounterCategory)->ClearCounter(InKey)
```

<a id="sym-1581849"></a>

## FTypedElementCounter::ClearCounters

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 146 · prototype

```
void FTypedElementCounter::ClearCounters(const FName InCategory)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581144)

Комментарий исходника

```
Clear the value of the counters for the given category.
```

<a id="sym-1581850"></a>

## FTypedElementCounter::ClearCounters

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 151 · prototype

```
void FTypedElementCounter::ClearCounters()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581145)

Комментарий исходника

```
Clear all counters.
```

<a id="sym-1581851"></a>

## FTypedElementCounter::GetElementTypeCategoryName

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 156 · prototype

```
FName FTypedElementCounter::GetElementTypeCategoryName()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581146)

Комментарий исходника

```
Get the category name used to count element types (by type ID).
```

<a id="sym-1581852"></a>

## FTypedElementCounter::ICounterCategory::~ICounterCategory

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 162 · prototype

```
FTypedElementCounter::ICounterCategory::~ICounterCategory()
```

Явное объявление · строки 162–162

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1581853"></a>

## FTypedElementCounter::ICounterCategory::GetCounterValue

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 165 · function

```
FCounterValue FTypedElementCounter::ICounterCategory::GetCounterValue(const KeyType & InKey) const
```

AST · строки 165–168

```
167 Возвращает GetCounterValueImpl(&InKey, GetTypedElementCounterKeyName<KeyType>())
```

<a id="sym-1581854"></a>

## FTypedElementCounter::ICounterCategory::ForEachCounterValue

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 171 · function

```
void FTypedElementCounter::ICounterCategory::ForEachCounterValue(TFunctionRef<bool (const KeyType &,FCounterValue)> InCallback) const
```

AST · строки 171–174

```
173 Вызывает ForEachCounterValueImpl(&InCallback, GetTypedElementCounterKeyName<KeyType>())
```

<a id="sym-1581855"></a>

## FTypedElementCounter::ICounterCategory::IncrementCounter

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 177 · function

```
void FTypedElementCounter::ICounterCategory::IncrementCounter(const KeyType & InKey)
```

AST · строки 177–180

```
179 Вызывает IncrementCounterImpl(&InKey, GetTypedElementCounterKeyName<KeyType>())
```

<a id="sym-1581856"></a>

## FTypedElementCounter::ICounterCategory::DecrementCounter

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 183 · function

```
void FTypedElementCounter::ICounterCategory::DecrementCounter(const KeyType & InKey)
```

AST · строки 183–186

```
185 Вызывает DecrementCounterImpl(&InKey, GetTypedElementCounterKeyName<KeyType>())
```

<a id="sym-1581857"></a>

## FTypedElementCounter::ICounterCategory::ClearCounter

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 189 · function

```
void FTypedElementCounter::ICounterCategory::ClearCounter(const KeyType & InKey)
```

AST · строки 189–192

```
191 Вызывает ClearCounterImpl(&InKey, GetTypedElementCounterKeyName<KeyType>())
```

<a id="sym-1581858"></a>

## FTypedElementCounter::ICounterCategory::ClearCounters

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 194 · function

```
void FTypedElementCounter::ICounterCategory::ClearCounters()
```

Передаёт управление ClearCountersImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 194–197

```
196 Вызывает ClearCountersImpl()
```

<a id="sym-1581859"></a>

## FTypedElementCounter::ICounterCategory::GetCounterValueImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 200 · prototype

```
FCounterValue FTypedElementCounter::ICounterCategory::GetCounterValueImpl(const void * InKey,const FName InKeyTypeName) const
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1581860"></a>

## FTypedElementCounter::ICounterCategory::ForEachCounterValueImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 201 · prototype

```
void FTypedElementCounter::ICounterCategory::ForEachCounterValueImpl(const void * InCallback,const FName InKeyTypeName) const
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1581861"></a>

## FTypedElementCounter::ICounterCategory::IncrementCounterImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 202 · prototype

```
void FTypedElementCounter::ICounterCategory::IncrementCounterImpl(const void * InKey,const FName InKeyTypeName)
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1581862"></a>

## FTypedElementCounter::ICounterCategory::DecrementCounterImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 203 · prototype

```
void FTypedElementCounter::ICounterCategory::DecrementCounterImpl(const void * InKey,const FName InKeyTypeName)
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1581863"></a>

## FTypedElementCounter::ICounterCategory::ClearCounterImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 204 · prototype

```
void FTypedElementCounter::ICounterCategory::ClearCounterImpl(const void * InKey,const FName InKeyTypeName)
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1581864"></a>

## FTypedElementCounter::ICounterCategory::ClearCountersImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 205 · prototype

```
void FTypedElementCounter::ICounterCategory::ClearCountersImpl()
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1581865"></a>

## FTypedElementCounter::TCounterCategory::TCounterCategory

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 212 · function

```
FTypedElementCounter::TCounterCategory::TCounterCategory()
```

AST · строки 212–215

```
213 Инициализирует — : KeyTypeName(GetTypedElementCounterKeyName<KeyType>())
214 Пустое тело функции.
```

<a id="sym-1581866"></a>

## FTypedElementCounter::TCounterCategory::GetCounterValueImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 218 · function

```
FCounterValue FTypedElementCounter::TCounterCategory::GetCounterValueImpl(const void * InKey,const FName InKeyTypeName) const
```

AST · строки 218–224

```
220 Вызывает checkf(KeyTypeName == InKeyTypeName, TEXT("Invalid counter access! Counter is keyed against '%s' but '%s' was given."), *KeyTypeName.ToString(), *InKeyTypeName.ToString())
222 Объявляет — const KeyType* KeyPtr = static_cast<const KeyType*>(InKey);
223 Возвращает Counters.FindRef(*KeyPtr)
```

<a id="sym-1581867"></a>

## FTypedElementCounter::TCounterCategory::ForEachCounterValueImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 226 · function

```
void FTypedElementCounter::TCounterCategory::ForEachCounterValueImpl(const void * InCallback,const FName InKeyTypeName) const
```

AST · строки 226–238

```
228 Вызывает checkf(KeyTypeName == InKeyTypeName, TEXT("Invalid counter access! Counter is keyed against '%s' but '%s' was given."), *KeyTypeName.ToString(), *InKeyTypeName.ToString())
230 Объявляет — const TFunctionRef<bool(const KeyType&, FCounterValue)>* CallbackPtr = static_cast<const TFunctionRef<bool(const KeyType&, FCounterValue)>*>(InCallback);
231 Перебор — for (const TTuple<KeyType, FCounterValue>& CounterValuePair : Counters)
233   Если (!(*CallbackPtr)(CounterValuePair.Key, CounterValuePair.Value))
235     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1581868"></a>

## FTypedElementCounter::TCounterCategory::IncrementCounterImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 240 · function

```
void FTypedElementCounter::TCounterCategory::IncrementCounterImpl(const void * InKey,const FName InKeyTypeName)
```

AST · строки 240–247

```
242 Вызывает checkf(KeyTypeName == InKeyTypeName, TEXT("Invalid counter access! Counter is keyed against '%s' but '%s' was given."), *KeyTypeName.ToString(), *InKeyTypeName.ToString())
244 Объявляет — const KeyType* KeyPtr = static_cast<const KeyType*>(InKey);
245 Объявляет — FCounterValue& CounterValue = Counters.FindOrAdd(*KeyPtr);
246 Операция — ++CounterValue
```

<a id="sym-1581869"></a>

## FTypedElementCounter::TCounterCategory::DecrementCounterImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 249 · function

```
void FTypedElementCounter::TCounterCategory::DecrementCounterImpl(const void * InKey,const FName InKeyTypeName)
```

AST · строки 249–262

```
251 Вызывает checkf(KeyTypeName == InKeyTypeName, TEXT("Invalid counter access! Counter is keyed against '%s' but '%s' was given."), *KeyTypeName.ToString(), *InKeyTypeName.ToString())
253 Объявляет — const KeyType* KeyPtr = static_cast<const KeyType*>(InKey);
254 Если (FCounterValue* CounterValue = Counters.Find(*KeyPtr))
256   Вызывает checkf(*CounterValue > 0, TEXT("Counter value unflow!"))
257   Если (--(*CounterValue) == 0)
259     Вызывает Counters.Remove(*KeyPtr)
```

<a id="sym-1581870"></a>

## FTypedElementCounter::TCounterCategory::ClearCounterImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 264 · function

```
void FTypedElementCounter::TCounterCategory::ClearCounterImpl(const void * InKey,const FName InKeyTypeName)
```

AST · строки 264–270

```
266 Вызывает checkf(KeyTypeName == InKeyTypeName, TEXT("Invalid counter access! Counter is keyed against '%s' but '%s' was given."), *KeyTypeName.ToString(), *InKeyTypeName.ToString())
268 Объявляет — const KeyType* KeyPtr = static_cast<const KeyType*>(InKey);
269 Вызывает Counters.Remove(*KeyPtr)
```

<a id="sym-1581871"></a>

## FTypedElementCounter::TCounterCategory::ClearCountersImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 272 · function

```
void FTypedElementCounter::TCounterCategory::ClearCountersImpl()
```

Передаёт управление Counters.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 272–275

```
274 Вызывает Counters.Empty()
```

<a id="sym-1581872"></a>

## ITypedElementCounterInterface::IncrementCountersForElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 307 · function

```
void ITypedElementCounterInterface::IncrementCountersForElement(const FTypedElementHandle & InElementHandle,FTypedElementCounter & InOutCounter)
```

AST · строки 307–307

```
307 Пустое тело функции.
```

<a id="sym-1581873"></a>

## ITypedElementCounterInterface::DecrementCountersForElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 312 · function

```
void ITypedElementCounterInterface::DecrementCountersForElement(const FTypedElementHandle & InElementHandle,FTypedElementCounter & InOutCounter)
```

AST · строки 312–312

```
312 Пустое тело функции.
```

<a id="sym-1581874"></a>

## TTypedElement::IncrementCountersForElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 318 · function

```
void TTypedElement::IncrementCountersForElement(FTypedElementCounter & InOutCounter) const
```

Передаёт управление InterfacePtr->IncrementCountersForElement с аргументами *this, InOutCounter. Сам вызов записан как отдельная инструкция.

AST · строки 318–318

```
318 Вызывает InterfacePtr->IncrementCountersForElement(*this, InOutCounter)
```

<a id="sym-1581875"></a>

## TTypedElement::DecrementCountersForElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementCounter.h, строка 319 · function

```
void TTypedElement::DecrementCountersForElement(FTypedElementCounter & InOutCounter) const
```

Передаёт управление InterfacePtr->DecrementCountersForElement с аргументами *this, InOutCounter. Сам вызов записан как отдельная инструкция.

AST · строки 319–319

```
319 Вызывает InterfacePtr->DecrementCountersForElement(*this, InOutCounter)
```

<a id="sym-1581876"></a>

## GetTypedElementDebugId

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 35 · function

```
FString GetTypedElementDebugId(const ElementDataType & InElementData)
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает FString()
```

<a id="sym-1581877"></a>

## FTypedElementReference::FTypedElementReference

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 47 · function

```
FTypedElementReference::FTypedElementReference()
```

AST · строки 47–50

```
49 Записывает в CallstackDepth значение FPlatformStackWalk::CaptureStackBackTrace(Callstack, UE_ARRAY_COUNT(Callstack))
```

<a id="sym-1581878"></a>

## FTypedElementReference::FTypedElementReference

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 52 · prototype

```
FTypedElementReference::FTypedElementReference(const FTypedElementReference &)
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1581879"></a>

## FTypedElementReference::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 53 · prototype

```
FTypedElementReference & FTypedElementReference::operator =(const FTypedElementReference &)
```

Явное объявление · строки 53–53

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1581880"></a>

## FTypedElementReference::FTypedElementReference

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 55 · prototype

```
FTypedElementReference::FTypedElementReference(FTypedElementReference &&)
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1581881"></a>

## FTypedElementReference::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 56 · prototype

```
FTypedElementReference & FTypedElementReference::operator =(FTypedElementReference &&)
```

Явное объявление · строки 56–56

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1581882"></a>

## FTypedElementReference::LogReference

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 58 · function

```
void FTypedElementReference::LogReference() const
```

AST · строки 58–67

```
60 Объявляет — ANSICHAR CallstackText[4096];
61 Цикл — for (uint32 CallstackIndex = TypedHandleRefTrackingSkipCount; CallstackIndex < CallstackDepth; ++CallstackIndex)
63   Записывает в CallstackText[0] значение 0
64   Вызывает FPlatformStackWalk::ProgramCounterToHumanReadableString(CallstackIndex - TypedHandleRefTrackingSkipCount, Callstack[CallstackIndex], CallstackText, UE_ARRAY_COUNT(CallstackText))
65   Вызывает UE_LOGF(LogCore, Error, "%ls", ANSI_TO_TCHAR(CallstackText))
```

<a id="sym-1581883"></a>

## FTypedElementReferences::Create

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 80 · function

```
TUniquePtr<FTypedElementReferences> FTypedElementReferences::Create()
```

AST · строки 80–85

```
82 Возвращает ReferenceTrackingEnabled() ? MakeUnique<FTypedElementReferences>() : nullptr
```

<a id="sym-1581884"></a>

## FTypedElementReferences::Reset

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 87 · function

```
void FTypedElementReferences::Reset()
```

AST · строки 87–92

```
89 Объявляет — FScopeLock ReferencesLock(&ReferencesCS);
90 Вызывает References.Reset()
91 Вызывает DestructionRequestCallstack.Reset()
```

<a id="sym-1581885"></a>

## FTypedElementReferences::AddRef

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 94 · function

```
FTypedElementReferenceId FTypedElementReferences::AddRef()
```

AST · строки 94–98

```
96 Объявляет — FScopeLock ReferencesLock(&ReferencesCS);
97 Возвращает References.Add(FTypedElementReference())
```

<a id="sym-1581886"></a>

## FTypedElementReferences::ReleaseRef

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 100 · function

```
void FTypedElementReferences::ReleaseRef(const FTypedElementReferenceId InReferenceId)
```

AST · строки 100–107

```
102 Если (InReferenceId != INDEX_NONE)
104   Объявляет — FScopeLock ReferencesLock(&ReferencesCS);
105   Вызывает References.RemoveAt(InReferenceId)
```

<a id="sym-1581887"></a>

## FTypedElementReferences::LogReferences

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 109 · function

```
void FTypedElementReferences::LogReferences() const
```

AST · строки 109–126

```
111 Объявляет — FScopeLock ReferencesLock(&ReferencesCS);
112 Вызывает UE_LOGF(LogCore, Error, "===============================================")
113 Вызывает UE_LOGF(LogCore, Error, "External Element References:")
114 Перебор — for (const FTypedElementReference& Reference : References)
116   Вызывает UE_LOGF(LogCore, Error, "-----------------------------------------------")
117   Вызывает Reference.LogReference()
119 Вызывает UE_LOGF(LogCore, Error, "===============================================")
120 Если (DestructionRequestCallstack)
122   Вызывает UE_LOGF(LogCore, Error, "Destruction requested by:")
123   Вызывает DestructionRequestCallstack->LogReference()
124   Вызывает UE_LOGF(LogCore, Error, "===============================================")
```

<a id="sym-1581888"></a>

## FTypedElementReferences::StoreDestructionRequestCallstack

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 128 · function

```
void FTypedElementReferences::StoreDestructionRequestCallstack()
```

AST · строки 128–142

```
130 Объявляет — FScopeLock ReferencesLock(&ReferencesCS);
131 Ветка препроцессора — #if DO_CHECK
132   Если (DestructionRequestCallstack)
134     Вызывает UE_LOGF(LogCore, Error, "===============================================")
135     Вызывает UE_LOGF(LogCore, Error, "Destruction requested by:")
136     Вызывает DestructionRequestCallstack->LogReference()
137     Вызывает UE_LOGF(LogCore, Error, "===============================================")
138     Вызывает UE_LOGF(LogCore, Fatal, "Element has already had its destruction callstack set! (see above)")
141 Записывает в DestructionRequestCallstack значение MakeUnique<FTypedElementReference>()
```

<a id="sym-1581889"></a>

## FTypedElementReferences::ReferenceTrackingEnabled

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 145 · prototype

```
bool FTypedElementReferences::ReferenceTrackingEnabled()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581355)

<a id="sym-1581890"></a>

## FTypedElementInternalData::FTypedElementInternalData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 159 · prototype

```
FTypedElementInternalData::FTypedElementInternalData()
```

Явное объявление · строки 159–159

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1581891"></a>

## FTypedElementInternalData::FTypedElementInternalData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 161 · prototype

```
FTypedElementInternalData::FTypedElementInternalData(const FTypedElementInternalData &)
```

Явное объявление · строки 161–161

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1581892"></a>

## FTypedElementInternalData::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 162 · prototype

```
FTypedElementInternalData & FTypedElementInternalData::operator =(const FTypedElementInternalData &)
```

Явное объявление · строки 162–162

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1581893"></a>

## FTypedElementInternalData::FTypedElementInternalData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 164 · prototype

```
FTypedElementInternalData::FTypedElementInternalData(FTypedElementInternalData && InOther)
```

Явное объявление · строки 164–164

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1581894"></a>

## FTypedElementInternalData::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 165 · prototype

```
FTypedElementInternalData & FTypedElementInternalData::operator =(FTypedElementInternalData &&)
```

Явное объявление · строки 165–165

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1581895"></a>

## FTypedElementInternalData::~FTypedElementInternalData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 167 · function

```
FTypedElementInternalData::~FTypedElementInternalData()
```

Передаёт управление Id.Private_DestroyNoRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 167–170

```
169 Вызывает Id.Private_DestroyNoRef()
```

<a id="sym-1581896"></a>

## FTypedElementInternalData::Initialize

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 172 · function

```
void FTypedElementInternalData::Initialize(const FTypedHandleTypeId InTypeId,const FTypedHandleElementId InElementId)
```

AST · строки 172–184

```
174 Вызывает checkSlow(!Id.IsSet())
175 Вызывает Id.Private_InitializeNoRef(InTypeId, InElementId)
176 Ветка препроцессора — #if UE_TYPED_ELEMENT_HAS_REFTRACKING
177   Если (!References)
181     Записывает в References значение FTypedElementReferences::Create()
```

<a id="sym-1581897"></a>

## FTypedElementInternalData::Reset

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 186 · function

```
void FTypedElementInternalData::Reset()
```

AST с фрагментами · строки 186–210

```
188 Вызывает Id.Private_DestroyNoRef()
189 Ветка препроцессора — #if UE_TYPED_ELEMENT_HAS_REFCOUNTING
190   Объявляет — FTypedElementRefCount OldRefCount = 0;
191   Операция — UE_AUTORTFM_OPEN { OldRefCount = FPlatformAtomics::InterlockedExchange(&RefCount, 0); }
195   Вложенное определение — UE_AUTORTFM_ONABORT(this, OldRefCount)
202   Операция — ;
204 Ветка препроцессора — #if UE_TYPED_ELEMENT_HAS_REFTRACKING
205   Если (References)
207     Вызывает References->Reset()
```

<a id="sym-1581898"></a>

## FTypedElementInternalData::GetId

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 212 · function

```
const FTypedElementId & FTypedElementInternalData::GetId() const
```

Границы Ctags · строки 212–215

```
214 Возвращает Id
```

<a id="sym-1581899"></a>

## FTypedElementInternalData::AddRef

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 217 · function

```
FTypedElementReferenceId FTypedElementInternalData::AddRef(const bool bCanTrackReference) const
```

AST с фрагментами · строки 217–239

```
219 Объявляет — FTypedElementReferenceId ReferenceId = INDEX_NONE;
220 Ветка препроцессора — #if UE_TYPED_ELEMENT_HAS_REFCOUNTING
221   Вызывает checkSlow(RefCount < TNumericLimits<FTypedElementRefCount>::Max())
222   Операция — UE_AUTORTFM_OPEN { FPlatformAtomics::InterlockedIncrement(&RefCount); }
226   Вложенное определение — UE_AUTORTFM_ONABORT(this)
230   Операция — ;
232 Ветка препроцессора — #if UE_TYPED_ELEMENT_HAS_REFTRACKING
233   Если (bCanTrackReference && References)
235     Записывает в ReferenceId значение References->AddRef()
238 Возвращает ReferenceId
```

<a id="sym-1581900"></a>

## FTypedElementInternalData::ReleaseRef

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 241 · function

```
void FTypedElementInternalData::ReleaseRef(const FTypedElementReferenceId InReferenceId) const
```

AST · строки 241–257

```
243 Ветка препроцессора — #if UE_TYPED_ELEMENT_HAS_REFCOUNTING
244   Вызывает checkSlow(RefCount > 0)
245   Вложенное определение — UE_AUTORTFM_ONCOMMIT(this)
249   Операция — ;
251 Ветка препроцессора — #if UE_TYPED_ELEMENT_HAS_REFTRACKING
252   Если (References)
254     Вызывает References->ReleaseRef(InReferenceId)
```

<a id="sym-1581901"></a>

## FTypedElementInternalData::GetRefCount

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 260 · function

```
UE_AUTORTFM_ALWAYS_OPEN FTypedElementRefCount FTypedElementInternalData::GetRefCount() const
```

AST · строки 260–267

```
262 Ветка препроцессора — #if UE_TYPED_ELEMENT_HAS_REFCOUNTING
263   Возвращает FPlatformAtomics::AtomicRead(&RefCount)
264   Ветка препроцессора — #else // UE_TYPED_ELEMENT_HAS_REFCOUNTING
265     Возвращает 0
```

<a id="sym-1581902"></a>

## FTypedElementInternalData::StoreDestructionRequestCallstack

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 269 · function

```
void FTypedElementInternalData::StoreDestructionRequestCallstack() const
```

AST · строки 269–277

```
271 Ветка препроцессора — #if UE_TYPED_ELEMENT_HAS_REFTRACKING
272   Если (References)
274     Вызывает References->StoreDestructionRequestCallstack()
```

<a id="sym-1581903"></a>

## FTypedElementInternalData::LogExternalReferencesOnDestruction

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 279 · function

```
void FTypedElementInternalData::LogExternalReferencesOnDestruction() const
```

AST · строки 279–301

```
281 Ветка препроцессора — #if DO_CHECK
282   Объявляет — const FTypedElementRefCount LocalRefCount = GetRefCount();
283   Если (LocalRefCount > 1)
285     Ветка препроцессора — #if UE_TYPED_ELEMENT_HAS_REFTRACKING
286       Вызывает UE_LOGF(LogCore, Warning, "Element '%ls' is still externally referenced when being destroyed. Ref-count: %d;", *GetDebugId(), LocalRefCount)
287       Если (References)
289         Вызывает References->LogReferences()
291       Иначе
293         Вызывает UE_LOGF(LogCore, Warning, "Enable CVar 'TypedElements.EnableReferenceTracking' for Element reference tracking.")
295       Ветка препроцессора — #else // UE_TYPED_ELEMENT_HAS_REFTRACKING
296         Вызывает UE_LOGF(LogCore, Warning, "Element '%ls' is still externally referenced when being destroyed. Ref-count: %d", *GetDebugId(), LocalRefCount)
297         Вызывает UE_LOGF(LogCore, Warning, "UE_TYPED_ELEMENT_HAS_REFTRACKING is disabled. Enable it, recompile and enable CVar 'TypedElements.EnableReferenceTracking' for reference tracking.")
```

<a id="sym-1581904"></a>

## FTypedElementInternalData::GetUntypedData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 303 · function

```
const void * FTypedElementInternalData::GetUntypedData() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 303–306

```
305 Возвращает nullptr
```

<a id="sym-1581905"></a>

## FTypedElementInternalData::GetDebugId

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 308 · function

```
FString FTypedElementInternalData::GetDebugId() const
```

AST · строки 308–311

```
310 Возвращает FString::Printf(TEXT("ID: %d"), Id.GetElementId())
```

<a id="sym-1581906"></a>

## TTypedElementInternalData::Reset

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 330 · function

```
void TTypedElementInternalData::Reset()
```

AST · строки 330–334

```
332 Вызывает FTypedElementInternalData::Reset()
333 Записывает в Data значение ElementDataType()
```

<a id="sym-1581907"></a>

## TTypedElementInternalData::GetData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 336 · function

```
const ElementDataType & TTypedElementInternalData::GetData() const
```

Границы Ctags · строки 336–339

```
338 Возвращает Data
```

<a id="sym-1581908"></a>

## TTypedElementInternalData::GetMutableData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 341 · function

```
ElementDataType & TTypedElementInternalData::GetMutableData()
```

Границы Ctags · строки 341–344

```
343 Возвращает Data
```

<a id="sym-1581909"></a>

## TTypedElementInternalData::GetUntypedData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 346 · function

```
const void * TTypedElementInternalData::GetUntypedData() const
```

Применяет унарный оператор & к Data и возвращает результат.

AST · строки 346–349

```
348 Возвращает &Data
```

<a id="sym-1581910"></a>

## TTypedElementInternalData::GetDebugId

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 351 · function

```
FString TTypedElementInternalData::GetDebugId() const
```

AST · строки 351–357

```
353 Объявляет — const FString ElementDebugId = GetTypedElementDebugId(Data);
354 Возвращает ElementDebugId.IsEmpty() ? FTypedElementInternalData::GetDebugId() : FString::Printf(TEXT("%s - %s"), *ElementDebugId, *FTypedElementInternalData::GetDebugId())
```

<a id="sym-1581911"></a>

## FScriptTypedElementInternalDataPtr::FScriptTypedElementInternalDataPtr

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 378 · prototype

```
FScriptTypedElementInternalDataPtr::FScriptTypedElementInternalDataPtr()
```

Явное объявление · строки 378–378

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1581912"></a>

## FScriptTypedElementInternalDataPtr::~FScriptTypedElementInternalDataPtr

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 380 · function

```
FScriptTypedElementInternalDataPtr::~FScriptTypedElementInternalDataPtr()
```

Передаёт управление DecrementCount без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 380–383

```
382 Вызывает DecrementCount()
```

<a id="sym-1581913"></a>

## FScriptTypedElementInternalDataPtr::FScriptTypedElementInternalDataPtr

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 385 · function

```
FScriptTypedElementInternalDataPtr::FScriptTypedElementInternalDataPtr(const FScriptTypedElementInternalDataPtr & Other)
```

AST · строки 385–389

```
386 Инициализирует — : ControlBlock(Other.ControlBlock)
388 Вызывает IncrementCount()
```

<a id="sym-1581914"></a>

## FScriptTypedElementInternalDataPtr::FScriptTypedElementInternalDataPtr

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 391 · function

```
FScriptTypedElementInternalDataPtr::FScriptTypedElementInternalDataPtr(FScriptTypedElementInternalDataPtr && Other)
```

AST · строки 391–395

```
392 Инициализирует — : ControlBlock(Other.ControlBlock)
394 Записывает в Other.ControlBlock значение nullptr
```

<a id="sym-1581915"></a>

## FScriptTypedElementInternalDataPtr::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 397 · function

```
FScriptTypedElementInternalDataPtr & FScriptTypedElementInternalDataPtr::operator =(const FScriptTypedElementInternalDataPtr & Other)
```

Границы Ctags · строки 397–402

```
399 Записывает в ControlBlock значение Other.ControlBlock
400 Вызывает IncrementCount()
401 Возвращает *this
```

<a id="sym-1581916"></a>

## FScriptTypedElementInternalDataPtr::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 404 · function

```
FScriptTypedElementInternalDataPtr & FScriptTypedElementInternalDataPtr::operator =(FScriptTypedElementInternalDataPtr && Other)
```

Границы Ctags · строки 404–409

```
406 Записывает в ControlBlock значение Other.ControlBlock
407 Записывает в Other.ControlBlock значение nullptr
408 Возвращает *this
```

<a id="sym-1581917"></a>

## FScriptTypedElementInternalDataPtr::operator ==

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 411 · function

```
bool FScriptTypedElementInternalDataPtr::operator ==(const FScriptTypedElementInternalDataPtr & Other) const
```

Результат определяет оператор == для левого операнда ControlBlock и правого операнда Other.ControlBlock.

AST · строки 411–414

```
413 Возвращает ControlBlock == Other.ControlBlock
```

<a id="sym-1581918"></a>

## FScriptTypedElementInternalDataPtr::operator !=

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 416 · function

```
bool FScriptTypedElementInternalDataPtr::operator !=(const FScriptTypedElementInternalDataPtr & Other) const
```

AST · строки 416–419

```
418 Возвращает !(*this == Other)
```

<a id="sym-1581919"></a>

## FScriptTypedElementInternalDataPtr::IsSet

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 421 · function

```
bool FScriptTypedElementInternalDataPtr::IsSet() const
```

AST · строки 421–424

```
423 Возвращает ControlBlock && ControlBlock->Data
```

<a id="sym-1581920"></a>

## FScriptTypedElementInternalDataPtr::Release

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 426 · function

```
void FScriptTypedElementInternalDataPtr::Release()
```

AST · строки 426–430

```
428 Вызывает DecrementCount()
429 Записывает в ControlBlock значение nullptr
```

<a id="sym-1581921"></a>

## FScriptTypedElementInternalDataPtr::GetId

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 432 · function

```
const FTypedElementId & FScriptTypedElementInternalDataPtr::GetId() const
```

Границы Ctags · строки 432–443

```
434 Если (ControlBlock)
436   Если (ControlBlock->Data)
438     Возвращает ControlBlock->Data->GetId()
442 Возвращает FTypedElementId::Unset
```

<a id="sym-1581922"></a>

## FScriptTypedElementInternalDataPtr::GetInternalData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 445 · function

```
FTypedElementInternalData * FScriptTypedElementInternalDataPtr::GetInternalData() const
```

AST · строки 445–456

```
447 Если (ControlBlock)
449   Если (ControlBlock->Data)
451     Возвращает ControlBlock->Data
455 Возвращает nullptr
```

<a id="sym-1581923"></a>

## FScriptTypedElementInternalDataPtr::IncrementCount

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 459 · function

```
void FScriptTypedElementInternalDataPtr::IncrementCount()
```

AST · строки 459–465

```
461 Если (ControlBlock)
463   Операция — ++ControlBlock->WeakRefCount
```

<a id="sym-1581924"></a>

## FScriptTypedElementInternalDataPtr::DecrementCount

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 467 · function

```
void FScriptTypedElementInternalDataPtr::DecrementCount()
```

AST · строки 467–478

```
469 Если (ControlBlock)
471   Операция — --ControlBlock->WeakRefCount
472   Если (ControlBlock->WeakRefCount == 0)
474     Операция — delete ControlBlock
475     Записывает в ControlBlock значение nullptr
```

<a id="sym-1581925"></a>

## FScriptTypedElementInternalDataPtr::FScriptTypedElementInternalDataPtr

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 480 · function

```
FScriptTypedElementInternalDataPtr::FScriptTypedElementInternalDataPtr(FTypedElementInternalData & InternalData)
```

AST · строки 480–484

```
481 Инициализирует — : ControlBlock(new FScriptTypedElementInternalDataControlBlock(InternalData))
483 Вызывает IncrementCount()
```

<a id="sym-1581926"></a>

## FScriptTypedElementInternalDataPtr::FScriptTypedElementInternalDataControlBlock::FScriptTypedElementInternalDataControlBlock

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 491 · function

```
FScriptTypedElementInternalDataPtr::FScriptTypedElementInternalDataControlBlock::FScriptTypedElementInternalDataControlBlock(FTypedElementInternalData & InData)
```

AST · строки 491–494

```
492 Инициализирует — : Data(&InData)
493 Пустое тело функции.
```

<a id="sym-1581927"></a>

## FScriptTypedElementInternalDataPtr::FScriptTypedElementInternalDataControlBlock::FScriptTypedElementInternalDataControlBlock

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 496 · prototype

```
FScriptTypedElementInternalDataPtr::FScriptTypedElementInternalDataControlBlock::FScriptTypedElementInternalDataControlBlock()
```

Явное объявление · строки 496–496

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1581928"></a>

## FScriptTypedElementInternalDataPtr::FScriptTypedElementInternalDataControlBlock::FScriptTypedElementInternalDataControlBlock

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 499 · prototype

```
FScriptTypedElementInternalDataPtr::FScriptTypedElementInternalDataControlBlock::FScriptTypedElementInternalDataControlBlock(const FScriptTypedElementInternalDataControlBlock &)
```

Явное объявление · строки 499–499

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1581929"></a>

## FScriptTypedElementInternalDataPtr::FScriptTypedElementInternalDataControlBlock::FScriptTypedElementInternalDataControlBlock

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 500 · prototype

```
FScriptTypedElementInternalDataPtr::FScriptTypedElementInternalDataControlBlock::FScriptTypedElementInternalDataControlBlock(FScriptTypedElementInternalDataControlBlock &&)
```

Явное объявление · строки 500–500

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1581930"></a>

## FScriptTypedElementInternalDataPtr::FScriptTypedElementInternalDataControlBlock::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 501 · prototype

```
FScriptTypedElementInternalDataControlBlock & FScriptTypedElementInternalDataPtr::FScriptTypedElementInternalDataControlBlock::operator =(const FScriptTypedElementInternalDataControlBlock &)
```

Явное объявление · строки 501–501

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1581931"></a>

## FScriptTypedElementInternalDataPtr::FScriptTypedElementInternalDataControlBlock::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 502 · prototype

```
FScriptTypedElementInternalDataControlBlock & FScriptTypedElementInternalDataPtr::FScriptTypedElementInternalDataControlBlock::operator =(FScriptTypedElementInternalDataControlBlock &&)
```

Явное объявление · строки 502–502

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1581932"></a>

## FScriptTypedElementInternalDataOwner::FScriptTypedElementInternalDataOwner

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 516 · function

```
FScriptTypedElementInternalDataOwner::FScriptTypedElementInternalDataOwner(FTypedElementInternalData & InInternalData)
```

AST · строки 516–521

```
517 Инициализирует — : FScriptTypedElementInternalDataPtr(InInternalData)
519 Записывает в ControlBlock значение new FScriptTypedElementInternalDataControlBlock(InInternalData)
520 Вызывает IncrementCount()
```

<a id="sym-1581933"></a>

## FScriptTypedElementInternalDataOwner::~FScriptTypedElementInternalDataOwner

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 524 · function

```
FScriptTypedElementInternalDataOwner::~FScriptTypedElementInternalDataOwner()
```

AST · строки 524–529

```
526 Записывает в ControlBlock->Data значение nullptr
527 Вызывает DecrementCount()
528 Записывает в ControlBlock значение nullptr
```

<a id="sym-1581934"></a>

## TTypedElementInternalDataStore::AddDataForElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 542 · function

```
TTypedElementInternalData<ElementDataType> & TTypedElementInternalDataStore::AddDataForElement(const FTypedHandleTypeId InTypeId,FTypedHandleElementId & InOutElementId)
```

Границы Ctags · строки 542–555

```
544 Объявляет — UE::TWriteScopeLock InternalDataLock(InternalDataRW);
546 Вызывает checkSlow(InOutElementId < 0)
548 Записывает в InOutElementId значение InternalDataFreeIndices.Num() > 0 ? InternalDataFreeIndices.Pop(EAllowShrinking::No) : InternalDataArray.Add()
552 Объявляет — TTypedElementInternalData<ElementDataType>& InternalData = InternalDataArray[InOutElementId];
553 Вызывает InternalData.Initialize(InTypeId, InOutElementId)
554 Возвращает InternalData
```

<a id="sym-1581935"></a>

## TTypedElementInternalDataStore::GetInternalDataForScriptHandle

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 557 · function

```
FScriptTypedElementInternalDataPtr TTypedElementInternalDataStore::GetInternalDataForScriptHandle(const FTypedHandleElementId InElementId)
```

AST · строки 557–569

```
560 Объявляет — uint32 Hash = GetTypeHash(InElementId);
561 Если (FScriptTypedElementInternalDataOwner* ScriptElementInternalData = ScriptInternalDataMap.FindByHash(Hash, InElementId))
563   Возвращает *ScriptElementInternalData
566 Объявляет — UE::TReadScopeLock InternalDataLock(InternalDataRW);
567 Вызывает checkSlow(InternalDataArray.IsValidIndex(InElementId))
568 Возвращает ScriptInternalDataMap.EmplaceByHash(Hash,InElementId, InternalDataArray[InElementId])
```

<a id="sym-1581936"></a>

## TTypedElementInternalDataStore::DisableScriptHandlesForElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 571 · function

```
void TTypedElementInternalDataStore::DisableScriptHandlesForElement(const FTypedHandleElementId InElementId)
```

Передаёт управление ScriptInternalDataMap.Remove с аргументами InElementId. Сам вызов записан как отдельная инструкция.

AST · строки 571–575

```
574 Вызывает ScriptInternalDataMap.Remove(InElementId)
```

<a id="sym-1581937"></a>

## TTypedElementInternalDataStore::RemoveDataForElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 577 · function

```
void TTypedElementInternalDataStore::RemoveDataForElement(const FTypedHandleElementId InElementId,const FTypedElementInternalData * InExpectedDataPtr)
```

AST · строки 577–588

```
579 Объявляет — UE::TWriteScopeLock InternalDataLock(InternalDataRW);
581 Вызывает checkSlow(InternalDataArray.IsValidIndex(InElementId))
583 Объявляет — TTypedElementInternalData<ElementDataType>& InternalData = InternalDataArray[InElementId];
584 Вызывает checkf(InExpectedDataPtr == &InternalData, TEXT("Internal data pointer did not match the expected value! Does this handle belong to a different element registry?"))
585 Вызывает InternalData.LogExternalReferencesOnDestruction()
586 Вызывает InternalData.Reset()
587 Вызывает InternalDataFreeIndices.Add(InElementId)
```

<a id="sym-1581938"></a>

## TTypedElementInternalDataStore::GetDataForElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 590 · function

```
const TTypedElementInternalData<ElementDataType> & TTypedElementInternalDataStore::GetDataForElement(const FTypedHandleElementId InElementId) const
```

Границы Ctags · строки 590–596

```
592 Объявляет — UE::TReadScopeLock InternalDataLock(InternalDataRW);
594 Вызывает checkSlow(InternalDataArray.IsValidIndex(InElementId))
595 Возвращает InternalDataArray[InElementId]
```

<a id="sym-1581939"></a>

## TTypedElementInternalDataStore::SetStaticDataTypeId

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 598 · function

```
void TTypedElementInternalDataStore::SetStaticDataTypeId(const FTypedHandleTypeId InTypeId)
```

AST · строки 598–602

```
600 Вызывает checkSlow(ElementDataType::Private_RegisteredTypeId == 0)
601 Записывает в ElementDataType::Private_RegisteredTypeId значение InTypeId
```

<a id="sym-1581940"></a>

## TTypedElementInternalDataStore::StaticDataTypeId

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 604 · function

```
FTypedHandleTypeId TTypedElementInternalDataStore::StaticDataTypeId()
```

Возвращает результат ElementDataType::StaticTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 604–607

```
606 Возвращает ElementDataType::StaticTypeId()
```

<a id="sym-1581941"></a>

## TTypedElementInternalDataStore::StaticDataTypeName

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 609 · function

```
FName TTypedElementInternalDataStore::StaticDataTypeName()
```

Возвращает результат ElementDataType::StaticTypeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 609–612

```
611 Возвращает ElementDataType::StaticTypeName()
```

<a id="sym-1581942"></a>

## TTypedElementInternalDataStore::AddDataForElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 631 · function

```
TTypedElementInternalData<void> & TTypedElementInternalDataStore::AddDataForElement(const FTypedHandleTypeId InTypeId,FTypedHandleElementId & InOutElementId)
```

Границы Ctags · строки 631–647

```
633 Объявляет — UE::TWriteScopeLock InternalDataLock(InternalDataRW);
635 Вызывает checkSlow(InOutElementId >= 0)
636 Вызывает checkSlow(!ElementIdToArrayIndex.Contains(InOutElementId))
638 Объявляет — const int32 InternalDataArrayIndex = InternalDataFreeIndices.Num() > 0 ? InternalDataFreeIndices.Pop(EAllowShrinking::No) : InternalDataArray.Add();
642 Вызывает ElementIdToArrayIndex.Add(InOutElementId, InternalDataArrayIndex)
644 Объявляет — TTypedElementInternalData<void>& InternalData = InternalDataArray[InternalDataArrayIndex];
645 Вызывает InternalData.Initialize(InTypeId, InOutElementId)
646 Возвращает InternalData
```

<a id="sym-1581943"></a>

## TTypedElementInternalDataStore::GetInternalDataForScriptHandle

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 649 · function

```
FScriptTypedElementInternalDataPtr TTypedElementInternalDataStore::GetInternalDataForScriptHandle(const FTypedHandleElementId InElementId)
```

AST · строки 649–661

```
652 Объявляет — uint32 Hash = GetTypeHash(InElementId);
653 Если (FScriptTypedElementInternalDataOwner* ScriptElementInternalData = ScriptInternalDataMap.FindByHash(Hash, InElementId))
655   Возвращает *ScriptElementInternalData
658 Объявляет — UE::TReadScopeLock InternalDataLock(InternalDataRW);
659 Объявляет — const int32 Index = ElementIdToArrayIndex.FindChecked(InElementId);
660 Возвращает ScriptInternalDataMap.EmplaceByHash(Hash, InElementId, InternalDataArray[Index])
```

<a id="sym-1581944"></a>

## TTypedElementInternalDataStore::DisableScriptHandlesForElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 663 · function

```
void TTypedElementInternalDataStore::DisableScriptHandlesForElement(const FTypedHandleElementId InElementId)
```

Передаёт управление ScriptInternalDataMap.Remove с аргументами InElementId. Сам вызов записан как отдельная инструкция.

AST · строки 663–667

```
666 Вызывает ScriptInternalDataMap.Remove(InElementId)
```

<a id="sym-1581945"></a>

## TTypedElementInternalDataStore::RemoveDataForElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 669 · function

```
void TTypedElementInternalDataStore::RemoveDataForElement(const FTypedHandleElementId InElementId,const FTypedElementInternalData * InExpectedDataPtr)
```

AST · строки 669–683

```
671 Объявляет — UE::TWriteScopeLock InternalDataLock(InternalDataRW);
673 Объявляет — int32 InternalDataArrayIndex = INDEX_NONE;
674 Вызывает ElementIdToArrayIndex.RemoveAndCopyValue(InElementId, InternalDataArrayIndex)
676 Вызывает checkSlow(InternalDataArray.IsValidIndex(InternalDataArrayIndex))
678 Объявляет — TTypedElementInternalData<void>& InternalData = InternalDataArray[InternalDataArrayIndex];
679 Вызывает checkf(InExpectedDataPtr == &InternalData, TEXT("Internal data pointer did not match the expected value! Does this handle belong to a different element registry?"))
680 Вызывает InternalData.LogExternalReferencesOnDestruction()
681 Вызывает InternalData.Reset()
682 Вызывает InternalDataFreeIndices.Add(InternalDataArrayIndex)
```

<a id="sym-1581946"></a>

## TTypedElementInternalDataStore::GetDataForElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 685 · function

```
const TTypedElementInternalData<void> & TTypedElementInternalDataStore::GetDataForElement(const FTypedHandleElementId InElementId) const
```

Границы Ctags · строки 685–692

```
687 Объявляет — UE::TReadScopeLock InternalDataLock(InternalDataRW);
689 Объявляет — const int32* InternalDataArrayIndexPtr = ElementIdToArrayIndex.Find(InElementId);
690 Вызывает checkSlow(InternalDataArrayIndexPtr && InternalDataArray.IsValidIndex(*InternalDataArrayIndexPtr))
691 Возвращает InternalDataArray[*InternalDataArrayIndexPtr]
```

<a id="sym-1581947"></a>

## TTypedElementInternalDataStore::SetStaticDataTypeId

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 694 · function

```
void TTypedElementInternalDataStore::SetStaticDataTypeId(const FTypedHandleTypeId InTypeId)
```

AST · строки 694–696

```
695 Пустое тело функции.
```

<a id="sym-1581948"></a>

## TTypedElementInternalDataStore::StaticDataTypeId

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 698 · function

```
FTypedHandleTypeId TTypedElementInternalDataStore::StaticDataTypeId()
```

AST · строки 698–701

```
700 Возвращает 0
```

<a id="sym-1581949"></a>

## TTypedElementInternalDataStore::StaticDataTypeName

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementData.h, строка 703 · function

```
FName TTypedElementInternalDataStore::StaticDataTypeName()
```

Возвращает результат FName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 703–706

```
705 Возвращает FName()
```

<a id="sym-1581950"></a>

## UE::Editor::DataStorage::ITedsWidget::~ITedsWidget

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementDataStorageWidget.h, строка 13 · prototype

```
UE::Editor::DataStorage::ITedsWidget::~ITedsWidget()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1581951"></a>

## UE::Editor::DataStorage::ITedsWidget::GetRowHandle

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementDataStorageWidget.h, строка 15 · prototype

```
RowHandle UE::Editor::DataStorage::ITedsWidget::GetRowHandle() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1581952"></a>

## UE::Editor::DataStorage::ITedsWidget::SetContent

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementDataStorageWidget.h, строка 17 · prototype

```
void UE::Editor::DataStorage::ITedsWidget::SetContent(const TSharedRef<SWidget> & InContent)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1581953"></a>

## UE::Editor::DataStorage::ITedsWidget::AsWidget

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementDataStorageWidget.h, строка 19 · prototype

```
TSharedRef<SWidget> UE::Editor::DataStorage::ITedsWidget::AsWidget()
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1581954"></a>

## FTypedElementHandle::FTypedElementHandle

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 20 · prototype

```
FTypedElementHandle::FTypedElementHandle()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1581955"></a>

## FTypedElementHandle::FTypedElementHandle

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 22 · function

```
FTypedElementHandle::FTypedElementHandle(const FTypedElementHandle & InOther)
```

AST · строки 22–28

```
24 Если (InOther)
26   Вызывает Private_InitializeAddRef(*InOther.DataPtr)
```

<a id="sym-1581956"></a>

## FTypedElementHandle::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 30 · function

```
FTypedElementHandle & FTypedElementHandle::operator =(const FTypedElementHandle & InOther)
```

Границы Ctags · строки 30–42

```
32 Если (this != &InOther)
34   Вызывает Private_DestroyReleaseRef()
36   Если (InOther)
38     Вызывает Private_InitializeAddRef(*InOther.DataPtr)
41 Возвращает *this
```

<a id="sym-1581957"></a>

## FTypedElementHandle::FTypedElementHandle

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 44 · function

```
FTypedElementHandle::FTypedElementHandle(FTypedElementHandle && InOther)
```

AST · строки 44–55

```
45 Инициализирует — : DataPtr(InOther.DataPtr) #if UE_TYPED_ELEMENT_HAS_REFTRACKING , ReferenceId(InOther.ReferenceId)
50 Записывает в InOther.DataPtr значение nullptr
51 Ветка препроцессора — #if UE_TYPED_ELEMENT_HAS_REFTRACKING
52   Записывает в InOther.ReferenceId значение INDEX_NONE
54 Вызывает checkSlow(!InOther.IsSet())
```

<a id="sym-1581958"></a>

## FTypedElementHandle::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 57 · function

```
FTypedElementHandle & FTypedElementHandle::operator =(FTypedElementHandle && InOther)
```

Границы Ctags · строки 57–75

```
59 Если (this != &InOther)
61   Вызывает Private_DestroyReleaseRef()
63   Записывает в DataPtr значение InOther.DataPtr
64   Ветка препроцессора — #if UE_TYPED_ELEMENT_HAS_REFTRACKING
65     Записывает в ReferenceId значение InOther.ReferenceId
68   Записывает в InOther.DataPtr значение nullptr
69   Ветка препроцессора — #if UE_TYPED_ELEMENT_HAS_REFTRACKING
70     Записывает в InOther.ReferenceId значение INDEX_NONE
72   Вызывает checkSlow(!InOther.IsSet())
74 Возвращает *this
```

<a id="sym-1581959"></a>

## FTypedElementHandle::~FTypedElementHandle

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 77 · function

```
FTypedElementHandle::~FTypedElementHandle()
```

Передаёт управление Private_DestroyReleaseRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает Private_DestroyReleaseRef()
```

<a id="sym-1581960"></a>

## FTypedElementHandle::operator bool

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 82 · function

```
FTypedElementHandle::operator bool() const
```

Возвращает результат IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 82–85

```
84 Возвращает IsSet()
```

<a id="sym-1581961"></a>

## FTypedElementHandle::IsSet

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 90 · function

```
bool FTypedElementHandle::IsSet() const
```

Результат определяет оператор != для левого операнда DataPtr и правого операнда nullptr.

AST · строки 90–93

```
92 Возвращает DataPtr != nullptr
```

<a id="sym-1581962"></a>

## FTypedElementHandle::Release

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 98 · function

```
void FTypedElementHandle::Release()
```

Передаёт управление Private_DestroyReleaseRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает Private_DestroyReleaseRef()
```

<a id="sym-1581963"></a>

## FTypedElementHandle::GetId

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 106 · function

```
const FTypedElementId & FTypedElementHandle::GetId() const
```

Границы Ctags · строки 106–111

```
108 Возвращает DataPtr ? DataPtr->GetId() : FTypedElementId::Unset
```

<a id="sym-1581964"></a>

## FTypedElementHandle::IsDataOfType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 118 · function

```
bool FTypedElementHandle::IsDataOfType() const
```

AST · строки 118–121

```
120 Возвращает GetId().GetTypeId() == ElementDataType::StaticTypeId()
```

<a id="sym-1581965"></a>

## FTypedElementHandle::GetData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 128 · function

```
const ElementDataType * FTypedElementHandle::GetData(const bool bSilent=false) const
```

AST · строки 128–149

```
130 Если (!DataPtr)
132   Если (!bSilent)
134     Вызывает FFrame::KismetExecutionMessage(TEXT("Element handle data is null!"), ELogVerbosity::Error)
136   Возвращает nullptr
139 Если (!IsDataOfType<ElementDataType>())
141   Если (!bSilent)
143     Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Element handle data type is '%d', but '%d' (%s) was requested!"), GetId().GetTypeId(), ElementDataType::StaticTypeId(), *ElementDataType::StaticTypeName().ToString()), ELogVerbosity::Error)
145   Возвращает nullptr
148 Возвращает static_cast<const ElementDataType*>(DataPtr->GetUntypedData())
```

<a id="sym-1581966"></a>

## FTypedElementHandle::GetDataChecked

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 156 · function

```
const ElementDataType & FTypedElementHandle::GetDataChecked() const
```

Границы Ctags · строки 156–161

```
158 Вызывает checkf(DataPtr, TEXT("Element handle data is null!"))
159 Вызывает checkf(IsDataOfType<ElementDataType>(), TEXT("Element handle data type is '%d', but '%d' (%s) was requested!"), GetId().GetTypeId(), ElementDataType::StaticTypeId(), *ElementDataType::StaticTypeName().ToString())
160 Возвращает *static_cast<const ElementDataType*>(DataPtr->GetUntypedData())
```

<a id="sym-1581967"></a>

## FTypedElementHandle::AcquireId

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 167 · function

```
FTypedElementId FTypedElementHandle::AcquireId() const
```

AST · строки 167–176

```
169 Объявляет — FTypedElementId ElementId;
170 Если (IsSet())
172   Вызывает DataPtr->AddRef(/*bCanTrackReference*/false)
173   Вызывает ElementId.Private_InitializeNoRef(DataPtr->GetId().GetTypeId(), DataPtr->GetId().GetElementId())
175 Возвращает ElementId
```

<a id="sym-1581968"></a>

## FTypedElementHandle::ReleaseId

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 182 · function

```
void FTypedElementHandle::ReleaseId(FTypedElementId & InOutElementId) const
```

AST · строки 182–190

```
184 Вызывает checkf(InOutElementId == GetId(), TEXT("Element ID does not match this handle!"))
185 Если (InOutElementId)
187   Вызывает DataPtr->ReleaseRef(INDEX_NONE)
188   Вызывает InOutElementId.Private_DestroyNoRef()
```

<a id="sym-1581969"></a>

## operator ==

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 192 · function

```
bool operator ==(const FTypedElementHandle & InLHS,const FTypedElementHandle & InRHS)
```

Результат определяет оператор == для левого операнда InLHS.DataPtr и правого операнда InRHS.DataPtr.

AST · строки 192–195

```
194 Возвращает InLHS.DataPtr == InRHS.DataPtr
```

<a id="sym-1581970"></a>

## operator !=

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 197 · function

```
bool operator !=(const FTypedElementHandle & InLHS,const FTypedElementHandle & InRHS)
```

AST · строки 197–200

```
199 Возвращает !(InLHS == InRHS)
```

<a id="sym-1581971"></a>

## GetTypeHash

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 202 · function

```
uint32 GetTypeHash(const FTypedElementHandle & InElementHandle)
```

AST · строки 202–205

```
204 Возвращает GetTypeHash(InElementHandle.GetId())
```

<a id="sym-1581972"></a>

## FTypedElementHandle::Private_InitializeNoRef

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 207 · function

```
void FTypedElementHandle::Private_InitializeNoRef(const FTypedElementInternalData & InData)
```

AST · строки 207–210

```
209 Записывает в DataPtr значение &InData
```

<a id="sym-1581973"></a>

## FTypedElementHandle::Private_InitializeAddRef

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 212 · function

```
void FTypedElementHandle::Private_InitializeAddRef(const FTypedElementInternalData & InData)
```

AST · строки 212–216

```
214 Вызывает Private_InitializeNoRef(InData)
215 Вызывает RegisterRef()
```

<a id="sym-1581974"></a>

## FTypedElementHandle::Private_DestroyNoRef

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 218 · function

```
void FTypedElementHandle::Private_DestroyNoRef()
```

AST · строки 218–224

```
220 Записывает в DataPtr значение nullptr
221 Ветка препроцессора — #if UE_TYPED_ELEMENT_HAS_REFTRACKING
222   Записывает в ReferenceId значение INDEX_NONE
```

<a id="sym-1581975"></a>

## FTypedElementHandle::Private_DestroyReleaseRef

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 226 · function

```
void FTypedElementHandle::Private_DestroyReleaseRef()
```

AST · строки 226–230

```
228 Вызывает UnregisterRef()
229 Вызывает Private_DestroyNoRef()
```

<a id="sym-1581976"></a>

## FTypedElementHandle::Private_GetInternalData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 232 · function

```
const FTypedElementInternalData * FTypedElementHandle::Private_GetInternalData() const
```

AST · строки 232–235

```
234 Возвращает DataPtr
```

<a id="sym-1581977"></a>

## FTypedElementHandle::RegisterRef

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 238 · function

```
void FTypedElementHandle::RegisterRef()
```

AST · строки 238–247

```
240 Если (DataPtr)
242   Ветка препроцессора — #if !UE_TYPED_ELEMENT_HAS_REFTRACKING
243     Объявляет — FTypedElementReferenceId ReferenceId = INDEX_NONE;
245   Записывает в ReferenceId значение DataPtr->AddRef(/*bCanTrackReference*/true)
```

<a id="sym-1581978"></a>

## FTypedElementHandle::UnregisterRef

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 249 · function

```
void FTypedElementHandle::UnregisterRef()
```

AST · строки 249–258

```
251 Если (DataPtr)
253   Ветка препроцессора — #if !UE_TYPED_ELEMENT_HAS_REFTRACKING
254     Объявляет — FTypedElementReferenceId ReferenceId = INDEX_NONE;
256   Вызывает DataPtr->ReleaseRef(ReferenceId)
```

<a id="sym-1581979"></a>

## TTypedElementBase::TTypedElementBase

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 273 · prototype

```
TTypedElementBase::TTypedElementBase()
```

Явное объявление · строки 273–273

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1581980"></a>

## TTypedElementBase::TTypedElementBase

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 275 · prototype

```
TTypedElementBase::TTypedElementBase(const TTypedElementBase &)
```

Явное объявление · строки 275–275

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1581981"></a>

## TTypedElementBase::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 276 · prototype

```
TTypedElementBase & TTypedElementBase::operator =(const TTypedElementBase &)
```

Явное объявление · строки 276–276

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1581982"></a>

## TTypedElementBase::TTypedElementBase

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 278 · function

```
TTypedElementBase::TTypedElementBase(TTypedElementBase && InOther)
```

AST · строки 278–284

```
279 Инициализирует — : FTypedElementHandle(MoveTemp(InOther)) , InterfacePtr(InOther.InterfacePtr)
282 Записывает в InOther.InterfacePtr значение nullptr
283 Вызывает checkSlow(!InOther.IsSet())
```

<a id="sym-1581983"></a>

## TTypedElementBase::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 286 · function

```
TTypedElementBase & TTypedElementBase::operator =(TTypedElementBase && InOther)
```

Границы Ctags · строки 286–297

```
288 Если (this != &InOther)
290   Вызывает FTypedElementHandle::operator=(MoveTemp(InOther))
291   Записывает в InterfacePtr значение InOther.InterfacePtr
293   Записывает в InOther.InterfacePtr значение nullptr
294   Вызывает checkSlow(!InOther.IsSet())
296 Возвращает *this
```

<a id="sym-1581984"></a>

## TTypedElementBase::~TTypedElementBase

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 299 · function

```
TTypedElementBase::~TTypedElementBase()
```

Передаёт управление Private_DestroyReleaseRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 299–302

```
301 Вызывает Private_DestroyReleaseRef()
```

<a id="sym-1581985"></a>

## TTypedElementBase::operator bool

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 304 · function

```
TTypedElementBase::operator bool() const
```

Возвращает результат IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 304–307

```
306 Возвращает IsSet()
```

<a id="sym-1581986"></a>

## TTypedElementBase::IsSet

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 312 · function

```
bool TTypedElementBase::IsSet() const
```

AST · строки 312–316

```
314 Возвращает FTypedElementHandle::IsSet() && InterfacePtr
```

<a id="sym-1581987"></a>

## TTypedElementBase::Release

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 321 · function

```
void TTypedElementBase::Release()
```

Передаёт управление Private_DestroyReleaseRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 321–324

```
323 Вызывает Private_DestroyReleaseRef()
```

<a id="sym-1581988"></a>

## TTypedElementBase::GetInterface

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 329 · function

```
BaseInterfaceType * TTypedElementBase::GetInterface() const
```

AST · строки 329–332

```
331 Возвращает InterfacePtr
```

<a id="sym-1581989"></a>

## TTypedElementBase::GetInterfaceChecked

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 338 · function

```
U & TTypedElementBase::GetInterfaceChecked() const
```

Границы Ctags · строки 338–343

```
340 Операция — static_assert(std::is_same<U, BaseInterfaceType>::value, "Don't explicitly specify U!");
341 Вызывает checkf(InterfacePtr, TEXT("Interface is null!"))
342 Возвращает *InterfacePtr
```

<a id="sym-1581990"></a>

## operator ==

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 345 · function

```
bool operator ==(const TTypedElementBase & InLHS,const TTypedElementBase & InRHS)
```

AST · строки 345–349

```
347 Возвращает static_cast<const FTypedElementHandle&>(InLHS) == static_cast<const FTypedElementHandle&>(InRHS) && InLHS.InterfacePtr == InRHS.InterfacePtr
```

<a id="sym-1581991"></a>

## operator !=

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 351 · function

```
bool operator !=(const TTypedElementBase & InLHS,const TTypedElementBase & InRHS)
```

AST · строки 351–354

```
353 Возвращает !(InLHS == InRHS)
```

<a id="sym-1581992"></a>

## GetTypeHash

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 356 · function

```
uint32 GetTypeHash(const TTypedElementBase & InElement)
```

AST · строки 356–359

```
358 Возвращает HashCombine(GetTypeHash(static_cast<const FTypedElementHandle&>(InElement)), GetTypeHash(InElement.InterfacePtr))
```

<a id="sym-1581993"></a>

## TTypedElementBase::Private_InitializeNoRef

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 361 · function

```
void TTypedElementBase::Private_InitializeNoRef(const FTypedElementInternalData & InData,BaseInterfaceType * InInterfacePtr)
```

AST · строки 361–365

```
363 Вызывает FTypedElementHandle::Private_InitializeNoRef(InData)
364 Записывает в InterfacePtr значение InInterfacePtr
```

<a id="sym-1581994"></a>

## TTypedElementBase::Private_InitializeAddRef

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 367 · function

```
void TTypedElementBase::Private_InitializeAddRef(const FTypedElementInternalData & InData,BaseInterfaceType * InInterfacePtr)
```

AST · строки 367–371

```
369 Вызывает FTypedElementHandle::Private_InitializeAddRef(InData)
370 Записывает в InterfacePtr значение InInterfacePtr
```

<a id="sym-1581995"></a>

## TTypedElementBase::Private_DestroyNoRef

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 373 · function

```
void TTypedElementBase::Private_DestroyNoRef()
```

AST · строки 373–377

```
375 Вызывает FTypedElementHandle::Private_DestroyNoRef()
376 Записывает в InterfacePtr значение nullptr
```

<a id="sym-1581996"></a>

## TTypedElementBase::Private_DestroyReleaseRef

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 379 · function

```
void TTypedElementBase::Private_DestroyReleaseRef()
```

AST · строки 379–383

```
381 Вызывает FTypedElementHandle::Private_DestroyReleaseRef()
382 Записывает в InterfacePtr значение nullptr
```

<a id="sym-1581997"></a>

## TTypedElementOwner::TTypedElementOwner

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 411 · prototype

```
TTypedElementOwner::TTypedElementOwner()
```

Явное объявление · строки 411–411

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1581998"></a>

## TTypedElementOwner::TTypedElementOwner

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 413 · prototype

```
TTypedElementOwner::TTypedElementOwner(const TTypedElementOwner &)
```

Явное объявление · строки 413–413

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1581999"></a>

## TTypedElementOwner::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 414 · prototype

```
TTypedElementOwner & TTypedElementOwner::operator =(const TTypedElementOwner &)
```

Явное объявление · строки 414–414

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1582000"></a>

## TTypedElementOwner::TTypedElementOwner

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 416 · function

```
TTypedElementOwner::TTypedElementOwner(TTypedElementOwner && InOther)
```

AST · строки 416–421

```
417 Инициализирует — : DataPtr(InOther.DataPtr)
419 Записывает в InOther.DataPtr значение nullptr
420 Вызывает checkSlow(!InOther.IsSet())
```

