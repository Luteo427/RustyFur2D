# Записи 685001–686000

[По модулям](README.md) · [Предыдущий том](symbols-0685.md) · [Следующий том](symbols-0687.md)

<a id="sym-685001"></a>

## FMetasoundFrontendLiteral::Set

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 358 · function

```
void FMetasoundFrontendLiteral::Set(UObject * InValue)
```

AST · строки 358–365

```
360 Вызывает Empty()
362 Записывает в Type значение EMetasoundFrontendLiteralType::UObject
364 Вызывает AsUObject.Add(InValue)
```

<a id="sym-685002"></a>

## FMetasoundFrontendLiteral::Set

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 367 · function

```
void FMetasoundFrontendLiteral::Set(TArray<UObject * > InValue)
```

AST · строки 367–377

```
369 Записывает в AsNumDefault значение 0
370 Вызывает AsBoolean.Empty()
371 Вызывает AsInteger.Empty()
372 Вызывает AsFloat.Empty()
373 Вызывает AsString.Empty()
375 Записывает в Type значение EMetasoundFrontendLiteralType::UObjectArray
376 Записывает в AsUObject значение MoveTemp(InValue)
```

<a id="sym-685003"></a>

## FMetasoundFrontendLiteral::SetFromLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 379 · function

```
void FMetasoundFrontendLiteral::SetFromLiteral(const Metasound::FLiteral & InLiteral)
```

AST · строки 379–479

```
381 Объявляет — using namespace Metasound;
383 Вызывает Clear()
384 Выбор ветви — switch (InLiteral.GetType())
386   Ветка ELiteralType::None
388     Вызывает Set(FMetasoundFrontendLiteral::FDefault{})
390     Выходит из ближайшего цикла или switch — break;
392   Ветка ELiteralType::Boolean
394     Вызывает Set(InLiteral.Value.Get<bool>())
396     Выходит из ближайшего цикла или switch — break;
398   Ветка ELiteralType::Float
400     Вызывает Set(InLiteral.Value.Get<float>())
402     Выходит из ближайшего цикла или switch — break;
404   Ветка ELiteralType::Integer
406     Вызывает Set(InLiteral.Value.Get<int32>())
408     Выходит из ближайшего цикла или switch — break;
410   Ветка ELiteralType::String
412     Вызывает Set(InLiteral.Value.Get<FString>())
414     Выходит из ближайшего цикла или switch — break;
416   Ветка ELiteralType::UObjectProxy
421     Если (InLiteral.Value.Get<TSharedPtr<Audio::IProxyData>>().IsValid())
423       Вызывает UE_LOGF(LogMetaSound, Error, "Cannot set UObjectProxy from Metasound::FLiteral")
425     Вызывает Set(static_cast<UObject*>(nullptr))
427     Выходит из ближайшего цикла или switch — break;
429   Ветка ELiteralType::NoneArray
431     Объявляет — int32 Num = InLiteral.Value.Get<TArray<FLiteral::FNone>>().Num();
432     Вызывает Set(FMetasoundFrontendLiteral::FDefaultArray{ Num })
434     Выходит из ближайшего цикла или switch — break;
436   Ветка ELiteralType::BooleanArray
438     Вызывает Set(InLiteral.Value.Get<TArray<bool>>())
440     Выходит из ближайшего цикла или switch — break;
442   Ветка ELiteralType::IntegerArray
444     Вызывает Set(InLiteral.Value.Get<TArray<int32>>())
446     Выходит из ближайшего цикла или switch — break;
448   Ветка ELiteralType::FloatArray
450     Вызывает Set(InLiteral.Value.Get<TArray<float>>())
452     Выходит из ближайшего цикла или switch — break;
454   Ветка ELiteralType::StringArray
456     Вызывает Set(InLiteral.Value.Get<TArray<FString>>())
458     Выходит из ближайшего цикла или switch — break;
460   Ветка ELiteralType::UObjectProxyArray
465     Если (!InLiteral.Value.Get<TArray<TSharedPtr<Audio::IProxyData>>>().IsEmpty())
467       Вызывает UE_LOGF(LogMetaSound, Error, "Cannot set UObjectProxy from Metasound::FLiteral")
469     Вызывает Set(TArray<UObject*>())
471     Выходит из ближайшего цикла или switch — break;
473   Ветка ELiteralType::Invalid
474   Ветка default
476     Операция — static_assert(static_cast<int32>(ELiteralType::Invalid) == 12, "Possible missing literal type switch coverage");
```

<a id="sym-685004"></a>

## FMetasoundFrontendLiteral::SetType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 481 · function

```
void FMetasoundFrontendLiteral::SetType(EMetasoundFrontendLiteralType InType)
```

AST · строки 481–570

```
483 Выбор ветви — switch (InType)
485   Ветка EMetasoundFrontendLiteralType::NoneArray
487     Вызывает Set(FDefaultArray())
489     Выходит из ближайшего цикла или switch — break;
491   Ветка EMetasoundFrontendLiteralType::BooleanArray
493     Вызывает Set(TArray<bool>())
495     Выходит из ближайшего цикла или switch — break;
497   Ветка EMetasoundFrontendLiteralType::IntegerArray
499     Вызывает Set(TArray<int32>())
501     Выходит из ближайшего цикла или switch — break;
503   Ветка EMetasoundFrontendLiteralType::FloatArray
505     Вызывает Set(TArray<float>())
507     Выходит из ближайшего цикла или switch — break;
509   Ветка EMetasoundFrontendLiteralType::StringArray
511     Вызывает Set(TArray<FString>())
513     Выходит из ближайшего цикла или switch — break;
515   Ветка EMetasoundFrontendLiteralType::UObjectArray
517     Вызывает Set(TArray<UObject*>())
519     Выходит из ближайшего цикла или switch — break;
521   Ветка EMetasoundFrontendLiteralType::None
523     Вызывает Set(FDefault())
525     Выходит из ближайшего цикла или switch — break;
527   Ветка EMetasoundFrontendLiteralType::Boolean
529     Вызывает Set(false)
531     Выходит из ближайшего цикла или switch — break;
533   Ветка EMetasoundFrontendLiteralType::Integer
535     Вызывает Set(0)
537     Выходит из ближайшего цикла или switch — break;
539   Ветка EMetasoundFrontendLiteralType::Float
541     Вызывает Set(0.f)
543     Выходит из ближайшего цикла или switch — break;
545   Ветка EMetasoundFrontendLiteralType::String
547     Вызывает Set(FString())
549     Выходит из ближайшего цикла или switch — break;
551   Ветка EMetasoundFrontendLiteralType::UObject
553     Вызывает Set(static_cast<UObject*>(nullptr))
555     Выходит из ближайшего цикла или switch — break;
557   Ветка EMetasoundFrontendLiteralType::Invalid
559     Вызывает Set(FDefault())
561     Выходит из ближайшего цикла или switch — break;
563   Ветка default
564   Операция — static_assert(static_cast<int32>(EMetasoundFrontendLiteralType::Invalid) == 12, "Possible missing EMetasoundFrontendLiteralType case coverage");
566   Вызывает checkNoEntry()
568   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-685005"></a>

## FMetasoundFrontendLiteral::TryGet

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 572 · function

```
bool FMetasoundFrontendLiteral::TryGet(UObject * & OutValue) const
```

AST · строки 572–584

```
574 Если (Type == EMetasoundFrontendLiteralType::UObject)
576   Если (ensure(!AsUObject.IsEmpty()))
578     Записывает в OutValue значение AsUObject[0]
579     Возвращает true
583 Возвращает false
```

<a id="sym-685006"></a>

## FMetasoundFrontendLiteral::TryGet

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 586 · function

```
bool FMetasoundFrontendLiteral::TryGet(TArray<UObject * > & OutValue) const
```

AST · строки 586–595

```
588 Если (Type == EMetasoundFrontendLiteralType::UObjectArray)
590   Записывает в OutValue значение AsUObject
591   Возвращает true
594 Возвращает false
```

<a id="sym-685007"></a>

## FMetasoundFrontendLiteral::TryGet

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 597 · function

```
bool FMetasoundFrontendLiteral::TryGet(bool & OutValue) const
```

AST · строки 597–605

```
599 Если (Type == EMetasoundFrontendLiteralType::Boolean)
601   Записывает в OutValue значение AsBoolean[0]
602   Возвращает true
604 Возвращает false
```

<a id="sym-685008"></a>

## FMetasoundFrontendLiteral::TryGet

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 607 · function

```
bool FMetasoundFrontendLiteral::TryGet(TArray<bool> & OutValue) const
```

AST · строки 607–615

```
609 Если (Type == EMetasoundFrontendLiteralType::BooleanArray)
611   Записывает в OutValue значение AsBoolean
612   Возвращает true
614 Возвращает false
```

<a id="sym-685009"></a>

## FMetasoundFrontendLiteral::TryGet

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 617 · function

```
bool FMetasoundFrontendLiteral::TryGet(int32 & OutValue) const
```

AST · строки 617–625

```
619 Если (Type == EMetasoundFrontendLiteralType::Integer)
621   Записывает в OutValue значение AsInteger[0]
622   Возвращает true
624 Возвращает false
```

<a id="sym-685010"></a>

## FMetasoundFrontendLiteral::TryGet

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 627 · function

```
bool FMetasoundFrontendLiteral::TryGet(TArray<int32> & OutValue) const
```

AST · строки 627–635

```
629 Если (Type == EMetasoundFrontendLiteralType::IntegerArray)
631   Записывает в OutValue значение AsInteger
632   Возвращает true
634 Возвращает false
```

<a id="sym-685011"></a>

## FMetasoundFrontendLiteral::TryGet

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 637 · function

```
bool FMetasoundFrontendLiteral::TryGet(float & OutValue) const
```

AST · строки 637–645

```
639 Если (Type == EMetasoundFrontendLiteralType::Float)
641   Записывает в OutValue значение AsFloat[0]
642   Возвращает true
644 Возвращает false
```

<a id="sym-685012"></a>

## FMetasoundFrontendLiteral::TryGet

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 647 · function

```
bool FMetasoundFrontendLiteral::TryGet(TArray<float> & OutValue) const
```

AST · строки 647–655

```
649 Если (Type == EMetasoundFrontendLiteralType::FloatArray)
651   Записывает в OutValue значение AsFloat
652   Возвращает true
654 Возвращает false
```

<a id="sym-685013"></a>

## FMetasoundFrontendLiteral::TryGet

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 657 · function

```
bool FMetasoundFrontendLiteral::TryGet(FString & OutValue) const
```

AST · строки 657–665

```
659 Если (Type == EMetasoundFrontendLiteralType::String)
661   Записывает в OutValue значение AsString[0]
662   Возвращает true
664 Возвращает false
```

<a id="sym-685014"></a>

## FMetasoundFrontendLiteral::TryGet

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 667 · function

```
bool FMetasoundFrontendLiteral::TryGet(TArray<FString> & OutValue) const
```

AST · строки 667–675

```
669 Если (Type == EMetasoundFrontendLiteralType::StringArray)
671   Записывает в OutValue значение AsString
672   Возвращает true
674 Возвращает false
```

<a id="sym-685015"></a>

## FMetasoundFrontendLiteral::ToLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 677 · function

```
Metasound::FLiteral FMetasoundFrontendLiteral::ToLiteral(const FName & InMetasoundDataTypeName,const Metasound::Frontend::IDataTypeRegistry * InDataTypeRegistry,const Metasound::Frontend::FProxyDataCache * InProxyDataCache) const
```

AST · строки 677–746

```
679 Объявляет — using namespace Metasound;
680 Объявляет — using namespace Metasound::Frontend;
682 Если (EMetasoundFrontendLiteralType::UObject == Type)
684   Если (ensure(AsUObject.Num() > 0))
686     Если (InProxyDataCache)
688       Если (const TSharedPtr<Audio::IProxyData>* ProxyData = InProxyDataCache->FindProxy(AsUObject[0]))
690         Возвращает FLiteral(*ProxyData)
692       Иначе
694         Возвращает FLiteral(TSharedPtr<Audio::IProxyData>())
697     Иначе
699       Если (!InDataTypeRegistry)
701         Записывает в InDataTypeRegistry значение &IDataTypeRegistry::Get()
706       Возвращает InDataTypeRegistry->CreateLiteralFromUObject(InMetasoundDataTypeName, AsUObject[0])
710   Возвращает FLiteral(TSharedPtr<Audio::IProxyData>())
712 Иначе
712   Если (EMetasoundFrontendLiteralType::UObjectArray == Type)
714     Если (InProxyDataCache)
716       Объявляет — TArray<TSharedPtr<Audio::IProxyData>> Proxies;
717       Перебор — for (const UObject* Object : AsUObject)
719         Если (const TSharedPtr<Audio::IProxyData>* ProxyData = InProxyDataCache->FindProxy(Object))
721           Вызывает Proxies.Add(*ProxyData)
723         Иначе
725           Вызывает Proxies.Add(TSharedPtr<Audio::IProxyData>())
728       Возвращает FLiteral(Proxies)
730     Иначе
732       Если (!InDataTypeRegistry)
734         Записывает в InDataTypeRegistry значение &IDataTypeRegistry::Get()
738       Возвращает InDataTypeRegistry->CreateLiteralFromUObjectArray(InMetasoundDataTypeName, AsUObject)
741   Иначе
744     Возвращает ToLiteralNoProxy()
```

<a id="sym-685016"></a>

## FMetasoundFrontendLiteral::ToLiteralNoProxy

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 748 · function

```
Metasound::FLiteral FMetasoundFrontendLiteral::ToLiteralNoProxy() const
```

AST · строки 748–803

```
750 Объявляет — using namespace Metasound;
752 Если ((EMetasoundFrontendLiteralType::UObject == Type) || (EMetasoundFrontendLiteralType::UObjectArray == Type))
754   Вызывает UE_LOGF(LogMetaSound, Error, "Cannot convert FMetasoundFrontendLiteral to Metasound::Literal without data type name [Literal:%ls]", *ToString())
755   Возвращает FLiteral::CreateInvalid()
758 Выбор ветви — switch (Type)
760   Ветка EMetasoundFrontendLiteralType::None
761     Возвращает FLiteral(FLiteral::FNone{})
763   Ветка EMetasoundFrontendLiteralType::Boolean
764     Возвращает FLiteral(AsBoolean[0])
766   Ветка EMetasoundFrontendLiteralType::Integer
767     Возвращает FLiteral(AsInteger[0])
769   Ветка EMetasoundFrontendLiteralType::Float
770     Возвращает FLiteral(AsFloat[0])
772   Ветка EMetasoundFrontendLiteralType::String
773     Возвращает FLiteral(AsString[0])
775   Ветка EMetasoundFrontendLiteralType::NoneArray
777     Объявляет — TArray<FLiteral::FNone> Nones;
778     Вызывает Nones.SetNum(AsNumDefault)
779     Возвращает FLiteral(Nones)
782   Ветка EMetasoundFrontendLiteralType::BooleanArray
783     Возвращает FLiteral(AsBoolean)
785   Ветка EMetasoundFrontendLiteralType::IntegerArray
786     Возвращает FLiteral(AsInteger)
788   Ветка EMetasoundFrontendLiteralType::FloatArray
789     Возвращает FLiteral(AsFloat)
791   Ветка EMetasoundFrontendLiteralType::StringArray
792     Возвращает FLiteral(AsString)
794   Ветка EMetasoundFrontendLiteralType::UObject
795   Ветка EMetasoundFrontendLiteralType::UObjectArray
796   Ветка EMetasoundFrontendLiteralType::Invalid
797     Возвращает FLiteral::CreateInvalid()
799   Ветка default
800   Операция — static_assert(static_cast<int32>(EMetasoundFrontendLiteralType::Invalid) == 12, "Possible missing literal type switch coverage");
801   Возвращает FLiteral::CreateInvalid()
```

<a id="sym-685017"></a>

## FMetasoundFrontendLiteral::ToString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 805 · function

```
FString FMetasoundFrontendLiteral::ToString() const
```

AST · строки 805–857

```
807 Объявляет — using namespace Metasound;
808 Объявляет — using namespace MetasoundFrontendLiteralPrivate;
810 Выбор ветви — switch (Type)
812   Ветка EMetasoundFrontendLiteralType::None
813     Возвращает TLiteralValueToString(FLiteral::FNone{})
815   Ветка EMetasoundFrontendLiteralType::Boolean
816     Возвращает TLiteralValueToString(AsBoolean[0])
818   Ветка EMetasoundFrontendLiteralType::Integer
819     Возвращает TLiteralValueToString(AsInteger[0])
821   Ветка EMetasoundFrontendLiteralType::Float
822     Возвращает TLiteralValueToString(AsFloat[0])
824   Ветка EMetasoundFrontendLiteralType::String
825     Возвращает TLiteralValueToString(AsString[0])
827   Ветка EMetasoundFrontendLiteralType::UObject
828     Возвращает TLiteralValueToString(AsUObject[0])
830   Ветка EMetasoundFrontendLiteralType::NoneArray
832     Объявляет — TArray<FLiteral::FNone> Nones;
833     Вызывает Nones.SetNum(AsNumDefault)
834     Возвращает TLiteralValueToString(Nones)
837   Ветка EMetasoundFrontendLiteralType::BooleanArray
838     Возвращает TLiteralValueToString(AsBoolean)
840   Ветка EMetasoundFrontendLiteralType::IntegerArray
841     Возвращает TLiteralValueToString(AsInteger)
843   Ветка EMetasoundFrontendLiteralType::FloatArray
844     Возвращает TLiteralValueToString(AsFloat)
846   Ветка EMetasoundFrontendLiteralType::StringArray
847     Возвращает TLiteralValueToString(AsString)
849   Ветка EMetasoundFrontendLiteralType::UObjectArray
850     Возвращает TLiteralValueToString(AsUObject)
852   Ветка EMetasoundFrontendLiteralType::Invalid
853   Ветка default
854   Операция — static_assert(static_cast<int32>(EMetasoundFrontendLiteralType::Invalid) == 12, "Possible missing literal type switch coverage");
855   Возвращает FString()
```

<a id="sym-685018"></a>

## FMetasoundFrontendLiteral::GetArrayNum

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 859 · function

```
int32 FMetasoundFrontendLiteral::GetArrayNum() const
```

AST · строки 859–894

```
861 Выбор ветви — switch (Type)
863   Ветка EMetasoundFrontendLiteralType::None
864   Ветка EMetasoundFrontendLiteralType::Boolean
865   Ветка EMetasoundFrontendLiteralType::Integer
866   Ветка EMetasoundFrontendLiteralType::Float
867   Ветка EMetasoundFrontendLiteralType::String
868   Ветка EMetasoundFrontendLiteralType::UObject
869     Возвращает INDEX_NONE
871   Ветка EMetasoundFrontendLiteralType::NoneArray
872     Возвращает AsNumDefault
874   Ветка EMetasoundFrontendLiteralType::BooleanArray
875     Возвращает AsBoolean.Num()
877   Ветка EMetasoundFrontendLiteralType::IntegerArray
878     Возвращает AsInteger.Num()
880   Ветка EMetasoundFrontendLiteralType::FloatArray
881     Возвращает AsFloat.Num()
883   Ветка EMetasoundFrontendLiteralType::StringArray
884     Возвращает AsString.Num()
886   Ветка EMetasoundFrontendLiteralType::UObjectArray
887     Возвращает AsUObject.Num()
889   Ветка EMetasoundFrontendLiteralType::Invalid
890   Ветка default
891   Операция — static_assert(static_cast<int32>(EMetasoundFrontendLiteralType::Invalid) == 12, "Possible missing literal type switch coverage");
892   Возвращает INDEX_NONE
```

<a id="sym-685019"></a>

## FMetasoundFrontendLiteral::GetType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 896 · function

```
EMetasoundFrontendLiteralType FMetasoundFrontendLiteral::GetType() const
```

AST · строки 896–899

```
898 Возвращает Type
```

<a id="sym-685020"></a>

## FMetasoundFrontendLiteral::Clear

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 901 · function

```
void FMetasoundFrontendLiteral::Clear()
```

AST · строки 901–906

```
903 Вызывает Empty()
904 Записывает в Type значение EMetasoundFrontendLiteralType::None
905 Записывает в AsNumDefault значение 1
```

<a id="sym-685021"></a>

## FMetasoundFrontendLiteral::GetInvalid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 908 · function

```
FMetasoundFrontendLiteral FMetasoundFrontendLiteral::GetInvalid()
```

AST · строки 908–913

```
910 Объявляет — FMetasoundFrontendLiteral InvalidValue;
911 Записывает в InvalidValue.Type значение EMetasoundFrontendLiteralType::Invalid
912 Возвращает InvalidValue
```

<a id="sym-685022"></a>

## FMetasoundFrontendLiteral::Empty

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 915 · function

```
void FMetasoundFrontendLiteral::Empty()
```

AST · строки 915–923

```
917 Записывает в AsNumDefault значение 0
918 Вызывает AsBoolean.Empty()
919 Вызывает AsInteger.Empty()
920 Вызывает AsFloat.Empty()
921 Вызывает AsString.Empty()
922 Вызывает AsUObject.Empty()
```

<a id="sym-685023"></a>

## Metasound::Frontend::GetMetasoundFrontendLiteralType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 928 · function

```
EMetasoundFrontendLiteralType Metasound::Frontend::GetMetasoundFrontendLiteralType(ELiteralType InLiteralType)
```

AST · строки 928–932

```
930 Операция — static_assert(static_cast<uint8>(EMetasoundFrontendLiteralType::Invalid) == static_cast<uint8>(ELiteralType::Invalid), "Possible literal type enum mismatch");
931 Возвращает static_cast<EMetasoundFrontendLiteralType>(InLiteralType)
```

<a id="sym-685024"></a>

## Metasound::Frontend::GetMetasoundLiteralType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 935 · function

```
ELiteralType Metasound::Frontend::GetMetasoundLiteralType(EMetasoundFrontendLiteralType InLiteralType)
```

AST · строки 935–939

```
937 Операция — static_assert(static_cast<uint8>(EMetasoundFrontendLiteralType::Invalid) == static_cast<uint8>(ELiteralType::Invalid), "Possible literal type enum mismatch");
938 Возвращает static_cast<ELiteralType>(InLiteralType)
```

<a id="sym-685025"></a>

## Metasound::Frontend::RegistrationPrivate::FRegistrationAction::FRegistrationAction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendModuleRegistrationMacros.cpp, строка 17 · function

```
Metasound::Frontend::RegistrationPrivate::FRegistrationAction::FRegistrationAction(FRegistrationAction * & InOutHead,FRegistrationFunction InRegister,FRegistrationFunction InUnregister)
```

AST · строки 17–23

```
18 Инициализирует — : Register(InRegister) , Unregister(InUnregister)
21 Записывает в Next значение InOutHead
22 Записывает в InOutHead значение this
```

<a id="sym-685026"></a>

## Metasound::Frontend::RegistrationPrivate::FRegistrationListBase::RegisterAll

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendModuleRegistrationMacros.cpp, строка 25 · function

```
void Metasound::Frontend::RegistrationPrivate::FRegistrationListBase::RegisterAll(const Metasound::Frontend::FModuleInfo & InOwningModuleInfo,FRegistrationAction * Head)
```

AST с фрагментами · строки 25–42

```
27 Операция — METASOUND_LLM_SCOPE
29 Ветка препроцессора — #if WITH_EDITORONLY_DATA
30   Вызывает UE_LOGF(LogMetaSound, Verbose, "Running registration actions for module %ls in plugin %ls", *InOwningModuleInfo.ModuleName.ToString(), *InOwningModuleInfo.PluginName.ToString())
32 Цикл — for (FRegistrationAction* Action = Head; Action != nullptr; Action = Action->Next)
34   Ветка препроцессора — #if WITH_EDITORONLY_DATA
35     Вызывает UE_LOGF(LogMetaSound, VeryVerbose, "Running Register:%ls for module %ls in plugin %ls", Action->Name, *InOwningModuleInfo.ModuleName.ToString(), *InOwningModuleInfo.PluginName.ToString())
37   Если (Action->Register)
39     Вызывает Action->Register(InOwningModuleInfo)
```

<a id="sym-685027"></a>

## Metasound::Frontend::RegistrationPrivate::FRegistrationListBase::UnregisterAll

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendModuleRegistrationMacros.cpp, строка 44 · function

```
void Metasound::Frontend::RegistrationPrivate::FRegistrationListBase::UnregisterAll(const FModuleInfo & InOwningModuleInfo,FRegistrationAction * Head)
```

AST с фрагментами · строки 44–61

```
46 Операция — METASOUND_LLM_SCOPE
48 Ветка препроцессора — #if WITH_EDITORONLY_DATA
49   Вызывает UE_LOGF(LogMetaSound, Verbose, "Running unregistration actions for module %ls in plugin %ls", *InOwningModuleInfo.ModuleName.ToString(), *InOwningModuleInfo.PluginName.ToString())
51 Цикл — for (FRegistrationAction* Action = Head; Action != nullptr; Action = Action->Next)
53   Ветка препроцессора — #if WITH_EDITORONLY_DATA
54     Вызывает UE_LOGF(LogMetaSound, VeryVerbose, "Running Unregister:%ls for module %ls in plugin %ls", Action->Name, *InOwningModuleInfo.ModuleName.ToString(), *InOwningModuleInfo.PluginName.ToString())
56   Если (Action->Unregister)
58     Вызывает Action->Unregister(InOwningModuleInfo)
```

<a id="sym-685028"></a>

## Metasound::Frontend::RegistrationPrivate::FGlobalRegistrationList::GetHeadAction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendModuleRegistrationMacros.cpp, строка 63 · function

```
FRegistrationAction * & Metasound::Frontend::RegistrationPrivate::FGlobalRegistrationList::GetHeadAction()
```

Границы Ctags · строки 63–67

```
65 Объявляет — static FRegistrationAction* Head = nullptr;
66 Возвращает Head
```

<a id="sym-685029"></a>

## Metasound::Frontend::RegistrationPrivate::FGlobalRegistrationList::RegisterAll

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendModuleRegistrationMacros.cpp, строка 69 · function

```
void Metasound::Frontend::RegistrationPrivate::FGlobalRegistrationList::RegisterAll(const FModuleInfo & InOwningModuleInfo,FRegistrationAction * Head)
```

AST с фрагментами · строки 69–96

```
71 Операция — METASOUND_LLM_SCOPE
73 Ветка препроцессора — #if WITH_EDITORONLY_DATA
74   Вызывает UE_LOGF(LogMetaSound, Verbose, "Running pending registration actions for global registration list")
81 Объявляет — FRegistrationAction* End = GetRegisterTailAction();
83 Цикл — for (FRegistrationAction* Action = Head; (Action != End) && (Action != nullptr); Action = Action->Next)
85   Ветка препроцессора — #if WITH_EDITORONLY_DATA
86     Вызывает UE_LOGF(LogMetaSound, VeryVerbose, "Running Register:%ls for global registration list", Action->Name)
88   Если (Action->Register)
90     Вызывает Action->Register(InOwningModuleInfo)
95 Записывает в GetRegisterTailAction() значение Head
```

<a id="sym-685030"></a>

## Metasound::Frontend::RegistrationPrivate::FGlobalRegistrationList::UnregisterAll

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendModuleRegistrationMacros.cpp, строка 98 · function

```
void Metasound::Frontend::RegistrationPrivate::FGlobalRegistrationList::UnregisterAll(const FModuleInfo & InOwningModuleInfo,FRegistrationAction * Head)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 98–102

```
101 Вызывает checkNoEntry()
```

<a id="sym-685031"></a>

## Metasound::Frontend::RegistrationPrivate::FGlobalRegistrationList::GetRegisterTailAction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendModuleRegistrationMacros.cpp, строка 104 · function

```
FRegistrationAction * & Metasound::Frontend::RegistrationPrivate::FGlobalRegistrationList::GetRegisterTailAction()
```

Границы Ctags · строки 104–108

```
106 Объявляет — static FRegistrationAction* Tail = nullptr;
107 Возвращает Tail
```

<a id="sym-685032"></a>

## Metasound::Frontend::RegistryPrivate::BuildRegistryDocument

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 56 · function

```
TScriptInterface<IMetaSoundDocumentInterface> Metasound::Frontend::RegistryPrivate::BuildRegistryDocument(TScriptInterface<IMetaSoundDocumentInterface> DocumentInterface,bool bAsync)
```

AST · строки 56–110

```
58 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::Frontend::BuildRegistryDocument)
60 Объявляет — UObject* DocObject = DocumentInterface.GetObject();
61 Вызывает check(DocObject)
62 Объявляет — const FMetasoundFrontendDocument& Document = DocumentInterface->GetConstDocument();
64 Ветка препроцессора — #if WITH_EDITOR
65   Записывает в DocumentInterface значение &UMetaSoundBuilderDocument::Create(*DocumentInterface.GetInterface())
66   Объявляет — FMetaSoundFrontendDocumentBuilder Builder(DocumentInterface);
67   Вызывает Builder.TransformTemplateNodes()
68   Возвращает DocumentInterface
69   Ветка препроцессора — #else
70     Объявляет — const bool bIsBuilding = DocumentInterface->IsActivelyBuilding();
71     Объявляет — const bool bForceCopy = bIsBuilding && bAsync;
73     Ветка препроцессора — #if !NO_LOGGING
76       Ветка препроцессора — #if WITH_EDITORONLY_DATA
78         Если (DocObject->IsAsset())
80           Объявляет — const FMetaSoundFrontendDocumentBuilder& OriginalDocBuilder = IDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(DocumentInterface);
81           Объявляет — const bool bContainsTemplateDependency = OriginalDocBuilder.ContainsDependencyOfType(EMetasoundFrontendClassType::Template);
82           Если (bContainsTemplateDependency)
84             Вызывает UE_LOGF(LogMetaSound, Error, "Template node processing disabled but provided asset class at '%ls' to register contains template nodes. Runtime graph will fail to build.", *OriginalDocBuilder.GetDebugName())
92           Если (!bIsBuilding)
94             Объявляет — const FMetasoundFrontendClassName& ClassName = Document.RootGraph.Metadata.GetClassName();
95             Вызывает IDocumentBuilderRegistry::GetChecked().FinishBuilding(ClassName, OriginalDocBuilder.GetHintPath())
101     Если (bForceCopy)
103       Возвращает &UMetaSoundBuilderDocument::Create(*DocumentInterface.GetInterface())
105     Иначе
107       Возвращает DocumentInterface
```

<a id="sym-685033"></a>

## Metasound::Frontend::RegistryPrivate::FDocumentNodeClassRegistryEntry::FDocumentNodeClassRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 116 · function

```
Metasound::Frontend::RegistryPrivate::FDocumentNodeClassRegistryEntry::FDocumentNodeClassRegistryEntry(const FMetasoundFrontendGraphClass & InGraphClass,const TSet<FMetasoundFrontendVersion> & InInterfaces,TSharedPtr<const IGraph> InGraph,FTopLevelAssetPath InAssetPath)
```

AST · строки 116–127

```
121 Инициализирует — : FrontendClass(InGraphClass) , Interfaces(InInterfaces) , Graph(InGraph) , AssetPath(InAssetPath)
126 Вызывает FrontendClass.Metadata.SetType(EMetasoundFrontendClassType::External)
```

<a id="sym-685034"></a>

## Metasound::Frontend::RegistryPrivate::FDocumentNodeClassRegistryEntry::FDocumentNodeClassRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 129 · prototype

```
Metasound::Frontend::RegistryPrivate::FDocumentNodeClassRegistryEntry::FDocumentNodeClassRegistryEntry(const FDocumentNodeClassRegistryEntry &)
```

Явное объявление · строки 129–129

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-685035"></a>

## Metasound::Frontend::RegistryPrivate::FDocumentNodeClassRegistryEntry::~FDocumentNodeClassRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 131 · prototype

```
Metasound::Frontend::RegistryPrivate::FDocumentNodeClassRegistryEntry::~FDocumentNodeClassRegistryEntry()
```

Явное объявление · строки 131–131

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-685036"></a>

## Metasound::Frontend::RegistryPrivate::FDocumentNodeClassRegistryEntry::CreateNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 133 · function

```
TUniquePtr<INode> Metasound::Frontend::RegistryPrivate::FDocumentNodeClassRegistryEntry::CreateNode(FNodeData InNodeData) const
```

AST · строки 133–144

```
135 Если (Graph.IsValid())
137   Возвращает MakeUnique<FGraphNode>(MoveTemp(InNodeData), Graph.ToSharedRef())
139 Иначе
141   Вызывает UE_LOGF(LogMetaSound, Error, "Cannot create MetaSound node from asset %ls due to prior failure to build graph", *AssetPath.ToString())
142   Возвращает TUniquePtr<INode>()
```

<a id="sym-685037"></a>

## Metasound::Frontend::RegistryPrivate::FDocumentNodeClassRegistryEntry::GetFrontendClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 146 · function

```
const FMetasoundFrontendClass & Metasound::Frontend::RegistryPrivate::FDocumentNodeClassRegistryEntry::GetFrontendClass() const
```

Границы Ctags · строки 146–149

```
148 Возвращает FrontendClass
```

<a id="sym-685038"></a>

## Metasound::Frontend::RegistryPrivate::FDocumentNodeClassRegistryEntry::GetImplementedInterfaces

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 151 · function

```
const TSet<FMetasoundFrontendVersion> * Metasound::Frontend::RegistryPrivate::FDocumentNodeClassRegistryEntry::GetImplementedInterfaces() const
```

Применяет унарный оператор & к Interfaces и возвращает результат.

AST · строки 151–154

```
153 Возвращает &Interfaces
```

<a id="sym-685039"></a>

## Metasound::Frontend::RegistryPrivate::FDocumentNodeClassRegistryEntry::GetDefaultVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 156 · function

```
FVertexInterface Metasound::Frontend::RegistryPrivate::FDocumentNodeClassRegistryEntry::GetDefaultVertexInterface() const
```

AST · строки 156–166

```
158 Если (ensure(Graph.IsValid()))
160   Возвращает FVertexInterface(Graph->GetMetadata().DefaultInterface)
162 Иначе
164   Возвращает FVertexInterface()
```

<a id="sym-685040"></a>

## Metasound::Frontend::RegistryPrivate::FDocumentNodeClassRegistryEntry::GetClassInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 168 · function

```
const FClassInterface & Metasound::Frontend::RegistryPrivate::FDocumentNodeClassRegistryEntry::GetClassInterface() const
```

Границы Ctags · строки 168–179

```
170 Если (ensure(Graph.IsValid()))
172   Возвращает Graph->GetMetadata().DefaultInterface
174 Иначе
176   Объявляет — static const FClassInterface EmptyClassInterface;
177   Возвращает EmptyClassInterface
```

<a id="sym-685041"></a>

## Metasound::Frontend::RegistryPrivate::FDocumentNodeClassRegistryEntry::CreateFrontendNodeConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 181 · function

```
TInstancedStruct<FMetaSoundFrontendNodeConfiguration> Metasound::Frontend::RegistryPrivate::FDocumentNodeClassRegistryEntry::CreateFrontendNodeConfiguration() const
```

AST · строки 181–188

```
187 Возвращает TInstancedStruct<FMetaSoundFrontendNodeConfiguration>()
```

<a id="sym-685042"></a>

## Metasound::Frontend::RegistryPrivate::FDocumentNodeClassRegistryEntry::IsCompatibleNodeConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 190 · function

```
bool Metasound::Frontend::RegistryPrivate::FDocumentNodeClassRegistryEntry::IsCompatibleNodeConfiguration(TConstStructView<FMetaSoundFrontendNodeConfiguration> InNodeConfiguration) const
```

AST · строки 190–194

```
193 Возвращает !InNodeConfiguration.IsValid()
```

<a id="sym-685043"></a>

## Metasound::Frontend::INodeTemplateRegistryEntry::GetClassInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 204 · function

```
const FNodeClassInfo & Metasound::Frontend::INodeTemplateRegistryEntry::GetClassInfo() const
```

Возвращает результат FNodeClassInfo::GetInvalid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 204–207

```
206 Возвращает FNodeClassInfo::GetInvalid()
```

<a id="sym-685044"></a>

## Metasound::Frontend::INodeClassRegistryEntry::CreateFrontendNodeConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 210 · function

```
TInstancedStruct<FMetaSoundFrontendNodeConfiguration> Metasound::Frontend::INodeClassRegistryEntry::CreateFrontendNodeConfiguration() const
```

AST · строки 210–222

```
212 Объявляет — static bool bDidWarn = false;
213 Если (!bDidWarn)
215   Вызывает UE_LOGF(LogMetaSound, Warning, "Please implement INodeClassRegistryEntry::CreateFrontendNodeConfiguration for the registry entry class representing node %ls. " "This method will become pure virtual in future releases. Define UE_METASOUND_PURE_VIRTUAL_CREATE_FRONTEND_NODE_EXTENSION in order " "to build with this method as a pure virtual on the interface.", *GetFrontendClass().Metadata.GetClassName().ToString())
221 Возвращает TInstancedStruct<FMetaSoundFrontendNodeConfiguration>()
```

<a id="sym-685045"></a>

## Metasound::Frontend::INodeClassRegistryEntry::GetPluginName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 226 · function

```
FName Metasound::Frontend::INodeClassRegistryEntry::GetPluginName() const
```

Возвращает результат FName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–230

```
229 Возвращает FName()
```

<a id="sym-685046"></a>

## Metasound::Frontend::INodeClassRegistryEntry::GetModuleName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 232 · function

```
FName Metasound::Frontend::INodeClassRegistryEntry::GetModuleName() const
```

Возвращает результат FName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–236

```
235 Возвращает FName()
```

<a id="sym-685047"></a>

## Metasound::Frontend::FNodeClassRegistryTransaction::FNodeClassRegistryTransaction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 239 · function

```
Metasound::Frontend::FNodeClassRegistryTransaction::FNodeClassRegistryTransaction(ETransactionType InType,const FNodeClassInfo & InNodeClassInfo,FNodeClassRegistryTransaction::FTimeType InTimestamp)
```

AST · строки 239–244

```
240 Инициализирует — : Type(InType) , RegistryKey() , Timestamp(InTimestamp)
243 Пустое тело функции.
```

<a id="sym-685048"></a>

## Metasound::Frontend::FNodeClassRegistryTransaction::FNodeClassRegistryTransaction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 246 · function

```
Metasound::Frontend::FNodeClassRegistryTransaction::FNodeClassRegistryTransaction(ETransactionType InType,FNodeClassRegistryKey InRegistryKey,FNodeClassRegistryTransaction::FTimeType InTimestamp)
```

AST · строки 246–251

```
247 Инициализирует — : Type(InType) , RegistryKey(MoveTemp(InRegistryKey)) , Timestamp(InTimestamp)
250 Пустое тело функции.
```

<a id="sym-685049"></a>

## Metasound::Frontend::FNodeClassRegistryTransaction::GetTransactionType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 253 · function

```
FNodeClassRegistryTransaction::ETransactionType Metasound::Frontend::FNodeClassRegistryTransaction::GetTransactionType() const
```

AST · строки 253–256

```
255 Возвращает Type
```

<a id="sym-685050"></a>

## Metasound::Frontend::FNodeClassRegistryTransaction::GetNodeClassInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 258 · function

```
const FNodeClassInfo & Metasound::Frontend::FNodeClassRegistryTransaction::GetNodeClassInfo() const
```

Возвращает результат FNodeClassInfo::GetInvalid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 258–261

```
260 Возвращает FNodeClassInfo::GetInvalid()
```

<a id="sym-685051"></a>

## Metasound::Frontend::FNodeClassRegistryTransaction::GetNodeRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 263 · function

```
FNodeClassRegistryKey Metasound::Frontend::FNodeClassRegistryTransaction::GetNodeRegistryKey() const
```

AST · строки 263–266

```
265 Возвращает RegistryKey
```

<a id="sym-685052"></a>

## Metasound::Frontend::FNodeClassRegistryTransaction::GetTimestamp

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 268 · function

```
FNodeClassRegistryTransaction::FTimeType Metasound::Frontend::FNodeClassRegistryTransaction::GetTimestamp() const
```

AST · строки 268–271

```
270 Возвращает Timestamp
```

<a id="sym-685053"></a>

## Metasound::Frontend::NodeClassRegistryKey::CreateKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 275 · function

```
FNodeClassRegistryKey Metasound::Frontend::NodeClassRegistryKey::CreateKey(EMetasoundFrontendClassType InType,const FString & InFullClassName,int32 InMajorVersion,int32 InMinorVersion)
```

AST · строки 275–286

```
277 Если (InType == EMetasoundFrontendClassType::Graph)
280   Записывает в InType значение EMetasoundFrontendClassType::External
283 Объявляет — FMetasoundFrontendClassName ClassName;
284 Вызывает FMetasoundFrontendClassName::Parse(InFullClassName, ClassName)
285 Возвращает FNodeClassRegistryKey(InType, ClassName, InMajorVersion, InMinorVersion)
```

<a id="sym-685054"></a>

## Metasound::Frontend::NodeClassRegistryKey::GetInvalid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 288 · function

```
const FNodeClassRegistryKey & Metasound::Frontend::NodeClassRegistryKey::GetInvalid()
```

Возвращает результат FNodeClassRegistryKey::GetInvalid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 288–291

```
290 Возвращает FNodeClassRegistryKey::GetInvalid()
```

<a id="sym-685055"></a>

## Metasound::Frontend::NodeClassRegistryKey::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 293 · function

```
bool Metasound::Frontend::NodeClassRegistryKey::IsValid(const FNodeClassRegistryKey & InKey)
```

Возвращает результат InKey.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–296

```
295 Возвращает InKey.IsValid()
```

<a id="sym-685056"></a>

## Metasound::Frontend::NodeClassRegistryKey::IsEqual

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 298 · function

```
bool Metasound::Frontend::NodeClassRegistryKey::IsEqual(const FNodeClassRegistryKey & InLHS,const FNodeClassRegistryKey & InRHS)
```

Результат определяет оператор == для левого операнда InLHS и правого операнда InRHS.

AST · строки 298–301

```
300 Возвращает InLHS == InRHS
```

<a id="sym-685057"></a>

## Metasound::Frontend::NodeClassRegistryKey::IsEqual

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 303 · function

```
bool Metasound::Frontend::NodeClassRegistryKey::IsEqual(const FMetasoundFrontendClassMetadata & InLHS,const FMetasoundFrontendClassMetadata & InRHS)
```

AST · строки 303–316

```
305 Если (InLHS.GetClassName() == InRHS.GetClassName())
307   Если (InLHS.GetType() == InRHS.GetType())
309     Если (InLHS.GetVersion() == InRHS.GetVersion())
311       Возвращает true
315 Возвращает false
```

<a id="sym-685058"></a>

## Metasound::Frontend::NodeClassRegistryKey::IsEqual

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 318 · function

```
bool Metasound::Frontend::NodeClassRegistryKey::IsEqual(const FNodeClassInfo & InLHS,const FMetasoundFrontendClassMetadata & InRHS)
```

AST · строки 318–331

```
320 Если (InLHS.ClassName == InRHS.GetClassName())
322   Если (InLHS.Type == InRHS.GetType())
324     Если (InLHS.Version == InRHS.GetVersion())
326       Возвращает true
330 Возвращает false
```

<a id="sym-685059"></a>

## Metasound::Frontend::NodeClassRegistryKey::CreateKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 333 · function

```
FNodeClassRegistryKey Metasound::Frontend::NodeClassRegistryKey::CreateKey(const FNodeClassMetadata & InNodeMetadata)
```

Возвращает результат FNodeClassRegistryKey с аргументами InNodeMetadata. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–336

```
335 Возвращает FNodeClassRegistryKey(InNodeMetadata)
```

<a id="sym-685060"></a>

## Metasound::Frontend::NodeClassRegistryKey::CreateKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 338 · function

```
FNodeClassRegistryKey Metasound::Frontend::NodeClassRegistryKey::CreateKey(const FMetasoundFrontendClassMetadata & InNodeMetadata)
```

AST · строки 338–342

```
340 Вызывает checkf(InNodeMetadata.GetType() != EMetasoundFrontendClassType::Graph, TEXT("Cannot create key from 'graph' type. Likely meant to use CreateKey overload that is provided FMetasoundFrontendGraphClass"))
341 Возвращает FNodeClassRegistryKey(InNodeMetadata)
```

<a id="sym-685061"></a>

## Metasound::Frontend::NodeClassRegistryKey::CreateKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 344 · function

```
FNodeClassRegistryKey Metasound::Frontend::NodeClassRegistryKey::CreateKey(const FMetasoundFrontendGraphClass & InGraphClass)
```

Возвращает результат FNodeClassRegistryKey с аргументами InGraphClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–347

```
346 Возвращает FNodeClassRegistryKey(InGraphClass)
```

<a id="sym-685062"></a>

## Metasound::Frontend::FNodeClassRegistry::BuildAndRegisterGraphFromDocument

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 351 · function

```
void Metasound::Frontend::FNodeClassRegistry::BuildAndRegisterGraphFromDocument(const FMetasoundFrontendDocument & InDocument,const FProxyDataCache & InProxyDataCache,const FGraphRegistryKey & InGraphRegistryKey,TArrayView<const FGuid> InPageOrder)
```

AST · строки 351–391

```
353 Объявляет — using namespace RegistryPrivate;
355 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::FNodeClassRegistry::BuildAndRegisterGraphFromDocument)
356 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("Metasound::FNodeClassRegistry::BuildAndRegisterGraphFromDocument asset %s"), *InGraphRegistryKey.AssetPath.GetAssetName().ToString()))
358 Объявляет — FGuid AssetClassID;
359 Если (IMetaSoundAssetManager* AssetManager = IMetaSoundAssetManager::Get())
361   Вызывает ensureAlways(AssetManager->TryGetAssetIDFromClassName(InGraphRegistryKey.NodeKey.ClassName, AssetClassID))
363 Иначе
365   Вызывает UE_LOGF(LogMetaSound, Warning, "No AssetManager registered, registering bespoke AssetClassID '%ls' for asset '%ls'", *AssetClassID.ToString(), *InGraphRegistryKey.AssetPath.ToString())
366   Записывает в AssetClassID значение FGuid::NewGuid()
370 Объявляет — TUniquePtr<FFrontendGraph> FrontendGraph = Frontend::FGraphBuilder::CreateGraph(InDocument, InProxyDataCache, InGraphRegistryKey.AssetPath, /*GraphId=*/ AssetClassID, InPageOrder);
371 Если (!FrontendGraph.IsValid())
373   Вызывает UE_LOGF(LogMetaSound, Error, "Failed to build MetaSound graph in asset '%ls'", *InGraphRegistryKey.AssetPath.ToString())
376 Объявляет — TSharedPtr<const FGraph> GraphToRegister(FrontendGraph.Release());
377 Объявляет — TUniquePtr<INodeClassRegistryEntry> RegistryEntry = MakeUnique<FDocumentNodeClassRegistryEntry>( InDocument.RootGraph, InDocument.Interfaces, GraphToRegister, InGraphRegistryKey.AssetPath);
383 Объявляет — const FNodeClassRegistryKey NodeRegistryKey = RegisterNodeInternal(MoveTemp(RegistryEntry));
384 Вызывает checkf(NodeRegistryKey == InGraphRegistryKey.NodeKey, TEXT("Mismatched between expected node registry key for registered MetaSound graph. Expected %s but found %s"), *InGraphRegistryKey.NodeKey.ToString(), *NodeRegistryKey.ToString())
390 Вызывает RegisterGraphInternal(InGraphRegistryKey, GraphToRegister)
```

<a id="sym-685063"></a>

## Metasound::Frontend::FNodeClassRegistry::Get

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 395 · function

```
FNodeClassRegistry & Metasound::Frontend::FNodeClassRegistry::Get()
```

Границы Ctags · строки 395–403

```
397 Если (!LazySingleton)
399   Записывает в LazySingleton значение new Metasound::Frontend::FNodeClassRegistry()
402 Возвращает *LazySingleton
```

<a id="sym-685064"></a>

## Metasound::Frontend::FNodeClassRegistry::Shutdown

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 405 · function

```
void Metasound::Frontend::FNodeClassRegistry::Shutdown()
```

AST · строки 405–412

```
407 Если (nullptr != LazySingleton)
409   Операция — delete LazySingleton
410   Записывает в LazySingleton значение nullptr
```

<a id="sym-685065"></a>

## Metasound::Frontend::FNodeClassRegistry::FNodeClassRegistry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 414 · function

```
Metasound::Frontend::FNodeClassRegistry::FNodeClassRegistry()
```

AST · строки 414–418

```
415 Инициализирует — : TransactionBuffer(MakeShared<FNodeClassRegistryTransactionBuffer>()) , AsyncRegistrationPipe( UE_SOURCE_LOCATION )
417 Пустое тело функции.
```

<a id="sym-685066"></a>

## Metasound::Frontend::FNodeClassRegistry::RegisterPendingNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 420 · function

```
void Metasound::Frontend::FNodeClassRegistry::RegisterPendingNodes()
```

AST с фрагментами · строки 420–447

```
422 Операция — METASOUND_LLM_SCOPE
423 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(metasound::FNodeClassRegistry::RegisterPendingNodes)
425 Объявляет — UE::TScopeLock ScopeLock(LazyInitCommandCritSection);
427 Перебор — for (TUniqueFunction<void()>& Command : LazyInitCommands)
429   Вызывает Command()
432 Вызывает LazyInitCommands.Empty()
438 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS RegistrationPrivate::FGlobalRegistrationList::RegisterAll(FModuleInfo{}, RegistrationPrivate::FGlobalRegistrationList::GetHeadAction());
440 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (!IsRunningCommandlet())
445 Вызывает ISearchEngine::Get().Prime()
```

<a id="sym-685067"></a>

## Metasound::Frontend::FNodeClassRegistry::EnqueueInitCommand

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 449 · function

```
bool Metasound::Frontend::FNodeClassRegistry::EnqueueInitCommand(TUniqueFunction<void ()> && InFunc)
```

AST · строки 449–460

```
452 Объявляет — UE::TScopeLock ScopeLock(LazyInitCommandCritSection);
453 Если (LazyInitCommands.Num() >= MaxNumNodesAndDatatypesToInitialize)
455   Вызывает UE_LOGF(LogMetaSound, Warning, "Registering more that %d nodes and datatypes for metasounds! Consider increasing MetasoundFrontendRegistryContainer::MaxNumNodesAndDatatypesToInitialize.", MaxNumNodesAndDatatypesToInitialize)
458 Вызывает LazyInitCommands.Add(MoveTemp(InFunc))
459 Возвращает true
```

<a id="sym-685068"></a>

## Metasound::Frontend::FNodeClassRegistry::SetObjectReferencer

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 462 · function

```
void Metasound::Frontend::FNodeClassRegistry::SetObjectReferencer(TUniquePtr<IObjectReferencer> InReferencer)
```

AST · строки 462–467

```
464 Объявляет — UE::TScopeLock LockActiveReg(ActiveRegistrationTasksCriticalSection);
465 Вызывает checkf(ActiveRegistrationTasks.IsEmpty(), TEXT("Object Referencer cannot be set while registry is actively being manipulated"))
466 Записывает в ObjectReferencer значение MoveTemp(InReferencer)
```

<a id="sym-685069"></a>

## Metasound::Frontend::FNodeClassRegistry::CreateNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 469 · function

```
TUniquePtr<Metasound::INode> Metasound::Frontend::FNodeClassRegistry::CreateNode(const FNodeClassRegistryKey & InKey,Metasound::FNodeData InNodeData) const
```

AST · строки 469–485

```
471 Объявляет — TUniquePtr<INode> Node;
472 Объявляет — auto CreateNodeLambda = [&Node, &InNodeData](const INodeClassRegistryEntry& Entry) mutable { Node = Entry.CreateNode(MoveTemp(InNodeData)); };
477 Если (!AccessNodeEntryThreadSafe(InKey, CreateNodeLambda))
481   Вызывает UE_LOGF(LogMetaSound, Error, "Could not find node [RegistryKey:%ls]", *InKey.ToString())
484 Возвращает MoveTemp(Node)
```

<a id="sym-685070"></a>

## Metasound::Frontend::FNodeClassRegistry::CreateNode::__anon1bf86a870102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 473 · function

```
Metasound::Frontend::FNodeClassRegistry::CreateNode::__anon1bf86a870102(const INodeClassRegistryEntry& Entry)
```

Лямбда AST · строки 473–475

```
472 Захват лямбды — [&Node, &InNodeData]
474 Записывает в Node значение Entry.CreateNode(MoveTemp(InNodeData))
```

<a id="sym-685071"></a>

## Metasound::Frontend::FNodeClassRegistry::GetPossibleConverterNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 487 · function

```
TArray<::Metasound::Frontend::FConverterNodeInfo> Metasound::Frontend::FNodeClassRegistry::GetPossibleConverterNodes(const FName & FromDataType,const FName & ToDataType)
```

AST · строки 487–498

```
489 Объявляет — FConverterNodeClassRegistryKey InKey = { FromDataType, ToDataType };
490 Если (!ConverterNodeClassRegistry.Contains(InKey))
492   Возвращает TArray<FConverterNodeInfo>()
494 Иначе
496   Возвращает ConverterNodeClassRegistry[InKey].PotentialConverterNodes
```

<a id="sym-685072"></a>

## Metasound::Frontend::FNodeClassRegistry::CreateTransactionStream

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 500 · function

```
TUniquePtr<FNodeClassRegistryTransactionStream> Metasound::Frontend::FNodeClassRegistry::CreateTransactionStream()
```

AST · строки 500–503

```
502 Возвращает MakeUnique<FNodeClassRegistryTransactionStream>(TransactionBuffer)
```

<a id="sym-685073"></a>

## Metasound::Frontend::FNodeClassRegistry::RegisterGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 505 · function

```
FGraphRegistryKey Metasound::Frontend::FNodeClassRegistry::RegisterGraph(const TScriptInterface<IMetaSoundDocumentInterface> & InDocumentInterface,TArrayView<const FGuid> InPageOrder)
```

AST · строки 505–624

```
507 Объявляет — using namespace UE;
509 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::FNodeClassRegistry::RegisterGraph)
511 Вызывает check(InDocumentInterface)
512 Вызывает check(IsInGameThread())
514 Объявляет — uint32 OwningObjUniqueID = (uint32)INDEX_NONE;
515 Если (const UObject* OwningObj = InDocumentInterface.GetObject())
517   Записывает в OwningObjUniqueID значение OwningObj->GetUniqueID()
519 Объявляет — const FMetasoundFrontendDocument& Document = InDocumentInterface->GetConstDocument();
520 Объявляет — const FTopLevelAssetPath AssetPath = InDocumentInterface->GetAssetPathChecked();
521 Объявляет — const FGraphRegistryKey RegistryKey { FNodeClassRegistryKey(Document.RootGraph), AssetPath, OwningObjUniqueID };
523 Если (!RegistryKey.IsValid())
526   Вызывает UE_LOGF(LogMetaSound, Warning, "Registry key is invalid when attempting to register graph for asset %ls, key %ls", *AssetPath.ToString(), *RegistryKey.ToString())
527   Возвращает RegistryKey
530 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("FNodeClassRegistry::RegisterGraph key:%s, asset %s"), *RegistryKey.ToString(), *AssetPath.ToString()))
533 Вызывает WaitForAsyncGraphRegistration(RegistryKey)
535 Объявляет — const bool bAsync = !ConsoleVariables::bDisableAsyncGraphRegistration;
539 Объявляет — const TScriptInterface<IMetaSoundDocumentInterface> RegistryDocInterface = RegistryPrivate::BuildRegistryDocument(InDocumentInterface, bAsync);
544 Объявляет — FProxyDataCache ProxyDataCache;
545 Вызывает ProxyDataCache.CreateAndCacheProxies(Document, InPageOrder)
547 Ветка препроцессора — #if !NO_LOGGING
548   Если (UE_LOG_ACTIVE(LogMetaSound, Verbose))
550     Объявляет — FGuid GraphPageID = DefaultPageID;
551     Если (const FMetasoundFrontendGraph* GraphPage = FindPreferredPage(Document.RootGraph.GetConstGraphPages(), InPageOrder))
553       Записывает в GraphPageID значение GraphPage->PageID
556     Объявляет — const bool bContainsMultipleGraphs = Document.RootGraph.GetConstGraphPages().Num() > 1;
557     Если (bContainsMultipleGraphs || GraphPageID != Metasound::Frontend::DefaultPageID)
559       Вызывает UE_LOGF(LogMetaSound, Verbose, "Registered MetaSound '%ls' Graph Page with PageID '%ls'.", *AssetPath.GetAssetName().ToString(), *GraphPageID.ToString())
562       Если (bContainsMultipleGraphs)
564         Вызывает UE_LOGF(LogMetaSound, Verbose, "Graphs found with following PageIDs Implemented:")
565         Вызывает Document.RootGraph.IterateGraphPages([](const FMetasoundFrontendGraph& Graph) { UE_LOGF(LogMetaSound, Verbose, "    - %ls'", *Graph.PageID.ToString()); })
577 Объявляет — FNodeClassRegistryTransaction::FTimeType Timestamp = FPlatformTime::Cycles64();
578 Вызывает TransactionBuffer->AddTransaction(FNodeClassRegistryTransaction(FNodeClassRegistryTransaction::ETransactionType::NodeRegistration, RegistryKey.NodeKey, Timestamp))
581 Если (bAsync)
584   Объявляет — int32 RegistrationTaskID = ++RegistrationTaskCntr;
585   Объявляет — TSharedRef<Tasks::FCancellationToken> CancellationToken = MakeShared<Tasks::FCancellationToken>();
586   Объявляет — TArray<FGuid> PageOrder(InPageOrder.GetData(), InPageOrder.Num());
587   Объявляет — Tasks::FTask BuildAndRegisterTask = AsyncRegistrationPipe.Launch( UE_SOURCE_LOCATION, [RegistryKey, CancellationToken, RegistryDocInterface, ProxyDataCache = MoveTemp(ProxyDataCache), PageOrder = MoveTemp(PageOrder), RegistrationTaskID]() mutable { FNodeClassRegistry& Registry = FNodeClassRegistry::Get(); if (!CancellationToken->IsCanceled()) { // Unregister the graph before re-registering Registry.UnregisterGraphInternal(RegistryKey); Registry.BuildAndRegisterGraphFromDocument(RegistryDocInterface->GetConstDocument(), ProxyDataCache, RegistryKey, PageOrder); } Registry.RemoveRegistrationTask(RegistryKey, RegistrationTaskID, FNodeClassRegistryTransaction::ETransactionType::NodeRegistration); Registry.RemoveDocumentReference(RegistryDocInterface); } );
604   Вызывает AddDocumentReference(RegistryDocInterface)
605   Вызывает AddRegistrationTask(RegistryKey, FActiveRegistrationTaskInfo { FNodeClassRegistryTransaction::ETransactionType::NodeRegistration, BuildAndRegisterTask, AssetPath, RegistrationTaskID, RegistryDocInterface, CancellationToken.ToSharedPtr() })
615 Иначе
617   Вызывает UnregisterGraphInternal(RegistryKey)
620   Вызывает BuildAndRegisterGraphFromDocument(RegistryDocInterface->GetConstDocument(), ProxyDataCache, RegistryKey, InPageOrder)
623 Возвращает RegistryKey
```

<a id="sym-685074"></a>

## Metasound::Frontend::FNodeClassRegistry::RegisterGraph::__anon1bf86a870202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 566 · function

```
Metasound::Frontend::FNodeClassRegistry::RegisterGraph::__anon1bf86a870202(const FMetasoundFrontendGraph& Graph)
```

Лямбда AST · строки 566–568

```
565 Захват лямбды — []
567 Вызывает UE_LOGF(LogMetaSound, Verbose, "    - %ls'", *Graph.PageID.ToString())
```

<a id="sym-685075"></a>

## Metasound::Frontend::FNodeClassRegistry::RegisterGraph::__anon1bf86a870302

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 590 · function

```
Metasound::Frontend::FNodeClassRegistry::RegisterGraph::__anon1bf86a870302()
```

Лямбда AST · строки 590–601

```
589 Захват лямбды — [RegistryKey, CancellationToken, RegistryDocInterface, ProxyDataCache = MoveTemp(ProxyDataCache), PageOrder = MoveTemp(PageOrder), RegistrationTaskID]
591 Объявляет — FNodeClassRegistry& Registry = FNodeClassRegistry::Get();
592 Если (!CancellationToken->IsCanceled())
595   Вызывает Registry.UnregisterGraphInternal(RegistryKey)
596   Вызывает Registry.BuildAndRegisterGraphFromDocument(RegistryDocInterface->GetConstDocument(), ProxyDataCache, RegistryKey, PageOrder)
599 Вызывает Registry.RemoveRegistrationTask(RegistryKey, RegistrationTaskID, FNodeClassRegistryTransaction::ETransactionType::NodeRegistration)
600 Вызывает Registry.RemoveDocumentReference(RegistryDocInterface)
```

<a id="sym-685076"></a>

## Metasound::Frontend::FNodeClassRegistry::AddRegistrationTask

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 626 · function

```
void Metasound::Frontend::FNodeClassRegistry::AddRegistrationTask(const FGraphRegistryKey & InKey,FActiveRegistrationTaskInfo && TaskInfo)
```

AST · строки 626–630

```
628 Объявляет — UE::TScopeLock LockActiveReg(ActiveRegistrationTasksCriticalSection);
629 Вызывает ActiveRegistrationTasks.FindOrAdd(InKey.NodeKey).Add(MoveTemp(TaskInfo))
```

<a id="sym-685077"></a>

## Metasound::Frontend::FNodeClassRegistry::RemoveRegistrationTask

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 632 · function

```
void Metasound::Frontend::FNodeClassRegistry::RemoveRegistrationTask(const FGraphRegistryKey & InKey,int32 InRegistrationTaskID,FNodeClassRegistryTransaction::ETransactionType TransactionType)
```

AST · строки 632–667

```
634 Объявляет — UE::TScopeLock LockActiveReg(ActiveRegistrationTasksCriticalSection);
636 Объявляет — int32 NumRemoved = 0;
637 Если (TArray<FActiveRegistrationTaskInfo>* TaskInfos = ActiveRegistrationTasks.Find(InKey.NodeKey))
639   Объявляет — auto MatchesEntryInTask = [&TransactionType, InRegistrationTaskID](const FActiveRegistrationTaskInfo& Info) { const bool bIsTransactionType = Info.TransactionType == TransactionType; const bool bIsSameRegistrationTaskID = Info.RegistrationTaskID == InRegistrationTaskID; return bIsTransactionType && bIsSameRegistrationTaskID; };
646   Записывает в NumRemoved значение TaskInfos->RemoveAllSwap(MatchesEntryInTask, EAllowShrinking::No)
647   Если (TaskInfos->IsEmpty())
649     Вызывает ActiveRegistrationTasks.Remove(InKey.NodeKey)
653 Если (NumRemoved == 0)
655   Объявляет — const bool bIsCooking = IsRunningCookCommandlet();
656   Если (ensureMsgf(!bIsCooking, TEXT("Failed to find active %s tasks for the graph '%s': Async registration is not supported while cooking"), *FNodeClassRegistryTransaction::LexToString(TransactionType), *InKey.ToString()))
661     Вызывает UE_LOGF(LogMetaSound, Verbose, "Failed to find active %ls tasks for the graph '%ls'.", *FNodeClassRegistryTransaction::LexToString(TransactionType), *InKey.ToString())
```

<a id="sym-685078"></a>

## Metasound::Frontend::FNodeClassRegistry::RemoveRegistrationTask::__anon1bf86a870402

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 640 · function

```
Metasound::Frontend::FNodeClassRegistry::RemoveRegistrationTask::__anon1bf86a870402(const FActiveRegistrationTaskInfo& Info)
```

Лямбда AST · строки 640–644

```
639 Захват лямбды — [&TransactionType, InRegistrationTaskID]
641 Объявляет — const bool bIsTransactionType = Info.TransactionType == TransactionType;
642 Объявляет — const bool bIsSameRegistrationTaskID = Info.RegistrationTaskID == InRegistrationTaskID;
643 Возвращает bIsTransactionType && bIsSameRegistrationTaskID
```

<a id="sym-685079"></a>

## Metasound::Frontend::FNodeClassRegistry::AddDocumentReference

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 669 · function

```
void Metasound::Frontend::FNodeClassRegistry::AddDocumentReference(TScriptInterface<IMetaSoundDocumentInterface> DocumentInterface)
```

AST · строки 669–679

```
671 Объявляет — UE::TScopeLock LockActiveReg(ObjectReferencerCriticalSection);
672 Если (UObject* Object = DocumentInterface.GetObject())
674   Если (ObjectReferencer)
676     Вызывает ObjectReferencer->AddObject(Object)
```

<a id="sym-685080"></a>

## Metasound::Frontend::FNodeClassRegistry::RemoveDocumentReference

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 681 · function

```
void Metasound::Frontend::FNodeClassRegistry::RemoveDocumentReference(TScriptInterface<IMetaSoundDocumentInterface> DocumentInterface)
```

AST · строки 681–691

```
683 Объявляет — UE::TScopeLock LockActiveReg(ObjectReferencerCriticalSection);
684 Если (UObject* Object = DocumentInterface.GetObject())
686   Если (ObjectReferencer)
688     Вызывает ObjectReferencer->RemoveObject(Object)
```

<a id="sym-685081"></a>

## Metasound::Frontend::FNodeClassRegistry::RegisterGraphInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 693 · function

```
void Metasound::Frontend::FNodeClassRegistry::RegisterGraphInternal(const FGraphRegistryKey & InKey,TSharedPtr<const FGraph> InGraph)
```

AST · строки 693–707

```
695 Объявляет — using namespace RegistryPrivate;
697 Объявляет — UE::TScopeLock Lock(RegistryMapsCriticalSection);
699 Ветка препроцессора — #if !NO_LOGGING
700   Если (RegisteredGraphs.Contains(InKey))
702     Вызывает UE_LOGF(LogMetaSound, Warning, "Graph is already registered with the same registry key '%ls'. The existing registered graph will be replaced with the new graph.", *InKey.ToString())
706 Вызывает RegisteredGraphs.Add(InKey, InGraph)
```

<a id="sym-685082"></a>

## Metasound::Frontend::FNodeClassRegistry::UnregisterGraphInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 709 · function

```
bool Metasound::Frontend::FNodeClassRegistry::UnregisterGraphInternal(const FGraphRegistryKey & InKey)
```

AST · строки 709–743

```
711 Объявляет — using namespace RegistryPrivate;
713 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*InKey.ToString(TEXT("FNodeClassRegistry::UnregisterGraphInternal")))
715 Объявляет — UE::TScopeLock Lock(RegistryMapsCriticalSection);
717 Если (!RegisteredGraphs.Contains(InKey))
719   Возвращает false
722 Объявляет — const int32 GraphUnregistered = RegisteredGraphs.Remove(InKey) > 0;
723 Объявляет — const bool bNodeUnregistered = UnregisterNodeInternal(InKey.NodeKey);
725 Ветка препроцессора — #if !NO_LOGGING
726   Если (GraphUnregistered)
728     Вызывает UE_LOGF(LogMetaSound, VeryVerbose, "Unregistered graph with key '%ls'", *InKey.ToString())
730   Иначе
734     Если (bNodeUnregistered && !IsRunningCookCommandlet())
736       Вызывает UE_LOGF(LogMetaSound, Warning, "Graph '%ls' was not found, but analogous registered node class was when unregistering.", *InKey.ToString())
741 Возвращает bNodeUnregistered
```

<a id="sym-685083"></a>

## Metasound::Frontend::FNodeClassRegistry::UnregisterGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 745 · function

```
bool Metasound::Frontend::FNodeClassRegistry::UnregisterGraph(const FGraphRegistryKey & InRegistryKey,const TScriptInterface<IMetaSoundDocumentInterface> & InDocumentInterface)
```

AST · строки 745–804

```
747 Объявляет — using namespace UE;
748 Объявляет — using namespace RegistryPrivate;
750 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::FNodeClassRegistry::UnregisterGraph)
752 Ветка препроцессора — #if (UE_BUILD_DEBUG || UE_BUILD_DEVELOPMENT)
753   Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*InRegistryKey.ToString(TEXT("FNodeClassRegistry::UnregisterGraph")))
757 Если (!InRegistryKey.IsValid())
759   Вызывает UE_LOGF(LogMetaSound, Warning, "Registry key is invalid when attempting to unregister graph (%ls)", *InRegistryKey.ToString())
760   Возвращает false
765 Объявляет — FNodeClassRegistryTransaction::FTimeType Timestamp = FPlatformTime::Cycles64();
766 Вызывает TransactionBuffer->AddTransaction(FNodeClassRegistryTransaction(FNodeClassRegistryTransaction::ETransactionType::NodeUnregistration, InRegistryKey.NodeKey, Timestamp))
774 Объявляет — const bool bAsync = !(InDocumentInterface->IsActivelyBuilding() || ConsoleVariables::bDisableAsyncGraphRegistration);
775 Если (bAsync)
778   Объявляет — int32 RegistrationTaskID = ++RegistrationTaskCntr;
781   Вызывает WaitForAsyncGraphRegistration(InRegistryKey)
783   Объявляет — Tasks::FTask UnregisterTask = AsyncRegistrationPipe.Launch(UE_SOURCE_LOCATION, [RegistryKey = InRegistryKey, RegistrationTaskID]() { FNodeClassRegistry& Registry = FNodeClassRegistry::Get(); Registry.UnregisterGraphInternal(RegistryKey); Registry.RemoveRegistrationTask(RegistryKey, RegistrationTaskID, FNodeClassRegistryTransaction::ETransactionType::NodeUnregistration); });
790   Вызывает AddRegistrationTask(InRegistryKey, FActiveRegistrationTaskInfo { FNodeClassRegistryTransaction::ETransactionType::NodeUnregistration, UnregisterTask, InRegistryKey.AssetPath, RegistrationTaskID })
798 Иначе
800   Вызывает UnregisterGraphInternal(InRegistryKey)
803 Возвращает true
```

<a id="sym-685084"></a>

## Metasound::Frontend::FNodeClassRegistry::UnregisterGraph::__anon1bf86a870502

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 784 · function

```
Metasound::Frontend::FNodeClassRegistry::UnregisterGraph::__anon1bf86a870502()
```

Лямбда AST · строки 784–788

```
783 Захват лямбды — [RegistryKey = InRegistryKey, RegistrationTaskID]
785 Объявляет — FNodeClassRegistry& Registry = FNodeClassRegistry::Get();
786 Вызывает Registry.UnregisterGraphInternal(RegistryKey)
787 Вызывает Registry.RemoveRegistrationTask(RegistryKey, RegistrationTaskID, FNodeClassRegistryTransaction::ETransactionType::NodeUnregistration)
```

<a id="sym-685085"></a>

## Metasound::Frontend::FNodeClassRegistry::GetGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 806 · function

```
TSharedPtr<const Metasound::FGraph> Metasound::Frontend::FNodeClassRegistry::GetGraph(const FGraphRegistryKey & InKey) const
```

AST · строки 806–825

```
808 Вызывает WaitForAsyncGraphRegistration(InKey)
810 Объявляет — TSharedPtr<const FGraph> Graph;
812 Объявляет — UE::TScopeLock Lock(RegistryMapsCriticalSection);
813 Если (const TSharedPtr<const FGraph>* RegisteredGraph = RegisteredGraphs.Find(InKey))
815   Записывает в Graph значение *RegisteredGraph
819 Если (!Graph)
821   Вызывает UE_LOGF(LogMetaSound, Error, "Could not find graph with registry graph key '%ls'.", *InKey.ToString())
824 Возвращает Graph
```

<a id="sym-685086"></a>

## Metasound::Frontend::FNodeClassRegistry::RegisterNodeInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 827 · function

```
FNodeClassRegistryKey Metasound::Frontend::FNodeClassRegistry::RegisterNodeInternal(TUniquePtr<INodeClassRegistryEntry> && InEntry)
```

AST с фрагментами · строки 827–888

```
829 Объявляет — using namespace RegistryPrivate;
831 Операция — METASOUND_LLM_SCOPE
833 Если (!InEntry.IsValid())
835   Возвращает { }
838 Объявляет — const FNodeClassRegistryKey Key = FNodeClassRegistryKey(InEntry->GetFrontendClass().Metadata);
840 Ветка препроцессора — #if UE_BUILD_DEBUG || UE_BUILD_DEVELOPMENT
841   Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*Key.ToString(TEXT("FNodeClassRegistry::RegisterNodeInternal")))
842   Ветка препроцессора — #else // !(UE_BUILD_DEBUG || UE_BUILD_DEVELOPMENT)
843     Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE("FNodeClassRegistry::RegisterNodeInternal")
846 Ветка препроцессора — #if !NO_LOGGING
847   Объявляет — TArray<TSharedRef<INodeClassRegistryEntry>> Entries;
850 Объявляет — TSharedRef<INodeClassRegistryEntry, ESPMode::ThreadSafe> Entry(InEntry.Release());
852 Объявляет — UE::TScopeLock Lock(RegistryMapsCriticalSection);
855 Вызывает RegisteredNodes.Add(Key, Entry)
857 Ветка препроцессора — #if !NO_LOGGING
858   Вызывает RegisteredNodes.MultiFind(Key, Entries)
862 Ветка препроцессора — #if !NO_LOGGING
863   Если (Entries.Num() > 1)
865     Если (IMetaSoundAssetManager* AssetManager = IMetaSoundAssetManager::Get())
867       Если (AssetManager->IsAssetClass(Entry->GetFrontendClass().Metadata))
869         Объявляет — const TArray<FTopLevelAssetPath> AssetPaths = AssetManager->FindAssetPaths(FMetaSoundAssetKey(Key));
870         Объявляет — TArray<FString> ExistingPaths;
871         Вызывает Algo::Transform(AssetPaths, ExistingPaths, [](const FTopLevelAssetPath& AssetPath) { return AssetPath.ToString(); })
872         Объявляет — const FString ExistingAssetPaths = FString::Join(ExistingPaths, TEXT("\n"));
873         Вызывает UE_LOGF(LogMetaSound, Error, "Multiple node classes with key '%ls' registered. Assets currently registered with class name:\n%ls\nReassign the class name of colliding assets by using the Reassign Asset Class Guid asset action in the right click -> Asset Actions menu of the MetaSound.", *Key.ToString(), *ExistingAssetPaths )
879       Иначе
881         Вызывает UE_LOGF(LogMetaSound, Error, "Multiple node classes with key '%ls' registered.",*Key.ToString())
887 Возвращает Key
```

<a id="sym-685087"></a>

## Metasound::Frontend::FNodeClassRegistry::RegisterNodeInternal::__anon1bf86a870602

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 871 · function

```
Metasound::Frontend::FNodeClassRegistry::RegisterNodeInternal::__anon1bf86a870602(const FTopLevelAssetPath& AssetPath)
```

Лямбда AST · строки 871–871

```
871 Захват лямбды — []
871 Возвращает AssetPath.ToString()
```

<a id="sym-685088"></a>

## Metasound::Frontend::FNodeClassRegistry::RegisterNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 890 · function

```
FNodeClassRegistryKey Metasound::Frontend::FNodeClassRegistry::RegisterNode(TUniquePtr<INodeClassRegistryEntry> && InEntry)
```

AST · строки 890–903

```
892 Объявляет — const FNodeClassRegistryKey Key = RegisterNodeInternal(MoveTemp(InEntry));
894 Если (Key.IsValid())
898   Объявляет — const FNodeClassRegistryTransaction::FTimeType Timestamp = FPlatformTime::Cycles64();
899   Вызывает TransactionBuffer->AddTransaction(FNodeClassRegistryTransaction(FNodeClassRegistryTransaction::ETransactionType::NodeRegistration, Key, Timestamp))
902 Возвращает Key
```

<a id="sym-685089"></a>

## Metasound::Frontend::FNodeClassRegistry::RegisterNodeMigration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 906 · function

```
bool Metasound::Frontend::FNodeClassRegistry::RegisterNodeMigration(const FNodeMigrationInfo & InMigrationInfo)
```

AST · строки 906–942

```
908 Объявляет — const FNodeClassRegistryKey Key( EMetasoundFrontendClassType::External, InMigrationInfo.ClassName, FMetasoundFrontendVersionNumber { .Major = InMigrationInfo.MajorVersion, .Minor = InMigrationInfo.MinorVersion } );
919 Объявляет — bool bSuccess = false;
923 Объявляет — UE::TScopeLock Lock(RegistryMapsCriticalSection);
924 Если (nullptr == NodeMigrations.FindPair(Key, InMigrationInfo))
926   Вызывает NodeMigrations.Add(Key, InMigrationInfo)
927   Записывает в bSuccess значение true
931 Если (bSuccess)
934   Объявляет — const FNodeClassRegistryTransaction::FTimeType Timestamp = FPlatformTime::Cycles64();
935   Вызывает TransactionBuffer->AddTransaction(FNodeClassRegistryTransaction(FNodeClassRegistryTransaction::ETransactionType::NodeMigrationRegistration, Key, Timestamp))
938 Вызывает UE_CLOGF(!bSuccess, LogMetaSound, Error, "Invalid attempt to register node migration more than once: %ls. Please ensure node migration info is unique.", *InMigrationInfo.ToString())
941 Возвращает bSuccess
```

<a id="sym-685090"></a>

## Metasound::Frontend::FNodeClassRegistry::UnregisterNodeMigration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 944 · function

```
bool Metasound::Frontend::FNodeClassRegistry::UnregisterNodeMigration(const FNodeMigrationInfo & InMigrationInfo)
```

AST · строки 944–979

```
946 Объявляет — const FNodeClassRegistryKey Key( EMetasoundFrontendClassType::External, InMigrationInfo.ClassName, FMetasoundFrontendVersionNumber { .Major = InMigrationInfo.MajorVersion, .Minor = InMigrationInfo.MinorVersion } );
957 Объявляет — bool bSuccess = false;
961 Объявляет — UE::TScopeLock Lock(RegistryMapsCriticalSection);
962 Объявляет — int32 NumRemoved = NodeMigrations.Remove(Key, InMigrationInfo);
963 Если (NumRemoved > 0)
965   Записывает в bSuccess значение true
969 Если (bSuccess)
972   Объявляет — const FNodeClassRegistryTransaction::FTimeType Timestamp = FPlatformTime::Cycles64();
973   Вызывает TransactionBuffer->AddTransaction(FNodeClassRegistryTransaction(FNodeClassRegistryTransaction::ETransactionType::NodeMigrationUnregistration, Key, Timestamp))
976 Вызывает UE_CLOGF(!bSuccess, LogMetaSound, Error, "Invalid attempt to unregister node migration more than once: %ls. Please ensure node migration info is unique.", *InMigrationInfo.ToString())
978 Возвращает bSuccess
```

<a id="sym-685091"></a>

## Metasound::Frontend::FNodeClassRegistry::GetOwningPluginName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 981 · function

```
FName Metasound::Frontend::FNodeClassRegistry::GetOwningPluginName(const FNodeClassRegistryKey & InKey) const
```

AST · строки 981–991

```
983 Объявляет — FName PluginName;
984 Объявляет — auto GetPluginName = [&PluginName](const INodeClassRegistryEntry& Entry) { PluginName = Entry.GetPluginName(); };
989 Вызывает AccessNodeEntryThreadSafe(InKey, GetPluginName)
990 Возвращает PluginName
```

<a id="sym-685092"></a>

## Metasound::Frontend::FNodeClassRegistry::GetOwningPluginName::__anon1bf86a870702

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 985 · function

```
Metasound::Frontend::FNodeClassRegistry::GetOwningPluginName::__anon1bf86a870702(const INodeClassRegistryEntry& Entry)
```

Лямбда AST · строки 985–987

```
984 Захват лямбды — [&PluginName]
986 Записывает в PluginName значение Entry.GetPluginName()
```

<a id="sym-685093"></a>

## Metasound::Frontend::FNodeClassRegistry::GetOwningModuleName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 993 · function

```
FName Metasound::Frontend::FNodeClassRegistry::GetOwningModuleName(const FNodeClassRegistryKey & InKey) const
```

AST · строки 993–1003

```
995 Объявляет — FName ModuleName;
996 Объявляет — auto GetModuleName = [&ModuleName](const INodeClassRegistryEntry& Entry) { ModuleName = Entry.GetModuleName(); };
1001 Вызывает AccessNodeEntryThreadSafe(InKey, GetModuleName)
1002 Возвращает ModuleName
```

<a id="sym-685094"></a>

## Metasound::Frontend::FNodeClassRegistry::GetOwningModuleName::__anon1bf86a870802

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 997 · function

```
Metasound::Frontend::FNodeClassRegistry::GetOwningModuleName::__anon1bf86a870802(const INodeClassRegistryEntry& Entry)
```

Лямбда AST · строки 997–999

```
996 Захват лямбды — [&ModuleName]
998 Записывает в ModuleName значение Entry.GetModuleName()
```

<a id="sym-685095"></a>

## Metasound::Frontend::FNodeClassRegistry::IsCustomNodeUpdateTransformWellFormed

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1005 · function

```
bool Metasound::Frontend::FNodeClassRegistry::IsCustomNodeUpdateTransformWellFormed(const FMetasoundFrontendClassName & InClassName,int32 InMajorVersion,const TSharedRef<const FBaseNodeUpdateTransform> & InTransform)
```

AST · строки 1005–1015

```
1008 Если (CustomNodeUpdateTransforms.Find(FMajorNodeUpdateTransformKey(InClassName, InMajorVersion)))
1010   Возвращает false
1013 Объявляет — const FNodeClassRegistryKey& NewNodeClassKey = InTransform->GetNewNodeClassKey();
1014 Возвращает (InClassName != NewNodeClassKey.ClassName) || (NewNodeClassKey.Version.Major == InMajorVersion + 1)
```

<a id="sym-685096"></a>

## Metasound::Frontend::FNodeClassRegistry::RegisterCustomNodeUpdateTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1017 · function

```
void Metasound::Frontend::FNodeClassRegistry::RegisterCustomNodeUpdateTransform(const FMetasoundFrontendClassName & ClassName,int32 MajorVersion,const TSharedRef<const FBaseNodeUpdateTransform> & InTransform)
```

AST · строки 1017–1027

```
1019 Если (ensureMsgf(IsCustomNodeUpdateTransformWellFormed(ClassName, MajorVersion, InTransform), TEXT("MetaSound custom major node update transform for class name %s version %i could not be registered. Transform already already exists and or is invalid (does not transform to an entirely new node class or the next major version increment of the same node class)."), *ClassName.ToString(), MajorVersion))
1022   Вызывает UE_LOG(LogMetaSound, Verbose, TEXT("Registering custom node update transform for %s v%d"), *ClassName.ToString(), MajorVersion)
1023   Объявляет — const FMajorNodeUpdateTransformKey TransformKey(ClassName, MajorVersion);
1024   Объявляет — UE::TScopeLock Lock(RegistryMapsCriticalSection);
1025   Вызывает CustomNodeUpdateTransforms.Add(TransformKey, InTransform)
```

<a id="sym-685097"></a>

## Metasound::Frontend::FNodeClassRegistry::FindCustomNodeUpdateTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1029 · function

```
const TSharedPtr<const FBaseNodeUpdateTransform> Metasound::Frontend::FNodeClassRegistry::FindCustomNodeUpdateTransform(const FMetasoundFrontendClassName & ClassName,int32 MajorVersion) const
```

AST · строки 1029–1038

```
1031 Объявляет — const FMajorNodeUpdateTransformKey TransformKey(ClassName, MajorVersion);
1032 Объявляет — const TSharedRef<const FBaseNodeUpdateTransform, ESPMode::ThreadSafe>* NodeUpdateTransform = CustomNodeUpdateTransforms.Find(TransformKey);
1033 Если (NodeUpdateTransform)
1035   Возвращает *NodeUpdateTransform
1037 Возвращает nullptr
```

<a id="sym-685098"></a>

## Metasound::Frontend::FNodeClassRegistry::UnregisterCustomNodeUpdateTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1041 · function

```
bool Metasound::Frontend::FNodeClassRegistry::UnregisterCustomNodeUpdateTransform(const FMetasoundFrontendClassName & ClassName,int32 MajorVersion)
```

AST · строки 1041–1047

```
1043 Вызывает UE_LOG(LogMetaSound, Verbose, TEXT("Unregistering custom node update transform for %s v%d"), *ClassName.ToString(), MajorVersion)
1044 Объявляет — const FMajorNodeUpdateTransformKey TransformKey(ClassName, MajorVersion);
1045 Объявляет — UE::TScopeLock Lock(RegistryMapsCriticalSection);
1046 Возвращает CustomNodeUpdateTransforms.Remove(TransformKey) > 0
```

<a id="sym-685099"></a>

## Metasound::Frontend::FNodeClassRegistry::RegisterNodeTemplate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1051 · function

```
FNodeClassRegistryKey Metasound::Frontend::FNodeClassRegistry::RegisterNodeTemplate(TUniquePtr<INodeTemplateRegistryEntry> && InEntry)
```

AST · строки 1051–1084

```
1053 Операция — METASOUND_LLM_SCOPE
1055 Объявляет — FNodeClassRegistryKey Key;
1057 Если (InEntry.IsValid())
1059   Объявляет — TSharedRef<INodeTemplateRegistryEntry, ESPMode::ThreadSafe> Entry(InEntry.Release());
1061   Объявляет — FNodeClassRegistryTransaction::FTimeType Timestamp = FPlatformTime::Cycles64();
1063   Записывает в Key значение FNodeClassRegistryKey(Entry->GetFrontendClass().Metadata)
1066   Объявляет — UE::TScopeLock Lock(RegistryMapsCriticalSection);
1068   Вызывает ensureAlwaysMsgf( !RegisteredNodeTemplates.Contains(Key), TEXT("Node template with registry key '%s' already registered. The previously registered node will be overwritten."), *Key.ToString())
1074   Вызывает RegisteredNodeTemplates.Add(Key, Entry)
1080   Вызывает TransactionBuffer->AddTransaction(FNodeClassRegistryTransaction(FNodeClassRegistryTransaction::ETransactionType::NodeRegistration, Key, Timestamp))
1083 Возвращает Key
```

<a id="sym-685100"></a>

## Metasound::Frontend::FNodeClassRegistry::UnregisterNodeInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1086 · function

```
bool Metasound::Frontend::FNodeClassRegistry::UnregisterNodeInternal(const FNodeClassRegistryKey & InKey)
```

AST с фрагментами · строки 1086–1111

```
1088 Операция — METASOUND_LLM_SCOPE
1090 Если (InKey.IsValid())
1092   Ветка препроцессора — #if (UE_BUILD_DEBUG || UE_BUILD_DEVELOPMENT)
1093     Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("FNodeClassRegistry::UnregisterNodeInternal key %s"), *InKey.ToString()))
1094     Ветка препроцессора — #else // !(UE_BUILD_DEBUG || UE_BUILD_DEVELOPMENT)
1095       Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(TEXT("FNodeClassRegistry::UnregisterNodeInternal"))
1098   Объявляет — UE::TScopeLock Lock(RegistryMapsCriticalSection);
1099   Если (const TSharedRef<INodeClassRegistryEntry, ESPMode::ThreadSafe>* EntryPtr = RegisteredNodes.Find(InKey))
1101     Объявляет — const TSharedRef<INodeClassRegistryEntry>& Entry = *EntryPtr;
1102     Объявляет — const uint32 NumRemoved = RegisteredNodes.RemoveSingle(InKey, Entry);
1103     Если (ensure(NumRemoved == 1))
1105       Возвращает true
1110 Возвращает false
```

<a id="sym-685101"></a>

## Metasound::Frontend::FNodeClassRegistry::UnregisterNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1113 · function

```
bool Metasound::Frontend::FNodeClassRegistry::UnregisterNode(const FNodeClassRegistryKey & InKey)
```

AST · строки 1113–1124

```
1115 Если (UnregisterNodeInternal(InKey))
1117   Объявляет — const FNodeClassRegistryTransaction::FTimeType Timestamp = FPlatformTime::Cycles64();
1118   Вызывает TransactionBuffer->AddTransaction(FNodeClassRegistryTransaction(FNodeClassRegistryTransaction::ETransactionType::NodeUnregistration, InKey, Timestamp))
1120   Возвращает true
1123 Возвращает false
```

<a id="sym-685102"></a>

## Metasound::Frontend::FNodeClassRegistry::UnregisterNodeTemplate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1126 · function

```
bool Metasound::Frontend::FNodeClassRegistry::UnregisterNodeTemplate(const FNodeClassRegistryKey & InKey)
```

AST · строки 1126–1147

```
1128 Операция — METASOUND_LLM_SCOPE
1130 Если (InKey.IsValid())
1132   Если (const INodeTemplateRegistryEntry* Entry = FindNodeTemplateEntry(InKey))
1134     Объявляет — FNodeClassRegistryTransaction::FTimeType Timestamp = FPlatformTime::Cycles64();
1136     Вызывает TransactionBuffer->AddTransaction(FNodeClassRegistryTransaction(FNodeClassRegistryTransaction::ETransactionType::NodeUnregistration, InKey, Timestamp))
1139     Объявляет — UE::TScopeLock Lock(RegistryMapsCriticalSection);
1140     Вызывает RegisteredNodeTemplates.Remove(InKey)
1142     Возвращает true
1146 Возвращает false
```

<a id="sym-685103"></a>

## Metasound::Frontend::FNodeClassRegistry::RegisterConversionNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1149 · function

```
bool Metasound::Frontend::FNodeClassRegistry::RegisterConversionNode(const FConverterNodeClassRegistryKey & InConversionKey,const FConverterNodeInfo & InNodeInfo)
```

AST · строки 1149–1168

```
1151 Если (!ConverterNodeClassRegistry.Contains(InConversionKey))
1153   Вызывает ConverterNodeClassRegistry.Add(InConversionKey)
1156 Объявляет — FConverterNodeClassRegistryValue& ConverterNodeList = ConverterNodeClassRegistry[InConversionKey];
1158 Если (ensureAlways(!ConverterNodeList.PotentialConverterNodes.Contains(InNodeInfo)))
1160   Вызывает ConverterNodeList.PotentialConverterNodes.Add(InNodeInfo)
1161   Возвращает true
1163 Иначе
1166   Возвращает false
```

<a id="sym-685104"></a>

## Metasound::Frontend::FNodeClassRegistry::UnregisterConversionNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1170 · function

```
bool Metasound::Frontend::FNodeClassRegistry::UnregisterConversionNode(const FConverterNodeClassRegistryKey & InConversionKey,const FNodeClassRegistryKey & InNodeKey)
```

AST · строки 1170–1183

```
1172 Если (FConverterNodeClassRegistryValue* ConverterNodeList = ConverterNodeClassRegistry.Find(InConversionKey))
1174   Объявляет — auto HasSameNodeKey = [&InNodeKey](const FConverterNodeClassInfo& InInfo) -> bool { return InInfo.NodeKey == InNodeKey; };
1178   Объявляет — int32 NumRemoved = ConverterNodeList->PotentialConverterNodes.RemoveAll(HasSameNodeKey);
1180   Возвращает NumRemoved > 0
1182 Возвращает false
```

<a id="sym-685105"></a>

## Metasound::Frontend::FNodeClassRegistry::UnregisterConversionNode::__anon1bf86a870902

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1175 · function

```
bool Metasound::Frontend::FNodeClassRegistry::UnregisterConversionNode::__anon1bf86a870902(const FConverterNodeClassInfo& InInfo)
```

Лямбда AST · строки 1175–1177

```
1174 Захват лямбды — [&InNodeKey]
1176 Возвращает InInfo.NodeKey == InNodeKey
```

<a id="sym-685106"></a>

## Metasound::Frontend::FNodeClassRegistry::IsNodeRegistered

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1185 · function

```
bool Metasound::Frontend::FNodeClassRegistry::IsNodeRegistered(const FNodeClassRegistryKey & InKey) const
```

AST · строки 1185–1202

```
1187 Объявляет — auto IsNodeRegisteredInternal = [this, &InKey]() -> bool { UE::TScopeLock Lock(RegistryMapsCriticalSection); return RegisteredNodes.Contains(InKey) || RegisteredNodeTemplates.Contains(InKey); };
1193 Если (IsNodeRegisteredInternal())
1195   Возвращает true
1197 Иначе
1199   Вызывает WaitForAsyncRegistrationInternal(InKey, nullptr /* InAssetPath */)
1200   Возвращает IsNodeRegisteredInternal()
```

<a id="sym-685107"></a>

## Metasound::Frontend::FNodeClassRegistry::IsNodeRegistered::__anon1bf86a870a02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1188 · function

```
bool Metasound::Frontend::FNodeClassRegistry::IsNodeRegistered::__anon1bf86a870a02()
```

Лямбда AST · строки 1188–1191

```
1187 Захват лямбды — [this, &InKey]
1189 Объявляет — UE::TScopeLock Lock(RegistryMapsCriticalSection);
1190 Возвращает RegisteredNodes.Contains(InKey) || RegisteredNodeTemplates.Contains(InKey)
```

<a id="sym-685108"></a>

## Metasound::Frontend::FNodeClassRegistry::IsGraphRegistered

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1204 · function

```
bool Metasound::Frontend::FNodeClassRegistry::IsGraphRegistered(const FGraphRegistryKey & InKey) const
```

AST · строки 1204–1212

```
1206 Вызывает WaitForAsyncGraphRegistration(InKey)
1209 Объявляет — UE::TScopeLock Lock(RegistryMapsCriticalSection);
1210 Возвращает RegisteredGraphs.Contains(InKey)
```

<a id="sym-685109"></a>

## Metasound::Frontend::FNodeClassRegistry::FindDefaultVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1214 · function

```
bool Metasound::Frontend::FNodeClassRegistry::FindDefaultVertexInterface(const FNodeClassRegistryKey & InKey,FVertexInterface & OutVertexInterface) const
```

AST · строки 1214–1227

```
1216 Объявляет — auto GetDefaultVertexInterface = [&OutVertexInterface](const INodeClassRegistryEntry& Entry) { OutVertexInterface = Entry.GetDefaultVertexInterface(); };
1221 Если (AccessNodeEntryThreadSafe(InKey, GetDefaultVertexInterface))
1223   Возвращает true
1226 Возвращает false
```

<a id="sym-685110"></a>

## Metasound::Frontend::FNodeClassRegistry::FindDefaultVertexInterface::__anon1bf86a870b02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1217 · function

```
Metasound::Frontend::FNodeClassRegistry::FindDefaultVertexInterface::__anon1bf86a870b02(const INodeClassRegistryEntry& Entry)
```

Лямбда AST · строки 1217–1219

```
1216 Захват лямбды — [&OutVertexInterface]
1218 Записывает в OutVertexInterface значение Entry.GetDefaultVertexInterface()
```

<a id="sym-685111"></a>

## Metasound::Frontend::FNodeClassRegistry::FindClassInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1229 · function

```
bool Metasound::Frontend::FNodeClassRegistry::FindClassInterface(const FNodeClassRegistryKey & InKey,FClassInterface & OutClassInterface) const
```

AST · строки 1229–1242

```
1231 Объявляет — auto GetClassInterface = [&OutClassInterface](const INodeClassRegistryEntry& Entry) { OutClassInterface = Entry.GetClassInterface(); };
1236 Если (AccessNodeEntryThreadSafe(InKey, GetClassInterface))
1238   Возвращает true
1241 Возвращает false
```

<a id="sym-685112"></a>

## Metasound::Frontend::FNodeClassRegistry::FindClassInterface::__anon1bf86a870c02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1232 · function

```
Metasound::Frontend::FNodeClassRegistry::FindClassInterface::__anon1bf86a870c02(const INodeClassRegistryEntry& Entry)
```

Лямбда AST · строки 1232–1234

```
1231 Захват лямбды — [&OutClassInterface]
1233 Записывает в OutClassInterface значение Entry.GetClassInterface()
```

<a id="sym-685113"></a>

## Metasound::Frontend::FNodeClassRegistry::FindFrontendClassFromRegistered

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1244 · function

```
bool Metasound::Frontend::FNodeClassRegistry::FindFrontendClassFromRegistered(const FNodeClassRegistryKey & InKey,FMetasoundFrontendClass & OutClass) const
```

AST · строки 1244–1263

```
1246 Объявляет — auto SetFrontendClass = [&OutClass](const INodeClassRegistryEntry& Entry) { OutClass = Entry.GetFrontendClass(); };
1251 Если (AccessNodeEntryThreadSafe(InKey, SetFrontendClass))
1253   Возвращает true
1256 Если (const INodeTemplateRegistryEntry* Entry = FindNodeTemplateEntry(InKey))
1258   Записывает в OutClass значение Entry->GetFrontendClass()
1259   Возвращает true
1262 Возвращает false
```

<a id="sym-685114"></a>

## Metasound::Frontend::FNodeClassRegistry::FindFrontendClassFromRegistered::__anon1bf86a870d02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1247 · function

```
Metasound::Frontend::FNodeClassRegistry::FindFrontendClassFromRegistered::__anon1bf86a870d02(const INodeClassRegistryEntry& Entry)
```

Лямбда AST · строки 1247–1249

```
1246 Захват лямбды — [&OutClass]
1248 Записывает в OutClass значение Entry.GetFrontendClass()
```

<a id="sym-685115"></a>

## Metasound::Frontend::FNodeClassRegistry::IsCompatibleNodeConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1265 · function

```
bool Metasound::Frontend::FNodeClassRegistry::IsCompatibleNodeConfiguration(const FNodeClassRegistryKey & InKey,TConstStructView<FMetaSoundFrontendNodeConfiguration> InNodeConfiguration) const
```

AST · строки 1265–1275

```
1267 Объявляет — bool bIsCompatible = false;
1268 Объявляет — auto GetNodeConfigurationCompatibility = [&bIsCompatible, &InNodeConfiguration](const INodeClassRegistryEntry& Entry) { bIsCompatible = Entry.IsCompatibleNodeConfiguration(InNodeConfiguration); };
1273 Вызывает AccessNodeEntryThreadSafe(InKey, GetNodeConfigurationCompatibility)
1274 Возвращает bIsCompatible
```

<a id="sym-685116"></a>

## Metasound::Frontend::FNodeClassRegistry::IsCompatibleNodeConfiguration::__anon1bf86a870e02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1269 · function

```
Metasound::Frontend::FNodeClassRegistry::IsCompatibleNodeConfiguration::__anon1bf86a870e02(const INodeClassRegistryEntry& Entry)
```

Лямбда AST · строки 1269–1271

```
1268 Захват лямбды — [&bIsCompatible, &InNodeConfiguration]
1270 Записывает в bIsCompatible значение Entry.IsCompatibleNodeConfiguration(InNodeConfiguration)
```

<a id="sym-685117"></a>

## Metasound::Frontend::FNodeClassRegistry::CreateFrontendNodeConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1277 · function

```
TInstancedStruct<FMetaSoundFrontendNodeConfiguration> Metasound::Frontend::FNodeClassRegistry::CreateFrontendNodeConfiguration(const FNodeClassRegistryKey & InKey) const
```

AST · строки 1277–1291

```
1279 Объявляет — TInstancedStruct<FMetaSoundFrontendNodeConfiguration> NodeConfiguration;
1280 Объявляет — auto SetNodeConfiguration = [&NodeConfiguration](const INodeClassRegistryEntry& Entry) { NodeConfiguration = Entry.CreateFrontendNodeConfiguration(); };
1285 Вызывает AccessNodeEntryThreadSafe(InKey, SetNodeConfiguration)
1290 Возвращает NodeConfiguration
```

<a id="sym-685118"></a>

## Metasound::Frontend::FNodeClassRegistry::CreateFrontendNodeConfiguration::__anon1bf86a870f02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1281 · function

```
Metasound::Frontend::FNodeClassRegistry::CreateFrontendNodeConfiguration::__anon1bf86a870f02(const INodeClassRegistryEntry& Entry)
```

Лямбда AST · строки 1281–1283

```
1280 Захват лямбды — [&NodeConfiguration]
1282 Записывает в NodeConfiguration значение Entry.CreateFrontendNodeConfiguration()
```

<a id="sym-685119"></a>

## Metasound::Frontend::FNodeClassRegistry::FindImplementedInterfacesFromRegistered

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1293 · function

```
bool Metasound::Frontend::FNodeClassRegistry::FindImplementedInterfacesFromRegistered(const Metasound::Frontend::FNodeClassRegistryKey & InKey,TSet<FMetasoundFrontendVersion> & OutInterfaceVersions) const
```

AST · строки 1293–1309

```
1295 Объявляет — bool bDidCopy = false;
1297 Объявляет — auto CopyImplementedInterfaces = [&OutInterfaceVersions, &bDidCopy](const INodeClassRegistryEntry& Entry) { if (const TSet<FMetasoundFrontendVersion>* Interfaces = Entry.GetImplementedInterfaces()) { OutInterfaceVersions = *Interfaces; bDidCopy = true; } };
1306 Вызывает AccessNodeEntryThreadSafe(InKey, CopyImplementedInterfaces)
1308 Возвращает bDidCopy
```

<a id="sym-685120"></a>

## Metasound::Frontend::FNodeClassRegistry::FindImplementedInterfacesFromRegistered::__anon1bf86a871002

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1298 · function

```
Metasound::Frontend::FNodeClassRegistry::FindImplementedInterfacesFromRegistered::__anon1bf86a871002(const INodeClassRegistryEntry& Entry)
```

Лямбда AST · строки 1298–1304

```
1297 Захват лямбды — [&OutInterfaceVersions, &bDidCopy]
1299 Если (const TSet<FMetasoundFrontendVersion>* Interfaces = Entry.GetImplementedInterfaces())
1301   Записывает в OutInterfaceVersions значение *Interfaces
1302   Записывает в bDidCopy значение true
```

<a id="sym-685121"></a>

## Metasound::Frontend::FNodeClassRegistry::FindInputNodeRegistryKeyForDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1311 · function

```
bool Metasound::Frontend::FNodeClassRegistry::FindInputNodeRegistryKeyForDataType(const FName & InDataTypeName,const EMetasoundFrontendVertexAccessType InAccessType,FNodeClassRegistryKey & OutKey)
```

AST · строки 1311–1344

```
1313 Объявляет — FMetasoundFrontendClass Class;
1314 Выбор ветви — switch (InAccessType)
1316   Ветка EMetasoundFrontendVertexAccessType::Reference
1318     Если (IDataTypeRegistry::Get().GetFrontendInputClass(InDataTypeName, Class))
1320       Записывает в OutKey значение FNodeClassRegistryKey(Class.Metadata)
1321       Возвращает true
1324     Выходит из ближайшего цикла или switch — break;
1326   Ветка EMetasoundFrontendVertexAccessType::Value
1328     Если (IDataTypeRegistry::Get().GetFrontendConstructorInputClass(InDataTypeName, Class))
1330       Записывает в OutKey значение FNodeClassRegistryKey(Class.Metadata)
1331       Возвращает true
1334     Выходит из ближайшего цикла или switch — break;
1336   Ветка default
1337   Ветка EMetasoundFrontendVertexAccessType::Unset
1339     Возвращает false
1343 Возвращает false
```

<a id="sym-685122"></a>

## Metasound::Frontend::FNodeClassRegistry::FindVariableNodeRegistryKeyForDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1346 · function

```
bool Metasound::Frontend::FNodeClassRegistry::FindVariableNodeRegistryKeyForDataType(const FName & InDataTypeName,FNodeClassRegistryKey & OutKey)
```

AST · строки 1346–1355

```
1348 Объявляет — FMetasoundFrontendClass Class;
1349 Если (IDataTypeRegistry::Get().GetFrontendLiteralClass(InDataTypeName, Class))
1351   Записывает в OutKey значение FNodeClassRegistryKey(Class.Metadata)
1352   Возвращает true
1354 Возвращает false
```

<a id="sym-685123"></a>

## Metasound::Frontend::FNodeClassRegistry::FindOutputNodeRegistryKeyForDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1357 · function

```
bool Metasound::Frontend::FNodeClassRegistry::FindOutputNodeRegistryKeyForDataType(const FName & InDataTypeName,const EMetasoundFrontendVertexAccessType InAccessType,FNodeClassRegistryKey & OutKey)
```

AST · строки 1357–1384

```
1359 Объявляет — FMetasoundFrontendClass Class;
1360 Выбор ветви — switch (InAccessType)
1362   Ветка EMetasoundFrontendVertexAccessType::Reference
1364     Если (IDataTypeRegistry::Get().GetFrontendOutputClass(InDataTypeName, Class))
1366       Записывает в OutKey значение FNodeClassRegistryKey(Class.Metadata)
1367       Возвращает true
1370     Выходит из ближайшего цикла или switch — break;
1372   Ветка EMetasoundFrontendVertexAccessType::Value
1374     Если (IDataTypeRegistry::Get().GetFrontendConstructorOutputClass(InDataTypeName, Class))
1376       Записывает в OutKey значение FNodeClassRegistryKey(Class.Metadata)
1377       Возвращает true
1380     Выходит из ближайшего цикла или switch — break;
1383 Возвращает false
```

<a id="sym-685124"></a>

## Metasound::Frontend::FNodeClassRegistry::IterateRegistry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1386 · function

```
void Metasound::Frontend::FNodeClassRegistry::IterateRegistry(FIterateMetasoundFrontendClassFunction InIterFunc,EMetasoundFrontendClassType InClassType) const
```

AST · строки 1386–1410

```
1388 Вызывает UE_LOGF(LogMetaSound, Verbose, "Calling FMetasoundRegistryContainer::IterateRegistry(...) is can be slow and prone to deadlocks because it locks the registry with a critical section. Please use Metasound::Frontend::ISearchEngine instead")
1390 Объявляет — UE::TScopeLock Lock(RegistryMapsCriticalSection);
1391 Объявляет — auto WrappedFunc = [&](const TPair<FNodeClassRegistryKey, TSharedPtr<INodeClassRegistryEntry, ESPMode::ThreadSafe>>& Pair) { InIterFunc(Pair.Value->GetFrontendClass()); };
1396 Если (EMetasoundFrontendClassType::Invalid == InClassType)
1399   Вызывает Algo::ForEach(RegisteredNodes, WrappedFunc)
1401 Иначе
1404   Объявляет — auto IsMatchingClassType = [&](const TPair<FNodeClassRegistryKey, TSharedPtr<INodeClassRegistryEntry, ESPMode::ThreadSafe>>& Pair) { return Pair.Value->GetFrontendClass().Metadata.GetType() == InClassType; };
1408   Вызывает Algo::ForEachIf(RegisteredNodes, IsMatchingClassType, WrappedFunc)
```

<a id="sym-685125"></a>

## Metasound::Frontend::FNodeClassRegistry::IterateRegistry::__anon1bf86a871102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1392 · function

```
Metasound::Frontend::FNodeClassRegistry::IterateRegistry::__anon1bf86a871102(const TPair<FNodeClassRegistryKey, TSharedPtr<INodeClassRegistryEntry, ESPMode::ThreadSafe>>& Pair)
```

Лямбда AST · строки 1392–1394

```
1391 Захват лямбды — [&]
1393 Вызывает InIterFunc(Pair.Value->GetFrontendClass())
```

<a id="sym-685126"></a>

## Metasound::Frontend::FNodeClassRegistry::IterateRegistry::__anon1bf86a871202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1405 · function

```
Metasound::Frontend::FNodeClassRegistry::IterateRegistry::__anon1bf86a871202(const TPair<FNodeClassRegistryKey, TSharedPtr<INodeClassRegistryEntry, ESPMode::ThreadSafe>>& Pair)
```

Лямбда AST · строки 1405–1407

```
1404 Захват лямбды — [&]
1406 Возвращает Pair.Value->GetFrontendClass().Metadata.GetType() == InClassType
```

<a id="sym-685127"></a>

## Metasound::Frontend::FNodeClassRegistry::AccessNodeEntryThreadSafe

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1412 · function

```
bool Metasound::Frontend::FNodeClassRegistry::AccessNodeEntryThreadSafe(const FNodeClassRegistryKey & InKey,TFunctionRef<void (const INodeClassRegistryEntry &)> InFunc) const
```

AST · строки 1412–1446

```
1414 Объявляет — auto TryAccessNodeEntry = [this, &InKey, &InFunc]() -> bool { UE::TScopeLock Lock(RegistryMapsCriticalSection); if (const TSharedRef<INodeClassRegistryEntry, ESPMode::ThreadSafe>* Entry = RegisteredNodes.Find(InKey)) { InFunc(*(*Entry)); return true; } #if WITH_EDITORONLY_DATA else if (const FNodeMigrationInfo* Migration = NodeMigrations.Find(InKey)) { TArray<const FNodeMigrationInfo*> Migrations; NodeMigrations.MultiFindPointer(InKey, Migrations); for (const FNodeMigrationInfo* Info : Migrations) { UE_LOGF(LogMetaSound, Error, "Node cannot be found because it has been migrated. %ls. Please update your MetaSound Graph or add plugin %ls as a depedency.", *Info->ToString(), *Info->ToPlugin.ToString()); } } #endif // if WITH_EDITORONLY_DATA return false; };
1436 Если (TryAccessNodeEntry())
1438   Возвращает true
1440 Иначе
1443   Вызывает WaitForAsyncRegistrationInternal(InKey, nullptr /* InAssetPath */)
1444   Возвращает TryAccessNodeEntry()
```

<a id="sym-685128"></a>

## Metasound::Frontend::FNodeClassRegistry::AccessNodeEntryThreadSafe::__anon1bf86a871302

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1415 · function

```
bool Metasound::Frontend::FNodeClassRegistry::AccessNodeEntryThreadSafe::__anon1bf86a871302()
```

Лямбда AST · строки 1415–1434

```
1414 Захват лямбды — [this, &InKey, &InFunc]
1416 Объявляет — UE::TScopeLock Lock(RegistryMapsCriticalSection);
1417 Если (const TSharedRef<INodeClassRegistryEntry, ESPMode::ThreadSafe>* Entry = RegisteredNodes.Find(InKey))
1419   Вызывает InFunc(*(*Entry))
1420   Возвращает true
1422 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1423   Вложенное определение — else if (const FNodeMigrationInfo* Migration = NodeMigrations.Find(InKey))
1433 Возвращает false
```

<a id="sym-685129"></a>

## Metasound::Frontend::FNodeClassRegistry::FindNodeTemplateEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1448 · function

```
const INodeTemplateRegistryEntry * Metasound::Frontend::FNodeClassRegistry::FindNodeTemplateEntry(const FNodeClassRegistryKey & InKey) const
```

AST · строки 1448–1457

```
1450 Объявляет — UE::TScopeLock Lock(RegistryMapsCriticalSection);
1451 Если (const TSharedRef<INodeTemplateRegistryEntry, ESPMode::ThreadSafe>* Entry = RegisteredNodeTemplates.Find(InKey))
1453   Возвращает &Entry->Get()
1456 Возвращает nullptr
```

<a id="sym-685130"></a>

## Metasound::Frontend::FNodeClassRegistry::NotifyPluginUnmounted

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1459 · function

```
void Metasound::Frontend::FNodeClassRegistry::NotifyPluginUnmounted(IPlugin & Plugin)
```

AST · строки 1459–1497

```
1461 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::FNodeClassRegistry::NotifyPluginUnmounted)
1463 Объявляет — using namespace UE::Tasks;
1465 Если (!Plugin.CanContainContent())
1467   Завершает вызов без значения
1470 Объявляет — const FString MountPath = Plugin.GetMountedAssetPath();
1471 Объявляет — TArray<FTask> TasksToWaitFor;
1473 Объявляет — UE::TScopeLock Lock(ActiveRegistrationTasksCriticalSection);
1474 Объявляет — FString PackageName;
1475 Перебор — for (TPair<FNodeClassRegistryKey, TArray<FActiveRegistrationTaskInfo>>& TaskInfoPair : ActiveRegistrationTasks)
1477   Перебор — for (FActiveRegistrationTaskInfo& TaskInfo : TaskInfoPair.Value)
1479     Записывает в PackageName значение TaskInfo.AssetPath.GetPackageName().ToString()
1480     Если (PackageName.StartsWith(MountPath))
1482       Если (TaskInfo.CancellationToken.IsValid())
1484         Вызывает TaskInfo.CancellationToken->Cancel()
1485         Вызывает UE_LOGF(LogMetaSound, Display, "Async registration task for plugin '%ls' asset '%ls' canceled on unmount.", *Plugin.GetName(), *TaskInfo.AssetPath.ToString())
1490       Вызывает TasksToWaitFor.Add(TaskInfo.Task)
1496 Вызывает Algo::ForEach(TasksToWaitFor, [] (const FTask& Task) { Task.Wait(); })
```

<a id="sym-685131"></a>

## Metasound::Frontend::FNodeClassRegistry::NotifyPluginUnmounted::__anon1bf86a871402

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1496 · function

```
Metasound::Frontend::FNodeClassRegistry::NotifyPluginUnmounted::__anon1bf86a871402(const FTask& Task)
```

Лямбда AST · строки 1496–1496

```
1496 Захват лямбды — []
1496 Вызывает Task.Wait()
```

<a id="sym-685132"></a>

## Metasound::Frontend::FNodeClassRegistry::WaitForAsyncGraphRegistration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1499 · function

```
void Metasound::Frontend::FNodeClassRegistry::WaitForAsyncGraphRegistration(const FGraphRegistryKey & InKey) const
```

Передаёт управление WaitForAsyncRegistrationInternal с аргументами InKey.NodeKey, &InKey.AssetPath. Сам вызов записан как отдельная инструкция.

AST · строки 1499–1502

```
1501 Вызывает WaitForAsyncRegistrationInternal(InKey.NodeKey, &InKey.AssetPath)
```

<a id="sym-685133"></a>

## Metasound::Frontend::FNodeClassRegistry::WaitForAsyncRegistrationInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1504 · function

```
void Metasound::Frontend::FNodeClassRegistry::WaitForAsyncRegistrationInternal(const FNodeClassRegistryKey & InRegistryKey,const FTopLevelAssetPath * InAssetPath) const
```

AST · строки 1504–1535

```
1506 Объявляет — using namespace UE::Tasks;
1508 Если (AsyncRegistrationPipe.IsInContext())
1511   Вызывает UE_LOGF(LogMetaSound, Verbose, "Async registration pipe is already in context for registering key %ls. Task will not be waited for.", *InRegistryKey.ToString())
1512   Завершает вызов без значения
1515 Объявляет — TArray<FTask> TasksToWaitFor;
1517 Объявляет — UE::TScopeLock Lock(ActiveRegistrationTasksCriticalSection);
1518 Если (const TArray<FActiveRegistrationTaskInfo>* FoundTasks = ActiveRegistrationTasks.Find(InRegistryKey))
1521   Вызывает Algo::TransformIf(*FoundTasks, TasksToWaitFor, [&InAssetPath](const FActiveRegistrationTaskInfo& TaskInfo) { return !InAssetPath || InAssetPath->IsNull() || TaskInfo.AssetPath == *InAssetPath; }, [](const FActiveRegistrationTaskInfo& TaskInfo) { return TaskInfo.Task; })
1527 Перебор — for (const FTask& Task : TasksToWaitFor)
1529   Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::FNodeClassRegistry::WaitForRegistrationTaskToComplete)
1530   Если (Task.IsValid())
1532     Вызывает Task.Wait()
```

<a id="sym-685134"></a>

## Metasound::Frontend::FNodeClassRegistry::WaitForAsyncRegistrationInternal::__anon1bf86a871502

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1522 · function

```
Metasound::Frontend::FNodeClassRegistry::WaitForAsyncRegistrationInternal::__anon1bf86a871502(const FActiveRegistrationTaskInfo& TaskInfo)
```

Лямбда AST · строки 1522–1522

```
1522 Захват лямбды — [&InAssetPath]
1522 Возвращает !InAssetPath || InAssetPath->IsNull() || TaskInfo.AssetPath == *InAssetPath
```

<a id="sym-685135"></a>

## Metasound::Frontend::FNodeClassRegistry::WaitForAsyncRegistrationInternal::__anon1bf86a871602

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1523 · function

```
Metasound::Frontend::FNodeClassRegistry::WaitForAsyncRegistrationInternal::__anon1bf86a871602(const FActiveRegistrationTaskInfo& TaskInfo)
```

Лямбда AST · строки 1523–1523

```
1523 Захват лямбды — []
1523 Возвращает TaskInfo.Task
```

<a id="sym-685136"></a>

## Metasound::Frontend::INodeClassRegistry::Get

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1537 · function

```
INodeClassRegistry * Metasound::Frontend::INodeClassRegistry::Get()
```

AST · строки 1537–1540

```
1539 Возвращает &Metasound::Frontend::FNodeClassRegistry::Get()
```

<a id="sym-685137"></a>

## Metasound::Frontend::INodeClassRegistry::GetChecked

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1542 · function

```
INodeClassRegistry & Metasound::Frontend::INodeClassRegistry::GetChecked()
```

Возвращает результат Metasound::Frontend::FNodeClassRegistry::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1542–1545

```
1544 Возвращает Metasound::Frontend::FNodeClassRegistry::Get()
```

<a id="sym-685138"></a>

## Metasound::Frontend::INodeClassRegistry::ShutdownMetasoundFrontend

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1547 · function

```
void Metasound::Frontend::INodeClassRegistry::ShutdownMetasoundFrontend()
```

Передаёт управление Metasound::Frontend::FNodeClassRegistry::Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1547–1550

```
1549 Вызывает Metasound::Frontend::FNodeClassRegistry::Shutdown()
```

<a id="sym-685139"></a>

## Metasound::Frontend::INodeClassRegistry::GetFrontendClassFromRegistered

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1552 · function

```
bool Metasound::Frontend::INodeClassRegistry::GetFrontendClassFromRegistered(const FNodeClassRegistryKey & InKey,FMetasoundFrontendClass & OutClass)
```

AST · строки 1552–1562

```
1554 Объявляет — INodeClassRegistry* Registry = INodeClassRegistry::Get();
1556 Если (ensure(nullptr != Registry))
1558   Возвращает Registry->FindFrontendClassFromRegistered(InKey, OutClass)
1561 Возвращает false
```

<a id="sym-685140"></a>

## Metasound::Frontend::INodeClassRegistry::GetInputNodeRegistryKeyForDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1565 · function

```
bool Metasound::Frontend::INodeClassRegistry::GetInputNodeRegistryKeyForDataType(const FName & InDataTypeName,const EMetasoundFrontendVertexAccessType InAccessType,FNodeClassRegistryKey & OutKey)
```

AST · строки 1565–1572

```
1567 Если (INodeClassRegistry* Registry = INodeClassRegistry::Get())
1569   Возвращает Registry->FindInputNodeRegistryKeyForDataType(InDataTypeName, InAccessType, OutKey)
1571 Возвращает false
```

<a id="sym-685141"></a>

## Metasound::Frontend::INodeClassRegistry::GetVariableNodeRegistryKeyForDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1574 · function

```
bool Metasound::Frontend::INodeClassRegistry::GetVariableNodeRegistryKeyForDataType(const FName & InDataTypeName,FNodeClassRegistryKey & OutKey)
```

AST · строки 1574–1581

```
1576 Если (INodeClassRegistry* Registry = INodeClassRegistry::Get())
1578   Возвращает Registry->FindVariableNodeRegistryKeyForDataType(InDataTypeName, OutKey)
1580 Возвращает false
```

<a id="sym-685142"></a>

## Metasound::Frontend::INodeClassRegistry::GetOutputNodeRegistryKeyForDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistry.cpp, строка 1583 · function

```
bool Metasound::Frontend::INodeClassRegistry::GetOutputNodeRegistryKeyForDataType(const FName & InDataTypeName,const EMetasoundFrontendVertexAccessType InVertexAccessType,FNodeClassRegistryKey & OutKey)
```

AST · строки 1583–1590

```
1585 Если (INodeClassRegistry* Registry = INodeClassRegistry::Get())
1587   Возвращает Registry->FindOutputNodeRegistryKeyForDataType(InDataTypeName, InVertexAccessType, OutKey)
1589 Возвращает false
```

<a id="sym-685143"></a>

## Metasound::Frontend::INodeTemplateRegistryEntry::~INodeTemplateRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 36 · prototype

```
Metasound::Frontend::INodeTemplateRegistryEntry::~INodeTemplateRegistryEntry()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-685144"></a>

## Metasound::Frontend::INodeTemplateRegistryEntry::GetClassInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 39 · prototype

```
const FNodeClassInfo & Metasound::Frontend::INodeTemplateRegistryEntry::GetClassInfo() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685043)

<a id="sym-685145"></a>

## Metasound::Frontend::INodeTemplateRegistryEntry::GetFrontendClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 42 · prototype

```
const FMetasoundFrontendClass & Metasound::Frontend::INodeTemplateRegistryEntry::GetFrontendClass() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-685146"></a>

## Metasound::Frontend::FNodeClassRegistry::FNodeClassRegistry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 49 · prototype

```
Metasound::Frontend::FNodeClassRegistry::FNodeClassRegistry()
```

[Разбор связанной реализации](symbols-0686.md#sym-685065)

<a id="sym-685147"></a>

## Metasound::Frontend::FNodeClassRegistry::FNodeClassRegistry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 52 · prototype

```
Metasound::Frontend::FNodeClassRegistry::FNodeClassRegistry(const FNodeClassRegistry &)
```

Явное объявление · строки 52–52

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-685148"></a>

## Metasound::Frontend::FNodeClassRegistry::operator =

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 53 · prototype

```
FNodeClassRegistry & Metasound::Frontend::FNodeClassRegistry::operator =(const FNodeClassRegistry &)
```

Явное объявление · строки 53–53

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-685149"></a>

## Metasound::Frontend::FNodeClassRegistry::Get

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 55 · prototype

```
FNodeClassRegistry & Metasound::Frontend::FNodeClassRegistry::Get()
```

[Разбор связанной реализации](symbols-0686.md#sym-685063)

<a id="sym-685150"></a>

## Metasound::Frontend::FNodeClassRegistry::Shutdown

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 56 · prototype

```
void Metasound::Frontend::FNodeClassRegistry::Shutdown()
```

[Разбор связанной реализации](symbols-0686.md#sym-685064)

<a id="sym-685151"></a>

## Metasound::Frontend::FNodeClassRegistry::~FNodeClassRegistry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 58 · prototype

```
Metasound::Frontend::FNodeClassRegistry::~FNodeClassRegistry()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-685152"></a>

## Metasound::Frontend::FNodeClassRegistry::EnqueueInitCommand

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 61 · prototype

```
bool Metasound::Frontend::FNodeClassRegistry::EnqueueInitCommand(TUniqueFunction<void ()> && InFunc)
```

[Разбор связанной реализации](symbols-0686.md#sym-685067)

Комментарий исходника

```
Add a function to the init command array.
```

<a id="sym-685153"></a>

## Metasound::Frontend::FNodeClassRegistry::SetObjectReferencer

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 63 · prototype

```
void Metasound::Frontend::FNodeClassRegistry::SetObjectReferencer(TUniquePtr<IObjectReferencer> InReferencer)
```

[Разбор связанной реализации](symbols-0686.md#sym-685068)

<a id="sym-685154"></a>

## Metasound::Frontend::FNodeClassRegistry::RegisterPendingNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 66 · prototype

```
void Metasound::Frontend::FNodeClassRegistry::RegisterPendingNodes()
```

[Разбор связанной реализации](symbols-0686.md#sym-685066)

Комментарий исходника

```
This is called on module startup. This invokes any registration commands enqueued by our registration macros.
```

<a id="sym-685155"></a>

## Metasound::Frontend::FNodeClassRegistry::WaitForAsyncGraphRegistration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 69 · prototype

```
void Metasound::Frontend::FNodeClassRegistry::WaitForAsyncGraphRegistration(const FGraphRegistryKey & InRegistryKey) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685132)

Комментарий исходника

```
Wait for async graph registration to complete for a specific graph
```

<a id="sym-685156"></a>

## Metasound::Frontend::FNodeClassRegistry::GetGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 74 · prototype

```
TSharedPtr<const FGraph> Metasound::Frontend::FNodeClassRegistry::GetGraph(const FGraphRegistryKey & InRegistryKey) const
```

Комментарий исходника

```
Retrieve a registered graph.

If the graph is registered asynchronously, this will wait until the registration task has completed.
```

<a id="sym-685157"></a>

## Metasound::Frontend::FNodeClassRegistry::RegisterNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 82 · prototype

```
FNodeClassRegistryKey Metasound::Frontend::FNodeClassRegistry::RegisterNode(TUniquePtr<Metasound::Frontend::INodeClassRegistryEntry> && InEntry)
```

Комментарий исходника

```
Register external node with the frontend.

@param InEntry - Entry to register.

@return True on success.
```

<a id="sym-685158"></a>

## Metasound::Frontend::FNodeClassRegistry::UnregisterNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 83 · prototype

```
bool Metasound::Frontend::FNodeClassRegistry::UnregisterNode(const FNodeClassRegistryKey & InKey)
```

[Разбор связанной реализации](symbols-0686.md#sym-685101)

<a id="sym-685159"></a>

## Metasound::Frontend::FNodeClassRegistry::RegisterNodeMigration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 86 · prototype

```
bool Metasound::Frontend::FNodeClassRegistry::RegisterNodeMigration(const FNodeMigrationInfo & InMigrationInfo)
```

[Разбор связанной реализации](symbols-0686.md#sym-685089)

<a id="sym-685160"></a>

## Metasound::Frontend::FNodeClassRegistry::UnregisterNodeMigration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 87 · prototype

```
bool Metasound::Frontend::FNodeClassRegistry::UnregisterNodeMigration(const FNodeMigrationInfo & InMigrationInfo)
```

[Разбор связанной реализации](symbols-0686.md#sym-685090)

<a id="sym-685161"></a>

## Metasound::Frontend::FNodeClassRegistry::GetOwningPluginName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 88 · prototype

```
FName Metasound::Frontend::FNodeClassRegistry::GetOwningPluginName(const FNodeClassRegistryKey & InKey) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685091)

<a id="sym-685162"></a>

## Metasound::Frontend::FNodeClassRegistry::GetOwningModuleName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 89 · prototype

```
FName Metasound::Frontend::FNodeClassRegistry::GetOwningModuleName(const FNodeClassRegistryKey & InKey) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685093)

<a id="sym-685163"></a>

## Metasound::Frontend::FNodeClassRegistry::RegisterCustomNodeUpdateTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 91 · prototype

```
void Metasound::Frontend::FNodeClassRegistry::RegisterCustomNodeUpdateTransform(const FMetasoundFrontendClassName & ClassName,int32 MajorVersion,const TSharedRef<const FBaseNodeUpdateTransform> & InTransform)
```

[Разбор связанной реализации](symbols-0686.md#sym-685096)

<a id="sym-685164"></a>

## Metasound::Frontend::FNodeClassRegistry::UnregisterCustomNodeUpdateTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 93 · prototype

```
bool Metasound::Frontend::FNodeClassRegistry::UnregisterCustomNodeUpdateTransform(const FMetasoundFrontendClassName & ClassName,int32 MajorVersion)
```

[Разбор связанной реализации](symbols-0686.md#sym-685098)

<a id="sym-685165"></a>

## Metasound::Frontend::FNodeClassRegistry::FindCustomNodeUpdateTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 95 · prototype

```
const TSharedPtr<const FBaseNodeUpdateTransform> Metasound::Frontend::FNodeClassRegistry::FindCustomNodeUpdateTransform(const FMetasoundFrontendClassName & ClassName,int32 MajorVersion) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685097)

<a id="sym-685166"></a>

## Metasound::Frontend::FNodeClassRegistry::IsNodeRegistered

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 98 · prototype

```
bool Metasound::Frontend::FNodeClassRegistry::IsNodeRegistered(const FNodeClassRegistryKey & InKey) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685106)

<a id="sym-685167"></a>

## Metasound::Frontend::FNodeClassRegistry::IsGraphRegistered

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 99 · prototype

```
bool Metasound::Frontend::FNodeClassRegistry::IsGraphRegistered(const FGraphRegistryKey & InKey) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685108)

<a id="sym-685168"></a>

## Metasound::Frontend::FNodeClassRegistry::RegisterConversionNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 101 · prototype

```
bool Metasound::Frontend::FNodeClassRegistry::RegisterConversionNode(const FConverterNodeClassRegistryKey & InConversionKey,const FConverterNodeInfo & InNodeInfo)
```

[Разбор связанной реализации](symbols-0686.md#sym-685103)

<a id="sym-685169"></a>

## Metasound::Frontend::FNodeClassRegistry::UnregisterConversionNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 102 · prototype

```
bool Metasound::Frontend::FNodeClassRegistry::UnregisterConversionNode(const FConverterNodeClassRegistryKey & InConversionKey,const FNodeClassRegistryKey & InNodeKey)
```

[Разбор связанной реализации](symbols-0686.md#sym-685104)

<a id="sym-685170"></a>

## Metasound::Frontend::FNodeClassRegistry::IterateRegistry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 105 · prototype

```
void Metasound::Frontend::FNodeClassRegistry::IterateRegistry(FIterateMetasoundFrontendClassFunction InIterFunc,EMetasoundFrontendClassType InClassType=EMetasoundFrontendClassType::Invalid) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685124)

<a id="sym-685171"></a>

## Metasound::Frontend::FNodeClassRegistry::FindDefaultVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 108 · prototype

```
bool Metasound::Frontend::FNodeClassRegistry::FindDefaultVertexInterface(const FNodeClassRegistryKey & InKey,FVertexInterface & OutVertexInterface) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685109)

Комментарий исходника

```
Find Frontend class data.
```

<a id="sym-685172"></a>

## Metasound::Frontend::FNodeClassRegistry::FindClassInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 109 · prototype

```
bool Metasound::Frontend::FNodeClassRegistry::FindClassInterface(const FNodeClassRegistryKey & InKey,FClassInterface & OutClassInterface) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685111)

<a id="sym-685173"></a>

## Metasound::Frontend::FNodeClassRegistry::FindFrontendClassFromRegistered

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 111 · prototype

```
bool Metasound::Frontend::FNodeClassRegistry::FindFrontendClassFromRegistered(const FNodeClassRegistryKey & InKey,FMetasoundFrontendClass & OutClass) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685113)

<a id="sym-685174"></a>

## Metasound::Frontend::FNodeClassRegistry::IsCompatibleNodeConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 113 · prototype

```
bool Metasound::Frontend::FNodeClassRegistry::IsCompatibleNodeConfiguration(const FNodeClassRegistryKey & InKey,TConstStructView<FMetaSoundFrontendNodeConfiguration> InNodeConfiguration) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685115)

<a id="sym-685175"></a>

## Metasound::Frontend::FNodeClassRegistry::CreateFrontendNodeConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 114 · prototype

```
TInstancedStruct<FMetaSoundFrontendNodeConfiguration> Metasound::Frontend::FNodeClassRegistry::CreateFrontendNodeConfiguration(const FNodeClassRegistryKey & InKey) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685117)

<a id="sym-685176"></a>

## Metasound::Frontend::FNodeClassRegistry::FindImplementedInterfacesFromRegistered

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 116 · prototype

```
bool Metasound::Frontend::FNodeClassRegistry::FindImplementedInterfacesFromRegistered(const Metasound::Frontend::FNodeClassRegistryKey & InKey,TSet<FMetasoundFrontendVersion> & OutInterfaceVersions) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685119)

<a id="sym-685177"></a>

## Metasound::Frontend::FNodeClassRegistry::FindInputNodeRegistryKeyForDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 118 · prototype

```
bool Metasound::Frontend::FNodeClassRegistry::FindInputNodeRegistryKeyForDataType(const FName & InDataTypeName,const EMetasoundFrontendVertexAccessType InAccessType,FNodeClassRegistryKey & OutKey)
```

[Разбор связанной реализации](symbols-0686.md#sym-685121)

<a id="sym-685178"></a>

## Metasound::Frontend::FNodeClassRegistry::FindVariableNodeRegistryKeyForDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 119 · prototype

```
bool Metasound::Frontend::FNodeClassRegistry::FindVariableNodeRegistryKeyForDataType(const FName & InDataTypeName,FNodeClassRegistryKey & OutKey)
```

[Разбор связанной реализации](symbols-0686.md#sym-685122)

<a id="sym-685179"></a>

## Metasound::Frontend::FNodeClassRegistry::FindOutputNodeRegistryKeyForDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 120 · prototype

```
bool Metasound::Frontend::FNodeClassRegistry::FindOutputNodeRegistryKeyForDataType(const FName & InDataTypeName,const EMetasoundFrontendVertexAccessType InAccessType,FNodeClassRegistryKey & OutKey)
```

[Разбор связанной реализации](symbols-0686.md#sym-685123)

<a id="sym-685180"></a>

## Metasound::Frontend::FNodeClassRegistry::CreateNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 123 · prototype

```
TUniquePtr<Metasound::INode> Metasound::Frontend::FNodeClassRegistry::CreateNode(const FNodeClassRegistryKey & InKey,Metasound::FNodeData InNodeData) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685069)

Комментарий исходника

```
Create a new instance of a C++ implemented node from the registry.
```

<a id="sym-685181"></a>

## Metasound::Frontend::FNodeClassRegistry::GetPossibleConverterNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 127 · prototype

```
TArray<FConverterNodeInfo> Metasound::Frontend::FNodeClassRegistry::GetPossibleConverterNodes(const FName & FromDataType,const FName & ToDataType)
```

Комментарий исходника

```
Returns a list of possible nodes to use to convert from FromDataType to ToDataType.
Returns an empty array if none are available.
```

<a id="sym-685182"></a>

## Metasound::Frontend::FNodeClassRegistry::NotifyPluginUnmounted

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 133 · prototype

```
void Metasound::Frontend::FNodeClassRegistry::NotifyPluginUnmounted(IPlugin & Plugin)
```

[Разбор связанной реализации](symbols-0686.md#sym-685130)

Комментарий исходника

```
Cancels async graphs contained in the given directory and waits for all
associated unregistration tasks associated with the given plugin to complete
such that subsequent call to GC all remaining plugin-specific content is not
being blocked by in-flight registration tasks.
```

<a id="sym-685183"></a>

## Metasound::Frontend::FNodeClassRegistry::RegisterGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 136 · prototype

```
FGraphRegistryKey Metasound::Frontend::FNodeClassRegistry::RegisterGraph(const TScriptInterface<IMetaSoundDocumentInterface> & InDocumentInterface,TArrayView<const FGuid> InPageOrder)
```

[Разбор связанной реализации](symbols-0686.md#sym-685073)

Комментарий исходника

```
Register a graph from an IMetaSoundDocumentInterface
```

<a id="sym-685184"></a>

## Metasound::Frontend::FNodeClassRegistry::UnregisterGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 139 · prototype

```
bool Metasound::Frontend::FNodeClassRegistry::UnregisterGraph(const FGraphRegistryKey & InRegistryKey,const TScriptInterface<IMetaSoundDocumentInterface> & InDocumentInterface)
```

[Разбор связанной реализации](symbols-0686.md#sym-685083)

Комментарий исходника

```
Unregister a graph
```

<a id="sym-685185"></a>

## Metasound::Frontend::FNodeClassRegistry::RegisterNodeTemplate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 142 · prototype

```
FNodeClassRegistryKey Metasound::Frontend::FNodeClassRegistry::RegisterNodeTemplate(TUniquePtr<Metasound::Frontend::INodeTemplateRegistryEntry> && InEntry)
```

Комментарий исходника

```
Private implementation until hardened and used for template nodes other than reroutes.
```

<a id="sym-685186"></a>

## Metasound::Frontend::FNodeClassRegistry::UnregisterNodeTemplate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 143 · prototype

```
bool Metasound::Frontend::FNodeClassRegistry::UnregisterNodeTemplate(const FNodeClassRegistryKey & InKey)
```

[Разбор связанной реализации](symbols-0686.md#sym-685102)

<a id="sym-685187"></a>

## Metasound::Frontend::FNodeClassRegistry::CreateTransactionStream

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 146 · prototype

```
TUniquePtr<FNodeClassRegistryTransactionStream> Metasound::Frontend::FNodeClassRegistry::CreateTransactionStream()
```

[Разбор связанной реализации](symbols-0686.md#sym-685072)

Комментарий исходника

```
Create a transaction stream for any newly transactions
```

<a id="sym-685188"></a>

## Metasound::Frontend::FNodeClassRegistry::BuildAndRegisterGraphFromDocument

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 160 · prototype

```
void Metasound::Frontend::FNodeClassRegistry::BuildAndRegisterGraphFromDocument(const FMetasoundFrontendDocument & InDocument,const FProxyDataCache & InProxyDataCache,const FGraphRegistryKey & InGraphRegistryKey,TArrayView<const FGuid> InPageOrder)
```

[Разбор связанной реализации](symbols-0686.md#sym-685062)

<a id="sym-685189"></a>

## Metasound::Frontend::FNodeClassRegistry::AddRegistrationTask

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 162 · prototype

```
void Metasound::Frontend::FNodeClassRegistry::AddRegistrationTask(const FGraphRegistryKey & InKey,FActiveRegistrationTaskInfo && TaskInfo)
```

[Разбор связанной реализации](symbols-0686.md#sym-685076)

<a id="sym-685190"></a>

## Metasound::Frontend::FNodeClassRegistry::RemoveRegistrationTask

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 163 · prototype

```
void Metasound::Frontend::FNodeClassRegistry::RemoveRegistrationTask(const FGraphRegistryKey & InKey,int32 InRegistrationTaskID,FNodeClassRegistryTransaction::ETransactionType TransactionType)
```

[Разбор связанной реализации](symbols-0686.md#sym-685077)

<a id="sym-685191"></a>

## Metasound::Frontend::FNodeClassRegistry::AddDocumentReference

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 167 · prototype

```
void Metasound::Frontend::FNodeClassRegistry::AddDocumentReference(TScriptInterface<IMetaSoundDocumentInterface> DocumentInterface)
```

[Разбор связанной реализации](symbols-0686.md#sym-685079)

Комментарий исходника

```
Adds reference to document's owning UObject to internal ObjectReferencer,
indicating async registration/unregistration task(s) are depending on it.
```

<a id="sym-685192"></a>

## Metasound::Frontend::FNodeClassRegistry::RemoveDocumentReference

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 171 · prototype

```
void Metasound::Frontend::FNodeClassRegistry::RemoveDocumentReference(TScriptInterface<IMetaSoundDocumentInterface> DocumentInterface)
```

[Разбор связанной реализации](symbols-0686.md#sym-685080)

Комментарий исходника

```
Removes reference to document's owning UObject from internal ObjectReferencer,
indicating async registration/unregistration task(s) are no longer depending on it.
```

<a id="sym-685193"></a>

## Metasound::Frontend::FNodeClassRegistry::UnregisterNodeInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 173 · prototype

```
bool Metasound::Frontend::FNodeClassRegistry::UnregisterNodeInternal(const FNodeClassRegistryKey & InKey)
```

[Разбор связанной реализации](symbols-0686.md#sym-685100)

<a id="sym-685194"></a>

## Metasound::Frontend::FNodeClassRegistry::RegisterNodeInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 174 · prototype

```
FNodeClassRegistryKey Metasound::Frontend::FNodeClassRegistry::RegisterNodeInternal(TUniquePtr<INodeClassRegistryEntry> && InEntry)
```

[Разбор связанной реализации](symbols-0686.md#sym-685086)

<a id="sym-685195"></a>

## Metasound::Frontend::FNodeClassRegistry::WaitForAsyncRegistrationInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 178 · prototype

```
void Metasound::Frontend::FNodeClassRegistry::WaitForAsyncRegistrationInternal(const FNodeClassRegistryKey & InRegistryKey,const FTopLevelAssetPath * InAssetPath) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685133)

<a id="sym-685196"></a>

## Metasound::Frontend::FNodeClassRegistry::RegisterGraphInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 180 · prototype

```
void Metasound::Frontend::FNodeClassRegistry::RegisterGraphInternal(const FGraphRegistryKey & InKey,TSharedPtr<const FGraph> InGraph)
```

[Разбор связанной реализации](symbols-0686.md#sym-685081)

<a id="sym-685197"></a>

## Metasound::Frontend::FNodeClassRegistry::UnregisterGraphInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 181 · prototype

```
bool Metasound::Frontend::FNodeClassRegistry::UnregisterGraphInternal(const FGraphRegistryKey & InKey)
```

[Разбор связанной реализации](symbols-0686.md#sym-685082)

<a id="sym-685198"></a>

## Metasound::Frontend::FNodeClassRegistry::AccessNodeEntryThreadSafe

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 188 · prototype

```
bool Metasound::Frontend::FNodeClassRegistry::AccessNodeEntryThreadSafe(const FNodeClassRegistryKey & InKey,TFunctionRef<void (const INodeClassRegistryEntry &)> InFunc) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685127)

Комментарий исходника

```
Access a node entry safely. Node entries can be added/removed asynchronously. Functions passed to this method will be
executed in a manner where access to the node registry entry is safe from threading issues.

@returns true if a node registry entry was found and the function executed. False if the entry was not
found and the function not executed.
```

<a id="sym-685199"></a>

## Metasound::Frontend::FNodeClassRegistry::FindNodeTemplateEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 190 · prototype

```
const INodeTemplateRegistryEntry * Metasound::Frontend::FNodeClassRegistry::FindNodeTemplateEntry(const FNodeClassRegistryKey & InKey) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685129)

<a id="sym-685200"></a>

## Metasound::Frontend::FNodeClassRegistry::IsCustomNodeUpdateTransformWellFormed

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeClassRegistryPrivate.h, строка 192 · prototype

```
bool Metasound::Frontend::FNodeClassRegistry::IsCustomNodeUpdateTransformWellFormed(const FMetasoundFrontendClassName & ClassName,int32 MajorVersion,const TSharedRef<const FBaseNodeUpdateTransform> & InTransform)
```

[Разбор связанной реализации](symbols-0686.md#sym-685095)

<a id="sym-685201"></a>

## Metasound::Frontend::FBaseNodeController::FBaseNodeController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 25 · function

```
Metasound::Frontend::FBaseNodeController::FBaseNodeController(const FBaseNodeController::FInitParams & InParams)
```

AST · строки 25–41

```
26 Инициализирует — : NodePtr(InParams.NodePtr) , ClassPtr(InParams.ClassPtr) , OwningGraph(InParams.OwningGraph)
30 Если (FMetasoundFrontendNode* Node = NodePtr.Get())
32   Если (const FMetasoundFrontendClass* Class = ClassPtr.Get())
34     Если (Node->ClassID != Class->ID)
36       Вызывает UE_LOGF(LogMetaSound, Warning, "Changing node's class id from [ClassID:%ls] to [ClassID:%ls]", *Node->ClassID.ToString(), *Class->ID.ToString())
37       Записывает в Node->ClassID значение Class->ID
```

<a id="sym-685202"></a>

## Metasound::Frontend::FBaseNodeController::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 43 · function

```
bool Metasound::Frontend::FBaseNodeController::IsValid() const
```

AST · строки 43–46

```
45 Возвращает OwningGraph->IsValid() && (nullptr != NodePtr.Get()) && (nullptr != ClassPtr.Get())
```

<a id="sym-685203"></a>

## Metasound::Frontend::FBaseNodeController::GetOwningGraphClassID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 48 · function

```
FGuid Metasound::Frontend::FBaseNodeController::GetOwningGraphClassID() const
```

Возвращает результат OwningGraph->GetClassID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает OwningGraph->GetClassID()
```

<a id="sym-685204"></a>

## Metasound::Frontend::FBaseNodeController::GetOwningGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 53 · function

```
FGraphHandle Metasound::Frontend::FBaseNodeController::GetOwningGraph()
```

AST · строки 53–56

```
55 Возвращает OwningGraph
```

<a id="sym-685205"></a>

## Metasound::Frontend::FBaseNodeController::GetOwningGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 58 · function

```
FConstGraphHandle Metasound::Frontend::FBaseNodeController::GetOwningGraph() const
```

AST · строки 58–61

```
60 Возвращает OwningGraph
```

<a id="sym-685206"></a>

## Metasound::Frontend::FBaseNodeController::GetID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 63 · function

```
FGuid Metasound::Frontend::FBaseNodeController::GetID() const
```

AST · строки 63–70

```
65 Если (const FMetasoundFrontendNode* Node = NodePtr.Get())
67   Возвращает Node->GetID()
69 Возвращает Metasound::FrontendInvalidID
```

<a id="sym-685207"></a>

## Metasound::Frontend::FBaseNodeController::GetClassID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 72 · function

```
FGuid Metasound::Frontend::FBaseNodeController::GetClassID() const
```

AST · строки 72–79

```
74 Если (const FMetasoundFrontendClass* Class = ClassPtr.Get())
76   Возвращает Class->ID
78 Возвращает Metasound::FrontendInvalidID
```

<a id="sym-685208"></a>

## Metasound::Frontend::FBaseNodeController::GetInputLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 81 · function

```
const FMetasoundFrontendLiteral * Metasound::Frontend::FBaseNodeController::GetInputLiteral(const FGuid & InVertexID) const
```

AST · строки 81–95

```
83 Если (const FMetasoundFrontendNode* Node = NodePtr.Get())
85   Перебор — for (const FMetasoundFrontendVertexLiteral& VertexLiteral : Node->InputLiterals)
87     Если (VertexLiteral.VertexID == InVertexID)
89       Возвращает &VertexLiteral.Value
94 Возвращает nullptr
```

<a id="sym-685209"></a>

## Metasound::Frontend::FBaseNodeController::SetInputLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 97 · function

```
void Metasound::Frontend::FBaseNodeController::SetInputLiteral(const FMetasoundFrontendVertexLiteral & InVertexLiteral)
```

AST · строки 97–162

```
99 Если (FMetasoundFrontendNode* Node = NodePtr.Get())
101   Объявляет — auto IsInputVertex = [InVertexLiteral] (const FMetasoundFrontendVertex& Vertex) { return InVertexLiteral.VertexID == Vertex.VertexID; };
106   Объявляет — FMetasoundFrontendNodeInterface& NodeInterface = Node->Interface;
107   Если (!ensure(NodeInterface.Inputs.ContainsByPredicate(IsInputVertex)))
109     Завершает вызов без значения
112   Перебор — for (FMetasoundFrontendVertexLiteral& VertexLiteral : Node->InputLiterals)
114     Если (VertexLiteral.VertexID == InVertexLiteral.VertexID)
118       Объявляет — bool bSettingToClassDefaultLiteral = false;
119       Объявляет — bool bSettingFromClassDefaultLiteralToMatchingType = false;
121       Объявляет — auto GetInputWithVertexID = [InVertexID = VertexLiteral.VertexID](const FMetasoundFrontendClassInput& ClassInput) { return ClassInput.VertexID == InVertexID; };
126       Объявляет — const FMetasoundFrontendClassInput* ClassInput = nullptr;
127       Если (const FMetasoundFrontendClassInterface* ClassInterface = GetClassInterfaceForNode())
129         Записывает в ClassInput значение ClassInterface->Inputs.FindByPredicate(GetInputWithVertexID)
132       Если (ClassInput)
135         Объявляет — const FMetasoundFrontendLiteral& ClassDefaultLiteral = ClassInput->FindConstDefaultChecked(Frontend::DefaultPageID);
136         Записывает в bSettingToClassDefaultLiteral значение ClassDefaultLiteral.IsEqual(InVertexLiteral.Value)
139         Объявляет — FDataTypeRegistryInfo DataTypeInfo;
140         Вызывает IDataTypeRegistry::Get().GetDataTypeInfo(ClassInput->TypeName, DataTypeInfo)
141         Объявляет — const EMetasoundFrontendLiteralType ClassInputLiteralType = static_cast<EMetasoundFrontendLiteralType>(DataTypeInfo.PreferredLiteralType);
142         Обновляет bSettingFromClassDefaultLiteralToMatchingType операцией |= с ClassDefaultLiteral.IsEqual(VertexLiteral.Value) && ClassInputLiteralType == InVertexLiteral.Value.GetType()
145       Если (bSettingToClassDefaultLiteral)
147         Вызывает ClearInputLiteral(VertexLiteral.VertexID)
148         Завершает вызов без значения
151       Объявляет — const bool bIsMatchingType = VertexLiteral.Value.GetType() == InVertexLiteral.Value.GetType();
152       Если (ensure(bIsMatchingType || bSettingFromClassDefaultLiteralToMatchingType))
154         Записывает в VertexLiteral значение InVertexLiteral
156       Завершает вызов без значения
160   Вызывает Node->InputLiterals.Add(InVertexLiteral)
```

<a id="sym-685210"></a>

## Metasound::Frontend::FBaseNodeController::SetInputLiteral::__anonaec1145c0102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 102 · function

```
Metasound::Frontend::FBaseNodeController::SetInputLiteral::__anonaec1145c0102(const FMetasoundFrontendVertex& Vertex)
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — [InVertexLiteral]
103 Возвращает InVertexLiteral.VertexID == Vertex.VertexID
```

<a id="sym-685211"></a>

## Metasound::Frontend::FBaseNodeController::SetInputLiteral::__anonaec1145c0202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 122 · function

```
Metasound::Frontend::FBaseNodeController::SetInputLiteral::__anonaec1145c0202(const FMetasoundFrontendClassInput& ClassInput)
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — [InVertexID = VertexLiteral.VertexID]
123 Возвращает ClassInput.VertexID == InVertexID
```

<a id="sym-685212"></a>

## Metasound::Frontend::FBaseNodeController::ClearInputLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 164 · function

```
bool Metasound::Frontend::FBaseNodeController::ClearInputLiteral(FGuid InVertexID)
```

AST · строки 164–177

```
166 Если (FMetasoundFrontendNode* Node = NodePtr.Get())
168   Объявляет — auto IsInputVertex = [InVertexID](const FMetasoundFrontendVertexLiteral& VertexLiteral) { return InVertexID == VertexLiteral.VertexID; };
173   Возвращает Node->InputLiterals.RemoveAllSwap(IsInputVertex, EAllowShrinking::No) > 0
176 Возвращает false
```

<a id="sym-685213"></a>

## Metasound::Frontend::FBaseNodeController::ClearInputLiteral::__anonaec1145c0302

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 169 · function

```
Metasound::Frontend::FBaseNodeController::ClearInputLiteral::__anonaec1145c0302(const FMetasoundFrontendVertexLiteral& VertexLiteral)
```

Лямбда AST · строки 169–171

```
168 Захват лямбды — [InVertexID]
170 Возвращает InVertexID == VertexLiteral.VertexID
```

<a id="sym-685214"></a>

## Metasound::Frontend::FBaseNodeController::GetClassInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 179 · function

```
const FMetasoundFrontendClassInterface & Metasound::Frontend::FBaseNodeController::GetClassInterface() const
```

Границы Ctags · строки 179–186

```
181 Если (const FMetasoundFrontendClassInterface* Interface = GetClassInterfaceForNode())
183   Возвращает *Interface
185 Возвращает Invalid::GetInvalidClassInterface()
```

<a id="sym-685215"></a>

## Metasound::Frontend::FBaseNodeController::GetClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 188 · function

```
const FMetasoundFrontendClassMetadata & Metasound::Frontend::FBaseNodeController::GetClassMetadata() const
```

Границы Ctags · строки 188–195

```
190 Если (const FMetasoundFrontendClass* Class = ClassPtr.Get())
192   Возвращает Class->Metadata
194 Возвращает Invalid::GetInvalidClassMetadata()
```

<a id="sym-685216"></a>

## Metasound::Frontend::FBaseNodeController::GetNodeInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 197 · function

```
const FMetasoundFrontendNodeInterface & Metasound::Frontend::FBaseNodeController::GetNodeInterface() const
```

Границы Ctags · строки 197–204

```
199 Если (const FMetasoundFrontendNode* Node = NodePtr.Get())
201   Возвращает Node->Interface
203 Возвращает Invalid::GetInvalidNodeInterface()
```

<a id="sym-685217"></a>

## Metasound::Frontend::FBaseNodeController::GetInputStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 207 · function

```
const FMetasoundFrontendInterfaceStyle & Metasound::Frontend::FBaseNodeController::GetInputStyle() const
```

Границы Ctags · строки 207–215

```
209 Если (const FMetasoundFrontendClassInterface* ClassInterface = GetClassInterfaceForNode())
211   Возвращает ClassInterface->GetInputStyle()
214 Возвращает Invalid::GetInvalidInterfaceStyle()
```

<a id="sym-685218"></a>

## Metasound::Frontend::FBaseNodeController::GetOutputStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 217 · function

```
const FMetasoundFrontendInterfaceStyle & Metasound::Frontend::FBaseNodeController::GetOutputStyle() const
```

Границы Ctags · строки 217–225

```
219 Если (const FMetasoundFrontendClassInterface* ClassInterface = GetClassInterfaceForNode())
221   Возвращает ClassInterface->GetOutputStyle()
224 Возвращает Invalid::GetInvalidInterfaceStyle()
```

<a id="sym-685219"></a>

## Metasound::Frontend::FBaseNodeController::GetClassStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 227 · function

```
const FMetasoundFrontendClassStyle & Metasound::Frontend::FBaseNodeController::GetClassStyle() const
```

Границы Ctags · строки 227–236

```
229 Если (const FMetasoundFrontendClass* Class = ClassPtr.Get())
231   Возвращает Class->Style
234 Объявляет — static const FMetasoundFrontendClassStyle Invalid;
235 Возвращает Invalid
```

<a id="sym-685220"></a>

## Metasound::Frontend::FBaseNodeController::GetNodeStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 241 · function

```
const FMetasoundFrontendNodeStyle & Metasound::Frontend::FBaseNodeController::GetNodeStyle() const
```

Границы Ctags · строки 241–250

```
243 Если (const FMetasoundFrontendNode* Node = NodePtr.Get())
245   Возвращает Node->Style
248 Объявляет — static const FMetasoundFrontendNodeStyle Invalid;
249 Возвращает Invalid
```

<a id="sym-685221"></a>

## Metasound::Frontend::FBaseNodeController::SetNodeStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 252 · function

```
void Metasound::Frontend::FBaseNodeController::SetNodeStyle(const FMetasoundFrontendNodeStyle & InStyle)
```

AST · строки 252–258

```
254 Если (FMetasoundFrontendNode* Node = NodePtr.Get())
256   Записывает в Node->Style значение InStyle
```

<a id="sym-685222"></a>

## Metasound::Frontend::FBaseNodeController::GetDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 263 · function

```
const FText & Metasound::Frontend::FBaseNodeController::GetDescription() const
```

Границы Ctags · строки 263–270

```
265 Если (const FMetasoundFrontendClass* Class = ClassPtr.Get())
267   Возвращает Class->Metadata.GetDescription()
269 Возвращает Invalid::GetInvalidText()
```

<a id="sym-685223"></a>

## Metasound::Frontend::FBaseNodeController::GetNodeName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 273 · function

```
const FVertexName & Metasound::Frontend::FBaseNodeController::GetNodeName() const
```

Границы Ctags · строки 273–280

```
275 Если (const FMetasoundFrontendNode* Node = NodePtr.Get())
277   Возвращает Node->Name
279 Возвращает Invalid::GetInvalidName()
```

<a id="sym-685224"></a>

## Metasound::Frontend::FBaseNodeController::CanAddInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 282 · function

```
bool Metasound::Frontend::FBaseNodeController::CanAddInput(const FVertexName & InVertexName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 282–286

```
285 Возвращает false
```

<a id="sym-685225"></a>

## Metasound::Frontend::FBaseNodeController::AddInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 288 · function

```
FInputHandle Metasound::Frontend::FBaseNodeController::AddInput(const FVertexName & InVertexName,const FMetasoundFrontendLiteral * InDefault)
```

AST · строки 288–293

```
290 Вызывает checkNoEntry()
292 Возвращает IInputController::GetInvalidHandle()
```

<a id="sym-685226"></a>

## Metasound::Frontend::FBaseNodeController::RemoveInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 295 · function

```
bool Metasound::Frontend::FBaseNodeController::RemoveInput(FGuid InVertexID)
```

AST · строки 295–300

```
297 Вызывает checkNoEntry()
299 Возвращает false
```

<a id="sym-685227"></a>

## Metasound::Frontend::FBaseNodeController::CanAddOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 302 · function

```
bool Metasound::Frontend::FBaseNodeController::CanAddOutput(const FVertexName & InVertexName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 302–306

```
305 Возвращает false
```

<a id="sym-685228"></a>

## Metasound::Frontend::FBaseNodeController::AddOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 308 · function

```
FInputHandle Metasound::Frontend::FBaseNodeController::AddOutput(const FVertexName & InVertexName,const FMetasoundFrontendLiteral * InDefault)
```

AST · строки 308–313

```
310 Вызывает checkNoEntry()
312 Возвращает IInputController::GetInvalidHandle()
```

<a id="sym-685229"></a>

## Metasound::Frontend::FBaseNodeController::RemoveOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 315 · function

```
bool Metasound::Frontend::FBaseNodeController::RemoveOutput(FGuid InVertexID)
```

AST · строки 315–320

```
317 Вызывает checkNoEntry()
319 Возвращает false
```

<a id="sym-685230"></a>

## Metasound::Frontend::FBaseNodeController::GetInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 322 · function

```
TArray<FInputHandle> Metasound::Frontend::FBaseNodeController::GetInputs()
```

AST · строки 322–338

```
324 Объявляет — TArray<FInputHandle> Inputs;
326 Объявляет — FNodeHandle ThisNode = this->AsShared();
328 Перебор — for (const FInputControllerParams& Params : GetInputControllerParams())
330   Объявляет — FInputHandle InputHandle = CreateInputController(Params.VertexID, Params.NodeVertexPtr, Params.ClassInputPtr, ThisNode);
331   Если (InputHandle->IsValid())
333     Вызывает Inputs.Add(InputHandle)
337 Возвращает Inputs
```

<a id="sym-685231"></a>

## Metasound::Frontend::FBaseNodeController::GetNumInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 340 · function

```
int32 Metasound::Frontend::FBaseNodeController::GetNumInputs() const
```

AST · строки 340–348

```
342 Если (const FMetasoundFrontendNode* Node = NodePtr.Get())
344   Возвращает Node->Interface.Inputs.Num()
347 Возвращает 0
```

<a id="sym-685232"></a>

## Metasound::Frontend::FBaseNodeController::IterateInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 350 · function

```
void Metasound::Frontend::FBaseNodeController::IterateInputs(TUniqueFunction<void (FInputHandle)> InFunction)
```

AST · строки 350–360

```
352 Перебор — for (const FInputControllerParams& Params : GetInputControllerParams())
354   Объявляет — FInputHandle InputHandle = CreateInputController(Params.VertexID, Params.NodeVertexPtr, Params.ClassInputPtr, AsShared());
355   Если (InputHandle->IsValid())
357     Вызывает InFunction(InputHandle)
```

<a id="sym-685233"></a>

## Metasound::Frontend::FBaseNodeController::GetOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 362 · function

```
TArray<FOutputHandle> Metasound::Frontend::FBaseNodeController::GetOutputs()
```

AST · строки 362–378

```
364 Объявляет — TArray<FOutputHandle> Outputs;
366 Объявляет — FNodeHandle ThisNode = this->AsShared();
368 Перебор — for (const FOutputControllerParams& Params : GetOutputControllerParams())
370   Объявляет — FOutputHandle OutputHandle = CreateOutputController(Params.VertexID, Params.NodeVertexPtr, Params.ClassOutputPtr, ThisNode);
371   Если (OutputHandle->IsValid())
373     Вызывает Outputs.Add(OutputHandle)
377 Возвращает Outputs
```

<a id="sym-685234"></a>

## Metasound::Frontend::FBaseNodeController::GetNumOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 380 · function

```
int32 Metasound::Frontend::FBaseNodeController::GetNumOutputs() const
```

AST · строки 380–388

```
382 Если (const FMetasoundFrontendNode* Node = NodePtr.Get())
384   Возвращает Node->Interface.Outputs.Num()
387 Возвращает 0
```

<a id="sym-685235"></a>

## Metasound::Frontend::FBaseNodeController::GetConstInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 390 · function

```
TArray<FConstInputHandle> Metasound::Frontend::FBaseNodeController::GetConstInputs() const
```

AST · строки 390–414

```
392 Объявляет — TArray<FConstInputHandle> Inputs;
402 Объявляет — FNodeHandle ThisNode = ConstCastSharedRef<INodeController>(this->AsShared());
404 Перебор — for (const FInputControllerParams& Params : GetInputControllerParams())
406   Объявляет — FConstInputHandle InputHandle = CreateInputController(Params.VertexID, Params.NodeVertexPtr, Params.ClassInputPtr, ThisNode);
407   Если (InputHandle->IsValid())
409     Вызывает Inputs.Add(InputHandle)
413 Возвращает Inputs
```

<a id="sym-685236"></a>

## Metasound::Frontend::FBaseNodeController::IterateOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 416 · function

```
void Metasound::Frontend::FBaseNodeController::IterateOutputs(TUniqueFunction<void (FOutputHandle)> InFunction)
```

AST · строки 416–426

```
418 Перебор — for (const FOutputControllerParams& Params : GetOutputControllerParams())
420   Объявляет — FOutputHandle OutputHandle = CreateOutputController(Params.VertexID, Params.NodeVertexPtr, Params.ClassOutputPtr, AsShared());
421   Если (OutputHandle->IsValid())
423     Вызывает InFunction(OutputHandle)
```

<a id="sym-685237"></a>

## Metasound::Frontend::FBaseNodeController::GetDisplayTitle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 429 · function

```
const FText & Metasound::Frontend::FBaseNodeController::GetDisplayTitle() const
```

Границы Ctags · строки 429–437

```
431 Если (const FMetasoundFrontendClass* Class = ClassPtr.Get())
433   Возвращает Class->Metadata.GetDisplayName()
436 Возвращает Invalid::GetInvalidText()
```

<a id="sym-685238"></a>

## Metasound::Frontend::FBaseNodeController::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 439 · function

```
FText Metasound::Frontend::FBaseNodeController::GetDisplayName() const
```

AST · строки 439–447

```
441 Если (const FMetasoundFrontendClass* Class = ClassPtr.Get())
443   Возвращает Class->Metadata.GetDisplayName()
446 Возвращает Invalid::GetInvalidText()
```

<a id="sym-685239"></a>

## Metasound::Frontend::FBaseNodeController::IterateConstInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 450 · function

```
void Metasound::Frontend::FBaseNodeController::IterateConstInputs(TUniqueFunction<void (FConstInputHandle)> InFunction) const
```

AST · строки 450–463

```
453 Объявляет — FNodeHandle ThisNode = ConstCastSharedRef<INodeController>(this->AsShared());
455 Перебор — for (const FInputControllerParams& Params : GetInputControllerParams())
457   Объявляет — FConstInputHandle InputHandle = CreateInputController(Params.VertexID, Params.NodeVertexPtr, Params.ClassInputPtr, ThisNode);
458   Если (InputHandle->IsValid())
460     Вызывает InFunction(InputHandle)
```

<a id="sym-685240"></a>

## Metasound::Frontend::FBaseNodeController::GetConstOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 465 · function

```
TArray<FConstOutputHandle> Metasound::Frontend::FBaseNodeController::GetConstOutputs() const
```

AST · строки 465–482

```
467 Объявляет — TArray<FConstOutputHandle> Outputs;
470 Объявляет — FNodeHandle ThisNode = ConstCastSharedRef<INodeController>(this->AsShared());
472 Перебор — for (const FOutputControllerParams& Params : GetOutputControllerParams())
474   Объявляет — FConstOutputHandle OutputHandle = CreateOutputController(Params.VertexID, Params.NodeVertexPtr, Params.ClassOutputPtr, ThisNode);
475   Если (OutputHandle->IsValid())
477     Вызывает Outputs.Add(OutputHandle)
481 Возвращает Outputs
```

<a id="sym-685241"></a>

## Metasound::Frontend::FBaseNodeController::IterateConstOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 484 · function

```
void Metasound::Frontend::FBaseNodeController::IterateConstOutputs(TUniqueFunction<void (FConstOutputHandle)> InFunction) const
```

AST · строки 484–497

```
487 Объявляет — FNodeHandle ThisNode = ConstCastSharedRef<INodeController>(this->AsShared());
489 Перебор — for (const FOutputControllerParams& Params : GetOutputControllerParams())
491   Объявляет — FConstOutputHandle OutputHandle = CreateOutputController(Params.VertexID, Params.NodeVertexPtr, Params.ClassOutputPtr, ThisNode);
492   Если (OutputHandle->IsValid())
494     Вызывает InFunction(OutputHandle)
```

<a id="sym-685242"></a>

## Metasound::Frontend::FBaseNodeController::GetInputWithVertexName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 499 · function

```
FInputHandle Metasound::Frontend::FBaseNodeController::GetInputWithVertexName(const FVertexName & InName)
```

AST · строки 499–509

```
501 Объявляет — FInputControllerParams Params;
502 Если (FindInputControllerParamsWithVertexName(InName, Params))
504   Объявляет — FNodeHandle ThisNode = this->AsShared();
505   Возвращает CreateInputController(Params.VertexID, Params.NodeVertexPtr, Params.ClassInputPtr, ThisNode)
508 Возвращает IInputController::GetInvalidHandle()
```

<a id="sym-685243"></a>

## Metasound::Frontend::FBaseNodeController::GetConstInputWithVertexName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 511 · function

```
FConstInputHandle Metasound::Frontend::FBaseNodeController::GetConstInputWithVertexName(const FVertexName & InName) const
```

AST · строки 511–522

```
513 Объявляет — FInputControllerParams Params;
514 Если (FindInputControllerParamsWithVertexName(InName, Params))
517   Объявляет — FNodeHandle ThisNode = ConstCastSharedRef<INodeController>(this->AsShared());
518   Возвращает CreateInputController(Params.VertexID, Params.NodeVertexPtr, Params.ClassInputPtr, ThisNode)
521 Возвращает IInputController::GetInvalidHandle()
```

<a id="sym-685244"></a>

## Metasound::Frontend::FBaseNodeController::GetOutputWithVertexName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 524 · function

```
FOutputHandle Metasound::Frontend::FBaseNodeController::GetOutputWithVertexName(const FVertexName & InName)
```

AST · строки 524–534

```
526 Объявляет — FOutputControllerParams Params;
527 Если (FindOutputControllerParamsWithVertexName(InName, Params))
529   Объявляет — FNodeHandle ThisNode = this->AsShared();
530   Возвращает CreateOutputController(Params.VertexID, Params.NodeVertexPtr, Params.ClassOutputPtr, ThisNode)
533 Возвращает IOutputController::GetInvalidHandle()
```

<a id="sym-685245"></a>

## Metasound::Frontend::FBaseNodeController::GetConstOutputWithVertexName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 536 · function

```
FConstOutputHandle Metasound::Frontend::FBaseNodeController::GetConstOutputWithVertexName(const FVertexName & InName) const
```

AST · строки 536–547

```
538 Объявляет — FOutputControllerParams Params;
539 Если (FindOutputControllerParamsWithVertexName(InName, Params))
542   Объявляет — FNodeHandle ThisNode = ConstCastSharedRef<INodeController>(this->AsShared());
543   Возвращает CreateOutputController(Params.VertexID, Params.NodeVertexPtr, Params.ClassOutputPtr, ThisNode)
546 Возвращает IOutputController::GetInvalidHandle()
```

<a id="sym-685246"></a>

## Metasound::Frontend::FBaseNodeController::GetInputWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 549 · function

```
FInputHandle Metasound::Frontend::FBaseNodeController::GetInputWithID(FGuid InVertexID)
```

AST · строки 549–560

```
551 Объявляет — FInputControllerParams Params;
553 Если (FindInputControllerParamsWithID(InVertexID, Params))
555   Объявляет — FNodeHandle ThisNode = this->AsShared();
556   Возвращает CreateInputController(Params.VertexID, Params.NodeVertexPtr, Params.ClassInputPtr, ThisNode)
559 Возвращает IInputController::GetInvalidHandle()
```

<a id="sym-685247"></a>

## Metasound::Frontend::FBaseNodeController::IsInterfaceMember

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 562 · function

```
bool Metasound::Frontend::FBaseNodeController::IsInterfaceMember() const
```

AST · строки 562–565

```
564 Возвращает GetInterfaceVersion() != FMetasoundFrontendVersion::GetInvalid()
```

<a id="sym-685248"></a>

## Metasound::Frontend::FBaseNodeController::GetInterfaceVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 567 · function

```
const FMetasoundFrontendVersion & Metasound::Frontend::FBaseNodeController::GetInterfaceVersion() const
```

Возвращает результат FMetasoundFrontendVersion::GetInvalid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 567–570

```
569 Возвращает FMetasoundFrontendVersion::GetInvalid()
```

<a id="sym-685249"></a>

## Metasound::Frontend::FBaseNodeController::GetInputWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 572 · function

```
FConstInputHandle Metasound::Frontend::FBaseNodeController::GetInputWithID(FGuid InVertexID) const
```

AST · строки 572–584

```
574 Объявляет — FInputControllerParams Params;
576 Если (FindInputControllerParamsWithID(InVertexID, Params))
579   Объявляет — FNodeHandle ThisNode = ConstCastSharedRef<INodeController>(this->AsShared());
580   Возвращает CreateInputController(Params.VertexID, Params.NodeVertexPtr, Params.ClassInputPtr, ThisNode)
583 Возвращает IInputController::GetInvalidHandle()
```

<a id="sym-685250"></a>

## Metasound::Frontend::FBaseNodeController::GetOutputWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 586 · function

```
FOutputHandle Metasound::Frontend::FBaseNodeController::GetOutputWithID(FGuid InVertexID)
```

AST · строки 586–597

```
588 Объявляет — FOutputControllerParams Params;
590 Если (FindOutputControllerParamsWithID(InVertexID, Params))
592   Объявляет — FNodeHandle ThisNode = this->AsShared();
593   Возвращает CreateOutputController(Params.VertexID, Params.NodeVertexPtr, Params.ClassOutputPtr, ThisNode)
596 Возвращает IOutputController::GetInvalidHandle()
```

<a id="sym-685251"></a>

## Metasound::Frontend::FBaseNodeController::GetOutputWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 599 · function

```
FConstOutputHandle Metasound::Frontend::FBaseNodeController::GetOutputWithID(FGuid InVertexID) const
```

AST · строки 599–611

```
601 Объявляет — FOutputControllerParams Params;
603 Если (FindOutputControllerParamsWithID(InVertexID, Params))
606   Объявляет — FNodeHandle ThisNode = ConstCastSharedRef<INodeController>(this->AsShared());
607   Возвращает CreateOutputController(Params.VertexID, Params.NodeVertexPtr, Params.ClassOutputPtr, ThisNode)
610 Возвращает IOutputController::GetInvalidHandle()
```

<a id="sym-685252"></a>

## Metasound::Frontend::FBaseNodeController::GetInputControllerParams

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 613 · function

```
TArray<FBaseNodeController::FInputControllerParams> Metasound::Frontend::FBaseNodeController::GetInputControllerParams() const
```

AST · строки 613–629

```
615 Объявляет — TArray<FBaseNodeController::FInputControllerParams> Inputs;
617 Если (const FMetasoundFrontendNode* Node = NodePtr.Get())
619   Перебор — for (const FMetasoundFrontendVertex& NodeInputVertex : Node->Interface.Inputs)
621     Объявляет — FConstVertexAccessPtr NodeVertexPtr = NodePtr.GetInputWithName(NodeInputVertex.Name);
622     Объявляет — FConstClassInputAccessPtr ClassInputPtr = ClassPtr.GetInputWithName(NodeInputVertex.Name);
624     Вызывает Inputs.Add({NodeInputVertex.VertexID, NodeVertexPtr, ClassInputPtr})
628 Возвращает Inputs
```

<a id="sym-685253"></a>

## Metasound::Frontend::FBaseNodeController::GetOutputControllerParams

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 631 · function

```
TArray<FBaseNodeController::FOutputControllerParams> Metasound::Frontend::FBaseNodeController::GetOutputControllerParams() const
```

AST · строки 631–649

```
633 Объявляет — TArray<FBaseNodeController::FOutputControllerParams> Outputs;
635 Если (const FMetasoundFrontendNode* Node = NodePtr.Get())
637   Перебор — for (const FMetasoundFrontendVertex& NodeOutputVertex : Node->Interface.Outputs)
639     Объявляет — const FVertexName& VertexName = NodeOutputVertex.Name;
641     Объявляет — FConstVertexAccessPtr NodeVertexPtr = NodePtr.GetOutputWithName(VertexName);
642     Объявляет — FConstClassOutputAccessPtr ClassOutputPtr = ClassPtr.GetOutputWithName(VertexName);
644     Вызывает Outputs.Add({NodeOutputVertex.VertexID, NodeVertexPtr, ClassOutputPtr})
648 Возвращает Outputs
```

<a id="sym-685254"></a>

## Metasound::Frontend::FBaseNodeController::FindInputControllerParamsWithVertexName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 651 · function

```
bool Metasound::Frontend::FBaseNodeController::FindInputControllerParamsWithVertexName(const FVertexName & InName,FInputControllerParams & OutParams) const
```

AST · строки 651–664

```
653 Объявляет — FConstVertexAccessPtr NodeVertexPtr = NodePtr.GetInputWithName(InName);
655 Если (const FMetasoundFrontendVertex* Vertex = NodeVertexPtr.Get())
657   Объявляет — FConstClassInputAccessPtr ClassInputPtr = ClassPtr.GetInputWithName(InName);
659   Записывает в OutParams значение FInputControllerParams{Vertex->VertexID, NodeVertexPtr, ClassInputPtr}
660   Возвращает true
663 Возвращает false
```

<a id="sym-685255"></a>

## Metasound::Frontend::FBaseNodeController::FindOutputControllerParamsWithVertexName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 666 · function

```
bool Metasound::Frontend::FBaseNodeController::FindOutputControllerParamsWithVertexName(const FVertexName & InName,FOutputControllerParams & OutParams) const
```

AST · строки 666–679

```
668 Объявляет — FConstVertexAccessPtr NodeVertexPtr = NodePtr.GetOutputWithName(InName);
670 Если (const FMetasoundFrontendVertex* Vertex = NodeVertexPtr.Get())
672   Объявляет — FConstClassOutputAccessPtr ClassOutputPtr = ClassPtr.GetOutputWithName(InName);
674   Записывает в OutParams значение FOutputControllerParams{Vertex->VertexID, NodeVertexPtr, ClassOutputPtr}
675   Возвращает true
678 Возвращает false
```

<a id="sym-685256"></a>

## Metasound::Frontend::FBaseNodeController::FindInputControllerParamsWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 681 · function

```
bool Metasound::Frontend::FBaseNodeController::FindInputControllerParamsWithID(FGuid InVertexID,FInputControllerParams & OutParams) const
```

AST · строки 681–694

```
683 Объявляет — FConstVertexAccessPtr NodeVertexPtr = NodePtr.GetInputWithVertexID(InVertexID);
685 Если (const FMetasoundFrontendVertex* Vertex = NodeVertexPtr.Get())
687   Объявляет — FConstClassInputAccessPtr ClassInputPtr = ClassPtr.GetInputWithName(Vertex->Name);
689   Записывает в OutParams значение FInputControllerParams{InVertexID, NodeVertexPtr, ClassInputPtr}
690   Возвращает true
693 Возвращает false
```

<a id="sym-685257"></a>

## Metasound::Frontend::FBaseNodeController::FindOutputControllerParamsWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 696 · function

```
bool Metasound::Frontend::FBaseNodeController::FindOutputControllerParamsWithID(FGuid InVertexID,FOutputControllerParams & OutParams) const
```

AST · строки 696–709

```
698 Объявляет — FConstVertexAccessPtr NodeVertexPtr = NodePtr.GetOutputWithVertexID(InVertexID);
700 Если (const FMetasoundFrontendVertex* Vertex = NodeVertexPtr.Get())
702   Объявляет — FConstClassOutputAccessPtr ClassOutputPtr = ClassPtr.GetOutputWithName(Vertex->Name);
704   Записывает в OutParams значение FOutputControllerParams{InVertexID, NodeVertexPtr, ClassOutputPtr}
705   Возвращает true
708 Возвращает false
```

<a id="sym-685258"></a>

## Metasound::Frontend::FBaseNodeController::GetClassInterfaceForNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 711 · function

```
const FMetasoundFrontendClassInterface * Metasound::Frontend::FBaseNodeController::GetClassInterfaceForNode() const
```

AST · строки 711–721

```
713 Если (const FMetasoundFrontendNode* Node = NodePtr.Get())
715   Если (const FMetasoundFrontendClass* Class = ClassPtr.Get())
717     Возвращает &Class->GetInterfaceForNode(*Node)
720 Возвращает nullptr
```

<a id="sym-685259"></a>

## Metasound::Frontend::FBaseNodeController::AsGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 723 · function

```
FGraphHandle Metasound::Frontend::FBaseNodeController::AsGraph()
```

AST · строки 723–734

```
728 Если (const FMetasoundFrontendClass* Class = ClassPtr.Get())
730   Возвращает GetOwningGraph()->GetOwningDocument()->GetSubgraphWithClassID(Class->ID)
733 Возвращает IGraphController::GetInvalidHandle()
```

<a id="sym-685260"></a>

## Metasound::Frontend::FBaseNodeController::AsGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 736 · function

```
FConstGraphHandle Metasound::Frontend::FBaseNodeController::AsGraph() const
```

AST · строки 736–746

```
740 Если (const FMetasoundFrontendClass* Class = ClassPtr.Get())
742   Возвращает GetOwningGraph()->GetOwningDocument()->GetSubgraphWithClassID(Class->ID)
745 Возвращает IGraphController::GetInvalidHandle()
```

<a id="sym-685261"></a>

## Metasound::Frontend::FBaseNodeController::ReplaceWithVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 748 · function

```
FNodeHandle Metasound::Frontend::FBaseNodeController::ReplaceWithVersion(const FMetasoundFrontendVersionNumber & InNewVersion,TArray<FVertexNameAndType> * OutDisconnectedInputs,TArray<FVertexNameAndType> * OutDisconnectedOutputs)
```

AST · строки 748–800

```
750 Объявляет — const FMetasoundFrontendClassMetadata Metadata = GetClassMetadata();
753 Объявляет — FNodeRegistryKey NewVersionRegistryKey = FNodeRegistryKey(Metadata.GetType(), Metadata.GetClassName(), InNewVersion);
754 Объявляет — FMetasoundFrontendRegistryContainer* Registry = FMetasoundFrontendRegistryContainer::Get();
755 Вызывает checkf(nullptr != Registry, TEXT("The metasound node registry should always be available if the metasound plugin is loaded"))
757 Объявляет — FMetasoundFrontendClass NewMetasoundClass;
758 Объявляет — const bool bFoundNewClass = Registry->FindFrontendClassFromRegistered(NewVersionRegistryKey, NewMetasoundClass);
759 Если (!bFoundNewClass)
761   Объявляет — FString ClassNameString = Metadata.GetClassName().ToString();
762   Объявляет — FString NewVersionString = InNewVersion.ToString();
763   Вызывает UE_LOGF(LogMetaSound, Error, "Failed to change class version from %ls to %ls for class %ls. %ls %ls is not registered.", *Metadata.GetVersion().ToString(), *NewVersionString, *ClassNameString, *ClassNameString, *NewVersionString)
765   Возвращает this->AsShared()
770 Объявляет — FNodeInstanceReplacementData InstanceData = CaptureNodeInstanceReplacementData();
773 Если (!ensureAlways(GetOwningGraph()->RemoveNode(*this)))
775   Возвращает this->AsShared()
781 Объявляет — const FNodeRegistryKey RegistryKey = FNodeRegistryKey(NewMetasoundClass.Metadata);
782 Объявляет — FDocumentHandle Document = GetOwningGraph()->GetOwningDocument();
784 Объявляет — constexpr bool bRefreshFromRegistry = true;
785 Вызывает ensureAlways(Document->FindOrAddClass(RegistryKey, bRefreshFromRegistry).Get() != nullptr)
787 Объявляет — FNodeHandle ReplacementNode = GetOwningGraph()->AddNode(NewMetasoundClass.Metadata, InstanceData.NodeID);
788 Если (!ensureAlways(ReplacementNode->IsValid()))
790   Возвращает this->AsShared()
793 Ветка препроцессора — #if WITH_EDITOR
794   Записывает в InstanceData.Style.bMessageNodeUpdated значение ReplacementNode->GetClassMetadata().GetVersion() > Metadata.GetVersion()
797 Вызывает ApplyNodeInstanceReplacementData(NewMetasoundClass, *ReplacementNode, MoveTemp(InstanceData), OutDisconnectedInputs, OutDisconnectedOutputs)
799 Возвращает ReplacementNode
```

<a id="sym-685262"></a>

## Metasound::Frontend::FBaseNodeController::CaptureNodeInstanceReplacementData

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 802 · function

```
FBaseNodeController::FNodeInstanceReplacementData Metasound::Frontend::FBaseNodeController::CaptureNodeInstanceReplacementData()
```

AST · строки 802–858

```
804 Объявляет — FNodeInstanceReplacementData ReplacementData;
805 Объявляет — FMetasoundFrontendNode* OriginalNode = NodePtr.Get();
806 Если (!OriginalNode)
809   Возвращает ReplacementData
812 Ветка препроцессора — #if WITH_EDITOR
813   Записывает в ReplacementData.Style значение MoveTemp(OriginalNode->Style)
817 Записывает в ReplacementData.Configuration значение MoveTemp(OriginalNode->Configuration)
818 Записывает в ReplacementData.ClassInterfaceOverride значение MoveTemp(OriginalNode->ClassInterfaceOverride)
818 Операция — ;
819 Записывает в ReplacementData.NodeID значение OriginalNode->GetID()
823 Вызывает IterateInputs([Connections = &ReplacementData.InputConnections](FInputHandle InputHandle) { bool bLiteralSet = false; FMetasoundFrontendLiteral DefaultLiteral; if (const FMetasoundFrontendLiteral* Literal = InputHandle->GetLiteral()) { DefaultLiteral = *Literal; bLiteralSet = true; } const FVertexNameAndType ConnectionKey(InputHandle->GetName(), InputHandle->GetDataType()); Connections->Add(ConnectionKey, FInputConnectionInfo { InputHandle->GetConnectedOutput(), InputHandle->GetName(), InputHandle->GetDataType(), MoveTemp(DefaultLiteral), bLiteralSet }); })
845 Вызывает IterateOutputs([Connections = &ReplacementData.OutputConnections](FOutputHandle OutputHandle) { const FVertexNameAndType ConnectionKey(OutputHandle->GetName(), OutputHandle->GetDataType()); Connections->Add(ConnectionKey, FOutputConnectionInfo { OutputHandle->GetConnectedInputs(), OutputHandle->GetName(), OutputHandle->GetDataType() }); })
857 Возвращает ReplacementData
```

<a id="sym-685263"></a>

## Metasound::Frontend::FBaseNodeController::CaptureNodeInstanceReplacementData::__anonaec1145c0402

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 824 · function

```
Metasound::Frontend::FBaseNodeController::CaptureNodeInstanceReplacementData::__anonaec1145c0402(FInputHandle InputHandle)
```

Лямбда AST · строки 824–842

```
823 Захват лямбды — [Connections = &ReplacementData.InputConnections]
825 Объявляет — bool bLiteralSet = false;
826 Объявляет — FMetasoundFrontendLiteral DefaultLiteral;
827 Если (const FMetasoundFrontendLiteral* Literal = InputHandle->GetLiteral())
829   Записывает в DefaultLiteral значение *Literal
830   Записывает в bLiteralSet значение true
833 Объявляет — const FVertexNameAndType ConnectionKey(InputHandle->GetName(), InputHandle->GetDataType());
834 Вызывает Connections->Add(ConnectionKey, FInputConnectionInfo { InputHandle->GetConnectedOutput(), InputHandle->GetName(), InputHandle->GetDataType(), MoveTemp(DefaultLiteral), bLiteralSet })
```

<a id="sym-685264"></a>

## Metasound::Frontend::FBaseNodeController::CaptureNodeInstanceReplacementData::__anonaec1145c0502

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 846 · function

```
Metasound::Frontend::FBaseNodeController::CaptureNodeInstanceReplacementData::__anonaec1145c0502(FOutputHandle OutputHandle)
```

Лямбда AST · строки 846–854

```
845 Захват лямбды — [Connections = &ReplacementData.OutputConnections]
847 Объявляет — const FVertexNameAndType ConnectionKey(OutputHandle->GetName(), OutputHandle->GetDataType());
848 Вызывает Connections->Add(ConnectionKey, FOutputConnectionInfo { OutputHandle->GetConnectedInputs(), OutputHandle->GetName(), OutputHandle->GetDataType() })
```

<a id="sym-685265"></a>

## Metasound::Frontend::FBaseNodeController::ApplyNodeInstanceReplacementData

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 860 · function

```
void Metasound::Frontend::FBaseNodeController::ApplyNodeInstanceReplacementData(const FMetasoundFrontendClass & InReplacementClass,INodeController & InReplacementNode,FNodeInstanceReplacementData && InInstanceData,TArray<FVertexNameAndType> * OutDisconnectedInputs,TArray<FVertexNameAndType> * OutDisconnectedOutputs)
```

AST · строки 860–948

```
862 Ветка препроцессора — #if WITH_EDITOR
863   Вызывает InReplacementNode.SetNodeStyle(InInstanceData.Style)
869 Если (!ShouldReplaceExistingNodeConfig(InReplacementNode.GetNodeConfiguration(), InInstanceData.Configuration))
872   Вызывает InReplacementNode.SetNodeConfiguration(MoveTemp(InInstanceData.Configuration))
876 Вызывает InReplacementNode.IterateInputs([&InputConnections = InInstanceData.InputConnections](FInputHandle InputHandle) { const FVertexNameAndType ConnectionKey(InputHandle->GetName(), InputHandle->GetDataType()); if (FInputConnectionInfo* ConnectionInfo = InputConnections.Find(ConnectionKey)) { if (ConnectionInfo->bLiteralSet) { InputHandle->SetLiteral(ConnectionInfo->DefaultValue); } if (ConnectionInfo->ConnectedOutput->IsValid() && InputHandle->CanConnectTo(*ConnectionInfo->ConnectedOutput).Connectable == FConnectability::EConnectable::Yes) { ensure(InputHandle->Connect(*ConnectionInfo->ConnectedOutput)); // Remove connection to track missing connections between // node versions. InputConnections.Remove(ConnectionKey); } } })
899 Если (nullptr != OutDisconnectedInputs)
901   Перебор — for (const auto& ConnectionInfoKV : InInstanceData.InputConnections)
903     Объявляет — const FInputConnectionInfo& ConnectionInfo = ConnectionInfoKV.Value;
904     Если (ConnectionInfo.ConnectedOutput->IsValid())
906       Вызывает OutDisconnectedInputs->Add(FVertexNameAndType{ConnectionInfo.Name, ConnectionInfo.DataType})
911 Вызывает InReplacementNode.IterateOutputs([&OutputConnections = InInstanceData.OutputConnections](FOutputHandle OutputHandle) { const FVertexNameAndType ConnectionKey(OutputHandle->GetName(), OutputHandle->GetDataType()); if (FOutputConnectionInfo* ConnectionInfo = OutputConnections.Find(ConnectionKey)) { bool bConnectionSuccess = false; for (FInputHandle InputHandle : ConnectionInfo->ConnectedInputs) { if (InputHandle->IsValid() && InputHandle->CanConnectTo(*OutputHandle).Connectable == FConnectability::EConnectable::Yes) { ensure(InputHandle->Connect(*OutputHandle)); bConnectionSuccess = true; } } // Remove connection to track missing connections between // node versions. if (bConnectionSuccess) { OutputConnections.Remove(ConnectionKey); } } })
936 Если (nullptr != OutDisconnectedOutputs)
938   Перебор — for (const auto& ConnectionInfoKV : InInstanceData.OutputConnections)
940     Объявляет — const FOutputConnectionInfo& ConnectionInfo = ConnectionInfoKV.Value;
941     Объявляет — const bool bAnyConnectedInputs = Algo::AnyOf(ConnectionInfo.ConnectedInputs, [](const FInputHandle& Input) { return Input->IsValid(); });
942     Если (bAnyConnectedInputs)
944       Вызывает OutDisconnectedOutputs->Add(FVertexNameAndType{ConnectionInfo.VertexName, ConnectionInfo.DataType})
```

<a id="sym-685266"></a>

## Metasound::Frontend::FBaseNodeController::ApplyNodeInstanceReplacementData::__anonaec1145c0602

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 877 · function

```
Metasound::Frontend::FBaseNodeController::ApplyNodeInstanceReplacementData::__anonaec1145c0602(FInputHandle InputHandle)
```

Лямбда AST · строки 877–896

```
876 Захват лямбды — [&InputConnections = InInstanceData.InputConnections]
878 Объявляет — const FVertexNameAndType ConnectionKey(InputHandle->GetName(), InputHandle->GetDataType());
879 Если (FInputConnectionInfo* ConnectionInfo = InputConnections.Find(ConnectionKey))
881   Если (ConnectionInfo->bLiteralSet)
883     Вызывает InputHandle->SetLiteral(ConnectionInfo->DefaultValue)
886   Если (ConnectionInfo->ConnectedOutput->IsValid() && InputHandle->CanConnectTo(*ConnectionInfo->ConnectedOutput).Connectable == FConnectability::EConnectable::Yes)
889     Вызывает ensure(InputHandle->Connect(*ConnectionInfo->ConnectedOutput))
893     Вызывает InputConnections.Remove(ConnectionKey)
```

<a id="sym-685267"></a>

## Metasound::Frontend::FBaseNodeController::ApplyNodeInstanceReplacementData::__anonaec1145c0702

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 912 · function

```
Metasound::Frontend::FBaseNodeController::ApplyNodeInstanceReplacementData::__anonaec1145c0702(FOutputHandle OutputHandle)
```

Лямбда AST · строки 912–933

```
911 Захват лямбды — [&OutputConnections = InInstanceData.OutputConnections]
913 Объявляет — const FVertexNameAndType ConnectionKey(OutputHandle->GetName(), OutputHandle->GetDataType());
914 Если (FOutputConnectionInfo* ConnectionInfo = OutputConnections.Find(ConnectionKey))
916   Объявляет — bool bConnectionSuccess = false;
917   Перебор — for (FInputHandle InputHandle : ConnectionInfo->ConnectedInputs)
919     Если (InputHandle->IsValid() && InputHandle->CanConnectTo(*OutputHandle).Connectable == FConnectability::EConnectable::Yes)
922       Вызывает ensure(InputHandle->Connect(*OutputHandle))
923       Записывает в bConnectionSuccess значение true
928   Если (bConnectionSuccess)
930     Вызывает OutputConnections.Remove(ConnectionKey)
```

<a id="sym-685268"></a>

## Metasound::Frontend::FBaseNodeController::ApplyNodeInstanceReplacementData::__anonaec1145c0802

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 941 · function

```
Metasound::Frontend::FBaseNodeController::ApplyNodeInstanceReplacementData::__anonaec1145c0802(const FInputHandle& Input)
```

Лямбда AST · строки 941–941

```
941 Захват лямбды — []
941 Возвращает Input->IsValid()
```

<a id="sym-685269"></a>

## Metasound::Frontend::FBaseNodeController::SetNodeConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 950 · function

```
void Metasound::Frontend::FBaseNodeController::SetNodeConfiguration(TInstancedStruct<FMetaSoundFrontendNodeConfiguration> InConfig)
```

AST · строки 950–982

```
952 Если (FMetasoundFrontendNode* Node = NodePtr.Get())
955   Объявляет — const bool bUpdateClassInterfaceOverride = Node->Configuration.IsValid() || InConfig.IsValid();
957   Записывает в Node->Configuration значение MoveTemp(InConfig)
959   Если (bUpdateClassInterfaceOverride)
961     Если (const FMetaSoundFrontendNodeConfiguration* NodeConfig = Node->Configuration.GetPtr())
963       Если (const FMetasoundFrontendClass* Class = ClassPtr.Get(); ensure(Class))
966         Вызывает SetClassInterfaceOverride(NodeConfig->OverrideDefaultInterface(*Class))
969     Иначе
972       Вызывает SetClassInterfaceOverride(TInstancedStruct<FMetasoundFrontendClassInterface>())
975   Иначе
979     Вызывает check(!Node->ClassInterfaceOverride.IsValid())
```

<a id="sym-685270"></a>

## Metasound::Frontend::FBaseNodeController::GetNodeConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 984 · function

```
TConstStructView<FMetaSoundFrontendNodeConfiguration> Metasound::Frontend::FBaseNodeController::GetNodeConfiguration() const
```

AST · строки 984–992

```
986 Объявляет — TConstStructView<FMetaSoundFrontendNodeConfiguration> ConfigOnNode;
987 Если (const FMetasoundFrontendNode* Node = NodePtr.Get())
989   Записывает в ConfigOnNode значение Node->Configuration
991 Возвращает ConfigOnNode
```

<a id="sym-685271"></a>

## Metasound::Frontend::FBaseNodeController::SetClassInterfaceOverride

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 994 · function

```
void Metasound::Frontend::FBaseNodeController::SetClassInterfaceOverride(TInstancedStruct<FMetasoundFrontendClassInterface> InClassInterfaceOverride)
```

AST · строки 994–1023

```
996 Если (FMetasoundFrontendNode* Node = NodePtr.Get())
1001   Объявляет — const bool bUpdateNodeInterface = Node->ClassInterfaceOverride.IsValid() || InClassInterfaceOverride.IsValid();
1003   Записывает в Node->ClassInterfaceOverride значение MoveTemp(InClassInterfaceOverride)
1005   Если (bUpdateNodeInterface)
1007     Если (const FMetasoundFrontendClass* Class = ClassPtr.Get(); ensure(Class))
1009       Объявляет — auto DisconnectInput = [this](const FMetasoundFrontendVertex& InNodeInput) { this->GetInputWithVertexName(InNodeInput.Name)->Disconnect(); };
1014       Объявляет — auto DisconnectOutput = [this](const FMetasoundFrontendVertex& InNodeInput) { this->GetOutputWithVertexName(InNodeInput.Name)->Disconnect(); };
1019       Вызывает Node->Interface.Update(Class->GetInterfaceForNode(*Node), DisconnectInput, DisconnectOutput)
```

<a id="sym-685272"></a>

## Metasound::Frontend::FBaseNodeController::SetClassInterfaceOverride::__anonaec1145c0902

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1010 · function

```
Metasound::Frontend::FBaseNodeController::SetClassInterfaceOverride::__anonaec1145c0902(const FMetasoundFrontendVertex& InNodeInput)
```

Лямбда AST · строки 1010–1012

```
1009 Захват лямбды — [this]
1011 Вызывает this->GetInputWithVertexName(InNodeInput.Name)->Disconnect()
```

<a id="sym-685273"></a>

## Metasound::Frontend::FBaseNodeController::SetClassInterfaceOverride::__anonaec1145c0a02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1015 · function

```
Metasound::Frontend::FBaseNodeController::SetClassInterfaceOverride::__anonaec1145c0a02(const FMetasoundFrontendVertex& InNodeInput)
```

Лямбда AST · строки 1015–1017

```
1014 Захват лямбды — [this]
1016 Вызывает this->GetOutputWithVertexName(InNodeInput.Name)->Disconnect()
```

<a id="sym-685274"></a>

## Metasound::Frontend::FBaseNodeController::GetClassInterfaceOverride

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1025 · function

```
TConstStructView<FMetasoundFrontendClassInterface> Metasound::Frontend::FBaseNodeController::GetClassInterfaceOverride() const
```

AST · строки 1025–1033

```
1027 Объявляет — TConstStructView<FMetasoundFrontendClassInterface> ClassInterfaceOverride;
1028 Если (const FMetasoundFrontendNode* Node = NodePtr.Get())
1030   Записывает в ClassInterfaceOverride значение Node->ClassInterfaceOverride
1032 Возвращает ClassInterfaceOverride
```

<a id="sym-685275"></a>

## Metasound::Frontend::FBaseNodeController::ShouldReplaceExistingNodeConfig

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1035 · function

```
bool Metasound::Frontend::FBaseNodeController::ShouldReplaceExistingNodeConfig(TConstStructView<FMetaSoundFrontendNodeConfiguration> InRegisteredNodeConfig,TConstStructView<FMetaSoundFrontendNodeConfiguration> InExistingConfig) const
```

AST · строки 1035–1042

```
1041 Возвращает InRegisteredNodeConfig.GetScriptStruct() != InExistingConfig.GetScriptStruct()
```

<a id="sym-685276"></a>

## Metasound::Frontend::FBaseNodeController::FindNodeConfigurationUpdates

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1044 · function

```
void Metasound::Frontend::FBaseNodeController::FindNodeConfigurationUpdates(const FMetasoundFrontendClass & InRegisteredClass,FNodeConfigurationUpdateData & OutNodeConfigurationUpdates,bool bInForceRegenerateClassInterfaceOverride) const
```

AST · строки 1044–1081

```
1046 Объявляет — const INodeClassRegistry* Registry = INodeClassRegistry::Get();
1047 Вызывает checkf(nullptr != Registry, TEXT("The metasound node registry should always be available if the metasound plugin is loaded"))
1049 Записывает в OutNodeConfigurationUpdates.ExistingConfig значение GetNodeConfiguration()
1050 Записывает в OutNodeConfigurationUpdates.ExistingClassInterfaceOverride значение GetClassInterfaceOverride()
1052 Если (InRegisteredClass.Metadata.GetType() == EMetasoundFrontendClassType::Template)
1054   Если (const INodeTemplate* Template = INodeTemplateRegistry::Get().FindTemplate(FNodeRegistryKey(InRegisteredClass.Metadata)))
1056     Записывает в OutNodeConfigurationUpdates.RegisteredConfig значение Template->CreateFrontendTemplateNodeConfiguration()
1059 Иначе
1061   Записывает в OutNodeConfigurationUpdates.RegisteredConfig значение Registry->CreateFrontendNodeConfiguration(FNodeRegistryKey(InRegisteredClass.Metadata))
1065 Объявляет — const bool bWillReplaceNodeConfig = ShouldReplaceExistingNodeConfig(OutNodeConfigurationUpdates.RegisteredConfig, OutNodeConfigurationUpdates.ExistingConfig);
1066 Объявляет — TConstStructView<FMetaSoundFrontendNodeConfiguration> EffectiveNodeConfig = bWillReplaceNodeConfig ? OutNodeConfigurationUpdates.RegisteredConfig : OutNodeConfigurationUpdates.ExistingConfig;
1069 Если (bWillReplaceNodeConfig || bInForceRegenerateClassInterfaceOverride)
1075   Записывает в OutNodeConfigurationUpdates.bDidUpdateClassInterfaceOverride значение true
1076   Если (const FMetaSoundFrontendNodeConfiguration* ConfigPtr = EffectiveNodeConfig.GetPtr())
1078     Записывает в OutNodeConfigurationUpdates.RegeneratedClassInterfaceOverride значение ConfigPtr->OverrideDefaultInterface(InRegisteredClass)
```

<a id="sym-685277"></a>

## Metasound::Frontend::FBaseNodeController::GetApplicableRegistryInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1083 · function

```
const FMetasoundFrontendClassInterface & Metasound::Frontend::FBaseNodeController::GetApplicableRegistryInterface(const FMetasoundFrontendClass & InRegisteredClass,const FNodeConfigurationUpdateData & InNodeConfigurationUpdates) const
```

Границы Ctags · строки 1083–1104

```
1086 Если (InNodeConfigurationUpdates.bDidUpdateClassInterfaceOverride)
1088   Если (const FMetasoundFrontendClassInterface* Interface = InNodeConfigurationUpdates.RegeneratedClassInterfaceOverride.GetPtr())
1090     Возвращает *Interface
1093 Иначе
1096   Если (const FMetasoundFrontendClassInterface* Interface = InNodeConfigurationUpdates.ExistingClassInterfaceOverride.GetPtr())
1098     Возвращает *Interface
1103 Возвращает InRegisteredClass.GetDefaultInterface()
```

<a id="sym-685278"></a>

## Metasound::Frontend::FBaseNodeController::DiffClassInterfaces

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1107 · function

```
void Metasound::Frontend::FBaseNodeController::DiffClassInterfaces(const FMetasoundFrontendClassInterface & InOriginalInterface,const FMetasoundFrontendClassInterface & InNewInterface,FClassInterfaceUpdates & OutClassInterfaceUpdates) const
```

AST · строки 1107–1147

```
1109 Вызывает Algo::Transform(InNewInterface.Inputs, OutClassInterfaceUpdates.AddedInputs, [](const FMetasoundFrontendClassInput& Input) { return &Input; })
1110 Перебор — for (const FMetasoundFrontendClassInput& Input : InOriginalInterface.Inputs)
1112   Объявляет — auto IsEquivalent = [&Input](const FMetasoundFrontendClassInput* RegistryInput) { return FMetasoundFrontendClassInput::IsFunctionalEquivalent(Input, *RegistryInput); };
1117   Объявляет — const int32 Index = OutClassInterfaceUpdates.AddedInputs.FindLastByPredicate(IsEquivalent);
1118   Если (Index == INDEX_NONE)
1120     Вызывает OutClassInterfaceUpdates.RemovedInputs.Add(&Input)
1122   Иначе
1124     Вызывает OutClassInterfaceUpdates.AddedInputs.RemoveAtSwap(Index, EAllowShrinking::No)
1129 Вызывает Algo::Transform(InNewInterface.Outputs, OutClassInterfaceUpdates.AddedOutputs, [](const FMetasoundFrontendClassOutput& Output) { return &Output; })
1130 Перебор — for (const FMetasoundFrontendClassOutput& Output : InOriginalInterface.Outputs)
1132   Объявляет — auto IsFunctionalEquivalent = [&Output](const FMetasoundFrontendClassOutput* Iter) { return FMetasoundFrontendClassVertex::IsFunctionalEquivalent(Output, *Iter); };
1137   Объявляет — const int32 Index = OutClassInterfaceUpdates.AddedOutputs.FindLastByPredicate(IsFunctionalEquivalent);
1138   Если (Index == INDEX_NONE)
1140     Вызывает OutClassInterfaceUpdates.RemovedOutputs.Add(&Output)
1142   Иначе
1144     Вызывает OutClassInterfaceUpdates.AddedOutputs.RemoveAtSwap(Index, EAllowShrinking::No)
```

<a id="sym-685279"></a>

## Metasound::Frontend::FBaseNodeController::DiffClassInterfaces::__anonaec1145c0b02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1109 · function

```
Metasound::Frontend::FBaseNodeController::DiffClassInterfaces::__anonaec1145c0b02(const FMetasoundFrontendClassInput& Input)
```

Лямбда AST · строки 1109–1109

```
1109 Захват лямбды — []
1109 Возвращает &Input
```

<a id="sym-685280"></a>

## Metasound::Frontend::FBaseNodeController::DiffClassInterfaces::__anonaec1145c0c02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1113 · function

```
Metasound::Frontend::FBaseNodeController::DiffClassInterfaces::__anonaec1145c0c02(const FMetasoundFrontendClassInput* RegistryInput)
```

Лямбда AST · строки 1113–1115

```
1112 Захват лямбды — [&Input]
1114 Возвращает FMetasoundFrontendClassInput::IsFunctionalEquivalent(Input, *RegistryInput)
```

<a id="sym-685281"></a>

## Metasound::Frontend::FBaseNodeController::DiffClassInterfaces::__anonaec1145c0d02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1129 · function

```
Metasound::Frontend::FBaseNodeController::DiffClassInterfaces::__anonaec1145c0d02(const FMetasoundFrontendClassOutput& Output)
```

Лямбда AST · строки 1129–1129

```
1129 Захват лямбды — []
1129 Возвращает &Output
```

<a id="sym-685282"></a>

## Metasound::Frontend::FBaseNodeController::DiffClassInterfaces::__anonaec1145c0e02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1133 · function

```
Metasound::Frontend::FBaseNodeController::DiffClassInterfaces::__anonaec1145c0e02(const FMetasoundFrontendClassOutput* Iter)
```

Лямбда AST · строки 1133–1135

```
1132 Захват лямбды — [&Output]
1134 Возвращает FMetasoundFrontendClassVertex::IsFunctionalEquivalent(Output, *Iter)
```

<a id="sym-685283"></a>

## Metasound::Frontend::FBaseNodeController::DiffAgainstRegistryInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1149 · function

```
bool Metasound::Frontend::FBaseNodeController::DiffAgainstRegistryInterface(FClassInterfaceUpdates & OutInterfaceUpdates,bool bInUseHighestMinorVersion,bool bInForceRegenerateClassInterfaceOverride) const
```

AST · строки 1149–1217

```
1151 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(BaseNodeController::DiffAgainstRegistryInterface)
1153 Записывает в OutInterfaceUpdates значение FClassInterfaceUpdates()
1155 Объявляет — const FMetasoundFrontendClassMetadata& NodeClassMetadata = GetClassMetadata();
1156 Объявляет — const FMetasoundFrontendClassInterface& NodeClassInterface = GetClassInterface();
1157 Объявляет — Metasound::FNodeClassName NodeClassName = NodeClassMetadata.GetClassName().ToNodeClassName();
1159 Объявляет — FNodeClassRegistryKey RegistryKey;
1160 Если (bInUseHighestMinorVersion)
1162   Объявляет — FMetaSoundClassInfo ClassInfo;
1163   Объявляет — const bool bIsRegistered = ISearchEngine::Get().FindRegisteredClass(NodeClassMetadata.GetClassName().ToNodeClassName(), NodeClassMetadata.GetVersion().Major, ClassInfo);
1164   Если (bIsRegistered)
1166     Записывает в RegistryKey значение ClassInfo.ToRegistryKey()
1169 Иначе
1171   Записывает в RegistryKey значение FNodeClassRegistryKey(NodeClassMetadata)
1174 Объявляет — const bool bDidFindClass = INodeClassRegistry::GetChecked().FindFrontendClassFromRegistered(RegistryKey, OutInterfaceUpdates.RegistryClass);
1175 Если (!bDidFindClass)
1178   Вызывает Algo::Transform(NodeClassInterface.Inputs, OutInterfaceUpdates.RemovedInputs, [&](const FMetasoundFrontendClassInput& Input) { return &Input; })
1179   Вызывает Algo::Transform(NodeClassInterface.Outputs, OutInterfaceUpdates.RemovedOutputs, [&](const FMetasoundFrontendClassOutput& Output) { return &Output; })
1180   Записывает в OutInterfaceUpdates.RemovedConfiguration значение GetNodeConfiguration()
1181   Записывает в OutInterfaceUpdates.RemovedClassInterfaceOverride значение GetClassInterfaceOverride()
1183   Возвращает false
1187 Объявляет — FNodeConfigurationUpdateData NodeConfigUpdates;
1188 Вызывает FindNodeConfigurationUpdates(OutInterfaceUpdates.RegistryClass, NodeConfigUpdates, bInForceRegenerateClassInterfaceOverride)
1191 Объявляет — const FMetasoundFrontendClassInterface& ApplicableRegistryInterface = GetApplicableRegistryInterface(OutInterfaceUpdates.RegistryClass, NodeConfigUpdates);
1194 Вызывает DiffClassInterfaces(NodeClassInterface, ApplicableRegistryInterface, OutInterfaceUpdates)
1195 Объявляет — const bool bFoundDifferenceInInterface = OutInterfaceUpdates.ContainsRemovedMembers() || OutInterfaceUpdates.ContainsAddedMembers();
1198 Если (ShouldReplaceExistingNodeConfig(NodeConfigUpdates.RegisteredConfig, NodeConfigUpdates.ExistingConfig))
1200   Записывает в OutInterfaceUpdates.AddedConfiguration значение MoveTemp(NodeConfigUpdates.RegisteredConfig)
1201   Записывает в OutInterfaceUpdates.RemovedConfiguration значение NodeConfigUpdates.ExistingConfig
1204 Если (NodeConfigUpdates.bDidUpdateClassInterfaceOverride)
1208   Объявляет — const bool bReplaceClassInterfaceOverride = bFoundDifferenceInInterface || (NodeConfigUpdates.ExistingClassInterfaceOverride.IsValid() != NodeConfigUpdates.RegeneratedClassInterfaceOverride.IsValid());
1209   Если (bReplaceClassInterfaceOverride)
1211     Записывает в OutInterfaceUpdates.AddedClassInterfaceOverride значение MoveTemp(NodeConfigUpdates.RegeneratedClassInterfaceOverride)
1212     Записывает в OutInterfaceUpdates.RemovedClassInterfaceOverride значение NodeConfigUpdates.ExistingClassInterfaceOverride
1216 Возвращает true
```

<a id="sym-685284"></a>

## Metasound::Frontend::FBaseNodeController::DiffAgainstRegistryInterface::__anonaec1145c0f02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1178 · function

```
Metasound::Frontend::FBaseNodeController::DiffAgainstRegistryInterface::__anonaec1145c0f02(const FMetasoundFrontendClassInput& Input)
```

Лямбда AST · строки 1178–1178

```
1178 Захват лямбды — [&]
1178 Возвращает &Input
```

<a id="sym-685285"></a>

## Metasound::Frontend::FBaseNodeController::DiffAgainstRegistryInterface::__anonaec1145c1002

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1179 · function

```
Metasound::Frontend::FBaseNodeController::DiffAgainstRegistryInterface::__anonaec1145c1002(const FMetasoundFrontendClassOutput& Output)
```

Лямбда AST · строки 1179–1179

```
1179 Захват лямбды — [&]
1179 Возвращает &Output
```

<a id="sym-685286"></a>

## Metasound::Frontend::FBaseNodeController::CanAutoUpdate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1219 · function

```
bool Metasound::Frontend::FBaseNodeController::CanAutoUpdate(FClassInterfaceUpdates & OutInterfaceUpdates) const
```

AST с фрагментами · строки 1219–1299

```
1221 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(BaseNodeController::CanAutoUpdate)
1223 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1224   Записывает в OutInterfaceUpdates значение { }
1226   Объявляет — const FMetasoundFrontendClassMetadata& NodeClassMetadata = GetClassMetadata();
1227   Объявляет — const IMetaSoundAssetManager& AssetManager = IMetaSoundAssetManager::GetChecked();
1229   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FMetasoundFrontendClass RegistryClass;
1231   Если (!ISearchEngine::Get().FindClassWithHighestMinorVersion( NodeClassMetadata.GetClassName().ToNodeClassName(), NodeClassMetadata.GetVersion().Major, RegistryClass))
1233     Возвращает false
1235   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // 1. Document's class version is somehow higher than registries, so can't update. if (RegistryClass.Metadata.GetVersion() < NodeClassMetadata.GetVersion())
1240   Возвращает false
1245   Если (RegistryClass.Metadata.GetVersion() == NodeClassMetadata.GetVersion())
1247     Если (FVersioningManager::ChangeIDComparisonEnabledInAutoUpdate())
1254       Объявляет — const bool bIsAssetClass = AssetManager.IsAssetClass(RegistryClass.Metadata);
1255       Если (bIsAssetClass)
1257         Если (RegistryClass.Metadata.GetChangeID() == NodeClassMetadata.GetChangeID())
1259           Объявляет — const FGuid& NodeClassInterfaceChangeID = GetClassInterface().GetChangeID();
1260           Если (RegistryClass.GetDefaultInterface().GetChangeID() == NodeClassInterfaceChangeID)
1262             Возвращает false
1266       Иначе
1268         Если (!MetaSoundAutoUpdateNativeClassesOfEqualVersionCVar)
1270           Возвращает false
1275     Объявляет — constexpr bool bUseHighestMinorVersion = true;
1276     Объявляет — constexpr bool bForceRegenerateClassInterfaceOverride = true;
1278     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS DiffAgainstRegistryInterface(OutInterfaceUpdates, bUseHighestMinorVersion, bForceRegenerateClassInterfaceOverride);
1280     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return OutInterfaceUpdates.ContainsChanges();
1288   Объявляет — constexpr bool bUseHighestMinorVersion = true;
1289   Объявляет — constexpr bool bForceRegenerateClassInterfaceOverride = true;
1290   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS DiffAgainstRegistryInterface(OutInterfaceUpdates, bUseHighestMinorVersion, bForceRegenerateClassInterfaceOverride);
1292   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return true;
1295   Ветка препроцессора — #else // !WITH_EDITORONLY_DATA
1296     Возвращает false
```

<a id="sym-685287"></a>

## Metasound::Frontend::FBaseNodeController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1302 · function

```
FDocumentAccess Metasound::Frontend::FBaseNodeController::ShareAccess()
```

AST · строки 1302–1311

```
1304 Объявляет — FDocumentAccess Access;
1306 Записывает в Access.Node значение NodePtr
1307 Записывает в Access.ConstNode значение NodePtr
1308 Записывает в Access.ConstClass значение ClassPtr
1310 Возвращает Access
```

<a id="sym-685288"></a>

## Metasound::Frontend::FBaseNodeController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1313 · function

```
FConstDocumentAccess Metasound::Frontend::FBaseNodeController::ShareAccess() const
```

AST · строки 1313–1321

```
1315 Объявляет — FConstDocumentAccess Access;
1317 Записывает в Access.ConstNode значение NodePtr
1318 Записывает в Access.ConstClass значение ClassPtr
1320 Возвращает Access
```

<a id="sym-685289"></a>

## Metasound::Frontend::FNodeController::FNodeController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1327 · function

```
Metasound::Frontend::FNodeController::FNodeController(EPrivateToken InToken,const FNodeController::FInitParams & InParams)
```

AST · строки 1327–1331

```
1328 Инициализирует — : FBaseNodeController({InParams.NodePtr, InParams.ClassPtr, InParams.OwningGraph}) , GraphPtr(InParams.GraphPtr)
1330 Пустое тело функции.
```

<a id="sym-685290"></a>

## Metasound::Frontend::FNodeController::CreateNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1333 · function

```
FNodeHandle Metasound::Frontend::FNodeController::CreateNodeHandle(const FNodeController::FInitParams & InParams)
```

AST · строки 1333–1351

```
1335 Если (const FMetasoundFrontendNode* Node = InParams.NodePtr.Get())
1337   Если (const FMetasoundFrontendClass* Class = InParams.ClassPtr.Get())
1340     Если (Node->ClassID == Class->ID)
1342       Возвращает MakeShared<FNodeController>(EPrivateToken::Token, InParams)
1344     Иначе
1346       Вызывает UE_LOGF(LogMetaSound, Warning, "Frontend Node [NodeID:%ls, ClassID:%ls] is not of expected class class [ClassID:%ls]", *Node->GetID().ToString(), *Node->ClassID.ToString(), *Class->ID.ToString())
1350 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-685291"></a>

## Metasound::Frontend::FNodeController::CreateConstNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1353 · function

```
FConstNodeHandle Metasound::Frontend::FNodeController::CreateConstNodeHandle(const FNodeController::FInitParams & InParams)
```

AST · строки 1353–1371

```
1355 Если (const FMetasoundFrontendNode* Node = InParams.NodePtr.Get())
1357   Если (const FMetasoundFrontendClass* Class = InParams.ClassPtr.Get())
1360     Если (Node->ClassID == Class->ID)
1362       Возвращает MakeShared<const FNodeController>(EPrivateToken::Token, InParams)
1364     Иначе
1366       Вызывает UE_LOGF(LogMetaSound, Warning, "Frontend Node [NodeID:%ls, ClassID:%ls] is not of expected class class [ClassID:%ls]", *Node->GetID().ToString(), *Node->ClassID.ToString(), *Class->ID.ToString())
1370 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-685292"></a>

## Metasound::Frontend::FNodeController::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1373 · function

```
bool Metasound::Frontend::FNodeController::IsValid() const
```

AST · строки 1373–1376

```
1375 Возвращает FBaseNodeController::IsValid() && (nullptr != GraphPtr.Get())
```

<a id="sym-685293"></a>

## Metasound::Frontend::FNodeController::CreateInputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1378 · function

```
FInputHandle Metasound::Frontend::FNodeController::CreateInputController(FGuid InVertexID,FConstVertexAccessPtr InNodeVertexPtr,FConstClassInputAccessPtr InClassInputPtr,FNodeHandle InOwningNode) const
```

AST · строки 1378–1381

```
1380 Возвращает MakeShared<FBaseInputController>(FBaseInputController::FInitParams{InVertexID, InNodeVertexPtr, InClassInputPtr, GraphPtr, InOwningNode})
```

<a id="sym-685294"></a>

## Metasound::Frontend::FNodeController::CreateOutputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1383 · function

```
FOutputHandle Metasound::Frontend::FNodeController::CreateOutputController(FGuid InVertexID,FConstVertexAccessPtr InNodeVertexPtr,FConstClassOutputAccessPtr InClassOutputPtr,FNodeHandle InOwningNode) const
```

AST · строки 1383–1386

```
1385 Возвращает MakeShared<FBaseOutputController>(FBaseOutputController::FInitParams{InVertexID, InNodeVertexPtr, InClassOutputPtr, GraphPtr, InOwningNode})
```

<a id="sym-685295"></a>

## Metasound::Frontend::FNodeController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1388 · function

```
FDocumentAccess Metasound::Frontend::FNodeController::ShareAccess()
```

AST · строки 1388–1396

```
1390 Объявляет — FDocumentAccess Access = FBaseNodeController::ShareAccess();
1392 Записывает в Access.Graph значение GraphPtr
1393 Записывает в Access.ConstGraph значение GraphPtr
1395 Возвращает Access
```

<a id="sym-685296"></a>

## Metasound::Frontend::FNodeController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1398 · function

```
FConstDocumentAccess Metasound::Frontend::FNodeController::ShareAccess() const
```

AST · строки 1398–1405

```
1400 Объявляет — FConstDocumentAccess Access = FBaseNodeController::ShareAccess();
1402 Записывает в Access.ConstGraph значение GraphPtr
1404 Возвращает Access
```

<a id="sym-685297"></a>

## Metasound::Frontend::FOutputNodeController::FOutputNodeController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1411 · function

```
Metasound::Frontend::FOutputNodeController::FOutputNodeController(FOutputNodeController::EPrivateToken InToken,const FOutputNodeController::FInitParams & InParams)
```

AST · строки 1411–1416

```
1412 Инициализирует — : FBaseNodeController({InParams.NodePtr, InParams.ClassPtr, InParams.OwningGraph}) , GraphPtr(InParams.GraphPtr) , OwningGraphClassOutputPtr(InParams.OwningGraphClassOutputPtr)
1415 Пустое тело функции.
```

<a id="sym-685298"></a>

## Metasound::Frontend::FOutputNodeController::CreateOutputNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1418 · function

```
FNodeHandle Metasound::Frontend::FOutputNodeController::CreateOutputNodeHandle(const FOutputNodeController::FInitParams & InParams)
```

AST · строки 1418–1443

```
1420 Если (const FMetasoundFrontendNode* Node = InParams.NodePtr.Get())
1422   Если (const FMetasoundFrontendClass* Class = InParams.ClassPtr.Get())
1424     Если (EMetasoundFrontendClassType::Output == Class->Metadata.GetType())
1426       Если (Class->ID == Node->ClassID)
1428         Возвращает MakeShared<FOutputNodeController>(EPrivateToken::Token, InParams)
1430       Иначе
1432         Вызывает UE_LOGF(LogMetaSound, Warning, "Frontend Node [NodeID:%ls, ClassID:%ls] is not of expected class class [ClassID:%ls]", *Node->GetID().ToString(), *Node->ClassID.ToString(), *Class->ID.ToString())
1435     Иначе
1437       Вызывает UE_LOGF(LogMetaSound, Warning, "Frontend Class of incorrect class type [ClassID:%ls] while creating output node.. Must be EMetasoundFrontendClassType::Output.", *Class->ID.ToString())
1442 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-685299"></a>

## Metasound::Frontend::FOutputNodeController::GetDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1446 · function

```
const FText & Metasound::Frontend::FOutputNodeController::GetDescription() const
```

Границы Ctags · строки 1446–1454

```
1448 Если (const FMetasoundFrontendClassOutput* OwningOutput = OwningGraphClassOutputPtr.Get())
1450   Возвращает OwningOutput->Metadata.GetDescription()
1453 Возвращает Invalid::GetInvalidText()
```

<a id="sym-685300"></a>

## Metasound::Frontend::FOutputNodeController::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1456 · function

```
FText Metasound::Frontend::FOutputNodeController::GetDisplayName() const
```

AST · строки 1456–1464

```
1458 Если (const FMetasoundFrontendClassOutput* OwningOutput = OwningGraphClassOutputPtr.Get())
1460   Возвращает OwningOutput->Metadata.GetDisplayName()
1463 Возвращает Invalid::GetInvalidText()
```

<a id="sym-685301"></a>

## Metasound::Frontend::FOutputNodeController::SetDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1466 · function

```
void Metasound::Frontend::FOutputNodeController::SetDescription(const FText & InDescription)
```

AST · строки 1466–1474

```
1469 Если (FMetasoundFrontendClassOutput* ClassOutput = ConstCastAccessPtr<FClassOutputAccessPtr>(OwningGraphClassOutputPtr).Get())
1471   Вызывает ClassOutput->Metadata.SetDescription(InDescription)
1472   Вызывает OwningGraph->UpdateInterfaceChangeID()
```

<a id="sym-685302"></a>

## Metasound::Frontend::FOutputNodeController::SetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1476 · function

```
void Metasound::Frontend::FOutputNodeController::SetDisplayName(const FText & InDisplayName)
```

AST · строки 1476–1484

```
1479 Если (FMetasoundFrontendClassOutput* ClassOutput = ConstCastAccessPtr<FClassOutputAccessPtr>(OwningGraphClassOutputPtr).Get())
1481   Вызывает ClassOutput->Metadata.SetDisplayName(InDisplayName)
1482   Вызывает OwningGraph->UpdateInterfaceChangeID()
```

<a id="sym-685303"></a>

## Metasound::Frontend::FOutputNodeController::SetNodeName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1487 · function

```
void Metasound::Frontend::FOutputNodeController::SetNodeName(const FVertexName & InName)
```

AST · строки 1487–1510

```
1489 Если (FMetasoundFrontendNode* Node = NodePtr.Get())
1491   Записывает в Node->Name значение InName
1493   Перебор — for (FMetasoundFrontendVertex& Vertex : Node->Interface.Inputs)
1495     Записывает в Vertex.Name значение InName
1498   Перебор — for (FMetasoundFrontendVertex& Vertex : Node->Interface.Outputs)
1500     Записывает в Vertex.Name значение InName
1505 Если (FMetasoundFrontendClassOutput* ClassOutput = ConstCastAccessPtr<FClassOutputAccessPtr>(OwningGraphClassOutputPtr).Get())
1507   Записывает в ClassOutput->Name значение InName
1508   Вызывает OwningGraph->UpdateInterfaceChangeID()
```

<a id="sym-685304"></a>

## Metasound::Frontend::FOutputNodeController::CreateConstOutputNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1512 · function

```
FConstNodeHandle Metasound::Frontend::FOutputNodeController::CreateConstOutputNodeHandle(const FOutputNodeController::FInitParams & InParams)
```

AST · строки 1512–1537

```
1514 Если (const FMetasoundFrontendNode* Node = InParams.NodePtr.Get())
1516   Если (const FMetasoundFrontendClass* Class = InParams.ClassPtr.Get())
1518     Если (EMetasoundFrontendClassType::Output == Class->Metadata.GetType())
1520       Если (Class->ID == Node->ClassID)
1522         Возвращает MakeShared<const FOutputNodeController>(EPrivateToken::Token, InParams)
1524       Иначе
1526         Вызывает UE_LOGF(LogMetaSound, Warning, "Frontend Node [NodeID:%ls, ClassID:%ls] is not of expected class class [ClassID:%ls]", *Node->GetID().ToString(), *Node->ClassID.ToString(), *Class->ID.ToString())
1529     Иначе
1531       Вызывает UE_LOGF(LogMetaSound, Warning, "Frontend Class of incorrect class type [ClassID:%ls] while creating output node.. Must be EMetasoundFrontendClassType::Output.", *Class->ID.ToString())
1536 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-685305"></a>

## Metasound::Frontend::FOutputNodeController::GetDisplayTitle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1540 · function

```
const FText & Metasound::Frontend::FOutputNodeController::GetDisplayTitle() const
```

Границы Ctags · строки 1540–1544

```
1542 Объявляет — static FText OutputDisplayTitle = LOCTEXT("OutputNode_Title", "Output");
1543 Возвращает OutputDisplayTitle
```

<a id="sym-685306"></a>

## Metasound::Frontend::FOutputNodeController::GetInterfaceVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1547 · function

```
const FMetasoundFrontendVersion & Metasound::Frontend::FOutputNodeController::GetInterfaceVersion() const
```

Границы Ctags · строки 1547–1573

```
1549 Объявляет — FConstDocumentHandle OwningDocument = OwningGraph->GetOwningDocument();
1550 Объявляет — FConstGraphHandle RootGraph = OwningDocument->GetRootGraph();
1553 Объявляет — const bool bIsNodeOnRootGraph = OwningGraph->IsValid() && (RootGraph->GetClassID() == OwningGraph->GetClassID());
1554 Если (bIsNodeOnRootGraph)
1556   Если (const FMetasoundFrontendNode* Node = NodePtr.Get())
1558     Если (ensure(Node->Interface.Outputs.Num() == 1))
1560       Объявляет — const FMetasoundFrontendVertex& Output = Node->Interface.Outputs.Last();
1561       Перебор — for (const FMetasoundFrontendVersion& InterfaceVersion : OwningDocument->GetInterfaceVersions())
1563         Если (IInterfaceRegistry::Get().ContainsOutput(InterfaceVersion, Output))
1565           Возвращает InterfaceVersion
1572 Возвращает FMetasoundFrontendVersion::GetInvalid()
```

<a id="sym-685307"></a>

## Metasound::Frontend::FOutputNodeController::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1575 · function

```
bool Metasound::Frontend::FOutputNodeController::IsValid() const
```

AST · строки 1575–1578

```
1577 Возвращает OwningGraph->IsValid() && (nullptr != OwningGraphClassOutputPtr.Get()) && (nullptr != GraphPtr.Get())
```

<a id="sym-685308"></a>

## Metasound::Frontend::FOutputNodeController::CreateInputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1580 · function

```
FInputHandle Metasound::Frontend::FOutputNodeController::CreateInputController(FGuid InVertexID,FConstVertexAccessPtr InNodeVertexPtr,FConstClassInputAccessPtr InClassInputPtr,FNodeHandle InOwningNode) const
```

AST · строки 1580–1583

```
1582 Возвращает MakeShared<FOutputNodeInputController>(FOutputNodeInputController::FInitParams{InVertexID, InNodeVertexPtr, InClassInputPtr, OwningGraphClassOutputPtr, GraphPtr, InOwningNode})
```

<a id="sym-685309"></a>

## Metasound::Frontend::FOutputNodeController::CreateOutputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1585 · function

```
FOutputHandle Metasound::Frontend::FOutputNodeController::CreateOutputController(FGuid InVertexID,FConstVertexAccessPtr InNodeVertexPtr,FConstClassOutputAccessPtr InClassOutputPtr,FNodeHandle InOwningNode) const
```

AST · строки 1585–1588

```
1587 Возвращает MakeShared<FOutputNodeOutputController>(FOutputNodeOutputController::FInitParams{InVertexID, InNodeVertexPtr, InClassOutputPtr, OwningGraphClassOutputPtr, GraphPtr, InOwningNode})
```

<a id="sym-685310"></a>

## Metasound::Frontend::FOutputNodeController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1590 · function

```
FDocumentAccess Metasound::Frontend::FOutputNodeController::ShareAccess()
```

AST · строки 1590–1599

```
1592 Объявляет — FDocumentAccess Access = FBaseNodeController::ShareAccess();
1594 Записывает в Access.Graph значение GraphPtr
1595 Записывает в Access.ConstGraph значение GraphPtr
1596 Записывает в Access.ConstClassOutput значение OwningGraphClassOutputPtr
1598 Возвращает Access
```

<a id="sym-685311"></a>

## Metasound::Frontend::FOutputNodeController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1601 · function

```
FConstDocumentAccess Metasound::Frontend::FOutputNodeController::ShareAccess() const
```

AST · строки 1601–1609

```
1603 Объявляет — FConstDocumentAccess Access = FBaseNodeController::ShareAccess();
1605 Записывает в Access.ConstGraph значение GraphPtr
1606 Записывает в Access.ConstClassOutput значение OwningGraphClassOutputPtr
1608 Возвращает Access
```

<a id="sym-685312"></a>

## Metasound::Frontend::FInputNodeController::FInputNodeController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1611 · function

```
Metasound::Frontend::FInputNodeController::FInputNodeController(EPrivateToken InToken,const FInputNodeController::FInitParams & InParams)
```

AST · строки 1611–1616

```
1612 Инициализирует — : FBaseNodeController({InParams.NodePtr, InParams.ClassPtr, InParams.OwningGraph}) , OwningGraphClassInputPtr(InParams.OwningGraphClassInputPtr) , GraphPtr(InParams.GraphPtr)
1615 Пустое тело функции.
```

<a id="sym-685313"></a>

## Metasound::Frontend::FInputNodeController::CreateInputNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1618 · function

```
FNodeHandle Metasound::Frontend::FInputNodeController::CreateInputNodeHandle(const FInputNodeController::FInitParams & InParams)
```

AST · строки 1618–1643

```
1620 Если (const FMetasoundFrontendNode* Node = InParams.NodePtr.Get())
1622   Если (const FMetasoundFrontendClass* Class = InParams.ClassPtr.Get())
1624     Если (EMetasoundFrontendClassType::Input == Class->Metadata.GetType())
1626       Если (Class->ID == Node->ClassID)
1628         Возвращает MakeShared<FInputNodeController>(EPrivateToken::Token, InParams)
1630       Иначе
1632         Вызывает UE_LOGF(LogMetaSound, Warning, "Frontend Node [NodeID:%ls, ClassID:%ls] is not of expected class class [ClassID:%ls]", *Node->GetID().ToString(), *Node->ClassID.ToString(), *Class->ID.ToString())
1635     Иначе
1637       Вызывает UE_LOGF(LogMetaSound, Warning, "Frontend Class of incorrect class type [ClassID:%ls] while creating input node. Must be EMetasoundFrontendClassType::Input.", *Class->ID.ToString())
1642 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-685314"></a>

## Metasound::Frontend::FInputNodeController::CreateConstInputNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1645 · function

```
FConstNodeHandle Metasound::Frontend::FInputNodeController::CreateConstInputNodeHandle(const FInputNodeController::FInitParams & InParams)
```

AST · строки 1645–1670

```
1647 Если (const FMetasoundFrontendNode* Node = InParams.NodePtr.Get())
1649   Если (const FMetasoundFrontendClass* Class = InParams.ClassPtr.Get())
1651     Если (EMetasoundFrontendClassType::Input == Class->Metadata.GetType())
1653       Если (Class->ID == Node->ClassID)
1655         Возвращает MakeShared<const FInputNodeController>(EPrivateToken::Token, InParams)
1657       Иначе
1659         Вызывает UE_LOGF(LogMetaSound, Warning, "Frontend Node [NodeID:%ls, ClassID:%ls] is not of expected class class [ClassID:%ls]", *Node->GetID().ToString(), *Node->ClassID.ToString(), *Class->ID.ToString())
1662     Иначе
1664       Вызывает UE_LOGF(LogMetaSound, Warning, "Frontend Class of incorrect class type [ClassID:%ls] while creating input node. Must be EMetasoundFrontendClassType::Input.", *Class->ID.ToString())
1669 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-685315"></a>

## Metasound::Frontend::FInputNodeController::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1672 · function

```
bool Metasound::Frontend::FInputNodeController::IsValid() const
```

AST · строки 1672–1675

```
1674 Возвращает OwningGraph->IsValid() && (nullptr != OwningGraphClassInputPtr.Get()) && (nullptr != GraphPtr.Get())
```

<a id="sym-685316"></a>

## Metasound::Frontend::FInputNodeController::CreateInputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1677 · function

```
FInputHandle Metasound::Frontend::FInputNodeController::CreateInputController(FGuid InVertexID,FConstVertexAccessPtr InNodeVertexPtr,FConstClassInputAccessPtr InClassInputPtr,FNodeHandle InOwningNode) const
```

AST · строки 1677–1680

```
1679 Возвращает MakeShared<FInputNodeInputController>(FInputNodeInputController::FInitParams{InVertexID, InNodeVertexPtr, InClassInputPtr, OwningGraphClassInputPtr, GraphPtr, InOwningNode})
```

<a id="sym-685317"></a>

## Metasound::Frontend::FInputNodeController::CreateOutputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1682 · function

```
FOutputHandle Metasound::Frontend::FInputNodeController::CreateOutputController(FGuid InVertexID,FConstVertexAccessPtr InNodeVertexPtr,FConstClassOutputAccessPtr InClassOutputPtr,FNodeHandle InOwningNode) const
```

AST · строки 1682–1685

```
1684 Возвращает MakeShared<FInputNodeOutputController>(FInputNodeOutputController::FInitParams{InVertexID, InNodeVertexPtr, InClassOutputPtr, OwningGraphClassInputPtr, GraphPtr, InOwningNode})
```

<a id="sym-685318"></a>

## Metasound::Frontend::FInputNodeController::GetDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1688 · function

```
const FText & Metasound::Frontend::FInputNodeController::GetDescription() const
```

Границы Ctags · строки 1688–1696

```
1690 Если (const FMetasoundFrontendClassInput* OwningInput = OwningGraphClassInputPtr.Get())
1692   Возвращает OwningInput->Metadata.GetDescription()
1695 Возвращает Invalid::GetInvalidText()
```

<a id="sym-685319"></a>

## Metasound::Frontend::FInputNodeController::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1698 · function

```
FText Metasound::Frontend::FInputNodeController::GetDisplayName() const
```

AST · строки 1698–1706

```
1700 Если (const FMetasoundFrontendClassInput* OwningInput = OwningGraphClassInputPtr.Get())
1702   Возвращает OwningInput->Metadata.GetDisplayName()
1705 Возвращает Invalid::GetInvalidText()
```

<a id="sym-685320"></a>

## Metasound::Frontend::FInputNodeController::GetDisplayTitle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1708 · function

```
const FText & Metasound::Frontend::FInputNodeController::GetDisplayTitle() const
```

Границы Ctags · строки 1708–1712

```
1710 Объявляет — static FText InputDisplayTitle = LOCTEXT("InputNode_Title", "Input");
1711 Возвращает InputDisplayTitle
```

<a id="sym-685321"></a>

## Metasound::Frontend::FInputNodeController::GetInterfaceVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1715 · function

```
const FMetasoundFrontendVersion & Metasound::Frontend::FInputNodeController::GetInterfaceVersion() const
```

Границы Ctags · строки 1715–1743

```
1717 Объявляет — FConstDocumentHandle OwningDocument = OwningGraph->GetOwningDocument();
1718 Объявляет — FConstGraphHandle RootGraph = OwningDocument->GetRootGraph();
1721 Объявляет — const bool bIsNodeOnRootGraph = OwningGraph->IsValid() && (RootGraph->GetClassID() == OwningGraph->GetClassID());
1722 Если (bIsNodeOnRootGraph)
1724   Если (const FMetasoundFrontendNode* Node = NodePtr.Get())
1726     Если (ensure(Node->Interface.Inputs.Num() == 1))
1728       Объявляет — const TSet<FMetasoundFrontendVersion>& InterfaceVersions = OwningDocument->GetInterfaceVersions();
1729       Объявляет — const FMetasoundFrontendVertex& Input = Node->Interface.Inputs.Last();
1730       Перебор — for (const FMetasoundFrontendVersion& InterfaceVersion : InterfaceVersions)
1733         Если (IInterfaceRegistry::Get().ContainsInput(InterfaceVersion, Input))
1735           Возвращает InterfaceVersion
1742 Возвращает FMetasoundFrontendVersion::GetInvalid()
```

<a id="sym-685322"></a>

## Metasound::Frontend::FInputNodeController::SetDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1746 · function

```
void Metasound::Frontend::FInputNodeController::SetDescription(const FText & InDescription)
```

AST · строки 1746–1754

```
1749 Если (FMetasoundFrontendClassInput* ClassInput = ConstCastAccessPtr<FClassInputAccessPtr>(OwningGraphClassInputPtr).Get())
1751   Вызывает ClassInput->Metadata.SetDescription(InDescription)
1752   Вызывает OwningGraph->UpdateInterfaceChangeID()
```

<a id="sym-685323"></a>

## Metasound::Frontend::FInputNodeController::SetNodeName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1757 · function

```
void Metasound::Frontend::FInputNodeController::SetNodeName(const FVertexName & InName)
```

AST · строки 1757–1778

```
1759 Если (FMetasoundFrontendNode* Node = NodePtr.Get())
1761   Записывает в Node->Name значение InName
1763   Перебор — for (FMetasoundFrontendVertex& Vertex : Node->Interface.Inputs)
1765     Записывает в Vertex.Name значение InName
1768   Перебор — for (FMetasoundFrontendVertex& Vertex : Node->Interface.Outputs)
1770     Записывает в Vertex.Name значение InName
1774 Если (FMetasoundFrontendClassInput* ClassInput = ConstCastAccessPtr<FClassInputAccessPtr>(OwningGraphClassInputPtr).Get())
1776   Записывает в ClassInput->Name значение InName
```

<a id="sym-685324"></a>

## Metasound::Frontend::FInputNodeController::SetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1781 · function

```
void Metasound::Frontend::FInputNodeController::SetDisplayName(const FText & InDisplayName)
```

AST · строки 1781–1789

```
1784 Если (FMetasoundFrontendClassInput* ClassInput = ConstCastAccessPtr<FClassInputAccessPtr>(OwningGraphClassInputPtr).Get())
1786   Вызывает ClassInput->Metadata.SetDisplayName(InDisplayName)
1787   Вызывает OwningGraph->UpdateInterfaceChangeID()
```

<a id="sym-685325"></a>

## Metasound::Frontend::FInputNodeController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1792 · function

```
FDocumentAccess Metasound::Frontend::FInputNodeController::ShareAccess()
```

AST · строки 1792–1801

```
1794 Объявляет — FDocumentAccess Access = FBaseNodeController::ShareAccess();
1796 Записывает в Access.Graph значение GraphPtr
1797 Записывает в Access.ConstGraph значение GraphPtr
1798 Записывает в Access.ConstClassInput значение OwningGraphClassInputPtr
1800 Возвращает Access
```

<a id="sym-685326"></a>

## Metasound::Frontend::FInputNodeController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1803 · function

```
FConstDocumentAccess Metasound::Frontend::FInputNodeController::ShareAccess() const
```

AST · строки 1803–1811

```
1805 Объявляет — FConstDocumentAccess Access = FBaseNodeController::ShareAccess();
1807 Записывает в Access.ConstGraph значение GraphPtr
1808 Записывает в Access.ConstClassInput значение OwningGraphClassInputPtr
1810 Возвращает Access
```

<a id="sym-685327"></a>

## Metasound::Frontend::FVariableNodeController::FVariableNodeController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1816 · function

```
Metasound::Frontend::FVariableNodeController::FVariableNodeController(EPrivateToken InToken,const FVariableNodeController::FInitParams & InParams)
```

AST · строки 1816–1819

```
1817 Инициализирует — : FNodeController(FNodeController::EPrivateToken::Token, InParams)
1818 Пустое тело функции.
```

<a id="sym-685328"></a>

## Metasound::Frontend::FVariableNodeController::CreateNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1821 · function

```
FNodeHandle Metasound::Frontend::FVariableNodeController::CreateNodeHandle(const FVariableNodeController::FInitParams & InParams)
```

AST · строки 1821–1845

```
1823 Если (const FMetasoundFrontendNode* Node = InParams.NodePtr.Get())
1825   Если (const FMetasoundFrontendClass* Class = InParams.ClassPtr.Get())
1828     Если (Node->ClassID == Class->ID)
1830       Объявляет — EMetasoundFrontendClassType ClassType = Class->Metadata.GetType();
1833       Если (ensure(IsSupportedClassType(ClassType)))
1835         Возвращает MakeShared<FVariableNodeController>(EPrivateToken::Token, InParams)
1838     Иначе
1840       Вызывает UE_LOGF(LogMetaSound, Warning, "Frontend Node [NodeID:%ls, ClassID:%ls] is not of expected class class [ClassID:%ls]", *Node->GetID().ToString(), *Node->ClassID.ToString(), *Class->ID.ToString())
1844 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-685329"></a>

## Metasound::Frontend::FVariableNodeController::CreateConstNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1847 · function

```
FConstNodeHandle Metasound::Frontend::FVariableNodeController::CreateConstNodeHandle(const FVariableNodeController::FInitParams & InParams)
```

AST · строки 1847–1871

```
1849 Если (const FMetasoundFrontendNode* Node = InParams.NodePtr.Get())
1851   Если (const FMetasoundFrontendClass* Class = InParams.ClassPtr.Get())
1854     Если (Node->ClassID == Class->ID)
1856       Объявляет — EMetasoundFrontendClassType ClassType = Class->Metadata.GetType();
1859       Если (ensure(IsSupportedClassType(ClassType)))
1861         Возвращает MakeShared<const FVariableNodeController>(EPrivateToken::Token, InParams)
1864     Иначе
1866       Вызывает UE_LOGF(LogMetaSound, Warning, "Frontend Node [NodeID:%ls, ClassID:%ls] is not of expected class class [ClassID:%ls]", *Node->GetID().ToString(), *Node->ClassID.ToString(), *Class->ID.ToString())
1870 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-685330"></a>

## Metasound::Frontend::FVariableNodeController::CreateInputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1873 · function

```
FInputHandle Metasound::Frontend::FVariableNodeController::CreateInputController(FGuid InVertexID,FConstVertexAccessPtr InNodeVertexPtr,FConstClassInputAccessPtr InClassInputPtr,FNodeHandle InOwningNode) const
```

AST · строки 1873–1885

```
1875 Если (const FMetasoundFrontendClassInput* ClassInput = InClassInputPtr.Get())
1877   Если (IsVariableDataType(ClassInput->TypeName))
1879     Объявляет — FGraphAccessPtr SuperGraphPtr = ConstCastAccessPtr<FGraphAccessPtr>(Super::ShareAccess().ConstGraph);
1881     Возвращает MakeShared<FVariableInputController>(FVariableInputController::FInitParams{InVertexID, InNodeVertexPtr, InClassInputPtr, SuperGraphPtr, InOwningNode})
1884 Возвращает Super::CreateInputController(InVertexID, InNodeVertexPtr, InClassInputPtr, InOwningNode)
```

<a id="sym-685331"></a>

## Metasound::Frontend::FVariableNodeController::CreateOutputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1887 · function

```
FOutputHandle Metasound::Frontend::FVariableNodeController::CreateOutputController(FGuid InVertexID,FConstVertexAccessPtr InNodeVertexPtr,FConstClassOutputAccessPtr InClassOutputPtr,FNodeHandle InOwningNode) const
```

AST · строки 1887–1898

```
1889 Если (const FMetasoundFrontendClassOutput* ClassOutput = InClassOutputPtr.Get())
1891   Если (IsVariableDataType(ClassOutput->TypeName))
1893     Объявляет — FGraphAccessPtr SuperGraphPtr = ConstCastAccessPtr<FGraphAccessPtr>(Super::ShareAccess().ConstGraph);
1894     Возвращает MakeShared<FVariableOutputController>(FVariableOutputController::FInitParams{InVertexID, InNodeVertexPtr, InClassOutputPtr, SuperGraphPtr, InOwningNode})
1897 Возвращает Super::CreateOutputController(InVertexID, InNodeVertexPtr, InClassOutputPtr, InOwningNode)
```

<a id="sym-685332"></a>

## Metasound::Frontend::FVariableNodeController::IsSupportedClassType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1900 · function

```
bool Metasound::Frontend::FVariableNodeController::IsSupportedClassType(EMetasoundFrontendClassType InClassType)
```

AST · строки 1900–1907

```
1902 Объявляет — const bool bIsVariableNode = (InClassType == EMetasoundFrontendClassType::Variable) || (InClassType == EMetasoundFrontendClassType::VariableAccessor) || (InClassType == EMetasoundFrontendClassType::VariableDeferredAccessor) || (InClassType == EMetasoundFrontendClassType::VariableMutator);
1906 Возвращает bIsVariableNode
```

<a id="sym-685333"></a>

## Metasound::Frontend::FVariableNodeController::IsVariableDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.cpp, строка 1909 · function

```
bool Metasound::Frontend::FVariableNodeController::IsVariableDataType(const FName & InTypeName)
```

AST · строки 1909–1917

```
1911 Объявляет — FDataTypeRegistryInfo DataTypeInfo;
1912 Если (ensure(IDataTypeRegistry::Get().GetDataTypeInfo(InTypeName, DataTypeInfo)))
1914   Возвращает DataTypeInfo.bIsVariable
1916 Возвращает false
```

<a id="sym-685334"></a>

## Metasound::Frontend::FBaseNodeController::FBaseNodeController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 30 · prototype

```
Metasound::Frontend::FBaseNodeController::FBaseNodeController(const FInitParams & InParams)
```

Комментарий исходника

```
Construct a base node controller.
```

<a id="sym-685335"></a>

## Metasound::Frontend::FBaseNodeController::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 32 · prototype

```
bool Metasound::Frontend::FBaseNodeController::IsValid() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685202)

<a id="sym-685336"></a>

## Metasound::Frontend::FBaseNodeController::GetOwningGraphClassID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 35 · prototype

```
FGuid Metasound::Frontend::FBaseNodeController::GetOwningGraphClassID() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685203)

Комментарий исходника

```
Owning graph info
```

<a id="sym-685337"></a>

## Metasound::Frontend::FBaseNodeController::GetOwningGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 36 · prototype

```
FGraphHandle Metasound::Frontend::FBaseNodeController::GetOwningGraph()
```

[Разбор связанной реализации](symbols-0686.md#sym-685204)

<a id="sym-685338"></a>

## Metasound::Frontend::FBaseNodeController::GetOwningGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 37 · prototype

```
FConstGraphHandle Metasound::Frontend::FBaseNodeController::GetOwningGraph() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685205)

<a id="sym-685339"></a>

## Metasound::Frontend::FBaseNodeController::GetID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 40 · prototype

```
FGuid Metasound::Frontend::FBaseNodeController::GetID() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685206)

Комментарий исходника

```
Info about this node.
```

<a id="sym-685340"></a>

## Metasound::Frontend::FBaseNodeController::GetClassID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 41 · prototype

```
FGuid Metasound::Frontend::FBaseNodeController::GetClassID() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685207)

<a id="sym-685341"></a>

## Metasound::Frontend::FBaseNodeController::ClearInputLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 43 · prototype

```
bool Metasound::Frontend::FBaseNodeController::ClearInputLiteral(FGuid InVertexID)
```

[Разбор связанной реализации](symbols-0686.md#sym-685212)

<a id="sym-685342"></a>

## Metasound::Frontend::FBaseNodeController::GetInputLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 44 · prototype

```
const FMetasoundFrontendLiteral * Metasound::Frontend::FBaseNodeController::GetInputLiteral(const FGuid & InVertexID) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685208)

<a id="sym-685343"></a>

## Metasound::Frontend::FBaseNodeController::SetInputLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 45 · prototype

```
void Metasound::Frontend::FBaseNodeController::SetInputLiteral(const FMetasoundFrontendVertexLiteral & InVertexLiteral)
```

[Разбор связанной реализации](symbols-0686.md#sym-685209)

<a id="sym-685344"></a>

## Metasound::Frontend::FBaseNodeController::GetClassInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 47 · prototype

```
const FMetasoundFrontendClassInterface & Metasound::Frontend::FBaseNodeController::GetClassInterface() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685214)

<a id="sym-685345"></a>

## Metasound::Frontend::FBaseNodeController::GetClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 48 · prototype

```
const FMetasoundFrontendClassMetadata & Metasound::Frontend::FBaseNodeController::GetClassMetadata() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685215)

<a id="sym-685346"></a>

## Metasound::Frontend::FBaseNodeController::GetNodeInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 50 · prototype

```
const FMetasoundFrontendNodeInterface & Metasound::Frontend::FBaseNodeController::GetNodeInterface() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685216)

<a id="sym-685347"></a>

## Metasound::Frontend::FBaseNodeController::GetInputStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 53 · prototype

```
const FMetasoundFrontendInterfaceStyle & Metasound::Frontend::FBaseNodeController::GetInputStyle() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685217)

<a id="sym-685348"></a>

## Metasound::Frontend::FBaseNodeController::GetOutputStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 54 · prototype

```
const FMetasoundFrontendInterfaceStyle & Metasound::Frontend::FBaseNodeController::GetOutputStyle() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685218)

<a id="sym-685349"></a>

## Metasound::Frontend::FBaseNodeController::GetClassStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 55 · prototype

```
const FMetasoundFrontendClassStyle & Metasound::Frontend::FBaseNodeController::GetClassStyle() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685219)

<a id="sym-685350"></a>

## Metasound::Frontend::FBaseNodeController::GetNodeStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 59 · prototype

```
const FMetasoundFrontendNodeStyle & Metasound::Frontend::FBaseNodeController::GetNodeStyle() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685220)

<a id="sym-685351"></a>

## Metasound::Frontend::FBaseNodeController::SetNodeStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 60 · prototype

```
void Metasound::Frontend::FBaseNodeController::SetNodeStyle(const FMetasoundFrontendNodeStyle & InStyle)
```

[Разбор связанной реализации](symbols-0686.md#sym-685221)

<a id="sym-685352"></a>

## Metasound::Frontend::FBaseNodeController::SetNodeConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 63 · prototype

```
void Metasound::Frontend::FBaseNodeController::SetNodeConfiguration(TInstancedStruct<FMetaSoundFrontendNodeConfiguration> InConfig)
```

[Разбор связанной реализации](symbols-0686.md#sym-685269)

<a id="sym-685353"></a>

## Metasound::Frontend::FBaseNodeController::GetNodeConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 64 · prototype

```
TConstStructView<FMetaSoundFrontendNodeConfiguration> Metasound::Frontend::FBaseNodeController::GetNodeConfiguration() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685270)

<a id="sym-685354"></a>

## Metasound::Frontend::FBaseNodeController::DiffAgainstRegistryInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 68 · prototype

```
bool Metasound::Frontend::FBaseNodeController::DiffAgainstRegistryInterface(FClassInterfaceUpdates & OutInterfaceUpdates,bool bInUseHighestMinorVersion,bool bInForceRegenerateClassInterfaceOverride) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685283)

<a id="sym-685355"></a>

## Metasound::Frontend::FBaseNodeController::CanAutoUpdate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 71 · prototype

```
bool Metasound::Frontend::FBaseNodeController::CanAutoUpdate(FClassInterfaceUpdates & OutInterfaceUpdates) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685286)

<a id="sym-685356"></a>

## Metasound::Frontend::FBaseNodeController::ReplaceWithVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 74 · prototype

```
FNodeHandle Metasound::Frontend::FBaseNodeController::ReplaceWithVersion(const FMetasoundFrontendVersionNumber & InNewVersion,TArray<FVertexNameAndType> * OutDisconnectedInputs,TArray<FVertexNameAndType> * OutDisconnectedOutputs)
```

[Разбор связанной реализации](symbols-0686.md#sym-685261)

<a id="sym-685357"></a>

## Metasound::Frontend::FBaseNodeController::GetNodeName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 76 · prototype

```
const FVertexName & Metasound::Frontend::FBaseNodeController::GetNodeName() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685223)

<a id="sym-685358"></a>

## Metasound::Frontend::FBaseNodeController::SetNodeName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 79 · function

```
void Metasound::Frontend::FBaseNodeController::SetNodeName(const FVertexName & InName)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 79–79

```
79 Вызывает checkNoEntry()
```

<a id="sym-685359"></a>

## Metasound::Frontend::FBaseNodeController::GetDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 83 · prototype

```
const FText & Metasound::Frontend::FBaseNodeController::GetDescription() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685222)

Комментарий исходника

```
Description of the given node.
```

<a id="sym-685360"></a>

## Metasound::Frontend::FBaseNodeController::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 87 · prototype

```
FText Metasound::Frontend::FBaseNodeController::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685238)

Комментарий исходника

```
Returns the readable display name of the given node (Used only within MetaSound
Editor context, and not guaranteed to be a unique identifier).
```

<a id="sym-685361"></a>

## Metasound::Frontend::FBaseNodeController::SetDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 90 · function

```
void Metasound::Frontend::FBaseNodeController::SetDescription(const FText & InDescription)
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-685362"></a>

## Metasound::Frontend::FBaseNodeController::SetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 93 · function

```
void Metasound::Frontend::FBaseNodeController::SetDisplayName(const FText & InDisplayName)
```

Границы Ctags · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-685363"></a>

## Metasound::Frontend::FBaseNodeController::GetDisplayTitle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 96 · prototype

```
const FText & Metasound::Frontend::FBaseNodeController::GetDisplayTitle() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685237)

Комментарий исходника

```
Returns the title of the given node (what to label in visual node).
```

<a id="sym-685364"></a>

## Metasound::Frontend::FBaseNodeController::CanAddInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 99 · prototype

```
bool Metasound::Frontend::FBaseNodeController::CanAddInput(const FVertexName & InVertexName) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685224)

<a id="sym-685365"></a>

## Metasound::Frontend::FBaseNodeController::AddInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 100 · prototype

```
FInputHandle Metasound::Frontend::FBaseNodeController::AddInput(const FVertexName & InVertexName,const FMetasoundFrontendLiteral * InDefault)
```

[Разбор связанной реализации](symbols-0686.md#sym-685225)

<a id="sym-685366"></a>

## Metasound::Frontend::FBaseNodeController::RemoveInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 101 · prototype

```
bool Metasound::Frontend::FBaseNodeController::RemoveInput(FGuid InVertexID)
```

[Разбор связанной реализации](symbols-0686.md#sym-685226)

<a id="sym-685367"></a>

## Metasound::Frontend::FBaseNodeController::CanAddOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 103 · prototype

```
bool Metasound::Frontend::FBaseNodeController::CanAddOutput(const FVertexName & InVertexName) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685227)

<a id="sym-685368"></a>

## Metasound::Frontend::FBaseNodeController::AddOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 104 · prototype

```
FInputHandle Metasound::Frontend::FBaseNodeController::AddOutput(const FVertexName & InVertexName,const FMetasoundFrontendLiteral * InDefault)
```

[Разбор связанной реализации](symbols-0686.md#sym-685228)

<a id="sym-685369"></a>

## Metasound::Frontend::FBaseNodeController::RemoveOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 105 · prototype

```
bool Metasound::Frontend::FBaseNodeController::RemoveOutput(FGuid InVertexID)
```

[Разбор связанной реализации](symbols-0686.md#sym-685229)

<a id="sym-685370"></a>

## Metasound::Frontend::FBaseNodeController::GetInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 108 · prototype

```
TArray<FInputHandle> Metasound::Frontend::FBaseNodeController::GetInputs()
```

[Разбор связанной реализации](symbols-0686.md#sym-685230)

Комментарий исходника

```
Returns all node inputs.
```

<a id="sym-685371"></a>

## Metasound::Frontend::FBaseNodeController::GetConstInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 111 · prototype

```
TArray<FConstInputHandle> Metasound::Frontend::FBaseNodeController::GetConstInputs() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685235)

Комментарий исходника

```
Returns all node inputs.
```

<a id="sym-685372"></a>

## Metasound::Frontend::FBaseNodeController::IterateConstInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 113 · prototype

```
void Metasound::Frontend::FBaseNodeController::IterateConstInputs(TUniqueFunction<void (FConstInputHandle)> InFunction) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685239)

<a id="sym-685373"></a>

## Metasound::Frontend::FBaseNodeController::IterateConstOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 114 · prototype

```
void Metasound::Frontend::FBaseNodeController::IterateConstOutputs(TUniqueFunction<void (FConstOutputHandle)> InFunction) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685241)

<a id="sym-685374"></a>

## Metasound::Frontend::FBaseNodeController::IterateInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 116 · prototype

```
void Metasound::Frontend::FBaseNodeController::IterateInputs(TUniqueFunction<void (FInputHandle)> InFunction)
```

[Разбор связанной реализации](symbols-0686.md#sym-685232)

<a id="sym-685375"></a>

## Metasound::Frontend::FBaseNodeController::IterateOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 117 · prototype

```
void Metasound::Frontend::FBaseNodeController::IterateOutputs(TUniqueFunction<void (FOutputHandle)> InFunction)
```

[Разбор связанной реализации](symbols-0686.md#sym-685236)

<a id="sym-685376"></a>

## Metasound::Frontend::FBaseNodeController::GetNumInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 119 · prototype

```
int32 Metasound::Frontend::FBaseNodeController::GetNumInputs() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685231)

<a id="sym-685377"></a>

## Metasound::Frontend::FBaseNodeController::GetNumOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 120 · prototype

```
int32 Metasound::Frontend::FBaseNodeController::GetNumOutputs() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685234)

<a id="sym-685378"></a>

## Metasound::Frontend::FBaseNodeController::GetInputWithVertexName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 122 · prototype

```
FInputHandle Metasound::Frontend::FBaseNodeController::GetInputWithVertexName(const FVertexName & InName)
```

[Разбор связанной реализации](symbols-0686.md#sym-685242)

<a id="sym-685379"></a>

## Metasound::Frontend::FBaseNodeController::GetConstInputWithVertexName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 123 · prototype

```
FConstInputHandle Metasound::Frontend::FBaseNodeController::GetConstInputWithVertexName(const FVertexName & InName) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685243)

<a id="sym-685380"></a>

## Metasound::Frontend::FBaseNodeController::GetOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 126 · prototype

```
TArray<FOutputHandle> Metasound::Frontend::FBaseNodeController::GetOutputs()
```

[Разбор связанной реализации](symbols-0686.md#sym-685233)

Комментарий исходника

```
Returns all node outputs.
```

<a id="sym-685381"></a>

## Metasound::Frontend::FBaseNodeController::GetConstOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 129 · prototype

```
TArray<FConstOutputHandle> Metasound::Frontend::FBaseNodeController::GetConstOutputs() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685240)

Комментарий исходника

```
Returns all node outputs.
```

<a id="sym-685382"></a>

## Metasound::Frontend::FBaseNodeController::GetOutputWithVertexName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 131 · prototype

```
FOutputHandle Metasound::Frontend::FBaseNodeController::GetOutputWithVertexName(const FVertexName & InName)
```

[Разбор связанной реализации](symbols-0686.md#sym-685244)

<a id="sym-685383"></a>

## Metasound::Frontend::FBaseNodeController::GetConstOutputWithVertexName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 132 · prototype

```
FConstOutputHandle Metasound::Frontend::FBaseNodeController::GetConstOutputWithVertexName(const FVertexName & InName) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685245)

<a id="sym-685384"></a>

## Metasound::Frontend::FBaseNodeController::IsInterfaceMember

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 134 · prototype

```
bool Metasound::Frontend::FBaseNodeController::IsInterfaceMember() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685247)

<a id="sym-685385"></a>

## Metasound::Frontend::FBaseNodeController::GetInterfaceVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 135 · prototype

```
const FMetasoundFrontendVersion & Metasound::Frontend::FBaseNodeController::GetInterfaceVersion() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685248)

<a id="sym-685386"></a>

## Metasound::Frontend::FBaseNodeController::GetInputWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 141 · prototype

```
FInputHandle Metasound::Frontend::FBaseNodeController::GetInputWithID(FGuid InVertexID)
```

[Разбор связанной реализации](symbols-0686.md#sym-685246)

Комментарий исходника

```
Returns an input with the given id. 

If the input does not exist, an invalid handle is returned.
```

<a id="sym-685387"></a>

## Metasound::Frontend::FBaseNodeController::GetInputWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 147 · prototype

```
FConstInputHandle Metasound::Frontend::FBaseNodeController::GetInputWithID(FGuid InVertexID) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685249)

Комментарий исходника

```
Returns an input with the given name. 

If the input does not exist, an invalid handle is returned.
```

<a id="sym-685388"></a>

## Metasound::Frontend::FBaseNodeController::GetOutputWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 153 · prototype

```
FOutputHandle Metasound::Frontend::FBaseNodeController::GetOutputWithID(FGuid InVertexID)
```

[Разбор связанной реализации](symbols-0686.md#sym-685250)

Комментарий исходника

```
Returns an output with the given name. 

If the output does not exist, an invalid handle is returned.
```

<a id="sym-685389"></a>

## Metasound::Frontend::FBaseNodeController::GetOutputWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 159 · prototype

```
FConstOutputHandle Metasound::Frontend::FBaseNodeController::GetOutputWithID(FGuid InVertexID) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685251)

Комментарий исходника

```
Returns an output with the given name. 

If the output does not exist, an invalid handle is returned.
```

<a id="sym-685390"></a>

## Metasound::Frontend::FBaseNodeController::AsGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 161 · prototype

```
FGraphHandle Metasound::Frontend::FBaseNodeController::AsGraph()
```

[Разбор связанной реализации](symbols-0686.md#sym-685259)

<a id="sym-685391"></a>

## Metasound::Frontend::FBaseNodeController::AsGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 162 · prototype

```
FConstGraphHandle Metasound::Frontend::FBaseNodeController::AsGraph() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685260)

<a id="sym-685392"></a>

## Metasound::Frontend::FBaseNodeController::GetClassInterfaceForNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 166 · prototype

```
const FMetasoundFrontendClassInterface * Metasound::Frontend::FBaseNodeController::GetClassInterfaceForNode() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685258)

<a id="sym-685393"></a>

## Metasound::Frontend::FBaseNodeController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 168 · prototype

```
FDocumentAccess Metasound::Frontend::FBaseNodeController::ShareAccess()
```

[Разбор связанной реализации](symbols-0686.md#sym-685287)

<a id="sym-685394"></a>

## Metasound::Frontend::FBaseNodeController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 169 · prototype

```
FConstDocumentAccess Metasound::Frontend::FBaseNodeController::ShareAccess() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685288)

<a id="sym-685395"></a>

## Metasound::Frontend::FBaseNodeController::GetInputControllerParams

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 190 · prototype

```
TArray<FInputControllerParams> Metasound::Frontend::FBaseNodeController::GetInputControllerParams() const
```

Реализация для этой записи пока не установлена.

<a id="sym-685396"></a>

## Metasound::Frontend::FBaseNodeController::GetOutputControllerParams

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 191 · prototype

```
TArray<FOutputControllerParams> Metasound::Frontend::FBaseNodeController::GetOutputControllerParams() const
```

Реализация для этой записи пока не установлена.

<a id="sym-685397"></a>

## Metasound::Frontend::FBaseNodeController::FindInputControllerParamsWithVertexName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 193 · prototype

```
bool Metasound::Frontend::FBaseNodeController::FindInputControllerParamsWithVertexName(const FVertexName & InName,FInputControllerParams & OutParams) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685254)

<a id="sym-685398"></a>

## Metasound::Frontend::FBaseNodeController::FindOutputControllerParamsWithVertexName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 194 · prototype

```
bool Metasound::Frontend::FBaseNodeController::FindOutputControllerParamsWithVertexName(const FVertexName & InName,FOutputControllerParams & OutParams) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685255)

<a id="sym-685399"></a>

## Metasound::Frontend::FBaseNodeController::FindInputControllerParamsWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 196 · prototype

```
bool Metasound::Frontend::FBaseNodeController::FindInputControllerParamsWithID(FGuid InVertexID,FInputControllerParams & OutParams) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685256)

<a id="sym-685400"></a>

## Metasound::Frontend::FBaseNodeController::FindOutputControllerParamsWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 197 · prototype

```
bool Metasound::Frontend::FBaseNodeController::FindOutputControllerParamsWithID(FGuid InVertexID,FOutputControllerParams & OutParams) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685257)

<a id="sym-685401"></a>

## Metasound::Frontend::FBaseNodeController::CreateInputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 199 · prototype

```
FInputHandle Metasound::Frontend::FBaseNodeController::CreateInputController(FGuid InVertexID,FConstVertexAccessPtr InNodeVertexPtr,FConstClassInputAccessPtr InClassInputPtr,FNodeHandle InOwningNode) const
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-685402"></a>

## Metasound::Frontend::FBaseNodeController::CreateOutputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 200 · prototype

```
FOutputHandle Metasound::Frontend::FBaseNodeController::CreateOutputController(FGuid InVertexID,FConstVertexAccessPtr InNodeVertexPtr,FConstClassOutputAccessPtr InClassOutputPtr,FNodeHandle InOwningNode) const
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-685403"></a>

## Metasound::Frontend::FBaseNodeController::SetClassInterfaceOverride

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 203 · prototype

```
void Metasound::Frontend::FBaseNodeController::SetClassInterfaceOverride(TInstancedStruct<FMetasoundFrontendClassInterface> InClassInterfaceOverride)
```

[Разбор связанной реализации](symbols-0686.md#sym-685271)

<a id="sym-685404"></a>

## Metasound::Frontend::FBaseNodeController::GetClassInterfaceOverride

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 204 · prototype

```
TConstStructView<FMetasoundFrontendClassInterface> Metasound::Frontend::FBaseNodeController::GetClassInterfaceOverride() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685274)

<a id="sym-685405"></a>

## Metasound::Frontend::FBaseNodeController::FindRegisteredClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 216 · prototype

```
bool Metasound::Frontend::FBaseNodeController::FindRegisteredClass(const FMetasoundFrontendClassMetadata & InMetadata,bool bInUseHighestMinorVersion,FMetasoundFrontendClass & OutInterface) const
```

Реализация для этой записи пока не установлена.

<a id="sym-685406"></a>

## Metasound::Frontend::FBaseNodeController::ShouldReplaceExistingNodeConfig

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 218 · prototype

```
bool Metasound::Frontend::FBaseNodeController::ShouldReplaceExistingNodeConfig(TConstStructView<FMetaSoundFrontendNodeConfiguration> InRegisteredNodeConfig,TConstStructView<FMetaSoundFrontendNodeConfiguration> InExistingConfig) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685275)

<a id="sym-685407"></a>

## Metasound::Frontend::FBaseNodeController::GetApplicableRegistryInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 219 · prototype

```
const FMetasoundFrontendClassInterface & Metasound::Frontend::FBaseNodeController::GetApplicableRegistryInterface(const FMetasoundFrontendClass & InRegisteredClass,const FNodeConfigurationUpdateData & InNodeConfigUpdates) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685277)

<a id="sym-685408"></a>

## Metasound::Frontend::FBaseNodeController::FindNodeConfigurationUpdates

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 220 · prototype

```
void Metasound::Frontend::FBaseNodeController::FindNodeConfigurationUpdates(const FMetasoundFrontendClass & InRegisteredClass,FNodeConfigurationUpdateData & OutNodeConfigUpdates,bool bInForceRegenerateClassInterfaceOverride) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685276)

<a id="sym-685409"></a>

## Metasound::Frontend::FBaseNodeController::DiffClassInterfaces

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 223 · prototype

```
void Metasound::Frontend::FBaseNodeController::DiffClassInterfaces(const FMetasoundFrontendClassInterface & InOriginalInterface,const FMetasoundFrontendClassInterface & InNewInterface,FClassInterfaceUpdates & OutClassInterfaceUpdates) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685278)

<a id="sym-685410"></a>

## Metasound::Frontend::FBaseNodeController::CaptureNodeInstanceReplacementData

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 256 · prototype

```
FNodeInstanceReplacementData Metasound::Frontend::FBaseNodeController::CaptureNodeInstanceReplacementData()
```

[Разбор связанной реализации](symbols-0686.md#sym-685262)

<a id="sym-685411"></a>

## Metasound::Frontend::FBaseNodeController::ApplyNodeInstanceReplacementData

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 257 · prototype

```
void Metasound::Frontend::FBaseNodeController::ApplyNodeInstanceReplacementData(const FMetasoundFrontendClass & InReplacementClass,INodeController & InReplacementNode,FNodeInstanceReplacementData && InInstanceData,TArray<FVertexNameAndType> * OutDisconnectedInputs,TArray<FVertexNameAndType> * OutDisconnectedOutputs)
```

[Разбор связанной реализации](symbols-0686.md#sym-685265)

<a id="sym-685412"></a>

## Metasound::Frontend::FNodeController::FNodeController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 283 · prototype

```
Metasound::Frontend::FNodeController::FNodeController(EPrivateToken InToken,const FInitParams & InParams)
```

Комментарий исходника

```
Constructor takes a private token so it can only be instantiated by
using the static creation functions. This protects against some
error conditions which would result in a zombie object. The creation
methods can detect the error conditions and return an invalid controller
on error
```

<a id="sym-685413"></a>

## Metasound::Frontend::FNodeController::CreateNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 289 · prototype

```
FNodeHandle Metasound::Frontend::FNodeController::CreateNodeHandle(const FInitParams & InParams)
```

Комментарий исходника

```
Create a node handle for an external node. 

@return A Node handle. On error, an invalid node handle is returned.
```

<a id="sym-685414"></a>

## Metasound::Frontend::FNodeController::CreateConstNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 295 · prototype

```
FConstNodeHandle Metasound::Frontend::FNodeController::CreateConstNodeHandle(const FInitParams & InParams)
```

Комментарий исходника

```
Create a node handle for an external node. 

@return A Node handle. On error, an invalid node handle is returned.
```

<a id="sym-685415"></a>

## Metasound::Frontend::FNodeController::~FNodeController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 297 · prototype

```
Metasound::Frontend::FNodeController::~FNodeController()
```

Явное объявление · строки 297–297

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-685416"></a>

## Metasound::Frontend::FNodeController::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 299 · prototype

```
bool Metasound::Frontend::FNodeController::IsValid() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685292)

<a id="sym-685417"></a>

## Metasound::Frontend::FNodeController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 302 · prototype

```
FDocumentAccess Metasound::Frontend::FNodeController::ShareAccess()
```

[Разбор связанной реализации](symbols-0686.md#sym-685295)

<a id="sym-685418"></a>

## Metasound::Frontend::FNodeController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 303 · prototype

```
FConstDocumentAccess Metasound::Frontend::FNodeController::ShareAccess() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685296)

<a id="sym-685419"></a>

## Metasound::Frontend::FNodeController::CreateInputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 305 · prototype

```
FInputHandle Metasound::Frontend::FNodeController::CreateInputController(FGuid InVertexID,FConstVertexAccessPtr InNodeVertexPtr,FConstClassInputAccessPtr InClassInputPtr,FNodeHandle InOwningNode) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685293)

<a id="sym-685420"></a>

## Metasound::Frontend::FNodeController::CreateOutputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 306 · prototype

```
FOutputHandle Metasound::Frontend::FNodeController::CreateOutputController(FGuid InVertexID,FConstVertexAccessPtr InNodeVertexPtr,FConstClassOutputAccessPtr InClassOutputPtr,FNodeHandle InOwningNode) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685294)

<a id="sym-685421"></a>

## Metasound::Frontend::FOutputNodeController::FOutputNodeController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 335 · prototype

```
Metasound::Frontend::FOutputNodeController::FOutputNodeController(EPrivateToken InToken,const FInitParams & InParams)
```

Комментарий исходника

```
Constructor takes a private token so it can only be instantiated by
using the static creation functions. This protects against some
error conditions which would result in a zombie object. The creation
methods can detect the error conditions and return an invalid controller
on error
```

<a id="sym-685422"></a>

## Metasound::Frontend::FOutputNodeController::CreateOutputNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 341 · prototype

```
FNodeHandle Metasound::Frontend::FOutputNodeController::CreateOutputNodeHandle(const FInitParams & InParams)
```

Комментарий исходника

```
Create a node handle for an output node. 

@return A Node handle. On error, an invalid node handle is returned.
```

<a id="sym-685423"></a>

## Metasound::Frontend::FOutputNodeController::CreateConstOutputNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 347 · prototype

```
FConstNodeHandle Metasound::Frontend::FOutputNodeController::CreateConstOutputNodeHandle(const FInitParams & InParams)
```

Комментарий исходника

```
Create a node handle for an output node. 

@return A Node handle. On error, an invalid node handle is returned.
```

<a id="sym-685424"></a>

## Metasound::Frontend::FOutputNodeController::~FOutputNodeController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 350 · prototype

```
Metasound::Frontend::FOutputNodeController::~FOutputNodeController()
```

Явное объявление · строки 350–350

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-685425"></a>

## Metasound::Frontend::FOutputNodeController::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 352 · prototype

```
bool Metasound::Frontend::FOutputNodeController::IsValid() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685307)

<a id="sym-685426"></a>

## Metasound::Frontend::FOutputNodeController::GetDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 355 · prototype

```
const FText & Metasound::Frontend::FOutputNodeController::GetDescription() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685299)

<a id="sym-685427"></a>

## Metasound::Frontend::FOutputNodeController::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 356 · prototype

```
FText Metasound::Frontend::FOutputNodeController::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685300)

<a id="sym-685428"></a>

## Metasound::Frontend::FOutputNodeController::GetDisplayTitle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 357 · prototype

```
const FText & Metasound::Frontend::FOutputNodeController::GetDisplayTitle() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685305)

<a id="sym-685429"></a>

## Metasound::Frontend::FOutputNodeController::SetDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 358 · prototype

```
void Metasound::Frontend::FOutputNodeController::SetDescription(const FText & InDescription)
```

[Разбор связанной реализации](symbols-0686.md#sym-685301)

<a id="sym-685430"></a>

## Metasound::Frontend::FOutputNodeController::SetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 359 · prototype

```
void Metasound::Frontend::FOutputNodeController::SetDisplayName(const FText & InText)
```

[Разбор связанной реализации](symbols-0686.md#sym-685302)

<a id="sym-685431"></a>

## Metasound::Frontend::FOutputNodeController::SetNodeName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 362 · prototype

```
void Metasound::Frontend::FOutputNodeController::SetNodeName(const FVertexName & InName)
```

[Разбор связанной реализации](symbols-0686.md#sym-685303)

<a id="sym-685432"></a>

## Metasound::Frontend::FOutputNodeController::GetInterfaceVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 363 · prototype

```
const FMetasoundFrontendVersion & Metasound::Frontend::FOutputNodeController::GetInterfaceVersion() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685306)

<a id="sym-685433"></a>

## Metasound::Frontend::FOutputNodeController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 367 · prototype

```
FDocumentAccess Metasound::Frontend::FOutputNodeController::ShareAccess()
```

[Разбор связанной реализации](symbols-0686.md#sym-685310)

<a id="sym-685434"></a>

## Metasound::Frontend::FOutputNodeController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 368 · prototype

```
FConstDocumentAccess Metasound::Frontend::FOutputNodeController::ShareAccess() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685311)

<a id="sym-685435"></a>

## Metasound::Frontend::FOutputNodeController::CreateInputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 370 · prototype

```
FInputHandle Metasound::Frontend::FOutputNodeController::CreateInputController(FGuid InVertexID,FConstVertexAccessPtr InNodeVertexPtr,FConstClassInputAccessPtr InClassInputPtr,FNodeHandle InOwningNode) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685308)

<a id="sym-685436"></a>

## Metasound::Frontend::FOutputNodeController::CreateOutputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 372 · prototype

```
FOutputHandle Metasound::Frontend::FOutputNodeController::CreateOutputController(FGuid InVertexID,FConstVertexAccessPtr InNodeVertexPtr,FConstClassOutputAccessPtr InClassOutputPtr,FNodeHandle InOwningNode) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685309)

<a id="sym-685437"></a>

## Metasound::Frontend::FInputNodeController::FInputNodeController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 402 · prototype

```
Metasound::Frontend::FInputNodeController::FInputNodeController(EPrivateToken InToken,const FInitParams & InParams)
```

Комментарий исходника

```
Constructor takes a private token so it can only be instantiated by
using the static creation functions. This protects against some
error conditions which would result in a zombie object. The creation
methods can detect the error conditions and return an invalid controller
on error
```

<a id="sym-685438"></a>

## Metasound::Frontend::FInputNodeController::CreateInputNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 408 · prototype

```
FNodeHandle Metasound::Frontend::FInputNodeController::CreateInputNodeHandle(const FInitParams & InParams)
```

Комментарий исходника

```
Create a node handle for an input node. 

@return A Node handle. On error, an invalid node handle is returned.
```

<a id="sym-685439"></a>

## Metasound::Frontend::FInputNodeController::CreateConstInputNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 414 · prototype

```
FConstNodeHandle Metasound::Frontend::FInputNodeController::CreateConstInputNodeHandle(const FInitParams & InParams)
```

Комментарий исходника

```
Create a node handle for an input node. 

@return A Node handle. On error, an invalid node handle is returned.
```

<a id="sym-685440"></a>

## Metasound::Frontend::FInputNodeController::~FInputNodeController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 416 · prototype

```
Metasound::Frontend::FInputNodeController::~FInputNodeController()
```

Явное объявление · строки 416–416

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-685441"></a>

## Metasound::Frontend::FInputNodeController::GetDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 419 · prototype

```
const FText & Metasound::Frontend::FInputNodeController::GetDescription() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685318)

<a id="sym-685442"></a>

## Metasound::Frontend::FInputNodeController::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 420 · prototype

```
FText Metasound::Frontend::FInputNodeController::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685319)

<a id="sym-685443"></a>

## Metasound::Frontend::FInputNodeController::GetDisplayTitle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 421 · prototype

```
const FText & Metasound::Frontend::FInputNodeController::GetDisplayTitle() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685320)

<a id="sym-685444"></a>

## Metasound::Frontend::FInputNodeController::SetDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 422 · prototype

```
void Metasound::Frontend::FInputNodeController::SetDescription(const FText & InDescription)
```

[Разбор связанной реализации](symbols-0686.md#sym-685322)

<a id="sym-685445"></a>

## Metasound::Frontend::FInputNodeController::SetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 423 · prototype

```
void Metasound::Frontend::FInputNodeController::SetDisplayName(const FText & InText)
```

[Разбор связанной реализации](symbols-0686.md#sym-685324)

<a id="sym-685446"></a>

## Metasound::Frontend::FInputNodeController::GetInterfaceVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 426 · prototype

```
const FMetasoundFrontendVersion & Metasound::Frontend::FInputNodeController::GetInterfaceVersion() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685321)

<a id="sym-685447"></a>

## Metasound::Frontend::FInputNodeController::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 427 · prototype

```
bool Metasound::Frontend::FInputNodeController::IsValid() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685315)

<a id="sym-685448"></a>

## Metasound::Frontend::FInputNodeController::SetNodeName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 428 · prototype

```
void Metasound::Frontend::FInputNodeController::SetNodeName(const FVertexName & InName)
```

[Разбор связанной реализации](symbols-0686.md#sym-685323)

<a id="sym-685449"></a>

## Metasound::Frontend::FInputNodeController::ClearInputLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 431 · function

```
bool Metasound::Frontend::FInputNodeController::ClearInputLiteral(FGuid InVertexID)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 431–431

```
431 Возвращает false
```

<a id="sym-685450"></a>

## Metasound::Frontend::FInputNodeController::GetInputLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 432 · function

```
const FMetasoundFrontendLiteral * Metasound::Frontend::FInputNodeController::GetInputLiteral(const FGuid & InVertexID) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 432–432

```
432 Возвращает nullptr
```

<a id="sym-685451"></a>

## Metasound::Frontend::FInputNodeController::SetInputLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 433 · function

```
void Metasound::Frontend::FInputNodeController::SetInputLiteral(const FMetasoundFrontendVertexLiteral & InVertexLiteral)
```

AST · строки 433–433

```
433 Пустое тело функции.
```

<a id="sym-685452"></a>

## Metasound::Frontend::FInputNodeController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 437 · prototype

```
FDocumentAccess Metasound::Frontend::FInputNodeController::ShareAccess()
```

[Разбор связанной реализации](symbols-0686.md#sym-685325)

<a id="sym-685453"></a>

## Metasound::Frontend::FInputNodeController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 438 · prototype

```
FConstDocumentAccess Metasound::Frontend::FInputNodeController::ShareAccess() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685326)

<a id="sym-685454"></a>

## Metasound::Frontend::FInputNodeController::CreateInputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 440 · prototype

```
FInputHandle Metasound::Frontend::FInputNodeController::CreateInputController(FGuid InVertexID,FConstVertexAccessPtr InNodeVertexPtr,FConstClassInputAccessPtr InClassInputPtr,FNodeHandle InOwningNode) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685316)

<a id="sym-685455"></a>

## Metasound::Frontend::FInputNodeController::CreateOutputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 442 · prototype

```
FOutputHandle Metasound::Frontend::FInputNodeController::CreateOutputController(FGuid InVertexID,FConstVertexAccessPtr InNodeVertexPtr,FConstClassOutputAccessPtr InClassOutputPtr,FNodeHandle InOwningNode) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685317)

<a id="sym-685456"></a>

## Metasound::Frontend::FVariableNodeController::FVariableNodeController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 466 · prototype

```
Metasound::Frontend::FVariableNodeController::FVariableNodeController(EPrivateToken InToken,const FInitParams & InParams)
```

Комментарий исходника

```
Constructor takes a private token so it can only be instantiated by
using the static creation functions. This protects against some
error conditions which would result in a zombie object. The creation
methods can detect the error conditions and return an invalid controller
on error
```

<a id="sym-685457"></a>

## Metasound::Frontend::FVariableNodeController::CreateNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 472 · prototype

```
FNodeHandle Metasound::Frontend::FVariableNodeController::CreateNodeHandle(const FInitParams & InParams)
```

Комментарий исходника

```
Create a node handle for a variable node. 

@return A Node handle. On error, an invalid node handle is returned.
```

<a id="sym-685458"></a>

## Metasound::Frontend::FVariableNodeController::CreateConstNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 478 · prototype

```
FConstNodeHandle Metasound::Frontend::FVariableNodeController::CreateConstNodeHandle(const FInitParams & InParams)
```

Комментарий исходника

```
Create a node handle for a variable node.

@return A Node handle. On error, an invalid node handle is returned.
```

<a id="sym-685459"></a>

## Metasound::Frontend::FVariableNodeController::~FVariableNodeController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 480 · prototype

```
Metasound::Frontend::FVariableNodeController::~FVariableNodeController()
```

Явное объявление · строки 480–480

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-685460"></a>

## Metasound::Frontend::FVariableNodeController::CreateInputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 484 · prototype

```
FInputHandle Metasound::Frontend::FVariableNodeController::CreateInputController(FGuid InVertexID,FConstVertexAccessPtr InNodeVertexPtr,FConstClassInputAccessPtr InClassInputPtr,FNodeHandle InOwningNode) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685330)

<a id="sym-685461"></a>

## Metasound::Frontend::FVariableNodeController::CreateOutputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 485 · prototype

```
FOutputHandle Metasound::Frontend::FVariableNodeController::CreateOutputController(FGuid InVertexID,FConstVertexAccessPtr InNodeVertexPtr,FConstClassOutputAccessPtr InClassOutputPtr,FNodeHandle InOwningNode) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685331)

<a id="sym-685462"></a>

## Metasound::Frontend::FVariableNodeController::IsSupportedClassType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 489 · prototype

```
bool Metasound::Frontend::FVariableNodeController::IsSupportedClassType(EMetasoundFrontendClassType InClassType)
```

[Разбор связанной реализации](symbols-0686.md#sym-685332)

<a id="sym-685463"></a>

## Metasound::Frontend::FVariableNodeController::IsVariableDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeController.h, строка 490 · prototype

```
bool Metasound::Frontend::FVariableNodeController::IsVariableDataType(const FName & InTypeName)
```

[Разбор связанной реализации](symbols-0686.md#sym-685333)

<a id="sym-685464"></a>

## Metasound::Frontend::operator ==

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeMigration.cpp, строка 9 · function

```
bool Metasound::Frontend::operator ==(const FNodeMigrationInfo & InLHS,const FNodeMigrationInfo & InRHS)
```

AST · строки 9–19

```
11 Возвращает (InLHS.ClassName == InRHS.ClassName) && (InLHS.UEVersion == InRHS.UEVersion) && (InLHS.MajorVersion == InRHS.MajorVersion) && (InLHS.MinorVersion == InRHS.MinorVersion ) && (InLHS.FromPlugin == InRHS.FromPlugin) && (InLHS.FromModule == InRHS.FromModule) && (InLHS.ToPlugin == InRHS.ToPlugin) && (InLHS.ToModule == InRHS.ToModule)
```

<a id="sym-685465"></a>

## Metasound::Frontend::FNodeMigrationInfo::ToString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeMigration.cpp, строка 21 · function

```
FString Metasound::Frontend::FNodeMigrationInfo::ToString() const
```

AST · строки 21–41

```
23 Объявляет — TStringBuilder<256> StringBuilder;
24 Возвращает StringBuilder.Append(TEXT("Migration: ")) .Append(ClassName.ToString()) .AppendChar(' ') .Append(FString::FromInt(MajorVersion)) .AppendChar('.') .Append(FString::FromInt(MinorVersion)) .Append(TEXT(" From ")) .Append(FromPlugin.ToString()) .AppendChar('/') .Append(FromModule.ToString()) .Append(TEXT(" To ")) .Append(ToPlugin.ToString()) .AppendChar('/') .Append(ToModule.ToString()) .Append(TEXT(" in UE")) .Append(UEVersion.ToString()) .ToString()
```

<a id="sym-685466"></a>

## Metasound::Frontend::INodeTemplate::ResolveMemberDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeTemplateRegistry.cpp, строка 20 · function

```
FText Metasound::Frontend::INodeTemplate::ResolveMemberDisplayName(FName FullName,FText DisplayName,bool bIncludeNamespace)
```

AST · строки 20–36

```
22 Объявляет — FName Namespace;
23 Объявляет — FName ShortParamName;
24 Вызывает Audio::FParameterPath::SplitName(FullName, Namespace, ShortParamName)
25 Если (DisplayName.IsEmpty())
27   Записывает в DisplayName значение FText::FromName(ShortParamName)
30 Если (bIncludeNamespace && !Namespace.IsNone())
32   Возвращает FText::Format(NSLOCTEXT("MetasoundFrontend", "DisplayNameWithNamespaceFormat", "{0} ({1})"), DisplayName, FText::FromName(Namespace))
35 Возвращает DisplayName
```

<a id="sym-685467"></a>

## Metasound::Frontend::FNodeTemplateRegistry::FNodeTemplateRegistry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeTemplateRegistry.cpp, строка 42 · prototype

```
Metasound::Frontend::FNodeTemplateRegistry::FNodeTemplateRegistry()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-685468"></a>

## Metasound::Frontend::FNodeTemplateRegistry::~FNodeTemplateRegistry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeTemplateRegistry.cpp, строка 43 · prototype

```
Metasound::Frontend::FNodeTemplateRegistry::~FNodeTemplateRegistry()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-685469"></a>

## Metasound::Frontend::FNodeTemplateRegistry::FindTemplate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeTemplateRegistry.cpp, строка 45 · prototype

```
const INodeTemplate * Metasound::Frontend::FNodeTemplateRegistry::FindTemplate(const FNodeClassRegistryKey & InKey) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685475)

<a id="sym-685470"></a>

## Metasound::Frontend::FNodeTemplateRegistry::FindTemplate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeTemplateRegistry.cpp, строка 46 · prototype

```
const INodeTemplate * Metasound::Frontend::FNodeTemplateRegistry::FindTemplate(const FMetasoundFrontendClassName & InClassName) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685476)

<a id="sym-685471"></a>

## Metasound::Frontend::FNodeTemplateRegistry::Register

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeTemplateRegistry.cpp, строка 48 · prototype

```
void Metasound::Frontend::FNodeTemplateRegistry::Register(TUniquePtr<INodeTemplate> && InEntry)
```

[Разбор связанной реализации](symbols-0686.md#sym-685473)

<a id="sym-685472"></a>

## Metasound::Frontend::FNodeTemplateRegistry::Unregister

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeTemplateRegistry.cpp, строка 49 · prototype

```
void Metasound::Frontend::FNodeTemplateRegistry::Unregister(const FNodeClassRegistryKey & InKey)
```

[Разбор связанной реализации](symbols-0686.md#sym-685474)

<a id="sym-685473"></a>

## Metasound::Frontend::FNodeTemplateRegistry::Register

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeTemplateRegistry.cpp, строка 56 · function

```
void Metasound::Frontend::FNodeTemplateRegistry::Register(TUniquePtr<INodeTemplate> && InTemplate)
```

AST · строки 56–67

```
58 Если (ensure(InTemplate.IsValid()))
60   Объявляет — const FNodeClassRegistryKey Key = FNodeClassRegistryKey(InTemplate->GetFrontendClass().Metadata);
61   Если (ensure(Key.IsValid()))
63     Объявляет — TUniquePtr<const INodeTemplate>& Entry = Templates.Add(Key, MoveTemp(InTemplate));
64     Вызывает TemplateByClassName.Add(Entry->GetFrontendClass().Metadata.GetClassName(), Entry.Get())
```

<a id="sym-685474"></a>

## Metasound::Frontend::FNodeTemplateRegistry::Unregister

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeTemplateRegistry.cpp, строка 69 · function

```
void Metasound::Frontend::FNodeTemplateRegistry::Unregister(const FNodeClassRegistryKey & InKey)
```

AST · строки 69–76

```
71 Объявляет — TUniquePtr<const INodeTemplate> Removed;
72 Если (ensure(Templates.RemoveAndCopyValue(InKey, Removed)))
74   Вызывает ensure(TemplateByClassName.Remove(Removed->GetFrontendClass().Metadata.GetClassName()))
```

<a id="sym-685475"></a>

## Metasound::Frontend::FNodeTemplateRegistry::FindTemplate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeTemplateRegistry.cpp, строка 78 · function

```
const INodeTemplate * Metasound::Frontend::FNodeTemplateRegistry::FindTemplate(const FNodeClassRegistryKey & InKey) const
```

AST · строки 78–86

```
80 Если (const TUniquePtr<const INodeTemplate>* Template = Templates.Find(InKey))
82   Возвращает Template->Get()
85 Возвращает nullptr
```

<a id="sym-685476"></a>

## Metasound::Frontend::FNodeTemplateRegistry::FindTemplate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeTemplateRegistry.cpp, строка 88 · function

```
const INodeTemplate * Metasound::Frontend::FNodeTemplateRegistry::FindTemplate(const FMetasoundFrontendClassName & InClassName) const
```

AST · строки 88–101

```
90 Если (TemplateByClassName.Contains(InClassName))
92   Объявляет — TArray<const INodeTemplate*> FoundTemplates;
93   Объявляет — constexpr bool bMaintainOrder = false;
94   Вызывает TemplateByClassName.MultiFind(InClassName, FoundTemplates, bMaintainOrder)
95   Вызывает Algo::Sort(FoundTemplates, [](const INodeTemplate* A, const INodeTemplate* B) { return A->GetVersionNumber() < B->GetVersionNumber(); })
97   Возвращает FoundTemplates.Last()
100 Возвращает nullptr
```

<a id="sym-685477"></a>

## Metasound::Frontend::FNodeTemplateRegistry::FindTemplate::__anon5ac6db6d0102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeTemplateRegistry.cpp, строка 95 · function

```
Metasound::Frontend::FNodeTemplateRegistry::FindTemplate::__anon5ac6db6d0102(const INodeTemplate* A, const INodeTemplate* B)
```

Лямбда AST · строки 95–95

```
95 Захват лямбды — []
95 Возвращает A->GetVersionNumber() < B->GetVersionNumber()
```

<a id="sym-685478"></a>

## Metasound::Frontend::INodeTemplateRegistry::Get

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeTemplateRegistry.cpp, строка 103 · function

```
INodeTemplateRegistry & Metasound::Frontend::INodeTemplateRegistry::Get()
```

Границы Ctags · строки 103–107

```
105 Объявляет — static FNodeTemplateRegistry Registry;
106 Возвращает Registry
```

<a id="sym-685479"></a>

## Metasound::Frontend::FNodeTemplateBase::FindNodeClassInputDefaults

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeTemplateRegistry.cpp, строка 109 · function

```
const TArray<FMetasoundFrontendClassInputDefault> * Metasound::Frontend::FNodeTemplateBase::FindNodeClassInputDefaults(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,FName VertexName) const
```

AST · строки 109–129

```
111 Если (const FMetasoundFrontendVertex* Vertex = InBuilder.FindNodeInput(InNodeID, VertexName, &InPageID))
113   Объявляет — const FMetasoundFrontendNode* Node = InBuilder.FindNode(InNodeID, &InPageID);
114   Вызывает check(Node)
115   Если (const FMetasoundFrontendClass* Class = InBuilder.FindDependency(Node->ClassID))
117     Объявляет — const FMetasoundFrontendClassInterface& ClassInterface = Class->GetInterfaceForNode(*Node);
119     Объявляет — const EMetasoundFrontendClassType ClassType = Class->Metadata.GetType();
120     Объявляет — auto MatchesName = [&Vertex](const FMetasoundFrontendClassInput& Input) { return Input.Name == Vertex->Name; };
121     Если (const FMetasoundFrontendClassInput* Input = ClassInterface.Inputs.FindByPredicate(MatchesName))
123       Возвращает &Input->GetDefaults()
128 Возвращает nullptr
```

<a id="sym-685480"></a>

## Metasound::Frontend::FNodeTemplateBase::FindNodeClassInputDefaults::__anon5ac6db6d0202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeTemplateRegistry.cpp, строка 120 · function

```
Metasound::Frontend::FNodeTemplateBase::FindNodeClassInputDefaults::__anon5ac6db6d0202(const FMetasoundFrontendClassInput& Input)
```

Лямбда AST · строки 120–120

```
120 Захват лямбды — [&Vertex]
120 Возвращает Input.Name == Vertex->Name
```

<a id="sym-685481"></a>

## Metasound::Frontend::FNodeTemplateBase::CreateFrontendTemplateNodeConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeTemplateRegistry.cpp, строка 131 · function

```
TInstancedStruct<FMetaSoundFrontendTemplateNodeConfiguration> Metasound::Frontend::FNodeTemplateBase::CreateFrontendTemplateNodeConfiguration() const
```

AST · строки 131–134

```
133 Возвращает TInstancedStruct<FMetaSoundFrontendTemplateNodeConfiguration>()
```

<a id="sym-685482"></a>

## Metasound::Frontend::FNodeTemplateBase::GetNodeDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeTemplateRegistry.cpp, строка 137 · function

```
FText Metasound::Frontend::FNodeTemplateBase::GetNodeDisplayName(const IMetaSoundDocumentInterface & Interface,const FGuid & InPageID,const FGuid & InNodeID) const
```

AST · строки 137–140

```
139 Возвращает { }
```

<a id="sym-685483"></a>

## Metasound::Frontend::FNodeTemplateBase::GetInputVertexDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeTemplateRegistry.cpp, строка 142 · function

```
FText Metasound::Frontend::FNodeTemplateBase::GetInputVertexDisplayName(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,FName InputName) const
```

Возвращает результат FText::FromName с аргументами InputName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает FText::FromName(InputName)
```

<a id="sym-685484"></a>

## Metasound::Frontend::FNodeTemplateBase::GetOutputVertexDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeTemplateRegistry.cpp, строка 147 · function

```
FText Metasound::Frontend::FNodeTemplateBase::GetOutputVertexDisplayName(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,FName OutputName) const
```

Возвращает результат FText::FromName с аргументами OutputName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает FText::FromName(OutputName)
```

<a id="sym-685485"></a>

## Metasound::Frontend::FNodeTemplateBase::HasRequiredConnections

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeTemplateRegistry.cpp, строка 152 · function

```
bool Metasound::Frontend::FNodeTemplateBase::HasRequiredConnections(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,FString * OutMessage) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 152–155

```
154 Возвращает true
```

<a id="sym-685486"></a>

## Metasound::Frontend::FNodeTemplateBase::OnEdgeAdded

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeTemplateRegistry.cpp, строка 157 · function

```
bool Metasound::Frontend::FNodeTemplateBase::OnEdgeAdded(const FTemplateNodeEdgeTransactionContext & TransactionContext,DynamicGraph::FDynamicOperatorTransactor & OutTransactor) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 157–160

```
159 Возвращает false
```

<a id="sym-685487"></a>

## Metasound::Frontend::FNodeTemplateBase::OnNodeAdded

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeTemplateRegistry.cpp, строка 162 · function

```
bool Metasound::Frontend::FNodeTemplateBase::OnNodeAdded(const FTemplateNodeTransactionContext & TransactionContext,DynamicGraph::FDynamicOperatorTransactor & OutTransactor) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 162–165

```
164 Возвращает false
```

<a id="sym-685488"></a>

## Metasound::Frontend::FNodeTemplateBase::OnNodeConfigurationUpdated

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeTemplateRegistry.cpp, строка 167 · function

```
bool Metasound::Frontend::FNodeTemplateBase::OnNodeConfigurationUpdated(const FTemplateNodeTransactionContext & TransactionContext,DynamicGraph::FDynamicOperatorTransactor & OutTransactor) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 167–170

```
169 Возвращает false
```

<a id="sym-685489"></a>

## Metasound::Frontend::FNodeTemplateBase::OnRemoveSwappingEdge

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeTemplateRegistry.cpp, строка 172 · function

```
bool Metasound::Frontend::FNodeTemplateBase::OnRemoveSwappingEdge(const FTemplateNodeEdgeRemoveTransactionContext & TransactionContext,DynamicGraph::FDynamicOperatorTransactor & OutTransactor) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 172–175

```
174 Возвращает false
```

<a id="sym-685490"></a>

## Metasound::Frontend::FNodeTemplateBase::OnRemoveSwappingNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeTemplateRegistry.cpp, строка 177 · function

```
bool Metasound::Frontend::FNodeTemplateBase::OnRemoveSwappingNode(const FTemplateNodeTransactionContext & TransactionContext,DynamicGraph::FDynamicOperatorTransactor & OutTransactor) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 177–180

```
179 Возвращает false
```

<a id="sym-685491"></a>

## Metasound::Frontend::RegisterNodeTemplate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeTemplateRegistry.cpp, строка 184 · function

```
void Metasound::Frontend::RegisterNodeTemplate(TUniquePtr<INodeTemplate> && InTemplate)
```

AST · строки 184–209

```
186 Операция — class FTemplateRegistryEntry : public INodeTemplateRegistryEntry { const FMetasoundFrontendClass FrontendClass; public: FTemplateRegistryEntry(const INodeTemplate& InNodeTemplate) : FrontendClass(InNodeTemplate.GetFrontendClass()) { } virtual ~FTemplateRegistryEntry() = default; /** Return a FMetasoundFrontendClass which describes the node. */ virtual const FMetasoundFrontendClass& GetFrontendClass() const override { return FrontendClass; } }
205 Объявляет — TUniquePtr<INodeTemplateRegistryEntry> RegEntry = TUniquePtr<INodeTemplateRegistryEntry>(new FTemplateRegistryEntry(*InTemplate.Get()));
206 Вызывает FNodeClassRegistry::Get().RegisterNodeTemplate(MoveTemp(RegEntry))
208 Вызывает static_cast<FNodeTemplateRegistry&>(INodeTemplateRegistry::Get()).Register(MoveTemp(InTemplate))
```

<a id="sym-685492"></a>

## Metasound::Frontend::RegisterNodeTemplate::FTemplateRegistryEntry::FTemplateRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeTemplateRegistry.cpp, строка 191 · function

```
Metasound::Frontend::RegisterNodeTemplate::FTemplateRegistryEntry::FTemplateRegistryEntry(const INodeTemplate & InNodeTemplate)
```

AST · строки 191–194

```
192 Инициализирует — : FrontendClass(InNodeTemplate.GetFrontendClass())
193 Пустое тело функции.
```

<a id="sym-685493"></a>

## Metasound::Frontend::RegisterNodeTemplate::FTemplateRegistryEntry::~FTemplateRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeTemplateRegistry.cpp, строка 196 · prototype

```
Metasound::Frontend::RegisterNodeTemplate::FTemplateRegistryEntry::~FTemplateRegistryEntry()
```

Явное объявление · строки 196–196

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-685494"></a>

## Metasound::Frontend::RegisterNodeTemplate::FTemplateRegistryEntry::GetFrontendClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeTemplateRegistry.cpp, строка 199 · function

```
const FMetasoundFrontendClass & Metasound::Frontend::RegisterNodeTemplate::FTemplateRegistryEntry::GetFrontendClass() const
```

Границы Ctags · строки 199–202

```
201 Возвращает FrontendClass
```

<a id="sym-685495"></a>

## Metasound::Frontend::UnregisterNodeTemplate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeTemplateRegistry.cpp, строка 211 · function

```
void Metasound::Frontend::UnregisterNodeTemplate(const FMetasoundFrontendClassName & InClassName,const FMetasoundFrontendVersionNumber & InTemplateVersion)
```

AST · строки 211–219

```
213 Объявляет — const FNodeClassRegistryKey Key = FNodeClassRegistryKey(EMetasoundFrontendClassType::Template, InClassName, InTemplateVersion);
214 Если (ensure(Key.IsValid()))
216   Вызывает FNodeClassRegistry::Get().UnregisterNodeTemplate(Key)
217   Вызывает static_cast<FNodeTemplateRegistry&>(INodeTemplateRegistry::Get()).Unregister(Key)
```

<a id="sym-685496"></a>

## Metasound::Frontend::FBaseNodeUpdateTransform::FBaseNodeUpdateTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeUpdateTransform.cpp, строка 14 · function

```
Metasound::Frontend::FBaseNodeUpdateTransform::FBaseNodeUpdateTransform(const FNodeClassRegistryKey & InNewNodeClassKey)
```

AST · строки 14–17

```
15 Инициализирует — : NewNodeClassKey(InNewNodeClassKey)
16 Пустое тело функции.
```

<a id="sym-685497"></a>

## Metasound::Frontend::FBaseNodeUpdateTransform::CreateNodeUpdateTransformData

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeUpdateTransform.cpp, строка 19 · function

```
FNodeUpdateTransformData Metasound::Frontend::FBaseNodeUpdateTransform::CreateNodeUpdateTransformData(const FMetaSoundFrontendDocumentBuilder & InOutBuilder,const FGuid & InNodeID,const FGuid * InPageID) const
```

AST · строки 19–24

```
21 Объявляет — FNodeUpdateTransformData NodeUpdateTransformData;
22 Записывает в NodeUpdateTransformData.NodeReplacementData значение InOutBuilder.CaptureNodeInstanceReplacementData(InNodeID, InPageID)
23 Возвращает NodeUpdateTransformData
```

<a id="sym-685498"></a>

## Metasound::Frontend::FBaseNodeUpdateTransform::GetNewNodeClassKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeUpdateTransform.cpp, строка 26 · function

```
FNodeClassRegistryKey Metasound::Frontend::FBaseNodeUpdateTransform::GetNewNodeClassKey() const
```

AST · строки 26–29

```
28 Возвращает NewNodeClassKey
```

<a id="sym-685499"></a>

## Metasound::Frontend::FBaseNodeUpdateTransform::Update

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeUpdateTransform.cpp, строка 31 · function

```
void Metasound::Frontend::FBaseNodeUpdateTransform::Update(FMetaSoundFrontendDocumentBuilder & InOutBuilder,const FGuid InNodeID,const FGuid * InPageID) const
```

AST · строки 31–76

```
33 Объявляет — using namespace NodeReplacement;
35 Объявляет — const FMetasoundFrontendNode* OldNode = InOutBuilder.FindNode(InNodeID, InPageID);
36 Вызывает check(OldNode)
37 Объявляет — const FMetasoundFrontendClass* OldClass = InOutBuilder.FindDependency(OldNode->ClassID);
38 Вызывает check(OldClass)
40 Объявляет — const FNodeClassRegistryKey OldNodeClassKey = FNodeClassRegistryKey(OldClass->Metadata);
41 Объявляет — FNodeUpdateTransformData NodeUpdateTransformData = CreateNodeUpdateTransformData(InOutBuilder, InNodeID, InPageID);
43 Вызывает InOutBuilder.RemoveNode(InNodeID, InPageID)
45 Объявляет — const FMetasoundFrontendNode* NewNode = InOutBuilder.AddNodeByClassName(NewNodeClassKey.ClassName, NewNodeClassKey.Version.Major, NewNodeClassKey.Version.Minor, InNodeID, InPageID);
46 Вызывает check(NewNode)
48 Объявляет — const bool bNodeVersionUpdated = NewNodeClassKey.ClassName == OldNodeClassKey.ClassName && NewNodeClassKey.Version > OldNodeClassKey.Version;
50 Записывает в NodeUpdateTransformData.NodeReplacementData.Style.bMessageNodeUpdated значение bNodeVersionUpdated
52 Объявляет — TArray<FVertexNameAndType> DisconnectedInputs;
53 Объявляет — TArray<FVertexNameAndType> DisconnectedOutputs;
54 Вызывает InOutBuilder.ApplyNodeInstanceReplacementData(MoveTemp(NodeUpdateTransformData.NodeReplacementData), InNodeID, InPageID, &DisconnectedInputs, &DisconnectedOutputs)
57 Если ((DisconnectedInputs.Num() > 0) || (DisconnectedOutputs.Num() > 0))
59   Объявляет — UObject& MetaSound = InOutBuilder.CastDocumentObjectChecked<UObject>();
60   Объявляет — const FMetasoundAssetBase* MetaSoundAsset = IMetaSoundAssetManager::GetChecked().GetAsAsset(MetaSound);
62   Объявляет — const FString DebugAssetPath = MetaSoundAsset->GetOwningAssetName();
64   Перебор — for (const FVertexNameAndType& InputPin : DisconnectedInputs)
66     Вызывает METASOUND_VERSIONING_LOG(Display, TEXT("Auto-Updating '%s' node class '%s' to '%s': Previously connected input '%s' with data type '%s' no longer exists or was otherwise disconnected when replacing the node."), *DebugAssetPath, *OldNodeClassKey.ToString(), *NewNodeClassKey.ToString(), *InputPin.Get<0>().ToString(), *InputPin.Get<1>().ToString())
70   Перебор — for (const FVertexNameAndType& OutputPin : DisconnectedOutputs)
72     Вызывает METASOUND_VERSIONING_LOG(Display, TEXT("Auto-Updating '%s' node class '%s' to '%s': Previously connected output '%s' with data type '%s' no longer exists or was otherwise disconnected when replacing the node."), *DebugAssetPath, *OldNodeClassKey.ToString(), *NewNodeClassKey.ToString(), *OutputPin.Get<0>().ToString(), *OutputPin.Get<1>().ToString())
```

<a id="sym-685500"></a>

## Metasound::Frontend::FBaseNodeUpdateTransform::ShouldAutoApply

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeUpdateTransform.cpp, строка 78 · function

```
bool Metasound::Frontend::FBaseNodeUpdateTransform::ShouldAutoApply() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–81

```
80 Возвращает true
```

<a id="sym-685501"></a>

## Metasound::Frontend::FMaintainDefaultsNodeUpdateTransform::FMaintainDefaultsNodeUpdateTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeUpdateTransform.cpp, строка 83 · function

```
Metasound::Frontend::FMaintainDefaultsNodeUpdateTransform::FMaintainDefaultsNodeUpdateTransform(const FNodeClassRegistryKey & InTargetNodeClassKey)
```

AST · строки 83–87

```
84 Инициализирует — : FBaseNodeUpdateTransform(InTargetNodeClassKey)
85 Пустое тело функции.
```

<a id="sym-685502"></a>

## Metasound::Frontend::FMaintainDefaultsNodeUpdateTransform::CreateNodeUpdateTransformData

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeUpdateTransform.cpp, строка 89 · function

```
FNodeUpdateTransformData Metasound::Frontend::FMaintainDefaultsNodeUpdateTransform::CreateNodeUpdateTransformData(const FMetaSoundFrontendDocumentBuilder & InOutBuilder,const FGuid & InNodeID,const FGuid * InPageID) const
```

AST · строки 89–121

```
91 Объявляет — using namespace NodeReplacement;
93 Объявляет — FNodeUpdateTransformData NodeUpdateTransformData = FBaseNodeUpdateTransform::CreateNodeUpdateTransformData(InOutBuilder, InNodeID, InPageID);
96 Объявляет — const FMetasoundFrontendNode* Node = InOutBuilder.FindNode(InNodeID, InPageID);
97 Вызывает check(Node)
99 Объявляет — TArray<const FMetasoundFrontendVertex*> NodeInputs = InOutBuilder.FindNodeInputs(InNodeID, FName(), InPageID);
100 Перебор — for (const FMetasoundFrontendVertex* NodeInput : NodeInputs)
102   Вызывает check(NodeInput)
103   Объявляет — const FMetasoundFrontendVertexLiteral* VertexLiteral = InOutBuilder.FindNodeInputDefault(InNodeID, NodeInput->VertexID, InPageID);
105   Если (!VertexLiteral)
108     Если (const TArray<FMetasoundFrontendClassInputDefault>* NodeClassDefaults = InOutBuilder.FindNodeClassInputDefaults(InNodeID, NodeInput->Name, InPageID))
111       Объявляет — const FMetasoundFrontendClassInputDefault& NodeClassDefault = NodeClassDefaults->Last();
112       Объявляет — const FVertexNameAndType InputKey = { NodeInput->Name, NodeInput->TypeName };
113       Объявляет — FInputConnectionInfo* InputData = NodeUpdateTransformData.NodeReplacementData.InputConnections.Find(InputKey);
114       Вызывает check(InputData)
115       Записывает в InputData->DefaultValue значение NodeClassDefault.Literal
116       Записывает в InputData->bLiteralSet значение true
120 Возвращает NodeUpdateTransformData
```

<a id="sym-685503"></a>

## Metasound::Frontend::FMaintainDefaultsNodeUpdateTransform::ShouldAutoApply

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendNodeUpdateTransform.cpp, строка 123 · function

```
bool Metasound::Frontend::FMaintainDefaultsNodeUpdateTransform::ShouldAutoApply() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 123–126

```
125 Возвращает true
```

<a id="sym-685504"></a>

## Metasound::Frontend::FBaseOutputController::FBaseOutputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 16 · function

```
Metasound::Frontend::FBaseOutputController::FBaseOutputController(const FBaseOutputController::FInitParams & InParams)
```

AST · строки 16–23

```
17 Инициализирует — : ID(InParams.ID) , NodeVertexPtr(InParams.NodeVertexPtr) , ClassOutputPtr(InParams.ClassOutputPtr) , GraphPtr(InParams.GraphPtr) , OwningNode(InParams.OwningNode)
22 Пустое тело функции.
```

<a id="sym-685505"></a>

## Metasound::Frontend::FBaseOutputController::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 25 · function

```
bool Metasound::Frontend::FBaseOutputController::IsValid() const
```

AST · строки 25–28

```
27 Возвращает OwningNode->IsValid() && (nullptr != NodeVertexPtr.Get()) && (nullptr != GraphPtr.Get())
```

<a id="sym-685506"></a>

## Metasound::Frontend::FBaseOutputController::GetID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 30 · function

```
FGuid Metasound::Frontend::FBaseOutputController::GetID() const
```

AST · строки 30–33

```
32 Возвращает ID
```

<a id="sym-685507"></a>

## Metasound::Frontend::FBaseOutputController::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 35 · function

```
const FName & Metasound::Frontend::FBaseOutputController::GetDataType() const
```

Границы Ctags · строки 35–42

```
37 Если (const FMetasoundFrontendVertex* Vertex = NodeVertexPtr.Get())
39   Возвращает Vertex->TypeName
41 Возвращает Invalid::GetInvalidName()
```

<a id="sym-685508"></a>

## Metasound::Frontend::FBaseOutputController::GetName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 44 · function

```
const FVertexName & Metasound::Frontend::FBaseOutputController::GetName() const
```

Границы Ctags · строки 44–51

```
46 Если (const FMetasoundFrontendVertex* Vertex = NodeVertexPtr.Get())
48   Возвращает Vertex->Name
50 Возвращает Invalid::GetInvalidName()
```

<a id="sym-685509"></a>

## Metasound::Frontend::FBaseOutputController::GetVertexAccessType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 53 · function

```
EMetasoundFrontendVertexAccessType Metasound::Frontend::FBaseOutputController::GetVertexAccessType() const
```

AST с фрагментами · строки 53–73

```
55 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FConstOutputHandle ReroutedOutput = Frontend::FindReroutedOutput(AsShared());
57 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (ReroutedOutput->IsValid())
61 Если (ReroutedOutput->GetOwningNodeID() != GetOwningNodeID() || ReroutedOutput->GetID() != GetID())
63   Возвращает ReroutedOutput->GetVertexAccessType()
67 Если (const FMetasoundFrontendClassVertex* ClassOutput = ClassOutputPtr.Get())
69   Возвращает ClassOutput->AccessType
72 Возвращает EMetasoundFrontendVertexAccessType::Unset
```

<a id="sym-685510"></a>

## Metasound::Frontend::FBaseOutputController::GetOwningNodeID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 75 · function

```
FGuid Metasound::Frontend::FBaseOutputController::GetOwningNodeID() const
```

Возвращает результат OwningNode->GetID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает OwningNode->GetID()
```

<a id="sym-685511"></a>

## Metasound::Frontend::FBaseOutputController::GetOwningNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 80 · function

```
FNodeHandle Metasound::Frontend::FBaseOutputController::GetOwningNode()
```

AST · строки 80–83

```
82 Возвращает OwningNode
```

<a id="sym-685512"></a>

## Metasound::Frontend::FBaseOutputController::GetOwningNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 85 · function

```
FConstNodeHandle Metasound::Frontend::FBaseOutputController::GetOwningNode() const
```

AST · строки 85–88

```
87 Возвращает OwningNode
```

<a id="sym-685513"></a>

## Metasound::Frontend::FBaseOutputController::IsConnected

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 90 · function

```
bool Metasound::Frontend::FBaseOutputController::IsConnected() const
```

AST · строки 90–93

```
92 Возвращает (FindEdges().Num() > 0)
```

<a id="sym-685514"></a>

## Metasound::Frontend::FBaseOutputController::GetConnectedInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 95 · function

```
TArray<FInputHandle> Metasound::Frontend::FBaseOutputController::GetConnectedInputs()
```

AST · строки 95–114

```
97 Объявляет — TArray<FInputHandle> Inputs;
100 Объявляет — FGraphHandle Graph = OwningNode->GetOwningGraph();
102 Перебор — for (const FMetasoundFrontendEdge& Edge : FindEdges())
104   Объявляет — FNodeHandle InputNode = Graph->GetNodeWithID(Edge.ToNodeID);
106   Объявляет — FInputHandle Input = InputNode->GetInputWithID(Edge.ToVertexID);
107   Если (Input->IsValid())
109     Вызывает Inputs.Add(Input)
113 Возвращает Inputs
```

<a id="sym-685515"></a>

## Metasound::Frontend::FBaseOutputController::GetConstConnectedInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 116 · function

```
TArray<FConstInputHandle> Metasound::Frontend::FBaseOutputController::GetConstConnectedInputs() const
```

AST · строки 116–135

```
118 Объявляет — TArray<FConstInputHandle> Inputs;
121 Объявляет — FConstGraphHandle Graph = OwningNode->GetOwningGraph();
123 Перебор — for (const FMetasoundFrontendEdge& Edge : FindEdges())
125   Объявляет — FConstNodeHandle InputNode = Graph->GetNodeWithID(Edge.ToNodeID);
127   Объявляет — FConstInputHandle Input = InputNode->GetInputWithID(Edge.ToVertexID);
128   Если (Input->IsValid())
130     Вызывает Inputs.Add(Input)
134 Возвращает Inputs
```

<a id="sym-685516"></a>

## Metasound::Frontend::FBaseOutputController::Disconnect

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 137 · function

```
bool Metasound::Frontend::FBaseOutputController::Disconnect()
```

AST · строки 137–148

```
139 Объявляет — bool bSuccess = true;
140 Перебор — for (FInputHandle Input : GetConnectedInputs())
142   Если (Input->IsValid())
144     Обновляет bSuccess операцией &= с Disconnect(*Input)
147 Возвращает bSuccess
```

<a id="sym-685517"></a>

## Metasound::Frontend::FBaseOutputController::IsConnectionUserModifiable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 150 · function

```
bool Metasound::Frontend::FBaseOutputController::IsConnectionUserModifiable() const
```

AST · строки 150–164

```
152 Объявляет — FConstNodeHandle Owner = GetOwningNode();
153 Если (Owner->GetClassMetadata().GetType() == EMetasoundFrontendClassType::Template)
155   Объявляет — const FNodeRegistryKey Key(GetOwningNode()->GetClassMetadata());
156   Объявляет — const INodeTemplate* Template = INodeTemplateRegistry::Get().FindTemplate(Key);
157   Если (ensure(Template))
159     Возвращает Template->IsOutputConnectionUserModifiable()
163 Возвращает true
```

<a id="sym-685518"></a>

## Metasound::Frontend::FBaseOutputController::CanConnectTo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 166 · function

```
FConnectability Metasound::Frontend::FBaseOutputController::CanConnectTo(const IInputController & InController) const
```

Возвращает результат InController.CanConnectTo с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает InController.CanConnectTo(*this)
```

<a id="sym-685519"></a>

## Metasound::Frontend::FBaseOutputController::Connect

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 171 · function

```
bool Metasound::Frontend::FBaseOutputController::Connect(IInputController & InController)
```

Возвращает результат InController.Connect с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает InController.Connect(*this)
```

<a id="sym-685520"></a>

## Metasound::Frontend::FBaseOutputController::ConnectWithConverterNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 176 · function

```
bool Metasound::Frontend::FBaseOutputController::ConnectWithConverterNode(IInputController & InController,const FConverterNodeInfo & InNodeClassName)
```

Возвращает результат InController.ConnectWithConverterNode с аргументами *this, InNodeClassName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает InController.ConnectWithConverterNode(*this, InNodeClassName)
```

<a id="sym-685521"></a>

## Metasound::Frontend::FBaseOutputController::Disconnect

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 181 · function

```
bool Metasound::Frontend::FBaseOutputController::Disconnect(IInputController & InController)
```

Возвращает результат InController.Disconnect с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает InController.Disconnect(*this)
```

<a id="sym-685522"></a>

## Metasound::Frontend::FBaseOutputController::FindEdges

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 186 · function

```
TArray<FMetasoundFrontendEdge> Metasound::Frontend::FBaseOutputController::FindEdges() const
```

AST · строки 186–202

```
188 Если (const FMetasoundFrontendGraph* Graph = GraphPtr.Get())
190   Объявляет — const FGuid NodeID = GetOwningNodeID();
191   Объявляет — FGuid VertexID = GetID();
193   Объявляет — auto EdgeHasMatchingSource = [&](const FMetasoundFrontendEdge& Edge) { return (Edge.FromNodeID == NodeID) && (Edge.FromVertexID == VertexID); };
198   Возвращает Graph->Edges.FilterByPredicate(EdgeHasMatchingSource)
201 Возвращает TArray<FMetasoundFrontendEdge>()
```

<a id="sym-685523"></a>

## Metasound::Frontend::FBaseOutputController::FindEdges::__anon0d5ab9670102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 194 · function

```
Metasound::Frontend::FBaseOutputController::FindEdges::__anon0d5ab9670102(const FMetasoundFrontendEdge& Edge)
```

Лямбда AST · строки 194–196

```
193 Захват лямбды — [&]
195 Возвращает (Edge.FromNodeID == NodeID) && (Edge.FromVertexID == VertexID)
```

<a id="sym-685524"></a>

## Metasound::Frontend::FBaseOutputController::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 205 · function

```
FText Metasound::Frontend::FBaseOutputController::GetDisplayName() const
```

AST · строки 205–213

```
207 Если (const FMetasoundFrontendClassOutput* Output = ClassOutputPtr.Get())
209   Возвращает Output->Metadata.GetDisplayName()
212 Возвращает Invalid::GetInvalidText()
```

<a id="sym-685525"></a>

## Metasound::Frontend::FBaseOutputController::GetTooltip

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 215 · function

```
const FText & Metasound::Frontend::FBaseOutputController::GetTooltip() const
```

Границы Ctags · строки 215–223

```
217 Если (const FMetasoundFrontendClassOutput* Output = ClassOutputPtr.Get())
219   Возвращает Output->Metadata.GetDescription()
222 Возвращает Invalid::GetInvalidText()
```

<a id="sym-685526"></a>

## Metasound::Frontend::FBaseOutputController::GetMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 225 · function

```
const FMetasoundFrontendVertexMetadata & Metasound::Frontend::FBaseOutputController::GetMetadata() const
```

Границы Ctags · строки 225–233

```
227 Если (const FMetasoundFrontendClassOutput* Output = ClassOutputPtr.Get())
229   Возвращает Output->Metadata
232 Возвращает Invalid::GetInvalidVertexMetadata()
```

<a id="sym-685527"></a>

## Metasound::Frontend::FBaseOutputController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 236 · function

```
FDocumentAccess Metasound::Frontend::FBaseOutputController::ShareAccess()
```

AST · строки 236–246

```
238 Объявляет — FDocumentAccess Access;
240 Записывает в Access.ConstVertex значение NodeVertexPtr
241 Записывает в Access.ConstClassOutput значение ClassOutputPtr
242 Записывает в Access.Graph значение GraphPtr
243 Записывает в Access.ConstGraph значение GraphPtr
245 Возвращает Access
```

<a id="sym-685528"></a>

## Metasound::Frontend::FBaseOutputController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 248 · function

```
FConstDocumentAccess Metasound::Frontend::FBaseOutputController::ShareAccess() const
```

AST · строки 248–257

```
250 Объявляет — FConstDocumentAccess Access;
252 Записывает в Access.ConstVertex значение NodeVertexPtr
253 Записывает в Access.ConstClassOutput значение ClassOutputPtr
254 Записывает в Access.ConstGraph значение GraphPtr
256 Возвращает Access
```

<a id="sym-685529"></a>

## Metasound::Frontend::FInputNodeOutputController::FInputNodeOutputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 262 · function

```
Metasound::Frontend::FInputNodeOutputController::FInputNodeOutputController(const FInputNodeOutputController::FInitParams & InParams)
```

AST · строки 262–266

```
263 Инициализирует — : FBaseOutputController({InParams.ID, InParams.NodeVertexPtr, InParams.ClassOutputPtr, InParams.GraphPtr, InParams.OwningNode}) , OwningGraphClassInputPtr(InParams.OwningGraphClassInputPtr)
265 Пустое тело функции.
```

<a id="sym-685530"></a>

## Metasound::Frontend::FInputNodeOutputController::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 268 · function

```
bool Metasound::Frontend::FInputNodeOutputController::IsValid() const
```

AST · строки 268–271

```
270 Возвращает FBaseOutputController::IsValid() && (nullptr != OwningGraphClassInputPtr.Get())
```

<a id="sym-685531"></a>

## Metasound::Frontend::FInputNodeOutputController::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 274 · function

```
FText Metasound::Frontend::FInputNodeOutputController::GetDisplayName() const
```

AST · строки 274–291

```
276 Если (const FMetasoundFrontendClassInput* OwningInput = OwningGraphClassInputPtr.Get())
278   Если (const FMetasoundFrontendClassOutput* ClassOutput = ClassOutputPtr.Get())
281     Записывает в CachedDisplayName значение FText::Format(LOCTEXT("InputNodeOutputControllerFormat", "{1} {0}"), OwningInput->Metadata.GetDisplayName(), ClassOutput->Metadata.GetDisplayName())
283   Иначе
286     Записывает в CachedDisplayName значение OwningInput->Metadata.GetDisplayName()
290 Возвращает CachedDisplayName
```

<a id="sym-685532"></a>

## Metasound::Frontend::FInputNodeOutputController::GetTooltip

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 293 · function

```
const FText & Metasound::Frontend::FInputNodeOutputController::GetTooltip() const
```

Границы Ctags · строки 293–301

```
295 Если (const FMetasoundFrontendClassInput* Input = OwningGraphClassInputPtr.Get())
297   Возвращает Input->Metadata.GetDescription()
300 Возвращает Invalid::GetInvalidText()
```

<a id="sym-685533"></a>

## Metasound::Frontend::FInputNodeOutputController::GetMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 303 · function

```
const FMetasoundFrontendVertexMetadata & Metasound::Frontend::FInputNodeOutputController::GetMetadata() const
```

Границы Ctags · строки 303–311

```
305 Если (const FMetasoundFrontendClassInput* Input = OwningGraphClassInputPtr.Get())
307   Возвращает Input->Metadata
310 Возвращает Invalid::GetInvalidVertexMetadata()
```

<a id="sym-685534"></a>

## Metasound::Frontend::FInputNodeOutputController::SetName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 314 · function

```
void Metasound::Frontend::FInputNodeOutputController::SetName(const FVertexName & InName)
```

AST · строки 314–320

```
316 Если (FMetasoundFrontendVertex* Vertex = ConstCastAccessPtr<FVertexAccessPtr>(NodeVertexPtr).Get())
318   Записывает в Vertex->Name значение InName
```

<a id="sym-685535"></a>

## Metasound::Frontend::FInputNodeOutputController::GetVertexAccessType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 322 · function

```
EMetasoundFrontendVertexAccessType Metasound::Frontend::FInputNodeOutputController::GetVertexAccessType() const
```

AST · строки 322–325

```
324 Возвращает OwningGraphClassInputPtr.Get()->AccessType
```

<a id="sym-685536"></a>

## Metasound::Frontend::FInputNodeOutputController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 327 · function

```
FDocumentAccess Metasound::Frontend::FInputNodeOutputController::ShareAccess()
```

AST · строки 327–334

```
329 Объявляет — FDocumentAccess Access = FBaseOutputController::ShareAccess();
331 Записывает в Access.ConstClassInput значение OwningGraphClassInputPtr
333 Возвращает Access
```

<a id="sym-685537"></a>

## Metasound::Frontend::FInputNodeOutputController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 336 · function

```
FConstDocumentAccess Metasound::Frontend::FInputNodeOutputController::ShareAccess() const
```

AST · строки 336–343

```
338 Объявляет — FConstDocumentAccess Access = FBaseOutputController::ShareAccess();
340 Записывает в Access.ConstClassInput значение OwningGraphClassInputPtr
342 Возвращает Access
```

<a id="sym-685538"></a>

## Metasound::Frontend::FOutputNodeOutputController::FOutputNodeOutputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 348 · function

```
Metasound::Frontend::FOutputNodeOutputController::FOutputNodeOutputController(const FOutputNodeOutputController::FInitParams & InParams)
```

AST · строки 348–352

```
349 Инициализирует — : FBaseOutputController({InParams.ID, InParams.NodeVertexPtr, InParams.ClassOutputPtr, InParams.GraphPtr, InParams.OwningNode}) , OwningGraphClassOutputPtr(InParams.OwningGraphClassOutputPtr)
351 Пустое тело функции.
```

<a id="sym-685539"></a>

## Metasound::Frontend::FOutputNodeOutputController::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 354 · function

```
bool Metasound::Frontend::FOutputNodeOutputController::IsValid() const
```

AST · строки 354–357

```
356 Возвращает FBaseOutputController::IsValid() && (nullptr != OwningGraphClassOutputPtr.Get())
```

<a id="sym-685540"></a>

## Metasound::Frontend::FOutputNodeOutputController::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 360 · function

```
FText Metasound::Frontend::FOutputNodeOutputController::GetDisplayName() const
```

AST · строки 360–368

```
362 Если (const FMetasoundFrontendClassOutput* OwningOutput = OwningGraphClassOutputPtr.Get())
364   Возвращает OwningOutput->Metadata.GetDisplayName()
367 Возвращает Invalid::GetInvalidText()
```

<a id="sym-685541"></a>

## Metasound::Frontend::FOutputNodeOutputController::GetTooltip

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 370 · function

```
const FText & Metasound::Frontend::FOutputNodeOutputController::GetTooltip() const
```

Границы Ctags · строки 370–378

```
372 Если (const FMetasoundFrontendClassOutput* OwningOutput = OwningGraphClassOutputPtr.Get())
374   Возвращает OwningOutput->Metadata.GetDescription()
377 Возвращает Invalid::GetInvalidText()
```

<a id="sym-685542"></a>

## Metasound::Frontend::FOutputNodeOutputController::GetMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 380 · function

```
const FMetasoundFrontendVertexMetadata & Metasound::Frontend::FOutputNodeOutputController::GetMetadata() const
```

Границы Ctags · строки 380–388

```
382 Если (const FMetasoundFrontendClassOutput* OwningOutput = OwningGraphClassOutputPtr.Get())
384   Возвращает OwningOutput->Metadata
387 Возвращает Invalid::GetInvalidVertexMetadata()
```

<a id="sym-685543"></a>

## Metasound::Frontend::FOutputNodeOutputController::SetName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 391 · function

```
void Metasound::Frontend::FOutputNodeOutputController::SetName(const FVertexName & InName)
```

AST · строки 391–397

```
393 Если (FMetasoundFrontendVertex* Vertex = ConstCastAccessPtr<FVertexAccessPtr>(NodeVertexPtr).Get())
395   Записывает в Vertex->Name значение InName
```

<a id="sym-685544"></a>

## Metasound::Frontend::FOutputNodeOutputController::GetVertexAccessType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 399 · function

```
EMetasoundFrontendVertexAccessType Metasound::Frontend::FOutputNodeOutputController::GetVertexAccessType() const
```

AST · строки 399–402

```
401 Возвращает OwningGraphClassOutputPtr.Get()->AccessType
```

<a id="sym-685545"></a>

## Metasound::Frontend::FOutputNodeOutputController::IsConnectionUserModifiable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 404 · function

```
bool Metasound::Frontend::FOutputNodeOutputController::IsConnectionUserModifiable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 404–407

```
406 Возвращает false
```

<a id="sym-685546"></a>

## Metasound::Frontend::FOutputNodeOutputController::CanConnectTo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 409 · function

```
FConnectability Metasound::Frontend::FOutputNodeOutputController::CanConnectTo(const IInputController & InController) const
```

AST · строки 409–415

```
412 Объявляет — static const FConnectability Connectability = {FConnectability::EConnectable::No};
414 Возвращает Connectability
```

<a id="sym-685547"></a>

## Metasound::Frontend::FOutputNodeOutputController::Connect

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 417 · function

```
bool Metasound::Frontend::FOutputNodeOutputController::Connect(IInputController & InController)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 417–420

```
419 Возвращает false
```

<a id="sym-685548"></a>

## Metasound::Frontend::FOutputNodeOutputController::ConnectWithConverterNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 422 · function

```
bool Metasound::Frontend::FOutputNodeOutputController::ConnectWithConverterNode(IInputController & InController,const FConverterNodeInfo & InNodeClassName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 422–425

```
424 Возвращает false
```

<a id="sym-685549"></a>

## Metasound::Frontend::FVariableOutputController::FVariableOutputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 427 · function

```
Metasound::Frontend::FVariableOutputController::FVariableOutputController(const FInitParams & InParams)
```

AST · строки 427–430

```
428 Инициализирует — : FBaseOutputController(InParams)
429 Пустое тело функции.
```

<a id="sym-685550"></a>

## Metasound::Frontend::FVariableOutputController::IsConnectionUserModifiable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.cpp, строка 432 · function

```
bool Metasound::Frontend::FVariableOutputController::IsConnectionUserModifiable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 432–437

```
436 Возвращает false
```

<a id="sym-685551"></a>

## Metasound::Frontend::FBaseOutputController::FBaseOutputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 37 · prototype

```
Metasound::Frontend::FBaseOutputController::FBaseOutputController(const FInitParams & InParams)
```

Комментарий исходника

```
Construct the output controller base.
```

<a id="sym-685552"></a>

## Metasound::Frontend::FBaseOutputController::~FBaseOutputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 39 · prototype

```
Metasound::Frontend::FBaseOutputController::~FBaseOutputController()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-685553"></a>

## Metasound::Frontend::FBaseOutputController::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 41 · prototype

```
bool Metasound::Frontend::FBaseOutputController::IsValid() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685505)

<a id="sym-685554"></a>

## Metasound::Frontend::FBaseOutputController::GetID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 43 · prototype

```
FGuid Metasound::Frontend::FBaseOutputController::GetID() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685506)

<a id="sym-685555"></a>

## Metasound::Frontend::FBaseOutputController::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 44 · prototype

```
const FName & Metasound::Frontend::FBaseOutputController::GetDataType() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685507)

<a id="sym-685556"></a>

## Metasound::Frontend::FBaseOutputController::GetName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 45 · prototype

```
const FVertexName & Metasound::Frontend::FBaseOutputController::GetName() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685508)

<a id="sym-685557"></a>

## Metasound::Frontend::FBaseOutputController::GetVertexAccessType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 46 · prototype

```
EMetasoundFrontendVertexAccessType Metasound::Frontend::FBaseOutputController::GetVertexAccessType() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685509)

<a id="sym-685558"></a>

## Metasound::Frontend::FBaseOutputController::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 49 · prototype

```
FText Metasound::Frontend::FBaseOutputController::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685524)

<a id="sym-685559"></a>

## Metasound::Frontend::FBaseOutputController::GetTooltip

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 50 · prototype

```
const FText & Metasound::Frontend::FBaseOutputController::GetTooltip() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685525)

<a id="sym-685560"></a>

## Metasound::Frontend::FBaseOutputController::GetMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 53 · prototype

```
const FMetasoundFrontendVertexMetadata & Metasound::Frontend::FBaseOutputController::GetMetadata() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685526)

Комментарий исходника

```
Output metadata
```

<a id="sym-685561"></a>

## Metasound::Frontend::FBaseOutputController::GetOwningNodeID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 57 · prototype

```
FGuid Metasound::Frontend::FBaseOutputController::GetOwningNodeID() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685510)

Комментарий исходника

```
Return info on containing node.
```

<a id="sym-685562"></a>

## Metasound::Frontend::FBaseOutputController::GetOwningNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 58 · prototype

```
FNodeHandle Metasound::Frontend::FBaseOutputController::GetOwningNode()
```

[Разбор связанной реализации](symbols-0686.md#sym-685511)

<a id="sym-685563"></a>

## Metasound::Frontend::FBaseOutputController::GetOwningNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 59 · prototype

```
FConstNodeHandle Metasound::Frontend::FBaseOutputController::GetOwningNode() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685512)

<a id="sym-685564"></a>

## Metasound::Frontend::FBaseOutputController::SetName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 61 · function

```
void Metasound::Frontend::FBaseOutputController::SetName(const FVertexName & InName)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-685565"></a>

## Metasound::Frontend::FBaseOutputController::IsConnected

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 63 · prototype

```
bool Metasound::Frontend::FBaseOutputController::IsConnected() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685513)

<a id="sym-685566"></a>

## Metasound::Frontend::FBaseOutputController::GetConnectedInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 64 · prototype

```
TArray<FInputHandle> Metasound::Frontend::FBaseOutputController::GetConnectedInputs()
```

[Разбор связанной реализации](symbols-0686.md#sym-685514)

<a id="sym-685567"></a>

## Metasound::Frontend::FBaseOutputController::GetConstConnectedInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 65 · prototype

```
TArray<FConstInputHandle> Metasound::Frontend::FBaseOutputController::GetConstConnectedInputs() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685515)

<a id="sym-685568"></a>

## Metasound::Frontend::FBaseOutputController::Disconnect

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 66 · prototype

```
bool Metasound::Frontend::FBaseOutputController::Disconnect()
```

[Разбор связанной реализации](symbols-0686.md#sym-685516)

<a id="sym-685569"></a>

## Metasound::Frontend::FBaseOutputController::IsConnectionUserModifiable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 69 · prototype

```
bool Metasound::Frontend::FBaseOutputController::IsConnectionUserModifiable() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685517)

Комментарий исходника

```
Connection logic.
```

<a id="sym-685570"></a>

## Metasound::Frontend::FBaseOutputController::CanConnectTo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 70 · prototype

```
FConnectability Metasound::Frontend::FBaseOutputController::CanConnectTo(const IInputController & InController) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685518)

<a id="sym-685571"></a>

## Metasound::Frontend::FBaseOutputController::Connect

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 71 · prototype

```
bool Metasound::Frontend::FBaseOutputController::Connect(IInputController & InController)
```

[Разбор связанной реализации](symbols-0686.md#sym-685519)

<a id="sym-685572"></a>

## Metasound::Frontend::FBaseOutputController::ConnectWithConverterNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 72 · prototype

```
bool Metasound::Frontend::FBaseOutputController::ConnectWithConverterNode(IInputController & InController,const FConverterNodeInfo & InNodeClassName)
```

[Разбор связанной реализации](symbols-0686.md#sym-685520)

<a id="sym-685573"></a>

## Metasound::Frontend::FBaseOutputController::Disconnect

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 73 · prototype

```
bool Metasound::Frontend::FBaseOutputController::Disconnect(IInputController & InController)
```

[Разбор связанной реализации](symbols-0686.md#sym-685521)

<a id="sym-685574"></a>

## Metasound::Frontend::FBaseOutputController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 76 · prototype

```
FDocumentAccess Metasound::Frontend::FBaseOutputController::ShareAccess()
```

[Разбор связанной реализации](symbols-0686.md#sym-685527)

<a id="sym-685575"></a>

## Metasound::Frontend::FBaseOutputController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 77 · prototype

```
FConstDocumentAccess Metasound::Frontend::FBaseOutputController::ShareAccess() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685528)

<a id="sym-685576"></a>

## Metasound::Frontend::FBaseOutputController::FindEdges

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 87 · prototype

```
TArray<FMetasoundFrontendEdge> Metasound::Frontend::FBaseOutputController::FindEdges() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685522)

<a id="sym-685577"></a>

## Metasound::Frontend::FInputNodeOutputController::FInputNodeOutputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 115 · prototype

```
Metasound::Frontend::FInputNodeOutputController::FInputNodeOutputController(const FInitParams & InParams)
```

Комментарий исходника

```
Constructs the output controller.
```

<a id="sym-685578"></a>

## Metasound::Frontend::FInputNodeOutputController::~FInputNodeOutputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 117 · prototype

```
Metasound::Frontend::FInputNodeOutputController::~FInputNodeOutputController()
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-685579"></a>

## Metasound::Frontend::FInputNodeOutputController::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 119 · prototype

```
bool Metasound::Frontend::FInputNodeOutputController::IsValid() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685530)

<a id="sym-685580"></a>

## Metasound::Frontend::FInputNodeOutputController::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 122 · prototype

```
FText Metasound::Frontend::FInputNodeOutputController::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685531)

<a id="sym-685581"></a>

## Metasound::Frontend::FInputNodeOutputController::GetTooltip

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 123 · prototype

```
const FText & Metasound::Frontend::FInputNodeOutputController::GetTooltip() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685532)

<a id="sym-685582"></a>

## Metasound::Frontend::FInputNodeOutputController::GetMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 126 · prototype

```
const FMetasoundFrontendVertexMetadata & Metasound::Frontend::FInputNodeOutputController::GetMetadata() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685533)

Комментарий исходника

```
Input metadata
```

<a id="sym-685583"></a>

## Metasound::Frontend::FInputNodeOutputController::SetName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 129 · prototype

```
void Metasound::Frontend::FInputNodeOutputController::SetName(const FVertexName & InName)
```

[Разбор связанной реализации](symbols-0686.md#sym-685534)

<a id="sym-685584"></a>

## Metasound::Frontend::FInputNodeOutputController::GetVertexAccessType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 130 · prototype

```
EMetasoundFrontendVertexAccessType Metasound::Frontend::FInputNodeOutputController::GetVertexAccessType() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685535)

<a id="sym-685585"></a>

## Metasound::Frontend::FInputNodeOutputController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 133 · prototype

```
FDocumentAccess Metasound::Frontend::FInputNodeOutputController::ShareAccess()
```

[Разбор связанной реализации](symbols-0686.md#sym-685536)

<a id="sym-685586"></a>

## Metasound::Frontend::FInputNodeOutputController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 134 · prototype

```
FConstDocumentAccess Metasound::Frontend::FInputNodeOutputController::ShareAccess() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685537)

<a id="sym-685587"></a>

## Metasound::Frontend::FOutputNodeOutputController::FOutputNodeOutputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 166 · prototype

```
Metasound::Frontend::FOutputNodeOutputController::FOutputNodeOutputController(const FInitParams & InParams)
```

Комментарий исходника

```
Constructs the output controller.
```

<a id="sym-685588"></a>

## Metasound::Frontend::FOutputNodeOutputController::~FOutputNodeOutputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 168 · prototype

```
Metasound::Frontend::FOutputNodeOutputController::~FOutputNodeOutputController()
```

Явное объявление · строки 168–168

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-685589"></a>

## Metasound::Frontend::FOutputNodeOutputController::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 170 · prototype

```
bool Metasound::Frontend::FOutputNodeOutputController::IsValid() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685539)

<a id="sym-685590"></a>

## Metasound::Frontend::FOutputNodeOutputController::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 173 · prototype

```
FText Metasound::Frontend::FOutputNodeOutputController::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685540)

<a id="sym-685591"></a>

## Metasound::Frontend::FOutputNodeOutputController::GetTooltip

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 174 · prototype

```
const FText & Metasound::Frontend::FOutputNodeOutputController::GetTooltip() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685541)

<a id="sym-685592"></a>

## Metasound::Frontend::FOutputNodeOutputController::GetMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 177 · prototype

```
const FMetasoundFrontendVertexMetadata & Metasound::Frontend::FOutputNodeOutputController::GetMetadata() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685542)

Комментарий исходника

```
Output metadata
```

<a id="sym-685593"></a>

## Metasound::Frontend::FOutputNodeOutputController::SetName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 180 · prototype

```
void Metasound::Frontend::FOutputNodeOutputController::SetName(const FVertexName & InName)
```

[Разбор связанной реализации](symbols-0686.md#sym-685543)

<a id="sym-685594"></a>

## Metasound::Frontend::FOutputNodeOutputController::GetVertexAccessType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 181 · prototype

```
EMetasoundFrontendVertexAccessType Metasound::Frontend::FOutputNodeOutputController::GetVertexAccessType() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685544)

<a id="sym-685595"></a>

## Metasound::Frontend::FOutputNodeOutputController::IsConnectionUserModifiable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 183 · prototype

```
bool Metasound::Frontend::FOutputNodeOutputController::IsConnectionUserModifiable() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685545)

<a id="sym-685596"></a>

## Metasound::Frontend::FOutputNodeOutputController::CanConnectTo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 184 · prototype

```
FConnectability Metasound::Frontend::FOutputNodeOutputController::CanConnectTo(const IInputController & InController) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685546)

<a id="sym-685597"></a>

## Metasound::Frontend::FOutputNodeOutputController::Connect

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 185 · prototype

```
bool Metasound::Frontend::FOutputNodeOutputController::Connect(IInputController & InController)
```

[Разбор связанной реализации](symbols-0686.md#sym-685547)

<a id="sym-685598"></a>

## Metasound::Frontend::FOutputNodeOutputController::ConnectWithConverterNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 186 · prototype

```
bool Metasound::Frontend::FOutputNodeOutputController::ConnectWithConverterNode(IInputController & InController,const FConverterNodeInfo & InNodeClassName)
```

[Разбор связанной реализации](symbols-0686.md#sym-685548)

<a id="sym-685599"></a>

## Metasound::Frontend::FVariableOutputController::FVariableOutputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 198 · prototype

```
Metasound::Frontend::FVariableOutputController::FVariableOutputController(const FInitParams & InParams)
```

[Разбор связанной реализации](symbols-0686.md#sym-685549)

<a id="sym-685600"></a>

## Metasound::Frontend::FVariableOutputController::~FVariableOutputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 199 · prototype

```
Metasound::Frontend::FVariableOutputController::~FVariableOutputController()
```

Явное объявление · строки 199–199

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-685601"></a>

## Metasound::Frontend::FVariableOutputController::IsConnectionUserModifiable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendOutputController.h, строка 202 · prototype

```
bool Metasound::Frontend::FVariableOutputController::IsConnectionUserModifiable() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685550)

Комментарий исходника

```
Variable data type connections are not modifiable by users
```

<a id="sym-685602"></a>

## Metasound::Frontend::GetPageOrderForTargetPage

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendPages.cpp, строка 18 · function

```
TArrayView<const FGuid> Metasound::Frontend::GetPageOrderForTargetPage(const FGuid & InTargetPage,TArrayView<const FGuid> InPageOrder)
```

AST · строки 18–30

```
20 Объявляет — int32 Pos = InPageOrder.Find(InTargetPage);
21 Если (Pos == INDEX_NONE)
23   Возвращает {}
25 Иначе
28   Возвращает InPageOrder.RightChop(Pos)
```

<a id="sym-685603"></a>

## Metasound::Frontend::StripUnusedGraphPages

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendPages.cpp, строка 33 · function

```
bool Metasound::Frontend::StripUnusedGraphPages(FMetaSoundFrontendDocumentBuilder & InBuilder,TArrayView<const FGuid> InTargetPages,TArrayView<const FGuid> InPageOrder)
```

AST · строки 33–87

```
35 Объявляет — bool bModified = false;
36 Объявляет — const FMetasoundFrontendDocument& Document = InBuilder.GetConstDocumentChecked();
39 Объявляет — TArray<FGuid> PageIDsToRemove;
40 Вызывает Document.RootGraph.IterateGraphPages([&PageIDsToRemove](const FMetasoundFrontendGraph& InGraph) { PageIDsToRemove.Add(InGraph.PageID);})
42 Перебор — for (const FGuid& TargetPage : InTargetPages)
44   Объявляет — TArrayView<const FGuid> PageOrderForTarget = GetPageOrderForTargetPage(TargetPage, InPageOrder);
45   Если (const FMetasoundFrontendGraph* ResolvedGraph = FindPreferredPage(Document.RootGraph.GetConstGraphPages(), PageOrderForTarget))
49     Вызывает PageIDsToRemove.Remove(ResolvedGraph->PageID)
51   Иначе
53     Вызывает UE_LOGF(LogMetaSound, Error, "Failed to find graph to cook for target page %ls on MetaSound %ls", *TargetPage.ToString(), *InBuilder.GetDebugName())
57 Объявляет — const int32 NumInitGraphs = Document.RootGraph.GetConstGraphPages().Num();
60 Перебор — for (const FGuid& PageIDToRemove : PageIDsToRemove)
62   Объявляет — bool bDidRemove = InBuilder.RemoveGraphPage(PageIDToRemove);
63   Если (bDidRemove)
65     Вызывает UE_LOGF(LogMetaSound, Display, "%ls: Removed Graph w/PageID '%ls'", *InBuilder.GetDebugName(), *PageIDToRemove.ToString())
68     Записывает в bModified значение true
73 Объявляет — const int32 NumRemainingGraphs = Document.RootGraph.GetConstGraphPages().Num();
75 Вызывает UE_CLOGFMT(NumRemainingGraphs <= 0, LogMetaSound, Warning, "Document in MetaSound asset '{AssetPath}' had all default values " "cooked away leaving it in an invalid state. " "Graph must always have at least one implementation.", InBuilder.GetDebugName())
81 Если (NumInitGraphs > NumRemainingGraphs)
83   Вызывает UE_LOGF(LogMetaSound, Display, "Cook removed %i graph page(s) from '%ls'", NumInitGraphs - NumRemainingGraphs, *InBuilder.GetDebugName())
86 Возвращает bModified
```

<a id="sym-685604"></a>

## Metasound::Frontend::StripUnusedGraphPages::__anoncf48afc20102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendPages.cpp, строка 40 · function

```
Metasound::Frontend::StripUnusedGraphPages::__anoncf48afc20102(const FMetasoundFrontendGraph& InGraph)
```

Лямбда AST · строки 40–40

```
40 Захват лямбды — [&PageIDsToRemove]
40 Вызывает PageIDsToRemove.Add(InGraph.PageID)
```

<a id="sym-685605"></a>

## Metasound::Frontend::StripUnusedClassInputPages

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendPages.cpp, строка 89 · function

```
bool Metasound::Frontend::StripUnusedClassInputPages(FMetaSoundFrontendDocumentBuilder & InBuilder,TArrayView<const FGuid> InTargetPages,TArrayView<const FGuid> InPageOrder)
```

AST · строки 89–150

```
91 Объявляет — bool bModified = false;
92 Объявляет — const FMetasoundFrontendDocument& Document = InBuilder.GetConstDocumentChecked();
93 Перебор — for (const FMetasoundFrontendClassInput& GraphInput : Document.RootGraph.GetDefaultInterface().Inputs)
97   Объявляет — TArray<FGuid> PageIDsToRemove;
98   Вызывает Algo::Transform(GraphInput.GetDefaults(), PageIDsToRemove, [](const FMetasoundFrontendClassInputDefault& InDefault) { return InDefault.PageID; })
101   Перебор — for (const FGuid& TargetPage : InTargetPages)
103     Объявляет — TArrayView<const FGuid> PageOrderForTarget = GetPageOrderForTargetPage(TargetPage, InPageOrder);
104     Если (const FMetasoundFrontendClassInputDefault* ResolvedInput = FindPreferredPage(GraphInput.GetDefaults(), PageOrderForTarget))
108       Вызывает PageIDsToRemove.Remove(ResolvedInput->PageID)
110     Иначе
112       Вызывает UE_LOGF(LogMetaSound, Error, "Failed to find class input default to cook for target page %ls on MetaSound %ls class input %ls", *TargetPage.ToString(), *InBuilder.GetDebugName(), *GraphInput.Name.ToString())
116   Объявляет — const int32 NumInitDefaults = GraphInput.GetDefaults().Num();
119   Перебор — for (const FGuid& PageIDToRemove : PageIDsToRemove)
121     Объявляет — const bool bDidRemove = InBuilder.StripGraphInputDefault(GraphInput.Name, PageIDToRemove);
122     Если (bDidRemove)
124       Вызывает UE_LOGF(LogMetaSound, Display, "%ls: Removed Graph Input %ls w/PageID '%ls'", *InBuilder.GetDebugName(), *GraphInput.Name.ToString(), *PageIDToRemove.ToString())
128       Записывает в bModified значение true
133   Объявляет — const int32 NumRemainingDefaults = GraphInput.GetDefaults().Num();
135   Вызывает UE_CLOGFMT(NumRemainingDefaults <= 0, LogMetaSound, Warning, "Document in MetaSound asset '{AssetPath}' had all default input values " "cooked away for input {InputName} leaving it in an invalid state. " "Graph must always have at least one implementation.", InBuilder.GetDebugName(), GraphInput.Name)
142   Если (NumInitDefaults > NumRemainingDefaults)
144     Вызывает UE_LOGF(LogMetaSound, Display, "Cook removed %i input default page(s) from input %ls on '%ls'", NumInitDefaults - NumRemainingDefaults, *GraphInput.Name.ToString(), *InBuilder.GetDebugName())
149 Возвращает bModified
```

<a id="sym-685606"></a>

## Metasound::Frontend::StripUnusedClassInputPages::__anoncf48afc20202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendPages.cpp, строка 98 · function

```
Metasound::Frontend::StripUnusedClassInputPages::__anoncf48afc20202(const FMetasoundFrontendClassInputDefault& InDefault)
```

Лямбда AST · строки 98–98

```
98 Захват лямбды — []
98 Возвращает InDefault.PageID
```

<a id="sym-685607"></a>

## Metasound::Frontend::StripUnusedPages

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendPages.cpp, строка 152 · function

```
bool Metasound::Frontend::StripUnusedPages(FMetaSoundFrontendDocumentBuilder & InBuilder,TArrayView<const FGuid> InTargetPages,TArrayView<const FGuid> InPageOrder)
```

AST · строки 152–173

```
154 Операция — METASOUND_LLM_SCOPE
155 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::Frontend::StripUnusedPages)
157 Вызывает checkf(InBuilder.GetConstDocumentChecked().Metadata.Version.Number == FVersioningManager::GetMaxDocumentVersion(), TEXT("Document must be versioned prior to stripping pages. Expected %s, found %s on asset %s"), *FVersioningManager::GetMaxDocumentVersion().ToString(), *InBuilder.GetConstDocumentChecked().Metadata.Version.Number.ToString(), *InBuilder.GetDebugName())
163 Если (InTargetPages.Num() < 1)
165   Вызывает UE_LOGF(LogMetaSound, Error, "Must have at least one target page to strip unused pages in asset %ls", *InBuilder.GetDebugName())
166   Возвращает false
169 Объявляет — bool bModified = StripUnusedGraphPages(InBuilder, InTargetPages, InPageOrder);
170 Обновляет bModified операцией |= с StripUnusedClassInputPages(InBuilder, InTargetPages, InPageOrder)
172 Возвращает bModified
```

<a id="sym-685608"></a>

## Metasound::Frontend::MetasoundFrontendProxyDataCachePrivate::CreateAndCacheProxies

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendProxyDataCache.cpp, строка 26 · function

```
void Metasound::Frontend::MetasoundFrontendProxyDataCachePrivate::CreateAndCacheProxies(FProxyDataCache & InCache,const DocElementType & InDocElement,TArrayView<const FGuid> InPageOrder)
```

AST · строки 26–65

```
28 Вызывает checkf(IsInGameThread() || IsInAudioThread(), TEXT("Proxies should only be created in the game thread or audio thread"))
29 Объявляет — IDataTypeRegistry& DataRegistry = IDataTypeRegistry::Get();
30 Объявляет — TArray<UObject*> UObjectArray;
32 Объявляет — auto CreateProxies = [&InCache, &DataRegistry, &UObjectArray](const FName& InDataType, const FMetasoundFrontendLiteral& InLiteral) { EMetasoundFrontendLiteralType LiteralType = InLiteral.GetType(); if (LiteralType == EMetasoundFrontendLiteralType::UObject) { UObject* Object = nullptr; InLiteral.TryGet(Object); if (Object) { if (!InCache.Contains(Object)) { InCache.CacheProxy(Object, DataRegistry.CreateProxyFromUObject(InDataType, Object)); } } } else if (LiteralType == EMetasoundFrontendLiteralType::UObjectArray) { FName ElementDataTypeName = CreateElementTypeNameFromArrayTypeName(InDataType); UObjectArray.Reset(); InLiteral.TryGet(UObjectArray); for (UObject* Object : UObjectArray) { if (Object) { if (!InCache.Contains(Object)) { InCache.CacheProxy(Object, DataRegistry.CreateProxyFromUObject(ElementDataTypeName, Object)); } } } } };
64 Вызывает ForEachLiteral(InDocElement, CreateProxies, InPageOrder)
```

<a id="sym-685609"></a>

## Metasound::Frontend::MetasoundFrontendProxyDataCachePrivate::CreateAndCacheProxies::__anon76a779820102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendProxyDataCache.cpp, строка 33 · function

```
Metasound::Frontend::MetasoundFrontendProxyDataCachePrivate::CreateAndCacheProxies::__anon76a779820102(const FName& InDataType, const FMetasoundFrontendLiteral& InLiteral)
```

Лямбда AST · строки 33–63

```
32 Захват лямбды — [&InCache, &DataRegistry, &UObjectArray]
34 Объявляет — EMetasoundFrontendLiteralType LiteralType = InLiteral.GetType();
35 Если (LiteralType == EMetasoundFrontendLiteralType::UObject)
37   Объявляет — UObject* Object = nullptr;
38   Вызывает InLiteral.TryGet(Object)
39   Если (Object)
41     Если (!InCache.Contains(Object))
43       Вызывает InCache.CacheProxy(Object, DataRegistry.CreateProxyFromUObject(InDataType, Object))
47 Иначе
47   Если (LiteralType == EMetasoundFrontendLiteralType::UObjectArray)
49     Объявляет — FName ElementDataTypeName = CreateElementTypeNameFromArrayTypeName(InDataType);
50     Вызывает UObjectArray.Reset()
51     Вызывает InLiteral.TryGet(UObjectArray)
52     Перебор — for (UObject* Object : UObjectArray)
54       Если (Object)
56         Если (!InCache.Contains(Object))
58           Вызывает InCache.CacheProxy(Object, DataRegistry.CreateProxyFromUObject(ElementDataTypeName, Object))
```

<a id="sym-685610"></a>

## Metasound::Frontend::FProxyDataCache::CreateAndCacheProxies

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendProxyDataCache.cpp, строка 68 · function

```
void Metasound::Frontend::FProxyDataCache::CreateAndCacheProxies(const FMetasoundFrontendDocument & InDocument,TArrayView<const FGuid> InPageOrder)
```

AST с фрагментами · строки 68–72

```
70 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::FProxyDataCache::CreateAndCacheProxies_Document)
71 Вызывает MetasoundFrontendProxyDataCachePrivate::CreateAndCacheProxies(*this, InDocument, InPageOrder)
```

<a id="sym-685611"></a>

## Metasound::Frontend::FProxyDataCache::CreateAndCacheProxies

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendProxyDataCache.cpp, строка 74 · function

```
void Metasound::Frontend::FProxyDataCache::CreateAndCacheProxies(const FMetasoundFrontendGraphClass & InGraphClass,TArrayView<const FGuid> InPageOrder)
```

AST с фрагментами · строки 74–78

```
76 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::FProxyDataCache::CreateAndCacheProxies_GraphClass)
77 Вызывает MetasoundFrontendProxyDataCachePrivate::CreateAndCacheProxies(*this, InGraphClass, InPageOrder)
```

<a id="sym-685612"></a>

## Metasound::Frontend::FProxyDataCache::CreateAndCacheProxies

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendProxyDataCache.cpp, строка 80 · function

```
void Metasound::Frontend::FProxyDataCache::CreateAndCacheProxies(const FMetasoundFrontendClass & InClass,TArrayView<const FGuid> InPageOrder)
```

AST с фрагментами · строки 80–84

```
82 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::FProxyDataCache::CreateAndCacheProxies_Class)
83 Вызывает MetasoundFrontendProxyDataCachePrivate::CreateAndCacheProxies(*this, InClass, InPageOrder)
```

<a id="sym-685613"></a>

## Metasound::Frontend::FProxyDataCache::Contains

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendProxyDataCache.cpp, строка 86 · function

```
bool Metasound::Frontend::FProxyDataCache::Contains(const UObject * InUObject) const
```

Возвращает результат ProxyCache.Contains с аргументами InUObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает ProxyCache.Contains(InUObject)
```

<a id="sym-685614"></a>

## Metasound::Frontend::FProxyDataCache::CacheProxy

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendProxyDataCache.cpp, строка 91 · function

```
void Metasound::Frontend::FProxyDataCache::CacheProxy(const UObject * InUObject,TSharedPtr<Audio::IProxyData> InProxy)
```

AST · строки 91–94

```
93 Вызывает ProxyCache.Add(InUObject, MoveTemp(InProxy))
```

<a id="sym-685615"></a>

## Metasound::Frontend::FProxyDataCache::FindProxy

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendProxyDataCache.cpp, строка 96 · function

```
const TSharedPtr<Audio::IProxyData> * Metasound::Frontend::FProxyDataCache::FindProxy(const UObject * InObject) const
```

Возвращает результат ProxyCache.Find с аргументами InObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает ProxyCache.Find(InObject)
```

<a id="sym-685616"></a>

## Metasound::Frontend::FProxyDataCache::CreateAndCacheProxies

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendProxyDataCache.h, строка 35 · prototype

```
void Metasound::Frontend::FProxyDataCache::CreateAndCacheProxies(const FMetasoundFrontendDocument & InDocument,TArrayView<const FGuid> InPageOrder)
```

[Разбор связанной реализации](symbols-0686.md#sym-685610)

Комментарий исходника

```
Create and cache all proxies found in a document.
```

<a id="sym-685617"></a>

## Metasound::Frontend::FProxyDataCache::CreateAndCacheProxies

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendProxyDataCache.h, строка 38 · prototype

```
void Metasound::Frontend::FProxyDataCache::CreateAndCacheProxies(const FMetasoundFrontendGraphClass & InGraphClass,TArrayView<const FGuid> InPageOrder)
```

[Разбор связанной реализации](symbols-0686.md#sym-685611)

Комментарий исходника

```
Create and cache all proxies found in a graph class.
```

<a id="sym-685618"></a>

## Metasound::Frontend::FProxyDataCache::CreateAndCacheProxies

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendProxyDataCache.h, строка 41 · prototype

```
void Metasound::Frontend::FProxyDataCache::CreateAndCacheProxies(const FMetasoundFrontendClass & InClass,TArrayView<const FGuid> InPageOrder)
```

[Разбор связанной реализации](symbols-0686.md#sym-685612)

Комментарий исходника

```
Create and cache all proxies found in a frontend class class.
```

<a id="sym-685619"></a>

## Metasound::Frontend::FProxyDataCache::CacheProxy

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendProxyDataCache.h, строка 49 · prototype

```
void Metasound::Frontend::FProxyDataCache::CacheProxy(const UObject * InUObject,TSharedPtr<Audio::IProxyData> InProxy)
```

[Разбор связанной реализации](symbols-0686.md#sym-685614)

Комментарий исходника

```
Cache a specific object associated with a UObject pointer.

No methods or data are accessed from the UObject pointer passed 
into this method. This method is safe even if the underlying UObject 
is invalid or garbage collected before or during this call.
```

<a id="sym-685620"></a>

## Metasound::Frontend::FProxyDataCache::Contains

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendProxyDataCache.h, строка 58 · prototype

```
bool Metasound::Frontend::FProxyDataCache::Contains(const UObject * InUObject) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685613)

Комментарий исходника

```
Returns true if there is a proxy stored which is associated with
the UObject address. 

No methods or data are accessed from the UObject pointer passed 
into this method. This method is safe even if the underlying UObject 
is invalid or garbage collected before or during this call.
```

<a id="sym-685621"></a>

## Metasound::Frontend::FProxyDataCache::FindProxy

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendProxyDataCache.h, строка 68 · prototype

```
const TSharedPtr<Audio::IProxyData> * Metasound::Frontend::FProxyDataCache::FindProxy(const UObject * InObject) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685615)

Комментарий исходника

```
Returns a pointer to an existing proxy if one has been cached. 
Returns nullptr if none exist.

No methods or data are accessed from the UObject pointer passed 
into this method. This method is safe even if the underlying UObject 
is invalid or garbage collected before or during this call.
```

<a id="sym-685622"></a>

## Metasound::Frontend::ClassTagsPrivate::DeserializeTagFromJson

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 41 · function

```
bool Metasound::Frontend::ClassTagsPrivate::DeserializeTagFromJson(const FAssetData & InAssetData,FName TagName,TStructType & OutStruct)
```

AST · строки 41–50

```
43 Объявляет — FString TagString;
44 Объявляет — const bool bTagDataFound = InAssetData.GetTagValue(TagName, TagString);
45 Если (bTagDataFound)
47   Возвращает FJsonObjectConverter::JsonObjectStringToUStruct(TagString, &OutStruct)
49 Возвращает false
```

<a id="sym-685623"></a>

## FMetaSoundClassSearchInfo::FMetaSoundClassSearchInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 55 · function

```
FMetaSoundClassSearchInfo::FMetaSoundClassSearchInfo(const FMetasoundFrontendClassMetadata & InClassMetadata)
```

Границы Ctags · строки 55–63

```
62 Пустое тело функции.
```

<a id="sym-685624"></a>

## FMetaSoundClassInterfaceInfo::FMetaSoundClassInterfaceInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 65 · function

```
FMetaSoundClassInterfaceInfo::FMetaSoundClassInterfaceInfo(const IMetaSoundDocumentInterface & InDocInterface)
```

AST · строки 65–94

```
67 Ветка препроцессора — #if WITH_EDITORONLY_DATA
68   Объявляет — using namespace Metasound::Frontend;
70   Если (!IsRunningCookCommandlet())
72     Объявляет — const FMetasoundFrontendDocument& Document = InDocInterface.GetConstDocument();
73     Записывает в SearchInfo значение FMetaSoundClassSearchInfo(Document.RootGraph.Metadata)
75     Вызывает Algo::Copy(Document.Interfaces, InheritedInterfaces)
78     Объявляет — auto CopyVertexInfo = [](const FMetasoundFrontendClassVertex& Vertex) { return FMetaSoundClassVertexInfo { .Name = Vertex.Name, .TypeName = Vertex.TypeName, .AccessType = Vertex.AccessType }; };
88     Объявляет — const FMetasoundFrontendClassInterface& ClassInterface = Document.RootGraph.GetDefaultInterface();
89     Вызывает Algo::Transform(ClassInterface.Inputs, Inputs, CopyVertexInfo)
90     Вызывает Algo::Transform(ClassInterface.Outputs, Outputs, CopyVertexInfo)
```

<a id="sym-685625"></a>

## FMetaSoundClassInterfaceInfo::FMetaSoundClassInterfaceInfo::__anon3db4ec080102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 79 · function

```
FMetaSoundClassInterfaceInfo::FMetaSoundClassInterfaceInfo::__anon3db4ec080102(const FMetasoundFrontendClassVertex& Vertex)
```

Лямбда AST · строки 79–86

```
78 Захват лямбды — []
80 Возвращает FMetaSoundClassVertexInfo { .Name = Vertex.Name, .TypeName = Vertex.TypeName, .AccessType = Vertex.AccessType }
```

<a id="sym-685626"></a>

## FMetaSoundClassInterfaceInfo::FMetaSoundClassInterfaceInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 96 · function

```
FMetaSoundClassInterfaceInfo::FMetaSoundClassInterfaceInfo(const FMetasoundFrontendClass & InClass)
```

AST · строки 96–121

```
98 Ветка препроцессора — #if WITH_EDITORONLY_DATA
99   Объявляет — using namespace Metasound::Frontend;
101   Если (!IsRunningCookCommandlet())
103     Записывает в SearchInfo значение FMetaSoundClassSearchInfo(InClass.Metadata)
106     Объявляет — auto CopyVertexInfo = [](const FMetasoundFrontendClassVertex& Vertex) { return FMetaSoundClassVertexInfo { .Name = Vertex.Name, .TypeName = Vertex.TypeName, .AccessType = Vertex.AccessType }; };
116     Вызывает Algo::Transform(InClass.GetDefaultInterface().Inputs, Inputs, CopyVertexInfo)
117     Вызывает Algo::Transform(InClass.GetDefaultInterface().Outputs, Outputs, CopyVertexInfo)
```

<a id="sym-685627"></a>

## FMetaSoundClassInterfaceInfo::FMetaSoundClassInterfaceInfo::__anon3db4ec080202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 107 · function

```
FMetaSoundClassInterfaceInfo::FMetaSoundClassInterfaceInfo::__anon3db4ec080202(const FMetasoundFrontendClassVertex& Vertex)
```

Лямбда AST · строки 107–114

```
106 Захват лямбды — []
108 Возвращает FMetaSoundClassVertexInfo { .Name = Vertex.Name, .TypeName = Vertex.TypeName, .AccessType = Vertex.AccessType }
```

<a id="sym-685628"></a>

## FMetaSoundClassInterfaceInfo::FMetaSoundClassInterfaceInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 123 · function

```
FMetaSoundClassInterfaceInfo::FMetaSoundClassInterfaceInfo(const FAssetData & InAssetData,bool & bOutIsValid)
```

AST · строки 123–156

```
125 Записывает в bOutIsValid значение true
127 Ветка препроцессора — #if WITH_EDITORONLY_DATA
128   Объявляет — using namespace Metasound::Frontend;
130   Если (!IsRunningCookCommandlet())
133     Объявляет — FMetaSoundAssetTagClassCollections TagCollections;
134     Объявляет — const bool bTagFound = ClassTagsPrivate::DeserializeTagFromJson(InAssetData, ClassTagsPrivate::ClassCollections, TagCollections);
135     Если (bTagFound)
137       Записывает в DefinedInterfaces значение MoveTemp(TagCollections.DefinedInterfaces)
138       Записывает в InheritedInterfaces значение MoveTemp(TagCollections.InheritedInterfaces)
140     Иначе
142       Записывает в bOutIsValid значение false
146     Обновляет bOutIsValid операцией &= с ClassTagsPrivate::DeserializeTagFromJson(InAssetData, ClassTagsPrivate::SearchInfo, SearchInfo)
148     Объявляет — FMetaSoundClassVertexCollectionInfo VertexCollection;
149     Обновляет bOutIsValid операцией &= с ClassTagsPrivate::DeserializeTagFromJson(InAssetData, ClassTagsPrivate::Inputs, VertexCollection)
150     Записывает в Inputs значение MoveTemp(VertexCollection.ClassVertexInfo)
151     Вызывает VertexCollection.ClassVertexInfo.Reset()
152     Обновляет bOutIsValid операцией &= с ClassTagsPrivate::DeserializeTagFromJson(InAssetData, ClassTagsPrivate::Outputs, VertexCollection)
153     Записывает в Outputs значение MoveTemp(VertexCollection.ClassVertexInfo)
```

<a id="sym-685629"></a>

## FMetaSoundClassInterfaceInfo::ExportToContext

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 158 · function

```
void FMetaSoundClassInterfaceInfo::ExportToContext(FAssetRegistryTagsContext & OutContext) const
```

AST · строки 158–184

```
160 Ветка препроцессора — #if WITH_EDITORONLY_DATA
161   Объявляет — using namespace Metasound::Frontend;
162   Операция — using FAssetRegistryTag = UObject::FAssetRegistryTag;
164   Если (!OutContext.IsCooking())
166     Объявляет — auto SerializeTagToJson = []<typename TStructType>(const TStructType& InStruct) { FString JsonString; FJsonObjectConverter::UStructToJsonObjectString(InStruct, JsonString); return JsonString; };
173     Объявляет — const FMetaSoundAssetTagClassCollections TagCollections { .DefinedInterfaces = DefinedInterfaces, .InheritedInterfaces = InheritedInterfaces };
174     Вызывает OutContext.AddTag(FAssetRegistryTag(ClassTagsPrivate::ClassCollections, SerializeTagToJson(TagCollections), FAssetRegistryTag::TT_Hidden))
175     Вызывает OutContext.AddTag(FAssetRegistryTag(ClassTagsPrivate::SearchInfo, SerializeTagToJson(SearchInfo), FAssetRegistryTag::TT_Hidden))
177     Объявляет — FMetaSoundClassVertexCollectionInfo VertexCollection { Inputs };
178     Вызывает OutContext.AddTag(FAssetRegistryTag(ClassTagsPrivate::Inputs, SerializeTagToJson(VertexCollection), FAssetRegistryTag::TT_Hidden))
180     Записывает в VertexCollection.ClassVertexInfo значение Outputs
181     Вызывает OutContext.AddTag(FAssetRegistryTag(ClassTagsPrivate::Outputs, SerializeTagToJson(VertexCollection), FAssetRegistryTag::TT_Hidden))
```

<a id="sym-685630"></a>

## Metasound::Frontend::FMetaSoundClassInfo::FMetaSoundClassInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 191 · function

```
Metasound::Frontend::FMetaSoundClassInfo::FMetaSoundClassInfo(EMetasoundFrontendClassType InClassType)
```

AST · строки 191–195

```
192 Инициализирует — : ClassType(InClassType) , bIsValid(0)
194 Пустое тело функции.
```

<a id="sym-685631"></a>

## Metasound::Frontend::FMetaSoundClassInfo::FMetaSoundClassInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 197 · function

```
Metasound::Frontend::FMetaSoundClassInfo::FMetaSoundClassInfo(const FAssetData & InAssetData)
```

AST · строки 197–235

```
198 Инициализирует — : ClassType(EMetasoundFrontendClassType::External) , bIsValid(0)
201 Объявляет — bool bSuccess = true;
203 Ветка препроцессора — #if WITH_EDITORONLY_DATA
204   Записывает в InterfaceInfo значение FMetaSoundClassInterfaceInfo(InAssetData, bSuccess)
208 Объявляет — int32 AccessFlagsValue = 0;
209 Объявляет — bool bFoundFlags = InAssetData.GetTagValue(ClassTagsPrivate::AccessFlags, AccessFlagsValue);
211 Ветка препроцессора — #if WITH_EDITORONLY_DATA
212   Если (!bFoundFlags)
214     Записывает в bFoundFlags значение InAssetData.GetTagValue(ClassTagsPrivate::AssetFlags_Deprecated, AccessFlagsValue)
218 Если (bFoundFlags)
220   Записывает в AccessFlags значение static_cast<EMetasoundFrontendClassAccessFlags>((uint16)(AccessFlagsValue))
222 Иначе
228   Записывает в AccessFlags значение EMetasoundFrontendClassAccessFlags::Referenceable
230 Обновляет bSuccess операцией &= с bFoundFlags
233 Обновляет bSuccess операцией &= с TryGetClassVersion(InAssetData, Version)
234 Записывает в bIsValid значение (uint8)(bSuccess)
```

<a id="sym-685632"></a>

## Metasound::Frontend::FMetaSoundClassInfo::FMetaSoundClassInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 237 · function

```
Metasound::Frontend::FMetaSoundClassInfo::FMetaSoundClassInfo(const FMetasoundFrontendClass & InClass)
```

AST · строки 237–248

```
238 Инициализирует — : ClassName(InClass.Metadata.GetClassName()) , ClassType(InClass.Metadata.GetType()) , Version(InClass.Metadata.GetVersion()) , bIsValid(InClass.Metadata.GetType() != EMetasoundFrontendClassType::Invalid)
243 Ветка препроцессора — #if WITH_EDITORONLY_DATA
244   Записывает в InterfaceInfo значение FMetaSoundClassInterfaceInfo(InClass)
247 Записывает в AccessFlags значение InClass.Metadata.GetAccessFlags()
```

<a id="sym-685633"></a>

## Metasound::Frontend::FMetaSoundClassInfo::ExportToContext

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 250 · function

```
void Metasound::Frontend::FMetaSoundClassInfo::ExportToContext(FAssetRegistryTagsContext & OutContext) const
```

AST · строки 250–263

```
252 Операция — using FAssetRegistryTag = UObject::FAssetRegistryTag;
254 Вызывает OutContext.AddTag(FAssetRegistryTag(ClassTagsPrivate::ClassVersion, Version.ToString(), FAssetRegistryTag::TT_Alphabetical))
255 Вызывает OutContext.AddTag(FAssetRegistryTag(ClassTagsPrivate::AccessFlags, FString::Printf(TEXT("%i"), (int32)(AccessFlags)), FAssetRegistryTag::TT_Hidden))
257 Ветка препроцессора — #if WITH_EDITORONLY_DATA
258   Если (!OutContext.IsCooking())
260     Вызывает InterfaceInfo.ExportToContext(OutContext)
```

<a id="sym-685634"></a>

## Metasound::Frontend::FMetaSoundClassInfo::InitFromDocument

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 265 · function

```
void Metasound::Frontend::FMetaSoundClassInfo::InitFromDocument(const IMetaSoundDocumentInterface & InDocInterface)
```

AST · строки 265–283

```
267 Объявляет — const FMetasoundFrontendDocument& Document = InDocInterface.GetConstDocument();
268 Объявляет — const FMetasoundFrontendClassMetadata& ClassMetadata = Document.RootGraph.Metadata;
270 Записывает в AccessFlags значение Document.RootGraph.Metadata.GetAccessFlags()
271 Записывает в ClassName значение Document.RootGraph.Metadata.GetClassName()
272 Записывает в ClassType значение EMetasoundFrontendClassType::External
273 Записывает в Version значение ClassMetadata.GetVersion()
275 Ветка препроцессора — #if WITH_EDITORONLY_DATA
276   Если (!IsRunningCookCommandlet())
278     Записывает в InterfaceInfo значение FMetaSoundClassInterfaceInfo(InDocInterface)
282 Записывает в bIsValid значение 1
```

<a id="sym-685635"></a>

## Metasound::Frontend::FMetaSoundClassInfo::TryGetClassVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 285 · function

```
bool Metasound::Frontend::FMetaSoundClassInfo::TryGetClassVersion(const FAssetData & InAssetData,FMetasoundFrontendVersionNumber & OutVersion)
```

AST · строки 285–308

```
287 Если (InAssetData.IsAssetLoaded())
289   Если (const UObject* Object = InAssetData.GetAsset())
291     Объявляет — TScriptInterface<const IMetaSoundDocumentInterface> DocInterface(Object);
292     Если (DocInterface.GetObject())
294       Записывает в OutVersion значение DocInterface->GetConstDocument().Metadata.Version.Number
295       Возвращает true
300 Объявляет — bool bSuccess = true;
302 Объявляет — FString ClassVersionStr;
303 Обновляет bSuccess операцией &= с InAssetData.GetTagValue(ClassTagsPrivate::ClassVersion, ClassVersionStr)
304 Обновляет bSuccess операцией &= с FMetasoundFrontendVersionNumber::Parse(ClassVersionStr, OutVersion)
307 Возвращает bSuccess
```

<a id="sym-685636"></a>

## Metasound::Frontend::FMetaSoundClassInfo::InheritsInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 311 · function

```
bool Metasound::Frontend::FMetaSoundClassInfo::InheritsInterface(FName InterfaceName,const FMetasoundFrontendVersionNumber & VersionNumber) const
```

AST · строки 311–327

```
313 Если (bIsValid==false)
315   Возвращает false
318 Если (!VersionNumber.IsValid())
321   Возвращает InterfaceInfo.InheritedInterfaces.ContainsByPredicate([InterfaceName](const FMetasoundFrontendVersion& VersionInfo) { return VersionInfo.Name == InterfaceName; })
325 Объявляет — const FMetasoundFrontendVersion OfInterest = {InterfaceName, VersionNumber };
326 Возвращает InterfaceInfo.InheritedInterfaces.Contains(OfInterest)
```

<a id="sym-685637"></a>

## Metasound::Frontend::FMetaSoundClassInfo::InheritsInterface::__anon3db4ec080302

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 321 · function

```
Metasound::Frontend::FMetaSoundClassInfo::InheritsInterface::__anon3db4ec080302(const FMetasoundFrontendVersion& VersionInfo)
```

Лямбда AST · строки 321–321

```
321 Захват лямбды — [InterfaceName]
321 Возвращает VersionInfo.Name == InterfaceName
```

<a id="sym-685638"></a>

## Metasound::FrontendQueryPrivate::CompactSelection

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 333 · function

```
void Metasound::FrontendQueryPrivate::CompactSelection(FFrontendQuerySelection & InSelection)
```

Передаёт управление InSelection.Shrink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 333–336

```
335 Вызывает InSelection.Shrink()
```

<a id="sym-685639"></a>

## Metasound::FrontendQueryPrivate::Difference

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 339 · function

```
FFrontendQueryPartition Metasound::FrontendQueryPrivate::Difference(FFrontendQueryPartition & InLHS,FFrontendQueryPartition & InRHS)
```

AST · строки 339–380

```
341 Операция — static_assert(TIsContiguousContainer<FFrontendQueryPartition>::Value, "Partitions must be a contiguous container for Difference algorithm to no access invalid memory");
343 Если ((InLHS.Num() == 0) || (InRHS.Num() == 0))
345   Возвращает InLHS
348 Объявляет — auto IsIDLessThan = [](const FFrontendQueryEntry& InLHS, const FFrontendQueryEntry& InRHS) { return InLHS.ID < InRHS.ID; };
349 Объявляет — auto IsIDEqual = [](const FFrontendQueryEntry& InLHS, const FFrontendQueryEntry& InRHS) { return InLHS.ID == InRHS.ID; };
351 Вызывает InLHS.Sort(IsIDLessThan)
352 Вызывает InRHS.Sort(IsIDLessThan)
354 Объявляет — FFrontendQueryPartition Result;
355 Объявляет — const FFrontendQueryEntry* LHSPtr = InLHS.GetData();
356 Объявляет — const FFrontendQueryEntry* LHSPtrEnd = LHSPtr + InLHS.Num();
357 Объявляет — const FFrontendQueryEntry* RHSPtr = InRHS.GetData();
358 Объявляет — const FFrontendQueryEntry* RHSPtrEnd = RHSPtr + InRHS.Num();
360 Цикл с условием — while (LHSPtr != LHSPtrEnd)
362   Если ((RHSPtr == RHSPtrEnd) || IsIDLessThan(*LHSPtr, *RHSPtr))
364     Вызывает Result.Add(*LHSPtr)
365     Операция — LHSPtr++
367   Иначе
367     Если (IsIDLessThan(*RHSPtr, *LHSPtr))
369       Операция — RHSPtr++
371     Иначе
374       Операция — LHSPtr++
375       Операция — RHSPtr++
379 Возвращает Result
```

<a id="sym-685640"></a>

## Metasound::FrontendQueryPrivate::Difference::__anon3db4ec080402

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 348 · function

```
Metasound::FrontendQueryPrivate::Difference::__anon3db4ec080402(const FFrontendQueryEntry& InLHS, const FFrontendQueryEntry& InRHS)
```

Лямбда AST · строки 348–348

```
348 Захват лямбды — []
348 Возвращает InLHS.ID < InRHS.ID
```

<a id="sym-685641"></a>

## Metasound::FrontendQueryPrivate::Difference::__anon3db4ec080502

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 349 · function

```
Metasound::FrontendQueryPrivate::Difference::__anon3db4ec080502(const FFrontendQueryEntry& InLHS, const FFrontendQueryEntry& InRHS)
```

Лямбда AST · строки 349–349

```
349 Захват лямбды — []
349 Возвращает InLHS.ID == InRHS.ID
```

<a id="sym-685642"></a>

## Metasound::FrontendQueryPrivate::FStreamFunctionFrontendQueryStep::FStreamFunctionFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 387 · function

```
Metasound::FrontendQueryPrivate::FStreamFunctionFrontendQueryStep::FStreamFunctionFrontendQueryStep(FStreamFunction && InFunc)
```

AST · строки 387–390

```
388 Инициализирует — : Func(MoveTemp(InFunc))
389 Пустое тело функции.
```

<a id="sym-685643"></a>

## Metasound::FrontendQueryPrivate::FStreamFunctionFrontendQueryStep::Stream

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 392 · function

```
void Metasound::FrontendQueryPrivate::FStreamFunctionFrontendQueryStep::Stream(TArray<FFrontendQueryValue> & OutValues)
```

Передаёт управление Func с аргументами OutValues. Сам вызов записан как отдельная инструкция.

AST · строки 392–395

```
394 Вызывает Func(OutValues)
```

<a id="sym-685644"></a>

## Metasound::FrontendQueryPrivate::FTransformFunctionFrontendQueryStep::FTransformFunctionFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 407 · function

```
Metasound::FrontendQueryPrivate::FTransformFunctionFrontendQueryStep::FTransformFunctionFrontendQueryStep(FTransformFunction InFunc)
```

AST · строки 407–410

```
408 Инициализирует — : Func(InFunc)
409 Пустое тело функции.
```

<a id="sym-685645"></a>

## Metasound::FrontendQueryPrivate::FTransformFunctionFrontendQueryStep::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 412 · function

```
void Metasound::FrontendQueryPrivate::FTransformFunctionFrontendQueryStep::Transform(FFrontendQueryEntry::FValue & InValue) const
```

Передаёт управление Func с аргументами InValue. Сам вызов записан как отдельная инструкция.

AST · строки 412–415

```
414 Вызывает Func(InValue)
```

<a id="sym-685646"></a>

## Metasound::FrontendQueryPrivate::FMapFunctionFrontendQueryStep::FMapFunctionFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 425 · function

```
Metasound::FrontendQueryPrivate::FMapFunctionFrontendQueryStep::FMapFunctionFrontendQueryStep(FMapFunction InFunc)
```

AST · строки 425–428

```
426 Инициализирует — : Func(InFunc)
427 Пустое тело функции.
```

<a id="sym-685647"></a>

## Metasound::FrontendQueryPrivate::FMapFunctionFrontendQueryStep::Map

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 430 · function

```
FFrontendQueryKey Metasound::FrontendQueryPrivate::FMapFunctionFrontendQueryStep::Map(const FFrontendQueryEntry & InEntry) const
```

Возвращает результат Func с аргументами InEntry. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–433

```
432 Возвращает Func(InEntry)
```

<a id="sym-685648"></a>

## Metasound::FrontendQueryPrivate::FMultiMapFunctionFrontendQueryStep::FMultiMapFunctionFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 443 · function

```
Metasound::FrontendQueryPrivate::FMultiMapFunctionFrontendQueryStep::FMultiMapFunctionFrontendQueryStep(FMultiMapFunction InFunc)
```

AST · строки 443–446

```
444 Инициализирует — : Func(InFunc)
445 Пустое тело функции.
```

<a id="sym-685649"></a>

## Metasound::FrontendQueryPrivate::FMultiMapFunctionFrontendQueryStep::Map

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 448 · function

```
TArray<FFrontendQueryKey> Metasound::FrontendQueryPrivate::FMultiMapFunctionFrontendQueryStep::Map(const FFrontendQueryEntry & InEntry) const
```

Возвращает результат Func с аргументами InEntry. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–451

```
450 Возвращает Func(InEntry)
```

<a id="sym-685650"></a>

## Metasound::FrontendQueryPrivate::FReduceFunctionFrontendQueryStep::FReduceFunctionFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 461 · function

```
Metasound::FrontendQueryPrivate::FReduceFunctionFrontendQueryStep::FReduceFunctionFrontendQueryStep(FReduceFunction InFunc)
```

AST · строки 461–464

```
462 Инициализирует — : Func(InFunc)
463 Пустое тело функции.
```

<a id="sym-685651"></a>

## Metasound::FrontendQueryPrivate::FReduceFunctionFrontendQueryStep::Reduce

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 465 · function

```
void Metasound::FrontendQueryPrivate::FReduceFunctionFrontendQueryStep::Reduce(const FFrontendQueryKey & InKey,FFrontendQueryPartition & InOutEntries) const
```

Возвращает результат Func с аргументами InKey, InOutEntries. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 465–468

```
467 Возвращает Func(InKey, InOutEntries)
```

<a id="sym-685652"></a>

## Metasound::FrontendQueryPrivate::FFilterFunctionFrontendQueryStep::FFilterFunctionFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 478 · function

```
Metasound::FrontendQueryPrivate::FFilterFunctionFrontendQueryStep::FFilterFunctionFrontendQueryStep(FFilterFunction InFunc)
```

AST · строки 478–481

```
479 Инициализирует — : Func(InFunc)
480 Пустое тело функции.
```

<a id="sym-685653"></a>

## Metasound::FrontendQueryPrivate::FFilterFunctionFrontendQueryStep::Filter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 483 · function

```
bool Metasound::FrontendQueryPrivate::FFilterFunctionFrontendQueryStep::Filter(const FFrontendQueryEntry & InEntry) const
```

Возвращает результат Func с аргументами InEntry. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 483–486

```
485 Возвращает Func(InEntry)
```

<a id="sym-685654"></a>

## Metasound::FrontendQueryPrivate::FScoreFunctionFrontendQueryStep::FScoreFunctionFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 496 · function

```
Metasound::FrontendQueryPrivate::FScoreFunctionFrontendQueryStep::FScoreFunctionFrontendQueryStep(FScoreFunction InFunc)
```

AST · строки 496–499

```
497 Инициализирует — : Func(InFunc)
498 Пустое тело функции.
```

<a id="sym-685655"></a>

## Metasound::FrontendQueryPrivate::FScoreFunctionFrontendQueryStep::Score

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 501 · function

```
float Metasound::FrontendQueryPrivate::FScoreFunctionFrontendQueryStep::Score(const FFrontendQueryEntry & InEntry) const
```

Возвращает результат Func с аргументами InEntry. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 501–504

```
503 Возвращает Func(InEntry)
```

<a id="sym-685656"></a>

## Metasound::FrontendQueryPrivate::FSortFunctionFrontendQueryStep::FSortFunctionFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 514 · function

```
Metasound::FrontendQueryPrivate::FSortFunctionFrontendQueryStep::FSortFunctionFrontendQueryStep(FSortFunction InFunc)
```

AST · строки 514–517

```
515 Инициализирует — : Func(InFunc)
516 Пустое тело функции.
```

<a id="sym-685657"></a>

## Metasound::FrontendQueryPrivate::FSortFunctionFrontendQueryStep::Sort

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 519 · function

```
bool Metasound::FrontendQueryPrivate::FSortFunctionFrontendQueryStep::Sort(const FFrontendQueryEntry & InEntryLHS,const FFrontendQueryEntry & InEntryRHS) const
```

Возвращает результат Func с аргументами InEntryLHS, InEntryRHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 519–522

```
521 Возвращает Func(InEntryLHS, InEntryRHS)
```

<a id="sym-685658"></a>

## Metasound::FrontendQueryPrivate::FLimitFunctionFrontendQueryStep::FLimitFunctionFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 532 · function

```
Metasound::FrontendQueryPrivate::FLimitFunctionFrontendQueryStep::FLimitFunctionFrontendQueryStep(FLimitFunction InFunc)
```

AST · строки 532–535

```
533 Инициализирует — : Func(InFunc)
534 Пустое тело функции.
```

<a id="sym-685659"></a>

## Metasound::FrontendQueryPrivate::FLimitFunctionFrontendQueryStep::Limit

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 537 · function

```
int32 Metasound::FrontendQueryPrivate::FLimitFunctionFrontendQueryStep::Limit() const
```

Возвращает результат Func без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 537–540

```
539 Возвращает Func()
```

<a id="sym-685660"></a>

## Metasound::FrontendQueryPrivate::TStepExecuterBase::TStepExecuterBase

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 551 · function

```
Metasound::FrontendQueryPrivate::TStepExecuterBase::TStepExecuterBase(TUniquePtr<StepType> && InStep)
```

AST · строки 551–554

```
552 Инициализирует — : Step(MoveTemp(InStep))
553 Пустое тело функции.
```

<a id="sym-685661"></a>

## Metasound::FrontendQueryPrivate::TStepExecuterBase::Merge

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 556 · function

```
void Metasound::FrontendQueryPrivate::TStepExecuterBase::Merge(FIncremental & InOutIncremental,FFrontendQuerySelection & InOutSelection) const
```

AST · строки 556–560

```
558 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(MetaSound::BaseQueryStep::Merge)
559 Вызывает MergePartitionCompositionIndependent(InOutIncremental, InOutSelection)
```

<a id="sym-685662"></a>

## Metasound::FrontendQueryPrivate::TStepExecuterBase::IsDependentOnPartitionComposition

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 562 · function

```
bool Metasound::FrontendQueryPrivate::TStepExecuterBase::IsDependentOnPartitionComposition() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 562–562

```
562 Возвращает false
```

<a id="sym-685663"></a>

## Metasound::FrontendQueryPrivate::TStepExecuterBase::CanProcessRemovals

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 563 · function

```
bool Metasound::FrontendQueryPrivate::TStepExecuterBase::CanProcessRemovals() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 563–563

```
563 Возвращает true
```

<a id="sym-685664"></a>

## Metasound::FrontendQueryPrivate::TStepExecuterBase::CanProduceEntries

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 564 · function

```
bool Metasound::FrontendQueryPrivate::TStepExecuterBase::CanProduceEntries() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 564–564

```
564 Возвращает false
```

<a id="sym-685665"></a>

## Metasound::FrontendQueryPrivate::TStepExecuterBase::MergePartitionCompositionIndependent

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 568 · function

```
void Metasound::FrontendQueryPrivate::TStepExecuterBase::MergePartitionCompositionIndependent(FIncremental & InOutIncremental,FFrontendQuerySelection & InOutSelection) const
```

AST · строки 568–573

```
570 Вызывает checkf(!IsDependentOnPartitionComposition(), TEXT("Incorrect merge function called on step which is dependent upon merge composition"))
571 Вызывает Remove(InOutIncremental.ActiveRemovalKeys, InOutIncremental.ActiveRemovalSelection, InOutSelection)
572 Вызывает Append(InOutIncremental.ActiveKeys, InOutIncremental.ActiveSelection, InOutSelection)
```

<a id="sym-685666"></a>

## Metasound::FrontendQueryPrivate::TStepExecuterBase::Append

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 576 · function

```
void Metasound::FrontendQueryPrivate::TStepExecuterBase::Append(const TSet<FFrontendQueryKey> & InActiveKeys,const FFrontendQuerySelection & InIncrementalSelection,FFrontendQuerySelection & InOutSelection) const
```

AST · строки 576–588

```
578 Перебор — for (const FFrontendQueryKey& Key : InActiveKeys)
580   Если (const FFrontendQueryPartition* Partition = InIncrementalSelection.Find(Key))
582     Если (Partition->Num() > 0)
584       Вызывает InOutSelection.FindOrAdd(Key).Append(*Partition)
```

<a id="sym-685667"></a>

## Metasound::FrontendQueryPrivate::TStepExecuterBase::Remove

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 590 · function

```
void Metasound::FrontendQueryPrivate::TStepExecuterBase::Remove(const TSet<FFrontendQueryKey> & InRemovalActiveKeys,const FFrontendQuerySelection & InRemovalSelection,FFrontendQuerySelection & InOutSelection) const
```

AST · строки 590–610

```
592 Перебор — for (const FFrontendQueryKey& Key : InRemovalActiveKeys)
594   Если (FFrontendQueryPartition* Entries = InOutSelection.Find(Key))
596     Если (const FFrontendQueryPartition* EntriesToRemove = InRemovalSelection.Find(Key))
598       Перебор — for (const FFrontendQueryEntry& EntryToRemove : *EntriesToRemove)
600         Вызывает Entries->Remove(EntryToRemove)
604     Если (Entries->Num() == 0)
606       Вызывает InOutSelection.Remove(Key)
```

<a id="sym-685668"></a>

## Metasound::FrontendQueryPrivate::FStreamStepExecuter::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 619 · function

```
void Metasound::FrontendQueryPrivate::FStreamStepExecuter::Execute(TSet<FFrontendQueryKey> & InOutUpdatedKeys,FFrontendQuerySelection & InOutResult) const
```

AST · строки 619–646

```
621 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(MetaSound::StreamQueryStep::Execute)
622 Вызывает InOutUpdatedKeys.Reset()
624 Если (Step.IsValid())
627   Объявляет — TArray<FFrontendQueryValue> NewValues;
628   Вызывает Step->Stream(NewValues)
630   Объявляет — const int32 Num = NewValues.Num();
631   Если (NewValues.Num() > 0)
633     Объявляет — FFrontendQueryKey NullKey;
634     Вызывает InOutUpdatedKeys.Add(NullKey)
635     Объявляет — FFrontendQueryPartition& NullPartition = InOutResult.FindOrAdd(NullKey);
637     Перебор — for (FFrontendQueryValue& Value : NewValues)
639       Объявляет — FFrontendQueryEntry Entry;
640       Записывает в Entry.ID значение FGuid::NewGuid()
641       Записывает в Entry.Value значение MoveTemp(Value)
642       Вызывает NullPartition.Add(MoveTemp(Entry))
```

<a id="sym-685669"></a>

## Metasound::FrontendQueryPrivate::FStreamStepExecuter::CanProcessRemovals

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 648 · function

```
bool Metasound::FrontendQueryPrivate::FStreamStepExecuter::CanProcessRemovals() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 648–652

```
651 Возвращает false
```

<a id="sym-685670"></a>

## Metasound::FrontendQueryPrivate::FStreamStepExecuter::CanProduceEntries

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 654 · function

```
bool Metasound::FrontendQueryPrivate::FStreamStepExecuter::CanProduceEntries() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 654–657

```
656 Возвращает true
```

<a id="sym-685671"></a>

## Metasound::FrontendQueryPrivate::FTransformStepExecuter::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 664 · function

```
void Metasound::FrontendQueryPrivate::FTransformStepExecuter::Execute(TSet<FFrontendQueryKey> & InOutUpdatedKeys,FFrontendQuerySelection & InOutResult) const
```

AST · строки 664–683

```
666 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(MetaSound::TransformQueryStep::Execute)
667 Если (Step.IsValid())
669   Перебор — for (const FFrontendQueryKey& Key : InOutUpdatedKeys)
671     Если (FFrontendQueryPartition* Partition = InOutResult.Find(Key))
673       Если (Partition->Num() > 0)
675         Перебор — for (FFrontendQueryEntry& Entry : *Partition)
677           Вызывает Step->Transform(Entry.Value)
```

<a id="sym-685672"></a>

## Metasound::FrontendQueryPrivate::TMapStepExecuterBase::ExecuteStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 692 · prototype

```
void Metasound::FrontendQueryPrivate::TMapStepExecuterBase::ExecuteStep(FFrontendQueryEntry && Entry,FFrontendQuerySelection & OutResult) const
```

Явное объявление · строки 692–692

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-685673"></a>

## Metasound::FrontendQueryPrivate::TMapStepExecuterBase::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 694 · function

```
void Metasound::FrontendQueryPrivate::TMapStepExecuterBase::Execute(TSet<FFrontendQueryKey> & InOutUpdatedKeys,FFrontendQuerySelection & InOutResult) const
```

AST · строки 694–732

```
696 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(MetaSound::MapStepQuery::Execute)
697 Если (Step.IsValid())
699   Если (InOutUpdatedKeys.Num() > 0)
701     Объявляет — FFrontendQuerySelection Result;
703     Перебор — for (const FFrontendQueryKey& Key : InOutUpdatedKeys)
705       Если (FFrontendQueryPartition* Partition = InOutResult.Find(Key))
708         Если (Partition->Num() > 0)
710           Перебор — for (FFrontendQueryEntry& Entry : *Partition)
712             Вызывает ExecuteStep(MoveTemp(Entry), Result)
717         Вызывает Partition->Reset()
722     Вызывает InOutUpdatedKeys.Reset()
723     Перебор — for (const auto& Pair : Result)
725       Вызывает InOutUpdatedKeys.Add(Pair.Key)
729     Вызывает TStepExecuterBase<MapQueryStep>::Append(InOutUpdatedKeys, Result, InOutResult)
```

<a id="sym-685674"></a>

## Metasound::FrontendQueryPrivate::FMapStepExecuter::ExecuteStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 739 · function

```
void Metasound::FrontendQueryPrivate::FMapStepExecuter::ExecuteStep(FFrontendQueryEntry && Entry,FFrontendQuerySelection & OutResult) const
```

AST · строки 739–743

```
741 Объявляет — FFrontendQueryKey NewKey = Step->Map(Entry);
742 Вызывает OutResult.FindOrAdd(MoveTemp(NewKey)).Add(MoveTemp(Entry))
```

<a id="sym-685675"></a>

## Metasound::FrontendQueryPrivate::FMultiMapStepExecuter::ExecuteStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 750 · function

```
void Metasound::FrontendQueryPrivate::FMultiMapStepExecuter::ExecuteStep(FFrontendQueryEntry && Entry,FFrontendQuerySelection & OutResult) const
```

AST · строки 750–757

```
752 Объявляет — TArray<FFrontendQueryKey> NewKeys = Step->Map(Entry);
753 Перебор — for (FFrontendQueryKey& NewKey : NewKeys)
755   Вызывает OutResult.FindOrAdd(MoveTemp(NewKey)).Add(MoveTemp(Entry))
```

<a id="sym-685676"></a>

## Metasound::FrontendQueryPrivate::FReduceStepExecuter::Merge

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 768 · function

```
void Metasound::FrontendQueryPrivate::FReduceStepExecuter::Merge(FIncremental & InOutIncremental,FFrontendQuerySelection & InOutSelection) const
```

AST · строки 768–798

```
770 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(MetaSound::ReduceQueryStep::Merge)
771 Вызывает Remove(InOutIncremental.ActiveRemovalKeys, InOutIncremental.ActiveRemovalSelection, InOutSelection)
773 Если (Step.IsValid())
775   Перебор — for (const FFrontendQueryKey& Key : InOutIncremental.ActiveKeys)
777     Если (const FFrontendQueryPartition* NewPartition = InOutIncremental.ActiveSelection.Find(Key))
779       Если (NewPartition->Num() > 0)
781         Объявляет — FFrontendQueryPartition& Partition = InOutSelection.FindOrAdd(Key);
782         Объявляет — FFrontendQueryPartition OriginalPartition = Partition;
783         Вызывает Partition.Append(*NewPartition)
785         Вызывает Step->Reduce(Key, Partition)
787         Объявляет — FFrontendQueryPartition Removed = FrontendQueryPrivate::Difference(OriginalPartition, Partition);
789         Если (Removed.Num() > 0)
791           Вызывает InOutIncremental.ActiveRemovalSelection.FindOrAdd(Key).Append(Removed)
792           Вызывает InOutIncremental.ActiveRemovalKeys.Add(Key)
```

<a id="sym-685677"></a>

## Metasound::FrontendQueryPrivate::FReduceStepExecuter::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 800 · function

```
void Metasound::FrontendQueryPrivate::FReduceStepExecuter::Execute(TSet<FFrontendQueryKey> & InOutUpdatedKeys,FFrontendQuerySelection & InOutResult) const
```

AST · строки 800–816

```
802 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(MetaSound::ReduceQueryStep::Execute)
803 Если (Step.IsValid())
805   Перебор — for (const FFrontendQueryKey& Key : InOutUpdatedKeys)
807     Если (FFrontendQueryPartition* Partition = InOutResult.Find(Key))
809       Если (Partition->Num() > 0)
811         Вызывает Step->Reduce(Key, *Partition)
```

<a id="sym-685678"></a>

## Metasound::FrontendQueryPrivate::FReduceStepExecuter::IsDependentOnPartitionComposition

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 819 · function

```
bool Metasound::FrontendQueryPrivate::FReduceStepExecuter::IsDependentOnPartitionComposition() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 819–823

```
822 Возвращает true
```

<a id="sym-685679"></a>

## Metasound::FrontendQueryPrivate::FFilterStepExecuter::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 830 · function

```
void Metasound::FrontendQueryPrivate::FFilterStepExecuter::Execute(TSet<FFrontendQueryKey> & InOutUpdatedKeys,FFrontendQuerySelection & InOutResult) const
```

AST · строки 830–850

```
832 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(MetaSound::FilterQueryStep::Execute)
833 Если (Step.IsValid())
835   Перебор — for (const FFrontendQueryKey& Key : InOutUpdatedKeys)
837     Если (FFrontendQueryPartition* Partition = InOutResult.Find(Key))
839       Цикл — for (FFrontendQueryPartition::TIterator Iter = Partition->CreateIterator(); Iter; ++Iter)
841         Объявляет — const bool bKeepEntry = Step->Filter(*Iter);
842         Если (!bKeepEntry)
844           Вызывает Iter.RemoveCurrent()
```

<a id="sym-685680"></a>

## Metasound::FrontendQueryPrivate::FScoreStepExecuter::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 857 · function

```
void Metasound::FrontendQueryPrivate::FScoreStepExecuter::Execute(TSet<FFrontendQueryKey> & InOutUpdatedKeys,FFrontendQuerySelection & InOutResult) const
```

AST · строки 857–873

```
859 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(MetaSound::ScoreQueryStep::Execute)
860 Если (Step.IsValid())
862   Перебор — for (const FFrontendQueryKey& Key : InOutUpdatedKeys)
864     Если (FFrontendQueryPartition* Partition = InOutResult.Find(Key))
866       Перебор — for (FFrontendQueryEntry& Entry : *Partition)
868         Записывает в Entry.Score значение Step->Score(Entry)
```

<a id="sym-685681"></a>

## Metasound::FrontendQueryPrivate::FSortStepExecuter::Merge

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 880 · function

```
void Metasound::FrontendQueryPrivate::FSortStepExecuter::Merge(FIncremental & InOutIncremental,FFrontendQuerySelection & InOutSelection) const
```

AST · строки 880–910

```
882 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(MetaSound::SortQueryStep::Merge)
883 Вызывает Remove(InOutIncremental.ActiveRemovalKeys, InOutIncremental.ActiveRemovalSelection, InOutSelection)
885 Если (Step.IsValid())
887   Объявляет — auto SortFunc = [&](const FFrontendQueryEntry& InLHS, const FFrontendQueryEntry& InRHS) { return Step->Sort(InLHS, InRHS); };
892   Перебор — for (const FFrontendQueryKey& Key : InOutIncremental.ActiveKeys)
894     Если (const FFrontendQueryPartition* NewPartition = InOutIncremental.ActiveSelection.Find(Key))
896       Если (FFrontendQueryPartition* OrigPartition = InOutSelection.Find(Key))
899         Вызывает OrigPartition->Append(*NewPartition)
900         Вызывает OrigPartition->Sort(SortFunc)
902       Иначе
905         Вызывает InOutSelection.Add(Key, *NewPartition)
```

<a id="sym-685682"></a>

## Metasound::FrontendQueryPrivate::FSortStepExecuter::Merge::__anon3db4ec080602

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 888 · function

```
Metasound::FrontendQueryPrivate::FSortStepExecuter::Merge::__anon3db4ec080602(const FFrontendQueryEntry& InLHS, const FFrontendQueryEntry& InRHS)
```

Лямбда AST · строки 888–890

```
887 Захват лямбды — [&]
889 Возвращает Step->Sort(InLHS, InRHS)
```

<a id="sym-685683"></a>

## Metasound::FrontendQueryPrivate::FSortStepExecuter::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 912 · function

```
void Metasound::FrontendQueryPrivate::FSortStepExecuter::Execute(TSet<FFrontendQueryKey> & InOutUpdatedKeys,FFrontendQuerySelection & InOutResult) const
```

AST · строки 912–930

```
914 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(MetaSound::SortQueryStep::Execute)
915 Если (Step.IsValid())
917   Объявляет — auto SortFunc = [&](const FFrontendQueryEntry& InLHS, const FFrontendQueryEntry& InRHS) { return Step->Sort(InLHS, InRHS); };
922   Перебор — for (const FFrontendQueryKey& Key : InOutUpdatedKeys)
924     Если (FFrontendQueryPartition* OrigPartition = InOutResult.Find(Key))
926       Вызывает OrigPartition->Sort(SortFunc)
```

<a id="sym-685684"></a>

## Metasound::FrontendQueryPrivate::FSortStepExecuter::Execute::__anon3db4ec080702

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 918 · function

```
Metasound::FrontendQueryPrivate::FSortStepExecuter::Execute::__anon3db4ec080702(const FFrontendQueryEntry& InLHS, const FFrontendQueryEntry& InRHS)
```

Лямбда AST · строки 918–920

```
917 Захват лямбды — [&]
919 Возвращает Step->Sort(InLHS, InRHS)
```

<a id="sym-685685"></a>

## Metasound::FrontendQueryPrivate::FSortStepExecuter::IsDependentOnPartitionComposition

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 932 · function

```
bool Metasound::FrontendQueryPrivate::FSortStepExecuter::IsDependentOnPartitionComposition() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 932–936

```
935 Возвращает true
```

<a id="sym-685686"></a>

## Metasound::FrontendQueryPrivate::FLimitStepExecuter::Merge

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 943 · function

```
void Metasound::FrontendQueryPrivate::FLimitStepExecuter::Merge(FIncremental & InOutIncremental,FFrontendQuerySelection & InOutSelection) const
```

AST · строки 943–972

```
945 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(MetaSound::LimitQueryStep::Merge)
946 Вызывает Remove(InOutIncremental.ActiveRemovalKeys, InOutIncremental.ActiveRemovalSelection, InOutSelection)
948 Если (Step.IsValid())
950   Объявляет — TSet<FFrontendQueryKey> UpdatedKeys;
952   Объявляет — const int32 Limit = Step->Limit();
954   Перебор — for (const FFrontendQueryKey& Key : InOutIncremental.ActiveKeys)
956     Если (const FFrontendQueryPartition* NewPartition = InOutIncremental.ActiveSelection.Find(Key))
958       Объявляет — FFrontendQueryPartition& ExistingPartition = InOutSelection.FindOrAdd(Key);
960       Объявляет — const int32 NumToAdd = FMath::Min(Limit - ExistingPartition.Num(), NewPartition->Num());
961       Если (NumToAdd > 0)
963         Вызывает UpdatedKeys.Add(Key)
964         Цикл — for (FFrontendQueryPartition::TConstIterator Iter = NewPartition->CreateConstIterator(); Iter; ++Iter)
966           Вызывает ExistingPartition.Add(*Iter)
```

<a id="sym-685687"></a>

## Metasound::FrontendQueryPrivate::FLimitStepExecuter::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 974 · function

```
void Metasound::FrontendQueryPrivate::FLimitStepExecuter::Execute(TSet<FFrontendQueryKey> & InOutUpdatedKeys,FFrontendQuerySelection & InOutResult) const
```

AST · строки 974–1004

```
976 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(MetaSound::LimitQueryStep::Execute)
977 Если (Step.IsValid())
979   Объявляет — const int32 Limit = Step->Limit();
981   Перебор — for (const FFrontendQueryKey& Key : InOutUpdatedKeys)
983     Если (FFrontendQueryPartition* Partition = InOutResult.Find(Key))
985       Объявляет — const int32 Num = Partition->Num();
986       Если (Num > Limit)
990         Объявляет — FFrontendQueryPartition NewPartition;
991         Объявляет — FFrontendQueryPartition::TConstIterator Iter = Partition->CreateConstIterator();
992         Цикл — for (int32 i = 0; (i < Limit) && Iter; i++)
994           Вызывает NewPartition.Add(*Iter)
995           Операция — ++Iter
999         Записывает в InOutResult[Key] значение NewPartition
```

<a id="sym-685688"></a>

## Metasound::FrontendQueryPrivate::FLimitStepExecuter::IsDependentOnPartitionComposition

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1006 · function

```
bool Metasound::FrontendQueryPrivate::FLimitStepExecuter::IsDependentOnPartitionComposition() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1006–1011

```
1010 Возвращает true
```

<a id="sym-685689"></a>

## Metasound::FFrontendQueryKey::FFrontendQueryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1015 · function

```
Metasound::FFrontendQueryKey::FFrontendQueryKey()
```

AST · строки 1015–1018

```
1016 Инициализирует — : Key(TInPlaceType<FFrontendQueryKey::FNull>()) , Hash(INDEX_NONE)
1018 Пустое тело функции.
```

<a id="sym-685690"></a>

## Metasound::FFrontendQueryKey::FFrontendQueryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1020 · function

```
Metasound::FFrontendQueryKey::FFrontendQueryKey(int32 InKey)
```

AST · строки 1020–1024

```
1021 Инициализирует — : Key(TInPlaceType<int32>(), InKey) , Hash(::GetTypeHash(InKey))
1023 Пустое тело функции.
```

<a id="sym-685691"></a>

## Metasound::FFrontendQueryKey::FFrontendQueryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1026 · function

```
Metasound::FFrontendQueryKey::FFrontendQueryKey(const FString & InKey)
```

AST · строки 1026–1030

```
1027 Инициализирует — : Key(TInPlaceType<FString>(), InKey) , Hash(GetTypeHash(InKey))
1029 Пустое тело функции.
```

<a id="sym-685692"></a>

## Metasound::FFrontendQueryKey::FFrontendQueryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1032 · function

```
Metasound::FFrontendQueryKey::FFrontendQueryKey(const FName & InKey)
```

AST · строки 1032–1036

```
1033 Инициализирует — : Key(TInPlaceType<FName>(), InKey) , Hash(GetTypeHash(InKey))
1035 Пустое тело функции.
```

<a id="sym-685693"></a>

## Metasound::FFrontendQueryKey::IsNull

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1038 · function

```
bool Metasound::FFrontendQueryKey::IsNull() const
```

AST · строки 1038–1041

```
1040 Возвращает Key.GetIndex() != FKeyType::IndexOfType<FFrontendQueryKey::FNull>()
```

<a id="sym-685694"></a>

## Metasound::operator ==

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1043 · function

```
bool Metasound::operator ==(const FFrontendQueryKey & InLHS,const FFrontendQueryKey & InRHS)
```

AST · строки 1043–1071

```
1045 Если (InLHS.Hash == InRHS.Hash)
1047   Если (InLHS.Key.GetIndex() == InRHS.Key.GetIndex())
1049     Выбор ветви — switch(InLHS.Key.GetIndex())
1051       Ветка FFrontendQueryKey::FKeyType::IndexOfType<FFrontendQueryKey::FNull>()
1052         Возвращает true
1054       Ветка FFrontendQueryKey::FKeyType::IndexOfType<int32>()
1055         Возвращает InLHS.Key.Get<int32>() == InRHS.Key.Get<int32>()
1057       Ветка FFrontendQueryKey::FKeyType::IndexOfType<FString>()
1058         Возвращает InLHS.Key.Get<FString>() == InRHS.Key.Get<FString>()
1060       Ветка FFrontendQueryKey::FKeyType::IndexOfType<FName>()
1061         Возвращает InLHS.Key.Get<FName>() == InRHS.Key.Get<FName>()
1063       Ветка default
1065         Вызывает checkNoEntry()
1070 Возвращает false
```

<a id="sym-685695"></a>

## Metasound::operator !=

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1073 · function

```
bool Metasound::operator !=(const FFrontendQueryKey & InLHS,const FFrontendQueryKey & InRHS)
```

AST · строки 1073–1076

```
1075 Возвращает !(InLHS == InRHS)
```

<a id="sym-685696"></a>

## Metasound::operator <

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1078 · function

```
bool Metasound::operator <(const FFrontendQueryKey & InLHS,const FFrontendQueryKey & InRHS)
```

AST · строки 1078–1110

```
1080 Если (InLHS.Hash != InRHS.Hash)
1082   Возвращает InLHS.Hash < InRHS.Hash
1085 Если (InLHS.Key.GetIndex() != InRHS.Key.GetIndex())
1087   Возвращает InLHS.Key.GetIndex() < InRHS.Key.GetIndex()
1090 Выбор ветви — switch(InLHS.Key.GetIndex())
1092   Ветка FFrontendQueryKey::FKeyType::IndexOfType<FFrontendQueryKey::FNull>()
1093     Возвращает false
1095   Ветка FFrontendQueryKey::FKeyType::IndexOfType<int32>()
1096     Возвращает InLHS.Key.Get<int32>() < InRHS.Key.Get<int32>()
1098   Ветка FFrontendQueryKey::FKeyType::IndexOfType<FString>()
1099     Возвращает InLHS.Key.Get<FString>() < InRHS.Key.Get<FString>()
1101   Ветка FFrontendQueryKey::FKeyType::IndexOfType<FName>()
1102     Возвращает InLHS.Key.Get<FName>().FastLess(InRHS.Key.Get<FName>())
1104   Ветка default
1106     Вызывает checkNoEntry()
1109 Возвращает false
```

<a id="sym-685697"></a>

## Metasound::GetTypeHash

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1112 · function

```
uint32 Metasound::GetTypeHash(const FFrontendQueryKey & InKey)
```

AST · строки 1112–1115

```
1114 Возвращает InKey.Hash
```

<a id="sym-685698"></a>

## Metasound::GetTypeHash

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1117 · function

```
uint32 Metasound::GetTypeHash(const FFrontendQueryEntry & InEntry)
```

Возвращает результат GetTypeHash с аргументами InEntry.ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1117–1120

```
1119 Возвращает GetTypeHash(InEntry.ID)
```

<a id="sym-685699"></a>

## Metasound::operator ==

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1122 · function

```
bool Metasound::operator ==(const FFrontendQueryEntry & InLHS,const FFrontendQueryEntry & InRHS)
```

Результат определяет оператор == для левого операнда InLHS.ID и правого операнда InRHS.ID.

AST · строки 1122–1125

```
1124 Возвращает InLHS.ID == InRHS.ID
```

<a id="sym-685700"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1127 · function

```
Metasound::FFrontendQueryStep::FFrontendQueryStep(FStreamFunction && InFunc)
```

AST · строки 1127–1130

```
1128 Инициализирует — : StepExecuter(MakeUnique<FrontendQueryPrivate::FStreamStepExecuter>(MakeUnique<FrontendQueryPrivate::FStreamFunctionFrontendQueryStep>(MoveTemp(InFunc))))
1129 Пустое тело функции.
```

<a id="sym-685701"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1132 · function

```
Metasound::FFrontendQueryStep::FFrontendQueryStep(FTransformFunction && InFunc)
```

AST · строки 1132–1135

```
1133 Инициализирует — : StepExecuter(MakeUnique<FrontendQueryPrivate::FTransformStepExecuter>(MakeUnique<FrontendQueryPrivate::FTransformFunctionFrontendQueryStep>(MoveTemp(InFunc))))
1134 Пустое тело функции.
```

<a id="sym-685702"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1137 · function

```
Metasound::FFrontendQueryStep::FFrontendQueryStep(FMapFunction && InFunc)
```

AST · строки 1137–1140

```
1138 Инициализирует — : StepExecuter(MakeUnique<FrontendQueryPrivate::FMapStepExecuter>(MakeUnique<FrontendQueryPrivate::FMapFunctionFrontendQueryStep>(MoveTemp(InFunc))))
1139 Пустое тело функции.
```

<a id="sym-685703"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1142 · function

```
Metasound::FFrontendQueryStep::FFrontendQueryStep(FMultiMapFunction && InFunc)
```

AST · строки 1142–1145

```
1143 Инициализирует — : StepExecuter(MakeUnique<FrontendQueryPrivate::FMultiMapStepExecuter>(MakeUnique<FrontendQueryPrivate::FMultiMapFunctionFrontendQueryStep>(MoveTemp(InFunc))))
1144 Пустое тело функции.
```

<a id="sym-685704"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1147 · function

```
Metasound::FFrontendQueryStep::FFrontendQueryStep(FReduceFunction && InFunc)
```

AST · строки 1147–1150

```
1148 Инициализирует — : StepExecuter(MakeUnique<FrontendQueryPrivate::FReduceStepExecuter>(MakeUnique<FrontendQueryPrivate::FReduceFunctionFrontendQueryStep>(MoveTemp(InFunc))))
1149 Пустое тело функции.
```

<a id="sym-685705"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1152 · function

```
Metasound::FFrontendQueryStep::FFrontendQueryStep(FFilterFunction && InFunc)
```

AST · строки 1152–1155

```
1153 Инициализирует — : StepExecuter(MakeUnique<FrontendQueryPrivate::FFilterStepExecuter>(MakeUnique<FrontendQueryPrivate::FFilterFunctionFrontendQueryStep>(MoveTemp(InFunc))))
1154 Пустое тело функции.
```

<a id="sym-685706"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1157 · function

```
Metasound::FFrontendQueryStep::FFrontendQueryStep(FScoreFunction && InFunc)
```

AST · строки 1157–1160

```
1158 Инициализирует — : StepExecuter(MakeUnique<FrontendQueryPrivate::FScoreStepExecuter>(MakeUnique<FrontendQueryPrivate::FScoreFunctionFrontendQueryStep>(MoveTemp(InFunc))))
1159 Пустое тело функции.
```

<a id="sym-685707"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1162 · function

```
Metasound::FFrontendQueryStep::FFrontendQueryStep(FSortFunction && InFunc)
```

AST · строки 1162–1165

```
1163 Инициализирует — : StepExecuter(MakeUnique<FrontendQueryPrivate::FSortStepExecuter>(MakeUnique<FrontendQueryPrivate::FSortFunctionFrontendQueryStep>(MoveTemp(InFunc))))
1164 Пустое тело функции.
```

<a id="sym-685708"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1167 · function

```
Metasound::FFrontendQueryStep::FFrontendQueryStep(FLimitFunction && InFunc)
```

AST · строки 1167–1170

```
1168 Инициализирует — : StepExecuter(MakeUnique<FrontendQueryPrivate::FLimitStepExecuter>(MakeUnique<FrontendQueryPrivate::FLimitFunctionFrontendQueryStep>(MoveTemp(InFunc))))
1169 Пустое тело функции.
```

<a id="sym-685709"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1172 · function

```
Metasound::FFrontendQueryStep::FFrontendQueryStep(TUniquePtr<IFrontendQueryStreamStep> && InStep)
```

AST · строки 1172–1175

```
1173 Инициализирует — : StepExecuter(MakeUnique<FrontendQueryPrivate::FStreamStepExecuter>(MoveTemp(InStep)))
1174 Пустое тело функции.
```

<a id="sym-685710"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1177 · function

```
Metasound::FFrontendQueryStep::FFrontendQueryStep(TUniquePtr<IFrontendQueryTransformStep> && InStep)
```

AST · строки 1177–1180

```
1178 Инициализирует — : StepExecuter(MakeUnique<FrontendQueryPrivate::FTransformStepExecuter>(MoveTemp(InStep)))
1179 Пустое тело функции.
```

<a id="sym-685711"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1182 · function

```
Metasound::FFrontendQueryStep::FFrontendQueryStep(TUniquePtr<IFrontendQueryMapStep> && InStep)
```

AST · строки 1182–1185

```
1183 Инициализирует — : StepExecuter(MakeUnique<FrontendQueryPrivate::FMapStepExecuter>(MoveTemp(InStep)))
1184 Пустое тело функции.
```

<a id="sym-685712"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1187 · function

```
Metasound::FFrontendQueryStep::FFrontendQueryStep(TUniquePtr<IFrontendQueryMultiMapStep> && InStep)
```

AST · строки 1187–1190

```
1188 Инициализирует — : StepExecuter(MakeUnique<FrontendQueryPrivate::FMultiMapStepExecuter>(MoveTemp(InStep)))
1189 Пустое тело функции.
```

<a id="sym-685713"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1192 · function

```
Metasound::FFrontendQueryStep::FFrontendQueryStep(TUniquePtr<IFrontendQueryReduceStep> && InStep)
```

AST · строки 1192–1195

```
1193 Инициализирует — : StepExecuter(MakeUnique<FrontendQueryPrivate::FReduceStepExecuter>(MoveTemp(InStep)))
1194 Пустое тело функции.
```

<a id="sym-685714"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1197 · function

```
Metasound::FFrontendQueryStep::FFrontendQueryStep(TUniquePtr<IFrontendQueryFilterStep> && InStep)
```

AST · строки 1197–1200

```
1198 Инициализирует — : StepExecuter(MakeUnique<FrontendQueryPrivate::FFilterStepExecuter>(MoveTemp(InStep)))
1199 Пустое тело функции.
```

<a id="sym-685715"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1202 · function

```
Metasound::FFrontendQueryStep::FFrontendQueryStep(TUniquePtr<IFrontendQueryScoreStep> && InStep)
```

AST · строки 1202–1205

```
1203 Инициализирует — : StepExecuter(MakeUnique<FrontendQueryPrivate::FScoreStepExecuter>(MoveTemp(InStep)))
1204 Пустое тело функции.
```

<a id="sym-685716"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1207 · function

```
Metasound::FFrontendQueryStep::FFrontendQueryStep(TUniquePtr<IFrontendQuerySortStep> && InStep)
```

AST · строки 1207–1210

```
1208 Инициализирует — : StepExecuter(MakeUnique<FrontendQueryPrivate::FSortStepExecuter>(MoveTemp(InStep)))
1209 Пустое тело функции.
```

<a id="sym-685717"></a>

## Metasound::FFrontendQueryStep::FFrontendQueryStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1212 · function

```
Metasound::FFrontendQueryStep::FFrontendQueryStep(TUniquePtr<IFrontendQueryLimitStep> && InStep)
```

AST · строки 1212–1215

```
1213 Инициализирует — : StepExecuter(MakeUnique<FrontendQueryPrivate::FLimitStepExecuter>(MoveTemp(InStep)))
1214 Пустое тело функции.
```

<a id="sym-685718"></a>

## Metasound::FFrontendQueryStep::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1217 · function

```
void Metasound::FFrontendQueryStep::Execute(TSet<FFrontendQueryKey> & InOutUpdatedKeys,FFrontendQuerySelection & InOutResult) const
```

AST · строки 1217–1223

```
1219 Если (StepExecuter.IsValid())
1221   Вызывает StepExecuter->Execute(InOutUpdatedKeys, InOutResult)
```

<a id="sym-685719"></a>

## Metasound::FFrontendQueryStep::Merge

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1225 · function

```
void Metasound::FFrontendQueryStep::Merge(FIncremental & InOutIncremental,FFrontendQuerySelection & InOutSelection) const
```

AST · строки 1225–1231

```
1227 Если (StepExecuter.IsValid())
1229   Вызывает StepExecuter->Merge(InOutIncremental, InOutSelection)
```

<a id="sym-685720"></a>

## Metasound::FFrontendQueryStep::IsDependentOnPartitionComposition

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1233 · function

```
bool Metasound::FFrontendQueryStep::IsDependentOnPartitionComposition() const
```

AST · строки 1233–1241

```
1235 Если (StepExecuter.IsValid())
1237   Возвращает StepExecuter->IsDependentOnPartitionComposition()
1240 Возвращает false
```

<a id="sym-685721"></a>

## Metasound::FFrontendQueryStep::CanProcessRemovals

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1243 · function

```
bool Metasound::FFrontendQueryStep::CanProcessRemovals() const
```

AST · строки 1243–1251

```
1245 Если (StepExecuter.IsValid())
1247   Возвращает StepExecuter->CanProcessRemovals()
1250 Возвращает true
```

<a id="sym-685722"></a>

## Metasound::FFrontendQueryStep::CanProduceEntries

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1253 · function

```
bool Metasound::FFrontendQueryStep::CanProduceEntries() const
```

AST · строки 1253–1261

```
1255 Если (StepExecuter.IsValid())
1257   Возвращает StepExecuter->CanProduceEntries()
1260 Возвращает true
```

<a id="sym-685723"></a>

## Metasound::FFrontendQuery::FFrontendQuery

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1263 · function

```
Metasound::FFrontendQuery::FFrontendQuery()
```

AST · строки 1263–1266

```
1264 Инициализирует — : Result(MakeShared<FFrontendQuerySelection, ESPMode::ThreadSafe>())
1265 Пустое тело функции.
```

<a id="sym-685724"></a>

## Metasound::FFrontendQuery::AddStreamLambdaStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1268 · function

```
FFrontendQuery & Metasound::FFrontendQuery::AddStreamLambdaStep(FStreamFunction && InFunc)
```

Границы Ctags · строки 1268–1271

```
1270 Возвращает AddFunctionStep(MoveTemp(InFunc))
```

<a id="sym-685725"></a>

## Metasound::FFrontendQuery::AddTransformLambdaStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1273 · function

```
FFrontendQuery & Metasound::FFrontendQuery::AddTransformLambdaStep(FTransformFunction && InFunc)
```

Границы Ctags · строки 1273–1276

```
1275 Возвращает AddFunctionStep(MoveTemp(InFunc))
```

<a id="sym-685726"></a>

## Metasound::FFrontendQuery::AddMapLambdaStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1278 · function

```
FFrontendQuery & Metasound::FFrontendQuery::AddMapLambdaStep(FMapFunction && InFunc)
```

Границы Ctags · строки 1278–1281

```
1280 Возвращает AddFunctionStep(MoveTemp(InFunc))
```

<a id="sym-685727"></a>

## Metasound::FFrontendQuery::AddReduceLambdaStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1283 · function

```
FFrontendQuery & Metasound::FFrontendQuery::AddReduceLambdaStep(FReduceFunction && InFunc)
```

Границы Ctags · строки 1283–1286

```
1285 Возвращает AddFunctionStep(MoveTemp(InFunc))
```

<a id="sym-685728"></a>

## Metasound::FFrontendQuery::AddFilterLambdaStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1288 · function

```
FFrontendQuery & Metasound::FFrontendQuery::AddFilterLambdaStep(FFilterFunction && InFunc)
```

Границы Ctags · строки 1288–1291

```
1290 Возвращает AddFunctionStep(MoveTemp(InFunc))
```

<a id="sym-685729"></a>

## Metasound::FFrontendQuery::AddScoreLambdaStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1293 · function

```
FFrontendQuery & Metasound::FFrontendQuery::AddScoreLambdaStep(FScoreFunction && InFunc)
```

Границы Ctags · строки 1293–1296

```
1295 Возвращает AddFunctionStep(MoveTemp(InFunc))
```

<a id="sym-685730"></a>

## Metasound::FFrontendQuery::AddSortLambdaStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1298 · function

```
FFrontendQuery & Metasound::FFrontendQuery::AddSortLambdaStep(FSortFunction && InFunc)
```

Границы Ctags · строки 1298–1301

```
1300 Возвращает AddFunctionStep(MoveTemp(InFunc))
```

<a id="sym-685731"></a>

## Metasound::FFrontendQuery::AddLimitLambdaStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1303 · function

```
FFrontendQuery & Metasound::FFrontendQuery::AddLimitLambdaStep(FLimitFunction && InFunc)
```

Границы Ctags · строки 1303–1306

```
1305 Возвращает AddFunctionStep(MoveTemp(InFunc))
```

<a id="sym-685732"></a>

## Metasound::FFrontendQuery::AddStep

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1308 · function

```
FFrontendQuery & Metasound::FFrontendQuery::AddStep(TUniquePtr<FFrontendQueryStep> && InStep)
```

Границы Ctags · строки 1308–1347

```
1310 Если (ensure(InStep.IsValid()))
1312   Объявляет — FStepInfo StepInfo;
1313   Записывает в StepInfo.Step значение MoveTemp(InStep)
1314   Записывает в StepInfo.bProcessRemovals значение StepInfo.Step->CanProcessRemovals()
1317   Если (StepInfo.Step->CanProduceEntries())
1319     Записывает в FinalEntryProducingStepIndex значение Steps.Num()
1329   Объявляет — const bool bCacheAncestorStepOutput = Algo::AnyOf(Steps, [](const FStepInfo& Info) { return Info.Step->IsDependentOnPartitionComposition(); });
1330   Если (bCacheAncestorStepOutput && StepInfo.Step->IsDependentOnPartitionComposition())
1332     Записывает в Steps.Last().bMergeAndCacheOutput значение true
1334   Иначе
1334     Если (StepInfo.Step->IsDependentOnPartitionComposition())
1340       Записывает в StepInfo.bMergeAndCacheOutput значение true
1343   Вызывает Steps.Add(MoveTemp(StepInfo))
1346 Возвращает *this
```

<a id="sym-685733"></a>

## Metasound::FFrontendQuery::AddStep::__anon3db4ec080802

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1329 · function

```
Metasound::FFrontendQuery::AddStep::__anon3db4ec080802(const FStepInfo& Info)
```

Лямбда AST · строки 1329–1329

```
1329 Захват лямбды — []
1329 Возвращает Info.Step->IsDependentOnPartitionComposition()
```

<a id="sym-685734"></a>

## Metasound::FFrontendQuery::Update

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1349 · function

```
const FFrontendQuerySelection & Metasound::FFrontendQuery::Update()
```

Границы Ctags · строки 1349–1353

```
1351 Объявляет — TSet<FFrontendQueryKey> UpdatedKeys;
1352 Возвращает Update(UpdatedKeys)
```

<a id="sym-685735"></a>

## Metasound::FFrontendQuery::Update

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1355 · function

```
const FFrontendQuerySelection & Metasound::FFrontendQuery::Update(TSet<FFrontendQueryKey> & OutUpdatedKeys)
```

Границы Ctags · строки 1355–1360

```
1357 Вызывает UpdateInternal(OutUpdatedKeys)
1359 Возвращает *Result
```

<a id="sym-685736"></a>

## Metasound::FFrontendQuery::GetSelection

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1362 · function

```
const FFrontendQuerySelection & Metasound::FFrontendQuery::GetSelection() const
```

Границы Ctags · строки 1362–1365

```
1364 Возвращает *Result
```

<a id="sym-685737"></a>

## Metasound::FFrontendQuery::MergeInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1367 · function

```
void Metasound::FFrontendQuery::MergeInternal(FFrontendQueryStep & Step,FFrontendQuery::FIncremental & InOutIncremental,FFrontendQuerySelection & InOutMergedSelection)
```

Передаёт управление Step.Merge с аргументами InOutIncremental, InOutMergedSelection. Сам вызов записан как отдельная инструкция.

AST · строки 1367–1370

```
1369 Вызывает Step.Merge(InOutIncremental, InOutMergedSelection)
```

<a id="sym-685738"></a>

## Metasound::FFrontendQuery::UpdateInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1372 · function

```
void Metasound::FFrontendQuery::UpdateInternal(TSet<FFrontendQueryKey> & OutUpdatedKeys)
```

AST · строки 1372–1424

```
1374 Объявляет — using namespace FrontendQueryPrivate;
1376 Объявляет — FIncremental Incremental;
1378 Объявляет — const int32 LastStepIndex = Steps.Num() - 1;
1381 Цикл — for (int32 StepIndex = 0; StepIndex < Steps.Num(); StepIndex++)
1383   Объявляет — FStepInfo& StepInfo = Steps[StepIndex];
1385   Вызывает StepInfo.Step->Execute(Incremental.ActiveKeys, Incremental.ActiveSelection)
1387   Если (StepInfo.bProcessRemovals)
1389     Вызывает StepInfo.Step->Execute(Incremental.ActiveRemovalKeys, Incremental.ActiveRemovalSelection)
1392   Объявляет — const bool bIsLastProducingStep = StepIndex == FinalEntryProducingStepIndex;
1393   Если (bIsLastProducingStep)
1395     Объявляет — const bool bIsIncrementalEmpty = (Incremental.ActiveKeys.Num() == 0) && (Incremental.ActiveRemovalKeys.Num() == 0);
1396     Если (bIsIncrementalEmpty)
1399       Завершает вызов без значения
1405   Объявляет — const bool bIsLastStep = StepIndex == LastStepIndex;
1406   Если (bIsLastStep)
1408     Вызывает StepInfo.Step->Merge(Incremental, *Result)
1409     Вызывает CompactSelection(*Result)
1410     Записывает в OutUpdatedKeys значение Incremental.ActiveKeys.Union(Incremental.ActiveRemovalKeys)
1412   Иначе
1412     Если (StepInfo.bMergeAndCacheOutput)
1414       Вызывает StepInfo.Step->Merge(Incremental, StepInfo.OutputCache)
1419       Вызывает AppendPartitions(Incremental.ActiveRemovalKeys, StepInfo.OutputCache, Incremental.ActiveKeys, Incremental.ActiveSelection)
1421       Вызывает CompactSelection(StepInfo.OutputCache)
```

<a id="sym-685739"></a>

## Metasound::FFrontendQuery::AppendPartitions

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuery.cpp, строка 1426 · function

```
void Metasound::FFrontendQuery::AppendPartitions(const TSet<FFrontendQueryKey> & InKeysToAppend,const FFrontendQuerySelection & InSelection,TSet<FFrontendQueryKey> & OutKeysModified,FFrontendQuerySelection & OutSelection) const
```

AST · строки 1426–1436

```
1428 Перебор — for (const FFrontendQueryKey& Key : InKeysToAppend)
1430   Если (const FFrontendQueryPartition* Partition = InSelection.Find(Key))
1432     Вызывает OutKeysModified.Add(Key)
1433     Записывает в OutSelection.FindOrAdd(Key) значение *Partition
```

<a id="sym-685740"></a>

## Metasound::FNodeClassRegistrationEventsPimpl::FNodeClassRegistrationEventsPimpl

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuerySteps.cpp, строка 21 · function

```
Metasound::FNodeClassRegistrationEventsPimpl::FNodeClassRegistrationEventsPimpl()
```

AST · строки 21–24

```
23 Записывает в TransactionStream значение Frontend::FNodeClassRegistry::Get().CreateTransactionStream()
```

<a id="sym-685741"></a>

## Metasound::FNodeClassRegistrationEventsPimpl::Stream

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuerySteps.cpp, строка 26 · function

```
void Metasound::FNodeClassRegistrationEventsPimpl::Stream(TArray<FFrontendQueryValue> & OutValues)
```

AST · строки 26–39

```
28 Объявляет — using namespace Frontend;
30 Объявляет — auto AddEntry = [&OutValues](const FNodeClassRegistryTransaction& InTransaction) { OutValues.Emplace(TInPlaceType<FNodeClassRegistryTransaction>(), InTransaction); };
35 Если (TransactionStream.IsValid())
37   Вызывает TransactionStream->Stream(AddEntry)
```

<a id="sym-685742"></a>

## Metasound::FNodeClassRegistrationEventsPimpl::Stream::__anonc2287c370102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuerySteps.cpp, строка 31 · function

```
Metasound::FNodeClassRegistrationEventsPimpl::Stream::__anonc2287c370102(const FNodeClassRegistryTransaction& InTransaction)
```

Лямбда AST · строки 31–33

```
30 Захват лямбды — [&OutValues]
32 Вызывает OutValues.Emplace(TInPlaceType<FNodeClassRegistryTransaction>(), InTransaction)
```

<a id="sym-685743"></a>

## Metasound::FAssetRegistrationEventsPimpl::FAssetRegistrationEventsPimpl

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuerySteps.cpp, строка 48 · function

```
Metasound::FAssetRegistrationEventsPimpl::FAssetRegistrationEventsPimpl()
```

AST · строки 48–55

```
50 Объявляет — using namespace Frontend;
52 Объявляет — FMetaSoundAssetManagerBase& Manager = static_cast<FMetaSoundAssetManagerBase&>(IMetaSoundAssetManager::GetChecked());
53 Объявляет — FAssetManagerTransactor& Transactor = static_cast<FAssetManagerTransactor&>(Manager.GetTransactor());
54 Записывает в TransactionStream значение Transactor.CreateTransactionStream()
```

<a id="sym-685744"></a>

## Metasound::FAssetRegistrationEventsPimpl::Stream

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuerySteps.cpp, строка 57 · function

```
void Metasound::FAssetRegistrationEventsPimpl::Stream(TArray<FFrontendQueryValue> & OutValues)
```

AST · строки 57–70

```
59 Объявляет — using namespace Frontend;
61 Объявляет — auto AddEntry = [&OutValues](const FAssetManagerTransaction& InTransaction) { OutValues.Emplace(TInPlaceType<FAssetManagerTransaction>(), InTransaction); };
66 Если (TransactionStream.IsValid())
68   Вызывает TransactionStream->Stream(AddEntry)
```

<a id="sym-685745"></a>

## Metasound::FAssetRegistrationEventsPimpl::Stream::__anonc2287c370202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuerySteps.cpp, строка 62 · function

```
Metasound::FAssetRegistrationEventsPimpl::Stream::__anonc2287c370202(const FAssetManagerTransaction& InTransaction)
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — [&OutValues]
63 Вызывает OutValues.Emplace(TInPlaceType<FAssetManagerTransaction>(), InTransaction)
```

<a id="sym-685746"></a>

## Metasound::FNodeClassRegistrationEvents::FNodeClassRegistrationEvents

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuerySteps.cpp, строка 76 · function

```
Metasound::FNodeClassRegistrationEvents::FNodeClassRegistrationEvents()
```

AST · строки 76–79

```
77 Инициализирует — : Pimpl(MakePimpl<FNodeClassRegistrationEventsPimpl>())
78 Пустое тело функции.
```

<a id="sym-685747"></a>

## Metasound::FNodeClassRegistrationEvents::Stream

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuerySteps.cpp, строка 81 · function

```
void Metasound::FNodeClassRegistrationEvents::Stream(TArray<FFrontendQueryValue> & OutValues)
```

Передаёт управление Pimpl->Stream с аргументами OutValues. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает Pimpl->Stream(OutValues)
```

<a id="sym-685748"></a>

## Metasound::FAssetRegistrationEvents::FAssetRegistrationEvents

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuerySteps.cpp, строка 86 · function

```
Metasound::FAssetRegistrationEvents::FAssetRegistrationEvents()
```

AST · строки 86–89

```
87 Инициализирует — : Pimpl(MakePimpl<FAssetRegistrationEventsPimpl>())
88 Пустое тело функции.
```

<a id="sym-685749"></a>

## Metasound::FAssetRegistrationEvents::Stream

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuerySteps.cpp, строка 91 · function

```
void Metasound::FAssetRegistrationEvents::Stream(TArray<FFrontendQueryValue> & OutValues)
```

Передаёт управление Pimpl->Stream с аргументами OutValues. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает Pimpl->Stream(OutValues)
```

<a id="sym-685750"></a>

## Metasound::FMapAssetRegistrationEventsToNodeRegistryKeys::Map

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuerySteps.cpp, строка 96 · function

```
FFrontendQueryKey Metasound::FMapAssetRegistrationEventsToNodeRegistryKeys::Map(const FFrontendQueryEntry & InEntry) const
```

AST · строки 96–108

```
98 Объявляет — using namespace Frontend;
100 Объявляет — FNodeRegistryKey RegistryKey;
102 Если (ensure(InEntry.Value.IsType<FAssetManagerTransaction>()))
104   Записывает в RegistryKey значение InEntry.Value.Get<FAssetManagerTransaction>().GetNodeRegistryKey()
107 Возвращает FFrontendQueryKey(RegistryKey.ToString())
```

<a id="sym-685751"></a>

## Metasound::FMapClassRegistrationEventsToNodeRegistryKeys::Map

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuerySteps.cpp, строка 110 · function

```
FFrontendQueryKey Metasound::FMapClassRegistrationEventsToNodeRegistryKeys::Map(const FFrontendQueryEntry & InEntry) const
```

AST · строки 110–122

```
112 Объявляет — using namespace Frontend;
114 Объявляет — FNodeRegistryKey RegistryKey;
116 Если (ensure(InEntry.Value.IsType<FNodeClassRegistryTransaction>()))
118   Записывает в RegistryKey значение InEntry.Value.Get<FNodeClassRegistryTransaction>().GetNodeRegistryKey()
121 Возвращает FFrontendQueryKey(RegistryKey.ToString())
```

<a id="sym-685752"></a>

## Metasound::FReduceAssetRegistrationEventsToCurrentStatus::Reduce

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuerySteps.cpp, строка 124 · function

```
void Metasound::FReduceAssetRegistrationEventsToCurrentStatus::Reduce(const FFrontendQueryKey & InKey,FFrontendQueryPartition & InOutEntries) const
```

AST · строки 124–193

```
126 Объявляет — using namespace Frontend;
129 Операция — struct FTransactionStats { int32 Num = 0; const FFrontendQueryEntry* MostRecent = nullptr; void Update(const FFrontendQueryEntry& InEntry) { Num++; if (nullptr == MostRecent) { MostRecent = &InEntry; } else { if (FReduceAssetRegistrationEventsToCurrentStatus::GetTransactionTimestamp(InEntry) > FReduceAssetRegistrationEventsToCurrentStatus::GetTransactionTimestamp(*MostRecent)) { MostRecent = &InEntry; } } } }
152 Объявляет — FTransactionStats NodeRegistrationStats;
153 Объявляет — FTransactionStats NodeUnregistrationStats;
155 Перебор — for (const FFrontendQueryEntry& Entry : InOutEntries)
157   Объявляет — const FAssetManagerTransaction& Transaction = Entry.Value.Get<FAssetManagerTransaction>();
158   Выбор ветви — switch (Transaction.GetTransactionType())
160     Ветка FAssetManagerTransaction::ETransactionType::AssetRegistration
161       Вызывает NodeRegistrationStats.Update(Entry)
162       Выходит из ближайшего цикла или switch — break;
164     Ветка FAssetManagerTransaction::ETransactionType::AssetUnregistration
165       Вызывает NodeUnregistrationStats.Update(Entry)
166       Выходит из ближайшего цикла или switch — break;
168     Ветка default
170       Вызывает checkNoEntry()
176 Объявляет — FFrontendQueryPartition RemainingEntries;
177 Если (NodeRegistrationStats.Num > NodeUnregistrationStats.Num)
180   Вызывает RemainingEntries.Add(*NodeRegistrationStats.MostRecent)
182 Иначе
186   Если (NodeUnregistrationStats.Num > NodeRegistrationStats.Num)
188     Вызывает RemainingEntries.Add(*NodeUnregistrationStats.MostRecent)
192 Записывает в InOutEntries значение MoveTemp(RemainingEntries)
```

<a id="sym-685753"></a>

## Metasound::FReduceAssetRegistrationEventsToCurrentStatus::Reduce::FTransactionStats::Update

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuerySteps.cpp, строка 134 · function

```
void Metasound::FReduceAssetRegistrationEventsToCurrentStatus::Reduce::FTransactionStats::Update(const FFrontendQueryEntry & InEntry)
```

AST · строки 134–148

```
136 Операция — Num++
137 Если (nullptr == MostRecent)
139   Записывает в MostRecent значение &InEntry
141 Иначе
143   Если (FReduceAssetRegistrationEventsToCurrentStatus::GetTransactionTimestamp(InEntry) > FReduceAssetRegistrationEventsToCurrentStatus::GetTransactionTimestamp(*MostRecent))
145     Записывает в MostRecent значение &InEntry
```

<a id="sym-685754"></a>

## Metasound::FReduceAssetRegistrationEventsToCurrentStatus::GetTransactionTimestamp

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuerySteps.cpp, строка 195 · function

```
FReduceAssetRegistrationEventsToCurrentStatus::FTimeType Metasound::FReduceAssetRegistrationEventsToCurrentStatus::GetTransactionTimestamp(const FFrontendQueryEntry & InEntry)
```

AST · строки 195–204

```
197 Объявляет — using namespace Frontend;
199 Если (ensure(InEntry.Value.IsType<FAssetManagerTransaction>()))
201   Возвращает InEntry.Value.Get<FAssetManagerTransaction>().GetTimestamp()
203 Возвращает 0
```

<a id="sym-685755"></a>

## Metasound::FReduceAssetRegistrationEventsToCurrentStatus::IsValidTransactionOfType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuerySteps.cpp, строка 206 · function

```
bool Metasound::FReduceAssetRegistrationEventsToCurrentStatus::IsValidTransactionOfType(Frontend::FAssetManagerTransaction::ETransactionType InType,const FFrontendQueryEntry * InEntry)
```

AST · строки 206–218

```
208 Объявляет — using namespace Frontend;
210 Если (nullptr != InEntry)
212   Если (InEntry->Value.IsType<FAssetManagerTransaction>())
214     Возвращает InEntry->Value.Get<FAssetManagerTransaction>().GetTransactionType() == InType
217 Возвращает false
```

<a id="sym-685756"></a>

## Metasound::FReduceRegistrationEventsToCurrentStatus::Reduce

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuerySteps.cpp, строка 220 · function

```
void Metasound::FReduceRegistrationEventsToCurrentStatus::Reduce(const FFrontendQueryKey & InKey,FFrontendQueryPartition & InOutEntries) const
```

AST · строки 220–309

```
222 Объявляет — using namespace Frontend;
225 Операция — struct FTransactionStats { int32 Num = 0; const FFrontendQueryEntry* MostRecent = nullptr; void Update(const FFrontendQueryEntry& InEntry) { Num++; if (nullptr == MostRecent) { MostRecent = &InEntry; } else { if (FReduceRegistrationEventsToCurrentStatus::GetTransactionTimestamp(InEntry) > FReduceRegistrationEventsToCurrentStatus::GetTransactionTimestamp(*MostRecent)) { MostRecent = &InEntry; } } } }
248 Объявляет — FTransactionStats NodeRegistrationStats;
249 Объявляет — FTransactionStats NodeUnregistrationStats;
250 Объявляет — FTransactionStats MigrationRegistrationStats;
251 Объявляет — FTransactionStats MigrationUnregistrationStats;
253 Перебор — for (const FFrontendQueryEntry& Entry : InOutEntries)
255   Объявляет — const FNodeClassRegistryTransaction& Transaction = Entry.Value.Get<FNodeClassRegistryTransaction>();
256   Выбор ветви — switch (Transaction.GetTransactionType())
258     Ветка FNodeClassRegistryTransaction::ETransactionType::NodeRegistration
259       Вызывает NodeRegistrationStats.Update(Entry)
260       Выходит из ближайшего цикла или switch — break;
262     Ветка FNodeClassRegistryTransaction::ETransactionType::NodeUnregistration
263       Вызывает NodeUnregistrationStats.Update(Entry)
264       Выходит из ближайшего цикла или switch — break;
266     Ветка FNodeClassRegistryTransaction::ETransactionType::NodeMigrationRegistration
267       Вызывает MigrationRegistrationStats.Update(Entry)
268       Выходит из ближайшего цикла или switch — break;
270     Ветка FNodeClassRegistryTransaction::ETransactionType::NodeMigrationUnregistration
271       Вызывает MigrationUnregistrationStats.Update(Entry)
272       Выходит из ближайшего цикла или switch — break;
274     Ветка default
276       Вызывает checkNoEntry()
282 Объявляет — FFrontendQueryPartition RemainingEntries;
283 Если (NodeRegistrationStats.Num > NodeUnregistrationStats.Num)
286   Вызывает RemainingEntries.Add(*NodeRegistrationStats.MostRecent)
288 Иначе
292   Если (NodeUnregistrationStats.Num > NodeRegistrationStats.Num)
294     Вызывает RemainingEntries.Add(*NodeUnregistrationStats.MostRecent)
298   Если (MigrationRegistrationStats.Num > MigrationUnregistrationStats.Num)
300     Вызывает RemainingEntries.Add(*MigrationRegistrationStats.MostRecent)
302   Иначе
302     Если (MigrationUnregistrationStats.Num > MigrationRegistrationStats.Num)
304       Вызывает RemainingEntries.Add(*MigrationUnregistrationStats.MostRecent)
308 Записывает в InOutEntries значение MoveTemp(RemainingEntries)
```

<a id="sym-685757"></a>

## Metasound::FReduceRegistrationEventsToCurrentStatus::Reduce::FTransactionStats::Update

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuerySteps.cpp, строка 230 · function

```
void Metasound::FReduceRegistrationEventsToCurrentStatus::Reduce::FTransactionStats::Update(const FFrontendQueryEntry & InEntry)
```

AST · строки 230–244

```
232 Операция — Num++
233 Если (nullptr == MostRecent)
235   Записывает в MostRecent значение &InEntry
237 Иначе
239   Если (FReduceRegistrationEventsToCurrentStatus::GetTransactionTimestamp(InEntry) > FReduceRegistrationEventsToCurrentStatus::GetTransactionTimestamp(*MostRecent))
241     Записывает в MostRecent значение &InEntry
```

<a id="sym-685758"></a>

## Metasound::FReduceRegistrationEventsToCurrentStatus::GetTransactionTimestamp

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuerySteps.cpp, строка 311 · function

```
FReduceRegistrationEventsToCurrentStatus::FTimeType Metasound::FReduceRegistrationEventsToCurrentStatus::GetTransactionTimestamp(const FFrontendQueryEntry & InEntry)
```

AST · строки 311–320

```
313 Объявляет — using namespace Frontend;
315 Если (ensure(InEntry.Value.IsType<FNodeClassRegistryTransaction>()))
317   Возвращает InEntry.Value.Get<FNodeClassRegistryTransaction>().GetTimestamp()
319 Возвращает 0
```

<a id="sym-685759"></a>

## Metasound::FReduceRegistrationEventsToCurrentStatus::IsValidTransactionOfType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuerySteps.cpp, строка 322 · function

```
bool Metasound::FReduceRegistrationEventsToCurrentStatus::IsValidTransactionOfType(Frontend::FNodeClassRegistryTransaction::ETransactionType InType,const FFrontendQueryEntry * InEntry)
```

AST · строки 322–334

```
324 Объявляет — using namespace Frontend;
326 Если (nullptr != InEntry)
328   Если (InEntry->Value.IsType<FNodeClassRegistryTransaction>())
330     Возвращает InEntry->Value.Get<FNodeClassRegistryTransaction>().GetTransactionType() == InType
333 Возвращает false
```

<a id="sym-685760"></a>

## Metasound::FTransformAssetRegistrationEventsToClassInfo::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuerySteps.cpp, строка 336 · function

```
void Metasound::FTransformAssetRegistrationEventsToClassInfo::Transform(FFrontendQueryEntry::FValue & InValue) const
```

AST · строки 336–359

```
338 Объявляет — using namespace Frontend;
340 Объявляет — FMetaSoundClassInfo ClassInfo(EMetasoundFrontendClassType::Invalid);
342 Если (ensure(InValue.IsType<FAssetManagerTransaction>()))
344   Объявляет — const FAssetManagerTransaction& Transaction = InValue.Get<FAssetManagerTransaction>();
346   Если (Transaction.GetTransactionType() == Frontend::FAssetManagerTransaction::ETransactionType::AssetRegistration)
350     Объявляет — TArray<FMetaSoundClassInfo>ClassInfos = IMetaSoundAssetManager::GetChecked() .FindRegisteredClassInfo(FMetaSoundAssetKey(Transaction.GetNodeRegistryKey()));
352     Если (!ClassInfos.IsEmpty())
354       Записывает в ClassInfo значение ClassInfos.Last()
358 Вызывает InValue.Set<FMetaSoundClassInfo>(MoveTemp(ClassInfo))
```

<a id="sym-685761"></a>

## Metasound::FTransformNodeClassRegistrationEventsToClassInfo::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuerySteps.cpp, строка 361 · function

```
void Metasound::FTransformNodeClassRegistrationEventsToClassInfo::Transform(FFrontendQueryEntry::FValue & InValue) const
```

AST · строки 361–381

```
363 Объявляет — using namespace Frontend;
365 Объявляет — FMetaSoundClassInfo ClassInfo(EMetasoundFrontendClassType::Invalid);
367 Если (ensure(InValue.IsType<FNodeClassRegistryTransaction>()))
369   Объявляет — const FNodeClassRegistryTransaction& Transaction = InValue.Get<FNodeClassRegistryTransaction>();
371   Если (Transaction.GetTransactionType() == Frontend::FNodeClassRegistryTransaction::ETransactionType::NodeRegistration)
375     Объявляет — FMetasoundFrontendClass Class;
376     Вызывает FMetasoundFrontendRegistryContainer::Get()->FindFrontendClassFromRegistered(Transaction.GetNodeRegistryKey(), Class)
377     Записывает в ClassInfo значение FMetaSoundClassInfo(Class)
380 Вызывает InValue.Set<FMetaSoundClassInfo>(MoveTemp(ClassInfo))
```

<a id="sym-685762"></a>

## Metasound::FFilterClassesByInputVertexDataType::FFilterClassesByInputVertexDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuerySteps.cpp, строка 383 · function

```
Metasound::FFilterClassesByInputVertexDataType::FFilterClassesByInputVertexDataType(const FName & InTypeName)
```

AST · строки 383–386

```
384 Инициализирует — : InputVertexTypeName(InTypeName)
385 Пустое тело функции.
```

<a id="sym-685763"></a>

## Metasound::FFilterClassesByInputVertexDataType::Filter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuerySteps.cpp, строка 388 · function

```
bool Metasound::FFilterClassesByInputVertexDataType::Filter(const FFrontendQueryEntry & InEntry) const
```

AST · строки 388–403

```
390 Ветка препроцессора — #if WITH_EDITORONLY_DATA
391   Объявляет — using namespace Frontend;
392   Вызывает check(InEntry.Value.IsType<FMetaSoundClassInfo>())
394   Возвращает InEntry.Value.Get<FMetaSoundClassInfo>().InterfaceInfo.Inputs.ContainsByPredicate( [this](const FMetaSoundClassVertexInfo& VertexInfo) { return VertexInfo.TypeName == InputVertexTypeName; } )
400   Ветка препроцессора — #else
401     Возвращает false
```

<a id="sym-685764"></a>

## Metasound::FFilterClassesByInputVertexDataType::Filter::__anonc2287c370302

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuerySteps.cpp, строка 396 · function

```
Metasound::FFilterClassesByInputVertexDataType::Filter::__anonc2287c370302(const FMetaSoundClassVertexInfo& VertexInfo)
```

Лямбда AST · строки 396–398

```
395 Захват лямбды — [this]
397 Возвращает VertexInfo.TypeName == InputVertexTypeName
```

<a id="sym-685765"></a>

## Metasound::FFilterClassesByOutputVertexDataType::FFilterClassesByOutputVertexDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuerySteps.cpp, строка 405 · function

```
Metasound::FFilterClassesByOutputVertexDataType::FFilterClassesByOutputVertexDataType(const FName & InTypeName)
```

AST · строки 405–408

```
406 Инициализирует — : OutputVertexTypeName(InTypeName)
407 Пустое тело функции.
```

<a id="sym-685766"></a>

## Metasound::FFilterClassesByOutputVertexDataType::Filter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuerySteps.cpp, строка 410 · function

```
bool Metasound::FFilterClassesByOutputVertexDataType::Filter(const FFrontendQueryEntry & InEntry) const
```

AST · строки 410–425

```
412 Ветка препроцессора — #if WITH_EDITORONLY_DATA
413   Объявляет — using namespace Frontend;
414   Вызывает check(InEntry.Value.IsType<FMetaSoundClassInfo>())
416   Возвращает InEntry.Value.Get<FMetaSoundClassInfo>().InterfaceInfo.Outputs.ContainsByPredicate( [this](const FMetaSoundClassVertexInfo& VertexInfo) { return VertexInfo.TypeName == OutputVertexTypeName; } )
422   Ветка препроцессора — #else
423     Возвращает false
```

<a id="sym-685767"></a>

## Metasound::FFilterClassesByOutputVertexDataType::Filter::__anonc2287c370402

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuerySteps.cpp, строка 418 · function

```
Metasound::FFilterClassesByOutputVertexDataType::Filter::__anonc2287c370402(const FMetaSoundClassVertexInfo& VertexInfo)
```

Лямбда AST · строки 418–420

```
417 Захват лямбды — [this]
419 Возвращает VertexInfo.TypeName == OutputVertexTypeName
```

<a id="sym-685768"></a>

## Metasound::FMapClassesToClassName::Map

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuerySteps.cpp, строка 427 · function

```
FFrontendQueryKey Metasound::FMapClassesToClassName::Map(const FFrontendQueryEntry & InEntry) const
```

AST · строки 427–432

```
429 Объявляет — using namespace Frontend;
431 Возвращает FFrontendQueryKey(InEntry.Value.Get<FMetaSoundClassInfo>().ClassName.GetFullName())
```

<a id="sym-685769"></a>

## Metasound::FFilterClassesByClassID::FFilterClassesByClassID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuerySteps.cpp, строка 434 · function

```
Metasound::FFilterClassesByClassID::FFilterClassesByClassID(const FGuid InClassID)
```

AST · строки 434–437

```
435 Инициализирует — : ClassID(InClassID)
436 Пустое тело функции.
```

<a id="sym-685770"></a>

## Metasound::FFilterClassesByClassID::Filter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuerySteps.cpp, строка 439 · function

```
bool Metasound::FFilterClassesByClassID::Filter(const FFrontendQueryEntry & InEntry) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 439–442

```
441 Возвращает false
```

<a id="sym-685771"></a>

## Metasound::FMapToFullClassName::Map

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuerySteps.cpp, строка 444 · function

```
FFrontendQueryKey Metasound::FMapToFullClassName::Map(const FFrontendQueryEntry & InEntry) const
```

AST · строки 444–450

```
446 Объявляет — using namespace Frontend;
448 Объявляет — const FMetaSoundClassInfo& ClassInfo = InEntry.Value.Get<FMetaSoundClassInfo>();
449 Возвращает FFrontendQueryKey(ClassInfo.ClassName.GetFullName())
```

<a id="sym-685772"></a>

## Metasound::FReduceClassesToHighestVersion::Reduce

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuerySteps.cpp, строка 452 · function

```
void Metasound::FReduceClassesToHighestVersion::Reduce(const FFrontendQueryKey & InKey,FFrontendQueryPartition & InOutEntries) const
```

AST · строки 452–476

```
454 Объявляет — using namespace Frontend;
456 Объявляет — FFrontendQueryEntry* HighestVersionEntry = nullptr;
457 Объявляет — FMetasoundFrontendVersionNumber HighestVersion;
459 Перебор — for (FFrontendQueryEntry& Entry : InOutEntries)
461   Объявляет — const FMetasoundFrontendVersionNumber& Version = Entry.Value.Get<FMetaSoundClassInfo>().Version;
463   Если (!HighestVersionEntry || HighestVersion < Version)
465     Записывает в HighestVersionEntry значение &Entry
466     Записывает в HighestVersion значение Version
470 Если (HighestVersionEntry)
472   Объявляет — FFrontendQueryEntry Entry = *HighestVersionEntry;
473   Вызывает InOutEntries.Reset()
474   Вызывает InOutEntries.Add(Entry)
```

<a id="sym-685773"></a>

## Metasound::FSortClassesByVersion::Sort

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendQuerySteps.cpp, строка 478 · function

```
bool Metasound::FSortClassesByVersion::Sort(const FFrontendQueryEntry & InEntryLHS,const FFrontendQueryEntry & InEntryRHS) const
```

AST · строки 478–483

```
480 Объявляет — const FMetasoundFrontendVersionNumber& VersionLHS = InEntryLHS.Value.Get<Frontend::FMetaSoundClassInfo>().Version;
481 Объявляет — const FMetasoundFrontendVersionNumber& VersionRHS = InEntryRHS.Value.Get<Frontend::FMetaSoundClassInfo>().Version;
482 Возвращает VersionLHS > VersionRHS
```

<a id="sym-685774"></a>

## Metasound::Frontend::NodeClassInfoPrivate::__anon9264bcd40102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryKey.cpp, строка 10 · function

```
Metasound::Frontend::NodeClassInfoPrivate::__anon9264bcd40102(const FMetasoundFrontendVertex& Vertex)
```

Лямбда AST · строки 10–10

```
10 Захват лямбды — []
10 Возвращает Vertex.TypeName
```

<a id="sym-685775"></a>

## Metasound::Frontend::FNodeClassInfo::FNodeClassInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryKey.cpp, строка 13 · function

```
Metasound::Frontend::FNodeClassInfo::FNodeClassInfo()
```

Границы Ctags · строки 13–24

```
23 Пустое тело функции.
```

<a id="sym-685776"></a>

## Metasound::Frontend::FNodeClassInfo::FNodeClassInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryKey.cpp, строка 26 · function

```
Metasound::Frontend::FNodeClassInfo::FNodeClassInfo(const FMetasoundFrontendClassMetadata & InMetadata)
```

AST · строки 26–40

```
28 Инициализирует — : ClassName(InMetadata.GetClassName()) , Type(InMetadata.GetType()) , AssetClassID(FGuid(InMetadata.GetClassName().Name.ToString())) , AssetPath() , Version(InMetadata.GetVersion()) #if WITH_EDITORONLY_DATA , InputTypes() , OutputTypes() , bIsPreset(false)
39 Пустое тело функции.
```

<a id="sym-685777"></a>

## Metasound::Frontend::FNodeClassInfo::FNodeClassInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryKey.cpp, строка 42 · function

```
Metasound::Frontend::FNodeClassInfo::FNodeClassInfo(const FMetasoundFrontendGraphClass & InClass)
```

AST · строки 42–56

```
44 Инициализирует — : ClassName(InClass.Metadata.GetClassName()) , Type(EMetasoundFrontendClassType::External) // Overridden as it is considered the same as an external class in registries , AssetClassID(FGuid(ClassName.Name.ToString())) , AssetPath() , Version(InClass.Metadata.GetVersion()) #if WITH_EDITORONLY_DATA , InputTypes() , OutputTypes() , bIsPreset(false)
55 Пустое тело функции.
```

<a id="sym-685778"></a>

## Metasound::Frontend::FNodeClassInfo::FNodeClassInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryKey.cpp, строка 58 · function

```
Metasound::Frontend::FNodeClassInfo::FNodeClassInfo(const FMetasoundFrontendGraphClass & InClass,const FTopLevelAssetPath & InAssetPath)
```

AST · строки 58–72

```
60 Инициализирует — : ClassName(InClass.Metadata.GetClassName()) , Type(EMetasoundFrontendClassType::External) // Overridden as it is considered the same as an external class in registries , AssetClassID(FGuid(ClassName.Name.ToString())) , AssetPath(InAssetPath) , Version(InClass.Metadata.GetVersion()) #if WITH_EDITORONLY_DATA , InputTypes() , OutputTypes() , bIsPreset(false)
71 Пустое тело функции.
```

<a id="sym-685779"></a>

## Metasound::Frontend::FNodeClassInfo::FNodeClassInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryKey.cpp, строка 74 · function

```
Metasound::Frontend::FNodeClassInfo::FNodeClassInfo(const FNodeClassInfo & Other)
```

AST · строки 74–88

```
76 Инициализирует — : ClassName(Other.ClassName) , Type(Other.Type) , AssetClassID(Other.AssetClassID) , AssetPath(Other.AssetPath) , Version(Other.Version) #if WITH_EDITORONLY_DATA , InputTypes(Other.InputTypes) , OutputTypes(Other.OutputTypes) , bIsPreset(Other.bIsPreset)
87 Пустое тело функции.
```

<a id="sym-685780"></a>

## Metasound::Frontend::FNodeClassInfo::FNodeClassInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryKey.cpp, строка 90 · function

```
Metasound::Frontend::FNodeClassInfo::FNodeClassInfo(FNodeClassInfo && Other)
```

AST · строки 90–104

```
92 Инициализирует — : ClassName(MoveTemp(Other.ClassName)) , Type(Other.Type) , AssetClassID(MoveTemp(Other.AssetClassID)) , AssetPath(MoveTemp(Other.AssetPath)) , Version(MoveTemp(Other.Version)) #if WITH_EDITORONLY_DATA , InputTypes(MoveTemp(Other.InputTypes)) , OutputTypes(MoveTemp(Other.OutputTypes)) , bIsPreset(Other.bIsPreset)
103 Пустое тело функции.
```

<a id="sym-685781"></a>

## Metasound::Frontend::FNodeClassInfo::operator =

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryKey.cpp, строка 106 · function

```
FNodeClassInfo & Metasound::Frontend::FNodeClassInfo::operator =(const FNodeClassInfo & Other)
```

Границы Ctags с фрагментами · строки 106–123

```
108 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ClassName = Other.ClassName;
110 Записывает в Type значение Other.Type
111 Записывает в AssetClassID значение Other.AssetClassID
112 Записывает в AssetPath значение Other.AssetPath
113 Записывает в Version значение Other.Version
115 Ветка препроцессора — #if WITH_EDITORONLY_DATA
116   Записывает в InputTypes значение Other.InputTypes
117   Записывает в OutputTypes значение Other.OutputTypes
118   Записывает в bIsPreset значение Other.bIsPreset
120 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return *this;
```

<a id="sym-685782"></a>

## Metasound::Frontend::FNodeClassInfo::operator =

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryKey.cpp, строка 125 · function

```
FNodeClassInfo & Metasound::Frontend::FNodeClassInfo::operator =(FNodeClassInfo && Other)
```

Границы Ctags с фрагментами · строки 125–141

```
127 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ClassName = MoveTemp(Other.ClassName);
129 Записывает в Type значение Other.Type
130 Записывает в AssetClassID значение MoveTemp(Other.AssetClassID)
131 Записывает в AssetPath значение MoveTemp(Other.AssetPath)
132 Записывает в Version значение MoveTemp(Other.Version)
133 Ветка препроцессора — #if WITH_EDITORONLY_DATA
134   Записывает в InputTypes значение MoveTemp(Other.InputTypes)
135   Записывает в OutputTypes значение MoveTemp(Other.OutputTypes)
136   Записывает в bIsPreset значение Other.bIsPreset
138 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return *this;
```

<a id="sym-685783"></a>

## Metasound::Frontend::FNodeClassRegistryKey::FNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryKey.cpp, строка 143 · function

```
Metasound::Frontend::FNodeClassRegistryKey::FNodeClassRegistryKey(EMetasoundFrontendClassType InType,const FMetasoundFrontendClassName & InClassName,int32 InMajorVersion,int32 InMinorVersion)
```

AST · строки 143–148

```
144 Инициализирует — : Type(InType) , ClassName(InClassName) , Version({ InMajorVersion, InMinorVersion })
147 Пустое тело функции.
```

<a id="sym-685784"></a>

## Metasound::Frontend::FNodeClassRegistryKey::FNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryKey.cpp, строка 150 · function

```
Metasound::Frontend::FNodeClassRegistryKey::FNodeClassRegistryKey(EMetasoundFrontendClassType InType,const FMetasoundFrontendClassName & InClassName,const FMetasoundFrontendVersionNumber & InVersion)
```

AST · строки 150–155

```
151 Инициализирует — : Type(InType) , ClassName(InClassName) , Version(InVersion)
154 Пустое тело функции.
```

<a id="sym-685785"></a>

## Metasound::Frontend::FNodeClassRegistryKey::FNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryKey.cpp, строка 157 · function

```
Metasound::Frontend::FNodeClassRegistryKey::FNodeClassRegistryKey(const FNodeClassMetadata & InNodeMetadata)
```

AST · строки 157–162

```
158 Инициализирует — : Type(EMetasoundFrontendClassType::External) // Overridden as it is considered the same as an external class in registries , ClassName(InNodeMetadata.ClassName) , Version({ InNodeMetadata.MajorVersion, InNodeMetadata.MinorVersion })
161 Пустое тело функции.
```

<a id="sym-685786"></a>

## Metasound::Frontend::FNodeClassRegistryKey::FNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryKey.cpp, строка 164 · function

```
Metasound::Frontend::FNodeClassRegistryKey::FNodeClassRegistryKey(const FMetasoundFrontendClassMetadata & InNodeMetadata)
```

AST · строки 164–170

```
165 Инициализирует — : Type(InNodeMetadata.GetType()) , ClassName(InNodeMetadata.GetClassName()) , Version(InNodeMetadata.GetVersion())
169 Вызывает checkf(InNodeMetadata.GetType() != EMetasoundFrontendClassType::Graph, TEXT("Cannot create key from 'graph' type. Likely meant to use FNodeClassRegistryKey ctor that is provided FMetasoundFrontendGraphClass"))
```

<a id="sym-685787"></a>

## Metasound::Frontend::FNodeClassRegistryKey::FNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryKey.cpp, строка 172 · function

```
Metasound::Frontend::FNodeClassRegistryKey::FNodeClassRegistryKey(const FMetasoundFrontendGraphClass & InGraphClass)
```

AST · строки 172–177

```
173 Инициализирует — : Type(EMetasoundFrontendClassType::External) // Type overridden as all graphs are considered the same as an external class in the registry , ClassName(InGraphClass.Metadata.GetClassName()) , Version(InGraphClass.Metadata.GetVersion())
176 Пустое тело функции.
```

<a id="sym-685788"></a>

## Metasound::Frontend::FNodeClassRegistryKey::FNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryKey.cpp, строка 179 · function

```
Metasound::Frontend::FNodeClassRegistryKey::FNodeClassRegistryKey(const FNodeClassInfo & InClassInfo)
```

AST · строки 179–185

```
180 Инициализирует — : Type(InClassInfo.Type) , ClassName(InClassInfo.ClassName) , Version(InClassInfo.Version)
184 Вызывает checkf(InClassInfo.Type != EMetasoundFrontendClassType::Graph, TEXT("Cannot create key from 'graph' type. Likely meant to use FNodeClassRegistryKey ctor that is provided FMetasoundFrontendGraphClass"))
```

<a id="sym-685789"></a>

## Metasound::Frontend::FNodeClassRegistryKey::FNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryKey.cpp, строка 187 · function

```
Metasound::Frontend::FNodeClassRegistryKey::FNodeClassRegistryKey(const FMetaSoundAssetKey & AssetKey)
```

AST · строки 187–192

```
188 Инициализирует — : Type(EMetasoundFrontendClassType::External) , ClassName(AssetKey.ClassName) , Version(AssetKey.Version)
191 Пустое тело функции.
```

<a id="sym-685790"></a>

## Metasound::Frontend::FNodeClassRegistryKey::GetInvalid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryKey.cpp, строка 194 · function

```
const FNodeClassRegistryKey & Metasound::Frontend::FNodeClassRegistryKey::GetInvalid()
```

Границы Ctags · строки 194–198

```
196 Объявляет — static const FNodeClassRegistryKey InvalidKey;
197 Возвращает InvalidKey
```

<a id="sym-685791"></a>

## Metasound::Frontend::FNodeClassRegistryKey::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryKey.cpp, строка 200 · function

```
bool Metasound::Frontend::FNodeClassRegistryKey::IsValid() const
```

AST · строки 200–203

```
202 Возвращает Type != EMetasoundFrontendClassType::Invalid && ClassName.IsValid() && Version.IsValid()
```

<a id="sym-685792"></a>

## Metasound::Frontend::FNodeClassRegistryKey::Reset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryKey.cpp, строка 205 · function

```
void Metasound::Frontend::FNodeClassRegistryKey::Reset()
```

AST · строки 205–210

```
207 Записывает в Type значение EMetasoundFrontendClassType::Invalid
208 Записывает в ClassName значение { }
209 Записывает в Version значение { }
```

<a id="sym-685793"></a>

## Metasound::Frontend::FNodeClassRegistryKey::ToString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryKey.cpp, строка 212 · function

```
FString Metasound::Frontend::FNodeClassRegistryKey::ToString() const
```

AST · строки 212–223

```
214 Объявляет — TStringBuilder<128> KeyStringBuilder;
215 Вызывает KeyStringBuilder.Append(LexToString(Type))
216 Вызывает KeyStringBuilder.AppendChar('_')
217 Вызывает KeyStringBuilder.Append(ClassName.ToString())
218 Вызывает KeyStringBuilder.AppendChar('_')
219 Вызывает KeyStringBuilder.Append(FString::FromInt(Version.Major))
220 Вызывает KeyStringBuilder.AppendChar('.')
221 Вызывает KeyStringBuilder.Append(FString::FromInt(Version.Minor))
222 Возвращает KeyStringBuilder.ToString()
```

<a id="sym-685794"></a>

## Metasound::Frontend::FNodeClassRegistryKey::ToString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryKey.cpp, строка 225 · function

```
FString Metasound::Frontend::FNodeClassRegistryKey::ToString(const FString & InScopeHeader) const
```

AST · строки 225–236

```
227 Вызывает checkf(InScopeHeader.Len() < 128, TEXT("Scope text is limited to 128 characters"))
229 Объявляет — TStringBuilder<256> Builder;
231 Вызывает Builder.Append(InScopeHeader)
232 Вызывает Builder.Append(TEXT(" ["))
233 Вызывает Builder.Append(ToString())
234 Вызывает Builder.Append(TEXT(" ]"))
235 Возвращает Builder.ToString()
```

<a id="sym-685795"></a>

## Metasound::Frontend::FNodeClassRegistryKey::Parse

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryKey.cpp, строка 238 · function

```
bool Metasound::Frontend::FNodeClassRegistryKey::Parse(const FString & InKeyString,FNodeClassRegistryKey & OutKey)
```

AST · строки 238–266

```
240 Объявляет — TArray<FString> Tokens;
241 Вызывает InKeyString.ParseIntoArray(Tokens, TEXT("_"))
242 Если (Tokens.Num() == 3)
244   Объявляет — EMetasoundFrontendClassType Type;
245   Если (Metasound::Frontend::StringToClassType(Tokens[0], Type))
247     Объявляет — FMetasoundFrontendClassName ClassName;
248     Если (FMetasoundFrontendClassName::Parse(Tokens[1], ClassName))
250       Объявляет — FMetasoundFrontendVersionNumber Version;
251       Объявляет — FString MajorVersionString;
252       Объявляет — FString MinorVersionString;
253       Если (Tokens[2].Split(TEXT("."), &MajorVersionString, &MinorVersionString))
255         Записывает в Version.Major значение FCString::Atoi(*MajorVersionString)
256         Записывает в Version.Minor значение FCString::Atoi(*MinorVersionString)
258         Записывает в OutKey значение FNodeClassRegistryKey(Type, ClassName, Version.Major, Version.Minor)
259         Возвращает true
265 Возвращает false
```

<a id="sym-685796"></a>

## Metasound::Frontend::FGraphClassRegistryKey::ToString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryKey.cpp, строка 268 · function

```
FString Metasound::Frontend::FGraphClassRegistryKey::ToString() const
```

AST · строки 268–280

```
270 Объявляет — TStringBuilder<256> Builder;
271 Вызывает Builder.Append(NodeKey.ToString())
272 Вызывает Builder.Append(TEXT(", "))
273 Вызывает Builder.Append(AssetPath.GetPackageName().ToString())
274 Вызывает Builder.Append(TEXT("/"))
275 Вызывает Builder.Append(AssetPath.GetAssetName().ToString())
276 Вызывает Builder.Append(TEXT(", "))
277 Вызывает Builder.Append(::LexToString(ObjectID))
279 Возвращает Builder.ToString()
```

<a id="sym-685797"></a>

## Metasound::Frontend::FGraphClassRegistryKey::ToString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryKey.cpp, строка 282 · function

```
FString Metasound::Frontend::FGraphClassRegistryKey::ToString(const FString & InScopeHeader) const
```

AST · строки 282–290

```
284 Объявляет — TStringBuilder<512> Builder;
285 Вызывает Builder.Append(InScopeHeader)
286 Вызывает Builder.Append(TEXT(" ["))
287 Вызывает Builder.Append(ToString())
288 Вызывает Builder.Append(TEXT(" ]"))
289 Возвращает Builder.ToString()
```

<a id="sym-685798"></a>

## Metasound::Frontend::FGraphClassRegistryKey::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryKey.cpp, строка 292 · function

```
bool Metasound::Frontend::FGraphClassRegistryKey::IsValid() const
```

AST · строки 292–295

```
294 Возвращает NodeKey.IsValid() && AssetPath.IsValid() && (ObjectID != (uint32)INDEX_NONE)
```

<a id="sym-685799"></a>

## Metasound::Frontend::TTransactionBuffer::TTransactionBuffer

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryTransaction.h, строка 31 · function

```
Metasound::Frontend::TTransactionBuffer::TTransactionBuffer()
```

AST · строки 31–35

```
32 Инициализирует — : NumRemovedTransactions(0) , CurrentReaderHandle(0)
34 Пустое тело функции.
```

<a id="sym-685800"></a>

## Metasound::Frontend::TTransactionBuffer::AddTransaction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryTransaction.h, строка 40 · function

```
int32 Metasound::Frontend::TTransactionBuffer::AddTransaction(TransactionType && InRegistryTransaction)
```

AST · строки 40–47

```
42 Объявляет — FScopeLock Lock(&RegistryTransactionMutex);
44 Вызывает TransactionHistory.Add(MoveTemp(InRegistryTransaction))
45 Возвращает TransactionHistory.Num() + NumRemovedTransactions
```

<a id="sym-685801"></a>

## Metasound::Frontend::TTransactionBuffer::CreateReader

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryTransaction.h, строка 50 · function

```
FTransactionReaderHandle Metasound::Frontend::TTransactionBuffer::CreateReader()
```

AST · строки 50–59

```
52 Объявляет — FScopeLock Lock(&RegistryTransactionMutex);
54 Объявляет — FTransactionReaderHandle NewReaderHandle = CurrentReaderHandle;
55 Операция — CurrentReaderHandle++
56 Вызывает ReaderPositions.Add(NewReaderHandle, NumRemovedTransactions)
57 Возвращает NewReaderHandle
```

<a id="sym-685802"></a>

## Metasound::Frontend::TTransactionBuffer::DuplicateReader

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryTransaction.h, строка 63 · function

```
FTransactionReaderHandle Metasound::Frontend::TTransactionBuffer::DuplicateReader(FTransactionReaderHandle InReaderHandle)
```

AST · строки 63–78

```
65 Объявляет — FScopeLock Lock(&RegistryTransactionMutex);
67 Объявляет — int32 Position = NumRemovedTransactions;
68 Если (int32* ExistingReaderPosition = ReaderPositions.Find(InReaderHandle))
70   Записывает в Position значение *ExistingReaderPosition
73 Объявляет — FTransactionReaderHandle NewReaderHandle = CurrentReaderHandle;
74 Операция — CurrentReaderHandle++
75 Вызывает ReaderPositions.Add(NewReaderHandle, Position)
76 Возвращает NewReaderHandle
```

<a id="sym-685803"></a>

## Metasound::Frontend::TTransactionBuffer::DestroyReader

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryTransaction.h, строка 81 · function

```
void Metasound::Frontend::TTransactionBuffer::DestroyReader(FTransactionReaderHandle ReaderHandle)
```

AST · строки 81–88

```
83 Объявляет — FScopeLock Lock(&RegistryTransactionMutex);
85 Вызывает ReaderPositions.Remove(ReaderHandle)
86 Вызывает RemoveTransactionsStreamedToAllReaders()
```

<a id="sym-685804"></a>

## Metasound::Frontend::TTransactionBuffer::StreamTransactions

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryTransaction.h, строка 97 · function

```
void Metasound::Frontend::TTransactionBuffer::StreamTransactions(FTransactionReaderHandle InReaderHandle,CallableType InCallable)
```

AST · строки 97–121

```
99 Объявляет — FScopeLock Lock(&RegistryTransactionMutex);
101 Если (ensure(ReaderPositions.Contains(InReaderHandle)))
103   Объявляет — int32 Start = ReaderPositions[InReaderHandle] - NumRemovedTransactions;
104   Если (Start < 0)
106     Вызывает UE_LOGF(LogMetaSound, Warning, "Missed transactions in transaction stream. MetaSound registries may be incorrect")
107     Записывает в Start значение 0
110   Объявляет — const int32 OutNum = TransactionHistory.Num() - Start;
111   Если (OutNum > 0)
113     Объявляет — TArrayView<const TransactionType> TransactionView = MakeArrayView(&TransactionHistory[Start], OutNum);
114     Вызывает Algo::ForEach(TransactionView, InCallable)
115     Обновляет ReaderPositions[InReaderHandle] операцией += с OutNum
117     Вызывает RemoveTransactionsStreamedToAllReaders()
```

<a id="sym-685805"></a>

## Metasound::Frontend::TTransactionBuffer::RemoveTransactionsStreamedToAllReaders

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryTransaction.h, строка 126 · function

```
void Metasound::Frontend::TTransactionBuffer::RemoveTransactionsStreamedToAllReaders()
```

AST · строки 126–146

```
128 Если (0 != MetaSoundFrontendDiscardStreamedRegistryTransactionsCVar)
130   Объявляет — const auto* MinElement = Algo::MinElementBy(ReaderPositions, [](const auto& Pair){return Pair.Value;});
131   Если (nullptr != MinElement)
133     Объявляет — int32 NumToRemove = (MinElement->Value) - NumRemovedTransactions;
134     Если (NumToRemove > 0)
136       Вызывает TransactionHistory.RemoveAt(0, NumToRemove)
137       Обновляет NumRemovedTransactions операцией += с NumToRemove
140   Иначе
140     Если (ReaderPositions.Num() == 0)
142       Обновляет NumRemovedTransactions операцией += с TransactionHistory.Num()
143       Вызывает TransactionHistory.Reset()
```

<a id="sym-685806"></a>

## Metasound::Frontend::TTransactionBuffer::RemoveTransactionsStreamedToAllReaders::__anonb75a18b60102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryTransaction.h, строка 130 · function

```
Metasound::Frontend::TTransactionBuffer::RemoveTransactionsStreamedToAllReaders::__anonb75a18b60102(const auto& Pair)
```

Лямбда AST · строки 130–130

```
130 Захват лямбды — []
130 Возвращает Pair.Value
```

<a id="sym-685807"></a>

## Metasound::Frontend::TTransactionStream::TTransactionStream

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryTransaction.h, строка 163 · function

```
Metasound::Frontend::TTransactionStream::TTransactionStream(TSharedRef<TransactionBufferType,ESPMode::ThreadSafe> InBuffer)
```

AST · строки 163–167

```
164 Инициализирует — : Buffer(InBuffer)
166 Записывает в ReaderHandle значение Buffer->CreateReader()
```

<a id="sym-685808"></a>

## Metasound::Frontend::TTransactionStream::TTransactionStream

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryTransaction.h, строка 169 · function

```
Metasound::Frontend::TTransactionStream::TTransactionStream(const TTransactionStream & InOther)
```

AST · строки 169–173

```
170 Инициализирует — : Buffer(InOther.Buffer)
172 Записывает в ReaderHandle значение Buffer->DuplicateReader(InOther.ReaderHandle)
```

<a id="sym-685809"></a>

## Metasound::Frontend::TTransactionStream::operator =

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryTransaction.h, строка 175 · function

```
TTransactionStream & Metasound::Frontend::TTransactionStream::operator =(const TTransactionStream & InOther)
```

Границы Ctags · строки 175–181

```
177 Вызывает Buffer.RemoveReader(ReaderHandle)
178 Записывает в Buffer значение InOther.Buffer
179 Записывает в ReaderHandle значение Buffer.DuplicateReader(InOther.ReaderHandle)
180 Возвращает *this
```

<a id="sym-685810"></a>

## Metasound::Frontend::TTransactionStream::TTransactionStream

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryTransaction.h, строка 183 · function

```
Metasound::Frontend::TTransactionStream::TTransactionStream(TTransactionStream && InOther)
```

AST · строки 183–188

```
184 Инициализирует — : Buffer(MoveTemp(InOther.Buffer)) , ReaderHandle(InOther.ReaderHandle)
187 Записывает в InOther.ReaderHandle значение -1
```

<a id="sym-685811"></a>

## Metasound::Frontend::TTransactionStream::operator =

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryTransaction.h, строка 190 · function

```
TTransactionStream & Metasound::Frontend::TTransactionStream::operator =(TTransactionStream && InOther)
```

Границы Ctags · строки 190–196

```
192 Записывает в Buffer значение MoveTemp(InOther.Buffer)
193 Записывает в ReaderHandle значение InOther.ReaderHandle
194 Записывает в InOther.ReaderHandle значение -1
195 Возвращает *this
```

<a id="sym-685812"></a>

## Metasound::Frontend::TTransactionStream::~TTransactionStream

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryTransaction.h, строка 198 · function

```
Metasound::Frontend::TTransactionStream::~TTransactionStream()
```

Передаёт управление Buffer->DestroyReader с аргументами ReaderHandle. Сам вызов записан как отдельная инструкция.

AST · строки 198–201

```
200 Вызывает Buffer->DestroyReader(ReaderHandle)
```

<a id="sym-685813"></a>

## Metasound::Frontend::TTransactionStream::Stream

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendRegistryTransaction.h, строка 208 · function

```
void Metasound::Frontend::TTransactionStream::Stream(CallableType Callable)
```

Передаёт управление Buffer->StreamTransactions с аргументами ReaderHandle, Callable. Сам вызов записан как отдельная инструкция.

AST · строки 208–211

```
210 Вызывает Buffer->StreamTransactions(ReaderHandle, Callable)
```

<a id="sym-685814"></a>

## Metasound::Frontend::ISearchEngine::FindClassWithHighestMinorVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngine.cpp, строка 18 · function

```
bool Metasound::Frontend::ISearchEngine::FindClassWithHighestMinorVersion(const FMetasoundFrontendClassName & InName,int32 InMajorVersion,FMetasoundFrontendClass & OutClass)
```

AST · строки 18–29

```
20 Объявляет — FMetaSoundClassInfo ClassInfo;
21 Объявляет — const bool bFound = FindRegisteredClass(InName, InMajorVersion, ClassInfo);
22 Если (bFound)
24   Объявляет — const FNodeClassRegistryKey Key(ClassInfo.ClassType, ClassInfo.ClassName, ClassInfo.Version);
25   Возвращает INodeClassRegistry::Get()->FindFrontendClassFromRegistered(Key, OutClass)
28 Возвращает false
```

<a id="sym-685815"></a>

## Metasound::Frontend::ISearchEngine::FindAllClasses

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngine.cpp, строка 32 · function

```
TArray<FMetasoundFrontendClass> Metasound::Frontend::ISearchEngine::FindAllClasses(bool bInIncludeAllVersions)
```

AST с фрагментами · строки 32–55

```
34 Объявляет — constexpr bool bIncludeUnloadedAssets = false;
36 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const TArray<FMetaSoundClassInfo> AllClasses = FindAllClasses(bInIncludeAllVersions ? ISearchEngine::EResultVersion::All : ISearchEngine::EResultVersion::Highest, bIncludeUnloadedAssets);
41 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS TArray<FMetasoundFrontendClass> ToReturn;
44 Перебор — for (const FMetaSoundClassInfo& ClassInfo : AllClasses)
46   Объявляет — FMetasoundFrontendClass Class;
47   Объявляет — const FNodeClassRegistryKey Key(ClassInfo.ClassType, ClassInfo.ClassName, ClassInfo.Version);
48   Если (INodeClassRegistry::Get()->FindFrontendClassFromRegistered(Key, Class))
50     Вызывает ToReturn.Add(MoveTemp(Class))
54 Возвращает ToReturn
```

<a id="sym-685816"></a>

## Metasound::Frontend::ISearchEngine::FindClassWithHighestVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngine.cpp, строка 57 · function

```
bool Metasound::Frontend::ISearchEngine::FindClassWithHighestVersion(const FMetasoundFrontendClassName & InName,FMetasoundFrontendClass & OutClass)
```

AST · строки 57–68

```
59 Объявляет — FMetaSoundClassInfo ClassInfo;
60 Объявляет — const bool bFound = FindClassWithHighestVersion(InName, ClassInfo);
61 Если (bFound)
63   Объявляет — const FNodeClassRegistryKey Key(ClassInfo.ClassType, ClassInfo.ClassName, ClassInfo.Version);
64   Возвращает INodeClassRegistry::Get()->FindFrontendClassFromRegistered(Key, OutClass)
67 Возвращает false
```

<a id="sym-685817"></a>

## Metasound::Frontend::ISearchEngine::Get

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngine.cpp, строка 71 · function

```
ISearchEngine & Metasound::Frontend::ISearchEngine::Get()
```

Границы Ctags · строки 71–79

```
73 Ветка препроцессора — #if WITH_EDITORONLY_DATA
74   Объявляет — static FSearchEngineEditorOnly SearchEngine;
75   Ветка препроцессора — #else
76     Объявляет — static FSearchEngineCore SearchEngine;
78 Возвращает SearchEngine
```

<a id="sym-685818"></a>

## Metasound::Frontend::SearchEngineQuerySteps::CreateKeyFromFullClassNameAndMajorVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 19 · function

```
FFrontendQueryKey Metasound::Frontend::SearchEngineQuerySteps::CreateKeyFromFullClassNameAndMajorVersion(const FMetasoundFrontendClassName & InClassName,int32 InMajorVersion)
```

AST · строки 19–22

```
21 Возвращает FFrontendQueryKey(FString::Format(TEXT("{0}_v{1}"), { InClassName.ToString(), InMajorVersion }))
```

<a id="sym-685819"></a>

## Metasound::Frontend::SearchEngineQuerySteps::CreateKeyFromUClassPathName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 24 · function

```
FFrontendQueryKey Metasound::Frontend::SearchEngineQuerySteps::CreateKeyFromUClassPathName(const FTopLevelAssetPath & InClassPath)
```

AST · строки 24–27

```
26 Возвращает FFrontendQueryKey(InClassPath.ToString())
```

<a id="sym-685820"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FMapClassToFullClassNameAndMajorVersion::Map

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 29 · function

```
FFrontendQueryKey Metasound::Frontend::SearchEngineQuerySteps::FMapClassToFullClassNameAndMajorVersion::Map(const FFrontendQueryEntry & InEntry) const
```

AST · строки 29–37

```
31 Если (ensure(InEntry.Value.IsType<FMetaSoundClassInfo>()))
33   Объявляет — const FMetaSoundClassInfo& ClassInfo = InEntry.Value.Get<FMetaSoundClassInfo>();
34   Возвращает CreateKeyFromFullClassNameAndMajorVersion(ClassInfo.ClassName, ClassInfo.Version.Major)
36 Возвращает FFrontendQueryKey()
```

<a id="sym-685821"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FInterfaceRegistryTransactionSource::FInterfaceRegistryTransactionSource

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 39 · function

```
Metasound::Frontend::SearchEngineQuerySteps::FInterfaceRegistryTransactionSource::FInterfaceRegistryTransactionSource()
```

AST · строки 39–42

```
40 Инициализирует — : TransactionStream(FInterfaceRegistry::Get().CreateTransactionStream())
41 Пустое тело функции.
```

<a id="sym-685822"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FInterfaceRegistryTransactionSource::Stream

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 44 · function

```
void Metasound::Frontend::SearchEngineQuerySteps::FInterfaceRegistryTransactionSource::Stream(TArray<FFrontendQueryValue> & OutEntries)
```

AST · строки 44–55

```
46 Объявляет — auto AddValue = [&OutEntries](const FInterfaceRegistryTransaction& InTransaction) { OutEntries.Emplace(TInPlaceType<FInterfaceRegistryTransaction>(), InTransaction); };
51 Если (TransactionStream.IsValid())
53   Вызывает TransactionStream->Stream(AddValue)
```

<a id="sym-685823"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FInterfaceRegistryTransactionSource::Stream::__anoncd8d4f270102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 47 · function

```
Metasound::Frontend::SearchEngineQuerySteps::FInterfaceRegistryTransactionSource::Stream::__anoncd8d4f270102(const FInterfaceRegistryTransaction& InTransaction)
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — [&OutEntries]
48 Вызывает OutEntries.Emplace(TInPlaceType<FInterfaceRegistryTransaction>(), InTransaction)
```

<a id="sym-685824"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FMapInterfaceRegistryTransactionsToInterfaceRegistryVersions::Map

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 57 · function

```
FFrontendQueryKey Metasound::Frontend::SearchEngineQuerySteps::FMapInterfaceRegistryTransactionsToInterfaceRegistryVersions::Map(const FFrontendQueryEntry & InEntry) const
```

AST · строки 57–65

```
59 Объявляет — FMetasoundFrontendVersion Version;
60 Если (ensure(InEntry.Value.IsType<FInterfaceRegistryTransaction>()))
62   Записывает в Version значение InEntry.Value.Get<FInterfaceRegistryTransaction>().GetInterfaceVersion()
64 Возвращает FFrontendQueryKey { Version.ToString() }
```

<a id="sym-685825"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FMapInterfaceRegistryTransactionToInterfaceName::Map

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 67 · function

```
FFrontendQueryKey Metasound::Frontend::SearchEngineQuerySteps::FMapInterfaceRegistryTransactionToInterfaceName::Map(const FFrontendQueryEntry & InEntry) const
```

AST · строки 67–74

```
69 Если (ensure(InEntry.Value.IsType<FInterfaceRegistryTransaction>()))
71   Возвращает FFrontendQueryKey { InEntry.Value.Get<FInterfaceRegistryTransaction>().GetInterfaceVersion().Name }
73 Возвращает FFrontendQueryKey()
```

<a id="sym-685826"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FReduceInterfaceRegistryTransactionsToCurrentStatus::Reduce

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 76 · function

```
void Metasound::Frontend::SearchEngineQuerySteps::FReduceInterfaceRegistryTransactionsToCurrentStatus::Reduce(const FFrontendQueryKey & InKey,FFrontendQueryPartition & InOutEntries) const
```

AST · строки 76–92

```
79 Объявляет — const FFrontendQueryEntry* FinalEntry = Algo::MaxElementBy(InOutEntries, GetTransactionTimestamp);
82 Если (IsValidTransactionOfType(FInterfaceRegistryTransaction::ETransactionType::InterfaceRegistration, FinalEntry))
84   Объявляет — FFrontendQueryEntry Entry = *FinalEntry;
85   Вызывает InOutEntries.Reset()
86   Вызывает InOutEntries.Add(Entry)
88 Иначе
90   Вызывает InOutEntries.Reset()
```

<a id="sym-685827"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FReduceInterfaceRegistryTransactionsToCurrentStatus::GetTransactionTimestamp

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 94 · function

```
FInterfaceRegistryTransaction::FTimeType Metasound::Frontend::SearchEngineQuerySteps::FReduceInterfaceRegistryTransactionsToCurrentStatus::GetTransactionTimestamp(const FFrontendQueryEntry & InEntry)
```

AST · строки 94–101

```
96 Если (ensure(InEntry.Value.IsType<FInterfaceRegistryTransaction>()))
98   Возвращает InEntry.Value.Get<FInterfaceRegistryTransaction>().GetTimestamp()
100 Возвращает 0
```

<a id="sym-685828"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FReduceInterfaceRegistryTransactionsToCurrentStatus::IsValidTransactionOfType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 103 · function

```
bool Metasound::Frontend::SearchEngineQuerySteps::FReduceInterfaceRegistryTransactionsToCurrentStatus::IsValidTransactionOfType(FInterfaceRegistryTransaction::ETransactionType InType,const FFrontendQueryEntry * InEntry)
```

AST · строки 103–113

```
105 Если (nullptr != InEntry)
107   Если (InEntry->Value.IsType<FInterfaceRegistryTransaction>())
109     Возвращает InEntry->Value.Get<FInterfaceRegistryTransaction>().GetTransactionType() == InType
112 Возвращает false
```

<a id="sym-685829"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FMapVersionToNameAndMajorVersion::GetKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 115 · function

```
FFrontendQueryKey Metasound::Frontend::SearchEngineQuerySteps::FMapVersionToNameAndMajorVersion::GetKey(const FString & InName,int32 InMajorVersion)
```

AST · строки 115–118

```
117 Возвращает FFrontendQueryKey{FString::Format(TEXT("{0}_{1}"), { InName, InMajorVersion })}
```

<a id="sym-685830"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FMapVersionToNameAndMajorVersion::Map

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 120 · function

```
FFrontendQueryKey Metasound::Frontend::SearchEngineQuerySteps::FMapVersionToNameAndMajorVersion::Map(const FFrontendQueryEntry & InEntry) const
```

AST · строки 120–130

```
122 Объявляет — FString Key;
123 Если (ensure(InEntry.Value.IsType<FMetasoundFrontendVersion>()))
125   Объявляет — const FMetasoundFrontendVersion& InVersion = InEntry.Value.Get<FMetasoundFrontendVersion>();
127   Возвращает FMapVersionToNameAndMajorVersion::GetKey(InVersion.Name.ToString(), InVersion.Number.Major)
129 Возвращает FFrontendQueryKey{Key}
```

<a id="sym-685831"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FReduceToHighestVersion::Reduce

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 132 · function

```
void Metasound::Frontend::SearchEngineQuerySteps::FReduceToHighestVersion::Reduce(const FFrontendQueryKey & InKey,FFrontendQueryPartition & InOutEntries) const
```

AST · строки 132–160

```
134 Объявляет — FFrontendQueryEntry* HighestVersionEntry = nullptr;
135 Объявляет — FMetasoundFrontendVersionNumber HighestVersion = FMetasoundFrontendVersionNumber::GetInvalid();
137 Перебор — for (FFrontendQueryEntry& Entry : InOutEntries)
139   Если (ensure(Entry.Value.IsType<FMetasoundFrontendVersion>()))
141     Объявляет — const FMetasoundFrontendVersionNumber& VersionNumber = Entry.Value.Get<FMetasoundFrontendVersion>().Number;
142     Если (VersionNumber > HighestVersion)
144       Записывает в HighestVersionEntry значение &Entry
145       Записывает в HighestVersion значение VersionNumber
150 Если (HighestVersionEntry)
152   Объявляет — FFrontendQueryEntry Entry = *HighestVersionEntry;
153   Вызывает InOutEntries.Reset()
154   Вызывает InOutEntries.Add(Entry)
156 Иначе
158   Вызывает InOutEntries.Reset()
```

<a id="sym-685832"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FMapUClassToDefaultInterface::Map

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 162 · function

```
TArray<FFrontendQueryKey> Metasound::Frontend::SearchEngineQuerySteps::FMapUClassToDefaultInterface::Map(const FFrontendQueryEntry & InEntry) const
```

AST · строки 162–184

```
164 Объявляет — TArray<FFrontendQueryKey> Keys;
165 Если (const FMetasoundFrontendVersion* InterfaceVersion = InEntry.Value.TryGet<FMetasoundFrontendVersion>())
167   Объявляет — FMetasoundFrontendInterface Interface;
168   Объявляет — const bool bFound = FInterfaceRegistry::Get().FindInterface(*InterfaceVersion, Interface);
169   Если (ensure(bFound))
171     Объявляет — auto IsDefaultInterface = [](const FMetasoundFrontendInterfaceUClassOptions& InOptions) { return InOptions.bIsDefault; };
175     Объявляет — auto GetUClassQueryKey = [](const FMetasoundFrontendInterfaceUClassOptions& InOptions) { return CreateKeyFromUClassPathName(InOptions.ClassPath); };
179     Вызывает Algo::TransformIf(Interface.Metadata.UClassOptions, Keys, IsDefaultInterface, GetUClassQueryKey)
183 Возвращает Keys
```

<a id="sym-685833"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FMapUClassToDefaultInterface::Map::__anoncd8d4f270202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 172 · function

```
Metasound::Frontend::SearchEngineQuerySteps::FMapUClassToDefaultInterface::Map::__anoncd8d4f270202(const FMetasoundFrontendInterfaceUClassOptions& InOptions)
```

Лямбда AST · строки 172–174

```
171 Захват лямбды — []
173 Возвращает InOptions.bIsDefault
```

<a id="sym-685834"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FMapUClassToDefaultInterface::Map::__anoncd8d4f270302

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 176 · function

```
Metasound::Frontend::SearchEngineQuerySteps::FMapUClassToDefaultInterface::Map::__anoncd8d4f270302(const FMetasoundFrontendInterfaceUClassOptions& InOptions)
```

Лямбда AST · строки 176–178

```
175 Захват лямбды — []
177 Возвращает CreateKeyFromUClassPathName(InOptions.ClassPath)
```

<a id="sym-685835"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FRemoveDeprecatedClasses::Filter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 186 · function

```
bool Metasound::Frontend::SearchEngineQuerySteps::FRemoveDeprecatedClasses::Filter(const FFrontendQueryEntry & InEntry) const
```

AST · строки 186–197

```
188 Если (InEntry.Value.IsType<FMetaSoundClassInfo>())
190   Объявляет — const EMetasoundFrontendClassAccessFlags ThisAccessFlags = InEntry.Value.Get<FMetaSoundClassInfo>().AccessFlags;
191   Если (EnumHasAnyFlags(ThisAccessFlags, EMetasoundFrontendClassAccessFlags::Deprecated))
193     Возвращает false
196 Возвращает true
```

<a id="sym-685836"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FMapNodeRegistrationEventsToClassAndMajorVersion::Map

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 202 · function

```
FFrontendQueryKey Metasound::Frontend::SearchEngineQuerySteps::FMapNodeRegistrationEventsToClassAndMajorVersion::Map(const FFrontendQueryEntry & InEntry) const
```

AST · строки 202–213

```
204 Если (InEntry.Value.IsType<FNodeClassRegistryTransaction>())
206   Объявляет — const FNodeClassRegistryKey& RegistryKey = InEntry.Value.Get<FNodeClassRegistryTransaction>().GetNodeRegistryKey();
207   Возвращает CreateKeyFromFullClassNameAndMajorVersion(RegistryKey.ClassName, RegistryKey.Version.Major)
209 Иначе
211   Возвращает FFrontendQueryKey()
```

<a id="sym-685837"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FMapVersionToName::Map

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 216 · function

```
FFrontendQueryKey Metasound::Frontend::SearchEngineQuerySteps::FMapVersionToName::Map(const FFrontendQueryEntry & InEntry) const
```

AST · строки 216–224

```
218 Объявляет — FName Key;
219 Если (ensure(InEntry.Value.IsType<FMetasoundFrontendVersion>()))
221   Записывает в Key значение InEntry.Value.Get<FMetasoundFrontendVersion>().Name
223 Возвращает FFrontendQueryKey { Key }
```

<a id="sym-685838"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FTransformInterfaceRegistryTransactionToInterfaceVersion::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 226 · function

```
void Metasound::Frontend::SearchEngineQuerySteps::FTransformInterfaceRegistryTransactionToInterfaceVersion::Transform(FFrontendQueryEntry::FValue & InValue) const
```

AST · строки 226–234

```
228 Объявляет — FMetasoundFrontendVersion Version;
229 Если (ensure(InValue.IsType<FInterfaceRegistryTransaction>()))
231   Записывает в Version значение InValue.Get<FInterfaceRegistryTransaction>().GetInterfaceVersion()
233 Вызывает InValue.Set<FMetasoundFrontendVersion>(Version)
```

<a id="sym-685839"></a>

## Metasound::Frontend::SearchEngineQuerySteps::BuildArrayOfClassesFromPartition

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 236 · function

```
TArray<FMetaSoundClassInfo> Metasound::Frontend::SearchEngineQuerySteps::BuildArrayOfClassesFromPartition(const FFrontendQueryPartition & InPartition)
```

AST · строки 236–245

```
238 Объявляет — TArray<FMetaSoundClassInfo> Result;
239 Перебор — for (const FFrontendQueryEntry& Entry : InPartition)
241   Вызывает check(Entry.Value.IsType<FMetaSoundClassInfo>())
242   Вызывает Result.Add(Entry.Value.Get<FMetaSoundClassInfo>())
244 Возвращает Result
```

<a id="sym-685840"></a>

## Metasound::Frontend::SearchEngineQuerySteps::BuildSingleClassFromPartition

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 247 · function

```
FMetaSoundClassInfo Metasound::Frontend::SearchEngineQuerySteps::BuildSingleClassFromPartition(const FFrontendQueryPartition & InPartition)
```

AST · строки 247–255

```
249 Объявляет — FMetaSoundClassInfo MetaSoundClass(EMetasoundFrontendClassType::Invalid);
250 Если (ensureMsgf(InPartition.Num() > 0, TEXT("Cannot retrieve class from empty partition")))
252   Записывает в MetaSoundClass значение InPartition.CreateConstIterator()->Value.Get<FMetaSoundClassInfo>()
254 Возвращает MetaSoundClass
```

<a id="sym-685841"></a>

## Metasound::Frontend::SearchEngineQuerySteps::BuildSingleVersionFromPartition

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 257 · function

```
FMetasoundFrontendVersion Metasound::Frontend::SearchEngineQuerySteps::BuildSingleVersionFromPartition(const FFrontendQueryPartition & InPartition)
```

AST · строки 257–265

```
259 Объявляет — FMetasoundFrontendVersion Version;
260 Если (ensureMsgf(InPartition.Num() > 0, TEXT("Cannot retrieve class from empty partition")))
262   Записывает в Version значение InPartition.CreateConstIterator()->Value.Get<FMetasoundFrontendVersion>()
264 Возвращает Version
```

<a id="sym-685842"></a>

## Metasound::Frontend::SearchEngineQuerySteps::BuildArrayOfVersionsFromPartition

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 267 · function

```
TArray<FMetasoundFrontendVersion> Metasound::Frontend::SearchEngineQuerySteps::BuildArrayOfVersionsFromPartition(const FFrontendQueryPartition & InPartition)
```

AST · строки 267–276

```
269 Объявляет — TArray<FMetasoundFrontendVersion> Result;
270 Перебор — for (const FFrontendQueryEntry& Entry : InPartition)
272   Вызывает check(Entry.Value.IsType<FMetasoundFrontendVersion>())
273   Вызывает Result.Add(Entry.Value.Get<FMetasoundFrontendVersion>())
275 Возвращает Result
```

<a id="sym-685843"></a>

## Metasound::Frontend::FFindClassWithHighestMinorVersionQueryPolicy::CreateQuery

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 280 · function

```
FFrontendQuery Metasound::Frontend::FFindClassWithHighestMinorVersionQueryPolicy::CreateQuery()
```

AST · строки 280–289

```
282 Объявляет — using namespace SearchEngineQuerySteps;
283 Объявляет — FFrontendQuery Query;
284 Вызывает Query.AddStep<FNodeClassRegistrationEvents>() .AddStep<FMapClassRegistrationEventsToNodeRegistryKeys>() .AddStep<FReduceRegistrationEventsToCurrentStatus>() .AddStep<FMapNodeRegistrationEventsToClassAndMajorVersion>()
288 Возвращает Query
```

<a id="sym-685844"></a>

## Metasound::Frontend::FFindClassWithHighestMinorVersionQueryPolicy::BuildResult

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 291 · function

```
FNodeRegistryKey Metasound::Frontend::FFindClassWithHighestMinorVersionQueryPolicy::BuildResult(const FFrontendQueryPartition & InPartition)
```

AST · строки 291–315

```
293 Объявляет — using namespace SearchEngineQuerySteps;
295 Объявляет — FMetasoundFrontendVersionNumber HighestVersionNumber { -1, -1 };
296 Объявляет — FNodeRegistryKey Key = FNodeRegistryKey::GetInvalid();
297 Перебор — for (const FFrontendQueryEntry& InEntry : InPartition)
299   Если (InEntry.Value.IsType<FNodeClassRegistryTransaction>())
301     Объявляет — const FNodeClassRegistryTransaction& Transaction = InEntry.Value.Get<FNodeClassRegistryTransaction>();
302     Если (FNodeClassRegistryTransaction::ETransactionType::NodeRegistration == Transaction.GetTransactionType())
304       Объявляет — const FNodeClassRegistryKey& TransactionKey = Transaction.GetNodeRegistryKey();
305       Если (TransactionKey.Version > HighestVersionNumber)
307         Записывает в HighestVersionNumber значение TransactionKey.Version
308         Записывает в Key значение Transaction.GetNodeRegistryKey()
314 Возвращает Key
```

<a id="sym-685845"></a>

## Metasound::Frontend::FFindAllRegisteredInterfacesWithNameQueryPolicy::CreateQuery

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 317 · function

```
FFrontendQuery Metasound::Frontend::FFindAllRegisteredInterfacesWithNameQueryPolicy::CreateQuery()
```

AST · строки 317–327

```
319 Объявляет — using namespace SearchEngineQuerySteps;
320 Объявляет — FFrontendQuery Query;
321 Вызывает Query.AddStep<FInterfaceRegistryTransactionSource>() .AddStep<FMapInterfaceRegistryTransactionsToInterfaceRegistryVersions>() .AddStep<FReduceInterfaceRegistryTransactionsToCurrentStatus>() .AddStep<FMapInterfaceRegistryTransactionToInterfaceName>() .AddStep<FTransformInterfaceRegistryTransactionToInterfaceVersion>()
326 Возвращает Query
```

<a id="sym-685846"></a>

## Metasound::Frontend::FFindAllRegisteredInterfacesWithNameQueryPolicy::BuildResult

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 329 · function

```
TArray<FMetasoundFrontendVersion> Metasound::Frontend::FFindAllRegisteredInterfacesWithNameQueryPolicy::BuildResult(const FFrontendQueryPartition & InPartition)
```

AST · строки 329–333

```
331 Объявляет — using namespace SearchEngineQuerySteps;
332 Возвращает BuildArrayOfVersionsFromPartition(InPartition)
```

<a id="sym-685847"></a>

## Metasound::Frontend::FFindHighestVersionOfInterfaceQueryPolicy::CreateQuery

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 335 · function

```
FFrontendQuery Metasound::Frontend::FFindHighestVersionOfInterfaceQueryPolicy::CreateQuery()
```

AST · строки 335–346

```
337 Объявляет — using namespace SearchEngineQuerySteps;
338 Объявляет — FFrontendQuery Query;
339 Вызывает Query.AddStep<FInterfaceRegistryTransactionSource>() .AddStep<FMapInterfaceRegistryTransactionsToInterfaceRegistryVersions>() .AddStep<FReduceInterfaceRegistryTransactionsToCurrentStatus>() .AddStep<FTransformInterfaceRegistryTransactionToInterfaceVersion>() .AddStep<FMapVersionToName>() .AddStep<FReduceToHighestVersion>()
345 Возвращает Query
```

<a id="sym-685848"></a>

## Metasound::Frontend::FFindHighestVersionOfInterfaceQueryPolicy::BuildResult

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 348 · function

```
FMetasoundFrontendVersion Metasound::Frontend::FFindHighestVersionOfInterfaceQueryPolicy::BuildResult(const FFrontendQueryPartition & InPartition)
```

AST · строки 348–352

```
350 Объявляет — using namespace SearchEngineQuerySteps;
351 Возвращает BuildSingleVersionFromPartition(InPartition)
```

<a id="sym-685849"></a>

## Metasound::Frontend::FFindAllInterfacesQueryPolicy::CreateQuery

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 354 · function

```
FFrontendQuery Metasound::Frontend::FFindAllInterfacesQueryPolicy::CreateQuery()
```

AST · строки 354–366

```
356 Объявляет — using namespace SearchEngineQuerySteps;
357 Объявляет — FFrontendQuery Query;
358 Вызывает Query.AddStep<FInterfaceRegistryTransactionSource>() .AddStep<FMapInterfaceRegistryTransactionsToInterfaceRegistryVersions>() .AddStep<FReduceInterfaceRegistryTransactionsToCurrentStatus>() .AddStep<FTransformInterfaceRegistryTransactionToInterfaceVersion>() .AddStep<FMapVersionToNameAndMajorVersion>() .AddStep<FReduceToHighestVersion>() .AddStep<FMapToNull>()
365 Возвращает Query
```

<a id="sym-685850"></a>

## Metasound::Frontend::FFindAllInterfacesQueryPolicy::BuildResult

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 368 · function

```
TArray<FMetasoundFrontendVersion> Metasound::Frontend::FFindAllInterfacesQueryPolicy::BuildResult(const FFrontendQueryPartition & InPartition)
```

AST · строки 368–372

```
370 Объявляет — using namespace SearchEngineQuerySteps;
371 Возвращает BuildArrayOfVersionsFromPartition(InPartition)
```

<a id="sym-685851"></a>

## Metasound::Frontend::FFindAllInterfacesIncludingAllVersionsQueryPolicy::CreateQuery

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 374 · function

```
FFrontendQuery Metasound::Frontend::FFindAllInterfacesIncludingAllVersionsQueryPolicy::CreateQuery()
```

AST · строки 374–384

```
376 Объявляет — using namespace SearchEngineQuerySteps;
377 Объявляет — FFrontendQuery Query;
378 Вызывает Query.AddStep<FInterfaceRegistryTransactionSource>() .AddStep<FMapInterfaceRegistryTransactionsToInterfaceRegistryVersions>() .AddStep<FReduceInterfaceRegistryTransactionsToCurrentStatus>() .AddStep<FTransformInterfaceRegistryTransactionToInterfaceVersion>() .AddStep<FMapToNull>()
383 Возвращает Query
```

<a id="sym-685852"></a>

## Metasound::Frontend::FFindAllInterfacesIncludingAllVersionsQueryPolicy::BuildResult

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 386 · function

```
TArray<FMetasoundFrontendVersion> Metasound::Frontend::FFindAllInterfacesIncludingAllVersionsQueryPolicy::BuildResult(const FFrontendQueryPartition & InPartition)
```

AST · строки 386–390

```
388 Объявляет — using namespace SearchEngineQuerySteps;
389 Возвращает BuildArrayOfVersionsFromPartition(InPartition)
```

<a id="sym-685853"></a>

## Metasound::Frontend::FFindAllDefaultInterfaceVersionsForUClassQueryPolicy::CreateQuery

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 392 · function

```
FFrontendQuery Metasound::Frontend::FFindAllDefaultInterfaceVersionsForUClassQueryPolicy::CreateQuery()
```

AST · строки 392–402

```
394 Объявляет — using namespace SearchEngineQuerySteps;
395 Объявляет — FFrontendQuery Query;
396 Вызывает Query.AddStep<FInterfaceRegistryTransactionSource>() .AddStep<FMapInterfaceRegistryTransactionsToInterfaceRegistryVersions>() .AddStep<FReduceInterfaceRegistryTransactionsToCurrentStatus>() .AddStep<FTransformInterfaceRegistryTransactionToInterfaceVersion>() .AddStep<FMapUClassToDefaultInterface>()
401 Возвращает Query
```

<a id="sym-685854"></a>

## Metasound::Frontend::FFindAllDefaultInterfaceVersionsForUClassQueryPolicy::BuildResult

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 404 · function

```
TArray<FMetasoundFrontendVersion> Metasound::Frontend::FFindAllDefaultInterfaceVersionsForUClassQueryPolicy::BuildResult(const FFrontendQueryPartition & InPartition)
```

AST · строки 404–408

```
406 Объявляет — using namespace SearchEngineQuerySteps;
407 Возвращает BuildArrayOfVersionsFromPartition(InPartition)
```

<a id="sym-685855"></a>

## Metasound::Frontend::FSearchEngineCore::Prime

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 410 · function

```
void Metasound::Frontend::FSearchEngineCore::Prime()
```

AST · строки 410–419

```
412 Операция — METASOUND_LLM_SCOPE
413 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(MetaSound::FSearchEngineCore::Prime)
415 Вызывает FindClassWithHighestMinorVersionQuery.Prime()
416 Вызывает FindAllRegisteredInterfacesWithNameQuery.Prime()
417 Вызывает FindHighestVersionOfInterfaceQueryPolicy.Prime()
418 Вызывает FindAllDefaultInterfaceVersionsForUClassQuery.Prime()
```

<a id="sym-685856"></a>

## Metasound::Frontend::FSearchEngineCore::FindRegisteredClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 421 · function

```
bool Metasound::Frontend::FSearchEngineCore::FindRegisteredClass(const FMetasoundFrontendClassName & InName,int32 InMajorVersion,FMetaSoundClassInfo & OutClass)
```

AST · строки 421–442

```
423 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(MetaSound::FSearchEngineCore::FindRegisteredClass)
424 Объявляет — using namespace SearchEngineQuerySteps;
426 Объявляет — const FFrontendQueryKey QueryKey = CreateKeyFromFullClassNameAndMajorVersion(InName, InMajorVersion);
427 Объявляет — FNodeRegistryKey NodeRegistryKey;
428 Если (FindClassWithHighestMinorVersionQuery.UpdateAndFindResult(QueryKey, NodeRegistryKey))
430   Если (FMetasoundFrontendRegistryContainer* NodeRegistry = FMetasoundFrontendRegistryContainer::Get())
432     Объявляет — FMetasoundFrontendClass Class;
433     Объявляет — const bool bFoundClass = NodeRegistry->FindFrontendClassFromRegistered(NodeRegistryKey, Class);
434     Если (bFoundClass)
436       Записывает в OutClass значение FMetaSoundClassInfo(Class)
437       Возвращает true
441 Возвращает false
```

<a id="sym-685857"></a>

## Metasound::Frontend::FSearchEngineCore::FindUClassDefaultInterfaceVersions

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 444 · function

```
TArray<FMetasoundFrontendVersion> Metasound::Frontend::FSearchEngineCore::FindUClassDefaultInterfaceVersions(const FTopLevelAssetPath & InUClassPath)
```

AST · строки 444–452

```
446 Объявляет — using namespace SearchEngineQuerySteps;
448 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(MetaSound::FSearchEngineCore::FindUClassDefaultInterfaceVersions)
450 Объявляет — const FFrontendQueryKey Key = CreateKeyFromUClassPathName(InUClassPath);
451 Возвращает FindAllDefaultInterfaceVersionsForUClassQuery.UpdateAndFindResult(Key)
```

<a id="sym-685858"></a>

## Metasound::Frontend::FSearchEngineCore::FindAllRegisteredInterfacesWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 454 · function

```
TArray<FMetasoundFrontendVersion> Metasound::Frontend::FSearchEngineCore::FindAllRegisteredInterfacesWithName(FName InInterfaceName)
```

AST · строки 454–460

```
456 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(MetaSound::FSearchEngineCore::FindAllRegisteredInterfacesWithName)
458 Объявляет — const FFrontendQueryKey Key{InInterfaceName};
459 Возвращает FindAllRegisteredInterfacesWithNameQuery.UpdateAndFindResult(Key)
```

<a id="sym-685859"></a>

## Metasound::Frontend::FSearchEngineCore::FindHighestInterfaceVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 462 · function

```
bool Metasound::Frontend::FSearchEngineCore::FindHighestInterfaceVersion(FName InInterfaceName,FMetasoundFrontendVersion & OutVersion)
```

AST · строки 462–469

```
464 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(MetaSound::FSearchEngineCore::FindHighestInterfaceVersion)
466 Объявляет — const FFrontendQueryKey Key { InInterfaceName };
468 Возвращает FindHighestVersionOfInterfaceQueryPolicy.UpdateAndFindResult(Key, OutVersion)
```

<a id="sym-685860"></a>

## Metasound::Frontend::FSearchEngineCore::FindInterfaceWithHighestVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.cpp, строка 471 · function

```
bool Metasound::Frontend::FSearchEngineCore::FindInterfaceWithHighestVersion(FName InInterfaceName,FMetasoundFrontendInterface & OutInterface)
```

AST · строки 471–483

```
473 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(MetaSound::FSearchEngineCore::FindInterfaceWithHighestVersion)
475 Объявляет — FMetasoundFrontendVersion Version;
476 Объявляет — const bool bVersionFound = FindHighestInterfaceVersion(InInterfaceName, Version);
477 Если (bVersionFound)
479   Возвращает IInterfaceRegistry::Get().FindInterface(Version, OutInterface)
482 Возвращает false
```

<a id="sym-685861"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FMapClassToFullClassNameAndMajorVersion::Map

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 27 · prototype

```
FFrontendQueryKey Metasound::Frontend::SearchEngineQuerySteps::FMapClassToFullClassNameAndMajorVersion::Map(const FFrontendQueryEntry & InEntry) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685820)

<a id="sym-685862"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FInterfaceRegistryTransactionSource::FInterfaceRegistryTransactionSource

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 33 · prototype

```
Metasound::Frontend::SearchEngineQuerySteps::FInterfaceRegistryTransactionSource::FInterfaceRegistryTransactionSource()
```

[Разбор связанной реализации](symbols-0686.md#sym-685821)

<a id="sym-685863"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FInterfaceRegistryTransactionSource::Stream

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 34 · prototype

```
void Metasound::Frontend::SearchEngineQuerySteps::FInterfaceRegistryTransactionSource::Stream(TArray<FFrontendQueryValue> & OutEntries)
```

[Разбор связанной реализации](symbols-0686.md#sym-685822)

<a id="sym-685864"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FMapInterfaceRegistryTransactionsToInterfaceRegistryVersions::Map

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 43 · prototype

```
FFrontendQueryKey Metasound::Frontend::SearchEngineQuerySteps::FMapInterfaceRegistryTransactionsToInterfaceRegistryVersions::Map(const FFrontendQueryEntry & InEntry) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685824)

<a id="sym-685865"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FMapInterfaceRegistryTransactionToInterfaceName::Map

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 49 · prototype

```
FFrontendQueryKey Metasound::Frontend::SearchEngineQuerySteps::FMapInterfaceRegistryTransactionToInterfaceName::Map(const FFrontendQueryEntry & InEntry) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685825)

<a id="sym-685866"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FReduceInterfaceRegistryTransactionsToCurrentStatus::Reduce

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 55 · prototype

```
void Metasound::Frontend::SearchEngineQuerySteps::FReduceInterfaceRegistryTransactionsToCurrentStatus::Reduce(const FFrontendQueryKey & InKey,FFrontendQueryPartition & InOutEntries) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685826)

<a id="sym-685867"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FReduceInterfaceRegistryTransactionsToCurrentStatus::GetTransactionTimestamp

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 57 · prototype

```
FInterfaceRegistryTransaction::FTimeType Metasound::Frontend::SearchEngineQuerySteps::FReduceInterfaceRegistryTransactionsToCurrentStatus::GetTransactionTimestamp(const FFrontendQueryEntry & InEntry)
```

[Разбор связанной реализации](symbols-0686.md#sym-685827)

<a id="sym-685868"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FReduceInterfaceRegistryTransactionsToCurrentStatus::IsValidTransactionOfType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 58 · prototype

```
bool Metasound::Frontend::SearchEngineQuerySteps::FReduceInterfaceRegistryTransactionsToCurrentStatus::IsValidTransactionOfType(FInterfaceRegistryTransaction::ETransactionType InType,const FFrontendQueryEntry * InEntry)
```

[Разбор связанной реализации](symbols-0686.md#sym-685828)

<a id="sym-685869"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FMapUClassToDefaultInterface::Map

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 64 · prototype

```
TArray<FFrontendQueryKey> Metasound::Frontend::SearchEngineQuerySteps::FMapUClassToDefaultInterface::Map(const FFrontendQueryEntry & InEntry) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685832)

<a id="sym-685870"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FMapVersionToNameAndMajorVersion::GetKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 70 · prototype

```
FFrontendQueryKey Metasound::Frontend::SearchEngineQuerySteps::FMapVersionToNameAndMajorVersion::GetKey(const FString & InName,int32 InMajorVersion)
```

[Разбор связанной реализации](symbols-0686.md#sym-685829)

<a id="sym-685871"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FMapVersionToNameAndMajorVersion::Map

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 71 · prototype

```
FFrontendQueryKey Metasound::Frontend::SearchEngineQuerySteps::FMapVersionToNameAndMajorVersion::Map(const FFrontendQueryEntry & InEntry) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685830)

<a id="sym-685872"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FReduceToHighestVersion::Reduce

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 77 · prototype

```
void Metasound::Frontend::SearchEngineQuerySteps::FReduceToHighestVersion::Reduce(const FFrontendQueryKey & InKey,FFrontendQueryPartition & InOutEntries) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685831)

<a id="sym-685873"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FRemoveDeprecatedClasses::FRemoveDeprecatedClasses

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 83 · prototype

```
Metasound::Frontend::SearchEngineQuerySteps::FRemoveDeprecatedClasses::FRemoveDeprecatedClasses()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-685874"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FRemoveDeprecatedClasses::Filter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 85 · prototype

```
bool Metasound::Frontend::SearchEngineQuerySteps::FRemoveDeprecatedClasses::Filter(const FFrontendQueryEntry & InEntry) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685835)

<a id="sym-685875"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FMapVersionToName::Map

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 91 · prototype

```
FFrontendQueryKey Metasound::Frontend::SearchEngineQuerySteps::FMapVersionToName::Map(const FFrontendQueryEntry & InEntry) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685837)

<a id="sym-685876"></a>

## Metasound::Frontend::SearchEngineQuerySteps::FTransformInterfaceRegistryTransactionToInterfaceVersion::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 97 · prototype

```
void Metasound::Frontend::SearchEngineQuerySteps::FTransformInterfaceRegistryTransactionToInterfaceVersion::Transform(FFrontendQueryEntry::FValue & InValue) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685838)

<a id="sym-685877"></a>

## Metasound::Frontend::SearchEngineQuerySteps::BuildArrayOfClassesFromPartition

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 101 · prototype

```
TArray<FMetaSoundClassInfo> Metasound::Frontend::SearchEngineQuerySteps::BuildArrayOfClassesFromPartition(const FFrontendQueryPartition & InPartition)
```

[Разбор связанной реализации](symbols-0686.md#sym-685839)

Комментарий исходника

```
Convert an array of partitions into an array of metasound frontend classes.
```

<a id="sym-685878"></a>

## Metasound::Frontend::SearchEngineQuerySteps::BuildSingleClassFromPartition

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 103 · prototype

```
FMetaSoundClassInfo Metasound::Frontend::SearchEngineQuerySteps::BuildSingleClassFromPartition(const FFrontendQueryPartition & InPartition)
```

[Разбор связанной реализации](symbols-0686.md#sym-685840)

<a id="sym-685879"></a>

## Metasound::Frontend::SearchEngineQuerySteps::BuildSingleVersionFromPartition

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 105 · prototype

```
FMetasoundFrontendVersion Metasound::Frontend::SearchEngineQuerySteps::BuildSingleVersionFromPartition(const FFrontendQueryPartition & InPartition)
```

[Разбор связанной реализации](symbols-0686.md#sym-685841)

<a id="sym-685880"></a>

## Metasound::Frontend::SearchEngineQuerySteps::BuildArrayOfVersionsFromPartition

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 108 · prototype

```
TArray<FMetasoundFrontendVersion> Metasound::Frontend::SearchEngineQuerySteps::BuildArrayOfVersionsFromPartition(const FFrontendQueryPartition & InPartition)
```

[Разбор связанной реализации](symbols-0686.md#sym-685842)

Комментарий исходника

```
Convert an array of partitions into an array of metasound frontend versions.
```

<a id="sym-685881"></a>

## Metasound::Frontend::ISearchEngineQuery::Prime

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 117 · prototype

```
void Metasound::Frontend::ISearchEngineQuery::Prime()
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-685882"></a>

## Metasound::Frontend::ISearchEngineQuery::~ISearchEngineQuery

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 118 · prototype

```
Metasound::Frontend::ISearchEngineQuery::~ISearchEngineQuery()
```

Явное объявление · строки 118–118

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-685883"></a>

## Metasound::Frontend::TSearchEngineQuery::TSearchEngineQuery

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 160 · function

```
Metasound::Frontend::TSearchEngineQuery::TSearchEngineQuery(ArgTypes &&...Args)
```

AST · строки 160–163

```
161 Инициализирует — : Query(QueryPolicy::CreateQuery(Forward<ArgTypes>(Args)...))
162 Пустое тело функции.
```

<a id="sym-685884"></a>

## Metasound::Frontend::TSearchEngineQuery::Prime

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 165 · function

```
void Metasound::Frontend::TSearchEngineQuery::Prime()
```

AST · строки 165–170

```
167 Операция — METASOUND_LLM_SCOPE
168 Объявляет — FScopeLock Lock(&QueryCriticalSection);
169 Вызывает Update()
```

<a id="sym-685885"></a>

## Metasound::Frontend::TSearchEngineQuery::UpdateAndFindResult

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 174 · function

```
ResultType Metasound::Frontend::TSearchEngineQuery::UpdateAndFindResult(const FFrontendQueryKey & InKey)
```

AST · строки 174–185

```
176 Операция — METASOUND_LLM_SCOPE
177 Объявляет — FScopeLock Lock(&QueryCriticalSection);
179 Вызывает Update()
180 Если (const ResultType* Result = ResultCache.Find(InKey))
182   Возвращает *Result
184 Возвращает ResultType()
```

<a id="sym-685886"></a>

## Metasound::Frontend::TSearchEngineQuery::UpdateAndFindResult

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 189 · function

```
bool Metasound::Frontend::TSearchEngineQuery::UpdateAndFindResult(const FFrontendQueryKey & InKey,ResultType & OutResult)
```

AST · строки 189–201

```
191 Операция — METASOUND_LLM_SCOPE
192 Объявляет — FScopeLock Lock(&QueryCriticalSection);
194 Вызывает Update()
195 Если (const ResultType* Result = ResultCache.Find(InKey))
197   Записывает в OutResult значение *Result
198   Возвращает true
200 Возвращает false
```

<a id="sym-685887"></a>

## Metasound::Frontend::TSearchEngineQuery::Update

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 204 · function

```
void Metasound::Frontend::TSearchEngineQuery::Update()
```

AST · строки 204–228

```
206 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(MetaSound::SearchEngineQuery::Update)
208 Объявляет — TSet<FFrontendQueryKey> UpdatedKeys;
209 Объявляет — const FFrontendQuerySelection& Selection = Query.Update(UpdatedKeys);
211 Если (UpdatedKeys.Num() > 0)
213   Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(MetaSound::SearchEngineQuery::BuildResult)
215   Перебор — for (const FFrontendQueryKey& Key : UpdatedKeys)
217     Объявляет — const FFrontendQueryPartition* Partition = Query.GetSelection().Find(Key);
218     Если (nullptr != Partition)
220       Вызывает ResultCache.Add(Key, QueryPolicy::BuildResult(*Partition))
222     Иначе
224       Вызывает ResultCache.Remove(Key)
```

<a id="sym-685888"></a>

## Metasound::Frontend::FFindClassWithHighestMinorVersionQueryPolicy::CreateQuery

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 241 · prototype

```
FFrontendQuery Metasound::Frontend::FFindClassWithHighestMinorVersionQueryPolicy::CreateQuery()
```

[Разбор связанной реализации](symbols-0686.md#sym-685843)

<a id="sym-685889"></a>

## Metasound::Frontend::FFindClassWithHighestMinorVersionQueryPolicy::BuildResult

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 242 · prototype

```
ResultType Metasound::Frontend::FFindClassWithHighestMinorVersionQueryPolicy::BuildResult(const FFrontendQueryPartition & InPartition)
```

Реализация для этой записи пока не установлена.

<a id="sym-685890"></a>

## Metasound::Frontend::FFindAllRegisteredInterfacesWithNameQueryPolicy::CreateQuery

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 251 · prototype

```
FFrontendQuery Metasound::Frontend::FFindAllRegisteredInterfacesWithNameQueryPolicy::CreateQuery()
```

[Разбор связанной реализации](symbols-0686.md#sym-685845)

<a id="sym-685891"></a>

## Metasound::Frontend::FFindAllRegisteredInterfacesWithNameQueryPolicy::BuildResult

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 252 · prototype

```
TArray<FMetasoundFrontendVersion> Metasound::Frontend::FFindAllRegisteredInterfacesWithNameQueryPolicy::BuildResult(const FFrontendQueryPartition & InPartition)
```

[Разбор связанной реализации](symbols-0686.md#sym-685846)

<a id="sym-685892"></a>

## Metasound::Frontend::FFindHighestVersionOfInterfaceQueryPolicy::CreateQuery

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 260 · prototype

```
FFrontendQuery Metasound::Frontend::FFindHighestVersionOfInterfaceQueryPolicy::CreateQuery()
```

[Разбор связанной реализации](symbols-0686.md#sym-685847)

<a id="sym-685893"></a>

## Metasound::Frontend::FFindHighestVersionOfInterfaceQueryPolicy::BuildResult

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 261 · prototype

```
FMetasoundFrontendVersion Metasound::Frontend::FFindHighestVersionOfInterfaceQueryPolicy::BuildResult(const FFrontendQueryPartition & InPartition)
```

[Разбор связанной реализации](symbols-0686.md#sym-685848)

<a id="sym-685894"></a>

## Metasound::Frontend::FFindAllInterfacesQueryPolicy::CreateQuery

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 269 · prototype

```
FFrontendQuery Metasound::Frontend::FFindAllInterfacesQueryPolicy::CreateQuery()
```

[Разбор связанной реализации](symbols-0686.md#sym-685849)

<a id="sym-685895"></a>

## Metasound::Frontend::FFindAllInterfacesQueryPolicy::BuildResult

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 270 · prototype

```
ResultType Metasound::Frontend::FFindAllInterfacesQueryPolicy::BuildResult(const FFrontendQueryPartition & InPartition)
```

Реализация для этой записи пока не установлена.

<a id="sym-685896"></a>

## Metasound::Frontend::FFindAllInterfacesIncludingAllVersionsQueryPolicy::CreateQuery

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 278 · prototype

```
FFrontendQuery Metasound::Frontend::FFindAllInterfacesIncludingAllVersionsQueryPolicy::CreateQuery()
```

[Разбор связанной реализации](symbols-0686.md#sym-685851)

<a id="sym-685897"></a>

## Metasound::Frontend::FFindAllInterfacesIncludingAllVersionsQueryPolicy::BuildResult

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 279 · prototype

```
TArray<FMetasoundFrontendVersion> Metasound::Frontend::FFindAllInterfacesIncludingAllVersionsQueryPolicy::BuildResult(const FFrontendQueryPartition & InPartition)
```

[Разбор связанной реализации](symbols-0686.md#sym-685852)

<a id="sym-685898"></a>

## Metasound::Frontend::FFindAllDefaultInterfaceVersionsForUClassQueryPolicy::CreateQuery

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 287 · prototype

```
FFrontendQuery Metasound::Frontend::FFindAllDefaultInterfaceVersionsForUClassQueryPolicy::CreateQuery()
```

[Разбор связанной реализации](symbols-0686.md#sym-685853)

<a id="sym-685899"></a>

## Metasound::Frontend::FFindAllDefaultInterfaceVersionsForUClassQueryPolicy::BuildResult

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 288 · prototype

```
TArray<FMetasoundFrontendVersion> Metasound::Frontend::FFindAllDefaultInterfaceVersionsForUClassQueryPolicy::BuildResult(const FFrontendQueryPartition & InPartition)
```

[Разбор связанной реализации](symbols-0686.md#sym-685854)

<a id="sym-685900"></a>

## Metasound::Frontend::FSearchEngineCore::FSearchEngineCore

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 294 · prototype

```
Metasound::Frontend::FSearchEngineCore::FSearchEngineCore(const FSearchEngineCore &)
```

Явное объявление · строки 294–294

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-685901"></a>

## Metasound::Frontend::FSearchEngineCore::FSearchEngineCore

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 295 · prototype

```
Metasound::Frontend::FSearchEngineCore::FSearchEngineCore(FSearchEngineCore &&)
```

Явное объявление · строки 295–295

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-685902"></a>

## Metasound::Frontend::FSearchEngineCore::operator =

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 296 · prototype

```
FSearchEngineCore & Metasound::Frontend::FSearchEngineCore::operator =(const FSearchEngineCore &)
```

Явное объявление · строки 296–296

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-685903"></a>

## Metasound::Frontend::FSearchEngineCore::operator =

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 297 · prototype

```
FSearchEngineCore & Metasound::Frontend::FSearchEngineCore::operator =(FSearchEngineCore &&)
```

Явное объявление · строки 297–297

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-685904"></a>

## Metasound::Frontend::FSearchEngineCore::FSearchEngineCore

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 300 · prototype

```
Metasound::Frontend::FSearchEngineCore::FSearchEngineCore()
```

Явное объявление · строки 300–300

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-685905"></a>

## Metasound::Frontend::FSearchEngineCore::~FSearchEngineCore

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 301 · prototype

```
Metasound::Frontend::FSearchEngineCore::~FSearchEngineCore()
```

Явное объявление · строки 301–301

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-685906"></a>

## Metasound::Frontend::FSearchEngineCore::Prime

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 303 · prototype

```
void Metasound::Frontend::FSearchEngineCore::Prime()
```

[Разбор связанной реализации](symbols-0686.md#sym-685855)

<a id="sym-685907"></a>

## Metasound::Frontend::FSearchEngineCore::FindRegisteredClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 305 · prototype

```
bool Metasound::Frontend::FSearchEngineCore::FindRegisteredClass(const FMetasoundFrontendClassName & InName,int32 InMajorVersion,FMetaSoundClassInfo & OutClass)
```

[Разбор связанной реализации](symbols-0686.md#sym-685856)

<a id="sym-685908"></a>

## Metasound::Frontend::FSearchEngineCore::FindUClassDefaultInterfaceVersions

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 307 · prototype

```
TArray<FMetasoundFrontendVersion> Metasound::Frontend::FSearchEngineCore::FindUClassDefaultInterfaceVersions(const FTopLevelAssetPath & InUClassPath)
```

[Разбор связанной реализации](symbols-0686.md#sym-685857)

<a id="sym-685909"></a>

## Metasound::Frontend::FSearchEngineCore::FindAllRegisteredInterfacesWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 308 · prototype

```
TArray<FMetasoundFrontendVersion> Metasound::Frontend::FSearchEngineCore::FindAllRegisteredInterfacesWithName(FName InInterfaceName)
```

[Разбор связанной реализации](symbols-0686.md#sym-685858)

<a id="sym-685910"></a>

## Metasound::Frontend::FSearchEngineCore::FindHighestInterfaceVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 310 · prototype

```
bool Metasound::Frontend::FSearchEngineCore::FindHighestInterfaceVersion(FName InInterfaceName,FMetasoundFrontendVersion & OutVersion)
```

[Разбор связанной реализации](symbols-0686.md#sym-685859)

<a id="sym-685911"></a>

## Metasound::Frontend::FSearchEngineCore::FindInterfaceWithHighestVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineCore.h, строка 311 · prototype

```
bool Metasound::Frontend::FSearchEngineCore::FindInterfaceWithHighestVersion(FName InInterfaceName,FMetasoundFrontendInterface & OutInterface)
```

[Разбор связанной реализации](symbols-0686.md#sym-685860)

<a id="sym-685912"></a>

## Metasound::Frontend::FFindAllAssetClassInfoQueryPolicy::CreateQuery

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.cpp, строка 20 · function

```
FFrontendQuery Metasound::Frontend::FFindAllAssetClassInfoQueryPolicy::CreateQuery()
```

AST · строки 20–31

```
22 Объявляет — using namespace SearchEngineQuerySteps;
23 Объявляет — FFrontendQuery Query;
24 Вызывает Query.AddStep<FAssetRegistrationEvents>() .AddStep<FMapAssetRegistrationEventsToNodeRegistryKeys>() .AddStep<FReduceAssetRegistrationEventsToCurrentStatus>() .AddStep<FTransformAssetRegistrationEventsToClassInfo>() .AddStep<FRemoveDeprecatedClasses>() .AddStep<FMapToNull>()
30 Возвращает Query
```

<a id="sym-685913"></a>

## Metasound::Frontend::FFindAllAssetClassInfoQueryPolicy::BuildResult

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.cpp, строка 33 · function

```
TArray<FMetaSoundClassInfo> Metasound::Frontend::FFindAllAssetClassInfoQueryPolicy::BuildResult(const FFrontendQueryPartition & InPartition)
```

AST · строки 33–37

```
35 Объявляет — using namespace SearchEngineQuerySteps;
36 Возвращает BuildArrayOfClassesFromPartition(InPartition)
```

<a id="sym-685914"></a>

## Metasound::Frontend::FFindAllClassesQueryPolicy::CreateQuery

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.cpp, строка 39 · function

```
FFrontendQuery Metasound::Frontend::FFindAllClassesQueryPolicy::CreateQuery()
```

AST · строки 39–50

```
41 Объявляет — using namespace SearchEngineQuerySteps;
42 Объявляет — FFrontendQuery Query;
43 Вызывает Query.AddStep<FNodeClassRegistrationEvents>() .AddStep<FMapClassRegistrationEventsToNodeRegistryKeys>() .AddStep<FReduceRegistrationEventsToCurrentStatus>() .AddStep<FTransformNodeClassRegistrationEventsToClassInfo>() .AddStep<FRemoveDeprecatedClasses>() .AddStep<FMapToNull>()
49 Возвращает Query
```

<a id="sym-685915"></a>

## Metasound::Frontend::FFindAllClassesQueryPolicy::BuildResult

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.cpp, строка 52 · function

```
TArray<FMetaSoundClassInfo> Metasound::Frontend::FFindAllClassesQueryPolicy::BuildResult(const FFrontendQueryPartition & InPartition)
```

AST · строки 52–56

```
54 Объявляет — using namespace SearchEngineQuerySteps;
55 Возвращает BuildArrayOfClassesFromPartition(InPartition)
```

<a id="sym-685916"></a>

## Metasound::Frontend::FFindAllRegisteredClassesIncludingAllVersionsQueryPolicy::CreateQuery

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.cpp, строка 58 · function

```
FFrontendQuery Metasound::Frontend::FFindAllRegisteredClassesIncludingAllVersionsQueryPolicy::CreateQuery()
```

AST · строки 58–68

```
60 Объявляет — using namespace SearchEngineQuerySteps;
61 Объявляет — FFrontendQuery Query;
62 Вызывает Query.AddStep<FNodeClassRegistrationEvents>() .AddStep<FMapClassRegistrationEventsToNodeRegistryKeys>() .AddStep<FReduceRegistrationEventsToCurrentStatus>() .AddStep<FTransformNodeClassRegistrationEventsToClassInfo>() .AddStep<FMapToNull>()
67 Возвращает Query
```

<a id="sym-685917"></a>

## Metasound::Frontend::FFindAllRegisteredClassesIncludingAllVersionsQueryPolicy::BuildResult

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.cpp, строка 70 · function

```
TArray<FMetaSoundClassInfo> Metasound::Frontend::FFindAllRegisteredClassesIncludingAllVersionsQueryPolicy::BuildResult(const FFrontendQueryPartition & InPartition)
```

AST · строки 70–74

```
72 Объявляет — using namespace SearchEngineQuerySteps;
73 Возвращает BuildArrayOfClassesFromPartition(InPartition)
```

<a id="sym-685918"></a>

## Metasound::Frontend::FFindAllRegisteredAssetsQueryPolicy::CreateQuery

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.cpp, строка 76 · function

```
FFrontendQuery Metasound::Frontend::FFindAllRegisteredAssetsQueryPolicy::CreateQuery()
```

AST · строки 76–86

```
78 Объявляет — using namespace SearchEngineQuerySteps;
79 Объявляет — FFrontendQuery Query;
80 Вызывает Query.AddStep<FAssetRegistrationEvents>() .AddStep<FMapClassRegistrationEventsToNodeRegistryKeys>() .AddStep<FReduceRegistrationEventsToCurrentStatus>() .AddStep<FTransformNodeClassRegistrationEventsToClassInfo>() .AddStep<FMapToNull>()
85 Возвращает Query
```

<a id="sym-685919"></a>

## Metasound::Frontend::FFindAllRegisteredAssetsQueryPolicy::BuildResult

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.cpp, строка 88 · function

```
TArray<FMetaSoundClassInfo> Metasound::Frontend::FFindAllRegisteredAssetsQueryPolicy::BuildResult(const FFrontendQueryPartition & InPartition)
```

AST · строки 88–92

```
90 Объявляет — using namespace SearchEngineQuerySteps;
91 Возвращает BuildArrayOfClassesFromPartition(InPartition)
```

<a id="sym-685920"></a>

## Metasound::Frontend::FFindClassesWithNameSortedQueryPolicy::CreateQuery

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.cpp, строка 94 · function

```
FFrontendQuery Metasound::Frontend::FFindClassesWithNameSortedQueryPolicy::CreateQuery()
```

AST · строки 94–105

```
96 Объявляет — using namespace SearchEngineQuerySteps;
97 Объявляет — FFrontendQuery Query;
98 Вызывает Query.AddStep<FNodeClassRegistrationEvents>() .AddStep<FMapClassRegistrationEventsToNodeRegistryKeys>() .AddStep<FReduceRegistrationEventsToCurrentStatus>() .AddStep<FTransformNodeClassRegistrationEventsToClassInfo>() .AddStep<FMapClassesToClassName>() .AddStep<FSortClassesByVersion>()
104 Возвращает Query
```

<a id="sym-685921"></a>

## Metasound::Frontend::FFindClassesWithNameSortedQueryPolicy::BuildResult

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.cpp, строка 107 · function

```
TArray<FMetaSoundClassInfo> Metasound::Frontend::FFindClassesWithNameSortedQueryPolicy::BuildResult(const FFrontendQueryPartition & InPartition)
```

AST · строки 107–111

```
109 Объявляет — using namespace SearchEngineQuerySteps;
110 Возвращает BuildArrayOfClassesFromPartition(InPartition)
```

<a id="sym-685922"></a>

## Metasound::Frontend::FFindClassesWithNameUnsortedQueryPolicy::CreateQuery

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.cpp, строка 113 · function

```
FFrontendQuery Metasound::Frontend::FFindClassesWithNameUnsortedQueryPolicy::CreateQuery()
```

AST · строки 113–123

```
115 Объявляет — using namespace SearchEngineQuerySteps;
116 Объявляет — FFrontendQuery Query;
117 Вызывает Query.AddStep<FNodeClassRegistrationEvents>() .AddStep<FMapClassRegistrationEventsToNodeRegistryKeys>() .AddStep<FReduceRegistrationEventsToCurrentStatus>() .AddStep<FTransformNodeClassRegistrationEventsToClassInfo>() .AddStep<FMapClassesToClassName>()
122 Возвращает Query
```

<a id="sym-685923"></a>

## Metasound::Frontend::FFindClassesWithNameUnsortedQueryPolicy::BuildResult

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.cpp, строка 125 · function

```
TArray<FMetaSoundClassInfo> Metasound::Frontend::FFindClassesWithNameUnsortedQueryPolicy::BuildResult(const FFrontendQueryPartition & InPartition)
```

AST · строки 125–129

```
127 Объявляет — using namespace SearchEngineQuerySteps;
128 Возвращает BuildArrayOfClassesFromPartition(InPartition)
```

<a id="sym-685924"></a>

## Metasound::Frontend::FFindClassWithHighestVersionQueryPolicy::CreateQuery

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.cpp, строка 131 · function

```
FFrontendQuery Metasound::Frontend::FFindClassWithHighestVersionQueryPolicy::CreateQuery()
```

AST · строки 131–143

```
133 Объявляет — using namespace SearchEngineQuerySteps;
134 Объявляет — FFrontendQuery Query;
135 Вызывает Query.AddStep<FNodeClassRegistrationEvents>() .AddStep<FMapClassRegistrationEventsToNodeRegistryKeys>() .AddStep<FReduceRegistrationEventsToCurrentStatus>() .AddStep<FTransformNodeClassRegistrationEventsToClassInfo>() .AddStep<FRemoveDeprecatedClasses>() .AddStep<FMapToFullClassName>() .AddStep<FReduceClassesToHighestVersion>()
142 Возвращает Query
```

<a id="sym-685925"></a>

## Metasound::Frontend::FFindClassWithHighestVersionQueryPolicy::BuildResult

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.cpp, строка 145 · function

```
FMetaSoundClassInfo Metasound::Frontend::FFindClassWithHighestVersionQueryPolicy::BuildResult(const FFrontendQueryPartition & InPartition)
```

AST · строки 145–149

```
147 Объявляет — using namespace SearchEngineQuerySteps;
148 Возвращает BuildSingleClassFromPartition(InPartition)
```

<a id="sym-685926"></a>

## Metasound::Frontend::FSearchEngineEditorOnly::Prime

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.cpp, строка 151 · function

```
void Metasound::Frontend::FSearchEngineEditorOnly::Prime()
```

AST · строки 151–166

```
153 Вызывает Super::Prime()
155 Операция — METASOUND_LLM_SCOPE
156 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::Frontend::FSearchEngineEditorOnly::Prime)
158 Вызывает FindAllClassesQuery.Prime()
159 Вызывает FindAllClassesIncludingAllVersionsQuery.Prime()
160 Вызывает FindClassesWithNameUnsortedQuery.Prime()
161 Вызывает FindClassesWithNameSortedQuery.Prime()
162 Вызывает FindClassWithHighestVersionQuery.Prime()
163 Вызывает FindAllInterfacesIncludingAllVersionsQuery.Prime()
164 Вызывает FindAllInterfacesQuery.Prime()
```

<a id="sym-685927"></a>

## Metasound::Frontend::FSearchEngineEditorOnly::FindClassesWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.cpp, строка 168 · function

```
TArray<FMetasoundFrontendClass> Metasound::Frontend::FSearchEngineEditorOnly::FindClassesWithName(const FMetasoundFrontendClassName & InName,bool bInSortByVersion)
```

AST · строки 168–182

```
170 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(metasound::FSearchEngineEditorOnly::FindClassesWithName)
172 Объявляет — TArray<FMetaSoundClassInfo> ClassInfos = FindClassesWithName(InName, bInSortByVersion ? ESortByVersion::No : ESortByVersion::Yes);
173 Объявляет — TArray<FMetasoundFrontendClass> Classes;
174 Вызывает Algo::Transform(ClassInfos, Classes, [](const FMetaSoundClassInfo& ClassInfo) { FMetasoundFrontendClass Class; INodeClassRegistry::Get()->FindFrontendClassFromRegistered(ClassInfo.ToRegistryKey(), Class); return Class; })
181 Возвращает Classes
```

<a id="sym-685928"></a>

## Metasound::Frontend::FSearchEngineEditorOnly::FindClassesWithName::__anoneb9565c70102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.cpp, строка 175 · function

```
Metasound::Frontend::FSearchEngineEditorOnly::FindClassesWithName::__anoneb9565c70102(const FMetaSoundClassInfo& ClassInfo)
```

Лямбда AST · строки 175–179

```
174 Захват лямбды — []
176 Объявляет — FMetasoundFrontendClass Class;
177 Вызывает INodeClassRegistry::Get()->FindFrontendClassFromRegistered(ClassInfo.ToRegistryKey(), Class)
178 Возвращает Class
```

<a id="sym-685929"></a>

## Metasound::Frontend::FSearchEngineEditorOnly::FindAllClasses

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.cpp, строка 184 · function

```
TArray<FMetaSoundClassInfo> Metasound::Frontend::FSearchEngineEditorOnly::FindAllClasses(ISearchEngine::EResultVersion VersionOptions,bool bIncludeUnloadedAssets)
```

AST · строки 184–226

```
186 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::Frontend::FSearchEngineEditorOnly::FindAllClasses)
188 Объявляет — TArray<FMetaSoundClassInfo> ClassInfos;
190 Объявляет — const FFrontendQueryKey NullKey;
192 Выбор ветви — switch (VersionOptions)
194   Ветка ISearchEngine::EResultVersion::All
196     Записывает в ClassInfos значение FindAllClassesIncludingAllVersionsQuery.UpdateAndFindResult(NullKey)
198     Выходит из ближайшего цикла или switch — break;
200   Ветка ISearchEngine::EResultVersion::Highest
202     Записывает в ClassInfos значение FindAllClassesQuery.UpdateAndFindResult(NullKey)
204     Выходит из ближайшего цикла или switch — break;
206   Ветка default
207     Вызывает checkNoEntry()
210 Если (bIncludeUnloadedAssets)
212   Объявляет — TMap<FNodeClassRegistryKey, FMetaSoundClassInfo> KeysToInfo;
213   Вызывает Algo::Transform(ClassInfos, KeysToInfo, [](const FMetaSoundClassInfo& Info) { return TPair<FNodeClassRegistryKey, FMetaSoundClassInfo>(Info.ToRegistryKey(), Info); })
215   Объявляет — TArray<FMetaSoundClassInfo> AssetInfos = FindAllAssetClassInfoQuery.UpdateAndFindResult(NullKey);
216   Перебор — for (FMetaSoundClassInfo& Info : AssetInfos)
218     Если (!KeysToInfo.Contains(Info.ToRegistryKey()))
220       Вызывает ClassInfos.Add(MoveTemp(Info))
225 Возвращает ClassInfos
```

<a id="sym-685930"></a>

## Metasound::Frontend::FSearchEngineEditorOnly::FindAllClasses::__anoneb9565c70202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.cpp, строка 213 · function

```
Metasound::Frontend::FSearchEngineEditorOnly::FindAllClasses::__anoneb9565c70202(const FMetaSoundClassInfo& Info)
```

Лямбда AST · строки 213–213

```
213 Захват лямбды — []
213 Возвращает TPair<FNodeClassRegistryKey, FMetaSoundClassInfo>(Info.ToRegistryKey(), Info)
```

<a id="sym-685931"></a>

## Metasound::Frontend::FSearchEngineEditorOnly::FindClassesWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.cpp, строка 228 · function

```
TArray<FMetaSoundClassInfo> Metasound::Frontend::FSearchEngineEditorOnly::FindClassesWithName(const FMetasoundFrontendClassName & InName,ISearchEngine::ESortByVersion SortByVersion)
```

AST · строки 228–244

```
230 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::Frontend::FSearchEngineEditorOnly::FindClassesWithName)
232 Объявляет — const FFrontendQueryKey Key(InName.GetFullName());
233 Выбор ветви — switch (SortByVersion)
235   Ветка ISearchEngine::ESortByVersion::Yes
236     Возвращает FindClassesWithNameSortedQuery.UpdateAndFindResult(Key)
237   Ветка ISearchEngine::ESortByVersion::No
238     Возвращает FindClassesWithNameUnsortedQuery.UpdateAndFindResult(Key)
239   Ветка default
240     Вызывает checkNoEntry()
243 Возвращает { }
```

<a id="sym-685932"></a>

## Metasound::Frontend::FSearchEngineEditorOnly::FindClassWithHighestVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.cpp, строка 246 · function

```
bool Metasound::Frontend::FSearchEngineEditorOnly::FindClassWithHighestVersion(const FMetasoundFrontendClassName & InName,FMetaSoundClassInfo & OutClassInfo)
```

AST · строки 246–252

```
248 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::FSearchEngineEditorOnly::FindClassWithHighestVersion)
250 Объявляет — const FFrontendQueryKey Key{InName.GetFullName()};
251 Возвращает FindClassWithHighestVersionQuery.UpdateAndFindResult(Key, OutClassInfo)
```

<a id="sym-685933"></a>

## Metasound::Frontend::FSearchEngineEditorOnly::FindAllInterfaceVersions

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.cpp, строка 254 · function

```
TArray<FMetasoundFrontendVersion> Metasound::Frontend::FSearchEngineEditorOnly::FindAllInterfaceVersions(bool bInIncludeAllVersions)
```

AST · строки 254–267

```
256 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::FSearchEngineEditorOnly::FindAllInterfaceVersions)
258 Объявляет — const FFrontendQueryKey NullKey;
259 Если (bInIncludeAllVersions)
261   Возвращает FindAllInterfacesIncludingAllVersionsQuery.UpdateAndFindResult(NullKey)
263 Иначе
265   Возвращает FindAllInterfacesQuery.UpdateAndFindResult(NullKey)
```

<a id="sym-685934"></a>

## Metasound::Frontend::FFindAllAssetClassInfoQueryPolicy::CreateQuery

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.h, строка 19 · prototype

```
FFrontendQuery Metasound::Frontend::FFindAllAssetClassInfoQueryPolicy::CreateQuery()
```

[Разбор связанной реализации](symbols-0686.md#sym-685912)

<a id="sym-685935"></a>

## Metasound::Frontend::FFindAllAssetClassInfoQueryPolicy::BuildResult

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.h, строка 20 · prototype

```
ResultType Metasound::Frontend::FFindAllAssetClassInfoQueryPolicy::BuildResult(const FFrontendQueryPartition & InPartition)
```

Реализация для этой записи пока не установлена.

<a id="sym-685936"></a>

## Metasound::Frontend::FFindAllClassesQueryPolicy::CreateQuery

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.h, строка 28 · prototype

```
FFrontendQuery Metasound::Frontend::FFindAllClassesQueryPolicy::CreateQuery()
```

[Разбор связанной реализации](symbols-0686.md#sym-685914)

<a id="sym-685937"></a>

## Metasound::Frontend::FFindAllClassesQueryPolicy::BuildResult

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.h, строка 29 · prototype

```
ResultType Metasound::Frontend::FFindAllClassesQueryPolicy::BuildResult(const FFrontendQueryPartition & InPartition)
```

Реализация для этой записи пока не установлена.

<a id="sym-685938"></a>

## Metasound::Frontend::FFindAllRegisteredClassesIncludingAllVersionsQueryPolicy::CreateQuery

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.h, строка 37 · prototype

```
FFrontendQuery Metasound::Frontend::FFindAllRegisteredClassesIncludingAllVersionsQueryPolicy::CreateQuery()
```

[Разбор связанной реализации](symbols-0686.md#sym-685916)

<a id="sym-685939"></a>

## Metasound::Frontend::FFindAllRegisteredClassesIncludingAllVersionsQueryPolicy::BuildResult

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.h, строка 38 · prototype

```
ResultType Metasound::Frontend::FFindAllRegisteredClassesIncludingAllVersionsQueryPolicy::BuildResult(const FFrontendQueryPartition & InPartition)
```

Реализация для этой записи пока не установлена.

<a id="sym-685940"></a>

## Metasound::Frontend::FFindAllRegisteredAssetsQueryPolicy::CreateQuery

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.h, строка 46 · prototype

```
FFrontendQuery Metasound::Frontend::FFindAllRegisteredAssetsQueryPolicy::CreateQuery()
```

[Разбор связанной реализации](symbols-0686.md#sym-685918)

<a id="sym-685941"></a>

## Metasound::Frontend::FFindAllRegisteredAssetsQueryPolicy::BuildResult

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.h, строка 47 · prototype

```
ResultType Metasound::Frontend::FFindAllRegisteredAssetsQueryPolicy::BuildResult(const FFrontendQueryPartition & InPartition)
```

Реализация для этой записи пока не установлена.

<a id="sym-685942"></a>

## Metasound::Frontend::FFindClassesWithNameSortedQueryPolicy::CreateQuery

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.h, строка 56 · prototype

```
FFrontendQuery Metasound::Frontend::FFindClassesWithNameSortedQueryPolicy::CreateQuery()
```

[Разбор связанной реализации](symbols-0686.md#sym-685920)

<a id="sym-685943"></a>

## Metasound::Frontend::FFindClassesWithNameSortedQueryPolicy::BuildResult

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.h, строка 57 · prototype

```
ResultType Metasound::Frontend::FFindClassesWithNameSortedQueryPolicy::BuildResult(const FFrontendQueryPartition & InPartition)
```

Реализация для этой записи пока не установлена.

<a id="sym-685944"></a>

## Metasound::Frontend::FFindClassesWithNameUnsortedQueryPolicy::CreateQuery

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.h, строка 65 · prototype

```
FFrontendQuery Metasound::Frontend::FFindClassesWithNameUnsortedQueryPolicy::CreateQuery()
```

[Разбор связанной реализации](symbols-0686.md#sym-685922)

<a id="sym-685945"></a>

## Metasound::Frontend::FFindClassesWithNameUnsortedQueryPolicy::BuildResult

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.h, строка 66 · prototype

```
ResultType Metasound::Frontend::FFindClassesWithNameUnsortedQueryPolicy::BuildResult(const FFrontendQueryPartition & InPartition)
```

Реализация для этой записи пока не установлена.

<a id="sym-685946"></a>

## Metasound::Frontend::FFindClassWithHighestVersionQueryPolicy::CreateQuery

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.h, строка 74 · prototype

```
FFrontendQuery Metasound::Frontend::FFindClassWithHighestVersionQueryPolicy::CreateQuery()
```

[Разбор связанной реализации](symbols-0686.md#sym-685924)

<a id="sym-685947"></a>

## Metasound::Frontend::FFindClassWithHighestVersionQueryPolicy::BuildResult

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.h, строка 75 · prototype

```
ResultType Metasound::Frontend::FFindClassWithHighestVersionQueryPolicy::BuildResult(const FFrontendQueryPartition & InPartition)
```

Реализация для этой записи пока не установлена.

<a id="sym-685948"></a>

## Metasound::Frontend::FSearchEngineEditorOnly::FSearchEngineEditorOnly

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.h, строка 83 · prototype

```
Metasound::Frontend::FSearchEngineEditorOnly::FSearchEngineEditorOnly(const FSearchEngineEditorOnly &)
```

Явное объявление · строки 83–83

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-685949"></a>

## Metasound::Frontend::FSearchEngineEditorOnly::FSearchEngineEditorOnly

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.h, строка 84 · prototype

```
Metasound::Frontend::FSearchEngineEditorOnly::FSearchEngineEditorOnly(FSearchEngineEditorOnly &&)
```

Явное объявление · строки 84–84

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-685950"></a>

## Metasound::Frontend::FSearchEngineEditorOnly::operator =

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.h, строка 85 · prototype

```
FSearchEngineEditorOnly & Metasound::Frontend::FSearchEngineEditorOnly::operator =(const FSearchEngineEditorOnly &)
```

Явное объявление · строки 85–85

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-685951"></a>

## Metasound::Frontend::FSearchEngineEditorOnly::operator =

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.h, строка 86 · prototype

```
FSearchEngineEditorOnly & Metasound::Frontend::FSearchEngineEditorOnly::operator =(FSearchEngineEditorOnly &&)
```

Явное объявление · строки 86–86

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-685952"></a>

## Metasound::Frontend::FSearchEngineEditorOnly::FSearchEngineEditorOnly

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.h, строка 91 · prototype

```
Metasound::Frontend::FSearchEngineEditorOnly::FSearchEngineEditorOnly()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-685953"></a>

## Metasound::Frontend::FSearchEngineEditorOnly::~FSearchEngineEditorOnly

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.h, строка 92 · prototype

```
Metasound::Frontend::FSearchEngineEditorOnly::~FSearchEngineEditorOnly()
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-685954"></a>

## Metasound::Frontend::FSearchEngineEditorOnly::Prime

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.h, строка 94 · prototype

```
void Metasound::Frontend::FSearchEngineEditorOnly::Prime()
```

[Разбор связанной реализации](symbols-0686.md#sym-685926)

<a id="sym-685955"></a>

## Metasound::Frontend::FSearchEngineEditorOnly::FindAllClasses

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.h, строка 95 · prototype

```
TArray<FMetaSoundClassInfo> Metasound::Frontend::FSearchEngineEditorOnly::FindAllClasses(ISearchEngine::EResultVersion VersionOptions,bool bIncludeUnloadedAssets=false)
```

[Разбор связанной реализации](symbols-0686.md#sym-685929)

<a id="sym-685956"></a>

## Metasound::Frontend::FSearchEngineEditorOnly::FindClassesWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.h, строка 96 · prototype

```
TArray<FMetaSoundClassInfo> Metasound::Frontend::FSearchEngineEditorOnly::FindClassesWithName(const FMetasoundFrontendClassName & InName,ESortByVersion SortByVersion=ESortByVersion::Yes)
```

Реализация для этой записи пока не установлена.

<a id="sym-685957"></a>

## Metasound::Frontend::FSearchEngineEditorOnly::FindClassesWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.h, строка 97 · prototype

```
TArray<FMetasoundFrontendClass> Metasound::Frontend::FSearchEngineEditorOnly::FindClassesWithName(const FMetasoundFrontendClassName & InName,bool bInSortByVersion)
```

[Разбор связанной реализации](symbols-0686.md#sym-685927)

<a id="sym-685958"></a>

## Metasound::Frontend::FSearchEngineEditorOnly::FindClassWithHighestVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.h, строка 98 · prototype

```
bool Metasound::Frontend::FSearchEngineEditorOnly::FindClassWithHighestVersion(const FMetasoundFrontendClassName & InName,FMetaSoundClassInfo & OutClassInfo)
```

[Разбор связанной реализации](symbols-0686.md#sym-685932)

<a id="sym-685959"></a>

## Metasound::Frontend::FSearchEngineEditorOnly::FindAllInterfaceVersions

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSearchEngineEditorOnly.h, строка 99 · prototype

```
TArray<FMetasoundFrontendVersion> Metasound::Frontend::FSearchEngineEditorOnly::FindAllInterfaceVersions(bool bInIncludeAllVersions)
```

[Разбор связанной реализации](symbols-0686.md#sym-685933)

<a id="sym-685960"></a>

## Metasound::Frontend::FrontendSubgraphNodeControllerPrivate::InplaceBidirectionalVertexSetDifference

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.cpp, строка 16 · function

```
void Metasound::Frontend::FrontendSubgraphNodeControllerPrivate::InplaceBidirectionalVertexSetDifference(TArray<const SetAType * > & SetA,TArray<const SetBType * > & SetB)
```

AST · строки 16–30

```
20 Цикл — for (int32 SetAIndex = (SetA.Num() - 1); SetAIndex >= 0; SetAIndex--)
22   Объявляет — const FVertexName& SetAName = SetA[SetAIndex]->Name;
23   Объявляет — int32 SetBIndex = SetB.IndexOfByPredicate([&](const SetBType* InVertex) { return InVertex->Name == SetAName; });
24   Если (INDEX_NONE != SetBIndex)
26     Вызывает SetA.RemoveAt(SetAIndex)
27     Вызывает SetB.RemoveAt(SetBIndex)
```

<a id="sym-685961"></a>

## Metasound::Frontend::FrontendSubgraphNodeControllerPrivate::InplaceBidirectionalVertexSetDifference::__anoned76a5b80102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.cpp, строка 23 · function

```
Metasound::Frontend::FrontendSubgraphNodeControllerPrivate::InplaceBidirectionalVertexSetDifference::__anoned76a5b80102(const SetBType* InVertex)
```

Лямбда AST · строки 23–23

```
23 Захват лямбды — [&]
23 Возвращает InVertex->Name == SetAName
```

<a id="sym-685962"></a>

## Metasound::Frontend::FrontendSubgraphNodeControllerPrivate::ConformNodeVertexArrayToClassVertexArray

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.cpp, строка 34 · function

```
bool Metasound::Frontend::FrontendSubgraphNodeControllerPrivate::ConformNodeVertexArrayToClassVertexArray(TArray<NodeVertexType> & NodeVertexArray,const TArray<ClassVertexType> & ClassVertexArray)
```

AST · строки 34–64

```
37 Объявляет — bool bDidAlterNodeVertexArray = false;
39 Объявляет — TArray<const NodeVertexType*> NodeVerticesToRemove;
40 Вызывает Algo::Transform(NodeVertexArray, NodeVerticesToRemove, [](const NodeVertexType& Vertex) { return &Vertex; })
42 Объявляет — TArray<const ClassVertexType*> ClassVerticesToAdd;
43 Вызывает Algo::Transform(ClassVertexArray, ClassVerticesToAdd, [](const ClassVertexType& Vertex) { return &Vertex; })
45 Вызывает FrontendSubgraphNodeControllerPrivate::InplaceBidirectionalVertexSetDifference(NodeVerticesToRemove, ClassVerticesToAdd)
47 Записывает в bDidAlterNodeVertexArray значение (NodeVerticesToRemove.Num() > 0) || (ClassVerticesToAdd.Num() > 0)
50 Перебор — for (const NodeVertexType* VertexToRemove : NodeVerticesToRemove)
52   Вызывает NodeVertexArray.RemoveAll([&](const NodeVertexType& InVertex) { return InVertex.VertexID == VertexToRemove->VertexID; })
56 Перебор — for (const ClassVertexType* VertexToAdd : ClassVerticesToAdd)
58   Объявляет — NodeVertexType NewNodeVertex(*VertexToAdd);
59   Записывает в NewNodeVertex.VertexID значение FGuid::NewGuid()
60   Вызывает NodeVertexArray.Add(NewNodeVertex)
63 Возвращает bDidAlterNodeVertexArray
```

<a id="sym-685963"></a>

## Metasound::Frontend::FrontendSubgraphNodeControllerPrivate::ConformNodeVertexArrayToClassVertexArray::__anoned76a5b80202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.cpp, строка 40 · function

```
Metasound::Frontend::FrontendSubgraphNodeControllerPrivate::ConformNodeVertexArrayToClassVertexArray::__anoned76a5b80202(const NodeVertexType& Vertex)
```

Лямбда AST · строки 40–40

```
40 Захват лямбды — []
40 Возвращает &Vertex
```

<a id="sym-685964"></a>

## Metasound::Frontend::FrontendSubgraphNodeControllerPrivate::ConformNodeVertexArrayToClassVertexArray::__anoned76a5b80302

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.cpp, строка 43 · function

```
Metasound::Frontend::FrontendSubgraphNodeControllerPrivate::ConformNodeVertexArrayToClassVertexArray::__anoned76a5b80302(const ClassVertexType& Vertex)
```

Лямбда AST · строки 43–43

```
43 Захват лямбды — []
43 Возвращает &Vertex
```

<a id="sym-685965"></a>

## Metasound::Frontend::FrontendSubgraphNodeControllerPrivate::ConformNodeVertexArrayToClassVertexArray::__anoned76a5b80402

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.cpp, строка 52 · function

```
Metasound::Frontend::FrontendSubgraphNodeControllerPrivate::ConformNodeVertexArrayToClassVertexArray::__anoned76a5b80402(const NodeVertexType& InVertex)
```

Лямбда AST · строки 52–52

```
52 Захват лямбды — [&]
52 Возвращает InVertex.VertexID == VertexToRemove->VertexID
```

<a id="sym-685966"></a>

## Metasound::Frontend::FSubgraphNodeController::FSubgraphNodeController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.cpp, строка 70 · function

```
Metasound::Frontend::FSubgraphNodeController::FSubgraphNodeController(EPrivateToken InToken,const FSubgraphNodeController::FInitParams & InParams)
```

AST · строки 70–74

```
71 Инициализирует — : FBaseNodeController({InParams.NodePtr, InParams.ClassPtr, InParams.OwningGraph}) , GraphPtr(InParams.GraphPtr)
73 Пустое тело функции.
```

<a id="sym-685967"></a>

## Metasound::Frontend::FSubgraphNodeController::CreateNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.cpp, строка 76 · function

```
FNodeHandle Metasound::Frontend::FSubgraphNodeController::CreateNodeHandle(const FSubgraphNodeController::FInitParams & InParams)
```

AST · строки 76–94

```
78 Если (FMetasoundFrontendNode* Node = InParams.NodePtr.Get())
80   Если (const FMetasoundFrontendClass* Class = InParams.ClassPtr.Get())
83     Если (Node->ClassID == Class->ID)
85       Возвращает MakeShared<FSubgraphNodeController>(EPrivateToken::Token, InParams)
87     Иначе
89       Вызывает UE_LOGF(LogMetaSound, Warning, "Frontend Node [NodeID:%ls, ClassID:%ls] is not of expected class class [ClassID:%ls]", *Node->GetID().ToString(), *Node->ClassID.ToString(), *Class->ID.ToString())
93 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-685968"></a>

## Metasound::Frontend::FSubgraphNodeController::CreateConstNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.cpp, строка 96 · function

```
FConstNodeHandle Metasound::Frontend::FSubgraphNodeController::CreateConstNodeHandle(const FSubgraphNodeController::FInitParams & InParams)
```

AST · строки 96–114

```
98 Если (FMetasoundFrontendNode* Node = InParams.NodePtr.Get())
100   Если (const FMetasoundFrontendClass* Class = InParams.ClassPtr.Get())
103     Если (Node->ClassID == Class->ID)
105       Возвращает MakeShared<const FSubgraphNodeController>(EPrivateToken::Token, InParams)
107     Иначе
109       Вызывает UE_LOGF(LogMetaSound, Warning, "Frontend Node [NodeID:%ls, ClassID:%ls] is not of expected class class [ClassID:%ls]", *Node->GetID().ToString(), *Node->ClassID.ToString(), *Class->ID.ToString())
113 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-685969"></a>

## Metasound::Frontend::FSubgraphNodeController::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.cpp, строка 116 · function

```
bool Metasound::Frontend::FSubgraphNodeController::IsValid() const
```

AST · строки 116–119

```
118 Возвращает FBaseNodeController::IsValid() && (nullptr != GraphPtr.Get())
```

<a id="sym-685970"></a>

## Metasound::Frontend::FSubgraphNodeController::GetNumInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.cpp, строка 121 · function

```
int32 Metasound::Frontend::FSubgraphNodeController::GetNumInputs() const
```

AST · строки 121–128

```
125 Вызывает const_cast<FSubgraphNodeController*>(this)->ConformNodeInterfaceToClassInterface()
127 Возвращает Super::GetNumInputs()
```

<a id="sym-685971"></a>

## Metasound::Frontend::FSubgraphNodeController::GetNumOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.cpp, строка 130 · function

```
int32 Metasound::Frontend::FSubgraphNodeController::GetNumOutputs() const
```

AST · строки 130–137

```
134 Вызывает const_cast<FSubgraphNodeController*>(this)->ConformNodeInterfaceToClassInterface()
136 Возвращает Super::GetNumOutputs()
```

<a id="sym-685972"></a>

## Metasound::Frontend::FSubgraphNodeController::GetInputControllerParams

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.cpp, строка 139 · function

```
TArray<FBaseNodeController::FInputControllerParams> Metasound::Frontend::FSubgraphNodeController::GetInputControllerParams() const
```

AST · строки 139–146

```
143 Вызывает const_cast<FSubgraphNodeController*>(this)->ConformNodeInterfaceToClassInterface()
145 Возвращает Super::GetInputControllerParams()
```

<a id="sym-685973"></a>

## Metasound::Frontend::FSubgraphNodeController::GetOutputControllerParams

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.cpp, строка 148 · function

```
TArray<FBaseNodeController::FOutputControllerParams> Metasound::Frontend::FSubgraphNodeController::GetOutputControllerParams() const
```

AST · строки 148–155

```
152 Вызывает const_cast<FSubgraphNodeController*>(this)->ConformNodeInterfaceToClassInterface()
154 Возвращает Super::GetOutputControllerParams()
```

<a id="sym-685974"></a>

## Metasound::Frontend::FSubgraphNodeController::FindInputControllerParamsWithVertexName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.cpp, строка 157 · function

```
bool Metasound::Frontend::FSubgraphNodeController::FindInputControllerParamsWithVertexName(const FVertexName & InName,FInputControllerParams & OutParams) const
```

AST · строки 157–164

```
161 Вызывает const_cast<FSubgraphNodeController*>(this)->ConformNodeInterfaceToClassInterface()
163 Возвращает Super::FindInputControllerParamsWithVertexName(InName, OutParams)
```

<a id="sym-685975"></a>

## Metasound::Frontend::FSubgraphNodeController::FindOutputControllerParamsWithVertexName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.cpp, строка 166 · function

```
bool Metasound::Frontend::FSubgraphNodeController::FindOutputControllerParamsWithVertexName(const FVertexName & InName,FOutputControllerParams & OutParams) const
```

AST · строки 166–173

```
170 Вызывает const_cast<FSubgraphNodeController*>(this)->ConformNodeInterfaceToClassInterface()
172 Возвращает Super::FindOutputControllerParamsWithVertexName(InName, OutParams)
```

<a id="sym-685976"></a>

## Metasound::Frontend::FSubgraphNodeController::FindInputControllerParamsWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.cpp, строка 175 · function

```
bool Metasound::Frontend::FSubgraphNodeController::FindInputControllerParamsWithID(FGuid InVertexID,FInputControllerParams & OutParams) const
```

AST · строки 175–182

```
179 Вызывает const_cast<FSubgraphNodeController*>(this)->ConformNodeInterfaceToClassInterface()
181 Возвращает Super::FindInputControllerParamsWithID(InVertexID, OutParams)
```

<a id="sym-685977"></a>

## Metasound::Frontend::FSubgraphNodeController::FindOutputControllerParamsWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.cpp, строка 184 · function

```
bool Metasound::Frontend::FSubgraphNodeController::FindOutputControllerParamsWithID(FGuid InVertexID,FOutputControllerParams & OutParams) const
```

AST · строки 184–191

```
188 Вызывает const_cast<FSubgraphNodeController*>(this)->ConformNodeInterfaceToClassInterface()
190 Возвращает Super::FindOutputControllerParamsWithID(InVertexID, OutParams)
```

<a id="sym-685978"></a>

## Metasound::Frontend::FSubgraphNodeController::ConformNodeInterfaceToClassInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.cpp, строка 193 · function

```
void Metasound::Frontend::FSubgraphNodeController::ConformNodeInterfaceToClassInterface()
```

AST · строки 193–206

```
195 Объявляет — using namespace FrontendSubgraphNodeControllerPrivate;
197 Если (FMetasoundFrontendNode* Node = NodePtr.Get())
199   Если (const FMetasoundFrontendClassInterface* ClassInterface = GetClassInterfaceForNode())
201     Вызывает ConformNodeVertexArrayToClassVertexArray(Node->Interface.Inputs, ClassInterface->Inputs)
202     Вызывает ConformNodeVertexArrayToClassVertexArray(Node->Interface.Outputs, ClassInterface->Outputs)
```

<a id="sym-685979"></a>

## Metasound::Frontend::FSubgraphNodeController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.cpp, строка 208 · function

```
FDocumentAccess Metasound::Frontend::FSubgraphNodeController::ShareAccess()
```

AST · строки 208–216

```
210 Объявляет — FDocumentAccess Access = FBaseNodeController::ShareAccess();
212 Записывает в Access.Graph значение GraphPtr
213 Записывает в Access.ConstGraph значение GraphPtr
215 Возвращает Access
```

<a id="sym-685980"></a>

## Metasound::Frontend::FSubgraphNodeController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.cpp, строка 218 · function

```
FConstDocumentAccess Metasound::Frontend::FSubgraphNodeController::ShareAccess() const
```

AST · строки 218–225

```
220 Объявляет — FConstDocumentAccess Access = FBaseNodeController::ShareAccess();
222 Записывает в Access.ConstGraph значение GraphPtr
224 Возвращает Access
```

<a id="sym-685981"></a>

## Metasound::Frontend::FSubgraphNodeController::CreateInputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.cpp, строка 227 · function

```
FInputHandle Metasound::Frontend::FSubgraphNodeController::CreateInputController(FGuid InVertexID,FConstVertexAccessPtr InNodeVertexPtr,FConstClassInputAccessPtr InClassInputPtr,FNodeHandle InOwningNode) const
```

AST · строки 227–230

```
229 Возвращает MakeShared<FBaseInputController>(FBaseInputController::FInitParams{InVertexID, InNodeVertexPtr, InClassInputPtr, GraphPtr, InOwningNode})
```

<a id="sym-685982"></a>

## Metasound::Frontend::FSubgraphNodeController::CreateOutputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.cpp, строка 232 · function

```
FOutputHandle Metasound::Frontend::FSubgraphNodeController::CreateOutputController(FGuid InVertexID,FConstVertexAccessPtr InNodeVertexPtr,FConstClassOutputAccessPtr InClassOutputPtr,FNodeHandle InOwningNode) const
```

AST · строки 232–235

```
234 Возвращает MakeShared<FBaseOutputController>(FBaseOutputController::FInitParams{InVertexID, InNodeVertexPtr, InClassOutputPtr, GraphPtr, InOwningNode})
```

<a id="sym-685983"></a>

## Metasound::Frontend::FSubgraphNodeController::FSubgraphNodeController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.h, строка 36 · prototype

```
Metasound::Frontend::FSubgraphNodeController::FSubgraphNodeController(EPrivateToken InToken,const FInitParams & InParams)
```

Комментарий исходника

```
Constructor takes a private token so it can only be instantiated by
using the static creation functions. This protects against some
error conditions which would result in a zombie object. The creation
methods can detect the error conditions and return an invalid controller
on error
```

<a id="sym-685984"></a>

## Metasound::Frontend::FSubgraphNodeController::CreateNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.h, строка 42 · prototype

```
FNodeHandle Metasound::Frontend::FSubgraphNodeController::CreateNodeHandle(const FInitParams & InParams)
```

Комментарий исходника

```
Create a node handle for a external or subgraph node. 

@return A Node handle. On error, an invalid node handle is returned.
```

<a id="sym-685985"></a>

## Metasound::Frontend::FSubgraphNodeController::CreateConstNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.h, строка 48 · prototype

```
FConstNodeHandle Metasound::Frontend::FSubgraphNodeController::CreateConstNodeHandle(const FInitParams & InParams)
```

Комментарий исходника

```
Create a node handle for a external or subgraph node. 

@return A Node handle. On error, an invalid node handle is returned.
```

<a id="sym-685986"></a>

## Metasound::Frontend::FSubgraphNodeController::~FSubgraphNodeController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.h, строка 50 · prototype

```
Metasound::Frontend::FSubgraphNodeController::~FSubgraphNodeController()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-685987"></a>

## Metasound::Frontend::FSubgraphNodeController::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.h, строка 52 · prototype

```
bool Metasound::Frontend::FSubgraphNodeController::IsValid() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685969)

<a id="sym-685988"></a>

## Metasound::Frontend::FSubgraphNodeController::GetNumInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.h, строка 54 · prototype

```
int32 Metasound::Frontend::FSubgraphNodeController::GetNumInputs() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685970)

<a id="sym-685989"></a>

## Metasound::Frontend::FSubgraphNodeController::GetNumOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.h, строка 56 · prototype

```
int32 Metasound::Frontend::FSubgraphNodeController::GetNumOutputs() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685971)

<a id="sym-685990"></a>

## Metasound::Frontend::FSubgraphNodeController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.h, строка 62 · prototype

```
FDocumentAccess Metasound::Frontend::FSubgraphNodeController::ShareAccess()
```

[Разбор связанной реализации](symbols-0686.md#sym-685979)

<a id="sym-685991"></a>

## Metasound::Frontend::FSubgraphNodeController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.h, строка 63 · prototype

```
FConstDocumentAccess Metasound::Frontend::FSubgraphNodeController::ShareAccess() const
```

[Разбор связанной реализации](symbols-0686.md#sym-685980)

<a id="sym-685992"></a>

## Metasound::Frontend::FSubgraphNodeController::GetInputControllerParams

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.h, строка 65 · prototype

```
TArray<FInputControllerParams> Metasound::Frontend::FSubgraphNodeController::GetInputControllerParams() const
```

Реализация для этой записи пока не установлена.

<a id="sym-685993"></a>

## Metasound::Frontend::FSubgraphNodeController::GetOutputControllerParams

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.h, строка 66 · prototype

```
TArray<FOutputControllerParams> Metasound::Frontend::FSubgraphNodeController::GetOutputControllerParams() const
```

Реализация для этой записи пока не установлена.

<a id="sym-685994"></a>

## Metasound::Frontend::FSubgraphNodeController::FindInputControllerParamsWithVertexName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.h, строка 68 · prototype

```
bool Metasound::Frontend::FSubgraphNodeController::FindInputControllerParamsWithVertexName(const FVertexName & InName,FInputControllerParams & OutParams) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685974)

<a id="sym-685995"></a>

## Metasound::Frontend::FSubgraphNodeController::FindOutputControllerParamsWithVertexName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.h, строка 69 · prototype

```
bool Metasound::Frontend::FSubgraphNodeController::FindOutputControllerParamsWithVertexName(const FVertexName & InName,FOutputControllerParams & OutParams) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685975)

<a id="sym-685996"></a>

## Metasound::Frontend::FSubgraphNodeController::FindInputControllerParamsWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.h, строка 71 · prototype

```
bool Metasound::Frontend::FSubgraphNodeController::FindInputControllerParamsWithID(FGuid InVertexID,FInputControllerParams & OutParams) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685976)

<a id="sym-685997"></a>

## Metasound::Frontend::FSubgraphNodeController::FindOutputControllerParamsWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.h, строка 72 · prototype

```
bool Metasound::Frontend::FSubgraphNodeController::FindOutputControllerParamsWithID(FGuid InVertexID,FOutputControllerParams & OutParams) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685977)

<a id="sym-685998"></a>

## Metasound::Frontend::FSubgraphNodeController::ConformNodeInterfaceToClassInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.h, строка 75 · prototype

```
void Metasound::Frontend::FSubgraphNodeController::ConformNodeInterfaceToClassInterface()
```

[Разбор связанной реализации](symbols-0686.md#sym-685978)

<a id="sym-685999"></a>

## Metasound::Frontend::FSubgraphNodeController::CreateInputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.h, строка 77 · prototype

```
FInputHandle Metasound::Frontend::FSubgraphNodeController::CreateInputController(FGuid InVertexID,FConstVertexAccessPtr InNodeVertexPtr,FConstClassInputAccessPtr InClassInputPtr,FNodeHandle InOwningNode) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685981)

<a id="sym-686000"></a>

## Metasound::Frontend::FSubgraphNodeController::CreateOutputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendSubgraphNodeController.h, строка 78 · prototype

```
FOutputHandle Metasound::Frontend::FSubgraphNodeController::CreateOutputController(FGuid InVertexID,FConstVertexAccessPtr InNodeVertexPtr,FConstClassOutputAccessPtr InClassOutputPtr,FNodeHandle InOwningNode) const
```

[Разбор связанной реализации](symbols-0686.md#sym-685982)

