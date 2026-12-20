# Записи 307001–308000

[По модулям](README.md) · [Предыдущий том](symbols-0307.md) · [Следующий том](symbols-0309.md)

<a id="sym-307001"></a>

## PlainProps::Upgrade::FIn::F32

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 449 · function

```
float PlainProps::Upgrade::FIn::F32() const
```

AST · строки 449–449

```
449 Возвращает As<float>()
```

<a id="sym-307002"></a>

## PlainProps::Upgrade::FIn::Char

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 450 · function

```
char8_t PlainProps::Upgrade::FIn::Char() const
```

AST · строки 450–450

```
450 Возвращает As<char8_t>()
```

<a id="sym-307003"></a>

## PlainProps::Upgrade::FIn::C8

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 451 · function

```
char8_t PlainProps::Upgrade::FIn::C8() const
```

AST · строки 451–451

```
451 Возвращает As<char8_t>()
```

<a id="sym-307004"></a>

## PlainProps::Upgrade::FIn::Struct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 453 · prototype

```
FInStruct PlainProps::Upgrade::FIn::Struct() const
```

[Разбор связанной реализации](symbols-0306.md#sym-305416)

<a id="sym-307005"></a>

## PlainProps::Upgrade::FIn::StructAny

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 454 · prototype

```
FInAny PlainProps::Upgrade::FIn::StructAny() const
```

[Разбор связанной реализации](symbols-0306.md#sym-305418)

<a id="sym-307006"></a>

## PlainProps::Upgrade::FIn::StructMembers

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 455 · prototype

```
FInMembers PlainProps::Upgrade::FIn::StructMembers() const
```

[Разбор связанной реализации](symbols-0306.md#sym-305419)

<a id="sym-307007"></a>

## PlainProps::Upgrade::FIn::Enum

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 457 · prototype

```
FInEnum PlainProps::Upgrade::FIn::Enum() const
```

[Разбор связанной реализации](symbols-0306.md#sym-305420)

<a id="sym-307008"></a>

## PlainProps::Upgrade::FIn::Enumerator

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 458 · prototype

```
FInEnumerator PlainProps::Upgrade::FIn::Enumerator() const
```

Реализация для этой записи пока не установлена.

<a id="sym-307009"></a>

## PlainProps::Upgrade::FIn::EnumFlags

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 459 · prototype

```
FInFlags PlainProps::Upgrade::FIn::EnumFlags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-307010"></a>

## PlainProps::Upgrade::FIn::Range

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 462 · function

```
TInRange<T,N> PlainProps::Upgrade::FIn::Range(uint16 NumNamed=0) const
```

AST · строки 462–462

```
462 Возвращает TInRange<T, N>(*this, NumNamed)
```

<a id="sym-307011"></a>

## PlainProps::Upgrade::FIn::Bools

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 463 · function

```
TInRange<bool> PlainProps::Upgrade::FIn::Bools() const
```

AST · строки 463–463

```
463 Возвращает Range<bool>()
```

<a id="sym-307012"></a>

## PlainProps::Upgrade::FIn::U8s

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 464 · function

```
TInRange<uint8> PlainProps::Upgrade::FIn::U8s() const
```

AST · строки 464–464

```
464 Возвращает Range<uint8>()
```

<a id="sym-307013"></a>

## PlainProps::Upgrade::FIn::S32s

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 465 · function

```
TInRange<int32> PlainProps::Upgrade::FIn::S32s() const
```

AST · строки 465–465

```
465 Возвращает Range<int32>()
```

<a id="sym-307014"></a>

## PlainProps::Upgrade::FIn::F32s

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 466 · function

```
TInRange<float> PlainProps::Upgrade::FIn::F32s() const
```

AST · строки 466–466

```
466 Возвращает Range<float>()
```

<a id="sym-307015"></a>

## PlainProps::Upgrade::FIn::C8s

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 467 · function

```
TInRange<char8_t> PlainProps::Upgrade::FIn::C8s() const
```

AST · строки 467–467

```
467 Возвращает Range<char8_t>()
```

<a id="sym-307016"></a>

## PlainProps::Upgrade::FIn::Str

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 468 · function

```
TInRange<char8_t> PlainProps::Upgrade::FIn::Str() const
```

AST · строки 468–468

```
468 Возвращает Range<char8_t>()
```

<a id="sym-307017"></a>

## PlainProps::Upgrade::FIn::Structs

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 469 · function

```
TInRange<FInStruct> PlainProps::Upgrade::FIn::Structs() const
```

AST · строки 469–469

```
469 Возвращает Range<FInStruct>()
```

<a id="sym-307018"></a>

## PlainProps::Upgrade::FIn::StructsMembers

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 470 · function

```
TInRange<FInMembers> PlainProps::Upgrade::FIn::StructsMembers(uint16 NumNamed) const
```

AST · строки 470–470

```
470 Возвращает Range<FInMembers>(NumNamed)
```

<a id="sym-307019"></a>

## PlainProps::Upgrade::FIn::Enums

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 471 · function

```
TInRange<FInEnum> PlainProps::Upgrade::FIn::Enums() const
```

AST · строки 471–471

```
471 Возвращает Range<FInEnum>()
```

<a id="sym-307020"></a>

## PlainProps::Upgrade::FIn::Enumerators

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 472 · function

```
TInRange<FInEnumerator> PlainProps::Upgrade::FIn::Enumerators(uint16 NumNamed) const
```

AST · строки 472–472

```
472 Возвращает Range<FInEnumerator>(NumNamed)
```

<a id="sym-307021"></a>

## PlainProps::Upgrade::FIn::EnumsFlags

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 473 · function

```
TInRange<FInFlags> PlainProps::Upgrade::FIn::EnumsFlags(uint16 NumNamed) const
```

AST · строки 473–473

```
473 Возвращает Range<FInFlags>(NumNamed)
```

<a id="sym-307022"></a>

## PlainProps::Upgrade::FIn::OptBool

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 475 · function

```
TOptional<bool> PlainProps::Upgrade::FIn::OptBool() const
```

AST · строки 475–475

```
475 Возвращает AsOpt<bool>()
```

<a id="sym-307023"></a>

## PlainProps::Upgrade::FIn::OptS32

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 476 · function

```
TOptional<int32> PlainProps::Upgrade::FIn::OptS32() const
```

AST · строки 476–476

```
476 Возвращает AsOpt<int32>()
```

<a id="sym-307024"></a>

## PlainProps::Upgrade::FIn::OptU32

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 477 · function

```
TOptional<uint32> PlainProps::Upgrade::FIn::OptU32() const
```

AST · строки 477–477

```
477 Возвращает AsOpt<uint32>()
```

<a id="sym-307025"></a>

## PlainProps::Upgrade::FIn::OptU64

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 478 · function

```
TOptional<uint64> PlainProps::Upgrade::FIn::OptU64() const
```

AST · строки 478–478

```
478 Возвращает AsOpt<uint64>()
```

<a id="sym-307026"></a>

## PlainProps::Upgrade::FIn::OptF32

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 479 · function

```
TOptional<float> PlainProps::Upgrade::FIn::OptF32() const
```

AST · строки 479–479

```
479 Возвращает AsOpt<float>()
```

<a id="sym-307027"></a>

## PlainProps::Upgrade::FIn::OptStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 480 · prototype

```
FInStruct PlainProps::Upgrade::FIn::OptStruct() const
```

[Разбор связанной реализации](symbols-0306.md#sym-305417)

<a id="sym-307028"></a>

## PlainProps::Upgrade::FIn::As

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 484 · function

```
T PlainProps::Upgrade::FIn::As() const
```

AST · строки 484–489

```
486 Вызывает check(Type.Compare(ReflectLoose<T>))
487 Вызывает check(Value)
488 Возвращает ArithmeticCast<T>(Value.Data.Arithmetic)
```

<a id="sym-307029"></a>

## PlainProps::Upgrade::FIn::AsOpt

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 492 · function

```
TOptional<T> PlainProps::Upgrade::FIn::AsOpt() const
```

AST · строки 492–497

```
494 Вызывает check(Type.Compare(ReflectLoose<T>))
495 Вызывает check(IsOptional())
496 Возвращает Value ? TOptional<T>(ArithmeticCast<T>(Value.Data.Arithmetic)) : NullOpt
```

<a id="sym-307030"></a>

## PlainProps::Upgrade::FInMembers::operator []

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 520 · function

```
FIn PlainProps::Upgrade::FInMembers::operator [](uint32 Idx) const
```

AST · строки 520–520

```
520 Вызывает check(Idx < Value.Meta.Num)
520 Возвращает FIn(Value.Data.Struct.Loose[Idx])
```

<a id="sym-307031"></a>

## PlainProps::Upgrade::FInEnum::FInEnum

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 530 · function

```
PlainProps::Upgrade::FInEnum::FInEnum(FLooseType T,FEnumeratorData V)
```

AST · строки 530–530

```
530 Инициализирует — : Type(T), Value(V)
530 Пустое тело функции.
```

<a id="sym-307032"></a>

## PlainProps::Upgrade::FInEnumerator::FInEnumerator

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 541 · function

```
PlainProps::Upgrade::FInEnumerator::FInEnumerator(FEnumeratorIndex N,uint16 Max)
```

AST · строки 541–541

```
541 Инициализирует — : Name(N)
541 Вызывает check(Name.Index < Max)
```

<a id="sym-307033"></a>

## PlainProps::Upgrade::FInEnumerator::GetIndex

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 542 · function

```
uint16 PlainProps::Upgrade::FInEnumerator::GetIndex() const
```

AST · строки 542–542

```
542 Возвращает Name.Index
```

<a id="sym-307034"></a>

## PlainProps::Upgrade::FInFlags::FInFlags

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 553 · function

```
PlainProps::Upgrade::FInFlags::FInFlags(FEnumeratorIndexSet InFlags,uint32 NumNamedFlags)
```

AST · строки 553–553

```
553 Инициализирует — : Flags(InFlags), Max(NumNamedFlags)
553 Пустое тело функции.
```

<a id="sym-307035"></a>

## PlainProps::Upgrade::FInFlags::GetIndices

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 554 · prototype

```
uint64 PlainProps::Upgrade::FInFlags::GetIndices() const
```

Реализация для этой записи пока не установлена.

<a id="sym-307036"></a>

## PlainProps::Upgrade::FInFlags::IsSet

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 555 · prototype

```
bool PlainProps::Upgrade::FInFlags::IsSet(uint32 Index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-307037"></a>

## PlainProps::Upgrade::TOut::TOut

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 565 · function

```
PlainProps::Upgrade::TOut::TOut(FLooseType Type,FLooseValue & Value UE_LIFETIMEBOUND)
```

AST · строки 565–569

```
566 Инициализирует — : Out(Value)
568 Вызывает check(Type.Compare(ReflectLoose<T>))
```

<a id="sym-307038"></a>

## PlainProps::Upgrade::TOut::operator =

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 571 · function

```
void PlainProps::Upgrade::TOut::operator =(T In)
```

AST · строки 571–576

```
574 Записывает в Out.Meta.IsSet значение 1
575 Записывает в Out.Data.Arithmetic значение ValueCast(In)
```

<a id="sym-307039"></a>

## PlainProps::Upgrade::TOut::operator =

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 578 · function

```
void PlainProps::Upgrade::TOut::operator =(TOptional<T> In)
```

AST · строки 578–582

```
580 Записывает в Out.Meta.IsSet значение !!In
581 Записывает в Out.Data.Arithmetic значение ValueCast(In.Get(T{}))
```

<a id="sym-307040"></a>

## PlainProps::Upgrade::FOut::FOut

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 588 · prototype

```
PlainProps::Upgrade::FOut::FOut(FOut &&)
```

Явное объявление · строки 588–588

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-307041"></a>

## PlainProps::Upgrade::FOut::FOut

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 589 · prototype

```
PlainProps::Upgrade::FOut::FOut(const FOut &)
```

Явное объявление · строки 589–589

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-307042"></a>

## PlainProps::Upgrade::FOut::FOut

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 590 · prototype

```
PlainProps::Upgrade::FOut::FOut(FOutParameter Parameter)
```

[Разбор связанной реализации](symbols-0306.md#sym-305421)

<a id="sym-307043"></a>

## PlainProps::Upgrade::FOut::FOut

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 591 · prototype

```
PlainProps::Upgrade::FOut::FOut(FOutParameter Parameter,FOut * StructMembers)
```

[Разбор связанной реализации](symbols-0306.md#sym-305422)

<a id="sym-307044"></a>

## PlainProps::Upgrade::FOut::operator =

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 592 · prototype

```
FOut & PlainProps::Upgrade::FOut::operator =(FOut &&)
```

Явное объявление · строки 592–592

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-307045"></a>

## PlainProps::Upgrade::FOut::operator =

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 593 · prototype

```
FOut & PlainProps::Upgrade::FOut::operator =(const FOut &)
```

Явное объявление · строки 593–593

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-307046"></a>

## PlainProps::Upgrade::FOut::Bool

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 595 · function

```
TOut<bool> PlainProps::Upgrade::FOut::Bool()
```

AST · строки 595–595

```
595 Возвращает { Type, Value }
```

<a id="sym-307047"></a>

## PlainProps::Upgrade::FOut::S32

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 596 · function

```
TOut<int32> PlainProps::Upgrade::FOut::S32()
```

AST · строки 596–596

```
596 Возвращает { Type, Value }
```

<a id="sym-307048"></a>

## PlainProps::Upgrade::FOut::U32

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 597 · function

```
TOut<uint32> PlainProps::Upgrade::FOut::U32()
```

AST · строки 597–597

```
597 Возвращает { Type, Value }
```

<a id="sym-307049"></a>

## PlainProps::Upgrade::FOut::U64

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 598 · function

```
TOut<uint64> PlainProps::Upgrade::FOut::U64()
```

AST · строки 598–598

```
598 Возвращает { Type, Value }
```

<a id="sym-307050"></a>

## PlainProps::Upgrade::FOut::F32

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 599 · function

```
TOut<float> PlainProps::Upgrade::FOut::F32()
```

AST · строки 599–599

```
599 Возвращает { Type, Value }
```

<a id="sym-307051"></a>

## PlainProps::Upgrade::FOut::Char

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 600 · function

```
TOut<char8_t> PlainProps::Upgrade::FOut::Char()
```

AST · строки 600–600

```
600 Возвращает { Type, Value }
```

<a id="sym-307052"></a>

## PlainProps::Upgrade::FOut::C8

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 601 · function

```
TOut<char8_t> PlainProps::Upgrade::FOut::C8()
```

AST · строки 601–601

```
601 Возвращает { Type, Value }
```

<a id="sym-307053"></a>

## PlainProps::Upgrade::FOut::Struct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 603 · prototype

```
FOutStruct PlainProps::Upgrade::FOut::Struct()
```

[Разбор связанной реализации](symbols-0306.md#sym-305424)

<a id="sym-307054"></a>

## PlainProps::Upgrade::FOut::StructAny

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 604 · prototype

```
FOutAny PlainProps::Upgrade::FOut::StructAny()
```

Реализация для этой записи пока не установлена.

<a id="sym-307055"></a>

## PlainProps::Upgrade::FOut::StructMembers

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 605 · prototype

```
FOutMembers PlainProps::Upgrade::FOut::StructMembers()
```

[Разбор связанной реализации](symbols-0306.md#sym-305425)

<a id="sym-307056"></a>

## PlainProps::Upgrade::FOut::Enum

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 607 · prototype

```
FOutEnum PlainProps::Upgrade::FOut::Enum()
```

Реализация для этой записи пока не установлена.

<a id="sym-307057"></a>

## PlainProps::Upgrade::FOut::Enumerator

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 608 · prototype

```
FOutEnumerator PlainProps::Upgrade::FOut::Enumerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-307058"></a>

## PlainProps::Upgrade::FOut::EnumFlags

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 609 · prototype

```
FOutFlags PlainProps::Upgrade::FOut::EnumFlags()
```

[Разбор связанной реализации](symbols-0306.md#sym-305423)

<a id="sym-307059"></a>

## PlainProps::Upgrade::FOut::Range

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 612 · function

```
TOutRange<T,N> PlainProps::Upgrade::FOut::Range(uint16 NumNamed=0)
```

AST · строки 612–612

```
612 Возвращает TOutRange<T, N>(*this, NumNamed)
```

<a id="sym-307060"></a>

## PlainProps::Upgrade::FOut::Bools

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 614 · function

```
TOutRange<FOutBoolItem> PlainProps::Upgrade::FOut::Bools()
```

AST · строки 614–614

```
614 Возвращает Range<FOutBoolItem>()
```

<a id="sym-307061"></a>

## PlainProps::Upgrade::FOut::U8s

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 615 · function

```
TOutRange<uint8> PlainProps::Upgrade::FOut::U8s()
```

AST · строки 615–615

```
615 Возвращает Range<uint8>()
```

<a id="sym-307062"></a>

## PlainProps::Upgrade::FOut::S32s

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 616 · function

```
TOutRange<int32> PlainProps::Upgrade::FOut::S32s()
```

AST · строки 616–616

```
616 Возвращает Range<int32>()
```

<a id="sym-307063"></a>

## PlainProps::Upgrade::FOut::F32s

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 617 · function

```
TOutRange<float> PlainProps::Upgrade::FOut::F32s()
```

AST · строки 617–617

```
617 Возвращает Range<float>()
```

<a id="sym-307064"></a>

## PlainProps::Upgrade::FOut::C8s

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 618 · function

```
TOutRange<char8_t> PlainProps::Upgrade::FOut::C8s()
```

AST · строки 618–618

```
618 Возвращает Range<char8_t>()
```

<a id="sym-307065"></a>

## PlainProps::Upgrade::FOut::Str

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 619 · function

```
TOutRange<char8_t> PlainProps::Upgrade::FOut::Str()
```

AST · строки 619–619

```
619 Возвращает Range<char8_t>()
```

<a id="sym-307066"></a>

## PlainProps::Upgrade::FOut::Structs

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 620 · function

```
TOutRange<FOutStruct> PlainProps::Upgrade::FOut::Structs()
```

AST · строки 620–620

```
620 Возвращает Range<FOutStruct>()
```

<a id="sym-307067"></a>

## PlainProps::Upgrade::FOut::StructsAny

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 621 · function

```
TOutRange<FOutAny> PlainProps::Upgrade::FOut::StructsAny()
```

AST · строки 621–621

```
621 Возвращает Range<FOutAny>()
```

<a id="sym-307068"></a>

## PlainProps::Upgrade::FOut::StructsMembers

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 622 · function

```
TOutRange<FOutMembers> PlainProps::Upgrade::FOut::StructsMembers(uint16 NumNamed)
```

AST · строки 622–622

```
622 Возвращает Range<FOutMembers>(NumNamed)
```

<a id="sym-307069"></a>

## PlainProps::Upgrade::FOut::Enums

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 623 · function

```
TOutRange<FOutEnumItem> PlainProps::Upgrade::FOut::Enums()
```

AST · строки 623–623

```
623 Возвращает Range<FOutEnumItem>()
```

<a id="sym-307070"></a>

## PlainProps::Upgrade::FOut::Enumerators

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 624 · function

```
TOutRange<FOutEnumeratorItem> PlainProps::Upgrade::FOut::Enumerators(uint16 NumNamed)
```

AST · строки 624–624

```
624 Возвращает Range<FOutEnumeratorItem>(NumNamed)
```

<a id="sym-307071"></a>

## PlainProps::Upgrade::FOut::EnumsFlags

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 625 · function

```
TOutRange<FOutFlagsItem> PlainProps::Upgrade::FOut::EnumsFlags(uint16 NumNamed)
```

AST · строки 625–625

```
625 Возвращает Range<FOutFlagsItem>(NumNamed)
```

<a id="sym-307072"></a>

## PlainProps::Upgrade::FOutStruct::FOutStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 638 · function

```
PlainProps::Upgrade::FOutStruct::FOutStruct(FLooseType Type,FLooseValue & Out)
```

AST · строки 638–638

```
638 Инициализирует — : FOutMember{Type, Out}
638 Пустое тело функции.
```

<a id="sym-307073"></a>

## PlainProps::Upgrade::FOutStruct::operator =

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 639 · prototype

```
void PlainProps::Upgrade::FOutStruct::operator =(FInStruct In)
```

[Разбор связанной реализации](symbols-0306.md#sym-305426)

<a id="sym-307074"></a>

## PlainProps::Upgrade::FOutAny::FOutAny

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 646 · function

```
PlainProps::Upgrade::FOutAny::FOutAny(FLooseType Type,FLooseValue & Out,FLooseMember & InOwner)
```

AST · строки 646–646

```
646 Инициализирует — : FOutMember{Type, Out}, Owner(InOwner)
646 Пустое тело функции.
```

<a id="sym-307075"></a>

## PlainProps::Upgrade::FOutAny::operator =

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 647 · prototype

```
void PlainProps::Upgrade::FOutAny::operator =(FInStruct In)
```

[Разбор связанной реализации](symbols-0306.md#sym-305427)

<a id="sym-307076"></a>

## PlainProps::Upgrade::FOutMembers::FOutMembers

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 652 · function

```
PlainProps::Upgrade::FOutMembers::FOutMembers(FLooseType Type,FLooseValue & Out)
```

AST · строки 652–652

```
652 Инициализирует — : FOutMember{Type, Out}
652 Пустое тело функции.
```

<a id="sym-307077"></a>

## PlainProps::Upgrade::FOutMembers::operator []

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 653 · function

```
FOut & PlainProps::Upgrade::FOutMembers::operator [](uint32 Idx)
```

Границы Ctags · строки 653–653

```
653 Вызывает check(Idx < Value.Meta.Num)
653 Возвращает static_cast<FOut&>(Value.Data.Struct.Loose[Idx])
```

<a id="sym-307078"></a>

## PlainProps::Upgrade::FOutEnum::FOutEnum

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 658 · function

```
PlainProps::Upgrade::FOutEnum::FOutEnum(FLooseType Type,FLooseValue & Out)
```

AST · строки 658–658

```
658 Инициализирует — : FOutMember{Type, Out}
658 Пустое тело функции.
```

<a id="sym-307079"></a>

## PlainProps::Upgrade::FOutEnum::operator =

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 659 · prototype

```
void PlainProps::Upgrade::FOutEnum::operator =(FInEnum In)
```

[Разбор связанной реализации](symbols-0306.md#sym-305428)

<a id="sym-307080"></a>

## PlainProps::Upgrade::FOutEnumerator::FOutEnumerator

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 664 · function

```
PlainProps::Upgrade::FOutEnumerator::FOutEnumerator(FLooseType Type,FLooseValue & Out)
```

AST · строки 664–664

```
664 Инициализирует — : FOutMember{Type, Out}
664 Пустое тело функции.
```

<a id="sym-307081"></a>

## PlainProps::Upgrade::FOutEnumerator::operator =

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 665 · prototype

```
void PlainProps::Upgrade::FOutEnumerator::operator =(uint16 Index)
```

Реализация для этой записи пока не установлена.

<a id="sym-307082"></a>

## PlainProps::Upgrade::FOutFlag::FOutFlag

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 673 · function

```
PlainProps::Upgrade::FOutFlag::FOutFlag(FLooseValue & O,uint32 I)
```

AST · строки 673–673

```
673 Инициализирует — : Out(O), Idx(I)
673 Вызывает check(Idx < Out.Meta.Num)
```

<a id="sym-307083"></a>

## PlainProps::Upgrade::FOutFlag::operator =

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 674 · prototype

```
void PlainProps::Upgrade::FOutFlag::operator =(bool bValue)
```

[Разбор связанной реализации](symbols-0306.md#sym-305429)

<a id="sym-307084"></a>

## PlainProps::Upgrade::FOutFlag::operator =

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 675 · prototype

```
void PlainProps::Upgrade::FOutFlag::operator =(TOptional<bool> bValue)
```

[Разбор связанной реализации](symbols-0306.md#sym-305430)

<a id="sym-307085"></a>

## PlainProps::Upgrade::FOutFlags::FOutFlags

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 680 · function

```
PlainProps::Upgrade::FOutFlags::FOutFlags(FLooseType Type,FLooseValue & Out)
```

AST · строки 680–680

```
680 Инициализирует — : FOutMember{Type, Out}
680 Пустое тело функции.
```

<a id="sym-307086"></a>

## PlainProps::Upgrade::FOutFlags::operator []

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 682 · function

```
FOutFlag PlainProps::Upgrade::FOutFlags::operator [](uint32 Idx)
```

Возвращает результат FOutFlag с аргументами Value, Idx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 682–682

```
682 Возвращает FOutFlag(Value, Idx)
```

<a id="sym-307087"></a>

## PlainProps::Upgrade::FOutFlags::operator =

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 684 · prototype

```
void PlainProps::Upgrade::FOutFlags::operator =(uint64 Indices)
```

Комментарий исходника

```
@param Indices bitset in NameFlags order
```

<a id="sym-307088"></a>

## PlainProps::Upgrade::FOutBoolItem::FOutBoolItem

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 694 · function

```
PlainProps::Upgrade::FOutBoolItem::FOutBoolItem(uint8 & Byte,uint8 InMask)
```

AST · строки 694–694

```
694 Инициализирует — : Out(Byte), Mask(InMask)
694 Пустое тело функции.
```

<a id="sym-307089"></a>

## PlainProps::Upgrade::FOutBoolItem::operator =

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 695 · prototype

```
void PlainProps::Upgrade::FOutBoolItem::operator =(bool bValue)
```

[Разбор связанной реализации](symbols-0306.md#sym-305431)

<a id="sym-307090"></a>

## PlainProps::Upgrade::FOutEnumItem::FOutEnumItem

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 703 · function

```
PlainProps::Upgrade::FOutEnumItem::FOutEnumItem(FLooseType T,FEnumeratorData & D)
```

AST · строки 703–703

```
703 Инициализирует — : Out(D), Type(T)
703 Пустое тело функции.
```

<a id="sym-307091"></a>

## PlainProps::Upgrade::FOutEnumItem::operator =

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 704 · prototype

```
void PlainProps::Upgrade::FOutEnumItem::operator =(FInEnum In)
```

[Разбор связанной реализации](symbols-0306.md#sym-305433)

<a id="sym-307092"></a>

## PlainProps::Upgrade::FOutEnumeratorItem::FOutEnumeratorItem

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 712 · function

```
PlainProps::Upgrade::FOutEnumeratorItem::FOutEnumeratorItem(FEnumeratorIndex & Name,uint32 InMax)
```

AST · строки 712–712

```
712 Инициализирует — : Out(Name), Max(InMax)
712 Пустое тело функции.
```

<a id="sym-307093"></a>

## PlainProps::Upgrade::FOutEnumeratorItem::operator =

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 713 · prototype

```
void PlainProps::Upgrade::FOutEnumeratorItem::operator =(uint16 Index)
```

[Разбор связанной реализации](symbols-0306.md#sym-305434)

<a id="sym-307094"></a>

## PlainProps::Upgrade::FOutFlagItem::FOutFlagItem

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 721 · function

```
PlainProps::Upgrade::FOutFlagItem::FOutFlagItem(FEnumeratorIndexSet & O,uint32 InIdx)
```

AST · строки 721–721

```
721 Инициализирует — : Out(O), Idx(InIdx)
721 Пустое тело функции.
```

<a id="sym-307095"></a>

## PlainProps::Upgrade::FOutFlagItem::operator =

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 722 · prototype

```
void PlainProps::Upgrade::FOutFlagItem::operator =(bool bValue)
```

[Разбор связанной реализации](symbols-0306.md#sym-305435)

<a id="sym-307096"></a>

## PlainProps::Upgrade::FOutFlagsItem::FOutFlagsItem

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 730 · function

```
PlainProps::Upgrade::FOutFlagsItem::FOutFlagsItem(FEnumeratorIndexSet & Flags,uint32 InMax)
```

AST · строки 730–730

```
730 Инициализирует — : Out(Flags), Max(InMax)
730 Пустое тело функции.
```

<a id="sym-307097"></a>

## PlainProps::Upgrade::FOutFlagsItem::operator []

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 732 · function

```
FOutFlagItem PlainProps::Upgrade::FOutFlagsItem::operator [](uint32 Index)
```

AST · строки 732–732

```
732 Вызывает check(Index < Max)
732 Возвращает FOutFlagItem(Out, Index)
```

<a id="sym-307098"></a>

## PlainProps::Upgrade::FOutFlagsItem::operator =

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 734 · prototype

```
void PlainProps::Upgrade::FOutFlagsItem::operator =(uint64 Indices)
```

[Разбор связанной реализации](symbols-0306.md#sym-305436)

Комментарий исходника

```
@param Indices bitset in NameFlags order
```

<a id="sym-307099"></a>

## PlainProps::Upgrade::FInBoolIt::FInBoolIt

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 741 · function

```
PlainProps::Upgrade::FInBoolIt::FInBoolIt(FItems Items,uint64 Idx)
```

AST · строки 741–741

```
741 Инициализирует — : FBoolRangeIterator(static_cast<const uint8*>(Items.Value.Data.Arithmetics.Source), Idx)
741 Пустое тело функции.
```

<a id="sym-307100"></a>

## PlainProps::Upgrade::FOutBoolIt::Increment

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 748 · prototype

```
void PlainProps::Upgrade::FOutBoolIt::Increment()
```

[Разбор связанной реализации](symbols-0306.md#sym-305432)

<a id="sym-307101"></a>

## PlainProps::Upgrade::FOutBoolIt::FOutBoolIt

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 750 · function

```
PlainProps::Upgrade::FOutBoolIt::FOutBoolIt(FItems Items,uint64 Idx)
```

AST · строки 750–753

```
751 Инициализирует — : Byte(static_cast<uint8*>(Items.Value.Data.Arithmetics.Loose) + Idx / 8) , Mask(1u << (Idx % 8))
753 Пустое тело функции.
```

<a id="sym-307102"></a>

## PlainProps::Upgrade::FOutBoolIt::operator *

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 755 · function

```
FOutBoolItem PlainProps::Upgrade::FOutBoolIt::operator *() const
```

Возвращает результат FOutBoolItem с аргументами *Byte, Mask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 755–755

```
755 Возвращает FOutBoolItem(*Byte, Mask)
```

<a id="sym-307103"></a>

## PlainProps::Upgrade::FOutBoolIt::operator ==

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 756 · prototype

```
bool PlainProps::Upgrade::FOutBoolIt::operator ==(const FOutBoolIt & Rhs) const
```

Явное объявление · строки 756–756

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-307104"></a>

## PlainProps::Upgrade::FOutBoolIt::operator !=

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 757 · prototype

```
bool PlainProps::Upgrade::FOutBoolIt::operator !=(const FOutBoolIt & Rhs) const
```

Явное объявление · строки 757–757

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-307105"></a>

## PlainProps::Upgrade::FOutBoolIt::operator ++

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 758 · function

```
FOutBoolIt & PlainProps::Upgrade::FOutBoolIt::operator ++()
```

Границы Ctags · строки 758–758

```
758 Вызывает Increment()
758 Возвращает *this
```

<a id="sym-307106"></a>

## PlainProps::Upgrade::TInArithmeticIt::TInArithmeticIt

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 766 · function

```
PlainProps::Upgrade::TInArithmeticIt::TInArithmeticIt(FItems Items,uint64 Idx)
```

AST · строки 766–766

```
766 Инициализирует — : Ptr(static_cast<const T*>(Items.Value.Data.Arithmetics.Source) + Idx)
766 Пустое тело функции.
```

<a id="sym-307107"></a>

## PlainProps::Upgrade::TInArithmeticIt::operator *

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 767 · function

```
T PlainProps::Upgrade::TInArithmeticIt::operator *()
```

AST · строки 767–767

```
767 Возвращает *Ptr
```

<a id="sym-307108"></a>

## PlainProps::Upgrade::TInArithmeticIt::operator ++

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 768 · function

```
TInArithmeticIt & PlainProps::Upgrade::TInArithmeticIt::operator ++()
```

Границы Ctags · строки 768–768

```
768 Операция — ++Ptr
768 Возвращает *this
```

<a id="sym-307109"></a>

## PlainProps::Upgrade::TInArithmeticIt::operator !=

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 769 · function

```
bool PlainProps::Upgrade::TInArithmeticIt::operator !=(TInArithmeticIt O) const
```

Результат определяет оператор != для левого операнда Ptr и правого операнда O.Ptr.

AST · строки 769–769

```
769 Возвращает Ptr != O.Ptr
```

<a id="sym-307110"></a>

## PlainProps::Upgrade::TOutArithmeticIt::TOutArithmeticIt

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 777 · function

```
PlainProps::Upgrade::TOutArithmeticIt::TOutArithmeticIt(FItems Items,uint64 Idx)
```

AST · строки 777–777

```
777 Инициализирует — : Ptr(static_cast<T*>(Items.Value.Data.Arithmetics.Loose) + Idx)
777 Пустое тело функции.
```

<a id="sym-307111"></a>

## PlainProps::Upgrade::TOutArithmeticIt::operator *

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 778 · function

```
T & PlainProps::Upgrade::TOutArithmeticIt::operator *()
```

Границы Ctags · строки 778–778

```
778 Возвращает *Ptr
```

<a id="sym-307112"></a>

## PlainProps::Upgrade::TOutArithmeticIt::operator ++

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 779 · function

```
TOutArithmeticIt & PlainProps::Upgrade::TOutArithmeticIt::operator ++()
```

Границы Ctags · строки 779–779

```
779 Операция — ++Ptr
779 Возвращает *this
```

<a id="sym-307113"></a>

## PlainProps::Upgrade::TOutArithmeticIt::operator !=

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 780 · function

```
bool PlainProps::Upgrade::TOutArithmeticIt::operator !=(TOutArithmeticIt O) const
```

Результат определяет оператор != для левого операнда Ptr и правого операнда O.Ptr.

AST · строки 780–780

```
780 Возвращает Ptr != O.Ptr
```

<a id="sym-307114"></a>

## PlainProps::Upgrade::TItemIt::operator ++

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 787 · function

```
TItemIt & PlainProps::Upgrade::TItemIt::operator ++()
```

Границы Ctags · строки 787–787

```
787 Операция — ++It
787 Возвращает *this
```

<a id="sym-307115"></a>

## PlainProps::Upgrade::TItemIt::operator !=

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 788 · function

```
bool PlainProps::Upgrade::TItemIt::operator !=(TItemIt O) const
```

Результат определяет оператор != для левого операнда It и правого операнда O.It.

AST · строки 788–788

```
788 Возвращает It != O.It
```

<a id="sym-307116"></a>

## PlainProps::Upgrade::TItemIt::TItemIt

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 790 · function

```
PlainProps::Upgrade::TItemIt::TItemIt(FItems Items,ValueType * Value)
```

AST · строки 790–790

```
790 Инициализирует — : Type(Items.Type), NumNamed(Items.NumNamed), It(Value)
790 Пустое тело функции.
```

<a id="sym-307117"></a>

## PlainProps::Upgrade::FInStructIt::FInStructIt

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 799 · function

```
PlainProps::Upgrade::FInStructIt::FInStructIt(FItems Items,uint64 Idx)
```

AST · строки 799–799

```
799 Инициализирует — : TItemIt(Items, Items.Value.Data.Structs.Loose + Idx)
799 Вызывает checkSlow(Type.IsStruct() && NumNamed == 0)
```

<a id="sym-307118"></a>

## PlainProps::Upgrade::FInStructIt::operator *

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 800 · function

```
FInStruct PlainProps::Upgrade::FInStructIt::operator *() const
```

Возвращает результат FInStruct с аргументами Type, *It. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 800–800

```
800 Возвращает FInStruct(Type, *It)
```

<a id="sym-307119"></a>

## PlainProps::Upgrade::FOutStructIt::FOutStructIt

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 805 · function

```
PlainProps::Upgrade::FOutStructIt::FOutStructIt(FItems Items,uint64 Idx)
```

AST · строки 805–805

```
805 Инициализирует — : TItemIt(Items, Items.Value.Data.Structs.Loose + Idx)
805 Вызывает checkSlow(Type.IsStruct() && NumNamed == 0)
```

<a id="sym-307120"></a>

## PlainProps::Upgrade::FOutStructIt::operator *

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 806 · function

```
FOutStruct PlainProps::Upgrade::FOutStructIt::operator *() const
```

Возвращает результат FOutStruct с аргументами Type, *It. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 806–806

```
806 Возвращает FOutStruct(Type, *It)
```

<a id="sym-307121"></a>

## PlainProps::Upgrade::FInAnyIt::FInAnyIt

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 811 · function

```
PlainProps::Upgrade::FInAnyIt::FInAnyIt(FItems Items,uint64 Idx)
```

AST · строки 811–811

```
811 Инициализирует — : TItemIt(Items, Items.Value.Data.Structs.Loose + Idx)
811 Пустое тело функции.
```

<a id="sym-307122"></a>

## PlainProps::Upgrade::FInAnyIt::operator *

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 812 · function

```
FInAny PlainProps::Upgrade::FInAnyIt::operator *() const
```

Возвращает результат FInAny с аргументами Type, *It. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 812–812

```
812 Возвращает FInAny(Type, *It)
```

<a id="sym-307123"></a>

## PlainProps::Upgrade::FOutAnyIt::FOutAnyIt

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 817 · function

```
PlainProps::Upgrade::FOutAnyIt::FOutAnyIt(FOutItems Items,uint64 Idx)
```

AST · строки 817–817

```
817 Инициализирует — : TItemIt(Items, Items.Value.Data.Structs.Loose + Idx), Owner(Items.Owner)
817 Вызывает checkSlow(Type.IsStruct() && NumNamed == 0)
```

<a id="sym-307124"></a>

## PlainProps::Upgrade::FOutAnyIt::operator *

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 818 · function

```
FOutAny PlainProps::Upgrade::FOutAnyIt::operator *() const
```

Возвращает результат FOutAny с аргументами Type, *It, Owner. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 818–818

```
818 Возвращает FOutAny(Type, *It, Owner)
```

<a id="sym-307125"></a>

## PlainProps::Upgrade::FInMemberIt::FInMemberIt

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 825 · function

```
PlainProps::Upgrade::FInMemberIt::FInMemberIt(FItems Items,uint64 Idx)
```

AST · строки 825–825

```
825 Инициализирует — : TItemIt(Items, Items.Value.Data.Structs.Loose + Idx)
825 Вызывает checkSlow(Type.IsStruct() && NumNamed > 0)
```

<a id="sym-307126"></a>

## PlainProps::Upgrade::FInMemberIt::operator *

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 826 · function

```
FInMembers PlainProps::Upgrade::FInMemberIt::operator *() const
```

Возвращает результат FInMembers с аргументами Type, *It. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 826–826

```
826 Возвращает FInMembers(Type, *It)
```

<a id="sym-307127"></a>

## PlainProps::Upgrade::FOutMemberIt::FOutMemberIt

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 831 · function

```
PlainProps::Upgrade::FOutMemberIt::FOutMemberIt(FItems Items,uint64 Idx)
```

AST · строки 831–831

```
831 Инициализирует — : TItemIt(Items, Items.Value.Data.Structs.Loose + Idx)
831 Вызывает checkSlow(Type.IsStruct() && NumNamed > 0)
```

<a id="sym-307128"></a>

## PlainProps::Upgrade::FOutMemberIt::operator *

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 832 · function

```
FOutMembers PlainProps::Upgrade::FOutMemberIt::operator *() const
```

Возвращает результат FOutMembers с аргументами Type, *It. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 832–832

```
832 Возвращает FOutMembers(Type, *It)
```

<a id="sym-307129"></a>

## PlainProps::Upgrade::FInEnumIt::FInEnumIt

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 837 · function

```
PlainProps::Upgrade::FInEnumIt::FInEnumIt(FItems Items,uint64 Idx)
```

AST · строки 837–837

```
837 Инициализирует — : TItemIt(Items, Items.Value.Data.Enums.Loose + Idx)
837 Вызывает checkSlow(Type.IsEnum() && NumNamed == 0)
```

<a id="sym-307130"></a>

## PlainProps::Upgrade::FInEnumIt::operator *

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 838 · function

```
FInEnum PlainProps::Upgrade::FInEnumIt::operator *() const
```

Возвращает результат FInEnum с аргументами Type, It->Enumerator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 838–838

```
838 Возвращает FInEnum(Type, It->Enumerator)
```

<a id="sym-307131"></a>

## PlainProps::Upgrade::FOutEnumIt::FOutEnumIt

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 843 · function

```
PlainProps::Upgrade::FOutEnumIt::FOutEnumIt(FItems Items,uint64 Idx)
```

AST · строки 843–843

```
843 Инициализирует — : TItemIt(Items, Items.Value.Data.Enums.Loose + Idx)
843 Вызывает checkSlow(Type.IsEnum() && NumNamed == 0)
```

<a id="sym-307132"></a>

## PlainProps::Upgrade::FOutEnumIt::operator *

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 844 · function

```
FOutEnumItem PlainProps::Upgrade::FOutEnumIt::operator *() const
```

Возвращает результат FOutEnumItem с аргументами Type, It->Enumerator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 844–844

```
844 Возвращает FOutEnumItem(Type, It->Enumerator)
```

<a id="sym-307133"></a>

## PlainProps::Upgrade::FInEnumeratorIt::FInEnumeratorIt

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 849 · function

```
PlainProps::Upgrade::FInEnumeratorIt::FInEnumeratorIt(FItems Items,uint64 Idx)
```

AST · строки 849–849

```
849 Инициализирует — : TItemIt(Items, Items.Value.Data.Enums.Loose + Idx)
849 Вызывает checkSlow(Type.InnermostType == InnermostDecomposedFlatEnum && !Type.IsRange() && NumNamed > 0)
```

<a id="sym-307134"></a>

## PlainProps::Upgrade::FInEnumeratorIt::operator *

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 850 · function

```
FInEnumerator PlainProps::Upgrade::FInEnumeratorIt::operator *() const
```

Возвращает результат FInEnumerator с аргументами It->Decomposed.Flat, NumNamed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 850–850

```
850 Возвращает FInEnumerator(It->Decomposed.Flat, NumNamed)
```

<a id="sym-307135"></a>

## PlainProps::Upgrade::FOutEnumeratorIt::FOutEnumeratorIt

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 855 · function

```
PlainProps::Upgrade::FOutEnumeratorIt::FOutEnumeratorIt(FItems Items,uint64 Idx)
```

AST · строки 855–855

```
855 Инициализирует — : TItemIt(Items, Items.Value.Data.Enums.Loose + Idx)
855 Вызывает checkSlow(Type.InnermostType == InnermostDecomposedFlatEnum && !Type.IsRange() && NumNamed > 0 && NumNamed < 64)
```

<a id="sym-307136"></a>

## PlainProps::Upgrade::FOutEnumeratorIt::operator *

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 856 · function

```
FOutEnumeratorItem PlainProps::Upgrade::FOutEnumeratorIt::operator *() const
```

Возвращает результат FOutEnumeratorItem с аргументами It->Decomposed.Flat, NumNamed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 856–856

```
856 Возвращает FOutEnumeratorItem(It->Decomposed.Flat, NumNamed)
```

<a id="sym-307137"></a>

## PlainProps::Upgrade::FInFlagsIt::FInFlagsIt

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 861 · function

```
PlainProps::Upgrade::FInFlagsIt::FInFlagsIt(FItems Items,uint64 Idx)
```

AST · строки 861–861

```
861 Инициализирует — : TItemIt(Items, Items.Value.Data.Enums.Loose + Idx)
861 Вызывает checkSlow(Type.InnermostType == InnermostDecomposedFlagEnum && !Type.IsRange() && NumNamed > 0 && NumNamed < 64)
```

<a id="sym-307138"></a>

## PlainProps::Upgrade::FInFlagsIt::operator *

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 862 · function

```
FInFlags PlainProps::Upgrade::FInFlagsIt::operator *() const
```

AST · строки 862–862

```
862 Возвращает FInFlags(It->Decomposed.Flags, static_cast<uint8>(NumNamed))
```

<a id="sym-307139"></a>

## PlainProps::Upgrade::FOutFlagsIt::FOutFlagsIt

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 867 · function

```
PlainProps::Upgrade::FOutFlagsIt::FOutFlagsIt(FItems Items,uint64 Idx)
```

AST · строки 867–867

```
867 Инициализирует — : TItemIt(Items, Items.Value.Data.Enums.Loose + Idx)
867 Вызывает checkSlow(Type.InnermostType == InnermostDecomposedFlagEnum && !Type.IsRange() && NumNamed > 0 && NumNamed < 64)
```

<a id="sym-307140"></a>

## PlainProps::Upgrade::FOutFlagsIt::operator *

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 868 · function

```
FOutFlagsItem PlainProps::Upgrade::FOutFlagsIt::operator *() const
```

Возвращает результат FOutFlagsItem с аргументами It->Decomposed.Flags, NumNamed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 868–868

```
868 Возвращает FOutFlagsItem(It->Decomposed.Flags, NumNamed)
```

<a id="sym-307141"></a>

## PlainProps::Upgrade::TInNestedRangeIt::TInNestedRangeIt

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 874 · function

```
PlainProps::Upgrade::TInNestedRangeIt::TInNestedRangeIt(FItems Items,uint64 Idx)
```

AST · строки 874–874

```
874 Инициализирует — : TItemIt(Items, Items.Value.Data.Ranges + Idx)
874 Вызывает checkSlow(Type.NumRanges == N-1)
```

<a id="sym-307142"></a>

## PlainProps::Upgrade::TInNestedRangeIt::operator *

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 875 · function

```
TInItems<T,N-1> PlainProps::Upgrade::TInNestedRangeIt::operator *() const
```

AST · строки 875–875

```
875 Возвращает FItems{ItemOf(Type), *It, NumNamed}
```

<a id="sym-307143"></a>

## PlainProps::Upgrade::TOutNestedRangeIt::TOutNestedRangeIt

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 881 · function

```
PlainProps::Upgrade::TOutNestedRangeIt::TOutNestedRangeIt(FItems Items,uint64 Idx)
```

AST · строки 881–881

```
881 Инициализирует — : TItemIt(Items, Items.Value.Data.Ranges + Idx)
881 Вызывает checkSlow(Type.NumRanges == N-1)
```

<a id="sym-307144"></a>

## PlainProps::Upgrade::TOutNestedRangeIt::operator *

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 882 · function

```
TOutItems<T,N-1> PlainProps::Upgrade::TOutNestedRangeIt::operator *() const
```

AST · строки 882–882

```
882 Возвращает FItems{ItemOf(Type), *It, NumNamed}
```

<a id="sym-307145"></a>

## PlainProps::Upgrade::TOutItems::TOutItems

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 907 · function

```
PlainProps::Upgrade::TOutItems::TOutItems(TOutItems<FOutBoolItem> Super)
```

AST · строки 907–907

```
907 Инициализирует — : TOutItems<FOutBoolItem>(Super)
907 Пустое тело функции.
```

<a id="sym-307146"></a>

## PlainProps::Upgrade::TOutItems::TOutItems

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 908 · function

```
PlainProps::Upgrade::TOutItems::TOutItems(TOutItems<FOutEnumItem> Super)
```

AST · строки 908–908

```
908 Инициализирует — : TOutItems<FOutEnumItem>(Super)
908 Пустое тело функции.
```

<a id="sym-307147"></a>

## PlainProps::Upgrade::TOutItems::TOutItems

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 909 · function

```
PlainProps::Upgrade::TOutItems::TOutItems(TOutItems<FOutEnumeratorItem> Super)
```

AST · строки 909–909

```
909 Инициализирует — : TOutItems<FOutEnumeratorItem>(Super)
909 Пустое тело функции.
```

<a id="sym-307148"></a>

## PlainProps::Upgrade::TOutItems::TOutItems

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 910 · function

```
PlainProps::Upgrade::TOutItems::TOutItems(TOutItems<FOutFlagsItem> Super)
```

AST · строки 910–910

```
910 Инициализирует — : TOutItems<FOutFlagsItem>(Super)
910 Пустое тело функции.
```

<a id="sym-307149"></a>

## PlainProps::Upgrade::IOps::~IOps

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 928 · function

```
PlainProps::Upgrade::IOps::~IOps()
```

AST · строки 928–928

```
928 Пустое тело функции.
```

<a id="sym-307150"></a>

## PlainProps::Upgrade::IOps::NameFlatEnum

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 930 · function

```
FOpaqueEnum PlainProps::Upgrade::IOps::NameFlatEnum(FTypename Enum)
```

AST · строки 930–930

```
930 Возвращает { .Id = NameEnum(Enum), .bFlagMode = false }
```

<a id="sym-307151"></a>

## PlainProps::Upgrade::IOps::NameFlagEnum

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 931 · function

```
FOpaqueEnum PlainProps::Upgrade::IOps::NameFlagEnum(FTypename Enum)
```

AST · строки 931–931

```
931 Возвращает { .Id = NameEnum(Enum), .bFlagMode = true }
```

<a id="sym-307152"></a>

## PlainProps::Upgrade::IOps::NameEnum

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 932 · prototype

```
FEnumId PlainProps::Upgrade::IOps::NameEnum(FTypename Enum)
```

Явное объявление · строки 932–932

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-307153"></a>

## PlainProps::Upgrade::IOps::NameEnumerators

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 933 · prototype

```
FEnumeratorNames PlainProps::Upgrade::IOps::NameEnumerators(FEnumId Enum,std::initializer_list<const char * > Enumerators)
```

Явное объявление · строки 933–933

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-307154"></a>

## PlainProps::Upgrade::IOps::NameEnumerators

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 934 · function

```
FEnumeratorNames PlainProps::Upgrade::IOps::NameEnumerators(FTypename Enum,std::initializer_list<const char * > Enumerators)
```

AST · строки 934–934

```
934 Возвращает NameEnumerators(NameEnum(Enum), Enumerators)
```

<a id="sym-307155"></a>

## PlainProps::Upgrade::IOps::NameFlags

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 935 · prototype

```
FEnumFlagNames PlainProps::Upgrade::IOps::NameFlags(FEnumId Enum,std::initializer_list<const char * > Flags)
```

Явное объявление · строки 935–935

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-307156"></a>

## PlainProps::Upgrade::IOps::NameFlags

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 936 · function

```
FEnumFlagNames PlainProps::Upgrade::IOps::NameFlags(FTypename Enum,std::initializer_list<const char * > Flags)
```

AST · строки 936–936

```
936 Возвращает NameFlags(NameEnum(Enum), Flags)
```

<a id="sym-307157"></a>

## PlainProps::Upgrade::IOps::NameStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 937 · prototype

```
FStructId PlainProps::Upgrade::IOps::NameStruct(FTypename Struct)
```

Явное объявление · строки 937–937

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-307158"></a>

## PlainProps::Upgrade::IOps::NameMembers

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 938 · prototype

```
FStructMemberNames PlainProps::Upgrade::IOps::NameMembers(FStructId Struct,TConstArrayView<FParameter> Members)
```

Явное объявление · строки 938–938

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-307159"></a>

## PlainProps::Upgrade::IOps::NameMembers

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 939 · function

```
FStructMemberNames PlainProps::Upgrade::IOps::NameMembers(FTypename Struct,TConstArrayView<FParameter> Members)
```

AST · строки 939–939

```
939 Возвращает NameMembers(NameStruct(Struct), Members)
```

<a id="sym-307160"></a>

## PlainProps::Upgrade::IOps::Add

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 941 · prototype

```
void PlainProps::Upgrade::IOps::Add(TConstArrayView<FParameter> Ins,TConstArrayView<FParameter> Outs,Op Upgrade)
```

Явное объявление · строки 941–941

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-307161"></a>

## PlainProps::Upgrade::IOps::Add

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 946 · prototype

```
PlainProps::Upgrade::IOps::Add(MakeArrayView (Ins),MakeArrayView (Outs),Upgrade)
```

Вхождение вызова · строки 946–946

```
946 В теле другой функции вызывается Add(MakeArrayView(Ins), MakeArrayView(Outs), Upgrade). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-307162"></a>

## PlainProps::Upgrade::IOps::Bump

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 950 · prototype

```
void PlainProps::Upgrade::IOps::Bump(uint16 NextVersion)
```

Явное объявление · строки 950–950

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-307163"></a>

## PlainProps::Upgrade::IOps::Rename

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 953 · prototype

```
void PlainProps::Upgrade::IOps::Rename(FTypename Redirect,uint16 ToVersion)
```

Явное объявление · строки 953–953

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-307164"></a>

## PlainProps::Upgrade::FChronicles::FChronicles

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 966 · function

```
PlainProps::Upgrade::FChronicles::FChronicles(FHistory & Out,FStructId InOwner)
```

AST · строки 966–966

```
966 Инициализирует — : History(Out), Owner(InOwner)
966 Пустое тело функции.
```

<a id="sym-307165"></a>

## PlainProps::Upgrade::FChronicles::CreateVersion

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 968 · prototype

```
IOps * PlainProps::Upgrade::FChronicles::CreateVersion(FTypename Name,uint16 Version)
```

[Разбор связанной реализации](symbols-0306.md#sym-305698)

<a id="sym-307166"></a>

## PlainProps::Upgrade::FChronicles::CommitVersion

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 969 · prototype

```
void PlainProps::Upgrade::FChronicles::CommitVersion(IOps * Version)
```

[Разбор связанной реализации](symbols-0306.md#sym-305699)

<a id="sym-307167"></a>

## PlainProps::Upgrade::FChronicler::FChronicler

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 977 · function

```
PlainProps::Upgrade::FChronicler::FChronicler(FChronicles Out,const char * Scope,const char * Name,uint16 Ver=0)
```

Границы Ctags · строки 977–977

```
977 Пустое тело функции.
```

<a id="sym-307168"></a>

## PlainProps::Upgrade::FChronicler::~FChronicler

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 978 · function

```
PlainProps::Upgrade::FChronicler::~FChronicler()
```

AST · строки 978–984

```
980 Если (Out)
982   Вызывает Chronicles.CommitVersion(/* move */ Out)
```

<a id="sym-307169"></a>

## PlainProps::Upgrade::FChronicler::In

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 987 · function

```
void PlainProps::Upgrade::FChronicler::In(AddOps Add)
```

AST · строки 987–994

```
989 Если (Relevant<Release>)
991   Записывает в Out значение Out ? Out : Chronicles.CreateVersion(Name, Version)
992   Вызывает Add(/* out */ *Out)
```

<a id="sym-307170"></a>

## PlainProps::Upgrade::FChronicler::Rename

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 997 · function

```
void PlainProps::Upgrade::FChronicler::Rename(FTypename To,uint16 ToVersion=0)
```

AST · строки 997–1004

```
999 Если (Relevant<Release>)
1001   Записывает в Out значение Out ? Out : Chronicles.CreateVersion(Name, Version)
1002   Вызывает Out->Rename(To, ToVersion)
```

<a id="sym-307171"></a>

## PlainProps::Upgrade::FChronicler::GetName

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 1006 · function

```
FTypename PlainProps::Upgrade::FChronicler::GetName() const
```

AST · строки 1006–1006

```
1006 Возвращает Name
```

<a id="sym-307172"></a>

## PlainProps::Upgrade::Record

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 1026 · function

```
void PlainProps::Upgrade::Record(TChroniclesOf<T>)
```

AST · строки 1026–1026

```
1026 Пустое тело функции.
```

<a id="sym-307173"></a>

## PlainProps::Upgrade::EraseChroniclesOf

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 1028 · prototype

```
void PlainProps::Upgrade::EraseChroniclesOf(FHistory & History,FStructId Owner)
```

[Разбор связанной реализации](symbols-0306.md#sym-305697)

<a id="sym-307174"></a>

## PlainProps::Upgrade::FHistoryDeleter::operator ()

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 1034 · prototype

```
void PlainProps::Upgrade::FHistoryDeleter::operator ()(FHistory * Ptr) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305696)

<a id="sym-307175"></a>

## PlainProps::Upgrade::MakeHistory

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 1038 · prototype

```
FHistoryPtr PlainProps::Upgrade::MakeHistory(IDeclarations & Latest,FLiteralIndexerBase & Ids)
```

[Разбор связанной реализации](symbols-0306.md#sym-305695)

<a id="sym-307176"></a>

## PlainProps::Upgrade::ResolveName

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 1039 · prototype

```
FMemberId PlainProps::Upgrade::ResolveName(const FLooseMember & Member,const FHistory & History)
```

Реализация для этой записи пока не установлена.

<a id="sym-307177"></a>

## PlainProps::Upgrade::ResolveEnumerator

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 1040 · prototype

```
FNameId PlainProps::Upgrade::ResolveEnumerator(const FLooseMember & FlatEnum,const FHistory & History)
```

Реализация для этой записи пока не установлена.

<a id="sym-307178"></a>

## PlainProps::Upgrade::ResolveFlags

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 1041 · prototype

```
TArray<FNameId> PlainProps::Upgrade::ResolveFlags(const FLooseMember & FlagEnum,const FHistory & History)
```

Реализация для этой записи пока не установлена.

<a id="sym-307179"></a>

## PlainProps::Upgrade::FBatchUpgrader::FBatchUpgrader

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 1055 · prototype

```
PlainProps::Upgrade::FBatchUpgrader::FBatchUpgrader(const FSchemaBatch & InBatch UE_LIFETIMEBOUND,TConstArrayView<FInnerId> InRuntimeIds UE_LIFETIMEBOUND,FIdIndexerBase & Ids)
```

Реализация для этой записи пока не установлена.

<a id="sym-307180"></a>

## PlainProps::Upgrade::FBatchUpgrader::MatchSchemas

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 1058 · prototype

```
bool PlainProps::Upgrade::FBatchUpgrader::MatchSchemas(const IDeclarations & Types)
```

[Разбор связанной реализации](symbols-0306.md#sym-305642)

Комментарий исходника

```
@param Types must return declarations that outlive this
```

<a id="sym-307181"></a>

## PlainProps::Upgrade::FBatchUpgrader::Upgrade

Plugins/Experimental/PlainProps/Source/Public/PlainPropsUpgrade.h, строка 1061 · prototype

```
TArray<FUpgradedInstance> PlainProps::Upgrade::FBatchUpgrader::Upgrade(TConstArrayView<FStructView> Structs,FHistory & Upgrades,FScratchAllocator & Scratch)
```

[Разбор связанной реализации](symbols-0306.md#sym-305643)

Комментарий исходника

```
todo: add unknown members api and error handler
```

<a id="sym-307182"></a>

## PlainProps::FMemberVisitor::FMemberVisitor

Plugins/Experimental/PlainProps/Source/Public/PlainPropsVisitMember.h, строка 14 · prototype

```
PlainProps::FMemberVisitor::FMemberVisitor(const FSchemaBinding & InSchema)
```

[Разбор связанной реализации](symbols-0305.md#sym-304288)

<a id="sym-307183"></a>

## PlainProps::FMemberVisitor::HasMore

Plugins/Experimental/PlainProps/Source/Public/PlainPropsVisitMember.h, строка 16 · function

```
bool PlainProps::FMemberVisitor::HasMore() const
```

Результат определяет оператор < для левого операнда MemberIdx и правого операнда NumMembers.

AST · строки 16–16

```
16 Возвращает MemberIdx < NumMembers
```

<a id="sym-307184"></a>

## PlainProps::FMemberVisitor::GetIndex

Plugins/Experimental/PlainProps/Source/Public/PlainPropsVisitMember.h, строка 17 · function

```
uint16 PlainProps::FMemberVisitor::GetIndex() const
```

AST · строки 17–17

```
17 Возвращает MemberIdx
```

<a id="sym-307185"></a>

## PlainProps::FMemberVisitor::PeekKind

Plugins/Experimental/PlainProps/Source/Public/PlainPropsVisitMember.h, строка 19 · prototype

```
EMemberKind PlainProps::FMemberVisitor::PeekKind() const
```

[Разбор связанной реализации](symbols-0305.md#sym-304289)

<a id="sym-307186"></a>

## PlainProps::FMemberVisitor::PeekType

Plugins/Experimental/PlainProps/Source/Public/PlainPropsVisitMember.h, строка 20 · prototype

```
FMemberBindType PlainProps::FMemberVisitor::PeekType() const
```

[Разбор связанной реализации](symbols-0305.md#sym-304290)

<a id="sym-307187"></a>

## PlainProps::FMemberVisitor::PeekOffset

Plugins/Experimental/PlainProps/Source/Public/PlainPropsVisitMember.h, строка 21 · prototype

```
uint32 PlainProps::FMemberVisitor::PeekOffset() const
```

[Разбор связанной реализации](symbols-0305.md#sym-304291)

<a id="sym-307188"></a>

## PlainProps::FMemberVisitor::GrabLeaf

Plugins/Experimental/PlainProps/Source/Public/PlainPropsVisitMember.h, строка 23 · prototype

```
FLeafMemberBinding PlainProps::FMemberVisitor::GrabLeaf()
```

[Разбор связанной реализации](symbols-0305.md#sym-304293)

<a id="sym-307189"></a>

## PlainProps::FMemberVisitor::GrabRange

Plugins/Experimental/PlainProps/Source/Public/PlainPropsVisitMember.h, строка 24 · prototype

```
FRangeMemberBinding PlainProps::FMemberVisitor::GrabRange()
```

[Разбор связанной реализации](symbols-0305.md#sym-304297)

<a id="sym-307190"></a>

## PlainProps::FMemberVisitor::GrabStruct

Plugins/Experimental/PlainProps/Source/Public/PlainPropsVisitMember.h, строка 25 · prototype

```
FStructMemberBinding PlainProps::FMemberVisitor::GrabStruct()
```

[Разбор связанной реализации](symbols-0305.md#sym-304294)

<a id="sym-307191"></a>

## PlainProps::FMemberVisitor::GrabSuper

Plugins/Experimental/PlainProps/Source/Public/PlainPropsVisitMember.h, строка 26 · prototype

```
FBindId PlainProps::FMemberVisitor::GrabSuper()
```

[Разбор связанной реализации](symbols-0305.md#sym-304299)

<a id="sym-307192"></a>

## PlainProps::FMemberVisitor::SkipMember

Plugins/Experimental/PlainProps/Source/Public/PlainPropsVisitMember.h, строка 27 · prototype

```
void PlainProps::FMemberVisitor::SkipMember()
```

[Разбор связанной реализации](symbols-0305.md#sym-304298)

<a id="sym-307193"></a>

## PlainProps::FMemberVisitor::GrabMemberOffset

Plugins/Experimental/PlainProps/Source/Public/PlainPropsVisitMember.h, строка 38 · prototype

```
uint64 PlainProps::FMemberVisitor::GrabMemberOffset()
```

[Разбор связанной реализации](symbols-0305.md#sym-304292)

<a id="sym-307194"></a>

## PlainProps::FMemberVisitor::GrabInnerTypes

Plugins/Experimental/PlainProps/Source/Public/PlainPropsVisitMember.h, строка 39 · prototype

```
FMemberBindTypeRange PlainProps::FMemberVisitor::GrabInnerTypes()
```

Реализация для этой записи пока не установлена.

<a id="sym-307195"></a>

## PlainProps::FMemberVisitor::GrabInnerId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsVisitMember.h, строка 40 · prototype

```
FInnerId PlainProps::FMemberVisitor::GrabInnerId()
```

[Разбор связанной реализации](symbols-0305.md#sym-304300)

<a id="sym-307196"></a>

## PlainProps::FMemberVisitor::GrabStructSchema

Plugins/Experimental/PlainProps/Source/Public/PlainPropsVisitMember.h, строка 41 · prototype

```
FBindId PlainProps::FMemberVisitor::GrabStructSchema(FStructType Type)
```

Реализация для этой записи пока не установлена.

<a id="sym-307197"></a>

## PlainProps::FMemberVisitor::GrabRangeSchema

Plugins/Experimental/PlainProps/Source/Public/PlainPropsVisitMember.h, строка 42 · prototype

```
FOptionalInnerId PlainProps::FMemberVisitor::GrabRangeSchema(FMemberType InnermostType)
```

Реализация для этой записи пока не установлена.

<a id="sym-307198"></a>

## PlainProps::FMemberVisitor::GrabEnumSchema

Plugins/Experimental/PlainProps/Source/Public/PlainPropsVisitMember.h, строка 43 · function

```
FEnumId PlainProps::FMemberVisitor::GrabEnumSchema()
```

AST · строки 43–43

```
43 Возвращает GrabInnerId().AsEnum()
```

<a id="sym-307199"></a>

## PlainProps::DbgVis::FIdVisualizer::KeepDebugInfo

Plugins/Experimental/PlainProps/Source/Public/PlainPropsVisualize.h, строка 99 · function

```
void PlainProps::DbgVis::FIdVisualizer::KeepDebugInfo(DbgVis::FBuiltStruct *)
```

Границы Ctags · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-307200"></a>

## PlainProps::DbgVis::FIdVisualizer::KeepDebugInfo

Plugins/Experimental/PlainProps/Source/Public/PlainPropsVisualize.h, строка 100 · function

```
void PlainProps::DbgVis::FIdVisualizer::KeepDebugInfo(DbgVis::FBuiltRange *)
```

Границы Ctags · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-307201"></a>

## PlainProps::DbgVis::FIdVisualizer::KeepDebugInfo

Plugins/Experimental/PlainProps/Source/Public/PlainPropsVisualize.h, строка 101 · function

```
void PlainProps::DbgVis::FIdVisualizer::KeepDebugInfo(DbgVis::ESuper)
```

Границы Ctags · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-307202"></a>

## PlainProps::DbgVis::FIdVisualizer::KeepDebugInfo

Plugins/Experimental/PlainProps/Source/Public/PlainPropsVisualize.h, строка 102 · function

```
void PlainProps::DbgVis::FIdVisualizer::KeepDebugInfo(DbgVis::FSchemaBatch *)
```

Границы Ctags · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-307203"></a>

## PlainProps::DbgVis::FIdVisualizer::KeepDebugInfo

Plugins/Experimental/PlainProps/Source/Public/PlainPropsVisualize.h, строка 103 · function

```
void PlainProps::DbgVis::FIdVisualizer::KeepDebugInfo(DbgVis::FStructSchema *)
```

Границы Ctags · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-307204"></a>

## PlainProps::DbgVis::FIdVisualizer::KeepDebugInfo

Plugins/Experimental/PlainProps/Source/Public/PlainPropsVisualize.h, строка 104 · function

```
void PlainProps::DbgVis::FIdVisualizer::KeepDebugInfo(DbgVis::FEnumSchema *)
```

Границы Ctags · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-307205"></a>

## PlainProps::DbgVis::FIdVisualizer::KeepDebugInfo

Plugins/Experimental/PlainProps/Source/Public/PlainPropsVisualize.h, строка 105 · function

```
void PlainProps::DbgVis::FIdVisualizer::KeepDebugInfo(DbgVis::FLoadStructPlan *)
```

Границы Ctags · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-307206"></a>

## PlainProps::DbgVis::FIdVisualizer::KeepDebugInfo

Plugins/Experimental/PlainProps/Source/Public/PlainPropsVisualize.h, строка 106 · function

```
void PlainProps::DbgVis::FIdVisualizer::KeepDebugInfo(DbgVis::FLoadBatch *)
```

Границы Ctags · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-307207"></a>

## PlainProps::DbgVis::FIdScope::FIdScope

Plugins/Experimental/PlainProps/Source/Public/PlainPropsVisualize.h, строка 115 · function

```
PlainProps::DbgVis::FIdScope::FIdScope(const TIdIndexer<NameT> & Indexer,const char NameType[8]=nullptr)
```

AST · строки 115–120

```
116 Инициализирует — : Current{ static_cast<const FIdIndexerBase*>(&Indexer), &NameType[0] } , Previous(Global)
119 Вызывает AssignDebuggingState()
```

<a id="sym-307208"></a>

## PlainProps::DbgVis::FIdScope::~FIdScope

Plugins/Experimental/PlainProps/Source/Public/PlainPropsVisualize.h, строка 122 · prototype

```
PlainProps::DbgVis::FIdScope::~FIdScope()
```

[Разбор связанной реализации](symbols-0306.md#sym-305735)

<a id="sym-307209"></a>

## PlainProps::DbgVis::FIdScope::AssignDebuggingState

Plugins/Experimental/PlainProps/Source/Public/PlainPropsVisualize.h, строка 125 · prototype

```
void PlainProps::DbgVis::FIdScope::AssignDebuggingState()
```

[Разбор связанной реализации](symbols-0306.md#sym-305734)

<a id="sym-307210"></a>

## PlainProps::DbgVis::AssignReadSchemasDebuggingState

Plugins/Experimental/PlainProps/Source/Public/PlainPropsVisualize.h, строка 132 · prototype

```
void PlainProps::DbgVis::AssignReadSchemasDebuggingState(FSchemaBatch ** Slots)
```

[Разбор связанной реализации](symbols-0306.md#sym-305736)

<a id="sym-307211"></a>

## PlainProps::FWriter::FWriter

Plugins/Experimental/PlainProps/Source/Public/PlainPropsWrite.h, строка 25 · prototype

```
PlainProps::FWriter::FWriter(const FIdIndexerBase & AllIds,const IDeclarations & Declarations,const FBuiltSchemas & InSchemas,ESchemaFormat Format)
```

[Разбор связанной реализации](symbols-0306.md#sym-305801)

<a id="sym-307212"></a>

## PlainProps::FWriter::~FWriter

Plugins/Experimental/PlainProps/Source/Public/PlainPropsWrite.h, строка 26 · prototype

```
PlainProps::FWriter::~FWriter()
```

[Разбор связанной реализации](symbols-0306.md#sym-305802)

<a id="sym-307213"></a>

## PlainProps::FWriter::GetUsedNames

Plugins/Experimental/PlainProps/Source/Public/PlainPropsWrite.h, строка 28 · prototype

```
TConstArrayView<FNameId> PlainProps::FWriter::GetUsedNames() const
```

[Разбор связанной реализации](symbols-0306.md#sym-305803)

<a id="sym-307214"></a>

## PlainProps::FWriter::GetWriteId

Plugins/Experimental/PlainProps/Source/Public/PlainPropsWrite.h, строка 29 · prototype

```
FOptionalStructSchemaId PlainProps::FWriter::GetWriteId(FStructId BuiltId) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305804)

<a id="sym-307215"></a>

## PlainProps::FWriter::WriteSchemas

Plugins/Experimental/PlainProps/Source/Public/PlainPropsWrite.h, строка 31 · prototype

```
void PlainProps::FWriter::WriteSchemas(TArray64<uint8> & Out) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305805)

<a id="sym-307216"></a>

## PlainProps::FWriter::WriteMembers

Plugins/Experimental/PlainProps/Source/Public/PlainPropsWrite.h, строка 32 · prototype

```
FStructSchemaId PlainProps::FWriter::WriteMembers(TArray64<uint8> & Out,FStructId BuiltId,const FBuiltStruct & Struct) const
```

[Разбор связанной реализации](symbols-0306.md#sym-305806)

<a id="sym-307217"></a>

## PlainProps::WriteData

Plugins/Experimental/PlainProps/Source/Public/PlainPropsWrite.h, строка 42 · function

```
void PlainProps::WriteData(TArray64<uint8> & Out,const void * Data,int64 Size)
```

AST · строки 42–45

```
44 Вызывает Out.Append(static_cast<const uint8*>(Data), Size)
```

<a id="sym-307218"></a>

## PlainProps::WriteArray

Plugins/Experimental/PlainProps/Source/Public/PlainPropsWrite.h, строка 48 · function

```
void PlainProps::WriteArray(TArray64<uint8> & Out,const ArrayType & In)
```

AST · строки 48–51

```
50 Вызывает WriteData(Out, In.GetData(), sizeof(typename ArrayType::ElementType) * In.Num())
```

<a id="sym-307219"></a>

## PlainProps::WriteAlignmentPadding

Plugins/Experimental/PlainProps/Source/Public/PlainPropsWrite.h, строка 54 · function

```
void PlainProps::WriteAlignmentPadding(TArray64<uint8> & Out)
```

AST · строки 54–57

```
56 Вызывает Out.AddZeroed(Align(Out.Num(), alignof(T)) - Out.Num())
```

<a id="sym-307220"></a>

## PlainProps::WriteAlignedArray

Plugins/Experimental/PlainProps/Source/Public/PlainPropsWrite.h, строка 60 · function

```
void PlainProps::WriteAlignedArray(TArray64<uint8> & Out,TArrayView<T> In)
```

AST · строки 60–64

```
62 Вызывает WriteAlignmentPadding<T>(Out)
63 Вызывает WriteArray(Out, In)
```

<a id="sym-307221"></a>

## PlainProps::WriteInt

Plugins/Experimental/PlainProps/Source/Public/PlainPropsWrite.h, строка 67 · function

```
void PlainProps::WriteInt(TArray64<uint8> & Out,T Number)
```

AST · строки 67–70

```
69 Вызывает WriteData(Out, &Number, sizeof(T))
```

<a id="sym-307222"></a>

## PlainProps::WriteSkippableSlice

Plugins/Experimental/PlainProps/Source/Public/PlainPropsWrite.h, строка 72 · prototype

```
uint64 PlainProps::WriteSkippableSlice(TArray64<uint8> & Out,TConstArrayView64<uint8> Slice)
```

[Разбор связанной реализации](symbols-0306.md#sym-305782)

<a id="sym-307223"></a>

## PlainProps::Test::Actual::PP_REFLECT_FLAG_ENUM

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsCttiTests.cpp, строка 28 · prototype

```
PlainProps::Test::Actual::PP_REFLECT_FLAG_ENUM(PlainProps::Test,F1,None,A,B)
```

[Одноимённые определения макроса](macros.md#macro-1650)

<a id="sym-307224"></a>

## PlainProps::Test::Actual::PP_REFLECT_ENUM

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsCttiTests.cpp, строка 29 · prototype

```
PlainProps::Test::Actual::PP_REFLECT_ENUM(PlainProps::Test,U1,U1_A,U1_B)
```

[Одноимённые определения макроса](macros.md#macro-1649)

<a id="sym-307225"></a>

## PlainProps::Test::Actual::PP_REFLECT_ENUM

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsCttiTests.cpp, строка 30 · prototype

```
PlainProps::Test::Actual::PP_REFLECT_ENUM(PlainProps::Test,E1,A,B)
```

[Одноимённые определения макроса](macros.md#macro-1649)

<a id="sym-307226"></a>

## PlainProps::Test::Actual::PP_REFLECT_ENUM

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsCttiTests.cpp, строка 31 · prototype

```
PlainProps::Test::Actual::PP_REFLECT_ENUM(PlainProps::Test,E2,C0,C1,C2,C3,C4,C5,C6,C7,C8,C9,C10,C11,C12,C13,C14,C15,C16,C17,C18,C19,C20,C21,C22,C23,C24,C25,C26,C27,C28,C29,C30,C31,C32,C33,C34,C35,C36,C37,C38,C39,C40,C41,C42,C43,C44,C45,C46,C47,C48,C49,C50,C51,C52,C53,C54,C55,C56,C57,C58,C59,C60,C61,C62,C63,C64,C65,C66,C67,C68,C69,C70,C71,C72,C73,C74,C75,C76,C77,C78,C79,C80,C81,C82,C83,C84,C85,C86,C87,C88,C89,C90,C91,C92,C93,C94,C95,C96,C97,C98,C99)
```

[Одноимённые определения макроса](macros.md#macro-1649)

<a id="sym-307227"></a>

## PlainProps::Test::std::string_view

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsCttiTests.cpp, строка 109 · prototype

```
static_assert (==std::string_view (Expect::F1_Ctti::Name)) PlainProps::Test::std::string_view(Actual::F1_Ctti::Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-307228"></a>

## PlainProps::Test::std::string_view

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsCttiTests.cpp, строка 115 · prototype

```
static_assert (==std::string_view (Expect::F1_Ctti::Names[0])) PlainProps::Test::std::string_view(Actual::F1_Ctti::Names[0])
```

Реализация для этой записи пока не установлена.

<a id="sym-307229"></a>

## PlainProps::Test::std::string_view

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsCttiTests.cpp, строка 116 · prototype

```
static_assert (==std::string_view (Expect::F1_Ctti::Names[1])) PlainProps::Test::std::string_view(Actual::F1_Ctti::Names[1])
```

Реализация для этой записи пока не установлена.

<a id="sym-307230"></a>

## PlainProps::Test::std::string_view

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsCttiTests.cpp, строка 117 · prototype

```
static_assert (==std::string_view (Expect::F1_Ctti::Names[2])) PlainProps::Test::std::string_view(Actual::F1_Ctti::Names[2])
```

Реализация для этой записи пока не установлена.

<a id="sym-307231"></a>

## PlainProps::Test::std::string_view

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsCttiTests.cpp, строка 119 · prototype

```
static_assert (==std::string_view (Expect::U1_Ctti::Name)) PlainProps::Test::std::string_view(Actual::U1_Ctti::Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-307232"></a>

## PlainProps::Test::std::string_view

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsCttiTests.cpp, строка 124 · prototype

```
static_assert (==std::string_view (Expect::U1_Ctti::Names[0])) PlainProps::Test::std::string_view(Actual::U1_Ctti::Names[0])
```

Реализация для этой записи пока не установлена.

<a id="sym-307233"></a>

## PlainProps::Test::std::string_view

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsCttiTests.cpp, строка 125 · prototype

```
static_assert (==std::string_view (Expect::U1_Ctti::Names[1])) PlainProps::Test::std::string_view(Actual::U1_Ctti::Names[1])
```

Реализация для этой записи пока не установлена.

<a id="sym-307234"></a>

## PlainProps::Test::std::string_view

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsCttiTests.cpp, строка 127 · prototype

```
static_assert (==std::string_view (Expect::E1_Ctti::Name)) PlainProps::Test::std::string_view(Actual::E1_Ctti::Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-307235"></a>

## PlainProps::Test::std::string_view

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsCttiTests.cpp, строка 132 · prototype

```
static_assert (==std::string_view (Expect::E1_Ctti::Names[0])) PlainProps::Test::std::string_view(Actual::E1_Ctti::Names[0])
```

Реализация для этой записи пока не установлена.

<a id="sym-307236"></a>

## PlainProps::Test::std::string_view

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsCttiTests.cpp, строка 133 · prototype

```
static_assert (==std::string_view (Expect::E1_Ctti::Names[1])) PlainProps::Test::std::string_view(Actual::E1_Ctti::Names[1])
```

Реализация для этой записи пока не установлена.

<a id="sym-307237"></a>

## PlainProps::Test::std::string_view

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsCttiTests.cpp, строка 135 · prototype

```
static_assert (==std::string_view (Expect::E2_Ctti::Name)) PlainProps::Test::std::string_view(Actual::E2_Ctti::Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-307238"></a>

## PlainProps::Test::std::string_view

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsCttiTests.cpp, строка 142 · prototype

```
static_assert (==std::string_view (Expect::E2_Ctti::Names[0])) PlainProps::Test::std::string_view(Actual::E2_Ctti::Names[0])
```

Реализация для этой записи пока не установлена.

<a id="sym-307239"></a>

## PlainProps::Test::std::string_view

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsCttiTests.cpp, строка 143 · prototype

```
static_assert (==std::string_view (Expect::E2_Ctti::Names[1])) PlainProps::Test::std::string_view(Actual::E2_Ctti::Names[1])
```

Реализация для этой записи пока не установлена.

<a id="sym-307240"></a>

## PlainProps::Test::std::string_view

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsCttiTests.cpp, строка 144 · prototype

```
static_assert (==std::string_view (Expect::E2_Ctti::Names[Expect::E2_Ctti::NumEnumerators-2])) PlainProps::Test::std::string_view(Actual::E2_Ctti::Names[Actual::E2_Ctti::NumEnumerators-2])
```

Реализация для этой записи пока не установлена.

<a id="sym-307241"></a>

## PlainProps::Test::std::string_view

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsCttiTests.cpp, строка 145 · prototype

```
static_assert (==std::string_view (Expect::E2_Ctti::Names[Expect::E2_Ctti::NumEnumerators-1])) PlainProps::Test::std::string_view(Actual::E2_Ctti::Names[Actual::E2_Ctti::NumEnumerators-1])
```

Реализация для этой записи пока не установлена.

<a id="sym-307242"></a>

## PlainProps::Test::Actual::PP_REFLECT_STRUCT

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsCttiTests.cpp, строка 157 · prototype

```
PlainProps::Test::Actual::PP_REFLECT_STRUCT(PlainProps::Test,S1,void,x,y)
```

[Одноимённые определения макроса](macros.md#macro-1651)

<a id="sym-307243"></a>

## PlainProps::Test::AssertVarEquivalence

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsCttiTests.cpp, строка 191 · function

```
bool PlainProps::Test::AssertVarEquivalence()
```

AST · строки 191–199

```
193 Операция — static_assert(std::string_view(Actual::Name) == std::string_view(Expect::Name));
194 Операция — static_assert(std::is_same_v<typename Actual::Type, typename Expect::Type>);
195 Операция — static_assert(Actual::Offset == Expect::Offset);
196 Операция — static_assert(Actual::Pointer == Expect::Pointer);
197 Операция — static_assert(Actual::Index == Expect::Index);
198 Возвращает true
```

<a id="sym-307244"></a>

## PlainProps::Test::std::string_view

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsCttiTests.cpp, строка 201 · prototype

```
static_assert (==std::string_view (Expect::S1_Ctti::Name)) PlainProps::Test::std::string_view(Actual::S1_Ctti::Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-307245"></a>

## PlainProps::Test::PP_REFLECT_STRUCT

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsCttiTests.cpp, строка 210 · prototype

```
PlainProps::Test::PP_REFLECT_STRUCT(PlainProps::Test,S1,void,x,y)
```

[Одноимённые определения макроса](macros.md#macro-1651)

Комментарий исходника

```
CttiOf only works when CTTI exists in same or parent namespace, it uses argument dependent lookup
to find the "canonical" CTTI if exists. Regenerate S1_Ctti in S1's namespace to test it.
```

<a id="sym-307246"></a>

## PlainProps::Test::PP_REFLECT_STRUCT_TEMPLATE

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsCttiTests.cpp, строка 222 · prototype

```
PlainProps::Test::PP_REFLECT_STRUCT_TEMPLATE(PlainProps::Test,S2,void,a)
```

[Одноимённые определения макроса](macros.md#macro-1652)

<a id="sym-307247"></a>

## PlainProps::Test::std::string_view

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsCttiTests.cpp, строка 224 · prototype

```
static_assert (==std::string_view ("S2")) PlainProps::Test::std::string_view(CttiOf<S2<int>>::Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-307248"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 28 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPlainPropsTests,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-307249"></a>

## PlainProps::operator ==

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 33 · function

```
bool PlainProps::operator ==(FScopeId A,FNestedScopeId B)
```

AST · строки 33–33

```
33 Возвращает A == FScopeId(B)
```

<a id="sym-307250"></a>

## PlainProps::operator ==

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 34 · function

```
bool PlainProps::operator ==(FScopeId A,FFlatScopeId B)
```

AST · строки 34–34

```
34 Возвращает A == FScopeId(B)
```

<a id="sym-307251"></a>

## PlainProps::operator ==

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 35 · function

```
bool PlainProps::operator ==(FParametricTypeView A,FParametricTypeView B)
```

AST · строки 35–38

```
37 Возвращает A.Name == B.Name && A.NumParameters == B.NumParameters && !FMemory::Memcmp(A.Parameters, B.Parameters, A.NumParameters * sizeof(FType))
```

<a id="sym-307252"></a>

## PlainProps::AppendString

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 123 · function

```
void PlainProps::AppendString(FUtf8StringBuilderBase & Out,const FAnsiString & Str)
```

Передаёт управление Out.Append с аргументами Str. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает Out.Append(Str)
```

<a id="sym-307253"></a>

## PlainProps::FTestBatchBuilder::FTestBatchBuilder

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 131 · function

```
PlainProps::FTestBatchBuilder::FTestBatchBuilder(FScratchAllocator & InScratch)
```

AST · строки 131–131

```
131 Инициализирует — : EnumDeclarations(FDebugIds(*this)), Scratch(InScratch)
131 Пустое тело функции.
```

<a id="sym-307254"></a>

## PlainProps::FTestBatchBuilder::DeclareEnum

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 133 · prototype

```
FEnumId PlainProps::FTestBatchBuilder::DeclareEnum(FType Type,EEnumMode Mode,ELeafWidth Width,std::initializer_list<const char * > Names,std::initializer_list<uint64> Constants)
```

[Разбор связанной реализации](symbols-0308.md#sym-307271)

<a id="sym-307255"></a>

## PlainProps::FTestBatchBuilder::DeclareEnum

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 134 · prototype

```
FEnumId PlainProps::FTestBatchBuilder::DeclareEnum(const char * Scope,const char * Name,EEnumMode Mode,ELeafWidth Width,std::initializer_list<const char * > Names,std::initializer_list<uint64> Constants)
```

[Разбор связанной реализации](symbols-0308.md#sym-307272)

<a id="sym-307256"></a>

## PlainProps::FTestBatchBuilder::DeclareStruct

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 135 · prototype

```
FDeclId PlainProps::FTestBatchBuilder::DeclareStruct(FType Type,std::initializer_list<const char * > MemberOrder,TConstArrayView<FMemberSpec> MemberTypes,EMemberPresence Occupancy,FOptionalDeclId Super=NoId)
```

[Разбор связанной реализации](symbols-0308.md#sym-307269)

<a id="sym-307257"></a>

## PlainProps::FTestBatchBuilder::DeclareStruct

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 136 · prototype

```
FDeclId PlainProps::FTestBatchBuilder::DeclareStruct(const char * Scope,const char * Name,std::initializer_list<const char * > MemberNames,TConstArrayView<FMemberSpec> MemberTypes,EMemberPresence Occupancy,FOptionalDeclId Super=NoId)
```

[Разбор связанной реализации](symbols-0308.md#sym-307270)

<a id="sym-307258"></a>

## PlainProps::FTestBatchBuilder::Get

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 138 · function

```
const FEnumDeclaration & PlainProps::FTestBatchBuilder::Get(FEnumId Id) const
```

Возвращает результат EnumDeclarations.Get с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 138–138

```
138 Возвращает EnumDeclarations.Get(Id)
```

<a id="sym-307259"></a>

## PlainProps::FTestBatchBuilder::Get

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 139 · function

```
const FStructDeclaration & PlainProps::FTestBatchBuilder::Get(FDeclId Id) const
```

Границы Ctags · строки 139–139

```
139 Возвращает *StructDeclarations.FindChecked(Id)
```

<a id="sym-307260"></a>

## PlainProps::FTestBatchBuilder::AddObject

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 141 · prototype

```
void PlainProps::FTestBatchBuilder::AddObject(FDeclId Id,FMemberBuilder && Members)
```

[Разбор связанной реализации](symbols-0308.md#sym-307273)

<a id="sym-307261"></a>

## PlainProps::FTestBatchBuilder::Write

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 143 · prototype

```
TArray64<uint8> PlainProps::FTestBatchBuilder::Write()
```

[Разбор связанной реализации](symbols-0308.md#sym-307274)

<a id="sym-307262"></a>

## PlainProps::FTestBatchBuilder::GetDebug

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 145 · function

```
FDebugIds PlainProps::FTestBatchBuilder::GetDebug() const
```

Возвращает результат FDebugIds с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает FDebugIds(*this)
```

<a id="sym-307263"></a>

## PlainProps::FTestBatchBuilder::NameMembers

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 153 · function

```
TArray<FMemberId> PlainProps::FTestBatchBuilder::NameMembers(std::initializer_list<const char * > Members)
```

AST · строки 153–162

```
155 Объявляет — TArray<FMemberId> Out;
156 Вызывает Out.Reserve(Members.size())
157 Перебор — for (const char* Member : Members)
159   Вызывает Out.Add(NameMember(Member))
161 Возвращает Out
```

<a id="sym-307264"></a>

## PlainProps::FTestBatchBuilder::MakeEnumerators

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 164 · function

```
TArray<FEnumerator> PlainProps::FTestBatchBuilder::MakeEnumerators(TConstArrayView<const char * > InNames,TConstArrayView<uint64> Constants)
```

AST · строки 164–174

```
166 Вызывает check(InNames.Num() == Constants.Num())
167 Объявляет — TArray<FEnumerator> Out;
168 Вызывает Out.SetNumUninitialized(InNames.Num())
169 Цикл — for (uint32 Idx = 0, Num = Out.Num(); Idx < Num; ++Idx)
171   Записывает в Out[Idx] значение { MakeName(InNames[Idx]), Constants[Idx] }
173 Возвращает Out
```

<a id="sym-307265"></a>

## PlainProps::FTestBatchBuilder::GetNameData

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 176 · prototype

```
TArray<char> PlainProps::FTestBatchBuilder::GetNameData() const
```

[Разбор связанной реализации](symbols-0308.md#sym-307275)

<a id="sym-307266"></a>

## PlainProps::FTestBatchBuilder::Find

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 178 · function

```
const FEnumDeclaration * PlainProps::FTestBatchBuilder::Find(FEnumId Id) const
```

Возвращает результат EnumDeclarations.Find с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–178

```
178 Возвращает EnumDeclarations.Find(Id)
```

<a id="sym-307267"></a>

## PlainProps::FTestBatchBuilder::Find

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 179 · function

```
const FStructDeclaration * PlainProps::FTestBatchBuilder::Find(FStructId Id) const
```

AST · строки 179–179

```
179 Возвращает StructDeclarations.FindChecked(FDeclId(Id))
```

<a id="sym-307268"></a>

## PlainProps::FTestBatchBuilder::Lower

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 180 · function

```
FDeclId PlainProps::FTestBatchBuilder::Lower(FBindId Id) const
```

AST · строки 180–184

```
182 Вызывает checkf(false, TEXT("All struct ids should be declared, nothing is bound with different names in this test suite"))
183 Возвращает LowerCast(Id)
```

<a id="sym-307269"></a>

## PlainProps::FTestBatchBuilder::DeclareStruct

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 187 · function

```
FDeclId PlainProps::FTestBatchBuilder::DeclareStruct(FType Type,std::initializer_list<const char * > MemberNames,TConstArrayView<FMemberSpec> MemberTypes,EMemberPresence Occupancy,FOptionalDeclId Super)
```

AST · строки 187–192

```
189 Объявляет — FDeclId Id = IndexDeclId(Type);
190 Вызывает StructDeclarations.Emplace(Id, Declare({Id, Super, /* v */ 0, Occupancy, NameMembers(MemberNames), MemberTypes}))
191 Возвращает Id
```

<a id="sym-307270"></a>

## PlainProps::FTestBatchBuilder::DeclareStruct

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 194 · function

```
FDeclId PlainProps::FTestBatchBuilder::DeclareStruct(const char * Scope,const char * Name,std::initializer_list<const char * > MemberNames,TConstArrayView<FMemberSpec> MemberTypes,EMemberPresence Occupancy,FOptionalDeclId Super)
```

AST · строки 194–197

```
196 Возвращает DeclareStruct(MakeType(Scope, Name), MemberNames, MemberTypes, Occupancy, Super)
```

<a id="sym-307271"></a>

## PlainProps::FTestBatchBuilder::DeclareEnum

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 199 · function

```
FEnumId PlainProps::FTestBatchBuilder::DeclareEnum(FType Type,EEnumMode Mode,ELeafWidth Width,std::initializer_list<const char * > InNames,std::initializer_list<uint64> Constants)
```

AST · строки 199–204

```
201 Объявляет — FEnumId Id = IndexEnum(Type);
202 Вызывает EnumDeclarations.Declare(Id, Type, Mode, Width, MakeEnumerators(InNames, Constants), EEnumAliases::Fail)
203 Возвращает Id
```

<a id="sym-307272"></a>

## PlainProps::FTestBatchBuilder::DeclareEnum

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 206 · function

```
FEnumId PlainProps::FTestBatchBuilder::DeclareEnum(const char * Scope,const char * Name,EEnumMode Mode,ELeafWidth Width,std::initializer_list<const char * > InNames,std::initializer_list<uint64> Constants)
```

AST · строки 206–209

```
208 Возвращает DeclareEnum(MakeType(Scope, Name), Mode, Width, InNames, Constants)
```

<a id="sym-307273"></a>

## PlainProps::FTestBatchBuilder::AddObject

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 211 · function

```
void PlainProps::FTestBatchBuilder::AddObject(FDeclId Id,FMemberBuilder && Members)
```

AST · строки 211–214

```
213 Вызывает Objects.Emplace(Id, Members.BuildAndReset(Scratch, Get(Id), GetDebug()))
```

<a id="sym-307274"></a>

## PlainProps::FTestBatchBuilder::Write

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 216 · function

```
TArray64<uint8> PlainProps::FTestBatchBuilder::Write()
```

AST · строки 216–265

```
219 Объявляет — FSchemasBuilder SchemaBuilders(*this, *this, Scratch, ESchemaFormat::StableNames);
220 Перебор — for (const TPair<FDeclId, FBuiltStruct*>& Object : Objects)
222   Вызывает SchemaBuilders.NoteStructAndMembers(Object.Key, *Object.Value)
224 Объявляет — FBuiltSchemas Schemas = SchemaBuilders.Build();
227 Объявляет — FWriter Writer(*this, *this, Schemas, ESchemaFormat::StableNames);
230 Объявляет — TArray64<uint8> Out;
231 Объявляет — TArray64<uint8> Tmp;
232 Перебор — for (FNameId Name : Writer.GetUsedNames())
234   Объявляет — const FAnsiString& Str = ResolveName(Name);
235   Вызывает WriteData(Tmp, *Str, Str.Len() + 1)
237 Вызывает WriteInt(Out, TestMagics[0])
238 Вызывает WriteSkippableSlice(Out, Tmp)
239 Вызывает Tmp.Reset()
242 Вызывает WriteInt(Out, TestMagics[1])
243 Вызывает Writer.WriteSchemas(/* Out */ Tmp)
244 Вызывает WriteAlignmentPadding<uint32>(Out)
245 Вызывает WriteInt(Out, IntCastChecked<uint32>(Tmp.Num()))
246 Вызывает WriteArray(Out, Tmp)
247 Вызывает Tmp.Reset()
250 Вызывает WriteInt(Out, TestMagics[2])
251 Перебор — for (const TPair<FDeclId, FBuiltStruct*>& Object : Objects)
253   Вызывает WriteInt(/* out */ Tmp, TestMagics[3])
254   Вызывает WriteInt(/* out */ Tmp, Writer.GetWriteId(Object.Key).Get().Idx)
255   Вызывает Writer.WriteMembers(/* out */ Tmp, Object.Key, *Object.Value)
256   Вызывает WriteSkippableSlice(Out, Tmp)
257   Вызывает Tmp.Reset()
261 Вызывает WriteSkippableSlice(Out, TConstArrayView64<uint8>())
262 Вызывает WriteInt(Out, TestMagics[4])
264 Возвращает Out
```

<a id="sym-307275"></a>

## PlainProps::FTestBatchBuilder::GetNameData

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 267 · function

```
TArray<char> PlainProps::FTestBatchBuilder::GetNameData() const
```

AST · строки 267–277

```
269 Объявляет — TArray<char> Out;
270 Вызывает Out.Reserve(Names.Num() * 100)
271 Перебор — for (const FAnsiString& Name : Names)
273   Вызывает Out.Append(Name.GetCharArray())
274   Вызывает check(Out.Last() == '\0')
276 Возвращает Out
```

<a id="sym-307276"></a>

## PlainProps::FTestNameReader::Read

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 284 · function

```
void PlainProps::FTestNameReader::Read(FMemoryView Data)
```

AST · строки 284–301

```
286 Вызывает check(Names.IsEmpty() && !Data.IsEmpty())
287 Объявляет — TConstArrayView<char> AllChars(static_cast<const char*>(Data.GetData()), IntCastChecked<int32>(Data.GetSize()));
289 Объявляет — const char* NextStr = AllChars.GetData();
290 Перебор — for (const char& Char : AllChars)
292   Если (!Char)
294     Вызывает Names.Add(NextStr)
295     Записывает в NextStr значение &Char + 1
299 Вызывает check(Names.Num() >= 3)
300 Вызывает check(NextStr == Data.GetDataEnd())
```

<a id="sym-307277"></a>

## PlainProps::FTestNameReader::NumNames

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 303 · function

```
uint32 PlainProps::FTestNameReader::NumNames() const
```

AST · строки 303–303

```
303 Возвращает IntCastChecked<uint32>(Names.Num())
```

<a id="sym-307278"></a>

## PlainProps::FTestNameReader::operator []

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 304 · function

```
FAnsiStringView PlainProps::FTestNameReader::operator [](FNameId Id) const
```

Возвращает результат MakeStringView с аргументами Names[Id.Idx]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–304

```
304 Возвращает MakeStringView(Names[Id.Idx])
```

<a id="sym-307279"></a>

## PlainProps::FTestNameReader::operator []

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 305 · function

```
FAnsiStringView PlainProps::FTestNameReader::operator [](FMemberId Name) const
```

Возвращает результат MakeStringView с аргументами Names[Name.Id.Idx]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–305

```
305 Возвращает MakeStringView(Names[Name.Id.Idx])
```

<a id="sym-307280"></a>

## PlainProps::FTestNameReader::operator []

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 306 · function

```
FAnsiStringView PlainProps::FTestNameReader::operator [](FOptionalMemberId Name) const
```

AST · строки 306–306

```
306 Возвращает Name ? operator[](Name.Get()) : "Super"
```

<a id="sym-307281"></a>

## PlainProps::FTestNameReader::operator []

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 307 · function

```
FAnsiStringView PlainProps::FTestNameReader::operator [](FScopeId Scope) const
```

AST · строки 307–307

```
307 Возвращает operator[](Scope.AsFlat().Name)
```

<a id="sym-307282"></a>

## PlainProps::FTestNameReader::operator []

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 308 · function

```
FAnsiStringView PlainProps::FTestNameReader::operator [](FTypenameId Name) const
```

AST · строки 308–308

```
308 Возвращает operator[](Name.AsConcrete().Id)
```

<a id="sym-307283"></a>

## PlainProps::FTestBatchIds::FTestBatchIds

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 318 · function

```
PlainProps::FTestBatchIds::FTestBatchIds(const FTestNameReader & InNames,FSchemaBatchId Batch)
```

AST · строки 318–318

```
318 Инициализирует — : FStableBatchIds(Batch), Names(InNames)
318 Пустое тело функции.
```

<a id="sym-307284"></a>

## PlainProps::FTestBatchIds::NumNames

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 321 · function

```
uint32 PlainProps::FTestBatchIds::NumNames() const
```

Возвращает результат Names.NumNames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–321

```
321 Возвращает Names.NumNames()
```

<a id="sym-307285"></a>

## PlainProps::FTestBatchIds::AppendString

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 322 · function

```
void PlainProps::FTestBatchIds::AppendString(FUtf8StringBuilderBase & Out,FNameId Name) const
```

Передаёт управление Out.Append с аргументами Names[Name]. Сам вызов записан как отдельная инструкция.

AST · строки 322–322

```
322 Вызывает Out.Append(Names[Name])
```

<a id="sym-307286"></a>

## PlainProps::ParseBatch

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 325 · function

```
FSchemaBatchId PlainProps::ParseBatch(TArray64<uint8> & OutData,TArray<FStructView> & OutObjects)
```

AST · строки 325–343

```
328 Объявляет — FByteReader It(MakeMemoryView(OutData));
329 Объявляет — const uint32 SchemasSize = It.Grab<uint32>();
330 Объявляет — FMemoryView SchemasView = It.GrabSlice(SchemasSize);
331 Объявляет — const FSchemaBatch* Schemas = ValidateSchemas(SchemasView);
332 Объявляет — FSchemaBatchId Batch = MountReadSchemas(Schemas);
335 Цикл с условием — while (uint64 NumBytes = It.GrabVarIntU())
337   Объявляет — FByteReader ObjIt(It.GrabSlice(NumBytes));
338   Объявляет — FStructSchemaId Schema = { ObjIt.Grab<uint32>() };
339   Вызывает OutObjects.Add({ { Schema, Batch }, ObjIt })
342 Возвращает Batch
```

<a id="sym-307287"></a>

## PlainProps::ParseYamlBatch

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 345 · function

```
FSchemaBatchId PlainProps::ParseYamlBatch(TArray64<uint8> & OutData,TArray<FStructView> & OutObjects,FUtf8StringView YamlView)
```

AST · строки 345–349

```
347 Вызывает ParseYamlBatch(OutData, YamlView)
348 Возвращает ParseBatch(OutData, OutObjects)
```

<a id="sym-307288"></a>

## PlainProps::ParseJsonBatch

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 351 · function

```
FSchemaBatchId PlainProps::ParseJsonBatch(TArray64<uint8> & OutData,TArray<FStructView> & OutObjects,FUtf8StringView JsonView)
```

AST · строки 351–355

```
353 Вызывает ParseJsonBatch(OutData, JsonView)
354 Возвращает ParseBatch(OutData, OutObjects)
```

<a id="sym-307289"></a>

## PlainProps::RoundtripText

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 359 · function

```
void PlainProps::RoundtripText(const FBatchIds & BatchIds,TConstArrayView<FStructView> Objects,ERoundtripFormat Format=ERoundtripFormat::Yaml)
```

AST · строки 359–408

```
365 Объявляет — TUtf8StringBuilder<4096> Text;
366 Выбор ветви — switch (Format)
368   Ветка ERoundtripFormat::Yaml
368     Вызывает PrintYamlBatch(Text, BatchIds, Objects)
368     Выходит из ближайшего цикла или switch — break;
369   Ветка ERoundtripFormat::Json
369     Вызывает PrintJsonBatch(Text, BatchIds, Objects)
369     Выходит из ближайшего цикла или switch — break;
371 Объявляет — FUtf8StringView TextView = Text.ToView();
374 Объявляет — auto Wide = StringCast<TCHAR>(TextView.GetData(), TextView.Len());
375 Вызывает UE_LOGF(LogPlainPropsTests, Log, "Schemas with StableNames:\n%.*ls", Wide.Length(), Wide.Get())
378 Объявляет — TArray64<uint8> Data;
379 Объявляет — TArray<FStructView> ParsedObjects;
380 Объявляет — FSchemaBatchId ParsedBatch;
381 Выбор ветви — switch (Format)
383   Ветка ERoundtripFormat::Yaml
383     Записывает в ParsedBatch значение ParseYamlBatch(Data, ParsedObjects, TextView)
383     Выходит из ближайшего цикла или switch — break;
384   Ветка ERoundtripFormat::Json
384     Записывает в ParsedBatch значение ParseJsonBatch(Data, ParsedObjects, TextView)
384     Выходит из ближайшего цикла или switch — break;
388 Вызывает CHECK_FALSE(DiffSchemas(BatchIds.GetBatchId(), ParsedBatch))
391 Вызывает CHECK(Objects.Num() == ParsedObjects.Num())
392 Объявляет — const int32 NumObjects = FMath::Min(Objects.Num(), ParsedObjects.Num());
393 Цикл — for (int32 I = 0; I < NumObjects; ++I)
395   Объявляет — FStructView In = Objects[I];
396   Объявляет — FStructView Parsed = ParsedObjects[I];
397   Объявляет — FReadDiffPath DiffPath;
398   Если (DiffStruct(In, Parsed, DiffPath))
400     Объявляет — TUtf8StringBuilder<256> Diff;
401     Вызывает PrintDiff(Diff, BatchIds, DiffPath)
402     Вызывает FAIL_CHECK(FString::Printf(TEXT("Diff in '%s' in Objects[%d]"), *Print(Diff.ToString()), I))
407 Вызывает UnmountReadSchemas(ParsedBatch)
```

<a id="sym-307290"></a>

## PlainProps::FTestBatchReader::FTestBatchReader

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 414 · function

```
PlainProps::FTestBatchReader::FTestBatchReader(FMemoryView Data)
```

AST · строки 414–443

```
417 Объявляет — FByteReader It(Data);
418 Вызывает CHECK(It.Grab<uint32>() == TestMagics[0])
419 Вызывает Names.Read(It.GrabSkippableSlice())
422 Вызывает CHECK(It.Grab<uint32>() == TestMagics[1])
423 Вызывает It.SkipAlignmentPadding<uint32>()
424 Объявляет — uint32 SchemasSize = It.Grab<uint32>();
425 Объявляет — FMemoryView SchemasView = It.GrabSlice(SchemasSize);
426 Объявляет — const FSchemaBatch* Schemas = ValidateSchemas(SchemasView);
427 Объявляет — FSchemaBatchId Batch = MountReadSchemas(Schemas);
428 Вызывает CHECK(It.Grab<uint32>() == TestMagics[2])
431 Цикл с условием — while (uint64 NumBytes = It.GrabVarIntU())
433   Объявляет — FByteReader ObjIt(It.GrabSlice(NumBytes));
434   Вызывает CHECK(ObjIt.Grab<uint32>() == TestMagics[3])
435   Объявляет — FStructSchemaId Schema = { ObjIt.Grab<uint32>() };
436   Вызывает Objects.Add({ { Schema, Batch }, ObjIt })
439 Вызывает CHECK(It.Grab<uint32>() == TestMagics[4])
440 Вызывает CHECK(!Objects.IsEmpty())
442 Вызывает BatchIds.Emplace(Names, Batch)
```

<a id="sym-307291"></a>

## PlainProps::FTestBatchReader::RoundtripText

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 445 · function

```
void PlainProps::FTestBatchReader::RoundtripText(PlainProps::ERoundtripFormat Format)
```

AST · строки 445–448

```
447 Вызывает PlainProps::RoundtripText(BatchIds.GetValue(), Objects, Format)
```

<a id="sym-307292"></a>

## PlainProps::FTestBatchReader::~FTestBatchReader

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 450 · function

```
PlainProps::FTestBatchReader::~FTestBatchReader()
```

Передаёт управление UnmountReadSchemas с аргументами Objects[0].Schema.Batch. Сам вызов записан как отдельная инструкция.

AST · строки 450–453

```
452 Вызывает UnmountReadSchemas(Objects[0].Schema.Batch)
```

<a id="sym-307293"></a>

## PlainProps::FTestBatchReader::GetObjects

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 455 · function

```
TConstArrayView<FStructView> PlainProps::FTestBatchReader::GetObjects() const
```

AST · строки 455–455

```
455 Возвращает Objects
```

<a id="sym-307294"></a>

## PlainProps::FTestBatchReader::GetNames

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 456 · function

```
const FTestNameReader & PlainProps::FTestBatchReader::GetNames() const
```

Границы Ctags · строки 456–456

```
456 Возвращает Names
```

<a id="sym-307295"></a>

## PlainProps::FTestBatchReader::GetBatchIds

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 457 · function

```
const FTestBatchIds & PlainProps::FTestBatchReader::GetBatchIds() const
```

Возвращает результат BatchIds.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 457–457

```
457 Возвращает BatchIds.GetValue()
```

<a id="sym-307296"></a>

## PlainProps::TestSerialize

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 465 · function

```
void PlainProps::TestSerialize(void (* BuildObjects)(FTestBatchBuilder &,FScratchAllocator &),void (* CheckObjects)(TConstArrayView<FStructView>,const FTestNameReader &))
```

AST · строки 465–487

```
467 Объявляет — TArray64<uint8> Data;
469 Объявляет — FScratchAllocator Scratch;
470 Объявляет — FTestBatchBuilder Batch(Scratch);
471 Объявляет — DbgVis::FIdScope _(Batch, "AnsiStr");
472 Вызывает BuildObjects(Batch, Scratch)
473 Записывает в Data значение Batch.Write()
477 Объявляет — FTestBatchReader Batch(MakeMemoryView(Data));
478 Вызывает Batch.RoundtripText(PlainProps::ERoundtripFormat::Yaml)
479 Вызывает CheckObjects(Batch.GetObjects(), Batch.GetNames())
483 Объявляет — FTestBatchReader Batch(MakeMemoryView(Data));
484 Вызывает Batch.RoundtripText(PlainProps::ERoundtripFormat::Json)
485 Вызывает CheckObjects(Batch.GetObjects(), Batch.GetNames())
```

<a id="sym-307297"></a>

## PlainProps::FTestMemberReader::~FTestMemberReader

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 496 · function

```
PlainProps::FTestMemberReader::~FTestMemberReader()
```

AST · строки 496–503

```
498 Вызывает CHECK(MemberIdx == NumMembers)
499 Вызывает CHECK(RangeTypeIdx == NumRangeTypes)
500 Ветка препроцессора — #if DO_CHECK
501   Вызывает CHECK(InnerSchemaIdx == NumInnerSchemas)
```

<a id="sym-307298"></a>

## PlainProps::MakeArray

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 507 · function

```
TArray<OutType> PlainProps::MakeArray(const InType & Items)
```

AST · строки 507–516

```
509 Объявляет — TArray<OutType> Out;
510 Вызывает Out.Reserve(IntCastChecked<int32>(Items.Num()))
511 Перебор — for (const auto& Item : Items)
513   Вызывает Out.Emplace(Item)
515 Возвращает Out
```

<a id="sym-307299"></a>

## PlainProps::Respec

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 521 · function

```
TStaticArray<FMemberSpec,N> PlainProps::Respec(FMemberSpec Spec)
```

AST · строки 521–524

```
523 Возвращает MakeUniformStaticArray<FMemberSpec, N>(Spec)
```

<a id="sym-307300"></a>

## PlainProps::UniRange

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 526 · function

```
FMemberSpec PlainProps::UniRange(FMemberSpec Item)
```

Возвращает результат FMemberSpec с аргументами ESizeType::Uni, Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 526–526

```
526 Возвращает FMemberSpec(ESizeType::Uni, Item)
```

<a id="sym-307301"></a>

## PlainProps::S8Range

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 527 · function

```
FMemberSpec PlainProps::S8Range(FMemberSpec Item)
```

Возвращает результат FMemberSpec с аргументами ESizeType::S8, Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 527–527

```
527 Возвращает FMemberSpec(ESizeType::S8, Item)
```

<a id="sym-307302"></a>

## PlainProps::U8Range

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 528 · function

```
FMemberSpec PlainProps::U8Range(FMemberSpec Item)
```

Возвращает результат FMemberSpec с аргументами ESizeType::U8, Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 528–528

```
528 Возвращает FMemberSpec(ESizeType::U8, Item)
```

<a id="sym-307303"></a>

## PlainProps::S16Range

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 529 · function

```
FMemberSpec PlainProps::S16Range(FMemberSpec Item)
```

Возвращает результат FMemberSpec с аргументами ESizeType::S16, Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 529–529

```
529 Возвращает FMemberSpec(ESizeType::S16, Item)
```

<a id="sym-307304"></a>

## PlainProps::U16Range

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 530 · function

```
FMemberSpec PlainProps::U16Range(FMemberSpec Item)
```

Возвращает результат FMemberSpec с аргументами ESizeType::U16, Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 530–530

```
530 Возвращает FMemberSpec(ESizeType::U16, Item)
```

<a id="sym-307305"></a>

## PlainProps::S32Range

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 531 · function

```
FMemberSpec PlainProps::S32Range(FMemberSpec Item)
```

Возвращает результат FMemberSpec с аргументами ESizeType::S32, Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 531–531

```
531 Возвращает FMemberSpec(ESizeType::S32, Item)
```

<a id="sym-307306"></a>

## PlainProps::U32Range

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 532 · function

```
FMemberSpec PlainProps::U32Range(FMemberSpec Item)
```

Возвращает результат FMemberSpec с аргументами ESizeType::U32, Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 532–532

```
532 Возвращает FMemberSpec(ESizeType::U32, Item)
```

<a id="sym-307307"></a>

## PlainProps::S64Range

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 533 · function

```
FMemberSpec PlainProps::S64Range(FMemberSpec Item)
```

Возвращает результат FMemberSpec с аргументами ESizeType::S64, Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 533–533

```
533 Возвращает FMemberSpec(ESizeType::S64, Item)
```

<a id="sym-307308"></a>

## PlainProps::U64Range

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 534 · function

```
FMemberSpec PlainProps::U64Range(FMemberSpec Item)
```

Возвращает результат FMemberSpec с аргументами ESizeType::U64, Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 534–534

```
534 Возвращает FMemberSpec(ESizeType::U64, Item)
```

<a id="sym-307309"></a>

## PlainProps::Enum8

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 536 · function

```
FMemberSpec PlainProps::Enum8(FEnumId Id)
```

Возвращает результат FMemberSpec с аргументами {ELeafType::Enum, ELeafWidth::B8}, Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 536–536

```
536 Возвращает FMemberSpec({ELeafType::Enum, ELeafWidth::B8}, Id)
```

<a id="sym-307310"></a>

## PlainProps::Enum16

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 537 · function

```
FMemberSpec PlainProps::Enum16(FEnumId Id)
```

Возвращает результат FMemberSpec с аргументами {ELeafType::Enum, ELeafWidth::B16}, Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 537–537

```
537 Возвращает FMemberSpec({ELeafType::Enum, ELeafWidth::B16}, Id)
```

<a id="sym-307311"></a>

## PlainProps::Enum32

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 538 · function

```
FMemberSpec PlainProps::Enum32(FEnumId Id)
```

Возвращает результат FMemberSpec с аргументами {ELeafType::Enum, ELeafWidth::B32}, Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 538–538

```
538 Возвращает FMemberSpec({ELeafType::Enum, ELeafWidth::B32}, Id)
```

<a id="sym-307312"></a>

## PlainProps::Enum64

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 539 · function

```
FMemberSpec PlainProps::Enum64(FEnumId Id)
```

Возвращает результат FMemberSpec с аргументами {ELeafType::Enum, ELeafWidth::B64}, Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 539–539

```
539 Возвращает FMemberSpec({ELeafType::Enum, ELeafWidth::B64}, Id)
```

<a id="sym-307313"></a>

## PlainProps::__anonddaa5b980802

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 550 · function

```
PlainProps::__anonddaa5b980802(FTestBatchBuilder& Batch, FScratchAllocator& Scratch)
```

Лямбда AST · строки 550–584

```
549 Захват лямбды — []
551 Объявляет — FDeclId Id = Batch.DeclareStruct("Testing", "Bools", MemberNames, Respec<12>(SpecBool), EMemberPresence::AllowSparse);
553 Объявляет — FMemberBuilder B1T;
554 Вызывает B1T.Add(Batch.NameMember("b3"), true)
556 Объявляет — FMemberBuilder B1F;
557 Вызывает B1F.Add(Batch.NameMember("b1"), false)
559 Объявляет — FMemberBuilder B8M;
560 Вызывает B8M.Add(Batch.NameMember("b1"), true)
561 Вызывает B8M.Add(Batch.NameMember("b2"), false)
562 Вызывает B8M.Add(Batch.NameMember("b3"), true)
563 Вызывает B8M.Add(Batch.NameMember("b4"), false)
564 Вызывает B8M.Add(Batch.NameMember("b5"), true)
565 Вызывает B8M.Add(Batch.NameMember("b6"), false)
566 Вызывает B8M.Add(Batch.NameMember("b8"), false)
567 Вызывает B8M.Add(Batch.NameMember("b9"), true)
569 Объявляет — FMemberBuilder B9T;
570 Вызывает B9T.Add(Batch.NameMember("b1"), true)
571 Вызывает B9T.Add(Batch.NameMember("b2"), true)
572 Вызывает B9T.Add(Batch.NameMember("b3"), true)
573 Вызывает B9T.Add(Batch.NameMember("b4"), true)
574 Вызывает B9T.Add(Batch.NameMember("b5"), true)
575 Вызывает B9T.Add(Batch.NameMember("b6"), true)
576 Вызывает B9T.Add(Batch.NameMember("b8"), true)
577 Вызывает B9T.Add(Batch.NameMember("b9"), true)
578 Вызывает B9T.Add(Batch.NameMember("b10"),true)
580 Вызывает Batch.AddObject(Id, MoveTemp(B1T))
581 Вызывает Batch.AddObject(Id, MoveTemp(B1F))
582 Вызывает Batch.AddObject(Id, MoveTemp(B8M))
583 Вызывает Batch.AddObject(Id, MoveTemp(B9T))
```

<a id="sym-307314"></a>

## PlainProps::__anonddaa5b980902

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 586 · function

```
PlainProps::__anonddaa5b980902(TConstArrayView<FStructView> Objects, const FTestNameReader& Names)
```

Лямбда AST · строки 586–635

```
585 Захват лямбды — []
587 Вызывает CHECK(Objects.Num() == 4)
588 Объявляет — FTestMemberReader B1T(Objects[0]);
589 Объявляет — FTestMemberReader B1F(Objects[1]);
590 Объявляет — FTestMemberReader B8M(Objects[2]);
591 Объявляет — FTestMemberReader B9T(Objects[3]);
592 Вызывает CHECK(Objects[0].Schema.Id == Objects[3].Schema.Id)
595 Объявляет — const FStructSchema& Schema = Objects[0].Schema.Resolve();
596 Вызывает CHECK(Names[Schema.Type.Scope] == "Testing")
597 Вызывает CHECK(Names[Schema.Type.Name] == "Bools")
598 Вызывает CHECK(Schema.NumMembers == 9)
599 Вызывает CHECK(Schema.NumRangeTypes == 0)
600 Вызывает CHECK(Schema.NumInnerSchemas == 0)
601 Вызывает CHECK(Schema.IsDense == 0)
602 Вызывает CHECK(Schema.Inheritance == ESuper::No)
603 Вызывает CHECK(FStructSchema::GetMemberTypes(Schema.Footer)[0] == FUnpackedLeafType(ELeafType::Bool, ELeafWidth::B8).Pack())
604 Вызывает CHECK(FStructSchema::GetMemberTypes(Schema.Footer)[8] == FUnpackedLeafType(ELeafType::Bool, ELeafWidth::B8).Pack())
605 Объявляет — TConstArrayView<FMemberId> MemberIds = Schema.GetMemberNames();
606 Вызывает CHECK(Names[MemberIds[0]] == "b1")
607 Вызывает CHECK(Names[MemberIds[1]] == "b2")
608 Вызывает CHECK(Names[MemberIds[2]] == "b3")
609 Вызывает CHECK(Names[MemberIds[3]] == "b4")
610 Вызывает CHECK(Names[MemberIds[4]] == "b5")
611 Вызывает CHECK(Names[MemberIds[5]] == "b6")
612 Вызывает CHECK(Names[MemberIds[6]] == "b8")
613 Вызывает CHECK(Names[MemberIds[7]] == "b9")
614 Вызывает CHECK(Names[MemberIds[8]] == "b10")
616 Вызывает CHECK(Names[B1T.PeekName()] == "b3")
617 Вызывает CHECK(B1T.GrabLeaf().AsBool() == true)
619 Вызывает CHECK(Names[B1F.PeekName()] == "b1")
620 Вызывает CHECK(B1F.GrabLeaf().AsBool() == false)
622 Вызывает CHECK(B8M.GrabLeaf().AsBool() == true)
623 Вызывает CHECK(B8M.GrabLeaf().AsBool() == false)
624 Вызывает CHECK(B8M.GrabLeaf().AsBool() == true)
625 Вызывает CHECK(B8M.GrabLeaf().AsBool() == false)
626 Вызывает CHECK(B8M.GrabLeaf().AsBool() == true)
627 Вызывает CHECK(B8M.GrabLeaf().AsBool() == false)
628 Вызывает CHECK(B8M.GrabLeaf().AsBool() == false)
629 Вызывает CHECK(B8M.GrabLeaf().AsBool() == true)
631 Цикл — for (int32 Idx = 0; Idx < 9; ++Idx)
633   Вызывает CHECK(B9T.GrabLeaf().AsBool() == true)
```

<a id="sym-307315"></a>

## PlainProps::__anonddaa5b980a02

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 643 · function

```
PlainProps::__anonddaa5b980a02(FTestBatchBuilder& Batch, FScratchAllocator& Scratch)
```

Лямбда AST · строки 643–688

```
642 Захват лямбды — []
644 Объявляет — FMemberSpec MemberTypes[] = {SpecF32, SpecF64, SpecS8, SpecU8, SpecS16, SpecU16, SpecS32, SpecU32, SpecS64, SpecU64};
645 Объявляет — FDeclId Id = Batch.DeclareStruct("Test", "Numbers", MemberNames, MemberTypes, EMemberPresence::AllowSparse);
647 Объявляет — FMemberBuilder Misc, Mins, Maxs, Some;
649 Вызывает Misc.Add(Batch.NameMember("F32"), 32.f)
650 Вызывает Misc.Add(Batch.NameMember("F64"), 64.0)
651 Вызывает Misc.Add(Batch.NameMember("S8"), int8(-8))
652 Вызывает Misc.Add(Batch.NameMember("U8"), uint8(8))
653 Вызывает Misc.Add(Batch.NameMember("S16"), int16(-16))
654 Вызывает Misc.Add(Batch.NameMember("U16"), uint16(16))
655 Вызывает Misc.Add(Batch.NameMember("S32"), int32(-32))
656 Вызывает Misc.Add(Batch.NameMember("U32"), uint32(32))
657 Вызывает Misc.Add(Batch.NameMember("S64"), int64(-64))
658 Вызывает Misc.Add(Batch.NameMember("U64"), uint64(64))
660 Вызывает Mins.Add(Batch.NameMember("F32"), std::numeric_limits< float>::min())
661 Вызывает Mins.Add(Batch.NameMember("F64"), std::numeric_limits<double>::min())
662 Вызывает Mins.Add(Batch.NameMember("S8"), std::numeric_limits< int8>::min())
663 Вызывает Mins.Add(Batch.NameMember("U8"), std::numeric_limits< uint8>::min())
664 Вызывает Mins.Add(Batch.NameMember("S16"), std::numeric_limits< int16>::min())
665 Вызывает Mins.Add(Batch.NameMember("U16"), std::numeric_limits<uint16>::min())
666 Вызывает Mins.Add(Batch.NameMember("S32"), std::numeric_limits< int32>::min())
667 Вызывает Mins.Add(Batch.NameMember("U32"), std::numeric_limits<uint32>::min())
668 Вызывает Mins.Add(Batch.NameMember("S64"), std::numeric_limits< int64>::min())
669 Вызывает Mins.Add(Batch.NameMember("U64"), std::numeric_limits<uint64>::min())
671 Вызывает Maxs.Add(Batch.NameMember("F32"), std::numeric_limits< float>::max())
672 Вызывает Maxs.Add(Batch.NameMember("F64"), std::numeric_limits<double>::max())
673 Вызывает Maxs.Add(Batch.NameMember("S8"), std::numeric_limits< int8>::max())
674 Вызывает Maxs.Add(Batch.NameMember("U8"), std::numeric_limits< uint8>::max())
675 Вызывает Maxs.Add(Batch.NameMember("S16"), std::numeric_limits< int16>::max())
676 Вызывает Maxs.Add(Batch.NameMember("U16"), std::numeric_limits<uint16>::max())
677 Вызывает Maxs.Add(Batch.NameMember("S32"), std::numeric_limits< int32>::max())
678 Вызывает Maxs.Add(Batch.NameMember("U32"), std::numeric_limits<uint32>::max())
679 Вызывает Maxs.Add(Batch.NameMember("S64"), std::numeric_limits< int64>::max())
680 Вызывает Maxs.Add(Batch.NameMember("U64"), std::numeric_limits<uint64>::max())
682 Вызывает Some.Add(Batch.NameMember("S32"), 0)
684 Вызывает Batch.AddObject(Id, MoveTemp(Misc))
685 Вызывает Batch.AddObject(Id, MoveTemp(Mins))
686 Вызывает Batch.AddObject(Id, MoveTemp(Maxs))
687 Вызывает Batch.AddObject(Id, MoveTemp(Some))
```

<a id="sym-307316"></a>

## PlainProps::__anonddaa5b980b02

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 690 · function

```
PlainProps::__anonddaa5b980b02(TConstArrayView<FStructView> Objects, const FTestNameReader& Names)
```

Лямбда AST · строки 690–742

```
689 Захват лямбды — []
691 Перебор — for (const FStructView& Object : Objects.Left(3))
693   Объявляет — FTestMemberReader Members(Object);
694   Перебор — for (const char* MemberName : MemberNames)
696     Вызывает CHECK(Members.HasMore())
697     Вызывает CHECK(Names[Members.PeekName()] == MemberName)
698     Вызывает CHECK(Members.PeekKind() == EMemberKind::Leaf)
699     Операция — (void)Members.GrabLeaf()
703 Объявляет — FTestMemberReader Misc(Objects[0]);
704 Вызывает CHECK(Misc.GrabLeaf().AsFloat() == 32.f)
705 Вызывает CHECK(Misc.GrabLeaf().AsDouble() == 64.0)
706 Вызывает CHECK(Misc.GrabLeaf().AsS8() == int8(-8))
707 Вызывает CHECK(Misc.GrabLeaf().AsU8() == uint8(8))
708 Вызывает CHECK(Misc.GrabLeaf().AsS16() == int16(-16))
709 Вызывает CHECK(Misc.GrabLeaf().AsU16() == uint16(16))
710 Вызывает CHECK(Misc.GrabLeaf().AsS32() == int32(-32))
711 Вызывает CHECK(Misc.GrabLeaf().AsU32() == uint32(32))
712 Вызывает CHECK(Misc.GrabLeaf().AsS64() == int64(-64))
713 Вызывает CHECK(Misc.GrabLeaf().AsU64() == uint64(64))
715 Объявляет — FTestMemberReader Mins(Objects[1]);
716 Вызывает CHECK(Mins.GrabLeaf().AsFloat() == std::numeric_limits< float>::min())
717 Вызывает CHECK(Mins.GrabLeaf().AsDouble() == std::numeric_limits<double>::min())
718 Вызывает CHECK(Mins.GrabLeaf().AsS8() == std::numeric_limits< int8>::min())
719 Вызывает CHECK(Mins.GrabLeaf().AsU8() == std::numeric_limits< uint8>::min())
720 Вызывает CHECK(Mins.GrabLeaf().AsS16() == std::numeric_limits< int16>::min())
721 Вызывает CHECK(Mins.GrabLeaf().AsU16() == std::numeric_limits<uint16>::min())
722 Вызывает CHECK(Mins.GrabLeaf().AsS32() == std::numeric_limits< int32>::min())
723 Вызывает CHECK(Mins.GrabLeaf().AsU32() == std::numeric_limits<uint32>::min())
724 Вызывает CHECK(Mins.GrabLeaf().AsS64() == std::numeric_limits< int64>::min())
725 Вызывает CHECK(Mins.GrabLeaf().AsU64() == std::numeric_limits<uint64>::min())
727 Объявляет — FTestMemberReader Maxs(Objects[2]);
728 Вызывает CHECK(Maxs.GrabLeaf().AsFloat() == std::numeric_limits< float>::max())
729 Вызывает CHECK(Maxs.GrabLeaf().AsDouble() == std::numeric_limits<double>::max())
730 Вызывает CHECK(Maxs.GrabLeaf().AsS8() == std::numeric_limits< int8>::max())
731 Вызывает CHECK(Maxs.GrabLeaf().AsU8() == std::numeric_limits< uint8>::max())
732 Вызывает CHECK(Maxs.GrabLeaf().AsS16() == std::numeric_limits< int16>::max())
733 Вызывает CHECK(Maxs.GrabLeaf().AsU16() == std::numeric_limits<uint16>::max())
734 Вызывает CHECK(Maxs.GrabLeaf().AsS32() == std::numeric_limits< int32>::max())
735 Вызывает CHECK(Maxs.GrabLeaf().AsU32() == std::numeric_limits<uint32>::max())
736 Вызывает CHECK(Maxs.GrabLeaf().AsS64() == std::numeric_limits< int64>::max())
737 Вызывает CHECK(Maxs.GrabLeaf().AsU64() == std::numeric_limits<uint64>::max())
739 Объявляет — FTestMemberReader Some(Objects[3]);
740 Вызывает CHECK(Names[Some.PeekName()] == "S32")
741 Вызывает CHECK(Some.GrabLeaf().AsS32() == 0)
```

<a id="sym-307317"></a>

## PlainProps::__anonddaa5b980c02

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 750 · function

```
PlainProps::__anonddaa5b980c02(FTestBatchBuilder& Batch, FScratchAllocator& Scratch)
```

Лямбда AST · строки 750–777

```
749 Захват лямбды — []
751 Объявляет — FMemberSpec MemberTypes[] = {SpecHex8, SpecHex16, SpecHex32, SpecHex64};
752 Объявляет — FDeclId Id = Batch.DeclareStruct("Test", "Hex", MemberNames, MemberTypes, EMemberPresence::AllowSparse);
754 Объявляет — FMemberBuilder Misc, Mins, Maxs, Some;
756 Вызывает Misc.AddHex(Batch.NameMember("Hex8"), uint8(8))
757 Вызывает Misc.AddHex(Batch.NameMember("Hex16"), uint16(16))
758 Вызывает Misc.AddHex(Batch.NameMember("Hex32"), uint32(32))
759 Вызывает Misc.AddHex(Batch.NameMember("Hex64"), uint64(64))
761 Вызывает Mins.AddHex(Batch.NameMember("Hex8"), std::numeric_limits< uint8>::min())
762 Вызывает Mins.AddHex(Batch.NameMember("Hex16"), std::numeric_limits<uint16>::min())
763 Вызывает Mins.AddHex(Batch.NameMember("Hex32"), std::numeric_limits<uint32>::min())
764 Вызывает Mins.AddHex(Batch.NameMember("Hex64"), std::numeric_limits<uint64>::min())
766 Вызывает Maxs.AddHex(Batch.NameMember("Hex8"), std::numeric_limits< uint8>::max())
767 Вызывает Maxs.AddHex(Batch.NameMember("Hex16"), std::numeric_limits<uint16>::max())
768 Вызывает Maxs.AddHex(Batch.NameMember("Hex32"), std::numeric_limits<uint32>::max())
769 Вызывает Maxs.AddHex(Batch.NameMember("Hex64"), std::numeric_limits<uint64>::max())
771 Вызывает Some.AddHex(Batch.NameMember("Hex32"), uint32(0))
773 Вызывает Batch.AddObject(Id, MoveTemp(Misc))
774 Вызывает Batch.AddObject(Id, MoveTemp(Mins))
775 Вызывает Batch.AddObject(Id, MoveTemp(Maxs))
776 Вызывает Batch.AddObject(Id, MoveTemp(Some))
```

<a id="sym-307318"></a>

## PlainProps::__anonddaa5b980d02

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 779 · function

```
PlainProps::__anonddaa5b980d02(TConstArrayView<FStructView> Objects, const FTestNameReader& Names)
```

Лямбда AST · строки 779–813

```
778 Захват лямбды — []
780 Перебор — for (const FStructView& Object : Objects.Left(3))
782   Объявляет — FTestMemberReader Members(Object);
783   Перебор — for (const char* MemberName : MemberNames)
785     Вызывает CHECK(Members.HasMore())
786     Вызывает CHECK(Names[Members.PeekName()] == MemberName)
787     Вызывает CHECK(Members.PeekKind() == EMemberKind::Leaf)
788     Операция — (void)Members.GrabLeaf()
792 Объявляет — FTestMemberReader Misc(Objects[0]);
793 Вызывает CHECK(Misc.GrabLeaf().AsHex8() == uint8(8))
794 Вызывает CHECK(Misc.GrabLeaf().AsHex16() == uint16(16))
795 Вызывает CHECK(Misc.GrabLeaf().AsHex32() == uint32(32))
796 Вызывает CHECK(Misc.GrabLeaf().AsHex64() == uint64(64))
798 Объявляет — FTestMemberReader Mins(Objects[1]);
799 Вызывает CHECK(Mins.GrabLeaf().AsHex8() == std::numeric_limits< uint8>::min())
800 Вызывает CHECK(Mins.GrabLeaf().AsHex16() == std::numeric_limits<uint16>::min())
801 Вызывает CHECK(Mins.GrabLeaf().AsHex32() == std::numeric_limits<uint32>::min())
802 Вызывает CHECK(Mins.GrabLeaf().AsHex64() == std::numeric_limits<uint64>::min())
804 Объявляет — FTestMemberReader Maxs(Objects[2]);
805 Вызывает CHECK(Maxs.GrabLeaf().AsHex8() == std::numeric_limits< uint8>::max())
806 Вызывает CHECK(Maxs.GrabLeaf().AsHex16() == std::numeric_limits<uint16>::max())
807 Вызывает CHECK(Maxs.GrabLeaf().AsHex32() == std::numeric_limits<uint32>::max())
808 Вызывает CHECK(Maxs.GrabLeaf().AsHex64() == std::numeric_limits<uint64>::max())
810 Объявляет — FTestMemberReader Some(Objects[3]);
811 Вызывает CHECK(Names[Some.PeekName()] == "Hex32")
812 Вызывает CHECK(Some.GrabLeaf().AsHex32() == 0)
```

<a id="sym-307319"></a>

## PlainProps::__anonddaa5b980e02

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsTests.cpp, строка 819 · function

```
PlainProps::__anonddaa5b980e02(FTestBatchBuilder& Batch, FScratchAllocator& Scratch)
```

Лямбда AST · строки 819–848

```
818 Захват лямбды — []
820 Объявляет — FDeclId Char8Id = Batch.DeclareStruct("Test", "Char8", {"A", "B", "C", "D", "E", "F"}, Respec<6>(SpecUtf8), EMemberPresence::AllowSparse);
821 Объявляет — FDeclId Char16Id = Batch.DeclareStruct("Test", "Char16", {"A", "B", "C", "D", "E", "F"}, Respec<6>(SpecUtf16), EMemberPresence::AllowSparse);
822 Объявляет — FDeclId Char32Id = Batch.DeclareStruct("Test", "Char32", {"A", "B", "C", "D", "E", "F"}, Respec<6>(SpecUtf32), EMemberPresence::AllowSparse);
824 Объявляет — FMemberBuilder Char8, Char16, Char32;
826 Вызывает Char8.Add(Batch.NameMember("A"), u8'\0')
827 Вызывает Char8.Add(Batch.NameMember("B"), u8'\x1')
828 Вызывает Char8.Add(Batch.NameMember("C"), u8'\n')
829 Вызывает Char8.Add(Batch.NameMember("D"), u8'%')
830 Вызывает Char8.Add(Batch.NameMember("E"), u8'E')
831 Вызывает Char8.Add(Batch.NameMember("F"), u8'\x7F')
833 Вызывает Char16.Add(Batch.NameMember("A"), u'\0')
834 Вызывает Char16.Add(Batch.NameMember("B"), u'\x0024')
835 Вызывает Char16.Add(Batch.NameMember("C"), u'\xD7FF')
836 Вызывает Char16.Add(Batch.NameMember("D"), u'\xE000')
837 Вызывает Char16.Add(Batch.NameMember("E"), u'\x20AC')
838 Вызывает Char16.Add(Batch.NameMember("F"), u'\xFFFD')
841 Вызывает Char32.Add(Batch.NameMember("A"), U'\0')
842 Вызывает Char32.Add(Batch.NameMember("B"), U'\x1')
843 Вызывает Char32.Add(Batch.NameMember("C"), U'C')
845 Вызывает Batch.AddObject(Char8Id, MoveTemp(Char8))
846 Вызывает Batch.AddObject(Char16Id, MoveTemp(Char16))
847 Вызывает Batch.AddObject(Char32Id, MoveTemp(Char32))
```

<a id="sym-307320"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 31 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPlainPropsUeCoreTests,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-307321"></a>

## PlainProps::UE::Test::GDebug

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 37 · prototype

```
FDebugIds PlainProps::UE::Test::GDebug(GNames)
```

Реализация для этой записи пока не установлена.

<a id="sym-307322"></a>

## PlainProps::UE::Test::GEnums

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 38 · prototype

```
FEnumDeclarations PlainProps::UE::Test::GEnums(GDebug)
```

Реализация для этой записи пока не установлена.

<a id="sym-307323"></a>

## PlainProps::UE::Test::GSchemas

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 39 · prototype

```
FSchemaBindings PlainProps::UE::Test::GSchemas(GDebug)
```

Реализация для этой записи пока не установлена.

<a id="sym-307324"></a>

## PlainProps::UE::Test::GCustoms

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 40 · prototype

```
FCustomBindingsBottom PlainProps::UE::Test::GCustoms(GDebug)
```

Реализация для этой записи пока не установлена.

<a id="sym-307325"></a>

## PlainProps::UE::Test::GDeltaCustoms

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 41 · prototype

```
FCustomBindingsOverlay PlainProps::UE::Test::GDeltaCustoms(GCustoms)
```

Реализация для этой записи пока не установлена.

<a id="sym-307326"></a>

## PlainProps::UE::Test::GNumeralGenerator

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 42 · prototype

```
FNumeralGenerator PlainProps::UE::Test::GNumeralGenerator(GNames)
```

Реализация для этой записи пока не установлена.

<a id="sym-307327"></a>

## PlainProps::UE::Test::FRuntimeIds::IndexNumeral

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 46 · function

```
FMemberId PlainProps::UE::Test::FRuntimeIds::IndexNumeral(uint16 Numeral)
```

Возвращает результат GNumeralGenerator.Make с аргументами Numeral. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает GNumeralGenerator.Make(Numeral)
```

<a id="sym-307328"></a>

## PlainProps::UE::Test::FRuntimeIds::IndexName

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 47 · function

```
FNameId PlainProps::UE::Test::FRuntimeIds::IndexName(FAnsiStringView Name)
```

AST · строки 47–47

```
47 Возвращает GNames.MakeName(FName(Name))
```

<a id="sym-307329"></a>

## PlainProps::UE::Test::FRuntimeIds::IndexMember

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 48 · function

```
FMemberId PlainProps::UE::Test::FRuntimeIds::IndexMember(FAnsiStringView Name)
```

AST · строки 48–48

```
48 Возвращает GNames.NameMember(FName(Name))
```

<a id="sym-307330"></a>

## PlainProps::UE::Test::FRuntimeIds::IndexTypename

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 49 · function

```
FConcreteTypenameId PlainProps::UE::Test::FRuntimeIds::IndexTypename(FAnsiStringView Name)
```

AST · строки 49–49

```
49 Возвращает GNames.NameType(FName(Name))
```

<a id="sym-307331"></a>

## PlainProps::UE::Test::FRuntimeIds::IndexScope

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 50 · function

```
FFlatScopeId PlainProps::UE::Test::FRuntimeIds::IndexScope(FAnsiStringView Name)
```

AST · строки 50–50

```
50 Возвращает GNames.NameScope(FName(Name))
```

<a id="sym-307332"></a>

## PlainProps::UE::Test::FRuntimeIds::IndexEnum

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 51 · function

```
FEnumId PlainProps::UE::Test::FRuntimeIds::IndexEnum(FType Type)
```

Возвращает результат GNames.IndexEnum с аргументами Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает GNames.IndexEnum(Type)
```

<a id="sym-307333"></a>

## PlainProps::UE::Test::FRuntimeIds::IndexStruct

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 52 · function

```
FStructId PlainProps::UE::Test::FRuntimeIds::IndexStruct(FType Type)
```

Возвращает результат GNames.IndexStruct с аргументами Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает GNames.IndexStruct(Type)
```

<a id="sym-307334"></a>

## PlainProps::UE::Test::FRuntimeIds::GetIndexer

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 53 · function

```
FIdIndexerBase & PlainProps::UE::Test::FRuntimeIds::GetIndexer()
```

Границы Ctags · строки 53–53

```
53 Возвращает GNames
```

<a id="sym-307335"></a>

## PlainProps::UE::Test::FDefaultRuntime::GetEnums

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 63 · function

```
FEnumDeclarations & PlainProps::UE::Test::FDefaultRuntime::GetEnums()
```

Границы Ctags · строки 63–63

```
63 Возвращает GEnums
```

<a id="sym-307336"></a>

## PlainProps::UE::Test::FDefaultRuntime::GetSchemas

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 64 · function

```
FSchemaBindings & PlainProps::UE::Test::FDefaultRuntime::GetSchemas()
```

Границы Ctags · строки 64–64

```
64 Возвращает GSchemas
```

<a id="sym-307337"></a>

## PlainProps::UE::Test::FDefaultRuntime::GetCustoms

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 65 · function

```
FCustomBindings & PlainProps::UE::Test::FDefaultRuntime::GetCustoms()
```

Границы Ctags · строки 65–65

```
65 Возвращает GCustoms
```

<a id="sym-307338"></a>

## PlainProps::UE::Test::FDeltaRuntime::GetCustoms

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 74 · function

```
FCustomBindings & PlainProps::UE::Test::FDeltaRuntime::GetCustoms()
```

Границы Ctags · строки 74–74

```
74 Возвращает GDeltaCustoms
```

<a id="sym-307339"></a>

## PlainProps::UE::Test::FNameBinding::FNameBinding

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 94 · function

```
PlainProps::UE::Test::FNameBinding::FNameBinding()
```

AST · строки 94–97

```
95 Инициализирует — : Id(IndexStructDualId<FRuntimeIds, TTypename<FName>>()) , IdxName(FRuntimeIds::IndexMember("Idx"))
97 Пустое тело функции.
```

<a id="sym-307340"></a>

## PlainProps::UE::Test::FNameBinding::Declare

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 99 · function

```
FStructDeclarationPtr PlainProps::UE::Test::FNameBinding::Declare() const
```

AST · строки 99–102

```
101 Возвращает PlainProps::Declare({Id, NoId, 0, EMemberPresence::RequireAll, {IdxName}, {Specify<int32>()}})
```

<a id="sym-307341"></a>

## PlainProps::UE::Test::FNameBinding::SaveCustom

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 104 · function

```
void PlainProps::UE::Test::FNameBinding::SaveCustom(FMemberBuilder & Dst,const void * Src,FBaseline,const FSaveContext & Ctx)
```

AST · строки 104–108

```
106 Объявляет — FSetElementId Idx = Names.Add(*static_cast<const FName*>(Src));
107 Вызывает Dst.Add(IdxName, Idx.AsInteger())
```

<a id="sym-307342"></a>

## PlainProps::UE::Test::FNameBinding::LoadCustom

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 110 · function

```
void PlainProps::UE::Test::FNameBinding::LoadCustom(void * Dst,FStructLoadView Src,ECustomLoadMethod) const
```

AST · строки 110–114

```
112 Объявляет — FSetElementId Idx = FSetElementId::FromInteger(FMemberLoader(Src).GrabLeaf().AsS32());
113 Записывает в *static_cast<FName*>(Dst) значение Names.Get(Idx)
```

<a id="sym-307343"></a>

## PlainProps::UE::Test::FNameBinding::DiffCustom

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 116 · function

```
bool PlainProps::UE::Test::FNameBinding::DiffCustom(const void * StructA,const void * StructB,const FBindContext &) const
```

AST · строки 116–121

```
118 Объявляет — FName A = *static_cast<const FName*>(StructA);
119 Объявляет — FName B = *static_cast<const FName*>(StructB);
120 Возвращает !A.IsEqual(B, ENameCase::CaseSensitive)
```

<a id="sym-307344"></a>

## PlainProps::UE::Test::FBatchSaver::FBatchSaver

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 129 · prototype

```
PlainProps::UE::Test::FBatchSaver::FBatchSaver(const FCustomBindings & CustomBase)
```

[Разбор связанной реализации](symbols-0308.md#sym-307349)

<a id="sym-307345"></a>

## PlainProps::UE::Test::FBatchSaver::~FBatchSaver

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 130 · function

```
PlainProps::UE::Test::FBatchSaver::~FBatchSaver()
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-307346"></a>

## PlainProps::UE::Test::FBatchSaver::Save

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 133 · prototype

```
void PlainProps::UE::Test::FBatchSaver::Save(T && Object)
```

[Разбор связанной реализации](symbols-0308.md#sym-307350)

<a id="sym-307347"></a>

## PlainProps::UE::Test::FBatchSaver::SaveDelta

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 135 · prototype

```
bool PlainProps::UE::Test::FBatchSaver::SaveDelta(const T & Object,const T & Default)
```

[Разбор связанной реализации](symbols-0308.md#sym-307351)

<a id="sym-307348"></a>

## PlainProps::UE::Test::FBatchSaver::Write

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 137 · prototype

```
TArray64<uint8> PlainProps::UE::Test::FBatchSaver::Write(TArray<FStructId> * OutMemoryIds) const
```

[Разбор связанной реализации](symbols-0308.md#sym-307354)

<a id="sym-307349"></a>

## PlainProps::UE::Test::FBatchSaver::FBatchSaver

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 147 · function

```
PlainProps::UE::Test::FBatchSaver::FBatchSaver(const FCustomBindings & Underlay)
```

AST · строки 147–151

```
148 Инициализирует — : Customs(Underlay)
150 Вызывает Customs.BindStruct(UpCast(SavedNames.Id), SavedNames, SavedNames.Declare(), {})
```

<a id="sym-307350"></a>

## PlainProps::UE::Test::FBatchSaver::Save

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 154 · function

```
void PlainProps::UE::Test::FBatchSaver::Save(T && Object)
```

AST · строки 154–158

```
156 Объявляет — FBothStructId Id = IndexStructBothId<FRuntimeIds, TTypename<std::remove_reference_t<T>>>();
157 Вызывает SavedObjects.Emplace(Id.DeclId, SaveStruct(&Object, Id.BindId, {{GSchemas, Customs}, Scratch}))
```

<a id="sym-307351"></a>

## PlainProps::UE::Test::FBatchSaver::SaveDelta

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 161 · function

```
bool PlainProps::UE::Test::FBatchSaver::SaveDelta(const T & Object,const T & Default)
```

AST · строки 161–170

```
163 Объявляет — FBothStructId Id = IndexStructBothId<FRuntimeIds, TTypename<std::remove_reference_t<T>>>();
164 Если (const FBuiltStruct* Delta = SaveStructDeltaIfDiff(&Object, &Default, Id.BindId, {{GSchemas, Customs}, Scratch}))
166   Вызывает SavedObjects.Emplace(Id.DeclId, MoveTemp(Delta))
167   Возвращает true
169 Возвращает false
```

<a id="sym-307352"></a>

## PlainProps::UE::Test::WriteNumAndArray

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 173 · function

```
void PlainProps::UE::Test::WriteNumAndArray(TArray64<uint8> & Out,const ArrayType & Items)
```

AST · строки 173–177

```
175 Вызывает WriteInt(Out, IntCastChecked<uint32>(Items.Num()))
176 Вызывает WriteArray(Out, Items)
```

<a id="sym-307353"></a>

## PlainProps::UE::Test::GrabNumAndArray

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 180 · function

```
TConstArrayView<T> PlainProps::UE::Test::GrabNumAndArray(FByteReader & It)
```

AST · строки 180–184

```
182 Объявляет — uint32 Num = It.Grab<uint32>();
183 Возвращает MakeArrayView(reinterpret_cast<const T*>(It.GrabBytes(Num * sizeof(T))), Num)
```

<a id="sym-307354"></a>

## PlainProps::UE::Test::FBatchSaver::Write

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 188 · function

```
TArray64<uint8> PlainProps::UE::Test::FBatchSaver::Write(TArray<FStructId> * OutMemoryIds) const
```

AST · строки 188–247

```
190 Объявляет — ESchemaFormat Format = OutMemoryIds ? ESchemaFormat::InMemoryNames : ESchemaFormat::StableNames;
193 Объявляет — const FBindDeclarations Types(GEnums, Customs, GSchemas);
194 Объявляет — FSchemasBuilder SchemaBuilders(GNames, Types, Scratch, Format);
195 Перебор — for (const IdBuiltStructPair& Object : SavedObjects)
197   Вызывает SchemaBuilders.NoteStructAndMembers(Object.Key, *Object.Value)
199 Объявляет — FBuiltSchemas Schemas = SchemaBuilders.Build();
200 Если (OutMemoryIds)
202   Записывает в *OutMemoryIds значение ExtractRuntimeIds(Schemas)
206 Объявляет — FWriter Writer(GNames, Types, Schemas, Format);
207 Объявляет — TArray<FSensitiveName> UsedNames;
208 Вызывает UsedNames.Reserve(Writer.GetUsedNames().Num())
209 Перебор — for (FNameId Name : Writer.GetUsedNames())
211   Вызывает UsedNames.Add(GNames.ResolveName(Name))
215 Объявляет — TArray64<uint8> Out;
216 Вызывает WriteInt(Out, Magics[0])
217 Вызывает WriteNumAndArray(Out, TArrayView<const FSensitiveName, int32>(UsedNames))
220 Вызывает WriteInt(Out, Magics[1])
221 Вызывает WriteAlignmentPadding<uint32>(Out)
222 Объявляет — TArray64<uint8> Tmp;
223 Вызывает Writer.WriteSchemas(/* Out */ Tmp)
224 Вызывает WriteNumAndArray(Out, TArrayView<const uint8, int64>(Tmp))
225 Вызывает Tmp.Reset()
228 Вызывает WriteInt(Out, Magics[2])
229 Перебор — for (const TPair<FStructId, const FBuiltStruct*>& Object : SavedObjects)
231   Вызывает WriteInt(/* out */ Tmp, Magics[3])
232   Вызывает WriteInt(/* out */ Tmp, Writer.GetWriteId(Object.Key).Get().Idx)
233   Вызывает Writer.WriteMembers(/* out */ Tmp, Object.Key, *Object.Value)
234   Вызывает WriteSkippableSlice(Out, Tmp)
235   Вызывает Tmp.Reset()
239 Вызывает WriteSkippableSlice(Out, TConstArrayView64<uint8>())
240 Вызывает WriteInt(Out, Magics[4])
243 Вызывает WriteNumAndArray(Out, SavedNames.Names.Array())
244 Вызывает WriteInt(Out, Magics[5])
246 Возвращает Out
```

<a id="sym-307355"></a>

## PlainProps::UE::Test::FStableNameBatchIds::FStableNameBatchIds

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 255 · function

```
PlainProps::UE::Test::FStableNameBatchIds::FStableNameBatchIds(FSchemaBatchId Batch,TConstArrayView<FSensitiveName> InNames)
```

AST · строки 255–255

```
255 Инициализирует — : FStableBatchIds(Batch), Names(InNames)
255 Пустое тело функции.
```

<a id="sym-307356"></a>

## PlainProps::UE::Test::FStableNameBatchIds::NumNames

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 258 · function

```
uint32 PlainProps::UE::Test::FStableNameBatchIds::NumNames() const
```

AST · строки 258–258

```
258 Возвращает static_cast<uint32>(Names.Num())
```

<a id="sym-307357"></a>

## PlainProps::UE::Test::FStableNameBatchIds::AppendString

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 259 · function

```
void PlainProps::UE::Test::FStableNameBatchIds::AppendString(FUtf8Builder & Out,FNameId Name) const
```

AST · строки 259–259

```
259 Вызывает Names[Name.Idx].AppendString(Out)
```

<a id="sym-307358"></a>

## PlainProps::UE::Test::FTranslationBatchIds::FTranslationBatchIds

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 269 · function

```
PlainProps::UE::Test::FTranslationBatchIds::FTranslationBatchIds(FSchemaBatchId Batch,FIdBinding && InBinding)
```

AST · строки 269–269

```
269 Инициализирует — : FBatchIds(Batch), Binding(InBinding)
269 Пустое тело функции.
```

<a id="sym-307359"></a>

## PlainProps::UE::Test::FTranslationBatchIds::NumNames

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 271 · function

```
uint32 PlainProps::UE::Test::FTranslationBatchIds::NumNames() const
```

Возвращает результат GNames.NumNames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–271

```
271 Возвращает GNames.NumNames()
```

<a id="sym-307360"></a>

## PlainProps::UE::Test::FTranslationBatchIds::AppendString

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 272 · function

```
void PlainProps::UE::Test::FTranslationBatchIds::AppendString(FUtf8Builder & Out,FNameId Name) const
```

AST · строки 272–272

```
272 Вызывает PlainProps::AppendString(Out, GNames.ResolveName(Name))
```

<a id="sym-307361"></a>

## PlainProps::UE::Test::FTranslationBatchIds::AppendString

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 273 · function

```
void PlainProps::UE::Test::FTranslationBatchIds::AppendString(FUtf8Builder & Out,FTypenameId Typename) const
```

Передаёт управление GNames.AppendString с аргументами Out, Typename. Сам вызов записан как отдельная инструкция.

AST · строки 273–273

```
273 Вызывает GNames.AppendString(Out, Typename)
```

<a id="sym-307362"></a>

## PlainProps::UE::Test::FTranslationBatchIds::AppendString

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 274 · function

```
void PlainProps::UE::Test::FTranslationBatchIds::AppendString(FUtf8Builder & Out,FScopeId Scope) const
```

Передаёт управление GNames.AppendString с аргументами Out, Scope. Сам вызов записан как отдельная инструкция.

AST · строки 274–274

```
274 Вызывает GNames.AppendString(Out, Scope)
```

<a id="sym-307363"></a>

## PlainProps::UE::Test::FTranslationBatchIds::NumNestedScopes

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 276 · function

```
uint32 PlainProps::UE::Test::FTranslationBatchIds::NumNestedScopes() const
```

AST · строки 276–276

```
276 Возвращает static_cast<uint32>(Binding.NestedScopes.Num())
```

<a id="sym-307364"></a>

## PlainProps::UE::Test::FTranslationBatchIds::NumParametricTypes

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 277 · function

```
uint32 PlainProps::UE::Test::FTranslationBatchIds::NumParametricTypes() const
```

AST · строки 277–277

```
277 Возвращает static_cast<uint32>(Binding.ParametricTypes.Num())
```

<a id="sym-307365"></a>

## PlainProps::UE::Test::FTranslationBatchIds::Resolve

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 278 · function

```
FNestedScope PlainProps::UE::Test::FTranslationBatchIds::Resolve(FNestedScopeId Id) const
```

AST · строки 278–278

```
278 Возвращает GNames.Resolve(Binding.Remap(Id))
```

<a id="sym-307366"></a>

## PlainProps::UE::Test::FTranslationBatchIds::Resolve

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 279 · function

```
FParametricTypeView PlainProps::UE::Test::FTranslationBatchIds::Resolve(FParametricTypeId Id) const
```

AST · строки 279–279

```
279 Возвращает GNames.Resolve(Binding.Remap(Id))
```

<a id="sym-307367"></a>

## PlainProps::UE::Test::RoundtripText

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 282 · function

```
void PlainProps::UE::Test::RoundtripText(const FBatchIds & BatchIds,TConstArrayView<FStructView> Objects,ESchemaFormat Format)
```

AST · строки 282–324

```
285 Объявляет — TUtf8StringBuilder<4096> Yaml;
286 Вызывает PrintYamlBatch(Yaml, BatchIds, Objects)
287 Объявляет — FUtf8StringView YamlView = Yaml.ToView();
290 Объявляет — auto Wide = StringCast<TCHAR>(YamlView.GetData(), YamlView.Len());
291 Вызывает UE_LOGF(LogPlainPropsUeCoreTests, Log, "Schemas with %ls:\n%.*ls", Format == ESchemaFormat::InMemoryNames ? TEXT("InMemoryNames") : TEXT("StableNames"), Wide.Length(), Wide.Get())
296 Объявляет — TArray64<uint8> Data;
297 Объявляет — TArray<FStructView> ParsedObjects;
298 Объявляет — FSchemaBatchId ParsedBatch = ParseYamlBatch(Data, ParsedObjects, YamlView);
300 Если (Format == ESchemaFormat::StableNames)
303   Вызывает CHECK_FALSE(DiffSchemas(BatchIds.GetBatchId(), ParsedBatch))
306   Вызывает CHECK(Objects.Num() == ParsedObjects.Num())
307   Объявляет — const int32 NumObjects = FMath::Min(Objects.Num(), ParsedObjects.Num());
308   Цикл — for (int32 I = 0; I < NumObjects; ++I)
310     Объявляет — FStructView In = Objects[I];
311     Объявляет — FStructView Parsed = ParsedObjects[I];
312     Объявляет — FReadDiffPath DiffPath;
313     Если (DiffStruct(In, Parsed, DiffPath))
315       Объявляет — TUtf8StringBuilder<256> Diff;
316       Вызывает PrintDiff(Diff, BatchIds, DiffPath)
317       Вызывает FAIL_CHECK(FString::Printf(TEXT("Diff in '%s' in Objects[%d]"), *Print(Diff.ToString()), I))
323 Вызывает UnmountReadSchemas(ParsedBatch)
```

<a id="sym-307368"></a>

## PlainProps::UE::Test::PrintLoadStruct

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 326 · function

```
void PlainProps::UE::Test::PrintLoadStruct(const FBatchIds & BatchIds,FStructView StructView,int32 LoadIdx)
```

AST · строки 326–337

```
328 Объявляет — TUtf8StringBuilder<4096> YamlString;
330 Объявляет — FYamlBuilderPtr YamlBuilder = MakeYamlBuilder(YamlString);
331 Объявляет — FBatchPrinter Printer(*YamlBuilder, BatchIds);
332 Вызывает Printer.PrintObjects({StructView})
334 Объявляет — FUtf8StringView YamlView = YamlString.ToView();
335 Объявляет — auto Wide = StringCast<TCHAR>(YamlView.GetData(), YamlView.Len());
336 Вызывает UE_LOGF(LogPlainPropsUeCoreTests, Log, "LoadStruct %d:\n%.*ls", LoadIdx, Wide.Length(), Wide.Get())
```

<a id="sym-307369"></a>

## PlainProps::UE::Test::FBatchLoader::FBatchLoader

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 344 · function

```
PlainProps::UE::Test::FBatchLoader::FBatchLoader(FMemoryView Data,const FCustomBindings & Underlay,TConstArrayView<FStructId> InRuntimeIds)
```

AST · строки 344–411

```
345 Инициализирует — : Customs(Underlay) , Format(InRuntimeIds.IsEmpty() ? ESchemaFormat::StableNames : ESchemaFormat::InMemoryNames)
349 Объявляет — FByteReader It(Data);
350 Вызывает CHECK(It.Grab<uint32>() == Magics[0])
351 Записывает в Names значение GrabNumAndArray<FSensitiveName>(It)
352 Вызывает CHECK(Names.IsEmpty() != InRuntimeIds.IsEmpty())
355 Вызывает CHECK(It.Grab<uint32>() == Magics[1])
356 Вызывает It.SkipAlignmentPadding<uint32>()
357 Объявляет — uint32 SchemasSize = It.Grab<uint32>();
358 Объявляет — FMemoryView SavedSchemasView = It.GrabSlice(SchemasSize);
359 Записывает в SavedSchemas значение ValidateSchemas(SavedSchemasView)
360 Вызывает CHECK(It.Grab<uint32>() == Magics[2])
363 Объявляет — FSchemaBatchId Batch;
364 Объявляет — TOptional<FIdTranslator> RuntimeIds;
365 Если (InRuntimeIds.IsEmpty())
368   Вызывает RuntimeIds.Emplace(GNames, Names, *SavedSchemas)
369   Записывает в TranslatedSchemas значение CreateTranslatedSchemas(*SavedSchemas, RuntimeIds->Translation)
370   Записывает в Batch значение MountReadSchemas(TranslatedSchemas)
372 Иначе
375   Записывает в Batch значение MountReadSchemas(SavedSchemas)
377   Объявляет — TArray<FStructId> ExpectedRuntimeIds = IndexStructRuntimeIds(*SavedSchemas, GNames);
378   Вызывает check(EqualItems(ExpectedRuntimeIds, InRuntimeIds))
382 Цикл с условием — while (uint64 NumBytes = It.GrabVarIntU())
384   Объявляет — FByteReader ObjIt(It.GrabSlice(NumBytes));
385   Вызывает CHECK(ObjIt.Grab<uint32>() == Magics[3])
386   Объявляет — FStructSchemaId Schema = { ObjIt.Grab<uint32>() };
387   Вызывает Objects.Add({ { Schema, Batch }, ObjIt })
390 Вызывает CHECK(It.Grab<uint32>() == Magics[4])
391 Вызывает CHECK(!Objects.IsEmpty())
394 Вызывает NameBinding.Names.Append(GrabNumAndArray<FName>(It))
395 Вызывает Customs.BindStruct(UpCast(NameBinding.Id), NameBinding, NameBinding.Declare(), {})
396 Вызывает CHECK(It.Grab<uint32>() == Magics[5])
399 Объявляет — TConstArrayView<FStructId> LoadStructIds = RuntimeIds ? RuntimeIds->Translation.GetStructIds(SavedSchemas->NumStructSchemas) : InRuntimeIds;
400 Записывает в Plans значение CreateLoadPlans(Batch, Customs, GSchemas, LoadStructIds, Format)
403 Если (RuntimeIds)
405   Записывает в LoadBatchIds значение MakeUnique<FTranslationBatchIds>(Batch, MoveTemp(RuntimeIds->Translation))
407 Иначе
409   Записывает в LoadBatchIds значение MakeUnique<FMemoryBatchIds>(Batch, GNames)
```

<a id="sym-307370"></a>

## PlainProps::UE::Test::FBatchLoader::~FBatchLoader

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 413 · function

```
PlainProps::UE::Test::FBatchLoader::~FBatchLoader()
```

AST · строки 413–422

```
415 Вызывает CHECK(LoadIdx == Objects.Num())
416 Вызывает Plans.Reset()
417 Вызывает UnmountReadSchemas(Objects[0].Schema.Batch)
418 Если (TranslatedSchemas)
420   Вызывает DestroyTranslatedSchemas(TranslatedSchemas)
```

<a id="sym-307371"></a>

## PlainProps::UE::Test::FBatchLoader::RoundtripText

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 424 · function

```
void PlainProps::UE::Test::FBatchLoader::RoundtripText() const
```

AST · строки 424–445

```
426 Если (Format == ESchemaFormat::StableNames)
430   Объявляет — FSchemaBatchId Batch = MountReadSchemas(SavedSchemas);
431   Объявляет — TArray<FStructView> StableObjects(Objects);
432   Перебор — for (FStructView& Struct : StableObjects)
434     Записывает в Struct.Schema.Batch значение Batch
437   Объявляет — FStableNameBatchIds StableBatchIds(Batch, Names);
438   Вызывает PlainProps::UE::Test::RoundtripText(StableBatchIds, StableObjects, Format)
439   Вызывает UnmountReadSchemas(Batch)
441 Иначе
443   Вызывает PlainProps::UE::Test::RoundtripText(*LoadBatchIds, Objects, Format)
```

<a id="sym-307372"></a>

## PlainProps::UE::Test::FBatchLoader::Load

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 448 · function

```
T PlainProps::UE::Test::FBatchLoader::Load()
```

AST · строки 448–453

```
450 Объявляет — T Out;
451 Вызывает LoadInto(Out)
452 Возвращает MoveTemp(Out)
```

<a id="sym-307373"></a>

## PlainProps::UE::Test::FBatchLoader::Load

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 456 · function

```
T PlainProps::UE::Test::FBatchLoader::Load(const T & Original)
```

AST · строки 456–461

```
458 Объявляет — T Out = Original;
459 Вызывает LoadInto(Out)
460 Возвращает MoveTemp(Out)
```

<a id="sym-307374"></a>

## PlainProps::UE::Test::FBatchLoader::LoadInto

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 464 · function

```
void PlainProps::UE::Test::FBatchLoader::LoadInto(T & Out)
```

AST · строки 464–470

```
466 Объявляет — FStructView In = Objects[LoadIdx];
467 Вызывает PrintLoadStruct(*LoadBatchIds, In, LoadIdx)
468 Вызывает LoadStruct(&Out, In.Values, In.Schema.Id, *Plans)
469 Операция — ++LoadIdx
```

<a id="sym-307375"></a>

## PlainProps::UE::Test::FBatchLoader::GetBatchIds

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 472 · function

```
const FBatchIds & PlainProps::UE::Test::FBatchLoader::GetBatchIds()
```

Границы Ctags · строки 472–472

```
472 Возвращает *LoadBatchIds
```

<a id="sym-307376"></a>

## PlainProps::UE::Test::Run

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 487 · function

```
void PlainProps::UE::Test::Run(void (* Save)(FBatchSaver &),void (* Load)(FBatchLoader &),const FCustomBindings & Customs=GCustoms)
```

AST · строки 487–503

```
489 Перебор — for (ESchemaFormat Format : {ESchemaFormat::StableNames, ESchemaFormat::InMemoryNames})
491   Объявляет — TArray64<uint8> Data;
492   Объявляет — TArray<FStructId> RuntimeIds;
494   Объявляет — FBatchSaver Batch(Customs);
495   Вызывает Save(Batch)
496   Записывает в Data значение Batch.Write(Format == ESchemaFormat::InMemoryNames ? &RuntimeIds : nullptr)
499   Объявляет — FBatchLoader Batch(MakeMemoryView(Data), Customs, MakeArrayView(RuntimeIds));
500   Вызывает Batch.RoundtripText()
501   Вызывает Load(Batch)
```

<a id="sym-307377"></a>

## PlainProps::UE::Test::PP_REFLECT_STRUCT

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 544 · prototype

```
PlainProps::UE::Test::PP_REFLECT_STRUCT(PlainProps::UE::Test,FInt,void,X)
```

[Одноимённые определения макроса](macros.md#macro-1651)

<a id="sym-307378"></a>

## PlainProps::UE::Test::operator ==

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 545 · function

```
bool PlainProps::UE::Test::operator ==(FInt A,FInt B)
```

Результат определяет оператор == для левого операнда A.X и правого операнда B.X.

AST · строки 545–545

```
545 Возвращает A.X == B.X
```

<a id="sym-307379"></a>

## PlainProps::UE::Test::GetTypeHash

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 546 · function

```
uint32 PlainProps::UE::Test::GetTypeHash(FInt I)
```

AST · строки 546–546

```
546 Возвращает ::GetTypeHash(I.X)
```

<a id="sym-307380"></a>

## PlainProps::UE::Test::PP_REFLECT_ENUM

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 552 · prototype

```
PlainProps::UE::Test::PP_REFLECT_ENUM(PlainProps::UE::Test,EFlat1,A,B)
```

[Одноимённые определения макроса](macros.md#macro-1649)

<a id="sym-307381"></a>

## PlainProps::UE::Test::PP_REFLECT_ENUM

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 553 · prototype

```
PlainProps::UE::Test::PP_REFLECT_ENUM(PlainProps::UE::Test,EFlat2,A,B)
```

[Одноимённые определения макроса](macros.md#macro-1649)

<a id="sym-307382"></a>

## PlainProps::UE::Test::PP_REFLECT_ENUM

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 554 · prototype

```
PlainProps::UE::Test::PP_REFLECT_ENUM(PlainProps::UE::Test,EFlag1,A,B)
```

[Одноимённые определения макроса](macros.md#macro-1649)

<a id="sym-307383"></a>

## PlainProps::UE::Test::PP_REFLECT_ENUM

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 555 · prototype

```
PlainProps::UE::Test::PP_REFLECT_ENUM(PlainProps::UE::Test,EFlag2,A,B)
```

[Одноимённые определения макроса](macros.md#macro-1649)

<a id="sym-307384"></a>

## PlainProps::UE::Test::PP_REFLECT_STRUCT

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 566 · prototype

```
PlainProps::UE::Test::PP_REFLECT_STRUCT(PlainProps::UE::Test,FEnums,void,Flat1,Flat2,Flag1,Flag2)
```

[Одноимённые определения макроса](macros.md#macro-1651)

<a id="sym-307385"></a>

## PlainProps::UE::Test::PP_REFLECT_ENUM

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 570 · prototype

```
PlainProps::UE::Test::PP_REFLECT_ENUM(PlainProps::UE::Test,EByteFlat,EByteFlat_A,EByteFlat_B)
```

[Одноимённые определения макроса](macros.md#macro-1649)

<a id="sym-307386"></a>

## PlainProps::UE::Test::PP_REFLECT_ENUM

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 571 · prototype

```
PlainProps::UE::Test::PP_REFLECT_ENUM(PlainProps::UE::Test,EByteFlag,EByteFlag_A,EByteFlag_B)
```

[Одноимённые определения макроса](macros.md#macro-1649)

<a id="sym-307387"></a>

## PlainProps::UE::Test::PP_REFLECT_STRUCT

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 582 · prototype

```
PlainProps::UE::Test::PP_REFLECT_STRUCT(PlainProps::UE::Test,FEnumAsBytes,void,Flat,Flag,FlatAsByte,FlagAsByte)
```

[Одноимённые определения макроса](macros.md#macro-1651)

<a id="sym-307388"></a>

## PlainProps::UE::Test::FLeafArrays::operator ==

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 589 · prototype

```
bool PlainProps::UE::Test::FLeafArrays::operator ==(const FLeafArrays &) const
```

Явное объявление · строки 589–589

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-307389"></a>

## PlainProps::UE::Test::PP_REFLECT_STRUCT

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 591 · prototype

```
PlainProps::UE::Test::PP_REFLECT_STRUCT(PlainProps::UE::Test,FLeafArrays,void,Bits,Bobs)
```

[Одноимённые определения макроса](macros.md#macro-1651)

<a id="sym-307390"></a>

## PlainProps::UE::Test::FComplexArrays::operator ==

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 600 · prototype

```
bool PlainProps::UE::Test::FComplexArrays::operator ==(const FComplexArrays &) const
```

Явное объявление · строки 600–600

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-307391"></a>

## PlainProps::UE::Test::PP_REFLECT_STRUCT

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 602 · prototype

```
PlainProps::UE::Test::PP_REFLECT_STRUCT(PlainProps::UE::Test,FComplexArrays,void,Str,Enums,Misc,Nested)
```

[Одноимённые определения макроса](macros.md#macro-1651)

<a id="sym-307392"></a>

## PlainProps::UE::Test::FNames::operator ==

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 609 · prototype

```
bool PlainProps::UE::Test::FNames::operator ==(const FNames &) const
```

Явное объявление · строки 609–609

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-307393"></a>

## PlainProps::UE::Test::PP_REFLECT_STRUCT

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 611 · prototype

```
PlainProps::UE::Test::PP_REFLECT_STRUCT(PlainProps::UE::Test,FNames,void,Name,Names)
```

[Одноимённые определения макроса](macros.md#macro-1651)

<a id="sym-307394"></a>

## PlainProps::UE::Test::FSensitive::operator ==

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 621 · prototype

```
bool PlainProps::UE::Test::FSensitive::operator ==(const FSensitive &) const
```

Явное объявление · строки 621–621

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-307395"></a>

## PlainProps::UE::Test::PP_REFLECT_STRUCT

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 623 · prototype

```
PlainProps::UE::Test::PP_REFLECT_STRUCT(PlainProps::UE::Test,FSensitive,void,X,X_0,X_1,x,x_0,x_1)
```

[Одноимённые определения макроса](macros.md#macro-1651)

<a id="sym-307396"></a>

## PlainProps::UE::Test::FSensitiveReversed::operator ==

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 633 · prototype

```
bool PlainProps::UE::Test::FSensitiveReversed::operator ==(const FSensitiveReversed &) const
```

Явное объявление · строки 633–633

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-307397"></a>

## PlainProps::UE::Test::PP_REFLECT_STRUCT

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 635 · prototype

```
PlainProps::UE::Test::PP_REFLECT_STRUCT(PlainProps::UE::Test,FSensitiveReversed,void,x_1,x_0,x,X_1,X_0,X)
```

[Одноимённые определения макроса](macros.md#macro-1651)

<a id="sym-307398"></a>

## PlainProps::UE::Test::PP_REFLECT_STRUCT

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 641 · prototype

```
PlainProps::UE::Test::PP_REFLECT_STRUCT(PlainProps::UE::Test,FStr,void,S)
```

[Одноимённые определения макроса](macros.md#macro-1651)

<a id="sym-307399"></a>

## PlainProps::UE::Test::FNDC::FNDC

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 646 · function

```
PlainProps::UE::Test::FNDC::FNDC(int I)
```

AST · строки 646–646

```
646 Инициализирует — : X(I)
646 Пустое тело функции.
```

<a id="sym-307400"></a>

## PlainProps::UE::Test::PP_REFLECT_STRUCT

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 649 · prototype

```
PlainProps::UE::Test::PP_REFLECT_STRUCT(PlainProps::UE::Test,FNDC,void,X)
```

[Одноимённые определения макроса](macros.md#macro-1651)

<a id="sym-307401"></a>

## PlainProps::UE::Test::FNDCBinding::FNDCBinding

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 657 · function

```
PlainProps::UE::Test::FNDCBinding::FNDCBinding(TCustomSpecifier<Ids,1> & Spec)
```

AST · строки 657–661

```
658 Инициализирует — : MemberIds{Ids::IndexMember("X")}
660 Записывает в Spec.Members[0] значение Specify<int32>()
```

<a id="sym-307402"></a>

## PlainProps::UE::Test::FNDCBinding::Save

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 663 · function

```
void PlainProps::UE::Test::FNDCBinding::Save(FMemberBuilder & Dst,const FNDC & Src,const FNDC *,const FSaveContext &) const
```

Передаёт управление Dst.Add с аргументами MemberIds[0], Src.X. Сам вызов записан как отдельная инструкция.

AST · строки 663–666

```
665 Вызывает Dst.Add(MemberIds[0], Src.X)
```

<a id="sym-307403"></a>

## PlainProps::UE::Test::FNDCBinding::Load

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 668 · function

```
void PlainProps::UE::Test::FNDCBinding::Load(FNDC & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 668–679

```
670 Объявляет — int X = FMemberLoader(Src).GrabLeaf().AsS32();
671 Если (Method == ECustomLoadMethod::Construct)
673   Операция — new (&Dst) FNDC { X }
675 Иначе
677   Записывает в Dst.X значение X
```

<a id="sym-307404"></a>

## PlainProps::UE::Test::FNDCBinding::Diff

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 681 · function

```
bool PlainProps::UE::Test::FNDCBinding::Diff(FNDC A,FNDC B,const FBindContext &)
```

AST · строки 681–684

```
683 Возвращает !(A == B)
```

<a id="sym-307405"></a>

## PlainProps::UE::Test::PP_REFLECT_STRUCT

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 698 · prototype

```
PlainProps::UE::Test::PP_REFLECT_STRUCT(PlainProps::UE::Test,FSets,void,Leaves,Ranges,Structs,Strings)
```

[Одноимённые определения макроса](macros.md#macro-1651)

<a id="sym-307406"></a>

## PlainProps::UE::Test::ContainsElem

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 702 · function

```
bool PlainProps::UE::Test::ContainsElem(const TSet<T> & Set,const T & Elem)
```

Возвращает результат Set.Contains с аргументами Elem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 702–705

```
704 Возвращает Set.Contains(Elem)
```

<a id="sym-307407"></a>

## PlainProps::UE::Test::ContainsElem

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 708 · function

```
bool PlainProps::UE::Test::ContainsElem(const TMap<K,V> & Map,const TPair<K,V> & Elem)
```

AST · строки 708–712

```
710 Объявляет — const auto* Value = Map.Find(Elem.Key);
711 Возвращает Value && *Value == Elem.Value
```

<a id="sym-307408"></a>

## PlainProps::UE::Test::Equals

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 717 · function

```
bool PlainProps::UE::Test::Equals(const ContainerType & A,const ContainerType & B)
```

AST · строки 717–734

```
719 Если (A.Num() != B.Num())
721   Возвращает false
724 Объявляет — typename ContainerType::TConstIterator ItB(B);
725 Перебор — for (const auto& ElemA : A)
727   Если (Cmp == ECompare::Order ? ElemA != *ItB : !ContainsElem(B, ElemA))
729     Возвращает false
731   Операция — ++ItB
733 Возвращает true
```

<a id="sym-307409"></a>

## PlainProps::UE::Test::Same

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 736 · function

```
bool PlainProps::UE::Test::Same(const FSets & A,const FSets & B)
```

AST · строки 736–739

```
738 Возвращает Equals<Cmp>(A.Leaves, B.Leaves) && Equals<Cmp>(A.Ranges, B.Ranges) && Equals<Cmp>(A.Structs, B.Structs) && Equals<Cmp>(A.Strings, B.Strings)
```

<a id="sym-307410"></a>

## PlainProps::UE::Test::PP_REFLECT_STRUCT

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 748 · prototype

```
PlainProps::UE::Test::PP_REFLECT_STRUCT(PlainProps::UE::Test,FMaps,void,Leaves,Ranges,Structs,Strings)
```

[Одноимённые определения макроса](macros.md#macro-1651)

<a id="sym-307411"></a>

## PlainProps::UE::Test::Same

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 751 · function

```
bool PlainProps::UE::Test::Same(const FMaps & A,const FMaps & B)
```

AST · строки 751–754

```
753 Возвращает Equals<Cmp>(A.Leaves, B.Leaves) && Equals<Cmp>(A.Ranges, B.Ranges) && Equals<Cmp>(A.Structs, B.Structs) && Equals<Cmp>(A.Strings, B.Strings)
```

<a id="sym-307412"></a>

## PlainProps::UE::Test::FIntAlias::operator ==

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 759 · prototype

```
bool PlainProps::UE::Test::FIntAlias::operator ==(const FIntAlias &) const
```

Явное объявление · строки 759–759

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-307413"></a>

## PlainProps::UE::Test::FSame1::operator ==

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 765 · prototype

```
bool PlainProps::UE::Test::FSame1::operator ==(const FSame1 &) const
```

Явное объявление · строки 765–765

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-307414"></a>

## PlainProps::UE::Test::FSame2::operator ==

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 772 · function

```
bool PlainProps::UE::Test::FSame2::operator ==(const FSame2 & O) const
```

Результат определяет оператор == для левого операнда X и правого операнда O.X.

AST · строки 772–772

```
772 Возвращает X == O.X
```

<a id="sym-307415"></a>

## PlainProps::UE::Test::PP_REFLECT_STRUCT

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 776 · prototype

```
PlainProps::UE::Test::PP_REFLECT_STRUCT(PlainProps::UE::Test,FIntAlias,void,X)
```

[Одноимённые определения макроса](macros.md#macro-1651)

<a id="sym-307416"></a>

## PlainProps::UE::Test::PP_REFLECT_STRUCT

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 777 · prototype

```
PlainProps::UE::Test::PP_REFLECT_STRUCT(PlainProps::UE::Test,FSame1,void,X)
```

[Одноимённые определения макроса](macros.md#macro-1651)

<a id="sym-307417"></a>

## PlainProps::UE::Test::PP_REFLECT_STRUCT

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 778 · prototype

```
PlainProps::UE::Test::PP_REFLECT_STRUCT(PlainProps::UE::Test,FSame2,void,X)
```

[Одноимённые определения макроса](macros.md#macro-1651)

<a id="sym-307418"></a>

## PlainProps::UE::Test::PP_REFLECT_STRUCT

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 789 · prototype

```
PlainProps::UE::Test::PP_REFLECT_STRUCT(PlainProps::UE::Test,FVariants,void,BoolFloat,FloatInt,NDC,FloatIntArray,IntVariantNDC)
```

[Одноимённые определения макроса](macros.md#macro-1651)

<a id="sym-307419"></a>

## PlainProps::UE::Test::FTypeErasure::operator ==

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 818 · prototype

```
bool PlainProps::UE::Test::FTypeErasure::operator ==(const FTypeErasure &) const
```

Явное объявление · строки 818–818

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-307420"></a>

## PlainProps::UE::Test::PP_REFLECT_STRUCT

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 820 · prototype

```
PlainProps::UE::Test::PP_REFLECT_STRUCT(PlainProps::UE::Test,FTypeErasure,void,A,B,C,D,E)
```

[Одноимённые определения макроса](macros.md#macro-1651)

<a id="sym-307421"></a>

## PlainProps::UE::Test::PP_REFLECT_STRUCT

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 831 · prototype

```
PlainProps::UE::Test::PP_REFLECT_STRUCT(PlainProps::UE::Test,FUniquePtrs,void,Bit,Struct,IntPtr,Doubles)
```

[Одноимённые определения макроса](macros.md#macro-1651)

<a id="sym-307422"></a>

## PlainProps::UE::Test::SameValue

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 834 · function

```
bool PlainProps::UE::Test::SameValue(const TUniquePtr<T> & A,const TUniquePtr<T> & B)
```

AST · строки 834–837

```
836 Возвращает !A == !B && (!A || *A == *B)
```

<a id="sym-307423"></a>

## PlainProps::UE::Test::operator ==

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 839 · function

```
bool PlainProps::UE::Test::operator ==(const FUniquePtrs & A,const FUniquePtrs & B)
```

AST · строки 839–845

```
841 Возвращает SameValue(A.Bit, B.Bit) && SameValue(A.Struct, B.Struct) && !A.IntPtr == !B.IntPtr && (!A.IntPtr || SameValue(*A.IntPtr, *B.IntPtr)) && Algo::Compare(A.Doubles, B.Doubles, [](auto& X, auto& Y) { return SameValue(X, Y); })
```

<a id="sym-307424"></a>

## PlainProps::UE::Test::operator ==::__anonc69642fb0102

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 844 · function

```
PlainProps::UE::Test::operator ==::__anonc69642fb0102(auto& X, auto& Y)
```

Лямбда AST · строки 844–844

```
844 Захват лямбды — []
844 Возвращает SameValue(X, Y)
```

<a id="sym-307425"></a>

## PlainProps::UE::Test::MakeOne

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 848 · function

```
TUniquePtr<T> PlainProps::UE::Test::MakeOne(T && Value)
```

AST · строки 848–851

```
850 Возвращает MakeUnique<T>(MoveTemp(Value))
```

<a id="sym-307426"></a>

## PlainProps::UE::Test::MakeTwo

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 854 · function

```
TArray<TUniquePtr<T>> PlainProps::UE::Test::MakeTwo(T && A,T && B)
```

AST · строки 854–860

```
856 Объявляет — TArray<TUniquePtr<T>> Out;
857 Вызывает Out.Add(MakeOne(MoveTemp(A)))
858 Вызывает Out.Add(MakeOne(MoveTemp(B)))
859 Возвращает Out
```

<a id="sym-307427"></a>

## PlainProps::UE::Test::FNDCIntrusive::FNDCIntrusive

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 866 · function

```
PlainProps::UE::Test::FNDCIntrusive::FNDCIntrusive()
```

AST · строки 866–866

```
866 Инициализирует — : FNDC(-1)
866 Пустое тело функции.
```

<a id="sym-307428"></a>

## PlainProps::UE::Test::FNDCIntrusive::FNDCIntrusive

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 867 · function

```
PlainProps::UE::Test::FNDCIntrusive::FNDCIntrusive(FIntrusiveUnsetOptionalState)
```

AST · строки 867–867

```
867 Инициализирует — : FNDC(-1)
867 Пустое тело функции.
```

<a id="sym-307429"></a>

## PlainProps::UE::Test::FNDCIntrusive::FNDCIntrusive

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 868 · function

```
PlainProps::UE::Test::FNDCIntrusive::FNDCIntrusive(int I)
```

AST · строки 868–868

```
868 Инициализирует — : FNDC(I)
868 Пустое тело функции.
```

<a id="sym-307430"></a>

## PlainProps::UE::Test::FNDCIntrusive::operator ==

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 870 · function

```
bool PlainProps::UE::Test::FNDCIntrusive::operator ==(FIntrusiveUnsetOptionalState) const
```

Результат определяет оператор == для левого операнда X и правого операнда -1.

AST · строки 870–870

```
870 Возвращает X == -1
```

<a id="sym-307431"></a>

## PlainProps::UE::Test::PP_REFLECT_STRUCT

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 872 · prototype

```
PlainProps::UE::Test::PP_REFLECT_STRUCT(PlainProps::UE::Test,FNDCIntrusive,void,X)
```

[Одноимённые определения макроса](macros.md#macro-1651)

<a id="sym-307432"></a>

## PlainProps::UE::Test::PP_REFLECT_STRUCT

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 882 · prototype

```
PlainProps::UE::Test::PP_REFLECT_STRUCT(PlainProps::UE::Test,FOpts,void,Bit,NDC,NDCI)
```

[Одноимённые определения макроса](macros.md#macro-1651)

<a id="sym-307433"></a>

## PlainProps::UE::Test::PP_REFLECT_STRUCT

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 896 · prototype

```
PlainProps::UE::Test::PP_REFLECT_STRUCT(PlainProps::UE::Test,FDelta,void,A,B,C,D,E)
```

[Одноимённые определения макроса](macros.md#macro-1651)

<a id="sym-307434"></a>

## PlainProps::UE::Test::PP_REFLECT_STRUCT

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 905 · prototype

```
PlainProps::UE::Test::PP_REFLECT_STRUCT(PlainProps::UE::Test,FDenseDelta,void,X,Y)
```

[Одноимённые определения макроса](macros.md#macro-1651)

<a id="sym-307435"></a>

## PlainProps::UE::Test::MakeArray

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 976 · function

```
TArray<T> PlainProps::UE::Test::MakeArray(const T * Str)
```

AST · строки 976–979

```
978 Возвращает TArray<T>(Str, TCString<T>::Strlen(Str))
```

<a id="sym-307436"></a>

## PlainProps::UE::Test::MakeInlArray

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 982 · function

```
TArray<T,TInlineAllocator<N>> PlainProps::UE::Test::MakeInlArray(const T * Str)
```

AST · строки 982–985

```
984 Возвращает TArray<T, TInlineAllocator<N>>(Str, TCString<T>::Strlen(Str))
```

<a id="sym-307437"></a>

## PlainProps::UE::Test::__anonc69642fb0202

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 995 · function

```
PlainProps::UE::Test::__anonc69642fb0202(FBatchSaver& Batch)
```

Лямбда AST · строки 995–997

```
994 Захват лямбды — []
996 Вызывает Batch.Save(FInt{1234})
```

<a id="sym-307438"></a>

## PlainProps::UE::Test::__anonc69642fb0302

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 999 · function

```
PlainProps::UE::Test::__anonc69642fb0302(FBatchLoader& Batch)
```

Лямбда AST · строки 999–1001

```
998 Захват лямбды — []
1000 Вызывает CHECK(Batch.Load<FInt>().X == 1234)
```

<a id="sym-307439"></a>

## PlainProps::UE::Test::__anonc69642fb0402

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 1012 · function

```
PlainProps::UE::Test::__anonc69642fb0402(FBatchSaver& Batch)
```

Лямбда AST · строки 1012–1018

```
1011 Захват лямбды — []
1013 Вызывает Batch.Save(FEnums{EFlat1::A, EFlat2::A, EFlag1::A, EFlag2::A})
1014 Вызывает Batch.Save(FEnums{EFlat1::A, EFlat2::A, EFlag1::B, EFlag2::B})
1015 Вызывает Batch.Save(FEnums{EFlat1::B, EFlat2::B, EFlag1::A, EFlag2::A})
1016 Вызывает Batch.Save(FEnums{EFlat1::B, EFlat2::B, EFlag1::B, EFlag2::B})
1017 Вызывает Batch.Save(FEnums{EFlat1::B, EFlat2::B, EFlag1::AB, EFlag2::AB})
```

<a id="sym-307440"></a>

## PlainProps::UE::Test::__anonc69642fb0502

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 1020 · function

```
PlainProps::UE::Test::__anonc69642fb0502(FBatchLoader& Batch)
```

Лямбда AST · строки 1020–1026

```
1019 Захват лямбды — []
1021 Вызывает CHECK(Batch.Load<FEnums>() == FEnums{EFlat1::A, EFlat2::A, EFlag1::A, EFlag2::A})
1022 Вызывает CHECK(Batch.Load<FEnums>() == FEnums{EFlat1::A, EFlat2::A, EFlag1::B, EFlag2::B})
1023 Вызывает CHECK(Batch.Load<FEnums>() == FEnums{EFlat1::B, EFlat2::B, EFlag1::A, EFlag2::A})
1024 Вызывает CHECK(Batch.Load<FEnums>() == FEnums{EFlat1::B, EFlat2::B, EFlag1::B, EFlag2::B})
1025 Вызывает CHECK(Batch.Load<FEnums>() == FEnums{EFlat1::B, EFlat2::B, EFlag1::AB, EFlag2::AB})
```

<a id="sym-307441"></a>

## PlainProps::UE::Test::__anonc69642fb0602

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 1035 · function

```
PlainProps::UE::Test::__anonc69642fb0602(FBatchSaver& Batch)
```

Лямбда AST · строки 1035–1041

```
1034 Захват лямбды — []
1036 Вызывает Batch.Save(FEnumAsBytes{EByteFlat_A, EByteFlag_A, EByteFlat_A, EByteFlag_A})
1037 Вызывает Batch.Save(FEnumAsBytes{EByteFlat_B, EByteFlag_B, EByteFlat_B, EByteFlag_B})
1038 Вызывает Batch.Save(FEnumAsBytes{EByteFlat_A, EByteFlag_A, EByteFlat_A, EByteFlag_A})
1039 Вызывает Batch.Save(FEnumAsBytes{EByteFlat_B, EByteFlag_B, EByteFlat_B, EByteFlag_B})
1040 Вызывает Batch.Save(FEnumAsBytes{EByteFlat_B, EByteFlag_AB, EByteFlat_B, EByteFlag_AB})
```

<a id="sym-307442"></a>

## PlainProps::UE::Test::__anonc69642fb0702

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 1043 · function

```
PlainProps::UE::Test::__anonc69642fb0702(FBatchLoader& Batch)
```

Лямбда AST · строки 1043–1049

```
1042 Захват лямбды — []
1044 Вызывает CHECK(Batch.Load<FEnumAsBytes>() == FEnumAsBytes{EByteFlat_A, EByteFlag_A, EByteFlat_A, EByteFlag_A})
1045 Вызывает CHECK(Batch.Load<FEnumAsBytes>() == FEnumAsBytes{EByteFlat_B, EByteFlag_B, EByteFlat_B, EByteFlag_B})
1046 Вызывает CHECK(Batch.Load<FEnumAsBytes>() == FEnumAsBytes{EByteFlat_A, EByteFlag_A, EByteFlat_A, EByteFlag_A})
1047 Вызывает CHECK(Batch.Load<FEnumAsBytes>() == FEnumAsBytes{EByteFlat_B, EByteFlag_B, EByteFlat_B, EByteFlag_B})
1048 Вызывает CHECK(Batch.Load<FEnumAsBytes>() == FEnumAsBytes{EByteFlat_B, EByteFlag_AB, EByteFlat_B, EByteFlag_AB})
```

<a id="sym-307443"></a>

## PlainProps::UE::Test::__anonc69642fb0802

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 1056 · function

```
PlainProps::UE::Test::__anonc69642fb0802(FBatchSaver& Batch)
```

Лямбда AST · строки 1056–1061

```
1055 Захват лямбды — []
1057 Вызывает Batch.Save(FLeafArrays{{}, {}})
1058 Вызывает Batch.Save(FLeafArrays{{false}, {1, 2}})
1059 Вызывает Batch.Save(FLeafArrays{{true, false}, {3, 4, 5}})
1060 Вызывает Batch.Save(FLeafArrays{{true,true,true,true,true,true,true,true,false,true}})
```

<a id="sym-307444"></a>

## PlainProps::UE::Test::__anonc69642fb0902

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 1063 · function

```
PlainProps::UE::Test::__anonc69642fb0902(FBatchLoader& Batch)
```

Лямбда AST · строки 1063–1068

```
1062 Захват лямбды — []
1064 Вызывает CHECK(Batch.Load<FLeafArrays>() == FLeafArrays{{}, {}})
1065 Вызывает CHECK(Batch.Load<FLeafArrays>() == FLeafArrays{{false}, {1, 2}})
1066 Вызывает CHECK(Batch.Load<FLeafArrays>() == FLeafArrays{{true, false}, {3, 4, 5}})
1067 Вызывает CHECK(Batch.Load<FLeafArrays>() == FLeafArrays{{true,true,true,true,true,true,true,true,false,true}})
```

<a id="sym-307445"></a>

## PlainProps::UE::Test::__anonc69642fb0a02

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 1077 · function

```
PlainProps::UE::Test::__anonc69642fb0a02(FBatchSaver& Batch)
```

Лямбда AST · строки 1077–1080

```
1076 Захват лямбды — []
1078 Вызывает Batch.Save(FComplexArrays{})
1079 Вызывает Batch.Save(FComplexArrays{{'a', 'b'}, {EFlat1::A}, {{}, {{true}, {2}}}, {{EFlat1::B}, {}} })
```

<a id="sym-307446"></a>

## PlainProps::UE::Test::__anonc69642fb0b02

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 1082 · function

```
PlainProps::UE::Test::__anonc69642fb0b02(FBatchLoader& Batch)
```

Лямбда AST · строки 1082–1085

```
1081 Захват лямбды — []
1083 Вызывает CHECK(Batch.Load<FComplexArrays>() == FComplexArrays{})
1084 Вызывает CHECK(Batch.Load<FComplexArrays>() == FComplexArrays{{'a', 'b'}, {EFlat1::A}, {{}, {{true}, {2}}}, {{EFlat1::B}, {}} })
```

<a id="sym-307447"></a>

## PlainProps::UE::Test::__anonc69642fb0c02

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 1093 · function

```
PlainProps::UE::Test::__anonc69642fb0c02(FBatchSaver& Batch)
```

Лямбда AST · строки 1093–1096

```
1092 Захват лямбды — []
1094 Вызывает Batch.Save(FUniquePtrs{})
1095 Вызывает Batch.Save(FUniquePtrs{MakeOne(true), MakeOne(FInt{3}), MakeOne(MakeOne(2)), MakeTwo(1.0, 2.0)})
```

<a id="sym-307448"></a>

## PlainProps::UE::Test::__anonc69642fb0d02

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 1098 · function

```
PlainProps::UE::Test::__anonc69642fb0d02(FBatchLoader& Batch)
```

Лямбда AST · строки 1098–1101

```
1097 Захват лямбды — []
1099 Вызывает CHECK(Batch.Load<FUniquePtrs>() == FUniquePtrs{})
1100 Вызывает CHECK(Batch.Load<FUniquePtrs>() == FUniquePtrs{MakeOne(true), MakeOne(FInt{3}), MakeOne(MakeOne(2)), MakeTwo(1.0, 2.0)})
```

<a id="sym-307449"></a>

## PlainProps::UE::Test::__anonc69642fb0e02

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 1110 · function

```
PlainProps::UE::Test::__anonc69642fb0e02(FBatchSaver& Batch)
```

Лямбда AST · строки 1110–1114

```
1109 Захват лямбды — []
1111 Вызывает Batch.Save(FOpts{})
1112 Вызывает Batch.Save(FOpts{{true}, {FNDC{2}}, {FNDCIntrusive{3}}})
1113 Вызывает Batch.Save(FOpts{{true}, {FNDC{2}}, {FNDCIntrusive{3}}})
```

<a id="sym-307450"></a>

## PlainProps::UE::Test::__anonc69642fb0f02

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 1116 · function

```
PlainProps::UE::Test::__anonc69642fb0f02(FBatchLoader& Batch)
```

Лямбда AST · строки 1116–1120

```
1115 Захват лямбды — []
1117 Вызывает CHECK(Batch.Load<FOpts>() == FOpts{})
1118 Вызывает CHECK(Batch.Load<FOpts>() == FOpts{{true}, {FNDC{2}}, {FNDCIntrusive{3}}})
1119 Вызывает CHECK(Batch.Load(FOpts{{false}, {FNDC{0}}, {FNDCIntrusive{1}}}) == FOpts{{true}, {FNDC{2}}, {FNDCIntrusive{3}}})
```

<a id="sym-307451"></a>

## PlainProps::UE::Test::__anonc69642fb1002

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 1127 · function

```
PlainProps::UE::Test::__anonc69642fb1002(FBatchSaver& Batch)
```

Лямбда AST · строки 1127–1130

```
1126 Захват лямбды — []
1128 Вызывает Batch.Save(FNames{ FName("A"), {FName("Y"), FName("A")} })
1129 Вызывает Batch.Save(FNames{ FName("B"), {FName("B_0"), FName("B_1")} })
```

<a id="sym-307452"></a>

## PlainProps::UE::Test::__anonc69642fb1102

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 1132 · function

```
PlainProps::UE::Test::__anonc69642fb1102(FBatchLoader& Batch)
```

Лямбда AST · строки 1132–1135

```
1131 Захват лямбды — []
1133 Вызывает CHECK(Batch.Load<FNames>() == FNames{ FName("A"), {FName("Y"), FName("A")}})
1134 Вызывает CHECK(Batch.Load<FNames>() == FNames{ FName("B"), {FName("B_0"), FName("B_1")}})
```

<a id="sym-307453"></a>

## PlainProps::UE::Test::__anonc69642fb1202

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 1143 · function

```
PlainProps::UE::Test::__anonc69642fb1202(FBatchSaver& Batch)
```

Лямбда AST · строки 1143–1146

```
1142 Захват лямбды — []
1144 Вызывает Batch.Save(FSensitive{1, 2, 3, 4, 5, 6})
1145 Вызывает Batch.Save(FSensitiveReversed{-1, -2, -3, -4, -5, -6})
```

<a id="sym-307454"></a>

## PlainProps::UE::Test::__anonc69642fb1302

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 1148 · function

```
PlainProps::UE::Test::__anonc69642fb1302(FBatchLoader& Batch)
```

Лямбда AST · строки 1148–1151

```
1147 Захват лямбды — []
1149 Вызывает CHECK(Batch.Load<FSensitive>() == FSensitive{1, 2, 3, 4, 5, 6})
1150 Вызывает CHECK(Batch.Load<FSensitiveReversed>() == FSensitiveReversed{-1, -2, -3, -4, -5, -6})
```

<a id="sym-307455"></a>

## PlainProps::UE::Test::__anonc69642fb1402

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 1158 · function

```
PlainProps::UE::Test::__anonc69642fb1402(FBatchSaver& Batch)
```

Лямбда AST · строки 1158–1168

```
1157 Захват лямбды — []
1159 Вызывает Batch.Save(FStr{})
1160 Вызывает Batch.Save(FStr{"ABC"})
1161 Если (sizeof(TCHAR) > 1)
1163   Вызывает Batch.Save(FStr{TEXT("\x7FF")})
1164   Вызывает Batch.Save(FStr{TEXT("\x3300")})
1165   Вызывает Batch.Save(FStr{TEXT("\xFE30")})
1166   Вызывает Batch.Save(FStr{TEXT("\xD83D\xDC69")})
```

<a id="sym-307456"></a>

## PlainProps::UE::Test::__anonc69642fb1502

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 1170 · function

```
PlainProps::UE::Test::__anonc69642fb1502(FBatchLoader& Batch)
```

Лямбда AST · строки 1170–1180

```
1169 Захват лямбды — []
1171 Вызывает CHECK(Batch.Load<FStr>().S.IsEmpty())
1172 Вызывает CHECK(Batch.Load<FStr>().S == "ABC")
1173 Если (sizeof(TCHAR) > 1)
1175   Вызывает CHECK(Batch.Load<FStr>().S == TEXT("\x7FF"))
1176   Вызывает CHECK(Batch.Load<FStr>().S == TEXT("\x3300"))
1177   Вызывает CHECK(Batch.Load<FStr>().S == TEXT("\xFE30"))
1178   Вызывает CHECK(Batch.Load<FStr>().S == TEXT("\xD83D\xDC69"))
```

<a id="sym-307457"></a>

## PlainProps::UE::Test::__anonc69642fb1602

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 1193 · function

```
PlainProps::UE::Test::__anonc69642fb1602(FBatchSaver& Batch)
```

Лямбда AST · строки 1193–1196

```
1192 Захват лямбды — []
1194 Вызывает Batch.Save(FTypeErasure{})
1195 Вызывает Batch.Save(FTypeErasure{{10}, {0,20}, {30}, {"a", TArray<char8_t>({u8'b'})}, {MakeArray("c"), MakeInlArray<8>("d")}})
```

<a id="sym-307458"></a>

## PlainProps::UE::Test::__anonc69642fb1702

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 1198 · function

```
PlainProps::UE::Test::__anonc69642fb1702(FBatchLoader& Batch)
```

Лямбда AST · строки 1198–1201

```
1197 Захват лямбды — []
1199 Вызывает CHECK(Batch.Load<FTypeErasure>() == FTypeErasure{})
1200 Вызывает CHECK(Batch.Load<FTypeErasure>() == FTypeErasure{FTypeErasure{{10}, {0,20}, {30}, {"a", TArray<char8_t>({u8'b'})}, {MakeArray("c"), MakeInlArray<8>("d")}}})
```

<a id="sym-307459"></a>

## PlainProps::UE::Test::__anonc69642fb1802

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 1209 · function

```
PlainProps::UE::Test::__anonc69642fb1802(FBatchSaver& Batch)
```

Лямбда AST · строки 1209–1222

```
1208 Захват лямбды — []
1210 Вызывает Batch.Save(FSets{{'H','i'}, {{uint8(10)}, {}}, {{123}}})
1213 Вызывает Batch.Save(FSets{{'a','b'}})
1214 Вызывает Batch.Save(FSets{{'b','a'}})
1217 Объявляет — FSets Sparse = FSets{{'w','z','a','p','?','!'}};
1218 Вызывает Sparse.Leaves.Remove('w')
1219 Вызывает Sparse.Leaves.Remove('p')
1220 Вызывает Sparse.Leaves.Remove('!')
1221 Вызывает Batch.Save(Sparse)
```

<a id="sym-307460"></a>

## PlainProps::UE::Test::__anonc69642fb1902

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 1224 · function

```
PlainProps::UE::Test::__anonc69642fb1902(FBatchLoader& Batch)
```

Лямбда AST · строки 1224–1230

```
1223 Захват лямбды — []
1225 Вызывает CHECK(Same<ECompare::Order>(Batch.Load<FSets>(), FSets{{'H','i'}, {{uint8(10)}, {}}, {{123}}}))
1226 Вызывает CHECK(!Same<ECompare::Order>(FSets{{'a','b'}}, FSets{{'b','a'}}))
1227 Вызывает CHECK(Same<ECompare::Order>(Batch.Load<FSets>(), FSets{{'a','b'}}))
1228 Вызывает CHECK(Same<ECompare::Order>(Batch.Load<FSets>(), FSets{{'b','a'}}))
1229 Вызывает CHECK(Same<ECompare::Content>(Batch.Load<FSets>(), FSets{{'z','a','?'}}))
```

<a id="sym-307461"></a>

## PlainProps::UE::Test::__anonc69642fb1a02

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 1245 · function

```
PlainProps::UE::Test::__anonc69642fb1a02(FBatchSaver& Batch)
```

Лямбда AST · строки 1245–1249

```
1244 Захват лямбды — []
1246 Объявляет — TPair<FString, FString> abc = {"a", "bc"};
1247 Вызывает Batch.Save(FMaps{})
1248 Вызывает Batch.Save(FMaps{{{true, true}, {false, false}}, {{5, {'h', 'i'}}}, {{{7}, FNDC{8}}}, {{"a", "bc"}}})
```

<a id="sym-307462"></a>

## PlainProps::UE::Test::__anonc69642fb1b02

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 1251 · function

```
PlainProps::UE::Test::__anonc69642fb1b02(FBatchLoader& Batch)
```

Лямбда AST · строки 1251–1254

```
1250 Захват лямбды — []
1252 Вызывает CHECK(Same<ECompare::Order>(Batch.Load<FMaps>(), FMaps{}))
1253 Вызывает CHECK(Same<ECompare::Order>(Batch.Load<FMaps>(), FMaps{{{true, true}, {false, false}}, {{5, {'h', 'i'}}}, {{{7}, FNDC{8}}}, {{"a", "bc"}}}))
```

<a id="sym-307463"></a>

## PlainProps::UE::Test::__anonc69642fb1c02

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 1263 · function

```
PlainProps::UE::Test::__anonc69642fb1c02(FBatchSaver& Batch)
```

Лямбда AST · строки 1263–1280

```
1262 Захват лямбды — []
1264 Объявляет — FDelta Zero = {false, 0, {}, {}, {}};
1265 Вызывает CHECK(!Batch.SaveDelta(FInt{123},FInt{123}))
1266 Вызывает CHECK(!Batch.SaveDelta(FDelta{},FDelta{}))
1267 Вызывает CHECK(!Batch.SaveDelta(Zero, Zero))
1268 Вызывает CHECK(!Batch.SaveDelta(FDenseDelta{}, FDenseDelta{}))
1269 Вызывает CHECK(!Batch.SaveDelta(FDenseDelta{1, 2}, FDenseDelta{1, 2}))
1271 Вызывает Batch.SaveDelta({}, Zero)
1272 Вызывает Batch.SaveDelta(Zero, {})
1273 Вызывает Batch.SaveDelta(FDelta{.B = 123}, {})
1274 Вызывает Batch.SaveDelta(FDelta{.C = {321}}, {})
1275 Вызывает Batch.SaveDelta(FDelta{.D = {0}}, {})
1276 Вызывает Batch.SaveDelta(FDelta{.E = "!!"}, {})
1277 Вызывает Batch.SaveDelta(FDenseDelta{.X = 1}, {})
1278 Вызывает Batch.SaveDelta(FDenseDelta{.Y = 2}, {})
1279 Вызывает Batch.SaveDelta(FDenseDelta{1, 2}, {})
```

<a id="sym-307464"></a>

## PlainProps::UE::Test::__anonc69642fb1d02

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 1282 · function

```
PlainProps::UE::Test::__anonc69642fb1d02(FBatchLoader& Batch)
```

Лямбда AST · строки 1282–1293

```
1281 Захват лямбды — []
1283 Объявляет — const FDelta Zero = {false, 0, {}, {}, {}};
1284 Вызывает CHECK(Batch.Load(Zero) == FDelta{})
1285 Вызывает CHECK(Batch.Load<FDelta>() == Zero)
1286 Вызывает CHECK(Batch.Load<FDelta>() == FDelta{.B = 123})
1287 Вызывает CHECK(Batch.Load<FDelta>() == FDelta{.C = {321}})
1288 Вызывает CHECK(Batch.Load<FDelta>() == FDelta{.D = {0}})
1289 Вызывает CHECK(Batch.Load<FDelta>() == FDelta{.E = "!!"})
1290 Вызывает CHECK(Batch.Load<FDenseDelta>() == FDenseDelta{.X = 1})
1291 Вызывает CHECK(Batch.Load<FDenseDelta>() == FDenseDelta{.Y = 2})
1292 Вызывает CHECK(Batch.Load<FDenseDelta>() == FDenseDelta{1, 2})
```

<a id="sym-307465"></a>

## PlainProps::UE::Test::__anonc69642fb1e02

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 1301 · function

```
PlainProps::UE::Test::__anonc69642fb1e02(FBatchSaver& Batch)
```

Лямбда AST · строки 1301–1310

```
1300 Захват лямбды — []
1302 Вызывает Batch.Save(FSets{})
1303 Вызывает Batch.Save(FSets{{'l'}, {{1}}, {{2}}, {"s"}})
1304 Объявляет — const FSets Default = {{'a'}, {{1}}, {{1}}, {"a"}};
1305 Вызывает CHECK(!Batch.SaveDelta(FSets{}, FSets{}))
1306 Вызывает CHECK(Batch.SaveDelta(Default, FSets{}))
1307 Вызывает CHECK(Batch.SaveDelta(FSets{}, Default))
1308 Вызывает CHECK(!Batch.SaveDelta(Default, Default))
1309 Вызывает CHECK(Batch.SaveDelta(FSets{{'a'}, {{0,1,2}}, {{2}}, {}}, Default))
```

<a id="sym-307466"></a>

## PlainProps::UE::Test::__anonc69642fb1f02

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 1312 · function

```
PlainProps::UE::Test::__anonc69642fb1f02(FBatchLoader& Batch)
```

Лямбда AST · строки 1312–1320

```
1311 Захват лямбды — []
1313 Вызывает CHECK(Same<ECompare::Content>(Batch.Load<FSets>(), FSets{}))
1314 Вызывает CHECK(Same<ECompare::Content>(Batch.Load<FSets>(), FSets{{'l'}, {{1}}, {{2}}, {"s"}}))
1316 Объявляет — const FSets Default = {{'a'}, {{1}}, {{1}}, {"a"}};
1317 Вызывает CHECK(Same<ECompare::Content>(Batch.Load<FSets>(), Default))
1318 Вызывает CHECK(Same<ECompare::Content>(Batch.Load(Default), FSets{}))
1319 Вызывает CHECK(Same<ECompare::Content>(Batch.Load(Default), FSets{{'a'}, {{0,1,2}}, {{2}}, {}}))
```

<a id="sym-307467"></a>

## PlainProps::UE::Test::__anonc69642fb2002

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 1336 · function

```
PlainProps::UE::Test::__anonc69642fb2002(FBatchSaver& Batch)
```

Лямбда AST · строки 1336–1344

```
1335 Захват лямбды — []
1337 Объявляет — const FMaps Default = {{{true,true}}, {{1, {'a'}}}, {{{2}, FNDC{3}}}, {{"hi", "lo"}}};
1338 Объявляет — const FMaps Changes = {{}, {{0,{'a'}}, {2,{'a'}}}, {{{2}, FNDC{4}}}, {{"hi", "hi"}}};
1339 Вызывает CHECK(!Batch.SaveDelta(FMaps{}, FMaps{}))
1340 Вызывает CHECK(Batch.SaveDelta(Default, FMaps{}))
1341 Вызывает CHECK(Batch.SaveDelta(FMaps{}, Default))
1342 Вызывает CHECK(!Batch.SaveDelta(Default, Default))
1343 Вызывает CHECK(Batch.SaveDelta(Changes, Default))
```

<a id="sym-307468"></a>

## PlainProps::UE::Test::__anonc69642fb2102

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 1346 · function

```
PlainProps::UE::Test::__anonc69642fb2102(FBatchLoader& Batch)
```

Лямбда AST · строки 1346–1352

```
1345 Захват лямбды — []
1347 Объявляет — const FMaps Default = {{{true,true}}, {{1, {'a'}}}, {{{2}, FNDC{3}}}, {{"hi", "lo"}}};
1348 Объявляет — const FMaps Changes = {{}, {{0,{'a'}}, {2,{'a'}}}, {{{2}, FNDC{4}}}, {{"hi", "hi"}}};
1349 Вызывает CHECK(Same<ECompare::Content>(Batch.Load<FMaps>(), Default))
1350 Вызывает CHECK(Same<ECompare::Content>(Batch.Load<FMaps>(), FMaps{}))
1351 Вызывает CHECK(Same<ECompare::Content>(Batch.Load(Default), Changes))
```

<a id="sym-307469"></a>

## PlainProps::UE::Test::__anonc69642fb2202

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 1363 · function

```
PlainProps::UE::Test::__anonc69642fb2202(FBatchSaver& Batch)
```

Лямбда AST · строки 1363–1371

```
1362 Захват лямбды — []
1364 Вызывает CHECK(!Batch.SaveDelta(FTransform(),FTransform()))
1365 Вызывает CHECK(!Batch.SaveDelta(FTransform(FVector::UnitY()), FTransform(FVector::UnitY())))
1367 Вызывает Batch.Save(FTransform())
1370 Вызывает Batch.SaveDelta(FTransform(FVector::UnitY()), FTransform())
```

<a id="sym-307470"></a>

## PlainProps::UE::Test::__anonc69642fb2302

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 1373 · function

```
PlainProps::UE::Test::__anonc69642fb2302(FBatchLoader& Batch)
```

Лямбда AST · строки 1373–1379

```
1372 Захват лямбды — []
1374 Вызывает CHECK(Batch.Load<FTransform>().Equals(FTransform(), 0.0))
1376 Объявляет — FTransform TranslateY( FQuat(1, 2, 3, 4), FVector(5, 5, 5), FVector(6, 7, 8));
1377 Вызывает Batch.LoadInto(TranslateY)
1378 Вызывает CHECK(TranslateY.Equals(FTransform( FQuat(1, 2, 3, 4), FVector::UnitY(), FVector(6, 7, 8)), 0.0))
```

<a id="sym-307471"></a>

## PlainProps::UE::Test::__anonc69642fb2402

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 1390 · function

```
PlainProps::UE::Test::__anonc69642fb2402(FBatchSaver& Batch)
```

Лямбда AST · строки 1390–1407

```
1389 Захват лямбды — []
1391 Объявляет — FVariants Var1 { TVariant<bool, float>{TInPlaceType<bool>(), true}, TVariant<float, FInt>{TInPlaceType<float>(), 2.2f}, TVariant<FEmptyVariantState, FNDC>{}, TVariant<float, TArray<FInt>>{TInPlaceType<float>(), 4.4f}, TVariant<int32, TVariant<int32, FNDC>>{TInPlaceType<int32>(), 5} };
1398 Объявляет — FVariants Var2 { TVariant<bool, float>{TInPlaceType<float>(), 1.1f}, TVariant<float, FInt>{TInPlaceType<FInt>(), 2}, TVariant<FEmptyVariantState, FNDC>{TInPlaceType<FNDC>(), 3}, TVariant<float, TArray<FInt>>{TInPlaceType<TArray<FInt>>(), MakeArrayView({FInt{4}, FInt{5}})}, TVariant<int32, TVariant<int32, FNDC>>{TInPlaceType<TVariant<int32, FNDC>>(), TVariant<int32, FNDC>{TInPlaceType<FNDC>(), 6}} };
1405 Вызывает Batch.Save(Var1)
1406 Вызывает Batch.Save(Var2)
```

<a id="sym-307472"></a>

## PlainProps::UE::Test::__anonc69642fb2502

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUeCoreTests.cpp, строка 1409 · function

```
PlainProps::UE::Test::__anonc69642fb2502(FBatchLoader& Batch)
```

Лямбда AST · строки 1409–1440

```
1408 Захват лямбды — []
1410 Объявляет — FVariants Var1 { TVariant<bool, float>{TInPlaceType<bool>(), true}, TVariant<float, FInt>{TInPlaceType<float>(), 2.2f}, TVariant<FEmptyVariantState, FNDC>{}, TVariant<float, TArray<FInt>>{TInPlaceType<float>(), 4.4f}, TVariant<int32, TVariant<int32, FNDC>>{TInPlaceType<int32>(), 5} };
1417 Объявляет — FVariants Var2 { TVariant<bool, float>{TInPlaceType<float>(), 1.1f}, TVariant<float, FInt>{TInPlaceType<FInt>(), 2}, TVariant<FEmptyVariantState, FNDC>{TInPlaceType<FNDC>(), 3}, TVariant<float, TArray<FInt>>{TInPlaceType<TArray<FInt>>(), MakeArrayView({FInt{4}, FInt{5}})}, TVariant<int32, TVariant<int32, FNDC>>{TInPlaceType<TVariant<int32, FNDC>>(), TVariant<int32, FNDC>{TInPlaceType<FNDC>(), 6}} };
1425 Объявляет — FVariants LoadedVar1 = Batch.Load<FVariants>();
1426 Объявляет — FVariants LoadedVar2 = Batch.Load<FVariants>();
1428 Вызывает CHECK(LoadedVar1.BoolFloat.Get<bool>() == Var1.BoolFloat.Get<bool>())
1429 Вызывает CHECK(LoadedVar1.FloatInt.Get<float>() == Var1.FloatInt.Get<float>())
1430 Вызывает CHECK(LoadedVar1.NDC.IsType<FEmptyVariantState>())
1431 Вызывает CHECK(LoadedVar1.FloatIntArray.Get<float>() == Var1.FloatIntArray.Get<float>())
1432 Вызывает CHECK(LoadedVar1.IntVariantNDC.Get<int32>() == Var1.IntVariantNDC.Get<int32>())
1434 Вызывает CHECK(LoadedVar2.BoolFloat.Get<float>() == Var2.BoolFloat.Get<float>())
1435 Вызывает CHECK(LoadedVar2.FloatInt.Get<FInt>() == Var2.FloatInt.Get<FInt>())
1436 Вызывает CHECK(LoadedVar2.NDC.Get<FNDC>() == Var2.NDC.Get<FNDC>())
1437 Вызывает CHECK(LoadedVar2.FloatIntArray.Get<TArray<FInt>>() == Var2.FloatIntArray.Get<TArray<FInt>>())
1438 Вызывает CHECK(LoadedVar2.IntVariantNDC.Get<TVariant<int32,FNDC>>().Get<FNDC>() == Var2.IntVariantNDC.Get<TVariant<int32,FNDC>>().Get<FNDC>())
```

<a id="sym-307473"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 29 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPlainPropsUpgradeTests,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-307474"></a>

## PlainProps::Upgrade::Test::GDebug

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 35 · prototype

```
FDebugIds PlainProps::Upgrade::Test::GDebug(GIds)
```

Реализация для этой записи пока не установлена.

<a id="sym-307475"></a>

## PlainProps::Upgrade::Test::GEnums

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 36 · prototype

```
FEnumDeclarations PlainProps::Upgrade::Test::GEnums(GDebug)
```

Реализация для этой записи пока не установлена.

<a id="sym-307476"></a>

## PlainProps::Upgrade::Test::GSchemas

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 37 · prototype

```
FSchemaBindings PlainProps::Upgrade::Test::GSchemas(GDebug)
```

Реализация для этой записи пока не установлена.

<a id="sym-307477"></a>

## PlainProps::Upgrade::Test::GCustoms

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 38 · prototype

```
FCustomBindingsBottom PlainProps::Upgrade::Test::GCustoms(GDebug)
```

Реализация для этой записи пока не установлена.

<a id="sym-307478"></a>

## PlainProps::Upgrade::Test::GDeltaCustoms

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 39 · prototype

```
FCustomBindingsOverlay PlainProps::Upgrade::Test::GDeltaCustoms(GCustoms)
```

Реализация для этой записи пока не установлена.

<a id="sym-307479"></a>

## PlainProps::Upgrade::Test::GDeltaDeclarations

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 40 · prototype

```
FBindDeclarations PlainProps::Upgrade::Test::GDeltaDeclarations(GEnums,GDeltaCustoms,GSchemas)
```

Реализация для этой записи пока не установлена.

<a id="sym-307480"></a>

## PlainProps::Upgrade::Test::FFixture::FFixture

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 44 · function

```
PlainProps::Upgrade::Test::FFixture::FFixture()
```

AST · строки 44–44

```
44 Инициализирует — : Vis(GIds, "AnsiStr")
44 Пустое тело функции.
```

<a id="sym-307481"></a>

## PlainProps::Upgrade::Test::FRuntimeIds::IndexName

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 50 · function

```
FNameId PlainProps::Upgrade::Test::FRuntimeIds::IndexName(FAnsiStringView Name)
```

Возвращает результат GIds.MakeName с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает GIds.MakeName(Name)
```

<a id="sym-307482"></a>

## PlainProps::Upgrade::Test::FRuntimeIds::IndexMember

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 51 · function

```
FMemberId PlainProps::Upgrade::Test::FRuntimeIds::IndexMember(FAnsiStringView Name)
```

Возвращает результат GIds.NameMember с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает GIds.NameMember(Name)
```

<a id="sym-307483"></a>

## PlainProps::Upgrade::Test::FRuntimeIds::IndexTypename

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 52 · function

```
FConcreteTypenameId PlainProps::Upgrade::Test::FRuntimeIds::IndexTypename(FAnsiStringView Name)
```

Возвращает результат GIds.NameType с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает GIds.NameType(Name)
```

<a id="sym-307484"></a>

## PlainProps::Upgrade::Test::FRuntimeIds::IndexScope

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 53 · function

```
FFlatScopeId PlainProps::Upgrade::Test::FRuntimeIds::IndexScope(FAnsiStringView Name)
```

Возвращает результат GIds.NameScope с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает GIds.NameScope(Name)
```

<a id="sym-307485"></a>

## PlainProps::Upgrade::Test::FRuntimeIds::IndexEnum

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 54 · function

```
FEnumId PlainProps::Upgrade::Test::FRuntimeIds::IndexEnum(FType Type)
```

Возвращает результат GIds.IndexEnum с аргументами Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает GIds.IndexEnum(Type)
```

<a id="sym-307486"></a>

## PlainProps::Upgrade::Test::FRuntimeIds::IndexStruct

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 55 · function

```
FStructId PlainProps::Upgrade::Test::FRuntimeIds::IndexStruct(FType Type)
```

Возвращает результат GIds.IndexStruct с аргументами Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает GIds.IndexStruct(Type)
```

<a id="sym-307487"></a>

## PlainProps::Upgrade::Test::FRuntimeIds::GetIndexer

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 56 · function

```
FIdIndexerBase & PlainProps::Upgrade::Test::FRuntimeIds::GetIndexer()
```

Границы Ctags · строки 56–56

```
56 Возвращает GIds
```

<a id="sym-307488"></a>

## PlainProps::Upgrade::Test::FDefaultRuntime::GetEnums

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 64 · function

```
FEnumDeclarations & PlainProps::Upgrade::Test::FDefaultRuntime::GetEnums()
```

Границы Ctags · строки 64–64

```
64 Возвращает GEnums
```

<a id="sym-307489"></a>

## PlainProps::Upgrade::Test::FDefaultRuntime::GetSchemas

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 65 · function

```
FSchemaBindings & PlainProps::Upgrade::Test::FDefaultRuntime::GetSchemas()
```

Границы Ctags · строки 65–65

```
65 Возвращает GSchemas
```

<a id="sym-307490"></a>

## PlainProps::Upgrade::Test::FDefaultRuntime::GetCustoms

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 66 · function

```
FCustomBindings & PlainProps::Upgrade::Test::FDefaultRuntime::GetCustoms()
```

Границы Ctags · строки 66–66

```
66 Возвращает GCustoms
```

<a id="sym-307491"></a>

## PlainProps::Upgrade::Test::FDeltaRuntime::GetCustoms

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 73 · function

```
FCustomBindings & PlainProps::Upgrade::Test::FDeltaRuntime::GetCustoms()
```

Границы Ctags · строки 73–73

```
73 Возвращает GDeltaCustoms
```

<a id="sym-307492"></a>

## PlainProps::Upgrade::Test::FUnboundDeclarations::FUnboundDeclarations

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 81 · function

```
PlainProps::Upgrade::Test::FUnboundDeclarations::FUnboundDeclarations()
```

AST · строки 81–81

```
81 Инициализирует — : Enums(GDebug)
81 Пустое тело функции.
```

<a id="sym-307493"></a>

## PlainProps::Upgrade::Test::FUnboundDeclarations::Declare

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 83 · function

```
const FStructDeclaration & PlainProps::Upgrade::Test::FUnboundDeclarations::Declare(const char * Scope,const char * Name,std::initializer_list<const char * > MemberNames,TConstArrayView<FMemberSpec> MemberTypes,EMemberPresence Occupancy,FOptionalDeclId Super=NoId)
```

Границы Ctags · строки 83–87

```
85 Объявляет — FDeclId Id = GIds.IndexDeclId(GIds.MakeType(Scope, Name));
86 Возвращает *Structs.Emplace(Id, PlainProps::Declare({Id, Super, /* v */ 0, Occupancy, NameMembers(MemberNames), MemberTypes}))
```

<a id="sym-307494"></a>

## PlainProps::Upgrade::Test::FUnboundDeclarations::Find

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 90 · function

```
const FEnumDeclaration * PlainProps::Upgrade::Test::FUnboundDeclarations::Find(FEnumId Id) const
```

Возвращает результат Enums.Find с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает Enums.Find(Id)
```

<a id="sym-307495"></a>

## PlainProps::Upgrade::Test::FUnboundDeclarations::Find

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 91 · function

```
const FStructDeclaration * PlainProps::Upgrade::Test::FUnboundDeclarations::Find(FStructId Id) const
```

AST · строки 91–91

```
91 Возвращает Structs.FindChecked(FDeclId(Id))
```

<a id="sym-307496"></a>

## PlainProps::Upgrade::Test::FUnboundDeclarations::Lower

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 92 · function

```
FDeclId PlainProps::Upgrade::Test::FUnboundDeclarations::Lower(FBindId Id) const
```

AST · строки 92–92

```
92 Вызывает unimplemented()
92 Возвращает LowerCast(Id)
```

<a id="sym-307497"></a>

## PlainProps::Upgrade::Test::FUnboundDeclarations::NameMembers

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 97 · function

```
TArray<FMemberId> PlainProps::Upgrade::Test::FUnboundDeclarations::NameMembers(std::initializer_list<const char * > Members)
```

AST · строки 97–106

```
99 Объявляет — TArray<FMemberId> Out;
100 Вызывает Out.Reserve(Members.size())
101 Перебор — for (const char* Member : Members)
103   Вызывает Out.Add(GIds.NameMember(Member))
105 Возвращает Out
```

<a id="sym-307498"></a>

## PlainProps::Upgrade::Test::ToStr

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 111 · function

```
FAnsiStringView PlainProps::Upgrade::Test::ToStr(EMismatch Mismatch)
```

AST · строки 111–122

```
113 Выбор ветви — switch (Mismatch)
115   Ветка EMismatch::Inners
115     Возвращает "inners of"
116   Ветка EMismatch::Type
116     Возвращает "type of"
117   Ветка EMismatch::Duplicate
117     Возвращает "duplicated"
118   Ветка EMismatch::Surplus
118     Возвращает "surplus"
119   Ветка EMismatch::Missing
119     Возвращает "missing"
121 Возвращает "UNKNOWN MISMATCH"
```

<a id="sym-307499"></a>

## PlainProps::Upgrade::Test::CheckMismatches

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 124 · function

```
void PlainProps::Upgrade::Test::CheckMismatches(TConstArrayView<FUpgradedInstance> Instances,FDebugPrinter Debug)
```

AST · строки 124–163

```
126 Перебор — for (FUpgradedInstance Instance : Instances)
128   Если (Instance.Fixed)
130     Переходит к следующей итерации — continue;
133   Объявляет — TMap<FParameterId, FLooseType> Missing;
134   Объявляет — TUtf8StringBuilder<256> Msg;
135   Перебор — for (FLooseMember Member : Instance.Loose)
137     Объявляет — EMismatch Mismatch = Member.GetValue().Meta.Mismatch;
138     Объявляет — FParameterId Name = Member.GetName();
139     Если (Mismatch == EMismatch::No)
141       Если (!Member)
143         Вызывает Missing.Emplace(Name, Member.GetType())
145       Переходит к следующей итерации — continue;
148     Если (Msg.Len())
150       Операция — Msg << ", "
153     Операция — Msg << ToStr(Mismatch) << " '" << Debug.Print(Instance.Type, Name) << "' "
154     Если (const FLooseType* Expected = Missing.Find(Name))
156       Операция — Msg << "from " << Debug.Print(*Expected) << " to "
158     Операция — Msg << Debug.Print(Member.GetType())
161   Вызывает UE_LOGFMT(LogPlainPropsUpgradeTests, Fatal, "Missing upgrade(s) in '{Struct}' that transforms {Msg}", Debug.Print(Instance.Type), Msg)
```

<a id="sym-307500"></a>

## PlainProps::Upgrade::Test::FBatchWriterBase::FBatchWriterBase

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 175 · function

```
PlainProps::Upgrade::Test::FBatchWriterBase::FBatchWriterBase(FScratchAllocator & InScratch)
```

AST · строки 175–175

```
175 Инициализирует — : Scratch(InScratch)
175 Пустое тело функции.
```

<a id="sym-307501"></a>

## PlainProps::Upgrade::Test::FBatchWriterBase::SetRoots

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 177 · function

```
void PlainProps::Upgrade::Test::FBatchWriterBase::SetRoots(TConstArrayView<FUpgradedInstance> Instances)
```

AST · строки 177–185

```
179 Вызывает Roots.Empty(Instances.Num())
180 Перебор — for (FUpgradedInstance Instance : Instances)
182   Вызывает check(Instance.Fixed)
183   Вызывает Roots.Emplace(Instance.Type, Instance.Fixed)
```

<a id="sym-307502"></a>

## PlainProps::Upgrade::Test::FBatchWriterBase::Write

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 191 · prototype

```
TArray64<uint8> PlainProps::Upgrade::Test::FBatchWriterBase::Write(const IDeclarations & Types) const
```

[Разбор связанной реализации](symbols-0308.md#sym-307510)

<a id="sym-307503"></a>

## PlainProps::Upgrade::Test::FBatchWriter::Build

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 202 · function

```
FBuiltStruct * PlainProps::Upgrade::Test::FBatchWriter::Build(FMemberBuilder & Members,const FStructDeclaration & Decl) const
```

Возвращает результат Members.BuildAndReset с аргументами Scratch, Decl, GDebug. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–202

```
202 Возвращает Members.BuildAndReset(Scratch, Decl, GDebug)
```

<a id="sym-307504"></a>

## PlainProps::Upgrade::Test::FBatchWriter::Save

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 203 · function

```
void PlainProps::Upgrade::Test::FBatchWriter::Save(FDeclId Type,const FBuiltStruct * Value)
```

Передаёт управление Roots.Emplace с аргументами Type, Value. Сам вызов записан как отдельная инструкция.

AST · строки 203–203

```
203 Вызывает Roots.Emplace(Type, Value)
```

<a id="sym-307505"></a>

## PlainProps::Upgrade::Test::FBatchWriter::Write

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 204 · function

```
TArray64<uint8> PlainProps::Upgrade::Test::FBatchWriter::Write() const
```

Возвращает результат FBatchWriterBase::Write с аргументами OldTypes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–204

```
204 Возвращает FBatchWriterBase::Write(OldTypes)
```

<a id="sym-307506"></a>

## PlainProps::Upgrade::Test::ITempBinding::~ITempBinding

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 212 · function

```
PlainProps::Upgrade::Test::ITempBinding::~ITempBinding()
```

AST · строки 212–212

```
212 Пустое тело функции.
```

<a id="sym-307507"></a>

## PlainProps::Upgrade::Test::FBatchSaver::Save

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 224 · function

```
void PlainProps::Upgrade::Test::FBatchSaver::Save(InT && Object,InT && Default={})
```

Границы Ctags · строки 224–230

```
226 Операция — using T = std::remove_reference_t<InT>;
227 Объявляет — FDualStructId Id = IndexStructDualId<FRuntimeIds, TTypename<T>>();
228 Вызывает BindObsolete<T>(Id)
229 Вызывает Roots.Emplace(FDeclId(Id), SaveStructDelta(&Object, FBaseline(&Default), Id, {{GSchemas, GCustoms}, {Scratch}}))
```

<a id="sym-307508"></a>

## PlainProps::Upgrade::Test::FBatchSaver::Write

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 232 · function

```
TArray64<uint8> PlainProps::Upgrade::Test::FBatchSaver::Write() const
```

Возвращает результат FBatchWriterBase::Write с аргументами GDeltaDeclarations. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–232

```
232 Возвращает FBatchWriterBase::Write(GDeltaDeclarations)
```

<a id="sym-307509"></a>

## PlainProps::Upgrade::Test::FBatchSaver::BindObsolete

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 238 · function

```
void PlainProps::Upgrade::Test::FBatchSaver::BindObsolete(FDualStructId Id)
```

AST · строки 238–244

```
240 Если (!GDeltaDeclarations.Find(Id))
242   Вызывает Obsoletes.Emplace(new TTempBinding<T>)
```

<a id="sym-307510"></a>

## PlainProps::Upgrade::Test::FBatchWriterBase::Write

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 251 · function

```
TArray64<uint8> PlainProps::Upgrade::Test::FBatchWriterBase::Write(const IDeclarations & Types) const
```

AST · строки 251–290

```
254 Объявляет — FSchemasBuilder SchemaBuilders(GIds, Types, Scratch, ESchemaFormat::InMemoryNames);
255 Перебор — for (FSavedStruct Root : Roots)
257   Вызывает SchemaBuilders.NoteStructAndMembers(Root.Type, *Root.Value)
259 Объявляет — FBuiltSchemas Schemas = SchemaBuilders.Build();
262 Объявляет — FWriter Writer(GIds, Types, Schemas, ESchemaFormat::InMemoryNames);
265 Объявляет — TArray64<uint8> Out;
266 Объявляет — TArray64<uint8> Tmp;
267 Вызывает WriteInt(Out, TestMagics[1])
268 Вызывает Writer.WriteSchemas(/* Out */ Tmp)
269 Вызывает WriteAlignmentPadding<uint32>(Out)
270 Вызывает WriteInt(Out, IntCastChecked<uint32>(Tmp.Num()))
271 Вызывает WriteArray(Out, Tmp)
272 Вызывает Tmp.Reset()
275 Вызывает WriteInt(Out, TestMagics[2])
276 Перебор — for (FSavedStruct Root : Roots)
278   Вызывает WriteInt(/* out */ Tmp, TestMagics[3])
279   Вызывает WriteInt(/* out */ Tmp, Writer.GetWriteId(Root.Type).Get().Idx)
280   Вызывает Writer.WriteMembers(/* out */ Tmp, Root.Type, *Root.Value)
281   Вызывает WriteSkippableSlice(Out, Tmp)
282   Вызывает Tmp.Reset()
286 Вызывает WriteSkippableSlice(Out, TConstArrayView64<uint8>())
287 Вызывает WriteInt(Out, TestMagics[4])
289 Возвращает Out
```

<a id="sym-307511"></a>

## PlainProps::Upgrade::Test::FBatchLoader::FBatchLoader

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 297 · function

```
PlainProps::Upgrade::Test::FBatchLoader::FBatchLoader(FMemoryView Data)
```

AST · строки 297–325

```
300 Объявляет — FByteReader It(Data);
301 Вызывает CHECK(It.Grab<uint32>() == TestMagics[1])
302 Вызывает It.SkipAlignmentPadding<uint32>()
303 Объявляет — uint32 SchemasSize = It.Grab<uint32>();
304 Объявляет — FMemoryView SchemasView = It.GrabSlice(SchemasSize);
305 Записывает в Schemas значение ValidateSchemas(SchemasView)
306 Объявляет — FSchemaBatchId Batch = MountReadSchemas(Schemas);
307 Вызывает CHECK(It.Grab<uint32>() == TestMagics[2])
310 Цикл с условием — while (uint64 NumBytes = It.GrabVarIntU())
312   Объявляет — FByteReader RootIt(It.GrabSlice(NumBytes));
313   Вызывает CHECK(RootIt.Grab<uint32>() == TestMagics[3])
314   Объявляет — FStructSchemaId Schema = { RootIt.Grab<uint32>() };
315   Вызывает Roots.Add({ { Schema, Batch }, RootIt })
318 Вызывает CHECK(It.Grab<uint32>() == TestMagics[4])
319 Вызывает check(!Roots.IsEmpty())
322 Записывает в RuntimeIds значение { IndexAllRuntimeIds(*Schemas, GIds) }
323 Объявляет — TConstArrayView<FStructId> StructIds = FInnerIds{RuntimeIds}.GetStructIds(Schemas->NumStructSchemas);
324 Записывает в Plans значение CreateLoadPlans(Batch, GCustoms, GSchemas, StructIds, ESchemaFormat::InMemoryNames)
```

<a id="sym-307512"></a>

## PlainProps::Upgrade::Test::FBatchLoader::~FBatchLoader

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 327 · function

```
PlainProps::Upgrade::Test::FBatchLoader::~FBatchLoader()
```

Передаёт управление UnmountReadSchemas с аргументами Roots[0].Schema.Batch. Сам вызов записан как отдельная инструкция.

AST · строки 327–330

```
329 Вызывает UnmountReadSchemas(Roots[0].Schema.Batch)
```

<a id="sym-307513"></a>

## PlainProps::Upgrade::Test::FBatchLoader::GetSchemas

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 332 · function

```
const FSchemaBatch & PlainProps::Upgrade::Test::FBatchLoader::GetSchemas() const
```

Границы Ctags · строки 332–332

```
332 Возвращает *Schemas
```

<a id="sym-307514"></a>

## PlainProps::Upgrade::Test::FBatchLoader::GetRuntimeIds

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 333 · function

```
TConstArrayView<FInnerId> PlainProps::Upgrade::Test::FBatchLoader::GetRuntimeIds() const
```

AST · строки 333–333

```
333 Возвращает RuntimeIds
```

<a id="sym-307515"></a>

## PlainProps::Upgrade::Test::FBatchLoader::GetRoots

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 334 · function

```
TConstArrayView<FStructView> PlainProps::Upgrade::Test::FBatchLoader::GetRoots() const
```

AST · строки 334–334

```
334 Возвращает Roots
```

<a id="sym-307516"></a>

## PlainProps::Upgrade::Test::FBatchLoader::Load

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 337 · function

```
T PlainProps::Upgrade::Test::FBatchLoader::Load(int32 Idx) const
```

AST · строки 337–342

```
339 Объявляет — T Out;
340 Вызывает LoadStruct(&Out, Roots[Idx].Values, Roots[Idx].Schema.Id, *Plans)
341 Возвращает MoveTemp(Out)
```

<a id="sym-307517"></a>

## PlainProps::Upgrade::Test::Run

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 354 · function

```
void PlainProps::Upgrade::Test::Run(FHistory & History,void (* SaveOld)(FBatchSaver &),void (* TestNew)(FBatchLoader &))
```

AST · строки 354–387

```
357 Объявляет — TArray64<uint8> OldData;
359 Объявляет — FScratchAllocator Scratch;
360 Объявляет — FBatchSaver OldBatch(Scratch);
361 Вызывает SaveOld(OldBatch)
362 Записывает в OldData значение OldBatch.Write()
365 Объявляет — TArray64<uint8> NewData;
368 Объявляет — FBatchLoader OldBatch(MakeMemoryView(OldData));
371 Объявляет — FBatchUpgrader Upgrader(OldBatch.GetSchemas(), OldBatch.GetRuntimeIds(), GIds);
372 Объявляет — FBindDeclarations Declarations(GEnums, GCustoms, GSchemas);
373 Вызывает CHECK(!Upgrader.MatchSchemas(Declarations))
374 Объявляет — FScratchAllocator Scratch;
375 Объявляет — TArray<FUpgradedInstance> NewRoots = Upgrader.Upgrade(OldBatch.GetRoots(), History, Scratch);
376 Вызывает CheckMismatches(NewRoots, FDebugPrinter(History.Ids, History.LooseIds))
379 Объявляет — FBatchSaver NewBatch(Scratch);
380 Вызывает NewBatch.SetRoots(NewRoots)
381 Записывает в NewData значение NewBatch.Write()
385 Объявляет — FBatchLoader NewBatch(MakeMemoryView(NewData));
386 Вызывает TestNew(NewBatch)
```

<a id="sym-307518"></a>

## PlainProps::Upgrade::Test::FUpgradedBatch::ResolveName

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 402 · function

```
FAnsiString PlainProps::Upgrade::Test::FUpgradedBatch::ResolveName(FDeclId Id,FLooseMember Member) const
```

AST · строки 402–402

```
402 Возвращает GIds.ResolveName(LooseIds.Get(Id).Resolve(Member.GetName()).Get().Id)
```

<a id="sym-307519"></a>

## PlainProps::Upgrade::Test::RunUntyped

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 405 · function

```
void PlainProps::Upgrade::Test::RunUntyped(void (* WriteUntyped)(FBatchWriter &),void (* ChronicleUntyped)(FTestUpgrades),void (* TestUntyped)(FUpgradedBatch))
```

AST · строки 405–437

```
408 Объявляет — TArray64<uint8> OldData;
410 Объявляет — FScratchAllocator Scratch;
411 Объявляет — FBatchWriter OldBatch(Scratch);
412 Вызывает WriteUntyped(OldBatch)
413 Записывает в OldData значение OldBatch.Write()
417 Объявляет — FUnboundDeclarations NewTypes;
418 Объявляет — FHistoryPtr History = MakeHistory(NewTypes, GIds);
419 Вызывает ChronicleUntyped({NewTypes, *History})
422 Объявляет — FScratchAllocator Scratch;
423 Объявляет — TArray<FUpgradedInstance> Roots;
426 Объявляет — FBatchLoader OldBatch(MakeMemoryView(OldData));
429 Объявляет — FBatchUpgrader Upgrader(OldBatch.GetSchemas(), OldBatch.GetRuntimeIds(), GIds);
430 Вызывает CHECK(!Upgrader.MatchSchemas(NewTypes))
432 Записывает в Roots значение Upgrader.Upgrade(OldBatch.GetRoots(), *History, Scratch)
436 Вызывает TestUntyped({Roots, History->LooseIds})
```

<a id="sym-307520"></a>

## PlainProps::Upgrade::Test::FTestMemberReader::~FTestMemberReader

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 446 · function

```
PlainProps::Upgrade::Test::FTestMemberReader::~FTestMemberReader()
```

AST · строки 446–453

```
448 Вызывает CHECK(MemberIdx == NumMembers)
449 Вызывает CHECK(RangeTypeIdx == NumRangeTypes)
450 Ветка препроцессора — #if DO_CHECK
451   Вызывает CHECK(InnerSchemaIdx == NumInnerSchemas)
```

<a id="sym-307521"></a>

## PlainProps::Upgrade::Test::MakeArray

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 457 · function

```
TArray<OutType> PlainProps::Upgrade::Test::MakeArray(const InType & Items)
```

AST · строки 457–466

```
459 Объявляет — TArray<OutType> Out;
460 Вызывает Out.Reserve(IntCastChecked<int32>(Items.Num()))
461 Перебор — for (const auto& Item : Items)
463   Вызывает Out.Emplace(Item)
465 Возвращает Out
```

<a id="sym-307522"></a>

## PlainProps::Upgrade::Test::PP_REFLECT_ENUM

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 479 · prototype

```
PlainProps::Upgrade::Test::PP_REFLECT_ENUM(PlainProps::Upgrade::Test,ERename0,Same,OldA,OldB1,OldB2)
```

[Одноимённые определения макроса](macros.md#macro-1649)

<a id="sym-307523"></a>

## PlainProps::Upgrade::Test::PP_REFLECT_ENUM

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 480 · prototype

```
PlainProps::Upgrade::Test::PP_REFLECT_ENUM(PlainProps::Upgrade::Test,ERename,Same,NewA,NewB)
```

[Одноимённые определения макроса](macros.md#macro-1649)

<a id="sym-307524"></a>

## PlainProps::Upgrade::Test::PP_REFLECT_ENUM

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 481 · prototype

```
PlainProps::Upgrade::Test::PP_REFLECT_ENUM(PlainProps::Upgrade::Test,EFlagify,A,B)
```

[Одноимённые определения макроса](macros.md#macro-1649)

<a id="sym-307525"></a>

## PlainProps::Upgrade::Test::PP_REFLECT_ENUM

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 482 · prototype

```
PlainProps::Upgrade::Test::PP_REFLECT_ENUM(PlainProps::Upgrade::Test,EFlatten,A,B,AB)
```

[Одноимённые определения макроса](macros.md#macro-1649)

<a id="sym-307526"></a>

## PlainProps::Upgrade::Test::PP_REFLECT_ENUM

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 514 · prototype

```
PlainProps::Upgrade::Test::PP_REFLECT_ENUM(PlainProps::Upgrade::Test,EFlag,A,B)
```

[Одноимённые определения макроса](macros.md#macro-1649)

<a id="sym-307527"></a>

## PlainProps::Upgrade::Test::PP_REFLECT_STRUCT

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 517 · prototype

```
PlainProps::Upgrade::Test::PP_REFLECT_STRUCT(PlainProps::Upgrade::Test,FPoint,void,X,Y)
```

[Одноимённые определения макроса](macros.md#macro-1651)

<a id="sym-307528"></a>

## PlainProps::Upgrade::Test::operator ==

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 518 · function

```
bool PlainProps::Upgrade::Test::operator ==(FPoint A,FPoint B)
```

AST · строки 518–518

```
518 Возвращает A.X == B.X && A.Y == B.Y
```

<a id="sym-307529"></a>

## PlainProps::Upgrade::Test::PP_REFLECT_STRUCT

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 533 · prototype

```
PlainProps::Upgrade::Test::PP_REFLECT_STRUCT(PlainProps::Upgrade::Test,FBasicOld,void,Widen,Rename,Reorder,Drop,Unchanged,FlagA,FlagB,PointX,PointY,Guid)
```

[Одноимённые определения макроса](macros.md#macro-1651)

<a id="sym-307530"></a>

## PlainProps::Upgrade::Test::FBasic::operator ==

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 546 · prototype

```
bool PlainProps::Upgrade::Test::FBasic::operator ==(const FBasic &) const
```

Явное объявление · строки 546–546

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-307531"></a>

## PlainProps::Upgrade::Test::PP_REFLECT_STRUCT

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 548 · prototype

```
PlainProps::Upgrade::Test::PP_REFLECT_STRUCT(PlainProps::Upgrade::Test,FBasic,void,Widen,Reorder,Renamed,Unchanged,Flags,Point,GuidAB,GuidCD)
```

[Одноимённые определения макроса](macros.md#macro-1651)

<a id="sym-307532"></a>

## PlainProps::Upgrade::Test::Record

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 552 · function

```
void PlainProps::Upgrade::Test::Record(TChroniclesOf<FBasic> Out)
```

AST · строки 552–618

```
554 Объявляет — FChronicler BasicOld(Out, "PlainProps::Upgrade::Test", "FBasicOld");
556 Вызывает BasicOld.In<R1>([](IOps& Out) { Out.Add({"Widen"_U32}, {"Widen"_U64}, [](FIns In, FOuts Out, FContext Ctx) { Out[0].U64() = In[0].U32(); }); Out.Add({"Rename"_S32}, {"Renamed"_S32}, [](FIns In, FOuts Out, FContext Ctx) { Out[0].S32() = In[0].S32(); }); Out.Add({"Drop"_F64}, {}, [](FIns, FOuts, FContext) {}); // Partial declaration of the members / enumerators that will be accessed // Note a chronicle might need multiple declarations for a type if it changed during chronicle FEnumFlagNames AB = Out.NameFlags({"PlainProps::Upgrade::Test", "EFlag"}, {"A", "B"}); // Executed last if only FlagA or FlagB was sparsely saved Out.Add({~"FlagA"_B1, ~"FlagB"_B1}, {"Flags"_Enum(AB)}, [](FIns In, FOuts Out, FContext) { FOutFlags Flags = Out[0].EnumFlags(); Flags[/* A */ 0] = In[/* FlagA */ 0].OptBool(); Flags[/* B */ 1] = In[/* FlagB */ 1].OptBool(); }); })
583 Объявляет — FChronicler Basic(Out, "PlainProps::Upgrade::Test", "FBasic");
584 Вызывает BasicOld.Rename<R1>(Basic.GetName())
585 Вызывает Basic.In<R1>([](IOps& Out) { // Partial declaration of the members / enumerators that will be accessed // Note a chronicle might need multiple declarations for a type if it changed during chronicle FStructMemberNames XY = Out.NameMembers({"PlainProps::Upgrade::Test", "FPoint"}, {"X"_F32, "Y"_F32}); Out.Add({ ~"PointX"_F32, ~"PointY"_F32 }, { "Point"_Struct(XY) }, [](FIns In, FOuts Out, FContext) { FOutMembers Point = Out[0].StructMembers(); Point[/* X */ 0].F32() = In[/* PointX */ 0].OptF32().Get(0.f); Point[/* Y */ 1].F32() = In[/* PointY */ 1].OptF32().Get(0.f); }); FStructId GuidId = Out.NameStruct({/*"/Script/CoreUObject"*/ "", "Guid"}); Out.Add({"Guid"_Struct(GuidId)}, {"GuidRenamed"_Struct(GuidId)}, [](FIns In, FOuts Out, FContext Ctx) { Out[0].Struct() = In[0].Struct(); }); FStructMemberNames ABCD = Out.NameMembers(GuidId, {"A"_U32, "B"_U32, "C"_U32, "D"_U32}); Out.Add({ "GuidRenamed"_Struct(ABCD) }, { "GuidAB"_U64, "GuidCD"_U64 }, [](FIns In, FOuts Out, FContext) { FInMembers ABCD = In[0].StructMembers(); uint64 A = ABCD[0].U32(); uint64 B = ABCD[1].U32(); uint64 C = ABCD[2].U32(); uint64 D = ABCD[3].U32(); Out[/* GuidAB */ 0].U64() = (A << 32) | B; Out[/* GuidCD */ 1].U64() = (C << 32) | D; }); })
```

<a id="sym-307533"></a>

## PlainProps::Upgrade::Test::Record::__anon720465a00102

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 557 · function

```
PlainProps::Upgrade::Test::Record::__anon720465a00102(IOps& Out)
```

Лямбда AST · строки 557–581

```
556 Захват лямбды — []
558 Вызывает Out.Add({"Widen"_U32}, {"Widen"_U64}, [](FIns In, FOuts Out, FContext Ctx) { Out[0].U64() = In[0].U32(); })
563 Вызывает Out.Add({"Rename"_S32}, {"Renamed"_S32}, [](FIns In, FOuts Out, FContext Ctx) { Out[0].S32() = In[0].S32(); })
568 Вызывает Out.Add({"Drop"_F64}, {}, [](FIns, FOuts, FContext) {})
572 Объявляет — FEnumFlagNames AB = Out.NameFlags({"PlainProps::Upgrade::Test", "EFlag"}, {"A", "B"});
575 Вызывает Out.Add({~"FlagA"_B1, ~"FlagB"_B1}, {"Flags"_Enum(AB)}, [](FIns In, FOuts Out, FContext) { FOutFlags Flags = Out[0].EnumFlags(); Flags[/* A */ 0] = In[/* FlagA */ 0].OptBool(); Flags[/* B */ 1] = In[/* FlagB */ 1].OptBool(); })
```

<a id="sym-307534"></a>

## PlainProps::Upgrade::Test::Record::__anon720465a00102::__anon720465a00202

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 559 · function

```
PlainProps::Upgrade::Test::Record::__anon720465a00102::__anon720465a00202(FIns In, FOuts Out, FContext Ctx)
```

Лямбда AST · строки 559–561

```
558 Захват лямбды — []
560 Записывает в Out[0].U64() значение In[0].U32()
```

<a id="sym-307535"></a>

## PlainProps::Upgrade::Test::Record::__anon720465a00102::__anon720465a00302

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 564 · function

```
PlainProps::Upgrade::Test::Record::__anon720465a00102::__anon720465a00302(FIns In, FOuts Out, FContext Ctx)
```

Лямбда AST · строки 564–566

```
563 Захват лямбды — []
565 Записывает в Out[0].S32() значение In[0].S32()
```

<a id="sym-307536"></a>

## PlainProps::Upgrade::Test::Record::__anon720465a00102::__anon720465a00402

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 568 · function

```
PlainProps::Upgrade::Test::Record::__anon720465a00102::__anon720465a00402(FIns, FOuts, FContext)
```

Лямбда AST · строки 568–568

```
568 Захват лямбды — []
568 Пустое тело функции.
```

<a id="sym-307537"></a>

## PlainProps::Upgrade::Test::Record::__anon720465a00102::__anon720465a00502

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 576 · function

```
PlainProps::Upgrade::Test::Record::__anon720465a00102::__anon720465a00502(FIns In, FOuts Out, FContext)
```

Лямбда AST · строки 576–580

```
575 Захват лямбды — []
577 Объявляет — FOutFlags Flags = Out[0].EnumFlags();
578 Записывает в Flags[/* A */ 0] значение In[/* FlagA */ 0].OptBool()
579 Записывает в Flags[/* B */ 1] значение In[/* FlagB */ 1].OptBool()
```

<a id="sym-307538"></a>

## PlainProps::Upgrade::Test::Record::__anon720465a00602

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 586 · function

```
PlainProps::Upgrade::Test::Record::__anon720465a00602(IOps& Out)
```

Лямбда AST · строки 586–617

```
585 Захват лямбды — []
590 Объявляет — FStructMemberNames XY = Out.NameMembers({"PlainProps::Upgrade::Test", "FPoint"}, {"X"_F32, "Y"_F32});
591 Вызывает Out.Add({ ~"PointX"_F32, ~"PointY"_F32 }, { "Point"_Struct(XY) }, [](FIns In, FOuts Out, FContext) { FOutMembers Point = Out[0].StructMembers(); Point[/* X */ 0].F32() = In[/* PointX */ 0].OptF32().Get(0.f); Point[/* Y */ 1].F32() = In[/* PointY */ 1].OptF32().Get(0.f); })
598 Объявляет — FStructId GuidId = Out.NameStruct({/*"/Script/CoreUObject"*/ "", "Guid"});
599 Вызывает Out.Add({"Guid"_Struct(GuidId)}, {"GuidRenamed"_Struct(GuidId)}, [](FIns In, FOuts Out, FContext Ctx) { Out[0].Struct() = In[0].Struct(); })
604 Объявляет — FStructMemberNames ABCD = Out.NameMembers(GuidId, {"A"_U32, "B"_U32, "C"_U32, "D"_U32});
605 Вызывает Out.Add({ "GuidRenamed"_Struct(ABCD) }, { "GuidAB"_U64, "GuidCD"_U64 }, [](FIns In, FOuts Out, FContext) { FInMembers ABCD = In[0].StructMembers(); uint64 A = ABCD[0].U32(); uint64 B = ABCD[1].U32(); uint64 C = ABCD[2].U32(); uint64 D = ABCD[3].U32(); Out[/* GuidAB */ 0].U64() = (A << 32) | B; Out[/* GuidCD */ 1].U64() = (C << 32) | D; })
```

<a id="sym-307539"></a>

## PlainProps::Upgrade::Test::Record::__anon720465a00602::__anon720465a00702

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 592 · function

```
PlainProps::Upgrade::Test::Record::__anon720465a00602::__anon720465a00702(FIns In, FOuts Out, FContext)
```

Лямбда AST · строки 592–596

```
591 Захват лямбды — []
593 Объявляет — FOutMembers Point = Out[0].StructMembers();
594 Записывает в Point[/* X */ 0].F32() значение In[/* PointX */ 0].OptF32().Get(0.f)
595 Записывает в Point[/* Y */ 1].F32() значение In[/* PointY */ 1].OptF32().Get(0.f)
```

<a id="sym-307540"></a>

## PlainProps::Upgrade::Test::Record::__anon720465a00602::__anon720465a00802

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 600 · function

```
PlainProps::Upgrade::Test::Record::__anon720465a00602::__anon720465a00802(FIns In, FOuts Out, FContext Ctx)
```

Лямбда AST · строки 600–602

```
599 Захват лямбды — []
601 Записывает в Out[0].Struct() значение In[0].Struct()
```

<a id="sym-307541"></a>

## PlainProps::Upgrade::Test::Record::__anon720465a00602::__anon720465a00902

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 606 · function

```
PlainProps::Upgrade::Test::Record::__anon720465a00602::__anon720465a00902(FIns In, FOuts Out, FContext)
```

Лямбда AST · строки 606–616

```
605 Захват лямбды — []
607 Объявляет — FInMembers ABCD = In[0].StructMembers();
609 Объявляет — uint64 A = ABCD[0].U32();
610 Объявляет — uint64 B = ABCD[1].U32();
611 Объявляет — uint64 C = ABCD[2].U32();
612 Объявляет — uint64 D = ABCD[3].U32();
614 Записывает в Out[/* GuidAB */ 0].U64() значение (A << 32) | B
615 Записывает в Out[/* GuidCD */ 1].U64() значение (C << 32) | D
```

<a id="sym-307542"></a>

## PlainProps::Upgrade::Test::PP_REFLECT_ENUM

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 726 · prototype

```
PlainProps::Upgrade::Test::PP_REFLECT_ENUM(PlainProps::Upgrade::Test,EFlat,A,B,C)
```

[Одноимённые определения макроса](macros.md#macro-1649)

<a id="sym-307543"></a>

## PlainProps::Upgrade::Test::FStr::operator ==

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 731 · prototype

```
bool PlainProps::Upgrade::Test::FStr::operator ==(const FStr &) const
```

Явное объявление · строки 731–731

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-307544"></a>

## PlainProps::Upgrade::Test::PP_REFLECT_STRUCT

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 733 · prototype

```
PlainProps::Upgrade::Test::PP_REFLECT_STRUCT(PlainProps::Upgrade::Test,FStr,void,Data)
```

[Одноимённые определения макроса](macros.md#macro-1651)

<a id="sym-307545"></a>

## PlainProps::Upgrade::Test::FPoints::operator ==

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 739 · prototype

```
bool PlainProps::Upgrade::Test::FPoints::operator ==(const FPoints &) const
```

Явное объявление · строки 739–739

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-307546"></a>

## PlainProps::Upgrade::Test::PP_REFLECT_STRUCT

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 741 · prototype

```
PlainProps::Upgrade::Test::PP_REFLECT_STRUCT(PlainProps::Upgrade::Test,FPoints,void,Xs,Ys)
```

[Одноимённые определения макроса](macros.md#macro-1651)

<a id="sym-307547"></a>

## PlainProps::Upgrade::Test::PP_REFLECT_STRUCT

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 755 · prototype

```
PlainProps::Upgrade::Test::PP_REFLECT_STRUCT(PlainProps::Upgrade::Test,FRangesA,void,Leaves,String,Points,Series,Unterminated,Sorted,Enums,Bools)
```

[Одноимённые определения макроса](macros.md#macro-1651)

<a id="sym-307548"></a>

## PlainProps::Upgrade::Test::FRangesB::operator ==

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 768 · prototype

```
bool PlainProps::Upgrade::Test::FRangesB::operator ==(const FRangesB &) const
```

Явное объявление · строки 768–768

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-307549"></a>

## PlainProps::Upgrade::Test::PP_REFLECT_STRUCT

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 770 · prototype

```
PlainProps::Upgrade::Test::PP_REFLECT_STRUCT(PlainProps::Upgrade::Test,FRangesB,void,Leaves,String,Points,Series,SeriesStarts,Terminated,Reversed,Cycled,Negated)
```

[Одноимённые определения макроса](macros.md#macro-1651)

<a id="sym-307550"></a>

## PlainProps::Upgrade::Test::Record

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 772 · function

```
void PlainProps::Upgrade::Test::Record(TChroniclesOf<FRangesB> Out)
```

AST · строки 772–870

```
774 Объявляет — FChronicler RangesA(Out, "PlainProps::Upgrade::Test", "FRangesA");
776 Вызывает RangesA.In<R0>([](IOps& Out) { FEnumFlagNames AB = Out.NameFlags({"PlainProps::Upgrade::Test", "EFlag"}, {"A", "B"}); Out.Add({"Leaves"_U8s}, {"Leaves"_Enums(AB)}, [](FIns In, FOuts Out, FContext Ctx) { TInItems<uint8> Ints = In[0].U8s().Items(); TFiller<FOutFlags> Enums = Out[0].EnumsFlags(2).New(Ints.Num(), Ctx); for (uint8 Int : Ints) { Enums << uint64((/* A */ Int & 1) | (/* B */ Int & 2)); } }); FStructMemberNames Data = Out.NameMembers({"PlainProps::Upgrade::Test", "FStr"}, {"Data"_Str}); Out.Add({"String"_Str}, {"String"_Struct(Data)}, [](FIns In, FOuts Out, FContext Ctx) { Out[/* String */ 0].StructMembers()[/* Data */ 0].Str() = In[/* String */ 0].Str(); }); FStructMemberNames XY = Out.NameMembers({"PlainProps::Upgrade::Test", "FPoint"}, {"X"_F32, "Y"_F32}); FStructMemberNames XsYs = Out.NameMembers({"PlainProps::Upgrade::Test", "FPoints"}, {"Xs"_F32s, "Ys"_F32s}); Out.Add({"Points"_Structs(XY)}, {"Points"_Struct(XsYs)}, [](FIns In, FOuts Out, FContext Ctx) { TInItems<FInMembers> InPoints = In[0].StructsMembers(2).Items(); FOutMembers OutPoints = Out[0].StructMembers(); TFiller<float> Xs = OutPoints[0].F32s().New(InPoints.Num(), Ctx); TFiller<float> Ys = OutPoints[1].F32s().New(InPoints.Num(), Ctx); for (FInMembers XY : InPoints) { Xs << XY[0].F32(); Ys << XY[1].F32(); } }); FStructId Point = Out.NameStruct({"PlainProps::Upgrade::Test", "FPoint"}); Out.Add({"Series"_Structs(Point).Range()}, {"Series"_Structs(Point), "SeriesStarts"_S32s}, [](FIns In, FOuts Out, FContext Ctx) { TInItems<FInStruct, 2> InSeries = In[0].Range<FInStruct, 2>().Items(); TFiller<int32> OutStarts = Out[1].S32s().New(InSeries.Num(), Ctx); int32 Start = 0; for (TInItems<FInStruct> InSerie : InSeries) { OutStarts << Start; Start += InSerie.Num(); } TFiller<FOutStruct> OutSeries = Out[0].Structs().New(Start, Ctx); for (TInItems<FInStruct> InSerie : InSeries) { OutSeries << InSerie; } }); Out.Add({"Unterminated"_Str}, {"Terminated"_Str}, [](FIns In, FOuts Out, FContext Ctx) { TInItems<char8_t> Unterminated = In[0].Str().Items(); TFiller<char8_t> Terminated = Out[0].Str().New(Unterminated.Num() + 1, Ctx); Terminated << Unterminated << '\0'; }); FOpaqueEnum Flat = Out.NameFlatEnum({"PlainProps::Upgrade::Test", "EFlat"}); Out.Add({"Sorted"_Enums(Flat)}, {"Reversed"_Enums(Flat)}, [](FIns In, FOuts Out, FContext Ctx) { TInItems<FInEnum> Sorted = In[0].Enums().Items(); TOutItems<FOutEnum> Reversed = Out[0].Enums().New(Sorted.Num(), Ctx); for (uint64 Idx = Sorted.Num(); FInEnum Enum : Sorted) { Reversed[--Idx] = Enum; } }); FEnumeratorNames ABC = Out.NameEnumerators({"PlainProps::Upgrade::Test", "EFlat"}, {"A","B","C"}); Out.Add({"Enums"_Enums(ABC)}, {"Cycled"_Enums(ABC)}, [](FIns In, FOuts Out, FContext Ctx) { TInItems<FInEnumerator> Enums = In[0].Enumerators(3).Items(); TFiller<FOutEnumerator> Cycled = Out[0].Enumerators(3).New(Enums.Num(), Ctx); for (FInEnumerator Enum : Enums) { Cycled << (Enum.GetIndex() + 1) % 3; } }); Out.Add({"Bools"_Bools}, {"Negated"_Bools}, [](FIns In, FOuts Out, FContext Ctx) { TInItems<bool> Bools = In[0].Bools().Items(); TFiller<bool> Negated = Out[0].Bools().New(Bools.Num(), Ctx); for (bool Bool : Bools) { Negated << !Bool; } }); })
869 Вызывает RangesA.Rename<R0>({"PlainProps::Upgrade::Test", "FRangesB"})
```

<a id="sym-307551"></a>

## PlainProps::Upgrade::Test::Record::__anon720465a00a02

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 777 · function

```
PlainProps::Upgrade::Test::Record::__anon720465a00a02(IOps& Out)
```

Лямбда AST · строки 777–868

```
776 Захват лямбды — []
778 Объявляет — FEnumFlagNames AB = Out.NameFlags({"PlainProps::Upgrade::Test", "EFlag"}, {"A", "B"});
779 Вызывает Out.Add({"Leaves"_U8s}, {"Leaves"_Enums(AB)}, [](FIns In, FOuts Out, FContext Ctx) { TInItems<uint8> Ints = In[0].U8s().Items(); TFiller<FOutFlags> Enums = Out[0].EnumsFlags(2).New(Ints.Num(), Ctx); for (uint8 Int : Ints) { Enums << uint64((/* A */ Int & 1) | (/* B */ Int & 2)); } })
789 Объявляет — FStructMemberNames Data = Out.NameMembers({"PlainProps::Upgrade::Test", "FStr"}, {"Data"_Str});
790 Вызывает Out.Add({"String"_Str}, {"String"_Struct(Data)}, [](FIns In, FOuts Out, FContext Ctx) { Out[/* String */ 0].StructMembers()[/* Data */ 0].Str() = In[/* String */ 0].Str(); })
795 Объявляет — FStructMemberNames XY = Out.NameMembers({"PlainProps::Upgrade::Test", "FPoint"}, {"X"_F32, "Y"_F32});
796 Объявляет — FStructMemberNames XsYs = Out.NameMembers({"PlainProps::Upgrade::Test", "FPoints"}, {"Xs"_F32s, "Ys"_F32s});
797 Вызывает Out.Add({"Points"_Structs(XY)}, {"Points"_Struct(XsYs)}, [](FIns In, FOuts Out, FContext Ctx) { TInItems<FInMembers> InPoints = In[0].StructsMembers(2).Items(); FOutMembers OutPoints = Out[0].StructMembers(); TFiller<float> Xs = OutPoints[0].F32s().New(InPoints.Num(), Ctx); TFiller<float> Ys = OutPoints[1].F32s().New(InPoints.Num(), Ctx); for (FInMembers XY : InPoints) { Xs << XY[0].F32(); Ys << XY[1].F32(); } })
810 Объявляет — FStructId Point = Out.NameStruct({"PlainProps::Upgrade::Test", "FPoint"});
811 Вызывает Out.Add({"Series"_Structs(Point).Range()}, {"Series"_Structs(Point), "SeriesStarts"_S32s}, [](FIns In, FOuts Out, FContext Ctx) { TInItems<FInStruct, 2> InSeries = In[0].Range<FInStruct, 2>().Items(); TFiller<int32> OutStarts = Out[1].S32s().New(InSeries.Num(), Ctx); int32 Start = 0; for (TInItems<FInStruct> InSerie : InSeries) { OutStarts << Start; Start += InSerie.Num(); } TFiller<FOutStruct> OutSeries = Out[0].Structs().New(Start, Ctx); for (TInItems<FInStruct> InSerie : InSeries) { OutSeries << InSerie; } })
829 Вызывает Out.Add({"Unterminated"_Str}, {"Terminated"_Str}, [](FIns In, FOuts Out, FContext Ctx) { TInItems<char8_t> Unterminated = In[0].Str().Items(); TFiller<char8_t> Terminated = Out[0].Str().New(Unterminated.Num() + 1, Ctx); Terminated << Unterminated << '\0'; })
836 Объявляет — FOpaqueEnum Flat = Out.NameFlatEnum({"PlainProps::Upgrade::Test", "EFlat"});
837 Вызывает Out.Add({"Sorted"_Enums(Flat)}, {"Reversed"_Enums(Flat)}, [](FIns In, FOuts Out, FContext Ctx) { TInItems<FInEnum> Sorted = In[0].Enums().Items(); TOutItems<FOutEnum> Reversed = Out[0].Enums().New(Sorted.Num(), Ctx); for (uint64 Idx = Sorted.Num(); FInEnum Enum : Sorted) { Reversed[--Idx] = Enum; } })
847 Объявляет — FEnumeratorNames ABC = Out.NameEnumerators({"PlainProps::Upgrade::Test", "EFlat"}, {"A","B","C"});
848 Вызывает Out.Add({"Enums"_Enums(ABC)}, {"Cycled"_Enums(ABC)}, [](FIns In, FOuts Out, FContext Ctx) { TInItems<FInEnumerator> Enums = In[0].Enumerators(3).Items(); TFiller<FOutEnumerator> Cycled = Out[0].Enumerators(3).New(Enums.Num(), Ctx); for (FInEnumerator Enum : Enums) { Cycled << (Enum.GetIndex() + 1) % 3; } })
858 Вызывает Out.Add({"Bools"_Bools}, {"Negated"_Bools}, [](FIns In, FOuts Out, FContext Ctx) { TInItems<bool> Bools = In[0].Bools().Items(); TFiller<bool> Negated = Out[0].Bools().New(Bools.Num(), Ctx); for (bool Bool : Bools) { Negated << !Bool; } })
```

<a id="sym-307552"></a>

## PlainProps::Upgrade::Test::Record::__anon720465a00a02::__anon720465a00b02

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 780 · function

```
PlainProps::Upgrade::Test::Record::__anon720465a00a02::__anon720465a00b02(FIns In, FOuts Out, FContext Ctx)
```

Лямбда AST · строки 780–787

```
779 Захват лямбды — []
781 Объявляет — TInItems<uint8> Ints = In[0].U8s().Items();
782 Объявляет — TFiller<FOutFlags> Enums = Out[0].EnumsFlags(2).New(Ints.Num(), Ctx);
783 Перебор — for (uint8 Int : Ints)
785   Операция — Enums << uint64((/* A */ Int & 1) | (/* B */ Int & 2))
```

<a id="sym-307553"></a>

## PlainProps::Upgrade::Test::Record::__anon720465a00a02::__anon720465a00c02

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 791 · function

```
PlainProps::Upgrade::Test::Record::__anon720465a00a02::__anon720465a00c02(FIns In, FOuts Out, FContext Ctx)
```

Лямбда AST · строки 791–793

```
790 Захват лямбды — []
792 Записывает в Out[/* String */ 0].StructMembers()[/* Data */ 0].Str() значение In[/* String */ 0].Str()
```

<a id="sym-307554"></a>

## PlainProps::Upgrade::Test::Record::__anon720465a00a02::__anon720465a00d02

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 798 · function

```
PlainProps::Upgrade::Test::Record::__anon720465a00a02::__anon720465a00d02(FIns In, FOuts Out, FContext Ctx)
```

Лямбда AST · строки 798–808

```
797 Захват лямбды — []
799 Объявляет — TInItems<FInMembers> InPoints = In[0].StructsMembers(2).Items();
800 Объявляет — FOutMembers OutPoints = Out[0].StructMembers();
801 Объявляет — TFiller<float> Xs = OutPoints[0].F32s().New(InPoints.Num(), Ctx);
802 Объявляет — TFiller<float> Ys = OutPoints[1].F32s().New(InPoints.Num(), Ctx);
803 Перебор — for (FInMembers XY : InPoints)
805   Операция — Xs << XY[0].F32()
806   Операция — Ys << XY[1].F32()
```

<a id="sym-307555"></a>

## PlainProps::Upgrade::Test::Record::__anon720465a00a02::__anon720465a00e02

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 812 · function

```
PlainProps::Upgrade::Test::Record::__anon720465a00a02::__anon720465a00e02(FIns In, FOuts Out, FContext Ctx)
```

Лямбда AST · строки 812–827

```
811 Захват лямбды — []
813 Объявляет — TInItems<FInStruct, 2> InSeries = In[0].Range<FInStruct, 2>().Items();
814 Объявляет — TFiller<int32> OutStarts = Out[1].S32s().New(InSeries.Num(), Ctx);
815 Объявляет — int32 Start = 0;
816 Перебор — for (TInItems<FInStruct> InSerie : InSeries)
818   Операция — OutStarts << Start
819   Обновляет Start операцией += с InSerie.Num()
822 Объявляет — TFiller<FOutStruct> OutSeries = Out[0].Structs().New(Start, Ctx);
823 Перебор — for (TInItems<FInStruct> InSerie : InSeries)
825   Операция — OutSeries << InSerie
```

<a id="sym-307556"></a>

## PlainProps::Upgrade::Test::Record::__anon720465a00a02::__anon720465a00f02

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 830 · function

```
PlainProps::Upgrade::Test::Record::__anon720465a00a02::__anon720465a00f02(FIns In, FOuts Out, FContext Ctx)
```

Лямбда AST · строки 830–834

```
829 Захват лямбды — []
831 Объявляет — TInItems<char8_t> Unterminated = In[0].Str().Items();
832 Объявляет — TFiller<char8_t> Terminated = Out[0].Str().New(Unterminated.Num() + 1, Ctx);
833 Операция — Terminated << Unterminated << '\0'
```

<a id="sym-307557"></a>

## PlainProps::Upgrade::Test::Record::__anon720465a00a02::__anon720465a01002

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 838 · function

```
PlainProps::Upgrade::Test::Record::__anon720465a00a02::__anon720465a01002(FIns In, FOuts Out, FContext Ctx)
```

Лямбда AST · строки 838–845

```
837 Захват лямбды — []
839 Объявляет — TInItems<FInEnum> Sorted = In[0].Enums().Items();
840 Объявляет — TOutItems<FOutEnum> Reversed = Out[0].Enums().New(Sorted.Num(), Ctx);
841 Перебор — for (uint64 Idx = Sorted.Num(); FInEnum Enum : Sorted)
843   Записывает в Reversed[--Idx] значение Enum
```

<a id="sym-307558"></a>

## PlainProps::Upgrade::Test::Record::__anon720465a00a02::__anon720465a01102

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 849 · function

```
PlainProps::Upgrade::Test::Record::__anon720465a00a02::__anon720465a01102(FIns In, FOuts Out, FContext Ctx)
```

Лямбда AST · строки 849–856

```
848 Захват лямбды — []
850 Объявляет — TInItems<FInEnumerator> Enums = In[0].Enumerators(3).Items();
851 Объявляет — TFiller<FOutEnumerator> Cycled = Out[0].Enumerators(3).New(Enums.Num(), Ctx);
852 Перебор — for (FInEnumerator Enum : Enums)
854   Операция — Cycled << (Enum.GetIndex() + 1) % 3
```

<a id="sym-307559"></a>

## PlainProps::Upgrade::Test::Record::__anon720465a00a02::__anon720465a01202

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 859 · function

```
PlainProps::Upgrade::Test::Record::__anon720465a00a02::__anon720465a01202(FIns In, FOuts Out, FContext Ctx)
```

Лямбда AST · строки 859–866

```
858 Захват лямбды — []
860 Объявляет — TInItems<bool> Bools = In[0].Bools().Items();
861 Объявляет — TFiller<bool> Negated = Out[0].Bools().New(Bools.Num(), Ctx);
862 Перебор — for (bool Bool : Bools)
864   Операция — Negated << !Bool
```

<a id="sym-307560"></a>

## PlainProps::Upgrade::Test::TScopedStructUpgradeBinding::TScopedStructUpgradeBinding

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 987 · function

```
PlainProps::Upgrade::Test::TScopedStructUpgradeBinding::TScopedStructUpgradeBinding(FHistory & Hist)
```

AST · строки 987–990

```
987 Инициализирует — : History(Hist)
989 Вызывает Record(static_cast<TChroniclesOf<T>>(FChronicles(/* out */ History, Binding.DeclId)))
```

<a id="sym-307561"></a>

## PlainProps::Upgrade::Test::TScopedStructUpgradeBinding::~TScopedStructUpgradeBinding

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 992 · function

```
PlainProps::Upgrade::Test::TScopedStructUpgradeBinding::~TScopedStructUpgradeBinding()
```

Передаёт управление EraseChroniclesOf с аргументами History, Binding.DeclId. Сам вызов записан как отдельная инструкция.

AST · строки 992–995

```
994 Вызывает EraseChroniclesOf(History, Binding.DeclId)
```

<a id="sym-307562"></a>

## PlainProps::Upgrade::Test::__anon720465a01302

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 1019 · function

```
PlainProps::Upgrade::Test::__anon720465a01302(FBatchSaver& Batch)
```

Лямбда AST · строки 1019–1023

```
1018 Захват лямбды — []
1020 Вызывает Batch.Save(FBasicOld{ .Widen=1, .Rename=2, .Reorder=3, .Drop=4, .Unchanged=5, .FlagA=false, .FlagB=true, .PointX=6.f, .PointY=7.f, .Guid=FGuid(0x01234567, 0x89ABCDEF,0,0xFFFFFFFF)})
```

<a id="sym-307563"></a>

## PlainProps::Upgrade::Test::__anon720465a01402

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 1025 · function

```
PlainProps::Upgrade::Test::__anon720465a01402(FBatchLoader& Batch)
```

Лямбда AST · строки 1025–1029

```
1024 Захват лямбды — []
1026 Вызывает CHECK(Batch.Load<FBasic>(0) == FBasic{ .Widen=1, .Reorder=3, .Renamed=2, .Unchanged=5, .Flags=EFlag::B, .Point={6.f, 7.f}, .GuidAB=0x0123456789ABCDEF, .GuidCD=0xFFFFFFFF})
```

<a id="sym-307564"></a>

## PlainProps::Upgrade::Test::__anon720465a01502

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 1044 · function

```
PlainProps::Upgrade::Test::__anon720465a01502(FBatchSaver& Batch)
```

Лямбда AST · строки 1044–1049

```
1043 Захват лямбды — []
1045 Вызывает Batch.Save(FRangesA{.Leaves = {0,1,2,3}, .String = {'h','i'}, .Points = {{1,5}, {2,6}, {3,7}}, .Series = {{}, {{1,2}, {3,4}, {5,6}}, {}, {{7,8}}, {}}, .Unterminated = {'l','o'}, .Sorted = {EFlat::A, EFlat::B, EFlat::C}, .Enums = {EFlat::A, EFlat::C}, .Bools = {true, false, true} })
```

<a id="sym-307565"></a>

## PlainProps::Upgrade::Test::__anon720465a01602

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 1051 · function

```
PlainProps::Upgrade::Test::__anon720465a01602(FBatchLoader& Batch)
```

Лямбда AST · строки 1051–1057

```
1050 Захват лямбды — []
1052 Объявляет — FRangesB B = Batch.Load<FRangesB>(0);
1053 Вызывает CHECK(B == FRangesB{.Leaves = {EFlag::None, EFlag::A, EFlag::B, EFlag::AB}, .String = {{'h', 'i',}}, .Points = {{1,2,3},{5,6,7}}, .Series = {{1,2}, {3,4}, {5,6}, {7,8}}, .SeriesStarts = {0,0,3,3,4}, .Terminated = {'l','o','\0'}, .Reversed = {EFlat::C, EFlat::B, EFlat::A}, .Cycled = {EFlat::B, EFlat::A}, .Negated = {false, true, false}})
```

<a id="sym-307566"></a>

## PlainProps::Upgrade::Test::__anon720465a01702

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 1075 · function

```
PlainProps::Upgrade::Test::__anon720465a01702(FBatchWriter& Batch)
```

Лямбда AST · строки 1075–1094

```
1074 Захват лямбды — []
1076 Объявляет — const FStructDeclaration& InputDecl = Batch.OldTypes.Declare("Test", "Input", {"A","B","X"}, {SpecF64, SpecF32, SpecF32}, EMemberPresence::AllowSparse);
1077 Объявляет — const FStructDeclaration& MismatchDecl = Batch.OldTypes.Declare("Test", "Mismatch", {"UnusedOld", "Unknown", "Mistyped", "Ok", "Inputs"}, {SpecS32, SpecS32, SpecS32, SpecS32, FMemberSpec(InputDecl.Id)}, EMemberPresence::AllowSparse);
1081 Объявляет — FMemberBuilder Members;
1082 Вызывает Members.Add(MismatchDecl.MemberNames[1], 123)
1083 Вызывает Members.Add(MismatchDecl.MemberNames[2], 456)
1084 Вызывает Members.Add(MismatchDecl.MemberNames[3], 789)
1086 Объявляет — FMemberBuilder Inputs;
1087 Вызывает Inputs.Add(GIds.IndexMemberLiteral("A"), 1.0)
1088 Вызывает Inputs.Add(GIds.IndexMemberLiteral("B"), 2.0f)
1089 Вызывает Inputs.Add(GIds.IndexMemberLiteral("X"), 3.0f)
1091 Вызывает Members.AddStruct(MismatchDecl.MemberNames[4], InputDecl.Id, Batch.Build(Inputs, InputDecl))
1093 Вызывает Batch.Save(MismatchDecl.Id, Batch.Build(Members, MismatchDecl))
```

<a id="sym-307567"></a>

## PlainProps::Upgrade::Test::__anon720465a01802

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 1096 · function

```
PlainProps::Upgrade::Test::__anon720465a01802(FTestUpgrades Upgrades)
```

Лямбда AST · строки 1096–1132

```
1095 Захват лямбды — []
1098 Объявляет — const FStructDeclaration& InputDecl = Upgrades.NewTypes.Declare("Test", "Input", {"A","B","C"}, {SpecF32, SpecF32, SpecF32}, EMemberPresence::AllowSparse);
1099 Объявляет — const FStructDeclaration& MismatchDecl = Upgrades.NewTypes.Declare("Test", "Mismatch", {"Duplicate", "Mistyped", "Ok", "Inputs"}, {SpecS32, SpecS64, SpecS32, FMemberSpec(InputDecl.Id)}, EMemberPresence::AllowSparse);
1103 Объявляет — FChronicles MismatchChronicles(Upgrades.History, MismatchDecl.Id);
1104 Объявляет — IOps& MismatchOps = *MismatchChronicles.CreateVersion({"Test", "Mismatch"}, 0);
1107 Вызывает MismatchOps.Add({"Ok"_S32}, {"Ok"_S32, "Duplicate"_S32}, [](FIns In, FOuts Out, FContext Ctx) { Out[0].S32() = In[0].S32(); Out[1].S32() = 111; })
1113 Вызывает MismatchOps.Add({"Ok"_S32}, {"Ok"_S32, "Duplicate"_S32}, [](FIns In, FOuts Out, FContext Ctx) { Out[0].S32() = In[0].S32(); Out[1].S32() = 222; })
1119 Объявляет — FStructId InputId = MismatchOps.NameStruct({"Test", "Input"});
1120 Объявляет — FStructMemberNames ABC = MismatchOps.NameMembers(InputId, {"A"_F32, "B"_F32, "C"_F32});
1121 Вызывает MismatchOps.Add({"Inputs"_Struct(ABC)}, {}, [](FIns In, FOuts Out, FContext) { CHECK(false); // Shouldn't execute op with mismatching inputs })
1126 Вызывает MismatchChronicles.CommitVersion(&MismatchOps)
1129 Объявляет — FChronicles InputChronicles(Upgrades.History, InputDecl.Id);
1130 Объявляет — IOps& InputOps = *InputChronicles.CreateVersion({"Test", "Input"}, 0);
1131 Вызывает InputChronicles.CommitVersion(&InputOps)
```

<a id="sym-307568"></a>

## PlainProps::Upgrade::Test::__anon720465a01802::__anon720465a01902

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 1108 · function

```
PlainProps::Upgrade::Test::__anon720465a01802::__anon720465a01902(FIns In, FOuts Out, FContext Ctx)
```

Лямбда AST · строки 1108–1111

```
1107 Захват лямбды — []
1109 Записывает в Out[0].S32() значение In[0].S32()
1110 Записывает в Out[1].S32() значение 111
```

<a id="sym-307569"></a>

## PlainProps::Upgrade::Test::__anon720465a01802::__anon720465a01a02

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 1114 · function

```
PlainProps::Upgrade::Test::__anon720465a01802::__anon720465a01a02(FIns In, FOuts Out, FContext Ctx)
```

Лямбда AST · строки 1114–1117

```
1113 Захват лямбды — []
1115 Записывает в Out[0].S32() значение In[0].S32()
1116 Записывает в Out[1].S32() значение 222
```

<a id="sym-307570"></a>

## PlainProps::Upgrade::Test::__anon720465a01802::__anon720465a01b02

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 1122 · function

```
PlainProps::Upgrade::Test::__anon720465a01802::__anon720465a01b02(FIns In, FOuts Out, FContext)
```

Лямбда AST · строки 1122–1124

```
1121 Захват лямбды — []
1123 Вызывает CHECK(false)
```

<a id="sym-307571"></a>

## PlainProps::Upgrade::Test::__anon720465a01c02

Plugins/Experimental/PlainProps/Source/Tests/PlainPropsUpgradeTests.cpp, строка 1134 · function

```
PlainProps::Upgrade::Test::__anon720465a01c02(FUpgradedBatch Batch)
```

Лямбда AST · строки 1134–1185

```
1133 Захват лямбды — []
1135 Вызывает CHECK(Batch.Roots.Num() == 1)
1136 Вызывает CHECK(Batch.Roots[0].Fixed == nullptr)
1137 Вызывает CHECK(Batch.Roots[0].Loose.Num() == 6)
1139 Объявляет — FDeclId MismatchId = Batch.Roots[0].Type;
1140 Объявляет — TConstArrayView<FLooseMember> Members = Batch.Roots[0].Loose;
1150 Вызывает CHECK(Batch.ResolveName(MismatchId, Members[0]) == "Ok")
1151 Вызывает CHECK(Batch.ResolveName(MismatchId, Members[1]) == "Duplicate")
1152 Вызывает CHECK(Batch.ResolveName(MismatchId, Members[2]) == "Unknown")
1153 Вызывает CHECK(Batch.ResolveName(MismatchId, Members[3]) == "Mistyped")
1154 Вызывает CHECK(Batch.ResolveName(MismatchId, Members[4]) == "Duplicate")
1155 Вызывает CHECK(Batch.ResolveName(MismatchId, Members[5]) == "Inputs")
1158 Вызывает CHECK(Members[0].GetValue().Meta.Mismatch == EMismatch::No)
1159 Вызывает CHECK(Members[0].GetValue().Data.Arithmetic == 789)
1160 Вызывает CHECK(Members[1].GetValue().Meta.Mismatch == EMismatch::Duplicate)
1161 Вызывает CHECK(Members[1].GetValue().Data.Arithmetic == 222)
1162 Вызывает CHECK(Members[2].GetValue().Meta.Mismatch == EMismatch::Surplus)
1163 Вызывает CHECK(Members[2].GetValue().Data.Arithmetic == 123)
1164 Вызывает CHECK(Members[3].GetValue().Meta.Mismatch == EMismatch::Type)
1165 Вызывает CHECK(Members[3].GetValue().Data.Arithmetic == 456)
1166 Вызывает CHECK(Members[4].GetValue().Meta.Mismatch == EMismatch::Duplicate)
1167 Вызывает CHECK(Members[4].GetValue().Data.Arithmetic == 111)
1168 Вызывает CHECK(Members[5].GetValue().Meta.Mismatch == EMismatch::Inputs)
1170 Объявляет — FLooseMember Inputs = Members[5];
1171 Вызывает CHECK(Inputs.GetType().IsStruct())
1173 Объявляет — FDeclId InputId = Inputs.GetType().InnermostId.Get().AsStructDeclId();
1174 Объявляет — TConstArrayView<FLooseMember> Inners(Inputs.GetValue().Data.Struct.Loose, Inputs.GetValue().Meta.Num);
1175 Вызывает CHECK(Inners.Num() == 4)
1176 Вызывает CHECK(Batch.ResolveName(InputId, Inners[0]) == "B")
1177 Вызывает CHECK(Batch.ResolveName(InputId, Inners[1]) == "A")
1178 Вызывает CHECK(Batch.ResolveName(InputId, Inners[2]) == "X")
1179 Вызывает CHECK(Batch.ResolveName(InputId, Inners[3]) == "C")
1181 Вызывает CHECK(Inners[0].GetValue().Meta.Mismatch == EMismatch::No)
1182 Вызывает CHECK(Inners[1].GetValue().Meta.Mismatch == EMismatch::Type)
1183 Вызывает CHECK(Inners[2].GetValue().Meta.Mismatch == EMismatch::Surplus)
1184 Вызывает CHECK(Inners[3].GetValue().Meta.Mismatch == EMismatch::Missing)
```

<a id="sym-307572"></a>

## PP_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsAnimationBindings.cpp, строка 18 · prototype

```
FAnimationAttributeIdentifier_Private PP_DEFINE_PRIVATE_MEMBER_PTR(FAnimationAttributeIdentifier,Name,FName)
```

[Одноимённые определения макроса](macros.md#macro-1648)

<a id="sym-307573"></a>

## PP_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsAnimationBindings.cpp, строка 19 · prototype

```
PP_DEFINE_PRIVATE_MEMBER_PTR(FAnimationAttributeIdentifier,BoneName,FName)
```

[Одноимённые определения макроса](macros.md#macro-1648)

<a id="sym-307574"></a>

## PP_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsAnimationBindings.cpp, строка 20 · prototype

```
PP_DEFINE_PRIVATE_MEMBER_PTR(FAnimationAttributeIdentifier,BoneIndex,int32)
```

[Одноимённые определения макроса](macros.md#macro-1648)

<a id="sym-307575"></a>

## PP_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsAnimationBindings.cpp, строка 21 · prototype

```
PP_DEFINE_PRIVATE_MEMBER_PTR(FAnimationAttributeIdentifier,ScriptStruct,TObjectPtr<UScriptStruct>)
```

[Одноимённые определения макроса](macros.md#macro-1648)

<a id="sym-307576"></a>

## PP_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsAnimationBindings.cpp, строка 22 · prototype

```
PP_DEFINE_PRIVATE_MEMBER_PTR(FAnimationAttributeIdentifier,ScriptStructPath,FSoftObjectPath)
```

[Одноимённые определения макроса](macros.md#macro-1648)

<a id="sym-307577"></a>

## PP_DEFINE_PRIVATE_MEMBER_NAMESPACE_BEGIN

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsAnimationBindings.cpp, строка 25 · prototype

```
PP_DEFINE_PRIVATE_MEMBER_NAMESPACE_END () PP_DEFINE_PRIVATE_MEMBER_NAMESPACE_BEGIN(FAttributeCurve_Private)
```

[Одноимённые определения макроса](macros.md#macro-1647)

<a id="sym-307578"></a>

## PP_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsAnimationBindings.cpp, строка 27 · prototype

```
PP_DEFINE_PRIVATE_MEMBER_PTR(FAttributeCurve,Keys,TArray<FAttributeKey>)
```

[Одноимённые определения макроса](macros.md#macro-1648)

<a id="sym-307579"></a>

## PP_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsAnimationBindings.cpp, строка 28 · prototype

```
PP_DEFINE_PRIVATE_MEMBER_PTR(FAttributeCurve,ScriptStructPath,FSoftObjectPath)
```

[Одноимённые определения макроса](macros.md#macro-1648)

<a id="sym-307580"></a>

## PP_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsAnimationBindings.cpp, строка 29 · prototype

```
PP_DEFINE_PRIVATE_MEMBER_PTR(FAttributeCurve,ScriptStruct,TObjectPtr<UScriptStruct>)
```

[Одноимённые определения макроса](macros.md#macro-1648)

<a id="sym-307581"></a>

## PP_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsAnimationBindings.cpp, строка 30 · prototype

```
PP_DEFINE_PRIVATE_MEMBER_PTR(FAttributeCurve,bShouldInterpolate,bool)
```

[Одноимённые определения макроса](macros.md#macro-1648)

<a id="sym-307582"></a>

## PP_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsAnimationBindings.cpp, строка 31 · prototype

```
PP_DEFINE_PRIVATE_MEMBER_PTR(FAttributeCurve,Operator,const UE::Anim::IAttributeBlendOperator *)
```

[Одноимённые определения макроса](macros.md#macro-1648)

<a id="sym-307583"></a>

## PlainProps::UE::Animation::GetAnimationScope

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsAnimationBindings.cpp, строка 37 · function

```
FScopeId PlainProps::UE::Animation::GetAnimationScope()
```

AST · строки 37–40

```
39 Возвращает GUE.Scopes.Engine
```

<a id="sym-307584"></a>

## PlainProps::UE::Animation::FAnimationAttributeIdentifierBinding::FAnimationAttributeIdentifierBinding

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsAnimationBindings.cpp, строка 49 · function

```
PlainProps::UE::Animation::FAnimationAttributeIdentifierBinding::FAnimationAttributeIdentifierBinding(TPropertySpecifier<4> & Spec)
```

AST · строки 49–56

```
50 Инициализирует — : MemberIds{Ids::IndexMember("Name"), Ids::IndexMember("BoneName"), Ids::IndexMember("BoneIndex"), Ids::IndexMember("ScriptStructPath")}
52 Записывает в Spec.Members[0] значение GUE.Structs.Name
53 Записывает в Spec.Members[1] значение GUE.Structs.Name
54 Записывает в Spec.Members[2] значение Specify<int32>()
55 Записывает в Spec.Members[3] значение GUE.Structs.SoftObjectPath
```

<a id="sym-307585"></a>

## PlainProps::UE::Animation::FAnimationAttributeIdentifierBinding::Save

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsAnimationBindings.cpp, строка 58 · function

```
void PlainProps::UE::Animation::FAnimationAttributeIdentifierBinding::Save(FMemberBuilder & Dst,const FAnimationAttributeIdentifier & Src,const FAnimationAttributeIdentifier * Default,const FSaveContext & Ctx) const
```

AST · строки 58–66

```
60 Объявляет — using namespace FAnimationAttributeIdentifier_Private;
62 Вызывает Dst.AddStruct(MemberIds[0], GUE.Structs.Name, SaveStruct(&(Src.*_Name), GUE.Structs.Name, Ctx))
63 Вызывает Dst.AddStruct(MemberIds[1], GUE.Structs.Name, SaveStruct(&(Src.*_BoneName), GUE.Structs.Name, Ctx))
64 Вызывает Dst.Add(MemberIds[2], Src.*_BoneIndex)
65 Вызывает Dst.AddStruct(MemberIds[3], GUE.Structs.SoftObjectPath, SaveStruct(&(Src.*_ScriptStructPath), GUE.Structs.SoftObjectPath, Ctx))
```

<a id="sym-307586"></a>

## PlainProps::UE::Animation::FAnimationAttributeIdentifierBinding::Load

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsAnimationBindings.cpp, строка 68 · function

```
void PlainProps::UE::Animation::FAnimationAttributeIdentifierBinding::Load(FAnimationAttributeIdentifier & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 68–78

```
70 Объявляет — using namespace FAnimationAttributeIdentifier_Private;
72 Объявляет — FMemberLoader It(Src);
73 Вызывает LoadStruct(&(Dst.*_Name), It.GrabStruct())
74 Вызывает LoadStruct(&(Dst.*_BoneName), It.GrabStruct())
75 Записывает в Dst.*_BoneIndex значение It.GrabLeaf().As<int32>()
76 Вызывает LoadStruct(&(Dst.*_ScriptStructPath), It.GrabStruct())
77 Записывает в Dst.*_ScriptStruct значение Cast<UScriptStruct>((Dst.*_ScriptStructPath).ResolveObject())
```

<a id="sym-307587"></a>

## PlainProps::UE::Animation::FAnimationAttributeIdentifierBinding::Diff

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsAnimationBindings.cpp, строка 80 · function

```
bool PlainProps::UE::Animation::FAnimationAttributeIdentifierBinding::Diff(const FAnimationAttributeIdentifier & A,const FAnimationAttributeIdentifier & B,const FBindContext &)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 80–83

```
82 Возвращает A != B
```

<a id="sym-307588"></a>

## PlainProps::UE::Animation::FAttributeCurveBinding::FAttributeCurveBinding

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsAnimationBindings.cpp, строка 94 · function

```
PlainProps::UE::Animation::FAttributeCurveBinding::FAttributeCurveBinding(TPropertySpecifier<3> & Spec)
```

AST · строки 94–101

```
95 Инициализирует — : AttributeKeyId(GUE.DynamicIds.GetStruct(FAttributeKey::StaticStruct())) , MemberIds{Ids::IndexMember("Keys"), Ids::IndexMember("ScriptStructPath"), Ids::IndexMember("DynamicKeys")}
98 Записывает в Spec.Members[0] значение DefaultRangeOf(AttributeKeyId)
99 Записывает в Spec.Members[1] значение GUE.Structs.SoftObjectPath
100 Записывает в Spec.Members[2] значение DefaultRangeOf(SpecDynamicStruct)
```

<a id="sym-307589"></a>

## PlainProps::UE::Animation::FAttributeCurveBinding::SaveKeysStatic

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsAnimationBindings.cpp, строка 103 · function

```
FTypedRange PlainProps::UE::Animation::FAttributeCurveBinding::SaveKeysStatic(FBindId Id,TConstArrayView<FAttributeKey> Keys,const FSaveContext & Ctx)
```

AST · строки 103–111

```
105 Объявляет — FStructRangeSaver Out(Ctx.Scratch, Keys.Num());
106 Перебор — for (const FAttributeKey& Key : Keys)
108   Вызывает Out.AddItem(SaveStruct(&Key, Id, Ctx))
110 Возвращает Out.Finalize(MakeStructRangeSchema(DefaultRangeMax, Id))
```

<a id="sym-307590"></a>

## PlainProps::UE::Animation::FAttributeCurveBinding::SaveKeysDynamic

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsAnimationBindings.cpp, строка 113 · function

```
FTypedRange PlainProps::UE::Animation::FAttributeCurveBinding::SaveKeysDynamic(FBindId Id,TConstArrayView<FAttributeKey> Keys,const FSaveContext & Ctx)
```

AST · строки 113–123

```
115 Объявляет — using namespace FAttributeCurve_Private;
117 Объявляет — FStructRangeSaver Out(Ctx.Scratch, Keys.Num());
118 Перебор — for (const FAttributeKey& Key : Keys)
120   Вызывает Out.AddItem(SaveStruct((Key.*_Value).GetPtr<void>(), Id, Ctx))
122 Возвращает Out.Finalize(MakeStructRangeSchema(DefaultRangeMax, Id))
```

<a id="sym-307591"></a>

## PlainProps::UE::Animation::FAttributeCurveBinding::Save

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsAnimationBindings.cpp, строка 125 · function

```
void PlainProps::UE::Animation::FAttributeCurveBinding::Save(FMemberBuilder & Dst,const FAttributeCurve & Src,const FAttributeCurve * Default,const FSaveContext & Ctx) const
```

AST · строки 125–133

```
127 Объявляет — using namespace FAttributeCurve_Private;
129 Вызывает Dst.AddRange(MemberIds[0], SaveKeysStatic(AttributeKeyId, Src.*_Keys, Ctx))
130 Вызывает Dst.AddStruct(MemberIds[1], GUE.Structs.SoftObjectPath, SaveStruct(&(Src.*_ScriptStructPath), GUE.Structs.SoftObjectPath, Ctx))
131 Объявляет — FBindId DynamicKeyId = GUE.DynamicIds.GetStruct(Src.*_ScriptStruct);
132 Вызывает Dst.AddRange(MemberIds[2], SaveKeysDynamic(DynamicKeyId, Src.*_Keys, Ctx))
```

<a id="sym-307592"></a>

## PlainProps::UE::Animation::FAttributeCurveBinding::LoadKeysStatic

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsAnimationBindings.cpp, строка 135 · function

```
void PlainProps::UE::Animation::FAttributeCurveBinding::LoadKeysStatic(TArray<FAttributeKey> & Dst,FStructRangeLoadView Src)
```

AST · строки 135–143

```
137 Вызывает Dst.SetNum(static_cast<int32>(Src.Num()))
138 Объявляет — FAttributeKey* DstIt = Dst.GetData();
139 Перебор — for (FStructLoadView SrcIt : Src)
141   Вызывает LoadStruct(DstIt++, SrcIt)
```

<a id="sym-307593"></a>

## PlainProps::UE::Animation::FAttributeCurveBinding::LoadKeysDynamic

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsAnimationBindings.cpp, строка 145 · function

```
void PlainProps::UE::Animation::FAttributeCurveBinding::LoadKeysDynamic(UScriptStruct * ScriptStruct,TArray<FAttributeKey> & Dst,FStructRangeLoadView Src)
```

AST · строки 145–157

```
147 Объявляет — using namespace FAttributeCurve_Private;
149 Вызывает check(Dst.Num() == Src.Num())
150 Объявляет — FAttributeKey* DstIt = Dst.GetData();
151 Перебор — for (FStructLoadView SrcIt : Src)
153   Объявляет — FAttributeKey& Item = *DstIt++;
154   Вызывает (Item.*_Value).Allocate(ScriptStruct)
155   Вызывает LoadStruct((Item.*_Value).GetPtr<void>(), SrcIt)
```

<a id="sym-307594"></a>

## PlainProps::UE::Animation::FAttributeCurveBinding::Load

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsAnimationBindings.cpp, строка 159 · function

```
void PlainProps::UE::Animation::FAttributeCurveBinding::Load(FAttributeCurve & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 159–171

```
161 Объявляет — using namespace FAttributeCurve_Private;
163 Объявляет — FMemberLoader It(Src);
164 Вызывает LoadKeysStatic(Dst.*_Keys, It.GrabRange().AsStructs())
165 Вызывает LoadStruct(&(Dst.*_ScriptStructPath), It.GrabStruct())
166 Объявляет — UScriptStruct* ScriptStruct = Cast<UScriptStruct>((Dst.*_ScriptStructPath).ResolveObject());
167 Вызывает LoadKeysDynamic(ScriptStruct, Dst.*_Keys, It.GrabRange().AsStructs())
168 Записывает в Dst.*_ScriptStruct значение ScriptStruct
169 Записывает в Dst.*_Operator значение ::UE::Anim::AttributeTypes::GetTypeOperator(ScriptStruct)
170 Записывает в Dst.*_bShouldInterpolate значение ::UE::Anim::AttributeTypes::CanInterpolateType(ScriptStruct)
```

<a id="sym-307595"></a>

## PlainProps::UE::Animation::FAttributeCurveBinding::Diff

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsAnimationBindings.cpp, строка 173 · function

```
bool PlainProps::UE::Animation::FAttributeCurveBinding::Diff(const FAttributeCurve & A,const FAttributeCurve & B,const FBindContext &)
```

AST · строки 173–211

```
175 Объявляет — using namespace FAttributeCurve_Private;
177 Если (A.*_ScriptStructPath != B.*_ScriptStructPath)
179   Возвращает true
181 Вызывает check(A.*_ScriptStruct == B.*_ScriptStruct)
182 Если (A.*_Operator != B.*_Operator)
184   Возвращает true
186 Если (A.*_bShouldInterpolate != B.*_bShouldInterpolate)
188   Возвращает true
190 Объявляет — const TArray<FAttributeKey>& KeysA = A.*_Keys;
191 Объявляет — const TArray<FAttributeKey>& KeysB = B.*_Keys;
192 Если (KeysA.Num() != KeysB.Num())
194   Возвращает true
196 Объявляет — UScriptStruct* ScriptStruct = A.*_ScriptStruct;
197 Цикл — for (int32 I = 0, Num = KeysA.Num(); I < Num; ++I)
200   Если (!FAttributeKey::StaticStruct()->CompareScriptStruct(&KeysA[I], &KeysB[I], PPF_None))
202     Возвращает true
205   Если (!ScriptStruct->CompareScriptStruct((KeysA[I].*_Value).GetPtr<void>(), (KeysB[I].*_Value).GetPtr<void>(), PPF_None))
207     Возвращает true
210 Возвращает false
```

<a id="sym-307596"></a>

## PlainProps::UE::CustomBindAnimationTypes

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsAnimationBindings.cpp, строка 220 · function

```
void PlainProps::UE::CustomBindAnimationTypes(EBindMode Mode)
```

AST · строки 220–226

```
222 Объявляет — using namespace Animation;
224 Операция — new TScopedDefaultUStructBinding<FAnimationAttributeIdentifier, FAnimationAttributeIdentifierBinding>()
225 Операция — new TScopedDefaultUStructBinding<FAttributeCurve, FAttributeCurveBinding>()
```

<a id="sym-307597"></a>

## PP_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 19 · prototype

```
EdGraphPin_Private PP_DEFINE_PRIVATE_MEMBER_PTR(FEdGraphPinReference,OwningNode,TWeakObjectPtr<UEdGraphNode>)
```

[Одноимённые определения макроса](macros.md#macro-1648)

<a id="sym-307598"></a>

## PP_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 20 · prototype

```
PP_DEFINE_PRIVATE_MEMBER_PTR(FEdGraphPinReference,PinId,FGuid)
```

[Одноимённые определения макроса](macros.md#macro-1648)

<a id="sym-307599"></a>

## PlainProps::UE::Blueprint::GetBlueprintScope

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 33 · function

```
FScopeId PlainProps::UE::Blueprint::GetBlueprintScope()
```

AST · строки 33–36

```
35 Возвращает GUE.Scopes.Engine
```

<a id="sym-307600"></a>

## PlainProps::UE::Blueprint::IndexSchemaEdGraphPin

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 39 · function

```
FDualStructId PlainProps::UE::Blueprint::IndexSchemaEdGraphPin()
```

AST · строки 39–48

```
41 Объявляет — FType Type = { IndexScope<FRuntimeIds, TTypename<UEdGraphPin>>(), FTypenameId(FRuntimeIds::IndexTypename("UEdGraphPin.Schema")) };
46 Объявляет — FStructId Id = FRuntimeIds::IndexStruct(Type);
47 Возвращает FDualStructId(Id)
```

<a id="sym-307601"></a>

## PlainProps::UE::Blueprint::IndexSchemaEdGraphNode

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 51 · function

```
FDualStructId PlainProps::UE::Blueprint::IndexSchemaEdGraphNode()
```

AST · строки 51–56

```
53 Объявляет — FType Type = { GetBlueprintScope(), FTypenameId(FRuntimeIds::IndexTypename("EdGraphNode.Schema")) };
54 Объявляет — FStructId Id = FRuntimeIds::IndexStruct(Type);
55 Возвращает FDualStructId(Id)
```

<a id="sym-307602"></a>

## PlainProps::UE::Blueprint::UEdGraphNodeBinding::UE_CUSTOM_BIND_MEMBERS

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 62 · prototype

```
PlainProps::UE::Blueprint::UEdGraphNodeBinding::UE_CUSTOM_BIND_MEMBERS(UEdGraphNode,Schema,Pins)
```

[Одноимённые определения макроса](macros.md#macro-1911)

<a id="sym-307603"></a>

## PlainProps::UE::Blueprint::UEdGraphNodeBinding::UEdGraphNodeBinding

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 63 · prototype

```
PlainProps::UE::Blueprint::UEdGraphNodeBinding::UEdGraphNodeBinding(TPropertySpecifier<NumMembers> & Spec)
```

Реализация для этой записи пока не установлена.

<a id="sym-307604"></a>

## PlainProps::UE::Blueprint::UEdGraphNodeBinding::Save

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 68 · prototype

```
void PlainProps::UE::Blueprint::UEdGraphNodeBinding::Save(FMemberBuilder & Dst,const UEdGraphNode & Src,const UEdGraphNode * Default,const FSaveContext & Ctx) const
```

[Разбор связанной реализации](symbols-0308.md#sym-307610)

<a id="sym-307605"></a>

## PlainProps::UE::Blueprint::UEdGraphNodeBinding::Load

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 69 · prototype

```
void PlainProps::UE::Blueprint::UEdGraphNodeBinding::Load(UEdGraphNode & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

[Разбор связанной реализации](symbols-0308.md#sym-307611)

<a id="sym-307606"></a>

## PlainProps::UE::Blueprint::UEdGraphNodeBinding::Diff

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 70 · function

```
bool PlainProps::UE::Blueprint::UEdGraphNodeBinding::Diff(const UEdGraphNode & A,const UEdGraphNode & B,const FBindContext &)
```

AST · строки 70–70

```
70 Возвращает &A != &B
```

<a id="sym-307607"></a>

## PlainProps::UE::Blueprint::UEdGraphNodeBinding::SavePinArray

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 72 · prototype

```
FTypedRange PlainProps::UE::Blueprint::UEdGraphNodeBinding::SavePinArray(FBindId Id,TConstArrayView<UEdGraphPin * > Pins,const FSaveContext & Ctx)
```

[Разбор связанной реализации](symbols-0308.md#sym-307612)

<a id="sym-307608"></a>

## PlainProps::UE::Blueprint::UEdGraphNodeBinding::LoadPinArray

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 73 · prototype

```
void PlainProps::UE::Blueprint::UEdGraphNodeBinding::LoadPinArray(UEdGraphNode & Dst,FStructRangeLoadView Src)
```

[Разбор связанной реализации](symbols-0308.md#sym-307613)

<a id="sym-307609"></a>

## PlainProps::UE::Blueprint::UEdGraphNodeBinding::UEdGraphNodeBinding

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 77 · function

```
PlainProps::UE::Blueprint::UEdGraphNodeBinding::UEdGraphNodeBinding(TCustomSpecifier<Ids,NumMembers> & Spec)
```

AST · строки 77–83

```
78 Инициализирует — : SchemaId(IndexSchemaEdGraphNode()) , EdGraphPinId(GetStructDualId<Ids, UEdGraphPin>())
81 Записывает в Spec.Members[M::Schema] значение FDeclId(SchemaId)
82 Записывает в Spec.Members[M::Pins] значение DefaultRangeOf(FDeclId(EdGraphPinId))
```

<a id="sym-307610"></a>

## PlainProps::UE::Blueprint::UEdGraphNodeBinding::Save

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 85 · function

```
void PlainProps::UE::Blueprint::UEdGraphNodeBinding::Save(FMemberBuilder & Dst,const UEdGraphNode & Src,const UEdGraphNode * Default,const FSaveContext & Ctx) const
```

AST · строки 85–94

```
88 Вызывает Dst.AddStruct(MemberIds[M::Schema], FBindId(SchemaId), SaveStruct(&Src, FBindId(SchemaId), Ctx))
89 Если (Src.Pins.Num())
92   Вызывает Dst.AddRange(MemberIds[M::Pins], SavePinArray(FBindId(EdGraphPinId), Src.Pins, Ctx))
```

<a id="sym-307611"></a>

## PlainProps::UE::Blueprint::UEdGraphNodeBinding::Load

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 96 · function

```
void PlainProps::UE::Blueprint::UEdGraphNodeBinding::Load(UEdGraphNode & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 96–104

```
98 Объявляет — FMemberLoader Members(Src);
99 Вызывает LoadStruct(&Dst, Members.GrabStruct())
100 Если (Members.HasMore())
102   Вызывает LoadPinArray(Dst, Members.GrabRange().AsStructs())
```

<a id="sym-307612"></a>

## PlainProps::UE::Blueprint::UEdGraphNodeBinding::SavePinArray

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 106 · function

```
FTypedRange PlainProps::UE::Blueprint::UEdGraphNodeBinding::SavePinArray(FBindId Id,TConstArrayView<UEdGraphPin * > Pins,const FSaveContext & Ctx)
```

AST · строки 106–115

```
108 Объявляет — FStructRangeSaver Out(Ctx.Scratch, Pins.Num());
109 Перебор — for (const UEdGraphPin* Pin : Pins)
111   Вызывает check(Pin)
112   Вызывает Out.AddItem(SaveStruct(Pin, Id, Ctx))
114 Возвращает Out.Finalize(MakeStructRangeSchema(DefaultRangeMax, Id))
```

<a id="sym-307613"></a>

## PlainProps::UE::Blueprint::UEdGraphNodeBinding::LoadPinArray

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 117 · function

```
void PlainProps::UE::Blueprint::UEdGraphNodeBinding::LoadPinArray(UEdGraphNode & Dst,FStructRangeLoadView Src)
```

AST · строки 117–129

```
119 Вызывает check(Dst.Pins.IsEmpty())
120 Перебор — for (FStructLoadView SrcIt : Src)
122   Объявляет — UEdGraphPin* Pin = UEdGraphPin::CreatePin(&Dst);
123   Вызывает LoadStruct(Pin, SrcIt)
124   Вызывает Dst.Pins.Add(Pin)
125   Ветка препроцессора — #if PP_OVERRIDE_OBJECT_LOADING
126     Вызывает UEdGraphPin::ResolveReferencesToPin(Pin, /*bStrictValidation*/ true)
```

<a id="sym-307614"></a>

## PlainProps::UE::Blueprint::UEdGraphPinBinding::UE_CUSTOM_BIND_MEMBERS

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 136 · prototype

```
PlainProps::UE::Blueprint::UEdGraphPinBinding::UE_CUSTOM_BIND_MEMBERS(UEdGraphPin,Schema,ParentPin,ReferencePassThroughConnection,LinkedTo,SubPins,bHidden,bNotConnectable,bDefaultValueIsReadOnly,bDefaultValueIsIgnored,bAdvancedView,bOrphanedPin,bHasSnappedChild,bHasSnappedParent)
```

[Одноимённые определения макроса](macros.md#macro-1911)

<a id="sym-307615"></a>

## PlainProps::UE::Blueprint::UEdGraphPinBinding::UEdGraphPinBinding

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 144 · prototype

```
PlainProps::UE::Blueprint::UEdGraphPinBinding::UEdGraphPinBinding(TCustomSpecifier<Ids,NumMembers> & Spec)
```

[Разбор связанной реализации](symbols-0308.md#sym-307622)

<a id="sym-307616"></a>

## PlainProps::UE::Blueprint::UEdGraphPinBinding::Save

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 149 · prototype

```
void PlainProps::UE::Blueprint::UEdGraphPinBinding::Save(FMemberBuilder & Dst,const UEdGraphPin & Src,const UEdGraphPin * Default,const FSaveContext & Ctx) const
```

[Разбор связанной реализации](symbols-0308.md#sym-307623)

<a id="sym-307617"></a>

## PlainProps::UE::Blueprint::UEdGraphPinBinding::Load

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 150 · prototype

```
void PlainProps::UE::Blueprint::UEdGraphPinBinding::Load(UEdGraphPin & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

[Разбор связанной реализации](symbols-0308.md#sym-307624)

<a id="sym-307618"></a>

## PlainProps::UE::Blueprint::UEdGraphPinBinding::Diff

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 151 · function

```
bool PlainProps::UE::Blueprint::UEdGraphPinBinding::Diff(const UEdGraphPin & A,const UEdGraphPin & B,const FBindContext &)
```

AST · строки 151–151

```
151 Возвращает &A != &B
```

<a id="sym-307619"></a>

## PlainProps::UE::Blueprint::UEdGraphPinBinding::SavePinReferenceArray

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 153 · prototype

```
FTypedRange PlainProps::UE::Blueprint::UEdGraphPinBinding::SavePinReferenceArray(FBindId Id,TConstArrayView<UEdGraphPin * > Pins,const FSaveContext & Ctx)
```

[Разбор связанной реализации](symbols-0308.md#sym-307625)

<a id="sym-307620"></a>

## PlainProps::UE::Blueprint::UEdGraphPinBinding::LoadPinReferenceArray

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 154 · prototype

```
void PlainProps::UE::Blueprint::UEdGraphPinBinding::LoadPinReferenceArray(UEdGraphPin & RequestingPin,TArray<UEdGraphPin * > & Pins,FStructRangeLoadView Src,EPinResolveType ResolveType)
```

[Разбор связанной реализации](symbols-0308.md#sym-307626)

<a id="sym-307621"></a>

## PlainProps::UE::Blueprint::UEdGraphPinBinding::LoadPinReference

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 155 · prototype

```
void PlainProps::UE::Blueprint::UEdGraphPinBinding::LoadPinReference(UEdGraphPin & RequestingPin,UEdGraphPin * & PinRef,FStructLoadView Struct,EPinResolveType ResolveType,int32 ArrayIdx=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0308.md#sym-307627)

<a id="sym-307622"></a>

## PlainProps::UE::Blueprint::UEdGraphPinBinding::UEdGraphPinBinding

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 159 · function

```
PlainProps::UE::Blueprint::UEdGraphPinBinding::UEdGraphPinBinding(TCustomSpecifier<Ids,NumMembers> & Spec)
```

AST · строки 159–178

```
160 Инициализирует — : SchemaId(IndexSchemaEdGraphPin()) , PinReferenceId(GUE.DynamicIds.GetStruct(FEdGraphPinReference::StaticStruct()))
163 Записывает в Spec.Members[M::Schema] значение FDeclId(SchemaId)
164 Записывает в Spec.Members[M::ParentPin] значение FDeclId(PinReferenceId)
165 Записывает в Spec.Members[M::ReferencePassThroughConnection] значение FDeclId(PinReferenceId)
166 Записывает в Spec.Members[M::LinkedTo] значение DefaultRangeOf(FDeclId(PinReferenceId))
167 Записывает в Spec.Members[M::SubPins] значение DefaultRangeOf(FDeclId(PinReferenceId))
168 Ветка препроцессора — #if WITH_EDITORONLY_DATA
169   Записывает в Spec.Members[M::bHidden] значение Specify<bool>()
170   Записывает в Spec.Members[M::bNotConnectable] значение Specify<bool>()
171   Записывает в Spec.Members[M::bDefaultValueIsReadOnly] значение Specify<bool>()
172   Записывает в Spec.Members[M::bDefaultValueIsIgnored] значение Specify<bool>()
173   Записывает в Spec.Members[M::bAdvancedView] значение Specify<bool>()
174   Записывает в Spec.Members[M::bOrphanedPin] значение Specify<bool>()
175   Записывает в Spec.Members[M::bHasSnappedChild] значение Specify<bool>()
176   Записывает в Spec.Members[M::bHasSnappedParent] значение Specify<bool>()
```

<a id="sym-307623"></a>

## PlainProps::UE::Blueprint::UEdGraphPinBinding::Save

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 180 · function

```
void PlainProps::UE::Blueprint::UEdGraphPinBinding::Save(FMemberBuilder & Dst,const UEdGraphPin & Src,const UEdGraphPin * Default,const FSaveContext & Ctx) const
```

AST · строки 180–215

```
182 Ветка препроцессора — #if PP_OVERRIDE_OBJECT_LOADING
183   Вызывает Dst.AddStruct(MemberIds[M::Schema], FBindId(SchemaId), SaveStruct(&Src, FBindId(SchemaId), Ctx))
184   Если (Src.ParentPin)
186     Объявляет — FEdGraphPinReference PinRef(Src.ParentPin);
187     Вызывает Dst.AddStruct(MemberIds[M::ParentPin], FBindId(PinReferenceId), SaveStruct(&PinRef, FBindId(PinReferenceId), Ctx))
189   Если (Src.ReferencePassThroughConnection)
191     Объявляет — FEdGraphPinReference PinRef(Src.ReferencePassThroughConnection);
192     Вызывает Dst.AddStruct(MemberIds[M::ReferencePassThroughConnection], FBindId(PinReferenceId), SaveStruct(&PinRef, FBindId(PinReferenceId), Ctx))
194   Если (Src.LinkedTo.Num())
197     Вызывает Dst.AddRange(MemberIds[M::LinkedTo], SavePinReferenceArray(FBindId(PinReferenceId), Src.LinkedTo, Ctx))
199   Если (Src.SubPins.Num())
202     Вызывает Dst.AddRange(MemberIds[M::SubPins], SavePinReferenceArray(FBindId(PinReferenceId), Src.SubPins, Ctx))
204   Ветка препроцессора — #if WITH_EDITORONLY_DATA
205     Вызывает Dst.Add(MemberIds[M::bHidden], (bool)Src.bHidden)
206     Вызывает Dst.Add(MemberIds[M::bNotConnectable], (bool)Src.bNotConnectable)
207     Вызывает Dst.Add(MemberIds[M::bDefaultValueIsReadOnly], (bool)Src.bDefaultValueIsReadOnly)
208     Вызывает Dst.Add(MemberIds[M::bDefaultValueIsIgnored], (bool)Src.bDefaultValueIsIgnored)
209     Вызывает Dst.Add(MemberIds[M::bAdvancedView], (bool)Src.bAdvancedView)
210     Вызывает Dst.Add(MemberIds[M::bOrphanedPin], (bool)Src.bOrphanedPin)
211     Вызывает Dst.Add(MemberIds[M::bHasSnappedChild], Src.HasSnappedChild())
212     Вызывает Dst.Add(MemberIds[M::bHasSnappedParent], Src.HasSnappedParent())
```

<a id="sym-307624"></a>

## PlainProps::UE::Blueprint::UEdGraphPinBinding::Load

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 217 · function

```
void PlainProps::UE::Blueprint::UEdGraphPinBinding::Load(UEdGraphPin & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 217–249

```
219 Ветка препроцессора — #if PP_OVERRIDE_OBJECT_LOADING
220   Объявляет — FMemberLoader Members(Src);
221   Вызывает LoadStruct(&Dst, Members.GrabStruct())
222   Если (Members.HasMore() && Members.PeekName() == MemberIds[M::ParentPin])
224     Вызывает LoadPinReference(Dst, Dst.ParentPin, Members.GrabStruct(), EPinResolveType::ParentPin)
226   Если (Members.HasMore() && Members.PeekName() == MemberIds[M::ReferencePassThroughConnection])
228     Вызывает LoadPinReference(Dst, Dst.ReferencePassThroughConnection, Members.GrabStruct(), EPinResolveType::ReferencePassThroughConnection)
230   Если (Members.HasMore() && Members.PeekName() == MemberIds[M::LinkedTo])
232     Вызывает LoadPinReferenceArray(Dst, Dst.LinkedTo, Members.GrabRange().AsStructs(), EPinResolveType::LinkedTo)
234   Если (Members.HasMore() && Members.PeekName() == MemberIds[M::SubPins])
236     Вызывает LoadPinReferenceArray(Dst, Dst.SubPins, Members.GrabRange().AsStructs(), EPinResolveType::SubPins)
238   Ветка препроцессора — #if WITH_EDITORONLY_DATA
239     Записывает в Dst.bHidden значение Members.GrabLeaf().AsBool()
240     Записывает в Dst.bNotConnectable значение Members.GrabLeaf().AsBool()
241     Записывает в Dst.bDefaultValueIsReadOnly значение Members.GrabLeaf().AsBool()
242     Записывает в Dst.bDefaultValueIsIgnored значение Members.GrabLeaf().AsBool()
243     Записывает в Dst.bAdvancedView значение Members.GrabLeaf().AsBool()
244     Записывает в Dst.bOrphanedPin значение Members.GrabLeaf().AsBool()
245     Вызывает Dst.SetHasSnappedChild(Members.GrabLeaf().AsBool())
246     Вызывает Dst.SetHasSnappedParent(Members.GrabLeaf().AsBool())
```

<a id="sym-307625"></a>

## PlainProps::UE::Blueprint::UEdGraphPinBinding::SavePinReferenceArray

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 251 · function

```
FTypedRange PlainProps::UE::Blueprint::UEdGraphPinBinding::SavePinReferenceArray(FBindId Id,TConstArrayView<UEdGraphPin * > Pins,const FSaveContext & Ctx)
```

AST · строки 251–260

```
253 Объявляет — FStructRangeSaver Out(Ctx.Scratch, Pins.Num());
254 Перебор — for (const UEdGraphPin* Pin : Pins)
256   Объявляет — FEdGraphPinReference PinRef(Pin);
257   Вызывает Out.AddItem(SaveStruct(&PinRef, Id, Ctx))
259 Возвращает Out.Finalize(MakeStructRangeSchema(DefaultRangeMax, Id))
```

<a id="sym-307626"></a>

## PlainProps::UE::Blueprint::UEdGraphPinBinding::LoadPinReferenceArray

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 262 · function

```
void PlainProps::UE::Blueprint::UEdGraphPinBinding::LoadPinReferenceArray(UEdGraphPin & RequestingPin,TArray<UEdGraphPin * > & Pins,FStructRangeLoadView Src,EPinResolveType ResolveType)
```

AST · строки 262–273

```
264 Вызывает check(Src.Num())
265 Вызывает check(Pins.IsEmpty())
266 Вызывает Pins.SetNum(Src.Num())
267 Объявляет — int32 ArrayIdx = 0;
268 Перебор — for (FStructLoadView SrcIt : Src)
270   Вызывает LoadPinReference(RequestingPin, Pins[ArrayIdx], SrcIt, ResolveType, ArrayIdx)
271   Операция — ++ArrayIdx
```

<a id="sym-307627"></a>

## PlainProps::UE::Blueprint::UEdGraphPinBinding::LoadPinReference

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 275 · function

```
void PlainProps::UE::Blueprint::UEdGraphPinBinding::LoadPinReference(UEdGraphPin & RequestingPin,UEdGraphPin * & PinRef,FStructLoadView Struct,EPinResolveType ResolveType,int32 ArrayIdx)
```

AST · строки 275–292

```
277 Объявляет — using namespace EdGraphPin_Private;
279 Объявляет — FEdGraphPinReference Temp;
280 Вызывает LoadStruct(&Temp, Struct)
281 Если (UEdGraphPin* Pin = Temp.Get())
283   Записывает в PinRef значение Pin
285 Иначе
287   Вызывает checkf(!PinRef, TEXT("Interesting. The Pin already has a value when the loaded ref resolve is deferred."))
288   Ветка препроцессора — #if PP_OVERRIDE_OBJECT_LOADING
289     Вызывает UEdGraphPin::AddUnresolvedPin(RequestingPin, Temp.*_OwningNode, Temp.*_PinId, ResolveType, ArrayIdx)
```

<a id="sym-307628"></a>

## PlainProps::UE::Blueprint::UK2Node_EditablePinBaseBinding::UE_CUSTOM_BIND_MEMBERS

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 300 · prototype

```
PlainProps::UE::Blueprint::UK2Node_EditablePinBaseBinding::UE_CUSTOM_BIND_MEMBERS(UK2Node_EditablePinBase,bIsEditable,UserDefinedPins)
```

[Одноимённые определения макроса](macros.md#macro-1911)

<a id="sym-307629"></a>

## PlainProps::UE::Blueprint::UK2Node_EditablePinBaseBinding::UK2Node_EditablePinBaseBinding

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 301 · prototype

```
PlainProps::UE::Blueprint::UK2Node_EditablePinBaseBinding::UK2Node_EditablePinBaseBinding(TCustomSpecifier<Ids,NumMembers> & Spec)
```

[Разбор связанной реализации](symbols-0308.md#sym-307633)

<a id="sym-307630"></a>

## PlainProps::UE::Blueprint::UK2Node_EditablePinBaseBinding::Save

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 306 · prototype

```
void PlainProps::UE::Blueprint::UK2Node_EditablePinBaseBinding::Save(FMemberBuilder & Dst,const UK2Node_EditablePinBase & Src,const UK2Node_EditablePinBase * Default,const FSaveContext & Ctx) const
```

[Разбор связанной реализации](symbols-0308.md#sym-307634)

<a id="sym-307631"></a>

## PlainProps::UE::Blueprint::UK2Node_EditablePinBaseBinding::Load

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 307 · prototype

```
void PlainProps::UE::Blueprint::UK2Node_EditablePinBaseBinding::Load(UK2Node_EditablePinBase & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

[Разбор связанной реализации](symbols-0308.md#sym-307635)

<a id="sym-307632"></a>

## PlainProps::UE::Blueprint::UK2Node_EditablePinBaseBinding::Diff

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 308 · function

```
bool PlainProps::UE::Blueprint::UK2Node_EditablePinBaseBinding::Diff(const UK2Node_EditablePinBase & A,const UK2Node_EditablePinBase & B,const FBindContext &)
```

AST · строки 308–308

```
308 Возвращает &A != &B
```

<a id="sym-307633"></a>

## PlainProps::UE::Blueprint::UK2Node_EditablePinBaseBinding::UK2Node_EditablePinBaseBinding

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 311 · function

```
PlainProps::UE::Blueprint::UK2Node_EditablePinBaseBinding::UK2Node_EditablePinBaseBinding(TCustomSpecifier<Ids,NumMembers> & Spec)
```

AST · строки 311–318

```
312 Инициализирует — : EdGraphNodeId(GUE.DynamicIds.GetStruct(UEdGraphNode::StaticClass())) , UserPinInfoId(GUE.DynamicIds.GetStruct(FUserPinInfo::StaticStruct()))
315 Записывает в Spec.Super значение FDeclId(EdGraphNodeId)
316 Записывает в Spec.Members[M::bIsEditable] значение Specify<bool>()
317 Записывает в Spec.Members[M::UserDefinedPins] значение DefaultRangeOf(FDeclId(UserPinInfoId))
```

<a id="sym-307634"></a>

## PlainProps::UE::Blueprint::UK2Node_EditablePinBaseBinding::Save

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 320 · function

```
void PlainProps::UE::Blueprint::UK2Node_EditablePinBaseBinding::Save(FMemberBuilder & Dst,const UK2Node_EditablePinBase & Src,const UK2Node_EditablePinBase * Default,const FSaveContext & Ctx) const
```

AST · строки 320–334

```
322 Вызывает SaveSuper(Dst, &Src, FBindId(EdGraphNodeId), Ctx)
323 Вызывает Dst.Add(MemberIds[M::bIsEditable], (bool)Src.bIsEditable)
324 Если (Src.UserDefinedPins.Num())
326   Объявляет — FStructRangeSaver Out(Ctx.Scratch, Src.UserDefinedPins.Num());
327   Перебор — for (const TSharedPtr<FUserPinInfo>& PinInfo : Src.UserDefinedPins)
329     Вызывает check(PinInfo.IsValid())
330     Вызывает Out.AddItem(SaveStruct(PinInfo.Get(), FBindId(UserPinInfoId), Ctx))
332   Вызывает Dst.AddRange(MemberIds[M::UserDefinedPins], Out.Finalize(MakeStructRangeSchema(DefaultRangeMax, FBindId(UserPinInfoId))))
```

<a id="sym-307635"></a>

## PlainProps::UE::Blueprint::UK2Node_EditablePinBaseBinding::Load

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 336 · function

```
void PlainProps::UE::Blueprint::UK2Node_EditablePinBaseBinding::Load(UK2Node_EditablePinBase & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 336–350

```
338 Объявляет — FMemberLoader Members(Src);
339 Вызывает TryLoadSuper(&Dst, Members)
340 Записывает в Dst.bIsEditable значение Members.GrabLeaf().AsBool()
341 Если (Members.HasMore())
343   Перебор — for (FStructLoadView SrcIt : Members.GrabRange().AsStructs())
345     Объявляет — TSharedPtr<FUserPinInfo> PinInfo = MakeShared<FUserPinInfo>();
346     Вызывает LoadStruct(PinInfo.Get(), SrcIt)
347     Вызывает Dst.UserDefinedPins.Add(PinInfo)
```

<a id="sym-307636"></a>

## PlainProps::UE::CustomBindBlueprintTypes

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 360 · function

```
void PlainProps::UE::CustomBindBlueprintTypes(EBindMode Mode)
```

AST · строки 360–374

```
362 Ветка препроцессора — #if PP_OVERRIDE_OBJECT_LOADING
363   Объявляет — using namespace Blueprint;
365   Операция — new TScopedStructBinding<UEdGraphPin, FDefaultRuntime, void>(IndexSchemaEdGraphPin())
366   Операция — new TScopedStructBinding<UEdGraphPin, FDefaultRuntime, UEdGraphPinBinding>()
368   Вызывает BindStruct(FBindId(IndexSchemaEdGraphNode()), UEdGraphNode::StaticClass())
369   Операция — new TScopedDefaultUClassBinding<UEdGraphNode, UEdGraphNodeBinding>()
370   Ветка препроцессора — #if WITH_EDITOR
371     Операция — new TScopedDefaultUClassBinding<UK2Node_EditablePinBase, UK2Node_EditablePinBaseBinding>()
```

<a id="sym-307637"></a>

## PlainProps::GetOuterScope

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 381 · function

```
FScopeId PlainProps::GetOuterScope()
```

Возвращает результат UE::Blueprint::GetBlueprintScope без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–382

```
382 Возвращает UE::Blueprint::GetBlueprintScope()
```

<a id="sym-307638"></a>

## PlainProps::GetOuterScope

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsBlueprintBindings.cpp, строка 387 · function

```
FScopeId PlainProps::GetOuterScope()
```

Возвращает результат UE::Blueprint::GetBlueprintScope без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–388

```
388 Возвращает UE::Blueprint::GetBlueprintScope()
```

<a id="sym-307639"></a>

## FlushAsyncOperations

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsCommandlets.cpp, строка 70 · function

```
void FlushAsyncOperations(const TCHAR * Context)
```

AST · строки 70–80

```
72 Вызывает UE_LOGFMT(LogPlainPropsEngine, Display, "FlushAsyncOperations : {Context} ...", Context)
74 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(Context)
75 Вызывает FlushAsyncLoading()
76 Вызывает (*GFlushStreamingFunc)()
77 Ветка препроцессора — #if WITH_EDITOR
78   Вызывает FAssetCompilingManager::Get().FinishAllCompilation()
```

<a id="sym-307640"></a>

## GenerateDroppedPackageName

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsCommandlets.cpp, строка 82 · function

```
FName GenerateDroppedPackageName(FName Name,int32 NewNumber=INDEX_NONE)
```

AST · строки 82–96

```
84 Если (NewNumber == INDEX_NONE)
86   Возвращает MakeUniqueObjectName(nullptr, UPackage::StaticClass(), NAME_TrashedPackage)
91 Если (Name.GetNumber())
93   Записывает в Name значение FName(*Name.ToString(), 0)
95 Возвращает FName(Name, NewNumber + 1)
```

<a id="sym-307641"></a>

## DropPackages

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsCommandlets.cpp, строка 99 · function

```
void DropPackages(TArray<UPackage * > && Packages,int32 NewNumber)
```

AST · строки 99–185

```
101 Вызывает FlushAsyncOperations(TEXT("DropPackages"))
103 Объявляет — TArray<UObject*> AllObjects;
104 Объявляет — TArray<UObject*> ObjectsInPackage;
105 Объявляет — TArray<FName> NewNames;
107 Вызывает SortPackagesForReload(Packages)
108 Вызывает NewNames.Reserve(Packages.Num())
109 Вызывает AllObjects.Reserve(10*Packages.Num())
110 Перебор — for (UPackage* Package : Packages)
112   Вызывает GetObjectsWithPackage(Package, ObjectsInPackage, EGetObjectsFlags::IncludeNestedObjects, RF_Transient, EInternalObjectFlags::Garbage)
113   Вызывает AllObjects.Append(ObjectsInPackage)
114   Объявляет — FName NewName = GenerateDroppedPackageName(Package->GetFName(), NewNumber);
115   Вызывает NewNames.Add(NewName)
116   Вызывает UE_LOGFMT(LogPlainPropsEngine, Log, " Dropping package {Package} with {Num} objects => {NewName}", Package->GetFName(), ObjectsInPackage.Num(), NewName)
118   Вызывает ObjectsInPackage.Reset()
121 Вызывает FCoreDelegates::CleanupUnloadingObjects.Broadcast(AllObjects)
123 Ветка препроцессора — #if WITH_EDITOR
124   Перебор — for (UObject* Obj : AllObjects)
128     Объявляет — const FPrimaryAssetId PrimaryAssetId = UAssetManager::Get().GetPrimaryAssetIdForObject(Obj);
129     Если (PrimaryAssetId.IsValid())
131       Вызывает UAssetManager::Get().UnloadPrimaryAsset(PrimaryAssetId)
135     Если (UBlueprint* BP = Cast<UBlueprint>(Obj))
137       Вызывает BP->ClearEditorReferences()
140       Перебор — for (const TWeakObjectPtr<UBlueprint> Dependency : BP->CachedDependencies)
142         Если (UBlueprint* ResolvedDependency = Dependency.Get())
144           Вызывает ResolvedDependency->CachedDependents.Remove(BP)
148       Вызывает BP->CachedDependencies.Reset()
151       Перебор — for (const TWeakObjectPtr<UBlueprint> Dependent : BP->CachedDependents)
153         Если (UBlueprint* ResolvedDependent = Dependent.Get())
155           Вызывает ResolvedDependent->CachedDependencies.Remove(BP)
159       Вызывает BP->CachedDependents.Reset()
161     Иначе
161       Если (UBlueprintGeneratedClass* BPGC = Cast<UBlueprintGeneratedClass>(Obj))
163         Вызывает FKismetEditorUtilities::OnBlueprintGeneratedClassUnloaded.Broadcast(BPGC)
175 Перебор — for (UObject* Obj : AllObjects)
177   Вызывает Obj->SetFlags(RF_NewerVersionExists)
180 Цикл — for (int32 I = 0; I < Packages.Num(); ++I)
182   Вызывает Packages[I]->Rename(*NewNames[I].ToString(), nullptr, REN_DontCreateRedirectors | REN_NonTransactional | REN_DoNotDirty)
183   Вызывает Packages[I]->SetFlags(RF_NewerVersionExists)
```

<a id="sym-307642"></a>

## InitWorlds

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsCommandlets.cpp, строка 189 · function

```
void InitWorlds()
```

AST · строки 189–213

```
191 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(InitWorlds)
194 Объявляет — FWorldInitializationValues IVS;
195 Вызывает IVS.AllowAudioPlayback(false)
196 Вызывает IVS.RequiresHitProxies(false)
197 Вызывает IVS.ShouldSimulatePhysics(false)
198 Вызывает IVS.EnableTraceCollision(true)
199 Вызывает IVS.SetTransactional(false)
200 Вызывает IVS.CreateWorldPartition(true)
201 Вызывает IVS.CreateAISystem(false)
202 Вызывает IVS.CreateNavigation(false)
204 Цикл — for (TObjectIterator<UWorld> It; It; ++It)
206   Если (!It->bIsWorldInitialized)
208     Вызывает UE_LOGFMT(LogPlainPropsEngine, Log, "Init world {World}...", It->GetFName())
209     Вызывает It->InitWorld(IVS)
210     Вызывает It->UpdateWorldComponents(true, true)
```

<a id="sym-307643"></a>

## UTestPlainPropsCommandlet::UTestPlainPropsCommandlet

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsCommandlets.cpp, строка 217 · function

```
UTestPlainPropsCommandlet::UTestPlainPropsCommandlet(const FObjectInitializer & Init)
```

AST · строки 217–219

```
218 Инициализирует — : Super(Init)
219 Пустое тело функции.
```

<a id="sym-307644"></a>

## UTestPlainPropsCommandlet::Main

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsCommandlets.cpp, строка 221 · function

```
int32 UTestPlainPropsCommandlet::Main(const FString & Params)
```

AST · строки 221–366

```
223 Объявляет — using namespace PlainProps;
224 Объявляет — using namespace PlainProps::UE;
226 Объявляет — TArray<UObject*> Objects;
227 Если (int32 LoadIdx = Params.Find("-load="); LoadIdx != INDEX_NONE)
229   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(LoadAssets)
235   Объявляет — const TCHAR* It = &Params[LoadIdx + 6];
236   Объявляет — FStringView AssetString(It, FAsciiSet::FindFirstOrEnd(It, FAsciiSet(" ")) - It);
237   Вызывает UE_LOGFMT(LogPlainPropsEngine, Display, "Loading {AssetString}...", AssetString)
239   Объявляет — const bool bLoadMaps = AssetString == TEXT("maps");
240   Если (bLoadMaps || AssetString == TEXT("all"))
242     Вызывает UE_LOGFMT(LogPlainPropsEngine, Display, "Loading asset registry...")
243     Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName);
244     Вызывает AssetRegistryModule.Get().SearchAllAssets(true)
246     Объявляет — TArray<FAssetData> Assets;
248     Если (bLoadMaps)
251       Вызывает UE_LOGFMT(LogPlainPropsEngine, Display, "Gathering all maps...")
252       Вызывает AssetRegistryModule.Get().GetAssetsByClass(FTopLevelAssetPath("/Script/Engine", "World"), /* out */ Assets, true)
253       Вызывает UE_LOGFMT(LogPlainPropsEngine, Display, "Loading all {Assets} maps...", Assets.Num())
255     Иначе
258       Вызывает UE_LOGFMT(LogPlainPropsEngine, Display, "Gathering all assets...")
259       Вызывает AssetRegistryModule.Get().GetAllAssets(Assets, true)
260       Вызывает UE_LOGFMT(LogPlainPropsEngine, Display, "Loading all {Assets} assets...", Assets.Num())
263     Перебор — for (FAssetData& Map : Assets)
265       Объявляет — FSoftObjectPath AssetPath = Map.GetSoftObjectPath();
266       Вызывает AssetPath.LoadAsync({})
269   Иначе
269     Если (AssetString == TEXT("test"))
271       Вызывает Objects.Append(CreateTestAssets())
273     Иначе
275       Объявляет — int32 CommaIndex;
276       Цикл с условием — while (AssetString.FindChar(',', CommaIndex))
278         Объявляет — FSoftObjectPath AssetPath(AssetString.Left(CommaIndex));
279         Объявляет — UObject* Object = AssetPath.TryLoad();
280         Вызывает checkf(Object, TEXT("Failed to load %s (%s)"), *AssetPath.ToString(), *FString(AssetString.Left(CommaIndex)))
281         Вызывает Objects.Add(Object)
282         Вызывает AssetString.RightChopInline(CommaIndex + 1)
285       Объявляет — FSoftObjectPath AssetPath(AssetString);
286       Объявляет — UObject* Object = AssetPath.TryLoad();
287       Вызывает checkf(Object, TEXT("Failed to load %s (%s)"), *AssetPath.ToString(), *FString(AssetString))
288       Вызывает Objects.Add(Object)
292 Вызывает FlushAsyncOperations(TEXT("InitialFlush"))
294 Вызывает UE_LOGFMT(LogPlainPropsEngine, Display, "Init worlds ...")
295 Вызывает InitWorlds()
297 Объявляет — EBindMode Mode = EBindMode::All;
298 Если (Params.Find("-bind=source") != INDEX_NONE)
300   Записывает в Mode значение EBindMode::Source
302 Иначе
302   Если (Params.Find("-bind=runtime") != INDEX_NONE)
304     Записывает в Mode значение EBindMode::Runtime
307 Объявляет — EBatchType BatchType = EBatchType::Plain;
308 Если (Params.Find("-batch=linker") != INDEX_NONE)
310   Записывает в BatchType значение EBatchType::Linker
313 Вызывает UE_LOGFMT(LogPlainPropsEngine, Display, "Binding types to PlainProps schemas...")
315 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BindAllTypes)
316 Вызывает SchemaBindAllTypes(Mode, BatchType)
317 Вызывает CustomBindEngineTypes(Mode)
318 Вызывает CustomBindAnimationTypes(Mode)
319 Вызывает CustomBindNiagaraTypes(Mode)
320 Вызывает CustomBindBlueprintTypes(Mode)
321 Вызывает CustomBindTestTypes(Mode)
325 Объявляет — ERoundtrip Options = ERoundtrip::PP | ERoundtrip::UPS | ERoundtrip::TPS;
328 Если (BatchType == EBatchType::Linker)
330   Записывает в Options значение (Params.Find("-ups") != INDEX_NONE) ? ERoundtrip::PP | ERoundtrip::UPS : ERoundtrip::PP | ERoundtrip::TPS
336 Если (Params.Find("-pp") != INDEX_NONE)
338   Записывает в Options значение ERoundtrip::PP | ERoundtrip::TextMemory
340 Иначе
340   Если (Params.Find("-text") != INDEX_NONE)
342     Записывает в Options значение ERoundtrip::TextMemory | ERoundtrip::TextStable
345 Если (Params.Find("-json") != INDEX_NONE)
347   Обновляет Options операцией |= с ERoundtrip::JSON
350 Вызывает UE_LOGFMT(LogPlainPropsEngine, Display, "Starting roundtrip test...")
353 Если (BatchType == EBatchType::Linker)
355   Вызывает RoundtripViaLinkerBatch(Objects, Options, LinkerDiffFilter, DropPackages)
357 Иначе
359   Вызывает RoundtripViaPlainBatch(Objects, Options)
362 Вызывает TRACE_CPUPROFILER_EVENT_FLUSH()
363 Вызывает FPlatformMisc::RequestExit(true, TEXT("TestPlainProps"))
364 Вызывает UE_LOGFMT(LogPlainPropsEngine, Display, "Done!")
365 Возвращает 0
```

<a id="sym-307645"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsEngineBindings.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(LogPlainPropsEngine)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-307646"></a>

## UE_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsEngineBindings.cpp, строка 19 · prototype

```
UE_DEFINE_PRIVATE_MEMBER_PTR(FIntPoint,GTexture2DImportedSize,UTexture2D,ImportedSize)
```

[Одноимённые определения макроса](macros.md#macro-1934)

Комментарий исходника

```
Temp hacks for non-intrusive prototype
```

<a id="sym-307647"></a>

## DiffMip

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsEngineBindings.cpp, строка 29 · function

```
bool DiffMip(const FTexture2DMipMap * A,const FTexture2DMipMap * B)
```

AST · строки 29–33

```
31 Вызывает unimplemented()
32 Возвращает false
```

<a id="sym-307648"></a>

## DiffMips

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsEngineBindings.cpp, строка 37 · function

```
bool DiffMips(const TIndirectArray<FTexture2DMipMap> & A,const TIndirectArray<FTexture2DMipMap> & B)
```

AST · строки 37–40

```
39 Возвращает !Algo::Compare(A, B, DiffMip)
```

<a id="sym-307649"></a>

## PlainProps::UE::IndexEnum

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsEngineBindings.cpp, строка 45 · function

```
FEnumId PlainProps::UE::IndexEnum(FScopeId Scope,FAnsiStringView Name)
```

AST · строки 45–45

```
45 Возвращает GUE.Names.IndexEnum({Scope, GUE.Names.MakeTypename(Name)})
```

<a id="sym-307650"></a>

## PlainProps::UE::IndexStruct

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsEngineBindings.cpp, строка 46 · function

```
FStructId PlainProps::UE::IndexStruct(FScopeId Scope,FAnsiStringView Name)
```

AST · строки 46–46

```
46 Возвращает GUE.Names.IndexStruct({Scope, GUE.Names.MakeTypename(Name)})
```

<a id="sym-307651"></a>

## PlainProps::UE::IndexEngineEnum

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsEngineBindings.cpp, строка 47 · function

```
FEnumId PlainProps::UE::IndexEngineEnum(FAnsiStringView Name)
```

Возвращает результат IndexEnum с аргументами GUE.Scopes.Engine, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает IndexEnum(GUE.Scopes.Engine, Name)
```

<a id="sym-307652"></a>

## PlainProps::UE::IndexEngineStruct

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsEngineBindings.cpp, строка 48 · function

```
FStructId PlainProps::UE::IndexEngineStruct(FAnsiStringView Name)
```

Возвращает результат IndexStruct с аргументами GUE.Scopes.Engine, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает IndexStruct(GUE.Scopes.Engine, Name)
```

<a id="sym-307653"></a>

## PlainProps::UE::FTexture2DCook::FTexture2DCook

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsEngineBindings.cpp, строка 61 · function

```
PlainProps::UE::FTexture2DCook::FTexture2DCook(TPropertySpecifier<5> & Spec)
```

AST · строки 61–76

```
62 Инициализирует — : TextureAddressId(IndexEngineEnum("TextureAddress")) , IntPointId(IndexStruct(GUE.Scopes.CoreUObject, "IntPoint")) , PlatformTextureDataId(IndexEngineStruct("PlatformTextureData")) , MemberIds{GUE.Names.NameMember("AddressX"), GUE.Names.NameMember("AddressY"), GUE.Names.NameMember("ImportedSize"), GUE.Names.NameMember("CookedFormats"), GUE.Names.NameMember("CookedTextures")}
71 Записывает в Spec.Members[0] значение Specify<TextureAddress>(TextureAddressId)
72 Записывает в Spec.Members[1] значение Specify<TextureAddress>(TextureAddressId)
73 Записывает в Spec.Members[2] значение FMemberSpec(IntPointId)
74 Записывает в Spec.Members[3] значение DefaultRangeOf(Specify<EPixelFormat>(GUE.EnumIds.PixelFormat))
75 Записывает в Spec.Members[4] значение DefaultRangeOf(PlatformTextureDataId)
```

<a id="sym-307654"></a>

## PlainProps::UE::FTexture2DCook::Save

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsEngineBindings.cpp, строка 78 · function

```
void PlainProps::UE::FTexture2DCook::Save(FMemberBuilder & Dst,const UTexture2D & Src,const UTexture2D * Default,const FSaveContext & Ctx) const
```

AST · строки 78–93

```
80 Ветка препроцессора — #if WITH_EDITOR // Todo: Encapsulate in a TScopedCookBinding, maybe use requires(WITH_EDTIOR)
81   Объявляет — FTypedRange CookedTextures;
82   Объявляет — FTypedRange CookedFormats = CookTexture(/* out */ CookedTextures, Src, Ctx);
83   Объявляет — FIntPoint ImportedSize = Src.GetImportedSize();
85   Вызывает Dst.AddEnum(MemberIds[0], TextureAddressId, Src.AddressX.GetValue())
86   Вызывает Dst.AddEnum(MemberIds[1], TextureAddressId, Src.AddressY.GetValue())
87   Вызывает Dst.AddStruct(MemberIds[2], IntPointId, SaveStruct(&ImportedSize, IntPointId, Ctx))
88   Вызывает Dst.AddRange(MemberIds[3], CookedFormats)
89   Вызывает Dst.AddRange(MemberIds[4], CookedTextures)
90   Ветка препроцессора — #else
91     Вызывает unimplemented()
```

<a id="sym-307655"></a>

## PlainProps::UE::FTexture2DCook::Load

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsEngineBindings.cpp, строка 95 · function

```
void PlainProps::UE::FTexture2DCook::Load(UTexture2D & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 95–106

```
97 Вызывает check(Method == ECustomLoadMethod::Assign)
98 Объявляет — FMemberLoader It(Src);
100 Записывает в Dst.AddressX значение It.GrabLeaf().As<TextureAddress>()
101 Записывает в Dst.AddressY значение It.GrabLeaf().As<TextureAddress>()
102 Вызывает LoadStruct(&(Dst.*GTexture2DImportedSize), It.GrabStruct())
103 Объявляет — FLeafRangeLoadView CookedFormats = It.GrabRange().AsLeaves();
104 Объявляет — FStructRangeLoadView CookedTextures = It.GrabRange().AsStructs();
105 Вызывает Dst.SetPlatformData(LoadTexture(CookedFormats, CookedTextures))
```

<a id="sym-307656"></a>

## PlainProps::UE::FTexture2DCook::Diff

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsEngineBindings.cpp, строка 108 · function

```
bool PlainProps::UE::FTexture2DCook::Diff(const UTexture2D & A,const UTexture2D & B,const FBindContext & Ctx)
```

AST · строки 108–113

```
110 Вызывает check(WITH_EDITOR)
112 Возвращает A.GetPlatformData() != B.GetPlatformData()
```

<a id="sym-307657"></a>

## PlainProps::UE::FTexture2DCook::Diff

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsEngineBindings.cpp, строка 115 · function

```
bool PlainProps::UE::FTexture2DCook::Diff(const UTexture2D & A,const UTexture2D & B,FDiffContext & Ctx)
```

AST · строки 115–121

```
117 Возвращает A.GetTextureAddressX() != B.GetTextureAddressX() || A.GetTextureAddressY() != B.GetTextureAddressY() || A.GetImportedSize() != B.GetImportedSize() || DiffTexture(*A.GetPlatformData(), *B.GetPlatformData(), Ctx)
```

<a id="sym-307658"></a>

## PlainProps::UE::FTexture2DCook::CookTexture

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsEngineBindings.cpp, строка 123 · function

```
FTypedRange PlainProps::UE::FTexture2DCook::CookTexture(FTypedRange & OutCookedTextures,const UTexture2D & Src,const FSaveContext & Ctx) const
```

AST · строки 123–127

```
125 Вызывает unimplemented()
126 Возвращает {}
```

<a id="sym-307659"></a>

## PlainProps::UE::FTexture2DCook::LoadTexture

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsEngineBindings.cpp, строка 129 · function

```
FTexturePlatformData * PlainProps::UE::FTexture2DCook::LoadTexture(FLeafRangeLoadView CookedFormats,FStructRangeLoadView CookedTextures) const
```

AST · строки 129–133

```
131 Вызывает unimplemented()
132 Возвращает nullptr
```

<a id="sym-307660"></a>

## PlainProps::UE::FTexture2DCook::DiffTexture

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsEngineBindings.cpp, строка 135 · function

```
bool PlainProps::UE::FTexture2DCook::DiffTexture(const FTexturePlatformData & A,const FTexturePlatformData & B,FDiffContext & Ctx)
```

AST · строки 135–139

```
137 Возвращает A.SizeX != B.SizeX || A.SizeY != B.SizeY || A.PackedData != B.PackedData || A.PixelFormat != B.PixelFormat || A.OptData != B.OptData || DiffMips(A.Mips, B.Mips) || !!A.VTData != !!B.VTData
```

<a id="sym-307661"></a>

## PlainProps::UE::FGameplayEffectVersionBinding::FGameplayEffectVersionBinding

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsEngineBindings.cpp, строка 152 · function

```
PlainProps::UE::FGameplayEffectVersionBinding::FGameplayEffectVersionBinding(TPropertySpecifier<1> & Spec)
```

AST · строки 152–157

```
153 Инициализирует — : GameplayEffectVersionId(GUE.DynamicIds.GetEnum(StaticEnum<EGameplayEffectVersion>())) , MemberIds{Ids::IndexMember("CurrentVersion")}
156 Записывает в Spec.Members[0] значение Specify<EGameplayEffectVersion>(GameplayEffectVersionId)
```

<a id="sym-307662"></a>

## PlainProps::UE::FGameplayEffectVersionBinding::Save

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsEngineBindings.cpp, строка 159 · function

```
void PlainProps::UE::FGameplayEffectVersionBinding::Save(FMemberBuilder & Dst,const FGameplayEffectVersion & Src,const FGameplayEffectVersion * Default,const FSaveContext & Ctx) const
```

Передаёт управление Dst.AddEnum с аргументами MemberIds[0], GameplayEffectVersionId, Src.CurrentVersion. Сам вызов записан как отдельная инструкция.

AST · строки 159–162

```
161 Вызывает Dst.AddEnum(MemberIds[0], GameplayEffectVersionId, Src.CurrentVersion)
```

<a id="sym-307663"></a>

## PlainProps::UE::FGameplayEffectVersionBinding::Plan

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsEngineBindings.cpp, строка 164 · function

```
void PlainProps::UE::FGameplayEffectVersionBinding::Plan(FMemcpyLoadPlan & Out)
```

AST · строки 164–168

```
166 Вызывает check(sizeof(FGameplayEffectVersion) == sizeof(EGameplayEffectVersion))
167 Записывает в Out.Size значение sizeof(FGameplayEffectVersion)
```

<a id="sym-307664"></a>

## PlainProps::UE::FGameplayEffectVersionBinding::Diff

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsEngineBindings.cpp, строка 170 · function

```
bool PlainProps::UE::FGameplayEffectVersionBinding::Diff(FGameplayEffectVersion A,FGameplayEffectVersion B,const FBindContext &)
```

AST · строки 170–176

```
174 Вызывает check(A.Identical(&B, /*PortFlags*/0) == false)
175 Возвращает A.CurrentVersion != B.CurrentVersion
```

<a id="sym-307665"></a>

## PlainProps::UE::CustomBindEngineTypes

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsEngineBindings.cpp, строка 181 · function

```
void PlainProps::UE::CustomBindEngineTypes(EBindMode Mode)
```

AST · строки 181–192

```
183 Объявляет — DbgVis::FLoadStructPlan _;
183 Вызывает DbgVis::FIdVisualizer{}.KeepDebugInfo(&_)
186 Операция — new TScopedDefaultUStructBinding<FGameplayEffectVersion, FGameplayEffectVersionBinding>()
188 Если (Mode == EBindMode::Runtime)
190   Операция — new TScopedUClassBinding<UTexture2D, FDeltaRuntime, FTexture2DCook>()
```

<a id="sym-307666"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsEngineBindings.h, строка 6 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPlainPropsEngine,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-307667"></a>

## PlainProps::UE::CustomBindEngineTypes

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsEngineBindings.h, строка 12 · prototype

```
void PlainProps::UE::CustomBindEngineTypes(EBindMode Mode)
```

[Разбор связанной реализации](symbols-0308.md#sym-307665)

<a id="sym-307668"></a>

## PlainProps::UE::CustomBindAnimationTypes

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsEngineBindings.h, строка 13 · prototype

```
void PlainProps::UE::CustomBindAnimationTypes(EBindMode Mode)
```

[Разбор связанной реализации](symbols-0308.md#sym-307596)

<a id="sym-307669"></a>

## PlainProps::UE::CustomBindNiagaraTypes

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsEngineBindings.h, строка 14 · prototype

```
void PlainProps::UE::CustomBindNiagaraTypes(EBindMode Mode)
```

[Разбор связанной реализации](symbols-0308.md#sym-307688)

<a id="sym-307670"></a>

## PlainProps::UE::CustomBindBlueprintTypes

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsEngineBindings.h, строка 15 · prototype

```
void PlainProps::UE::CustomBindBlueprintTypes(EBindMode Mode)
```

[Разбор связанной реализации](symbols-0308.md#sym-307636)

<a id="sym-307671"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsEngineModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FPlainPropsEngineModule,PlainPropsEngine)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-307672"></a>

## FPlainPropsEngineModule::StartupModule

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsEngineModule.cpp, строка 8 · function

```
void FPlainPropsEngineModule::StartupModule()
```

AST · строки 8–8

```
8 Пустое тело функции.
```

<a id="sym-307673"></a>

## FPlainPropsEngineModule::ShutdownModule

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsEngineModule.cpp, строка 9 · function

```
void FPlainPropsEngineModule::ShutdownModule()
```

AST · строки 9–9

```
9 Пустое тело функции.
```

<a id="sym-307674"></a>

## PlainProps::UE::BindAllTypes

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsEngineTestUtils.cpp, строка 11 · function

```
void PlainProps::UE::BindAllTypes(EBindMode Mode,EBatchType BatchType)
```

AST · строки 11–18

```
13 Вызывает SchemaBindAllTypes(Mode, BatchType)
14 Вызывает CustomBindEngineTypes(Mode)
15 Вызывает CustomBindAnimationTypes(Mode)
16 Вызывает CustomBindNiagaraTypes(Mode)
17 Вызывает CustomBindTestTypes(Mode)
```

<a id="sym-307675"></a>

## PP_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsNiagaraBindings.cpp, строка 15 · prototype

```
FNiagaraTypeDefinition_Private PP_DEFINE_PRIVATE_MEMBER_PTR(FNiagaraTypeDefinition,Flags,uint8)
```

[Одноимённые определения макроса](macros.md#macro-1648)

<a id="sym-307676"></a>

## PP_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsNiagaraBindings.cpp, строка 16 · prototype

```
PP_DEFINE_PRIVATE_MEMBER_PTR(FNiagaraTypeDefinition,RegisteredTypeDefIndex,int32)
```

[Одноимённые определения макроса](macros.md#macro-1648)

<a id="sym-307677"></a>

## PP_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsNiagaraBindings.cpp, строка 17 · prototype

```
PP_DEFINE_PRIVATE_MEMBER_PTR(FNiagaraTypeDefinition,GeneratePathNameHash,void ())
```

[Одноимённые определения макроса](macros.md#macro-1648)

<a id="sym-307678"></a>

## PP_REFLECT_ENUM

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsNiagaraBindings.cpp, строка 20 · prototype

```
PP_DEFINE_PRIVATE_MEMBER_NAMESPACE_END () PP_REFLECT_ENUM(FNiagaraTypeDefinition,FUnderlyingType,UT_None,UT_Class,UT_Struct,UT_Enum)
```

[Одноимённые определения макроса](macros.md#macro-1649)

<a id="sym-307679"></a>

## PP_REFLECT_ENUM

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsNiagaraBindings.cpp, строка 23 · prototype

```
PP_REFLECT_ENUM(FNiagaraTypeDefinition,FTypeFlags,TF_None,TF_Static)
```

[Одноимённые определения макроса](macros.md#macro-1649)

Комментарий исходника

```
The last two constants in FNiagaraTypeDefinition::FTypeFlags TF_SerializedAsLWC and TF_AllowLWC_DEPRECATED should be unused,
leaving them out will cause a runtime assert if this is not the case.
```

<a id="sym-307680"></a>

## PlainProps::UE::Niagara::FNiagaraTypeDefinitionBinding::FNiagaraTypeDefinitionBinding

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsNiagaraBindings.cpp, строка 43 · function

```
PlainProps::UE::Niagara::FNiagaraTypeDefinitionBinding::FNiagaraTypeDefinitionBinding(TPropertySpecifier<3> & Spec)
```

AST · строки 43–51

```
44 Инициализирует — : UnderlyingTypeId(GetEnumId<Ids, FUnderlyingType>()) , TypeFlagsId(GetEnumId<Ids, FTypeFlags>()) , MemberIds{Ids::IndexMember("ClassStructOrEnum"), Ids::IndexMember("UnderlyingType"), Ids::IndexMember("Flags")}
48 Записывает в Spec.Members[0] значение GUE.Structs.ObjectPtr
49 Записывает в Spec.Members[1] значение Specify<FUnderlyingType>(UnderlyingTypeId)
50 Записывает в Spec.Members[2] значение Specify<FTypeFlags>(TypeFlagsId)
```

<a id="sym-307681"></a>

## PlainProps::UE::Niagara::FNiagaraTypeDefinitionBinding::Save

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsNiagaraBindings.cpp, строка 53 · function

```
void PlainProps::UE::Niagara::FNiagaraTypeDefinitionBinding::Save(FMemberBuilder & Dst,const FNiagaraTypeDefinition & Src,const FNiagaraTypeDefinition * Default,const FSaveContext & Ctx) const
```

AST · строки 53–64

```
55 Объявляет — using namespace FNiagaraTypeDefinition_Private;
57 Объявляет — FBuiltStruct* ClassStructOrEnum = SaveStruct(&Src.ClassStructOrEnum, GUE.Structs.ObjectPtr, Ctx);
58 Объявляет — FUnderlyingType UnderlyingType = static_cast<FUnderlyingType>(Src.UnderlyingType);
59 Объявляет — FTypeFlags Flags = static_cast<FTypeFlags>(Src.GetFlags());
61 Вызывает Dst.AddStruct(MemberIds[0], GUE.Structs.ObjectPtr, ClassStructOrEnum)
62 Вызывает Dst.AddEnum(MemberIds[1], UnderlyingTypeId, UnderlyingType)
63 Вызывает Dst.AddEnum(MemberIds[2], TypeFlagsId, Flags)
```

<a id="sym-307682"></a>

## PlainProps::UE::Niagara::FNiagaraTypeDefinitionBinding::Load

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsNiagaraBindings.cpp, строка 66 · function

```
void PlainProps::UE::Niagara::FNiagaraTypeDefinitionBinding::Load(FNiagaraTypeDefinition & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 66–76

```
68 Объявляет — using namespace FNiagaraTypeDefinition_Private;
70 Объявляет — FMemberLoader It(Src);
71 Записывает в Dst.*_RegisteredTypeDefIndex значение INDEX_NONE
72 Вызывает LoadStruct(&Dst.ClassStructOrEnum, It.GrabStruct())
73 Записывает в Dst.UnderlyingType значение It.GrabLeaf().AsUnderlyingValue<uint16>()
74 Записывает в Dst.*_Flags значение It.GrabLeaf().AsUnderlyingValue<uint8>()
75 Вызывает (Dst.*_GeneratePathNameHash)()
```

<a id="sym-307683"></a>

## PlainProps::UE::Niagara::FNiagaraTypeDefinitionBinding::Diff

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsNiagaraBindings.cpp, строка 78 · function

```
bool PlainProps::UE::Niagara::FNiagaraTypeDefinitionBinding::Diff(FNiagaraTypeDefinition A,FNiagaraTypeDefinition B,const FBindContext &)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 78–78

```
78 Возвращает A != B
```

<a id="sym-307684"></a>

## PlainProps::UE::Niagara::FNiagaraTypeDefinitionHandleBinding::FNiagaraTypeDefinitionHandleBinding

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsNiagaraBindings.cpp, строка 89 · function

```
PlainProps::UE::Niagara::FNiagaraTypeDefinitionHandleBinding::FNiagaraTypeDefinitionHandleBinding(TPropertySpecifier<1> & Spec)
```

AST · строки 89–94

```
90 Инициализирует — : NiagaraTypeDefinitionId(GUE.DynamicIds.GetStruct(FNiagaraTypeDefinition::StaticStruct())) , MemberIds{Ids::IndexMember("TypeDef")}
93 Записывает в Spec.Members[0] значение NiagaraTypeDefinitionId
```

<a id="sym-307685"></a>

## PlainProps::UE::Niagara::FNiagaraTypeDefinitionHandleBinding::Save

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsNiagaraBindings.cpp, строка 96 · function

```
void PlainProps::UE::Niagara::FNiagaraTypeDefinitionHandleBinding::Save(FMemberBuilder & Dst,const FNiagaraTypeDefinitionHandle & Src,const FNiagaraTypeDefinitionHandle * Default,const FSaveContext & Ctx) const
```

AST · строки 96–101

```
98 Объявляет — FNiagaraTypeDefinition TypeDef = *Src;
99 Объявляет — FBuiltStruct* BuiltStruct = SaveStruct(&TypeDef, NiagaraTypeDefinitionId, Ctx);
100 Вызывает Dst.AddStruct(MemberIds[0], NiagaraTypeDefinitionId, BuiltStruct)
```

<a id="sym-307686"></a>

## PlainProps::UE::Niagara::FNiagaraTypeDefinitionHandleBinding::Load

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsNiagaraBindings.cpp, строка 103 · function

```
void PlainProps::UE::Niagara::FNiagaraTypeDefinitionHandleBinding::Load(FNiagaraTypeDefinitionHandle & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

AST · строки 103–108

```
105 Объявляет — FNiagaraTypeDefinition TypeDef;
106 Вызывает LoadSoleStruct(&TypeDef, Src)
107 Записывает в Dst значение FNiagaraTypeDefinitionHandle(TypeDef)
```

<a id="sym-307687"></a>

## PlainProps::UE::Niagara::FNiagaraTypeDefinitionHandleBinding::Diff

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsNiagaraBindings.cpp, строка 110 · function

```
bool PlainProps::UE::Niagara::FNiagaraTypeDefinitionHandleBinding::Diff(FNiagaraTypeDefinitionHandle A,FNiagaraTypeDefinitionHandle B,const FBindContext &)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 110–110

```
110 Возвращает A != B
```

<a id="sym-307688"></a>

## PlainProps::UE::CustomBindNiagaraTypes

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsNiagaraBindings.cpp, строка 119 · function

```
void PlainProps::UE::CustomBindNiagaraTypes(EBindMode Mode)
```

AST · строки 119–126

```
122 Операция — new TScopedDefaultEnumDeclaration<FNiagaraTypeDefinition::FUnderlyingType, EEnumMode::Flat>()
123 Операция — new TScopedDefaultEnumDeclaration<FNiagaraTypeDefinition::FTypeFlags, EEnumMode::Flag>()
124 Операция — new TScopedDefaultUStructBinding<FNiagaraTypeDefinition, Niagara::FNiagaraTypeDefinitionBinding>()
125 Операция — new TScopedDefaultUStructBinding<FNiagaraTypeDefinitionHandle, Niagara::FNiagaraTypeDefinitionHandleBinding>()
```

<a id="sym-307689"></a>

## PlainProps::UE::CreateTestAsset

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsTestAssets.cpp, строка 23 · function

```
T * PlainProps::UE::CreateTestAsset(const FString & AssetName,T * Template=nullptr)
```

AST · строки 23–36

```
25 Объявляет — const FString PackageName = TEXT("/Test/") + AssetName;
26 Объявляет — UPackage* Package = CreatePackage(*PackageName);
28 Объявляет — T* Asset = NewObject<T>(Package, T::StaticClass(), *AssetName, RF_Public | RF_Standalone, Template);
29 Вызывает check(Asset)
30 Вызывает FAssetRegistryModule::AssetCreated(Asset)
32 Вызывает Package->ClearPackageFlags(PKG_NewlyCreated)
33 Вызывает Package->SetFlags(RF_Public | RF_WasLoaded)
35 Возвращает Asset
```

<a id="sym-307690"></a>

## PlainProps::UE::CreateTestAssets

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsTestAssets.cpp, строка 38 · function

```
TArray<UObject * > PlainProps::UE::CreateTestAssets()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_TESTS && !defined(PLATFORM_COMPILER_IWYU)
```

AST · строки 38–107

```
40 Объявляет — TArray<UObject*> Assets;
43 Объявляет — UPlainPropsInstancedStructTestAsset* TestAsset = CreateTestAsset<UPlainPropsInstancedStructTestAsset>(TEXT("PlainPropsInstancedStructTestAssetModified"));
45 Объявляет — FPlainPropsInstancedStructTestSchemaA& InstancedStruct = TestAsset->StructA.GetMutable<FPlainPropsInstancedStructTestSchemaA>();
46 Записывает в InstancedStruct.bValue значение true
47 Операция — InstancedStruct.X++
51 Объявляет — FPlainPropsInstancedStructTestSchemaB& InstancedStruct = TestAsset->StructB.GetMutable<FPlainPropsInstancedStructTestSchemaB>();
52 Операция — InstancedStruct.Count++
53 Записывает в InstancedStruct.Label значение FName("Modified")
57 Объявляет — FPlainPropsInstancedStructTestCustomBound& InstancedStruct = TestAsset->StructC.GetMutable<FPlainPropsInstancedStructTestCustomBound>();
58 Записывает в InstancedStruct.bValue значение true
59 Операция — InstancedStruct.Id++
63 Объявляет — FPlainPropsInstancedStructTestSchemaA& InstancedStruct = TestAsset->MixedArray[0].GetMutable<FPlainPropsInstancedStructTestSchemaA>();
64 Обновляет InstancedStruct.X операцией += с 1
65 Обновляет InstancedStruct.Y операцией += с 2
66 Обновляет InstancedStruct.Z операцией += с 3
70 Объявляет — FPlainPropsInstancedStructTestSchemaB& InstancedStruct = TestAsset->MixedArray[1].GetMutable<FPlainPropsInstancedStructTestSchemaB>();
71 Записывает в InstancedStruct значение FPlainPropsInstancedStructTestSchemaB()
73 Записывает в InstancedStruct.Label значение FName("Modified2")
77 Объявляет — FPlainPropsInstancedStructTestCustomBound& InstancedStruct = TestAsset->MixedArray[2].GetMutable<FPlainPropsInstancedStructTestCustomBound>();
78 Записывает в InstancedStruct.bValue значение true
79 Операция — InstancedStruct.Id++
83 Вызывает TestAsset->MixedArray[3].InitializeAs<FPlainPropsInstancedStructTestSchemaB>()
84 Объявляет — FPlainPropsInstancedStructTestSchemaB& InstancedStruct = TestAsset->MixedArray[3].GetMutable<FPlainPropsInstancedStructTestSchemaB>();
85 Записывает в InstancedStruct.Label значение FName("Modified3")
89 Вызывает TestAsset->MixedArray.Add(FInstancedStruct::Make<FPlainPropsInstancedStructTestSchemaA>(FPlainPropsInstancedStructTestSchemaA({ {true}, 20.f, 21.f, 22.f })))
93 Объявляет — FPlainPropsInstancedStructTestSchemaA& InstancedStruct = TestAsset->BaseStruct.GetMutable<FPlainPropsInstancedStructTestSchemaA>();
94 Обновляет InstancedStruct.X операцией += с 2
95 Обновляет InstancedStruct.Y операцией += с 3
96 Обновляет InstancedStruct.Z операцией += с 4
100 Вызывает TestAsset->EmptyStruct.InitializeAs<FPlainPropsInstancedStructTestCustomBound>(FPlainPropsInstancedStructTestCustomBound{ { true }, 12 })
103 Вызывает Assets.Add(TestAsset)
106 Возвращает Assets
```

<a id="sym-307691"></a>

## PlainProps::UE::CreateTestAssets

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsTestAssets.cpp, строка 116 · function

```
TArray<UObject * > PlainProps::UE::CreateTestAssets()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_TESTS && !defined(PLATFORM_COMPILER_IWYU) → #else
```

AST · строки 116–119

```
118 Возвращает {}
```

<a id="sym-307692"></a>

## PlainProps::UE::CreateTestAssets

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsTestAssets.h, строка 12 · prototype

```
TArray<UObject * > PlainProps::UE::CreateTestAssets()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0308.md#sym-307690) · [вариант 2](symbols-0308.md#sym-307691)

<a id="sym-307693"></a>

## PlainProps::UE::PlainPropsTestWithCustomBinding::FCustomBinding::FCustomBinding

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsTestBindings.cpp, строка 30 · function

```
PlainProps::UE::PlainPropsTestWithCustomBinding::FCustomBinding::FCustomBinding(TCustomSpecifier<Ids,MemberCount> & Spec)
```

AST · строки 30–35

```
31 Инициализирует — : MemberIds{Ids::IndexMember("bValue"), Ids::IndexMember("Id")}
33 Записывает в Spec.Members[0] значение Specify<bool>()
34 Записывает в Spec.Members[1] значение Specify<int32>()
```

<a id="sym-307694"></a>

## PlainProps::UE::PlainPropsTestWithCustomBinding::FCustomBinding::Save

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsTestBindings.cpp, строка 37 · function

```
void PlainProps::UE::PlainPropsTestWithCustomBinding::FCustomBinding::Save(FMemberBuilder & Dst,const Type & Src,const Type *,const FSaveContext &) const
```

AST · строки 37–41

```
39 Вызывает Dst.Add(MemberIds[0], Src.bValue)
40 Вызывает Dst.Add(MemberIds[1], Src.Id)
```

<a id="sym-307695"></a>

## PlainProps::UE::PlainPropsTestWithCustomBinding::FCustomBinding::Load

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsTestBindings.cpp, строка 43 · function

```
void PlainProps::UE::PlainPropsTestWithCustomBinding::FCustomBinding::Load(Type & Dst,FStructLoadView Src,ECustomLoadMethod) const
```

AST · строки 43–48

```
45 Объявляет — FMemberLoader Members(Src);
46 Записывает в Dst.bValue значение Members.GrabLeaf().AsBool()
47 Записывает в Dst.Id значение Members.GrabLeaf().AsS32()
```

<a id="sym-307696"></a>

## PlainProps::UE::PlainPropsTestWithCustomBinding::FCustomBinding::Diff

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsTestBindings.cpp, строка 50 · function

```
bool PlainProps::UE::PlainPropsTestWithCustomBinding::FCustomBinding::Diff(const Type & A,const Type & B,const FBindContext &)
```

AST · строки 50–53

```
52 Возвращает !(A == B)
```

<a id="sym-307697"></a>

## PlainProps::UE::CustomBindTestTypes

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsTestBindings.cpp, строка 58 · function

```
void PlainProps::UE::CustomBindTestTypes(EBindMode Mode)
```

AST · строки 58–62

```
61 Операция — new TScopedDefaultUStructBinding<FPlainPropsInstancedStructTestCustomBound, PlainPropsTestWithCustomBinding::FCustomBinding>()
```

<a id="sym-307698"></a>

## PlainProps::UE::CustomBindTestTypes

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsTestBindings.cpp, строка 71 · function

```
void PlainProps::UE::CustomBindTestTypes(EBindMode)
```

AST · строки 71–73

```
72 Пустое тело функции.
```

<a id="sym-307699"></a>

## PlainProps::UE::CustomBindTestTypes

Plugins/Experimental/PlainPropsEngine/Source/Private/PlainPropsTestBindings.h, строка 12 · prototype

```
void PlainProps::UE::CustomBindTestTypes(EBindMode Mode)
```

[Разбор связанной реализации](symbols-0308.md#sym-307697)

<a id="sym-307700"></a>

## UTestPlainPropsCommandlet::Main

Plugins/Experimental/PlainPropsEngine/Source/Public/PlainPropsCommandlets.h, строка 14 · prototype

```
int32 UTestPlainPropsCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-0308.md#sym-307644)

<a id="sym-307701"></a>

## FPlainPropsEngineModule::StartupModule

Plugins/Experimental/PlainPropsEngine/Source/Public/PlainPropsEngineModule.h, строка 9 · prototype

```
void FPlainPropsEngineModule::StartupModule()
```

[Разбор связанной реализации](symbols-0308.md#sym-307672)

<a id="sym-307702"></a>

## FPlainPropsEngineModule::ShutdownModule

Plugins/Experimental/PlainPropsEngine/Source/Public/PlainPropsEngineModule.h, строка 10 · prototype

```
void FPlainPropsEngineModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0308.md#sym-307673)

<a id="sym-307703"></a>

## PlainProps::UE::BindAllTypes

Plugins/Experimental/PlainPropsEngine/Source/Public/PlainPropsEngineTestUtils.h, строка 12 · prototype

```
void PlainProps::UE::BindAllTypes(EBindMode Mode,EBatchType BatchType)
```

[Разбор связанной реализации](symbols-0308.md#sym-307674)

<a id="sym-307704"></a>

## operator ==

Plugins/Experimental/PlainPropsEngine/Source/Public/PlainPropsTestTypes.h, строка 57 · function

```
bool operator ==(const FPlainPropsInstancedStructTestCustomBound & Lhs,const FPlainPropsInstancedStructTestCustomBound & Rhs)
```

AST · строки 57–60

```
59 Возвращает Lhs.Id == Rhs.Id && Lhs.bValue == Rhs.bValue
```

<a id="sym-307705"></a>

## UPlainPropsInstancedStructTestAsset::UPlainPropsInstancedStructTestAsset

Plugins/Experimental/PlainPropsEngine/Source/Public/PlainPropsTestTypes.h, строка 70 · function

```
UPlainPropsInstancedStructTestAsset::UPlainPropsInstancedStructTestAsset()
```

AST · строки 70–84

```
72 Вызывает StructA.InitializeAs<FPlainPropsInstancedStructTestSchemaA>()
73 Вызывает StructB.InitializeAs<FPlainPropsInstancedStructTestSchemaB>()
74 Вызывает StructC.InitializeAs<FPlainPropsInstancedStructTestCustomBound>()
76 Вызывает MixedArray.Add(FInstancedStruct::Make<FPlainPropsInstancedStructTestSchemaA>(FPlainPropsInstancedStructTestSchemaA({{true}, 7.f, 8.f, 9.f})))
77 Вызывает MixedArray.Add(FInstancedStruct::Make<FPlainPropsInstancedStructTestSchemaB>(FPlainPropsInstancedStructTestSchemaB{{false}, 10, FName("Eleven")}))
78 Вызывает MixedArray.Add(FInstancedStruct::Make<FPlainPropsInstancedStructTestCustomBound>(FPlainPropsInstancedStructTestCustomBound{{true}, 12}))
79 Вызывает MixedArray.Add(FInstancedStruct::Make<FPlainPropsInstancedStructTestSchemaA>())
83 Вызывает BaseStruct.InitializeAs<FPlainPropsInstancedStructTestSchemaA>(FPlainPropsInstancedStructTestSchemaA{ { false }, 13.f, 14.f, 15.f })
```

<a id="sym-307706"></a>

## PlainProps::UE::BindStruct

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 201 · prototype

```
void PlainProps::UE::BindStruct(FBindId Id,const UStruct * Struct)
```

[Разбор связанной реализации](symbols-0309.md#sym-308403)

Комментарий исходника

```
Todo: Move back to PlainPropsUObjectBindingsInternal.h,
where it is used to bind dynamic structs as they are being loaded.
It is temporarily exposed here for allowing duplication of a UStruct binding with a different bind id.
```

<a id="sym-307707"></a>

## PlainProps::UE::FPropertyBinding::UE_CUSTOM_BIND_MEMBERS

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 208 · prototype

```
PlainProps::UE::FPropertyBinding::UE_CUSTOM_BIND_MEMBERS(FProperty,NamePrivate,ArrayDim,ElementSize,PropertyFlags,RepIndex,BlueprintReplicationCondition)
```

[Одноимённые определения макроса](macros.md#macro-1911)

<a id="sym-307708"></a>

## PlainProps::UE::FPropertyBinding::FPropertyBinding

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 210 · prototype

```
PlainProps::UE::FPropertyBinding::FPropertyBinding(TPropertySpecifier<NumMembers> & Spec)
```

[Разбор связанной реализации](symbols-0309.md#sym-308474)

<a id="sym-307709"></a>

## PlainProps::UE::FPropertyBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 215 · prototype

```
void PlainProps::UE::FPropertyBinding::Save(FMemberBuilder & Dst,const Type & Src,const Type * Default,const FSaveContext & Ctx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-307710"></a>

## PlainProps::UE::FPropertyBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 216 · prototype

```
void PlainProps::UE::FPropertyBinding::Load(Type & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

Реализация для этой записи пока не установлена.

<a id="sym-307711"></a>

## PlainProps::UE::FPropertyBinding::Diff

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 217 · function

```
bool PlainProps::UE::FPropertyBinding::Diff(const Type & A,const Type & B,const FBindContext & Ctx)
```

AST · строки 217–217

```
217 Возвращает &A != &B
```

<a id="sym-307712"></a>

## PlainProps::UE::FBoolPropertyBinding::UE_CUSTOM_BIND_MEMBERS

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 222 · prototype

```
PlainProps::UE::FBoolPropertyBinding::UE_CUSTOM_BIND_MEMBERS(FBoolProperty,FieldSize,ByteOffset,ByteMask,FieldMask)
```

[Одноимённые определения макроса](macros.md#macro-1911)

<a id="sym-307713"></a>

## PlainProps::UE::FBoolPropertyBinding::FBoolPropertyBinding

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 223 · prototype

```
PlainProps::UE::FBoolPropertyBinding::FBoolPropertyBinding(TPropertySpecifier<NumMembers> & Spec)
```

[Разбор связанной реализации](symbols-0309.md#sym-308477)

<a id="sym-307714"></a>

## PlainProps::UE::FBoolPropertyBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 225 · prototype

```
void PlainProps::UE::FBoolPropertyBinding::Save(FMemberBuilder & Dst,const Type & Src,const Type * Default,const FSaveContext & Ctx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-307715"></a>

## PlainProps::UE::FBoolPropertyBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 226 · prototype

```
void PlainProps::UE::FBoolPropertyBinding::Load(Type & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

Реализация для этой записи пока не установлена.

<a id="sym-307716"></a>

## PlainProps::UE::FBoolPropertyBinding::Diff

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 227 · function

```
bool PlainProps::UE::FBoolPropertyBinding::Diff(const Type & A,const Type & B,const FBindContext & Ctx)
```

AST · строки 227–227

```
227 Возвращает &A != &B
```

<a id="sym-307717"></a>

## PlainProps::UE::FStructPropertyBinding::UE_CUSTOM_BIND_MEMBERS

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 232 · prototype

```
PlainProps::UE::FStructPropertyBinding::UE_CUSTOM_BIND_MEMBERS(FStructProperty,Struct)
```

[Одноимённые определения макроса](macros.md#macro-1911)

<a id="sym-307718"></a>

## PlainProps::UE::FStructPropertyBinding::FStructPropertyBinding

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 233 · prototype

```
PlainProps::UE::FStructPropertyBinding::FStructPropertyBinding(TPropertySpecifier<NumMembers> & Spec)
```

[Разбор связанной реализации](symbols-0309.md#sym-308480)

<a id="sym-307719"></a>

## PlainProps::UE::FStructPropertyBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 235 · prototype

```
void PlainProps::UE::FStructPropertyBinding::Save(FMemberBuilder & Dst,const Type & Src,const Type * Default,const FSaveContext & Ctx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-307720"></a>

## PlainProps::UE::FStructPropertyBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 236 · prototype

```
void PlainProps::UE::FStructPropertyBinding::Load(Type & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

Реализация для этой записи пока не установлена.

<a id="sym-307721"></a>

## PlainProps::UE::FStructPropertyBinding::Diff

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 237 · function

```
bool PlainProps::UE::FStructPropertyBinding::Diff(const Type & A,const Type & B,const FBindContext & Ctx)
```

AST · строки 237–237

```
237 Возвращает &A != &B
```

<a id="sym-307722"></a>

## PlainProps::UE::FClassPropertyBinding::UE_CUSTOM_BIND_MEMBERS

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 242 · prototype

```
PlainProps::UE::FClassPropertyBinding::UE_CUSTOM_BIND_MEMBERS(FClassProperty,MetaClass)
```

[Одноимённые определения макроса](macros.md#macro-1911)

<a id="sym-307723"></a>

## PlainProps::UE::FClassPropertyBinding::FClassPropertyBinding

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 243 · prototype

```
PlainProps::UE::FClassPropertyBinding::FClassPropertyBinding(TPropertySpecifier<NumMembers> & Spec)
```

[Разбор связанной реализации](symbols-0309.md#sym-308483)

<a id="sym-307724"></a>

## PlainProps::UE::FClassPropertyBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 245 · prototype

```
void PlainProps::UE::FClassPropertyBinding::Save(FMemberBuilder & Dst,const Type & Src,const Type * Default,const FSaveContext & Ctx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-307725"></a>

## PlainProps::UE::FClassPropertyBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 246 · prototype

```
void PlainProps::UE::FClassPropertyBinding::Load(Type & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

Реализация для этой записи пока не установлена.

<a id="sym-307726"></a>

## PlainProps::UE::FClassPropertyBinding::Diff

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 247 · function

```
bool PlainProps::UE::FClassPropertyBinding::Diff(const Type & A,const Type & B,const FBindContext & Ctx)
```

AST · строки 247–247

```
247 Возвращает &A != &B
```

<a id="sym-307727"></a>

## PlainProps::UE::FObjectPropertyBaseBinding::UE_CUSTOM_BIND_MEMBERS

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 252 · prototype

```
PlainProps::UE::FObjectPropertyBaseBinding::UE_CUSTOM_BIND_MEMBERS(FObjectPropertyBase,PropertyClass)
```

[Одноимённые определения макроса](macros.md#macro-1911)

<a id="sym-307728"></a>

## PlainProps::UE::FObjectPropertyBaseBinding::FObjectPropertyBaseBinding

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 253 · prototype

```
PlainProps::UE::FObjectPropertyBaseBinding::FObjectPropertyBaseBinding(TPropertySpecifier<NumMembers> & Spec)
```

[Разбор связанной реализации](symbols-0309.md#sym-308486)

<a id="sym-307729"></a>

## PlainProps::UE::FObjectPropertyBaseBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 255 · prototype

```
void PlainProps::UE::FObjectPropertyBaseBinding::Save(FMemberBuilder & Dst,const Type & Src,const Type * Default,const FSaveContext & Ctx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-307730"></a>

## PlainProps::UE::FObjectPropertyBaseBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 256 · prototype

```
void PlainProps::UE::FObjectPropertyBaseBinding::Load(Type & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

Реализация для этой записи пока не установлена.

<a id="sym-307731"></a>

## PlainProps::UE::FObjectPropertyBaseBinding::Diff

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 257 · function

```
bool PlainProps::UE::FObjectPropertyBaseBinding::Diff(const Type & A,const Type & B,const FBindContext & Ctx)
```

AST · строки 257–257

```
257 Возвращает &A != &B
```

<a id="sym-307732"></a>

## PlainProps::UE::FArrayPropertyBinding::UE_CUSTOM_BIND_MEMBERS

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 262 · prototype

```
PlainProps::UE::FArrayPropertyBinding::UE_CUSTOM_BIND_MEMBERS(FArrayProperty,InnerPropertyTypeName,InnerProperty)
```

[Одноимённые определения макроса](macros.md#macro-1911)

<a id="sym-307733"></a>

## PlainProps::UE::FArrayPropertyBinding::FArrayPropertyBinding

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 263 · prototype

```
PlainProps::UE::FArrayPropertyBinding::FArrayPropertyBinding(TPropertySpecifier<NumMembers> & Spec)
```

[Разбор связанной реализации](symbols-0309.md#sym-308489)

<a id="sym-307734"></a>

## PlainProps::UE::FArrayPropertyBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 265 · prototype

```
void PlainProps::UE::FArrayPropertyBinding::Save(FMemberBuilder & Dst,const Type & Src,const Type * Default,const FSaveContext & Ctx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-307735"></a>

## PlainProps::UE::FArrayPropertyBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 266 · prototype

```
void PlainProps::UE::FArrayPropertyBinding::Load(Type & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

Реализация для этой записи пока не установлена.

<a id="sym-307736"></a>

## PlainProps::UE::FArrayPropertyBinding::Diff

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 267 · function

```
bool PlainProps::UE::FArrayPropertyBinding::Diff(const Type & A,const Type & B,const FBindContext & Ctx)
```

AST · строки 267–267

```
267 Возвращает &A != &B
```

<a id="sym-307737"></a>

## PlainProps::UE::FSetPropertyBinding::UE_CUSTOM_BIND_MEMBERS

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 272 · prototype

```
PlainProps::UE::FSetPropertyBinding::UE_CUSTOM_BIND_MEMBERS(FSetProperty,InnerPropertyTypeName,InnerProperty)
```

[Одноимённые определения макроса](macros.md#macro-1911)

<a id="sym-307738"></a>

## PlainProps::UE::FSetPropertyBinding::FSetPropertyBinding

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 273 · prototype

```
PlainProps::UE::FSetPropertyBinding::FSetPropertyBinding(TPropertySpecifier<NumMembers> & Spec)
```

[Разбор связанной реализации](symbols-0309.md#sym-308492)

<a id="sym-307739"></a>

## PlainProps::UE::FSetPropertyBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 275 · prototype

```
void PlainProps::UE::FSetPropertyBinding::Save(FMemberBuilder & Dst,const Type & Src,const Type * Default,const FSaveContext & Ctx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-307740"></a>

## PlainProps::UE::FSetPropertyBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 276 · prototype

```
void PlainProps::UE::FSetPropertyBinding::Load(Type & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

Реализация для этой записи пока не установлена.

<a id="sym-307741"></a>

## PlainProps::UE::FSetPropertyBinding::Diff

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 277 · function

```
bool PlainProps::UE::FSetPropertyBinding::Diff(const Type & A,const Type & B,const FBindContext & Ctx)
```

AST · строки 277–277

```
277 Возвращает &A != &B
```

<a id="sym-307742"></a>

## PlainProps::UE::FMapPropertyBinding::UE_CUSTOM_BIND_MEMBERS

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 282 · prototype

```
PlainProps::UE::FMapPropertyBinding::UE_CUSTOM_BIND_MEMBERS(FMapProperty,KeyPropertyTypeName,KeyProperty,ValuePropertyTypeName,ValueProperty)
```

[Одноимённые определения макроса](macros.md#macro-1911)

<a id="sym-307743"></a>

## PlainProps::UE::FMapPropertyBinding::FMapPropertyBinding

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 283 · prototype

```
PlainProps::UE::FMapPropertyBinding::FMapPropertyBinding(TPropertySpecifier<NumMembers> & Spec)
```

[Разбор связанной реализации](symbols-0309.md#sym-308495)

<a id="sym-307744"></a>

## PlainProps::UE::FMapPropertyBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 285 · prototype

```
void PlainProps::UE::FMapPropertyBinding::Save(FMemberBuilder & Dst,const Type & Src,const Type * Default,const FSaveContext & Ctx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-307745"></a>

## PlainProps::UE::FMapPropertyBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 286 · prototype

```
void PlainProps::UE::FMapPropertyBinding::Load(Type & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

Реализация для этой записи пока не установлена.

<a id="sym-307746"></a>

## PlainProps::UE::FMapPropertyBinding::Diff

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 287 · function

```
bool PlainProps::UE::FMapPropertyBinding::Diff(const Type & A,const Type & B,const FBindContext & Ctx)
```

AST · строки 287–287

```
287 Возвращает &A != &B
```

<a id="sym-307747"></a>

## PlainProps::UE::FOptionalPropertyBinding::UE_CUSTOM_BIND_MEMBERS

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 292 · prototype

```
PlainProps::UE::FOptionalPropertyBinding::UE_CUSTOM_BIND_MEMBERS(FOptionalProperty,ValuePropertyTypeName,ValueProperty)
```

[Одноимённые определения макроса](macros.md#macro-1911)

<a id="sym-307748"></a>

## PlainProps::UE::FOptionalPropertyBinding::FOptionalPropertyBinding

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 293 · prototype

```
PlainProps::UE::FOptionalPropertyBinding::FOptionalPropertyBinding(TPropertySpecifier<NumMembers> & Spec)
```

[Разбор связанной реализации](symbols-0309.md#sym-308498)

<a id="sym-307749"></a>

## PlainProps::UE::FOptionalPropertyBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 295 · prototype

```
void PlainProps::UE::FOptionalPropertyBinding::Save(FMemberBuilder & Dst,const Type & Src,const Type * Default,const FSaveContext & Ctx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-307750"></a>

## PlainProps::UE::FOptionalPropertyBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 296 · prototype

```
void PlainProps::UE::FOptionalPropertyBinding::Load(Type & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

Реализация для этой записи пока не установлена.

<a id="sym-307751"></a>

## PlainProps::UE::FOptionalPropertyBinding::Diff

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 297 · function

```
bool PlainProps::UE::FOptionalPropertyBinding::Diff(const Type & A,const Type & B,const FBindContext & Ctx)
```

AST · строки 297–297

```
297 Возвращает &A != &B
```

<a id="sym-307752"></a>

## PlainProps::UE::FBytePropertyBinding::UE_CUSTOM_BIND_MEMBERS

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 302 · prototype

```
PlainProps::UE::FBytePropertyBinding::UE_CUSTOM_BIND_MEMBERS(FByteProperty,Enum)
```

[Одноимённые определения макроса](macros.md#macro-1911)

<a id="sym-307753"></a>

## PlainProps::UE::FBytePropertyBinding::FBytePropertyBinding

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 303 · prototype

```
PlainProps::UE::FBytePropertyBinding::FBytePropertyBinding(TPropertySpecifier<NumMembers> & Spec)
```

[Разбор связанной реализации](symbols-0309.md#sym-308501)

<a id="sym-307754"></a>

## PlainProps::UE::FBytePropertyBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 305 · prototype

```
void PlainProps::UE::FBytePropertyBinding::Save(FMemberBuilder & Dst,const Type & Src,const Type * Default,const FSaveContext & Ctx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-307755"></a>

## PlainProps::UE::FBytePropertyBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 306 · prototype

```
void PlainProps::UE::FBytePropertyBinding::Load(Type & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

Реализация для этой записи пока не установлена.

<a id="sym-307756"></a>

## PlainProps::UE::FBytePropertyBinding::Diff

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 307 · function

```
bool PlainProps::UE::FBytePropertyBinding::Diff(const Type & A,const Type & B,const FBindContext & Ctx)
```

AST · строки 307–307

```
307 Возвращает &A != &B
```

<a id="sym-307757"></a>

## PlainProps::UE::FEnumPropertyBinding::UE_CUSTOM_BIND_MEMBERS

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 312 · prototype

```
PlainProps::UE::FEnumPropertyBinding::UE_CUSTOM_BIND_MEMBERS(FEnumProperty,UnderlyingPropertyTypeName,UnderlyingProperty,Enum)
```

[Одноимённые определения макроса](macros.md#macro-1911)

<a id="sym-307758"></a>

## PlainProps::UE::FEnumPropertyBinding::FEnumPropertyBinding

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 313 · prototype

```
PlainProps::UE::FEnumPropertyBinding::FEnumPropertyBinding(TPropertySpecifier<NumMembers> & Spec)
```

[Разбор связанной реализации](symbols-0309.md#sym-308504)

<a id="sym-307759"></a>

## PlainProps::UE::FEnumPropertyBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 315 · prototype

```
void PlainProps::UE::FEnumPropertyBinding::Save(FMemberBuilder & Dst,const Type & Src,const Type * Default,const FSaveContext & Ctx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-307760"></a>

## PlainProps::UE::FEnumPropertyBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 316 · prototype

```
void PlainProps::UE::FEnumPropertyBinding::Load(Type & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

Реализация для этой записи пока не установлена.

<a id="sym-307761"></a>

## PlainProps::UE::FEnumPropertyBinding::Diff

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 317 · function

```
bool PlainProps::UE::FEnumPropertyBinding::Diff(const Type & A,const Type & B,const FBindContext & Ctx)
```

AST · строки 317–317

```
317 Возвращает &A != &B
```

<a id="sym-307762"></a>

## PlainProps::UE::UStructBinding::UE_CUSTOM_BIND_MEMBERS

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 325 · prototype

```
PlainProps::UE::UStructBinding::UE_CUSTOM_BIND_MEMBERS(UStruct,SuperStruct,Children,ChildPropertyClasses)
```

[Одноимённые определения макроса](macros.md#macro-1911)

<a id="sym-307763"></a>

## PlainProps::UE::UStructBinding::UStructBinding

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 326 · prototype

```
PlainProps::UE::UStructBinding::UStructBinding(TPropertySpecifier<NumMembers> & Spec)
```

[Разбор связанной реализации](symbols-0309.md#sym-308507)

<a id="sym-307764"></a>

## PlainProps::UE::UStructBinding::SaveChildrenStatic

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 328 · prototype

```
FTypedRange PlainProps::UE::UStructBinding::SaveChildrenStatic(const UField * Children,int32 Num,const FSaveContext & Ctx)
```

[Разбор связанной реализации](symbols-0309.md#sym-308508)

<a id="sym-307765"></a>

## PlainProps::UE::UStructBinding::SaveChildPropertyClassesStatic

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 329 · prototype

```
FTypedRange PlainProps::UE::UStructBinding::SaveChildPropertyClassesStatic(const FField * ChildProperties,int32 Num,const FSaveContext & Ctx)
```

[Разбор связанной реализации](symbols-0309.md#sym-308509)

<a id="sym-307766"></a>

## PlainProps::UE::UStructBinding::LoadChildrenStatic

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 330 · prototype

```
void PlainProps::UE::UStructBinding::LoadChildrenStatic(TObjectPtr<UField> & Children,FStructRangeLoadView Src)
```

[Разбор связанной реализации](symbols-0309.md#sym-308511)

<a id="sym-307767"></a>

## PlainProps::UE::UStructBinding::LoadChildPropertyClassesStatic

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 331 · prototype

```
void PlainProps::UE::UStructBinding::LoadChildPropertyClassesStatic(UStruct & Dst,FStructRangeLoadView Src)
```

[Разбор связанной реализации](symbols-0309.md#sym-308512)

<a id="sym-307768"></a>

## PlainProps::UE::UStructBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 333 · prototype

```
void PlainProps::UE::UStructBinding::Save(FMemberBuilder & Dst,const Type & Src,const Type * Default,const FSaveContext & Ctx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-307769"></a>

## PlainProps::UE::UStructBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 334 · prototype

```
void PlainProps::UE::UStructBinding::Load(Type & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

Реализация для этой записи пока не установлена.

<a id="sym-307770"></a>

## PlainProps::UE::UStructBinding::Diff

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 335 · function

```
bool PlainProps::UE::UStructBinding::Diff(const Type & A,const Type & B,const FBindContext & Ctx)
```

AST · строки 335–335

```
335 Возвращает &A != &B
```

<a id="sym-307771"></a>

## PlainProps::UE::UClassBinding::UE_CUSTOM_BIND_MEMBERS

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 341 · prototype

```
PlainProps::UE::UClassBinding::UE_CUSTOM_BIND_MEMBERS(UClass,ClassFlags,ClassWithin,ClassConfigName,ClassGeneratedBy,Interfaces)
```

[Одноимённые определения макроса](macros.md#macro-1911)

<a id="sym-307772"></a>

## PlainProps::UE::UClassBinding::UClassBinding

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 345 · prototype

```
PlainProps::UE::UClassBinding::UClassBinding(TPropertySpecifier<NumMembers> & Spec)
```

[Разбор связанной реализации](symbols-0309.md#sym-308514)

<a id="sym-307773"></a>

## PlainProps::UE::UClassBinding::SaveInterfacesStatic

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 350 · prototype

```
FTypedRange PlainProps::UE::UClassBinding::SaveInterfacesStatic(FBindId Id,TConstArrayView<FImplementedInterface> Interfaces,const FSaveContext & Ctx)
```

[Разбор связанной реализации](symbols-0309.md#sym-308515)

<a id="sym-307774"></a>

## PlainProps::UE::UClassBinding::LoadInterfacesStatic

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 351 · prototype

```
void PlainProps::UE::UClassBinding::LoadInterfacesStatic(TArray<FImplementedInterface> & Interfaces,FStructRangeLoadView Src)
```

[Разбор связанной реализации](symbols-0309.md#sym-308516)

<a id="sym-307775"></a>

## PlainProps::UE::UClassBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 353 · prototype

```
void PlainProps::UE::UClassBinding::Save(FMemberBuilder & Dst,const Type & Src,const Type * Default,const FSaveContext & Ctx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-307776"></a>

## PlainProps::UE::UClassBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 354 · prototype

```
void PlainProps::UE::UClassBinding::Load(Type & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

Реализация для этой записи пока не установлена.

<a id="sym-307777"></a>

## PlainProps::UE::UClassBinding::Diff

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 355 · function

```
bool PlainProps::UE::UClassBinding::Diff(const Type & A,const Type & B,const FBindContext & Ctx)
```

AST · строки 355–355

```
355 Возвращает &A != &B
```

<a id="sym-307778"></a>

## PlainProps::UE::UFunctionBinding::UE_CUSTOM_BIND_MEMBERS

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 360 · prototype

```
PlainProps::UE::UFunctionBinding::UE_CUSTOM_BIND_MEMBERS(UFunction,FunctionFlags,EventGraphFunction,EventGraphCallOffset)
```

[Одноимённые определения макроса](macros.md#macro-1911)

<a id="sym-307779"></a>

## PlainProps::UE::UFunctionBinding::UFunctionBinding

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 361 · prototype

```
PlainProps::UE::UFunctionBinding::UFunctionBinding(TPropertySpecifier<NumMembers> & Spec)
```

[Разбор связанной реализации](symbols-0309.md#sym-308519)

<a id="sym-307780"></a>

## PlainProps::UE::UFunctionBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 365 · prototype

```
void PlainProps::UE::UFunctionBinding::Save(FMemberBuilder & Dst,const Type & Src,const Type * Default,const FSaveContext & Ctx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-307781"></a>

## PlainProps::UE::UFunctionBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 366 · prototype

```
void PlainProps::UE::UFunctionBinding::Load(Type & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

Реализация для этой записи пока не установлена.

<a id="sym-307782"></a>

## PlainProps::UE::UFunctionBinding::Diff

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 367 · function

```
bool PlainProps::UE::UFunctionBinding::Diff(const Type & A,const Type & B,const FBindContext & Ctx)
```

AST · строки 367–367

```
367 Возвращает &A != &B
```

<a id="sym-307783"></a>

## PlainProps::UE::UScriptStructBinding::UE_CUSTOM_BIND_MEMBERS

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 372 · prototype

```
PlainProps::UE::UScriptStructBinding::UE_CUSTOM_BIND_MEMBERS(UScriptStruct,StructFlags)
```

[Одноимённые определения макроса](macros.md#macro-1911)

<a id="sym-307784"></a>

## PlainProps::UE::UScriptStructBinding::UScriptStructBinding

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 373 · prototype

```
PlainProps::UE::UScriptStructBinding::UScriptStructBinding(TPropertySpecifier<NumMembers> & Spec)
```

[Разбор связанной реализации](symbols-0309.md#sym-308522)

<a id="sym-307785"></a>

## PlainProps::UE::UScriptStructBinding::Save

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 377 · prototype

```
void PlainProps::UE::UScriptStructBinding::Save(FMemberBuilder & Dst,const Type & Src,const Type * Default,const FSaveContext & Ctx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-307786"></a>

## PlainProps::UE::UScriptStructBinding::Load

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 378 · prototype

```
void PlainProps::UE::UScriptStructBinding::Load(Type & Dst,FStructLoadView Src,ECustomLoadMethod Method) const
```

Реализация для этой записи пока не установлена.

<a id="sym-307787"></a>

## PlainProps::UE::UScriptStructBinding::Diff

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 379 · function

```
bool PlainProps::UE::UScriptStructBinding::Diff(const Type & A,const Type & B,const FBindContext & Ctx)
```

AST · строки 379–379

```
379 Возвращает &A != &B
```

<a id="sym-307788"></a>

## PlainProps::GetOuterScope

Plugins/Experimental/PlainPropsUObject/Source/Internal/PlainPropsUObjectMetaBindingsInternal.h, строка 409 · function

```
FScopeId PlainProps::GetOuterScope()
```

AST · строки 409–409

```
409 Возвращает UE::GUE.Scopes.CoreUObject
```

<a id="sym-307789"></a>

## PlainProps::UE::PP_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRestoreOverridable.cpp, строка 20 · prototype

```
FOverriddenPropertyNode_Private PlainProps::UE::PP_DEFINE_PRIVATE_MEMBER_PTR(FOverriddenPropertyNode,Operation,EOverriddenPropertyOperation)
```

[Одноимённые определения макроса](macros.md#macro-1648)

<a id="sym-307790"></a>

## PlainProps::UE::PP_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRestoreOverridable.cpp, строка 21 · prototype

```
PlainProps::UE::PP_DEFINE_PRIVATE_MEMBER_PTR(FOverriddenPropertyNode,SubPropertyNodes,TArray<FOverriddenPropertyNode>)
```

[Одноимённые определения макроса](macros.md#macro-1648)

<a id="sym-307791"></a>

## PlainProps::UE::PP_DEFINE_PRIVATE_MEMBER_NAMESPACE_END

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRestoreOverridable.cpp, строка 22 · function

```
PlainProps::UE::PP_DEFINE_PRIVATE_MEMBER_NAMESPACE_END()
```

Границы Ctags · строки 22–29

```
26 Объявляет — using namespace FOverriddenPropertyNode_Private;
27 Записывает в Node.*_Operation значение Op
28 Записывает в Node.*_SubPropertyNodes значение MoveTemp(SubPropertyNodes)
```

<a id="sym-307792"></a>

## PlainProps::UE::DetermineOverrideOperation

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRestoreOverridable.cpp, строка 35 · function

```
EOverriddenPropertyOperation PlainProps::UE::DetermineOverrideOperation(FStructView SerializedStruct,const FRestoreContext & Ctx)
```

AST · строки 35–95

```
38 Объявляет — FMemberReader It(SerializedStruct);
41 Если (It.HasSuper())
43   Объявляет — EOverriddenPropertyOperation SubOp = DetermineOverrideOperation(It.GrabStruct(), Ctx);
44   Если (SubOp == EOverriddenPropertyOperation::Modified)
48     Возвращает EOverriddenPropertyOperation::Modified
51 Объявляет — uint16 NumSerializedMembers = 0;
52 Цикл с условием — while (It.HasMore())
54   Если (It.PeekKind() == EMemberKind::Struct)
56     Объявляет — EOverriddenPropertyOperation SubOp = DetermineOverrideOperation(It.GrabStruct(), Ctx);
57     Если (SubOp == EOverriddenPropertyOperation::Modified)
61       Возвращает EOverriddenPropertyOperation::Modified
64   Иначе
66     Вызывает It.SkipMember()
68   Операция — ++NumSerializedMembers
74 Вызывает check(SerializedStruct.Schema.Id.Idx < static_cast<uint32>(Ctx.RuntimeIds.Num()))
75 Объявляет — FBindId BindId = FBindId(reinterpret_cast<const FDeclId*>(Ctx.RuntimeIds.GetData())[SerializedStruct.Schema.Id.Idx]);
77 Объявляет — uint16 NumDeclMembers = 0;
78 Объявляет — const FStructDeclaration* Decl = nullptr;
79 Если (Ctx.Schemas.FindStruct(BindId, Decl))
81   Записывает в NumDeclMembers значение Decl->NumMembers
83 Иначе
83   Если (const FStructDeclaration* CustomDecl = Ctx.Customs.FindDeclaration(BindId))
85     Записывает в NumDeclMembers значение CustomDecl->NumMembers
88   Иначе
90     Вызывает ensure(NumSerializedMembers >= NumDeclMembers)
91     Записывает в NumDeclMembers значение NumSerializedMembers
94 Возвращает (NumSerializedMembers == NumDeclMembers) ? EOverriddenPropertyOperation::Replace : EOverriddenPropertyOperation::Modified
```

<a id="sym-307793"></a>

## PlainProps::UE::RestoreStruct

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRestoreOverridable.cpp, строка 97 · prototype

```
void PlainProps::UE::RestoreStruct(const UStruct * Struct,FStructView StructView,FOverriddenPropertySet & Overrides,FArchiveSerializedPropertyChain & PropertyChain,const FRestoreContext & Ctx)
```

[Разбор связанной реализации](symbols-0308.md#sym-307795)

<a id="sym-307794"></a>

## PlainProps::UE::RestoreProperty

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRestoreOverridable.cpp, строка 99 · function

```
void PlainProps::UE::RestoreProperty(FProperty * Property,FMemberType Type,FArchiveSerializedPropertyChain & PropertyChain,FOverriddenPropertySet & Overrides,FMemberReader & Reader,const FRestoreContext & Ctx)
```

AST · строки 99–152

```
106 Объявляет — FStructView SubStructView;
110 Объявляет — bool bSkipOverride = Property->HasAnyPropertyFlags(CPF_ExperimentalOverridableLogic);
112 Объявляет — EOverriddenPropertyOperation Op = EOverriddenPropertyOperation::Replace;
114 Выбор ветви — switch (Type.GetKind())
116   Ветка EMemberKind::Leaf
117     Вызывает Reader.GrabLeaf()
118     Выходит из ближайшего цикла или switch — break;
120   Ветка EMemberKind::Struct
122     Записывает в SubStructView значение Reader.GrabStruct()
124     Если (!bSkipOverride)
126       Записывает в Op значение DetermineOverrideOperation(SubStructView, Ctx)
129     Выходит из ближайшего цикла или switch — break;
131   Ветка EMemberKind::Range
132     Вызывает Reader.GrabRange()
133     Выходит из ближайшего цикла или switch — break;
136 Если (!bSkipOverride)
138   Вызывает check(Op != EOverriddenPropertyOperation::None)
140   Вызывает Overrides.RestoreOverriddenPropertyOperation(Op, &PropertyChain, Property)
142   Если (Type.GetKind() == EMemberKind::Struct)
144     Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
146       Вызывает PropertyChain.PushProperty(Property, Property->IsEditorOnlyProperty())
147       Вызывает RestoreStruct(StructProperty->Struct, SubStructView, Overrides, PropertyChain, Ctx)
148       Вызывает PropertyChain.PopProperty(Property, Property->IsEditorOnlyProperty())
```

<a id="sym-307795"></a>

## PlainProps::UE::RestoreStruct

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRestoreOverridable.cpp, строка 154 · function

```
void PlainProps::UE::RestoreStruct(const UStruct * Struct,FStructView StructView,FOverriddenPropertySet & Overrides,FArchiveSerializedPropertyChain & PropertyChain,const FRestoreContext & Ctx)
```

AST · строки 154–187

```
160 Объявляет — FMemberReader It(StructView);
162 Цикл с условием — while (It.HasMore())
164   Если (It.HasSuper())
166     Объявляет — FStructView Super = It.GrabStruct();
167     Вызывает RestoreStruct(Struct, Super, Overrides, PropertyChain, Ctx)
168     Переходит к следующей итерации — continue;
170   Если (FOptionalMemberId Name = It.PeekName())
172     Объявляет — FMemberType Type = It.PeekType();
174     Объявляет — FName MemberFName = GUE.Names.ResolveName(Name.Get().Id).ToName();
175     Вызывает checkSlow(MemberFName != NAME_None)
177     Если (FProperty* Property = Struct->FindPropertyByName(MemberFName))
179       Вызывает RestoreProperty(Property, Type, PropertyChain, Overrides, It, Ctx)
182       Переходит к следующей итерации — continue;
185   Вызывает It.SkipMember()
```

<a id="sym-307796"></a>

## PlainProps::UE::FlattenModifiedOverrides

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRestoreOverridable.cpp, строка 189 · function

```
void PlainProps::UE::FlattenModifiedOverrides(FOverriddenPropertyNode & Root,FStructSchemaId Id,const FRestoreContext & Ctx)
```

AST · строки 189–235

```
191 Если (Root.GetOperation() == EOverriddenPropertyOperation::Modified)
193   Объявляет — FBindId BindId = FBindId(reinterpret_cast<const FDeclId*>(Ctx.RuntimeIds.GetData())[Id.Idx]);
194   Объявляет — uint32 NumDeclMembers = 0;
195   Объявляет — uint32 OverriddenCount = 0;
197   Объявляет — FOptionalDeclId DeclId = FOptionalDeclId(LowerCast(BindId));
198   Цикл с условием — while (DeclId)
200     Объявляет — const FStructDeclaration* Decl = nullptr;
201     Записывает в BindId значение UpCast(DeclId.Get())
202     Если (!Ctx.Schemas.FindStruct(BindId, Decl))
204       Записывает в Decl значение Ctx.Customs.FindDeclaration(BindId)
206     Вызывает checkf(Decl, TEXT("'%s' declaration not found"), *Ctx.Schemas.GetDebug().Print(BindId))
207     Перебор — for (EPropertyFlags MemberFlag : Ctx.Metadatas.GetMemberFlags(BindId))
209       Обновляет OverriddenCount операцией += с !!(MemberFlag & EPropertyFlags::CPF_ExperimentalAlwaysOverriden)
211     Если (Decl)
213       Обновляет NumDeclMembers операцией += с Decl->NumMembers
214       Записывает в DeclId значение Decl->Super
216     Иначе
218       Записывает в DeclId значение NoId
222   Перебор — for (const FOverriddenPropertyNode& SubNodes : Root.GetSubPropertyNodes())
224     Если (SubNodes.GetOperation() == EOverriddenPropertyOperation::Replace)
226       Операция — ++OverriddenCount
230   Если (NumDeclMembers == OverriddenCount)
232     Вызывает ResetOverriddenPropertyNode(Root, EOverriddenPropertyOperation::Replace, {})
```

<a id="sym-307797"></a>

## PlainProps::UE::RestoreStructOverrides

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRestoreOverridable.cpp, строка 237 · function

```
void PlainProps::UE::RestoreStructOverrides(const UStruct * Struct,FStructView StructView,FOverriddenPropertySet & Overrides,const FRestoreContext & Ctx)
```

AST · строки 237–245

```
241 Объявляет — FArchiveSerializedPropertyChain PropertyChain;
243 Вызывает RestoreStruct(Struct, StructView, Overrides, PropertyChain, Ctx)
244 Вызывает FlattenModifiedOverrides(Overrides.GetRootOverriddenPropertyNode(), StructView.Schema.Id, Ctx)
```

<a id="sym-307798"></a>

## PlainProps::UE::FScopeRestoreOverrides::FScopeRestoreOverrides

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRestoreOverridable.cpp, строка 247 · function

```
PlainProps::UE::FScopeRestoreOverrides::FScopeRestoreOverrides(FOverriddenPropertySet * OverriddenProperties)
```

AST · строки 247–251

```
248 Инициализирует — : PrevOverrides(TlsRestoreOverrides)
250 Записывает в TlsRestoreOverrides значение OverriddenProperties
```

<a id="sym-307799"></a>

## PlainProps::UE::FScopeRestoreOverrides::~FScopeRestoreOverrides

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRestoreOverridable.cpp, строка 253 · function

```
PlainProps::UE::FScopeRestoreOverrides::~FScopeRestoreOverrides()
```

Выполняет присваивание TlsRestoreOverrides из PrevOverrides. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 253–256

```
255 Записывает в TlsRestoreOverrides значение PrevOverrides
```

<a id="sym-307800"></a>

## PlainProps::UE::GetRestoreOverrides

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRestoreOverridable.cpp, строка 258 · function

```
FOverriddenPropertySet * PlainProps::UE::GetRestoreOverrides()
```

AST · строки 258–261

```
260 Возвращает TlsRestoreOverrides
```

<a id="sym-307801"></a>

## PlainProps::UE::RestoreStructOverrides

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRestoreOverridableInternal.h, строка 32 · prototype

```
void PlainProps::UE::RestoreStructOverrides(const UStruct * Struct,FStructView StructView,FOverriddenPropertySet & Overrides,const FRestoreContext & Ctx)
```

[Разбор связанной реализации](symbols-0308.md#sym-307797)

<a id="sym-307802"></a>

## PlainProps::UE::ResetOverriddenPropertyNode

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRestoreOverridableInternal.h, строка 34 · prototype

```
void PlainProps::UE::ResetOverriddenPropertyNode(FOverriddenPropertyNode & Node,EOverriddenPropertyOperation Op,TArray<FOverriddenPropertyNode> SubPropertyNodes=TArray<FOverriddenPropertyNode> ())
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 232](symbols-0308.md#sym-307796)

<a id="sym-307803"></a>

## PlainProps::UE::FScopeRestoreOverrides::FScopeRestoreOverrides

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRestoreOverridableInternal.h, строка 39 · prototype

```
PlainProps::UE::FScopeRestoreOverrides::FScopeRestoreOverrides(FOverriddenPropertySet * OverriddenProperties)
```

[Разбор связанной реализации](symbols-0308.md#sym-307798)

<a id="sym-307804"></a>

## PlainProps::UE::FScopeRestoreOverrides::~FScopeRestoreOverrides

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRestoreOverridableInternal.h, строка 40 · prototype

```
PlainProps::UE::FScopeRestoreOverrides::~FScopeRestoreOverrides()
```

[Разбор связанной реализации](symbols-0308.md#sym-307799)

<a id="sym-307805"></a>

## PlainProps::UE::GetRestoreOverrides

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRestoreOverridableInternal.h, строка 46 · prototype

```
FOverriddenPropertySet * PlainProps::UE::GetRestoreOverrides()
```

[Разбор связанной реализации](symbols-0308.md#sym-307800)

<a id="sym-307806"></a>

## PlainProps::UE::FMemoryPropertyBatch::Spec

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 53 · function

```
FSoleMemberSpec PlainProps::UE::FMemoryPropertyBatch::Spec(FName *,FDeclId Id)
```

AST · строки 53–56

```
55 Возвращает {Id, GUE.Members.Id, Specify<uint64>()}
```

<a id="sym-307807"></a>

## PlainProps::UE::FMemoryPropertyBatch::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 58 · function

```
void PlainProps::UE::FMemoryPropertyBatch::Save(FMemberBuilder & Out,FName In,const FSaveContext &)
```

AST · строки 58–61

```
60 Вызывает Out.Add(GUE.Members.Id, FSensitiveName(In).ToUnstableInt())
```

<a id="sym-307808"></a>

## PlainProps::UE::FMemoryPropertyBatch::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 63 · function

```
void PlainProps::UE::FMemoryPropertyBatch::Load(FName & Out,FStructLoadView In)
```

AST · строки 63–66

```
65 Записывает в Out значение FSensitiveName::FromUnstableInt(LoadSole<FSensitiveName::IntType>(In)).ToName()
```

<a id="sym-307809"></a>

## PlainProps::UE::FMemoryPropertyBatch::Spec

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 68 · function

```
FSoleMemberSpec PlainProps::UE::FMemoryPropertyBatch::Spec(FText *,FDeclId Id)
```

AST · строки 68–71

```
70 Возвращает {Id, GUE.Members.Id, Specify<int32>()}
```

<a id="sym-307810"></a>

## PlainProps::UE::FMemoryPropertyBatch::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 73 · function

```
void PlainProps::UE::FMemoryPropertyBatch::Save(FMemberBuilder & Out,const FText & In,const FSaveContext &)
```

AST · строки 73–77

```
75 Вызывает Out.Add(GUE.Members.Id, Texts.Num())
76 Вызывает Texts.Add(In)
```

<a id="sym-307811"></a>

## PlainProps::UE::FMemoryPropertyBatch::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 79 · function

```
void PlainProps::UE::FMemoryPropertyBatch::Load(FText & Out,FStructLoadView In) const
```

AST · строки 79–82

```
81 Записывает в Out значение Texts[LoadSole<int32>(In)]
```

<a id="sym-307812"></a>

## PlainProps::UE::FMemoryPropertyBatch::Spec

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 84 · function

```
FSoleMemberSpec PlainProps::UE::FMemoryPropertyBatch::Spec(FObjectHandle *,FDeclId Id)
```

AST · строки 84–87

```
86 Возвращает {Id, GUE.Members.Id, Specify<uint64>()}
```

<a id="sym-307813"></a>

## PlainProps::UE::FMemoryPropertyBatch::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 89 · function

```
void PlainProps::UE::FMemoryPropertyBatch::Save(FMemberBuilder & Out,FObjectHandle In,const FSaveContext &)
```

AST · строки 89–93

```
91 Операция — static_assert(sizeof(In) == sizeof(uint64));
92 Вызывает Out.Add(GUE.Members.Id, reinterpret_cast<const uint64&>(In))
```

<a id="sym-307814"></a>

## PlainProps::UE::FMemoryPropertyBatch::Plan

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 95 · function

```
void PlainProps::UE::FMemoryPropertyBatch::Plan(FObjectHandle *,FMemcpyLoadPlan & Out)
```

AST · строки 95–98

```
97 Записывает в Out.Size значение sizeof(FObjectHandle)
```

<a id="sym-307815"></a>

## PlainProps::UE::FMemoryPropertyBatch::Spec

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 100 · function

```
FSoleMemberSpec PlainProps::UE::FMemoryPropertyBatch::Spec(FWeakObjectPtr *,FDeclId Id)
```

AST · строки 100–103

```
102 Возвращает {Id, GUE.Members.Id, Specify<uint64>()}
```

<a id="sym-307816"></a>

## PlainProps::UE::FMemoryPropertyBatch::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 105 · function

```
void PlainProps::UE::FMemoryPropertyBatch::Save(FMemberBuilder & Out,const FWeakObjectPtr & In,const FSaveContext &)
```

AST · строки 105–110

```
108 Операция — static_assert(sizeof(FWeakObjectPtr) == sizeof(uint64));
109 Вызывает Out.Add(GUE.Members.Id, reinterpret_cast<const uint64&>(In))
```

<a id="sym-307817"></a>

## PlainProps::UE::FMemoryPropertyBatch::Plan

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 112 · function

```
void PlainProps::UE::FMemoryPropertyBatch::Plan(FWeakObjectPtr *,FMemcpyLoadPlan & Out)
```

AST · строки 112–115

```
114 Записывает в Out.Size значение sizeof(FWeakObjectPtr)
```

<a id="sym-307818"></a>

## PlainProps::UE::FMemoryPropertyBatch::Spec

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 117 · function

```
FSoleMemberSpec PlainProps::UE::FMemoryPropertyBatch::Spec(FSoftObjectPtr *,FDeclId Id)
```

AST · строки 117–120

```
119 Возвращает {Id, GUE.Members.Id, FMemberSpec(GUE.Structs.SoftObjectPath)}
```

<a id="sym-307819"></a>

## PlainProps::UE::FMemoryPropertyBatch::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 122 · function

```
void PlainProps::UE::FMemoryPropertyBatch::Save(FMemberBuilder & Out,const FSoftObjectPtr & In,const FSaveContext & Ctx)
```

AST · строки 122–126

```
124 Объявляет — FBuiltStruct* SoftPath = SaveStruct(&In.GetUniqueID(), GUE.Structs.SoftObjectPath, Ctx);
125 Вызывает Out.AddStruct(GUE.Members.Id, GUE.Structs.SoftObjectPath, SoftPath)
```

<a id="sym-307820"></a>

## PlainProps::UE::FMemoryPropertyBatch::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 128 · function

```
void PlainProps::UE::FMemoryPropertyBatch::Load(FSoftObjectPtr & Out,FStructLoadView In)
```

AST · строки 128–132

```
130 Вызывает Out.ResetWeakPtr()
131 Вызывает LoadSoleStruct(&Out.GetUniqueID(), In)
```

<a id="sym-307821"></a>

## PlainProps::UE::FMemoryPropertyBatch::Spec

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 134 · function

```
FSoleMemberSpec PlainProps::UE::FMemoryPropertyBatch::Spec(FLazyObjectPtr *,FDeclId Id)
```

AST · строки 134–137

```
136 Возвращает {Id, GUE.Members.Id, FMemberSpec(GUE.Structs.Guid)}
```

<a id="sym-307822"></a>

## PlainProps::UE::FMemoryPropertyBatch::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 139 · function

```
void PlainProps::UE::FMemoryPropertyBatch::Save(FMemberBuilder & Out,const FLazyObjectPtr & In,const FSaveContext & Ctx)
```

AST · строки 139–143

```
141 Объявляет — FBuiltStruct* Guid = SaveStruct(&In.GetUniqueID(), GUE.Structs.Guid, Ctx);
142 Вызывает Out.AddStruct(GUE.Members.Id, GUE.Structs.Guid, Guid)
```

<a id="sym-307823"></a>

## PlainProps::UE::FMemoryPropertyBatch::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 145 · function

```
void PlainProps::UE::FMemoryPropertyBatch::Load(FLazyObjectPtr & Out,FStructLoadView In)
```

AST · строки 145–149

```
147 Вызывает Out.ResetWeakPtr()
148 Вызывает LoadSoleStruct(&Out.GetUniqueID(), In)
```

<a id="sym-307824"></a>

## PlainProps::UE::DiffProperty

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 152 · function

```
bool PlainProps::UE::DiffProperty(FName A,FName B)
```

AST · строки 152–152

```
152 Возвращает !A.IsEqual(B, ENameCase::CaseSensitive)
```

<a id="sym-307825"></a>

## PlainProps::UE::DiffProperty

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 153 · function

```
bool PlainProps::UE::DiffProperty(const FText & A,const FText & B)
```

AST · строки 153–153

```
153 Возвращает !FTextProperty::Identical_Implementation(A, B, 0)
```

<a id="sym-307826"></a>

## PlainProps::UE::DiffProperty

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 154 · function

```
bool PlainProps::UE::DiffProperty(FObjectHandle A,FObjectHandle B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 154–154

```
154 Возвращает A != B
```

<a id="sym-307827"></a>

## PlainProps::UE::DiffProperty

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 155 · function

```
bool PlainProps::UE::DiffProperty(const FSoftObjectPath & A,const FSoftObjectPath & B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 155–155

```
155 Возвращает A != B
```

<a id="sym-307828"></a>

## PlainProps::UE::DiffProperty

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 156 · function

```
bool PlainProps::UE::DiffProperty(const FWeakObjectPtr & A,const FWeakObjectPtr & B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 156–156

```
156 Возвращает A != B
```

<a id="sym-307829"></a>

## PlainProps::UE::DiffProperty

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 157 · function

```
bool PlainProps::UE::DiffProperty(const FSoftObjectPtr & A,const FSoftObjectPtr & B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 157–157

```
157 Возвращает A != B
```

<a id="sym-307830"></a>

## PlainProps::UE::DiffProperty

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 158 · function

```
bool PlainProps::UE::DiffProperty(const FLazyObjectPtr & A,const FLazyObjectPtr & B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 158–158

```
158 Возвращает A != B
```

<a id="sym-307831"></a>

## PlainProps::UE::TCustomPropertyBinding::BatchType::Plan

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 163 · prototype

```
PlainProps::UE::TCustomPropertyBinding::BatchType::Plan(Tag,Out)
```

Реализация для этой записи пока не установлена.

<a id="sym-307832"></a>

## PlainProps::UE::TCustomPropertyBinding::TCustomPropertyBinding

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 165 · function

```
PlainProps::UE::TCustomPropertyBinding::TCustomPropertyBinding(BatchType & InBatch)
```

AST · строки 165–165

```
165 Инициализирует — : Batch(InBatch)
165 Пустое тело функции.
```

<a id="sym-307833"></a>

## PlainProps::UE::TCustomPropertyBinding::SaveCustom

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 169 · function

```
void PlainProps::UE::TCustomPropertyBinding::SaveCustom(FMemberBuilder & Dst,const void * Src,FBaseline Base,const FSaveContext & Ctx)
```

AST · строки 169–179

```
171 Объявляет — const void* Default = Base.Get();
175 Если (!Default || (GetSaveOverrides() != nullptr) || DiffCustom(Src, Default, Ctx))
177   Вызывает Batch.Save(Dst, *static_cast<const Type*>(Src), Ctx)
```

<a id="sym-307834"></a>

## PlainProps::UE::TCustomPropertyBinding::LoadCustom

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 181 · function

```
void PlainProps::UE::TCustomPropertyBinding::LoadCustom(void * Dst,FStructLoadView Src,ECustomLoadMethod) const
```

AST · строки 181–191

```
183 Если (bFastLoad)
185   Вызывает unimplemented()
187 Иначе
189   Вызывает Batch.Load(*static_cast<Type*>(Dst), Src)
```

<a id="sym-307835"></a>

## PlainProps::UE::TCustomPropertyBinding::DiffCustom

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 193 · function

```
bool PlainProps::UE::TCustomPropertyBinding::DiffCustom(const void * A,const void * B,const FBindContext &) const
```

AST · строки 193–196

```
195 Возвращает DiffProperty(*static_cast<const Type*>(A), *static_cast<const Type*>(B))
```

<a id="sym-307836"></a>

## PlainProps::UE::TCustomPropertyBinding::PlanCustom

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 198 · function

```
void PlainProps::UE::TCustomPropertyBinding::PlanCustom(FMemcpyLoadPlan & Out) const
```

AST · строки 198–204

```
200 Если (bFastLoad)
202   Вызывает Batch.Plan((Type*)nullptr, Out)
```

<a id="sym-307837"></a>

## PlainProps::UE::TCustomPropertyBindings::TCustomPropertyBindings

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 210 · function

```
PlainProps::UE::TCustomPropertyBindings::TCustomPropertyBindings(BatchType & Batch,const FCustomBindings & Underlay)
```

AST · строки 210–226

```
211 Инициализирует — : Overlay(Underlay) , Name(Batch) , Text(Batch) , ObjectPtr(Batch) , SoftObjectPtr(Batch) , WeakObjectPtr(Batch) , LazyObjectPtr(Batch)
219 Вызывает Bind(GUE.Structs.Name, Name)
220 Вызывает Bind(GUE.Structs.Text, Text)
221 Вызывает Bind(GUE.Structs.ClassPtr, ObjectPtr)
222 Вызывает Bind(GUE.Structs.ObjectPtr, ObjectPtr)
223 Вызывает Bind(GUE.Structs.SoftObjectPtr, SoftObjectPtr)
224 Вызывает Bind(GUE.Structs.WeakObjectPtr, WeakObjectPtr)
225 Вызывает Bind(GUE.Structs.LazyObjectPtr, LazyObjectPtr)
```

<a id="sym-307838"></a>

## PlainProps::UE::TCustomPropertyBindings::Bind

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 229 · function

```
void PlainProps::UE::TCustomPropertyBindings::Bind(FDualStructId Id,TCustomPropertyBinding<Type,BatchType> & Binding)
```

AST · строки 229–232

```
231 Вызывает Overlay.BindStruct(Id, Binding, Declare(BatchType::Spec((Type*)nullptr, Id)), {})
```

<a id="sym-307839"></a>

## PlainProps::UE::FBatchSaver::FBatchSaver

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 258 · function

```
PlainProps::UE::FBatchSaver::FBatchSaver(FCustomBindings & Customs,int32 NumReserve)
```

AST · строки 258–264

```
259 Инициализирует — : FlatCtx{{GUE.Schemas, Customs}, Scratch, nullptr} , DeltaCtx{{GUE.Schemas, Customs}, Scratch, &GUE.Defaults}
262 Вызывает SavedObjects.Reserve(NumReserve)
263 Вызывает ObjectMap.Reserve(NumReserve)
```

<a id="sym-307840"></a>

## PlainProps::UE::FBatchSaver::SaveImpl

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 267 · function

```
FBuiltStruct * PlainProps::UE::FBatchSaver::SaveImpl(FBindId Id,const UStruct * Class,const UObject * Object,const UStruct * ArchClass,const UObject * Arch)
```

AST · строки 267–299

```
269 Если (ArchClass == nullptr)
271   Возвращает SaveStruct(Object, Id, FlatCtx)
273 Иначе
273   Если (Class == ArchClass)
275     Возвращает SaveStructDelta(Object, FBaseline(Arch), Id, DeltaCtx)
279 Вызывает check(Class->IsChildOf(ArchClass))
280 Объявляет — TArray<FDefaultLink, TInlineAllocator<4>> Chain;
281 Объявляет — const UStruct* SuperIt = Class;
282 Цикл с условием — while ((SuperIt = SkipEmptyBases(SuperIt->GetInheritanceSuper())))
284   Вызывает Chain.Emplace(nullptr)
285   Если (SuperIt == ArchClass)
287     Вызывает Chain.Emplace(Arch)
288     Вызывает check(Object->HasAllFlags(RF_ClassDefaultObject))
289     Вызывает check(!Object->GetClass()->HasAllClassFlags(CLASS_Native))
290     Возвращает SaveStructDelta(Object, FBaseline(Chain.GetData(), Chain.Num()), Id, DeltaCtx)
294 Вызывает checkf(!SkipEmptyBases(ArchClass), TEXT("Code missing for skipped ArchClass without skipping all ArchClass's supers"))
298 Возвращает SaveStruct(Object, Id, DeltaCtx)
```

<a id="sym-307841"></a>

## PlainProps::UE::FBatchSaver::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 301 · function

```
void PlainProps::UE::FBatchSaver::Save(FBindId Id,const UObject * Object,const UObject * Arch)
```

AST · строки 301–316

```
303 Объявляет — FBuiltStruct* Built;
304 Если (Arch && ShouldBind(Arch->GetClass()))
306   Объявляет — const UStruct* Class = SkipEmptyBases(Object->GetClass());
307   Объявляет — const UStruct* ArchClass = SkipEmptyBases(Arch->GetClass());
308   Записывает в Built значение SaveImpl(Id, Class, Object, ArchClass, Arch)
310 Иначе
312   Записывает в Built значение SaveImpl(Id, Object->GetClass(), Object, nullptr, nullptr)
314 Вызывает ObjectMap.Add(SavedObjects.Num())
315 Вызывает SavedObjects.Emplace(Id, Built, Object)
```

<a id="sym-307842"></a>

## PlainProps::UE::FBatchSaver::SaveMeta

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 318 · function

```
void PlainProps::UE::FBatchSaver::SaveMeta(FBindId Id,const UStruct * Struct)
```

AST · строки 318–323

```
320 Объявляет — FBuiltStruct* Built = SaveStruct(Struct, Id, FlatCtx);
321 Вызывает ObjectMap.Add(SavedObjects.Num())
322 Вызывает SavedObjects.Emplace(Id, Built, Struct)
```

<a id="sym-307843"></a>

## PlainProps::UE::FBatchSaver::SaveObjectWithOverrides

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 325 · function

```
void PlainProps::UE::FBatchSaver::SaveObjectWithOverrides(FBindId Id,const UObject * Object,const FOverriddenPropertySet & Overriddes,const UObject * Arch)
```

AST · строки 325–332

```
328 Объявляет — FBuiltStruct* Built = SaveStructOverrides(Overriddes, FBaseline(Arch), Id, DeltaCtx);
330 Вызывает ObjectMap.Add(SavedObjects.Num())
331 Вызывает SavedObjects.Emplace(Id, Built, Object)
```

<a id="sym-307844"></a>

## PlainProps::UE::FBatchSaver::Skip

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 334 · function

```
void PlainProps::UE::FBatchSaver::Skip(FBindId Id,const UObject * Object)
```

Передаёт управление ObjectMap.Add с аргументами ~0u. Сам вызов записан как отдельная инструкция.

AST · строки 334–337

```
336 Вызывает ObjectMap.Add(~0u)
```

<a id="sym-307845"></a>

## PlainProps::UE::FBatchSaver::WriteStableNames

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 340 · function

```
void PlainProps::UE::FBatchSaver::WriteStableNames(TArray64<uint8> & Out,TConstArrayView<FNameId> UsedNames) const
```

AST · строки 340–359

```
342 Объявляет — TArray<FDisplayNameEntryId> Entries;
343 Объявляет — TArray<int32> Numbers;
344 Вызывает Entries.Reserve(UsedNames.Num())
345 Вызывает Numbers.Reserve(UsedNames.Num())
346 Перебор — for (FNameId NameId : UsedNames)
348   Объявляет — FSensitiveName SensitiveName = GUE.Names.ResolveName(NameId);
349   Объявляет — FName Name = SensitiveName.ToName();
350   Вызывает Entries.Add(FDisplayNameEntryId(Name))
351   Вызывает Numbers.Add(Name.GetNumber())
354 Объявляет — FBufferWriter NameMapArchive(nullptr, 0, EBufferWriterFlags::AllowResize | EBufferWriterFlags::TakeOwnership);
355 Вызывает SaveNameBatch(Entries, NameMapArchive)
357 Вызывает WriteNumAndArray(Out, TArrayView<uint8>(static_cast<uint8*>(NameMapArchive.GetWriterData()), static_cast<int32>(NameMapArchive.Tell())))
358 Вызывает WriteNumAndArray(Out, Numbers)
```

<a id="sym-307846"></a>

## PlainProps::UE::FBatchSaver::Write

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 361 · function

```
TArray64<uint8> PlainProps::UE::FBatchSaver::Write(TArray<FStructId> * OutRuntimeIds=nullptr) const
```

AST · строки 361–419

```
363 Объявляет — ESchemaFormat Format = OutRuntimeIds ? ESchemaFormat::InMemoryNames : ESchemaFormat::StableNames;
366 Объявляет — const FBindDeclarations Types(GUE.Enums, FlatCtx.Customs, GUE.Schemas);
367 Объявляет — FSchemasBuilder SchemaBuilders(GUE.Names, Types, Scratch, Format);
368 Перебор — for (const FSavedObject& Object : SavedObjects)
370   Записывает в GDebugNoteObject значение Object.Input
371   Вызывает SchemaBuilders.NoteStructAndMembers(Object.Id, *Object.Built)
373 Записывает в GDebugNoteObject значение nullptr
374 Объявляет — FBuiltSchemas Schemas = SchemaBuilders.Build();
377 Если (OutRuntimeIds)
379   Записывает в *OutRuntimeIds значение ExtractRuntimeIds(Schemas)
382 Объявляет — FWriter Writer(GUE.Names, Types, Schemas, Format);
383 Объявляет — TArray64<uint8> Out;
385 Вызывает WriteInt(Out, Magics[0])
387 Если (!OutRuntimeIds)
389   Вызывает WriteStableNames(Out, Writer.GetUsedNames())
393 Вызывает WriteInt(Out, Magics[1])
394 Вызывает WriteAlignmentPadding<uint32>(Out)
395 Объявляет — TArray64<uint8> Tmp;
396 Вызывает Writer.WriteSchemas(/* Out */ Tmp)
397 Вызывает WriteNumAndArray(Out, TArrayView<const uint8, int64>(Tmp))
398 Вызывает Tmp.Reset()
401 Вызывает WriteInt(Out, Magics[2])
402 Перебор — for (const FSavedObject& Object : SavedObjects)
404   Вызывает WriteInt(/* out */ Tmp, Magics[3])
405   Вызывает WriteInt(/* out */ Tmp, Writer.GetWriteId(Object.Id).Get().Idx)
406   Вызывает Writer.WriteMembers(/* out */ Tmp, Object.Id, *Object.Built)
407   Вызывает WriteSkippableSlice(Out, Tmp)
408   Вызывает Tmp.Reset()
412 Вызывает WriteSkippableSlice(Out, TConstArrayView64<uint8>())
413 Вызывает WriteInt(Out, Magics[4])
416 Вызывает WriteNumAndArray(Out, ObjectMap)
418 Возвращает Out
```

<a id="sym-307847"></a>

## PlainProps::UE::FBatchSaver::WriteNumAndArray

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 436 · function

```
void PlainProps::UE::FBatchSaver::WriteNumAndArray(TArray64<uint8> & Out,const ArrayType & Items)
```

AST · строки 436–440

```
438 Вызывает WriteInt(Out, IntCastChecked<uint32>(Items.Num()))
439 Вызывает WriteArray(Out, Items)
```

<a id="sym-307848"></a>

## PlainProps::UE::FMemoryBatchLoader::FMemoryBatchLoader

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 446 · function

```
PlainProps::UE::FMemoryBatchLoader::FMemoryBatchLoader(const FCustomBindings & Customs,FMemoryView Data,TConstArrayView<FStructId> RuntimeIds)
```

AST · строки 446–476

```
449 Объявляет — FByteReader It(Data);
450 Вызывает verify(It.Grab<uint32>() == Magics[0])
451 Вызывает verify(It.Grab<uint32>() == Magics[1])
452 Вызывает It.SkipAlignmentPadding<uint32>()
453 Объявляет — uint32 SchemasSize = It.Grab<uint32>();
454 Объявляет — const FSchemaBatch* SavedSchemas = ValidateSchemas(It.GrabSlice(SchemasSize));
455 Вызывает verify(It.Grab<uint32>() == Magics[2])
457 Объявляет — FSchemaBatchId Batch = MountReadSchemas(SavedSchemas);
460 Цикл с условием — while (uint64 NumBytes = It.GrabVarIntU())
462   Объявляет — FByteReader ObjIt(It.GrabSlice(NumBytes));
463   Вызывает verify(ObjIt.Grab<uint32>() == Magics[3])
464   Объявляет — FStructSchemaId Id = { ObjIt.Grab<uint32>() };
465   Вызывает check(Id != FStructSchemaId{})
466   Вызывает Objects.Add({ { Id, Batch }, ObjIt })
469 Вызывает verify(It.Grab<uint32>() == Magics[4])
470 Вызывает verify(GrabNumAndArray<uint32>(It).Num() == Objects.Num())
471 Вызывает It.CheckEmpty()
472 Вызывает check(!Objects.IsEmpty())
475 Записывает в Plans значение CreateLoadPlans(Batch, Customs, GUE.Schemas, RuntimeIds, ESchemaFormat::InMemoryNames)
```

<a id="sym-307849"></a>

## PlainProps::UE::FMemoryBatchLoader::~FMemoryBatchLoader

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 478 · function

```
PlainProps::UE::FMemoryBatchLoader::~FMemoryBatchLoader()
```

AST · строки 478–483

```
480 Вызывает check(LoadIdx == Objects.Num())
481 Вызывает Plans.Reset()
482 Вызывает UnmountReadSchemas(Objects[0].Schema.Batch)
```

<a id="sym-307850"></a>

## PlainProps::UE::FMemoryBatchLoader::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 485 · function

```
FORCENOINLINE void PlainProps::UE::FMemoryBatchLoader::Load(UObject * Dst)
```

AST · строки 485–490

```
487 Объявляет — FStructView In = Objects[LoadIdx];
488 Вызывает LoadStruct(Dst, In.Values, In.Schema.Id, *Plans)
489 Операция — ++LoadIdx
```

<a id="sym-307851"></a>

## PlainProps::UE::FMemoryBatchLoader::Reload

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 492 · function

```
FORCENOINLINE void PlainProps::UE::FMemoryBatchLoader::Reload(UObject * Dst,int32 ReloadIdx)
```

AST · строки 492–496

```
494 Объявляет — FStructView In = Objects[ReloadIdx];
495 Вызывает LoadStruct(Dst, In.Values, In.Schema.Id, *Plans)
```

<a id="sym-307852"></a>

## PlainProps::UE::FMemoryBatchLoader::GrabNumAndArray

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 504 · function

```
TConstArrayView<T> PlainProps::UE::FMemoryBatchLoader::GrabNumAndArray(FByteReader & It)
```

AST · строки 504–508

```
506 Объявляет — uint32 Num = It.Grab<uint32>();
507 Возвращает MakeArrayView(reinterpret_cast<const T*>(It.GrabBytes(Num * sizeof(T))), Num)
```

<a id="sym-307853"></a>

## PlainProps::UE::FPersistentBatchLoader::FPersistentBatchLoader

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 514 · function

```
PlainProps::UE::FPersistentBatchLoader::FPersistentBatchLoader(const FCustomBindings & InCustoms,FMemoryView Data,TPair<FSensitiveName,FSensitiveName> RemapNames)
```

AST · строки 514–562

```
515 Инициализирует — : Customs(InCustoms)
518 Объявляет — FByteReader It(Data);
519 Вызывает verify(It.Grab<uint32>() == Magics[0])
520 Вызывает ReadStableNames(It)
525 Если (RemapNames.Key != RemapNames.Value)
527   Если (FSensitiveName* Name = Algo::Find(Names, FSensitiveName(RemapNames.Key)))
529     Записывает в *Name значение FSensitiveName(RemapNames.Value)
534 Вызывает verify(It.Grab<uint32>() == Magics[1])
535 Вызывает It.SkipAlignmentPadding<uint32>()
536 Объявляет — uint32 SchemasSize = It.Grab<uint32>();
537 Объявляет — const FSchemaBatch* SavedSchemas = ValidateSchemas(It.GrabSlice(SchemasSize));
538 Вызывает verify(It.Grab<uint32>() == Magics[2])
541 Объявляет — FIdTranslator RuntimeIds(GUE.Names, MakeConstArrayView(Names), *SavedSchemas);
542 Записывает в TranslatedSchemas значение CreateTranslatedSchemas(*SavedSchemas, RuntimeIds.Translation)
543 Объявляет — FSchemaBatchId Batch = MountReadSchemas(TranslatedSchemas);
546 Цикл с условием — while (uint64 NumBytes = It.GrabVarIntU())
548   Объявляет — FByteReader ObjIt(It.GrabSlice(NumBytes));
549   Вызывает verify(ObjIt.Grab<uint32>() == Magics[3])
550   Объявляет — FStructSchemaId Id = { ObjIt.Grab<uint32>() };
551   Вызывает Objects.Add({ { Id, Batch }, ObjIt })
554 Вызывает verify(It.Grab<uint32>() == Magics[4])
555 Записывает в ObjectMap значение GrabNumAndArray<uint32>(It)
556 Вызывает check(ObjectMap.Num() >= Objects.Num())
557 Вызывает check(!Objects.IsEmpty())
560 Записывает в LoadStructIds значение RuntimeIds.Translation.GetStructIds(NumStructSchemas(Batch))
561 Записывает в Plans значение CreateLoadPlans(Batch, Customs, GUE.Schemas, LoadStructIds, ESchemaFormat::StableNames)
```

<a id="sym-307854"></a>

## PlainProps::UE::FPersistentBatchLoader::ReadStableNames

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 564 · function

```
void PlainProps::UE::FPersistentBatchLoader::ReadStableNames(FByteReader & It)
```

AST · строки 564–576

```
566 Объявляет — TConstArrayView64<uint8> NameBatch = GrabNumAndArray<uint8>(It);
567 Объявляет — TConstArrayView<int32> NameNumbers = GrabNumAndArray<int32>(It);
568 Объявляет — FMemoryReaderView Ar(MakeArrayView(NameBatch.GetData(), NameBatch.Num()));
569 Объявляет — TArray<FDisplayNameEntryId> NameEntries = LoadNameBatch(Ar);
570 Вызывает Names.Reserve(NameEntries.Num())
571 Вызывает check(NameEntries.Num() == NameNumbers.Num())
572 Цикл — for (int64 Idx = 0, Num = NameEntries.Num(); Idx < Num; ++Idx)
574   Вызывает Names.Emplace(NameEntries[Idx].ToName(NameNumbers[Idx]))
```

<a id="sym-307855"></a>

## PlainProps::UE::FPersistentBatchLoader::~FPersistentBatchLoader

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 578 · function

```
PlainProps::UE::FPersistentBatchLoader::~FPersistentBatchLoader()
```

AST · строки 578–582

```
580 Вызывает Plans.Reset()
581 Вызывает UnmountReadSchemas(Objects[0].Schema.Batch)
```

<a id="sym-307856"></a>

## PlainProps::UE::FPersistentBatchLoader::HasObject

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 584 · function

```
bool PlainProps::UE::FPersistentBatchLoader::HasObject(int32 ObjectIndex)
```

AST · строки 584–587

```
586 Возвращает ObjectMap[ObjectIndex] != ~0u
```

<a id="sym-307857"></a>

## PlainProps::UE::FPersistentBatchLoader::LoadObject

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 589 · function

```
FORCENOINLINE void PlainProps::UE::FPersistentBatchLoader::LoadObject(UObject * Dst,int32 ObjectIndex)
```

AST · строки 589–600

```
591 Вызывает check(HasObject(ObjectIndex))
592 Объявляет — FStructView In = Objects[ObjectMap[ObjectIndex]];
593 Если (!HasLoadPlan(In.Schema.Id, *Plans))
595   Вызывает UpdateLoadPlans(*Plans, Customs, GUE.Schemas, LoadStructIds)
596   Операция — ++NumUpdates
598 Вызывает LoadStruct(Dst, In.Values, In.Schema.Id, *Plans)
599 Операция — ++NumLoaded
```

<a id="sym-307858"></a>

## PlainProps::UE::FPersistentBatchLoader::RestoreObjectOverrides

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 602 · function

```
FORCENOINLINE void PlainProps::UE::FPersistentBatchLoader::RestoreObjectOverrides(UObject * Object,int32 ObjectIndex,FOverriddenPropertySet & Overrides)
```

AST · строки 602–610

```
604 Вызывает check(HasObject(ObjectIndex))
605 Объявляет — FStructView StructView = Objects[ObjectMap[ObjectIndex]];
607 Объявляет — FRestoreContext Ctx{ GUE.Schemas, GUE.Customs, GUE.Metadatas, MakeConstArrayView(LoadStructIds) };
609 Вызывает RestoreStructOverrides(Object->GetClass(), StructView, Overrides, Ctx)
```

<a id="sym-307859"></a>

## PlainProps::UE::FPersistentBatchLoader::PrintDebugInfo

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 612 · function

```
void PlainProps::UE::FPersistentBatchLoader::PrintDebugInfo()
```

Передаёт управление UE_LOGFMT с аргументами LogPlainPropsUObject, Display, "Loaded {NumLoaded} exports, {NumUpdates} load plan updates", NumLoaded, NumUpdates. Сам вызов записан как отдельная инструкция.

AST · строки 612–616

```
614 Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Loaded {NumLoaded} exports, {NumUpdates} load plan updates", NumLoaded, NumUpdates)
```

<a id="sym-307860"></a>

## PlainProps::UE::FPersistentBatchLoader::GrabNumAndArray

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 631 · function

```
TConstArrayView<T> PlainProps::UE::FPersistentBatchLoader::GrabNumAndArray(FByteReader & It)
```

AST · строки 631–635

```
633 Объявляет — uint32 Num = It.Grab<uint32>();
634 Возвращает MakeArrayView(reinterpret_cast<const T*>(It.GrabBytes(Num * sizeof(T))), Num)
```

<a id="sym-307861"></a>

## PlainProps::UE::FPropertyWriter::FPropertyWriter

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 654 · function

```
PlainProps::UE::FPropertyWriter::FPropertyWriter(FArchivedProperties & Out)
```

AST · строки 654–659

```
655 Инициализирует — : FMemoryWriter(Out.Data) , Texts(Out.Texts)
658 Вызывает SetPortFlags(RoundtripPortFlags)
```

<a id="sym-307862"></a>

## PlainProps::UE::FPropertyWriter::WriteProperties

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 661 · function

```
FORCENOINLINE void PlainProps::UE::FPropertyWriter::WriteProperties(UObject * Object,UObject * Defaults)
```

AST · строки 661–667

```
663 Объявляет — UClass* Class = Object->GetClass();
665 Объявляет — UClass* DefaultsClass = Object->HasAnyFlags(RF_ClassDefaultObject) ? Class->GetSuperClass() : Class;
666 Вызывает Class->SerializeTaggedProperties(*this, reinterpret_cast<uint8*>(Object), DefaultsClass, reinterpret_cast<uint8*>(Defaults))
```

<a id="sym-307863"></a>

## PlainProps::UE::FPropertyWriter::operator <<

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 669 · function

```
FArchive & PlainProps::UE::FPropertyWriter::operator <<(FText & Value)
```

Границы Ctags · строки 669–678

```
671 Объявляет — int32 Idx = INDEX_NONE;
672 Если (!Value.IsEmpty())
674   Записывает в Idx значение Texts.Num()
675   Вызывает Texts.Add(Value)
677 Возвращает WriteValue(Idx)
```

<a id="sym-307864"></a>

## PlainProps::UE::FPropertyWriter::operator <<

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 679 · function

```
FArchive & PlainProps::UE::FPropertyWriter::operator <<(FName & Value)
```

Границы Ctags · строки 679–679

```
679 Возвращает WriteValue(FSensitiveName(Value).ToUnstableInt())
```

<a id="sym-307865"></a>

## PlainProps::UE::FPropertyWriter::operator <<

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 680 · function

```
FArchive & PlainProps::UE::FPropertyWriter::operator <<(UObject * & Value)
```

Границы Ctags · строки 680–680

```
680 Возвращает WriteValue(reinterpret_cast<uint64&>(Value))
```

<a id="sym-307866"></a>

## PlainProps::UE::FPropertyWriter::operator <<

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 681 · function

```
FArchive & PlainProps::UE::FPropertyWriter::operator <<(FObjectPtr & Value)
```

Границы Ctags · строки 681–681

```
681 Возвращает WriteValue(reinterpret_cast<uint64&>(Value))
```

<a id="sym-307867"></a>

## PlainProps::UE::FPropertyWriter::operator <<

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 682 · function

```
FArchive & PlainProps::UE::FPropertyWriter::operator <<(FWeakObjectPtr & Value)
```

Границы Ctags · строки 682–682

```
682 Возвращает WriteValue(reinterpret_cast<uint64&>(Value))
```

<a id="sym-307868"></a>

## PlainProps::UE::FPropertyWriter::operator <<

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 683 · function

```
FArchive & PlainProps::UE::FPropertyWriter::operator <<(FLazyObjectPtr & Value)
```

Границы Ctags · строки 683–683

```
683 Возвращает WriteValue(Value.GetUniqueID())
```

<a id="sym-307869"></a>

## PlainProps::UE::FPropertyWriter::operator <<

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 684 · function

```
FArchive & PlainProps::UE::FPropertyWriter::operator <<(FSoftObjectPtr & Value)
```

Границы Ctags · строки 684–684

```
684 Вызывает Value.GetUniqueID().SerializePath(*this)
684 Возвращает *this
```

<a id="sym-307870"></a>

## PlainProps::UE::FPropertyWriter::operator <<

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 685 · function

```
FArchive & PlainProps::UE::FPropertyWriter::operator <<(FSoftObjectPath & Value)
```

Границы Ctags · строки 685–685

```
685 Вызывает Value.SerializePath(*this)
685 Возвращает *this
```

<a id="sym-307871"></a>

## PlainProps::UE::FPropertyWriter::GetArchiveName

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 686 · function

```
FString PlainProps::UE::FPropertyWriter::GetArchiveName() const
```

AST · строки 686–686

```
686 Возвращает "FPropertyWriter"
```

<a id="sym-307872"></a>

## PlainProps::UE::FPropertyWriter::WriteValue

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 689 · function

```
FArchive & PlainProps::UE::FPropertyWriter::WriteValue(T Value)
```

Границы Ctags · строки 689–692

```
691 Возвращает *this << Value
```

<a id="sym-307873"></a>

## PlainProps::UE::FPropertyReader::FPropertyReader

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 699 · function

```
PlainProps::UE::FPropertyReader::FPropertyReader(const FArchivedProperties & Out)
```

AST · строки 699–704

```
700 Инициализирует — : FMemoryReader(Out.Data) , Texts(Out.Texts)
703 Вызывает SetPortFlags(RoundtripPortFlags)
```

<a id="sym-307874"></a>

## PlainProps::UE::FPropertyReader::ReadProperties

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 706 · function

```
FORCENOINLINE void PlainProps::UE::FPropertyReader::ReadProperties(UObject * Object,UObject * Defaults)
```

AST · строки 706–712

```
708 Объявляет — UClass* Class = Object->GetClass();
710 Объявляет — UClass* DefaultsClass = Object->HasAnyFlags(RF_ClassDefaultObject) ? Class->GetSuperClass() : Class;
711 Вызывает Class->SerializeTaggedProperties(*this, reinterpret_cast<uint8*>(Object), DefaultsClass, reinterpret_cast<uint8*>(Defaults))
```

<a id="sym-307875"></a>

## PlainProps::UE::FPropertyReader::operator <<

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 714 · function

```
FArchive & PlainProps::UE::FPropertyReader::operator <<(FText & Value)
```

Границы Ctags · строки 714–719

```
716 Объявляет — int32 Idx = ReadValue<int32>();
717 Записывает в Value значение Idx == INDEX_NONE ? FText::GetEmpty() : Texts[Idx]
718 Возвращает *this
```

<a id="sym-307876"></a>

## PlainProps::UE::FPropertyReader::operator <<

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 721 · function

```
FArchive & PlainProps::UE::FPropertyReader::operator <<(FName & Value)
```

Границы Ctags · строки 721–725

```
723 Записывает в Value значение FSensitiveName::FromUnstableInt(ReadValue<FSensitiveName::IntType>()).ToName()
724 Возвращает *this
```

<a id="sym-307877"></a>

## PlainProps::UE::FPropertyReader::operator <<

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 727 · function

```
FArchive & PlainProps::UE::FPropertyReader::operator <<(UObject * & Value)
```

Границы Ctags · строки 727–727

```
727 Записывает в reinterpret_cast<uint64&>(Value) значение ReadValue<uint64>()
727 Возвращает *this
```

<a id="sym-307878"></a>

## PlainProps::UE::FPropertyReader::operator <<

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 728 · function

```
FArchive & PlainProps::UE::FPropertyReader::operator <<(FObjectPtr & Value)
```

Границы Ctags · строки 728–728

```
728 Записывает в reinterpret_cast<uint64&>(Value) значение ReadValue<uint64>()
728 Возвращает *this
```

<a id="sym-307879"></a>

## PlainProps::UE::FPropertyReader::operator <<

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 729 · function

```
FArchive & PlainProps::UE::FPropertyReader::operator <<(FWeakObjectPtr & Value)
```

Границы Ctags · строки 729–729

```
729 Записывает в reinterpret_cast<uint64&>(Value) значение ReadValue<uint64>()
729 Возвращает *this
```

<a id="sym-307880"></a>

## PlainProps::UE::FPropertyReader::operator <<

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 730 · function

```
FArchive & PlainProps::UE::FPropertyReader::operator <<(FLazyObjectPtr & Value)
```

Границы Ctags · строки 730–730

```
730 Вызывает Value.ResetWeakPtr()
730 Записывает в Value.GetUniqueID() значение ReadValue<FUniqueObjectGuid>()
730 Возвращает *this
```

<a id="sym-307881"></a>

## PlainProps::UE::FPropertyReader::operator <<

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 731 · function

```
FArchive & PlainProps::UE::FPropertyReader::operator <<(FSoftObjectPtr & Value)
```

Границы Ctags · строки 731–731

```
731 Вызывает Value.ResetWeakPtr()
731 Вызывает Value.GetUniqueID().SerializePath(*this)
731 Возвращает *this
```

<a id="sym-307882"></a>

## PlainProps::UE::FPropertyReader::operator <<

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 732 · function

```
FArchive & PlainProps::UE::FPropertyReader::operator <<(FSoftObjectPath & Value)
```

Границы Ctags · строки 732–732

```
732 Вызывает Value.SerializePath(*this)
732 Возвращает *this
```

<a id="sym-307883"></a>

## PlainProps::UE::FPropertyReader::GetArchiveName

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 733 · function

```
FString PlainProps::UE::FPropertyReader::GetArchiveName() const
```

AST · строки 733–733

```
733 Возвращает "FPropertyReader"
```

<a id="sym-307884"></a>

## PlainProps::UE::FPropertyReader::ReadValue

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 736 · function

```
T PlainProps::UE::FPropertyReader::ReadValue()
```

AST · строки 736–741

```
738 Объявляет — T Out;
739 Операция — *this << Out
740 Возвращает Out
```

<a id="sym-307885"></a>

## PlainProps::UE::FInstance::Init

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 757 · function

```
void PlainProps::UE::FInstance::Init()
```

AST · строки 757–770

```
759 Объявляет — UClass* Class = Orig->GetClass();
760 Вызывает Class->GetDefaultObject(/* create lazily */ true)
761 Записывает в Arch значение Orig->GetArchetype()
762 Вызывает check(Arch != Orig)
764 Если (Arch->GetClass() != Class)
766   Вызывает Arch->GetClass()->GetDefaultObject(/* create lazily */ true)
769 Записывает в Id значение GUE.Names.IndexBindId(IndexStruct(Class))
```

<a id="sym-307886"></a>

## PlainProps::UE::MakeEmptyInstance

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 773 · function

```
UObject * PlainProps::UE::MakeEmptyInstance(UObject * Obj,FName Name)
```

AST · строки 773–793

```
775 Объявляет — FStaticConstructObjectParameters Params(Obj->GetClass());
776 Записывает в Params.Outer значение Obj->GetOuter()
777 Записывает в Params.Name значение Name
778 Записывает в Params.SetFlags значение Obj->GetFlags()
779 Записывает в Params.Template значение Obj->GetArchetype()
780 Записывает в Params.ExternalPackage значение (Params.SetFlags & RF_HasExternalPackage) ? Obj->GetExternalPackage() : nullptr
781 Записывает в Params.bAssumeTemplateIsArchetype значение true
782 Записывает в Params.bCopyTransientsFromClassDefaults значение !(Params.SetFlags & RF_ClassDefaultObject)
783 Объявляет — UObject* Result = StaticConstructObject_Internal(Params);
787 Если (Result->GetFName() != Name)
789   Вызывает Result->Rename(*Name.ToString(), nullptr, REN_DontCreateRedirectors | REN_DoNotDirty | REN_NonTransactional)
792 Возвращает Result
```

<a id="sym-307887"></a>

## PlainProps::UE::IncludeClass

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 795 · function

```
bool PlainProps::UE::IncludeClass(UClass * Class)
```

AST · строки 795–828

```
797 Объявляет — static const FName Exclusions[] = { "CitySampleUnrealEdEngine", // Cloning MTAccessDetector crash "GameFeaturePluginStateMachine", // Cloning ensure "WorldSettings", // QAGame // CitySample - Enum value 8 is undeclared in /Script/Engine.ERichCurveTangentMode, illegal value detected in /Script/Engine.RichCurveKey::TangentMode // Enum value 7 is undeclared in /Script/Text3D.EText3DFontStyleFlags, illegal value detected in /Script/Text3DEditor.Text3DEditorFont::FontStyleFlags // FontStyleFlags Monospace | Bold | Italic (7 '\a') UnrealEditor-Text3DEditor.dll!EText3DFontStyleFlags "Text3DEditorFontSubsystem", };
806 Объявляет — static const FName SuperExclusions[] = { "LevelScriptActor" };
808 Если (!!Algo::Find(Exclusions, Class->GetFName()))
810   Возвращает false
814 Объявляет — static constexpr EClassFlags IdoFlags = CLASS_NotPlaceable | CLASS_Hidden | CLASS_HideDropDown;
815 Если (Class->HasAllClassFlags(IdoFlags))
817   Возвращает false
820 Цикл — for (UStruct* Super = Class->GetInheritanceSuper(); Super; Super = Super->GetInheritanceSuper())
822   Если (!!Algo::Find(SuperExclusions, Super->GetFName()))
824     Возвращает false
827 Возвращает true
```

<a id="sym-307888"></a>

## PlainProps::UE::SavePlainProps

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 830 · function

```
FORCENOINLINE void PlainProps::UE::SavePlainProps(FBatchSaver & Batch,TConstArrayView<FInstance> Instances)
```

AST · строки 830–836

```
832 Перебор — for (const FInstance& Instance : Instances)
834   Вызывает Batch.Save(Instance.Id, Instance.Orig, Instance.Arch)
```

<a id="sym-307889"></a>

## PlainProps::UE::LoadPlainProps

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 838 · function

```
FORCENOINLINE void PlainProps::UE::LoadPlainProps(FMemoryBatchLoader & Batch,TConstArrayView<FInstance> Instances)
```

AST · строки 838–844

```
840 Перебор — for (const FInstance& Instance : Instances)
842   Вызывает Batch.Load(Instance.PP)
```

<a id="sym-307890"></a>

## PlainProps::UE::SaveArchive

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 847 · function

```
FORCENOINLINE void PlainProps::UE::SaveArchive(FPropertyWriter & Archive,TConstArrayView<FInstance> Instances)
```

AST · строки 847–854

```
849 Вызывает Archive.SetUseUnversionedPropertySerialization(bUps)
850 Перебор — for (const FInstance& Instance : Instances)
852   Вызывает Archive.WriteProperties(Instance.Orig, Instance.Arch)
```

<a id="sym-307891"></a>

## PlainProps::UE::LoadArchive

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 857 · function

```
FORCENOINLINE void PlainProps::UE::LoadArchive(FPropertyReader & Archive,TConstArrayView<FInstance> Instances)
```

AST · строки 857–864

```
859 Вызывает Archive.SetUseUnversionedPropertySerialization(bUps)
860 Перебор — for (const FInstance& Instance : Instances)
862   Вызывает Archive.ReadProperties(bUps ? Instance.UPS : Instance.TPS, Instance.Arch)
```

<a id="sym-307892"></a>

## PlainProps::UE::FStableNameBatchIds::FStableNameBatchIds

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 874 · function

```
PlainProps::UE::FStableNameBatchIds::FStableNameBatchIds(FSchemaBatchId Batch,TConstArrayView<FSensitiveName> InNames)
```

AST · строки 874–874

```
874 Инициализирует — : FStableBatchIds(Batch), Names(InNames)
874 Пустое тело функции.
```

<a id="sym-307893"></a>

## PlainProps::UE::FStableNameBatchIds::NumNames

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 877 · function

```
uint32 PlainProps::UE::FStableNameBatchIds::NumNames() const
```

AST · строки 877–877

```
877 Возвращает static_cast<uint32>(Names.Num())
```

<a id="sym-307894"></a>

## PlainProps::UE::FStableNameBatchIds::AppendString

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 878 · function

```
void PlainProps::UE::FStableNameBatchIds::AppendString(FUtf8Builder & Out,FNameId Name) const
```

AST · строки 878–878

```
878 Вызывает Names[Name.Idx].AppendString(Out)
```

<a id="sym-307895"></a>

## PlainProps::UE::ParseBatch

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 881 · function

```
FSchemaBatchId PlainProps::UE::ParseBatch(TArray64<uint8> & OutData,TArray<FStructView> & OutObjects,FUtf8StringView MarkupView,EMarkupFormat MarkupFormat=EMarkupFormat::Yaml)
```

AST · строки 881–910

```
888 Выбор ветви — switch (MarkupFormat)
890   Ветка EMarkupFormat::Yaml
890     Вызывает ParseYamlBatch(OutData, MarkupView)
890     Выходит из ближайшего цикла или switch — break;
891   Ветка EMarkupFormat::Json
891     Вызывает ParseJsonBatch(OutData, MarkupView)
891     Выходит из ближайшего цикла или switch — break;
895 Объявляет — FByteReader It(MakeMemoryView(OutData));
896 Объявляет — const uint32 SchemasSize = It.Grab<uint32>();
897 Объявляет — FMemoryView SchemasView = It.GrabSlice(SchemasSize);
898 Объявляет — const FSchemaBatch* Schemas = ValidateSchemas(SchemasView);
899 Объявляет — FSchemaBatchId Batch = MountReadSchemas(Schemas);
902 Цикл с условием — while (uint64 NumBytes = It.GrabVarIntU())
904   Объявляет — FByteReader ObjIt(It.GrabSlice(NumBytes));
905   Объявляет — FStructSchemaId Schema = { ObjIt.Grab<uint32>() };
906   Вызывает OutObjects.Add({ { Schema, Batch }, ObjIt })
909 Возвращает Batch
```

<a id="sym-307896"></a>

## PlainProps::UE::RoundtripText

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 912 · function

```
void PlainProps::UE::RoundtripText(const FBatchIds & BatchIds,TConstArrayView<FStructView> Objects,TConstArrayView<FInstance> Instances,ESchemaFormat Format,FStringView AssetName={},EMarkupFormat MarkupFormat=EMarkupFormat::Yaml)
```

AST · строки 912–984

```
921 Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Printing to PlainProps text using {Format}...", ToString(Format))
922 Объявляет — TUtf8StringBuilder<256> Markup;
923 Вызывает Markup.Reserve(INT_MAX)
924 Выбор ветви — switch (MarkupFormat)
926   Ветка EMarkupFormat::Yaml
926     Вызывает PrintYamlBatch(Markup, BatchIds, Objects)
926     Выходит из ближайшего цикла или switch — break;
927   Ветка EMarkupFormat::Json
927     Вызывает PrintJsonBatch(Markup, BatchIds, Objects)
927     Выходит из ближайшего цикла или switch — break;
929 Объявляет — FUtf8StringView MarkupView = Markup.ToView();
932 Если (AssetName.Len() == 0)
934   Записывает в AssetName значение (Format == ESchemaFormat::InMemoryNames ? TEXTVIEW("DiffTest_InMemoryNames") : TEXTVIEW("DiffTest_StableNames"))
936 Объявляет — const TCHAR* Extension = (MarkupFormat == EMarkupFormat::Yaml) ? TEXT(".yaml") : TEXT(".json");
937 Объявляет — const FString MarkupPath = FPaths::Combine(FPaths::ProjectSavedDir(), TEXT("PlainProps"), AssetName) + Extension;
938 Если (TUniquePtr<FArchive> FileWriter(IFileManager::Get().CreateFileWriter(*MarkupPath)); FileWriter)
940   Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Writing {KB}KB {Format} as {MarkupPath}...", Markup.Len() >> 10, Extension + 1, *MarkupPath)
941   Вызывает FileWriter->Serialize((void*)MarkupView.GetData(), MarkupView.Len())
945 Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Parsing PlainProps text using {Format}...", ToString(Format))
946 Объявляет — TArray64<uint8> Data;
947 Объявляет — TArray<FStructView> ParsedObjects;
948 Объявляет — FSchemaBatchId ParsedBatch = ParseBatch(Data, ParsedObjects, MarkupView, MarkupFormat);
950 Если (Format == ESchemaFormat::StableNames && Instances.Num())
952   Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Diffing PlainProps parsed objects using {Format}...", ToString(Format))
955   Вызывает check(!DiffSchemas(BatchIds.GetBatchId(), ParsedBatch))
958   Вызывает check(Objects.Num() == ParsedObjects.Num())
959   Вызывает check(Objects.Num() == Instances.Num())
960   Объявляет — const int32 NumObjects = FMath::Min(Objects.Num(), ParsedObjects.Num());
961   Объявляет — uint32 NumDiffs = 0;
962   Объявляет — TUtf8StringBuilder<256> Diffs;
963   Цикл — for (int32 I = 0; I < NumObjects; ++I)
965     Объявляет — FStructView In = Objects[I];
966     Объявляет — FStructView Parsed = ParsedObjects[I];
967     Объявляет — FReadDiffPath DiffPath;
968     Если (DiffStruct(In, Parsed, DiffPath))
970       Вызывает PrintDiff(Diffs, BatchIds, DiffPath)
971       Вызывает Diffs.Append(" in ")
972       Вызывает Diffs.Append(Instances[I].PathName)
973       Вызывает Diffs.Append("\n")
974       Операция — ++NumDiffs
977   Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Detected {Diffs} diffs in {Objs} PlainProps parsed objects from {KB}KB {Format} text using StableNames\n{Diffs}", NumDiffs, NumObjects, Markup.Len() >> 10, Extension + 1, Diffs.ToString())
983 Вызывает UnmountReadSchemas(ParsedBatch)
```

<a id="sym-307897"></a>

## PlainProps::UE::FBatchTextRoundtripper::FBatchTextRoundtripper

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 989 · function

```
PlainProps::UE::FBatchTextRoundtripper::FBatchTextRoundtripper(FMemoryView Data,ESchemaFormat InFormat,EMarkupFormat InMarkupFormat)
```

AST · строки 989–1032

```
990 Инициализирует — : Format(InFormat) , MarkupFormat(InMarkupFormat)
993 Объявляет — FByteReader It(Data);
994 Вызывает verify(It.Grab<uint32>() == Magics[0])
997 Если (Format == ESchemaFormat::StableNames)
999   Вызывает ReadStableNames(It)
1003 Вызывает verify(It.Grab<uint32>() == Magics[1])
1004 Вызывает It.SkipAlignmentPadding<uint32>()
1005 Объявляет — const uint32 SchemasSize = It.Grab<uint32>();
1006 Объявляет — FMemoryView SavedSchemasView = It.GrabSlice(SchemasSize);
1007 Объявляет — const FSchemaBatch* SavedSchemas = ValidateSchemas(SavedSchemasView);
1008 Вызывает verify(It.Grab<uint32>() == Magics[2])
1009 Объявляет — FSchemaBatchId Batch = MountReadSchemas(SavedSchemas);
1012 Цикл с условием — while (uint64 NumBytes = It.GrabVarIntU())
1014   Объявляет — FByteReader ObjIt(It.GrabSlice(NumBytes));
1015   Вызывает verify(ObjIt.Grab<uint32>() == Magics[3])
1016   Объявляет — FStructSchemaId Id = { ObjIt.Grab<uint32>() };
1017   Вызывает Objects.Add({ { Id, Batch }, ObjIt })
1020 Вызывает verify(It.Grab<uint32>() == Magics[4])
1021 Вызывает check(!Objects.IsEmpty())
1024 Если (Format == ESchemaFormat::StableNames)
1026   Записывает в BatchIds значение MakeUnique<FStableNameBatchIds>(Batch, Names)
1028 Иначе
1030   Записывает в BatchIds значение MakeUnique<FMemoryBatchIds>(Batch, GUE.Names)
```

<a id="sym-307898"></a>

## PlainProps::UE::FBatchTextRoundtripper::ReadStableNames

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1034 · function

```
void PlainProps::UE::FBatchTextRoundtripper::ReadStableNames(FByteReader & It)
```

AST · строки 1034–1046

```
1036 Объявляет — TConstArrayView<uint8> NameBatch = GrabNumAndArray<uint8>(It);
1037 Объявляет — TConstArrayView<int32> Numbers = GrabNumAndArray<int32>(It);
1038 Объявляет — FMemoryReaderView Ar(NameBatch);
1039 Объявляет — TArray<FDisplayNameEntryId> Entries = LoadNameBatch(Ar);
1040 Вызывает Names.Reserve(Entries.Num())
1041 Вызывает check(Entries.Num() == Numbers.Num())
1042 Цикл — for (int64 Idx = 0, Num = Entries.Num(); Idx < Num; ++Idx)
1044   Вызывает Names.Emplace(Entries[Idx].ToName(Numbers[Idx]))
```

<a id="sym-307899"></a>

## PlainProps::UE::FBatchTextRoundtripper::~FBatchTextRoundtripper

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1048 · function

```
PlainProps::UE::FBatchTextRoundtripper::~FBatchTextRoundtripper()
```

AST · строки 1048–1051

```
1050 Вызывает UnmountReadSchemas(BatchIds->GetBatchId())
```

<a id="sym-307900"></a>

## PlainProps::UE::FBatchTextRoundtripper::RoundtripTextForDiffTest

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1053 · function

```
void PlainProps::UE::FBatchTextRoundtripper::RoundtripTextForDiffTest(TConstArrayView<FInstance> Instances) const
```

Передаёт управление PlainProps::UE::RoundtripText с аргументами *BatchIds, Objects, Instances, Format, {}, MarkupFormat. Сам вызов записан как отдельная инструкция.

AST · строки 1053–1056

```
1055 Вызывает PlainProps::UE::RoundtripText(*BatchIds, Objects, Instances, Format, {}, MarkupFormat)
```

<a id="sym-307901"></a>

## PlainProps::UE::FBatchTextRoundtripper::RoundtripTextForPackage

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1058 · function

```
void PlainProps::UE::FBatchTextRoundtripper::RoundtripTextForPackage(FStringView PackageName) const
```

Передаёт управление PlainProps::UE::RoundtripText с аргументами *BatchIds, Objects, {}, Format, PackageName, MarkupFormat. Сам вызов записан как отдельная инструкция.

AST · строки 1058–1061

```
1060 Вызывает PlainProps::UE::RoundtripText(*BatchIds, Objects, {}, Format, PackageName, MarkupFormat)
```

<a id="sym-307902"></a>

## PlainProps::UE::FBatchTextRoundtripper::PrintPackageToFile

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1063 · function

```
void PlainProps::UE::FBatchTextRoundtripper::PrintPackageToFile(FStringView PackageName) const
```

AST · строки 1063–1082

```
1065 Объявляет — TUtf8StringBuilder<64> Markup;
1066 Вызывает Markup.Reserve(2 << 10)
1067 Выбор ветви — switch (MarkupFormat)
1069   Ветка EMarkupFormat::Yaml
1069     Вызывает PrintYamlBatch(Markup, *BatchIds, Objects)
1069     Выходит из ближайшего цикла или switch — break;
1070   Ветка EMarkupFormat::Json
1070     Вызывает PrintJsonBatch(Markup, *BatchIds, Objects)
1070     Выходит из ближайшего цикла или switch — break;
1072 Объявляет — FUtf8StringView MarkupView = Markup.ToView();
1075 Объявляет — const TCHAR* Extension = (MarkupFormat == EMarkupFormat::Yaml) ? TEXT(".yaml") : TEXT(".json");
1076 Объявляет — const FString Path = FPaths::Combine(FPaths::ProjectSavedDir(), TEXT("PlainProps"), PackageName) + Extension;
1077 Если (TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileWriter(*Path)); Ar)
1079   Вызывает UE_LOGFMT(LogPlainPropsUObject, Log, "Writing {KB}KB {Format} as {Path}...", Markup.Len() >> 10, Extension + 1, *Path)
1080   Вызывает Ar->Serialize((void*)MarkupView.GetData(), MarkupView.Len())
```

<a id="sym-307903"></a>

## PlainProps::UE::FBatchTextRoundtripper::GrabNumAndArray

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1092 · function

```
TConstArrayView<T> PlainProps::UE::FBatchTextRoundtripper::GrabNumAndArray(FByteReader & It)
```

AST · строки 1092–1096

```
1094 Объявляет — uint32 Num = It.Grab<uint32>();
1095 Возвращает MakeArrayView(reinterpret_cast<const T*>(It.GrabBytes(Num * sizeof(T))), Num)
```

<a id="sym-307904"></a>

## PlainProps::UE::DumpUObjectToJsonFile

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1108 · function

```
void PlainProps::UE::DumpUObjectToJsonFile(const UObject * Object)
```

AST · строки 1108–1123

```
1110 Объявляет — EJsonStringifyFlags StringifyFlags = EJsonStringifyFlags::DisableDeltaEncoding | EJsonStringifyFlags::DisableNativeSerializers;
1111 Если (FUtf8String Json(::UE::JsonObjectGraph::Stringify({Object}, {StringifyFlags})); Json.Len())
1113   Объявляет — TStringBuilder<256> JsonPath;
1114   Операция — JsonPath << FPaths::Combine(FPaths::ProjectSavedDir(), TEXT("PlainProps"), Object->GetPackage()->GetName())
1115   Операция — JsonPath << "." << Object->GetName() + ".json"
1117   Вызывает UE_LOGFMT(LogPlainPropsUObject, Log, "Writing {KB}KB json as {JsonPath}...", Json.Len() >> 10, *JsonPath)
1118   Если (TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileWriter(JsonPath.ToString())); Ar)
1120     Вызывает Ar->Serialize((void*)Json.GetCharArray().GetData(), Json.GetCharArray().Num() - 1)
```

<a id="sym-307905"></a>

## PlainProps::UE::FLinkerPropertyBatch::FLinkerPropertyBatch

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1131 · function

```
PlainProps::UE::FLinkerPropertyBatch::FLinkerPropertyBatch(const FLinkerSave & InLinkerSave)
```

AST · строки 1131–1134

```
1132 Инициализирует — : LinkerSave(&InLinkerSave)
1133 Пустое тело функции.
```

<a id="sym-307906"></a>

## PlainProps::UE::FLinkerPropertyBatch::FLinkerPropertyBatch

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1136 · function

```
PlainProps::UE::FLinkerPropertyBatch::FLinkerPropertyBatch(FLinkerLoad & InLinkerLoad)
```

AST · строки 1136–1139

```
1137 Инициализирует — : LinkerLoad(&InLinkerLoad)
1138 Пустое тело функции.
```

<a id="sym-307907"></a>

## PlainProps::UE::FLinkerPropertyBatch::Spec

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1141 · function

```
FSoleMemberSpec PlainProps::UE::FLinkerPropertyBatch::Spec(FName *,FDeclId Id)
```

AST · строки 1141–1144

```
1143 Возвращает {Id, GUE.Members.Id, Specify<uint64>()}
```

<a id="sym-307908"></a>

## PlainProps::UE::FLinkerPropertyBatch::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1146 · function

```
void PlainProps::UE::FLinkerPropertyBatch::Save(FMemberBuilder & Out,FName In,const FSaveContext &)
```

AST · строки 1146–1162

```
1149 Объявляет — int32 Index = LinkerSave->NameIndices.FindRef(In.GetDisplayIndex(), INDEX_NONE);
1150 Объявляет — int32 Number = In.GetNumber();
1151 Объявляет — uint64 Id;
1152 Если (Index == INDEX_NONE)
1154   Вызывает UE_LOGFMT(LogPlainPropsUObject, Warning, "FName '{Name}' has not been harvested during save.", In)
1155   Записывает в Id значение 6666666
1157 Иначе
1159   Записывает в Id значение ((uint64(Number) << 32) | Index)
1161 Вызывает Out.Add(GUE.Members.Id, Id)
```

<a id="sym-307909"></a>

## PlainProps::UE::FLinkerPropertyBatch::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1164 · function

```
void PlainProps::UE::FLinkerPropertyBatch::Load(FName & Out,FStructLoadView In)
```

AST · строки 1164–1180

```
1166 Объявляет — uint64 Id;
1167 Вызывает LoadSole<uint64>(&Id, In)
1168 Если (Id != 6666666)
1170   Объявляет — int32 Index = Id & 0xFFFFFFFF;
1171   Объявляет — int32 Number = Id >> 32;
1172   Объявляет — FNameEntryId Entry = LinkerLoad->NameMap[Index];
1173   Объявляет — FName Name = FName::CreateFromDisplayId(Entry, Number);
1174   Записывает в Out значение Name
1176 Иначе
1178   Записывает в Out значение FName()
```

<a id="sym-307910"></a>

## PlainProps::UE::FLinkerPropertyBatch::Spec

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1182 · function

```
FSoleMemberSpec PlainProps::UE::FLinkerPropertyBatch::Spec(FText *,FDeclId Id)
```

AST · строки 1182–1185

```
1184 Возвращает {Id, GUE.Members.Id, Specify<int32>()}
```

<a id="sym-307911"></a>

## PlainProps::UE::FLinkerPropertyBatch::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1187 · function

```
void PlainProps::UE::FLinkerPropertyBatch::Save(FMemberBuilder & Out,const FText & In,const FSaveContext &)
```

AST · строки 1187–1191

```
1189 Вызывает Out.Add(GUE.Members.Id, Texts.Num())
1190 Вызывает Texts.Add(In)
```

<a id="sym-307912"></a>

## PlainProps::UE::FLinkerPropertyBatch::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1193 · function

```
void PlainProps::UE::FLinkerPropertyBatch::Load(FText & Out,FStructLoadView In) const
```

AST · строки 1193–1196

```
1195 Записывает в Out значение Texts[LoadSole<int32>(In)]
```

<a id="sym-307913"></a>

## PlainProps::UE::FLinkerPropertyBatch::Spec

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1198 · function

```
FSoleMemberSpec PlainProps::UE::FLinkerPropertyBatch::Spec(FObjectHandle *,FDeclId Id)
```

AST · строки 1198–1201

```
1200 Возвращает {Id, GUE.Members.Id, Specify<int32>()}
```

<a id="sym-307914"></a>

## PlainProps::UE::FLinkerPropertyBatch::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1203 · function

```
void PlainProps::UE::FLinkerPropertyBatch::Save(FMemberBuilder & Out,const FObjectHandle & In,const FSaveContext &)
```

AST · строки 1203–1218

```
1206 Объявляет — UObject* Object = FObjectPtr(In).Get();
1207 Объявляет — FPackageIndex Index = LinkerSave->ObjectIndicesMap.FindRef(Object);
1208 Объявляет — int32 Idx = *reinterpret_cast<int32*>(&Index);
1209 Если (Object && Index.IsNull())
1211   Если (!LinkerSave->IsUnsaveable(Object))
1213     Вызывает UE_LOGFMT(LogPlainPropsUObject, Warning, "UObject '{Object}' reference has not been harvested during save.", Object->GetFullName())
1214     Записывает в Idx значение 9999999
1217 Вызывает Out.Add(GUE.Members.Id, Idx)
```

<a id="sym-307915"></a>

## PlainProps::UE::FLinkerPropertyBatch::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1220 · function

```
void PlainProps::UE::FLinkerPropertyBatch::Load(FObjectHandle & Out,FStructLoadView In)
```

AST · строки 1220–1243

```
1222 Объявляет — int32 Idx;
1223 Вызывает LoadSole<int32>(&Idx, In)
1224 Записывает в Idx значение (Idx == 9999999) ? 0 : Idx
1225 Объявляет — FPackageIndex PackageIdx = *reinterpret_cast<FPackageIndex*>(&Idx);
1226 Если (PackageIdx.IsImport())
1228   Объявляет — UObject* Object = LinkerLoad->ImportMap[PackageIdx.ToImport()].XObject;
1229   Записывает в Object значение Object ? Object : LinkerLoad->ResolveResource(PackageIdx)
1230   Записывает в Out значение ::UE::CoreUObject::Private::MakeObjectHandle(Object)
1232 Иначе
1232   Если (PackageIdx.IsExport())
1234     Объявляет — UObject* Object = LinkerLoad->ExportMap[PackageIdx.ToExport()].Object;
1235     Записывает в Object значение Object ? Object : LinkerLoad->ResolveResource(PackageIdx)
1236     Записывает в Out значение ::UE::CoreUObject::Private::MakeObjectHandle(Object)
1238   Иначе
1240     Вызывает check(PackageIdx.IsNull())
1241     Записывает в Out значение FObjectHandle()
```

<a id="sym-307916"></a>

## PlainProps::UE::FLinkerPropertyBatch::Spec

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1245 · function

```
FSoleMemberSpec PlainProps::UE::FLinkerPropertyBatch::Spec(FWeakObjectPtr *,FDeclId Id)
```

AST · строки 1245–1248

```
1247 Возвращает {Id, GUE.Members.Id, Specify<int32>()}
```

<a id="sym-307917"></a>

## PlainProps::UE::FLinkerPropertyBatch::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1250 · function

```
void PlainProps::UE::FLinkerPropertyBatch::Save(FMemberBuilder & Out,const FWeakObjectPtr & In,const FSaveContext & Ctx)
```

AST · строки 1250–1254

```
1252 Объявляет — UObject* Object = In.Get(true);
1253 Вызывает Save(Out, ::UE::CoreUObject::Private::MakeObjectHandle(Object), Ctx)
```

<a id="sym-307918"></a>

## PlainProps::UE::FLinkerPropertyBatch::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1256 · function

```
void PlainProps::UE::FLinkerPropertyBatch::Load(FWeakObjectPtr & Out,FStructLoadView In)
```

AST · строки 1256–1261

```
1258 Объявляет — FObjectHandle Handle;
1259 Вызывает Load(Handle, In)
1260 Записывает в Out значение ::UE::CoreUObject::Private::ResolveObjectHandle(Handle)
```

<a id="sym-307919"></a>

## PlainProps::UE::FLinkerPropertyBatch::Spec

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1263 · function

```
FSoleMemberSpec PlainProps::UE::FLinkerPropertyBatch::Spec(FSoftObjectPath *,FDeclId Id)
```

AST · строки 1263–1266

```
1265 Возвращает {Id, GUE.Members.Id, Specify<int32>()}
```

<a id="sym-307920"></a>

## PlainProps::UE::FLinkerPropertyBatch::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1268 · function

```
void PlainProps::UE::FLinkerPropertyBatch::Save(FMemberBuilder & Out,const FSoftObjectPath & In,const FSaveContext & Ctx)
```

AST · строки 1268–1277

```
1271 Объявляет — int32 Idx = LinkerSave->SoftObjectPathIndices.FindRef(In, INDEX_NONE);
1272 Если (Idx == INDEX_NONE)
1274   Вызывает UE_LOGFMT(LogPlainPropsUObject, Warning, "SoftObjectPath {Path} is not mapped.", In)
1276 Вызывает Out.Add(GUE.Members.Id, Idx)
```

<a id="sym-307921"></a>

## PlainProps::UE::FLinkerPropertyBatch::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1279 · function

```
void PlainProps::UE::FLinkerPropertyBatch::Load(FSoftObjectPath & Out,FStructLoadView In)
```

AST · строки 1279–1292

```
1281 Объявляет — int32 Idx;
1282 Вызывает LoadSole<int32>(&Idx, In)
1283 Если (Idx != INDEX_NONE)
1285   Вызывает check(Idx < LinkerLoad->SoftObjectPathList.Num())
1286   Записывает в Out значение LinkerLoad->SoftObjectPathList[Idx]
1288 Иначе
1290   Вызывает Out.Reset()
```

<a id="sym-307922"></a>

## PlainProps::UE::FLinkerPropertyBatch::Spec

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1294 · function

```
FSoleMemberSpec PlainProps::UE::FLinkerPropertyBatch::Spec(FSoftObjectPtr *,FDeclId Id)
```

AST · строки 1294–1297

```
1296 Возвращает Spec((FSoftObjectPath*)nullptr, Id)
```

<a id="sym-307923"></a>

## PlainProps::UE::FLinkerPropertyBatch::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1299 · function

```
void PlainProps::UE::FLinkerPropertyBatch::Save(FMemberBuilder & Out,const FSoftObjectPtr & In,const FSaveContext & Ctx)
```

AST · строки 1299–1302

```
1301 Возвращает Save(Out, In.ToSoftObjectPath(), Ctx)
```

<a id="sym-307924"></a>

## PlainProps::UE::FLinkerPropertyBatch::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1304 · function

```
void PlainProps::UE::FLinkerPropertyBatch::Load(FSoftObjectPtr & Out,FStructLoadView In)
```

AST · строки 1304–1309

```
1306 Объявляет — FSoftObjectPath Temp;
1307 Вызывает Load(Temp, In)
1308 Записывает в Out значение Temp
```

<a id="sym-307925"></a>

## PlainProps::UE::FLinkerPropertyBatch::Spec

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1311 · function

```
FSoleMemberSpec PlainProps::UE::FLinkerPropertyBatch::Spec(FLazyObjectPtr *,FDeclId Id)
```

AST · строки 1311–1314

```
1313 Возвращает {Id, GUE.Members.Id, FMemberSpec(GUE.Structs.Guid)}
```

<a id="sym-307926"></a>

## PlainProps::UE::FLinkerPropertyBatch::Save

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1316 · function

```
void PlainProps::UE::FLinkerPropertyBatch::Save(FMemberBuilder & Out,const FLazyObjectPtr & In,const FSaveContext & Ctx)
```

AST · строки 1316–1320

```
1318 Объявляет — FBuiltStruct* Guid = SaveStruct(&In.GetUniqueID(), GUE.Structs.Guid, Ctx);
1319 Вызывает Out.AddStruct(GUE.Members.Id, GUE.Structs.Guid, Guid)
```

<a id="sym-307927"></a>

## PlainProps::UE::FLinkerPropertyBatch::Load

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1322 · function

```
void PlainProps::UE::FLinkerPropertyBatch::Load(FLazyObjectPtr & Out,FStructLoadView In)
```

AST · строки 1322–1326

```
1324 Вызывает Out.ResetWeakPtr()
1325 Вызывает LoadSoleStruct(&Out.GetUniqueID(), In)
```

<a id="sym-307928"></a>

## PlainProps::UE::FLinkerPropertyBatch::GrabTexts

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1328 · function

```
TArray<FText> & PlainProps::UE::FLinkerPropertyBatch::GrabTexts()
```

Границы Ctags · строки 1328–1328

```
1328 Возвращает Texts
```

<a id="sym-307929"></a>

## PlainProps::UE::FLinkerPropertyBatch::GiveTexts

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1329 · function

```
void PlainProps::UE::FLinkerPropertyBatch::GiveTexts(TArray<FText> && InTexts)
```

AST · строки 1329–1329

```
1329 Записывает в Texts значение MoveTemp(InTexts)
```

<a id="sym-307930"></a>

## PlainProps::UE::FLinkerPropertyBindings::FLinkerPropertyBindings

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1344 · function

```
PlainProps::UE::FLinkerPropertyBindings::FLinkerPropertyBindings(FLinkerPropertyBatch & Batch,const FCustomBindings & Underlay)
```

AST · строки 1344–1349

```
1345 Инициализирует — : TCustomPropertyBindings<FLinkerPropertyBatch>(Batch, Underlay) , SoftObjectPath(Batch)
1348 Вызывает Bind(GUE.Structs.SoftObjectPath, SoftObjectPath)
```

<a id="sym-307931"></a>

## PlainProps::UE::PinPackage

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1354 · function

```
UPackage * PlainProps::UE::PinPackage(UPackage * Package)
```

AST · строки 1354–1366

```
1356 Если (Package)
1358   Вызывает Package->AddRef()
1359   Вызывает ForEachObjectWithPackage(Package, [](UObject* Obj) { Obj->AddRef(); return true; })
1365 Возвращает Package
```

<a id="sym-307932"></a>

## PlainProps::UE::PinPackage::__anon8c1628600202

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1360 · function

```
PlainProps::UE::PinPackage::__anon8c1628600202(UObject* Obj)
```

Лямбда AST · строки 1360–1363

```
1359 Захват лямбды — []
1361 Вызывает Obj->AddRef()
1362 Возвращает true
```

<a id="sym-307933"></a>

## PlainProps::UE::UnpinPackage

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1368 · function

```
UPackage * PlainProps::UE::UnpinPackage(UPackage * Package)
```

AST · строки 1368–1380

```
1370 Если (Package)
1372   Вызывает Package->ReleaseRef()
1373   Вызывает ForEachObjectWithPackage(Package, [](UObject* Obj) { Obj->ReleaseRef(); return true; })
1379 Возвращает Package
```

<a id="sym-307934"></a>

## PlainProps::UE::UnpinPackage::__anon8c1628600302

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1374 · function

```
PlainProps::UE::UnpinPackage::__anon8c1628600302(UObject* Obj)
```

Лямбда AST · строки 1374–1377

```
1373 Захват лямбды — []
1375 Вызывает Obj->ReleaseRef()
1376 Возвращает true
```

<a id="sym-307935"></a>

## PlainProps::UE::GetPackageSaveFilename

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1382 · function

```
FString PlainProps::UE::GetPackageSaveFilename(UPackage * Package)
```

AST · строки 1382–1387

```
1384 Объявляет — const FString& Extension = Package->ContainsMap() ? FPackageName::GetMapPackageExtension() : FPackageName::GetAssetPackageExtension();
1385 Объявляет — FString SaveFilename = FPaths::Combine(*FPaths::ProjectSavedDir(), TEXT("PlainProps"), Package->GetName() + Extension);
1386 Возвращает SaveFilename
```

<a id="sym-307936"></a>

## PlainProps::UE::FPlainPropsLinkerSandbox::FMountedLinker::FMountedLinker

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1406 · function

```
PlainProps::UE::FPlainPropsLinkerSandbox::FMountedLinker::FMountedLinker(const FSavedPackage & Saved,FName InPackageName)
```

AST · строки 1406–1414

```
1407 Инициализирует — : PackageName(InPackageName) , PackagePath(Saved.PackagePath) , Package(NewObject<UPackage>(/*Outer*/nullptr, PackageName)) , LinkerReader(new FLargeMemoryReader(static_cast<const uint8*>(Saved.PackageData.GetData()), Saved.PackageData.GetSize(), ELargeMemoryReaderFlags::Persistent, PackageName)) , LinkerLoad(FLinkerLoad::CreateLinker(FUObjectThreadContext::Get().GetSerializeContext(), Package, Saved.PackagePath, LoadFlags, LinkerReader))
1413 Вызывает check(LinkerLoad->GetLoader_Unsafe() == LinkerReader)
```

<a id="sym-307937"></a>

## PlainProps::UE::FPlainPropsLinkerSandbox::FMountedLinker::~FMountedLinker

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1416 · function

```
PlainProps::UE::FPlainPropsLinkerSandbox::FMountedLinker::~FMountedLinker()
```

Передаёт управление ResetLoaders с аргументами Package. Сам вызов записан как отдельная инструкция.

AST · строки 1416–1420

```
1419 Вызывает ResetLoaders(Package)
```

<a id="sym-307938"></a>

## PlainProps::UE::FPlainPropsLinkerSandbox::FMountedLinkerBatch::FMountedLinkerBatch

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1431 · function

```
PlainProps::UE::FPlainPropsLinkerSandbox::FMountedLinkerBatch::FMountedLinkerBatch(const FSavedPackage & Saved,FName InPackageName)
```

AST · строки 1431–1440

```
1432 Инициализирует — : MountedLinker(Saved, InPackageName) , Properties(*MountedLinker.LinkerLoad) , Customs(Properties, GUE.Customs) , BatchView(MakeMemoryView(Saved.PlainPropsData)) , RemapPackageName(FSensitiveName(Saved.PackageName), FSensitiveName(InPackageName)) , BatchLoader(Customs.Overlay, BatchView, RemapPackageName)
1439 Вызывает Properties.GiveTexts(CopyTemp(Saved.Texts))
```

<a id="sym-307939"></a>

## PlainProps::UE::FPlainPropsLinkerSandbox::FPackageStoreBackend::AddPackage

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1460 · function

```
void PlainProps::UE::FPlainPropsLinkerSandbox::FPackageStoreBackend::AddPackage(FName PackageName,const FPackagePath & PackagePath)
```

AST · строки 1460–1463

```
1462 Вызывает Packages.Add(PackagePath.GetPackageFName(), { PackageName, PackagePath.GetHeaderExtension() })
```

<a id="sym-307940"></a>

## PlainProps::UE::FPlainPropsLinkerSandbox::FPackageStoreBackend::ClearPackages

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1465 · function

```
void PlainProps::UE::FPlainPropsLinkerSandbox::FPackageStoreBackend::ClearPackages()
```

Передаёт управление Packages.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1465–1468

```
1467 Вызывает Packages.Reset()
```

<a id="sym-307941"></a>

## PlainProps::UE::FPlainPropsLinkerSandbox::FPackageStoreBackend::GetSupportedLoaders

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1470 · function

```
EPackageLoader PlainProps::UE::FPlainPropsLinkerSandbox::FPackageStoreBackend::GetSupportedLoaders()
```

AST · строки 1470–1473

```
1472 Возвращает EPackageLoader::LinkerLoad
```

<a id="sym-307942"></a>

## PlainProps::UE::FPlainPropsLinkerSandbox::FPackageStoreBackend::OnMounted

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1475 · function

```
void PlainProps::UE::FPlainPropsLinkerSandbox::FPackageStoreBackend::OnMounted(TSharedRef<const FPackageStoreBackendContext>)
```

AST · строки 1475–1475

```
1475 Пустое тело функции.
```

<a id="sym-307943"></a>

## PlainProps::UE::FPlainPropsLinkerSandbox::FPackageStoreBackend::BeginRead

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1476 · function

```
void PlainProps::UE::FPlainPropsLinkerSandbox::FPackageStoreBackend::BeginRead()
```

AST · строки 1476–1476

```
1476 Пустое тело функции.
```

<a id="sym-307944"></a>

## PlainProps::UE::FPlainPropsLinkerSandbox::FPackageStoreBackend::EndRead

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1477 · function

```
void PlainProps::UE::FPlainPropsLinkerSandbox::FPackageStoreBackend::EndRead()
```

AST · строки 1477–1477

```
1477 Пустое тело функции.
```

<a id="sym-307945"></a>

## PlainProps::UE::FPlainPropsLinkerSandbox::FPackageStoreBackend::GetPackageStoreEntry

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1479 · function

```
EPackageStoreEntryStatus PlainProps::UE::FPlainPropsLinkerSandbox::FPackageStoreBackend::GetPackageStoreEntry(FPackageId PackageId,FName PackageName,FPackageStoreEntry & OutEntry)
```

AST · строки 1479–1491

```
1481 Если (const FEntry* Entry = Packages.Find(PackageName))
1483   Записывает в OutEntry.LoaderType значение EPackageLoader::LinkerLoad
1484   Записывает в OutEntry.PackageExtension значение Entry->Extension
1485   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1486     Записывает в OutEntry.LinkerLoadCaseCorrectedPackageName значение Entry->PackageName
1488   Возвращает EPackageStoreEntryStatus::Ok
1490 Возвращает EPackageStoreEntryStatus::Missing
```

<a id="sym-307946"></a>

## PlainProps::UE::FPlainPropsLinkerSandbox::FPackageStoreBackend::GetPackageRedirectInfo

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1493 · function

```
bool PlainProps::UE::FPlainPropsLinkerSandbox::FPackageStoreBackend::GetPackageRedirectInfo(FPackageId,FName &,FPackageId &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1493–1496

```
1495 Возвращает false
```

<a id="sym-307947"></a>

## PlainProps::UE::FPlainPropsLinkerSandbox::OnBlueprintCDOCompiled

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1506 · function

```
void PlainProps::UE::FPlainPropsLinkerSandbox::OnBlueprintCDOCompiled(UObject * InObject,const FObjectPostCDOCompiledContext &)
```

AST · строки 1506–1510

```
1508 Объявляет — const UClass* Class = InObject->GetClass();
1509 Вызывает PendingClasses.AddUnique(Class)
```

<a id="sym-307948"></a>

## PlainProps::UE::FPlainPropsLinkerSandbox::SavePlainProps

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1513 · function

```
void PlainProps::UE::FPlainPropsLinkerSandbox::SavePlainProps(const FLinkerSave & LinkerSave)
```

AST с фрагментами · строки 1513–1568

```
1515 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SavePlainProps)
1516 Объявляет — FName PackageName = LinkerSave.LinkerRoot->GetFName();
1518 Вызывает UE_LOGFMT(LogPlainPropsUObject, Log, " Saving PlainProps for {PackageName}...", PackageName)
1519 Объявляет — FLinkerPropertyBatch Properties(LinkerSave);
1520 Объявляет — FLinkerPropertyBindings Customs(Properties, GUE.Customs);
1521 Объявляет — FBatchSaver BatchSaver(Customs.Overlay, LinkerSave.ExportMap.Num());
1522 Перебор — for (const FObjectExport& Export : LinkerSave.ExportMap)
1524   Объявляет — const UStruct* Struct;
1525   Ветка препроцессора — #if PP_OVERRIDE_OBJECT_LOADING
1526     Если ((Struct = Cast<UStruct>(Export.Object)))
1529       Вызывает check(!FOverridableManager::Get().GetOverriddenProperties(Export.Object))
1530       Объявляет — FBindId Id = GUE.Names.IndexBindId(PlainProps::UE::IndexStructMeta(Struct));
1531       Если (GUE.Customs.FindStruct(Id))
1533         Вызывает BatchSaver.SaveMeta(Id, Struct)
1535       Иначе
1537         Вызывает BatchSaver.Skip(Id, Export.Object)
1540     Фрагмент с неоднозначным синтаксисом — else
1543   Записывает в Struct значение SkipEmptyBases(Export.Object->GetClass())
1544   Объявляет — FBindId Id = GUE.Names.IndexBindId(PlainProps::UE::IndexStruct(Struct));
1545   Если (const FOverriddenPropertySet* Overriddes = FOverridableManager::Get().GetOverriddenProperties(Export.Object))
1547     Вызывает BatchSaver.SaveObjectWithOverrides(Id, Export.Object, *Overriddes, Export.Object->GetArchetype())
1549   Иначе
1549     Если (GUE.Schemas.FindStruct(Id))
1551       Вызывает BatchSaver.Save(Id, Export.Object, Export.Object->GetArchetype())
1553     Иначе
1555       Вызывает BatchSaver.Skip(Id, Export.Object)
1559 Объявляет — TArray64<uint8> StableData = BatchSaver.Write();
1561 Объявляет — FSavedPackage& SavedPackage = SavedPackages.FindOrAdd(PackageName);
1562 Записывает в SavedPackage.PackageName значение PackageName
1563 Записывает в SavedPackage.PackagePath значение !LinkerSave.LinkerRoot->GetLoadedPath().IsEmpty() ? LinkerSave.LinkerRoot->GetLoadedPath() : FPackagePath::FromLocalPath(GetPackageSaveFilename(LinkerSave.LinkerRoot))
1566 Записывает в SavedPackage.PlainPropsData значение MoveTemp(StableData)
1567 Записывает в SavedPackage.Texts значение Properties.GrabTexts()
```

<a id="sym-307949"></a>

## PlainProps::UE::FPlainPropsLinkerSandbox::SavePackageToMemory

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1570 · function

```
void PlainProps::UE::FPlainPropsLinkerSandbox::SavePackageToMemory(const FLinkerSave & LinkerSave,uint8 * Data,int64 Size)
```

AST · строки 1570–1575

```
1572 Объявляет — FName PackageName = LinkerSave.LinkerRoot->GetFName();
1573 Объявляет — FSavedPackage& SavedPackage = SavedPackages.FindChecked(PackageName);
1574 Записывает в SavedPackage.PackageData значение FSharedBuffer::TakeOwnership(Data, Size, FMemory::Free)
```

<a id="sym-307950"></a>

## PlainProps::UE::FPlainPropsLinkerSandbox::OpenPackageReader

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1577 · function

```
bool PlainProps::UE::FPlainPropsLinkerSandbox::OpenPackageReader(const FPackagePath & PackagePath,FArchive * & Ar)
```

AST · строки 1577–1586

```
1579 Объявляет — FName PackageName = PackagePath.GetPackageFName();
1580 Если (FSavedPackage* SavedData = SavedPackages.Find(PackageName))
1582   Записывает в Ar значение new FLargeMemoryReader(static_cast<const uint8*>(SavedData->PackageData.GetData()), SavedData->PackageData.GetSize(), ELargeMemoryReaderFlags::Persistent, PackageName)
1583   Возвращает true
1585 Возвращает false
```

<a id="sym-307951"></a>

## PlainProps::UE::FPlainPropsLinkerSandbox::MountBaselinePackage

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1588 · function

```
UPackage * PlainProps::UE::FPlainPropsLinkerSandbox::MountBaselinePackage(FName PackageName,bool bClone)
```

AST · строки 1588–1605

```
1590 Если (FSavedPackage* SavedData = SavedPackages.Find(PackageName))
1592   Объявляет — FName NewPackageName = PackageName;
1593   Если (bClone)
1595     Записывает в NewPackageName значение *WriteToString<256>("/CloneBaseline", PackageName)
1597   Вызывает UE_LOGFMT(LogPlainPropsUObject, Log, " Mounting baseline for {Package}...", NewPackageName)
1598   Объявляет — TUniquePtr<FMountedLinker> MountedInstance(new FMountedLinker(*SavedData, NewPackageName));
1599   Объявляет — UPackage* Out = MountedInstance->Package;
1600   Вызывает MountedBaselinePackages.Emplace(NewPackageName, MoveTemp(MountedInstance))
1601   Вызывает PackageStoreBackend->AddPackage(NewPackageName, SavedData->PackagePath)
1602   Возвращает Out
1604 Возвращает nullptr
```

<a id="sym-307952"></a>

## PlainProps::UE::FPlainPropsLinkerSandbox::MountPlainPropsPackage

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1607 · function

```
UPackage * PlainProps::UE::FPlainPropsLinkerSandbox::MountPlainPropsPackage(FName PackageName,bool bClone)
```

AST · строки 1607–1624

```
1609 Если (FSavedPackage* SavedData = SavedPackages.Find(PackageName))
1611   Объявляет — FName NewPackageName = PackageName;
1612   Если (bClone)
1614     Записывает в NewPackageName значение *WriteToString<256>("/ClonePlainProps", PackageName)
1616   Вызывает UE_LOGFMT(LogPlainPropsUObject, Log, " Mounting plainprops for {Package}...", NewPackageName)
1617   Объявляет — TUniquePtr<FMountedLinkerBatch> MountedInstance(new FMountedLinkerBatch(*SavedData, NewPackageName));
1618   Объявляет — UPackage* Out = MountedInstance->MountedLinker.Package;
1619   Вызывает MountedPlainpropsPackages.Add(NewPackageName, MoveTemp(MountedInstance))
1620   Вызывает PackageStoreBackend->AddPackage(NewPackageName, SavedData->PackagePath)
1621   Возвращает Out
1623 Возвращает nullptr
```

<a id="sym-307953"></a>

## PlainProps::UE::FPlainPropsLinkerSandbox::Initialize

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1626 · function

```
void PlainProps::UE::FPlainPropsLinkerSandbox::Initialize(uint32 NumPackages)
```

AST · строки 1626–1634

```
1628 Вызывает SavedPackages.Reserve(NumPackages)
1629 Вызывает MountedBaselinePackages.Reserve(NumPackages)
1630 Вызывает MountedPlainpropsPackages.Reserve(NumPackages)
1632 Записывает в PackageStoreBackend значение MakeShared<FPackageStoreBackend>()
1633 Вызывает FPackageStore::Get().Mount(PackageStoreBackend.ToSharedRef(), /*Priority=*/10)
```

<a id="sym-307954"></a>

## PlainProps::UE::FPlainPropsLinkerSandbox::Shutdown

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1636 · function

```
void PlainProps::UE::FPlainPropsLinkerSandbox::Shutdown()
```

AST · строки 1636–1642

```
1638 Вызывает MountedBaselinePackages.Empty()
1639 Вызывает MountedPlainpropsPackages.Empty()
1640 Вызывает SavedPackages.Empty()
1641 Вызывает PackageStoreBackend->ClearPackages()
```

<a id="sym-307955"></a>

## PlainProps::UE::FPlainPropsLinkerSandbox::LoadBaselinePackage

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1644 · function

```
UPackage * PlainProps::UE::FPlainPropsLinkerSandbox::LoadBaselinePackage(UPackage * Package)
```

AST · строки 1644–1654

```
1646 Если (TUniquePtr<FMountedLinker>* MountedLinkerPtr = MountedBaselinePackages.Find(Package->GetFName()))
1648   Объявляет — FMountedLinker& MountedLinker = **MountedLinkerPtr;
1650   Вызывает UE_LOGFMT(LogPlainPropsUObject, Log, " Loading baseline for {Package}...", MountedLinker.PackageName)
1651   Возвращает LoadPackage(MountedLinker.Package, MountedLinker.PackagePath, LoadFlags)
1653 Возвращает nullptr
```

<a id="sym-307956"></a>

## PlainProps::UE::FPlainPropsLinkerSandbox::LoadPlainPropsPackage

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1656 · function

```
UPackage * PlainProps::UE::FPlainPropsLinkerSandbox::LoadPlainPropsPackage(UPackage * Package)
```

AST · строки 1656–1667

```
1658 Если (TUniquePtr<FMountedLinkerBatch>* LinkerBatchPtr = MountedPlainpropsPackages.Find(Package->GetFName()))
1660   Объявляет — FMountedLinkerBatch& LinkerBatch = **LinkerBatchPtr;
1662   Вызывает UE_LOGFMT(LogPlainPropsUObject, Log, " Loading PlainProps for {Package}...", LinkerBatch.MountedLinker.PackageName)
1663   Возвращает LoadPackage(LinkerBatch.MountedLinker.Package, LinkerBatch.MountedLinker.PackagePath, LoadFlags)
1666 Возвращает nullptr
```

<a id="sym-307957"></a>

## PlainProps::UE::FPlainPropsLinkerSandbox::RoundtripToTextFromMemory

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1669 · function

```
void PlainProps::UE::FPlainPropsLinkerSandbox::RoundtripToTextFromMemory(FName PackageName,EMarkupFormat MarkupFormat)
```

AST · строки 1669–1676

```
1671 Если (FSavedPackage* SavedData = SavedPackages.Find(PackageName))
1673   Объявляет — FBatchTextRoundtripper StableBatch(MakeMemoryView(SavedData->PlainPropsData), ESchemaFormat::StableNames, MarkupFormat);
1674   Вызывает StableBatch.RoundtripTextForPackage(PackageName.ToString())
```

<a id="sym-307958"></a>

## PlainProps::UE::FPlainPropsLinkerSandbox::PrintPackageToFile

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1678 · function

```
void PlainProps::UE::FPlainPropsLinkerSandbox::PrintPackageToFile(FName PackageName,EMarkupFormat MarkupFormat)
```

AST · строки 1678–1685

```
1680 Если (FSavedPackage* SavedData = SavedPackages.Find(PackageName))
1682   Объявляет — FBatchTextRoundtripper StableBatch(MakeMemoryView(SavedData->PlainPropsData), ESchemaFormat::StableNames, MarkupFormat);
1683   Вызывает StableBatch.PrintPackageToFile(PackageName.ToString())
```

<a id="sym-307959"></a>

## PlainProps::UE::FPlainPropsLinkerSandbox::LoadObject

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1687 · function

```
bool PlainProps::UE::FPlainPropsLinkerSandbox::LoadObject(UObject * Object,FArchive & Ar)
```

AST с фрагментами · строки 1687–1777

```
1689 Если (!Ar.IsLoading() || !Ar.IsPersistent() || Ar.HasAnyPortFlags(PPF_Duplicate|PPF_DuplicateForPIE))
1691   Возвращает false
1694 Объявляет — FName PackageName = Object->GetPackage()->GetFName();
1695 Объявляет — TUniquePtr<FMountedLinkerBatch>* LinkerBatchPtr = MountedPlainpropsPackages.Find(PackageName);
1696 Вызывает check(LinkerBatchPtr)
1697 Объявляет — FMountedLinkerBatch& LinkerBatch = **LinkerBatchPtr;
1699 Объявляет — FPersistentBatchLoader& BatchLoader = LinkerBatch.BatchLoader;
1700 Объявляет — FLinkerLoad* LinkerLoad = LinkerBatch.MountedLinker.LinkerLoad;
1701 Вызывает check(LinkerLoad == Object->GetLinker())
1703 Объявляет — FUObjectSerializeContext* SerializeContext = FUObjectThreadContext::Get().GetSerializeContext();
1704 Вызывает check(Object == SerializeContext->SerializedObject)
1706 Объявляет — const int32 ExportIndex = Object->GetLinkerIndex();
1707 Объявляет — const FObjectExport& Export = LinkerLoad->ExportMap[ExportIndex];
1708 Вызывает check(Export.Object == Object)
1710 Если (PendingClasses.Num())
1713   Перебор — for (const UClass* Class : PendingClasses)
1715     Объявляет — FBindId Id = GUE.Names.IndexBindId(PlainProps::UE::IndexStruct(Class));
1716     Если (GUE.Schemas.FindStruct(Id))
1718       Вызывает UE_LOGFMT(LogPlainPropsUObject, Log, " Re-binding compiled blueprint class {BindId}", GUE.Debug.Print(Id))
1719       Вызывает GUE.Schemas.DropStruct(Id)
1720       Вызывает GUE.Metadatas.DropMetadata(Id)
1722     Иначе
1724       Вызывает UE_LOGFMT(LogPlainPropsUObject, Log, " Binding compiled blueprint class {BindId}", GUE.Debug.Print(Id))
1726     Вызывает UE::BindStruct(Id, Class)
1728   Вызывает PendingClasses.Reset()
1733 Если (Object->HasAllFlags(RF_ClassDefaultObject))
1735   Объявляет — UClass* Class = Object->GetClass();
1736   Если (!Class->HasAllClassFlags(CLASS_Native))
1738     Объявляет — FBindId Id = GUE.Names.IndexBindId(PlainProps::UE::IndexStruct(Class));
1739     Вызывает UE_LOGFMT(LogPlainPropsUObject, Log, " Binding loaded dynamic class {BindId} for loading CDO {CDO}", GUE.Debug.Print(Id), *Object->GetPathName())
1741     Вызывает check(!GUE.Schemas.FindStruct(Id))
1742     Вызывает UE::BindStruct(Id, Class)
1746 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(LoadPlainProps)
1748 Если (FOverriddenPropertySet* Overrides = FOverridableManager::Get().GetOverriddenProperties(Object))
1750   Объявляет — FScopeRestoreOverrides RestoreScope(Overrides);
1752   Вызывает BatchLoader.LoadObject(Object, ExportIndex)
1754   Вызывает BatchLoader.RestoreObjectOverrides(Object, ExportIndex, *Overrides)
1756 Иначе
1758   Вызывает BatchLoader.LoadObject(Object, ExportIndex)
1763 Если (GSerializePropertiesOverride && !GSerializeObjectOverride)
1765   Ветка препроцессора — #if WITH_EDITOR
1766     Объявляет — const int32 Pos = Ar.Tell();
1767     Вызывает check(Pos == SerializeContext->SerializedObjectScriptStartOffset)
1768     Объявляет — const int32 ScriptSerializationSize = Export.ScriptSerializationEndOffset - Export.ScriptSerializationStartOffset;
1769     Вызывает check(ScriptSerializationSize >= 0)
1770     Вызывает Ar.Seek(Pos + ScriptSerializationSize)
1771     Ветка препроцессора — #else
1773       Вызывает unimplemented()
1776 Возвращает true
```

<a id="sym-307960"></a>

## PlainProps::UE::FPlainPropsLinkerSandbox::LoadProperties

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1779 · function

```
bool PlainProps::UE::FPlainPropsLinkerSandbox::LoadProperties(FStructuredArchive::FSlot & Slot,uint8 * Data)
```

AST · строки 1779–1788

```
1781 Объявляет — FArchive& Ar = Slot.GetUnderlyingArchive();
1782 Если (!LoadObject((UObject*)Data, Ar))
1784   Возвращает false
1787 Возвращает true
```

<a id="sym-307961"></a>

## PlainProps::UE::GetSavePackageFilename

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1801 · function

```
FString PlainProps::UE::GetSavePackageFilename(UPackage * Package)
```

AST · строки 1801–1805

```
1803 Объявляет — const FString& Extension = Package->ContainsMap() ? FPackageName::GetMapPackageExtension() : FPackageName::GetAssetPackageExtension();
1804 Возвращает FPaths::Combine(*FPaths::ProjectSavedDir(), TEXT("PlainProps"), Package->GetName() + Extension)
```

<a id="sym-307962"></a>

## PlainProps::UE::IsNativeCDO

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1807 · function

```
bool PlainProps::UE::IsNativeCDO(UObject * Object)
```

AST · строки 1807–1810

```
1809 Возвращает Object->HasAllFlags(RF_ClassDefaultObject) && Object->GetClass()->HasAllClassFlags(CLASS_Native)
```

<a id="sym-307963"></a>

## PlainProps::UE::Flatten

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1814 · function

```
FDiffSet PlainProps::UE::Flatten(const FDiffTree & DiffTree)
```

AST · строки 1814–1847

```
1816 Объявляет — FDiffSet DiffSet;
1818 Объявляет — FDiffPath CurrentPath;
1819 Вызывает CurrentPath.Reserve(DiffTree.Num())
1821 Цикл — for (int32 N = DiffTree.Num() - 1; N >= 0; --N)
1823   Объявляет — FDiffNode Node = DiffTree[N];
1825   Объявляет — int32 PrecedingSibling = Node.PrecedingSibling;
1828   Записывает в Node.PrecedingSibling значение INDEX_NONE
1829   Вызывает CurrentPath.Add(Node)
1831   Объявляет — bool bHasPrecedingSibling = (PrecedingSibling != INDEX_NONE);
1834   Если ((N == 0) || bHasPrecedingSibling)
1836     Вызывает DiffSet.Add(CurrentPath)
1838     Если (bHasPrecedingSibling)
1841       Вызывает CurrentPath.Pop()
1846 Возвращает DiffSet
```

<a id="sym-307964"></a>

## PlainProps::UE::RoundtripViaPlainBatch

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1849 · function

```
int32 PlainProps::UE::RoundtripViaPlainBatch(TConstArrayView<UObject * > Objects,ERoundtrip Options)
```

AST · строки 1849–2137

```
1851 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RoundtripViaPlainBatch)
1853 Объявляет — TArray<FInstance> Instances;
1854 Если (Objects.Num())
1856   Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Gathering UObjects in Assets...")
1857   Перебор — for (UObject* Object : Objects)
1859     Если (Object->IsA<UPackage>())
1861       Вызывает ForEachObjectWithPackage(Object->GetPackage(), [&Instances](UObject* Obj) { UClass* Class = Obj->GetClass(); if (ShouldBind(Class) && IncludeClass(Class)) { Instances.Emplace(Obj->GetPathName(), Obj); } return true; })
1871     Иначе
1873       Вызывает Instances.Emplace(Object->GetPathName(), Object)
1877 Иначе
1879   Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Gathering all non-empty UObjects...")
1880   Объявляет — static constexpr EObjectFlags SkipFlags = RF_MirroredGarbage | RF_InheritableComponentTemplate;
1881   Цикл — for (TObjectIterator<UObject> It(SkipFlags); It; ++It)
1883     Объявляет — UObject* Object = *It;
1884     Объявляет — UClass* Class = Object->GetClass();
1885     Если (ShouldBind(Class) && IncludeClass(Class) && !IsNativeCDO(Object))
1887       Вызывает Instances.Emplace(Object->GetPathName(), Object)
1892 Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Sorting {Num} UObjects ...", Instances.Num())
1893 Вызывает Algo::Sort(Instances, [](const FInstance& A, const FInstance& B) { return FPlatformString::Strcmp(*A.PathName, *B.PathName) < 0; })
1899 Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Cloning {Num} UObjects up to 4 times...", Instances.Num())
1900 Перебор — for (FInstance& Instance : Instances)
1902   Вызывает Instance.Init()
1904 Вызывает FlushAsyncLoading()
1906 Перебор — for (FInstance& Instance : Instances)
1908   Объявляет — uint32 N = 1 + &Instance - Instances.GetData();
1909   Записывает в Instance.Base значение Instance.Arch ? MakeEmptyInstance(Instance.Orig, FName("Base", N)) : nullptr
1910   Если (EnumHasAnyFlags(Options, ERoundtrip::PP))
1912     Записывает в Instance.PP значение MakeEmptyInstance(Instance.Orig, FName("PP", N))
1914   Если (EnumHasAnyFlags(Options, ERoundtrip::TPS))
1916     Записывает в Instance.TPS значение MakeEmptyInstance(Instance.Orig, FName("TPS", N))
1918   Если (EnumHasAnyFlags(Options, ERoundtrip::UPS))
1920     Записывает в Instance.UPS значение MakeEmptyInstance(Instance.Orig, FName("UPS", N))
1923   Вызывает check(!Instance.PP || (Instance.PP != Instance.Base))
1924   Вызывает check(!Instance.TPS || (Instance.TPS != Instance.Base))
1925   Вызывает check(!Instance.UPS || (Instance.UPS != Instance.Base))
1928 Объявляет — FMemoryBatch Plain;
1929 Объявляет — TCustomPropertyBindings<FMemoryPropertyBatch> Customs(Plain.Properties, GUE.Customs);
1934 Объявляет — FArchivedProperties Tps;
1935 Если (EnumHasAnyFlags(Options, ERoundtrip::TPS))
1937   Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Saving UObjects to TPS archive...")
1938   Объявляет — FPropertyWriter Archive(/* out */ Tps);
1939   Вызывает SaveArchive<false>(Archive, Instances)
1942 Если (EnumHasAnyFlags(Options, ERoundtrip::TPS))
1944   Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Loading UObjects from TPS archive...")
1945   Объявляет — FPropertyReader Archive(Tps);
1946   Вызывает LoadArchive<false>(Archive, Instances)
1949 Объявляет — static const FName SkipClasses[] = { "BodySetup", // Skips some structs due to native FCollisionResponse::operator== "NiagaraScript", "NiagaraNodeFunctionCall", "NiagaraMeshRendererProperties", // FNiagaraTypeDefinition::Serialize resets ClassStructOrEnum };
1954 Объявляет — const EDiffGather GatherMode = EDiffGather::All;
1959 Объявляет — TMap<UObject*, FDiffSet> IgnoreDiffMap;
1961 Если (EnumHasAnyFlags(Options, ERoundtrip::TPS))
1964   Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Diffing UObjects roundtripped via TPS...")
1965   Объявляет — FDiffContext DiffCtx = { {GUE.Schemas, Customs.Overlay }, GatherMode };
1966   Объявляет — TUtf8StringBuilder<256> TpsDiffs;
1967   Объявляет — TArray<int32> TpsDiffIdxs;
1968   Перебор — for (FInstance& Instance : Instances)
1970     Если (Algo::Find(SkipClasses, Instance.Orig->GetClass()->GetFName()))
1972       Переходит к следующей итерации — continue;
1975     Если (DiffStructs(Instance.Orig, Instance.TPS, Instance.Id, /* in-out */ DiffCtx))
1977       Вызывает check(!DiffCtx.Diffs.IsEmpty())
1979       Объявляет — FDiffSet DiffSet = Flatten(DiffCtx.Diffs);
1980       Вызывает check((GatherMode == EDiffGather::All) || (DiffSet.Num() == 1))
1982       Вызывает GTpsDiff.Instances.Add(&Instance)
1983       Вызывает PrintDiffs(/* out */ TpsDiffs, GUE.Names, DiffSet.Array())
1985       Вызывает IgnoreDiffMap.Add(Instance.Orig, MoveTemp(DiffSet))
1987       Вызывает DiffCtx.Reset()
1988       Вызывает TpsDiffs.Append(" in ")
1989       Вызывает TpsDiffs.Append(Instance.Orig->GetFullName())
1990       Вызывает TpsDiffs.Append("\n")
1991       Вызывает TpsDiffIdxs.Add(&Instance - &Instances[0])
2005   Записывает в GTpsDiff.Str значение TpsDiffs.GetData()
2006   Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Detected {Diffs} diffs in {Objs} UObjects saved in a {KB}KB value stream using TPS", TpsDiffIdxs.Num(), Instances.Num(), Tps.Data.NumBytes() / 1024)
2010 Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Saving UObjects to PlainProps with InMemoryNames...")
2012 Объявляет — FBatchSaver Batch(Customs.Overlay, GUObjectArray.GetObjectArrayNum());
2013 Вызывает SavePlainProps(Batch, Instances)
2014 Записывает в Plain.Data значение Batch.Write(/* out */ &Plain.RuntimeIds)
2016 Если (EnumHasAnyFlags(Options, ERoundtrip::TextMemory))
2018   Объявляет — EMarkupFormat MarkupFormat = EnumHasAnyFlags(Options, ERoundtrip::JSON) ? EMarkupFormat::Json : EMarkupFormat::Yaml;
2019   Объявляет — FBatchTextRoundtripper MemoryBatch(MakeMemoryView(Plain.Data), ESchemaFormat::InMemoryNames, MarkupFormat);
2020   Вызывает MemoryBatch.RoundtripTextForDiffTest(Instances)
2022 Если (EnumHasAnyFlags(Options, ERoundtrip::TextStable))
2024   Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Saving UObjects to PlainProps with StableNames...")
2025   Объявляет — TArray64<uint8> StableData = Batch.Write();
2027   Объявляет — EMarkupFormat MarkupFormat = EnumHasAnyFlags(Options, ERoundtrip::JSON) ? EMarkupFormat::Json : EMarkupFormat::Yaml;
2028   Объявляет — FBatchTextRoundtripper StableBatch(MakeMemoryView(StableData), ESchemaFormat::StableNames, MarkupFormat);
2029   Вызывает StableBatch.RoundtripTextForDiffTest(Instances)
2034 Объявляет — uint32 NumPpDiffs = 0;
2035 Если (EnumHasAnyFlags(Options, ERoundtrip::PP))
2037   Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Loading UObjects from PlainProps...")
2038   Объявляет — FMemoryBatchLoader Batch(Customs.Overlay, MakeMemoryView(Plain.Data), Plain.RuntimeIds);
2039   Вызывает LoadPlainProps(Batch, Instances)
2042   Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Diffing UObjects roundtripped via PlainProps...")
2043   Объявляет — FDiffContext DiffCtx = { {GUE.Schemas, Customs.Overlay }, GatherMode };
2044   Объявляет — TUtf8StringBuilder<256> PpDiffPaths;
2046   Перебор — for (FInstance& Instance : Instances)
2048     Если (DiffStructs(Instance.Orig, Instance.PP, Instance.Id, /* in-out */ DiffCtx))
2050       Вызывает check(!DiffCtx.Diffs.IsEmpty())
2052       Объявляет — FDiffSet DiffSet = Flatten(DiffCtx.Diffs);
2053       Вызывает check((GatherMode == EDiffGather::All) || (DiffSet.Num() == 1))
2055       Объявляет — FDiffSet FiltertedDiffs;
2056       Объявляет — const FDiffSet* IgnoreDiffs = IgnoreDiffMap.Find(Instance.Orig);
2057       Если (IgnoreDiffs)
2059         Записывает в FiltertedDiffs значение DiffSet.Difference(*IgnoreDiffs)
2062       Объявляет — FDiffSet& Diffs = IgnoreDiffs ? FiltertedDiffs : DiffSet;
2064       Если (!Diffs.IsEmpty())
2066         Вызывает PpDiffPaths.Append("\n")
2067         Вызывает GPpDiff.Instances.Add(&Instance)
2068         Вызывает PrintDiffs(/* out */ PpDiffPaths, GUE.Names, Diffs.Array())
2071         Вызывает PpDiffPaths.Append(" in ")
2072         Вызывает PpDiffPaths.Append(Instance.Orig->GetFullName())
2073         Операция — ++NumPpDiffs
2076       Вызывает DiffCtx.Reset()
2079   Записывает в GPpDiff.Str значение PpDiffPaths.GetData()
2080   Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Detected {Diffs} diffs in {Objs} UObjects saved in a {KB}KB value stream using PlainProps{DiffText}", NumPpDiffs, Instances.Num(), Plain.Data.NumBytes() / 1024, PpDiffPaths.ToString())
2081   Перебор — for (const FInstance* Instance : GPpDiff.Instances)
2083     Вызывает DumpUObjectToJsonFile(Instance->Orig)
2084     Вызывает DumpUObjectToJsonFile(Instance->PP)
2088 Если (EnumHasAnyFlags(Options, ERoundtrip::UPS))
2090   Объявляет — FArchivedProperties Ups;
2091   Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Saving UObjects to UPS archive...")
2093   Объявляет — FPropertyWriter Archive(/* out */ Ups);
2094   Вызывает SaveArchive<true>(Archive, Instances)
2097   Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Loading UObjects from UPS archive...")
2099   Объявляет — FPropertyReader Archive(Ups);
2100   Вызывает LoadArchive<true>(Archive, Instances)
2104   Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Diffing UObjects roundtripped via UPS...")
2105   Объявляет — FDiffContext DiffCtx = { {GUE.Schemas, Customs.Overlay }, GatherMode };
2106   Объявляет — TUtf8StringBuilder<256> UpsDiffs;
2107   Объявляет — TArray<int32> UpsDiffIdxs;
2108   Перебор — for (FInstance& Instance : Instances)
2110     Если (Algo::Find(SkipClasses, Instance.Orig->GetClass()->GetFName()))
2112       Переходит к следующей итерации — continue;
2115     Если (DiffStructs(Instance.Orig, Instance.UPS, Instance.Id, /* in-out */ DiffCtx))
2117       Вызывает check(!DiffCtx.Diffs.IsEmpty())
2119       Объявляет — FDiffSet DiffSet = Flatten(DiffCtx.Diffs);
2120       Вызывает check((GatherMode == EDiffGather::All) || (DiffSet.Num() == 1))
2122       Вызывает GUpsDiff.Instances.Add(&Instance)
2123       Вызывает PrintDiffs(/* out */ UpsDiffs, GUE.Names, DiffSet.Array())
2125       Вызывает DiffCtx.Reset()
2126       Вызывает UpsDiffs.Append(" in ")
2127       Вызывает UpsDiffs.Append(Instance.Orig->GetFullName())
2128       Вызывает UpsDiffs.Append("\n")
2129       Вызывает UpsDiffIdxs.Add(&Instance - &Instances[0])
2132   Записывает в GUpsDiff.Str значение UpsDiffs.GetData()
2133   Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Detected {Diffs} diffs in {Objs} UObjects saved in a {KB}KB value stream using UPS", UpsDiffIdxs.Num(), Instances.Num(), Ups.Data.NumBytes() / 1024)
2136 Возвращает NumPpDiffs
```

<a id="sym-307965"></a>

## PlainProps::UE::RoundtripViaPlainBatch::__anon8c1628600402

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1862 · function

```
PlainProps::UE::RoundtripViaPlainBatch::__anon8c1628600402(UObject* Obj)
```

Лямбда AST · строки 1862–1869

```
1861 Захват лямбды — [&Instances]
1863 Объявляет — UClass* Class = Obj->GetClass();
1864 Если (ShouldBind(Class) && IncludeClass(Class))
1866   Вызывает Instances.Emplace(Obj->GetPathName(), Obj)
1868 Возвращает true
```

<a id="sym-307966"></a>

## PlainProps::UE::RoundtripViaPlainBatch::__anon8c1628600502

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 1894 · function

```
PlainProps::UE::RoundtripViaPlainBatch::__anon8c1628600502(const FInstance& A, const FInstance& B)
```

Лямбда AST · строки 1894–1896

```
1893 Захват лямбды — []
1895 Возвращает FPlatformString::Strcmp(*A.PathName, *B.PathName) < 0
```

<a id="sym-307967"></a>

## PlainProps::UE::FScopeSaveTestPackage::FScopeSaveTestPackage

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 2144 · function

```
FORCENOINLINE PlainProps::UE::FScopeSaveTestPackage::FScopeSaveTestPackage()
```

AST · строки 2144–2152

```
2146 Объявляет — FSavePackageSettings& SavePackageSettings = FSavePackageSettings::GetDefaultSettings();
2147 Записывает в ExternalWriteExportsFunc значение SavePackageSettings.ExternalWriteExportsFunc
2148 Записывает в ExternalWriteFileFunc значение SavePackageSettings.ExternalWriteFileFunc
2150 Записывает в SavePackageSettings.ExternalWriteExportsFunc значение &FPlainPropsLinkerSandbox::SavePlainProps
2151 Записывает в SavePackageSettings.ExternalWriteFileFunc значение &FPlainPropsLinkerSandbox::SavePackageToMemory
```

<a id="sym-307968"></a>

## PlainProps::UE::FScopeSaveTestPackage::~FScopeSaveTestPackage

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 2154 · function

```
PlainProps::UE::FScopeSaveTestPackage::~FScopeSaveTestPackage()
```

AST · строки 2154–2159

```
2156 Объявляет — FSavePackageSettings& SavePackageSettings = FSavePackageSettings::GetDefaultSettings();
2157 Записывает в SavePackageSettings.ExternalWriteExportsFunc значение ExternalWriteExportsFunc
2158 Записывает в SavePackageSettings.ExternalWriteFileFunc значение ExternalWriteFileFunc
```

<a id="sym-307969"></a>

## PlainProps::UE::FScopeLoadTestPackage::FScopeLoadTestPackage

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 2167 · function

```
PlainProps::UE::FScopeLoadTestPackage::FScopeLoadTestPackage(bool bInPlainProps)
```

AST · строки 2167–2182

```
2168 Инициализирует — : SerializePropertiesFunc(GSerializePropertiesOverride) , SerializeObjectFunc(GSerializeObjectOverride) , LoadFromPackageFileFunc(GLoadFromPackageFileOverride) , bPlainProps(bInPlainProps)
2173 Если (bPlainProps)
2175   Ветка препроцессора — #if PP_OVERRIDE_OBJECT_LOADING
2176     Записывает в GSerializeObjectOverride значение &FPlainPropsLinkerSandbox::LoadObject
2177     Ветка препроцессора — #else
2178       Записывает в GSerializePropertiesOverride значение &FPlainPropsLinkerSandbox::LoadProperties
2181 Записывает в GLoadFromPackageFileOverride значение &FPlainPropsLinkerSandbox::OpenPackageReader
```

<a id="sym-307970"></a>

## PlainProps::UE::FScopeLoadTestPackage::~FScopeLoadTestPackage

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 2184 · function

```
PlainProps::UE::FScopeLoadTestPackage::~FScopeLoadTestPackage()
```

AST · строки 2184–2192

```
2186 Если (bPlainProps)
2188   Записывает в GSerializePropertiesOverride значение SerializePropertiesFunc
2189   Записывает в GSerializeObjectOverride значение SerializeObjectFunc
2191 Записывает в GLoadFromPackageFileOverride значение LoadFromPackageFileFunc
```

<a id="sym-307971"></a>

## PlainProps::UE::FScopeEmptyBase::FScopeEmptyBase

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 2202 · function

```
PlainProps::UE::FScopeEmptyBase::FScopeEmptyBase()
```

AST · строки 2202–2202

```
2202 Пустое тело функции.
```

<a id="sym-307972"></a>

## PlainProps::UE::FScopeEmptyBase::~FScopeEmptyBase

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 2203 · function

```
PlainProps::UE::FScopeEmptyBase::~FScopeEmptyBase()
```

AST · строки 2203–2203

```
2203 Пустое тело функции.
```

<a id="sym-307973"></a>

## PlainProps::UE::FScopeLoadTestPackage::FScopeLoadTestPackage

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 2208 · function

```
PlainProps::UE::FScopeLoadTestPackage::FScopeLoadTestPackage(bool)
```

AST · строки 2208–2208

```
2208 Пустое тело функции.
```

<a id="sym-307974"></a>

## PlainProps::UE::GenerateDroppedPackageName

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 2215 · function

```
FName PlainProps::UE::GenerateDroppedPackageName(FName Name,int32 NewNumber=0)
```

AST · строки 2215–2226

```
2217 Если (NewNumber == 0)
2219   Возвращает MakeUniqueObjectName(nullptr, UPackage::StaticClass(), NAME_TrashedPackage)
2221 Если (Name.GetNumber())
2223   Записывает в Name значение FName(*Name.ToString(), 0)
2225 Возвращает FName(Name, NewNumber)
```

<a id="sym-307975"></a>

## PlainProps::UE::DropPackages

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 2228 · function

```
void PlainProps::UE::DropPackages(TArray<UPackage * > && Packages,FDropPackagesFunc DropPackagesFunc,int32 NewNumber=INDEX_NONE)
```

AST · строки 2228–2249

```
2230 Перебор — for (UPackage* Package : Packages)
2232   Вызывает ForEachObjectWithPackage(Package, [](UObject* Object) { if (const UClass* Class = Cast<UClass>(Object)) { FBindId Id = GUE.Names.IndexBindId(PlainProps::UE::IndexStruct(Class)); if (GUE.Schemas.FindStruct(Id)) { UE_LOGFMT(LogPlainPropsUObject, Log, " Dropping loaded dynamic class {BindId}", GUE.Debug.Print(Id)); GUE.Schemas.DropStruct(Id); GUE.Metadatas.DropMetadata(Id); } } return true; })
2248 Вызывает DropPackagesFunc(MoveTemp(Packages), NewNumber)
```

<a id="sym-307976"></a>

## PlainProps::UE::DropPackages::__anon8c1628600602

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 2233 · function

```
PlainProps::UE::DropPackages::__anon8c1628600602(UObject* Object)
```

Лямбда AST · строки 2233–2245

```
2232 Захват лямбды — []
2234 Если (const UClass* Class = Cast<UClass>(Object))
2236   Объявляет — FBindId Id = GUE.Names.IndexBindId(PlainProps::UE::IndexStruct(Class));
2237   Если (GUE.Schemas.FindStruct(Id))
2239     Вызывает UE_LOGFMT(LogPlainPropsUObject, Log, " Dropping loaded dynamic class {BindId}", GUE.Debug.Print(Id))
2240     Вызывает GUE.Schemas.DropStruct(Id)
2241     Вызывает GUE.Metadatas.DropMetadata(Id)
2244 Возвращает true
```

<a id="sym-307977"></a>

## PlainProps::UE::RoundtripViaLinkerBatch

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 2251 · function

```
int32 PlainProps::UE::RoundtripViaLinkerBatch(TConstArrayView<UObject * > Objects,ERoundtrip Options,const FLinkerDiffFilter & DiffFilter,FDropPackagesFunc DropPackagesFunc)
```

AST · строки 2251–2539

```
2257 Ветка препроцессора — #if PP_WITH_ENGINE_HOOKS
2258   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RoundtripViaLinkerBatch)
2260   Объявляет — TArray<FName> PackageNames;
2261   Объявляет — TArray<UPackage*> SavedPackages;
2262   Объявляет — TArray<UPackage*> BaselinePackages;
2263   Объявляет — TArray<UPackage*> PlainPropsPackages;
2266   Объявляет — TArray<UObject*> AllPackages;
2268   Если (!Objects.Num())
2270     Вызывает GetObjectsOfClass(UPackage::StaticClass(), AllPackages)
2273   Если (Objects.Num())
2275     Перебор — for (UObject* Object : Objects)
2277       Вызывает AllPackages.AddUnique(Object->GetPackage())
2283   Перебор — for (UObject* PackageObj : AllPackages)
2285     Если (!PackageObj->HasAnyFlags(RF_WasLoaded))
2287       Переходит к следующей итерации — continue;
2289     Объявляет — UPackage* Package = Cast<UPackage>(PackageObj);
2290     Если (Package->HasAnyPackageFlags(PKG_CompiledIn))
2292       Переходит к следующей итерации — continue;
2294     Вызывает SavedPackages.Add(Package)
2295     Вызывает PinPackage(Package)
2298   Объявляет — int32 NumPackages = SavedPackages.Num();
2300   Вызывает FPlainPropsLinkerSandbox::Initialize(NumPackages)
2302   Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Saving {SaveNum} packages...", NumPackages)
2305   Объявляет — FScopeSaveTestPackage SaveScope;
2307   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SavePackages)
2308   Цикл — for (TArray<UPackage*>::TIterator It(SavedPackages); It; ++It)
2310     Объявляет — UPackage* Package = *It;
2311     Объявляет — UObject* Asset = Package->FindAssetInPackage();
2312     Объявляет — FSavePackageArgs SaveArgs;
2313     Записывает в SaveArgs.TopLevelFlags значение RF_Standalone
2314     Записывает в SaveArgs.SaveFlags значение SAVE_Async
2316     Если (EnumHasAnyFlags(Options, ERoundtrip::UPS))
2318       Обновляет SaveArgs.SaveFlags операцией |= с SAVE_Unversioned_Properties
2320     Объявляет — FString SaveFilename = GetSavePackageFilename(Package);
2321     Объявляет — FSavePackageResultStruct Result = UPackage::Save(Package, Asset, *SaveFilename, SaveArgs);
2322     Если (Result.Result == ESavePackageResult::Success)
2324       Вызывает PackageNames.Add(Package->GetFName())
2326     Иначе
2328       Вызывает UnpinPackage(Package)
2329       Вызывает It.RemoveCurrent()
2332   Записывает в NumPackages значение SavedPackages.Num()
2335   Перебор — for (UPackage* Package : SavedPackages)
2337     Вызывает UnpinPackage(Package)
2342   Если (EnumHasAnyFlags(Options, ERoundtrip::TextMemory | ERoundtrip::TextStable))
2344     Объявляет — EMarkupFormat MarkupFormat = EnumHasAnyFlags(Options, ERoundtrip::JSON) ? EMarkupFormat::Json : EMarkupFormat::Yaml;
2345     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RoundtripToText)
2346     Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Roundtripping {SaveNum} packages to text...", NumPackages)
2347     Перебор — for (FName PackageName : PackageNames)
2349       Вызывает FPlainPropsLinkerSandbox::RoundtripToTextFromMemory(PackageName, MarkupFormat)
2353   Ветка препроцессора — #if WITH_EDITOR
2354     Вызывает FCoreUObjectDelegates::OnObjectPostCDOCompiled.AddStatic(FPlainPropsLinkerSandbox::OnBlueprintCDOCompiled)
2358   Если (EnumHasAnyFlags(Options, ERoundtrip::PP))
2360     Объявляет — TBitArray<> InstancedSet;
2361     Вызывает InstancedSet.Reserve(NumPackages)
2363     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DropSavedPackages)
2364     Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Dropping {Num} saved packages...", NumPackages)
2365     Вызывает DropPackages(CopyTemp(SavedPackages), DropPackagesFunc)
2368     Перебор — for (FName PackageName : PackageNames)
2370       Вызывает InstancedSet.Add(FindObjectFast<UPackage>(/*Outer*/nullptr, PackageName) != nullptr)
2375     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MountPlainPropsPackages)
2376     Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Mounting {Num} plain props packages...", NumPackages)
2377     Цикл — for (int32 I = 0; I < NumPackages; ++I)
2379       Вызывает PlainPropsPackages.Add(FPlainPropsLinkerSandbox::MountPlainPropsPackage(PackageNames[I], InstancedSet[I]))
2384     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(LoadPlainPropsPackages)
2385     Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Loading {Num} plain props packages...", NumPackages)
2386     Объявляет — FScopeLoadTestPackage LoadScope(/*bPlainProps*/true);
2387     Объявляет — double Start = FPlatformTime::Seconds();
2388     Перебор — for (UPackage* Package : PlainPropsPackages)
2390       Вызывает FPlainPropsLinkerSandbox::LoadPlainPropsPackage(Package)
2392     Вызывает UE_LOGF(LogPlainPropsUObject, Display, "Loaded %d plainprops packages in %.2f s", NumPackages, FPlatformTime::Seconds() - Start)
2397     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DropPlainPropsPackages)
2398     Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Dropping {Num} plain props packages...", NumPackages)
2399     Вызывает DropPackages(CopyTemp(PlainPropsPackages), DropPackagesFunc, 8849)
2403     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MountPlainPropsPackages)
2404     Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Mounting {Num} baseline packages...", NumPackages)
2405     Цикл — for (int32 I = 0; I < NumPackages; ++I)
2407       Вызывает BaselinePackages.Add(FPlainPropsLinkerSandbox::MountBaselinePackage(PackageNames[I], InstancedSet[I]))
2411     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(LoadBaselinePackages)
2412     Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Loading {Num} baseline packages...", NumPackages)
2413     Объявляет — FScopeLoadTestPackage LoadScope(/*bPlainProps*/false);
2414     Объявляет — double Start = FPlatformTime::Seconds();
2415     Перебор — for (UPackage* Package : BaselinePackages)
2417       Вызывает FPlainPropsLinkerSandbox::LoadBaselinePackage(Package)
2419     Вызывает UE_LOGF(LogPlainPropsUObject, Display, "Loaded %d baseline packages in %.2f s", NumPackages, FPlatformTime::Seconds() - Start)
2424     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DropBaselinePackages)
2425     Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Dropping {Num} baseline packages...", NumPackages)
2426     Вызывает DropPackages(CopyTemp(BaselinePackages), DropPackagesFunc, 8848)
2430     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DiffPackages)
2431     Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Diffing {Num} packages...\n", NumPackages)
2433     Объявляет — EParallelForFlags Flags = EParallelForFlags::Unbalanced;
2434     Обновляет Flags операцией |= с FPlatformMisc::IsDebuggerPresent() ? EParallelForFlags::ForceSingleThread : EParallelForFlags::None
2436     Объявляет — FDiffObjectFilter Filter = { DiffFilter.BypassNativeIdenticalStructs, DiffFilter.IgnoreStructs, DiffFilter.IgnorePropertiesForStructs, DiffFilter.IgnorePropertiesForBases, DiffFilter.IgnoreCastFlags, };
2445     Объявляет — std::atomic<uint32> NumDiffs = 0;
2446     Объявляет — std::atomic<uint32> NumIgnored = 0;
2447     Вызывает ParallelFor(TEXT("DiffPackage"), NumPackages, /*MinBatchSize*/1, [&NumDiffs, &NumIgnored, &PackageNames, &BaselinePackages, &PlainPropsPackages, &Filter, Options](int32 I) { FDiffObjectContext Ctx = { BaselinePackages[I], PlainPropsPackages[I], Filter }; { TRACE_CPUPROFILER_EVENT_SCOPE(DiffObjects); DiffObjects(Ctx); } if (Ctx.Diffs.Num()) { TUtf8StringBuilder<2048> Diff; PrintDiff(Diff, Ctx); UE_LOGFMT(LogPlainPropsUObject, Display, ""); UE_LOGFMT(LogPlainPropsUObject, Display, "Detected diff in package {PackageName}:\n{Diff}", PackageNames[I], Diff.ToString()); ++NumDiffs; { TRACE_CPUPROFILER_EVENT_SCOPE(PrintToMarkup); EMarkupFormat MarkupFormat = EnumHasAnyFlags(Options, ERoundtrip::JSON) ? EMarkupFormat::Json : EMarkupFormat::Yaml; FPlainPropsLinkerSandbox::PrintPackageToFile(PackageNames[I], MarkupFormat); } { TRACE_CPUPROFILER_EVENT_SCOPE(DumpToJson); const FDiffObjectNode& RootNode = Ctx.Diffs.Last(); const UObject* A = static_cast<const UObject*>(RootNode.A); const UObject* B = static_cast<const UObject*>(RootNode.B); if (A) { DumpUObjectToJsonFile(A); } if (B) { DumpUObjectToJsonFile(B); } } } else if (Ctx.NumIgnoredDiffs) { ++NumIgnored; } if (Ctx.OverrideDiffs.Num()) { UE_LOGFMT(LogPlainPropsUObject, Display, ""); UE_LOGFMT(LogPlainPropsUObject, Display, "Detected override diff in package {PackageName}", PackageNames[I]); FOverridableManager& OverrideManager = FOverridableManager::Get(); for (FDiffOverride& Diff : Ctx.OverrideDiffs) { const FOverriddenPropertySet* OverridesA = OverrideManager.GetOverriddenProperties(Diff.A); const FOverriddenPropertySet* OverridesB = OverrideManager.GetOverriddenProperties(Diff.B); UE_LOGF(LogPlainPropsUObject, Display, "A: %ls", *Diff.A->GetPathName()); UE_LOGF(LogPlainPropsUObject, Display, "A overrides:"); UE_LOGF(LogPlainPropsUObject, Display, "\n%ls", OverridesA ? *OverridesA->ToDebugString() : TEXT("NULL")); UE_LOGF(LogPlainPropsUObject, Display, "B overrides"); UE_LOGF(LogPlainPropsUObject, Display, "\n%ls", OverridesB ? *OverridesB->ToDebugString() : TEXT("NULL")); } } }, Flags)
2511     Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "")
2512     Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Ignored {NumIgnored} package diff(s) in {Num} package(s)", NumIgnored, NumPackages)
2513     Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Detected {NumDiffs} package diff(s) in {Num} package(s)", NumDiffs, NumPackages)
2517   Вызывает FPersistentBatchLoader::PrintDebugInfo()
2518   Вызывает TRACE_CPUPROFILER_EVENT_FLUSH()
2521   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CollectGarbage)
2522   Вызывает UE_LOGFMT(LogPlainPropsUObject, Log, "Collecting garbage...")
2523   Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
2526   Ветка препроцессора — #if UE_BUILD_DEBUG
2531     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Shutdown)
2532     Объявляет — FScopeLoadTestPackage LoadScope(/*bPlainProps*/false);
2533     Вызывает FPlainPropsLinkerSandbox::Shutdown()
2538 Возвращает 0
```

<a id="sym-307978"></a>

## PlainProps::UE::RoundtripViaLinkerBatch::__anon8c1628600702

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 2449 · function

```
PlainProps::UE::RoundtripViaLinkerBatch::__anon8c1628600702(int32 I)
```

Лямбда AST · строки 2449–2510

```
2448 Захват лямбды — [&NumDiffs, &NumIgnored, &PackageNames, &BaselinePackages, &PlainPropsPackages, &Filter, Options]
2450 Объявляет — FDiffObjectContext Ctx = { BaselinePackages[I], PlainPropsPackages[I], Filter };
2452 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DiffObjects)
2453 Вызывает DiffObjects(Ctx)
2455 Если (Ctx.Diffs.Num())
2457   Объявляет — TUtf8StringBuilder<2048> Diff;
2458   Вызывает PrintDiff(Diff, Ctx)
2459   Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "")
2460   Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Detected diff in package {PackageName}:\n{Diff}", PackageNames[I], Diff.ToString())
2462   Операция — ++NumDiffs
2465   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PrintToMarkup)
2466   Объявляет — EMarkupFormat MarkupFormat = EnumHasAnyFlags(Options, ERoundtrip::JSON) ? EMarkupFormat::Json : EMarkupFormat::Yaml;
2467   Вызывает FPlainPropsLinkerSandbox::PrintPackageToFile(PackageNames[I], MarkupFormat)
2471   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DumpToJson)
2472   Объявляет — const FDiffObjectNode& RootNode = Ctx.Diffs.Last();
2473   Объявляет — const UObject* A = static_cast<const UObject*>(RootNode.A);
2474   Объявляет — const UObject* B = static_cast<const UObject*>(RootNode.B);
2475   Если (A)
2477     Вызывает DumpUObjectToJsonFile(A)
2479   Если (B)
2481     Вызывает DumpUObjectToJsonFile(B)
2485 Иначе
2485   Если (Ctx.NumIgnoredDiffs)
2487     Операция — ++NumIgnored
2490 Если (Ctx.OverrideDiffs.Num())
2492   Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "")
2493   Вызывает UE_LOGFMT(LogPlainPropsUObject, Display, "Detected override diff in package {PackageName}", PackageNames[I])
2496   Объявляет — FOverridableManager& OverrideManager = FOverridableManager::Get();
2498   Перебор — for (FDiffOverride& Diff : Ctx.OverrideDiffs)
2500     Объявляет — const FOverriddenPropertySet* OverridesA = OverrideManager.GetOverriddenProperties(Diff.A);
2501     Объявляет — const FOverriddenPropertySet* OverridesB = OverrideManager.GetOverriddenProperties(Diff.B);
2503     Вызывает UE_LOGF(LogPlainPropsUObject, Display, "A: %ls", *Diff.A->GetPathName())
2504     Вызывает UE_LOGF(LogPlainPropsUObject, Display, "A overrides:")
2505     Вызывает UE_LOGF(LogPlainPropsUObject, Display, "\n%ls", OverridesA ? *OverridesA->ToDebugString() : TEXT("NULL"))
2506     Вызывает UE_LOGF(LogPlainPropsUObject, Display, "B overrides")
2507     Вызывает UE_LOGF(LogPlainPropsUObject, Display, "\n%ls", OverridesB ? *OverridesB->ToDebugString() : TEXT("NULL"))
```

<a id="sym-307979"></a>

## PlainProps::UE::SaveTestPackage

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 2541 · function

```
bool PlainProps::UE::SaveTestPackage(UPackage * Package,const FString & Filename,const FSavePackageArgs & SaveArgs)
```

AST · строки 2541–2578

```
2543 Объявляет — bool bDidSave = false;
2545 Ветка препроцессора — #if PP_WITH_ENGINE_HOOKS
2546   Вызывает check(Package)
2547   Вызывает checkf(SaveArgs.SaveFlags & SAVE_Async, TEXT("Only packages saved to a temporary memory writer are currently supported"))
2549   Объявляет — FScopeSaveTestPackage SaveScope;
2552   Объявляет — FPackagePath PackagePath;
2553   Записывает в PackagePath значение FPackagePath::FromLocalPath(Filename)
2554   Вызывает Package->SetLoadedPath(PackagePath)
2556   Объявляет — const FSavePackageResultStruct SavePackageResult = UPackage::Save(Package, nullptr, *Filename, SaveArgs);
2558   Объявляет — IFileManager& FileManager = IFileManager::Get();
2560   Если (SavePackageResult.IsSuccessful())
2567     Если (TUniquePtr<FArchive> Ar(FileManager.CreateFileWriter(*Filename)); Ar)
2569       Объявляет — uint32 TempData = 0;
2570       Вызывает Ar->Serialize(&TempData, sizeof(TempData))
2574   Записывает в bDidSave значение SavePackageResult.IsSuccessful() && FileManager.FileExists(*Filename)
2577 Возвращает bDidSave
```

<a id="sym-307980"></a>

## PlainProps::UE::LoadTestPackage

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsRoundtripTest.cpp, строка 2580 · function

```
UPackage * PlainProps::UE::LoadTestPackage(const FString & Filename)
```

AST · строки 2580–2594

```
2582 Объявляет — UPackage* Package = nullptr;
2584 Ветка препроцессора — #if PP_WITH_ENGINE_HOOKS
2585   Объявляет — FScopeLoadTestPackage LoadScope(/*bPlainProps*/true);
2587   Объявляет — FName PackageName = FName(*Filename);
2589   Записывает в Package значение FPlainPropsLinkerSandbox::MountPlainPropsPackage(PackageName, /*bClone*/false)
2590   Вызывает FPlainPropsLinkerSandbox::LoadPlainPropsPackage(Package)
2593 Возвращает Package
```

<a id="sym-307981"></a>

## PP_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsSaveOverridable.cpp, строка 13 · prototype

```
FOverriddenPropertyNodeID_Private PP_DEFINE_PRIVATE_MEMBER_PTR(FOverriddenPropertyNodeID,Path,FOverriddenPropertyPath)
```

[Одноимённые определения макроса](macros.md#macro-1648)

<a id="sym-307982"></a>

## PP_DEFINE_PRIVATE_MEMBER_NAMESPACE_BEGIN

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsSaveOverridable.cpp, строка 16 · prototype

```
PP_DEFINE_PRIVATE_MEMBER_NAMESPACE_END () PP_DEFINE_PRIVATE_MEMBER_NAMESPACE_BEGIN(FOverriddenPropertyPath_Private)
```

[Одноимённые определения макроса](macros.md#macro-1647)

<a id="sym-307983"></a>

## PlainProps::UE::GetOverridePropertyName

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsSaveOverridable.cpp, строка 26 · function

```
FName PlainProps::UE::GetOverridePropertyName(const FOverriddenPropertyNode & Override)
```

AST · строки 26–39

```
28 Объявляет — FName Name;
29 Объявляет — const FOverriddenPropertyPath* Path = nullptr;
31 Объявляет — using namespace FOverriddenPropertyNodeID_Private;
32 Записывает в Path значение &(Override.GetNodeID().*_Path)
35 Объявляет — using namespace FOverriddenPropertyPath_Private;
36 Записывает в Name значение Path->IsEmpty() ? FName() : ((*Path).*_Path)[0]
38 Возвращает Name
```

<a id="sym-307984"></a>

## PlainProps::UE::FindSubOverride

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsSaveOverridable.cpp, строка 41 · function

```
const FOverriddenPropertyNode * PlainProps::UE::FindSubOverride(const FOverriddenPropertyNode & Override,FName MemberName)
```

AST · строки 41–52

```
43 Перебор — for (const FOverriddenPropertyNode& SubNode : Override.GetSubPropertyNodes())
45   Объявляет — FName IdName = GetOverridePropertyName(SubNode);
46   Если (IdName == MemberName)
48     Возвращает &SubNode
51 Возвращает nullptr
```

<a id="sym-307985"></a>

## PlainProps::UE::At

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsSaveOverridable.cpp, строка 54 · function

```
const uint8 * PlainProps::UE::At(const void * Ptr,SIZE_T Offset)
```

AST · строки 54–57

```
56 Возвращает static_cast<const uint8*>(Ptr) + Offset
```

<a id="sym-307986"></a>

## PlainProps::UE::IsOverridden

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsSaveOverridable.cpp, строка 59 · function

```
bool PlainProps::UE::IsOverridden(const FOverriddenPropertyNode & Override)
```

AST · строки 59–63

```
61 Объявляет — EOverriddenPropertyOperation Op = Override.GetOperation();
62 Возвращает (Op != EOverriddenPropertyOperation::None) && (Op != EOverriddenPropertyOperation::SubObjectsShadowing)
```

<a id="sym-307987"></a>

## PlainProps::UE::SaveNamedMembers

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsSaveOverridable.cpp, строка 65 · function

```
void PlainProps::UE::SaveNamedMembers(FMemberBuilder & Out,const void * Struct,FMemberVisitor It,TConstArrayView<FMemberId> Names,const FSaveContext & Ctx)
```

AST · строки 65–77

```
67 Перебор — for (FMemberId Name : Names)
69   Выбор ветви — switch (It.PeekKind())
71     Ветка EMemberKind::Leaf
71       Вызывает SaveMember(Out, Struct, Name, Ctx, It.GrabLeaf())
71       Выходит из ближайшего цикла или switch — break;
72     Ветка EMemberKind::Range
72       Вызывает SaveMember(Out, Struct, Name, Ctx, It.GrabRange())
72       Выходит из ближайшего цикла или switch — break;
73     Ветка EMemberKind::Struct
73       Вызывает SaveMember(Out, Struct, Name, Ctx, It.GrabStruct())
73       Выходит из ближайшего цикла или switch — break;
76 Вызывает checkSlow(!It.HasMore())
```

<a id="sym-307988"></a>

## PlainProps::UE::SaveRangeMember

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsSaveOverridable.cpp, строка 79 · function

```
void PlainProps::UE::SaveRangeMember(FMemberBuilder & Out,const void * Struct,FMemberId Name,const FSaveContext & Ctx,FRangeMemberBinding Member)
```

AST · строки 79–82

```
81 Вызывает Out.AddRange(Name, { CreateRangeSchema(Ctx.Scratch, Member), SaveRange(At(Struct, Member.Offset), Member, Ctx) })
```

<a id="sym-307989"></a>

## PlainProps::UE::SaveStructOverrides

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsSaveOverridable.cpp, строка 84 · prototype

```
const FStructDeclaration & PlainProps::UE::SaveStructOverrides(FMemberBuilder & Out,const void * Struct,const FOverriddenPropertyNode & Override,FBaseline Base,FBindId Id,const FSaveContext & Ctx,bool bIsRoot)
```

[Разбор связанной реализации](symbols-0308.md#sym-307993)

<a id="sym-307990"></a>

## PlainProps::UE::SaveStructMember

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsSaveOverridable.cpp, строка 86 · function

```
void PlainProps::UE::SaveStructMember(FMemberBuilder & Out,const void * Struct,const FOverriddenPropertyNode & Override,const void * Default,FMemberId Name,const FSaveContext & Ctx,FStructMemberBinding Member)
```

AST · строки 86–99

```
89 Объявляет — FMemberBuilder TempBuilder;
90 Объявляет — const void* MemberDefault = Default ? At(Default, Member.Offset) : nullptr;
91 Объявляет — const FStructDeclaration& Declaration = SaveStructOverrides(TempBuilder, At(Struct, Member.Offset), Override, MemberDefault, Member.Id, Ctx, false);
93 Объявляет — FBuiltStruct* Result = TempBuilder.IsEmpty() ? nullptr : TempBuilder.BuildAndReset(Ctx.Scratch, Declaration, Ctx.Schemas.GetDebug());
95 Если (Result)
97   Вызывает Out.AddStruct(Name, Member.Id, Result)
```

<a id="sym-307991"></a>

## PlainProps::UE::SaveSchemaBoundStructOverrides

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsSaveOverridable.cpp, строка 101 · function

```
void PlainProps::UE::SaveSchemaBoundStructOverrides(FMemberBuilder & Out,const void * Struct,const FOverriddenPropertyNode & Override,FBaseline Base,const FSchemaBinding & Schema,FBindId StructId,const FStructDeclaration & Declaration,const FSaveContext & Ctx,bool bIsRoot)
```

AST · строки 101–184

```
105 Объявляет — static FOverriddenPropertyNode DummyReplaceOverride = []() { FOverriddenPropertyNode Node; ResetOverriddenPropertyNode(Node, EOverriddenPropertyOperation::Replace, {}); return Node; }();
112 Объявляет — FMemberVisitor It(Schema);
113 Если (Declaration.Super)
115   Объявляет — FBindId SuperId = It.GrabSuper();
116   Вызывает checkSlow(SuperId == ToOptionalStruct(Declaration.Super))
117   Объявляет — const FStructDeclaration* SuperDecl;
118   Объявляет — const FSchemaBinding& SuperSchema = Ctx.Schemas.GetStruct(SuperId, /* out */ SuperDecl);
119   Вызывает SaveSchemaBoundStructOverrides(Out, Struct, Override, Base.Super(), SuperSchema, SuperId, *SuperDecl, Ctx, bIsRoot)
120   Вызывает Out.BuildSuperStruct(Ctx.Scratch, *SuperDecl, Ctx.Schemas.GetDebug())
124 Если (IsOverridden(Override) || bIsRoot)
126   Если (Declaration.Occupancy == EMemberPresence::AllowSparse)
128     Объявляет — TConstArrayView<EPropertyFlags> MemberFlags = GUE.Metadatas.GetMemberFlags(StructId);
129     Объявляет — TConstArrayView<FMemberId> MemberNames = Declaration.GetMemberOrder();
130     Цикл — for (int32 Index = 0; Index < MemberNames.Num(); ++Index)
132       Объявляет — EPropertyFlags Flags = MemberFlags[Index];
134       Если ((Flags & CPF_ExperimentalNeverOverriden) != 0)
136         Вызывает It.SkipMember()
137         Переходит к следующей итерации — continue;
140       Объявляет — FMemberId Name = MemberNames[Index];
141       Объявляет — const FOverriddenPropertyNode* SubOverride = nullptr;
142       Если ((Flags & CPF_ExperimentalAlwaysOverriden) != 0)
144         Записывает в SubOverride значение &DummyReplaceOverride
146       Иначе
146         Если (Override.GetOperation() == EOverriddenPropertyOperation::Replace)
149           Записывает в SubOverride значение &Override
151         Иначе
153           Объявляет — FName MemberFName = GUE.Names.ResolveName(Name.Id).ToName();
154           Записывает в SubOverride значение FindSubOverride(Override, MemberFName)
157       Если (SubOverride)
162         Объявляет — const void* Default = (SubOverride->GetOperation() == EOverriddenPropertyOperation::Replace) ? nullptr : Base.Get();
165         Выбор ветви — switch (It.PeekKind())
167           Ветка EMemberKind::Leaf
167             Вызывает SaveMember(Out, Struct, Name, Ctx, It.GrabLeaf())
167             Выходит из ближайшего цикла или switch — break;
168           Ветка EMemberKind::Range
168             Вызывает SaveRangeMember(Out, Struct, Name, Ctx, It.GrabRange())
168             Выходит из ближайшего цикла или switch — break;
169           Ветка EMemberKind::Struct
169             Вызывает SaveStructMember(Out, Struct, *SubOverride, Default, Name, Ctx, It.GrabStruct())
169             Выходит из ближайшего цикла или switch — break;
172       Иначе
174         Вызывает It.SkipMember()
177     Вызывает checkSlow(!It.HasMore())
179   Иначе
181     Вызывает SaveNamedMembers(Out, Struct, It, Declaration.GetMemberOrder(), Ctx)
```

<a id="sym-307992"></a>

## PlainProps::UE::SaveSchemaBoundStructOverrides::__anonf2c267970102

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsSaveOverridable.cpp, строка 106 · function

```
PlainProps::UE::SaveSchemaBoundStructOverrides::__anonf2c267970102()
```

Лямбда AST · строки 106–110

```
105 Захват лямбды — []
107 Объявляет — FOverriddenPropertyNode Node;
108 Вызывает ResetOverriddenPropertyNode(Node, EOverriddenPropertyOperation::Replace, {})
109 Возвращает Node
```

<a id="sym-307993"></a>

## PlainProps::UE::SaveStructOverrides

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsSaveOverridable.cpp, строка 186 · function

```
const FStructDeclaration & PlainProps::UE::SaveStructOverrides(FMemberBuilder & Out,const void * Struct,const FOverriddenPropertyNode & Override,FBaseline Base,FBindId Id,const FSaveContext & Ctx,bool bIsRoot)
```

Границы Ctags · строки 186–204

```
189 Объявляет — const FStructDeclaration* Declaration = nullptr;
190 Если (ICustomBinding* Custom = Ctx.Customs.FindStructToSave(Id, /* out */ Declaration))
192   Если (IsOverridden(Override))
194     Вызывает Custom->SaveCustom(Out, Struct, Base, Ctx)
197 Иначе
199   Объявляет — const FSchemaBinding& Schema = Ctx.Schemas.GetStruct(Id, /* out */ Declaration);
200   Вызывает SaveSchemaBoundStructOverrides(Out, Struct, Override, Base, Schema, Id, *Declaration, Ctx, bIsRoot)
203 Возвращает *Declaration
```

<a id="sym-307994"></a>

## PlainProps::UE::SaveStructOverrides

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsSaveOverridable.cpp, строка 206 · function

```
FBuiltStruct * PlainProps::UE::SaveStructOverrides(const void * Struct,const FOverriddenPropertyNode & Override,FBaseline Base,FBindId Id,const FSaveContext & Ctx,bool bIsRoot)
```

AST · строки 206–211

```
208 Объявляет — FMemberBuilder Out;
209 Объявляет — const FStructDeclaration& Declaration = SaveStructOverrides(Out, Struct, Override, Base, Id, Ctx, bIsRoot);
210 Возвращает Out.BuildAndReset(Ctx.Scratch, Declaration, Ctx.Schemas.GetDebug())
```

<a id="sym-307995"></a>

## PlainProps::UE::SaveStructOverrides

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsSaveOverridable.cpp, строка 213 · function

```
FBuiltStruct * PlainProps::UE::SaveStructOverrides(const FOverriddenPropertySet & Overrides,FBaseline Base,FBindId BindId,const FSaveContext & Ctx)
```

AST · строки 213–226

```
216 Объявляет — const FOverriddenPropertySet* PrevOverrides = TlsSaveOverrides;
217 Записывает в TlsSaveOverrides значение &Overrides
219 Объявляет — const FOverriddenPropertyNode& RootOverride = Overrides.GetRootOverriddenPropertyNode();
221 Объявляет — FBuiltStruct* Result = SaveStructOverrides(Overrides.GetOwner(), RootOverride, Base, BindId, Ctx, true);
223 Записывает в TlsSaveOverrides значение PrevOverrides
225 Возвращает Result
```

<a id="sym-307996"></a>

## PlainProps::UE::GetSaveOverrides

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsSaveOverridable.cpp, строка 228 · function

```
const FOverriddenPropertySet * PlainProps::UE::GetSaveOverrides()
```

AST · строки 228–231

```
230 Возвращает TlsSaveOverrides
```

<a id="sym-307997"></a>

## PlainProps::UE::GetOverridePropertyName

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsSaveOverridableInternal.h, строка 17 · prototype

```
FName PlainProps::UE::GetOverridePropertyName(const FOverriddenPropertyNode & Override)
```

[Разбор связанной реализации](symbols-0308.md#sym-307983)

<a id="sym-307998"></a>

## PlainProps::UE::SaveStructOverrides

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsSaveOverridableInternal.h, строка 19 · prototype

```
FBuiltStruct * PlainProps::UE::SaveStructOverrides(const FOverriddenPropertySet & Overrides,FBaseline Base,FBindId BindId,const FSaveContext & Context)
```

[Разбор связанной реализации](symbols-0308.md#sym-307995)

<a id="sym-307999"></a>

## PlainProps::UE::GetSaveOverrides

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsSaveOverridableInternal.h, строка 21 · prototype

```
const FOverriddenPropertySet * PlainProps::UE::GetSaveOverrides()
```

[Разбор связанной реализации](symbols-0308.md#sym-307996)

<a id="sym-308000"></a>

## UE_DEFINE_PRIVATE_MEMBER_PTR

Plugins/Experimental/PlainPropsUObject/Source/Private/PlainPropsUObjectBindings.cpp, строка 50 · prototype

```
UE_DEFINE_PRIVATE_MEMBER_PTR(void (void *)const,GInitPropertyValue,FProperty,InitializeValueInternal)
```

[Одноимённые определения макроса](macros.md#macro-1934)

Комментарий исходника

```
Temp hacks. Long-term either add FProperty getters for ctor/dtor/hash function pointers
and delegate APIs for non-intrusive serialization or integrate PlainProps into Core/CoreUObject
```

