# Записи 936001–937000

[По модулям](README.md) · [Предыдущий том](symbols-0936.md) · [Следующий том](symbols-0938.md)

<a id="sym-936001"></a>

## FDriverElementExtensions::IsScrolledToEnd

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 179 · function

```
bool FDriverElementExtensions::IsScrolledToEnd(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

AST · строки 179–189

```
181 Объявляет — const TSharedPtr<IApplicationElement> Element = LocateSingleElement(ElementLocator);
183 Если (!Element.IsValid())
185   Возвращает false
188 Возвращает Element->IsScrolledToEnd()
```

<a id="sym-936002"></a>

## FDriverElementExtensions::GetAbsolutePosition

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 191 · function

```
FVector2D FDriverElementExtensions::GetAbsolutePosition(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

AST · строки 191–201

```
193 Объявляет — const TSharedPtr<IApplicationElement> Element = LocateSingleElement(ElementLocator);
195 Если (!Element.IsValid())
197   Возвращает FVector2D::ZeroVector
200 Возвращает Element->GetAbsolutePosition()
```

<a id="sym-936003"></a>

## FDriverElementExtensions::GetSize

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 203 · function

```
FVector2D FDriverElementExtensions::GetSize(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

AST · строки 203–213

```
205 Объявляет — const TSharedPtr<IApplicationElement> Element = LocateSingleElement(ElementLocator);
207 Если (!Element.IsValid())
209   Возвращает FVector2D::ZeroVector
212 Возвращает Element->GetSize()
```

<a id="sym-936004"></a>

## FDriverElementExtensions::GetText

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 215 · function

```
FText FDriverElementExtensions::GetText(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

AST · строки 215–225

```
217 Объявляет — const TSharedPtr<IApplicationElement> Element = LocateSingleElement(ElementLocator);
219 Если (!Element.IsValid())
221   Возвращает FText::GetEmpty()
224 Возвращает Element->GetText()
```

<a id="sym-936005"></a>

## FAsyncDriverElementCollection::~FAsyncDriverElementCollection

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 234 · function

```
FAsyncDriverElementCollection::~FAsyncDriverElementCollection()
```

AST · строки 234–235

```
235 Пустое тело функции.
```

<a id="sym-936006"></a>

## FAsyncDriverElementCollection::GetElements

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 237 · function

```
TAsyncResult<TArray<TSharedRef<IAsyncDriverElement,ESPMode::ThreadSafe>>> FAsyncDriverElementCollection::GetElements()
```

AST · строки 237–264

```
239 Объявляет — const TSharedRef<TPromise<TArray<TSharedRef<IAsyncDriverElement, ESPMode::ThreadSafe>>>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<TArray<TSharedRef<IAsyncDriverElement, ESPMode::ThreadSafe>>>());
240 Объявляет — const TSharedRef<IElementLocator, ESPMode::ThreadSafe> Locator = ElementLocator;
241 Объявляет — const TSharedRef<FAsyncAutomationDriver, ESPMode::ThreadSafe> Driver = AsyncDriver;
243 Вызывает AsyncTask( ENamedThreads::GameThread, [Driver, Locator, Promise]() { TArray<TSharedRef<IApplicationElement>> AppElements; Locator->Locate(AppElements); TArray<TSharedRef<IAsyncDriverElement, ESPMode::ThreadSafe>> DriverElements; for (int32 Index = 0; Index < AppElements.Num(); ++Index) { DriverElements.Add(FAsyncDriverElementFactory::Create( Driver, AppElements[Index]->CreateLocator())); } Promise->SetValue(DriverElements); } )
263 Возвращает TAsyncResult<TArray<TSharedRef<IAsyncDriverElement, ESPMode::ThreadSafe>>>(Promise->GetFuture(), nullptr, nullptr)
```

<a id="sym-936007"></a>

## FAsyncDriverElementCollection::GetElements::__anon2baf03c70102

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 246 · function

```
FAsyncDriverElementCollection::GetElements::__anon2baf03c70102()
```

Лямбда AST · строки 246–260

```
245 Захват лямбды — [Driver, Locator, Promise]
247 Объявляет — TArray<TSharedRef<IApplicationElement>> AppElements;
248 Вызывает Locator->Locate(AppElements)
250 Объявляет — TArray<TSharedRef<IAsyncDriverElement, ESPMode::ThreadSafe>> DriverElements;
252 Цикл — for (int32 Index = 0; Index < AppElements.Num(); ++Index)
254   Вызывает DriverElements.Add(FAsyncDriverElementFactory::Create( Driver, AppElements[Index]->CreateLocator()))
259 Вызывает Promise->SetValue(DriverElements)
```

<a id="sym-936008"></a>

## FAsyncDriverElementCollection::FAsyncDriverElementCollection

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 268 · function

```
FAsyncDriverElementCollection::FAsyncDriverElementCollection(const TSharedRef<FAsyncAutomationDriver,ESPMode::ThreadSafe> & InAsyncDriver,const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & InElementLocator)
```

AST · строки 268–273

```
271 Инициализирует — : AsyncDriver(InAsyncDriver) , ElementLocator(InElementLocator)
273 Пустое тело функции.
```

<a id="sym-936009"></a>

## FAsyncDriverElementCollectionFactory::Create

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 284 · function

```
TSharedRef<IAsyncDriverElementCollection,ESPMode::ThreadSafe> FAsyncDriverElementCollectionFactory::Create(const TSharedRef<FAsyncAutomationDriver,ESPMode::ThreadSafe> & AsyncDriver,const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

AST · строки 284–291

```
288 Возвращает MakeShareable(new FAsyncDriverElementCollection( AsyncDriver, ElementLocator))
```

<a id="sym-936010"></a>

## FAsyncDriverElement::~FAsyncDriverElement

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 299 · function

```
FAsyncDriverElement::~FAsyncDriverElement()
```

AST · строки 299–300

```
300 Пустое тело функции.
```

<a id="sym-936011"></a>

## FAsyncDriverElement::Hover

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 302 · function

```
TAsyncResult<bool> FAsyncDriverElement::Hover()
```

AST · строки 302–307

```
304 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
305 Вызывает Sequence->Actions().MoveToElement(SharedThis(this))
306 Возвращает Sequence->Perform()
```

<a id="sym-936012"></a>

## FAsyncDriverElement::Click

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 309 · function

```
TAsyncResult<bool> FAsyncDriverElement::Click(EMouseButtons::Type MouseButton)
```

AST · строки 309–314

```
311 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
312 Вызывает Sequence->Actions().Click(SharedThis(this), MouseButton)
313 Возвращает Sequence->Perform()
```

<a id="sym-936013"></a>

## FAsyncDriverElement::Click

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 316 · function

```
TAsyncResult<bool> FAsyncDriverElement::Click()
```

AST · строки 316–321

```
318 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
319 Вызывает Sequence->Actions().Click(SharedThis(this), EMouseButtons::Left)
320 Возвращает Sequence->Perform()
```

<a id="sym-936014"></a>

## FAsyncDriverElement::DoubleClick

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 323 · function

```
TAsyncResult<bool> FAsyncDriverElement::DoubleClick(EMouseButtons::Type MouseButton)
```

AST · строки 323–328

```
325 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
326 Вызывает Sequence->Actions().DoubleClick(SharedThis(this), MouseButton)
327 Возвращает Sequence->Perform()
```

<a id="sym-936015"></a>

## FAsyncDriverElement::DoubleClick

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 330 · function

```
TAsyncResult<bool> FAsyncDriverElement::DoubleClick()
```

AST · строки 330–335

```
332 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
333 Вызывает Sequence->Actions().DoubleClick(SharedThis(this), EMouseButtons::Left)
334 Возвращает Sequence->Perform()
```

<a id="sym-936016"></a>

## FAsyncDriverElement::ScrollBy

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 337 · function

```
TAsyncResult<bool> FAsyncDriverElement::ScrollBy(float Delta)
```

AST · строки 337–342

```
339 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
340 Вызывает Sequence->Actions().ScrollBy(SharedThis(this), Delta)
341 Возвращает Sequence->Perform()
```

<a id="sym-936017"></a>

## FAsyncDriverElement::ScrollToBeginning

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 344 · function

```
TAsyncResult<bool> FAsyncDriverElement::ScrollToBeginning()
```

AST · строки 344–349

```
346 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
347 Вызывает Sequence->Actions().ScrollToBeginning(SharedThis(this))
348 Возвращает Sequence->Perform()
```

<a id="sym-936018"></a>

## FAsyncDriverElement::ScrollToBeginning

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 351 · function

```
TAsyncResult<bool> FAsyncDriverElement::ScrollToBeginning(float Amount)
```

AST · строки 351–356

```
353 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
354 Вызывает Sequence->Actions().ScrollToBeginning(SharedThis(this), Amount)
355 Возвращает Sequence->Perform()
```

<a id="sym-936019"></a>

## FAsyncDriverElement::ScrollToBeginningUntil

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 358 · function

```
TAsyncResult<bool> FAsyncDriverElement::ScrollToBeginningUntil(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & DesiredElementLocator)
```

AST · строки 358–363

```
360 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
361 Вызывает Sequence->Actions().ScrollToBeginningUntil(SharedThis(this), DesiredElementLocator)
362 Возвращает Sequence->Perform()
```

<a id="sym-936020"></a>

## FAsyncDriverElement::ScrollToEnd

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 365 · function

```
TAsyncResult<bool> FAsyncDriverElement::ScrollToEnd()
```

AST · строки 365–370

```
367 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
368 Вызывает Sequence->Actions().ScrollToEnd(SharedThis(this))
369 Возвращает Sequence->Perform()
```

<a id="sym-936021"></a>

## FAsyncDriverElement::ScrollToEnd

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 372 · function

```
TAsyncResult<bool> FAsyncDriverElement::ScrollToEnd(float Amount)
```

AST · строки 372–377

```
374 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
375 Вызывает Sequence->Actions().ScrollToEnd(SharedThis(this), Amount)
376 Возвращает Sequence->Perform()
```

<a id="sym-936022"></a>

## FAsyncDriverElement::ScrollToEndUntil

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 379 · function

```
TAsyncResult<bool> FAsyncDriverElement::ScrollToEndUntil(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & DesiredElementLocator)
```

AST · строки 379–384

```
381 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
382 Вызывает Sequence->Actions().ScrollToEndUntil(SharedThis(this), DesiredElementLocator)
383 Возвращает Sequence->Perform()
```

<a id="sym-936023"></a>

## FAsyncDriverElement::Type

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 386 · function

```
TAsyncResult<bool> FAsyncDriverElement::Type(const TCHAR * Text)
```

AST · строки 386–391

```
388 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
389 Вызывает Sequence->Actions().Type(SharedThis(this), FString(Text))
390 Возвращает Sequence->Perform()
```

<a id="sym-936024"></a>

## FAsyncDriverElement::Type

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 393 · function

```
TAsyncResult<bool> FAsyncDriverElement::Type(FString Text)
```

AST · строки 393–398

```
395 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
396 Вызывает Sequence->Actions().Type(SharedThis(this), MoveTemp(Text))
397 Возвращает Sequence->Perform()
```

<a id="sym-936025"></a>

## FAsyncDriverElement::Type

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 400 · function

```
TAsyncResult<bool> FAsyncDriverElement::Type(FKey Key)
```

AST · строки 400–405

```
402 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
403 Вызывает Sequence->Actions().Type(SharedThis(this), Key)
404 Возвращает Sequence->Perform()
```

<a id="sym-936026"></a>

## FAsyncDriverElement::Type

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 407 · function

```
TAsyncResult<bool> FAsyncDriverElement::Type(TCHAR Character)
```

AST · строки 407–412

```
409 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
410 Вызывает Sequence->Actions().Type(SharedThis(this), Character)
411 Возвращает Sequence->Perform()
```

<a id="sym-936027"></a>

## FAsyncDriverElement::Type

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 414 · function

```
TAsyncResult<bool> FAsyncDriverElement::Type(const TArray<FKey> & Keys)
```

AST · строки 414–419

```
416 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
417 Вызывает Sequence->Actions().Type(SharedThis(this), Keys)
418 Возвращает Sequence->Perform()
```

<a id="sym-936028"></a>

## FAsyncDriverElement::TypeChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 421 · function

```
TAsyncResult<bool> FAsyncDriverElement::TypeChord(FKey Key1,FKey Key2)
```

AST · строки 421–426

```
423 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
424 Вызывает Sequence->Actions().TypeChord(SharedThis(this), Key1, Key2)
425 Возвращает Sequence->Perform()
```

<a id="sym-936029"></a>

## FAsyncDriverElement::TypeChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 428 · function

```
TAsyncResult<bool> FAsyncDriverElement::TypeChord(FKey Key1,TCHAR Character)
```

AST · строки 428–433

```
430 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
431 Вызывает Sequence->Actions().TypeChord(SharedThis(this), Key1, Character)
432 Возвращает Sequence->Perform()
```

<a id="sym-936030"></a>

## FAsyncDriverElement::TypeChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 435 · function

```
TAsyncResult<bool> FAsyncDriverElement::TypeChord(FKey Key1,FKey Key2,FKey Key3)
```

AST · строки 435–440

```
437 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
438 Вызывает Sequence->Actions().TypeChord(SharedThis(this), Key1, Key2, Key3)
439 Возвращает Sequence->Perform()
```

<a id="sym-936031"></a>

## FAsyncDriverElement::TypeChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 442 · function

```
TAsyncResult<bool> FAsyncDriverElement::TypeChord(FKey Key1,FKey Key2,TCHAR Character)
```

AST · строки 442–447

```
444 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
445 Вызывает Sequence->Actions().TypeChord(SharedThis(this), Key1, Key2, Character)
446 Возвращает Sequence->Perform()
```

<a id="sym-936032"></a>

## FAsyncDriverElement::Press

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 449 · function

```
TAsyncResult<bool> FAsyncDriverElement::Press(TCHAR Character)
```

AST · строки 449–454

```
451 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
452 Вызывает Sequence->Actions().Press(SharedThis(this), Character)
453 Возвращает Sequence->Perform()
```

<a id="sym-936033"></a>

## FAsyncDriverElement::Press

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 456 · function

```
TAsyncResult<bool> FAsyncDriverElement::Press(FKey Key)
```

AST · строки 456–461

```
458 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
459 Вызывает Sequence->Actions().Press(SharedThis(this), Key)
460 Возвращает Sequence->Perform()
```

<a id="sym-936034"></a>

## FAsyncDriverElement::Press

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 463 · function

```
TAsyncResult<bool> FAsyncDriverElement::Press(EMouseButtons::Type MouseButton)
```

AST · строки 463–468

```
465 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
466 Вызывает Sequence->Actions().Press(SharedThis(this), MouseButton)
467 Возвращает Sequence->Perform()
```

<a id="sym-936035"></a>

## FAsyncDriverElement::PressChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 470 · function

```
TAsyncResult<bool> FAsyncDriverElement::PressChord(FKey Key1,FKey Key2)
```

AST · строки 470–475

```
472 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
473 Вызывает Sequence->Actions().PressChord(SharedThis(this), Key1, Key2)
474 Возвращает Sequence->Perform()
```

<a id="sym-936036"></a>

## FAsyncDriverElement::PressChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 477 · function

```
TAsyncResult<bool> FAsyncDriverElement::PressChord(FKey Key1,TCHAR Character)
```

AST · строки 477–482

```
479 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
480 Вызывает Sequence->Actions().PressChord(SharedThis(this), Key1, Character)
481 Возвращает Sequence->Perform()
```

<a id="sym-936037"></a>

## FAsyncDriverElement::PressChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 484 · function

```
TAsyncResult<bool> FAsyncDriverElement::PressChord(FKey Key1,FKey Key2,FKey Key3)
```

AST · строки 484–489

```
486 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
487 Вызывает Sequence->Actions().PressChord(SharedThis(this), Key1, Key2, Key3)
488 Возвращает Sequence->Perform()
```

<a id="sym-936038"></a>

## FAsyncDriverElement::PressChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 491 · function

```
TAsyncResult<bool> FAsyncDriverElement::PressChord(FKey Key1,FKey Key2,TCHAR Character)
```

AST · строки 491–496

```
493 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
494 Вызывает Sequence->Actions().PressChord(SharedThis(this), Key1, Key2, Character)
495 Возвращает Sequence->Perform()
```

<a id="sym-936039"></a>

## FAsyncDriverElement::Release

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 498 · function

```
TAsyncResult<bool> FAsyncDriverElement::Release(TCHAR Character)
```

AST · строки 498–503

```
500 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
501 Вызывает Sequence->Actions().Release(SharedThis(this), Character)
502 Возвращает Sequence->Perform()
```

<a id="sym-936040"></a>

## FAsyncDriverElement::Release

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 505 · function

```
TAsyncResult<bool> FAsyncDriverElement::Release(FKey Key)
```

AST · строки 505–510

```
507 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
508 Вызывает Sequence->Actions().Release(SharedThis(this), Key)
509 Возвращает Sequence->Perform()
```

<a id="sym-936041"></a>

## FAsyncDriverElement::Release

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 512 · function

```
TAsyncResult<bool> FAsyncDriverElement::Release(EMouseButtons::Type MouseButton)
```

AST · строки 512–517

```
514 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
515 Вызывает Sequence->Actions().Release(SharedThis(this), MouseButton)
516 Возвращает Sequence->Perform()
```

<a id="sym-936042"></a>

## FAsyncDriverElement::ReleaseChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 519 · function

```
TAsyncResult<bool> FAsyncDriverElement::ReleaseChord(FKey Key1,FKey Key2)
```

AST · строки 519–524

```
521 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
522 Вызывает Sequence->Actions().ReleaseChord(SharedThis(this), Key1, Key2)
523 Возвращает Sequence->Perform()
```

<a id="sym-936043"></a>

## FAsyncDriverElement::ReleaseChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 526 · function

```
TAsyncResult<bool> FAsyncDriverElement::ReleaseChord(FKey Key1,TCHAR Character)
```

AST · строки 526–531

```
528 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
529 Вызывает Sequence->Actions().ReleaseChord(SharedThis(this), Key1, Character)
530 Возвращает Sequence->Perform()
```

<a id="sym-936044"></a>

## FAsyncDriverElement::ReleaseChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 533 · function

```
TAsyncResult<bool> FAsyncDriverElement::ReleaseChord(FKey Key1,FKey Key2,FKey Key3)
```

AST · строки 533–538

```
535 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
536 Вызывает Sequence->Actions().ReleaseChord(SharedThis(this), Key1, Key2, Key3)
537 Возвращает Sequence->Perform()
```

<a id="sym-936045"></a>

## FAsyncDriverElement::ReleaseChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 540 · function

```
TAsyncResult<bool> FAsyncDriverElement::ReleaseChord(FKey Key1,FKey Key2,TCHAR Character)
```

AST · строки 540–545

```
542 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
543 Вызывает Sequence->Actions().ReleaseChord(SharedThis(this), Key1, Key2, Character)
544 Возвращает Sequence->Perform()
```

<a id="sym-936046"></a>

## FAsyncDriverElement::Focus

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 547 · function

```
TAsyncResult<bool> FAsyncDriverElement::Focus()
```

AST · строки 547–552

```
549 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
550 Вызывает Sequence->Actions().Focus(SharedThis(this))
551 Возвращает Sequence->Perform()
```

<a id="sym-936047"></a>

## FAsyncDriverElement::Focus

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 554 · function

```
TAsyncResult<bool> FAsyncDriverElement::Focus(uint32 UserFocus)
```

AST · строки 554–559

```
556 Объявляет — TSharedRef<IAsyncDriverSequence, ESPMode::ThreadSafe> Sequence = AsyncDriver->CreateSequence();
557 Вызывает Sequence->Actions().Focus(SharedThis(this), UserFocus)
558 Возвращает Sequence->Perform()
```

<a id="sym-936048"></a>

## FAsyncDriverElement::CanFocus

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 561 · function

```
TAsyncResult<bool> FAsyncDriverElement::CanFocus() const
```

AST · строки 561–575

```
563 Объявляет — const TSharedRef<TPromise<bool>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<bool>());
564 Объявляет — const TSharedRef<IElementLocator, ESPMode::ThreadSafe> Locator = ElementLocator;
566 Вызывает AsyncTask( ENamedThreads::GameThread, [Locator, Promise]() { Promise->SetValue(FDriverElementExtensions::CanFocus(Locator)); } )
574 Возвращает TAsyncResult<bool>(Promise->GetFuture(), nullptr, nullptr)
```

<a id="sym-936049"></a>

## FAsyncDriverElement::CanFocus::__anon2baf03c70202

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 569 · function

```
FAsyncDriverElement::CanFocus::__anon2baf03c70202()
```

Лямбда AST · строки 569–571

```
568 Захват лямбды — [Locator, Promise]
570 Вызывает Promise->SetValue(FDriverElementExtensions::CanFocus(Locator))
```

<a id="sym-936050"></a>

## FAsyncDriverElement::IsFocused

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 577 · function

```
TAsyncResult<bool> FAsyncDriverElement::IsFocused() const
```

AST · строки 577–591

```
579 Объявляет — const TSharedRef<TPromise<bool>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<bool>());
580 Объявляет — const TSharedRef<IElementLocator, ESPMode::ThreadSafe> Locator = ElementLocator;
582 Вызывает AsyncTask( ENamedThreads::GameThread, [Locator, Promise]() { Promise->SetValue(FDriverElementExtensions::IsFocused(Locator)); } )
590 Возвращает TAsyncResult<bool>(Promise->GetFuture(), nullptr, nullptr)
```

<a id="sym-936051"></a>

## FAsyncDriverElement::IsFocused::__anon2baf03c70302

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 585 · function

```
FAsyncDriverElement::IsFocused::__anon2baf03c70302()
```

Лямбда AST · строки 585–587

```
584 Захват лямбды — [Locator, Promise]
586 Вызывает Promise->SetValue(FDriverElementExtensions::IsFocused(Locator))
```

<a id="sym-936052"></a>

## FAsyncDriverElement::IsFocused

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 593 · function

```
TAsyncResult<bool> FAsyncDriverElement::IsFocused(uint32 UserIndex) const
```

AST · строки 593–607

```
595 Объявляет — const TSharedRef<TPromise<bool>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<bool>());
596 Объявляет — const TSharedRef<IElementLocator, ESPMode::ThreadSafe> Locator = ElementLocator;
598 Вызывает AsyncTask( ENamedThreads::GameThread, [Locator, UserIndex, Promise]() { Promise->SetValue(FDriverElementExtensions::IsFocused(Locator, UserIndex)); } )
606 Возвращает TAsyncResult<bool>(Promise->GetFuture(), nullptr, nullptr)
```

<a id="sym-936053"></a>

## FAsyncDriverElement::IsFocused::__anon2baf03c70402

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 601 · function

```
FAsyncDriverElement::IsFocused::__anon2baf03c70402()
```

Лямбда AST · строки 601–603

```
600 Захват лямбды — [Locator, UserIndex, Promise]
602 Вызывает Promise->SetValue(FDriverElementExtensions::IsFocused(Locator, UserIndex))
```

<a id="sym-936054"></a>

## FAsyncDriverElement::HasFocusedDescendants

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 609 · function

```
TAsyncResult<bool> FAsyncDriverElement::HasFocusedDescendants() const
```

AST · строки 609–623

```
611 Объявляет — const TSharedRef<TPromise<bool>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<bool>());
612 Объявляет — const TSharedRef<IElementLocator, ESPMode::ThreadSafe> Locator = ElementLocator;
614 Вызывает AsyncTask( ENamedThreads::GameThread, [Locator, Promise]() { Promise->SetValue(FDriverElementExtensions::HasFocusedDescendants(Locator)); } )
622 Возвращает TAsyncResult<bool>(Promise->GetFuture(), nullptr, nullptr)
```

<a id="sym-936055"></a>

## FAsyncDriverElement::HasFocusedDescendants::__anon2baf03c70502

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 617 · function

```
FAsyncDriverElement::HasFocusedDescendants::__anon2baf03c70502()
```

Лямбда AST · строки 617–619

```
616 Захват лямбды — [Locator, Promise]
618 Вызывает Promise->SetValue(FDriverElementExtensions::HasFocusedDescendants(Locator))
```

<a id="sym-936056"></a>

## FAsyncDriverElement::HasFocusedDescendants

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 625 · function

```
TAsyncResult<bool> FAsyncDriverElement::HasFocusedDescendants(uint32 UserIndex) const
```

AST · строки 625–639

```
627 Объявляет — const TSharedRef<TPromise<bool>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<bool>());
628 Объявляет — const TSharedRef<IElementLocator, ESPMode::ThreadSafe> Locator = ElementLocator;
630 Вызывает AsyncTask( ENamedThreads::GameThread, [Locator, UserIndex, Promise]() { Promise->SetValue(FDriverElementExtensions::HasFocusedDescendants(Locator, UserIndex)); } )
638 Возвращает TAsyncResult<bool>(Promise->GetFuture(), nullptr, nullptr)
```

<a id="sym-936057"></a>

## FAsyncDriverElement::HasFocusedDescendants::__anon2baf03c70602

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 633 · function

```
FAsyncDriverElement::HasFocusedDescendants::__anon2baf03c70602()
```

Лямбда AST · строки 633–635

```
632 Захват лямбды — [Locator, UserIndex, Promise]
634 Вызывает Promise->SetValue(FDriverElementExtensions::HasFocusedDescendants(Locator, UserIndex))
```

<a id="sym-936058"></a>

## FAsyncDriverElement::Exists

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 641 · function

```
TAsyncResult<bool> FAsyncDriverElement::Exists() const
```

AST · строки 641–655

```
643 Объявляет — const TSharedRef<TPromise<bool>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<bool>());
644 Объявляет — const TSharedRef<IElementLocator, ESPMode::ThreadSafe> Locator = ElementLocator;
646 Вызывает AsyncTask( ENamedThreads::GameThread, [Locator, Promise]() { Promise->SetValue(FDriverElementExtensions::Exists(Locator)); } )
654 Возвращает TAsyncResult<bool>(Promise->GetFuture(), nullptr, nullptr)
```

<a id="sym-936059"></a>

## FAsyncDriverElement::Exists::__anon2baf03c70702

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 649 · function

```
FAsyncDriverElement::Exists::__anon2baf03c70702()
```

Лямбда AST · строки 649–651

```
648 Захват лямбды — [Locator, Promise]
650 Вызывает Promise->SetValue(FDriverElementExtensions::Exists(Locator))
```

<a id="sym-936060"></a>

## FAsyncDriverElement::IsVisible

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 657 · function

```
TAsyncResult<bool> FAsyncDriverElement::IsVisible() const
```

AST · строки 657–671

```
659 Объявляет — const TSharedRef<TPromise<bool>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<bool>());
660 Объявляет — const TSharedRef<IElementLocator, ESPMode::ThreadSafe> Locator = ElementLocator;
662 Вызывает AsyncTask( ENamedThreads::GameThread, [Locator, Promise]() { Promise->SetValue(FDriverElementExtensions::IsVisible(Locator)); } )
670 Возвращает TAsyncResult<bool>(Promise->GetFuture(), nullptr, nullptr)
```

<a id="sym-936061"></a>

## FAsyncDriverElement::IsVisible::__anon2baf03c70802

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 665 · function

```
FAsyncDriverElement::IsVisible::__anon2baf03c70802()
```

Лямбда AST · строки 665–667

```
664 Захват лямбды — [Locator, Promise]
666 Вызывает Promise->SetValue(FDriverElementExtensions::IsVisible(Locator))
```

<a id="sym-936062"></a>

## FAsyncDriverElement::IsChecked

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 673 · function

```
TAsyncResult<bool> FAsyncDriverElement::IsChecked() const
```

AST · строки 673–687

```
675 Объявляет — const TSharedRef<TPromise<bool>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<bool>());
676 Объявляет — const TSharedRef<IElementLocator, ESPMode::ThreadSafe> Locator = ElementLocator;
678 Вызывает AsyncTask( ENamedThreads::GameThread, [Locator, Promise]() { Promise->SetValue(FDriverElementExtensions::IsChecked(Locator)); } )
686 Возвращает TAsyncResult<bool>(Promise->GetFuture(), nullptr, nullptr)
```

<a id="sym-936063"></a>

## FAsyncDriverElement::IsChecked::__anon2baf03c70902

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 681 · function

```
FAsyncDriverElement::IsChecked::__anon2baf03c70902()
```

Лямбда AST · строки 681–683

```
680 Захват лямбды — [Locator, Promise]
682 Вызывает Promise->SetValue(FDriverElementExtensions::IsChecked(Locator))
```

<a id="sym-936064"></a>

## FAsyncDriverElement::IsInteractable

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 689 · function

```
TAsyncResult<bool> FAsyncDriverElement::IsInteractable() const
```

AST · строки 689–703

```
691 Объявляет — const TSharedRef<TPromise<bool>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<bool>());
692 Объявляет — const TSharedRef<IElementLocator, ESPMode::ThreadSafe> Locator = ElementLocator;
694 Вызывает AsyncTask( ENamedThreads::GameThread, [Locator, Promise]() { Promise->SetValue(FDriverElementExtensions::IsInteractable(Locator)); } )
702 Возвращает TAsyncResult<bool>(Promise->GetFuture(), nullptr, nullptr)
```

<a id="sym-936065"></a>

## FAsyncDriverElement::IsInteractable::__anon2baf03c70a02

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 697 · function

```
FAsyncDriverElement::IsInteractable::__anon2baf03c70a02()
```

Лямбда AST · строки 697–699

```
696 Захват лямбды — [Locator, Promise]
698 Вызывает Promise->SetValue(FDriverElementExtensions::IsInteractable(Locator))
```

<a id="sym-936066"></a>

## FAsyncDriverElement::IsScrollable

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 705 · function

```
TAsyncResult<bool> FAsyncDriverElement::IsScrollable() const
```

AST · строки 705–719

```
707 Объявляет — const TSharedRef<TPromise<bool>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<bool>());
708 Объявляет — const TSharedRef<IElementLocator, ESPMode::ThreadSafe> Locator = ElementLocator;
710 Вызывает AsyncTask( ENamedThreads::GameThread, [Locator, Promise]() { Promise->SetValue(FDriverElementExtensions::IsScrollable(Locator)); } )
718 Возвращает TAsyncResult<bool>(Promise->GetFuture(), nullptr, nullptr)
```

<a id="sym-936067"></a>

## FAsyncDriverElement::IsScrollable::__anon2baf03c70b02

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 713 · function

```
FAsyncDriverElement::IsScrollable::__anon2baf03c70b02()
```

Лямбда AST · строки 713–715

```
712 Захват лямбды — [Locator, Promise]
714 Вызывает Promise->SetValue(FDriverElementExtensions::IsScrollable(Locator))
```

<a id="sym-936068"></a>

## FAsyncDriverElement::IsScrolledToBeginning

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 721 · function

```
TAsyncResult<bool> FAsyncDriverElement::IsScrolledToBeginning() const
```

AST · строки 721–735

```
723 Объявляет — const TSharedRef<TPromise<bool>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<bool>());
724 Объявляет — const TSharedRef<IElementLocator, ESPMode::ThreadSafe> Locator = ElementLocator;
726 Вызывает AsyncTask( ENamedThreads::GameThread, [Locator, Promise]() { Promise->SetValue(FDriverElementExtensions::IsScrolledToBeginning(Locator)); } )
734 Возвращает TAsyncResult<bool>(Promise->GetFuture(), nullptr, nullptr)
```

<a id="sym-936069"></a>

## FAsyncDriverElement::IsScrolledToBeginning::__anon2baf03c70c02

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 729 · function

```
FAsyncDriverElement::IsScrolledToBeginning::__anon2baf03c70c02()
```

Лямбда AST · строки 729–731

```
728 Захват лямбды — [Locator, Promise]
730 Вызывает Promise->SetValue(FDriverElementExtensions::IsScrolledToBeginning(Locator))
```

<a id="sym-936070"></a>

## FAsyncDriverElement::IsScrolledToEnd

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 737 · function

```
TAsyncResult<bool> FAsyncDriverElement::IsScrolledToEnd() const
```

AST · строки 737–751

```
739 Объявляет — const TSharedRef<TPromise<bool>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<bool>());
740 Объявляет — const TSharedRef<IElementLocator, ESPMode::ThreadSafe> Locator = ElementLocator;
742 Вызывает AsyncTask( ENamedThreads::GameThread, [Locator, Promise]() { Promise->SetValue(FDriverElementExtensions::IsScrolledToEnd(Locator)); } )
750 Возвращает TAsyncResult<bool>(Promise->GetFuture(), nullptr, nullptr)
```

<a id="sym-936071"></a>

## FAsyncDriverElement::IsScrolledToEnd::__anon2baf03c70d02

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 745 · function

```
FAsyncDriverElement::IsScrolledToEnd::__anon2baf03c70d02()
```

Лямбда AST · строки 745–747

```
744 Захват лямбды — [Locator, Promise]
746 Вызывает Promise->SetValue(FDriverElementExtensions::IsScrolledToEnd(Locator))
```

<a id="sym-936072"></a>

## FAsyncDriverElement::IsHovered

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 753 · function

```
TAsyncResult<bool> FAsyncDriverElement::IsHovered() const
```

AST · строки 753–767

```
755 Объявляет — const TSharedRef<TPromise<bool>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<bool>());
756 Объявляет — const TSharedRef<IElementLocator, ESPMode::ThreadSafe> Locator = ElementLocator;
758 Вызывает AsyncTask( ENamedThreads::GameThread, [Locator, Promise]() { Promise->SetValue(FDriverElementExtensions::IsHovered(Locator)); } )
766 Возвращает TAsyncResult<bool>(Promise->GetFuture(), nullptr, nullptr)
```

<a id="sym-936073"></a>

## FAsyncDriverElement::IsHovered::__anon2baf03c70e02

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 761 · function

```
FAsyncDriverElement::IsHovered::__anon2baf03c70e02()
```

Лямбда AST · строки 761–763

```
760 Захват лямбды — [Locator, Promise]
762 Вызывает Promise->SetValue(FDriverElementExtensions::IsHovered(Locator))
```

<a id="sym-936074"></a>

## FAsyncDriverElement::GetAbsolutePosition

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 769 · function

```
TAsyncResult<FVector2D> FAsyncDriverElement::GetAbsolutePosition() const
```

AST · строки 769–783

```
771 Объявляет — const TSharedRef<TPromise<FVector2D>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<FVector2D>());
772 Объявляет — const TSharedRef<IElementLocator, ESPMode::ThreadSafe> Locator = ElementLocator;
774 Вызывает AsyncTask( ENamedThreads::GameThread, [Locator, Promise]() { Promise->SetValue(FDriverElementExtensions::GetAbsolutePosition(Locator)); } )
782 Возвращает TAsyncResult<FVector2D>(Promise->GetFuture(), nullptr, nullptr)
```

<a id="sym-936075"></a>

## FAsyncDriverElement::GetAbsolutePosition::__anon2baf03c70f02

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 777 · function

```
FAsyncDriverElement::GetAbsolutePosition::__anon2baf03c70f02()
```

Лямбда AST · строки 777–779

```
776 Захват лямбды — [Locator, Promise]
778 Вызывает Promise->SetValue(FDriverElementExtensions::GetAbsolutePosition(Locator))
```

<a id="sym-936076"></a>

## FAsyncDriverElement::GetSize

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 785 · function

```
TAsyncResult<FVector2D> FAsyncDriverElement::GetSize() const
```

AST · строки 785–799

```
787 Объявляет — const TSharedRef<TPromise<FVector2D>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<FVector2D>());
788 Объявляет — const TSharedRef<IElementLocator, ESPMode::ThreadSafe> Locator = ElementLocator;
790 Вызывает AsyncTask( ENamedThreads::GameThread, [Locator, Promise]() { Promise->SetValue(FDriverElementExtensions::GetSize(Locator)); } )
798 Возвращает TAsyncResult<FVector2D>(Promise->GetFuture(), nullptr, nullptr)
```

<a id="sym-936077"></a>

## FAsyncDriverElement::GetSize::__anon2baf03c71002

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 793 · function

```
FAsyncDriverElement::GetSize::__anon2baf03c71002()
```

Лямбда AST · строки 793–795

```
792 Захват лямбды — [Locator, Promise]
794 Вызывает Promise->SetValue(FDriverElementExtensions::GetSize(Locator))
```

<a id="sym-936078"></a>

## FAsyncDriverElement::GetText

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 801 · function

```
TAsyncResult<FText> FAsyncDriverElement::GetText() const
```

AST · строки 801–815

```
803 Объявляет — const TSharedRef<TPromise<FText>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<FText>());
804 Объявляет — const TSharedRef<IElementLocator, ESPMode::ThreadSafe> Locator = ElementLocator;
806 Вызывает AsyncTask( ENamedThreads::GameThread, [Locator, Promise]() { Promise->SetValue(FDriverElementExtensions::GetText(Locator)); } )
814 Возвращает TAsyncResult<FText>(Promise->GetFuture(), nullptr, nullptr)
```

<a id="sym-936079"></a>

## FAsyncDriverElement::GetText::__anon2baf03c71102

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 809 · function

```
FAsyncDriverElement::GetText::__anon2baf03c71102()
```

Лямбда AST · строки 809–811

```
808 Захват лямбды — [Locator, Promise]
810 Вызывает Promise->SetValue(FDriverElementExtensions::GetText(Locator))
```

<a id="sym-936080"></a>

## FAsyncDriverElement::Locate

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 817 · function

```
void FAsyncDriverElement::Locate(TArray<TSharedRef<IApplicationElement>> & OutElements) const
```

Передаёт управление ElementLocator->Locate с аргументами OutElements. Сам вызов записан как отдельная инструкция.

AST · строки 817–820

```
819 Вызывает ElementLocator->Locate(OutElements)
```

<a id="sym-936081"></a>

## FAsyncDriverElement::ToDebugString

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 822 · function

```
FString FAsyncDriverElement::ToDebugString() const
```

Возвращает результат ElementLocator->ToDebugString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 822–825

```
824 Возвращает ElementLocator->ToDebugString()
```

<a id="sym-936082"></a>

## FAsyncDriverElement::FAsyncDriverElement

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 829 · function

```
FAsyncDriverElement::FAsyncDriverElement(const TSharedRef<FAsyncAutomationDriver,ESPMode::ThreadSafe> & InAsyncDriver,const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & InElementLocator)
```

AST · строки 829–834

```
832 Инициализирует — : AsyncDriver(InAsyncDriver) , ElementLocator(InElementLocator)
834 Пустое тело функции.
```

<a id="sym-936083"></a>

## FAsyncDriverElementFactory::Create

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 845 · function

```
TSharedRef<IAsyncDriverElement,ESPMode::ThreadSafe> FAsyncDriverElementFactory::Create(const TSharedRef<FAsyncAutomationDriver,ESPMode::ThreadSafe> & AsyncDriver,const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

AST · строки 845–852

```
849 Возвращает MakeShareable(new FAsyncDriverElement( AsyncDriver, ElementLocator))
```

<a id="sym-936084"></a>

## FEmptyAsyncDriverElement::~FEmptyAsyncDriverElement

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 860 · function

```
FEmptyAsyncDriverElement::~FEmptyAsyncDriverElement()
```

AST · строки 860–861

```
861 Пустое тело функции.
```

<a id="sym-936085"></a>

## FEmptyAsyncDriverElement::Hover

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 863 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::Hover()
```

AST · строки 863–866

```
865 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936086"></a>

## FEmptyAsyncDriverElement::Click

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 868 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::Click(EMouseButtons::Type MouseButton)
```

AST · строки 868–871

```
870 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936087"></a>

## FEmptyAsyncDriverElement::Click

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 873 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::Click()
```

AST · строки 873–876

```
875 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936088"></a>

## FEmptyAsyncDriverElement::DoubleClick

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 878 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::DoubleClick(EMouseButtons::Type MouseButton)
```

AST · строки 878–881

```
880 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936089"></a>

## FEmptyAsyncDriverElement::DoubleClick

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 883 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::DoubleClick()
```

AST · строки 883–886

```
885 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936090"></a>

## FEmptyAsyncDriverElement::ScrollBy

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 888 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::ScrollBy(float Delta)
```

AST · строки 888–891

```
890 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936091"></a>

## FEmptyAsyncDriverElement::ScrollToBeginning

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 893 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::ScrollToBeginning()
```

AST · строки 893–896

```
895 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936092"></a>

## FEmptyAsyncDriverElement::ScrollToBeginning

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 898 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::ScrollToBeginning(float Amount)
```

AST · строки 898–901

```
900 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936093"></a>

## FEmptyAsyncDriverElement::ScrollToBeginningUntil

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 903 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::ScrollToBeginningUntil(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & DesiredElementLocator)
```

AST · строки 903–906

```
905 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936094"></a>

## FEmptyAsyncDriverElement::ScrollToEnd

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 908 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::ScrollToEnd()
```

AST · строки 908–911

```
910 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936095"></a>

## FEmptyAsyncDriverElement::ScrollToEnd

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 913 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::ScrollToEnd(float Amount)
```

AST · строки 913–916

```
915 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936096"></a>

## FEmptyAsyncDriverElement::ScrollToEndUntil

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 918 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::ScrollToEndUntil(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & DesiredElementLocator)
```

AST · строки 918–921

```
920 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936097"></a>

## FEmptyAsyncDriverElement::Type

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 923 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::Type(const TCHAR * Text)
```

AST · строки 923–926

```
925 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936098"></a>

## FEmptyAsyncDriverElement::Type

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 928 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::Type(FString Text)
```

AST · строки 928–931

```
930 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936099"></a>

## FEmptyAsyncDriverElement::Type

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 933 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::Type(FKey Key)
```

AST · строки 933–936

```
935 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936100"></a>

## FEmptyAsyncDriverElement::Type

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 938 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::Type(TCHAR Character)
```

AST · строки 938–941

```
940 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936101"></a>

## FEmptyAsyncDriverElement::Type

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 943 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::Type(const TArray<FKey> & Keys)
```

AST · строки 943–946

```
945 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936102"></a>

## FEmptyAsyncDriverElement::TypeChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 948 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::TypeChord(FKey Key1,FKey Key2)
```

AST · строки 948–951

```
950 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936103"></a>

## FEmptyAsyncDriverElement::TypeChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 953 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::TypeChord(FKey Key1,TCHAR Character)
```

AST · строки 953–956

```
955 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936104"></a>

## FEmptyAsyncDriverElement::TypeChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 958 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::TypeChord(FKey Key1,FKey Key2,FKey Key3)
```

AST · строки 958–961

```
960 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936105"></a>

## FEmptyAsyncDriverElement::TypeChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 963 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::TypeChord(FKey Key1,FKey Key2,TCHAR Character)
```

AST · строки 963–966

```
965 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936106"></a>

## FEmptyAsyncDriverElement::Press

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 968 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::Press(TCHAR Character)
```

AST · строки 968–971

```
970 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936107"></a>

## FEmptyAsyncDriverElement::Press

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 973 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::Press(FKey Key)
```

AST · строки 973–976

```
975 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936108"></a>

## FEmptyAsyncDriverElement::Press

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 978 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::Press(EMouseButtons::Type MouseButton)
```

AST · строки 978–981

```
980 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936109"></a>

## FEmptyAsyncDriverElement::PressChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 983 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::PressChord(FKey Key1,FKey Key2)
```

AST · строки 983–986

```
985 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936110"></a>

## FEmptyAsyncDriverElement::PressChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 988 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::PressChord(FKey Key1,TCHAR Character)
```

AST · строки 988–991

```
990 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936111"></a>

## FEmptyAsyncDriverElement::PressChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 993 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::PressChord(FKey Key1,FKey Key2,FKey Key3)
```

AST · строки 993–996

```
995 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936112"></a>

## FEmptyAsyncDriverElement::PressChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 998 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::PressChord(FKey Key1,FKey Key2,TCHAR Character)
```

AST · строки 998–1001

```
1000 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936113"></a>

## FEmptyAsyncDriverElement::Release

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1003 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::Release(TCHAR Character)
```

AST · строки 1003–1006

```
1005 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936114"></a>

## FEmptyAsyncDriverElement::Release

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1008 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::Release(FKey Key)
```

AST · строки 1008–1011

```
1010 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936115"></a>

## FEmptyAsyncDriverElement::Release

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1013 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::Release(EMouseButtons::Type MouseButton)
```

AST · строки 1013–1016

```
1015 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936116"></a>

## FEmptyAsyncDriverElement::ReleaseChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1018 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::ReleaseChord(FKey Key1,FKey Key2)
```

AST · строки 1018–1021

```
1020 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936117"></a>

## FEmptyAsyncDriverElement::ReleaseChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1023 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::ReleaseChord(FKey Key1,TCHAR Character)
```

AST · строки 1023–1026

```
1025 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936118"></a>

## FEmptyAsyncDriverElement::ReleaseChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1028 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::ReleaseChord(FKey Key1,FKey Key2,FKey Key3)
```

AST · строки 1028–1031

```
1030 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936119"></a>

## FEmptyAsyncDriverElement::ReleaseChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1033 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::ReleaseChord(FKey Key1,FKey Key2,TCHAR Character)
```

AST · строки 1033–1036

```
1035 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936120"></a>

## FEmptyAsyncDriverElement::Focus

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1038 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::Focus()
```

AST · строки 1038–1041

```
1040 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936121"></a>

## FEmptyAsyncDriverElement::Focus

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1043 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::Focus(uint32 UserFocus)
```

AST · строки 1043–1046

```
1045 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936122"></a>

## FEmptyAsyncDriverElement::CanFocus

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1048 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::CanFocus() const
```

AST · строки 1048–1051

```
1050 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936123"></a>

## FEmptyAsyncDriverElement::IsFocused

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1053 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::IsFocused() const
```

AST · строки 1053–1056

```
1055 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936124"></a>

## FEmptyAsyncDriverElement::IsFocused

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1058 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::IsFocused(uint32 UserIndex) const
```

AST · строки 1058–1061

```
1060 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936125"></a>

## FEmptyAsyncDriverElement::HasFocusedDescendants

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1063 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::HasFocusedDescendants() const
```

AST · строки 1063–1066

```
1065 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936126"></a>

## FEmptyAsyncDriverElement::HasFocusedDescendants

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1068 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::HasFocusedDescendants(uint32 UserIndex) const
```

AST · строки 1068–1071

```
1070 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936127"></a>

## FEmptyAsyncDriverElement::Exists

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1073 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::Exists() const
```

AST · строки 1073–1076

```
1075 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936128"></a>

## FEmptyAsyncDriverElement::IsVisible

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1078 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::IsVisible() const
```

AST · строки 1078–1081

```
1080 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936129"></a>

## FEmptyAsyncDriverElement::IsChecked

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1083 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::IsChecked() const
```

AST · строки 1083–1086

```
1085 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936130"></a>

## FEmptyAsyncDriverElement::IsInteractable

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1088 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::IsInteractable() const
```

AST · строки 1088–1091

```
1090 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936131"></a>

## FEmptyAsyncDriverElement::IsScrollable

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1093 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::IsScrollable() const
```

AST · строки 1093–1096

```
1095 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936132"></a>

## FEmptyAsyncDriverElement::IsScrolledToBeginning

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1098 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::IsScrolledToBeginning() const
```

AST · строки 1098–1101

```
1100 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936133"></a>

## FEmptyAsyncDriverElement::IsScrolledToEnd

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1103 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::IsScrolledToEnd() const
```

AST · строки 1103–1106

```
1105 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936134"></a>

## FEmptyAsyncDriverElement::IsHovered

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1108 · function

```
TAsyncResult<bool> FEmptyAsyncDriverElement::IsHovered() const
```

AST · строки 1108–1111

```
1110 Возвращает TAsyncResult<bool>(false)
```

<a id="sym-936135"></a>

## FEmptyAsyncDriverElement::GetAbsolutePosition

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1113 · function

```
TAsyncResult<FVector2D> FEmptyAsyncDriverElement::GetAbsolutePosition() const
```

AST · строки 1113–1116

```
1115 Возвращает TAsyncResult<FVector2D>(FVector2D(0, 0))
```

<a id="sym-936136"></a>

## FEmptyAsyncDriverElement::GetSize

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1118 · function

```
TAsyncResult<FVector2D> FEmptyAsyncDriverElement::GetSize() const
```

AST · строки 1118–1121

```
1120 Возвращает TAsyncResult<FVector2D>(FVector2D(0, 0))
```

<a id="sym-936137"></a>

## FEmptyAsyncDriverElement::GetText

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1123 · function

```
TAsyncResult<FText> FEmptyAsyncDriverElement::GetText() const
```

AST · строки 1123–1126

```
1125 Возвращает TAsyncResult<FText>(FText::GetEmpty())
```

<a id="sym-936138"></a>

## FEmptyAsyncDriverElement::Locate

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1128 · function

```
void FEmptyAsyncDriverElement::Locate(TArray<TSharedRef<IApplicationElement>> & OutElements) const
```

AST · строки 1128–1131

```
1129 Пустое тело функции.
```

<a id="sym-936139"></a>

## FEmptyAsyncDriverElement::ToDebugString

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1133 · function

```
FString FEmptyAsyncDriverElement::ToDebugString() const
```

Возвращает результат TEXT с аргументами "Empty Driver Element". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1133–1136

```
1135 Возвращает TEXT("Empty Driver Element")
```

<a id="sym-936140"></a>

## FEmptyAsyncDriverElement::FEmptyAsyncDriverElement

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1140 · function

```
FEmptyAsyncDriverElement::FEmptyAsyncDriverElement()
```

AST · строки 1140–1141

```
1141 Пустое тело функции.
```

<a id="sym-936141"></a>

## FEmptyAsyncDriverElementFactory::Create

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1149 · function

```
TSharedRef<IAsyncDriverElement,ESPMode::ThreadSafe> FEmptyAsyncDriverElementFactory::Create()
```

AST · строки 1149–1152

```
1151 Возвращает MakeShareable(new FEmptyAsyncDriverElement())
```

<a id="sym-936142"></a>

## FDriverElementCollection::~FDriverElementCollection

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1160 · function

```
FDriverElementCollection::~FDriverElementCollection()
```

AST · строки 1160–1161

```
1161 Пустое тело функции.
```

<a id="sym-936143"></a>

## FDriverElementCollection::GetElements

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1163 · function

```
TArray<TSharedRef<IDriverElement,ESPMode::ThreadSafe>> FDriverElementCollection::GetElements()
```

AST · строки 1163–1182

```
1165 Если (IsInGameThread())
1167   Возвращает InternalGetElement()
1170 Объявляет — const TSharedRef<FDriverElementCollection, ESPMode::ThreadSafe> LocalThis = SharedThis(this);
1171 Объявляет — const TSharedRef<TPromise<TArray<TSharedRef<IDriverElement, ESPMode::ThreadSafe>>>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<TArray<TSharedRef<IDriverElement, ESPMode::ThreadSafe>>>());
1173 Вызывает AsyncTask( ENamedThreads::GameThread, [LocalThis, Promise]() { Promise->SetValue(LocalThis->InternalGetElement()); } )
1181 Возвращает Promise->GetFuture().Get()
```

<a id="sym-936144"></a>

## FDriverElementCollection::GetElements::__anon2baf03c71202

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1176 · function

```
FDriverElementCollection::GetElements::__anon2baf03c71202()
```

Лямбда AST · строки 1176–1178

```
1175 Захват лямбды — [LocalThis, Promise]
1177 Вызывает Promise->SetValue(LocalThis->InternalGetElement())
```

<a id="sym-936145"></a>

## FDriverElementCollection::InternalGetElement

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1186 · function

```
TArray<TSharedRef<IDriverElement,ESPMode::ThreadSafe>> FDriverElementCollection::InternalGetElement()
```

AST · строки 1186–1203

```
1188 Вызывает check(IsInGameThread())
1190 Объявляет — TArray<TSharedRef<IApplicationElement>> AppElements;
1191 Вызывает ElementLocator->Locate(AppElements)
1193 Объявляет — TArray<TSharedRef<IDriverElement, ESPMode::ThreadSafe>> DriverElements;
1195 Цикл — for (int32 Index = 0; Index < AppElements.Num(); ++Index)
1197   Вызывает DriverElements.Add(FDriverElementFactory::Create( Driver, AppElements[Index]->CreateLocator()))
1202 Возвращает DriverElements
```

<a id="sym-936146"></a>

## FDriverElementCollection::FDriverElementCollection

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1207 · function

```
FDriverElementCollection::FDriverElementCollection(const TSharedRef<FAutomationDriver,ESPMode::ThreadSafe> & InDriver,const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & InElementLocator)
```

AST · строки 1207–1212

```
1210 Инициализирует — : Driver(InDriver) , ElementLocator(InElementLocator)
1212 Пустое тело функции.
```

<a id="sym-936147"></a>

## FDriverElementCollectionFactory::Create

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1222 · function

```
TSharedRef<IDriverElementCollection,ESPMode::ThreadSafe> FDriverElementCollectionFactory::Create(const TSharedRef<FAutomationDriver,ESPMode::ThreadSafe> & Driver,const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

AST · строки 1222–1229

```
1226 Возвращает MakeShareable(new FDriverElementCollection( Driver, ElementLocator))
```

<a id="sym-936148"></a>

## FDriverElement::~FDriverElement

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1237 · function

```
FDriverElement::~FDriverElement()
```

AST · строки 1237–1238

```
1238 Пустое тело функции.
```

<a id="sym-936149"></a>

## FDriverElement::Hover

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1240 · function

```
bool FDriverElement::Hover()
```

AST · строки 1240–1245

```
1242 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1243 Вызывает Sequence->Actions().MoveToElement(SharedThis(this))
1244 Возвращает Sequence->Perform()
```

<a id="sym-936150"></a>

## FDriverElement::Click

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1247 · function

```
bool FDriverElement::Click(EMouseButtons::Type MouseButton)
```

AST · строки 1247–1252

```
1249 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1250 Вызывает Sequence->Actions().Click(SharedThis(this), MouseButton)
1251 Возвращает Sequence->Perform()
```

<a id="sym-936151"></a>

## FDriverElement::Click

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1254 · function

```
bool FDriverElement::Click()
```

AST · строки 1254–1259

```
1256 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1257 Вызывает Sequence->Actions().Click(SharedThis(this), EMouseButtons::Left)
1258 Возвращает Sequence->Perform()
```

<a id="sym-936152"></a>

## FDriverElement::DoubleClick

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1261 · function

```
bool FDriverElement::DoubleClick()
```

AST · строки 1261–1266

```
1263 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1264 Вызывает Sequence->Actions().DoubleClick(SharedThis(this), EMouseButtons::Left)
1265 Возвращает Sequence->Perform()
```

<a id="sym-936153"></a>

## FDriverElement::DoubleClick

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1268 · function

```
bool FDriverElement::DoubleClick(EMouseButtons::Type MouseButton)
```

AST · строки 1268–1273

```
1270 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1271 Вызывает Sequence->Actions().DoubleClick(SharedThis(this), MouseButton)
1272 Возвращает Sequence->Perform()
```

<a id="sym-936154"></a>

## FDriverElement::ScrollBy

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1275 · function

```
bool FDriverElement::ScrollBy(float Delta)
```

AST · строки 1275–1280

```
1277 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1278 Вызывает Sequence->Actions().ScrollBy(SharedThis(this), Delta)
1279 Возвращает Sequence->Perform()
```

<a id="sym-936155"></a>

## FDriverElement::ScrollToBeginning

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1282 · function

```
bool FDriverElement::ScrollToBeginning()
```

AST · строки 1282–1287

```
1284 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1285 Вызывает Sequence->Actions().ScrollToBeginning(SharedThis(this))
1286 Возвращает Sequence->Perform()
```

<a id="sym-936156"></a>

## FDriverElement::ScrollToBeginning

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1289 · function

```
bool FDriverElement::ScrollToBeginning(float Amount)
```

AST · строки 1289–1294

```
1291 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1292 Вызывает Sequence->Actions().ScrollToBeginning(SharedThis(this), Amount)
1293 Возвращает Sequence->Perform()
```

<a id="sym-936157"></a>

## FDriverElement::ScrollToBeginningUntil

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1296 · function

```
bool FDriverElement::ScrollToBeginningUntil(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & DesiredElementLocator)
```

AST · строки 1296–1301

```
1298 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1299 Вызывает Sequence->Actions().ScrollToBeginningUntil(SharedThis(this), DesiredElementLocator)
1300 Возвращает Sequence->Perform()
```

<a id="sym-936158"></a>

## FDriverElement::ScrollToEnd

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1303 · function

```
bool FDriverElement::ScrollToEnd()
```

AST · строки 1303–1308

```
1305 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1306 Вызывает Sequence->Actions().ScrollToEnd(SharedThis(this))
1307 Возвращает Sequence->Perform()
```

<a id="sym-936159"></a>

## FDriverElement::ScrollToEnd

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1310 · function

```
bool FDriverElement::ScrollToEnd(float Amount)
```

AST · строки 1310–1315

```
1312 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1313 Вызывает Sequence->Actions().ScrollToEnd(SharedThis(this), Amount)
1314 Возвращает Sequence->Perform()
```

<a id="sym-936160"></a>

## FDriverElement::ScrollToEndUntil

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1317 · function

```
bool FDriverElement::ScrollToEndUntil(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & DesiredElementLocator)
```

AST · строки 1317–1322

```
1319 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1320 Вызывает Sequence->Actions().ScrollToEndUntil(SharedThis(this), DesiredElementLocator)
1321 Возвращает Sequence->Perform()
```

<a id="sym-936161"></a>

## FDriverElement::Type

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1324 · function

```
bool FDriverElement::Type(const TCHAR * Text)
```

AST · строки 1324–1329

```
1326 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1327 Вызывает Sequence->Actions().Type(SharedThis(this), FString(Text))
1328 Возвращает Sequence->Perform()
```

<a id="sym-936162"></a>

## FDriverElement::Type

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1331 · function

```
bool FDriverElement::Type(FString Text)
```

AST · строки 1331–1336

```
1333 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1334 Вызывает Sequence->Actions().Type(SharedThis(this), MoveTemp(Text))
1335 Возвращает Sequence->Perform()
```

<a id="sym-936163"></a>

## FDriverElement::Type

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1338 · function

```
bool FDriverElement::Type(FKey Key)
```

AST · строки 1338–1343

```
1340 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1341 Вызывает Sequence->Actions().Type(SharedThis(this), Key)
1342 Возвращает Sequence->Perform()
```

<a id="sym-936164"></a>

## FDriverElement::Type

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1345 · function

```
bool FDriverElement::Type(TCHAR Character)
```

AST · строки 1345–1350

```
1347 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1348 Вызывает Sequence->Actions().Type(SharedThis(this), Character)
1349 Возвращает Sequence->Perform()
```

<a id="sym-936165"></a>

## FDriverElement::Type

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1352 · function

```
bool FDriverElement::Type(const TArray<FKey> & Keys)
```

AST · строки 1352–1357

```
1354 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1355 Вызывает Sequence->Actions().Type(SharedThis(this), Keys)
1356 Возвращает Sequence->Perform()
```

<a id="sym-936166"></a>

## FDriverElement::TypeChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1359 · function

```
bool FDriverElement::TypeChord(FKey Key1,FKey Key2)
```

AST · строки 1359–1364

```
1361 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1362 Вызывает Sequence->Actions().TypeChord(SharedThis(this), Key1, Key2)
1363 Возвращает Sequence->Perform()
```

<a id="sym-936167"></a>

## FDriverElement::TypeChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1366 · function

```
bool FDriverElement::TypeChord(FKey Key1,TCHAR Character)
```

AST · строки 1366–1371

```
1368 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1369 Вызывает Sequence->Actions().TypeChord(SharedThis(this), Key1, Character)
1370 Возвращает Sequence->Perform()
```

<a id="sym-936168"></a>

## FDriverElement::TypeChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1373 · function

```
bool FDriverElement::TypeChord(FKey Key1,FKey Key2,FKey Key3)
```

AST · строки 1373–1378

```
1375 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1376 Вызывает Sequence->Actions().TypeChord(SharedThis(this), Key1, Key2, Key3)
1377 Возвращает Sequence->Perform()
```

<a id="sym-936169"></a>

## FDriverElement::TypeChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1380 · function

```
bool FDriverElement::TypeChord(FKey Key1,FKey Key2,TCHAR Character)
```

AST · строки 1380–1385

```
1382 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1383 Вызывает Sequence->Actions().TypeChord(SharedThis(this), Key1, Key2, Character)
1384 Возвращает Sequence->Perform()
```

<a id="sym-936170"></a>

## FDriverElement::Press

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1387 · function

```
bool FDriverElement::Press(TCHAR Character)
```

AST · строки 1387–1392

```
1389 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1390 Вызывает Sequence->Actions().Press(SharedThis(this), Character)
1391 Возвращает Sequence->Perform()
```

<a id="sym-936171"></a>

## FDriverElement::Press

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1394 · function

```
bool FDriverElement::Press(FKey Key)
```

AST · строки 1394–1399

```
1396 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1397 Вызывает Sequence->Actions().Press(SharedThis(this), Key)
1398 Возвращает Sequence->Perform()
```

<a id="sym-936172"></a>

## FDriverElement::Press

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1401 · function

```
bool FDriverElement::Press(EMouseButtons::Type MouseButton)
```

AST · строки 1401–1406

```
1403 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1404 Вызывает Sequence->Actions().Press(SharedThis(this), MouseButton)
1405 Возвращает Sequence->Perform()
```

<a id="sym-936173"></a>

## FDriverElement::PressChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1408 · function

```
bool FDriverElement::PressChord(FKey Key1,FKey Key2)
```

AST · строки 1408–1413

```
1410 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1411 Вызывает Sequence->Actions().PressChord(SharedThis(this), Key1, Key2)
1412 Возвращает Sequence->Perform()
```

<a id="sym-936174"></a>

## FDriverElement::PressChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1415 · function

```
bool FDriverElement::PressChord(FKey Key1,TCHAR Character)
```

AST · строки 1415–1420

```
1417 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1418 Вызывает Sequence->Actions().PressChord(SharedThis(this), Key1, Character)
1419 Возвращает Sequence->Perform()
```

<a id="sym-936175"></a>

## FDriverElement::PressChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1422 · function

```
bool FDriverElement::PressChord(FKey Key1,FKey Key2,FKey Key3)
```

AST · строки 1422–1427

```
1424 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1425 Вызывает Sequence->Actions().PressChord(SharedThis(this), Key1, Key2, Key3)
1426 Возвращает Sequence->Perform()
```

<a id="sym-936176"></a>

## FDriverElement::PressChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1429 · function

```
bool FDriverElement::PressChord(FKey Key1,FKey Key2,TCHAR Character)
```

AST · строки 1429–1434

```
1431 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1432 Вызывает Sequence->Actions().PressChord(SharedThis(this), Key1, Key2, Character)
1433 Возвращает Sequence->Perform()
```

<a id="sym-936177"></a>

## FDriverElement::Release

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1436 · function

```
bool FDriverElement::Release(TCHAR Character)
```

AST · строки 1436–1441

```
1438 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1439 Вызывает Sequence->Actions().Release(SharedThis(this), Character)
1440 Возвращает Sequence->Perform()
```

<a id="sym-936178"></a>

## FDriverElement::Release

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1443 · function

```
bool FDriverElement::Release(FKey Key)
```

AST · строки 1443–1448

```
1445 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1446 Вызывает Sequence->Actions().Release(SharedThis(this), Key)
1447 Возвращает Sequence->Perform()
```

<a id="sym-936179"></a>

## FDriverElement::Release

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1450 · function

```
bool FDriverElement::Release(EMouseButtons::Type MouseButton)
```

AST · строки 1450–1455

```
1452 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1453 Вызывает Sequence->Actions().Release(SharedThis(this), MouseButton)
1454 Возвращает Sequence->Perform()
```

<a id="sym-936180"></a>

## FDriverElement::ReleaseChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1457 · function

```
bool FDriverElement::ReleaseChord(FKey Key1,FKey Key2)
```

AST · строки 1457–1462

```
1459 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1460 Вызывает Sequence->Actions().ReleaseChord(SharedThis(this), Key1, Key2)
1461 Возвращает Sequence->Perform()
```

<a id="sym-936181"></a>

## FDriverElement::ReleaseChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1464 · function

```
bool FDriverElement::ReleaseChord(FKey Key1,TCHAR Character)
```

AST · строки 1464–1469

```
1466 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1467 Вызывает Sequence->Actions().ReleaseChord(SharedThis(this), Key1, Character)
1468 Возвращает Sequence->Perform()
```

<a id="sym-936182"></a>

## FDriverElement::ReleaseChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1471 · function

```
bool FDriverElement::ReleaseChord(FKey Key1,FKey Key2,FKey Key3)
```

AST · строки 1471–1476

```
1473 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1474 Вызывает Sequence->Actions().ReleaseChord(SharedThis(this), Key1, Key2, Key3)
1475 Возвращает Sequence->Perform()
```

<a id="sym-936183"></a>

## FDriverElement::ReleaseChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1478 · function

```
bool FDriverElement::ReleaseChord(FKey Key1,FKey Key2,TCHAR Character)
```

AST · строки 1478–1483

```
1480 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1481 Вызывает Sequence->Actions().ReleaseChord(SharedThis(this), Key1, Key2, Character)
1482 Возвращает Sequence->Perform()
```

<a id="sym-936184"></a>

## FDriverElement::Focus

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1485 · function

```
bool FDriverElement::Focus()
```

AST · строки 1485–1490

```
1487 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1488 Вызывает Sequence->Actions().Focus(SharedThis(this))
1489 Возвращает Sequence->Perform()
```

<a id="sym-936185"></a>

## FDriverElement::Focus

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1492 · function

```
bool FDriverElement::Focus(uint32 UserIndex)
```

AST · строки 1492–1497

```
1494 Объявляет — TSharedRef<IDriverSequence, ESPMode::ThreadSafe> Sequence = Driver->CreateSequence();
1495 Вызывает Sequence->Actions().Focus(SharedThis(this), UserIndex)
1496 Возвращает Sequence->Perform()
```

<a id="sym-936186"></a>

## FDriverElement::CanFocus

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1499 · function

```
bool FDriverElement::CanFocus() const
```

AST · строки 1499–1518

```
1501 Если (IsInGameThread())
1503   Возвращает FDriverElementExtensions::CanFocus(ElementLocator)
1506 Объявляет — const TSharedRef<TPromise<bool>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<bool>());
1507 Объявляет — const TSharedRef<IElementLocator, ESPMode::ThreadSafe> Locator = ElementLocator;
1509 Вызывает AsyncTask( ENamedThreads::GameThread, [Locator, Promise]() { Promise->SetValue(FDriverElementExtensions::CanFocus(Locator)); } )
1517 Возвращает Promise->GetFuture().Get()
```

<a id="sym-936187"></a>

## FDriverElement::CanFocus::__anon2baf03c71302

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1512 · function

```
FDriverElement::CanFocus::__anon2baf03c71302()
```

Лямбда AST · строки 1512–1514

```
1511 Захват лямбды — [Locator, Promise]
1513 Вызывает Promise->SetValue(FDriverElementExtensions::CanFocus(Locator))
```

<a id="sym-936188"></a>

## FDriverElement::IsFocused

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1520 · function

```
bool FDriverElement::IsFocused() const
```

AST · строки 1520–1539

```
1522 Если (IsInGameThread())
1524   Возвращает FDriverElementExtensions::IsFocused(ElementLocator)
1527 Объявляет — const TSharedRef<TPromise<bool>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<bool>());
1528 Объявляет — const TSharedRef<IElementLocator, ESPMode::ThreadSafe> Locator = ElementLocator;
1530 Вызывает AsyncTask( ENamedThreads::GameThread, [Locator, Promise]() { Promise->SetValue(FDriverElementExtensions::IsFocused(Locator)); } )
1538 Возвращает Promise->GetFuture().Get()
```

<a id="sym-936189"></a>

## FDriverElement::IsFocused::__anon2baf03c71402

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1533 · function

```
FDriverElement::IsFocused::__anon2baf03c71402()
```

Лямбда AST · строки 1533–1535

```
1532 Захват лямбды — [Locator, Promise]
1534 Вызывает Promise->SetValue(FDriverElementExtensions::IsFocused(Locator))
```

<a id="sym-936190"></a>

## FDriverElement::IsFocused

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1541 · function

```
bool FDriverElement::IsFocused(uint32 UserIndex) const
```

AST · строки 1541–1560

```
1543 Если (IsInGameThread())
1545   Возвращает FDriverElementExtensions::IsFocused(ElementLocator, UserIndex)
1548 Объявляет — const TSharedRef<TPromise<bool>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<bool>());
1549 Объявляет — const TSharedRef<IElementLocator, ESPMode::ThreadSafe> Locator = ElementLocator;
1551 Вызывает AsyncTask( ENamedThreads::GameThread, [Locator, UserIndex, Promise]() { Promise->SetValue(FDriverElementExtensions::IsFocused(Locator, UserIndex)); } )
1559 Возвращает Promise->GetFuture().Get()
```

<a id="sym-936191"></a>

## FDriverElement::IsFocused::__anon2baf03c71502

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1554 · function

```
FDriverElement::IsFocused::__anon2baf03c71502()
```

Лямбда AST · строки 1554–1556

```
1553 Захват лямбды — [Locator, UserIndex, Promise]
1555 Вызывает Promise->SetValue(FDriverElementExtensions::IsFocused(Locator, UserIndex))
```

<a id="sym-936192"></a>

## FDriverElement::HasFocusedDescendants

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1562 · function

```
bool FDriverElement::HasFocusedDescendants() const
```

AST · строки 1562–1581

```
1564 Если (IsInGameThread())
1566   Возвращает FDriverElementExtensions::HasFocusedDescendants(ElementLocator)
1569 Объявляет — const TSharedRef<TPromise<bool>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<bool>());
1570 Объявляет — const TSharedRef<IElementLocator, ESPMode::ThreadSafe> Locator = ElementLocator;
1572 Вызывает AsyncTask( ENamedThreads::GameThread, [Locator, Promise]() { Promise->SetValue(FDriverElementExtensions::HasFocusedDescendants(Locator)); } )
1580 Возвращает Promise->GetFuture().Get()
```

<a id="sym-936193"></a>

## FDriverElement::HasFocusedDescendants::__anon2baf03c71602

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1575 · function

```
FDriverElement::HasFocusedDescendants::__anon2baf03c71602()
```

Лямбда AST · строки 1575–1577

```
1574 Захват лямбды — [Locator, Promise]
1576 Вызывает Promise->SetValue(FDriverElementExtensions::HasFocusedDescendants(Locator))
```

<a id="sym-936194"></a>

## FDriverElement::HasFocusedDescendants

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1583 · function

```
bool FDriverElement::HasFocusedDescendants(uint32 UserIndex) const
```

AST · строки 1583–1602

```
1585 Если (IsInGameThread())
1587   Возвращает FDriverElementExtensions::HasFocusedDescendants(ElementLocator, UserIndex)
1590 Объявляет — const TSharedRef<TPromise<bool>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<bool>());
1591 Объявляет — const TSharedRef<IElementLocator, ESPMode::ThreadSafe> Locator = ElementLocator;
1593 Вызывает AsyncTask( ENamedThreads::GameThread, [Locator, UserIndex, Promise]() { Promise->SetValue(FDriverElementExtensions::HasFocusedDescendants(Locator, UserIndex)); } )
1601 Возвращает Promise->GetFuture().Get()
```

<a id="sym-936195"></a>

## FDriverElement::HasFocusedDescendants::__anon2baf03c71702

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1596 · function

```
FDriverElement::HasFocusedDescendants::__anon2baf03c71702()
```

Лямбда AST · строки 1596–1598

```
1595 Захват лямбды — [Locator, UserIndex, Promise]
1597 Вызывает Promise->SetValue(FDriverElementExtensions::HasFocusedDescendants(Locator, UserIndex))
```

<a id="sym-936196"></a>

## FDriverElement::Exists

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1604 · function

```
bool FDriverElement::Exists() const
```

AST · строки 1604–1623

```
1606 Если (IsInGameThread())
1608   Возвращает FDriverElementExtensions::Exists(ElementLocator)
1611 Объявляет — const TSharedRef<TPromise<bool>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<bool>());
1612 Объявляет — const TSharedRef<IElementLocator, ESPMode::ThreadSafe> Locator = ElementLocator;
1614 Вызывает AsyncTask( ENamedThreads::GameThread, [Locator, Promise]() { Promise->SetValue(FDriverElementExtensions::Exists(Locator)); } )
1622 Возвращает Promise->GetFuture().Get()
```

<a id="sym-936197"></a>

## FDriverElement::Exists::__anon2baf03c71802

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1617 · function

```
FDriverElement::Exists::__anon2baf03c71802()
```

Лямбда AST · строки 1617–1619

```
1616 Захват лямбды — [Locator, Promise]
1618 Вызывает Promise->SetValue(FDriverElementExtensions::Exists(Locator))
```

<a id="sym-936198"></a>

## FDriverElement::IsVisible

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1625 · function

```
bool FDriverElement::IsVisible() const
```

AST · строки 1625–1644

```
1627 Если (IsInGameThread())
1629   Возвращает FDriverElementExtensions::IsVisible(ElementLocator)
1632 Объявляет — const TSharedRef<TPromise<bool>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<bool>());
1633 Объявляет — const TSharedRef<IElementLocator, ESPMode::ThreadSafe> Locator = ElementLocator;
1635 Вызывает AsyncTask( ENamedThreads::GameThread, [Locator, Promise]() { Promise->SetValue(FDriverElementExtensions::IsVisible(Locator)); } )
1643 Возвращает Promise->GetFuture().Get()
```

<a id="sym-936199"></a>

## FDriverElement::IsVisible::__anon2baf03c71902

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1638 · function

```
FDriverElement::IsVisible::__anon2baf03c71902()
```

Лямбда AST · строки 1638–1640

```
1637 Захват лямбды — [Locator, Promise]
1639 Вызывает Promise->SetValue(FDriverElementExtensions::IsVisible(Locator))
```

<a id="sym-936200"></a>

## FDriverElement::IsChecked

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1646 · function

```
bool FDriverElement::IsChecked() const
```

AST · строки 1646–1665

```
1648 Если (IsInGameThread())
1650   Возвращает FDriverElementExtensions::IsChecked(ElementLocator)
1653 Объявляет — const TSharedRef<TPromise<bool>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<bool>());
1654 Объявляет — const TSharedRef<IElementLocator, ESPMode::ThreadSafe> Locator = ElementLocator;
1656 Вызывает AsyncTask( ENamedThreads::GameThread, [Locator, Promise]() { Promise->SetValue(FDriverElementExtensions::IsChecked(Locator)); } )
1664 Возвращает Promise->GetFuture().Get()
```

<a id="sym-936201"></a>

## FDriverElement::IsChecked::__anon2baf03c71a02

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1659 · function

```
FDriverElement::IsChecked::__anon2baf03c71a02()
```

Лямбда AST · строки 1659–1661

```
1658 Захват лямбды — [Locator, Promise]
1660 Вызывает Promise->SetValue(FDriverElementExtensions::IsChecked(Locator))
```

<a id="sym-936202"></a>

## FDriverElement::IsInteractable

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1667 · function

```
bool FDriverElement::IsInteractable() const
```

AST · строки 1667–1686

```
1669 Если (IsInGameThread())
1671   Возвращает FDriverElementExtensions::IsInteractable(ElementLocator)
1674 Объявляет — const TSharedRef<TPromise<bool>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<bool>());
1675 Объявляет — const TSharedRef<IElementLocator, ESPMode::ThreadSafe> Locator = ElementLocator;
1677 Вызывает AsyncTask( ENamedThreads::GameThread, [Locator, Promise]() { Promise->SetValue(FDriverElementExtensions::IsInteractable(Locator)); } )
1685 Возвращает Promise->GetFuture().Get()
```

<a id="sym-936203"></a>

## FDriverElement::IsInteractable::__anon2baf03c71b02

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1680 · function

```
FDriverElement::IsInteractable::__anon2baf03c71b02()
```

Лямбда AST · строки 1680–1682

```
1679 Захват лямбды — [Locator, Promise]
1681 Вызывает Promise->SetValue(FDriverElementExtensions::IsInteractable(Locator))
```

<a id="sym-936204"></a>

## FDriverElement::IsScrollable

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1688 · function

```
bool FDriverElement::IsScrollable() const
```

AST · строки 1688–1707

```
1690 Если (IsInGameThread())
1692   Возвращает FDriverElementExtensions::IsScrollable(ElementLocator)
1695 Объявляет — const TSharedRef<TPromise<bool>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<bool>());
1696 Объявляет — const TSharedRef<IElementLocator, ESPMode::ThreadSafe> Locator = ElementLocator;
1698 Вызывает AsyncTask( ENamedThreads::GameThread, [Locator, Promise]() { Promise->SetValue(FDriverElementExtensions::IsScrollable(Locator)); } )
1706 Возвращает Promise->GetFuture().Get()
```

<a id="sym-936205"></a>

## FDriverElement::IsScrollable::__anon2baf03c71c02

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1701 · function

```
FDriverElement::IsScrollable::__anon2baf03c71c02()
```

Лямбда AST · строки 1701–1703

```
1700 Захват лямбды — [Locator, Promise]
1702 Вызывает Promise->SetValue(FDriverElementExtensions::IsScrollable(Locator))
```

<a id="sym-936206"></a>

## FDriverElement::IsScrolledToBeginning

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1709 · function

```
bool FDriverElement::IsScrolledToBeginning() const
```

AST · строки 1709–1728

```
1711 Если (IsInGameThread())
1713   Возвращает FDriverElementExtensions::IsScrolledToBeginning(ElementLocator)
1716 Объявляет — const TSharedRef<TPromise<bool>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<bool>());
1717 Объявляет — const TSharedRef<IElementLocator, ESPMode::ThreadSafe> Locator = ElementLocator;
1719 Вызывает AsyncTask( ENamedThreads::GameThread, [Locator, Promise]() { Promise->SetValue(FDriverElementExtensions::IsScrolledToBeginning(Locator)); } )
1727 Возвращает Promise->GetFuture().Get()
```

<a id="sym-936207"></a>

## FDriverElement::IsScrolledToBeginning::__anon2baf03c71d02

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1722 · function

```
FDriverElement::IsScrolledToBeginning::__anon2baf03c71d02()
```

Лямбда AST · строки 1722–1724

```
1721 Захват лямбды — [Locator, Promise]
1723 Вызывает Promise->SetValue(FDriverElementExtensions::IsScrolledToBeginning(Locator))
```

<a id="sym-936208"></a>

## FDriverElement::IsScrolledToEnd

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1730 · function

```
bool FDriverElement::IsScrolledToEnd() const
```

AST · строки 1730–1749

```
1732 Если (IsInGameThread())
1734   Возвращает FDriverElementExtensions::IsScrolledToEnd(ElementLocator)
1737 Объявляет — const TSharedRef<TPromise<bool>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<bool>());
1738 Объявляет — const TSharedRef<IElementLocator, ESPMode::ThreadSafe> Locator = ElementLocator;
1740 Вызывает AsyncTask( ENamedThreads::GameThread, [Locator, Promise]() { Promise->SetValue(FDriverElementExtensions::IsScrolledToEnd(Locator)); } )
1748 Возвращает Promise->GetFuture().Get()
```

<a id="sym-936209"></a>

## FDriverElement::IsScrolledToEnd::__anon2baf03c71e02

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1743 · function

```
FDriverElement::IsScrolledToEnd::__anon2baf03c71e02()
```

Лямбда AST · строки 1743–1745

```
1742 Захват лямбды — [Locator, Promise]
1744 Вызывает Promise->SetValue(FDriverElementExtensions::IsScrolledToEnd(Locator))
```

<a id="sym-936210"></a>

## FDriverElement::IsHovered

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1751 · function

```
bool FDriverElement::IsHovered() const
```

AST · строки 1751–1770

```
1753 Если (IsInGameThread())
1755   Возвращает FDriverElementExtensions::IsHovered(ElementLocator)
1758 Объявляет — const TSharedRef<TPromise<bool>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<bool>());
1759 Объявляет — const TSharedRef<IElementLocator, ESPMode::ThreadSafe> Locator = ElementLocator;
1761 Вызывает AsyncTask( ENamedThreads::GameThread, [Locator, Promise]() { Promise->SetValue(FDriverElementExtensions::IsHovered(Locator)); } )
1769 Возвращает Promise->GetFuture().Get()
```

<a id="sym-936211"></a>

## FDriverElement::IsHovered::__anon2baf03c71f02

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1764 · function

```
FDriverElement::IsHovered::__anon2baf03c71f02()
```

Лямбда AST · строки 1764–1766

```
1763 Захват лямбды — [Locator, Promise]
1765 Вызывает Promise->SetValue(FDriverElementExtensions::IsHovered(Locator))
```

<a id="sym-936212"></a>

## FDriverElement::GetAbsolutePosition

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1772 · function

```
FVector2D FDriverElement::GetAbsolutePosition() const
```

AST · строки 1772–1791

```
1774 Если (IsInGameThread())
1776   Возвращает FDriverElementExtensions::GetAbsolutePosition(ElementLocator)
1779 Объявляет — const TSharedRef<TPromise<FVector2D>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<FVector2D>());
1780 Объявляет — const TSharedRef<IElementLocator, ESPMode::ThreadSafe> Locator = ElementLocator;
1782 Вызывает AsyncTask( ENamedThreads::GameThread, [Locator, Promise]() { Promise->SetValue(FDriverElementExtensions::GetAbsolutePosition(Locator)); } )
1790 Возвращает Promise->GetFuture().Get()
```

<a id="sym-936213"></a>

## FDriverElement::GetAbsolutePosition::__anon2baf03c72002

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1785 · function

```
FDriverElement::GetAbsolutePosition::__anon2baf03c72002()
```

Лямбда AST · строки 1785–1787

```
1784 Захват лямбды — [Locator, Promise]
1786 Вызывает Promise->SetValue(FDriverElementExtensions::GetAbsolutePosition(Locator))
```

<a id="sym-936214"></a>

## FDriverElement::GetSize

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1793 · function

```
FVector2D FDriverElement::GetSize() const
```

AST · строки 1793–1812

```
1795 Если (IsInGameThread())
1797   Возвращает FDriverElementExtensions::GetSize(ElementLocator)
1800 Объявляет — const TSharedRef<TPromise<FVector2D>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<FVector2D>());
1801 Объявляет — const TSharedRef<IElementLocator, ESPMode::ThreadSafe> Locator = ElementLocator;
1803 Вызывает AsyncTask( ENamedThreads::GameThread, [Locator, Promise]() { Promise->SetValue(FDriverElementExtensions::GetSize(Locator)); } )
1811 Возвращает Promise->GetFuture().Get()
```

<a id="sym-936215"></a>

## FDriverElement::GetSize::__anon2baf03c72102

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1806 · function

```
FDriverElement::GetSize::__anon2baf03c72102()
```

Лямбда AST · строки 1806–1808

```
1805 Захват лямбды — [Locator, Promise]
1807 Вызывает Promise->SetValue(FDriverElementExtensions::GetSize(Locator))
```

<a id="sym-936216"></a>

## FDriverElement::GetText

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1814 · function

```
FText FDriverElement::GetText() const
```

AST · строки 1814–1833

```
1816 Если (IsInGameThread())
1818   Возвращает FDriverElementExtensions::GetText(ElementLocator)
1821 Объявляет — const TSharedRef<TPromise<FText>, ESPMode::ThreadSafe> Promise = MakeShareable(new TPromise<FText>());
1822 Объявляет — const TSharedRef<IElementLocator, ESPMode::ThreadSafe> Locator = ElementLocator;
1824 Вызывает AsyncTask( ENamedThreads::GameThread, [Locator, Promise]() { Promise->SetValue(FDriverElementExtensions::GetText(Locator)); } )
1832 Возвращает Promise->GetFuture().Get()
```

<a id="sym-936217"></a>

## FDriverElement::GetText::__anon2baf03c72202

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1827 · function

```
FDriverElement::GetText::__anon2baf03c72202()
```

Лямбда AST · строки 1827–1829

```
1826 Захват лямбды — [Locator, Promise]
1828 Вызывает Promise->SetValue(FDriverElementExtensions::GetText(Locator))
```

<a id="sym-936218"></a>

## FDriverElement::Locate

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1835 · function

```
void FDriverElement::Locate(TArray<TSharedRef<IApplicationElement>> & OutElements) const
```

Передаёт управление ElementLocator->Locate с аргументами OutElements. Сам вызов записан как отдельная инструкция.

AST · строки 1835–1838

```
1837 Вызывает ElementLocator->Locate(OutElements)
```

<a id="sym-936219"></a>

## FDriverElement::ToDebugString

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1840 · function

```
FString FDriverElement::ToDebugString() const
```

Возвращает результат ElementLocator->ToDebugString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1840–1843

```
1842 Возвращает ElementLocator->ToDebugString()
```

<a id="sym-936220"></a>

## FDriverElement::FDriverElement

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1847 · function

```
FDriverElement::FDriverElement(const TSharedRef<FAutomationDriver,ESPMode::ThreadSafe> & InDriver,const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & InElementLocator)
```

AST · строки 1847–1852

```
1850 Инициализирует — : Driver(InDriver) , ElementLocator(InElementLocator)
1852 Пустое тело функции.
```

<a id="sym-936221"></a>

## FDriverElementFactory::Create

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1862 · function

```
TSharedRef<IDriverElement,ESPMode::ThreadSafe> FDriverElementFactory::Create(const TSharedRef<FAutomationDriver,ESPMode::ThreadSafe> & Driver,const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

AST · строки 1862–1869

```
1866 Возвращает MakeShareable(new FDriverElement( Driver, ElementLocator))
```

<a id="sym-936222"></a>

## FEmptyDriverElement::~FEmptyDriverElement

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1877 · function

```
FEmptyDriverElement::~FEmptyDriverElement()
```

AST · строки 1877–1878

```
1878 Пустое тело функции.
```

<a id="sym-936223"></a>

## FEmptyDriverElement::Hover

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1880 · function

```
bool FEmptyDriverElement::Hover()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1880–1883

```
1882 Возвращает false
```

<a id="sym-936224"></a>

## FEmptyDriverElement::Click

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1885 · function

```
bool FEmptyDriverElement::Click(EMouseButtons::Type MouseButton)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1885–1888

```
1887 Возвращает false
```

<a id="sym-936225"></a>

## FEmptyDriverElement::Click

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1890 · function

```
bool FEmptyDriverElement::Click()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1890–1893

```
1892 Возвращает false
```

<a id="sym-936226"></a>

## FEmptyDriverElement::DoubleClick

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1895 · function

```
bool FEmptyDriverElement::DoubleClick()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1895–1898

```
1897 Возвращает false
```

<a id="sym-936227"></a>

## FEmptyDriverElement::DoubleClick

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1900 · function

```
bool FEmptyDriverElement::DoubleClick(EMouseButtons::Type MouseButton)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1900–1903

```
1902 Возвращает false
```

<a id="sym-936228"></a>

## FEmptyDriverElement::ScrollBy

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1905 · function

```
bool FEmptyDriverElement::ScrollBy(float Delta)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1905–1908

```
1907 Возвращает false
```

<a id="sym-936229"></a>

## FEmptyDriverElement::ScrollToBeginning

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1910 · function

```
bool FEmptyDriverElement::ScrollToBeginning()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1910–1913

```
1912 Возвращает false
```

<a id="sym-936230"></a>

## FEmptyDriverElement::ScrollToBeginning

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1915 · function

```
bool FEmptyDriverElement::ScrollToBeginning(float Amount)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1915–1918

```
1917 Возвращает false
```

<a id="sym-936231"></a>

## FEmptyDriverElement::ScrollToBeginningUntil

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1920 · function

```
bool FEmptyDriverElement::ScrollToBeginningUntil(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & DesiredElementLocator)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1920–1923

```
1922 Возвращает false
```

<a id="sym-936232"></a>

## FEmptyDriverElement::ScrollToEnd

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1925 · function

```
bool FEmptyDriverElement::ScrollToEnd()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1925–1928

```
1927 Возвращает false
```

<a id="sym-936233"></a>

## FEmptyDriverElement::ScrollToEnd

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1930 · function

```
bool FEmptyDriverElement::ScrollToEnd(float Amount)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1930–1933

```
1932 Возвращает false
```

<a id="sym-936234"></a>

## FEmptyDriverElement::ScrollToEndUntil

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1935 · function

```
bool FEmptyDriverElement::ScrollToEndUntil(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & DesiredElementLocator)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1935–1938

```
1937 Возвращает false
```

<a id="sym-936235"></a>

## FEmptyDriverElement::Type

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1940 · function

```
bool FEmptyDriverElement::Type(const TCHAR * Text)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1940–1943

```
1942 Возвращает false
```

<a id="sym-936236"></a>

## FEmptyDriverElement::Type

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1945 · function

```
bool FEmptyDriverElement::Type(FString Text)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1945–1948

```
1947 Возвращает false
```

<a id="sym-936237"></a>

## FEmptyDriverElement::Type

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1950 · function

```
bool FEmptyDriverElement::Type(FKey Key)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1950–1953

```
1952 Возвращает false
```

<a id="sym-936238"></a>

## FEmptyDriverElement::Type

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1955 · function

```
bool FEmptyDriverElement::Type(TCHAR Character)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1955–1958

```
1957 Возвращает false
```

<a id="sym-936239"></a>

## FEmptyDriverElement::Type

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1960 · function

```
bool FEmptyDriverElement::Type(const TArray<FKey> & Keys)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1960–1963

```
1962 Возвращает false
```

<a id="sym-936240"></a>

## FEmptyDriverElement::TypeChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1965 · function

```
bool FEmptyDriverElement::TypeChord(FKey Key1,FKey Key2)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1965–1968

```
1967 Возвращает false
```

<a id="sym-936241"></a>

## FEmptyDriverElement::TypeChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1970 · function

```
bool FEmptyDriverElement::TypeChord(FKey Key1,TCHAR Character)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1970–1973

```
1972 Возвращает false
```

<a id="sym-936242"></a>

## FEmptyDriverElement::TypeChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1975 · function

```
bool FEmptyDriverElement::TypeChord(FKey Key1,FKey Key2,FKey Key3)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1975–1978

```
1977 Возвращает false
```

<a id="sym-936243"></a>

## FEmptyDriverElement::TypeChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1980 · function

```
bool FEmptyDriverElement::TypeChord(FKey Key1,FKey Key2,TCHAR Character)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1980–1983

```
1982 Возвращает false
```

<a id="sym-936244"></a>

## FEmptyDriverElement::Press

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1985 · function

```
bool FEmptyDriverElement::Press(TCHAR Character)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1985–1988

```
1987 Возвращает false
```

<a id="sym-936245"></a>

## FEmptyDriverElement::Press

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1990 · function

```
bool FEmptyDriverElement::Press(FKey Key)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1990–1993

```
1992 Возвращает false
```

<a id="sym-936246"></a>

## FEmptyDriverElement::Press

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 1995 · function

```
bool FEmptyDriverElement::Press(EMouseButtons::Type MouseButton)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1995–1998

```
1997 Возвращает false
```

<a id="sym-936247"></a>

## FEmptyDriverElement::PressChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 2000 · function

```
bool FEmptyDriverElement::PressChord(FKey Key1,FKey Key2)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2000–2003

```
2002 Возвращает false
```

<a id="sym-936248"></a>

## FEmptyDriverElement::PressChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 2005 · function

```
bool FEmptyDriverElement::PressChord(FKey Key1,TCHAR Character)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2005–2008

```
2007 Возвращает false
```

<a id="sym-936249"></a>

## FEmptyDriverElement::PressChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 2010 · function

```
bool FEmptyDriverElement::PressChord(FKey Key1,FKey Key2,FKey Key3)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2010–2013

```
2012 Возвращает false
```

<a id="sym-936250"></a>

## FEmptyDriverElement::PressChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 2015 · function

```
bool FEmptyDriverElement::PressChord(FKey Key1,FKey Key2,TCHAR Character)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2015–2018

```
2017 Возвращает false
```

<a id="sym-936251"></a>

## FEmptyDriverElement::Release

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 2020 · function

```
bool FEmptyDriverElement::Release(TCHAR Character)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2020–2023

```
2022 Возвращает false
```

<a id="sym-936252"></a>

## FEmptyDriverElement::Release

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 2025 · function

```
bool FEmptyDriverElement::Release(FKey Key)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2025–2028

```
2027 Возвращает false
```

<a id="sym-936253"></a>

## FEmptyDriverElement::Release

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 2030 · function

```
bool FEmptyDriverElement::Release(EMouseButtons::Type MouseButton)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2030–2033

```
2032 Возвращает false
```

<a id="sym-936254"></a>

## FEmptyDriverElement::ReleaseChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 2035 · function

```
bool FEmptyDriverElement::ReleaseChord(FKey Key1,FKey Key2)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2035–2038

```
2037 Возвращает false
```

<a id="sym-936255"></a>

## FEmptyDriverElement::ReleaseChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 2040 · function

```
bool FEmptyDriverElement::ReleaseChord(FKey Key1,TCHAR Character)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2040–2043

```
2042 Возвращает false
```

<a id="sym-936256"></a>

## FEmptyDriverElement::ReleaseChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 2045 · function

```
bool FEmptyDriverElement::ReleaseChord(FKey Key1,FKey Key2,FKey Key3)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2045–2048

```
2047 Возвращает false
```

<a id="sym-936257"></a>

## FEmptyDriverElement::ReleaseChord

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 2050 · function

```
bool FEmptyDriverElement::ReleaseChord(FKey Key1,FKey Key2,TCHAR Character)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2050–2053

```
2052 Возвращает false
```

<a id="sym-936258"></a>

## FEmptyDriverElement::Focus

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 2055 · function

```
bool FEmptyDriverElement::Focus()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2055–2058

```
2057 Возвращает false
```

<a id="sym-936259"></a>

## FEmptyDriverElement::Focus

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 2060 · function

```
bool FEmptyDriverElement::Focus(uint32 UserIndex)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2060–2063

```
2062 Возвращает false
```

<a id="sym-936260"></a>

## FEmptyDriverElement::CanFocus

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 2065 · function

```
bool FEmptyDriverElement::CanFocus() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2065–2068

```
2067 Возвращает false
```

<a id="sym-936261"></a>

## FEmptyDriverElement::IsFocused

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 2070 · function

```
bool FEmptyDriverElement::IsFocused() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2070–2073

```
2072 Возвращает false
```

<a id="sym-936262"></a>

## FEmptyDriverElement::IsFocused

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 2075 · function

```
bool FEmptyDriverElement::IsFocused(uint32 UserIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2075–2078

```
2077 Возвращает false
```

<a id="sym-936263"></a>

## FEmptyDriverElement::HasFocusedDescendants

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 2080 · function

```
bool FEmptyDriverElement::HasFocusedDescendants() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2080–2083

```
2082 Возвращает false
```

<a id="sym-936264"></a>

## FEmptyDriverElement::HasFocusedDescendants

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 2085 · function

```
bool FEmptyDriverElement::HasFocusedDescendants(uint32 UserIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2085–2088

```
2087 Возвращает false
```

<a id="sym-936265"></a>

## FEmptyDriverElement::Exists

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 2090 · function

```
bool FEmptyDriverElement::Exists() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2090–2093

```
2092 Возвращает false
```

<a id="sym-936266"></a>

## FEmptyDriverElement::IsVisible

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 2095 · function

```
bool FEmptyDriverElement::IsVisible() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2095–2098

```
2097 Возвращает false
```

<a id="sym-936267"></a>

## FEmptyDriverElement::IsChecked

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 2100 · function

```
bool FEmptyDriverElement::IsChecked() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2100–2103

```
2102 Возвращает false
```

<a id="sym-936268"></a>

## FEmptyDriverElement::IsInteractable

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 2105 · function

```
bool FEmptyDriverElement::IsInteractable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2105–2108

```
2107 Возвращает false
```

<a id="sym-936269"></a>

## FEmptyDriverElement::IsScrollable

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 2110 · function

```
bool FEmptyDriverElement::IsScrollable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2110–2113

```
2112 Возвращает false
```

<a id="sym-936270"></a>

## FEmptyDriverElement::IsScrolledToBeginning

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 2115 · function

```
bool FEmptyDriverElement::IsScrolledToBeginning() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2115–2118

```
2117 Возвращает false
```

<a id="sym-936271"></a>

## FEmptyDriverElement::IsScrolledToEnd

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 2120 · function

```
bool FEmptyDriverElement::IsScrolledToEnd() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2120–2123

```
2122 Возвращает false
```

<a id="sym-936272"></a>

## FEmptyDriverElement::IsHovered

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 2125 · function

```
bool FEmptyDriverElement::IsHovered() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2125–2128

```
2127 Возвращает false
```

<a id="sym-936273"></a>

## FEmptyDriverElement::GetAbsolutePosition

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 2130 · function

```
FVector2D FEmptyDriverElement::GetAbsolutePosition() const
```

Возвращает результат FVector2D с аргументами 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2130–2133

```
2132 Возвращает FVector2D(0, 0)
```

<a id="sym-936274"></a>

## FEmptyDriverElement::GetSize

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 2135 · function

```
FVector2D FEmptyDriverElement::GetSize() const
```

Возвращает результат FVector2D с аргументами 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2135–2138

```
2137 Возвращает FVector2D(0, 0)
```

<a id="sym-936275"></a>

## FEmptyDriverElement::GetText

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 2140 · function

```
FText FEmptyDriverElement::GetText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2140–2143

```
2142 Возвращает FText::GetEmpty()
```

<a id="sym-936276"></a>

## FEmptyDriverElement::Locate

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 2145 · function

```
void FEmptyDriverElement::Locate(TArray<TSharedRef<IApplicationElement>> & OutElements) const
```

AST · строки 2145–2148

```
2146 Пустое тело функции.
```

<a id="sym-936277"></a>

## FEmptyDriverElement::ToDebugString

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 2150 · function

```
FString FEmptyDriverElement::ToDebugString() const
```

Возвращает результат TEXT с аргументами "Empty Driver Element". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2150–2153

```
2152 Возвращает TEXT("Empty Driver Element")
```

<a id="sym-936278"></a>

## FEmptyDriverElement::FEmptyDriverElement

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 2157 · function

```
FEmptyDriverElement::FEmptyDriverElement()
```

AST · строки 2157–2158

```
2158 Пустое тело функции.
```

<a id="sym-936279"></a>

## FEmptyDriverElementFactory::Create

Source/Developer/AutomationDriver/Private/DriverElement.cpp, строка 2166 · function

```
TSharedRef<IDriverElement,ESPMode::ThreadSafe> FEmptyDriverElementFactory::Create()
```

AST · строки 2166–2169

```
2168 Возвращает MakeShareable(new FEmptyDriverElement())
```

<a id="sym-936280"></a>

## FAsyncDriverElementCollectionFactory::Create

Source/Developer/AutomationDriver/Private/DriverElement.h, строка 17 · prototype

```
TSharedRef<IAsyncDriverElementCollection,ESPMode::ThreadSafe> FAsyncDriverElementCollectionFactory::Create(const TSharedRef<FAsyncAutomationDriver,ESPMode::ThreadSafe> & AsyncDriver,const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

[Разбор связанной реализации](symbols-0937.md#sym-936009)

<a id="sym-936281"></a>

## FAsyncDriverElementFactory::Create

Source/Developer/AutomationDriver/Private/DriverElement.h, строка 26 · prototype

```
TSharedRef<IAsyncDriverElement,ESPMode::ThreadSafe> FAsyncDriverElementFactory::Create(const TSharedRef<FAsyncAutomationDriver,ESPMode::ThreadSafe> & AsyncDriver,const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

[Разбор связанной реализации](symbols-0937.md#sym-936083)

<a id="sym-936282"></a>

## FDriverElementCollectionFactory::Create

Source/Developer/AutomationDriver/Private/DriverElement.h, строка 41 · prototype

```
TSharedRef<IDriverElementCollection,ESPMode::ThreadSafe> FDriverElementCollectionFactory::Create(const TSharedRef<FAutomationDriver,ESPMode::ThreadSafe> & Driver,const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

[Разбор связанной реализации](symbols-0937.md#sym-936147)

<a id="sym-936283"></a>

## FDriverElementFactory::Create

Source/Developer/AutomationDriver/Private/DriverElement.h, строка 50 · prototype

```
TSharedRef<IDriverElement,ESPMode::ThreadSafe> FDriverElementFactory::Create(const TSharedRef<FAutomationDriver,ESPMode::ThreadSafe> & Driver,const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

[Разбор связанной реализации](symbols-0937.md#sym-936221)

<a id="sym-936284"></a>

## FStep::Done

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 29 · function

```
FStepResult FStep::Done()
```

AST · строки 29–32

```
31 Возвращает FStepResult(FStepResult::EState::DONE, FTimespan::FromSeconds(0.01))
```

<a id="sym-936285"></a>

## FStep::Done

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 34 · function

```
FStepResult FStep::Done(double Seconds)
```

AST · строки 34–37

```
36 Возвращает FStepResult(FStepResult::EState::DONE, FTimespan::FromSeconds(Seconds))
```

<a id="sym-936286"></a>

## FStep::Done

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 39 · function

```
FStepResult FStep::Done(const FTimespan & Value)
```

Возвращает результат FStepResult с аргументами FStepResult::EState::DONE, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает FStepResult(FStepResult::EState::DONE, Value)
```

<a id="sym-936287"></a>

## FStep::Wait

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 44 · function

```
FStepResult FStep::Wait(double Seconds)
```

AST · строки 44–47

```
46 Возвращает FStepResult(FStepResult::EState::REPEAT, FTimespan::FromSeconds(Seconds))
```

<a id="sym-936288"></a>

## FStep::Wait

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 49 · function

```
FStepResult FStep::Wait(const FTimespan & Value)
```

Возвращает результат FStepResult с аргументами FStepResult::EState::REPEAT, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает FStepResult(FStepResult::EState::REPEAT, Value)
```

<a id="sym-936289"></a>

## FStep::Failed

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 54 · function

```
FStepResult FStep::Failed()
```

AST · строки 54–57

```
56 Возвращает FStepResult(FStepResult::EState::FAILED, FTimespan::MinValue())
```

<a id="sym-936290"></a>

## FActionSequenceExtensions::InterpreteCharacter

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 64 · function

```
bool FActionSequenceExtensions::InterpreteCharacter(TCHAR Character,int32 * OutKeyCode,int32 * OutCharCode)
```

AST · строки 64–100

```
66 Объявляет — bool bSuccess = false;
67 Объявляет — FKey Key = FInputKeyManager::Get().GetKeyFromCodes(0, Character);
69 Если (!Key.IsValid())
71   Если (Character == TEXT('\n'))
74     Записывает в Key значение EKeys::Enter
76   Иначе
76     Если (Character == TEXT('\t'))
78       Записывает в Key значение EKeys::Tab
82 Если (Key.IsValid())
84   Объявляет — const uint32* KeyCodePtr;
85   Объявляет — const uint32* CharCodePtr;
86   Вызывает FInputKeyManager::Get().GetCodesFromKey(Key, KeyCodePtr, CharCodePtr)
88   Записывает в *OutKeyCode значение (KeyCodePtr == nullptr) ? 0 : *KeyCodePtr
89   Записывает в *OutCharCode значение (CharCodePtr == nullptr) ? Character : *CharCodePtr
90   Записывает в bSuccess значение true
92 Иначе
92   Если (Character != TEXT('\r'))
94     Записывает в *OutKeyCode значение 0
95     Записывает в *OutCharCode значение Character
96     Записывает в bSuccess значение true
99 Возвращает bSuccess
```

<a id="sym-936291"></a>

## FActionSequenceExtensions::LocateElement

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 102 · function

```
FStepResult FActionSequenceExtensions::LocateElement(const TSharedRef<FAsyncAutomationDriver,ESPMode::ThreadSafe> & AsyncDriver,const TSharedPtr<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,const FTimespan & TotalProcessTime,TSharedPtr<IApplicationElement> & OutElement)
```

AST · строки 102–126

```
104 Объявляет — TArray<TSharedRef<IApplicationElement>> Elements;
105 Вызывает ElementLocator->Locate(Elements)
107 Если (Elements.Num() > 1)
109   Вызывает FAutomationDriverLogging::TooManyElementsFound(Elements)
110   Возвращает FStep::Failed()
113 Если (Elements.Num() == 0)
115   Если (TotalProcessTime >= AsyncDriver->GetConfiguration()->ImplicitWait)
117     Вызывает FAutomationDriverLogging::CannotFindElement(ElementLocator)
118     Возвращает FStep::Failed()
121   Возвращает FStep::Wait(1)
124 Записывает в OutElement значение Elements[0]
125 Возвращает FStep::Done()
```

<a id="sym-936292"></a>

## FActionSequenceExtensions::LocateVisibleElement

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 128 · function

```
FStepResult FActionSequenceExtensions::LocateVisibleElement(const TSharedRef<FAsyncAutomationDriver,ESPMode::ThreadSafe> & AsyncDriver,const TSharedPtr<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,const FTimespan & TotalProcessTime,TSharedPtr<IApplicationElement> & OutElement)
```

AST · строки 128–151

```
130 Объявляет — TSharedPtr<IApplicationElement> Element;
131 Объявляет — FStepResult Result = LocateElement(AsyncDriver, ElementLocator, TotalProcessTime, Element);
133 Если (Result.State != FStepResult::EState::DONE)
135   Возвращает Result
138 Если (!Element->IsVisible())
140   Если (TotalProcessTime >= AsyncDriver->GetConfiguration()->ImplicitWait)
142     Вызывает FAutomationDriverLogging::ElementNotVisible(ElementLocator)
143     Возвращает FStep::Failed()
146   Возвращает FStep::Wait(1)
149 Записывает в OutElement значение Element
150 Возвращает FStep::Done()
```

<a id="sym-936293"></a>

## FActionSequenceExtensions::LocateVisibleInteractableElement

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 153 · function

```
FStepResult FActionSequenceExtensions::LocateVisibleInteractableElement(const TSharedRef<FAsyncAutomationDriver,ESPMode::ThreadSafe> & AsyncDriver,const TSharedPtr<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,const FTimespan & TotalProcessTime,TSharedPtr<IApplicationElement> & OutElement)
```

AST · строки 153–176

```
155 Объявляет — TSharedPtr<IApplicationElement> Element;
156 Объявляет — FStepResult Result = LocateVisibleElement(AsyncDriver, ElementLocator, TotalProcessTime, Element);
158 Если (Result.State != FStepResult::EState::DONE)
160   Возвращает Result
163 Если (!Element->IsInteractable())
165   Если (TotalProcessTime >= AsyncDriver->GetConfiguration()->ImplicitWait)
167     Вызывает FAutomationDriverLogging::ElementNotInteractable(ElementLocator)
168     Возвращает FStep::Failed()
171   Возвращает FStep::Wait(1)
174 Записывает в OutElement значение Element
175 Возвращает FStep::Done()
```

<a id="sym-936294"></a>

## FAsyncActionSequence::~FAsyncActionSequence

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 191 · function

```
FAsyncActionSequence::~FAsyncActionSequence()
```

AST · строки 191–192

```
192 Пустое тело функции.
```

<a id="sym-936295"></a>

## FAsyncActionSequence::IsExecuting

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 194 · function

```
bool FAsyncActionSequence::IsExecuting()
```

Возвращает результат StepsExecutor->IsExecuting без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает StepsExecutor->IsExecuting()
```

<a id="sym-936296"></a>

## FAsyncActionSequence::Wait

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 199 · function

```
IAsyncActionSequence & FAsyncActionSequence::Wait(FTimespan Timespan)
```

Границы Ctags · строки 199–212

```
201 Вызывает InternalWait(Until::Lambda([Timespan](const FTimespan& TotalWaitTime) { check(IsInGameThread()); if (TotalWaitTime > Timespan) { return FDriverWaitResponse::Passed(); } return FDriverWaitResponse::Wait(Timespan); }))
211 Возвращает *this
```

<a id="sym-936297"></a>

## FAsyncActionSequence::Wait::__anon59d642d60102

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 201 · function

```
FAsyncActionSequence::Wait::__anon59d642d60102(const FTimespan& TotalWaitTime)
```

Лямбда AST · строки 201–210

```
201 Захват лямбды — [Timespan]
202 Вызывает check(IsInGameThread())
204 Если (TotalWaitTime > Timespan)
206   Возвращает FDriverWaitResponse::Passed()
209 Возвращает FDriverWaitResponse::Wait(Timespan)
```

<a id="sym-936298"></a>

## FAsyncActionSequence::Wait

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 214 · function

```
IAsyncActionSequence & FAsyncActionSequence::Wait(const FDriverWaitDelegate & Delegate)
```

Границы Ctags · строки 214–218

```
216 Вызывает InternalWait(Delegate)
217 Возвращает *this
```

<a id="sym-936299"></a>

## FAsyncActionSequence::MoveToElement

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 220 · function

```
IAsyncActionSequence & FAsyncActionSequence::MoveToElement(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,int32 XOffset,int32 YOffset)
```

Границы Ctags · строки 220–224

```
222 Вызывает InternalMoveToElement(ElementLocator, EElementAnchor::CENTER, XOffset, YOffset)
223 Возвращает *this
```

<a id="sym-936300"></a>

## FAsyncActionSequence::MoveToElement

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 226 · function

```
IAsyncActionSequence & FAsyncActionSequence::MoveToElement(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Границы Ctags · строки 226–230

```
228 Вызывает InternalMoveToElement(ElementLocator, EElementAnchor::CENTER, 0, 0)
229 Возвращает *this
```

<a id="sym-936301"></a>

## FAsyncActionSequence::MoveByOffset

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 232 · function

```
IAsyncActionSequence & FAsyncActionSequence::MoveByOffset(int32 XOffset,int32 YOffset)
```

Границы Ctags · строки 232–236

```
234 Вызывает InternalMoveByOffset(XOffset, YOffset)
235 Возвращает *this
```

<a id="sym-936302"></a>

## FAsyncActionSequence::MoveToPosition

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 238 · function

```
IAsyncActionSequence & FAsyncActionSequence::MoveToPosition(const FVector2D & Position)
```

Границы Ctags · строки 238–242

```
240 Вызывает InternalMoveToPosition(Position)
241 Возвращает *this
```

<a id="sym-936303"></a>

## FAsyncActionSequence::ScrollBy

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 244 · function

```
IAsyncActionSequence & FAsyncActionSequence::ScrollBy(float Delta)
```

Границы Ctags · строки 244–248

```
246 Вызывает InternalScrollBy(Delta)
247 Возвращает *this
```

<a id="sym-936304"></a>

## FAsyncActionSequence::ScrollBy

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 250 · function

```
IAsyncActionSequence & FAsyncActionSequence::ScrollBy(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,float Delta)
```

Границы Ctags · строки 250–255

```
252 Вызывает InternalMoveToElement(ElementLocator, EElementAnchor::CENTER, 0, 0)
253 Вызывает InternalScrollBy(Delta)
254 Возвращает *this
```

<a id="sym-936305"></a>

## FAsyncActionSequence::ScrollToBeginning

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 257 · function

```
IAsyncActionSequence & FAsyncActionSequence::ScrollToBeginning(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Границы Ctags · строки 257–262

```
259 Вызывает InternalMoveToElement(ElementLocator, EElementAnchor::CENTER, 0, 0)
260 Вызывает InternalScrollToBeginning(ElementLocator, 999999)
261 Возвращает *this
```

<a id="sym-936306"></a>

## FAsyncActionSequence::ScrollToBeginning

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 264 · function

```
IAsyncActionSequence & FAsyncActionSequence::ScrollToBeginning(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,float Amount)
```

Границы Ctags · строки 264–269

```
266 Вызывает InternalMoveToElement(ElementLocator, EElementAnchor::CENTER, 0, 0)
267 Вызывает InternalScrollToBeginning(ElementLocator, FMath::Abs(Amount))
268 Возвращает *this
```

<a id="sym-936307"></a>

## FAsyncActionSequence::ScrollToBeginningUntil

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 271 · function

```
IAsyncActionSequence & FAsyncActionSequence::ScrollToBeginningUntil(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Границы Ctags · строки 271–275

```
273 Вызывает InternalScrollUntil(By::Cursor(), ElementLocator, 1)
274 Возвращает *this
```

<a id="sym-936308"></a>

## FAsyncActionSequence::ScrollToBeginningUntil

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 277 · function

```
IAsyncActionSequence & FAsyncActionSequence::ScrollToBeginningUntil(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ScrollableElementLocator,const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Границы Ctags · строки 277–282

```
279 Вызывает InternalMoveToElement(ScrollableElementLocator, EElementAnchor::CENTER, 0, 0)
280 Вызывает InternalScrollUntil(ScrollableElementLocator, ElementLocator, 1)
281 Возвращает *this
```

<a id="sym-936309"></a>

## FAsyncActionSequence::ScrollToEnd

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 284 · function

```
IAsyncActionSequence & FAsyncActionSequence::ScrollToEnd(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Границы Ctags · строки 284–289

```
286 Вызывает InternalMoveToElement(ElementLocator, EElementAnchor::CENTER, 0, 0)
287 Вызывает InternalScrollToEnd(ElementLocator, -999999)
288 Возвращает *this
```

<a id="sym-936310"></a>

## FAsyncActionSequence::ScrollToEnd

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 291 · function

```
IAsyncActionSequence & FAsyncActionSequence::ScrollToEnd(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,float Amount)
```

Границы Ctags · строки 291–296

```
293 Вызывает InternalMoveToElement(ElementLocator, EElementAnchor::CENTER, 0, 0)
294 Вызывает InternalScrollToEnd(ElementLocator, FMath::Abs(Amount) * -1)
295 Возвращает *this
```

<a id="sym-936311"></a>

## FAsyncActionSequence::ScrollToEndUntil

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 298 · function

```
IAsyncActionSequence & FAsyncActionSequence::ScrollToEndUntil(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Границы Ctags · строки 298–302

```
300 Вызывает InternalScrollUntil(By::Cursor(), ElementLocator, -1)
301 Возвращает *this
```

<a id="sym-936312"></a>

## FAsyncActionSequence::ScrollToEndUntil

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 304 · function

```
IAsyncActionSequence & FAsyncActionSequence::ScrollToEndUntil(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ScrollableElementLocator,const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Границы Ctags · строки 304–309

```
306 Вызывает InternalMoveToElement(ScrollableElementLocator, EElementAnchor::CENTER, 0, 0)
307 Вызывает InternalScrollUntil(ScrollableElementLocator, ElementLocator, -1)
308 Возвращает *this
```

<a id="sym-936313"></a>

## FAsyncActionSequence::Click

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 311 · function

```
IAsyncActionSequence & FAsyncActionSequence::Click(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Границы Ctags · строки 311–316

```
313 Вызывает InternalMoveToElement(ElementLocator, EElementAnchor::CENTER, 0, 0)
314 Вызывает InternalClick(ElementLocator, EMouseButtons::Left)
315 Возвращает *this
```

<a id="sym-936314"></a>

## FAsyncActionSequence::Click

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 318 · function

```
IAsyncActionSequence & FAsyncActionSequence::Click(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,EMouseButtons::Type MouseButton)
```

Границы Ctags · строки 318–323

```
320 Вызывает InternalMoveToElement(ElementLocator, EElementAnchor::CENTER, 0, 0)
321 Вызывает InternalClick(ElementLocator, MouseButton)
322 Возвращает *this
```

<a id="sym-936315"></a>

## FAsyncActionSequence::Click

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 325 · function

```
IAsyncActionSequence & FAsyncActionSequence::Click(EMouseButtons::Type MouseButton)
```

Границы Ctags · строки 325–329

```
327 Вызывает InternalClick(By::Cursor(), MouseButton)
328 Возвращает *this
```

<a id="sym-936316"></a>

## FAsyncActionSequence::Click

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 331 · function

```
IAsyncActionSequence & FAsyncActionSequence::Click()
```

Границы Ctags · строки 331–335

```
333 Вызывает Click(EMouseButtons::Left)
334 Возвращает *this
```

<a id="sym-936317"></a>

## FAsyncActionSequence::DoubleClick

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 337 · function

```
IAsyncActionSequence & FAsyncActionSequence::DoubleClick(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Границы Ctags · строки 337–342

```
339 Вызывает InternalMoveToElement(ElementLocator, EElementAnchor::CENTER, 0, 0)
340 Вызывает InternalDoubleClick(ElementLocator, EMouseButtons::Left)
341 Возвращает *this
```

<a id="sym-936318"></a>

## FAsyncActionSequence::DoubleClick

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 344 · function

```
IAsyncActionSequence & FAsyncActionSequence::DoubleClick(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,EMouseButtons::Type MouseButton)
```

Границы Ctags · строки 344–349

```
346 Вызывает InternalMoveToElement(ElementLocator, EElementAnchor::CENTER, 0, 0)
347 Вызывает InternalDoubleClick(ElementLocator, MouseButton)
348 Возвращает *this
```

<a id="sym-936319"></a>

## FAsyncActionSequence::DoubleClick

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 351 · function

```
IAsyncActionSequence & FAsyncActionSequence::DoubleClick(EMouseButtons::Type MouseButton)
```

Границы Ctags · строки 351–355

```
353 Вызывает InternalDoubleClick(By::Cursor(), MouseButton)
354 Возвращает *this
```

<a id="sym-936320"></a>

## FAsyncActionSequence::DoubleClick

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 357 · function

```
IAsyncActionSequence & FAsyncActionSequence::DoubleClick()
```

Границы Ctags · строки 357–361

```
359 Вызывает InternalDoubleClick(By::Cursor(), EMouseButtons::Left)
360 Возвращает *this
```

<a id="sym-936321"></a>

## FAsyncActionSequence::Type

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 363 · function

```
IAsyncActionSequence & FAsyncActionSequence::Type(const TCHAR * Text)
```

Границы Ctags · строки 363–367

```
365 Вызывает Type(FString(Text))
366 Возвращает *this
```

<a id="sym-936322"></a>

## FAsyncActionSequence::Type

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 369 · function

```
IAsyncActionSequence & FAsyncActionSequence::Type(FString Text)
```

Границы Ctags · строки 369–383

```
371 Объявляет — FString Temp;
373 Перебор — for (TCHAR Char : Text.GetCharArray())
375   Если (Char == TCHAR())
377     Выходит из ближайшего цикла или switch — break;
380   Вызывает Type(Char)
382 Возвращает *this
```

<a id="sym-936323"></a>

## FAsyncActionSequence::Type

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 385 · function

```
IAsyncActionSequence & FAsyncActionSequence::Type(FKey Key)
```

Границы Ctags · строки 385–396

```
387 Объявляет — const uint32* KeyCodePtr;
388 Объявляет — const uint32* CharCodePtr;
389 Вызывает FInputKeyManager::Get().GetCodesFromKey(Key, KeyCodePtr, CharCodePtr)
391 Объявляет — int32 KeyCode = (KeyCodePtr == nullptr) ? 0 : *KeyCodePtr;
392 Объявляет — int32 CharCode = (CharCodePtr == nullptr) ? 0 : *CharCodePtr;
394 Вызывает InternalSendKey(KeyCode, CharCode)
395 Возвращает *this
```

<a id="sym-936324"></a>

## FAsyncActionSequence::Type

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 398 · function

```
IAsyncActionSequence & FAsyncActionSequence::Type(TCHAR Character)
```

Границы Ctags · строки 398–408

```
400 Объявляет — int32 KeyCode;
401 Объявляет — int32 CharCode;
402 Если (FActionSequenceExtensions::InterpreteCharacter(Character, &KeyCode, &CharCode))
404   Вызывает InternalSendKey(KeyCode, CharCode)
407 Возвращает *this
```

<a id="sym-936325"></a>

## FAsyncActionSequence::Type

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 410 · function

```
IAsyncActionSequence & FAsyncActionSequence::Type(const TArray<FKey> & Keys)
```

Границы Ctags · строки 410–417

```
412 Перебор — for (const FKey& Key: Keys)
414   Вызывает InternalSendKey(Key, 0)
416 Возвращает *this
```

<a id="sym-936326"></a>

## FAsyncActionSequence::Type

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 419 · function

```
IAsyncActionSequence & FAsyncActionSequence::Type(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,const TCHAR * Text)
```

Границы Ctags · строки 419–424

```
421 Вызывает InternalEnsureFocus(ElementLocator)
422 Вызывает Type(Text)
423 Возвращает *this
```

<a id="sym-936327"></a>

## FAsyncActionSequence::Type

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 426 · function

```
IAsyncActionSequence & FAsyncActionSequence::Type(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FString Text)
```

Границы Ctags · строки 426–431

```
428 Вызывает InternalEnsureFocus(ElementLocator)
429 Вызывает Type(MoveTemp(Text))
430 Возвращает *this
```

<a id="sym-936328"></a>

## FAsyncActionSequence::Type

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 433 · function

```
IAsyncActionSequence & FAsyncActionSequence::Type(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key)
```

Границы Ctags · строки 433–438

```
435 Вызывает InternalEnsureFocus(ElementLocator)
436 Вызывает Type(Key)
437 Возвращает *this
```

<a id="sym-936329"></a>

## FAsyncActionSequence::Type

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 440 · function

```
IAsyncActionSequence & FAsyncActionSequence::Type(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,TCHAR Character)
```

Границы Ctags · строки 440–445

```
442 Вызывает InternalEnsureFocus(ElementLocator)
443 Вызывает Type(Character)
444 Возвращает *this
```

<a id="sym-936330"></a>

## FAsyncActionSequence::Type

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 447 · function

```
IAsyncActionSequence & FAsyncActionSequence::Type(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,const TArray<FKey> & Keys)
```

Границы Ctags · строки 447–452

```
449 Вызывает InternalEnsureFocus(ElementLocator)
450 Вызывает Type(Keys)
451 Возвращает *this
```

<a id="sym-936331"></a>

## FAsyncActionSequence::TypeChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 454 · function

```
IAsyncActionSequence & FAsyncActionSequence::TypeChord(FKey Key1,FKey Key2)
```

Границы Ctags · строки 454–461

```
456 Вызывает Press(Key1)
457 Вызывает Press(Key2)
458 Вызывает Release(Key2)
459 Вызывает Release(Key1)
460 Возвращает *this
```

<a id="sym-936332"></a>

## FAsyncActionSequence::TypeChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 463 · function

```
IAsyncActionSequence & FAsyncActionSequence::TypeChord(FKey Key1,TCHAR Character)
```

Границы Ctags · строки 463–470

```
465 Вызывает Press(Key1)
466 Вызывает Press(Character)
467 Вызывает Release(Character)
468 Вызывает Release(Key1)
469 Возвращает *this
```

<a id="sym-936333"></a>

## FAsyncActionSequence::TypeChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 472 · function

```
IAsyncActionSequence & FAsyncActionSequence::TypeChord(FKey Key1,FKey Key2,FKey Key3)
```

Границы Ctags · строки 472–481

```
474 Вызывает Press(Key1)
475 Вызывает Press(Key2)
476 Вызывает Press(Key3)
477 Вызывает Release(Key3)
478 Вызывает Release(Key2)
479 Вызывает Release(Key1)
480 Возвращает *this
```

<a id="sym-936334"></a>

## FAsyncActionSequence::TypeChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 483 · function

```
IAsyncActionSequence & FAsyncActionSequence::TypeChord(FKey Key1,FKey Key2,TCHAR Character)
```

Границы Ctags · строки 483–492

```
485 Вызывает Press(Key1)
486 Вызывает Press(Key2)
487 Вызывает Press(Character)
488 Вызывает Release(Character)
489 Вызывает Release(Key2)
490 Вызывает Release(Key1)
491 Возвращает *this
```

<a id="sym-936335"></a>

## FAsyncActionSequence::TypeChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 494 · function

```
IAsyncActionSequence & FAsyncActionSequence::TypeChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,FKey Key2)
```

Границы Ctags · строки 494–499

```
496 Вызывает InternalEnsureFocus(ElementLocator)
497 Вызывает TypeChord(Key1, Key2)
498 Возвращает *this
```

<a id="sym-936336"></a>

## FAsyncActionSequence::TypeChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 501 · function

```
IAsyncActionSequence & FAsyncActionSequence::TypeChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,TCHAR Character)
```

Границы Ctags · строки 501–506

```
503 Вызывает InternalEnsureFocus(ElementLocator)
504 Вызывает TypeChord(Key1, Character)
505 Возвращает *this
```

<a id="sym-936337"></a>

## FAsyncActionSequence::TypeChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 508 · function

```
IAsyncActionSequence & FAsyncActionSequence::TypeChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,FKey Key2,FKey Key3)
```

Границы Ctags · строки 508–513

```
510 Вызывает InternalEnsureFocus(ElementLocator)
511 Вызывает TypeChord(Key1, Key2, Key3)
512 Возвращает *this
```

<a id="sym-936338"></a>

## FAsyncActionSequence::TypeChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 515 · function

```
IAsyncActionSequence & FAsyncActionSequence::TypeChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,FKey Key2,TCHAR Character)
```

Границы Ctags · строки 515–520

```
517 Вызывает InternalEnsureFocus(ElementLocator)
518 Вызывает TypeChord(Key1, Key2, Character)
519 Возвращает *this
```

<a id="sym-936339"></a>

## FAsyncActionSequence::Press

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 522 · function

```
IAsyncActionSequence & FAsyncActionSequence::Press(TCHAR Character)
```

Границы Ctags · строки 522–526

```
524 Вызывает InternalPress(Character)
525 Возвращает *this
```

<a id="sym-936340"></a>

## FAsyncActionSequence::Press

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 528 · function

```
IAsyncActionSequence & FAsyncActionSequence::Press(FKey Key)
```

Границы Ctags · строки 528–532

```
530 Вызывает InternalPress(Key, 0)
531 Возвращает *this
```

<a id="sym-936341"></a>

## FAsyncActionSequence::Press

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 534 · function

```
IAsyncActionSequence & FAsyncActionSequence::Press(EMouseButtons::Type MouseButton)
```

Границы Ctags · строки 534–538

```
536 Вызывает InternalPress(By::Cursor(), MouseButton)
537 Возвращает *this
```

<a id="sym-936342"></a>

## FAsyncActionSequence::Press

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 540 · function

```
IAsyncActionSequence & FAsyncActionSequence::Press(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,TCHAR Character)
```

Границы Ctags · строки 540–545

```
542 Вызывает InternalEnsureFocus(ElementLocator)
543 Вызывает InternalPress(Character)
544 Возвращает *this
```

<a id="sym-936343"></a>

## FAsyncActionSequence::Press

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 547 · function

```
IAsyncActionSequence & FAsyncActionSequence::Press(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key)
```

Границы Ctags · строки 547–552

```
549 Вызывает InternalEnsureFocus(ElementLocator)
550 Вызывает InternalPress(Key, 0)
551 Возвращает *this
```

<a id="sym-936344"></a>

## FAsyncActionSequence::Press

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 554 · function

```
IAsyncActionSequence & FAsyncActionSequence::Press(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,EMouseButtons::Type MouseButton)
```

Границы Ctags · строки 554–559

```
556 Вызывает InternalMoveToElement(ElementLocator, EElementAnchor::CENTER, 0, 0)
557 Вызывает InternalPress(ElementLocator, MouseButton)
558 Возвращает *this
```

<a id="sym-936345"></a>

## FAsyncActionSequence::PressChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 561 · function

```
IAsyncActionSequence & FAsyncActionSequence::PressChord(FKey Key1,FKey Key2)
```

Границы Ctags · строки 561–566

```
563 Вызывает InternalPress(Key1, 0)
564 Вызывает InternalPress(Key2, 0)
565 Возвращает *this
```

<a id="sym-936346"></a>

## FAsyncActionSequence::PressChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 568 · function

```
IAsyncActionSequence & FAsyncActionSequence::PressChord(FKey Key1,TCHAR Character)
```

Границы Ctags · строки 568–573

```
570 Вызывает InternalPress(Key1, 0)
571 Вызывает InternalPress(Character)
572 Возвращает *this
```

<a id="sym-936347"></a>

## FAsyncActionSequence::PressChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 575 · function

```
IAsyncActionSequence & FAsyncActionSequence::PressChord(FKey Key1,FKey Key2,FKey Key3)
```

Границы Ctags · строки 575–581

```
577 Вызывает InternalPress(Key1, 0)
578 Вызывает InternalPress(Key2, 0)
579 Вызывает InternalPress(Key3, 0)
580 Возвращает *this
```

<a id="sym-936348"></a>

## FAsyncActionSequence::PressChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 583 · function

```
IAsyncActionSequence & FAsyncActionSequence::PressChord(FKey Key1,FKey Key2,TCHAR Character)
```

Границы Ctags · строки 583–589

```
585 Вызывает InternalPress(Key1, 0)
586 Вызывает InternalPress(Key2, 0)
587 Вызывает InternalPress(Character)
588 Возвращает *this
```

<a id="sym-936349"></a>

## FAsyncActionSequence::PressChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 591 · function

```
IAsyncActionSequence & FAsyncActionSequence::PressChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,FKey Key2)
```

Границы Ctags · строки 591–597

```
593 Вызывает InternalEnsureFocus(ElementLocator)
594 Вызывает InternalPress(Key1, 0)
595 Вызывает InternalPress(Key2, 0)
596 Возвращает *this
```

<a id="sym-936350"></a>

## FAsyncActionSequence::PressChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 599 · function

```
IAsyncActionSequence & FAsyncActionSequence::PressChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,TCHAR Character)
```

Границы Ctags · строки 599–605

```
601 Вызывает InternalEnsureFocus(ElementLocator)
602 Вызывает InternalPress(Key1, 0)
603 Вызывает InternalPress(Character)
604 Возвращает *this
```

<a id="sym-936351"></a>

## FAsyncActionSequence::PressChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 607 · function

```
IAsyncActionSequence & FAsyncActionSequence::PressChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,FKey Key2,FKey Key3)
```

Границы Ctags · строки 607–614

```
609 Вызывает InternalEnsureFocus(ElementLocator)
610 Вызывает InternalPress(Key1, 0)
611 Вызывает InternalPress(Key2, 0)
612 Вызывает InternalPress(Key3, 0)
613 Возвращает *this
```

<a id="sym-936352"></a>

## FAsyncActionSequence::PressChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 616 · function

```
IAsyncActionSequence & FAsyncActionSequence::PressChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,FKey Key2,TCHAR Character)
```

Границы Ctags · строки 616–623

```
618 Вызывает InternalEnsureFocus(ElementLocator)
619 Вызывает InternalPress(Key1, 0)
620 Вызывает InternalPress(Key2, 0)
621 Вызывает InternalPress(Character)
622 Возвращает *this
```

<a id="sym-936353"></a>

## FAsyncActionSequence::Release

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 625 · function

```
IAsyncActionSequence & FAsyncActionSequence::Release(TCHAR Character)
```

Границы Ctags · строки 625–629

```
627 Вызывает InternalRelease(Character)
628 Возвращает *this
```

<a id="sym-936354"></a>

## FAsyncActionSequence::Release

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 631 · function

```
IAsyncActionSequence & FAsyncActionSequence::Release(FKey Key)
```

Границы Ctags · строки 631–635

```
633 Вызывает InternalRelease(Key, 0)
634 Возвращает *this
```

<a id="sym-936355"></a>

## FAsyncActionSequence::Release

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 637 · function

```
IAsyncActionSequence & FAsyncActionSequence::Release(EMouseButtons::Type MouseButton)
```

Границы Ctags · строки 637–641

```
639 Вызывает InternalRelease(MouseButton)
640 Возвращает *this
```

<a id="sym-936356"></a>

## FAsyncActionSequence::Release

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 643 · function

```
IAsyncActionSequence & FAsyncActionSequence::Release(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,TCHAR Character)
```

Границы Ctags · строки 643–648

```
645 Вызывает InternalEnsureFocus(ElementLocator)
646 Вызывает InternalRelease(Character)
647 Возвращает *this
```

<a id="sym-936357"></a>

## FAsyncActionSequence::Release

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 650 · function

```
IAsyncActionSequence & FAsyncActionSequence::Release(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key)
```

Границы Ctags · строки 650–655

```
652 Вызывает InternalEnsureFocus(ElementLocator)
653 Вызывает InternalRelease(Key, 0)
654 Возвращает *this
```

<a id="sym-936358"></a>

## FAsyncActionSequence::Release

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 657 · function

```
IAsyncActionSequence & FAsyncActionSequence::Release(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,EMouseButtons::Type MouseButton)
```

Границы Ctags · строки 657–662

```
659 Вызывает InternalMoveToElement(ElementLocator, EElementAnchor::CENTER, 0, 0)
660 Вызывает InternalRelease(MouseButton)
661 Возвращает *this
```

<a id="sym-936359"></a>

## FAsyncActionSequence::ReleaseChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 664 · function

```
IAsyncActionSequence & FAsyncActionSequence::ReleaseChord(FKey Key1,FKey Key2)
```

Границы Ctags · строки 664–669

```
666 Вызывает InternalRelease(Key2, 0)
667 Вызывает InternalRelease(Key1, 0)
668 Возвращает *this
```

<a id="sym-936360"></a>

## FAsyncActionSequence::ReleaseChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 671 · function

```
IAsyncActionSequence & FAsyncActionSequence::ReleaseChord(FKey Key1,TCHAR Character)
```

Границы Ctags · строки 671–676

```
673 Вызывает InternalRelease(Character)
674 Вызывает InternalRelease(Key1, 0)
675 Возвращает *this
```

<a id="sym-936361"></a>

## FAsyncActionSequence::ReleaseChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 678 · function

```
IAsyncActionSequence & FAsyncActionSequence::ReleaseChord(FKey Key1,FKey Key2,FKey Key3)
```

Границы Ctags · строки 678–684

```
680 Вызывает InternalRelease(Key3, 0)
681 Вызывает InternalRelease(Key2, 0)
682 Вызывает InternalRelease(Key1, 0)
683 Возвращает *this
```

<a id="sym-936362"></a>

## FAsyncActionSequence::ReleaseChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 686 · function

```
IAsyncActionSequence & FAsyncActionSequence::ReleaseChord(FKey Key1,FKey Key2,TCHAR Character)
```

Границы Ctags · строки 686–692

```
688 Вызывает InternalRelease(Character)
689 Вызывает InternalRelease(Key2, 0)
690 Вызывает InternalRelease(Key1, 0)
691 Возвращает *this
```

<a id="sym-936363"></a>

## FAsyncActionSequence::ReleaseChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 694 · function

```
IAsyncActionSequence & FAsyncActionSequence::ReleaseChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,FKey Key2)
```

Границы Ctags · строки 694–700

```
696 Вызывает InternalEnsureFocus(ElementLocator)
697 Вызывает InternalRelease(Key2, 0)
698 Вызывает InternalRelease(Key1, 0)
699 Возвращает *this
```

<a id="sym-936364"></a>

## FAsyncActionSequence::ReleaseChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 702 · function

```
IAsyncActionSequence & FAsyncActionSequence::ReleaseChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,TCHAR Character)
```

Границы Ctags · строки 702–708

```
704 Вызывает InternalEnsureFocus(ElementLocator)
705 Вызывает InternalRelease(Character)
706 Вызывает InternalRelease(Key1, 0)
707 Возвращает *this
```

<a id="sym-936365"></a>

## FAsyncActionSequence::ReleaseChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 710 · function

```
IAsyncActionSequence & FAsyncActionSequence::ReleaseChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,FKey Key2,FKey Key3)
```

Границы Ctags · строки 710–717

```
712 Вызывает InternalEnsureFocus(ElementLocator)
713 Вызывает InternalRelease(Key3, 0)
714 Вызывает InternalRelease(Key2, 0)
715 Вызывает InternalRelease(Key1, 0)
716 Возвращает *this
```

<a id="sym-936366"></a>

## FAsyncActionSequence::ReleaseChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 719 · function

```
IAsyncActionSequence & FAsyncActionSequence::ReleaseChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,FKey Key2,TCHAR Character)
```

Границы Ctags · строки 719–726

```
721 Вызывает InternalEnsureFocus(ElementLocator)
722 Вызывает InternalRelease(Character)
723 Вызывает InternalRelease(Key2, 0)
724 Вызывает InternalRelease(Key1, 0)
725 Возвращает *this
```

<a id="sym-936367"></a>

## FAsyncActionSequence::Focus

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 728 · function

```
IAsyncActionSequence & FAsyncActionSequence::Focus(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Границы Ctags · строки 728–732

```
730 Вызывает InternalFocus(ElementLocator)
731 Возвращает *this
```

<a id="sym-936368"></a>

## FAsyncActionSequence::Focus

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 734 · function

```
IAsyncActionSequence & FAsyncActionSequence::Focus(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,uint32 UserFocus)
```

Границы Ctags · строки 734–738

```
736 Вызывает InternalFocus(ElementLocator, UserFocus)
737 Возвращает *this
```

<a id="sym-936369"></a>

## FAsyncActionSequence::Perform

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 740 · function

```
TAsyncResult<bool> FAsyncActionSequence::Perform()
```

AST · строки 740–762

```
742 Если (!Application->IsHandlingMessages())
744   Возвращает false
747 Если (!AsyncDriver->PinActionSequence(SharedThis(this)))
749   Возвращает false
752 Объявляет — TWeakPtr<FAsyncActionSequence, ESPMode::ThreadSafe> LocalWeakThis(SharedThis(this));
753 Вызывает StepsExecutor->OnCompleted([LocalWeakThis]() { if (TSharedPtr<FAsyncActionSequence, ESPMode::ThreadSafe> Sequence = LocalWeakThis.Pin()) { Sequence->AsyncDriver->UnpinActionSequence(Sequence); } })
761 Возвращает StepsExecutor->Execute()
```

<a id="sym-936370"></a>

## FAsyncActionSequence::Perform::__anon59d642d60202

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 754 · function

```
FAsyncActionSequence::Perform::__anon59d642d60202()
```

Лямбда AST · строки 754–759

```
753 Захват лямбды — [LocalWeakThis]
755 Если (TSharedPtr<FAsyncActionSequence, ESPMode::ThreadSafe> Sequence = LocalWeakThis.Pin())
757   Вызывает Sequence->AsyncDriver->UnpinActionSequence(Sequence)
```

<a id="sym-936371"></a>

## FAsyncActionSequence::FAsyncActionSequence

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 766 · function

```
FAsyncActionSequence::FAsyncActionSequence(const TSharedRef<FAsyncAutomationDriver,ESPMode::ThreadSafe> & InAsyncDriver,const TSharedRef<FAutomatedApplication,ESPMode::ThreadSafe> & InApplication,const TSharedRef<IStepExecutor,ESPMode::ThreadSafe> & InStepsExecutor)
```

AST · строки 766–773

```
770 Инициализирует — : AsyncDriver(InAsyncDriver) , Application(InApplication) , StepsExecutor(InStepsExecutor)
773 Пустое тело функции.
```

<a id="sym-936372"></a>

## FAsyncActionSequence::InternalWait

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 775 · function

```
void FAsyncActionSequence::InternalWait(const FDriverWaitDelegate & Delegate)
```

AST · строки 775–795

```
777 Вызывает StepsExecutor->Add([this, Delegate](const FTimespan& TotalProcessTime) -> FStepResult { if (Delegate.IsBound()) { FDriverWaitResponse Response = Delegate.Execute(TotalProcessTime); if (Response.State == FDriverWaitResponse::EState::WAIT) { return FStep::Wait(Response.NextWait); } else if (Response.State == FDriverWaitResponse::EState::FAILED) { return FStep::Failed(); } } return FStep::Done(); })
```

<a id="sym-936373"></a>

## FAsyncActionSequence::InternalWait::__anon59d642d60302

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 777 · function

```
FStepResult FAsyncActionSequence::InternalWait::__anon59d642d60302(const FTimespan& TotalProcessTime)
```

Лямбда AST · строки 777–794

```
777 Захват лямбды — [this, Delegate]
779 Если (Delegate.IsBound())
781   Объявляет — FDriverWaitResponse Response = Delegate.Execute(TotalProcessTime);
783   Если (Response.State == FDriverWaitResponse::EState::WAIT)
785     Возвращает FStep::Wait(Response.NextWait)
787   Иначе
787     Если (Response.State == FDriverWaitResponse::EState::FAILED)
789       Возвращает FStep::Failed()
793 Возвращает FStep::Done()
```

<a id="sym-936374"></a>

## FAsyncActionSequence::InternalMoveToElement

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 797 · function

```
void FAsyncActionSequence::InternalMoveToElement(const TSharedPtr<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,EElementAnchor Anchor,float XOffset,float YOffset)
```

AST · строки 797–925

```
799 Вызывает StepsExecutor->Add([this, ElementLocator, Anchor, XOffset, YOffset](const FTimespan& EnsureElementTotalProcessTime) -> FStepResult { TSharedPtr<IApplicationElement> Element; FStepResult Result = FActionSequenceExtensions::LocateElement(AsyncDriver, ElementLocator, EnsureElementTotalProcessTime, Element); if (Result.State != FStepResult::EState::DONE) { return Result; } if (!Element->IsVisible()) { const TSharedPtr<IApplicationElement> ParentElement = Element->GetScrollableParent(); if (ParentElement.IsValid()) { const TSharedRef<IElementLocator, ESPMode::ThreadSafe> ParentElementLocator = ParentElement->CreateLocator(); StepsExecutor->InsertNext([this, ElementLocator, ParentElementLocator, Anchor, XOffset, YOffset](const FTimespan& ScrollToElementTotalProcessTime) -> FStepResult { TSharedPtr<IApplicationElement> ScrollableParentElement; FStepResult ParentResult = FActionSequenceExtensions::LocateElement(AsyncDriver, ParentElementLocator, ScrollToElementTotalProcessTime, ScrollableParentElement); if (ParentResult.State != FStepResult::EState::DONE) { return ParentResult; } TSharedPtr<IApplicationElement> DesiredElement; FStepResult ChildResult = FActionSequenceExtensions::LocateElement(AsyncDriver, ElementLocator, ScrollToElementTotalProcessTime, DesiredElement); if (ChildResult.State != FStepResult::EState::DONE) { return ChildResult; } const FVector2D Position = ScrollableParentElement->GetAbsolutePosition(); FVector2D CursorPosition(Position.X + XOffset, Position.Y + YOffset); if (Anchor == EElementAnchor::CENTER) { const FVector2D Size = ScrollableParentElement->GetSize(); CursorPosition.X += Size.X / 2; CursorPosition.Y += Size.Y / 2; } else if (Anchor == EElementAnchor::TOP_LEFT_CORNER) { // do nothing } else { check(TEXT("Unknown MoveToElement Anchor specified")); return FStep::Failed(); } Application->Cursor->SetPosition(CursorPosition.X, CursorPosition.Y); Application->GetRealMessageHandler()->OnMouseMove(); const FVector2D ChildLocation = DesiredElement->GetAbsolutePosition(); EOrientation ScrollOrientation; if (ScrollableParentElement->IsScrollable(ScrollOrientation)) { if (ScrollOrientation == Orient_Horizontal) { if (ChildLocation.X < CursorPosition.X) { InternalScrollUntil(ParentElementLocator, ElementLocator, 1); } else if (ChildLocation.X > CursorPosition.X) { InternalScrollUntil(ParentElementLocator, ElementLocator, -1); } } else if (ScrollOrientation == Orient_Vertical) { if (ChildLocation.Y < CursorPosition.Y) { InternalScrollUntil(ParentElementLocator, ElementLocator, 1); } else if (ChildLocation.Y > CursorPosition.Y) { InternalScrollUntil(ParentElementLocator, ElementLocator, -1); } } } return FStep::Done(); }); } } return FStep::Done(); })
892 Вызывает StepsExecutor->Add([this, ElementLocator, Anchor, XOffset, YOffset](const FTimespan& TotalProcessTime) -> FStepResult { TSharedPtr<IApplicationElement> Element; FStepResult Result = FActionSequenceExtensions::LocateElement(AsyncDriver, ElementLocator, TotalProcessTime, Element); if (Result.State != FStepResult::EState::DONE) { return Result; } const FVector2D Position = Element->GetAbsolutePosition(); FVector2D CursorPosition(Position.X + XOffset, Position.Y + YOffset); if (Anchor == EElementAnchor::CENTER) { const FVector2D Size = Element->GetSize(); CursorPosition.X += Size.X / 2; CursorPosition.Y += Size.Y / 2; } else if (Anchor == EElementAnchor::TOP_LEFT_CORNER) { // do nothing } else { check(TEXT("Unknown MoveToElement Anchor specified")); return FStep::Failed(); } Application->Cursor->SetPosition(CursorPosition.X, CursorPosition.Y); Application->GetRealMessageHandler()->OnMouseMove(); return FStep::Done(); })
```

<a id="sym-936375"></a>

## FAsyncActionSequence::InternalMoveToElement::__anon59d642d60402

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 799 · function

```
FStepResult FAsyncActionSequence::InternalMoveToElement::__anon59d642d60402(const FTimespan& EnsureElementTotalProcessTime)
```

Лямбда AST · строки 799–889

```
799 Захват лямбды — [this, ElementLocator, Anchor, XOffset, YOffset]
800 Объявляет — TSharedPtr<IApplicationElement> Element;
801 Объявляет — FStepResult Result = FActionSequenceExtensions::LocateElement(AsyncDriver, ElementLocator, EnsureElementTotalProcessTime, Element);
803 Если (Result.State != FStepResult::EState::DONE)
805   Возвращает Result
808 Если (!Element->IsVisible())
810   Объявляет — const TSharedPtr<IApplicationElement> ParentElement = Element->GetScrollableParent();
812   Если (ParentElement.IsValid())
814     Объявляет — const TSharedRef<IElementLocator, ESPMode::ThreadSafe> ParentElementLocator = ParentElement->CreateLocator();
815     Вызывает StepsExecutor->InsertNext([this, ElementLocator, ParentElementLocator, Anchor, XOffset, YOffset](const FTimespan& ScrollToElementTotalProcessTime) -> FStepResult { TSharedPtr<IApplicationElement> ScrollableParentElement; FStepResult ParentResult = FActionSequenceExtensions::LocateElement(AsyncDriver, ParentElementLocator, ScrollToElementTotalProcessTime, ScrollableParentElement); if (ParentResult.State != FStepResult::EState::DONE) { return ParentResult; } TSharedPtr<IApplicationElement> DesiredElement; FStepResult ChildResult = FActionSequenceExtensions::LocateElement(AsyncDriver, ElementLocator, ScrollToElementTotalProcessTime, DesiredElement); if (ChildResult.State != FStepResult::EState::DONE) { return ChildResult; } const FVector2D Position = ScrollableParentElement->GetAbsolutePosition(); FVector2D CursorPosition(Position.X + XOffset, Position.Y + YOffset); if (Anchor == EElementAnchor::CENTER) { const FVector2D Size = ScrollableParentElement->GetSize(); CursorPosition.X += Size.X / 2; CursorPosition.Y += Size.Y / 2; } else if (Anchor == EElementAnchor::TOP_LEFT_CORNER) { // do nothing } else { check(TEXT("Unknown MoveToElement Anchor specified")); return FStep::Failed(); } Application->Cursor->SetPosition(CursorPosition.X, CursorPosition.Y); Application->GetRealMessageHandler()->OnMouseMove(); const FVector2D ChildLocation = DesiredElement->GetAbsolutePosition(); EOrientation ScrollOrientation; if (ScrollableParentElement->IsScrollable(ScrollOrientation)) { if (ScrollOrientation == Orient_Horizontal) { if (ChildLocation.X < CursorPosition.X) { InternalScrollUntil(ParentElementLocator, ElementLocator, 1); } else if (ChildLocation.X > CursorPosition.X) { InternalScrollUntil(ParentElementLocator, ElementLocator, -1); } } else if (ScrollOrientation == Orient_Vertical) { if (ChildLocation.Y < CursorPosition.Y) { InternalScrollUntil(ParentElementLocator, ElementLocator, 1); } else if (ChildLocation.Y > CursorPosition.Y) { InternalScrollUntil(ParentElementLocator, ElementLocator, -1); } } } return FStep::Done(); })
888 Возвращает FStep::Done()
```

<a id="sym-936376"></a>

## FAsyncActionSequence::InternalMoveToElement::__anon59d642d60402::__anon59d642d60502

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 815 · function

```
FStepResult FAsyncActionSequence::InternalMoveToElement::__anon59d642d60402::__anon59d642d60502(const FTimespan& ScrollToElementTotalProcessTime)
```

Лямбда AST · строки 815–884

```
815 Захват лямбды — [this, ElementLocator, ParentElementLocator, Anchor, XOffset, YOffset]
816 Объявляет — TSharedPtr<IApplicationElement> ScrollableParentElement;
817 Объявляет — FStepResult ParentResult = FActionSequenceExtensions::LocateElement(AsyncDriver, ParentElementLocator, ScrollToElementTotalProcessTime, ScrollableParentElement);
819 Если (ParentResult.State != FStepResult::EState::DONE)
821   Возвращает ParentResult
824 Объявляет — TSharedPtr<IApplicationElement> DesiredElement;
825 Объявляет — FStepResult ChildResult = FActionSequenceExtensions::LocateElement(AsyncDriver, ElementLocator, ScrollToElementTotalProcessTime, DesiredElement);
827 Если (ChildResult.State != FStepResult::EState::DONE)
829   Возвращает ChildResult
832 Объявляет — const FVector2D Position = ScrollableParentElement->GetAbsolutePosition();
833 Объявляет — FVector2D CursorPosition(Position.X + XOffset, Position.Y + YOffset);
835 Если (Anchor == EElementAnchor::CENTER)
837   Объявляет — const FVector2D Size = ScrollableParentElement->GetSize();
838   Обновляет CursorPosition.X операцией += с Size.X / 2
839   Обновляет CursorPosition.Y операцией += с Size.Y / 2
841 Иначе
841   Если (Anchor == EElementAnchor::TOP_LEFT_CORNER)
845   Иначе
847     Вызывает check(TEXT("Unknown MoveToElement Anchor specified"))
848     Возвращает FStep::Failed()
851 Вызывает Application->Cursor->SetPosition(CursorPosition.X, CursorPosition.Y)
852 Вызывает Application->GetRealMessageHandler()->OnMouseMove()
854 Объявляет — const FVector2D ChildLocation = DesiredElement->GetAbsolutePosition();
856 Объявляет — EOrientation ScrollOrientation;
857 Если (ScrollableParentElement->IsScrollable(ScrollOrientation))
859   Если (ScrollOrientation == Orient_Horizontal)
861     Если (ChildLocation.X < CursorPosition.X)
863       Вызывает InternalScrollUntil(ParentElementLocator, ElementLocator, 1)
865     Иначе
865       Если (ChildLocation.X > CursorPosition.X)
867         Вызывает InternalScrollUntil(ParentElementLocator, ElementLocator, -1)
870   Иначе
870     Если (ScrollOrientation == Orient_Vertical)
872       Если (ChildLocation.Y < CursorPosition.Y)
874         Вызывает InternalScrollUntil(ParentElementLocator, ElementLocator, 1)
876       Иначе
876         Если (ChildLocation.Y > CursorPosition.Y)
878           Вызывает InternalScrollUntil(ParentElementLocator, ElementLocator, -1)
883 Возвращает FStep::Done()
```

<a id="sym-936377"></a>

## FAsyncActionSequence::InternalMoveToElement::__anon59d642d60602

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 892 · function

```
FStepResult FAsyncActionSequence::InternalMoveToElement::__anon59d642d60602(const FTimespan& TotalProcessTime)
```

Лямбда AST · строки 892–924

```
892 Захват лямбды — [this, ElementLocator, Anchor, XOffset, YOffset]
893 Объявляет — TSharedPtr<IApplicationElement> Element;
894 Объявляет — FStepResult Result = FActionSequenceExtensions::LocateElement(AsyncDriver, ElementLocator, TotalProcessTime, Element);
896 Если (Result.State != FStepResult::EState::DONE)
898   Возвращает Result
901 Объявляет — const FVector2D Position = Element->GetAbsolutePosition();
902 Объявляет — FVector2D CursorPosition(Position.X + XOffset, Position.Y + YOffset);
904 Если (Anchor == EElementAnchor::CENTER)
906   Объявляет — const FVector2D Size = Element->GetSize();
907   Обновляет CursorPosition.X операцией += с Size.X / 2
908   Обновляет CursorPosition.Y операцией += с Size.Y / 2
910 Иначе
910   Если (Anchor == EElementAnchor::TOP_LEFT_CORNER)
914   Иначе
916     Вызывает check(TEXT("Unknown MoveToElement Anchor specified"))
917     Возвращает FStep::Failed()
920 Вызывает Application->Cursor->SetPosition(CursorPosition.X, CursorPosition.Y)
921 Вызывает Application->GetRealMessageHandler()->OnMouseMove()
923 Возвращает FStep::Done()
```

<a id="sym-936378"></a>

## FAsyncActionSequence::InternalMoveByOffset

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 927 · function

```
void FAsyncActionSequence::InternalMoveByOffset(float XOffset,float YOffset)
```

AST · строки 927–938

```
929 Вызывает StepsExecutor->Add([this, XOffset, YOffset](const FTimespan& TotalProcessTime) -> FStepResult { FVector2D CurrentPosition = Application->Cursor->GetPosition(); Application->Cursor->SetPosition(CurrentPosition.X + XOffset, CurrentPosition.Y + YOffset); Application->GetRealMessageHandler()->OnMouseMove(); return FStep::Done(); })
```

<a id="sym-936379"></a>

## FAsyncActionSequence::InternalMoveByOffset::__anon59d642d60702

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 929 · function

```
FStepResult FAsyncActionSequence::InternalMoveByOffset::__anon59d642d60702(const FTimespan& TotalProcessTime)
```

Лямбда AST · строки 929–937

```
929 Захват лямбды — [this, XOffset, YOffset]
931 Объявляет — FVector2D CurrentPosition = Application->Cursor->GetPosition();
933 Вызывает Application->Cursor->SetPosition(CurrentPosition.X + XOffset, CurrentPosition.Y + YOffset)
934 Вызывает Application->GetRealMessageHandler()->OnMouseMove()
936 Возвращает FStep::Done()
```

<a id="sym-936380"></a>

## FAsyncActionSequence::InternalMoveToPosition

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 940 · function

```
void FAsyncActionSequence::InternalMoveToPosition(const FVector2D & Position)
```

AST · строки 940–949

```
942 Вызывает StepsExecutor->Add([this, Position](const FTimespan& TotalProcessTime) -> FStepResult { Application->Cursor->SetPosition(Position.X, Position.Y); Application->GetRealMessageHandler()->OnMouseMove(); return FStep::Done(); })
```

<a id="sym-936381"></a>

## FAsyncActionSequence::InternalMoveToPosition::__anon59d642d60802

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 942 · function

```
FStepResult FAsyncActionSequence::InternalMoveToPosition::__anon59d642d60802(const FTimespan& TotalProcessTime)
```

Лямбда AST · строки 942–948

```
942 Захват лямбды — [this, Position]
944 Вызывает Application->Cursor->SetPosition(Position.X, Position.Y)
945 Вызывает Application->GetRealMessageHandler()->OnMouseMove()
947 Возвращает FStep::Done()
```

<a id="sym-936382"></a>

## FAsyncActionSequence::InternalScrollBy

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 951 · function

```
void FAsyncActionSequence::InternalScrollBy(float Delta)
```

AST · строки 951–957

```
953 Вызывает StepsExecutor->Add([this, Delta](const FTimespan& TotalProcessTime) -> FStepResult { Application->GetRealMessageHandler()->OnMouseWheel(Delta); return FStep::Done(); })
```

<a id="sym-936383"></a>

## FAsyncActionSequence::InternalScrollBy::__anon59d642d60902

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 953 · function

```
FStepResult FAsyncActionSequence::InternalScrollBy::__anon59d642d60902(const FTimespan& TotalProcessTime)
```

Лямбда AST · строки 953–956

```
953 Захват лямбды — [this, Delta]
954 Вызывает Application->GetRealMessageHandler()->OnMouseWheel(Delta)
955 Возвращает FStep::Done()
```

<a id="sym-936384"></a>

## FAsyncActionSequence::InternalScrollToBeginning

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 959 · function

```
void FAsyncActionSequence::InternalScrollToBeginning(const TSharedPtr<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,float Delta)
```

AST · строки 959–978

```
961 Вызывает StepsExecutor->Add([this, ElementLocator, Delta](const FTimespan& TotalProcessTime) -> FStepResult { TSharedPtr<IApplicationElement> Element; FStepResult Result = FActionSequenceExtensions::LocateVisibleElement(AsyncDriver, ElementLocator, TotalProcessTime, Element); if (Result.State != FStepResult::EState::DONE) { return Result; } if (Element->IsScrolledToBeginning()) { return FStep::Done(); } Application->GetRealMessageHandler()->OnMouseWheel(Delta); return FStep::Wait(FTimespan::Zero()); })
```

<a id="sym-936385"></a>

## FAsyncActionSequence::InternalScrollToBeginning::__anon59d642d60a02

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 961 · function

```
FStepResult FAsyncActionSequence::InternalScrollToBeginning::__anon59d642d60a02(const FTimespan& TotalProcessTime)
```

Лямбда AST · строки 961–977

```
961 Захват лямбды — [this, ElementLocator, Delta]
962 Объявляет — TSharedPtr<IApplicationElement> Element;
963 Объявляет — FStepResult Result = FActionSequenceExtensions::LocateVisibleElement(AsyncDriver, ElementLocator, TotalProcessTime, Element);
965 Если (Result.State != FStepResult::EState::DONE)
967   Возвращает Result
970 Если (Element->IsScrolledToBeginning())
972   Возвращает FStep::Done()
975 Вызывает Application->GetRealMessageHandler()->OnMouseWheel(Delta)
976 Возвращает FStep::Wait(FTimespan::Zero())
```

<a id="sym-936386"></a>

## FAsyncActionSequence::InternalScrollToEnd

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 980 · function

```
void FAsyncActionSequence::InternalScrollToEnd(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,float Delta)
```

AST · строки 980–999

```
982 Вызывает StepsExecutor->Add([this, ElementLocator, Delta](const FTimespan& TotalProcessTime) -> FStepResult { TSharedPtr<IApplicationElement> Element; FStepResult Result = FActionSequenceExtensions::LocateVisibleElement(AsyncDriver, ElementLocator, TotalProcessTime, Element); if (Result.State != FStepResult::EState::DONE) { return Result; } if (Element->IsScrolledToEnd()) { return FStep::Done(); } Application->GetRealMessageHandler()->OnMouseWheel(Delta); return FStep::Wait(FTimespan::Zero()); })
```

<a id="sym-936387"></a>

## FAsyncActionSequence::InternalScrollToEnd::__anon59d642d60b02

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 982 · function

```
FStepResult FAsyncActionSequence::InternalScrollToEnd::__anon59d642d60b02(const FTimespan& TotalProcessTime)
```

Лямбда AST · строки 982–998

```
982 Захват лямбды — [this, ElementLocator, Delta]
983 Объявляет — TSharedPtr<IApplicationElement> Element;
984 Объявляет — FStepResult Result = FActionSequenceExtensions::LocateVisibleElement(AsyncDriver, ElementLocator, TotalProcessTime, Element);
986 Если (Result.State != FStepResult::EState::DONE)
988   Возвращает Result
991 Если (Element->IsScrolledToEnd())
993   Возвращает FStep::Done()
996 Вызывает Application->GetRealMessageHandler()->OnMouseWheel(Delta)
997 Возвращает FStep::Wait(FTimespan::Zero())
```

<a id="sym-936388"></a>

## FAsyncActionSequence::InternalScrollUntil

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1001 · function

```
void FAsyncActionSequence::InternalScrollUntil(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ScrollableElementLocator,const TSharedPtr<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,float Delta)
```

AST · строки 1001–1054

```
1003 Объявляет — const TFunction<FStepResult(const FTimespan&)> Step = [this, ScrollableElementLocator, ElementLocator, Delta](const FTimespan& TotalProcessTime) -> FStepResult { TSharedPtr<IApplicationElement> Element; FStepResult Result = FActionSequenceExtensions::LocateVisibleElement(AsyncDriver, ElementLocator, FTimespan::Zero(), Element); if (Result.State == FStepResult::EState::DONE) { return Result; } TSharedPtr<IApplicationElement> ScrollableElement; Result = FActionSequenceExtensions::LocateVisibleElement(AsyncDriver, ScrollableElementLocator, TotalProcessTime, ScrollableElement); if (Result.State != FStepResult::EState::DONE) { return Result; } if (Delta < 0.0f && ScrollableElement->IsScrolledToEnd()) { return FStep::Failed(); } else if (!(Delta < 0.0f) && ScrollableElement->IsScrolledToBeginning()) { return FStep::Failed(); } Application->GetRealMessageHandler()->OnMouseWheel(Delta); return FStep::Wait(FTimespan::Zero()); };
1035 Объявляет — const TFunction<FStepResult(const FTimespan&)> Wait = [this](const FTimespan& TotalProcessTime) -> FStepResult { if (TotalProcessTime < FTimespan::FromSeconds(0.5)) { return FStep::Wait(FTimespan::FromSeconds(0.5)); } return FStep::Done(); };
1044 Если (StepsExecutor->IsExecuting())
1046   Вызывает StepsExecutor->InsertNext(Wait)
1047   Вызывает StepsExecutor->InsertNext(Step)
1049 Иначе
1051   Вызывает StepsExecutor->Add(Step)
1052   Вызывает StepsExecutor->Add(Wait)
```

<a id="sym-936389"></a>

## FAsyncActionSequence::InternalScrollUntil::__anon59d642d60c02

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1003 · function

```
FStepResult FAsyncActionSequence::InternalScrollUntil::__anon59d642d60c02(const FTimespan& TotalProcessTime)
```

Лямбда AST · строки 1003–1031

```
1003 Захват лямбды — [this, ScrollableElementLocator, ElementLocator, Delta]
1004 Объявляет — TSharedPtr<IApplicationElement> Element;
1005 Объявляет — FStepResult Result = FActionSequenceExtensions::LocateVisibleElement(AsyncDriver, ElementLocator, FTimespan::Zero(), Element);
1007 Если (Result.State == FStepResult::EState::DONE)
1009   Возвращает Result
1012 Объявляет — TSharedPtr<IApplicationElement> ScrollableElement;
1013 Записывает в Result значение FActionSequenceExtensions::LocateVisibleElement(AsyncDriver, ScrollableElementLocator, TotalProcessTime, ScrollableElement)
1015 Если (Result.State != FStepResult::EState::DONE)
1017   Возвращает Result
1020 Если (Delta < 0.0f && ScrollableElement->IsScrolledToEnd())
1022   Возвращает FStep::Failed()
1024 Иначе
1024   Если (!(Delta < 0.0f) && ScrollableElement->IsScrolledToBeginning())
1026     Возвращает FStep::Failed()
1029 Вызывает Application->GetRealMessageHandler()->OnMouseWheel(Delta)
1030 Возвращает FStep::Wait(FTimespan::Zero())
```

<a id="sym-936390"></a>

## FAsyncActionSequence::InternalScrollUntil::__anon59d642d60d02

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1035 · function

```
FStepResult FAsyncActionSequence::InternalScrollUntil::__anon59d642d60d02(const FTimespan& TotalProcessTime)
```

Лямбда AST · строки 1035–1042

```
1035 Захват лямбды — [this]
1036 Если (TotalProcessTime < FTimespan::FromSeconds(0.5))
1038   Возвращает FStep::Wait(FTimespan::FromSeconds(0.5))
1041 Возвращает FStep::Done()
```

<a id="sym-936391"></a>

## FAsyncActionSequence::InternalClick

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1056 · function

```
void FAsyncActionSequence::InternalClick(const TSharedPtr<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,EMouseButtons::Type MouseButton)
```

AST · строки 1056–1060

```
1058 Вызывает InternalPress(ElementLocator, MouseButton)
1059 Вызывает InternalRelease(MouseButton)
```

<a id="sym-936392"></a>

## FAsyncActionSequence::InternalDoubleClick

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1062 · function

```
void FAsyncActionSequence::InternalDoubleClick(const TSharedPtr<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,EMouseButtons::Type MouseButton)
```

AST · строки 1062–1129

```
1064 Вызывает InternalActivateWindow(ElementLocator)
1067 Вызывает StepsExecutor->Add([this, ElementLocator, MouseButton](const FTimespan& TotalProcessTime) -> FStepResult { TSharedPtr<IApplicationElement> Element; FStepResult Result = FActionSequenceExtensions::LocateVisibleInteractableElement(AsyncDriver, ElementLocator, TotalProcessTime, Element); if (Result.State != FStepResult::EState::DONE) { return Result; } if (!Element->IsHovered()) { if (TotalProcessTime >= AsyncDriver->GetConfiguration()->ImplicitWait) { FAutomationDriverLogging::CannotClickUnhoveredElement(ElementLocator); return FStep::Failed(); } return FStep::Wait(1); } const TSharedPtr<FGenericWindow> Window = Element->GetWindow(); if (!Window.IsValid()) { FAutomationDriverLogging::ElementHasNoWindow(ElementLocator); return FStep::Failed(); } Application->GetRealMessageHandler()->OnMouseDown(Window.ToSharedRef(), MouseButton); AsyncDriver->TrackPress(MouseButton); TWeakPtr<FGenericWindow> WeakWindow(Window); // Send double click event StepsExecutor->InsertNext([this, WeakWindow, MouseButton](const FTimespan& DoubleClickEventTotalProcessTime) -> FStepResult { const TSharedPtr<FGenericWindow> TargetWindow = WeakWindow.Pin(); if (TargetWindow.IsValid()) { Application->GetRealMessageHandler()->OnMouseDoubleClick(TargetWindow.ToSharedRef(), MouseButton); // Send mouse up event StepsExecutor->InsertNext([this, MouseButton](const FTimespan& SecondMouseUpEventTotalProcessTime) -> FStepResult { Application->GetRealMessageHandler()->OnMouseUp(MouseButton); AsyncDriver->TrackRelease(MouseButton); return FStep::Done(0); }); } return FStep::Done(0); }); // Send mouse up event StepsExecutor->InsertNext([this, MouseButton](const FTimespan& FirstMouseUpEventTotalProcessTime) -> FStepResult { Application->GetRealMessageHandler()->OnMouseUp(MouseButton); AsyncDriver->TrackRelease(MouseButton); return FStep::Done(0); }); return FStep::Done(0); })
```

<a id="sym-936393"></a>

## FAsyncActionSequence::InternalDoubleClick::__anon59d642d60e02

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1067 · function

```
FStepResult FAsyncActionSequence::InternalDoubleClick::__anon59d642d60e02(const FTimespan& TotalProcessTime)
```

Лямбда AST · строки 1067–1128

```
1067 Захват лямбды — [this, ElementLocator, MouseButton]
1068 Объявляет — TSharedPtr<IApplicationElement> Element;
1069 Объявляет — FStepResult Result = FActionSequenceExtensions::LocateVisibleInteractableElement(AsyncDriver, ElementLocator, TotalProcessTime, Element);
1071 Если (Result.State != FStepResult::EState::DONE)
1073   Возвращает Result
1076 Если (!Element->IsHovered())
1078   Если (TotalProcessTime >= AsyncDriver->GetConfiguration()->ImplicitWait)
1080     Вызывает FAutomationDriverLogging::CannotClickUnhoveredElement(ElementLocator)
1081     Возвращает FStep::Failed()
1084   Возвращает FStep::Wait(1)
1087 Объявляет — const TSharedPtr<FGenericWindow> Window = Element->GetWindow();
1088 Если (!Window.IsValid())
1090   Вызывает FAutomationDriverLogging::ElementHasNoWindow(ElementLocator)
1091   Возвращает FStep::Failed()
1094 Вызывает Application->GetRealMessageHandler()->OnMouseDown(Window.ToSharedRef(), MouseButton)
1095 Вызывает AsyncDriver->TrackPress(MouseButton)
1097 Объявляет — TWeakPtr<FGenericWindow> WeakWindow(Window);
1100 Вызывает StepsExecutor->InsertNext([this, WeakWindow, MouseButton](const FTimespan& DoubleClickEventTotalProcessTime) -> FStepResult { const TSharedPtr<FGenericWindow> TargetWindow = WeakWindow.Pin(); if (TargetWindow.IsValid()) { Application->GetRealMessageHandler()->OnMouseDoubleClick(TargetWindow.ToSharedRef(), MouseButton); // Send mouse up event StepsExecutor->InsertNext([this, MouseButton](const FTimespan& SecondMouseUpEventTotalProcessTime) -> FStepResult { Application->GetRealMessageHandler()->OnMouseUp(MouseButton); AsyncDriver->TrackRelease(MouseButton); return FStep::Done(0); }); } return FStep::Done(0); })
1120 Вызывает StepsExecutor->InsertNext([this, MouseButton](const FTimespan& FirstMouseUpEventTotalProcessTime) -> FStepResult { Application->GetRealMessageHandler()->OnMouseUp(MouseButton); AsyncDriver->TrackRelease(MouseButton); return FStep::Done(0); })
1127 Возвращает FStep::Done(0)
```

<a id="sym-936394"></a>

## FAsyncActionSequence::InternalDoubleClick::__anon59d642d60e02::__anon59d642d60f02

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1100 · function

```
FStepResult FAsyncActionSequence::InternalDoubleClick::__anon59d642d60e02::__anon59d642d60f02(const FTimespan& DoubleClickEventTotalProcessTime)
```

Лямбда AST · строки 1100–1117

```
1100 Захват лямбды — [this, WeakWindow, MouseButton]
1101 Объявляет — const TSharedPtr<FGenericWindow> TargetWindow = WeakWindow.Pin();
1103 Если (TargetWindow.IsValid())
1105   Вызывает Application->GetRealMessageHandler()->OnMouseDoubleClick(TargetWindow.ToSharedRef(), MouseButton)
1108   Вызывает StepsExecutor->InsertNext([this, MouseButton](const FTimespan& SecondMouseUpEventTotalProcessTime) -> FStepResult { Application->GetRealMessageHandler()->OnMouseUp(MouseButton); AsyncDriver->TrackRelease(MouseButton); return FStep::Done(0); })
1116 Возвращает FStep::Done(0)
```

<a id="sym-936395"></a>

## FAsyncActionSequence::InternalDoubleClick::__anon59d642d60e02::__anon59d642d60f02::__anon59d642d61002

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1108 · function

```
FStepResult FAsyncActionSequence::InternalDoubleClick::__anon59d642d60e02::__anon59d642d60f02::__anon59d642d61002(const FTimespan& SecondMouseUpEventTotalProcessTime)
```

Лямбда AST · строки 1108–1113

```
1108 Захват лямбды — [this, MouseButton]
1109 Вызывает Application->GetRealMessageHandler()->OnMouseUp(MouseButton)
1110 Вызывает AsyncDriver->TrackRelease(MouseButton)
1112 Возвращает FStep::Done(0)
```

<a id="sym-936396"></a>

## FAsyncActionSequence::InternalDoubleClick::__anon59d642d60e02::__anon59d642d61102

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1120 · function

```
FStepResult FAsyncActionSequence::InternalDoubleClick::__anon59d642d60e02::__anon59d642d61102(const FTimespan& FirstMouseUpEventTotalProcessTime)
```

Лямбда AST · строки 1120–1125

```
1120 Захват лямбды — [this, MouseButton]
1121 Вызывает Application->GetRealMessageHandler()->OnMouseUp(MouseButton)
1122 Вызывает AsyncDriver->TrackRelease(MouseButton)
1124 Возвращает FStep::Done(0)
```

<a id="sym-936397"></a>

## FAsyncActionSequence::InternalSendKey

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1131 · function

```
void FAsyncActionSequence::InternalSendKey(FKey Key,TCHAR Char)
```

AST · строки 1131–1141

```
1133 Объявляет — const uint32* KeyCodePtr;
1134 Объявляет — const uint32* CharCodePtr;
1135 Вызывает FInputKeyManager::Get().GetCodesFromKey(Key, KeyCodePtr, CharCodePtr)
1137 Объявляет — int32 KeyCode = (KeyCodePtr == nullptr) ? 0 : *KeyCodePtr;
1138 Объявляет — int32 CharCode = (CharCodePtr == nullptr) ? Char : *CharCodePtr;
1140 Вызывает InternalSendKey(KeyCode, CharCode)
```

<a id="sym-936398"></a>

## FAsyncActionSequence::InternalSendKey

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1143 · function

```
void FAsyncActionSequence::InternalSendKey(int32 KeyCode,int32 CharCode)
```

AST · строки 1143–1147

```
1145 Вызывает InternalPress(KeyCode, CharCode)
1146 Вызывает InternalRelease(KeyCode, CharCode)
```

<a id="sym-936399"></a>

## FAsyncActionSequence::InternalActivateWindow

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1149 · function

```
void FAsyncActionSequence::InternalActivateWindow(const TSharedPtr<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

AST · строки 1149–1176

```
1152 Вызывает StepsExecutor->Add([this, ElementLocator](const FTimespan& TotalProcessTime) -> FStepResult { TSharedPtr<IApplicationElement> Element; FStepResult Result = FActionSequenceExtensions::LocateElement(AsyncDriver, ElementLocator, TotalProcessTime, Element); if (Result.State != FStepResult::EState::DONE) { return Result; } const TSharedPtr<FGenericWindow> Window = Element->GetWindow(); if (!Window.IsValid()) { FAutomationDriverLogging::ElementHasNoWindow(ElementLocator); return FStep::Failed(); } TSharedPtr<SWindow> ActiveWindow = FSlateApplication::Get().GetActiveTopLevelWindow(); if (!ActiveWindow.IsValid() || ActiveWindow->GetNativeWindow() != Window) { Window->SetWindowFocus(); } return FStep::Done(); })
```

<a id="sym-936400"></a>

## FAsyncActionSequence::InternalActivateWindow::__anon59d642d61202

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1152 · function

```
FStepResult FAsyncActionSequence::InternalActivateWindow::__anon59d642d61202(const FTimespan& TotalProcessTime)
```

Лямбда AST · строки 1152–1175

```
1152 Захват лямбды — [this, ElementLocator]
1153 Объявляет — TSharedPtr<IApplicationElement> Element;
1154 Объявляет — FStepResult Result = FActionSequenceExtensions::LocateElement(AsyncDriver, ElementLocator, TotalProcessTime, Element);
1156 Если (Result.State != FStepResult::EState::DONE)
1158   Возвращает Result
1161 Объявляет — const TSharedPtr<FGenericWindow> Window = Element->GetWindow();
1162 Если (!Window.IsValid())
1164   Вызывает FAutomationDriverLogging::ElementHasNoWindow(ElementLocator)
1165   Возвращает FStep::Failed()
1168 Объявляет — TSharedPtr<SWindow> ActiveWindow = FSlateApplication::Get().GetActiveTopLevelWindow();
1169 Если (!ActiveWindow.IsValid() || ActiveWindow->GetNativeWindow() != Window)
1171   Вызывает Window->SetWindowFocus()
1174 Возвращает FStep::Done()
```

<a id="sym-936401"></a>

## FAsyncActionSequence::InternalPress

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1178 · function

```
void FAsyncActionSequence::InternalPress(TCHAR Character)
```

AST · строки 1178–1186

```
1180 Объявляет — int32 KeyCode;
1181 Объявляет — int32 CharCode;
1182 Если (FActionSequenceExtensions::InterpreteCharacter(Character, &KeyCode, &CharCode))
1184   Вызывает InternalPress(KeyCode, CharCode)
```

<a id="sym-936402"></a>

## FAsyncActionSequence::InternalPress

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1188 · function

```
void FAsyncActionSequence::InternalPress(FKey Key,TCHAR Character)
```

AST · строки 1188–1198

```
1190 Объявляет — const uint32* KeyCodePtr;
1191 Объявляет — const uint32* CharCodePtr;
1192 Вызывает FInputKeyManager::Get().GetCodesFromKey(Key, KeyCodePtr, CharCodePtr)
1194 Объявляет — int32 KeyCode = (KeyCodePtr == nullptr) ? 0 : *KeyCodePtr;
1195 Объявляет — int32 CharCode = (CharCodePtr == nullptr) ? Character : *CharCodePtr;
1197 Вызывает InternalPress(KeyCode, CharCode)
```

<a id="sym-936403"></a>

## FAsyncActionSequence::InternalPress

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1200 · function

```
void FAsyncActionSequence::InternalPress(int32 KeyCode,int32 CharCode)
```

AST · строки 1200–1217

```
1203 Вызывает StepsExecutor->Add([this, KeyCode, CharCode](const FTimespan& TotalProcessTime) -> FStepResult { if (!AsyncDriver->IsPressed(KeyCode, CharCode)) { Application->GetRealMessageHandler()->OnKeyDown(KeyCode, CharCode, false); AsyncDriver->TrackPress(KeyCode, CharCode); } return FStep::Done(); })
1213 Если (CharCode != 0)
1215   Вызывает InternalCharKey(CharCode, false)
```

<a id="sym-936404"></a>

## FAsyncActionSequence::InternalPress::__anon59d642d61302

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1203 · function

```
FStepResult FAsyncActionSequence::InternalPress::__anon59d642d61302(const FTimespan& TotalProcessTime)
```

Лямбда AST · строки 1203–1211

```
1203 Захват лямбды — [this, KeyCode, CharCode]
1204 Если (!AsyncDriver->IsPressed(KeyCode, CharCode))
1206   Вызывает Application->GetRealMessageHandler()->OnKeyDown(KeyCode, CharCode, false)
1207   Вызывает AsyncDriver->TrackPress(KeyCode, CharCode)
1210 Возвращает FStep::Done()
```

<a id="sym-936405"></a>

## FAsyncActionSequence::InternalPress

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1219 · function

```
void FAsyncActionSequence::InternalPress(const TSharedPtr<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,EMouseButtons::Type MouseButton)
```

AST · строки 1219–1259

```
1221 Вызывает InternalActivateWindow(ElementLocator)
1224 Вызывает StepsExecutor->Add([this, ElementLocator, MouseButton](const FTimespan& TotalProcessTime) -> FStepResult { TSharedPtr<IApplicationElement> Element; FStepResult Result = FActionSequenceExtensions::LocateVisibleInteractableElement(AsyncDriver, ElementLocator, TotalProcessTime, Element); if (Result.State != FStepResult::EState::DONE) { return Result; } if (!Element->IsHovered()) { if (TotalProcessTime >= AsyncDriver->GetConfiguration()->ImplicitWait) { FAutomationDriverLogging::CannotClickUnhoveredElement(ElementLocator); return FStep::Failed(); } return FStep::Wait(1); } const TSharedPtr<FGenericWindow> Window = Element->GetWindow(); if (!Window.IsValid()) { FAutomationDriverLogging::ElementHasNoWindow(ElementLocator); return FStep::Failed(); } if (!AsyncDriver->IsPressed(MouseButton)) { Application->GetRealMessageHandler()->OnMouseDown(Window.ToSharedRef(), MouseButton); AsyncDriver->TrackPress(MouseButton); } return FStep::Done(); })
```

<a id="sym-936406"></a>

## FAsyncActionSequence::InternalPress::__anon59d642d61402

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1224 · function

```
FStepResult FAsyncActionSequence::InternalPress::__anon59d642d61402(const FTimespan& TotalProcessTime)
```

Лямбда AST · строки 1224–1258

```
1224 Захват лямбды — [this, ElementLocator, MouseButton]
1225 Объявляет — TSharedPtr<IApplicationElement> Element;
1226 Объявляет — FStepResult Result = FActionSequenceExtensions::LocateVisibleInteractableElement(AsyncDriver, ElementLocator, TotalProcessTime, Element);
1228 Если (Result.State != FStepResult::EState::DONE)
1230   Возвращает Result
1233 Если (!Element->IsHovered())
1235   Если (TotalProcessTime >= AsyncDriver->GetConfiguration()->ImplicitWait)
1237     Вызывает FAutomationDriverLogging::CannotClickUnhoveredElement(ElementLocator)
1238     Возвращает FStep::Failed()
1241   Возвращает FStep::Wait(1)
1244 Объявляет — const TSharedPtr<FGenericWindow> Window = Element->GetWindow();
1245 Если (!Window.IsValid())
1247   Вызывает FAutomationDriverLogging::ElementHasNoWindow(ElementLocator)
1248   Возвращает FStep::Failed()
1251 Если (!AsyncDriver->IsPressed(MouseButton))
1253   Вызывает Application->GetRealMessageHandler()->OnMouseDown(Window.ToSharedRef(), MouseButton)
1254   Вызывает AsyncDriver->TrackPress(MouseButton)
1257 Возвращает FStep::Done()
```

<a id="sym-936407"></a>

## FAsyncActionSequence::InternalCharKey

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1261 · function

```
void FAsyncActionSequence::InternalCharKey(TCHAR Character,bool bIsRepeat)
```

AST · строки 1261–1269

```
1264 Вызывает StepsExecutor->Add([this, Character, bIsRepeat](const FTimespan& TotalProcessTime) -> FStepResult { TCHAR FinalCharacter = AsyncDriver->ProcessCharacterForControlCodes(Character); Application->GetRealMessageHandler()->OnKeyChar(FinalCharacter, bIsRepeat); return FStep::Done(); })
```

<a id="sym-936408"></a>

## FAsyncActionSequence::InternalCharKey::__anon59d642d61502

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1264 · function

```
FStepResult FAsyncActionSequence::InternalCharKey::__anon59d642d61502(const FTimespan& TotalProcessTime)
```

Лямбда AST · строки 1264–1268

```
1264 Захват лямбды — [this, Character, bIsRepeat]
1265 Объявляет — TCHAR FinalCharacter = AsyncDriver->ProcessCharacterForControlCodes(Character);
1266 Вызывает Application->GetRealMessageHandler()->OnKeyChar(FinalCharacter, bIsRepeat)
1267 Возвращает FStep::Done()
```

<a id="sym-936409"></a>

## FAsyncActionSequence::InternalRelease

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1271 · function

```
void FAsyncActionSequence::InternalRelease(TCHAR Character)
```

AST · строки 1271–1279

```
1273 Объявляет — int32 KeyCode;
1274 Объявляет — int32 CharCode;
1275 Если (FActionSequenceExtensions::InterpreteCharacter(Character, &KeyCode, &CharCode))
1277   Вызывает InternalRelease(KeyCode, CharCode)
```

<a id="sym-936410"></a>

## FAsyncActionSequence::InternalRelease

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1281 · function

```
void FAsyncActionSequence::InternalRelease(FKey Key,TCHAR Char)
```

AST · строки 1281–1291

```
1283 Объявляет — const uint32* KeyCodePtr;
1284 Объявляет — const uint32* CharCodePtr;
1285 Вызывает FInputKeyManager::Get().GetCodesFromKey(Key, KeyCodePtr, CharCodePtr)
1287 Объявляет — int32 KeyCode = (KeyCodePtr == nullptr) ? 0 : *KeyCodePtr;
1288 Объявляет — int32 CharCode = (CharCodePtr == nullptr) ? Char : *CharCodePtr;
1290 Вызывает InternalRelease(KeyCode, CharCode)
```

<a id="sym-936411"></a>

## FAsyncActionSequence::InternalRelease

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1293 · function

```
void FAsyncActionSequence::InternalRelease(int32 KeyCode,int32 CharCode)
```

AST · строки 1293–1304

```
1296 Вызывает StepsExecutor->Add([this, KeyCode, CharCode](const FTimespan& TotalProcessTime) -> FStepResult { if (AsyncDriver->IsPressed(KeyCode, CharCode)) { Application->GetRealMessageHandler()->OnKeyUp(KeyCode, CharCode, false); AsyncDriver->TrackRelease(KeyCode, CharCode); } return FStep::Done(); })
```

<a id="sym-936412"></a>

## FAsyncActionSequence::InternalRelease::__anon59d642d61602

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1296 · function

```
FStepResult FAsyncActionSequence::InternalRelease::__anon59d642d61602(const FTimespan& TotalProcessTime)
```

Лямбда AST · строки 1296–1303

```
1296 Захват лямбды — [this, KeyCode, CharCode]
1297 Если (AsyncDriver->IsPressed(KeyCode, CharCode))
1299   Вызывает Application->GetRealMessageHandler()->OnKeyUp(KeyCode, CharCode, false)
1300   Вызывает AsyncDriver->TrackRelease(KeyCode, CharCode)
1302 Возвращает FStep::Done()
```

<a id="sym-936413"></a>

## FAsyncActionSequence::InternalRelease

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1306 · function

```
void FAsyncActionSequence::InternalRelease(EMouseButtons::Type MouseButton)
```

AST · строки 1306–1317

```
1309 Вызывает StepsExecutor->Add([this, MouseButton](const FTimespan& TotalProcessTime) -> FStepResult { if (AsyncDriver->IsPressed(MouseButton)) { Application->GetRealMessageHandler()->OnMouseUp(MouseButton); AsyncDriver->TrackRelease(MouseButton); } return FStep::Done(); })
```

<a id="sym-936414"></a>

## FAsyncActionSequence::InternalRelease::__anon59d642d61702

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1309 · function

```
FStepResult FAsyncActionSequence::InternalRelease::__anon59d642d61702(const FTimespan& TotalProcessTime)
```

Лямбда AST · строки 1309–1316

```
1309 Захват лямбды — [this, MouseButton]
1310 Если (AsyncDriver->IsPressed(MouseButton))
1312   Вызывает Application->GetRealMessageHandler()->OnMouseUp(MouseButton)
1313   Вызывает AsyncDriver->TrackRelease(MouseButton)
1315 Возвращает FStep::Done()
```

<a id="sym-936415"></a>

## FAsyncActionSequence::InternalEnsureFocus

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1319 · function

```
void FAsyncActionSequence::InternalEnsureFocus(const TSharedPtr<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

AST · строки 1319–1337

```
1321 Вызывает StepsExecutor->Add([this, ElementLocator](const FTimespan& TotalProcessTime) -> FStepResult { TSharedPtr<IApplicationElement> Element; FStepResult Result = FActionSequenceExtensions::LocateVisibleElement(AsyncDriver, ElementLocator, TotalProcessTime, Element); if (Result.State != FStepResult::EState::DONE) { return Result; } if (!Element->HasFocusedDescendants()) { Element->Focus(); } return FStep::Done(); })
```

<a id="sym-936416"></a>

## FAsyncActionSequence::InternalEnsureFocus::__anon59d642d61802

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1321 · function

```
FStepResult FAsyncActionSequence::InternalEnsureFocus::__anon59d642d61802(const FTimespan& TotalProcessTime)
```

Лямбда AST · строки 1321–1336

```
1321 Захват лямбды — [this, ElementLocator]
1322 Объявляет — TSharedPtr<IApplicationElement> Element;
1323 Объявляет — FStepResult Result = FActionSequenceExtensions::LocateVisibleElement(AsyncDriver, ElementLocator, TotalProcessTime, Element);
1325 Если (Result.State != FStepResult::EState::DONE)
1327   Возвращает Result
1330 Если (!Element->HasFocusedDescendants())
1332   Вызывает Element->Focus()
1335 Возвращает FStep::Done()
```

<a id="sym-936417"></a>

## FAsyncActionSequence::InternalFocus

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1339 · function

```
void FAsyncActionSequence::InternalFocus(const TSharedPtr<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

AST · строки 1339–1357

```
1341 Вызывает StepsExecutor->Add([this, ElementLocator](const FTimespan& TotalProcessTime) -> FStepResult { TSharedPtr<IApplicationElement> Element; FStepResult Result = FActionSequenceExtensions::LocateVisibleElement(AsyncDriver, ElementLocator, TotalProcessTime, Element); if (Result.State != FStepResult::EState::DONE) { return Result; } if (!Element->IsFocused()) { Element->Focus(); } return FStep::Done(); })
```

<a id="sym-936418"></a>

## FAsyncActionSequence::InternalFocus::__anon59d642d61902

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1341 · function

```
FStepResult FAsyncActionSequence::InternalFocus::__anon59d642d61902(const FTimespan& TotalProcessTime)
```

Лямбда AST · строки 1341–1356

```
1341 Захват лямбды — [this, ElementLocator]
1342 Объявляет — TSharedPtr<IApplicationElement> Element;
1343 Объявляет — FStepResult Result = FActionSequenceExtensions::LocateVisibleElement(AsyncDriver, ElementLocator, TotalProcessTime, Element);
1345 Если (Result.State != FStepResult::EState::DONE)
1347   Возвращает Result
1350 Если (!Element->IsFocused())
1352   Вызывает Element->Focus()
1355 Возвращает FStep::Done()
```

<a id="sym-936419"></a>

## FAsyncActionSequence::InternalFocus

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1359 · function

```
void FAsyncActionSequence::InternalFocus(const TSharedPtr<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,uint32 UserIndex)
```

AST · строки 1359–1377

```
1361 Вызывает StepsExecutor->Add([this, ElementLocator, UserIndex](const FTimespan& TotalProcessTime) -> FStepResult { TSharedPtr<IApplicationElement> Element; FStepResult Result = FActionSequenceExtensions::LocateVisibleElement(AsyncDriver, ElementLocator, TotalProcessTime, Element); if (Result.State != FStepResult::EState::DONE) { return Result; } if (!Element->IsFocused()) { Element->Focus(UserIndex); } return FStep::Done(); })
```

<a id="sym-936420"></a>

## FAsyncActionSequence::InternalFocus::__anon59d642d61a02

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1361 · function

```
FStepResult FAsyncActionSequence::InternalFocus::__anon59d642d61a02(const FTimespan& TotalProcessTime)
```

Лямбда AST · строки 1361–1376

```
1361 Захват лямбды — [this, ElementLocator, UserIndex]
1362 Объявляет — TSharedPtr<IApplicationElement> Element;
1363 Объявляет — FStepResult Result = FActionSequenceExtensions::LocateVisibleElement(AsyncDriver, ElementLocator, TotalProcessTime, Element);
1365 Если (Result.State != FStepResult::EState::DONE)
1367   Возвращает Result
1370 Если (!Element->IsFocused())
1372   Вызывает Element->Focus(UserIndex)
1375 Возвращает FStep::Done()
```

<a id="sym-936421"></a>

## FAsyncActionSequenceFactory::Create

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1388 · function

```
TSharedRef<FAsyncActionSequence,ESPMode::ThreadSafe> FAsyncActionSequenceFactory::Create(const TSharedRef<FAsyncAutomationDriver,ESPMode::ThreadSafe> & AsyncDriver,const TSharedRef<FAutomatedApplication,ESPMode::ThreadSafe> & Application)
```

AST · строки 1388–1396

```
1392 Возвращает MakeShareable(new FAsyncActionSequence( AsyncDriver, Application, FStepExecutorFactory::Create(AsyncDriver->GetConfiguration(), Application)))
```

<a id="sym-936422"></a>

## FAsyncDriverSequence::~FAsyncDriverSequence

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1403 · function

```
FAsyncDriverSequence::~FAsyncDriverSequence()
```

AST · строки 1403–1404

```
1404 Пустое тело функции.
```

<a id="sym-936423"></a>

## FAsyncDriverSequence::Actions

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1406 · function

```
IAsyncActionSequence & FAsyncDriverSequence::Actions()
```

Границы Ctags · строки 1406–1409

```
1408 Возвращает *ActionSequence
```

<a id="sym-936424"></a>

## FAsyncDriverSequence::Perform

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1411 · function

```
TAsyncResult<bool> FAsyncDriverSequence::Perform()
```

Возвращает результат ActionSequence->Perform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1411–1414

```
1413 Возвращает ActionSequence->Perform()
```

<a id="sym-936425"></a>

## FAsyncDriverSequence::FAsyncDriverSequence

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1416 · function

```
FAsyncDriverSequence::FAsyncDriverSequence(const TSharedRef<FAsyncActionSequence,ESPMode::ThreadSafe> & InActionSequence)
```

AST · строки 1416–1419

```
1418 Инициализирует — : ActionSequence(InActionSequence)
1419 Пустое тело функции.
```

<a id="sym-936426"></a>

## FAsyncDriverSequenceFactory::Create

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1428 · function

```
TSharedRef<IAsyncDriverSequence,ESPMode::ThreadSafe> FAsyncDriverSequenceFactory::Create(const TSharedRef<FAsyncActionSequence,ESPMode::ThreadSafe> & ActionSequence)
```

AST · строки 1428–1433

```
1431 Возвращает MakeShareable(new FAsyncDriverSequence( ActionSequence))
```

<a id="sym-936427"></a>

## FActionSequence::~FActionSequence

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1443 · function

```
FActionSequence::~FActionSequence()
```

AST · строки 1443–1444

```
1444 Пустое тело функции.
```

<a id="sym-936428"></a>

## FActionSequence::Wait

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1446 · function

```
IActionSequence & FActionSequence::Wait(FTimespan Timespan)
```

Границы Ctags · строки 1446–1450

```
1448 Вызывает ActionSequence->Wait(Timespan)
1449 Возвращает *this
```

<a id="sym-936429"></a>

## FActionSequence::Wait

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1452 · function

```
IActionSequence & FActionSequence::Wait(const FDriverWaitDelegate & Delegate)
```

Границы Ctags · строки 1452–1456

```
1454 Вызывает ActionSequence->Wait(Delegate)
1455 Возвращает *this
```

<a id="sym-936430"></a>

## FActionSequence::MoveToElement

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1458 · function

```
IActionSequence & FActionSequence::MoveToElement(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,int32 XOffset,int32 YOffset)
```

Границы Ctags · строки 1458–1462

```
1460 Вызывает ActionSequence->MoveToElement(ElementLocator, XOffset, YOffset)
1461 Возвращает *this
```

<a id="sym-936431"></a>

## FActionSequence::MoveToElement

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1464 · function

```
IActionSequence & FActionSequence::MoveToElement(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Границы Ctags · строки 1464–1468

```
1466 Вызывает ActionSequence->MoveToElement(ElementLocator)
1467 Возвращает *this
```

<a id="sym-936432"></a>

## FActionSequence::MoveByOffset

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1470 · function

```
IActionSequence & FActionSequence::MoveByOffset(int32 XOffset,int32 YOffset)
```

Границы Ctags · строки 1470–1474

```
1472 Вызывает ActionSequence->MoveByOffset(XOffset, YOffset)
1473 Возвращает *this
```

<a id="sym-936433"></a>

## FActionSequence::MoveToPosition

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1476 · function

```
IActionSequence & FActionSequence::MoveToPosition(const FVector2D & Position)
```

Границы Ctags · строки 1476–1480

```
1478 Вызывает ActionSequence->MoveToPosition(Position)
1479 Возвращает *this
```

<a id="sym-936434"></a>

## FActionSequence::ScrollBy

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1482 · function

```
IActionSequence & FActionSequence::ScrollBy(float Delta)
```

Границы Ctags · строки 1482–1486

```
1484 Вызывает ActionSequence->ScrollBy(Delta)
1485 Возвращает *this
```

<a id="sym-936435"></a>

## FActionSequence::ScrollBy

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1488 · function

```
IActionSequence & FActionSequence::ScrollBy(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,float Delta)
```

Границы Ctags · строки 1488–1492

```
1490 Вызывает ActionSequence->ScrollBy(ElementLocator, Delta)
1491 Возвращает *this
```

<a id="sym-936436"></a>

## FActionSequence::ScrollToBeginning

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1494 · function

```
IActionSequence & FActionSequence::ScrollToBeginning(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Границы Ctags · строки 1494–1498

```
1496 Вызывает ActionSequence->ScrollToBeginning(ElementLocator)
1497 Возвращает *this
```

<a id="sym-936437"></a>

## FActionSequence::ScrollToBeginning

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1500 · function

```
IActionSequence & FActionSequence::ScrollToBeginning(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,float Amount)
```

Границы Ctags · строки 1500–1504

```
1502 Вызывает ActionSequence->ScrollToBeginning(ElementLocator, Amount)
1503 Возвращает *this
```

<a id="sym-936438"></a>

## FActionSequence::ScrollToBeginningUntil

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1506 · function

```
IActionSequence & FActionSequence::ScrollToBeginningUntil(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Границы Ctags · строки 1506–1510

```
1508 Вызывает ActionSequence->ScrollToBeginningUntil(ElementLocator)
1509 Возвращает *this
```

<a id="sym-936439"></a>

## FActionSequence::ScrollToBeginningUntil

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1512 · function

```
IActionSequence & FActionSequence::ScrollToBeginningUntil(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ScrollableElementLocator,const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Границы Ctags · строки 1512–1516

```
1514 Вызывает ActionSequence->ScrollToBeginningUntil(ScrollableElementLocator, ElementLocator)
1515 Возвращает *this
```

<a id="sym-936440"></a>

## FActionSequence::ScrollToEnd

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1518 · function

```
IActionSequence & FActionSequence::ScrollToEnd(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Границы Ctags · строки 1518–1522

```
1520 Вызывает ActionSequence->ScrollToEnd(ElementLocator)
1521 Возвращает *this
```

<a id="sym-936441"></a>

## FActionSequence::ScrollToEnd

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1524 · function

```
IActionSequence & FActionSequence::ScrollToEnd(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,float Amount)
```

Границы Ctags · строки 1524–1528

```
1526 Вызывает ActionSequence->ScrollToEnd(ElementLocator, Amount)
1527 Возвращает *this
```

<a id="sym-936442"></a>

## FActionSequence::ScrollToEndUntil

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1530 · function

```
IActionSequence & FActionSequence::ScrollToEndUntil(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Границы Ctags · строки 1530–1534

```
1532 Вызывает ActionSequence->ScrollToEndUntil(ElementLocator)
1533 Возвращает *this
```

<a id="sym-936443"></a>

## FActionSequence::ScrollToEndUntil

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1536 · function

```
IActionSequence & FActionSequence::ScrollToEndUntil(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ScrollableElementLocator,const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Границы Ctags · строки 1536–1540

```
1538 Вызывает ActionSequence->ScrollToEndUntil(ScrollableElementLocator, ElementLocator)
1539 Возвращает *this
```

<a id="sym-936444"></a>

## FActionSequence::Click

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1542 · function

```
IActionSequence & FActionSequence::Click(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Границы Ctags · строки 1542–1546

```
1544 Вызывает ActionSequence->Click(ElementLocator)
1545 Возвращает *this
```

<a id="sym-936445"></a>

## FActionSequence::Click

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1548 · function

```
IActionSequence & FActionSequence::Click(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,EMouseButtons::Type MouseButton)
```

Границы Ctags · строки 1548–1552

```
1550 Вызывает ActionSequence->Click(ElementLocator, MouseButton)
1551 Возвращает *this
```

<a id="sym-936446"></a>

## FActionSequence::Click

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1554 · function

```
IActionSequence & FActionSequence::Click(EMouseButtons::Type MouseButton)
```

Границы Ctags · строки 1554–1558

```
1556 Вызывает ActionSequence->Click(MouseButton)
1557 Возвращает *this
```

<a id="sym-936447"></a>

## FActionSequence::Click

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1560 · function

```
IActionSequence & FActionSequence::Click()
```

Границы Ctags · строки 1560–1564

```
1562 Вызывает ActionSequence->Click()
1563 Возвращает *this
```

<a id="sym-936448"></a>

## FActionSequence::DoubleClick

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1566 · function

```
IActionSequence & FActionSequence::DoubleClick(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Границы Ctags · строки 1566–1570

```
1568 Вызывает ActionSequence->DoubleClick(ElementLocator)
1569 Возвращает *this
```

<a id="sym-936449"></a>

## FActionSequence::DoubleClick

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1572 · function

```
IActionSequence & FActionSequence::DoubleClick(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,EMouseButtons::Type MouseButton)
```

Границы Ctags · строки 1572–1576

```
1574 Вызывает ActionSequence->DoubleClick(ElementLocator, MouseButton)
1575 Возвращает *this
```

<a id="sym-936450"></a>

## FActionSequence::DoubleClick

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1578 · function

```
IActionSequence & FActionSequence::DoubleClick(EMouseButtons::Type MouseButton)
```

Границы Ctags · строки 1578–1582

```
1580 Вызывает ActionSequence->DoubleClick(MouseButton)
1581 Возвращает *this
```

<a id="sym-936451"></a>

## FActionSequence::DoubleClick

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1584 · function

```
IActionSequence & FActionSequence::DoubleClick()
```

Границы Ctags · строки 1584–1588

```
1586 Вызывает ActionSequence->DoubleClick()
1587 Возвращает *this
```

<a id="sym-936452"></a>

## FActionSequence::Type

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1590 · function

```
IActionSequence & FActionSequence::Type(const TCHAR * Text)
```

Границы Ctags · строки 1590–1594

```
1592 Вызывает ActionSequence->Type(Text)
1593 Возвращает *this
```

<a id="sym-936453"></a>

## FActionSequence::Type

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1596 · function

```
IActionSequence & FActionSequence::Type(FString Text)
```

Границы Ctags · строки 1596–1600

```
1598 Вызывает ActionSequence->Type(MoveTemp(Text))
1599 Возвращает *this
```

<a id="sym-936454"></a>

## FActionSequence::Type

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1602 · function

```
IActionSequence & FActionSequence::Type(FKey Key)
```

Границы Ctags · строки 1602–1606

```
1604 Вызывает ActionSequence->Type(Key)
1605 Возвращает *this
```

<a id="sym-936455"></a>

## FActionSequence::Type

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1608 · function

```
IActionSequence & FActionSequence::Type(TCHAR Character)
```

Границы Ctags · строки 1608–1612

```
1610 Вызывает ActionSequence->Type(Character)
1611 Возвращает *this
```

<a id="sym-936456"></a>

## FActionSequence::Type

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1614 · function

```
IActionSequence & FActionSequence::Type(const TArray<FKey> & Keys)
```

Границы Ctags · строки 1614–1618

```
1616 Вызывает ActionSequence->Type(Keys)
1617 Возвращает *this
```

<a id="sym-936457"></a>

## FActionSequence::Type

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1620 · function

```
IActionSequence & FActionSequence::Type(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,const TCHAR * Text)
```

Границы Ctags · строки 1620–1624

```
1622 Вызывает ActionSequence->Type(ElementLocator, Text)
1623 Возвращает *this
```

<a id="sym-936458"></a>

## FActionSequence::Type

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1626 · function

```
IActionSequence & FActionSequence::Type(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FString Text)
```

Границы Ctags · строки 1626–1630

```
1628 Вызывает ActionSequence->Type(ElementLocator, MoveTemp(Text))
1629 Возвращает *this
```

<a id="sym-936459"></a>

## FActionSequence::Type

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1632 · function

```
IActionSequence & FActionSequence::Type(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key)
```

Границы Ctags · строки 1632–1636

```
1634 Вызывает ActionSequence->Type(ElementLocator, Key)
1635 Возвращает *this
```

<a id="sym-936460"></a>

## FActionSequence::Type

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1638 · function

```
IActionSequence & FActionSequence::Type(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,TCHAR Character)
```

Границы Ctags · строки 1638–1642

```
1640 Вызывает ActionSequence->Type(ElementLocator, Character)
1641 Возвращает *this
```

<a id="sym-936461"></a>

## FActionSequence::Type

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1644 · function

```
IActionSequence & FActionSequence::Type(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,const TArray<FKey> & Keys)
```

Границы Ctags · строки 1644–1648

```
1646 Вызывает ActionSequence->Type(ElementLocator, Keys)
1647 Возвращает *this
```

<a id="sym-936462"></a>

## FActionSequence::TypeChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1650 · function

```
IActionSequence & FActionSequence::TypeChord(FKey Key1,FKey Key2)
```

Границы Ctags · строки 1650–1654

```
1652 Вызывает ActionSequence->TypeChord(Key1, Key2)
1653 Возвращает *this
```

<a id="sym-936463"></a>

## FActionSequence::TypeChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1656 · function

```
IActionSequence & FActionSequence::TypeChord(FKey Key1,TCHAR Character)
```

Границы Ctags · строки 1656–1660

```
1658 Вызывает ActionSequence->TypeChord(Key1, Character)
1659 Возвращает *this
```

<a id="sym-936464"></a>

## FActionSequence::TypeChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1662 · function

```
IActionSequence & FActionSequence::TypeChord(FKey Key1,FKey Key2,FKey Key3)
```

Границы Ctags · строки 1662–1666

```
1664 Вызывает ActionSequence->TypeChord(Key1, Key2, Key3)
1665 Возвращает *this
```

<a id="sym-936465"></a>

## FActionSequence::TypeChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1668 · function

```
IActionSequence & FActionSequence::TypeChord(FKey Key1,FKey Key2,TCHAR Character)
```

Границы Ctags · строки 1668–1672

```
1670 Вызывает ActionSequence->TypeChord(Key1, Key2, Character)
1671 Возвращает *this
```

<a id="sym-936466"></a>

## FActionSequence::TypeChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1674 · function

```
IActionSequence & FActionSequence::TypeChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,FKey Key2)
```

Границы Ctags · строки 1674–1678

```
1676 Вызывает ActionSequence->TypeChord(ElementLocator, Key1, Key2)
1677 Возвращает *this
```

<a id="sym-936467"></a>

## FActionSequence::TypeChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1680 · function

```
IActionSequence & FActionSequence::TypeChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,TCHAR Character)
```

Границы Ctags · строки 1680–1684

```
1682 Вызывает ActionSequence->TypeChord(ElementLocator, Key1, Character)
1683 Возвращает *this
```

<a id="sym-936468"></a>

## FActionSequence::TypeChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1686 · function

```
IActionSequence & FActionSequence::TypeChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,FKey Key2,FKey Key3)
```

Границы Ctags · строки 1686–1690

```
1688 Вызывает ActionSequence->TypeChord(ElementLocator, Key1, Key2, Key3)
1689 Возвращает *this
```

<a id="sym-936469"></a>

## FActionSequence::TypeChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1692 · function

```
IActionSequence & FActionSequence::TypeChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,FKey Key2,TCHAR Character)
```

Границы Ctags · строки 1692–1696

```
1694 Вызывает ActionSequence->TypeChord(ElementLocator, Key1, Key2, Character)
1695 Возвращает *this
```

<a id="sym-936470"></a>

## FActionSequence::Press

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1698 · function

```
IActionSequence & FActionSequence::Press(TCHAR Character)
```

Границы Ctags · строки 1698–1702

```
1700 Вызывает ActionSequence->Press(Character)
1701 Возвращает *this
```

<a id="sym-936471"></a>

## FActionSequence::Press

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1704 · function

```
IActionSequence & FActionSequence::Press(FKey Key)
```

Границы Ctags · строки 1704–1708

```
1706 Вызывает ActionSequence->Press(Key)
1707 Возвращает *this
```

<a id="sym-936472"></a>

## FActionSequence::Press

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1710 · function

```
IActionSequence & FActionSequence::Press(EMouseButtons::Type MouseButton)
```

Границы Ctags · строки 1710–1714

```
1712 Вызывает ActionSequence->Press(MouseButton)
1713 Возвращает *this
```

<a id="sym-936473"></a>

## FActionSequence::Press

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1716 · function

```
IActionSequence & FActionSequence::Press(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,TCHAR Character)
```

Границы Ctags · строки 1716–1720

```
1718 Вызывает ActionSequence->Press(ElementLocator, Character)
1719 Возвращает *this
```

<a id="sym-936474"></a>

## FActionSequence::Press

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1722 · function

```
IActionSequence & FActionSequence::Press(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key)
```

Границы Ctags · строки 1722–1726

```
1724 Вызывает ActionSequence->Press(ElementLocator, Key)
1725 Возвращает *this
```

<a id="sym-936475"></a>

## FActionSequence::Press

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1728 · function

```
IActionSequence & FActionSequence::Press(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,EMouseButtons::Type MouseButton)
```

Границы Ctags · строки 1728–1732

```
1730 Вызывает ActionSequence->Press(ElementLocator, MouseButton)
1731 Возвращает *this
```

<a id="sym-936476"></a>

## FActionSequence::PressChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1734 · function

```
IActionSequence & FActionSequence::PressChord(FKey Key1,FKey Key2)
```

Границы Ctags · строки 1734–1738

```
1736 Вызывает ActionSequence->PressChord(Key1, Key2)
1737 Возвращает *this
```

<a id="sym-936477"></a>

## FActionSequence::PressChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1740 · function

```
IActionSequence & FActionSequence::PressChord(FKey Key1,TCHAR Character)
```

Границы Ctags · строки 1740–1744

```
1742 Вызывает ActionSequence->PressChord(Key1, Character)
1743 Возвращает *this
```

<a id="sym-936478"></a>

## FActionSequence::PressChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1746 · function

```
IActionSequence & FActionSequence::PressChord(FKey Key1,FKey Key2,FKey Key3)
```

Границы Ctags · строки 1746–1750

```
1748 Вызывает ActionSequence->PressChord(Key1, Key2, Key3)
1749 Возвращает *this
```

<a id="sym-936479"></a>

## FActionSequence::PressChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1752 · function

```
IActionSequence & FActionSequence::PressChord(FKey Key1,FKey Key2,TCHAR Character)
```

Границы Ctags · строки 1752–1756

```
1754 Вызывает ActionSequence->PressChord(Key1, Key2, Character)
1755 Возвращает *this
```

<a id="sym-936480"></a>

## FActionSequence::PressChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1758 · function

```
IActionSequence & FActionSequence::PressChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,FKey Key2)
```

Границы Ctags · строки 1758–1762

```
1760 Вызывает ActionSequence->PressChord(ElementLocator, Key1, Key2)
1761 Возвращает *this
```

<a id="sym-936481"></a>

## FActionSequence::PressChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1764 · function

```
IActionSequence & FActionSequence::PressChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,TCHAR Character)
```

Границы Ctags · строки 1764–1768

```
1766 Вызывает ActionSequence->PressChord(ElementLocator, Key1, Character)
1767 Возвращает *this
```

<a id="sym-936482"></a>

## FActionSequence::PressChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1770 · function

```
IActionSequence & FActionSequence::PressChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,FKey Key2,FKey Key3)
```

Границы Ctags · строки 1770–1774

```
1772 Вызывает ActionSequence->PressChord(ElementLocator, Key1, Key2, Key3)
1773 Возвращает *this
```

<a id="sym-936483"></a>

## FActionSequence::PressChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1776 · function

```
IActionSequence & FActionSequence::PressChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,FKey Key2,TCHAR Character)
```

Границы Ctags · строки 1776–1780

```
1778 Вызывает ActionSequence->PressChord(ElementLocator, Key1, Key2, Character)
1779 Возвращает *this
```

<a id="sym-936484"></a>

## FActionSequence::Release

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1782 · function

```
IActionSequence & FActionSequence::Release(TCHAR Character)
```

Границы Ctags · строки 1782–1786

```
1784 Вызывает ActionSequence->Release(Character)
1785 Возвращает *this
```

<a id="sym-936485"></a>

## FActionSequence::Release

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1788 · function

```
IActionSequence & FActionSequence::Release(FKey Key)
```

Границы Ctags · строки 1788–1792

```
1790 Вызывает ActionSequence->Release(Key)
1791 Возвращает *this
```

<a id="sym-936486"></a>

## FActionSequence::Release

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1794 · function

```
IActionSequence & FActionSequence::Release(EMouseButtons::Type MouseButton)
```

Границы Ctags · строки 1794–1798

```
1796 Вызывает ActionSequence->Release(MouseButton)
1797 Возвращает *this
```

<a id="sym-936487"></a>

## FActionSequence::Release

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1800 · function

```
IActionSequence & FActionSequence::Release(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,TCHAR Character)
```

Границы Ctags · строки 1800–1804

```
1802 Вызывает ActionSequence->Release(ElementLocator, Character)
1803 Возвращает *this
```

<a id="sym-936488"></a>

## FActionSequence::Release

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1806 · function

```
IActionSequence & FActionSequence::Release(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key)
```

Границы Ctags · строки 1806–1810

```
1808 Вызывает ActionSequence->Release(ElementLocator, Key)
1809 Возвращает *this
```

<a id="sym-936489"></a>

## FActionSequence::Release

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1812 · function

```
IActionSequence & FActionSequence::Release(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,EMouseButtons::Type MouseButton)
```

Границы Ctags · строки 1812–1816

```
1814 Вызывает ActionSequence->Release(ElementLocator, MouseButton)
1815 Возвращает *this
```

<a id="sym-936490"></a>

## FActionSequence::ReleaseChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1818 · function

```
IActionSequence & FActionSequence::ReleaseChord(FKey Key1,FKey Key2)
```

Границы Ctags · строки 1818–1822

```
1820 Вызывает ActionSequence->ReleaseChord(Key1, Key2)
1821 Возвращает *this
```

<a id="sym-936491"></a>

## FActionSequence::ReleaseChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1824 · function

```
IActionSequence & FActionSequence::ReleaseChord(FKey Key1,TCHAR Character)
```

Границы Ctags · строки 1824–1828

```
1826 Вызывает ActionSequence->ReleaseChord(Key1, Character)
1827 Возвращает *this
```

<a id="sym-936492"></a>

## FActionSequence::ReleaseChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1830 · function

```
IActionSequence & FActionSequence::ReleaseChord(FKey Key1,FKey Key2,FKey Key3)
```

Границы Ctags · строки 1830–1834

```
1832 Вызывает ActionSequence->ReleaseChord(Key1, Key2, Key3)
1833 Возвращает *this
```

<a id="sym-936493"></a>

## FActionSequence::ReleaseChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1836 · function

```
IActionSequence & FActionSequence::ReleaseChord(FKey Key1,FKey Key2,TCHAR Character)
```

Границы Ctags · строки 1836–1840

```
1838 Вызывает ActionSequence->ReleaseChord(Key1, Key2, Character)
1839 Возвращает *this
```

<a id="sym-936494"></a>

## FActionSequence::ReleaseChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1842 · function

```
IActionSequence & FActionSequence::ReleaseChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,FKey Key2)
```

Границы Ctags · строки 1842–1846

```
1844 Вызывает ActionSequence->ReleaseChord(ElementLocator, Key1, Key2)
1845 Возвращает *this
```

<a id="sym-936495"></a>

## FActionSequence::ReleaseChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1848 · function

```
IActionSequence & FActionSequence::ReleaseChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,TCHAR Character)
```

Границы Ctags · строки 1848–1852

```
1850 Вызывает ActionSequence->ReleaseChord(ElementLocator, Key1, Character)
1851 Возвращает *this
```

<a id="sym-936496"></a>

## FActionSequence::ReleaseChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1854 · function

```
IActionSequence & FActionSequence::ReleaseChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,FKey Key2,FKey Key3)
```

Границы Ctags · строки 1854–1858

```
1856 Вызывает ActionSequence->ReleaseChord(ElementLocator, Key1, Key2, Key3)
1857 Возвращает *this
```

<a id="sym-936497"></a>

## FActionSequence::ReleaseChord

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1860 · function

```
IActionSequence & FActionSequence::ReleaseChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,FKey Key2,TCHAR Character)
```

Границы Ctags · строки 1860–1864

```
1862 Вызывает ActionSequence->ReleaseChord(ElementLocator, Key1, Key2, Character)
1863 Возвращает *this
```

<a id="sym-936498"></a>

## FActionSequence::Focus

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1866 · function

```
IActionSequence & FActionSequence::Focus(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Границы Ctags · строки 1866–1870

```
1868 Вызывает ActionSequence->Focus(ElementLocator)
1869 Возвращает *this
```

<a id="sym-936499"></a>

## FActionSequence::Focus

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1872 · function

```
IActionSequence & FActionSequence::Focus(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,uint32 UserFocus)
```

Границы Ctags · строки 1872–1876

```
1874 Вызывает ActionSequence->Focus(ElementLocator, UserFocus)
1875 Возвращает *this
```

<a id="sym-936500"></a>

## FActionSequence::Perform

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1878 · function

```
bool FActionSequence::Perform()
```

AST · строки 1878–1881

```
1880 Возвращает ActionSequence->Perform().GetFuture().Get()
```

<a id="sym-936501"></a>

## FActionSequence::FActionSequence

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1885 · function

```
FActionSequence::FActionSequence(const TSharedRef<FAutomationDriver,ESPMode::ThreadSafe> & InDriver,const TSharedRef<FAsyncActionSequence,ESPMode::ThreadSafe> & InActionSequence)
```

AST · строки 1885–1890

```
1888 Инициализирует — : Driver(InDriver) , ActionSequence(InActionSequence)
1890 Пустое тело функции.
```

<a id="sym-936502"></a>

## FActionSequenceFactory::Create

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1901 · function

```
TSharedRef<FActionSequence,ESPMode::ThreadSafe> FActionSequenceFactory::Create(const TSharedRef<FAutomationDriver,ESPMode::ThreadSafe> & Driver,const TSharedRef<FAsyncAutomationDriver,ESPMode::ThreadSafe> & AsyncDriver,const TSharedRef<FAutomatedApplication,ESPMode::ThreadSafe> & Application)
```

AST · строки 1901–1909

```
1906 Возвращает MakeShareable(new FActionSequence( Driver, FAsyncActionSequenceFactory::Create(AsyncDriver, Application)))
```

<a id="sym-936503"></a>

## FDriverSequence::~FDriverSequence

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1916 · function

```
FDriverSequence::~FDriverSequence()
```

AST · строки 1916–1917

```
1917 Пустое тело функции.
```

<a id="sym-936504"></a>

## FDriverSequence::Actions

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1919 · function

```
IActionSequence & FDriverSequence::Actions()
```

Границы Ctags · строки 1919–1922

```
1921 Возвращает *ActionSequence
```

<a id="sym-936505"></a>

## FDriverSequence::Perform

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1924 · function

```
bool FDriverSequence::Perform()
```

Возвращает результат ActionSequence->Perform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1924–1927

```
1926 Возвращает ActionSequence->Perform()
```

<a id="sym-936506"></a>

## FDriverSequence::FDriverSequence

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1929 · function

```
FDriverSequence::FDriverSequence(const TSharedRef<FActionSequence,ESPMode::ThreadSafe> & InActionSequence)
```

AST · строки 1929–1932

```
1931 Инициализирует — : ActionSequence(InActionSequence)
1932 Пустое тело функции.
```

<a id="sym-936507"></a>

## FDriverSequenceFactory::Create

Source/Developer/AutomationDriver/Private/DriverSequence.cpp, строка 1941 · function

```
TSharedRef<IDriverSequence,ESPMode::ThreadSafe> FDriverSequenceFactory::Create(const TSharedRef<FActionSequence,ESPMode::ThreadSafe> & ActionSequence)
```

AST · строки 1941–1946

```
1944 Возвращает MakeShareable(new FDriverSequence( ActionSequence))
```

<a id="sym-936508"></a>

## FAsyncActionSequenceFactory::Create

Source/Developer/AutomationDriver/Private/DriverSequence.h, строка 18 · prototype

```
TSharedRef<FAsyncActionSequence,ESPMode::ThreadSafe> FAsyncActionSequenceFactory::Create(const TSharedRef<FAsyncAutomationDriver,ESPMode::ThreadSafe> & AsyncDriver,const TSharedRef<FAutomatedApplication,ESPMode::ThreadSafe> & Application)
```

[Разбор связанной реализации](symbols-0937.md#sym-936421)

<a id="sym-936509"></a>

## FAsyncDriverSequenceFactory::Create

Source/Developer/AutomationDriver/Private/DriverSequence.h, строка 27 · prototype

```
TSharedRef<IAsyncDriverSequence,ESPMode::ThreadSafe> FAsyncDriverSequenceFactory::Create(const TSharedRef<FAsyncActionSequence,ESPMode::ThreadSafe> & ActionSequence)
```

[Разбор связанной реализации](symbols-0937.md#sym-936426)

<a id="sym-936510"></a>

## FActionSequenceFactory::Create

Source/Developer/AutomationDriver/Private/DriverSequence.h, строка 41 · prototype

```
TSharedRef<FActionSequence,ESPMode::ThreadSafe> FActionSequenceFactory::Create(const TSharedRef<FAutomationDriver,ESPMode::ThreadSafe> & Driver,const TSharedRef<FAsyncAutomationDriver,ESPMode::ThreadSafe> & AsyncDriver,const TSharedRef<FAutomatedApplication,ESPMode::ThreadSafe> & Application)
```

[Разбор связанной реализации](symbols-0937.md#sym-936502)

<a id="sym-936511"></a>

## FDriverSequenceFactory::Create

Source/Developer/AutomationDriver/Private/DriverSequence.h, строка 51 · prototype

```
TSharedRef<IDriverSequence,ESPMode::ThreadSafe> FDriverSequenceFactory::Create(const TSharedRef<FActionSequence,ESPMode::ThreadSafe> & ActionSequence)
```

[Разбор связанной реализации](symbols-0937.md#sym-936507)

<a id="sym-936512"></a>

## FStepResult::FStepResult

Source/Developer/AutomationDriver/Private/IStepExecutor.h, строка 19 · function

```
FStepResult::FStepResult(EState InState,FTimespan InNextWait)
```

AST · строки 19–22

```
20 Инициализирует — : NextWait(MoveTemp(InNextWait)) , State(InState)
22 Пустое тело функции.
```

<a id="sym-936513"></a>

## IStepExecutor::DECLARE_DELEGATE_RetVal_OneParam

Source/Developer/AutomationDriver/Private/IStepExecutor.h, строка 35 · prototype

```
IStepExecutor::DECLARE_DELEGATE_RetVal_OneParam(FStepResult,FExecuteStepDelegate,const FTimespan &)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (FStepResult,FExecuteStepDelegate,const FTimespan &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-936514"></a>

## IStepExecutor::Add

Source/Developer/AutomationDriver/Private/IStepExecutor.h, строка 36 · prototype

```
void IStepExecutor::Add(const TSharedRef<FExecuteStepDelegate> & Step)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936515"></a>

## IStepExecutor::Add

Source/Developer/AutomationDriver/Private/IStepExecutor.h, строка 38 · prototype

```
void IStepExecutor::Add(const TFunction<FStepResult (const FTimespan &)> & StepFunction)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936516"></a>

## IStepExecutor::InsertNext

Source/Developer/AutomationDriver/Private/IStepExecutor.h, строка 40 · prototype

```
void IStepExecutor::InsertNext(const TSharedRef<FExecuteStepDelegate> & Step)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936517"></a>

## IStepExecutor::InsertNext

Source/Developer/AutomationDriver/Private/IStepExecutor.h, строка 42 · prototype

```
void IStepExecutor::InsertNext(const TFunction<FStepResult (const FTimespan &)> & StepFunction)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936518"></a>

## IStepExecutor::Execute

Source/Developer/AutomationDriver/Private/IStepExecutor.h, строка 44 · prototype

```
TAsyncResult<bool> IStepExecutor::Execute()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936519"></a>

## IStepExecutor::IsExecuting

Source/Developer/AutomationDriver/Private/IStepExecutor.h, строка 46 · prototype

```
bool IStepExecutor::IsExecuting() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936520"></a>

## IStepExecutor::OnCompleted

Source/Developer/AutomationDriver/Private/IStepExecutor.h, строка 48 · prototype

```
void IStepExecutor::OnCompleted(TFunction<void ()> Callback)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936521"></a>

## By::Delegate

Source/Developer/AutomationDriver/Private/LocateBy.cpp, строка 11 · function

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> By::Delegate(const FLocateSlateWidgetElementDelegate & Value,FStringView DebugName)
```

Возвращает результат FSlateWidgetLocatorByDelegateFactory::Create с аргументами Value, DebugName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает FSlateWidgetLocatorByDelegateFactory::Create(Value, DebugName)
```

<a id="sym-936522"></a>

## By::Delegate

Source/Developer/AutomationDriver/Private/LocateBy.cpp, строка 16 · function

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> By::Delegate(const FLocateSlateWidgetPathElementDelegate & Value,FStringView DebugName)
```

Возвращает результат FSlateWidgetLocatorByDelegateFactory::Create с аргументами Value, DebugName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает FSlateWidgetLocatorByDelegateFactory::Create(Value, DebugName)
```

<a id="sym-936523"></a>

## By::WidgetLambda

Source/Developer/AutomationDriver/Private/LocateBy.cpp, строка 21 · function

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> By::WidgetLambda(const TFunction<void (TArray<TSharedRef<SWidget>> &)> & Value,FStringView DebugName)
```

AST · строки 21–24

```
23 Возвращает FSlateWidgetLocatorByDelegateFactory::Create(FLocateSlateWidgetElementDelegate::CreateLambda(Value), DebugName)
```

<a id="sym-936524"></a>

## By::WidgetPathLambda

Source/Developer/AutomationDriver/Private/LocateBy.cpp, строка 26 · function

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> By::WidgetPathLambda(const TFunction<void (TArray<FWidgetPath> &)> & Value,FStringView DebugName)
```

AST · строки 26–29

```
28 Возвращает FSlateWidgetLocatorByDelegateFactory::Create(FLocateSlateWidgetPathElementDelegate::CreateLambda(Value), DebugName)
```

<a id="sym-936525"></a>

## By::Id

Source/Developer/AutomationDriver/Private/LocateBy.cpp, строка 31 · function

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> By::Id(const FString & Value)
```

AST · строки 31–34

```
33 Возвращает FSlateWidgetLocatorByPathFactory::Create(TEXT("#") + Value)
```

<a id="sym-936526"></a>

## By::Id

Source/Developer/AutomationDriver/Private/LocateBy.cpp, строка 36 · function

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> By::Id(const FDriverElementRef & Root,const FString & Value)
```

AST · строки 36–39

```
38 Возвращает FSlateWidgetLocatorByPathFactory::Create(Root, TEXT("#") + Value)
```

<a id="sym-936527"></a>

## By::Id

Source/Developer/AutomationDriver/Private/LocateBy.cpp, строка 41 · function

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> By::Id(const FName & Value)
```

AST · строки 41–44

```
43 Возвращает FSlateWidgetLocatorByPathFactory::Create(TEXT("#") + Value.ToString())
```

<a id="sym-936528"></a>

## By::Id

Source/Developer/AutomationDriver/Private/LocateBy.cpp, строка 46 · function

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> By::Id(const FDriverElementRef & Root,const FName & Value)
```

AST · строки 46–49

```
48 Возвращает FSlateWidgetLocatorByPathFactory::Create(Root, TEXT("#") + Value.ToString())
```

<a id="sym-936529"></a>

## By::Id

Source/Developer/AutomationDriver/Private/LocateBy.cpp, строка 51 · function

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> By::Id(const TCHAR * Value)
```

AST · строки 51–54

```
53 Возвращает FSlateWidgetLocatorByPathFactory::Create(FString(TEXT("#")) + Value)
```

<a id="sym-936530"></a>

## By::Id

Source/Developer/AutomationDriver/Private/LocateBy.cpp, строка 56 · function

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> By::Id(const FDriverElementRef & Root,const TCHAR * Value)
```

AST · строки 56–59

```
58 Возвращает FSlateWidgetLocatorByPathFactory::Create(Root, FString(TEXT("#")) + Value)
```

<a id="sym-936531"></a>

## By::Id

Source/Developer/AutomationDriver/Private/LocateBy.cpp, строка 61 · function

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> By::Id(const char * Value)
```

AST · строки 61–64

```
63 Возвращает FSlateWidgetLocatorByPathFactory::Create(FString(TEXT("#")) + Value)
```

<a id="sym-936532"></a>

## By::Id

Source/Developer/AutomationDriver/Private/LocateBy.cpp, строка 66 · function

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> By::Id(const FDriverElementRef & Root,const char * Value)
```

AST · строки 66–69

```
68 Возвращает FSlateWidgetLocatorByPathFactory::Create(Root, FString(TEXT("#")) + Value)
```

<a id="sym-936533"></a>

## By::Path

Source/Developer/AutomationDriver/Private/LocateBy.cpp, строка 71 · function

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> By::Path(const FString & Value)
```

Возвращает результат FSlateWidgetLocatorByPathFactory::Create с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает FSlateWidgetLocatorByPathFactory::Create(Value)
```

<a id="sym-936534"></a>

## By::Path

Source/Developer/AutomationDriver/Private/LocateBy.cpp, строка 76 · function

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> By::Path(const FDriverElementRef & Root,const FString & Value)
```

Возвращает результат FSlateWidgetLocatorByPathFactory::Create с аргументами Root, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает FSlateWidgetLocatorByPathFactory::Create(Root, Value)
```

<a id="sym-936535"></a>

## By::Path

Source/Developer/AutomationDriver/Private/LocateBy.cpp, строка 81 · function

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> By::Path(const FName & Value)
```

AST · строки 81–84

```
83 Возвращает FSlateWidgetLocatorByPathFactory::Create(Value.ToString())
```

<a id="sym-936536"></a>

## By::Path

Source/Developer/AutomationDriver/Private/LocateBy.cpp, строка 86 · function

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> By::Path(const FDriverElementRef & Root,const FName & Value)
```

AST · строки 86–89

```
88 Возвращает FSlateWidgetLocatorByPathFactory::Create(Root, Value.ToString())
```

<a id="sym-936537"></a>

## By::Path

Source/Developer/AutomationDriver/Private/LocateBy.cpp, строка 91 · function

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> By::Path(const TCHAR * Value)
```

Возвращает результат FSlateWidgetLocatorByPathFactory::Create с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает FSlateWidgetLocatorByPathFactory::Create(Value)
```

<a id="sym-936538"></a>

## By::Path

Source/Developer/AutomationDriver/Private/LocateBy.cpp, строка 96 · function

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> By::Path(const FDriverElementRef & Root,const TCHAR * Value)
```

Возвращает результат FSlateWidgetLocatorByPathFactory::Create с аргументами Root, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает FSlateWidgetLocatorByPathFactory::Create(Root, Value)
```

<a id="sym-936539"></a>

## By::Path

Source/Developer/AutomationDriver/Private/LocateBy.cpp, строка 101 · function

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> By::Path(const char * Value)
```

Возвращает результат FSlateWidgetLocatorByPathFactory::Create с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает FSlateWidgetLocatorByPathFactory::Create(Value)
```

<a id="sym-936540"></a>

## By::Path

Source/Developer/AutomationDriver/Private/LocateBy.cpp, строка 106 · function

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> By::Path(const FDriverElementRef & Root,const char * Value)
```

Возвращает результат FSlateWidgetLocatorByPathFactory::Create с аргументами Root, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает FSlateWidgetLocatorByPathFactory::Create(Root, Value)
```

<a id="sym-936541"></a>

## By::Cursor

Source/Developer/AutomationDriver/Private/LocateBy.cpp, строка 111 · function

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> By::Cursor()
```

AST · строки 111–123

```
113 Возвращает By::WidgetPathLambda([](TArray<FWidgetPath>& OutWidgetPaths) -> void { TArray<TSharedRef<SWindow>> Windows; FSlateApplication::Get().GetAllVisibleWindowsOrdered(Windows); FWidgetPath WidgetPath = FSlateApplication::Get().LocateWindowUnderMouse(FSlateApplication::Get().GetCursorPos(), Windows); if (WidgetPath.IsValid()) { OutWidgetPaths.Add(WidgetPath); } })
```

<a id="sym-936542"></a>

## By::Cursor::__anon489d7c240102

Source/Developer/AutomationDriver/Private/LocateBy.cpp, строка 113 · function

```
void By::Cursor::__anon489d7c240102(TArray<FWidgetPath>& OutWidgetPaths)
```

Лямбда AST · строки 113–122

```
113 Захват лямбды — []
114 Объявляет — TArray<TSharedRef<SWindow>> Windows;
115 Вызывает FSlateApplication::Get().GetAllVisibleWindowsOrdered(Windows)
116 Объявляет — FWidgetPath WidgetPath = FSlateApplication::Get().LocateWindowUnderMouse(FSlateApplication::Get().GetCursorPos(), Windows);
118 Если (WidgetPath.IsValid())
120   Вызывает OutWidgetPaths.Add(WidgetPath)
```

<a id="sym-936543"></a>

## By::KeyboardFocus

Source/Developer/AutomationDriver/Private/LocateBy.cpp, строка 125 · function

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> By::KeyboardFocus()
```

AST · строки 125–133

```
127 Возвращает WidgetLambda([](TArray<TSharedRef<SWidget>>& OutWidgets) -> void { if (const TSharedPtr<SWidget> Widget = FSlateApplication::Get().GetKeyboardFocusedWidget()) { OutWidgets.Add(Widget.ToSharedRef()); } })
```

<a id="sym-936544"></a>

## By::KeyboardFocus::__anon489d7c240202

Source/Developer/AutomationDriver/Private/LocateBy.cpp, строка 127 · function

```
void By::KeyboardFocus::__anon489d7c240202(TArray<TSharedRef<SWidget>>& OutWidgets)
```

Лямбда AST · строки 127–132

```
127 Захват лямбды — []
128 Если (const TSharedPtr<SWidget> Widget = FSlateApplication::Get().GetKeyboardFocusedWidget())
130   Вызывает OutWidgets.Add(Widget.ToSharedRef())
```

<a id="sym-936545"></a>

## By::UserFocus

Source/Developer/AutomationDriver/Private/LocateBy.cpp, строка 135 · function

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> By::UserFocus(uint32 UserIndex)
```

AST · строки 135–143

```
137 Возвращает WidgetLambda([UserIndex](TArray<TSharedRef<SWidget>>& OutWidgets) -> void { if (const TSharedPtr<SWidget> Widget = FSlateApplication::Get().GetUserFocusedWidget(UserIndex)) { OutWidgets.Add(Widget.ToSharedRef()); } })
```

<a id="sym-936546"></a>

## By::UserFocus::__anon489d7c240302

Source/Developer/AutomationDriver/Private/LocateBy.cpp, строка 137 · function

```
void By::UserFocus::__anon489d7c240302(TArray<TSharedRef<SWidget>>& OutWidgets)
```

Лямбда AST · строки 137–142

```
137 Захват лямбды — [UserIndex]
138 Если (const TSharedPtr<SWidget> Widget = FSlateApplication::Get().GetUserFocusedWidget(UserIndex))
140   Вызывает OutWidgets.Add(Widget.ToSharedRef())
```

<a id="sym-936547"></a>

## By::TextFilter::Contains

Source/Developer/AutomationDriver/Private/LocateBy.cpp, строка 145 · function

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> By::TextFilter::Contains(const FElementLocatorRef & RootLocator,const FString & Value,ESearchCase::Type SearchCase,ESearchDir::Type SearchDir)
```

Границы Ctags · строки 145–159

```
151 Возвращает FWidgetLocatorByFilterFactory::Create( TEXT("[By::TextFilter::Contains] ") + Value, RootLocator, [Value, SearchCase, SearchDir](const TSharedRef<IApplicationElement>& Element) { return Element->GetText().ToString().Contains(Value, SearchCase, SearchDir); } )
```

<a id="sym-936548"></a>

## By::TextFilter::Contains::__anon489d7c240402

Source/Developer/AutomationDriver/Private/LocateBy.cpp, строка 155 · function

```
By::TextFilter::Contains::__anon489d7c240402(const TSharedRef<IApplicationElement>& Element)
```

Лямбда AST · строки 155–157

```
154 Захват лямбды — [Value, SearchCase, SearchDir]
156 Возвращает Element->GetText().ToString().Contains(Value, SearchCase, SearchDir)
```

<a id="sym-936549"></a>

## By::TextFilter::Equals

Source/Developer/AutomationDriver/Private/LocateBy.cpp, строка 161 · function

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> By::TextFilter::Equals(const FElementLocatorRef & RootLocator,const FString & Value,ESearchCase::Type SearchCase)
```

Границы Ctags · строки 161–174

```
166 Возвращает FWidgetLocatorByFilterFactory::Create( TEXT("[By::TextFilter::Equals] ") + Value, RootLocator, [Value, SearchCase](const TSharedRef<IApplicationElement>& Element) { return Element->GetText().ToString().Equals(Value, SearchCase); } )
```

<a id="sym-936550"></a>

## By::TextFilter::Equals::__anon489d7c240502

Source/Developer/AutomationDriver/Private/LocateBy.cpp, строка 170 · function

```
By::TextFilter::Equals::__anon489d7c240502(const TSharedRef<IApplicationElement>& Element)
```

Лямбда AST · строки 170–172

```
169 Захват лямбды — [Value, SearchCase]
171 Возвращает Element->GetText().ToString().Equals(Value, SearchCase)
```

<a id="sym-936551"></a>

## FSlateWidgetLocatorByWidgetDelegate::~FSlateWidgetLocatorByWidgetDelegate

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByDelegate.cpp, строка 13 · function

```
FSlateWidgetLocatorByWidgetDelegate::~FSlateWidgetLocatorByWidgetDelegate()
```

AST · строки 13–14

```
14 Пустое тело функции.
```

<a id="sym-936552"></a>

## FSlateWidgetLocatorByWidgetDelegate::ToDebugString

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByDelegate.cpp, строка 16 · function

```
FString FSlateWidgetLocatorByWidgetDelegate::ToDebugString() const
```

AST · строки 16–29

```
18 Объявляет — static const FString TypeString = TEXT("[By::Delegate] ");
19 Если (!DebugName.IsEmpty())
21   Возвращает TypeString + DebugName
24 Объявляет — FString DelegateName;
25 Ветка препроцессора — #if USE_DELEGATE_TRYGETBOUNDFUNCTIONNAME
26   Записывает в DelegateName значение Delegate.TryGetBoundFunctionName().ToString()
28 Возвращает TypeString + DelegateName
```

<a id="sym-936553"></a>

## FSlateWidgetLocatorByWidgetDelegate::Locate

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByDelegate.cpp, строка 31 · function

```
void FSlateWidgetLocatorByWidgetDelegate::Locate(TArray<TSharedRef<IApplicationElement>> & OutElements) const
```

AST · строки 31–46

```
33 Вызывает check(IsInGameThread())
35 Объявляет — TArray<TSharedRef<SWidget>> Widgets;
36 Вызывает Delegate.Execute(Widgets)
38 Перебор — for (const TSharedRef<SWidget>& Widget : Widgets)
40   Объявляет — FWidgetPath WidgetPath;
41   Если (FSlateApplication::Get().FindPathToWidget(Widget, WidgetPath))
43     Вызывает OutElements.Add(FSlateWidgetElementFactory::Create(WidgetPath))
```

<a id="sym-936554"></a>

## FSlateWidgetLocatorByWidgetDelegate::FSlateWidgetLocatorByWidgetDelegate

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByDelegate.cpp, строка 51 · function

```
FSlateWidgetLocatorByWidgetDelegate::FSlateWidgetLocatorByWidgetDelegate(const FLocateSlateWidgetElementDelegate & InDelegate,FStringView InDebugName={ })
```

AST · строки 51–54

```
53 Инициализирует — : Delegate(InDelegate), DebugName(InDebugName)
54 Пустое тело функции.
```

<a id="sym-936555"></a>

## FSlateWidgetLocatorByDelegateFactory::Create

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByDelegate.cpp, строка 65 · function

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> FSlateWidgetLocatorByDelegateFactory::Create(const FLocateSlateWidgetElementDelegate & Delegate,FStringView DebugName)
```

AST · строки 65–69

```
68 Возвращает MakeShareable(new FSlateWidgetLocatorByWidgetDelegate(Delegate, DebugName))
```

<a id="sym-936556"></a>

## FSlateWidgetLocatorByWidgetPathDelegate::~FSlateWidgetLocatorByWidgetPathDelegate

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByDelegate.cpp, строка 76 · function

```
FSlateWidgetLocatorByWidgetPathDelegate::~FSlateWidgetLocatorByWidgetPathDelegate()
```

AST · строки 76–77

```
77 Пустое тело функции.
```

<a id="sym-936557"></a>

## FSlateWidgetLocatorByWidgetPathDelegate::ToDebugString

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByDelegate.cpp, строка 79 · function

```
FString FSlateWidgetLocatorByWidgetPathDelegate::ToDebugString() const
```

AST · строки 79–86

```
81 Объявляет — FString DelegateName;
82 Ветка препроцессора — #if USE_DELEGATE_TRYGETBOUNDFUNCTIONNAME
83   Записывает в DelegateName значение Delegate.TryGetBoundFunctionName().ToString()
85 Возвращает TEXT("[By::Delegate] ") + DelegateName
```

<a id="sym-936558"></a>

## FSlateWidgetLocatorByWidgetPathDelegate::Locate

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByDelegate.cpp, строка 88 · function

```
void FSlateWidgetLocatorByWidgetPathDelegate::Locate(TArray<TSharedRef<IApplicationElement>> & OutElements) const
```

AST · строки 88–102

```
90 Вызывает check(IsInGameThread())
92 Объявляет — TArray<FWidgetPath> WidgetPaths;
93 Вызывает Delegate.Execute(WidgetPaths)
95 Перебор — for (const FWidgetPath& WidgetPath : WidgetPaths)
97   Если (WidgetPath.IsValid())
99     Вызывает OutElements.Add(FSlateWidgetElementFactory::Create(WidgetPath))
```

<a id="sym-936559"></a>

## FSlateWidgetLocatorByWidgetPathDelegate::FSlateWidgetLocatorByWidgetPathDelegate

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByDelegate.cpp, строка 107 · function

```
FSlateWidgetLocatorByWidgetPathDelegate::FSlateWidgetLocatorByWidgetPathDelegate(const FLocateSlateWidgetPathElementDelegate & InDelegate,FStringView InDebugName={ })
```

AST · строки 107–110

```
109 Инициализирует — : Delegate(InDelegate), DebugName(InDebugName)
110 Пустое тело функции.
```

<a id="sym-936560"></a>

## FSlateWidgetLocatorByDelegateFactory::Create

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByDelegate.cpp, строка 121 · function

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> FSlateWidgetLocatorByDelegateFactory::Create(const FLocateSlateWidgetPathElementDelegate & Delegate,FStringView DebugName)
```

AST · строки 121–125

```
124 Возвращает MakeShareable(new FSlateWidgetLocatorByWidgetPathDelegate(Delegate, DebugName))
```

<a id="sym-936561"></a>

## FSlateWidgetLocatorByDelegateFactory::Create

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByDelegate.h, строка 12 · prototype

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> FSlateWidgetLocatorByDelegateFactory::Create(const FLocateSlateWidgetElementDelegate & Delegate,FStringView DebugName={ })
```

[Разбор связанной реализации](symbols-0937.md#sym-936555)

<a id="sym-936562"></a>

## FSlateWidgetLocatorByDelegateFactory::Create

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByDelegate.h, строка 15 · prototype

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> FSlateWidgetLocatorByDelegateFactory::Create(const FLocateSlateWidgetPathElementDelegate & Delegate,FStringView DebugName={ })
```

[Разбор связанной реализации](symbols-0937.md#sym-936560)

<a id="sym-936563"></a>

## FSlateWidgetLocatorByPath::FMatcher::IsMatch

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByPath.cpp, строка 23 · prototype

```
bool FSlateWidgetLocatorByPath::FMatcher::IsMatch(const TSharedRef<SWidget> & Widget) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936564"></a>

## FSlateWidgetLocatorByPath::FIdMatcher::~FIdMatcher

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByPath.cpp, строка 33 · function

```
FSlateWidgetLocatorByPath::FIdMatcher::~FIdMatcher()
```

AST · строки 33–34

```
34 Пустое тело функции.
```

<a id="sym-936565"></a>

## FSlateWidgetLocatorByPath::FIdMatcher::IsMatch

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByPath.cpp, строка 36 · function

```
bool FSlateWidgetLocatorByPath::FIdMatcher::IsMatch(const TSharedRef<SWidget> & Widget) const
```

AST · строки 36–54

```
38 Объявляет — const TArray<TSharedRef<FDriverIdMetaData>> AllIdMetaData = Widget->GetAllMetaData<FDriverIdMetaData>();
40 Объявляет — bool bFoundMatch = false;
42 Цикл — for (int32 MetaDataIndex = 0; MetaDataIndex < AllIdMetaData.Num(); ++MetaDataIndex)
44   Объявляет — TSharedRef<FDriverIdMetaData> IdMetaData = AllIdMetaData[MetaDataIndex];
46   Если (IdMetaData->Id == Id)
48     Записывает в bFoundMatch значение true
49     Выходит из ближайшего цикла или switch — break;
53 Возвращает bFoundMatch
```

<a id="sym-936566"></a>

## FSlateWidgetLocatorByPath::FIdMatcher::FIdMatcher

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByPath.cpp, строка 56 · function

```
FSlateWidgetLocatorByPath::FIdMatcher::FIdMatcher(FName InId)
```

AST · строки 56–58

```
57 Инициализирует — : Id(MoveTemp(InId))
58 Пустое тело функции.
```

<a id="sym-936567"></a>

## FSlateWidgetLocatorByPath::FTagMatcher::~FTagMatcher

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByPath.cpp, строка 68 · function

```
FSlateWidgetLocatorByPath::FTagMatcher::~FTagMatcher()
```

AST · строки 68–69

```
69 Пустое тело функции.
```

<a id="sym-936568"></a>

## FSlateWidgetLocatorByPath::FTagMatcher::IsMatch

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByPath.cpp, строка 71 · function

```
bool FSlateWidgetLocatorByPath::FTagMatcher::IsMatch(const TSharedRef<SWidget> & Widget) const
```

AST · строки 71–94

```
73 Если (Widget->GetTag() == Tag)
75   Возвращает true
78 Объявляет — const TArray<TSharedRef<FTagMetaData>> AllMetaData = Widget->GetAllMetaData<FTagMetaData>();
80 Объявляет — bool bFoundMatch = false;
82 Цикл — for (int32 MetaDataIndex = 0; MetaDataIndex < AllMetaData.Num(); ++MetaDataIndex)
84   Объявляет — TSharedRef<FTagMetaData> MetaData = AllMetaData[MetaDataIndex];
86   Если (MetaData->Tag == Tag)
88     Записывает в bFoundMatch значение true
89     Выходит из ближайшего цикла или switch — break;
93 Возвращает bFoundMatch
```

<a id="sym-936569"></a>

## FSlateWidgetLocatorByPath::FTagMatcher::FTagMatcher

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByPath.cpp, строка 96 · function

```
FSlateWidgetLocatorByPath::FTagMatcher::FTagMatcher(FName InTag)
```

AST · строки 96–98

```
97 Инициализирует — : Tag(MoveTemp(InTag))
98 Пустое тело функции.
```

<a id="sym-936570"></a>

## FSlateWidgetLocatorByPath::FTypeMatcher::~FTypeMatcher

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByPath.cpp, строка 108 · function

```
FSlateWidgetLocatorByPath::FTypeMatcher::~FTypeMatcher()
```

AST · строки 108–109

```
109 Пустое тело функции.
```

<a id="sym-936571"></a>

## FSlateWidgetLocatorByPath::FTypeMatcher::IsMatch

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByPath.cpp, строка 111 · function

```
bool FSlateWidgetLocatorByPath::FTypeMatcher::IsMatch(const TSharedRef<SWidget> & Widget) const
```

AST · строки 111–114

```
113 Возвращает Widget->GetType() == Type
```

<a id="sym-936572"></a>

## FSlateWidgetLocatorByPath::FTypeMatcher::FTypeMatcher

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByPath.cpp, строка 116 · function

```
FSlateWidgetLocatorByPath::FTypeMatcher::FTypeMatcher(FName InType)
```

AST · строки 116–118

```
117 Инициализирует — : Type(MoveTemp(InType))
118 Пустое тело функции.
```

<a id="sym-936573"></a>

## FSlateWidgetLocatorByPath::~FSlateWidgetLocatorByPath

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByPath.cpp, строка 125 · function

```
FSlateWidgetLocatorByPath::~FSlateWidgetLocatorByPath()
```

AST · строки 125–126

```
126 Пустое тело функции.
```

<a id="sym-936574"></a>

## FSlateWidgetLocatorByPath::ToDebugString

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByPath.cpp, строка 128 · function

```
FString FSlateWidgetLocatorByPath::ToDebugString() const
```

AST · строки 128–131

```
130 Возвращает TEXT("[By::Path] ") + Path
```

<a id="sym-936575"></a>

## FSlateWidgetLocatorByPath::Locate

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByPath.cpp, строка 133 · function

```
void FSlateWidgetLocatorByPath::Locate(TArray<TSharedRef<IApplicationElement>> & OutElements) const
```

AST · строки 133–248

```
135 Если (Matchers.Num() == 0)
137   Завершает вызов без значения
140 Операция — struct FStackState { FWidgetPath Path; int32 MatcherIndex; }
145 Объявляет — TArray<FStackState> Stack;
147 Если (Root.IsValid())
149   Объявляет — TArray<TSharedRef<IApplicationElement>> OutRootElements;
150   Вызывает Root->Locate(OutRootElements)
152   Перебор — for (const TSharedRef<IApplicationElement>& RootElement : OutRootElements)
154     Объявляет — void* RawElementPtr = RootElement->GetRawElement();
155     Если (RawElementPtr == nullptr)
157       Переходит к следующей итерации — continue;
160     Объявляет — FWidgetPath* RootWidgetPath = static_cast<FWidgetPath*>(RawElementPtr);
162     Объявляет — FStackState NewState;
163     Записывает в NewState.Path значение *RootWidgetPath
164     Записывает в NewState.MatcherIndex значение 0
165     Вызывает Stack.Push(NewState)
168 Иначе
171   Объявляет — TArray<TSharedRef<SWindow>> Windows;
172   Вызывает FSlateApplication::Get().GetAllVisibleWindowsOrdered(/*OUT*/Windows)
174   Перебор — for (const TSharedRef<SWindow>& Window : Windows)
176     Объявляет — FStackState NewState;
177     Записывает в NewState.Path.TopLevelWindow значение Window
178     Вызывает NewState.Path.Widgets.AddWidget(FArrangedWidget(Window, Window->GetWindowGeometryInScreen()))
179     Записывает в NewState.MatcherIndex значение 0
181     Если (Matchers[NewState.MatcherIndex]->IsMatch(Window))
183       Если (Matchers.IsValidIndex(NewState.MatcherIndex + 1))
185         Операция — NewState.MatcherIndex++
186         Вызывает Stack.Push(NewState)
188       Иначе
190         Вызывает OutElements.Add(FSlateWidgetElementFactory::Create(NewState.Path))
193     Иначе
195       Вызывает Stack.Push(NewState)
200 Цикл с условием — while (Stack.Num() > 0)
202   Объявляет — const FStackState State = Stack.Pop();
203   Объявляет — const FArrangedWidget& Candidate = State.Path.Widgets.Last();
205   Объявляет — const bool bAllow3DWidgets = true;
206   Объявляет — const bool bUpdateVisibilityAttributes = true;
207   Объявляет — FArrangedChildren ArrangedChildren(VisibilityFilter, bAllow3DWidgets);
208   Вызывает Candidate.Widget->ArrangeChildren(Candidate.Geometry, ArrangedChildren, bUpdateVisibilityAttributes)
210   Цикл — for (int32 ChildIndex = 0; ChildIndex < ArrangedChildren.Num(); ++ChildIndex)
212     Объявляет — const FArrangedWidget& SomeChild = ArrangedChildren[ChildIndex];
214     Если (Matchers[State.MatcherIndex]->IsMatch(SomeChild.Widget))
216       Если (Matchers.IsValidIndex(State.MatcherIndex + 1))
218         Объявляет — FStackState NewState = State;
219         Вызывает NewState.Path.Widgets.AddWidget(SomeChild)
220         Операция — NewState.MatcherIndex++
221         Вызывает Stack.Push(NewState)
223       Иначе
225         Объявляет — FWidgetPath NewPath = State.Path;
226         Вызывает NewPath.Widgets.AddWidget(SomeChild)
227         Вызывает OutElements.Add(FSlateWidgetElementFactory::Create(NewPath))
230     Иначе
232       Если (Matchers.IsValidIndex(State.MatcherIndex - 1) && Matchers[State.MatcherIndex - 1]->bAllowRelativeDescendants)
234         Объявляет — FStackState NewState = State;
235         Вызывает NewState.Path.Widgets.AddWidget(SomeChild)
236         Вызывает Stack.Push(NewState)
238       Иначе
240         Объявляет — FStackState NewState = State;
241         Вызывает NewState.Path.Widgets.AddWidget(SomeChild)
242         Записывает в NewState.MatcherIndex значение 0
243         Вызывает Stack.Push(NewState)
```

<a id="sym-936576"></a>

## FSlateWidgetLocatorByPath::FSlateWidgetLocatorByPath

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByPath.cpp, строка 252 · function

```
FSlateWidgetLocatorByPath::FSlateWidgetLocatorByPath(const FDriverElementPtr & InRoot,const FString & InPath)
```

AST · строки 252–293

```
255 Инициализирует — : VisibilityFilter(EVisibility::Visible) , Root(InRoot) , Path(InPath)
259 Объявляет — FString TempPath = Path;
261 Если (!Path.IsEmpty())
263   Объявляет — bool bAllowRelativeDescendants = false;
264   Объявляет — int32 Index;
265   Цикл с условием — while (TempPath.FindChar(TEXT('/'), Index))
267     Объявляет — const FString PathPiece = TempPath.Left(Index);
268     Вызывает TempPath.RightChopInline(Index + 1, EAllowShrinking::No)
270     Если (PathPiece.Len() == 0)
272       Если (Matchers.Last()->bAllowRelativeDescendants)
274         Вызывает UE_LOGF(LogAutomationDriver, Error, "Invalid path specified as widget locator: %ls", *Path)
275         Вызывает Matchers.Empty()
276         Выходит из ближайшего цикла или switch — break;
278       Иначе
280         Записывает в Matchers.Last()->bAllowRelativeDescendants значение true
283     Иначе
285       Вызывает AddMatcher(PathPiece)
286       Записывает в Matchers.Last()->bAllowRelativeDescendants значение false
290   Вызывает AddMatcher(TempPath)
291   Записывает в Matchers.Last()->bAllowRelativeDescendants значение bAllowRelativeDescendants
```

<a id="sym-936577"></a>

## FSlateWidgetLocatorByPath::AddMatcher

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByPath.cpp, строка 295 · function

```
void FSlateWidgetLocatorByPath::AddMatcher(const FString & PathPiece)
```

AST · строки 295–309

```
297 Если (PathPiece[0] == TEXT('#'))
299   Вызывает Matchers.Add(MakeShareable(new FIdMatcher(*PathPiece.Right(PathPiece.Len() - 1))))
301 Иначе
301   Если (PathPiece[0] == TEXT('<'))
303     Вызывает Matchers.Add(MakeShareable(new FTypeMatcher(*PathPiece.Mid(1, PathPiece.Len() - 2))))
305   Иначе
307     Вызывает Matchers.Add(MakeShareable(new FTagMatcher(*PathPiece)))
```

<a id="sym-936578"></a>

## FSlateWidgetLocatorByPathFactory::Create

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByPath.cpp, строка 322 · function

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> FSlateWidgetLocatorByPathFactory::Create(const FString & Path)
```

Возвращает результат FSlateWidgetLocatorByPathFactory::Create с аргументами nullptr, Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–326

```
325 Возвращает FSlateWidgetLocatorByPathFactory::Create(nullptr, Path)
```

<a id="sym-936579"></a>

## FSlateWidgetLocatorByPathFactory::Create

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByPath.cpp, строка 328 · function

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> FSlateWidgetLocatorByPathFactory::Create(const FDriverElementPtr & Root,const FString & Path)
```

AST · строки 328–333

```
332 Возвращает MakeShareable(new FSlateWidgetLocatorByPath(Root, Path))
```

<a id="sym-936580"></a>

## FSlateWidgetLocatorByPathFactory::Create

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByPath.h, строка 13 · prototype

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> FSlateWidgetLocatorByPathFactory::Create(const FString & Path)
```

[Разбор связанной реализации](symbols-0937.md#sym-936578)

<a id="sym-936581"></a>

## FSlateWidgetLocatorByPathFactory::Create

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByPath.h, строка 16 · prototype

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> FSlateWidgetLocatorByPathFactory::Create(const FDriverElementPtr & Root,const FString & Path)
```

[Разбор связанной реализации](symbols-0937.md#sym-936579)

<a id="sym-936582"></a>

## FSlateWidgetLocatorByUniqueTag::~FSlateWidgetLocatorByUniqueTag

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByUniqueTag.cpp, строка 14 · function

```
FSlateWidgetLocatorByUniqueTag::~FSlateWidgetLocatorByUniqueTag()
```

AST · строки 14–15

```
15 Пустое тело функции.
```

<a id="sym-936583"></a>

## FSlateWidgetLocatorByUniqueTag::ToDebugString

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByUniqueTag.cpp, строка 17 · function

```
FString FSlateWidgetLocatorByUniqueTag::ToDebugString() const
```

AST · строки 17–21

```
19 Объявляет — const FString Address = FString::Printf(TEXT("0x%p"), &UniqueMetaData.Get());
20 Возвращает TEXT("[UniqueTag] ") + Address
```

<a id="sym-936584"></a>

## FSlateWidgetLocatorByUniqueTag::Locate

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByUniqueTag.cpp, строка 23 · function

```
void FSlateWidgetLocatorByUniqueTag::Locate(TArray<TSharedRef<IApplicationElement>> & OutElements) const
```

AST · строки 23–80

```
26 Объявляет — TArray<TSharedRef<SWindow>> Windows;
27 Вызывает FSlateApplication::Get().GetAllVisibleWindowsOrdered(/*OUT*/Windows)
29 Операция — struct FStackState { FWidgetPath Path; }
33 Объявляет — TArray<FStackState> Stack;
35 Перебор — for (const TSharedRef<SWindow>& Window : Windows)
37   Объявляет — FStackState NewState;
38   Вызывает NewState.Path.Widgets.AddWidget(FArrangedWidget(Window, Window->GetWindowGeometryInScreen()))
40   Если (Window->GetAllMetaData<FDriverUniqueTagMetaData>().Contains(UniqueMetaData))
42     Вызывает OutElements.Add(FSlateWidgetElementFactory::Create(NewState.Path))
43     Выходит из ближайшего цикла или switch — break;
45   Иначе
47     Вызывает Stack.Push(NewState)
51 Цикл с условием — while (Stack.Num() > 0 && OutElements.Num() == 0)
53   Объявляет — const FStackState State = Stack.Pop();
54   Объявляет — const FArrangedWidget& Candidate = State.Path.Widgets.Last();
56   Объявляет — const bool bAllow3DWidgets = true;
57   Объявляет — const bool bUpdateVisibilityAttributes = true;
58   Объявляет — FArrangedChildren ArrangedChildren(VisibilityFilter, bAllow3DWidgets);
59   Вызывает Candidate.Widget->ArrangeChildren(Candidate.Geometry, ArrangedChildren, bUpdateVisibilityAttributes)
61   Цикл — for (int32 ChildIndex = 0; ChildIndex < ArrangedChildren.Num(); ++ChildIndex)
63     Объявляет — const FArrangedWidget& SomeChild = ArrangedChildren[ChildIndex];
65     Если (SomeChild.Widget->GetAllMetaData<FDriverUniqueTagMetaData>().Contains(UniqueMetaData))
67       Объявляет — FWidgetPath NewPath = State.Path;
68       Вызывает NewPath.Widgets.AddWidget(SomeChild)
69       Вызывает OutElements.Add(FSlateWidgetElementFactory::Create(NewPath))
70       Выходит из ближайшего цикла или switch — break;
72     Иначе
74       Объявляет — FStackState NewState = State;
75       Вызывает NewState.Path.Widgets.AddWidget(SomeChild)
76       Вызывает Stack.Push(NewState)
```

<a id="sym-936585"></a>

## FSlateWidgetLocatorByUniqueTag::FSlateWidgetLocatorByUniqueTag

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByUniqueTag.cpp, строка 85 · function

```
FSlateWidgetLocatorByUniqueTag::FSlateWidgetLocatorByUniqueTag(const TSharedRef<FDriverUniqueTagMetaData> & InUniqueMetaData)
```

AST · строки 85–89

```
87 Инициализирует — : UniqueMetaData(InUniqueMetaData) , VisibilityFilter(EVisibility::Visible)
89 Пустое тело функции.
```

<a id="sym-936586"></a>

## FSlateWidgetLocatorByUniqueTagFactory::Create

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByUniqueTag.cpp, строка 100 · function

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> FSlateWidgetLocatorByUniqueTagFactory::Create(const TSharedRef<FDriverUniqueTagMetaData> & UniqueMetaData)
```

AST · строки 100–104

```
103 Возвращает MakeShareable(new FSlateWidgetLocatorByUniqueTag(UniqueMetaData))
```

<a id="sym-936587"></a>

## FSlateWidgetLocatorByUniqueTagFactory::Create

Source/Developer/AutomationDriver/Private/Locators/SlateWidgetLocatorByUniqueTag.h, строка 13 · prototype

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> FSlateWidgetLocatorByUniqueTagFactory::Create(const TSharedRef<FDriverUniqueTagMetaData> & UniqueMetaData)
```

[Разбор связанной реализации](symbols-0937.md#sym-936586)

<a id="sym-936588"></a>

## FWidgetLocatorByFilter::~FWidgetLocatorByFilter

Source/Developer/AutomationDriver/Private/Locators/WidgetLocatorByFilter.cpp, строка 12 · function

```
FWidgetLocatorByFilter::~FWidgetLocatorByFilter()
```

AST · строки 12–13

```
13 Пустое тело функции.
```

<a id="sym-936589"></a>

## FWidgetLocatorByFilter::ToDebugString

Source/Developer/AutomationDriver/Private/Locators/WidgetLocatorByFilter.cpp, строка 15 · function

```
FString FWidgetLocatorByFilter::ToDebugString() const
```

AST · строки 15–18

```
17 Возвращает RootLocator->ToDebugString() + " " + DebugString
```

<a id="sym-936590"></a>

## FWidgetLocatorByFilter::Locate

Source/Developer/AutomationDriver/Private/Locators/WidgetLocatorByFilter.cpp, строка 20 · function

```
void FWidgetLocatorByFilter::Locate(TArray<TSharedRef<IApplicationElement>> & OutElements) const
```

AST · строки 20–35

```
22 Вызывает RootLocator->Locate(OutElements)
24 Цикл — for (int32 i = 0; i < OutElements.Num();)
26   Если (Filter(OutElements[i]))
28     Операция — i++
30   Иначе
32     Вызывает OutElements.RemoveAtSwap(i)
```

<a id="sym-936591"></a>

## FWidgetLocatorByFilter::FWidgetLocatorByFilter

Source/Developer/AutomationDriver/Private/Locators/WidgetLocatorByFilter.cpp, строка 38 · function

```
FWidgetLocatorByFilter::FWidgetLocatorByFilter(const FString & InDebugString,const FElementLocatorRef & InRootLocator,FFilterFunction InFilter)
```

AST · строки 38–45

```
41 Инициализирует — : DebugString{ InDebugString }, RootLocator{ InRootLocator }, Filter{ MoveTemp(InFilter) }
45 Пустое тело функции.
```

<a id="sym-936592"></a>

## FWidgetLocatorByFilterFactory::Create

Source/Developer/AutomationDriver/Private/Locators/WidgetLocatorByFilter.cpp, строка 56 · function

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> FWidgetLocatorByFilterFactory::Create(const FString & DebugString,const FElementLocatorRef & RootLocator,FFilterFunction Filter)
```

AST · строки 56–62

```
61 Возвращает MakeShareable(new FWidgetLocatorByFilter(DebugString, RootLocator, MoveTemp(Filter)))
```

<a id="sym-936593"></a>

## FWidgetLocatorByFilterFactory::Create

Source/Developer/AutomationDriver/Private/Locators/WidgetLocatorByFilter.h, строка 24 · prototype

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> FWidgetLocatorByFilterFactory::Create(const FString & DebugString,const FElementLocatorRef & RootLocator,FFilterFunction Filter)
```

[Разбор связанной реализации](symbols-0937.md#sym-936592)

Комментарий исходника

```
Creates a new element locator that limits the elements discovered by the provided root locator to those determined by the filter function.

@param DebugString - The string used for debugging and logging purposes to represent this particular instance of the filter locator
@param RootLocator - The reference to the element locator where the search will be started from
@param Filter - The function applied to the elements found by the root locator to determine which should be saved as a result.
@return a locator which uses the specified root locator and a filter function to discover appropriate elements
```

<a id="sym-936594"></a>

## FDriverUniqueTagMetaData::SLATE_METADATA_TYPE

Source/Developer/AutomationDriver/Private/MetaData/DriverUniqueTagMetaData.h, строка 10 · function

```
FDriverUniqueTagMetaData::SLATE_METADATA_TYPE(FDriverUniqueTagMetaData,ISlateMetaData)
```

Границы Ctags · строки 10–13

```
13 Пустое тело функции.
```

<a id="sym-936595"></a>

## FPassThroughMessageHandlerImpl::~FPassThroughMessageHandlerImpl

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 13 · function

```
FPassThroughMessageHandlerImpl::~FPassThroughMessageHandlerImpl()
```

AST · строки 13–14

```
14 Пустое тело функции.
```

<a id="sym-936596"></a>

## FPassThroughMessageHandlerImpl::IsHandlingMessages

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 16 · function

```
bool FPassThroughMessageHandlerImpl::IsHandlingMessages() const
```

AST · строки 16–19

```
18 Возвращает bAllowMessageHandling
```

<a id="sym-936597"></a>

## FPassThroughMessageHandlerImpl::SetAllowMessageHandling

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 21 · function

```
void FPassThroughMessageHandlerImpl::SetAllowMessageHandling(bool bValue)
```

Выполняет присваивание bAllowMessageHandling из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–24

```
23 Записывает в bAllowMessageHandling значение bValue
```

<a id="sym-936598"></a>

## FPassThroughMessageHandlerImpl::ShouldProcessUserInputMessages

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 28 · function

```
bool FPassThroughMessageHandlerImpl::ShouldProcessUserInputMessages(const TSharedPtr<FGenericWindow> & PlatformWindow) const
```

Возвращает результат RealMessageHandler->ShouldProcessUserInputMessages с аргументами PlatformWindow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает RealMessageHandler->ShouldProcessUserInputMessages(PlatformWindow)
```

<a id="sym-936599"></a>

## FPassThroughMessageHandlerImpl::OnKeyChar

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 33 · function

```
bool FPassThroughMessageHandlerImpl::OnKeyChar(const TCHAR Character,const bool IsRepeat)
```

AST · строки 33–41

```
35 Если (!bAllowMessageHandling)
37   Возвращает false
40 Возвращает RealMessageHandler->OnKeyChar(Character, IsRepeat)
```

<a id="sym-936600"></a>

## FPassThroughMessageHandlerImpl::OnKeyDown

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 43 · function

```
bool FPassThroughMessageHandlerImpl::OnKeyDown(const int32 KeyCode,const uint32 CharacterCode,const bool IsRepeat)
```

AST · строки 43–51

```
45 Если (!bAllowMessageHandling)
47   Возвращает false
50 Возвращает RealMessageHandler->OnKeyDown(KeyCode, CharacterCode, IsRepeat)
```

<a id="sym-936601"></a>

## FPassThroughMessageHandlerImpl::OnKeyUp

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 53 · function

```
bool FPassThroughMessageHandlerImpl::OnKeyUp(const int32 KeyCode,const uint32 CharacterCode,const bool IsRepeat)
```

AST · строки 53–69

```
55 Объявляет — const FKey Key = FInputKeyManager::Get().GetKeyFromCodes(KeyCode, CharacterCode);
57 Если (Key == EKeys::ScrollLock)
60   Записывает в bAllowMessageHandling значение !bAllowMessageHandling
63 Если (!bAllowMessageHandling)
65   Возвращает false
68 Возвращает RealMessageHandler->OnKeyUp(KeyCode, CharacterCode, IsRepeat)
```

<a id="sym-936602"></a>

## FPassThroughMessageHandlerImpl::OnMouseDown

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 71 · function

```
bool FPassThroughMessageHandlerImpl::OnMouseDown(const TSharedPtr<FGenericWindow> & Window,const EMouseButtons::Type Button)
```

AST · строки 71–79

```
73 Если (!bAllowMessageHandling)
75   Возвращает false
78 Возвращает RealMessageHandler->OnMouseDown(Window, Button)
```

<a id="sym-936603"></a>

## FPassThroughMessageHandlerImpl::OnMouseDown

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 81 · function

```
bool FPassThroughMessageHandlerImpl::OnMouseDown(const TSharedPtr<FGenericWindow> & Window,const EMouseButtons::Type Button,const FVector2D CursorPos)
```

AST · строки 81–89

```
83 Если (!bAllowMessageHandling)
85   Возвращает false
88 Возвращает RealMessageHandler->OnMouseDown(Window, Button, CursorPos)
```

<a id="sym-936604"></a>

## FPassThroughMessageHandlerImpl::OnMouseUp

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 91 · function

```
bool FPassThroughMessageHandlerImpl::OnMouseUp(const EMouseButtons::Type Button)
```

AST · строки 91–99

```
93 Если (!bAllowMessageHandling)
95   Возвращает false
98 Возвращает RealMessageHandler->OnMouseUp(Button)
```

<a id="sym-936605"></a>

## FPassThroughMessageHandlerImpl::OnMouseUp

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 101 · function

```
bool FPassThroughMessageHandlerImpl::OnMouseUp(const EMouseButtons::Type Button,const FVector2D CursorPos)
```

AST · строки 101–109

```
103 Если (!bAllowMessageHandling)
105   Возвращает false
108 Возвращает RealMessageHandler->OnMouseUp(Button, CursorPos)
```

<a id="sym-936606"></a>

## FPassThroughMessageHandlerImpl::OnMouseDoubleClick

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 111 · function

```
bool FPassThroughMessageHandlerImpl::OnMouseDoubleClick(const TSharedPtr<FGenericWindow> & Window,const EMouseButtons::Type Button)
```

AST · строки 111–119

```
113 Если (!bAllowMessageHandling)
115   Возвращает false
118 Возвращает RealMessageHandler->OnMouseDoubleClick(Window, Button)
```

<a id="sym-936607"></a>

## FPassThroughMessageHandlerImpl::OnMouseDoubleClick

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 121 · function

```
bool FPassThroughMessageHandlerImpl::OnMouseDoubleClick(const TSharedPtr<FGenericWindow> & Window,const EMouseButtons::Type Button,const FVector2D CursorPos)
```

AST · строки 121–129

```
123 Если (!bAllowMessageHandling)
125   Возвращает false
128 Возвращает RealMessageHandler->OnMouseDoubleClick(Window, Button, CursorPos)
```

<a id="sym-936608"></a>

## FPassThroughMessageHandlerImpl::OnMouseWheel

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 131 · function

```
bool FPassThroughMessageHandlerImpl::OnMouseWheel(const float Delta)
```

AST · строки 131–139

```
133 Если (!bAllowMessageHandling)
135   Возвращает false
138 Возвращает RealMessageHandler->OnMouseWheel(Delta)
```

<a id="sym-936609"></a>

## FPassThroughMessageHandlerImpl::OnMouseWheel

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 141 · function

```
bool FPassThroughMessageHandlerImpl::OnMouseWheel(const float Delta,const FVector2D CursorPos)
```

AST · строки 141–149

```
143 Если (!bAllowMessageHandling)
145   Возвращает false
148 Возвращает RealMessageHandler->OnMouseWheel(Delta, CursorPos)
```

<a id="sym-936610"></a>

## FPassThroughMessageHandlerImpl::OnMouseMove

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 151 · function

```
bool FPassThroughMessageHandlerImpl::OnMouseMove()
```

AST · строки 151–159

```
153 Если (!bAllowMessageHandling)
155   Возвращает false
158 Возвращает RealMessageHandler->OnMouseMove()
```

<a id="sym-936611"></a>

## FPassThroughMessageHandlerImpl::OnRawMouseMove

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 161 · function

```
bool FPassThroughMessageHandlerImpl::OnRawMouseMove(const int32 X,const int32 Y)
```

AST · строки 161–169

```
163 Если (!bAllowMessageHandling)
165   Возвращает false
168 Возвращает RealMessageHandler->OnRawMouseMove(X, Y)
```

<a id="sym-936612"></a>

## FPassThroughMessageHandlerImpl::OnCursorSet

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 171 · function

```
bool FPassThroughMessageHandlerImpl::OnCursorSet()
```

AST · строки 171–179

```
173 Если (!bAllowMessageHandling)
175   Возвращает false
178 Возвращает RealMessageHandler->OnCursorSet()
```

<a id="sym-936613"></a>

## FPassThroughMessageHandlerImpl::OnControllerAnalog

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 181 · function

```
bool FPassThroughMessageHandlerImpl::OnControllerAnalog(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,float AnalogValue)
```

AST · строки 181–189

```
183 Если (!bAllowMessageHandling)
185   Возвращает false
188 Возвращает RealMessageHandler->OnControllerAnalog(KeyName, PlatformUserId, InputDeviceId, AnalogValue)
```

<a id="sym-936614"></a>

## FPassThroughMessageHandlerImpl::OnControllerButtonPressed

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 191 · function

```
bool FPassThroughMessageHandlerImpl::OnControllerButtonPressed(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,bool IsRepeat)
```

AST · строки 191–199

```
193 Если (!bAllowMessageHandling)
195   Возвращает false
198 Возвращает RealMessageHandler->OnControllerButtonPressed(KeyName, PlatformUserId, InputDeviceId, IsRepeat)
```

<a id="sym-936615"></a>

## FPassThroughMessageHandlerImpl::OnControllerButtonReleased

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 201 · function

```
bool FPassThroughMessageHandlerImpl::OnControllerButtonReleased(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,bool IsRepeat)
```

AST · строки 201–209

```
203 Если (!bAllowMessageHandling)
205   Возвращает false
208 Возвращает RealMessageHandler->OnControllerButtonReleased(KeyName, PlatformUserId, InputDeviceId, IsRepeat)
```

<a id="sym-936616"></a>

## FPassThroughMessageHandlerImpl::OnBeginGesture

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 211 · function

```
void FPassThroughMessageHandlerImpl::OnBeginGesture()
```

AST · строки 211–219

```
213 Если (!bAllowMessageHandling)
215   Завершает вызов без значения
218 Возвращает RealMessageHandler->OnBeginGesture()
```

<a id="sym-936617"></a>

## FPassThroughMessageHandlerImpl::OnTouchGesture

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 221 · function

```
bool FPassThroughMessageHandlerImpl::OnTouchGesture(EGestureEvent GestureType,const FVector2D & Delta,float WheelDelta,bool bIsDirectionInvertedFromDevice)
```

AST · строки 221–229

```
223 Если (!bAllowMessageHandling)
225   Возвращает false
228 Возвращает RealMessageHandler->OnTouchGesture(GestureType, Delta, WheelDelta, bIsDirectionInvertedFromDevice)
```

<a id="sym-936618"></a>

## FPassThroughMessageHandlerImpl::OnEndGesture

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 231 · function

```
void FPassThroughMessageHandlerImpl::OnEndGesture()
```

AST · строки 231–239

```
233 Если (!bAllowMessageHandling)
235   Завершает вызов без значения
238 Вызывает RealMessageHandler->OnEndGesture()
```

<a id="sym-936619"></a>

## FPassThroughMessageHandlerImpl::OnTouchStarted

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 241 · function

```
bool FPassThroughMessageHandlerImpl::OnTouchStarted(const TSharedPtr<FGenericWindow> & Window,const FVector2D & Location,float Force,int32 TouchIndex,int32 ControllerId)
```

AST · строки 241–249

```
243 Если (!bAllowMessageHandling)
245   Возвращает false
248 Возвращает RealMessageHandler->OnTouchStarted(Window, Location, Force, TouchIndex, ControllerId)
```

<a id="sym-936620"></a>

## FPassThroughMessageHandlerImpl::OnTouchMoved

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 251 · function

```
bool FPassThroughMessageHandlerImpl::OnTouchMoved(const FVector2D & Location,float Force,int32 TouchIndex,int32 ControllerId)
```

AST · строки 251–259

```
253 Если (!bAllowMessageHandling)
255   Возвращает false
258 Возвращает RealMessageHandler->OnTouchMoved(Location, Force, TouchIndex, ControllerId)
```

<a id="sym-936621"></a>

## FPassThroughMessageHandlerImpl::OnTouchEnded

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 261 · function

```
bool FPassThroughMessageHandlerImpl::OnTouchEnded(const FVector2D & Location,int32 TouchIndex,int32 ControllerId)
```

AST · строки 261–269

```
263 Если (!bAllowMessageHandling)
265   Возвращает false
268 Возвращает RealMessageHandler->OnTouchEnded(Location, TouchIndex, ControllerId)
```

<a id="sym-936622"></a>

## FPassThroughMessageHandlerImpl::OnTouchForceChanged

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 271 · function

```
bool FPassThroughMessageHandlerImpl::OnTouchForceChanged(const FVector2D & Location,float Force,int32 TouchIndex,int32 ControllerId)
```

AST · строки 271–279

```
273 Если (!bAllowMessageHandling)
275   Возвращает false
278 Возвращает RealMessageHandler->OnTouchForceChanged(Location, Force, TouchIndex, ControllerId)
```

<a id="sym-936623"></a>

## FPassThroughMessageHandlerImpl::OnTouchFirstMove

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 281 · function

```
bool FPassThroughMessageHandlerImpl::OnTouchFirstMove(const FVector2D & Location,float Force,int32 TouchIndex,int32 ControllerId)
```

AST · строки 281–289

```
283 Если (!bAllowMessageHandling)
285   Возвращает false
288 Возвращает RealMessageHandler->OnTouchFirstMove(Location, Force, TouchIndex, ControllerId)
```

<a id="sym-936624"></a>

## FPassThroughMessageHandlerImpl::OnMotionDetected

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 291 · function

```
bool FPassThroughMessageHandlerImpl::OnMotionDetected(const FVector & Tilt,const FVector & RotationRate,const FVector & Gravity,const FVector & Acceleration,int32 ControllerId)
```

AST · строки 291–299

```
293 Если (!bAllowMessageHandling)
295   Возвращает false
298 Возвращает RealMessageHandler->OnMotionDetected(Tilt, RotationRate, Gravity, Acceleration, ControllerId)
```

<a id="sym-936625"></a>

## FPassThroughMessageHandlerImpl::OnSizeChanged

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 301 · function

```
bool FPassThroughMessageHandlerImpl::OnSizeChanged(const TSharedRef<FGenericWindow> & Window,const int32 Width,const int32 Height,bool bWasMinimized=false)
```

AST · строки 301–309

```
303 Если (!bAllowMessageHandling)
305   Возвращает false
308 Возвращает RealMessageHandler->OnSizeChanged(Window, Width, Height, bWasMinimized)
```

<a id="sym-936626"></a>

## FPassThroughMessageHandlerImpl::OnOSPaint

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 311 · function

```
void FPassThroughMessageHandlerImpl::OnOSPaint(const TSharedRef<FGenericWindow> & Window)
```

Передаёт управление RealMessageHandler->OnOSPaint с аргументами Window. Сам вызов записан как отдельная инструкция.

AST · строки 311–314

```
313 Вызывает RealMessageHandler->OnOSPaint(Window)
```

<a id="sym-936627"></a>

## FPassThroughMessageHandlerImpl::GetSizeLimitsForWindow

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 316 · function

```
FWindowSizeLimits FPassThroughMessageHandlerImpl::GetSizeLimitsForWindow(const TSharedRef<FGenericWindow> & Window) const
```

Возвращает результат RealMessageHandler->GetSizeLimitsForWindow с аргументами Window. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–319

```
318 Возвращает RealMessageHandler->GetSizeLimitsForWindow(Window)
```

<a id="sym-936628"></a>

## FPassThroughMessageHandlerImpl::OnResizingWindow

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 321 · function

```
void FPassThroughMessageHandlerImpl::OnResizingWindow(const TSharedRef<FGenericWindow> & Window)
```

AST · строки 321–329

```
323 Если (!bAllowMessageHandling)
325   Завершает вызов без значения
328 Вызывает RealMessageHandler->OnResizingWindow(Window)
```

<a id="sym-936629"></a>

## FPassThroughMessageHandlerImpl::BeginReshapingWindow

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 331 · function

```
bool FPassThroughMessageHandlerImpl::BeginReshapingWindow(const TSharedRef<FGenericWindow> & Window)
```

AST · строки 331–339

```
333 Если (!bAllowMessageHandling)
335   Возвращает false
338 Возвращает RealMessageHandler->BeginReshapingWindow(Window)
```

<a id="sym-936630"></a>

## FPassThroughMessageHandlerImpl::FinishedReshapingWindow

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 341 · function

```
void FPassThroughMessageHandlerImpl::FinishedReshapingWindow(const TSharedRef<FGenericWindow> & Window)
```

AST · строки 341–349

```
343 Если (!bAllowMessageHandling)
345   Завершает вызов без значения
348 Вызывает RealMessageHandler->FinishedReshapingWindow(Window)
```

<a id="sym-936631"></a>

## FPassThroughMessageHandlerImpl::OnMovedWindow

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 351 · function

```
void FPassThroughMessageHandlerImpl::OnMovedWindow(const TSharedRef<FGenericWindow> & Window,const int32 X,const int32 Y)
```

AST · строки 351–359

```
353 Если (!bAllowMessageHandling)
355   Завершает вызов без значения
358 Вызывает RealMessageHandler->OnMovedWindow(Window, X, Y)
```

<a id="sym-936632"></a>

## FPassThroughMessageHandlerImpl::OnWindowActivationChanged

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 361 · function

```
bool FPassThroughMessageHandlerImpl::OnWindowActivationChanged(const TSharedRef<FGenericWindow> & Window,const EWindowActivation ActivationType)
```

Возвращает результат RealMessageHandler->OnWindowActivationChanged с аргументами Window, ActivationType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–364

```
363 Возвращает RealMessageHandler->OnWindowActivationChanged(Window, ActivationType)
```

<a id="sym-936633"></a>

## FPassThroughMessageHandlerImpl::OnApplicationActivationChanged

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 366 · function

```
bool FPassThroughMessageHandlerImpl::OnApplicationActivationChanged(const bool IsActive)
```

Возвращает результат RealMessageHandler->OnApplicationActivationChanged с аргументами IsActive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–369

```
368 Возвращает RealMessageHandler->OnApplicationActivationChanged(IsActive)
```

<a id="sym-936634"></a>

## FPassThroughMessageHandlerImpl::OnConvertibleLaptopModeChanged

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 371 · function

```
bool FPassThroughMessageHandlerImpl::OnConvertibleLaptopModeChanged()
```

AST · строки 371–379

```
373 Если (!bAllowMessageHandling)
375   Возвращает true
378 Возвращает RealMessageHandler->OnConvertibleLaptopModeChanged()
```

<a id="sym-936635"></a>

## FPassThroughMessageHandlerImpl::GetWindowZoneForPoint

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 381 · function

```
EWindowZone::Type FPassThroughMessageHandlerImpl::GetWindowZoneForPoint(const TSharedRef<FGenericWindow> & Window,const int32 X,const int32 Y)
```

AST · строки 381–389

```
383 Если (!bAllowMessageHandling)
385   Возвращает EWindowZone::NotInWindow
388 Возвращает RealMessageHandler->GetWindowZoneForPoint(Window, X, Y)
```

<a id="sym-936636"></a>

## FPassThroughMessageHandlerImpl::OnWindowClose

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 391 · function

```
void FPassThroughMessageHandlerImpl::OnWindowClose(const TSharedRef<FGenericWindow> & Window)
```

AST · строки 391–399

```
393 Если (!bAllowMessageHandling)
395   Завершает вызов без значения
398 Вызывает RealMessageHandler->OnWindowClose(Window)
```

<a id="sym-936637"></a>

## FPassThroughMessageHandlerImpl::OnDragEnterText

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 401 · function

```
EDropEffect::Type FPassThroughMessageHandlerImpl::OnDragEnterText(const TSharedRef<FGenericWindow> & Window,const FString & Text)
```

AST · строки 401–409

```
403 Если (!bAllowMessageHandling)
405   Возвращает EDropEffect::None
408 Возвращает RealMessageHandler->OnDragEnterText(Window, Text)
```

<a id="sym-936638"></a>

## FPassThroughMessageHandlerImpl::OnDragEnterFiles

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 411 · function

```
EDropEffect::Type FPassThroughMessageHandlerImpl::OnDragEnterFiles(const TSharedRef<FGenericWindow> & Window,const TArray<FString> & Files)
```

AST · строки 411–419

```
413 Если (!bAllowMessageHandling)
415   Возвращает EDropEffect::None
418 Возвращает RealMessageHandler->OnDragEnterFiles(Window, Files)
```

<a id="sym-936639"></a>

## FPassThroughMessageHandlerImpl::OnDragOver

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 421 · function

```
EDropEffect::Type FPassThroughMessageHandlerImpl::OnDragOver(const TSharedPtr<FGenericWindow> & Window)
```

AST · строки 421–429

```
423 Если (!bAllowMessageHandling)
425   Возвращает EDropEffect::None
428 Возвращает RealMessageHandler->OnDragOver(Window)
```

<a id="sym-936640"></a>

## FPassThroughMessageHandlerImpl::OnDragLeave

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 431 · function

```
void FPassThroughMessageHandlerImpl::OnDragLeave(const TSharedPtr<FGenericWindow> & Window)
```

AST · строки 431–439

```
433 Если (!bAllowMessageHandling)
435   Завершает вызов без значения
438 Вызывает RealMessageHandler->OnDragLeave(Window)
```

<a id="sym-936641"></a>

## FPassThroughMessageHandlerImpl::OnDragDrop

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 441 · function

```
EDropEffect::Type FPassThroughMessageHandlerImpl::OnDragDrop(const TSharedPtr<FGenericWindow> & Window)
```

AST · строки 441–449

```
443 Если (!bAllowMessageHandling)
445   Возвращает EDropEffect::None
448 Возвращает RealMessageHandler->OnDragDrop(Window)
```

<a id="sym-936642"></a>

## FPassThroughMessageHandlerImpl::OnWindowAction

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 451 · function

```
bool FPassThroughMessageHandlerImpl::OnWindowAction(const TSharedRef<FGenericWindow> & Window,const EWindowAction::Type InActionType)
```

AST · строки 451–459

```
453 Если (!bAllowMessageHandling)
455   Возвращает true
458 Возвращает RealMessageHandler->OnWindowAction(Window, InActionType)
```

<a id="sym-936643"></a>

## FPassThroughMessageHandlerImpl::FPassThroughMessageHandlerImpl

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 463 · function

```
FPassThroughMessageHandlerImpl::FPassThroughMessageHandlerImpl(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 463–467

```
465 Инициализирует — : RealMessageHandler(InMessageHandler) , bAllowMessageHandling(false)
467 Пустое тело функции.
```

<a id="sym-936644"></a>

## FPassThroughMessageHandlerFactory::~FPassThroughMessageHandlerFactory

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 483 · function

```
FPassThroughMessageHandlerFactory::~FPassThroughMessageHandlerFactory()
```

AST · строки 483–484

```
484 Пустое тело функции.
```

<a id="sym-936645"></a>

## FPassThroughMessageHandlerFactory::Create

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 486 · function

```
TSharedRef<FPassThroughMessageHandler> FPassThroughMessageHandlerFactory::Create(const TSharedRef<FGenericApplicationMessageHandler> & MessageHandler) const
```

AST · строки 486–490

```
489 Возвращает MakeShareable(new FPassThroughMessageHandlerImpl(MessageHandler))
```

<a id="sym-936646"></a>

## FPassThroughMessageHandlerFactoryFactory::Create

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.cpp, строка 493 · function

```
TSharedRef<IPassThroughMessageHandlerFactory> FPassThroughMessageHandlerFactoryFactory::Create()
```

AST · строки 493–496

```
495 Возвращает MakeShareable(new FPassThroughMessageHandlerFactory())
```

<a id="sym-936647"></a>

## FPassThroughMessageHandler::~FPassThroughMessageHandler

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.h, строка 11 · prototype

```
FPassThroughMessageHandler::~FPassThroughMessageHandler()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-936648"></a>

## FPassThroughMessageHandler::IsHandlingMessages

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.h, строка 13 · prototype

```
bool FPassThroughMessageHandler::IsHandlingMessages() const
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936649"></a>

## FPassThroughMessageHandler::SetAllowMessageHandling

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.h, строка 15 · prototype

```
void FPassThroughMessageHandler::SetAllowMessageHandling(bool bValue)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936650"></a>

## IPassThroughMessageHandlerFactory::~IPassThroughMessageHandlerFactory

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.h, строка 23 · prototype

```
IPassThroughMessageHandlerFactory::~IPassThroughMessageHandlerFactory()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-936651"></a>

## IPassThroughMessageHandlerFactory::Create

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.h, строка 25 · prototype

```
TSharedRef<FPassThroughMessageHandler> IPassThroughMessageHandlerFactory::Create(const TSharedRef<FGenericApplicationMessageHandler> & MessageHandler) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936652"></a>

## FPassThroughMessageHandlerFactoryFactory::Create

Source/Developer/AutomationDriver/Private/PassThroughMessageHandler.h, строка 33 · prototype

```
TSharedRef<IPassThroughMessageHandlerFactory> FPassThroughMessageHandlerFactoryFactory::Create()
```

[Разбор связанной реализации](symbols-0937.md#sym-936646)

<a id="sym-936653"></a>

## FSlateWidgetElement::~FSlateWidgetElement

Source/Developer/AutomationDriver/Private/SlateWidgetElement.cpp, строка 25 · function

```
FSlateWidgetElement::~FSlateWidgetElement()
```

AST · строки 25–26

```
26 Пустое тело функции.
```

<a id="sym-936654"></a>

## FSlateWidgetElement::ToDebugString

Source/Developer/AutomationDriver/Private/SlateWidgetElement.cpp, строка 28 · function

```
FString FSlateWidgetElement::ToDebugString() const
```

AST · строки 28–83

```
30 Объявляет — const TSharedRef<SWidget> Widget = WidgetPath.Widgets.Last().Widget;
31 Объявляет — const TArray<TSharedRef<FDriverIdMetaData>> AllIdMetaData = Widget->GetAllMetaData<FDriverIdMetaData>();
32 Объявляет — const TArray<TSharedRef<FTagMetaData>> AllTagMetaData = Widget->GetAllMetaData<FTagMetaData>();
35 Объявляет — FString DebugString;
37 Объявляет — const FString Address = FString::Printf(TEXT("0x%p"), &Widget.Get());
38 Обновляет DebugString операцией += с TEXT("(") + Widget->GetTypeAsString() + TEXT(") ") + Address
40 Если (AllIdMetaData.Num() + AllTagMetaData.Num() > 0 || !Widget->GetTag().IsNone())
42   Обновляет DebugString операцией += с TEXT(" [")
44   Объявляет — bool bHasPrecedingIdentifier = false;
45   Перебор — for (const TSharedRef<FDriverIdMetaData>& MetaData : AllIdMetaData)
47     Если (bHasPrecedingIdentifier)
49       Обновляет DebugString операцией += с TEXT("|")
52     Обновляет DebugString операцией += с TEXT("#")
53     Обновляет DebugString операцией += с MetaData->Id.ToString()
54     Записывает в bHasPrecedingIdentifier значение true
57   Если (!Widget->GetTag().IsNone())
59     Если (bHasPrecedingIdentifier)
61       Обновляет DebugString операцией += с TEXT("|")
64     Обновляет DebugString операцией += с Widget->GetTag().ToString()
67   Перебор — for (const TSharedRef<FTagMetaData>& MetaData : AllTagMetaData)
69     Если (bHasPrecedingIdentifier)
71       Обновляет DebugString операцией += с TEXT("|")
74     Обновляет DebugString операцией += с MetaData->Tag.ToString()
75     Записывает в bHasPrecedingIdentifier значение true
77   Обновляет DebugString операцией += с TEXT("]")
80 Обновляет DebugString операцией += с TEXT(" : ") + Widget->GetReadableLocation()
82 Возвращает DebugString
```

<a id="sym-936655"></a>

## FSlateWidgetElement::GetAbsolutePosition

Source/Developer/AutomationDriver/Private/SlateWidgetElement.cpp, строка 85 · function

```
FVector2D FSlateWidgetElement::GetAbsolutePosition() const
```

AST · строки 85–88

```
87 Возвращает WidgetPath.Widgets.Last().Geometry.LocalToAbsolute(FVector2D::ZeroVector)
```

<a id="sym-936656"></a>

## FSlateWidgetElement::GetSize

Source/Developer/AutomationDriver/Private/SlateWidgetElement.cpp, строка 90 · function

```
FVector2D FSlateWidgetElement::GetSize() const
```

AST · строки 90–93

```
92 Возвращает WidgetPath.Widgets.Last().Geometry.GetDrawSize()
```

<a id="sym-936657"></a>

## FSlateWidgetElement::GetWindow

Source/Developer/AutomationDriver/Private/SlateWidgetElement.cpp, строка 95 · function

```
TSharedPtr<FGenericWindow> FSlateWidgetElement::GetWindow() const
```

AST · строки 95–104

```
97 Объявляет — const TSharedPtr<SWindow> Window = WidgetPath.GetWindow();
98 Если (!Window.IsValid())
100   Возвращает nullptr
103 Возвращает Window->GetNativeWindow()
```

<a id="sym-936658"></a>

## FSlateWidgetElement::IsVisible

Source/Developer/AutomationDriver/Private/SlateWidgetElement.cpp, строка 106 · function

```
bool FSlateWidgetElement::IsVisible() const
```

AST · строки 106–143

```
108 Объявляет — static FName SWindowType(TEXT("SWindow"));
109 Объявляет — const TSharedRef<SWidget> Widget = WidgetPath.Widgets.Last().Widget;
111 Если (Widget->GetVisibility().IsVisible())
113   Объявляет — FVector2D FakeCursorPosition = GetAbsolutePosition() + (GetSize() / 2);
115   Объявляет — TArray<TSharedRef<SWindow>> Windows;
116   Если (WidgetPath.TopLevelWindow.IsValid())
118     Вызывает Windows.Add(WidgetPath.TopLevelWindow.ToSharedRef())
120   Иначе
120     Если (WidgetPath.Widgets[0].Widget->GetType() == SWindowType)
122       Вызывает Windows.Add(StaticCastSharedRef<SWindow>(WidgetPath.Widgets[0].Widget))
124     Иначе
126       Возвращает false
129   Объявляет — FWidgetPath UnderCursor = FSlateApplication::Get().LocateWindowUnderMouse(FakeCursorPosition, Windows, true);
131   Объявляет — int32 Count = UnderCursor.Widgets.Num();
132   Цикл — for (int32 Index = 0; Index < Count; Index++)
134     Объявляет — TSharedRef<SWidget> FoundWidget = UnderCursor.Widgets[Index].Widget;
135     Если (FoundWidget == Widget)
137       Возвращает true
142 Возвращает false
```

<a id="sym-936659"></a>

## FSlateWidgetElement::IsInteractable

Source/Developer/AutomationDriver/Private/SlateWidgetElement.cpp, строка 145 · function

```
bool FSlateWidgetElement::IsInteractable() const
```

AST · строки 145–182

```
147 Объявляет — static FName SWindowType(TEXT("SWindow"));
148 Объявляет — const TSharedRef<SWidget> Widget = WidgetPath.Widgets.Last().Widget;
150 Если (Widget->IsEnabled() && Widget->GetVisibility().IsHitTestVisible())
152   Объявляет — FVector2D FakeCursorPosition = GetAbsolutePosition() + (GetSize() / 2);
154   Объявляет — TArray<TSharedRef<SWindow>> Windows;
155   Если (WidgetPath.TopLevelWindow.IsValid())
157     Вызывает Windows.Add(WidgetPath.TopLevelWindow.ToSharedRef())
159   Иначе
159     Если (WidgetPath.Widgets[0].Widget->GetType() == SWindowType)
161       Вызывает Windows.Add(StaticCastSharedRef<SWindow>(WidgetPath.Widgets[0].Widget))
163     Иначе
165       Возвращает false
168   Объявляет — FWidgetPath UnderCursor = FSlateApplication::Get().LocateWindowUnderMouse(FakeCursorPosition, Windows, false);
170   Объявляет — int32 Count = UnderCursor.Widgets.Num();
171   Цикл — for (int32 Index = 0; Index < Count; Index++)
173     Объявляет — TSharedRef<SWidget> FoundWidget = UnderCursor.Widgets[Index].Widget;
174     Если (FoundWidget == Widget)
176       Возвращает true
181 Возвращает false
```

<a id="sym-936660"></a>

## FSlateWidgetElement::IsChecked

Source/Developer/AutomationDriver/Private/SlateWidgetElement.cpp, строка 184 · function

```
bool FSlateWidgetElement::IsChecked() const
```

AST · строки 184–223

```
186 Объявляет — static FName SCheckBoxType(TEXT("SCheckBox"));
188 Объявляет — const TSharedRef<SWidget> RootWidget = WidgetPath.Widgets.Last().Widget;
190 Объявляет — TArray<TSharedRef<SWidget>> Stack;
191 Вызывает Stack.Push(RootWidget)
193 Объявляет — bool bFoundCheck = false;
194 Объявляет — bool bResult = false;
196 Цикл с условием — while (Stack.Num() > 0)
198   Объявляет — const TSharedRef<SWidget> Widget = Stack.Pop();
200   Если (Widget->GetType() == SCheckBoxType)
202     Если (bFoundCheck == true)
204       Возвращает false
207     Записывает в bResult значение StaticCastSharedRef<SCheckBox, SWidget>(Widget)->IsChecked()
208     Записывает в bFoundCheck значение true
210   Иначе
212     Объявляет — FChildren* ChildWidgets = Widget->GetChildren();
213     Объявляет — int32 ChildCount = ChildWidgets->Num();
215     Цикл — for (int32 i = 0; i < ChildCount; i++)
217       Вызывает Stack.Push(ChildWidgets->GetChildAt(i))
222 Возвращает bResult
```

<a id="sym-936661"></a>

## FSlateWidgetElement::GetText

Source/Developer/AutomationDriver/Private/SlateWidgetElement.cpp, строка 225 · function

```
FText FSlateWidgetElement::GetText() const
```

AST · строки 225–288

```
227 Объявляет — static FName SRichTextBlockType(TEXT("SRichTextBlock"));
228 Объявляет — static FName STextBlockType(TEXT("STextBlock"));
229 Объявляет — static FName SEditableTextType(TEXT("SEditableText"));
230 Объявляет — static FName SEditableTextBoxType(TEXT("SEditableTextBox"));
231 Объявляет — static FName SMultiLineEditableTextType(TEXT("SMultiLineEditableText"));
232 Объявляет — static FName SMultiLineEditableTextBoxType(TEXT("SMultiLineEditableTextBox"));
234 Объявляет — const TSharedRef<SWidget> RootWidget = WidgetPath.Widgets.Last().Widget;
236 Объявляет — TArray<TSharedRef<SWidget>> Stack;
237 Вызывает Stack.Push(RootWidget)
239 Объявляет — TArray<FText> WidgetsText;
241 Цикл с условием — while(Stack.Num() > 0)
243   Объявляет — const TSharedRef<SWidget> Widget = Stack.Pop();
244   Объявляет — FText WidgetText = FText::GetEmpty();
246   Если (Widget->GetType() == STextBlockType)
248     Записывает в WidgetText значение StaticCastSharedRef<STextBlock, SWidget>(Widget)->GetText()
250   Иначе
250     Если (Widget->GetType() == SEditableTextType)
252       Записывает в WidgetText значение StaticCastSharedRef<SEditableText, SWidget>(Widget)->GetText()
254     Иначе
254       Если (Widget->GetType() == SEditableTextBoxType)
256         Записывает в WidgetText значение StaticCastSharedRef<SEditableTextBox, SWidget>(Widget)->GetText()
258       Иначе
258         Если (Widget->GetType() == SRichTextBlockType)
260           Записывает в WidgetText значение StaticCastSharedRef<SRichTextBlock, SWidget>(Widget)->GetText()
262         Иначе
262           Если (Widget->GetType() == SMultiLineEditableTextType)
264             Записывает в WidgetText значение StaticCastSharedRef<SMultiLineEditableText, SWidget>(Widget)->GetText()
266           Иначе
266             Если (Widget->GetType() == SMultiLineEditableTextBoxType)
268               Записывает в WidgetText значение StaticCastSharedRef<SMultiLineEditableTextBox, SWidget>(Widget)->GetText()
270             Иначе
272               Объявляет — FChildren* ChildWidgets = Widget->GetChildren();
273               Объявляет — int32 ChildCount = ChildWidgets->Num();
275               Цикл — for (int32 i = 0; i < ChildCount; i++)
277                 Вызывает Stack.Push(ChildWidgets->GetChildAt(i))
281   Если (!WidgetText.IsEmpty())
283     Вызывает WidgetsText.Add(WidgetText)
287 Возвращает FText::Join(FText::FromString(LINE_TERMINATOR), WidgetsText)
```

<a id="sym-936662"></a>

## FSlateWidgetElement::CreateLocator

Source/Developer/AutomationDriver/Private/SlateWidgetElement.cpp, строка 290 · function

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> FSlateWidgetElement::CreateLocator() const
```

AST · строки 290–298

```
292 Объявляет — const TSharedRef<SWidget> Widget = WidgetPath.Widgets.Last().Widget;
294 Объявляет — const TSharedRef<FDriverUniqueTagMetaData> UniqueMetaData = MakeShareable(new FDriverUniqueTagMetaData());
295 Вызывает Widget->AddMetadata(UniqueMetaData)
297 Возвращает FSlateWidgetLocatorByUniqueTagFactory::Create(UniqueMetaData)
```

<a id="sym-936663"></a>

## FSlateWidgetElement::CanFocus

Source/Developer/AutomationDriver/Private/SlateWidgetElement.cpp, строка 300 · function

```
bool FSlateWidgetElement::CanFocus() const
```

AST · строки 300–304

```
302 Объявляет — const TSharedRef<SWidget> Widget = WidgetPath.Widgets.Last().Widget;
303 Возвращает Widget->SupportsKeyboardFocus()
```

<a id="sym-936664"></a>

## FSlateWidgetElement::Focus

Source/Developer/AutomationDriver/Private/SlateWidgetElement.cpp, строка 306 · function

```
bool FSlateWidgetElement::Focus() const
```

AST · строки 306–309

```
308 Возвращает FSlateApplication::Get().SetUserFocus(FSlateApplication::Get().GetUserIndexForKeyboard(), WidgetPath, EFocusCause::SetDirectly)
```

<a id="sym-936665"></a>

## FSlateWidgetElement::Focus

Source/Developer/AutomationDriver/Private/SlateWidgetElement.cpp, строка 311 · function

```
bool FSlateWidgetElement::Focus(uint32 UserIndex) const
```

AST · строки 311–314

```
313 Возвращает FSlateApplication::Get().SetUserFocus(UserIndex, WidgetPath, EFocusCause::SetDirectly)
```

<a id="sym-936666"></a>

## FSlateWidgetElement::IsFocused

Source/Developer/AutomationDriver/Private/SlateWidgetElement.cpp, строка 316 · function

```
bool FSlateWidgetElement::IsFocused() const
```

AST · строки 316–320

```
318 Объявляет — const TSharedRef<SWidget> Widget = WidgetPath.Widgets.Last().Widget;
319 Возвращает FSlateApplication::Get().GetUserFocusedWidget(FSlateApplication::Get().GetUserIndexForKeyboard()) == Widget
```

<a id="sym-936667"></a>

## FSlateWidgetElement::IsFocused

Source/Developer/AutomationDriver/Private/SlateWidgetElement.cpp, строка 322 · function

```
bool FSlateWidgetElement::IsFocused(uint32 UserIndex) const
```

AST · строки 322–326

```
324 Объявляет — const TSharedRef<SWidget> Widget = WidgetPath.Widgets.Last().Widget;
325 Возвращает FSlateApplication::Get().GetUserFocusedWidget(UserIndex) == Widget
```

<a id="sym-936668"></a>

## FSlateWidgetElement::HasFocusedDescendants

Source/Developer/AutomationDriver/Private/SlateWidgetElement.cpp, строка 328 · function

```
bool FSlateWidgetElement::HasFocusedDescendants() const
```

AST · строки 328–332

```
330 Объявляет — const TSharedRef<SWidget> Widget = WidgetPath.Widgets.Last().Widget;
331 Возвращает FSlateApplication::Get().HasFocusedDescendants(Widget)
```

<a id="sym-936669"></a>

## FSlateWidgetElement::HasFocusedDescendants

Source/Developer/AutomationDriver/Private/SlateWidgetElement.cpp, строка 334 · function

```
bool FSlateWidgetElement::HasFocusedDescendants(uint32 UserIndex) const
```

AST · строки 334–338

```
336 Объявляет — const TSharedRef<SWidget> Widget = WidgetPath.Widgets.Last().Widget;
337 Возвращает FSlateApplication::Get().HasUserFocusedDescendants(Widget, UserIndex)
```

<a id="sym-936670"></a>

## FSlateWidgetElement::IsHovered

Source/Developer/AutomationDriver/Private/SlateWidgetElement.cpp, строка 340 · function

```
bool FSlateWidgetElement::IsHovered() const
```

AST · строки 340–344

```
342 Объявляет — const TSharedRef<SWidget> Widget = WidgetPath.Widgets.Last().Widget;
343 Возвращает Widget->IsHovered()
```

<a id="sym-936671"></a>

## FSlateWidgetElement::HasScrollableDescendants

Source/Developer/AutomationDriver/Private/SlateWidgetElement.cpp, строка 346 · function

```
TSharedPtr<SScrollBar> FSlateWidgetElement::HasScrollableDescendants(const FWidgetPath & WidgetPath,int32 & ErrorCode)
```

AST · строки 346–350

```
348 Объявляет — TArray<TSharedRef<SWidget>> IgnoreWidgets;
349 Возвращает HasScrollableDescendants(WidgetPath, IgnoreWidgets, ErrorCode)
```

<a id="sym-936672"></a>

## FSlateWidgetElement::HasScrollableDescendants

Source/Developer/AutomationDriver/Private/SlateWidgetElement.cpp, строка 352 · function

```
TSharedPtr<SScrollBar> FSlateWidgetElement::HasScrollableDescendants(const FWidgetPath & WidgetPath,const TArray<TSharedRef<SWidget>> & IgnoreWidgets,int32 & ErrorCode)
```

AST · строки 352–405

```
354 Объявляет — static FName SScrollBarType(TEXT("SScrollBar"));
356 Объявляет — TArray<TSharedRef<SWidget>> Stack;
357 Вызывает Stack.Push(WidgetPath.Widgets.Last().Widget)
359 Объявляет — TSharedPtr<SScrollBar> ScrollBar;
361 Цикл с условием — while (Stack.Num() > 0)
363   Объявляет — const TSharedRef<SWidget> Widget = Stack.Pop();
365   Если (Widget->GetType() == SScrollBarType)
367     Объявляет — TSharedPtr<SScrollBar> FoundScrollBar = StaticCastSharedRef<SScrollBar, SWidget>(Widget);
369     Если (FoundScrollBar->IsNeeded())
371       Если (ScrollBar.IsValid() && ScrollBar != FoundScrollBar)
373         Записывает в ErrorCode значение 2
374         Возвращает nullptr
377       Записывает в ScrollBar значение FoundScrollBar
380   Иначе
382     Объявляет — FChildren* ChildWidgets = Widget->GetChildren();
383     Объявляет — int32 ChildCount = ChildWidgets->Num();
385     Цикл — for (int32 i = 0; i < ChildCount; i++)
387       Объявляет — const TSharedRef<SWidget> ChildWidget = ChildWidgets->GetChildAt(i);
389       Если (!IgnoreWidgets.Contains(ChildWidget))
391         Вызывает Stack.Push(ChildWidget)
397 Если (!ScrollBar.IsValid())
399   Записывает в ErrorCode значение 1
400   Возвращает nullptr
403 Записывает в ErrorCode значение 0
404 Возвращает ScrollBar
```

<a id="sym-936673"></a>

## FSlateWidgetElement::IsScrollable

Source/Developer/AutomationDriver/Private/SlateWidgetElement.cpp, строка 407 · function

```
bool FSlateWidgetElement::IsScrollable() const
```

AST · строки 407–411

```
409 Объявляет — EOrientation ScrollOrientation;
410 Возвращает IsScrollable(ScrollOrientation)
```

<a id="sym-936674"></a>

## FSlateWidgetElement::IsScrollable

Source/Developer/AutomationDriver/Private/SlateWidgetElement.cpp, строка 413 · function

```
bool FSlateWidgetElement::IsScrollable(EOrientation & OutScrollOrientation) const
```

AST · строки 413–424

```
415 Объявляет — int32 ErrorCode;
416 Объявляет — const TSharedPtr<SScrollBar> ScrollBar = HasScrollableDescendants(WidgetPath, ErrorCode);
418 Если (ScrollBar.IsValid())
420   Записывает в OutScrollOrientation значение ScrollBar->GetOrientation()
423 Возвращает ScrollBar.IsValid()
```

<a id="sym-936675"></a>

## FSlateWidgetElement::IsScrolledToBeginning

Source/Developer/AutomationDriver/Private/SlateWidgetElement.cpp, строка 426 · function

```
bool FSlateWidgetElement::IsScrolledToBeginning() const
```

AST · строки 426–437

```
428 Объявляет — int32 ErrorCode;
429 Объявляет — const TSharedPtr<SScrollBar> ScrollBar = HasScrollableDescendants(WidgetPath, ErrorCode);
431 Если (!ScrollBar.IsValid())
433   Возвращает true
436 Возвращает ScrollBar->DistanceFromTop() < KINDA_SMALL_NUMBER
```

<a id="sym-936676"></a>

## FSlateWidgetElement::IsScrolledToEnd

Source/Developer/AutomationDriver/Private/SlateWidgetElement.cpp, строка 439 · function

```
bool FSlateWidgetElement::IsScrolledToEnd() const
```

AST · строки 439–450

```
441 Объявляет — int32 ErrorCode;
442 Объявляет — const TSharedPtr<SScrollBar> ScrollBar = HasScrollableDescendants(WidgetPath, ErrorCode);
444 Если (!ScrollBar.IsValid())
446   Возвращает true
449 Возвращает ScrollBar->DistanceFromBottom() < KINDA_SMALL_NUMBER
```

<a id="sym-936677"></a>

## FSlateWidgetElement::GetScrollableParent

Source/Developer/AutomationDriver/Private/SlateWidgetElement.cpp, строка 452 · function

```
TSharedPtr<IApplicationElement> FSlateWidgetElement::GetScrollableParent() const
```

AST · строки 452–489

```
454 Объявляет — FWidgetPath ParentWidgetPath = WidgetPath;
455 Вызывает ParentWidgetPath.Widgets.Remove(ParentWidgetPath.Widgets.Num() - 1)
457 Объявляет — TArray<TSharedRef<SWidget>> IgnoreWidgets;
458 Вызывает IgnoreWidgets.Add(WidgetPath.Widgets.Last().Widget)
460 Объявляет — bool bFoundScrollableParent = false;
461 Цикл — for (int Index = WidgetPath.Widgets.Num() - 2; Index >= 0; Index--)
463   Объявляет — const TSharedRef<SWidget> ParentWidget = WidgetPath.Widgets[Index].Widget;
465   Объявляет — int32 ErrorCode;
466   Объявляет — const TSharedPtr<SScrollBar> ScrollBar = HasScrollableDescendants(ParentWidgetPath, IgnoreWidgets, ErrorCode);
468   Если (ScrollBar.IsValid())
470     Записывает в bFoundScrollableParent значение true
471     Выходит из ближайшего цикла или switch — break;
473   Иначе
473     Если (ErrorCode == 2)
475       Записывает в bFoundScrollableParent значение false
476       Выходит из ближайшего цикла или switch — break;
479   Вызывает IgnoreWidgets.Add(ParentWidget)
480   Вызывает ParentWidgetPath.Widgets.Remove(ParentWidgetPath.Widgets.Num() - 1)
483 Если (bFoundScrollableParent)
485   Возвращает FSlateWidgetElementFactory::Create(ParentWidgetPath)
488 Возвращает nullptr
```

<a id="sym-936678"></a>

## FSlateWidgetElement::GetRawElement

Source/Developer/AutomationDriver/Private/SlateWidgetElement.cpp, строка 491 · function

```
void * FSlateWidgetElement::GetRawElement() const
```

AST · строки 491–499

```
493 Если (!WidgetPath.IsValid())
495   Возвращает nullptr
498 Возвращает (void*)(&WidgetPath)
```

<a id="sym-936679"></a>

## FSlateWidgetElement::FSlateWidgetElement

Source/Developer/AutomationDriver/Private/SlateWidgetElement.cpp, строка 503 · function

```
FSlateWidgetElement::FSlateWidgetElement(const FWidgetPath & InWidgetPath)
```

AST · строки 503–506

```
505 Инициализирует — : WidgetPath(InWidgetPath)
506 Пустое тело функции.
```

<a id="sym-936680"></a>

## FSlateWidgetElementFactory::Create

Source/Developer/AutomationDriver/Private/SlateWidgetElement.cpp, строка 515 · function

```
TSharedRef<IApplicationElement> FSlateWidgetElementFactory::Create(const FWidgetPath & WidgetPath)
```

AST · строки 515–519

```
518 Возвращает MakeShareable(new FSlateWidgetElement(WidgetPath))
```

<a id="sym-936681"></a>

## FSlateWidgetElementFactory::Create

Source/Developer/AutomationDriver/Private/SlateWidgetElement.h, строка 13 · prototype

```
TSharedRef<IApplicationElement> FSlateWidgetElementFactory::Create(const FWidgetPath & WidgetPath)
```

[Разбор связанной реализации](symbols-0937.md#sym-936680)

<a id="sym-936682"></a>

## FStepExecutor::~FStepExecutor

Source/Developer/AutomationDriver/Private/StepExecutor.cpp, строка 21 · function

```
FStepExecutor::~FStepExecutor()
```

AST · строки 21–31

```
23 Если (Promise.IsValid())
25   Вызывает Promise->SetValue(false)
29 Объявляет — FScopeLock StateLock(&StepsCS);
30 Вызывает Steps.Empty()
```

<a id="sym-936683"></a>

## FStepExecutor::Add

Source/Developer/AutomationDriver/Private/StepExecutor.cpp, строка 33 · function

```
void FStepExecutor::Add(const TSharedRef<FExecuteStepDelegate> & Step)
```

AST · строки 33–38

```
35 Вызывает check(!Promise.IsValid())
36 Объявляет — FScopeLock StateLock(&StepsCS);
37 Вызывает Steps.Add(Step)
```

<a id="sym-936684"></a>

## FStepExecutor::Add

Source/Developer/AutomationDriver/Private/StepExecutor.cpp, строка 40 · function

```
void FStepExecutor::Add(const TFunction<FStepResult (const FTimespan &)> & StepFunction)
```

AST · строки 40–46

```
42 Вызывает check(StepFunction)
43 Объявляет — TSharedRef<FExecuteStepDelegate> Step = MakeShared<FExecuteStepDelegate>( FExecuteStepDelegate::CreateLambda(StepFunction));
45 Вызывает Add(Step)
```

<a id="sym-936685"></a>

## FStepExecutor::InsertNext

Source/Developer/AutomationDriver/Private/StepExecutor.cpp, строка 48 · function

```
void FStepExecutor::InsertNext(const TSharedRef<FExecuteStepDelegate> & Step)
```

AST · строки 48–53

```
50 Вызывает check(Promise.IsValid())
51 Объявляет — FScopeLock StateLock(&StepsCS);
52 Вызывает Steps.Insert(Step, CurrentStepIndex + 1)
```

<a id="sym-936686"></a>

## FStepExecutor::InsertNext

Source/Developer/AutomationDriver/Private/StepExecutor.cpp, строка 55 · function

```
void FStepExecutor::InsertNext(const TFunction<FStepResult (const FTimespan &)> & StepFunction)
```

AST · строки 55–61

```
57 Вызывает check(StepFunction)
58 Объявляет — TSharedRef<FExecuteStepDelegate> Step = MakeShared<FExecuteStepDelegate>( FExecuteStepDelegate::CreateLambda(StepFunction));
60 Вызывает InsertNext(Step)
```

<a id="sym-936687"></a>

## FStepExecutor::Execute

Source/Developer/AutomationDriver/Private/StepExecutor.cpp, строка 63 · function

```
TAsyncResult<bool> FStepExecutor::Execute()
```

AST · строки 63–86

```
65 Вызывает check(!Promise.IsValid())
66 Записывает в CurrentStepIndex значение 0
69 Объявляет — TWeakPtr<FStepExecutor, ESPMode::ThreadSafe> LocalWeakThis(SharedThis(this));
70 Вызывает AsyncTask( ENamedThreads::GameThread, [LocalWeakThis]() { TSharedPtr<FStepExecutor, ESPMode::ThreadSafe> Executor = LocalWeakThis.Pin(); if (Executor.IsValid()) { const int32 StepIndex = 0; FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateThreadSafeSP(Executor.ToSharedRef(), &FStepExecutor::ExecuteStep, StepIndex), 0); } } )
84 Записывает в Promise значение MakeShareable(new TPromise<bool>())
85 Возвращает TAsyncResult<bool>(Promise->GetFuture(), nullptr, nullptr)
```

<a id="sym-936688"></a>

## FStepExecutor::Execute::__anoncd2f975c0102

Source/Developer/AutomationDriver/Private/StepExecutor.cpp, строка 73 · function

```
FStepExecutor::Execute::__anoncd2f975c0102()
```

Лямбда AST · строки 73–81

```
72 Захват лямбды — [LocalWeakThis]
74 Объявляет — TSharedPtr<FStepExecutor, ESPMode::ThreadSafe> Executor = LocalWeakThis.Pin();
76 Если (Executor.IsValid())
78   Объявляет — const int32 StepIndex = 0;
79   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateThreadSafeSP(Executor.ToSharedRef(), &FStepExecutor::ExecuteStep, StepIndex), 0)
```

<a id="sym-936689"></a>

## FStepExecutor::IsExecuting

Source/Developer/AutomationDriver/Private/StepExecutor.cpp, строка 88 · function

```
bool FStepExecutor::IsExecuting() const
```

Возвращает результат Promise.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает Promise.IsValid()
```

<a id="sym-936690"></a>

## FStepExecutor::OnCompleted

Source/Developer/AutomationDriver/Private/StepExecutor.cpp, строка 93 · function

```
void FStepExecutor::OnCompleted(TFunction<void ()> Callback)
```

AST · строки 93–96

```
95 Записывает в OnCompletedCallback значение MoveTemp(Callback)
```

<a id="sym-936691"></a>

## FStepExecutor::FStepExecutor

Source/Developer/AutomationDriver/Private/StepExecutor.cpp, строка 100 · function

```
FStepExecutor::FStepExecutor(const TSharedRef<FDriverConfiguration,ESPMode::ThreadSafe> & InConfiguration,const TSharedRef<FAutomatedApplication,ESPMode::ThreadSafe> & InApplication)
```

AST · строки 100–110

```
103 Инициализирует — : Configuration(InConfiguration) , Application(InApplication) , Steps() , CurrentStepIndex(0) , Promise() , StepTotalProcessTime(FTimespan::Zero()) , LastDelay(0)
110 Пустое тело функции.
```

<a id="sym-936692"></a>

## FStepExecutor::ExecuteStep

Source/Developer/AutomationDriver/Private/StepExecutor.cpp, строка 112 · function

```
bool FStepExecutor::ExecuteStep(float Delta,int32 StepIndex)
```

AST · строки 112–174

```
114 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FStepExecutor_ExecuteStep)
116 Вызывает check(IsInGameThread())
118 Объявляет — FStepResult Result = FStepResult(FStepResult::EState::FAILED, 0);
120 Объявляет — FScopeLock StateLock(&StepsCS);
122 Если (0 == StepIndex)
124   Вызывает Application->SetOverrideRealCursorCoordinates(true)
129 Если ((StepIndex > 0 && !Steps.IsValidIndex(StepIndex)) || !Application->IsHandlingMessages())
131   Вызывает Application->SetOverrideRealCursorCoordinates(false)
132   Вызывает Promise->SetValue(true)
133   Вызывает Promise.Reset()
134   Записывает в StepTotalProcessTime значение FTimespan::Zero()
135   Если (OnCompletedCallback)
135     Вызывает OnCompletedCallback()
136   Возвращает false
139 Вызывает check(Steps.IsValidIndex(StepIndex))
141 Записывает в Result значение Steps[StepIndex]->Execute(StepTotalProcessTime)
144 Если (Result.State == FStepResult::EState::FAILED)
146   Вызывает Application->SetOverrideRealCursorCoordinates(false)
147   Вызывает Promise->SetValue(false)
148   Вызывает Promise.Reset()
149   Записывает в StepTotalProcessTime значение FTimespan::Zero()
150   Если (OnCompletedCallback)
150     Вызывает OnCompletedCallback()
151   Возвращает false
154 Если (Result.State == FStepResult::EState::DONE)
156   Записывает в StepTotalProcessTime значение FTimespan::Zero()
157   Операция — ++StepIndex
160 Записывает в CurrentStepIndex значение StepIndex
161 Объявляет — float Milliseconds = (float)(Result.NextWait.GetTicks()) / ETimespan::TicksPerMillisecond;
162 Объявляет — float Delay = FMath::Max(SMALL_NUMBER, (Milliseconds / 1000) * Configuration->ExecutionSpeedMultiplier);
164 Если (LastDelay < KINDA_SMALL_NUMBER)
166   Обновляет StepTotalProcessTime операцией += с FTimespan::FromSeconds(Delta)
169 Обновляет StepTotalProcessTime операцией += с FTimespan::FromSeconds(Delay)
170 Записывает в LastDelay значение Delay
171 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateThreadSafeSP(this, &FStepExecutor::ExecuteStep, StepIndex), Delay)
173 Возвращает false
```

<a id="sym-936693"></a>

## FStepExecutorFactory::Create

Source/Developer/AutomationDriver/Private/StepExecutor.cpp, строка 193 · function

```
TSharedRef<IStepExecutor,ESPMode::ThreadSafe> FStepExecutorFactory::Create(const TSharedRef<FDriverConfiguration,ESPMode::ThreadSafe> & Configuration,const TSharedRef<FAutomatedApplication,ESPMode::ThreadSafe> & Application)
```

AST · строки 193–198

```
197 Возвращает MakeShareable(new FStepExecutor(Configuration, Application))
```

<a id="sym-936694"></a>

## FStepExecutorFactory::Create

Source/Developer/AutomationDriver/Private/StepExecutor.h, строка 14 · prototype

```
TSharedRef<IStepExecutor,ESPMode::ThreadSafe> FStepExecutorFactory::Create(const TSharedRef<FDriverConfiguration,ESPMode::ThreadSafe> & Configuration,const TSharedRef<FAutomatedApplication,ESPMode::ThreadSafe> & Application)
```

[Разбор связанной реализации](symbols-0937.md#sym-936693)

<a id="sym-936695"></a>

## FDriverWaitResponse::Passed

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 8 · function

```
FDriverWaitResponse FDriverWaitResponse::Passed()
```

AST · строки 8–11

```
10 Возвращает FDriverWaitResponse(FDriverWaitResponse::EState::PASSED, FTimespan::Zero())
```

<a id="sym-936696"></a>

## FDriverWaitResponse::Wait

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 13 · function

```
FDriverWaitResponse FDriverWaitResponse::Wait()
```

AST · строки 13–16

```
15 Возвращает FDriverWaitResponse(FDriverWaitResponse::EState::WAIT, FTimespan::FromSeconds(0.5))
```

<a id="sym-936697"></a>

## FDriverWaitResponse::Wait

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 18 · function

```
FDriverWaitResponse FDriverWaitResponse::Wait(FTimespan Timespan)
```

AST · строки 18–21

```
20 Возвращает FDriverWaitResponse(FDriverWaitResponse::EState::WAIT, MoveTemp(Timespan))
```

<a id="sym-936698"></a>

## FDriverWaitResponse::Failed

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 23 · function

```
FDriverWaitResponse FDriverWaitResponse::Failed()
```

AST · строки 23–26

```
25 Возвращает FDriverWaitResponse(FDriverWaitResponse::EState::FAILED, FTimespan::Zero())
```

<a id="sym-936699"></a>

## FDriverWaitResponse::FDriverWaitResponse

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 28 · function

```
FDriverWaitResponse::FDriverWaitResponse(EState InState,FTimespan InNextWait)
```

AST · строки 28–31

```
29 Инициализирует — : NextWait(MoveTemp(InNextWait)) , State(InState)
31 Пустое тело функции.
```

<a id="sym-936700"></a>

## FWaitTimeout::FWaitTimeout

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 33 · function

```
FWaitTimeout::FWaitTimeout(FTimespan InTimespan)
```

AST · строки 33–35

```
34 Инициализирует — : Timespan(MoveTemp(InTimespan))
35 Пустое тело функции.
```

<a id="sym-936701"></a>

## FWaitTimeout::InMilliseconds

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 37 · function

```
FWaitTimeout FWaitTimeout::InMilliseconds(double Value)
```

AST · строки 37–40

```
39 Возвращает FWaitTimeout(FTimespan::FromMilliseconds(Value))
```

<a id="sym-936702"></a>

## FWaitTimeout::InSeconds

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 42 · function

```
FWaitTimeout FWaitTimeout::InSeconds(double Value)
```

AST · строки 42–45

```
44 Возвращает FWaitTimeout(FTimespan::FromSeconds(Value))
```

<a id="sym-936703"></a>

## FWaitTimeout::InMinutes

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 47 · function

```
FWaitTimeout FWaitTimeout::InMinutes(double Value)
```

AST · строки 47–50

```
49 Возвращает FWaitTimeout(FTimespan::FromMinutes(Value))
```

<a id="sym-936704"></a>

## FWaitTimeout::InHours

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 52 · function

```
FWaitTimeout FWaitTimeout::InHours(double Value)
```

AST · строки 52–55

```
54 Возвращает FWaitTimeout(FTimespan::FromHours(Value))
```

<a id="sym-936705"></a>

## FWaitInterval::FWaitInterval

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 57 · function

```
FWaitInterval::FWaitInterval(FTimespan InTimespan)
```

AST · строки 57–59

```
58 Инициализирует — : Timespan(MoveTemp(InTimespan))
59 Пустое тело функции.
```

<a id="sym-936706"></a>

## FWaitInterval::InMilliseconds

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 61 · function

```
FWaitInterval FWaitInterval::InMilliseconds(double Value)
```

AST · строки 61–64

```
63 Возвращает FWaitInterval(FTimespan::FromMilliseconds(Value))
```

<a id="sym-936707"></a>

## FWaitInterval::InSeconds

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 66 · function

```
FWaitInterval FWaitInterval::InSeconds(double Value)
```

AST · строки 66–69

```
68 Возвращает FWaitInterval(FTimespan::FromSeconds(Value))
```

<a id="sym-936708"></a>

## FWaitInterval::InMinutes

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 71 · function

```
FWaitInterval FWaitInterval::InMinutes(double Value)
```

AST · строки 71–74

```
73 Возвращает FWaitInterval(FTimespan::FromMinutes(Value))
```

<a id="sym-936709"></a>

## FWaitInterval::InHours

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 76 · function

```
FWaitInterval FWaitInterval::InHours(double Value)
```

AST · строки 76–79

```
78 Возвращает FWaitInterval(FTimespan::FromHours(Value))
```

<a id="sym-936710"></a>

## Until::ElementExists

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 81 · function

```
FDriverWaitDelegate Until::ElementExists(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FWaitTimeout Timeout)
```

AST · строки 81–84

```
83 Возвращает Until::ElementExists(ElementLocator, FWaitInterval::InSeconds(1.0), Timeout)
```

<a id="sym-936711"></a>

## Until::ElementExists

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 86 · function

```
FDriverWaitDelegate Until::ElementExists(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FWaitInterval Interval,FWaitTimeout Timeout)
```

AST · строки 86–106

```
88 Возвращает Until::Lambda([ElementLocator, Interval, Timeout](const FTimespan& TotalWaitTime){ check(IsInGameThread()); TArray<TSharedRef<IApplicationElement>> Elements; ElementLocator->Locate(Elements); if (Elements.Num() == 0) { if (TotalWaitTime > Timeout.Timespan) { return FDriverWaitResponse::Failed(); } return FDriverWaitResponse::Wait(Interval.Timespan); } return FDriverWaitResponse::Passed(); })
```

<a id="sym-936712"></a>

## Until::ElementExists::__anona0191b920102

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 88 · function

```
Until::ElementExists::__anona0191b920102(const FTimespan& TotalWaitTime)
```

Лямбда AST · строки 88–105

```
88 Захват лямбды — [ElementLocator, Interval, Timeout]
89 Вызывает check(IsInGameThread())
91 Объявляет — TArray<TSharedRef<IApplicationElement>> Elements;
92 Вызывает ElementLocator->Locate(Elements)
94 Если (Elements.Num() == 0)
96   Если (TotalWaitTime > Timeout.Timespan)
98     Возвращает FDriverWaitResponse::Failed()
101   Возвращает FDriverWaitResponse::Wait(Interval.Timespan)
104 Возвращает FDriverWaitResponse::Passed()
```

<a id="sym-936713"></a>

## Until::ElementIsVisible

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 108 · function

```
FDriverWaitDelegate Until::ElementIsVisible(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FWaitTimeout Timeout)
```

AST · строки 108–111

```
110 Возвращает Until::ElementIsVisible(ElementLocator, FWaitInterval::InSeconds(1.0), Timeout)
```

<a id="sym-936714"></a>

## Until::ElementIsVisible

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 113 · function

```
FDriverWaitDelegate Until::ElementIsVisible(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FWaitInterval Interval,FWaitTimeout Timeout)
```

AST · строки 113–146

```
115 Возвращает Until::Lambda([ElementLocator, Interval, Timeout](const FTimespan& TotalWaitTime) { check(IsInGameThread()); TArray<TSharedRef<IApplicationElement>> Elements; ElementLocator->Locate(Elements); if (Elements.Num() == 0) { if (TotalWaitTime > Timeout.Timespan) { return FDriverWaitResponse::Failed(); } return FDriverWaitResponse::Wait(Interval.Timespan); } for (TSharedRef<IApplicationElement> Element : Elements) { if (!Element->IsVisible()) { if (TotalWaitTime > Timeout.Timespan) { return FDriverWaitResponse::Failed(); } return FDriverWaitResponse::Wait(Interval.Timespan); } } return FDriverWaitResponse::Passed(); })
```

<a id="sym-936715"></a>

## Until::ElementIsVisible::__anona0191b920202

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 115 · function

```
Until::ElementIsVisible::__anona0191b920202(const FTimespan& TotalWaitTime)
```

Лямбда AST · строки 115–145

```
115 Захват лямбды — [ElementLocator, Interval, Timeout]
116 Вызывает check(IsInGameThread())
118 Объявляет — TArray<TSharedRef<IApplicationElement>> Elements;
119 Вызывает ElementLocator->Locate(Elements)
121 Если (Elements.Num() == 0)
123   Если (TotalWaitTime > Timeout.Timespan)
125     Возвращает FDriverWaitResponse::Failed()
128   Возвращает FDriverWaitResponse::Wait(Interval.Timespan)
131 Перебор — for (TSharedRef<IApplicationElement> Element : Elements)
133   Если (!Element->IsVisible())
135     Если (TotalWaitTime > Timeout.Timespan)
137       Возвращает FDriverWaitResponse::Failed()
140     Возвращает FDriverWaitResponse::Wait(Interval.Timespan)
144 Возвращает FDriverWaitResponse::Passed()
```

<a id="sym-936716"></a>

## Until::ElementIsHidden

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 148 · function

```
FDriverWaitDelegate Until::ElementIsHidden(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FWaitTimeout Timeout)
```

AST · строки 148–151

```
150 Возвращает Until::ElementIsHidden(ElementLocator, FWaitInterval::InSeconds(1.0), Timeout)
```

<a id="sym-936717"></a>

## Until::ElementIsHidden

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 153 · function

```
FDriverWaitDelegate Until::ElementIsHidden(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FWaitInterval Interval,FWaitTimeout Timeout)
```

AST · строки 153–186

```
155 Возвращает Until::Lambda([ElementLocator, Interval, Timeout](const FTimespan& TotalWaitTime) { check(IsInGameThread()); TArray<TSharedRef<IApplicationElement>> Elements; ElementLocator->Locate(Elements); if (Elements.Num() == 0) { if (TotalWaitTime > Timeout.Timespan) { return FDriverWaitResponse::Failed(); } return FDriverWaitResponse::Wait(Interval.Timespan); } for (TSharedRef<IApplicationElement> Element : Elements) { if (Element->IsVisible()) { if (TotalWaitTime > Timeout.Timespan) { return FDriverWaitResponse::Failed(); } return FDriverWaitResponse::Wait(Interval.Timespan); } } return FDriverWaitResponse::Passed(); })
```

<a id="sym-936718"></a>

## Until::ElementIsHidden::__anona0191b920302

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 155 · function

```
Until::ElementIsHidden::__anona0191b920302(const FTimespan& TotalWaitTime)
```

Лямбда AST · строки 155–185

```
155 Захват лямбды — [ElementLocator, Interval, Timeout]
156 Вызывает check(IsInGameThread())
158 Объявляет — TArray<TSharedRef<IApplicationElement>> Elements;
159 Вызывает ElementLocator->Locate(Elements)
161 Если (Elements.Num() == 0)
163   Если (TotalWaitTime > Timeout.Timespan)
165     Возвращает FDriverWaitResponse::Failed()
168   Возвращает FDriverWaitResponse::Wait(Interval.Timespan)
171 Перебор — for (TSharedRef<IApplicationElement> Element : Elements)
173   Если (Element->IsVisible())
175     Если (TotalWaitTime > Timeout.Timespan)
177       Возвращает FDriverWaitResponse::Failed()
180     Возвращает FDriverWaitResponse::Wait(Interval.Timespan)
184 Возвращает FDriverWaitResponse::Passed()
```

<a id="sym-936719"></a>

## Until::ElementIsInteractable

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 188 · function

```
FDriverWaitDelegate Until::ElementIsInteractable(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FWaitTimeout Timeout)
```

AST · строки 188–191

```
190 Возвращает Until::ElementIsInteractable(ElementLocator, FWaitInterval::InSeconds(1.0), Timeout)
```

<a id="sym-936720"></a>

## Until::ElementIsInteractable

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 193 · function

```
FDriverWaitDelegate Until::ElementIsInteractable(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FWaitInterval Interval,FWaitTimeout Timeout)
```

AST · строки 193–226

```
195 Возвращает Until::Lambda([ElementLocator, Interval, Timeout](const FTimespan& TotalWaitTime) { check(IsInGameThread()); TArray<TSharedRef<IApplicationElement>> Elements; ElementLocator->Locate(Elements); if (Elements.Num() == 0) { if (TotalWaitTime > Timeout.Timespan) { return FDriverWaitResponse::Failed(); } return FDriverWaitResponse::Wait(Interval.Timespan); } for (TSharedRef<IApplicationElement> Element : Elements) { if (!Element->IsVisible() || !Element->IsInteractable()) { if (TotalWaitTime > Timeout.Timespan) { return FDriverWaitResponse::Failed(); } return FDriverWaitResponse::Wait(Interval.Timespan); } } return FDriverWaitResponse::Passed(); })
```

<a id="sym-936721"></a>

## Until::ElementIsInteractable::__anona0191b920402

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 195 · function

```
Until::ElementIsInteractable::__anona0191b920402(const FTimespan& TotalWaitTime)
```

Лямбда AST · строки 195–225

```
195 Захват лямбды — [ElementLocator, Interval, Timeout]
196 Вызывает check(IsInGameThread())
198 Объявляет — TArray<TSharedRef<IApplicationElement>> Elements;
199 Вызывает ElementLocator->Locate(Elements)
201 Если (Elements.Num() == 0)
203   Если (TotalWaitTime > Timeout.Timespan)
205     Возвращает FDriverWaitResponse::Failed()
208   Возвращает FDriverWaitResponse::Wait(Interval.Timespan)
211 Перебор — for (TSharedRef<IApplicationElement> Element : Elements)
213   Если (!Element->IsVisible() || !Element->IsInteractable())
215     Если (TotalWaitTime > Timeout.Timespan)
217       Возвращает FDriverWaitResponse::Failed()
220     Возвращает FDriverWaitResponse::Wait(Interval.Timespan)
224 Возвращает FDriverWaitResponse::Passed()
```

<a id="sym-936722"></a>

## Until::ElementIsScrolledToBeginning

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 228 · function

```
FDriverWaitDelegate Until::ElementIsScrolledToBeginning(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FWaitTimeout Timeout)
```

AST · строки 228–231

```
230 Возвращает Until::ElementIsScrolledToBeginning(ElementLocator, FWaitInterval::InSeconds(1.0), Timeout)
```

<a id="sym-936723"></a>

## Until::ElementIsScrolledToBeginning

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 233 · function

```
FDriverWaitDelegate Until::ElementIsScrolledToBeginning(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FWaitInterval Interval,FWaitTimeout Timeout)
```

AST · строки 233–266

```
235 Возвращает Until::Lambda([ElementLocator, Interval, Timeout](const FTimespan& TotalWaitTime) { check(IsInGameThread()); TArray<TSharedRef<IApplicationElement>> Elements; ElementLocator->Locate(Elements); if (Elements.Num() == 0) { if (TotalWaitTime > Timeout.Timespan) { return FDriverWaitResponse::Failed(); } return FDriverWaitResponse::Wait(Interval.Timespan); } for (TSharedRef<IApplicationElement> Element : Elements) { if (!Element->IsScrolledToBeginning()) { if (TotalWaitTime > Timeout.Timespan) { return FDriverWaitResponse::Failed(); } return FDriverWaitResponse::Wait(Interval.Timespan); } } return FDriverWaitResponse::Passed(); })
```

<a id="sym-936724"></a>

## Until::ElementIsScrolledToBeginning::__anona0191b920502

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 235 · function

```
Until::ElementIsScrolledToBeginning::__anona0191b920502(const FTimespan& TotalWaitTime)
```

Лямбда AST · строки 235–265

```
235 Захват лямбды — [ElementLocator, Interval, Timeout]
236 Вызывает check(IsInGameThread())
238 Объявляет — TArray<TSharedRef<IApplicationElement>> Elements;
239 Вызывает ElementLocator->Locate(Elements)
241 Если (Elements.Num() == 0)
243   Если (TotalWaitTime > Timeout.Timespan)
245     Возвращает FDriverWaitResponse::Failed()
248   Возвращает FDriverWaitResponse::Wait(Interval.Timespan)
251 Перебор — for (TSharedRef<IApplicationElement> Element : Elements)
253   Если (!Element->IsScrolledToBeginning())
255     Если (TotalWaitTime > Timeout.Timespan)
257       Возвращает FDriverWaitResponse::Failed()
260     Возвращает FDriverWaitResponse::Wait(Interval.Timespan)
264 Возвращает FDriverWaitResponse::Passed()
```

<a id="sym-936725"></a>

## Until::ElementIsScrolledToEnd

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 268 · function

```
FDriverWaitDelegate Until::ElementIsScrolledToEnd(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FWaitTimeout Timeout)
```

AST · строки 268–271

```
270 Возвращает Until::ElementIsScrolledToEnd(ElementLocator, FWaitInterval::InSeconds(1.0), Timeout)
```

<a id="sym-936726"></a>

## Until::ElementIsScrolledToEnd

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 273 · function

```
FDriverWaitDelegate Until::ElementIsScrolledToEnd(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FWaitInterval Interval,FWaitTimeout Timeout)
```

AST · строки 273–306

```
275 Возвращает Until::Lambda([ElementLocator, Interval, Timeout](const FTimespan& TotalWaitTime) { check(IsInGameThread()); TArray<TSharedRef<IApplicationElement>> Elements; ElementLocator->Locate(Elements); if (Elements.Num() == 0) { if (TotalWaitTime > Timeout.Timespan) { return FDriverWaitResponse::Failed(); } return FDriverWaitResponse::Wait(Interval.Timespan); } for (TSharedRef<IApplicationElement> Element : Elements) { if (!Element->IsScrolledToEnd()) { if (TotalWaitTime > Timeout.Timespan) { return FDriverWaitResponse::Failed(); } return FDriverWaitResponse::Wait(Interval.Timespan); } } return FDriverWaitResponse::Passed(); })
```

<a id="sym-936727"></a>

## Until::ElementIsScrolledToEnd::__anona0191b920602

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 275 · function

```
Until::ElementIsScrolledToEnd::__anona0191b920602(const FTimespan& TotalWaitTime)
```

Лямбда AST · строки 275–305

```
275 Захват лямбды — [ElementLocator, Interval, Timeout]
276 Вызывает check(IsInGameThread())
278 Объявляет — TArray<TSharedRef<IApplicationElement>> Elements;
279 Вызывает ElementLocator->Locate(Elements)
281 Если (Elements.Num() == 0)
283   Если (TotalWaitTime > Timeout.Timespan)
285     Возвращает FDriverWaitResponse::Failed()
288   Возвращает FDriverWaitResponse::Wait(Interval.Timespan)
291 Перебор — for (TSharedRef<IApplicationElement> Element : Elements)
293   Если (!Element->IsScrolledToEnd())
295     Если (TotalWaitTime > Timeout.Timespan)
297       Возвращает FDriverWaitResponse::Failed()
300     Возвращает FDriverWaitResponse::Wait(Interval.Timespan)
304 Возвращает FDriverWaitResponse::Passed()
```

<a id="sym-936728"></a>

## Until::ElementIsFocusedByKeyboard

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 308 · function

```
FDriverWaitDelegate Until::ElementIsFocusedByKeyboard(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FWaitTimeout Timeout)
```

AST · строки 308–312

```
311 Возвращает Until::ElementIsFocusedByKeyboard(ElementLocator, FWaitInterval::InSeconds(1.0), Timeout)
```

<a id="sym-936729"></a>

## Until::ElementIsFocusedByKeyboard

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 314 · function

```
FDriverWaitDelegate Until::ElementIsFocusedByKeyboard(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FWaitInterval Interval,FWaitTimeout Timeout)
```

AST · строки 314–334

```
317 Возвращает Until::Condition([ElementLocator]() { check(IsInGameThread()); TArray<TSharedRef<IApplicationElement>> Elements; ElementLocator->Locate(Elements); for (const TSharedRef<IApplicationElement>& Element : Elements) { if (Element->IsFocused()) { return true; } } return false; }, Interval, Timeout)
```

<a id="sym-936730"></a>

## Until::ElementIsFocusedByKeyboard::__anona0191b920702

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 318 · function

```
Until::ElementIsFocusedByKeyboard::__anona0191b920702()
```

Лямбда AST · строки 318–333

```
317 Захват лямбды — [ElementLocator]
319 Вызывает check(IsInGameThread())
321 Объявляет — TArray<TSharedRef<IApplicationElement>> Elements;
322 Вызывает ElementLocator->Locate(Elements)
324 Перебор — for (const TSharedRef<IApplicationElement>& Element : Elements)
326   Если (Element->IsFocused())
328     Возвращает true
332 Возвращает false
```

<a id="sym-936731"></a>

## Until::ElementIsFocusedByUser

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 336 · function

```
FDriverWaitDelegate Until::ElementIsFocusedByUser(uint32 UserIndex,const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FWaitTimeout Timeout)
```

AST · строки 336–340

```
339 Возвращает Until::ElementIsFocusedByUser(UserIndex, ElementLocator, FWaitInterval::InSeconds(1.0), Timeout)
```

<a id="sym-936732"></a>

## Until::ElementIsFocusedByUser

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 342 · function

```
FDriverWaitDelegate Until::ElementIsFocusedByUser(uint32 UserIndex,const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FWaitInterval Interval,FWaitTimeout Timeout)
```

AST · строки 342–362

```
345 Возвращает Until::Condition([ElementLocator, UserIndex]() { check(IsInGameThread()); TArray<TSharedRef<IApplicationElement>> Elements; ElementLocator->Locate(Elements); for (const TSharedRef<IApplicationElement>& Element : Elements) { if (Element->IsFocused(UserIndex)) { return true; } } return false; }, Interval, Timeout)
```

<a id="sym-936733"></a>

## Until::ElementIsFocusedByUser::__anona0191b920802

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 346 · function

```
Until::ElementIsFocusedByUser::__anona0191b920802()
```

Лямбда AST · строки 346–361

```
345 Захват лямбды — [ElementLocator, UserIndex]
347 Вызывает check(IsInGameThread())
349 Объявляет — TArray<TSharedRef<IApplicationElement>> Elements;
350 Вызывает ElementLocator->Locate(Elements)
352 Перебор — for (const TSharedRef<IApplicationElement>& Element : Elements)
354   Если (Element->IsFocused(UserIndex))
356     Возвращает true
360 Возвращает false
```

<a id="sym-936734"></a>

## Until::Condition

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 364 · function

```
FDriverWaitDelegate Until::Condition(const TFunction<bool ()> & Function,FWaitTimeout Timeout)
```

AST · строки 364–367

```
366 Возвращает Until::Condition(FDriverWaitConditionDelegate::CreateLambda(Function), Timeout)
```

<a id="sym-936735"></a>

## Until::Condition

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 369 · function

```
FDriverWaitDelegate Until::Condition(const TFunction<bool ()> & Function,FWaitInterval Interval,FWaitTimeout Timeout)
```

AST · строки 369–372

```
371 Возвращает Until::Condition(FDriverWaitConditionDelegate::CreateLambda(Function), Interval, Timeout)
```

<a id="sym-936736"></a>

## Until::Condition

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 374 · function

```
FDriverWaitDelegate Until::Condition(const FDriverWaitConditionDelegate & Delegate,FWaitTimeout Timeout)
```

AST · строки 374–377

```
376 Возвращает Until::Condition(Delegate, FWaitInterval::InSeconds(1.0), Timeout)
```

<a id="sym-936737"></a>

## Until::Condition

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 379 · function

```
FDriverWaitDelegate Until::Condition(const FDriverWaitConditionDelegate & Delegate,FWaitInterval Interval,FWaitTimeout Timeout)
```

AST · строки 379–401

```
381 Возвращает FDriverWaitDelegate::CreateLambda([Delegate, Interval, Timeout](const FTimespan& TotalWaitTime) { check(IsInGameThread()); if (!Delegate.IsBound()) { return FDriverWaitResponse::Failed(); } if (!Delegate.Execute()) { if (TotalWaitTime > Timeout.Timespan) { return FDriverWaitResponse::Failed(); } return FDriverWaitResponse::Wait(Interval.Timespan); } return FDriverWaitResponse::Passed(); })
```

<a id="sym-936738"></a>

## Until::Condition::__anona0191b920902

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 381 · function

```
Until::Condition::__anona0191b920902(const FTimespan& TotalWaitTime)
```

Лямбда AST · строки 381–400

```
381 Захват лямбды — [Delegate, Interval, Timeout]
382 Вызывает check(IsInGameThread())
384 Если (!Delegate.IsBound())
386   Возвращает FDriverWaitResponse::Failed()
389 Если (!Delegate.Execute())
391   Если (TotalWaitTime > Timeout.Timespan)
393     Возвращает FDriverWaitResponse::Failed()
396   Возвращает FDriverWaitResponse::Wait(Interval.Timespan)
399 Возвращает FDriverWaitResponse::Passed()
```

<a id="sym-936739"></a>

## Until::Lambda

Source/Developer/AutomationDriver/Private/WaitUntil.cpp, строка 403 · function

```
FDriverWaitDelegate Until::Lambda(const TFunction<FDriverWaitResponse (const FTimespan &)> & Value)
```

Возвращает результат FDriverWaitDelegate::CreateLambda с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–406

```
405 Возвращает FDriverWaitDelegate::CreateLambda(Value)
```

<a id="sym-936740"></a>

## FDriverConfiguration::FDriverConfiguration

Source/Developer/AutomationDriver/Public/DriverConfiguration.h, строка 26 · function

```
FDriverConfiguration::FDriverConfiguration()
```

AST · строки 26–29

```
27 Инициализирует — : ImplicitWait(FTimespan::FromSeconds(3)) , ExecutionSpeedMultiplier(1.0)
29 Пустое тело функции.
```

<a id="sym-936741"></a>

## IApplicationElement::ToDebugString

Source/Developer/AutomationDriver/Public/IApplicationElement.h, строка 15 · prototype

```
FString IApplicationElement::ToDebugString() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936742"></a>

## IApplicationElement::GetAbsolutePosition

Source/Developer/AutomationDriver/Public/IApplicationElement.h, строка 18 · prototype

```
FVector2D IApplicationElement::GetAbsolutePosition() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936743"></a>

## IApplicationElement::GetSize

Source/Developer/AutomationDriver/Public/IApplicationElement.h, строка 21 · prototype

```
FVector2D IApplicationElement::GetSize() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936744"></a>

## IApplicationElement::GetWindow

Source/Developer/AutomationDriver/Public/IApplicationElement.h, строка 24 · prototype

```
TSharedPtr<FGenericWindow> IApplicationElement::GetWindow() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936745"></a>

## IApplicationElement::IsVisible

Source/Developer/AutomationDriver/Public/IApplicationElement.h, строка 27 · prototype

```
bool IApplicationElement::IsVisible() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936746"></a>

## IApplicationElement::IsInteractable

Source/Developer/AutomationDriver/Public/IApplicationElement.h, строка 30 · prototype

```
bool IApplicationElement::IsInteractable() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936747"></a>

## IApplicationElement::IsChecked

Source/Developer/AutomationDriver/Public/IApplicationElement.h, строка 33 · prototype

```
bool IApplicationElement::IsChecked() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936748"></a>

## IApplicationElement::GetText

Source/Developer/AutomationDriver/Public/IApplicationElement.h, строка 36 · prototype

```
FText IApplicationElement::GetText() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936749"></a>

## IApplicationElement::CreateLocator

Source/Developer/AutomationDriver/Public/IApplicationElement.h, строка 39 · prototype

```
TSharedRef<IElementLocator,ESPMode::ThreadSafe> IApplicationElement::CreateLocator() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936750"></a>

## IApplicationElement::CanFocus

Source/Developer/AutomationDriver/Public/IApplicationElement.h, строка 42 · prototype

```
bool IApplicationElement::CanFocus() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936751"></a>

## IApplicationElement::Focus

Source/Developer/AutomationDriver/Public/IApplicationElement.h, строка 45 · prototype

```
bool IApplicationElement::Focus() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936752"></a>

## IApplicationElement::Focus

Source/Developer/AutomationDriver/Public/IApplicationElement.h, строка 48 · prototype

```
bool IApplicationElement::Focus(uint32 UserIndex) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936753"></a>

## IApplicationElement::IsFocused

Source/Developer/AutomationDriver/Public/IApplicationElement.h, строка 51 · prototype

```
bool IApplicationElement::IsFocused() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936754"></a>

## IApplicationElement::IsFocused

Source/Developer/AutomationDriver/Public/IApplicationElement.h, строка 54 · prototype

```
bool IApplicationElement::IsFocused(uint32 UserIndex) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936755"></a>

## IApplicationElement::HasFocusedDescendants

Source/Developer/AutomationDriver/Public/IApplicationElement.h, строка 57 · prototype

```
bool IApplicationElement::HasFocusedDescendants() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936756"></a>

## IApplicationElement::HasFocusedDescendants

Source/Developer/AutomationDriver/Public/IApplicationElement.h, строка 60 · prototype

```
bool IApplicationElement::HasFocusedDescendants(uint32 UserIndex) const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936757"></a>

## IApplicationElement::IsHovered

Source/Developer/AutomationDriver/Public/IApplicationElement.h, строка 63 · prototype

```
bool IApplicationElement::IsHovered() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936758"></a>

## IApplicationElement::IsScrollable

Source/Developer/AutomationDriver/Public/IApplicationElement.h, строка 66 · prototype

```
bool IApplicationElement::IsScrollable() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936759"></a>

## IApplicationElement::IsScrollable

Source/Developer/AutomationDriver/Public/IApplicationElement.h, строка 69 · prototype

```
bool IApplicationElement::IsScrollable(EOrientation & OutScrollOrientation) const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936760"></a>

## IApplicationElement::IsScrolledToBeginning

Source/Developer/AutomationDriver/Public/IApplicationElement.h, строка 72 · prototype

```
bool IApplicationElement::IsScrolledToBeginning() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936761"></a>

## IApplicationElement::IsScrolledToEnd

Source/Developer/AutomationDriver/Public/IApplicationElement.h, строка 75 · prototype

```
bool IApplicationElement::IsScrolledToEnd() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936762"></a>

## IApplicationElement::GetScrollableParent

Source/Developer/AutomationDriver/Public/IApplicationElement.h, строка 78 · prototype

```
TSharedPtr<IApplicationElement> IApplicationElement::GetScrollableParent() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936763"></a>

## IApplicationElement::GetRawElement

Source/Developer/AutomationDriver/Public/IApplicationElement.h, строка 81 · prototype

```
void * IApplicationElement::GetRawElement() const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936764"></a>

## IAsyncAutomationDriver::Wait

Source/Developer/AutomationDriver/Public/IAutomationDriver.h, строка 28 · prototype

```
TAsyncResult<bool> IAsyncAutomationDriver::Wait(FTimespan Timespan)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936765"></a>

## IAsyncAutomationDriver::Wait

Source/Developer/AutomationDriver/Public/IAutomationDriver.h, строка 34 · prototype

```
TAsyncResult<bool> IAsyncAutomationDriver::Wait(const FDriverWaitDelegate & Delegate)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936766"></a>

## IAsyncAutomationDriver::CreateSequence

Source/Developer/AutomationDriver/Public/IAutomationDriver.h, строка 39 · prototype

```
TSharedRef<IAsyncDriverSequence,ESPMode::ThreadSafe> IAsyncAutomationDriver::CreateSequence()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936767"></a>

## IAsyncAutomationDriver::GetCursorPosition

Source/Developer/AutomationDriver/Public/IAutomationDriver.h, строка 44 · prototype

```
TAsyncResult<FVector2D> IAsyncAutomationDriver::GetCursorPosition() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936768"></a>

## IAsyncAutomationDriver::GetModifierKeys

Source/Developer/AutomationDriver/Public/IAutomationDriver.h, строка 49 · prototype

```
TAsyncResult<FModifierKeysState> IAsyncAutomationDriver::GetModifierKeys() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936769"></a>

## IAsyncAutomationDriver::FindElement

Source/Developer/AutomationDriver/Public/IAutomationDriver.h, строка 57 · prototype

```
TSharedRef<IAsyncDriverElement,ESPMode::ThreadSafe> IAsyncAutomationDriver::FindElement(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936770"></a>

## IAsyncAutomationDriver::FindElements

Source/Developer/AutomationDriver/Public/IAutomationDriver.h, строка 65 · prototype

```
TSharedRef<IAsyncDriverElementCollection,ESPMode::ThreadSafe> IAsyncAutomationDriver::FindElements(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936771"></a>

## IAsyncAutomationDriver::GetConfiguration

Source/Developer/AutomationDriver/Public/IAutomationDriver.h, строка 70 · prototype

```
TSharedRef<FDriverConfiguration,ESPMode::ThreadSafe> IAsyncAutomationDriver::GetConfiguration() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936772"></a>

## IAutomationDriver::Wait

Source/Developer/AutomationDriver/Public/IAutomationDriver.h, строка 90 · prototype

```
bool IAutomationDriver::Wait(FTimespan Timespan)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936773"></a>

## IAutomationDriver::Wait

Source/Developer/AutomationDriver/Public/IAutomationDriver.h, строка 96 · prototype

```
bool IAutomationDriver::Wait(const FDriverWaitDelegate & Delegate)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936774"></a>

## IAutomationDriver::CreateSequence

Source/Developer/AutomationDriver/Public/IAutomationDriver.h, строка 101 · prototype

```
TSharedRef<IDriverSequence,ESPMode::ThreadSafe> IAutomationDriver::CreateSequence()
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936775"></a>

## IAutomationDriver::GetCursorPosition

Source/Developer/AutomationDriver/Public/IAutomationDriver.h, строка 106 · prototype

```
FVector2D IAutomationDriver::GetCursorPosition() const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936776"></a>

## IAutomationDriver::GetModifierKeys

Source/Developer/AutomationDriver/Public/IAutomationDriver.h, строка 111 · prototype

```
FModifierKeysState IAutomationDriver::GetModifierKeys() const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936777"></a>

## IAutomationDriver::FindElement

Source/Developer/AutomationDriver/Public/IAutomationDriver.h, строка 119 · prototype

```
TSharedRef<IDriverElement,ESPMode::ThreadSafe> IAutomationDriver::FindElement(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936778"></a>

## IAutomationDriver::FindElements

Source/Developer/AutomationDriver/Public/IAutomationDriver.h, строка 127 · prototype

```
TSharedRef<IDriverElementCollection,ESPMode::ThreadSafe> IAutomationDriver::FindElements(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936779"></a>

## IAutomationDriver::GetConfiguration

Source/Developer/AutomationDriver/Public/IAutomationDriver.h, строка 132 · prototype

```
TSharedRef<FDriverConfiguration,ESPMode::ThreadSafe> IAutomationDriver::GetConfiguration() const
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936780"></a>

## IAutomationDriverModule::Get

Source/Developer/AutomationDriver/Public/IAutomationDriverModule.h, строка 16 · function

```
IAutomationDriverModule & IAutomationDriverModule::Get()
```

Границы Ctags · строки 16–19

```
18 Возвращает FModuleManager::LoadModuleChecked<IAutomationDriverModule>("AutomationDriver")
```

<a id="sym-936781"></a>

## IAutomationDriverModule::CreateDriver

Source/Developer/AutomationDriver/Public/IAutomationDriverModule.h, строка 24 · prototype

```
TSharedRef<IAutomationDriver,ESPMode::ThreadSafe> IAutomationDriverModule::CreateDriver() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936782"></a>

## IAutomationDriverModule::CreateDriver

Source/Developer/AutomationDriver/Public/IAutomationDriverModule.h, строка 29 · prototype

```
TSharedRef<IAutomationDriver,ESPMode::ThreadSafe> IAutomationDriverModule::CreateDriver(const TSharedRef<FDriverConfiguration,ESPMode::ThreadSafe> & Configuration) const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936783"></a>

## IAutomationDriverModule::CreateAsyncDriver

Source/Developer/AutomationDriver/Public/IAutomationDriverModule.h, строка 34 · prototype

```
TSharedRef<IAsyncAutomationDriver,ESPMode::ThreadSafe> IAutomationDriverModule::CreateAsyncDriver() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936784"></a>

## IAutomationDriverModule::CreateAsyncDriver

Source/Developer/AutomationDriver/Public/IAutomationDriverModule.h, строка 39 · prototype

```
TSharedRef<IAsyncAutomationDriver,ESPMode::ThreadSafe> IAutomationDriverModule::CreateAsyncDriver(const TSharedRef<FDriverConfiguration,ESPMode::ThreadSafe> & Configuration) const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936785"></a>

## IAutomationDriverModule::IsEnabled

Source/Developer/AutomationDriver/Public/IAutomationDriverModule.h, строка 44 · prototype

```
bool IAutomationDriverModule::IsEnabled() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936786"></a>

## IAutomationDriverModule::Enable

Source/Developer/AutomationDriver/Public/IAutomationDriverModule.h, строка 52 · prototype

```
void IAutomationDriverModule::Enable()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936787"></a>

## IAutomationDriverModule::Disable

Source/Developer/AutomationDriver/Public/IAutomationDriverModule.h, строка 59 · prototype

```
void IAutomationDriverModule::Disable()
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936788"></a>

## IAsyncDriverElement::Hover

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 21 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::Hover()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936789"></a>

## IAsyncDriverElement::IsHovered

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 26 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::IsHovered() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936790"></a>

## IAsyncDriverElement::Click

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 32 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::Click(EMouseButtons::Type MouseButton)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936791"></a>

## IAsyncDriverElement::Click

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 38 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::Click()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936792"></a>

## IAsyncDriverElement::DoubleClick

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 44 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::DoubleClick(EMouseButtons::Type MouseButton)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936793"></a>

## IAsyncDriverElement::DoubleClick

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 50 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::DoubleClick()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936794"></a>

## IAsyncDriverElement::ScrollBy

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 57 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::ScrollBy(float Delta)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936795"></a>

## IAsyncDriverElement::ScrollToBeginning

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 64 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::ScrollToBeginning()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936796"></a>

## IAsyncDriverElement::ScrollToBeginning

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 71 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::ScrollToBeginning(float Amount)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936797"></a>

## IAsyncDriverElement::ScrollToBeginningUntil

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 78 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::ScrollToBeginningUntil(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & DesiredElementLocator)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936798"></a>

## IAsyncDriverElement::ScrollToEnd

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 85 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::ScrollToEnd()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936799"></a>

## IAsyncDriverElement::ScrollToEnd

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 92 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::ScrollToEnd(float Amount)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936800"></a>

## IAsyncDriverElement::ScrollToEndUntil

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 99 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::ScrollToEndUntil(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & DesiredElementLocator)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936801"></a>

## IAsyncDriverElement::Type

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 106 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::Type(const TCHAR * Text)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936802"></a>

## IAsyncDriverElement::Type

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 113 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::Type(FString Text)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936803"></a>

## IAsyncDriverElement::Type

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 119 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::Type(FKey Key)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936804"></a>

## IAsyncDriverElement::Type

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 126 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::Type(TCHAR Character)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936805"></a>

## IAsyncDriverElement::Type

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 132 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::Type(const TArray<FKey> & Keys)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936806"></a>

## IAsyncDriverElement::TypeChord

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 140 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::TypeChord(FKey Key1,FKey Key2)
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936807"></a>

## IAsyncDriverElement::TypeChord

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 148 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::TypeChord(FKey Key1,TCHAR Character)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936808"></a>

## IAsyncDriverElement::TypeChord

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 156 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::TypeChord(FKey Key1,FKey Key2,FKey Key3)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936809"></a>

## IAsyncDriverElement::TypeChord

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 164 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::TypeChord(FKey Key1,FKey Key2,TCHAR Character)
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936810"></a>

## IAsyncDriverElement::Press

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 172 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::Press(TCHAR Character)
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936811"></a>

## IAsyncDriverElement::Press

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 180 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::Press(FKey Key)
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936812"></a>

## IAsyncDriverElement::Press

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 187 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::Press(EMouseButtons::Type MouseButton)
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936813"></a>

## IAsyncDriverElement::PressChord

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 194 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::PressChord(FKey Key1,FKey Key2)
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936814"></a>

## IAsyncDriverElement::PressChord

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 201 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::PressChord(FKey Key1,TCHAR Character)
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936815"></a>

## IAsyncDriverElement::PressChord

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 208 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::PressChord(FKey Key1,FKey Key2,FKey Key3)
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936816"></a>

## IAsyncDriverElement::PressChord

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 215 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::PressChord(FKey Key1,FKey Key2,TCHAR Character)
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936817"></a>

## IAsyncDriverElement::Release

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 222 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::Release(TCHAR Character)
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936818"></a>

## IAsyncDriverElement::Release

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 229 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::Release(FKey Key)
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936819"></a>

## IAsyncDriverElement::Release

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 236 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::Release(EMouseButtons::Type MouseButton)
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936820"></a>

## IAsyncDriverElement::ReleaseChord

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 243 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::ReleaseChord(FKey Key1,FKey Key2)
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936821"></a>

## IAsyncDriverElement::ReleaseChord

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 250 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::ReleaseChord(FKey Key1,TCHAR Character)
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936822"></a>

## IAsyncDriverElement::ReleaseChord

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 257 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::ReleaseChord(FKey Key1,FKey Key2,FKey Key3)
```

Явное объявление · строки 257–257

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936823"></a>

## IAsyncDriverElement::ReleaseChord

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 264 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::ReleaseChord(FKey Key1,FKey Key2,TCHAR Character)
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936824"></a>

## IAsyncDriverElement::Focus

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 270 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::Focus()
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936825"></a>

## IAsyncDriverElement::Focus

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 276 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::Focus(uint32 UserIndex)
```

Явное объявление · строки 276–276

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936826"></a>

## IAsyncDriverElement::CanFocus

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 281 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::CanFocus() const
```

Явное объявление · строки 281–281

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936827"></a>

## IAsyncDriverElement::IsFocused

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 286 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::IsFocused() const
```

Явное объявление · строки 286–286

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936828"></a>

## IAsyncDriverElement::IsFocused

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 291 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::IsFocused(uint32 UserIndex) const
```

Явное объявление · строки 291–291

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936829"></a>

## IAsyncDriverElement::HasFocusedDescendants

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 296 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::HasFocusedDescendants() const
```

Явное объявление · строки 296–296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936830"></a>

## IAsyncDriverElement::HasFocusedDescendants

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 301 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::HasFocusedDescendants(uint32 UserIndex) const
```

Явное объявление · строки 301–301

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936831"></a>

## IAsyncDriverElement::Exists

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 306 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::Exists() const
```

Явное объявление · строки 306–306

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936832"></a>

## IAsyncDriverElement::IsVisible

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 311 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::IsVisible() const
```

Явное объявление · строки 311–311

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936833"></a>

## IAsyncDriverElement::IsChecked

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 316 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::IsChecked() const
```

Явное объявление · строки 316–316

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936834"></a>

## IAsyncDriverElement::IsInteractable

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 321 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::IsInteractable() const
```

Явное объявление · строки 321–321

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936835"></a>

## IAsyncDriverElement::IsScrollable

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 326 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::IsScrollable() const
```

Явное объявление · строки 326–326

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936836"></a>

## IAsyncDriverElement::IsScrolledToBeginning

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 331 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::IsScrolledToBeginning() const
```

Явное объявление · строки 331–331

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936837"></a>

## IAsyncDriverElement::IsScrolledToEnd

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 336 · prototype

```
TAsyncResult<bool> IAsyncDriverElement::IsScrolledToEnd() const
```

Явное объявление · строки 336–336

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936838"></a>

## IAsyncDriverElement::GetAbsolutePosition

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 341 · prototype

```
TAsyncResult<FVector2D> IAsyncDriverElement::GetAbsolutePosition() const
```

Явное объявление · строки 341–341

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936839"></a>

## IAsyncDriverElement::GetSize

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 346 · prototype

```
TAsyncResult<FVector2D> IAsyncDriverElement::GetSize() const
```

Явное объявление · строки 346–346

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936840"></a>

## IAsyncDriverElement::GetText

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 352 · prototype

```
TAsyncResult<FText> IAsyncDriverElement::GetText() const
```

Явное объявление · строки 352–352

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936841"></a>

## IAsyncDriverElementCollection::GetElements

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 366 · prototype

```
TAsyncResult<TArray<TSharedRef<IAsyncDriverElement,ESPMode::ThreadSafe>>> IAsyncDriverElementCollection::GetElements()
```

Явное объявление · строки 366–366

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936842"></a>

## FEmptyAsyncDriverElementFactory::Create

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 372 · prototype

```
TSharedRef<IAsyncDriverElement,ESPMode::ThreadSafe> FEmptyAsyncDriverElementFactory::Create()
```

[Разбор связанной реализации](symbols-0937.md#sym-936141)

<a id="sym-936843"></a>

## IDriverElement::Hover

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 387 · prototype

```
bool IDriverElement::Hover()
```

Явное объявление · строки 387–387

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936844"></a>

## IDriverElement::IsHovered

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 392 · prototype

```
bool IDriverElement::IsHovered() const
```

Явное объявление · строки 392–392

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936845"></a>

## IDriverElement::Click

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 398 · prototype

```
bool IDriverElement::Click(EMouseButtons::Type MouseButton)
```

Явное объявление · строки 398–398

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936846"></a>

## IDriverElement::Click

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 404 · prototype

```
bool IDriverElement::Click()
```

Явное объявление · строки 404–404

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936847"></a>

## IDriverElement::DoubleClick

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 410 · prototype

```
bool IDriverElement::DoubleClick(EMouseButtons::Type MouseButton)
```

Явное объявление · строки 410–410

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936848"></a>

## IDriverElement::DoubleClick

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 416 · prototype

```
bool IDriverElement::DoubleClick()
```

Явное объявление · строки 416–416

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936849"></a>

## IDriverElement::ScrollBy

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 423 · prototype

```
bool IDriverElement::ScrollBy(float Delta)
```

Явное объявление · строки 423–423

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936850"></a>

## IDriverElement::ScrollToBeginning

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 430 · prototype

```
bool IDriverElement::ScrollToBeginning()
```

Явное объявление · строки 430–430

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936851"></a>

## IDriverElement::ScrollToBeginning

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 437 · prototype

```
bool IDriverElement::ScrollToBeginning(float Amount)
```

Явное объявление · строки 437–437

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936852"></a>

## IDriverElement::ScrollToBeginningUntil

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 444 · prototype

```
bool IDriverElement::ScrollToBeginningUntil(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & DesiredElementLocator)
```

Явное объявление · строки 444–444

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936853"></a>

## IDriverElement::ScrollToEnd

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 451 · prototype

```
bool IDriverElement::ScrollToEnd()
```

Явное объявление · строки 451–451

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936854"></a>

## IDriverElement::ScrollToEnd

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 458 · prototype

```
bool IDriverElement::ScrollToEnd(float Amount)
```

Явное объявление · строки 458–458

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936855"></a>

## IDriverElement::ScrollToEndUntil

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 465 · prototype

```
bool IDriverElement::ScrollToEndUntil(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & DesiredElementLocator)
```

Явное объявление · строки 465–465

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936856"></a>

## IDriverElement::Type

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 472 · prototype

```
bool IDriverElement::Type(const TCHAR * Text)
```

Явное объявление · строки 472–472

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936857"></a>

## IDriverElement::Type

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 479 · prototype

```
bool IDriverElement::Type(FString Text)
```

Явное объявление · строки 479–479

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936858"></a>

## IDriverElement::Type

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 485 · prototype

```
bool IDriverElement::Type(FKey Key)
```

Явное объявление · строки 485–485

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936859"></a>

## IDriverElement::Type

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 492 · prototype

```
bool IDriverElement::Type(TCHAR Character)
```

Явное объявление · строки 492–492

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936860"></a>

## IDriverElement::Type

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 498 · prototype

```
bool IDriverElement::Type(const TArray<FKey> & Keys)
```

Явное объявление · строки 498–498

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936861"></a>

## IDriverElement::TypeChord

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 506 · prototype

```
bool IDriverElement::TypeChord(FKey Key1,FKey Key2)
```

Явное объявление · строки 506–506

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936862"></a>

## IDriverElement::TypeChord

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 514 · prototype

```
bool IDriverElement::TypeChord(FKey Key1,TCHAR Character)
```

Явное объявление · строки 514–514

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936863"></a>

## IDriverElement::TypeChord

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 522 · prototype

```
bool IDriverElement::TypeChord(FKey Key1,FKey Key2,FKey Key3)
```

Явное объявление · строки 522–522

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936864"></a>

## IDriverElement::TypeChord

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 530 · prototype

```
bool IDriverElement::TypeChord(FKey Key1,FKey Key2,TCHAR Character)
```

Явное объявление · строки 530–530

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936865"></a>

## IDriverElement::Press

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 538 · prototype

```
bool IDriverElement::Press(TCHAR Character)
```

Явное объявление · строки 538–538

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936866"></a>

## IDriverElement::Press

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 546 · prototype

```
bool IDriverElement::Press(FKey Key)
```

Явное объявление · строки 546–546

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936867"></a>

## IDriverElement::Press

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 553 · prototype

```
bool IDriverElement::Press(EMouseButtons::Type MouseButton)
```

Явное объявление · строки 553–553

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936868"></a>

## IDriverElement::PressChord

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 560 · prototype

```
bool IDriverElement::PressChord(FKey Key1,FKey Key2)
```

Явное объявление · строки 560–560

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936869"></a>

## IDriverElement::PressChord

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 567 · prototype

```
bool IDriverElement::PressChord(FKey Key1,TCHAR Character)
```

Явное объявление · строки 567–567

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936870"></a>

## IDriverElement::PressChord

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 574 · prototype

```
bool IDriverElement::PressChord(FKey Key1,FKey Key2,FKey Key3)
```

Явное объявление · строки 574–574

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936871"></a>

## IDriverElement::PressChord

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 581 · prototype

```
bool IDriverElement::PressChord(FKey Key1,FKey Key2,TCHAR Character)
```

Явное объявление · строки 581–581

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936872"></a>

## IDriverElement::Release

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 588 · prototype

```
bool IDriverElement::Release(TCHAR Character)
```

Явное объявление · строки 588–588

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936873"></a>

## IDriverElement::Release

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 595 · prototype

```
bool IDriverElement::Release(FKey Key)
```

Явное объявление · строки 595–595

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936874"></a>

## IDriverElement::Release

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 602 · prototype

```
bool IDriverElement::Release(EMouseButtons::Type MouseButton)
```

Явное объявление · строки 602–602

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936875"></a>

## IDriverElement::ReleaseChord

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 609 · prototype

```
bool IDriverElement::ReleaseChord(FKey Key1,FKey Key2)
```

Явное объявление · строки 609–609

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936876"></a>

## IDriverElement::ReleaseChord

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 616 · prototype

```
bool IDriverElement::ReleaseChord(FKey Key1,TCHAR Character)
```

Явное объявление · строки 616–616

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936877"></a>

## IDriverElement::ReleaseChord

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 623 · prototype

```
bool IDriverElement::ReleaseChord(FKey Key1,FKey Key2,FKey Key3)
```

Явное объявление · строки 623–623

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936878"></a>

## IDriverElement::ReleaseChord

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 630 · prototype

```
bool IDriverElement::ReleaseChord(FKey Key1,FKey Key2,TCHAR Character)
```

Явное объявление · строки 630–630

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936879"></a>

## IDriverElement::Focus

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 636 · prototype

```
bool IDriverElement::Focus()
```

Явное объявление · строки 636–636

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936880"></a>

## IDriverElement::Focus

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 642 · prototype

```
bool IDriverElement::Focus(uint32 UserIndex)
```

Явное объявление · строки 642–642

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936881"></a>

## IDriverElement::CanFocus

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 647 · prototype

```
bool IDriverElement::CanFocus() const
```

Явное объявление · строки 647–647

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936882"></a>

## IDriverElement::IsFocused

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 652 · prototype

```
bool IDriverElement::IsFocused() const
```

Явное объявление · строки 652–652

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936883"></a>

## IDriverElement::IsFocused

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 657 · prototype

```
bool IDriverElement::IsFocused(uint32 UserIndex) const
```

Явное объявление · строки 657–657

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936884"></a>

## IDriverElement::HasFocusedDescendants

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 662 · prototype

```
bool IDriverElement::HasFocusedDescendants() const
```

Явное объявление · строки 662–662

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936885"></a>

## IDriverElement::HasFocusedDescendants

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 667 · prototype

```
bool IDriverElement::HasFocusedDescendants(uint32 UserIndex) const
```

Явное объявление · строки 667–667

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936886"></a>

## IDriverElement::Exists

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 672 · prototype

```
bool IDriverElement::Exists() const
```

Явное объявление · строки 672–672

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936887"></a>

## IDriverElement::IsVisible

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 677 · prototype

```
bool IDriverElement::IsVisible() const
```

Явное объявление · строки 677–677

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936888"></a>

## IDriverElement::IsChecked

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 682 · prototype

```
bool IDriverElement::IsChecked() const
```

Явное объявление · строки 682–682

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936889"></a>

## IDriverElement::IsInteractable

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 687 · prototype

```
bool IDriverElement::IsInteractable() const
```

Явное объявление · строки 687–687

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936890"></a>

## IDriverElement::IsScrollable

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 692 · prototype

```
bool IDriverElement::IsScrollable() const
```

Явное объявление · строки 692–692

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936891"></a>

## IDriverElement::IsScrolledToBeginning

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 697 · prototype

```
bool IDriverElement::IsScrolledToBeginning() const
```

Явное объявление · строки 697–697

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936892"></a>

## IDriverElement::IsScrolledToEnd

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 702 · prototype

```
bool IDriverElement::IsScrolledToEnd() const
```

Явное объявление · строки 702–702

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936893"></a>

## IDriverElement::GetAbsolutePosition

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 707 · prototype

```
FVector2D IDriverElement::GetAbsolutePosition() const
```

Явное объявление · строки 707–707

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936894"></a>

## IDriverElement::GetSize

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 712 · prototype

```
FVector2D IDriverElement::GetSize() const
```

Явное объявление · строки 712–712

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936895"></a>

## IDriverElement::GetText

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 718 · prototype

```
FText IDriverElement::GetText() const
```

Явное объявление · строки 718–718

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936896"></a>

## IDriverElementCollection::GetElements

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 731 · prototype

```
TArray<TSharedRef<IDriverElement,ESPMode::ThreadSafe>> IDriverElementCollection::GetElements()
```

Явное объявление · строки 731–731

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936897"></a>

## FEmptyDriverElementFactory::Create

Source/Developer/AutomationDriver/Public/IDriverElement.h, строка 737 · prototype

```
TSharedRef<IDriverElement,ESPMode::ThreadSafe> FEmptyDriverElementFactory::Create()
```

[Разбор связанной реализации](symbols-0937.md#sym-936279)

<a id="sym-936898"></a>

## IAsyncActionSequence::Wait

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 19 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::Wait(FTimespan Timespan)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936899"></a>

## IAsyncActionSequence::Wait

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 24 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::Wait(const FDriverWaitDelegate & Delegate)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936900"></a>

## IAsyncActionSequence::MoveToElement

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 29 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::MoveToElement(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,int32 XOffset,int32 YOffset)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936901"></a>

## IAsyncActionSequence::MoveToElement

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 34 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::MoveToElement(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936902"></a>

## IAsyncActionSequence::MoveByOffset

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 39 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::MoveByOffset(int32 XOffset,int32 YOffset)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936903"></a>

## IAsyncActionSequence::MoveToPosition

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 44 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::MoveToPosition(const FVector2D & Position)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936904"></a>

## IAsyncActionSequence::ScrollBy

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 50 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::ScrollBy(float Delta)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936905"></a>

## IAsyncActionSequence::ScrollBy

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 55 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::ScrollBy(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,float Delta)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936906"></a>

## IAsyncActionSequence::ScrollToBeginning

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 61 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::ScrollToBeginning(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936907"></a>

## IAsyncActionSequence::ScrollToBeginning

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 67 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::ScrollToBeginning(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,float Amount)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936908"></a>

## IAsyncActionSequence::ScrollToBeginningUntil

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 73 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::ScrollToBeginningUntil(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936909"></a>

## IAsyncActionSequence::ScrollToBeginningUntil

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 79 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::ScrollToBeginningUntil(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ScrollableElementLocator,const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936910"></a>

## IAsyncActionSequence::ScrollToEnd

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 85 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::ScrollToEnd(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936911"></a>

## IAsyncActionSequence::ScrollToEnd

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 91 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::ScrollToEnd(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,float Delta)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936912"></a>

## IAsyncActionSequence::ScrollToEndUntil

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 97 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::ScrollToEndUntil(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936913"></a>

## IAsyncActionSequence::ScrollToEndUntil

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 103 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::ScrollToEndUntil(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ScrollableElementLocator,const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936914"></a>

## IAsyncActionSequence::Click

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 108 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::Click(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936915"></a>

## IAsyncActionSequence::Click

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 113 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::Click(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,EMouseButtons::Type MouseButton)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936916"></a>

## IAsyncActionSequence::Click

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 118 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::Click(EMouseButtons::Type MouseButton)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936917"></a>

## IAsyncActionSequence::Click

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 123 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::Click()
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936918"></a>

## IAsyncActionSequence::DoubleClick

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 128 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::DoubleClick(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936919"></a>

## IAsyncActionSequence::DoubleClick

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 133 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::DoubleClick(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,EMouseButtons::Type MouseButton)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936920"></a>

## IAsyncActionSequence::DoubleClick

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 138 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::DoubleClick(EMouseButtons::Type MouseButton)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936921"></a>

## IAsyncActionSequence::DoubleClick

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 143 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::DoubleClick()
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936922"></a>

## IAsyncActionSequence::Type

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 149 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::Type(const TCHAR * Text)
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936923"></a>

## IAsyncActionSequence::Type

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 155 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::Type(FString Text)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936924"></a>

## IAsyncActionSequence::Type

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 160 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::Type(FKey Key)
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936925"></a>

## IAsyncActionSequence::Type

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 166 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::Type(TCHAR Character)
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936926"></a>

## IAsyncActionSequence::Type

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 171 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::Type(const TArray<FKey> & Keys)
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936927"></a>

## IAsyncActionSequence::Type

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 177 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::Type(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,const TCHAR * Text)
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936928"></a>

## IAsyncActionSequence::Type

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 183 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::Type(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FString Text)
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936929"></a>

## IAsyncActionSequence::Type

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 188 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::Type(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1)
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936930"></a>

## IAsyncActionSequence::Type

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 194 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::Type(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,TCHAR Character)
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936931"></a>

## IAsyncActionSequence::Type

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 199 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::Type(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,const TArray<FKey> & Keys)
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936932"></a>

## IAsyncActionSequence::TypeChord

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 206 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::TypeChord(FKey Key1,FKey Key2)
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936933"></a>

## IAsyncActionSequence::TypeChord

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 213 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::TypeChord(FKey Key1,TCHAR Character)
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936934"></a>

## IAsyncActionSequence::TypeChord

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 220 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::TypeChord(FKey Key1,FKey Key2,FKey Key3)
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936935"></a>

## IAsyncActionSequence::TypeChord

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 227 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::TypeChord(FKey Key1,FKey Key2,TCHAR Character)
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936936"></a>

## IAsyncActionSequence::TypeChord

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 234 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::TypeChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,FKey Key2)
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936937"></a>

## IAsyncActionSequence::TypeChord

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 241 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::TypeChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,TCHAR Character)
```

Явное объявление · строки 241–241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936938"></a>

## IAsyncActionSequence::TypeChord

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 248 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::TypeChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,FKey Key2,FKey Key3)
```

Явное объявление · строки 248–248

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936939"></a>

## IAsyncActionSequence::TypeChord

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 255 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::TypeChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,FKey Key2,TCHAR Character)
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936940"></a>

## IAsyncActionSequence::Press

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 261 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::Press(TCHAR Character)
```

Явное объявление · строки 261–261

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936941"></a>

## IAsyncActionSequence::Press

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 267 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::Press(FKey Key)
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936942"></a>

## IAsyncActionSequence::Press

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 273 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::Press(EMouseButtons::Type MouseButton)
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936943"></a>

## IAsyncActionSequence::Press

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 279 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::Press(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,TCHAR Character)
```

Явное объявление · строки 279–279

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936944"></a>

## IAsyncActionSequence::Press

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 285 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::Press(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key)
```

Явное объявление · строки 285–285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936945"></a>

## IAsyncActionSequence::Press

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 291 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::Press(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,EMouseButtons::Type MouseButton)
```

Явное объявление · строки 291–291

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936946"></a>

## IAsyncActionSequence::PressChord

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 297 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::PressChord(FKey Key1,FKey Key2)
```

Явное объявление · строки 297–297

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936947"></a>

## IAsyncActionSequence::PressChord

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 303 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::PressChord(FKey Key1,TCHAR Character)
```

Явное объявление · строки 303–303

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936948"></a>

## IAsyncActionSequence::PressChord

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 309 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::PressChord(FKey Key1,FKey Key2,FKey Key3)
```

Явное объявление · строки 309–309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936949"></a>

## IAsyncActionSequence::PressChord

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 315 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::PressChord(FKey Key1,FKey Key2,TCHAR Character)
```

Явное объявление · строки 315–315

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936950"></a>

## IAsyncActionSequence::PressChord

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 321 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::PressChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,FKey Key2)
```

Явное объявление · строки 321–321

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936951"></a>

## IAsyncActionSequence::PressChord

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 327 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::PressChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,TCHAR Character)
```

Явное объявление · строки 327–327

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936952"></a>

## IAsyncActionSequence::PressChord

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 333 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::PressChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,FKey Key2,FKey Key3)
```

Явное объявление · строки 333–333

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936953"></a>

## IAsyncActionSequence::PressChord

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 339 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::PressChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,FKey Key2,TCHAR Character)
```

Явное объявление · строки 339–339

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936954"></a>

## IAsyncActionSequence::Release

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 345 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::Release(TCHAR Character)
```

Явное объявление · строки 345–345

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936955"></a>

## IAsyncActionSequence::Release

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 351 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::Release(FKey Key)
```

Явное объявление · строки 351–351

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936956"></a>

## IAsyncActionSequence::Release

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 357 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::Release(EMouseButtons::Type MouseButton)
```

Явное объявление · строки 357–357

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936957"></a>

## IAsyncActionSequence::Release

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 363 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::Release(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,TCHAR Character)
```

Явное объявление · строки 363–363

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936958"></a>

## IAsyncActionSequence::Release

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 369 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::Release(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key)
```

Явное объявление · строки 369–369

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936959"></a>

## IAsyncActionSequence::Release

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 375 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::Release(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,EMouseButtons::Type MouseButton)
```

Явное объявление · строки 375–375

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936960"></a>

## IAsyncActionSequence::ReleaseChord

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 381 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::ReleaseChord(FKey Key1,FKey Key2)
```

Явное объявление · строки 381–381

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936961"></a>

## IAsyncActionSequence::ReleaseChord

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 387 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::ReleaseChord(FKey Key1,TCHAR Character)
```

Явное объявление · строки 387–387

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936962"></a>

## IAsyncActionSequence::ReleaseChord

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 393 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::ReleaseChord(FKey Key1,FKey Key2,FKey Key3)
```

Явное объявление · строки 393–393

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936963"></a>

## IAsyncActionSequence::ReleaseChord

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 399 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::ReleaseChord(FKey Key1,FKey Key2,TCHAR Character)
```

Явное объявление · строки 399–399

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936964"></a>

## IAsyncActionSequence::ReleaseChord

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 405 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::ReleaseChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,FKey Key2)
```

Явное объявление · строки 405–405

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936965"></a>

## IAsyncActionSequence::ReleaseChord

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 411 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::ReleaseChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,TCHAR Character)
```

Явное объявление · строки 411–411

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936966"></a>

## IAsyncActionSequence::ReleaseChord

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 417 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::ReleaseChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,FKey Key2,FKey Key3)
```

Явное объявление · строки 417–417

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936967"></a>

## IAsyncActionSequence::ReleaseChord

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 423 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::ReleaseChord(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,FKey Key1,FKey Key2,TCHAR Character)
```

Явное объявление · строки 423–423

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936968"></a>

## IAsyncActionSequence::Focus

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 428 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::Focus(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Явное объявление · строки 428–428

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936969"></a>

## IAsyncActionSequence::Focus

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 433 · prototype

```
IAsyncActionSequence & IAsyncActionSequence::Focus(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,uint32 UserFocus)
```

Явное объявление · строки 433–433

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936970"></a>

## IAsyncActionSequence::IsExecuting

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 438 · prototype

```
bool IAsyncActionSequence::IsExecuting()
```

Явное объявление · строки 438–438

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936971"></a>

## IAsyncDriverSequence::Actions

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 451 · prototype

```
IAsyncActionSequence & IAsyncDriverSequence::Actions()
```

Явное объявление · строки 451–451

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936972"></a>

## IAsyncDriverSequence::Perform

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 456 · prototype

```
TAsyncResult<bool> IAsyncDriverSequence::Perform()
```

Явное объявление · строки 456–456

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936973"></a>

## IActionSequence::Wait

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 466 · prototype

```
IActionSequence & IActionSequence::Wait(FTimespan Timespan)
```

Явное объявление · строки 466–466

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936974"></a>

## IActionSequence::Wait

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 471 · prototype

```
IActionSequence & IActionSequence::Wait(const FDriverWaitDelegate & Delegate)
```

Явное объявление · строки 471–471

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936975"></a>

## IActionSequence::MoveToElement

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 476 · prototype

```
IActionSequence & IActionSequence::MoveToElement(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,int32 XOffset,int32 YOffset)
```

Явное объявление · строки 476–476

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936976"></a>

## IActionSequence::MoveToElement

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 481 · prototype

```
IActionSequence & IActionSequence::MoveToElement(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Явное объявление · строки 481–481

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936977"></a>

## IActionSequence::MoveByOffset

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 486 · prototype

```
IActionSequence & IActionSequence::MoveByOffset(int32 XOffset,int32 YOffset)
```

Явное объявление · строки 486–486

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936978"></a>

## IActionSequence::MoveToPosition

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 491 · prototype

```
IActionSequence & IActionSequence::MoveToPosition(const FVector2D & Position)
```

Явное объявление · строки 491–491

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936979"></a>

## IActionSequence::ScrollBy

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 497 · prototype

```
IActionSequence & IActionSequence::ScrollBy(float Delta)
```

Явное объявление · строки 497–497

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936980"></a>

## IActionSequence::ScrollBy

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 502 · prototype

```
IActionSequence & IActionSequence::ScrollBy(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,float Delta)
```

Явное объявление · строки 502–502

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936981"></a>

## IActionSequence::ScrollToBeginning

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 508 · prototype

```
IActionSequence & IActionSequence::ScrollToBeginning(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Явное объявление · строки 508–508

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936982"></a>

## IActionSequence::ScrollToBeginning

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 514 · prototype

```
IActionSequence & IActionSequence::ScrollToBeginning(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,float Amount)
```

Явное объявление · строки 514–514

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936983"></a>

## IActionSequence::ScrollToBeginningUntil

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 520 · prototype

```
IActionSequence & IActionSequence::ScrollToBeginningUntil(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Явное объявление · строки 520–520

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936984"></a>

## IActionSequence::ScrollToBeginningUntil

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 526 · prototype

```
IActionSequence & IActionSequence::ScrollToBeginningUntil(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ScrollableElementLocator,const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Явное объявление · строки 526–526

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936985"></a>

## IActionSequence::ScrollToEnd

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 532 · prototype

```
IActionSequence & IActionSequence::ScrollToEnd(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Явное объявление · строки 532–532

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936986"></a>

## IActionSequence::ScrollToEnd

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 538 · prototype

```
IActionSequence & IActionSequence::ScrollToEnd(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,float Amount)
```

Явное объявление · строки 538–538

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936987"></a>

## IActionSequence::ScrollToEndUntil

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 544 · prototype

```
IActionSequence & IActionSequence::ScrollToEndUntil(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Явное объявление · строки 544–544

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936988"></a>

## IActionSequence::ScrollToEndUntil

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 550 · prototype

```
IActionSequence & IActionSequence::ScrollToEndUntil(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ScrollableElementLocator,const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Явное объявление · строки 550–550

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936989"></a>

## IActionSequence::Click

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 555 · prototype

```
IActionSequence & IActionSequence::Click(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Явное объявление · строки 555–555

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936990"></a>

## IActionSequence::Click

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 560 · prototype

```
IActionSequence & IActionSequence::Click(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,EMouseButtons::Type MouseButton)
```

Явное объявление · строки 560–560

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936991"></a>

## IActionSequence::Click

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 565 · prototype

```
IActionSequence & IActionSequence::Click(EMouseButtons::Type MouseButton)
```

Явное объявление · строки 565–565

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936992"></a>

## IActionSequence::Click

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 570 · prototype

```
IActionSequence & IActionSequence::Click()
```

Явное объявление · строки 570–570

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936993"></a>

## IActionSequence::DoubleClick

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 575 · prototype

```
IActionSequence & IActionSequence::DoubleClick(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator)
```

Явное объявление · строки 575–575

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936994"></a>

## IActionSequence::DoubleClick

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 580 · prototype

```
IActionSequence & IActionSequence::DoubleClick(const TSharedRef<IElementLocator,ESPMode::ThreadSafe> & ElementLocator,EMouseButtons::Type MouseButton)
```

Явное объявление · строки 580–580

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936995"></a>

## IActionSequence::DoubleClick

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 585 · prototype

```
IActionSequence & IActionSequence::DoubleClick(EMouseButtons::Type MouseButton)
```

Явное объявление · строки 585–585

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936996"></a>

## IActionSequence::DoubleClick

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 590 · prototype

```
IActionSequence & IActionSequence::DoubleClick()
```

Явное объявление · строки 590–590

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936997"></a>

## IActionSequence::Type

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 596 · prototype

```
IActionSequence & IActionSequence::Type(const TCHAR * Text)
```

Явное объявление · строки 596–596

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936998"></a>

## IActionSequence::Type

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 602 · prototype

```
IActionSequence & IActionSequence::Type(FString Text)
```

Явное объявление · строки 602–602

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-936999"></a>

## IActionSequence::Type

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 607 · prototype

```
IActionSequence & IActionSequence::Type(FKey Key)
```

Явное объявление · строки 607–607

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-937000"></a>

## IActionSequence::Type

Source/Developer/AutomationDriver/Public/IDriverSequence.h, строка 613 · prototype

```
IActionSequence & IActionSequence::Type(TCHAR Character)
```

Явное объявление · строки 613–613

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

