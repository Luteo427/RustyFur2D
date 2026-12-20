# Записи 1204001–1205000

[По модулям](README.md) · [Предыдущий том](symbols-1204.md) · [Следующий том](symbols-1206.md)

<a id="sym-1204001"></a>

## FName::FName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3426 · function

```
FName::FName(const WIDECHAR * Name,EFindName FindType)
```

AST · строки 3426–3428

```
3427 Инициализирует — : FName(FNameHelper::MakeDetectNumber(MakeUnconvertedView(Name), FindType))
3428 Пустое тело функции.
```

<a id="sym-1204002"></a>

## FName::FName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3430 · function

```
FName::FName(const ANSICHAR * Name,EFindName FindType)
```

AST · строки 3430–3432

```
3431 Инициализирует — : FName(FNameHelper::MakeDetectNumber(MakeUnconvertedView(Name), FindType))
3432 Пустое тело функции.
```

<a id="sym-1204003"></a>

## FName::FName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3434 · function

```
FName::FName(const UTF8CHAR * Name,EFindName FindType)
```

AST · строки 3434–3436

```
3435 Инициализирует — : FName(FNameHelper::MakeDetectNumber(MakeUnconvertedView(Name), FindType))
3436 Пустое тело функции.
```

<a id="sym-1204004"></a>

## FName::FName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3438 · function

```
FName::FName(int32 Len,const WIDECHAR * Name,EFindName FindType)
```

AST · строки 3438–3440

```
3439 Инициализирует — : FName(FNameHelper::MakeDetectNumber(MakeUnconvertedView(Name, Len), FindType))
3440 Пустое тело функции.
```

<a id="sym-1204005"></a>

## FName::FName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3442 · function

```
FName::FName(int32 Len,const ANSICHAR * Name,EFindName FindType)
```

AST · строки 3442–3444

```
3443 Инициализирует — : FName(FNameHelper::MakeDetectNumber(MakeUnconvertedView(Name, Len), FindType))
3444 Пустое тело функции.
```

<a id="sym-1204006"></a>

## FName::FName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3446 · function

```
FName::FName(int32 Len,const UTF8CHAR * Name,EFindName FindType)
```

AST · строки 3446–3448

```
3447 Инициализирует — : FName(FNameHelper::MakeDetectNumber(MakeUnconvertedView(Name, Len), FindType))
3448 Пустое тело функции.
```

<a id="sym-1204007"></a>

## FName::FName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3450 · function

```
FName::FName(const WIDECHAR * Name,int32 InInternalNumber)
```

AST · строки 3450–3452

```
3451 Инициализирует — : FName(FNameHelper::MakeWithInternalNumber(MakeUnconvertedView(Name), FNAME_Add, InInternalNumber))
3452 Пустое тело функции.
```

<a id="sym-1204008"></a>

## FName::FName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3454 · function

```
FName::FName(const ANSICHAR * Name,int32 InInternalNumber)
```

AST · строки 3454–3456

```
3455 Инициализирует — : FName(FNameHelper::MakeWithInternalNumber(MakeUnconvertedView(Name), FNAME_Add, InInternalNumber))
3456 Пустое тело функции.
```

<a id="sym-1204009"></a>

## FName::FName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3458 · function

```
FName::FName(const UTF8CHAR * Name,int32 InInternalNumber)
```

AST · строки 3458–3460

```
3459 Инициализирует — : FName(FNameHelper::MakeWithInternalNumber(MakeUnconvertedView(Name), FNAME_Add, InInternalNumber))
3460 Пустое тело функции.
```

<a id="sym-1204010"></a>

## FName::FName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3462 · function

```
FName::FName(int32 Len,const WIDECHAR * Name,int32 InInternalNumber)
```

AST · строки 3462–3465

```
3463 Инициализирует — : FName(InInternalNumber != NAME_NO_NUMBER_INTERNAL ? FNameHelper::MakeWithInternalNumber(MakeUnconvertedView(Name, Len), FNAME_Add, InInternalNumber) : FNameHelper::MakeDetectNumber(MakeUnconvertedView(Name, Len), FNAME_Add))
3465 Пустое тело функции.
```

<a id="sym-1204011"></a>

## FName::FName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3467 · function

```
FName::FName(int32 Len,const ANSICHAR * Name,int32 InInternalNumber)
```

AST · строки 3467–3470

```
3468 Инициализирует — : FName(InInternalNumber != NAME_NO_NUMBER_INTERNAL ? FNameHelper::MakeWithInternalNumber(MakeUnconvertedView(Name, Len), FNAME_Add, InInternalNumber) : FNameHelper::MakeDetectNumber(MakeUnconvertedView(Name, Len), FNAME_Add))
3470 Пустое тело функции.
```

<a id="sym-1204012"></a>

## FName::FName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3472 · function

```
FName::FName(int32 Len,const UTF8CHAR * Name,int32 InInternalNumber)
```

AST · строки 3472–3475

```
3473 Инициализирует — : FName(InInternalNumber != NAME_NO_NUMBER_INTERNAL ? FNameHelper::MakeWithInternalNumber(MakeUnconvertedView(Name, Len), FNAME_Add, InInternalNumber) : FNameHelper::MakeDetectNumber(MakeUnconvertedView(Name, Len), FNAME_Add))
3475 Пустое тело функции.
```

<a id="sym-1204013"></a>

## FName::FName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3477 · function

```
FName::FName(const TCHAR * Name,int32 InInternalNumber,bool bSplitName)
```

AST · строки 3477–3481

```
3478 Инициализирует — : FName(InInternalNumber == NAME_NO_NUMBER_INTERNAL && bSplitName ? FNameHelper::MakeDetectNumber(MakeUnconvertedView(Name), FNAME_Add) : FNameHelper::MakeWithInternalNumber(MakeUnconvertedView(Name), FNAME_Add, InInternalNumber))
3481 Пустое тело функции.
```

<a id="sym-1204014"></a>

## FName::FName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3483 · function

```
FName::FName(const FNameEntrySerialized & LoadedEntry)
```

AST · строки 3483–3485

```
3484 Инициализирует — : FName(FNameHelper::MakeFromLoaded(LoadedEntry))
3485 Пустое тело функции.
```

<a id="sym-1204015"></a>

## FName::Equals

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3487 · function

```
bool FName::Equals(FName Name,FAnsiStringView View)
```

AST · строки 3487–3490

```
3489 Возвращает FNameHelper::EqualsString(Name, View.GetData(), View.Len())
```

<a id="sym-1204016"></a>

## FName::Equals

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3492 · function

```
bool FName::Equals(FName Name,FWideStringView View)
```

AST · строки 3492–3495

```
3494 Возвращает FNameHelper::EqualsString(Name, View.GetData(), View.Len())
```

<a id="sym-1204017"></a>

## FName::Equals

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3497 · function

```
bool FName::Equals(FName Name,const ANSICHAR * Str)
```

AST · строки 3497–3500

```
3499 Возвращает Equals(Name, FAnsiStringView(Str))
```

<a id="sym-1204018"></a>

## FName::Equals

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3502 · function

```
bool FName::Equals(FName Name,const WIDECHAR * Str)
```

AST · строки 3502–3505

```
3504 Возвращает Equals(Name, FWideStringView(Str))
```

<a id="sym-1204019"></a>

## FName::CompareInternal

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3508 · function

```
int32 FName::CompareInternal(const FName & Other) const
```

AST · строки 3508–3547

```
3510 Ветка препроцессора — #if UE_FNAME_OUTLINE_NUMBER
3511   Если (SearchCase == ESearchCase::IgnoreCase)
3513     Если (GetComparisonIndexInternal() == Other.GetComparisonIndexInternal())
3515       Возвращает 0
3518   Иначе
3520     Если (GetDisplayIndexInternal() == Other.GetDisplayIndexInternal())
3522       Возвращает 0
3527 Объявляет — FNameEntryId A, B;
3528 Если (SearchCase == ESearchCase::IgnoreCase)
3530   Записывает в A значение GetComparisonIndex()
3531   Записывает в B значение Other.GetComparisonIndex()
3533 Иначе
3535   Записывает в A значение GetDisplayIndexFast()
3536   Записывает в B значение Other.GetDisplayIndexFast()
3540 Если (A == B)
3542   Возвращает GetNumber() - Other.GetNumber()
3546 Возвращает CompareDifferentIdsAlphabetically<SearchCase>(A, B)
```

<a id="sym-1204020"></a>

## FName::Compare

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3549 · function

```
int32 FName::Compare(const FName & Other) const
```

AST · строки 3549–3552

```
3551 Возвращает CompareInternal<ESearchCase::IgnoreCase>(Other)
```

<a id="sym-1204021"></a>

## FName::CompareSensitive

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3554 · function

```
int32 FName::CompareSensitive(const FName & Other) const
```

AST · строки 3554–3557

```
3556 Возвращает CompareInternal<ESearchCase::CaseSensitive>(Other)
```

<a id="sym-1204022"></a>

## FName::GetPlainNameString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3559 · function

```
uint32 FName::GetPlainNameString(TCHAR (& OutName)[NAME_SIZE]) const
```

AST · строки 3559–3564

```
3561 Объявляет — const FNameEntry& Entry = *GetDisplayNameEntry();
3562 Вызывает Entry.GetName(OutName)
3563 Возвращает Entry.GetNameLength()
```

<a id="sym-1204023"></a>

## FName::GetPlainNameString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3566 · function

```
FString FName::GetPlainNameString() const
```

AST · строки 3566–3569

```
3568 Возвращает GetDisplayNameEntry()->GetPlainNameString()
```

<a id="sym-1204024"></a>

## FName::GetPlainNameSharedString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3571 · function

```
UE::FSharedString FName::GetPlainNameSharedString() const
```

AST · строки 3571–3574

```
3573 Возвращает GetDisplayNameEntry()->GetPlainNameSharedString()
```

<a id="sym-1204025"></a>

## FName::GetPlainANSIString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3576 · function

```
void FName::GetPlainANSIString(ANSICHAR (& AnsiName)[NAME_SIZE]) const
```

AST · строки 3576–3579

```
3578 Вызывает GetDisplayNameEntry()->GetAnsiName(AnsiName)
```

<a id="sym-1204026"></a>

## FName::GetPlainWIDEString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3581 · function

```
void FName::GetPlainWIDEString(WIDECHAR (& WideName)[NAME_SIZE]) const
```

AST · строки 3581–3584

```
3583 Вызывает GetDisplayNameEntry()->GetWideName(WideName)
```

<a id="sym-1204027"></a>

## FName::GetComparisonNameEntry

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3586 · function

```
const FNameEntry * FName::GetComparisonNameEntry() const
```

AST · строки 3586–3589

```
3588 Возвращает ResolveEntryRecursive(GetComparisonIndexInternal())
```

<a id="sym-1204028"></a>

## FName::GetDisplayNameEntry

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3591 · function

```
const FNameEntry * FName::GetDisplayNameEntry() const
```

AST · строки 3591–3594

```
3593 Возвращает ResolveEntryRecursive(GetDisplayIndexInternal())
```

<a id="sym-1204029"></a>

## FName::ToString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3596 · function

```
FString FName::ToString() const
```

AST · строки 3596–3610

```
3599 Ветка препроцессора — #if !UE_FNAME_OUTLINE_NUMBER
3600   Если (GetNumber() == NAME_NO_NUMBER_INTERNAL)
3603     Возвращает GetDisplayNameEntry()->GetPlainNameString()
3607 Объявляет — FString Out;
3608 Вызывает ToString(Out)
3609 Возвращает Out
```

<a id="sym-1204030"></a>

## FName::ToUtf8String

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3612 · function

```
FUtf8String FName::ToUtf8String() const
```

AST · строки 3612–3626

```
3615 Ветка препроцессора — #if !UE_FNAME_OUTLINE_NUMBER
3616   Если (GetNumber() == NAME_NO_NUMBER_INTERNAL)
3619     Возвращает GetDisplayNameEntry()->GetPlainNameUtf8String()
3623 Объявляет — FUtf8String Out;
3624 Вызывает ToString(Out)
3625 Возвращает Out
```

<a id="sym-1204031"></a>

## LexToString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3628 · function

```
FString LexToString(const FName & Name)
```

Возвращает результат Name.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3628–3631

```
3630 Возвращает Name.ToString()
```

<a id="sym-1204032"></a>

## FName::ToString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3633 · function

```
void FName::ToString(FWideString & Out) const
```

AST · строки 3633–3671

```
3635 Ветка препроцессора — #if UE_FNAME_OUTLINE_NUMBER
3636   Объявляет — FNameEntryId Id = GetDisplayIndexInternal();
3637   Объявляет — const FNameEntry* ThisNameEntry = ResolveEntry(Id);
3638   Если (ThisNameEntry->Header.Len != 0)
3641     Вызывает Out.Reset(ThisNameEntry->GetNameLength())
3642     Вызывает ThisNameEntry->AppendNameToString(Out)
3644   Иначе
3646     Объявляет — const FNameEntry* BaseEntry = ResolveEntry(ThisNameEntry->GetNumberedName().Id);
3647     Вызывает Out.Reset(BaseEntry->GetNameLength() + 6)
3648     Вызывает BaseEntry->AppendNameToString(Out)
3650     Обновляет Out операцией += с TEXT('_')
3651     Вызывает Out.AppendInt(NAME_INTERNAL_TO_EXTERNAL(ThisNameEntry->GetNumber()))
3653   Ветка препроцессора — #else // UE_FNAME_OUTLINE_NUMBER
3655     Объявляет — const FNameEntry* const NameEntry = GetDisplayNameEntry();
3657     Если (GetNumber() == NAME_NO_NUMBER_INTERNAL)
3659       Вызывает Out.Reset(NameEntry->GetNameLength())
3660       Вызывает NameEntry->AppendNameToString(Out)
3662     Иначе
3664       Вызывает Out.Reset(NameEntry->GetNameLength() + 6)
3665       Вызывает NameEntry->AppendNameToString(Out)
3667       Обновляет Out операцией += с TEXT('_')
3668       Вызывает Out.AppendInt(NAME_INTERNAL_TO_EXTERNAL(GetNumber()))
```

<a id="sym-1204033"></a>

## FName::ToString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3673 · function

```
void FName::ToString(FUtf8String & Out) const
```

AST · строки 3673–3711

```
3675 Ветка препроцессора — #if UE_FNAME_OUTLINE_NUMBER
3676   Объявляет — FNameEntryId Id = GetDisplayIndexInternal();
3677   Объявляет — const FNameEntry* ThisNameEntry = ResolveEntry(Id);
3678   Если (ThisNameEntry->Header.Len != 0)
3681     Вызывает Out.Reset(ThisNameEntry->GetNameLengthUtf8())
3682     Вызывает ThisNameEntry->AppendNameToString(Out)
3684   Иначе
3686     Объявляет — const FNameEntry* BaseEntry = ResolveEntry(ThisNameEntry->GetNumberedName().Id);
3687     Вызывает Out.Reset(BaseEntry->GetNameLengthUtf8() + 6)
3688     Вызывает BaseEntry->AppendNameToString(Out)
3690     Обновляет Out операцией += с '_'
3691     Вызывает Out.AppendInt(NAME_INTERNAL_TO_EXTERNAL(ThisNameEntry->GetNumber()))
3693   Ветка препроцессора — #else // UE_FNAME_OUTLINE_NUMBER
3695     Объявляет — const FNameEntry* const NameEntry = GetDisplayNameEntry();
3697     Если (GetNumber() == NAME_NO_NUMBER_INTERNAL)
3699       Вызывает Out.Reset(NameEntry->GetNameLengthUtf8())
3700       Вызывает NameEntry->AppendNameToString(Out)
3702     Иначе
3704       Вызывает Out.Reset(NameEntry->GetNameLengthUtf8() + 6)
3705       Вызывает NameEntry->AppendNameToString(Out)
3707       Обновляет Out операцией += с '_'
3708       Вызывает Out.AppendInt(NAME_INTERNAL_TO_EXTERNAL(GetNumber()))
```

<a id="sym-1204034"></a>

## FName::ToString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3713 · function

```
void FName::ToString(FWideStringBuilderBase & Out) const
```

AST · строки 3713–3717

```
3715 Вызывает Out.Reset()
3716 Вызывает AppendString(Out)
```

<a id="sym-1204035"></a>

## FName::ToString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3719 · function

```
void FName::ToString(FUtf8StringBuilderBase & Out) const
```

AST · строки 3719–3723

```
3721 Вызывает Out.Reset()
3722 Вызывает AppendString(Out)
```

<a id="sym-1204036"></a>

## FName::GetStringLength

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3725 · function

```
uint32 FName::GetStringLength() const
```

AST · строки 3725–3742

```
3727 Объявляет — const FNameEntry& Entry = *GetDisplayNameEntry();
3728 Объявляет — uint32 NameLen = Entry.GetNameLength();
3730 Если (GetNumber() != NAME_NO_NUMBER_INTERNAL)
3735   Обновляет NameLen операцией += с 2
3736   Цикл — for (int32 Num = NAME_INTERNAL_TO_EXTERNAL(GetNumber()); Num >= 10; Num /= 10)
3738     Операция — ++NameLen
3741 Возвращает NameLen
```

<a id="sym-1204037"></a>

## FName::ToStringInternal

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3744 · function

```
uint32 FName::ToStringInternal(TCHAR * Out,const uint32 OutSize) const
```

AST · строки 3744–3774

```
3746 Вызывает check(OutSize > 0)
3747 Объявляет — const uint32 OutLen = OutSize - 1;
3749 Объявляет — const FNameEntry& Entry = *GetDisplayNameEntry();
3750 Объявляет — const uint32 NameLen = Entry.GetNameLength();
3751 Вызывает Entry.GetUnterminatedName(Out, OutLen)
3753 Если (GetNumber() != NAME_NO_NUMBER_INTERNAL && OutLen > NameLen)
3755   Объявляет — int32 SuffixLen = FCString::Snprintf(Out + NameLen, OutSize - NameLen, TEXT("_%d"), NAME_INTERNAL_TO_EXTERNAL(GetNumber()));
3756   Если (SuffixLen < 0)
3759     Возвращает OutLen
3761   Иначе
3764     Возвращает NameLen + SuffixLen
3767 Иначе
3770   Объявляет — uint32 NullIndex = FMath::Min<uint32>(OutLen, NameLen);
3771   Записывает в Out[NullIndex] значение TEXT('\0')
3772   Возвращает NullIndex
```

<a id="sym-1204038"></a>

## FName::AppendString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3776 · function

```
void FName::AppendString(FWideString & Out) const
```

AST · строки 3776–3786

```
3778 Объявляет — const FNameEntry* const NameEntry = GetDisplayNameEntry();
3780 Вызывает NameEntry->AppendNameToString( Out )
3781 Если (GetNumber() != NAME_NO_NUMBER_INTERNAL)
3783   Обновляет Out операцией += с TEXT('_')
3784   Вызывает Out.AppendInt(NAME_INTERNAL_TO_EXTERNAL(GetNumber()))
```

<a id="sym-1204039"></a>

## FName::AppendString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3788 · function

```
void FName::AppendString(FUtf8String & Out) const
```

AST · строки 3788–3798

```
3790 Объявляет — const FNameEntry* const NameEntry = GetDisplayNameEntry();
3792 Вызывает NameEntry->AppendNameToString( Out )
3793 Если (GetNumber() != NAME_NO_NUMBER_INTERNAL)
3795   Обновляет Out операцией += с '_'
3796   Вызывает Out.AppendInt(NAME_INTERNAL_TO_EXTERNAL(GetNumber()))
```

<a id="sym-1204040"></a>

## FName::AppendStringInternal

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3801 · function

```
void FName::AppendStringInternal(StringBuilderType & Out) const
```

AST · строки 3801–3828

```
3803 Ветка препроцессора — #if UE_FNAME_OUTLINE_NUMBER
3804   Объявляет — FNameEntryId Id = GetDisplayIndexInternal();
3805   Объявляет — const FNameEntry* ThisNameEntry = ResolveEntry(GetDisplayIndexInternal());
3807   Если (ThisNameEntry->Header.Len != 0)
3810     Вызывает ThisNameEntry->AppendNameToString(Out)
3812   Иначе
3814     Объявляет — const FNameEntry* BaseEntry = ResolveEntry(ThisNameEntry->GetNumberedName().Id);
3815     Вызывает BaseEntry->AppendNameToString(Out)
3816     Операция — Out << '_' << NAME_INTERNAL_TO_EXTERNAL(ThisNameEntry->GetNumber())
3819   Ветка препроцессора — #else // UE_FNAME_OUTLINE_NUMBER
3820     Вызывает GetDisplayNameEntry()->AppendNameToString(Out)
3822     Объявляет — const int32 InternalNumber = GetNumber();
3823     Если (InternalNumber != NAME_NO_NUMBER_INTERNAL)
3825       Операция — Out << '_' << NAME_INTERNAL_TO_EXTERNAL(InternalNumber)
```

<a id="sym-1204041"></a>

## FName::AppendString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3830 · function

```
void FName::AppendString(FWideStringBuilderBase & Out) const
```

Передаёт управление AppendStringInternal с аргументами Out. Сам вызов записан как отдельная инструкция.

AST · строки 3830–3833

```
3832 Вызывает AppendStringInternal(Out)
```

<a id="sym-1204042"></a>

## FName::AppendString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3835 · function

```
void FName::AppendString(FUtf8StringBuilderBase & Out) const
```

Передаёт управление AppendStringInternal с аргументами Out. Сам вызов записан как отдельная инструкция.

AST · строки 3835–3838

```
3837 Вызывает AppendStringInternal(Out)
```

<a id="sym-1204043"></a>

## FName::TryAppendAnsiString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3840 · function

```
bool FName::TryAppendAnsiString(FAnsiStringBuilderBase & Out) const
```

AST · строки 3840–3858

```
3842 Объявляет — const FNameEntry* const NameEntry = GetDisplayNameEntry();
3844 Если (NameEntry->IsWide())
3846   Возвращает false
3849 Вызывает NameEntry->AppendAnsiNameToString(Out)
3851 Объявляет — const int32 InternalNumber = GetNumber();
3852 Если (InternalNumber != NAME_NO_NUMBER_INTERNAL)
3854   Операция — Out << '_' << NAME_INTERNAL_TO_EXTERNAL(InternalNumber)
3857 Возвращает true
```

<a id="sym-1204044"></a>

## AppendHash

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3860 · function

```
void AppendHash(FBlake3 & Builder,FName In)
```

AST · строки 3860–3874

```
3862 Объявляет — FNameBuffer DecodeBuffer;
3863 Объявляет — FNameStringView NameEntryView = In.GetDisplayNameEntry()->MakeView(DecodeBuffer);
3864 Если (NameEntryView.IsAnsi())
3866   Вызывает Builder.Update(NameEntryView.Ansi, NameEntryView.Len * sizeof(NameEntryView.Ansi[0]))
3868 Иначе
3870   Вызывает Builder.Update(NameEntryView.Wide, NameEntryView.Len * sizeof(NameEntryView.Wide[0]))
3872 Объявляет — int32 Number = INTEL_ORDER64(In.GetNumber());
3873 Вызывает Builder.Update(&Number, sizeof(Number))
```

<a id="sym-1204045"></a>

## FName::DisplayHash

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3876 · function

```
void FName::DisplayHash(FOutputDevice & Ar)
```

AST · строки 3876–3879

```
3878 Вызывает GetNamePool().LogStats(Ar)
```

<a id="sym-1204046"></a>

## FName::SafeString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3881 · function

```
FString FName::SafeString(FNameEntryId InDisplayIndex,int32 InstanceNumber)
```

AST · строки 3881–3903

```
3883 Ветка препроцессора — #if UE_FNAME_OUTLINE_NUMBER
3884   Объявляет — const FNameEntry* Entry = &GetNamePool().Resolve(InDisplayIndex);
3885   Если (!Entry)
3887     Возвращает FString()
3890   Если (InstanceNumber == NAME_NO_NUMBER_INTERNAL)
3893     Возвращает Entry->GetPlainNameString()
3896   Объявляет — TStringBuilder<FName::StringBufferSize> Builder;
3897   Вызывает Entry->AppendNameToString(Builder)
3898   Операция — Builder << TEXT("_") << NAME_INTERNAL_TO_EXTERNAL(InstanceNumber)
3899   Возвращает FString(Builder)
3900   Ветка препроцессора — #else // UE_FNAME_OUTLINE_NUMBER
3901     Возвращает FName(InDisplayIndex, InDisplayIndex, InstanceNumber).ToString()
```

<a id="sym-1204047"></a>

## FName::IsValidXName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3905 · function

```
bool FName::IsValidXName() const
```

AST · строки 3905–3908

```
3907 Возвращает IsValidXName(*this, FString(INVALID_NAME_CHARACTERS), (FText*)nullptr, (const FText*)nullptr)
```

<a id="sym-1204048"></a>

## FName::IsValidXName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3910 · function

```
bool FName::IsValidXName(FText & OutReason) const
```

AST · строки 3910–3913

```
3912 Возвращает IsValidXName(*this, FString(INVALID_NAME_CHARACTERS), &OutReason)
```

<a id="sym-1204049"></a>

## FName::IsValidXName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3915 · function

```
bool FName::IsValidXName(const FName InName,const FString & InInvalidChars,FText * OutReason,const FText * InErrorCtx)
```

AST · строки 3915–3918

```
3917 Возвращает IsValidXName(FNameBuilder(InName), InInvalidChars, OutReason, InErrorCtx)
```

<a id="sym-1204050"></a>

## FName::IsValidXName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3920 · function

```
bool FName::IsValidXName(const TCHAR * InName,const FString & InInvalidChars,FText * OutReason,const FText * InErrorCtx)
```

AST · строки 3920–3923

```
3922 Возвращает IsValidXName(FStringView(InName), InInvalidChars, OutReason, InErrorCtx)
```

<a id="sym-1204051"></a>

## FName::IsValidXName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3925 · function

```
bool FName::IsValidXName(const FString & InName,const FString & InInvalidChars,FText * OutReason,const FText * InErrorCtx)
```

AST · строки 3925–3928

```
3927 Возвращает IsValidXName(FStringView(InName), InInvalidChars, OutReason, InErrorCtx)
```

<a id="sym-1204052"></a>

## FName::IsValidXName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 3930 · function

```
bool FName::IsValidXName(const FStringView & InName,const FString & InInvalidChars,FText * OutReason,const FText * InErrorCtx)
```

AST · строки 3930–4018

```
3932 Если (InName.IsEmpty() || InInvalidChars.IsEmpty())
3934   Возвращает true
3937 Операция — enum class EInvalidCharacters { Space = 32, LineFeed = 10, CarriageReturn = 13, Tab = 9 }
3946 Объявляет — FString MatchedInvalidChars;
3947 Объявляет — TArray<FText> MatchedInvalidWhitespaceChars;
3948 Объявляет — TSet<TCHAR> AlreadyMatchedInvalidChars;
3950 Перебор — for (const TCHAR InvalidChar : InInvalidChars)
3952   Объявляет — int32 InvalidCharIndex = INDEX_NONE;
3953   Если (!AlreadyMatchedInvalidChars.Contains(InvalidChar) && InName.FindChar(InvalidChar, InvalidCharIndex))
3955     Выбор ветви — switch (static_cast<EInvalidCharacters>(InvalidChar))
3957       Ветка EInvalidCharacters::Space
3958         Вызывает MatchedInvalidWhitespaceChars.Add(NSLOCTEXT("Core", "FNameSpaceName", "space"))
3959         Выходит из ближайшего цикла или switch — break;
3960       Ветка EInvalidCharacters::CarriageReturn
3961         Вызывает MatchedInvalidWhitespaceChars.Add(NSLOCTEXT("Core", "FNameCarriageReturnName", "carriage return [\\r]"))
3962         Выходит из ближайшего цикла или switch — break;
3963       Ветка EInvalidCharacters::LineFeed
3964         Вызывает MatchedInvalidWhitespaceChars.Add(NSLOCTEXT("Core", "FNameLineFeedName", "line feed [\\n]"))
3965         Выходит из ближайшего цикла или switch — break;
3966       Ветка EInvalidCharacters::Tab
3967         Вызывает MatchedInvalidWhitespaceChars.Add(NSLOCTEXT("Core", "FNameTabName", "tab"))
3968         Выходит из ближайшего цикла или switch — break;
3969       Ветка default
3970         Вызывает MatchedInvalidChars.AppendChar(InvalidChar)
3972     Вызывает AlreadyMatchedInvalidChars.Add(InvalidChar)
3976 Объявляет — const bool bHasMatchedInvalidWhitespaceChars = MatchedInvalidWhitespaceChars.Num() > 0;
3977 Объявляет — const bool bHasMatchedInvalidChars = MatchedInvalidChars.Len() > 0;
3979 Если (bHasMatchedInvalidChars || bHasMatchedInvalidWhitespaceChars)
3981   Если (OutReason)
3983     Объявляет — FText InvalidWhiteSpaceCharsFText = FText::Join(FText::FromString(TEXT(", ")), MatchedInvalidWhitespaceChars);
3985     Объявляет — FFormatNamedArguments Args;
3986     Вызывает Args.Add(TEXT("ErrorCtx"), InErrorCtx ? *InErrorCtx : NSLOCTEXT("Core", "NameDefaultErrorCtx", "Name"))
3988     Если (bHasMatchedInvalidWhitespaceChars)
3990       Вызывает Args.Add(TEXT("InvalidWhitespaceChars"), InvalidWhiteSpaceCharsFText)
3991       Записывает в *OutReason значение FText::Format(NSLOCTEXT("Core", "NameContainsInvalidWhitespaceCharacters", "{ErrorCtx} may not contain whitespace characters ({InvalidWhitespaceChars})"), Args)
3993     Если (bHasMatchedInvalidChars)
3995       Объявляет — FString InvalidCharacters;
3997       Перебор — for (TCHAR ch : MatchedInvalidChars)
3999         Если (FTextChar::IsWhitespace(ch))
4001           Вызывает InvalidCharacters.Appendf(TEXT(" U+%04X"), ch)
4002           Переходит к следующей итерации — continue;
4004         Вызывает InvalidCharacters.Appendf(TEXT(" %c"), ch)
4006       Вызывает Args.Add(TEXT("InvalidCharacters"), FText::FromString(InvalidCharacters))
4008       Записывает в *OutReason значение bHasMatchedInvalidWhitespaceChars ? FText::Format(NSLOCTEXT("Core", "NameContainsInvalidMixedCharacters", "{ErrorCtx} may not contain whitespace characters ({InvalidWhitespaceChars}) or the following characters:{InvalidCharacters}"), Args) : FText::Format(NSLOCTEXT("Core", "NameContainsInvalidNonwhitespaceCharacters", "{ErrorCtx} may not contain the following characters:{InvalidCharacters}"), Args)
4014   Возвращает false
4017 Возвращает true
```

<a id="sym-1204053"></a>

## FName::IsValidObjectName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4020 · function

```
bool FName::IsValidObjectName(FText & OutReason) const
```

Возвращает результат IsValidXName с аргументами *this, INVALID_OBJECTNAME_CHARACTERS, &OutReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4020–4023

```
4022 Возвращает IsValidXName(*this, INVALID_OBJECTNAME_CHARACTERS, &OutReason)
```

<a id="sym-1204054"></a>

## FName::IsValidGroupName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4025 · function

```
bool FName::IsValidGroupName(FText & OutReason,bool bIsGroupName) const
```

Возвращает результат IsValidXName с аргументами *this, INVALID_LONGPACKAGE_CHARACTERS, &OutReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4025–4028

```
4027 Возвращает IsValidXName(*this, INVALID_LONGPACKAGE_CHARACTERS, &OutReason)
```

<a id="sym-1204055"></a>

## FName::SanitizeWhitespace

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4030 · function

```
FString FName::SanitizeWhitespace(const FString & FNameString)
```

AST · строки 4030–4043

```
4032 Объявляет — FString ReturnStr;
4034 Перебор — for (const TCHAR CurrentChar : FNameString)
4036   Если (!FTextChar::IsWhitespace(CurrentChar) || (CurrentChar == ' ' || CurrentChar =='\t'))
4038     Вызывает ReturnStr.AppendChar(CurrentChar)
4042 Возвращает ReturnStr
```

<a id="sym-1204056"></a>

## operator <<

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4045 · function

```
FWideStringBuilderBase & operator <<(FWideStringBuilderBase & Builder,FNameEntryId Id)
```

Границы Ctags · строки 4045–4049

```
4047 Вызывает FName::GetEntry(Id)->AppendNameToString(Builder)
4048 Возвращает Builder
```

<a id="sym-1204057"></a>

## operator <<

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4051 · function

```
FUtf8StringBuilderBase & operator <<(FUtf8StringBuilderBase & Builder,FNameEntryId Id)
```

Границы Ctags · строки 4051–4055

```
4053 Вызывает FName::GetEntry(Id)->AppendNameToString(Builder)
4054 Возвращает Builder
```

<a id="sym-1204058"></a>

## CheckLazyName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4066 · function

```
void CheckLazyName(const CharType (& Literal)[N])
```

AST с фрагментами · строки 4066–4085

```
4068 Вызывает NAME_CHECK(FName(Literal) == FLazyName(Literal))
4069 Вызывает NAME_CHECK(FLazyName(Literal) == FName(Literal))
4070 Вызывает NAME_CHECK(FLazyName(Literal) == FLazyName(Literal))
4071 Вызывает NAME_CHECK(FName(Literal) == FLazyName(Literal).Resolve())
4073 Объявляет — CharType Literal2[N];
4074 Вызывает FMemory::Memcpy(Literal2, Literal)
4075 Вызывает NAME_CHECK(FLazyName(Literal) == FLazyName(Literal2))
4077 Фрагмент с неоднозначным синтаксисом — constexpr ESearchCase::Type ComparisonMode =
4078 Ветка препроцессора — #if WITH_CASE_PRESERVING_NAME
4079   Операция — ESearchCase::CaseSensitive
4080   Ветка препроцессора — #else
4081     Операция — ESearchCase::IgnoreCase
4084 Вызывает NAME_CHECK(WriteToString<64>(FLazyName(Literal).Resolve()).ToView().Equals(WriteToString<64>(Literal).ToView(), ComparisonMode))
```

<a id="sym-1204059"></a>

## TestNameBatch

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4087 · prototype

```
void TestNameBatch()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204150)

<a id="sym-1204060"></a>

## FNameAutoTestTruncateHelper::TestInner

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4095 · function

```
void FNameAutoTestTruncateHelper::TestInner()
```

AST · строки 4095–4134

```
4097 Объявляет — TCHAR CanaryValue;
4098 Вызывает FMemory::Memset(&CanaryValue, 0xaa, sizeof(CanaryValue))
4102 Объявляет — struct { TCHAR Data[RequiredLen + 1]; TCHAR Canary; } Buffer;
4103 Вызывает FMemory::Memset(&Buffer, 0xaa, sizeof(Buffer))
4105 Объявляет — uint32 Len = FName(TestStr).ToStringTruncate(Buffer.Data);
4106 Если (RequiredLen >= TestStrLen)
4109   Вызывает NAME_CHECK(Len == TestStrLen)
4111 Иначе
4114   Вызывает NAME_CHECK(Len == RequiredLen)
4117 Цикл — for (uint32 Index = 0; Index <= RequiredLen; ++Index)
4119   Если (Index < Len)
4121     Вызывает NAME_CHECK(Buffer.Data[Index] == TestStr[Index])
4123   Иначе
4123     Если (Index == Len)
4125       Вызывает NAME_CHECK(Buffer.Data[Index] == 0)
4127     Иначе
4129       Вызывает NAME_CHECK(Buffer.Data[Index] == CanaryValue)
4133 Вызывает NAME_CHECK(Buffer.Canary == CanaryValue)
```

<a id="sym-1204061"></a>

## FNameAutoTestTruncateHelper::TestOuter

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4137 · function

```
void FNameAutoTestTruncateHelper::TestOuter(std::index_sequence<Ints...>)
```

AST · строки 4137–4140

```
4139 Операция — (TestInner<Ints>(), ...)
```

<a id="sym-1204062"></a>

## FNameAutoTestTruncateHelper::Run

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4142 · function

```
void FNameAutoTestTruncateHelper::Run()
```

AST · строки 4142–4145

```
4144 Вызывает TestOuter(std::make_index_sequence<TestStrLen + 4>())
```

<a id="sym-1204063"></a>

## NullName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4214 · prototype

```
const FName NullName(static_cast<ANSICHAR * > (nullptr))
```

Реализация для этой записи пока не установлена.

<a id="sym-1204064"></a>

## FName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4225 · prototype

```
NAME_CHECK (.ToEName ()) FName()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 5621](symbols-1205.md#sym-1204150) · [строка 1633](symbols-1233.md#sym-1232830) · [строка 1638](symbols-1233.md#sym-1232831)

<a id="sym-1204065"></a>

## FName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4226 · prototype

```
NAME_CHECK (* .ToEName ()==NAME_None) FName()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 5621](symbols-1205.md#sym-1204150) · [строка 1633](symbols-1233.md#sym-1232830) · [строка 1638](symbols-1233.md#sym-1232831)

<a id="sym-1204066"></a>

## Cylinder

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4246 · prototype

```
const FName Cylinder(NAME_Cylinder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1204067"></a>

## Add

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4312 · prototype

```
Names. Add(FooWide)
```

Реализация для этой записи пока не установлена.

<a id="sym-1204068"></a>

## Algo::Sort

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4313 · prototype

```
Algo::Sort(Names,FNameLexicalLess ())
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 688](symbols-1189.md#sym-1188492) · [строка 414](symbols-1190.md#sym-1189153) · [строка 132](symbols-1190.md#sym-1189567) · [строка 44](symbols-1190.md#sym-1189568)

<a id="sym-1204069"></a>

## FName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4323 · prototype

```
NAME_CHECK (==TEXTVIEW ("None")) FName()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 5621](symbols-1205.md#sym-1204150) · [строка 1633](symbols-1233.md#sym-1232830) · [строка 1638](symbols-1233.md#sym-1232831)

<a id="sym-1204070"></a>

## FName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4324 · prototype

```
NAME_CHECK (==TEXTVIEW ("none")) FName()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 5621](symbols-1205.md#sym-1204150) · [строка 1633](symbols-1233.md#sym-1232830) · [строка 1638](symbols-1233.md#sym-1232831)

<a id="sym-1204071"></a>

## FName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4325 · prototype

```
NAME_CHECK (==TEXTVIEW ("")) FName()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 5621](symbols-1205.md#sym-1204150) · [строка 1633](symbols-1233.md#sym-1232830) · [строка 1638](symbols-1233.md#sym-1232831)

<a id="sym-1204072"></a>

## FName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4326 · prototype

```
NAME_CHECK (==FStringView ()) FName()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 5621](symbols-1205.md#sym-1204150) · [строка 1633](symbols-1233.md#sym-1232830) · [строка 1638](symbols-1233.md#sym-1232831)

<a id="sym-1204073"></a>

## FName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4345 · prototype

```
NAME_CHECK (==TEXTVIEW ("_123")) FName()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 5621](symbols-1205.md#sym-1204150) · [строка 1633](symbols-1233.md#sym-1232830) · [строка 1638](symbols-1233.md#sym-1232831)

<a id="sym-1204074"></a>

## FNameAutoTestTruncateHelper::Run

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4354 · prototype

```
FNameAutoTestTruncateHelper::Run()
```

Комментарий исходника

```
Check truncating ToString functions
```

<a id="sym-1204075"></a>

## TestNameBatch

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4382 · prototype

```
TestNameBatch()
```

Реализация для этой записи пока не установлена.

<a id="sym-1204076"></a>

## NAME_CHECK

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4417 · prototype

```
NAME_CHECK(b32WasSet)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 4068](symbols-1205.md#sym-1204058) · [строка 4422](symbols-1205.md#sym-1204077) · [строка 4431](symbols-1205.md#sym-1204078)

<a id="sym-1204077"></a>

## __anon395176610d02

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4421 · function

```
__anon395176610d02(uint32 Index)
```

Лямбда AST · строки 4421–4424

```
4420 Захват лямбды — [&]
4422 Вызывает NAME_CHECK(Index == SetBits[Expected])
4423 Операция — ++Expected
```

<a id="sym-1204078"></a>

## __anon395176610e02

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4430 · function

```
__anon395176610e02(uint32 Index)
```

Лямбда AST · строки 4430–4432

```
4429 Захват лямбды — [&]
4431 Вызывает NAME_CHECK(Index != 1023)
```

<a id="sym-1204079"></a>

## FNameEntry::Write

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4445 · function

```
void FNameEntry::Write(FArchive & Ar) const
```

AST · строки 4445–4453

```
4448 Вызывает checkf(!Ar.IsLoading(), TEXT("FNameEntry does not support reading from an archive. Serialize into a FNameEntrySerialized and construct a FNameEntry from that."))
4451 Объявляет — FNameEntrySerialized EntrySerialized(*this);
4452 Операция — Ar << EntrySerialized
```

<a id="sym-1204080"></a>

## operator <<

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4457 · function

```
FArchive & operator <<(FArchive & Ar,FNameEntrySerialized & E)
```

Границы Ctags · строки 4457–4512

```
4459 Если (Ar.IsLoading())
4461   Объявляет — const int64 MaxSerialize = Ar.GetMaxSerializeSize();
4462   Объявляет — const int32 MaxSize = MaxSerialize > 0 ? static_cast<int32>(FMath::Min(MaxSerialize, int64(NAME_SIZE))) : NAME_SIZE;
4466   Объявляет — int32 StringLen;
4467   Операция — Ar << StringLen
4469   Если ((StringLen < -MaxSize) | (StringLen > MaxSize))
4471     Вызывает Ar.SetCriticalError()
4472     Вызывает UE_LOGF(LogUnrealNames, Error, "String is too long")
4473     Возвращает Ar
4477   Записывает в E.bIsWide значение StringLen < 0
4478   Если (E.bIsWide)
4480     Записывает в StringLen значение -StringLen
4483     Объявляет — WIDECHAR* WideName = const_cast<WIDECHAR*>(E.GetWideName());
4486     Объявляет — auto Sink = StringMemoryPassthru<UCS2CHAR>(WideName, StringLen, StringLen);
4487     Вызывает Ar.Serialize(Sink.Get(), StringLen * sizeof(UCS2CHAR))
4488     Вызывает Sink.Apply()
4490   Иначе
4493     Объявляет — ANSICHAR* AnsiName = const_cast<ANSICHAR*>(E.GetAnsiName());
4494     Вызывает Ar.Serialize(AnsiName, StringLen)
4497   Объявляет — uint16 DummyHashes[2];
4498   Объявляет — uint32 SkipPastHashBytes = (Ar.UEVer() >= VER_UE4_NAME_HASHES_SERIALIZED) * sizeof(DummyHashes);
4499   Вызывает Ar.Serialize(&DummyHashes, SkipPastHashBytes)
4501 Иначе
4505   Объявляет — FString Str = E.GetPlainNameString();
4506   Операция — Ar << Str
4507   Операция — Ar << E.NonCasePreservingHash
4508   Операция — Ar << E.CasePreservingHash
4511 Возвращает Ar
```

<a id="sym-1204081"></a>

## FNameEntry::DebugDump

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4514 · function

```
void FNameEntry::DebugDump(FOutputDevice & Out) const
```

AST с фрагментами · строки 4514–4531

```
4516 Ветка препроцессора — #if UE_FNAME_OUTLINE_NUMBER
4517   Если (IsNumbered())
4519     Объявляет — TCHAR Buffer[NAME_SIZE];
4520     Объявляет — const FNameEntry& BaseEntry = GetNamePool().Resolve(GetNumberedName().Id);
4521     Вызывает BaseEntry.GetName(Buffer)
4522     Вызывает Out.Logf(TEXT("%s_%d"), Buffer, NAME_INTERNAL_TO_EXTERNAL(GetNumberedName().Number))
4524   Фрагмент с неоднозначным синтаксисом — else
4527 Объявляет — TCHAR Buffer[NAME_SIZE];
4528 Вызывает GetName(Buffer)
4529 Вызывает Out.Log(Buffer)
```

<a id="sym-1204082"></a>

## FNameEntryId::FromValidEName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4533 · function

```
FNameEntryId FNameEntryId::FromValidEName(EName Ename)
```

AST · строки 4533–4536

```
4535 Возвращает GetNamePool().Find(Ename)
```

<a id="sym-1204083"></a>

## FName::CreateNumberedName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4539 · function

```
FName FName::CreateNumberedName(FNameEntryId ComparisonId,FNameEntryId DisplayId,int32 InInternalNumber)
```

AST · строки 4539–4548

```
4542 Ветка препроцессора — #if WITH_CASE_PRESERVING_NAME
4543   Вызывает checkName(ResolveEntry(DisplayId)->ComparisonId == ComparisonId)
4545 Вызывает checkName(ResolveEntry(ComparisonId)->IsNumbered() == false)
4547 Возвращает FNameHelper::MakeWithInternalNumber(FNameEntryIds{ ComparisonId, DisplayId }, FNAME_Add, InInternalNumber)
```

<a id="sym-1204084"></a>

## FNameEntryId::FromValidENamePostInit

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4551 · function

```
FNameEntryId FNameEntryId::FromValidENamePostInit(EName Ename)
```

AST · строки 4551–4554

```
4553 Возвращает GetNamePoolPostInit().Find(Ename)
```

<a id="sym-1204085"></a>

## FName::TearDown

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4556 · function

```
void FName::TearDown()
```

AST · строки 4556–4565

```
4558 Вызывает check(IsInGameThread())
4560 Если (bNamePoolInitialized)
4562   Вызывает GetNamePoolPostInit().~FNamePool()
4563   Записывает в bNamePoolInitialized значение false
```

<a id="sym-1204086"></a>

## FLazyName::Resolve

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4567 · function

```
FName FLazyName::Resolve() const
```

AST · строки 4567–4610

```
4570 Объявляет — FLiteralOrName Copy = Either;
4572 Если (Copy.IsName())
4574   Объявляет — FNameEntryId ComparisonId = Copy.GetComparisonId();
4575   Объявляет — FNameEntryId DisplayId = Copy.GetDisplayId();
4576   Ветка препроцессора — #if UE_FNAME_OUTLINE_NUMBER
4577     Возвращает FNameHelper::MakeWithInternalNumber(FNameEntryIds{ ComparisonId, DisplayId }, FNAME_Add, Number)
4578     Ветка препроцессора — #else // UE_FNAME_OUTLINE_NUMBER
4579       Возвращает FName(ComparisonId, DisplayId, Number)
4584 Объявляет — FName FullName;
4585 Выбор ветви — switch (LiteralType)
4587   Ветка ELiteralType::AnsiLiteral
4588     Записывает в FullName значение FName(Copy.AnsiLiteral)
4589     Выходит из ближайшего цикла или switch — break;
4590   Ветка ELiteralType::Utf8Literal
4591     Записывает в FullName значение FName(Copy.Utf8Literal)
4592     Выходит из ближайшего цикла или switch — break;
4593   Ветка ELiteralType::WideLiteral
4594     Записывает в FullName значение FName(Copy.WideLiteral)
4595     Выходит из ближайшего цикла или switch — break;
4596   Ветка default
4596     Вызывает checkNoEntry()
4597     Выходит из ближайшего цикла или switch — break;
4599 Объявляет — FNameEntryId ComparisonId = FullName.GetComparisonIndex();
4600 Объявляет — FNameEntryId DisplayId = FullName.GetDisplayIndex();
4603 Записывает в Either.PackedName значение FLiteralOrName::PackName(ComparisonId, DisplayId)
4605 Ветка препроцессора — #if UE_FNAME_OUTLINE_NUMBER
4606   Возвращает FNameHelper::MakeWithInternalNumber(FNameEntryIds{ ComparisonId, DisplayId}, FNAME_Add, Number)
4607   Ветка препроцессора — #else // UE_FNAME_OUTLINE_NUMBER
4608     Возвращает FName(ComparisonId, DisplayId, Number)
```

<a id="sym-1204087"></a>

## FLazyName::ToString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4612 · function

```
FString FLazyName::ToString() const
```

AST · строки 4612–4615

```
4614 Возвращает Resolve().ToString()
```

<a id="sym-1204088"></a>

## FLazyName::ToUtf8String

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4617 · function

```
FUtf8String FLazyName::ToUtf8String() const
```

AST · строки 4617–4620

```
4619 Возвращает Resolve().ToUtf8String()
```

<a id="sym-1204089"></a>

## FLazyName::CallParseNumber

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4623 · function

```
uint32 FLazyName::CallParseNumber(const CharType * Literal,int32 Len)
```

Возвращает результат UE::Core::Private::ParseNumberFromName с аргументами Literal, Len. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4623–4626

```
4625 Возвращает UE::Core::Private::ParseNumberFromName(Literal, Len)
```

<a id="sym-1204090"></a>

## FLazyName::UEOpEquals

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4632 · function

```
bool FLazyName::UEOpEquals(const FLazyName & Rhs) const
```

AST · строки 4632–4675

```
4635 Объявляет — FLiteralOrName LhsEither = Either;
4636 Объявляет — FLiteralOrName RhsEither = Rhs.Either;
4639 Если (LhsEither.IsName() || RhsEither.IsName())
4641   Возвращает Resolve() == Rhs.Resolve()
4645 Если (LhsEither.AnsiLiteral == RhsEither.AnsiLiteral)
4647   Возвращает true
4650 Объявляет — ELiteralType LhsType = LiteralType;
4651 Объявляет — ELiteralType RhsType = Rhs.LiteralType;
4654 Если (RhsType < LhsType)
4656   Вызывает Swap(LhsType, RhsType)
4657   Вызывает Swap(LhsEither, RhsEither)
4660 Если (RhsType == ELiteralType::WideLiteral)
4662   Выбор ветви — switch (LhsType)
4664     Ветка ELiteralType::AnsiLiteral
4665       Возвращает FPlatformString::Stricmp(LhsEither.AnsiLiteral, RhsEither.WideLiteral) == 0
4666     Ветка ELiteralType::WideLiteral
4667       Возвращает FPlatformString::Stricmp(LhsEither.WideLiteral, RhsEither.WideLiteral) == 0
4668     Ветка ELiteralType::Utf8Literal
4669       Возвращает FPlatformString::Stricmp(*WriteToString<FName::StringBufferSize>(LhsEither.Utf8Literal), RhsEither.WideLiteral) == 0
4672 Возвращает (RhsType == ELiteralType::Utf8Literal) ? FPlatformString::Stricmp(LhsEither.Utf8Literal, RhsEither.Utf8Literal) == 0 : FPlatformString::Stricmp(LhsEither.AnsiLiteral, RhsEither.AnsiLiteral) == 0
```

<a id="sym-1204091"></a>

## FDisplayNameEntryId::ToDisplayId

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4681 · function

```
FNameEntryId FDisplayNameEntryId::ToDisplayId() const
```

Возвращает результат GetDisplayId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4681–4684

```
4683 Возвращает GetDisplayId()
```

<a id="sym-1204092"></a>

## FDisplayNameEntryId::FromComparisonId

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4686 · function

```
FDisplayNameEntryId FDisplayNameEntryId::FromComparisonId(FNameEntryId ComparisonId)
```

Возвращает результат FDisplayNameEntryId с аргументами ComparisonId, ComparisonId. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4686–4689

```
4688 Возвращает FDisplayNameEntryId(ComparisonId, ComparisonId)
```

<a id="sym-1204093"></a>

## FDisplayNameEntryId::GetLoadedComparisonId

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4693 · function

```
FNameEntryId FDisplayNameEntryId::GetLoadedComparisonId() const
```

AST · строки 4693–4697

```
4695 Вызывает checkf(SameIds(), TEXT("SetLoadedComparisonId() should've been called at this point. The display id should not have been created yet. "))
4696 Возвращает GetComparisonId()
```

<a id="sym-1204094"></a>

## FDisplayNameEntryId::SetLoadedDifferentDisplayId

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4699 · function

```
void FDisplayNameEntryId::SetLoadedDifferentDisplayId(FNameEntryId Id)
```

AST · строки 4699–4704

```
4701 Операция — static_assert((FNameEntryIdMask & DifferentIdsFlag) == 0u);
4702 Вызывает check((Id.ToUnstableInt() & DifferentIdsFlag) == 0u)
4703 Записывает в Value значение Id.ToUnstableInt() | DifferentIdsFlag
```

<a id="sym-1204095"></a>

## FDisplayNameEntryId::SetLoadedComparisonId

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4706 · function

```
void FDisplayNameEntryId::SetLoadedComparisonId(FNameEntryId Id)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_CASE_PRESERVING_NAME
```

AST · строки 4706–4710

```
4708 Вызывает check((Id.ToUnstableInt() & DifferentIdsFlag) == 0u)
4709 Записывает в Value значение Id.ToUnstableInt()
```

<a id="sym-1204096"></a>

## FDisplayNameEntryId::SetLoadedComparisonId

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4714 · function

```
void FDisplayNameEntryId::SetLoadedComparisonId(FNameEntryId InId)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_CASE_PRESERVING_NAME → #else
```

Выполняет присваивание Id из InId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4714–4717

```
4716 Записывает в Id значение InId
```

<a id="sym-1204097"></a>

## CanCastUtf16ToWideCharWithoutConversion

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4722 · function

```
bool CanCastUtf16ToWideCharWithoutConversion()
```

AST · строки 4722–4729

```
4724 Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
4725   Возвращает sizeof(WIDECHAR) == sizeof(UTF16CHAR)
4726   Ветка препроцессора — #else
4727     Возвращает false
```

<a id="sym-1204098"></a>

## FNameSerializedView::FNameSerializedView

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4739 · function

```
FNameSerializedView::FNameSerializedView(const ANSICHAR * InStr,uint32 InLen)
```

AST · строки 4739–4743

```
4740 Инициализирует — : Ansi(InStr) , Len(InLen) , bIsUtf16(false)
4743 Пустое тело функции.
```

<a id="sym-1204099"></a>

## FNameSerializedView::FNameSerializedView

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4745 · function

```
FNameSerializedView::FNameSerializedView(const UTF16CHAR * InStr,uint32 InLen)
```

AST · строки 4745–4749

```
4746 Инициализирует — : Utf16(InStr) , Len(InLen) , bIsUtf16(true)
4749 Пустое тело функции.
```

<a id="sym-1204100"></a>

## FNameSerializedView::FNameSerializedView

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4751 · function

```
FNameSerializedView::FNameSerializedView(const uint8 * InData,uint32 InLen,bool bInUtf16)
```

AST · строки 4751–4755

```
4752 Инициализирует — : Data(InData) , Len(InLen) , bIsUtf16(bInUtf16)
4755 Пустое тело функции.
```

<a id="sym-1204101"></a>

## FNameSerializedView::NumBytes

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4767 · function

```
uint32 FNameSerializedView::NumBytes() const
```

AST · строки 4767–4770

```
4769 Возвращает bIsUtf16 ? sizeof(UTF16CHAR) * Len : sizeof(ANSICHAR) * Len
```

<a id="sym-1204102"></a>

## FNameSerializedView::CastToNameView

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4772 · function

```
FNameStringView FNameSerializedView::CastToNameView() const
```

AST · строки 4772–4776

```
4774 Вызывает check(CanCastUtf16ToWideCharWithoutConversion())
4775 Возвращает FNameStringView(Data, Len, /* bIsWide */ bIsUtf16)
```

<a id="sym-1204103"></a>

## AddUninitializedBytes

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4779 · function

```
uint8 * AddUninitializedBytes(TArray<uint8> & Out,uint32 Bytes)
```

AST · строки 4779–4783

```
4781 Объявляет — uint32 OldNum = Out.AddUninitialized(Bytes);
4782 Возвращает Out.GetData() + OldNum
```

<a id="sym-1204104"></a>

## AddUninitializedElements

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4786 · function

```
T * AddUninitializedElements(TArray<uint8> & Out,uint32 Num)
```

AST · строки 4786–4790

```
4788 Вызывает check(Out.Num() % alignof(T) == 0)
4789 Возвращает reinterpret_cast<T*>(AddUninitializedBytes(Out, Num * sizeof(T)))
```

<a id="sym-1204105"></a>

## AddValue

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4793 · function

```
void AddValue(TArray<uint8> & Out,T Value)
```

AST · строки 4793–4796

```
4795 Записывает в *AddUninitializedElements<T>(Out, 1) значение Value
```

<a id="sym-1204106"></a>

## GetRequiredUtf16Padding

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4798 · function

```
uint32 GetRequiredUtf16Padding(const uint8 * Ptr)
```

AST · строки 4798–4801

```
4800 Возвращает UPTRINT(Ptr) & 1u
```

<a id="sym-1204107"></a>

## FSerializedNameHeader::FSerializedNameHeader

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4805 · function

```
FSerializedNameHeader::FSerializedNameHeader()
```

AST · строки 4805–4805

```
4805 Пустое тело функции.
```

<a id="sym-1204108"></a>

## FSerializedNameHeader::FSerializedNameHeader

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4806 · function

```
FSerializedNameHeader::FSerializedNameHeader(uint32 Len,bool bIsUtf16)
```

AST · строки 4806–4813

```
4808 Операция — static_assert(NAME_SIZE < 0x8000u, "");
4809 Вызывает check(Len < NAME_SIZE)
4811 Записывает в Data[0] значение uint8(bIsUtf16) << 7 | static_cast<uint8>(Len >> 8)
4812 Записывает в Data[1] значение static_cast<uint8>(Len)
```

<a id="sym-1204109"></a>

## FSerializedNameHeader::IsUtf16

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4815 · function

```
uint8 FSerializedNameHeader::IsUtf16() const
```

AST · строки 4815–4818

```
4817 Возвращает Data[0] & 0x80u
```

<a id="sym-1204110"></a>

## FSerializedNameHeader::Len

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4820 · function

```
uint32 FSerializedNameHeader::Len() const
```

AST · строки 4820–4823

```
4822 Возвращает ((Data[0] & 0x7Fu) << 8) + Data[1]
```

<a id="sym-1204111"></a>

## FSerializedNameHeader::NumBytes

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4825 · function

```
uint32 FSerializedNameHeader::NumBytes() const
```

AST · строки 4825–4828

```
4827 Возвращает IsUtf16() ? sizeof(UTF16CHAR) * Len() : sizeof(ANSICHAR) * Len()
```

<a id="sym-1204112"></a>

## LoadNameHeader

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4833 · function

```
FNameSerializedView LoadNameHeader(const uint8 * & InOutIt)
```

AST · строки 4833–4850

```
4835 Объявляет — const FSerializedNameHeader& Header = *reinterpret_cast<const FSerializedNameHeader*>(InOutIt);
4836 Объявляет — const uint8* NameData = InOutIt + sizeof(FSerializedNameHeader);
4837 Объявляет — const uint32 Len = Header.Len();
4839 Если (Header.IsUtf16())
4841   Обновляет NameData операцией += с GetRequiredUtf16Padding(NameData)
4842   Записывает в InOutIt значение NameData + Len * sizeof(UTF16CHAR)
4843   Возвращает FNameSerializedView(NameData, Len, /* UTF16 */ true)
4845 Иначе
4847   Записывает в InOutIt значение NameData + Len * sizeof(ANSICHAR)
4848   Возвращает FNameSerializedView(NameData, Len, /* UTF16 */ false)
```

<a id="sym-1204113"></a>

## SaveHeaderAndName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4854 · function

```
void SaveHeaderAndName(TArray<uint8> & Out,FNameStringView Name)
```

AST · строки 4854–4867

```
4857 Объявляет — uint32 PadBytes = Name.bIsWide ? (Out.Num() + sizeof(FSerializedNameHeader)) % sizeof(UTF16CHAR) : 0;
4858 Объявляет — uint32 NameBytes = Name.BytesWithoutTerminator();
4860 Объявляет — uint8* HeaderData = AddUninitializedBytes(Out, sizeof(FSerializedNameHeader) + PadBytes + NameBytes);
4861 Объявляет — uint8* PadData = HeaderData + sizeof(FSerializedNameHeader);
4862 Объявляет — uint8* NameData = PadData + PadBytes;
4864 Операция — new (HeaderData) FSerializedNameHeader(Name.Len, Name.bIsWide)
4865 Вызывает FMemory::Memzero(PadData, PadBytes)
4866 Вызывает FMemory::Memcpy(NameData, Name.Data, NameBytes)
```

<a id="sym-1204114"></a>

## SaveNameBatch

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4869 · function

```
void SaveNameBatch(TConstArrayView<FDisplayNameEntryId> Names,TArray<uint8> & OutNameData,TArray<uint8> & OutHashData)
```

AST · строки 4869–4887

```
4871 Вызывает OutNameData.Empty(/* average bytes per name guesstimate */ 40 * Names.Num())
4872 Вызывает OutHashData.Empty((/* hash version */ 1 + Names.Num()) * sizeof(uint64))
4875 Вызывает AddValue(OutHashData, INTEL_ORDER64(FNameHash::AlgorithmId))
4878 Объявляет — FNameBuffer CustomDecodeBuffer;
4879 Перебор — for (FDisplayNameEntryId EntryId : Names)
4881   Объявляет — FNameStringView Name = GetNamePoolPostInit().Resolve(EntryId.ToDisplayId()).MakeView(CustomDecodeBuffer);
4883   Вызывает SaveHeaderAndName(OutNameData, Name)
4885   Вызывает AddValue(OutHashData, GenerateLowerCaseHash(Name))
```

<a id="sym-1204115"></a>

## SaveNameBatch

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4889 · function

```
void SaveNameBatch(TConstArrayView<FDisplayNameEntryId> Names,FArchive & Ar)
```

AST · строки 4889–4928

```
4892 Объявляет — uint32 Num = Names.Num();
4893 Операция — Ar << Num
4895 Если (Num == 0)
4897   Завершает вызов без значения
4901 Объявляет — TArray<uint64> Hashes;
4902 Объявляет — TArray<FSerializedNameHeader> Headers;
4903 Объявляет — TArray<uint8> Strings;
4904 Вызывает Hashes.Reserve(Num)
4905 Вызывает Headers.Reserve(Num)
4906 Вызывает Strings.Reserve(Num * 40 /* guesstimate */)
4908 Объявляет — FNameBuffer Buffer;
4909 Перебор — for (FDisplayNameEntryId EntryId : Names)
4911   Объявляет — FNameStringView Name = GetNamePoolPostInit().Resolve(EntryId.ToDisplayId()).MakeView(Buffer);
4913   Вызывает Hashes.Add(GenerateLowerCaseHash(Name))
4914   Вызывает Headers.Add(FSerializedNameHeader(Name.Len, Name.bIsWide))
4915   Вызывает Strings.Append(reinterpret_cast<const uint8*>(Name.Data), Name.BytesWithoutTerminator())
4919 Объявляет — uint32 NumStringBytes = Strings.Num();
4920 Операция — Ar << NumStringBytes
4922 Объявляет — uint64 HashVersion = FNameHash::AlgorithmId;
4923 Операция — Ar << HashVersion
4925 Вызывает Ar.Serialize(Hashes.GetData(), Num * Hashes.GetTypeSize())
4926 Вызывает Ar.Serialize(Headers.GetData(), Num * Headers.GetTypeSize())
4927 Вызывает Ar.Serialize(Strings.GetData(), Strings.Num())
```

<a id="sym-1204116"></a>

## ReserveNameBatch

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4932 · function

```
FORCENOINLINE void ReserveNameBatch(uint32 NameDataBytes,uint32 HashDataBytes)
```

AST · строки 4932–4938

```
4934 Объявляет — uint32 NumEntries = HashDataBytes / sizeof(uint64) - 1;
4936 Объявляет — auto AddSlack = [](uint64 In){ return static_cast<uint32>(In * 6 / 5); };
4937 Вызывает GetNamePoolPostInit().Reserve(AddSlack(NameDataBytes), AddSlack(NumEntries))
```

<a id="sym-1204117"></a>

## ReserveNameBatch::__anon395176611002

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4936 · function

```
ReserveNameBatch::__anon395176611002(uint64 In)
```

Лямбда AST · строки 4936–4936

```
4936 Захват лямбды — []
4936 Возвращает static_cast<uint32>(In * 6 / 5)
```

<a id="sym-1204118"></a>

## BatchLoadNameWithoutHash

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4940 · function

```
FDisplayNameEntryId BatchLoadNameWithoutHash(const UTF16CHAR * Str,uint32 Len)
```

AST · строки 4940–4951

```
4942 Объявляет — WIDECHAR Temp[NAME_SIZE];
4943 Цикл — for (uint32 Idx = 0; Idx < Len; ++Idx)
4945   Записывает в Temp[Idx] значение INTEL_ORDER16(Str[Idx])
4948 Объявляет — FNameStringView Name(Temp, Len);
4949 Объявляет — FNameHash Hash = HashName<ENameCase::IgnoreCase>(Name);
4950 Возвращает GetNamePoolPostInit().StoreValue(FNameComparisonValue(Name, Hash))
```

<a id="sym-1204119"></a>

## BatchLoadNameWithoutHash

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4953 · function

```
FDisplayNameEntryId BatchLoadNameWithoutHash(const ANSICHAR * Str,uint32 Len)
```

AST · строки 4953–4958

```
4955 Объявляет — FNameStringView Name(Str, Len);
4956 Объявляет — FNameHash Hash = HashName<ENameCase::IgnoreCase>(Name);
4957 Возвращает GetNamePoolPostInit().StoreValue(FNameComparisonValue(Name, Hash))
```

<a id="sym-1204120"></a>

## BatchLoadNameWithoutHash

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4960 · function

```
FDisplayNameEntryId BatchLoadNameWithoutHash(const FNameSerializedView & Name)
```

AST · строки 4960–4964

```
4962 Возвращает Name.bIsUtf16 ? BatchLoadNameWithoutHash(Name.Utf16, Name.Len) : BatchLoadNameWithoutHash(Name.Ansi, Name.Len)
```

<a id="sym-1204121"></a>

## BatchLoadNameWithHash

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4967 · function

```
FDisplayNameEntryId BatchLoadNameWithHash(const CharType * Str,uint32 Len,uint64 InHash)
```

AST · строки 4967–4973

```
4969 Объявляет — FNameStringView Name(Str, Len);
4970 Объявляет — FNameHash Hash(Str, Len, InHash);
4971 Вызывает checkfSlow(Hash == HashName<ENameCase::IgnoreCase>(Name), TEXT("Precalculated hash was wrong"))
4972 Возвращает GetNamePoolPostInit().StoreValue(FNameComparisonValue(Name, Hash))
```

<a id="sym-1204122"></a>

## BatchLoadNameWithHash

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4975 · function

```
FDisplayNameEntryId BatchLoadNameWithHash(const FNameSerializedView & InName,uint64 InHash)
```

AST · строки 4975–4994

```
4977 Если (InName.bIsUtf16)
4981   Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
4982     Если (sizeof(UTF16CHAR) == sizeof(WIDECHAR))
4984       Возвращает BatchLoadNameWithHash(reinterpret_cast<const WIDECHAR*>(InName.Utf16), InName.Len, InHash)
4988   Возвращает BatchLoadNameWithoutHash(InName.Utf16, InName.Len)
4990 Иначе
4992   Возвращает BatchLoadNameWithHash(InName.Ansi, InName.Len, InHash)
```

<a id="sym-1204123"></a>

## LoadInterleavedNameBatchInInputOrder

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 4996 · function

```
void LoadInterleavedNameBatchInInputOrder(TArray<FDisplayNameEntryId> & Out,TArrayView<const uint8> Names)
```

AST · строки 4996–5010

```
4998 Объявляет — TArray<FDisplayNameEntryId>::TIterator OutIt(Out);
4999 Объявляет — const uint8* NameIt = Names.GetData();
5000 Объявляет — const uint8* NameEnd = Names.GetData() + Names.Num();
5002 Цикл с условием — while (NameIt < NameEnd)
5004   Объявляет — FNameSerializedView Name = LoadNameHeader(/* in-out */ NameIt);
5005   Записывает в *OutIt++ значение BatchLoadNameWithoutHash(Name)
5008 Вызывает check(NameIt == NameEnd)
5009 Вызывает check(OutIt.GetIndex() == Out.Num())
```

<a id="sym-1204124"></a>

## LoadInterleavedNameBatchInInputOrder

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5012 · function

```
void LoadInterleavedNameBatchInInputOrder(TArray<FDisplayNameEntryId> & Out,TArrayView<const uint64> Hashes,TArrayView<const uint8> Names)
```

AST · строки 5012–5027

```
5014 Вызывает check(Hashes.Num() == Out.Num())
5016 Объявляет — TArray<FDisplayNameEntryId>::TIterator OutIt(Out);
5017 Объявляет — const uint8* NameIt = Names.GetData();
5019 Перебор — for (uint64 Hash : Hashes)
5021   Вызывает check(NameIt < Names.end())
5022   Объявляет — FNameSerializedView Name = LoadNameHeader(/* in-out */ NameIt);
5023   Записывает в *OutIt++ значение BatchLoadNameWithHash(Name, INTEL_ORDER64(Hash))
5026 Вызывает check(NameIt == Names.end())
```

<a id="sym-1204125"></a>

## CanUseSavedHashes

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5029 · function

```
bool CanUseSavedHashes(uint64 HashVersion)
```

AST · строки 5029–5032

```
5031 Возвращает HashVersion == FNameHash::AlgorithmId && CanCastUtf16ToWideCharWithoutConversion()
```

<a id="sym-1204126"></a>

## LoadName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5034 · function

```
FNameSerializedView LoadName(FArchive & Ar,FSerializedNameHeader Header,uint8 * OutNameBuffer)
```

AST · строки 5034–5039

```
5036 Объявляет — FNameSerializedView Name(OutNameBuffer, Header.Len(), !!Header.IsUtf16());
5037 Вызывает Ar.Serialize(OutNameBuffer, Name.NumBytes())
5038 Возвращает Name
```

<a id="sym-1204127"></a>

## LoadHeaderAndName

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5041 · function

```
FNameSerializedView LoadHeaderAndName(FArchive & Ar,uint8 * OutNameBuffer)
```

AST · строки 5041–5046

```
5043 Объявляет — FSerializedNameHeader Header;
5044 Вызывает Ar.Serialize(&Header, sizeof(Header))
5045 Возвращает LoadName(Ar, Header, OutNameBuffer)
```

<a id="sym-1204128"></a>

## LoadSeparatedNameBatchInInputOrder

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5048 · function

```
void LoadSeparatedNameBatchInInputOrder(TArray<FDisplayNameEntryId> & Out,const uint64 * Hashes,TArrayView<const FSerializedNameHeader> Headers,TArrayView<const uint8> Strings)
```

AST · строки 5048–5063

```
5053 Вызывает check(Out.Num() == Headers.Num())
5054 Объявляет — TArray<FDisplayNameEntryId>::TIterator OutIt(Out);
5055 Объявляет — const uint8* StringIt = Strings.GetData();
5056 Перебор — for (FSerializedNameHeader Header : Headers)
5058   Объявляет — FNameSerializedView Name(StringIt, Header.Len(), !!Header.IsUtf16());
5059   Обновляет StringIt операцией += с Name.NumBytes()
5060   Записывает в *OutIt++ значение BatchLoadNameWithHash(Name, INTEL_ORDER64(*Hashes++))
5062 Вызывает check(StringIt == Strings.end())
```

<a id="sym-1204129"></a>

## LoadSeparatedNameBatchInInputOrder

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5065 · function

```
void LoadSeparatedNameBatchInInputOrder(TArray<FDisplayNameEntryId> & Out,TArrayView<const FSerializedNameHeader> Headers,TArrayView<const uint8> Strings)
```

AST · строки 5065–5080

```
5069 Вызывает check(Out.Num() == Headers.Num())
5071 Объявляет — TArray<FDisplayNameEntryId>::TIterator OutIt(Out);
5072 Объявляет — const uint8* StringIt = Strings.GetData();
5073 Перебор — for (FSerializedNameHeader Header : Headers)
5075   Объявляет — FNameSerializedView Name(StringIt, Header.Len(), !!Header.IsUtf16());
5076   Обновляет StringIt операцией += с Name.NumBytes()
5077   Записывает в *OutIt++ значение BatchLoadNameWithoutHash(Name)
5079 Вызывает check(StringIt == Strings.end())
```

<a id="sym-1204130"></a>

## LoadDisplayNames

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5085 · function

```
FORCENOINLINE void LoadDisplayNames(const TArray<FNameComparisonLoad> & ComparisonLoads)
```

AST · строки 5085–5113

```
5087 Объявляет — FNamePool& Pool = GetNamePoolPostInit();
5090 Объявляет — TArray<FNameDisplayLoad> LoadShards[FNamePoolShards];
5091 Объявляет — const uint32 ReservePerShard = (8 * ComparisonLoads.Num()) / (7 * FNamePoolShards);
5092 Перебор — for (TArray<FNameDisplayLoad>& LoadShard : LoadShards)
5094   Вызывает LoadShard.Reserve(ReservePerShard)
5098 Перебор — for (const FNameComparisonLoad& ComparisonLoad : ComparisonLoads)
5100   Объявляет — FNameDisplayValue DisplayValue(ComparisonLoad.In.Name);
5101   Записывает в DisplayValue.ComparisonId значение ComparisonLoad.Out->GetLoadedComparisonId()
5103   Объявляет — bool bReuseEntry = Pool.ReuseComparisonEntry(ComparisonLoad.bOutCreatedNewEntry, DisplayValue);
5104   Вызывает LoadShards[DisplayValue.Hash.ShardIndex].Emplace(FNameDisplayLoad {DisplayValue, ComparisonLoad.Out, bReuseEntry})
5108 Объявляет — uint32 ShardIndex = 0;
5109 Перебор — for (TArrayView<FNameDisplayLoad> LoadShard : LoadShards)
5111   Вызывает Pool.StoreBatch(ShardIndex++, LoadShard)
```

<a id="sym-1204131"></a>

## InitializeTargets

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5125 · function

```
void InitializeTargets(FShardTargetArray & Targets,const TArrayView<const uint64> Hashes)
```

AST · строки 5125–5144

```
5127 Вызывает FMemory::Memzero(Targets)
5130 Перебор — for (uint64 Hash : Hashes)
5132   Операция — Targets[FNameHash::GetShardIndex(Hash)].Num++
5136 Объявляет — uint32 SortIdx = 0;
5137 Перебор — for (FShardTarget& Target : Targets)
5139   Записывает в Target.SortIdx значение SortIdx
5140   Обновляет SortIdx операцией += с Target.Num
5143 Вызывает check(SortIdx == Hashes.Num())
```

<a id="sym-1204132"></a>

## LoadInterleavedNameBatchInShardOrder

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5147 · function

```
void LoadInterleavedNameBatchInShardOrder(TArray<FDisplayNameEntryId> & Out,TArrayView<const uint64> Hashes,TArrayView<const uint8> HeadersAndStrings)
```

AST · строки 5147–5196

```
5151 Вызывает check(CanCastUtf16ToWideCharWithoutConversion())
5152 Вызывает check(Out.Num() == Hashes.Num())
5154 Объявляет — const uint32 Num = Out.Num();
5156 Объявляет — FShardTargetArray Targets;
5157 Вызывает InitializeTargets(Targets, Hashes)
5160 Объявляет — TArray<FNameStringView> Names;
5161 Вызывает Names.SetNumUninitialized(Num)
5162 Объявляет — const uint8* NameIt = HeadersAndStrings.GetData();
5163 Цикл — for (uint32 Idx = 0; Idx < Num; ++Idx)
5165   Записывает в Names[Idx] значение LoadNameHeader(/* in-out */ NameIt).CastToNameView()
5167 Вызывает check(NameIt == HeadersAndStrings.end())
5170 Объявляет — TArray<FNameComparisonLoad> ShardSortedLoads;
5171 Вызывает ShardSortedLoads.SetNumUninitialized(Num)
5172 Цикл — for (uint32 Idx = 0; Idx < Num; ++Idx)
5174   Объявляет — uint64 Hash = INTEL_ORDER64(Hashes[Idx]);
5175   Объявляет — FShardTarget& Target = Targets[FNameHash::GetShardIndex(Hash)];
5177   Записывает в ShardSortedLoads[Target.SortIdx] значение FNameComparisonLoad {FNameComparisonValue(Names[Idx], Hash), &Out[Idx]}
5179   Операция — ++Target.SortIdx
5183 Объявляет — FNamePool& Pool = GetNamePoolPostInit();
5184 Объявляет — FNameComparisonLoad* LoadIt = ShardSortedLoads.GetData();
5185 Перебор — for (FShardTarget& Target : Targets)
5187   Объявляет — TArrayView<FNameComparisonLoad> Batch(LoadIt, Target.Num);
5188   Обновляет LoadIt операцией += с Target.Num
5189   Вызывает Pool.StoreBatch(&Target - Targets, Batch)
5191 Вызывает check(LoadIt == ShardSortedLoads.GetData() + ShardSortedLoads.Num())
5193 Ветка препроцессора — #if WITH_CASE_PRESERVING_NAME
5194   Вызывает LoadDisplayNames(ShardSortedLoads)
```

<a id="sym-1204133"></a>

## LoadSeparatedNameBatchInShardOrder

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5198 · function

```
void LoadSeparatedNameBatchInShardOrder(TArray<FDisplayNameEntryId> & Out,const uint64 * Hashes,TArrayView<const FSerializedNameHeader> Headers,TArrayView<const uint8> Strings)
```

AST · строки 5198–5287

```
5203 Вызывает check(CanCastUtf16ToWideCharWithoutConversion())
5204 Вызывает check(Out.Num() == Headers.Num())
5207 Объявляет — struct FExtendedShardTarget { uint32 NumNames; uint32 NumBytes; uint32 NameIdx; uint32 ByteIdx; } Targets[FNamePoolShards] = {};
5217 Цикл — for (int32 Idx = 0; Idx < Headers.Num(); ++Idx)
5219   Объявляет — FExtendedShardTarget& Target = Targets[FNameHash::GetShardIndex(INTEL_ORDER64(Hashes[Idx]))];
5220   Операция — ++Target.NumNames
5221   Обновляет Target.NumBytes операцией += с Headers[Idx].NumBytes()
5225 Объявляет — uint32 ByteIdx = 0;
5226 Объявляет — uint32 NameIdx = 0;
5228 Перебор — for (FExtendedShardTarget& Target : Targets)
5230   Записывает в Target.NameIdx значение NameIdx
5231   Записывает в Target.ByteIdx значение ByteIdx
5233   Обновляет NameIdx операцией += с Target.NumNames
5234   Обновляет ByteIdx операцией += с Target.NumBytes
5237 Объявляет — const uint32 NumBytes = ByteIdx;
5238 Объявляет — const uint32 NumNames = NameIdx;
5240 Вызывает check(NumNames == Headers.Num())
5241 Вызывает check(NumBytes == Strings.Num())
5246 Объявляет — TArray<FNameComparisonLoad> ShardSortedLoads;
5247 Объявляет — TArray<uint8> ShardSortedStrings;
5248 Вызывает ShardSortedLoads.SetNumUninitialized(NumNames)
5249 Вызывает ShardSortedStrings.SetNumUninitialized(NumBytes)
5251 Объявляет — const uint8* UnsortedStringsIt = Strings.GetData();
5252 Цикл — for (uint32 Idx = 0; Idx < NumNames; ++Idx)
5254   Объявляет — FSerializedNameHeader Header = Headers[Idx];
5255   Объявляет — uint64 Hash = INTEL_ORDER64(Hashes[Idx]);
5258   Объявляет — FExtendedShardTarget& Target = Targets[FNameHash::GetShardIndex(Hash)];
5259   Объявляет — void* NameData = &ShardSortedStrings[Target.ByteIdx];
5260   Объявляет — const FNameStringView Name(NameData, Header.Len(), !!Header.IsUtf16());
5262   Вызывает FMemory::Memcpy(NameData, UnsortedStringsIt, Name.BytesWithoutTerminator())
5263   Обновляет UnsortedStringsIt операцией += с Name.BytesWithoutTerminator()
5266   Записывает в ShardSortedLoads[Target.NameIdx] значение FNameComparisonLoad {FNameComparisonValue(Name, Hash), &Out[Idx]}
5268   Операция — ++Target.NameIdx
5269   Обновляет Target.ByteIdx операцией += с Name.BytesWithoutTerminator()
5271 Вызывает check(UnsortedStringsIt == Strings.end())
5274 Объявляет — FNamePool& Pool = GetNamePoolPostInit();
5275 Объявляет — FNameComparisonLoad* LoadIt = ShardSortedLoads.GetData();
5276 Перебор — for (FExtendedShardTarget& Target : Targets)
5278   Объявляет — TArrayView<FNameComparisonLoad> Batch(LoadIt, Target.NumNames);
5279   Обновляет LoadIt операцией += с Target.NumNames
5280   Вызывает Pool.StoreBatch(&Target - Targets, Batch)
5282 Вызывает check(LoadIt == ShardSortedLoads.GetData() + ShardSortedLoads.Num())
5284 Ветка препроцессора — #if WITH_CASE_PRESERVING_NAME
5285   Вызывает LoadDisplayNames(ShardSortedLoads)
```

<a id="sym-1204134"></a>

## LoadNameBatch

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5289 · function

```
void LoadNameBatch(TArray<FDisplayNameEntryId> & OutNames,TArrayView<const uint8> NameData,TArrayView<const uint8> HashData,ENameBatchLoadingFlags Flags)
```

AST · строки 5289–5315

```
5291 Вызывает check(IsAligned(NameData.GetData(), sizeof(uint64)))
5292 Вызывает check(IsAligned(HashData.GetData(), sizeof(uint64)))
5293 Вызывает check(IsAligned(HashData.Num(), sizeof(uint64)))
5294 Вызывает check(HashData.Num() > 0)
5296 Объявляет — const uint64* HashDataIt = reinterpret_cast<const uint64*>(HashData.GetData());
5297 Объявляет — uint64 HashVersion = INTEL_ORDER64(HashDataIt[0]);
5298 Объявляет — const uint32 Num = HashData.Num() / sizeof(uint64) - 1;
5299 Объявляет — TArrayView<const uint64> Hashes = MakeArrayView(HashDataIt + 1, Num);
5301 Вызывает OutNames.SetNumUninitialized(Num)
5303 Если (!CanUseSavedHashes(HashVersion))
5305   Вызывает LoadInterleavedNameBatchInInputOrder(OutNames, NameData)
5307 Иначе
5307   Если (Num < FNamePoolShards || EnumHasAnyFlags(Flags, ENameBatchLoadingFlags::RespectOrder))
5309     Вызывает LoadInterleavedNameBatchInInputOrder(OutNames, Hashes, NameData)
5311   Иначе
5313     Вызывает LoadInterleavedNameBatchInShardOrder(OutNames, Hashes, NameData)
```

<a id="sym-1204135"></a>

## FNameBatchLoader::FNameBatchLoader

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5325 · function

```
FNameBatchLoader::FNameBatchLoader(ENameBatchLoadingFlags InFlags)
```

AST · строки 5325–5328

```
5326 Инициализирует — : Flags(InFlags)
5327 Пустое тело функции.
```

<a id="sym-1204136"></a>

## FNameBatchLoader::Read

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5331 · function

```
bool FNameBatchLoader::Read(FArchive & Ar)
```

AST · строки 5331–5361

```
5333 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FNameBatchLoader::Read")
5334 Объявляет — uint32 Num = 0;
5335 Операция — Ar << Num
5337 Если (Num == 0)
5339   Возвращает false
5342 Объявляет — uint32 NumStringBytes = 0;
5343 Операция — Ar << NumStringBytes
5345 Объявляет — uint64 HashVersion = 0;
5346 Операция — Ar << HashVersion
5347 Объявляет — bool bUseSavedHashes = CanUseSavedHashes(HashVersion);
5350 Объявляет — uint32 NumHashBytes = sizeof(uint64) * Num;
5351 Объявляет — uint32 NumHeaderBytes = sizeof(FSerializedNameHeader) * Num;
5352 Вызывает Data.SetNumUninitialized(NumHashBytes + NumHeaderBytes + NumStringBytes)
5353 Вызывает Ar.Serialize(Data.GetData(), Data.Num())
5355 Объявляет — TArrayView<const uint64> SavedHashes = TArrayView<const uint64>(reinterpret_cast<const uint64*>(Data.GetData()), Num);
5356 Записывает в Hashes значение bUseSavedHashes ? SavedHashes : TArrayView<const uint64>()
5357 Записывает в Headers значение TArrayView<const FSerializedNameHeader>(reinterpret_cast<const FSerializedNameHeader*>(SavedHashes.end()), Num)
5358 Записывает в Strings значение TArrayView<const uint8>(reinterpret_cast<const uint8*>(Headers.end()), NumStringBytes)
5360 Возвращает !Ar.IsError()
```

<a id="sym-1204137"></a>

## FNameBatchLoader::Load

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5363 · function

```
TArray<FDisplayNameEntryId> FNameBatchLoader::Load()
```

AST · строки 5363–5385

```
5365 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FNameBatchLoader::Load")
5366 Вызывает check(Headers.Num())
5368 Объявляет — TArray<FDisplayNameEntryId> Out;
5369 Вызывает Out.SetNumUninitialized(Headers.Num())
5371 Если (Hashes.Num() == 0)
5373   Вызывает LoadSeparatedNameBatchInInputOrder(Out, Headers, Strings)
5375 Иначе
5375   Если (Headers.Num() < FNamePoolShards || EnumHasAnyFlags(Flags, ENameBatchLoadingFlags::RespectOrder))
5377     Вызывает LoadSeparatedNameBatchInInputOrder(Out, Hashes.GetData(), Headers, Strings)
5379   Иначе
5381     Вызывает LoadSeparatedNameBatchInShardOrder(Out, Hashes.GetData(), Headers, Strings)
5384 Возвращает Out
```

<a id="sym-1204138"></a>

## LoadNameBatch

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5388 · function

```
TArray<FDisplayNameEntryId> LoadNameBatch(FArchive & Ar,ENameBatchLoadingFlags Flags)
```

AST · строки 5388–5398

```
5390 Объявляет — FNameBatchLoader Loader(Flags);
5392 Если (Loader.Read(Ar))
5394   Возвращает Loader.Load()
5397 Возвращает TArray<FDisplayNameEntryId>()
```

<a id="sym-1204139"></a>

## FNameBatchAsyncLoader::FNameBatchAsyncLoader

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5402 · function

```
FNameBatchAsyncLoader::FNameBatchAsyncLoader(ENameBatchLoadingFlags InFlags)
```

AST · строки 5402–5405

```
5403 Инициализирует — : FNameBatchLoader(InFlags)
5404 Пустое тело функции.
```

<a id="sym-1204140"></a>

## FNameBatchAsyncLoader::~FNameBatchAsyncLoader

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5407 · function

```
FNameBatchAsyncLoader::~FNameBatchAsyncLoader()
```

Передаёт управление FGenericPlatformProcess::ReturnSynchEventToPool с аргументами /* can be null */ DoneEvent. Сам вызов записан как отдельная инструкция.

AST · строки 5407–5410

```
5409 Вызывает FGenericPlatformProcess::ReturnSynchEventToPool(/* can be null */ DoneEvent)
```

<a id="sym-1204141"></a>

## FNameBatchAsyncLoader::ShouldLoadAsync

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5412 · function

```
bool FNameBatchAsyncLoader::ShouldLoadAsync(uint32 MaxWorkers) const
```

AST · строки 5412–5415

```
5414 Возвращает MaxWorkers && Hashes.Num() >= FNamePoolShards && Hashes.Num() > 30000
```

<a id="sym-1204142"></a>

## FNameBatchAsyncLoader::PrepareWork

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5417 · function

```
void FNameBatchAsyncLoader::PrepareWork()
```

AST · строки 5417–5421

```
5419 Записывает в DoneEvent значение FPlatformProcess::GetSynchEventFromPool()
5420 Вызывает Out.SetNumUninitialized(Headers.Num())
```

<a id="sym-1204143"></a>

## FNameBatchAsyncLoader::DoWork

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5423 · function

```
void FNameBatchAsyncLoader::DoWork()
```

AST · строки 5423–5435

```
5425 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FNameBatchAsyncLoader::DoWork")
5426 Если (EnumHasAnyFlags(Flags, ENameBatchLoadingFlags::RespectOrder))
5428   Вызывает LoadSeparatedNameBatchInInputOrder(Out, Hashes.GetData(), Headers, Strings)
5430 Иначе
5432   Вызывает LoadSeparatedNameBatchInShardOrder(Out, Hashes.GetData(), Headers, Strings)
5434 Вызывает DoneEvent->Trigger()
```

<a id="sym-1204144"></a>

## FNameBatchAsyncLoader::GetResult

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5437 · function

```
TArray<FDisplayNameEntryId> FNameBatchAsyncLoader::GetResult()
```

AST · строки 5437–5447

```
5439 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FNameBatchAsyncLoader::GetResult")
5440 Вызывает check(DoneEvent)
5442 Вызывает DoneEvent->Wait()
5443 Вызывает FPlatformProcess::ReturnSynchEventToPool(DoneEvent)
5444 Записывает в DoneEvent значение nullptr
5446 Возвращает MoveTemp(Out)
```

<a id="sym-1204145"></a>

## LoadNameBatchAsync

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5453 · function

```
TFunction<TArray<FDisplayNameEntryId> ()> LoadNameBatchAsync(FArchive & Ar,uint32 MaxWorkers,ENameBatchLoadingFlags Flags)
```

AST · строки 5453–5476

```
5455 Вызывает check(MaxWorkers > 0)
5458 Объявляет — TSharedPtr<FNameBatchAsyncLoader, ESPMode::ThreadSafe> Loader(new FNameBatchAsyncLoader(Flags));
5460 Если (Loader->Read(Ar))
5462   Если (Loader->ShouldLoadAsync(MaxWorkers))
5464     Вызывает Loader->PrepareWork()
5465     Вызывает Async(EAsyncExecution::TaskGraph, [=](){ Loader->DoWork(); })
5466     Возвращает [=](){ return Loader->GetResult(); }
5468   Иначе
5471     Возвращает [Out = Loader->Load()]() { return Out; }
5475 Возвращает []() { return TArray<FDisplayNameEntryId>(); }
```

<a id="sym-1204146"></a>

## LoadNameBatchAsync::__anon395176611102

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5465 · function

```
LoadNameBatchAsync::__anon395176611102()
```

Лямбда AST · строки 5465–5465

```
5465 Захват лямбды — [=]
5465 Вызывает Loader->DoWork()
```

<a id="sym-1204147"></a>

## LoadNameBatchAsync::__anon395176611202

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5466 · function

```
LoadNameBatchAsync::__anon395176611202()
```

Лямбда AST · строки 5466–5466

```
5466 Захват лямбды — [=]
5466 Возвращает Loader->GetResult()
```

<a id="sym-1204148"></a>

## LoadNameBatchAsync::__anon395176611302

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5471 · function

```
LoadNameBatchAsync::__anon395176611302()
```

Лямбда AST · строки 5471–5471

```
5471 Захват лямбды — [Out = Loader->Load()]
5471 Возвращает Out
```

<a id="sym-1204149"></a>

## LoadNameBatchAsync::__anon395176611402

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5475 · function

```
LoadNameBatchAsync::__anon395176611402()
```

Лямбда AST · строки 5475–5475

```
5475 Захват лямбды — []
5475 Возвращает TArray<FDisplayNameEntryId>()
```

<a id="sym-1204150"></a>

## TestNameBatch

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5572 · function

```
void TestNameBatch()
```

AST · строки 5572–5692

```
5574 Ветка препроцессора — #if ALLOW_NAME_BATCH_SAVING
5576   Объявляет — TArray<FDisplayNameEntryId> Names;
5577   Объявляет — TArray<uint8> NameData;
5578   Объявляет — TArray<uint8> HashData;
5581   Вызывает SaveNameBatch(MakeArrayView(Names), NameData, HashData)
5582   Вызывает check(NameData.Num() == 0)
5583   Вызывает LoadNameBatch(Names, MakeArrayView(NameData), MakeArrayView(HashData))
5584   Вызывает check(Names.Num() == 0)
5587   Вызывает Names.Add(FDisplayNameEntryId(FName()))
5588   Вызывает Names.Add(FDisplayNameEntryId(FName(NAME_Box)))
5591   Объявляет — FString MaxLengthAnsi;
5592   Вызывает MaxLengthAnsi.Reserve(NAME_SIZE)
5593   Цикл с условием — while (MaxLengthAnsi.Len() < NAME_SIZE)
5595     Вызывает MaxLengthAnsi.Append("0123456789ABCDEF")
5597   Записывает в MaxLengthAnsi значение MaxLengthAnsi.Left(NAME_SIZE - 1)
5599   Объявляет — FString MaxLengthWide = MaxLengthAnsi;
5600   Записывает в MaxLengthWide[200] значение 500
5602   Перебор — for (const FString& MaxLength : {MaxLengthAnsi, MaxLengthWide})
5604     Вызывает Names.Add(FDisplayNameEntryId(FName(*MaxLength)))
5605     Вызывает Names.Add(FDisplayNameEntryId(FName(*MaxLength + NAME_SIZE - 255)))
5606     Вызывает Names.Add(FDisplayNameEntryId(FName(*MaxLength + NAME_SIZE - 256)))
5607     Вызывает Names.Add(FDisplayNameEntryId(FName(*MaxLength + NAME_SIZE - 257)))
5611   Объявляет — FString Wide("Wide ");
5612   Записывает в Wide[4] значение 60000
5614   Вызывает Names.Add(FDisplayNameEntryId(FName(*Wide)))
5615   Вызывает Names.Add(FDisplayNameEntryId(FName("odd")))
5616   Вызывает Names.Add(FDisplayNameEntryId(FName(*Wide)))
5617   Вызывает Names.Add(FDisplayNameEntryId(FName("even")))
5618   Вызывает Names.Add(FDisplayNameEntryId(FName(*Wide)))
5621   Вызывает FName("case")
5622   Вызывает Names.Add(FDisplayNameEntryId(FName("CASE")))
5623   Вызывает Names.Add(FDisplayNameEntryId(FName("case")))
5624   Вызывает Names.Add(FDisplayNameEntryId(FName("casE")))
5627   Вызывает SaveNameBatch(MakeArrayView(Names), NameData, HashData)
5628   Вызывает check(NameData.Num() > 0)
5629   Объявляет — TArray<FDisplayNameEntryId> LoadedNames;
5630   Вызывает LoadNameBatch(LoadedNames, MakeArrayView(NameData), MakeArrayView(HashData))
5631   Вызывает check(LoadedNames == Names)
5634   Записывает в HashData[0] значение 0xba
5635   Записывает в HashData[1] значение 0xad
5636   Вызывает LoadNameBatch(LoadedNames, MakeArrayView(NameData), MakeArrayView(HashData))
5637   Вызывает check(LoadedNames == Names)
5640   Объявляет — TArray<uint8> NameData2;
5641   Объявляет — TArray<uint8> HashData2;
5643   Объявляет — auto ClearAndReserveMemoryWithBytePattern = [](TArray<uint8>& Out, uint8 Pattern, uint32 Num) { Out.Init(Pattern, Num); Out.Empty(Out.Max()); };
5650   Вызывает ClearAndReserveMemoryWithBytePattern(NameData2, 0xaa, NameData.Num())
5651   Вызывает ClearAndReserveMemoryWithBytePattern(HashData2, 0xaa, HashData.Num())
5652   Вызывает ClearAndReserveMemoryWithBytePattern(NameData, 0xbb, NameData.Num())
5653   Вызывает ClearAndReserveMemoryWithBytePattern(HashData, 0xbb, HashData.Num())
5655   Вызывает SaveNameBatch(MakeArrayView(Names), NameData, HashData)
5656   Вызывает SaveNameBatch(MakeArrayView(Names), NameData2, HashData2)
5658   Вызывает check(NameData == NameData2)
5659   Вызывает check(HashData == HashData2)
5663   Объявляет — auto TestArchiveRoundtrip = [](const TArray<FDisplayNameEntryId>& Names) { TArray<uint8> ArchiveData; FMemoryWriter ArchiveWriter(ArchiveData); SaveNameBatch(MakeArrayView(Names), ArchiveWriter); FMemoryReader ArchiveReader(ArchiveData); TArray<FDisplayNameEntryId> ArchiveRoundtrippedNames = LoadNameBatch(ArchiveReader); check(ArchiveRoundtrippedNames == Names); };
5675   Вызывает TestArchiveRoundtrip(Names)
5677   Объявляет — TArray<FDisplayNameEntryId> LargeBatch = Names;
5678   Цикл — for (char C1 = 'A'; C1 <= 'z' ; ++C1)
5680     Цикл — for (char C2 = 'A'; C2 < 'z'; ++C2)
5682       Объявляет — char Str[] = {C1, C2, '\0'};
5685       Вызывает LargeBatch.Add(FDisplayNameEntryId(FName(Str)))
5688   Вызывает check(LargeBatch.Num() > FNamePoolShards)
5689   Вызывает TestArchiveRoundtrip(LargeBatch)
```

<a id="sym-1204151"></a>

## TestNameBatch::__anon395176611502

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5645 · function

```
TestNameBatch::__anon395176611502(TArray<uint8>& Out, uint8 Pattern, uint32 Num)
```

Лямбда AST · строки 5645–5648

```
5644 Захват лямбды — []
5646 Вызывает Out.Init(Pattern, Num)
5647 Вызывает Out.Empty(Out.Max())
```

<a id="sym-1204152"></a>

## TestNameBatch::__anon395176611602

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5664 · function

```
TestNameBatch::__anon395176611602(const TArray<FDisplayNameEntryId>& Names)
```

Лямбда AST · строки 5664–5673

```
5663 Захват лямбды — []
5665 Объявляет — TArray<uint8> ArchiveData;
5666 Объявляет — FMemoryWriter ArchiveWriter(ArchiveData);
5667 Вызывает SaveNameBatch(MakeArrayView(Names), ArchiveWriter)
5669 Объявляет — FMemoryReader ArchiveReader(ArchiveData);
5670 Объявляет — TArray<FDisplayNameEntryId> ArchiveRoundtrippedNames = LoadNameBatch(ArchiveReader);
5672 Вызывает check(ArchiveRoundtrippedNames == Names)
```

<a id="sym-1204153"></a>

## FSampleFNameChurn::FSampleFNameChurn

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5741 · function

```
FSampleFNameChurn::FSampleFNameChurn()
```

AST · строки 5741–5746

```
5742 Инициализирует — : bEnabled(false) , CountDown(MAX_int32) , DumpFrame(0)
5745 Пустое тело функции.
```

<a id="sym-1204154"></a>

## FSampleFNameChurn::NameCreationHook

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5748 · function

```
void FSampleFNameChurn::NameCreationHook()
```

AST · строки 5748–5783

```
5750 Объявляет — bool bNewEnabled = CVarLogGameThreadFNameChurn.GetValueOnGameThread() > 0;
5751 Если (bNewEnabled != bEnabled)
5753   Вызывает check(IsInGameThread())
5754   Записывает в bEnabled значение bNewEnabled
5755   Если (bEnabled)
5757     Записывает в CountDown значение CVarLogGameThreadFNameChurn_SampleFrequency.GetValueOnGameThread()
5758     Записывает в DumpFrame значение GFrameCounter + CVarLogGameThreadFNameChurn_PrintFrequency.GetValueOnGameThread()
5759     Вызывает GGameThreadFNameChurnTracker.ResetTracking()
5760     Вызывает GGameThreadFNameChurnTracker.ToggleTracking(true, true)
5762   Иначе
5764     Вызывает GGameThreadFNameChurnTracker.ToggleTracking(false, true)
5765     Записывает в DumpFrame значение 0
5766     Вызывает GGameThreadFNameChurnTracker.ResetTracking()
5769 Иначе
5769   Если (bEnabled)
5771     Вызывает check(IsInGameThread())
5772     Вызывает check(DumpFrame)
5773     Если (--CountDown <= 0)
5775       Записывает в CountDown значение CVarLogGameThreadFNameChurn_SampleFrequency.GetValueOnGameThread()
5776       Вызывает CollectSample()
5777       Если (GFrameCounter > DumpFrame)
5779         Вызывает PrintResultsAndReset()
```

<a id="sym-1204155"></a>

## FSampleFNameChurn::CollectSample

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5785 · function

```
void FSampleFNameChurn::CollectSample()
```

AST · строки 5785–5789

```
5787 Вызывает check(IsInGameThread())
5788 Вызывает GGameThreadFNameChurnTracker.CaptureStackTrace(CVarLogGameThreadFNameChurn_StackIgnore.GetValueOnGameThread(), nullptr, CVarLogGameThreadFNameChurn_StackLen.GetValueOnGameThread(), CVarLogGameThreadFNameChurn_RemoveAliases.GetValueOnGameThread() > 0)
```

<a id="sym-1204156"></a>

## FSampleFNameChurn::PrintResultsAndReset

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5790 · function

```
void FSampleFNameChurn::PrintResultsAndReset()
```

AST · строки 5790–5797

```
5792 Записывает в DumpFrame значение GFrameCounter + CVarLogGameThreadFNameChurn_PrintFrequency.GetValueOnGameThread()
5793 Объявляет — FOutputDeviceRedirector* Log = FOutputDeviceRedirector::Get();
5794 Объявляет — float SampleAndFrameCorrection = float(CVarLogGameThreadFNameChurn_SampleFrequency.GetValueOnGameThread()) / float(CVarLogGameThreadFNameChurn_PrintFrequency.GetValueOnGameThread());
5795 Вызывает GGameThreadFNameChurnTracker.DumpStackTraces(CVarLogGameThreadFNameChurn_Threshhold.GetValueOnGameThread(), *Log, SampleAndFrameCorrection)
5796 Вызывает GGameThreadFNameChurnTracker.ResetTracking()
```

<a id="sym-1204157"></a>

## CallNameCreationHook

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5802 · function

```
void CallNameCreationHook()
```

AST · строки 5802–5808

```
5804 Если (GIsRunning && IsInGameThread())
5806   Вызывает GGameThreadFNameChurnTracker.NameCreationHook()
```

<a id="sym-1204158"></a>

## FNameDebugVisualizer::FNameDebugVisualizer

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5813 · function

```
FNameDebugVisualizer::FNameDebugVisualizer(FClangKeepDebugInfo)
```

AST · строки 5813–5813

```
5813 Пустое тело функции.
```

<a id="sym-1204159"></a>

## FNameDebugVisualizer::GetBlocks

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5815 · function

```
uint8 ** FNameDebugVisualizer::GetBlocks()
```

AST · строки 5815–5822

```
5817 Операция — static_assert(EntryStride == FNameEntryAllocator::Stride, "Natvis constants out of sync with actual constants");
5818 Операция — static_assert(BlockBits == FNameMaxBlockBits, "Natvis constants out of sync with actual constants");
5819 Операция — static_assert(OffsetBits == FNameBlockOffsetBits, "Natvis constants out of sync with actual constants");
5821 Возвращает ((FNamePool*)(NamePoolData))->GetBlocksForDebugVisualizer()
```

<a id="sym-1204160"></a>

## FScriptName::ToString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5824 · function

```
FString FScriptName::ToString() const
```

AST · строки 5824–5827

```
5826 Возвращает ScriptNameToName(*this).ToString()
```

<a id="sym-1204161"></a>

## FMemoryImageName::ToString

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5829 · function

```
FString FMemoryImageName::ToString() const
```

AST · строки 5829–5832

```
5831 Возвращает FName(*this).ToString()
```

<a id="sym-1204162"></a>

## Freeze::IntrinsicAppendHash

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5834 · function

```
uint32 Freeze::IntrinsicAppendHash(const FMemoryImageName * DummyObject,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FSHA1 & Hasher)
```

AST · строки 5834–5838

```
5836 Объявляет — const uint32 SizeFromFields = LayoutParams.WithCasePreservingFName() ? sizeof(TMemoryImageNameLayout<1>) : sizeof(TMemoryImageNameLayout<0>);
5837 Возвращает Freeze::AppendHashForNameAndSize(TypeDesc.Name, SizeFromFields, Hasher)
```

<a id="sym-1204163"></a>

## Freeze::ApplyMemoryImageNamePatch

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5840 · function

```
void Freeze::ApplyMemoryImageNamePatch(void * NameDst,const FMemoryImageName & Name,const FPlatformTypeLayoutParameters & LayoutParams)
```

AST · строки 5840–5863

```
5842 Если (!LayoutParams.WithCasePreservingFName())
5844   Объявляет — TMemoryImageNameLayout<0>* ToWrite = new(NameDst) TMemoryImageNameLayout<0>();
5845   Записывает в ToWrite->ComparisonIndex значение Name.ComparisonIndex
5846   Ветка препроцессора — #if !UE_FNAME_OUTLINE_NUMBER
5847     Записывает в ToWrite->NumberOrDummy значение Name.Number
5850 Иначе
5852   Объявляет — TMemoryImageNameLayout<1>* ToWrite = new(NameDst) TMemoryImageNameLayout<1>();
5853   Записывает в ToWrite->ComparisonIndex значение Name.ComparisonIndex
5854   Ветка препроцессора — #if !UE_FNAME_OUTLINE_NUMBER
5855     Записывает в ToWrite->NumberOrDummy значение Name.Number
5857   Ветка препроцессора — #if WITH_CASE_PRESERVING_NAME
5858     Записывает в ToWrite->DisplayIndex значение Name.DisplayIndex
5859     Ветка препроцессора — #else
5860       Записывает в ToWrite->DisplayIndex значение Name.ComparisonIndex
```

<a id="sym-1204164"></a>

## Freeze::IntrinsicWriteMemoryImage

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5865 · function

```
void Freeze::IntrinsicWriteMemoryImage(FMemoryImageWriter & Writer,const FMemoryImageName & Object,const FTypeLayoutDesc & LayoutDesc)
```

AST · строки 5865–5884

```
5867 Объявляет — const FPlatformTypeLayoutParameters& TargetLayoutParameters = Writer.GetTargetLayoutParams();
5868 Если (TargetLayoutParameters.IsCurrentPlatform())
5870   Вызывает Writer.WriteFMemoryImageName(sizeof(FMemoryImageName), FName(Object))
5872 Иначе
5874   Вызывает ensureMsgf(WITH_CASE_PRESERVING_NAME, TEXT("Cooking memory images containing names when WITH_CASE_PRESERVING_NAME is false can lead to cook determinism issues with string casing."))
5875   Если (!TargetLayoutParameters.WithCasePreservingFName())
5877     Вызывает Writer.WriteFMemoryImageName(sizeof(TMemoryImageNameLayout<0>), FName(Object))
5879   Иначе
5881     Вызывает Writer.WriteFMemoryImageName(sizeof(TMemoryImageNameLayout<1>), FName(Object))
```

<a id="sym-1204165"></a>

## Freeze::IntrinsicUnfrozenCopy

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5886 · function

```
uint32 Freeze::IntrinsicUnfrozenCopy(const FMemoryUnfreezeContent & Context,const FMemoryImageName & Object,void * OutDst)
```

AST · строки 5886–5925

```
5888 Объявляет — const FPlatformTypeLayoutParameters& TargetLayoutParameters = Context.FrozenLayoutParameters;
5889 Если (TargetLayoutParameters.IsCurrentPlatform())
5891   Операция — new(OutDst) FMemoryImageName(Object)
5892   Возвращает sizeof(FMemoryImageName)
5894 Иначе
5896   Если (!TargetLayoutParameters.WithCasePreservingFName())
5898     Объявляет — const TMemoryImageNameLayout<0>& Loaded = reinterpret_cast<const TMemoryImageNameLayout<0>&>(Object);
5899     Объявляет — FMemoryImageName* Dest = new(OutDst) FMemoryImageName();
5900     Записывает в Dest->ComparisonIndex значение Loaded.ComparisonIndex
5901     Ветка препроцессора — #if !UE_FNAME_OUTLINE_NUMBER
5902       Записывает в Dest->Number значение Loaded.NumberOrDummy
5904     Ветка препроцессора — #if WITH_CASE_PRESERVING_NAME
5905       Записывает в Dest->DisplayIndex значение Loaded.ComparisonIndex
5908     Возвращает sizeof(Loaded)
5910   Иначе
5912     Объявляет — const TMemoryImageNameLayout<1>& Loaded = reinterpret_cast<const TMemoryImageNameLayout<1>&>(Object);
5913     Объявляет — FMemoryImageName* Dest = new(OutDst) FMemoryImageName();
5914     Записывает в Dest->ComparisonIndex значение Loaded.ComparisonIndex
5915     Ветка препроцессора — #if !UE_FNAME_OUTLINE_NUMBER
5916       Записывает в Dest->Number значение Loaded.NumberOrDummy
5918     Ветка препроцессора — #if WITH_CASE_PRESERVING_NAME
5919       Записывает в Dest->DisplayIndex значение Loaded.DisplayIndex
5922     Возвращает sizeof(Loaded)
```

<a id="sym-1204166"></a>

## Freeze::IntrinsicWriteMemoryImage

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5926 · function

```
void Freeze::IntrinsicWriteMemoryImage(FMemoryImageWriter & Writer,const FScriptName & Object,const FTypeLayoutDesc &)
```

Передаёт управление Writer.WriteFScriptName с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 5926–5929

```
5928 Вызывает Writer.WriteFScriptName(Object)
```

<a id="sym-1204167"></a>

## ShouldReplicateAsInteger

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5931 · function

```
bool ShouldReplicateAsInteger(EName Ename,const FName & Name)
```

AST · строки 5931–5934

```
5933 Возвращает Ename <= EName(MAX_NETWORKED_HARDCODED_NAME) && Name.GetNumber() == NAME_NO_NUMBER_INTERNAL
```

<a id="sym-1204168"></a>

## UE::Name::Private::FOutputDeviceWrapper::FOutputDeviceWrapper

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5944 · function

```
UE::Name::Private::FOutputDeviceWrapper::FOutputDeviceWrapper(FArchive & InArchive)
```

AST · строки 5944–5948

```
5945 Инициализирует — : Ar(InArchive)
5947 Записывает в bSuppressEventTag значение true
```

<a id="sym-1204169"></a>

## UE::Name::Private::FOutputDeviceWrapper::Serialize

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5950 · function

```
void UE::Name::Private::FOutputDeviceWrapper::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const FName & Category)
```

AST · строки 5950–5953

```
5952 Вызывает FOutputDeviceHelper::FormatCastAndSerializeLine(Ar, Data, Verbosity, Category, FPlatformTime::Seconds(), bSuppressEventTag, bAutoEmitLineTerminator)
```

<a id="sym-1204170"></a>

## UE::Name::Private::DebugDumpInternal

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5959 · function

```
void UE::Name::Private::DebugDumpInternal(bool bNumbered,int32 Num,FOutputDevice & Out)
```

AST с фрагментами · строки 5959–5978

```
5961 Объявляет — const TArray<const FNameEntry*> Entries = FName::DebugDump();
5962 Объявляет — TConstArrayView<const FNameEntry*> IterEntries = Entries;
5964 Если (Num < MAX_int32)
5966   Вызывает IterEntries.RightInline(Num)
5969 Перебор — for (const FNameEntry* Entry : IterEntries)
5971   Ветка препроцессора — #if UE_FNAME_OUTLINE_NUMBER
5972     Если (Entry->IsNumbered() == bNumbered)
5972       Операция — 
5975   Вызывает Entry->DebugDump(Out)
```

<a id="sym-1204171"></a>

## UE::Name::Private::ListFNames

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5981 · function

```
void UE::Name::Private::ListFNames(const TArray<FString> & Args,UWorld *,FOutputDevice & Out)
```

AST · строки 5981–5990

```
5983 Объявляет — int32 Num = MAX_int32;
5984 Перебор — for (const FString& Arg : Args)
5986   Вызывает FParse::Value(*Arg, TEXT("num="), Num)
5989 Вызывает DebugDumpInternal(false, Num, Out)
```

<a id="sym-1204172"></a>

## UE::Name::Private::DumpFNames

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 5993 · function

```
void UE::Name::Private::DumpFNames(const TArray<FString> & Args,UWorld *,FOutputDevice & Out)
```

AST · строки 5993–6012

```
5995 Объявляет — int32 Num = MAX_int32;
5996 Перебор — for (const FString& Arg : Args)
5998   Вызывает FParse::Value(*Arg, TEXT("num="), Num)
6001 Объявляет — FString Filename = FPaths::ProfilingDir() + FString::Printf(TEXT("FNames_(%s).txt"), *FDateTime::Now().ToString(TEXT("%Y%m%d_%H%M%S")));
6002 Объявляет — TUniquePtr<FArchive> FileAr{IFileManager::Get().CreateFileWriter(*Filename)};
6003 Если (!FileAr)
6005   Вызывает Out.Logf(ELogVerbosity::Error, TEXT("Failed to open outfile file to dump FNames."))
6006   Завершает вызов без значения
6009 Объявляет — FOutputDeviceWrapper OutDevice(*FileAr);
6010 Вызывает DebugDumpInternal(false, Num, OutDevice)
6011 Вызывает Out.Logf(TEXT("Wrote FNames to %s"), *Filename)
```

<a id="sym-1204173"></a>

## UE::Name::Private::ListNumberedFNames

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 6015 · function

```
void UE::Name::Private::ListNumberedFNames(const TArray<FString> & Args,UWorld *,FOutputDevice & Out)
```

AST · строки 6015–6028

```
6017 Ветка препроцессора — #if UE_FNAME_OUTLINE_NUMBER
6018   Объявляет — int32 Num = MAX_int32;
6019   Перебор — for (const FString& Arg : Args)
6021     Вызывает FParse::Value(*Arg, TEXT("num="), Num)
6024   Вызывает DebugDumpInternal(true, Num, Out)
6025   Ветка препроцессора — #else
6026     Вызывает Out.Logf(ELogVerbosity::Error, TEXT("Cannot list numbered FNames as UE_FNAME_OUTLINE_NUMBER is not set so numbers are stored in FName instances rather than the name table."))
```

<a id="sym-1204174"></a>

## UE::Name::Private::DumpNumberedFNames

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 6031 · function

```
void UE::Name::Private::DumpNumberedFNames(const TArray<FString> & Args,UWorld *,FOutputDevice & Out)
```

AST · строки 6031–6054

```
6033 Ветка препроцессора — #if UE_FNAME_OUTLINE_NUMBER
6034   Объявляет — int32 Num = MAX_int32;
6035   Перебор — for (const FString& Arg : Args)
6037     Вызывает FParse::Value(*Arg, TEXT("num="), Num)
6040   Объявляет — FString Filename = FPaths::ProfilingDir() + FString::Printf(TEXT("FNamesNumbered_(%s).txt"), *FDateTime::Now().ToString(TEXT("%Y%m%d_%H%M%S")));
6041   Объявляет — TUniquePtr<FArchive> FileAr{ IFileManager::Get().CreateFileWriter(*Filename) };
6042   Если (!FileAr)
6044     Вызывает Out.Logf(ELogVerbosity::Error, TEXT("Failed to open outfile file to dump FNames."))
6045     Завершает вызов без значения
6048   Объявляет — FOutputDeviceWrapper OutDevice(*FileAr);
6049   Вызывает DebugDumpInternal(true, Num, OutDevice)
6050   Вызывает Out.Logf(TEXT("Wrote FNames to %s"), *Filename)
6051   Ветка препроцессора — #else
6052     Вызывает Out.Logf(ELogVerbosity::Error, TEXT("Cannot dump numbered FNames as UE_FNAME_OUTLINE_NUMBER is not set so numbers are stored in FName instances rather than the name table."))
```

<a id="sym-1204175"></a>

## UE::Name::Private::GetFNameStats

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 6057 · function

```
void UE::Name::Private::GetFNameStats(FOutputDevice & Out)
```

Передаёт управление FName::DisplayHash с аргументами Out. Сам вызов записан как отдельная инструкция.

AST · строки 6057–6060

```
6059 Вызывает FName::DisplayHash(Out)
```

<a id="sym-1204176"></a>

## UE::Name::Private::DumpHashCsv

Source/Runtime/Core/Private/UObject/UnrealNames.cpp, строка 6062 · function

```
void UE::Name::Private::DumpHashCsv(FOutputDevice & Out)
```

AST · строки 6062–6075

```
6064 Объявляет — FString Filename = FPaths::ProfilingDir() + FString::Printf(TEXT("FNameHash_(%s).csv"), *FDateTime::Now().ToString(TEXT("%Y%m%d_%H%M%S")));
6065 Объявляет — TUniquePtr<FArchive> FileAr{ IFileManager::Get().CreateFileWriter(*Filename) };
6066 Если (!FileAr)
6068   Вызывает Out.Logf(ELogVerbosity::Error, TEXT("Failed to open outfile file to dump FName hash stats."))
6069   Завершает вызов без значения
6072 Объявляет — FOutputDeviceWrapper OutDevice(*FileAr);
6073 Вызывает GetNamePoolPostInit().LogHashStats(OutDevice)
6074 Вызывает Out.Logf(TEXT("Wrote FName hash stats to %s"), *Filename)
```

<a id="sym-1204177"></a>

## FUnixErrorOutputDevice::FUnixErrorOutputDevice

Source/Runtime/Core/Private/Unix/UnixErrorOutputDevice.cpp, строка 19 · function

```
FUnixErrorOutputDevice::FUnixErrorOutputDevice()
```

AST · строки 19–22

```
20 Инициализирует — : ErrorPos(0)
21 Пустое тело функции.
```

<a id="sym-1204178"></a>

## FUnixErrorOutputDevice::Serialize

Source/Runtime/Core/Private/Unix/UnixErrorOutputDevice.cpp, строка 24 · function

```
void FUnixErrorOutputDevice::Serialize(const TCHAR * Msg,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 24–81

```
26 Вызывает UE_DEBUG_BREAK()
28 Если (!GIsCriticalError)
31   Записывает в GIsCriticalError значение 1
32   Объявляет — TCHAR ErrorBuffer[1024];
33   Записывает в ErrorBuffer[0] значение 0
35   Если (WITH_EDITOR && FApp::IsUnattended() == false)
38     Вызывает UE_LOGFMT(LogCore, Error, "appError called: {Msg}", Msg )
41   Иначе
43     Вызывает UE_LOGFMT(LogCore, Error, "appError called: {Msg}", Msg )
48   Если (FCString::Strncmp(GErrorHist, Msg, FMath::Min<int32>(UE_ARRAY_COUNT(GErrorHist), FCString::Strlen(Msg))))
50     Вызывает FCString::Strncpy(GErrorHist, Msg, UE_ARRAY_COUNT(GErrorHist) - 5)
51     Вызывает FCString::StrncatTruncateDest(GErrorHist, UE_ARRAY_COUNT(GErrorHist), TEXT("\r\n\r\n"))
53   Записывает в ErrorPos значение FCString::Strlen(GErrorHist)
55 Иначе
57   Вызывает UE_LOGF(LogCore, Error, "Error reentered: %ls", Msg )
60 Если ( GIsGuarded )
62   Ветка препроцессора — #if PLATFORM_EXCEPTIONS_DISABLED
63     Вызывает UE_DEBUG_BREAK()
65   Объявляет — void* ErrorProgramCounter = GetErrorProgramCounter();
66   Если (GIsGPUCrashed)
68     Вызывает ReportGPUCrash(Msg, ErrorProgramCounter)
70   Иначе
72     Вызывает ReportAssert(Msg, ErrorProgramCounter)
75 Иначе
78   Вызывает HandleError()
79   Вызывает FPlatformMisc::RequestExit(true, TEXT("FUnixErrorOutputDevice.Serialize.!GIsGuarded"))
```

<a id="sym-1204179"></a>

## FUnixErrorOutputDevice::HandleError

Source/Runtime/Core/Private/Unix/UnixErrorOutputDevice.cpp, строка 83 · function

```
void FUnixErrorOutputDevice::HandleError()
```

AST с фрагментами · строки 83–122

```
86 Объявляет — static int32 CallCount = 0;
87 Объявляет — int32 NewCallCount = FPlatformAtomics::InterlockedIncrement(&CallCount);
88 Если (NewCallCount != 1)
90   Вызывает UE_LOGF(LogCore, Error, "HandleError re-entered." )
91   Завершает вызов без значения
95 Вызывает FCoreDelegates::OnHandleSystemError.Broadcast()
97 Ветка препроцессора — #if !PLATFORM_EXCEPTIONS_DISABLED
98   Защищённый блок — try
100     Операция — #endif // !PLATFORM_EXCEPTIONS_DISABLED
101     Записывает в GIsGuarded значение 0
102     Записывает в GIsRunning значение 0
103     Записывает в GIsCriticalError значение 1
104     Записывает в GLogConsole значение NULL
105     Записывает в GErrorHist[UE_ARRAY_COUNT(GErrorHist)-1] значение 0
108     Вызывает UE_LOG(LogCore, Log, TEXT("=== Critical error: ===") LINE_TERMINATOR TEXT("%s") LINE_TERMINATOR, GErrorExceptionDescription)
109     Вызывает UE_LOGF(LogCore, Log, "%ls", GErrorHist)
111     Вызывает GLog->Panic()
113     Вызывает HandleErrorRestoreUI()
115     Вызывает FPlatformMisc::SubmitErrorReport(GErrorHist, EErrorReportMode::Interactive)
116     Вызывает FCoreDelegates::OnShutdownAfterError.Broadcast()
117     Ветка препроцессора — #if !PLATFORM_EXCEPTIONS_DISABLED
119     Обработчик исключения — catch(...)
```

<a id="sym-1204180"></a>

## FUnixErrorOutputDevice::HandleErrorRestoreUI

Source/Runtime/Core/Private/Unix/UnixErrorOutputDevice.cpp, строка 124 · function

```
void FUnixErrorOutputDevice::HandleErrorRestoreUI()
```

AST · строки 124–126

```
125 Пустое тело функции.
```

<a id="sym-1204181"></a>

## PlatformCrashHandler

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.cpp, строка 22 · prototype

```
void PlatformCrashHandler(int32 Signal,siginfo_t * Info,void * Context)
```

Комментарий исходника

```
PlatformCrashHandler is not a public symbol but we are in the same module, so just grab the entry point
```

<a id="sym-1204182"></a>

## UE::__anon1ba3be530111::AddByteOffsetToPointer

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.cpp, строка 55 · function

```
T * UE::__anon1ba3be530111::AddByteOffsetToPointer(T * Pointer,SIZE_T Size)
```

AST · строки 55–58

```
57 Возвращает reinterpret_cast<T*>(reinterpret_cast<uint8_t*>(Pointer) + Size)
```

<a id="sym-1204183"></a>

## UE::__anon1ba3be530111::CreateFreeList

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.cpp, строка 60 · function

```
FFreeNode * UE::__anon1ba3be530111::CreateFreeList(void * Ptr,SIZE_T FreeSize)
```

AST · строки 60–68

```
62 Объявляет — FFreeNode* FreeList = reinterpret_cast<FFreeNode*>(Ptr);
64 Записывает в FreeList->Next значение nullptr
65 Записывает в FreeList->FreeSize значение FreeSize
67 Возвращает FreeList
```

<a id="sym-1204184"></a>

## UE::__anon1ba3be530111::CreateBlock

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.cpp, строка 70 · function

```
FORCENOINLINE FBlock * UE::__anon1ba3be530111::CreateBlock(SIZE_T Size=DefaultBlockSize)
```

AST · строки 70–87

```
73 Объявляет — FBlock* NewBlock = reinterpret_cast<FBlock*>( mmap(nullptr, Size + sizeof(FBlock), PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON, -1, 0) );
77 Если (NewBlock == nullptr)
79   Возвращает nullptr
82 Записывает в NewBlock->FreeList значение CreateFreeList(AddByteOffsetToPointer(NewBlock, sizeof(FBlock)), Size)
83 Записывает в NewBlock->Next значение nullptr
84 Записывает в NewBlock->BlockSize значение Size
86 Возвращает NewBlock
```

<a id="sym-1204185"></a>

## UE::__anon1ba3be530111::AttemptToAllocateFromBlock

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.cpp, строка 89 · function

```
void * UE::__anon1ba3be530111::AttemptToAllocateFromBlock(FBlock * CurrentBlock,SIZE_T Size,uint32 Alignment)
```

AST · строки 89–151

```
91 Объявляет — SIZE_T ActualSize = Size + sizeof(FAllocationHeader) + MaxAlignment;
93 Объявляет — FFreeNode* CurrentFreeNode = CurrentBlock->FreeList;
94 Объявляет — FFreeNode* PreviousFreeNode = CurrentFreeNode;
95 Цикл с условием — while (CurrentFreeNode != nullptr)
97   Если (ActualSize < CurrentFreeNode->FreeSize)
99     Объявляет — SIZE_T FreeBlockSizeLeft = CurrentFreeNode->FreeSize - ActualSize;
102     Если (FreeBlockSizeLeft > MinimalFreeBlockSize)
104       Если (PreviousFreeNode == CurrentFreeNode)
106         Объявляет — FFreeNode* NextFreeNode = CurrentFreeNode->Next;
107         Записывает в CurrentBlock->FreeList значение CreateFreeList(AddByteOffsetToPointer(CurrentFreeNode, ActualSize), FreeBlockSizeLeft)
109         Записывает в CurrentBlock->FreeList->Next значение NextFreeNode
111       Иначе
113         Записывает в PreviousFreeNode->Next значение CreateFreeList(AddByteOffsetToPointer(CurrentFreeNode, ActualSize), FreeBlockSizeLeft)
114         Записывает в PreviousFreeNode->Next->Next значение CurrentFreeNode->Next
118     Иначе
120       Если (PreviousFreeNode == CurrentFreeNode)
123         Записывает в CurrentBlock->FreeList значение CurrentFreeNode->Next
125       Иначе
127         Записывает в PreviousFreeNode->Next значение CurrentFreeNode->Next
131       Обновляет Size операцией += с FreeBlockSizeLeft
134     Объявляет — void* Result = Align(CurrentFreeNode, Alignment);
136     Объявляет — FAllocationHeader* Header = reinterpret_cast<FAllocationHeader*>(Result);
138     Записывает в Header->ActualPtr значение CurrentFreeNode
139     Записывает в Header->AllocationSize значение Size
141     Записывает в Result значение AddByteOffsetToPointer(Result, sizeof(FAllocationHeader))
143     Возвращает Result
146   Записывает в PreviousFreeNode значение CurrentFreeNode
147   Записывает в CurrentFreeNode значение CurrentFreeNode->Next
150 Возвращает nullptr
```

<a id="sym-1204186"></a>

## UE::FMallocLinked::FMallocLinked

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.cpp, строка 154 · function

```
UE::FMallocLinked::FMallocLinked(FMalloc * InPreviousMalloc)
```

AST · строки 154–157

```
155 Инициализирует — : PreviousMalloc(InPreviousMalloc)
156 Пустое тело функции.
```

<a id="sym-1204187"></a>

## UE::FMallocLinked::~FMallocLinked

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.cpp, строка 159 · function

```
UE::FMallocLinked::~FMallocLinked()
```

AST · строки 159–169

```
161 Объявляет — FBlock* Current = Blocks;
162 Цикл с условием — while (Current != nullptr)
164   Объявляет — FBlock* BlockToRemove = Current;
165   Записывает в Current значение Current->Next
167   Вызывает munmap(BlockToRemove, BlockToRemove->BlockSize + sizeof(FBlock))
```

<a id="sym-1204188"></a>

## UE::FMallocLinked::Malloc

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.cpp, строка 171 · function

```
void * UE::FMallocLinked::Malloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 171–242

```
173 Объявляет — FScopeLock Lock(&AllocatorMutex);
175 Если (Size == 0)
177   Возвращает nullptr
180 Если (Alignment > MaxAlignment)
182   Вызывает printf("Alignment > %i not supported\n", MaxAlignment)
183   Записывает в Alignment значение MaxAlignment
186 Если (Alignment == 0)
188   Записывает в Alignment значение MaxAlignment
191 Если (Blocks == nullptr)
194   Если (Size + PtrInfoSize > DefaultBlockSize)
196     Записывает в Blocks значение CreateBlock(Size + PtrInfoSize)
198   Иначе
200     Записывает в Blocks значение CreateBlock()
203   Если (Blocks == nullptr)
205     Возвращает nullptr
209 Объявляет — FBlock* CurrentBlock = Blocks;
210 Цикл с условием — while (CurrentBlock != nullptr)
212   Объявляет — void* Result = AttemptToAllocateFromBlock(CurrentBlock, Size, Alignment);
213   Если (Result != nullptr)
215     Возвращает Result
218   Записывает в CurrentBlock значение CurrentBlock->Next
222 Записывает в CurrentBlock значение Blocks
225 Если (Size + PtrInfoSize > DefaultBlockSize)
227   Записывает в Blocks значение CreateBlock(Size + PtrInfoSize)
229 Иначе
231   Записывает в Blocks значение CreateBlock()
234 Если (Blocks == nullptr)
236   Возвращает nullptr
239 Записывает в Blocks->Next значение CurrentBlock
241 Возвращает AttemptToAllocateFromBlock(Blocks, Size, Alignment)
```

<a id="sym-1204189"></a>

## UE::FMallocLinked::Realloc

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.cpp, строка 244 · function

```
void * UE::FMallocLinked::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 244–277

```
246 Если (Ptr == nullptr)
248   Возвращает Malloc(NewSize, MaxAlignment)
251 Объявляет — SIZE_T AllocationSize = 0U;
253 Объявляет — FScopeLock Lock(&AllocatorMutex);
255 Если (OwnsPointer(Ptr))
257   Объявляет — FAllocationHeader* Header = reinterpret_cast<FAllocationHeader*>(reinterpret_cast<uint8*>(Ptr) - sizeof(FAllocationHeader));
259   Записывает в AllocationSize значение Header->AllocationSize
261 Иначе
261   Если (PreviousMalloc)
263     Вызывает PreviousMalloc->GetAllocationSize(Ptr, AllocationSize)
267 Объявляет — void* Result = Malloc(NewSize, MaxAlignment);
269 Если (Result != nullptr)
271   Вызывает FMemory::Memcpy(Result, Ptr, FMath::Min(NewSize, AllocationSize))
274 Вызывает Free(Ptr)
276 Возвращает Result
```

<a id="sym-1204190"></a>

## UE::FMallocLinked::Free

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.cpp, строка 279 · function

```
void UE::FMallocLinked::Free(void * Ptr)
```

AST · строки 279–413

```
281 Объявляет — FScopeLock Lock(&AllocatorMutex);
283 Если (Ptr == nullptr)
285   Завершает вызов без значения
288 Если (PreviousMalloc && !OwnsPointer(Ptr))
290   Вызывает PreviousMalloc->Free(Ptr)
291   Завершает вызов без значения
294 Объявляет — bool bPtrFreed = false;
296 Объявляет — FBlock* PreviousBlock = Blocks;
297 Объявляет — FBlock* CurrentBlock = Blocks;
298 Цикл с условием — while (CurrentBlock != nullptr)
300   Если (Ptr >= CurrentBlock && Ptr <= AddByteOffsetToPointer(CurrentBlock, CurrentBlock->BlockSize))
302     Объявляет — FAllocationHeader* Header = reinterpret_cast<FAllocationHeader*>(reinterpret_cast<uint8*>(Ptr) - sizeof(FAllocationHeader));
304     Объявляет — void* ActualPtr = Header->ActualPtr;
305     Объявляет — SIZE_T ActualSize = Header->AllocationSize + PtrInfoSize;
308     Если (CurrentBlock->FreeList == nullptr)
310       Записывает в CurrentBlock->FreeList значение CreateFreeList(ActualPtr, ActualSize)
311       Завершает вызов без значения
314     Объявляет — FFreeNode* CurrentFreeNode = CurrentBlock->FreeList;
315     Объявляет — FFreeNode* PreviousFreeNode = CurrentFreeNode;
316     Цикл с условием — while (CurrentFreeNode != nullptr)
323       Если (ActualPtr < CurrentBlock->FreeList)
325         Записывает в CurrentBlock->FreeList значение CreateFreeList(ActualPtr, ActualSize)
328         Если (AddByteOffsetToPointer(ActualPtr, ActualSize) == CurrentFreeNode)
330           Обновляет CurrentBlock->FreeList->FreeSize операцией += с CurrentFreeNode->FreeSize
331           Записывает в CurrentBlock->FreeList->Next значение CurrentFreeNode->Next
334         Иначе
336           Записывает в CurrentBlock->FreeList->Next значение CurrentFreeNode
339         Записывает в bPtrFreed значение true
340         Выходит из ближайшего цикла или switch — break;
343       Иначе
343         Если (ActualPtr > CurrentFreeNode && CurrentFreeNode->Next == nullptr)
346           Если (AddByteOffsetToPointer(CurrentFreeNode, CurrentFreeNode->FreeSize) == ActualPtr)
348             Обновляет CurrentFreeNode->FreeSize операцией += с ActualSize
351           Иначе
353             Записывает в CurrentFreeNode->Next значение CreateFreeList(ActualPtr, ActualSize)
356           Записывает в bPtrFreed значение true
357           Выходит из ближайшего цикла или switch — break;
361         Иначе
361           Если (ActualPtr > PreviousFreeNode && ActualPtr < CurrentFreeNode)
364             Если (AddByteOffsetToPointer(PreviousFreeNode, PreviousFreeNode->FreeSize) == ActualPtr)
366               Обновляет PreviousFreeNode->FreeSize операцией += с ActualSize
369               Если (AddByteOffsetToPointer(ActualPtr, ActualSize) == CurrentFreeNode)
371                 Обновляет PreviousFreeNode->FreeSize операцией += с CurrentFreeNode->FreeSize
372                 Записывает в PreviousFreeNode->Next значение CurrentFreeNode->Next
376             Иначе
378               Записывает в PreviousFreeNode->Next значение CreateFreeList(ActualPtr, ActualSize)
381               Если (AddByteOffsetToPointer(ActualPtr, ActualSize) == CurrentFreeNode)
383                 Обновляет PreviousFreeNode->Next->FreeSize операцией += с CurrentFreeNode->FreeSize
384                 Записывает в PreviousFreeNode->Next->Next значение CurrentFreeNode->Next
387               Иначе
389                 Записывает в PreviousFreeNode->Next->Next значение CurrentFreeNode
393             Записывает в bPtrFreed значение true
394             Выходит из ближайшего цикла или switch — break;
397       Записывает в PreviousFreeNode значение CurrentFreeNode
398       Записывает в CurrentFreeNode значение CurrentFreeNode->Next
402   Если (bPtrFreed)
404     Завершает вызов без значения
407   Записывает в PreviousBlock значение CurrentBlock
408   Записывает в CurrentBlock значение CurrentBlock->Next
```

<a id="sym-1204191"></a>

## UE::FMallocLinked::DebugVisualize

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.cpp, строка 415 · function

```
void UE::FMallocLinked::DebugVisualize()
```

AST · строки 415–437

```
417 Вызывает fprintf(stderr, "\nPrinting Allocator layout:\n")
419 Объявляет — FBlock* CurrentBlock = Blocks;
420 Цикл с условием — while (CurrentBlock != nullptr)
422   Объявляет — SIZE_T BlockSize = CurrentBlock->BlockSize;
423   Вызывает fprintf(stderr, " Block[0x%016llx] BlockSize: %lu\n", reinterpret_cast<uint64>(CurrentBlock), BlockSize)
425   Объявляет — FFreeNode* CurrentFreeNode = CurrentBlock->FreeList;
426   Цикл с условием — while (CurrentFreeNode != nullptr)
428     Объявляет — SIZE_T FreeSize = CurrentFreeNode->FreeSize;
429     Вызывает fprintf(stderr, "  FreeNode[0x%016llx] FreeSize: %lu\n", reinterpret_cast<uint64>(CurrentFreeNode), FreeSize)
431     Записывает в CurrentFreeNode значение CurrentFreeNode->Next
434   Записывает в CurrentBlock значение CurrentBlock->Next
436 Вызывает fprintf(stderr, "\n")
```

<a id="sym-1204192"></a>

## UE::FMallocLinked::IsInternallyThreadSafe

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.cpp, строка 439 · function

```
bool UE::FMallocLinked::IsInternallyThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 439–442

```
441 Возвращает true
```

<a id="sym-1204193"></a>

## UE::FMallocLinked::GetDescriptiveName

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.cpp, строка 444 · function

```
const TCHAR * UE::FMallocLinked::GetDescriptiveName()
```

Возвращает результат TEXT с аргументами "FMallocLinked". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 444–447

```
446 Возвращает TEXT("FMallocLinked")
```

<a id="sym-1204194"></a>

## UE::FMallocLinked::OwnsPointer

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.cpp, строка 449 · function

```
bool UE::FMallocLinked::OwnsPointer(void * Ptr) const
```

AST · строки 449–463

```
451 Объявляет — FBlock* CurrentBlock = Blocks;
452 Цикл с условием — while (CurrentBlock != nullptr)
454   Если (Ptr >= CurrentBlock && Ptr <= AddByteOffsetToPointer(CurrentBlock, CurrentBlock->BlockSize))
456     Возвращает true
459   Записывает в CurrentBlock значение CurrentBlock->Next
462 Возвращает false
```

<a id="sym-1204195"></a>

## UE::FForkPageProtector::Get

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.cpp, строка 465 · function

```
FForkPageProtector & UE::FForkPageProtector::Get()
```

Границы Ctags · строки 465–469

```
467 Объявляет — static FForkPageProtector PageProtector;
468 Возвращает PageProtector
```

<a id="sym-1204196"></a>

## UE::FForkPageProtector::~FForkPageProtector

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.cpp, строка 471 · function

```
UE::FForkPageProtector::~FForkPageProtector()
```

Передаёт управление close с аргументами ProtectedPagesFileFD. Сам вызов записан как отдельная инструкция.

AST · строки 471–474

```
473 Вызывает close(ProtectedPagesFileFD)
```

<a id="sym-1204197"></a>

## UE::FForkPageProtector::AddMemoryRegion

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.cpp, строка 476 · function

```
void UE::FForkPageProtector::AddMemoryRegion(void * Address,uint64 Size)
```

AST · строки 476–485

```
478 Если (LIKELY(!FPlatformMemory::HasForkPageProtectorEnabled()) || FForkProcessHelper::IsForkedChildProcess())
480   Завершает вызов без значения
483 Объявляет — FScopeLock Lock(&ProtectedRangesSection);
484 Вызывает ProtectedAddresses.Emplace({reinterpret_cast<uint64>(Address), Size})
```

<a id="sym-1204198"></a>

## UE::FForkPageProtector::FreeMemoryRegion

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.cpp, строка 487 · function

```
void UE::FForkPageProtector::FreeMemoryRegion(void * Address)
```

AST · строки 487–503

```
489 Если (LIKELY(!FPlatformMemory::HasForkPageProtectorEnabled()) || FForkProcessHelper::IsForkedChildProcess())
491   Завершает вызов без значения
494 Объявляет — FScopeLock Lock(&ProtectedRangesSection);
495 Перебор — for (ProtectedMemoryRange& MemoryRegion : ProtectedAddresses)
497   Если (MemoryRegion.Address == reinterpret_cast<uint64>(Address))
500     Записывает в MemoryRegion.Address значение (MemoryRegion.Address & ~0x1) | 0x1
```

<a id="sym-1204199"></a>

## UE::ProtectedPagesCrashHandler

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.cpp, строка 505 · function

```
void UE::ProtectedPagesCrashHandler(int32 Signal,siginfo_t * Info,void * Context)
```

AST · строки 505–517

```
507 Если (FForkPageProtector::Get().HandleNewCrashAddress(Info->si_addr))
511   Завершает вызов без значения
514 Вызывает FForkPageProtector::Get().UnProtectMemoryRegions()
516 Вызывает PlatformCrashHandler(Signal, Info, Context)
```

<a id="sym-1204200"></a>

## UE::FForkPageProtector::SetupSignalHandler

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.cpp, строка 519 · function

```
void UE::FForkPageProtector::SetupSignalHandler()
```

AST · строки 519–529

```
521 Объявляет — struct sigaction Action;
522 Вызывает FMemory::Memzero(Action)
523 Вызывает sigfillset(&Action.sa_mask)
524 Записывает в Action.sa_flags значение SA_SIGINFO | SA_RESTART | SA_ONSTACK
525 Записывает в Action.sa_sigaction значение ProtectedPagesCrashHandler
528 Вызывает sigaction(SIGSEGV, &Action, nullptr)
```

<a id="sym-1204201"></a>

## UE::FForkPageProtector::ProtectMemoryRegions

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.cpp, строка 531 · function

```
void UE::FForkPageProtector::ProtectMemoryRegions()
```

AST · строки 531–563

```
533 Если (!FPlatformMemory::HasForkPageProtectorEnabled() || !FForkProcessHelper::IsForkedChildProcess())
535   Завершает вызов без значения
538 Вызывает UE_LOGF(LogHAL, Warning, "Protect Page Finder has been enabled and is about to protect pages. Output location:")
539 Вызывает UE_LOGF(LogHAL, Warning, "'%ls'", *FPaths::ConvertRelativePathToFull(GetOutputFileLocation()))
542 Если (!bSetupSignalHandler)
544   Записывает в bSetupSignalHandler значение true
546   Вызывает SetupSignalHandler()
549 Объявляет — FScopeLock Lock(&ProtectedRangesSection);
550 Перебор — for (ProtectedMemoryRange& MemoryRange : ProtectedAddresses)
552   Если (((MemoryRange.Address & 0x1) != 0x1) && (MemoryRange.Address % FPlatformMemory::GetConstants().PageSize == 0))
555     Если (mprotect(reinterpret_cast<void*>(MemoryRange.Address), MemoryRange.Size, PROT_READ | PROT_EXEC) < 0)
557       Вызывает fprintf(stderr, "Failed to mprotect region: %p %llu (%i %s)\n", reinterpret_cast<void*>(MemoryRange.Address), MemoryRange.Size, errno, strerror(errno))
562 Вызывает SetupOutputFile()
```

<a id="sym-1204202"></a>

## UE::FForkPageProtector::UnProtectMemoryRegions

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.cpp, строка 565 · function

```
void UE::FForkPageProtector::UnProtectMemoryRegions()
```

AST · строки 565–584

```
567 Если (!FPlatformMemory::HasForkPageProtectorEnabled())
569   Завершает вызов без значения
572 Объявляет — FScopeLock Lock(&ProtectedRangesSection);
573 Перебор — for (ProtectedMemoryRange& MemoryRange : ProtectedAddresses)
575   Если (((MemoryRange.Address & 0x1) != 0x1) && (MemoryRange.Address % FPlatformMemory::GetConstants().PageSize == 0))
578     Если (mprotect(reinterpret_cast<void*>(MemoryRange.Address), MemoryRange.Size, PROT_READ | PROT_WRITE | PROT_EXEC) < 0)
580       Вызывает fprintf(stderr, "Failed to mprotect region: %p %llu (%i %s)\n", reinterpret_cast<void*>(MemoryRange.Address), MemoryRange.Size, errno, strerror(errno))
```

<a id="sym-1204203"></a>

## UE::FForkPageProtector::HandleNewCrashAddress

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.cpp, строка 586 · function

```
bool UE::FForkPageProtector::HandleNewCrashAddress(void * CrashAddress)
```

AST · строки 586–607

```
588 Если (!FPlatformMemory::HasForkPageProtectorEnabled())
590   Возвращает false
594 Если (LastCrashAddress == CrashAddress)
596   Возвращает false
599 Записывает в LastCrashAddress значение CrashAddress
602 Объявляет — uint64 PageAlignedAddress = reinterpret_cast<uint64>(CrashAddress) & ~(FPlatformMemory::GetConstants().PageSize - 1);
604 Вызывает mprotect(reinterpret_cast<void*>(PageAlignedAddress), FPlatformMemory::GetConstants().PageSize, PROT_READ | PROT_WRITE)
606 Возвращает DumpCallstackInfoToFile()
```

<a id="sym-1204204"></a>

## UE::FForkPageProtector::GetOutputFileLocation

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.cpp, строка 609 · function

```
const FString & UE::FForkPageProtector::GetOutputFileLocation()
```

Границы Ctags · строки 609–615

```
612 Объявляет — static const FString OutputFullPath = FPaths::ProfilingDir() / TEXT("ProtectedPageHits.propg");
614 Возвращает OutputFullPath
```

<a id="sym-1204205"></a>

## UE::FForkPageProtector::SetupOutputFile

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.cpp, строка 617 · function

```
void UE::FForkPageProtector::SetupOutputFile()
```

AST · строки 617–642

```
619 Объявляет — const FString& DefaultOutputFullPath = GetOutputFileLocation();
623 Если (mkdir(TCHAR_TO_ANSI(*FPaths::ProjectSavedDir()), 0775) == -1)
626   Если (errno != EEXIST)
628     Завершает вызов без значения
632 Если (mkdir(TCHAR_TO_ANSI(*FPaths::ProfilingDir()), 0775) == -1)
635   Если (errno != EEXIST)
637     Завершает вызов без значения
641 Записывает в ProtectedPagesFileFD значение open(TCHAR_TO_ANSI(*DefaultOutputFullPath), O_CREAT | O_RDWR | O_TRUNC, S_IRUSR | S_IWUSR)
```

<a id="sym-1204206"></a>

## UE::FForkPageProtector::DumpCallstackInfoToFile

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.cpp, строка 644 · function

```
bool UE::FForkPageProtector::DumpCallstackInfoToFile()
```

AST с фрагментами · строки 644–720

```
646 Если (ProtectedPagesFileFD == -1)
648   Вызывает fprintf(stderr, "Failed to open ProtectedPageHits.progpg, likely to cause issues\n")
649   Вызывает UnProtectMemoryRegions()
651   Возвращает false
654 Объявляет — const SIZE_T StackTraceSize = 65535;
655 Объявляет — ANSICHAR StackTrace[StackTraceSize] = {};
657 Объявляет — int32 IgnoreCount = 2;
658 Вызывает FPlatformStackWalk::StackWalkAndDump(StackTrace, StackTraceSize, IgnoreCount)
659 Объявляет — uint64 Hash = CityHash64(StackTrace, FCStringAnsi::Strlen(StackTrace));
663 Объявляет — static volatile sig_atomic_t SignalBeingHandled = 0;
665 Цикл с условием — while (!__sync_bool_compare_and_swap(&SignalBeingHandled, 0, 1))
665   Вызывает sched_yield()
667 Операция — ON_SCOPE_EXIT { FPlatformAtomics::InterlockedDecrement(&SignalBeingHandled); }
669 Объявляет — CallstackHashData* Data = CallstackHashCount.Find(Hash);
671 Если (Data == nullptr)
673   Объявляет — SSIZE_T BytesWritten = 0U;
674   Объявляет — SIZE_T ActualStackTraceSize = FCStringAnsi::Strlen(StackTrace);
675   Объявляет — uint64 ExpectedBytesWritten = sizeof(CallstackHashData::Count) + sizeof(uint64) + ActualStackTraceSize + 1;
677   Объявляет — CallstackHashData NewData;
678   Записывает в NewData.Count значение 1
679   Записывает в NewData.FileBytesOffset значение CurrentFileOffsetBytes
681   Обновляет BytesWritten операцией += с write(ProtectedPagesFileFD, &NewData.Count, sizeof(CallstackHashData::Count))
683   Обновляет BytesWritten операцией += с write(ProtectedPagesFileFD, &Hash, sizeof(uint64))
684   Обновляет BytesWritten операцией += с write(ProtectedPagesFileFD, StackTrace, ActualStackTraceSize)
685   Обновляет BytesWritten операцией += с write(ProtectedPagesFileFD, "\0", 1)
687   Если (BytesWritten != ExpectedBytesWritten)
689     Вызывает fprintf(stderr, "Failed to write expected number of bytes: %llu only wrote: %lld\n", ExpectedBytesWritten, BytesWritten)
690     Вызывает UnProtectMemoryRegions()
692     Возвращает false
695   Обновляет CurrentFileOffsetBytes операцией += с BytesWritten
697   Вызывает CallstackHashCount.Add(Hash, NewData)
699 Иначе
701   Операция — Data->Count++
703   Вызывает lseek(ProtectedPagesFileFD, Data->FileBytesOffset, SEEK_SET)
706   Объявляет — SSIZE_T BytesWritten = write(ProtectedPagesFileFD, &(Data->Count), sizeof(CallstackHashData::Count));
708   Если (BytesWritten < sizeof(CallstackHashData::Count))
710     Вызывает fprintf(stderr, "Failed to write expected number of bytes: %lu only wrote: %lld\n", sizeof(CallstackHashData::Count), BytesWritten)
711     Вызывает UnProtectMemoryRegions()
713     Возвращает false
716   Вызывает lseek(ProtectedPagesFileFD, 0, SEEK_END)
719 Возвращает true
```

<a id="sym-1204207"></a>

## UE::FForkPageProtector::OverrideGMalloc

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.cpp, строка 722 · function

```
void UE::FForkPageProtector::OverrideGMalloc()
```

AST · строки 722–725

```
724 Записывает в UE::Private::GMalloc значение new FMallocLinked(UE::Private::GMalloc)
```

<a id="sym-1204208"></a>

## UE::pthread_create

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.cpp, строка 733 · function

```
int UE::pthread_create(pthread_t * thread,const pthread_attr_t * attr,void * (* start_routine)(void *),void * arg)
```

AST · строки 733–764

```
735 Если (!RealPThreadCreate)
737   Записывает в RealPThreadCreate значение (int(*)(pthread_t*, const pthread_attr_t*, void*(*start_routine) (void*), void*))dlsym(RTLD_DEFAULT, "pthread_create")
741 Если (UNLIKELY(FPlatformMemory::HasForkPageProtectorEnabled()) && FForkProcessHelper::IsForkedChildProcess())
743   Если (attr == nullptr)
745     Объявляет — pthread_attr_t ThreadAttr;
749     Объявляет — static int DefaultThreadStackSize = 1024 * 1024 * 8;
750     Объявляет — void* Stackbase = malloc(DefaultThreadStackSize);
752     Вызывает pthread_attr_init(&ThreadAttr)
753     Вызывает pthread_attr_setstack(&ThreadAttr, Stackbase, DefaultThreadStackSize)
755     Объявляет — int PThreadRet = RealPThreadCreate(thread, &ThreadAttr, start_routine, arg);
757     Вызывает pthread_attr_destroy(&ThreadAttr)
759     Возвращает PThreadRet
763 Возвращает RealPThreadCreate(thread, attr, start_routine, arg)
```

<a id="sym-1204209"></a>

## UE::UnixLowLevelDynamicArray::UnixLowLevelDynamicArray

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.h, строка 24 · function

```
UE::UnixLowLevelDynamicArray::UnixLowLevelDynamicArray()
```

AST · строки 24–27

```
26 Записывает в Elements значение static_cast<T*>(mmap(nullptr, Capacity * sizeof(T), PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON, -1, 0))
```

<a id="sym-1204210"></a>

## UE::UnixLowLevelDynamicArray::~UnixLowLevelDynamicArray

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.h, строка 29 · function

```
UE::UnixLowLevelDynamicArray::~UnixLowLevelDynamicArray()
```

Передаёт управление munmap с аргументами Elements, Capacity. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает munmap(Elements, Capacity)
```

<a id="sym-1204211"></a>

## UE::UnixLowLevelDynamicArray::Emplace

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.h, строка 34 · function

```
void UE::UnixLowLevelDynamicArray::Emplace(T && Elem)
```

AST · строки 34–64

```
37 Если (Elements == nullptr)
39   Завершает вызов без значения
42 Если (Size + 1 > Capacity)
44   Объявляет — SIZE_T OldCapacity = Capacity;
45   Обновляет Capacity операцией *= с 2
47   Объявляет — T* NewElements = static_cast<T*>(mmap(nullptr, Capacity * sizeof(T), PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON, -1, 0));
48   Объявляет — T* OldElements = Elements;
51   Если (NewElements == nullptr)
53     Завершает вызов без значения
56   Вызывает FMemory::Memcpy(NewElements, Elements, Size * sizeof(T))
57   Записывает в Elements значение MoveTemp(NewElements)
59   Вызывает munmap(OldElements, OldCapacity)
62 Записывает в Elements[Size] значение MoveTemp(Elem)
63 Операция — Size++
```

<a id="sym-1204212"></a>

## UE::UnixLowLevelDynamicArray::begin

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.h, строка 66 · function

```
T * UE::UnixLowLevelDynamicArray::begin() const
```

AST · строки 66–69

```
68 Возвращает Elements
```

<a id="sym-1204213"></a>

## UE::UnixLowLevelDynamicArray::end

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.h, строка 71 · function

```
T * UE::UnixLowLevelDynamicArray::end() const
```

AST · строки 71–74

```
73 Возвращает Elements + Size
```

<a id="sym-1204214"></a>

## UE::UnixLowLevelDynamicArray::Get

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.h, строка 76 · function

```
T & UE::UnixLowLevelDynamicArray::Get(SIZE_T Index)
```

Границы Ctags · строки 76–79

```
78 Возвращает *Elements[Index]
```

<a id="sym-1204215"></a>

## UE::UnixLowLevelDynamicArray::GetSize

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.h, строка 81 · function

```
SIZE_T UE::UnixLowLevelDynamicArray::GetSize()
```

AST · строки 81–84

```
83 Возвращает Size
```

<a id="sym-1204216"></a>

## UE::FMallocLinked::FMallocLinked

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.h, строка 106 · prototype

```
UE::FMallocLinked::FMallocLinked(FMalloc * InPreviousMalloc)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204186)

<a id="sym-1204217"></a>

## UE::FMallocLinked::~FMallocLinked

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.h, строка 108 · prototype

```
UE::FMallocLinked::~FMallocLinked()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204187)

<a id="sym-1204218"></a>

## UE::FMallocLinked::Malloc

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.h, строка 110 · prototype

```
void * UE::FMallocLinked::Malloc(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204188)

<a id="sym-1204219"></a>

## UE::FMallocLinked::Realloc

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.h, строка 111 · prototype

```
void * UE::FMallocLinked::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204189)

<a id="sym-1204220"></a>

## UE::FMallocLinked::Free

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.h, строка 112 · prototype

```
void UE::FMallocLinked::Free(void * Ptr)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204190)

<a id="sym-1204221"></a>

## UE::FMallocLinked::GetDescriptiveName

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.h, строка 113 · prototype

```
const TCHAR * UE::FMallocLinked::GetDescriptiveName()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204193)

<a id="sym-1204222"></a>

## UE::FMallocLinked::IsInternallyThreadSafe

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.h, строка 114 · prototype

```
bool UE::FMallocLinked::IsInternallyThreadSafe() const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204192)

<a id="sym-1204223"></a>

## UE::FMallocLinked::DebugVisualize

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.h, строка 116 · prototype

```
void UE::FMallocLinked::DebugVisualize()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204191)

<a id="sym-1204224"></a>

## UE::FMallocLinked::OwnsPointer

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.h, строка 119 · prototype

```
bool UE::FMallocLinked::OwnsPointer(void * Ptr) const
```

[Разбор связанной реализации](symbols-1205.md#sym-1204194)

<a id="sym-1204225"></a>

## UE::FForkPageProtector::Get

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.h, строка 130 · prototype

```
FForkPageProtector & UE::FForkPageProtector::Get()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204195)

<a id="sym-1204226"></a>

## UE::FForkPageProtector::AddMemoryRegion

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.h, строка 135 · prototype

```
void UE::FForkPageProtector::AddMemoryRegion(void * Address,uint64 Size)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204197)

Комментарий исходника

```
These functions are used on the parent to collect memory regions, as well as keep track of ones that were freed
```

<a id="sym-1204227"></a>

## UE::FForkPageProtector::FreeMemoryRegion

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.h, строка 136 · prototype

```
void UE::FForkPageProtector::FreeMemoryRegion(void * Address)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204198)

<a id="sym-1204228"></a>

## UE::FForkPageProtector::ProtectMemoryRegions

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.h, строка 142 · prototype

```
void UE::FForkPageProtector::ProtectMemoryRegions()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204201)

Комментарий исходника

```
This should be used right after fork protect all the memory regions collected above
some may be missed, further consideration may be needed here
```

<a id="sym-1204229"></a>

## UE::FForkPageProtector::UnProtectMemoryRegions

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.h, строка 147 · prototype

```
void UE::FForkPageProtector::UnProtectMemoryRegions()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204202)

Комментарий исходника

```
This should be used if all pages need to be reset to being unprotected
```

<a id="sym-1204230"></a>

## UE::FForkPageProtector::HandleNewCrashAddress

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.h, строка 158 · prototype

```
bool UE::FForkPageProtector::HandleNewCrashAddress(void * CrashAddress)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204203)

Комментарий исходника

```
This function should only be called in the signal handler *after* the ProtectMemoryRegions function has been called

 Given a CrashAddress we will move that addresses page back to READ/WRITE
 As well as store information about the current callstack and other data

Returns ture if the CrashAddress was handle
  if false this means some internal error or the same CrashAddress was sent twice in a row
```

<a id="sym-1204231"></a>

## UE::FForkPageProtector::OverrideGMalloc

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.h, строка 163 · prototype

```
void UE::FForkPageProtector::OverrideGMalloc()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204207)

Комментарий исходника

```
Overrides GMalloc with our own allocator so we don't stomp on possible protected pages when allocating
```

<a id="sym-1204232"></a>

## UE::FForkPageProtector::FForkPageProtector

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.h, строка 166 · prototype

```
UE::FForkPageProtector::FForkPageProtector()
```

Явное объявление · строки 166–166

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1204233"></a>

## UE::FForkPageProtector::~FForkPageProtector

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.h, строка 167 · prototype

```
UE::FForkPageProtector::~FForkPageProtector()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204196)

<a id="sym-1204234"></a>

## UE::FForkPageProtector::SetupOutputFile

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.h, строка 169 · prototype

```
void UE::FForkPageProtector::SetupOutputFile()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204205)

<a id="sym-1204235"></a>

## UE::FForkPageProtector::DumpCallstackInfoToFile

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.h, строка 171 · prototype

```
bool UE::FForkPageProtector::DumpCallstackInfoToFile()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204206)

<a id="sym-1204236"></a>

## UE::FForkPageProtector::SetupSignalHandler

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.h, строка 173 · prototype

```
void UE::FForkPageProtector::SetupSignalHandler()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204200)

<a id="sym-1204237"></a>

## UE::FForkPageProtector::GetOutputFileLocation

Source/Runtime/Core/Private/Unix/UnixForkPageProtector.h, строка 175 · prototype

```
const FString & UE::FForkPageProtector::GetOutputFileLocation()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204204)

<a id="sym-1204238"></a>

## DescribeSignal

Source/Runtime/Core/Private/Unix/UnixPlatformCrashContext.cpp, строка 58 · function

```
FString DescribeSignal(int32 Signal,siginfo_t * Info,ucontext_t * Context)
```

AST с фрагментами · строки 58–108

```
60 Объявляет — FString ErrorString;
62 Операция — #define HANDLE_CASE(a,b) case a: ErrorString += TEXT(#a ": " b); break;
64 Выбор ветви — switch (Signal)
66   Ветка 0
68     Выходит из ближайшего цикла или switch — break;
69   Ветка SIGSEGV
70   Ветка препроцессора — #ifdef __x86_64__ // architecture-specific
71     Если (Context && (Context->uc_mcontext.gregs[REG_TRAPNO] == 13))
73       Обновляет ErrorString операцией += с FString::Printf(TEXT("SIGSEGV: unaligned memory access at address 0x%016llx (SIMD vectors?)"), (uint64)Info->si_addr)
75     Иначе
77       Обновляет ErrorString операцией += с FString::Printf(TEXT("SIGSEGV: invalid attempt to %s memory at address 0x%016llx"), (Context != nullptr) ? ((Context->uc_mcontext.gregs[REG_ERR] & 0x2) ? TEXT("write") : TEXT("read")) : TEXT("access"), (uint64)Info->si_addr)
80     Ветка препроцессора — #else
81       Обновляет ErrorString операцией += с FString::Printf(TEXT("SIGSEGV: invalid attempt to access memory at address 0x%016llx"), (uint64)Info->si_addr)
83   Выходит из ближайшего цикла или switch — break;
84   Ветка SIGBUS
85     Обновляет ErrorString операцией += с FString::Printf(TEXT("SIGBUS: invalid attempt to access memory at address 0x%016llx"), (uint64)Info->si_addr)
86     Выходит из ближайшего цикла или switch — break;
87   Ветка SIGSYS
88     Обновляет ErrorString операцией += с FString::Printf(TEXT("SIGSYS: non-existent or invalid system call invoked %i"), Info->si_syscall)
89     Выходит из ближайшего цикла или switch — break;
91     Вызывает HANDLE_CASE(SIGINT, "program interrupted")
92     Вызывает HANDLE_CASE(SIGQUIT, "user-requested crash")
93     Вызывает HANDLE_CASE(SIGILL, "illegal instruction")
94     Вызывает HANDLE_CASE(SIGTRAP, "trace trap")
95     Вызывает HANDLE_CASE(SIGABRT, "abort() called")
96     Вызывает HANDLE_CASE(SIGFPE, "floating-point exception")
97     Вызывает HANDLE_CASE(SIGKILL, "program killed")
98     Вызывает HANDLE_CASE(SIGPIPE, "write on a pipe with no reader")
99     Вызывает HANDLE_CASE(SIGTERM, "software termination signal")
100     Вызывает HANDLE_CASE(SIGSTOP, "stop")
102   Ветка default
103     Обновляет ErrorString операцией += с FString::Printf(TEXT("Signal %d (unknown)"), Signal)
106 Возвращает ErrorString
107 Операция — #undef HANDLE_CASE
```

<a id="sym-1204239"></a>

## FGenericCrashContext::CleanupPlatformSpecificFiles

Source/Runtime/Core/Private/Unix/UnixPlatformCrashContext.cpp, строка 111 · function

```
void FGenericCrashContext::CleanupPlatformSpecificFiles()
```

AST · строки 111–113

```
112 Пустое тело функции.
```

<a id="sym-1204240"></a>

## FUnixCrashContext::~FUnixCrashContext

Source/Runtime/Core/Private/Unix/UnixPlatformCrashContext.cpp, строка 117 · function

```
FUnixCrashContext::~FUnixCrashContext()
```

AST · строки 117–125

```
119 Если (BacktraceSymbols)
122   Вызывает free(BacktraceSymbols)
123   Записывает в BacktraceSymbols значение NULL
```

<a id="sym-1204241"></a>

## FUnixCrashContext::InitFromSignal

Source/Runtime/Core/Private/Unix/UnixPlatformCrashContext.cpp, строка 127 · function

```
void FUnixCrashContext::InitFromSignal(int32 InSignal,siginfo_t * InInfo,void * InContext)
```

AST · строки 127–134

```
129 Записывает в Signal значение InSignal
130 Записывает в Info значение InInfo
131 Записывает в Context значение reinterpret_cast< ucontext_t* >( InContext )
133 Вызывает FCString::StrncatTruncateDest(SignalDescription, UE_ARRAY_COUNT( SignalDescription ), *DescribeSignal(Signal, Info, Context))
```

<a id="sym-1204242"></a>

## FUnixCrashContext::InitFromDiagnostics

Source/Runtime/Core/Private/Unix/UnixPlatformCrashContext.cpp, строка 136 · function

```
void FUnixCrashContext::InitFromDiagnostics(const void * InAddress)
```

AST · строки 136–159

```
138 Записывает в Signal значение SIGTRAP
140 Записывает в FakeSiginfoForDiagnostics.si_signo значение SIGTRAP
141 Записывает в FakeSiginfoForDiagnostics.si_code значение TRAP_TRACE
142 Записывает в FakeSiginfoForDiagnostics.si_addr значение const_cast<void *>(InAddress)
143 Записывает в Info значение &FakeSiginfoForDiagnostics
145 Записывает в Context значение nullptr
148 Вызывает FCString::Strncpy(SignalDescription, ErrorMessage, UE_ARRAY_COUNT(SignalDescription))
151 Цикл — for (int Idx = 0; Idx < UE_ARRAY_COUNT(SignalDescription); ++Idx)
153   Если (SignalDescription[Idx] == TEXT('\n'))
155     Записывает в SignalDescription[Idx] значение 0
156     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1204243"></a>

## GracefulTerminationHandler

Source/Runtime/Core/Private/Unix/UnixPlatformCrashContext.cpp, строка 166 · function

```
void GracefulTerminationHandler(int32 Signal,siginfo_t * Info,void * Context)
```

AST · строки 166–184

```
168 Записывает в GEnteredSignalHandler значение 1
171 Объявляет — extern bool GShouldRequestExit;
174 Если ( !IsEngineExitRequested() && !GShouldRequestExit )
176   Вызывает FPlatformMisc::RequestExitWithStatus(false, static_cast<uint8>(128 + Signal))
178 Иначе
180   Вызывает FPlatformMisc::RequestExit(true, TEXT("UnixPlatformCrashContext.GracefulTerminationHandler"))
183 Записывает в GEnteredSignalHandler значение 0
```

<a id="sym-1204244"></a>

## CreateExceptionInfoString

Source/Runtime/Core/Private/Unix/UnixPlatformCrashContext.cpp, строка 186 · function

```
void CreateExceptionInfoString(int32 Signal,siginfo_t * Info,ucontext_t * Context)
```

AST · строки 186–191

```
188 Объявляет — FString ErrorString = "Unhandled Exception: ";
189 Обновляет ErrorString операцией += с DescribeSignal(Signal, Info, Context)
190 Вызывает FCString::Strncpy(GErrorExceptionDescription, *ErrorString, FMath::Min(ErrorString.Len() + 1, (int32)UE_ARRAY_COUNT(GErrorExceptionDescription)))
```

<a id="sym-1204245"></a>

## __anoncd1a3d3d0111::WriteLine

Source/Runtime/Core/Private/Unix/UnixPlatformCrashContext.cpp, строка 198 · function

```
void __anoncd1a3d3d0111::WriteLine(FArchive * ReportFile,const ANSICHAR * Line=NULL)
```

AST · строки 198–209

```
200 Если ( Line != NULL )
202   Объявляет — int64 StringBytes = FCStringAnsi::Strlen(Line);
203   Вызывает ReportFile->Serialize(( void* )Line, StringBytes)
207 Объявляет — static ANSICHAR WindowsTerminator[] = "\r\n";
208 Вызывает ReportFile->Serialize(WindowsTerminator, 2)
```

<a id="sym-1204246"></a>

## __anoncd1a3d3d0111::WriteUTF16String

Source/Runtime/Core/Private/Unix/UnixPlatformCrashContext.cpp, строка 214 · function

```
void __anoncd1a3d3d0111::WriteUTF16String(FArchive * ReportFile,const TCHAR * UTFString4BytesChar,uint32 NumChars)
```

AST · строки 214–222

```
216 Вызывает check(UTFString4BytesChar != NULL || NumChars == 0)
218 Цикл — for (uint32 Idx = 0; Idx < NumChars; ++Idx)
220   Вызывает ReportFile->Serialize(const_cast< TCHAR* >( &UTFString4BytesChar[Idx] ), 2)
```

<a id="sym-1204247"></a>

## __anoncd1a3d3d0111::WriteLine

Source/Runtime/Core/Private/Unix/UnixPlatformCrashContext.cpp, строка 227 · function

```
void __anoncd1a3d3d0111::WriteLine(FArchive * ReportFile,const TCHAR * Line)
```

AST · строки 227–238

```
229 Если ( Line != NULL )
231   Объявляет — int64 NumChars = FCString::Strlen(Line);
232   Вызывает WriteUTF16String(ReportFile, Line, NumChars)
236 Объявляет — static TCHAR WindowsTerminator[] = TEXT("\r\n");
237 Вызывает WriteUTF16String(ReportFile, WindowsTerminator, 2)
```

<a id="sym-1204248"></a>

## FUnixCrashContext::GenerateReport

Source/Runtime/Core/Private/Unix/UnixPlatformCrashContext.cpp, строка 244 · function

```
void FUnixCrashContext::GenerateReport(const FString & DiagnosticsPath) const
```

AST · строки 244–299

```
246 Объявляет — FArchive* ReportFile = IFileManager::Get().CreateFileWriter(*DiagnosticsPath);
247 Если (ReportFile != NULL)
249   Объявляет — FString Line;
251   Вызывает WriteLine(ReportFile, "Generating report for minidump")
252   Вызывает WriteLine(ReportFile)
254   Записывает в Line значение FString::Printf(TEXT("Application version %d.%d.%d.0" ), FEngineVersion::Current().GetMajor(), FEngineVersion::Current().GetMinor(), FEngineVersion::Current().GetPatch())
255   Вызывает WriteLine(ReportFile, TCHAR_TO_UTF8(*Line))
257   Записывает в Line значение FString::Printf(TEXT(" ... built from changelist %d"), FEngineVersion::Current().GetChangelist())
258   Вызывает WriteLine(ReportFile, TCHAR_TO_UTF8(*Line))
259   Вызывает WriteLine(ReportFile)
261   Объявляет — utsname UnixName;
262   Если (uname(&UnixName) == 0)
264     Записывает в Line значение FString::Printf(TEXT( "OS version %s %s (network name: %s)" ), UTF8_TO_TCHAR(UnixName.sysname), UTF8_TO_TCHAR(UnixName.release), UTF8_TO_TCHAR(UnixName.nodename))
265     Вызывает WriteLine(ReportFile, TCHAR_TO_UTF8(*Line))
266     Записывает в Line значение FString::Printf( TEXT( "Running %d %s processors (%d logical cores)" ), FPlatformMisc::NumberOfCores(), UTF8_TO_TCHAR(UnixName.machine), FPlatformMisc::NumberOfCoresIncludingHyperthreads())
267     Вызывает WriteLine(ReportFile, TCHAR_TO_UTF8(*Line))
269   Иначе
271     Записывает в Line значение FString::Printf(TEXT("OS version could not be determined (%d, %s)"), errno, UTF8_TO_TCHAR(strerror(errno)))
272     Вызывает WriteLine(ReportFile, TCHAR_TO_UTF8(*Line))
273     Записывает в Line значение FString::Printf( TEXT( "Running %d unknown processors" ), FPlatformMisc::NumberOfCores())
274     Вызывает WriteLine(ReportFile, TCHAR_TO_UTF8(*Line))
276   Записывает в Line значение FString::Printf(TEXT("Exception was \"%s\""), SignalDescription)
277   Вызывает WriteLine(ReportFile, TCHAR_TO_UTF8(*Line))
278   Вызывает WriteLine(ReportFile)
280   Вызывает WriteLine(ReportFile, "<SOURCE START>")
281   Вызывает WriteLine(ReportFile, "<SOURCE END>")
282   Вызывает WriteLine(ReportFile)
284   Вызывает WriteLine(ReportFile, "<CALLSTACK START>")
285   Вызывает WriteLine(ReportFile, MinidumpCallstackInfo)
286   Вызывает WriteLine(ReportFile, "<CALLSTACK END>")
287   Вызывает WriteLine(ReportFile)
289   Вызывает WriteLine(ReportFile, "0 loaded modules")
291   Вызывает WriteLine(ReportFile)
293   Записывает в Line значение FString::Printf(TEXT("Report end!"))
294   Вызывает WriteLine(ReportFile, TCHAR_TO_UTF8(*Line))
296   Вызывает ReportFile->Close()
297   Операция — delete ReportFile
```

<a id="sym-1204249"></a>

## FUnixCrashContext::CaptureStackTrace

Source/Runtime/Core/Private/Unix/UnixPlatformCrashContext.cpp, строка 301 · function

```
void FUnixCrashContext::CaptureStackTrace(void * ErrorProgramCounter)
```

AST · строки 301–324

```
304 Если (!bCapturedBacktrace)
306   Записывает в bCapturedBacktrace значение true
308   Объявляет — static const SIZE_T StackTraceSize = 65535;
309   Объявляет — static ANSICHAR StackTrace[StackTraceSize];
310   Записывает в StackTrace[0] значение 0
312   Вызывает CapturePortableCallStack(ErrorProgramCounter, this)
315   Вызывает FPlatformStackWalk::StackWalkAndDump( StackTrace, StackTraceSize, ErrorProgramCounter, this)
317   Ветка препроцессора — #if !PLATFORM_LINUX
318     Вызывает printf("StackTrace:\n%s\n", StackTrace)
321   Вызывает FCString::StrncatTruncateDest( GErrorHist, UE_ARRAY_COUNT(GErrorHist), UTF8_TO_TCHAR(StackTrace) )
322   Вызывает CreateExceptionInfoString(Signal, Info, Context)
```

<a id="sym-1204250"></a>

## FUnixCrashContext::CaptureThreadStackTrace

Source/Runtime/Core/Private/Unix/UnixPlatformCrashContext.cpp, строка 326 · function

```
void FUnixCrashContext::CaptureThreadStackTrace(uint32_t ThreadId)
```

AST · строки 326–351

```
329 Если (!bCapturedBacktrace)
331   Записывает в bCapturedBacktrace значение true
333   Вызывает CaptureThreadPortableCallStack(ThreadId, this)
338   Объявляет — static const SIZE_T StackTraceSize = 65535;
339   Объявляет — static ANSICHAR StackTrace[StackTraceSize];
340   Записывает в StackTrace[0] значение 0
341   Цикл — for ( int i=0; i<CallStack.Num(); i++ )
343     Вызывает FPlatformStackWalk::ProgramCounterToHumanReadableString( i, CallStack[i].BaseAddress + CallStack[i].Offset, StackTrace, StackTraceSize, this )
344     Вызывает FCStringAnsi::StrncatTruncateDest(StackTrace, (int32)StackTraceSize, LINE_TERMINATOR_ANSI)
```

<a id="sym-1204251"></a>

## BuildThreadContextEntry

Source/Runtime/Core/Private/Unix/UnixPlatformCrashContext.cpp, строка 362 · function

```
void BuildThreadContextEntry(FString & OutEntry,FString & CallstackScratch,uint32 ThreadId,const TCHAR * ThreadName,bool bIsCrashedThread,const TArray<FCrashStackFrame> & PortableStack)
```

AST · строки 362–396

```
364 Объявляет — int32 MaxModuleNameLen = 0;
365 Перебор — for (const FCrashStackFrame& StFrame : PortableStack)
367   Записывает в MaxModuleNameLen значение FMath::Max(MaxModuleNameLen, StFrame.ModuleName.Len())
370 Вызывает OutEntry.Reset()
371 Обновляет OutEntry операцией += с TEXT("<Thread>")
373 Обновляет OutEntry операцией += с TEXT("<CallStack>")
374 Вызывает CallstackScratch.Reset()
375 Перебор — for (const FCrashStackFrame& StFrame : PortableStack)
377   Обновляет CallstackScratch операцией += с FString::Printf(TEXT("%-*s 0x%016llx + %-16llx"), MaxModuleNameLen + 1, *StFrame.ModuleName, StFrame.BaseAddress, StFrame.Offset)
378   Обновляет CallstackScratch операцией += с LINE_TERMINATOR
380 Вызывает FGenericCrashContext::AppendEscapedXMLString(OutEntry, *CallstackScratch)
381 Обновляет OutEntry операцией += с TEXT("</CallStack>")
382 Обновляет OutEntry операцией += с LINE_TERMINATOR
384 Обновляет OutEntry операцией += с FString::Printf(TEXT("<IsCrashed>%s</IsCrashed>"), bIsCrashedThread ? TEXT("true") : TEXT("false"))
385 Обновляет OutEntry операцией += с LINE_TERMINATOR
386 Обновляет OutEntry операцией += с TEXT("<Registers></Registers>")
387 Обновляет OutEntry операцией += с LINE_TERMINATOR
388 Обновляет OutEntry операцией += с FString::Printf(TEXT("<ThreadID>%d</ThreadID>"), ThreadId)
389 Обновляет OutEntry операцией += с LINE_TERMINATOR
390 Обновляет OutEntry операцией += с TEXT("<ThreadName>")
391 Вызывает FGenericCrashContext::AppendEscapedXMLString(OutEntry, ThreadName)
392 Обновляет OutEntry операцией += с TEXT("</ThreadName>")
393 Обновляет OutEntry операцией += с LINE_TERMINATOR
394 Обновляет OutEntry операцией += с TEXT("</Thread>")
395 Обновляет OutEntry операцией += с LINE_TERMINATOR
```

<a id="sym-1204252"></a>

## FUnixCrashContext::CaptureAllThreadContexts

Source/Runtime/Core/Private/Unix/UnixPlatformCrashContext.cpp, строка 399 · function

```
void FUnixCrashContext::CaptureAllThreadContexts()
```

AST · строки 399–491

```
401 Ветка препроцессора — #if PLATFORM_SUPPORTS_ALL_THREAD_BACKTRACES
402   Если (!CVarUnixCaptureAllThreadStacks.AsVariable()->GetBool())
404     Завершает вызов без значения
407   Объявляет — const uint32 CrashThreadId = FPlatformTLS::GetCurrentThreadId();
408   Объявляет — const int32 MaxChars = CVarUnixCaptureAllThreadStacksMaxChars.AsVariable()->GetInt();
410   Вызывает AllThreadContextsString.Reserve(MaxChars > 0 ? MaxChars : 128 * 1024)
412   Объявляет — int32 NumThreadsWritten = 0;
413   Объявляет — bool bStoppedOnBudget = false;
414   Объявляет — bool bCrashedThreadWritten = false;
418   Объявляет — FString ThreadEntry;
419   Объявляет — FString CallstackScratch;
424   Если (CallStack.Num() > 0)
426     Вызывает BuildThreadContextEntry(ThreadEntry, CallstackScratch, CrashThreadId, *FThreadManager::GetThreadName(CrashThreadId), true, CallStack)
427     Если (MaxChars <= 0 || ThreadEntry.Len() <= MaxChars)
429       Обновляет AllThreadContextsString операцией += с ThreadEntry
430       Операция — ++NumThreadsWritten
431       Записывает в bCrashedThreadWritten значение true
436   Записывает в GUnixStackWalkNoCrashOnTimeout значение true
438   Вызывает FThreadManager::Get().ForEachThreadStackBackTrace( [this, CrashThreadId, MaxChars, bCrashedThreadWritten, &ThreadEntry, &CallstackScratch, &NumThreadsWritten, &bStoppedOnBudget] (uint32 ThreadId, const TCHAR* ThreadName, const TConstArrayView<uint64>& StackTrace) { if (ThreadId == CrashThreadId && bCrashedThreadWritten) { return true; } TArray<FCrashStackFrame> PortableStack; if (ThreadId == CrashThreadId && CallStack.Num() > 0) { // For the crashing thread, use the already-captured CallStack which has // better accuracy from the signal context than a re-capture would PortableStack = CallStack; } else { GetPortableCallStack(StackTrace.GetData(), StackTrace.Num(), PortableStack); } // Skip threads where we failed to capture a callstack (e.g. thread already // exited, or the RT signal could not be delivered). This matches Windows // behavior where such threads don't appear with empty stacks. if (PortableStack.Num() == 0 && ThreadId != CrashThreadId) { return true; } // Built whole so that hitting the budget below cannot leave a partial <Thread> in the XML. BuildThreadContextEntry(ThreadEntry, CallstackScratch, ThreadId, ThreadName, ThreadId == CrashThreadId, PortableStack); if (MaxChars > 0 && AllThreadContextsString.Len() + ThreadEntry.Len() > MaxChars) { // Returning false stops the iteration, so we also stop signalling the rest. bStoppedOnBudget = true; return false; } AllThreadContextsString += ThreadEntry; ++NumThreadsWritten; return true; })
483   Записывает в GUnixStackWalkNoCrashOnTimeout значение false
485   Если (bStoppedOnBudget)
487     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("CaptureAllThreadContexts: stopped after %d threads, reached the %d character budget (unix.CaptureAllThreadStacksMaxChars)\n"), NumThreadsWritten, MaxChars)
```

<a id="sym-1204253"></a>

## FUnixCrashContext::CaptureAllThreadContexts::__anoncd1a3d3d0202

Source/Runtime/Core/Private/Unix/UnixPlatformCrashContext.cpp, строка 441 · function

```
FUnixCrashContext::CaptureAllThreadContexts::__anoncd1a3d3d0202(uint32 ThreadId, const TCHAR* ThreadName, const TConstArrayView<uint64>& StackTrace)
```

Лямбда AST · строки 441–481

```
439 Захват лямбды — [this, CrashThreadId, MaxChars, bCrashedThreadWritten, &ThreadEntry, &CallstackScratch, &NumThreadsWritten, &bStoppedOnBudget]
442 Если (ThreadId == CrashThreadId && bCrashedThreadWritten)
444   Возвращает true
447 Объявляет — TArray<FCrashStackFrame> PortableStack;
448 Если (ThreadId == CrashThreadId && CallStack.Num() > 0)
452   Записывает в PortableStack значение CallStack
454 Иначе
456   Вызывает GetPortableCallStack(StackTrace.GetData(), StackTrace.Num(), PortableStack)
462 Если (PortableStack.Num() == 0 && ThreadId != CrashThreadId)
464   Возвращает true
468 Вызывает BuildThreadContextEntry(ThreadEntry, CallstackScratch, ThreadId, ThreadName, ThreadId == CrashThreadId, PortableStack)
470 Если (MaxChars > 0 && AllThreadContextsString.Len() + ThreadEntry.Len() > MaxChars)
473   Записывает в bStoppedOnBudget значение true
474   Возвращает false
477 Обновляет AllThreadContextsString операцией += с ThreadEntry
478 Операция — ++NumThreadsWritten
480 Возвращает true
```

<a id="sym-1204254"></a>

## FUnixCrashContext::GetPlatformAllThreadContextsString

Source/Runtime/Core/Private/Unix/UnixPlatformCrashContext.cpp, строка 493 · function

```
bool FUnixCrashContext::GetPlatformAllThreadContextsString(FString & OutStr) const
```

AST · строки 493–497

```
495 Записывает в OutStr значение MoveTemp(AllThreadContextsString)
496 Возвращает !OutStr.IsEmpty()
```

<a id="sym-1204255"></a>

## FUnixCrashContext::GetPortableCallStack

Source/Runtime/Core/Private/Unix/UnixPlatformCrashContext.cpp, строка 499 · function

```
void FUnixCrashContext::GetPortableCallStack(const uint64 * StackFrames,int32 NumStackFrames,TArray<FCrashStackFrame> & OutCallStack) const
```

AST · строки 499–531

```
502 Вызывает OutCallStack.Reset(NumStackFrames)
503 Цикл — for (int32 Idx = 0; Idx < NumStackFrames; Idx++)
505   Объявляет — const uint64 StackFrame = StackFrames[Idx];
508   Объявляет — const FStackWalkModuleInfo* FoundModule = nullptr;
510   Объявляет — Dl_info DylibInfo;
511   Объявляет — int32 Result = dladdr((const void*)StackFrame, &DylibInfo);
512   Если (Result != 0)
514     Объявляет — ANSICHAR* DylibPath = (ANSICHAR*)DylibInfo.dli_fname;
515     Объявляет — ANSICHAR* DylibName = FCStringAnsi::Strrchr(DylibPath, '/');
516     Если (DylibName)
518       Обновляет DylibName операцией += с 1
520     Иначе
522       Записывает в DylibName значение DylibPath
524     Вызывает OutCallStack.Add(FCrashStackFrame(FPaths::GetBaseFilename(DylibName), (uint64)DylibInfo.dli_fbase, StackFrame - (uint64)DylibInfo.dli_fbase))
526   Иначе
528     Вызывает OutCallStack.Add(FCrashStackFrame(TEXT("Unknown"), 0, StackFrame))
```

<a id="sym-1204256"></a>

## UnixCrashReporterTracker::Tick

Source/Runtime/Core/Private/Unix/UnixPlatformCrashContext.cpp, строка 563 · function

```
bool UnixCrashReporterTracker::Tick(float DeltaTime)
```

AST · строки 563–599

```
565 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UnixCrashReporterTracker_Tick)
567 Объявляет — uint32 NumActiveProcess = NumUploadingProcesses.load(std::memory_order_relaxed);
569 Если (NumActiveProcess > 0)
571   Цикл — for (uint32 ProcessNumber = 0; ProcessNumber < MaxProcessSlots; ++ProcessNumber)
573     Объявляет — CrashReporterProcess& CurrentSlot = Processes[ProcessNumber];
575     Объявляет — SlotStatus IsUploading = SlotStatus::Uploading;
576     Объявляет — const SlotStatus IsClosing = SlotStatus::Closing;
579     Если (CurrentSlot.Status.compare_exchange_weak(IsUploading, IsClosing))
581       Если (!FPlatformProcess::IsProcRunning(CurrentSlot.Process))
583         Вызывает FPlatformProcess::CloseProc(CurrentSlot.Process)
584         Записывает в CurrentSlot.Process значение FProcHandle()
586         Операция — --NumUploadingProcesses
587         Записывает в CurrentSlot.Status значение SlotStatus::Available
589       Иначе
591         Записывает в CurrentSlot.Status значение SlotStatus::Uploading
598 Возвращает true
```

<a id="sym-1204257"></a>

## UnixCrashReporterTracker::PreInit

Source/Runtime/Core/Private/Unix/UnixPlatformCrashContext.cpp, строка 601 · function

```
void UnixCrashReporterTracker::PreInit()
```

AST · строки 601–621

```
603 Перебор — for (CrashReporterProcess& CurrentSlot : Processes)
605   Записывает в CurrentSlot.Status значение SlotStatus::Available
608 Объявляет — uint32 ActiveProcessSlots = UE_ARRAY_COUNT(Processes);
611 Если (IsRunningDedicatedServer())
613   Записывает в ActiveProcessSlots значение FMath::Min((uint32)SERVER_MAX_CONCURRENT_REPORTS, ActiveProcessSlots)
617 Записывает в UnixCrashReporterTracker::MaxProcessSlots значение ActiveProcessSlots
620 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateStatic(&UnixCrashReporterTracker::Tick), 1.f)
```

<a id="sym-1204258"></a>

## UnixCrashReporterTracker::WaitForProcWithTimeout

Source/Runtime/Core/Private/Unix/UnixPlatformCrashContext.cpp, строка 632 · function

```
bool UnixCrashReporterTracker::WaitForProcWithTimeout(FProcHandle Proc,const double TimeoutInSec,const double SleepIntervalInSec)
```

AST · строки 632–651

```
634 Объявляет — double StartSeconds = FPlatformTime::Seconds();
635 Цикл — for (;;)
637   Если (!FPlatformProcess::IsProcRunning(Proc))
639     Выходит из ближайшего цикла или switch — break;
642   Если (FPlatformTime::Seconds() - StartSeconds > TimeoutInSec)
644     Возвращает false
647   Вызывает FPlatformProcess::Sleep(static_cast<float>(SleepIntervalInSec))
648 Операция — ;
650 Возвращает true
```

<a id="sym-1204259"></a>

## UnixCrashReporterTracker::RemoveValidCrashReportTickerForChildProcess

Source/Runtime/Core/Private/Unix/UnixPlatformCrashContext.cpp, строка 653 · function

```
void UnixCrashReporterTracker::RemoveValidCrashReportTickerForChildProcess()
```

AST · строки 653–662

```
655 Цикл — for (uint32 ProcessNumber = 0; ProcessNumber < UnixCrashReporterTracker::MaxProcessSlots; ++ProcessNumber)
657   Записывает в UnixCrashReporterTracker::Processes[ProcessNumber].Process значение FProcHandle()
658   Записывает в UnixCrashReporterTracker::Processes[ProcessNumber].Status значение UnixCrashReporterTracker::SlotStatus::Available
661 Записывает в UnixCrashReporterTracker::NumUploadingProcesses значение 0
```

<a id="sym-1204260"></a>

## CopyLogFileForCrashReport

Source/Runtime/Core/Private/Unix/UnixPlatformCrashContext.cpp, строка 678 · function

```
bool CopyLogFileForCrashReport(const TCHAR * DestPath,const TCHAR * SourcePath)
```

AST · строки 678–710

```
680 Объявляет — static constexpr int64 CopyBufferSize = 64 * 1024;
681 Объявляет — static uint8 CopyBuffer[CopyBufferSize];
683 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
685 Объявляет — TUniquePtr<IFileHandle> SourceFile(PlatformFile.OpenRead(SourcePath, true));
686 Если (!SourceFile)
688   Возвращает false
691 Объявляет — TUniquePtr<IFileHandle> DestFile(PlatformFile.OpenWrite(DestPath, false, true));
692 Если (!DestFile)
694   Возвращает false
697 Объявляет — int64 BytesRemaining = SourceFile->Size();
698 Цикл с условием — while (BytesRemaining > 0)
700   Объявляет — const int64 BytesThisPass = FMath::Min(BytesRemaining, CopyBufferSize);
701   Если (!SourceFile->Read(CopyBuffer, BytesThisPass) || !DestFile->Write(CopyBuffer, BytesThisPass))
703     Возвращает false
706   Обновляет BytesRemaining операцией -= с BytesThisPass
709 Возвращает true
```

<a id="sym-1204261"></a>

## FUnixCrashContext::AddPlatformSpecificProperties

Source/Runtime/Core/Private/Unix/UnixPlatformCrashContext.cpp, строка 713 · function

```
void FUnixCrashContext::AddPlatformSpecificProperties() const
```

AST · строки 713–729

```
715 Вызывает AddCrashProperty(TEXT("CrashSignal"), Signal)
717 Объявляет — ANSICHAR* AnsiSignalName = strsignal(Signal);
718 Если (AnsiSignalName != nullptr)
720   Объявляет — TStringBuilder<32> SignalName;
721   Вызывает SignalName.Append(AnsiSignalName)
723   Вызывает AddCrashProperty(TEXT("CrashSignalName"), *SignalName)
725 Иначе
727   Вызывает AddCrashProperty(TEXT("CrashSignalName"), TEXT("Unknown"))
```

<a id="sym-1204262"></a>

## FUnixCrashContext::GenerateCrashInfoAndLaunchReporter

Source/Runtime/Core/Private/Unix/UnixPlatformCrashContext.cpp, строка 731 · function

```
void FUnixCrashContext::GenerateCrashInfoAndLaunchReporter() const
```

AST · строки 731–1084

```
733 Объявляет — const bool bReportingNonCrash = IsTypeContinuable(Type);
736 Ветка препроцессора — #if !IS_PROGRAM
739   Объявляет — FString CrashGuid;
740   Если (!FParse::Value(FCommandLine::Get(), TEXT("CrashGUID="), CrashGuid) || CrashGuid.Len() <= 0)
742     Записывает в CrashGuid значение FGuid::NewGuid().ToString()
763   Объявляет — bool bUnattended = FApp::IsUnattended() || (!IsInteractiveEnsureMode() && bReportingNonCrash) || IsRunningDedicatedServer();
765   Ветка препроцессора — #if PLATFORM_LINUX
767     Если (!bUnattended)
770       Если (getenv("DISPLAY") == nullptr)
772         Записывает в bUnattended значение true
777   Объявляет — bool bImplicitSend = false;
778   Если (!UE_EDITOR && GConfig && !bReportingNonCrash)
781     Вызывает GConfig->GetBool(TEXT("CrashReportClient"), TEXT("bImplicitSend"), bImplicitSend, GEngineIni)
785   Объявляет — bool bSendUnattendedBugReports = false;
786   Если (GConfig)
788     Вызывает GConfig->GetBool(TEXT("/Script/UnrealEd.CrashReportsPrivacySettings"), TEXT("bSendUnattendedBugReports"), bSendUnattendedBugReports, GEditorSettingsIni)
792   Объявляет — bool bSendUsageData = true;
793   Если (GConfig)
795     Вызывает GConfig->GetBool(TEXT("/Script/UnrealEd.AnalyticsPrivacySettings"), TEXT("bSendUsageData"), bSendUsageData, GEditorSettingsIni)
799   Объявляет — bool bAgreeToCrashUpload = false;
800   Если (!UE_EDITOR && GConfig)
802     Вызывает GConfig->GetBool(TEXT("CrashReportClient"), TEXT("bAgreeToCrashUpload"), bAgreeToCrashUpload, GEngineIni)
805   Если (BuildSettings::IsLicenseeVersion() && !UE_EDITOR)
808     Записывает в bSendUnattendedBugReports значение false
809     Записывает в bAgreeToCrashUpload значение false
810     Записывает в bSendUsageData значение false
813   Объявляет — bool bSkipCRC = bUnattended && !bSendUnattendedBugReports && !bAgreeToCrashUpload;
815   Если (!bSkipCRC)
817     Объявляет — const TCHAR* TypeString = TEXT("crash");
818     Выбор ветви — switch(Type)
820       Ветка ECrashContextType::Ensure
821         Записывает в TypeString значение TEXT("ensure")
822         Выходит из ближайшего цикла или switch — break;
824       Ветка ECrashContextType::Stall
825         Записывает в TypeString значение TEXT("stall")
826         Выходит из ближайшего цикла или switch — break;
829     Объявляет — FString CrashInfoFolder = FPaths::Combine(*FPaths::ProjectSavedDir(), TEXT("Crashes"), *FString::Printf(TEXT("%sinfo-%s-pid-%d-%s"), TypeString, FApp::GetProjectName(), getpid(), *CrashGuid));
830     Объявляет — FString CrashInfoAbsolute = FPaths::ConvertRelativePathToFull(CrashInfoFolder);
831     Если (IFileManager::Get().MakeDirectory(*CrashInfoAbsolute, true))
834       Объявляет — FAdditionalCrashContextParams Params = { .CrashedThreadId = GetCrashedThreadId() };
838       Вызывает DumpAdditionalContext(*CrashInfoFolder, Params)
841       Вызывает GenerateReport(FPaths::Combine(*CrashInfoAbsolute, TEXT("Diagnostics.txt")))
844       Объявляет — FString FilePath(CrashInfoFolder);
845       Обновляет FilePath операцией += с TEXT("/")
846       Обновляет FilePath операцией += с FGenericCrashContext::CrashContextRuntimeXMLNameW
847       Вызывает SerializeAsXML(*FilePath)
850       Объявляет — FString LogSrcAbsolute = FPlatformOutputDevices::GetAbsoluteLogFilename();
851       Объявляет — FString LogFolder = FPaths::GetPath(LogSrcAbsolute);
852       Объявляет — FString LogFilename = FPaths::GetCleanFilename(LogSrcAbsolute);
853       Объявляет — FString LogBaseFilename = FPaths::GetBaseFilename(LogSrcAbsolute);
854       Объявляет — FString LogExtension = FPaths::GetExtension(LogSrcAbsolute, true);
855       Объявляет — FString LogDstAbsolute = FPaths::Combine(*CrashInfoAbsolute, *LogFilename);
856       Вызывает FPaths::NormalizeDirectoryName(LogDstAbsolute)
859       Вызывает GLog->Flush()
861       Ветка препроцессора — #if !NO_LOGGING
862         Объявляет — bool bMemoryOnly = FPlatformOutputDevices::GetLog()->IsMemoryOnly();
863         Объявляет — bool bBacklogEnabled = FOutputDeviceRedirector::Get()->HasBacklogForCrash();
866         Объявляет — const uint64 MinDriveSpaceForCrashLog = 250 * 1024 * 1024;
868         Объявляет — const uint64 MaxFileSizeForCrashLog = 100 * 1024 * 1024;
871         Объявляет — uint64 TotalDiskSpace = 0;
872         Объявляет — uint64 TotalDiskFreeSpace = 0;
873         Объявляет — bool bLowDriveSpace = false;
874         Если (FPlatformMisc::GetDiskTotalAndFreeSpace(*CrashInfoAbsolute, TotalDiskSpace, TotalDiskFreeSpace))
876           Если (TotalDiskFreeSpace < MinDriveSpaceForCrashLog)
878             Записывает в bLowDriveSpace значение true
882         Если (!bLowDriveSpace)
884           Если (bMemoryOnly || bBacklogEnabled)
886             Объявляет — FArchive* LogFile = IFileManager::Get().CreateFileWriter(*LogDstAbsolute, FILEWRITE_AllowRead);
887             Если (LogFile)
889               Если (bMemoryOnly)
891                 Вызывает FPlatformOutputDevices::GetLog()->Dump(*LogFile)
893               Иначе
895                 Объявляет — FOutputDeviceArchiveWrapper Wrapper(LogFile);
896                 Вызывает GLog->SerializeBacklogForCrash(&Wrapper)
899               Вызывает LogFile->Flush()
900               Операция — delete LogFile
903           Иначе
906             Если (IFileManager::Get().FileExists(*LogSrcAbsolute) && IFileManager::Get().FileSize(*LogSrcAbsolute) <= MaxFileSizeForCrashLog)
908               Вызывает static_cast<void>(CopyLogFileForCrashReport(*LogDstAbsolute, *LogSrcAbsolute))
910             Иначе
912               Вызывает FFileHelper::SaveStringToFile(FString("Log not available, too large for submission to crash reporting backend"), *LogDstAbsolute)
916         Иначе
916           Если (TotalDiskFreeSpace >= MaxFileSizeForCrashLog)
918             Вызывает FFileHelper::SaveStringToFile(FString("Log not available, server has low available disk space"), *LogDstAbsolute)
923       Объявляет — const TCHAR* CrashConfigFilePath = GetCrashConfigFilePath();
924       Если (IFileManager::Get().FileExists(CrashConfigFilePath))
926         Объявляет — FString CrashConfigFilename = FPaths::GetCleanFilename(CrashConfigFilePath);
927         Объявляет — FString CrashConfigDstAbsolute = FPaths::Combine(*CrashInfoAbsolute, *CrashConfigFilename);
928         Вызывает static_cast<void>(IFileManager::Get().Copy(*CrashConfigDstAbsolute, CrashConfigFilePath))
930       Ветка препроцессора — #if WITH_EDITOR
931         Объявляет — FString CrashReportClientPath = FPaths::ConvertRelativePathToFull(FPlatformProcess::GenerateApplicationPath(TEXT("CrashReportClientEditor"), EBuildConfiguration::Development));
932         Ветка препроцессора — #else
933           Объявляет — FString CrashReportClientPath = FPaths::ConvertRelativePathToFull(FPlatformProcess::GenerateApplicationPath(TEXT("CrashReportClient"), EBuildConfiguration::Development));
935       Объявляет — FString CrashReportLogFilename = LogBaseFilename + TEXT("-CRC") + LogExtension;
936       Объявляет — FString CrashReportLogFilepath = FPaths::Combine(*LogFolder, *CrashReportLogFilename);
937       Объявляет — FString CrashReportClientArguments = " -Abslog=";
938       Обновляет CrashReportClientArguments операцией += с TEXT("\"\"") + CrashReportLogFilepath + TEXT("\"\"")
939       Обновляет CrashReportClientArguments операцией += с TEXT(" ")
942       Если (!bSendUsageData)
944         Обновляет CrashReportClientArguments операцией += с TEXT(" -NoAnalytics ")
947       Если (bImplicitSend)
949         Обновляет CrashReportClientArguments операцией += с TEXT(" -Unattended -ImplicitSend ")
951       Иначе
951         Если (bUnattended)
953           Обновляет CrashReportClientArguments операцией += с TEXT(" -Unattended ")
957       Если (IsRunningDedicatedServer() && FParse::Param(FCommandLine::Get(), TEXT("CleanCrashReports")))
959         Обновляет CrashReportClientArguments операцией += с TEXT(" -CleanCrashReports ")
962       Обновляет CrashReportClientArguments операцией += с TEXT("\"\"") + CrashInfoAbsolute + TEXT("/\"\"")
966       Объявляет — bool bStartCRCFromEngineHandler = true;
968       Если (GConfig)
970         Вызывает GConfig->GetBool(TEXT("CrashReportClient"), TEXT("bStartCRCFromEngineHandler"), bStartCRCFromEngineHandler, GEngineIni)
973       Если (bReportingNonCrash && bStartCRCFromEngineHandler)
975         Объявляет — bool bFoundEmptySlot = false;
977         Объявляет — constexpr double kEnsureTimeOut = 45.0;
978         Объявляет — constexpr float kEnsureSleepInterval = 0.1f;
979         Объявляет — double kTimeOutTimer = 0.0;
981         Цикл с условием — while (!bFoundEmptySlot)
984           Цикл — for( uint32 ProcessIdx=0; ProcessIdx < UnixCrashReporterTracker::MaxProcessSlots; ++ProcessIdx )
986             Объявляет — UnixCrashReporterTracker::SlotStatus IsAvailable = UnixCrashReporterTracker::SlotStatus::Available;
987             Объявляет — const UnixCrashReporterTracker::SlotStatus IsSpawning = UnixCrashReporterTracker::SlotStatus::Spawning;
990             Если (UnixCrashReporterTracker::Processes[ProcessIdx].Status.compare_exchange_weak(IsAvailable, IsSpawning))
992               Записывает в UnixCrashReporterTracker::Processes[ProcessIdx].Process значение FPlatformProcess::CreateProc( *CrashReportClientPath, *CrashReportClientArguments, true, false, false, NULL, 0, NULL, NULL)
995               Операция — ++UnixCrashReporterTracker::NumUploadingProcesses
996               Записывает в UnixCrashReporterTracker::Processes[ProcessIdx].Status значение UnixCrashReporterTracker::SlotStatus::Uploading
998               Записывает в bFoundEmptySlot значение true
999               Выходит из ближайшего цикла или switch — break;
1004           Если (!bFoundEmptySlot)
1007             Если (IsRunningDedicatedServer())
1009               Вызывает UE_LOGF(LogCore, Warning, "Too many reports already in progress, skipping upload of this one.")
1010               Записывает в bFoundEmptySlot значение true
1012             Иначе
1014               Вызывает FPlatformProcess::Sleep(kEnsureSleepInterval)
1015               Вызывает UnixCrashReporterTracker::Tick(0.001f)
1017               Обновляет kTimeOutTimer операцией += с kEnsureSleepInterval
1020               Если (kTimeOutTimer >= kEnsureTimeOut)
1022                 Объявляет — UnixCrashReporterTracker::SlotStatus IsUploading = UnixCrashReporterTracker::SlotStatus::Uploading;
1023                 Объявляет — const UnixCrashReporterTracker::SlotStatus IsKilling = UnixCrashReporterTracker::SlotStatus::Killing;
1026                 Если (UnixCrashReporterTracker::Processes[0].Status.compare_exchange_weak(IsUploading, IsKilling))
1028                   Вызывает UE_LOGF(LogCore, Warning, "Terminated CrashReport process[0]")
1030                   Вызывает FPlatformProcess::TerminateProc(UnixCrashReporterTracker::Processes[0].Process)
1031                   Записывает в UnixCrashReporterTracker::Processes[0].Process значение FProcHandle()
1033                   Операция — --UnixCrashReporterTracker::NumUploadingProcesses
1034                   Записывает в UnixCrashReporterTracker::Processes[0].Status значение UnixCrashReporterTracker::SlotStatus::Available
1042       Иначе
1042         Если (bStartCRCFromEngineHandler)
1045           Объявляет — FProcHandle RunningProc = FPlatformProcess::CreateProc(*CrashReportClientPath, *CrashReportClientArguments, true, false, false, NULL, 0, NULL, NULL);
1050           Объявляет — const double kCrashTimeOut = 8 * 60.0;
1052           Объявляет — const double kCrashSleepInterval = 1.0;
1053           Если (!UnixCrashReporterTracker::WaitForProcWithTimeout(RunningProc, kCrashTimeOut, kCrashSleepInterval))
1055             Вызывает FPlatformProcess::TerminateProc(RunningProc)
1058           Вызывает FPlatformProcess::CloseProc(RunningProc)
1061     Иначе
1063       Вызывает UE_LOGF(LogCore, Warning, "MakeDirectory %ls failed", *CrashInfoAbsolute)
1069 Если (!bReportingNonCrash)
1073   Вызывает printf("Engine crash handling finished; re-raising signal %d for the default handler. Good bye.\n", Signal)
1074   Вызывает fflush(stdout)
1076   Объявляет — struct sigaction ResetToDefaultAction;
1077   Вызывает FMemory::Memzero(ResetToDefaultAction)
1078   Записывает в ResetToDefaultAction.sa_handler значение SIG_DFL
1079   Вызывает sigfillset(&ResetToDefaultAction.sa_mask)
1080   Вызывает sigaction(Signal, &ResetToDefaultAction, nullptr)
1082   Вызывает raise(Signal)
```

<a id="sym-1204263"></a>

## DefaultCrashHandler

Source/Runtime/Core/Private/Unix/UnixPlatformCrashContext.cpp, строка 1089 · function

```
void DefaultCrashHandler(const FUnixCrashContext & Context)
```

AST · строки 1089–1114

```
1091 Вызывает printf("DefaultCrashHandler: Signal=%d\n", Context.Signal)
1094 Вызывает FThreadHeartBeat::Get().Stop()
1097 Вызывает const_cast<FUnixCrashContext&>(Context).CaptureStackTrace(Context.ErrorFrame)
1098 Вызывает const_cast<FUnixCrashContext&>(Context).CaptureAllThreadContexts()
1099 Если (GLog)
1101   Вызывает GLog->Panic()
1103 Если (GWarn)
1105   Вызывает GWarn->Flush()
1107 Если (GError)
1109   Вызывает GError->Flush()
1110   Вызывает GError->HandleError()
1113 Возвращает Context.GenerateCrashInfoAndLaunchReporter()
```

<a id="sym-1204264"></a>

## __anoncd1a3d3d0311::ItoANSI

Source/Runtime/Core/Private/Unix/UnixPlatformCrashContext.cpp, строка 1130 · function

```
const ANSICHAR * __anoncd1a3d3d0311::ItoANSI(uint64 Val,uint64 Base)
```

AST · строки 1130–1155

```
1132 Объявляет — uint64 Index = 62;
1133 Объявляет — int32 Pad = 0;
1134 Записывает в Base значение FMath::Clamp<uint64>(Base, 2, 16)
1135 Если (Val)
1137   Цикл — for (; Val && Index; --Index, Val /= Base, --Pad)
1139     Записывает в AnsiInternalBuffer[Index] значение "0123456789abcdef"[Val % Base]
1142 Иначе
1144   Записывает в AnsiInternalBuffer[Index--] значение '0'
1145   Операция — --Pad
1148 Цикл с условием — while (Pad > 0)
1150   Записывает в AnsiInternalBuffer[Index--] значение '0'
1151   Операция — --Pad
1154 Возвращает &AnsiInternalBuffer[Index + 1]
```

<a id="sym-1204265"></a>

## PlatformCrashHandler

Source/Runtime/Core/Private/Unix/UnixPlatformCrashContext.cpp, строка 1159 · function

```
void PlatformCrashHandler(int32 Signal,siginfo_t * Info,void * Context)
```

AST с фрагментами · строки 1159–1240

```
1161 Вызывает fprintf(stderr, "Signal %d caught.\n", Signal)
1164 Вызывает FThreadHeartBeat::Get().Stop()
1167 Вызывает FPlatformMallocCrash::Get().SetAsGMalloc()
1170 Записывает в GMaxNumberFileMappingCache значение 0
1172 Объявляет — ECrashContextType Type;
1173 Объявляет — TStringBuilder<128> DefaultErrorMessage;
1174 Объявляет — const TCHAR* ErrorMessage;
1175 Объявляет — void* ErrorProgramCounter;
1177 Если (GCrashErrorMessage == nullptr)
1179   Ветка препроцессора — #if UE_SERVER
1181     Если ( Signal == SIGQUIT )
1183       Записывает в Type значение ECrashContextType::Hang
1185     Фрагмент с неоднозначным синтаксисом — else
1188   Записывает в Type значение ECrashContextType::Crash
1191   Вызывает DefaultErrorMessage.Append(TEXT("Caught signal "))
1192   Вызывает DefaultErrorMessage.Append(ItoANSI(Signal, 10))
1194   Объявляет — ANSICHAR* SignalName = strsignal(Signal);
1195   Если (SignalName != nullptr)
1197     Вызывает DefaultErrorMessage.Append(TEXT(" "))
1198     Вызывает DefaultErrorMessage.Append(SignalName)
1201   Если (Signal == SIGSYS)
1203     Вызывает DefaultErrorMessage.Append(TEXT(" from syscall "))
1204     Вызывает DefaultErrorMessage.Append(ItoANSI(Info->si_syscall, 10))
1207   Записывает в ErrorMessage значение *DefaultErrorMessage
1208   Записывает в ErrorProgramCounter значение __builtin_return_address(0)
1210 Иначе
1212   Записывает в Type значение GCrashErrorType
1213   Записывает в ErrorMessage значение GCrashErrorMessage
1214   Записывает в ErrorProgramCounter значение GCrashErrorProgramCounter
1218 Если (Type == ECrashContextType::Crash && FPlatformMemory::bIsOOM)
1220   Записывает в Type значение ECrashContextType::OutOfMemory
1223 Объявляет — FUnixCrashContext CrashContext(Type, ErrorMessage);
1224 Вызывает CrashContext.InitFromSignal(Signal, Info, Context)
1225 Записывает в CrashContext.FirstCrashHandlerFrame значение static_cast<uint64*>(__builtin_return_address(0))
1226 Записывает в CrashContext.ErrorFrame значение ErrorProgramCounter
1229 Вызывает FPlatformMisc::UngrabAllInput()
1231 Если (GCrashHandlerPointer)
1233   Вызывает GCrashHandlerPointer(CrashContext)
1235 Иначе
1238   Вызывает DefaultCrashHandler(CrashContext)
```

<a id="sym-1204266"></a>

## ThreadStackWalker

Source/Runtime/Core/Private/Unix/UnixPlatformCrashContext.cpp, строка 1242 · function

```
void ThreadStackWalker(int32 Signal,siginfo_t * Info,void * Context)
```

AST · строки 1242–1261

```
1244 Объявляет — ThreadStackUserData* ThreadStackData = static_cast<ThreadStackUserData*>(Info->si_value.sival_ptr);
1246 Если (ThreadStackData)
1248   Если (ThreadStackData->bCaptureCallStack)
1251     Объявляет — int32 IgnoreCount = 2;
1252     Вызывает FPlatformStackWalk::StackWalkAndDump(ThreadStackData->CallStack, ThreadStackData->CallStackSize, IgnoreCount)
1254   Иначе
1256     Записывает в ThreadStackData->BackTraceCount значение FPlatformStackWalk::CaptureStackBackTrace(ThreadStackData->BackTrace, ThreadStackData->CallStackSize)
1259   Записывает в ThreadStackData->bDone значение true
```

<a id="sym-1204267"></a>

## FUnixPlatformMisc::SetGracefulTerminationHandler

Source/Runtime/Core/Private/Unix/UnixPlatformCrashContext.cpp, строка 1263 · function

```
void FUnixPlatformMisc::SetGracefulTerminationHandler()
```

AST · строки 1263–1273

```
1265 Объявляет — struct sigaction Action;
1266 Вызывает FMemory::Memzero(Action)
1267 Записывает в Action.sa_sigaction значение GracefulTerminationHandler
1268 Вызывает sigfillset(&Action.sa_mask)
1269 Записывает в Action.sa_flags значение SA_SIGINFO | SA_RESTART | SA_ONSTACK
1270 Вызывает sigaction(SIGINT, &Action, nullptr)
1271 Вызывает sigaction(SIGTERM, &Action, nullptr)
1272 Вызывает sigaction(SIGHUP, &Action, nullptr)
```

<a id="sym-1204268"></a>

## FRunnableThreadUnix::AllocCrashHandlerStack

Source/Runtime/Core/Private/Unix/UnixPlatformCrashContext.cpp, строка 1278 · function

```
void * FRunnableThreadUnix::AllocCrashHandlerStack()
```

AST · строки 1278–1291

```
1280 Объявляет — SIZE_T PageSize = FPlatformMemory::GetConstants().PageSize;
1281 Объявляет — uint64 StackBufferSize = GetCrashHandlerStackSize();
1284 Объявляет — void* Ptr = mmap(nullptr, StackBufferSize + PageSize * 2, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON, -1, 0);
1287 Вызывает mprotect(Ptr, PageSize, PROT_NONE)
1288 Вызывает mprotect(reinterpret_cast<uint8*>(Ptr) + StackBufferSize + PageSize, PageSize, PROT_NONE)
1290 Возвращает reinterpret_cast<uint8*>(Ptr) + PageSize
```

<a id="sym-1204269"></a>

## FRunnableThreadUnix::FreeCrashHandlerStack

Source/Runtime/Core/Private/Unix/UnixPlatformCrashContext.cpp, строка 1293 · function

```
void FRunnableThreadUnix::FreeCrashHandlerStack(void * StackBuffer)
```

AST · строки 1293–1309

```
1295 Если (StackBuffer)
1297   Объявляет — SIZE_T PageSize = FPlatformMemory::GetConstants().PageSize;
1298   Объявляет — uint64 StackTraceSize = GetCrashHandlerStackSize();
1301   Объявляет — stack_t CurrentSignalHandlerStack;
1302   Вызывает FMemory::Memzero(CurrentSignalHandlerStack)
1303   Записывает в CurrentSignalHandlerStack.ss_flags значение SS_DISABLE
1304   Вызывает sigaltstack(&CurrentSignalHandlerStack, nullptr)
1307   Вызывает munmap(reinterpret_cast<uint8*>(StackBuffer) - PageSize, GetCrashHandlerStackSize() + PageSize * 2)
```

<a id="sym-1204270"></a>

## FRunnableThreadUnix::GetCrashHandlerStackSize

Source/Runtime/Core/Private/Unix/UnixPlatformCrashContext.cpp, строка 1314 · function

```
uint64 FRunnableThreadUnix::GetCrashHandlerStackSize()
```

AST · строки 1314–1328

```
1316 Если (GCrashHandlerStackSize == 0)
1318   Записывает в GCrashHandlerStackSize значение EConstants::CrashHandlerStackSize
1320 Иначе
1320   Если (GCrashHandlerStackSize < EConstants::CrashHandlerStackSizeMin)
1322     Записывает в GCrashHandlerStackSize значение EConstants::CrashHandlerStackSizeMin
1325 Вызывает check(IsAligned(GCrashHandlerStackSize, FPlatformMemory::GetConstants().PageSize))
1327 Возвращает GCrashHandlerStackSize
```

<a id="sym-1204271"></a>

## FUnixPlatformMisc::SetCrashHandler

Source/Runtime/Core/Private/Unix/UnixPlatformCrashContext.cpp, строка 1333 · function

```
void FUnixPlatformMisc::SetCrashHandler(void (* CrashHandler)(const FGenericCrashContext & Context))
```

AST · строки 1333–1421

```
1335 Записывает в GCrashHandlerPointer значение CrashHandler
1340 Объявляет — int HandledSignals[] = { // signals we consider crashes SIGQUIT, SIGABRT, SIGILL, SIGFPE, SIGBUS, SIGSEGV, SIGSYS, SIGTRAP, 0, // marks the end of crash signals SIGINT, SIGTERM, SIGHUP, SIGCHLD };
1358 Объявляет — struct sigaction Action;
1359 Вызывает FMemory::Memzero(Action)
1360 Вызывает sigfillset(&Action.sa_mask)
1361 Записывает в Action.sa_flags значение SA_SIGINFO | SA_RESTART | SA_ONSTACK
1362 Записывает в Action.sa_sigaction значение PlatformCrashHandler
1365 Перебор — for (int Signal : HandledSignals)
1367   Если (!Signal)
1370     Выходит из ближайшего цикла или switch — break;
1372   Вызывает sigaction(Signal, &Action, nullptr)
1376 Вызывает FMemory::Memzero(Action)
1377 Вызывает sigfillset(&Action.sa_mask)
1378 Записывает в Action.sa_flags значение SA_SIGINFO | SA_RESTART | SA_ONSTACK
1379 Записывает в Action.sa_handler значение SIG_IGN
1383 Цикл — for (int Signal = 1; Signal < SIGRTMIN; ++Signal)
1385   Объявляет — bool bSignalShouldBeIgnored = true;
1386   Перебор — for (int HandledSignal : HandledSignals)
1388     Если (Signal == HandledSignal)
1390       Записывает в bSignalShouldBeIgnored значение false
1391       Выходит из ближайшего цикла или switch — break;
1395   Если (GSignalToDefault && Signal == GSignalToDefault)
1397     Записывает в bSignalShouldBeIgnored значение false
1400   Если (bSignalShouldBeIgnored)
1402     Вызывает sigaction(Signal, &Action, nullptr)
1406 Объявляет — struct sigaction ActionForThread;
1407 Вызывает FMemory::Memzero(ActionForThread)
1408 Вызывает sigfillset(&ActionForThread.sa_mask)
1409 Записывает в ActionForThread.sa_flags значение SA_SIGINFO | SA_RESTART | SA_ONSTACK
1410 Записывает в ActionForThread.sa_sigaction значение ThreadStackWalker
1411 Вызывает sigaction(THREAD_CALLSTACK_GENERATOR, &ActionForThread, nullptr)
1413 Вызывает checkf(IsInGameThread(), TEXT("Crash handler for the game thread should be set from the game thread only."))
1415 Если (!FRunnableThreadUnix::MainThreadSignalHandlerStack)
1417   Записывает в FRunnableThreadUnix::MainThreadSignalHandlerStack значение FRunnableThreadUnix::AllocCrashHandlerStack()
1420 Вызывает FRunnableThreadUnix::SetupSignalHandlerStack(FRunnableThreadUnix::MainThreadSignalHandlerStack, FRunnableThreadUnix::GetCrashHandlerStackSize(), nullptr)
```

<a id="sym-1204272"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogUnixPlatformFile,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1204273"></a>

## __anon357862c70111::UnixStatToUEFileData

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 35 · function

```
FFileStatData __anon357862c70111::UnixStatToUEFileData(struct stat & FileInfo)
```

AST · строки 35–53

```
37 Объявляет — const bool bIsDirectory = S_ISDIR(FileInfo.st_mode);
39 Объявляет — int64 FileSize = -1;
40 Если (!bIsDirectory)
42   Записывает в FileSize значение FileInfo.st_size
45 Возвращает FFileStatData( UnixEpoch + FTimespan::FromSeconds(static_cast<double>(FileInfo.st_ctime)), UnixEpoch + FTimespan::FromSeconds(static_cast<double>(FileInfo.st_atime)), UnixEpoch + FTimespan::FromSeconds(static_cast<double>(FileInfo.st_mtime)), FileSize, bIsDirectory, !(FileInfo.st_mode & S_IWUSR) )
```

<a id="sym-1204274"></a>

## FUnixFileRegistry::FUnixFileRegistry

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 91 · function

```
FUnixFileRegistry::FUnixFileRegistry()
```

AST · строки 91–94

```
92 Инициализирует — : FFileHandleRegistry(200)
93 Пустое тело функции.
```

<a id="sym-1204275"></a>

## FUnixFileRegistry::PlatformInitialOpenFile

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 97 · prototype

```
FRegisteredFileHandle * FUnixFileRegistry::PlatformInitialOpenFile(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204351)

<a id="sym-1204276"></a>

## FUnixFileRegistry::PlatformReopenFile

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 98 · prototype

```
bool FUnixFileRegistry::PlatformReopenFile(FRegisteredFileHandle * Handle)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204352)

<a id="sym-1204277"></a>

## FUnixFileRegistry::PlatformCloseFile

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 99 · prototype

```
void FUnixFileRegistry::PlatformCloseFile(FRegisteredFileHandle * Handle)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204353)

<a id="sym-1204278"></a>

## FFileHandleUnix::IsValid

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 113 · function

```
bool FFileHandleUnix::IsValid()
```

Результат определяет оператор != для левого операнда FileHandle и правого операнда -1.

AST · строки 113–116

```
115 Возвращает FileHandle != -1
```

<a id="sym-1204279"></a>

## FFileHandleUnix::FFileHandleUnix

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 119 · function

```
FFileHandleUnix::FFileHandleUnix(int32 InFileHandle,const TCHAR * InFilename,bool InFileOpenAsWrite)
```

AST · строки 119–136

```
120 Инициализирует — : FileHandle(InFileHandle) , Filename(InFilename) , FileOffset(0) , FileSize(0) , FileOpenAsWrite(InFileOpenAsWrite)
126 Вызывает check(FileHandle > -1)
127 Вызывает check(Filename.Len() > 0)
130 Если (!FileOpenAsWrite)
132   Объявляет — struct stat FileInfo;
133   Вызывает fstat(FileHandle, &FileInfo)
134   Записывает в FileSize значение FileInfo.st_size
```

<a id="sym-1204280"></a>

## FFileHandleUnix::~FFileHandleUnix

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 138 · function

```
FFileHandleUnix::~FFileHandleUnix()
```

AST · строки 138–150

```
140 Если (FileOpenAsWrite)
142   Вызывает close(FileHandle)
144 Иначе
147   Вызывает GFileRegistry.UnTrackAndCloseFile(this)
149 Записывает в FileHandle значение -1
```

<a id="sym-1204281"></a>

## FFileHandleUnix::Tell

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 152 · function

```
int64 FFileHandleUnix::Tell()
```

AST · строки 152–163

```
154 Если (!FileOpenAsWrite)
156   Возвращает FileOffset
158 Иначе
160   Вызывает check(IsValid())
161   Возвращает lseek(FileHandle, 0, SEEK_CUR)
```

<a id="sym-1204282"></a>

## FFileHandleUnix::Seek

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 165 · function

```
bool FFileHandleUnix::Seek(int64 NewPosition)
```

AST · строки 165–185

```
167 Вызывает check(NewPosition >= 0)
170 Если (NewPosition < 0)
172   Возвращает false
175 Если (!FileOpenAsWrite)
177   Записывает в FileOffset значение NewPosition >= FileSize ? FileSize - 1 : NewPosition
178   Возвращает true
180 Иначе
182   Вызывает check(IsValid())
183   Возвращает lseek(FileHandle, NewPosition, SEEK_SET) != -1
```

<a id="sym-1204283"></a>

## FFileHandleUnix::SeekFromEnd

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 187 · function

```
bool FFileHandleUnix::SeekFromEnd(int64 NewPositionRelativeToEnd=0)
```

AST · строки 187–208

```
189 Вызывает check(NewPositionRelativeToEnd <= 0)
193 Если (NewPositionRelativeToEnd < (-FileSize))
195   Возвращает false
198 Если (!FileOpenAsWrite)
200   Записывает в FileOffset значение (NewPositionRelativeToEnd >= FileSize) ? 0 : (FileSize + NewPositionRelativeToEnd - 1)
201   Возвращает true
203 Иначе
205   Вызывает check(IsValid())
206   Возвращает lseek(FileHandle, NewPositionRelativeToEnd, SEEK_END) != -1
```

<a id="sym-1204284"></a>

## FFileHandleUnix::Read

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 210 · function

```
bool FFileHandleUnix::Read(uint8 * Destination,int64 BytesToRead)
```

AST · строки 210–245

```
212 Вызывает check(IsValid())
213 Если (!FileOpenAsWrite)
216   Объявляет — FFileHandleRegistryReadTracker TrackRead(GFileRegistry, *this, true);
217   Если (!TrackRead.IsValid() || FileOffset >= FileSize)
219     Возвращает false
222   Объявляет — FScopedDiskUtilizationTracker Tracker(BytesToRead, FileOffset);
225   Если (lseek(FileHandle, FileOffset, SEEK_SET) == -1)
227     Возвращает false
229   Объявляет — int64 BytesRead = ReadInternal(Destination, BytesToRead);
230   Обновляет FileOffset операцией += с BytesRead
231   Возвращает BytesRead == BytesToRead || FileOffset == FileSize
233 Иначе
235   Объявляет — int64 Pos = Tell();
236   Объявляет — FScopedDiskUtilizationTracker Tracker(BytesToRead, Pos);
237   Объявляет — int64 BytesRead = ReadInternal(Destination, BytesToRead);
238   Если (BytesRead != BytesToRead)
241     Возвращает BytesRead > 0 && (Pos + BytesRead) == Size()
243   Возвращает true
```

<a id="sym-1204285"></a>

## FFileHandleUnix::ReadAt

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 247 · function

```
bool FFileHandleUnix::ReadAt(uint8 * Destination,int64 BytesToRead,int64 Offset)
```

AST · строки 247–301

```
249 Если (BytesToRead < 0 || Offset < 0)
251   Возвращает false
254 Если (BytesToRead == 0)
256   Возвращает true
259 Объявляет — FFileHandleRegistryReadTracker TrackRead(GFileRegistry, *this, true);
260 Если (!FileOpenAsWrite && !TrackRead.IsValid())
262   Возвращает false
265 Тело цикла — do
267   Объявляет — size_t BytesToRead32 = static_cast<size_t>(FMath::Min<int64>(READWRITE_SIZE, BytesToRead));
268   Объявляет — ssize_t BytesRead = pread(FileHandle, Destination, BytesToRead32, Offset);
270   Если (BytesRead == -1 && errno == EFAULT)
273     Объявляет — void* TempDest = FMemory::Malloc(BytesToRead32);
274     Если (TempDest)
276       Записывает в BytesRead значение pread(FileHandle, TempDest, BytesToRead32, Offset)
277       Если (BytesRead > 0 && BytesRead <= BytesToRead32)
279         Вызывает FMemory::Memcpy(Destination, TempDest, BytesRead)
281       Вызывает FMemory::Free(TempDest)
285   Если (BytesRead == -1 && errno == EINTR)
287     Переходит к следующей итерации — continue;
289   Если (BytesRead <= 0)
291     Возвращает false
294   Обновляет Offset операцией += с BytesRead
295   Обновляет BytesToRead операцией -= с BytesRead
296   Обновляет Destination операцией += с BytesRead
265 Условие продолжения — (BytesToRead > 0)
300 Возвращает true
```

<a id="sym-1204286"></a>

## FFileHandleUnix::Write

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 303 · function

```
bool FFileHandleUnix::Write(const uint8 * Source,int64 BytesToWrite)
```

AST · строки 303–321

```
305 Вызывает check(IsValid())
306 Вызывает check(FileOpenAsWrite)
307 Цикл с условием — while (BytesToWrite)
309   Вызывает check(BytesToWrite >= 0)
310   Объявляет — int64 ThisSize = FMath::Min<int64>(READWRITE_SIZE, BytesToWrite);
311   Вызывает check(Source)
312   Объявляет — int64 WrittenSize = write(FileHandle, Source, ThisSize);
313   Если (WrittenSize == -1)
315     Возвращает false
317   Обновляет Source операцией += с WrittenSize
318   Обновляет BytesToWrite операцией -= с WrittenSize
320 Возвращает true
```

<a id="sym-1204287"></a>

## FFileHandleUnix::Flush

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 323 · function

```
bool FFileHandleUnix::Flush(const bool bFullFlush=false)
```

AST · строки 323–329

```
325 Вызывает check(IsValid())
326 Возвращает bFullFlush ? fsync(FileHandle) == 0 : fdatasync(FileHandle) == 0
```

<a id="sym-1204288"></a>

## FFileHandleUnix::Truncate

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 331 · function

```
bool FFileHandleUnix::Truncate(int64 NewSize)
```

AST · строки 331–338

```
333 Вызывает check(IsValid())
335 Объявляет — int Result = 0;
336 Тело цикла — do
336   Записывает в Result значение ftruncate(FileHandle, NewSize)
336 Условие продолжения — (Result < 0 && errno == EINTR)
337 Возвращает Result == 0
```

<a id="sym-1204289"></a>

## FFileHandleUnix::Size

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 340 · function

```
int64 FFileHandleUnix::Size()
```

AST · строки 340–352

```
342 Если (!FileOpenAsWrite)
344   Возвращает FileSize
346 Иначе
348   Объявляет — struct stat FileInfo;
349   Вызывает fstat(FileHandle, &FileInfo)
350   Возвращает FileInfo.st_size
```

<a id="sym-1204290"></a>

## FFileHandleUnix::ReadInternal

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 358 · function

```
int64 FFileHandleUnix::ReadInternal(uint8 * Destination,int64 BytesToRead)
```

AST · строки 358–409

```
360 Вызывает check(IsValid())
361 Объявляет — int64 BytesRead = 0;
363 Если (BytesToRead < 0)
365   Возвращает 0
368 Цикл с условием — while (BytesToRead)
370   Вызывает check(BytesToRead >= 0)
371   Объявляет — int64 ThisSize = FMath::Min<int64>(READWRITE_SIZE, BytesToRead);
372   Вызывает check(Destination)
373   Объявляет — int64 ThisRead = read(FileHandle, Destination, ThisSize);
375   Если (ThisRead == -1 && errno == EFAULT)
378     Объявляет — void* TempDest = FMemory::Malloc(ThisSize);
379     Если (TempDest)
381       Записывает в ThisRead значение read(FileHandle, TempDest, ThisSize)
382       Если (ThisRead > 0 && ThisRead <= ThisSize)
384         Вызывает FMemory::Memcpy(Destination, TempDest, ThisRead)
386       Вызывает FMemory::Free(TempDest)
390   Если (ThisRead == -1 && errno == EINTR)
392     Переходит к следующей итерации — continue;
395   Если (ThisRead == -1)
397     Возвращает BytesRead
400   Обновляет BytesRead операцией += с ThisRead
401   Если (ThisRead != ThisSize)
403     Возвращает BytesRead
405   Обновляет Destination операцией += с ThisSize
406   Обновляет BytesToRead операцией -= с ThisSize
408 Возвращает BytesRead
```

<a id="sym-1204291"></a>

## __anon357862c70311::FileEntry::IsInvalid

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 444 · function

```
bool __anon357862c70311::FileEntry::IsInvalid() const
```

AST · строки 444–448

```
446 Объявляет — double Current = FPlatformTime::Seconds();
447 Возвращает bInvalid && Current - CacheTime <= MaxInvalidCacheTime
```

<a id="sym-1204292"></a>

## __anon357862c70311::FileMapCache::Find

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 453 · prototype

```
const FileEntry * __anon357862c70311::FileMapCache::Find(const FString & Key)
```

Явное объявление · строки 453–453

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1204293"></a>

## __anon357862c70311::FileMapCache::AddEntry

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 454 · prototype

```
void __anon357862c70311::FileMapCache::AddEntry(const FString & Key,const FString & Elem)
```

Явное объявление · строки 454–454

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1204294"></a>

## __anon357862c70311::FileMapCache::Invalidate

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 455 · prototype

```
void __anon357862c70311::FileMapCache::Invalidate(const FString & Key)
```

Явное объявление · строки 455–455

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1204295"></a>

## __anon357862c70311::FileMapCache::Lock

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 456 · prototype

```
void __anon357862c70311::FileMapCache::Lock()
```

Явное объявление · строки 456–456

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1204296"></a>

## __anon357862c70311::FileMapCache::Unlock

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 457 · prototype

```
void __anon357862c70311::FileMapCache::Unlock()
```

Явное объявление · строки 457–457

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1204297"></a>

## __anon357862c70311::FileMapCacheDummy::Find

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 463 · function

```
const FileEntry * __anon357862c70311::FileMapCacheDummy::Find(const FString & Key)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 463–466

```
465 Возвращает nullptr
```

<a id="sym-1204298"></a>

## __anon357862c70311::FileMapCacheDummy::AddEntry

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 468 · function

```
void __anon357862c70311::FileMapCacheDummy::AddEntry(const FString & Key,const FString & Elem)
```

AST · строки 468–469

```
469 Пустое тело функции.
```

<a id="sym-1204299"></a>

## __anon357862c70311::FileMapCacheDummy::Invalidate

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 471 · function

```
void __anon357862c70311::FileMapCacheDummy::Invalidate(const FString & Key)
```

AST · строки 471–472

```
472 Пустое тело функции.
```

<a id="sym-1204300"></a>

## __anon357862c70311::FileMapCacheDummy::Lock

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 474 · function

```
void __anon357862c70311::FileMapCacheDummy::Lock()
```

AST · строки 474–475

```
475 Пустое тело функции.
```

<a id="sym-1204301"></a>

## __anon357862c70311::FileMapCacheDummy::Unlock

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 477 · function

```
void __anon357862c70311::FileMapCacheDummy::Unlock()
```

AST · строки 477–478

```
478 Пустое тело функции.
```

<a id="sym-1204302"></a>

## __anon357862c70311::FileMapCacheDefault::FileMapCacheDefault

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 484 · function

```
__anon357862c70311::FileMapCacheDefault::FileMapCacheDefault()
```

AST · строки 484–487

```
485 Инициализирует — : Cache(GMaxNumberFileMappingCache)
486 Пустое тело функции.
```

<a id="sym-1204303"></a>

## __anon357862c70311::FileMapCacheDefault::Find

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 489 · function

```
const FileEntry * __anon357862c70311::FileMapCacheDefault::Find(const FString & Key)
```

Возвращает результат Cache.FindAndTouch с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 489–492

```
491 Возвращает Cache.FindAndTouch(Key)
```

<a id="sym-1204304"></a>

## __anon357862c70311::FileMapCacheDefault::AddEntry

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 494 · function

```
void __anon357862c70311::FileMapCacheDefault::AddEntry(const FString & Key,const FString & Elem)
```

AST · строки 494–497

```
496 Вызывает Cache.Add(Key, {Elem, Elem.IsEmpty(), FPlatformTime::Seconds()})
```

<a id="sym-1204305"></a>

## __anon357862c70311::FileMapCacheDefault::Invalidate

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 499 · function

```
void __anon357862c70311::FileMapCacheDefault::Invalidate(const FString & Key)
```

Передаёт управление Cache.Remove с аргументами Key. Сам вызов записан как отдельная инструкция.

AST · строки 499–502

```
501 Вызывает Cache.Remove(Key)
```

<a id="sym-1204306"></a>

## __anon357862c70311::FileMapCacheDefault::Lock

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 504 · function

```
void __anon357862c70311::FileMapCacheDefault::Lock()
```

Передаёт управление Mutex.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 504–507

```
506 Вызывает Mutex.Lock()
```

<a id="sym-1204307"></a>

## __anon357862c70311::FileMapCacheDefault::Unlock

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 509 · function

```
void __anon357862c70311::FileMapCacheDefault::Unlock()
```

Передаёт управление Mutex.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 509–512

```
511 Вызывает Mutex.Unlock()
```

<a id="sym-1204308"></a>

## __anon357862c70311::GetFileMapCache

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 519 · function

```
FileMapCache & __anon357862c70311::GetFileMapCache()
```

Границы Ctags · строки 519–525

```
521 Объявляет — static FileMapCacheDefault DefaultCache;
522 Объявляет — static FileMapCacheDummy DummyCache;
524 Возвращает GMaxNumberFileMappingCache > 0 ? *static_cast<FileMapCache*>(&DefaultCache) : *static_cast<FileMapCache*>(&DummyCache)
```

<a id="sym-1204309"></a>

## FUnixFileMapper::FUnixFileMapper

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 541 · function

```
FUnixFileMapper::FUnixFileMapper()
```

AST · строки 541–543

```
542 Пустое тело функции.
```

<a id="sym-1204310"></a>

## FUnixFileMapper::GetPathComponent

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 545 · function

```
FString FUnixFileMapper::GetPathComponent(const FString & Filename,int NumPathComponent)
```

AST · строки 545–581

```
547 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FUnixFileMapper::GetPathComponent)
550 Объявляет — int StartPosition = (Filename[0] == TEXT('/')) ? 1 : 0;
552 Цикл — for (int ComponentIdx = 0; ComponentIdx < NumPathComponent; ++ComponentIdx)
554   Объявляет — int FoundAtIndex = Filename.Find(TEXT("/"), ESearchCase::CaseSensitive, ESearchDir::FromStart, StartPosition);
557   Если (FoundAtIndex == INDEX_NONE)
559     Вызывает checkf(false, TEXT("Asked to get %d-th path component, but filename '%s' doesn't have that many!"), NumPathComponent, *Filename)
561     Выходит из ближайшего цикла или switch — break;
564   Записывает в StartPosition значение FoundAtIndex + 1
568 Объявляет — int NextSlash = Filename.Find(TEXT("/"), ESearchCase::CaseSensitive, ESearchDir::FromStart, StartPosition);
570 Если (NextSlash == INDEX_NONE)
573   Возвращает Filename.RightChop(StartPosition)
575 Иначе
575   Если (NextSlash == StartPosition)
577     Возвращает TEXT("")
580 Возвращает Filename.Mid(StartPosition, NextSlash - StartPosition)
```

<a id="sym-1204311"></a>

## FUnixFileMapper::CountPathComponents

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 583 · function

```
int32 FUnixFileMapper::CountPathComponents(const FString & Filename)
```

AST · строки 583–602

```
585 Если (Filename.Len() == 0)
587   Возвращает 0
591 Объявляет — int NumComponents = (Filename[0] != TEXT('/')) ? 1 : 0;
592 Перебор — for (const auto & Char : Filename)
594   Если (Char == TEXT('/'))
596     Операция — ++NumComponents
601 Возвращает FMath::Max(NumComponents, 1)
```

<a id="sym-1204312"></a>

## FUnixFileMapper::MapFileRecursively

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 615 · function

```
bool FUnixFileMapper::MapFileRecursively(const FString & Filename,int PathComponentToLookFor,int MaxPathComponents,FString & ConstructedPath)
```

AST · строки 615–685

```
617 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FUnixFileMapper::MapFileRecursively)
620 Объявляет — FString BaseDir = ConstructedPath;
623 Объявляет — FString PathComponent = GetPathComponent(Filename, PathComponentToLookFor);
624 Объявляет — FString PathComponentLower = PathComponent.ToLower();
626 Объявляет — bool bFound = false;
629 Объявляет — DIR* DirHandle = opendir(TCHAR_TO_UTF8(*BaseDir));
630 Если (DirHandle)
632   Объявляет — struct dirent *Entry;
633   Цикл с условием — while ((Entry = readdir(DirHandle)) != nullptr)
635     Объявляет — FString DirEntry = UTF8_TO_TCHAR(Entry->d_name);
636     Если (DirEntry.ToLower() == PathComponentLower)
638       Если (PathComponentToLookFor < MaxPathComponents - 1)
641         Объявляет — bool bIsDirectory = Entry->d_type == DT_DIR;
642         Если (Entry->d_type == DT_UNKNOWN || Entry->d_type == DT_LNK)
644           Объявляет — struct stat StatInfo;
645           Если (stat(TCHAR_TO_UTF8(*(BaseDir / Entry->d_name)), &StatInfo) == 0)
647             Записывает в bIsDirectory значение S_ISDIR(StatInfo.st_mode)
651         Если (bIsDirectory)
654           Объявляет — FString NewConstructedPath = ConstructedPath;
655           Обновляет NewConstructedPath операцией /= с DirEntry
657           Записывает в bFound значение MapFileRecursively(Filename, PathComponentToLookFor + 1, MaxPathComponents, NewConstructedPath)
658           Если (bFound)
660             Записывает в ConstructedPath значение NewConstructedPath
661             Выходит из ближайшего цикла или switch — break;
665       Иначе
668         Объявляет — FString ConstructedFilename = ConstructedPath;
669         Обновляет ConstructedFilename операцией /= с DirEntry
671         Объявляет — struct stat StatInfo;
672         Записывает в bFound значение (stat(TCHAR_TO_UTF8(*ConstructedFilename), &StatInfo) == 0)
673         Если (bFound)
675           Записывает в ConstructedPath значение ConstructedFilename
676           Выходит из ближайшего цикла или switch — break;
681   Вызывает closedir(DirHandle)
684 Возвращает bFound
```

<a id="sym-1204313"></a>

## FUnixFileMapper::MapCaseInsensitiveFile

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 693 · function

```
bool FUnixFileMapper::MapCaseInsensitiveFile(const FString & PossiblyWrongFilename,FString & ExistingFilename)
```

AST · строки 693–778

```
695 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FUnixFileMapper::MapCaseInsensitiveFile)
701 Если (PossiblyWrongFilename.IsEmpty() || PossiblyWrongFilename[0] != TEXT('/'))
703   Возвращает false
706 Объявляет — bool bFound = false;
707 Записывает в ExistingFilename значение AutoRTFM::Open([this, &PossiblyWrongFilename, &bFound] { // Try the filename as given first. struct stat StatInfo; bFound = stat(TCHAR_TO_UTF8(*PossiblyWrongFilename), &StatInfo) == 0; if (bFound) { return PossiblyWrongFilename; } // Next, check in the cache. FileMapCache& Cache = GetFileMapCache(); UE::TScopeLock Lock(Cache); const FileEntry* Entry = Cache.Find(PossiblyWrongFilename); if (Entry != nullptr) { if (Entry->IsInvalid()) { bFound = false; return FString(); } else { bFound = true; return Entry->File; } } // We haven't seen this path before. Perform a case-insensitive search from /
			int MaxPathComponents = CountPathComponents(PossiblyWrongFilename);
			if (MaxPathComponents == 0)
			{
				// Non-empty paths should always have at least one component; we don't expect this to happen. return FString(); } FString FoundFilename("/"); // Start from the root. bFound = MapFileRecursively(PossiblyWrongFilename, 0, MaxPathComponents, FoundFilename); if (bFound) { Cache.AddEntry(PossiblyWrongFilename, FoundFilename); return FoundFilename; } else { // Cache a failed to find entry. We'll look again if the call in is greater then MaxInvalidCacheTime from this cache point. Cache.AddEntry(PossiblyWrongFilename, ""); return FString(); } })
760 Если (bFound && !PossiblyWrongFilename.Equals(ExistingFilename, ESearchCase::CaseSensitive) && !ExistingFilename.IsEmpty())
763   Если (GLog && FPlatformOutputDevices::GetLog() && GLog->IsRedirectingTo(FPlatformOutputDevices::GetLog()))
765     Вызывает UE_LOGF(LogUnixPlatformFile, Log, "FUnixFileMapper::MapCaseInsensitiveFile: Lookup:%ls Found:%ls\n", *PossiblyWrongFilename, *ExistingFilename)
767   Иначе
769     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FUnixFileMapper::MapCaseInsensitiveFile: Lookup:%s Found:%s\n"), *PossiblyWrongFilename, *ExistingFilename)
771   Вызывает TRACE_COUNTER_ADD(FUnixFileMapper_NecessaryFileRemapping, 1)
773 Иначе
775   Вызывает TRACE_COUNTER_ADD(FUnixFileMapper_UnnecessaryFileRemapping, 1)
777 Возвращает bFound
```

<a id="sym-1204314"></a>

## FUnixFileMapper::MapCaseInsensitiveFile::__anon357862c70402

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 708 · function

```
FUnixFileMapper::MapCaseInsensitiveFile::__anon357862c70402
```

Лямбда AST · строки 708–758

```
707 Захват лямбды — [this, &PossiblyWrongFilename, &bFound]
710 Объявляет — struct stat StatInfo;
711 Записывает в bFound значение stat(TCHAR_TO_UTF8(*PossiblyWrongFilename), &StatInfo) == 0
713 Если (bFound)
715   Возвращает PossiblyWrongFilename
719 Объявляет — FileMapCache& Cache = GetFileMapCache();
720 Объявляет — UE::TScopeLock Lock(Cache);
721 Объявляет — const FileEntry* Entry = Cache.Find(PossiblyWrongFilename);
723 Если (Entry != nullptr)
725   Если (Entry->IsInvalid())
727     Записывает в bFound значение false
728     Возвращает FString()
730   Иначе
732     Записывает в bFound значение true
733     Возвращает Entry->File
738 Объявляет — int MaxPathComponents = CountPathComponents(PossiblyWrongFilename);
739 Если (MaxPathComponents == 0)
742   Возвращает FString()
745 Объявляет — FString FoundFilename("/");
746 Записывает в bFound значение MapFileRecursively(PossiblyWrongFilename, 0, MaxPathComponents, FoundFilename)
747 Если (bFound)
749   Вызывает Cache.AddEntry(PossiblyWrongFilename, FoundFilename)
750   Возвращает FoundFilename
752 Иначе
755   Вызывает Cache.AddEntry(PossiblyWrongFilename, "")
756   Возвращает FString()
```

<a id="sym-1204315"></a>

## FUnixFileMapper::OpenCaseInsensitiveRead

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 786 · function

```
int32 FUnixFileMapper::OpenCaseInsensitiveRead(const FString & Filename,FString & MappedToFilename)
```

AST · строки 786–849

```
790 Если (Filename.IsEmpty() || Filename[0] != TEXT('/'))
792   Возвращает -1
796 Объявляет — int32 Handle = open(TCHAR_TO_UTF8(*Filename), O_RDONLY | O_CLOEXEC);
797 Объявляет — const int ErrNo = errno;
798 Если (Handle != -1)
800   Записывает в MappedToFilename значение Filename
802 Иначе
805   Если (ENOENT != ErrNo)
807     Вызывает UE_LOGF(LogUnixPlatformFile, Warning, "open('%ls', O_RDONLY | O_CLOEXEC) failed: errno=%d (%ls)", *Filename, ErrNo, UTF8_TO_TCHAR(strerror(ErrNo)))
809   Иначе
811     Ветка препроцессора — #if (UE_GAME || UE_SERVER)
813       Объявляет — static bool bReadingFromPakFiles = FPlatformFileManager::Get().FindPlatformFile(TEXT("PakFile")) != nullptr;
814       Если (LIKELY(bReadingFromPakFiles))
816         Возвращает -1
819     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FUnixFileMapper::OpenCaseInsensitiveRead)
822     Вызывает checkf(Filename[0] == TEXT('/'), TEXT("Filename '%s' given to OpenCaseInsensitiveRead is not absolute!"), *Filename)
824     Объявляет — int MaxPathComponents = CountPathComponents(Filename);
825     Если (MaxPathComponents > 0)
827       Объявляет — FString FoundFilename("/");
828       Если (MapFileRecursively(Filename, 0, MaxPathComponents, FoundFilename))
830         Записывает в Handle значение open(TCHAR_TO_UTF8(*FoundFilename), O_RDONLY | O_CLOEXEC)
831         Если (Handle != -1)
833           Записывает в MappedToFilename значение FoundFilename
834           Если (!Filename.Equals(MappedToFilename, ESearchCase::CaseSensitive))
836             Вызывает UE_LOGF(LogUnixPlatformFile, Log, "FUnixFileMapper::OpenCaseInsensitiveRead: '%ls' to '%ls'", *Filename, *MappedToFilename)
837             Вызывает TRACE_COUNTER_ADD(FUnixFileMapper_NecessaryFileRemapping, 1)
841       Иначе
843         Вызывает TRACE_COUNTER_ADD(FUnixFileMapper_UnnecessaryFileRemapping, 1)
848 Возвращает Handle
```

<a id="sym-1204316"></a>

## FUnixMappedFileRegion::FUnixMappedFileRegion

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 860 · function

```
FUnixMappedFileRegion::FUnixMappedFileRegion(const uint8 * InMappedPtr,const uint8 * InAlignedPtr,size_t InMappedSize,uint64 InAlignedSize,const FString & InDebugFilename,size_t InDebugOffsetIntoFile,FUnixMappedFileHandle * InParent)
```

AST · строки 860–866

```
861 Инициализирует — : IMappedFileRegion(InMappedPtr, InMappedSize, InDebugFilename, InDebugOffsetIntoFile) , Parent(InParent) , AlignedPtr(InAlignedPtr) , AlignedSize(InAlignedSize)
865 Пустое тело функции.
```

<a id="sym-1204317"></a>

## FUnixMappedFileRegion::~FUnixMappedFileRegion

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 868 · prototype

```
FUnixMappedFileRegion::~FUnixMappedFileRegion()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204322)

<a id="sym-1204318"></a>

## FUnixMappedFileHandle::FUnixMappedFileHandle

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 876 · function

```
FUnixMappedFileHandle::FUnixMappedFileHandle(int InFileHandle,int64 FileSize,const FString & InFilename)
```

AST · строки 876–883

```
877 Инициализирует — : IMappedFileHandle(FileSize) , MappedPtr(nullptr) , Filename(InFilename) , NumOutstandingRegions(0) , FileHandle(InFileHandle)
882 Пустое тело функции.
```

<a id="sym-1204319"></a>

## FUnixMappedFileHandle::~FUnixMappedFileHandle

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 885 · function

```
FUnixMappedFileHandle::~FUnixMappedFileHandle()
```

AST с фрагментами · строки 885–899

```
888 Вызывает UE_CLOG( NumOutstandingRegions.load(std::memory_order_relaxed), LogHAL, #if UE_BUILD_SHIPPING Error, #else Fatal, #endif TEXT("Cleaning mapped file with alive mapped regions: %s"), *Filename)
898 Вызывает close(FileHandle)
```

<a id="sym-1204320"></a>

## FUnixMappedFileHandle::MapRegion

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 901 · function

```
IMappedFileRegion * FUnixMappedFileHandle::MapRegion(int64 Offset=0,int64 BytesToMap=MAX_int64,FFileMappingFlags Flags=EMappedFileFlags::ENone)
```

AST · строки 901–937

```
903 Вызывает LLM_PLATFORM_SCOPE(ELLMTag::PlatformMMIO)
904 Вызывает check(Offset < GetFileSize())
905 Записывает в BytesToMap значение FMath::Min<int64>(BytesToMap, GetFileSize() - Offset)
906 Вызывает check(BytesToMap > 0)
908 Объявляет — const int64 AlignedOffset = AlignDown(Offset, FileMappingAlignment);
910 Объявляет — const int64 AlignedSize = Align(BytesToMap + Offset - AlignedOffset, FileMappingAlignment);
912 Объявляет — int Protection = PROT_READ;
913 Объявляет — int InternalFlags = (EnumHasAnyFlags(Flags.Flags, EMappedFileFlags::EPreloadHint)) ? MAP_POPULATE : 0;
914 Если (EnumHasAnyFlags(Flags.Flags, EMappedFileFlags::EFileWritable))
916   Обновляет Protection операцией |= с PROT_WRITE
917   Обновляет InternalFlags операцией |= с MAP_SHARED
919 Иначе
921   Обновляет InternalFlags операцией |= с MAP_PRIVATE
924 Объявляет — const uint8* AlignedMapPtr = static_cast<const uint8*>(mmap(nullptr, AlignedSize, Protection, InternalFlags, FileHandle, AlignedOffset));
925 Если (AlignedMapPtr == MAP_FAILED || AlignedMapPtr == nullptr)
927   Вызывает UE_LOGF(LogUnixPlatformFile, Warning, "Failed to map memory %ls, error is %d", *Filename, errno)
928   Возвращает nullptr
930 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Platform, AlignedMapPtr, AlignedSize))
933 Объявляет — const uint8* MapPtr = AlignedMapPtr + Offset - AlignedOffset;
934 Объявляет — FUnixMappedFileRegion* Result = new FUnixMappedFileRegion(MapPtr, AlignedMapPtr, BytesToMap, AlignedSize, Filename, Offset, this);
935 Вызывает NumOutstandingRegions.fetch_add(1, std::memory_order_relaxed)
936 Возвращает Result
```

<a id="sym-1204321"></a>

## FUnixMappedFileHandle::UnMap

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 939 · function

```
void FUnixMappedFileHandle::UnMap(const FUnixMappedFileRegion * Region)
```

AST · строки 939–948

```
941 Вызывает LLM_PLATFORM_SCOPE(ELLMTag::PlatformMMIO)
942 Объявляет — int32 OldNumOutstandingRegions = NumOutstandingRegions.fetch_sub(1, std::memory_order_relaxed);
943 Вызывает check(OldNumOutstandingRegions > 0)
945 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Platform, Region->AlignedPtr))
946 Объявляет — const int Res = munmap(const_cast<uint8*>(Region->AlignedPtr), Region->AlignedSize);
947 Вызывает checkf(Res == 0, TEXT("Failed to unmap, error is %d, errno is %d [params: %llx, %lld]"), Res, errno, MappedPtr, GetFileSize())
```

<a id="sym-1204322"></a>

## FUnixMappedFileRegion::~FUnixMappedFileRegion

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 957 · function

```
FUnixMappedFileRegion::~FUnixMappedFileRegion()
```

Передаёт управление Parent->UnMap с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 957–960

```
959 Вызывает Parent->UnMap(this)
```

<a id="sym-1204323"></a>

## FUnixPlatformFile::NormalizeFilename

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 965 · function

```
FString FUnixPlatformFile::NormalizeFilename(const TCHAR * Filename,bool bIsForWriting)
```

AST · строки 965–977

```
967 Объявляет — FString Result(Filename);
970 Если (!FPaths::IsRelative(Result))
972   Возвращает Result
975 Вызывает FPaths::NormalizeFilename(Result)
976 Возвращает FPaths::ConvertRelativePathToFull(Result)
```

<a id="sym-1204324"></a>

## FUnixPlatformFile::NormalizeDirectory

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 979 · function

```
FString FUnixPlatformFile::NormalizeDirectory(const TCHAR * Directory,bool bIsForWriting)
```

Возвращает результат NormalizeFilename с аргументами Directory, bIsForWriting. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 979–983

```
982 Возвращает NormalizeFilename(Directory, bIsForWriting)
```

<a id="sym-1204325"></a>

## FUnixPlatformFile::FileExists

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 985 · function

```
bool FUnixPlatformFile::FileExists(const TCHAR * Filename)
```

AST · строки 985–1005

```
987 Объявляет — FString CaseSensitiveFilename;
988 Объявляет — FString NormalizedFilename = NormalizeFilename(Filename, false);
989 Ветка препроцессора — #if !UNIX_PLATFORM_FILE_SPEEDUP_FILE_OPERATIONS
990   Если (!GCaseInsensMapper.MapCaseInsensitiveFile(NormalizedFilename, CaseSensitiveFilename))
993     Возвращает false
995   Ветка препроцессора — #else
996     Записывает в CaseSensitiveFilename значение NormalizedFilename
999 Объявляет — struct stat FileInfo;
1000 Если (stat(TCHAR_TO_UTF8(*CaseSensitiveFilename), &FileInfo) != -1)
1002   Возвращает S_ISREG(FileInfo.st_mode)
1004 Возвращает false
```

<a id="sym-1204326"></a>

## FUnixPlatformFile::FileSize

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 1007 · function

```
int64 FUnixPlatformFile::FileSize(const TCHAR * Filename)
```

AST · строки 1007–1032

```
1009 Объявляет — FString CaseSensitiveFilename;
1010 Объявляет — FString NormalizedFilename = NormalizeFilename(Filename, false);
1011 Ветка препроцессора — #if !UNIX_PLATFORM_FILE_SPEEDUP_FILE_OPERATIONS
1012   Если (!GCaseInsensMapper.MapCaseInsensitiveFile(NormalizedFilename, CaseSensitiveFilename))
1015     Возвращает -1
1017   Ветка препроцессора — #else
1018     Записывает в CaseSensitiveFilename значение NormalizedFilename
1021 Объявляет — struct stat FileInfo;
1022 Записывает в FileInfo.st_size значение -1
1023 Если (stat(TCHAR_TO_UTF8(*CaseSensitiveFilename), &FileInfo) != -1)
1026   Если (S_ISDIR(FileInfo.st_mode))
1028     Записывает в FileInfo.st_size значение -1
1031 Возвращает FileInfo.st_size
```

<a id="sym-1204327"></a>

## FUnixPlatformFile::DeleteFile

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 1034 · function

```
bool FUnixPlatformFile::DeleteFile(const TCHAR * Filename)
```

AST · строки 1034–1056

```
1036 Объявляет — FString CaseSensitiveFilename;
1037 Объявляет — FString IntendedFilename(NormalizeFilename(Filename, true));
1038 Если (!GCaseInsensMapper.MapCaseInsensitiveFile(IntendedFilename, CaseSensitiveFilename))
1041   Возвращает false
1045 Объявляет — FileMapCache& Cache = GetFileMapCache();
1046 Объявляет — UE::TScopeLock Lock(Cache);
1047 Вызывает Cache.Invalidate(IntendedFilename)
1051 Если (IntendedFilename != CaseSensitiveFilename)
1053   Вызывает UE_LOG_UNIX_FILE(Warning, TEXT("Could not find file '%s', deleting file '%s' instead (for consistency with the rest of file ops)"), *IntendedFilename, *CaseSensitiveFilename)
1055 Возвращает unlink(TCHAR_TO_UTF8(*CaseSensitiveFilename)) == 0
```

<a id="sym-1204328"></a>

## FUnixPlatformFile::IsReadOnly

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 1058 · function

```
bool FUnixPlatformFile::IsReadOnly(const TCHAR * Filename)
```

AST · строки 1058–1074

```
1060 Объявляет — FString CaseSensitiveFilename;
1061 Если (!GCaseInsensMapper.MapCaseInsensitiveFile(NormalizeFilename(Filename, true), CaseSensitiveFilename))
1064   Возвращает false
1069 Если (access(TCHAR_TO_UTF8(*CaseSensitiveFilename), W_OK) == -1)
1071   Возвращает errno == EACCES
1073 Возвращает false
```

<a id="sym-1204329"></a>

## FUnixPlatformFile::MoveFile

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 1076 · function

```
bool FUnixPlatformFile::MoveFile(const TCHAR * To,const TCHAR * From)
```

AST · строки 1076–1103

```
1078 Объявляет — FString CaseSensitiveFilename;
1079 Объявляет — FString IntendedFilename = NormalizeFilename(From, true);
1080 Если (!GCaseInsensMapper.MapCaseInsensitiveFile(IntendedFilename, CaseSensitiveFilename))
1083   Возвращает false
1087 Объявляет — FileMapCache& Cache = GetFileMapCache();
1088 Объявляет — UE::TScopeLock Lock(Cache);
1089 Вызывает Cache.Invalidate(IntendedFilename)
1092 Объявляет — int32 Result = rename(TCHAR_TO_UTF8(*CaseSensitiveFilename), TCHAR_TO_UTF8(*NormalizeFilename(To, true)));
1093 Если (Result == -1 && errno == EXDEV)
1096   Если (CopyFile(To, *CaseSensitiveFilename))
1098     Вызывает DeleteFile(*CaseSensitiveFilename)
1099     Записывает в Result значение 0
1102 Возвращает Result != -1
```

<a id="sym-1204330"></a>

## FUnixPlatformFile::SetReadOnly

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 1105 · function

```
bool FUnixPlatformFile::SetReadOnly(const TCHAR * Filename,bool bNewReadOnlyValue)
```

AST · строки 1105–1128

```
1107 Объявляет — FString CaseSensitiveFilename;
1108 Если (!GCaseInsensMapper.MapCaseInsensitiveFile(NormalizeFilename(Filename, true), CaseSensitiveFilename))
1111   Возвращает false
1114 Объявляет — struct stat FileInfo;
1115 Если (stat(TCHAR_TO_UTF8(*CaseSensitiveFilename), &FileInfo) != -1)
1117   Если (bNewReadOnlyValue)
1119     Обновляет FileInfo.st_mode операцией &= с ~S_IWUSR
1121   Иначе
1123     Обновляет FileInfo.st_mode операцией |= с S_IWUSR
1125   Возвращает chmod(TCHAR_TO_UTF8(*CaseSensitiveFilename), FileInfo.st_mode) == 0
1127 Возвращает false
```

<a id="sym-1204331"></a>

## FUnixPlatformFile::GetTimeStamp

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 1130 · function

```
FDateTime FUnixPlatformFile::GetTimeStamp(const TCHAR * Filename)
```

AST · строки 1130–1157

```
1132 Объявляет — FString CaseSensitiveFilename;
1133 Если (!GCaseInsensMapper.MapCaseInsensitiveFile(NormalizeFilename(Filename, false), CaseSensitiveFilename))
1136   Возвращает FDateTime::MinValue()
1140 Объявляет — struct stat FileInfo;
1141 Если (stat(TCHAR_TO_UTF8(*CaseSensitiveFilename), &FileInfo) == -1)
1143   Если (errno == EOVERFLOW)
1146     Возвращает FDateTime::Now()
1148   Иначе
1150     Возвращает FDateTime::MinValue()
1155 Объявляет — FTimespan TimeSinceEpoch(0, 0, FileInfo.st_mtime);
1156 Возвращает UnixEpoch + TimeSinceEpoch
```

<a id="sym-1204332"></a>

## FUnixPlatformFile::SetTimeStamp

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 1159 · function

```
void FUnixPlatformFile::SetTimeStamp(const TCHAR * Filename,const FDateTime DateTime)
```

AST · строки 1159–1180

```
1161 Объявляет — FString CaseSensitiveFilename;
1162 Если (!GCaseInsensMapper.MapCaseInsensitiveFile(NormalizeFilename(Filename, true), CaseSensitiveFilename))
1165   Завершает вызов без значения
1169 Объявляет — struct stat FileInfo;
1170 Если (stat(TCHAR_TO_UTF8(*CaseSensitiveFilename), &FileInfo) == -1)
1172   Завершает вызов без значения
1176 Объявляет — struct utimbuf Times;
1177 Записывает в Times.actime значение FileInfo.st_atime
1178 Записывает в Times.modtime значение static_cast<__time_t>((DateTime - UnixEpoch).GetTotalSeconds())
1179 Вызывает utime(TCHAR_TO_UTF8(*CaseSensitiveFilename), &Times)
```

<a id="sym-1204333"></a>

## FUnixPlatformFile::GetAccessTimeStamp

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 1182 · function

```
FDateTime FUnixPlatformFile::GetAccessTimeStamp(const TCHAR * Filename)
```

AST · строки 1182–1201

```
1184 Объявляет — FString CaseSensitiveFilename;
1185 Если (!GCaseInsensMapper.MapCaseInsensitiveFile(NormalizeFilename(Filename, true), CaseSensitiveFilename))
1188   Возвращает FDateTime::MinValue()
1192 Объявляет — struct stat FileInfo;
1193 Если (stat(TCHAR_TO_UTF8(*CaseSensitiveFilename), &FileInfo) == -1)
1195   Возвращает FDateTime::MinValue()
1199 Объявляет — FTimespan TimeSinceEpoch(0, 0, FileInfo.st_atime);
1200 Возвращает UnixEpoch + TimeSinceEpoch
```

<a id="sym-1204334"></a>

## FUnixPlatformFile::GetFilenameOnDisk

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 1203 · function

```
FString FUnixPlatformFile::GetFilenameOnDisk(const TCHAR * Filename)
```

AST · строки 1203–1215

```
1205 Возвращает Filename
```

<a id="sym-1204335"></a>

## FUnixPlatformFile::IsSymlink

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 1217 · function

```
ESymlinkResult FUnixPlatformFile::IsSymlink(const TCHAR * Filename)
```

AST · строки 1217–1237

```
1219 Объявляет — FString CaseSensitiveFilename;
1220 Объявляет — FString NormalizedFilename = NormalizeFilename(Filename, false);
1221 Ветка препроцессора — #if !UNIX_PLATFORM_FILE_SPEEDUP_FILE_OPERATIONS
1222   Если (!GCaseInsensMapper.MapCaseInsensitiveFile(NormalizedFilename, CaseSensitiveFilename))
1225     Возвращает ESymlinkResult::NonSymlink
1227   Ветка препроцессора — #else
1228     Записывает в CaseSensitiveFilename значение NormalizedFilename
1231 Объявляет — struct stat FileInfo;
1232 Если (stat(TCHAR_TO_UTF8(*CaseSensitiveFilename), &FileInfo) != -1 && S_ISLNK(FileInfo.st_mode))
1234   Возвращает ESymlinkResult::Symlink
1236 Возвращает ESymlinkResult::NonSymlink
```

<a id="sym-1204336"></a>

## FUnixPlatformFile::OpenRead

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 1239 · function

```
IFileHandle * FUnixPlatformFile::OpenRead(const TCHAR * Filename,bool bAllowWrite)
```

AST · строки 1239–1243

```
1242 Возвращает GFileRegistry.InitialOpenFile(*NormalizeFilename(Filename, false))
```

<a id="sym-1204337"></a>

## FUnixPlatformFile::OpenWrite

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 1245 · function

```
IFileHandle * FUnixPlatformFile::OpenWrite(const TCHAR * Filename,bool bAppend,bool bAllowRead)
```

AST · строки 1245–1317

```
1247 Объявляет — int Flags = O_CREAT | O_CLOEXEC;
1249 Если (bAllowRead)
1251   Обновляет Flags операцией |= с O_RDWR
1253 Иначе
1255   Обновляет Flags операцией |= с O_WRONLY
1260 Объявляет — FileMapCache& Cache = GetFileMapCache();
1261 Объявляет — UE::TScopeLock Lock(Cache);
1262 Вызывает Cache.Invalidate(FString(Filename))
1266 Если (!CreateDirectoriesFromPath(Filename))
1268   Возвращает NULL
1272 Объявляет — int32 Handle = open(TCHAR_TO_UTF8(*NormalizeFilename(Filename, true)), Flags, S_IRUSR | S_IWUSR | S_IRGRP | S_IWGRP | S_IROTH);
1273 Если (Handle != -1)
1277   Объявляет — extern bool GAllowExclusiveLockOnWrite;
1281   Если (GAllowExclusiveLockOnWrite && (flock(Handle, LOCK_EX | LOCK_NB) == -1))
1284     Если (EAGAIN == errno || EWOULDBLOCK == errno)
1286       Вызывает close(Handle)
1287       Возвращает nullptr
1293   Если (!bAppend)
1295     Если (ftruncate(Handle, 0) != 0)
1297       Объявляет — int ErrNo = errno;
1298       Вызывает UE_LOG_UNIX_FILE(Warning, TEXT( "ftruncate() failed for '%s': errno=%d (%s)" ), Filename, ErrNo, UTF8_TO_TCHAR(strerror(ErrNo)))
1300       Вызывает close(Handle)
1301       Возвращает nullptr
1305   Объявляет — FFileHandleUnix* FileHandleUnix = new FFileHandleUnix(Handle, *NormalizeDirectory(Filename, true), true);
1307   Если (bAppend)
1309     Вызывает FileHandleUnix->SeekFromEnd(0)
1311   Возвращает FileHandleUnix
1314 Объявляет — const int ErrNo = errno;
1315 Вызывает UE_LOG_UNIX_FILE(Warning, TEXT( "open('%s', Flags=0x%08X) failed: errno=%d (%s)" ), *NormalizeFilename(Filename, true), Flags, ErrNo, UTF8_TO_TCHAR(strerror(ErrNo)))
1316 Возвращает nullptr
```

<a id="sym-1204338"></a>

## FUnixPlatformFile::OpenMappedEx

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 1319 · function

```
FOpenMappedResult FUnixPlatformFile::OpenMappedEx(const TCHAR * Filename,EOpenReadFlags OpenOptions,int64 MaximumSize)
```

AST · строки 1319–1329

```
1321 Объявляет — EOpenMappedFlags ActualOpenOptions = EOpenMappedFlags::None;
1322 Если (EnumHasAnyFlags(OpenOptions, EOpenReadFlags::AllowWrite))
1324   Обновляет ActualOpenOptions операцией |= с EOpenMappedFlags::OpenForWrite
1325   Обновляет ActualOpenOptions операцией |= с EOpenMappedFlags::OpenExisting
1328 Возвращает OpenMappedEx2(Filename, ActualOpenOptions, MaximumSize)
```

<a id="sym-1204339"></a>

## FUnixPlatformFile::OpenMappedEx2

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 1331 · function

```
FOpenMappedResult FUnixPlatformFile::OpenMappedEx2(const TCHAR * Filename,EOpenMappedFlags OpenOptions,int64 MaximumSize)
```

AST · строки 1331–1429

```
1333 Объявляет — const FString NormalizedFilename = NormalizeFilename(Filename, false);
1335 Объявляет — int Flags = O_RDONLY | O_CLOEXEC;
1336 Если (EnumHasAnyFlags(OpenOptions, EOpenMappedFlags::OpenForWrite))
1338   Записывает в Flags значение O_RDWR | O_CLOEXEC
1339   Если (!EnumHasAnyFlags(OpenOptions, EOpenMappedFlags::OpenExisting))
1341     Обновляет Flags операцией |= с O_CREAT
1342     Обновляет Flags операцией |= с O_TRUNC
1346 Объявляет — int32 Handle = -1;
1347 Если (EnumHasAnyFlags(OpenOptions, EOpenMappedFlags::OpenForWrite))
1349   Записывает в Handle значение open(TCHAR_TO_UTF8(*NormalizedFilename), Flags, S_IRUSR | S_IWUSR | S_IRGRP | S_IWGRP | S_IROTH)
1351 Иначе
1353   Записывает в Handle значение open(TCHAR_TO_UTF8(*NormalizedFilename), Flags)
1356 Если (Handle == -1)
1358   Объявляет — const int ErrNo = errno;
1359   Объявляет — FString ErrorStr = FString::Printf(TEXT("open('%s', Flags=0x%08X) failed: errno=%d (%s)"), *NormalizedFilename, Flags, ErrNo, UTF8_TO_TCHAR(strerror(ErrNo)));
1360   Вызывает UE_LOG_UNIX_FILE(Warning, TEXT("%s"), *ErrorStr)
1362   Возвращает MakeError(MoveTemp(ErrorStr))
1365 Объявляет — struct stat FileInfo;
1366 Записывает в FileInfo.st_size значение -1
1367 Объявляет — const int StatResult = fstat(Handle, &FileInfo);
1368 Если (StatResult == -1)
1370   Объявляет — const int ErrNo = errno;
1371   Объявляет — FString ErrorStr = FString::Printf(TEXT("stat('%s', Flags=0x%08X) failed: errno=%d (%s)"), *NormalizedFilename, Flags, ErrNo, UTF8_TO_TCHAR(strerror(ErrNo)));
1372   Вызывает UE_LOG_UNIX_FILE(Warning, TEXT("%s"), *ErrorStr)
1374   Вызывает close(Handle)
1375   Возвращает MakeError(MoveTemp(ErrorStr))
1378 Если (EnumHasAnyFlags(OpenOptions, EOpenMappedFlags::OpenForWrite))
1380   Если (MaximumSize < 1)
1382     Если (EnumHasAnyFlags(OpenOptions, EOpenMappedFlags::OpenExisting))
1384       Если (FileInfo.st_size < 1)
1386         Вызывает close(Handle)
1387         Возвращает MakeError(TEXT("File size is 0"))
1390       Записывает в MaximumSize значение FileInfo.st_size
1392     Иначе
1394       Вызывает close(Handle)
1395       Возвращает MakeError(TEXT("No maximum size provided."))
1398   Иначе
1398     Если (MaximumSize > FileInfo.st_size)
1400       Объявляет — int TruncResult = 0;
1401       Тело цикла — do
1401         Записывает в TruncResult значение ftruncate(Handle, MaximumSize)
1401       Условие продолжения — (TruncResult < 0 && errno == EINTR)
1403       Если (TruncResult == -1)
1405         Объявляет — int ErrNo = errno;
1406         Объявляет — FString ErrorStr = FString::Printf(TEXT("ftruncate() failed for '%s': errno=%d (%s)"), *NormalizedFilename, ErrNo, UTF8_TO_TCHAR(strerror(ErrNo)));
1407         Вызывает UE_LOG_UNIX_FILE(Warning, TEXT("%s"), *ErrorStr)
1409         Вызывает close(Handle)
1410         Возвращает MakeError(MoveTemp(ErrorStr))
1414 Иначе
1416   Если (FileInfo.st_size < 1)
1418     Вызывает close(Handle)
1419     Возвращает MakeError(TEXT("File size is 0"))
1422   Если (MaximumSize < 1 || MaximumSize > FileInfo.st_size)
1424     Записывает в MaximumSize значение FileInfo.st_size
1428 Возвращает MakeValue(new FUnixMappedFileHandle(Handle, MaximumSize, NormalizedFilename))
```

<a id="sym-1204340"></a>

## FUnixPlatformFile::DirectoryExists

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 1431 · function

```
bool FUnixPlatformFile::DirectoryExists(const TCHAR * Directory)
```

AST · строки 1431–1451

```
1433 Объявляет — FString CaseSensitiveFilename;
1434 Объявляет — FString NormalizedFilename = NormalizeFilename(Directory, false);
1435 Ветка препроцессора — #if !UNIX_PLATFORM_FILE_SPEEDUP_FILE_OPERATIONS
1436   Если (!GCaseInsensMapper.MapCaseInsensitiveFile(NormalizedFilename, CaseSensitiveFilename))
1439     Возвращает false
1441   Ветка препроцессора — #else
1442     Записывает в CaseSensitiveFilename значение NormalizedFilename
1445 Объявляет — struct stat FileInfo;
1446 Если (stat(TCHAR_TO_UTF8(*CaseSensitiveFilename), &FileInfo) != -1)
1448   Возвращает S_ISDIR(FileInfo.st_mode)
1450 Возвращает false
```

<a id="sym-1204341"></a>

## FUnixPlatformFile::CreateDirectory

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 1453 · function

```
bool FUnixPlatformFile::CreateDirectory(const TCHAR * Directory)
```

AST · строки 1453–1462

```
1455 Объявляет — FString NormalizedPath = NormalizeFilename(Directory, true);
1456 Если (!CreateDirectoriesFromPath(*NormalizedPath))
1458   Возвращает false
1461 Возвращает mkdir(TCHAR_TO_UTF8(*NormalizedPath), 0775) == 0 || (errno == EEXIST)
```

<a id="sym-1204342"></a>

## FUnixPlatformFile::DeleteDirectory

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 1464 · function

```
bool FUnixPlatformFile::DeleteDirectory(const TCHAR * Directory)
```

AST · строки 1464–1490

```
1466 Объявляет — FString CaseSensitiveFilename;
1467 Объявляет — FString IntendedFilename(NormalizeFilename(Directory,true));
1468 Ветка препроцессора — #if !UNIX_PLATFORM_FILE_SPEEDUP_FILE_OPERATIONS
1469   Если (!GCaseInsensMapper.MapCaseInsensitiveFile(IntendedFilename, CaseSensitiveFilename))
1472     Возвращает false
1474   Ветка препроцессора — #else
1475     Записывает в CaseSensitiveFilename значение IntendedFilename
1479 Объявляет — FileMapCache& Cache = GetFileMapCache();
1480 Объявляет — UE::TScopeLock Lock(Cache);
1481 Вызывает GetFileMapCache().Invalidate(IntendedFilename)
1485 Если (IntendedFilename != CaseSensitiveFilename)
1487   Вызывает UE_LOGF(LogUnixPlatformFile, Warning, "Could not find directory '%ls', deleting '%ls' instead (for consistency with the rest of file ops)", *IntendedFilename, *CaseSensitiveFilename)
1489 Возвращает rmdir(TCHAR_TO_UTF8(*CaseSensitiveFilename)) == 0
```

<a id="sym-1204343"></a>

## FUnixPlatformFile::GetStatData

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 1492 · function

```
FFileStatData FUnixPlatformFile::GetStatData(const TCHAR * FilenameOrDirectory)
```

AST · строки 1492–1508

```
1494 Объявляет — FString CaseSensitiveFilename;
1495 Если (!GCaseInsensMapper.MapCaseInsensitiveFile(NormalizeFilename(FilenameOrDirectory, false), CaseSensitiveFilename))
1498   Возвращает FFileStatData()
1501 Объявляет — struct stat FileInfo;
1502 Если (stat(TCHAR_TO_UTF8(*CaseSensitiveFilename), &FileInfo) == -1)
1504   Возвращает FFileStatData()
1507 Возвращает UnixStatToUEFileData(FileInfo)
```

<a id="sym-1204344"></a>

## FUnixPlatformFile::IterateDirectory

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 1510 · function

```
bool FUnixPlatformFile::IterateDirectory(const TCHAR * Directory,FDirectoryVisitor & Visitor)
```

AST · строки 1510–1542

```
1512 Объявляет — const FString DirectoryStr = Directory;
1513 Объявляет — const FString NormalizedDirectoryStr = NormalizeFilename(Directory, false);
1515 Возвращает IterateDirectoryCommon(Directory, [&](struct dirent* InEntry) -> bool { const FString UnicodeEntryName = UTF8_TO_TCHAR(InEntry->d_name); bool bIsDirectory = false; if (InEntry->d_type != DT_UNKNOWN && InEntry->d_type != DT_LNK) { bIsDirectory = InEntry->d_type == DT_DIR; } else { // either filesystem does not support d_type (e.g. a network one or non-native) or we're dealing with a symbolic link, fallback to stat
			struct stat FileInfo;
			const FString AbsoluteUnicodeName = NormalizedDirectoryStr / UnicodeEntryName;
			if (stat(TCHAR_TO_UTF8(*AbsoluteUnicodeName), &FileInfo) != -1)
			{
				bIsDirectory = ((FileInfo.st_mode & S_IFMT) == S_IFDIR);
			}
			else
			{
				int ErrNo = errno;
				UE_LOGF(LogUnixPlatformFile, Warning, "Cannot determine whether '%ls' is a directory - d_type not supported and stat() failed with errno=%d (%ls)", *AbsoluteUnicodeName, ErrNo, UTF8_TO_TCHAR(strerror(ErrNo))); } } return Visitor.CallShouldVisitAndVisit(*(DirectoryStr / UnicodeEntryName), bIsDirectory); })
```

<a id="sym-1204345"></a>

## FUnixPlatformFile::IterateDirectory::__anon357862c70502

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 1516 · function

```
bool FUnixPlatformFile::IterateDirectory::__anon357862c70502(struct dirent* InEntry)
```

Лямбда AST · строки 1516–1541

```
1515 Захват лямбды — [&]
1517 Объявляет — const FString UnicodeEntryName = UTF8_TO_TCHAR(InEntry->d_name);
1519 Объявляет — bool bIsDirectory = false;
1520 Если (InEntry->d_type != DT_UNKNOWN && InEntry->d_type != DT_LNK)
1522   Записывает в bIsDirectory значение InEntry->d_type == DT_DIR
1524 Иначе
1527   Объявляет — struct stat FileInfo;
1528   Объявляет — const FString AbsoluteUnicodeName = NormalizedDirectoryStr / UnicodeEntryName;
1529   Если (stat(TCHAR_TO_UTF8(*AbsoluteUnicodeName), &FileInfo) != -1)
1531     Записывает в bIsDirectory значение ((FileInfo.st_mode & S_IFMT) == S_IFDIR)
1533   Иначе
1535     Объявляет — int ErrNo = errno;
1536     Вызывает UE_LOGF(LogUnixPlatformFile, Warning, "Cannot determine whether '%ls' is a directory - d_type not supported and stat() failed with errno=%d (%ls)", *AbsoluteUnicodeName, ErrNo, UTF8_TO_TCHAR(strerror(ErrNo)))
1540 Возвращает Visitor.CallShouldVisitAndVisit(*(DirectoryStr / UnicodeEntryName), bIsDirectory)
```

<a id="sym-1204346"></a>

## FUnixPlatformFile::IterateDirectoryStat

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 1544 · function

```
bool FUnixPlatformFile::IterateDirectoryStat(const TCHAR * Directory,FDirectoryStatVisitor & Visitor)
```

AST · строки 1544–1562

```
1546 Объявляет — const FString DirectoryStr = Directory;
1547 Объявляет — const FString NormalizedDirectoryStr = NormalizeFilename(Directory, false);
1549 Возвращает IterateDirectoryCommon(Directory, [&](struct dirent* InEntry) -> bool { const FString UnicodeEntryName = UTF8_TO_TCHAR(InEntry->d_name); struct stat FileInfo; const FString AbsoluteUnicodeName = NormalizedDirectoryStr / UnicodeEntryName; if (stat(TCHAR_TO_UTF8(*AbsoluteUnicodeName), &FileInfo) != -1) { return Visitor.CallShouldVisitAndVisit(*(DirectoryStr / UnicodeEntryName), UnixStatToUEFileData(FileInfo)); } return true; })
```

<a id="sym-1204347"></a>

## FUnixPlatformFile::IterateDirectoryStat::__anon357862c70602

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 1550 · function

```
bool FUnixPlatformFile::IterateDirectoryStat::__anon357862c70602(struct dirent* InEntry)
```

Лямбда AST · строки 1550–1561

```
1549 Захват лямбды — [&]
1551 Объявляет — const FString UnicodeEntryName = UTF8_TO_TCHAR(InEntry->d_name);
1553 Объявляет — struct stat FileInfo;
1554 Объявляет — const FString AbsoluteUnicodeName = NormalizedDirectoryStr / UnicodeEntryName;
1555 Если (stat(TCHAR_TO_UTF8(*AbsoluteUnicodeName), &FileInfo) != -1)
1557   Возвращает Visitor.CallShouldVisitAndVisit(*(DirectoryStr / UnicodeEntryName), UnixStatToUEFileData(FileInfo))
1560 Возвращает true
```

<a id="sym-1204348"></a>

## FUnixPlatformFile::IterateDirectoryCommon

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 1564 · function

```
bool FUnixPlatformFile::IterateDirectoryCommon(const TCHAR * Directory,const TFunctionRef<bool (struct dirent *)> & Visitor)
```

AST · строки 1564–1584

```
1566 Объявляет — bool Result = false;
1568 Объявляет — FString NormalizedDirectory = NormalizeFilename(Directory, false);
1569 Объявляет — DIR* Handle = opendir(TCHAR_TO_UTF8(*NormalizedDirectory));
1570 Если (Handle)
1572   Записывает в Result значение true
1573   Объявляет — struct dirent* Entry;
1574   Цикл с условием — while (Result && (Entry = readdir(Handle)) != NULL)
1576     Если (FCString::Strcmp(UTF8_TO_TCHAR(Entry->d_name), TEXT(".")) && FCString::Strcmp(UTF8_TO_TCHAR(Entry->d_name), TEXT("..")))
1578       Записывает в Result значение Visitor(Entry)
1581   Вызывает closedir(Handle)
1583 Возвращает Result
```

<a id="sym-1204349"></a>

## FUnixPlatformFile::CopyFile

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 1586 · function

```
bool FUnixPlatformFile::CopyFile(const TCHAR * To,const TCHAR * From,EPlatformFileRead ReadFlags,EPlatformFileWrite WriteFlags)
```

AST · строки 1586–1599

```
1588 Объявляет — bool Result = IPlatformFile::CopyFile(To, From, ReadFlags, WriteFlags);
1589 Если (Result)
1591   Объявляет — struct stat FileInfo;
1592   Если (stat(TCHAR_TO_UTF8(*NormalizeFilename(From, false)), &FileInfo) == 0)
1594     Обновляет FileInfo.st_mode операцией |= с S_IWUSR
1595     Вызывает chmod(TCHAR_TO_UTF8(*NormalizeFilename(To, true)), FileInfo.st_mode)
1598 Возвращает Result
```

<a id="sym-1204350"></a>

## FUnixPlatformFile::CreateDirectoriesFromPath

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 1601 · function

```
bool FUnixPlatformFile::CreateDirectoriesFromPath(const TCHAR * Path)
```

AST · строки 1601–1647

```
1604 Объявляет — struct stat FileInfo;
1605 Если (stat(TCHAR_TO_UTF8(*NormalizeFilename(Path, true)), &FileInfo) != -1)
1607   Возвращает true
1611 Объявляет — int32 Len = strlen(TCHAR_TO_UTF8(*NormalizeFilename(Path, true)));
1612 Объявляет — char *DirPath = reinterpret_cast<char *>(FMemory::Malloc((Len+2) * sizeof(char)));
1613 Объявляет — char *SubPath = reinterpret_cast<char *>(FMemory::Malloc((Len+2) * sizeof(char)));
1614 Вызывает strcpy(DirPath, TCHAR_TO_UTF8(*NormalizeFilename(Path, true)))
1616 Цикл — for (int32 i=0; i<Len; ++i)
1618   Записывает в SubPath[i] значение DirPath[i]
1620   Если (SubPath[i] == '/')
1622     Записывает в SubPath[i+1] значение 0
1624     Если (mkdir(SubPath, 0775) == -1)
1626       Объявляет — int ErrNo = errno;
1629       Если (ErrNo == EEXIST)
1631         Переходит к следующей итерации — continue;
1634       Вызывает UE_LOGF_UNIX_FILE(Warning, "create dir('%s') failed: errno=%d (%s)", SubPath, ErrNo, strerror(ErrNo))
1636       Вызывает FMemory::Free(DirPath)
1637       Вызывает FMemory::Free(SubPath)
1639       Возвращает false
1644 Вызывает FMemory::Free(DirPath)
1645 Вызывает FMemory::Free(SubPath)
1646 Возвращает true
```

<a id="sym-1204351"></a>

## FUnixFileRegistry::PlatformInitialOpenFile

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 1649 · function

```
FRegisteredFileHandle * FUnixFileRegistry::PlatformInitialOpenFile(const TCHAR * Filename)
```

AST · строки 1649–1658

```
1651 Объявляет — FString MappedToName;
1652 Объявляет — int32 Handle = GCaseInsensMapper.OpenCaseInsensitiveRead(Filename, MappedToName);
1653 Если (Handle != -1)
1655   Возвращает new FFileHandleUnix(Handle, *MappedToName, false)
1657 Возвращает nullptr
```

<a id="sym-1204352"></a>

## FUnixFileRegistry::PlatformReopenFile

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 1660 · function

```
bool FUnixFileRegistry::PlatformReopenFile(FRegisteredFileHandle * Handle)
```

AST · строки 1660–1681

```
1662 Объявляет — FFileHandleUnix* UnixHandle = static_cast<FFileHandleUnix*>(Handle);
1664 Объявляет — bool bSuccess = true;
1665 Записывает в UnixHandle->FileHandle значение open(TCHAR_TO_UTF8(*(UnixHandle->Filename)), O_RDONLY | O_CLOEXEC)
1666 Если (UnixHandle->FileHandle != -1)
1668   Если (lseek(UnixHandle->FileHandle, UnixHandle->FileOffset, SEEK_SET) == -1)
1670     Вызывает UE_LOGF(LogUnixPlatformFile, Warning, "Could not seek to the previous position on handle for file '%ls'", *(UnixHandle->Filename))
1671     Записывает в bSuccess значение false
1674 Иначе
1676   Вызывает UE_LOGF(LogUnixPlatformFile, Warning, "Could not reopen handle for file '%ls'", *(UnixHandle->Filename))
1677   Записывает в bSuccess значение false
1680 Возвращает bSuccess
```

<a id="sym-1204353"></a>

## FUnixFileRegistry::PlatformCloseFile

Source/Runtime/Core/Private/Unix/UnixPlatformFile.cpp, строка 1683 · function

```
void FUnixFileRegistry::PlatformCloseFile(FRegisteredFileHandle * Handle)
```

AST · строки 1683–1687

```
1685 Объявляет — FFileHandleUnix* UnixHandle = static_cast<FFileHandleUnix*>(Handle);
1686 Вызывает close(UnixHandle->FileHandle)
```

<a id="sym-1204354"></a>

## __anonb6637e500111::SetGuidType

Source/Runtime/Core/Private/Unix/UnixPlatformGuid.cpp, строка 14 · function

```
void __anonb6637e500111::SetGuidType(FGuid & Target,uint8 Version,uint8 Variant)
```

AST · строки 14–18

```
16 Записывает в Target.B значение (Target.B & 0xffff0fff) | ((static_cast<uint32>(Version) & 0b1111) << 12)
17 Записывает в Target.C значение (Target.C & 0x3fffffff) | ((static_cast<uint32>(Variant) & 0b11) << 30)
```

<a id="sym-1204355"></a>

## FUnixPlatformGuid::CreateGuid

Source/Runtime/Core/Private/Unix/UnixPlatformGuid.cpp, строка 22 · function

```
FGuid FUnixPlatformGuid::CreateGuid()
```

Возвращает результат CreateGuidFromTimeAndRandom без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает CreateGuidFromTimeAndRandom()
```

<a id="sym-1204356"></a>

## FUnixPlatformGuid::CreateGuidFromTimeAndRandom

Source/Runtime/Core/Private/Unix/UnixPlatformGuid.cpp, строка 27 · function

```
FGuid FUnixPlatformGuid::CreateGuidFromTimeAndRandom()
```

AST · строки 27–63

```
37 Объявляет — struct timespec ts = {};
38 Если (!ensure(clock_gettime(CLOCK_REALTIME, &ts) == 0))
40   Возвращает FGuid()
43 Объявляет — const uint64 UnixTimestampMilliseconds = static_cast<uint64>(ts.tv_sec) * 1000 + ts.tv_nsec / 1'000'000;
45 Объявляет — FGuid Guid = {};
47 Объявляет — constexpr size_t NumRandomBytes = 10;
48 Объявляет — constexpr unsigned int GetRandomFlags = 0;
49 Если (!ensure(getrandom(reinterpret_cast<char*>(&Guid.A) + 6, NumRandomBytes, GetRandomFlags) == NumRandomBytes))
51   Возвращает FGuid()
54 Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
56   Обновляет Guid.B операцией >>= с 16
59 Записывает в Guid.A значение static_cast<uint32>(UnixTimestampMilliseconds >> 16)
60 Обновляет Guid.B операцией |= с static_cast<uint32>(UnixTimestampMilliseconds) << 16
61 Вызывает SetGuidType(Guid, 7, 0b10)
62 Возвращает Guid
```

<a id="sym-1204357"></a>

## FUnixPlatformGuid::CreateGuidFromRandomOnly

Source/Runtime/Core/Private/Unix/UnixPlatformGuid.cpp, строка 65 · function

```
FGuid FUnixPlatformGuid::CreateGuidFromRandomOnly()
```

AST · строки 65–76

```
67 Объявляет — FGuid Guid = {};
68 Объявляет — constexpr unsigned int GetRandomFlags = 0;
69 Если (!ensure(getrandom(&Guid, sizeof(Guid), GetRandomFlags) == sizeof(Guid)))
71   Возвращает FGuid()
74 Вызывает SetGuidType(Guid, 4, 0b10)
75 Возвращает Guid
```

<a id="sym-1204358"></a>

## UE::HAL::Private::SecondsToTimeSpec

Source/Runtime/Core/Private/Unix/UnixPlatformManualResetEvent.cpp, строка 17 · function

```
const struct timespec * UE::HAL::Private::SecondsToTimeSpec(double Seconds,struct timespec & OutTime)
```

AST · строки 17–27

```
19 Если (Seconds != std::numeric_limits<double>::infinity())
21   Объявляет — const double TotalSec = Seconds >= 0.0 ? Seconds : 0.0;
22   Записывает в OutTime.tv_sec значение time_t(TotalSec)
23   Записывает в OutTime.tv_nsec значение long((TotalSec - double(OutTime.tv_sec)) * 1e9)
24   Возвращает &OutTime
26 Возвращает nullptr
```

<a id="sym-1204359"></a>

## UE::HAL::Private::FUnixManualResetEvent::WaitSlow

Source/Runtime/Core/Private/Unix/UnixPlatformManualResetEvent.cpp, строка 29 · function

```
FORCENOINLINE void UE::HAL::Private::FUnixManualResetEvent::WaitSlow()
```

AST · строки 29–41

```
31 Объявляет — LowLevelTasks::FOversubscriptionScope _;
33 Цикл — for (;;)
35   Если (State.load(std::memory_order_acquire))
37     Завершает вызов без значения
39   Вызывает syscall(SYS_futex, &State, FUTEX_WAIT_PRIVATE, 0, nullptr, nullptr, 0)
```

<a id="sym-1204360"></a>

## UE::HAL::Private::FUnixManualResetEvent::WaitForSlow

Source/Runtime/Core/Private/Unix/UnixPlatformManualResetEvent.cpp, строка 43 · function

```
FORCENOINLINE bool UE::HAL::Private::FUnixManualResetEvent::WaitForSlow(FMonotonicTimeSpan WaitTime)
```

AST · строки 43–70

```
45 Если (State.load(std::memory_order_acquire))
47   Возвращает true
50 Объявляет — LowLevelTasks::FOversubscriptionScope _(WaitTime > FMonotonicTimeSpan::Zero());
51 Объявляет — struct timespec WaitTimeSpec;
52 Объявляет — const struct timespec* WaitTimeSpecPtr = SecondsToTimeSpec(WaitTime.ToSeconds(), WaitTimeSpec);
55 Объявляет — const int ClockOption = FPlatformTime::GetClockSource() == CLOCK_REALTIME ? FUTEX_CLOCK_REALTIME : 0;
56 Если (syscall(SYS_futex, &State, FUTEX_WAIT_PRIVATE | ClockOption, 0, WaitTimeSpecPtr, nullptr, 0) == -1 && errno == ETIMEDOUT)
58   Возвращает false
61 Если (LIKELY(State.load(std::memory_order_acquire)))
63   Возвращает true
69 Возвращает WaitUntilSlow(FMonotonicTimePoint::Now() + WaitTime)
```

<a id="sym-1204361"></a>

## UE::HAL::Private::FUnixManualResetEvent::WaitUntilSlow

Source/Runtime/Core/Private/Unix/UnixPlatformManualResetEvent.cpp, строка 72 · function

```
FORCENOINLINE bool UE::HAL::Private::FUnixManualResetEvent::WaitUntilSlow(FMonotonicTimePoint WaitTime)
```

AST · строки 72–92

```
74 Объявляет — LowLevelTasks::FOversubscriptionScope _;
75 Объявляет — struct timespec WaitTimeSpec;
76 Объявляет — const struct timespec* WaitTimeSpecPtr = SecondsToTimeSpec(WaitTime.ToSeconds(), WaitTimeSpec);
78 Цикл — for (;;)
80   Если (State.load(std::memory_order_acquire))
82     Возвращает true
86   Объявляет — const int ClockOption = FPlatformTime::GetClockSource() == CLOCK_REALTIME ? FUTEX_CLOCK_REALTIME : 0;
87   Если (syscall(SYS_futex, &State, FUTEX_WAIT_BITSET_PRIVATE | ClockOption, 0, WaitTimeSpecPtr, nullptr, FUTEX_BITSET_MATCH_ANY) == -1 && errno == ETIMEDOUT)
89     Возвращает false
```

<a id="sym-1204362"></a>

## UE::HAL::Private::FUnixManualResetEvent::Notify

Source/Runtime/Core/Private/Unix/UnixPlatformManualResetEvent.cpp, строка 94 · function

```
void UE::HAL::Private::FUnixManualResetEvent::Notify()
```

AST · строки 94–100

```
96 Если (State.exchange(1, std::memory_order_release) == 0)
98   Вызывает syscall(SYS_futex, &State, FUTEX_WAKE_PRIVATE, INT_MAX, nullptr, nullptr, 0)
```

<a id="sym-1204363"></a>

## UE::HAL::Private::FUnixManualResetEvent::FUnixManualResetEvent

Source/Runtime/Core/Private/Unix/UnixPlatformManualResetEvent.h, строка 17 · prototype

```
UE::HAL::Private::FUnixManualResetEvent::FUnixManualResetEvent()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1204364"></a>

## UE::HAL::Private::FUnixManualResetEvent::FUnixManualResetEvent

Source/Runtime/Core/Private/Unix/UnixPlatformManualResetEvent.h, строка 18 · prototype

```
UE::HAL::Private::FUnixManualResetEvent::FUnixManualResetEvent(const FUnixManualResetEvent &)
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1204365"></a>

## UE::HAL::Private::FUnixManualResetEvent::operator =

Source/Runtime/Core/Private/Unix/UnixPlatformManualResetEvent.h, строка 19 · prototype

```
FUnixManualResetEvent & UE::HAL::Private::FUnixManualResetEvent::operator =(const FUnixManualResetEvent &)
```

Явное объявление · строки 19–19

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1204366"></a>

## UE::HAL::Private::FUnixManualResetEvent::Reset

Source/Runtime/Core/Private/Unix/UnixPlatformManualResetEvent.h, строка 21 · function

```
void UE::HAL::Private::FUnixManualResetEvent::Reset()
```

Передаёт управление State.store с аргументами 0, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает State.store(0, std::memory_order_relaxed)
```

<a id="sym-1204367"></a>

## UE::HAL::Private::FUnixManualResetEvent::Poll

Source/Runtime/Core/Private/Unix/UnixPlatformManualResetEvent.h, строка 26 · function

```
bool UE::HAL::Private::FUnixManualResetEvent::Poll()
```

AST · строки 26–29

```
28 Возвращает !!State.load(std::memory_order_acquire)
```

<a id="sym-1204368"></a>

## UE::HAL::Private::FUnixManualResetEvent::Wait

Source/Runtime/Core/Private/Unix/UnixPlatformManualResetEvent.h, строка 31 · function

```
void UE::HAL::Private::FUnixManualResetEvent::Wait()
```

AST · строки 31–37

```
33 Если (!State.load(std::memory_order_acquire))
35   Вызывает WaitSlow()
```

<a id="sym-1204369"></a>

## UE::HAL::Private::FUnixManualResetEvent::WaitFor

Source/Runtime/Core/Private/Unix/UnixPlatformManualResetEvent.h, строка 39 · function

```
bool UE::HAL::Private::FUnixManualResetEvent::WaitFor(FMonotonicTimeSpan WaitTime)
```

AST · строки 39–42

```
41 Возвращает State.load(std::memory_order_acquire) || WaitForSlow(WaitTime)
```

<a id="sym-1204370"></a>

## UE::HAL::Private::FUnixManualResetEvent::WaitUntil

Source/Runtime/Core/Private/Unix/UnixPlatformManualResetEvent.h, строка 44 · function

```
bool UE::HAL::Private::FUnixManualResetEvent::WaitUntil(FMonotonicTimePoint WaitTime)
```

AST · строки 44–47

```
46 Возвращает State.load(std::memory_order_acquire) || WaitUntilSlow(WaitTime)
```

<a id="sym-1204371"></a>

## UE::HAL::Private::FUnixManualResetEvent::Notify

Source/Runtime/Core/Private/Unix/UnixPlatformManualResetEvent.h, строка 49 · prototype

```
void UE::HAL::Private::FUnixManualResetEvent::Notify()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204362)

<a id="sym-1204372"></a>

## UE::HAL::Private::FUnixManualResetEvent::WaitSlow

Source/Runtime/Core/Private/Unix/UnixPlatformManualResetEvent.h, строка 52 · prototype

```
void UE::HAL::Private::FUnixManualResetEvent::WaitSlow()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 35](symbols-1205.md#sym-1204368)

<a id="sym-1204373"></a>

## UE::HAL::Private::FUnixManualResetEvent::WaitForSlow

Source/Runtime/Core/Private/Unix/UnixPlatformManualResetEvent.h, строка 53 · prototype

```
bool UE::HAL::Private::FUnixManualResetEvent::WaitForSlow(FMonotonicTimeSpan WaitTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1204374"></a>

## UE::HAL::Private::FUnixManualResetEvent::WaitUntilSlow

Source/Runtime/Core/Private/Unix/UnixPlatformManualResetEvent.h, строка 54 · prototype

```
bool UE::HAL::Private::FUnixManualResetEvent::WaitUntilSlow(FMonotonicTimePoint WaitTime)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 69](symbols-1205.md#sym-1204360)

<a id="sym-1204375"></a>

## CSV_DECLARE_CATEGORY_EXTERN

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 98 · prototype

```
CSV_DECLARE_CATEGORY_EXTERN(FMemory)
```

[Одноимённые определения макроса](macros.md#macro-198)

<a id="sym-1204376"></a>

## FUnixPlatformMemory::Init

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 106 · function

```
void FUnixPlatformMemory::Init()
```

AST · строки 106–129

```
110 Объявляет — static bool bInitDone = false;
111 Если (bInitDone)
112   Завершает вызов без значения
113 Записывает в bInitDone значение true
116 Вызывает FGenericPlatformMemory::Init()
118 Объявляет — const FPlatformMemoryConstants& MemoryConstants = FPlatformMemory::GetConstants();
119 Вызывает UE_LOGF(LogInit, Log, " - Physical RAM available (not considering process quota): %d GB (%lu MB, %lu KB, %lu bytes)", MemoryConstants.TotalPhysicalGB, MemoryConstants.TotalPhysical / ( 1024ULL * 1024ULL ), MemoryConstants.TotalPhysical / 1024ULL, MemoryConstants.TotalPhysical)
124 Вызывает UE_LOGF(LogInit, Log, " - VirtualMemoryAllocator pools will grow at scale %g", GVMAPoolScale)
125 Вызывает UE_LOGF(LogInit, Log, " - MemoryRangeDecommit() will %ls", GMemoryRangeDecommitIsNoOp ? TEXT("be a no-op (re-run with -vmapoolevict to change)") : TEXT("will evict the memory from RAM (re-run with -novmapoolevict to change)"))
127 Вызывает UE_LOGF(LogInit, Log, " - PageSize %zu", MemoryConstants.PageSize)
128 Вызывает UE_LOGF(LogInit, Log, " - BinnedPageSize %zu", MemoryConstants.BinnedPageSize)
```

<a id="sym-1204377"></a>

## FUnixPlatformMemory::HasForkPageProtectorEnabled

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 131 · function

```
bool FUnixPlatformMemory::HasForkPageProtectorEnabled()
```

AST · строки 131–134

```
133 Возвращает COMPILE_FORK_PAGE_PROTECTOR && GEnableProtectForkedPages
```

<a id="sym-1204378"></a>

## FUnixPlatformMemory::BaseAllocator

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 136 · function

```
class:FMalloc * FUnixPlatformMemory::BaseAllocator()
```

AST · строки 136–386

```
138 Объявляет — static FMalloc* Allocator = nullptr;
139 Если (Allocator != nullptr)
141   Возвращает Allocator
144 Ветка препроцессора — #if UE_DO_ROOT_PRIVILEGE_CHECK && !IS_PROGRAM
147   Если (geteuid() == 0)
149     Вызывает fprintf(stderr, "Refusing to run with the root privileges.\n")
150     Вызывает FPlatformMisc::RequestExit(true, TEXT("FUnixPlatformMemory.BaseAllocator"))
152     Возвращает nullptr
156 Ветка препроцессора — #if UE_USE_MALLOC_REPLAY_PROXY
157   Объявляет — bool bAddReplayProxy = false;
160 Если (USE_MALLOC_BINNED2)
162   Записывает в AllocatorToUse значение EMemoryAllocatorToUse::Binned2
164 Иначе
164   Если (USE_MALLOC_BINNED3)
166     Записывает в AllocatorToUse значение EMemoryAllocatorToUse::Binned3
168   Иначе
170     Записывает в AllocatorToUse значение EMemoryAllocatorToUse::Binned
176 Ветка препроцессора — #if (WITH_EDITORONLY_DATA || IS_PROGRAM) && MIMALLOC_ENABLED
177   Записывает в AllocatorToUse значение EMemoryAllocatorToUse::Mimalloc
182 Если (FILE* CmdLineFile = fopen("/proc/self/cmdline", "r"))
184   Объявляет — char * Arg = nullptr;
185   Объявляет — size_t Size = 0;
186   Цикл с условием — while(getdelim(&Arg, &Size, 0, CmdLineFile) != -1)
188     Ветка препроцессора — #if PLATFORM_SUPPORTS_JEMALLOC
189       Если (FCStringAnsi::Stricmp(Arg, "-jemalloc") == 0)
191         Записывает в AllocatorToUse значение EMemoryAllocatorToUse::Jemalloc
192         Выходит из ближайшего цикла или switch — break;
195     Если (FCStringAnsi::Stricmp(Arg, "-ansimalloc") == 0)
198       Записывает в AllocatorToUse значение EMemoryAllocatorToUse::Ansi
199       Выходит из ближайшего цикла или switch — break;
202     Если (FCStringAnsi::Stricmp(Arg, "-binnedmalloc") == 0)
204       Записывает в AllocatorToUse значение EMemoryAllocatorToUse::Binned
205       Выходит из ближайшего цикла или switch — break;
208     Ветка препроцессора — #if MIMALLOC_ENABLED
209       Если (FCStringAnsi::Stricmp(Arg, "-mimalloc") == 0)
211         Записывает в AllocatorToUse значение EMemoryAllocatorToUse::Mimalloc
212         Выходит из ближайшего цикла или switch — break;
216     Если (FCStringAnsi::Stricmp(Arg, "-binnedmalloc2") == 0)
218       Записывает в AllocatorToUse значение EMemoryAllocatorToUse::Binned2
219       Выходит из ближайшего цикла или switch — break;
222     Если (FCStringAnsi::Stricmp(Arg, "-binnedmalloc3") == 0)
224       Записывает в AllocatorToUse значение EMemoryAllocatorToUse::Binned3
225       Выходит из ближайшего цикла или switch — break;
228     Если (FCStringAnsi::Stricmp(Arg, "-binnedmalloc4") == 0)
230       Записывает в AllocatorToUse значение EMemoryAllocatorToUse::Binned4
231       Выходит из ближайшего цикла или switch — break;
234     Если (FCStringAnsi::Stricmp(Arg, "-fullcrashcallstack") == 0)
236       Записывает в GFullCrashCallstack значение true
239     Если (FCStringAnsi::Stricmp(Arg, "-useksm") == 0)
241       Записывает в GUseKSM значение true
244     Если (FCStringAnsi::Stricmp(Arg, "-ksmmergeall") == 0)
246       Записывает в GKSMMergeAllPages значение true
249     Если (FCStringAnsi::Stricmp(Arg, "-noensuretiming") == 0)
251       Записывает в GTimeEnsures значение false
254     Если (FCStringAnsi::Stricmp(Arg, "-noexclusivelockonwrite") == 0)
256       Записывает в GAllowExclusiveLockOnWrite значение false
259     Объявляет — const char SignalToDefaultCmd[] = "-sigdfl=";
260     Если (const char* Cmd = FCStringAnsi::Stristr(Arg, SignalToDefaultCmd))
262       Объявляет — int32 SignalToDefault = FCStringAnsi::Atoi(Cmd + sizeof(SignalToDefaultCmd) - 1);
265       Если (SignalToDefault > SIGRTMAX)
267         Записывает в SignalToDefault значение 0
270       Записывает в GSignalToDefault значение FMath::Max(SignalToDefault, 0)
273     Объявляет — const char CrashHandlerStackSize[] = "-crashhandlerstacksize=";
274     Если (const char* Cmd = FCStringAnsi::Stristr(Arg, CrashHandlerStackSize))
276       Записывает в GCrashHandlerStackSize значение FCStringAnsi::Atoi64(Cmd + sizeof(CrashHandlerStackSize) - 1)
279     Объявляет — const char FileMapCacheCmd[] = "-filemapcachesize=";
280     Если (const char* Cmd = FCStringAnsi::Stristr(Arg, FileMapCacheCmd))
282       Объявляет — int32 Max = FCStringAnsi::Atoi(Cmd + sizeof(FileMapCacheCmd) - 1);
283       Записывает в GMaxNumberFileMappingCache значение FMath::Clamp(Max, 0, MaximumAllowedMaxNumFileMappingCache)
286     Ветка препроцессора — #if UE_USE_MALLOC_REPLAY_PROXY
287       Если (FCStringAnsi::Stricmp(Arg, "-mallocsavereplay") == 0)
289         Записывает в bAddReplayProxy значение true
292     Ветка препроцессора — #if WITH_MALLOC_STOMP
293       Если (FCStringAnsi::Stricmp(Arg, "-stompmalloc") == 0)
296         Записывает в AllocatorToUse значение EMemoryAllocatorToUse::Stomp
297         Выходит из ближайшего цикла или switch — break;
301     Объявляет — const char VMAPoolScaleSwitch[] = "-vmapoolscale=";
302     Если (const char* Cmd = FCStringAnsi::Stristr(Arg, VMAPoolScaleSwitch))
304       Объявляет — float PoolScale = FCStringAnsi::Atof(Cmd + sizeof(VMAPoolScaleSwitch) - 1);
305       Записывает в GVMAPoolScale значение FMath::Max(PoolScale, 1.0f)
308     Если (FCStringAnsi::Stricmp(Arg, "-vmapoolevict") == 0)
310       Записывает в GMemoryRangeDecommitIsNoOp значение false
312     Если (FCStringAnsi::Stricmp(Arg, "-novmapoolevict") == 0)
314       Записывает в GMemoryRangeDecommitIsNoOp значение true
316     Если (FCStringAnsi::Stricmp(Arg, "-protectforkedpages") == 0)
318       Записывает в GEnableProtectForkedPages значение true
321   Вызывает free(Arg)
322   Вызывает fclose(CmdLineFile)
327 Если (FORCE_ANSI_ALLOCATOR)
329   Записывает в AllocatorToUse значение EMemoryAllocatorToUse::Ansi
332 Выбор ветви — switch (AllocatorToUse)
334   Ветка EMemoryAllocatorToUse::Ansi
335     Записывает в Allocator значение new FMallocAnsi()
336     Выходит из ближайшего цикла или switch — break;
338   Ветка препроцессора — #if WITH_MALLOC_STOMP
339     Ветка EMemoryAllocatorToUse::Stomp
340       Записывает в Allocator значение new FMallocStomp()
341       Выходит из ближайшего цикла или switch — break;
344   Ветка препроцессора — #if PLATFORM_SUPPORTS_JEMALLOC
345     Ветка EMemoryAllocatorToUse::Jemalloc
346       Записывает в Allocator значение new FMallocJemalloc()
347       Выходит из ближайшего цикла или switch — break;
350   Ветка препроцессора — #if MIMALLOC_ENABLED
351     Ветка EMemoryAllocatorToUse::Mimalloc
352       Записывает в Allocator значение new FMallocMimalloc()
353       Выходит из ближайшего цикла или switch — break;
356   Ветка EMemoryAllocatorToUse::Binned2
357     Записывает в Allocator значение new FMallocBinned2()
358     Выходит из ближайшего цикла или switch — break;
360   Ветка EMemoryAllocatorToUse::Binned3
361     Записывает в Allocator значение new FMallocBinned3()
362     Выходит из ближайшего цикла или switch — break;
364   Ветка EMemoryAllocatorToUse::Binned4
365     Записывает в Allocator значение new FMallocBinned4()
366     Выходит из ближайшего цикла или switch — break;
368   Ветка default
369   Ветка EMemoryAllocatorToUse::Binned
370     Записывает в Allocator значение new FMallocBinned(FPlatformMemory::GetConstants().BinnedPageSize & MAX_uint32, 0x100000000)
371     Выходит из ближайшего цикла или switch — break;
374 Ветка препроцессора — #if UE_BUILD_DEBUG
375   Вызывает printf("Using %s.\n", Allocator ? TCHAR_TO_UTF8(Allocator->GetDescriptiveName()) : "NULL allocator! We will probably crash right away")
378 Ветка препроцессора — #if UE_USE_MALLOC_REPLAY_PROXY
379   Если (bAddReplayProxy)
381     Записывает в Allocator значение new FMallocReplayProxy(Allocator)
385 Возвращает Allocator
```

<a id="sym-1204379"></a>

## FUnixPlatformMemory::PageProtect

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 388 · function

```
bool FUnixPlatformMemory::PageProtect(void * const Ptr,const SIZE_T Size,const bool bCanRead,const bool bCanWrite)
```

AST · строки 388–408

```
390 Объявляет — int32 ProtectMode;
391 Если (bCanRead && bCanWrite)
393   Записывает в ProtectMode значение PROT_READ | PROT_WRITE
395 Иначе
395   Если (bCanRead)
397     Записывает в ProtectMode значение PROT_READ
399   Иначе
399     Если (bCanWrite)
401       Записывает в ProtectMode значение PROT_WRITE
403     Иначе
405       Записывает в ProtectMode значение PROT_NONE
407 Возвращает mprotect(Ptr, Size, ProtectMode) == 0
```

<a id="sym-1204380"></a>

## MarkMappedMemoryMergable

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 411 · function

```
void MarkMappedMemoryMergable(void * Pointer,SIZE_T Size)
```

AST · строки 411–427

```
413 Объявляет — const SIZE_T BinnedPageSize = FPlatformMemory::GetConstants().BinnedPageSize;
416 Если (GUseKSM && (GKSMMergeAllPages || Size > BinnedPageSize))
418   Объявляет — int Ret = madvise(Pointer, Size, MADV_MERGEABLE);
419   Если (Ret != 0)
421     Объявляет — int ErrNo = errno;
422     Вызывает UE_LOGF(LogHAL, Fatal, "madvise(addr=%p, length=%zu, advice=MADV_MERGEABLE) failed with errno = %d (%ls)", Pointer, Size, ErrNo, StringCast< TCHAR >(strerror(ErrNo)).Get())
```

<a id="sym-1204381"></a>

## FUnixPlatformMemory::BinnedAllocFromOS

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 456 · function

```
void * FUnixPlatformMemory::BinnedAllocFromOS(SIZE_T Size)
```

AST · строки 456–553

```
458 Ветка препроцессора — #if UE_CHECK_LARGE_ALLOCATIONS
459   Если (UE::Memory::Private::GEnableLargeAllocationChecks)
462     Вызывает ensureMsgf(Size <= UE::Memory::Private::GLargeAllocationThreshold, TEXT("Single allocation exceeded large allocation threshold"))
467 Объявляет — static SIZE_T OSPageSize = FPlatformMemory::GetConstants().PageSize;
469 Объявляет — SIZE_T SizeInWholePages = (Size % OSPageSize) ? (Size + OSPageSize - (Size % OSPageSize)) : Size;
470 Объявляет — void* Pointer = nullptr;
473 Объявляет — const SIZE_T ExpectedAlignment = FPlatformMemory::GetConstants().BinnedPageSize;
475 Ветка препроцессора — #if (UE_PLATFORM_SANITY_CHECK_OS_ALLOCATIONS != 0)
476   Объявляет — const SIZE_T DescriptorSize = OSPageSize;
477   Ветка препроцессора — #else
478     Объявляет — const SIZE_T DescriptorSize = 0;
481 Объявляет — SIZE_T ActualSizeMapped = SizeInWholePages + ExpectedAlignment;
485 Объявляет — void* PointerWeGotFromMMap = mmap(nullptr, ActualSizeMapped, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON, -1, 0);
488 Записывает в Pointer значение PointerWeGotFromMMap
489 Если (Pointer == MAP_FAILED)
491   Вызывает FPlatformMemory::OnOutOfMemory(ActualSizeMapped, ExpectedAlignment)
495 Объявляет — SIZE_T Offset = (reinterpret_cast<SIZE_T>(Pointer) % ExpectedAlignment);
498 Если (LIKELY(Offset != 0))
501   Объявляет — SIZE_T SizeToNextAlignedPointer = ExpectedAlignment - Offset;
502   Объявляет — void* AlignedPointer = reinterpret_cast<void*>(reinterpret_cast<SIZE_T>(Pointer) + SizeToNextAlignedPointer);
505   Если (munmap(Pointer, SizeToNextAlignedPointer) != 0)
507     Вызывает FPlatformMemory::OnOutOfMemory(SizeToNextAlignedPointer, ExpectedAlignment)
512   Обновляет ActualSizeMapped операцией -= с SizeToNextAlignedPointer
515   Записывает в Pointer значение AlignedPointer
518 Вызывает MarkMappedMemoryMergable(Pointer, ActualSizeMapped)
522 Вызывает checkf((reinterpret_cast<SIZE_T>(Pointer) % ExpectedAlignment) == 0, TEXT("BinnedAllocFromOS(): Internal error: did not align the pointer as expected."))
525 Объявляет — void* TailPtr = reinterpret_cast<void*>(reinterpret_cast<SIZE_T>(Pointer) + SizeInWholePages + DescriptorSize);
526 Объявляет — SIZE_T TailSize = ActualSizeMapped - SizeInWholePages - DescriptorSize;
528 Если (LIKELY(TailSize > 0))
530   Если (munmap(TailPtr, TailSize) != 0)
532     Вызывает FPlatformMemory::OnOutOfMemory(TailSize, ExpectedAlignment)
537 Ветка препроцессора — #if (UE_PLATFORM_SANITY_CHECK_OS_ALLOCATIONS != 0)
539   Если (LIKELY(DescriptorSize > 0))
541     Объявляет — FOSAllocationDescriptor* AllocDescriptor = reinterpret_cast<FOSAllocationDescriptor*>(reinterpret_cast<SIZE_T>(Pointer) + Size);
542     Записывает в AllocDescriptor->Magic значение FOSAllocationDescriptor::MagicType::Marker
543     Записывает в AllocDescriptor->PointerToUnmap значение Pointer
544     Записывает в AllocDescriptor->SizeToUnmap значение SizeInWholePages + DescriptorSize
545     Записывает в AllocDescriptor->OriginalSizeAsPassed значение Size
549 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Platform, Pointer, Size))
550 Вызывает UE::FForkPageProtector::Get().AddMemoryRegion(Pointer, Size)
552 Возвращает Pointer
```

<a id="sym-1204382"></a>

## FUnixPlatformMemory::BinnedFreeToOS

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 555 · function

```
void FUnixPlatformMemory::BinnedFreeToOS(void * Ptr,SIZE_T Size)
```

AST · строки 555–612

```
557 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Platform, Ptr))
559 Объявляет — static SIZE_T OSPageSize = FPlatformMemory::GetConstants().PageSize;
560 Объявляет — SIZE_T SizeInWholePages = (Size % OSPageSize) ? (Size + OSPageSize - (Size % OSPageSize)) : Size;
562 Ветка препроцессора — #if (UE_PLATFORM_SANITY_CHECK_OS_ALLOCATIONS)
564   Объявляет — const SIZE_T DescriptorSize = OSPageSize;
566   Объявляет — FOSAllocationDescriptor* AllocDescriptor = reinterpret_cast<FOSAllocationDescriptor*>(reinterpret_cast<SIZE_T>(Ptr) + Size);
567   Если (UNLIKELY(AllocDescriptor->Magic != FOSAllocationDescriptor::MagicType::Marker))
569     Вызывает UE_LOGF(LogHAL, Fatal, "BinnedFreeToOS() has been passed an address %p (size %llu) not allocated through it.", Ptr, (uint64)Size)
571     Завершает вызов без значения
574   Объявляет — void* PointerToUnmap = AllocDescriptor->PointerToUnmap;
575   Объявляет — SIZE_T SizeToUnmap = AllocDescriptor->SizeToUnmap;
577   Вызывает UE::FForkPageProtector::Get().FreeMemoryRegion(PointerToUnmap)
579   Если (UNLIKELY(PointerToUnmap != Ptr || SizeToUnmap != SizeInWholePages + DescriptorSize))
581     Вызывает UE_LOGF(LogHAL, Fatal, "BinnedFreeToOS(): info mismatch: descriptor ptr: %p, size %llu, but our pointer is %p and size %llu.", PointerToUnmap, SizeToUnmap, AllocDescriptor, (uint64)(SizeInWholePages + DescriptorSize))
583     Завершает вызов без значения
586   Если (UNLIKELY(AllocDescriptor->OriginalSizeAsPassed != Size))
588     Вызывает UE_LOGF(LogHAL, Fatal, "BinnedFreeToOS(): info mismatch: descriptor original size %llu, our size is %llu for pointer %p", AllocDescriptor->OriginalSizeAsPassed, Size, Ptr)
590     Завершает вызов без значения
593   Записывает в AllocDescriptor значение nullptr
595   Если (UNLIKELY(munmap(PointerToUnmap, SizeToUnmap) != 0))
597     Вызывает FPlatformMemory::OnOutOfMemory(SizeToUnmap, 0)
601   Ветка препроцессора — #else
603     Вызывает UE::FForkPageProtector::Get().FreeMemoryRegion(Ptr)
605     Если (UNLIKELY(munmap(Ptr, SizeInWholePages) != 0))
607       Вызывает FPlatformMemory::OnOutOfMemory(SizeInWholePages, 0)
```

<a id="sym-1204383"></a>

## FUnixPlatformMemory::FPlatformVirtualMemoryBlock::GetVirtualSizeAlignment

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 614 · function

```
size_t FUnixPlatformMemory::FPlatformVirtualMemoryBlock::GetVirtualSizeAlignment()
```

Границы Ctags · строки 614–618

```
616 Объявляет — static SIZE_T OSPageSize = FPlatformMemory::GetConstants().PageSize;
617 Возвращает OSPageSize
```

<a id="sym-1204384"></a>

## FUnixPlatformMemory::FPlatformVirtualMemoryBlock::GetCommitAlignment

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 620 · function

```
size_t FUnixPlatformMemory::FPlatformVirtualMemoryBlock::GetCommitAlignment()
```

Границы Ctags · строки 620–624

```
622 Объявляет — static SIZE_T OSPageSize = FPlatformMemory::GetConstants().PageSize;
623 Возвращает OSPageSize
```

<a id="sym-1204385"></a>

## FUnixPlatformMemory::FPlatformVirtualMemoryBlock::AllocateVirtual

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 626 · function

```
FUnixPlatformMemory::FPlatformVirtualMemoryBlock FUnixPlatformMemory::FPlatformVirtualMemoryBlock::AllocateVirtual(size_t InSize,size_t InAlignment)
```

Границы Ctags · строки 626–648

```
628 Объявляет — FPlatformVirtualMemoryBlock Result;
629 Записывает в InSize значение Align(InSize, GetVirtualSizeAlignment())
630 Записывает в Result.VMSizeDivVirtualSizeAlignment значение InSize / GetVirtualSizeAlignment()
632 Объявляет — size_t Alignment = FMath::Max(InAlignment, GetVirtualSizeAlignment());
633 Вызывает check(Alignment <= GetVirtualSizeAlignment())
635 Записывает в Result.Ptr значение mmap(nullptr, Result.GetActualSize(), PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON | MAP_NORESERVE, -1, 0)
636 Если (LIKELY(Result.Ptr != MAP_FAILED))
638   Вызывает MarkMappedMemoryMergable(Result.Ptr, Result.GetActualSize())
640   Вызывает UE::FForkPageProtector::Get().AddMemoryRegion(Result.Ptr, Result.GetActualSize())
642 Иначе
644   Вызывает FPlatformMemory::OnOutOfMemory(Result.GetActualSize(), InAlignment)
646 Вызывает check(Result.Ptr && IsAligned(Result.Ptr, Alignment))
647 Возвращает Result
```

<a id="sym-1204386"></a>

## FUnixPlatformMemory::FPlatformVirtualMemoryBlock::FreeVirtual

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 652 · function

```
void FUnixPlatformMemory::FPlatformVirtualMemoryBlock::FreeVirtual()
```

Границы Ctags · строки 652–669

```
654 Если (Ptr)
656   Вызывает check(GetActualSize() > 0)
657   Если (munmap(Ptr, GetActualSize()) != 0)
660     Вызывает FPlatformMemory::OnOutOfMemory(GetActualSize(), 0)
664   Вызывает UE::FForkPageProtector::Get().FreeMemoryRegion(Ptr)
666   Записывает в Ptr значение nullptr
667   Записывает в VMSizeDivVirtualSizeAlignment значение 0
```

<a id="sym-1204387"></a>

## FUnixPlatformMemory::FPlatformVirtualMemoryBlock::Commit

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 671 · function

```
void FUnixPlatformMemory::FPlatformVirtualMemoryBlock::Commit(size_t InOffset,size_t InSize)
```

Границы Ctags · строки 671–675

```
673 Вызывает check(IsAligned(InOffset, GetCommitAlignment()) && IsAligned(InSize, GetCommitAlignment()))
674 Вызывает check(InOffset >= 0 && InSize >= 0 && InOffset + InSize <= GetActualSize() && Ptr)
```

<a id="sym-1204388"></a>

## FUnixPlatformMemory::FPlatformVirtualMemoryBlock::Decommit

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 677 · function

```
void FUnixPlatformMemory::FPlatformVirtualMemoryBlock::Decommit(size_t InOffset,size_t InSize)
```

Границы Ctags · строки 677–689

```
679 Вызывает check(IsAligned(InOffset, GetCommitAlignment()) && IsAligned(InSize, GetCommitAlignment()))
680 Вызывает check(InOffset >= 0 && InSize >= 0 && InOffset + InSize <= GetActualSize() && Ptr)
681 Если (!LIKELY(GMemoryRangeDecommitIsNoOp))
683   Если (madvise(((uint8*)Ptr) + InOffset, InSize, MADV_DONTNEED) != 0)
686     Вызывает FPlatformMemory::OnOutOfMemory(InSize, 0)
```

<a id="sym-1204389"></a>

## FProcField::FProcField

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 697 · function

```
FProcField::FProcField(const ANSICHAR * NameIn,uint64 * AddrIn)
```

AST · строки 697–701

```
698 Инициализирует — : Name(NameIn), Addr(AddrIn)
700 Записывает в NameLen значение FCStringAnsi::Strlen(Name)
```

<a id="sym-1204390"></a>

## ParseProcFieldsChunk

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 704 · function

```
uint64 ParseProcFieldsChunk(ANSICHAR * Buffer,uint64 BufferSize,FProcField * ProcFields,uint32 NumFields,uint32 & NumFieldsFound)
```

AST · строки 704–734

```
706 Объявляет — uint64 ParsePos = 0;
708 Цикл — for (uint64 Idx = 0; Idx < BufferSize; Idx++)
710   Если (Buffer[Idx] == '\n')
712     Объявляет — const ANSICHAR *Line = Buffer + ParsePos;
714     Записывает в Buffer[Idx] значение 0
716     Цикл — for (uint32 IdxField = 0; IdxField < NumFields; IdxField++)
718       Объявляет — uint32 NameLen = ProcFields[IdxField].NameLen;
720       Если (!FCStringAnsi::Strncmp(Line, ProcFields[IdxField].Name, NameLen))
722         Записывает в *ProcFields[IdxField].Addr значение atoll(Line + NameLen) * 1024ULL
723         Операция — NumFieldsFound++
724         Выходит из ближайшего цикла или switch — break;
728     Записывает в ParsePos значение Idx + 1
733 Возвращает ParsePos ? ParsePos : BufferSize
```

<a id="sym-1204391"></a>

## ReadProcFields

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 736 · function

```
uint32 ReadProcFields(const char * FileName,FProcField * ProcFields,uint32 NumFields)
```

AST · строки 736–805

```
738 Объявляет — uint32 NumFieldsFound = 0;
740 Объявляет — int Fd = open(FileName, O_RDONLY);
741 Если (Fd >= 0)
743   Объявляет — const uint32 ChunkSize = 512;
744   Объявляет — ANSICHAR Buffer[ChunkSize];
745   Объявляет — uint64 BytesAvailableInChunk = 0;
747   Цикл — for (;;)
749     Объявляет — ssize_t BytesRead;
750     Объявляет — uint64 BytesToRead = ChunkSize - BytesAvailableInChunk;
752     Тело цикла — do
754       Записывает в BytesRead значение read(Fd, Buffer + BytesAvailableInChunk, BytesToRead)
752     Условие продолжения — (BytesRead < 0 && errno == EINTR)
757     Если (BytesRead <= 0)
759       Выходит из ближайшего цикла или switch — break;
762     Обновляет BytesAvailableInChunk операцией += с BytesRead
764     Объявляет — uint64 BytesParsed = ParseProcFieldsChunk(Buffer, BytesAvailableInChunk, ProcFields, NumFields, NumFieldsFound);
765     Вызывает checkf(BytesParsed <= BytesAvailableInChunk, TEXT("BytesParsed more than BytesAvailableInChunk %llu %llu"), BytesParsed, BytesAvailableInChunk)
767     Если (BytesRead < BytesToRead || NumFieldsFound == NumFields)
769       Выходит из ближайшего цикла или switch — break;
772     Обновляет BytesAvailableInChunk операцией -= с BytesParsed
773     Вызывает memmove(Buffer, Buffer + BytesParsed, BytesAvailableInChunk)
776   Вызывает close(Fd)
778   Если (NumFieldsFound != NumFields)
780     Объявляет — static bool bLogOnceMissing = false;
781     Если (!bLogOnceMissing)
786       Вызывает fprintf(stderr, "Warning: ReadProcFields: %u of %u fields found in %s.\n", NumFieldsFound, NumFields, FileName)
788       Вызывает fflush(stderr)
789       Записывает в bLogOnceMissing значение true
793 Иначе
795   Объявляет — static bool bLogOnceFileNotFound = false;
796   Если (!bLogOnceFileNotFound)
798     Вызывает fprintf(stderr, "Warning: ReadProcFields failed opening %s (Err %d).\n", FileName, errno)
799     Вызывает fflush(stderr)
800     Записывает в bLogOnceFileNotFound значение true
804 Возвращает NumFieldsFound
```

<a id="sym-1204392"></a>

## ReadOvercommitRatio

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 807 · function

```
float ReadOvercommitRatio()
```

AST · строки 807–836

```
809 Объявляет — float OutVal = 0.0f;
810 Объявляет — int Fd = open("/proc/sys/vm/overcommit_ratio", O_RDONLY);
812 Если (Fd < 0)
814   Объявляет — static bool bLogOnceFileNotFound = false;
815   Если (!bLogOnceFileNotFound)
817     Вызывает fprintf(stderr, "Warning: ReadOvercommitRatio failed to open /proc/sys/vm/overcommit_ratio (Err %d).\n", errno)
818     Вызывает fflush(stderr)
819     Записывает в bLogOnceFileNotFound значение true
822 Иначе
825   Объявляет — char Buffer[512] = { 0 };
826   Объявляет — ssize_t ReadBytes = read(Fd, Buffer, sizeof(Buffer) - 1);
827   Если (ReadBytes > 0)
829     Записывает в OutVal значение FCStringAnsi::Atof(Buffer) / 100.0f
832   Вызывает close(Fd)
835 Возвращает OutVal
```

<a id="sym-1204393"></a>

## ReadOvercommitMode

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 838 · function

```
int ReadOvercommitMode()
```

AST · строки 838–868

```
840 Объявляет — int PolicyType = 2;
841 Объявляет — int Fd = open("/proc/sys/vm/overcommit_memory", O_RDONLY);
843 Если (Fd < 0)
845   Объявляет — static bool bLogOnceFileNotFound = false;
846   Если (!bLogOnceFileNotFound)
848     Вызывает fprintf(stderr, "Warning: ReadOvercommitMode failed to open /proc/sys/vm/overcommit_memory (Err %d).\n", errno)
849     Вызывает fflush(stderr)
850     Записывает в bLogOnceFileNotFound значение true
853 Иначе
857   Объявляет — char Buffer[512] = { 0 };
858   Объявляет — ssize_t ReadBytes = read(Fd, Buffer, sizeof(Buffer) - 1);
859   Если (ReadBytes > 0)
861     Записывает в PolicyType значение FCStringAnsi::Atoi(Buffer)
864   Вызывает close(Fd)
867 Возвращает PolicyType
```

<a id="sym-1204394"></a>

## FUnixPlatformMemory::GetStats

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 877 · function

```
FPlatformMemoryStats FUnixPlatformMemory::GetStats()
```

AST · строки 877–927

```
879 Объявляет — uint64 MemFree = 0;
880 Объявляет — uint64 Cached = 0;
881 Объявляет — uint64 MemTotal = 0;
882 Объявляет — uint64 SwapTotal = 0;
883 Объявляет — uint64 CommittedAS = 0;
884 Объявляет — FPlatformMemoryStats MemoryStats;
886 Объявляет — FProcField SMapsFields[] = { // An estimate of how much memory is available for starting new applications, without swapping. { "MemAvailable:", &MemoryStats.AvailablePhysical }, { "MemFree:", &MemFree }, { "Cached:", &Cached }, { "MemTotal:", &MemTotal }, { "SwapTotal:", &SwapTotal }, { "Committed_AS:", &CommittedAS }, };
896 Если (ReadProcFields("/proc/meminfo", SMapsFields, UE_ARRAY_COUNT(SMapsFields)))
899   Если (MemoryStats.AvailablePhysical == 0)
901     Записывает в MemoryStats.AvailablePhysical значение FMath::Min(MemFree + Cached, MemoryStats.TotalPhysical)
906   Объявляет — float OvercommitRatio = ReadOvercommitRatio();
909   Записывает в MemoryStats.AvailableVirtual значение static_cast<uint64>(static_cast<float>(MemTotal + SwapTotal) * (1.0f + OvercommitRatio)) - CommittedAS
912 Объявляет — FProcField SMapsFields2[] = { { "VmPeak:", &MemoryStats.PeakUsedVirtual }, { "VmSize:", &MemoryStats.UsedVirtual }, // In /proc/self/statm (Field 1) { "VmHWM:", &MemoryStats.PeakUsedPhysical }, { "VmRSS:", &MemoryStats.UsedPhysical }, // In /proc/self/statm (Field 2) };
919 Если (ReadProcFields("/proc/self/status", SMapsFields2, UE_ARRAY_COUNT(SMapsFields2)))
922   Записывает в MemoryStats.PeakUsedVirtual значение FMath::Max(MemoryStats.PeakUsedVirtual, MemoryStats.UsedVirtual)
923   Записывает в MemoryStats.PeakUsedPhysical значение FMath::Max(MemoryStats.PeakUsedPhysical, MemoryStats.UsedPhysical)
926 Возвращает MemoryStats
```

<a id="sym-1204395"></a>

## ParseSMapsFileChunk

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 929 · function

```
uint64 ParseSMapsFileChunk(ANSICHAR * Buffer,uint64 BufferSize,FProcField * ProcFields,uint32 NumFields)
```

AST · строки 929–958

```
931 Объявляет — uint64 ParsePos = 0;
933 Цикл — for (uint64 Idx = 0; Idx < BufferSize; Idx++)
935   Если (Buffer[Idx] == '\n')
937     Объявляет — const ANSICHAR *Line = Buffer + ParsePos;
939     Записывает в Buffer[Idx] значение 0
941     Цикл — for (uint32 IdxField = 0; IdxField < NumFields; IdxField++)
943       Объявляет — uint32 NameLen = ProcFields[IdxField].NameLen;
945       Если (!FCStringAnsi::Strncmp(Line, ProcFields[IdxField].Name, NameLen))
947         Обновляет *ProcFields[IdxField].Addr операцией += с atoll(Line + NameLen) * 1024ULL
948         Выходит из ближайшего цикла или switch — break;
952     Записывает в ParsePos значение Idx + 1
957 Возвращает ParsePos ? ParsePos : BufferSize
```

<a id="sym-1204396"></a>

## FPageParseState::Complete

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 968 · function

```
bool FPageParseState::Complete()
```

AST · строки 968–971

```
970 Возвращает bHaveSharedClean && bHaveSharedDirty && bHavePrivateClean && bHavePrivateDirty
```

<a id="sym-1204397"></a>

## FPageParseState::Reset

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 972 · function

```
void FPageParseState::Reset()
```

AST · строки 972–975

```
974 Записывает в *this значение FPageParseState()
```

<a id="sym-1204398"></a>

## FProcFieldWithOffset::FProcFieldWithOffset

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 986 · function

```
FProcFieldWithOffset::FProcFieldWithOffset(const ANSICHAR * NameIn,uint64 OffsetIn,uint64 ConfirmOffsetIn)
```

AST · строки 986–990

```
987 Инициализирует — : Name(NameIn), Offset(OffsetIn), ConfirmOffset(ConfirmOffsetIn)
989 Записывает в NameLen значение FCStringAnsi::Strlen(Name)
```

<a id="sym-1204399"></a>

## ParseSMapsPage

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 995 · function

```
uint64 ParseSMapsPage(ANSICHAR * Buffer,uint64 BufferSize,FPageParseState & State,TArray<FForkedPageAllocation> & Pages,FProcFieldWithOffset * Fields,uint32 FieldCount)
```

AST · строки 995–1062

```
997 Объявляет — uint64 ParsePos = 0;
999 Цикл — for (uint64 Idx = 0; Idx < BufferSize; Idx++)
1001   Если (Buffer[Idx] == '\n')
1003     Объявляет — ANSICHAR* Line = Buffer + ParsePos;
1005     Записывает в Buffer[Idx] значение 0
1008     Если ((Line[0] >= '0' && Line[0] <= '9') || (Line[0] >= 'a' && Line[0] <= 'f'))
1011       Вызывает check(!State.bHavePageAddress)
1014       Объявляет — FForkedPageAllocation& Page = Pages.AddZeroed_GetRef();
1017       Объявляет — ANSICHAR* Dash = FCStringAnsi::Strchr(Line, '-');
1018       Объявляет — ANSICHAR* Space = FCStringAnsi::Strchr(Dash, ' ');
1020       Записывает в Dash[0] значение 0
1021       Записывает в Space[0] значение 0
1023       Записывает в Page.PageStart значение strtoll(Line, 0, 16)
1024       Записывает в Page.PageEnd значение strtoll(Dash + 1, 0, 16)
1026       Записывает в State.bHavePageAddress значение true
1028     Иначе
1028       Если (State.bHavePageAddress)
1030         Цикл — for (uint32 IdxField = 0; IdxField < FieldCount; IdxField++)
1032           Объявляет — uint32 NameLen = Fields[IdxField].NameLen;
1034           Если (!FCStringAnsi::Strncmp(Line, Fields[IdxField].Name, NameLen))
1037             Вызывает check(((bool*)(&State))[Fields[IdxField].ConfirmOffset] == false)
1038             Записывает в ((bool*)(&State))[Fields[IdxField].ConfirmOffset] значение true
1040             Объявляет — uint64 ResultKb = atoll(Line + NameLen);
1042             Объявляет — FForkedPageAllocation* Page = &Pages.Top();
1044             Записывает в ((uint64*)Page)[Fields[IdxField].Offset] значение ResultKb
1046             Если (State.Complete())
1049               Вызывает State.Reset()
1051             Выходит из ближайшего цикла или switch — break;
1056     Записывает в ParsePos значение Idx + 1
1061 Возвращает ParsePos ? ParsePos : BufferSize
```

<a id="sym-1204400"></a>

## FUnixPlatformMemory::GetForkedPageAllocationInfo

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 1064 · function

```
bool FUnixPlatformMemory::GetForkedPageAllocationInfo(TArray<FForkedPageAllocation> & OutPages)
```

AST · строки 1064–1137

```
1066 Вызывает OutPages.Reset()
1068 Объявляет — const ANSICHAR Shared_CleanStr[] = "Shared_Clean:";
1069 Объявляет — const ANSICHAR Shared_DirtyStr[] = "Shared_Dirty:";
1070 Объявляет — const ANSICHAR Private_CleanStr[] = "Private_Clean:";
1071 Объявляет — const ANSICHAR Private_DirtyStr[] = "Private_Dirty:";
1074 Объявляет — FProcFieldWithOffset SMapsFields[] = { { Shared_CleanStr, offsetof(FForkedPageAllocation, SharedCleanKiB) / 8 , offsetof(FPageParseState, bHaveSharedClean) }, { Shared_DirtyStr, offsetof(FForkedPageAllocation, SharedDirtyKiB) / 8 , offsetof(FPageParseState, bHaveSharedDirty) }, { Private_CleanStr,offsetof(FForkedPageAllocation, PrivateCleanKiB) / 8, offsetof(FPageParseState, bHavePrivateClean) }, { Private_DirtyStr,offsetof(FForkedPageAllocation, PrivateDirtyKiB) / 8, offsetof(FPageParseState, bHavePrivateDirty) }, };
1082 Объявляет — int Fd = open("/proc/self/smaps", O_RDONLY);
1083 Если (Fd < 0)
1085   Вызывает UE_LOGF(LogHAL, Warning, "Failed to open /proc/self/smaps for pages")
1086   Возвращает false
1089 Объявляет — const uint32 ChunkSize = 16*1024;
1090 Объявляет — ANSICHAR Buffer[ChunkSize];
1091 Объявляет — uint64 BytesAvailableInChunk = 0;
1093 Объявляет — FPageParseState ParseState;
1095 Цикл — for (;;)
1097   Объявляет — ssize_t BytesRead;
1098   Объявляет — uint64 BytesToRead = ChunkSize - BytesAvailableInChunk;
1100   Тело цикла — do
1102     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_GetPages_FileRead)
1103     Записывает в BytesRead значение read(Fd, Buffer + BytesAvailableInChunk, BytesToRead)
1100   Условие продолжения — (BytesRead < 0 && errno == EINTR)
1106   Если (BytesRead <= 0)
1108     Выходит из ближайшего цикла или switch — break;
1111   Обновляет BytesAvailableInChunk операцией += с BytesRead
1113   Объявляет — uint64 BytesParsed = ParseSMapsPage(Buffer, BytesAvailableInChunk, ParseState, OutPages, SMapsFields, UE_ARRAY_COUNT(SMapsFields));
1114   Вызывает checkf(BytesParsed <= BytesAvailableInChunk, TEXT("BytesParsed more than BytesAvailableInChunk %llu %llu"), BytesParsed, BytesAvailableInChunk)
1115   Если (BytesParsed > BytesAvailableInChunk)
1117     Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("Critical parse fail in ParseSMapsPage"))
1118     Вызывает close(Fd)
1119     Возвращает false
1122   Обновляет BytesAvailableInChunk операцией -= с BytesParsed
1123   Вызывает memmove(Buffer, Buffer + BytesParsed, BytesAvailableInChunk)
1128   Если (BytesRead == 0 && BytesParsed == 0)
1131     Выходит из ближайшего цикла или switch — break;
1135 Вызывает close(Fd)
1136 Возвращает true
```

<a id="sym-1204401"></a>

## FUnixPlatformMemory::GetExtendedStats

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 1141 · function

```
FExtendedPlatformMemoryStats FUnixPlatformMemory::GetExtendedStats()
```

AST с фрагментами · строки 1141–1237

```
1143 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_GetExtendedStats)
1145 Объявляет — const ANSICHAR Shared_CleanStr[] = "Shared_Clean:";
1146 Объявляет — const ANSICHAR Shared_DirtyStr[] = "Shared_Dirty:";
1147 Объявляет — const ANSICHAR Private_CleanStr[] = "Private_Clean:";
1148 Объявляет — const ANSICHAR Private_DirtyStr[] = "Private_Dirty:";
1150 Объявляет — FExtendedPlatformMemoryStats MemoryStats = { 0 };
1152 Объявляет — FProcField SMapsFields[] = { { Shared_CleanStr, (uint64 *)&MemoryStats.Shared_Clean }, { Shared_DirtyStr, (uint64 *)&MemoryStats.Shared_Dirty }, { Private_CleanStr, (uint64 *)&MemoryStats.Private_Clean }, { Private_DirtyStr, (uint64 *)&MemoryStats.Private_Dirty }, };
1160 Ветка препроцессора — #if USE_PROC_SELF_SMAPS_ROLLUP
1164   Если (!ReadProcFields("/proc/self/smaps_rollup", SMapsFields, UE_ARRAY_COUNT(SMapsFields)))
1164     Операция — 
1167 Объявляет — int Fd = open("/proc/self/smaps", O_RDONLY);
1169 Если (Fd >= 0)
1171   Объявляет — const uint32 ChunkSize = 512;
1172   Объявляет — ANSICHAR Buffer[ChunkSize];
1173   Объявляет — uint64 BytesAvailableInChunk = 0;
1175   Цикл — for (;;)
1177     Объявляет — ssize_t BytesRead;
1178     Объявляет — uint64 BytesToRead = ChunkSize - BytesAvailableInChunk;
1180     Тело цикла — do
1182       Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_GetExtendedStats_FileRead)
1183       Записывает в BytesRead значение read(Fd, Buffer + BytesAvailableInChunk, BytesToRead)
1180     Условие продолжения — (BytesRead < 0 && errno == EINTR)
1186     Если (BytesRead <= 0)
1188       Выходит из ближайшего цикла или switch — break;
1191     Обновляет BytesAvailableInChunk операцией += с BytesRead
1193     Объявляет — uint64 BytesParsed = ParseSMapsFileChunk(Buffer, BytesAvailableInChunk, SMapsFields, UE_ARRAY_COUNT(SMapsFields));
1194     Вызывает checkf(BytesParsed <= BytesAvailableInChunk, TEXT("BytesParsed more than BytesAvailableInChunk %llu %llu"), BytesParsed, BytesAvailableInChunk)
1195     Если (BytesParsed > BytesAvailableInChunk)
1197       Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("Critical parse fail in ParseSMapsPage"))
1198       Вызывает close(Fd)
1199       Возвращает FExtendedPlatformMemoryStats()
1202     Обновляет BytesAvailableInChunk операцией -= с BytesParsed
1203     Вызывает memmove(Buffer, Buffer + BytesParsed, BytesAvailableInChunk)
1206   Вызывает close(Fd)
1211 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_GetExtendedStats_KsmStat)
1213 Объявляет — int Fd = open("/sys/kernel/mm/ksm/run", O_RDONLY);
1214 Если (Fd != -1)
1216   Объявляет — char Value = 0;
1217   Вызывает read(Fd, &Value, 1)
1218   Вызывает close(Fd)
1220   Если (Value == '1')
1222     Записывает в MemoryStats.bIs_KSM_Enabled значение true
1224     Объявляет — FProcField Field = { "ksm_process_profit", (uint64 *)&MemoryStats.KSM_Process_Profit };
1225     Если (ReadProcFields("/proc/self/ksm_stat", &Field, 1))
1228       Обновляет MemoryStats.KSM_Process_Profit операцией /= с 1024
1234 Записывает в MemoryStats.Shared_Memory_COW_Bytes значение GSharedMemoryCOWBytes
1236 Возвращает MemoryStats
```

<a id="sym-1204402"></a>

## FUnixPlatformMemory::GetConstants

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 1239 · function

```
const FPlatformMemoryConstants & FUnixPlatformMemory::GetConstants()
```

Границы Ctags · строки 1239–1271

```
1241 Объявляет — static FPlatformMemoryConstants MemoryConstants;
1243 Если ( MemoryConstants.TotalPhysical == 0 )
1246   Объявляет — struct sysinfo SysInfo;
1247   Объявляет — unsigned long long MaxPhysicalRAMBytes = 0;
1248   Объявляет — unsigned long long MaxVirtualRAMBytes = 0;
1250   Если (0 == sysinfo(&SysInfo))
1252     Записывает в MaxPhysicalRAMBytes значение static_cast< unsigned long long >( SysInfo.mem_unit ) * static_cast< unsigned long long >( SysInfo.totalram )
1253     Записывает в MaxVirtualRAMBytes значение MaxPhysicalRAMBytes + static_cast< unsigned long long >( SysInfo.mem_unit ) * static_cast< unsigned long long >( SysInfo.totalswap )
1258   Записывает в MemoryConstants.TotalPhysical значение MaxPhysicalRAMBytes
1259   Записывает в MemoryConstants.TotalVirtual значение MaxVirtualRAMBytes
1261   Записывает в MemoryConstants.PageSize значение sysconf(_SC_PAGESIZE)
1262   Записывает в MemoryConstants.BinnedPageSize значение FMath::Max((SIZE_T)65536, MemoryConstants.PageSize)
1263   Записывает в MemoryConstants.BinnedAllocationGranularity значение MemoryConstants.PageSize
1264   Записывает в MemoryConstants.OsAllocationGranularity значение MemoryConstants.PageSize
1266   Записывает в MemoryConstants.TotalPhysicalGB значение (MemoryConstants.TotalPhysical + 1024ULL * 1024ULL * 1024ULL - 1) / 1024ULL / 1024ULL / 1024ULL
1267   Записывает в MemoryConstants.AddressLimit значение FPlatformMath::RoundUpToPowerOfTwo64(MemoryConstants.TotalPhysical)
1270 Возвращает MemoryConstants
```

<a id="sym-1204403"></a>

## FUnixPlatformMemory::MapNamedSharedMemoryRegion

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 1273 · function

```
FPlatformMemory::FSharedMemoryRegion * FUnixPlatformMemory::MapNamedSharedMemoryRegion(const FString & InName,bool bCreate,uint32 AccessMode,SIZE_T Size)
```

AST · строки 1273–1358

```
1276 Объявляет — FString Name("/");
1277 Обновляет Name операцией += с InName
1278 Объявляет — FTCHARToUTF8 NameUTF8(*Name);
1281 Объявляет — FPlatformMemoryConstants MemConstants = FPlatformMemory::GetConstants();
1282 Вызывает check(MemConstants.PageSize > 0)
1283 Если (Size & (MemConstants.PageSize - 1))
1285   Записывает в Size значение Size & ~(MemConstants.PageSize - 1)
1286   Обновляет Size операцией += с MemConstants.PageSize
1289 Объявляет — int ShmOpenFlags = bCreate ? O_CREAT : 0;
1291 Вызывает check(AccessMode != 0)
1292 Если (AccessMode == FPlatformMemory::ESharedMemoryAccess::Read)
1294   Обновляет ShmOpenFlags операцией |= с O_RDONLY
1296 Иначе
1296   Если (AccessMode == FPlatformMemory::ESharedMemoryAccess::Write)
1298     Обновляет ShmOpenFlags операцией |= с O_WRONLY
1300   Иначе
1300     Если (AccessMode == (FPlatformMemory::ESharedMemoryAccess::Write | FPlatformMemory::ESharedMemoryAccess::Read))
1302       Обновляет ShmOpenFlags операцией |= с O_RDWR
1305 Объявляет — int ShmOpenMode = (S_IRUSR | S_IWUSR) | (S_IRGRP | S_IWGRP) | (S_IROTH | S_IWOTH );
1308 Объявляет — int SharedMemoryFd = shm_open(NameUTF8.Get(), ShmOpenFlags, ShmOpenMode);
1309 Если (SharedMemoryFd == -1)
1311   Объявляет — int ErrNo = errno;
1312   Вызывает UE_LOGF(LogHAL, Warning, "shm_open(name='%ls', flags=0x%x, mode=0x%x) failed with errno = %d (%ls)", *Name, ShmOpenFlags, ShmOpenMode, ErrNo, StringCast< TCHAR >(strerror(ErrNo)).Get())
1314   Возвращает NULL
1318 Если (bCreate)
1320   Объявляет — int Res = ftruncate(SharedMemoryFd, Size);
1321   Если (Res != 0)
1323     Объявляет — int ErrNo = errno;
1324     Вызывает UE_LOGF(LogHAL, Warning, "ftruncate(fd=%d, size=%zu) failed with errno = %d (%ls)", SharedMemoryFd, Size, ErrNo, StringCast< TCHAR >(strerror(ErrNo)).Get())
1326     Вызывает shm_unlink(NameUTF8.Get())
1327     Возвращает NULL
1332 Объявляет — int MmapProtFlags = 0;
1333 Если (AccessMode & FPlatformMemory::ESharedMemoryAccess::Read)
1335   Обновляет MmapProtFlags операцией |= с PROT_READ
1338 Если (AccessMode & FPlatformMemory::ESharedMemoryAccess::Write)
1340   Обновляет MmapProtFlags операцией |= с PROT_WRITE
1343 Объявляет — void *Ptr = mmap(NULL, Size, MmapProtFlags, MAP_SHARED, SharedMemoryFd, 0);
1344 Если (Ptr == MAP_FAILED)
1346   Объявляет — int ErrNo = errno;
1347   Вызывает UE_LOGF(LogHAL, Warning, "mmap(addr=NULL, length=%zu, prot=0x%x, flags=MAP_SHARED, fd=%d, 0) failed with errno = %d (%ls)", Size, MmapProtFlags, SharedMemoryFd, ErrNo, StringCast< TCHAR >(strerror(ErrNo)).Get())
1350   Если (bCreate)
1352     Вызывает shm_unlink(NameUTF8.Get())
1354   Возвращает NULL
1357 Возвращает new FUnixSharedMemoryRegion(Name, AccessMode, Ptr, Size, SharedMemoryFd, bCreate)
```

<a id="sym-1204404"></a>

## FUnixPlatformMemory::UnmapNamedSharedMemoryRegion

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 1360 · function

```
bool FUnixPlatformMemory::UnmapNamedSharedMemoryRegion(FSharedMemoryRegion * MemoryRegion)
```

AST · строки 1360–1404

```
1362 Объявляет — bool bAllSucceeded = true;
1364 Если (MemoryRegion)
1366   Объявляет — FUnixSharedMemoryRegion * UnixRegion = static_cast< FUnixSharedMemoryRegion* >( MemoryRegion );
1368   Если (munmap(UnixRegion->GetAddress(), UnixRegion->GetSize()) == -1)
1370     Записывает в bAllSucceeded значение false
1372     Объявляет — int ErrNo = errno;
1373     Вызывает UE_LOGF(LogHAL, Warning, "munmap(addr=%p, len=%zu) failed with errno = %d (%ls)", UnixRegion->GetAddress(), UnixRegion->GetSize(), ErrNo, StringCast< TCHAR >(strerror(ErrNo)).Get())
1377   Если (close(UnixRegion->GetFileDescriptor()) == -1)
1379     Записывает в bAllSucceeded значение false
1381     Объявляет — int ErrNo = errno;
1382     Вызывает UE_LOGF(LogHAL, Warning, "close(fd=%d) failed with errno = %d (%ls)", UnixRegion->GetFileDescriptor(), ErrNo, StringCast< TCHAR >(strerror(ErrNo)).Get())
1386   Если (UnixRegion->NeedsToUnlinkRegion())
1388     Объявляет — FTCHARToUTF8 NameUTF8(UnixRegion->GetName());
1389     Если (shm_unlink(NameUTF8.Get()) == -1)
1391       Записывает в bAllSucceeded значение false
1393       Объявляет — int ErrNo = errno;
1394       Вызывает UE_LOGF(LogHAL, Warning, "shm_unlink(name='%ls') failed with errno = %d (%ls)", UnixRegion->GetName(), ErrNo, StringCast< TCHAR >(strerror(ErrNo)).Get())
1400   Операция — delete UnixRegion
1403 Возвращает bAllSucceeded
```

<a id="sym-1204405"></a>

## FUnixPlatformMemory::OnOutOfMemory

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 1406 · function

```
void FUnixPlatformMemory::OnOutOfMemory(uint64 Size,uint32 Alignment)
```

AST с фрагментами · строки 1406–1452

```
1408 Объявляет — auto HandleOOM = [&]() { // Update memory stats before we enter the crash handler. OOMAllocationSize = Size; OOMAllocationAlignment = Alignment; bIsOOM = true; const int ErrorMsgSize = 256; TCHAR ErrorMsg[ErrorMsgSize]; FPlatformMisc::GetSystemErrorMessage(ErrorMsg, ErrorMsgSize, 0); FMalloc* Prev = UE::Private::GMalloc; FPlatformMallocCrash::Get().SetAsGMalloc(); FPlatformMemoryStats PlatformMemoryStats = FPlatformMemory::GetStats(); UE_LOG(LogMemory, Warning, TEXT("MemoryStats:")\ TEXT("\n\tAvailablePhysical %llu")\ TEXT("\n\t AvailableVirtual %llu")\ TEXT("\n\t     UsedPhysical %llu")\ TEXT("\n\t PeakUsedPhysical %llu")\ TEXT("\n\t      UsedVirtual %llu")\ TEXT("\n\t  PeakUsedVirtual %llu"), (uint64)PlatformMemoryStats.AvailablePhysical, (uint64)PlatformMemoryStats.AvailableVirtual, (uint64)PlatformMemoryStats.UsedPhysical, (uint64)PlatformMemoryStats.PeakUsedPhysical, (uint64)PlatformMemoryStats.UsedVirtual, (uint64)PlatformMemoryStats.PeakUsedVirtual); if (GWarn) { Prev->DumpAllocatorStats(*GWarn); } // let any registered handlers go FCoreDelegates::GetOutOfMemoryDelegate().Broadcast(); // ErrorMsg might be unrelated to OoM error in some cases as the code that calls OnOutOfMemory could have called other system functions that modified errno UE_LOGF(LogMemory, Fatal, "Ran out of memory allocating %llu bytes with alignment %u. Last error msg: %ls.", Size, Alignment, ErrorMsg); };
1450 Вызывает UE_CALL_ONCE(HandleOOM)
1451 Вызывает FPlatformProcess::SleepInfinite()
```

<a id="sym-1204406"></a>

## FUnixPlatformMemory::OnOutOfMemory::__anon4d8525400202

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 1409 · function

```
FUnixPlatformMemory::OnOutOfMemory::__anon4d8525400202()
```

Лямбда AST с фрагментами · строки 1409–1448

```
1408 Захват лямбды — [&]
1411 Записывает в OOMAllocationSize значение Size
1412 Записывает в OOMAllocationAlignment значение Alignment
1414 Записывает в bIsOOM значение true
1416 Объявляет — const int ErrorMsgSize = 256;
1417 Объявляет — TCHAR ErrorMsg[ErrorMsgSize];
1418 Вызывает FPlatformMisc::GetSystemErrorMessage(ErrorMsg, ErrorMsgSize, 0)
1420 Объявляет — FMalloc* Prev = UE::Private::GMalloc;
1421 Вызывает FPlatformMallocCrash::Get().SetAsGMalloc()
1423 Объявляет — FPlatformMemoryStats PlatformMemoryStats = FPlatformMemory::GetStats();
1425 Вызывает UE_LOG(LogMemory, Warning, TEXT("MemoryStats:")\ TEXT("\n\tAvailablePhysical %llu")\ TEXT("\n\t AvailableVirtual %llu")\ TEXT("\n\t     UsedPhysical %llu")\ TEXT("\n\t PeakUsedPhysical %llu")\ TEXT("\n\t      UsedVirtual %llu")\ TEXT("\n\t  PeakUsedVirtual %llu"), (uint64)PlatformMemoryStats.AvailablePhysical, (uint64)PlatformMemoryStats.AvailableVirtual, (uint64)PlatformMemoryStats.UsedPhysical, (uint64)PlatformMemoryStats.PeakUsedPhysical, (uint64)PlatformMemoryStats.UsedVirtual, (uint64)PlatformMemoryStats.PeakUsedVirtual)
1438 Если (GWarn)
1440   Вызывает Prev->DumpAllocatorStats(*GWarn)
1444 Вызывает FCoreDelegates::GetOutOfMemoryDelegate().Broadcast()
1447 Вызывает UE_LOGF(LogMemory, Fatal, "Ran out of memory allocating %llu bytes with alignment %u. Last error msg: %ls.", Size, Alignment, ErrorMsg)
```

<a id="sym-1204407"></a>

## LLMAlloc

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 1462 · function

```
void * LLMAlloc(size_t Size)
```

AST · строки 1462–1467

```
1464 Объявляет — void* Ptr = mmap(nullptr, Size, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON, -1, 0);
1466 Возвращает Ptr
```

<a id="sym-1204408"></a>

## LLMFree

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 1469 · function

```
void LLMFree(void * Addr,size_t Size)
```

AST · строки 1469–1477

```
1471 Если (Addr != nullptr && munmap(Addr, Size) != 0)
1473   Объявляет — const int ErrNo = errno;
1474   Вызывает UE_LOGF(LogHAL, Fatal, "munmap(addr=%p, len=%llu) failed with errno = %d (%ls)", Addr, Size, ErrNo, StringCast< TCHAR >(strerror(ErrNo)).Get())
```

<a id="sym-1204409"></a>

## FUnixPlatformMemory::GetLLMAllocFunctions

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 1481 · function

```
bool FUnixPlatformMemory::GetLLMAllocFunctions(void * (* & OutAllocFunction)(size_t),void (* & OutFreeFunction)(void *,size_t),int32 & OutAlignment)
```

AST · строки 1481–1491

```
1483 Ветка препроцессора — #if ENABLE_LOW_LEVEL_MEM_TRACKER
1484   Записывает в OutAllocFunction значение LLMAlloc
1485   Записывает в OutFreeFunction значение LLMFree
1486   Записывает в OutAlignment значение FPlatformMemory::GetConstants().PageSize
1487   Возвращает true
1488   Ветка препроцессора — #else
1489     Возвращает false
```

<a id="sym-1204410"></a>

## FUnixPlatformMemory::CanOverallocateVirtualMemory

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 1493 · function

```
bool FUnixPlatformMemory::CanOverallocateVirtualMemory()
```

AST · строки 1493–1497

```
1495 Объявляет — static int OvercommitPolicy = ReadOvercommitMode();
1496 Возвращает OvercommitPolicy != 2
```

<a id="sym-1204411"></a>

## FUnixPlatformMemory::IncSharedMemoryCOWBytes

Source/Runtime/Core/Private/Unix/UnixPlatformMemory.cpp, строка 1499 · function

```
void FUnixPlatformMemory::IncSharedMemoryCOWBytes(size_t Bytes)
```

Передаёт управление std::atomic_fetch_add с аргументами &GSharedMemoryCOWBytes, Bytes. Сам вызов записан как отдельная инструкция.

AST · строки 1499–1502

```
1501 Вызывает std::atomic_fetch_add(&GSharedMemoryCOWBytes, Bytes)
```

<a id="sym-1204412"></a>

## __anonbb7520530211::EmptyChildHandler

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 73 · function

```
void __anonbb7520530211::EmptyChildHandler(int32 Signal,siginfo_t * Info,void * Context)
```

AST · строки 73–75

```
74 Пустое тело функции.
```

<a id="sym-1204413"></a>

## __anonbb7520530211::InstallChildExitedSignalHanlder

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 80 · function

```
void __anonbb7520530211::InstallChildExitedSignalHanlder()
```

AST · строки 80–88

```
82 Объявляет — struct sigaction Action;
83 Вызывает FMemory::Memzero(Action)
84 Записывает в Action.sa_sigaction значение EmptyChildHandler
85 Вызывает sigfillset(&Action.sa_mask)
86 Записывает в Action.sa_flags значение SA_SIGINFO | SA_RESTART | SA_ONSTACK
87 Вызывает sigaction(SIGCHLD, &Action, nullptr)
```

<a id="sym-1204414"></a>

## FUnixPlatformMisc::NormalizePath

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 91 · function

```
void FUnixPlatformMisc::NormalizePath(FString & InPath)
```

AST · строки 91–98

```
94 Если (InPath.StartsWith(TEXT("~"), ESearchCase::CaseSensitive))
96   Записывает в InPath значение InPath.Replace(TEXT("~"), FPlatformProcess::UserHomeDir(), ESearchCase::CaseSensitive)
```

<a id="sym-1204415"></a>

## FUnixPlatformMisc::NormalizePath

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 100 · function

```
void FUnixPlatformMisc::NormalizePath(FStringBuilderBase & InPath)
```

AST · строки 100–107

```
103 Если (FStringView(InPath).StartsWith('~'))
105   Вызывает InPath.ReplaceAt(0, 1, FPlatformProcess::UserHomeDir())
```

<a id="sym-1204416"></a>

## UnixPlatForm_CheckIfKSMUsable

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 114 · function

```
void UnixPlatForm_CheckIfKSMUsable()
```

AST · строки 114–163

```
117 Если (GUseKSM)
119   Объявляет — int KSMRunEnabled = 0;
120   Если (FILE* KSMRunFile = fopen("/sys/kernel/mm/ksm/run", "r"))
122     Если (fscanf(KSMRunFile, "%d", &KSMRunEnabled) != 1)
124       Записывает в KSMRunEnabled значение 0
127     Вызывает fclose(KSMRunFile)
131   Объявляет — uint32_t PagesToScan = 0;
132   Если (FILE* KSMPagesToScanFile = fopen("/sys/kernel/mm/ksm/pages_to_scan", "r"))
134     Если (fscanf(KSMPagesToScanFile, "%u", &PagesToScan) != 1)
136       Записывает в PagesToScan значение 0
139     Вызывает fclose(KSMPagesToScanFile)
142   Если (!KSMRunEnabled)
144     Записывает в GUseKSM значение 0
145     Вызывает UE_LOGF(LogInit, Error, "Cannot run ksm when its disabled in the kernel. Please check /sys/kernel/mm/ksm/run")
147   Иначе
149     Если (PagesToScan <= 0)
151       Записывает в GUseKSM значение 0
152       Вызывает UE_LOGF(LogInit, Error, "KSM enabled but number of pages to be scanned is 0 which will implicitly disable KSM. Please check /sys/kernel/mm/ksm/pages_to_scan")
154     Иначе
156       Вызывает UE_LOGF(LogInit, Log, "KSM enabled. Number of pages to be scanned before ksmd goes to sleep: %u", PagesToScan)
162 Записывает в GKSMMergeAllPages значение GUseKSM && GKSMMergeAllPages
```

<a id="sym-1204417"></a>

## UnixPlatformStackWalk_PreloadModuleSymbolFile

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 170 · prototype

```
void UnixPlatformStackWalk_PreloadModuleSymbolFile()
```

Комментарий исходника

```
Function used to read and store the entire *.sym file associated with the main module in memory.
Helps greatly by reducing I/O during ensures/crashes. Only suggested when running a monolithic build
```

<a id="sym-1204418"></a>

## FUnixPlatformMisc::PlatformPreInit

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 172 · function

```
void FUnixPlatformMisc::PlatformPreInit()
```

AST · строки 172–177

```
174 Вызывает FGenericPlatformMisc::PlatformPreInit()
176 Вызывает UnixCrashReporterTracker::PreInit()
```

<a id="sym-1204419"></a>

## FUnixPlatformMisc::PlatformInit

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 179 · function

```
void FUnixPlatformMisc::PlatformInit()
```

AST · строки 179–252

```
182 Вызывает InstallChildExitedSignalHanlder()
185 Объявляет — bool bFirstInstance = FPlatformProcess::IsFirstInstance();
186 Объявляет — bool bIsNullRHI = !FApp::CanEverRender();
188 Объявляет — bool bPreloadedModuleSymbolFile = FParse::Param(FCommandLine::Get(), TEXT("preloadmodulesymbols"));
190 Вызывает UnixPlatForm_CheckIfKSMUsable()
192 Объявляет — FString GPUBrandInfo = GetPrimaryGPUBrand();
194 Вызывает UE_LOGF(LogInit, Log, "Unix hardware info:")
195 Вызывает UE_LOGF(LogInit, Log, " - we are %lsthe first instance of this executable", bFirstInstance ? TEXT("") : TEXT("not "))
196 Вызывает UE_LOGF(LogInit, Log, " - this process' id (pid) is %d, parent process' id (ppid) is %d", static_cast< int32 >(getpid()), static_cast< int32 >(getppid()))
197 Вызывает UE_LOGF(LogInit, Log, " - we are %lsrunning under debugger", IsDebuggerPresent() ? TEXT("") : TEXT("not "))
198 Вызывает UE_LOGF(LogInit, Log, " - machine network name is '%ls'", FPlatformProcess::ComputerName())
199 Вызывает UE_LOGF(LogInit, Log, " - user name is '%ls' (%ls)", FPlatformProcess::UserName(), FPlatformProcess::UserName(false))
200 Вызывает UE_LOGF(LogInit, Log, " - we're logged in %ls", FPlatformMisc::HasBeenStartedRemotely() ? TEXT("remotely") : TEXT("locally"))
201 Вызывает UE_LOGF(LogInit, Log, " - we're running %ls rendering", bIsNullRHI ? TEXT("without") : TEXT("with"))
202 Вызывает UE_LOGF(LogInit, Log, " - CPU: %ls '%ls' (signature: 0x%X)", *FPlatformMisc::GetCPUVendor(), *FPlatformMisc::GetCPUBrand(), FPlatformMisc::GetCPUInfo())
203 Вызывает UE_LOGF(LogInit, Log, " - Number of physical cores available for the process: %d", FPlatformMisc::NumberOfCores())
204 Вызывает UE_LOGF(LogInit, Log, " - Number of logical cores available for the process: %d", FPlatformMisc::NumberOfCoresIncludingHyperthreads())
206 Если (!GPUBrandInfo.IsEmpty())
208   Вызывает UE_LOGF(LogInit, Log, " - GPU Brand Info: %ls", *GPUBrandInfo)
211 Вызывает UE_LOGF(LogInit, Log, " - Memory allocator used: %ls", UE::Private::GMalloc->GetDescriptiveName())
212 Вызывает UE_LOGF(LogInit, Log, " - This is %ls build.", BuildSettings::IsLicenseeVersion() ? TEXT("a licensee") : TEXT("an internal"))
214 Вызывает FPlatformTime::PrintCalibrationLog()
216 Вызывает UE_LOGF(LogInit, Log, "Unix-specific commandline switches:")
217 Вызывает UE_LOGF(LogInit, Log, " -ansimalloc - use malloc()/free() from libc (useful for tools like valgrind and electric fence)")
218 Вызывает UE_LOGF(LogInit, Log, " -jemalloc - use jemalloc for all memory allocation")
219 Вызывает UE_LOGF(LogInit, Log, " -binnedmalloc - use binned malloc  for all memory allocation")
220 Вызывает UE_LOGF(LogInit, Log, " -filemapcachesize=NUMBER - set the size for case-sensitive file mapping cache")
221 Вызывает UE_LOGF(LogInit, Log, " -useksm - uses kernel same-page mapping (KSM) for mapped memory (%ls)", GUseKSM ? TEXT("ON") : TEXT("OFF"))
222 Вызывает UE_LOGF(LogInit, Log, " -ksmmergeall - marks all mmap'd memory pages suitable for KSM (%ls)", GKSMMergeAllPages ? TEXT("ON") : TEXT("OFF"))
223 Вызывает UE_LOGF(LogInit, Log, " -preloadmodulesymbols - Loads the main module symbols file into memory (%ls)", bPreloadedModuleSymbolFile ? TEXT("ON") : TEXT("OFF"))
224 Вызывает UE_LOGF(LogInit, Log, " -sigdfl=SIGNAL - Allows a specific signal to be set to its default handler rather then ignoring the signal")
225 Вызывает UE_LOGF(LogInit, Log, " -crashhandlerstacksize - Allows setting crash handler stack sizes (%lu)", GCrashHandlerStackSize)
226 Вызывает UE_LOGF(LogInit, Log, " -noexclusivelockonwrite - disables marking files created by the engine as exclusive locked while the engine has them opened")
229 Вызывает UE_LOGF(LogInit, Log, " -httpproxy=ADDRESS:PORT - redirects HTTP requests to a proxy (only supported if compiled with libcurl)")
230 Вызывает UE_LOGF(LogInit, Log, " -reuseconn - allow libcurl to reuse HTTP connections (only matters if compiled with libcurl)")
231 Вызывает UE_LOGF(LogInit, Log, " -virtmemkb=NUMBER - sets process virtual memory (address space) limit (overrides VirtualMemoryLimitInKB value from .ini)")
232 Вызывает UE_LOGF(LogInit, Log, " -allowsyscallfilterfile=PATH_TO_FILE - sets up a system call filter allow list. any invalid syscall in this list *will* cause a crash")
234 Если (bPreloadedModuleSymbolFile)
236   Вызывает UnixPlatformStackWalk_PreloadModuleSymbolFile()
239 Если (FPlatformMisc::HasBeenStartedRemotely() || FPlatformMisc::IsDebuggerPresent())
242   Вызывает setvbuf(stdout, NULL, _IONBF, 0)
247 Объявляет — extern uint8** GNameBlocksDebug;
248 Если (GNameBlocksDebug)
250   Вызывает UE_LOGF(LogInit, VeryVerbose, "GNameBlocksDebug Valid - %i", !!GNameBlocksDebug)
```

<a id="sym-1204420"></a>

## UnixPlatformStackWalk_UnloadPreloadedModuleSymbol

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 254 · prototype

```
void UnixPlatformStackWalk_UnloadPreloadedModuleSymbol()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 141](symbols-1205.md#sym-1204602)

<a id="sym-1204421"></a>

## FUnixPlatformMisc::PlatformTearDown

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 257 · function

```
void FUnixPlatformMisc::PlatformTearDown()
```

AST · строки 257–275

```
260 Если (GDeferedExitLogging)
262   Объявляет — uint8 OverriddenErrorLevel = 0;
263   Если (FPlatformMisc::HasOverriddenReturnCode(&OverriddenErrorLevel))
265     Вызывает UE_LOGF(LogCore, Log, "FUnixPlatformMisc::RequestExit(bForce=false, ReturnCode=%d)", OverriddenErrorLevel)
267   Иначе
269     Вызывает UE_LOGF(LogCore, Log, "FUnixPlatformMisc::RequestExit(false)")
273 Вызывает UnixPlatformStackWalk_UnloadPreloadedModuleSymbol()
274 Вызывает FPlatformProcess::CeaseBeingFirstInstance()
```

<a id="sym-1204422"></a>

## FUnixPlatformMisc::GetMaxPathLength

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 277 · function

```
int32 FUnixPlatformMisc::GetMaxPathLength()
```

AST · строки 277–280

```
279 Возвращает PATH_MAX
```

<a id="sym-1204423"></a>

## FUnixPlatformMisc::GetEnvironmentVariable

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 282 · function

```
FString FUnixPlatformMisc::GetEnvironmentVariable(const TCHAR * InVariableName)
```

AST · строки 282–295

```
284 Объявляет — FString VariableName = InVariableName;
285 Вызывает VariableName.ReplaceInline(TEXT("-"), TEXT("_"))
286 Объявляет — ANSICHAR *AnsiResult = secure_getenv(TCHAR_TO_ANSI(*VariableName));
287 Если (AnsiResult)
289   Возвращает UTF8_TO_TCHAR(AnsiResult)
291 Иначе
293   Возвращает FString()
```

<a id="sym-1204424"></a>

## FUnixPlatformMisc::SetEnvironmentVar

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 297 · function

```
void FUnixPlatformMisc::SetEnvironmentVar(const TCHAR * InVariableName,const TCHAR * Value)
```

AST · строки 297–309

```
299 Объявляет — FString VariableName = InVariableName;
300 Вызывает VariableName.ReplaceInline(TEXT("-"), TEXT("_"))
301 Если (Value == NULL || Value[0] == TEXT('\0'))
303   Вызывает unsetenv(TCHAR_TO_ANSI(*VariableName))
305 Иначе
307   Вызывает setenv(TCHAR_TO_ANSI(*VariableName), TCHAR_TO_ANSI(Value), 1)
```

<a id="sym-1204425"></a>

## FUnixPlatformMisc::LowLevelOutputDebugString

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 311 · function

```
void FUnixPlatformMisc::LowLevelOutputDebugString(const TCHAR * Message)
```

AST · строки 311–315

```
313 Операция — static_assert(PLATFORM_USE_LS_SPEC_FOR_WIDECHAR, "Check printf format");
314 Вызывает fprintf(stderr, "%s", TCHAR_TO_UTF8(Message))
```

<a id="sym-1204426"></a>

## FUnixPlatformMisc::RequestExit

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 321 · function

```
void FUnixPlatformMisc::RequestExit(bool Force,const TCHAR * CallSite)
```

AST с фрагментами · строки 321–377

```
323 Если (GEnteredSignalHandler)
326   Объявляет — const ANSICHAR ExitMsg[] = "FUnixPlatformMisc::RequestExit\n";
327   Вызывает write(STDOUT_FILENO, ExitMsg, sizeof(ExitMsg))
329   Записывает в GDeferedExitLogging значение 1
331 Иначе
333   Вызывает UE_LOGF(LogCore, Log, "FUnixPlatformMisc::RequestExit(%i, %ls)", Force, CallSite ? CallSite : TEXT("<NoCallSiteInfo>"))
337 Если (Force)
340   Если (!GEnteredSignalHandler && GLog)
342     Вызывает GLog->Flush()
348   Если (GHasOverriddenReturnCode)
350     Вызывает _exit(GOverriddenReturnCode)
352   Иначе
354     Вызывает _exit(1)
358 Если (GEnteredSignalHandler)
363   Ветка препроцессора — #if UE_SET_REQUEST_EXIT_ON_TICK_ONLY
364     Объявляет — extern bool GShouldRequestExit;
365     Записывает в GShouldRequestExit значение 1
366     Ветка препроцессора — #else
367       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS GIsRequestingExit = 1;
369       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
372 Иначе
375   Вызывает FGenericPlatformMisc::RequestExit(Force, CallSite)
```

<a id="sym-1204427"></a>

## FUnixPlatformMisc::RequestExitWithStatus

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 379 · function

```
void FUnixPlatformMisc::RequestExitWithStatus(bool Force,uint8 ReturnCode,const TCHAR * CallSite)
```

AST · строки 379–399

```
381 Если (GEnteredSignalHandler)
384   Объявляет — const ANSICHAR ExitMsg[] = "FUnixPlatformMisc::RequestExitWithStatus\n";
385   Вызывает write(STDOUT_FILENO, ExitMsg, sizeof(ExitMsg))
387   Записывает в GDeferedExitLogging значение 1
389 Иначе
391   Вызывает UE_LOGF(LogCore, Log, "FUnixPlatformMisc::RequestExit(bForce=%ls, ReturnCode=%d, CallSite=%ls)", Force ? TEXT("true") : TEXT("false"), ReturnCode, CallSite ? CallSite : TEXT("<NoCallSiteInfo>"))
395 Записывает в GOverriddenReturnCode значение ReturnCode
396 Записывает в GHasOverriddenReturnCode значение true
398 Возвращает FPlatformMisc::RequestExit(Force, CallSite)
```

<a id="sym-1204428"></a>

## FUnixPlatformMisc::HasOverriddenReturnCode

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 401 · function

```
bool FUnixPlatformMisc::HasOverriddenReturnCode(uint8 * OverriddenReturnCodeToUsePtr)
```

AST · строки 401–409

```
403 Если (GHasOverriddenReturnCode && OverriddenReturnCodeToUsePtr != nullptr)
405   Записывает в *OverriddenReturnCodeToUsePtr значение GOverriddenReturnCode
408 Возвращает GHasOverriddenReturnCode
```

<a id="sym-1204429"></a>

## __anonbb7520530311::GetKernelVersion

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 416 · function

```
FString __anonbb7520530311::GetKernelVersion()
```

AST · строки 416–426

```
418 Объявляет — struct utsname SysInfo;
420 Если (uname(&SysInfo) == 0)
422   Возвращает FString(SysInfo.release)
425 Возвращает FString()
```

<a id="sym-1204430"></a>

## __anonbb7520530311::IsRunningOnChromiumOS

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 428 · function

```
bool __anonbb7520530311::IsRunningOnChromiumOS()
```

AST · строки 428–447

```
430 Объявляет — bool bRet = false;
431 Объявляет — int SysVendorFile = open("/sys/class/dmi/id/sys_vendor", O_RDONLY);
433 Если (SysVendorFile >= 0)
435   Объявляет — char LineBuffer[128];
436   Объявляет — ssize_t Length = read(SysVendorFile, LineBuffer, sizeof(LineBuffer));
438   Если (Length > 0)
440     Записывает в bRet значение !FCStringAnsi::Strncmp(LineBuffer, "ChromiumOS", 10)
443   Вызывает close(SysVendorFile)
446 Возвращает bRet
```

<a id="sym-1204431"></a>

## __anonbb7520530311::ReadConfigurationFile

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 452 · function

```
TMap<FString,FString> __anonbb7520530311::ReadConfigurationFile(const TCHAR * Filename)
```

AST · строки 452–484

```
454 Объявляет — TMap<FString, FString> Contents;
455 Объявляет — TArray<FString> ConfigLines;
456 Если (FFileHelper::LoadANSITextFileToStrings(Filename, &IFileManager::Get(), ConfigLines))
458   Перебор — for (const FString& Line : ConfigLines)
460     Объявляет — FString CleanLine = Line.TrimStartAndEnd();
461     Объявляет — FString KeyString;
462     Объявляет — FString ValueString;
464     Если (!CleanLine.StartsWith("#"))
466       Если (CleanLine.Split(TEXT("="), &KeyString, &ValueString, ESearchCase::CaseSensitive))
468         Вызывает KeyString.TrimStartAndEndInline()
469         Вызывает ValueString.TrimStartAndEndInline()
470         Если (ValueString.Left(1) == TEXT("\""))
472           Вызывает ValueString.RightChopInline(1, EAllowShrinking::No)
474         Если (ValueString.Right(1) == TEXT("\""))
476           Вызывает ValueString.LeftChopInline(1, EAllowShrinking::No)
478         Вызывает Contents.Add(KeyString, ValueString)
483 Возвращает Contents
```

<a id="sym-1204432"></a>

## FUnixPlatformMisc::GetOSVersions

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 487 · function

```
void FUnixPlatformMisc::GetOSVersions(FString & out_OSVersionLabel,FString & out_OSSubVersionLabel)
```

AST · строки 487–530

```
490 Записывает в out_OSVersionLabel значение FString("GenericLinuxVersion")
492 Записывает в out_OSSubVersionLabel значение GetKernelVersion()
495 Объявляет — TMap<FString, FString> OsInfo = ReadConfigurationFile(TEXT("/etc/os-release"));
496 Если (OsInfo.Num() > 0)
498   Объявляет — FString* VersionAddress = OsInfo.Find(TEXT("PRETTY_NAME"));
499   Если (VersionAddress)
501     Объявляет — FString* VersionNameAddress = nullptr;
502     Если (VersionAddress->Equals(TEXT("Linux")))
504       Записывает в VersionNameAddress значение OsInfo.Find(TEXT("NAME"))
505       Если (VersionNameAddress != nullptr)
507         Записывает в VersionAddress значение VersionNameAddress
511     Записывает в out_OSVersionLabel значение FString(*VersionAddress)
514 Иначе
516   Объявляет — TArray <FString> RedHatRelease;
517   Если (FFileHelper::LoadANSITextFileToStrings(TEXT("/etc/redhat-release"), &IFileManager::Get(), RedHatRelease))
519     Если (RedHatRelease.IsValidIndex(0))
521       Записывает в out_OSVersionLabel значение RedHatRelease[0]
526 Если (IsRunningOnChromiumOS())
528   Обновляет out_OSVersionLabel операцией += с TEXT(" ChromiumOS")
```

<a id="sym-1204433"></a>

## FUnixPlatformMisc::GetOSVersion

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 533 · function

```
UE_AUTORTFM_ALWAYS_OPEN FString FUnixPlatformMisc::GetOSVersion()
```

AST · строки 533–571

```
535 Объявляет — TMap<FString, FString> OsInfo = ReadConfigurationFile(TEXT("/etc/os-release"));
536 Если (OsInfo.Num() > 0)
538   Объявляет — FString Version;
539   Объявляет — FString* IDAddress = OsInfo.Find(TEXT("ID"));
540   Если (IDAddress != nullptr)
542     Записывает в Version значение FString(*IDAddress)
545   Записывает в IDAddress значение OsInfo.Find(TEXT("VERSION_ID"))
546   Если (IDAddress != nullptr)
548     Обновляет Version операцией += с FString(*IDAddress)
550   Иначе
552     Обновляет Version операцией += с GetKernelVersion()
555   Если (!Version.IsEmpty())
557     Возвращает Version
561 Объявляет — TArray<FString> RedHatRelease;
562 Если (FFileHelper::LoadANSITextFileToStrings(TEXT("/etc/redhat-release"), &IFileManager::Get(), RedHatRelease))
564   Если (RedHatRelease.IsValidIndex(0))
566     Возвращает RedHatRelease[0]
570 Возвращает GetKernelVersion()
```

<a id="sym-1204434"></a>

## FUnixPlatformMisc::GetSystemErrorMessage

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 573 · function

```
const TCHAR * FUnixPlatformMisc::GetSystemErrorMessage(TCHAR * OutBuffer,int32 BufferCount,int32 Error)
```

AST · строки 573–585

```
575 Вызывает check(OutBuffer && BufferCount)
576 Если (Error == 0)
578   Записывает в Error значение errno
581 Объявляет — FString Message = FString::Printf(TEXT("errno=%d (%s)"), Error, UTF8_TO_TCHAR(strerror(Error)));
582 Вызывает FCString::Strncpy(OutBuffer, *Message, BufferCount)
584 Возвращает OutBuffer
```

<a id="sym-1204435"></a>

## FUnixPlatformMisc::GetLastError

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 587 · function

```
uint32 FUnixPlatformMisc::GetLastError()
```

AST · строки 587–590

```
589 Возвращает (uint32)errno
```

<a id="sym-1204436"></a>

## FUnixPlatformMisc::MessageBoxExt

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 594 · function

```
EAppReturnType::Type FUnixPlatformMisc::MessageBoxExt(EAppMsgType::Type MsgType,const TCHAR * Text,const TCHAR * Caption)
```

AST · строки 594–604

```
596 Если (MessageBoxExtCallback)
598   Возвращает MessageBoxExtCallback(MsgType, Text, Caption)
600 Иначе
602   Возвращает FGenericPlatformMisc::MessageBoxExt(MsgType, Text, Caption)
```

<a id="sym-1204437"></a>

## FUnixPlatformMisc::NumberOfCores

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 606 · function

```
int32 FUnixPlatformMisc::NumberOfCores()
```

AST · строки 606–717

```
610 Объявляет — static int32 NumberOfCores = 0;
611 Если (NumberOfCores == 0)
613   Если (FParse::Param(FCommandLine::Get(), TEXT("usehyperthreading")))
615     Записывает в NumberOfCores значение NumberOfCoresIncludingHyperthreads()
617   Иначе
619     Объявляет — cpu_set_t AvailableCpusMask;
620     Вызывает CPU_ZERO(&AvailableCpusMask)
622     Если (0 != sched_getaffinity(0, sizeof(AvailableCpusMask), &AvailableCpusMask))
624       Записывает в NumberOfCores значение 1
626     Иначе
628       Объявляет — char FileNameBuffer[1024];
629       Объявляет — struct CpuInfo { int Core; int Package; } CpuInfos[CPU_SETSIZE];
636       Вызывает FMemory::Memzero(CpuInfos)
637       Объявляет — int MaxCoreId = 0;
638       Объявляет — int MaxPackageId = 0;
639       Объявляет — int NumCpusAvailable = 0;
641       Цикл — for(int32 CpuIdx = 0; CpuIdx < CPU_SETSIZE; ++CpuIdx)
643         Если (CPU_ISSET(CpuIdx, &AvailableCpusMask))
645           Операция — ++NumCpusAvailable
647           Вызывает sprintf(FileNameBuffer, "/sys/devices/system/cpu/cpu%d/topology/core_id", CpuIdx)
649           Если (FILE* CoreIdFile = fopen(FileNameBuffer, "r"))
651             Если (1 != fscanf(CoreIdFile, "%d", &CpuInfos[CpuIdx].Core))
653               Записывает в CpuInfos[CpuIdx].Core значение 0
655             Вызывает fclose(CoreIdFile)
658           Вызывает sprintf(FileNameBuffer, "/sys/devices/system/cpu/cpu%d/topology/physical_package_id", CpuIdx)
660           Если (FILE* PackageIdFile = fopen(FileNameBuffer, "r"))
663             Если (1 != fscanf(PackageIdFile, "%d", &CpuInfos[CpuIdx].Package) || CpuInfos[CpuIdx].Package < 0)
665               Записывает в CpuInfos[CpuIdx].Package значение CpuInfos[CpuIdx].Core
667             Вызывает fclose(PackageIdFile)
670           Записывает в MaxCoreId значение FMath::Max(MaxCoreId, CpuInfos[CpuIdx].Core)
671           Записывает в MaxPackageId значение FMath::Max(MaxPackageId, CpuInfos[CpuIdx].Package)
675       Объявляет — int NumCores = MaxCoreId + 1;
676       Объявляет — int NumPackages = MaxPackageId + 1;
677       Объявляет — int NumPairs = NumPackages * NumCores;
681       Если (2 * NumCores < NumCpusAvailable)
683         Записывает в NumberOfCores значение NumCpusAvailable
685       Иначе
687         Объявляет — unsigned char * Pairs = reinterpret_cast<unsigned char *>(FMemory_Alloca(NumPairs * sizeof(unsigned char)));
688         Вызывает FMemory::Memzero(Pairs, NumPairs * sizeof(unsigned char))
690         Цикл — for (int32 CpuIdx = 0; CpuIdx < CPU_SETSIZE; ++CpuIdx)
692           Если (CPU_ISSET(CpuIdx, &AvailableCpusMask))
694             Записывает в Pairs[CpuInfos[CpuIdx].Package * NumCores + CpuInfos[CpuIdx].Core] значение 1
698         Цикл — for (int32 Idx = 0; Idx < NumPairs; ++Idx)
700           Обновляет NumberOfCores операцией += с Pairs[Idx]
706   Объявляет — int32 LimitCount = 32768;
707   Если (FCommandLine::IsInitialized() && FParse::Value(FCommandLine::Get(), TEXT("-corelimit="), LimitCount))
709     Записывает в NumberOfCores значение FMath::Min(NumberOfCores, LimitCount)
713   Записывает в NumberOfCores значение FMath::Max(1, NumberOfCores)
716 Возвращает NumberOfCores
```

<a id="sym-1204438"></a>

## FUnixPlatformMisc::NumberOfCoresIncludingHyperthreads

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 719 · function

```
int32 FUnixPlatformMisc::NumberOfCoresIncludingHyperthreads()
```

AST · строки 719–746

```
723 Объявляет — static int32 NumCoreIds = 0;
724 Если (NumCoreIds == 0)
726   Объявляет — cpu_set_t AvailableCpusMask;
727   Вызывает CPU_ZERO(&AvailableCpusMask)
729   Если (0 != sched_getaffinity(0, sizeof(AvailableCpusMask), &AvailableCpusMask))
731     Записывает в NumCoreIds значение 1
733   Иначе
735     Записывает в NumCoreIds значение CPU_COUNT(&AvailableCpusMask)
738   Объявляет — int32 LimitCount = 32768;
739   Если (FCommandLine::IsInitialized() && FParse::Value(FCommandLine::Get(), TEXT("-corelimit="), LimitCount))
741     Записывает в NumCoreIds значение FMath::Min(NumCoreIds, LimitCount)
745 Возвращает NumCoreIds
```

<a id="sym-1204439"></a>

## FUnixPlatformMisc::GetNullRHIShaderFormat

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 748 · function

```
const TCHAR * FUnixPlatformMisc::GetNullRHIShaderFormat()
```

AST · строки 748–775

```
750 Если (FParse::Param(FCommandLine::Get(), TEXT("sm5")))
752   Возвращает TEXT("SF_VULKAN_SM5")
754 Иначе
754   Если (FParse::Param(FCommandLine::Get(), TEXT("sm6")))
756     Возвращает TEXT("SF_VULKAN_SM6")
758   Иначе
761     Объявляет — TArray<FString> TargetedShaderFormats;
762     Вызывает GConfig->GetArray(TEXT("/Script/LinuxTargetPlatform.LinuxTargetSettings"), TEXT("TargetedRHIs"), TargetedShaderFormats, GEngineIni)
763     Если (TargetedShaderFormats.Contains(TEXT("SF_VULKAN_SM6")))
765       Возвращает TEXT("SF_VULKAN_SM6")
767     Если (TargetedShaderFormats.Contains(TEXT("SF_VULKAN_SM5")))
769       Возвращает TEXT("SF_VULKAN_SM5")
774 Возвращает TEXT("SF_VULKAN_SM6")
```

<a id="sym-1204440"></a>

## FPlatformProcCPUInfo::IsValid

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 799 · function

```
bool FPlatformProcCPUInfo::IsValid()
```

AST · строки 799–799

```
799 Возвращает (GIsValid == 1)
```

<a id="sym-1204441"></a>

## FPlatformProcCPUInfo::GetCPUBrand

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 801 · function

```
FString FPlatformProcCPUInfo::GetCPUBrand()
```

AST · строки 801–801

```
801 Вызывает ParseCPUInfoFile()
801 Возвращает GCPUBrand
```

<a id="sym-1204442"></a>

## FPlatformProcCPUInfo::GetCPUVendor

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 802 · function

```
FString FPlatformProcCPUInfo::GetCPUVendor()
```

AST · строки 802–802

```
802 Вызывает ParseCPUInfoFile()
802 Возвращает GCPUVendor
```

<a id="sym-1204443"></a>

## FPlatformProcCPUInfo::GetCPUChipset

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 803 · function

```
FString FPlatformProcCPUInfo::GetCPUChipset()
```

AST · строки 803–803

```
803 Вызывает ParseCPUInfoFile()
803 Возвращает GCPUChipset
```

<a id="sym-1204444"></a>

## FPlatformProcCPUInfo::GetCPUModelID

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 804 · function

```
uint32 FPlatformProcCPUInfo::GetCPUModelID()
```

AST · строки 804–804

```
804 Вызывает ParseCPUInfoFile()
804 Возвращает GCPUModelID
```

<a id="sym-1204445"></a>

## FPlatformProcCPUInfo::GetCPUMicrocodeRevision

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 805 · function

```
uint32 FPlatformProcCPUInfo::GetCPUMicrocodeRevision()
```

AST · строки 805–805

```
805 Вызывает ParseCPUInfoFile()
805 Возвращает GCPUMicrocodeRevision
```

<a id="sym-1204446"></a>

## FPlatformProcCPUInfo::ParseCPUInfoFile

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 809 · prototype

```
bool FPlatformProcCPUInfo::ParseCPUInfoFile()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204455)

<a id="sym-1204447"></a>

## FPlatformProcCPUInfo::ParseCPUInfoEntries

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 810 · prototype

```
bool FPlatformProcCPUInfo::ParseCPUInfoEntries(const ANSICHAR * Filename,TArray<FString> & CPUInfoValues)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204454)

<a id="sym-1204448"></a>

## FPlatformProcCPUInfo::GetTokenValue

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 811 · prototype

```
FString FPlatformProcCPUInfo::GetTokenValue(const ANSICHAR * LineBuffer,const ANSICHAR * Token)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204453)

<a id="sym-1204449"></a>

## FPlatformProcCPUInfo::GetArmCPUImplementerStr

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 814 · prototype

```
FString FPlatformProcCPUInfo::GetArmCPUImplementerStr(uint32 CPUImplementer)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204451)

<a id="sym-1204450"></a>

## FPlatformProcCPUInfo::GetArmCPUPartStr

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 815 · prototype

```
FString FPlatformProcCPUInfo::GetArmCPUPartStr(uint32 CPUImplementer,uint32 CPUPart)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204452)

<a id="sym-1204451"></a>

## FPlatformProcCPUInfo::GetArmCPUImplementerStr

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 850 · function

```
FString FPlatformProcCPUInfo::GetArmCPUImplementerStr(uint32 CPUImplementer)
```

AST · строки 850–876

```
852 Выбор ветви — switch (CPUImplementer)
854   Ветка 0x41
854     Возвращает TEXT( "ARM" )
855   Ветка 0x42
855     Возвращает TEXT( "Broadcom" )
856   Ветка 0x43
856     Возвращает TEXT( "Cavium" )
857   Ветка 0x44
857     Возвращает TEXT( "DEC" )
858   Ветка 0x46
858     Возвращает TEXT( "Fujitsu" )
859   Ветка 0x48
859     Возвращает TEXT( "HiSilicon" )
860   Ветка 0x49
860     Возвращает TEXT( "Infineon" )
861   Ветка 0x4d
861     Возвращает TEXT( "Motorola" )
862   Ветка 0x4e
862     Возвращает TEXT( "NVIDIA" )
863   Ветка 0x50
863     Возвращает TEXT( "AppliedMicro" )
864   Ветка 0x51
864     Возвращает TEXT( "Qualcomm" )
865   Ветка 0x53
865     Возвращает TEXT( "Samsung" )
866   Ветка 0x54
866     Возвращает TEXT( "Texas Instruments" )
867   Ветка 0x56
867     Возвращает TEXT( "Marvell" )
868   Ветка 0x61
868     Возвращает TEXT( "Apple" )
869   Ветка 0x66
869     Возвращает TEXT( "Faraday" )
870   Ветка 0x68
870     Возвращает TEXT( "HXT" )
871   Ветка 0x69
871     Возвращает TEXT( "Intel" )
872   Ветка 0xc0
872     Возвращает TEXT( "Ampere Computing" )
875 Возвращает FString::Printf(TEXT("CPUImplementer_0x%x"), CPUImplementer)
```

<a id="sym-1204452"></a>

## FPlatformProcCPUInfo::GetArmCPUPartStr

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 878 · function

```
FString FPlatformProcCPUInfo::GetArmCPUPartStr(uint32 CPUImplementer,uint32 CPUPart)
```

AST · строки 878–931

```
880 Операция — #define ARM64_CPU_MODEL(_implementer, _part) (((_part) << 8) | (_implementer))
882 Выбор ветви — switch (ARM64_CPU_MODEL(CPUImplementer, CPUPart))
885   Ветка ARM64_CPU_MODEL(0x41, 0xd02)
885     Возвращает TEXT( "Cortex-A34" )
886   Ветка ARM64_CPU_MODEL(0x41, 0xd03)
886     Возвращает TEXT( "Cortex-A53" )
887   Ветка ARM64_CPU_MODEL(0x41, 0xd04)
887     Возвращает TEXT( "Cortex-A35" )
888   Ветка ARM64_CPU_MODEL(0x41, 0xd05)
888     Возвращает TEXT( "Cortex-A55" )
889   Ветка ARM64_CPU_MODEL(0x41, 0xd06)
889     Возвращает TEXT( "Cortex-A65" )
890   Ветка ARM64_CPU_MODEL(0x41, 0xd07)
890     Возвращает TEXT( "Cortex-A57" )
891   Ветка ARM64_CPU_MODEL(0x41, 0xd08)
891     Возвращает TEXT( "Cortex-A72" )
892   Ветка ARM64_CPU_MODEL(0x41, 0xd09)
892     Возвращает TEXT( "Cortex-A73" )
893   Ветка ARM64_CPU_MODEL(0x41, 0xd0a)
893     Возвращает TEXT( "Cortex-A75" )
894   Ветка ARM64_CPU_MODEL(0x41, 0xd0b)
894     Возвращает TEXT( "Cortex-A76" )
895   Ветка ARM64_CPU_MODEL(0x41, 0xd0c)
895     Возвращает TEXT( "Neoverse N1" )
896   Ветка ARM64_CPU_MODEL(0x41, 0xd0d)
896     Возвращает TEXT( "Cortex-A77" )
897   Ветка ARM64_CPU_MODEL(0x41, 0xd0e)
897     Возвращает TEXT( "Cortex-A76AE" )
898   Ветка ARM64_CPU_MODEL(0x41, 0xd40)
898     Возвращает TEXT( "Neoverse V1" )
899   Ветка ARM64_CPU_MODEL(0x41, 0xd41)
899     Возвращает TEXT( "Cortex-A78" )
900   Ветка ARM64_CPU_MODEL(0x41, 0xd42)
900     Возвращает TEXT( "Cortex-A78AE" )
901   Ветка ARM64_CPU_MODEL(0x41, 0xd43)
901     Возвращает TEXT( "Cortex-A65AE" )
902   Ветка ARM64_CPU_MODEL(0x41, 0xd44)
902     Возвращает TEXT( "Cortex-X1" )
903   Ветка ARM64_CPU_MODEL(0x41, 0xd46)
903     Возвращает TEXT( "Cortex-A510" )
904   Ветка ARM64_CPU_MODEL(0x41, 0xd47)
904     Возвращает TEXT( "Cortex-A710" )
905   Ветка ARM64_CPU_MODEL(0x41, 0xd48)
905     Возвращает TEXT( "Cortex-X2" )
906   Ветка ARM64_CPU_MODEL(0x41, 0xd49)
906     Возвращает TEXT( "Neoverse N2" )
907   Ветка ARM64_CPU_MODEL(0x41, 0xd4a)
907     Возвращает TEXT( "Neoverse E1" )
908   Ветка ARM64_CPU_MODEL(0x41, 0xd4b)
908     Возвращает TEXT( "Cortex-A78C" )
910   Ветка ARM64_CPU_MODEL(0x43, 0x0a0)
910     Возвращает TEXT( "ThunderX" )
911   Ветка ARM64_CPU_MODEL(0x43, 0x0a1)
911     Возвращает TEXT( "ThunderX T88" )
912   Ветка ARM64_CPU_MODEL(0x43, 0x0a2)
912     Возвращает TEXT( "ThunderX T81" )
913   Ветка ARM64_CPU_MODEL(0x43, 0x0a3)
913     Возвращает TEXT( "ThunderX T83" )
914   Ветка ARM64_CPU_MODEL(0x43, 0x0af)
914     Возвращает TEXT( "ThunderX2 T99" )
915   Ветка ARM64_CPU_MODEL(0x43, 0x0b0)
915     Возвращает TEXT( "Octeon TX2" )
916   Ветка ARM64_CPU_MODEL(0x43, 0x0b1)
916     Возвращает TEXT( "Octeon TX2 T98" )
917   Ветка ARM64_CPU_MODEL(0x43, 0x0b2)
917     Возвращает TEXT( "Octeon TX2 T96" )
918   Ветка ARM64_CPU_MODEL(0x43, 0x0b3)
918     Возвращает TEXT( "Octeon TX2 F95" )
919   Ветка ARM64_CPU_MODEL(0x43, 0x0b4)
919     Возвращает TEXT( "Octeon TX2 F95N" )
920   Ветка ARM64_CPU_MODEL(0x43, 0x0b5)
920     Возвращает TEXT( "Octeon TX2 F95MM" )
921   Ветка ARM64_CPU_MODEL(0x43, 0x0b8)
921     Возвращает TEXT( "ThunderX3 T110" )
923   Ветка ARM64_CPU_MODEL(0x4e, 0x000)
923     Возвращает TEXT( "Denver" )
924   Ветка ARM64_CPU_MODEL(0x4e, 0x003)
924     Возвращает TEXT( "Denver 2" )
925   Ветка ARM64_CPU_MODEL(0x4e, 0x004)
925     Возвращает TEXT( "Carmel" )
927   Ветка ARM64_CPU_MODEL(0x50, 0x000)
927     Возвращает TEXT( "X-Gene" )
930 Возвращает FString::Printf(TEXT("CPUPart_0x%x"), CPUPart)
```

<a id="sym-1204453"></a>

## FPlatformProcCPUInfo::GetTokenValue

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 935 · function

```
FString FPlatformProcCPUInfo::GetTokenValue(const ANSICHAR * LineBuffer,const ANSICHAR * Token)
```

AST · строки 935–953

```
937 Объявляет — uint32 TokenLen = FCStringAnsi::Strlen(Token);
940 Если (!FCStringAnsi::Strncmp(LineBuffer, Token, TokenLen))
942   Объявляет — const ANSICHAR *Separator = FCStringAnsi::Strchr(LineBuffer + TokenLen, ':');
944   Если (Separator)
946     Объявляет — FString Value = UTF8_TO_TCHAR(Separator + 1);
948     Возвращает Value.TrimStartAndEnd()
952 Возвращает TEXT("")
```

<a id="sym-1204454"></a>

## FPlatformProcCPUInfo::ParseCPUInfoEntries

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 955 · function

```
bool FPlatformProcCPUInfo::ParseCPUInfoEntries(const ANSICHAR * Filename,TArray<FString> & CPUInfoValues)
```

AST с фрагментами · строки 955–1009

```
957 Объявляет — static const ANSICHAR *TokenStrings[] = { #define _XTAG( _x, _y ) _y CPUINFO_TOKENS #undef _XTAG };
964 Вызывает CPUInfoValues.Empty()
965 Вызывает CPUInfoValues.SetNumZeroed(TokensMax)
967 Объявляет — uint32 Count = 0;
968 Объявляет — FILE* FsFile = fopen(Filename, "r");
969 Если (!FsFile)
971   Объявляет — int ErrNo = errno;
972   Вызывает UE_LOGF(LogCore, Warning, "Unable to fopen('%ls'): errno=%d (%ls)", UTF8_TO_TCHAR(Filename), ErrNo, UTF8_TO_TCHAR(strerror(ErrNo)))
975 Иначе
977   Цикл — for (;;)
980     Объявляет — ANSICHAR LineBuffer[256] = { 0 };
981     Объявляет — ANSICHAR *Line = fgets(LineBuffer, sizeof(LineBuffer), FsFile);
983     Если (Line == nullptr)
985       Выходит из ближайшего цикла или switch — break;
989     Цикл — for (int i = 0; i < TokensMax; i++)
991       Если (CPUInfoValues[i].IsEmpty())
993         Объявляет — FString Token = GetTokenValue(LineBuffer, TokenStrings[i]);
995         Если (!Token.IsEmpty())
997           Записывает в CPUInfoValues[i] значение Token
998           Операция — Count++
999           Выходит из ближайшего цикла или switch — break;
1005   Вызывает fclose(FsFile)
1008 Возвращает (Count > 0)
```

<a id="sym-1204455"></a>

## FPlatformProcCPUInfo::ParseCPUInfoFile

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 1011 · function

```
bool FPlatformProcCPUInfo::ParseCPUInfoFile()
```

AST с фрагментами · строки 1011–1148

```
1013 Если (GIsValid != -1)
1015   Возвращает IsValid()
1018 Объявляет — TArray<FString> CPUInfoValues;
1020 Если (ParseCPUInfoEntries("/proc/cpuinfo", CPUInfoValues))
1022   Объявляет — const FString& strModel = CPUInfoValues[TokenModel];
1023   Объявляет — const FString& strHardware = CPUInfoValues[TokenHardware];
1024   Объявляет — const FString& strModelName = CPUInfoValues[TokenModelName];
1025   Объявляет — const FString& strProcessor = CPUInfoValues[TokenProcessor];
1026   Объявляет — const FString& strVendorID = CPUInfoValues[TokenVendorID];
1028   Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY
1029     Объявляет — const FString& strCPUimplementer = CPUInfoValues[TokenCPUimplementer];
1030     Объявляет — const FString& strCPUpart = CPUInfoValues[TokenCPUpart];
1031     Объявляет — const FString& strCPUrevision = CPUInfoValues[TokenCPUrevision];
1033     Если (!strCPUimplementer.IsEmpty())
1036       Объявляет — uint32 CPUImplementer = FCString::Strtoui64(*strCPUimplementer, nullptr, 16);
1037       Объявляет — FString CPUImplementerStr = GetArmCPUImplementerStr(CPUImplementer);
1039       Записывает в GCPUVendor значение CPUImplementerStr
1041       Если (!strCPUpart.IsEmpty())
1044         Объявляет — uint32 CPUPart = FCString::Strtoui64(*strCPUpart, nullptr, 16);
1046         Записывает в GCPUChipset значение GetArmCPUPartStr(CPUImplementer, CPUPart)
1049         Если (!strCPUrevision.IsEmpty())
1051           Обновляет GCPUChipset операцией += с TEXT(" rev") + strCPUrevision
1055     Фрагмент с неоднозначным синтаксисом — else
1059   Записывает в GCPUVendor значение strVendorID
1062   Если (!strModel.IsEmpty())
1066     Записывает в GCPUBrand значение strModel
1068   Иначе
1071     Если (!strHardware.IsEmpty())
1073       Записывает в GCPUBrand значение strHardware
1076     Если (!strModelName.IsEmpty())
1079       Объявляет — FString Sep = !GCPUBrand.IsEmpty() ? TEXT(" - ") : TEXT("");
1080       Обновляет GCPUBrand операцией += с Sep + strModelName
1082     Иначе
1082       Если (!strProcessor.IsEmpty())
1085         Объявляет — FString Sep = !GCPUBrand.IsEmpty() ? TEXT(" - ") : TEXT("");
1086         Обновляет GCPUBrand операцией += с Sep + strProcessor
1090   Если (GCPUBrand.IsEmpty())
1093     Записывает в GCPUBrand значение GCPUChipset
1098   Объявляет — const FString& strFamily = CPUInfoValues[TokenCPUfamily];
1099   Объявляет — const FString& strCpuModel = CPUInfoValues[TokenCPUmodel];
1100   Объявляет — const FString& strStepping = CPUInfoValues[TokenCPUstepping];
1101   Если (!strFamily.IsEmpty() && !strCpuModel.IsEmpty() && !strStepping.IsEmpty())
1103     Объявляет — uint32 FamilyID = FCString::Atoi(*strFamily);
1104     Объявляет — uint32 ModelID = FCString::Atoi(*strCpuModel);
1105     Объявляет — uint32 SteppingID = FCString::Atoi(*strStepping);
1107     Записывает в GCPUModelID значение (FamilyID << 12) | (ModelID << 4) | SteppingID
1112   Объявляет — const FString& strMicrocode = CPUInfoValues[TokenCPUmicrocode];
1113   Если (strMicrocode.StartsWith(TEXT("0x")))
1115     Объявляет — TCHAR* endPtr;
1116     Записывает в GCPUMicrocodeRevision значение FCString::Strtoi(*strMicrocode + 2, &endPtr, 16)
1117     Если (*endPtr != 0)
1119       Записывает в GCPUMicrocodeRevision значение 0
1125   Записывает в GIsValid значение GCPUVendor.IsEmpty() ? 0 : 1
1127 Иначе
1130   Записывает в GIsValid значение 0
1134 Если (GCPUBrand.IsEmpty())
1136   Записывает в GCPUBrand значение TEXT("UnknownCPUBrand")
1138 Если (GCPUVendor.IsEmpty())
1140   Записывает в GCPUVendor значение TEXT("UnknownCPUVendor")
1142 Если (GCPUChipset.IsEmpty())
1144   Записывает в GCPUChipset значение TEXT("Unknown")
1147 Возвращает IsValid()
```

<a id="sym-1204456"></a>

## FUnixPlatformMisc::HasCPUIDInstruction

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 1150 · function

```
bool FUnixPlatformMisc::HasCPUIDInstruction()
```

AST · строки 1150–1157

```
1152 Ветка препроцессора — #if PLATFORM_HAS_CPUID
1153   Возвращает __get_cpuid_max(0, 0) != 0
1154   Ветка препроцессора — #else
1155     Возвращает false
```

<a id="sym-1204457"></a>

## FUnixPlatformMisc::GetCPUVendor

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 1159 · function

```
FString FUnixPlatformMisc::GetCPUVendor()
```

AST · строки 1159–1192

```
1161 Ветка препроцессора — #if PLATFORM_HAS_CPUID
1162   Объявляет — static TCHAR Result[13] = TEXT("NonX86Vendor");
1163   Объявляет — static bool bHaveResult = false;
1165   Если (!bHaveResult)
1167     Объявляет — union { char Buffer[12 + 1]; struct { int dw0; int dw1; int dw2; } Dw; } VendorResult;
1178     Объявляет — int Dummy;
1179     Вызывает __cpuid(0, Dummy, VendorResult.Dw.dw0, VendorResult.Dw.dw2, VendorResult.Dw.dw1)
1181     Записывает в VendorResult.Buffer[12] значение 0
1183     Вызывает FCString::Strncpy(Result, UTF8_TO_TCHAR(VendorResult.Buffer), UE_ARRAY_COUNT(Result))
1185     Записывает в bHaveResult значение true
1188   Возвращает FString(Result)
1189   Ветка препроцессора — #else
1190     Возвращает FPlatformProcCPUInfo::GetCPUVendor()
```

<a id="sym-1204458"></a>

## FUnixPlatformMisc::GetCPUInfo

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 1194 · function

```
uint32 FUnixPlatformMisc::GetCPUInfo()
```

AST · строки 1194–1210

```
1196 Объявляет — static uint32 Info = 0;
1197 Объявляет — static bool bHaveResult = false;
1199 Если (!bHaveResult)
1201   Ветка препроцессора — #if PLATFORM_HAS_CPUID
1202     Объявляет — int Dummy[3];
1203     Вызывает __cpuid(1, Info, Dummy[0], Dummy[1], Dummy[2])
1206   Записывает в bHaveResult значение true
1209 Возвращает Info
```

<a id="sym-1204459"></a>

## FUnixPlatformMisc::GetCPUBrand

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 1212 · function

```
FString FUnixPlatformMisc::GetCPUBrand()
```

AST · строки 1212–1248

```
1214 Ветка препроцессора — #if PLATFORM_HAS_CPUID
1215   Объявляет — static FString Result = "NonX86CPUBrand";
1216   Объявляет — static bool bHaveResult = false;
1218   Если (!bHaveResult)
1221     Объявляет — ANSICHAR BrandString[0x40] = { 0 };
1222     Объявляет — int32 CPUInfo[4] = { -1 };
1223     Объявляет — const SIZE_T CPUInfoSize = sizeof(CPUInfo);
1225     Вызывает __cpuid(0x80000000, CPUInfo[0], CPUInfo[1], CPUInfo[2], CPUInfo[3])
1226     Объявляет — const uint32 MaxExtIDs = CPUInfo[0];
1228     Если (MaxExtIDs >= 0x80000004)
1230       Объявляет — const uint32 FirstBrandString = 0x80000002;
1231       Объявляет — const uint32 NumBrandStrings = 3;
1232       Цикл — for (uint32 Index = 0; Index < NumBrandStrings; ++Index)
1234         Вызывает __cpuid(FirstBrandString + Index, CPUInfo[0], CPUInfo[1], CPUInfo[2], CPUInfo[3])
1235         Вызывает FPlatformMemory::Memcpy(BrandString + CPUInfoSize * Index, CPUInfo, CPUInfoSize)
1239     Записывает в Result значение UTF8_TO_TCHAR(BrandString)
1240     Вызывает Result.TrimStartAndEndInline()
1241     Записывает в bHaveResult значение true
1244   Возвращает Result
1245   Ветка препроцессора — #else
1246     Возвращает FPlatformProcCPUInfo::GetCPUBrand()
```

<a id="sym-1204460"></a>

## FUnixPlatformMisc::GetCPUModelID

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 1250 · function

```
uint32 FUnixPlatformMisc::GetCPUModelID()
```

Возвращает результат FPlatformProcCPUInfo::GetCPUModelID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1250–1253

```
1252 Возвращает FPlatformProcCPUInfo::GetCPUModelID()
```

<a id="sym-1204461"></a>

## FUnixPlatformMisc::GetCPUMicrocodeRevision

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 1255 · function

```
uint32 FUnixPlatformMisc::GetCPUMicrocodeRevision()
```

Возвращает результат FPlatformProcCPUInfo::GetCPUMicrocodeRevision без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1255–1258

```
1257 Возвращает FPlatformProcCPUInfo::GetCPUMicrocodeRevision()
```

<a id="sym-1204462"></a>

## VendorIdToString

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 1261 · function

```
const TCHAR * VendorIdToString(uint32 VendorId)
```

AST · строки 1261–1283

```
1263 Выбор ветви — switch (VendorId)
1265   Ветка 0x1002
1265     Возвращает TEXT("AMD")
1266   Ветка 0x1010
1266     Возвращает TEXT("ImgTec")
1267   Ветка 0x10DE
1267     Возвращает TEXT("NVIDIA")
1268   Ветка 0x13B5
1268     Возвращает TEXT("ARM")
1269   Ветка 0x14E4
1269     Возвращает TEXT("Broadcom")
1270   Ветка 0x5143
1270     Возвращает TEXT("Qualcomm")
1271   Ветка 0x106B
1271     Возвращает TEXT("Apple")
1272   Ветка 0x8086
1272     Возвращает TEXT("Intel")
1273   Ветка 0x7a05
1273     Возвращает TEXT("Vivante")
1274   Ветка 0x1EB1
1274     Возвращает TEXT("VeriSilicon")
1275   Ветка 0x10003
1275     Возвращает TEXT("Kazan")
1276   Ветка 0x10004
1276     Возвращает TEXT("Codeplay")
1277   Ветка 0x10005
1277     Возвращает TEXT("Mesa")
1278   Ветка default
1279     Выходит из ближайшего цикла или switch — break;
1282 Возвращает TEXT("UnknownVendor")
```

<a id="sym-1204463"></a>

## ReadGPUFile

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 1285 · function

```
FString ReadGPUFile(const char * Filename,const char * Token=nullptr)
```

AST · строки 1285–1326

```
1287 Объявляет — FString Value;
1288 Объявляет — FILE* FsFile = fopen(Filename, "r");
1290 Если (FsFile)
1292   Объявляет — uint32 TokenLen = Token ? FCStringAnsi::Strlen(Token) : 0;
1294   Цикл — for (;;)
1296     Объявляет — ANSICHAR LineBuffer[512];
1297     Объявляет — ANSICHAR *Line = fgets(LineBuffer, sizeof(LineBuffer), FsFile);
1299     Если (!Line)
1301       Выходит из ближайшего цикла или switch — break;
1304     Если (!Token)
1307       Если (Line[0] == '0' && Line[1] == 'x')
1309         Обновляет Line операцией += с 2
1311       Записывает в Value значение UTF8_TO_TCHAR(Line)
1312       Выходит из ближайшего цикла или switch — break;
1314     Если (!FCStringAnsi::Strncmp(Line, Token, TokenLen))
1316       Записывает в Value значение UTF8_TO_TCHAR(Line) + TokenLen
1317       Выходит из ближайшего цикла или switch — break;
1320   Вызывает Value.TrimStartAndEndInline()
1322   Вызывает fclose(FsFile)
1325 Возвращает Value
```

<a id="sym-1204464"></a>

## GetVendorDevicePCIIdStr

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 1328 · function

```
FString GetVendorDevicePCIIdStr()
```

AST · строки 1328–1348

```
1330 Объявляет — FString Vendor0 = ReadGPUFile("/sys/class/drm/card0/device/vendor");
1331 Объявляет — FString Device0 = ReadGPUFile("/sys/class/drm/card0/device/device");
1332 Объявляет — FString SubsystemVendor0 = ReadGPUFile("/sys/class/drm/card0/device/subsystem_vendor");
1333 Объявляет — FString SubsystemDevice0 = ReadGPUFile("/sys/class/drm/card0/device/subsystem_device");
1334 Объявляет — uint32 VendorId = strtoul(TCHAR_TO_UTF8(*Vendor0), nullptr, 16);
1335 Объявляет — const TCHAR* VendorStr = VendorIdToString(VendorId);
1337 Объявляет — FString ProcGPUBrandStr = VendorStr;
1338 Если (!Device0.IsEmpty())
1340   Обновляет ProcGPUBrandStr операцией += с FString::Printf(TEXT(" PCI-id: %s-%s"), *Vendor0, *Device0)
1342 Если (!SubsystemVendor0.IsEmpty() || !SubsystemDevice0.IsEmpty())
1344   Обновляет ProcGPUBrandStr операцией += с FString::Printf(TEXT(" (%s-%s)"), *SubsystemVendor0, *SubsystemDevice0)
1347 Возвращает ProcGPUBrandStr
```

<a id="sym-1204465"></a>

## FUnixPlatformMisc::GetPrimaryGPUBrand

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 1352 · function

```
FString FUnixPlatformMisc::GetPrimaryGPUBrand()
```

AST · строки 1352–1401

```
1354 Объявляет — static FString ProcGPUBrandStr;
1356 Если (ProcGPUBrandStr.IsEmpty())
1359   Объявляет — FString NVIDIAVersion = ReadGPUFile("/proc/driver/nvidia/version", "NVRM version:");
1360   Если (!NVIDIAVersion.IsEmpty())
1363     Объявляет — FString GPUModel;
1364     Объявляет — glob_t GlobResults;
1368     Если (glob("/proc/driver/nvidia/gpus/**/information", GLOB_NOSORT, nullptr, &GlobResults) == 0)
1370       Цикл — for (int32 Idx = 0; Idx < GlobResults.gl_pathc; Idx++)
1372         Записывает в GPUModel значение ReadGPUFile(GlobResults.gl_pathv[Idx], "Model:")
1373         Если (!GPUModel.IsEmpty())
1375           Выходит из ближайшего цикла или switch — break;
1379       Вызывает globfree(&GlobResults)
1387     Если (GPUModel.IsEmpty() || GPUModel == TEXT("Unknown"))
1389       Записывает в GPUModel значение GetVendorDevicePCIIdStr()
1392     Записывает в ProcGPUBrandStr значение FString::Printf(TEXT("%s (%s)"), *GPUModel, *NVIDIAVersion)
1394   Иначе
1396     Записывает в ProcGPUBrandStr значение GetVendorDevicePCIIdStr()
1400 Возвращает ProcGPUBrandStr
```

<a id="sym-1204466"></a>

## FUnixPlatformMisc::IsDebuggerPresent

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 1404 · function

```
bool FUnixPlatformMisc::IsDebuggerPresent()
```

AST с фрагментами · строки 1404–1447

```
1406 Объявляет — extern CORE_API bool GIgnoreDebugger;
1407 Если (GIgnoreDebugger)
1409   Возвращает false
1415 Объявляет — int StatusFile = -1;
1416 Объявляет — bool bDebugging = false;
1417 Операция — UE_AUTORTFM_OPEN { StatusFile = open("/proc/self/status", O_RDONLY)
1421 Если (StatusFile >= 0)
1423   Объявляет — char Buffer[256];
1424   Объявляет — ssize_t Length = read(StatusFile, Buffer, sizeof(Buffer));
1426   Объявляет — const char* TracerString = "TracerPid:\t";
1427   Объявляет — const ssize_t LenTracerString = strlen(TracerString);
1428   Объявляет — int i = 0;
1430   Цикл с условием — while((Length - i) > LenTracerString)
1433     Если (strncmp(&Buffer[i], TracerString, LenTracerString) == 0)
1436       Записывает в bDebugging значение Buffer[i + LenTracerString] != '0'
1437       Выходит из ближайшего цикла или switch — break;
1440     Операция — ++i
1443   Вызывает close(StatusFile)
```

<a id="sym-1204467"></a>

## FUnixPlatformMisc::HasBeenStartedRemotely

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 1450 · function

```
bool FUnixPlatformMisc::HasBeenStartedRemotely()
```

AST · строки 1450–1463

```
1452 Объявляет — static bool bHaveAnswer = false;
1453 Объявляет — static bool bResult = false;
1455 Если (!bHaveAnswer)
1457   Объявляет — const char * VarValue = secure_getenv("SSH_CONNECTION");
1458   Записывает в bResult значение (VarValue && strlen(VarValue) != 0)
1459   Записывает в bHaveAnswer значение true
1462 Возвращает bResult
```

<a id="sym-1204468"></a>

## FUnixPlatformMisc::GetOperatingSystemId

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 1465 · function

```
FString FUnixPlatformMisc::GetOperatingSystemId()
```

AST · строки 1465–1494

```
1467 Объявляет — static bool bHasCachedResult = false;
1468 Объявляет — static FString CachedResult;
1470 Если (!bHasCachedResult)
1472   Объявляет — int OsGuidFile = open("/etc/machine-id", O_RDONLY);
1473   Если (OsGuidFile != -1)
1475     Объявляет — char Buffer[PlatformMiscLimits::MaxOsGuidLength + 1] = {0};
1476     Объявляет — ssize_t ReadBytes = read(OsGuidFile, Buffer, sizeof(Buffer) - 1);
1478     Если (ReadBytes > 0)
1480       Записывает в CachedResult значение UTF8_TO_TCHAR(Buffer)
1483     Вызывает close(OsGuidFile)
1490   Записывает в bHasCachedResult значение true
1493 Возвращает CachedResult
```

<a id="sym-1204469"></a>

## FUnixPlatformMisc::GetDiskTotalAndFreeSpace

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 1496 · function

```
bool FUnixPlatformMisc::GetDiskTotalAndFreeSpace(const FString & InPath,uint64 & TotalNumberOfBytes,uint64 & NumberOfFreeBytes)
```

AST · строки 1496–1512

```
1498 Объявляет — struct statfs FSStat = { 0 };
1499 Объявляет — FTCHARToUTF8 Converter(*InPath);
1500 Объявляет — int Err = statfs((ANSICHAR*)Converter.Get(), &FSStat);
1501 Если (Err == 0)
1503   Записывает в TotalNumberOfBytes значение FSStat.f_blocks * FSStat.f_bsize
1504   Записывает в NumberOfFreeBytes значение FSStat.f_bavail * FSStat.f_bsize
1506 Иначе
1508   Объявляет — int ErrNo = errno;
1509   Вызывает UE_LOGF(LogCore, Warning, "Unable to statfs('%ls'): errno=%d (%ls)", *InPath, ErrNo, UTF8_TO_TCHAR(strerror(ErrNo)))
1511 Возвращает (Err == 0)
```

<a id="sym-1204470"></a>

## FUnixPlatformMisc::GetMacAddress

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 1515 · function

```
TArray<uint8> FUnixPlatformMisc::GetMacAddress()
```

AST · строки 1515–1561

```
1517 Объявляет — struct ifaddrs *ifap, *ifaptr;
1518 Объявляет — TArray<uint8> Result;
1520 Если (getifaddrs(&ifap) == 0)
1522   Цикл — for (ifaptr = ifap; ifaptr != nullptr; ifaptr = (ifaptr)->ifa_next)
1524     Объявляет — struct ifreq ifr;
1526     Вызывает strncpy(ifr.ifr_name, ifaptr->ifa_name, IFNAMSIZ-1)
1528     Объявляет — int Socket = socket(AF_UNIX, SOCK_DGRAM, 0);
1529     Если (Socket == -1)
1531       Переходит к следующей итерации — continue;
1534     Если (ioctl(Socket, SIOCGIFHWADDR, &ifr) == -1)
1536       Вызывает close(Socket)
1537       Переходит к следующей итерации — continue;
1540     Вызывает close(Socket)
1542     Если (ifr.ifr_hwaddr.sa_family != ARPHRD_ETHER)
1544       Переходит к следующей итерации — continue;
1547     Объявляет — const uint8 *MAC = (uint8 *) ifr.ifr_hwaddr.sa_data;
1549     Цикл — for (int32 i=0; i < 6; i++)
1551       Вызывает Result.Add(MAC[i])
1554     Выходит из ближайшего цикла или switch — break;
1557   Вызывает freeifaddrs(ifap)
1560 Возвращает Result
```

<a id="sym-1204471"></a>

## FUnixPlatformMisc::IsRunningOnBattery

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 1567 · function

```
bool FUnixPlatformMisc::IsRunningOnBattery()
```

AST · строки 1567–1608

```
1569 Объявляет — char Scratch[8];
1570 Объявляет — FDateTime Time = FDateTime::Now();
1571 Объявляет — int64 Seconds = Time.ToUnixTimestamp();
1574 Если (LastBatteryCheck != 0 && (Seconds - LastBatteryCheck) < 10)
1576   Возвращает bIsOnBattery
1579 Записывает в LastBatteryCheck значение Seconds
1580 Записывает в bIsOnBattery значение false
1583 Объявляет — const int kHardCodedNumBatteries = 10;
1584 Цикл — for (int IdxBattery = 0; IdxBattery < kHardCodedNumBatteries; ++IdxBattery)
1586   Объявляет — char Filename[128];
1587   Вызывает sprintf(Filename, "/sys/class/power_supply/ADP%d/online", IdxBattery)
1589   Объявляет — int State = open(Filename, O_RDONLY);
1590   Если (State != -1)
1593     Объявляет — ssize_t ReadBytes = read(State, Scratch, 1);
1594     Вызывает close(State)
1596     Если (ReadBytes > 0)
1598       Записывает в bIsOnBattery значение (Scratch[0] == '0')
1601     Выходит из ближайшего цикла или switch — break;
1607 Возвращает bIsOnBattery
```

<a id="sym-1204472"></a>

## FUnixPlatformMisc::CreateGuid

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 1610 · function

```
void FUnixPlatformMisc::CreateGuid(FGuid & Result)
```

AST · строки 1610–1613

```
1612 Записывает в Result значение FUnixPlatformGuid::CreateGuid()
```

<a id="sym-1204473"></a>

## FUnixPlatformMisc::UngrabAllInput

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 1617 · function

```
void FUnixPlatformMisc::UngrabAllInput()
```

AST · строки 1617–1623

```
1619 Если (UngrabAllInputCallback)
1621   Вызывает UngrabAllInputCallback()
```

<a id="sym-1204474"></a>

## FUnixPlatformMisc::GetLoginId

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 1625 · function

```
FString FUnixPlatformMisc::GetLoginId()
```

AST · строки 1625–1628

```
1627 Возвращает FString::Printf(TEXT("%s-%08x"), *GetOperatingSystemId(), static_cast<uint32>(geteuid()))
```

<a id="sym-1204475"></a>

## FUnixPlatformMisc::GetPlatformChunkInstall

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 1630 · function

```
IPlatformChunkInstall * FUnixPlatformMisc::GetPlatformChunkInstall()
```

AST · строки 1630–1662

```
1632 Объявляет — static IPlatformChunkInstall* ChunkInstall = nullptr;
1633 Объявляет — static bool bIniChecked = false;
1634 Если (!ChunkInstall || !bIniChecked)
1636   Объявляет — IPlatformChunkInstallModule* PlatformChunkInstallModule = nullptr;
1637   Если (!GEngineIni.IsEmpty())
1639     Объявляет — FString InstallModule;
1640     Вызывает GConfig->GetString(TEXT("StreamingInstall"), TEXT("DefaultProviderName"), InstallModule, GEngineIni)
1641     Объявляет — FModuleStatus Status;
1642     Если (FModuleManager::Get().QueryModule(*InstallModule, Status))
1644       Записывает в PlatformChunkInstallModule значение FModuleManager::LoadModulePtr<IPlatformChunkInstallModule>(*InstallModule)
1645       Если (PlatformChunkInstallModule != nullptr)
1648         Записывает в ChunkInstall значение PlatformChunkInstallModule->GetPlatformChunkInstall()
1651     Записывает в bIniChecked значение true
1654   Если (PlatformChunkInstallModule == nullptr)
1657     Записывает в ChunkInstall значение FGenericPlatformMisc::GetPlatformChunkInstall()
1661 Возвращает ChunkInstall
```

<a id="sym-1204476"></a>

## FUnixPlatformMisc::SetStoredValues

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 1664 · function

```
bool FUnixPlatformMisc::SetStoredValues(const FString & InStoreId,const FString & InSectionName,const TMap<FString,FString> & InKeyValues)
```

AST · строки 1664–1683

```
1666 Вызывает check(!InStoreId.IsEmpty())
1667 Вызывает check(!InSectionName.IsEmpty())
1669 Объявляет — const FString ConfigPath = FString(FPlatformProcess::ApplicationSettingsDir()) / InStoreId / FString("KeyValueStore.ini");
1671 Объявляет — FConfigFile ConfigFile;
1672 Вызывает ConfigFile.Read(ConfigPath)
1674 Перебор — for (auto const& InKeyValue : InKeyValues)
1676   Вызывает check(!InKeyValue.Key.IsEmpty())
1678   Вызывает ConfigFile.SetString(*InSectionName, *InKeyValue.Key, *InKeyValue.Value)
1681 Записывает в ConfigFile.Dirty значение true
1682 Возвращает ConfigFile.Write(ConfigPath)
```

<a id="sym-1204477"></a>

## FUnixPlatformMisc::NumberOfWorkerThreadsToSpawn

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 1685 · function

```
int32 FUnixPlatformMisc::NumberOfWorkerThreadsToSpawn()
```

AST · строки 1685–1707

```
1687 Объявляет — static int32 MaxServerWorkerThreads = 4;
1689 Объявляет — int32 MaxWorkerThreads = INT32_MAX;
1691 Объявляет — int32 NumberOfCores = FPlatformMisc::NumberOfCores();
1692 Объявляет — int32 NumberOfCoresIncludingHyperthreads = FPlatformMisc::NumberOfCoresIncludingHyperthreads();
1693 Объявляет — int32 NumberOfThreads = 0;
1695 Если (NumberOfCoresIncludingHyperthreads > NumberOfCores)
1697   Записывает в NumberOfThreads значение NumberOfCoresIncludingHyperthreads - 2
1699 Иначе
1701   Записывает в NumberOfThreads значение NumberOfCores - 1
1704 Объявляет — int32 MaxWorkerThreadsWanted = IsRunningDedicatedServer() ? MaxServerWorkerThreads : MaxWorkerThreads;
1706 Возвращает FMath::Max(FMath::Min(NumberOfThreads, MaxWorkerThreadsWanted), 2)
```

<a id="sym-1204478"></a>

## __anonbb7520530711::SyscallFilter::SyscallFilter

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 1732 · function

```
__anonbb7520530711::SyscallFilter::SyscallFilter()
```

AST · строки 1732–1741

```
1735 Вызывает SyscallFilters.Add(BPF_STMT(BPF_LD + BPF_W + BPF_ABS, (offsetof(struct seccomp_data, arch))))
1736 Вызывает SyscallFilters.Add(BPF_JUMP(BPF_JMP + BPF_JEQ + BPF_K, ARCHITECTURE_NUMBER, 1, 0))
1737 Вызывает SyscallFilters.Add(BPF_STMT(BPF_RET + BPF_K, SECCOMP_RET_KILL))
1740 Вызывает SyscallFilters.Add(BPF_STMT(BPF_LD + BPF_W + BPF_ABS, (offsetof(struct seccomp_data, nr))))
```

<a id="sym-1204479"></a>

## __anonbb7520530711::SyscallFilter::AddAllowSyscall

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 1743 · function

```
void __anonbb7520530711::SyscallFilter::AddAllowSyscall(uint32 SyscallNumber)
```

AST · строки 1743–1748

```
1746 Вызывает SyscallFilters.Add(BPF_JUMP(BPF_JMP + BPF_JEQ + BPF_K, SyscallNumber, 0, 1))
1747 Вызывает SyscallFilters.Add(BPF_STMT(BPF_RET + BPF_K, SECCOMP_RET_ALLOW))
```

<a id="sym-1204480"></a>

## __anonbb7520530711::SyscallFilter::AddSyscallRule

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 1750 · function

```
void __anonbb7520530711::SyscallFilter::AddSyscallRule(uint32 SyscallNumber,uint32 SyscallArgNumber,uint32 Value,bool bAllow,bool bBitCheck)
```

AST с фрагментами · строки 1750–1768

```
1753 Вызывает SyscallFilters.Add(BPF_JUMP(BPF_JMP + BPF_JEQ + BPF_K, SyscallNumber, 0, 4))
1754 Вызывает SyscallFilters.Add(BPF_STMT(BPF_LD + BPF_W + BPF_ABS, static_cast<uint32>(offsetof(struct seccomp_data, args[SyscallArgNumber])))
1757 Если (bBitCheck)
1759   Вызывает SyscallFilters.Add(BPF_JUMP(BPF_JMP + BPF_JSET + BPF_K, Value, bAllow, !bAllow))
1761 Иначе
1763   Вызывает SyscallFilters.Add(BPF_JUMP(BPF_JMP + BPF_JEQ + BPF_K, Value, bAllow, !bAllow))
1766 Вызывает SyscallFilters.Add(BPF_STMT(BPF_RET + BPF_K, SECCOMP_RET_TRAP))
1767 Вызывает SyscallFilters.Add(BPF_STMT(BPF_RET + BPF_K, SECCOMP_RET_ALLOW))
```

<a id="sym-1204481"></a>

## __anonbb7520530711::SyscallFilter::FinalizeSyscallFilter

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 1770 · function

```
bool __anonbb7520530711::SyscallFilter::FinalizeSyscallFilter()
```

AST · строки 1770–1804

```
1773 Вызывает SyscallFilters.Add(BPF_STMT(BPF_RET + BPF_K, SECCOMP_RET_TRAP))
1775 Если (SyscallFilters.Num() > TNumericLimits<unsigned short>::Max())
1777   Вызывает UE_LOGF(LogHAL, Warning, "To many filters have been added, max is %i", TNumericLimits<unsigned short>::Max())
1779   Возвращает false
1782 Объявляет — struct sock_fprog SysFiltersSetup = { .len = static_cast<unsigned short>(SyscallFilters.Num()), .filter = SyscallFilters.GetData() };
1787 Если (prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0))
1789   Объявляет — int ErrNo = errno;
1790   Вызывает UE_LOGF(LogHAL, Warning, "prctl failed to set PR_SET_NO_NEW_PRIVS '%ls'", ANSI_TO_TCHAR(strerror(ErrNo)))
1792   Возвращает false
1795 Если (prctl(PR_SET_SECCOMP, SECCOMP_MODE_FILTER, &SysFiltersSetup))
1797   Объявляет — int ErrNo = errno;
1798   Вызывает UE_LOGF(LogHAL, Warning, "prctl failed to set SECCOMP_MODE_FILTER '%ls'", ANSI_TO_TCHAR(strerror(ErrNo)))
1800   Возвращает false
1803 Возвращает true
```

<a id="sym-1204482"></a>

## FUnixPlatformMisc::SetupSyscallFilters

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 1811 · function

```
bool FUnixPlatformMisc::SetupSyscallFilters()
```

AST · строки 1811–1914

```
1815 Объявляет — static bool bHasBeenSetup = false;
1817 Если (bHasBeenSetup)
1819   Вызывает UE_LOGF(LogHAL, Warning, "Syscall Filters have already been setup")
1821   Возвращает false
1824 Объявляет — FString SyscallFilterPath;
1825 Если (!FParse::Value(FCommandLine::Get(), TEXT("allowsyscallfilterfile="), SyscallFilterPath) || SyscallFilterPath.Len() <= 0)
1827   Возвращает false
1830 Вызывает UE_LOGF(LogHAL, Display, "Setting up System call filters.")
1832 Объявляет — SyscallFilter SyscallFilters;
1834 Объявляет — TArray<FString> Syscalls;
1835 Если (FFileHelper::LoadFileToStringArray(Syscalls, *SyscallFilterPath))
1837   Перебор — for (const FString& SyscallRule : Syscalls)
1858     Объявляет — int32 Index = 0;
1859     Если (SyscallRule.FindChar(TEXT(' '), Index))
1861       Объявляет — TArray<FString> ArgList;
1862       Вызывает SyscallRule.ParseIntoArray(ArgList, TEXT(" "))
1864       Если (ArgList.Num() != 5)
1866         Вызывает UE_LOGF(LogHAL, Warning, "Failed to parse syscall rule '%ls', invalid number of arguments", *SyscallRule)
1868       Иначе
1870         Объявляет — int SyscallNumber = UnixPlatformLookupSyscallNumberFromName(ArgList[0]);
1872         Если (SyscallNumber >= 0)
1874           Объявляет — int SyscallArgNumber = FCString::Atoi(*ArgList[1]);
1875           Объявляет — int Value = FCString::Atoi(*ArgList[2]);
1876           Объявляет — int Allow = !!FCString::Atoi(*ArgList[3]);
1877           Объявляет — int BitCheck = !!FCString::Atoi(*ArgList[4]);
1879           Вызывает SyscallFilters.AddSyscallRule(SyscallNumber, SyscallArgNumber, Value, Allow, BitCheck)
1881           Вызывает UE_LOGF(LogHAL, Verbose, "Adding syscall rule '%ls'('%i') arg number %i value %i allow %i check bit only %i", *ArgList[0], SyscallNumber, SyscallArgNumber, Value, Allow, BitCheck)
1883         Иначе
1885           Вызывает UE_LOGF(LogHAL, Warning, "Failed to find the syscall number in the look-up table for '%ls'", *SyscallRule)
1889     Иначе
1891       Объявляет — int SyscallNumber = UnixPlatformLookupSyscallNumberFromName(SyscallRule);
1892       Если (SyscallNumber >= 0)
1894         Вызывает SyscallFilters.AddAllowSyscall(SyscallNumber)
1896         Вызывает UE_LOGF(LogHAL, Verbose, "Adding syscall '%ls' mapped to syscall number '%i' to filter", *SyscallRule, SyscallNumber)
1898       Иначе
1900         Вызывает UE_LOGF(LogHAL, Warning, "Failed to find the syscall number in the look-up table for '%ls'", *SyscallRule)
1909 Вызывает SyscallFilters.FinalizeSyscallFilter()
1911 Записывает в bHasBeenSetup значение true
1913 Возвращает true
```

<a id="sym-1204483"></a>

## __llvm_profile_initialize_file

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 1927 · prototype

```
void __llvm_profile_initialize_file(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1204484"></a>

## __llvm_profile_write_file

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 1928 · prototype

```
int __llvm_profile_write_file(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1204485"></a>

## __llvm_profile_reset_counters

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 1929 · prototype

```
void __llvm_profile_reset_counters(void)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 33](symbols-1188.md#sym-1187878) · [строка 40](symbols-1195.md#sym-1194655)

<a id="sym-1204486"></a>

## FUnixPlatformMisc::StartNewPGOCollection

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 1932 · function

```
bool FUnixPlatformMisc::StartNewPGOCollection(const FString & AbsoluteFileName)
```

AST · строки 1932–1947

```
1934 Объявляет — const TCHAR* ProfFileEnvVar = TEXT("LLVM_PROFILE_FILE");
1935 Если (FPlatformMisc::IsPGIActive())
1937   Вызывает UE_LOGF(LogHAL, Error, "Profiling data collection is already under way! (file being written is '%ls'", *FPlatformMisc::GetEnvironmentVariable(ProfFileEnvVar))
1938   Возвращает false
1941 Записывает в UnixPlatformMisc::GPGICollectionUnderway значение true
1942 Вызывает FPlatformMisc::SetEnvironmentVar(ProfFileEnvVar, *AbsoluteFileName)
1943 Вызывает UE_LOGF(LogHAL, Log, "Starting PGI data collection to file '%ls'", *AbsoluteFileName)
1944 Вызывает __llvm_profile_reset_counters()
1945 Вызывает __llvm_profile_initialize_file()
1946 Возвращает true
```

<a id="sym-1204487"></a>

## FUnixPlatformMisc::IsPGIActive

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 1949 · function

```
bool FUnixPlatformMisc::IsPGIActive()
```

AST · строки 1949–1952

```
1951 Возвращает UnixPlatformMisc::GPGICollectionUnderway
```

<a id="sym-1204488"></a>

## FUnixPlatformMisc::StopPGOCollectionAndCloseFile

Source/Runtime/Core/Private/Unix/UnixPlatformMisc.cpp, строка 1955 · function

```
bool FUnixPlatformMisc::StopPGOCollectionAndCloseFile()
```

AST · строки 1955–1981

```
1957 Если (!FPlatformMisc::IsPGIActive())
1959   Вызывает UE_LOGF(LogHAL, Warning, "Cannot stop PGO data collection, it was not started.")
1960   Возвращает false
1963 Вызывает UE_LOGF(LogHAL, Log, "Stopping PGO data collection.")
1965 Если (__llvm_profile_write_file() != 0)
1967   Вызывает UE_LOGF(LogHAL, Error, "Error writing out PGO file.")
1969 Записывает в UnixPlatformMisc::GPGICollectionUnderway значение false
1970 Вызывает fflush(stdout)
1973 Объявляет — FString DummyProfileFileName = "/tmp/";
1974 Обновляет DummyProfileFileName операцией += с FGuid::NewGuid().ToString()
1975 Вызывает FPlatformMisc::SetEnvironmentVar(TEXT("LLVM_PROFILE_FILE"), *DummyProfileFileName)
1976 Вызывает __llvm_profile_reset_counters()
1977 Вызывает __llvm_profile_initialize_file()
1978 Вызывает __llvm_profile_write_file()
1980 Возвращает true
```

<a id="sym-1204489"></a>

## UE::FUnixSystemWideMutex::FUnixSystemWideMutex

Source/Runtime/Core/Private/Unix/UnixPlatformMutex.cpp, строка 19 · function

```
UE::FUnixSystemWideMutex::FUnixSystemWideMutex(const FString & InName,FTimespan InTimeout)
```

AST · строки 19–61

```
21 Вызывает check(InName.Len() > 0)
22 Вызывает check(InTimeout >= FTimespan::Zero())
23 Вызывает check(InTimeout.GetTotalSeconds() < (double)FLT_MAX)
25 Объявляет — FString SanitizedName(InName);
26 Вызывает FGenericPlatformMisc::SanitizeSystemWideMutexName(SanitizedName)
27 Объявляет — const FString LockPath = FString(FPlatformProcess::ApplicationSettingsDir()) / SanitizedName;
28 Записывает в FileHandle значение -1
30 Объявляет — double ExpireTimeSecs = FPlatformTime::Seconds() + InTimeout.GetTotalSeconds();
31 Цикл с условием — while (true)
33   Если (FileHandle == -1)
36     Записывает в FileHandle значение open(TCHAR_TO_UTF8(*LockPath), O_CREAT | O_WRONLY | O_NONBLOCK, S_IRUSR | S_IWUSR | S_IRGRP | S_IWGRP | S_IROTH | S_IWOTH)
41   Если (FileHandle != -1 && flock(FileHandle, LOCK_EX | LOCK_NB) == 0)
43     Завершает вызов без значения
47   Если (InTimeout == FTimespan::Zero() || FPlatformTime::Seconds() > ExpireTimeSecs)
49     Если (FileHandle != -1)
51       Вызывает close(FileHandle)
52       Записывает в FileHandle значение -1
54     Завершает вызов без значения
58   Объявляет — const float RetrySeconds = FMath::Min((float)InTimeout.GetTotalSeconds(), 0.25f);
59   Вызывает FPlatformProcess::Sleep(RetrySeconds)
```

<a id="sym-1204490"></a>

## UE::FUnixSystemWideMutex::~FUnixSystemWideMutex

Source/Runtime/Core/Private/Unix/UnixPlatformMutex.cpp, строка 63 · function

```
UE::FUnixSystemWideMutex::~FUnixSystemWideMutex()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает Release()
```

<a id="sym-1204491"></a>

## UE::FUnixSystemWideMutex::IsValid

Source/Runtime/Core/Private/Unix/UnixPlatformMutex.cpp, строка 68 · function

```
bool UE::FUnixSystemWideMutex::IsValid() const
```

Результат определяет оператор != для левого операнда FileHandle и правого операнда -1.

AST · строки 68–71

```
70 Возвращает FileHandle != -1
```

<a id="sym-1204492"></a>

## UE::FUnixSystemWideMutex::Release

Source/Runtime/Core/Private/Unix/UnixPlatformMutex.cpp, строка 73 · function

```
void UE::FUnixSystemWideMutex::Release()
```

AST · строки 73–81

```
75 Если (IsValid())
77   Вызывает flock(FileHandle, LOCK_UN)
78   Вызывает close(FileHandle)
79   Записывает в FileHandle значение -1
```

<a id="sym-1204493"></a>

## FUnixOutputDevices::GetAbsoluteLogFilename

Source/Runtime/Core/Private/Unix/UnixPlatformOutputDevices.cpp, строка 18 · function

```
FString FUnixOutputDevices::GetAbsoluteLogFilename()
```

AST · строки 18–22

```
21 Возвращает FPaths::ConvertRelativePathToFull(FGenericPlatformOutputDevices::GetAbsoluteLogFilename())
```

<a id="sym-1204494"></a>

## FUnixOutputDevices::GetEventLog

Source/Runtime/Core/Private/Unix/UnixPlatformOutputDevices.cpp, строка 24 · function

```
class:FOutputDevice * FUnixOutputDevices::GetEventLog()
```

AST · строки 24–27

```
26 Возвращает NULL
```

<a id="sym-1204495"></a>

## FUnixOutputDevices::GetError

Source/Runtime/Core/Private/Unix/UnixPlatformOutputDevices.cpp, строка 29 · function

```
FOutputDeviceError * FUnixOutputDevices::GetError()
```

AST · строки 29–33

```
31 Объявляет — static FUnixErrorOutputDevice Singleton;
32 Возвращает &Singleton
```

<a id="sym-1204496"></a>

## DECLARE_LOG_CATEGORY_CLASS

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 39 · prototype

```
DECLARE_LOG_CATEGORY_CLASS(LogFork,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-327)

<a id="sym-1204497"></a>

## DECLARE_LOG_CATEGORY_CLASS

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 40 · prototype

```
DECLARE_LOG_CATEGORY_CLASS(LogUtilization,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-327)

<a id="sym-1204498"></a>

## UnixPlatformProcess::GetReadableTime

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 79 · function

```
FString UnixPlatformProcess::GetReadableTime(double InDeltaSeconds)
```

AST · строки 79–85

```
81 Объявляет — FDateTime Now = FDateTime::UtcNow();
82 Объявляет — const FTimespan Delta = FTimespan::FromSeconds(InDeltaSeconds);
83 Обновляет Now операцией -= с Delta
84 Возвращает Now.ToString(TEXT("%H.%M.%S:%s"))
```

<a id="sym-1204499"></a>

## FUnixPlatformProcess::GetDllHandle

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 102 · function

```
void * FUnixPlatformProcess::GetDllHandle(const TCHAR * Filename)
```

AST · строки 102–162

```
104 Вызывает check( Filename )
105 Объявляет — FString AbsolutePath = FPaths::ConvertRelativePathToFull(Filename);
108 Объявляет — int DlOpenMode = RTLD_LAZY;
109 Объявляет — void *Handle = dlopen( TCHAR_TO_UTF8(*AbsolutePath), DlOpenMode | RTLD_LOCAL );
110 Если (Handle)
112   Объявляет — bool UpgradeToGlobal = false;
114   Объявляет — const char **ue4_module_options = (const char **)dlsym(Handle, "ue4_module_options");
115   Если (ue4_module_options)
118     Объявляет — TArray<FString> Options;
119     Объявляет — FString UE4ModuleOptions = FString(ANSI_TO_TCHAR(*ue4_module_options));
120     Объявляет — int32 OptionsNum = UE4ModuleOptions.ParseIntoArray(Options, ANSI_TO_TCHAR(","), true);
121     Перебор — for(FString Option : Options)
123       Если (Option.Equals(FString(ANSI_TO_TCHAR("linux_global_symbols")), ESearchCase::IgnoreCase))
125         Записывает в UpgradeToGlobal значение true
129   Иначе
132     Объявляет — void *IsUE4Module = dlsym(Handle, "ThisIsAnUnrealEngineModule");
133     Если (!IsUE4Module)
135       Записывает в IsUE4Module значение dlsym(Handle, "InitializeModule")
138     Если (!IsUE4Module)
140       Записывает в UpgradeToGlobal значение true
144   Если (UpgradeToGlobal)
146     Вызывает dlclose( Handle )
147     Записывает в Handle значение dlopen( TCHAR_TO_UTF8(*AbsolutePath), DlOpenMode | RTLD_GLOBAL )
150 Иначе
150   Если (!FString(Filename).Contains(TEXT("/")))
153     Записывает в Handle значение dlopen( TCHAR_TO_UTF8(Filename), DlOpenMode | RTLD_GLOBAL )
156 Если (!Handle)
158   Вызывает UE_LOGF(LogCore, Warning, "dlopen failed: %ls", UTF8_TO_TCHAR(dlerror()) )
161 Возвращает Handle
```

<a id="sym-1204500"></a>

## FUnixPlatformProcess::FreeDllHandle

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 164 · function

```
void FUnixPlatformProcess::FreeDllHandle(void * DllHandle)
```

AST · строки 164–168

```
166 Вызывает check( DllHandle )
167 Вызывает dlclose( DllHandle )
```

<a id="sym-1204501"></a>

## FUnixPlatformProcess::GetDllExport

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 170 · function

```
void * FUnixPlatformProcess::GetDllExport(void * DllHandle,const TCHAR * ProcName)
```

AST · строки 170–175

```
172 Вызывает check(DllHandle)
173 Вызывает check(ProcName)
174 Возвращает dlsym( DllHandle, TCHAR_TO_ANSI(ProcName) )
```

<a id="sym-1204502"></a>

## FUnixPlatformProcess::GetModulePrefix

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 177 · function

```
const TCHAR * FUnixPlatformProcess::GetModulePrefix()
```

Возвращает результат TEXT с аргументами "lib". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает TEXT("lib")
```

<a id="sym-1204503"></a>

## FUnixPlatformProcess::GetModuleExtension

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 182 · function

```
const TCHAR * FUnixPlatformProcess::GetModuleExtension()
```

Возвращает результат TEXT с аргументами "so". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает TEXT("so")
```

<a id="sym-1204504"></a>

## FUnixPlatformProcess::ComputerName

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 198 · function

```
const TCHAR * FUnixPlatformProcess::ComputerName()
```

AST · строки 198–216

```
200 Объявляет — static bool bHaveResult = false;
201 Объявляет — static TCHAR CachedResult[ PlatformProcessLimits::MaxComputerName ];
202 Если (!bHaveResult)
204   Объявляет — struct utsname name;
205   Объявляет — const char * SysName = name.nodename;
206   Если (uname(&name))
208     Записывает в SysName значение "Unix Computer"
211   Вызывает FCString::Strncpy(CachedResult, UTF8_TO_TCHAR(SysName), UE_ARRAY_COUNT(CachedResult))
212   Записывает в CachedResult[UE_ARRAY_COUNT(CachedResult) - 1] значение 0
213   Записывает в bHaveResult значение true
215 Возвращает CachedResult
```

<a id="sym-1204505"></a>

## FUnixPlatformProcess::UserName

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 218 · function

```
const TCHAR * FUnixPlatformProcess::UserName(bool bOnlyAlphaNumeric)
```

AST · строки 218–261

```
220 Объявляет — static TCHAR Name[PlatformProcessLimits::MaxUserName] = { 0 };
221 Объявляет — static TCHAR AlphaNumericName[PlatformProcessLimits::MaxUserName] = { 0 };
222 Объявляет — static bool bHaveResult = false;
223 Объявляет — static bool bHaveAlphaNumericResult = false;
225 Если ((!bHaveResult && !bOnlyAlphaNumeric) || (!bHaveAlphaNumericResult && bOnlyAlphaNumeric))
227   Объявляет — struct passwd * UserInfo = getpwuid(geteuid());
228   Если (nullptr != UserInfo && nullptr != UserInfo->pw_name)
230     Объявляет — FString TempName(UTF8_TO_TCHAR(UserInfo->pw_name));
231     Если (bOnlyAlphaNumeric)
233       Объявляет — const TCHAR *Src = *TempName;
234       Объявляет — TCHAR * Dst = AlphaNumericName;
235       Цикл — for (; *Src != 0 && (Dst - AlphaNumericName) < UE_ARRAY_COUNT(AlphaNumericName) - 1; ++Src)
237         Если (FChar::IsAlnum(*Src))
239           Записывает в *Dst++ значение *Src
242       Записывает в *Dst++ значение 0
243       Записывает в bHaveAlphaNumericResult значение true
245     Иначе
247       Вызывает FCString::Strncpy(Name, *TempName, UE_ARRAY_COUNT(Name) - 1)
248       Записывает в bHaveResult значение true
251   Иначе
253     Вызывает FCString::Sprintf(Name, TEXT("euid%d"), geteuid())
254     Вызывает FCString::Sprintf(AlphaNumericName, TEXT("euid%d"), geteuid())
255     Записывает в bHaveResult значение true
256     Записывает в bHaveAlphaNumericResult значение true
260 Возвращает bOnlyAlphaNumeric ? AlphaNumericName : Name
```

<a id="sym-1204506"></a>

## FUnixPlatformProcess::UserTempDir

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 263 · function

```
const TCHAR * FUnixPlatformProcess::UserTempDir()
```

AST · строки 263–285

```
266 Объявляет — static bool bHaveTemp = false;
267 Объявляет — static TCHAR CachedResult[PlatformProcessLimits::MaxUserHomeDirLength] = { 0 };
269 Если (!bHaveTemp)
271   Объявляет — const char* TmpDirValue = secure_getenv("TMPDIR");
272   Если (TmpDirValue)
274     Вызывает FCString::Strcpy(CachedResult, UTF8_TO_TCHAR(TmpDirValue))
276   Иначе
278     Вызывает FCString::Strcpy(CachedResult, TEXT("/var/tmp"))
281   Записывает в bHaveTemp значение true
284 Возвращает CachedResult
```

<a id="sym-1204507"></a>

## FUnixPlatformProcess::UserDir

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 287 · function

```
const TCHAR * FUnixPlatformProcess::UserDir()
```

AST · строки 287–322

```
293 Объявляет — static TCHAR Result[UNIX_MAX_PATH] = {0};
295 Если (!Result[0])
297   Объявляет — FILE* FilePtr = popen("xdg-user-dir DOCUMENTS", "r");
298   Если (FilePtr)
300     Объявляет — char DocPath[UNIX_MAX_PATH];
301     Если (fgets(DocPath, UNIX_MAX_PATH, FilePtr) != nullptr)
303       Объявляет — size_t DocLen = strlen(DocPath) - 1;
304       Если (DocLen > 0)
306         Записывает в DocPath[DocLen] значение '\0'
307         Вызывает FCString::Strncpy(Result, UTF8_TO_TCHAR(DocPath), UE_ARRAY_COUNT(Result))
308         Вызывает FCString::StrncatTruncateDest(Result, UE_ARRAY_COUNT(Result), TEXT("/"))
311     Вызывает pclose(FilePtr)
315   Если (!Result[0])
317     Вызывает FCString::Strncpy(Result, FPlatformProcess::UserHomeDir(), UE_ARRAY_COUNT(Result))
318     Вызывает FCString::StrncatTruncateDest(Result, UE_ARRAY_COUNT(Result), TEXT("/Documents/"))
321 Возвращает Result
```

<a id="sym-1204508"></a>

## FUnixPlatformProcess::UserHomeDir

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 324 · function

```
const TCHAR * FUnixPlatformProcess::UserHomeDir()
```

AST · строки 324–354

```
326 Объявляет — static bool bHaveHome = false;
327 Объявляет — static TCHAR CachedResult[PlatformProcessLimits::MaxUserHomeDirLength] = { 0 };
329 Если (!bHaveHome)
331   Записывает в bHaveHome значение true
333   Объявляет — const char * VarValue = secure_getenv("HOME");
334   Если (VarValue && VarValue[0] != '\0')
336     Вызывает FCString::Strncpy(CachedResult, UTF8_TO_TCHAR(VarValue), UE_ARRAY_COUNT(CachedResult))
338   Иначе
340     Объявляет — struct passwd * UserInfo = getpwuid(geteuid());
341     Если (NULL != UserInfo && NULL != UserInfo->pw_dir && UserInfo->pw_dir[0] != '\0')
343       Вызывает FCString::Strncpy(CachedResult, UTF8_TO_TCHAR(UserInfo->pw_dir), UE_ARRAY_COUNT(CachedResult))
345     Иначе
347       Вызывает FCString::Strncpy(CachedResult, FUnixPlatformProcess::UserTempDir(), UE_ARRAY_COUNT(CachedResult))
348       Вызывает UE_LOGF(LogInit, Warning, "Could get determine user home directory.  Using temporary directory: %ls", CachedResult)
353 Возвращает CachedResult
```

<a id="sym-1204509"></a>

## FUnixPlatformProcess::UserSettingsDir

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 356 · function

```
const TCHAR * FUnixPlatformProcess::UserSettingsDir()
```

Возвращает результат ApplicationSettingsDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–361

```
360 Возвращает ApplicationSettingsDir()
```

<a id="sym-1204510"></a>

## FUnixPlatformProcess::ApplicationSettingsDir

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 363 · function

```
const TCHAR * FUnixPlatformProcess::ApplicationSettingsDir()
```

AST · строки 363–374

```
367 Объявляет — static TCHAR Result[UNIX_MAX_PATH] = TEXT("");
368 Если (!Result[0])
370   Вызывает FCString::Strncpy(Result, FPlatformProcess::UserHomeDir(), UE_ARRAY_COUNT(Result))
371   Вызывает FCString::StrncatTruncateDest(Result, UE_ARRAY_COUNT(Result), TEXT("/.config/Epic/"))
373 Возвращает Result
```

<a id="sym-1204511"></a>

## FUnixPlatformProcess::GetApplicationSettingsDir

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 376 · function

```
FString FUnixPlatformProcess::GetApplicationSettingsDir(const ApplicationSettingsContext & Settings)
```

AST · строки 376–391

```
380 Объявляет — TCHAR Result[UNIX_MAX_PATH] = TEXT("");
381 Вызывает FCString::Strncpy(Result, FPlatformProcess::UserHomeDir(), UE_ARRAY_COUNT(Result))
382 Если (Settings.bIsEpic)
384   Вызывает FCString::StrncatTruncateDest(Result, UE_ARRAY_COUNT(Result), TEXT("/.config/Epic/"))
386 Иначе
388   Вызывает FCString::StrncatTruncateDest(Result, UE_ARRAY_COUNT(Result), TEXT("/.config/"))
390 Возвращает FString(Result)
```

<a id="sym-1204512"></a>

## FUnixPlatformProcess::SetProcessLimits

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 393 · function

```
bool FUnixPlatformProcess::SetProcessLimits(EProcessResource::Type Resource,uint64 Limit)
```

AST · строки 393–433

```
395 Объявляет — rlimit NativeLimit;
397 Операция — static_assert(sizeof(long) == sizeof(NativeLimit.rlim_cur), "Platform has atypical rlimit type.");
400 Если (sizeof(NativeLimit.rlim_cur) < sizeof(Limit))
402   Объявляет — long Limit32 = static_cast<long>(FMath::Min(Limit, static_cast<uint64>(INT_MAX)));
403   Записывает в NativeLimit.rlim_cur значение Limit32
404   Записывает в NativeLimit.rlim_max значение Limit32
406 Иначе
408   Записывает в NativeLimit.rlim_cur значение Limit
409   Записывает в NativeLimit.rlim_max значение Limit
412 Объявляет — int NativeResource = RLIMIT_AS;
414 Выбор ветви — switch(Resource)
416   Ветка EProcessResource::VirtualMemory
417     Записывает в NativeResource значение RLIMIT_AS
418     Выходит из ближайшего цикла или switch — break;
420   Ветка default
421     Вызывает UE_LOGF(LogHAL, Warning, "Unknown resource type %d", Resource)
422     Возвращает false
425 Если (setrlimit(NativeResource, &NativeLimit) != 0)
427   Объявляет — int ErrNo = errno;
428   Вызывает UE_LOGF(LogHAL, Warning, "setrlimit(%d, limit_cur=%ld, limit_max=%ld) failed with error %d (%ls)\n", NativeResource, NativeLimit.rlim_cur, NativeLimit.rlim_max, ErrNo, UTF8_TO_TCHAR(strerror(ErrNo)))
429   Возвращает false
432 Возвращает true
```

<a id="sym-1204513"></a>

## FUnixPlatformProcess::GetModulesDirectory

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 435 · function

```
const FString FUnixPlatformProcess::GetModulesDirectory()
```

AST · строки 435–444

```
437 Объявляет — static FString CachedModulePath;
438 Если (CachedModulePath.IsEmpty())
440   Записывает в CachedModulePath значение FPaths::GetPath(FString(ExecutablePath()))
443 Возвращает CachedModulePath
```

<a id="sym-1204514"></a>

## FUnixPlatformProcess::ExecutablePath

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 446 · function

```
const TCHAR * FUnixPlatformProcess::ExecutablePath()
```

AST · строки 446–467

```
448 Объявляет — static bool bHaveResult = false;
449 Объявляет — static TCHAR CachedResult[ PlatformProcessLimits::MaxBaseDirLength ];
450 Если (!bHaveResult)
452   Объявляет — char SelfPath[ PlatformProcessLimits::MaxBaseDirLength ] = {0};
453   Если (readlink( "/proc/self/exe", SelfPath, UE_ARRAY_COUNT(SelfPath) - 1) == -1)
455     Объявляет — int ErrNo = errno;
456     Вызывает UE_LOGF(LogHAL, Fatal, "readlink() failed with errno = %d (%ls)", ErrNo, StringCast< TCHAR >(strerror(ErrNo)).Get())
458     Возвращает CachedResult
460   Записывает в SelfPath[UE_ARRAY_COUNT(SelfPath) - 1] значение 0
462   Вызывает FCString::Strncpy(CachedResult, UTF8_TO_TCHAR(SelfPath), UE_ARRAY_COUNT(CachedResult))
463   Записывает в CachedResult[UE_ARRAY_COUNT(CachedResult) - 1] значение 0
464   Записывает в bHaveResult значение true
466 Возвращает CachedResult
```

<a id="sym-1204515"></a>

## FUnixPlatformProcess::ExecutableName

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 469 · function

```
const TCHAR * FUnixPlatformProcess::ExecutableName(bool bRemoveExtension)
```

AST · строки 469–490

```
471 Объявляет — static bool bHaveResult = false;
472 Объявляет — static TCHAR CachedResult[ PlatformProcessLimits::MaxBaseDirLength ];
473 Если (!bHaveResult)
475   Объявляет — char SelfPath[ PlatformProcessLimits::MaxBaseDirLength ] = {0};
476   Если (readlink( "/proc/self/exe", SelfPath, UE_ARRAY_COUNT(SelfPath) - 1) == -1)
478     Объявляет — int ErrNo = errno;
479     Вызывает UE_LOGF(LogHAL, Fatal, "readlink() failed with errno = %d (%ls)", ErrNo, StringCast< TCHAR >(strerror(ErrNo)).Get())
481     Возвращает CachedResult
483   Записывает в SelfPath[UE_ARRAY_COUNT(SelfPath) - 1] значение 0
485   Вызывает FCString::Strncpy(CachedResult, UTF8_TO_TCHAR(basename(SelfPath)), UE_ARRAY_COUNT(CachedResult))
486   Записывает в CachedResult[UE_ARRAY_COUNT(CachedResult) - 1] значение 0
487   Записывает в bHaveResult значение true
489 Возвращает CachedResult
```

<a id="sym-1204516"></a>

## FUnixPlatformProcess::GenerateApplicationPath

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 493 · function

```
FString FUnixPlatformProcess::GenerateApplicationPath(const FString & AppName,EBuildConfiguration BuildConfiguration)
```

AST · строки 493–503

```
495 Объявляет — FString PlatformName = FPlatformProcess::GetBinariesSubdirectory();
496 Объявляет — FString ExecutablePath = FPaths::EngineDir() / FString::Printf(TEXT("Binaries/%s/%s"), *PlatformName, *AppName);
498 Если (BuildConfiguration != EBuildConfiguration::Development)
500   Обновляет ExecutablePath операцией += с FString::Printf(TEXT("-%s-%s"), *PlatformName, LexToString(BuildConfiguration))
502 Возвращает ExecutablePath
```

<a id="sym-1204517"></a>

## FUnixPlatformProcess::GetApplicationName

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 506 · function

```
FString FUnixPlatformProcess::GetApplicationName(uint32 ProcessId)
```

AST · строки 506–521

```
508 Объявляет — FString Output;
510 Объявляет — const int32 ReadLinkSize = 1024;
511 Объявляет — char ReadLinkCmd[ReadLinkSize] = {0};
512 Вызывает FCStringAnsi::Sprintf(ReadLinkCmd, "/proc/%d/exe", ProcessId)
514 Объявляет — char ProcessPath[ PlatformProcessLimits::MaxBaseDirLength ] = {0};
515 Объявляет — int32 Ret = readlink(ReadLinkCmd, ProcessPath, UE_ARRAY_COUNT(ProcessPath) - 1);
516 Если (Ret != -1)
518   Записывает в Output значение UTF8_TO_TCHAR(ProcessPath)
520 Возвращает Output
```

<a id="sym-1204518"></a>

## FPipeHandle::~FPipeHandle

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 523 · function

```
FPipeHandle::~FPipeHandle()
```

Передаёт управление close с аргументами PipeDesc. Сам вызов записан как отдельная инструкция.

AST · строки 523–526

```
525 Вызывает close(PipeDesc)
```

<a id="sym-1204519"></a>

## FPipeHandle::Read

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 528 · function

```
FString FPipeHandle::Read()
```

AST · строки 528–553

```
530 Объявляет — const int kBufferSize = 4096;
531 Объявляет — ANSICHAR Buffer[kBufferSize];
532 Объявляет — FString Output;
534 Объявляет — int BytesAvailable = 0;
535 Если (ioctl(PipeDesc, FIONREAD, &BytesAvailable) == 0)
537   Если (BytesAvailable > 0)
539     Объявляет — int BytesRead = read(PipeDesc, Buffer, kBufferSize - 1);
540     Если (BytesRead > 0)
542       Записывает в Buffer[BytesRead] значение 0
543       Обновляет Output операцией += с StringCast< TCHAR >(Buffer).Get()
547 Иначе
549   Вызывает UE_LOGF(LogHAL, Fatal, "ioctl(..., FIONREAD, ...) failed with errno=%d (%ls)", errno, StringCast< TCHAR >(strerror(errno)).Get())
552 Возвращает Output
```

<a id="sym-1204520"></a>

## FPipeHandle::ReadToArray

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 555 · function

```
bool FPipeHandle::ReadToArray(TArray<uint8> & Output)
```

AST · строки 555–581

```
557 Объявляет — int BytesAvailable = 0;
558 Если (ioctl(PipeDesc, FIONREAD, &BytesAvailable) == 0)
560   Если (BytesAvailable > 0)
562     Вызывает Output.SetNumUninitialized(BytesAvailable)
563     Объявляет — int BytesRead = read(PipeDesc, Output.GetData(), BytesAvailable);
564     Если (BytesRead > 0)
566       Если (BytesRead < BytesAvailable)
568         Вызывает Output.SetNum(BytesRead)
571       Возвращает true
573     Иначе
575       Вызывает Output.Empty()
580 Возвращает false
```

<a id="sym-1204521"></a>

## FUnixPlatformProcess::ClosePipe

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 584 · function

```
void FUnixPlatformProcess::ClosePipe(void * ReadPipe,void * WritePipe)
```

AST · строки 584–597

```
586 Если (ReadPipe)
588   Объявляет — FPipeHandle * PipeHandle = reinterpret_cast< FPipeHandle* >(ReadPipe);
589   Операция — delete PipeHandle
592 Если (WritePipe)
594   Объявляет — FPipeHandle * PipeHandle = reinterpret_cast< FPipeHandle* >(WritePipe);
595   Операция — delete PipeHandle
```

<a id="sym-1204522"></a>

## FUnixPlatformProcess::CreatePipe

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 599 · function

```
bool FUnixPlatformProcess::CreatePipe(void * & ReadPipe,void * & WritePipe,bool bWritePipeLocal)
```

AST · строки 599–614

```
601 Объявляет — int PipeFd[2];
602 Если (-1 == pipe(PipeFd))
604   Объявляет — int ErrNo = errno;
605   Вызывает UE_LOGF(LogHAL, Warning, "pipe() failed with errno = %d (%ls)", ErrNo, StringCast< TCHAR >(strerror(ErrNo)).Get())
607   Возвращает false
610 Записывает в ReadPipe значение new FPipeHandle(PipeFd[ 0 ], PipeFd[ 1 ])
611 Записывает в WritePipe значение new FPipeHandle(PipeFd[ 1 ], PipeFd[ 0 ])
613 Возвращает true
```

<a id="sym-1204523"></a>

## FUnixPlatformProcess::ReadPipe

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 616 · function

```
FString FUnixPlatformProcess::ReadPipe(void * ReadPipe)
```

AST · строки 616–625

```
618 Если (ReadPipe)
620   Объявляет — FPipeHandle * PipeHandle = reinterpret_cast< FPipeHandle* >(ReadPipe);
621   Возвращает PipeHandle->Read()
624 Возвращает FString()
```

<a id="sym-1204524"></a>

## FUnixPlatformProcess::ReadPipeToArray

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 627 · function

```
bool FUnixPlatformProcess::ReadPipeToArray(void * ReadPipe,TArray<uint8> & Output)
```

AST · строки 627–636

```
629 Если (ReadPipe)
631   Объявляет — FPipeHandle * PipeHandle = reinterpret_cast<FPipeHandle*>(ReadPipe);
632   Возвращает PipeHandle->ReadToArray(Output)
635 Возвращает false
```

<a id="sym-1204525"></a>

## FUnixPlatformProcess::WritePipe

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 638 · function

```
bool FUnixPlatformProcess::WritePipe(void * WritePipe,const FString & Message,FString * OutWritten)
```

AST · строки 638–664

```
641 Объявляет — int32 MessageLen = Message.Len();
642 Если ((MessageLen == 0) || (WritePipe == nullptr))
644   Возвращает false
648 Объявляет — const TCHAR* MessagePtr = *Message;
649 Объявляет — int32 BytesAvailable = FPlatformString::ConvertedLength<UTF8CHAR>(MessagePtr, MessageLen);
650 Объявляет — UTF8CHAR* Buffer = new UTF8CHAR[BytesAvailable + 2];
651 Записывает в *FPlatformString::Convert(Buffer, BytesAvailable, MessagePtr, MessageLen) значение (UTF8CHAR)'\n'
654 Объявляет — uint32 BytesWritten = write(*(int*)WritePipe, Buffer, BytesAvailable + 1);
657 Если (OutWritten)
659   Записывает в *OutWritten значение StringCast<TCHAR>(Buffer, BytesWritten).Get()
662 Операция — delete[] Buffer
663 Возвращает (BytesWritten == BytesAvailable)
```

<a id="sym-1204526"></a>

## FUnixPlatformProcess::WritePipe

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 666 · function

```
bool FUnixPlatformProcess::WritePipe(void * WritePipe,const uint8 * Data,const int32 DataLength,int32 * OutDataLength)
```

AST · строки 666–684

```
669 Если ((DataLength == 0) || (WritePipe == nullptr))
671   Возвращает false
675 Объявляет — uint32 BytesWritten = write(*(int*)WritePipe, Data, DataLength);
678 Если (OutDataLength)
680   Записывает в *OutDataLength значение (int32)BytesWritten
683 Возвращает (BytesWritten == DataLength)
```

<a id="sym-1204527"></a>

## FUnixPlatformProcess::CreateRunnableThread

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 686 · function

```
FRunnableThread * FUnixPlatformProcess::CreateRunnableThread()
```

AST · строки 686–689

```
688 Возвращает new FRunnableThreadUnix()
```

<a id="sym-1204528"></a>

## FUnixPlatformProcess::CanLaunchURL

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 691 · function

```
bool FUnixPlatformProcess::CanLaunchURL(const TCHAR * URL)
```

Результат определяет оператор != для левого операнда URL и правого операнда nullptr.

AST · строки 691–694

```
693 Возвращает URL != nullptr
```

<a id="sym-1204529"></a>

## FUnixPlatformProcess::LaunchURL

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 696 · function

```
void FUnixPlatformProcess::LaunchURL(const TCHAR * URL,const TCHAR * Parms,FString * Error)
```

AST · строки 696–714

```
698 Если (FCoreDelegates::ShouldLaunchUrl.IsBound() && !FCoreDelegates::ShouldLaunchUrl.Execute(URL))
700   Если (Error)
702     Записывает в *Error значение TEXT("LaunchURL cancelled by delegate")
704   Завершает вызов без значения
708 Объявляет — pid_t pid = fork();
709 Вызывает UE_LOGF(LogHAL, Verbose, "FUnixPlatformProcess::LaunchURL: '%ls'", URL)
710 Если (pid == 0)
712   Вызывает exit(execl("/usr/bin/xdg-open", "xdg-open", TCHAR_TO_UTF8(URL), (char *)0))
```

<a id="sym-1204530"></a>

## FChildWaiterThread::FChildWaiterThread

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 731 · function

```
FChildWaiterThread::FChildWaiterThread(pid_t InChildPid)
```

AST · строки 731–738

```
732 Инициализирует — : ChildPid(InChildPid)
735 Вызывает ChildWaiterThreadsArrayGuard.Lock()
736 Вызывает ChildWaiterThreadsArray.Add(this)
737 Вызывает ChildWaiterThreadsArrayGuard.Unlock()
```

<a id="sym-1204531"></a>

## FChildWaiterThread::~FChildWaiterThread

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 740 · function

```
FChildWaiterThread::~FChildWaiterThread()
```

AST · строки 740–746

```
743 Вызывает ChildWaiterThreadsArrayGuard.Lock()
744 Вызывает ChildWaiterThreadsArray.RemoveSingle(this)
745 Вызывает ChildWaiterThreadsArrayGuard.Unlock()
```

<a id="sym-1204532"></a>

## FChildWaiterThread::Run

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 748 · function

```
uint32 FChildWaiterThread::Run()
```

AST · строки 748–771

```
750 Цикл — for(;;) // infinite loop in case we get EINTR and have to repeat
752   Объявляет — siginfo_t SignalInfo;
753   Если (waitid(P_PID, ChildPid, &SignalInfo, WEXITED))
755     Если (errno != EINTR)
757       Объявляет — int ErrNo = errno;
758       Вызывает UE_LOGF(LogHAL, Fatal, "FChildWaiterThread::Run(): waitid for pid %d failed (errno=%d, %ls)", static_cast< int32 >(ChildPid), ErrNo, UTF8_TO_TCHAR(strerror(ErrNo)))
760       Выходит из ближайшего цикла или switch — break;
763   Иначе
765     Вызывает check(SignalInfo.si_pid == ChildPid)
766     Выходит из ближайшего цикла или switch — break;
770 Возвращает 0
```

<a id="sym-1204533"></a>

## FChildWaiterThread::Exit

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 773 · function

```
void FChildWaiterThread::Exit()
```

AST · строки 773–777

```
776 Операция — delete this
```

<a id="sym-1204534"></a>

## UnixPlatformProcess::AttemptToMakeExecIfNotAlready

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 796 · function

```
bool UnixPlatformProcess::AttemptToMakeExecIfNotAlready(const FString & AbsoluteFilename)
```

AST · строки 796–836

```
798 Объявляет — bool bWorthTryingToExecute = true;
800 Объявляет — FTCHARToUTF8 AbsoluteFilenameUTF8Buffer(*AbsoluteFilename);
801 Объявляет — const char* AbsoluteFilenameUTF8 = AbsoluteFilenameUTF8Buffer.Get();
803 Объявляет — struct stat FilePerms;
804 Если (UNLIKELY(stat(AbsoluteFilenameUTF8, &FilePerms) == -1))
806   Объявляет — int ErrNo = errno;
807   Вызывает UE_LOGF(LogHAL, Warning, "UnixPlatformProcess::AttemptToMakeExecIfNotAlready: could not stat '%ls', errno=%d (%ls)", *AbsoluteFilename, ErrNo, UTF8_TO_TCHAR(strerror(ErrNo)) )
813 Иначе
817   Если ((FilePerms.st_mode & (S_IXUSR | S_IXGRP | S_IXOTH)) == 0)
820     Если (chmod(AbsoluteFilenameUTF8, FilePerms.st_mode | S_IXUSR) == -1)
822       Объявляет — int ErrNo = errno;
823       Вызывает UE_LOGF(LogHAL, Warning, "UnixPlatformProcess::AttemptToMakeExecIfNotAlready: could not chmod +x '%ls', errno=%d (%ls)", *AbsoluteFilename, ErrNo, UTF8_TO_TCHAR(strerror(ErrNo)) )
830       Записывает в bWorthTryingToExecute значение false
835 Возвращает bWorthTryingToExecute
```

<a id="sym-1204535"></a>

## FUnixPlatformProcess::CreateProc

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 839 · function

```
FProcHandle FUnixPlatformProcess::CreateProc(const TCHAR * URL,const TCHAR * Parms,bool bLaunchDetached,bool bLaunchHidden,bool bLaunchReallyHidden,uint32 * OutProcessID,int32 PriorityModifier,const TCHAR * OptionalWorkingDirectory,void * PipeWriteChild,void * PipeReadChild)
```

Возвращает результат CreateProcInternal с аргументами URL, Parms, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, OutProcessID, PriorityModifier, OptionalWorkingDirectory, PipeWriteChild, PipeReadChild, PipeWriteChild, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 839–844

```
843 Возвращает CreateProcInternal(URL, Parms, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, OutProcessID, PriorityModifier, OptionalWorkingDirectory, PipeWriteChild, PipeReadChild, PipeWriteChild, false)
```

<a id="sym-1204536"></a>

## FUnixPlatformProcess::CreateProc

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 846 · function

```
FProcHandle FUnixPlatformProcess::CreateProc(const TCHAR * URL,const TCHAR * Parms,bool bLaunchDetached,bool bLaunchHidden,bool bLaunchReallyHidden,uint32 * OutProcessID,int32 PriorityModifier,const TCHAR * OptionalWorkingDirectory,void * PipeWriteChild,void * PipeReadChild,void * PipeStdErrChild)
```

Возвращает результат CreateProcInternal с аргументами URL, Parms, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, OutProcessID, PriorityModifier, OptionalWorkingDirectory, PipeWriteChild, PipeReadChild, PipeStdErrChild, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 846–849

```
848 Возвращает CreateProcInternal(URL, Parms, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, OutProcessID, PriorityModifier, OptionalWorkingDirectory, PipeWriteChild, PipeReadChild, PipeStdErrChild, false)
```

<a id="sym-1204537"></a>

## FUnixPlatformProcess::CreateProc

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 851 · function

```
TTuple<FProcHandle,UE::HAL::EProcessId> FUnixPlatformProcess::CreateProc(const UE::HAL::FProcessStartInfo & StartInfo)
```

AST · строки 851–856

```
853 Объявляет — uint32 Id;
854 Объявляет — FProcHandle Handle = CreateProcInternal(StartInfo.Uri, StartInfo.Arguments, StartInfo.bDetached, false, StartInfo.bHidden, &Id, StartInfo.PriorityModifier, StartInfo.WorkingDirectory, StartInfo.StdOut, StartInfo.StdIn, StartInfo.StdErr, StartInfo.bInheritHandles);
855 Возвращает {Handle, UE::HAL::EProcessId{Id}}
```

<a id="sym-1204538"></a>

## MallocedUtf8FromString

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 858 · function

```
char * MallocedUtf8FromString(const FString & Str)
```

AST · строки 858–870

```
860 Объявляет — FTCHARToUTF8 AnsiBuffer(*Str);
861 Объявляет — const char* Ansi = AnsiBuffer.Get();
862 Объявляет — size_t AnsiSize = FCStringAnsi::Strlen(Ansi) + 1;
863 Вызывает check(AnsiSize)
865 Объявляет — char* Ret = reinterpret_cast<char*>(FMemory::Malloc(AnsiSize));
866 Вызывает check(Ret)
868 Вызывает FCStringAnsi::Strncpy(Ret, Ansi, AnsiSize)
869 Возвращает Ret
```

<a id="sym-1204539"></a>

## AddCmdLineArgumentTo

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 872 · function

```
bool AddCmdLineArgumentTo(char ** Argv,int & Argc,const FString & CurArg)
```

AST · строки 872–884

```
874 Если (Argc == PlatformProcessLimits::MaxArgvParameters)
876   Вызывает UE_LOGF(LogHAL, Warning, "FUnixPlatformProcess::CreateProc: too many (%d) commandline arguments passed, will only pass %d", Argc, PlatformProcessLimits::MaxArgvParameters)
878   Возвращает false
880 Записывает в Argv[Argc] значение MallocedUtf8FromString(CurArg)
881 Вызывает UE_LOGF(LogHAL, Verbose, "FUnixPlatformProcess::CreateProc: Argv[%d] = '%ls'", Argc, *CurArg)
882 Операция — Argc++
883 Возвращает true
```

<a id="sym-1204540"></a>

## ParseCmdLineToken

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 887 · function

```
bool ParseCmdLineToken(const TCHAR * token,bool & OutIsInString,bool & OutHasArg,FString & OutCurArg,bool & OutEOL)
```

AST · строки 887–931

```
889 Если (*token == TEXT('\0'))
891   Записывает в OutEOL значение true
892   Возвращает OutHasArg
895 Если (*token == TEXT('"'))
899   Если (OutIsInString)
902     Объявляет — FString temp(token + 1);
903     Объявляет — bool StartDoubleDoubleQuote = !temp.IsEmpty() && !temp.StartsWith(TEXT(" ")) && !temp.StartsWith(TEXT("\n")) && !temp.StartsWith(TEXT("\r"));
904     Объявляет — bool EndDoubleDoubleQuote = OutCurArg.StartsWith(TEXT("\"")) && temp.StartsWith(TEXT("\""));
906     Если (StartDoubleDoubleQuote || EndDoubleDoubleQuote)
909       Обновляет OutCurArg операцией += с *token
910       Записывает в OutHasArg значение true
912       Возвращает false
916   Записывает в OutIsInString значение !OutIsInString
917   Записывает в OutHasArg значение true
918   Возвращает false
921 Если (*token == TEXT(' ') && !OutIsInString)
923   Возвращает OutHasArg
927 Обновляет OutCurArg операцией += с *token
928 Записывает в OutHasArg значение true
930 Возвращает false
```

<a id="sym-1204541"></a>

## FUnixPlatformProcess::CreateProcInternal

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 933 · function

```
FProcHandle FUnixPlatformProcess::CreateProcInternal(const TCHAR * URL,const TCHAR * Parms,bool bLaunchDetached,bool bLaunchHidden,bool bLaunchReallyHidden,uint32 * OutProcessID,int32 PriorityModifier,const TCHAR * OptionalWorkingDirectory,void * PipeWriteChild,void * PipeReadChild,void * PipeStdErrChild,bool bInheritHandles)
```

AST · строки 933–1215

```
937 Объявляет — FString ProcessPath = URL;
945 Объявляет — int32 PathSepIdx = INDEX_NONE;
946 Объявляет — const bool bInputHasPathSep = ProcessPath.FindChar(TEXT('/'), PathSepIdx);
947 Объявляет — bool bAbsolutePath = PathSepIdx == 0;
949 Если (!bAbsolutePath)
951   Объявляет — const FString CandidatePath = FPaths::ConvertRelativePathToFull(ProcessPath);
952   Если (bInputHasPathSep || FPaths::FileExists(CandidatePath))
954     Записывает в ProcessPath значение CandidatePath
955     Записывает в bAbsolutePath значение true
960 Если (bAbsolutePath)
962   Если (!FPaths::FileExists(ProcessPath))
964     Вызывает UE_LOGF(LogHAL, Error, "FUnixPlatformProcess::CreateProc: File does not exist (%ls)", *ProcessPath)
965     Возвращает FProcHandle()
968   Если (!UnixPlatformProcess::AttemptToMakeExecIfNotAlready(ProcessPath))
970     Вызывает UE_LOGF(LogHAL, Error, "FUnixPlatformProcess::CreateProc: File not executable (%ls)", *ProcessPath)
971     Возвращает FProcHandle()
975 Если (Parms == nullptr)
977   Записывает в Parms значение TEXT("")
980 Объявляет — const FString Commandline = FString::Printf(TEXT("\"%s\" %s"), *ProcessPath, Parms);
981 Вызывает UE_LOGF(LogHAL, Verbose, "FUnixPlatformProcess::CreateProc: '%ls'", *Commandline)
983 Объявляет — int Argc = 1;
984 Объявляет — char* Argv[PlatformProcessLimits::MaxArgvParameters + 1] = { NULL };
985 Записывает в Argv[0] значение MallocedUtf8FromString(ProcessPath)
986 Объявляет — struct CleanupArgvOnExit { int Argc; char** Argv; // relying on it being long enough to hold Argc elements CleanupArgvOnExit(int InArgc, char* InArgv[]) : Argc(InArgc) , Argv(InArgv) {} ~CleanupArgvOnExit() { for (int Idx = 0; Idx < Argc; ++Idx) { FMemory::Free(Argv[Idx]); } } } CleanupGuard(Argc, Argv);
1005 Вызывает UE_LOGF(LogHAL, Verbose, "FUnixPlatformProcess::CreateProc: ProcessPath = '%ls' Parms = '%ls'", *ProcessPath, Parms)
1006 Объявляет — FString CurArg;
1007 Объявляет — const TCHAR* CurChar = Parms;
1008 Объявляет — bool IsInString = false;
1009 Объявляет — bool HasArg = false;
1010 Объявляет — bool EOL = false;
1013 Цикл с условием — while (!EOL)
1015   Если (ParseCmdLineToken(CurChar, IsInString, HasArg, CurArg, EOL))
1019     Если (!IsInString && !AddCmdLineArgumentTo(Argv, Argc, CurArg))
1021       Выходит из ближайшего цикла или switch — break;
1024     Записывает в HasArg значение false
1025     Вызывает CurArg.Reset(0)
1028   Операция — CurChar++
1031 Если (IsInString)
1033   Вызывает UE_LOGF(LogHAL, Warning, "FUnixPlatformProcess::CreateProc: mismatched quotes in command line (%ls %ls)", *ProcessPath, Parms)
1038 Записывает в Argv[Argc] значение NULL
1040 Объявляет — extern char ** environ;
1041 Объявляет — pid_t ChildPid = -1;
1043 Объявляет — posix_spawnattr_t SpawnAttr;
1044 Вызывает posix_spawnattr_init(&SpawnAttr)
1045 Объявляет — short int SpawnFlags = 0;
1050 Объявляет — sigset_t EmptySignalSet;
1051 Вызывает sigemptyset(&EmptySignalSet)
1052 Вызывает posix_spawnattr_setsigmask(&SpawnAttr, &EmptySignalSet)
1053 Обновляет SpawnFlags операцией |= с POSIX_SPAWN_SETSIGMASK
1055 Объявляет — sigset_t SetToDefaultSignalSet;
1056 Вызывает sigemptyset(&SetToDefaultSignalSet)
1057 Цикл — for (int SigNum = SIGRTMIN; SigNum <= SIGRTMAX; ++SigNum)
1059   Вызывает sigaddset(&SetToDefaultSignalSet, SigNum)
1061 Вызывает posix_spawnattr_setsigdefault(&SpawnAttr, &SetToDefaultSignalSet)
1062 Обновляет SpawnFlags операцией |= с POSIX_SPAWN_SETSIGDEF
1065 Обновляет SpawnFlags операцией |= с POSIX_SPAWN_SETPGROUP
1067 Объявляет — int PosixSpawnErrNo = -1;
1068 Если (PipeWriteChild || PipeReadChild || PipeStdErrChild)
1070   Объявляет — posix_spawn_file_actions_t FileActions;
1071   Вызывает posix_spawn_file_actions_init(&FileActions)
1073   Если (PipeWriteChild)
1075     Объявляет — const FPipeHandle* PipeReadHandle = reinterpret_cast<const FPipeHandle*>(PipeReadChild);
1076     Объявляет — const FPipeHandle* PipeWriteHandle = reinterpret_cast<const FPipeHandle*>(PipeWriteChild);
1079     Если (PipeReadChild && PipeWriteHandle->GetPairHandle() != PipeReadHandle->GetHandle())
1081       Вызывает posix_spawn_file_actions_addclose(&FileActions, PipeWriteHandle->GetPairHandle())
1083     Вызывает posix_spawn_file_actions_adddup2(&FileActions, PipeWriteHandle->GetHandle(), STDOUT_FILENO)
1086   Если (PipeReadChild)
1088     Объявляет — const FPipeHandle* PipeReadHandle = reinterpret_cast<const FPipeHandle*>(PipeReadChild);
1089     Объявляет — const FPipeHandle* PipeWriteHandle = reinterpret_cast<const FPipeHandle*>(PipeWriteChild);
1092     Если (PipeWriteChild && PipeReadHandle->GetPairHandle() != PipeWriteHandle->GetHandle())
1094       Вызывает posix_spawn_file_actions_addclose(&FileActions, PipeReadHandle->GetPairHandle())
1096     Вызывает posix_spawn_file_actions_adddup2(&FileActions, PipeReadHandle->GetHandle(), STDIN_FILENO)
1099   Если (PipeStdErrChild)
1101     Объявляет — const FPipeHandle* PipeStdErrorHandle = reinterpret_cast<const FPipeHandle*>(PipeStdErrChild);
1102     Вызывает posix_spawn_file_actions_adddup2(&FileActions, PipeStdErrorHandle->GetHandle(), STDERR_FILENO)
1105   Вызывает posix_spawnattr_setflags(&SpawnAttr, SpawnFlags)
1106   Записывает в PosixSpawnErrNo значение posix_spawnp(&ChildPid, TCHAR_TO_UTF8(*ProcessPath), &FileActions, &SpawnAttr, Argv, environ)
1107   Вызывает posix_spawn_file_actions_destroy(&FileActions)
1109 Иначе
1118   Обновляет SpawnFlags операцией |= с POSIX_SPAWN_USEVFORK
1120   Вызывает posix_spawnattr_setflags(&SpawnAttr, SpawnFlags)
1121   Записывает в PosixSpawnErrNo значение posix_spawnp(&ChildPid, TCHAR_TO_UTF8(*ProcessPath), nullptr, &SpawnAttr, Argv, environ)
1123 Вызывает posix_spawnattr_destroy(&SpawnAttr)
1125 Если (PosixSpawnErrNo != 0)
1127   Вызывает UE_LOGF(LogHAL, Error, "FUnixPlatformProcess::CreateProc: posix_spawnp() failed (%d, %s) Path: %ls, Parms: %ls", PosixSpawnErrNo, strerror(PosixSpawnErrNo), *ProcessPath, Parms)
1128   Возвращает FProcHandle()
1134 Если (PriorityModifier != 0)
1136   Записывает в errno значение 0
1137   Объявляет — int TheirCurrentPrio = getpriority(PRIO_PROCESS, ChildPid);
1139   Если (errno != 0)
1141     Объявляет — int ErrNo = errno;
1142     Вызывает UE_LOGF(LogHAL, Warning, "FUnixPlatformProcess::CreateProc: could not get child's priority, errno=%d (%ls)", ErrNo, UTF8_TO_TCHAR(strerror(ErrNo)) )
1148     Записывает в TheirCurrentPrio значение 0
1151   Объявляет — rlimit PrioLimits;
1152   Объявляет — int MaxPrio = 0;
1153   Если (getrlimit(RLIMIT_NICE, &PrioLimits) == -1)
1155     Объявляет — int ErrNo = errno;
1156     Вызывает UE_LOGF(LogHAL, Warning, "FUnixPlatformProcess::CreateProc: could not get priority limits (RLIMIT_NICE), errno=%d (%ls)", ErrNo, UTF8_TO_TCHAR(strerror(ErrNo)) )
1163   Иначе
1165     Записывает в MaxPrio значение 20 - PrioLimits.rlim_cur
1168   Объявляет — int NewPrio = TheirCurrentPrio;
1172   Объявляет — int PrioChange = 0;
1173   Если (PriorityModifier > 0)
1176     Записывает в PrioChange значение (PriorityModifier == 1) ? -10 : -15
1178   Иначе
1178     Если (PriorityModifier < 0)
1180       Записывает в PrioChange значение (PriorityModifier == -1) ? 5 : 10
1182   Обновляет NewPrio операцией += с PrioChange
1185   Записывает в NewPrio значение FMath::Min(19, NewPrio)
1186   Записывает в NewPrio значение FMath::Max(MaxPrio, NewPrio)
1188   Если (setpriority(PRIO_PROCESS, ChildPid, NewPrio) == -1)
1190     Объявляет — int ErrNo = errno;
1191     Вызывает UE_LOGF(LogHAL, Warning, "FUnixPlatformProcess::CreateProc: could not change child's priority (nice value) from %d to %d, errno=%d (%ls)", TheirCurrentPrio, NewPrio, ErrNo, UTF8_TO_TCHAR(strerror(ErrNo)) )
1197   Иначе
1199     Вызывает UE_LOGF(LogHAL, Verbose, "Changed child's priority (nice value) to %d (change from %d)", NewPrio, TheirCurrentPrio)
1203 Иначе
1205   Вызывает UE_LOGF(LogHAL, Verbose, "FUnixPlatformProcess::CreateProc: spawned child %d", ChildPid)
1208 Если (OutProcessID)
1210   Записывает в *OutProcessID значение ChildPid
1214 Возвращает FProcHandle(new FProcState(ChildPid, bLaunchDetached))
```

<a id="sym-1204542"></a>

## FUnixPlatformProcess::CreateProcInternal::CleanupArgvOnExit::CleanupArgvOnExit

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 991 · function

```
FUnixPlatformProcess::CreateProcInternal::CleanupArgvOnExit::CleanupArgvOnExit(int InArgc,char * InArgv[])
```

AST · строки 991–994

```
992 Инициализирует — : Argc(InArgc) , Argv(InArgv)
994 Пустое тело функции.
```

<a id="sym-1204543"></a>

## FUnixPlatformProcess::CreateProcInternal::CleanupArgvOnExit::~CleanupArgvOnExit

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 996 · function

```
FUnixPlatformProcess::CreateProcInternal::CleanupArgvOnExit::~CleanupArgvOnExit()
```

AST · строки 996–1002

```
998 Цикл — for (int Idx = 0; Idx < Argc; ++Idx)
1000   Вызывает FMemory::Free(Argv[Idx])
```

<a id="sym-1204544"></a>

## ReadProcessStartTime

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 1222 · function

```
uint64 ReadProcessStartTime(pid_t Pid)
```

AST · строки 1222–1281

```
1225 Объявляет — char StatPath[32];
1226 Вызывает FCStringAnsi::Sprintf(StatPath, "/proc/%d/stat", static_cast<int>(Pid))
1228 Объявляет — FILE* StatFile = fopen(StatPath, "r");
1229 Если (StatFile == nullptr)
1231   Возвращает 0
1235 Объявляет — char Line[1024];
1236 Объявляет — bool bReadOk = (fgets(Line, sizeof(Line), StatFile) != nullptr);
1237 Вызывает fclose(StatFile)
1239 Если (!bReadOk)
1241   Возвращает 0
1246 Объявляет — const char* CloseParen = strrchr(Line, ')');
1247 Если (CloseParen == nullptr)
1249   Возвращает 0
1254 Объявляет — const char* Pos = CloseParen + 1;
1255 Цикл — for (int Field = 3; Field < 22; ++Field)
1257   Цикл с условием — while (*Pos == ' ')
1259     Операция — ++Pos
1261   Если (*Pos == '\0')
1263     Возвращает 0
1265   Цикл с условием — while (*Pos != ' ' && *Pos != '\0')
1267     Операция — ++Pos
1270 Цикл с условием — while (*Pos == ' ')
1272   Операция — ++Pos
1275 Если (*Pos == '\0')
1277   Возвращает 0
1280 Возвращает static_cast<uint64>(strtoull(Pos, nullptr, 10))
```

<a id="sym-1204545"></a>

## ValidateOpenProcessHandle

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 1289 · function

```
bool ValidateOpenProcessHandle(const FProcHandle & Handle,pid_t & OutPid)
```

AST с фрагментами · строки 1289–1325

```
1291 Если (Handle.GetProcessInfo() != nullptr)
1293   Записывает в OutPid значение Handle.GetProcessInfo()->GetProcessId()
1294   Возвращает true
1297 Если (Handle.Get() == -1)
1299   Возвращает false
1302 Записывает в OutPid значение static_cast<pid_t>(Handle.Get())
1305 Если (Handle.OpenedStartTime == 0)
1307   Возвращает true
1310 Объявляет — uint64 CurrentStartTime = ReadProcessStartTime(OutPid);
1311 Если (CurrentStartTime == 0)
1314   Возвращает false
1317 Если (CurrentStartTime != Handle.OpenedStartTime)
1319   Вызывает UE_LOGF(LogHAL, Warning, "OpenProcess handle for pid %d detected PID reuse (starttime %" UINT64_FMT " vs %" UINT64_FMT "). Ignoring stale handle.", static_cast<int32>(OutPid), Handle.OpenedStartTime, CurrentStartTime)
1321   Возвращает false
1324 Возвращает true
```

<a id="sym-1204546"></a>

## FUnixPlatformProcess::OpenProcess

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 1327 · function

```
FProcHandle FUnixPlatformProcess::OpenProcess(uint32 ProcessID)
```

AST · строки 1327–1344

```
1329 Объявляет — pid_t Pid = static_cast< pid_t >(ProcessID);
1332 Объявляет — int KillResult = kill(Pid, 0);
1333 Вызывает check(KillResult != -1 || errno != EINVAL)
1337 Объявляет — bool bIsRunning = (KillResult == 0);
1338 Объявляет — FProcHandle Handle(bIsRunning ? Pid : -1);
1339 Если (bIsRunning)
1341   Записывает в Handle.OpenedStartTime значение ReadProcessStartTime(Pid)
1343 Возвращает Handle
```

<a id="sym-1204547"></a>

## FProcState::FProcState

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 1347 · function

```
FProcState::FProcState(pid_t InProcessId,bool bInFireAndForget)
```

AST · строки 1347–1354

```
1348 Инициализирует — : ProcessId(InProcessId) , bIsRunning(true) // assume it is , bHasBeenWaitedFor(false) , ReturnCode(-1) , bFireAndForget(bInFireAndForget)
1353 Пустое тело функции.
```

<a id="sym-1204548"></a>

## FProcState::~FProcState

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 1356 · function

```
FProcState::~FProcState()
```

AST · строки 1356–1391

```
1358 Если (!bFireAndForget)
1364   Если (bIsRunning)
1367     Вызывает UE_LOGF(LogHAL, Warning, "Closing a process handle while the process (pid=%d) is still running - we will block until it exits to prevent a zombie", GetProcessId() )
1371   Иначе
1371     Если (!bHasBeenWaitedFor)
1373       Вызывает UE_LOGF(LogHAL, Warning, "Closing a process handle of a process (pid=%d) that has not been wait()ed for - will wait() now to reap a zombie", GetProcessId() )
1378   Вызывает Wait()
1380 Иначе
1380   Если (IsRunning())
1383     Вызывает UE_LOGF(LogHAL, Verbose, "Process (pid=%d) is still running - we will reap it in a waiter thread, but the thread handle is going to be leaked.", GetProcessId() )
1387     Объявляет — FChildWaiterThread * WaiterRunnable = new FChildWaiterThread(GetProcessId());
1389     Объявляет — FRunnableThread * WaiterThread = FRunnableThread::Create(WaiterRunnable, *FString::Printf(TEXT("waitpid(%d)"), GetProcessId()), 32768 /* needs just a small stack */, TPri_BelowNormal);
```

<a id="sym-1204549"></a>

## FProcState::IsRunning

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 1393 · function

```
bool FProcState::IsRunning()
```

AST · строки 1393–1441

```
1395 Если (bIsRunning)
1397   Вызывает check(!bHasBeenWaitedFor)
1400   Объявляет — int KillResult = kill(GetProcessId(), 0);
1401   Вызывает check(KillResult != -1 || errno != EINVAL)
1403   Записывает в bIsRunning значение (KillResult == 0 || (KillResult == -1 && errno == EPERM))
1406   Если (bIsRunning)
1408     Цикл — for(;;) // infinite loop in case we get EINTR and have to repeat
1410       Объявляет — siginfo_t SignalInfo;
1411       Записывает в SignalInfo.si_pid значение 0
1412       Если (waitid(P_PID, GetProcessId(), &SignalInfo, WEXITED | WNOHANG | WNOWAIT))
1414         Если (errno != EINTR)
1416           Объявляет — int ErrNo = errno;
1417           Вызывает UE_LOGF(LogHAL, Fatal, "FUnixPlatformProcess::WaitForProc: waitid for pid %d failed (errno=%d, %ls)", static_cast< int32 >(GetProcessId()), ErrNo, UTF8_TO_TCHAR(strerror(ErrNo)))
1419           Выходит из ближайшего цикла или switch — break;
1422       Иначе
1424         Записывает в bIsRunning значение ( SignalInfo.si_pid != GetProcessId() )
1425         Выходит из ближайшего цикла или switch — break;
1433   Если (!bIsRunning)
1435     Вызывает UE_LOGF(LogHAL, Verbose, "Child %d is no longer running (zombie), Wait()ing immediately.", GetProcessId() )
1436     Вызывает Wait()
1440 Возвращает bIsRunning
```

<a id="sym-1204550"></a>

## FProcState::GetReturnCode

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 1443 · function

```
bool FProcState::GetReturnCode(int32 * ReturnCodePtr)
```

AST · строки 1443–1461

```
1445 Вызывает check(!bIsRunning || !"You cannot get a return code of a running process")
1446 Если (!bHasBeenWaitedFor)
1448   Вызывает Wait()
1451 Если (ReturnCode != -1)
1453   Если (ReturnCodePtr != NULL)
1455     Записывает в *ReturnCodePtr значение ReturnCode
1457   Возвращает true
1460 Возвращает false
```

<a id="sym-1204551"></a>

## FProcState::Wait

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 1463 · function

```
void FProcState::Wait()
```

AST · строки 1463–1494

```
1465 Если (bHasBeenWaitedFor)
1467   Завершает вызов без значения
1470 Цикл — for(;;) // infinite loop in case we get EINTR and have to repeat
1472   Объявляет — siginfo_t SignalInfo;
1473   Если (waitid(P_PID, GetProcessId(), &SignalInfo, WEXITED))
1475     Если (errno != EINTR)
1477       Объявляет — int ErrNo = errno;
1478       Вызывает UE_LOGF(LogHAL, Fatal, "FUnixPlatformProcess::WaitForProc: waitid for pid %d failed (errno=%d, %ls)", static_cast< int32 >(GetProcessId()), ErrNo, UTF8_TO_TCHAR(strerror(ErrNo)))
1480       Выходит из ближайшего цикла или switch — break;
1483   Иначе
1485     Вызывает check(SignalInfo.si_pid == GetProcessId())
1487     Записывает в ReturnCode значение (SignalInfo.si_code == CLD_EXITED) ? SignalInfo.si_status : -1
1488     Записывает в bHasBeenWaitedFor значение true
1489     Записывает в bIsRunning значение false
1490     Вызывает UE_LOGF(LogHAL, Verbose, "Child %d's return code is %d.", GetProcessId(), ReturnCode)
1491     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1204552"></a>

## FUnixPlatformProcess::IsProcRunning

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 1496 · function

```
bool FUnixPlatformProcess::IsProcRunning(FProcHandle & ProcessHandle)
```

AST · строки 1496–1513

```
1498 Объявляет — FProcState * ProcInfo = ProcessHandle.GetProcessInfo();
1499 Если (ProcInfo)
1501   Возвращает ProcInfo->IsRunning()
1504 Объявляет — pid_t Pid;
1505 Если (!ValidateOpenProcessHandle(ProcessHandle, Pid))
1507   Возвращает false
1510 Объявляет — int KillResult = kill(Pid, 0);
1511 Вызывает check(KillResult != -1 || errno != EINVAL)
1512 Возвращает (KillResult == 0)
```

<a id="sym-1204553"></a>

## FUnixPlatformProcess::WaitForProc

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 1515 · function

```
void FUnixPlatformProcess::WaitForProc(FProcHandle & ProcessHandle)
```

AST · строки 1515–1568

```
1517 Объявляет — FProcState * ProcInfo = ProcessHandle.GetProcessInfo();
1518 Если (ProcInfo)
1520   Вызывает ProcInfo->Wait()
1522 Иначе
1524   Объявляет — pid_t Pid;
1525   Если (!ValidateOpenProcessHandle(ProcessHandle, Pid))
1527     Завершает вызов без значения
1532   Объявляет — char StatusPath[48];
1533   Вызывает FCStringAnsi::Sprintf(StatusPath, "/proc/%d/status", static_cast<int>(Pid))
1534   Цикл с условием — while (true)
1536     Объявляет — FILE* StatusFile = fopen(StatusPath, "r");
1537     Если (StatusFile == nullptr)
1539       Выходит из ближайшего цикла или switch — break;
1542     Объявляет — bool bIsZombie = false;
1544     Объявляет — char Line[256];
1545     Цикл с условием — while (fgets(Line, sizeof(Line), StatusFile) != nullptr)
1547       Если (strncmp(Line, "State:", 6) == 0)
1550         Объявляет — const char* StateChar = Line + 6;
1551         Цикл с условием — while (*StateChar != '\0' && (*StateChar == '\t' || *StateChar == ' '))
1553           Операция — ++StateChar
1555         Записывает в bIsZombie значение (*StateChar == 'Z')
1556         Выходит из ближайшего цикла или switch — break;
1559     Вызывает fclose(StatusFile)
1561     Если (bIsZombie)
1563       Выходит из ближайшего цикла или switch — break;
1565     Вызывает FPlatformProcess::Sleep(0.05f)
```

<a id="sym-1204554"></a>

## FUnixPlatformProcess::CloseProc

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 1570 · function

```
void FUnixPlatformProcess::CloseProc(FProcHandle & ProcessHandle)
```

AST · строки 1570–1577

```
1573 Объявляет — FProcState * ProcInfo = ProcessHandle.GetProcessInfo();
1574 Вызывает ProcessHandle.Reset()
1576 Операция — delete ProcInfo
```

<a id="sym-1204555"></a>

## FUnixPlatformProcess::TerminateProc

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 1579 · function

```
void FUnixPlatformProcess::TerminateProc(FProcHandle & ProcessHandle,bool KillTree)
```

AST · строки 1579–1718

```
1581 Объявляет — FProcState* ProcInfo = ProcessHandle.GetProcessInfo();
1583 Объявляет — pid_t RootPid = -1;
1584 Если (ProcInfo != nullptr)
1586   Записывает в RootPid значение ProcInfo->GetProcessId()
1588 Иначе
1588   Если (!ValidateOpenProcessHandle(ProcessHandle, RootPid))
1590     Завершает вызов без значения
1593 Если (KillTree && RootPid != -1)
1598   Объявляет — TArray<pid_t> ToKill;
1599   Вызывает ToKill.Add(RootPid)
1600   Если (kill(RootPid, SIGSTOP) == -1 && errno != ESRCH)
1602     Объявляет — int ErrNo = errno;
1603     Вызывает UE_LOGF(LogHAL, Warning, "TerminateProc KillTree: SIGSTOP to root pid %d failed (errno=%d, %s)", static_cast<int32>(RootPid), ErrNo, strerror(ErrNo))
1608   Цикл — for (int32 Pass = 0; Pass < 2; ++Pass)
1611     Объявляет — TArray<TPair<pid_t, pid_t>> AllProcs;
1613     Объявляет — DIR* ProcDir = opendir("/proc");
1614     Если (ProcDir == nullptr)
1616       Объявляет — int ErrNo = errno;
1617       Вызывает UE_LOGF(LogHAL, Warning, "TerminateProc KillTree: unable to open /proc (errno=%d, %s) -- will kill root process (pid %d) but cannot discover child processes.", ErrNo, strerror(ErrNo), static_cast<int32>(RootPid))
1619       Выходит из ближайшего цикла или switch — break;
1621     Иначе
1623       Объявляет — struct dirent* Entry;
1624       Цикл с условием — while ((Entry = readdir(ProcDir)) != nullptr)
1626         Объявляет — const char* Name = Entry->d_name;
1627         Если (!FCStringAnsi::IsNumeric(Name))
1629           Переходит к следующей итерации — continue;
1632         Объявляет — pid_t Pid = static_cast<pid_t>(FCStringAnsi::Atoi(Name));
1633         Если (Pid == 0)
1635           Переходит к следующей итерации — continue;
1639         Объявляет — char StatusPath[48];
1640         Вызывает FCStringAnsi::Sprintf(StatusPath, "/proc/%d/status", static_cast<int>(Pid))
1642         Объявляет — FILE* StatusFile = fopen(StatusPath, "r");
1643         Если (StatusFile == nullptr)
1645           Переходит к следующей итерации — continue;
1648         Объявляет — pid_t ParentPid = -1;
1649         Объявляет — char Line[128];
1650         Цикл с условием — while (fgets(Line, sizeof(Line), StatusFile) != nullptr)
1652           Если (strncmp(Line, "PPid:", 5) == 0)
1654             Записывает в ParentPid значение static_cast<pid_t>(FCStringAnsi::Atoi(Line + 5))
1655             Выходит из ближайшего цикла или switch — break;
1658         Вызывает fclose(StatusFile)
1660         Если (ParentPid >= 0)
1662           Вызывает AllProcs.Emplace(Pid, ParentPid)
1665       Вызывает closedir(ProcDir)
1670     Цикл — for (int32 QueueIdx = 0; QueueIdx < ToKill.Num(); ++QueueIdx)
1672       Объявляет — pid_t CurrentPid = ToKill[QueueIdx];
1673       Перебор — for (const TPair<pid_t, pid_t>& Proc : AllProcs)
1675         Если (Proc.Value == CurrentPid && !ToKill.Contains(Proc.Key))
1677           Вызывает ToKill.Add(Proc.Key)
1678           Если (kill(Proc.Key, SIGSTOP) == -1 && errno != ESRCH)
1680             Объявляет — int ErrNo = errno;
1681             Вызывает UE_LOGF(LogHAL, Warning, "TerminateProc KillTree: SIGSTOP to pid %d failed (errno=%d, %s)", static_cast<int32>(Proc.Key), ErrNo, strerror(ErrNo))
1690   Цикл — for (int32 Index = ToKill.Num() - 1; Index >= 0; --Index)
1692     Если (kill(ToKill[Index], SIGTERM) == -1 && errno != ESRCH)
1694       Объявляет — int ErrNo = errno;
1695       Вызывает UE_LOGF(LogHAL, Warning, "TerminateProc KillTree: SIGTERM to pid %d failed (errno=%d, %s)", static_cast<int32>(ToKill[Index]), ErrNo, strerror(ErrNo))
1701   Цикл — for (int32 Index = ToKill.Num() - 1; Index >= 0; --Index)
1703     Если (kill(ToKill[Index], SIGCONT) == -1 && errno != ESRCH)
1705       Объявляет — int ErrNo = errno;
1706       Вызывает UE_LOGF(LogHAL, Warning, "TerminateProc KillTree: SIGCONT to pid %d failed (errno=%d, %s)", static_cast<int32>(ToKill[Index]), ErrNo, strerror(ErrNo))
1710   Завершает вызов без значения
1713 Если (RootPid != -1)
1715   Объявляет — int KillResult = kill(RootPid, SIGTERM);
1716   Вызывает check(KillResult != -1 || errno != EINVAL)
```

<a id="sym-1204556"></a>

## FUnixPlatformProcess::WaitAndFork

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 1736 · function

```
FGenericPlatformProcess::EWaitAndForkResult FUnixPlatformProcess::WaitAndFork()
```

AST · строки 1736–2096

```
1738 Операция — #define WAIT_AND_FORK_QUEUE_LENGTH 4096
1739 Ветка препроцессора — #ifndef WAIT_AND_FORK_PARENT_SHUTDOWN_EXIT_CODE
1740   Операция — #define WAIT_AND_FORK_PARENT_SHUTDOWN_EXIT_CODE 0
1742 Ветка препроцессора — #ifndef WAIT_AND_FORK_RESPONSE_TIMEOUT_EXIT_CODE
1743   Операция — #define WAIT_AND_FORK_RESPONSE_TIMEOUT_EXIT_CODE 1
1747 Если (FPlatformProcess::SupportsMultithreading())
1749   Возвращает EWaitAndForkResult::Error
1752 Операция — struct FForkSignalData { FForkSignalData() = default; FForkSignalData(int32 InSignal, double InSeconds) : SignalValue(InSignal), TimeSeconds(InSeconds) {} int32 SignalValue = 0; double TimeSeconds = 0.0; }
1761 Объявляет — static TCircularQueue<FForkSignalData> WaitAndForkSignalQueue(WAIT_AND_FORK_QUEUE_LENGTH);
1765 Объявляет — int32 NumForks = 0;
1766 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-NumForks="), NumForks)
1767 Если (NumForks > 0)
1769   Цикл — for (int32 ForkIdx = 0; ForkIdx < NumForks; ++ForkIdx)
1771     Вызывает WaitAndForkSignalQueue.Enqueue(FForkSignalData(ForkIdx + 1, FPlatformTime::Seconds()))
1776 Объявляет — FString ChildParametersPath;
1777 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-WaitAndForkCmdLinePath="), ChildParametersPath)
1778 Если (!ChildParametersPath.IsEmpty())
1780   Объявляет — bool bDirExists = IFileManager::Get().DirectoryExists(*ChildParametersPath);
1781   Если (!bDirExists)
1783     Вызывает UE_LOGF(LogFork, Fatal, "Path referred to by -WaitAndForkCmdLinePath does not exist: %ls", *ChildParametersPath)
1788 Объявляет — const bool bRequireResponseSignal = FParse::Param(FCommandLine::Get(), TEXT("WaitAndForkRequireResponse"));
1790 Объявляет — double WaitAndForkResponseTimeout = -1.0;
1791 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-WaitAndForkResponseTimeout="), WaitAndForkResponseTimeout)
1792 Если (WaitAndForkResponseTimeout > 0.0)
1794   Вызывает UE_LOGF(LogFork, Log, "WaitAndFork setting WaitAndForkResponseTimeout to %0.2f seconds.", WaitAndForkResponseTimeout)
1797 Вызывает FCoreDelegates::OnParentBeginFork.Broadcast()
1801 Объявляет — struct sigaction Action;
1802 Вызывает FMemory::Memzero(Action)
1803 Вызывает sigfillset(&Action.sa_mask)
1804 Записывает в Action.sa_flags значение SA_SIGINFO | SA_RESTART | SA_ONSTACK
1805 Записывает в Action.sa_sigaction значение [](int32 Signal, siginfo_t* Info, void* Context) { if (Signal == WAIT_AND_FORK_QUEUE_SIGNAL && Info) { WaitAndForkSignalQueue.Enqueue(FForkSignalData(Info->si_value.sival_int, FPlatformTime::Seconds())); } }
1811 Вызывает sigaction(WAIT_AND_FORK_QUEUE_SIGNAL, &Action, nullptr)
1814 Вызывает UE_LOGF(LogFork, Log, "   *** WaitAndFork awaiting signal %d to process pid %d create child processes... ***", WAIT_AND_FORK_QUEUE_SIGNAL, FPlatformProcess::GetCurrentProcessId())
1815 Вызывает GLog->Flush()
1817 Операция — struct FMemoryStatsHolder { double AvailablePhysical = 0.0; double PeakUsedPhysical = 0.0; double PeakUsedVirtual = 0.0; constexpr double ByteToMiB(uint64 InBytes) { return static_cast<double>(InBytes) / (1024.0 * 1024.0); } FMemoryStatsHolder(const FPlatformMemoryStats& PlatformStats) : AvailablePhysical(ByteToMiB(PlatformStats.AvailablePhysical)) , PeakUsedPhysical(ByteToMiB(PlatformStats.PeakUsedPhysical)) , PeakUsedVirtual(ByteToMiB(PlatformStats.PeakUsedVirtual)) { } }
1832 Объявляет — TOptional<FMemoryStatsHolder> PreviousMasterMemStats;
1834 Если (UnixPlatformProcess::GLogMemoryStatsWhenForking)
1836   Записывает в PreviousMasterMemStats значение FMemoryStatsHolder(FPlatformMemory::GetStats())
1839 Объявляет — EWaitAndForkResult RetVal = EWaitAndForkResult::Parent;
1840 Операция — struct FPidAndSignal { pid_t Pid; int32 SignalValue; FPidAndSignal() : SignalValue(0) {} FPidAndSignal(pid_t InPid, int32 InSignalValue) : Pid(InPid), SignalValue(InSignalValue) {} }
1848 Объявляет — TArray<FPidAndSignal> AllChildren;
1849 Вызывает AllChildren.Reserve(1024)
1850 Объявляет — bool ChildBreakOut = false;
1851 Цикл с условием — while ( !ChildBreakOut && !IsEngineExitRequested() )
1853   Вызывает BeginExitIfRequested()
1855   Объявляет — float SpawnDelay = FMath::Max(0, UnixPlatformProcess::CVarForkParentSpawnDelay.GetValueOnAnyThread());
1856   Объявляет — int BatchCount = FMath::Max(1,UnixPlatformProcess::CVarForkBatchSize.GetValueOnAnyThread());
1857   Объявляет — FForkSignalData SignalData;
1858   Если ( !WaitAndForkSignalQueue.IsEmpty() )
1860     Вызывает UE_LOGF(LogFork, Log, "[Parent] WaitAndForkSignalQueue has %d signals to execute. Sleeping for %f secs before processing", WaitAndForkSignalQueue.Count(), SpawnDelay)
1863     Вызывает FPlatformProcess::Sleep(SpawnDelay)
1866     Цикл с условием — while ( !ChildBreakOut && !IsEngineExitRequested() && BatchCount > 0 )
1869       Объявляет — sigset_t OldSigMask, NewSigMask;
1870       Вызывает sigfillset(&NewSigMask)
1871       Объявляет — int MaskResult = sigprocmask(SIG_BLOCK, &NewSigMask, &OldSigMask);
1872       Объявляет — bool HasWaitingSignals = WaitAndForkSignalQueue.Dequeue(SignalData);
1874       Если ( MaskResult == 0 )
1877         Вызывает sigprocmask(SIG_SETMASK, &OldSigMask, nullptr)
1880       Если (!HasWaitingSignals)
1883         Выходит из ближайшего цикла или switch — break;
1886       Объявляет — uint16 Cookie = (SignalData.SignalValue >> 16) & 0xffff;
1887       Объявляет — uint16 ChildIdx = SignalData.SignalValue & 0xffff;
1889       Вызывает FCoreDelegates::OnParentPreFork.Broadcast()
1891       Вызывает UE_LOGF(LogFork, Log, "[Parent] WaitAndFork processing child request %04hx-%04hx received at: %ls", Cookie, ChildIdx, *UnixPlatformProcess::GetReadableTime(FPlatformTime::Seconds() - SignalData.TimeSeconds))
1893       Если (UnixPlatformProcess::GLogMemoryStatsWhenForking)
1895         Объявляет — FMemoryStatsHolder CurrentMasterMemStats(FPlatformMemory::GetStats());
1896         Вызывает UE_LOGF(LogFork, Log, "[Parent] MemoryStats PreFork: AvailablePhysical: %.02fMiB (%+.02fMiB), PeakPhysical: %.02fMiB, PeakVirtual: %.02fMiB", CurrentMasterMemStats.AvailablePhysical, (CurrentMasterMemStats.AvailablePhysical - PreviousMasterMemStats->AvailablePhysical), CurrentMasterMemStats.PeakUsedPhysical, CurrentMasterMemStats.PeakUsedVirtual )
1901         Записывает в PreviousMasterMemStats значение CurrentMasterMemStats
1905       Вызывает GLog->Flush()
1908       Вызывает FForkProcessHelper::LowLevelPreFork()
1910       Объявляет — pid_t ChildPID = fork();
1913       Если (ChildPID == -1)
1919         Объявляет — int ErrNo = errno;
1920         Вызывает UE_LOGF(LogFork, Error, "WaitAndFork failed to fork! fork() error:%d", ErrNo)
1922       Иначе
1922         Если (ChildPID == 0)
1925           Вызывает FForkProcessHelper::LowLevelPostForkChild(ChildIdx)
1927           Если (FPlatformMemory::HasForkPageProtectorEnabled())
1929             Вызывает UE::FForkPageProtector::OverrideGMalloc()
1930             Вызывает UE::FForkPageProtector::Get().ProtectMemoryRegions()
1934           Вызывает GLog->TearDown()
1937           Вызывает FUnixTLS::ClearThreadIdTLS()
1938           Записывает в GGameThreadId значение FUnixTLS::GetCurrentThreadId()
1941           Если (!ChildParametersPath.IsEmpty() && ChildIdx > 0)
1943             Объявляет — FString NewCmdLine;
1944             Объявляет — const FString CmdLineFilename = ChildParametersPath / FString::Printf(TEXT("%d"), ChildIdx);
1945             Вызывает FFileHelper::LoadFileToString(NewCmdLine, *CmdLineFilename)
1946             Если (!NewCmdLine.IsEmpty())
1948               Вызывает FCommandLine::Set(*NewCmdLine)
1950             Иначе
1952               Вызывает UE_LOGF(LogFork, Error, "[Child] WaitAndFork child %04hx-%04hx failed to set command line from: %ls", Cookie, ChildIdx, *CmdLineFilename)
1957           Вызывает FPlatformOutputDevices::SetupOutputDevices()
1958           Вызывает GLog->SetCurrentThreadAsPrimaryThread()
1962           Если (ChildIdx > 0)
1964             Если (prctl(PR_SET_NAME, TCHAR_TO_UTF8(*FString::Printf(TEXT("DS-%04hx-%04hx"), Cookie, ChildIdx))) != 0)
1966               Объявляет — int ErrNo = errno;
1967               Вызывает UE_LOGF(LogFork, Fatal, "[Child] WaitAndFork failed to set process name with prctl! error:%d", ErrNo)
1972           Вызывает UnixCrashReporterTracker::RemoveValidCrashReportTickerForChildProcess()
1975           Если (bRequireResponseSignal && (ChildIdx == 0 || ChildIdx > NumForks))
1977             Объявляет — static bool bResponseReceived = false;
1978             Объявляет — struct sigaction Action;
1979             Вызывает FMemory::Memzero(Action)
1980             Вызывает sigfillset(&Action.sa_mask)
1981             Записывает в Action.sa_flags значение SA_SIGINFO | SA_RESTART | SA_ONSTACK
1982             Записывает в Action.sa_sigaction значение [](int32 Signal, siginfo_t* Info, void* Context) { if (Signal == WAIT_AND_FORK_RESPONSE_SIGNAL) { bResponseReceived = true; } }
1988             Вызывает sigaction(WAIT_AND_FORK_RESPONSE_SIGNAL, &Action, nullptr)
1990             Объявляет — const double StartChildWaitSeconds = FPlatformTime::Seconds();
1992             Вызывает UE_LOGF(LogFork, Log, "[Child] WaitAndFork child %04hx-%04hx waiting for signal %d to proceed.", Cookie, ChildIdx, WAIT_AND_FORK_RESPONSE_SIGNAL)
1994             Цикл с условием — while (!IsEngineExitRequested() && !bResponseReceived)
1996               Вызывает UE_LOGF(LogFork, Verbose, "[Child] WaitAndFork child %04hx-%04hx signal %d not received. Sleeping for 1sec.", Cookie, ChildIdx, WAIT_AND_FORK_RESPONSE_SIGNAL)
1998               Вызывает FPlatformProcess::Sleep(1)
2001               Если ((WaitAndForkResponseTimeout > 0.0) && ((FPlatformTime::Seconds() - StartChildWaitSeconds) > WaitAndForkResponseTimeout))
2003                 Вызывает UE_LOGF(LogFork, Error, "[Child] WaitAndFork child %04hx-%04hx has exceeded WAIT_AND_FORK_RESPONSE_SIGNAL timeout", Cookie, ChildIdx)
2004                 Вызывает FPlatformMisc::RequestExitWithStatus(true, WAIT_AND_FORK_RESPONSE_TIMEOUT_EXIT_CODE)
2005                 Выходит из ближайшего цикла или switch — break;
2009             Вызывает FMemory::Memzero(Action)
2010             Вызывает sigaction(WAIT_AND_FORK_RESPONSE_SIGNAL, &Action, nullptr)
2013           Вызывает UE_LOGF(LogFork, Log, "[Child] WaitAndFork child process %04hx-%04hx has started with pid %d.", Cookie, ChildIdx, GetCurrentProcessId())
2014           Вызывает FApp::PrintStartupLogMessages()
2016           Записывает в OnEndFrameHandle значение FCoreDelegates::OnEndFrame.AddStatic(FUnixPlatformProcess::OnChildEndFramePostFork)
2017           Вызывает FCoreDelegates::OnPostFork.Broadcast(EForkProcessRole::Child)
2019           Ветка препроцессора — #if UE_CHECK_LARGE_ALLOCATIONS
2020             Если (CVarEnableLargeAllocationChecksAfterFork.GetValueOnAnyThread())
2022               Вызывает UE::Memory::Private::CVarEnableLargeAllocationChecks->Set(true)
2027           Записывает в RetVal значение EWaitAndForkResult::Child
2028           Записывает в ChildBreakOut значение true
2030         Иначе
2033           Вызывает FForkProcessHelper::LowLevelPostForkParent()
2036           Вызывает AllChildren.Emplace(ChildPID, SignalData.SignalValue)
2038           Вызывает FCoreDelegates::OnPostFork.Broadcast(EForkProcessRole::Parent)
2040           Вызывает UE_LOGF(LogFork, Log, "[Parent] WaitAndFork Successfully processed request %04hx-%04hx, made a child with pid %d! Total number of children: %d.", Cookie, ChildIdx, ChildPID, AllChildren.Num())
2042       Операция — BatchCount--
2045   Иначе
2047     Вызывает UE_LOGF(LogFork, Verbose, "[Parent] SignalQueue is empty. Sleeping for %f secs", UnixPlatformProcess::GParentSleepDurationInSec)
2050     Вызывает FPlatformProcess::Sleep(UnixPlatformProcess::GParentSleepDurationInSec)
2053     Цикл — for (int32 ChildIdx = AllChildren.Num() - 1; ChildIdx >= 0; --ChildIdx)
2055       Объявляет — const FPidAndSignal& ChildPidAndSignal = AllChildren[ChildIdx];
2057       Объявляет — int32 Status = 0;
2058       Объявляет — pid_t WaitResult = waitpid(ChildPidAndSignal.Pid, &Status, WNOHANG);
2059       Если (WaitResult == -1)
2061         Объявляет — int32 ErrNo = errno;
2062         Вызывает UE_LOGF(LogFork, Log, "[Parent] WaitAndFork unknown error while querying existance of child %d. Error:%d", ChildPidAndSignal.Pid, ErrNo)
2064       Иначе
2064         Если (WaitResult != 0)
2066           Объявляет — int32 ExitCode = WIFEXITED(Status) ? WEXITSTATUS(Status) : 0;
2067           Если (ExitCode != 0 && ExitCode == WAIT_AND_FORK_PARENT_SHUTDOWN_EXIT_CODE)
2069             Вызывает UE_LOGF(LogFork, Log, "[Parent] WaitAndFork child %d exited with return code %d, indicating that the parent process should shut down. Shutting down...", ChildPidAndSignal.Pid, WAIT_AND_FORK_PARENT_SHUTDOWN_EXIT_CODE)
2070             Вызывает RequestEngineExit(TEXT("Unix Child has exited"))
2072           Иначе
2072             Если (NumForks > 0 && ChildPidAndSignal.SignalValue > 0 && ChildPidAndSignal.SignalValue <= NumForks)
2074               Вызывает UE_LOGF(LogFork, Log, "[Parent] WaitAndFork child %d missing. This was NumForks child %d. Relaunching...", ChildPidAndSignal.Pid, ChildPidAndSignal.SignalValue)
2075               Вызывает WaitAndForkSignalQueue.Enqueue(FForkSignalData(ChildPidAndSignal.SignalValue, FPlatformTime::Seconds()))
2077             Иначе
2079               Вызывает UE_LOGF(LogFork, Log, "[Parent] WaitAndFork child %d missing. Removing from children list...", ChildPidAndSignal.Pid)
2082           Вызывает AllChildren.RemoveAt(ChildIdx, EAllowShrinking::No)
2090 Объявляет — struct sigaction Action;
2091 Вызывает FMemory::Memzero(Action)
2092 Вызывает sigaction(WAIT_AND_FORK_QUEUE_SIGNAL, &Action, nullptr)
2095 Возвращает RetVal
```

<a id="sym-1204557"></a>

## FUnixPlatformProcess::WaitAndFork::FForkSignalData::FForkSignalData

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 1754 · prototype

```
FUnixPlatformProcess::WaitAndFork::FForkSignalData::FForkSignalData()
```

Явное объявление · строки 1754–1754

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1204558"></a>

## FUnixPlatformProcess::WaitAndFork::FForkSignalData::FForkSignalData

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 1755 · function

```
FUnixPlatformProcess::WaitAndFork::FForkSignalData::FForkSignalData(int32 InSignal,double InSeconds)
```

AST · строки 1755–1755

```
1755 Инициализирует — : SignalValue(InSignal), TimeSeconds(InSeconds)
1755 Пустое тело функции.
```

<a id="sym-1204559"></a>

## FUnixPlatformProcess::WaitAndFork::__anona6bb7d660302

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 1805 · function

```
FUnixPlatformProcess::WaitAndFork::__anona6bb7d660302(int32 Signal, siginfo_t* Info, void* Context)
```

Лямбда AST · строки 1805–1810

```
1805 Захват лямбды — []
1806 Если (Signal == WAIT_AND_FORK_QUEUE_SIGNAL && Info)
1808   Вызывает WaitAndForkSignalQueue.Enqueue(FForkSignalData(Info->si_value.sival_int, FPlatformTime::Seconds()))
```

<a id="sym-1204560"></a>

## FUnixPlatformProcess::WaitAndFork::FMemoryStatsHolder::ByteToMiB

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 1823 · function

```
double FUnixPlatformProcess::WaitAndFork::FMemoryStatsHolder::ByteToMiB(uint64 InBytes)
```

AST · строки 1823–1823

```
1823 Возвращает static_cast<double>(InBytes) / (1024.0 * 1024.0)
```

<a id="sym-1204561"></a>

## FUnixPlatformProcess::WaitAndFork::FMemoryStatsHolder::FMemoryStatsHolder

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 1825 · function

```
FUnixPlatformProcess::WaitAndFork::FMemoryStatsHolder::FMemoryStatsHolder(const FPlatformMemoryStats & PlatformStats)
```

AST · строки 1825–1829

```
1826 Инициализирует — : AvailablePhysical(ByteToMiB(PlatformStats.AvailablePhysical)) , PeakUsedPhysical(ByteToMiB(PlatformStats.PeakUsedPhysical)) , PeakUsedVirtual(ByteToMiB(PlatformStats.PeakUsedVirtual))
1829 Пустое тело функции.
```

<a id="sym-1204562"></a>

## FUnixPlatformProcess::WaitAndFork::FPidAndSignal::FPidAndSignal

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 1845 · function

```
FUnixPlatformProcess::WaitAndFork::FPidAndSignal::FPidAndSignal()
```

AST · строки 1845–1845

```
1845 Инициализирует — : SignalValue(0)
1845 Пустое тело функции.
```

<a id="sym-1204563"></a>

## FUnixPlatformProcess::WaitAndFork::FPidAndSignal::FPidAndSignal

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 1846 · function

```
FUnixPlatformProcess::WaitAndFork::FPidAndSignal::FPidAndSignal(pid_t InPid,int32 InSignalValue)
```

AST · строки 1846–1846

```
1846 Инициализирует — : Pid(InPid), SignalValue(InSignalValue)
1846 Пустое тело функции.
```

<a id="sym-1204564"></a>

## FUnixPlatformProcess::WaitAndFork::__anona6bb7d660402

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 1982 · function

```
FUnixPlatformProcess::WaitAndFork::__anona6bb7d660402(int32 Signal, siginfo_t* Info, void* Context)
```

Лямбда AST · строки 1982–1987

```
1982 Захват лямбды — []
1983 Если (Signal == WAIT_AND_FORK_RESPONSE_SIGNAL)
1985   Записывает в bResponseReceived значение true
```

<a id="sym-1204565"></a>

## FUnixPlatformProcess::GetCurrentProcessId

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 2098 · function

```
uint32 FUnixPlatformProcess::GetCurrentProcessId()
```

Возвращает результат getpid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2098–2101

```
2100 Возвращает getpid()
```

<a id="sym-1204566"></a>

## FUnixPlatformProcess::GetCurrentCoreNumber

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 2103 · function

```
uint32 FUnixPlatformProcess::GetCurrentCoreNumber()
```

Возвращает результат sched_getcpu без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2103–2106

```
2105 Возвращает sched_getcpu()
```

<a id="sym-1204567"></a>

## FUnixPlatformProcess::SetCurrentWorkingDirectoryToBaseDir

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 2108 · function

```
void FUnixPlatformProcess::SetCurrentWorkingDirectoryToBaseDir()
```

AST · строки 2108–2116

```
2110 Ветка препроцессора — #if defined(DISABLE_CWD_CHANGES) && DISABLE_CWD_CHANGES != 0
2111   Вызывает check(false)
2112   Ветка препроцессора — #else
2113     Вызывает FPlatformMisc::CacheLaunchDir()
2114     Вызывает chdir(TCHAR_TO_ANSI(FPlatformProcess::BaseDir()))
```

<a id="sym-1204568"></a>

## FUnixPlatformProcess::GetCurrentWorkingDirectory

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 2118 · function

```
FString FUnixPlatformProcess::GetCurrentWorkingDirectory()
```

AST · строки 2118–2124

```
2121 Объявляет — ANSICHAR CurrentDir[UNIX_MAX_PATH] = { 0 };
2122 Операция — (void)getcwd(CurrentDir, sizeof(CurrentDir))
2123 Возвращает UTF8_TO_TCHAR(CurrentDir)
```

<a id="sym-1204569"></a>

## FUnixPlatformProcess::GetPerFrameProcessorUsage

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 2126 · function

```
bool FUnixPlatformProcess::GetPerFrameProcessorUsage(uint32 ProcessId,float & ProcessUsageFraction,float & IdleUsageFraction)
```

AST · строки 2126–2270

```
2128 Объявляет — static bool bProcStatPrintHasHappened = false;
2129 Объявляет — static bool bProcStatGetLinePrintHappened = false;
2130 Объявляет — static bool bProcStatParsePrintHappened = false;
2131 Объявляет — static bool bProcPIDPrintHappened = false;
2132 Объявляет — static bool bProcPIDParsePrintHappened = false;
2133 Объявляет — static uint64 PreviousTotalTicks = 0;
2134 Объявляет — static uint64 PreviousUserTimeTicks = 0;
2135 Объявляет — static uint64 PreviousSystemTimeTicks = 0;
2136 Объявляет — static uint64 PreviousChildUserTimeTicks = 0;
2137 Объявляет — static uint64 PreviousChildSystemTimeTicks = 0;
2139 Объявляет — uint64_t UserTime, NiceTime, SystemTime, SoftIRQTime, IRQTime, IdleTime, IOWaitTime;
2140 Объявляет — char CPUName[8];
2141 Объявляет — char PIDString[20];
2142 Объявляет — char Buffer[500];
2144 Объявляет — FILE* ProcStatFile = fopen("/proc/stat", "r");
2146 Если (ProcStatFile == nullptr)
2148   Вызывает UE_CLOGF(!bProcStatPrintHasHappened, LogUtilization, Verbose, "Failed to open /proc/stat.")
2149   Записывает в bProcStatPrintHasHappened значение true
2150   Возвращает false
2154 Если (fgets(Buffer, sizeof(Buffer), ProcStatFile) == nullptr)
2156   Вызывает UE_CLOGF(!bProcStatParsePrintHappened, LogUtilization, Verbose, "Failed to get the first line of /proc/stat.")
2157   Записывает в bProcStatParsePrintHappened значение true
2158   Вызывает fclose(ProcStatFile)
2159   Возвращает false
2162 Вызывает fclose(ProcStatFile)
2164 Объявляет — int Result = sscanf(Buffer, "%5s %8lu %8lu %8lu %8lu %8lu %8lu %8lu", CPUName, &UserTime, &NiceTime, &SystemTime, &IdleTime, &IOWaitTime, &IRQTime, &SoftIRQTime);
2166 Если (Result != 8)
2168   Вызывает UE_CLOGF(!bProcStatGetLinePrintHappened, LogUtilization, Verbose, "Failed to parse the first line of /proc/stat.")
2169   Записывает в bProcStatGetLinePrintHappened значение true
2170   Возвращает false
2173 Объявляет — uint64 TotalTicks = UserTime + NiceTime + SystemTime + SoftIRQTime + IRQTime + IdleTime + IOWaitTime;
2175 Вызывает sprintf(PIDString, "/proc/%d/stat", ProcessId)
2176 Объявляет — FILE * ProcPIDStatFile = fopen(PIDString, "r");
2178 Если (ProcPIDStatFile == nullptr)
2180   Вызывает UE_CLOGF(!bProcPIDPrintHappened, LogUtilization, Verbose, "Could not open /proc/%d/stat to read PID usage.", ProcessId)
2181   Записывает в bProcPIDPrintHappened значение true
2182   Возвращает false
2185 Если (fgets(Buffer, sizeof(Buffer), ProcPIDStatFile) == nullptr)
2187   Вызывает UE_CLOGF(!bProcPIDParsePrintHappened, LogUtilization, Verbose, "Could not get the first line of the PID stats file.")
2188   Записывает в bProcPIDParsePrintHappened значение true
2189   Вызывает fclose(ProcPIDStatFile)
2190   Возвращает false
2193 Вызывает fclose(ProcPIDStatFile)
2197 Объявляет — constexpr uint8 UserTimeField = 14;
2198 Объявляет — constexpr uint8 SystemTimeField = 15;
2199 Объявляет — constexpr uint8 ChildUserTimeField = 16;
2200 Объявляет — constexpr uint8 ChildSystemTimeField = 17;
2201 Объявляет — uint64 UserTimeTicks = 0;
2202 Объявляет — uint64 SystemTimeTicks = 0;
2203 Объявляет — uint64 ChildUserTimeTicks = 0;
2204 Объявляет — uint64 ChildSystemTimeTicks = 0;
2206 Объявляет — char* Remainder = nullptr;
2207 Объявляет — char* Token = strtok_r(Buffer, " ", &Remainder);
2208 Объявляет — uint32 NumTokens = 1;
2210 Цикл с условием — while (Token != nullptr)
2212   Если (NumTokens == UserTimeField)
2214     Записывает в UserTimeTicks значение atol(Token)
2216   Если (NumTokens == SystemTimeField)
2218     Записывает в SystemTimeTicks значение atol(Token)
2220   Если (NumTokens == ChildUserTimeField)
2222     Записывает в ChildUserTimeTicks значение atol(Token)
2224   Если (NumTokens == ChildSystemTimeField)
2226     Записывает в ChildSystemTimeTicks значение atol(Token)
2227     Выходит из ближайшего цикла или switch — break;
2230   Записывает в Token значение strtok_r(nullptr, " ", &Remainder)
2231   Операция — NumTokens++
2236 Если (PreviousTotalTicks == 0)
2238   Записывает в PreviousTotalTicks значение TotalTicks
2239   Записывает в PreviousUserTimeTicks значение UserTimeTicks
2240   Записывает в PreviousSystemTimeTicks значение SystemTimeTicks
2241   Записывает в PreviousChildUserTimeTicks значение ChildUserTimeTicks
2242   Записывает в PreviousChildSystemTimeTicks значение ChildSystemTimeTicks
2243   Возвращает false
2247 Объявляет — uint32 TotalTicksDelta = TotalTicks - PreviousTotalTicks;
2248 Объявляет — uint32 UserTimeDelta = UserTimeTicks - PreviousUserTimeTicks;
2249 Объявляет — uint32 SystemTimeDelta = SystemTimeTicks - PreviousSystemTimeTicks;
2250 Объявляет — uint32 ChildUserTimeDelta = ChildUserTimeTicks - PreviousChildUserTimeTicks;
2251 Объявляет — uint32 ChildSystemTimeDelta = ChildSystemTimeTicks - PreviousChildSystemTimeTicks;
2253 Объявляет — uint32 TotalProcessTicksDelta = UserTimeDelta + SystemTimeDelta + ChildUserTimeDelta + ChildSystemTimeDelta;
2254 Если (TotalTicksDelta == 0 || TotalProcessTicksDelta > TotalTicksDelta)
2256   Возвращает false
2259 Записывает в ProcessUsageFraction значение (float)TotalProcessTicksDelta/(float)TotalTicksDelta * 100.0f
2261 Записывает в IdleUsageFraction значение 100.0f - ProcessUsageFraction
2263 Записывает в PreviousTotalTicks значение TotalTicks
2264 Записывает в PreviousUserTimeTicks значение UserTimeTicks
2265 Записывает в PreviousSystemTimeTicks значение SystemTimeTicks
2266 Записывает в PreviousChildUserTimeTicks значение ChildUserTimeTicks
2267 Записывает в PreviousChildSystemTimeTicks значение ChildSystemTimeTicks
2269 Возвращает true
```

<a id="sym-1204570"></a>

## FUnixPlatformProcess::GetProcReturnCode

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 2272 · function

```
bool FUnixPlatformProcess::GetProcReturnCode(FProcHandle & ProcHandle,int32 * ReturnCode)
```

AST · строки 2272–2292

```
2274 Если (IsProcRunning(ProcHandle))
2276   Возвращает false
2279 Объявляет — FProcState * ProcInfo = ProcHandle.GetProcessInfo();
2280 Если (ProcInfo)
2282   Возвращает ProcInfo->GetReturnCode(ReturnCode)
2284 Иначе
2284   Если (ProcHandle.Get() != -1)
2287     Вызывает UE_LOGF(LogHAL, Warning, "GetProcReturnCode: cannot retrieve exit code for OpenProcess() handle (pid %d) -- not the parent process.", static_cast<int32>(ProcHandle.Get()))
2291 Возвращает false
```

<a id="sym-1204571"></a>

## FUnixPlatformProcess::Daemonize

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 2294 · function

```
bool FUnixPlatformProcess::Daemonize()
```

AST · строки 2294–2305

```
2296 Если (daemon(1, 1) == -1)
2298   Объявляет — int ErrNo = errno;
2299   Вызывает UE_LOGF(LogHAL, Warning, "daemon(1, 1) failed with errno = %d (%ls)", ErrNo, StringCast< TCHAR >(strerror(ErrNo)).Get())
2301   Возвращает false
2304 Возвращает true
```

<a id="sym-1204572"></a>

## FUnixPlatformProcess::IsApplicationRunning

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 2307 · function

```
bool FUnixPlatformProcess::IsApplicationRunning(uint32 ProcessId)
```

AST · строки 2307–2318

```
2310 Если (ProcessId == 0)
2312   Возвращает false
2315 Записывает в errno значение 0
2316 Вызывает getpriority(PRIO_PROCESS, ProcessId)
2317 Возвращает errno == 0
```

<a id="sym-1204573"></a>

## FUnixPlatformProcess::IsApplicationRunning

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 2320 · function

```
bool FUnixPlatformProcess::IsApplicationRunning(const TCHAR * ProcName)
```

AST · строки 2320–2326

```
2322 Объявляет — FString Commandline = "pidof '";
2323 Обновляет Commandline операцией += с ProcName
2324 Обновляет Commandline операцией += с TEXT("'  > /dev/null")
2325 Возвращает !system(TCHAR_TO_UTF8(*Commandline))
```

<a id="sym-1204574"></a>

## ReadPipeToStr

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 2328 · function

```
bool ReadPipeToStr(void * PipeRead,FString * OutStr)
```

AST · строки 2328–2346

```
2330 Если (PipeRead)
2332   Объявляет — FString NewLine = FPlatformProcess::ReadPipe(PipeRead);
2334   Если (NewLine.Len() > 0)
2336     Если (OutStr != nullptr)
2338       Обновляет *OutStr операцией += с NewLine
2341     Возвращает true
2345 Возвращает false
```

<a id="sym-1204575"></a>

## FUnixPlatformProcess::ExecProcess

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 2348 · function

```
bool FUnixPlatformProcess::ExecProcess(const TCHAR * URL,const TCHAR * Params,int32 * OutReturnCode,FString * OutStdOut,FString * OutStdErr,const TCHAR * OptionalWorkingDirectory,bool bShouldEndWithParentProcess)
```

AST · строки 2348–2442

```
2350 Объявляет — FString CmdLineParams = Params;
2351 Объявляет — FString ExecutableFileName = URL;
2352 Объявляет — int32 ReturnCode = -1;
2354 Объявляет — void* PipeReadStdOut = nullptr;
2355 Объявляет — void* PipeWriteStdOut = nullptr;
2356 Вызывает verify(FPlatformProcess::CreatePipe(PipeReadStdOut, PipeWriteStdOut))
2358 Объявляет — void* PipeReadStdErr = nullptr;
2359 Объявляет — void* PipeWriteStdErr = nullptr;
2360 Если (OutStdErr)
2362   Вызывает verify(FPlatformProcess::CreatePipe(PipeReadStdErr, PipeWriteStdErr))
2365 Объявляет — bool bInvoked = false;
2367 Объявляет — const bool bLaunchDetached = true;
2368 Объявляет — const bool bLaunchHidden = false;
2369 Объявляет — const bool bLaunchReallyHidden = bLaunchHidden;
2371 Объявляет — FProcHandle ProcHandle = FPlatformProcess::CreateProc(*ExecutableFileName, *CmdLineParams, bLaunchDetached, bLaunchHidden, bLaunchReallyHidden, NULL, 0, OptionalWorkingDirectory, PipeWriteStdOut, nullptr, PipeWriteStdErr);
2373 Если (ProcHandle.IsValid())
2375   Цикл с условием — while (FPlatformProcess::IsProcRunning(ProcHandle))
2377     Вызывает ReadPipeToStr(PipeReadStdOut, OutStdOut)
2378     Вызывает ReadPipeToStr(PipeReadStdErr, OutStdErr)
2379     Вызывает FPlatformProcess::Sleep(0.0)
2383   Объявляет — bool bReadingStdOut = true;
2384   Объявляет — bool bReadingStdErr = true;
2385   Цикл с условием — while (bReadingStdOut || bReadingStdErr)
2387     Если (bReadingStdOut && !ReadPipeToStr(PipeReadStdOut, OutStdOut))
2389       Записывает в bReadingStdOut значение false
2392     Если (bReadingStdErr && !ReadPipeToStr(PipeReadStdErr, OutStdErr))
2394       Записывает в bReadingStdErr значение false
2398   Записывает в bInvoked значение true
2399   Если (FPlatformProcess::GetProcReturnCode(ProcHandle, &ReturnCode))
2401     Если (OutReturnCode != nullptr)
2403       Записывает в *OutReturnCode значение ReturnCode
2406   Иначе
2411     Записывает в bInvoked значение false
2412     Если (OutReturnCode != nullptr)
2414       Записывает в *OutReturnCode значение -1
2416     Вызывает UE_LOGF(LogHAL, Warning, "Process '%ls' terminated abnormally with no return code (killed by a signal).", *ExecutableFileName)
2419   Вызывает FPlatformProcess::CloseProc(ProcHandle)
2421 Иначе
2423   Записывает в bInvoked значение false
2424   Если (OutReturnCode != nullptr)
2426     Записывает в *OutReturnCode значение -1
2428   Если (OutStdOut != nullptr)
2430     Записывает в *OutStdOut значение ""
2432   Если (OutStdErr != nullptr)
2434     Записывает в *OutStdErr значение ""
2436   Вызывает UE_LOGF(LogHAL, Warning, "Failed to launch Tool. (%ls)", *ExecutableFileName)
2439 Вызывает FPlatformProcess::ClosePipe(PipeReadStdOut, PipeWriteStdOut)
2440 Вызывает FPlatformProcess::ClosePipe(PipeReadStdErr, PipeWriteStdErr)
2441 Возвращает bInvoked
```

<a id="sym-1204576"></a>

## FUnixPlatformProcess::LaunchFileInDefaultExternalApplication

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 2444 · function

```
bool FUnixPlatformProcess::LaunchFileInDefaultExternalApplication(const TCHAR * FileName,const TCHAR * Parms,ELaunchVerb::Type Verb,bool bPromptToOpenOnFailure)
```

AST · строки 2444–2454

```
2447 Объявляет — pid_t pid = fork();
2448 Если (pid == 0)
2450   Вызывает exit(execl("/usr/bin/xdg-open", "xdg-open", TCHAR_TO_UTF8(FileName), (char *)0))
2453 Возвращает pid != -1
```

<a id="sym-1204577"></a>

## FUnixPlatformProcess::ExploreFolder

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 2456 · function

```
void FUnixPlatformProcess::ExploreFolder(const TCHAR * FilePath)
```

AST · строки 2456–2484

```
2458 Объявляет — struct stat st;
2459 Объявляет — TCHAR TruncatedPath[UNIX_MAX_PATH] = TEXT("");
2460 Вызывает FCString::Strcpy(TruncatedPath, FilePath)
2462 Если (stat(TCHAR_TO_UTF8(FilePath), &st) == 0)
2465   Если (!S_ISDIR(st.st_mode))
2467     Цикл — for (int i=FCString::Strlen(TruncatedPath)-1; i > 0; i--)
2469       Если (TruncatedPath[i] == TCHAR('/'))
2471         Записывает в TruncatedPath[i] значение 0
2472         Выходит из ближайшего цикла или switch — break;
2478   Объявляет — pid_t pid = fork();
2479   Если (pid == 0)
2481     Вызывает exit(execl("/usr/bin/xdg-open", "xdg-open", TCHAR_TO_UTF8(TruncatedPath), (char *)0))
```

<a id="sym-1204578"></a>

## FUnixPlatformProcess::FProcEnumerator::FProcEnumerator

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 2498 · function

```
FUnixPlatformProcess::FProcEnumerator::FProcEnumerator()
```

Границы Ctags · строки 2498–2534

```
2500 Записывает в Data значение new FProcEnumData
2501 Записывает в Data->CurrentProcIndex значение -1
2503 Объявляет — TArray<uint32> PIDs;
2505 Объявляет — class FPIDsCollector : public IPlatformFile::FDirectoryVisitor { public: FPIDsCollector(TArray<uint32>& InPIDsToCollect) : PIDsToCollect(InPIDsToCollect) { } bool Visit(const TCHAR* FilenameOrDirectory, bool bIsDirectory) { FString StrPID = FPaths::GetBaseFilename(FilenameOrDirectory); if (bIsDirectory && FCString::IsNumeric(*StrPID)) { PIDsToCollect.Add(FCString::Atoi(*StrPID)); } return true; } private: TArray<uint32>& PIDsToCollect; } PIDsCollector(PIDs);
2528 Вызывает IPlatformFile::GetPlatformPhysical().IterateDirectory(TEXT("/proc"), PIDsCollector)
2530 Перебор — for (auto PID : PIDs)
2532   Вызывает Data->Processes.Add(FProcEnumInfo(PID))
```

<a id="sym-1204579"></a>

## FUnixPlatformProcess::FProcEnumerator::FProcEnumerator::FPIDsCollector::FPIDsCollector

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 2508 · function

```
FUnixPlatformProcess::FProcEnumerator::FProcEnumerator::FPIDsCollector::FPIDsCollector(TArray<uint32> & InPIDsToCollect)
```

AST · строки 2508–2510

```
2509 Инициализирует — : PIDsToCollect(InPIDsToCollect)
2510 Пустое тело функции.
```

<a id="sym-1204580"></a>

## FUnixPlatformProcess::FProcEnumerator::FProcEnumerator::FPIDsCollector::Visit

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 2512 · function

```
bool FUnixPlatformProcess::FProcEnumerator::FProcEnumerator::FPIDsCollector::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 2512–2522

```
2514 Объявляет — FString StrPID = FPaths::GetBaseFilename(FilenameOrDirectory);
2516 Если (bIsDirectory && FCString::IsNumeric(*StrPID))
2518   Вызывает PIDsToCollect.Add(FCString::Atoi(*StrPID))
2521 Возвращает true
```

<a id="sym-1204581"></a>

## FUnixPlatformProcess::FProcEnumerator::~FProcEnumerator

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 2536 · function

```
FUnixPlatformProcess::FProcEnumerator::~FProcEnumerator()
```

Границы Ctags · строки 2536–2539

```
2538 Операция — delete Data
```

<a id="sym-1204582"></a>

## FUnixPlatformProcess::FProcEnumerator::GetCurrent

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 2541 · function

```
FUnixPlatformProcess::FProcEnumInfo FUnixPlatformProcess::FProcEnumerator::GetCurrent() const
```

Возвращает результат индексирования Data->Processes значением Data->CurrentProcIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Data->Processes.

Границы Ctags · строки 2541–2544

```
2543 Возвращает Data->Processes[Data->CurrentProcIndex]
```

<a id="sym-1204583"></a>

## FUnixPlatformProcess::FProcEnumerator::MoveNext

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 2546 · function

```
bool FUnixPlatformProcess::FProcEnumerator::MoveNext()
```

Границы Ctags · строки 2546–2556

```
2548 Если (Data->CurrentProcIndex + 1 == Data->Processes.Num())
2550   Возвращает false
2553 Операция — ++Data->CurrentProcIndex
2555 Возвращает true
```

<a id="sym-1204584"></a>

## FUnixPlatformProcess::FProcEnumInfo::FProcEnumInfo

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 2558 · function

```
FUnixPlatformProcess::FProcEnumInfo::FProcEnumInfo(uint32 InPID)
```

Границы Ctags · строки 2558–2562

```
2560 Пустое тело функции.
```

<a id="sym-1204585"></a>

## FUnixPlatformProcess::FProcEnumInfo::GetPID

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 2564 · function

```
uint32 FUnixPlatformProcess::FProcEnumInfo::GetPID() const
```

Границы Ctags · строки 2564–2567

```
2566 Возвращает PID
```

<a id="sym-1204586"></a>

## FUnixPlatformProcess::FProcEnumInfo::GetParentPID

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 2569 · function

```
uint32 FUnixPlatformProcess::FProcEnumInfo::GetParentPID() const
```

Границы Ctags · строки 2569–2590

```
2571 Объявляет — char Buf[256];
2572 Объявляет — uint32 DummyNumber;
2573 Объявляет — char DummyChar;
2574 Объявляет — uint32 ParentPID;
2576 Вызывает sprintf(Buf, "/proc/%d/stat", GetPID())
2578 Объявляет — FILE* FilePtr = fopen(Buf, "r");
2579 Если (FilePtr == nullptr)
2581   Возвращает 1
2583 Если (fscanf(FilePtr, "%d %s %c %d", &DummyNumber, Buf, &DummyChar, &ParentPID) != 4)
2585   Записывает в ParentPID значение 1
2587 Вызывает fclose(FilePtr)
2589 Возвращает ParentPID
```

<a id="sym-1204587"></a>

## FUnixPlatformProcess::FProcEnumInfo::GetFullPath

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 2592 · function

```
FString FUnixPlatformProcess::FProcEnumInfo::GetFullPath() const
```

Границы Ctags · строки 2592–2595

```
2594 Возвращает GetApplicationName(GetPID())
```

<a id="sym-1204588"></a>

## FUnixPlatformProcess::FProcEnumInfo::GetName

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 2597 · function

```
FString FUnixPlatformProcess::FProcEnumInfo::GetName() const
```

Границы Ctags · строки 2597–2600

```
2599 Возвращает FPaths::GetCleanFilename(GetFullPath())
```

<a id="sym-1204589"></a>

## FUnixPlatformProcess::OnChildEndFramePostFork

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 2602 · function

```
void FUnixPlatformProcess::OnChildEndFramePostFork()
```

AST · строки 2602–2608

```
2604 Вызывает FCoreDelegates::OnEndFrame.Remove(OnEndFrameHandle)
2605 Вызывает OnEndFrameHandle.Reset()
2607 Вызывает FCoreDelegates::OnChildEndFramePostFork.Broadcast()
```

<a id="sym-1204590"></a>

## FUnixPlatformProcess::TranslateThreadPriority

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 2610 · function

```
int32 FUnixPlatformProcess::TranslateThreadPriority(EThreadPriority Priority)
```

AST · строки 2610–2651

```
2613 Объявляет — int32 NiceLevel = 0;
2614 Выбор ветви — switch (Priority)
2616   Ветка TPri_TimeCritical
2617     Записывает в NiceLevel значение -20
2618     Выходит из ближайшего цикла или switch — break;
2620   Ветка TPri_Highest
2621     Записывает в NiceLevel значение -15
2622     Выходит из ближайшего цикла или switch — break;
2624   Ветка TPri_AboveNormal
2625     Записывает в NiceLevel значение -10
2626     Выходит из ближайшего цикла или switch — break;
2628   Ветка TPri_Normal
2629     Записывает в NiceLevel значение 0
2630     Выходит из ближайшего цикла или switch — break;
2632   Ветка TPri_SlightlyBelowNormal
2633     Записывает в NiceLevel значение 3
2634     Выходит из ближайшего цикла или switch — break;
2636   Ветка TPri_BelowNormal
2637     Записывает в NiceLevel значение 5
2638     Выходит из ближайшего цикла или switch — break;
2640   Ветка TPri_Lowest
2641     Записывает в NiceLevel значение 10
2642     Выходит из ближайшего цикла или switch — break;
2644   Ветка default
2645     Вызывает UE_LOGF(LogHAL, Fatal, "Unknown Priority passed to FRunnableThreadPThread::TranslateThreadPriority()")
2646     Возвращает 0
2650 Возвращает NiceLevel
```

<a id="sym-1204591"></a>

## FUnixPlatformProcess::SetThreadNiceValue

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 2653 · function

```
void FUnixPlatformProcess::SetThreadNiceValue(uint32_t ThreadId,int32 NiceValue)
```

AST · строки 2653–2668

```
2656 Если (setpriority(PRIO_PROCESS, ThreadId, NiceValue) != 0 && WITH_PROCESS_PRIORITY_CONTROL)
2658   Объявляет — static bool bIsLogged = false;
2659   Если (!bIsLogged)
2661     Записывает в bIsLogged значение true
2664     Объявляет — int ErrNo = errno;
2665     Вызывает UE_LOGF(LogHAL, Error, "Can't set nice to %d. Reason = %ls. Do you have CAP_SYS_NICE capability?", NiceValue, ANSI_TO_TCHAR(strerror(ErrNo)))
```

<a id="sym-1204592"></a>

## FUnixPlatformProcess::SetThreadPriority

Source/Runtime/Core/Private/Unix/UnixPlatformProcess.cpp, строка 2670 · function

```
void FUnixPlatformProcess::SetThreadPriority(EThreadPriority NewPriority)
```

AST · строки 2670–2676

```
2672 Объявляет — uint32 ThreadId = FPlatformTLS::GetCurrentThreadId();
2673 Объявляет — int32 NiceValue = FUnixPlatformProcess::TranslateThreadPriority(NewPriority);
2675 Вызывает FUnixPlatformProcess::SetThreadNiceValue(ThreadId, NiceValue)
```

<a id="sym-1204593"></a>

## FRunnableThreadUnix::SetupSignalHandlerStack

Source/Runtime/Core/Private/Unix/UnixPlatformRunnableThread.cpp, строка 14 · function

```
bool FRunnableThreadUnix::SetupSignalHandlerStack(void * StackBuffer,const size_t StackBufferSize,void ** OutStackGuardPageAddress)
```

AST · строки 14–72

```
16 Если (!StackBuffer)
18   Возвращает false
23 Если (FORCE_ANSI_ALLOCATOR)
25   Возвращает true
29 Объявляет — uint64 StackGuardPage = reinterpret_cast<uint64>(StackBuffer);
32 Объявляет — const uint64 PageSize = sysconf(_SC_PAGESIZE);
33 Объявляет — const uint64 Remainder = StackGuardPage % PageSize;
34 Если (Remainder != 0)
36   Обновляет StackGuardPage операцией += с (PageSize - Remainder)
37   Вызывает checkf(StackGuardPage % PageSize == 0, TEXT("StackGuardPage is not aligned on page size"))
40 Вызывает checkf(StackGuardPage + PageSize - reinterpret_cast<uint64>(StackBuffer) < StackBufferSize, TEXT("Stack size is too small for the extra guard page!"))
43 Объявляет — void* StackGuardPageAddr = reinterpret_cast<void*>(StackGuardPage);
44 Если (FPlatformMemory::PageProtect(StackGuardPageAddr, PageSize, true, false))
46   Если (OutStackGuardPageAddress)
48     Записывает в *OutStackGuardPageAddress значение StackGuardPageAddr
51 Иначе
54   Вызывает fprintf(stderr, "Unable to set a guard page on the alt stack\n")
58 Объявляет — stack_t SignalHandlerStack;
59 Вызывает FMemory::Memzero(SignalHandlerStack)
60 Записывает в SignalHandlerStack.ss_sp значение StackBuffer
61 Записывает в SignalHandlerStack.ss_size значение StackBufferSize
63 Объявляет — bool bSuccess = (sigaltstack(&SignalHandlerStack, nullptr) == 0);
64 Если (!bSuccess)
66   Объявляет — int ErrNo = errno;
68   Вызывает fprintf(stderr, "Unable to set alternate stack for crash handler, sigaltstack() failed with errno=%d (%s)\n", ErrNo, strerror(ErrNo))
71 Возвращает bSuccess
```

<a id="sym-1204594"></a>

## FRunnableThreadUnix::TranslateThreadPriority

Source/Runtime/Core/Private/Unix/UnixPlatformRunnableThread.cpp, строка 74 · function

```
int32 FRunnableThreadUnix::TranslateThreadPriority(EThreadPriority Priority)
```

Возвращает результат FUnixPlatformProcess::TranslateThreadPriority с аргументами Priority. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает FUnixPlatformProcess::TranslateThreadPriority(Priority)
```

<a id="sym-1204595"></a>

## FRunnableThreadUnix::SetThreadPriority

Source/Runtime/Core/Private/Unix/UnixPlatformRunnableThread.cpp, строка 79 · function

```
void FRunnableThreadUnix::SetThreadPriority(EThreadPriority NewPriority)
```

AST · строки 79–84

```
82 Записывает в ThreadPriority значение NewPriority
83 Вызывает SetThreadPriority(Thread, NewPriority)
```

<a id="sym-1204596"></a>

## FRunnableThreadUnix::SetThreadPriority

Source/Runtime/Core/Private/Unix/UnixPlatformRunnableThread.cpp, строка 86 · function

```
void FRunnableThreadUnix::SetThreadPriority(pthread_t InThread,EThreadPriority NewPriority)
```

AST · строки 86–114

```
89 Объявляет — int32 Prio = TranslateThreadPriority(NewPriority);
98 Если (!bGotBaselineNiceValue)
101   Записывает в errno значение 0
102   Объявляет — int CurrentPriority = getpriority(PRIO_PROCESS, getpid());
104   Если (CurrentPriority != -1 || errno == 0)
106     Записывает в BaselineNiceValue значение CurrentPriority
107     Записывает в bGotBaselineNiceValue значение true
111 Объявляет — int ModifiedPriority = FMath::Clamp(BaselineNiceValue + Prio, -20, 19);
113 Вызывает FUnixPlatformProcess::SetThreadNiceValue(ThreadID, ModifiedPriority)
```

<a id="sym-1204597"></a>

## FRunnableThreadUnix::PreRun

Source/Runtime/Core/Private/Unix/UnixPlatformRunnableThread.cpp, строка 116 · function

```
void FRunnableThreadUnix::PreRun()
```

AST · строки 116–154

```
118 Объявляет — FString SizeLimitedThreadName = ThreadName;
120 Если (SizeLimitedThreadName.Len() > EConstants::UnixThreadNameLimit)
123   Записывает в SizeLimitedThreadName значение SizeLimitedThreadName.Replace(TEXT("Thread"), TEXT(""))
124   Записывает в SizeLimitedThreadName значение SizeLimitedThreadName.Replace(TEXT("Runnable"), TEXT(""))
127   Если (SizeLimitedThreadName.Len() > EConstants::UnixThreadNameLimit)
129     Объявляет — FString Temp = SizeLimitedThreadName;
132     Объявляет — const TCHAR Dash[] = TEXT("-");
133     Объявляет — const int32 DashLen = UE_ARRAY_COUNT(Dash) - 1;
134     Объявляет — int NumToLeave = (EConstants::UnixThreadNameLimit - DashLen) / 2;
136     Записывает в SizeLimitedThreadName значение Temp.Left(EConstants::UnixThreadNameLimit - (NumToLeave + DashLen))
137     Обновляет SizeLimitedThreadName операцией += с Dash
138     Обновляет SizeLimitedThreadName операцией += с Temp.Right(NumToLeave)
140     Вызывает check(SizeLimitedThreadName.Len() <= EConstants::UnixThreadNameLimit)
144 Объявляет — int ErrCode = pthread_setname_np(Thread, TCHAR_TO_ANSI(*SizeLimitedThreadName));
145 Если (ErrCode != 0)
147   Вызывает UE_LOGF(LogHAL, Warning, "pthread_setname_np(, '%ls') failed with error %d (%ls).", *ThreadName, ErrCode, ANSI_TO_TCHAR(strerror(ErrCode)))
151 Вызывает check(ThreadCrashHandlingStack == nullptr)
152 Записывает в ThreadCrashHandlingStack значение AllocCrashHandlerStack()
153 Вызывает SetupSignalHandlerStack(ThreadCrashHandlingStack, FRunnableThreadUnix::GetCrashHandlerStackSize(), &StackGuardPageAddress)
```

<a id="sym-1204598"></a>

## FRunnableThreadUnix::PostRun

Source/Runtime/Core/Private/Unix/UnixPlatformRunnableThread.cpp, строка 156 · function

```
void FRunnableThreadUnix::PostRun()
```

AST · строки 156–176

```
158 Если (StackGuardPageAddress != nullptr)
161   Объявляет — const uint64 PageSize = sysconf(_SC_PAGESIZE);
163   Если (!FPlatformMemory::PageProtect(StackGuardPageAddress, PageSize, true, true))
165     Вызывает UE_LOGF(LogCore, Error, "Unable to remove a guard page from the alt stack")
168   Записывает в StackGuardPageAddress значение nullptr
171 Если (ThreadCrashHandlingStack != nullptr)
173   Вызывает FreeCrashHandlerStack(ThreadCrashHandlingStack)
174   Записывает в ThreadCrashHandlingStack значение nullptr
```

<a id="sym-1204599"></a>

## FRunnableThreadUnix::AdjustStackSize

Source/Runtime/Core/Private/Unix/UnixPlatformRunnableThread.cpp, строка 178 · function

```
uint32 FRunnableThreadUnix::AdjustStackSize(uint32 InStackSize)
```

AST · строки 178–189

```
180 Записывает в InStackSize значение FRunnableThreadPThread::AdjustStackSize(InStackSize)
183 Если (InStackSize && InStackSize < 128 * 1024)
185   Записывает в InStackSize значение 128 * 1024
188 Возвращает InStackSize
```

<a id="sym-1204600"></a>

## CanProcessStackWalk

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 46 · function

```
bool CanProcessStackWalk(ANSICHAR * HumanReadableString=nullptr,SIZE_T HumanReadableStringSize=0)
```

AST · строки 46–57

```
48 Если (GStackWalkInProgress)
50   Если (HumanReadableString && HumanReadableStringSize > 0)
52     Вызывает FCStringAnsi::Strncpy(HumanReadableString, "[stack walker re-entered; skipping]\n", HumanReadableStringSize)
54   Возвращает false
56 Возвращает true
```

<a id="sym-1204601"></a>

## UnixPlatformStackWalk_UnloadPreloadedModuleSymbol

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 72 · function

```
void UnixPlatformStackWalk_UnloadPreloadedModuleSymbol()
```

AST · строки 72–80

```
74 Если (GModuleSymbolFileMemory)
76   Обновляет GModuleSymbolFileMemory операцией -= с FPlatformMemory::GetConstants().PageSize
77   Вызывает FMemory::Free(GModuleSymbolFileMemory)
78   Записывает в GModuleSymbolFileMemory значение nullptr
```

<a id="sym-1204602"></a>

## UnixPlatformStackWalk_PreloadModuleSymbolFile

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 82 · function

```
void UnixPlatformStackWalk_PreloadModuleSymbolFile()
```

AST · строки 82–158

```
84 Если (GModuleSymbolFileMemory == nullptr)
86   Объявляет — FString ModuleSymbolPath = FUnixPlatformProcess::GetApplicationName(getpid()) + ".sym";
87   Объявляет — int SymbolFileFD = open(TCHAR_TO_UTF8(*ModuleSymbolPath), O_RDONLY);
89   Если (SymbolFileFD == -1)
91     Объявляет — int ErrNo = errno;
92     Вызывает UE_LOGF(LogHAL, Warning, "UnixPlatformStackWalk_PreloadedModuleSymbol: open() failed on path %ls errno=%d (%ls)", *ModuleSymbolPath, ErrNo, UTF8_TO_TCHAR(strerror(ErrNo)))
97   Иначе
99     Вызывает lseek(SymbolFileFD, 0, SEEK_END)
100     Записывает в GModuleSymbolFileMemorySize значение lseek(SymbolFileFD, 0, SEEK_CUR)
101     Вызывает lseek(SymbolFileFD, 0, SEEK_SET)
104     Записывает в GModuleSymbolFileMemory значение (uint8_t*)FMemory::Malloc(GModuleSymbolFileMemorySize + 2 * (FPlatformMemory::GetConstants().PageSize))
105     Вызывает UE_LOGF(LogHAL, Warning, "UnixPlatformStackWalk_PreloadModuleSymbolFile: GModuleSymbolFileMemory = 0x%llx, GModuleSymbolFileMemorySize = %zu bytes", GModuleSymbolFileMemory, GModuleSymbolFileMemorySize)
107     Обновляет GModuleSymbolFileMemory операцией += с FPlatformMemory::GetConstants().PageSize
108     Вызывает UE_LOGF(LogHAL, Warning, "UnixPlatformStackWalk_PreloadModuleSymbolFile: GModuleSymbolFileMemory = 0x%llx (After adding additional memory page", GModuleSymbolFileMemory)
111     Объявляет — const int32 MaxBytesToRead = 0x7FFFF000;
113     Объявляет — ssize_t BytesRead = 0;
116     Объявляет — size_t RemainingBytes = GModuleSymbolFileMemorySize;
117     Объявляет — uint8_t* CurrentModulePos = GModuleSymbolFileMemory;
118     Объявляет — ssize_t CurrentBytesRead = 0;
120     Цикл с условием — while(RemainingBytes > MaxBytesToRead)
122       Записывает в CurrentBytesRead значение read(SymbolFileFD, CurrentModulePos, MaxBytesToRead)
123       Если (CurrentBytesRead < 0)
125         Выходит из ближайшего цикла или switch — break;
127       Обновляет RemainingBytes операцией -= с CurrentBytesRead
128       Обновляет CurrentModulePos операцией += с CurrentBytesRead
129       Обновляет BytesRead операцией += с CurrentBytesRead
131     Обновляет BytesRead операцией += с read(SymbolFileFD, CurrentModulePos, RemainingBytes)
135     Вызывает close(SymbolFileFD)
138     Если (BytesRead != GModuleSymbolFileMemorySize)
140       Вызывает UE_LOGF(LogHAL, Warning, "UnixPlatformStackWalk_PreloadedModuleSymbol: BytesRead %zd Expected %zu", BytesRead, GModuleSymbolFileMemorySize)
141       Вызывает UnixPlatformStackWalk_UnloadPreloadedModuleSymbol()
143       Если (BytesRead == -1)
145         Объявляет — int ErrNo = errno;
146         Вызывает UE_LOGF(LogHAL, Warning, "UnixPlatformStackWalk_PreloadedModuleSymbol: read() failed, errno=%d (%ls)", ErrNo, UTF8_TO_TCHAR(strerror(ErrNo)))
151     Иначе
154       Вызывает mprotect(reinterpret_cast<void*>(reinterpret_cast<uint64>(GModuleSymbolFileMemory) & ~(FPlatformMemory::GetConstants().PageSize - 1)), GModuleSymbolFileMemorySize, PROT_READ)
```

<a id="sym-1204603"></a>

## __anon53adb60c0211::RecordReader::~RecordReader

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 184 · prototype

```
__anon53adb60c0211::RecordReader::~RecordReader()
```

Явное объявление · строки 184–184

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1204604"></a>

## __anon53adb60c0211::RecordReader::IsValid

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 185 · prototype

```
bool __anon53adb60c0211::RecordReader::IsValid() const
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1204605"></a>

## __anon53adb60c0211::RecordReader::Read

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 186 · prototype

```
void __anon53adb60c0211::RecordReader::Read(void * Buffer,uint32_t Size,uint32_t Offset) const
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1204606"></a>

## __anon53adb60c0211::MemoryReader::Init

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 192 · function

```
void __anon53adb60c0211::MemoryReader::Init(const uint8_t * InRecordMemory,size_t InMemorySize)
```

AST · строки 192–196

```
194 Записывает в RecordMemory значение InRecordMemory
195 Записывает в MemorySize значение InMemorySize
```

<a id="sym-1204607"></a>

## __anon53adb60c0211::MemoryReader::IsValid

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 198 · function

```
bool __anon53adb60c0211::MemoryReader::IsValid() const
```

Результат определяет оператор != для левого операнда RecordMemory и правого операнда nullptr.

AST · строки 198–201

```
200 Возвращает RecordMemory != nullptr
```

<a id="sym-1204608"></a>

## __anon53adb60c0211::MemoryReader::Read

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 203 · function

```
void __anon53adb60c0211::MemoryReader::Read(void * Buffer,uint32_t Size,uint32_t Offset) const
```

AST · строки 203–213

```
205 Если (Offset >= MemorySize)
207   Завершает вызов без значения
210 Объявляет — uint32_t MaxSize = MemorySize - Offset;
212 Вызывает memcpy(Buffer, RecordMemory + Offset, FMath::Min(Size, MaxSize))
```

<a id="sym-1204609"></a>

## __anon53adb60c0211::FDReader::FDReader

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 223 · prototype

```
__anon53adb60c0211::FDReader::FDReader()
```

Явное объявление · строки 223–223

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1204610"></a>

## __anon53adb60c0211::FDReader::~FDReader

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 225 · function

```
__anon53adb60c0211::FDReader::~FDReader()
```

AST · строки 225–231

```
227 Если (SymbolFileFD != -1)
229   Вызывает close(SymbolFileFD)
```

<a id="sym-1204611"></a>

## __anon53adb60c0211::FDReader::Init

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 233 · function

```
void __anon53adb60c0211::FDReader::Init(const char * Path)
```

AST · строки 233–236

```
235 Записывает в SymbolFileFD значение open(Path, O_RDONLY)
```

<a id="sym-1204612"></a>

## __anon53adb60c0211::FDReader::IsValid

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 238 · function

```
bool __anon53adb60c0211::FDReader::IsValid() const
```

Результат определяет оператор != для левого операнда SymbolFileFD и правого операнда -1.

AST · строки 238–241

```
240 Возвращает SymbolFileFD != -1
```

<a id="sym-1204613"></a>

## __anon53adb60c0211::FDReader::Read

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 243 · function

```
void __anon53adb60c0211::FDReader::Read(void * Buffer,uint32_t Size,uint32_t Offset) const
```

AST · строки 243–247

```
245 Вызывает lseek(SymbolFileFD, Offset, SEEK_SET)
246 Вызывает read(SymbolFileFD, Buffer, Size)
```

<a id="sym-1204614"></a>

## __anon53adb60c0211::FDReader::FDReader

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 250 · prototype

```
__anon53adb60c0211::FDReader::FDReader(const FDReader & Reader)
```

Явное объявление · строки 250–250

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1204615"></a>

## __anon53adb60c0211::FDReader::operator =

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 251 · prototype

```
FDReader & __anon53adb60c0211::FDReader::operator =(const FDReader & Reader)
```

Явное объявление · строки 251–251

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1204616"></a>

## __anon53adb60c0211::SymbolFileReader::SymbolFileReader

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 260 · function

```
__anon53adb60c0211::SymbolFileReader::SymbolFileReader(const RecordReader & InReader)
```

AST · строки 260–268

```
261 Инициализирует — : Reader(InReader) , StartOffset(sizeof(RecordsHeader))
264 Если (Reader.IsValid())
266   Вызывает Reader.Read(&RecordCount, sizeof(RecordCount), 0)
```

<a id="sym-1204617"></a>

## __anon53adb60c0211::SymbolFileReader::IsValid

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 270 · function

```
bool __anon53adb60c0211::SymbolFileReader::IsValid() const
```

AST · строки 270–273

```
272 Возвращает Reader.IsValid() && RecordCount > 0
```

<a id="sym-1204618"></a>

## __anon53adb60c0211::SymbolFileReader::GetRecordCount

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 275 · function

```
uint32_t __anon53adb60c0211::SymbolFileReader::GetRecordCount() const
```

AST · строки 275–278

```
277 Возвращает RecordCount
```

<a id="sym-1204619"></a>

## __anon53adb60c0211::SymbolFileReader::GetRecord

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 280 · function

```
Record __anon53adb60c0211::SymbolFileReader::GetRecord(int Index) const
```

AST · строки 280–293

```
283 Если (Index > RecordCount || Index < 0)
285   Возвращает {}
288 Объявляет — Record Out;
289 Объявляет — uint32_t RecordOffset = StartOffset + Index * sizeof(Record);
290 Вызывает Reader.Read(&Out, sizeof(Record), RecordOffset)
292 Возвращает Out
```

<a id="sym-1204620"></a>

## __anon53adb60c0211::SymbolFileReader::ReadOffsetIntoMemory

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 295 · function

```
void __anon53adb60c0211::SymbolFileReader::ReadOffsetIntoMemory(char * Buffer,size_t MaxSize,uint32_t Offset)
```

AST · строки 295–319

```
298 Вызывает check(MaxSize > 0)
301 Если (LIKELY(Offset != static_cast<uint32_t>(-1)))
303   Объявляет — uint32_t StartOfStrings = StartOffset + RecordCount * sizeof(Record);
304   Вызывает Reader.Read(Buffer, MaxSize, StartOfStrings + Offset)
307   Цикл — for (int i = 0; i < MaxSize; i++)
309     Если (Buffer[i] == '\n')
311       Записывает в Buffer[i] значение '\0'
312       Завершает вызов без значения
318 Записывает в Buffer[0] значение '\0'
```

<a id="sym-1204621"></a>

## __anon53adb60c0211::PopulateProgramCounterSymbolInfoFromSymbolFile

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 329 · function

```
bool __anon53adb60c0211::PopulateProgramCounterSymbolInfoFromSymbolFile(uint64 ProgramCounter,FProgramCounterSymbolInfo & out_SymbolInfo)
```

AST · строки 329–558

```
331 Объявляет — bool CheckingEnsureTime = GTimeEnsures && GHandlingEnsure;
332 Объявляет — double StartTime = CheckingEnsureTime ? FPlatformTime::Seconds() : 0.0;
334 Объявляет — double DladdrEndTime = StartTime;
335 Объявляет — double RecordReaderEndTime = StartTime;
336 Объявляет — double SearchEndTime = StartTime;
338 Объявляет — bool RecordFound = false;
340 Объявляет — Dl_info info;
341 Объявляет — bool bDladdrRet = 0;
343 Записывает в bDladdrRet значение dladdr(reinterpret_cast<void*>(ProgramCounter), &info)
344 Записывает в DladdrEndTime значение CheckingEnsureTime ? FPlatformTime::Seconds() : 0.0
346 Если (bDladdrRet != 0)
348   Записывает в out_SymbolInfo.ProgramCounter значение ProgramCounter
350   Если (UNLIKELY(info.dli_fname == nullptr) || UNLIKELY(info.dli_fbase == nullptr))
353     Если (CheckingEnsureTime)
355       Вызывает UE_LOGF(LogCore, VeryVerbose, "Symbol lookup time for 0x%016llx Dladdr: %lfms", reinterpret_cast<void*>(ProgramCounter), (DladdrEndTime - StartTime) * 1000)
359     Возвращает false
362   Объявляет — const ANSICHAR* SOPath = info.dli_fname;
363   Объявляет — const ANSICHAR* SOName = FCStringAnsi::Strrchr(SOPath, '/');
364   Если (SOName)
366     Обновляет SOName операцией += с 1
368   Иначе
370     Записывает в SOName значение SOPath
373   Вызывает FCStringAnsi::Strcpy(out_SymbolInfo.ModuleName, SOName)
374   Записывает в out_SymbolInfo.OffsetInModule значение ProgramCounter - reinterpret_cast<uint64>(info.dli_fbase)
376   Если (info.dli_saddr != nullptr)
378     Записывает в out_SymbolInfo.SymbolDisplacement значение ProgramCounter - reinterpret_cast<uint64>(info.dli_saddr)
381   Иначе
381     Если (info.dli_sname == nullptr)
383       Записывает в out_SymbolInfo.SymbolDisplacement значение out_SymbolInfo.OffsetInModule
386   Если (info.dli_sname != nullptr)
388     Вызывает FCStringAnsi::Strcpy(out_SymbolInfo.FunctionName, info.dli_sname)
391   Объявляет — ANSICHAR ModuleSymbolPath[UNIX_MAX_PATH + 1];
394   Если (FPaths::IsRelative(info.dli_fname))
396     Вызывает FCStringAnsi::Strcpy(ModuleSymbolPath, TCHAR_TO_UTF8(FPlatformProcess::BaseDir()))
397     Ветка препроцессора — #if WITH_LOW_LEVEL_TESTS
402       Объявляет — ANSICHAR ModuleDirectory[UNIX_MAX_PATH + 1];
404       Вызывает FCStringAnsi::Strcpy(ModuleDirectory, ModuleSymbolPath)
405       Вызывает FCStringAnsi::Strcat(ModuleDirectory, "/")
406       Вызывает FCStringAnsi::Strcat(ModuleDirectory, TCHAR_TO_UTF8(*FPaths::GetBaseFilename(out_SymbolInfo.ModuleName)))
409       Объявляет — struct stat StatInfo;
410       Если (stat(ModuleDirectory, &StatInfo) == 0)
412         Вызывает FCStringAnsi::Strcat(ModuleSymbolPath, "/")
413         Вызывает FCStringAnsi::Strcat(ModuleSymbolPath, TCHAR_TO_UTF8(*FPaths::GetBaseFilename(out_SymbolInfo.ModuleName)))
414         Вызывает FCStringAnsi::Strcat(ModuleSymbolPath, "/")
416       Иначе
418         Вызывает FCStringAnsi::Strcat(ModuleSymbolPath, "/")
419         Вызывает FCStringAnsi::Strcat(ModuleSymbolPath, TCHAR_TO_UTF8(*FPaths::GetBaseFilename(out_SymbolInfo.ModuleName)))
420         Вызывает FCStringAnsi::Strcat(ModuleSymbolPath, "Tests")
421         Вызывает FCStringAnsi::Strcat(ModuleSymbolPath, "/")
424     Вызывает FCStringAnsi::Strcat(ModuleSymbolPath, TCHAR_TO_UTF8(*FPaths::GetBaseFilename(out_SymbolInfo.ModuleName)))
425     Вызывает FCStringAnsi::Strcat(ModuleSymbolPath, ".sym")
427   Иначе
429     Вызывает FCStringAnsi::Strcpy(ModuleSymbolPath, TCHAR_TO_UTF8(*FPaths::GetBaseFilename(info.dli_fname, false)))
430     Вызывает FCStringAnsi::Strcat(ModuleSymbolPath, ".sym")
433   Объявляет — RecordReader* RecordReader;
434   Объявляет — FDReader ModuleFDReader;
435   Объявляет — MemoryReader ModuleMemoryReader;
439   Если (GModuleSymbolFileMemory && !FCStringAnsi::Strcmp(SOName, TCHAR_TO_UTF8(FPlatformProcess::ExecutableName())))
441     Вызывает ModuleMemoryReader.Init(GModuleSymbolFileMemory, GModuleSymbolFileMemorySize)
442     Записывает в RecordReader значение &ModuleMemoryReader
444   Иначе
447     Вызывает ModuleFDReader.Init(ModuleSymbolPath)
448     Записывает в RecordReader значение &ModuleFDReader
451   Объявляет — SymbolFileReader Reader(*RecordReader);
453   Записывает в RecordReaderEndTime значение CheckingEnsureTime ? FPlatformTime::Seconds() : 0.0
455   Если (Reader.IsValid())
457     Объявляет — size_t Start = 0;
458     Объявляет — size_t End = Reader.GetRecordCount() - 1;
459     Объявляет — bool bFound = false;
460     Объявляет — uint64 AddressToFind = out_SymbolInfo.OffsetInModule;
463     Объявляет — size_t LastMiddle = 1;
464     Объявляет — size_t Middle = 0;
466     Цикл с условием — while (End - Start > 0 && LastMiddle != Middle)
468       Записывает в LastMiddle значение Middle
469       Записывает в Middle значение (Start + End) / 2
471       Если (Middle + 1 >= Reader.GetRecordCount())
475         Выходит из ближайшего цикла или switch — break;
478       Объявляет — Record Current = Reader.GetRecord(Middle);
479       Объявляет — Record Next = Reader.GetRecord(Middle + 1);
480       Объявляет — size_t Size = Next.Address - Current.Address;
482       Если (AddressToFind >= Current.Address && AddressToFind < Current.Address + Size)
486         Если (Current.LineNumber == 0)
488           Объявляет — Record Previous = Reader.GetRecord(Middle - 1);
489           Если (Previous.LineNumber > 0 && Previous.LineNumber != static_cast<uint32_t>(-1))
491             Записывает в Current.LineNumber значение Previous.LineNumber
495         Объявляет — ANSICHAR TempFileName[sizeof(out_SymbolInfo.Filename)];
496         Вызывает Reader.ReadOffsetIntoMemory(TempFileName, sizeof(TempFileName), Current.FileRelativeOffset)
497         Вызывает FUnixPlatformStackWalk::CopyVirtualPathToLocal(out_SymbolInfo.Filename, sizeof(out_SymbolInfo.Filename), TempFileName)
499         Вызывает Reader.ReadOffsetIntoMemory(out_SymbolInfo.FunctionName, sizeof(out_SymbolInfo.FunctionName), Current.SymbolRelativeOffset)
500         Записывает в out_SymbolInfo.LineNumber значение Current.LineNumber
504         Если (info.dli_sname == nullptr)
506           Записывает в out_SymbolInfo.SymbolDisplacement значение 0x0
510         Если (out_SymbolInfo.Filename[0] == '\0')
512           Выходит из ближайшего цикла или switch — break;
515         Записывает в RecordFound значение true
516         Выходит из ближайшего цикла или switch — break;
518       Иначе
518         Если (AddressToFind > Current.Address)
520           Записывает в Start значение Middle
522         Иначе
524           Записывает в End значение Middle
529   Иначе
529     Если (!FCStringAnsi::Strcmp(SOName, TCHAR_TO_UTF8(FPlatformProcess::ExecutableName())))
531       Объявляет — static bool bReported = false;
532       Если (!bReported)
535         Записывает в bReported значение true
538         Объявляет — const ANSICHAR* Message = "Failed to find symbol file, expected location:\n\"";
539         Вызывает write(STDOUT_FILENO, Message, FCStringAnsi::Strlen(Message))
540         Вызывает write(STDOUT_FILENO, ModuleSymbolPath, FCStringAnsi::Strlen(ModuleSymbolPath))
541         Вызывает write(STDOUT_FILENO, "\"\n", 2)
546 Записывает в SearchEndTime значение CheckingEnsureTime ? FPlatformTime::Seconds() : 0.0
548 Если (CheckingEnsureTime)
550   Вызывает UE_LOGF(LogCore, VeryVerbose, "Symbol lookup time for 0x%016llx Dladdr: %lfms Open: %lfms Search: %lfms", ProgramCounter, (DladdrEndTime - StartTime) * 1000.0, (RecordReaderEndTime - DladdrEndTime) * 1000.0, (SearchEndTime - RecordReaderEndTime) * 1000.0)
557 Возвращает RecordFound
```

<a id="sym-1204622"></a>

## FUnixPlatformStackWalk::ProgramCounterToSymbolInfo

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 561 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FUnixPlatformStackWalk::ProgramCounterToSymbolInfo(uint64 ProgramCounter,FProgramCounterSymbolInfo & out_SymbolInfo)
```

Передаёт управление PopulateProgramCounterSymbolInfoFromSymbolFile с аргументами ProgramCounter, out_SymbolInfo. Сам вызов записан как отдельная инструкция.

AST · строки 561–564

```
563 Вызывает PopulateProgramCounterSymbolInfoFromSymbolFile(ProgramCounter, out_SymbolInfo)
```

<a id="sym-1204623"></a>

## FUnixPlatformStackWalk::ProgramCounterToHumanReadableString

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 566 · function

```
bool FUnixPlatformStackWalk::ProgramCounterToHumanReadableString(int32 CurrentCallDepth,uint64 ProgramCounter,ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize,FGenericCrashContext * Context)
```

AST · строки 566–691

```
581 Если (HumanReadableString && HumanReadableStringSize > 0)
583   Объявляет — ANSICHAR TempArray[MAX_SPRINTF];
584   Если (CurrentCallDepth < 0)
586     Вызывает FCStringAnsi::Sprintf(TempArray, "0x%016llx ", ProgramCounter)
587     Вызывает FCStringAnsi::StrncatTruncateDest(HumanReadableString, HumanReadableStringSize, TempArray)
591   Иначе
593     Вызывает FCStringAnsi::Sprintf(TempArray, "0x%016llx ", ProgramCounter)
594     Вызывает FCStringAnsi::StrncatTruncateDest(HumanReadableString, HumanReadableStringSize, TempArray)
597     Объявляет — FUnixCrashContext* UnixContext = static_cast< FUnixCrashContext* >( Context );
600     Объявляет — bool bAddDetailedInfo = false;
601     Если (UnixContext)
603       Записывает в bAddDetailedInfo значение !FPlatformCrashContext::IsTypeContinuable(UnixContext->GetType())
610     Объявляет — int OffsetToCallsite = CurrentCallDepth > 0 ? 1 : 0;
612     Объявляет — FProgramCounterSymbolInfo TempSymbolInfo;
615     Записывает в bAddDetailedInfo значение PopulateProgramCounterSymbolInfoFromSymbolFile(ProgramCounter - OffsetToCallsite, TempSymbolInfo)
617     Если (bAddDetailedInfo)
620       Вызывает FCStringAnsi::StrncatTruncateDest(HumanReadableString, HumanReadableStringSize, TempSymbolInfo.ModuleName)
621       Вызывает FCStringAnsi::StrncatTruncateDest(HumanReadableString, HumanReadableStringSize, "!")
622       Вызывает FCStringAnsi::StrncatTruncateDest(HumanReadableString, HumanReadableStringSize, TempSymbolInfo.FunctionName)
623       Вызывает FCStringAnsi::Sprintf(TempArray, " [%s:%d]", TempSymbolInfo.Filename, TempSymbolInfo.LineNumber)
624       Вызывает FCStringAnsi::StrncatTruncateDest(HumanReadableString, HumanReadableStringSize, TempArray)
626       Если (UnixContext)
629         Вызывает FCStringAnsi::StrncatTruncateDest(UnixContext->MinidumpCallstackInfo, UE_ARRAY_COUNT(UnixContext->MinidumpCallstackInfo), TempSymbolInfo.ModuleName)
630         Вызывает FCStringAnsi::StrncatTruncateDest(UnixContext->MinidumpCallstackInfo, UE_ARRAY_COUNT(UnixContext->MinidumpCallstackInfo), "!")
631         Вызывает FCStringAnsi::StrncatTruncateDest(UnixContext->MinidumpCallstackInfo, UE_ARRAY_COUNT(UnixContext->MinidumpCallstackInfo), TempSymbolInfo.FunctionName)
632         Вызывает FCStringAnsi::StrncatTruncateDest(UnixContext->MinidumpCallstackInfo, UE_ARRAY_COUNT(UnixContext->MinidumpCallstackInfo), TempArray)
635     Иначе
637       Объявляет — const char* ModuleName = nullptr;
638       Объявляет — const char* FunctionName = nullptr;
641       Если (TempSymbolInfo.ModuleName[0] != '\0')
643         Записывает в ModuleName значение TempSymbolInfo.ModuleName
646       Если (TempSymbolInfo.FunctionName[0] != '\0')
648         Записывает в FunctionName значение TempSymbolInfo.FunctionName
651       Вызывает FCStringAnsi::StrncatTruncateDest(HumanReadableString, HumanReadableStringSize, ModuleName != nullptr ? ModuleName : "")
652       Вызывает FCStringAnsi::StrncatTruncateDest(HumanReadableString, HumanReadableStringSize, "!")
653       Вызывает FCStringAnsi::StrncatTruncateDest(HumanReadableString, HumanReadableStringSize, FunctionName != nullptr ? FunctionName : "UnknownFunction")
654       Вызывает FCStringAnsi::StrncatTruncateDest(HumanReadableString, HumanReadableStringSize, FunctionName && TempSymbolInfo.SymbolDisplacement ? "(+": "(")
656       Если (UnixContext)
658         Вызывает FCStringAnsi::StrncatTruncateDest(UnixContext->MinidumpCallstackInfo, UE_ARRAY_COUNT(UnixContext->MinidumpCallstackInfo), ModuleName != nullptr ? ModuleName : "Unknown")
659         Вызывает FCStringAnsi::StrncatTruncateDest(UnixContext->MinidumpCallstackInfo, UE_ARRAY_COUNT(UnixContext->MinidumpCallstackInfo), "!")
660         Вызывает FCStringAnsi::StrncatTruncateDest(UnixContext->MinidumpCallstackInfo, UE_ARRAY_COUNT(UnixContext->MinidumpCallstackInfo), FunctionName != nullptr ? FunctionName : "UnknownFunction")
661         Вызывает FCStringAnsi::StrncatTruncateDest(UnixContext->MinidumpCallstackInfo, UE_ARRAY_COUNT(UnixContext->MinidumpCallstackInfo), FunctionName && TempSymbolInfo.SymbolDisplacement ? "(+": "(")
664       Если (TempSymbolInfo.SymbolDisplacement > 0x0)
666         Вызывает FCStringAnsi::Sprintf(TempArray, "%p", TempSymbolInfo.SymbolDisplacement)
667         Вызывает FCStringAnsi::StrncatTruncateDest(HumanReadableString, HumanReadableStringSize, TempArray)
669         Если (UnixContext)
671           Вызывает FCStringAnsi::StrncatTruncateDest(UnixContext->MinidumpCallstackInfo, UE_ARRAY_COUNT(UnixContext->MinidumpCallstackInfo), TempArray)
675       Вызывает FCStringAnsi::StrncatTruncateDest(HumanReadableString, HumanReadableStringSize, ")")
677       Если (UnixContext)
679         Вызывает FCStringAnsi::StrncatTruncateDest(UnixContext->MinidumpCallstackInfo, UE_ARRAY_COUNT(UnixContext->MinidumpCallstackInfo), ")")
683     Если (UnixContext)
685       Вызывает FCStringAnsi::StrncatTruncateDest(UnixContext->MinidumpCallstackInfo, UE_ARRAY_COUNT(UnixContext->MinidumpCallstackInfo), "\r\n")
688   Возвращает true
690 Возвращает true
```

<a id="sym-1204624"></a>

## FUnixPlatformStackWalk::StackWalkAndDump

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 693 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FUnixPlatformStackWalk::StackWalkAndDump(ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize,int32 IgnoreCount,void * Context)
```

AST · строки 693–712

```
695 Если (!CanProcessStackWalk(HumanReadableString, HumanReadableStringSize))
697   Завершает вызов без значения
699 Объявляет — TGuardValue<bool> ReentryGuard(GStackWalkInProgress, true);
701 Если (Context == nullptr)
703   Объявляет — FUnixCrashContext CrashContext(ECrashContextType::Crash, TEXT(""));
704   Вызывает CrashContext.InitFromSignal(0, nullptr, nullptr)
705   Записывает в CrashContext.FirstCrashHandlerFrame значение static_cast<uint64*>(__builtin_return_address(0))
706   Вызывает FGenericPlatformStackWalk::StackWalkAndDump(HumanReadableString, HumanReadableStringSize, IgnoreCount, &CrashContext)
708 Иначе
710   Вызывает FGenericPlatformStackWalk::StackWalkAndDump(HumanReadableString, HumanReadableStringSize, IgnoreCount, Context)
```

<a id="sym-1204625"></a>

## FUnixPlatformStackWalk::StackWalkAndDump

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 714 · function

```
void FUnixPlatformStackWalk::StackWalkAndDump(ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize,void * ProgramCounter,void * Context)
```

AST · строки 714–723

```
716 Если (!CanProcessStackWalk(HumanReadableString, HumanReadableStringSize))
718   Завершает вызов без значения
720 Объявляет — TGuardValue<bool> ReentryGuard(GStackWalkInProgress, true);
722 Вызывает FGenericPlatformStackWalk::StackWalkAndDump(HumanReadableString, HumanReadableStringSize, ProgramCounter, Context)
```

<a id="sym-1204626"></a>

## __anon53adb60c0311::FLocalGuardHelper::FLocalGuardHelper

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 731 · function

```
__anon53adb60c0311::FLocalGuardHelper::FLocalGuardHelper(FUnixCrashContext * InContext,ECrashContextType NewType)
```

AST · строки 731–735

```
732 Инициализирует — : Context(InContext), OldType(Context->GetType())
734 Вызывает Context->SetType(NewType)
```

<a id="sym-1204627"></a>

## __anon53adb60c0311::FLocalGuardHelper::~FLocalGuardHelper

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 736 · function

```
__anon53adb60c0311::FLocalGuardHelper::~FLocalGuardHelper()
```

Передаёт управление Context->SetType с аргументами OldType. Сам вызов записан как отдельная инструкция.

AST · строки 736–739

```
738 Вызывает Context->SetType(OldType)
```

<a id="sym-1204628"></a>

## FUnixPlatformStackWalk::StackWalkAndDumpEx

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 747 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FUnixPlatformStackWalk::StackWalkAndDumpEx(ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize,int32 IgnoreCount,uint32 Flags,void * Context)
```

AST · строки 747–767

```
749 Объявляет — const bool bHandlingEnsure = (Flags & EStackWalkFlags::FlagsUsedWhenHandlingEnsure) == EStackWalkFlags::FlagsUsedWhenHandlingEnsure;
750 Записывает в GHandlingEnsure значение bHandlingEnsure
751 Объявляет — ECrashContextType HandlingType = bHandlingEnsure? ECrashContextType::Ensure : ECrashContextType::Crash;
753 Если (Context == nullptr)
755   Объявляет — FUnixCrashContext CrashContext(HandlingType, TEXT(""));
756   Вызывает CrashContext.InitFromSignal(0, nullptr, nullptr)
757   Записывает в CrashContext.FirstCrashHandlerFrame значение static_cast<uint64*>(__builtin_return_address(0))
758   Вызывает FPlatformStackWalk::StackWalkAndDump(HumanReadableString, HumanReadableStringSize, IgnoreCount, &CrashContext)
760 Иначе
762   Объявляет — FLocalGuardHelper Guard(reinterpret_cast<FUnixCrashContext*>(Context), HandlingType);
763   Вызывает FPlatformStackWalk::StackWalkAndDump(HumanReadableString, HumanReadableStringSize, IgnoreCount, Context)
766 Записывает в GHandlingEnsure значение false
```

<a id="sym-1204629"></a>

## FUnixPlatformStackWalk::StackWalkAndDumpEx

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 769 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FUnixPlatformStackWalk::StackWalkAndDumpEx(ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize,void * ProgramCounter,uint32 Flags,void * Context)
```

AST · строки 769–789

```
771 Объявляет — const bool bHandlingEnsure = (Flags & EStackWalkFlags::FlagsUsedWhenHandlingEnsure) == EStackWalkFlags::FlagsUsedWhenHandlingEnsure;
772 Записывает в GHandlingEnsure значение bHandlingEnsure
773 Объявляет — ECrashContextType HandlingType = bHandlingEnsure? ECrashContextType::Ensure : ECrashContextType::Crash;
775 Если (Context == nullptr)
777   Объявляет — FUnixCrashContext CrashContext(HandlingType, TEXT(""));
778   Вызывает CrashContext.InitFromSignal(0, nullptr, nullptr)
779   Записывает в CrashContext.FirstCrashHandlerFrame значение nullptr
780   Вызывает FPlatformStackWalk::StackWalkAndDump(HumanReadableString, HumanReadableStringSize, ProgramCounter, &CrashContext)
782 Иначе
784   Объявляет — FLocalGuardHelper Guard(reinterpret_cast<FUnixCrashContext*>(Context), HandlingType);
785   Вызывает FPlatformStackWalk::StackWalkAndDump(HumanReadableString, HumanReadableStringSize, ProgramCounter, Context)
788 Записывает в GHandlingEnsure значение false
```

<a id="sym-1204630"></a>

## __anon53adb60c0411::OverwriteBacktraceWithRealCallstack

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 793 · function

```
uint32 __anon53adb60c0411::OverwriteBacktraceWithRealCallstack(uint64 * BackTrace,uint32 Size,uint64 * FirstCrashHandlerFrame)
```

AST · строки 793–816

```
795 Если (!GFullCrashCallstack && Size && FirstCrashHandlerFrame != nullptr)
797   Цикл — for (int i = 0; i < Size - 1; i++)
799     Если (FirstCrashHandlerFrame == reinterpret_cast<uint64*>(BackTrace[i]))
801       Операция — i++
802       Объявляет — uint64* OverwriteBackTrace = BackTrace;
804       Цикл — for (int j = i; j < Size; j++)
806         Записывает в *OverwriteBackTrace значение BackTrace[j]
807         Операция — OverwriteBackTrace++
810       Возвращает Size - i
815 Возвращает Size
```

<a id="sym-1204631"></a>

## FUnixPlatformStackWalk::CaptureStackBackTrace

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 819 · function

```
UE_AUTORTFM_ALWAYS_OPEN uint32 FUnixPlatformStackWalk::CaptureStackBackTrace(uint64 * BackTrace,uint32 MaxDepth,void * Context)
```

AST · строки 819–838

```
823 Если ( BackTrace == nullptr || MaxDepth == 0 )
825   Возвращает 0
828 Объявляет — size_t Size = backtrace(reinterpret_cast<void**>(BackTrace), MaxDepth);
830 Объявляет — FUnixCrashContext* UnixContext = reinterpret_cast<FUnixCrashContext*>(Context);
832 Если (UnixContext)
834   Возвращает OverwriteBacktraceWithRealCallstack(BackTrace, Size, UnixContext->FirstCrashHandlerFrame)
837 Возвращает (uint32)Size
```

<a id="sym-1204632"></a>

## FUnixPlatformStackWalk::CaptureStackBackTraceViaFramePointerWalking

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 840 · function

```
UE_AUTORTFM_ALWAYS_OPEN uint32 FUnixPlatformStackWalk::CaptureStackBackTraceViaFramePointerWalking(uint64 * BackTrace,uint32 MaxDepth)
```

AST · строки 840–929

```
842 Ветка препроцессора — #if defined(__aarch64__) || defined(__x86_64__)
843   Объявляет — uint64 StackTopPtr = 0;
846   Объявляет — const bool bIsMainThread = syscall(SYS_gettid) == getpid();
847   Объявляет — static std::atomic<uint64> StackTopMainThread{0};
848   Объявляет — uint64 CachedStackTop = StackTopMainThread.load(std::memory_order_relaxed);
849   Если (bIsMainThread && CachedStackTop != 0)
851     Записывает в StackTopPtr значение CachedStackTop
853   Иначе
855     Объявляет — pthread_attr_t ThreadAttr;
856     Если (pthread_getattr_np(pthread_self(), &ThreadAttr) != 0)
858       Возвращает 0
861     Объявляет — void* StackBase;
862     Объявляет — size_t StackSize;
863     Если (pthread_attr_getstack(&ThreadAttr, &StackBase, &StackSize) != 0)
865       Вызывает pthread_attr_destroy(&ThreadAttr)
866       Возвращает 0
869     Вызывает pthread_attr_destroy(&ThreadAttr)
871     Записывает в StackTopPtr значение (uint64)StackBase + StackSize
873     Если (bIsMainThread)
875       Вызывает StackTopMainThread.store(StackTopPtr, std::memory_order_relaxed)
879   Операция — struct StackFrame { StackFrame* NextFrame; UPTRINT ReturnPtr; inline UPTRINT GetReturnPtr() { #if defined(__aarch64__) uintptr_t Ptr = ReturnPtr; // xpaclri operates on the link register (x30), so move value there and back. // This instruction is HINT #7, mapped to NOP on pre-PAC architectures. asm volatile( "mov x30, %0\n" "xpaclri\n" "mov %0, x30\n" : "+r"(Ptr) : : "x30" ); return Ptr; #else return ReturnPtr; #endif } }
905   Объявляет — StackFrame* FrameStart = (StackFrame*)__builtin_frame_address(0);
906   Если (FrameStart == nullptr)
908     Возвращает 0
911   Объявляет — StackFrame* FrameEnd = (StackFrame*)StackTopPtr;
912   Объявляет — uint32 NumStackFrames = 0;
914   Цикл — for (StackFrame* CurrentFrame = FrameStart; NumStackFrames < MaxDepth && CurrentFrame->NextFrame > FrameStart && CurrentFrame->NextFrame < FrameEnd && ((UPTRINT)CurrentFrame->NextFrame & (sizeof(StackFrame) - 1)) == 0 && // stop at unaligned frame CurrentFrame->GetReturnPtr() != 0; // stop if function ptr is 0 CurrentFrame = CurrentFrame->NextFrame, NumStackFrames++)
922     Записывает в BackTrace[NumStackFrames] значение CurrentFrame->GetReturnPtr()
925   Возвращает NumStackFrames
926   Ветка препроцессора — #else
927     Возвращает 0
```

<a id="sym-1204633"></a>

## FUnixPlatformStackWalk::CaptureStackBackTraceViaFramePointerWalking::StackFrame::GetReturnPtr

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 884 · function

```
UPTRINT FUnixPlatformStackWalk::CaptureStackBackTraceViaFramePointerWalking::StackFrame::GetReturnPtr()
```

AST · строки 884–902

```
886 Ветка препроцессора — #if defined(__aarch64__)
887   Объявляет — uintptr_t Ptr = ReturnPtr;
890   Операция — asm volatile( "mov x30, %0\n" "xpaclri\n" "mov %0, x30\n" : "+r"(Ptr) : : "x30" )
898   Возвращает Ptr
899   Ветка препроцессора — #else
900     Возвращает ReturnPtr
```

<a id="sym-1204634"></a>

## __anon53adb60c0511::WaitForSignalHandlerToFinishOrCrash

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 937 · function

```
void __anon53adb60c0511::WaitForSignalHandlerToFinishOrCrash(ThreadStackUserData & ThreadStack)
```

AST · строки 937–960

```
939 Объявляет — const double MaxWait = GUnixStackWalkNoCrashOnTimeout ? CrashHandlingThreadStackMaxWait : CVarUnixPlatformThreadCallStackMaxWait.AsVariable()->GetFloat();
942 Объявляет — double EndWaitTimestamp = FPlatformTime::Seconds() + MaxWait;
943 Объявляет — double CurrentTimestamp = FPlatformTime::Seconds();
945 Цикл с условием — while (!ThreadStack.bDone)
947   Если (CurrentTimestamp > EndWaitTimestamp)
949     Если (GUnixStackWalkNoCrashOnTimeout)
952       Завершает вызов без значения
955     Записывает в *(int*)0x10 значение 0x0
958   Записывает в CurrentTimestamp значение FPlatformTime::Seconds()
```

<a id="sym-1204635"></a>

## __anon53adb60c0511::GatherCallstackFromThread

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 962 · function

```
void __anon53adb60c0511::GatherCallstackFromThread(ThreadStackUserData & ThreadStack,uint64 ThreadId)
```

AST · строки 962–988

```
964 Объявляет — sigval UserData;
965 Записывает в UserData.sival_ptr значение &ThreadStack
967 Объявляет — siginfo_t info;
968 Вызывает memset (&info, 0, sizeof (siginfo_t))
969 Записывает в info.si_signo значение THREAD_CALLSTACK_GENERATOR
970 Записывает в info.si_code значение SI_QUEUE
971 Записывает в info.si_pid значение syscall(SYS_getpid)
972 Записывает в info.si_uid значение syscall(SYS_getuid)
973 Записывает в info.si_value значение UserData
977 Если (syscall(SYS_rt_tgsigqueueinfo, info.si_pid, ThreadId, THREAD_CALLSTACK_GENERATOR, &info) == 0)
979   Вызывает WaitForSignalHandlerToFinishOrCrash(ThreadStack)
981   Если (!ThreadStack.bDone && GUnixStackWalkNoCrashOnTimeout)
985     Записывает в ThreadStack.BackTraceCount значение 0
```

<a id="sym-1204636"></a>

## FUnixPlatformStackWalk::ThreadStackWalkAndDump

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 991 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FUnixPlatformStackWalk::ThreadStackWalkAndDump(ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize,int32 IgnoreCount,uint32 ThreadId)
```

AST · строки 991–1007

```
993 Если (!CanProcessStackWalk(HumanReadableString, HumanReadableStringSize))
995   Завершает вызов без значения
997 Объявляет — TGuardValue<bool> ReentryGuard(GStackWalkInProgress, true);
999 Объявляет — ThreadStackUserData ThreadCallStack;
1000 Записывает в ThreadCallStack.bCaptureCallStack значение true
1001 Записывает в ThreadCallStack.CallStackSize значение HumanReadableStringSize
1002 Записывает в ThreadCallStack.CallStack значение HumanReadableString
1003 Записывает в ThreadCallStack.BackTraceCount значение 0
1004 Записывает в ThreadCallStack.bDone значение false
1006 Вызывает GatherCallstackFromThread(ThreadCallStack, ThreadId)
```

<a id="sym-1204637"></a>

## FUnixPlatformStackWalk::CaptureThreadStackBackTrace

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 1009 · function

```
UE_AUTORTFM_ALWAYS_OPEN uint32 FUnixPlatformStackWalk::CaptureThreadStackBackTrace(uint64 ThreadId,uint64 * BackTrace,uint32 MaxDepth,void * Context)
```

AST · строки 1009–1034

```
1016 Объявляет — static constexpr uint32 RingBufferSize = 8;
1017 Объявляет — static ThreadStackUserData StaticRingBuffer[RingBufferSize];
1018 Объявляет — static uint32 RingBufferIndex = 0;
1019 Объявляет — ThreadStackUserData StackThreadBackTrace;
1021 Объявляет — ThreadStackUserData& ThreadBackTrace = GUnixStackWalkNoCrashOnTimeout ? StaticRingBuffer[RingBufferIndex++ % RingBufferSize] : StackThreadBackTrace;
1024 Записывает в ThreadBackTrace.bCaptureCallStack значение false
1025 Записывает в ThreadBackTrace.CallStackSize значение MaxDepth
1026 Записывает в ThreadBackTrace.BackTrace значение BackTrace
1027 Записывает в ThreadBackTrace.BackTraceCount значение 0
1028 Записывает в ThreadBackTrace.bDone значение false
1030 Вызывает GatherCallstackFromThread(ThreadBackTrace, ThreadId)
1033 Возвращает ThreadBackTrace.BackTraceCount
```

<a id="sym-1204638"></a>

## __anon53adb60c0611::NumberOfDynamicLibrariesCallback

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 1038 · function

```
int __anon53adb60c0611::NumberOfDynamicLibrariesCallback(struct dl_phdr_info * Info,size_t,void * Data)
```

AST · строки 1038–1048

```
1040 Объявляет — int* Size = static_cast<int*>(Data);
1041 Если (Info->dlpi_name)
1043   Операция — (*Size)++
1047 Возвращает 0
```

<a id="sym-1204639"></a>

## FUnixPlatformStackWalk::GetProcessModuleCount

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 1051 · function

```
UE_AUTORTFM_ALWAYS_OPEN int32 FUnixPlatformStackWalk::GetProcessModuleCount()
```

AST · строки 1051–1057

```
1053 Объявляет — int Size = 0;
1054 Вызывает dl_iterate_phdr(NumberOfDynamicLibrariesCallback, &Size)
1056 Возвращает Size
```

<a id="sym-1204640"></a>

## __anon53adb60c0711::CollectModuleSignatures

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 1068 · function

```
int __anon53adb60c0711::CollectModuleSignatures(struct dl_phdr_info * Info,size_t,void * Data)
```

AST · строки 1068–1113

```
1070 Объявляет — ProcessModuleSignatures* Modules = static_cast<ProcessModuleSignatures*>(Data);
1072 Если (Info->dlpi_name)
1074   Объявляет — int TotalMemSize = 0;
1075   Объявляет — uint64 RealBase = 0;
1076   Объявляет — bool bRealBaseSet = false;
1077   Цикл — for (int i = 0; i < Info->dlpi_phnum; i++)
1079     Обновляет TotalMemSize операцией += с Info->dlpi_phdr[i].p_memsz
1082     Если (!bRealBaseSet && Info->dlpi_phdr[i].p_type == PT_LOAD)
1084       Записывает в RealBase значение (uint64)(Info->dlpi_addr + Info->dlpi_phdr[i].p_vaddr)
1085       Записывает в bRealBaseSet значение true
1089   Объявляет — FString ImageName = FPaths::GetCleanFilename(Info->dlpi_name);
1092   Если (ImageName.IsEmpty())
1094     Записывает в ImageName значение FPlatformProcess::ExecutableName(false)
1097   Объявляет — FStackWalkModuleInfo StackInfo;
1098   Вызывает memset(&StackInfo, 0, sizeof(StackInfo))
1099   Записывает в StackInfo.BaseOfImage значение RealBase
1101   Вызывает FCString::Strcpy(StackInfo.ImageName, *ImageName)
1102   Записывает в StackInfo.ImageSize значение TotalMemSize
1103   Вызывает FCString::Strcpy(StackInfo.LoadedImageName, *ImageName)
1104   Вызывает FCString::Strcpy(StackInfo.ModuleName, *ImageName)
1105   Вызывает FMemory::Memzero(&StackInfo.PdbSig70, sizeof(StackInfo.PdbSig70))
1107   Записывает в Modules->ModuleSignatures[Modules->Index] значение StackInfo
1108   Операция — Modules->Index++
1112 Возвращает Modules->Index >= Modules->ModuleSignaturesSize
```

<a id="sym-1204641"></a>

## FUnixPlatformStackWalk::GetProcessModuleSignatures

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 1116 · function

```
UE_AUTORTFM_ALWAYS_OPEN int32 FUnixPlatformStackWalk::GetProcessModuleSignatures(FStackWalkModuleInfo * ModuleSignatures,const int32 ModuleSignaturesSize)
```

AST · строки 1116–1127

```
1118 Если (ModuleSignatures == nullptr || ModuleSignaturesSize == 0)
1120   Возвращает 0
1123 Объявляет — ProcessModuleSignatures Signatures{ModuleSignatures, ModuleSignaturesSize, 0};
1124 Вызывает dl_iterate_phdr(CollectModuleSignatures, &Signatures)
1126 Возвращает Signatures.Index
```

<a id="sym-1204642"></a>

## ReportAssert

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 1133 · function

```
void ReportAssert(const TCHAR * ErrorMessage,void * ProgramCounter)
```

AST · строки 1133–1140

```
1135 Записывает в GCrashErrorMessage значение ErrorMessage
1136 Записывает в GCrashErrorProgramCounter значение ProgramCounter
1137 Записывает в GCrashErrorType значение ECrashContextType::Assert
1139 Вызывает FPlatformMisc::RaiseException(1)
```

<a id="sym-1204643"></a>

## ReportGPUCrash

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 1142 · function

```
void ReportGPUCrash(const TCHAR * ErrorMessage,void * ProgramCounter)
```

AST · строки 1142–1154

```
1144 Если (ProgramCounter == nullptr)
1146   Записывает в ProgramCounter значение PLATFORM_RETURN_ADDRESS()
1149 Записывает в GCrashErrorMessage значение ErrorMessage
1150 Записывает в GCrashErrorProgramCounter значение ProgramCounter
1151 Записывает в GCrashErrorType значение ECrashContextType::GPUCrash
1153 Вызывает FPlatformMisc::RaiseException(1)
```

<a id="sym-1204644"></a>

## ReportEnsure

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 1159 · function

```
void ReportEnsure(const TCHAR * ErrorMessage,void * ProgramCounter)
```

AST · строки 1159–1180

```
1162 Вызывает ReportLock.Lock()
1164 Если (bReentranceGuard)
1166   Вызывает ReportLock.Unlock()
1167   Завершает вызов без значения
1170 Записывает в bReentranceGuard значение true
1172 Объявляет — FUnixCrashContext EnsureContext(ECrashContextType::Ensure, ErrorMessage);
1173 Вызывает EnsureContext.InitFromDiagnostics(ProgramCounter)
1175 Вызывает EnsureContext.CaptureStackTrace(ProgramCounter)
1176 Вызывает EnsureContext.GenerateCrashInfoAndLaunchReporter()
1178 Записывает в bReentranceGuard значение false
1179 Вызывает ReportLock.Unlock()
```

<a id="sym-1204645"></a>

## ReportStall

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 1182 · function

```
void ReportStall(const TCHAR * Message,uint32 ThreadId)
```

AST · строки 1182–1203

```
1185 Вызывает ReportLock.Lock()
1187 Если (bReentranceGuard)
1189   Вызывает ReportLock.Unlock()
1190   Завершает вызов без значения
1193 Записывает в bReentranceGuard значение true
1195 Объявляет — FUnixCrashContext StallContext(ECrashContextType::Stall, Message);
1196 Вызывает StallContext.InitFromDiagnostics()
1198 Вызывает StallContext.CaptureThreadStackTrace(ThreadId)
1199 Вызывает StallContext.GenerateCrashInfoAndLaunchReporter()
1201 Записывает в bReentranceGuard значение false
1202 Вызывает ReportLock.Unlock()
```

<a id="sym-1204646"></a>

## ReportHang

Source/Runtime/Core/Private/Unix/UnixPlatformStackWalk.cpp, строка 1205 · function

```
void ReportHang(const TCHAR * ErrorMessage,const uint64 * StackFrames,int32 NumStackFrames,uint32 HungThreadId)
```

AST · строки 1205–1219

```
1207 Вызывает ReportLock.Lock()
1208 Если (!bReentranceGuard)
1210   Записывает в bReentranceGuard значение true
1212   Объявляет — FUnixCrashContext HangContext(ECrashContextType::Hang, ErrorMessage);
1213   Вызывает HangContext.SetPortableCallStack(StackFrames, NumStackFrames)
1214   Вызывает HangContext.GenerateCrashInfoAndLaunchReporter()
1216   Записывает в bReentranceGuard значение false
1218 Вызывает ReportLock.Unlock()
```

<a id="sym-1204647"></a>

## UnixPlatformLookupSyscallNumberFromName

Source/Runtime/Core/Private/Unix/UnixPlatformSyscallTable.cpp, строка 15 · function

```
int UnixPlatformLookupSyscallNumberFromName(const FString & SyscallName)
```

AST с фрагментами · строки 15–676

```
21 Объявляет — static FSyscallEntry SyscallNameToNumber[] = { // These syscall numbers are from the kernel #if PLATFORM_CPU_X86_FAMILY {TEXT("read"), 0}, {TEXT("write"), 1}, {TEXT("open"), 2}, {TEXT("close"), 3}, {TEXT("stat"), 4}, {TEXT("fstat"), 5}, {TEXT("lstat"), 6}, {TEXT("poll"), 7}, {TEXT("lseek"), 8}, {TEXT("mmap"), 9}, {TEXT("mprotect"), 10}, {TEXT("munmap"), 11}, {TEXT("brk"), 12}, {TEXT("rt_sigaction"), 13}, {TEXT("rt_sigprocmask"),14}, {TEXT("rt_sigreturn"), 15}, {TEXT("ioctl"), 16}, {TEXT("pread64"), 17}, {TEXT("pwrite64"), 18}, {TEXT("readv"), 19}, {TEXT("writev"), 20}, {TEXT("access"), 21}, {TEXT("pipe"), 22}, {TEXT("select"), 23}, {TEXT("sched_yield"), 24}, {TEXT("mremap"), 25}, {TEXT("msync"), 26}, {TEXT("mincore"), 27}, {TEXT("madvise"), 28}, {TEXT("shmget"), 29}, {TEXT("shmat"), 30}, {TEXT("shmctl"), 31}, {TEXT("dup"), 32}, {TEXT("dup2"), 33}, {TEXT("pause"), 34}, {TEXT("nanosleep"), 35}, {TEXT("getitimer"), 36}, {TEXT("alarm"), 37}, {TEXT("setitimer"), 38}, {TEXT("getpid"), 39}, {TEXT("sendfile"), 40}, {TEXT("socket"), 41}, {TEXT("connect"), 42}, {TEXT("accept"), 43}, {TEXT("sendto"), 44}, {TEXT("recvfrom"), 45}, {TEXT("sendmsg"), 46}, {TEXT("recvmsg"), 47}, {TEXT("shutdown"), 48}, {TEXT("bind"), 49}, {TEXT("listen"), 50}, {TEXT("getsockname"), 51}, {TEXT("getpeername"), 52}, {TEXT("socketpair"), 53}, {TEXT("setsockopt"), 54}, {TEXT("getsockopt"), 55}, {TEXT("clone"), 56}, {TEXT("fork"), 57}, {TEXT("vfork"), 58}, {TEXT("execve"), 59}, {TEXT("exit"), 60}, {TEXT("wait4"), 61}, {TEXT("kill"), 62}, {TEXT("uname"), 63}, {TEXT("semget"), 64}, {TEXT("semop"), 65}, {TEXT("semctl"), 66}, {TEXT("shmdt"), 67}, {TEXT("msgget"), 68}, {TEXT("msgsnd"), 69}, {TEXT("msgrcv"), 70}, {TEXT("msgctl"), 71}, {TEXT("fcntl"), 72}, {TEXT("flock"), 73}, {TEXT("fsync"), 74}, {TEXT("fdatasync"), 75}, {TEXT("truncate"), 76}, {TEXT("ftruncate"), 77}, {TEXT("getdents"), 78}, {TEXT("getcwd"), 79}, {TEXT("chdir"), 80}, {TEXT("fchdir"), 81}, {TEXT("rename"), 82}, {TEXT("mkdir"), 83}, {TEXT("rmdir"), 84}, {TEXT("creat"), 85}, {TEXT("link"), 86}, {TEXT("unlink"), 87}, {TEXT("symlink"), 88}, {TEXT("readlink"), 89}, {TEXT("chmod"), 90}, {TEXT("fchmod"), 91}, {TEXT("chown"), 92}, {TEXT("fchown"), 93}, {TEXT("lchown"), 94}, {TEXT("umask"), 95}, {TEXT("gettimeofday"), 96}, {TEXT("getrlimit"), 97}, {TEXT("getrusage"), 98}, {TEXT("sysinfo"), 99}, {TEXT("times"), 100}, {TEXT("ptrace"), 101}, {TEXT("getuid"), 102}, {TEXT("syslog"), 103}, {TEXT("getgid"), 104}, {TEXT("setuid"), 105}, {TEXT("setgid"), 106}, {TEXT("geteuid"), 107}, {TEXT("getegid"), 108}, {TEXT("setpgid"), 109}, {TEXT("getppid"), 110}, {TEXT("getpgrp"), 111}, {TEXT("setsid"), 112}, {TEXT("setreuid"), 113}, {TEXT("setregid"), 114}, {TEXT("getgroups"), 115}, {TEXT("setgroups"), 116}, {TEXT("setresuid"), 117}, {TEXT("getresuid"), 118}, {TEXT("setresgid"), 119}, {TEXT("getresgid"), 120}, {TEXT("getpgid"), 121}, {TEXT("setfsuid"), 122}, {TEXT("setfsgid"), 123}, {TEXT("getsid"), 124}, {TEXT("capget"), 125}, {TEXT("capset"), 126}, {TEXT("rt_sigpending"), 127}, {TEXT("rt_sigtimedwait"), 128}, {TEXT("rt_sigqueueinfo"), 129}, {TEXT("rt_sigsuspend"), 130}, {TEXT("sigaltstack"), 131}, {TEXT("utime"), 132}, {TEXT("mknod"), 133}, {TEXT("uselib"), 134}, {TEXT("personality"), 135}, {TEXT("ustat"), 136}, {TEXT("statfs"), 137}, {TEXT("fstatfs"), 138}, {TEXT("sysfs"), 139}, {TEXT("getpriority"), 140}, {TEXT("setpriority"), 141}, {TEXT("sched_setparam"), 142}, {TEXT("sched_getparam"), 143}, {TEXT("sched_setscheduler"), 144}, {TEXT("sched_getscheduler"), 145}, {TEXT("sched_get_priority_max"), 146}, {TEXT("sched_get_priority_min"), 147}, {TEXT("sched_rr_get_interval"), 148}, {TEXT("mlock"), 149}, {TEXT("munlock"), 150}, {TEXT("mlockall"), 151}, {TEXT("munlockall"), 152}, {TEXT("vhangup"), 153}, {TEXT("modify_ldt"), 154}, {TEXT("pivot_root"), 155}, {TEXT("_sysctl"), 156}, {TEXT("prctl"), 157}, {TEXT("arch_prctl"), 158}, {TEXT("adjtimex"), 159}, {TEXT("setrlimit"), 160}, {TEXT("chroot"), 161}, {TEXT("sync"), 162}, {TEXT("acct"), 163}, {TEXT("settimeofday"), 164}, {TEXT("mount"), 165}, {TEXT("umount2"), 166}, {TEXT("swapon"), 167}, {TEXT("swapoff"), 168}, {TEXT("reboot"), 169}, {TEXT("sethostname"), 170}, {TEXT("setdomainname"), 171}, {TEXT("iopl"), 172}, {TEXT("ioperm"), 173}, {TEXT("create_module"), 174}, {TEXT("init_module"), 175}, {TEXT("delete_module"), 176}, {TEXT("get_kernel_syms"), 177}, {TEXT("query_module"), 178}, {TEXT("quotactl"), 179}, {TEXT("nfsservctl"), 180}, {TEXT("getpmsg"), 181}, {TEXT("putpmsg"), 182}, {TEXT("afs_syscall"), 183}, {TEXT("tuxcall"), 184}, {TEXT("security"), 185}, {TEXT("gettid"), 186}, {TEXT("readahead"), 187}, {TEXT("setxattr"), 188}, {TEXT("lsetxattr"), 189}, {TEXT("fsetxattr"), 190}, {TEXT("getxattr"), 191}, {TEXT("lgetxattr"), 192}, {TEXT("fgetxattr"), 193}, {TEXT("listxattr"), 194}, {TEXT("llistxattr"), 195}, {TEXT("flistxattr"), 196}, {TEXT("removexattr"), 197}, {TEXT("lremovexattr"), 198}, {TEXT("fremovexattr"), 199}, {TEXT("tkill"), 200}, {TEXT("time"), 201}, {TEXT("futex"), 202}, {TEXT("sched_setaffinity"), 203}, {TEXT("sched_getaffinity"), 204}, {TEXT("set_thread_area"), 205}, {TEXT("io_setup"), 206}, {TEXT("io_destroy"), 207}, {TEXT("io_getevents"), 208}, {TEXT("io_submit"), 209}, {TEXT("io_cancel"), 210}, {TEXT("get_thread_area"), 211}, {TEXT("lookup_dcookie"), 212}, {TEXT("epoll_create"), 213}, {TEXT("epoll_ctl_old"), 214}, {TEXT("epoll_wait_old"), 215}, {TEXT("remap_file_pages"), 216}, {TEXT("getdents64"), 217}, {TEXT("set_tid_address"), 218}, {TEXT("restart_syscall"), 219}, {TEXT("semtimedop"), 220}, {TEXT("fadvise64"), 221}, {TEXT("timer_create"), 222}, {TEXT("timer_settime"), 223}, {TEXT("timer_gettime"), 224}, {TEXT("timer_getoverrun"), 225}, {TEXT("timer_delete"), 226}, {TEXT("clock_settime"), 227}, {TEXT("clock_gettime"), 228}, {TEXT("clock_getres"), 229}, {TEXT("clock_nanosleep"), 230}, {TEXT("exit_group"), 231}, {TEXT("epoll_wait"), 232}, {TEXT("epoll_ctl"), 233}, {TEXT("tgkill"), 234}, {TEXT("utimes"), 235}, {TEXT("vserver"), 236}, {TEXT("mbind"), 237}, {TEXT("set_mempolicy"), 238}, {TEXT("get_mempolicy"), 239}, {TEXT("mq_open"), 240}, {TEXT("mq_unlink"), 241}, {TEXT("mq_timedsend"), 242}, {TEXT("mq_timedreceive"), 243}, {TEXT("mq_notify"), 244}, {TEXT("mq_getsetattr"), 245}, {TEXT("kexec_load"), 246}, {TEXT("waitid"), 247}, {TEXT("add_key"), 248}, {TEXT("request_key"), 249}, {TEXT("keyctl"), 250}, {TEXT("ioprio_set"), 251}, {TEXT("ioprio_get"), 252}, {TEXT("inotify_init"), 253}, {TEXT("inotify_add_watch"), 254}, {TEXT("inotify_rm_watch"), 255}, {TEXT("migrate_pages"), 256}, {TEXT("openat"), 257}, {TEXT("mkdirat"), 258}, {TEXT("mknodat"), 259}, {TEXT("fchownat"), 260}, {TEXT("futimesat"), 261}, {TEXT("newfstatat"), 262}, {TEXT("unlinkat"), 263}, {TEXT("renameat"), 264}, {TEXT("linkat"), 265}, {TEXT("symlinkat"), 266}, {TEXT("readlinkat"), 267}, {TEXT("fchmodat"), 268}, {TEXT("faccessat"), 269}, {TEXT("pselect6"), 270}, {TEXT("ppoll"), 271}, {TEXT("unshare"), 272}, {TEXT("set_robust_list"), 273}, {TEXT("get_robust_list"), 274}, {TEXT("splice"), 275}, {TEXT("tee"), 276}, {TEXT("sync_file_range"), 277}, {TEXT("vmsplice"), 278}, {TEXT("move_pages"), 279}, {TEXT("utimensat"), 280}, {TEXT("epoll_pwait"), 281}, {TEXT("signalfd"), 282}, {TEXT("timerfd_create"), 283}, {TEXT("eventfd"), 284}, {TEXT("fallocate"), 285}, {TEXT("timerfd_settime"), 286}, {TEXT("timerfd_gettime"), 287}, {TEXT("accept4"), 288}, {TEXT("signalfd4"), 289}, {TEXT("eventfd2"), 290}, {TEXT("epoll_create1"), 291}, {TEXT("dup3"), 292}, {TEXT("pipe2"), 293}, {TEXT("inotify_init1"), 294}, {TEXT("preadv"), 295}, {TEXT("pwritev"), 296}, {TEXT("rt_tgsigqueueinfo"), 297}, {TEXT("perf_event_open"), 298}, {TEXT("recvmmsg"), 299}, {TEXT("fanotify_init"), 300}, {TEXT("fanotify_mark"), 301}, {TEXT("prlimit64"), 302}, {TEXT("name_to_handle_at"), 303}, {TEXT("open_by_handle_at"), 304}, {TEXT("clock_adjtime"), 305}, {TEXT("syncfs"), 306}, {TEXT("sendmmsg"), 307}, {TEXT("setns"), 308}, {TEXT("getcpu"), 309}, {TEXT("process_vm_readv"), 310}, {TEXT("process_vm_writev"), 311}, {TEXT("kcmp"), 312}, {TEXT("finit_module"), 313}, {TEXT("sched_setattr"), 314}, {TEXT("sched_getattr"), 315}, {TEXT("renameat2"), 316}, {TEXT("seccomp"), 317}, {TEXT("getrandom"), 318}, {TEXT("memfd_create"), 319}, {TEXT("kexec_file_load"), 320}, {TEXT("bpf"), 321}, {TEXT("execveat"), 322}, {TEXT("userfaultfd"), 323}, {TEXT("membarrier"), 324}, {TEXT("mlock2"), 325}, {TEXT("copy_file_range"), 326}, {TEXT("preadv2"), 327}, {TEXT("pwritev2"), 328}, {TEXT("pkey_mprotect"), 329}, {TEXT("pkey_alloc"), 330}, {TEXT("pkey_free"), 331}, {TEXT("statx"), 332}, {TEXT("io_pgetevents"), 333}, {TEXT("rseq"), 334}, {TEXT("pidfd_send_signal"), 424}, {TEXT("io_uring_setup"), 425}, {TEXT("io_uring_enter"), 426}, {TEXT("io_uring_register"), 427}, {TEXT("open_tree"), 428}, {TEXT("move_mount"), 429}, {TEXT("fsopen"), 430}, {TEXT("fsconfig"), 431}, {TEXT("fsmount"), 432}, {TEXT("fspick"), 433}, {TEXT("pidfd_open"), 434}, {TEXT("clone3"), 435}, {TEXT("close_range"), 436}, {TEXT("openat2"), 437}, {TEXT("pidfd_getfd"), 438}, {TEXT("faccessat2"), 439}, {TEXT("process_madvise"), 440}, {TEXT("epoll_pwait2"), 441}, {TEXT("mount_setattr"), 442}, {TEXT("quotactl_fd"), 443}, {TEXT("landlock_create_ruleset"), 444}, {TEXT("landlock_add_rule"), 445}, {TEXT("landlock_restrict_self"), 446}, {TEXT("memfd_secret"), 447}, {TEXT("process_mrelease"), 448}, #elif PLATFORM_CPU_ARM_FAMILY {TEXT("io_setup"), 0}, {TEXT("io_destroy"), 1}, {TEXT("io_submit"), 2}, {TEXT("io_cancel"), 3}, {TEXT("io_getevents"), 4}, {TEXT("setxattr"), 5}, {TEXT("lsetxattr"), 6}, {TEXT("fsetxattr"), 7}, {TEXT("getxattr"), 8}, {TEXT("lgetxattr"), 9}, {TEXT("fgetxattr"), 10}, {TEXT("listxattr"), 11}, {TEXT("llistxattr"), 12}, {TEXT("flistxattr"), 13}, {TEXT("removexattr"), 14}, {TEXT("lremovexattr"), 15}, {TEXT("fremovexattr"), 16}, {TEXT("getcwd"), 17}, {TEXT("lookup_dcookie"),18}, {TEXT("eventfd2"), 19}, {TEXT("epoll_create1"), 20}, {TEXT("epoll_ctl"), 21}, {TEXT("epoll_pwait"), 22}, {TEXT("dup"), 23}, {TEXT("dup3"), 24}, {TEXT("fcntl"), 25}, {TEXT("inotify_init1"), 26}, {TEXT("inotify_add_watch"), 27}, {TEXT("inotify_rm_watch"), 28}, {TEXT("ioctl"), 29}, {TEXT("ioprio_set"), 30}, {TEXT("ioprio_get"), 31}, {TEXT("flock"), 32}, {TEXT("mknodat"), 33}, {TEXT("mkdirat"), 34}, {TEXT("unlinkat"), 35}, {TEXT("symlinkat"), 36}, {TEXT("linkat"), 37}, {TEXT("renameat"), 38}, {TEXT("umount2"), 39}, {TEXT("mount"), 40}, {TEXT("pivot_root"), 41}, {TEXT("nfsservctl"), 42}, {TEXT("statfs"), 43}, {TEXT("fstatfs"), 44}, {TEXT("truncate"), 45}, {TEXT("ftruncate"), 46}, {TEXT("fallocate"), 47}, {TEXT("faccessat"), 48}, {TEXT("chdir"), 49}, {TEXT("fchdir"), 50}, {TEXT("chroot"), 51}, {TEXT("fchmod"), 52}, {TEXT("fchmodat"), 53}, {TEXT("fchownat"), 54}, {TEXT("fchown"), 55}, {TEXT("openat"), 56}, {TEXT("close"), 57}, {TEXT("vhangup"), 58}, {TEXT("pipe2"), 59}, {TEXT("quotactl"), 60}, {TEXT("getdents64"), 61}, {TEXT("lseek"), 62}, {TEXT("read"), 63}, {TEXT("write"), 64}, {TEXT("readv"), 65}, {TEXT("writev"), 66}, {TEXT("pread64"), 67}, {TEXT("pwrite64"), 68}, {TEXT("preadv"), 69}, {TEXT("pwritev"), 70}, {TEXT("sendfile"), 71}, {TEXT("pselect6"), 72}, {TEXT("ppoll"), 73}, {TEXT("signalfd4"), 74}, {TEXT("vmsplice"), 75}, {TEXT("splice"), 76}, {TEXT("tee"), 77}, {TEXT("readlinkat"),78}, {TEXT("newfstatat"),79}, {TEXT("fstat"), 80}, {TEXT("sync"), 81}, {TEXT("fsync"), 82}, {TEXT("fdatasync"), 83}, {TEXT("sync_file_range"), 84}, {TEXT("timerfd_create"), 85}, {TEXT("timerfd_settime"), 86}, {TEXT("timerfd_gettime"), 87}, {TEXT("utimensat"), 88}, {TEXT("acct"), 89}, {TEXT("capget"), 90}, {TEXT("capset"), 91}, {TEXT("personality"), 92}, {TEXT("exit"), 93}, {TEXT("exit_group"), 94}, {TEXT("waitid"), 95}, {TEXT("set_tid_address"), 96}, {TEXT("unshare"), 97}, {TEXT("futex"), 98}, {TEXT("set_robust_list"), 99}, {TEXT("get_robust_list"), 100}, {TEXT("nanosleep"), 101}, {TEXT("getitimer"), 102}, {TEXT("setitimer"), 103}, {TEXT("kexec_load"), 104}, {TEXT("init_module"), 105}, {TEXT("delete_module"), 106}, {TEXT("timer_create"), 107}, {TEXT("timer_gettime"), 108}, {TEXT("timer_getoverrun"), 109}, {TEXT("timer_settime"), 110}, {TEXT("timer_delete"), 111}, {TEXT("clock_settime"), 112}, {TEXT("clock_gettime"), 113}, {TEXT("clock_getres"), 114}, {TEXT("clock_nanosleep"), 115}, {TEXT("syslog"), 116}, {TEXT("ptrace"), 117}, {TEXT("sched_setparam"), 118}, {TEXT("sched_setscheduler"),119}, {TEXT("sched_getscheduler"),120}, {TEXT("sched_getparam"), 121}, {TEXT("sched_setaffinity"), 122}, {TEXT("sched_getaffinity"), 123}, {TEXT("sched_yield"), 124}, {TEXT("sched_get_priority_max"), 125}, {TEXT("sched_get_priority_min"), 126}, {TEXT("sched_rr_get_interval"), 127}, {TEXT("restart_syscall"), 128}, {TEXT("kill"), 129}, {TEXT("tkill"), 130}, {TEXT("tgkill"), 131}, {TEXT("sigaltstack"), 132}, {TEXT("rt_sigsuspend"), 133}, {TEXT("rt_sigaction"), 134}, {TEXT("rt_sigprocmask"), 135}, {TEXT("rt_sigpending"), 136}, {TEXT("rt_sigtimedwait"), 137}, {TEXT("rt_sigqueueinfo"), 138}, {TEXT("rt_sigreturn"), 139}, {TEXT("setpriority"), 140}, {TEXT("getpriority"), 141}, {TEXT("reboot"), 142}, {TEXT("setregid"), 143}, {TEXT("setgid"), 144}, {TEXT("setreuid"), 145}, {TEXT("setuid"), 146}, {TEXT("setresuid"), 147}, {TEXT("getresuid"), 148}, {TEXT("setresgid"), 149}, {TEXT("getresgid"), 150}, {TEXT("setfsuid"), 151}, {TEXT("setfsgid"), 152}, {TEXT("times"), 153}, {TEXT("setpgid"), 154}, {TEXT("getpgid"), 155}, {TEXT("getsid"), 156}, {TEXT("setsid"), 157}, {TEXT("getgroups"), 158}, {TEXT("setgroups"), 159}, {TEXT("uname"), 160}, {TEXT("sethostname"), 161}, {TEXT("setdomainname"), 162}, {TEXT("getrlimit"), 163}, {TEXT("setrlimit"), 164}, {TEXT("getrusage"), 165}, {TEXT("umask"), 166}, {TEXT("prctl"), 167}, {TEXT("getcpu"), 168}, {TEXT("gettimeofday"), 169}, {TEXT("settimeofday"), 170}, {TEXT("adjtimex"), 171}, {TEXT("getpid"), 172}, {TEXT("getppid"), 173}, {TEXT("getuid"), 174}, {TEXT("geteuid"), 175}, {TEXT("getgid"), 176}, {TEXT("getegid"), 177}, {TEXT("gettid"), 178}, {TEXT("sysinfo"), 179}, {TEXT("mq_open"), 180}, {TEXT("mq_unlink"), 181}, {TEXT("mq_timedsend"), 182}, {TEXT("mq_timedreceive"), 183}, {TEXT("mq_notify"), 184}, {TEXT("mq_getsetattr"), 185}, {TEXT("msgget"), 186}, {TEXT("msgctl"), 187}, {TEXT("msgrcv"), 188}, {TEXT("msgsnd"), 189}, {TEXT("semget"), 190}, {TEXT("semctl"), 191}, {TEXT("semtimedop"), 192}, {TEXT("semop"), 193}, {TEXT("shmget"), 194}, {TEXT("shmctl"), 195}, {TEXT("shmat"), 196}, {TEXT("shmdt"), 197}, {TEXT("socket"), 198}, {TEXT("socketpair"), 199}, {TEXT("bind"), 200}, {TEXT("listen"), 201}, {TEXT("accept"), 202}, {TEXT("connect"), 203}, {TEXT("getsockname"), 204}, {TEXT("getpeername"), 205}, {TEXT("sendto"), 206}, {TEXT("recvfrom"), 207}, {TEXT("setsockopt"), 208}, {TEXT("getsockopt"), 209}, {TEXT("shutdown"), 210}, {TEXT("sendmsg"), 211}, {TEXT("recvmsg"), 212}, {TEXT("readahead"), 213}, {TEXT("brk"), 214}, {TEXT("munmap"), 215}, {TEXT("mremap"), 216}, {TEXT("add_key"), 217}, {TEXT("request_key"), 218}, {TEXT("keyctl"), 219}, {TEXT("clone"), 220}, {TEXT("execve"), 221}, {TEXT("mmap"), 222}, {TEXT("fadvise64"), 223}, {TEXT("swapon"), 224}, {TEXT("swapoff"), 225}, {TEXT("mprotect"), 226}, {TEXT("msync"), 227}, {TEXT("mlock"), 228}, {TEXT("munlock"), 229}, {TEXT("mlockall"), 230}, {TEXT("munlockall"), 231}, {TEXT("mincore"), 232}, {TEXT("madvise"), 233}, {TEXT("remap_file_pages"), 234}, {TEXT("mbind"), 235}, {TEXT("get_mempolicy"), 236}, {TEXT("set_mempolicy"), 237}, {TEXT("migrate_pages"), 238}, {TEXT("move_pages"), 239}, {TEXT("rt_tgsigqueueinfo"), 240}, {TEXT("perf_event_open"), 241}, {TEXT("accept4"), 242}, {TEXT("recvmmsg"), 243}, {TEXT("wait4"), 260}, {TEXT("prlimit64"), 261}, {TEXT("fanotify_init"), 262}, {TEXT("fanotify_mark"), 263}, {TEXT("name_to_handle_at"), 264}, {TEXT("open_by_handle_at"), 265}, {TEXT("clock_adjtime"), 266}, {TEXT("syncfs"), 267}, {TEXT("setns"), 268}, {TEXT("sendmmsg"), 269}, {TEXT("process_vm_readv"), 270}, {TEXT("process_vm_writev"), 271}, {TEXT("kcmp"), 272}, {TEXT("finit_module"), 273}, {TEXT("sched_setattr"), 274}, {TEXT("sched_getattr"), 275}, {TEXT("renameat2"), 276}, {TEXT("seccomp"), 277}, {TEXT("getrandom"), 278}, {TEXT("memfd_create"), 279}, {TEXT("bpf"), 280}, {TEXT("execveat"), 281}, {TEXT("userfaultfd"), 282}, {TEXT("membarrier"), 283}, {TEXT("mlock2"), 284}, {TEXT("copy_file_range"), 285}, {TEXT("preadv2"), 286}, {TEXT("pwritev2"), 287}, {TEXT("pkey_mprotect"), 288}, {TEXT("pkey_alloc"), 289}, {TEXT("pkey_free"), 290}, {TEXT("statx"), 291}, #else #error Unkown Architecture #endif };
667 Цикл — for (int Index = 0; Index < UE_ARRAY_COUNT(SyscallNameToNumber); Index++)
669   Если (FCString::Strcmp(SyscallNameToNumber[Index].SyscallName, *SyscallName) == 0)
671     Возвращает SyscallNameToNumber[Index].SyscallNumber
675 Возвращает -1
```

<a id="sym-1204648"></a>

## UnixPlatformLookupSyscallNumberFromName

Source/Runtime/Core/Private/Unix/UnixPlatformSyscallTable.h, строка 9 · prototype

```
int UnixPlatformLookupSyscallNumberFromName(const FString & SyscallName)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204647)

<a id="sym-1204649"></a>

## FUnixTimeInternal::TimeValToMicroSec

Source/Runtime/Core/Private/Unix/UnixPlatformTime.cpp, строка 20 · function

```
double FUnixTimeInternal::TimeValToMicroSec(timeval & tv)
```

AST · строки 20–23

```
22 Возвращает static_cast<double>(tv.tv_sec) * 1e6 + static_cast<double>(tv.tv_usec)
```

<a id="sym-1204650"></a>

## FUnixTimeInternal::TimeSpecToNanoSec

Source/Runtime/Core/Private/Unix/UnixPlatformTime.cpp, строка 25 · function

```
uint64 FUnixTimeInternal::TimeSpecToNanoSec(timespec & ts)
```

AST · строки 25–28

```
27 Возвращает static_cast<uint64>(static_cast<double>(ts.tv_sec) * 1e9 + static_cast<double>(ts.tv_nsec))
```

<a id="sym-1204651"></a>

## FUnixTimeInternal::MicroSecondsToSeconds

Source/Runtime/Core/Private/Unix/UnixPlatformTime.cpp, строка 30 · function

```
double FUnixTimeInternal::MicroSecondsToSeconds(double MicroSec)
```

AST · строки 30–33

```
32 Возвращает MicroSec / 1e6
```

<a id="sym-1204652"></a>

## FUnixTime::InitTiming

Source/Runtime/Core/Private/Unix/UnixPlatformTime.cpp, строка 86 · function

```
double FUnixTime::InitTiming()
```

AST · строки 86–97

```
88 Если (ClockSource == -1)
91   Записывает в ClockSource значение FUnixTime::CalibrateAndSelectClock()
93 Записывает в SecondsPerCycle значение 1e-6
94 Записывает в SecondsPerCycle64 значение 1e-7
96 Возвращает FPlatformTime::Seconds()
```

<a id="sym-1204653"></a>

## FUnixTime::GetCPUTime

Source/Runtime/Core/Private/Unix/UnixPlatformTime.cpp, строка 99 · function

```
FCPUTime FUnixTime::GetCPUTime()
```

AST · строки 99–120

```
102 Объявляет — constexpr double MinDelayBetweenChecksNanoSec = 250 * 1e6;
104 Объявляет — struct timespec ts;
105 Если (0 == clock_gettime(GetClockSource(), &ts))
107   Объявляет — const double CurrentTimeNanoSec = static_cast<double>(FUnixTimeInternal::TimeSpecToNanoSec(ts));
110   Объявляет — double TimeSinceLastUpdateNanoSec = CurrentTimeNanoSec - FUnixTimeInternal::PreviousUpdateTimeNanoSec;
111   Если (TimeSinceLastUpdateNanoSec >= MinDelayBetweenChecksNanoSec)
113     Объявляет — const float DeltaTimeInMs = MinDelayBetweenChecksNanoSec / 1e6;
114     Вызывает UpdateCPUTime(DeltaTimeInMs)
115     Записывает в FUnixTimeInternal::PreviousUpdateTimeNanoSec значение CurrentTimeNanoSec
119 Возвращает FCPUTime(FUnixTimeInternal::CurrentCpuUtilizationNormalized, FUnixTimeInternal::CurrentCpuUtilization)
```

<a id="sym-1204654"></a>

## FUnixTime::GetThreadCPUTime

Source/Runtime/Core/Private/Unix/UnixPlatformTime.cpp, строка 122 · function

```
FCPUTime FUnixTime::GetThreadCPUTime()
```

Возвращает результат FCPUTime с аргументами FUnixTimeInternal::CurrentThreadCPUStats.ThreadCPUUtilizationNormalized, FUnixTimeInternal::CurrentThreadCPUStats.ThreadCPUUtilization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–126

```
124 Возвращает FCPUTime(FUnixTimeInternal::CurrentThreadCPUStats.ThreadCPUUtilizationNormalized, FUnixTimeInternal::CurrentThreadCPUStats.ThreadCPUUtilization)
```

<a id="sym-1204655"></a>

## FUnixTime::UpdateCPUTime

Source/Runtime/Core/Private/Unix/UnixPlatformTime.cpp, строка 128 · function

```
bool FUnixTime::UpdateCPUTime(float InDeltaTimeInMs)
```

AST · строки 128–176

```
130 Объявляет — rusage Usage;
132 Объявляет — double DeltaTimeInMs = InDeltaTimeInMs;
134 Если (getrusage(RUSAGE_SELF, &Usage) == 0)
137   Если (DeltaTimeInMs <= 0.0)
139     Объявляет — timespec ts;
141     Если (clock_gettime(ClockSource, &ts) == 0)
143       Объявляет — const double CurrentTimeNanoSec = static_cast<double>(FUnixTimeInternal::TimeSpecToNanoSec(ts));
145       Записывает в DeltaTimeInMs значение (CurrentTimeNanoSec - FUnixTimeInternal::PreviousUpdateTimeNanoSec) / 1e6
146       Записывает в FUnixTimeInternal::PreviousUpdateTimeNanoSec значение CurrentTimeNanoSec
150   Объявляет — const double DeltaTimeInMicroSec = DeltaTimeInMs * 1e3;
151   Объявляет — const double CurrentSystemAndUserProcessTimeMicroSec = FUnixTimeInternal::TimeValToMicroSec(Usage.ru_utime) + FUnixTimeInternal::TimeValToMicroSec(Usage.ru_stime);
152   Объявляет — const double CpuTimeDuringPeriodMicroSec = CurrentSystemAndUserProcessTimeMicroSec - FUnixTimeInternal::PreviousSystemAndUserProcessTimeMicroSec;
154   Объявляет — double CurrentCpuUtilizationHighPrec = (CpuTimeDuringPeriodMicroSec / DeltaTimeInMicroSec) * 100.0;
157   Записывает в FUnixTimeInternal::CurrentCpuUtilizationNormalized значение static_cast<float>(CurrentCpuUtilizationHighPrec / static_cast<double>(FPlatformMisc::NumberOfCoresIncludingHyperthreads()))
158   Записывает в FUnixTimeInternal::CurrentCpuUtilization значение static_cast<float>(CurrentCpuUtilizationHighPrec)
161   Записывает в FUnixTimeInternal::PreviousSystemAndUserProcessTimeMicroSec значение CurrentSystemAndUserProcessTimeMicroSec
163   Записывает в LastIntervalCPUTimeInSeconds значение FUnixTimeInternal::MicroSecondsToSeconds(CpuTimeDuringPeriodMicroSec)
167   Записывает в FUnixTimeInternal::SoftPageFaultCount значение Usage.ru_minflt
168   Записывает в FUnixTimeInternal::HardPageFaultCount значение Usage.ru_majflt
169   Записывает в FUnixTimeInternal::BlockingInputCount значение Usage.ru_inblock
170   Записывает в FUnixTimeInternal::BlockingOutputCount значение Usage.ru_oublock
171   Записывает в FUnixTimeInternal::VoluntaryContextSwitchCount значение Usage.ru_nvcsw
172   Записывает в FUnixTimeInternal::InvoluntaryContextSwitchCount значение Usage.ru_nivcsw
175 Возвращает true
```

<a id="sym-1204656"></a>

## FUnixTime::UpdateThreadCPUTime

Source/Runtime/Core/Private/Unix/UnixPlatformTime.cpp, строка 178 · function

```
bool FUnixTime::UpdateThreadCPUTime(float)
```

AST · строки 178–217

```
180 Объявляет — bool bReturnVal = false;
182 Ветка препроцессора — #ifdef PLATFORM_HAS_BSD_THREAD_CPUTIME
183   Объявляет — timespec SystemTime;
184   Объявляет — timespec ThreadTime;
186   Если (clock_gettime(ClockSource, &SystemTime) == 0 && clock_gettime(CLOCK_THREAD_CPUTIME_ID, &ThreadTime) == 0)
188     Операция — struct FThreadCPUTime { uint64 LastThreadCPUTimeUpdateNS = 0; uint64 LastThreadTimeNS = 0; }
194     Объявляет — thread_local FThreadCPUTime ThreadTimeInfo = {};
196     Объявляет — const uint64 SystemTimeNS = FUnixTimeInternal::TimeSpecToNanoSec(SystemTime);
197     Объявляет — const uint64 ThreadTimeNS = FUnixTimeInternal::TimeSpecToNanoSec(ThreadTime);
198     Объявляет — const uint64 DeltaTimeNS = SystemTimeNS - ThreadTimeInfo.LastThreadCPUTimeUpdateNS;
200     Записывает в ThreadTimeInfo.LastThreadCPUTimeUpdateNS значение SystemTimeNS
202     Объявляет — const uint64 ElapsedThreadCPUTimeNS = ThreadTimeNS - ThreadTimeInfo.LastThreadTimeNS;
203     Объявляет — const double ThreadCPUUtilizationHighPrec = (static_cast<double>(ElapsedThreadCPUTimeNS) / static_cast<double>(DeltaTimeNS)) * 100.0;
205     Записывает в FUnixTimeInternal::CurrentThreadCPUStats.ThreadCPUUtilization значение static_cast<float>(ThreadCPUUtilizationHighPrec)
206     Записывает в FUnixTimeInternal::CurrentThreadCPUStats.ThreadCPUUtilizationNormalized значение static_cast<float>(ThreadCPUUtilizationHighPrec / FPlatformMisc::NumberOfCoresIncludingHyperthreads())
209     Записывает в ThreadTimeInfo.LastThreadTimeNS значение ThreadTimeNS
210     Записывает в FUnixTimeInternal::CurrentThreadCPUStats.LastIntervalThreadTimeNS значение ElapsedThreadCPUTimeNS
212     Записывает в bReturnVal значение true
216 Возвращает bReturnVal
```

<a id="sym-1204657"></a>

## FUnixTime::AutoUpdateGameThreadCPUTime

Source/Runtime/Core/Private/Unix/UnixPlatformTime.cpp, строка 219 · function

```
void FUnixTime::AutoUpdateGameThreadCPUTime(double UpdateInterval)
```

AST · строки 219–229

```
221 Объявляет — static bool bEnabledGameThreadTiming = false;
223 Если (!bEnabledGameThreadTiming)
225   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateStatic(&FPlatformTime::UpdateThreadCPUTime), (float)UpdateInterval)
227   Записывает в bEnabledGameThreadTiming значение true
```

<a id="sym-1204658"></a>

## FUnixTime::GetLastIntervalThreadCPUTimeInSeconds

Source/Runtime/Core/Private/Unix/UnixPlatformTime.cpp, строка 231 · function

```
double FUnixTime::GetLastIntervalThreadCPUTimeInSeconds()
```

AST · строки 231–234

```
233 Возвращает static_cast<double>(FUnixTimeInternal::CurrentThreadCPUStats.LastIntervalThreadTimeNS) / 1e9
```

<a id="sym-1204659"></a>

## BenchmarkClock

Source/Runtime/Core/Private/Unix/UnixPlatformTime.cpp, строка 239 · function

```
uint64 BenchmarkClock(const clockid_t Id,const char * Name)
```

AST с фрагментами · строки 239–315

```
241 Объявляет — using namespace FUnixTimeInternal;
243 Объявляет — char Buffer[256] = "";
245 Объявляет — struct timespec ts;
246 Если (clock_gettime(Id, &ts) == -1)
248   Вызывает FCStringAnsi::Snprintf(Buffer, sizeof(Buffer), "Clock_id %d (%s) is not supported on this system, clock_gettime() fails.\n", Id, Name)
249   Вызывает FCStringAnsi::StrncatTruncateDest(CalibrationLog, sizeof(CalibrationLog), Buffer)
250   Возвращает 0
254 Объявляет — struct timespec Resolution;
255 Если (clock_getres(Id, &Resolution) == -1)
257   Записывает в Resolution значение {-1, -1}
261 Объявляет — uint64 StartTimeNS = TimeSpecToNanoSec(ts);
262 Объявляет — uint64 EndTimeNS = StartTimeNS;
264 Объявляет — uint64 NumCalls = 1;
265 Объявляет — uint64 NumZeroDeltas = 0;
266 Объявляет — const uint64 kHardLimitOnZeroDeltas = (1 << 26);
267 Тело цикла — do
269   Вызывает clock_gettime(Id, &ts)
271   Объявляет — uint64 NewEndTimeNS = TimeSpecToNanoSec(ts);
272   Операция — ++NumCalls
274   Если (NewEndTimeNS < EndTimeNS)
276     Вызывает FCStringAnsi::Snprintf(Buffer, sizeof(Buffer), "Clock_id %d (%s) is not monotonic.\n", Id, Name)
277     Вызывает FCStringAnsi::StrncatTruncateDest(CalibrationLog, sizeof(CalibrationLog), Buffer)
278     Возвращает NumCalls
281   Если (NewEndTimeNS == EndTimeNS)
283     Операция — ++NumZeroDeltas
286     Если (NumZeroDeltas > kHardLimitOnZeroDeltas)
288       Вызывает FCStringAnsi::Snprintf(Buffer, sizeof(Buffer), "Clock_id %d (%s) has many (%llu) zero deltas.\n", Id, Name, NumZeroDeltas)
289       Вызывает FCStringAnsi::StrncatTruncateDest(CalibrationLog, sizeof(CalibrationLog), Buffer)
290       Возвращает NumCalls
294   Записывает в EndTimeNS значение NewEndTimeNS
267 Условие продолжения — (EndTimeNS - StartTimeNS < kBenchmarkPeriodNanoSec)
298 Объявляет — const double BenchmarksPerSecond = 1e9 / static_cast<double>(EndTimeNS - StartTimeNS);
299 Объявляет — uint64 RealNumCallsPerSecond = static_cast<uint64>(BenchmarksPerSecond * static_cast<double>(NumCalls));
301 Объявляет — char ZeroDeltasBuf[128] = "";
302 Если (NumZeroDeltas)
304   Вызывает FCStringAnsi::Snprintf(ZeroDeltasBuf, sizeof(ZeroDeltasBuf), "with %f%% zero deltas", 100.0 * static_cast<double>(NumZeroDeltas) / static_cast<double>(NumCalls))
307 Вызывает FCStringAnsi::Snprintf(Buffer, sizeof(Buffer), (" - %s (id=%d), resolution %" PRId64 ".%.09" PRId32 "s, can sustain %" PRIu64 " (%" PRIu64 "K, % " PRIu64 "M) calls per second %s.\n"), Name, static_cast<int>(Id), static_cast<int64>(Resolution.tv_sec), static_cast<int32>(Resolution.tv_nsec), RealNumCallsPerSecond, (RealNumCallsPerSecond + 500) / 1'000, (RealNumCallsPerSecond + 500'000) / 1'000'000, NumZeroDeltas ? ZeroDeltasBuf : "without zero deltas")
312 Вызывает FCStringAnsi::StrncatTruncateDest(CalibrationLog, sizeof(CalibrationLog), Buffer)
314 Возвращает RealNumCallsPerSecond
```

<a id="sym-1204660"></a>

## FUnixTime::CalibrateAndSelectClock

Source/Runtime/Core/Private/Unix/UnixPlatformTime.cpp, строка 317 · function

```
clockid_t FUnixTime::CalibrateAndSelectClock()
```

AST · строки 317–388

```
319 Объявляет — using namespace FUnixTimeInternal;
322 Если (IS_PROGRAM)
324   Объявляет — struct timespec ts;
325   Если (clock_gettime(CLOCK_MONOTONIC, &ts) == -1)
327     Вызывает FCStringAnsi::Snprintf(CalibrationLog, sizeof(CalibrationLog), "Skipped benchmarking clocks because the engine is running in a standalone program mode: CLOCK_MONOTONIC is unavailable, CLOCK_REALTIME will be used.\n")
329     Возвращает CLOCK_REALTIME
332   Вызывает FCStringAnsi::Snprintf(CalibrationLog, sizeof(CalibrationLog), "Skipped benchmarking clocks because the engine is running in a standalone program mode - CLOCK_MONOTONIC will be used.\n")
334   Возвращает CLOCK_MONOTONIC
337 Объявляет — char Buffer[256];
340 Вызывает FCStringAnsi::Snprintf(CalibrationLog, sizeof(CalibrationLog), "Benchmarking clocks:\n")
342 Объявляет — struct FClockDesc { clockid_t Id = -1; const char* Name = ""; // Higher values are more preferred. int Preference = 0; uint64 CallsPerSecond = 0; } Clocks[] = { { CLOCK_MONOTONIC, "CLOCK_MONOTONIC", 100 }, // Highest preference { CLOCK_MONOTONIC_COARSE, "CLOCK_MONOTONIC_COARSE", 20 }, { CLOCK_MONOTONIC_RAW, "CLOCK_MONOTONIC_RAW", 10 }, { CLOCK_REALTIME, "CLOCK_REALTIME", 1 }, // Last resort. };
358 Перебор — for (FClockDesc& Clock : Clocks)
360   Записывает в Clock.CallsPerSecond значение BenchmarkClock(Clock.Id, Clock.Name)
361   Если (Clock.CallsPerSecond == 0)
363     Записывает в Clock.Preference значение 0
368 Объявляет — int ChosenClockIdx = 0;
369 Цикл — for (int Idx = 0; Idx < UE_ARRAY_COUNT(Clocks); ++Idx)
371   Если (Clocks[Idx].Preference > Clocks[ChosenClockIdx].Preference)
373     Записывает в ChosenClockIdx значение Idx
377 Вызывает FCStringAnsi::Snprintf(Buffer, sizeof(Buffer), "Selected %s (%d) as the best available clock.\n", Clocks[ChosenClockIdx].Name, Clocks[ChosenClockIdx].Id)
378 Вызывает FCStringAnsi::StrncatTruncateDest(CalibrationLog, sizeof(CalibrationLog), Buffer)
381 Если (Clocks[ChosenClockIdx].CallsPerSecond < 1'000'000)
383   Вызывает FCStringAnsi::Snprintf(Buffer, sizeof(Buffer), "The clock source (%s) is too slow on this machine, performance may be affected.\n", Clocks[ChosenClockIdx].Name)
384   Вызывает FCStringAnsi::StrncatTruncateDest(CalibrationLog, sizeof(CalibrationLog), Buffer)
387 Возвращает Clocks[ChosenClockIdx].Id
```

<a id="sym-1204661"></a>

## FUnixTime::PrintCalibrationLog

Source/Runtime/Core/Private/Unix/UnixPlatformTime.cpp, строка 390 · function

```
void FUnixTime::PrintCalibrationLog()
```

AST · строки 390–402

```
393 Объявляет — FString Buffer(ANSI_TO_TCHAR(FUnixTimeInternal::CalibrationLog));
395 Объявляет — TArray<FString> Lines;
396 Вызывает Buffer.ParseIntoArrayLines(Lines)
398 Перебор — for(const FString& Line : Lines)
400   Вызывает UE_LOGF(LogCore, Log, "%ls", *Line)
```

<a id="sym-1204662"></a>

## FUnixPlatformMisc::GetPageFaultStats

Source/Runtime/Core/Private/Unix/UnixPlatformTime.cpp, строка 404 · function

```
bool FUnixPlatformMisc::GetPageFaultStats(FPageFaultStats & OutStats,EPageFaultFlags Flags)
```

AST · строки 404–412

```
407 Записывает в OutStats.SoftPageFaults значение FUnixTimeInternal::SoftPageFaultCount
408 Записывает в OutStats.HardPageFaults значение FUnixTimeInternal::HardPageFaultCount
409 Записывает в OutStats.TotalPageFaults значение FUnixTimeInternal::SoftPageFaultCount + FUnixTimeInternal::HardPageFaultCount
411 Возвращает true
```

<a id="sym-1204663"></a>

## FUnixPlatformMisc::GetBlockingIOStats

Source/Runtime/Core/Private/Unix/UnixPlatformTime.cpp, строка 414 · function

```
bool FUnixPlatformMisc::GetBlockingIOStats(FProcessIOStats & OutStats,EInputOutputFlags Flags)
```

AST · строки 414–427

```
416 Объявляет — bool bSuccess = false;
418 Если (EnumHasAnyFlags(Flags, EInputOutputFlags::BlockingInput | EInputOutputFlags::BlockingOutput))
420   Записывает в OutStats.BlockingInput значение FUnixTimeInternal::BlockingInputCount
421   Записывает в OutStats.BlockingOutput значение FUnixTimeInternal::BlockingOutputCount
423   Записывает в bSuccess значение true
426 Возвращает bSuccess
```

<a id="sym-1204664"></a>

## FUnixPlatformMisc::GetContextSwitchStats

Source/Runtime/Core/Private/Unix/UnixPlatformTime.cpp, строка 429 · function

```
bool FUnixPlatformMisc::GetContextSwitchStats(FContextSwitchStats & OutStats,EContextSwitchFlags Flags)
```

AST · строки 429–437

```
432 Записывает в OutStats.VoluntaryContextSwitches значение FUnixTimeInternal::VoluntaryContextSwitchCount
433 Записывает в OutStats.InvoluntaryContextSwitches значение FUnixTimeInternal::InvoluntaryContextSwitchCount
434 Записывает в OutStats.TotalContextSwitches значение FUnixTimeInternal::VoluntaryContextSwitchCount + FUnixTimeInternal::InvoluntaryContextSwitchCount
436 Возвращает true
```

<a id="sym-1204665"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Unix/UnixSignalHeartBeat.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogUnixHeartBeat,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1204666"></a>

## FUnixSignalGameHitchHeartBeat::Get

Source/Runtime/Core/Private/Unix/UnixSignalHeartBeat.cpp, строка 19 · function

```
FUnixSignalGameHitchHeartBeat & FUnixSignalGameHitchHeartBeat::Get()
```

Границы Ctags · строки 19–45

```
21 Операция — struct FInitHelper { FUnixSignalGameHitchHeartBeat* Instance; FInitHelper() { check(!Singleton); Instance = new FUnixSignalGameHitchHeartBeat; Singleton = Instance; } ~FInitHelper() { Singleton = nullptr; delete Instance; Instance = nullptr; } }
43 Объявляет — static FInitHelper Helper;
44 Возвращает *Helper.Instance
```

<a id="sym-1204667"></a>

## FUnixSignalGameHitchHeartBeat::Get::FInitHelper::FInitHelper

Source/Runtime/Core/Private/Unix/UnixSignalHeartBeat.cpp, строка 25 · function

```
FUnixSignalGameHitchHeartBeat::Get::FInitHelper::FInitHelper()
```

AST · строки 25–30

```
27 Вызывает check(!Singleton)
28 Записывает в Instance значение new FUnixSignalGameHitchHeartBeat
29 Записывает в Singleton значение Instance
```

<a id="sym-1204668"></a>

## FUnixSignalGameHitchHeartBeat::Get::FInitHelper::~FInitHelper

Source/Runtime/Core/Private/Unix/UnixSignalHeartBeat.cpp, строка 32 · function

```
FUnixSignalGameHitchHeartBeat::Get::FInitHelper::~FInitHelper()
```

AST · строки 32–38

```
34 Записывает в Singleton значение nullptr
36 Операция — delete Instance
37 Записывает в Instance значение nullptr
```

<a id="sym-1204669"></a>

## FUnixSignalGameHitchHeartBeat::GetNoInit

Source/Runtime/Core/Private/Unix/UnixSignalHeartBeat.cpp, строка 47 · function

```
FUnixSignalGameHitchHeartBeat * FUnixSignalGameHitchHeartBeat::GetNoInit()
```

AST · строки 47–50

```
49 Возвращает Singleton
```

<a id="sym-1204670"></a>

## __anon2abb71300111::SignalHitchHandler

Source/Runtime/Core/Private/Unix/UnixSignalHeartBeat.cpp, строка 57 · function

```
void __anon2abb71300111::SignalHitchHandler(int Signal,siginfo_t * info,void * context)
```

AST · строки 57–63

```
59 Ветка препроцессора — #if USE_HITCH_DETECTION
60   Вызывает UE_LOGF(LogUnixHeartBeat, Verbose, "SignalHitchHandler")
61   Записывает в GHitchDetected значение true
```

<a id="sym-1204671"></a>

## __anon2abb71300111::TimerGetTime

Source/Runtime/Core/Private/Unix/UnixSignalHeartBeat.cpp, строка 65 · function

```
timespec __anon2abb71300111::TimerGetTime(timer_t TimerId)
```

AST · строки 65–77

```
67 Объявляет — struct itimerspec HeartBeatTime;
68 Вызывает FMemory::Memzero(HeartBeatTime)
70 Если (timer_gettime(TimerId, &HeartBeatTime) == -1)
72   Объявляет — int Errno = errno;
73   Вызывает UE_LOGF(LogUnixHeartBeat, Warning, "Failed to timer_gettime() errno=%d (%ls)", Errno, UTF8_TO_TCHAR(strerror(Errno)))
76 Возвращает HeartBeatTime.it_value
```

<a id="sym-1204672"></a>

## FUnixSignalGameHitchHeartBeat::FUnixSignalGameHitchHeartBeat

Source/Runtime/Core/Private/Unix/UnixSignalHeartBeat.cpp, строка 80 · function

```
FUnixSignalGameHitchHeartBeat::FUnixSignalGameHitchHeartBeat()
```

Передаёт управление Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает Init()
```

<a id="sym-1204673"></a>

## FUnixSignalGameHitchHeartBeat::~FUnixSignalGameHitchHeartBeat

Source/Runtime/Core/Private/Unix/UnixSignalHeartBeat.cpp, строка 85 · function

```
FUnixSignalGameHitchHeartBeat::~FUnixSignalGameHitchHeartBeat()
```

AST · строки 85–93

```
87 Если (bTimerCreated)
89   Вызывает timer_delete(TimerId)
90   Записывает в bTimerCreated значение false
91   Записывает в TimerId значение 0
```

<a id="sym-1204674"></a>

## FUnixSignalGameHitchHeartBeat::Init

Source/Runtime/Core/Private/Unix/UnixSignalHeartBeat.cpp, строка 95 · function

```
void FUnixSignalGameHitchHeartBeat::Init()
```

AST · строки 95–135

```
97 Ветка препроцессора — #if USE_HITCH_DETECTION
99   Объявляет — struct sigaction SigAction;
100   Вызывает FMemory::Memzero(SigAction)
101   Записывает в SigAction.sa_flags значение SA_SIGINFO
102   Записывает в SigAction.sa_sigaction значение SignalHitchHandler
104   Объявляет — const bool bActionCreated = sigaction(HEART_BEAT_SIGNAL, &SigAction, nullptr) == 0;
105   Если (!bActionCreated)
107     Объявляет — const int Errno = errno;
108     Вызывает UE_LOGF(LogUnixHeartBeat, Warning, "Failed to sigaction() errno=%d (%ls)", Errno, UTF8_TO_TCHAR(strerror(Errno)))
111   Объявляет — struct sigevent SignalEvent;
112   Вызывает FMemory::Memzero(SignalEvent)
113   Записывает в SignalEvent.sigev_notify значение SIGEV_SIGNAL
114   Записывает в SignalEvent.sigev_signo значение HEART_BEAT_SIGNAL
116   Записывает в bTimerCreated значение timer_create(CLOCK_REALTIME, &SignalEvent, &TimerId) == 0
117   Если (!bTimerCreated)
119     Объявляет — const int Errno = errno;
120     Вызывает UE_LOGF(LogUnixHeartBeat, Warning, "Failed to timer_create() errno=%d (%ls)", Errno, UTF8_TO_TCHAR(strerror(Errno)))
123   Объявляет — float CmdLine_HitchDurationS = 0.0;
124   Записывает в bHasCmdLine значение FParse::Value(FCommandLine::Get(), TEXT("hitchdetection="), CmdLine_HitchDurationS)
126   Если (bHasCmdLine)
128     Записывает в HitchThresholdS значение CmdLine_HitchDurationS
131   Записывает в SuspendCount значение 0
133   Вызывает InitSettings()
```

<a id="sym-1204675"></a>

## FUnixSignalGameHitchHeartBeat::InitSettings

Source/Runtime/Core/Private/Unix/UnixSignalHeartBeat.cpp, строка 137 · function

```
void FUnixSignalGameHitchHeartBeat::InitSettings()
```

AST · строки 137–176

```
139 Объявляет — static bool bFirst = true;
142 Если (!bHasCmdLine)
144   Объявляет — float Config_HitchDurationS = 0.0;
145   Объявляет — bool bReadFromConfig = GConfig->GetFloat(TEXT("Core.System"), TEXT("GameThreadHeartBeatHitchDuration"), Config_HitchDurationS, GEngineIni);
147   Если (bReadFromConfig)
149     Записывает в HitchThresholdS значение Config_HitchDurationS
153 Если (bFirst)
155   Записывает в bFirst значение false
157   Записывает в bStartSuspended значение false
158   Вызывает GConfig->GetBool(TEXT("Core.System"), TEXT("GameThreadHeartBeatStartSuspended"), bStartSuspended, GEngineIni)
160   Если (FParse::Param(FCommandLine::Get(), TEXT("hitchdetectionstartsuspended")))
162     Записывает в bStartSuspended значение true
164   Иначе
164     Если (FParse::Param(FCommandLine::Get(), TEXT("hitchdetectionstartrunning")))
166       Записывает в bStartSuspended значение false
169   Если (bStartSuspended)
171     Записывает в SuspendCount значение 1
175 Вызывает UE_LOGF(LogUnixHeartBeat, Verbose, "HitchThresholdS:%f", HitchThresholdS)
```

<a id="sym-1204676"></a>

## FUnixSignalGameHitchHeartBeat::FrameStart

Source/Runtime/Core/Private/Unix/UnixSignalHeartBeat.cpp, строка 178 · function

```
void FUnixSignalGameHitchHeartBeat::FrameStart(bool bSkipThisFrame)
```

AST · строки 178–222

```
180 Ветка препроцессора — #if USE_HITCH_DETECTION
181   Вызывает check(IsInGameThread())
183   Вызывает UE_LOGF(LogUnixHeartBeat, VeryVerbose, "bDisabled:%ls SuspendCount:%d bTimerCreated:%ls TimerId:%d timer:%d", bDisabled ? TEXT("true") : TEXT("false"), SuspendCount, bTimerCreated ? TEXT("true") : TEXT("false"), TimerId, bTimerCreated ? TimerGetTime(TimerId).tv_nsec : 0)
190   Если (!bDisabled && SuspendCount == 0 && bTimerCreated)
192     Вызывает UE_LOGF(LogUnixHeartBeat, VeryVerbose, "HitchThresholdS:%f MinimalHitchThreashold:%f", HitchThresholdS, MinimalHitchThreashold)
195     Если (HitchThresholdS > MinimalHitchThreashold)
197       Объявляет — struct itimerspec HeartBeatTime;
198       Вызывает FMemory::Memzero(HeartBeatTime)
200       Объявляет — long FullSeconds = static_cast<long>(HitchThresholdS);
201       Объявляет — long RemainderInNanoSeconds = static_cast<long>(FMath::Fmod(HitchThresholdS, 1.0) * 1000000000.0);
202       Записывает в HeartBeatTime.it_value.tv_sec значение FullSeconds
203       Записывает в HeartBeatTime.it_value.tv_nsec значение RemainderInNanoSeconds
205       Если (GHitchDetected)
207         Вызывает UE_LOGF(LogCore, Error, "Hitch detected on previous gamethread frame (%8.2fms since last frame)", float(FPlatformTime::Seconds() - StartTime) * 1000.0f)
210       Записывает в StartTime значение FPlatformTime::Seconds()
212       Если (timer_settime(TimerId, 0, &HeartBeatTime, nullptr) == -1)
214         Объявляет — int Errno = errno;
215         Вызывает UE_LOGF(LogUnixHeartBeat, Warning, "Failed to timer_settime() errno=%d (%ls)", Errno, UTF8_TO_TCHAR(strerror(Errno)))
220   Записывает в GHitchDetected значение false
```

<a id="sym-1204677"></a>

## FUnixSignalGameHitchHeartBeat::GetFrameStartTime

Source/Runtime/Core/Private/Unix/UnixSignalHeartBeat.cpp, строка 225 · function

```
double FUnixSignalGameHitchHeartBeat::GetFrameStartTime()
```

AST · строки 225–228

```
227 Возвращает StartTime
```

<a id="sym-1204678"></a>

## FUnixSignalGameHitchHeartBeat::GetCurrentTime

Source/Runtime/Core/Private/Unix/UnixSignalHeartBeat.cpp, строка 230 · function

```
double FUnixSignalGameHitchHeartBeat::GetCurrentTime()
```

Возвращает результат FPlatformTime::Seconds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–233

```
232 Возвращает FPlatformTime::Seconds()
```

<a id="sym-1204679"></a>

## FUnixSignalGameHitchHeartBeat::SuspendHeartBeat

Source/Runtime/Core/Private/Unix/UnixSignalHeartBeat.cpp, строка 235 · function

```
void FUnixSignalGameHitchHeartBeat::SuspendHeartBeat()
```

AST с фрагментами · строки 235–266

```
237 Ветка препроцессора — #if USE_HITCH_DETECTION
238   Если (!IsInGameThread())
240     Завершает вызов без значения
243   Операция — SuspendCount++
244   Вызывает UE_LOGF(LogUnixHeartBeat, Verbose, "SuspendCount:%d", SuspendCount)
246   Если (bTimerCreated)
248     Операция — UE_AUTORTFM_OPEN { struct itimerspec DisarmTime; FMemory::Memzero(DisarmTime)
253     Если (timer_settime(TimerId, 0, &DisarmTime, nullptr) == -1)
255       Объявляет — int Errno = errno;
256       Вызывает UE_LOGF(LogUnixHeartBeat, Warning, "Failed to timer_settime() errno=%d (%ls)", Errno, UTF8_TO_TCHAR(strerror(Errno)))
258   Операция — ;
260   Вложенное определение — UE_AUTORTFM_ONABORT(this)
263   Операция — ;
264   Фрагмент с неоднозначным синтаксисом — }
```

<a id="sym-1204680"></a>

## FUnixSignalGameHitchHeartBeat::ResumeHeartBeat

Source/Runtime/Core/Private/Unix/UnixSignalHeartBeat.cpp, строка 268 · function

```
void FUnixSignalGameHitchHeartBeat::ResumeHeartBeat()
```

AST · строки 268–287

```
270 Ветка препроцессора — #if USE_HITCH_DETECTION
271   Если (!IsInGameThread())
273     Завершает вызов без значения
276   Вложенное определение — UE_AUTORTFM_ONCOMMIT(this)
285   Операция — ;
```

<a id="sym-1204681"></a>

## FUnixSignalGameHitchHeartBeat::IsStartedSuspended

Source/Runtime/Core/Private/Unix/UnixSignalHeartBeat.cpp, строка 289 · function

```
bool FUnixSignalGameHitchHeartBeat::IsStartedSuspended()
```

AST · строки 289–292

```
291 Возвращает bStartSuspended
```

<a id="sym-1204682"></a>

## FUnixSignalGameHitchHeartBeat::Restart

Source/Runtime/Core/Private/Unix/UnixSignalHeartBeat.cpp, строка 294 · function

```
void FUnixSignalGameHitchHeartBeat::Restart()
```

AST · строки 294–308

```
296 Вызывает UE_LOGF(LogUnixHeartBeat, Verbose, "Restart")
297 Записывает в bDisabled значение false
300 Если (bTimerCreated)
302   Вызывает timer_delete(TimerId)
303   Записывает в bTimerCreated значение false
304   Записывает в TimerId значение 0
307 Вызывает Init()
```

<a id="sym-1204683"></a>

## FUnixSignalGameHitchHeartBeat::Stop

Source/Runtime/Core/Private/Unix/UnixSignalHeartBeat.cpp, строка 310 · function

```
void FUnixSignalGameHitchHeartBeat::Stop()
```

AST · строки 310–315

```
312 Вызывает UE_LOGF(LogUnixHeartBeat, Verbose, "Stop")
313 Вызывает SuspendHeartBeat()
314 Записывает в bDisabled значение true
```

<a id="sym-1204684"></a>

## FUnixSignalGameHitchHeartBeat::PostFork

Source/Runtime/Core/Private/Unix/UnixSignalHeartBeat.cpp, строка 317 · function

```
void FUnixSignalGameHitchHeartBeat::PostFork()
```

AST · строки 317–323

```
319 Вызывает UE_LOGF(LogUnixHeartBeat, Verbose, "PostFork")
321 Записывает в bTimerCreated значение false
322 Записывает в TimerId значение 0
```

<a id="sym-1204685"></a>

## __anoneb105fd20111::IsContinuationByte

Source/Runtime/Core/Private/Utf8/Utf8Iterator.cpp, строка 14 · function

```
UE_REWRITE bool __anoneb105fd20111::IsContinuationByte(uint32 Octet)
```

AST · строки 14–17

```
16 Возвращает (Octet & 0xC0u) == 0x80u
```

<a id="sym-1204686"></a>

## __anoneb105fd20111::IsSurrogate

Source/Runtime/Core/Private/Utf8/Utf8Iterator.cpp, строка 20 · function

```
UE_REWRITE bool __anoneb105fd20111::IsSurrogate(uint32 Codepoint)
```

AST · строки 20–23

```
22 Возвращает (Codepoint & 0xFFFFF800u) == 0xD800u
```

<a id="sym-1204687"></a>

## FUtf8Iterator::FUtf8Iterator

Source/Runtime/Core/Private/Utf8/Utf8Iterator.cpp, строка 30 · function

```
FUtf8Iterator::FUtf8Iterator(FUtf8StringView InView)
```

AST · строки 30–43

```
31 Инициализирует — : Pos(InView.GetData()) , ViewEnd(InView.GetData() + InView.Len()) , CachedCodepoint(ReplacementCharacter)
35 Если (Pos != ViewEnd)
37   Вызывает DecodeNext()
39 Иначе
41   Записывает в ViewEnd значение nullptr
```

<a id="sym-1204688"></a>

## FUtf8Iterator::operator ++

Source/Runtime/Core/Private/Utf8/Utf8Iterator.cpp, строка 45 · function

```
void FUtf8Iterator::operator ++()
```

AST · строки 45–56

```
47 Вызывает checkfSlow(*this, TEXT("Iterator has already reached the end"))
48 Если (Pos != ViewEnd)
50   Вызывает DecodeNext()
52 Иначе
54   Записывает в ViewEnd значение nullptr
```

<a id="sym-1204689"></a>

## FUtf8Iterator::DecodeNext

Source/Runtime/Core/Private/Utf8/Utf8Iterator.cpp, строка 58 · function

```
void FUtf8Iterator::DecodeNext()
```

AST · строки 58–255

```
61 Объявляет — const uint32 Lead = (uint32)(uint8)*Pos;
66 Если (Lead < 0x80u)
68   Записывает в CachedCodepoint значение (UTF32CHAR)Lead
69   Операция — ++Pos
70   Завершает вызов без значения
78 Если (Lead < 0xC2u)
80   Записывает в CachedCodepoint значение ReplacementCharacter
81   Операция — ++Pos
82   Завершает вызов без значения
88 Если (Lead < 0xE0u)
90   Если (ViewEnd - Pos < 2)
93     Записывает в CachedCodepoint значение ReplacementCharacter
94     Записывает в Pos значение ViewEnd
95     Завершает вызов без значения
98   Объявляет — const uint32 Cont1 = (uint32)(uint8)Pos[1];
99   Если (!IsContinuationByte(Cont1))
102     Записывает в CachedCodepoint значение ReplacementCharacter
103     Обновляет Pos операцией += с 1
104     Завершает вызов без значения
107   Объявляет — const uint32 Codepoint = ((Lead & 0x1Fu) << 6u) | (Cont1 & 0x3Fu);
110   Записывает в CachedCodepoint значение (Codepoint < 0x80u) ? ReplacementCharacter : (UTF32CHAR)Codepoint
111   Обновляет Pos операцией += с 2
112   Завершает вызов без значения
118 Если (Lead < 0xF0u)
120   Если (ViewEnd - Pos < 2)
122     Записывает в CachedCodepoint значение ReplacementCharacter
123     Записывает в Pos значение ViewEnd
124     Завершает вызов без значения
127   Объявляет — const uint32 Cont1 = (uint32)(uint8)Pos[1];
128   Если (!IsContinuationByte(Cont1))
130     Записывает в CachedCodepoint значение ReplacementCharacter
131     Обновляет Pos операцией += с 1
132     Завершает вызов без значения
140   Если ((Lead == 0xE0u && Cont1 < 0xA0u) || (Lead == 0xEDu && Cont1 >= 0xA0u))
142     Записывает в CachedCodepoint значение ReplacementCharacter
143     Обновляет Pos операцией += с 1
144     Завершает вызов без значения
147   Если (ViewEnd - Pos < 3)
149     Записывает в CachedCodepoint значение ReplacementCharacter
150     Записывает в Pos значение ViewEnd
151     Завершает вызов без значения
154   Объявляет — const uint32 Cont2 = (uint32)(uint8)Pos[2];
155   Если (!IsContinuationByte(Cont2))
157     Записывает в CachedCodepoint значение ReplacementCharacter
158     Обновляет Pos операцией += с 2
159     Завершает вызов без значения
162   Объявляет — const uint32 Codepoint = ((Lead & 0x0Fu) << 12u) | ((Cont1 & 0x3Fu) << 6u) | (Cont2 & 0x3Fu);
165   Записывает в CachedCodepoint значение (Codepoint < 0x800u || IsSurrogate(Codepoint)) ? ReplacementCharacter : (UTF32CHAR)Codepoint
166   Обновляет Pos операцией += с 3
167   Завершает вызов без значения
173 Если (Lead < 0xF8u)
177   Если (Lead >= 0xF5u)
179     Записывает в CachedCodepoint значение ReplacementCharacter
180     Операция — ++Pos
181     Завершает вызов без значения
184   Если (ViewEnd - Pos < 2)
186     Записывает в CachedCodepoint значение ReplacementCharacter
187     Записывает в Pos значение ViewEnd
188     Завершает вызов без значения
191   Объявляет — const uint32 Cont1 = (uint32)(uint8)Pos[1];
192   Если (!IsContinuationByte(Cont1))
194     Записывает в CachedCodepoint значение ReplacementCharacter
195     Обновляет Pos операцией += с 1
196     Завершает вызов без значения
203   Если ((Lead == 0xF0u && Cont1 < 0x90u) || (Lead == 0xF4u && Cont1 >= 0x90u))
205     Записывает в CachedCodepoint значение ReplacementCharacter
206     Обновляет Pos операцией += с 1
207     Завершает вызов без значения
210   Если (ViewEnd - Pos < 3)
212     Записывает в CachedCodepoint значение ReplacementCharacter
213     Записывает в Pos значение ViewEnd
214     Завершает вызов без значения
217   Объявляет — const uint32 Cont2 = (uint32)(uint8)Pos[2];
218   Если (!IsContinuationByte(Cont2))
220     Записывает в CachedCodepoint значение ReplacementCharacter
221     Обновляет Pos операцией += с 2
222     Завершает вызов без значения
225   Если (ViewEnd - Pos < 4)
227     Записывает в CachedCodepoint значение ReplacementCharacter
228     Записывает в Pos значение ViewEnd
229     Завершает вызов без значения
232   Объявляет — const uint32 Cont3 = (uint32)(uint8)Pos[3];
233   Если (!IsContinuationByte(Cont3))
235     Записывает в CachedCodepoint значение ReplacementCharacter
236     Обновляет Pos операцией += с 3
237     Завершает вызов без значения
240   Объявляет — const uint32 Codepoint = ((Lead & 0x07u) << 18u) | ((Cont1 & 0x3Fu) << 12u) | ((Cont2 & 0x3Fu) << 6u) | (Cont3 & 0x3Fu);
243   Записывает в CachedCodepoint значение (Codepoint < 0x10000u || Codepoint > 0x10FFFFu) ? ReplacementCharacter : (UTF32CHAR)Codepoint
244   Обновляет Pos операцией += с 4
245   Завершает вызов без значения
253 Записывает в CachedCodepoint значение ReplacementCharacter
254 Операция — ++Pos
```

<a id="sym-1204690"></a>

## UE::Virtualization::FNullVirtualizationSystem::FNullVirtualizationSystem

Source/Runtime/Core/Private/Virtualization/VirtualizationSystem.cpp, строка 56 · function

```
UE::Virtualization::FNullVirtualizationSystem::FNullVirtualizationSystem()
```

Передаёт управление UE_LOGF с аргументами LogVirtualization, Display, "FNullVirtualizationSystem mounted, virtualization will be disabled". Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает UE_LOGF(LogVirtualization, Display, "FNullVirtualizationSystem mounted, virtualization will be disabled")
```

<a id="sym-1204691"></a>

## UE::Virtualization::FNullVirtualizationSystem::~FNullVirtualizationSystem

Source/Runtime/Core/Private/Virtualization/VirtualizationSystem.cpp, строка 61 · prototype

```
UE::Virtualization::FNullVirtualizationSystem::~FNullVirtualizationSystem()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1204692"></a>

## UE::Virtualization::FNullVirtualizationSystem::Initialize

Source/Runtime/Core/Private/Virtualization/VirtualizationSystem.cpp, строка 63 · function

```
bool UE::Virtualization::FNullVirtualizationSystem::Initialize(const FInitParams & InitParams)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 63–66

```
65 Возвращает true
```

<a id="sym-1204693"></a>

## UE::Virtualization::FNullVirtualizationSystem::IsEnabled

Source/Runtime/Core/Private/Virtualization/VirtualizationSystem.cpp, строка 68 · function

```
bool UE::Virtualization::FNullVirtualizationSystem::IsEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 68–71

```
70 Возвращает false
```

<a id="sym-1204694"></a>

## UE::Virtualization::FNullVirtualizationSystem::IsPushingEnabled

Source/Runtime/Core/Private/Virtualization/VirtualizationSystem.cpp, строка 73 · function

```
bool UE::Virtualization::FNullVirtualizationSystem::IsPushingEnabled(EStorageType StorageType) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 73–76

```
75 Возвращает false
```

<a id="sym-1204695"></a>

## UE::Virtualization::FNullVirtualizationSystem::FilterPayload

Source/Runtime/Core/Private/Virtualization/VirtualizationSystem.cpp, строка 78 · function

```
EPayloadFilterReason UE::Virtualization::FNullVirtualizationSystem::FilterPayload(const UObject * Owner) const
```

AST · строки 78–81

```
80 Возвращает EPayloadFilterReason::None
```

<a id="sym-1204696"></a>

## UE::Virtualization::FNullVirtualizationSystem::AllowSubmitIfVirtualizationFailed

Source/Runtime/Core/Private/Virtualization/VirtualizationSystem.cpp, строка 83 · function

```
bool UE::Virtualization::FNullVirtualizationSystem::AllowSubmitIfVirtualizationFailed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 83–86

```
85 Возвращает false
```

<a id="sym-1204697"></a>

## UE::Virtualization::FNullVirtualizationSystem::PushData

Source/Runtime/Core/Private/Virtualization/VirtualizationSystem.cpp, строка 88 · function

```
bool UE::Virtualization::FNullVirtualizationSystem::PushData(TArrayView<FPushRequest> Requests,EStorageType StorageType)
```

AST · строки 88–95

```
90 Ветка препроцессора — #if UE_LOG_ON_NULLSYSTEM_USE
91   Вызывает UE_LOGF(LogVirtualization, UE_NULLSYSTEM_SEVERITY, "Cannot push payloads as the virtualization system is disabled")
94 Возвращает false
```

<a id="sym-1204698"></a>

## UE::Virtualization::FNullVirtualizationSystem::PullData

Source/Runtime/Core/Private/Virtualization/VirtualizationSystem.cpp, строка 97 · function

```
bool UE::Virtualization::FNullVirtualizationSystem::PullData(TArrayView<FPullRequest> Requests)
```

AST · строки 97–107

```
99 Ветка препроцессора — #if UE_LOG_ON_NULLSYSTEM_USE
100   Перебор — for (const FPullRequest& Request : Requests)
102     Вызывает UE_LOGF(LogVirtualization, UE_NULLSYSTEM_SEVERITY, "Cannot pull payload '%ls' as the virtualization system is disabled", *LexToString(Request.GetIdentifier()))
106 Возвращает false
```

<a id="sym-1204699"></a>

## UE::Virtualization::FNullVirtualizationSystem::QueryPayloadStatuses

Source/Runtime/Core/Private/Virtualization/VirtualizationSystem.cpp, строка 109 · function

```
EQueryResult UE::Virtualization::FNullVirtualizationSystem::QueryPayloadStatuses(TArrayView<const FIoHash> Ids,EStorageType StorageType,TArray<EPayloadStatus> & OutStatuses)
```

AST · строки 109–114

```
111 Вызывает OutStatuses.Reset()
113 Возвращает EQueryResult::Failure_NotImplemented
```

<a id="sym-1204700"></a>

## UE::Virtualization::FNullVirtualizationSystem::TryVirtualizePackages

Source/Runtime/Core/Private/Virtualization/VirtualizationSystem.cpp, строка 116 · function

```
FVirtualizationResult UE::Virtualization::FNullVirtualizationSystem::TryVirtualizePackages(TConstArrayView<FString> PackagePaths,EVirtualizationOptions Options)
```

AST · строки 116–122

```
118 Объявляет — FVirtualizationResult Result;
119 Вызывает Result.AddError(FText::FromString(TEXT("Calling ::TryVirtualizePackages on FNullVirtualizationSystem")))
121 Возвращает Result
```

<a id="sym-1204701"></a>

## UE::Virtualization::FNullVirtualizationSystem::TryRehydratePackages

Source/Runtime/Core/Private/Virtualization/VirtualizationSystem.cpp, строка 124 · function

```
FRehydrationResult UE::Virtualization::FNullVirtualizationSystem::TryRehydratePackages(TConstArrayView<FString> PackagePaths,ERehydrationOptions Options)
```

AST · строки 124–130

```
126 Объявляет — FRehydrationResult Result;
127 Вызывает Result.AddError(FText::FromString(TEXT("Calling ::TryRehydratePackages on FNullVirtualizationSystem")))
129 Возвращает Result
```

<a id="sym-1204702"></a>

## UE::Virtualization::FNullVirtualizationSystem::TryRehydratePackages

Source/Runtime/Core/Private/Virtualization/VirtualizationSystem.cpp, строка 132 · function

```
ERehydrationResult UE::Virtualization::FNullVirtualizationSystem::TryRehydratePackages(TConstArrayView<FString> PackagePaths,uint64 PaddingAlignment,TArray<FText> & OutErrors,TArray<FSharedBuffer> & OutPackages,TArray<FRehydrationInfo> * OutInfo)
```

AST · строки 132–138

```
134 Вызывает OutErrors.Reset()
135 Вызывает OutErrors.Add(FText::FromString(TEXT("Calling ::TryRehydratePackages on FNullVirtualizationSystem")))
137 Возвращает ERehydrationResult::Failed
```

<a id="sym-1204703"></a>

## UE::Virtualization::FNullVirtualizationSystem::DumpStats

Source/Runtime/Core/Private/Virtualization/VirtualizationSystem.cpp, строка 140 · function

```
void UE::Virtualization::FNullVirtualizationSystem::DumpStats() const
```

AST · строки 140–143

```
141 Пустое тело функции.
```

<a id="sym-1204704"></a>

## UE::Virtualization::FNullVirtualizationSystem::GetBackendStatistics

Source/Runtime/Core/Private/Virtualization/VirtualizationSystem.cpp, строка 145 · function

```
TArray<FBackendStats> UE::Virtualization::FNullVirtualizationSystem::GetBackendStatistics() const
```

AST · строки 145–148

```
147 Возвращает TArray<FBackendStats>()
```

<a id="sym-1204705"></a>

## UE::Virtualization::FNullVirtualizationSystem::GetSystemStatistics

Source/Runtime/Core/Private/Virtualization/VirtualizationSystem.cpp, строка 150 · function

```
FPayloadActivityInfo UE::Virtualization::FNullVirtualizationSystem::GetSystemStatistics() const
```

Возвращает результат FPayloadActivityInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает FPayloadActivityInfo()
```

<a id="sym-1204706"></a>

## UE::Virtualization::FNullVirtualizationSystem::GatherAnalytics

Source/Runtime/Core/Private/Virtualization/VirtualizationSystem.cpp, строка 155 · function

```
void UE::Virtualization::FNullVirtualizationSystem::GatherAnalytics(TArray<FAnalyticsEventAttribute> & Attributes) const
```

AST · строки 155–158

```
156 Пустое тело функции.
```

<a id="sym-1204707"></a>

## UE::Virtualization::FNullVirtualizationSystem::GetNotificationEvent

Source/Runtime/Core/Private/Virtualization/VirtualizationSystem.cpp, строка 160 · function

```
FOnNotification & UE::Virtualization::FNullVirtualizationSystem::GetNotificationEvent()
```

Границы Ctags · строки 160–163

```
162 Возвращает NotificationEvent
```

<a id="sym-1204708"></a>

## UE::Virtualization::IsCmdLineSet

Source/Runtime/Core/Private/Virtualization/VirtualizationSystem.cpp, строка 175 · function

```
bool UE::Virtualization::IsCmdLineSet(const TCHAR * Cmd,const TCHAR * AlternativeCmd=nullptr)
```

AST · строки 175–190

```
177 Объявляет — const TCHAR* CmdLine = FCommandLine::Get();
179 Если (FParse::Param(CmdLine, Cmd))
181   Возвращает true
184 Если (AlternativeCmd != nullptr && FParse::Param(CmdLine, AlternativeCmd))
186   Возвращает true
189 Возвращает false
```

<a id="sym-1204709"></a>

## UE::Virtualization::FindFactory

Source/Runtime/Core/Private/Virtualization/VirtualizationSystem.cpp, строка 193 · function

```
Private::IVirtualizationSystemFactory * UE::Virtualization::FindFactory(FName SystemName)
```

AST · строки 193–205

```
195 Объявляет — TArray<Private::IVirtualizationSystemFactory*> AvaliableSystems = IModularFeatures::Get().GetModularFeatureImplementations<Private::IVirtualizationSystemFactory>(FName("VirtualizationSystem"));
196 Перебор — for (Private::IVirtualizationSystemFactory* SystemFactory : AvaliableSystems)
198   Если (SystemFactory->GetName() == SystemName)
200     Возвращает SystemFactory
204 Возвращает nullptr
```

<a id="sym-1204710"></a>

## UE::Virtualization::ShouldLazyInitializeSystem

Source/Runtime/Core/Private/Virtualization/VirtualizationSystem.cpp, строка 208 · function

```
bool UE::Virtualization::ShouldLazyInitializeSystem(const FConfigFile & ConfigFile)
```

AST · строки 208–240

```
210 Ветка препроцессора — #if UE_VIRTUALIZATION_SYSTEM_LAZY_INIT
211   Вызывает UE_LOGF(LogVirtualization, Display, "The virtualization system will lazy initialize due to code")
212   Возвращает true
213   Ветка препроцессора — #else
214     Если (IsCmdLineSet(TEXT("VALazyInit"), TEXT("VA-LazyInit")))
216       Вызывает UE_LOGF(LogVirtualization, Display, "The virtualization system will lazy initialize due to the command line")
217       Возвращает true
219     Иначе
219       Если (CVarLazyInitSystem.GetValueOnAnyThread())
221         Вызывает UE_LOGF(LogVirtualization, Display, "The virtualization system will lazy initialize due to a cvar")
222         Возвращает true
224       Иначе
226         Объявляет — bool bLazyInit = false;
227         Вызывает ConfigFile.GetBool(TEXT("Core.ContentVirtualization"), TEXT("LazyInit"), bLazyInit)
229         Если (bLazyInit)
231           Вызывает UE_LOGF(LogVirtualization, Display, "The virtualization system will lazy initialize due to the  ini file option")
232           Возвращает true
234         Иначе
236           Возвращает false
```

<a id="sym-1204711"></a>

## UE::Virtualization::FindSystemToMount

Source/Runtime/Core/Private/Virtualization/VirtualizationSystem.cpp, строка 243 · function

```
FName UE::Virtualization::FindSystemToMount(const FConfigFile & ConfigFile)
```

AST · строки 243–273

```
245 Ветка препроцессора — #if UE_DISABLE_VIRTUALIZATION_SYSTEM
246   Вызывает UE_LOGF(LogVirtualization, Display, "The virtualization system has been disabled by code")
247   Возвращает FName()
248   Ветка препроцессора — #else
249     Если (IsCmdLineSet(TEXT("VADisable"), TEXT("VA-Disable")))
251       Вызывает UE_LOGF(LogVirtualization, Display, "The virtualization system has been disabled by the command line")
252       Возвращает FName()
254     Иначе
254       Если (CVarDisableSystem.GetValueOnAnyThread())
256         Вызывает UE_LOGF(LogVirtualization, Display, "The virtualization system has been disabled by cvar")
257         Возвращает FName()
259       Иначе
261         Объявляет — FString SystemName;
262         Если (ConfigFile.GetString(TEXT("Core.ContentVirtualization"), TEXT("SystemName"), SystemName))
264           Вызывает UE_LOGF(LogVirtualization, Display, "VirtualizationSystem name found in ini file: %ls", *SystemName)
265           Возвращает FName(SystemName)
267         Иначе
269           Возвращает FName()
```

<a id="sym-1204712"></a>

## UE::Virtualization::Initialize

Source/Runtime/Core/Private/Virtualization/VirtualizationSystem.cpp, строка 275 · function

```
void UE::Virtualization::Initialize(EInitializationFlags Flags)
```

AST · строки 275–293

```
277 Объявляет — const FConfigFile* ConfigFile = GConfig->Find(GEngineIni);
279 Если (ConfigFile != nullptr)
281   Объявляет — FInitParams InitParams(FApp::GetProjectName() , *ConfigFile);
282   Вызывает Initialize(InitParams, Flags)
284 Иначе
286   Вызывает UE_LOGF(LogVirtualization, Error, "Unable to find a valid engine config file when trying to create the virtualization system")
288   Объявляет — FConfigFile EmptyConfigFile;
289   Объявляет — FInitParams InitParams(TEXT(""), EmptyConfigFile);
291   Вызывает Initialize(InitParams, Flags)
```

<a id="sym-1204713"></a>

## UE::Virtualization::Initialize

Source/Runtime/Core/Private/Virtualization/VirtualizationSystem.cpp, строка 295 · function

```
void UE::Virtualization::Initialize(const FInitParams & InitParams,EInitializationFlags Flags)
```

AST · строки 295–355

```
299 Если (!EnumHasAnyFlags(Flags, EInitializationFlags::ForceInitialize))
301   Если (ShouldLazyInitializeSystem(InitParams.ConfigFile))
303     Вызывает UE_LOGF(LogVirtualization, Warning, "The 'LazyInit' feature is deprecated as of UE 5.5, consider replacing with 'ini:Engine:[Core.VirtualizationModule]:LazyInitConnections=true'")
304     Завершает вызов без значения
309 Объявляет — static FCriticalSection InitCS;
311 Объявляет — FScopeLock _(&InitCS);
313 Если (IVirtualizationSystem::IsInitialized())
316   Завершает вызов без значения
319 Объявляет — FName SystemName = FindSystemToMount(InitParams.ConfigFile);
321 Если (!SystemName.IsNone())
323   Объявляет — Private::IVirtualizationSystemFactory* SystemFactory = FindFactory(SystemName);
324   Если (SystemFactory != nullptr)
326     Объявляет — TUniquePtr<IVirtualizationSystem> NewSystem = SystemFactory->Create();
327     Вызывает check(NewSystem != nullptr)
329     Если (NewSystem->Initialize(InitParams))
331       Вызывает check(!IVirtualizationSystem::IsInitialized())
332       Записывает в GVirtualizationSystem значение MoveTemp(NewSystem)
333       Записывает в GVirtualizationSystemName значение SystemName
335     Иначе
337       Вызывает UE_LOGF(LogVirtualization, Error, "Initialization of the virtualization system '%ls' failed, falling back to the default implementation", *SystemName.ToString())
340   Иначе
342     Вызывает UE_LOGF(LogVirtualization, Error, "Unable to find factory to create the virtualization system: %ls", *SystemName.ToString())
347 Если (!GVirtualizationSystem.IsValid())
349   Объявляет — TUniquePtr<IVirtualizationSystem> NullSystem = MakeUnique<FNullVirtualizationSystem>();
350   Вызывает NullSystem->Initialize(InitParams)
352   Вызывает check(!IVirtualizationSystem::IsInitialized())
353   Записывает в GVirtualizationSystem значение MoveTemp(NullSystem)
```

<a id="sym-1204714"></a>

## UE::Virtualization::ShouldInitializePreSlate

Source/Runtime/Core/Private/Virtualization/VirtualizationSystem.cpp, строка 357 · function

```
bool UE::Virtualization::ShouldInitializePreSlate()
```

AST · строки 357–363

```
359 Объявляет — bool bInitBeforeSlate = false;
360 Вызывает GConfig->GetBool(TEXT("Core.ContentVirtualization"), TEXT("InitPreSlate"), bInitBeforeSlate, GEngineIni)
362 Возвращает bInitBeforeSlate
```

<a id="sym-1204715"></a>

## UE::Virtualization::Shutdown

Source/Runtime/Core/Private/Virtualization/VirtualizationSystem.cpp, строка 365 · function

```
void UE::Virtualization::Shutdown()
```

AST · строки 365–369

```
367 Вызывает GVirtualizationSystem.Reset()
368 Вызывает UE_LOGF(LogVirtualization, Verbose, "UE::Virtualization was shutdown")
```

<a id="sym-1204716"></a>

## UE::Virtualization::GetAnalyticsRecordEvent

Source/Runtime/Core/Private/Virtualization/VirtualizationSystem.cpp, строка 371 · function

```
FAnalyticsRecordEvent & UE::Virtualization::GetAnalyticsRecordEvent()
```

Границы Ctags · строки 371–375

```
373 Объявляет — static FAnalyticsRecordEvent Event;
374 Возвращает Event
```

<a id="sym-1204717"></a>

## UE::Virtualization::IVirtualizationSystem::IsInitialized

Source/Runtime/Core/Private/Virtualization/VirtualizationSystem.cpp, строка 377 · function

```
bool UE::Virtualization::IVirtualizationSystem::IsInitialized()
```

Результат определяет оператор != для левого операнда GVirtualizationSystem и правого операнда nullptr.

AST · строки 377–380

```
379 Возвращает GVirtualizationSystem != nullptr
```

<a id="sym-1204718"></a>

## UE::Virtualization::IVirtualizationSystem::GetSystemName

Source/Runtime/Core/Private/Virtualization/VirtualizationSystem.cpp, строка 382 · function

```
FName UE::Virtualization::IVirtualizationSystem::GetSystemName()
```

AST · строки 382–385

```
384 Возвращает GVirtualizationSystemName
```

<a id="sym-1204719"></a>

## UE::Virtualization::IVirtualizationSystem::Get

Source/Runtime/Core/Private/Virtualization/VirtualizationSystem.cpp, строка 387 · function

```
IVirtualizationSystem & UE::Virtualization::IVirtualizationSystem::Get()
```

Границы Ctags · строки 387–398

```
390 Если (!IsInitialized())
393   Вызывает UE::Virtualization::Initialize(EInitializationFlags::ForceInitialize)
394   Вызывает check(IsInitialized())
397 Возвращает *GVirtualizationSystem
```

<a id="sym-1204720"></a>

## FHashMapLinearProbingVAlloc::Init

Source/Runtime/Core/Private/Windows/VirtualAllocPageStatus.cpp, строка 13 · function

```
void FHashMapLinearProbingVAlloc::Init(uint64 PageSize)
```

AST · строки 13–18

```
17 Вызывает Realloc(static_cast<int64>(FMath::Max(2 * CollisionResolutionDeltaFraction, PageSize / sizeof(Buckets[0]))))
```

<a id="sym-1204721"></a>

## FHashMapLinearProbingVAlloc::~FHashMapLinearProbingVAlloc

Source/Runtime/Core/Private/Windows/VirtualAllocPageStatus.cpp, строка 20 · function

```
FHashMapLinearProbingVAlloc::~FHashMapLinearProbingVAlloc()
```

AST · строки 20–29

```
22 Если (Buckets)
24   Объявляет — int64 AllocationSize = NumBuckets * sizeof(Buckets[0]);
25   Вызывает Free(Buckets, AllocationSize)
26   Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
27   Вызывает FLowLevelMemTracker::Get().OnLowLevelChangeInMemoryUse(ELLMTracker::Platform, -AllocationSize)
```

<a id="sym-1204722"></a>

## FHashMapLinearProbingVAlloc::FBucketEntry::GetValueType

Source/Runtime/Core/Private/Windows/VirtualAllocPageStatus.cpp, строка 31 · function

```
FHashMapLinearProbingVAlloc::EValueType FHashMapLinearProbingVAlloc::FBucketEntry::GetValueType()
```

Границы Ctags · строки 31–40

```
33 Если (Key <= MaxKey)
35   Возвращает EValueType::Active
37 Объявляет — EValueType ValueType = static_cast<EValueType>(Key - (MaxKey + 1));
38 Вызывает LLMCheck(ValueType < EValueType::Active)
39 Возвращает ValueType
```

<a id="sym-1204723"></a>

## FHashMapLinearProbingVAlloc::FBucketEntry::SetAsActive

Source/Runtime/Core/Private/Windows/VirtualAllocPageStatus.cpp, строка 42 · function

```
void FHashMapLinearProbingVAlloc::FBucketEntry::SetAsActive(uint64 InKey)
```

Границы Ctags · строки 42–46

```
44 Вызывает LLMCheck(InKey <= MaxKey)
45 Записывает в Key значение InKey
```

<a id="sym-1204724"></a>

## FHashMapLinearProbingVAlloc::FBucketEntry::SetAsUnallocated

Source/Runtime/Core/Private/Windows/VirtualAllocPageStatus.cpp, строка 48 · function

```
void FHashMapLinearProbingVAlloc::FBucketEntry::SetAsUnallocated()
```

Границы Ctags · строки 48–51

```
50 Записывает в Key значение MaxKey + 1 + static_cast<uint64>(EValueType::Unallocated)
```

<a id="sym-1204725"></a>

## FHashMapLinearProbingVAlloc::FBucketEntry::SetAsTombstone

Source/Runtime/Core/Private/Windows/VirtualAllocPageStatus.cpp, строка 53 · function

```
void FHashMapLinearProbingVAlloc::FBucketEntry::SetAsTombstone()
```

Границы Ctags · строки 53–56

```
55 Записывает в Key значение MaxKey + 1 + static_cast<uint64>(EValueType::Tombstone)
```

<a id="sym-1204726"></a>

## FHashMapLinearProbingVAlloc::Malloc

Source/Runtime/Core/Private/Windows/VirtualAllocPageStatus.cpp, строка 58 · function

```
void * FHashMapLinearProbingVAlloc::Malloc(size_t Size)
```

Возвращает результат VirtualAlloc с аргументами nullptr, Size, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает VirtualAlloc(nullptr, Size, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE)
```

<a id="sym-1204727"></a>

## FHashMapLinearProbingVAlloc::Free

Source/Runtime/Core/Private/Windows/VirtualAllocPageStatus.cpp, строка 63 · function

```
void FHashMapLinearProbingVAlloc::Free(void * Addr,size_t Size)
```

Передаёт управление VirtualFree с аргументами Addr, 0, MEM_RELEASE. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает VirtualFree(Addr, 0, MEM_RELEASE)
```

<a id="sym-1204728"></a>

## FHashMapLinearProbingVAlloc::Realloc

Source/Runtime/Core/Private/Windows/VirtualAllocPageStatus.cpp, строка 68 · function

```
void FHashMapLinearProbingVAlloc::Realloc(int64 InNum)
```

AST · строки 68–102

```
70 Вызывает LLMCheck(FMath::IsPowerOfTwo(InNum))
71 Вызывает LLMCheck(InNum >= 2 * CollisionResolutionDeltaFraction)
74 Вызывает LLM_PLATFORM_SCOPE(ELLMTag::FMalloc)
76 Объявляет — int64 OldNumBuckets = NumBuckets;
77 Объявляет — FBucketEntry* OldBuckets = Buckets;
79 Объявляет — int64 AllocationSize = InNum * sizeof(Buckets[0]);
80 Записывает в NumBuckets значение InNum
81 Записывает в Buckets значение reinterpret_cast<FBucketEntry*>(Malloc(AllocationSize))
82 Вызывает FLowLevelMemTracker::Get().OnLowLevelChangeInMemoryUse(ELLMTracker::Platform, AllocationSize)
83 Перебор — for (FBucketEntry& Bucket : TArrayView64<FBucketEntry>(Buckets, NumBuckets))
85   Вызывает Bucket.SetAsUnallocated()
87 Записывает в NumActive значение 0
89 Если (OldBuckets)
91   Перебор — for (FBucketEntry& OldBucket : TArrayView64<FBucketEntry>(OldBuckets, OldNumBuckets))
93     Если (OldBucket.GetValueType() == EValueType::Active)
95       Вызывает FindOrAdd(OldBucket.Key, OldBucket.Value)
98   Объявляет — int64 OldAllocationSize = OldNumBuckets * sizeof(Buckets[0]);
99   Вызывает Free(OldBuckets, OldAllocationSize)
100   Вызывает FLowLevelMemTracker::Get().OnLowLevelChangeInMemoryUse(ELLMTracker::Platform, -OldAllocationSize)
```

<a id="sym-1204729"></a>

## FHashMapLinearProbingVAlloc::Find

Source/Runtime/Core/Private/Windows/VirtualAllocPageStatus.cpp, строка 104 · function

```
uint64 * FHashMapLinearProbingVAlloc::Find(uint64 Key)
```

AST · строки 104–112

```
106 Объявляет — FBucketEntry* Bucket = FindBucket(Key);
107 Если (Bucket)
109   Возвращает &Bucket->Value
111 Возвращает nullptr
```

<a id="sym-1204730"></a>

## FHashMapLinearProbingVAlloc::FindBucket

Source/Runtime/Core/Private/Windows/VirtualAllocPageStatus.cpp, строка 114 · function

```
FHashMapLinearProbingVAlloc::FBucketEntry * FHashMapLinearProbingVAlloc::FindBucket(uint64 Key)
```

AST · строки 114–140

```
116 Вызывает LLMCheck(Key <= MaxKey)
117 Объявляет — int64 FirstBucketIndex = static_cast<int64>(Key & (NumBuckets - 1));
118 Объявляет — int64 BucketIndex = FirstBucketIndex;
121 Объявляет — int64 DeltaIndex = (NumBuckets / CollisionResolutionDeltaFraction) + 1;
122 Вызывает LLMCheck(DeltaIndex % 2 == 1)
124 Тело цикла — do
126   Объявляет — FBucketEntry& Bucket = Buckets[BucketIndex];
127   Объявляет — EValueType ValueType = Bucket.GetValueType();
128   Если (ValueType == EValueType::Active && Bucket.Key == Key)
130     Возвращает &Bucket
132   Иначе
132     Если (ValueType == EValueType::Unallocated)
134       Возвращает nullptr
136   Записывает в BucketIndex значение (BucketIndex + DeltaIndex) & (NumBuckets - 1)
124 Условие продолжения — (BucketIndex != FirstBucketIndex)
139 Возвращает nullptr
```

<a id="sym-1204731"></a>

## FHashMapLinearProbingVAlloc::FindOrAdd

Source/Runtime/Core/Private/Windows/VirtualAllocPageStatus.cpp, строка 142 · function

```
uint64 & FHashMapLinearProbingVAlloc::FindOrAdd(uint64 Key,uint64 ValueIfMissing)
```

Границы Ctags · строки 142–184

```
144 Вызывает LLMCheck(Key <= MaxKey)
146 Если (NumActive > static_cast<int64>(static_cast<float>(NumBuckets) * DesiredPopulation))
148   Вызывает Realloc(NumBuckets * 2)
149   Вызывает LLMCheck(NumActive < static_cast<int64>(static_cast<float>(NumBuckets) * DesiredPopulation))
152 Объявляет — int64 FirstBucketIndex = static_cast<int64>(Key & (NumBuckets - 1));
153 Объявляет — int64 BucketIndex = FirstBucketIndex;
160 Объявляет — int64 DeltaIndex = (NumBuckets / CollisionResolutionDeltaFraction) + 1;
161 Вызывает LLMCheck(DeltaIndex % 2 == 1)
163 Тело цикла — do
165   Объявляет — FBucketEntry& Bucket = Buckets[BucketIndex];
166   Объявляет — EValueType ValueType = Bucket.GetValueType();
167   Если (ValueType == EValueType::Active && Bucket.Key == Key)
169     Возвращает Bucket.Value
171   Иначе
171     Если (ValueType != EValueType::Active)
173       Вызывает Bucket.SetAsActive(Key)
174       Записывает в Bucket.Value значение ValueIfMissing
175       Операция — ++NumActive
176       Вызывает LLMCheck(NumActive <= MaxKey)
177       Возвращает Bucket.Value
179   Записывает в BucketIndex значение (BucketIndex + DeltaIndex) & (NumBuckets - 1)
163 Условие продолжения — (BucketIndex != FirstBucketIndex)
182 Вызывает LLMCheckf(false, TEXT("Could not find writable bucket; this is supposed to be prevented by not asking for a writable bucket if the container is full."))
183 Возвращает Buckets[0].Value
```

<a id="sym-1204732"></a>

## FHashMapLinearProbingVAlloc::RemoveAndGetValue

Source/Runtime/Core/Private/Windows/VirtualAllocPageStatus.cpp, строка 186 · function

```
uint64 FHashMapLinearProbingVAlloc::RemoveAndGetValue(uint64 Key,uint64 ValueIfMissing)
```

AST · строки 186–223

```
188 Объявляет — FBucketEntry* Bucket = FindBucket(Key);
189 Если (!Bucket)
191   Возвращает ValueIfMissing
193 Объявляет — uint64 Result = Bucket->Value;
194 Вызывает LLMCheck(NumActive > 0)
195 Операция — --NumActive
198 Объявляет — int64 DeltaIndex = (NumBuckets / CollisionResolutionDeltaFraction) + 1;
199 Вызывает LLMCheck(DeltaIndex % 2 == 1)
204 Объявляет — int64 BucketIndex = static_cast<int64>(Bucket - Buckets);
205 Объявляет — int64 NextIndex = (BucketIndex + DeltaIndex) & (NumBuckets - 1);
206 Если (Buckets[NextIndex].GetValueType() != EValueType::Unallocated)
208   Вызывает Bucket->SetAsTombstone()
209   Возвращает Result
211 Вызывает Bucket->SetAsUnallocated()
214 Объявляет — int64 InverseDeltaIndex = -DeltaIndex;
215 Объявляет — int64 PreviousIndex = (BucketIndex + InverseDeltaIndex) & (NumBuckets - 1);
216 Цикл с условием — while (Buckets[PreviousIndex].GetValueType() == EValueType::Tombstone)
218   Вызывает Buckets[PreviousIndex].SetAsUnallocated()
219   Записывает в PreviousIndex значение (PreviousIndex + InverseDeltaIndex) & (NumBuckets - 1)
222 Возвращает Result
```

<a id="sym-1204733"></a>

## FVirtualAllocPageStatus::FVirtualAllocPageStatus

Source/Runtime/Core/Private/Windows/VirtualAllocPageStatus.cpp, строка 225 · function

```
FVirtualAllocPageStatus::FVirtualAllocPageStatus()
```

AST · строки 225–236

```
227 Объявляет — SYSTEM_INFO SystemInfo;
228 Вызывает FPlatformMemory::Memzero(&SystemInfo, sizeof(SystemInfo))
229 Вызывает ::GetSystemInfo(&SystemInfo)
231 Записывает в PageSize значение SystemInfo.dwPageSize
232 Записывает в ReservationAlignment значение SystemInfo.dwAllocationGranularity
234 Вызывает GroupToPageBitsMap.Init(PageSize)
235 Вызывает PageToReservationSizeMap.Init(PageSize)
```

<a id="sym-1204734"></a>

## FVirtualAllocPageStatus::MarkChangedAndReturnDeltaSize

Source/Runtime/Core/Private/Windows/VirtualAllocPageStatus.cpp, строка 238 · function

```
int64 FVirtualAllocPageStatus::MarkChangedAndReturnDeltaSize(void * InStartAddress,SIZE_T InSize,bool bCommitted)
```

AST · строки 238–351

```
240 Операция — static_assert(sizeof(uint64) >= sizeof(SIZE_T));
241 Объявляет — uint64 Size = static_cast<uint64>(InSize);
242 Операция — static_assert(sizeof(uint64) >= sizeof(void*));
243 Объявляет — uint64 StartAddress = reinterpret_cast<uint64>(InStartAddress);
245 Объявляет — UE::TUniqueLock Lock(Mutex);
247 Объявляет — uint64 StartPage = StartAddress / PageSize;
248 Объявляет — uint64 EndPage = (StartAddress + Size + PageSize - 1) / PageSize;
250 Объявляет — uint64 StartGroup = StartPage / PagesPerGroup;
251 Объявляет — uint64 StartIndexInGroup = StartPage - StartGroup * PagesPerGroup;
252 Объявляет — uint64 EndGroup = (EndPage + PagesPerGroup - 1) / PagesPerGroup;
253 Объявляет — uint64 EndIndexInGroup = EndPage - (EndGroup - 1) * PagesPerGroup;
255 Объявляет — uint64 NumChangedPages = 0;
256 Объявляет — uint64 Group = StartGroup;
257 Объявляет — uint64 EndFullGroups = EndIndexInGroup == PagesPerGroup ? EndGroup : EndGroup - 1;
258 Если (StartIndexInGroup != 0)
261   Объявляет — uint64 ModifiedBitsMask = ~((1ULL << StartIndexInGroup) - 1);
262   Объявляет — uint64 NumModifiedBits = PagesPerGroup - StartIndexInGroup;
263   Если (StartGroup == EndGroup-1 && EndIndexInGroup != PagesPerGroup)
266     Записывает в ModifiedBitsMask значение ModifiedBitsMask & ((1ULL << EndIndexInGroup) - 1)
267     Обновляет NumModifiedBits операцией -= с PagesPerGroup - EndIndexInGroup
270   Если (bCommitted)
273     Объявляет — uint64& PageBits = GroupToPageBitsMap.FindOrAdd(Group, 0);
274     Обновляет NumChangedPages операцией += с NumModifiedBits - FMath::CountBits64(PageBits & ModifiedBitsMask)
275     Обновляет PageBits операцией |= с ModifiedBitsMask
277   Иначе
280     Объявляет — uint64* PageBits = GroupToPageBitsMap.Find(Group);
281     Если (PageBits)
283       Обновляет NumChangedPages операцией += с FMath::CountBits64((*PageBits) & ModifiedBitsMask)
284       Обновляет *PageBits операцией &= с ~ModifiedBitsMask
285       Если (*PageBits == 0)
287         Вызывает GroupToPageBitsMap.RemoveAndGetValue(Group, 0)
292   Операция — ++Group
295 Цикл с условием — while (Group < EndFullGroups)
297   Если (bCommitted)
300     Объявляет — uint64& PageBits = GroupToPageBitsMap.FindOrAdd(Group, 0);
301     Обновляет NumChangedPages операцией += с PagesPerGroup - FMath::CountBits64(PageBits)
302     Записывает в PageBits значение ~(0ULL)
304   Иначе
307     Объявляет — uint64 PageBits = GroupToPageBitsMap.RemoveAndGetValue(Group, 0);
308     Обновляет NumChangedPages операцией += с FMath::CountBits64(PageBits)
311   Операция — ++Group
313 Если (Group < EndGroup)
316   Объявляет — uint64 ModifiedBitsMask = (1ULL << EndIndexInGroup) - 1;
317   Объявляет — uint64 NumModifiedBits = EndIndexInGroup;
319   Если (bCommitted)
322     Объявляет — uint64& PageBits = GroupToPageBitsMap.FindOrAdd(Group, 0);
323     Обновляет NumChangedPages операцией += с NumModifiedBits - FMath::CountBits64(PageBits & ModifiedBitsMask)
324     Обновляет PageBits операцией |= с ModifiedBitsMask
326   Иначе
329     Объявляет — uint64* PageBits = GroupToPageBitsMap.Find(Group);
330     Если (PageBits)
332       Обновляет NumChangedPages операцией += с FMath::CountBits64((*PageBits) & ModifiedBitsMask)
333       Обновляет *PageBits операцией &= с ~ModifiedBitsMask
334       Если (*PageBits == 0)
336         Вызывает GroupToPageBitsMap.RemoveAndGetValue(Group, 0)
341   Операция — ++Group
344 Объявляет — int64 DeltaSize = static_cast<int64>(NumChangedPages * PageSize) * (bCommitted ? 1 : -1);
346 Вызывает LLMCheck(DeltaSize >= 0 || AccumulatedSize >= static_cast<uint64>(-DeltaSize))
348 Вызывает LLMCheck(DeltaSize <= 0 || MAX_uint64 - AccumulatedSize >= static_cast<uint64>(DeltaSize))
349 Обновляет AccumulatedSize операцией += с DeltaSize
350 Возвращает DeltaSize
```

<a id="sym-1204735"></a>

## FVirtualAllocPageStatus::AddReservationSize

Source/Runtime/Core/Private/Windows/VirtualAllocPageStatus.cpp, строка 354 · function

```
void FVirtualAllocPageStatus::AddReservationSize(void * InReservationAddress,SIZE_T InSize,SIZE_T & OutOldSize)
```

AST · строки 354–368

```
356 Операция — static_assert(sizeof(uint64) >= sizeof(SIZE_T));
357 Объявляет — uint64 Size = static_cast<uint64>(InSize);
358 Операция — static_assert(sizeof(uint64) >= sizeof(void*));
359 Объявляет — uint64 ReservationAddress = reinterpret_cast<uint64>(InReservationAddress);
361 Объявляет — UE::TUniqueLock Lock(Mutex);
363 Объявляет — uint64 ReservationPage = ReservationAddress / ReservationAlignment;
365 Объявляет — uint64& StoredSize = PageToReservationSizeMap.FindOrAdd(ReservationPage, 0);
366 Записывает в OutOldSize значение StoredSize
367 Записывает в StoredSize значение InSize
```

<a id="sym-1204736"></a>

## FVirtualAllocPageStatus::GetAndRemoveReservationSize

Source/Runtime/Core/Private/Windows/VirtualAllocPageStatus.cpp, строка 370 · function

```
SIZE_T FVirtualAllocPageStatus::GetAndRemoveReservationSize(void * InReservationAddress)
```

AST · строки 370–380

```
372 Операция — static_assert(sizeof(uint64) >= sizeof(void*));
373 Объявляет — uint64 ReservationAddress = reinterpret_cast<uint64>(InReservationAddress);
375 Объявляет — UE::TUniqueLock Lock(Mutex);
377 Объявляет — uint64 ReservationPage = ReservationAddress / ReservationAlignment;
379 Возвращает PageToReservationSizeMap.RemoveAndGetValue(ReservationPage, 0)
```

<a id="sym-1204737"></a>

## FHashMapLinearProbingVAlloc::Init

Source/Runtime/Core/Private/Windows/VirtualAllocPageStatus.h, строка 28 · prototype

```
void FHashMapLinearProbingVAlloc::Init(uint64 PageSize)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204720)

<a id="sym-1204738"></a>

## FHashMapLinearProbingVAlloc::~FHashMapLinearProbingVAlloc

Source/Runtime/Core/Private/Windows/VirtualAllocPageStatus.h, строка 29 · prototype

```
FHashMapLinearProbingVAlloc::~FHashMapLinearProbingVAlloc()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204721)

<a id="sym-1204739"></a>

## FHashMapLinearProbingVAlloc::Find

Source/Runtime/Core/Private/Windows/VirtualAllocPageStatus.h, строка 31 · prototype

```
uint64 * FHashMapLinearProbingVAlloc::Find(uint64 Key)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204729)

<a id="sym-1204740"></a>

## FHashMapLinearProbingVAlloc::FindOrAdd

Source/Runtime/Core/Private/Windows/VirtualAllocPageStatus.h, строка 32 · prototype

```
uint64 & FHashMapLinearProbingVAlloc::FindOrAdd(uint64 Key,uint64 ValueIfMissing)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204731)

<a id="sym-1204741"></a>

## FHashMapLinearProbingVAlloc::RemoveAndGetValue

Source/Runtime/Core/Private/Windows/VirtualAllocPageStatus.h, строка 34 · prototype

```
uint64 FHashMapLinearProbingVAlloc::RemoveAndGetValue(uint64 Key,uint64 ValueIfMissing)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204732)

<a id="sym-1204742"></a>

## FHashMapLinearProbingVAlloc::FBucketEntry::GetValueType

Source/Runtime/Core/Private/Windows/VirtualAllocPageStatus.h, строка 49 · prototype

```
EValueType FHashMapLinearProbingVAlloc::FBucketEntry::GetValueType()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204722)

<a id="sym-1204743"></a>

## FHashMapLinearProbingVAlloc::FBucketEntry::SetAsActive

Source/Runtime/Core/Private/Windows/VirtualAllocPageStatus.h, строка 50 · prototype

```
void FHashMapLinearProbingVAlloc::FBucketEntry::SetAsActive(uint64 InKey)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204723)

<a id="sym-1204744"></a>

## FHashMapLinearProbingVAlloc::FBucketEntry::SetAsUnallocated

Source/Runtime/Core/Private/Windows/VirtualAllocPageStatus.h, строка 51 · prototype

```
void FHashMapLinearProbingVAlloc::FBucketEntry::SetAsUnallocated()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204724)

<a id="sym-1204745"></a>

## FHashMapLinearProbingVAlloc::FBucketEntry::SetAsTombstone

Source/Runtime/Core/Private/Windows/VirtualAllocPageStatus.h, строка 52 · prototype

```
void FHashMapLinearProbingVAlloc::FBucketEntry::SetAsTombstone()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204725)

<a id="sym-1204746"></a>

## FHashMapLinearProbingVAlloc::Malloc

Source/Runtime/Core/Private/Windows/VirtualAllocPageStatus.h, строка 56 · prototype

```
void * FHashMapLinearProbingVAlloc::Malloc(size_t Size)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204726)

<a id="sym-1204747"></a>

## FHashMapLinearProbingVAlloc::Free

Source/Runtime/Core/Private/Windows/VirtualAllocPageStatus.h, строка 57 · prototype

```
void FHashMapLinearProbingVAlloc::Free(void * Ptr,size_t Size)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204727)

<a id="sym-1204748"></a>

## FHashMapLinearProbingVAlloc::Realloc

Source/Runtime/Core/Private/Windows/VirtualAllocPageStatus.h, строка 58 · prototype

```
void FHashMapLinearProbingVAlloc::Realloc(int64 InNum)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204728)

<a id="sym-1204749"></a>

## FHashMapLinearProbingVAlloc::FindBucket

Source/Runtime/Core/Private/Windows/VirtualAllocPageStatus.h, строка 59 · prototype

```
FBucketEntry * FHashMapLinearProbingVAlloc::FindBucket(uint64 Key)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204730)

<a id="sym-1204750"></a>

## FVirtualAllocPageStatus::FVirtualAllocPageStatus

Source/Runtime/Core/Private/Windows/VirtualAllocPageStatus.h, строка 83 · prototype

```
FVirtualAllocPageStatus::FVirtualAllocPageStatus()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204733)

<a id="sym-1204751"></a>

## FVirtualAllocPageStatus::MarkChangedAndReturnDeltaSize

Source/Runtime/Core/Private/Windows/VirtualAllocPageStatus.h, строка 89 · prototype

```
int64 FVirtualAllocPageStatus::MarkChangedAndReturnDeltaSize(void * InStartAddress,SIZE_T InSize,bool bCommitted)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204734)

Комментарий исходника

```
Called from VirtualAlloc with MEM_COMMIT or VirtualFree to record the commit or decommit and report how much
memory was committed or decommitted.
```

<a id="sym-1204752"></a>

## FVirtualAllocPageStatus::AddReservationSize

Source/Runtime/Core/Private/Windows/VirtualAllocPageStatus.h, строка 91 · prototype

```
void FVirtualAllocPageStatus::AddReservationSize(void * InReservationAddress,SIZE_T InSize,SIZE_T & OutOldSize)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204735)

Комментарий исходника

```
Called from VirtualAlloc with MEM_RESERVE to record the size associated with the returned pointer.
```

<a id="sym-1204753"></a>

## FVirtualAllocPageStatus::GetAndRemoveReservationSize

Source/Runtime/Core/Private/Windows/VirtualAllocPageStatus.h, строка 93 · prototype

```
SIZE_T FVirtualAllocPageStatus::GetAndRemoveReservationSize(void * InReservationAddress)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204736)

Комментарий исходника

```
Called from VirtualFree with MEM_RELEASE to return the size recorded for the freed pointer.
```

<a id="sym-1204754"></a>

## FWindowsErrorOutputDevice::FWindowsErrorOutputDevice

Source/Runtime/Core/Private/Windows/WindowsErrorOutputDevice.cpp, строка 27 · function

```
FWindowsErrorOutputDevice::FWindowsErrorOutputDevice()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-1204755"></a>

## FWindowsErrorOutputDevice::Serialize

Source/Runtime/Core/Private/Windows/WindowsErrorOutputDevice.cpp, строка 31 · function

```
void FWindowsErrorOutputDevice::Serialize(const TCHAR * Msg,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 31–92

```
33 Вызывает UE_DEBUG_BREAK()
35 Если ( !GIsCriticalError )
38   Записывает в GIsCriticalError значение 1
42   Вызывает UE_LOGFMT(LogWindows, Error, "appError called: {Msg}", Msg)
45   Объявляет — const int32 LastError = ::GetLastError();
46   Объявляет — TCHAR ErrorBuffer[1024];
47   Записывает в ErrorBuffer[0] значение TCHAR('\0')
48   Если (LastError == 0)
50     Вызывает UE_LOGF(LogWindows, Log, "Windows GetLastError: %ls (%i)", FPlatformMisc::GetSystemErrorMessage(ErrorBuffer, 1024, LastError), LastError)
52   Иначе
54     Вызывает UE_LOGF(LogWindows, Error, "Windows GetLastError: %ls (%i)", FPlatformMisc::GetSystemErrorMessage(ErrorBuffer, 1024, LastError), LastError)
59   Если (FCString::Strncmp(GErrorHist, Msg, FMath::Min<int32>(UE_ARRAY_COUNT(GErrorHist), FCString::Strlen(Msg))))
61     Вызывает FCString::Strncpy(GErrorHist, Msg, UE_ARRAY_COUNT(GErrorHist) - 5)
62     Вызывает FCString::StrncatTruncateDest(GErrorHist, UE_ARRAY_COUNT(GErrorHist), TEXT("\r\n\r\n"))
65 Иначе
67   Вызывает UE_LOGF(LogWindows, Error, "Error reentered: %ls", Msg )
70 Если ( GIsGuarded )
73   Ветка препроцессора — #if PLATFORM_EXCEPTIONS_DISABLED
74     Вызывает UE_DEBUG_BREAK()
76   Объявляет — void* ErrorProgramCounter = GetErrorProgramCounter();
77   Если (GIsGPUCrashed)
79     Вызывает ReportGPUCrash(Msg, ErrorProgramCounter)
81   Иначе
83     Вызывает ReportAssert(Msg, ErrorProgramCounter)
86 Иначе
89   Вызывает HandleError()
90   Вызывает FPlatformMisc::RequestExit( true, TEXT("WindowsErrorOutputDevice::Serialize.!GIsGuarded"))
```

<a id="sym-1204756"></a>

## FWindowsErrorOutputDevice::HandleError

Source/Runtime/Core/Private/Windows/WindowsErrorOutputDevice.cpp, строка 94 · function

```
void FWindowsErrorOutputDevice::HandleError()
```

AST · строки 94–126

```
97 Объявляет — static int32 CallCount = 0;
98 Объявляет — int32 NewCallCount = FPlatformAtomics::InterlockedIncrement(&CallCount);
99 Если (NewCallCount != 1)
101   Вызывает UE_LOGF(LogWindows, Error, "HandleError re-entered." )
102   Завершает вызов без значения
105 Записывает в GIsGuarded значение 0
106 Записывает в GIsRunning значение 0
107 Записывает в GIsCriticalError значение 1
108 Записывает в GLogConsole значение NULL
109 Записывает в GErrorHist[UE_ARRAY_COUNT(GErrorHist) - 1] значение TCHAR('\0')
113 Вызывает FCoreDelegates::OnHandleSystemError.Broadcast()
116 Ветка препроцессора — #if !NO_LOGGING
117   Вызывает FDebug::LogFormattedMessageWithCallstack(LogWindows.GetCategoryName(), __FILE__, __LINE__, TEXT("=== Critical error: ==="), GErrorHist, ELogVerbosity::Error)
119 Вызывает GLog->Panic()
121 Вызывает HandleErrorRestoreUI()
123 Вызывает FPlatformMisc::SubmitErrorReport( GErrorHist, EErrorReportMode::Interactive )
125 Вызывает FCoreDelegates::OnShutdownAfterError.Broadcast()
```

<a id="sym-1204757"></a>

## FWindowsErrorOutputDevice::HandleErrorRestoreUI

Source/Runtime/Core/Private/Windows/WindowsErrorOutputDevice.cpp, строка 128 · function

```
void FWindowsErrorOutputDevice::HandleErrorRestoreUI()
```

AST · строки 128–130

```
129 Пустое тело функции.
```

<a id="sym-1204758"></a>

## FEventWin::FEventWin

Source/Runtime/Core/Private/Windows/WindowsEvent.h, строка 19 · function

```
FEventWin::FEventWin()
```

AST · строки 19–21

```
20 Инициализирует — : Event(nullptr)
21 Пустое тело функции.
```

<a id="sym-1204759"></a>

## FEventWin::~FEventWin

Source/Runtime/Core/Private/Windows/WindowsEvent.h, строка 24 · function

```
FEventWin::~FEventWin()
```

AST · строки 24–30

```
26 Если (Event != nullptr)
28   Вызывает CloseHandle(Event)
```

<a id="sym-1204760"></a>

## FEventWin::Create

Source/Runtime/Core/Private/Windows/WindowsEvent.h, строка 34 · function

```
bool FEventWin::Create(bool bIsManualReset=false)
```

AST · строки 34–41

```
37 Записывает в Event значение CreateEvent(nullptr, bIsManualReset, 0, nullptr)
38 Записывает в ManualReset значение bIsManualReset
40 Возвращает Event != nullptr
```

<a id="sym-1204761"></a>

## FEventWin::IsManualReset

Source/Runtime/Core/Private/Windows/WindowsEvent.h, строка 43 · function

```
bool FEventWin::IsManualReset()
```

AST · строки 43–46

```
45 Возвращает ManualReset
```

<a id="sym-1204762"></a>

## FEventWin::Trigger

Source/Runtime/Core/Private/Windows/WindowsEvent.h, строка 48 · prototype

```
void FEventWin::Trigger()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205300)

<a id="sym-1204763"></a>

## FEventWin::Reset

Source/Runtime/Core/Private/Windows/WindowsEvent.h, строка 49 · prototype

```
void FEventWin::Reset()
```

[Разбор связанной реализации](symbols-1206.md#sym-1205301)

<a id="sym-1204764"></a>

## FEventWin::Wait

Source/Runtime/Core/Private/Windows/WindowsEvent.h, строка 50 · prototype

```
bool FEventWin::Wait(uint32 WaitTime,const bool bIgnoreThreadIdleStats=false)
```

[Разбор связанной реализации](symbols-1206.md#sym-1205299)

<a id="sym-1204765"></a>

## FWindowsEventLogOutputDevice::FWindowsEventLogOutputDevice

Source/Runtime/Core/Private/Windows/WindowsEventLogOutputDevice.cpp, строка 10 · function

```
FWindowsEventLogOutputDevice::FWindowsEventLogOutputDevice()
```

AST · строки 10–32

```
11 Инициализирует — : EventLog(NULL)
13 Объявляет — FString InstanceName;
14 Объявляет — FString ServerName;
16 Если (FParse::Value(FCommandLine::Get(),TEXT("-Login="),ServerName))
18   Записывает в InstanceName значение FApp::GetProjectName()
19   Обновляет InstanceName операцией += с ServerName
21 Иначе
23   Объявляет — uint32 ProcID = GetCurrentProcessId();
24   Записывает в InstanceName значение FString::Printf(TEXT("%s-PID%d"),FApp::GetProjectName(),ProcID)
27 Записывает в EventLog значение RegisterEventSource(NULL,*InstanceName)
28 Если (EventLog == NULL)
30   Вызывает UE_LOGF(LogWindows, Error,"Failed to open the Windows Event Log for writing (%d)",GetLastError())
```

<a id="sym-1204766"></a>

## FWindowsEventLogOutputDevice::~FWindowsEventLogOutputDevice

Source/Runtime/Core/Private/Windows/WindowsEventLogOutputDevice.cpp, строка 34 · function

```
FWindowsEventLogOutputDevice::~FWindowsEventLogOutputDevice()
```

Передаёт управление TearDown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает TearDown()
```

<a id="sym-1204767"></a>

## FWindowsEventLogOutputDevice::Serialize

Source/Runtime/Core/Private/Windows/WindowsEventLogOutputDevice.cpp, строка 40 · function

```
void FWindowsEventLogOutputDevice::Serialize(const TCHAR * Buffer,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 40–75

```
42 Если (EventLog != NULL)
45   Выбор ветви — switch (Verbosity)
47     Ветка ELogVerbosity::Error
49       Вызывает ReportEventW(EventLog, EVENTLOG_ERROR_TYPE, NULL, 0xC0000001L, NULL, 1, 0, &Buffer, NULL)
58       Выходит из ближайшего цикла или switch — break;
60     Ветка ELogVerbosity::Warning
62       Вызывает ReportEventW(EventLog, EVENTLOG_WARNING_TYPE, NULL, 0x80000002L, NULL, 1, 0, &Buffer, NULL)
71       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1204768"></a>

## FWindowsEventLogOutputDevice::Flush

Source/Runtime/Core/Private/Windows/WindowsEventLogOutputDevice.cpp, строка 77 · function

```
void FWindowsEventLogOutputDevice::Flush(void)
```

AST · строки 77–79

```
78 Пустое тело функции.
```

<a id="sym-1204769"></a>

## FWindowsEventLogOutputDevice::TearDown

Source/Runtime/Core/Private/Windows/WindowsEventLogOutputDevice.cpp, строка 81 · function

```
void FWindowsEventLogOutputDevice::TearDown(void)
```

AST · строки 81–88

```
83 Если (EventLog != NULL)
85   Вызывает DeregisterEventSource(EventLog)
86   Записывает в EventLog значение NULL
```

<a id="sym-1204770"></a>

## FWindowsPlatformAtomics::HandleAtomicsFailure

Source/Runtime/Core/Private/Windows/WindowsPlatformAtomics.cpp, строка 10 · function

```
void FWindowsPlatformAtomics::HandleAtomicsFailure(const TCHAR * InFormat,...)
```

AST · строки 10–15

```
12 Объявляет — TCHAR TempStr[1024];
13 Вызывает GET_TYPED_VARARGS(TCHAR, TempStr, UE_ARRAY_COUNT(TempStr), UE_ARRAY_COUNT(TempStr) - 1, InFormat, InFormat)
14 Вызывает UE_LOGF(LogWindows, Fatal, "%ls", TempStr)
```

<a id="sym-1204771"></a>

## EngineUnhandledExceptionFilter

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 95 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END LONG WINAPI EngineUnhandledExceptionFilter(LPEXCEPTION_POINTERS ExceptionInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1204772"></a>

## UnhandledStaticInitException

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 96 · prototype

```
LONG WINAPI UnhandledStaticInitException(LPEXCEPTION_POINTERS ExceptionInfo)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204807)

<a id="sym-1204773"></a>

## __anon7c08326b0111::WriteMinidump

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 132 · function

```
bool __anon7c08326b0111::WriteMinidump(HANDLE Process,DWORD ThreadId,FWindowsPlatformCrashContext & InContext,const TCHAR * Path,LPEXCEPTION_POINTERS ExceptionInfo)
```

AST · строки 132–188

```
134 Ветка препроцессора — #if DISABLE_DEBUG_INFO_DUE_TO_ASAN
135   Возвращает false
136   Ветка препроцессора — #else
138     Объявляет — const BOOL bIsClientPointers = Process != GetCurrentProcess();
141     Объявляет — HANDLE FileHandle = CreateFileW(Path, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, NULL);
143     Если (FileHandle == INVALID_HANDLE_VALUE)
145       Возвращает false
149     Объявляет — MINIDUMP_EXCEPTION_INFORMATION DumpExceptionInfo = {};
151     Записывает в DumpExceptionInfo.ThreadId значение ThreadId
152     Записывает в DumpExceptionInfo.ExceptionPointers значение ExceptionInfo
153     Записывает в DumpExceptionInfo.ClientPointers значение bIsClientPointers
156     Объявляет — MINIDUMP_USER_STREAM CrashContextStream = { 0 };
157     Записывает в CrashContextStream.Type значение UE4_MINIDUMP_CRASHCONTEXT
158     Записывает в CrashContextStream.BufferSize значение (ULONG)(InContext.GetBuffer().Len() * sizeof(InContext.GetBuffer()[0]))
159     Записывает в CrashContextStream.Buffer значение (void*)*InContext.GetBuffer()
161     Объявляет — MINIDUMP_USER_STREAM_INFORMATION CrashContextStreamInformation = { 0 };
162     Записывает в CrashContextStreamInformation.UserStreamCount значение 1
163     Записывает в CrashContextStreamInformation.UserStreamArray значение &CrashContextStream
165     Объявляет — MINIDUMP_TYPE MinidumpType = MiniDumpNormal;
169     Объявляет — bool bShouldBeFullCrashDump = InContext.IsFullCrashDump();
170     Если (bShouldBeFullCrashDump)
172       Записывает в MinidumpType значение (MINIDUMP_TYPE)(MiniDumpWithFullMemory | MiniDumpWithFullMemoryInfo | MiniDumpWithHandleData | MiniDumpWithThreadInfo )
174     Иначе
176       Объявляет — const bool bIncludeReferencedMemory = CVarMinidumpIncludeReferencedMemory.GetValueOnAnyThread() && !FGenericCrashContext::IsTypeContinuable(InContext.GetType());
177       Если (bIncludeReferencedMemory)
179         Записывает в MinidumpType значение (MINIDUMP_TYPE)(MiniDumpWithThreadInfo | MiniDumpWithIndirectlyReferencedMemory)
183     Объявляет — const BOOL Result = MiniDumpWriteDump(Process, GetProcessId(Process), FileHandle, MinidumpType, ExceptionInfo ? &DumpExceptionInfo : NULL, &CrashContextStreamInformation, NULL);
184     Вызывает CloseHandle(FileHandle)
186     Возвращает Result == TRUE
```

<a id="sym-1204774"></a>

## __anon7c08326b0111::GetCrashTimeoutSeconds

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 191 · function

```
double __anon7c08326b0111::GetCrashTimeoutSeconds()
```

AST · строки 191–201

```
194 Объявляет — double TimeoutSeconds = FWindowsPlatformMisc::IsWine() ? 300.0 : DefaultCrashHandlingTimeoutSecs;
195 Если (GConfig)
198   Вызывает GConfig->GetDouble(TEXT("CrashReportClient"), TEXT("CrashHandlingTimeoutSecs"), TimeoutSeconds, GEngineIni)
200 Возвращает TimeoutSeconds
```

<a id="sym-1204775"></a>

## FAssertInfo::FAssertInfo

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 213 · function

```
FAssertInfo::FAssertInfo(const TCHAR * InErrorMessage,void * InProgramCounter)
```

AST · строки 213–217

```
214 Инициализирует — : ErrorMessage(InErrorMessage) , ProgramCounter(InProgramCounter)
216 Пустое тело функции.
```

<a id="sym-1204776"></a>

## FWindowsPlatformCrashContext::AddOptionalAttachment

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 239 · function

```
void FWindowsPlatformCrashContext::AddOptionalAttachment(const FString & OptionalAttachmentFilepath)
```

Передаёт управление OptionalAttachmentFilepaths.Add с аргументами OptionalAttachmentFilepath. Сам вызов записан как отдельная инструкция.

AST · строки 239–242

```
241 Вызывает OptionalAttachmentFilepaths.Add(OptionalAttachmentFilepath)
```

<a id="sym-1204777"></a>

## FWindowsPlatformCrashContext::CopyOptionalAttachments

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 244 · function

```
void FWindowsPlatformCrashContext::CopyOptionalAttachments(const TCHAR * BaseOutputDirectory) const
```

AST · строки 244–279

```
247 Если (OptionalAttachmentFilepaths.IsEmpty())
249   Завершает вызов без значения
252 Объявляет — FString OptionalAttachmentsDirectory = FPaths::Combine(BaseOutputDirectory, CrashReportOptionalAttachmentsDirName);
253 Если (!IFileManager::Get().MakeDirectory(*OptionalAttachmentsDirectory))
255   Вызывает UE_LOGF(LogWindows, Error, "Error creating crash report's optional attachments directory %ls", *OptionalAttachmentsDirectory)
256   Завершает вызов без значения
259 Объявляет — bool bHasOptionalAttachments = false;
260 Перебор — for (const FString& OptionalAttachmentFilepath : OptionalAttachmentFilepaths)
262   Объявляет — FString OutputFilepath = FPaths::Combine(OptionalAttachmentsDirectory, FPaths::GetCleanFilename(OptionalAttachmentFilepath));
263   Если (IFileManager::Get().Move(*OutputFilepath, *OptionalAttachmentFilepath))
265     Записывает в bHasOptionalAttachments значение true
268   Иначе
270     Вызывает UE_LOGF(LogWindows, Error, "Error moving crash report's optional attachment file %ls to output directory", *OptionalAttachmentFilepath)
274 Если (bHasOptionalAttachments)
276   Объявляет — FString OptionalAttachmentsXML = FPaths::Combine(OptionalAttachmentsDirectory, FPlatformCrashContext::CrashContextRuntimeXMLNameW);
277   Вызывает WriteOptionalAttachmentsXML(OptionalAttachmentsXML)
```

<a id="sym-1204778"></a>

## FWindowsPlatformCrashContext::WriteOptionalAttachmentsXML

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 281 · function

```
void FWindowsPlatformCrashContext::WriteOptionalAttachmentsXML(const FString & Filepath) const
```

AST · строки 281–306

```
283 Объявляет — FString Buffer;
285 Объявляет — TCHAR CrashGUID[CrashGUIDLength];
286 Вызывает GetUniqueCrashName(CrashGUID, CrashGUIDLength)
288 Вызывает AddHeader(Buffer)
291 Вызывает BeginSection(Buffer, RuntimePropertiesTag)
292 Вызывает AddCrashProperty(Buffer, CrashGuidTag, (const TCHAR*)CrashGUID)
293 Вызывает EndSection(Buffer, RuntimePropertiesTag)
296 Вызывает BeginSection(Buffer, RequestDataTag)
297 Вызывает AddCrashProperty(Buffer, TEXT("Type"), TEXT("PATCH"))
298 Вызывает EndSection(Buffer, RequestDataTag)
300 Вызывает AddFooter(Buffer)
302 Если (!FFileHelper::SaveStringToFile(Buffer, *Filepath, FFileHelper::EEncodingOptions::AutoDetect))
304   Вызывает UE_LOGF(LogWindows, Error, "Error writing optional attachments XML file %ls", *Filepath)
```

<a id="sym-1204779"></a>

## FGenericCrashContext::CleanupPlatformSpecificFiles

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 311 · function

```
void FGenericCrashContext::CleanupPlatformSpecificFiles()
```

AST · строки 311–322

```
314 Если (!FCommandLine::IsInitialized())
316   Завершает вызов без значения
320 Объявляет — const FString CrashVideoPath = FPaths::ProjectLogDir() + TEXT("CrashVideo.avi");
321 Вызывает IFileManager::Get().Delete(*CrashVideoPath)
```

<a id="sym-1204780"></a>

## FWindowsPlatformCrashContext::AddPlatformSpecificProperties

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 324 · function

```
void FWindowsPlatformCrashContext::AddPlatformSpecificProperties() const
```

AST · строки 324–360

```
326 Вызывает AddCrashProperty(TEXT("PlatformIsRunningWindows"), 1)
327 Вызывает AddCrashProperty(TEXT("PlatformIsRunningWine"), FWindowsPlatformMisc::IsWine())
328 Вызывает AddCrashProperty(TEXT("PlatformSupportsWindows11"), FWindowsPlatformMisc::SupportsWindows11())
329 Вызывает AddCrashProperty(TEXT("IsRunningOnBattery"), FPlatformMisc::IsRunningOnBattery())
330 Вызывает AddCrashProperty(TEXT("IsUsingBatterySaver"), FWindowsPlatformMisc::IsUsingBatterySaver())
331 Вызывает AddCrashProperty(TEXT("HostArchitecture"), FWindowsPlatformMisc::GetHostArchitecture())
332 Вызывает AddCrashProperty(TEXT("IsDeviceHandheld"), FPlatformMisc::IsDeviceGamingHandheld())
334 Объявляет — WIDECHAR DriveName = 0;
335 Объявляет — const TCHAR* BaseDir = FWindowsPlatformProcess::BaseDir();
336 Если (BaseDir && *BaseDir)
338   Вызывает FPlatformString::Convert(&DriveName, 1, BaseDir, 1)
339   Объявляет — const FPlatformDriveStats* DriveStats = FWindowsPlatformMisc::GetDriveStats(DriveName);
340   Если (DriveStats)
342     Вызывает AddCrashProperty(TEXT("DriveStats.Project.Name"), BaseDir)
343     Вызывает AddCrashProperty(TEXT("DriveStats.Project.Type"), LexToString(DriveStats->DriveType))
344     Вызывает AddCrashProperty(TEXT("DriveStats.Project.FreeSpaceKb"), DriveStats->FreeBytes/1024)
348 Объявляет — const TCHAR* DownloadDir = FGenericPlatformMisc::GamePersistentDownloadDir();
349 Если (DownloadDir && *DownloadDir)
351   Вызывает FPlatformString::Convert(&DriveName, 1, DownloadDir, 1)
352   Объявляет — const FPlatformDriveStats* DriveStats = FWindowsPlatformMisc::GetDriveStats(DriveName);
353   Если (DriveStats)
355     Вызывает AddCrashProperty(TEXT("DriveStats.PersistentDownload.Name"), DownloadDir)
356     Вызывает AddCrashProperty(TEXT("DriveStats.PersistentDownload.Type"), LexToString(DriveStats->DriveType))
357     Вызывает AddCrashProperty(TEXT("DriveStats.PersistentDownload.FreeSpaceKb"), DriveStats->FreeBytes / 1024)
```

<a id="sym-1204781"></a>

## FWindowsPlatformCrashContext::CopyPlatformSpecificFiles

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 363 · function

```
void FWindowsPlatformCrashContext::CopyPlatformSpecificFiles(const TCHAR * OutputDirectory,void * Context)
```

AST · строки 363–432

```
365 Вызывает FGenericCrashContext::CopyPlatformSpecificFiles(OutputDirectory, Context)
367 Объявляет — auto GetRecordCrashDump = [this](const TCHAR* Key) { bool bRecordCrashDump = true; static const TCHAR* SectionName = TEXT("CrashReportClient"); const TCHAR* CrashConfigFilePath = GetCrashConfigFilePath(); if (IFileManager::Get().FileExists(CrashConfigFilePath)) { FConfigFile CrashConfigFile; CrashConfigFile.Read(CrashConfigFilePath); if (CrashConfigFile.GetBool(SectionName, Key, bRecordCrashDump)) { return bRecordCrashDump; } } #if UE_EDITOR if (GConfig->GetBool(SectionName, Key, bRecordCrashDump, GEditorIni)) { return bRecordCrashDump; } #endif GConfig->GetBool(SectionName, Key, bRecordCrashDump, GEngineIni); return bRecordCrashDump; };
395 Объявляет — bool bRecordCrashDump = true;
396 Выбор ветви — switch (Type)
398   Ветка ECrashContextType::Stall
399     Записывает в bRecordCrashDump значение GetRecordCrashDump(TEXT("Stall.RecordDump"))
400     Выходит из ближайшего цикла или switch — break;
401   Ветка ECrashContextType::Ensure
402     Записывает в bRecordCrashDump значение GetRecordCrashDump(TEXT("Ensure.RecordDump"))
403     Выходит из ближайшего цикла или switch — break;
404   Ветка ECrashContextType::AbnormalShutdown
405   Ветка ECrashContextType::Assert
406   Ветка ECrashContextType::Crash
407   Ветка ECrashContextType::GPUCrash
408   Ветка ECrashContextType::Hang
409   Ветка ECrashContextType::OutOfMemory
410   Ветка default
411     Выходит из ближайшего цикла или switch — break;
414 Если (bRecordCrashDump)
417   Объявляет — LPEXCEPTION_POINTERS ExceptionInfo = (LPEXCEPTION_POINTERS)Context;
418   Объявляет — const FString MinidumpFileName = FPaths::Combine(OutputDirectory, FGenericCrashContext::UEMinidumpName);
419   Вызывает WriteMinidump(ProcessHandle.Get(), CrashedThreadId, *this, *MinidumpFileName, ExceptionInfo)
423 Объявляет — const FString CrashVideoPath = FPaths::ProjectLogDir() / TEXT("CrashVideo.avi");
424 Если (IFileManager::Get().FileExists(*CrashVideoPath))
426   Объявляет — FString CrashVideoFilename = FPaths::GetCleanFilename(CrashVideoPath);
427   Объявляет — const FString CrashVideoDstAbsolute = FPaths::Combine(OutputDirectory, *CrashVideoFilename);
428   Вызывает static_cast<void>(IFileManager::Get().Copy(*CrashVideoDstAbsolute, *CrashVideoPath))
431 Вызывает CopyOptionalAttachments(OutputDirectory)
```

<a id="sym-1204782"></a>

## FWindowsPlatformCrashContext::CopyPlatformSpecificFiles::__anon7c08326b0202

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 368 · function

```
FWindowsPlatformCrashContext::CopyPlatformSpecificFiles::__anon7c08326b0202(const TCHAR* Key)
```

Лямбда AST · строки 368–393

```
367 Захват лямбды — [this]
369 Объявляет — bool bRecordCrashDump = true;
371 Объявляет — static const TCHAR* SectionName = TEXT("CrashReportClient");
373 Объявляет — const TCHAR* CrashConfigFilePath = GetCrashConfigFilePath();
374 Если (IFileManager::Get().FileExists(CrashConfigFilePath))
376   Объявляет — FConfigFile CrashConfigFile;
377   Вызывает CrashConfigFile.Read(CrashConfigFilePath)
378   Если (CrashConfigFile.GetBool(SectionName, Key, bRecordCrashDump))
380     Возвращает bRecordCrashDump
384 Ветка препроцессора — #if UE_EDITOR
385   Если (GConfig->GetBool(SectionName, Key, bRecordCrashDump, GEditorIni))
387     Возвращает bRecordCrashDump
391 Вызывает GConfig->GetBool(SectionName, Key, bRecordCrashDump, GEngineIni)
392 Возвращает bRecordCrashDump
```

<a id="sym-1204783"></a>

## __anon7c08326b0311::CreatePipeWrite

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 441 · function

```
bool __anon7c08326b0311::CreatePipeWrite(void * & ReadPipe,void * & WritePipe)
```

AST · строки 441–456

```
443 Объявляет — SECURITY_ATTRIBUTES Attr = { sizeof(SECURITY_ATTRIBUTES), NULL, true };
445 Если (!::CreatePipe(&ReadPipe, &WritePipe, &Attr, 0))
447   Возвращает false
450 Если (!::SetHandleInformation(WritePipe, HANDLE_FLAG_INHERIT, 0))
452   Возвращает false
455 Возвращает true
```

<a id="sym-1204784"></a>

## __anon7c08326b0311::CreateCrashReportClientPath

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 461 · function

```
bool __anon7c08326b0311::CreateCrashReportClientPath(TCHAR * OutClientPath,int32 MaxLength)
```

AST · строки 461–507

```
463 Объявляет — auto CreateCrashReportClientPathImpl = [&OutClientPath, MaxLength](const TCHAR* CrashReportClientExeName) -> bool { const TCHAR* EngineDir = FPlatformMisc::EngineDir(); const TCHAR* BinariesDir = FPlatformProcess::GetBinariesSubdirectory(); // Find the path to crash reporter binary. Avoid creating FStrings. *OutClientPath = TCHAR('\0'); FCString::StrncatTruncateDest(OutClientPath, MaxLength, EngineDir); FCString::StrncatTruncateDest(OutClientPath, MaxLength, TEXT("Binaries/")); FCString::StrncatTruncateDest(OutClientPath, MaxLength, BinariesDir); FCString::StrncatTruncateDest(OutClientPath, MaxLength, TEXT("/")); FCString::StrncatTruncateDest(OutClientPath, MaxLength, CrashReportClientExeName); const DWORD Results = GetFileAttributesW(OutClientPath); return Results != INVALID_FILE_ATTRIBUTES; };
480 Ветка препроцессора — #if WITH_EDITOR
481   Объявляет — const TCHAR* CrashReportClientShippingName = TEXT("CrashReportClientEditor.exe");
482   Объявляет — const TCHAR* CrashReportClientDevelopmentName = TEXT("CrashReportClientEditor-Win64-Development.exe");
483   Объявляет — const TCHAR* CrashReportClientDebugName = TEXT("CrashReportClientEditor-Win64-Debug.exe");
484   Ветка препроцессора — #else
485     Объявляет — const TCHAR* CrashReportClientShippingName = TEXT("CrashReportClient.exe");
486     Объявляет — const TCHAR* CrashReportClientDevelopmentName = TEXT("CrashReportClient-Win64-Development.exe");
487     Объявляет — const TCHAR* CrashReportClientDebugName = TEXT("CrashReportClient-Win64-Debug.exe");
490 Если (CreateCrashReportClientPathImpl(CrashReportClientShippingName))
492   Возвращает true
495 Ветка препроцессора — #if !(UE_BUILD_TEST || UE_BUILD_SHIPPING)
496   Если (CreateCrashReportClientPathImpl(CrashReportClientDevelopmentName))
498     Возвращает true
500   Если (CreateCrashReportClientPathImpl(CrashReportClientDebugName))
502     Возвращает true
506 Возвращает false
```

<a id="sym-1204785"></a>

## __anon7c08326b0311::CreateCrashReportClientPath::__anon7c08326b0402

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 464 · function

```
bool __anon7c08326b0311::CreateCrashReportClientPath::__anon7c08326b0402(const TCHAR* CrashReportClientExeName)
```

Лямбда AST · строки 464–478

```
463 Захват лямбды — [&OutClientPath, MaxLength]
465 Объявляет — const TCHAR* EngineDir = FPlatformMisc::EngineDir();
466 Объявляет — const TCHAR* BinariesDir = FPlatformProcess::GetBinariesSubdirectory();
469 Записывает в *OutClientPath значение TCHAR('\0')
470 Вызывает FCString::StrncatTruncateDest(OutClientPath, MaxLength, EngineDir)
471 Вызывает FCString::StrncatTruncateDest(OutClientPath, MaxLength, TEXT("Binaries/"))
472 Вызывает FCString::StrncatTruncateDest(OutClientPath, MaxLength, BinariesDir)
473 Вызывает FCString::StrncatTruncateDest(OutClientPath, MaxLength, TEXT("/"))
474 Вызывает FCString::StrncatTruncateDest(OutClientPath, MaxLength, CrashReportClientExeName)
476 Объявляет — const DWORD Results = GetFileAttributesW(OutClientPath);
477 Возвращает Results != INVALID_FILE_ATTRIBUTES
```

<a id="sym-1204786"></a>

## __anon7c08326b0311::LaunchCrashReportClient

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 512 · function

```
FProcHandle __anon7c08326b0311::LaunchCrashReportClient(void ** OutWritePipe,void ** OutReadPipe,uint32 * OutCrashReportClientProcessId)
```

AST с фрагментами · строки 512–685

```
514 Объявляет — TCHAR CrashReporterClientPath[CR_CLIENT_MAX_PATH_LEN] = { 0 };
515 Объявляет — TCHAR CrashReporterClientArgs[CR_CLIENT_MAX_ARGS_LEN] = { 0 };
517 Объявляет — void *PipeChildInRead, *PipeChildInWrite, *PipeChildOutRead, *PipeChildOutWrite;
519 Если (OutCrashReportClientProcessId)
521   Записывает в *OutCrashReportClientProcessId значение 0
524 Если (!CreatePipeWrite(PipeChildInRead, PipeChildInWrite) || !FPlatformProcess::CreatePipe(PipeChildOutRead, PipeChildOutWrite))
526   Возвращает FProcHandle()
530 Записывает в *OutWritePipe значение PipeChildInWrite
531 Записывает в *OutReadPipe значение PipeChildOutRead
535 Объявляет — TCHAR PipeChildInReadStr[64];
536 Вызывает FCString::Sprintf(PipeChildInReadStr, TFormatSpecifier<uintptr_t>::GetFormatSpecifier(), reinterpret_cast<uintptr_t>(PipeChildInRead))
538 Объявляет — TCHAR PipeChildOutWriteStr[64];
539 Вызывает FCString::Sprintf(PipeChildOutWriteStr, TFormatSpecifier<uintptr_t>::GetFormatSpecifier(), reinterpret_cast<uintptr_t>(PipeChildOutWrite))
541 Вызывает FCString::Sprintf(CrashReporterClientArgs, TEXT(" -READ=%s -WRITE=%s"), PipeChildInReadStr, PipeChildOutWriteStr)
545 Объявляет — TCHAR PidStr[128] = { 0 };
546 Вызывает FCString::Sprintf(PidStr, TEXT(" -MONITOR=%u"), FPlatformProcess::GetCurrentProcessId())
547 Вызывает FCString::StrncatTruncateDest(CrashReporterClientArgs, CR_CLIENT_MAX_ARGS_LEN, PidStr)
553 Объявляет — TCHAR AnalyticsSummaryGuid[128] = { 0 };
554 Вызывает FCString::Sprintf(AnalyticsSummaryGuid, TEXT(" -ProcessGroupId=%s"), *FApp::GetInstanceId().ToString(EGuidFormats::Digits))
555 Вызывает FCString::StrncatTruncateDest(CrashReporterClientArgs, CR_CLIENT_MAX_ARGS_LEN, AnalyticsSummaryGuid)
558 Ветка препроцессора — #if DISABLE_CRC_SUBMIT_AND_RESTART_BUTTON
560   Вызывает FCString::StrncatTruncateDest(CrashReporterClientArgs, CR_CLIENT_MAX_ARGS_LEN, TEXT(" -HideSubmitAndRestart"))
566 Объявляет — LPWSTR* ArgList;
567 Объявляет — int ArgCount;
568 Записывает в ArgList значение CommandLineToArgvW(GetCommandLineW(), &ArgCount)
569 Если (ArgList != nullptr)
571   Цикл — for (int It = 0; It < ArgCount; ++It)
573     Объявляет — TCHAR Path[MAX_PATH];
574     Если (FParse::Value(ArgList[It], TEXT("abscrashreportclientlog="), Path, UE_ARRAY_COUNT(Path)))
576       Вызывает FCString::StrncatTruncateDest(CrashReporterClientArgs, CR_CLIENT_MAX_ARGS_LEN, TEXT(" -abslog="))
577       Вызывает FCString::StrncatTruncateDest(CrashReporterClientArgs, CR_CLIENT_MAX_ARGS_LEN, Path)
580     Ветка препроцессора — #if !USE_NULL_RHI
581       Объявляет — const bool bHasNullRHIOnCommandline = FParse::Param(ArgList[It], TEXT("nullrhi"));
582       Если (bHasNullRHIOnCommandline)
582         Операция — 
585     Вызывает FCString::StrncatTruncateDest(CrashReporterClientArgs, CR_CLIENT_MAX_ARGS_LEN, TEXT(" -nullrhi"))
589     Если (FParse::Param(ArgList[It], TEXT("unattended")))
591       Вызывает FCString::StrncatTruncateDest(CrashReporterClientArgs, CR_CLIENT_MAX_ARGS_LEN, TEXT(" -unattended"))
595     Если (FParse::Param(ArgList[It], TEXT("CleanCrashReports")))
597       Вызывает FCString::StrncatTruncateDest(CrashReporterClientArgs, CR_CLIENT_MAX_ARGS_LEN, TEXT(" -CleanCrashReports"))
603 Если (FWindowsPlatformProcess::ShouldExpectLowIntegrityLevel())
605   Вызывает FCString::StrncatTruncateDest(CrashReporterClientArgs, CR_CLIENT_MAX_ARGS_LEN, TEXT(" -ExpectLowIntegrityLevel"))
609 Ветка препроцессора — #if WITH_EDITOR // Disaster recovery is only enabled for the Editor. Start the server even if in -game, -server, commandlet, the client-side will not connect (its too soon here to query this executable config).
612   Объявляет — FString DisasterRecoveryServiceCommandLine;
613   Обновляет DisasterRecoveryServiceCommandLine операцией += с FString::Printf(TEXT(" -ConcertServer=\"%s\""), *RecoveryService::GetRecoveryServerName())
615   Вызывает FCString::StrncatTruncateDest(CrashReporterClientArgs, CR_CLIENT_MAX_ARGS_LEN, *DisasterRecoveryServiceCommandLine)
619 Объявляет — FProcHandle Handle;
622 Если (CreateCrashReportClientPath(CrashReporterClientPath, CR_CLIENT_MAX_PATH_LEN))
624   Объявляет — UE::HAL::EProcessId ProcessId;
625   Объявляет — UE::HAL::FProcess Process { { .Uri = CrashReporterClientPath, .Arguments = CrashReporterClientArgs, .bDetached = true, .bInheritHandles = true }, ProcessId };
636   Если (OutCrashReportClientProcessId)
638     Записывает в *OutCrashReportClientProcessId значение std::underlying_type_t<UE::HAL::EProcessId>(ProcessId)
641   Вызывает UE_LOGF(LogWindows, Log, "Started CrashReportClient (pid=%d)", std::underlying_type_t<UE::HAL::EProcessId>(ProcessId))
645   Если (Process)
647     Если (FEngineBuildSettings::IsSourceDistribution())
651       Вызывает ::WaitForSingleObject(Process.NativeHandle(), 3000)
653     Иначе
656       Вызывает ::WaitForSingleObject(Process.NativeHandle(), INFINITE)
660     Объявляет — uint32 RepawnedCrcPid = 0;
661     Объявляет — FString PidFilePathname = FString::Printf(TEXT("%sue-crc-pid-%d"), FPlatformProcess::UserTempDir(), FPlatformProcess::GetCurrentProcessId());
662     Если (TUniquePtr<FArchive> Ar = TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*PidFilePathname)))
664       Операция — *Ar << RepawnedCrcPid
668     Вызывает IFileManager::Get().Delete(*PidFilePathname, /*RequireExist*/false, /*EvenReadOnly*/true)
670     Записывает в Process значение nullptr
674     Записывает в Handle значение RepawnedCrcPid != 0 ? FProcHandle(::OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | SYNCHRONIZE, 0, RepawnedCrcPid)) : FProcHandle()
677     Если (OutCrashReportClientProcessId != nullptr)
679       Записывает в *OutCrashReportClientProcessId значение Handle.IsValid() ? RepawnedCrcPid : 0
684 Возвращает Handle
```

<a id="sym-1204787"></a>

## __anon7c08326b0311::GuardedDumpAdditionalContext

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 704 · function

```
void __anon7c08326b0311::GuardedDumpAdditionalContext(const TCHAR * CrashDirectoryAbsolute,const FAdditionalCrashContextParams & Params)
```

AST с фрагментами · строки 704–719

```
706 Ветка препроцессора — #if !PLATFORM_SEH_EXCEPTIONS_DISABLED
707   Фрагмент с неоднозначным синтаксисом — __try
710 Вызывает FGenericCrashContext::DumpAdditionalContext(CrashDirectoryAbsolute, Params)
712 Ветка препроцессора — #if !PLATFORM_SEH_EXCEPTIONS_DISABLED
713   Вложенное определение — __except (TRUE)
```

<a id="sym-1204788"></a>

## __anon7c08326b0311::ReportCrashForMonitor

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 725 · function

```
int32 __anon7c08326b0311::ReportCrashForMonitor(LPEXCEPTION_POINTERS ExceptionInfo,ECrashContextType Type,const TCHAR * ErrorMessage,void * ErrorProgramCounter,HANDLE CrashingThreadHandle,DWORD CrashingThreadId,FProcHandle & CrashMonitorHandle,FSharedCrashContext * SharedContext,void * WritePipe,void * ReadPipe,EErrorReportUI ReportUI)
```

AST · строки 725–963

```
739 Объявляет — FScopeLock ScopedMonitorLock(&GMonitorLock);
741 Вызывает FGenericCrashContext::CopySharedCrashContext(*SharedContext)
745 Записывает в SharedContext->PlatformCrashContext значение (void*)ExceptionInfo
748 Записывает в SharedContext->CrashType значение Type
749 Записывает в SharedContext->CrashingThreadId значение CrashingThreadId
750 Записывает в SharedContext->ErrorProgramCounter значение ErrorProgramCounter
751 Записывает в SharedContext->ExceptionProgramCounter значение ExceptionInfo->ExceptionRecord->ExceptionAddress
757 Объявляет — bool bNoDialog = ReportUI == EErrorReportUI::ReportInUnattendedMode;
758 Обновляет bNoDialog операцией |= с UE::Core::Private::CVarForceCrashReportDialogOff.GetValueOnAnyThread() == true
759 Объявляет — bool bSendUnattendedBugReports = true;
760 Объявляет — bool bSendUsageData = true;
761 Объявляет — bool bCanSendCrashReport = true;
764 Объявляет — bool bImplicitSend = false;
766 Ветка препроцессора — #if UE_EDITOR
767   Если (FCommandLine::IsInitialized())
769     Обновляет bNoDialog операцией |= с IsRunningDedicatedServer()
771   Ветка препроцессора — #else
772     Обновляет bNoDialog операцией |= с IsRunningDedicatedServer()
775 Если (FCommandLine::IsInitialized())
777   Обновляет bNoDialog операцией |= с FApp::IsUnattended()
778   Обновляет bNoDialog операцией |= с IsRunningDedicatedServer()
781 Если (GConfig)
783   Вызывает GConfig->GetBool(TEXT("/Script/UnrealEd.CrashReportsPrivacySettings"), TEXT("bSendUnattendedBugReports"), bSendUnattendedBugReports, GEditorSettingsIni)
784   Вызывает GConfig->GetBool(TEXT("/Script/UnrealEd.AnalyticsPrivacySettings"), TEXT("bSendUsageData"), bSendUsageData, GEditorSettingsIni)
786   Ветка препроцессора — #if !UE_EDITOR
787     Если (ReportUI != EErrorReportUI::ReportInUnattendedMode)
790       Вызывает GConfig->GetBool(TEXT("CrashReportClient"), TEXT("bImplicitSend"), bImplicitSend, GEngineIni)
794 Иначе
799   Объявляет — FString NotAllowedUnattendedBugReportMarkerPath = FPaths::Combine(FWindowsPlatformProcess::ApplicationSettingsDir(), TEXT("NotAllowedUnattendedBugReports"));
800   Если (::PathFileExistsW(*NotAllowedUnattendedBugReportMarkerPath))
802     Записывает в bSendUnattendedBugReports значение false
806 Ветка препроцессора — #if !UE_EDITOR
809   Если (BuildSettings::IsLicenseeVersion())
812     Записывает в bSendUnattendedBugReports значение false
813     Записывает в bSendUsageData значение false
817 Если (bNoDialog && !bSendUnattendedBugReports)
821   Записывает в bCanSendCrashReport значение false
824 Если (!bCanSendCrashReport)
826   Возвращает EXCEPTION_CONTINUE_EXECUTION
829 Записывает в SharedContext->UserSettings.bNoDialog значение bNoDialog
830 Записывает в SharedContext->UserSettings.bSendUnattendedBugReports значение bSendUnattendedBugReports
831 Записывает в SharedContext->UserSettings.bSendUsageData значение bSendUsageData
832 Записывает в SharedContext->UserSettings.bImplicitSend значение bImplicitSend
834 Записывает в SharedContext->SessionContext.bIsExitRequested значение IsEngineExitRequested()
835 Вызывает FCString::Strncpy(SharedContext->ErrorMessage, ErrorMessage, CR_MAX_ERROR_MESSAGE_CHARS)
839 Объявляет — uint32 ThreadIdx = 0;
840 Объявляет — DWORD CurrentProcessId = GetCurrentProcessId();
841 Объявляет — HANDLE ThreadSnapshot = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
842 Объявляет — bool bCapturedCrashingThreadId = false;
843 Если (ThreadSnapshot != INVALID_HANDLE_VALUE)
846   Объявляет — auto CaptureThread = [&SharedContext, &ThreadIdx](const THREADENTRY32& ThreadEntry) { SharedContext->ThreadIds[ThreadIdx] = ThreadEntry.th32ThreadID; const FString& TmThreadName = FThreadManager::GetThreadName(ThreadEntry.th32ThreadID); const TCHAR* ThreadName = TmThreadName.IsEmpty() ? TEXT("Unknown") : *TmThreadName; FCString::Strncpy( &SharedContext->ThreadNames[ThreadIdx*CR_MAX_THREAD_NAME_CHARS], ThreadName, CR_MAX_THREAD_NAME_CHARS ); ThreadIdx++; };
859   Объявляет — THREADENTRY32 ThreadEntry;
860   Записывает в ThreadEntry.dwSize значение sizeof(THREADENTRY32)
861   Если (Thread32First(ThreadSnapshot, &ThreadEntry))
863     Тело цикла — do
865       Если (ThreadEntry.th32OwnerProcessID == CurrentProcessId)
867         Если (ThreadEntry.th32ThreadID == CrashingThreadId)
870           Записывает в bCapturedCrashingThreadId значение true
871           Вызывает CaptureThread(ThreadEntry)
873           Если (FPlatformCrashContext::IsTypeContinuable(Type))
876             Выходит из ближайшего цикла или switch — break;
879         Иначе
879           Если (!FPlatformCrashContext::IsTypeContinuable(Type))
882             Если (bCapturedCrashingThreadId || ThreadIdx < CR_MAX_THREADS - 1)
884               Вызывает CaptureThread(ThreadEntry)
863     Условие продолжения — (Thread32Next(ThreadSnapshot, &ThreadEntry) && (ThreadIdx < CR_MAX_THREADS))
891 Записывает в SharedContext->NumThreads значение ThreadIdx
892 Вызывает CloseHandle(ThreadSnapshot)
894 Объявляет — FString CrashDirectoryAbsolute;
895 Если (FGenericCrashContext::CreateCrashReportDirectory(SharedContext->SessionContext.CrashGUIDRoot, ReportCallCount++, CrashDirectoryAbsolute))
897   Вызывает FCString::Strncpy(SharedContext->CrashFilesDirectory, *CrashDirectoryAbsolute, CR_MAX_DIRECTORY_CHARS)
899   Вызывает FGenericCrashContext::DumpLog(CrashDirectoryAbsolute)
902   Вызывает FGenericCrashContext::GenerateFiles(*CrashDirectoryAbsolute)
905   Объявляет — FAdditionalCrashContextParams Params = { .CrashedThreadId = SharedContext->CrashingThreadId };
909   Вызывает GuardedDumpAdditionalContext(*CrashDirectoryAbsolute, Params)
913 Если (const DWORD MonitorProcessId = ::GetProcessId(CrashMonitorHandle.Get()))
915   Вызывает ::AllowSetForegroundWindow(MonitorProcessId)
919 Объявляет — bool bPipeWriteSucceeded = true;
920 Объявляет — const uint8* DataIt = (const uint8*)SharedContext;
921 Объявляет — const uint8* DataEndIt = DataIt + sizeof(FSharedCrashContext);
922 Цикл с условием — while (DataIt != DataEndIt && bPipeWriteSucceeded)
924   Объявляет — int32 OutDataWritten = 0;
925   Записывает в bPipeWriteSucceeded значение FPlatformProcess::WritePipe(WritePipe, DataIt, static_cast<int32>(DataEndIt - DataIt), &OutDataWritten)
926   Обновляет DataIt операцией += с OutDataWritten
929 Если (bPipeWriteSucceeded)
931   Объявляет — double WaitResponseStartTimeSecs = FPlatformTime::Seconds();
933   Объявляет — bool bCanContinueExecution = false;
934   Объявляет — int32 ExitCode = 0;
935   Объявляет — const double TimeoutSecs = GetCrashTimeoutSeconds();
938   Объявляет — TArray<uint8> ResponseBuffer;
939   Вызывает ResponseBuffer.AddZeroed(16)
940   Цикл с условием — while (!FPlatformProcess::GetProcReturnCode(CrashMonitorHandle, &ExitCode) && !bCanContinueExecution)
942     Если (FPlatformProcess::ReadPipeToArray(ReadPipe, ResponseBuffer))
944       Если (ResponseBuffer[0] == 0xd && ResponseBuffer[1] == 0xe && ResponseBuffer[2] == 0xa && ResponseBuffer[3] == 0xd)
947         Записывает в bCanContinueExecution значение true
954     Объявляет — const double WaitResponseTimeSecs = FPlatformTime::Seconds() - WaitResponseStartTimeSecs;
955     Если (IsEngineExitRequested() && (TimeoutSecs >= 0 && WaitResponseTimeSecs >= TimeoutSecs))
957       Выходит из ближайшего цикла или switch — break;
962 Возвращает EXCEPTION_CONTINUE_EXECUTION
```

<a id="sym-1204789"></a>

## __anon7c08326b0311::ReportCrashForMonitor::__anon7c08326b0502

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 847 · function

```
__anon7c08326b0311::ReportCrashForMonitor::__anon7c08326b0502(const THREADENTRY32& ThreadEntry)
```

Лямбда AST · строки 847–857

```
846 Захват лямбды — [&SharedContext, &ThreadIdx]
848 Записывает в SharedContext->ThreadIds[ThreadIdx] значение ThreadEntry.th32ThreadID
849 Объявляет — const FString& TmThreadName = FThreadManager::GetThreadName(ThreadEntry.th32ThreadID);
850 Объявляет — const TCHAR* ThreadName = TmThreadName.IsEmpty() ? TEXT("Unknown") : *TmThreadName;
851 Вызывает FCString::Strncpy( &SharedContext->ThreadNames[ThreadIdx*CR_MAX_THREAD_NAME_CHARS], ThreadName, CR_MAX_THREAD_NAME_CHARS )
856 Операция — ThreadIdx++
```

<a id="sym-1204790"></a>

## __anon7c08326b0311::ReportCrashUsingCrashReportClient

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 969 · function

```
int32 __anon7c08326b0311::ReportCrashUsingCrashReportClient(FWindowsPlatformCrashContext & InContext,EXCEPTION_POINTERS * ExceptionInfo,EErrorReportUI ReportUI)
```

AST · строки 969–1164

```
972 Объявляет — const TCHAR* ExecutableName = FPlatformProcess::ExecutableName();
973 Объявляет — bool bCanRunCrashReportClient = FCString::Stristr( ExecutableName, TEXT( "CrashReportClient" ) ) == nullptr;
977 Объявляет — bool bNoDialog = FApp::IsUnattended() || ReportUI == EErrorReportUI::ReportInUnattendedMode || IsRunningDedicatedServer();
978 Обновляет bNoDialog операцией |= с UE::Core::Private::CVarForceCrashReportDialogOff.GetValueOnAnyThread() == true
980 Объявляет — bool bImplicitSend = false;
981 Ветка препроцессора — #if !UE_EDITOR
982   Если (GConfig && ReportUI != EErrorReportUI::ReportInUnattendedMode)
985     Вызывает GConfig->GetBool(TEXT("CrashReportClient"), TEXT("bImplicitSend"), bImplicitSend, GEngineIni)
989 Объявляет — bool bSendUnattendedBugReports = true;
990 Если (GConfig)
992   Вызывает GConfig->GetBool(TEXT("/Script/UnrealEd.CrashReportsPrivacySettings"), TEXT("bSendUnattendedBugReports"), bSendUnattendedBugReports, GEditorSettingsIni)
996 Объявляет — bool bSendUsageData = true;
997 Если (GConfig)
999   Вызывает GConfig->GetBool(TEXT("/Script/UnrealEd.AnalyticsPrivacySettings"), TEXT("bSendUsageData"), bSendUsageData, GEditorSettingsIni)
1002 Ветка препроцессора — #if !UE_EDITOR
1005   Если (BuildSettings::IsLicenseeVersion())
1008     Записывает в bSendUnattendedBugReports значение false
1009     Записывает в bSendUsageData значение false
1013 Если (bNoDialog && !bSendUnattendedBugReports)
1015   Записывает в bCanRunCrashReportClient значение false
1018 Если ( bCanRunCrashReportClient )
1020   Объявляет — TCHAR CrashReporterClientPath[CR_CLIENT_MAX_PATH_LEN] = { 0 };
1021   Объявляет — bool bCrashReporterRan = false;
1024   Объявляет — TCHAR CrashGUID[FGenericCrashContext::CrashGUIDLength];
1025   Вызывает InContext.GetUniqueCrashName(CrashGUID, FGenericCrashContext::CrashGUIDLength)
1026   Объявляет — const FString AppName = InContext.GetCrashGameName();
1028   Объявляет — FString CrashFolder = FPaths::Combine(*FPaths::ProjectSavedDir(), TEXT("Crashes"), CrashGUID);
1029   Объявляет — FString CrashFolderAbsolute = IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*CrashFolder);
1030   Если (IFileManager::Get().MakeDirectory(*CrashFolderAbsolute, true))
1033     Объявляет — const FString CrashContextXMLPath = FPaths::Combine(*CrashFolderAbsolute, FPlatformCrashContext::CrashContextRuntimeXMLNameW);
1034     Вызывает InContext.SerializeAsXML(*CrashContextXMLPath)
1037     Вызывает FGenericCrashContext::GenerateFiles(*CrashFolderAbsolute)
1040     Вызывает InContext.CopyPlatformSpecificFiles(*CrashFolderAbsolute, (void*) ExceptionInfo)
1043     Объявляет — FAdditionalCrashContextParams Params = { .CrashedThreadId = InContext.GetCrashedThreadId() };
1047     Вызывает GuardedDumpAdditionalContext(*CrashFolderAbsolute, Params)
1050     Вызывает FGenericCrashContext::DumpLog(CrashFolderAbsolute)
1053     Если (GIsBuildMachine && !FParse::Param(FCommandLine::Get(), TEXT("AllowCrashReportClientOnBuildMachine")))
1055       Возвращает EXCEPTION_CONTINUE_EXECUTION
1059     Объявляет — FString CrashReportClientArguments = FString::Printf(TEXT("\"%s\""), *CrashFolderAbsolute);
1062     Если (!bSendUsageData)
1064       Обновляет CrashReportClientArguments операцией += с TEXT(" -NoAnalytics ")
1068     Объявляет — bool bNullRHI = !FApp::CanEverRender();
1070     Если (bImplicitSend)
1072       Обновляет CrashReportClientArguments операцией += с TEXT(" -ImplicitSend")
1075     Если (bNoDialog || bNullRHI)
1077       Обновляет CrashReportClientArguments операцией += с TEXT(" -Unattended")
1080     Если (bNullRHI)
1082       Обновляет CrashReportClientArguments операцией += с TEXT(" -nullrhi")
1085     Обновляет CrashReportClientArguments операцией += с FString(" -AppName=") + AppName
1086     Обновляет CrashReportClientArguments операцией += с FString(" -CrashGUID=") + CrashGUID
1088     Объявляет — const FString DownstreamStorage = FWindowsPlatformStackWalk::GetDownstreamStorage();
1089     Если (!DownstreamStorage.IsEmpty())
1091       Обновляет CrashReportClientArguments операцией += с FString(" -DebugSymbols=") + DownstreamStorage
1096     Объявляет — TCHAR* CurrentDllDirectory = nullptr;
1097     Объявляет — DWORD BufferSize = (GetDllDirectory(0, nullptr) + 1) * sizeof(TCHAR);
1099     Если (BufferSize > 0)
1101       Записывает в CurrentDllDirectory значение (TCHAR*) FMemory::Malloc(BufferSize)
1102       Если (CurrentDllDirectory)
1104         Вызывает FMemory::Memset(CurrentDllDirectory, 0, BufferSize)
1105         Вызывает GetDllDirectory(BufferSize, CurrentDllDirectory)
1106         Вызывает SetDllDirectory(nullptr)
1110     Объявляет — FString AbsCrashReportClientLog;
1111     Если (FParse::Value(FCommandLine::Get(), TEXT("AbsCrashReportClientLog="), AbsCrashReportClientLog))
1113       Обновляет CrashReportClientArguments операцией += с FString::Format(TEXT(" -abslog=\"{0}\""), { AbsCrashReportClientLog })
1116     Если (CreateCrashReportClientPath(CrashReporterClientPath, CR_CLIENT_MAX_PATH_LEN))
1118       Ветка препроцессора — #if !(UE_BUILD_SHIPPING)
1119         Если (FParse::Param(FCommandLine::Get(), TEXT("waitforattachcrc")))
1121           Обновляет CrashReportClientArguments операцией += с TEXT(" -waitforattach")
1125       Ветка препроцессора — #if DISABLE_CRC_SUBMIT_AND_RESTART_BUTTON
1127         Обновляет CrashReportClientArguments операцией += с TEXT(" -HideSubmitAndRestart")
1130       Записывает в bCrashReporterRan значение FPlatformProcess::CreateProc(CrashReporterClientPath, *CrashReportClientArguments, true, false, false, NULL, 0, NULL, NULL).IsValid()
1134     Если (CurrentDllDirectory)
1136       Вызывает SetDllDirectory(CurrentDllDirectory)
1137       Вызывает FMemory::Free(CurrentDllDirectory)
1141   Если (!bCrashReporterRan)
1143     Вызывает UE_LOGF(LogWindows, Log, "Could not start crash report client using %ls", CrashReporterClientPath)
1145     Если (GWarn != nullptr)
1147       Вызывает FPlatformMemory::DumpStats(*GWarn)
1150     Если (!bNoDialog)
1152       Объявляет — FText MessageTitle(FText::Format( NSLOCTEXT("MessageDialog", "AppHasCrashed", "The {0} {1} has crashed and will close"), FText::FromString(AppName), FText::FromString(FPlatformMisc::GetEngineMode()) ));
1157       Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::FromString(GErrorHist), MessageTitle)
1163 Возвращает EXCEPTION_CONTINUE_EXECUTION
```

<a id="sym-1204791"></a>

## CreateExceptionInfoString

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 1187 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END void CreateExceptionInfoString(EXCEPTION_RECORD * ExceptionRecord,TCHAR * OutErrorString,int32 ErrorStringBufSize)
```

AST с фрагментами · строки 1187–1224

```
1190 Объявляет — FString ErrorString = "Unhandled Exception: ";
1192 Операция — #define HANDLE_CASE(x) case x: ErrorString += TEXT(#x); break;
1194 Выбор ветви — switch (ExceptionRecord->ExceptionCode)
1196   Ветка EXCEPTION_ACCESS_VIOLATION
1197     Обновляет ErrorString операцией += с TEXT("EXCEPTION_ACCESS_VIOLATION ")
1198     Если (ExceptionRecord->ExceptionInformation[0] == 0)
1200       Обновляет ErrorString операцией += с TEXT("reading address ")
1202     Иначе
1202       Если (ExceptionRecord->ExceptionInformation[0] == 1)
1204         Обновляет ErrorString операцией += с TEXT("writing address ")
1206     Обновляет ErrorString операцией += с FString::Printf(TEXT("0x%016llx"), ExceptionRecord->ExceptionInformation[1])
1207     Выходит из ближайшего цикла или switch — break;
1208     Вызывает HANDLE_CASE(EXCEPTION_ARRAY_BOUNDS_EXCEEDED)
1209     Вызывает HANDLE_CASE(EXCEPTION_DATATYPE_MISALIGNMENT)
1210     Вызывает HANDLE_CASE(EXCEPTION_FLT_DENORMAL_OPERAND)
1211     Вызывает HANDLE_CASE(EXCEPTION_FLT_DIVIDE_BY_ZERO)
1212     Вызывает HANDLE_CASE(EXCEPTION_FLT_INVALID_OPERATION)
1213     Вызывает HANDLE_CASE(EXCEPTION_ILLEGAL_INSTRUCTION)
1214     Вызывает HANDLE_CASE(EXCEPTION_INT_DIVIDE_BY_ZERO)
1215     Вызывает HANDLE_CASE(EXCEPTION_PRIV_INSTRUCTION)
1216     Вызывает HANDLE_CASE(EXCEPTION_STACK_OVERFLOW)
1217   Ветка default
1218     Обновляет ErrorString операцией += с FString::Printf(TEXT("0x%08x"), (uint32)ExceptionRecord->ExceptionCode)
1221 Вызывает FCString::Strncpy(OutErrorString, *ErrorString, ErrorStringBufSize)
1223 Операция — #undef HANDLE_CASE
```

<a id="sym-1204792"></a>

## AbortHandler

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 1227 · function

```
void AbortHandler(int Signal)
```

AST · строки 1227–1243

```
1229 Ветка препроцессора — #if !PLATFORM_SEH_EXCEPTIONS_DISABLED && !NOINITCRASHREPORTER
1230   Операция — __try { // Force an exception to invoke the crash reporter FAssertInfo Info(TEXT("Abort signal received"), PLATFORM_RETURN_ADDRESS()); ULONG_PTR Arguments[] = { (ULONG_PTR)&Info }; ::RaiseException(AssertExceptionCode, 0, UE_ARRAY_COUNT(Arguments), Arguments); } __except(ReportCrash(GetExceptionInformation())) { GIsCriticalError = true; FPlatformMisc::RequestExit(true, TEXT("WindowsPlatformCrashContext.AbortHandler")); }
```

<a id="sym-1204793"></a>

## FCrashReportingThread::CrashReportingThreadProc

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 1293 · function

```
DWORD STDCALL FCrashReportingThread::CrashReportingThreadProc(LPVOID pThis)
```

AST · строки 1293–1297

```
1295 Объявляет — FCrashReportingThread* This = (FCrashReportingThread*)pThis;
1296 Возвращает This->Run()
```

<a id="sym-1204794"></a>

## FCrashReportingThread::Run

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 1300 · function

```
FORCENOINLINE uint32 FCrashReportingThread::Run()
```

AST с фрагментами · строки 1300–1349

```
1302 Ветка препроцессора — #if !PLATFORM_SEH_EXCEPTIONS_DISABLED
1303   Фрагмент с неоднозначным синтаксисом — __try
1306 Вызывает FPlatformProcess::SetThreadName(TEXT("CrashReportingThread"))
1308 Объявляет — bool bStopThreadRequested = false;
1309 Цикл с условием — while (!bStopThreadRequested)
1311   Объявляет — DWORD WaitResult = WaitForMultipleObjects((DWORD)IE_MAX, InputEvents, false, 500);
1312   Если (WaitResult == (WAIT_OBJECT_0 + IE_Crash))
1314     Вызывает ResetEvent(CrashHandledEvent)
1315     Вызывает HandleCrashInternal()
1317     Вызывает ResetEvent(InputEvents[IE_Crash])
1319     Вызывает SetEvent(CrashHandledEvent)
1321     Выходит из ближайшего цикла или switch — break;
1323   Иначе
1323     Если (WaitResult == (WAIT_OBJECT_0 + IE_StopThread))
1325       Записывает в bStopThreadRequested значение true
1328   Если (CrashClientHandle.IsValid() && !FPlatformProcess::IsProcRunning(CrashClientHandle))
1331     Объявляет — int32 CrashMonitorExitCode = 0;
1332     Если (FPlatformProcess::GetProcReturnCode(CrashClientHandle, &CrashMonitorExitCode))
1334       Вызывает FGenericCrashContext::SetOutOfProcessCrashReporterExitCode(CrashMonitorExitCode)
1335       Вызывает FPlatformProcess::CloseProc(CrashClientHandle)
1336       Вызывает CrashClientHandle.Reset()
1341 Ветка препроцессора — #if !PLATFORM_SEH_EXCEPTIONS_DISABLED
1342   Вложенное определение — __except(EXCEPTION_EXECUTE_HANDLER)
1348 Возвращает 0
```

<a id="sym-1204795"></a>

## FCrashReportingThread::Stop

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 1352 · function

```
void FCrashReportingThread::Stop()
```

Передаёт управление SetEvent с аргументами InputEvents[IE_StopThread]. Сам вызов записан как отдельная инструкция.

AST · строки 1352–1355

```
1354 Вызывает SetEvent(InputEvents[IE_StopThread])
```

<a id="sym-1204796"></a>

## FCrashReportingThread::FCrashReportingThread

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 1359 · function

```
FCrashReportingThread::FCrashReportingThread()
```

AST · строки 1359–1418

```
1360 Инициализирует — : ThreadId(0) , Thread(nullptr) , CrashHandledEvent(nullptr) , ExceptionInfo(nullptr) , CrashingThreadId(0) , CrashingThreadHandle(nullptr) , CrashMonitorWritePipe(nullptr) , CrashMonitorReadPipe(nullptr) , CrashMonitorPid(0)
1371 Перебор — for (HANDLE& InputEvent : InputEvents)
1373   Записывает в InputEvent значение CreateEvent(nullptr, true, 0, nullptr)
1375 Записывает в CrashHandledEvent значение CreateEvent(nullptr, true, 0, nullptr)
1379 Если (!FPlatformMisc::IsDebuggerPresent())
1381   Вызывает ::SetUnhandledExceptionFilter(UnhandledStaticInitException)
1384 Ветка препроцессора — #if WINDOWS_USE_WER
1387   Вызывает FPlatformMisc::SetCrashHandlingType(ECrashHandlingType::Disabled)
1390 Ветка препроцессора — #if USE_CRASH_REPORTER_MONITOR
1391   Если (!FPlatformProperties::IsServerOnly())
1393     Записывает в CrashClientHandle значение LaunchCrashReportClient(&CrashMonitorWritePipe, &CrashMonitorReadPipe, &CrashMonitorPid)
1394     Вызывает FMemory::Memzero(SharedContext)
1399 Записывает в Thread значение CreateThread(NULL, 0, CrashReportingThreadProc, this, 0, &ThreadId)
1400 Если (Thread)
1402   Вызывает SetThreadPriority(Thread, THREAD_PRIORITY_BELOW_NORMAL)
1405 Если (CrashClientHandle.IsValid())
1407   Вызывает FGenericCrashContext::SetOutOfProcessCrashReporterPid(CrashMonitorPid)
1412 Вызывает FCoreDelegates::GetPreMainInitDelegate().AddRaw(this, &FCrashReportingThread::RegisterUnhandledExceptionHandler)
1414 Ветка препроцессора — #if HANDLE_ABORT_SIGNALS
1416   Вызывает FCoreDelegates::GetPreMainInitDelegate().AddRaw(this, &FCrashReportingThread::RegisterAbortSignalHandler)
```

<a id="sym-1204797"></a>

## FCrashReportingThread::~FCrashReportingThread

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 1420 · function

```
FORCENOINLINE FCrashReportingThread::~FCrashReportingThread()
```

AST · строки 1420–1447

```
1422 Если (Thread)
1425   Вызывает Stop()
1427   Если (WaitForSingleObject(Thread, 1000) == WAIT_OBJECT_0)
1429     Вызывает CloseHandle(Thread)
1431   Записывает в Thread значение nullptr
1434 Вызывает FCoreDelegates::GetPreMainInitDelegate().RemoveAll(this)
1436 Перебор — for (HANDLE& InputEvent : InputEvents)
1438   Вызывает CloseHandle(InputEvent)
1439   Записывает в InputEvent значение nullptr
1442 Вызывает CloseHandle(CrashHandledEvent)
1443 Записывает в CrashHandledEvent значение nullptr
1445 Вызывает FPlatformProcess::CloseProc(CrashClientHandle)
1446 Вызывает CrashClientHandle.Reset()
```

<a id="sym-1204798"></a>

## FCrashReportingThread::RegisterUnhandledExceptionHandler

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 1449 · function

```
void FCrashReportingThread::RegisterUnhandledExceptionHandler()
```

AST · строки 1449–1454

```
1451 Ветка препроцессора — #if !PLATFORM_SEH_EXCEPTIONS_DISABLED && !NOINITCRASHREPORTER
1452   Вызывает ::SetUnhandledExceptionFilter(EngineUnhandledExceptionFilter)
```

<a id="sym-1204799"></a>

## FCrashReportingThread::RegisterAbortSignalHandler

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 1457 · function

```
void FCrashReportingThread::RegisterAbortSignalHandler()
```

AST · строки 1457–1469

```
1459 Ветка препроцессора — #if !NOINITCRASHREPORTER
1460   Если (::signal(SIGABRT, AbortHandler) != SIG_ERR)
1462     Вызывает UE_LOGF(LogWindows, Log, "Custom abort handler registered for crash reporting.")
1464   Иначе
1466     Вызывает UE_LOGF(LogWindows, Error, "Unable to register custom abort handler for crash reporting.")
```

<a id="sym-1204800"></a>

## FCrashReportingThread::GetReporterThreadId

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 1472 · function

```
DWORD FCrashReportingThread::GetReporterThreadId() const
```

AST · строки 1472–1475

```
1474 Возвращает ThreadId
```

<a id="sym-1204801"></a>

## FCrashReportingThread::OnContinuableEvent

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 1478 · function

```
int32 FCrashReportingThread::OnContinuableEvent(ECrashContextType InType,LPEXCEPTION_POINTERS InExceptionInfo,HANDLE InThreadHandle,uint32 InThreadId,void * ProgramCounter,const TCHAR * ErrorMessage,EErrorReportUI ReportUI)
```

AST · строки 1478–1507

```
1480 Если (CrashClientHandle.IsValid() && FPlatformProcess::IsProcRunning(CrashClientHandle))
1482   Возвращает ReportCrashForMonitor( InExceptionInfo, InType, ErrorMessage, ProgramCounter, InThreadHandle, InThreadId, CrashClientHandle, &SharedContext, CrashMonitorWritePipe, CrashMonitorReadPipe, ReportUI )
1496 Иначе
1498   Объявляет — FWindowsPlatformCrashContext CrashContext(InType, ErrorMessage);
1499   Вызывает CrashContext.SetCrashedProcess(FProcHandle(::GetCurrentProcess()))
1500   Вызывает CrashContext.SetCrashedThreadId(InThreadId)
1501   Объявляет — void* ContextWrapper = FWindowsPlatformStackWalk::MakeThreadContextWrapper(InExceptionInfo->ContextRecord, InThreadHandle);
1502   Вызывает CrashContext.CapturePortableCallStack(ProgramCounter, ContextWrapper)
1505   Возвращает ReportCrashUsingCrashReportClient(CrashContext, InExceptionInfo, ReportUI)
```

<a id="sym-1204802"></a>

## FCrashReportingThread::OnCrashed

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 1510 · function

```
void FCrashReportingThread::OnCrashed(LPEXCEPTION_POINTERS InExceptionInfo)
```

AST · строки 1510–1516

```
1512 Записывает в ExceptionInfo значение InExceptionInfo
1513 Записывает в CrashingThreadId значение GetCurrentThreadId()
1514 Записывает в CrashingThreadHandle значение GetCurrentThread()
1515 Вызывает SetEvent(InputEvents[IE_Crash])
```

<a id="sym-1204803"></a>

## FCrashReportingThread::WaitUntilCrashIsHandled

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 1519 · function

```
bool FCrashReportingThread::WaitUntilCrashIsHandled()
```

AST · строки 1519–1524

```
1521 Объявляет — const double TimeoutSeconds = GetCrashTimeoutSeconds();
1522 Объявляет — const DWORD TimeoutMs = TimeoutSeconds < 0.0f ? INFINITE : (static_cast<DWORD>(TimeoutSeconds * 1000));
1523 Возвращает WaitForSingleObject(CrashHandledEvent, TimeoutMs) == WAIT_OBJECT_0
```

<a id="sym-1204804"></a>

## FCrashReportingThread::OnCrashDuringStaticInit

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 1527 · function

```
int32 FCrashReportingThread::OnCrashDuringStaticInit(LPEXCEPTION_POINTERS InExceptionInfo)
```

AST · строки 1527–1565

```
1529 Записывает в CrashingThreadId значение GetCurrentThreadId()
1530 Записывает в CrashingThreadHandle значение GetCurrentThread()
1532 Объявляет — void* ErrorProgramCounter = nullptr;
1533 Если (InExceptionInfo && InExceptionInfo->ExceptionRecord)
1535   Записывает в ErrorProgramCounter значение InExceptionInfo->ExceptionRecord->ExceptionAddress
1538 Если (CrashClientHandle.IsValid() && FPlatformProcess::IsProcRunning(CrashClientHandle))
1540   Объявляет — const ECrashContextType Type = ECrashContextType::Crash;
1541   Объявляет — const TCHAR* ErrorMessage = TEXT("Crash during static initialization");
1543   Если (!FPlatformCrashContext::IsInitalized())
1545     Вызывает FPlatformCrashContext::Initialize()
1548   Вызывает ReportCrashForMonitor( InExceptionInfo, Type, ErrorMessage, ErrorProgramCounter, CrashingThreadHandle, CrashingThreadId, CrashClientHandle, &SharedContext, CrashMonitorWritePipe, CrashMonitorReadPipe, EErrorReportUI::ReportInUnattendedMode )
1564 Вызывает ExitProcess(ECrashExitCodes::CrashDuringStaticInit)
```

<a id="sym-1204805"></a>

## FCrashReportingThread::HandleCrashInternal

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 1570 · function

```
FORCENOINLINE void FCrashReportingThread::HandleCrashInternal()
```

AST с фрагментами · строки 1570–1722

```
1573 Если (FThreadHeartBeat* HB = FThreadHeartBeat::GetNoInit())
1575   Вызывает HB->Stop()
1579 Вызывает FCoreDelegates::OnHandleSystemError.Broadcast()
1582 Объявляет — ECrashContextType Type = ECrashContextType::Crash;
1583 Объявляет — const TCHAR* ErrorMessage = TEXT("Unhandled exception");
1584 Объявляет — TCHAR ErrorMessageLocal[UE_ARRAY_COUNT(GErrorExceptionDescription)];
1585 Объявляет — void* ErrorProgramCounter = ExceptionInfo->ExceptionRecord->ExceptionAddress;
1587 Объявляет — void* ContextWrapper = nullptr;
1590 Если (ExceptionInfo->ExceptionRecord->ExceptionCode == AssertExceptionCode && ExceptionInfo->ExceptionRecord->NumberParameters == 1)
1592   Объявляет — const FAssertInfo& Info = *(const FAssertInfo*)ExceptionInfo->ExceptionRecord->ExceptionInformation[0];
1593   Записывает в Type значение ECrashContextType::Assert
1594   Записывает в ErrorMessage значение Info.ErrorMessage
1595   Записывает в ErrorProgramCounter значение Info.ProgramCounter
1597 Иначе
1597   Если (ExceptionInfo->ExceptionRecord->ExceptionCode == GPUCrashExceptionCode && ExceptionInfo->ExceptionRecord->NumberParameters == 1)
1599     Объявляет — const FAssertInfo& Info = *(const FAssertInfo*)ExceptionInfo->ExceptionRecord->ExceptionInformation[0];
1600     Записывает в Type значение ECrashContextType::GPUCrash
1601     Записывает в ErrorMessage значение Info.ErrorMessage
1602     Записывает в ErrorProgramCounter значение Info.ProgramCounter
1604   Иначе
1604     Если (ExceptionInfo->ExceptionRecord->ExceptionCode == EnsureExceptionCode)
1606       Объявляет — const FAssertInfo& Info = *(const FAssertInfo*)ExceptionInfo->ExceptionRecord->ExceptionInformation[0];
1607       Записывает в Type значение ECrashContextType::Ensure
1608       Записывает в ErrorMessage значение Info.ErrorMessage
1609       Записывает в ErrorProgramCounter значение Info.ProgramCounter
1611     Иначе
1611       Если (ExceptionInfo->ExceptionRecord->ExceptionCode == OutOfMemoryExceptionCode)
1613         Объявляет — const FAssertInfo& Info = *(const FAssertInfo*)ExceptionInfo->ExceptionRecord->ExceptionInformation[0];
1614         Записывает в Type значение ECrashContextType::OutOfMemory
1615         Записывает в ErrorMessage значение Info.ErrorMessage
1616         Записывает в ErrorProgramCounter значение Info.ProgramCounter
1619       Иначе
1622         Вызывает CreateExceptionInfoString(ExceptionInfo->ExceptionRecord, ErrorMessageLocal, UE_ARRAY_COUNT(ErrorMessageLocal))
1623         Записывает в ErrorMessage значение ErrorMessageLocal
1626         Вызывает FCString::Strncpy(GErrorExceptionDescription, ErrorMessageLocal, UE_ARRAY_COUNT(GErrorExceptionDescription))
1633 Ветка препроцессора — #if USE_CRASH_REPORTER_MONITOR && WITH_EDITOR
1634   Если (CrashClientHandle.IsValid() && FPlatformProcess::IsProcRunning(CrashClientHandle))
1638     Вызывает ReportCrashForMonitor( ExceptionInfo, Type, ErrorMessage, ErrorProgramCounter, CrashingThreadHandle, CrashingThreadId, CrashClientHandle, &SharedContext, CrashMonitorWritePipe, CrashMonitorReadPipe, EErrorReportUI::ShowDialog )
1652   Фрагмент с неоднозначным синтаксисом — else
1657 Объявляет — FWindowsPlatformCrashContext CrashContext(Type, ErrorMessage);
1660 Записывает в ContextWrapper значение FWindowsPlatformStackWalk::MakeThreadContextWrapper(ExceptionInfo->ContextRecord, CrashingThreadHandle)
1661 Вызывает CrashContext.SetCrashedProcess(FProcHandle(::GetCurrentProcess()))
1662 Вызывает CrashContext.SetCrashedThreadId(CrashingThreadId)
1663 Вызывает CrashContext.CaptureAllThreadContexts()
1664 Вызывает CrashContext.CapturePortableCallStack(ErrorProgramCounter, ContextWrapper)
1667 Если (GUseCrashReportClient)
1669   Вызывает ReportCrashUsingCrashReportClient(CrashContext, ExceptionInfo, EErrorReportUI::ShowDialog)
1671 Иначе
1673   Вызывает CrashContext.SerializeContentToBuffer()
1674   Вызывает WriteMinidump(GetCurrentProcess(), GetCurrentThreadId(), CrashContext, MiniDumpFilenameW, ExceptionInfo)
1678 Фрагмент с неоднозначным синтаксисом — const bool bGenerateRuntimeCallstack =
1679 Ветка препроцессора — #if UE_LOG_CRASH_CALLSTACK
1680   Операция — true
1681   Ветка препроцессора — #else
1682     Операция — FParse::Param(FCommandLine::Get(), TEXT("ForceLogCallstacks")) || FEngineBuildSettings::IsInternalBuild() || FEngineBuildSettings::IsPerforceBuild() || FEngineBuildSettings::IsSourceDistribution()
1684 Если (bGenerateRuntimeCallstack)
1686   Объявляет — const SIZE_T StackTraceSize = 65535;
1687   Объявляет — ANSICHAR* StackTrace = (ANSICHAR*)UE::Private::GMalloc->Malloc(StackTraceSize);
1688   Записывает в StackTrace[0] значение 0
1690   Если (!ContextWrapper)
1692     Записывает в ContextWrapper значение FWindowsPlatformStackWalk::MakeThreadContextWrapper(ExceptionInfo->ContextRecord, CrashingThreadHandle)
1695   Ветка препроцессора — #if DISABLE_DEBUG_INFO_DUE_TO_ASAN
1696     Вызывает FCStringAnsi::Snprintf(StackTrace, StackTraceSize, "(callstack disabled due to ASAN)")
1697     Ветка препроцессора — #else
1698       Вызывает FPlatformStackWalk::StackWalkAndDump(StackTrace, StackTraceSize, ErrorProgramCounter, ContextWrapper)
1701   Если (ExceptionInfo->ExceptionRecord->ExceptionCode != EnsureExceptionCode && ExceptionInfo->ExceptionRecord->ExceptionCode != AssertExceptionCode)
1703     Вызывает CreateExceptionInfoString(ExceptionInfo->ExceptionRecord, GErrorExceptionDescription, UE_ARRAY_COUNT(GErrorExceptionDescription))
1704     Вызывает FCString::StrncatTruncateDest(GErrorHist, UE_ARRAY_COUNT(GErrorHist), GErrorExceptionDescription)
1705     Вызывает FCString::StrncatTruncateDest(GErrorHist, UE_ARRAY_COUNT(GErrorHist), TEXT("\r\n\r\n"))
1708   Вызывает FCString::StrncatTruncateDest(GErrorHist, UE_ARRAY_COUNT(GErrorHist), ANSI_TO_TCHAR(StackTrace))
1710   Вызывает UE::Private::GMalloc->Free(StackTrace)
1714 Если (ContextWrapper)
1716   Вызывает FWindowsPlatformStackWalk::ReleaseThreadContextWrapper(ContextWrapper)
1719 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1720   Вызывает FPlatformStackWalk::UploadLocalSymbols()
```

<a id="sym-1204806"></a>

## GCrashReportingThread

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 1728 · prototype

```
TOptional<FCrashReportingThread> GCrashReportingThread(InPlace)
```

Реализация для этой записи пока не установлена.

<a id="sym-1204807"></a>

## UnhandledStaticInitException

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 1731 · function

```
LONG WINAPI UnhandledStaticInitException(LPEXCEPTION_POINTERS ExceptionInfo)
```

AST · строки 1731–1748

```
1733 Ветка препроцессора — #if !NOINITCRASHREPORTER
1741   Если (GCrashReportingThread.IsSet())
1743     Возвращает GCrashReportingThread->OnCrashDuringStaticInit(ExceptionInfo)
1747 Возвращает EXCEPTION_CONTINUE_SEARCH
```

<a id="sym-1204808"></a>

## EngineUnhandledExceptionFilter

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 1808 · function

```
LONG WINAPI EngineUnhandledExceptionFilter(LPEXCEPTION_POINTERS ExceptionInfo)
```

AST · строки 1808–1823

```
1810 Вызывает ReportCrash(ExceptionInfo)
1812 Ветка препроцессора — #if WINDOWS_USE_WER
1813   Возвращает EXCEPTION_CONTINUE_SEARCH
1814   Ветка препроцессора — #else
1816     Записывает в GIsCriticalError значение true
1817     Если (!IsEngineExitRequested())
1819       Вызывает FPlatformMisc::RequestExit(true, TEXT("WindowsPlatformCrashContext.EngineUnhandledExceptionFilter"))
1821     Возвращает EXCEPTION_CONTINUE_SEARCH
```

<a id="sym-1204809"></a>

## ReportCrash

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 1826 · function

```
int32 ReportCrash(LPEXCEPTION_POINTERS ExceptionInfo)
```

AST · строки 1826–1854

```
1828 Ветка препроцессора — #if !NOINITCRASHREPORTER
1831   Если (GCrashReportingThread.IsSet())
1833     Если (GLog)
1836       Вызывает GLog->Panic()
1839     Если (FPlatformAtomics::InterlockedIncrement(&ReportCrashCallCount) == 1)
1841       Вызывает GCrashReportingThread->OnCrashed(ExceptionInfo)
1845     Вызывает GCrashReportingThread->WaitUntilCrashIsHandled()
1849 Ветка препроцессора — #if WINDOWS_USE_WER
1850   Возвращает EXCEPTION_CONTINUE_SEARCH
1851   Ветка препроцессора — #else
1852     Возвращает EXCEPTION_EXECUTE_HANDLER
```

<a id="sym-1204810"></a>

## ReportContinuableEventUsingCrashReportClient

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 1862 · function

```
int32 ReportContinuableEventUsingCrashReportClient(ECrashContextType InType,EXCEPTION_POINTERS * ExceptionInfo,HANDLE InThreadHandle,uint32 InThreadId,void * ProgramCounter,const TCHAR * ErrorMessage,EErrorReportUI ReportUI)
```

AST · строки 1862–1869

```
1864 Ветка препроцессора — #if !NOINITCRASHREPORTER
1865   Возвращает GCrashReportingThread->OnContinuableEvent(InType, ExceptionInfo, InThreadHandle, InThreadId, ProgramCounter, ErrorMessage, ReportUI)
1866   Ветка препроцессора — #else
1867     Возвращает EXCEPTION_EXECUTE_HANDLER
```

<a id="sym-1204811"></a>

## ReportEventOnCallingThread

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 1871 · function

```
void ReportEventOnCallingThread(ECrashContextType InType,const TCHAR * ErrorMessage,void * ProgramCounter)
```

AST с фрагментами · строки 1871–1887

```
1873 Ветка препроцессора — #if !PLATFORM_SEH_EXCEPTIONS_DISABLED
1874   Фрагмент с неоднозначным синтаксисом — __try
1877 Объявляет — FAssertInfo Info(ErrorMessage, ProgramCounter);
1878 Объявляет — ULONG_PTR Arguments[] = { (ULONG_PTR)&Info };
1879 Вызывает ::RaiseException(EnsureExceptionCode, 0, UE_ARRAY_COUNT(Arguments), Arguments)
1881 Ветка препроцессора — #if !PLATFORM_SEH_EXCEPTIONS_DISABLED
1882   Вызывает __except (ReportContinuableEventUsingCrashReportClient( InType, GetExceptionInformation(), GetCurrentThread(), GetCurrentThreadId(), ProgramCounter, ErrorMessage, IsInteractiveEnsureMode() ? EErrorReportUI::ShowDialog : EErrorReportUI::ReportInUnattendedMode))
1883   Вызывает CA_SUPPRESS(6322)
```

<a id="sym-1204812"></a>

## ReportEvent

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 1889 · function

```
void ReportEvent(ECrashContextType InType,const TCHAR * ErrorMessage,uint32 InThreadId,void * ProgramCounter)
```

AST · строки 1889–1979

```
1891 Если (ReportCrashCallCount > 0 || FDebug::HasAsserted())
1895   Завершает вызов без значения
1899 Объявляет — FScopeLock ScopeLock(&EnsureLock);
1902 Объявляет — TGuardValue<bool> ReentranceGuard(bReentranceGuard, true);
1903 Если (ReentranceGuard.GetOriginalValue())
1905   Завершает вызов без значения
1911 Объявляет — FSlowHeartBeatScope SuspendHeartBeat(true);
1912 Объявляет — FDisableHitchDetectorScope SuspendGameThreadHitch;
1915 Вызывает FGenericCrashContext::SetMemoryStats(FPlatformMemory::GetStats())
1917 Если (FPlatformTLS::GetCurrentThreadId() == InThreadId)
1919   Вызывает ReportEventOnCallingThread(InType, ErrorMessage, ProgramCounter)
1921 Иначе
1925   Объявляет — EXCEPTION_POINTERS ExceptionInformation = {};
1927   Объявляет — HANDLE ThreadHandle = OpenThread(THREAD_SUSPEND_RESUME|THREAD_GET_CONTEXT|THREAD_QUERY_INFORMATION, 0, InThreadId);
1928   Если (ThreadHandle != nullptr)
1931     Объявляет — CONTEXT ThreadContext;
1932     Вызывает ZeroMemory(&ThreadContext, sizeof(ThreadContext))
1935     Обновляет ThreadContext.ContextFlags операцией |= с CONTEXT_ALL
1937     Объявляет — DWORD SuspendCount = SuspendThread(ThreadHandle);
1938     Если (SuspendCount != -1)
1941       Объявляет — BOOL bGotThreadContext = GetThreadContext(ThreadHandle, &ThreadContext);
1942       Если (bGotThreadContext)
1945         Записывает в ExceptionInformation.ContextRecord значение &ThreadContext
1947         Если (ProgramCounter == nullptr)
1949           Ветка препроцессора — #if PLATFORM_CPU_X86_FAMILY || PLATFORM_WINDOWS_ARM64EC
1950             Записывает в ProgramCounter значение (void*)(ThreadContext.Rip)
1951             Ветка препроцессора — #else
1952               Записывает в ProgramCounter значение (void*)(ThreadContext.Pc)
1959     Если (ExceptionInformation.ContextRecord)
1961       Объявляет — EXCEPTION_RECORD ExceptionRecord;
1962       Вызывает ZeroMemory(&ExceptionRecord, sizeof(ExceptionRecord))
1963       Записывает в ExceptionRecord.ExceptionCode значение STILL_ACTIVE
1966       Записывает в ExceptionInformation.ExceptionRecord значение &ExceptionRecord
1968       Операция — (void)ReportContinuableEventUsingCrashReportClient(InType, &ExceptionInformation, ThreadHandle, InThreadId, ProgramCounter, ErrorMessage, IsInteractiveEnsureMode() ? EErrorReportUI::ShowDialog : EErrorReportUI::ReportInUnattendedMode)
1971     Если (SuspendCount != -1)
1973       Вызывает ResumeThread(ThreadHandle)
1976     Вызывает CloseHandle(ThreadHandle)
```

<a id="sym-1204813"></a>

## ReportAssert

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 1981 · function

```
void ReportAssert(const TCHAR * ErrorMessage,void * ProgramCounter)
```

AST · строки 1981–1997

```
1984 Вызывает FGenericCrashContext::SetMemoryStats(FPlatformMemory::GetStats())
1986 Объявляет — FAssertInfo Info(ErrorMessage, ProgramCounter);
1988 Объявляет — ULONG_PTR Arguments[] = { (ULONG_PTR)&Info };
1989 Если (FGenericPlatformMemory::bIsOOM)
1991   Вызывает ::RaiseException(OutOfMemoryExceptionCode, 0, UE_ARRAY_COUNT(Arguments), Arguments)
1993 Иначе
1995   Вызывает ::RaiseException(AssertExceptionCode, 0, UE_ARRAY_COUNT(Arguments), Arguments)
```

<a id="sym-1204814"></a>

## ReportGPUCrash

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 1999 · function

```
FORCENOINLINE void ReportGPUCrash(const TCHAR * ErrorMessage,void * ProgramCounter)
```

AST · строки 1999–2023

```
2001 Если (ProgramCounter == nullptr)
2003   Записывает в ProgramCounter значение PLATFORM_RETURN_ADDRESS()
2007 Вызывает FGenericCrashContext::SetMemoryStats(FPlatformMemory::GetStats())
2010 Ветка препроцессора — #if !PLATFORM_SEH_EXCEPTIONS_DISABLED
2011   Операция — __try { FAssertInfo Info(ErrorMessage, ProgramCounter); ULONG_PTR Arguments[] = { (ULONG_PTR)&Info }; ::RaiseException(GPUCrashExceptionCode, 0, UE_ARRAY_COUNT(Arguments), Arguments); } __except (FPlatformMisc::GetCrashHandlingType() == ECrashHandlingType::Default ? ReportCrash(GetExceptionInformation()) : EXCEPTION_CONTINUE_SEARCH) { FPlatformMisc::RequestExit(false, TEXT("WindowsPlatformCrashContext.ReportGPUCrash")); }
```

<a id="sym-1204815"></a>

## ReportHang

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 2025 · function

```
void ReportHang(const TCHAR * ErrorMessage,const uint64 * StackFrames,int32 NumStackFrames,uint32 HungThreadId)
```

AST · строки 2025–2042

```
2027 Если (ReportCrashCallCount > 0 || FDebug::HasAsserted())
2031   Завершает вызов без значения
2034 Объявляет — FWindowsPlatformCrashContext CrashContext(ECrashContextType::Hang, ErrorMessage);
2035 Вызывает CrashContext.SetCrashedProcess(FProcHandle(::GetCurrentProcess()))
2036 Вызывает CrashContext.SetCrashedThreadId(HungThreadId)
2037 Вызывает CrashContext.SetPortableCallStack(StackFrames, NumStackFrames)
2038 Вызывает CrashContext.CaptureAllThreadContexts()
2040 Объявляет — EErrorReportUI ReportUI = IsInteractiveEnsureMode() ? EErrorReportUI::ShowDialog : EErrorReportUI::ReportInUnattendedMode;
2041 Вызывает ReportCrashUsingCrashReportClient(CrashContext, nullptr, ReportUI)
```

<a id="sym-1204816"></a>

## ReportEnsure

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 2048 · function

```
void ReportEnsure(const TCHAR * ErrorMessage,void * ProgramCounter)
```

AST · строки 2048–2051

```
2050 Вызывает ReportEvent(ECrashContextType::Ensure, ErrorMessage, FPlatformTLS::GetCurrentThreadId(), ProgramCounter)
```

<a id="sym-1204817"></a>

## ReportStall

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 2056 · function

```
FORCENOINLINE void ReportStall(const TCHAR * ErrorMessage,uint32 HitchThreadId)
```

Передаёт управление ReportEvent с аргументами ECrashContextType::Stall, ErrorMessage, HitchThreadId, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 2056–2059

```
2058 Вызывает ReportEvent(ECrashContextType::Stall, ErrorMessage, HitchThreadId, nullptr)
```

<a id="sym-1204818"></a>

## __anon7c08326b0611::StaticInitCrasher::StaticInitCrasher

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 2066 · function

```
__anon7c08326b0611::StaticInitCrasher::StaticInitCrasher()
```

AST · строки 2066–2077

```
2067 Пустое тело функции.
```

<a id="sym-1204819"></a>

## __anon7c08326b0611::StaticInitCrasher::StackOverlowMe

Source/Runtime/Core/Private/Windows/WindowsPlatformCrashContext.cpp, строка 2079 · function

```
void __anon7c08326b0611::StaticInitCrasher::StackOverlowMe(uint32 s)
```

AST · строки 2079–2086

```
2080 Объявляет — uint32 buffer[1024];
2081 Вызывает memset(&buffer, 0xdeadbeef, 1024)
2082 Операция — (void*)buffer
2083 Если (s == 0xffffffff)
2084   Завершает вызов без значения
2085 Вызывает StackOverlowMe(s + 1)
```

<a id="sym-1204820"></a>

## GetFileShareDeleteFlagIfEnabled

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 47 · function

```
int32 GetFileShareDeleteFlagIfEnabled()
```

AST · строки 47–56

```
49 Ветка препроцессора — #if WITH_EDITOR
50   Если (FileConstants::GEnableFileShareDeleteFlag)
52     Возвращает FILE_SHARE_DELETE
55 Возвращает 0
```

<a id="sym-1204821"></a>

## TriggerFailedMicrosoftRead

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 62 · function

```
void TriggerFailedMicrosoftRead(const TArray<FString> & Args)
```

Выполняет присваивание GTriggerFailedMicrosoftRead из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–65

```
64 Записывает в GTriggerFailedMicrosoftRead значение true
```

<a id="sym-1204822"></a>

## UE::WindowsPlatformFile::Private::UEDayOfWeekToWindowsSystemTimeDayOfWeek

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 85 · function

```
int32 UE::WindowsPlatformFile::Private::UEDayOfWeekToWindowsSystemTimeDayOfWeek(const EDayOfWeek InDayOfWeek)
```

AST · строки 85–108

```
87 Выбор ветви — switch (InDayOfWeek)
89   Ветка EDayOfWeek::Monday
90     Возвращает 1
91   Ветка EDayOfWeek::Tuesday
92     Возвращает 2
93   Ветка EDayOfWeek::Wednesday
94     Возвращает 3
95   Ветка EDayOfWeek::Thursday
96     Возвращает 4
97   Ветка EDayOfWeek::Friday
98     Возвращает 5
99   Ветка EDayOfWeek::Saturday
100     Возвращает 6
101   Ветка EDayOfWeek::Sunday
102     Возвращает 0
103   Ветка default
104     Выходит из ближайшего цикла или switch — break;
107 Возвращает 0
```

<a id="sym-1204823"></a>

## UE::WindowsPlatformFile::Private::WindowsFileTimeToUEDateTime

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 110 · function

```
FDateTime UE::WindowsPlatformFile::Private::WindowsFileTimeToUEDateTime(const FILETIME & InFileTime)
```

AST · строки 110–122

```
114 Объявляет — SYSTEMTIME SysTime;
115 Если (FileTimeToSystemTime(&InFileTime, &SysTime))
117   Возвращает FDateTime(SysTime.wYear, SysTime.wMonth, SysTime.wDay, SysTime.wHour, SysTime.wMinute, SysTime.wSecond)
121 Возвращает FDateTime::MinValue()
```

<a id="sym-1204824"></a>

## UE::WindowsPlatformFile::Private::UEDateTimeToWindowsFileTime

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 124 · function

```
FILETIME UE::WindowsPlatformFile::Private::UEDateTimeToWindowsFileTime(const FDateTime & InDateTime)
```

AST · строки 124–142

```
128 Объявляет — SYSTEMTIME SysTime;
129 Записывает в SysTime.wYear значение (WORD)InDateTime.GetYear()
130 Записывает в SysTime.wMonth значение (WORD)InDateTime.GetMonth()
131 Записывает в SysTime.wDay значение (WORD)InDateTime.GetDay()
132 Записывает в SysTime.wDayOfWeek значение (WORD)UE::WindowsPlatformFile::Private::UEDayOfWeekToWindowsSystemTimeDayOfWeek(InDateTime.GetDayOfWeek())
133 Записывает в SysTime.wHour значение (WORD)InDateTime.GetHour()
134 Записывает в SysTime.wMinute значение (WORD)InDateTime.GetMinute()
135 Записывает в SysTime.wSecond значение (WORD)InDateTime.GetSecond()
136 Записывает в SysTime.wMilliseconds значение 0
138 Объявляет — FILETIME FileTime;
139 Вызывает SystemTimeToFileTime(&SysTime, &FileTime)
141 Возвращает FileTime
```

<a id="sym-1204825"></a>

## UE::WindowsPlatformFile::Private::UpdateOverlappedPos

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 144 · function

```
void UE::WindowsPlatformFile::Private::UpdateOverlappedPos(OVERLAPPED & Overlapped,int64 UpdatedPos)
```

AST · строки 144–151

```
146 Объявляет — ULARGE_INTEGER LI;
147 Записывает в LI.QuadPart значение UpdatedPos
149 Записывает в Overlapped.Offset значение LI.LowPart
150 Записывает в Overlapped.OffsetHigh значение LI.HighPart
```

<a id="sym-1204826"></a>

## FAsyncBufferedFileReaderWindows::Close

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 233 · function

```
bool FAsyncBufferedFileReaderWindows::Close(void)
```

AST · строки 233–255

```
235 Если (Handle != nullptr)
238   Вызывает TRACE_PLATFORMFILE_BEGIN_CLOSE(Handle)
239   Объявляет — BOOL CloseResult = CloseHandle(Handle);
240   Ветка препроцессора — #if PLATFORMFILETRACE_ENABLED
241     Если (CloseResult)
243       Вызывает TRACE_PLATFORMFILE_END_CLOSE(Handle)
245     Иначе
247       Вызывает TRACE_PLATFORMFILE_FAIL_CLOSE(Handle)
249     Ветка препроцессора — #else
250       Операция — (void)CloseResult
252   Записывает в Handle значение nullptr
254 Возвращает true
```

<a id="sym-1204827"></a>

## FAsyncBufferedFileReaderWindows::SwapBuffers

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 260 · function

```
void FAsyncBufferedFileReaderWindows::SwapBuffers()
```

AST · строки 260–266

```
262 Обновляет StreamBuffer операцией ^= с 1
263 Обновляет SerializeBuffer операцией ^= с 1
265 Записывает в SerializePos значение 0
```

<a id="sym-1204828"></a>

## FAsyncBufferedFileReaderWindows::CopyOverlappedPosition

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 268 · function

```
void FAsyncBufferedFileReaderWindows::CopyOverlappedPosition()
```

AST · строки 268–274

```
270 Объявляет — ULARGE_INTEGER LI;
271 Записывает в LI.QuadPart значение OverlappedFilePos
272 Записывает в OverlappedIO.Offset значение LI.LowPart
273 Записывает в OverlappedIO.OffsetHigh значение LI.HighPart
```

<a id="sym-1204829"></a>

## FAsyncBufferedFileReaderWindows::UpdateFileOffsetAfterRead

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 276 · function

```
void FAsyncBufferedFileReaderWindows::UpdateFileOffsetAfterRead(uint32 AmountRead)
```

AST · строки 276–286

```
278 Записывает в bHasReadOutstanding значение false
279 Обновляет OverlappedFilePos операцией += с AmountRead
281 Вызывает CopyOverlappedPosition()
282 Если (OverlappedFilePos >= uint64(FileSize))
284   Записывает в bIsAtEOF значение true
```

<a id="sym-1204830"></a>

## FAsyncBufferedFileReaderWindows::WaitForAsyncRead

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 288 · function

```
bool FAsyncBufferedFileReaderWindows::WaitForAsyncRead()
```

AST · строки 288–309

```
291 Если (bIsAtEOF || !bHasReadOutstanding)
293   Возвращает true
295 Объявляет — uint32 NumRead = 0;
296 Если (GetOverlappedResult(Handle, &OverlappedIO, (::DWORD*)&NumRead, true) != false)
298   Вызывает TRACE_PLATFORMFILE_END_READ(&OverlappedIO, NumRead)
299   Вызывает UpdateFileOffsetAfterRead(NumRead)
300   Возвращает true
302 Иначе
302   Если (GetLastError() == ERROR_HANDLE_EOF)
304     Вызывает TRACE_PLATFORMFILE_END_READ(&OverlappedIO, 0)
305     Записывает в bIsAtEOF значение true
306     Возвращает true
308 Возвращает false
```

<a id="sym-1204831"></a>

## FAsyncBufferedFileReaderWindows::StartAsyncRead

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 311 · function

```
void FAsyncBufferedFileReaderWindows::StartAsyncRead(int32 BufferToReadInto)
```

AST · строки 311–337

```
313 Если (!bIsAtEOF)
315   Записывает в bHasReadOutstanding значение true
316   Записывает в CurrentAsyncReadBuffer значение BufferToReadInto
317   Объявляет — uint32 NumRead = 0;
319   Вызывает TRACE_PLATFORMFILE_BEGIN_READ(&OverlappedIO, Handle, OverlappedFilePos, BufferSize)
320   Если (!ReadFile(Handle, Buffers[BufferToReadInto], BufferSize, (::DWORD*)&NumRead, &OverlappedIO))
322     Объявляет — uint32 ErrorCode = GetLastError();
323     Если (ErrorCode != ERROR_IO_PENDING)
325       Вызывает TRACE_PLATFORMFILE_END_READ(&OverlappedIO, 0)
326       Записывает в bIsAtEOF значение true
327       Записывает в bHasReadOutstanding значение false
330   Иначе
333     Вызывает TRACE_PLATFORMFILE_END_READ(&OverlappedIO, NumRead)
334     Вызывает UpdateFileOffsetAfterRead(NumRead)
```

<a id="sym-1204832"></a>

## FAsyncBufferedFileReaderWindows::StartStreamBufferRead

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 339 · function

```
void FAsyncBufferedFileReaderWindows::StartStreamBufferRead()
```

Передаёт управление StartAsyncRead с аргументами StreamBuffer. Сам вызов записан как отдельная инструкция.

AST · строки 339–342

```
341 Вызывает StartAsyncRead(StreamBuffer)
```

<a id="sym-1204833"></a>

## FAsyncBufferedFileReaderWindows::StartSerializeBufferRead

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 344 · function

```
void FAsyncBufferedFileReaderWindows::StartSerializeBufferRead()
```

Передаёт управление StartAsyncRead с аргументами SerializeBuffer. Сам вызов записан как отдельная инструкция.

AST · строки 344–347

```
346 Вызывает StartAsyncRead(SerializeBuffer)
```

<a id="sym-1204834"></a>

## FAsyncBufferedFileReaderWindows::IsValid

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 349 · function

```
bool FAsyncBufferedFileReaderWindows::IsValid()
```

AST · строки 349–352

```
351 Возвращает Handle != nullptr && Handle != INVALID_HANDLE_VALUE
```

<a id="sym-1204835"></a>

## FAsyncBufferedFileReaderWindows::FAsyncBufferedFileReaderWindows

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 355 · function

```
FAsyncBufferedFileReaderWindows::FAsyncBufferedFileReaderWindows(HANDLE InHandle,uint32 InDesiredAccess,uint32 InShareMode,uint32 InFlags,int32 InBufferSize=DEFAULT_BUFFER_SIZE)
```

AST · строки 355–382

```
355 Инициализирует — : Handle(InHandle), FilePos(0), OverlappedFilePos(0), BufferSize(InBufferSize), SerializeBuffer(0), StreamBuffer(1), SerializePos(0), CurrentAsyncReadBuffer(0), DesiredAccess(InDesiredAccess), ShareMode(InShareMode), Flags(InFlags), bIsAtEOF(false), bHasReadOutstanding(false)
370 Объявляет — LARGE_INTEGER LI;
371 Вызывает GetFileSizeEx(Handle, &LI)
372 Записывает в FileSize значение LI.QuadPart
374 Записывает в Buffers[0] значение (int8*)FMemory::Malloc(BufferSize)
375 Записывает в Buffers[1] значение (int8*)FMemory::Malloc(BufferSize)
378 Вызывает FMemory::Memzero(&OverlappedIO, sizeof(OVERLAPPED))
381 Вызывает StartSerializeBufferRead()
```

<a id="sym-1204836"></a>

## FAsyncBufferedFileReaderWindows::~FAsyncBufferedFileReaderWindows

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 384 · function

```
FAsyncBufferedFileReaderWindows::~FAsyncBufferedFileReaderWindows(void)
```

AST · строки 384–391

```
387 Вызывает WaitForAsyncRead()
388 Вызывает Close()
389 Вызывает FMemory::Free(Buffers[0])
390 Вызывает FMemory::Free(Buffers[1])
```

<a id="sym-1204837"></a>

## FAsyncBufferedFileReaderWindows::Seek

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 393 · function

```
bool FAsyncBufferedFileReaderWindows::Seek(int64 InPos)
```

AST · строки 393–435

```
395 Вызывает check(IsValid())
396 Вызывает check(InPos >= 0)
397 Вызывает check(InPos <= FileSize)
400 Объявляет — int64 PosDelta = InPos - FilePos;
401 Если (PosDelta == 0)
404   Возвращает true
408 Если (!WaitForAsyncRead())
410   Возвращает false
413 Записывает в FilePos значение InPos
416 Объявляет — bool bWithinSerializeBuffer = (PosDelta < 0 && (SerializePos - FMath::Abs(PosDelta) >= 0)) || (PosDelta > 0 && ((PosDelta + SerializePos) < BufferSize));
418 Если (bWithinSerializeBuffer)
421   Обновляет SerializePos операцией += с (int32)PosDelta
423 Иначе
426   Записывает в bIsAtEOF значение false
428   Записывает в OverlappedFilePos значение InPos
429   Вызывает CopyOverlappedPosition()
430   Записывает в CurrentAsyncReadBuffer значение SerializeBuffer
431   Записывает в SerializePos значение 0
432   Вызывает StartSerializeBufferRead()
434 Возвращает true
```

<a id="sym-1204838"></a>

## FAsyncBufferedFileReaderWindows::SeekFromEnd

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 437 · function

```
bool FAsyncBufferedFileReaderWindows::SeekFromEnd(int64 NewPositionRelativeToEnd=0)
```

AST · строки 437–444

```
439 Вызывает check(IsValid())
440 Вызывает check(NewPositionRelativeToEnd <= 0)
443 Возвращает Seek(FileSize + NewPositionRelativeToEnd)
```

<a id="sym-1204839"></a>

## FAsyncBufferedFileReaderWindows::Tell

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 446 · function

```
int64 FAsyncBufferedFileReaderWindows::Tell(void)
```

AST · строки 446–450

```
448 Вызывает check(IsValid())
449 Возвращает FilePos
```

<a id="sym-1204840"></a>

## FAsyncBufferedFileReaderWindows::Size

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 452 · function

```
int64 FAsyncBufferedFileReaderWindows::Size()
```

AST · строки 452–456

```
454 Вызывает check(IsValid())
455 Возвращает FileSize
```

<a id="sym-1204841"></a>

## FAsyncBufferedFileReaderWindows::Read

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 458 · function

```
bool FAsyncBufferedFileReaderWindows::Read(uint8 * Dest,int64 BytesToRead)
```

AST с фрагментами · строки 458–517

```
460 Вызывает check(IsValid())
462 Если (BytesToRead <= 0)
464   Возвращает false
467 Если (CurrentAsyncReadBuffer == SerializeBuffer)
470   Если (!WaitForAsyncRead())
472     Возвращает false
474   Вызывает StartStreamBufferRead()
477 Вызывает check(Dest != nullptr)
479 Цикл с условием — while (BytesToRead > 0)
482   Объявляет — int64 NumToCopy = FMath::Min<int64>(BytesToRead, BufferSize - SerializePos);
483   Если (FilePos + NumToCopy > FileSize)
486     Возвращает false
489   Если (NumToCopy > 0)
491     Вызывает FMemory::Memcpy(Dest, &Buffers[SerializeBuffer][SerializePos], NumToCopy)
494     Обновляет SerializePos операцией += с (int32)NumToCopy
495     Вызывает check(SerializePos <= BufferSize)
496     Обновляет FilePos операцией += с NumToCopy
497     Вызывает check(FilePos <= FileSize)
500     Обновляет BytesToRead операцией -= с NumToCopy
503     Записывает в Dest значение (uint8*)Dest + NumToCopy
505   Иначе
508     Если (!WaitForAsyncRead())
510       Возвращает false
512     Вызывает SwapBuffers()
513     Вызывает StartStreamBufferRead()
516 Возвращает true
```

<a id="sym-1204842"></a>

## FAsyncBufferedFileReaderWindows::ReadAt

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 519 · function

```
bool FAsyncBufferedFileReaderWindows::ReadAt(uint8 * Destination,int64 BytesToRead,int64 Offset)
```

AST с фрагментами · строки 519–593

```
521 Если (BytesToRead < 0 || Offset < 0 || (BytesToRead + Offset) > FileSize)
523   Возвращает false
526 Если (BytesToRead == 0)
528   Возвращает true
531 Объявляет — OVERLAPPED LocalOverlappedIO;
532 Вызывает FMemory::Memzero(&LocalOverlappedIO, sizeof(OVERLAPPED))
535 Записывает в LocalOverlappedIO.hEvent значение CreateEvent(NULL, 0, 0, NULL)
537 Если (LocalOverlappedIO.hEvent == NULL)
540   Возвращает false
543 Операция — ON_SCOPE_EXIT { CloseHandle(LocalOverlappedIO.hEvent); }
548 Вызывает TRACE_PLATFORMFILE_BEGIN_READ(&LocalOverlappedIO, Handle, Offset, BytesToRead)
549 Объявляет — int64 TotalNumRead = 0;
550 Тело цикла — do
552   Объявляет — uint32 BytesToRead32 = (uint32)FMath::Min<int64>(BytesToRead, FWindowsPlatformMisc::IsWine() ? int64(0x7ffff000) : int64(UINT32_MAX));
553   Объявляет — uint32 NumRead = 0;
555   Вызывает UE::WindowsPlatformFile::Private::UpdateOverlappedPos(LocalOverlappedIO, Offset)
557   Если (!ReadFile(Handle, Destination, BytesToRead32, (::DWORD*)&NumRead, &LocalOverlappedIO))
559     Если (GetLastError() != ERROR_IO_PENDING)
562       Вызывает TRACE_PLATFORMFILE_END_READ(&LocalOverlappedIO, TotalNumRead)
563       Возвращает false
566     Если (!GetOverlappedResult(Handle, &LocalOverlappedIO, (::DWORD*)&NumRead, true))
569       Вызывает TRACE_PLATFORMFILE_END_READ(&LocalOverlappedIO, TotalNumRead)
570       Возвращает false
574   Обновляет BytesToRead операцией -= с NumRead
575   Обновляет TotalNumRead операцией += с NumRead
576   Обновляет Destination операцией += с NumRead
578   Если (NumRead == 0)
585     Вызывает SetLastError(ERROR_CAN_NOT_COMPLETE)
586     Вызывает TRACE_PLATFORMFILE_END_READ(&LocalOverlappedIO, TotalNumRead)
587     Возвращает false
550 Условие продолжения — (BytesToRead > 0)
591 Вызывает TRACE_PLATFORMFILE_END_READ(&LocalOverlappedIO, TotalNumRead)
592 Возвращает true
```

<a id="sym-1204843"></a>

## FAsyncBufferedFileReaderWindows::Write

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 595 · function

```
bool FAsyncBufferedFileReaderWindows::Write(const uint8 * Source,int64 BytesToWrite)
```

AST · строки 595–599

```
597 Вызывает check(0 && "This is an async reader only and doesn't support writing")
598 Возвращает false
```

<a id="sym-1204844"></a>

## FAsyncBufferedFileReaderWindows::Flush

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 601 · function

```
bool FAsyncBufferedFileReaderWindows::Flush(const bool bFullFlush=false)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 601–605

```
604 Возвращает false
```

<a id="sym-1204845"></a>

## FAsyncBufferedFileReaderWindows::Truncate

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 607 · function

```
bool FAsyncBufferedFileReaderWindows::Truncate(int64 NewSize)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 607–611

```
610 Возвращает false
```

<a id="sym-1204846"></a>

## FAsyncBufferedFileReaderWindows::ShrinkBuffers

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 613 · function

```
void FAsyncBufferedFileReaderWindows::ShrinkBuffers()
```

AST · строки 613–646

```
615 Если (IsValid())
617   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ShrinkBuffers)
619   Вызывает TRACE_PLATFORMFILE_BEGIN_REOPEN(Handle)
620   Объявляет — HANDLE NewFileHandle = ReOpenFile(Handle, DesiredAccess, ShareMode, Flags);
621   Вызывает TRACE_PLATFORMFILE_END_REOPEN(NewFileHandle)
622   Если (NewFileHandle == INVALID_HANDLE_VALUE)
626     Завершает вызов без значения
629   Вызывает TRACE_PLATFORMFILE_BEGIN_CLOSE(Handle)
630   Объявляет — BOOL CloseResult = CloseHandle(Handle);
631   Ветка препроцессора — #if PLATFORMFILETRACE_ENABLED
632     Если (CloseResult)
634       Вызывает TRACE_PLATFORMFILE_END_CLOSE(Handle)
636     Иначе
638       Вызывает TRACE_PLATFORMFILE_FAIL_CLOSE(Handle)
640     Ветка препроцессора — #else
641       Операция — (void)CloseResult
643   Записывает в Handle значение NewFileHandle
644   Вызывает check(IsValid())
```

<a id="sym-1204847"></a>

## FFileHandleWindows::UpdatedNonOverlappedPos

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 675 · function

```
bool FFileHandleWindows::UpdatedNonOverlappedPos()
```

AST · строки 675–680

```
677 Объявляет — LARGE_INTEGER LI;
678 Записывает в LI.QuadPart значение FilePos
679 Возвращает SetFilePointer(FileHandle, LI.LowPart, &LI.HighPart, FILE_BEGIN) != INVALID_SET_FILE_POINTER
```

<a id="sym-1204848"></a>

## FFileHandleWindows::UpdateFileSize

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 682 · function

```
void FFileHandleWindows::UpdateFileSize()
```

AST · строки 682–699

```
684 Объявляет — LARGE_INTEGER LI;
685 Объявляет — BOOL Success = GetFileSizeEx(FileHandle, &LI);
686 Если (Success)
688   Записывает в FileSize значение LI.QuadPart
690 Иначе
695   Записывает в FileSize значение -1
697   Вызывает UE_LOGF(LogTemp, Warning, "GetFileSizeEx: Failed to get file size for handle!")
```

<a id="sym-1204849"></a>

## FFileHandleWindows::FFileHandleWindows

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 702 · function

```
FFileHandleWindows::FFileHandleWindows(HANDLE InFileHandle,uint32 InDesiredAccess,uint32 InShareMode,uint32 InFlags)
```

AST · строки 702–715

```
703 Инициализирует — : FileHandle(InFileHandle) , FilePos(0) , FileSize(0) , DesiredAccess(InDesiredAccess) , ShareMode(InShareMode) , Flags(InFlags)
710 Если (IsValid())
712   Вызывает UpdateFileSize()
714 Вызывает FMemory::Memzero(&OverlappedIO, sizeof(OVERLAPPED))
```

<a id="sym-1204850"></a>

## FFileHandleWindows::~FFileHandleWindows

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 716 · function

```
FFileHandleWindows::~FFileHandleWindows()
```

AST · строки 716–733

```
718 Вызывает TRACE_PLATFORMFILE_BEGIN_CLOSE(FileHandle)
719 Объявляет — BOOL CloseResult = CloseHandle(FileHandle);
720 Ветка препроцессора — #if PLATFORMFILETRACE_ENABLED
721   Если (CloseResult)
723     Вызывает TRACE_PLATFORMFILE_END_CLOSE(FileHandle)
725   Иначе
727     Вызывает TRACE_PLATFORMFILE_FAIL_CLOSE(FileHandle)
729   Ветка препроцессора — #else
730     Операция — (void)CloseResult
732 Записывает в FileHandle значение NULL
```

<a id="sym-1204851"></a>

## FFileHandleWindows::IsValid

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 734 · function

```
bool FFileHandleWindows::IsValid() const
```

AST · строки 734–737

```
736 Возвращает FileHandle != NULL && FileHandle != INVALID_HANDLE_VALUE && FileSize != -1
```

<a id="sym-1204852"></a>

## FFileHandleWindows::Tell

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 738 · function

```
int64 FFileHandleWindows::Tell(void)
```

AST · строки 738–742

```
740 Вызывает check(IsValid())
741 Возвращает FilePos
```

<a id="sym-1204853"></a>

## FFileHandleWindows::Size

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 743 · function

```
int64 FFileHandleWindows::Size()
```

AST · строки 743–747

```
745 Вызывает check(IsValid())
746 Возвращает FileSize
```

<a id="sym-1204854"></a>

## FFileHandleWindows::Seek

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 748 · function

```
bool FFileHandleWindows::Seek(int64 NewPosition)
```

AST · строки 748–756

```
750 Вызывает check(IsValid())
751 Вызывает check(NewPosition >= 0)
753 Записывает в FilePos значение NewPosition
754 Вызывает UE::WindowsPlatformFile::Private::UpdateOverlappedPos(OverlappedIO, FilePos)
755 Возвращает true
```

<a id="sym-1204855"></a>

## FFileHandleWindows::SeekFromEnd

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 757 · function

```
bool FFileHandleWindows::SeekFromEnd(int64 NewPositionRelativeToEnd=0)
```

AST · строки 757–764

```
759 Вызывает check(IsValid())
760 Вызывает check(NewPositionRelativeToEnd <= 0)
763 Возвращает Seek(FileSize + NewPositionRelativeToEnd)
```

<a id="sym-1204856"></a>

## FFileHandleWindows::Read

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 765 · function

```
bool FFileHandleWindows::Read(uint8 * Destination,int64 BytesToRead)
```

AST · строки 765–824

```
767 Вызывает check(IsValid())
769 Вызывает TRACE_PLATFORMFILE_BEGIN_READ(&OverlappedIO, FileHandle, FilePos, BytesToRead)
771 Объявляет — int64 TotalNumRead = 0;
772 Объявляет — bool bAtEndOfFile = FilePos >= FileSize;
773 Если (bAtEndOfFile)
775   Возвращает false
778 Тело цикла — do
780   Объявляет — uint32 BytesToRead32 = (uint32)FMath::Min<int64>(BytesToRead, FWindowsPlatformMisc::IsWine() ? int64(0x7ffff000) : int64(UINT32_MAX));
781   Объявляет — uint32 NumRead = 0;
783   Если (!ReadFile(FileHandle, Destination, BytesToRead32, (::DWORD*)&NumRead, &OverlappedIO))
785     Объявляет — uint32 ErrorCode = GetLastError();
786     Если (ErrorCode != ERROR_IO_PENDING)
789       Вызывает TRACE_PLATFORMFILE_END_READ(&OverlappedIO, 0)
790       Возвращает false
793     Записывает в NumRead значение 0
794     Если (!GetOverlappedResult(FileHandle, &OverlappedIO, (::DWORD*)&NumRead, true))
797       Вызывает TRACE_PLATFORMFILE_END_READ(&OverlappedIO, 0)
798       Возвращает false
802   Обновляет BytesToRead операцией -= с NumRead
803   Обновляет TotalNumRead операцией += с NumRead
804   Обновляет Destination операцией += с NumRead
806   Обновляет FilePos операцией += с NumRead
807   Записывает в bAtEndOfFile значение FilePos >= FileSize
808   Вызывает UE::WindowsPlatformFile::Private::UpdateOverlappedPos(OverlappedIO, FilePos)
810   Если (NumRead == 0 && BytesToRead32 != 0)
817     Вызывает SetLastError(ERROR_CAN_NOT_COMPLETE)
818     Вызывает TRACE_PLATFORMFILE_END_READ(&OverlappedIO, TotalNumRead)
819     Возвращает false
778 Условие продолжения — (BytesToRead > 0 && !bAtEndOfFile)
822 Вызывает TRACE_PLATFORMFILE_END_READ(&OverlappedIO, TotalNumRead)
823 Возвращает true
```

<a id="sym-1204857"></a>

## FFileHandleWindows::ReadAt

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 825 · function

```
bool FFileHandleWindows::ReadAt(uint8 * Destination,int64 BytesToRead,int64 Offset)
```

AST · строки 825–877

```
827 Вызывает check(IsValid())
829 Если (BytesToRead < 0 || Offset < 0 || (BytesToRead + Offset) > FileSize)
831   Возвращает false
834 Если (BytesToRead == 0)
836   Возвращает true
839 Объявляет — OVERLAPPED LocalOverlappedIO;
840 Вызывает FMemory::Memzero(&LocalOverlappedIO, sizeof(OVERLAPPED))
842 Вызывает TRACE_PLATFORMFILE_BEGIN_READ(&LocalOverlappedIO, FileHandle, Offset, BytesToRead)
843 Объявляет — int64 TotalNumRead = 0;
844 Тело цикла — do
846   Объявляет — uint32 BytesToRead32 = (uint32)FMath::Min<int64>(BytesToRead, FWindowsPlatformMisc::IsWine() ? int64(0x7ffff000) : int64(UINT32_MAX));
848   Объявляет — uint32 NumRead = 0;
850   Вызывает UE::WindowsPlatformFile::Private::UpdateOverlappedPos(LocalOverlappedIO, Offset)
852   Если (!ReadFile(FileHandle, Destination, BytesToRead32, (::DWORD*)&NumRead, &LocalOverlappedIO))
854     Вызывает TRACE_PLATFORMFILE_END_READ(&LocalOverlappedIO, TotalNumRead)
855     Возвращает false
858   Обновляет BytesToRead операцией -= с NumRead
859   Обновляет TotalNumRead операцией += с NumRead
860   Обновляет Destination операцией += с NumRead
862   Если (NumRead == 0)
869     Вызывает SetLastError(ERROR_CAN_NOT_COMPLETE)
870     Вызывает TRACE_PLATFORMFILE_END_READ(&OverlappedIO, TotalNumRead)
871     Возвращает false
844 Условие продолжения — (BytesToRead > 0)
875 Вызывает TRACE_PLATFORMFILE_END_READ(&LocalOverlappedIO, TotalNumRead)
876 Возвращает true
```

<a id="sym-1204858"></a>

## FFileHandleWindows::Write

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 878 · function

```
bool FFileHandleWindows::Write(const uint8 * Source,int64 BytesToWrite)
```

AST · строки 878–932

```
880 Вызывает check(IsValid())
882 Вызывает TRACE_PLATFORMFILE_BEGIN_WRITE(this, FileHandle, FilePos, BytesToWrite)
884 Объявляет — int64 TotalNumWritten = 0;
885 Тело цикла — do
887   Объявляет — uint32 BytesToWrite32 = (uint32)FMath::Min<int64>(BytesToWrite, FWindowsPlatformMisc::IsWine() ? int64(0x7ffff000) : int64(UINT32_MAX));
888   Объявляет — uint32 NumWritten = 0;
890   Если (!WriteFile(FileHandle, Source, BytesToWrite32, (::DWORD*)&NumWritten, &OverlappedIO))
892     Объявляет — uint32 ErrorCode = GetLastError();
893     Если (ErrorCode != ERROR_IO_PENDING)
896       Вызывает TRACE_PLATFORMFILE_END_WRITE(this, 0)
897       Возвращает false
900     Записывает в NumWritten значение 0
901     Если (!GetOverlappedResult(FileHandle, &OverlappedIO, (::DWORD*)&NumWritten, true))
904       Вызывает TRACE_PLATFORMFILE_END_WRITE(this, 0)
905       Возвращает false
909   Обновляет BytesToWrite операцией -= с NumWritten
910   Обновляет Source операцией += с NumWritten
911   Обновляет TotalNumWritten операцией += с NumWritten
913   Обновляет FilePos операцией += с NumWritten
914   Вызывает UE::WindowsPlatformFile::Private::UpdateOverlappedPos(OverlappedIO, FilePos)
915   Записывает в FileSize значение FMath::Max(FilePos, FileSize)
917   Если (NumWritten == 0 && BytesToWrite32 != 0)
924     Вызывает SetLastError(ERROR_CAN_NOT_COMPLETE)
925     Вызывает TRACE_PLATFORMFILE_END_WRITE(this, TotalNumWritten)
926     Возвращает false
885 Условие продолжения — (BytesToWrite > 0)
930 Вызывает TRACE_PLATFORMFILE_END_WRITE(this, TotalNumWritten)
931 Возвращает true
```

<a id="sym-1204859"></a>

## FFileHandleWindows::Flush

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 933 · function

```
bool FFileHandleWindows::Flush(const bool bFullFlush=false)
```

AST · строки 933–937

```
935 Вызывает check(IsValid())
936 Возвращает FlushFileBuffers(FileHandle) != 0
```

<a id="sym-1204860"></a>

## FFileHandleWindows::Truncate

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 938 · function

```
bool FFileHandleWindows::Truncate(int64 NewSize)
```

AST · строки 938–949

```
941 Вызывает check(IsValid())
942 Если (Seek(NewSize) && UpdatedNonOverlappedPos() && SetEndOfFile(FileHandle) != 0)
944   Вызывает UpdateFileSize()
945   Вызывает check(IsValid())
946   Возвращает true
948 Возвращает false
```

<a id="sym-1204861"></a>

## FFileHandleWindows::ShrinkBuffers

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 950 · function

```
void FFileHandleWindows::ShrinkBuffers()
```

AST · строки 950–981

```
952 Если (IsValid())
954   Вызывает TRACE_PLATFORMFILE_BEGIN_REOPEN(FileHandle)
955   Объявляет — HANDLE NewFileHandle = ReOpenFile(FileHandle, DesiredAccess, ShareMode, Flags);
956   Вызывает TRACE_PLATFORMFILE_END_REOPEN(NewFileHandle)
957   Если (NewFileHandle == INVALID_HANDLE_VALUE)
961     Завершает вызов без значения
964   Вызывает TRACE_PLATFORMFILE_BEGIN_CLOSE(FileHandle)
965   Объявляет — BOOL CloseResult = CloseHandle(FileHandle);
966   Ветка препроцессора — #if PLATFORMFILETRACE_ENABLED
967     Если (CloseResult)
969       Вызывает TRACE_PLATFORMFILE_END_CLOSE(FileHandle)
971     Иначе
973       Вызывает TRACE_PLATFORMFILE_FAIL_CLOSE(FileHandle)
975     Ветка препроцессора — #else
976       Операция — (void)CloseResult
978   Записывает в FileHandle значение NewFileHandle
979   Вызывает check(IsValid())
```

<a id="sym-1204862"></a>

## FMappedFileRegionWindows::FMappedFileRegionWindows

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 990 · function

```
FMappedFileRegionWindows::FMappedFileRegionWindows(const uint8 * InMappedPtr,const uint8 * InAlignedMappedPtr,size_t InMappedSize,size_t InAlignedMappedSize,const FString & InDebugFilename,size_t InDebugOffsetRelativeToFile,class FMappedFileHandleWindows * InParent)
```

AST · строки 990–996

```
991 Инициализирует — : IMappedFileRegion(InMappedPtr, InMappedSize, InDebugFilename, InDebugOffsetRelativeToFile) , Parent(InParent) , AlignedMappedPtr(InAlignedMappedPtr) , AlignedMappedSize(InAlignedMappedSize)
995 Пустое тело функции.
```

<a id="sym-1204863"></a>

## FMappedFileRegionWindows::~FMappedFileRegionWindows

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 998 · prototype

```
FMappedFileRegionWindows::~FMappedFileRegionWindows()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204869)

<a id="sym-1204864"></a>

## FMappedFileRegionWindows::PreloadHint

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1000 · function

```
void FMappedFileRegionWindows::PreloadHint(int64 PreloadOffset=0,int64 BytesToPreload=MAX_int64)
```

AST · строки 1000–1017

```
1002 Если (PreloadOffset < GetMappedSize())
1004   Объявляет — SIZE_T PageSize = FWindowsPlatformMemory::GetConstants().PageSize;
1005   Объявляет — int64 SizeAfterOffset = GetMappedSize() - PreloadOffset;
1006   Объявляет — int64 PreloadSize = FMath::Min(SizeAfterOffset, BytesToPreload);
1008   Цикл — for (const uint8* It = GetMappedPtr() + PreloadOffset, *End = It + PreloadSize; It < End; It += PageSize)
1010     Объявляет — volatile uint8 Foo = *It;
```

<a id="sym-1204865"></a>

## FMappedFileHandleWindows::FMappedFileHandleWindows

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1027 · function

```
FMappedFileHandleWindows::FMappedFileHandleWindows(HANDLE InHandle,HANDLE InMappingHandle,int64 Size,const TCHAR * InDebugFilename)
```

AST · строки 1027–1036

```
1028 Инициализирует — : IMappedFileHandle(Size) , Handle(InHandle) , MappingHandle(InMappingHandle) , DebugFilename(InDebugFilename) , NumOutstandingRegions(0)
1034 Вызывает check(Size >= 0)
1035 Вызывает check(Handle != INVALID_HANDLE_VALUE)
```

<a id="sym-1204866"></a>

## FMappedFileHandleWindows::~FMappedFileHandleWindows

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1037 · function

```
FMappedFileHandleWindows::~FMappedFileHandleWindows()
```

AST · строки 1037–1061

```
1040 Ветка препроцессора — #if UE_BUILD_SHIPPING
1041   Вызывает UE_CLOGF(NumOutstandingRegions.load(std::memory_order_relaxed), LogHAL, Error, "Cleaning mapped file with alive mapped regions: %ls", *DebugFilename)
1042   Ветка препроцессора — #else
1043     Вызывает UE_CLOGF(NumOutstandingRegions.load(std::memory_order_relaxed), LogHAL, Fatal, "Cleaning mapped file with alive mapped regions: %ls", *DebugFilename)
1046 Вызывает CloseHandle(MappingHandle)
1047 Вызывает TRACE_PLATFORMFILE_BEGIN_CLOSE(Handle)
1048 Объявляет — BOOL CloseResult = CloseHandle(Handle);
1049 Ветка препроцессора — #if PLATFORMFILETRACE_ENABLED
1050   Если (CloseResult)
1052     Вызывает TRACE_PLATFORMFILE_END_CLOSE(Handle)
1054   Иначе
1056     Вызывает TRACE_PLATFORMFILE_FAIL_CLOSE(Handle)
1058   Ветка препроцессора — #else
1059     Операция — (void)CloseResult
```

<a id="sym-1204867"></a>

## FMappedFileHandleWindows::MapRegion

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1062 · function

```
IMappedFileRegion * FMappedFileHandleWindows::MapRegion(int64 Offset=0,int64 BytesToMap=MAX_int64,FFileMappingFlags Flags=EMappedFileFlags::ENone)
```

AST · строки 1062–1090

```
1064 Вызывает check(Offset < GetFileSize())
1065 Записывает в BytesToMap значение FMath::Min<int64>(BytesToMap, GetFileSize() - Offset)
1066 Вызывает check(BytesToMap > 0)
1068 Объявляет — DWORD OpenMappingAccess = FILE_MAP_READ;
1069 Если (EnumHasAnyFlags(Flags.Flags, EMappedFileFlags::EFileWritable))
1071   Обновляет OpenMappingAccess операцией |= с FILE_MAP_WRITE
1074 Объявляет — SIZE_T VirtualMemoryGranularity = FWindowsPlatformMemory::GetConstants().OsAllocationGranularity;
1075 Объявляет — int64 AlignedOffset = AlignDown(Offset, VirtualMemoryGranularity);
1076 Объявляет — int64 AlignedSize = Align(BytesToMap + Offset - AlignedOffset, VirtualMemoryGranularity);
1078 Объявляет — ULARGE_INTEGER LI;
1079 Записывает в LI.QuadPart значение AlignedOffset
1081 Объявляет — const uint8* AlignedMapPtr = (const uint8*)MapViewOfFile(MappingHandle, OpenMappingAccess, LI.HighPart, LI.LowPart, AlignedSize + AlignedOffset > GetFileSize() ? 0 : AlignedSize);
1082 Если (!AlignedMapPtr)
1084   Возвращает nullptr
1086 Объявляет — const uint8* MapPtr = AlignedMapPtr + Offset - AlignedOffset;
1087 Объявляет — FMappedFileRegionWindows* Result = new FMappedFileRegionWindows(MapPtr, AlignedMapPtr, BytesToMap, AlignedSize, DebugFilename, Offset, this);
1088 Вызывает NumOutstandingRegions.fetch_add(1, std::memory_order_relaxed)
1089 Возвращает Result
```

<a id="sym-1204868"></a>

## FMappedFileHandleWindows::UnMap

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1092 · function

```
void FMappedFileHandleWindows::UnMap(FMappedFileRegionWindows * Region)
```

AST · строки 1092–1096

```
1094 Объявляет — int32 OldNumOutstandingRegions = NumOutstandingRegions.fetch_sub(1, std::memory_order_relaxed);
1095 Вызывает check(OldNumOutstandingRegions > 0)
```

<a id="sym-1204869"></a>

## FMappedFileRegionWindows::~FMappedFileRegionWindows

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1099 · function

```
FMappedFileRegionWindows::~FMappedFileRegionWindows()
```

AST · строки 1099–1103

```
1101 Вызывает UnmapViewOfFile((LPVOID)AlignedMappedPtr)
1102 Вызывает Parent->UnMap(this)
```

<a id="sym-1204870"></a>

## FWindowsPlatformFile::NormalizeWindowsPath

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1105 · function

```
void FWindowsPlatformFile::NormalizeWindowsPath(FStringBuilderBase & Path,bool bIsFilename)
```

AST · строки 1105–1147

```
1107 Вызывает FPathViews::ToAbsolutePathInline(Path)
1110 Если (!bIsFilename)
1112   Вызывает FPathViews::NormalizeDirectoryName(Path)
1116 Объявляет — const bool bIsUNCPath = Path.ToView().StartsWith(TEXTVIEW("//"));
1118 Вызывает FPathViews::RemoveDuplicateSlashes(Path)
1120 Если (bIsUNCPath)
1123   Вызывает Path.Prepend(TEXTVIEW("/"))
1127 Перебор — for (TCHAR& Char : TArrayView<TCHAR>(Path.GetData(), Path.Len()))
1129   Если (Char == TEXT('/'))
1131     Записывает в Char значение TEXT('\\')
1136 Если (Path.Len() >= MAX_PATH)
1138   Если (bIsUNCPath)
1140     Вызывает Path.ReplaceAt(0, 1, TEXTVIEW("\\\\?\\UNC"))
1142   Иначе
1144     Вызывает Path.Prepend(TEXTVIEW("\\\\?\\"))
```

<a id="sym-1204871"></a>

## FWindowsPlatformFile::FNormalizedFilename::FNormalizedFilename

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1149 · function

```
FWindowsPlatformFile::FNormalizedFilename::FNormalizedFilename(const TCHAR * Filename)
```

Границы Ctags · строки 1149–1153

```
1151 Вызывает Append(Filename)
1152 Вызывает NormalizeWindowsPath(*this, /* bIsFilename */ true)
```

<a id="sym-1204872"></a>

## FWindowsPlatformFile::FNormalizedFilename::FNormalizedFilename

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1155 · function

```
FWindowsPlatformFile::FNormalizedFilename::FNormalizedFilename(FStringView Filename)
```

Границы Ctags · строки 1155–1159

```
1157 Вызывает Append(Filename)
1158 Вызывает NormalizeWindowsPath(*this, /* bIsFilename */ true)
```

<a id="sym-1204873"></a>

## FWindowsPlatformFile::FNormalizedFilename::FNormalizedFilename

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1161 · function

```
FWindowsPlatformFile::FNormalizedFilename::FNormalizedFilename(FStringView Dir,FStringView Filename)
```

Границы Ctags · строки 1161–1166

```
1163 Вызывает Append(Dir)
1164 Вызывает FPathViews::Append(*this, Filename)
1165 Вызывает NormalizeWindowsPath(*this, /* bIsFilename */ true)
```

<a id="sym-1204874"></a>

## FWindowsPlatformFile::FNormalizedDirectory::FNormalizedDirectory

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1168 · function

```
FWindowsPlatformFile::FNormalizedDirectory::FNormalizedDirectory(const TCHAR * Directory)
```

Границы Ctags · строки 1168–1172

```
1170 Вызывает Append(Directory)
1171 Вызывает NormalizeWindowsPath(*this, /* bIsFilename */ false)
```

<a id="sym-1204875"></a>

## FWindowsPlatformFile::FileExists

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1174 · function

```
bool FWindowsPlatformFile::FileExists(const TCHAR * Filename)
```

AST · строки 1174–1182

```
1176 Объявляет — uint32 Result = GetFileAttributesW(*FNormalizedFilename(Filename));
1177 Если (Result != 0xFFFFFFFF && !(Result & FILE_ATTRIBUTE_DIRECTORY))
1179   Возвращает true
1181 Возвращает false
```

<a id="sym-1204876"></a>

## FWindowsPlatformFile::FileSize

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1184 · function

```
int64 FWindowsPlatformFile::FileSize(const TCHAR * Filename)
```

AST · строки 1184–1198

```
1186 Объявляет — WIN32_FILE_ATTRIBUTE_DATA Info;
1187 Если (!!GetFileAttributesExW(*FNormalizedFilename(Filename), GetFileExInfoStandard, &Info))
1189   Если ((Info.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY) == 0)
1191     Объявляет — LARGE_INTEGER li;
1192     Записывает в li.HighPart значение Info.nFileSizeHigh
1193     Записывает в li.LowPart значение Info.nFileSizeLow
1194     Возвращает li.QuadPart
1197 Возвращает -1
```

<a id="sym-1204877"></a>

## FWindowsPlatformFile::DeleteFile

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1200 · function

```
bool FWindowsPlatformFile::DeleteFile(const TCHAR * Filename)
```

AST · строки 1200–1204

```
1202 Объявляет — FNormalizedFilename NormalizedFilename(Filename);
1203 Возвращает !!DeleteFileW(*NormalizedFilename)
```

<a id="sym-1204878"></a>

## FWindowsPlatformFile::IsReadOnly

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1206 · function

```
bool FWindowsPlatformFile::IsReadOnly(const TCHAR * Filename)
```

AST · строки 1206–1214

```
1208 Объявляет — uint32 Result = GetFileAttributesW(*FNormalizedFilename(Filename));
1209 Если (Result != 0xFFFFFFFF)
1211   Возвращает !!(Result & FILE_ATTRIBUTE_READONLY)
1213 Возвращает false
```

<a id="sym-1204879"></a>

## FWindowsPlatformFile::MoveFile

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1216 · function

```
bool FWindowsPlatformFile::MoveFile(const TCHAR * To,const TCHAR * From)
```

AST · строки 1216–1219

```
1218 Возвращает !!MoveFileW(*FNormalizedFilename(From), *FNormalizedFilename(To))
```

<a id="sym-1204880"></a>

## FWindowsPlatformFile::SetReadOnly

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1221 · function

```
bool FWindowsPlatformFile::SetReadOnly(const TCHAR * Filename,bool bNewReadOnlyValue)
```

AST · строки 1221–1224

```
1223 Возвращает !!SetFileAttributesW(*FNormalizedFilename(Filename), bNewReadOnlyValue ? FILE_ATTRIBUTE_READONLY : FILE_ATTRIBUTE_NORMAL)
```

<a id="sym-1204881"></a>

## FWindowsPlatformFile::GetTimeStamp

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1226 · function

```
FDateTime FWindowsPlatformFile::GetTimeStamp(const TCHAR * Filename)
```

AST · строки 1226–1235

```
1228 Объявляет — WIN32_FILE_ATTRIBUTE_DATA Info;
1229 Если (GetFileAttributesExW(*FNormalizedFilename(Filename), GetFileExInfoStandard, &Info))
1231   Возвращает UE::WindowsPlatformFile::Private::WindowsFileTimeToUEDateTime(Info.ftLastWriteTime)
1234 Возвращает FDateTime::MinValue()
```

<a id="sym-1204882"></a>

## FWindowsPlatformFile::SetTimeStamp

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1237 · function

```
void FWindowsPlatformFile::SetTimeStamp(const TCHAR * Filename,FDateTime DateTime)
```

AST · строки 1237–1269

```
1239 Вызывает TRACE_PLATFORMFILE_BEGIN_OPEN(Filename)
1240 Объявляет — HANDLE Handle = CreateFileW(*FNormalizedFilename(Filename), FILE_WRITE_ATTRIBUTES, FILE_SHARE_READ, nullptr, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OVERLAPPED, nullptr);
1241 Если (Handle != INVALID_HANDLE_VALUE)
1243   Вызывает TRACE_PLATFORMFILE_END_OPEN(Handle)
1244   Объявляет — const FILETIME ModificationFileTime = UE::WindowsPlatformFile::Private::UEDateTimeToWindowsFileTime(DateTime);
1245   Вызывает SetFileTime(Handle, nullptr, nullptr, &ModificationFileTime)
1246   Вызывает TRACE_PLATFORMFILE_BEGIN_CLOSE(Handle)
1247   Ветка препроцессора — #if PLATFORMFILETRACE_ENABLED
1249     Объявляет — uint64 SavedHandle = uint64(Handle);
1251   Объявляет — BOOL CloseResult = CloseHandle(Handle);
1252   Ветка препроцессора — #if PLATFORMFILETRACE_ENABLED
1253     Если (CloseResult)
1255       Вызывает TRACE_PLATFORMFILE_END_CLOSE(SavedHandle)
1257     Иначе
1259       Вызывает TRACE_PLATFORMFILE_FAIL_CLOSE(SavedHandle)
1261     Ветка препроцессора — #else
1262       Операция — (void)CloseResult
1265 Иначе
1267   Вызывает TRACE_PLATFORMFILE_FAIL_OPEN(Filename)
```

<a id="sym-1204883"></a>

## FWindowsPlatformFile::GetAccessTimeStamp

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1271 · function

```
FDateTime FWindowsPlatformFile::GetAccessTimeStamp(const TCHAR * Filename)
```

AST · строки 1271–1280

```
1273 Объявляет — WIN32_FILE_ATTRIBUTE_DATA Info;
1274 Если (GetFileAttributesExW(*FNormalizedFilename(Filename), GetFileExInfoStandard, &Info))
1276   Возвращает UE::WindowsPlatformFile::Private::WindowsFileTimeToUEDateTime(Info.ftLastAccessTime)
1279 Возвращает FDateTime::MinValue()
```

<a id="sym-1204884"></a>

## FWindowsPlatformFile::GetFilenameOnDisk

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1282 · function

```
FString FWindowsPlatformFile::GetFilenameOnDisk(const TCHAR * Filename)
```

AST с фрагментами · строки 1282–1436

```
1284 Объявляет — auto ConvertToUnrealPathInline = [](FString& Path) { // Remove the Windows device path prefix. if (Path.StartsWith(TEXT("\\\\?\\UNC\\"), ESearchCase::CaseSensitive)) { Path.RemoveAt(2, 6); // remove ?\UNC\ to convert \\?\UNC\Path\... to \\Path\... } else { Path.RemoveFromStart(TEXT("\\\\?\\"), ESearchCase::CaseSensitive); } // Convert the result back into an UnrealPath (\\ -> /) Path.ReplaceCharInline(TEXT('\\'), TEXT('/'), ESearchCase::CaseSensitive); };
1300 Объявляет — FString Result = *FNormalizedFilename(Filename);
1301 Объявляет — FString NormalizedInputPath = Result;
1302 Вызывает ConvertToUnrealPathInline(NormalizedInputPath)
1304 Вызывает TRACE_PLATFORMFILE_BEGIN_OPEN(Filename)
1305 Объявляет — HANDLE hFile = CreateFile(*Result, FILE_READ_ATTRIBUTES, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, NULL, OPEN_EXISTING, FILE_FLAG_BACKUP_SEMANTICS, // Required for opening a directory, which Filename might be NULL);
1311 Если (hFile == INVALID_HANDLE_VALUE)
1313   Вызывает TRACE_PLATFORMFILE_FAIL_OPEN(Filename)
1314   Возвращает NormalizedInputPath
1316 Вызывает TRACE_PLATFORMFILE_END_OPEN(hFile)
1317 Операция — ON_SCOPE_EXIT { TRACE_PLATFORMFILE_BEGIN_CLOSE(hFile)
1320 Ветка препроцессора — #if PLATFORMFILETRACE_ENABLED
1322   Объявляет — uint64 SavedHFile = uint64(hFile);
1324 Объявляет — BOOL CloseResult = CloseHandle(hFile);
1325 Ветка препроцессора — #if PLATFORMFILETRACE_ENABLED
1326   Если (CloseResult)
1328     Вызывает TRACE_PLATFORMFILE_END_CLOSE(SavedHFile)
1330   Иначе
1332     Вызывает TRACE_PLATFORMFILE_FAIL_CLOSE(SavedHFile)
1334   Ветка препроцессора — #else
1335     Операция — (void)CloseResult
```

<a id="sym-1204885"></a>

## FWindowsPlatformFile::GetFilenameOnDisk::__anon8e5309f50302

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1285 · function

```
FWindowsPlatformFile::GetFilenameOnDisk::__anon8e5309f50302(FString& Path)
```

Лямбда AST · строки 1285–1298

```
1284 Захват лямбды — []
1287 Если (Path.StartsWith(TEXT("\\\\?\\UNC\\"), ESearchCase::CaseSensitive))
1289   Вызывает Path.RemoveAt(2, 6)
1291 Иначе
1293   Вызывает Path.RemoveFromStart(TEXT("\\\\?\\"), ESearchCase::CaseSensitive)
1297 Вызывает Path.ReplaceCharInline(TEXT('\\'), TEXT('/'), ESearchCase::CaseSensitive)
```

<a id="sym-1204886"></a>

## FWindowsPlatformFile::GetFilenameOnDisk::__anon8e5309f50402

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1373 · function

```
FWindowsPlatformFile::GetFilenameOnDisk::__anon8e5309f50402(FStringView Component)
```

Лямбда AST с фрагментами · строки 1373–1425

```
1372 Захват лямбды — [&AccumulatedFilename, &FileNameInfoTempBuffer, &Result]
1374 Обновляет AccumulatedFilename операцией /= с Component
1376 Если (Result.IsEmpty())
1378   Записывает в Result значение Component
1379   Если (Component.EndsWith(':'))
1381     Вызывает Result.ToUpperInline()
1383   Завершает вызов без значения
1386 Объявляет — HANDLE hFile = CreateFile( *AccumulatedFilename, FILE_READ_ATTRIBUTES, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, NULL, OPEN_EXISTING, FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS, // FILE_FLAG_OPEN_REPARSE_POINT prevents symlinks from being followed. FILE_FLAG_BACKUP_SEMANTICS is required for opening a directory, which AccumulatedFilename might be. NULL );
1394 Если (hFile == INVALID_HANDLE_VALUE)
1397   Обновляет Result операцией /= с Component
1398   Завершает вызов без значения
1400 Операция — ON_SCOPE_EXIT { CloseHandle(hFile); }
1405 Цикл — for (;;)
1407   Объявляет — FILE_NAME_INFO* BufferPtr = (FILE_NAME_INFO*)FileNameInfoTempBuffer.GetData();
1408   Объявляет — BOOL bResult = GetFileInformationByHandleEx(hFile, FileNameInfo, BufferPtr, (DWORD)FileNameInfoTempBuffer.Num());
1409   Если (bResult)
1411     Обновляет Result операцией /= с FPathViews::GetPathLeaf(MakeStringView(BufferPtr->FileName, BufferPtr->FileNameLength / sizeof(*BufferPtr->FileName)))
1412     Завершает вызов без значения
1416   Если (GetLastError() != ERROR_MORE_DATA)
1418     Обновляет Result операцией /= с Component
1419     Завершает вызов без значения
1423   Вызывает FileNameInfoTempBuffer.SetNumUninitialized(sizeof(FILE_NAME_INFO) + BufferPtr->FileNameLength)
```

<a id="sym-1204887"></a>

## FWindowsPlatformFile::IsSymlink

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1438 · function

```
ESymlinkResult FWindowsPlatformFile::IsSymlink(const TCHAR * Filename)
```

AST · строки 1438–1446

```
1440 Объявляет — const uint32 Result = GetFileAttributesW(Filename);
1441 Если (Result != 0xFFFFFFFF && (Result & FILE_ATTRIBUTE_REPARSE_POINT))
1443   Возвращает ESymlinkResult::Symlink
1445 Возвращает ESymlinkResult::NonSymlink
```

<a id="sym-1204888"></a>

## FWindowsPlatformFile::HasMarkOfTheWeb

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1448 · function

```
bool FWindowsPlatformFile::HasMarkOfTheWeb(FStringView Filename,FString * OutSourceURL)
```

AST · строки 1448–1471

```
1450 Объявляет — FNormalizedFilename StreamPath(Filename);
1451 Вызывает StreamPath.Append(FileConstants::ZoneIdentifierStreamSuffix)
1453 Объявляет — const uint32 ZoneId = GetPrivateProfileIntW(TEXT("ZoneTransfer"), TEXT("ZoneId"), -1 /* URLZONE_INVALID */, *StreamPath);
1454 Если (ZoneId != 2 /* URLZONE_TRUSTED */ && ZoneId != 3 /* URLZONE_INTERNET */ && ZoneId != 4 /* URLZONE_UNTRUSTED */)
1456   Возвращает false
1459 Если (OutSourceURL != nullptr)
1462   Объявляет — TCHAR HostUrl[2048];
1463   Объявляет — const int32 HostUrlLen = static_cast<int32>(GetPrivateProfileStringW(TEXT("ZoneTransfer"), TEXT("HostUrl"), nullptr, HostUrl, static_cast<DWORD>(GetNum(HostUrl)), *StreamPath));
1464   Если (0 < HostUrlLen && HostUrlLen <= GetNum(HostUrl))
1466     Записывает в *OutSourceURL значение FString::ConstructFromPtrSize(HostUrl, HostUrlLen)
1470 Возвращает true
```

<a id="sym-1204889"></a>

## FWindowsPlatformFile::SetMarkOfTheWeb

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1473 · function

```
bool FWindowsPlatformFile::SetMarkOfTheWeb(FStringView Filename,bool bNewStatus,const FString * InSourceURL)
```

AST · строки 1473–1497

```
1475 Объявляет — FNormalizedFilename StreamPath(Filename);
1476 Вызывает StreamPath.Append(FileConstants::ZoneIdentifierStreamSuffix)
1478 Если (!bNewStatus)
1480   Возвращает !!DeleteFileW(*StreamPath) || GetLastError() == ERROR_FILE_NOT_FOUND
1483 Если (!WritePrivateProfileStringW(TEXT("ZoneTransfer"), TEXT("ZoneId"), TEXT("3") /* URLZONE_INTERNET */, *StreamPath))
1485   Возвращает false
1488 Если (InSourceURL != nullptr)
1490   Если (!WritePrivateProfileStringW(TEXT("ZoneTransfer"), TEXT("HostUrl"), **InSourceURL, *StreamPath))
1492     Возвращает false
1496 Возвращает true
```

<a id="sym-1204890"></a>

## FWindowsPlatformFile::OpenAsyncRead

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1500 · function

```
IAsyncReadFileHandle * FWindowsPlatformFile::OpenAsyncRead(const TCHAR * Filename,bool bAllowWrite)
```

AST · строки 1500–1524

```
1502 Объявляет — uint32 Access = GENERIC_READ;
1503 Объявляет — uint32 WinFlags = FILE_SHARE_READ | (bAllowWrite ? FILE_SHARE_WRITE : 0) | GetFileShareDeleteFlagIfEnabled();
1504 Объявляет — uint32 Create = OPEN_EXISTING;
1507 Объявляет — FString NormalizedFilename = WindowsNormalizedFilename(Filename);
1508 Вызывает TRACE_PLATFORMFILE_BEGIN_OPEN(Filename)
1509 Объявляет — HANDLE Handle = CreateFileW(*NormalizedFilename, Access, WinFlags, NULL, Create, FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OVERLAPPED, NULL);
1510 Ветка препроцессора — #if PLATFORMFILETRACE_ENABLED
1511   Если (Handle != INVALID_HANDLE_VALUE)
1513     Вызывает TRACE_PLATFORMFILE_END_OPEN(Handle)
1515   Иначе
1517     Вызывает TRACE_PLATFORMFILE_FAIL_OPEN(Filename)
1522 Возвращает new FMicrosoftAsyncReadFileHandle(Handle, *NormalizedFilename)
```

<a id="sym-1204891"></a>

## FWindowsPlatformFile::OpenRead

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1527 · function

```
FFileOpenResult FWindowsPlatformFile::OpenRead(const TCHAR * Filename,EOpenReadFlags Flags)
```

AST с фрагментами · строки 1527–1575

```
1529 Объявляет — const uint32 Access = GENERIC_READ;
1530 Объявляет — const uint32 ShareFlags = FILE_SHARE_READ | GetFileShareDeleteFlagIfEnabled() | (EnumHasAnyFlags(Flags, EOpenReadFlags::AllowWrite) ? FILE_SHARE_WRITE : 0) | (EnumHasAnyFlags(Flags, EOpenReadFlags::AllowDelete) ? FILE_SHARE_DELETE : 0);
1533 Объявляет — const uint32 FlagsAndAttributes = (!EnumHasAnyFlags(Flags, EOpenReadFlags::NoBuffering) ? FILE_ATTRIBUTE_NORMAL : FILE_FLAG_NO_BUFFERING | // Disables OS caching of file data FILE_ATTRIBUTE_TEMPORARY);
1536 Объявляет — const uint32 Create = OPEN_EXISTING;
1538 Операция — #define USE_OVERLAPPED_IO (!IS_PROGRAM && !WITH_EDITOR) // Use straightforward synchronous I/O in cooker/editor
1540 Вызывает TRACE_PLATFORMFILE_BEGIN_OPEN(Filename)
1541 Ветка препроцессора — #if USE_OVERLAPPED_IO
1542   Объявляет — HANDLE Handle = CreateFileW(*FNormalizedFilename(Filename), Access, ShareFlags, NULL, Create, FlagsAndAttributes | FILE_FLAG_OVERLAPPED, NULL);
1543   Если (Handle != INVALID_HANDLE_VALUE)
1545     Вызывает TRACE_PLATFORMFILE_END_OPEN(Handle)
1546     Объявляет — FAsyncBufferedFileReaderWindows* FileHandle = new FAsyncBufferedFileReaderWindows(Handle, Access, ShareFlags, FlagsAndAttributes | FILE_FLAG_OVERLAPPED);
1547     Возвращает MakeValue(FileHandle)
1549   Ветка препроцессора — #else
1550     Объявляет — HANDLE Handle = CreateFileW(*FNormalizedFilename(Filename), Access, ShareFlags, NULL, Create, FlagsAndAttributes, NULL);
1551     Если (Handle != INVALID_HANDLE_VALUE)
1553       Вызывает TRACE_PLATFORMFILE_END_OPEN(Handle)
1555       Объявляет — FFileHandleWindows* FileHandle = new FFileHandleWindows(Handle, Access, ShareFlags, FlagsAndAttributes);
1559       Если (FileHandle->IsValid())
1561         Возвращает MakeValue(FileHandle)
1563       Иначе
1565         Операция — delete FileHandle
1566         Возвращает MakeError(TEXT("Failed to create FFileHandleWindows"))
1570 Операция — else { TRACE_PLATFORMFILE_FAIL_OPEN(Filename)
1573 Возвращает MakeError(TEXT("Failed to open file for reading"), FPlatformMisc::GetLastError())
```

<a id="sym-1204892"></a>

## FWindowsPlatformFile::OpenRead

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1577 · function

```
IFileHandle * FWindowsPlatformFile::OpenRead(const TCHAR * Filename,bool bAllowWrite)
```

AST · строки 1577–1586

```
1579 Объявляет — const EOpenReadFlags Flags = bAllowWrite ? EOpenReadFlags::AllowWrite : EOpenReadFlags::None;
1580 Объявляет — FFileOpenResult Result = OpenRead(Filename, Flags);
1581 Если (Result.HasError())
1583   Возвращает nullptr
1585 Возвращает Result.StealValue().Release()
```

<a id="sym-1204893"></a>

## FWindowsPlatformFile::OpenReadNoBuffering

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1588 · function

```
FFileOpenResult FWindowsPlatformFile::OpenReadNoBuffering(const TCHAR * Filename,EOpenReadFlags Flags)
```

AST · строки 1588–1625

```
1590 Объявляет — const uint32 Access = GENERIC_READ;
1591 Объявляет — const uint32 ShareFlags = FILE_SHARE_READ | GetFileShareDeleteFlagIfEnabled() | (EnumHasAnyFlags(Flags, EOpenReadFlags::AllowWrite) ? FILE_SHARE_WRITE : 0) | (EnumHasAnyFlags(Flags, EOpenReadFlags::AllowDelete) ? FILE_SHARE_DELETE : 0);
1594 Объявляет — const uint32 FlagsAndAttributes = FILE_FLAG_OVERLAPPED | (!EnumHasAnyFlags(Flags, EOpenReadFlags::NoBuffering) ? FILE_ATTRIBUTE_NORMAL : FILE_FLAG_NO_BUFFERING | // Disables OS caching of file data FILE_ATTRIBUTE_TEMPORARY);
1598 Объявляет — const uint32 Create = OPEN_EXISTING;
1600 Вызывает TRACE_PLATFORMFILE_BEGIN_OPEN(Filename)
1601 Объявляет — HANDLE Handle = CreateFileW(*FNormalizedFilename(Filename), Access, ShareFlags, NULL, Create, FlagsAndAttributes, NULL);
1602 Если (Handle != INVALID_HANDLE_VALUE)
1604   Вызывает TRACE_PLATFORMFILE_END_OPEN(Handle)
1606   Объявляет — FFileHandleWindows* FileHandle = new FFileHandleWindows(Handle, Access, ShareFlags, FlagsAndAttributes);
1610   Если (FileHandle->IsValid())
1612     Возвращает MakeValue(FileHandle)
1614   Иначе
1616     Операция — delete FileHandle
1617     Возвращает MakeError(TEXT("Failed to create FFileHandleWindows"))
1620 Иначе
1622   Вызывает TRACE_PLATFORMFILE_FAIL_OPEN(Filename)
1623   Возвращает MakeError(TEXT("Failed to open file for reading"), FPlatformMisc::GetLastError())
```

<a id="sym-1204894"></a>

## FWindowsPlatformFile::OpenReadNoBuffering

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1627 · function

```
IFileHandle * FWindowsPlatformFile::OpenReadNoBuffering(const TCHAR * Filename,bool bAllowWrite)
```

AST · строки 1627–1636

```
1629 Объявляет — const EOpenReadFlags Flags = bAllowWrite ? EOpenReadFlags::AllowWrite : EOpenReadFlags::None;
1630 Объявляет — FFileOpenResult Result = OpenReadNoBuffering(Filename, Flags);
1631 Если (Result.HasError())
1633   Возвращает nullptr
1635 Возвращает Result.StealValue().Release()
```

<a id="sym-1204895"></a>

## FWindowsPlatformFile::OpenWrite

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1638 · function

```
IFileHandle * FWindowsPlatformFile::OpenWrite(const TCHAR * Filename,bool bAppend,bool bAllowRead)
```

AST · строки 1638–1674

```
1640 Объявляет — uint32 Access = GENERIC_WRITE | (bAllowRead ? GENERIC_READ : 0);
1641 Объявляет — uint32 WinFlags = bAllowRead ? FILE_SHARE_READ : 0;
1642 Обновляет WinFlags операцией |= с GetFileShareDeleteFlagIfEnabled()
1644 Объявляет — uint32 Create = bAppend ? OPEN_ALWAYS : CREATE_ALWAYS;
1645 Вызывает TRACE_PLATFORMFILE_BEGIN_OPEN(Filename)
1646 Объявляет — HANDLE Handle = CreateFileW(*FNormalizedFilename(Filename), Access, WinFlags, NULL, Create, FILE_ATTRIBUTE_NORMAL, NULL);
1647 Если (Handle != INVALID_HANDLE_VALUE)
1649   Вызывает TRACE_PLATFORMFILE_END_OPEN(Handle)
1650   Объявляет — FFileHandleWindows* PlatformFileHandle = new FFileHandleWindows(Handle, Access, WinFlags, 0);
1654   Если (PlatformFileHandle->IsValid())
1656     Если (bAppend)
1658       Вызывает PlatformFileHandle->SeekFromEnd(0)
1660     Возвращает PlatformFileHandle
1662   Иначе
1664     Операция — delete PlatformFileHandle
1666     Возвращает nullptr
1669 Иначе
1671   Вызывает TRACE_PLATFORMFILE_FAIL_OPEN(Filename)
1672   Возвращает nullptr
```

<a id="sym-1204896"></a>

## FWindowsPlatformFile::OpenMappedEx

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1676 · function

```
FOpenMappedResult FWindowsPlatformFile::OpenMappedEx(const TCHAR * Filename,EOpenReadFlags OpenOptions,int64 MaximumSize)
```

AST · строки 1676–1690

```
1678 Объявляет — EOpenMappedFlags ActualOpenOptions = EOpenMappedFlags::None;
1679 Если (EnumHasAnyFlags(OpenOptions, EOpenReadFlags::AllowWrite))
1681   Обновляет ActualOpenOptions операцией |= с EOpenMappedFlags::OpenForWrite
1682   Обновляет ActualOpenOptions операцией |= с EOpenMappedFlags::AllowRead
1684 Если (EnumHasAnyFlags(OpenOptions, EOpenReadFlags::AllowDelete))
1686   Обновляет ActualOpenOptions операцией |= с EOpenMappedFlags::AllowDelete
1689 Возвращает OpenMappedEx2(Filename, ActualOpenOptions, MaximumSize)
```

<a id="sym-1204897"></a>

## FWindowsPlatformFile::OpenMappedEx2

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1692 · function

```
FOpenMappedResult FWindowsPlatformFile::OpenMappedEx2(const TCHAR * Filename,EOpenMappedFlags OpenOptions,int64 MaximumSize)
```

AST · строки 1692–1782

```
1694 Объявляет — uint32 Access = GENERIC_READ;
1695 Объявляет — uint32 WinFlags = FILE_SHARE_READ | (EnumHasAnyFlags(OpenOptions, EOpenMappedFlags::AllowWrite) ? FILE_SHARE_WRITE : 0) | (EnumHasAnyFlags(OpenOptions, EOpenMappedFlags::AllowDelete) ? FILE_SHARE_DELETE : 0) | GetFileShareDeleteFlagIfEnabled();
1699 Объявляет — uint32 Create = OPEN_EXISTING;
1700 Объявляет — DWORD Protect = PAGE_READONLY;
1702 Если (EnumHasAnyFlags(OpenOptions, EOpenMappedFlags::OpenForWrite))
1704   Записывает в Access значение GENERIC_READ | GENERIC_WRITE
1705   Записывает в WinFlags значение (EnumHasAnyFlags(OpenOptions, EOpenMappedFlags::AllowRead) ? FILE_SHARE_READ : 0) | (EnumHasAnyFlags(OpenOptions, EOpenMappedFlags::AllowDelete) ? FILE_SHARE_DELETE : 0) | GetFileShareDeleteFlagIfEnabled()
1709   Записывает в Create значение EnumHasAnyFlags(OpenOptions, EOpenMappedFlags::OpenExisting) ? OPEN_EXISTING : CREATE_ALWAYS
1710   Записывает в Protect значение PAGE_READWRITE
1712   Если (MaximumSize < 1)
1714     Если (EnumHasAnyFlags(OpenOptions, EOpenMappedFlags::OpenExisting))
1716       Объявляет — const int64 Size = FileSize(Filename);
1717       Если (Size < 1)
1719         Возвращает MakeError(TEXT("File size is 0 or the file does not exist and no maximum size provided."))
1722       Записывает в MaximumSize значение Size
1724     Иначе
1726       Возвращает MakeError(TEXT("No maximum size provided."))
1730 Иначе
1732   Объявляет — const int64 Size = FileSize(Filename);
1733   Если (Size < 1)
1735     Возвращает MakeError(TEXT("File size is 0 or the file does not exist"))
1738   Если (MaximumSize < 1 || MaximumSize > Size)
1740     Записывает в MaximumSize значение Size
1744 Объявляет — FNormalizedFilename NormalizedFilename = FNormalizedFilename(Filename);
1746 Вызывает TRACE_PLATFORMFILE_BEGIN_OPEN(Filename)
1747 Объявляет — HANDLE Handle = CreateFileW(*NormalizedFilename, Access, WinFlags, NULL, Create, FILE_ATTRIBUTE_NORMAL, NULL);
1748 Если (Handle != INVALID_HANDLE_VALUE)
1750   Вызывает TRACE_PLATFORMFILE_END_OPEN(Handle)
1752 Иначе
1754   Вызывает TRACE_PLATFORMFILE_FAIL_OPEN(Filename)
1755   Возвращает MakeError(FString::Printf(TEXT("Failed to open file '%s'"), *NormalizedFilename))
1758 Объявляет — HANDLE MappingHandle = CreateFileMapping(Handle, NULL, Protect, (DWORD)(MaximumSize >> 32), (DWORD)(MaximumSize), NULL);
1759 Если (MappingHandle == NULL)
1761   Вызывает TRACE_PLATFORMFILE_BEGIN_CLOSE(Handle)
1762   Ветка препроцессора — #if PLATFORMFILETRACE_ENABLED
1764     Объявляет — uint64 SavedHandle = uint64(Handle);
1766   Объявляет — BOOL CloseResult = CloseHandle(Handle);
1767   Ветка препроцессора — #if PLATFORMFILETRACE_ENABLED
1768     Если (CloseResult)
1770       Вызывает TRACE_PLATFORMFILE_END_CLOSE(SavedHandle)
1772     Иначе
1774       Вызывает TRACE_PLATFORMFILE_FAIL_CLOSE(SavedHandle)
1776     Ветка препроцессора — #else
1777       Операция — (void)CloseResult
1779   Возвращает MakeError(FString::Printf(TEXT("Failed to create file mapping for a file'%s'"), *NormalizedFilename))
1781 Возвращает MakeValue(new FMappedFileHandleWindows(Handle, MappingHandle, MaximumSize, Filename))
```

<a id="sym-1204898"></a>

## FWindowsPlatformFile::DirectoryExists

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1784 · function

```
bool FWindowsPlatformFile::DirectoryExists(const TCHAR * Directory)
```

AST · строки 1784–1794

```
1787 Объявляет — bool bExists = !FCString::Strlen(Directory);
1788 Если (!bExists)
1790   Объявляет — uint32 Result = GetFileAttributesW(*FNormalizedDirectory(Directory));
1791   Записывает в bExists значение (Result != 0xFFFFFFFF && (Result & FILE_ATTRIBUTE_DIRECTORY))
1793 Возвращает bExists
```

<a id="sym-1204899"></a>

## FWindowsPlatformFile::CreateDirectory

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1796 · function

```
bool FWindowsPlatformFile::CreateDirectory(const TCHAR * Directory)
```

AST · строки 1796–1799

```
1798 Возвращает CreateDirectoryW(*FNormalizedDirectory(Directory), NULL) || GetLastError() == ERROR_ALREADY_EXISTS
```

<a id="sym-1204900"></a>

## FWindowsPlatformFile::DeleteDirectory

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1801 · function

```
bool FWindowsPlatformFile::DeleteDirectory(const TCHAR * Directory)
```

AST · строки 1801–1811

```
1803 Вызывает RemoveDirectoryW(*FNormalizedDirectory(Directory))
1804 Объявляет — uint32 LastError = GetLastError();
1805 Объявляет — const bool bSucceeded = !DirectoryExists(Directory);
1806 Если (!bSucceeded)
1808   Вызывает SetLastError(LastError)
1810 Возвращает bSucceeded
```

<a id="sym-1204901"></a>

## FWindowsPlatformFile::GetStatData

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1813 · function

```
FFileStatData FWindowsPlatformFile::GetStatData(const TCHAR * FilenameOrDirectory)
```

AST · строки 1813–1840

```
1815 Объявляет — WIN32_FILE_ATTRIBUTE_DATA Info;
1816 Если (GetFileAttributesExW(*FNormalizedFilename(FilenameOrDirectory), GetFileExInfoStandard, &Info))
1818   Объявляет — const bool bIsDirectory = !!(Info.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY);
1820   Объявляет — int64 FileSize = -1;
1821   Если (!bIsDirectory)
1823     Объявляет — LARGE_INTEGER li;
1824     Записывает в li.HighPart значение Info.nFileSizeHigh
1825     Записывает в li.LowPart значение Info.nFileSizeLow
1826     Записывает в FileSize значение static_cast<int64>(li.QuadPart)
1829   Возвращает FFileStatData( UE::WindowsPlatformFile::Private::WindowsFileTimeToUEDateTime(Info.ftCreationTime), UE::WindowsPlatformFile::Private::WindowsFileTimeToUEDateTime(Info.ftLastAccessTime), UE::WindowsPlatformFile::Private::WindowsFileTimeToUEDateTime(Info.ftLastWriteTime), FileSize, bIsDirectory, !!(Info.dwFileAttributes & FILE_ATTRIBUTE_READONLY) )
1839 Возвращает FFileStatData()
```

<a id="sym-1204902"></a>

## FWindowsPlatformFile::IterateDirectory

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1842 · function

```
bool FWindowsPlatformFile::IterateDirectory(const TCHAR * Directory,FDirectoryVisitor & Visitor)
```

AST · строки 1842–1854

```
1844 Объявляет — TStringBuilder<256> DirTemp;
1845 Операция — DirTemp << Directory
1846 Объявляет — const int32 DirLen = DirTemp.Len();
1847 Возвращает IterateDirectoryCommon(Directory, [&](const WIN32_FIND_DATAW& InData) -> bool { DirTemp.RemoveSuffix(DirTemp.Len() - DirLen); FPathViews::Append(DirTemp, InData.cFileName); const bool bIsDirectory = !!(InData.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY); return Visitor.CallShouldVisitAndVisit(*DirTemp, bIsDirectory); })
```

<a id="sym-1204903"></a>

## FWindowsPlatformFile::IterateDirectory::__anon8e5309f50502

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1848 · function

```
bool FWindowsPlatformFile::IterateDirectory::__anon8e5309f50502(const WIN32_FIND_DATAW& InData)
```

Лямбда AST · строки 1848–1853

```
1847 Захват лямбды — [&]
1849 Вызывает DirTemp.RemoveSuffix(DirTemp.Len() - DirLen)
1850 Вызывает FPathViews::Append(DirTemp, InData.cFileName)
1851 Объявляет — const bool bIsDirectory = !!(InData.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY);
1852 Возвращает Visitor.CallShouldVisitAndVisit(*DirTemp, bIsDirectory)
```

<a id="sym-1204904"></a>

## FWindowsPlatformFile::IterateDirectoryStat

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1856 · function

```
bool FWindowsPlatformFile::IterateDirectoryStat(const TCHAR * Directory,FDirectoryStatVisitor & Visitor)
```

AST · строки 1856–1884

```
1858 Объявляет — const FString DirectoryStr = Directory;
1859 Возвращает IterateDirectoryCommon(Directory, [&](const WIN32_FIND_DATAW& InData) -> bool { const bool bIsDirectory = !!(InData.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY); int64 FileSize = -1; if (!bIsDirectory) { LARGE_INTEGER li; li.HighPart = InData.nFileSizeHigh; li.LowPart = InData.nFileSizeLow; FileSize = static_cast<int64>(li.QuadPart); } return Visitor.CallShouldVisitAndVisit( *(DirectoryStr / InData.cFileName), FFileStatData( UE::WindowsPlatformFile::Private::WindowsFileTimeToUEDateTime(InData.ftCreationTime), UE::WindowsPlatformFile::Private::WindowsFileTimeToUEDateTime(InData.ftLastAccessTime), UE::WindowsPlatformFile::Private::WindowsFileTimeToUEDateTime(InData.ftLastWriteTime), FileSize, bIsDirectory, !!(InData.dwFileAttributes & FILE_ATTRIBUTE_READONLY) ) ); })
```

<a id="sym-1204905"></a>

## FWindowsPlatformFile::IterateDirectoryStat::__anon8e5309f50602

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1860 · function

```
bool FWindowsPlatformFile::IterateDirectoryStat::__anon8e5309f50602(const WIN32_FIND_DATAW& InData)
```

Лямбда AST · строки 1860–1883

```
1859 Захват лямбды — [&]
1861 Объявляет — const bool bIsDirectory = !!(InData.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY);
1863 Объявляет — int64 FileSize = -1;
1864 Если (!bIsDirectory)
1866   Объявляет — LARGE_INTEGER li;
1867   Записывает в li.HighPart значение InData.nFileSizeHigh
1868   Записывает в li.LowPart значение InData.nFileSizeLow
1869   Записывает в FileSize значение static_cast<int64>(li.QuadPart)
1872 Возвращает Visitor.CallShouldVisitAndVisit( *(DirectoryStr / InData.cFileName), FFileStatData( UE::WindowsPlatformFile::Private::WindowsFileTimeToUEDateTime(InData.ftCreationTime), UE::WindowsPlatformFile::Private::WindowsFileTimeToUEDateTime(InData.ftLastAccessTime), UE::WindowsPlatformFile::Private::WindowsFileTimeToUEDateTime(InData.ftLastWriteTime), FileSize, bIsDirectory, !!(InData.dwFileAttributes & FILE_ATTRIBUTE_READONLY) ) )
```

<a id="sym-1204906"></a>

## FWindowsPlatformFile::FindFirstFileWithWildcard

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1887 · function

```
FORCENOINLINE HANDLE FWindowsPlatformFile::FindFirstFileWithWildcard(const TCHAR * Directory,WIN32_FIND_DATAW & OutData)
```

AST · строки 1887–1890

```
1889 Возвращает FindFirstFileW(*(FNormalizedFilename(Directory, TEXTVIEW("*.*"))), &OutData)
```

<a id="sym-1204907"></a>

## FWindowsPlatformFile::IterateDirectoryCommon

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1892 · function

```
bool FWindowsPlatformFile::IterateDirectoryCommon(const TCHAR * Directory,const TFunctionRef<bool (const WIN32_FIND_DATAW &)> & Visitor)
```

AST · строки 1892–1929

```
1894 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FWindowsPlatformFile_IterateDirectoryCommon_WithCallback)
1896 Объявляет — WIN32_FIND_DATAW Data;
1897 Объявляет — HANDLE Handle = FindFirstFileWithWildcard(Directory, /* Out */ Data);
1898 Если (Handle != INVALID_HANDLE_VALUE)
1900   Объявляет — bool bResult = true;
1901   Тело цикла — do
1903     Если (FCString::Strcmp(Data.cFileName, TEXT(".")) && FCString::Strcmp(Data.cFileName, TEXT("..")))
1905       Записывает в bResult значение Visitor(Data)
1901   Условие продолжения — (bResult && FindNextFileW(Handle, &Data))
1908   Вызывает FindClose(Handle)
1909   Возвращает bResult
1911 Иначе
1927   Возвращает DirectoryExists(Directory)
```

<a id="sym-1204908"></a>

## IPlatformFile::GetPlatformPhysical

Source/Runtime/Core/Private/Windows/WindowsPlatformFile.cpp, строка 1931 · function

```
IPlatformFile & IPlatformFile::GetPlatformPhysical()
```

Границы Ctags · строки 1931–1939

```
1933 Ветка препроцессора — #if PLATFORM_USE_PLATFORM_FILE_MANAGED_STORAGE_WRAPPER
1934   Объявляет — static TManagedStoragePlatformFile<FWindowsPlatformFile> Singleton;
1935   Ветка препроцессора — #else
1936     Объявляет — static FWindowsPlatformFile Singleton;
1938 Возвращает Singleton
```

<a id="sym-1204909"></a>

## FWindowsPlatformFile::FileJournalGetVolumeName

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 57 · function

```
FString FWindowsPlatformFile::FileJournalGetVolumeName(FStringView Path)
```

AST · строки 57–77

```
59 Объявляет — FString FullPath;
60 Если (FPathViews::IsDriveSpecifierWithoutRoot(Path))
63   Возвращает FString(Path)
65 Иначе
67   Записывает в FullPath значение FPaths::ConvertRelativePathToFull(FString(Path))
68   Объявляет — FStringView VolumeName;
69   Объявляет — FStringView Remainder;
70   Вызывает FPathViews::SplitVolumeSpecifier(FullPath, VolumeName, Remainder)
71   Если (VolumeName.EndsWith(TEXT(":")))
73     Возвращает FString(VolumeName)
75   Возвращает FString()
```

<a id="sym-1204910"></a>

## UE::WindowsPlatformFileJournal::Private::FileJournalIsAvailableSystemWide

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 107 · prototype

```
bool UE::WindowsPlatformFileJournal::Private::FileJournalIsAvailableSystemWide()
```

[Разбор связанной реализации](symbols-1205.md#sym-1204926)

<a id="sym-1204911"></a>

## UE::WindowsPlatformFileJournal::Private::FileJournalIsAvailableSystemWide

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 108 · prototype

```
bool UE::WindowsPlatformFileJournal::Private::FileJournalIsAvailableSystemWide(ELogVerbosity::Type * OutErrorLevel,FString * OutError)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204927)

<a id="sym-1204912"></a>

## UE::WindowsPlatformFileJournal::Private::CreateJournalWindowsHandle

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 109 · prototype

```
EFileJournalResult UE::WindowsPlatformFileJournal::Private::CreateJournalWindowsHandle(const TCHAR * VolumeOrPath,HANDLE & OutHandle,FStringBuilderBase & OutVolumeName,FString * OutError)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204929)

<a id="sym-1204913"></a>

## UE::WindowsPlatformFileJournal::Private::CreateJournalWindowsHandle

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 111 · prototype

```
EFileJournalResult UE::WindowsPlatformFileJournal::Private::CreateJournalWindowsHandle(const TCHAR * VolumeName,HANDLE & OutHandle,FString * OutError)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204931)

<a id="sym-1204914"></a>

## UE::WindowsPlatformFileJournal::Private::GetJournalDescriptor

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 112 · prototype

```
EFileJournalResult UE::WindowsPlatformFileJournal::Private::GetJournalDescriptor(HANDLE JournalWindowsHandle,const TCHAR * VolumeName,USN_JOURNAL_DATA_V1 & OutJournalDescriptor,FString * OutError)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204932)

<a id="sym-1204915"></a>

## UE::WindowsPlatformFileJournal::Private::JournalGetLastErrorString

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 114 · prototype

```
FString UE::WindowsPlatformFileJournal::Private::JournalGetLastErrorString(uint32 LastError)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204935)

<a id="sym-1204916"></a>

## UE::WindowsPlatformFileJournal::Private::GetFileName

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 116 · prototype

```
FStringView UE::WindowsPlatformFileJournal::Private::GetFileName(FILE_ID_EXTD_DIR_INFO * Info)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204933)

<a id="sym-1204917"></a>

## UE::WindowsPlatformFileJournal::Private::GetFileName

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 117 · prototype

```
FStringView UE::WindowsPlatformFileJournal::Private::GetFileName(USN_RECORD_V3 * Record)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204934)

<a id="sym-1204918"></a>

## UE::WindowsPlatformFileJournal::Private::ToFileHandle

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 119 · prototype

```
FFileJournalFileHandle UE::WindowsPlatformFileJournal::Private::ToFileHandle(uint64 ReferenceNumber)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204937)

<a id="sym-1204919"></a>

## UE::WindowsPlatformFileJournal::Private::ToFileHandle

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 120 · prototype

```
FFileJournalFileHandle UE::WindowsPlatformFileJournal::Private::ToFileHandle(FILE_ID_128 & ReferenceNumber)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204936)

<a id="sym-1204920"></a>

## FWindowsPlatformFile::FileJournalIsAvailable

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 126 · function

```
bool FWindowsPlatformFile::FileJournalIsAvailable(const TCHAR * VolumeOrPath,ELogVerbosity::Type * OutErrorLevel,FString * OutError)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_WINDOWS_PLATFORM_FILEJOURNAL_ENABLED
```

AST · строки 126–159

```
129 Объявляет — using namespace UE::WindowsPlatformFileJournal::Private;
131 Если (!FileJournalIsAvailableSystemWide(OutErrorLevel, OutError))
133   Возвращает false
135 Если (!VolumeOrPath)
137   Возвращает true
140 Объявляет — FFileJournalId JournalId;
141 Объявляет — FFileJournalEntryHandle Handle;
142 Объявляет — EFileJournalResult Result = FileJournalGetLatestEntry(VolumeOrPath, JournalId, Handle, OutError);
143 Если (Result == EFileJournalResult::Success)
145   Если (OutErrorLevel)
147     Записывает в *OutErrorLevel значение ELogVerbosity::Verbose
149   Возвращает true
151 Иначе
153   Если (OutErrorLevel)
155     Записывает в *OutErrorLevel значение ELogVerbosity::Error
157   Возвращает false
```

<a id="sym-1204921"></a>

## FWindowsPlatformFile::FileJournalGetMaximumSize

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 161 · function

```
uint64 FWindowsPlatformFile::FileJournalGetMaximumSize(const TCHAR * VolumeOrPath,ELogVerbosity::Type * OutErrorLevel,FString * OutError) const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_WINDOWS_PLATFORM_FILEJOURNAL_ENABLED
```

AST с фрагментами · строки 161–196

```
164 Объявляет — using namespace UE::WindowsPlatformFileJournal::Private;
166 Если (!VolumeOrPath)
168   Возвращает 0
171 Объявляет — HANDLE JournalHandle;
172 Объявляет — TStringBuilder<16> NormalizedVolumeName;
173 Объявляет — EFileJournalResult Result = CreateJournalWindowsHandle(VolumeOrPath, JournalHandle, NormalizedVolumeName, OutError);
174 Если (Result != EFileJournalResult::Success)
176   Если (OutErrorLevel)
178     Записывает в *OutErrorLevel значение ELogVerbosity::Error
180   Возвращает 0
182 Операция — ON_SCOPE_EXIT{ ::CloseHandle(JournalHandle); }
184 Объявляет — USN_JOURNAL_DATA_V1 JournalDescriptor;
185 Записывает в Result значение GetJournalDescriptor(JournalHandle, *NormalizedVolumeName, JournalDescriptor, OutError)
186 Если (Result != EFileJournalResult::Success)
188   Если (OutErrorLevel)
190     Записывает в *OutErrorLevel значение ELogVerbosity::Error
192   Возвращает 0
195 Возвращает JournalDescriptor.MaximumSize
```

<a id="sym-1204922"></a>

## FWindowsPlatformFile::FileJournalGetLatestEntry

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 198 · function

```
EFileJournalResult FWindowsPlatformFile::FileJournalGetLatestEntry(const TCHAR * VolumeName,FFileJournalId & OutJournalId,FFileJournalEntryHandle & OutEntryHandle,FString * OutError)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_WINDOWS_PLATFORM_FILEJOURNAL_ENABLED
```

AST с фрагментами · строки 198–227

```
201 Объявляет — using namespace UE::WindowsPlatformFileJournal::Private;
203 Записывает в OutJournalId значение FileJournalIdInvalid
204 Записывает в OutEntryHandle значение FileJournalEntryHandleInvalid
206 Объявляет — HANDLE JournalHandle;
207 Объявляет — TStringBuilder<16> NormalizedVolumeName;
208 Объявляет — EFileJournalResult Result = CreateJournalWindowsHandle(VolumeName, JournalHandle, NormalizedVolumeName, OutError);
210 Если (Result != EFileJournalResult::Success)
212   Возвращает Result
214 Операция — ON_SCOPE_EXIT{ ::CloseHandle(JournalHandle); }
216 Объявляет — USN_JOURNAL_DATA_V1 JournalDescriptor;
217 Записывает в Result значение GetJournalDescriptor(JournalHandle, *NormalizedVolumeName, JournalDescriptor, OutError)
218 Если (Result != EFileJournalResult::Success)
220   Возвращает Result
222 Операция — static_assert(sizeof(uint64) >= sizeof(JournalDescriptor.UsnJournalID), "We are storing JournalIDs as uint64");
223 Операция — static_assert(sizeof(uint64) >= sizeof(USN), "We are storing USNs as uint64");
224 Записывает в OutJournalId значение static_cast<FFileJournalId>(JournalDescriptor.UsnJournalID)
225 Записывает в OutEntryHandle значение static_cast<FFileJournalEntryHandle>(JournalDescriptor.NextUsn)
226 Возвращает EFileJournalResult::Success
```

<a id="sym-1204923"></a>

## FWindowsPlatformFile::FileJournalIterateDirectory

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 229 · function

```
bool FWindowsPlatformFile::FileJournalIterateDirectory(const TCHAR * Directory,FDirectoryJournalVisitorFunc Visitor,FString * OutError)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_WINDOWS_PLATFORM_FILEJOURNAL_ENABLED
```

AST с фрагментами · строки 229–331

```
232 Объявляет — using namespace UE::WindowsPlatformFileJournal::Private;
233 Объявляет — using namespace UE::WindowsPlatformFile::Private;
235 Если (!FileJournalIsAvailableSystemWide())
237   Возвращает IPlatformFile::FileJournalIterateDirectory(Directory, Visitor, OutError)
240 Объявляет — FNormalizedDirectory Normalized(Directory);
241 Объявляет — HANDLE Handle = CreateFileW(*Normalized, GENERIC_READ, FILE_SHARE_READ, nullptr, OPEN_EXISTING, FILE_FLAG_BACKUP_SEMANTICS, // Required when opening a directory nullptr);
248 Если (Handle == INVALID_HANDLE_VALUE)
250   Если (OutError)
252     Объявляет — uint32 LastError = GetLastError();
253     Записывает в *OutError значение FString::Printf(TEXT("FileJournal: CreateFile('%s') failed; FileJournal feature is unavailable. LastError=%u (0x%08x) (%s)."), *Normalized, LastError, LastError, *JournalGetLastErrorString(LastError))
257   Возвращает false
259 Операция — ON_SCOPE_EXIT{ ::CloseHandle(Handle); }
262 Объявляет — constexpr int BufferSize = 4096;
263 Объявляет — constexpr int BufferSizeOverflow = 1;
264 Объявляет — uint8 Buffer[BufferSize + BufferSizeOverflow];
266 Объявляет — BOOL Result = GetFileInformationByHandleEx(Handle, ::FileIdExtdDirectoryRestartInfo, Buffer, BufferSize);
267 Если (!Result)
269   Если (OutError)
271     Объявляет — uint32 LastError = FPlatformMisc::GetLastError();
272     Записывает в *OutError значение FString::Printf(TEXT("Unexpected failure of GetFileInformationByHandleEx('%s') with error code %u (0x%08x) (%s)."), *Normalized, LastError, LastError, *JournalGetLastErrorString(LastError))
277   Возвращает false
280 Объявляет — TStringBuilder<1024> LocalAbsPath;
281 Операция — LocalAbsPath << Directory
282 Объявляет — int32 SavedLocalAbsPathLen = LocalAbsPath.Len();
284 Цикл — for (;;) // For each call to GetFileInformationByHandleEx
286   Объявляет — DWORD CurrentOffset = 0;
287   Цикл — for (;;) // For every FILE_ID_EXTD_DIR_INFO in the buffer returned by GetFileInformationByHandleEx
289     Объявляет — FILE_ID_EXTD_DIR_INFO* Info = reinterpret_cast<FILE_ID_EXTD_DIR_INFO*>(Buffer + CurrentOffset);
290     Объявляет — FStringView RelPath = GetFileName(Info);
294     Если (RelPath != TEXTVIEW(".") && RelPath != TEXTVIEW(".."))
296       Вызывает check(!RelPath.Contains(TEXT("/")) && !RelPath.Contains(TEXT("\\")))
297       Вызывает LocalAbsPath.RemoveSuffix(LocalAbsPath.Len() - SavedLocalAbsPathLen)
298       Вызывает FPathViews::AppendPath(LocalAbsPath, RelPath)
300       Объявляет — FFileJournalData FileData;
301       Объявляет — FILETIME LastWriteTime;
302       Записывает в LastWriteTime.dwLowDateTime значение Info->LastWriteTime.LowPart
303       Записывает в LastWriteTime.dwHighDateTime значение Info->LastWriteTime.HighPart
304       Записывает в FileData.ModificationTime значение WindowsFileTimeToUEDateTime(LastWriteTime)
305       Записывает в FileData.bIsValid значение true
306       Записывает в FileData.bIsDirectory значение !!(Info->FileAttributes & FILE_ATTRIBUTE_DIRECTORY)
307       Записывает в FileData.bIsReparsePoint значение !!(Info->FileAttributes & FILE_ATTRIBUTE_REPARSE_POINT)
308       Записывает в FileData.bIsReadOnly значение !!(Info->FileAttributes & FILE_ATTRIBUTE_READONLY)
309       Записывает в FileData.JournalHandle значение ToFileHandle(Info->FileId)
311       Если (!Visitor(*LocalAbsPath, FileData))
313         Возвращает false
317     Если (Info->NextEntryOffset == 0)
319       Выходит из ближайшего цикла или switch — break;
321     Обновляет CurrentOffset операцией += с Info->NextEntryOffset
324   Объявляет — BOOL NextResult = GetFileInformationByHandleEx(Handle, ::FileIdExtdDirectoryInfo, Buffer, BufferSize);
325   Если (!NextResult)
328     Возвращает true
```

<a id="sym-1204924"></a>

## FWindowsPlatformFile::FileJournalGetFileData

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 333 · function

```
FFileJournalData FWindowsPlatformFile::FileJournalGetFileData(const TCHAR * FilenameOrDirectory,FString * OutError)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_WINDOWS_PLATFORM_FILEJOURNAL_ENABLED
```

AST с фрагментами · строки 333–423

```
335 Объявляет — using namespace UE::WindowsPlatformFileJournal::Private;
336 Объявляет — using namespace UE::WindowsPlatformFile::Private;
338 Если (!FileJournalIsAvailableSystemWide())
340   Возвращает IPlatformFile::FileJournalGetFileData(FilenameOrDirectory)
343 Объявляет — FFileJournalData OutResult;
344 Объявляет — FNormalizedFilename Normalized(FilenameOrDirectory);
348 Цикл с условием — while (FPathViews::HasRedundantTerminatingSeparator(Normalized.ToView()))
350   Вызывает Normalized.RemoveSuffix(1)
353 Объявляет — HANDLE Handle = CreateFileW(*Normalized, GENERIC_READ, FILE_SHARE_READ, nullptr, OPEN_EXISTING, FILE_FLAG_BACKUP_SEMANTICS, // Required when opening a directory nullptr);
360 Если (Handle == INVALID_HANDLE_VALUE)
362   Если (OutError)
364     Объявляет — uint32 LastError = GetLastError();
365     Записывает в *OutError значение FString::Printf(TEXT("FileJournal: CreateFile('%s') failed; FileJournal feature is unavailable. LastError=%u (0x%08x) (%s)."), *Normalized, LastError, LastError, *JournalGetLastErrorString(LastError))
368   Возвращает OutResult
370 Операция — ON_SCOPE_EXIT{ ::CloseHandle(Handle); }
379 Операция — static_assert(sizeof(FILE_ID_EXTD_DIR_INFO) > 20);
380 Объявляет — uint8 Buffer[sizeof(FILE_ID_EXTD_DIR_INFO) + 10];
382 Объявляет — BOOL Result = GetFileInformationByHandleEx(Handle, ::FileIdExtdDirectoryRestartInfo, Buffer, sizeof(Buffer));
383 Если (!Result)
385   Объявляет — uint32 LastError = FPlatformMisc::GetLastError();
388   Если (LastError == ERROR_BAD_LENGTH)
390     Вызывает UE_LOGF(LogWindows, Error, "Unexpected failure of GetFileInformationByHandleEx('%ls') with error code %u (0x%08x) (%ls).", *Normalized, LastError, LastError, *JournalGetLastErrorString(LastError))
394   Если (OutError)
396     Записывает в *OutError значение FString::Printf(TEXT("Unexpected failure of GetFileInformationByHandleEx('%s') with error code %u (0x%08x) (%s)."), *Normalized, LastError, LastError, *JournalGetLastErrorString(LastError))
400   Возвращает OutResult
403 Объявляет — FILE_ID_EXTD_DIR_INFO* Info = reinterpret_cast<FILE_ID_EXTD_DIR_INFO*>(Buffer);
404 Объявляет — FStringView RelPath = GetFileName(Info);
405 Если (RelPath != TEXTVIEW("."))
407   Вызывает UE_LOGF(LogWindows, Error, "Unexpected failure of GetFileInformationByHandleEx('%ls'). Expected it to return results for filename '.', but it returned filename %.*ls.", *Normalized, RelPath.Len(), RelPath.GetData())
409   Возвращает OutResult
412 Записывает в OutResult.bIsDirectory значение !!(Info->FileAttributes & FILE_ATTRIBUTE_DIRECTORY)
413 Записывает в OutResult.bIsReparsePoint значение !!(Info->FileAttributes & FILE_ATTRIBUTE_REPARSE_POINT)
414 Записывает в OutResult.bIsReadOnly значение !!(Info->FileAttributes & FILE_ATTRIBUTE_READONLY)
415 Объявляет — FILETIME LastWriteTime;
416 Записывает в LastWriteTime.dwLowDateTime значение Info->LastWriteTime.LowPart
417 Записывает в LastWriteTime.dwHighDateTime значение Info->LastWriteTime.HighPart
418 Записывает в OutResult.ModificationTime значение WindowsFileTimeToUEDateTime(LastWriteTime)
419 Записывает в OutResult.bIsValid значение true
420 Записывает в OutResult.JournalHandle значение ToFileHandle(Info->FileId)
422 Возвращает OutResult
```

<a id="sym-1204925"></a>

## FWindowsPlatformFile::FileJournalReadModified

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 425 · function

```
EFileJournalResult FWindowsPlatformFile::FileJournalReadModified(const TCHAR * VolumeName,const FFileJournalId & JournalIdOfStartingEntry,const FFileJournalEntryHandle & StartingJournalEntry,TMap<FFileJournalFileHandle,FString> & KnownDirectories,TSet<FString> & OutModifiedDirectories,FFileJournalEntryHandle & OutNextJournalEntry,FString * OutError)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_WINDOWS_PLATFORM_FILEJOURNAL_ENABLED
```

AST с фрагментами · строки 425–657

```
430 Объявляет — using namespace UE::WindowsPlatformFileJournal::Private;
432 Если (!FileJournalIsAvailableSystemWide(nullptr, OutError))
434   Возвращает IPlatformFile::FileJournalReadModified(VolumeName, JournalIdOfStartingEntry, StartingJournalEntry, KnownDirectories, OutModifiedDirectories, OutNextJournalEntry, nullptr)
438 Объявляет — EFileJournalResult Result;
439 Записывает в OutNextJournalEntry значение StartingJournalEntry
442 Объявляет — alignas(sizeof(uint64)) uint8 ReadBuffer[4096];
444 Объявляет — HANDLE JournalWindowsHandle = NULL;
445 Объявляет — TStringBuilder<16> NormalizedVolumeName;
446 Записывает в Result значение CreateJournalWindowsHandle(VolumeName, JournalWindowsHandle, NormalizedVolumeName, OutError)
447 Если (Result != EFileJournalResult::Success)
449   Возвращает Result
451 Операция — ON_SCOPE_EXIT{ ::CloseHandle(JournalWindowsHandle); }
452 Записывает в VolumeName значение *NormalizedVolumeName
454 Объявляет — USN_JOURNAL_DATA_V1 JournalDescriptor;
455 Записывает в Result значение GetJournalDescriptor(JournalWindowsHandle, VolumeName, JournalDescriptor, OutError)
457 Если (Result != EFileJournalResult::Success)
459   Возвращает Result
462 Если (static_cast<DWORDLONG>(JournalIdOfStartingEntry) != JournalDescriptor.UsnJournalID)
464   Если (OutError)
466     Записывает в *OutError значение FString::Printf( TEXT("The JournalId StartingJournalEntry on volume '%s' came from a different journal. This can happen when the Journal has been destroyed and recreated. ") TEXT("StoredJournalId = %" UINT64_FMT ", CurrentJournalId = %" UINT64_FMT "."), VolumeName, static_cast<uint64>(JournalIdOfStartingEntry), static_cast<uint64>(JournalDescriptor.UsnJournalID))
471   Возвращает EFileJournalResult::JournalWrapped
478 Объявляет — const USN LastJournalUSN = JournalDescriptor.NextUsn;
479 Объявляет — USN CurrentJournalUSN = static_cast<USN>(StartingJournalEntry);
480 Если (CurrentJournalUSN > LastJournalUSN)
482   Если (OutError)
484     Записывает в *OutError значение FString::Printf( TEXT("The stored value for StartingJournalEntry on volume '%s' is invalid; it is past the end of the current Journal. This can happen when the Journal has been destroyed and recreated. ") TEXT("StoredValue = %" UINT64_FMT ", CurrentEnd = %" UINT64_FMT "."), VolumeName, static_cast<uint64>(CurrentJournalUSN), static_cast<uint64>(JournalDescriptor.NextUsn))
489   Возвращает EFileJournalResult::JournalWrapped
492 Объявляет — READ_USN_JOURNAL_DATA_V1 ReadJournalRequest;
496 Записывает в ReadJournalRequest.ReasonMask значение ~0
499 Записывает в ReadJournalRequest.ReturnOnlyOnClose значение 0
501 Записывает в ReadJournalRequest.Timeout значение 0
503 Записывает в ReadJournalRequest.BytesToWaitFor значение 0
505 Записывает в ReadJournalRequest.UsnJournalID значение JournalDescriptor.UsnJournalID
507 Записывает в ReadJournalRequest.MinMajorVersion значение JournalDescriptor.MinSupportedMajorVersion
509 Записывает в ReadJournalRequest.MaxMajorVersion значение JournalDescriptor.MaxSupportedMajorVersion
511 Объявляет — DWORD ReadBufferResultsSize;
512 Объявляет — uint8* RecordBytesEnd = ReadBuffer;
517 Объявляет — const bool bTryShowFilenames = false;
518 Объявляет — bool bShowFilenames = bTryShowFilenames;
519 Объявляет — bool bTriedAndFailedShowFilenames = false;
520 Объявляет — bool bFirstCall = true;
521 Тело цикла — do
525   Объявляет — DWORD dwIoControlCode = bShowFilenames ? FSCTL_READ_USN_JOURNAL : FSCTL_READ_UNPRIVILEGED_USN_JOURNAL;
526   Объявляет — bool bWasFirstCall = bFirstCall;
527   Записывает в bFirstCall значение false
528   Записывает в ReadJournalRequest.StartUsn значение CurrentJournalUSN
530   Объявляет — BOOL ReadJournalResult = ::DeviceIoControl( JournalWindowsHandle, dwIoControlCode, &ReadJournalRequest, sizeof(ReadJournalRequest), ReadBuffer, sizeof(ReadBuffer), &ReadBufferResultsSize, NULL /* Overlapped */);
539   Если (!ReadJournalResult)
541     Объявляет — uint32 LastError = FPlatformMisc::GetLastError();
542     Если (bWasFirstCall && dwIoControlCode == FSCTL_READ_USN_JOURNAL && LastError == ERROR_ACCESS_DENIED)
544       Записывает в bTriedAndFailedShowFilenames значение true
545       Записывает в bShowFilenames значение false
546       Переходит к следующей итерации — continue;
548     Иначе
550       Выбор ветви — switch (LastError)
552         Ветка ERROR_JOURNAL_ENTRY_DELETED
553           Если (OutError)
555             Записывает в *OutError значение FString::Printf(TEXT("NTFS Journal has wrapped for volume '%s'; the number of files written to this volume exceeded the buffer size of the journal and some entries were dropped.") TEXT("\r\nIf this happens frequently increase the buffer size of the journal:") TEXT("\r\nLaunch cmd.exe as admin and run command `fsutil usn createJournal %s m=<SizeInBytes>`") TEXT("\r\n<SizeInBytes> defaults to 33554432 (32MB), Recommended <SizeInBytes> is 0x40000000 (1GB). You can see the current value via `fsutil usn queryJournal %s`, 'Maximum Size' field."), VolumeName, VolumeName, VolumeName)
561           Возвращает EFileJournalResult::JournalWrapped
562         Ветка default
563           Если (OutError)
565             Записывает в *OutError значение FString::Printf( TEXT("FSCTL_READ_UNPRIVILEGED_USN_JOURNAL failed for volume '%s'. GetLastError == %u (0x%08x) (%s)."), VolumeName, LastError, LastError, *JournalGetLastErrorString(LastError))
569           Возвращает EFileJournalResult::FailedReadJournal
573   Если (ReadBufferResultsSize <= sizeof(USN))
578     Возвращает EFileJournalResult::Success
580   Если (bTriedAndFailedShowFilenames)
582     Вызывает UE_LOGF(LogWindows, Error, "FileJournalReadModified cannot show filenames because the current process is not elevated.")
583     Записывает в bTriedAndFailedShowFilenames значение false
585   Объявляет — uint8* RecordBytes = ReadBuffer;
586   Записывает в RecordBytesEnd значение ReadBuffer + ReadBufferResultsSize
587   Объявляет — USN NextJournalUSN = *reinterpret_cast<USN*>(ReadBuffer);
588   Обновляет RecordBytes операцией += с sizeof(USN)
589   Цикл с условием — while (RecordBytes < RecordBytesEnd)
591     Объявляет — USN_RECORD_V3* Record = reinterpret_cast<USN_RECORD_V3*>(RecordBytes);
592     Если (Record->MajorVersion != 3)
595       Если (OutError)
597         Записывает в *OutError значение FString::Printf( TEXT("FSCTL_READ_UNPRIVILEGED_USN_JOURNAL for volume '%s' returned a record of version %d.%d, but we only handle version 3.*."), VolumeName, (int)Record->MajorVersion, (int)Record->MinorVersion)
601       Возвращает EFileJournalResult::UnhandledJournalVersion
604     Объявляет — FFileJournalFileHandle TargetJournalHandle = ToFileHandle(Record->FileReferenceNumber);
605     Объявляет — FString* TargetPathName = KnownDirectories.Find(TargetJournalHandle);
606     Если (TargetPathName)
610       Вызывает OutModifiedDirectories.Add(*TargetPathName)
612       Если (bShowFilenames)
614         Объявляет — FStringView Filename = GetFileName(Record);
615         Вызывает UE_LOGF(LogWindows, Display, "FileJournalReadModified: TargetDirectory %ls", *TargetJournalHandle.ToString())
619     Объявляет — FFileJournalFileHandle ParentJournalHandle = ToFileHandle(Record->ParentFileReferenceNumber);
620     Объявляет — FString* ParentDirectoryName = KnownDirectories.Find(ParentJournalHandle);
621     Если (ParentDirectoryName)
626       Вызывает OutModifiedDirectories.Add(*ParentDirectoryName)
628       Если (bShowFilenames)
630         Объявляет — FStringView Filename = GetFileName(Record);
631         Вызывает UE_LOGF(LogWindows, Display, "FileJournalReadModified: ParentDirectory %ls with file %.*ls", *ParentJournalHandle.ToString(), Filename.Len(), Filename.GetData())
636     Обновляет RecordBytes операцией += с Record->RecordLength
640   Если (NextJournalUSN <= CurrentJournalUSN)
642     Если (OutError)
644       Записывает в *OutError значение FString::Printf( TEXT("FSCTL_READ_UNPRIVILEGED_USN_JOURNAL returned an unexpected value; ReadBufferResultsSize == %u, but NextJournalUSN did not increase.") TEXT("Previous value = %" UINT64_FMT ". New value = %" UINT64_FMT "."), (uint32)ReadBufferResultsSize, static_cast<uint64>(CurrentJournalUSN), static_cast<uint64>(NextJournalUSN))
649     Возвращает EFileJournalResult::JournalInternalError
652   Операция — static_assert(sizeof(uint64) >= sizeof(USN), "We are storing USNs as uint64");
653   Записывает в OutNextJournalEntry значение static_cast<uint64>(NextJournalUSN)
654   Записывает в CurrentJournalUSN значение NextJournalUSN
521 Условие продолжения — (CurrentJournalUSN < LastJournalUSN)
656 Возвращает EFileJournalResult::Success
```

<a id="sym-1204926"></a>

## UE::WindowsPlatformFileJournal::Private::FileJournalIsAvailableSystemWide

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 662 · function

```
bool UE::WindowsPlatformFileJournal::Private::FileJournalIsAvailableSystemWide()
```

AST · строки 662–674

```
664 Выбор ветви — switch (GJournalAvailable)
666   Ветка 1
667     Возвращает true
668   Ветка 2
669     Возвращает false
670   Ветка default
671     Выходит из ближайшего цикла или switch — break;
673 Возвращает FileJournalIsAvailableSystemWide(nullptr, nullptr)
```

<a id="sym-1204927"></a>

## UE::WindowsPlatformFileJournal::Private::FileJournalIsAvailableSystemWide

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 676 · function

```
bool UE::WindowsPlatformFileJournal::Private::FileJournalIsAvailableSystemWide(ELogVerbosity::Type * OutErrorLevel,FString * OutError)
```

AST с фрагментами · строки 676–756

```
678 Выбор ветви — switch (GJournalAvailable)
680   Ветка 1
681     Если (OutErrorLevel)
683       Записывает в *OutErrorLevel значение ELogVerbosity::Verbose
685     Если (OutError)
687       Вызывает OutError->Empty()
689     Возвращает true
690   Ветка 2
691     Если (!OutErrorLevel && !OutError)
693       Возвращает false
696     Выходит из ближайшего цикла или switch — break;
697   Ветка default
698     Выходит из ближайшего цикла или switch — break;
701 Объявляет — auto ReturnResult = [OutErrorLevel, OutError](bool bResult, ELogVerbosity::Type ErrorLevel, FString&& Error) { if (OutErrorLevel) { *OutErrorLevel = ErrorLevel; } if (OutError) { *OutError = MoveTemp(Error); } GJournalAvailable = bResult ? 0x1 : 0x2; return bResult; };
715 Объявляет — FWindowsPlatformFile::FNormalizedDirectory Normalized(*FPaths::LaunchDir());
716 Объявляет — HANDLE Handle = CreateFileW(*Normalized, GENERIC_READ, FILE_SHARE_READ, nullptr, OPEN_EXISTING, FILE_FLAG_BACKUP_SEMANTICS, // Required when opening a directory nullptr);
723 Если (Handle == INVALID_HANDLE_VALUE)
726   Объявляет — uint32 LastError = GetLastError();
727   Возвращает ReturnResult(false, ELogVerbosity::Error, FString::Printf( TEXT("FileJournal: CreateFile('%s') failed; FileJournal feature is unavailable. LastError=%u (0x%08x) (%s)."), *Normalized, LastError, LastError, *JournalGetLastErrorString(LastError)))
731 Операция — ON_SCOPE_EXIT{ ::CloseHandle(Handle); }
733 Операция — static_assert(sizeof(FILE_ID_EXTD_DIR_INFO) > 20);
734 Объявляет — uint8 Buffer[sizeof(FILE_ID_EXTD_DIR_INFO) + 10];
735 Объявляет — BOOL Result = GetFileInformationByHandleEx(Handle, ::FileIdExtdDirectoryRestartInfo, Buffer, sizeof(Buffer));
736 Если (Result)
739   Возвращает ReturnResult(true, ELogVerbosity::Verbose, FString())
742 Объявляет — uint32 LastError = GetLastError();
743 Выбор ветви — switch (LastError)
745   Ветка ERROR_INVALID_PARAMETER
747     Возвращает ReturnResult(false, ELogVerbosity::Display, FString::Printf( TEXT("FileJournal requires Windows 8 or later; it is unavailable on the current platform. LastError=%u (0x%08x) (%s)."), LastError, LastError, *JournalGetLastErrorString(LastError)))
750   Ветка default
752     Возвращает ReturnResult(false, ELogVerbosity::Error, FString::Printf( TEXT("FileJournal: FileIdExtdDirectoryRestartInfo('%s') failed; FileJournal feature is unavailable. LastError=%u (0x%08x) (%s)."), *Normalized, LastError, LastError, *JournalGetLastErrorString(LastError)))
```

<a id="sym-1204928"></a>

## UE::WindowsPlatformFileJournal::Private::FileJournalIsAvailableSystemWide::__anon218be7900102

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 702 · function

```
UE::WindowsPlatformFileJournal::Private::FileJournalIsAvailableSystemWide::__anon218be7900102(bool bResult, ELogVerbosity::Type ErrorLevel, FString&& Error)
```

Лямбда AST · строки 702–713

```
701 Захват лямбды — [OutErrorLevel, OutError]
703 Если (OutErrorLevel)
705   Записывает в *OutErrorLevel значение ErrorLevel
707 Если (OutError)
709   Записывает в *OutError значение MoveTemp(Error)
711 Записывает в GJournalAvailable значение bResult ? 0x1 : 0x2
712 Возвращает bResult
```

<a id="sym-1204929"></a>

## UE::WindowsPlatformFileJournal::Private::CreateJournalWindowsHandle

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 758 · function

```
EFileJournalResult UE::WindowsPlatformFileJournal::Private::CreateJournalWindowsHandle(const TCHAR * VolumeOrPath,HANDLE & OutHandle,FStringBuilderBase & OutVolumeName,FString * OutError)
```

AST · строки 758–790

```
761 Записывает в OutHandle значение NULL
762 Вызывает OutVolumeName.Reset()
764 Объявляет — TStringBuilder<256> AbsPath;
765 Объявляет — FStringView VolumeName;
766 Если (FPathViews::IsDriveSpecifierWithoutRoot(VolumeOrPath))
769   Записывает в VolumeName значение VolumeOrPath
771 Иначе
773   Вызывает FPathViews::ToAbsolutePath(VolumeOrPath, AbsPath)
774   Объявляет — FStringView Remainder;
775   Вызывает FPathViews::SplitVolumeSpecifier(AbsPath, VolumeName, Remainder)
776   Если (!VolumeName.EndsWith(':'))
778     Если (OutError)
780       Записывает в *OutError значение FString::Printf( TEXT("Invalid drive name in path '%s'. FileJournal is only supported for drives assigned to a drive letter (e.g. C:, D:)."), *AbsPath)
784     Возвращает EFileJournalResult::InvalidVolumeName
787 Операция — OutVolumeName << VolumeName
789 Возвращает CreateJournalWindowsHandle(*OutVolumeName, OutHandle, OutError)
```

<a id="sym-1204930"></a>

## UE::WindowsPlatformFileJournal::Private::GetVolumeNameOnDisk

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 792 · function

```
void UE::WindowsPlatformFileJournal::Private::GetVolumeNameOnDisk(const TCHAR * VolumeName,FStringBuilderBase & OutVolume)
```

AST с фрагментами · строки 792–854

```
794 Вызывает OutVolume.Reset()
796 Объявляет — constexpr int32 InitialCapacity = 64;
797 Объявляет — TStringBuilder<InitialCapacity> Buffer;
799 Операция — Buffer << VolumeName
802 Если (Buffer.Len() > 0 && !FPathViews::IsSeparator(Buffer.GetData()[Buffer.Len() - 1]))
804   Операция — Buffer << '\\'
807 Объявляет — HANDLE hFile = CreateFile(*Buffer, FILE_READ_ATTRIBUTES, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, NULL, OPEN_EXISTING, FILE_FLAG_BACKUP_SEMANTICS, // Required for opening a directory, which Buffer should be. NULL);
812 Если (hFile == INVALID_HANDLE_VALUE)
814   Операция — OutVolume << VolumeName
815   Завершает вызов без значения
817 Операция — ON_SCOPE_EXIT { CloseHandle(hFile); }
822 Цикл — for (uint32 Length = (uint32)InitialCapacity - 1; ;)
824   Если (Length + 1 > (uint32)Buffer.Len())
826     Вызывает Buffer.AddUninitialized(Length + 1 - Buffer.Len())
828   Записывает в Length значение GetFinalPathNameByHandle(hFile, Buffer.GetData(), Buffer.Len(), // BufferSize, which must include room for a null termination character FILE_NAME_NORMALIZED)
833   Если (Length == 0)
835     Операция — OutVolume << VolumeName
836     Завершает вызов без значения
838   Если (Length < (uint32)Buffer.Len())
840     Вызывает Buffer.RemoveSuffix(Buffer.Len() - Length)
841     Выходит из ближайшего цикла или switch — break;
844 Объявляет — FStringView UNCPathPrefix(TEXT("\\\\?\\"));
845 Объявляет — FString FinalPathView(Buffer);
846 Если (FinalPathView.StartsWith(UNCPathPrefix))
848   Записывает в FinalPathView значение FinalPathView.RightChop(UNCPathPrefix.Len())
850 Объявляет — FStringView OutVolumeView;
851 Объявляет — FStringView Remainder;
852 Вызывает FPathViews::SplitVolumeSpecifier(FinalPathView, OutVolumeView, Remainder)
853 Операция — OutVolume << OutVolumeView
```

<a id="sym-1204931"></a>

## UE::WindowsPlatformFileJournal::Private::CreateJournalWindowsHandle

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 856 · function

```
EFileJournalResult UE::WindowsPlatformFileJournal::Private::CreateJournalWindowsHandle(const TCHAR * VolumeName,HANDLE & OutHandle,FString * OutError)
```

AST · строки 856–884

```
858 Записывает в OutHandle значение NULL
860 Объявляет — TStringBuilder<64> PhysicalVolumeName;
861 Вызывает GetVolumeNameOnDisk(VolumeName, PhysicalVolumeName)
863 Объявляет — TStringBuilder<32> JournalName(InPlace, TEXT("\\\\.\\"), *PhysicalVolumeName);
864 Записывает в OutHandle значение ::CreateFileW( *JournalName, FILE_TRAVERSE, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL /* lpSecurityAttributes */, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, NULL /* hTemplateFile */)
873 Если (OutHandle == INVALID_HANDLE_VALUE)
875   Если (OutError)
877     Объявляет — uint32 LastError = FPlatformMisc::GetLastError();
878     Записывает в *OutError значение FString::Printf(TEXT("CreateFile failed to open for reading FileJournal on volume '%s'. GetLastError == %d (0x%08x) (%s)"), *PhysicalVolumeName, LastError, LastError, *JournalGetLastErrorString(LastError))
881   Возвращает EFileJournalResult::FailedOpenJournal
883 Возвращает EFileJournalResult::Success
```

<a id="sym-1204932"></a>

## UE::WindowsPlatformFileJournal::Private::GetJournalDescriptor

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 886 · function

```
EFileJournalResult UE::WindowsPlatformFileJournal::Private::GetJournalDescriptor(HANDLE JournalWindowsHandle,const TCHAR * VolumeName,USN_JOURNAL_DATA_V1 & OutJournalDescriptor,FString * OutError)
```

AST с фрагментами · строки 886–925

```
889 Объявляет — DWORD SizeOfOutputData;
890 Объявляет — BOOL DescribeFileJournalResult = ::DeviceIoControl( JournalWindowsHandle, FSCTL_QUERY_USN_JOURNAL, NULL /* InBuffer */, 0 /* InBufferSize */, &OutJournalDescriptor, sizeof(OutJournalDescriptor), &SizeOfOutputData, NULL /* Overlapped */);
899 Если (!DescribeFileJournalResult)
901   Объявляет — uint32 LastError = FPlatformMisc::GetLastError();
902   Выбор ветви — switch (LastError)
904     Ветка ERROR_JOURNAL_NOT_ACTIVE
905       Если (OutError)
908         Записывает в *OutError значение FString::Printf(TEXT("NTFS Journal is not active for volume '%s'. ") TEXT("Launch cmd.exe as admin and run command `fsutil usn createJournal %s m=<SizeInBytes>`. ") TEXT("Recommended <SizeInBytes> is 0x40000000 (1GB)."), VolumeName, VolumeName)
913       Возвращает EFileJournalResult::JournalNotActive
914     Ветка default
915       Если (OutError)
917         Записывает в *OutError значение FString::Printf( TEXT("FSCTL_QUERY_USN_JOURNAL failed for volume '%s'. GetLastError == %u (0x%08x) (%s)."), VolumeName, LastError, LastError, *JournalGetLastErrorString(LastError))
921       Возвращает EFileJournalResult::FailedDescribeJournal
924 Возвращает EFileJournalResult::Success
```

<a id="sym-1204933"></a>

## UE::WindowsPlatformFileJournal::Private::GetFileName

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 927 · function

```
FStringView UE::WindowsPlatformFileJournal::Private::GetFileName(FILE_ID_EXTD_DIR_INFO * Info)
```

AST · строки 927–931

```
929 Объявляет — int32 FileNameLength = Info->FileNameLength / sizeof(Info->FileName[0]);
930 Возвращает FStringView(Info->FileName, FileNameLength)
```

<a id="sym-1204934"></a>

## UE::WindowsPlatformFileJournal::Private::GetFileName

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 933 · function

```
FStringView UE::WindowsPlatformFileJournal::Private::GetFileName(USN_RECORD_V3 * Record)
```

AST · строки 933–937

```
935 Объявляет — int32 FileNameLength = Record->FileNameLength / sizeof(Record->FileName[0]);
936 Возвращает FStringView(Record->FileName, FileNameLength)
```

<a id="sym-1204935"></a>

## UE::WindowsPlatformFileJournal::Private::JournalGetLastErrorString

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 939 · function

```
FString UE::WindowsPlatformFileJournal::Private::JournalGetLastErrorString(uint32 LastError)
```

AST · строки 939–969

```
941 Объявляет — const TCHAR* ErrorName = nullptr;
942 Выбор ветви — switch (LastError)
944   Ветка ERROR_ACCESS_DENIED
944     Записывает в ErrorName значение TEXT("ERROR_ACCESS_DENIED")
944     Выходит из ближайшего цикла или switch — break;
945   Ветка ERROR_BAD_LENGTH
945     Записывает в ErrorName значение TEXT("ERROR_BAD_LENGTH")
945     Выходит из ближайшего цикла или switch — break;
946   Ветка ERROR_JOURNAL_DELETE_IN_PROGRESS
946     Записывает в ErrorName значение TEXT("ERROR_JOURNAL_DELETE_IN_PROGRESS")
946     Выходит из ближайшего цикла или switch — break;
947   Ветка ERROR_JOURNAL_ENTRY_DELETED
947     Записывает в ErrorName значение TEXT("ERROR_JOURNAL_ENTRY_DELETED")
947     Выходит из ближайшего цикла или switch — break;
948   Ветка ERROR_POTENTIAL_FILE_FOUND
948     Записывает в ErrorName значение TEXT("ERROR_POTENTIAL_FILE_FOUND")
948     Выходит из ближайшего цикла или switch — break;
949   Ветка ERROR_JOURNAL_NOT_ACTIVE
949     Записывает в ErrorName значение TEXT("ERROR_JOURNAL_NOT_ACTIVE")
949     Выходит из ближайшего цикла или switch — break;
950   Ветка default
950     Выходит из ближайшего цикла или switch — break;
953 Объявляет — TCHAR ErrorBuffer[256];
954 Вызывает FPlatformMisc::GetSystemErrorMessage(ErrorBuffer, UE_ARRAY_COUNT(ErrorBuffer), static_cast<int32>(LastError))
955 Если (ErrorName && ErrorBuffer[0] != '\0')
957   Возвращает FString::Printf(TEXT("%s: %s"), ErrorName, ErrorBuffer)
959 Иначе
959   Если (ErrorName)
961     Возвращает ErrorName
963   Иначе
963     Если (ErrorBuffer[0] != '\0')
965       Возвращает FString(ErrorBuffer)
968 Возвращает TEXT("<UnknownErrorCode>")
```

<a id="sym-1204936"></a>

## UE::WindowsPlatformFileJournal::Private::ToFileHandle

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 971 · function

```
FFileJournalFileHandle UE::WindowsPlatformFileJournal::Private::ToFileHandle(FILE_ID_128 & ReferenceNumber)
```

AST · строки 971–984

```
973 Операция — static_assert(sizeof(ReferenceNumber) == 16);
974 Операция — static_assert((int)ExtendedFileIdType < 256);
977 Объявляет — FFileJournalFileHandle Result;
978 Записывает в Result.Bytes[0] значение (uint8)ExtendedFileIdType
979 Записывает в Result.Bytes[1] значение 0
980 Записывает в Result.Bytes[2] значение 0
981 Записывает в Result.Bytes[3] значение 1 << 7
982 Вызывает FMemory::Memcpy(&Result.Bytes[4], &ReferenceNumber, sizeof(ReferenceNumber))
983 Возвращает Result
```

<a id="sym-1204937"></a>

## UE::WindowsPlatformFileJournal::Private::ToFileHandle

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 986 · function

```
FFileJournalFileHandle UE::WindowsPlatformFileJournal::Private::ToFileHandle(uint64 ReferenceNumber)
```

AST · строки 986–1003

```
988 Операция — static_assert(sizeof(ReferenceNumber) == 8);
989 Операция — static_assert((int)FileIdType < 256);
992 Объявляет — FFileJournalFileHandle Result;
993 Записывает в Result.Bytes[0] значение (uint8)FileIdType
994 Записывает в Result.Bytes[1] значение 0
995 Записывает в Result.Bytes[2] значение 0
996 Записывает в Result.Bytes[3] значение 1 << 7
997 Вызывает FMemory::Memcpy(&Result.Bytes[4], &ReferenceNumber, sizeof(ReferenceNumber))
998 Записывает в Result.Bytes[12] значение 0
999 Записывает в Result.Bytes[13] значение 0
1000 Записывает в Result.Bytes[14] значение 0
1001 Записывает в Result.Bytes[15] значение 0
1002 Возвращает Result
```

<a id="sym-1204938"></a>

## FWindowsPlatformFile::FileJournalIsAvailable

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 1016 · function

```
bool FWindowsPlatformFile::FileJournalIsAvailable(const TCHAR * VolumeOrPath,ELogVerbosity::Type * OutErrorLevel,FString * OutError)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_WINDOWS_PLATFORM_FILEJOURNAL_ENABLED → #else // UE_WINDOWS_PLATFORM_FILEJOURNAL_ENABLED
```

AST · строки 1016–1034

```
1019 Объявляет — using namespace UE::WindowsPlatformFileJournal::Private;
1021 Ветка препроцессора — #if !WITH_EDITOR
1022   Если (OutErrorLevel)
1024     Записывает в *OutErrorLevel значение ELogVerbosity::Display
1025     Записывает в OutErrorLevel значение nullptr
1027   Если (OutError)
1029     Записывает в *OutError значение OnlyAvailableInEditorMessage
1030     Записывает в OutError значение nullptr
1033 Возвращает IPlatformFile::FileJournalIsAvailable(VolumeOrPath, OutErrorLevel, OutError)
```

<a id="sym-1204939"></a>

## FWindowsPlatformFile::FileJournalGetMaximumSize

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 1036 · function

```
uint64 FWindowsPlatformFile::FileJournalGetMaximumSize(const TCHAR * VolumeOrPath,ELogVerbosity::Type * OutErrorLevel,FString * OutError) const
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_WINDOWS_PLATFORM_FILEJOURNAL_ENABLED → #else // UE_WINDOWS_PLATFORM_FILEJOURNAL_ENABLED
```

AST · строки 1036–1055

```
1039 Объявляет — using namespace UE::WindowsPlatformFileJournal::Private;
1041 Ветка препроцессора — #if !WITH_EDITOR
1042   Если (OutErrorLevel)
1044     Записывает в *OutErrorLevel значение ELogVerbosity::Display
1045     Записывает в OutErrorLevel значение nullptr
1047   Если (OutError)
1049     Записывает в *OutError значение OnlyAvailableInEditorMessage
1050     Записывает в OutError значение nullptr
1054 Возвращает IPlatformFile::FileJournalGetMaximumSize(VolumeOrPath, OutErrorLevel, OutError)
```

<a id="sym-1204940"></a>

## FWindowsPlatformFile::FileJournalGetLatestEntry

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 1057 · function

```
EFileJournalResult FWindowsPlatformFile::FileJournalGetLatestEntry(const TCHAR * VolumeName,FFileJournalId & OutJournalId,FFileJournalEntryHandle & OutEntryHandle,FString * OutError)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_WINDOWS_PLATFORM_FILEJOURNAL_ENABLED → #else // UE_WINDOWS_PLATFORM_FILEJOURNAL_ENABLED
```

AST · строки 1057–1070

```
1060 Объявляет — using namespace UE::WindowsPlatformFileJournal::Private;
1062 Ветка препроцессора — #if !WITH_EDITOR
1063   Если (OutError)
1065     Записывает в *OutError значение OnlyAvailableInEditorMessage
1066     Записывает в OutError значение nullptr
1069 Возвращает IPlatformFile::FileJournalGetLatestEntry(VolumeName, OutJournalId, OutEntryHandle, OutError)
```

<a id="sym-1204941"></a>

## FWindowsPlatformFile::FileJournalIterateDirectory

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 1072 · function

```
bool FWindowsPlatformFile::FileJournalIterateDirectory(const TCHAR * Directory,FDirectoryJournalVisitorFunc Visitor,FString * OutError)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_WINDOWS_PLATFORM_FILEJOURNAL_ENABLED → #else // UE_WINDOWS_PLATFORM_FILEJOURNAL_ENABLED
```

Возвращает результат IPlatformFile::FileJournalIterateDirectory с аргументами Directory, Visitor, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1072–1076

```
1075 Возвращает IPlatformFile::FileJournalIterateDirectory(Directory, Visitor, OutError)
```

<a id="sym-1204942"></a>

## FWindowsPlatformFile::FileJournalGetFileData

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 1078 · function

```
FFileJournalData FWindowsPlatformFile::FileJournalGetFileData(const TCHAR * FilenameOrDirectory,FString * OutError)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_WINDOWS_PLATFORM_FILEJOURNAL_ENABLED → #else // UE_WINDOWS_PLATFORM_FILEJOURNAL_ENABLED
```

Возвращает результат IPlatformFile::FileJournalGetFileData с аргументами FilenameOrDirectory, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1078–1081

```
1080 Возвращает IPlatformFile::FileJournalGetFileData(FilenameOrDirectory, OutError)
```

<a id="sym-1204943"></a>

## FWindowsPlatformFile::FileJournalReadModified

Source/Runtime/Core/Private/Windows/WindowsPlatformFileJournal.cpp, строка 1083 · function

```
EFileJournalResult FWindowsPlatformFile::FileJournalReadModified(const TCHAR * VolumeName,const FFileJournalId & JournalIdOfStartingEntry,const FFileJournalEntryHandle & StartingJournalEntry,TMap<FFileJournalFileHandle,FString> & KnownDirectories,TSet<FString> & OutModifiedDirectories,FFileJournalEntryHandle & OutNextJournalEntry,FString * OutError)
```

Внешние ветви препроцессора по исходному тексту

```
#if UE_WINDOWS_PLATFORM_FILEJOURNAL_ENABLED → #else // UE_WINDOWS_PLATFORM_FILEJOURNAL_ENABLED
```

AST · строки 1083–1099

```
1088 Объявляет — using namespace UE::WindowsPlatformFileJournal::Private;
1090 Ветка препроцессора — #if !WITH_EDITOR
1091   Если (OutError)
1093     Записывает в *OutError значение OnlyAvailableInEditorMessage
1094     Записывает в OutError значение nullptr
1097 Возвращает IPlatformFile::FileJournalReadModified(VolumeName, JournalIdOfStartingEntry, StartingJournalEntry, KnownDirectories, OutModifiedDirectories, OutNextJournalEntry, OutError)
```

<a id="sym-1204944"></a>

## FWindowsPlatformFile::NormalizeWindowsPath

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 28 · prototype

```
void FWindowsPlatformFile::NormalizeWindowsPath(FStringBuilderBase & Path,bool bIsFilename)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204870)

Комментарий исходника

```
Convert from a valid Unreal Path to a canonical and strict-valid Windows Path.
An Unreal Path may have either \ or / and may have empty directories (two / in a row), and may have .. and may be relative
A canonical and strict-valid Windows Path has only \, does not have .., does not have empty directories, and is an absolute path, either \\UNC or D:\
We need to use strict-valid Windows Paths when calling Windows API calls so that we can support the long-path prefix \\?\
```

<a id="sym-1204945"></a>

## FWindowsPlatformFile::FNormalizedFilename::FNormalizedFilename

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 33 · prototype

```
FWindowsPlatformFile::FNormalizedFilename::FNormalizedFilename(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204871)

<a id="sym-1204946"></a>

## FWindowsPlatformFile::FNormalizedFilename::FNormalizedFilename

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 34 · prototype

```
FWindowsPlatformFile::FNormalizedFilename::FNormalizedFilename(FStringView Filename)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204872)

<a id="sym-1204947"></a>

## FWindowsPlatformFile::FNormalizedFilename::FNormalizedFilename

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 35 · prototype

```
FWindowsPlatformFile::FNormalizedFilename::FNormalizedFilename(FStringView Dir,FStringView Filename)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204873)

<a id="sym-1204948"></a>

## FWindowsPlatformFile::FNormalizedDirectory::FNormalizedDirectory

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 41 · prototype

```
FWindowsPlatformFile::FNormalizedDirectory::FNormalizedDirectory(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204874)

<a id="sym-1204949"></a>

## FWindowsPlatformFile::FileExists

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 49 · prototype

```
bool FWindowsPlatformFile::FileExists(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204875)

<a id="sym-1204950"></a>

## FWindowsPlatformFile::FileSize

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 50 · prototype

```
int64 FWindowsPlatformFile::FileSize(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204876)

<a id="sym-1204951"></a>

## FWindowsPlatformFile::DeleteFile

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 51 · prototype

```
bool FWindowsPlatformFile::DeleteFile(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204877)

<a id="sym-1204952"></a>

## FWindowsPlatformFile::IsReadOnly

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 52 · prototype

```
bool FWindowsPlatformFile::IsReadOnly(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204878)

<a id="sym-1204953"></a>

## FWindowsPlatformFile::MoveFile

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 53 · prototype

```
bool FWindowsPlatformFile::MoveFile(const TCHAR * To,const TCHAR * From)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204879)

<a id="sym-1204954"></a>

## FWindowsPlatformFile::SetReadOnly

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 54 · prototype

```
bool FWindowsPlatformFile::SetReadOnly(const TCHAR * Filename,bool bNewReadOnlyValue)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204880)

<a id="sym-1204955"></a>

## FWindowsPlatformFile::GetTimeStamp

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 55 · prototype

```
FDateTime FWindowsPlatformFile::GetTimeStamp(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204881)

<a id="sym-1204956"></a>

## FWindowsPlatformFile::SetTimeStamp

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 56 · prototype

```
void FWindowsPlatformFile::SetTimeStamp(const TCHAR * Filename,FDateTime DateTime)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204882)

<a id="sym-1204957"></a>

## FWindowsPlatformFile::GetAccessTimeStamp

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 57 · prototype

```
FDateTime FWindowsPlatformFile::GetAccessTimeStamp(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204883)

<a id="sym-1204958"></a>

## FWindowsPlatformFile::GetFilenameOnDisk

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 58 · prototype

```
FString FWindowsPlatformFile::GetFilenameOnDisk(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204884)

<a id="sym-1204959"></a>

## FWindowsPlatformFile::IsSymlink

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 59 · prototype

```
ESymlinkResult FWindowsPlatformFile::IsSymlink(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204887)

<a id="sym-1204960"></a>

## FWindowsPlatformFile::HasMarkOfTheWeb

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 60 · prototype

```
bool FWindowsPlatformFile::HasMarkOfTheWeb(FStringView Filename,FString * OutSourceURL=nullptr)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204888)

<a id="sym-1204961"></a>

## FWindowsPlatformFile::SetMarkOfTheWeb

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 61 · prototype

```
bool FWindowsPlatformFile::SetMarkOfTheWeb(FStringView Filename,bool bNewStatus,const FString * InSourceURL=nullptr)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204889)

<a id="sym-1204962"></a>

## FWindowsPlatformFile::OpenAsyncRead

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 64 · prototype

```
IAsyncReadFileHandle * FWindowsPlatformFile::OpenAsyncRead(const TCHAR * Filename,bool bAllowWrite=false)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204890)

<a id="sym-1204963"></a>

## FWindowsPlatformFile::OpenRead

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 67 · prototype

```
FFileOpenResult FWindowsPlatformFile::OpenRead(const TCHAR * Filename,EOpenReadFlags Flags)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204891)

<a id="sym-1204964"></a>

## FWindowsPlatformFile::OpenRead

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 68 · prototype

```
IFileHandle * FWindowsPlatformFile::OpenRead(const TCHAR * Filename,bool bAllowWrite=false)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204892)

<a id="sym-1204965"></a>

## FWindowsPlatformFile::OpenReadNoBuffering

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 69 · prototype

```
FFileOpenResult FWindowsPlatformFile::OpenReadNoBuffering(const TCHAR * Filename,EOpenReadFlags Flags)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204893)

<a id="sym-1204966"></a>

## FWindowsPlatformFile::OpenReadNoBuffering

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 70 · prototype

```
IFileHandle * FWindowsPlatformFile::OpenReadNoBuffering(const TCHAR * Filename,bool bAllowWrite=false)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204894)

<a id="sym-1204967"></a>

## FWindowsPlatformFile::OpenWrite

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 71 · prototype

```
IFileHandle * FWindowsPlatformFile::OpenWrite(const TCHAR * Filename,bool bAppend=false,bool bAllowRead=false)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204895)

<a id="sym-1204968"></a>

## FWindowsPlatformFile::OpenMappedEx

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 72 · prototype

```
FOpenMappedResult FWindowsPlatformFile::OpenMappedEx(const TCHAR * Filename,EOpenReadFlags OpenOptions=EOpenReadFlags::None,int64 MaximumSize=0)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204896)

<a id="sym-1204969"></a>

## FWindowsPlatformFile::OpenMappedEx2

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 73 · prototype

```
FOpenMappedResult FWindowsPlatformFile::OpenMappedEx2(const TCHAR * Filename,EOpenMappedFlags OpenOptions=EOpenMappedFlags::None,int64 MaximumSize=0)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204897)

<a id="sym-1204970"></a>

## FWindowsPlatformFile::DirectoryExists

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 74 · prototype

```
bool FWindowsPlatformFile::DirectoryExists(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204898)

<a id="sym-1204971"></a>

## FWindowsPlatformFile::CreateDirectory

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 75 · prototype

```
bool FWindowsPlatformFile::CreateDirectory(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204899)

<a id="sym-1204972"></a>

## FWindowsPlatformFile::DeleteDirectory

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 76 · prototype

```
bool FWindowsPlatformFile::DeleteDirectory(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204900)

<a id="sym-1204973"></a>

## FWindowsPlatformFile::GetStatData

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 77 · prototype

```
FFileStatData FWindowsPlatformFile::GetStatData(const TCHAR * FilenameOrDirectory)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204901)

<a id="sym-1204974"></a>

## FWindowsPlatformFile::IterateDirectory

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 78 · prototype

```
bool FWindowsPlatformFile::IterateDirectory(const TCHAR * Directory,FDirectoryVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204902)

<a id="sym-1204975"></a>

## FWindowsPlatformFile::IterateDirectoryStat

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 79 · prototype

```
bool FWindowsPlatformFile::IterateDirectoryStat(const TCHAR * Directory,FDirectoryStatVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204904)

<a id="sym-1204976"></a>

## FWindowsPlatformFile::FindFirstFileWithWildcard

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 82 · prototype

```
FORCENOINLINE HANDLE FWindowsPlatformFile::FindFirstFileWithWildcard(const TCHAR * Directory,WIN32_FIND_DATAW & OutData)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204906)

Комментарий исходника

```
Forced not inline to reduce stack space usage since IterateDirectoryCommon might be recursive
```

<a id="sym-1204977"></a>

## FWindowsPlatformFile::IterateDirectoryCommon

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 83 · prototype

```
bool FWindowsPlatformFile::IterateDirectoryCommon(const TCHAR * Directory,const TFunctionRef<bool (const WIN32_FIND_DATAW &)> & Visitor)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204907)

<a id="sym-1204978"></a>

## FWindowsPlatformFile::FileJournalIsAvailable

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 85 · prototype

```
bool FWindowsPlatformFile::FileJournalIsAvailable(const TCHAR * VolumeOrPath=nullptr,ELogVerbosity::Type * OutErrorLevel=nullptr,FString * OutError=nullptr)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1205.md#sym-1204920) · [вариант 2](symbols-1205.md#sym-1204938)

<a id="sym-1204979"></a>

## FWindowsPlatformFile::FileJournalGetMaximumSize

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 87 · prototype

```
uint64 FWindowsPlatformFile::FileJournalGetMaximumSize(const TCHAR * VolumeOrPath,ELogVerbosity::Type * OutErrorLevel=nullptr,FString * OutError=nullptr) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1205.md#sym-1204921) · [вариант 2](symbols-1205.md#sym-1204939)

<a id="sym-1204980"></a>

## FWindowsPlatformFile::FileJournalGetLatestEntry

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 89 · prototype

```
EFileJournalResult FWindowsPlatformFile::FileJournalGetLatestEntry(const TCHAR * VolumeName,FFileJournalId & OutJournalId,FFileJournalEntryHandle & OutEntryHandle,FString * OutError=nullptr)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1205.md#sym-1204922) · [вариант 2](symbols-1205.md#sym-1204940)

<a id="sym-1204981"></a>

## FWindowsPlatformFile::FileJournalIterateDirectory

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 91 · prototype

```
bool FWindowsPlatformFile::FileJournalIterateDirectory(const TCHAR * Directory,FDirectoryJournalVisitorFunc Visitor,FString * OutError=nullptr)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1205.md#sym-1204923) · [вариант 2](symbols-1205.md#sym-1204941)

<a id="sym-1204982"></a>

## FWindowsPlatformFile::FileJournalGetFileData

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 92 · prototype

```
FFileJournalData FWindowsPlatformFile::FileJournalGetFileData(const TCHAR * FilenameOrDirectory,FString * OutError=nullptr)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1205.md#sym-1204924) · [вариант 2](symbols-1205.md#sym-1204942)

<a id="sym-1204983"></a>

## FWindowsPlatformFile::FileJournalReadModified

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 93 · prototype

```
EFileJournalResult FWindowsPlatformFile::FileJournalReadModified(const TCHAR * VolumeName,const FFileJournalId & JournalIdOfStartingEntry,const FFileJournalEntryHandle & StartingJournalEntry,TMap<FFileJournalFileHandle,FString> & KnownDirectories,TSet<FString> & OutModifiedDirectories,FFileJournalEntryHandle & OutNextJournalEntry,FString * OutError=nullptr)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1205.md#sym-1204925) · [вариант 2](symbols-1205.md#sym-1204943)

<a id="sym-1204984"></a>

## FWindowsPlatformFile::FileJournalGetVolumeName

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 97 · prototype

```
FString FWindowsPlatformFile::FileJournalGetVolumeName(FStringView InPath)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204909)

<a id="sym-1204985"></a>

## UE::WindowsPlatformFile::Private::UEDayOfWeekToWindowsSystemTimeDayOfWeek

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 103 · prototype

```
int32 UE::WindowsPlatformFile::Private::UEDayOfWeekToWindowsSystemTimeDayOfWeek(const EDayOfWeek InDayOfWeek)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204822)

<a id="sym-1204986"></a>

## UE::WindowsPlatformFile::Private::WindowsFileTimeToUEDateTime

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 104 · prototype

```
FDateTime UE::WindowsPlatformFile::Private::WindowsFileTimeToUEDateTime(const FILETIME & InFileTime)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204823)

<a id="sym-1204987"></a>

## UE::WindowsPlatformFile::Private::UEDateTimeToWindowsFileTime

Source/Runtime/Core/Private/Windows/WindowsPlatformFilePrivate.h, строка 105 · prototype

```
FILETIME UE::WindowsPlatformFile::Private::UEDateTimeToWindowsFileTime(const FDateTime & InDateTime)
```

[Разбор связанной реализации](symbols-1205.md#sym-1204824)

<a id="sym-1204988"></a>

## CSV_DECLARE_CATEGORY_EXTERN

Source/Runtime/Core/Private/Windows/WindowsPlatformMemory.cpp, строка 52 · prototype

```
CSV_DECLARE_CATEGORY_EXTERN(FMemory)
```

[Одноимённые определения макроса](macros.md#macro-198)

<a id="sym-1204989"></a>

## WindowsAllocHook

Source/Runtime/Core/Private/Windows/WindowsPlatformMemory.cpp, строка 73 · function

```
int WindowsAllocHook(int nAllocType,void * pvData,size_t nSize,int nBlockUse,long lRequest,const unsigned char * szFileName,int nLine)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 73–78

```
77 Возвращает true
```

<a id="sym-1204990"></a>

## IsRunningAsJob

Source/Runtime/Core/Private/Windows/WindowsPlatformMemory.cpp, строка 84 · function

```
bool IsRunningAsJob()
```

AST · строки 84–99

```
86 Объявляет — static bool bIsJob = []() { BOOL bIsRunningInJob = false; if (!IsProcessInJob(GetCurrentProcess(), NULL, &bIsRunningInJob)) { DWORD ErrNo = GetLastError(); UE_LOGF(LogHAL, Warning, "IsProcessInJob(GetCurrentProcess(), NULL, &bIsRunningInJob) failed with GetLastError() = %d", ErrNo ); return false; } return (bool)bIsRunningInJob; }();
98 Возвращает bIsJob
```

<a id="sym-1204991"></a>

## IsRunningAsJob::__anon47a64fee0102

Source/Runtime/Core/Private/Windows/WindowsPlatformMemory.cpp, строка 86 · function

```
IsRunningAsJob::__anon47a64fee0102()
```

Лямбда AST · строки 86–97

```
86 Захват лямбды — []
87 Объявляет — BOOL bIsRunningInJob = false;
88 Если (!IsProcessInJob(GetCurrentProcess(), NULL, &bIsRunningInJob))
90   Объявляет — DWORD ErrNo = GetLastError();
91   Вызывает UE_LOGF(LogHAL, Warning, "IsProcessInJob(GetCurrentProcess(), NULL, &bIsRunningInJob) failed with GetLastError() = %d", ErrNo )
94   Возвращает false
96 Возвращает (bool)bIsRunningInJob
```

<a id="sym-1204992"></a>

## FWindowsPlatformMemory::Init

Source/Runtime/Core/Private/Windows/WindowsPlatformMemory.cpp, строка 101 · function

```
void FWindowsPlatformMemory::Init()
```

AST · строки 101–128

```
105 Объявляет — static bool bInitDone = false;
106 Если (bInitDone)
107   Завершает вызов без значения
108 Записывает в bInitDone значение true
111 Вызывает FGenericPlatformMemory::Init()
113 Если (IsRunningAsJob())
115   Вызывает UE_LOGF(LogMemory, Log, "Process is running as part of a Windows Job with separate resource limits")
118 Объявляет — const FPlatformMemoryConstants& MemoryConstants = FPlatformMemory::GetConstants();
119 Вызывает UE_LOGF(LogMemory, Log, "Memory total: Physical=%.1fGB (%dGB approx) Virtual=%.1fGB", (double)MemoryConstants.TotalPhysical/1024.0/1024.0/1024.0, MemoryConstants.TotalPhysicalGB, (double)MemoryConstants.TotalVirtual/1024.0/1024.0/1024.0 )
125 Вызывает LLM(FLowLevelMemTracker::Get().SetProgramSize(0))
127 Вызывает DumpStats( *GLog )
```

<a id="sym-1204993"></a>

## FWindowsPlatformMemory::BaseAllocator

Source/Runtime/Core/Private/Windows/WindowsPlatformMemory.cpp, строка 130 · function

```
FMalloc * FWindowsPlatformMemory::BaseAllocator()
```

AST с фрагментами · строки 130–269

```
132 Объявляет — static FMalloc* Instance = nullptr;
133 Если (Instance != nullptr)
135   Возвращает Instance
138 Ветка препроцессора — #if ENABLE_WIN_ALLOC_TRACKING
142   Вызывает _CrtSetAllocHook(WindowsAllocHook)
145 Если (FORCE_ANSI_ALLOCATOR)
147   Записывает в AllocatorToUse значение EMemoryAllocatorToUse::Ansi
152 Иначе
152   Если ((WITH_EDITORONLY_DATA || IS_PROGRAM || USING_INSTRUMENTATION) && MIMALLOC_ENABLED)
154     Записывает в AllocatorToUse значение EMemoryAllocatorToUse::Mimalloc
156   Иначе
156     Если ((WITH_EDITORONLY_DATA || IS_PROGRAM) && TBBMALLOC_ENABLED)
158       Записывает в AllocatorToUse значение EMemoryAllocatorToUse::TBB
160     Иначе
160       Если (USE_MALLOC_BINNED3)
162         Записывает в AllocatorToUse значение EMemoryAllocatorToUse::Binned3
164       Иначе
164         Если (USE_MALLOC_BINNED2)
166           Записывает в AllocatorToUse значение EMemoryAllocatorToUse::Binned2
168         Иначе
170           Записывает в AllocatorToUse значение EMemoryAllocatorToUse::Binned
173 Ветка препроцессора — #if !UE_BUILD_SHIPPING
175   Объявляет — const TCHAR* CommandLine = ::GetCommandLineW();
177   Если (FCString::Stristr(CommandLine, TEXT("-libpasmalloc")))
179     Записывает в AllocatorToUse значение EMemoryAllocatorToUse::Libpas
181   Иначе
181     Если (FCString::Stristr(CommandLine, TEXT("-ansimalloc")))
184       Записывает в AllocatorToUse значение EMemoryAllocatorToUse::Ansi
186   Ветка препроцессора — #if TBBMALLOC_ENABLED
187     Объявляет — else if (FCString::Stristr(CommandLine, TEXT("-tbbmalloc")))
189     Записывает в AllocatorToUse значение EMemoryAllocatorToUse::TBB
192   Ветка препроцессора — #if MIMALLOC_ENABLED
193     Объявляет — else if (FCString::Stristr(CommandLine, TEXT("-mimalloc")))
195     Записывает в AllocatorToUse значение EMemoryAllocatorToUse::Mimalloc
198   Объявляет — else if (FCString::Stristr(CommandLine, TEXT("-binnedmalloc3")))
200   Записывает в AllocatorToUse значение EMemoryAllocatorToUse::Binned3
202   Объявляет — else if (FCString::Stristr(CommandLine, TEXT("-binnedmalloc2")))
204   Записывает в AllocatorToUse значение EMemoryAllocatorToUse::Binned2
206   Объявляет — else if (FCString::Stristr(CommandLine, TEXT("-binnedmalloc")))
208   Записывает в AllocatorToUse значение EMemoryAllocatorToUse::Binned
210   Ветка препроцессора — #if WITH_MALLOC_STOMP
211     Объявляет — else if (FCString::Stristr(CommandLine, TEXT("-stompmalloc")))
214     Записывает в AllocatorToUse значение EMemoryAllocatorToUse::Stomp
217   Ветка препроцессора — #if WITH_MALLOC_STOMP2
218     Если (FCString::Stristr(CommandLine, TEXT("-stomp2malloc")))
220       Записывает в GMallocStomp2Enabled значение true
224   Если (FCString::Stristr(CommandLine, TEXT("-doublefreefinder")))
226     Записывает в GMallocDoubleFreeFinderEnabled значение true
231 Выбор ветви — switch (AllocatorToUse)
233   Ветка EMemoryAllocatorToUse::Ansi
234     Записывает в Instance значение new FMallocAnsi()
235     Выходит из ближайшего цикла или switch — break;
236   Ветка препроцессора — #if WITH_MALLOC_STOMP
237     Ветка EMemoryAllocatorToUse::Stomp
238       Записывает в Instance значение new FMallocStomp()
239       Выходит из ближайшего цикла или switch — break;
241   Ветка препроцессора — #if TBBMALLOC_ENABLED
242     Ветка EMemoryAllocatorToUse::TBB
243       Записывает в Instance значение new FMallocTBB()
244       Выходит из ближайшего цикла или switch — break;
246   Ветка препроцессора — #if MIMALLOC_ENABLED
247     Ветка EMemoryAllocatorToUse::Mimalloc
248       Записывает в Instance значение new FMallocMimalloc()
249       Выходит из ближайшего цикла или switch — break;
251   Ветка препроцессора — #if LIBPASMALLOC_ENABLED
252     Ветка EMemoryAllocatorToUse::Libpas
253       Записывает в Instance значение new FMallocLibpas()
254       Выходит из ближайшего цикла или switch — break;
256   Ветка EMemoryAllocatorToUse::Binned2
257     Записывает в Instance значение new FMallocBinned2()
258     Выходит из ближайшего цикла или switch — break;
259   Ветка EMemoryAllocatorToUse::Binned3
260     Записывает в Instance значение new FMallocBinned3()
261     Выходит из ближайшего цикла или switch — break;
262   Ветка default
263   Ветка EMemoryAllocatorToUse::Binned
264     Записывает в Instance значение new FMallocBinned((uint32)(GetConstants().BinnedPageSize&MAX_uint32), (uint64)MAX_uint32 + 1)
265     Выходит из ближайшего цикла или switch — break;
268 Возвращает Instance
```

<a id="sym-1204994"></a>

## QueryContainerCommittedMemory

Source/Runtime/Core/Private/Windows/WindowsPlatformMemory.cpp, строка 271 · function

```
uint64 QueryContainerCommittedMemory()
```

AST · строки 271–284

```
273 Объявляет — JOBOBJECT_LIMIT_VIOLATION_INFORMATION LimitInformation{};
274 Объявляет — DWORD LengthWritten;
275 Если (!QueryInformationJobObject(NULL, JobObjectLimitViolationInformation, &LimitInformation, sizeof(LimitInformation), &LengthWritten))
277   Объявляет — DWORD ErrNo = GetLastError();
278   Вызывает UE_LOGF(LogMemory, Error, "QueryInformationJobObject(NULL, JobObjectLimitViolationInformation, &LimitInformation, sizeof(LimitInformation), &LengthWritten) failed with GetLastError() = %d", ErrNo )
281   Возвращает 0
283 Возвращает LimitInformation.JobMemory
```

<a id="sym-1204995"></a>

## FWindowsPlatformMemory::GetStats

Source/Runtime/Core/Private/Windows/WindowsPlatformMemory.cpp, строка 286 · function

```
FPlatformMemoryStats FWindowsPlatformMemory::GetStats()
```

AST · строки 286–407

```
316 Объявляет — FPlatformMemoryStats MemoryStats;
318 Объявляет — static HANDLE MemoryResourceNotificationHandle = CreateMemoryResourceNotification(LowMemoryResourceNotification);
321 Объявляет — MEMORYSTATUSEX MemoryStatusEx;
322 Вызывает FPlatformMemory::Memzero( &MemoryStatusEx, sizeof( MemoryStatusEx ) )
323 Записывает в MemoryStatusEx.dwLength значение sizeof( MemoryStatusEx )
324 Вызывает ::GlobalMemoryStatusEx( &MemoryStatusEx )
326 Объявляет — PROCESS_MEMORY_COUNTERS ProcessMemoryCounters;
327 Вызывает FPlatformMemory::Memzero( &ProcessMemoryCounters, sizeof( ProcessMemoryCounters ) )
328 Вызывает ::GetProcessMemoryInfo( ::GetCurrentProcess(), &ProcessMemoryCounters, sizeof(ProcessMemoryCounters) )
330 Записывает в MemoryStats.TotalPhysical значение MemoryStatusEx.ullTotalPhys
331 Записывает в MemoryStats.AvailablePhysical значение MemoryStatusEx.ullAvailPhys
332 Записывает в MemoryStats.AvailableVirtual значение MemoryStatusEx.ullAvailVirtual
336 Записывает в MemoryStats.TotalVirtual значение MemoryStatusEx.ullTotalPageFile
340 Записывает в MemoryStats.AvailableVirtual значение FMath::Min(MemoryStats.AvailableVirtual, MemoryStatusEx.ullAvailPageFile)
342 Записывает в MemoryStats.UsedPhysical значение ProcessMemoryCounters.WorkingSetSize
343 Записывает в MemoryStats.PeakUsedPhysical значение ProcessMemoryCounters.PeakWorkingSetSize
345 Записывает в MemoryStats.UsedVirtual значение ProcessMemoryCounters.PagefileUsage
346 Записывает в MemoryStats.PeakUsedVirtual значение ProcessMemoryCounters.PeakPagefileUsage
348 Объявляет — BOOL bIsInLowMemoryState;
349 Если (MemoryResourceNotificationHandle && QueryMemoryResourceNotification(MemoryResourceNotificationHandle, &bIsInLowMemoryState))
351   Записывает в MemoryStats.MemoryPressureStatus значение bIsInLowMemoryState ? FPlatformMemoryStats::EMemoryPressureStatus::Critical : FPlatformMemoryStats::EMemoryPressureStatus::Nominal
354 Иначе
356   Записывает в MemoryStats.MemoryPressureStatus значение MemoryStats.FGenericPlatformMemoryStats::GetMemoryPressureStatus()
359 Если (GWindowsUseContainerMemory && IsRunningAsJob())
361   Объявляет — const uint64 TotalUsage = QueryContainerCommittedMemory();
362   Вызывает ensureMsgf(TotalUsage != 0, TEXT("Estimated container memory usage is 0. This should never happen"))
363   Если (TotalUsage != 0)
365     Записывает в MemoryStats.AvailableVirtual значение GetConstants().TotalVirtual - TotalUsage
369 Если ( GWindowsPlatformMemoryGetStatsLimitTotalGB > 0 )
375   Объявляет — const uint64 TestHardLimit = (int64)GWindowsPlatformMemoryGetStatsLimitTotalGB << 30;
383   Если ( MemoryStats.UsedVirtual > TestHardLimit )
385     Записывает в MemoryStats.TotalVirtual значение MemoryStats.UsedVirtual
386     Записывает в MemoryStats.AvailableVirtual значение 0
388   Иначе
390     Записывает в MemoryStats.TotalVirtual значение TestHardLimit
391     Записывает в MemoryStats.AvailableVirtual значение FMath::Min(MemoryStats.AvailableVirtual, TestHardLimit - MemoryStats.UsedVirtual)
394   Если ( MemoryStats.UsedPhysical > TestHardLimit )
396     Записывает в MemoryStats.TotalPhysical значение MemoryStats.UsedPhysical
397     Записывает в MemoryStats.AvailablePhysical значение 0
399   Иначе
401     Записывает в MemoryStats.TotalPhysical значение TestHardLimit
402     Записывает в MemoryStats.AvailablePhysical значение FMath::Min(MemoryStats.AvailablePhysical,TestHardLimit - MemoryStats.UsedPhysical)
406 Возвращает MemoryStats
```

<a id="sym-1204996"></a>

## FWindowsPlatformMemory::GetStatsForMallocProfiler

Source/Runtime/Core/Private/Windows/WindowsPlatformMemory.cpp, строка 409 · function

```
void FWindowsPlatformMemory::GetStatsForMallocProfiler(FGenericMemoryStats & out_Stats)
```

AST · строки 409–419

```
411 Ветка препроцессора — #if STATS
412   Вызывает FGenericPlatformMemory::GetStatsForMallocProfiler( out_Stats )
414   Объявляет — FPlatformMemoryStats Stats = GetStats();
417   Вызывает out_Stats.Add( GET_STATDESCRIPTION( STAT_WindowsSpecificMemoryStat ), Stats.WindowsSpecificMemoryStat )
```

<a id="sym-1204997"></a>

## FWindowsPlatformMemory::GetConstants

Source/Runtime/Core/Private/Windows/WindowsPlatformMemory.cpp, строка 421 · function

```
const FPlatformMemoryConstants & FWindowsPlatformMemory::GetConstants()
```

Границы Ctags · строки 421–490

```
423 Объявляет — static FPlatformMemoryConstants MemoryConstants;
425 Если ( MemoryConstants.TotalPhysical == 0 )
428   Объявляет — MEMORYSTATUSEX MemoryStatusEx;
429   Вызывает FPlatformMemory::Memzero( &MemoryStatusEx, sizeof( MemoryStatusEx ) )
430   Записывает в MemoryStatusEx.dwLength значение sizeof( MemoryStatusEx )
431   Вызывает ::GlobalMemoryStatusEx( &MemoryStatusEx )
433   Объявляет — SYSTEM_INFO SystemInfo;
434   Вызывает FPlatformMemory::Memzero( &SystemInfo, sizeof( SystemInfo ) )
435   Вызывает ::GetSystemInfo(&SystemInfo)
437   Записывает в MemoryConstants.TotalPhysical значение MemoryStatusEx.ullTotalPhys
440   Записывает в MemoryConstants.TotalVirtual значение MemoryStatusEx.ullTotalPageFile
441   Записывает в MemoryConstants.BinnedPageSize значение SystemInfo.dwAllocationGranularity
442   Записывает в MemoryConstants.BinnedAllocationGranularity значение SystemInfo.dwPageSize
443   Записывает в MemoryConstants.OsAllocationGranularity значение SystemInfo.dwAllocationGranularity
444   Записывает в MemoryConstants.PageSize значение SystemInfo.dwPageSize
445   Записывает в MemoryConstants.AddressLimit значение FPlatformMath::RoundUpToPowerOfTwo64(MemoryConstants.TotalPhysical)
447   Записывает в MemoryConstants.TotalPhysicalGB значение (uint32)((MemoryConstants.TotalPhysical + 1024 * 1024 * 1024 - 1) / 1024 / 1024 / 1024)
449   Если (IsRunningAsJob())
451     Объявляет — JOBOBJECT_EXTENDED_LIMIT_INFORMATION JobInfo{};
452     Объявляет — DWORD LengthWritten{};
453     Если (!QueryInformationJobObject(NULL, JobObjectExtendedLimitInformation, &JobInfo, sizeof(JobInfo), &LengthWritten))
455       Объявляет — DWORD ErrNo = GetLastError();
456       Вызывает UE_LOGF(LogMemory, Error, "QueryInformationJobObject(NULL, JobObjectExtendedLimitInformation, &JobInfo, sizeof(JobInfo), &LengthWritten) failed with GetLastError() = %d", ErrNo )
460     Иначе
462       Если ((JobInfo.BasicLimitInformation.LimitFlags & (JOB_OBJECT_LIMIT_JOB_MEMORY | JOB_OBJECT_LIMIT_PROCESS_MEMORY)) == 0)
464         Вызывает UE_LOGF(LogMemory, Display, "Running as part of a job but no memory limit has been set.")
466       Иначе
468         Объявляет — uint64 MemoryLimit = MemoryConstants.TotalVirtual;
469         Если ((JobInfo.BasicLimitInformation.LimitFlags & JOB_OBJECT_LIMIT_JOB_MEMORY) == JOB_OBJECT_LIMIT_JOB_MEMORY)
471           Записывает в MemoryLimit значение JobInfo.JobMemoryLimit
472           Вызывает UE_LOGF(LogMemory, Display, "Detected a job memory limit of %.1fGB for this job.", (double)MemoryLimit / (1024 * 1024 * 1024) )
476         Если ((JobInfo.BasicLimitInformation.LimitFlags & JOB_OBJECT_LIMIT_PROCESS_MEMORY) == JOB_OBJECT_LIMIT_PROCESS_MEMORY)
478           Записывает в MemoryLimit значение JobInfo.ProcessMemoryLimit
479           Вызывает UE_LOGF(LogMemory, Display, "Detected a per-process memory limit of %.1fGB for this job.", (double)MemoryLimit / (1024 * 1024 * 1024) )
483         Записывает в MemoryConstants.TotalVirtual значение MemoryLimit
489 Возвращает MemoryConstants
```

<a id="sym-1204998"></a>

## FWindowsPlatformMemory::PageProtect

Source/Runtime/Core/Private/Windows/WindowsPlatformMemory.cpp, строка 492 · function

```
bool FWindowsPlatformMemory::PageProtect(void * const Ptr,const SIZE_T Size,const bool bCanRead,const bool bCanWrite)
```

AST · строки 492–513

```
494 Объявляет — DWORD flOldProtect;
495 Объявляет — uint32 ProtectMode = 0;
496 Если (bCanRead && bCanWrite)
498   Записывает в ProtectMode значение PAGE_READWRITE
500 Иначе
500   Если (bCanWrite)
502     Записывает в ProtectMode значение PAGE_READWRITE
504   Иначе
504     Если (bCanRead)
506       Записывает в ProtectMode значение PAGE_READONLY
508     Иначе
510       Записывает в ProtectMode значение PAGE_NOACCESS
512 Возвращает VirtualProtect(Ptr, Size, ProtectMode, &flOldProtect) != 0
```

<a id="sym-1204999"></a>

## FWindowsPlatformMemory::BinnedAllocFromOS

Source/Runtime/Core/Private/Windows/WindowsPlatformMemory.cpp, строка 514 · function

```
void * FWindowsPlatformMemory::BinnedAllocFromOS(SIZE_T Size)
```

AST · строки 514–527

```
516 Ветка препроцессора — #if UE_CHECK_LARGE_ALLOCATIONS
517   Если (UE::Memory::Private::GEnableLargeAllocationChecks)
520     Вызывает ensureMsgf(Size <= UE::Memory::Private::GLargeAllocationThreshold, TEXT("Single allocation exceeded large allocation threshold"))
524 Объявляет — void* Ptr = VirtualAlloc( NULL, Size, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE );
525 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Platform, Ptr, Size))
526 Возвращает Ptr
```

<a id="sym-1205000"></a>

## FWindowsPlatformMemory::BinnedFreeToOS

Source/Runtime/Core/Private/Windows/WindowsPlatformMemory.cpp, строка 529 · function

```
void FWindowsPlatformMemory::BinnedFreeToOS(void * Ptr,SIZE_T Size)
```

AST с фрагментами · строки 529–536

```
531 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Platform, Ptr))
533 Вызывает CA_SUPPRESS(6001)
535 Вызывает verify(VirtualFree( Ptr, 0, MEM_RELEASE ) != 0)
```

